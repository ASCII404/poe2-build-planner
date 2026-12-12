#!/usr/bin/env python3
"""Builds the skill icon sheet the Skills tab uses, from Path of Building 2's
own packed icons (engine/pob2/src/Data/Skills/gem-icons_*.dds.zst, listed in
SkillAssets.lua). Those are DDS texture arrays: one icon per layer.

Output: public/gem-art/skill-icons.webp (64 px cells) and skill-icons.json
({ "Art/2DArt/SkillIcons/X.dds": [x, y] }). The art is (c) Grinding Gear Games.

Needs Pillow and zstandard: pip install pillow zstandard
Run from the repo folder: python scripts/convert-skill-icons.py
"""
import json
import math
import re
import struct
import sys
from pathlib import Path

import zstandard
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SKILLS = ROOT / "engine" / "pob2" / "src" / "Data" / "Skills"
OUT = ROOT / "public" / "gem-art"
CELL = 64

# DXGI formats PoB uses for these sheets: block size in bytes, Pillow decoder args.
FORMATS = {
    71: (8, ("bcn", 1)),  # BC1_UNORM
    72: (8, ("bcn", 1)),  # BC1_UNORM_SRGB
    77: (16, ("bcn", 3)),  # BC3_UNORM
    98: (16, ("bcn", 7)),  # BC7_UNORM
    99: (16, ("bcn", 7)),  # BC7_UNORM_SRGB
    28: (None, None),  # R8G8B8A8_UNORM
    29: (None, None),
}


def read_layers(path: Path):
    data = zstandard.ZstdDecompressor().stream_reader(path.open("rb")).read()
    if data[:4] != b"DDS ":
        raise ValueError(f"{path.name} isn't a DDS file")
    head = struct.unpack("<31I", data[4:128])
    height, width, mips = head[2], head[3], max(1, head[6])
    fourcc = data[84:88]
    offset = 128
    dxgi, layers = None, 1
    if fourcc == b"DX10":
        dxgi, _dim, _flags, layers, _ = struct.unpack("<5I", data[128:148])
        offset = 148
    if dxgi not in FORMATS:
        raise ValueError(f"{path.name}: unsupported format {fourcc!r}/{dxgi}")
    block, decoder = FORMATS[dxgi]

    def mip_size(w, h):
        if block is None:
            return w * h * 4
        return max(1, (w + 3) // 4) * max(1, (h + 3) // 4) * block

    layer_size = sum(mip_size(max(1, width >> m), max(1, height >> m)) for m in range(mips))
    out = []
    for i in range(layers):
        start = offset + i * layer_size
        raw = data[start : start + mip_size(width, height)]
        if block is None:
            im = Image.frombytes("RGBA", (width, height), raw)
        else:
            im = Image.frombytes("RGBA", (width, height), raw, *decoder)
        out.append(im)
    return out


def main():
    lua = (SKILLS / "SkillAssets.lua").read_text(encoding="utf-8")
    icons = {}
    for sheet, body in re.findall(r'\["(gem-icons_[^"]+)"\]=\{(.*?)\n\t\t\}', lua, re.S):
        path = SKILLS / sheet
        if not path.exists():
            print(f"missing {sheet}; run npm run fetch-pob2 first", file=sys.stderr)
            continue
        layers = read_layers(path)
        for name, layer in re.findall(r'\["([^"]+)"\]=(\d+)', body):
            i = int(layer) - 1  # Lua tables count from 1
            if 0 <= i < len(layers):
                icons[name] = layers[i]
    names = sorted(icons)
    cols = 32
    rows = math.ceil(len(names) / cols)
    sheet = Image.new("RGBA", (cols * CELL, rows * CELL))
    coords = {}
    for n, name in enumerate(names):
        x, y = (n % cols) * CELL, (n // cols) * CELL
        im = icons[name]
        if im.size != (CELL, CELL):
            im = im.resize((CELL, CELL), Image.LANCZOS)
        sheet.paste(im, (x, y))
        coords[name] = [x, y]
    OUT.mkdir(parents=True, exist_ok=True)
    sheet.save(OUT / "skill-icons.webp", "WEBP", quality=88, method=6)
    (OUT / "skill-icons.json").write_text(json.dumps({"cell": CELL, "icons": coords}, separators=(",", ":")))
    print(f"{len(names)} skill icons -> {OUT / 'skill-icons.webp'}")


if __name__ == "__main__":
    main()
