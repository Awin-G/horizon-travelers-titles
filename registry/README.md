# Registry submission kit

Files for the `horizon-rust/horizon-mods` pull request:

| File | Destination in the registry PR |
|---|---|
| `mods/travelers_titles.toml.txt` | `mods/travelers_titles.toml` |
| `icons/travelers_titles.png` | `icons/travelers_titles.png` |
| `screenshots/01..04-*.png` | `screenshots/travelers_titles/01..04-*.png` |
| `pr-body.md` | Pull request description (it links the release asset so the `stage` workflow can fetch it) |

The entry's `sha256` and the PR body must match the `v0.1.0` release asset. The release
workflow builds it from the tagged source; `cargo horizon-mod check` on the package must
pass. The asset is API-only (no mixins/modules) and pinned to Horizon `c666da0` with the
list-backed mixins pin `e59da909`.

Policy notes for reviewers:

- **Clean-room rewrite, not a port or translation.** Inspired by Traveler's Titles by YUNG
  (LGPL-3.0-only); new Rust code only, no upstream code, assets or language text. The
  port/translation checkbox is therefore left unticked and explained in the PR body.
- **No Mojang data.** Vanilla biome names come from the player's game lang at runtime; the
  mod's own 58-key translations (3 labels, 3 dimensions, 52 vanilla structure names) are
  original AI-assisted text; no game-data tables or Minecraft language files are included.
- **No Terralith data.** The Stardust Labs License does not allow redistributing Terralith
  works or translations of them; the public package has no `biome.terralith.*` /
  `structure.terralith.*` keys and no Terralith files. Terralith titles use the locally
  installed Terralith's own language files at runtime. `tools/verify_langs.py` and a package
  check in the release workflow enforce this.

`screenshots/` here are copies of the repository screenshots (own captures of biome,
structure, dimension and long-title scaling).
