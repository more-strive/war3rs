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

# v2 增补（收口后第二轮：未决⑥⑦④面 + 槽3 case + 构造器带全量）
KEYS2 = {
    "两屏 slot1/slot3（未决⑥④）": [
        "0x6f27feb0", "0x6f27fee0", "0x6f2843d0", "0x6f284470",
    ],
    "GS 其余槽（+0x18..+0x3c 面收全）": [
        "0x6f284300", "0x6f2853a0", "0x6f285430", "0x6f285470", "0x6f2854b0", "0x6f285530",
    ],
    "TGS 其余槽（+0x1c..+0x24）": [
        "0x6f2852f0", "0x6f2853d0", "0x6f2854f0",
    ],
    "CTestGameSetup/GlueData 槽": [
        "0x6f280030", "0x6f2844c0", "0x6f2ada20", "0x6f2d0cf0",
    ],
    "事件构造器带（样本）": [
        "0x6f27e980", "0x6f27eba0", "0x6f27ec50",
    ],
    "消息 Select 构造器（样本）": [
        "0x6f27efd0", "0x6f27eee0",
    ],
    "NetGlue 核心（转换/重置族）": [
        "0x6f280340", "0x6f280690", "0x6f2810a0", "0x6f2822d0", "0x6f282330",
        "0x6f282b40", "0x6f2856d0", "0x6f285a60", "0x6f285aa0", "0x6f285b20",
        "0x6f285d70", "0x6f285e20",
    ],
    "Select 消息网络侧": [
        "0x6f286810", "0x6f286890", "0x6f286910", "0x6f286990", "0x6f286a10",
    ],
    "SLOT 消费（颜色/槽操作）": [
        "0x6f286bd0", "0x6f286c40", "0x6f286e60", "0x6f286ec0",
    ],
}

# v3 增补（e109d 真空洞：数据核/单例后初始化/序列化层/SLOT 工厂）
KEYS3 = {
    "数据核构造（NetGlue.cpp:0xcf, 0x44c）": ["0x6f1bb0f0", "0x6f2816b0"],
    "单例后初始化三连（GS/TGS）": [
        "0x6f287220", "0x6f2822d0", "0x6f285bb0",
        "0x6f287230", "0x6f282330", "0x6f285c70",
    ],
    "消息序列化委托（五体样本）": [
        "0x6f2fd910", "0x6f2fd950", "0x6f2fda10",
    ],
    "消息面判别（五路样本）": [
        "0x6f313e70", "0x6f313ea0", "0x6f313ed0",
    ],
    "GlueData 新建五连调+0x4b8 挂件": ["0x6f30eda0", "0x6f2a6a50"],
    "SLOT 工厂/转换/颜色写": [
        "0x6f2810d0", "0x6f2834c0", "0x6f283a30", "0x6f27f7b0", "0x6f286d70",
    ],
    "case 处理内层（team/color/race/handicap 施加）": [
        "0x6f286030", "0x6f286190", "0x6f286260", "0x6f286670", "0x6f2863a0",
    ],
}

# v4 增补（e109e/f：通道原语 + 0xb0000 位点宿主）
KEYS4 = {
    "通道/消息原语": ["0x6f311ae0", "0x6f30ee00", "0x6f30ada0"],
    "0xb0000 位点宿主（构造模板/连接状态机）": [
        "0x6f302020", "0x6f302060", "0x6f2cc4d0", "0x6f30fa60", "0x6f30fa80",
    ],
}

bodies = {}
# E-0109 本窗三件（钉名：E-0111 窗的 textsrc/textset raw 也用 e109* 投递前缀，
# glob 会串味——按 E-0109 收口提交 d98b3dd 的入库文件名精确匹配）
MY_RAWS = [
    "out-20261111065254-e109a-resolve-3qei.json",
    "out-20261111065747-e109b-family-az1s.json",
    "out-20261111065749-e109c-netcore-s6wt.json",
    "out-20261111080403-e109d-holes-j4um.json",
    "out-20261111082041-e109e-msgdisp-xeub.json",
    "out-20261111082259-e109f-recv-sznu.json",
]
for name in MY_RAWS:
    p = RAW / name
    d = json.loads(p.read_text(encoding="utf-8"))
    for r in d.get("results", []):
        t = r["result"]["content"][0]["text"]
        nr = json.loads(t).get("normalized_result", {})
        for it in nr.get("items", []):
            bodies[it["address"]] = (it.get("pseudocode") or "", p.name)

lines = ["E-0109 关键体伪码摘录（parse_e109_keybodies.py v4）",
         "raw: " + ", ".join(MY_RAWS),
         "raw sha256: "]
for name in MY_RAWS:
    p = RAW / name
    lines.append("  %s %s" % (name, hashlib.sha256(p.read_bytes()).hexdigest()))
lines.append("Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")
missing = []
ALL_KEYS = dict(KEYS)
ALL_KEYS.update(KEYS2)
ALL_KEYS.update(KEYS3)
ALL_KEYS.update(KEYS4)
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
