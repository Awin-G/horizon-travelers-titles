**Project:** `travelers_titles` (native mod, existing entry) — **updated to 0.3.0**

**File:** https://github.com/Awin-G/horizon-travelers-titles/releases/download/v0.3.0/travelers_titles-0.3.0.hmod

> **Update for the existing entry:** `travelers_titles` 0.2.0 was merged in #3707 on
> 2026-12-22. This PR adds **0.3.0** and keeps the `0.2.0` and `0.1.1` version blocks for
> history (release asset `travelers_titles-0.3.0.hmod`, SHA-256
> `e2e9dcad52f7915a07f408a8b85e5680288f2b706c51b42a251dd61eeccf626f`). The local-only 0.2.1 presentation prep was never tagged or released;
> its eight BSL screenshots, README/NOTICE/registry cleanup and version bump are folded
> into 0.3.0. The main change is the expanded own-name fallback: the table now covers
> **646 modded names (241 biomes + 405 structures) from 24 Horizon worldgen mods** — the
> old 182-key table already had 95 biomes + 29 structures, and 0.3.0 adds **522 new keys**
> (146 biomes + 376 structures) from **23 more Horizon worldgen mods** — in all 145
> languages, **704 keys** per language. No title-code, config or multiplayer changes from
> 0.2.0. No other registry entry changes.

### What changed in 0.3.0

- **Name table:** 704 keys per language (was 182); **24 Horizon worldgen mods / 646
  modded names (241 biomes + 405 structures)** in total. 0.3.0 adds **146 biomes + 376
  structures** from 23 mods (the old table already had 95 biomes + 29 structures from
  Terralith):
  - biomes: Regions Unexplored 71, TerraForged 17, Eternal Starlight 15, Twilight Forest 14,
    Undergarden 20, The Bumblezone 9;
  - structures: The Bumblezone 33, Undergarden 1, YUNG's Better mods 25
    (`betterdeserttemples` 1, `betterdungeons` 5, `betterfortresses` 1,
    `betterjungletemples` 1, `bettermineshafts` 13, `betteroceanmonuments` 1,
    `betterstrongholds` 1, `betterwitchhuts` 2), Repurposed Structures 71, Moog's
    `mvs` 130 / `mns` 52 / `mss` 35 / `mes` 5, MoStructures 21, Underground Villages 1,
    Spelunkery 1, Deeper and Darker 1.
- **English labels:** 514 unique labels; 6 already existed in the 182-key table
  ("Desert Pyramid", "Jungle Pyramid", "Ruined Portal", "Steppe", "Gravel Beach",
  "Shrubland") and are reused for the new keys; 508 are new. Labels come from the mods' own
  display names/upstream language files where available (Terralith, Regions Unexplored,
  TerraForged, Eternal Starlight, Twilight Forest, Undergarden, The Bumblezone), or readable names
  derived from structure ids where the mod names nothing (e.g.
  `repurposed_structures:outpost_badlands` → "Badlands Pillager Outpost",
  `mns:circle_blackstone` → "Blackstone Circle"); a few odd ids are normalised.
- **Translations:** 108 non-derived languages (23 official languages other than English +
  85 full languages) translated with the local **`qwen3.5:9b`** model via Ollama, one
  request at a time per model copy, 60 names per request, `think` off, JSON output (the
  last 30 languages were split across a GPU worker and a slower CPU copy); 36 derived
  languages copy their base language's table as before; `en_us` is the English source
  table. This is
  a best-effort machine-translation pass: mistakes, awkward wording and English residue are
  expected and accepted; the entry/README say so and corrections are welcome.
- **Tooling:** `tools/modded_keys.json` (522 expected keys), `tools/base_keys.json` (the old
  182 keys), generic `tools/gen_names.py` (now 241 biome + 457 structure entries) and
  `tools/verify_langs.py` (145 × 704, exact key sets, 24 mod namespaces, unexpected-prefix
  check).
- **README / NOTICE / manifest / entry / this PR:** all 24 worldgen mods are described
  uniformly (no separate section for any single mod); attribution, counts, licences,
  source links and rights-holder contact live in `NOTICE`, and mods not in the table are
  not listed.
- **Screenshots (0.2.1 prep, folded):** old `01`–`06` PNGs removed; new `01`–`08` JPEGs:
  `01-sunflower-plains-en_us`, `02-cherry-grove-zh_cn`, `03-pale-garden-zh_tw`,
  `04-flower-forest-ja_jp`, `05-frozen-peaks-ko_kr`, `06-jagged-peaks-de_de`,
  `07-taiga-village-fr_fr`, `08-snowy-taiga-ru_ru`. Sizes 59–200 KB (limit 1024 KiB each),
  8 images (limit 8), 1280×720 each. Capture: `Shots` test world (seed 42, vanilla worldgen,
  Horizon 26.3, TT 0.2.0, no worldgen mods), BSL Shaders v10.1.10 at ULTRA-equivalent
  settings (3072×3072 shadow map over 512 blocks, TAA, light shafts, coloured shadows, AO),
  FOV 90, render distance 32, simulation distance 16, entity distance 2.0, fancy graphics;
  daylight cycle frozen and `day_time` read back at every capture: 26000 (en_us sunflower
  plains), 11800 (zh_cn cherry grove), 19900 (zh_tw pale garden, night), 10000 (ja_jp
  flower forest), 11000 (ko_kr frozen peaks), 10500 (de_de jagged peaks), 15000 (fr_fr
  taiga village, night; the save's earlier night view was ~15044), 10000 (ru_ru snowy
  taiga). The title and subtitle strings were read from the client (`messages`) before each
  shot. The pale garden and taiga village shots are night scenes.
