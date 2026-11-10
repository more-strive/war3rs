#!/usr/bin/env python3
"""E-0034：War3.exe 启动器 → Game.dll 动态装载链的本地取证（零桥）。

做法：解析 War3.exe 的 PE 导入表，定位 KERNEL32 的 LoadLibraryA/GetProcAddress/
FreeLibrary 与 USER32 的 MessageBoxA 的 IAT 槽；扫 .text 取槽引用点；再对装载桩
函数做长度精确的线性解码（自带最小 x86 子集解码器，遇未覆盖字节即报错，不猜）。

输出：evidence/summaries/e0034-war3-loadgame.txt（确定性，无时间戳）。
"""

import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402

CORPUS = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0034-war3-loadgame.txt"

INTENTIONAL_STRINGS = ("Game.dll", "GameMain", "Couldn't open Game.dll.",
                       "Game.dll is corrupt.")

REGS = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"]
BYTE_REGS = ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"]


def modrm_parts(b, i):
    """返回 (字节数, mod, reg, rm, disp)。disp 仅 mod!=3 有效。"""
    m = b[i]
    mod, reg, rm = m >> 6, (m >> 3) & 7, m & 7
    n, disp = 1, None
    if mod != 3:
        if rm == 4:
            sib = b[i + n]
            n += 1
            base = sib & 7
            if mod == 0 and base == 5:
                disp = struct.unpack_from("<i", b, i + n)[0]
                n += 4
        if mod == 0 and rm == 5:
            disp = struct.unpack_from("<i", b, i + n)[0]
            n += 4
        elif mod == 1:
            disp = struct.unpack_from("<b", b, i + n)[0]
            n += 1
        elif mod == 2:
            disp = struct.unpack_from("<i", b, i + n)[0]
            n += 4
    return n, mod, reg, rm, disp


def modrm_len(b, i):
    n, mod, reg, rm, _disp = modrm_parts(b, i)
    return n, mod, rm, reg


class Undecodable(Exception):
    pass


def render_mem(mod, rm, disp, sib=None):
    if rm == 4 and sib is not None:
        scale = 1 << (sib >> 6)
        index = (sib >> 3) & 7
        base = sib & 7
        parts = []
        if mod == 0 and base == 5:
            if index != 4:
                parts.append(REGS[index] + ("*%d" % scale if scale != 1 else ""))
            parts.append("0x%x" % (disp & 0xFFFFFFFF))
        else:
            parts.append(REGS[base])
            if index != 4:
                parts.append(REGS[index] + ("*%d" % scale if scale != 1 else ""))
            if disp:
                parts.append(("0x%x" % disp) if disp > 0 else ("-0x%x" % -disp))
        return "[%s]" % ("+".join(parts))
    if mod == 0 and rm == 5:
        return "[0x%x]" % (disp & 0xFFFFFFFF)
    if rm == 4:
        return "[esp%+d]" % disp if disp else "[esp]"
    base = REGS[rm]
    if not disp:
        return "[%s]" % base
    if disp < 0:
        return "[%s-0x%x]" % (base, -disp)
    return "[%s+0x%x]" % (base, disp)


