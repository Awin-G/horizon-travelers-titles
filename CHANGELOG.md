# Changelog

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
