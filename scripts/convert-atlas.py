#!/usr/bin/env python3
"""Turns atlas-export/ (made by `npm run extract-atlas` on a PC with the game)
into the app's Atlas tree: public/atlas/atlas.json plus sprite sheets.

Run: python3 scripts/convert-atlas.py <path-to-atlas-export> [out-dir]
Needs Pillow (reads the game's .dds textures).
"""
import json
import math
import struct
import sys
from pathlib import Path

from PIL import Image

# PoE2 passive tree orbit constants (same as the character tree; PoB2 TreeData/1_0).
ORBIT_RADII = [0, 82, 162, 335, 493, 662, 846, 251, 1080, 1322]
SKILLS_PER_ORBIT = [1, 12, 24, 24, 72, 72, 72, 24, 72, 144]
ATLAS_PSG = "Metadata/AtlasSkillGraphs/AtlasSkillGraph.psg"
ATLAS_UI_ART = "Atlas"
ICON_SIZE = {"normal": 64, "notable": 96, "keystone": 128}


def parse_psg(data: bytes):
    p = 0

    def take(fmt):
        nonlocal p
        v = struct.unpack_from(fmt, data, p)
        p += struct.calcsize(fmt)
        return v[0]

    version = take("<H")
    p += 11
    roots = [take("<Q") for _ in range(take("<i"))]
    groups = []
    for _ in range(take("<i")):
        g = {"x": take("<f"), "y": take("<f"), "flags": take("<i"), "unk1": take("<i"), "unk2": take("<B"), "passives": []}
        for _ in range(take("<i")):
            node = {"id": take("<i"), "orbit": take("<i"), "index": take("<i"), "links": []}
            for _ in range(take("<i")):
                node["links"].append({"id": take("<i"), "orbit": take("<i")})
            g["passives"].append(node)
        groups.append(g)
    if p != len(data):
        raise ValueError(f"psg parse stopped at {p} of {len(data)} bytes")
    return version, roots, groups


