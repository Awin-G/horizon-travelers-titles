# Registry submission kit

Files for the `horizon-rust/horizon-mods` pull request:

| File | Destination in the registry PR |
|---|---|
| `mods/travelers_titles.toml.txt` | `mods/travelers_titles.toml` |
| `icons/travelers_titles.png` | `icons/travelers_titles.png` |
| `screenshots/01..08-*.jpg` | `screenshots/travelers_titles/01..08-*.jpg` |
| `pr-body.md` | Pull request description (it links the release asset so the `stage` workflow can fetch it) |

The entry's `sha256` and the PR body match the **`v0.3.0`** release asset,
`travelers_titles-0.3.0.hmod` (**1,471,101 bytes**, SHA-256
`e2e9dcad52f7915a07f408a8b85e5680288f2b706c51b42a251dd61eeccf626f`). The release workflow builds it from the tagged source;
`cargo horizon-mod check` on the package passes. The asset is API-only (no mixins/modules)
and pinned to Horizon `c666da0` with the list-backed mixins pin `e59da909`. The entry keeps
the `0.2.0` and `0.1.1` version blocks (already registered) and appends `0.3.0`; the earlier
`v0.2.0`, `v0.1.1` and `v0.1.0` releases remain at their tags. 0.2.1 was a local-only
presentation prep and was never tagged, released or pushed; its eight screenshots and
README/NOTICE/registry cleanup are folded into 0.3.0. The registry refuses removing an old
version from an entry (`0.1.1: removed; take it down in revoked.toml instead`), so the update
PR appends 0.3.0 instead of replacing old blocks. 0.3.0's main change is the expanded
own-name fallback: the table now covers 646 modded names (241 biomes + 405 structures) from
24 Horizon worldgen mods — the old table had 95 biomes + 29 structures, and 0.3.0 adds 522
new keys (146 biomes + 376 structures from 23 mods) — in all 145 languages, 704 keys total;
title code, config and multiplayer are unchanged from 0.2.0.

Policy notes for reviewers:

- **Clean-room rewrite, not a port or translation.** Inspired by Traveler's Titles by YUNG
  (LGPL-3.0-only); new Rust code only, no upstream code, assets or language text. The
  port/translation checkbox is therefore left unticked and explained in the PR body.
- **No Mojang data.** Vanilla biome names come from the player's game lang at runtime; the
  mod's own 704-key translations (3 labels, 3 dimensions, 52 vanilla structures, and 241
  modded biomes + 405 modded structures from 24 worldgen mods) are original AI-assisted
  text; no game-data tables or Minecraft language files are included.
- **24 worldgen mods: translation fallback only, not bundled.** Terralith, Regions
  Unexplored, TerraForged, Eternal Starlight, Twilight Forest, Undergarden, The Bumblezone,
  YUNG's Better mods, Repurposed Structures, Moog's structures, MoStructures, Underground
  Villages, Spelunkery and Deeper and Darker have their biome/structure ids recognized and
  titled from this project's own 145-language name table as a translation fallback; the
  translations are AI-assisted (the 0.3.0 additions by local `qwen3.5:9b`), not official,
  and the mods' own language files are not needed for the title text. No code,
  worldgen/data-pack data, assets, language files or jars from any of them are in the
  repository/package. Attribution, licences, source links and rights-holder contact for all
  24 mods are in `NOTICE` and the manifest credits. This project is unofficial and
  unaffiliated with them. `tools/verify_langs.py` and the release-workflow guard reject any
  bundled `data/` directory, any asset outside `assets/travelers_titles/lang/`, or any jar
  in the package.
- **Own-name fallback before the id.** When a language has no entry, the title uses this
  project's own English name for the id (`src/own_names.rs`, generated from `en_us.json` by
  `tools/gen_names.py`: 241 biomes + 457 structures) before falling back to a name derived
  from the id; only unknown ids get the derived fallback. Verified by unit tests and in-world
  with a locally installed worldgen mod; the new namespaces use the same path.
- **Data and logs disclosure (reviewer follow-up from #3486).** The entry and PR body state
  that the only world data written is `horizon-mod-data/travelers_titles/visited.txt` and that
  `log_titles = true` (the default) writes one `[travelers_titles] title ...` line per title
  sent to the server log (`log_titles = false` disables it; `log_probe` is off by default);
  the local fallback writes no world files and keeps its cooldown in memory.
- **Best-effort multiplayer (`side = "client"`).** The mod is not compared in Horizon's
  join-time mod list, so it never blocks joining a server and a server with it admits clients
  without it. A server with the mod sends an optional presence payload and keeps doing the
  detection (biomes, structures, dimensions); a server without it (Horizon or vanilla) leaves
  the client to draw biome and dimension titles locally. Structure titles still need the mod
  on the server, because clients do not receive structure starts; the local fallback's
  cooldown is in memory for the session and its combat check uses client-seen damage/attacks.
  A server still on 0.1.x is `both` and keeps the old join check.
- **Translation quality.** The 508 new English labels were machine-translated by a local
  9B model, one request at a time per model copy (108 non-derived languages); 36 derived languages copy
  their base; 6 labels reuse existing old translations. Mistakes/awkward wording are
  expected and accepted for this pass; the entry/README say so. No native-speaker review.
- **Not tested in-world:** title display for the new modded namespaces with those mods
  installed; only key/language/package checks and the shared fallback code path.

`screenshots/` here are copies of the repository screenshots: eight 1280×720 JPEGs, one per
common language (`en_us`, `zh_cn`, `zh_tw`, `ja_jp`, `ko_kr`, `de_de`, `fr_fr`, `ru_ru`),
captured in a vanilla test world with BSL Shaders v10.1.10, FOV 90, render distance 32 and
exact in-game times (daylight cycle frozen; taiga village and pale garden are night scenes);
59–200 KB each. Registry limits: `summary` ≤ 160 characters (148) and each screenshot
≤ 1024 KiB; all eight are well under.
