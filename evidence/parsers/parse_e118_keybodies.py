#!/usr/bin/env python3
"""E-0109: 桥步伪码定点提取——关键函数全文摘要（确定性，UTF-8/LF）。

从 evidence/raw 三件 e109 raw 提取关键函数完整伪码，产
evidence/summaries/e0118-keybodies.txt，供消费窗不回读 raw。
大函数（>160 行）截断并标注行数。
"""
import hashlib
import json
import re
from pathlib import Path

RAW = Path(__file__).resolve().parents[1] / "raw"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0118-keybodies.txt"
CAP = 160

# 语义关键体（按分析主题分组；地址=resolved 宿主函数起点）
KEYS = {
    "屏 slot3 case 分发": ["0x6f2d0db0", "0x6f2d0270", "0x6f2cfbc0"],
    "屏 slot1/槽27/槽30（Main/Chatroom）": [
        "0x6f2adb10", "0x6f2d6fc0", "0x6f2d7be0",
        "0x6f2ad750", "0x6f2d6e00", "0x6f2d7b60",
    ],
    "板 slot1/slot3": [
        "0x6f2adc70", "0x6f09b470",
        "0x6f2ad720", "0x6f2cfbc0",
        "0x6f2ad6c0", "0x6f2cfb80",
        "0x6f2ada50", "0x6f0ac020",
    ],
    "构造带（写点宿主）": [
        "0x6f2a5ed0", "0x6f2a5f30", "0x6f2a60f0", "0x6f2a69e0",
        "0x6f2a6c90", "0x6f2a6cc0", "0x6f2a71e0", "0x6f2aa5d0", "0x6f2d95f0",
    ],
}

# v2 增补（收口后第二轮：未决⑥⑦④面 + 槽3 case + 构造器带全量）

# v3 增补（e109d 真空洞：数据核/单例后初始化/序列化层/SLOT 工厂）

# v4 增补（e109e/f：通道原语 + 0xb0000 位点宿主）

bodies = {}
# E-0109 本窗三件（钉名：E-0111 窗的 textsrc/textset raw 也用 e109* 投递前缀，
# glob 会串味——按 E-0109 收口提交 d98b3dd 的入库文件名精确匹配）
MY_RAWS = [
    "out-20261111083409-e118a-resolve-kwtr.json",
    "out-20261111083540-e118b-cores-jtx4.json",
]
for name in MY_RAWS:
    p = RAW / name
    d = json.loads(p.read_text(encoding="utf-8"))
    for r in d.get("results", []):
        t = r["result"]["content"][0]["text"]
        nr = json.loads(t).get("normalized_result", {})
        for it in nr.get("items", []):
            bodies[it["address"]] = (it.get("pseudocode") or "", p.name)

lines = ["E-0109 关键体伪码摘录（parse_e118_keybodies.py v1）",
         "raw: " + ", ".join(MY_RAWS),
         "raw sha256: "]
for name in MY_RAWS:
    p = RAW / name
    lines.append("  %s %s" % (name, hashlib.sha256(p.read_bytes()).hexdigest()))
lines.append("Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")
missing = []
ALL_KEYS = dict(KEYS)
for theme, addrs in ALL_KEYS.items():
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