def main():
    src = Path(sys.argv[1])
    out = Path(sys.argv[2]) if len(sys.argv) > 2 else Path(__file__).resolve().parent.parent / "public" / "atlas"
    out.mkdir(parents=True, exist_ok=True)
    files = src / "files"
    tables = json.loads((src / "tables.json").read_text(encoding="utf-8"))
    sprites = {s["name"]: s for s in json.loads((src / "summary.json").read_text(encoding="utf-8"))["sprites"]}
    passives = tables["PassiveSkills"]
    stats = tables["Stats"]
    subtrees = tables.get("AtlasPassiveSkillSubTrees", [])
    by_graph = {r["PassiveSkillGraphId"]: r for r in passives}

    _, roots, groups = parse_psg((files / ATLAS_PSG).read_bytes())

    nodes = []
    out_groups = {}
    icons = {}
    for gi, g in enumerate(groups):
        out_groups[str(gi)] = {"x": round(g["x"], 1), "y": round(g["y"], 1)}
        for n in g["passives"]:
            row = by_graph.get(n["id"])
            if row is None:
                continue
            o = n["orbit"]
            angle = 2 * math.pi * n["index"] / SKILLS_PER_ORBIT[o]
            r = ORBIT_RADII[o]
            x = g["x"] + math.sin(angle) * r
            y = g["y"] - math.cos(angle) * r
            if n["id"] in roots:
                kind = "AtlasStart"
            elif row.get("IsKeystone"):
                kind = "Keystone"
            elif row.get("IsNotable"):
                kind = "Notable"
            else:
                kind = "Normal"
            stat_list = []
            for i, sid in enumerate(row.get("Stats") or []):
                value = row.get(f"Stat{i + 1}Value")
                stat_list.append({"id": stats[sid]["Id"], "value": value})
            sub = row.get("AtlasSubTree")
            icon = row.get("Icon_DDSFile") or None
            if icon and kind != "AtlasStart":
                icons.setdefault(icon, "keystone" if kind == "Keystone" else "notable" if kind == "Notable" else "normal")
            nodes.append({
                "id": n["id"],
                "skill_id": row["Id"],
                "name": row.get("Name") or "",
                "type": kind,
                "x": round(x, 1),
                "y": round(y, 1),
                "group": gi,
                "orbit": o,
                "icon": icon,
                "stat_ids": stat_list,
                "subtree": subtrees[sub]["Id"] if sub is not None and sub < len(subtrees) else None,
                "links": [l["id"] for l in n["links"]],
            })

    # Sprite sheet of icons (one tree unit = one game pixel at 1080p).
    sheet_items = sorted(icons.items(), key=lambda kv: -ICON_SIZE[kv[1]])
    cols = 16
    cell = max(ICON_SIZE.values())
    rows = math.ceil(len(sheet_items) / cols) or 1
    sheet = Image.new("RGBA", (cols * cell, rows * cell))
    dim = Image.new("RGBA", sheet.size)
    frames, dim_frames = {}, {}
    for i, (path, kind) in enumerate(sheet_items):
        f = files / path
        if not f.exists():
            continue
        size = ICON_SIZE[kind]
        im = Image.open(f).convert("RGBA").resize((size, size), Image.LANCZOS)
        x, y = (i % cols) * cell, (i // cols) * cell
        sheet.paste(im, (x, y))
        grey = im.convert("LA").convert("RGBA")
        grey.putalpha(im.getchannel("A"))
        grey = Image.blend(Image.new("RGBA", im.size, (0, 0, 0, 0)), grey, 0.75)
        dim.paste(grey, (x, y))
        frames[f"atlasActive:{path}"] = {"frame": {"x": x, "y": y, "w": size, "h": size}}
        dim_frames[f"atlasInactive:{path}"] = {"frame": {"x": x, "y": y, "w": size, "h": size}}
    sheet.save(out / "atlas-skills.webp", quality=90)
    dim.save(out / "atlas-skills-disabled.webp", quality=90)
    meta = lambda name, im: {"image": name, "scale": "1", "size": {"w": im.width, "h": im.height}}
    (out / "atlas-skills.json").write_text(json.dumps({"frames": frames, "meta": meta("atlas-skills.webp", sheet)}))
    (out / "atlas-skills-disabled.json").write_text(json.dumps({"frames": dim_frames, "meta": meta("atlas-skills-disabled.webp", dim)}))

    # Node frames for the Atlas tree (PassiveSkillTreeUIArt "Atlas").
    ui = next(r for r in tables["PassiveSkillTreeUIArt"] if r["Id"] == ATLAS_UI_ART)
    frame_art = tables["PassiveSkillTreeNodeFrameArt"]
    wanted = {}
    for kind, col in (("Normal", "PassiveFrame"), ("Notable", "NotableFrame"), ("Keystone", "KeystoneFrame"), ("AtlasStart", "AscendancyStart")):
        row = frame_art[ui[col]]
        for state, key in (("normal", "Normal"), ("path", "CanAllocate"), ("alloc", "Active")):
            wanted[f"atlasFrame:{kind}:{state}"] = row[key]
    imgs = []
    for name, sprite_name in wanted.items():
        s = sprites.get(sprite_name)
        if not s or not (files / s["spritePath"]).exists():
            continue
        sheet_im = Image.open(files / s["spritePath"]).convert("RGBA")
        # In UIImages lists "top" is the x offset and "left" the y offset.
        crop = sheet_im.crop((s["top"], s["left"], s["top"] + s["width"], s["left"] + s["height"]))
        imgs.append((name, crop))
    fw = sum(im.width for _, im in imgs) or 1
    fh = max((im.height for _, im in imgs), default=1)
    fsheet = Image.new("RGBA", (fw, fh))
    fframes = {}
    x = 0
    for name, im in imgs:
        fsheet.paste(im, (x, 0))
        fframes[name] = {"frame": {"x": x, "y": 0, "w": im.width, "h": im.height}}
        x += im.width
    fsheet.save(out / "atlas-frame.webp", quality=92)
    (out / "atlas-frame.json").write_text(json.dumps({"frames": fframes, "meta": meta("atlas-frame.webp", fsheet)}))

    data = {
        "tree_version": "atlas",
        "nodes": nodes,
        "groups": out_groups,
        "orbit_radii": ORBIT_RADII,
        "classes": [],
        "roots": roots,
        "subtrees": [{"id": s["Id"], "description": s.get("Description")} for s in subtrees],
    }
    (out / "atlas.json").write_text(json.dumps(data, separators=(",", ":")))
    print(f"{len(nodes)} nodes, {len(frames)} icons, {len(fframes)} frames -> {out}")


if __name__ == "__main__":
    main()
