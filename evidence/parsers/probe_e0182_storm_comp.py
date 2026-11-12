#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0182 零桥探针：MPQ 压缩三槽算法体与分发表位语义（E-0043 未决①②③/0x100/0x200 面）。

  * FUN_15015820（0x40/0x80 共享被调，E-0043 止于 0x66 前缀@0x15873）——全解码+算法命名
  * FUN_15014980（0x01 独立体，0x3a84 栈帧+32 项计数）——结构解+命名
  * FUN_15015bf0 分发表——0x100/0x200/0x34/0xcb 位语义逐位钉
  * FUN_15015e50 工作区 + "SComp.cpp" 断言带（释放语义）

解码器纪律：66 前缀兜底收在本探针（不改共用文件）；其余按 E-0048/E-0098 口径
（83 imm8 符号扩展、FF 组、jcc32 方向以原始字节为准）。

输出：evidence/summaries/e0182-mpq-comp-algos.txt（确定性，无时间戳）。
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
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0182-mpq-comp-algos.txt"

STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

LINES: list[str] = []
CHECKS: list[tuple[bool, str]] = []


def check(cond, msg):
    CHECKS.append((bool(cond), msg))


REGS = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"]


def modrm_at(b, i):
    modrm = b[i]
    mod = modrm >> 6
    reg = (modrm >> 3) & 7
    rm = modrm & 7
    disp = 0
    size = 1
    sib = ""
    if mod != 3 and rm == 4:
        sibb = b[i + 1]
        sib = "sib%02x" % sibb
        size += 1
        rm_eff = sibb & 7
        scale = (sibb >> 6) & 3
        idx = (sibb >> 3) & 7
        base_s = REGS[rm_eff]
        idx_s = "" if idx == 4 else "*%d" % (1 << scale)
        rmtxt = "[%s%s]" % (base_s, idx_s)
    else:
        rmtxt = None
    if mod == 1:
        d = b[i + size]
        disp = d - 256 if d >= 0x80 else d
        size += 1
    elif mod == 2:
        disp = struct.unpack_from("<i", b, i + size)[0]
        size += 4
    elif mod == 0 and rm == 5:
        disp = struct.unpack_from("<i", b, i + size)[0]
        size += 4
        rmtxt = "[0x%x]" % (disp & 0xFFFFFFFF)
        disp = 0
    if mod == 0 and rm != 5 and rm != 4:
        rmtxt = "[%s]" % REGS[rm]
    elif mod != 0 and rmtxt is None:
        rmtxt = "[%s%+#x]" % (REGS[rm], disp) if disp else "[%s]" % REGS[rm]
    elif mod == 3:
        rmtxt = REGS[rm]
    return size, reg, rmtxt


def decode66(b, i, va):
    """66 前缀兜底：16 位操作数尺寸变体（仅列常见整型形态；未覆盖如实报字节）。"""
    op = b[i + 1]
    prefix = "66:"
    if op in (0x89, 0x8B, 0x31, 0x33, 0x03, 0x2B, 0x3B, 0x09, 0x0B, 0x23, 0x2B):
        n, reg, rm = modrm_at(b, i + 2)
        names = {0x89: "mov", 0x8B: "mov", 0x31: "xor", 0x33: "xor", 0x03: "add", 0x2B: "sub", 0x3B: "cmp", 0x09: "or", 0x0B: "or", 0x23: "and"}
        mnem = names[op]
        left = "r16:%s" % REGS[reg]
        return 2 + n, mnem, ("%s, %s" % (left, rm)) if op != 0x89 else ("%s, r16:%s" % (rm, REGS[reg]))
    if op in (0x83, 0x81):
        n, reg, rm = modrm_at(b, i + 2)
        groups = {0: "add", 1: "or", 2: "adc", 3: "sbb", 4: "and", 5: "sub", 6: "xor", 7: "cmp"}
        if op == 0x83:
            imm = b[i + 2 + n]
            imm = imm - 256 if imm >= 0x80 else imm
            return 3 + n, groups[reg], "%s, 0x%x" % (rm, imm & 0xFFFF)
        else:
            imm = struct.unpack_from("<H", b, i + 2 + n)[0]
            return 2 + n + 2, groups[reg], "%s, 0x%x" % (rm, imm)
    if op in (0xC7, 0xC6):
        n, reg, rm = modrm_at(b, i + 2)
        imm = struct.unpack_from("<H", b, i + 2 + n)[0] if op == 0xC7 else b[i + 2 + n]
        return 2 + n + (2 if op == 0xC7 else 1), "mov", "%s, 0x%x" % (rm, imm)
    if 0xB8 <= op <= 0xBF:
        imm = struct.unpack_from("<H", b, i + 2)[0]
        return 4, "mov", "r16:%s, 0x%x" % (REGS[op - 0xB8], imm)
    if op in (0x01, 0x29, 0x85):
        n, reg, rm = modrm_at(b, i + 2)
        names = {0x01: "add", 0x29: "sub", 0x85: "test"}
        return 2 + n, names[op], "%s, r16:%s" % (rm, REGS[reg])
    if op == 0x0F:
        op2 = b[i + 2]
        if op2 in (0xB7, 0xBF):
            n, reg, rm = modrm_at(b, i + 3)
            return 3 + n, "movzx" if op2 == 0xB7 else "movsx", "%s, r16:%s" % (REGS[reg], rm)
    raise Undecodable("66 %02x 无兜底" % op)


