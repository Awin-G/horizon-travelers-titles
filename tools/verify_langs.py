#!/usr/bin/env python3
"""Verify the bundled language files.

The public package ships only the mod's own 58 keys per language:
  * travelers_titles.subtitle.{biome,structure,dimension}
  * travelers_titles.dimension.minecraft.{overworld,the_nether,the_end}
  * structure.minecraft.<id> for the 52 vanilla structures

It must not ship Terralith-derived names or translations, biome keys resolved
from the game, or any copied Mojang language file. This check fails if a
`biome.*` or `structure.terralith.*` key appears, if any language misses a key
or has an empty value, or if the language file count changes.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LANG_DIR = ROOT / "assets" / "travelers_titles" / "lang"
EXPECTED_LANGS = 145
EXPECTED_KEYS = 58
OWN_SUBTITLES = {
    "travelers_titles.subtitle.biome",
    "travelers_titles.subtitle.structure",
    "travelers_titles.subtitle.dimension",
}
OWN_DIMENSIONS = {
    "travelers_titles.dimension.minecraft.overworld",
    "travelers_titles.dimension.minecraft.the_nether",
    "travelers_titles.dimension.minecraft.the_end",
}
VANILLA_STRUCTURES = 52


def main() -> int:
    problems: list[str] = []
    files = sorted(LANG_DIR.glob("*.json"))
    if len(files) != EXPECTED_LANGS:
        problems.append(f"expected {EXPECTED_LANGS} language files, found {len(files)}")
    keys: set[str] | None = None
    for path in files:
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except Exception as exc:  # noqa: BLE001 - report every broken file
            problems.append(f"{path.name}: invalid JSON: {exc}")
            continue
        if not isinstance(data, dict):
            problems.append(f"{path.name}: top level is not an object")
            continue
        for key, value in data.items():
            if not isinstance(value, str) or not value.strip():
                problems.append(f"{path.name}: empty or non-string value for {key}")
            if key.startswith("biome."):
                problems.append(f"{path.name}: bundled biome key {key} (must resolve at runtime)")
            if key.startswith("structure.terralith."):
                problems.append(f"{path.name}: bundled Terralith key {key} (must come from Terralith)")
            if "terralith" in value.lower():
                problems.append(f"{path.name}: Terralith text in {key}")
        file_keys = set(data)
        if keys is None:
            keys = file_keys
        elif file_keys != keys:
            problems.append(f"{path.name}: key set differs from the other language files")
        if len(file_keys) != EXPECTED_KEYS:
            problems.append(f"{path.name}: {len(file_keys)} keys, expected {EXPECTED_KEYS}")
    if keys is not None:
        missing = OWN_SUBTITLES | OWN_DIMENSIONS
        if not missing <= keys:
            problems.append(f"missing own keys: {sorted(missing - keys)}")
        structure_keys = {k for k in keys if k.startswith("structure.minecraft.")}
        if len(structure_keys) != VANILLA_STRUCTURES:
            problems.append(
                f"{len(structure_keys)} structure.minecraft keys, expected {VANILLA_STRUCTURES}"
            )
        if keys != (missing | structure_keys):
            problems.append(f"unexpected keys: {sorted(keys - (missing | structure_keys))}")
    if problems:
        print("FAIL: language check")
        for problem in problems:
            print("  -", problem)
        return 1
    print(
        f"OK: {len(files)} languages x {EXPECTED_KEYS} own keys "
        f"({len(OWN_SUBTITLES)} subtitles + {len(OWN_DIMENSIONS)} dimensions + "
        f"{VANILLA_STRUCTURES} vanilla structures); no bundled biome or Terralith names"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
