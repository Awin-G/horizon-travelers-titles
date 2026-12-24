//! Traveler's Titles for Horizon — localized biome, structure and dimension
//! title cards when a player enters somewhere new.
//!
//! Traveler's Titles (YUNG) is a client HUD mod: it draws its own title card
//! and only knows biomes and dimensions, because a client never receives
//! structure starts. Horizon exposes structure queries only on the server
//! (`LevelRef::structures_at`), and the vanilla title packets already give a
//! big title + subtitle with fade-in/stay/fade-out. This mod therefore drives
//! the vanilla title channel from the server side:
//!
//! * `server_tick` reads each online player's biome (`biome_at`) and the
//!   structures at their feet (`structures_at`) in their own level;
//! * a first visit (per player, per save, persisted in
//!   `<world>/horizon-mod-data/travelers_titles/visited.txt`) is queued once
//!   the title is actually shown; cancelled titles are not recorded;
//! * titles are sent as translatable components (`biome.<ns>.<id>`,
//!   `structure.<ns>.<id>`, `travelers_titles.*`) with an English fallback.
//!   Each client resolves them in its own selected language over the bundled
//!   `assets/travelers_titles/lang/<code>.json` files (this mod's own
//!   translations for 145 languages, including the modded biome and
//!   structure names it references by id from 24 Horizon worldgen mods:
//!   Terralith, Regions Unexplored, TerraForged, Eternal Starlight, Twilight
//!   Forest, Undergarden, The Bumblezone, YUNG's Better mods, Repurposed
//!   Structures, Moog's structures, MoStructures, Underground Villages,
//!   Spelunkery and Deeper and Darker), a locally installed mod's lang files
//!   and Minecraft's own
//!   lang files. When the selected language
//!   has no entry for a key, the fallback is this mod's own English name for
//!   the id when one exists; only an id this mod does not know falls back to
//!   a title-cased name derived from the id;
//! * a per-entry dwell (`dwell_ticks`, default 5 s) keeps a title from
//!   covering the screen when crossing a border; leaving or switching a
//!   biome/structure restarts that timer;
//! * by default every entry may announce again (`first_time_only = false`),
//!   but an entry shown before is skipped for `cooldown_ticks` (default
//!   12000 ticks = 10 minutes) real-time; the last-shown time is persisted
//!   in `visited.txt`, so the cooldown survives world reloads;
//! * combat (`combat_ticks`, default 8 s): damage taken or dealt is observed
//!   through `living_damage_post`; while in combat, pending biome/structure
//!   titles are cancelled (without writing `visited`), and after combat ends
//!   the player has to stay another `dwell_ticks` before the title is queued;
//!   a new hit refreshes the timer (it stacks/recurses until 8 s of calm);
//! * a per-player queue spaces titles apart. Dimension titles are not
//!   delayed by dwell/combat; they are queued immediately on a dimension
//!   change.
//!
//! The server side runs on a dedicated server and on the integrated server of
//! single player and LAN. The manifest's `side` is `client`: the mod is not
//! part of Horizon's join-time `horizon:mod_list`, so a client with it does not
//! block joining a server without it, and a server with it admits clients
//! without it. A server with this mod sends an optional presence payload to a
//! joining client; when a client with this mod receives it, the server owns
//! detection (including structures) and the client only resolves and draws the
//! titles the server sends. When no marker arrives (a Horizon server without
//! this mod, or a vanilla server), the client falls back to drawing biome and
//! dimension titles itself from `LevelRef::client_biome`; the local config is
//! `config/travelers_titles-client.toml`. Structure starts are not sent to
//! clients, so structure titles need this mod on the server.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use mod_api::{
    ClientHost, ClientLivingHurtEvent, ClientPlayerLoggingInEvent, ClientPlayerLoggingOutEvent,
    ClientTickPreEvent, Config, ConfigKind, ConfigLoadingEvent, ConfigPath, ConfigReloadingEvent,
    ConfigUnloadingEvent, ConsoleLevel, Flow, GuiLayerPreEvent, Hooks, HostSide, IPayloadContext,
    IPayloadHandler, LevelRandomHost, LivingDamagePostEvent, PayloadBytes, PayloadHandleError,
    PayloadId, PlayerLoggedInEvent, PlayerRef, RegisterConfigsEvent, Registrar,
    RegistrationContext, ServerHost, ServerTickEvent, ServerTickPhase, Text,
};

mod own_names;

const MOD_ID: &str = "travelers_titles";

/// Per-save visited sets, under `<world>/horizon-mod-data/travelers_titles/`.
const VISITED_FILE: &str = "visited.txt";

/// The optional play-phase channel a server with this mod uses to tell a
/// client with this mod that it is present. `side = "client"` mods are not
/// in the engine's join-time `horizon:mod_list`; this payload is how the
/// client tells "the server has Traveler's Titles, so it will send titles"
/// from "the server does not, so draw biome/dimension titles locally".
const SERVER_PRESENT_PAYLOAD: &str = "travelers_titles:server_present";
/// Exact version of [`SERVER_PRESENT_PAYLOAD`]. Keep it stable: both peers
/// must declare the same value when both have the mod.
const SERVER_PRESENT_VERSION: &str = "1";

/// Client ticks after login before the local fallback starts. A server with
/// this mod sends the presence payload right after the player joins; waiting
/// briefly means its server-side titles are never doubled by local ones.
const LOCAL_GRACE_TICKS: u64 = 40;

/// Most titles that can wait behind the one on screen. A burst of entries
/// keeps the newest ones.
const QUEUE_LIMIT: usize = 8;

/// Vanilla draws the big title at 4x and the subtitle at 2x
/// (`Hud.extractTitle`). Long biome/structure names are scaled down on the
/// client so they stay inside the screen (see `fit_title_scales`).
const TITLE_SCALE: f32 = 4.0;
const SUBTITLE_SCALE: f32 = 2.0;

const SUBTITLE_BIOME_KEY: &str = "travelers_titles.subtitle.biome";
const SUBTITLE_BIOME_FALLBACK: &str = "Biome";
const SUBTITLE_STRUCTURE_KEY: &str = "travelers_titles.subtitle.structure";
const SUBTITLE_STRUCTURE_FALLBACK: &str = "Structure";
const SUBTITLE_DIMENSION_KEY: &str = "travelers_titles.subtitle.dimension";
const SUBTITLE_DIMENSION_FALLBACK: &str = "Dimension";

/// Written to `serverconfig/travelers_titles-server.toml` (or
/// `config/travelers_titles-server.toml`) when no file exists yet. Every key
/// is `key = value`; an unknown key is ignored and a malformed value keeps
/// the default, so a partial file is fine.
const DEFAULT_CONFIG: &str = r##"# Traveler's Titles — server-side settings for one save.
# Created on first use at config/travelers_titles-server.toml; a file with the
# same name in <world>/serverconfig/ overrides it for that world. Changes are
# reloaded within about a second, no restart needed.
# Shows a localized big title and subtitle when you enter a new biome,
# structure or dimension.
#
# Behavior in short (see README):
# - Biomes and structures must be stayed in for dwell_ticks before they are
#   announced; leaving or switching restarts the timer.
# - While in combat (damage dealt or taken within combat_ticks), pending
#   biome/structure titles are cancelled; after combat you must stay another
#   dwell_ticks in that biome/structure. Taking/dealing damage again restarts
#   the timer.
# - A cancelled title is not written to visited and does not use up the
#   chance to announce it; only a title that was actually sent is recorded.
# - Dimension titles ignore dwell and combat and are queued as soon as the
#   dimension changes (still spaced by the queue gap).

# Whether each biome/structure/dimension is shown only once per save and
# player (recorded only after the title was actually sent).
# Default false: every entry can be announced again, but the same one is not
# repeated within cooldown_ticks. Set true for the old behavior: once per save,
# per player, per biome/structure/dimension (cooldown ignored).
first_time_only = false

# How many ticks after announcing a biome/structure/dimension it must not be
# repeated (also when re-entering). Default 12000 ticks = 600 seconds = 10
# minutes (20 ticks = 1 second; 0..6000000 supported).
# Set 0 to disable the cooldown: every re-entry may announce again (still
# subject to dwell, combat and gap). The cooldown uses real time and is stored
# in visited.txt, so it survives leaving and reopening the world; ignored
# while first_time_only = true.
cooldown_ticks = 12000

# Master switches for biome / structure / dimension titles.
show_biomes = true
show_structures = true
show_dimensions = true

# Whether vanilla (minecraft:) biomes and structures also get titles.
# Set false to show only modded biomes/structures (for example a worldgen mod
# installed locally).
show_vanilla_biomes = true
show_vanilla_structures = true

# How many game ticks to stay in a biome or structure before announcing it
# (20 ticks = 1 second). Default 100 = 5 seconds, so merely crossing a border
# does not cover the screen; leaving or switching restarts the timer.
# The old min_ticks key was removed and is ignored; 0 means no wait.
dwell_ticks = 100

# Combat window: damage dealt or taken less than this many ticks ago counts as
# in combat. Default 160 = 8 seconds. Biome/structure titles are deferred while
# in combat and need another dwell_ticks in the target after combat ends;
# taking/dealing damage again restarts the timer. Set 0 to disable the combat
# check. Dimension titles are not affected.
combat_ticks = 160

# Extra ticks between the end of one title and the next queued title.
gap_ticks = 10

# Fade-in, stay and fade-out durations in ticks; the defaults 10/70/20 are the
# vanilla /title timings: 0.5 s / 3.5 s / 1.0 s.
fade_in = 10
stay = 70
fade_out = 20

# Note: Horizon 0.2 does not export TextStyle (a mod cannot construct a
# TextStyle for Text::with_style), so the title color is fixed to vanilla's
# default white with shadow and cannot be configured here; see README.

# Write a line `[travelers_titles] title ...` to the server log for every title
# that is actually sent, for troubleshooting.
log_titles = true

# Debug: log biome and structures_at results when the block under the player
# changes, and log combat/enqueue/cancel events (for structure detection and
# timing investigations).
log_probe = false
"##;