def decode_one(b, i, va):
    """返回 (长度, 助记符, 说明)。未覆盖的字节形态抛 Undecodable。"""
    op = b[i]
    # push/pop r32
    if 0x50 <= op <= 0x57:
        return 1, "push", REGS[op - 0x50]
    if 0x58 <= op <= 0x5F:
        return 1, "pop", REGS[op - 0x58]
    if op == 0x68:
        return 5, "push", "0x%x" % struct.unpack_from("<I", b, i + 1)[0]
    if op == 0x6A:
        imm = b[i + 1]
        return 2, "push", ("0x%x" % imm) if imm < 0x80 else "-0x%x" % (256 - imm)
    if op in (0x69, 0x6B):
        n, mod, rm, reg = modrm_len(b, i + 1)
        _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 1)
        operand = REGS[rm] if mod == 3 else render_mem(
            mod2, rm2, disp2, b[i + 2] if mod2 != 3 and rm2 == 4 else None)
        if op == 0x6B:
            imm = b[i + 1 + n]
            return 2 + n, "imul", "%s, %s, 0x%x" % (REGS[reg], operand, imm)
        imm = struct.unpack_from("<I", b, i + 1 + n)[0]
        return 5 + n, "imul", "%s, %s, 0x%x" % (REGS[reg], operand, imm)
    if op == 0xE8:
        rel = struct.unpack_from("<i", b, i + 1)[0]
        return 5, "call", "0x%x" % (va + 5 + rel)
    if op == 0xE9:
        rel = struct.unpack_from("<i", b, i + 1)[0]
        return 5, "jmp", "0x%x" % (va + 5 + rel)
    if op == 0xEB:
        rel = struct.unpack_from("<b", b, i + 1)[0]
        return 2, "jmp", "0x%x" % (va + 2 + rel)
    if 0x70 <= op <= 0x7F:
        rel = struct.unpack_from("<b", b, i + 1)[0]
        names = ["o", "no", "b", "ae", "e", "ne", "be", "a",
                 "s", "ns", "p", "np", "l", "ge", "le", "g"]
        return 2, "j" + names[op - 0x70], "0x%x" % (va + 2 + rel)
    if op == 0xFF:
        n, mod, rm, reg = modrm_len(b, i + 1)
        total = 1 + n
        _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 1)
        target = REGS[rm] if mod == 3 else render_mem(
            mod2, rm2, disp2, b[i + 2] if mod2 != 3 and rm2 == 4 else None)
        if reg == 0:
            return total, "inc", target
        if reg == 1:
            return total, "dec", target
        if reg == 2:
            return total, "call", target
        if reg == 4:
            return total, "jmp", target
        if reg == 6:
            return total, "push", target
        raise Undecodable("FF /%d 未覆盖" % reg)
    if op == 0x8F:
        n, mod, rm, reg = modrm_len(b, i + 1)
        _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 1)
        operand = REGS[rm] if mod == 3 else render_mem(
            mod2, rm2, disp2, b[i + 2] if mod2 != 3 and rm2 == 4 else None)
        return 1 + n, "pop", operand
    if op == 0xC9:
        return 1, "leave", ""
    if 0x40 <= op <= 0x4F:
        return 1, ("inc" if op < 0x48 else "dec"), REGS[op & 7]
    if op in (0x05, 0x0D, 0x15, 0x1D, 0x25, 0x2D, 0x35, 0x3D):
        imm = struct.unpack_from("<I", b, i + 1)[0]
        mnem = {0x05: "add", 0x0D: "or", 0x15: "adc", 0x1D: "sbb",
                0x25: "and", 0x2D: "sub", 0x35: "xor", 0x3D: "cmp"}[op]
        return 5, mnem, "eax, 0x%x" % imm
    if op == 0xF6:
        n, mod, rm, reg = modrm_len(b, i + 1)
        _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 1)
        operand = BYTE_REGS[rm] if mod == 3 else render_mem(
            mod2, rm2, disp2, b[i + 2] if mod2 != 3 and rm2 == 4 else None)
        if reg == 0:
            imm = b[i + 1 + n]
            return 1 + n + 1, "test", "%s, 0x%x" % (operand, imm)
        if reg == 2:
            return 1 + n, "not", operand
        if reg == 3:
            return 1 + n, "neg", operand
        raise Undecodable("F6 /%d 未覆盖" % reg)
    if op == 0xFE:
        n, mod, rm, reg = modrm_len(b, i + 1)
        mnem = {0: "inc", 1: "dec"}.get(reg)
        if mnem is None:
            raise Undecodable("FE /%d" % reg)
        _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 1)
        operand = REGS[rm] if mod == 3 else render_mem(mod2, rm2, disp2, b[i + 2] if mod2 != 3 and rm2 == 4 else None)
        return 1 + n, mnem, operand
    if op in (0xC0, 0xC1, 0xD0, 0xD1, 0xD2, 0xD3):
        n, mod, rm, reg = modrm_len(b, i + 1)
        shift = ["rol", "ror", "rcl", "rcr", "shl", "shr", "shl", "sar"][reg]
        _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 1)
        dst = REGS[rm] if mod == 3 else render_mem(mod2, rm2, disp2, b[i + 2] if mod2 != 3 and rm2 == 4 else None)
        extra = 1 if op in (0xC0, 0xC1) else 0
        count = "0x%x" % b[i + 1 + n] if extra else (
            "1" if op in (0xD0, 0xD1) else "cl")
        return 1 + n + extra, shift, "%s, %s" % (dst, count)
    if op in (0x3B, 0x39):
        n, mod, rm, reg = modrm_len(b, i + 1)
        _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 1)
        operand = REGS[rm] if mod == 3 else render_mem(mod2, rm2, disp2, b[i + 2] if mod2 != 3 and rm2 == 4 else None)
        left, right = (REGS[reg], operand) if op == 0x3B else (operand, REGS[reg])
        return 1 + n, "cmp", "%s, %s" % (left, right)
    if op == 0x1B:
        n, mod, rm, reg = modrm_len(b, i + 1)
        _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 1)
        operand = REGS[rm] if mod == 3 else render_mem(mod2, rm2, disp2, b[i + 2] if mod2 != 3 and rm2 == 4 else None)
        return 1 + n, "sbb", "%s, %s" % (REGS[reg], operand)
    if op == 0xF7:
        n, mod, rm, reg = modrm_len(b, i + 1)
        _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 1)
        operand = REGS[rm] if mod == 3 else render_mem(
            mod2, rm2, disp2, b[i + 2] if mod2 != 3 and rm2 == 4 else None)
        if reg == 0:
            imm = struct.unpack_from("<I", b, i + 1 + n)[0]
            return 1 + n + 4, "test", "%s, 0x%x" % (operand, imm)
        if reg == 2:
            return 1 + n, "not", operand
        if reg == 3:
            return 1 + n, "neg", operand
        if reg in (4, 5, 6, 7):
            return 1 + n, {4: "mul", 5: "imul", 6: "div", 7: "idiv"}[reg], operand
        raise Undecodable("F7 /%d 未覆盖" % reg)
    if op in (0x80, 0x83):
        n, mod, rm, reg = modrm_len(b, i + 1)
        _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 1)
        imm = b[i + 1 + n]
        mnem = {0: "add", 1: "or", 4: "and", 5: "sub", 6: "xor", 7: "cmp"}.get(reg)
        if mnem is None:
            raise Undecodable("%02x /%d" % (op, reg))
        dst = REGS[rm] if mod == 3 else render_mem(mod2, rm2, disp2, b[i + 2] if mod2 != 3 and rm2 == 4 else None)
        if op == 0x80:
            dst = ("%s, 0x%x" % (REGS[rm], imm)) if mod == 3 else \
                  ("byte %s, 0x%x" % (dst, imm))
        else:
            dst = "%s, 0x%x" % (dst, imm)
        return 1 + n + 1, mnem, dst
    if op == 0x81:
        n, mod, rm, reg = modrm_len(b, i + 1)
        imm = struct.unpack_from("<I", b, i + 1 + n)[0]
        mnem = {0: "add", 5: "sub", 7: "cmp"}.get(reg)
        if mnem is None:
            raise Undecodable("81 /%d" % reg)
        return 1 + n + 4, mnem, "imm32 0x%x" % imm
    if op in (0xC7, 0xC6):
        n, mod, rm, reg = modrm_len(b, i + 1)
        if reg != 0:
            raise Undecodable("%02x /%d" % (op, reg))
        sz = 4 if op == 0xC7 else 1
        imm = struct.unpack_from("<I", b, i + 1 + n)[0] & (0xFFFFFFFF if sz == 4 else 0xFF)
        _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 1)
        dst = REGS[rm] if mod == 3 else render_mem(mod2, rm2, disp2, b[i + 2] if mod2 != 3 and rm2 == 4 else None)
        return 1 + n + sz, "mov", "%s, 0x%x" % (dst, imm)
    if op == 0x8D:
        n, mod, rm, reg = modrm_len(b, i + 1)
        _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 1)
        return 1 + n, "lea", "%s, %s" % (REGS[reg], render_mem(mod2, rm2, disp2, b[i + 2] if mod2 != 3 and rm2 == 4 else None))
    if op in (0x8B, 0x89, 0x85, 0x84, 0x3B, 0x2B, 0x03, 0x23, 0x33, 0x88, 0x8A, 0x31):
        n, mod, rm, reg = modrm_len(b, i + 1)
        _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 1)
        mnem = {0x8B: "mov", 0x89: "mov", 0x85: "test", 0x84: "test",
                0x3B: "cmp", 0x2B: "sub", 0x03: "add", 0x23: "and", 0x33: "xor",
                0x31: "xor", 0x88: "mov", 0x8A: "mov"}[op]
        operand = REGS[rm] if mod == 3 else render_mem(mod2, rm2, disp2, b[i + 2] if mod2 != 3 and rm2 == 4 else None)
        if op in (0x89, 0x88):
            return 1 + n, mnem, "%s, %s" % (operand, REGS[reg])
        return 1 + n, mnem, "%s, %s" % (REGS[reg], operand)
    if 0xB0 <= op <= 0xB7:
        byte_regs = ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"]
        return 2, "mov", "%s, 0x%x" % (byte_regs[op - 0xB0], b[i + 1])
    if 0xB8 <= op <= 0xBF:
        imm = struct.unpack_from("<I", b, i + 1)[0]
        return 5, "mov", "%s, 0x%x" % (REGS[op - 0xB8], imm)
    if op in (0xA1, 0xA3):
        va2 = struct.unpack_from("<I", b, i + 1)[0]
        return 5, "mov", ("eax, [0x%x]" if op == 0xA1 else "[0x%x], eax") % va2
    if op == 0xA8:
        return 2, "test", "al, 0x%x" % b[i + 1]
    if op == 0xA9:
        return 5, "test", "eax, 0x%x" % struct.unpack_from("<I", b, i + 1)[0]
    if op == 0xF3 and b[i + 1] == 0x0F and b[i + 2] in (0x6F, 0x7F):
        n, mod, rm, reg = modrm_len(b, i + 3)
        _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 3)
        mem = render_mem(mod2, rm2, disp2, b[i + 5] if mod2 != 3 and rm2 == 4 else None)
        if b[i + 2] == 0x6F:
            return 3 + n, "movdqu", "xmm%d, %s" % (reg, mem)
        return 3 + n, "movdqu", "%s, xmm%d" % (mem, reg)
    if op == 0xC3:
        return 1, "ret", ""
    if op == 0xC2:
        return 3, "ret", "0x%x" % struct.unpack_from("<H", b, i + 1)[0]
    if op == 0x90:
        return 1, "nop", ""
    if op == 0xCC:
        return 1, "int3", ""
    if op == 0x0F:
        op2 = b[i + 1]
        if 0x80 <= op2 <= 0x8F:
            rel = struct.unpack_from("<i", b, i + 2)[0]
            return 6, "jcc32", "0x%x" % (va + 6 + rel)
        if 0x90 <= op2 <= 0x9F:
            n, mod, rm, reg = modrm_len(b, i + 2)
            names = ["o", "no", "b", "ae", "e", "ne", "be", "a",
                     "s", "ns", "p", "np", "l", "ge", "le", "g"]
            _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 2)
            dst = REGS[rm] if mod == 3 else render_mem(
                mod2, rm2, disp2, b[i + 3] if mod2 != 3 and rm2 == 4 else None)
            return 2 + n, "set" + names[op2 - 0x90], dst
        if 0x40 <= op2 <= 0x4F:
            n, mod, rm, reg = modrm_len(b, i + 2)
            names = ["o", "no", "b", "ae", "e", "ne", "be", "a",
                     "s", "ns", "p", "np", "l", "ge", "le", "g"]
            _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 2)
            src = REGS[rm] if mod == 3 else render_mem(
                mod2, rm2, disp2, b[i + 3] if mod2 != 3 and rm2 == 4 else None)
            return 2 + n, "cmov" + names[op2 - 0x40], "%s, %s" % (REGS[reg], src)
        if op2 == 0x1F:
            n, mod, rm, reg = modrm_len(b, i + 2)
            return 2 + n, "nop", ""
        if op2 in (0xB6, 0xB7, 0xBE, 0xBF):
            n, mod, rm, reg = modrm_len(b, i + 2)
            _n, mod2, reg2, rm2, disp2 = modrm_parts(b, i + 2)
            src = REGS[rm] if mod == 3 else render_mem(
                mod2, rm2, disp2, b[i + 3] if mod2 != 3 and rm2 == 4 else None)
            kind = "movzx" if op2 in (0xB6, 0xB7) else "movsx"
            width = "byte" if op2 in (0xB6, 0xBE) else "word"
            return 2 + n, kind, "%s, %s %s" % (REGS[reg], width, src)
        raise Undecodable("0F %02x" % op2)
    raise Undecodable("opcode %02x" % op)


