# Traveler's Titles for Horizon

Localized **biome, structure and dimension title cards** when you enter somewhere new, for
Horizon 26.3.

> **Unofficial, independent clean-room rewrite.** Inspired by
> [Traveler's Titles](https://modrinth.com/mod/travelers-titles) by YUNG and contributors
> (LGPL-3.0-only). This is **not a port or a translation** of it, is not affiliated with or
> endorsed by its authors, and contains no upstream code or assets. The name is kept as a
> tribute. See [Credits and licence](#credits-and-licence).

## What it does

- **Titles for entering somewhere new.** Crossing into a new biome, a structure, or another
  dimension shows a big title and a subtitle: the localized name, then `Biome`, `Structure` or
  `Dimension`. Titles use Horizon's vanilla title channel, so they fade in, stay and fade out
  like `/title` and appear to every player on their own screen.
- **Best-effort multiplayer (`side = "client"`).** The mod is not compared in Horizon's
  join-time mod list, so it never blocks joining a server and a server with it admits clients
  without it. If the server also has the mod (singleplayer's integrated server always does),
  the server detects biomes, structures and dimensions and sends the titles. If the server
  does **not** have it — another Horizon server or a vanilla server — the client falls back to
  drawing biome and dimension titles locally; structure starts are not sent to clients, so
  structure titles need the mod on the server.
- **Five-second dwell.** Biomes and structures must be stayed in for 5 seconds before the
  title appears, so merely cutting across a border does not cover the screen. Leaving or
  switching restarts the timer. Dimension titles appear immediately on a dimension change.
- **Combat deferral.** Taking or dealing damage within the last 8 seconds postpones biome and
  structure titles. After combat, stay another 5 seconds in the target; another hit restarts
  the wait. A cancelled title is not recorded.
- **Repeat cooldown, remembered per save.** By default every entry can be announced again, but
  the same biome, structure or dimension is not repeated within 10 minutes (real time). The
  last-shown times are stored in the world's `horizon-mod-data/travelers_titles/visited.txt`
  and survive closing and reopening the world. `first_time_only = true` restores the older
  "once per save" behaviour; `cooldown_ticks = 0` disables the cooldown.
  In the local client fallback there is no world `visited.txt` to write, so the cooldown is
  remembered for the current game session only.
- **Long names fit the screen.** When a title or subtitle would run past the screen edge in
  the current language and font, the client scales that title down and keeps it centred,
  preserving the 2:1 title/subtitle hierarchy. Titles that already fit are drawn entirely by
  the vanilla title layer, unchanged.
- **145 languages, all names written for this project.** The package ships its own
  translations in 145 languages for **704 keys**: the three subtitle labels, the three
  dimensions (Overworld, The Nether, The End), the names of **52 vanilla structures**
  (including the `Abandoned Camp` variants, `Dappled Forest` and the other 26.3 structures
  that Minecraft does not name in its own language files), and **241 biomes + 405 structures
  from 24 Horizon worldgen mods** (Terralith 95 biomes + 29 structures, Regions Unexplored
  71, TerraForged 17, Eternal Starlight 15, Twilight Forest 14, Undergarden 20 + 1,
  The Bumblezone 9 + 33, YUNG's Better mods 25, Repurposed Structures 71, Moog's
  MVS 130 / MNS 52 / MSS 35 / MES 5, MoStructures 21, Underground Villages 1, Spelunkery 1,
  Deeper and Darker 1). All are this project's own AI-assisted translations, not official
  ones; see `NOTICE`.
- **Vanilla biomes come from your game.** Vanilla biome names use the game's own
  `biome.minecraft.<id>` translations at runtime, in whatever language each player selected.
- **Modded biome/structure compatibility.** Biomes and structures from the installed mods
  listed above are recognized by their ids and titled from this mod's own 704-key,
  145-language name table as a translation fallback; the mods' own language files are not
  needed for the title text. The mods themselves are not bundled or required — install them
  for their worldgen.
- **Fallback: our own name before the id.** If the selected language has no entry for a key,
  the server uses this mod's own English name for that id (the same table as `en_us`) before
  falling back to a title-cased name derived from the id. Unknown/new ids still get the
  derived fallback, so a missing translation never shows a raw key.
- **Per-save config, hot-reloaded.** `config/travelers_titles-server.toml`, or a copy in the
  world's `serverconfig/`, changes dwell, combat, cooldown, queues, fades and toggles without a
  restart. The local fallback reads `config/travelers_titles-client.toml` instead. No commands
  and no settings screen.

## Compatibility and requirements

| | |
|---|---|
| Horizon | 26.3, native API 0.2; pinned to `c666da0ce8ba97d5542e9d321d40f9df10455e29` |
| Side | `client` — install it on the client; adding it to a server enables structure titles (server-side detection). It never blocks joining, and a server with it admits clients without it |
| Mixin / module | none; API-only native mod (`capabilities = ["registries"]`) |
| Modded worldgen | optional, not included; 24 Horizon worldgen mods are recognized by biome/structure id and titled from this mod's own name table (translation fallback); each mod is needed for its own worldgen |
| Minecraft / Mojang data | none included; no game-data tables; no copied language files |

**Multiplayer (best effort):**

- **On a server with the mod** — a dedicated server, a LAN host, or singleplayer's integrated
  server — the server runs the detection in `server_tick` (the only place structure starts
  exist) and sends titles over the vanilla title channel. A client with the mod receives an
  optional presence payload and only translates, scales and draws what the server sends. The
  title text is a translatable component, so each player's client resolves it in that
  player's own selected language. A client without the mod still joins and sees the vanilla
  title packet (vanilla biome names resolve from the game's own language files).
- **On a server without the mod** — another Horizon server that does not have it, or a
  vanilla server — the client notices that no presence payload arrived and draws biome and
  dimension titles itself from the client's own world (`LevelRef::client_biome`). It reads
  `config/travelers_titles-client.toml`. The fallback has no structure titles (clients never
  receive structure starts), remembers its cooldown for the current game session only, and
  treats damage/attacks the client sees as combat.
- **Joining is never gated by this mod.** Because the manifest is `side = "client"`, it is not
  in Horizon's join-time `horizon:mod_list`, so a client with it joins a server without it
  and a server with it admits clients without it. Other mods are unaffected; worldgen mods
  remain `both` and keep their own join requirements.
- **Version note:** a server still on 0.1.x declared the mod `both`, so it keeps the old
  all-or-nothing join check (a 0.1.x server with the mod expects a matching client). Update
  both sides to 0.2.x for the best-effort behaviour. A multi-client different-language test
  has not been run.

## Install

**From GitHub in the official Horizon launcher** (no registry review; read the source first):

1. Mods → Add from GitHub → `https://github.com/Awin-G/horizon-travelers-titles`
   (or a release tag / commit URL), or from the CLI:
   `horizon-launcher mods add-github https://github.com/Awin-G/horizon-travelers-titles --trust-native-code`.
2. Build it when the launcher asks, or run
   `horizon-launcher native-build --trust-native-code --instance horizon`.
3. Start a world. The first title appears after staying 5 seconds in a biome or structure, or
   immediately after changing dimension.

The release asset `travelers_titles-0.3.0.hmod` can also be downloaded from the release page
and installed with `native-build`.

**Build from source** (needs the official `cargo-horizon-mod` for the pinned commit):

```sh
cargo horizon-mod build
cargo horizon-mod check target/horizon-mod/travelers_titles.hmod
```

The SDK is fetched into `.horizon/sdk` automatically. The repository also has an
official-style CI workflow (fmt, clippy, 12 unit tests, language check, project check, package
build/check).

## Configuration

The file is created with defaults on first load at `config/travelers_titles-server.toml`; a
copy at `<world>/serverconfig/travelers_titles-server.toml` overrides it for that world.
Changes are picked up within about a second. It is a simple `key = value` file: `#` starts a
comment, unknown keys are ignored, invalid values keep the default.

| Key | Default | Meaning |
|---|---|---|
| `first_time_only` | `false` | `false`: every entry can announce again (subject to cooldown, dwell, combat, gap). `true`: announce each biome/structure/dimension once per save and player; cooldown is ignored. Only a title that was actually sent is recorded. |
| `cooldown_ticks` | `12000` | Ticks (20/s) before the same biome/structure/dimension may be announced again. `12000` = 10 minutes of real time; `0` disables the cooldown. Stored in `visited.txt`, survives reloads. Ignored when `first_time_only = true`. |
| `show_biomes` | `true` | Master switch for biome titles. |
| `show_structures` | `true` | Master switch for structure titles. |
| `show_dimensions` | `true` | Master switch for dimension titles. |
| `show_vanilla_biomes` | `true` | Also title vanilla `minecraft:` biomes. |
| `show_vanilla_structures` | `true` | Also title vanilla `minecraft:` structures. Set `false` to show only modded structures. |
| `dwell_ticks` | `100` | Ticks to stay in a biome/structure before announcing; `100` = 5 s, `0` = immediately. |
| `combat_ticks` | `160` | Combat window: damage dealt or taken less than this many ticks ago defers biome/structure titles; `160` = 8 s, `0` disables the check. |
| `gap_ticks` | `10` | Extra ticks between one title ending and the next queued title starting. |
| `fade_in` / `stay` / `fade_out` | `10` / `70` / `20` | Fade-in, stay and fade-out in ticks; the defaults are the vanilla `/title` timings (0.5 s / 3.5 s / 1.0 s). |
| `log_titles` | `true` | Log one line `[travelers_titles] title player=… kind=… id=… key=… at=…` per title actually sent. |
| `log_probe` | `false` | Debug logging of biome/structure probes and combat/enqueue/cancel events. |

Example for a quieter setup that shows only modded structures and keeps a once-per-save
behaviour:

```toml
first_time_only = true
show_vanilla_biomes = false
show_vanilla_structures = false
dwell_ticks = 100
combat_ticks = 160
```

### Client fallback config

When the server does not have the mod, the client uses `config/travelers_titles-client.toml`
(created with defaults on first load; changes are reloaded within about a second). It accepts
the same `key = value` syntax and these keys from the table above: `first_time_only`,
`cooldown_ticks`, `show_biomes`, `show_dimensions`, `show_vanilla_biomes`, `dwell_ticks`,
`combat_ticks`, `gap_ticks`, `fade_in`, `stay` and `fade_out`.

- The fallback cannot detect structures, so `show_structures` / `show_vanilla_structures` do
  nothing there; `log_titles` / `log_probe` are server-mode only.
- `first_time_only` and `cooldown_ticks` apply to the current game session only: the client
  does not write to the server's world, so this list is not saved across sessions.
- Combat counts damage and attacks the client sees on the local player; in server mode the
  server's `living_damage_post` is used instead.

`min_ticks` was removed and is ignored; use `dwell_ticks`. Old `visited.txt` records without a
timestamp are treated as expired, so they do not block the first announcement under the new
default.

## Names and languages

- **Bundled translation keys (704 per language, 145 languages):**
  - `travelers_titles.subtitle.{biome,structure,dimension}` and
    `travelers_titles.dimension.minecraft.{overworld,the_nether,the_end}` (6);
  - `structure.minecraft.<id>` for the 52 vanilla structures MC 26.3 does not name itself;
  - `biome.<ns>.<id>` / `structure.<ns>.<id>` for **241 biomes + 405 structures from 24
    Horizon worldgen mods**: Terralith 95 biomes + 29 structures, Regions Unexplored 71,
    TerraForged 17, Eternal Starlight 15, Twilight Forest 14, Undergarden 20 biomes + 1
    structure, The Bumblezone 9 biomes + 33 structures, YUNG's Better mods 25 structures,
    Repurposed Structures 71, Moog's `mvs` 130 / `mns` 52 / `mss` 35 / `mes` 5, MoStructures
    21, Underground Villages 1, Spelunkery 1, Deeper and Darker 1.
  All values are original text written or translated for this project, **AI-assisted and not
  official translations**; they have not been reviewed by native speakers. English variants,
  constructed languages and small languages are best-effort, and a few proper names are left
  untranslated. The 0.3.0 additions were produced by the local `qwen3.5:9b` model, one
  language at a time; mistakes are expected and corrections are welcome as issues or pull
  requests. See `NOTICE` for attribution and the list of mods.
- **Modded names.** English labels come from the mods' own display names/upstream language
  files where available (for example Terralith, Regions Unexplored, TerraForged, Eternal
  Starlight, Twilight Forest, Undergarden, The Bumblezone); where a mod ships no name for a
  structure, the label is a readable name derived from its id (for example
  `mns:circle_blackstone` → "Blackstone Circle", `repurposed_structures:outpost_badlands` →
  "Badlands Pillager Outpost"). The mods' code, worldgen data, assets and language files are
  not included; install them separately for their worldgen. They remain the work of their
  authors; this project is unofficial and unaffiliated. `NOTICE` lists all 24 mods,
  namespaces, counts, licences and source links, plus the rights-holder contact.
- **Vanilla biomes** are resolved by the client from the player's own game language files
  (`biome.minecraft.<id>`); no Minecraft language file is copied into this package.
- **Fallback order.** (1) the selected language's entry over this mod's bundled language
  files, the game's language files and any locally installed mod language files; (2) if no
  loaded language has the key, the server's own English name for that id, from the table
  generated into `src/own_names.rs` from the bundled `en_us` table — so missing languages
  show our own English name; (3) only an id our table does not know falls back to a
  title-cased name derived from the id (for example `example:brand_new_biome` →
  "Brand New Biome"). The fallback is part of the title component, so it works on remote
  servers and for players without the mod too.

## Known limitations

- **Vanilla title appearance, not a custom card.** There is no custom HUD panel: the mod uses
  the vanilla title channel, so titles are centred, white with shadow, and fade in/stay/out.
  There is no configurable colour, size or position (`Horizon` 0.2 does not export
  `TextStyle` to mods), no custom sound, no action-bar text and no settings screen.
- **Structure detection boundaries.** `structures_at` only sees structure starts in loaded
  chunks that the generator can resolve. A structure may be noticed a tick or two after its
  chunk arrives; when several structures overlap at one position, one title is shown per
  entry burst (modded before vanilla, then alphabetical). Some modded structures whose
  generator data is unread may never generate; if one is present it still gets a title.
- **Best-effort multiplayer boundaries.** Structure titles need the mod on the server or
  integrated server, because structure starts are never sent to clients. Without it the
  client fallback shows biome and dimension titles only; its cooldown record lives in memory
  for the current game session, and its combat check only sees damage/attacks the client
  receives. A server still on 0.1.x declared the mod `both` and keeps the old join check.
  Multi-client different-language and mixed-version setups were not separately tested.
- **World-open missing-mod prompt (Horizon behaviour).** Horizon records every loaded code mod
  in a world's saved mod list; opening a world saved with Traveler's Titles on a client that
  no longer has it can show the missing-mods prompt even though the world loses no content.
  Install the mod or choose "Open Without a Backup"; this is engine behaviour for client-side
  code mods, not a server join check.
- **Combat boundaries.** Only actual damage (after damage resolution) counts. A swing that
  deals no damage does not defer titles. Damage dealt by a tamed wolf or iron golem does not
  count as the player's; damage taken from any source does. The combat timer is in memory and
  resets on world reload; the visited/cooldown record is persisted.
- **Long-title scaling.** Scaling is single-line and applies only while a title or subtitle is
  wider than the screen in the current font and language; very long names become small rather
  than wrapping. The client takes over the `minecraft:title` layer only in that case. On a
  remote server with custom fade timings, the first very long title may use the local fade
  defaults; later ones use the measured lifetime of the previous title. A player without this
  mod (older client) still sees vanilla 4× overflow for very long names.
- **AI translations.** See [Names and languages](#names-and-languages). All bundled
  modded names are our own AI-assisted translations, not official ones; the 0.3.0 additions
  were machine-translated with a local 9B model and can contain mistakes, awkward wording or
  English residue. They are best-effort fallbacks.
- Not ported from Traveler's Titles: custom title animations, sound effects, colours,
  blacklists, its other config options, or its exact HUD rendering. The feature set here is
  designed for Horizon around the vanilla title channel and adds structure titles.

## Screenshots

| | |
|---|---|
| ![Sunflower Plains / Biome in English](screenshots/01-sunflower-plains-en_us.jpg) | ![樱花树林 / 群系 in Simplified Chinese](screenshots/02-cherry-grove-zh_cn.jpg) |
| **English** — Sunflower Plains / Biome | **简体中文** — 樱花树林 / 群系 |
| ![蒼白之園 / 生態域 in Traditional Chinese](screenshots/03-pale-garden-zh_tw.jpg) | ![花の森 / バイオーム in Japanese](screenshots/04-flower-forest-ja_jp.jpg) |
| **繁體中文** — 蒼白之園 / 生態域 (night) | **日本語** — 花の森 / バイオーム |
| ![얼어붙은 봉우리 / 생물 군계 in Korean](screenshots/05-frozen-peaks-ko_kr.jpg) | ![Zerklüftete Gipfel / Biom in German](screenshots/06-jagged-peaks-de_de.jpg) |
| **한국어** — 얼어붙은 봉우리 / 생물 군계 | **Deutsch** — Zerklüftete Gipfel / Biom |
| ![Village de la taïga / Structure in French](screenshots/07-taiga-village-fr_fr.jpg) | ![Заснеженная тайга / Биом in Russian](screenshots/08-snowy-taiga-ru_ru.jpg) |
| **Français** — Village de la taïga / Structure (night) | **Русский** — Заснеженная тайга / Биом |

One screenshot per common language, all in the same test world with **BSL Shaders v10.1.10**
(ULTRA-equivalent: 3072×3072 shadow map over 512 blocks, TAA), **FOV 90**, render distance
32, simulation distance 16, entity distance 2.0 and fancy graphics. The daylight cycle was
frozen for the capture and the in-game time was verified at each shot (26000, 11800, 19900,
10000, 11000, 10500, 15000 and 10000). Captures were taken at 1856×1044 and saved as
1280×720 JPEGs (59–200 KB each). The pale garden and taiga village shots are night scenes.
BSL Shaders is not included; see [Credits and licence](#credits-and-licence).

## Verification

- **Static checks (local + CI):** `cargo fmt -- --check`, `cargo clippy --all-targets -- -D
  warnings`, `cargo test` (**12 tests**: id keys and fallbacks, own-name-before-id fallback
  order, modded-namespace keys and own-name lookup (0.3.0), config
  defaults/parsing/clamping, cooldown history, dwell/combat eligibility, long-title scaling
  and fade alpha, local-fallback cooldown and queue/combat rules),
  `python3 tools/verify_langs.py` (145 languages × 704 keys: 241 modded biomes + 405 modded
  structures from 24 mods, 52 vanilla structures, 6 labels/dimensions, 24 mod
  namespaces; no empty values, unexpected prefixes or changed key sets),
  `python3 tools/gen_names.py` (regenerates `src/own_names.rs` from `en_us.json`: 241
  biomes + 457 structures) and `cargo horizon-mod build` / `check` at Horizon `c666da0`
  all pass.
  `cargo horizon-mod check` reports no licence warning and no data errors. (Locally the
  wasm32 target is installed for Rust 1.99.1, so `cargo horizon-mod check` was run with
  `RUSTUP_TOOLCHAIN=1.99.1-x86_64-unknown-linux-gnu`; CI installs the target for its
  toolchain.)
- **Package:** `travelers_titles-0.3.0.hmod` contains the 145 language files (704 keys
  each), `src/`, `Cargo.*`, `horizon-mod.toml`, `LICENSE`, `NOTICE`, `README.md`, `icon.png`
  and `uses.json`, and no code, worldgen data, assets or language files from the 24
  worldgen mods or Minecraft. The release page and registry entry carry
  the final size and SHA-256; the release workflow builds the asset from the tag and rejects
  any bundled `data/` directory, any asset outside `assets/travelers_titles/lang/`, or any
  jar.
- **Modded name fallback (0.3.0):** the old 182-key table already had 95 biomes + 29
  structures (124 modded names, plus 52 vanilla structures and 6 labels/dimensions); 0.3.0
  adds **522 new keys** (146 biomes + 376 structures) from **23 more Horizon worldgen mods**
  → **704 keys** per language and **24 worldgen mods / 646 modded names (241 biomes + 405
  structures)** in total. Inventory: the Horizon registry (`horizon-mods`, 473 entries) and
  the current release hmods of the mods that register biomes or structures: **6
  biome/dimension mods** (146 biomes; The Bumblezone also has 33 structures and Undergarden
  1) and **17 structure mods** (342 structures), 23 added namespaces. 514 unique English
  labels among the added names: 6 already existed in the table (e.g. "Desert Pyramid",
  "Jungle Pyramid", "Ruined Portal", "Steppe", "Gravel Beach", "Shrubland") and are reused;
  508 are new. English labels were checked against the mods' packages/upstream lang files
  where available (Twilight Forest 14, Undergarden 19 + 1 derived, The Bumblezone 9+33,
  Eternal Starlight 15, Regions Unexplored 71, TerraForged 17) and otherwise derived/named
  from the structure ids. Translations: **108 non-derived languages** (23 official languages
  other than English + 85 full languages; `en_us` is the English table) were translated by
  local `qwen3.5:9b` through Ollama, **one request at a time per model copy**, 60 names per
  request, `think` off, JSON output (the last 30 languages were split across the GPU worker
  and a slower CPU copy of the same model); **36 derived languages** (de_at, en_au, pt_pt,
  es_cl, zh_hk, …) copy their base language's table as before. Every language file was
  key-checked by `tools/verify_langs.py`; the full run and per-language timings are in
  `translate.log`/`CHANGELOG.md`. Translation mistakes are expected and accepted for this
  pass; corrections are welcome.
- **Screenshots:** the eight 1280×720 JPEGs above were captured in the `Shots` test
  world (seed 42, vanilla worldgen, Horizon 26.3, Traveler's Titles 0.2.0, no worldgen mods)
  with BSL Shaders v10.1.10, FOV 90 and the render settings listed above. The daylight cycle
  was frozen and `day_time` was read back as the requested value at every capture; the title
  text was read from the running client (`messages`) before each shot. The old 0.2.0
  screenshots (01–06) are removed from the current tree and remain available at tag
  `v0.2.0`.
- **0.2.0 best-effort multiplayer (official launcher 0.2.111, Nightly `c666da0`, isolated
  launcher/game homes):**
  - A TT-only 0.2.0 client (`native-c666da0-c97bd3d2a775`, `left_out: []`) joined a Horizon
    dedicated server **without** TT (`native-c666da0-f5023a5dc3ba`, AppleSkin only) and drew
    `黑森林 / 群系` locally after the handshake grace + test dwell; the server log had no
    `travelers_titles` title lines. The same client also joined a vanilla 26.3 server and drew
    `黑森林 / 群系` locally.
  - The TT-only client joined a Horizon dedicated server **with** TT 0.2.0: the client
    received the optional presence payload, the server logged
    `title ... id=minecraft:dark_forest` and the client showed `黑森林 / 群系` from the
    server's title packet. A fresh singleplayer world (`TT-hybrid-sp2`) likewise logged and
    showed `丛林 / 群系` through the integrated server.
  - A client **without** TT (`native-c666da0-f5023a5dc3ba`, AppleSkin only) joined the
    TT 0.2.0 dedicated server: the optional payload did not block admission, the server sent
    its title, and there were no disconnect or payload errors.
  - Local-fallback dimension and combat checks: teleporting between the Nether and Overworld
    queued and started `minecraft:overworld` (`主世界 / 维度`); after 1 damage the biome title
    was queued at tick 181 instead of 21 (160 combat + 20 dwell ticks); switching the same
    client from a TT server to a no-TT server reset the presence marker and the local
    fallback ran again.
  - The 0.2.0 tests used the test config `dwell_ticks = 20`, `cooldown_ticks = 0`,
    `fade_in = 2`, `fade_out = 2`, `stay = 100` (and the server's `log_probe = true`);
    defaults are unchanged (5 s dwell, 10 min cooldown, 10/70/20 fades). The detailed log is
    in `CHANGELOG.md` and `docs/review/travelers-titles-hybrid/`.
- **Fallback path:** the own-name fallback was verified in 0.1.1 with a locally installed
  worldgen mod (its `zh_cn` name was displayed from this mod's own table); the fallback code
  is unchanged in 0.3.0, and the generic `key_for` / `own_names` lookup covers all modded
  namespaces (the entries are ordinary `biome.<ns>.<id>` / `structure.<ns>.<id>` keys;
  `own_names.rs` is generated from `en_us.json` with 241 biome + 457 structure ids). Unit
  tests cover own English names that differ from a title-cased id
  (`mns:circle_blackstone` → "Blackstone Circle",
  `repurposed_structures:outpost_badlands` → "Badlands Pillager Outpost",
  `minecraft:abandoned_camp_old_growth_spruce_taiga` → "Old Growth Spruce Taiga Abandoned
  Camp") and unknown ids (`example:brand_new_biome` → "Brand New Biome").
- **Earlier releases:** the 0.1.0 regression runs (biome, structure, long-title and dimension
  titles, cooldown, config hot reload) and the 0.1.1 worldgen-mod tests remain in
  `CHANGELOG.md`; the title logic is unchanged. See the tags `v0.1.0`, `v0.1.1` and `v0.2.0`.
- **Not verified:** multiple clients with different languages on one server, a 0.1.x server
  with a 0.2.x client (0.1.x is `both` and keeps the old join check), modded worldgen
  content in local-fallback mode (the own translation table is used by the same code path),
  and a server-side config with custom fade timings on the first long remote title. In-world
  title display for the new modded namespaces was not tested with the actual mods installed
  (the fallback goes through the same key/`own_names`/translation path as the existing
  modded entries and vanilla structures, and the package/language checks cover all 704
  keys).

## Credits and licence

- **Original inspiration:** [Traveler's Titles](https://modrinth.com/mod/travelers-titles)
  by YUNG and contributors, LGPL-3.0-only. This project is an independent clean-room rewrite
  and extension: new Rust code for Horizon's server and client hooks; no code, classes,
  mixins, textures, models, sounds, icons or language text from Traveler's Titles are
  included. It is not a port or a translation, and is not affiliated with or endorsed by
  YUNG or the Traveler's Titles authors.
- **Worldgen mod names:** Terralith by Stardust Labs, Regions Unexplored, TerraForged,
  Eternal Starlight, Twilight Forest, Undergarden, The Bumblezone, YUNG's Better mods,
  Repurposed Structures, Moog's Voyager/Nether/Soaring/End Structures, MoStructures,
  Underground Villages, Spelunkery and Deeper and Darker: names/ids only, none included; the
  mods remain the work of their authors, and this project is unofficial and unaffiliated
  with them. `NOTICE` lists all 24 mods, namespaces, counts, licences and source links, plus
  the rights-holder contact.
- **BSL Shaders** by Capt Tatsu: used for the screenshots; not included or required.
- **Minecraft / Mojang:** no code, assets or game-data tables included; vanilla biome names
  are read from the player's own game files at runtime.
- **This project** (code, icon, original translations): MIT, by Awin-G. See `LICENSE` and
  `NOTICE` for the full notices, including the AI-translation caveat.

Source and issues: <https://github.com/Awin-G/horizon-travelers-titles>.
