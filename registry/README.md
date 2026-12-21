# Registry submission kit

Files for the `horizon-rust/horizon-mods` pull request:

| File | Destination in the registry PR |
|---|---|
| `mods/travelers_titles.toml.txt` | `mods/travelers_titles.toml` |
| `icons/travelers_titles.png` | `icons/travelers_titles.png` |
| `screenshots/01..05-*.png` | `screenshots/travelers_titles/01..05-*.png` |
| `pr-body.md` | Pull request description (it links the release asset so the `stage` workflow can fetch it) |

The entry's `sha256` and the PR body match the **`v0.1.1`** release asset,
`travelers_titles-0.1.1.hmod` (485,216 bytes, SHA-256
`b2a78dc9ef9938d9eaff7f8b076f03444efe22eebae2793b7e6b06ba60e4706a`). The release workflow builds it
from the tagged source; `cargo horizon-mod check` on the package passes. The asset is API-only
(no mixins/modules) and pinned to Horizon `c666da0` with the list-backed mixins pin `e59da909`.
The earlier `v0.1.0` release (58 own keys, no Terralith names) remains at its tag; the entry
lists only 0.1.1.

Policy notes for reviewers:

- **Clean-room rewrite, not a port or translation.** Inspired by Traveler's Titles by YUNG
  (LGPL-3.0-only); new Rust code only, no upstream code, assets or language text. The
  port/translation checkbox is therefore left unticked and explained in the PR body.
- **No Mojang data.** Vanilla biome names come from the player's game lang at runtime; the
  mod's own 182-key translations (3 labels, 3 dimensions, 52 vanilla structures, 95 Terralith
  biomes, 29 Terralith structures) are original AI-assisted text; no game-data tables or
  Minecraft language files are included.
- **Terralith: own translations, no Terralith code/data/assets/language files.** Terralith is
  created by Stardust Labs and is not included; this project is unofficial and not affiliated
  or endorsed. The repository/package contains no Terralith code, worldgen/data-pack data,
  assets, language files or jar, and no modified/converted Terralith data pack or mod. To
  identify Terralith biomes/structures the mod references their ids and English display names
  and shows **its own** translations (written for this project from the English names/ids,
  AI-assisted; not official Terralith translations and not copied from Terralith's language
  files; 640 of 2,544 official-language entries coincide with Terralith's official rendering,
  mostly proper names/short terms, 1,904 differ). All 145 × 182 keys are now own translations
  (in 0.1.0 only 58 keys were bundled, and the 24 official languages resolved Terralith names
  at runtime from a locally installed Terralith's own language files). Terralith is credited
  and linked; **rights holders can ask for removal or revision via the repository issue
  tracker**, and we will act promptly. `tools/verify_langs.py` and the release-workflow guard
  reject Terralith data/code/assets/jar in the package.
- **Own-name fallback before the id.** When a language has no entry, the title uses this
  project's own English name for the id (`src/own_names.rs`, generated from `en_us.json` by
  `tools/gen_names.py`) before falling back to a name derived from the id; only unknown ids get
  the derived fallback. Verified by unit tests and in-world.

`screenshots/` here are copies of the repository screenshots (own captures of biome, structure,
dimension, long-title scaling, and the own `zh_cn` Terralith title with Terralith installed;
01–04 contain no Terralith/Tectonic content).
