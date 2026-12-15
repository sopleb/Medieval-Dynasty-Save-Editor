#!/usr/bin/env python3
"""Builds src-tauri/data/items.json from an item export (items.csv + items_full.json).

    python3 -I tools/import-items.py [EXPORT_DIR]      # default: ../medieval-dynasty-item-ids

Only IDs, English names, categories, weight, price, DLC and per-item condition data are kept.
The save stores condition as the item table's Stats.HP x 10 (verified against a real save).
"""
import csv
import json
import pathlib
import sys

root = pathlib.Path(__file__).resolve().parent.parent
src = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else root.parent / "medieval-dynasty-item-ids")
rows = {r["ItemID"]: r for r in csv.DictReader(open(src / "items.csv", encoding="utf-8"))}
full = json.load(open(src / "items_full.json", encoding="utf-8"))

def num(s):
    try:
        return float(s)
    except (TypeError, ValueError):
        return 0.0

items = []
for item_id in sorted(full, key=str.lower):
    r = rows.get(item_id, {})
    s, st = full[item_id].get("Settings", {}), full[item_id].get("Stats", {})
    hp = num(st.get("HP"))
    flags = (1 if s.get("UseCondition") else 0) | (2 if s.get("UseFreshness") else 0)
    items.append([
        item_id,
        r.get("Name", ""),
        r.get("Category", ""),
        r.get("SubCategory", ""),
        num(r.get("Weight")),
        num(r.get("Price")),
        (r.get("DLC") or "DLC_NONE").removeprefix("DLC_"),
        round(hp * 10) if hp > 0 else 0,
        flags,
    ])

out = {
    "fields": ["id", "name", "category", "subCategory", "weight", "price", "dlc", "full", "flags"],
    "flags": {"1": "condition is durability", "2": "food freshness"},
    "items": items,
}
dest = root / "src-tauri" / "data" / "items.json"
dest.write_text(json.dumps(out, separators=(",", ":"), ensure_ascii=False) + "\n", encoding="utf-8")
print(f"wrote {len(items)} items to {dest.relative_to(root)}")