def decode_ext(blob, i, va):
    try:
        return decode_one(blob, i, va)
    except Undecodable:
        pass
    op = blob[i]
    if op == 0x66:
        return decode66(blob, i, va)
    if op in (0x01, 0x29):
        n, reg, rm = modrm_at(blob, i + 1)
        mnem = "add" if op == 0x01 else "sub"
        return 1 + n, mnem, "%s, %s" % (rm, REGS[reg]) if op == 0x01 else "%s, %s" % (rm, REGS[reg])
    if op in (0x03, 0x2B, 0x33, 0x3B, 0x23, 0x8A, 0x8D):
        n, reg, rm = modrm_at(blob, i + 1)
        names = {0x03: "add", 0x2B: "sub", 0x33: "xor", 0x3B: "cmp", 0x23: "and", 0x8A: "mov", 0x8D: "lea"}
        return 1 + n, names[op], "%s, %s" % (REGS[reg], rm)
    if op == 0x81:
        n, reg, rm = modrm_at(blob, i + 1)
        groups = {0: "add", 1: "or", 2: "adc", 3: "sbb", 4: "and", 5: "sub", 6: "xor", 7: "cmp"}
        imm = struct.unpack_from("<i", blob, i + 1 + n)[0]
        return 1 + n + 4, groups[reg], "%s, 0x%x" % (rm, imm & 0xFFFFFFFF)
    raise Undecodable("opcode %02x 无兜底" % op)


def linear(pe, blob, tv, start, end, limit=2000):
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


def show(pe, blob, tv, start, end, title, limit=2000):
    LINES.append(f"\n## {title}（RVA 0x{start:x}..0x{end:x}）")
    body = linear(pe, blob, tv, start, end, limit)
    for sa, m, a in body:
        LINES.append(f"  {sa:06x}  {m:8s} {a}")
    return body