def decode_function(blob, base_rva, start_rva, limit=0x400):
    """线性解码直到首个 ret；返回 (指令列表, 结束 rva)。"""
    out = []
    i = start_rva - base_rva
    while True:
        va = base_rva + i
        n, mnem, args = decode_one(blob, i, va)
        out.append((va, blob[i:i + n].hex(" "), mnem, args))
        i += n
        if mnem == "ret":
            return out, base_rva + i
        if i > len(blob) or len(out) > limit:
            raise Undecodable("解码未在 %d 条内闭合" % limit)


def decode_linear(blob, base_rva, start_rva, stop_va=None, limit=0x800):
    """线性解码多出口函数体：遇 ret 且下一字节为 0xCC 填充即停，或到达 stop_va 即停。"""
    out = []
    i = start_rva - base_rva
    while True:
        va = base_rva + i
        if stop_va is not None and va == stop_va:
            return out, va
        n, mnem, args = decode_one(blob, i, va)
        out.append((va, blob[i:i + n].hex(" "), mnem, args))
        i += n
        if mnem == "ret" and (i >= len(blob) or blob[i] == 0xCC):
            return out, base_rva + i
        if i > len(blob) or len(out) > limit:
            raise Undecodable("线性解码未在 %d 条内闭合" % limit)


