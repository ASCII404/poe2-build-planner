#!/usr/bin/env python3
"""Turns an art export (npm run extract-art) into the sheets the app uses:

  public/gem-art/gem-items.webp/.json   gem art (support gems and skill gems),
                                        64 px cells, with gem name -> art path
  public/item-art/items.webp/.json      item pictures at ~44 px per inventory
                                        cell, with base and unique names -> art

The art is (c) Grinding Gear Games, copied from the player's own install.
Needs Pillow (reads the game's .dds textures): pip install pillow
Usage: python scripts/convert-item-art.py path/to/art-export
"""
import json
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
GEM_CELL = 64
ITEM_SCALE = 0.42  # game art is ~104 px per inventory cell
SHEET_W = 2048


def pack(images, width):
    """Shelf packing, tallest first. Returns {key: (x, y)} and the sheet height."""
    order = sorted(images, key=lambda k: (-images[k].size[1], -images[k].size[0], k))
    x = y = shelf = 0
    out = {}
    for key in order:
        w, h = images[key].size
        if x + w > width:
            x, y, shelf = 0, y + shelf + 1, 0
        out[key] = (x, y)
        x += w + 1
        shelf = max(shelf, h)
    return out, y + shelf


def save_sheet(images, folder: Path, name: str, extra: dict, sizes=False):
    coords, height = pack(images, SHEET_W)
    sheet = Image.new("RGBA", (SHEET_W, max(1, height)))
    icons = {}
    for key, (x, y) in coords.items():
        im = images[key]
        sheet.paste(im, (x, y))
        icons[key] = [x, y, im.size[0], im.size[1]] if sizes else [x, y]
    folder.mkdir(parents=True, exist_ok=True)
    sheet.save(folder / f"{name}.webp", "WEBP", quality=86, method=6)
    (folder / f"{name}.json").write_text(json.dumps({**extra, "icons": icons}, separators=(",", ":"), sort_keys=True))
    print(f"{len(images)} images -> {folder / (name + '.webp')} ({SHEET_W}x{height})")


def main():
    if len(sys.argv) < 2:
        sys.exit("usage: convert-item-art.py path/to/art-export")
    export = Path(sys.argv[1])
    files = export / "files"
    t = json.loads((export / "tables.json").read_text(encoding="utf-8"))
    bases, visuals, words = t["BaseItemTypes"], t["ItemVisualIdentity"], t["Words"]

    def dds(visual):
        if isinstance(visual, int) and 0 <= visual < len(visuals):
            return visuals[visual].get("DDSFile") or None
        return None

    cache = {}

    def load(path):
        if path not in cache:
            f = files / path
            cache[path] = Image.open(f).convert("RGBA") if f.exists() else None
        return cache[path]

    # Gems: art of each gem's base item, keyed by its path, named by the gem.
    gem_bases = {g["BaseItemType"] for g in t["SkillGems"] if isinstance(g.get("BaseItemType"), int)}
    gem_images, gem_names = {}, {}
    for i in sorted(gem_bases):
        base = bases[i]
        path = dds(base.get("ItemVisualIdentity"))
        im = path and load(path)
        if not im or not base.get("Name"):
            continue
        gem_images.setdefault(path, im.resize((GEM_CELL, GEM_CELL), Image.LANCZOS))
        gem_names.setdefault(base["Name"], path)
    save_sheet(gem_images, ROOT / "public" / "gem-art", "gem-items", {"cell": GEM_CELL, "names": gem_names})

    # Items: every gear base the export has art for, and the uniques.
    item_images, base_names, unique_names = {}, {}, {}

    def add(path):
        im = load(path)
        if im is None:
            return False
        if path not in item_images:
            w, h = im.size
            item_images[path] = im.resize((max(1, round(w * ITEM_SCALE)), max(1, round(h * ITEM_SCALE))), Image.LANCZOS)
        return True

    for i, base in enumerate(bases):
        if i in gem_bases or not base.get("Name"):
            continue
        path = dds(base.get("ItemVisualIdentity"))
        if path and path.startswith("Art/2DItems/") and add(path):
            base_names.setdefault(base["Name"], path)
    for u in t["UniqueStashLayout"]:
        if u.get("IsAlternateArt"):
            continue
        w = u.get("WordsKey")
        name = words[w]["Text"] if isinstance(w, int) and 0 <= w < len(words) else None
        path = dds(u.get("ItemVisualIdentityKey"))
        if name and path and add(path):
            unique_names.setdefault(name, path)
    save_sheet(
        item_images,
        ROOT / "public" / "item-art",
        "items",
        {"scale": ITEM_SCALE, "bases": base_names, "uniques": unique_names},
        sizes=True,
    )
    print(f"{len(gem_names)} gems, {len(base_names)} bases, {len(unique_names)} uniques")


if __name__ == "__main__":
    main()