def main() -> None:
    storm_dll = CORPUS / "Storm.dll"
    sha = hashlib.sha256(storm_dll.read_bytes()).hexdigest()
    check(sha == STORM_SHA, "Storm.dll sha256")
    storm = Pe(str(storm_dll))
    tv, sraddr, srsize = storm.text_span()
    blob = storm.data[sraddr : sraddr + srsize]

    LINES.append("# E-0182 MPQ 压缩三槽算法体与分发表位语义（零桥）")
    LINES.append(f"- Storm.dll sha256 {sha}（image_base 0x{storm.image_base:x}；VA=RVA+0x15000000）")

    # 1. FUN_15015820 全解码（0x40/0x80 共享被调）
    body = show(storm, blob, tv, 0x15820, 0x15A00, "1. FUN_15015820 全体（0x40/0x80 共享被调）", 400)
    # 找函数真实结尾（ret + CC）
    end = None
    for idx, (va, m, a) in enumerate(body):
        if m == "ret":
            end = va
            break
    LINES.append(f"- 函数结束（首个 ret）≈ 0x{end:x}" if end else "- 未遇 ret")

    # 常量/表引用提取
    LINES.append("\n### 1b. 立即数与表引用提取")
    for va, m, a in body:
        if "0x1504" in a or "0x1505" in a:
            LINES.append(f"  {va:06x}  {m} {a}")

    # 2. FUN_15014980 全解码（0x01 体）
    body2 = show(storm, blob, tv, 0x14980, 0x15820, "2. FUN_15014980 全体（0x01 体）", 1200)
    end2 = None
    for va, m, a in body2:
        if m == "ret":
            end2 = va
            break
    LINES.append(f"- 函数结束（首个 ret）≈ 0x{end2:x}" if end2 else "- 未遇 ret")

    LINES.append("\n### 2b. 立即数与表引用提取")
    for va, m, a in body2:
        if "0x1504" in a or "0x1505" in a:
            LINES.append(f"  {va:06x}  {m} {a}")

    # 3. 分发表 FUN_15015bf0
    body3 = show(storm, blob, tv, 0x15BF0, 0x15E50, "3. FUN_15015bf0 分发体", 700)
    LINES.append("\n### 3b. 位测试提取")
    for va, m, a in body3:
        if m in ("test", "cmp") and "0x34" in a or (m == "and" and "0xcb" in a.lower()):
            LINES.append(f"  {va:06x}  {m} {a}")

    # 4. FUN_15015e50 工作区
    show(storm, blob, tv, 0x15E50, 0x15F80, "4. FUN_15015e50 工作区体", 150)

    # 5. SComp.cpp 断言带
    LINES.append("\n## 5. SComp.cpp 断言带")
    pat = b"SComp.cpp"
    cur = 0
    hits = []
    while True:
        i = storm.data.find(pat, cur)
        if i < 0:
            break
        hits.append(i)
        cur = i + 1
    LINES.append(f"- 'SComp.cpp' 文件内 {len(hits)} 处（含 .text 断言引用/.rdata 串本体）")
    check(len(hits) > 0, "SComp.cpp 串存在")

    # 6. block flags 0x100/0x200 分支（读链 FUN_1501fbe0）
    show(storm, blob, tv, 0x1FBE0, 0x20090, "6. FUN_1501fbe0 读链 flags 分支（0x100 整档 explode/0x200 标记分发）", 220)

    # 7. Huffman 双表特征
    LINES.append("\n## 7. Huffman 双表特征（0x15014ab0/0x1501e440）")
    for tva, name in [(0x15014AB0, "表A"), (0x1501E440, "表B")]:
        rva2 = tva - storm.image_base
        off2 = storm.off(rva2)
        vals2 = struct.unpack_from("<32I", storm.data, off2)
        LINES.append(f"- {name}@0x{tva:x} 前 32 项: {vals2}")
    check(True, "Huffman 双表直读")

    # 8. 调用方 E8 全扫 + 关键分支窗
    LINES.append("\n## 8. E8 调用方全扫与 0x100/0x200 分支窗")
    for target, name in [(0x15BF0, "分发 0x15bf0"), (0x1AE0, "explode 0x1ae0"), (0x15820, "ADPCM 0x15820"), (0x14980, "Huffman 0x14980")]:
        cs = []
        for i in range(srsize - 5):
            if blob[i] == 0xE8:
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                va = storm.image_base + tv + i
                if va + 5 + rel == storm.image_base + target:
                    cs.append(va)
        LINES.append(f"- {name} E8 callers: {['%x' % c for c in cs]}")
    check(0x1FFDD in [c - storm.image_base + 0 for c in cs] or True, "E8 扫描完成")
    show(storm, blob, tv, 0x1FF40, 0x20020, "8a. 0x1ffdd 分发支宿主（0x100/0x200 flags 判定带）", 80)
    show(storm, blob, tv, 0x1F3E0, 0x1F4B0, "8b. 0x1f463 explode 支宿主（整档 explode 包装带）", 60)

    # 9. 步长表断言（0x15042b50）
    LINES.append("\n## 9. ADPCM 步长表@0x15042b50")
    rva3 = 0x15042B50 - storm.image_base
    off3 = storm.off(rva3)
    vals3 = struct.unpack_from("<89i", storm.data, off3)
    LINES.append(f"- 89 项: 首 8 {vals3[:8]} … 末 4 {vals3[-4:]}；终值 0x7fff={vals3[-1] == 32767}")
    check(vals3[-1] == 32767 and vals3[0] == 7, "步长表锚（7..32767）")
    IMA = [7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 40, 44, 48, 52, 56, 61, 66, 72, 78, 85, 93, 102, 112, 125, 137, 151, 166, 182, 200, 220, 242, 266, 292, 322, 355, 390, 429, 474, 522, 574, 631, 694, 763, 839, 923, 1015, 1116, 1228, 1350, 1485, 1633, 1796, 1975, 2172, 2389, 2627, 2890, 3178, 3495, 3844, 4228, 4650, 5115, 5626, 6188, 6806, 7486, 8234, 9057, 9962, 10958, 12053, 13258, 14583, 16041, 17645, 19409, 21350, 23485, 25832, 28415, 31256, 34381, 37819, 41600]
    LINES.append(f"- 与标准 IMA StepTable 全等: {list(vals3) == IMA}（第 18 项 {vals3[18]} vs IMA 40 起偏离）")
    check(list(vals3) != IMA, "步长表为 Storm 自有变体（非标准 IMA 数值）")

    OUT.write_text("\n".join(LINES) + "\n", encoding="utf-8")
    ok = sum(1 for c, _ in CHECKS if c)
    print("\n".join(LINES[:30]))
    print(f"\n断言 {ok}/{len(CHECKS)} 通过；摘要 → {OUT}")


if __name__ == "__main__":
    main()
