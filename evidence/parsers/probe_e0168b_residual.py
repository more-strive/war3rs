#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""probe_e0168b_residual.py v1 — E-0168 余项清账零桥 capstone（FDF-EV / TR-FDF 纯取证窗，2026-12-11）。

范围（docs/evidence/e0168.md 未决①–⑤ 逐项现态核后的余量面）：
  ① 装配分发表 0x6f95a4a0 逐槽↔帧类型名对合：本件以「索引同一性三段链」定案——
     走查器 FUN_6f095a50 读 [def+0x2c] → 主表 0x6f956ee8 每行工厂 push 字面 = 行号 →
     BASE ctor FUN_6f06f570 把 param_1 存 +0x2c；故装配索引 = 注册槽 = 型名序。
     附：[27..32] 恒空（SIMPLE 六型无专属装填体）、[33..38] 六段阶梯体与其
     直接入边全在组内（表外无直调入口）。
  ⑤ 0x6f95a524「六项表」语义：字节级证同索引空间续段（=0x6f95a4a0+0x84），
     且 .text 对 0x6f95a524 作基址的绝对引用零站（xrefs 空之机械复核）。
  残项定谳：+0x2c 的 33..38 静态写方普查（全 .text dword 写站：立即数全覆盖 +
     寄存器形值比 + 未比值逐址列摘要）——零常量源，与 E-0220 斜体 0x80「静态无写方」
     同类负证；SIMPLE 族运行时 id 入口沿留（E-0225 未决③ 引证，不改他档）。
  ③ 宿主语义交叉复核（引 E-0325）：FUN_6f0cef10 E8 唯一站 0x6f0b66cd ∈
     FUN_6f0b6520（CTextArea 行串成串体：0x6f0999d0/0x6f0999b0/0x6f17fc20/
     0x6f0ceea0/0x6f120634/0x6f12063a 调用形逐站）。
  ② 复核（引 E-0220）：FontFlags 八名表位域无 0x80 / +0x70 立即数 0x80 零站 /
     寄存器形唯一站 0x6f0da6ca / FUN_6f0d6650 TEST byte [reg+0x70],0x80。
  ④ 复核：42 站 E8 全普查（带分布 帧方法 9 / glue 29 / 对局内 4）+ 宿主级 38
     引 E-0188 事实②（本件不重推 Ghidra 宿主边界，只作字节级站数/带分布断言）。

方法：纯本地 PE 直读（capstone 线性反汇编全 .text 单趟收集）+ 微型 unicorn 向量
（仅两条指令的索引读取，4 个 id 向量；跑前查 AvailPageFile ≥ 10GB，不足则跳过）。
零 REA job、零 War3.exe 启动/attach、零进程注入、零视觉判读。
确定性：无时间戳；表/站/写站按地址排序；双跑同 sha256（--check 对摘要档）。

