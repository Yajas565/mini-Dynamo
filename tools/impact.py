#!/usr/bin/env python3
"""Change-impact analysis: list everything that references an architecture item.

  python3 tools/impact.py IF-010
  python3 tools/impact.py C-05 FR-016

Walks the data model in docs/architecture-explorer/data and prints, for each item,
the components, interfaces, requirements, tests, workflows, ADRs and milestones that
reference it directly, plus the second ring (items that reference those).
"""
import json
import re
import sys
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent / "docs" / "architecture-explorer" / "data"


def items():
    for f in sorted(DATA.glob("*.json")):
        doc = json.loads(f.read_text())
        for key, coll in doc.items():
            if isinstance(coll, list):
                for it in coll:
                    if isinstance(it, dict) and "id" in it:
                        yield it


def refs(obj):
    """All ID-like strings inside an item (except its own id)."""
    out = set()

    def walk(x):
        if isinstance(x, dict):
            for k, v in x.items():
                if k != "id":
                    walk(v)
        elif isinstance(x, list):
            for v in x:
                walk(v)
        elif isinstance(x, str):
            for tok in x.replace(",", " ").replace("(", " ").replace(")", " ").split():
                tok = tok.strip(".;:`'\"")
                if "-" in tok and tok.split("-")[0] in {"C", "CT", "X", "IF", "FR", "NFR", "BR", "RULE", "DM", "SM", "TS", "WF", "FM", "ADR", "M", "L", "EXP", "LIM", "EXT", "OQ", "A"}:
                    out.add(tok)
    walk(obj)
    return out


def main(targets):
    all_items = list(items())
    index = {it["id"]: it for it in all_items}
    back = {}
    for it in all_items:
        for r in refs(it):
            back.setdefault(r, set()).add(it["id"])
    for m in all_items:  # milestone membership by field
        if m.get("milestone"):
            back.setdefault(m["id"], set()).add(m["milestone"])
    for t in targets:
        if t not in index:
            print(f"{t}: unknown id")
            continue
        direct = set(back.get(t, set())) | (refs(index[t]) & set(index))
        second = set()
        for d in direct:
            second |= back.get(d, set())
        second -= direct | {t}
        print(f"== Impact of changing {t} ({index[t].get('name', '')})")
        for title, group in (("Direct", direct), ("Second ring", second)):
            by_kind = {}
            for x in sorted(group):
                by_kind.setdefault(re.match(r"[A-Z]+", x).group(0), []).append(x)
            print(f"  {title}:")
            for k, v in sorted(by_kind.items()):
                print(f"    {k:5} {', '.join(v)}")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        print(__doc__)
        sys.exit(2)
    main(sys.argv[1:])
