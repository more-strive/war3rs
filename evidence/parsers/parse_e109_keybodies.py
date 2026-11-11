#!/usr/bin/env python3
"""E-0109: 桥步伪码定点提取——关键函数全文摘要（确定性，UTF-8/LF）。

从 evidence/raw 三件 e109 raw 提取关键函数完整伪码，产
evidence/summaries/e0109-keybodies.txt，供消费窗不回读 raw。
大函数（>160 行）截断并标注行数。
"""
import hashlib
import json
import re
from pathlib import Path

RAW = Path(__file__).resolve().parents[1] / "raw"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0109-keybodies.txt"
CAP = 160

# 语义关键体（按分析主题分组；地址=resolved 宿主函数起点）
KEYS = {
    "两屏主构造": ["0x6f27ed60", "0x6f27ee20"],
    "两屏次构造/SLOT 带": ["0x6f27f470", "0x6f27f4a0", "0x6f27f530", "0x6f27f560", "0x6f27fa70"],
    "屏槽-事件激发": ["0x6f284d80", "0x6f2851d0", "0x6f284ea0", "0x6f284140", "0x6f284350"],
    "NetGlue.cpp 锚体": ["0x6f281460", "0x6f281520", "0x6f287160"],
    "事件构造/派发核心": ["0x6f281770", "0x6f281ec0", "0x6f2815e0", "0x6f282230"],
    "Battle.net 消息发送器": ["0x6f2fc4b0", "0x6f2fc590", "0x6f2fc650", "0x6f2fc710", "0x6f2fc7d0"],
    "消息基类与 Select": ["0x6f27ff40", "0x6f27ff70"],
    "事件 dtor 样本": ["0x6f27fab0", "0x6f27fdb0"],
    "GlueData/Chat": ["0x6f2a6810", "0x6f2a82d0", "0x6f2aabb0", "0x6f2c07c0"],
}

bodies = {}
for p in sorted(RAW.glob("out-*-e109*.json")):
    d = json.loads(p.read_text(encoding="utf-8"))
    for r in d.get("results", []):
        t = r["result"]["content"][0]["text"]
        nr = json.loads(t).get("normalized_result", {})
        for it in nr.get("items", []):
            bodies[it["address"]] = (it.get("pseudocode") or "", p.name)

lines = ["E-0109 关键体伪码摘录（parse_e109_keybodies.py v1）",
         "raw: " + ", ".join(sorted(p.name for p in RAW.glob("out-*-e109*.json"))),
         "raw sha256: "]
for p in sorted(RAW.glob("out-*-e109*.json")):
    lines[-1] = lines[-1] + hashlib.sha256(p.read_bytes()).hexdigest()[:16] + "…" if lines[-1].endswith("sha256: ") else lines[-1]
lines.append("Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")
missing = []
for theme, addrs in KEYS.items():
    lines.append("")
    lines.append("== %s ==" % theme)
    for a in addrs:
        if a not in bodies:
            missing.append(a)
            lines.append("%s —— 未在 raw 集内" % a)
            continue
        ps, src = bodies[a]
        ls = ps.splitlines()
        lines.append("--- %s（%s，%d 行）---" % (a, src, len(ls)))
        if len(ls) > CAP:
            lines.extend(ls[:CAP])
            lines.append("…（截断，余 %d 行见 raw）" % (len(ls) - CAP))
        else:
            lines.extend(ls)
if missing:
    lines.append("")
    lines.append("缺失: " + " ".join(missing))
OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
print("WROTE %s (%d lines, missing=%s)" % (OUT, len(lines), missing or "-"))
