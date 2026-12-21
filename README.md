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
- **Long names fit the screen.** When a title or subtitle would run past the screen edge in
  the current language and font, the client scales that title down and keeps it centred,
  preserving the 2:1 title/subtitle hierarchy. Titles that already fit are drawn entirely by
  the vanilla title layer, unchanged.
- **145 languages for the mod's own names.** The package ships its own translations in 145
  languages for 58 keys: the three subtitle labels, the three dimensions (Overworld, The
  Nether, The End), and the names of **52 vanilla structures** — including the `Abandoned Camp`
  variants, `Dappled Forest` and the other 26.3 structures that Minecraft does not name in its
  own language files.
- **Vanilla biomes come from your game.** Vanilla biome names use the game's own
  `biome.minecraft.<id>` translations at runtime, in whatever language each player selected.
- **Terralith support when you install Terralith.** If a Terralith mod for Horizon is installed
  locally, its biomes and structures get titles too. Terralith's own language files provide
  its names in the 24 languages Terralith ships; in other languages the mod falls back to a
  name derived from the biome/structure id. **No Terralith data or translation is bundled**;
  see [Terralith](#terralith).
- **Per-save config, hot-reloaded.** `config/travelers_titles-server.toml`, or a copy in the
  world's `serverconfig/`, changes dwell, combat, cooldown, queues, fades and toggles without a
  restart. No commands and no settings screen.

## Compatibility and requirements

| | |
|---|---|
| Horizon | 26.3, native API 0.2; pinned to `c666da0ce8ba97d5542e9d321d40f9df10455e29` |
| Side | `both` — install it on the client (singleplayer / LAN host) or on the server |
| Mixin / module | none; API-only native mod (`capabilities = ["registries"]`) |
| Terralith | optional, not included; titles for Terralith biomes/structures need a locally installed Terralith mod |
| Minecraft / Mojang data | none included; no game-data tables; no copied language files |

**Multiplayer:** the title detection runs on the server side (`server_tick`), because structure
starts are only available there. For a remote server, install the mod on the server too; a
client-only install does not error, it simply receives no titles (vanilla biome names and the
scaling layer still work). In singleplayer and on a LAN host the integrated server runs the
same hooks, so one install is enough. The title text is sent as a translatable component, so
each player's own client resolves it in that player's selected language; a multi-client
different-language test has not been run.

## Install

**From GitHub in the official Horizon launcher** (no registry review; read the source first):

1. Mods → Add from GitHub → `https://github.com/Awin-G/horizon-travelers-titles`
   (or a release tag / commit URL), or from the CLI:
   `horizon-launcher mods add-github https://github.com/Awin-G/horizon-travelers-titles --trust-native-code`.
2. Build it when the launcher asks, or run
   `horizon-launcher native-build --trust-native-code --instance horizon`.
3. Start a world. The first title appears after staying 5 seconds in a biome or structure, or
   immediately after changing dimension.

The release asset `travelers_titles-0.1.0.hmod` can also be downloaded from the release page
and installed with `native-build`.

**Build from source** (needs the official `cargo-horizon-mod` for the pinned commit):

```sh
cargo horizon-mod build
cargo horizon-mod check target/horizon-mod/travelers_titles.hmod
```

The SDK is fetched into `.horizon/sdk` automatically. The repository also has an
official-style CI workflow (fmt, clippy, 8 unit tests, language check, project check, package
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

`min_ticks` was removed and is ignored; use `dwell_ticks`. Old `visited.txt` records without a
timestamp are treated as expired, so they do not block the first announcement under the new
default.

## Names, languages and Terralith

- **Bundled translation keys (58 per language, 145 languages):**
  `travelers_titles.subtitle.{biome,structure,dimension}`,
  `travelers_titles.dimension.minecraft.{overworld,the_nether,the_end}`, and
  `structure.minecraft.<id>` for the 52 vanilla structures MC 26.3 does not name itself.
  All values are original text written or translated for this project, **AI-assisted and not
  official translations**; they have not been reviewed by native speakers. English variants,
  constructed languages and small languages are best-effort, and a few proper names are left
  untranslated. Corrections are welcome as issues or pull requests.
- **Vanilla biomes** are resolved by the client from the player's own game language files
  (`biome.minecraft.<id>`); no Minecraft language file is copied into this package.
- **Terralith:** **no Terralith code, data, names or translations are bundled.** When a
  Terralith mod for Horizon is installed locally, its `biome.terralith.*` and
  `structure.terralith.*` entries come from that mod's own language files (Terralith ships 24
  languages), so its biomes and structures get their proper names in those languages. In other
  languages, and for the Terralith structures that Terralith itself leaves unnamed, the title
  falls back to a readable English name derived from the id (for example
  `terralith:cave/andesite_caves` → "Andesite Caves",
  `terralith:abandoned_camp/alpine_highlands` → "Abandoned Camp"). The earlier local
  development build that bundled 145-language Terralith translations is not published,
  because the Stardust Labs License does not allow redistributing Terralith's works or
  translations of them.
- **Fallback:** if no loaded language defines a key, the server's fallback is an English name
  derived from the id, so a missing translation never shows a raw key.

## Known limitations

- **Vanilla title appearance, not a custom card.** There is no custom HUD panel: the mod uses
  the vanilla title channel, so titles are centred, white with shadow, and fade in/stay/out.
  There is no configurable colour, size or position (`Horizon` 0.2 does not export
  `TextStyle` to mods), no custom sound, no action-bar text and no settings screen.
- **No Terralith translations bundled**, as described above. Terralith names rely on the
  locally installed Terralith's own language files; Terralith's 24 languages are the only
  languages in which its names are localized by this mod's setup.
- **Structure detection boundaries.** `structures_at` only sees structure starts in loaded
  chunks that the generator can resolve. A structure may be noticed a tick or two after its
  chunk arrives; when several structures overlap at one position, one title is shown per
  entry burst (modded before vanilla, then alphabetical). Terralith's own data pack has some
  structures the generator reports as unread, so those may never generate; if one is present
  it still gets a title.
- **Server side.** Titles need the mod on the server/integrated server. Dedicated-server and
  multi-client different-language setups were not separately tested; the code path is the
  same server API as the tested singleplayer world.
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
| **Dimension title** (English) | **Structure title in Chinese** (the same 58 own keys, 145 languages) |

Captured in a local test world with the release build on the official Horizon launcher.

## Verification

- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (**8 tests**:
  id keys and fallbacks, config defaults/parsing/clamping, cooldown history, dwell/combat
  eligibility, long-title scaling and fade alpha), `python3 tools/verify_langs.py` (145
  languages × 58 own keys, no `biome.*` or Terralith keys) and `cargo horizon-mod build` /
  `check` at Horizon `c666da0` all pass. The package is 241,883 bytes before the README
  verification text was finalised; the release page and registry entry carry the final size
  and SHA-256. `cargo horizon-mod check` reports no licence warning and no data errors.
- **Official Horizon launcher 0.2.111, Nightly `c666da0`, isolated launcher/game homes.**
  The package was installed with `mods add-github` from the public repository's `v0.1.0`
  release (the installed SHA-256 matched the registry entry), `native-build` produced
  `native-c666da0-…` with `left_out: []`, and a new test world ran headless. Log and
  screenshot evidence:
  - **Biome:** title logged for `minecraft:dark_forest` at tick 105 (after the 5-second dwell)
    and for `minecraft:plains` on a later entry; screenshot `01-biome-title.png`.
  - **Structure:** `minecraft:abandoned_camp_old_growth_spruce_taiga` logged after its 5-second
    dwell; its long English name scaled down to fit at 4x while keeping the subtitle 2:1, and
    the Chinese name `原始云杉针叶林废弃营地` did the same; screenshots
    `02-structure-title-scaling.png` and `04-structure-title-zh_cn.png`. A second vanilla
    structure (`minecraft:ocean_ruin_cold`) was also detected while moving through a world.
  - **Dimension:** `minecraft:the_nether` and `minecraft:overworld` titles logged on dimension
    changes; screenshot `03-dimension-title.png`.
  - **Config:** defaults generated at `config/travelers_titles-server.toml` with
    `first_time_only = false`, `cooldown_ticks = 12000`, `dwell_ticks = 100`,
    `combat_ticks = 160`. Editing the file to `dwell_ticks = 20`, `cooldown_ticks = 0` and
    toggling `show_biomes` / `show_structures` / `show_dimensions` hot-reloaded within about a
    second and changed what announced (structure re-announced after 20 ticks).
  - **Cooldown:** with the default `cooldown_ticks = 12000`, leaving `minecraft:forest` and
    re-entering it within the same session did not announce it again; the title log stayed
    unchanged for 6.5 s after the re-entry.
  - No worldgen errors or panics; the only worldgen lines were Terralith's own data-pack
    warnings in the combined run.
- **With a locally installed Terralith** (private test build; not bundled): the same package
  loaded alongside Terralith and Tectonic Reworked (`native-c666da0-383f25f2f50e`, 4 native
  mods, `left_out: []`). Entering `terralith:alpine_highlands` produced the title
  `高山高地` / `群系` from Terralith's own `zh_cn` language file, proving the public package
  resolves Terralith names at runtime without shipping any Terralith text; `minecraft:forest`
  was titled in the same world, and its repeat was suppressed by the cooldown.
- **Not verified on the official build:** multiplayer multiple clients with different
  languages, a dedicated server, and the remote-server custom-fade fallback. The title
  sending/cooldown/dwell/combat logic was tested in the local development build over many
  worlds in earlier iterations; the final code is the same and the official build re-verified
  the title paths listed above.

## Credits and licence

- **Original inspiration:** [Traveler's Titles](https://modrinth.com/mod/travelers-titles)
  by YUNG and contributors, LGPL-3.0-only. This project is an independent clean-room rewrite
  and extension: new Rust code for Horizon's server and client hooks; **no code, classes,
  mixins, textures, models, sounds, icons or language text from Traveler's Titles are
  included**. It is not a port or a translation, and is not affiliated with or endorsed by
  YUNG or the Traveler's Titles authors.
- **Terralith** by Stardust Labs: not included; installed separately by the user if wanted.
  No Terralith data, names or translations are in this repository or release.
- **Minecraft / Mojang:** no code, assets or game-data tables included; vanilla biome names
  are read from the player's own game files at runtime.
- **This project** (code, icon, original translations): MIT, by Awin-G. See `LICENSE` and
  `NOTICE` for the full notices, including the AI-translation caveat.

Source and issues: <https://github.com/Awin-G/horizon-travelers-titles>.
