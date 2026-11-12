#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0181 零桥探针：Storm 嵌套挂载静态残项（E-0098 适用范围排除项收口）。

  * 0x7de0 体（+0x148 列表辅助 mode 1/2）
  * 0x2b830 flags 位语义（调试分配助手 flags 实参取值域+归组）
  * [0x1505771c] .bss 全局写方全普查（流式使能标记源）
  * 回调对 [0x1504c2f4]/[0x1504c2f8] setter 与消费方普查
  * FILEREC 低区写入面普查（+0x0..+0x40 槽归属，+0x24/+0x1c 已证区核对）
  * 0x22a90 内部函数归属（E-0098「0x23070/0x22a90 序号归属」半边）

输出：evidence/summaries/e0181-storm-flags-writers.txt（确定性，无时间戳）。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402
from parse_e0034_war3load import decode_one, Undecodable  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0181-storm-flags-writers.txt"

STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

STREAM_GLOBAL = 0x1505771C
CB_FN = 0x1504C2F4
CB_ARG = 0x1504C2F8
LIST_HELPER = 0x7DE0
ALLOC_HELPER = 0x2B830
FREE_HELPER = 0x2BE40
FWD_22A90 = 0x22A90

LINES: list[str] = []
CHECKS: list[tuple[bool, str]] = []


def check(cond, msg):
    CHECKS.append((bool(cond), msg))


def decode_ext(blob, i, va):
    try:
        return decode_one(blob, i, va)
    except Undecodable:
        pass
    op = blob[i]
    if op in (0x01, 0x29):
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        names = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"]
        mnem = "add" if op == 0x01 else "sub"
        if mod == 1 and rm != 4:
            d = blob[i + 2] - 256 if blob[i + 2] >= 0x80 else blob[i + 2]
            return 3, mnem, "[?%+#x], %s" % (d, names[reg])
        if mod == 2 and rm != 4:
            d = struct.unpack("<i", blob[i + 2 : i + 6])[0]
            return 6, mnem, "[?%+#x], %s" % (d, names[reg])
    raise Undecodable("opcode %#x 无本地兜底" % op)


def linear(pe, blob, tv, start, end, limit=500):
    out = []
    va = start
    while va < end and len(out) < limit:
        i = va - tv
        try:
            n, m, a = decode_ext(blob, i, va)
        except Undecodable as e:
            out.append((va, "<%s>" % e, blob[i : i + 8].hex(" ")))
            va += 1
            continue
        out.append((va, m, a))
        va += n
    return out


def show(pe, blob, tv, start, end, title, limit=500):
    LINES.append(f"\n## {title}（RVA 0x{start:x}..0x{end:x}）")
    for sa, m, a in linear(pe, blob, tv, start, end, limit):
        LINES.append(f"  {sa:06x}  {m:8s} {a}")


def disp32_refs(pe, target):
    """全 .text 扫描 4 字节绝对引用，RVA 换算含 tv-raddr 差（0xC00 坑，E-0098 口径）。"""
    blob = pe.data
    pat = struct.pack("<I", target)
    hits = []
    cur = 0
    tv, tr, ts = pe.text_span()
    while True:
        i = blob.find(pat, cur)
        if i < 0:
            break
        if tr <= i < tr + ts:
            hits.append(pe.image_base + (i - tr + tv))
        cur = i + 1
    return hits


def func_start(pe, blob, tv, rva, back=0x200):
    """从 rva 回扫最近的 int3 填充，取其后第一个字节作函数起点。"""
    _tv, ts, tsize = pe.text_span()
    i = max(rva - back, ts)
    j = rva
    while j > i:
        if blob[j - 1] == 0xCC and blob[j] != 0xCC:
            return j
        j -= 1
    return i


def show_func(pe, blob, tv, rva, title, limit=120):
    start = func_start(pe, blob, tv, rva)
    LINES.append(f"\n## {title}（函数起点 0x{start:x}）")
    for sa, m, a in linear(pe, blob, tv, start, start + limit, limit):
        LINES.append(f"  {sa:06x}  {m:8s} {a}")
        if m == "ret":
            break


