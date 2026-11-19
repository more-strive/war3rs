#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""w38 R1 摘要提取：粒子/光照求值班（e235 aq..au）——从六 raw 定点提取关键体
伪码摘录到 summaries/e0235-particle-light-eval.txt。双跑 stdout 同哈希。
"""
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"

SOURCES = {
    "aq1": "out-20261119131916-e235aq-particle-runtime-euwa.json",
    "aq2": "out-20261119131927-e235aq-particle-runtime-6bxh.json",
    "ar": "out-20261119131931-e235ar-light-apply-ixzv.json",
    "as": "out-20261119132127-e235as-update-stations-5gig.json",
    "at": "out-20261119132352-e235at-symbol-sweep-durs.json",
    "au": "out-20261119132423-e235au-gllight-xrefs-cte9.json",
}

EXCERPTS = [
    ("aq2", "0x6f135340", 40),
    ("aq2", "0x6f19b430", 44),
    ("aq2", "0x6f19ae90", 44),
    ("aq2", "0x6f19ad00", 14),
    ("aq2", "0x6f19bc20", 41),
    ("aq1", "0x6f13e0f0", 70),
    ("as", "0x6f13f100", 34),
    ("as", "0x6f77ece0", 22),
    ("ar", "0x6f77cf50", 11),
    ("at", "0x6f19f500", 17),
]


def bodies_of(fname):
    d = json.loads((RAW / fname).read_text(encoding="utf-8"))
    out = {}
    for r in d.get("results", []):
        for item in r.get("result", {}).get("content", []):
            try:
                pl = json.loads(item.get("text", ""))
            except Exception:
                continue
            nres = pl.get("normalized_result") or pl
            if isinstance(nres, dict):
                for b in nres.get("items", []):
                    if isinstance(b, dict):
                        out[str(b.get("address", "")).lower()] = b
    return out


def callers_of(fname):
    d = json.loads((RAW / fname).read_text(encoding="utf-8"))
    out = []
    for r in d.get("results", []):
        if r["call"].get("tool") != "procedure_callers":
            continue
        args = r["call"].get("args", {})
        txt = r["result"]["content"][0]["text"]
        try:
            nr = json.loads(txt).get("normalized_result")
        except Exception:
            continue
        c = nr.get("callers") if isinstance(nr, dict) else nr
        out.append((args.get("procedure"), c))
    return out


def main():
    cache = {}
    lines = []
    lines.append("E-0235 增补·粒子/光照求值班（w38 aq..au）——摘要档（双跑同源）")
    lines.append("目标=Game.dll e04d1716…d0c3a（六 raw subject 逐份断言）")
    lines.append("")
    lines.append("## A. 调用图（procedure_callers 全值）")
    for key in ("aq2", "as"):
        for proc, cs in callers_of(SOURCES[key]):
            lines.append(f"callers {proc} = {cs}")
    lines.append("glLightfv xrefs = 0x6f0ea5d3/0x6f0ea6c6/0x6f0ea752/0x6f0ea7c7/"
                 "0x6f0eafc9/0x6f0eb08a/0x6f0eb11c + IAT")
    lines.append("glLightf xrefs = 0x6f0ea7ee/0x6f0ea80b/0x6f0eb196/0x6f0eb1b3 + IAT")
    lines.append("glLightModelfv xrefs = 0x6f0ea597 + IAT")
    lines.append("（=全部落 0x6f0ea5xx..0x6f0eb1xx 设备带：ea500 GL 初始态/ef590/"
                 "ead80/efb60——模型侧零独立 GL 灯站）")
    lines.append("")
    lines.append("## B. 关键体摘录")
    for src, addr, maxlines in EXCERPTS:
        if src not in cache:
            cache[src] = bodies_of(SOURCES[src])
        b = cache[src].get(addr.lower())
        if not b:
            lines.append(f"### {addr} MISSING in {src}")
            continue
        lines.append(f"### {addr} ({SOURCES[src]})")
        pseudo = (b.get("pseudocode") or "").strip().splitlines()
        lines.extend(pseudo[:maxlines])
        lines.append("")
    out = "\n".join(lines) + "\n"
    print(out)
    sys.stderr.write("sha256:" + hashlib.sha256(out.encode("utf-8")).hexdigest() + "\n")


if __name__ == "__main__":
    main()