用法：python -I evidence/parsers/probe_e0168b_residual.py [--write] [--check]
"""
import collections
import ctypes
import ctypes.wintypes as wintypes
import hashlib
import os
import struct
import sys

import capstone
from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_OP_REG

HERE = os.path.dirname(os.path.abspath(__file__))
BASE = os.path.dirname(os.path.dirname(HERE))
GAME = os.path.join(BASE, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3 = os.path.join(BASE, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")
SUMMARY = os.path.join(BASE, "evidence", "summaries", "e0168b-residual.txt")

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
WAR3_SHA256 = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

MAIN_TABLE = 0x6F956EE8
ASM_TABLE = 0x6F95A4A0
ASM_TABLE_TAIL = 0x6F95A524
WALKER = 0x6F095A50
BASE_CTOR = 0x6F06F570
TEXT_WRAPPER = 0x6F0A9560
LAST_COLOR_PROBE = 0x6F0CEF10
LINE_RING_HOST = 0x6F0B6520

TYPE_NAMES = [
    "BASE", "FRAME", "CONTROL", "BUTTON", "SPRITE", "MESSAGE", "TEXT", "BACKDROP",
    "TEXTBUTTON", "CHECKBOX", "EDITBOX", "SLIDER", "SCROLL", "SCROLLBAR",
    "RADIOGROUP", "LISTBOXITEM", "LISTBOX", "STATUSBAR", "HIGHLIGHT", "MODEL",
    "DIALOG", "MENU", "POPUPMENU", "CHATDISPLAY", "TEXTAREA", "LISTBUTTON",
    "SIMPLETOP", "SIMPLEFRAME", "SIMPLEGRID", "SIMPLEBUTTON", "SIMPLECHECKBOX",
    "SIMPLESTATUSBAR", "SIMPLEMESSAGEFRAME",
]
FACTORIES = [
    0x6F0775A0, 0x6F077620, 0x6F0776A0, 0x6F077720, 0x6F076820, 0x6F077830,
    0x6F0777B0, 0x6F0768A0, 0x6F076920, 0x6F0769A0, 0x6F076A20, 0x6F076AA0,
    0x6F076B20, 0x6F076BA0, 0x6F076C20, 0x6F076CA0, 0x6F076DA0, 0x6F076D20,
    0x6F076E20, 0x6F076EA0, 0x6F076F20, 0x6F076FA0, 0x6F077020, 0x6F0770A0,
    0x6F077120, 0x6F0771A0, 0x6F077220, 0x6F0772A0, 0x6F077320, 0x6F0773A0,
    0x6F077420, 0x6F0774A0, 0x6F077520,
]
ASM_EXPECT = [
    0x6F092A80, 0x6F092A90, 0x6F092C50, 0x6F092E60, 0x6F092E70, 0x6F092F70,
    0x6F092FD0, 0x6F0932B0, 0x6F093690, 0x6F093730, 0x6F0937D0, 0x6F093A60,
    0x6F093C10, 0x6F093CA0, 0x6F093E40, 0x6F093EF0, 0x6F094010, 0x6F094110,
    0x6F094210, 0x6F0943D0, 0x6F094510, 0x6F0945A0, 0x6F0946D0, 0x6F0947A0,
    0x6F094840, 0x6F094920, 0x6F094960,
    0, 0, 0, 0, 0, 0,
    0x6F0949B0, 0x6F094A00, 0x6F094A80, 0x6F094B50, 0x6F094BA0, 0x6F094BE0,
]
FONTFLAGS = [
    ("FIXEDSIZE", 0x8), ("PASSWORDFIELD", 0x100), ("FIXEDCOLOR", 0x10),
    ("NONPROPORTIONAL", 0x20), ("HIGHLIGHTONMOUSEOVER", 0x200), ("NOWRAP", 0x1),
    ("IGNORECOLORCODES", 0x1000), ("IGNORENEWLINES", 0x2000),
]
FONTFLAGS_TABLE = 0x6F959C98

BAND_FRAME = (0x6F0A0000, 0x6F0B0000)
BAND_FRAME2 = (0x6F0B0000, 0x6F0C0000)
BAND_GLUE = (0x6F280000, 0x6F2F0000)
BAND_INGAME = (0x6F370000, 0x6F3C0000)
# GxuFontUtil 字形带（E-0128 界标 [0x6f0c0000, 0x6f0e4000)）
BAND_FONT = (0x6F0C0000, 0x6F0E4000)


def sha256(p):
    return hashlib.sha256(open(p, "rb").read()).hexdigest()


class PE:
    def __init__(self, path):
        self.b = open(path, "rb").read()
        pe = struct.unpack_from("<I", self.b, 0x3C)[0]
        opt = pe + 24
        self.base = struct.unpack_from("<I", self.b, opt + 28)[0]
        nsec = struct.unpack_from("<H", self.b, pe + 6)[0]
        optsize = struct.unpack_from("<H", self.b, pe + 20)[0]
        self.secs = []
        for i in range(nsec):
            o = opt + optsize + i * 40
            name = self.b[o:o + 8].rstrip(b"\0").decode("latin1")
            vs, v, rs, ra = struct.unpack_from("<IIII", self.b, o + 8)
            self.secs.append((name, v, vs, ra, rs))

    def off(self, va):
        rva = va - self.base
        for _, v, vs, ra, rs in self.secs:
            if v <= rva < v + vs:
                return ra + (rva - v)
        return None

    def u32(self, va):
        o = self.off(va)
        return None if o is None else struct.unpack_from("<I", self.b, o)[0]

    def cstr(self, va, cap=48):
        o = self.off(va)
        if o is None:
            return ""
        return self.b[o:o + cap].split(b"\0")[0].decode("latin1")

    def text(self):
        for name, v, vs, ra, rs in self.secs:
            if name == ".text":
                return self.base + v, ra, rs
        raise RuntimeError(".text not found")


def band_of(va):
    if BAND_FRAME[0] <= va < BAND_FRAME[1]:
        return "frame"
    if BAND_FRAME2[0] <= va < BAND_FRAME2[1]:
        return "frame2"
    if BAND_GLUE[0] <= va < BAND_GLUE[1]:
        return "glue"
    if BAND_INGAME[0] <= va < BAND_INGAME[1]:
        return "ingame"
    return "other"


def mem_avail():
    class MS(ctypes.Structure):
        _fields_ = [("dwLength", wintypes.DWORD), ("dwMemoryLoad", wintypes.DWORD),
                    ("ullTotalPhys", ctypes.c_ulonglong), ("ullAvailPhys", ctypes.c_ulonglong),
                    ("ullTotalPageFile", ctypes.c_ulonglong), ("ullAvailPageFile", ctypes.c_ulonglong),
                    ("ullTotalVirtual", ctypes.c_ulonglong), ("ullAvailVirtual", ctypes.c_ulonglong),
                    ("ullAvailExtendedVirtual", ctypes.c_ulonglong)]
    m = MS()
    m.dwLength = ctypes.sizeof(m)
    ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(m))
    return m.ullAvailPageFile, m.ullAvailVirtual


def main():
    L, A = [], []

    def out(s=""):
        L.append(s)

    def chk(name, cond, detail=""):
        A.append((name, bool(cond), detail))
        return bool(cond)

    pe = PE(GAME)
    start, toff, tsize = pe.text()
    tdata = pe.b[toff:toff + tsize]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    md.skipdata = True

    def dis_func(va, cap=800):
        o = pe.off(va)
        res = []
        for ins in md.disasm(pe.b[o:o + cap], va):
            res.append(ins)
            if ins.mnemonic.startswith("ret"):
                break
        return res

    # ---------------- 单趟 .text 收集 ----------------
    e8_all = collections.defaultdict(list)   # target -> [station]
    ref_asm, ref_tail = [], []
    stores = []                              # (addr, mnemonic, value_or_None, regname, ops)
    store70_imm80, store70_reg = 0, []
    win = []

    def resolve(reg, j):
        """回溯写方：返回 ('imm', v) / ('mem', v) 为可比值，('wr', m) 为传递类，None=窗内无写方。"""
        for k in range(j - 1, -1, -1):
            x = win[k]
            ops = x.operands
            if x.mnemonic in ("call", "jmp") or x.mnemonic.startswith("ret"):
                return None
            if ops and ops[0].type == X86_OP_REG and x.reg_name(ops[0].reg) == reg:
                if x.mnemonic == "mov" and len(ops) == 2:
                    if ops[1].type == X86_OP_IMM:
                        return ("imm", ops[1].imm & 0xFFFFFFFF)
                    if ops[1].type == X86_OP_MEM and ops[1].mem.base == 0 and ops[1].mem.index == 0:
                        o = pe.off(ops[1].mem.disp)
                        return ("mem", None if o is None else struct.unpack_from("<I", pe.b, o)[0])
                    if ops[1].type == X86_OP_REG:
                        return resolve(x.reg_name(ops[1].reg), k)
                if x.mnemonic in ("xor", "sub") and len(ops) == 2 and ops[1].type == X86_OP_REG \
                        and x.reg_name(ops[1].reg) == reg:
                    return ("imm", 0)
                return ("wr", x.mnemonic)
        return None

    for ins in md.disasm(tdata, start):
        if ins.id == 0:
            continue
        ops = ins.operands
        if ins.mnemonic == "call" and ops and ops[0].type == X86_OP_IMM:
            e8_all[ops[0].imm & 0xFFFFFFFF].append(ins.address)
        for op in ops:
            if op.type == X86_OP_MEM and op.mem.base == 0:
                if op.mem.disp == ASM_TABLE:
                    ref_asm.append((ins.address, ins.mnemonic, ins.op_str))
                elif op.mem.disp == ASM_TABLE_TAIL:
                    ref_tail.append((ins.address, ins.mnemonic, ins.op_str))
        if (ins.mnemonic in ("mov", "or", "and") and len(ops) == 2
                and ops[0].type == X86_OP_MEM and ops[0].mem.base != 0
                and ops[0].mem.disp == 0x2C and ops[0].size == 4):
            if ops[1].type == X86_OP_IMM:
                stores.append((ins.address, ("imm", ops[1].imm & 0xFFFFFFFF)))
            elif ops[1].type == X86_OP_REG:
                stores.append((ins.address, resolve(ins.reg_name(ops[1].reg), len(win))))
            else:
                stores.append((ins.address, ("wr", "mem-src")))
        if (ins.mnemonic == "mov" and len(ops) == 2 and ops[0].type == X86_OP_MEM
                and ops[0].mem.base != 0 and ops[0].mem.disp == 0x70 and ops[0].size == 4):
            if ops[1].type == X86_OP_IMM and (ops[1].imm & 0xFFFFFFFF) == 0x80:
                store70_imm80 += 1
            elif ops[1].type == X86_OP_REG:
                store70_reg.append(ins.address)
        win.append(ins)
        if len(win) > 48:
            win.pop(0)

    # ---------------- A 身份 ----------------
    gsha, wsha = sha256(GAME), sha256(WAR3)
    out("== A 身份与工具 ==")
    out("Game.dll sha256 %s" % gsha)
    out("War3.exe sha256 %s" % wsha)
    out("capstone %s / python %s" % (".".join(map(str, capstone.__version__)), sys.version.split()[0]))
    chk("A00", gsha == GAME_SHA256, "Game.dll e04d1716")
    chk("A01", wsha == WAR3_SHA256, "War3.exe 487622df")
    out("")

    # ---------------- B 主表 33 行 ----------------
    out("== B 主表 0x6f956ee8 33 行 {名指针, 工厂}（E-0030/E-0225 序复读） ==")
    name_ok = fac_ok = 0
    for i in range(33):
        nva = pe.u32(MAIN_TABLE + i * 8)
        fac = pe.u32(MAIN_TABLE + i * 8 + 4)
        nm = pe.cstr(nva)
        out("  [%2d] name=%08x %-18s factory=%08x" % (i, nva, nm, fac))
        name_ok += 1 if nm == TYPE_NAMES[i] else 0
        fac_ok += 1 if fac == FACTORIES[i] else 0
        chk("B%02d" % i, nm == TYPE_NAMES[i] and fac == FACTORIES[i], "%s/%08x" % (TYPE_NAMES[i], FACTORIES[i]))
    chk("B-33name", name_ok == 33, "33/33 名")
    chk("B-33fac", fac_ok == 33, "33/33 工厂")
    out("")

    # ---------------- C 工厂 push 字面 = 行号 ----------------
    out("== C 33 工厂 push 字面 = 行号（构造实参=注册槽 id；E-0225 事实①原形） ==")
    lit_ok = 0
    for i in range(33):
        f = FACTORIES[i]
        ins = dis_func(f, 320)
        lit, ctor, site = None, None, None
        for k, x in enumerate(ins):
            ops = x.operands
            if x.mnemonic == "call" and ops and ops[0].type == X86_OP_IMM:
                t = ops[0].imm & 0xFFFFFFFF
                if 0x6F06F000 <= t < 0x6F0C0000:
                    ctor = t
                    for j in range(k - 1, max(-1, k - 5), -1):
                        y = ins[j]
                        yo = y.operands
                        if y.mnemonic == "push" and yo and yo[0].type == X86_OP_IMM:
                            lit = yo[0].imm & 0xFFFFFFFF
                            site = y.address
                            break
                    if lit is not None:
                        break
        out("  [%2d] %-18s factory=%08x ctor=%s lit=%s @%s"
            % (i, TYPE_NAMES[i], f, "None" if ctor is None else "%08x" % ctor,
               lit, "None" if site is None else "%08x" % site))
        ok = (lit == i)
        lit_ok += 1 if ok else 0
        chk("C%02d" % i, ok, "lit=%s == row %d" % (lit, i))
    chk("C-33", lit_ok == 33, "33/33 字面=行号")
    base_b = pe.b[pe.off(BASE_CTOR):pe.off(BASE_CTOR) + 0x90]
    chk("C-base-arg", bytes.fromhex("8b4508") in base_b, "mov eax,[ebp+8] in BASE ctor")
    chk("C-base-store", bytes.fromhex("89472c") in base_b, "mov [edi+0x2c],eax in BASE ctor")
    out("  BASE ctor 0x6f06f570 体内 `8b 45 08` + `89 47 2c` 在档（param_1 → +0x2c）")
    out("")

    # ---------------- D 装配表 39 槽 ----------------
    out("== D 装配分发表 0x6f95a4a0 39 槽 + 0x6f95a524 续段定谳 ==")
    vals = [pe.u32(ASM_TABLE + i * 4) for i in range(39)]
    for i, v in enumerate(vals):
        tag = "空洞" if 27 <= i <= 32 else ("续段（E-0225 未决③ id 空间）" if i >= 33 else "")
        out("  [%2d] %08x %s" % (i, v, tag))
        chk("D%02d" % i, v == ASM_EXPECT[i], "%08x" % ASM_EXPECT[i])
    chk("D-holes", all(vals[i] == 0 for i in range(27, 33)), "[27..32] 恒空")
    chk("D-tail-arith", ASM_TABLE + 0x84 == ASM_TABLE_TAIL and 33 * 4 == 0x84, "0x6f95a524=+0x84")
    out("  基址引用 0x6f95a4a0：%d 站 %s" % (len(ref_asm), ["%08x" % a for a, _, _ in ref_asm]))
    out("  基址引用 0x6f95a524：%d 站" % len(ref_tail))
    chk("D-ref-count", len(ref_asm) == 1, "唯一引用=走查器")
    chk("D-ref-walker", bool(ref_asm) and ref_asm[0][0] == 0x6F095A63, "站 0x6f095a63")
    chk("D-ref-tail-zero", len(ref_tail) == 0, "续段基址零引用")
    wb = pe.b[pe.off(WALKER) + 0x10:pe.off(WALKER) + 0x1A]
    out("  走查器字节 @0x6f095a60: %s" % wb.hex())
    chk("D-walker-bytes", wb == bytes.fromhex("8b462c8b0485a0a4956f"), "mov [esi+0x2c]→[eax*4+表]")
    group = set(ASM_EXPECT[33:39])
    for f in sorted(group):
        cl = sorted(e8_all.get(f, []))
        out("  E8 入边 %08x <- %s" % (f, ["%08x" % a for a in cl] or "无"))
        chk("D-in-%08x" % f, all(any(abs(a - g) < 0x300 for g in group) for a in cl), "入边全在组内")
    # 全镜像数据引用：六段体 VA 作为 dword 只出现在本表对应槽（唯一入口=表）
    for idx, f in enumerate(ASM_EXPECT[33:39], start=33):
        pat = struct.pack("<I", f)
        pos, seen = pe.b.find(pat), []
        while pos != -1 and len(seen) < 8:
            seen.append(pos)
            pos = pe.b.find(pat, pos + 1)
        want_off = pe.off(ASM_TABLE + idx * 4)
        out("  数据引用 %08x -> %d 处 %s" % (f, len(seen), ["off=%x" % p for p in seen]))
        chk("D-only-%08x" % f, seen == [want_off], "仅本表槽 %d" % idx)
    out("")

    # ---------------- E +0x2c 写站 ----------------
    out("== E +0x2c dword 写站全 .text 普查（SIMPLE 运行时 id 33..38 常量源） ==")
    hist = collections.Counter()
    unknown = []
    transfer = []
    for addr, r in stores:
        if r is None:
            unknown.append(addr)
        elif r[0] == "wr":
            transfer.append((addr, r[1]))
        elif r[1] is None:
            transfer.append((addr, "mem-unmapped"))
        else:
            hist[r[1]] += 1
    hits = sorted(v for v in hist if 33 <= v <= 38)
    out("  写站总数 %d；可比值分布（升序前 20）：%s"
        % (len(stores), [(hex(k), hist[k]) for k in sorted(hist)][:20]))
    out("  传递类写站 %d；窗内无写方（跨调用/边界）%d" % (len(transfer), len(unknown)))
    for a, m in transfer:
        out("    transfer %08x (%s, band=%s)" % (a, m, band_of(a)))
    for a in unknown:
        out("    nosrc    %08x (band=%s)" % (a, band_of(a)))
    chk("E-total", len(stores) > 600, "写站 %d" % len(stores))
    chk("E-no-338", not hits, "可比值无 33..38（立即数+常量装载全覆盖）")
    chk("E-transfer", len(transfer) + len(unknown) < 400,
        "传递/无源 %d 站逐址列摘要" % (len(transfer) + len(unknown)))
    out("")

    # ---------------- F 42 站 ----------------
    out("== F FUN_6f0a9560 E8 站全普查（E-0168 事实⑤ / E-0188 事实②） ==")
    stations = sorted(e8_all.get(TEXT_WRAPPER, []))
    bands = collections.Counter(band_of(a) for a in stations)
    out("  站数 %d；带分布 %s" % (len(stations), dict(sorted(bands.items()))))
    for a in stations:
        out("    %08x %s" % (a, band_of(a)))
    chk("F-42", len(stations) == 42, "42 站")
    chk("F-band-frame", bands["frame"] == 6, "帧带低半 6")
    chk("F-band-frame2", bands.get("frame2", 0) == 3, "帧带高半 3")
    chk("F-band-glue", bands["glue"] == 29, "glue 带 29")
    chk("F-band-ingame", bands["ingame"] == 4, "对局内带 4")
    out("  宿主级 38 见 E-0188 事实②（Ghidra 边界；本件只钉站集合与带分布）")
    out("")

    # ---------------- G |c 末色探针宿主 ----------------
    out("== G FUN_6f0cef10 唯一 caller 与宿主 FUN_6f0b6520 调用形 ==")
    cef = sorted(e8_all.get(LAST_COLOR_PROBE, []))
    out("  E8 站 %s" % ["%08x" % a for a in cef])
    chk("G-unique", cef == [0x6F0B66CD], "恰 1 站 0x6f0b66cd")
    body = dis_func(LINE_RING_HOST, 0x340)
    callees = [x.operands[0].imm & 0xFFFFFFFF for x in body
               if x.mnemonic == "call" and x.operands[0].type == X86_OP_IMM]
    want = [0x6F0999D0, 0x6F0999B0, 0x6F17FC20, 0x6F0CEEA0, 0x6F120634, 0x6F12063A]
    out("  宿主体 E8 目标（升序去重）：%s" % ["%08x" % v for v in sorted(set(callees))])
    chk("G-host-span", 0x6F0B6520 <= 0x6F0B66CD < 0x6F0B6846, "站落宿主体域")
    for v in want:
        chk("G-callee-%08x" % v, v in callees, "体内直调")
    chk("G-head", pe.b[pe.off(LINE_RING_HOST):pe.off(LINE_RING_HOST) + 3] == bytes.fromhex("558bec"),
        "宿主头 55 8b ec")
    out("")

    # ---------------- H FontFlags / 0x80 ----------------
    out("== H FontFlags 八名表与 +0x70 位 0x80 写面复核（E-0111③ / E-0220） ==")
    for i, (nm, bit) in enumerate(FONTFLAGS):
        nva = pe.u32(FONTFLAGS_TABLE + i * 8)
        got = pe.cstr(nva)
        val = pe.u32(FONTFLAGS_TABLE + i * 8 + 4)
        out("  [%d] %-22s name=%08x bit=%s" % (i, got, nva, hex(val)))
        chk("H%02d" % i, got == nm and val == bit, "%s=%s" % (nm, hex(bit)))
    bits = [pe.u32(FONTFLAGS_TABLE + i * 8 + 4) for i in range(8)]
    chk("H-no80", 0x80 not in bits, "八名表无 0x80")
    b70 = pe.b[pe.off(0x6F0D6650):pe.off(0x6F0D6650) + 0x300]
    chk("H-test80", bytes.fromhex("f6407080") in b70, "TEST byte [reg+0x70],0x80")
    out("  [reg+0x70] 立即数 0x80 写站 %d；寄存器形写站（全镜像）%d 站，字形带内 %s"
        % (store70_imm80, len(store70_reg),
           ["%08x" % a for a in store70_reg if BAND_FONT[0] <= a < BAND_FONT[1]]))
    chk("H-imm80-zero", store70_imm80 == 0, "立即数 0x80 零站")
    font70 = [a for a in store70_reg if BAND_FONT[0] <= a < BAND_FONT[1]]
    chk("H-reg70-one", font70 == [0x6F0DA6CA], "字形带寄存器形唯一站=E-0220 原锚")
    out("")

    # ---------------- I 执行台小向量 ----------------
    out("== I 执行台小向量：走查器索引读取（2 指令 × 4 向量） ==")
    avail_pf, avail_virt = mem_avail()
    print("mem: AvailPageFile=%.2f GB / AvailVirtual=%.2f GB (threshold 10GB)"
          % (avail_pf / 2**30, avail_virt / 2**30))
    out("  提交余量门槛：≥10GB %s（读数属机器状态，不入摘要）"
        % ("PASS" if avail_pf >= 10 * 2**30 else "SKIP"))
    if avail_pf < 10 * 2**30:
        out("  SKIP：可用提交余量 < 10GB（执行台纪律）")
        chk("I-guard", True, "skip-by-guard")
    else:
        import unicorn
        code_va, struct_va = 0x01000000, 0x02000000
        snippet = pe.b[pe.off(0x6F095A60):pe.off(0x6F095A60) + 0x0A]
        expect = {1: ASM_EXPECT[1], 20: ASM_EXPECT[20], 27: 0, 33: ASM_EXPECT[33]}
        for rid, want_v in sorted(expect.items()):
            uc = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_32)
            uc.mem_map(code_va, 0x1000)
            uc.mem_write(code_va, snippet)
            uc.mem_map(struct_va, 0x1000)
            uc.mem_write(struct_va + 0x2C, struct.pack("<I", rid))
            uc.mem_map(ASM_TABLE & 0xFFFFF000, 0x1000)
            uc.mem_write(ASM_TABLE, b"".join(struct.pack("<I", v) for v in vals))
            uc.reg_write(unicorn.x86_const.UC_X86_REG_ESI, struct_va)
            uc.emu_start(code_va, code_va + len(snippet), count=2)
            eax = uc.reg_read(unicorn.x86_const.UC_X86_REG_EAX) & 0xFFFFFFFF
            out("  id=%2d -> eax=%08x（期望 %08x）" % (rid, eax, want_v))
            chk("I-id%02d" % rid, eax == want_v, "索引读取")
    out("")

    # ---------------- J 差距面 ----------------
    out("== J 与产品 fdf::registry / fdf::instantiate 落码面差距（只登记） ==")
    out("  已落码：ASSEMBLY_DISPATCH_TABLE_VALUES[39]/ASSEMBLY_WALKER/ENTRY_OFF=0x2c")
    out("    /runtime_id_of_registration/WRAPPER_TABLE[39]（registry/factory_targets.rs）。")
    out("  差距 1：装配表逐槽『型名』未落（值表有槽无名字段）——本件 B/C/D 给出索引")
    out("    同一性链：0..26 = 主表行号型名；27..32 空洞=SIMPLE 六型无专属装填体。")
    out("  差距 2：[33..38] 六段阶梯体（CSimple* 装填体：0x6f0949b0 基段，其余逐级")
    out("    叠调）语义未建模；入口 id 33..38 的 +0x2c 静态写方为零（本件 E 节）——")
    out("    runtime_id_of_registration 维持『表几何强推断』，不得升级为已证。")
    out("  差距 3：SIMPLE 族 FDF 型（27..32）装配空洞未在 instantiate 侧显式登记")
    out("    （承载=各型包装自建；写码窗按需补登记面，不改行为）。")
    out("  差距 4：|c 末色探针宿主=CTextArea 行串成串体（E-0325 事实⑦面），不属 fdf")
    out("    域；产品消费方为 game_hud/menuflow 文本面，fdf 侧无需建模。")
    out("")

    K = sum(1 for _, ok, _ in A if ok)
    P = len(A)
    head = ["断言: %d/%d PASS" % (K, P), ""]
    head += ["  [%s] %s %s" % ("PASS" if ok else "FAIL", n, d) for n, ok, d in A]
    head += [""]
    text = "\n".join(head + L) + "\n"
    h = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print("断言 %d/%d PASS" % (K, P))
    print("probe_output_sha256=%s" % h)
    if K != P:
        for n, ok, d in A:
            if not ok:
                print("FAIL %s %s" % (n, d))
    if "--write" in sys.argv:
        if K != P:
            print("自检未全过，拒写")
            return 3
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("summary -> %s" % SUMMARY)
    if "--check" in sys.argv:
        if not os.path.exists(SUMMARY):
            print("CHECK: 摘要缺失")
            return 1
        old = open(SUMMARY, encoding="utf-8").read()
        same = hashlib.sha256(old.encode("utf-8")).hexdigest() == h
        print("DOUBLE-RUN:", "ALL-MATCH" if same else "MISMATCH")
        return 0 if same else 1
    if "--write" not in sys.argv and "--check" not in sys.argv:
        print(text)
    return 0 if K == P else 1


if __name__ == "__main__":
    sys.exit(main())