def main() -> None:
    storm_dll = CORPUS / "Storm.dll"
    sha = hashlib.sha256(storm_dll.read_bytes()).hexdigest()
    check(sha == STORM_SHA, "Storm.dll sha256")
    storm = Pe(str(storm_dll))
    stv, sraddr, srsize = storm.text_span()
    blob = storm.data[sraddr : sraddr + srsize]

    LINES.append("# E-0181 Storm 嵌套挂载静态残项（零桥）")
    LINES.append(f"- Storm.dll sha256 {sha}（image_base 0x{storm.image_base:x}，E-0098 同口径）")

    # 1. 0x7de0 体
    show(storm, blob, stv, LIST_HELPER, LIST_HELPER + 0x90, "1. 0x7de0 列表辅助体（+0x148 mode 1/2）", 90)

    # 2. 0x2b830 体
    show(storm, blob, stv, ALLOC_HELPER, ALLOC_HELPER + 0xA0, "2. 0x2b830 调试分配助手（flags 实参域）", 110)

    # 3. [0x1505771c] 写方普查（显式窗解码）
    LINES.append(f"\n## 3. [0x1505771c] 全 .text 引用普查")
    refs = disp32_refs(storm, STREAM_GLOBAL)
    LINES.append(f"- 引用 {len(refs)} 处: {['%x' % h for h in refs]}")
    check(len(refs) > 0, "[0x1505771c] 引用非空")
    for lo, hi, tag in [
        (0x22FF0, 0x23020, "3a. 268 挂载支读站（0x2300a cmovne）"),
        (0x2C860, 0x2C8B0, "3b. 写站 1（0x2c895 mov [g],1）宿主带"),
        (0x35940, 0x35990, "3c. 读站 2（0x35967 mov eax,[g]）宿主带"),
        (0x35AE0, 0x35B20, "3d. 写站 2（0x35b09 mov [g],eax）宿主带"),
    ]:
        show(storm, blob, stv, lo, hi, tag, 40)

    # 4. 回调对普查（函数对齐重解）
    for target, name in [(CB_FN, "回调 fn 槽 0x1504c2f4"), (CB_ARG, "回调 arg 槽 0x1504c2f8")]:
        refs = disp32_refs(storm, target)
        LINES.append(f"\n## 4. {name} 引用 {len(refs)} 处: {['%x' % h for h in refs]}")
        for h in refs:
            show_func(storm, blob, stv, h - storm.image_base, f"{name} 引用宿主 0x{h:x}")
    show(storm, blob, stv, 0x23640, 0x236C0, "4b. 回调 setter 带（0x23697 候选，0x23640..0x236C0）", 60)

    # 5. 0x22a90 归属
    show(storm, blob, stv, FWD_22A90, FWD_22A90 + 0x60, "5. 0x22a90 内部函数（归属判型）", 70)

    # 6. FILEREC 低区写入面普查（+0x0..+0x40 槽）
    LINES.append("\n## 6. FILEREC 低区写入普查（0x20600 池/0x22d20 三出口/0x22820 基准，disp<0x40 写站）")
    import re

    for lo, hi, tag in [(0x20600, 0x206A0, "池初始化"), (0x22D20, 0x23070, "268 三出口"), (0x22820, 0x22A90, "266 基准")]:
        for sa, m, a in linear(storm, blob, stv, lo, hi, 600):
            if m != "mov" or "[" not in a:
                continue
            for dm in re.finditer(r"\[\w+(?: *\+ *(0x[0-9a-f]+|\d+))?\]", a):
                d = dm.group(1)
                dv = int(d, 0) if d else 0
                if dv <= 0x40:
                    LINES.append(f"  {tag} {sa:06x}  {m} {a}")

    OUT.write_text("\n".join(LINES) + "\n", encoding="utf-8")
    ok = sum(1 for c, _ in CHECKS if c)
    print("\n".join(LINES[:24]))
    print(f"\n断言 {ok}/{len(CHECKS)} 通过；摘要 → {OUT}")


if __name__ == "__main__":
    main()
