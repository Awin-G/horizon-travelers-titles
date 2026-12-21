#!/usr/bin/env python3
"""Regenerate `src/own_names.rs` from the bundled English table.

`src/own_names.rs` is the server's fallback name table for the titles:
when a player's language has no entry for a biome/structure id, the mod
uses its own English name for that id before falling back to a title-cased
name derived from the id. The table is generated from
`assets/travelers_titles/lang/en_us.json`, so the fallback and the English
strings in the package cannot drift apart.

Run: python3 tools/gen_names.py   (from the repository root)
"""
from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LANG = ROOT / "assets" / "travelers_titles" / "lang" / "en_us.json"
OUT = ROOT / "src" / "own_names.rs"

HEADER = """//! Generated from this project's own `assets/travelers_titles/lang/en_us.json` by
//! `tools/gen_names.py`. These are the English display names this mod uses
//! for Terralith biomes/structures (referenced by id) and the 52 vanilla structures;
//! the server passes them as the fallback when the selected language has no entry.
//! If an id is not in these tables, the caller falls back to a name derived from the id.
"""


def table(items: dict[str, str], fn: str, what: str) -> str:
    lines = [
        "",
        f"/// Own English name for a {what} id, before the title-cased id fallback.",
        f"pub(super) fn {fn}(id: &str) -> Option<&'static str> {{",
        "    match id {",
    ]
    for key in sorted(items):
        line = f"        {json.dumps(key)} => Some({json.dumps(items[key])}),"
        if len(line) > 100:
            # Match rustfmt's default wrapping for the long vanilla structure ids.
            lines += [
                f"        {json.dumps(key)} => {{",
                f"            Some({json.dumps(items[key])})",
                "        }",
            ]
        else:
            lines.append(line)
    lines += ["        _ => None,", "    }", "}", ""]
    return "\n".join(lines)


def main() -> int:
    data = json.loads(LANG.read_text(encoding="utf-8"))
    biomes: dict[str, str] = {}
    structures: dict[str, str] = {}
    for key, value in data.items():
        if key.startswith("biome.terralith."):
            biomes["terralith:" + key[len("biome.terralith.") :]] = value
        elif key.startswith("structure.terralith."):
            structures["terralith:" + key[len("structure.terralith.") :]] = value
        elif key.startswith("structure.minecraft."):
            structures["minecraft:" + key[len("structure.minecraft.") :]] = value
    if not biomes or not structures:
        raise SystemExit("en_us.json is missing Terralith/vanilla name entries")
    text = HEADER + table(biomes, "biome", "biome") + table(structures, "structure", "structure")
    OUT.write_text(text, encoding="utf-8")
    print(
        f"wrote {OUT.relative_to(ROOT)}: {len(biomes)} biome names, "
        f"{len(structures)} structure names"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
