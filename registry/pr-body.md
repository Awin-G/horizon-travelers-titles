**Project:** `travelers_titles` (new native mod) — **updated to 0.1.1**

**File:** https://github.com/Awin-G/horizon-travelers-titles/releases/download/v0.1.1/travelers_titles-0.1.1.hmod

New project entry `mods/travelers_titles.toml`, icon `icons/travelers_titles.png`, and five
screenshots (`screenshots/travelers_titles/01-biome-title.png` …
`05-terralith-title-zh_cn.png`).

- [x] I made it, or I am allowed to publish it, under the licence the entry names.
- [ ] If it ports or translates another mod, the original's licence allows it (or its authors agreed), and my page credits and links the original.
- [x] It has no code, assets or data from Minecraft, Mojang or Microsoft, and nothing that harms players.
- [x] I read and accept the [mod policy](https://github.com/horizon-rust/horizon-mods/blob/main/MOD-POLICY.md): I am this project's author or publisher and responsible for it; the Horizon project is not.
- [x] The `source` link has the code this file was built from.
- [x] I ran `cargo horizon-mod check <file>` and it passed.

> **What changed since the earlier 0.1.0 push:** 0.1.0 was the first public release (58 own
> keys; Terralith names were not bundled). Per reviewer/user feedback, 0.1.1 makes the
> package self-contained with our **own translations of the Terralith names in all 145
> languages** (182 keys each), adds a fallback through our own English name before the
> id-derived name, and adds the rights-holder/takedown notice. The old `v0.1.0` release and
> its asset are unchanged; the entry now points at `v0.1.1`. No Terralith code, worldgen/
> data-pack data, assets or language files are included in either release.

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
- The 145-language files are the mod's own original text for **182 keys**: the three subtitle
  labels, three dimensions, 52 vanilla structures (including the 26.3 structures Minecraft
  does not name itself), **95 Terralith biomes** and **29 Terralith structures**. They were
  written or translated for this project with AI assistance. No Minecraft language file and
  no upstream Traveler's Titles language text is copied; vanilla biome names are resolved
  from the player's own game files at runtime (`biome.minecraft.<id>`).

### Terralith: own translations, no Terralith code/data/language files

[Terralith](https://modrinth.com/mod/terralith) is created by Stardust Labs and is **not
included**. This project is unofficial and not affiliated with, sponsored or endorsed by
Stardust Labs or the Terralith authors. **No Terralith code, worldgen/data-pack data,
assets, textures, models, sounds, language files or jar are in the repository or package**,
and no modified or converted Terralith data pack/mod is distributed.

To show a title for a Terralith biome/structure, the mod only references the Terralith
biome/structure id and English display name and shows its **own** translation of that name:

- 95 Terralith biomes + 11 Terralith-named structures + 18 structures Terralith leaves
  unnamed (named by this project) = 29 Terralith structures;
- the 85 `FULL` languages already carried self-authored Terralith translations; for 0.1.1
  the 24 official languages were also given complete own translations of the 106 Terralith
  names, and the 30 languages derived from them follow their base. All 145 × 182 entries are
  now the mod's own text, not Terralith's language files;
- independence check: of 2,544 Terralith entries across the 24 official languages, 640
  (25.2%) coincide with Terralith's official translation (mostly proper names and short
  terms) and 1,904 differ — for example our `zh_cn` for `terralith:forested_highlands` is
  **森林高地**, where Terralith's `zh_cn` says 林荫高地;
- translations are **AI-assisted, not official**, and not reviewed by native speakers;
- Terralith is credited and linked as the source of the biomes/structures identified;
- **Rights holders:** if Stardust Labs or anyone else believes any content here infringes
  their rights, please open an issue at
  <https://github.com/Awin-G/horizon-travelers-titles/issues> (or contact Awin-G via
  GitHub) and we will remove or revise the affected content promptly — no formal process
  needed. This notice is in `NOTICE`, the README and the entry.

This is a compatibility/identification use of names plus our own translations, not a port
or translation of Terralith; the entry's second checkbox remains about the clean-room
Traveler's Titles rewrite and stays unticked for that reason.

### Details

