# Registry submission kit

Files for the `horizon-rust/horizon-mods` pull request:

| File | Destination in the registry PR |
|---|---|
| `mods/travelers_titles.toml.txt` | `mods/travelers_titles.toml` |
| `icons/travelers_titles.png` | `icons/travelers_titles.png` |
| `screenshots/01..06-*.png` | `screenshots/travelers_titles/01..06-*.png` |
| `pr-body.md` | Pull request description (it links the release asset so the `stage` workflow can fetch it) |

The entry's `sha256` and the PR body match the **`v0.2.0`** release asset,
`travelers_titles-0.2.0.hmod` (493,516 bytes, SHA-256
`0dd8972596ba96fbfad07d0afaf0244607bd698d7aa919f53d1d5e3e46f60122`). The release workflow builds it
from the tagged source; `cargo horizon-mod check` on the package passes. The asset is API-only
(no mixins/modules) and pinned to Horizon `c666da0` with the list-backed mixins pin `e59da909`.
The entry keeps the `0.1.1` version block (already registered) and adds `0.2.0`; the earlier
`v0.1.1` and `v0.1.0` releases remain at their tags. The registry refuses removing an old
version from an entry (`0.1.1: removed; take it down in revoked.toml instead`), so the update
PR appends 0.2.0 instead of replacing 0.1.1.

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

`screenshots/` here are copies of the repository screenshots (own captures of biome, structure,
dimension, long-title scaling, the own `zh_cn` Terralith title with Terralith installed, and
the local fallback on a Horizon server without the mod; 01–04 and 06 contain no
Terralith/Tectonic content). Registry limits: `summary` ≤ 160 characters (157) and each
screenshot ≤ 1024 KiB; 06 is 1408×792 and 782,331 bytes, like 01–05.
