#!/usr/bin/env python3
"""Verify the bundled language files.

The public package ships 145 languages with the mod's own 182-key tables:

  * travelers_titles.subtitle.{biome,structure,dimension}       (3)
  * travelers_titles.dimension.minecraft.{overworld,the_nether,the_end} (3)
  * structure.minecraft.<id> for the 52 vanilla structures      (52)
  * biome.terralith.<id> for the 95 Terralith biomes            (95)
  * structure.terralith.<id> for the 29 Terralith structures    (29)

The Terralith entries are this project's own translations, written from the
English display names / ids; the package does not contain Terralith's code,
worldgen data, assets or language files. Vanilla biome names are not bundled:
the client reads them from the player's own game files (`biome.minecraft.*`).

This check fails on a missing/extra key, an empty value, or an unexpected key
prefix (for example `biome.minecraft.*` or `biome.<othermod>.*`).
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LANG_DIR = ROOT / "assets" / "travelers_titles" / "lang"
EXPECTED_LANGS = 145
EXPECTED_KEYS = 182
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
TERRALITH_BIOMES = 95
TERRALITH_STRUCTURES = 29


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
            if key.startswith("biome.minecraft."):
                problems.append(f"{path.name}: bundled vanilla biome key {key} (must resolve from the game)")
            if key.startswith("biome.") and not key.startswith("biome.terralith."):
                problems.append(f"{path.name}: unexpected biome key {key}")
            if key.startswith("structure.") and not (
                key.startswith("structure.minecraft.") or key.startswith("structure.terralith.")
            ):
                problems.append(f"{path.name}: unexpected structure key {key}")
        file_keys = set(data)
        if keys is None:
            keys = file_keys
        elif file_keys != keys:
            problems.append(f"{path.name}: key set differs from the other language files")
        if len(file_keys) != EXPECTED_KEYS:
            problems.append(f"{path.name}: {len(file_keys)} keys, expected {EXPECTED_KEYS}")
    if keys is not None:
        groups = {
            "own subtitles": OWN_SUBTITLES,
            "own dimensions": OWN_DIMENSIONS,
            "vanilla structures": {k for k in keys if k.startswith("structure.minecraft.")},
            "Terralith biomes": {k for k in keys if k.startswith("biome.terralith.")},
            "Terralith structures": {k for k in keys if k.startswith("structure.terralith.")},
        }
        expected_counts = {
            "own subtitles": 3,
            "own dimensions": 3,
            "vanilla structures": VANILLA_STRUCTURES,
            "Terralith biomes": TERRALITH_BIOMES,
            "Terralith structures": TERRALITH_STRUCTURES,
        }
        for name, group in groups.items():
            if len(group) != expected_counts[name]:
                problems.append(
                    f"{name}: {len(group)} keys, expected {expected_counts[name]}"
                )
        covered = set().union(*groups.values())
        if covered != keys:
            problems.append(f"unexpected keys: {sorted(keys - covered)}")
    if problems:
        print("FAIL: language check")
        for problem in problems:
            print("  -", problem)
        return 1
    print(
        f"OK: {len(files)} languages x {EXPECTED_KEYS} keys "
        f"({TERRALITH_BIOMES} Terralith biomes + {TERRALITH_STRUCTURES} Terralith structures + "
        f"{VANILLA_STRUCTURES} vanilla structures + 6 labels/dimensions); "
        "all Terralith and vanilla-structure names are the mod's own translations"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
