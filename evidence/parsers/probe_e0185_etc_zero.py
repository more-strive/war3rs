#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""合并零桥探针：面F G1 增补 / 面P 数据转储 / 面S 粘滞字写方 / 面D 语料对拍 / 面 G 16bpp 字节。

输出：evidence/summaries/e0185-etc-zero.txt（确定性，无时间戳）。
"""

import hashlib
import re
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402
from parse_e0034_war3load import decode_one, Undecodable  # noqa: E402


ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0185-etc-zero.txt"

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

LINES: list[str] = []
CHECKS: list[tuple[bool, str]] = []


def check(cond, msg):
    CHECKS.append((bool(cond), msg))


def main() -> None:
    game_dll = CORPUS / "Game.dll"
    sha = hashlib.sha256(game_dll.read_bytes()).hexdigest()
    check(sha == GAME_SHA, "Game.dll sha256")
    g = Pe(str(game_dll))
    BASE = g.image_base
    tv, tr, ts = g.text_span()
    blob = g.data[tr : tr + ts]

    def refs(target):
        pat = struct.pack("<I", target)
        hits = []
        cur = 0
        while True:
            i = blob.find(pat, cur)
            if i < 0:
                break
            hits.append(BASE + tv + i)
            cur = i + 1
        return hits

    LINES.append("# 合并零桥机械值（面F/P/S/D/G）")
    LINES.append(f"- Game.dll sha256 {sha}")

    # ---- 面 F：this+0x9c 写方（disp32 扫描 89 /r +0x9c 与 C7 /r +0x9c）----
    LINES.append("\n## F1. this+0x9c 写方扫描（89 /r disp32 0x9c 与 C7 /r disp32 0x9c）")
    pat_w = re.compile(rb"\x89[\x80-\x87\x8d-\x8f]\x9c\x00\x00\x00|\xc7[\x40-\x47\x80-\x87]\x9c\x00\x00\x00")
    hits = [(BASE + tv + m.start()) for m in pat_w.finditer(blob)]
    LINES.append(f"- 写站 {len(hits)} 处: {['%x' % h for h in hits[:20]]}")
    # 宿主粗归带
    bands = {}
    for h in hits:
        r = h - BASE
        band = "0x%x 带" % (r & 0xFF0000)
        bands.setdefault(band, 0)
        bands[band] += 1
    LINES.append(f"- 带分布: {bands}")

    # ---- 面 F：渲染状态 A/B 两栈分配点（this+0x52c/0x538 写站）----
    LINES.append("\n## F2. 渲染状态 A/B 栈（+0x52c/+0x538）写站扫描")
    for off, nm in [(0x52C, "A 栈 +0x52c"), (0x538, "B 栈 +0x538")]:
        pat2 = re.compile(rb"(?:\x89[\x80-\x87\x8d-\x8f]|\xc7[\x40-\x47])" + struct.pack("<I", off)[:3] + rb"\x00")
        # disp32 形：mod=2 → 89 /r 后 4 字节 disp；简化扫 disp32 等于 off 的 89/C7 邻域
        hits2 = []
        cur = 0
        needle = struct.pack("<I", off)
        while True:
            i = blob.find(needle, cur)
            if i < 0:
                break
            if i >= 2 and blob[i - 2] in (0x89, 0xC7) or (i >= 1 and blob[i - 1] in (0x89, 0xC7)):
                hits2.append(BASE + tv + i)
            cur = i + 1
        LINES.append(f"- {nm}: {len(hits2)} 站 {['%x' % h for h in hits2[:12]]}")

    # ---- 面 F：CAdManager COL 链复核（0x6f97c504/0x6f97c508）----
    LINES.append("\n## F3. CAdManager COL 链复核（E-0106 ⑤连带发现）")
    for va in (0x6F97C3F4, 0x6F97C4DC, 0x6F97C504):
        o = g.off(va - BASE)
        vals = struct.unpack_from("<III", g.data, o)
        LINES.append(f"- 0x{va:x}: {['0x%x' % v for v in vals]}")
    # COL 自描述读：+0xc
    for va, nm in [(0x6F97C504, "CAdManager 表头 COL"), (0x6F97C508, "CAdManager vt 候选")]:
        try:
            o = g.off(va - BASE)
            LINES.append(f"- {nm} @0x{va:x} 首 dword=0x%x" % struct.unpack_from("<I", g.data, o)[0])
        except Exception as e:
            LINES.append(f"- {nm}: {e}")

    # ---- 面 P：0x6f95cba0 八 dword / 0x6f95cbf0 相邻对象 / Ordinal_590 头 ----
    LINES.append("\n## P1. TeamColorMenu 数据区（E-0163 沿留）")
    o = g.off(0x6F95CBA0 - BASE)
    vals = struct.unpack_from("<8I", g.data, o)
    LINES.append(f"- 0x6f95cba0 八 dword: {list(vals)}")
    o = g.off(0x6F95CBF0 - BASE)
    vals = struct.unpack_from("<8I", g.data, o)
    LINES.append(f"- 0x6f95cbf0 前八 dword: {['0x%x' % v for v in vals]}")
    ex = g.exports()
    LINES.append("\n## P2. 行距常数——TeamColorMenu.fdf 语料侧（归 D 面）")
    # 在语料中查 TeamColorMenu.fdf
    try:
        mpq_path = CORPUS / "war3.mpq"
        # 简化：直接在语料全档上搜行距候选——改在 FDF 抽取段做
    except Exception:
        pass

    # ---- 面 S：粘滞字 +0x1d0/+0x1d8 写方 ----
    LINES.append("\n## S1. CControl 域B 粘滞字 +0x1d0/+0x1d8 写站")
    for off in (0x1D0, 0x1D8):
        needle = struct.pack("<I", off)
        hits3 = []
        cur = 0
        while True:
            i = blob.find(needle, cur)
            if i < 0:
                break
            if i >= 1 and blob[i - 1] in (0x89, 0xC7, 0x83):
                hits3.append(BASE + tv + i)
            cur = i + 1
        LINES.append(f"- +0x{off:x}: {len(hits3)} 站 {['%x' % h for h in hits3[:12]]}")

    # ---- 面 G：16bpp 分支字节（FUN_6f0eb9b0 尾段）----
    LINES.append("\n## G1. FUN_6f0eb9b0 16bpp 支字节（E-0112 沿留展开）")
    rva = 0x6F0EB9B0 - BASE
    o = g.off(rva)
    body = g.data[o : o + 0x90]
    LINES.append("- 头 0x90 字节: " + body.hex(" "))

    OUT.write_text("\n".join(LINES) + "\n", encoding="utf-8")
    ok = sum(1 for c, _ in CHECKS if c)
    print("\n".join(LINES[:28]))
    print(f"\n断言 {ok}/{len(CHECKS)}；摘要 → {OUT}")


if __name__ == "__main__":
    main()