- **Release asset:** `travelers_titles-0.1.1.hmod`, **485216 bytes**, SHA-256
  `b2a78dc9ef9938d9eaff7f8b076f03444efe22eebae2793b7e6b06ba60e4706a`, attached to tag `v0.1.1`:
  https://github.com/Awin-G/horizon-travelers-titles/releases/download/v0.1.1/travelers_titles-0.1.1.hmod
  (0.1.0 remains at its tag as the earlier public package.)
- **Format:** `native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`,
  portable. API-only: no mixins or native modules.
- **Built and checked with `cargo-horizon-mod` at Horizon `c666da0`** (Nightly 2026-12-20):
  `cargo horizon-mod build` produces `target/horizon-mod/travelers_titles.hmod`;
  `cargo horizon-mod check` passes with no licence warning and no data errors. The release
  workflow runs `verify_langs.py`, builds, checks the package and rejects any Terralith
  code/data/assets/jar in it.
- **Local checks:** `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` (**9 tests**: keys/fallbacks, own-English-name-before-id fallback order,
  config defaults/parsing/clamping, cooldown history, dwell/combat eligibility,
  long-title scaling, fade alpha), `python3 tools/verify_langs.py` (145 languages × 182 keys;
  no empty values/unexpected prefixes), `python3 tools/gen_names.py` (regenerates
  `src/own_names.rs` from `en_us.json`), project `cargo horizon-mod check`, package build
  and `cargo horizon-mod check <hmod>`.
- **Fallback order:** selected language → our own English name for the biome/structure id
  (`src/own_names.rs`, generated from `en_us`; e.g. `terralith:alpha_islands_winter` →
  "Alpha Islands (Winter)", `terralith:rubble_desert` → "Desert Rubble") → title-cased id
  fallback (only for unknown ids). Unit test covers all three steps.
- **Official Horizon launcher 0.2.111** (Nightly `c666da0`, isolated launcher/game homes):
  - `mods add-github https://github.com/Awin-G/horizon-travelers-titles --trust-native-code`
    installed release `v0.1.1` (SHA-256 matched);
  - `native-build --trust-native-code` produced `native-c666da0-c4086716ef4f` (API-only;
    `left_out: []`) without Terralith/Tectonic, and `native-c666da0-9af02eed0b0b` (four
    native mods; `left_out: []`) alongside Terralith + Tectonic Reworked;
  - own-translation evidence in a Terralith + Tectonic world: entering
    `terralith:forested_highlands` logged
    `title kind=biome id=terralith:forested_highlands key=biome.terralith.forested_highlands`
    and displayed **森林高地 / 群系** — our own `zh_cn` table, not Terralith's language file
    (Terralith official `zh_cn` is 林荫高地); screenshot
    `05-terralith-title-zh_cn.png` (captured with test build
    `native-c666da0-43376df9c2e1`, 4 native mods, same package content);
  - 0.1.0 regression runs verified: biome titles `minecraft:dark_forest` /
    `minecraft:plains`; structure `minecraft:abandoned_camp_old_growth_spruce_taiga` (long
    English and Chinese names scaled to the screen) and `minecraft:ocean_ruin_cold`;
    dimension `minecraft:the_nether` / `minecraft:overworld`; default 10-minute cooldown
    suppressing a repeat forest entry; config generation and hot reload (`dwell_ticks`
    100→20, `cooldown_ticks` 12000→0, toggles); no worldgen errors or panics. The
    title-detection/scheduling code is unchanged in 0.1.1.
- **Source:** <https://github.com/Awin-G/horizon-travelers-titles> (MIT; `LICENSE`, `NOTICE`).
  Icon and screenshots are original/own captures; screenshot 05 is from a test world with
  Terralith installed; 01–04 contain no Terralith/Tectonic content.
- **Known limitations (also in the entry and README):** vanilla title-channel appearance
  only (no colour/size/position/sound/config screen; fixed white with shadow); remote servers
  need the mod server-side; dedicated-server and multi-client different-language setups not
  separately tested; structure detection only in loaded chunks and one title per overlapping
  burst; combat only on resolved damage; Terralith names are our own AI-assisted translations
  (not official; wording differs from official where noted, proper names may match); Terralith
  must be installed in the world for its biomes/structures to exist; rights holders can ask
  for removal/change via the issue tracker.
