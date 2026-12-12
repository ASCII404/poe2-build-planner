#!/usr/bin/env python3
"""Turns the game's keyword explanations into public/keywords.json.

The game explains words like "Ignite" or "Critical Hit" when you hover them
(the KeywordPopups table). The planner shows the same explanations on gem
and item text. Input: the art-export folder from `npm run extract-art`
(tables.json). Usage:

    python scripts/convert-keywords.py art-export
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "public" / "keywords.json"

# Game text markup: [Id|Shown text] or [Id], <tag>{text}
LINK = re.compile(r"\[([^\]|]+)\|([^\]]+)\]|\[([^\]]+)\]")
# Ordinary words that would underline most lines.
SKIP = {"test", "damage", "skill", "skills", "item", "items", "level", "enemy", "enemies", "you"}

TAG = re.compile(r"<[^>{}]*>\{([^{}]*)\}")


def clean(text: str) -> str:
    text = text.replace("\r\n", "\n")
    prev = None
    while prev != text:
        prev = text
        text = TAG.sub(r"\1", text)
    text = LINK.sub(lambda m: m.group(2) or m.group(3), text)
    return re.sub(r"[ \t]+", " ", text).strip()


def main() -> None:
    if len(sys.argv) < 2:
        sys.exit("usage: python scripts/convert-keywords.py <art-export folder>")
    tables = json.loads((Path(sys.argv[1]) / "tables.json").read_text(encoding="utf-8"))
    rows = tables.get("KeywordPopups")
    if not rows:
        sys.exit("tables.json has no KeywordPopups: run npm run extract-art again with the latest script")
    terms = {}
    for row in rows:
        name = clean(row.get("Term") or row.get("Name") or "")
        desc = clean(row.get("Definition") or row.get("Description") or "")
        if row.get("Id") == "Test" or name.lower() in SKIP:
            continue
        if name and desc and name.lower() not in {k.lower() for k in terms}:
            terms[name] = desc
    OUT.write_text(json.dumps({"terms": dict(sorted(terms.items()))}, ensure_ascii=False, indent=0), encoding="utf-8")
    print(f"{len(terms)} keywords -> {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
