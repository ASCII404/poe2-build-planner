#!/usr/bin/env python3
"""Item names the loot filter is checked against, from the game's own tables.

    python scripts/make-filter-data.py art-export      (from `npm run extract-art`)

Writes src/lib/filterData.json: every item class name the game uses (the
filter's `Class` condition) and the names of the item kinds whose BaseType
the filter lists by name. Tests check every name the filter uses is real.
Re-run after a game patch.
"""
import json
import sys
from pathlib import Path

NAMED_CLASSES = [
    "Stackable Currency", "Omen", "Augment", "Uncut Skill Gems", "Uncut Support Gems",
    "Uncut Spirit Gems", "Waystones", "Life Flasks", "Mana Flasks", "Charms", "Pinnacle Keys",
    "Tablet", "Relics", "Vault Keys", "Trial Coins", "Jewels",
]

def main(src: str) -> None:
    tables = json.loads((Path(src) / "tables.json").read_text(encoding="utf-8"))
    classes = tables["ItemClasses"]
    by_class: dict[str, list[str]] = {}
    for base in tables["BaseItemTypes"]:
        name = base.get("Name")
        cls = classes[base["ItemClass"]]["Name"] if base.get("ItemClass") is not None else ""
        if not name or not cls or name.startswith("["):
            continue
        names = by_class.setdefault(cls, [])
        if name not in names:
            names.append(name)
    out = {
        "source": "Path of Exile 2 game files (BaseItemTypes, ItemClasses)",
        "classes": sorted(by_class),
        "names": {c: sorted(by_class.get(c, [])) for c in NAMED_CLASSES},
    }
    dest = Path(__file__).resolve().parent.parent / "src" / "lib" / "filterData.json"
    dest.write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"wrote {dest} ({len(out['classes'])} classes)")

if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "art-export")
