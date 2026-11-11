#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0115 零桥探针：观察者哈希表布局汇编级定案。

收口 E-0104 未决⑥⑦⑧ + E-0094 未决②残项：Game.dll 本地线性解码（不投共享桥）。
  * FUN_6f056300（槽5）/ FUN_6f056340（观察者哈希派发）指令级操作数逐条——
    两伪码视图（undefined4* vs char*）对 +0/+4/+8 的互斥由指令字节定案；
  * FUN_6f0562e0（槽4 尾段）——「首参=键值非指针」复核；
  * FUN_6f055fd0（重排）/ FUN_6f04d1f0（释放）体；
  * CControl 槽2 注册插入体（主 vt 0x6f95cbf4+8 活档直读定位）——节点布局
    （+0x8 handler 对象/+0xC 键值）由插入写序定案；
  * FUN_6f0bf020（0x40090064 类别键族，E-0102 事实③）同批转录。

解码器扩展纪律：decode_one 之外的形态收在本探针 decode_ext 兜底，不改共用
文件；上游已解形态原样透传（E-0098 惯例）。

输出：evidence/summaries/e0115-observer-layout.txt（确定性，无时间戳）。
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
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0115-observer-layout.txt"

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# 转录对象（E-0094 事实①⑤ / E-0104 投递链段）
FN_SLOT5 = 0x6F056300          # 槽5：守卫/引用计数/自删
FN_HASH_DISPATCH = 0x6F056340  # 观察者哈希桶派发
FN_SLOT4_TAIL = 0x6F0562E0     # 槽4 尾段（vt+0x14 调用）
FN_RESORT = 0x6F055FD0         # 重排（入环计数快照 < 当前）
FN_FREE = 0x6F04D1F0           # 消亡节点释放
FN_KEY_STD = 0x6F0BF020        # 0x40090064 类别键族（E-0102 事实③）
FN_GLOBAL_TABLE = 0x6F0565E0   # 全局表单例 getter（槽2 体首调，arg=1）
FN_POOL_ALLOC = 0x6F04D150     # 节点池分配（freelist 弹出/扩池；0x6fbb8784 池）
CCONTROL_VTABLE = 0x6F95CBF4   # CControl 主 vt（E-0101）——槽2 = +8

CHECKS = []

REG_NAMES = ("eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi")


def mem_rm(rm, disp):
    """rm 基址 + disp 的内存操作数渲染（[reg] / [reg+0xN] / [reg-0xN]）。"""
    if disp == 0:
        return "[%s]" % REG_NAMES[rm]
    return "[%s%+d]" % (REG_NAMES[rm], disp)


def check(cond, msg):
    ok = bool(cond)
    CHECKS.append((ok, msg))
    return ok


def raw_at(pe, va, n):
    o = pe.off(va - pe.image_base)
    return " ".join("%02x" % b for b in pe.data[o:o + n])


def read_u32(pe, va):
    o = pe.off(va - pe.image_base)
    return struct.unpack_from("<I", pe.data, o)[0]


