# Traveler's Titles for Horizon

Localized **biome, structure and dimension title cards** when you enter somewhere new, for
Horizon 26.3.

> **Unofficial, independent clean-room rewrite.** Inspired by
> [Traveler's Titles](https://modrinth.com/mod/travelers-titles) by YUNG and contributors
> (LGPL-3.0-only). This is **not a port or a translation** of it, is not affiliated with or
> endorsed by its authors, and contains no code, textures, models, sounds, icons or language
> text from it. The name is kept as a tribute. See [Credits and licence](#credits-and-licence).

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
  translations in 145 languages for **182 keys**: the three subtitle labels, the three
  dimensions (Overworld, The Nether, The End), the names of **52 vanilla structures**
  (including the `Abandoned Camp` variants, `Dappled Forest` and the other 26.3 structures
  that Minecraft does not name in its own language files), and the names of **95 Terralith
  biomes + 29 Terralith structures** referenced by id. Terralith names were translated for
  this project from their English display names; they are not official Terralith
  translations and are not copied from Terralith's language files.
- **Vanilla biomes come from your game.** Vanilla biome names use the game's own
  `biome.minecraft.<id>` translations at runtime, in whatever language each player selected.
- **Terralith support without bundling Terralith.** If a Terralith mod for Horizon is
  installed, its biomes and structures get titles from this mod's own 145-language name
  table; Terralith's own language files are not needed for the title text. **No Terralith
  code, worldgen data, assets or language files are bundled**; see [Terralith](#terralith).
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
| Terralith | optional, not included; a Terralith mod is needed for its biomes/structures to exist in a world. Titles use this mod's own name table, not Terralith's language files |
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
  and a server with it admits clients without it. Other mods are unaffected: worldgen mods
  such as Terralith or Tectonic Reworked are still `both` and still require the server to have
  them when they change the world.
- **Version note:** a server still on 0.1.x declared the mod `both`, so it keeps the old
  all-or-nothing join check (a 0.1.x server with the mod expects a matching client). Update
  both sides to 0.2.0 for the best-effort behaviour. A multi-client different-language test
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

The release asset `travelers_titles-0.2.0.hmod` can also be downloaded from the release page
and installed with `native-build`.

**Build from source** (needs the official `cargo-horizon-mod` for the pinned commit):

```sh
cargo horizon-mod build
cargo horizon-mod check target/horizon-mod/travelers_titles.hmod
```

The SDK is fetched into `.horizon/sdk` automatically. The repository also has an
official-style CI workflow (fmt, clippy, 11 unit tests, language check, project check, package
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
| `show_vanilla_structures` | `true` | Also title vanilla `minecraft:` structures. Set `false` to show only modded structures (for example a locally installed Terralith). |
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

## Names, languages and Terralith

- **Bundled translation keys (182 per language, 145 languages):**
  - `travelers_titles.subtitle.{biome,structure,dimension}` and
    `travelers_titles.dimension.minecraft.{overworld,the_nether,the_end}` (6);
  - `structure.minecraft.<id>` for the 52 vanilla structures MC 26.3 does not name itself;
  - `biome.terralith.<id>` for the 95 Terralith biomes;
  - `structure.terralith.<id>` for the 29 Terralith structures (11 named by Terralith and 18
    named by this project).
  All values are original text written or translated for this project, **AI-assisted and not
  official translations**; they have not been reviewed by native speakers. English variants,
  constructed languages and small languages are best-effort, and a few proper names are left
  untranslated. Corrections are welcome as issues or pull requests.
- **How the Terralith names were made.** Terralith names are referenced by id and translated
  for this project from their English display names. In 0.1.0 the package shipped only 58 own
  keys; in the 24 official languages Terralith names came from a locally installed
  Terralith's own language files at runtime (with a few local overrides bundled). For 0.1.1,
  complete own translations of the 106 Terralith names were added for all 24 official
  languages too (the 30 languages derived from them follow their base), so every one of the
  145 languages now carries its own 182-key table and Terralith's language files are no longer
  needed for the title text. Many non-proper-name renderings differ from Terralith's official
  translations (for example this mod shows `森林高地` for `terralith:forested_highlands`,
  where Terralith's `zh_cn` file says `林荫高地`); proper names such as Yellowstone and some
  short names may naturally match. The public package contains no Terralith language file;
  see [Terralith](#terralith).
- **Vanilla biomes** are resolved by the client from the player's own game language files
  (`biome.minecraft.<id>`); no Minecraft language file is copied into this package.
- **Fallback order.** (1) the selected language's entry over this mod's bundled language
  files, the game's language files and any locally installed mod language files; (2) if no
  loaded language has the key, the server's own English name for that id, from the table
  generated into `src/own_names.rs` from the bundled `en_us` table — so missing languages
  show our own English name; (3) only an id our table does not know falls back to a
  title-cased name derived from the id (for example `terralith:brand_new_biome` →
  "Brand New Biome"). The fallback is part of the title component, so it works on remote
  servers and for players without the mod too.

### Terralith

[Terralith](https://modrinth.com/mod/terralith) is created by Stardust Labs
(<https://www.stardustlabs.net>) under the Stardust Labs License. This project is
**unofficial** and is not affiliated with, sponsored or endorsed by Stardust Labs or the
Terralith authors.

**No Terralith code, worldgen data, data-pack files, assets, textures, models, sounds,
language files or jar are included in this repository or its packages**, and no modified or
converted Terralith data pack/mod is distributed here. To let Horizon players understand
Terralith's biomes and structures, this mod only references their ids and English display
names and shows its own translations of those names. Terralith is credited and linked as the
source of those names.

If you are a rights holder and believe any content here infringes your rights, please open
an issue at <https://github.com/Awin-G/horizon-travelers-titles/issues> (or contact Awin-G via
GitHub) and we will remove or revise the affected content promptly — no formal process
needed. See `NOTICE` for the full statement.

## Known limitations

- **Vanilla title appearance, not a custom card.** There is no custom HUD panel: the mod uses
  the vanilla title channel, so titles are centred, white with shadow, and fade in/stay/out.
  There is no configurable colour, size or position (`Horizon` 0.2 does not export
  `TextStyle` to mods), no custom sound, no action-bar text and no settings screen.
- **Terralith names are our own translations, not official.** They are AI-assisted and may
  differ from Terralith's official wording; no Terralith data pack/mod is included or
  distributed, and we remove or revise content if a rights holder asks. Terralith is still
  required in the world for its biomes and structures to generate; this mod only supplies
  the titles.
- **Structure detection boundaries.** `structures_at` only sees structure starts in loaded
  chunks that the generator can resolve. A structure may be noticed a tick or two after its
  chunk arrives; when several structures overlap at one position, one title is shown per
  entry burst (modded before vanilla, then alphabetical). Terralith's own data pack has some
  structures the generator reports as unread, so those may never generate; if one is present
  it still gets a title.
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
- **AI translations.** See [Names, languages and Terralith](#names-languages-and-terralith).
- Not ported from Traveler's Titles: custom title animations, sound effects, colours,
  blacklists, its other config options, or its exact HUD rendering. The feature set here is
  designed for Horizon around the vanilla title channel and adds structure titles.

## Screenshots

| | |
|---|---|
| ![Long structure title scaled to fit](screenshots/02-structure-title-scaling.png) | ![Biome title](screenshots/01-biome-title.png) |
| **Structure title, long name scaled to the screen** (English) | **Biome title** (English) |
| ![Dimension title](screenshots/03-dimension-title.png) | ![Chinese structure title](screenshots/04-structure-title-zh_cn.png) |
| **Dimension title** (English) | **Structure title in Chinese** (own keys, 145 languages) |
| ![Terralith biome title in Chinese](screenshots/05-terralith-title-zh_cn.png) | |
| **Terralith `forested_highlands` → 森林高地 / 群系** — this mod's own `zh_cn` translation, with Terralith installed (Terralith's official `zh_cn` says 林荫高地) | |
| ![Local fallback biome title in Chinese](screenshots/06-local-fallback-zh_cn.png) | |
| **Local fallback on a Horizon server without the mod** — 黑森林 / 群系 drawn by the client from its own world (no structure titles in this mode) | |

Captured in test worlds on the official Horizon launcher. Screenshots 01–04 are from a
vanilla-only test world; screenshot 06 is from a Horizon server without Traveler's Titles
(local fallback); screenshot 05 is from a test world with a locally installed Terralith mod
(not included in this repository).

## Verification

- **Static checks (local + CI):** `cargo fmt -- --check`, `cargo clippy --all-targets -- -D
  warnings`, `cargo test` (**11 tests**: id keys and fallbacks, own-name-before-id fallback
  order, config defaults/parsing/clamping, cooldown history, dwell/combat eligibility,
  long-title scaling and fade alpha, local-fallback cooldown and queue/combat rules),
  `python3 tools/verify_langs.py` (145 languages × 182
  keys: 95 Terralith biomes + 29 Terralith structures + 52 vanilla structures + 6
  labels/dimensions; no empty values or unexpected prefixes), `python3 tools/gen_names.py`
  (regenerates `src/own_names.rs` from `en_us.json`) and `cargo horizon-mod build` /
  `check` at Horizon `c666da0` all pass. `cargo horizon-mod check` reports no licence warning
  and no data errors; the release workflow rejects Terralith data/code/assets/jar in the
  package. (Locally the wasm32 target is installed for Rust 1.99.1, so `cargo horizon-mod
  check` was run with `RUSTUP_TOOLCHAIN=1.99.1-x86_64-unknown-linux-gnu`; CI installs the
  target for its toolchain.)
- **Package:** `travelers_titles-0.2.0.hmod` contains the 145 language files (182 keys
  each), `src/`, `Cargo.*`, `horizon-mod.toml`, `LICENSE`, `NOTICE`, `README.md`, `icon.png`
  and `uses.json`, and no Terralith code, worldgen data, assets, language files or jar. The
  release page and registry entry carry the final size and SHA-256; the release workflow
  builds the asset from the tag and rejects Terralith code/data/assets/jar in the package.
- **0.2.0 best-effort multiplayer (official launcher 0.2.111, Nightly `c666da0`, isolated
  launcher/game homes):**
  - A TT-only 0.2.0 client (`native-c666da0-c97bd3d2a775`, `left_out: []`) joined a Horizon
    dedicated server **without** TT (`native-c666da0-f5023a5dc3ba`, AppleSkin only) and drew
    `黑森林 / 群系` locally after the handshake grace + test dwell (screenshot 06); the
    server log had no `travelers_titles` title lines. The same client also joined a vanilla
    26.3 server and drew `黑森林 / 群系` locally.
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
    defaults are unchanged (5 s dwell, 10 min cooldown, 10/70/20 fades).
- **Official Horizon launcher 0.2.111, Nightly `c666da0`, isolated launcher/game homes:
  v0.1.1 release (historical).** The package was installed with `mods add-github` from the public
  repository's `v0.1.1` release (installed SHA-256 matched the registry entry); `native-build`
  succeeded with `left_out: []` both without Terralith/Tectonic and with Terralith + Tectonic
  Reworked, and the release build was verified in-world. See `CHANGELOG.md` for the full
  0.1.1 verification log and build IDs.
- **Own Terralith translation, in-world (0.1.1):** with a locally installed Terralith and
  Tectonic Reworked, entering `terralith:forested_highlands` logged
  `title kind=biome id=terralith:forested_highlands key=biome.terralith.forested_highlands`
  and displayed **森林高地 / 群系** — this mod's own `zh_cn` translation; Terralith's own
  `zh_cn` language file calls that biome 林荫高地. This proves the bundled own table takes
  precedence over Terralith's language files. Screenshot `05-terralith-title-zh_cn.png`
  (test build `native-c666da0-43376df9c2e1`, 4 native mods, `left_out: []`).
- **Fallback chain:** unit tests cover own English names that differ from a title-cased id
  (`terralith:alpha_islands_winter` → "Alpha Islands (Winter)", `terralith:rubble_desert` →
  "Desert Rubble", `minecraft:abandoned_camp_old_growth_spruce_taiga` → "Old Growth Spruce
  Taiga Abandoned Camp") and unknown ids (`terralith:brand_new_biome` → "Brand New Biome").
  In-game, the resolved selected-language/own-English/id order is the same code path.
- **0.1.0 regression evidence (still valid for the unchanged title logic):** the earlier
  public package `v0.1.0` (58 own keys, no Terralith names) was installed with
  `mods add-github` and tested headless: `minecraft:dark_forest` at tick 105 after the
  5-second dwell, `minecraft:plains`, `minecraft:the_nether`/`minecraft:overworld` on
  dimension changes, `minecraft:abandoned_camp_old_growth_spruce_taiga` (long English and
  Chinese names scaled to fit; screenshots 01–04), `minecraft:ocean_ruin_cold`, config
  defaults and hot reload, and the 10-minute cooldown suppressing a repeat entry. Those runs
  used `native-c666da0-3e0d0e1bb93d` (TT-only) and `native-c666da0-4ebe8f52ff37` (4 mods);
  the 0.1.0 release and notes remain available at tag `v0.1.0`.
- **Not verified:** multiple clients with different languages on one server, a 0.1.x server
  with a 0.2.0 client (0.1.x is `both` and keeps the old join check), Terralith/Tectonic
  content in local-fallback mode (the own translation table is used by the same code path),
  and a server-side config with custom fade timings on the first long remote title.

## Credits and licence

- **Original inspiration:** [Traveler's Titles](https://modrinth.com/mod/travelers-titles)
  by YUNG and contributors, LGPL-3.0-only. This project is an independent clean-room rewrite
  and extension: new Rust code for Horizon's server and client hooks; **no code, classes,
  mixins, textures, models, sounds, icons or language text from Traveler's Titles are
  included**. It is not a port or a translation, and is not affiliated with or endorsed by
  YUNG or the Traveler's Titles authors.
- **Terralith** by Stardust Labs (<https://www.stardustlabs.net>): not included; installed
  separately by the user if wanted. This project is unofficial and not affiliated with or
  endorsed by Stardust Labs. It contains no Terralith code, worldgen data, assets or language
  files; it references Terralith biome/structure ids and English names and shows its own
  translations of those names (AI-assisted, not official). Rights holders can ask us to
  remove or revise content via the issue tracker.
- **Minecraft / Mojang:** no code, assets or game-data tables included; vanilla biome names
  are read from the player's own game files at runtime.
- **This project** (code, icon, original translations): MIT, by Awin-G. See `LICENSE` and
  `NOTICE` for the full notices, including the AI-translation caveat.

Source and issues: <https://github.com/Awin-G/horizon-travelers-titles>.
