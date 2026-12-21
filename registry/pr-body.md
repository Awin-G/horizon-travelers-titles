**Project:** `travelers_titles` (new native mod)

**File:** https://github.com/Awin-G/horizon-travelers-titles/releases/download/v0.1.0/travelers_titles-0.1.0.hmod

New project entry `mods/travelers_titles.toml`, icon `icons/travelers_titles.png`, and four screenshots
(`screenshots/travelers_titles/01-biome-title.png` … `04-structure-title-zh_cn.png`).

- [x] I made it, or I am allowed to publish it, under the licence the entry names.
- [ ] If it ports or translates another mod, the original's licence allows it (or its authors agreed), and my page credits and links the original.
- [x] It has no code, assets or data from Minecraft, Mojang or Microsoft, and nothing that harms players.
- [x] I read and accept the [mod policy](https://github.com/horizon-rust/horizon-mods/blob/main/MOD-POLICY.md): I am this project's author or publisher and responsible for it; the Horizon project is not.
- [x] The `source` link has the code this file was built from.
- [x] I ran `cargo horizon-mod check <file>` and it passed.

### Why the second box is not checked: clean-room rewrite, not a port or translation

This is **not a port or translation** of Traveler's Titles. It is an independent clean-room
rewrite of the idea (configurable title cards on entering a biome/structure/dimension),
written as new Rust code for Horizon's native API. Per the rewrite case of promise 2 in the
mod policy, it copies nothing of the original: no source, classes, mixins, textures, models,
sounds, icons or language text. The original [Traveler's Titles](https://modrinth.com/mod/travelers-titles)
by YUNG and contributors is LGPL-3.0-only; it is credited and linked on the page, in `NOTICE`
and here as the inspiration and namesake. The name is kept as a tribute. This project is not
affiliated with, sponsored or endorsed by YUNG or the Traveler's Titles authors.

- New Rust code uses Horizon's `server_tick` / `living_damage_post` / `gui_layer_pre` hooks
  and the vanilla title channel; the mod's feature set extends the idea with structure titles,
  dwell/combat/cooldown timing and long-title fitting.
- The 145-language files are the mod's own original text for 58 keys (three subtitle labels,
  three dimensions and 52 vanilla structure names), written or translated with AI assistance
  for this project. No Minecraft language file and no upstream language text is copied:
  vanilla biome names are resolved from the player's own game files at runtime
  (`biome.minecraft.<id>`).
- **No Terralith data.** Terralith is under the Stardust Labs License, which does not allow
  redistributing its works or translations of them. The public package contains **no**
  Terralith biome/structure names or translations (11,662 Terralith biome values and 4,018
  Terralith structure values of the local development build were removed). When a Terralith
  mod is installed locally, its own language files supply Terralith names in the 24 languages
  it ships; elsewhere the mod falls back to an id-derived English name. This was verified in
  a combined run: `terralith:alpine_highlands` showed `高山高地` from Terralith's own `zh_cn`
  language file.

### Details

- **Release asset:** `travelers_titles-0.1.0.hmod`, 242897 bytes, SHA-256
  `b3e6d9ec735d198ec0946b677b5f18c20a1b9856e14ba97275b75bd0d9710244`, attached to tag `v0.1.0`:
  https://github.com/Awin-G/horizon-travelers-titles/releases/download/v0.1.0/travelers_titles-0.1.0.hmod
- **Format:** `native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`,
  portable. API-only: no mixins or native modules; `e59da909` is the list-backed mixins pin.
- **Built and checked with `cargo-horizon-mod` at Horizon `c666da0`** (Nightly 2026-12-20):
  `cargo horizon-mod build` produces `target/horizon-mod/travelers_titles.hmod`;
  `cargo horizon-mod check` passes with no licence warning and no data errors.
- **Official Horizon launcher 0.2.111** (Nightly `c666da0`, isolated launcher/game homes):
  - `mods add-github https://github.com/Awin-G/horizon-travelers-titles --trust-native-code`
    installed release `v0.1.0` (SHA-256 matched);
  - `native-build --trust-native-code` produced `native-c666da0-3e0d0e1bb93d`
    (API-only; `left_out: []`) without Terralith/Tectonic, and
    `native-c666da0-4ebe8f52ff37` (four native mods; `left_out: []`) alongside Terralith +
    Tectonic Reworked; the Tectonic/Terralith-free headless runs used an earlier build from
    the same source (`native-c666da0-26a3043c3011`; only the README text changed afterwards);
  - headless worlds verified: biome titles `minecraft:dark_forest` / `minecraft:plains`;
    structure `minecraft:abandoned_camp_old_growth_spruce_taiga` (long English and Chinese
    names scaled to the screen) and `minecraft:ocean_ruin_cold`; dimension
    `minecraft:the_nether` / `minecraft:overworld`; default 10-minute cooldown suppressing
    a repeat forest entry; config generation and hot reload (`dwell_ticks` 100→20,
    `cooldown_ticks` 12000→0, toggles); Terralith runtime name resolution as above;
  - screenshots in the repository `screenshots/` and in the PR; no worldgen errors or panics.
- **Local checks:** `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` (8 tests: keys/fallbacks, config parsing/defaults/clamping, cooldown history,
  dwell/combat eligibility, long-title scaling, fade alpha), `python3 tools/verify_langs.py`
  (145 languages × 58 own keys; rejects `biome.*` and `structure.terralith.*`), project
  `cargo horizon-mod check`, package build and `cargo horizon-mod check <hmod>`. CI workflow
  in `.github/workflows/ci.yml`; release workflow builds the tag asset.
- **Source:** <https://github.com/Awin-G/horizon-travelers-titles> (MIT; `LICENSE`, `NOTICE`).
  Icon and screenshots are original/own captures; no Mojang or upstream assets.
- **Known limitations (also in the entry and README):** vanilla title-channel appearance
  only (no colour/size/position/sound/config screen; fixed white with shadow); remote servers
  need the mod server-side; dedicated-server and multi-client different-language setups not
  separately tested; multi-client different languages were not run; AI-assisted translations
  for 145 languages; Terralith translations are not bundled (names from installed Terralith
  in its 24 languages, id-derived fallback elsewhere); structure detection only in loaded
  chunks and one title per overlapping burst; combat only on resolved damage.