/// Written to `config/travelers_titles-client.toml` when no file exists yet.
/// These settings apply only while the local fallback is active: the server
/// does not have Traveler's Titles, so the client draws biome and dimension
/// titles from its own copy of the world. A server with the mod uses
/// `travelers_titles-server.toml` (per world) instead.
///
/// The local fallback cannot show structures (structure starts are not sent to
/// clients), and its visited/cooldown list is kept in memory for this game
/// session only; combat defers titles from damage and attacks the client sees.
const DEFAULT_CLIENT_CONFIG: &str = r##"# Traveler's Titles — client-side fallback settings.
# Created at config/travelers_titles-client.toml. These settings apply only
# when the server does NOT have Traveler's Titles: the mod then shows biome
# and dimension titles on your screen from your own game's data. Structure
# titles need the mod on the server and use travelers_titles-server.toml there.
#
# Local fallback limits: no structure titles; the visited/cooldown list is
# kept for this game session only (not saved into the world); combat defers
# titles only for damage and attacks this client sees.

# Whether each biome or dimension is shown only once per game session.
# Default false: every entry can be announced again, but the same one is not
# repeated within cooldown_ticks (remembered for this session only).
first_time_only = false

# How many ticks after announcing a biome or dimension it must not be repeated
# (default 12000 ticks = 10 minutes; 0 disables the cooldown). Ignored while
# first_time_only = true. The server-side mode persists this per save.
cooldown_ticks = 12000

# Master switches for biome and dimension titles in local fallback mode.
show_biomes = true
show_dimensions = true

# Whether vanilla (minecraft:) biomes also get titles.
show_vanilla_biomes = true

# Ticks to stay in a biome before announcing it (20 ticks = 1 second).
# Default 100 = 5 seconds; leaving or switching restarts the timer.
dwell_ticks = 100

# Combat window: damage or attacks the client sees within this many ticks
# defer biome titles; after combat, stay another dwell_ticks. Default 160 = 8
# seconds; 0 disables the check. Dimension titles are not affected.
combat_ticks = 160

# Extra ticks between the end of one title and the next queued title.
gap_ticks = 10

# Fade-in, stay and fade-out durations in ticks; the defaults 10/70/20 are the
# vanilla /title timings (0.5 s / 3.5 s / 1.0 s).
fade_in = 10
stay = 70
fade_out = 20
"##;

#[derive(Clone, Debug)]
struct ConfigValues {
    first_time_only: bool,
    cooldown_ticks: u64,
    show_biomes: bool,
    show_structures: bool,
    show_dimensions: bool,
    show_vanilla_biomes: bool,
    show_vanilla_structures: bool,
    dwell_ticks: u64,
    combat_ticks: u64,
    gap_ticks: u64,
    fade_in: i32,
    stay: i32,
    fade_out: i32,
    log_titles: bool,
    log_probe: bool,
}