def main():
    exe = CORPUS / "War3.exe"
    pe = Pe(exe)
    vaddr, raddr, rsize = pe.text_span()
    blob = pe.data[raddr:raddr + rsize]
    lines = []

    def emit(s=""):
        lines.append(s)
        print(s)

    emit("# E-0034 War3.exe 装载桩取证（parse_e0034_war3load.py 确定性重生成）")
    emit("# 目标 War3.exe image_base=0x%x 节=%d .text va=0x%x rsize=0x%x"
         % (pe.image_base, pe.nsec, vaddr, rsize))
    emit()

    # 1) 关键导入槽
    slots, slot_names = {}, {}
    for dll, items in pe.imports():
        for kind, k, slot in items:
            if kind == "name":
                slot_names[slot] = "%s!%s" % (dll, k)
            if kind == "name" and k in ("LoadLibraryA", "GetProcAddress",
                                        "FreeLibrary", "MessageBoxA"):
                slots[k] = slot
    emit("## 关键 IAT 槽")
    for k in ("LoadLibraryA", "GetProcAddress", "FreeLibrary", "MessageBoxA"):
        emit("  %-16s VA=0x%x RVA=0x%x" % (k, slots[k], slots[k] - pe.image_base))
    emit()

    # 2) 目标字符串（只认真正起点：前一字节为 NUL 或节首；子串命中单列）
    emit("## 目标字符串（.rdata，起点判定：前一字节为 00 或节首）")
    str_rva = {}
    for s in INTENTIONAL_STRINGS:
        raw = s.encode("latin1")
        hits, sub_hits, pos = [], [], 0
        while True:
            p = pe.data.find(raw, pos)
            if p < 0:
                break
            pos = p + 1
            for name, sv, span, sraddr, srsize in pe.sections:
                if sraddr <= p < sraddr + srsize:
                    rva = sv + p - sraddr
                    # 完整串：前一字节为 NUL（或节首）且紧随其后就是 NUL
                    # （否则只是更长串的前缀，如 "Game.dll is corrupt."）
                    terminated = p + len(raw) < len(pe.data) and pe.data[p + len(raw)] == 0
                    at_start = p == sraddr or pe.data[p - 1] == 0
                    (hits if (terminated and at_start) else sub_hits).append((rva, name))
        str_rva[s] = hits
        emit("  %-26s 完整串=%s 其余出现=%s"
             % (repr(s),
                ", ".join("0x%x(%s)" % h for h in hits) or "无",
                ", ".join("0x%x" % h[0] for h in sub_hits) or "无"))
    emit()

    # 3) .text 内对字符串地址的引用
    emit("## .text 内对上述字符串的地址引用（绝对 VA 常量）")
    refs = {}
    for s, hits in str_rva.items():
        for rva, _sec in hits:
            pat = struct.pack("<I", pe.image_base + rva)
            pos = 0
            while True:
                p = blob.find(pat, pos)
                if p < 0:
                    break
                pos = p + 1
                op_rva = vaddr + p - 1
                op = blob[p - 1]
                refs.setdefault(s, []).append((op_rva, op))
                emit("  %-26s 引用点 RVA=0x%x push 操作码=0x%02x" % (repr(s), op_rva, op))
    emit()

    # 4) 解码装载桩：从含 "Game.dll" 引用的函数的序开始
    anchor = refs["Game.dll"][0][0]
    prologue = None
    i = anchor - vaddr
    while i > 0:
        if blob[i] == 0x55 and blob[i + 1] == 0x8B and blob[i + 2] == 0xEC:
            prologue = vaddr + i
            break
        i -= 1
    if prologue is None:
        raise SystemExit("未找到装载桩函数序")

    insts, end_rva = decode_function(blob, vaddr, prologue)

    def annotate(mnem, args):
        """把立即数/绝对槽解析成字符串或导入名，便于审计。"""
        if args.startswith("[0x") and args.endswith("]"):
            va = int(args[3:-1], 16)
            return ("  ; %s" % slot_names[va]) if va in slot_names else ""
        if not args.startswith("0x"):
            return ""
        va = int(args, 16)
        if va in slot_names:
            return "  ; %s" % slot_names[va]
        rva = va - pe.image_base
        if 0 < rva < len(pe.data):
            try:
                s = pe.cstr(rva)
            except Exception:
                return ""
            if 3 <= len(s) <= 40 and all(32 <= ord(c) < 127 for c in s):
                prev = pe.data[pe.off(rva) - 1]
                if prev == 0:
                    return '  ; "%s"' % s
        return ""

    emit("## 装载桩反汇编（RVA 0x%x..0x%x，%d 条）" % (prologue, end_rva, len(insts)))
    for va, raw, mnem, args in insts:
        emit("  %06x  %-30s %-8s %s%s" % (va, raw, mnem, args, annotate(mnem, args)))
    emit()

    # 5) 由解码流直接导出的「实参串 → 槽调用」成对事实（不手写结论）
    emit("## 结构事实（从解码流推导：最近一次字符串 push → 其后首个槽调用）")
    pending = None       # (string, push_rva)
    pairs = []
    for va, _raw, mnem, args in insts:
        if mnem == "push":
            note = annotate(mnem, args)
            if note.startswith('  ; "'):
                pending = (note[5:-1], va)
            continue
        if mnem in ("call", "jmp") and args.startswith("[0x"):
            slot = int(args[3:-1], 16)
            sym = slot_names.get(slot, "?")
            if pending:
                pairs.append((pending[0], pending[1], sym, va))
            pending = None
        elif mnem == "call" and args in REGS:
            if pending:
                pairs.append((pending[0], pending[1], "call %s" % args, va))
            pending = None
    for s, push_rva, sym, call_rva in pairs:
        emit('  "%s"%s push@0x%-6x → %s @0x%x'
             % (s, " " * max(0, 26 - len(s)), push_rva, sym, call_rva))
    emit()

    # 6) 指纹常量与全部门控跳转（只报事实，不附语义）
    fp_movs = [i for i in insts if i[2] == "mov" and "], 0x" in i[3]]
    fp_bytes = b"".join(struct.pack("<I", int(i[3].rsplit("0x", 1)[1], 16))
                        for i in fp_movs if i[1].startswith("c7 4"))
    emit("## 栈上常量（20 字节指纹）")
    emit("  写入点: %s" % ", ".join("0x%x" % i[0] for i in fp_movs if i[1].startswith("c7 4")))
    emit("  字节序: %s" % fp_bytes.hex(" "))
    cmp_len = [i for i in insts if i[2] == "mov" and i[3].startswith("esi, 0x")]
    emit("  比较长度寄存器: %s" % (", ".join("0x%x %s" % (i[0], i[3]) for i in cmp_len) or "无"))
    emit()
    emit("## 条件/无条件跳转（目标 RVA，仅列事实）")
    for va, _raw, mnem, args in insts:
        if mnem.startswith("j") or mnem == "call":
            if args.startswith("0x") and (mnem.startswith("j")):
                emit("  0x%x  %-6s → %s" % (va, mnem, args))
    emit()

    # 7) 自校验：所有 call/jmp 目标落在指令边界或函数外
    bounds = {va for va, *_ in insts}
    inside = [b for b in bounds if prologue <= b < end_rva]
    bad = []
    for va, _raw, mnem, args in insts:
        if mnem in ("call", "jmp") or mnem.startswith("j"):
            if args.startswith("0x"):
                t = int(args, 16)
                if prologue <= t < end_rva and t not in bounds:
                    bad.append((va, t))
    emit("## 自校验")
    emit("  指令边界数=%d 覆盖=[0x%x,0x%x) 对齐异常=%s"
         % (len(inside), prologue, end_rva, bad or "无"))
    emit()

    # 6) 调用方
    emit("## 装载桩的调用方（E8 rel32 → 0x%x）" % prologue)
    callers, pos = [], 0
    while True:
        p = blob.find(b"\xe8", pos)
        if p < 0:
            break
        pos = p + 1
        if p + 5 > len(blob):
            break
        rel = struct.unpack_from("<i", blob, p + 1)[0]
        tgt = vaddr + p + 5 + rel
        if tgt == prologue:
            callers.append(vaddr + p)
    emit("  %s" % ([hex(c) for c in callers] or "无直接 E8 调用（可能经函数指针或内联）"))

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("\n-> %s" % OUT)


if __name__ == "__main__":
    main()