def decode_ext(blob, i, va):
    """decode_one + 本地兜底。逐形态增补（不改共用文件）。"""
    try:
        return decode_one(blob, i, va)
    except Undecodable:
        pass
    op = blob[i]
    # 01 /r ADD r/m32,r32；29 /r SUB；31 /r XOR；21 /r AND；09 /r OR；85 /r TEST
    if op in (0x01, 0x09, 0x21, 0x29, 0x31, 0x85):
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        names = {0x01: "add", 0x09: "or", 0x21: "and", 0x29: "sub",
                 0x31: "xor", 0x85: "test"}
        roper = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][reg]
        if mod == 3:
            return 2, names[op], "%s, %s" % (
                ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][rm], roper)
        if mod == 1 and rm != 4:
            d = blob[i + 2]
            disp = d - 256 if d >= 0x80 else d
            arg = mem_rm(rm, disp)
            return 3, names[op], "%s, %s" % (arg, roper)
        if mod == 2 and rm != 4:
            d = struct.unpack_from("<i", blob, i + 2)[0]
            arg = mem_rm(rm, d)
            return 6, names[op], "%s, %s" % (arg, roper)
        if mod == 1 and rm == 4:
            sib = blob[i + 2]
            d = blob[i + 3]
            disp = d - 256 if d >= 0x80 else d
            return 4, names[op], "[esp%+d], %s" % (disp, roper)
    # 03 /r r32,[r/m32]；2B SUB 反向；8B MOV r,r/m
    if op in (0x03, 0x2B, 0x8B):
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        names = {0x03: "add", 0x2B: "sub", 0x8B: "mov"}
        roper = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][reg]
        if mod == 3:
            return 2, names[op], "%s, %s" % (roper,
                                             ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][rm])
        if mod == 0 and rm == 5:
            d = struct.unpack_from("<I", blob, i + 2)[0]
            return 5, names[op], "%s, [0x%x]" % (roper, d & 0xFFFFFFFF)
        if mod == 1 and rm != 4:
            d = blob[i + 2]
            disp = d - 256 if d >= 0x80 else d
            arg = mem_rm(rm, disp)
            return 3, names[op], "%s, %s" % (roper, arg)
        if mod == 2 and rm != 4:
            d = struct.unpack_from("<i", blob, i + 2)[0]
            arg = mem_rm(rm, d)
            return 6, names[op], "%s, %s" % (roper, arg)
        if mod == 0 and rm != 4 and rm != 5:
            arg = "[%s]" % ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][rm]
            return 2, names[op], "%s, %s" % (roper, arg)
        if mod == 1 and rm == 4:
            sib = blob[i + 2]
            d = blob[i + 3]
            disp = d - 256 if d >= 0x80 else d
            return 4, names[op], "%s, [esp%+d]" % (roper, disp)
    # 89 /r MOV r/m32,r32
    if op == 0x89:
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        roper = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][reg]
        if mod == 1 and rm != 4:
            d = blob[i + 2]
            disp = d - 256 if d >= 0x80 else d
            arg = mem_rm(rm, disp)
            return 3, "mov", "%s, %s" % (arg, roper)
        if mod == 2 and rm != 4:
            d = struct.unpack_from("<i", blob, i + 2)[0]
            arg = mem_rm(rm, d)
            return 6, "mov", "%s, %s" % (arg, roper)
        if mod == 3:
            return 2, "mov", "%s, %s" % (
                ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][rm], roper)
        if mod == 0 and rm == 5:
            d = struct.unpack_from("<I", blob, i + 2)[0]
            return 5, "mov", "[0x%x], %s" % (d & 0xFFFFFFFF, roper)
    # B8+r MOV r32,imm32
    if 0xB8 <= op <= 0xBF:
        imm = struct.unpack_from("<I", blob, i + 1)[0]
        return 5, "mov", "%s, 0x%x" % (
            ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][op - 0xB8], imm)
    # 83 /r grp imm8（sign-extended）
    if op == 0x83:
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        names = ["add", "or", "adc", "sbb", "and", "sub", "xor", "cmp"]
        d = blob[i + 2 + (0 if mod == 3 else 1)] if mod != 0 else 0
        if mod == 3:
            imm = blob[i + 2]
            disp = imm - 256 if imm >= 0x80 else imm
            return 3, names[reg], "%s, %d" % (
                ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][rm], disp)
        if mod == 1 and rm != 4:
            dd = blob[i + 2]
            disp = dd - 256 if dd >= 0x80 else dd
            imm = blob[i + 3]
            iv = imm - 256 if imm >= 0x80 else imm
            arg = mem_rm(rm, disp)
            return 4, names[reg], "%s, %d" % (arg, iv)
        if mod == 2 and rm != 4:
            dd = struct.unpack_from("<i", blob, i + 2)[0]
            imm = blob[i + 6]
            iv = imm - 256 if imm >= 0x80 else imm
            arg = mem_rm(rm, dd)
            return 7, names[reg], "%s, %d" % (arg, iv)
        if mod == 1 and rm == 4:
            dd = blob[i + 3]
            disp = dd - 256 if dd >= 0x80 else dd
            imm = blob[i + 4]
            iv = imm - 256 if imm >= 0x80 else imm
            return 5, names[reg], "[esp%+d], %d" % (disp, iv)
    # 39 /r CMP r/m32,r32；3B CMP r32,r/m32
    if op in (0x39, 0x3B):
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        regs = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"]
        if mod == 3:
            return 2, "cmp", ("%s, %s" % (regs[rm], regs[reg]) if op == 0x39
                             else "%s, %s" % (regs[reg], regs[rm]))
        if mod == 1 and rm != 4:
            d = blob[i + 2]
            disp = d - 256 if d >= 0x80 else d
            arg = mem_rm(rm, disp)
            return 3, "cmp", ("%s, %s" % (arg, regs[reg]) if op == 0x39
                             else "%s, %s" % (regs[reg], arg))
        if mod == 2 and rm != 4:
            d = struct.unpack_from("<i", blob, i + 2)[0]
            arg = mem_rm(rm, d)
            return 6, "cmp", ("%s, %s" % (arg, regs[reg]) if op == 0x39
                             else "%s, %s" % (regs[reg], arg))
        if mod == 0 and rm not in (4, 5):
            arg = "[%s]" % regs[rm]
            return 2, "cmp", ("%s, %s" % (arg, regs[reg]) if op == 0x39
                             else "%s, %s" % (regs[reg], arg))
    # F7 /3 NEG？/7？——/6 DIV /7 IDIV /2 NOT /3 NEG /4 MUL /5 IMUL；/0/1 TEST imm32
    if op == 0xF7:
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        if reg in (2, 3) and mod == 1 and rm != 4:
            d = blob[i + 2]
            disp = d - 256 if d >= 0x80 else d
            arg = mem_rm(rm, disp)
            return 3, ("not" if reg == 2 else "neg"), arg
        if reg in (4, 5, 6, 7) and mod == 3:
            names = {4: "mul", 5: "imul", 6: "div", 7: "idiv"}
            return 2, names[reg], ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][rm]
        if reg in (0, 1) and mod == 3:
            imm = struct.unpack_from("<I", blob, i + 2)[0]
            return 6, "test", "%s, 0x%x" % (
                ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][rm], imm)
    # 8D /r LEA
    if op == 0x8D:
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        roper = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][reg]
        if mod == 1 and rm != 4:
            d = blob[i + 2]
            disp = d - 256 if d >= 0x80 else d
            arg = mem_rm(rm, disp)
            return 3, "lea", "%s, %s" % (roper, arg)
        if mod == 2 and rm != 4:
            d = struct.unpack_from("<i", blob, i + 2)[0]
            arg = mem_rm(rm, d)
            return 6, "lea", "%s, %s" % (roper, arg)
        if mod == 3:
            return 2, "lea", "%s, %s" % (roper,
                                         ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][rm])
        if mod == 0 and rm not in (4, 5):
            arg = "[%s]" % ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][rm]
            return 2, "lea", "%s, %s" % (roper, arg)
        if mod == 1 and rm == 4:
            sib = blob[i + 2]
            d = blob[i + 3]
            disp = d - 256 if d >= 0x80 else d
            return 4, "lea", "%s, [esp%+d]" % (roper, disp)
    # 0F 8x jcc rel32 / 0F 4x cmovcc / 0F B6-B7 movzx / 0F BE-BF movsx / 0F AF imul
    if op == 0x0F:
        op2 = blob[i + 1]
        if 0x80 <= op2 <= 0x8F:
            rel = struct.unpack_from("<i", blob, i + 2)[0]
            names = ["o", "no", "b", "ae", "e", "ne", "be", "a",
                     "s", "ns", "p", "np", "l", "ge", "le", "g"]
            return 6, "j" + names[op2 - 0x80], "0x%x" % (va + 6 + rel)
        if 0x40 <= op2 <= 0x4F:
            modrm = blob[i + 2]
            mod = modrm >> 6
            reg = (modrm >> 3) & 7
            rm = modrm & 7
            names = ["o", "no", "b", "ae", "e", "ne", "be", "a",
                     "s", "ns", "p", "np", "l", "ge", "le", "g"]
            regs = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"]
            if mod == 3:
                return 3, "cmov" + names[op2 - 0x40], "%s, %s" % (regs[reg], regs[rm])
            if mod == 1 and rm != 4:
                d = blob[i + 3]
                disp = d - 256 if d >= 0x80 else d
                return 4, "cmov" + names[op2 - 0x40], "%s, %s" % (regs[reg], mem_rm(rm, disp))
            if mod == 0 and rm not in (4, 5):
                return 3, "cmov" + names[op2 - 0x40], "%s, [%s]" % (regs[reg], regs[rm])
        if op2 in (0xB6, 0xB7, 0xBE, 0xBF):
            modrm = blob[i + 2]
            mod = modrm >> 6
            reg = (modrm >> 3) & 7
            rm = modrm & 7
            name = {0xB6: "movzx", 0xB7: "movzx", 0xBE: "movsx", 0xBF: "movsx"}[op2]
            suffix = "8" if op2 in (0xB6, 0xBE) else "16"
            regs = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"]
            r8 = ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"]
            r16 = ["ax", "cx", "dx", "bx", "sp", "bp", "si", "di"]
            if mod == 3:
                src = (r8 if suffix == "8" else r16)[rm]
                return 3, name, "%s, %s" % (regs[reg], src)
            if mod == 1 and rm != 4:
                d = blob[i + 3]
                disp = d - 256 if d >= 0x80 else d
                return 4, name, "%s, byte [ecx%+d]" % (regs[reg], disp) if suffix == "8" else \
                    "%s, word [ecx%+d]" % (regs[reg], disp)
        if op2 in (0x10, 0x11):
            modrm = blob[i + 2]
            mod = modrm >> 6
            reg = (modrm >> 3) & 7
            rm = modrm & 7
            xmm = "xmm%d" % reg
            if mod == 3:
                return 3, "movups", "%s, xmm%d" % (xmm, rm) if op2 == 0x10 else                     "xmm%d, xmm%d" % (rm, reg)
            if mod == 1 and rm != 4:
                d = blob[i + 3]
                disp = d - 256 if d >= 0x80 else d
                pair = ("%s, %s" % (xmm, mem_rm(rm, disp)) if op2 == 0x10
                        else "%s, %s" % (mem_rm(rm, disp), xmm))
                return 4, "movups", pair
            if mod == 0 and rm not in (4, 5):
                pair = ("%s, [%s]" % (xmm, REG_NAMES[rm]) if op2 == 0x10
                        else "[%s], %s" % (REG_NAMES[rm], xmm))
                return 3, "movups", pair
        if op2 == 0xAF:
            modrm = blob[i + 2]
            mod = modrm >> 6
            reg = (modrm >> 3) & 7
            rm = modrm & 7
            regs = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"]
            if mod == 3:
                return 3, "imul", "%s, %s" % (regs[reg], regs[rm])
    # C6 /0 MOV r/m8,imm8；88 /r MOV r/m8,r8；8A MOV r8,r/m8；84 TEST r/m8,r8；A8 TEST al,imm8
    if op == 0xC6:
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        if reg == 0 and mod == 3:
            imm = blob[i + 2]
            return 3, "mov", "%s, 0x%x" % (
                ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"][rm], imm)
        if reg == 0 and mod == 1 and rm != 4:
            d = blob[i + 2]
            disp = d - 256 if d >= 0x80 else d
            imm = blob[i + 3]
            arg = mem_rm(rm, disp)
            return 4, "mov", "byte %s, 0x%x" % (arg, imm)
    if op in (0x88, 0x8A, 0x84):
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        r8 = ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"]
        name = {0x88: "mov", 0x8A: "mov", 0x84: "test"}[op]
        if mod == 3:
            pair = ("%s, %s" % (r8[rm], r8[reg]) if op == 0x88
                    else "%s, %s" % (r8[reg], r8[rm]) if op == 0x8A
                    else "%s, %s" % (r8[rm], r8[reg]))
            return 2, name, pair
        if mod == 1 and rm != 4:
            d = blob[i + 2]
            disp = d - 256 if d >= 0x80 else d
            arg = mem_rm(rm, disp)
            pair = ("byte %s, %s" % (arg, r8[reg]) if op == 0x88
                    else "%s, %s" % (r8[reg], "byte " + mem_rm(rm, disp)) if op == 0x8A
                    else "byte %s, %s" % (arg, r8[reg]))
            return 3, name, pair
    # F6 /0 TEST r/m8,imm8；FE /0 inc /1 dec r/m8
    if op in (0xF6, 0xFE):
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        if mod == 3 and op == 0xFE and reg in (0, 1):
            return 2, ("inc" if reg == 0 else "dec"), \
                ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"][rm]
        if mod == 3 and op == 0xF6 and reg == 0:
            imm = blob[i + 2]
            return 3, "test", "%s, 0x%x" % (
                ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"][rm], imm)
    # E8/E9 已由上游；C3/C2 ret；CC int3；90 nop；66 前缀族
    if op == 0x66:
        op2 = blob[i + 1]
        if op2 in (0x8B, 0x89):
            modrm = blob[i + 2]
            mod = modrm >> 6
            reg = (modrm >> 3) & 7
            rm = modrm & 7
            r16 = ["ax", "cx", "dx", "bx", "sp", "bp", "si", "di"]
            name = "mov"
            if mod == 3:
                return 3, "mov", "%s, %s" % (r16[reg], r16[rm]) if op2 == 0x8B else \
                    "%s, %s" % (r16[rm], r16[reg])
            if mod == 1 and rm != 4:
                d = blob[i + 3]
                disp = d - 256 if d >= 0x80 else d
                pair = ("%s, %s" % (r16[reg], "word " + mem_rm(rm, disp)) if op2 == 0x8B
                        else "%s, %s" % ("word " + mem_rm(rm, disp), r16[reg]))
                return 4, name, pair
        if op2 == 0x85:
            modrm = blob[i + 2]
            mod = modrm >> 6
            reg = (modrm >> 3) & 7
            rm = modrm & 7
            r16 = ["ax", "cx", "dx", "bx", "sp", "bp", "si", "di"]
            if mod == 3:
                return 3, "test", "%s, %s" % (r16[rm], r16[reg])
            if mod == 1 and rm != 4:
                d = blob[i + 3]
                disp = d - 256 if d >= 0x80 else d
                return 4, "test", "%s, %s" % ("word " + mem_rm(rm, disp), r16[reg])
        if op2 == 0x3B or op2 == 0x39:
            modrm = blob[i + 2]
            mod = modrm >> 6
            reg = (modrm >> 3) & 7
            rm = modrm & 7
            r16 = ["ax", "cx", "dx", "bx", "sp", "bp", "si", "di"]
            if mod == 3:
                pair = ("%s, %s" % (r16[rm], r16[reg]) if op2 == 0x39
                        else "%s, %s" % (r16[reg], r16[rm]))
                return 3, "cmp", pair
            if mod == 1 and rm != 4:
                d = blob[i + 3]
                disp = d - 256 if d >= 0x80 else d
                pair = ("%s, %s" % ("word " + mem_rm(rm, disp), r16[reg]) if op2 == 0x39
                        else "%s, %s" % (r16[reg], "word " + mem_rm(rm, disp)))
                return 4, "cmp", pair
    if op in (0xC3, 0x90, 0xCC):
        return 1, {0xC3: "ret", 0x90: "nop", 0xCC: "int3"}[op], ""
    if op == 0xC2:
        imm = struct.unpack_from("<H", blob, i + 1)[0]
        return 3, "ret", "0x%x" % imm
    if op in (0xA8, 0xA9):
        if op == 0xA8:
            return 2, "test", "al, 0x%x" % blob[i + 1]
        imm = struct.unpack_from("<I", blob, i + 1)[0]
        return 5, "test", "eax, 0x%x" % imm
    # F2/F3 + 0F 10/11/58/59/5C/5E：SSE 标量浮点（movss/movsd/addss/mulss/subss/divss…）
    if op in (0xF2, 0xF3) and blob[i + 1] == 0x0F:
        op3 = blob[i + 2]
        names = {0x10: ("movsd", "movss"), 0x11: ("movsd", "movss"),
                 0x58: ("addsd", "addss"), 0x59: ("mulsd", "mulss"),
                 0x5C: ("subsd", "subss"), 0x5E: ("divsd", "divss")}
        if op3 in names:
            name = names[op3][0 if op == 0xF2 else 1]
            modrm = blob[i + 3]
            mod = modrm >> 6
            reg = (modrm >> 3) & 7
            rm = modrm & 7
            xmm = "xmm%d" % reg
            if mod == 3:
                return 4, name, "%s, xmm%d" % (xmm, rm) if op3 == 0x10 or op3 == 0x11 else                     "%s, xmm%d" % (xmm, rm)
            if mod == 1 and rm != 4:
                d = blob[i + 4]
                disp = d - 256 if d >= 0x80 else d
                return 5, name, "%s, %s" % (xmm, mem_rm(rm, disp))
            if mod == 2 and rm != 4:
                d = struct.unpack_from("<i", blob, i + 4)[0]
                return 8, name, "%s, %s" % (xmm, mem_rm(rm, d))
            if mod == 0 and rm == 5:
                d = struct.unpack_from("<I", blob, i + 4)[0]
                return 8, name, "%s, dword [0x%x]" % (xmm, d & 0xFFFFFFFF)
            if mod == 0 and rm not in (4, 5):
                return 4, name, "%s, [%s]" % (xmm, REG_NAMES[rm])
        # 非 SSE 家族的 F2/F3 前缀按 rep 透传
        n, m, a = decode_one(blob, i + 1, va + 1)
        return n + 1, ("rep " + m if op == 0xF3 else "repne " + m), a
    # 40-47 inc r32 / 48-4F dec r32
    if 0x40 <= op <= 0x47:
        return 1, "inc", ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][op - 0x40]
    if 0x48 <= op <= 0x4F:
        return 1, "dec", ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][op - 0x48]
    # C7 /0 MOV r/m32,imm32
    if op == 0xC7:
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        if reg == 0 and mod == 3:
            imm = struct.unpack_from("<I", blob, i + 2)[0]
            return 6, "mov", "%s, 0x%x" % (
                ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"][rm], imm)
        if reg == 0 and mod == 1 and rm != 4:
            d = blob[i + 2]
            disp = d - 256 if d >= 0x80 else d
            imm = struct.unpack_from("<I", blob, i + 3)[0]
            arg = mem_rm(rm, disp)
            return 7, "mov", "%s, 0x%x" % (arg, imm)
    # SBB 1B/19/81 旁支（少见）
    if op in (0x1B, 0x19):
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        regs = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"]
        if mod == 3:
            pair = ("%s, %s" % (regs[rm], regs[reg]) if op == 0x19
                    else "%s, %s" % (regs[reg], regs[rm]))
            return 2, "sbb", pair
        if mod == 1 and rm != 4:
            d = blob[i + 2]
            disp = d - 256 if d >= 0x80 else d
            pair = ("[ecx%+d], %s" % (disp, regs[reg]) if op == 0x19
                    else "%s, [ecx%+d]" % (regs[reg], disp))
            return 3, "sbb", pair
    # x87 FPU：D8-DD mem 形态按标准表命名；mod3 特殊形/DF 按字节兜底（x87）
    if 0xD8 <= op <= 0xDF:
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        d8 = ["fadd", "fmul", "fcom", "fcomp", "fsub", "fsubr", "fdiv", "fdivr"]
        d9_mem = ["fld", "?", "fst", "fstp", "fldenv", "fldcw", "fstenv", "fstcw"]
        dc = d8
        dd_mem = ["fld", "fisttp", "fst", "fstp", "frstor", "?", "fnsave", "fnstsw"]
        de_mem = ["fiadd", "fimul", "ficom", "ficomp", "fisub", "fisubr", "fidiv", "fidivr"]
        de_r = ["faddp", "fmulp", "?", "?", "fsubp", "fsubrp", "fdivp", "fdivrp"]
        if mod in (0, 1, 2) and (rm != 4 or blob[i + 2] == 0x24):
            disp = 0
            ln = 2
            sib_base = None
            if rm == 4:
                sib = blob[i + 2]  # 0x24 = [esp+disp] 形
                sib_base = "esp"
                ln = 3
                if mod == 1:
                    d = blob[i + 3]
                    disp = d - 256 if d >= 0x80 else d
                    ln = 4
                elif mod == 2:
                    disp = struct.unpack_from("<i", blob, i + 3)[0]
                    ln = 7
            elif mod == 1:
                d = blob[i + 2]
                disp = d - 256 if d >= 0x80 else d
                ln = 3
            elif mod == 2:
                disp = struct.unpack_from("<i", blob, i + 2)[0]
                ln = 6
            elif rm == 5:
                disp = struct.unpack_from("<i", blob, i + 2)[0]
                ln = 6
            if mod == 0 and rm == 5:
                arg = "[0x%x]" % (disp & 0xFFFFFFFF)
            elif sib_base:
                arg = "[%s%+d]" % (sib_base, disp) if disp else "[esp]"
            else:
                arg = mem_rm(rm, disp)
            name = {0xD8: d8, 0xD9: d9_mem, 0xDC: dc, 0xDD: dd_mem,
                    0xDE: de_mem, 0xDF: None}.get(op)
            size = {"dword" if op in (0xD8, 0xD9, 0xDE) else "qword"}
            if name is None:
                return ln, "x87(%02x %02x)" % (op, modrm), arg
            if name[reg] == "?":
                return ln, "x87(%02x %02x)" % (op, modrm), arg
            return ln, name[reg], ("%s %s" % (list(size)[0], arg))
        if mod == 3:
            specials = {(0xD9, 0xE0): "fchs", (0xD9, 0xE1): "fabs",
                        (0xD9, 0xEE): "fldz", (0xD9, 0xE8): "fld1",
                        (0xD9, 0xF7): "fnstsw ax?x", (0xDF, 0xE0): "fnstsw ax",
                        (0xDD, 0xD8): "fstp st0", (0xDD, 0xD9): "fstp st1"}
            if (op, modrm) in specials:
                nm = specials[(op, modrm)]
                return 2, nm.split()[0], " ".join(nm.split()[1:]) if len(nm.split()) > 1 else ""
            if op == 0xDE and reg in de_r and de_r[reg] != "?":
                return 2, de_r[reg], "st%d, st0" % rm
            if op in (0xD8, 0xDC, 0xD9, 0xDD):
                # fadd st(i)/fmulp 族：mod3 按 reg 组通用命名，保留寄存器对
                base = {0xD8: d8, 0xDC: dc}.get(op)
                if base and base[reg] != "?":
                    return 2, base[reg], "st(%d), st0" % rm
            return 2, "x87(%02x %02x)" % (op, modrm), ""
    # 64 FS 段前缀：A1/A3 直解，其余前缀递归透传
    if op == 0x64:
        op2 = blob[i + 1]
        if op2 == 0xA1:
            imm = struct.unpack_from("<I", blob, i + 2)[0]
            return 6, "mov", "eax, dword fs:[0x%x]" % imm
        if op2 == 0xA3:
            imm = struct.unpack_from("<I", blob, i + 2)[0]
            return 6, "mov", "dword fs:[0x%x], eax" % imm
        n, m, a = decode_ext(blob, i + 1, va + 1)
        return n + 1, m, ("fs " + a if a and not a.startswith("fs") else a)
    if op in (0x2E, 0x36, 0x3E, 0x26):
        n, m, a = decode_ext(blob, i + 1, va + 1)
        return n + 1, m, a
    # 字节组 /r：ADD/OR/ADC/SBB/AND/SUB/XOR/CMP r8,r/m8 与反向
    if op in (0x00, 0x02, 0x08, 0x0A, 0x10, 0x12, 0x1A, 0x20, 0x22, 0x28, 0x2A,
              0x30, 0x32, 0x38, 0x3A):
        names = {0x00: "add", 0x02: "add", 0x08: "or", 0x0A: "or", 0x10: "adc",
                 0x12: "adc", 0x1A: "sbb", 0x20: "and", 0x22: "and", 0x28: "sub",
                 0x2A: "sub", 0x30: "xor", 0x32: "xor", 0x38: "cmp", 0x3A: "cmp"}
        r8 = ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"]
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        to_rm = op & 1 == 0  # 偶数 = op r/m8, r8
        if mod == 3:
            pair = ("%s, %s" % (r8[rm], r8[reg]) if to_rm else "%s, %s" % (r8[reg], r8[rm]))
            return 2, names[op], pair
        if mod == 1 and rm != 4:
            arg = "byte " + mem_rm(rm, blob[i + 2] - 256 if blob[i + 2] >= 0x80 else blob[i + 2])
            pair = ("%s, %s" % (arg, r8[reg]) if to_rm else "%s, %s" % (r8[reg], arg))
            return 3, names[op], pair
    raise Undecodable("opcode %#x（副 %#x）无本地兜底 @%x" % (op, blob[i + 1] if i + 1 < len(blob) else 0, va))


def linear(pe, start, limit=0x120):
    """线性解码到 ret（后随 int3/对齐则确认边界）；返回 [(va, len, mnem, arg)]。

    start 为全 VA（Game.dll 证据口径 0x6f……）；text_span 返回 RVA，先转 VA。
    """
    tv_rva, raddr, rsize = pe.text_span()
    tv = pe.image_base + tv_rva
    blob = pe.data[raddr:raddr + rsize]
    out = []
    va = start
    end = start + limit
    while va < end:
        i = va - tv
        if i >= len(blob):
            break
        try:
            n, m, a = decode_ext(blob, i, va)
        except Undecodable as e:
            out.append((va, 0, "???", str(e)))
            break
        out.append((va, n, m, a))
        va += n
        if m == "ret":
            # 边界确认：ret(0xC3/C2) 后随 int3/ nop/对齐零视为函数尾
            tail = blob[i + n:i + n + 4]
            if tail and tail[0] in (0xCC, 0x90, 0x00) or not tail:
                break
            # 连续 ret 也算尾（ thunk 链）
            try:
                n2, m2, _a2 = decode_ext(blob, i + n, va)
                if m2 == "ret":
                    break
            except Undecodable:
                break
    return out


def find_seq(seq, mnem, arg_prefix=""):
    return [v for v, _n, m, a in seq if m == mnem and a.startswith(arg_prefix)]


def main():
    game = Pe(CORPUS / "Game.dll")
    sha = hashlib.sha256(game.data).hexdigest()
    lines = []

    def emit(s=""):
        lines.append(s)
        print(s)

    emit("# E-0115 附件：观察者哈希表布局汇编级事实（零桥本地线性解码）")
    emit("# Game.dll sha256=%s（%dB）image_base=0x%08x"
         % (sha, len(game.data), game.image_base))
    emit("# 口径：decode_one + 本地兜底逐条线性解码；指令操作数（[reg±disp]）为定案依据。")
    emit()
    check(sha == GAME_SHA, "Game.dll sha256 匹配基准")

    tv, raddr, rsize = game.text_span()

    # ---------- 0. CControl 槽2 定位 ----------
    emit("## 0. CControl 槽2 注册插入体定位（主 vt 0x6f95cbf4 活档直读）")
    for k in range(8):
        v = read_u32(game, CCONTROL_VTABLE + 4 * k)
        emit("  vt[%d] @0x%08x = 0x%08x" % (k, CCONTROL_VTABLE + 4 * k, v))
    slot2 = read_u32(game, CCONTROL_VTABLE + 8)
    check(read_u32(game, CCONTROL_VTABLE + 4 * 7) != 0, "vt[7] 非零（槽7 基体在档互证 E-0101）")
    check(0x6F000000 <= slot2 < 0x6F900000, "槽2 指针落 .text 区间（0x%08x）" % slot2)
    emit("  槽2 = vt[2] @0x%08x = **0x%08x**" % (CCONTROL_VTABLE + 8, slot2))
    emit()

    # ---------- 1-6. 六体线性转录 ----------
    bodies = [
        ("FUN_6f056300（槽5：守卫/引用计数/自删）", FN_SLOT5, 0x80),
        ("FUN_6f056340（观察者哈希桶派发）", FN_HASH_DISPATCH, 0x200),
        ("FUN_6f0562e0（槽4 尾段）", FN_SLOT4_TAIL, 0x60),
        ("FUN_6f055fd0（重排）", FN_RESORT, 0x100),
        ("FUN_6f04d1f0（释放）", FN_FREE, 0x80),
        ("FUN_6f0bf020（0x40090064 类别键族）", FN_KEY_STD, 0x200),
        ("槽2 注册插入体 0x%08x" % slot2, slot2, 0x300),
        ("FUN_6f0565e0（全局表单例 getter）", FN_GLOBAL_TABLE, 0x100),
        ("FUN_6f04d150（节点池分配）", FN_POOL_ALLOC, 0x100),
    ]
    transcripts = {}
    for title, fn, lim in bodies:
        emit("## %s 指令级转录" % title)
        seq = linear(game, fn, lim)
        transcripts[fn] = seq
        bad = [t for t in seq if t[2] == "???"]
        check(seq and seq[-1][2] == "ret", "%s：线性解码达 ret（%d 条）" % (title, len(seq)))
        check(not bad, "%s：无未解形态%s" % (title, "" if not bad else "（%s）" % bad[0][3]))
        for va, n, m, a in seq:
            emit("  %08x  %-8s %s" % (va, m, a))
        emit()

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    failed = [m for ok, m in CHECKS if not ok]
    print("断言 %d/%d 通过；摘要 %s" % (len(CHECKS) - len(failed), len(CHECKS), OUT))
    if failed:
        print("失败项：")
        for m in failed:
            print("  - %s" % m)
    return 0 if not failed else 1


if __name__ == "__main__":
    sys.exit(main())
