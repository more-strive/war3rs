#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""w38 语料盘点：al..ap 五 raw + e0252-i raw 的函数体覆盖清单（零桥只读）。

对每份 raw 提取 batch_decompile 各体的入口/大小/伪码行数与 normalize 后的关键调用，
用于判定 PREM/PRE2/发射器子臂族与 LITE 臂（daa0）在库状态。双跑 stdout 同哈希。
"""
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"

FILES = [
    "out-20261119001228-e235al-pose-trio-vbec.json",
    "out-20261119001233-e235am-cam-terminal-ygrk.json",
    "out-20261119001416-e235an-pose-helpers-v83u.json",
    "out-20261119001528-e235ao-quat-interp-lvo6.json",
    "out-20261119001702-e235ap-interp-cores-ealf.json",
    "out-20261117050055-e0252-i-tilesetload-yuh6.json",
]

INTEREST = {
    "FUN_6f1991a0": "db20 case4 提交族(2570B)",
    "FUN_6f19f360": "case5 关联(235B)",
    "FUN_6f19f390": "db20 case5 提交族(1303B)",
    "FUN_6f19c520": "db20 case6 提交族(4064B)",
    "FUN_6f77db20": "kind 分派体",
    "FUN_6f77daa0": "db20 case2=LITE 臂?",
    "FUN_6f77da20": "db20 case7 臂",
    "FUN_6f77eeb0": "db20 case4 前段",
    "FUN_6f77ec10": "db20 case5 前段",
    "FUN_6f77f9d0": "db20 case6 前段",
    "FUN_6f77d560": "billboard 朝向体(4537B)",
    "FUN_6f77f5e0": "子臂 f5e0",
    "FUN_6f77f6c0": "子臂 f6c0",
    "FUN_6f77f490": "子臂 f490",
    "FUN_6f77f570": "子臂 f570",
    "FUN_6f77ee40": "子臂 ee40",
    "FUN_6f77ed60": "子臂 ed60",
    "FUN_6f77f730": "子臂 f730",
    "FUN_6f77f650": "子臂 f650",
    "FUN_6f77f3c0": "子臂 f3c0",
    "FUN_6f13e0f0": "PRE2 安装器(e0252-i)",
    "FUN_6f19fa50": "PRE2 filter consume 点",
}


def dig_calls(pseudo: str, limit=24):
    names = []
    for tok in pseudo.replace("(", " ").replace(")", " ").split():
        if tok.startswith("FUN_") and tok not in names:
            names.append(tok)
        if len(names) >= limit:
            break
    return names


def main():
    lines = []
    for fname in FILES:
        path = RAW / fname
        data = json.loads(path.read_text(encoding="utf-8"))
        lines.append(f"== {fname}")
        for res in data.get("results", []):
            call = res.get("call", {})
            args = call.get("args", {})
            tool = call.get("tool", "?")
            for item in res.get("result", {}).get("content", []):
                text = item.get("text", "")
                try:
                    payload = json.loads(text)
                except Exception:
                    lines.append(f"  [{tool}] non-json: {str(text)[:80]}")
                    continue
                nres = payload.get("normalized_result") or payload
                addr_args = args.get("addresses") or []
                lines.append(f"  [{tool}] addrs={addr_args}")
                if isinstance(nres, (str, int, float)):
                    lines.append(f"    scalar nres: {str(nres)[:80]}")
                    continue
                if isinstance(nres, list):
                    items = nres
                else:
                    items = nres.get("items") or nres.get("bodies") or []
                if isinstance(items, dict):
                    items = list(items.values())
                if not items and isinstance(nres, dict):
                    lines.append(f"    keys: {list(nres.keys())[:16]}")
                    continue
                for b in items:
                    if not isinstance(b, dict):
                        lines.append(f"    [str item] {str(b)[:60]}")
                        continue
                    entry = (
                        b.get("procedure")
                        or b.get("entry")
                        or b.get("address")
                        or "?"
                    )
                    if isinstance(entry, dict):
                        entry = (
                            entry.get("canonical")
                            or entry.get("address")
                            or "?"
                        )
                    ok = b.get("status") or b.get("ok")
                    pseudo = b.get("pseudocode") or b.get("decompilation") or ""
                    plines = pseudo.count("\n") + 1 if pseudo else 0
                    tag = INTEREST.get(str(entry), "")
                    lines.append(
                        f"    {entry} status={ok} plines={plines}"
                        f" {'<' + tag + '>' if tag else ''}"
                    )
                    if tag and plines:
                        lines.append(
                            f"      calls: {' '.join(dig_calls(pseudo))}"
                        )
    out = "\n".join(lines)
    print(out)
    sys.stderr.write(
        "sha256:" + hashlib.sha256(out.encode("utf-8")).hexdigest() + "\n"
    )


if __name__ == "__main__":
    main()