Updated entry `mods/travelers_titles.toml`, icon `icons/travelers_titles.png`, and eight
screenshots (`screenshots/travelers_titles/01-sunflower-plains-en_us.jpg` …
`08-snowy-taiga-ru_ru.jpg`).

- [x] I made it, or I am allowed to publish it, under the licence the entry names.
- [ ] If it ports or translates another mod, the original's licence allows it (or its authors agreed), and my page credits and links the original.
- [x] It has no code, assets or data from Minecraft, Mojang or Microsoft, and nothing that harms players.
- [x] I read and accept the [mod policy](https://github.com/horizon-rust/horizon-mods/blob/main/MOD-POLICY.md): I am this project's author or publisher and responsible for it; the Horizon project is not.
- [x] The `source` link has the code this file was built from.
- [x] I ran `cargo horizon-mod check <file>` and it passed.

### Why the second box is not checked: clean-room rewrite, not a port or translation

This is **not a port or translation** of Traveler's Titles. It is an independent clean-room
rewrite of the idea (title cards on entering a biome/structure/dimension), written as new Rust
code for Horizon's native API. Per the rewrite case of promise 2 in the mod policy, it copies
nothing of the original: no source, classes, mixins, textures, models, sounds, icons or
language text. The original [Traveler's Titles](https://modrinth.com/mod/travelers-titles)
by YUNG and contributors is LGPL-3.0-only; it is credited and linked on the page, in `NOTICE`
and here as the inspiration and namesake. The name is kept as a tribute. This project is not
affiliated with, sponsored or endorsed by YUNG or the Traveler's Titles authors.

The 145-language files are the mod's own original text for **704 keys**: three subtitle
labels, three dimensions, 52 vanilla structures (including the 26.3 structures Minecraft does
not name itself), and **241 biomes + 405 structures from 24 Horizon worldgen mods**
(Terralith 95+29, Regions Unexplored 71, TerraForged 17, Eternal Starlight 15, Twilight
Forest 14, Undergarden 20+1, The Bumblezone 9+33, YUNG's Better mods 25, Repurposed
Structures 71, Moog's MVS 130 / MNS 52 / MSS 35 / MES 5, MoStructures 21, Underground
Villages 1, Spelunkery 1, Deeper and Darker 1). They are AI-assisted (the 0.3.0 additions
with the local `qwen3.5:9b` model), not official translations. No Minecraft language file,
no upstream Traveler's Titles language text and no language file from the 24 mods is copied;
vanilla biome names are resolved from the player's own game files at runtime
(`biome.minecraft.<id>`), and the modded names are referenced by biome/structure id only.

### Modded names (24 mods)

The fallback covers **24 Horizon worldgen mods**: only names/ids are referenced; none of
their code, worldgen data, data-pack files, assets, language files or jars are included.
Their names are the work of their authors; this project is unofficial and unaffiliated.
Terralith contributes 95 biomes + 29 structures (already in the old 182-key table); the other
23 mods add 146 biomes + 376 structures in 0.3.0. `NOTICE` lists each namespace, mod, count,
licence and source link for all 24 mods, plus the rights-holder contact: if any author or
rights holder believes any content infringes their rights, open an issue at
<https://github.com/Awin-G/horizon-travelers-titles/issues> and we will remove or revise it
promptly. English labels come from the mods' own/upstream language files where available,
otherwise readable names derived from the structure ids; the translations are this project's
own AI-assisted text, not official names of those mods.

### Details

- **Release asset:** `travelers_titles-0.3.0.hmod`, **1,471,101 bytes**, SHA-256
  `e2e9dcad52f7915a07f408a8b85e5680288f2b706c51b42a251dd61eeccf626f`, attached to tag `v0.3.0`:
  https://github.com/Awin-G/horizon-travelers-titles/releases/download/v0.3.0/travelers_titles-0.3.0.hmod
  (0.2.0, 0.1.1 and 0.1.0 remain at their tags as earlier public packages; 0.2.1 was never
  released.)
- **Data and logs (reviewer follow-up from #3486):** the only world data written is
  `<world>/horizon-mod-data/travelers_titles/visited.txt` (last-shown times for the cooldown /
  once-per-save). By default (`log_titles = true`) the server writes one
  `[travelers_titles] title player=… kind=… id=… key=… at=…` line per title actually sent to
  the server log; set `log_titles = false` to turn it off. `log_probe` (biome/structure probes
  and queue/combat debug lines) is off by default. The local fallback writes no world files
  and keeps its cooldown in memory for the session.
- **Format:** `native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`,
  portable. API-only: no mixins or native modules.
- **Built and checked with `cargo-horizon-mod` at Horizon `c666da0`** (Nightly 2026-12-20):
  `cargo horizon-mod build` produces `target/horizon-mod/travelers_titles.hmod`;
  `cargo horizon-mod check` passes with no licence warning and no data errors; `cargo
  horizon-mod check target/horizon-mod/travelers_titles.hmod` reports 0.3.0, 1,471,101 bytes,
  SHA-256 `e2e9dcad…`, portable. The release workflow runs `verify_langs.py`, builds and
  checks the package and rejects any bundled `data/` directory, any asset outside
  `assets/travelers_titles/lang/`, or any jar from any mod or Minecraft.
- **Local checks:** `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` (**12 passed**, run with `CARGO_TARGET_DIR=$PWD/target` because the shared cargo
  target dir had a stale `horizon-mod-vocab` build from another project),
  `python3 tools/verify_langs.py` (145 languages × 704 keys; exact key sets; 24 mod
  namespaces; no empty values/unexpected prefixes), `python3 tools/gen_names.py` (regenerates
  `src/own_names.rs` from `en_us.json`: 241 biomes + 457 structures; no diff), `cargo
  horizon-mod build` and `cargo horizon-mod check` on the package.
- **Translation evidence:** inventory from the Horizon registry (`horizon-mods`, 473
  entries) and current release hmods of the 23 added mods; the old table had 124 modded
  names; 522 added keys / 514 unique labels; 6 reused
  old labels, 508 new; 108 non-derived languages × 508 = **54,864** model strings plus
  reuse; 36 derived languages copied from base; 145 × 704 = **102,080** total strings; key
  checks pass; raw per-language outputs and timings are kept outside the package in
  `docs/review/travelers-titles-hybrid/0.3.0-i18n/`. English labels were checked against the
  mods' own/upstream lang where available (Twilight Forest 14, Undergarden 19+1,
  The Bumblezone 9+33, Eternal Starlight 15, Regions Unexplored 71, TerraForged 17) and
  otherwise derived/named from ids.
- **Fallback order:** selected language → our own English name for the biome/structure id
  (`src/own_names.rs`, generated from `en_us`; e.g. `mns:circle_blackstone` → "Blackstone
  Circle", `repurposed_structures:outpost_badlands` → "Badlands Pillager Outpost") →
  title-cased id fallback (only for unknown ids). Unit tests cover all three steps; the new
  entries use the same generic `key_for` / `own_names` path.
- **0.2.0 best-effort multiplayer (unchanged in 0.3.0; official launcher 0.2.111, Nightly
  `c666da0`, isolated homes):** TT-only client `native-c666da0-c97bd3d2a775` joined a Horizon
  dedicated server without TT (`native-c666da0-f5023a5dc3ba`) and a vanilla 26.3 server and
  drew `黑森林 / 群系` locally; it joined a TT 0.2.0 dedicated server and singleplayer and
  received the server titles; a client without TT joined the TT server without errors; local
  fallback dimension/combat/switch tests passed. Test config:
  `dwell_ticks = 20`, `cooldown_ticks = 0`, `fade_in = 2`, `fade_out = 2`, `stay = 100`.
- **Fallback path:** verified in 0.1.1 with a locally installed worldgen mod (its `zh_cn`
  name was displayed from this project's own table); the generic fallback code is unchanged
  in 0.3.0, and the new namespaces are ordinary `biome.<ns>.<id>` / `structure.<ns>.<id>`
  keys with entries in all 145 language files. In-world title display for the new modded
  namespaces was not tested with those mods installed.
- **Source:** <https://github.com/Awin-G/horizon-travelers-titles> (MIT; `LICENSE`, `NOTICE`).
  Screenshots are own captures from a vanilla test world with BSL Shaders (not included).
- **Known limitations (also in the entry and README):** vanilla title-channel appearance
  only (no colour/size/position/sound/config screen; fixed white with shadow); structure
  titles need the mod on the server/integrated server (the local fallback has biome and
  dimension titles only, an in-memory session cooldown and client-seen combat); a server on
  0.1.x is `both` and keeps the old join check; multi-client different-language and
  mixed-version setups not separately tested; structure detection only in loaded chunks and
  one title per overlapping burst; combat only on resolved damage; a world saved with the mod
  on a client without it triggers Horizon's world-open missing-mod prompt (engine behaviour
  for client-side code mods, not a join check); modded names are our own AI-assisted
  translations (not official), the 0.3.0 additions are local-9B machine translation and may
  contain mistakes, and each mod must be installed in the world for its biomes/structures to
  exist.
