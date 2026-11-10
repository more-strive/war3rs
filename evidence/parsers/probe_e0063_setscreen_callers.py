#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0063 附：SetScreen(FUN_6f2e6520) 20 调用点汇编面——屏枚举实参提取（零桥）。

Ghidra 伪码丢失 SetScreen 的寄存器实参（thiscall：ECX=CGlueMgr 单例、
屏枚举疑走 EDX/栈）。本探针对 e63a xref 的 20 个调用点逐处线性解码
[site-0x60, site+0x18)，标注 thunk/IAT，提取调用前最后一次
mov edx,imm / push imm / mov eax,imm 与单例取用（call 0x6f2c0920）形态。

基建复用 probe_e0058_storm_ordinals（Pe/iat_names/decode_union）。
输出：evidence/summaries/e0063-callsites.txt（确定性，无时间戳）。
"""

import hashlib
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe                       # noqa: E402
import probe_e0058_storm_ordinals as e58                 # noqa: E402
import probe_e0038_storm_registry as p                   # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
GDLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

SITES = [
    ("FUN_6f029710", 0x6F029715), ("FUN_6f1c2a90", 0x6F1C2BAF),
    ("FUN_6f2848d0", 0x6F284A1B), ("FUN_6f284f90", 0x6F285050),
    ("FUN_6f296850", 0x6F29698B), ("FUN_6f2aed50", 0x6F2AEDA7),
    ("FUN_6f2d0db0", 0x6F2D0FF4), ("FUN_6f2d19e0", 0x6F2D1A85),
    ("FUN_6f2d1d80", 0x6F2D1E25), ("FUN_6f2d1f40", 0x6F2D208D),
    ("FUN_6f2d2140", 0x6F2D220E), ("FUN_6f2d22f0", 0x6F2D23A1),
    ("FUN_6f2d2410", 0x6F2D25CA), ("FUN_6f2d2a80", 0x6F2D2AAB),
    ("FUN_6f2d2ec0", 0x6F2D3009), ("FUN_6f2d30c0", 0x6F2D30D1),
    ("FUN_6f2d30e0", 0x6F2D3185), ("FUN_6f2e2790", 0x6F2E27F9),
    ("FUN_6f2e4170", 0x6F2E41B1), ("FUN_6f391f50", 0x6F391F85),
]
SETSCREEN = 0x6F2E6520
SINGLETON = 0x6F2C0920

OUT = []
FAIL = []
CHECKS = [0]


def check(cond, msg):
    CHECKS[0] += 1
    if not cond:
        FAIL.append(msg)
        OUT.append("  [FAIL] %s" % msg)


def emit(s=""):
    OUT.append(s)


def imm_of(a):
    a = a.strip()
    for pref in ("edx, ", "eax, ", "ecx, ", "push "):
        if a.startswith(pref):
            t = a[len(pref):].strip()
            try:
                return int(t, 0)
            except ValueError:
                return None
    return None


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    g = Pe(CORPUS / "Game.dll")
    sha = hashlib.sha256(g.data).hexdigest()
    emit("# E-0063 附：SetScreen 20 调用点汇编面（零桥）")
    emit("# probe_e0063_setscreen_callers.py v1，确定性重生成，无时间戳。")
    emit("")
    check(sha == GDLL_SHA, "Game.dll sha256 不符")
    GIAT = e58.iat_names(g)
    name, vaddr, span, raddr, rsize = g.sections[0]
    blob = g.data[raddr:raddr + rsize]
    sv = g.image_base + vaddr
    B = g.image_base

    def dec_at(va):
        i = va - sv
        n, m, a = e58.decode_union(blob, i, va)
        return n, m, a

    stats = []
    for fname, site in SITES:
        emit("## %s @ %06x（调用点）" % (fname, site))
        seq = []
        va = site - 0x60
        # 对齐回退：先解码到命中 site 为止（容忍中段截断，只求窗口）
        while va < site + 0x18:
            try:
                n, m, a = dec_at(va)
                seq.append((va, m, a))
                va += n
            except Exception:
                seq.append((va, "??", ""))
                va += 1
        edx_src = None      # (va, 形态, 值或描述)
        ecx_src = None
        singleton_seen = False
        for va, m, a in seq:
            mark = "  ; <-- call SetScreen" if va == site else ""
            if m == "call":
                if a.startswith("0x"):
                    t = int(a, 16)
                    if t == SINGLETON:
                        singleton_seen = True
                        mark += "  ; CGlueMgr 单例"
                elif a.startswith("[0x"):
                    t = int(a[1:-1], 16)
                    if t in GIAT:
                        mark += "  ; IAT→%s" % GIAT[t]
            if va < site:
                if m == "xor" and a.replace(" ", "") == "edx,edx":
                    edx_src = (va, "xor edx,edx", 0)
                elif m == "mov" and a.startswith("edx, "):
                    t = a[5:].strip()
                    try:
                        edx_src = (va, "mov edx," + t, int(t, 0))
                    except ValueError:
                        edx_src = (va, "mov edx," + t, None)
                elif m == "lea" and a.startswith("ecx, [edx+"):
                    # lea ecx,[edx+K] 且 EDX 已知为 0 → 枚举=K（本档主形态）
                    t = a[a.index("+0x"):-1]
                    k = int(t, 16)
                    if edx_src and edx_src[2] == 0 and site - edx_src[0] <= 0x10:
                        ecx_src = (va, a, k)
                elif m == "mov" and a.startswith("ecx, "):
                    t = a[5:].strip()
                    try:
                        ecx_src = (va, a, int(t, 0))
                    except ValueError:
                        ecx_src = (va, a, None)
            emit("  %06x  %-8s %s%s" % (va - B, m, a, mark))
        if singleton_seen:
            emit("  -- 窗口内见单例取用 FUN_6f2c0920")
        if edx_src and site - edx_src[0] <= 0x10:
            emit("  -- EDX（屏枚举）最后写入：%s @%06x = %s" % (
                edx_src[1], edx_src[0] - B,
                hex(edx_src[2]) if edx_src[2] is not None else "（寄存器/内存来源）"))
        else:
            emit("  -- EDX 无近距写入（枚举经更早路径，回读伪码语境）")
        if ecx_src and site - ecx_src[0] <= 0x10:
            emit("  -- ECX（屏枚举）来源：%s = %s" % (
                ecx_src[1], hex(ecx_src[2]) if ecx_src[2] is not None else "（变量）"))
        stats.append((fname, site,
                      ecx_src[2] if (ecx_src and site - ecx_src[0] <= 0x10) else None))
        check(any(va == site for va, _, _ in seq), "%s 窗口未覆盖调用点" % fname)
        emit("")

    emit("## ECX（屏枚举）汇总（调用约定：ECX=枚举，EDX=辅助，this 由体内单例取用）")
    for fname, site, v in stats:
        emit("  %-14s %06x  屏枚举=%s" % (fname, site, hex(v) if v is not None else "（寄存器/内存）"))
    n_imm = sum(1 for _, _, v in stats if v is not None)
    emit("  共 %d/%d 处有立即数装载" % (n_imm, len(stats)))
    check(n_imm >= 5, "立即数装载少于 5 处（预期大半为常量切屏）")
    emit("")
    emit("## 复现")
    emit("  python evidence/parsers/probe_e0063_setscreen_callers.py"
         " > evidence/summaries/e0063-callsites.txt")
    emit("")


if __name__ == "__main__":
    main()
    text = "\n".join(OUT) + "\n"
    if FAIL:
        text += "# FAIL %d 项，断言共 %d 项\n" % (len(FAIL), CHECKS[0])
    else:
        text += "# 断言 %d/%d 全部通过\n" % (CHECKS[0], CHECKS[0])
    sys.stdout.write(text)
    sys.exit(1 if FAIL else 0)
