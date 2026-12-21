# Changelog

## 0.1.1 — own Terralith translations for all 145 languages; own-name fallback; rights-holder notice

Adds this project's own translations of the Terralith names to the public package and makes
the fallback order use our own English name before deriving a name from the id.

### Added and changed

- **145 languages × 182 keys, all own translations.** Adds 95 Terralith biomes
  (`biome.terralith.<id>`) and 29 Terralith structures (`structure.terralith.<id>`, 11 named
  by Terralith and 18 named by this project) to the 52 vanilla structures, 3 dimensions and 3
  labels. The 85 `FULL` languages were already self-authored; for 0.1.1 the 24 official
  languages were also given complete own translations of the 106 Terralith names (they
  previously resolved Terralith names at runtime from a locally installed Terralith's own
  language files, with only a few overrides bundled), and the 30 languages derived from them
  follow their base. No Terralith official translation table is copied into the package.
- **Fallback: own English name before the id.** `src/own_names.rs` (generated from the bundled
  `en_us.json` by `tools/gen_names.py`) maps biome/structure ids to the mod's own English
  names; `english_biome_name`/`english_structure_name` now try that table before the
  title-cased id fallback. For example `terralith:alpha_islands_winter` falls back to
  "Alpha Islands (Winter)" and `terralith:rubble_desert` to "Desert Rubble"; an unknown id
  such as `terralith:brand_new_biome` still derives "Brand New Biome". New unit test: 9 tests
  total.
- **No Terralith code/data/assets/language files.** The package only references Terralith
  biome/structure ids and English names and shows own translations of them. `NOTICE`,
  `README.md`, `horizon-mod.toml` and the registry entry state the attribution, AI-assisted
  own-translation provenance, no affiliation, and a rights-holder contact/removal commitment.
  The release workflow rejects Terralith code/data/assets/jar in the package.
