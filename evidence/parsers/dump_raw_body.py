#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""从 evidence/raw 库 dump 指定函数伪码（零桥只读）。用法：
python -I dump_raw_body.py 0x6f77db20 [more addrs...]
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"


def find(addr: str):
    hits = []
    for fp in sorted(RAW.glob("*.json")):
        try:
            d = json.loads(fp.read_text(encoding="utf-8"))
        except Exception:
            continue
        for r in d.get("results", []):
            for item in r.get("result", {}).get("content", []):
                text = item.get("text", "")
                try:
                    pl = json.loads(text)
                except Exception:
                    continue
                nres = pl.get("normalized_result") or pl
                if not isinstance(nres, dict):
                    continue
                for b in nres.get("items", []):
                    if not isinstance(b, dict):
                        continue
                    if str(b.get("address", "")).lower() == addr.lower():
                        hits.append((fp.name, b))
    return hits


def main():
    for addr in sys.argv[1:]:
        hits = find(addr)
        if not hits:
            print(f"### {addr}: NOT FOUND in raw library")
            continue
        fname, b = hits[0]
        print(f"### {addr} ({fname}) status={b.get('status')}")
        print(b.get("pseudocode", ""))
        print()


if __name__ == "__main__":
    main()