impl Default for ConfigValues {
    fn default() -> Self {
        Self {
            first_time_only: false,
            cooldown_ticks: 12_000,
            show_biomes: true,
            show_structures: true,
            show_dimensions: true,
            show_vanilla_biomes: true,
            show_vanilla_structures: true,
            dwell_ticks: 100,
            combat_ticks: 160,
            gap_ticks: 10,
            fade_in: 10,
            stay: 70,
            fade_out: 20,
            log_titles: true,
            log_probe: false,
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn parse_value(raw: &str) -> &str {
    let value = raw.trim();
    if let Some(rest) = value.strip_prefix('"') {
        // Quoted: take up to the closing quote, so a `#` inside stays.
        rest.split('"').next().unwrap_or("")
    } else {
        // Unquoted: an inline `#` starts a comment.
        value.split('#').next().unwrap_or("").trim()
    }
}

fn parse_bool(value: &str, fallback: bool) -> bool {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "yes" | "on" | "1" => true,
        "false" | "no" | "off" | "0" => false,
        _ => fallback,
    }
}

fn parse_config(text: &str) -> ConfigValues {
    let mut config = ConfigValues::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some((key, raw)) = line.split_once('=') else {
            continue;
        };
        let value = parse_value(raw);
        match key.trim() {
            "first_time_only" => config.first_time_only = parse_bool(value, config.first_time_only),
            "cooldown_ticks" => {
                if let Ok(v) = value.trim().parse::<u64>() {
                    config.cooldown_ticks = v.min(6_000_000);
                }
            }
            "show_biomes" => config.show_biomes = parse_bool(value, config.show_biomes),
            "show_structures" => config.show_structures = parse_bool(value, config.show_structures),
            "show_dimensions" => config.show_dimensions = parse_bool(value, config.show_dimensions),
            "show_vanilla_biomes" => {
                config.show_vanilla_biomes = parse_bool(value, config.show_vanilla_biomes)
            }
            "show_vanilla_structures" => {
                config.show_vanilla_structures = parse_bool(value, config.show_vanilla_structures)
            }
            "dwell_ticks" => {
                if let Ok(v) = value.trim().parse::<u64>() {
                    config.dwell_ticks = v.min(1200);
                }
            }
            "combat_ticks" => {
                if let Ok(v) = value.trim().parse::<u64>() {
                    config.combat_ticks = v.min(1200);
                }
            }
            // Deprecated in 0.2.0: the old short border-debounce key is
            // deliberately ignored, never used as an alias for dwell_ticks.
            // An old config with `min_ticks = 5` therefore keeps the new
            // 5-second default instead of silently shortening the dwell.
            "min_ticks" => {}
            "gap_ticks" => {
                if let Ok(v) = value.trim().parse::<u64>() {
                    config.gap_ticks = v.min(600);
                }
            }
            "fade_in" => {
                if let Ok(v) = value.trim().parse::<i32>() {
                    config.fade_in = v.clamp(0, 600);
                }
            }
            "stay" => {
                if let Ok(v) = value.trim().parse::<i32>() {
                    config.stay = v.clamp(0, 1200);
                }
            }
            "fade_out" => {
                if let Ok(v) = value.trim().parse::<i32>() {
                    config.fade_out = v.clamp(0, 600);
                }
            }
            "log_titles" => config.log_titles = parse_bool(value, config.log_titles),
            "log_probe" => config.log_probe = parse_bool(value, config.log_probe),
            _ => {}
        }
    }
    config
}

/// Ticks from one title's start until the next queued title may start.
fn title_span(config: &ConfigValues) -> u64 {
    let duration =
        config.fade_in.max(0) as u64 + config.stay.max(0) as u64 + config.fade_out.max(0) as u64;
    (duration + config.gap_ticks).max(1)
}

/// When the current combat period ends, or 0 when combat is disabled or no
/// hit was recorded. A player is in combat while `now < combat_end`.
fn combat_end(last_combat: u64, config: &ConfigValues) -> u64 {
    if config.combat_ticks == 0 || last_combat == 0 {
        0
    } else {
        last_combat.saturating_add(config.combat_ticks)
    }
}

fn in_combat(now: u64, last_combat: u64, config: &ConfigValues) -> bool {
    config.combat_ticks > 0
        && last_combat != 0
        && now.saturating_sub(last_combat) < config.combat_ticks
}

/// The tick at which a stay that began at `since` may be announced:
/// `max(stay start, combat end) + dwell_ticks`. Combat end is 0 without a
/// recorded hit (or when combat is disabled), so this reduces to
/// `since + dwell_ticks`. A new hit moves combat end forward and therefore
/// pushes the eligible tick forward again.
fn eligible_at(since: u64, last_combat: u64, config: &ConfigValues) -> u64 {
    since
        .max(combat_end(last_combat, config))
        .saturating_add(config.dwell_ticks)
}

// ---------------------------------------------------------------------------
// Names: translation keys, English fallbacks and subtlety around structure IDs
// ---------------------------------------------------------------------------

fn split_id(id: &str) -> (&str, &str) {
    id.split_once(':').unwrap_or(("minecraft", id))
}

fn is_vanilla(id: &str) -> bool {
    split_id(id).0 == "minecraft"
}

/// `biome.<namespace>.<path>` / `structure.<namespace>.<path>`.
///
/// Mods' own lang files and Minecraft's use the raw path, so a cave biome
/// `example:cave/andesite_caves` is `biome.example.cave/andesite_caves` and
/// `example:underground/giant_bee_hive` is
/// `structure.example.underground/giant_bee_hive`.
fn key_for(prefix: &str, id: &str) -> String {
    let (namespace, path) = split_id(id);
    format!("{prefix}.{namespace}.{path}")
}

fn biome_key(id: &str) -> String {
    key_for("biome", id)
}

fn structure_key(id: &str) -> String {
    key_for("structure", id)
}

fn dimension_key(id: &str) -> String {
    key_for("travelers_titles.dimension", id)
}

fn title_case_words(path: &str) -> String {
    let mut out = String::new();
    for word in path.split('_').filter(|word| !word.is_empty()) {
        if !out.is_empty() {
            out.push(' ');
        }
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

/// English fallback for a biome when the selected language has no entry:
/// this mod's own English name for the id when it has one (modded biomes are
/// referenced by id), otherwise a name derived from the last path segment, so
/// `example:cave/andesite_caves` reads "Andesite Caves".
fn english_biome_name(id: &str) -> String {
    if let Some(name) = own_names::biome(id) {
        return name.to_owned();
    }
    let (_, path) = split_id(id);
    let last = path.rsplit('/').next().unwrap_or(path);
    title_case_words(last)
}

/// English fallback for a structure when the selected language has no entry:
/// this mod's own English name for the id when it has one (the 52 vanilla
/// structures and the modded structures, referenced by id), otherwise a name
/// derived from the path: `underground/...` structures by their last segment
/// ("Giant Bee Hive"), `abandoned_camp/alpine_highlands` by its first
/// ("Abandoned Camp").
fn english_structure_name(id: &str) -> String {
    if let Some(name) = own_names::structure(id) {
        return name.to_owned();
    }
    let (_, path) = split_id(id);
    let segment = if let Some(rest) = path.strip_prefix("underground/") {
        rest
    } else {
        path.split('/').next().unwrap_or(path)
    };
    title_case_words(segment)
}

fn english_dimension_name(id: &str) -> String {
    match id {
        "minecraft:overworld" => "Overworld".to_owned(),
        "minecraft:the_nether" => "The Nether".to_owned(),
        "minecraft:the_end" => "The End".to_owned(),
        _ => {
            let (namespace, path) = split_id(id);
            let name = title_case_words(path);
            if namespace == "minecraft" {
                name
            } else {
                format!("{namespace}: {name}")
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Per-player queue and visited state
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct QueuedTitle {
    /// Translation key, e.g. `biome.example.basalt_cliffs`.
    key: String,
    /// English text used when no loaded language defines `key`.
    fallback: String,
    subtitle_key: &'static str,
    subtitle_fallback: &'static str,
    /// For the log line only.
    kind: &'static str,
    id: String,
    /// For a structure title: the other candidates in the same entry burst
    /// that are suppressed once this title is actually shown. Marking them
    /// happens at emit time, so a cancelled title does not consume them.
    skip_with: Vec<String>,
}

impl QueuedTitle {
    fn biome(id: &str) -> Self {
        Self {
            key: biome_key(id),
            fallback: english_biome_name(id),
            subtitle_key: SUBTITLE_BIOME_KEY,
            subtitle_fallback: SUBTITLE_BIOME_FALLBACK,
            kind: "biome",
            id: id.to_owned(),
            skip_with: Vec::new(),
        }
    }

    fn structure(id: &str, skip_with: Vec<String>) -> Self {
        Self {
            key: structure_key(id),
            fallback: english_structure_name(id),
            subtitle_key: SUBTITLE_STRUCTURE_KEY,
            subtitle_fallback: SUBTITLE_STRUCTURE_FALLBACK,
            kind: "structure",
            id: id.to_owned(),
            skip_with,
        }
    }

    fn dimension(id: &str) -> Self {
        Self {
            key: dimension_key(id),
            fallback: english_dimension_name(id),
            subtitle_key: SUBTITLE_DIMENSION_KEY,
            subtitle_fallback: SUBTITLE_DIMENSION_FALLBACK,
            kind: "dimension",
            id: id.to_owned(),
            skip_with: Vec::new(),
        }
    }
}

fn enqueue(state: &mut PlayerState, title: QueuedTitle) {
    if state.queue.len() >= QUEUE_LIMIT {
        // Keep dimension titles (rare, immediate on dimension change) and
        // drop the oldest terrain title instead; only if the queue is all
        // dimensions does the oldest entry go.
        let drop_at = state
            .queue
            .iter()
            .position(|queued| queued.kind == "biome" || queued.kind == "structure")
            .unwrap_or(0);
        if let Some(dropped) = state.queue.remove(drop_at) {
            // A dropped biome title was never shown: let it be queued again
            // once there is room. Structure titles are only marked announced
            // at emit time, so nothing to undo for them.
            if dropped.kind == "biome" && dropped.id == state.biome {
                state.biome_announced = false;
            }
        }
    }
    state.queue.push_back(title);
}

/// Cancel every queued biome/structure title (combat start). Dimension titles
/// stay in the queue. A cancelled biome title does not consume the current
/// stay's chance: `biome_announced` is reset so it can be queued again once
/// the player has been out of combat for `dwell_ticks`. Structures are only
/// marked announced when their title is actually emitted.
fn cancel_terrain_titles(state: &mut PlayerState) -> Vec<QueuedTitle> {
    let mut removed = Vec::new();
    let mut kept = VecDeque::new();
    while let Some(title) = state.queue.pop_front() {
        if title.kind == "biome" || title.kind == "structure" {
            if title.kind == "biome" && title.id == state.biome {
                state.biome_announced = false;
            }
            removed.push(title);
        } else {
            kept.push_back(title);
        }
    }
    state.queue = kept;
    removed
}

/// Drop queued terrain titles that are no longer valid because the player left
/// the biome/structure. Must be called after `biome`/`structures` were updated.
/// Leaving never writes `visited` and never consumes the new stay's chance.
fn prune_left_terrain(state: &mut PlayerState) -> Vec<QueuedTitle> {
    let mut removed = Vec::new();
    let mut kept = VecDeque::new();
    while let Some(title) = state.queue.pop_front() {
        let keep = match title.kind {
            "biome" => title.id == state.biome,
            "structure" => state.structures.iter().any(|id| id == &title.id),
            _ => true,
        };
        if keep {
            kept.push_back(title);
        } else {
            if title.kind == "biome" && title.id == state.biome {
                state.biome_announced = false;
            }
            removed.push(title);
        }
    }
    state.queue = kept;
    removed
}

/// A hit seen by `living_damage_post`. It is resolved on the next server tick,
/// where the online players' entity ids are known.
#[derive(Clone, Copy, Debug)]
struct HitRecord {
    victim: i32,
    causing: i32,
    direct: i32,
    /// Server tick in which the hit hook ran (0 if before the first tick).
    tick: u64,
}

struct PlayerState {
    dimension: String,
    biome: String,
    biome_since: u64,
    biome_announced: bool,
    /// Structure ids at the player's feet now, sorted and unique.
    structures: Vec<String>,
    /// Tick each current structure was entered.
    entered: HashMap<String, u64>,
    /// Structures already considered during this stay (announced or skipped).
    structure_announced: HashSet<String>,
    /// The next tick a queued title may start.
    next_allowed: u64,
    queue: VecDeque<QueuedTitle>,
    /// Previous tick's combat state, for transition logging.
    was_in_combat: bool,
    /// Last block position logged by `log_probe`.
    last_probe: Option<[i32; 3]>,
}

impl PlayerState {
    fn new(dimension: &str, biome: &str, structures: Vec<String>, now: u64) -> Self {
        let entered = structures
            .iter()
            .map(|id| (id.clone(), now))
            .collect::<HashMap<_, _>>();
        Self {
            dimension: dimension.to_owned(),
            biome: biome.to_owned(),
            biome_since: now,
            biome_announced: false,
            structures,
            entered,
            structure_announced: HashSet::new(),
            next_allowed: 0,
            queue: VecDeque::new(),
            was_in_combat: false,
            last_probe: None,
        }
    }
}

/// Entities already announced per player, with the wall-clock time (Unix
/// milliseconds) of their last announcement. A timestamp of 0 means the entry
/// came from the old `v1` visited file (shown once, time unknown).
#[derive(Default)]
struct Visited {
    /// `"<dimension>|<biome id>"` -> last shown Unix ms.
    biomes: HashMap<String, u64>,
    /// `"<dimension>|<structure id>"` -> last shown Unix ms.
    structures: HashMap<String, u64>,
    /// `<dimension>` -> last shown Unix ms.
    dimensions: HashMap<String, u64>,
}

#[derive(Default)]
struct WorldState {
    /// Whether `visited.txt` was read for the current world.
    loaded: bool,
    /// Server ticks since the current world opened.
    tick: u64,
    players: HashMap<u128, PlayerState>,
    visited: HashMap<u128, Visited>,
    /// Server tick of the last damage taken or dealt per player; 0/absent means
    /// no hit yet. Kept here (not in `PlayerState`) so a hit is not lost on a
    /// tick where the player's level/position/biome read is temporarily
    /// unavailable (e.g. while switching game mode or teleporting).
    last_combat: HashMap<u128, u64>,
    /// `living_damage_post` hits waiting to be matched to players on the next
    /// tick. Bounded so a paused world cannot grow it without limit.
    pending_hits: VecDeque<HitRecord>,
}

/// Client-side record of the title currently on screen and its tick age.
/// Only used to fade a title this mod redraws scaled-down when it would
/// otherwise overflow the screen.
#[derive(Default)]
struct ClientTitleState {
    /// Resolved title + subtitle currently tracked, if any.
    current: Option<(String, Option<String>)>,
    /// Client ticks the current title has been on screen.
    age: u32,
    /// Observed lifetime (ticks) of the previous title; 0 when none has
    /// finished yet. A remote server may configure different fade/stay
    /// timings than this client's local config, so an observed lifetime is
    /// preferred once one is known.
    last_total: u32,
}

/// One title the local fallback is drawing on this client.
#[derive(Clone, Debug)]
struct LocalTitle {
    title: QueuedTitle,
    /// Client ticks since the title started.
    age: u64,
    /// Lifetime in ticks (`fade_in + stay + fade_out`).
    total: u64,
}

/// Client-side detection and display state for the fallback used when the
/// server does not have this mod: biome and dimension titles are worked out
/// from the client's own copy of the world and drawn locally. Structure
/// starts are only available on the server, so there are no structure titles
/// in this mode; the visited/cooldown record is in memory for this connection.
#[derive(Default)]
struct LocalState {
    /// Client ticks since the play login; the fallback starts after
    /// [`LOCAL_GRACE_TICKS`] so a server with this mod can answer first.
    ticks_since_login: u64,
    /// Client ticks counted while in a world and not paused (the local clock
    /// for dwell, combat, cooldown and title lifetime).
    ticks: u64,
    initialized: bool,
    dimension: String,
    biome: String,
    biome_since: u64,
    biome_announced: bool,
    /// Local tick of the last damage or attack the client saw on the player.
    last_combat: u64,
    queue: VecDeque<QueuedTitle>,
    active: Option<LocalTitle>,
    next_allowed: u64,
    /// Cooldown record by `"b|<dimension>|<biome>"` or `"d|<dimension>"`,
    /// storing the local tick at which that title was started.
    seen: HashMap<String, u64>,
}

impl LocalState {
    fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Receives the server's presence marker. The flag is shared with the client
/// hooks, which then leave all title work to the server side.
struct ServerPresentHandler(Arc<AtomicBool>);

impl IPayloadHandler for ServerPresentHandler {
    fn handle(
        &self,
        _payload: PayloadBytes,
        _context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        self.0.store(true, Ordering::Release);
        Ok(())
    }
}

struct TravelersTitles {
    config: Mutex<ConfigValues>,
    client_config: Mutex<ConfigValues>,
    state: Mutex<WorldState>,
    client_title: Mutex<ClientTitleState>,
    local: Mutex<LocalState>,
    /// Set by [`ServerPresentHandler`]: the server also runs this mod, so it
    /// owns title detection (including structures) and the client only draws.
    server_present: Arc<AtomicBool>,
}

impl Default for TravelersTitles {
    fn default() -> Self {
        Self {
            config: Mutex::new(ConfigValues::default()),
            client_config: Mutex::new(ConfigValues::default()),
            state: Mutex::new(WorldState::default()),
            client_title: Mutex::new(ClientTitleState::default()),
            local: Mutex::new(LocalState::default()),
            server_present: Arc::new(AtomicBool::new(false)),
        }
    }
}

fn visited_path() -> Option<ConfigPath> {
    ConfigPath::new(VISITED_FILE).ok()
}

fn load_visited(host: &dyn ServerHost, state: &mut WorldState) {
    let Some(path) = visited_path() else {
        return;
    };
    let Ok(bytes) = host.world_data_files().read(&path) else {
        return;
    };
    let text = String::from_utf8_lossy(&bytes);
    for line in text.lines() {
        // `v1`: `<uuid> <b|s|d> <key>`; `v2`: `<uuid> <b|s|d> <key> <unix_ms>`.
        // Old lines load with time 0 (shown once, time unknown).
        let mut parts = line.split(' ');
        let Some(uuid) = parts.next().and_then(|part| part.parse::<u128>().ok()) else {
            continue;
        };
        let Some(kind) = parts.next() else {
            continue;
        };
        let Some(key) = parts.next() else {
            continue;
        };
        let shown_ms = parts
            .next()
            .and_then(|part| part.parse::<u64>().ok())
            .unwrap_or(0);
        let entry = state.visited.entry(uuid).or_default();
        match kind {
            "b" => {
                entry.biomes.insert(key.to_owned(), shown_ms);
            }
            "s" => {
                entry.structures.insert(key.to_owned(), shown_ms);
            }
            "d" => {
                entry.dimensions.insert(key.to_owned(), shown_ms);
            }
            _ => {}
        }
    }
}

fn save_visited(host: &dyn ServerHost, state: &WorldState) {
    let Some(path) = visited_path() else {
        return;
    };
    let mut out = String::from("v2\n");
    let mut uuids: Vec<u128> = state.visited.keys().copied().collect();
    uuids.sort_unstable();
    for uuid in uuids {
        let Some(entry) = state.visited.get(&uuid) else {
            continue;
        };
        let mut rows: Vec<(char, &str, u64)> = Vec::new();
        for (key, shown_ms) in &entry.biomes {
            rows.push(('b', key, *shown_ms));
        }
        for (key, shown_ms) in &entry.structures {
            rows.push(('s', key, *shown_ms));
        }
        for (key, shown_ms) in &entry.dimensions {
            rows.push(('d', key, *shown_ms));
        }
        rows.sort_unstable();
        for (kind, key, shown_ms) in rows {
            out.push_str(&format!("{uuid} {kind} {key} {shown_ms}\n"));
        }
    }
    if let Err(error) = host.world_data_files().write(&path, out.as_bytes()) {
        let _ = host.messages().console_log(
            MOD_ID,
            ConsoleLevel::Warn,
            &format!("visited data write failed: {error:?}"),
        );
    }
}

fn emit_title(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    title: &QueuedTitle,
    config: &ConfigValues,
    now: u64,
) -> bool {
    let main = Text::translate_with_fallback(title.key.clone(), title.fallback.clone(), Vec::new());
    let sub =
        Text::translate_with_fallback(title.subtitle_key, title.subtitle_fallback, Vec::new());
    let _ = player.title_times(host, config.fade_in, config.stay, config.fade_out);
    let _ = player.subtitle(host, sub);
    let shown = player.title(host, main).unwrap_or(false);
    if shown && config.log_titles {
        let line = format!(
            "title player={:x} kind={} id={} key={} at={}",
            player.uuid(),
            title.kind,
            title.id,
            title.key,
            now
        );
        let _ = host
            .messages()
            .console_log(MOD_ID, ConsoleLevel::Info, &line);
    }
    shown
}

fn log_queue(
    host: &dyn ServerHost,
    config: &ConfigValues,
    uuid: u128,
    title: &QueuedTitle,
    now: u64,
) {
    if !config.log_probe {
        return;
    }
    let line = format!(
        "queue player={:x} kind={} id={} key={} at={}",
        uuid, title.kind, title.id, title.key, now
    );
    let _ = host
        .messages()
        .console_log(MOD_ID, ConsoleLevel::Info, &line);
}

fn log_cancelled(
    host: &dyn ServerHost,
    config: &ConfigValues,
    uuid: u128,
    removed: &[QueuedTitle],
    reason: &str,
) {
    if !config.log_probe {
        return;
    }
    for title in removed {
        let line = format!(
            "cancel player={:x} kind={} id={} reason={}",
            uuid, title.kind, title.id, reason
        );
        let _ = host
            .messages()
            .console_log(MOD_ID, ConsoleLevel::Info, &line);
    }
}

/// Wall-clock time in Unix milliseconds, 0 when the system clock is before
/// the Unix epoch (never blocks a title then: see `history_blocks`).
fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis().min(u128::from(u64::MAX)) as u64)
        .unwrap_or(0)
}

/// Configured repeat cooldown in milliseconds (`cooldown_ticks` at 20 TPS).
fn cooldown_ms(config: &ConfigValues) -> u64 {
    config.cooldown_ticks.saturating_mul(50)
}

/// Whether an entry last shown at `last_shown_ms` must be skipped now.
///
/// * never shown -> not blocked;
/// * `first_time_only` -> any recorded entry blocks forever;
/// * legacy `v1` entry (time 0) -> not blocked under the new repeat default
///   (it was shown once before the cooldown feature existed; let it announce
///   again and record a real timestamp);
/// * otherwise blocked while `now - last_shown < cooldown_ticks` (0 disables
///   the cooldown).
fn history_blocks(last_shown_ms: Option<&u64>, now_ms: u64, config: &ConfigValues) -> bool {
    let Some(&last) = last_shown_ms else {
        return false;
    };
    if config.first_time_only {
        return true;
    }
    if last == 0 || config.cooldown_ticks == 0 {
        return false;
    }
    now_ms.saturating_sub(last) < cooldown_ms(config)
}

/// [`history_blocks`] for the local fallback: its clock is client ticks and
/// its record lives for the current game session only.
fn local_history_blocks(
    last_shown_tick: Option<u64>,
    now_tick: u64,
    config: &ConfigValues,
) -> bool {
    let Some(last) = last_shown_tick else {
        return false;
    };
    if config.first_time_only {
        return true;
    }
    if config.cooldown_ticks == 0 {
        return false;
    }
    now_tick.saturating_sub(last) < config.cooldown_ticks
}

/// Queue a local-fallback title, keeping dimension titles and dropping the
/// oldest terrain title when the queue is full (the server queue's policy).
fn local_enqueue(state: &mut LocalState, title: QueuedTitle) {
    if state.queue.len() >= QUEUE_LIMIT {
        let drop_at = state
            .queue
            .iter()
            .position(|queued| queued.kind == "biome" || queued.kind == "structure")
            .unwrap_or(0);
        if let Some(dropped) = state.queue.remove(drop_at)
            && dropped.kind == "biome"
            && dropped.id == state.biome
        {
            state.biome_announced = false;
        }
    }
    state.queue.push_back(title);
}

/// Drop queued terrain titles on combat start in the local fallback; a biome
/// title that never started does not consume the stay's chance.
fn local_cancel_terrain(state: &mut LocalState) -> Vec<QueuedTitle> {
    let mut removed = Vec::new();
    let mut kept = VecDeque::new();
    while let Some(title) = state.queue.pop_front() {
        if title.kind == "biome" || title.kind == "structure" {
            if title.kind == "biome" && title.id == state.biome {
                state.biome_announced = false;
            }
            removed.push(title);
        } else {
            kept.push_back(title);
        }
    }
    state.queue = kept;
    removed
}

/// The structures at `pos`, sorted and unique. `None` when the level cannot
/// answer right now (unloaded chunk or a generator without starts), so the
/// caller keeps its previous view instead of treating it as leaving.
fn structures_at(
    host: &dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
) -> Option<Vec<String>> {
    let list = level.structures_at(host, pos)?;
    let mut ids: Vec<String> = list.into_iter().map(|found| found.structure).collect();
    ids.sort();
    ids.dedup();
    Some(ids)
}

/// Scales for a title and subtitle that would otherwise run off the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
struct FittedScales {
    title: f32,
    subtitle: f32,
}

/// Fit the vanilla title (4x) and subtitle (2x) into `screen_width` GUI
/// pixels. Returns `None` when the vanilla sizes already fit and the vanilla
/// title layer can draw unchanged. The margin keeps a small gap to the screen
/// edge (about 2% of the width, clamped to 4..12 GUI pixels) so the text
/// shadow does not touch the edge.
fn fit_title_scales(
    screen_width: f32,
    title_width: f32,
    subtitle_width: f32,
) -> Option<FittedScales> {
    if !screen_width.is_finite() || screen_width <= 0.0 {
        return None;
    }
    let margin = (screen_width * 0.02).clamp(4.0, 12.0);
    let available = (screen_width - margin * 2.0).max(1.0);
    let title_width = if title_width.is_finite() {
        title_width.max(0.0)
    } else {
        0.0
    };
    let subtitle_width = if subtitle_width.is_finite() {
        subtitle_width.max(0.0)
    } else {
        0.0
    };
    if title_width * TITLE_SCALE <= available && subtitle_width * SUBTITLE_SCALE <= available {
        return None;
    }
    let title = if title_width > 0.0 {
        (available / title_width).min(TITLE_SCALE)
    } else {
        TITLE_SCALE
    };
    let fitted_subtitle = if subtitle_width > 0.0 {
        (available / subtitle_width).min(SUBTITLE_SCALE)
    } else {
        SUBTITLE_SCALE
    };
    // Keep the vanilla 2:1 hierarchy between title and subtitle: if the title
    // had to shrink, the subtitle shrinks with it instead of ending up larger
    // than the main title (a very long name can scale the title below 2x).
    let subtitle = fitted_subtitle.min(title * (SUBTITLE_SCALE / TITLE_SCALE));
    Some(FittedScales { title, subtitle })
}

/// Vanilla's title fade alpha (`Hud.extractTitle`): `elapsed` ticks since the
/// title appeared, fading in over `fade_in` and out over the last `fade_out`
/// of a `total`-tick lifetime. If the title is still on screen after the
/// estimate runs out (a different title source with its own timings), keep it
/// visible instead of blanking it.
fn title_fade_alpha(elapsed: f32, fade_in: f32, fade_out: f32, total: f32) -> u32 {
    let elapsed = elapsed.max(0.0);
    let total = total.max(1.0);
    let fade_in = fade_in.max(0.0);
    let fade_out = fade_out.max(0.0);
    let alpha = if fade_in > 0.0 && elapsed < fade_in {
        elapsed * 255.0 / fade_in
    } else if fade_out > 0.0 && elapsed > total - fade_out {
        if elapsed > total + 1.0 {
            255.0
        } else {
            (total - elapsed).max(0.0) * 255.0 / fade_out
        }
    } else {
        255.0
    };
    alpha.clamp(0.0, 255.0) as u32
}

impl TravelersTitles {
    fn reset_local(&self) {
        lock(&self.local).reset();
    }

    /// Local fallback: biome and dimension titles from the client's own copy
    /// of the world, used while the server has not said it runs this mod.
    /// Structure starts are not sent to clients, so there are no structure
    /// titles here; a server with this mod sends them.
    fn client_tick_local(&self, host: &mut dyn ClientHost) {
        if self.server_present.load(Ordering::Acquire) {
            self.reset_local();
            return;
        }
        if host.is_paused() {
            return;
        }
        let server_title_showing = host
            .client_session()
            .client_titles()
            .is_some_and(|titles| titles.title.is_some());
        let config = lock(&self.client_config).clone();
        let mut local = lock(&self.local);
        local.ticks_since_login = local.ticks_since_login.saturating_add(1);
        if local.ticks_since_login < LOCAL_GRACE_TICKS {
            return;
        }
        local.ticks = local.ticks.saturating_add(1);
        let now = local.ticks;

        // Age the title on screen. A server title (for example from /title)
        // holds ours until it clears instead of being covered by it.
        if !server_title_showing {
            let finished = local
                .active
                .as_ref()
                .is_some_and(|active| active.age + 1 >= active.total);
            if finished {
                local.active = None;
            } else if let Some(active) = local.active.as_mut() {
                active.age += 1;
            }
        }

        let Some(player) = host.local_player() else {
            return;
        };
        let Some(position) = player.entity().position(host) else {
            return;
        };
        if !position.iter().all(|value| value.is_finite()) {
            return;
        }
        let Some(dimension) = player.dimension(host).map(|id| id.to_string()) else {
            return;
        };
        if dimension.is_empty() {
            return;
        }
        let block = [
            position[0].floor() as i32,
            position[1].floor() as i32,
            position[2].floor() as i32,
        ];
        let Some(level) = host.level(&dimension) else {
            return;
        };
        let Some(biome) = level.client_biome(host, block) else {
            return;
        };

        if !local.initialized {
            local.initialized = true;
            local.dimension = dimension;
            local.biome = biome;
            local.biome_since = now;
            local.biome_announced = false;
        } else if local.dimension != dimension {
            local.dimension = dimension;
            local.biome = biome;
            local.biome_since = now;
            local.biome_announced = false;
            // A biome title queued for the old dimension is no longer valid.
            local.queue.retain(|queued| queued.kind != "biome");
            if config.show_dimensions {
                let key = format!("d|{}", local.dimension);
                let seen = local.seen.get(&key).copied();
                if !local_history_blocks(seen, now, &config) {
                    let title = QueuedTitle::dimension(&local.dimension);
                    local_enqueue(&mut local, title);
                }
            }
        } else if local.biome != biome {
            local.biome = biome;
            local.biome_since = now;
            local.biome_announced = false;
            // Leaving a biome drops a still-queued title for the old one; its
            // chance is not consumed, and the new stay needs its own dwell.
            let current = local.biome.clone();
            local
                .queue
                .retain(|queued| queued.kind != "biome" || queued.id == current);
        }

        let last_combat = local.last_combat;
        if in_combat(now, last_combat, &config) {
            local_cancel_terrain(&mut local);
        }

        // Biome title after dwell and outside combat.
        if !local.biome_announced
            && !local.biome.is_empty()
            && now >= eligible_at(local.biome_since, last_combat, &config)
        {
            local.biome_announced = true;
            let wanted =
                config.show_biomes && (!is_vanilla(&local.biome) || config.show_vanilla_biomes);
            if wanted {
                let key = format!("b|{}|{}", local.dimension, local.biome);
                let seen = local.seen.get(&key).copied();
                if !local_history_blocks(seen, now, &config) {
                    let title = QueuedTitle::biome(&local.biome);
                    local_enqueue(&mut local, title);
                }
            }
        }

        if server_title_showing || local.active.is_some() || now < local.next_allowed {
            return;
        }
        let Some(title) = local.queue.pop_front() else {
            return;
        };
        let total = (config.fade_in.max(0) as u64
            + config.stay.max(0) as u64
            + config.fade_out.max(0) as u64)
            .max(1);
        local.next_allowed = now.saturating_add(title_span(&config));
        let seen_key = match title.kind {
            "biome" => Some(format!("b|{}|{}", local.dimension, title.id)),
            "dimension" => Some(format!("d|{}", title.id)),
            _ => None,
        };
        if let Some(key) = seen_key {
            local.seen.insert(key, now);
        }
        local.active = Some(LocalTitle {
            title,
            age: 0,
            total,
        });
    }

    /// Draw the local fallback's title at the vanilla title layer's paint
    /// point. There is no server title in this mode, so both lines are drawn
    /// here at vanilla scales, or at the fitted scales when they would run
    /// past the screen edge.
    fn draw_local_title(&self, host: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        if self.server_present.load(Ordering::Acquire) {
            return Flow::Continue;
        }
        let Some(active) = lock(&self.local).active.clone() else {
            return Flow::Continue;
        };
        let main = Text::translate_with_fallback(
            active.title.key.clone(),
            active.title.fallback.clone(),
            Vec::new(),
        );
        let Ok(title_text) = host.text_string(&main) else {
            return Flow::Continue;
        };
        let Ok(title_width) = host.text_width(&main) else {
            return Flow::Continue;
        };
        let sub = Text::translate_with_fallback(
            active.title.subtitle_key,
            active.title.subtitle_fallback,
            Vec::new(),
        );
        let subtitle = match (host.text_string(&sub), host.text_width(&sub)) {
            (Ok(text), Ok(width)) => Some((text, width as f32)),
            _ => None,
        };
        let [screen_width, screen_height] = event.draw.size();
        let title_width = title_width as f32;
        let subtitle_width = subtitle.as_ref().map_or(0.0, |(_, width)| *width);
        let scales =
            fit_title_scales(screen_width, title_width, subtitle_width).unwrap_or(FittedScales {
                title: TITLE_SCALE,
                subtitle: SUBTITLE_SCALE,
            });
        let (fade_in, fade_out) = {
            let config = lock(&self.client_config);
            (config.fade_in.max(0) as f32, config.fade_out.max(0) as f32)
        };
        let elapsed = active.age as f32 + 0.5;
        let alpha = title_fade_alpha(elapsed, fade_in, fade_out, active.total as f32);
        if alpha > 0 {
            let center_x = (screen_width / 2.0).floor();
            let center_y = (screen_height / 2.0).floor();
            let color = (alpha << 24) | 0x00FF_FFFF;
            let x = center_x - title_width * scales.title / 2.0;
            let y = center_y - 10.0 * scales.title;
            event
                .draw
                .text_scaled(&title_text, [x, y], color, true, scales.title);
            if let Some((subtitle_text, subtitle_width)) = subtitle.as_ref() {
                let x = center_x - *subtitle_width * scales.subtitle / 2.0;
                let y = center_y + 5.0 * scales.subtitle;
                event
                    .draw
                    .text_scaled(subtitle_text, [x, y], color, true, scales.subtitle);
            }
        }
        Flow::Cancel
    }
}

#[mod_api::horizon_mod]
impl Hooks for TravelersTitles {
    /// Declare the optional play-phase presence marker. It is optional so a
    /// client with this mod still joins a server without it, and a server with
    /// this mod still admits clients without it (including vanilla clients).
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let mut payloads = r.payload_handlers();
        let mut optional = payloads.registrar(SERVER_PRESENT_VERSION).optional();
        optional.play_to_client(
            PayloadId(SERVER_PRESENT_PAYLOAD.to_owned()),
            Some(Arc::new(ServerPresentHandler(Arc::clone(
                &self.server_present,
            )))),
        );
    }

    fn register_configs(&self, _: HostSide<'_>, event: &mut RegisterConfigsEvent<'_>) {
        event
            .configs
            .push(Config::new(MOD_ID, ConfigKind::Server, DEFAULT_CONFIG));
        event.configs.push(Config::new(
            MOD_ID,
            ConfigKind::Client,
            DEFAULT_CLIENT_CONFIG,
        ));
    }

    /// A server with this mod tells a joining player's client that it is
    /// present: the client then leaves title detection and the structure
    /// queries to the server and only draws what it sends. A client without
    /// this mod (or an older one) does not declare the optional channel, so
    /// the send is refused harmlessly and the server's vanilla title packets
    /// still show the titles with their English fallback.
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        let Some(player) = host.player(event.player) else {
            return;
        };
        let id = PayloadId(SERVER_PRESENT_PAYLOAD.to_owned());
        let _ = player.send_payload(host, &id, PayloadBytes(Vec::new()));
    }

    /// Each new play connection starts with "server mode unknown": a server
    /// with the mod answers with the presence marker, and the local fallback
    /// starts only if none arrives.
    fn client_player_logging_in(&self, _: &mut dyn ClientHost, _: &mut ClientPlayerLoggingInEvent) {
        self.server_present.store(false, Ordering::Release);
        self.reset_local();
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        self.server_present.store(false, Ordering::Release);
        self.reset_local();
    }

    /// Local-fallback combat: the client gets the server's damage notice for
    /// every living entity it sees, so the local player as victim (any
    /// damage) or as causing/direct entity (melee, their arrow, ...) counts
    /// as a hit. This only feeds the local fallback; server mode uses
    /// `living_damage_post` on the server.
    fn client_living_hurt(&self, host: &mut dyn ClientHost, event: &mut ClientLivingHurtEvent) {
        if self.server_present.load(Ordering::Acquire) {
            return;
        }
        let Some(player) = host.local_player() else {
            return;
        };
        let local_entity = player.entity();
        let involved = event.entity == local_entity
            || event.causing_entity == Some(local_entity)
            || event.direct_entity == Some(local_entity);
        if !involved {
            return;
        }
        let mut local = lock(&self.local);
        // Tick 0 is "no hit" in `in_combat`; a hit before the first counted
        // tick still counts from the first tick after the grace period.
        local.last_combat = local.ticks.max(1);
    }

    /// Track the visible title on the client so a title that has to be redrawn
    /// smaller still fades in and out like vanilla's own layer; then run the
    /// local fallback when the server has not said it runs this mod.
    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        // No world on the title screen: nothing is being shown there.
        if host.clock().is_none() {
            let mut tracked = lock(&self.client_title);
            if tracked.current.is_some() {
                tracked.last_total = tracked.age.saturating_add(1);
            }
            tracked.current = None;
            tracked.age = 0;
            drop(tracked);
            self.reset_local();
            return;
        }
        let paused = host.is_paused();
        if let Some(titles) = host.client_session().client_titles() {
            let current = titles.title.as_ref().and_then(|title| {
                let title = host.text_string(title).ok()?;
                let subtitle = titles
                    .subtitle
                    .as_ref()
                    .map(|subtitle| host.text_string(subtitle).unwrap_or_default());
                Some((title, subtitle))
            });
            let mut tracked = lock(&self.client_title);
            if tracked.current == current {
                if current.is_some() && !paused {
                    tracked.age = tracked.age.saturating_add(1);
                }
            } else {
                if tracked.current.is_some() {
                    tracked.last_total = tracked.age.saturating_add(1);
                }
                tracked.current = current;
                tracked.age = 0;
            }
        } else {
            let mut tracked = lock(&self.client_title);
            if tracked.current.is_some() {
                tracked.last_total = tracked.age.saturating_add(1);
            }
            tracked.current = None;
            tracked.age = 0;
        }
        self.client_tick_local(host);
    }

    /// Replace the vanilla title layer only when the title or subtitle would
    /// overflow the screen: compute the rendered width first, then redraw both
    /// lines at reduced scales (see `fit_title_scales`) centered exactly where
    /// vanilla draws them. Titles that already fit are left to vanilla.
    fn gui_layer_pre(&self, host: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        if event.layer != "minecraft:title" {
            return Flow::Continue;
        }
        let Some(titles) = host.client_session().client_titles() else {
            return self.draw_local_title(host, event);
        };
        let Some(title) = titles.title.as_ref() else {
            return self.draw_local_title(host, event);
        };
        let Ok(title_text) = host.text_string(title) else {
            return Flow::Continue;
        };
        let Ok(title_width) = host.text_width(title) else {
            return Flow::Continue;
        };
        let subtitle = match titles.subtitle.as_ref() {
            Some(subtitle) => match (host.text_string(subtitle), host.text_width(subtitle)) {
                (Ok(text), Ok(width)) => Some((text, width as f32)),
                _ => None,
            },
            None => None,
        };
        let [screen_width, screen_height] = event.draw.size();
        let title_width = title_width as f32;
        let subtitle_width = subtitle.as_ref().map_or(0.0, |(_, width)| *width);
        let Some(scales) = fit_title_scales(screen_width, title_width, subtitle_width) else {
            return Flow::Continue;
        };

        // This frame is drawn here instead of by the vanilla layer, so apply
        // the same fade alpha from the tracked age. On the integrated server
        // the config is this world's; on a remote server an observed lifetime
        // is used once one has completed.
        let (fade_in, stay, fade_out) = {
            let config = lock(&self.config);
            (
                config.fade_in.max(0) as f32,
                config.stay.max(0) as f32,
                config.fade_out.max(0) as f32,
            )
        };
        let (elapsed, observed_total) = {
            let tracked = lock(&self.client_title);
            (tracked.age as f32 + 0.5, tracked.last_total)
        };
        let config_total = (fade_in + stay + fade_out).max(1.0);
        let total = if observed_total > 0 {
            observed_total as f32
        } else {
            config_total
        };
        let alpha = title_fade_alpha(elapsed, fade_in, fade_out, total);
        if alpha > 0 {
            let center_x = (screen_width / 2.0).floor();
            let center_y = (screen_height / 2.0).floor();
            let color = (alpha << 24) | 0x00FF_FFFF;
            let x = center_x - title_width * scales.title / 2.0;
            let y = center_y - 10.0 * scales.title;
            event
                .draw
                .text_scaled(&title_text, [x, y], color, true, scales.title);
            if let Some((subtitle_text, subtitle_width)) = subtitle.as_ref() {
                let x = center_x - *subtitle_width * scales.subtitle / 2.0;
                let y = center_y + 5.0 * scales.subtitle;
                event
                    .draw
                    .text_scaled(subtitle_text, [x, y], color, true, scales.subtitle);
            }
        }
        Flow::Cancel
    }

    /// A new world's server config was read. That is also our cue that a world
    /// opened, so drop the previous world's player and visited state; the next
    /// tick reads this world's `visited.txt`.
    fn config_loading(&self, _: HostSide<'_>, event: &mut ConfigLoadingEvent<'_>) {
        if event.config.mod_id != MOD_ID {
            return;
        }
        match event.config.kind {
            ConfigKind::Server => {
                *lock(&self.config) = parse_config(&event.config.text);
                *lock(&self.state) = WorldState::default();
            }
            ConfigKind::Client => {
                *lock(&self.client_config) = parse_config(&event.config.text);
            }
            _ => {}
        }
    }

    fn config_reloading(&self, _: HostSide<'_>, event: &mut ConfigReloadingEvent<'_>) {
        if event.config.mod_id != MOD_ID {
            return;
        }
        match event.config.kind {
            ConfigKind::Server => {
                *lock(&self.config) = parse_config(&event.config.text);
            }
            ConfigKind::Client => {
                *lock(&self.client_config) = parse_config(&event.config.text);
            }
            _ => {}
        }
    }

    /// A world's server config is dropped as its server stops: go back to the
    /// defaults so the next world or server starts without the old values.
    fn config_unloading(&self, _: &mut dyn ServerHost, event: &mut ConfigUnloadingEvent<'_>) {
        if event.config.mod_id == MOD_ID && event.config.kind == ConfigKind::Server {
            *lock(&self.config) = ConfigValues::default();
            *lock(&self.state) = WorldState::default();
        }
    }

    /// Record every hit on a living entity: victim and causing/direct entity
    /// ids. There is no player lookup on `LevelRandomHost`, so the hit waits
    /// for the next `server_tick`, where the online players' entity ids are
    /// known and `last_combat` is updated. A player counts as in combat when
    /// they are the victim (any damage, including fall/lava) or the causing
    /// entity (melee, their arrow's `causing`, etc.).
    fn living_damage_post(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePostEvent<'_>,
    ) {
        let mut guard = lock(&self.state);
        let at_tick = guard.tick;
        if guard.pending_hits.len() >= 1024 {
            guard.pending_hits.pop_front();
        }
        guard.pending_hits.push_back(HitRecord {
            victim: event.entity,
            causing: event.source.causing,
            direct: event.source.direct,
            tick: at_tick,
        });
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        let ServerTickPhase::ServerTickStart { world_running } = event.phase else {
            return;
        };
        if !world_running {
            return;
        }
        let config = lock(&self.config).clone();
        let mut guard = lock(&self.state);
        let state = &mut *guard;
        state.tick = state.tick.wrapping_add(1);
        let now = state.tick;
        if !state.loaded {
            load_visited(host, state);
            state.loaded = true;
        }

        let players = host.players().server_players();
        if players.is_empty() {
            state.players.clear();
            state.last_combat.clear();
            state.pending_hits.clear();
            return;
        }
        let online: HashSet<u128> = players.iter().map(|player| player.uuid()).collect();
        state.players.retain(|uuid, _| online.contains(uuid));

        // --- Resolve last tick's damage hits to players ------------------
        // `living_damage_post` only knows network entity ids; map them to the
        // online players here. `causing` covers melee and a player's arrow /
        // owned projectile; `direct` is included as a safety net. The victim
        // side covers all damage received, including environmental damage.
        let hits: Vec<HitRecord> = if config.combat_ticks > 0 {
            state.pending_hits.drain(..).collect()
        } else {
            state.pending_hits.clear();
            Vec::new()
        };
        let mut entity_owner: HashMap<u32, u128> = HashMap::new();
        for player in &players {
            let entity_id = player.entity().id();
            if entity_id != 0 {
                entity_owner.insert(entity_id, player.uuid());
            }
        }
        for hit in &hits {
            let hit_tick = if hit.tick == 0 { now } else { hit.tick };
            let mut affected: Vec<u128> = Vec::new();
            for raw in [hit.victim, hit.causing, hit.direct] {
                if raw > 0
                    && let Some(uuid) = entity_owner.get(&(raw as u32))
                    && !affected.contains(uuid)
                {
                    affected.push(*uuid);
                }
            }
            for uuid in &affected {
                let entry = state.last_combat.entry(*uuid).or_insert(0);
                *entry = (*entry).max(hit_tick);
            }
            if config.log_probe {
                for uuid in &affected {
                    let line = format!(
                        "hit player={:x} victim={} causing={} direct={} at={}",
                        uuid, hit.victim, hit.causing, hit.direct, hit_tick
                    );
                    let _ = host
                        .messages()
                        .console_log(MOD_ID, ConsoleLevel::Info, &line);
                }
            }
        }

        let mut dirty = false;
        let wall_now = unix_ms();
        for player in players {
            let uuid = player.uuid();
            let Some(level) = player.level(host) else {
                continue;
            };
            let Some(position) = player.entity().position(host) else {
                continue;
            };
            if !position.iter().all(|value| value.is_finite()) {
                continue;
            }
            let Some(dimension) = player.dimension(host).map(|id| id.to_string()) else {
                continue;
            };
            if dimension.is_empty() {
                continue;
            }
            let block = [
                position[0].floor() as i32,
                position[1].floor() as i32,
                position[2].floor() as i32,
            ];
            let Some(biome) = level.biome_at(host, block) else {
                continue;
            };
            let current_structures = structures_at(host, level, block);

            if config.log_probe {
                let probe_moved = state
                    .players
                    .get(&uuid)
                    .and_then(|previous| previous.last_probe)
                    != Some(block);
                if probe_moved {
                    let list = match &current_structures {
                        Some(ids) => format!("[{}]", ids.join(",")),
                        None => "unavailable".to_owned(),
                    };
                    let line = format!(
                        "probe player={:x} block={},{},{} biome={} structures={} at={}",
                        uuid, block[0], block[1], block[2], biome, list, now
                    );
                    let _ = host
                        .messages()
                        .console_log(MOD_ID, ConsoleLevel::Info, &line);
                }
            }

            let visited = state.visited.entry(uuid).or_default();
            let mut player_state = match state.players.remove(&uuid) {
                Some(mut previous) => {
                    if previous.dimension != dimension {
                        // A new dimension: start fresh (biome/structure dwell
                        // timers reset) and queue the dimension's own title.
                        // Combat memory follows the player; dimension titles
                        // are not delayed by dwell or combat.
                        let mut fresh = PlayerState::new(
                            &dimension,
                            &biome,
                            current_structures.clone().unwrap_or_default(),
                            now,
                        );
                        if config.show_dimensions {
                            let seen = visited.dimensions.get(&dimension).copied();
                            if !history_blocks(seen.as_ref(), wall_now, &config) {
                                let title = QueuedTitle::dimension(&dimension);
                                log_queue(host, &config, uuid, &title, now);
                                enqueue(&mut fresh, title);
                            }
                        }
                        fresh
                    } else {
                        if previous.biome != biome {
                            previous.biome = biome.clone();
                            previous.biome_since = now;
                            previous.biome_announced = false;
                        }
                        if let Some(current) = current_structures.as_ref()
                            && *current != previous.structures
                        {
                            let old: HashSet<&String> = previous.structures.iter().collect();
                            let now_set: HashSet<&String> = current.iter().collect();
                            for id in current {
                                if !old.contains(id) {
                                    previous.entered.insert(id.clone(), now);
                                }
                            }
                            previous.structures = current.clone();
                            previous.entered.retain(|id, _| now_set.contains(id));
                            previous
                                .structure_announced
                                .retain(|id| now_set.contains(id));
                        }
                        previous
                    }
                }
                None => PlayerState::new(
                    &dimension,
                    &biome,
                    current_structures.unwrap_or_default(),
                    now,
                ),
            };

            // --- Combat state and cancellations ----------------------------
            // `state.last_combat` was already updated above, before any
            // player-level read could skip this tick, so a hit survives a
            // transient teleport/game-mode read failure.
            let last_combat = state.last_combat.get(&uuid).copied().unwrap_or(0);
            let fighting = in_combat(now, last_combat, &config);
            if fighting != player_state.was_in_combat {
                if config.log_probe {
                    let line = format!(
                        "combat player={:x} active={} last_hit={} now={}",
                        uuid, fighting, last_combat, now
                    );
                    let _ = host
                        .messages()
                        .console_log(MOD_ID, ConsoleLevel::Info, &line);
                }
                player_state.was_in_combat = fighting;
            }
            // Leaving a biome/structure cancels its pending title. This never
            // writes `visited` and never consumes the new stay's chance.
            let left = prune_left_terrain(&mut player_state);
            log_cancelled(host, &config, uuid, &left, "left");
            // Combat cancels every queued biome/structure title (not
            // dimensions). They are re-queued only after combat ends and the
            // player has stayed another `dwell_ticks`.
            if fighting {
                let cancelled = cancel_terrain_titles(&mut player_state);
                log_cancelled(host, &config, uuid, &cancelled, "combat");
            }

            // --- Biome title ------------------------------------------------
            if !player_state.biome_announced
                && !player_state.biome.is_empty()
                && now >= eligible_at(player_state.biome_since, last_combat, &config)
            {
                player_state.biome_announced = true;
                let wanted = config.show_biomes
                    && (!is_vanilla(&player_state.biome) || config.show_vanilla_biomes);
                if wanted {
                    let visit = format!("{}|{}", dimension, player_state.biome);
                    let seen = visited.biomes.get(&visit).copied();
                    if !history_blocks(seen.as_ref(), wall_now, &config) {
                        let title = QueuedTitle::biome(&player_state.biome);
                        log_queue(host, &config, uuid, &title, now);
                        enqueue(&mut player_state, title);
                    }
                }
            }

            // --- Structure title --------------------------------------------
            // At most one structure title per entry burst: prefer a modded
            // structure, then the alphabetically first. The other overlapping
            // structures are only marked as handled when the chosen title is
            // actually emitted (see `skip_with`), so a cancelled title does
            // not consume them either.
            if config.show_structures {
                let queued_structure = player_state
                    .queue
                    .iter()
                    .any(|title| title.kind == "structure");
                if !queued_structure {
                    let mut candidates: Vec<String> = player_state
                        .structures
                        .iter()
                        .filter(|id| {
                            !player_state.structure_announced.contains(*id)
                                && player_state.entered.get(*id).is_some_and(|since| {
                                    now >= eligible_at(*since, last_combat, &config)
                                })
                        })
                        .cloned()
                        .collect();
                    if !candidates.is_empty() {
                        candidates.sort_by(|a, b| {
                            (is_vanilla(a), a.as_str()).cmp(&(is_vanilla(b), b.as_str()))
                        });
                        let mut chosen: Option<String> = None;
                        for id in &candidates {
                            if is_vanilla(id) && !config.show_vanilla_structures {
                                continue;
                            }
                            let visit = format!("{}|{}", dimension, id);
                            let seen = visited.structures.get(&visit).copied();
                            if history_blocks(seen.as_ref(), wall_now, &config) {
                                continue;
                            }
                            chosen = Some(id.clone());
                            break;
                        }
                        match chosen {
                            Some(id) => {
                                let title = QueuedTitle::structure(&id, candidates.clone());
                                log_queue(host, &config, uuid, &title, now);
                                enqueue(&mut player_state, title);
                            }
                            None => {
                                // Everything here is already visited or hidden
                                // by config; nothing will be emitted for this
                                // burst, so mark it handled.
                                for id in &candidates {
                                    player_state.structure_announced.insert(id.clone());
                                }
                            }
                        }
                    }
                }
            }

            // --- Show the next queued title ---------------------------------
            if now >= player_state.next_allowed
                && let Some(title) = player_state.queue.pop_front()
            {
                if emit_title(host, player, &title, &config, now) {
                    player_state.next_allowed = now + title_span(&config);
                    // `visited` is written only after the title was really
                    // shown. A cancelled or failed title is never recorded.
                    match title.kind {
                        "biome" => {
                            let visit = format!("{}|{}", dimension, title.id);
                            visited.biomes.insert(visit, wall_now);
                            dirty = true;
                        }
                        "structure" => {
                            let visit = format!("{}|{}", dimension, title.id);
                            visited.structures.insert(visit, wall_now);
                            dirty = true;
                            for id in &title.skip_with {
                                if player_state.structures.contains(id) {
                                    player_state.structure_announced.insert(id.clone());
                                }
                            }
                            player_state.structure_announced.insert(title.id.clone());
                        }
                        "dimension" => {
                            visited.dimensions.insert(title.id.clone(), wall_now);
                            dirty = true;
                        }
                        _ => {}
                    }
                } else {
                    // The player was not reachable this tick (logging out
                    // or unplaced); retry shortly rather than spin. The
                    // title is put back and its chance is not consumed.
                    player_state.next_allowed = now.saturating_add(20);
                    player_state.queue.push_front(title);
                }
            }

            if config.log_probe {
                player_state.last_probe = Some(block);
            }
            state.players.insert(uuid, player_state);
        }

        if dirty {
            save_visited(host, state);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_follow_the_id_path() {
        assert_eq!(
            biome_key("minecraft:dark_forest"),
            "biome.minecraft.dark_forest"
        );
        assert_eq!(
            biome_key("terralith:cave/andesite_caves"),
            "biome.terralith.cave/andesite_caves"
        );
        assert_eq!(
            structure_key("terralith:underground/giant_bee_hive"),
            "structure.terralith.underground/giant_bee_hive"
        );
        assert_eq!(
            structure_key("minecraft:village_plains"),
            "structure.minecraft.village_plains"
        );
        assert_eq!(
            dimension_key("minecraft:the_nether"),
            "travelers_titles.dimension.minecraft.the_nether"
        );
        assert!(is_vanilla("minecraft:village_plains"));
        assert!(!is_vanilla("terralith:mage_tower"));
        assert_eq!(split_id("no_namespace"), ("minecraft", "no_namespace"));
    }

    #[test]
    fn fallback_names_are_readable_english() {
        assert_eq!(
            english_biome_name("terralith:cave/andesite_caves"),
            "Andesite Caves"
        );
        assert_eq!(
            english_structure_name("terralith:underground/giant_bee_hive"),
            "Giant Bee Hive"
        );
        assert_eq!(
            english_structure_name("terralith:abandoned_camp/alpine_highlands"),
            "Abandoned Camp"
        );
        assert_eq!(
            english_structure_name("minecraft:village_plains"),
            "Plains Village"
        );
        assert_eq!(english_dimension_name("minecraft:the_nether"), "The Nether");
        assert_eq!(
            english_dimension_name("example:foo_bar"),
            "example: Foo Bar"
        );
    }

    #[test]
    fn own_english_names_are_used_before_the_id_fallback() {
        // These differ from a title-cased id, so they prove the own table is
        // consulted first (the "match our own translation" fallback step).
        assert_eq!(
            english_biome_name("terralith:alpha_islands_winter"),
            "Alpha Islands (Winter)"
        );
        assert_eq!(
            english_biome_name("terralith:skylands_summer"),
            "Skylands (Summer)"
        );
        assert_eq!(
            english_structure_name("terralith:rubble_desert"),
            "Desert Rubble"
        );
        assert_eq!(
            english_structure_name("terralith:mage_tower_autumn"),
            "Mage Tower (Autumn)"
        );
        assert_eq!(
            english_structure_name("minecraft:abandoned_camp_old_growth_spruce_taiga"),
            "Old Growth Spruce Taiga Abandoned Camp"
        );
        // An id our own table does not know still gets the derived fallback.
        assert_eq!(
            english_biome_name("terralith:brand_new_biome"),
            "Brand New Biome"
        );
        assert_eq!(
            english_structure_name("terralith:brand_new_tower"),
            "Brand New Tower"
        );
        assert_eq!(
            english_structure_name("example:underground/new_ruin"),
            "New Ruin"
        );
    }

    #[test]
    fn modded_names_use_the_same_key_and_own_name_paths() {
        // 0.3.0 namespaces use the generic key format and generated own-name
        // table; none of them needs a special case in the title code.
        assert_eq!(
            biome_key("regions_unexplored:alpha_grove"),
            "biome.regions_unexplored.alpha_grove"
        );
        assert_eq!(
            structure_key("repurposed_structures:outpost_badlands"),
            "structure.repurposed_structures.outpost_badlands"
        );
        assert_eq!(
            structure_key("the_bumblezone:ancient_hoops"),
            "structure.the_bumblezone.ancient_hoops"
        );
        assert_eq!(
            english_biome_name("regions_unexplored:alpha_grove"),
            "Alpha Grove"
        );
        assert_eq!(
            english_biome_name("the_bumblezone:crystal_canyon"),
            "Crystal Canyon"
        );
        assert_eq!(
            english_structure_name("the_bumblezone:ancient_hoops"),
            "Ancient Hoops"
        );
        assert_eq!(
            english_structure_name("mns:circle_blackstone"),
            "Blackstone Circle"
        );
        assert_eq!(english_structure_name("mns:grave_yard"), "Graveyard");
        assert_eq!(
            english_structure_name("undergarden:depleted_mine"),
            "Depleted Mine"
        );
        assert_eq!(
            english_structure_name("betterdungeons:small_dungeon"),
            "Small Dungeon"
        );
        // An unknown modded id still falls back to the id-derived name.
        assert_eq!(
            english_structure_name("unknownmod:brand_new_structure"),
            "Brand New Structure"
        );
    }

    #[test]
    fn config_defaults_match_the_documented_behaviour() {
        let config = ConfigValues::default();
        assert!(!config.first_time_only);
        assert_eq!(config.cooldown_ticks, 12_000);
        assert_eq!(config.dwell_ticks, 100);
        assert_eq!(config.combat_ticks, 160);
        assert_eq!(config.gap_ticks, 10);
        assert_eq!((config.fade_in, config.stay, config.fade_out), (10, 70, 20));
        assert!(config.show_biomes && config.show_structures && config.show_dimensions);
        assert!(config.show_vanilla_biomes && config.show_vanilla_structures);
        assert_eq!(title_span(&config), 110);
    }

    #[test]
    fn config_parser_reads_values_and_clamps_them() {
        let config = parse_config(
            r#"
            # comment
            first_time_only = true
            cooldown_ticks = 99999999
            dwell_ticks = 0
            combat_ticks = 99999
            gap_ticks = 600
            fade_in = -5
            stay = 99999
            fade_out = 600
            show_vanilla_structures = false
            show_biomes = off
            log_titles = "yes" # quoted value keeps the # out
            log_probe = 1
            min_ticks = 5
            unknown_key = whatever
            "#,
        );
        assert!(config.first_time_only);
        assert_eq!(config.cooldown_ticks, 6_000_000);
        assert_eq!(config.dwell_ticks, 0);
        assert_eq!(config.combat_ticks, 1_200);
        assert_eq!(config.gap_ticks, 600);
        assert_eq!(config.fade_in, 0);
        assert_eq!(config.stay, 1_200);
        assert_eq!(config.fade_out, 600);
        assert!(!config.show_vanilla_structures);
        assert!(!config.show_biomes);
        assert!(config.log_titles);
        assert!(config.log_probe);
        assert_eq!(title_span(&config), 2400);

        // The removed min_ticks key is ignored, never an alias for dwell_ticks.
        let old = parse_config("min_ticks = 5\n");
        assert_eq!(old.dwell_ticks, 100);
        // Invalid values keep the default.
        let bad = parse_config("cooldown_ticks = nope\nshow_biomes = maybe\n");
        assert_eq!(bad.cooldown_ticks, 12_000);
        assert!(bad.show_biomes);
    }

    #[test]
    fn cooldown_history_blocks_only_inside_the_window() {
        let config = ConfigValues::default(); // 12000 ticks = 600000 ms
        assert!(!history_blocks(None, 1_000_000, &config));
        assert!(history_blocks(Some(&1_000), 1_000, &config));
        assert!(history_blocks(Some(&1_000), 1_000 + 599_999, &config));
        assert!(!history_blocks(Some(&1_000), 1_000 + 600_000, &config));
        // A legacy v1 record (time 0) may announce once more.
        assert!(!history_blocks(Some(&0), 1_000, &config));

        let mut once = config.clone();
        once.first_time_only = true;
        assert!(history_blocks(Some(&1_000), 1_000 + 600_000, &once));
        assert!(history_blocks(Some(&0), 1_000, &once));

        let mut off = config.clone();
        off.cooldown_ticks = 0;
        assert!(!history_blocks(Some(&1_000), 1_000, &off));
    }

    #[test]
    fn dwell_and_combat_push_the_eligible_tick_forward() {
        let config = ConfigValues::default();
        assert_eq!(eligible_at(10, 0, &config), 110);
        assert_eq!(eligible_at(10, 200, &config), 460);

        let mut no_combat = config.clone();
        no_combat.combat_ticks = 0;
        assert_eq!(eligible_at(10, 200, &no_combat), 110);

        assert!(!in_combat(100, 0, &config));
        assert!(in_combat(100, 100, &config));
        assert!(in_combat(259, 100, &config));
        assert!(!in_combat(260, 100, &config));
        assert!(!in_combat(100, 100, &no_combat));
    }

    #[test]
    fn long_titles_scale_to_the_screen_and_short_ones_stay_vanilla() {
        // Fits at vanilla 4x/2x: let the vanilla layer draw unchanged.
        assert_eq!(fit_title_scales(400.0, 20.0, 20.0), None);

        // A 200 px title does not fit at 4x; it shrinks to the available width
        // and the subtitle keeps the 2:1 hierarchy.
        let fitted = fit_title_scales(400.0, 200.0, 20.0).expect("long title is scaled");
        assert!((fitted.title - 1.92).abs() < 1e-4, "{}", fitted.title);
        assert!((fitted.subtitle - 0.96).abs() < 1e-4, "{}", fitted.subtitle);

        // A long subtitle also triggers scaling, without shrinking the title.
        let subtitle = fit_title_scales(400.0, 10.0, 300.0).expect("long subtitle is scaled");
        assert!((subtitle.title - 4.0).abs() < 1e-4);
        assert!(
            (subtitle.subtitle - 1.28).abs() < 1e-4,
            "{}",
            subtitle.subtitle
        );

        // Degenerate inputs do not produce NaN or an unbounded scale.
        assert_eq!(fit_title_scales(0.0, 10.0, 10.0), None);
        let empty = fit_title_scales(400.0, 0.0, 0.0);
        assert_eq!(empty, None);
        let odd = fit_title_scales(400.0, f32::NAN, 1000.0).expect("subtitle needs scaling");
        assert!(odd.title <= 4.0 && odd.subtitle <= 2.0);
    }

    #[test]
    fn fade_alpha_matches_the_vanilla_title_envelope() {
        assert_eq!(title_fade_alpha(0.0, 10.0, 20.0, 100.0), 0);
        assert_eq!(title_fade_alpha(5.0, 10.0, 20.0, 100.0), 127);
        assert_eq!(title_fade_alpha(50.0, 10.0, 20.0, 100.0), 255);
        assert_eq!(title_fade_alpha(95.0, 10.0, 20.0, 100.0), 63);
        assert_eq!(title_fade_alpha(100.0, 10.0, 20.0, 100.0), 0);
        // A foreign title with a longer lifetime stays visible instead of
        // blanking while it is still on screen.
        assert_eq!(title_fade_alpha(120.0, 10.0, 20.0, 100.0), 255);
        // Zero fade times keep the title fully opaque.
        assert_eq!(title_fade_alpha(0.0, 0.0, 0.0, 100.0), 255);
    }

    #[test]
    fn local_cooldown_uses_ticks_and_first_time_only() {
        let config = ConfigValues::default(); // 12000 ticks
        assert!(!local_history_blocks(None, 100, &config));
        assert!(local_history_blocks(Some(100), 100, &config));
        assert!(local_history_blocks(Some(100), 100 + 11_999, &config));
        assert!(!local_history_blocks(Some(100), 100 + 12_000, &config));

        let mut once = config.clone();
        once.first_time_only = true;
        assert!(local_history_blocks(Some(1), 9_999_999, &once));

        let mut off = config;
        off.cooldown_ticks = 0;
        assert!(!local_history_blocks(Some(100), 100, &off));
    }

    #[test]
    fn local_queue_keeps_dimensions_and_combat_cancels_only_terrain() {
        let mut state = LocalState {
            biome: "minecraft:plains".to_owned(),
            biome_announced: true,
            ..LocalState::default()
        };
        for i in 0..QUEUE_LIMIT {
            local_enqueue(
                &mut state,
                QueuedTitle::biome(&format!("minecraft:test_{i}")),
            );
        }
        local_enqueue(&mut state, QueuedTitle::dimension("minecraft:the_nether"));
        assert_eq!(state.queue.len(), QUEUE_LIMIT);
        assert_eq!(
            state.queue.back().map(|title| title.kind),
            Some("dimension")
        );

        // A queued biome title for the current biome that is cancelled by
        // combat does not consume the stay's chance; a dimension title stays.
        state.biome_announced = true;
        local_enqueue(&mut state, QueuedTitle::biome("minecraft:plains"));
        let removed = local_cancel_terrain(&mut state);
        assert!(removed.iter().all(|title| title.kind == "biome"));
        assert!(!state.biome_announced);
        assert!(state.queue.iter().all(|title| title.kind == "dimension"));
    }
}