- **Screenshot 05** (`05-terralith-title-zh_cn.png`): Terralith `forested_highlands` shows
  this mod's own `zh_cn` translation **森林高地 / 群系** while Terralith is installed
  (Terralith's own `zh_cn` says 林荫高地) — proof that the own table is used.
- Version bump to 0.1.1; `registry/` kit updated to the 0.1.1 asset and five screenshots.
  0.1.0 remains available at tag `v0.1.0` as the first public release (58 own keys, no
  Terralith names).

### Verification

- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (9 passed),
  `python3 tools/verify_langs.py` (145 × 182; 95 Terralith biomes + 29 Terralith structures +
  52 vanilla structures + 6 labels/dimensions), `python3 tools/gen_names.py`, and
  `cargo horizon-mod check`/`build` at Horizon `c666da0` all pass.
- Package `travelers_titles-0.1.1.hmod`: **485,216 bytes**, SHA-256
  `b2a78dc9ef9938d9eaff7f8b076f03444efe22eebae2793b7e6b06ba60e4706a`; clean-archive rebuild and
  the GitHub Actions Release build match; the registry entry and PR body carry the same value.
- Official Horizon launcher 0.2.111 (isolated homes, Nightly `c666da0`):
  `mods add-github` installed `v0.1.1` (SHA-256 matched; origin tag/commit/asset recorded);
  `native-build` succeeded with `left_out: []` both TT-only (`native-c666da0-c4086716ef4f`,
  appleskin_hzn + travelers_titles 0.1.1) and with the 4 native mods (Terralith + Tectonic
  Reworked; `native-c666da0-9af02eed0b0b`). Release-build world `TT-rel11` (seed 42): logged
  `title kind=biome id=terralith:forested_highlands key=biome.terralith.forested_highlands`
  at tick 1896 and displayed **森林高地 / 群系**; TT-only world `TT-011`: logged
  `minecraft:old_growth_pine_taiga` at tick 24 (dwell_ticks=20 test config).
- Own-translation runtime evidence: in a world with a locally installed Terralith +
  Tectonic Reworked, entering `terralith:forested_highlands` logged
  `title kind=biome id=terralith:forested_highlands key=biome.terralith.forested_highlands`
  and displayed **森林高地 / 群系** (own zh_cn; Terralith's official zh_cn is 林荫高地),
  screenshot `05-terralith-title-zh_cn.png` (`native-c666da0-43376df9c2e1`, same package
  content, local build before release).
- Provenance comparison: of the 2,544 Terralith official entries across the 24 official
  languages, 640 of our own renderings coincide with Terralith's official translation
  (25.2%, mostly proper names and short terms) and 1,904 differ; the 85 `FULL` languages
  were already self-authored and were not re-translated.
- 0.1.0 regression evidence (biome/structure/dimension titles, long-title scaling, config
  defaults/hot reload, 10-minute cooldown) remains as recorded in the 0.1.0 section below;
  the title-detection/scheduling logic is unchanged in 0.1.1.
- Not separately verified: multiple clients with different languages, a dedicated server,
  and the remote-server custom-fade fallback.

## 0.1.0 — first public release

Traveler's Titles for Horizon 26.3: localized biome, structure and dimension title cards
when you enter somewhere new. This is the first public release of the clean-room rewrite
(previously developed locally as 0.4.0); it is not a port or translation of Traveler's
Titles and contains no upstream code, assets or language text.

### Features

- Biome, structure and dimension titles over Horizon's vanilla title channel, in each
  player's own language (translatable components with an English fallback derived from the
  id), with vanilla fade-in/stay/fade-out.
- Five-second dwell (`dwell_ticks = 100`) before biome/structure titles; leaving or
  switching restarts the timer. Dimension titles appear immediately.
- Combat deferral (`combat_ticks = 160`, 8 s): damage taken or dealt postpones biome and
  structure titles; another hit restarts the wait; cancelled titles are not recorded.
- Repeat behaviour (`first_time_only = false` by default): every entry can announce again,
  but the same biome/structure/dimension is skipped for `cooldown_ticks = 12000` (10 minutes,
  real time). Last-shown times persist in `<world>/horizon-mod-data/travelers_titles/visited.txt`
  across reloads. `first_time_only = true` restores once-per-save; `cooldown_ticks = 0`
  disables the cooldown.
- Long titles scale down to the screen in the current language and font, keeping the 2:1
  title/subtitle hierarchy; titles that fit are drawn by the vanilla layer unchanged.
- Per-save server config (`config/travelers_titles-server.toml` or
  `<world>/serverconfig/travelers_titles-server.toml`), hot-reloaded, with toggles for
  biomes/structures/dimensions, vanilla toggles, dwell, combat, gap, fades and probe logging.
- Own translations in 145 languages for the mod's own 58 keys: three subtitle labels, three
  dimensions and 52 vanilla structure names (including the 26.3 structures that Minecraft's
  own language files do not name). Vanilla biome names come from the player's game lang at
  runtime.
- Terralith support when a Terralith mod for Horizon is installed locally: its own language
  files supply its biome/structure names in the 24 languages Terralith ships, with an
  id-derived English fallback elsewhere. **No Terralith data, names or translations are
  bundled** (Stardust Labs License).

### Packaging, licensing and data

- MIT code and original text; original icon; includes `LICENSE` and `NOTICE`.
- Clean-room rewrite inspired by Traveler's Titles by YUNG (LGPL-3.0-only): no upstream
  code, assets or language text; not a port or translation; not affiliated or endorsed.
- No Minecraft/Mojang code, assets, language files or game-data tables: vanilla biome names
  resolve from the player's own game files at runtime; structure/dimension translations are
  original AI-assisted text.
- No Terralith language data: 11,662 Terralith biome values and 4,018 Terralith structure
  values that existed in the local development build are not in the public package; the
  release contains no `biome.*` or `structure.terralith.*` keys.
- Pinned to Horizon `c666da0` and API-only (no mixins/modules); package format
  `native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.
- CI: language verification, project check, fmt/clippy, 8 unit tests, package build/check.
- Official launcher 0.2.111 (Nightly `c666da0`, isolated homes): `mods add-github` installed
  the `v0.1.0` release (SHA-256 matched); `native-build` produced
  `native-c666da0-3e0d0e1bb93d` (API-only; `left_out: []`) without Terralith/Tectonic and
  `native-c666da0-4ebe8f52ff37` (4 native mods; `left_out: []`) with Terralith + Tectonic
  Reworked. The Tectonic/Terralith-free headless runs used an earlier build from the same
  source (`native-c666da0-26a3043c3011`; only the README text changed afterwards). Headless
  worlds verified biome titles (`minecraft:dark_forest`, `minecraft:plains`),
  a long structure title scaled to the screen (`minecraft:abandoned_camp_old_growth_spruce_taiga`,
  English and Chinese), a second structure (`minecraft:ocean_ruin_cold`), dimension titles
  (`minecraft:the_nether`, `minecraft:overworld`), default 10-minute cooldown suppression on
  re-entry, config generation and hot reload, and the Terralith runtime name resolution
  (`terralith:alpine_highlands` → `高山高地` in `zh_cn` from Terralith's own lang). Screenshots
  in `screenshots/01`–`04`. The earlier local 0.2/0.3/0.4 iteration logs remain in the
  workspace review archive, not in the public repository.
