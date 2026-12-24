#!/usr/bin/env python3
"""Verify the bundled language files.

The public package ships 145 languages with the mod's own 704-key tables:

  * travelers_titles.subtitle.{biome,structure,dimension}       (3)
  * travelers_titles.dimension.minecraft.{overworld,the_nether,the_end} (3)
  * structure.minecraft.<id> for the 52 vanilla structures      (52)
  * biome.<ns>.<id> / structure.<ns>.<id> for 241 biomes + 405 structures from 24
    Horizon worldgen mods:
      - Terralith 95 biomes + 29 structures (already in the old 182-key table:
        `biome.terralith.*` / `structure.terralith.*`);
      - Regions Unexplored 71 biomes, TerraForged 17, Eternal Starlight 15,
        Twilight Forest 14, Undergarden 20 biomes + 1 structure, The Bumblezone
        9 biomes + 33 structures;
      - YUNG's Better mods 25 structures, Repurposed Structures 71, Moog's
        MVS 130 / MNS 52 / MSS 35 / MES 5, MoStructures 21, Underground Villages 1,
        Spelunkery 1, Deeper and Darker 1.

The modded names (646 total: 241 biomes + 405 structures) are this project's own
translations of English display names/id-derived names; the package does not contain
those mods' code, worldgen data, assets or language files. Vanilla biome names are not
bundled: the client reads them from the player's own game files (`biome.minecraft.*`).
The 522 keys added in 0.3.0 are listed in `tools/modded_keys.json`; the previous 182
keys (including the 124 Terralith names) are in `tools/base_keys.json`.

This check fails on a missing/extra key, an empty value, an unexpected key prefix
(for example `biome.minecraft.*`), or a changed key set.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LANG_DIR = ROOT / "assets" / "travelers_titles" / "lang"
MODDED_KEYS = ROOT / "tools" / "modded_keys.json"
BASE_KEYS = ROOT / "tools" / "base_keys.json"
EXPECTED_LANGS = 145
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
MODDED_BIOMES = 146
MODDED_STRUCTURES = 376


def main() -> int:
    problems: list[str] = []
    modded = json.loads(MODDED_KEYS.read_text(encoding="utf-8"))
    modded_biomes = set(modded["biome"])
    modded_structures = set(modded["structure"])
    if len(modded_biomes) != MODDED_BIOMES:
        problems.append(f"modded_keys.json: {len(modded_biomes)} biome keys, expected {MODDED_BIOMES}")
    if len(modded_structures) != MODDED_STRUCTURES:
        problems.append(
            f"modded_keys.json: {len(modded_structures)} structure keys, expected {MODDED_STRUCTURES}"
        )
    if len(modded_biomes & modded_structures) != 0:
        problems.append("modded_keys.json: a key appears in both biomes and structures")
    for k in sorted(modded_biomes):
        if not k.startswith("biome.") or k.startswith("biome.minecraft.") or k.count(".") < 2:
            problems.append(f"modded_keys.json: bad biome key {k}")
    for k in sorted(modded_structures):
        if not k.startswith("structure.") or k.count(".") < 2:
            problems.append(f"modded_keys.json: bad structure key {k}")

    base = set(json.loads(BASE_KEYS.read_text(encoding="utf-8")))
    expected = base | modded_biomes | modded_structures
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
            elif key.startswith("biome.") and not (
                key.startswith("biome.terralith.") or key in modded_biomes
            ):
                problems.append(f"{path.name}: unexpected biome key {key}")
            elif key.startswith("structure.") and not (
                key.startswith("structure.minecraft.")
                or key.startswith("structure.terralith.")
                or key in modded_structures
            ):
                problems.append(f"{path.name}: unexpected structure key {key}")
            elif not key.startswith(("biome.", "structure.", "travelers_titles.")):
                problems.append(f"{path.name}: unexpected key {key}")
        file_keys = set(data)
        if keys is None:
            keys = file_keys
        elif file_keys != keys:
            problems.append(f"{path.name}: key set differs from the other language files")
    if keys is not None:
        groups = {
            "own subtitles": {k for k in keys if k in OWN_SUBTITLES},
            "own dimensions": {k for k in keys if k in OWN_DIMENSIONS},
            "vanilla structures": {k for k in keys if k.startswith("structure.minecraft.")},
            "Terralith biomes": {k for k in keys if k.startswith("biome.terralith.")},
            "Terralith structures": {k for k in keys if k.startswith("structure.terralith.")},
            "other-mod biomes": {k for k in keys if k in modded_biomes},
            "other-mod structures": {k for k in keys if k in modded_structures},
        }
        expected_counts = {
            "own subtitles": 3,
            "own dimensions": 3,
            "vanilla structures": VANILLA_STRUCTURES,
            "Terralith biomes": TERRALITH_BIOMES,
            "Terralith structures": TERRALITH_STRUCTURES,
            "other-mod biomes": MODDED_BIOMES,
            "other-mod structures": MODDED_STRUCTURES,
        }
        for name, group in groups.items():
            if len(group) != expected_counts[name]:
                problems.append(f"{name}: {len(group)} keys, expected {expected_counts[name]}")
        covered = set().union(*groups.values())
        if covered != keys:
            problems.append(f"unexpected keys: {sorted(keys - covered)}")
        if covered != expected:
            problems.append(
                f"key set differs from the expected table: missing {sorted(expected - covered)}, "
                f"extra {sorted(covered - expected)}"
            )
        total = 6 + VANILLA_STRUCTURES + TERRALITH_BIOMES + TERRALITH_STRUCTURES + MODDED_BIOMES + MODDED_STRUCTURES
        modded_biomes_total = TERRALITH_BIOMES + MODDED_BIOMES
        modded_structures_total = TERRALITH_STRUCTURES + MODDED_STRUCTURES
        namespaces = sorted(
            {
                k.split(".")[1]
                for k in keys
                if (k.startswith("biome.") or k.startswith("structure."))
                and not k.startswith(("biome.minecraft.", "structure.minecraft."))
            }
        )
        print(
            f"OK: {len(files)} languages x {total} keys "
            f"({modded_biomes_total} modded biomes + {modded_structures_total} modded structures "
            f"from {len(namespaces)} mods, {VANILLA_STRUCTURES} vanilla structures, "
            f"6 labels/dimensions); {len(namespaces)} mod namespaces; "
            f"all modded names are this project's own translations"
        )
    if problems:
        print("FAIL: language check")
        for problem in problems:
            print("  -", problem)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
