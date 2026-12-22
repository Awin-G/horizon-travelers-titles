# Changelog

## 0.2.0 — best-effort multiplayer: `side = "client"`, server presence handshake and local fallback

Makes the mod a "best effort" client mod: it never blocks joining a server, shows structure
titles when the server also has it, and still shows biome and dimension titles locally when
the server does not.

### Added and changed

- **Manifest `side = "client"`.** Traveler's Titles is no longer part of Horizon's join-time
  `horizon:mod_list`, so a client with it joins a server without it, and a server with it
  admits clients without it. (0.1.x was `both` and kept the old all-or-nothing join check;
  a server with 0.1.x still expects a matching client.)
- **Optional presence handshake.** A server with the mod declares an optional play-phase
  clientbound payload `travelers_titles:server_present` (version `1`) and sends it to each
  player on `player_logged_in`. A client with the mod receives it and leaves title detection
  (including structure queries) to the server; it resets the flag on every new connection.
  The payload is optional, so a server with the mod still admits vanilla clients, clients
  without the mod and older clients; a client with the mod still joins servers that do not
  declare the channel (Horizon servers without the mod and vanilla servers).
- **Local fallback for servers without the mod.** When no presence marker arrives, the client
  draws biome and dimension titles itself from its own copy of the world:
  `client_tick_pre` reads the local player's position and dimension and
  `LevelRef::client_biome`, and `gui_layer_pre` draws the title at the vanilla title layer's
  paint point (with the same `fit_title_scales` long-title fitting). It has a 40-tick grace
  period for the handshake, uses the same dwell / combat / cooldown / queue-gap / fade rules,
  and defers titles while a server title (for example `/title`) is showing. Combat in the
  fallback is fed by `client_living_hurt` (the local player as victim or causing/direct
  entity).
- **Client fallback config.** `config/travelers_titles-client.toml` is registered as a
  `Client` config and hot-reloads; it accepts `first_time_only`, `cooldown_ticks`,
  `show_biomes`, `show_dimensions`, `show_vanilla_biomes`, `dwell_ticks`, `combat_ticks`,
  `gap_ticks`, `fade_in`, `stay` and `fade_out`. Its cooldown/visited record is in memory for
  the current game session only (the client does not write to a remote world).
- **Server mode is unchanged** (`server_tick`, `biome_at`, `structures_at`, `visited.txt`,
  `living_damage_post`) and now also sends the presence marker. `config_unloading` resets the
  server config and state when a world's server config is dropped.
- **Limits:** local fallback has no structure titles (clients never receive structure starts,
  and `LevelRef::structures_at` is server-only), and its combat/cooldown state is session
  local. Structure titles still need the mod on the server/integrated server. A world saved
  with TT on a client where it is removed still triggers Horizon's world-open missing-mod
  prompt (engine behaviour for client-side code mods).
- **Screenshot 06** (`06-local-fallback-zh_cn.png`): `黑森林 / 群系` drawn by the local
  fallback on a Horizon server without the mod.
- **Registry entry/PR body disclose the default title log** (`log_titles = true` writes one
  `[travelers_titles] title ...` line per title sent, alongside the `visited.txt` disclosure),
  following the optional review note on the merged 0.1.1 PR #3486.
- The registry entry **keeps the merged 0.1.1 version block and appends 0.2.0**; the registry
  check refuses removing an old version (`0.1.1: removed; take it down in revoked.toml
  instead`).
- Registry check limits: the summary is capped at 160 characters (shortened to 157), and each
  screenshot must be at most 1024 KiB; screenshot 06 was resized from 1856×1044 to 1408×792
  (782,331 bytes, matching 01–05) and is not part of the `.hmod` package.
- **Registry update accepted:** the 0.2.0 update PR
  [#3707](https://github.com/horizon-rust/horizon-mods/pull/3707) was merged on
  2026-12-22T15:54:30Z (merge commit `40e4138e4f483e82c596f6d75447812aca90a9b3`); upstream
  `main` now lists 0.2.0 and 0.1.1 for `travelers_titles`, with screenshot 06. `fetch`,
  `stage` and `check` all passed on head `1f14bdd1`.
- Version bump to 0.2.0; README, manifest description and registry kit updated. 0.1.1 remains
  at tag `v0.1.1`; `v0.1.0` at its tag.

### Verification

- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
  (**11 passed**; two new tests cover local-fallback tick cooldown/first-time-only and the
  local queue's dimension retention / combat cancellation), `python3 tools/verify_langs.py`
  (145 × 182), `python3 tools/gen_names.py`, and `cargo horizon-mod check`/`build` at Horizon
  `c666da0` all pass; `cargo horizon-mod fits` reports `c666da0 made for`.
- Package `travelers_titles-0.2.0.hmod`: **493,516 bytes**, SHA-256
  `0dd8972596ba96fbfad07d0afaf0244607bd698d7aa919f53d1d5e3e46f60122`; the GitHub Actions
  Release workflow built it from tag `v0.2.0` and the release asset's SHA-256 digest matches
  the local build; the registry entry/PR body carry the same value. 155 files; no Terralith
  code/data/assets/jar.
- **Official Horizon launcher 0.2.111, Nightly `c666da0`, isolated launcher/game homes:**
  - TT-only client `native-c666da0-c97bd3d2a775` (`left_out: []`) joined a Horizon dedicated
    server **without** TT (`native-c666da0-f5023a5dc3ba`, AppleSkin only): joined, and the
    local fallback drew `黑森林 / 群系` after the handshake grace + test dwell; the server
    log had no `travelers_titles` title lines. The same client joined a vanilla 26.3 server
    and drew `黑森林 / 群系` locally.
  - The same client joined a Horizon dedicated server **with** TT 0.2.0: the presence payload
    was received, the server logged `title ... id=minecraft:dark_forest`, and the client
    showed `黑森林 / 群系` from the server's title packet. Singleplayer world
    `TT-hybrid-sp2` logged and showed `丛林 / 群系` through the integrated server.
  - A client **without** TT (`native-c666da0-f5023a5dc3ba`, AppleSkin only) joined the TT
    0.2.0 dedicated server with no disconnect or payload errors and received the server's
    title.
  - Local-fallback dimension title (`minecraft:overworld` → `主世界 / 维度`) was queued and
    started on a Nether→Overworld teleport; local combat: after 1 damage the biome title was
    queued at tick 181 instead of 21 (160 combat + 20 dwell ticks); switching the same client
    from a TT server to a no-TT server reset the presence flag and the local fallback ran
    again.
  - Test config during these runs: `dwell_ticks = 20`, `cooldown_ticks = 0`,
    `fade_in = 2`, `fade_out = 2`, `stay = 100`, server `log_probe = true`. Defaults are
    unchanged.
- **Follow-up:** a pure-client structure display needs Horizon to expose client-available
  structure data. The design/upstream proposal work is tracked separately in
  `docs/research/horizon-client-structure-api.md`; once accepted, TT can drop the server-only
  requirement for structure titles.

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
