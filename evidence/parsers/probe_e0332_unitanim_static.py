#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0332_unitanim_static.py — E-0332 单位动画链·字节面探针 v1（2026-12-04 UANIM-EV 取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝基准 e04d1716…09d0c3a）。只读盘面、零 REA job、
零 War3.exe 启动／attach、零 crates\\ 触碰。
通道：capstone 自函数入口线性解码的逐指令 pins；E8／E9 rel32 与全镜像 dword 引用扫描；虚表／RTTI 读取；
      「写 [reg+0x28] 立即数」与「call [reg+0x8c]／[reg+0x90]／mov r,[r+0x8c]」两种编码形的字节扫描。
函数归属：入口表＝16 字节对齐 ∧〔被 E8 引用 ∨ 非 .text 节内有 dword 指向它 ∨ 其前 ≥2 个 int3〕（E9 尾跳目标不单独成入口——函数体内的 16 对齐
      转移目标会裂函数），另加本窗逐体核过的尾跳链接入口（JASS native 以立即数注册、无 E8 引用）；站点归属以「自入口线性解码恰落该地址」为准。
用法：python -I probe_e0332_unitanim_static.py [--write | --check]
      默认只打印；--write 断言全过后写 evidence/summaries/e0332-unitanim-static.txt；--check 与在档摘要逐字节比对。
"""
import bisect
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0332-unitanim-static.txt")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
OUT, COUNT = [], [0, 0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say(("PASS " if ok else "FAIL ") + what)
    return ok


class Bin:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        d = self.data
        pe = struct.unpack_from("<I", d, 0x3C)[0]
        nsec = struct.unpack_from("<H", d, pe + 6)[0]
        optsz = struct.unpack_from("<H", d, pe + 20)[0]
        self.base = struct.unpack_from("<I", d, pe + 24 + 28)[0]
        tbl = pe + 24 + optsz
        self.secs = []
        for i in range(nsec):
            s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
            name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
            vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
            self.secs.append((name, self.base + va, vsize, raw, rsize))
        self.tva, self.traw = self.secs[0][1], self.secs[0][3]
        self.tbuf = d[self.traw:self.traw + min(self.secs[0][2], self.secs[0][4])]
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.entries = None
        self.e9_targets = set()

    def read(self, va, n):
        for name, sva, vsize, raw, rsize in self.secs:
            if sva <= va < sva + min(vsize, rsize):
                return self.data[raw + va - sva:raw + va - sva + n]
        raise SystemExit("VA 0x%x 不在任何节内" % va)

    def u32(self, va):
        return struct.unpack("<I", self.read(va, 4))[0]

    def f32(self, va):
        return struct.unpack("<f", self.read(va, 4))[0]

    def cstr(self, va):
        b = self.read(va, 256)
        return b.split(b"\0", 1)[0].decode("latin-1")

    def disasm(self, va, n, stop_ret=True):
        code = self.read(va, n)
        out = []
        for i in self.md.disasm(code, va):
            out.append((i.address, ("%s %s" % (i.mnemonic, i.op_str)).strip()))
            if stop_ret and i.mnemonic == "ret":
                nxt = code[i.address - va + i.size:i.address - va + i.size + 3]
                if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                    break
        return out

    def build_entries(self):
        if self.entries is not None:
            return self.entries
        tva, buf = self.tva, self.tbuf
        cand = set()
        for op in (0xE8, 0xE9):
            i = buf.find(bytes([op]))
            while i >= 0:
                if i + 5 <= len(buf):
                    t = tva + i + 5 + struct.unpack_from("<i", buf, i + 1)[0]
                    if tva <= t < tva + len(buf):
                        (cand if op == 0xE8 else self.e9_targets).add(t)
                i = buf.find(bytes([op]), i + 1)
        for name, sva, vsize, raw, rsize in self.secs:
            if name == ".text":
                continue
            blob = self.data[raw:raw + min(vsize, rsize)]
            for k in range(len(blob) - 3):
                v = struct.unpack_from("<I", blob, k)[0]
                if tva <= v < tva + len(buf):
                    cand.add(v)
        ent = {t for t in cand if t % 16 == 0}
        ent |= {tva + i for i in range(2, len(buf) - 1) if (tva + i) % 16 == 0 and buf[i - 2:i] == b"\xcc\xcc"}
        ent |= EXTRA_ENTRIES
        self.entries = sorted(ent)
        return self.entries

    def func_of(self, site):
        ent = self.build_entries()
        k = bisect.bisect_right(ent, site) - 1
        return ent[k] if k >= 0 else None

    def rel_sites(self, target):
        """E8／E9 rel32 指向 target 的全部站点 [(站, 类型, 宿主入口)]。"""
        tva, buf = self.tva, self.tbuf
        res = []
        for op, kind in ((0xE8, "call"), (0xE9, "jmp")):
            i = buf.find(bytes([op]))
            while i >= 0:
                if i + 5 <= len(buf) and tva + i + 5 + struct.unpack_from("<i", buf, i + 1)[0] == target:
                    res.append((tva + i, kind, self.func_of(tva + i)))
                i = buf.find(bytes([op]), i + 1)
        return sorted(res)

    def dword_refs(self, target):
        """全镜像 dword 等于 target 的位置 [(地址, 节)]。"""
        key = struct.pack("<I", target)
        res = []
        for name, sva, vsize, raw, rsize in self.secs:
            blob = self.data[raw:raw + min(vsize, rsize)]
            i = blob.find(key)
            while i >= 0:
                res.append((sva + i, name))
                i = blob.find(key, i + 1)
        return sorted(res)

    def vtable_of(self, slot):
        """槽位地址 → (虚表基, RTTI 类名, 槽偏移)；找不到返回 None。"""
        for back in range(0, 0x2000, 4):
            b = slot - back
            if b % 4:
                continue
            try:
                col = self.u32(b - 4)
                if self.u32(col) not in (0, 1):
                    continue
                nm = self.cstr(self.u32(col + 12) + 8)
            except SystemExit:
                continue
            if nm.startswith(".?A"):
                return b, nm, slot - b
        return None


# 本窗逐体核过、但不满足入口表通用规则的入口（JASS native 以立即数注册、尾跳链接、无 int3 填充）
EXTRA_ENTRIES = {0x6F183970, 0x6F186D60, 0x6F186D40, 0x6F322E40, 0x6F1F7230, 0x6F1F7250, 0x6F1F26F0, 0x6F1F73C0, 0x6F1DA540, 0x6F1F84B0, 0x6F12FA10, 0x6F777B50}


def pins(b, entry, table, title):
    """逐指令 pins：自入口线性解码，各站指令文本须与钉值逐字相同。"""
    ins = dict(b.disasm(entry, 0x1800, stop_ret=False))
    bad = [(a, t, ins.get(a)) for a, t in table if ins.get(a) != t]
    return check(not bad, "%s：%d 条 pins 逐字相同（入口 0x%08x）%s" % (title, len(table), entry, "" if not bad else " 不符=%r" % bad[:4]))


def scan_modrm_disp(b, disp, preds):
    """全 .text 扫「grp1／mov 立即数到 [reg+disp]」：opcode 0x81／0x83／0xC7，disp8 与 disp32 两形。"""
    tva, buf = b.tva, b.tbuf
    out = []
    for i in range(len(buf) - 10):
        op = buf[i]
        if op not in (0x81, 0x83, 0xC7):
            continue
        m = buf[i + 1]
        mod, rm = m >> 6, m & 7
        if mod == 3 or (mod == 0 and rm == 5) or rm == 4:
            continue
        p = i + 2
        if mod == 1:
            d = struct.unpack_from("<b", buf, p)[0]
            p += 1
        elif mod == 2:
            d = struct.unpack_from("<i", buf, p)[0]
            p += 4
        else:
            d = 0
        if d != disp:
            continue
        imm = struct.unpack_from("<b", buf, p)[0] & 0xFFFFFFFF if op == 0x83 else struct.unpack_from("<I", buf, p)[0]
        reg = (m >> 3) & 7
        kind = "mov" if op == 0xC7 else {0: "add", 1: "or", 2: "adc", 3: "sbb", 4: "and", 5: "sub", 6: "xor", 7: "cmp"}[reg]
        if preds(kind, imm):
            out.append((tva + i, kind, imm, "eax ecx edx ebx esp ebp esi edi".split()[rm]))
    return out


def scan_vcall(b, disp):
    """call [reg+disp]（ff /2，disp8 与 disp32 两形）全 .text 站点。"""
    tva, buf = b.tva, b.tbuf
    res = []
    for i in range(len(buf) - 6):
        if buf[i] != 0xFF or ((buf[i + 1] >> 3) & 7) != 2:
            continue
        m = buf[i + 1]
        mod, rm = m >> 6, m & 7
        if mod == 3 or rm == 4:
            continue
        p = i + 2
        if mod == 1:
            d = struct.unpack_from("<b", buf, p)[0]
        elif mod == 2:
            d = struct.unpack_from("<i", buf, p)[0]
        else:
            d = 0
        if d == disp:
            res.append(tva + i)
    return res


def args_before(b, site, limit=12):
    """站点前的实参形（自所属入口线性解码；遇上一 call／ret／转移即止）：push 的操作数序列（按出现序）。"""
    ent = b.func_of(site)
    ins = b.disasm(ent, site - ent + 16, stop_ret=False)
    k = bisect.bisect_right([a for a, _ in ins], site) - 1
    seq = []
    for a, t in ins[max(0, k - limit):k]:
        mn, _, op = t.partition(" ")
        if mn in ("call", "ret", "jmp") or mn.startswith("j"):
            seq = []
            continue
        if mn == "push":
            seq.append(op)
    return ent, seq


# ═══════════════════ 逐指令 pins（站, 指令文本；文本取 capstone 5.0.7 实际输出） ═══════════════════
PINS = {
    # —— 单位侧入口族（CUnit vt+0x8c／+0x90 与七体漏斗）——
    0x6F67BB90: [(0x6F67BB93, "cmp dword ptr [ebp + 0x10], 0"), (0x6F67BB9E, "call dword ptr [eax + 0x98]"), (0x6F67BBA4, "push dword ptr [ebp + 0xc]"),
                 (0x6F67BBA7, "mov eax, dword ptr [ebp + 8]"), (0x6F67BBAA, "lea ecx, [esi + 0x2e0]"), (0x6F67BBB0, "mov dword ptr [ecx], eax"),
                 (0x6F67BBB2, "push dword ptr [esi + 0x2d8]"), (0x6F67BBB8, "push ecx"), (0x6F67BBB9, "mov ecx, esi"), (0x6F67BBBB, "call 0x6f6a0ae0"),
                 (0x6F67BBC2, "ret 0xc")],
    0x6F675E90: [(0x6F675E9E, "call dword ptr [eax + 0x98]"), (0x6F675EA7, "lea ecx, [esi + 0x2e0]"), (0x6F675EAD, "mov dword ptr [ecx], eax"),
                 (0x6F675EAF, "mov eax, dword ptr [ebp + 0xc]"), (0x6F675EB2, "or eax, 1"), (0x6F675EB6, "push dword ptr [esi + 0x2d8]"),
                 (0x6F675EBF, "call 0x6f6a0ae0"), (0x6F675EC6, "ret 0xc")],
    0x6F6A0AE0: [(0x6F6A0AE3, "mov ecx, dword ptr [ecx + 0x28]"), (0x6F6A0AEA, "push dword ptr [ebp + 0x10]"), (0x6F6A0AED, "mov edx, dword ptr [ebp + 8]"),
                 (0x6F6A0AF0, "push dword ptr [ebp + 0xc]"), (0x6F6A0AF3, "call 0x6f186590"), (0x6F6A0AFC, "fldz"), (0x6F6A0AFF, "ret 0xc")],
    0x6F668DB0: [(0x6F668DB0, "cmp dword ptr [ecx + 0x2d8], 0"), (0x6F668DB9, "mov eax, dword ptr [ecx + 0x2e0]"), (0x6F668DC0, "xor eax, eax")],
    0x6F64C440: [(0x6F64C444, "mov esi, dword ptr [ecx + 0x2d8]"), (0x6F64C454, "lea eax, [ecx + 0x2e0]"), (0x6F64C460, "cmp dword ptr [eax], edi"),
                 (0x6F64C46C, "cmp esi, 6"), (0x6F64C471, "lea eax, [esi + 1]"), (0x6F64C474, "mov dword ptr [ecx + 0x2d8], eax"), (0x6F64C47A, "mov eax, 1"),
                 (0x6F64C47F, "mov dword ptr [ecx + esi*4 + 0x2e0], edi"), (0x6F64C48D, "xor eax, eax"), (0x6F64C491, "ret 4")],
    0x6F6776C0: [(0x6F6776C7, "mov edx, 1"), (0x6F6776CC, "mov esi, dword ptr [edi + 0x2d8]"), (0x6F6776D2, "cmp esi, edx"), (0x6F6776D9, "lea eax, [edi + 0x2e4]"),
                 (0x6F6776E0, "cmp ecx, dword ptr [eax]"), (0x6F6776F4, "lea eax, [esi - 1]"), (0x6F6776F7, "mov dword ptr [edi + 0x2d8], eax"),
                 (0x6F6776FD, "mov eax, dword ptr [edi + eax*4 + 0x2e0]"), (0x6F677704, "mov dword ptr [edi + edx*4 + 0x2e0], eax"),
                 (0x6F67770B, "mov eax, 1"), (0x6F677713, "ret 4")],
    0x6F67F060: [(0x6F67F0BB, "mov dword ptr [ecx + 0x2d8], 1"), (0x6F67F0C5, "mov dword ptr [ecx + 0x300], 0x3f800000")],
    0x6F643580: [(0x6F6435D1, "mov dword ptr [esi], 0x6fa4a704"), (0x6F643B4B, "mov dword ptr [esi + 0x2dc], 6"), (0x6F643BBA, "call 0x6f67f060")],
    0x6F6A0AD0: [(0x6F6A0AD0, "mov eax, dword ptr [ecx + 0x28]"), (0x6F6A0AD3, "ret")],
    0x6F677DD0: [(0x6F677DD3, "mov edx, 8"), (0x6F677DD8, "mov ecx, dword ptr [ebx + 0x28]"), (0x6F677DDB, "call 0x6f18ead0"), (0x6F677DE0, "cmp eax, -2"),
                 (0x6F677DE6, "mov esi, dword ptr [ebx + 0x2e0]"), (0x6F677DEF, "lea edi, [ebx + 0x2e0]"), (0x6F677DF5, "mov dword ptr [edi], eax"),
                 (0x6F677DF7, "push 0x1000"), (0x6F677DFC, "push dword ptr [ebx + 0x2d8]"), (0x6F677E03, "call 0x6f6a0ae0"), (0x6F677E08, "mov dword ptr [edi], esi")],
    0x6F6A1120: [(0x6F6A112E, "call dword ptr [eax + 0x98]"), (0x6F6A1139, "or eax, 1"), (0x6F6A113D, "push 1"), (0x6F6A113F, "lea eax, [ebp + 8]"),
                 (0x6F6A1143, "call 0x6f6a0ae0"), (0x6F6A114A, "ret 0xc")],
    0x6F6A11C0: [(0x6F6A11CE, "call dword ptr [eax + 0x98]"), (0x6F6A11D4, "push dword ptr [ebp + 0xc]"), (0x6F6A11D7, "lea eax, [ebp + 8]"), (0x6F6A11DC, "push 1"),
                 (0x6F6A11DF, "call 0x6f6a0ae0"), (0x6F6A11E6, "ret 0xc")],
    0x6F6BBCC0: [(0x6F6BBCF8, "call dword ptr [eax + 0x98]"), (0x6F6BBD04, "mov ebx, 1"), (0x6F6BBD0F, "mov dword ptr [ebp - 0x2c], 6"), (0x6F6BBDCA, "call 0x6f323070"),
                 (0x6F6BBDE9, "call 0x6f323040"), (0x6F6BBE02, "or eax, 1"), (0x6F6BBE06, "push ebx"), (0x6F6BBE0B, "call 0x6f6a0ae0"), (0x6F6BBE47, "ret 0xc")],
    0x6F6BC3B0: [(0x6F6BC3E8, "call dword ptr [eax + 0x98]"), (0x6F6BC3F4, "mov ebx, 1"), (0x6F6BC3FF, "mov dword ptr [ebp - 0x2c], 6"), (0x6F6BC4F7, "call 0x6f6a0ae0"),
                 (0x6F6BC533, "ret 0xc")],
    # —— 单位动画标签词表 ——
    0x6F6A7700: [(0x6F6A7700, "mov eax, dword ptr [0x6fbed148]"), (0x6F6A7709, "mov ecx, 0x6f95a550"), (0x6F6A770E, "call 0x6f18e390"), (0x6F6A7713, "mov dword ptr [0x6fbed148], eax"),
                 (0x6F6A7718, "call 0x6f6a6f50")],
    0x6F6A6EF0: [(0x6F6A6EF2, "mov edi, edx"), (0x6F6A6EF6, "call 0x6f6a7700"), (0x6F6A6EFF, "call 0x6f18e3e0"), (0x6F6A6F04, "cmp eax, -1"), (0x6F6A6F07, "cmovne edi, eax"), (0x6F6A6F0A, "mov eax, edi")],
    0x6F18E490: [(0x6F18E4E3, "mov eax, dword ptr [ebp + 8]"), (0x6F18E4E7, "mov dword ptr [esi + 0x18], eax"), (0x6F18E4ED, "ret 4")],
    0x6F18E3E0: [(0x6F18E3E4, "call 0x6f18e000"), (0x6F18E3ED, "or eax, 0xffffffff"), (0x6F18E3F1, "mov eax, dword ptr [eax + 0x18]")],
    0x6F338420: [(0x6F3388FB, "mov edx, 4"), (0x6F338902, "call 0x6f6a6ef0"), (0x6F338907, "mov dword ptr [edi], eax")],
    0x6F338A20: [(0x6F338E55, "mov edx, 4"), (0x6F338E5C, "call 0x6f6a6ef0"), (0x6F338E61, "mov dword ptr [edi], eax"), (0x6F338EEC, "call 0x6f6a6ef0")],
    # —— JASS native 五件与共核 ——
    0x6F1F7230: [(0x6F1F7239, "push 0"), (0x6F1F723B, "call 0x6f1f7280")],
    0x6F1F26F0: [(0x6F1F26F9, "push 2"), (0x6F1F26FB, "call 0x6f1f7280")],
    0x6F1F73C0: [(0x6F1F73C3, "dec dword ptr [ebp + 0x10]"), (0x6F1F73C6, "mov eax, 0x10"), (0x6F1F73CB, "jne 0x6f1f73d2"), (0x6F1F73CD, "mov eax, 0x20"),
                 (0x6F1F73D8, "push eax"), (0x6F1F73D9, "call 0x6f1f7280")],
    0x6F1F7250: [(0x6F1F7256, "call 0x6f1d1550"), (0x6F1F7261, "call 0x6f6a0ad0"), (0x6F1F726A, "mov edx, dword ptr [ebp + 0xc]"), (0x6F1F726F, "push 0"),
                 (0x6F1F7271, "call 0x6f186820")],
    0x6F1F7280: [(0x6F1F72AA, "call 0x6f1d1550"), (0x6F1F72BB, "call 0x6f6a0ad0"), (0x6F1F72F3, "call 0x6f1f84b0"), (0x6F1F72FB, "test edi, edi"), (0x6F1F72FD, "je 0x6f1f738c"),
                 (0x6F1F730B, "call 0x6f322e40"), (0x6F1F7367, "call 0x6f322e10"), (0x6F1F736C, "mov dword ptr [esi], eax"), (0x6F1F737A, "push dword ptr [ebp + 8]"),
                 (0x6F1F7383, "call 0x6f186590"), (0x6F1F73B3, "ret 4")],
    0x6F1F84B0: [(0x6F1F84C3, "call 0x6f0516f0"), (0x6F1F84EB, "push 0x6f965c00"), (0x6F1F84FA, "call 0x6f12068e"), (0x6F1F84FF, "mov edx, 4"), (0x6F1F8507, "call 0x6f6a6ef0"),
                 (0x6F1F850E, "cmp ebx, -1"), (0x6F1F8511, "je 0x6f1f8579"), (0x6F1F8577, "mov dword ptr [edx], ebx")],
    0x6F1DA540: [(0x6F1DA558, "call 0x6f1d1550"), (0x6F1DA565, "call 0x6f0516f0"), (0x6F1DA57C, "push 0x6f965c00"), (0x6F1DA58B, "call 0x6f12068e"), (0x6F1DA590, "mov edx, 4"),
                 (0x6F1DA598, "call 0x6f6a6ef0"), (0x6F1DA5A4, "call 0x6f64c440"), (0x6F1DA5AB, "call 0x6f6776c0"), (0x6F1DA5B8, "call 0x6f668db0"),
                 (0x6F1DA5BE, "mov eax, dword ptr [esi + 0x8c]"), (0x6F1DA5C6, "call eax"), (0x6F1DA5E1, "ret")],
    0x6F0516F0: [(0x6F0516F0, "mov eax, dword ptr [ecx + 8]"), (0x6F0516F7, "mov eax, dword ptr [eax + 0x1c]")],
    0x6F322E40: [(0x6F322E40, "mov edx, 0x6f98aaa4"), (0x6F322E45, "call 0x6f327020"), (0x6F322E4F, "mov eax, dword ptr [eax + 0x100]")],
    0x6F322E10: [(0x6F322E13, "mov edx, 0x6f98aaf4"), (0x6F322E18, "call 0x6f327020"), (0x6F322E21, "mov ecx, dword ptr [eax + 0x100]"), (0x6F322E2B, "mov eax, dword ptr [eax + 0x104]"),
                 (0x6F322E31, "dec ecx"), (0x6F322E32, "cmp ecx, esi"), (0x6F322E34, "cmovb esi, ecx"), (0x6F322E37, "mov eax, dword ptr [eax + esi*4]")],
    # —— 精灵建立与旗标 ——
    0x6F1850D0: [(0x6F1850F8, "test ecx, ecx"), (0x6F1850FA, "je 0x6f185158"), (0x6F185103, "mov ecx, 0x6fbe3d88"), (0x6F185108, "call 0x6f04d150"), (0x6F185122, "call 0x6f180800"),
                 (0x6F185127, "mov dword ptr [esi], 0x6f96485c"), (0x6F18515F, "mov ecx, 0x6fbe3d9c"), (0x6F185164, "call 0x6f04d150"), (0x6F185171, "call 0x6f180770"),
                 (0x6F18517B, "mov dword ptr [esi], 0x6f9648d4")],
    0x6F180800: [(0x6F180837, "mov dword ptr [esi], 0x6f96466c"), (0x6F180892, "mov dword ptr [esi + 0x28], 0"), (0x6F180899, "mov dword ptr [esi + 0x2c], 0xfffffffe"),
                 (0x6F1808A7, "mov word ptr [esi + 0x34], 0"), (0x6F1808CD, "mov dword ptr [esi], 0x6f9647bc"), (0x6F180B33, "or dword ptr [ecx + 0x28], 0x400000")],
    0x6F6A0D80: [(0x6F6A0DA4, "cmp dword ptr [esi + 0x28], 0"), (0x6F6A0DAA, "mov ecx, dword ptr [ebx + 0x20]"), (0x6F6A0DAD, "call 0x6f1850d0"), (0x6F6A0DB2, "mov dword ptr [esi + 0x28], eax"),
                 (0x6F6A0DF7, "call 0x6f6a1230"), (0x6F6A0DFF, "mov edx, 1"), (0x6F6A0E04, "call 0x6f186500"), (0x6F6A0E0C, "mov edx, 5"), (0x6F6A0E11, "call 0x6f1870f0"),
                 (0x6F6A0E6A, "mov edx, 0x3000000"), (0x6F6A0E6F, "push 1"), (0x6F6A0E71, "call 0x6f186d40"), (0x6F6A0E79, "mov edx, 7"), (0x6F6A0E7E, "push 1"),
                 (0x6F6A0E80, "call 0x6f186f80"), (0x6F6A0E8F, "mov eax, dword ptr [eax + 0x8c]"), (0x6F6A0E95, "call eax"), (0x6F6A0EA1, "mov eax, dword ptr [eax + 0x90]"),
                 (0x6F6A0EA9, "call eax"), (0x6F6A0F51, "ret 4")],
    0x6F6A0F60: [(0x6F6A0F6D, "mov ecx, 1"), (0x6F6A0F72, "call 0x6f1850d0"), (0x6F6A0F77, "mov dword ptr [esi + 0x28], eax"), (0x6F6A0FC4, "mov edx, 0x3000000"), (0x6F6A0FCB, "call 0x6f186d40"),
                 (0x6F6A0FD3, "mov edx, 7"), (0x6F6A0FDA, "call 0x6f186f80"), (0x6F6A0FE2, "mov edx, 1"), (0x6F6A0FE7, "call 0x6f186500"), (0x6F6A0FF6, "mov eax, dword ptr [eax + 0x8c]"),
                 (0x6F6A0FFC, "call eax"), (0x6F6A1008, "mov eax, dword ptr [eax + 0x90]"), (0x6F6A1010, "call eax"), (0x6F6A1017, "ret 8")],
    0x6F634EF0: [(0x6F634F05, "mov dword ptr [ebx + 0x30], eax"), (0x6F634F21, "call dword ptr [edx + 0xd8]"), (0x6F634F2A, "call 0x6f6a0d80")],
    0x6F186500: [(0x6F186500, "test edx, edx"), (0x6F186504, "or dword ptr [ecx + 0x28], 0x40000"), (0x6F18650C, "and dword ptr [ecx + 0x28], 0xfffbffff")],
    0x6F186E70: [(0x6F186E70, "test edx, edx"), (0x6F186E74, "or dword ptr [ecx + 0x28], 0x20000"), (0x6F186E7C, "and dword ptr [ecx + 0x28], 0xfffdffff")],
    0x6F186F80: [(0x6F186F83, "cmp dword ptr [ebp + 8], 0"), (0x6F186F87, "movzx eax, dx"), (0x6F186F8C, "or dword ptr [ecx + 0x28], eax"), (0x6F186F90, "ret 4"), (0x6F186F93, "not eax"),
                 (0x6F186F95, "and dword ptr [ecx + 0x28], eax")],
    0x6F186D40: [(0x6F186D43, "and edx, 0xff000000"), (0x6F186D4F, "or dword ptr [ecx + 0x28], edx"), (0x6F186D53, "ret 4")],
    0x6F1870F0: [(0x6F1870F4, "cmp dword ptr [ecx + 0x20], 0"), (0x6F187131, "cmp dword ptr [ecx + eax*4], edi"), (0x6F18713E, "call 0x6f12f6a0")],
    0x6F12F6A0: [(0x6F12F6A0, "mov ecx, dword ptr [ecx + 0x98]"), (0x6F12F6AD, "jmp 0x6f778080")],
    0x6F778080: [(0x6F77808A, "movzx eax, byte ptr [eax + ecx*4 + 8]"), (0x6F77809A, "imul ecx, eax, 0x8c"), (0x6F7780A4, "or dword ptr [ecx + eax + 0xc], 2")],
}
PINS_TITLES = {
    0x6F67BB90: "CUnit vt+0x8c 体 FUN_6f67bb90", 0x6F675E90: "CUnit vt+0x90 体 FUN_6f675e90", 0x6F6A0AE0: "漏斗 FUN_6f6a0ae0", 0x6F668DB0: "主标签读取体 FUN_6f668db0",
    0x6F64C440: "加标签体 FUN_6f64c440", 0x6F6776C0: "撤标签体 FUN_6f6776c0", 0x6F67F060: "CUnit 尾段初始化 FUN_6f67f060", 0x6F643580: "CUnit 构造 FUN_6f643580",
    0x6F6A0AD0: "精灵读取体 FUN_6f6a0ad0", 0x6F677DD0: "瞬态请求体 FUN_6f677dd0", 0x6F6A1120: "挂件基类 vt+0x90 体 FUN_6f6a1120", 0x6F6A11C0: "挂件基类 vt+0x8c 体 FUN_6f6a11c0",
    0x6F6BBCC0: "特效图 vt+0x90 体 FUN_6f6bbcc0", 0x6F6BC3B0: "特效图 vt+0x8c 体 FUN_6f6bc3b0", 0x6F6A7700: "词表取用体 FUN_6f6a7700", 0x6F6A6EF0: "词→标签体 FUN_6f6a6ef0",
    0x6F18E490: "名表登记体 FUN_6f18e490", 0x6F18E3E0: "名表查找体 FUN_6f18e3e0", 0x6F338420: "数据装载换算体甲 FUN_6f338420", 0x6F338A20: "数据装载换算体乙 FUN_6f338a20",
    0x6F1F7230: "SetUnitAnimation", 0x6F1F26F0: "QueueUnitAnimation", 0x6F1F73C0: "SetUnitAnimationWithRarity", 0x6F1F7250: "SetUnitAnimationByIndex",
    0x6F1F7280: "共核 FUN_6f1f7280", 0x6F1F84B0: "动画名分词体 FUN_6f1f84b0", 0x6F1DA540: "AddUnitAnimationProperties", 0x6F0516F0: "JASS 串读取体 FUN_6f0516f0",
    0x6F322E40: "animPropsCount 读取体", 0x6F322E10: "animProps 读取体", 0x6F1850D0: "精灵工厂 FUN_6f1850d0", 0x6F180800: "CSpriteUber_ 构造 FUN_6f180800",
    0x6F6A0D80: "挂件建精灵体 FUN_6f6a0d80", 0x6F6A0F60: "挂件换模型体 FUN_6f6a0f60", 0x6F634EF0: "CUnit vt+0xa0 初始化体", 0x6F186500: "显式时间位开关 FUN_6f186500",
    0x6F186E70: "全局帧钟位开关 FUN_6f186e70", 0x6F186F80: "低 16 位开关 FUN_6f186f80", 0x6F186D40: "高 8 位开关 FUN_6f186d40", 0x6F1870F0: "按标签置序列旗 FUN_6f1870f0",
    0x6F12F6A0: "模型侧桥 FUN_6f12f6a0", 0x6F778080: "区间记录置位体 FUN_6f778080",
}
VT_CUNIT, VT_UBER_LEAF, VT_MINI_LEAF, VT_UBER = 0x6FA4A704, 0x6F96485C, 0x6F9648D4, 0x6F9647BC
G_UNIT_TAGS, G_EXPL_TIME, G_FRAME_CLK, G_GAMEMS = 0x6FBED148, 0x6FBE3D70, 0x6FBDABE4, None
F_SETSEQ, F_SETSEQ_DEAD, F_BRIDGE, F_MODEL_SETSEQ, F_ADVANCE, F_EXPL_ENTRY, F_GCLK_ENTRY, F_DT_ENTRY = (
    0x6F77B8E0, 0x6F77A450, 0x6F77A4A0, 0x6F12FA70, 0x6F77A1E0, 0x6F12FAA0, 0x6F12EE90, 0x6F12EF70)
NATIVES = [(0x6F1F7230, "SetUnitAnimation"), (0x6F1F7250, "SetUnitAnimationByIndex"), (0x6F1F26F0, "QueueUnitAnimation"),
           (0x6F1F73C0, "SetUnitAnimationWithRarity"), (0x6F1DA540, "AddUnitAnimationProperties")]
F_JASS_REGISTER = 0x6F7E3710


def sec_identity(b, data):
    say("")
    say("S0 对象与身份")
    sha = hashlib.sha256(data).hexdigest()
    check(sha == GAME_SHA, "S0.1 Game.dll sha256=%s（基准 e04d1716…09d0c3a）" % sha)


def sec_unit(b):
    say("")
    say("S1 单位侧入口族（CUnit 虚表与漏斗）")
    vt = b.vtable_of(VT_CUNIT + 0x8C)
    s78, s7c, s8c, s90, s98 = (b.u32(VT_CUNIT + x) for x in (0x78, 0x7C, 0x8C, 0x90, 0x98))
    check(vt == (VT_CUNIT, ".?AVCUnit@@", 0x8C) and (s78, s7c, s8c, s90, s98) == (0x6F6A0D80, 0x6F6A0F60, 0x6F67BB90, 0x6F675E90, 0x6F6356E0),
          "S1.1 CUnit 虚表 0x%08x（RTTI %s）：+0x78=0x%08x（建精灵）＋0x7c=0x%08x（换模型）＋0x8c=0x%08x＋0x90=0x%08x＋0x98=0x%08x" % (
              VT_CUNIT, vt[1], s78, s7c, s8c, s90, s98))
    for ent in (0x6F67BB90, 0x6F675E90, 0x6F6A0AE0, 0x6F668DB0, 0x6F64C440, 0x6F6776C0, 0x6F67F060, 0x6F643580, 0x6F6A0AD0, 0x6F677DD0, 0x6F6A1120, 0x6F6A11C0,
                0x6F6BBCC0, 0x6F6BC3B0):
        pins(b, ent, PINS[ent], "S1 " + PINS_TITLES[ent])
    n = b.rel_sites(0x6F6A0AE0)
    check([s for s, _, _ in n] == [0x6F675EBF, 0x6F677E03, 0x6F67BBBB, 0x6F6A1143, 0x6F6A11DF, 0x6F6BBE0B, 0x6F6BC4F7]
          and all(k == "call" for _, k, _ in n) and not b.dword_refs(0x6F6A0AE0),
          "S1.2 漏斗 FUN_6f6a0ae0 的引用全集＝E8 直调 7 站（0x6f675ebf／0x6f677e03／0x6f67bbbb／0x6f6a1143／0x6f6a11df／0x6f6bbe0b／0x6f6bc4f7），E9 与 dword 引用 0")
    shared = {}
    for impl, off in ((0x6F6A1120, 0x90), (0x6F6A11C0, 0x8C), (0x6F6BBCC0, 0x90), (0x6F6BC3B0, 0x8C)):
        refs = [va for va, sec in b.dword_refs(impl) if sec == ".rdata"]
        vt = {b.vtable_of(va) for va in refs}
        shared[impl] = (len(refs), sorted({v[1] for v in vt}), {v[2] for v in vt})
    check(shared[0x6F6A11C0][0] == 88 and shared[0x6F6A1120][0] == 88 and shared[0x6F6A11C0][2] == {0x8C} and shared[0x6F6A1120][2] == {0x90}
          and shared[0x6F6BBCC0][0] == 17 and shared[0x6F6BC3B0][0] == 17 and shared[0x6F6BBCC0][2] == {0x90} and shared[0x6F6BC3B0][2] == {0x8C}
          and ".?AVCWar3Image@@" in shared[0x6F6A11C0][1] and ".?AVCCaptainAI@@" in shared[0x6F6A11C0][1]
          and {".?AVCEffectImage@@", ".?AVCEffectImageFogged@@"} <= set(shared[0x6F6BBCC0][1]),
          "S1.3 虚槽 +0x8c／+0x90 是挂件层级的统一动画标签接口：基类实现 FUN_6f6a11c0（+0x8c）／FUN_6f6a1120（+0x90）各被 %d 张虚表共用（含 CWar3Image／CCaptainAI…；CUnit 以 FUN_6f67bb90／FUN_6f675e90 覆写），"
          "特效图实现 FUN_6f6bc3b0（+0x8c）／FUN_6f6bbcc0（+0x90）各 %d 张（CEffectImage／CEffectImageFogged…）" % (shared[0x6F6A11C0][0], shared[0x6F6BBCC0][0]))


def wordtable_static(b):
    """静态抽取 FUN_6f6a6f50 的登记项：每个 call 0x6f18e490 之前最近的 mov edx,<串> 与 push <id>。"""
    ins = b.disasm(0x6F6A6F50, 0x4000, stop_ret=False)
    pairs, str_va, pending, ncall = [], None, [], 0
    for a, t in ins:
        mn, _, op = t.partition(" ")
        if mn == "mov" and op.startswith("edx, 0x"):
            str_va = int(op.split(", ")[1], 16)
        elif mn == "push":
            pending.append(int(op, 0) & 0xFFFFFFFF)
        elif t == "call 0x6f18e490":
            ncall += 1
            pairs.append((pending[-1], str_va, a))
            pending, str_va = [], None
        elif mn == "mov" and op.startswith("ecx, dword ptr [0x6fbed148]"):
            pass
        elif t == "ret" and not pending and str_va is None:
            return pairs, ncall, a
        else:
            return None, ncall, (a, t)
    return pairs, ncall, None


def sec_wordtable(b):
    say("")
    say("S2 单位动画标签词表 [0x6fbed148]（惰建：取用体 FUN_6f6a7700 → 登记体 FUN_6f6a6f50）")
    for ent in (0x6F6A7700, 0x6F6A6EF0, 0x6F18E490, 0x6F18E3E0, 0x6F338420, 0x6F338A20):
        pins(b, ent, PINS[ent], "S2 " + PINS_TITLES[ent])
    pairs, ncall, other = wordtable_static(b)
    check(pairs is not None and len(pairs) == ncall == 64 and other == 0x6F6A73D3, "S2.1 登记体 FUN_6f6a6f50 全体＝`mov ecx,[0x6fbed148]; mov edx,<串>; push <id>; call 0x6f18e490` 重复 %d 次（无其他指令形态；体止于 0x%08x ret）" % (ncall, other or 0))
    rows = [(i, b.cstr(s), a) for i, s, a in pairs]
    ids = {}
    for i, w, a in rows:
        ids.setdefault(i, []).append(w)
    check(sorted(ids) == list(range(0x3F)) + [0x80000000],
          "S2.2 64 项的 id 两两不同（0x00–0x3e 共 63 个＋0x80000000）")
    for i, w, a in rows:
        say("    id 0x%02x ← %-13r 登记站 0x%08x" % (i, w, a))
    d = {w: i for i, w, a in rows}
    check(d.get("birth") == 0 and d.get("death") == 1 and d.get("decay") == 2 and d.get("dissipate") == 3 and d.get("stand") == 4 and d.get("walk") == 5
          and d.get("attack") == 6 and d.get("morph") == 7 and d.get("sleep") == 8 and d.get("spell") == 9 and d.get("portrait") == 0xA and d.get("alternate") == 0xB
          and d.get("cinematic") == 0x80000000 and d.get("rallypoint") is None,
          "S2.3 主序列标签：birth=0／death=1／decay=2／dissipate=3／stand=4／walk=5／attack=6／morph=7／sleep=8／spell=9／portrait=0xa／alternate=0xb／cinematic=0x80000000")
    for va, s in ((0x6F98AAA4, "animPropsCount"), (0x6F98AAF4, "animProps"), (0x6F965C00, " "), (0x6F95A550, " \t\r\n\",;")):
        got = b.cstr(va)
        check(got == s, "S2.4 串 0x%08x＝%r" % (va, got))
    return rows


def sec_natives(b):
    say("")
    say("S3 JASS 动画 native（注册站绑定＋共核）")
    for ent in (0x6F1F7230, 0x6F1F26F0, 0x6F1F73C0, 0x6F1F7250, 0x6F1F7280, 0x6F1F84B0, 0x6F1DA540, 0x6F0516F0, 0x6F322E40, 0x6F322E10):
        pins(b, ent, PINS[ent], "S3 " + PINS_TITLES[ent])
    for fn, name in NATIVES:
        refs = [va for va, sec in b.dword_refs(fn) if sec == ".text"]
        ok = len(refs) == 1
        if ok:
            # 注册形：push <签名串>; mov edx,<名串>; mov ecx,<函数>; call FUN_6f7e3710
            site = refs[0]
            code = b.read(site - 1 - 10, 26)
            ok = code[0] == 0x68 and code[5:6] == b"\xba" and code[10] == 0xB9 and code[15] == 0xE8
            sig_va, name_va = struct.unpack_from("<I", code, 1)[0], struct.unpack_from("<I", code, 6)[0]
            rel = struct.unpack_from("<i", code, 16)[0]
            ok = ok and site - 11 + 20 + rel == F_JASS_REGISTER and b.cstr(name_va) == name
        check(ok, "S3.%s %s＝0x%08x：.text 内唯一 dword 引用 0x%08x 是注册形 `push <签名>; mov edx,<名>; mov ecx,<函数>; call 0x6f7e3710`，名串读得 %r、签名 %r" % (
            name, name, fn, refs[0] if refs else 0, b.cstr(name_va) if refs else None, b.cstr(sig_va) if refs else None))
    sites = b.rel_sites(0x6F186820)
    check([s for s, _, _ in sites] == [0x6F1F7271, 0x6F2BD80A, 0x6F2C6B41, 0x6F2EDFC4, 0x6F3B5D65],
          "S3.6 按索引体 FUN_6f186820 的 E8／E9 引用＝5 站（0x6f1f7271〔SetUnitAnimationByIndex 内〕＋0x6f2bd80a／0x6f2c6b41／0x6f2edfc4／0x6f3b5d65），dword 引用 %d" % len(b.dword_refs(0x6F186820)))
# ═══════════════════ S4–S8 逐指令 pins（续；文本同取 capstone 5.0.7 实际输出） ═══════════════════
PINS.update({
    0x6F653150: [(0x6F653150, "push ebp"), (0x6F653151, "mov ebp, esp"), (0x6F653153, "push esi"),
                 (0x6F653154, "push dword ptr [ebp + 0xc]"), (0x6F653157, "mov esi, ecx"),
                 (0x6F653159, "push dword ptr [ebp + 8]"), (0x6F65315C, "call 0x6f6a0b10"), (0x6F653161, "push -1"),
                 (0x6F653163, "mov ecx, esi"), (0x6F653165, "call 0x6f67a100"), (0x6F65316A, "pop esi"),
                 (0x6F65316B, "pop ebp"), (0x6F65316C, "ret 8")],
    0x6F12FB80: [(0x6F12FB80, "push ebp"), (0x6F12FB81, "mov ebp, esp"), (0x6F12FB83, "push ecx"),
                 (0x6F12FB84, "push ebx"), (0x6F12FB85, "mov ebx, ecx"), (0x6F12FB87, "push esi"),
                 (0x6F12FB88, "mov esi, edx"), (0x6F12FB8A, "mov ecx, dword ptr [ebx + 0x98]"),
                 (0x6F12FB90, "test ecx, ecx"), (0x6F12FB92, "je 0x6f12fba4"),
                 (0x6F12FB94, "movss xmm0, dword ptr [ebp + 8]"), (0x6F12FB99, "push ecx"),
                 (0x6F12FB9A, "movss dword ptr [esp], xmm0"), (0x6F12FB9F, "call 0x6f77a500")],
    0x6F6BC120: [(0x6F6BC120, "push ebp"), (0x6F6BC121, "mov ebp, esp"), (0x6F6BC123, "push ecx"),
                 (0x6F6BC124, "cmp dword ptr [ebp + 8], 0"), (0x6F6BC128, "push esi"), (0x6F6BC129, "mov esi, ecx"),
                 (0x6F6BC12B, "jne 0x6f6bc23c"), (0x6F6BC131, "mov eax, dword ptr [esi]"), (0x6F6BC133, "push 1"),
                 (0x6F6BC135, "push 0"), (0x6F6BC137, "push 0"), (0x6F6BC139, "mov eax, dword ptr [eax + 0x8c]"),
                 (0x6F6BC13F, "call eax"), (0x6F6BC141, "fstp dword ptr [ebp + 8]"),
                 (0x6F6BC144, "movss xmm0, dword ptr [ebp + 8]"), (0x6F6BC149, "xorps xmm1, xmm1"),
                 (0x6F6BC14C, "subss xmm0, xmm1"), (0x6F6BC150, "xor eax, eax"),
                 (0x6F6BC152, "movss xmm1, dword ptr [0x6f95a884]"), (0x6F6BC15A, "mov ecx, esi"), (0x6F6BC15C, "push 1"),
                 (0x6F6BC15E, "push 0"), (0x6F6BC160, "push 4"), (0x6F6BC162, "cvtps2pd xmm0, xmm0"),
                 (0x6F6BC165, "andpd xmm0, xmmword ptr [0x6f95a890]"), (0x6F6BC16D, "cvtpd2ps xmm0, xmm0"),
                 (0x6F6BC171, "comiss xmm1, xmm0"), (0x6F6BC174, "seta al"), (0x6F6BC177, "test eax, eax"),
                 (0x6F6BC179, "mov eax, dword ptr [esi]"), (0x6F6BC17B, "jne 0x6f6bc18a"),
                 (0x6F6BC17D, "mov eax, dword ptr [eax + 0x90]"), (0x6F6BC183, "call eax"),
                 (0x6F6BC185, "fadd dword ptr [ebp + 8]"), (0x6F6BC188, "jmp 0x6f6bc192"),
                 (0x6F6BC18A, "mov eax, dword ptr [eax + 0x8c]"), (0x6F6BC190, "call eax"),
                 (0x6F6BC192, "fstp dword ptr [ebp + 8]")],
    0x6F1DA540: [(0x6F1DA5B8, "call 0x6f668db0"), (0x6F1DA5BD, "push eax"),
                 (0x6F1DA5BE, "mov eax, dword ptr [esi + 0x8c]"), (0x6F1DA5C4, "mov ecx, edi"), (0x6F1DA5C6, "call eax")],
    0x6F6A0B10: [(0x6F6A0B13, "cmp dword ptr [ebp + 8], 0"), (0x6F6A0B1A, "je 0x6f6a0b99"),
                 (0x6F6A0B1C, "cmp dword ptr [ebp + 0xc], 0"), (0x6F6A0B20, "je 0x6f6a0b2a"),
                 (0x6F6A0B24, "call dword ptr [eax + 0x98]"), (0x6F6A0B2E, "push 0x6f765130"),
                 (0x6F6A0B33, "call dword ptr [eax + 0x64]"), (0x6F6A0B36, "mov ecx, dword ptr [esi + 0x28]"),
                 (0x6F6A0B3A, "call 0x6f187220"), (0x6F6A0B41, "call 0x6f35a2f0"), (0x6F6A0B47, "call 0x6f6a7730"),
                 (0x6F6A0B4D, "call 0x6f6a7760"), (0x6F6A0B53, "call 0x6f6a7700"),
                 (0x6F6A0B58, "mov edx, dword ptr [ebp + 8]"), (0x6F6A0B5B, "mov ecx, dword ptr [esi + 0x28]"),
                 (0x6F6A0B5F, "call 0x6f33def0"), (0x6F6A0B6D, "call dword ptr [eax + 0x64]"),
                 (0x6F6A0B73, "call 0x6f6a1200"), (0x6F6A0B7C, "push 0"), (0x6F6A0B7E, "push 0"), (0x6F6A0B80, "push 4"),
                 (0x6F6A0B82, "mov eax, dword ptr [eax + 0x8c]"), (0x6F6A0B88, "call eax"),
                 (0x6F6A0B8A, "mov ecx, dword ptr [esi + 0x28]"), (0x6F6A0B8D, "mov edx, 5"),
                 (0x6F6A0B94, "call 0x6f1870f0"), (0x6F6A0B9B, "ret 8")],
    0x6F182300: [(0x6F18230D, "cmp word ptr [edi + 0x2c], -2"), (0x6F182312, "jne 0x6f182319"),
                 (0x6F182314, "call 0x6f183a30"), (0x6F182319, "movss xmm0, dword ptr [ebp + 8]"),
                 (0x6F182326, "call 0x6f18f030"), (0x6F18232B, "mov esi, dword ptr [edi + 0x20]"),
                 (0x6F18232E, "test esi, esi"), (0x6F182330, "je 0x6f1823ad"),
                 (0x6F182332, "test dword ptr [edi + 0x28], 0x10000"), (0x6F182339, "jne 0x6f1823ad"),
                 (0x6F182367, "call 0x6f139ae0"), (0x6F18236C, "cmp dword ptr [edi + 0x94], 0"),
                 (0x6F18237D, "jne 0x6f1823f7"), (0x6F18237F, "movss xmm0, dword ptr [edi + 0x190]"),
                 (0x6F182387, "mov edx, eax"), (0x6F182392, "call 0x6f12fb80"),
                 (0x6F182397, "mov eax, dword ptr [edi + 0x28]"), (0x6F18239A, "mov ecx, dword ptr [edi + 0x20]"),
                 (0x6F18239D, "test eax, 0x20000"), (0x6F1823A2, "je 0x6f1823b7"), (0x6F1823A4, "call 0x6f12ee90"),
                 (0x6F1823A9, "test eax, eax"), (0x6F1823AB, "jne 0x6f182425"), (0x6F1823AD, "pop edi"),
                 (0x6F1823AE, "xor eax, eax"), (0x6F1823B4, "ret 0x10"), (0x6F1823B7, "test eax, 0x40000"),
                 (0x6F1823BC, "je 0x6f1823d5"), (0x6F1823BE, "mov edx, dword ptr [0x6fbe3d70]"),
                 (0x6F1823C4, "call 0x6f12faa0"), (0x6F1823C9, "test eax, eax"), (0x6F1823CB, "jne 0x6f182425"),
                 (0x6F1823D2, "ret 0x10"), (0x6F1823D5, "movss xmm0, dword ptr [ebp + 8]"),
                 (0x6F1823DA, "mulss xmm0, dword ptr [0x6f95668c]"), (0x6F1823E2, "cvttss2si edx, xmm0"),
                 (0x6F1823E6, "call 0x6f12ef70"), (0x6F1823EB, "test eax, eax"), (0x6F1823ED, "jne 0x6f182425"),
                 (0x6F1823F4, "ret 0x10"), (0x6F1823F7, "movzx eax, word ptr [edi + 0x2c]"), (0x6F1823FB, "cmp ax, -1"),
                 (0x6F1823FF, "jg 0x6f182405"), (0x6F182401, "xor edx, edx"), (0x6F182405, "movsx edx, ax"),
                 (0x6F182408, "movss xmm0, dword ptr [edi + 0xa0]"), (0x6F182410, "mulss xmm0, dword ptr [0x6f95668c]"),
                 (0x6F182418, "mov ecx, dword ptr [edi + 0x20]"), (0x6F18241B, "cvttss2si eax, xmm0"),
                 (0x6F18241F, "push eax"), (0x6F182420, "call 0x6f12f500")],
    0x6F1820C0: [(0x6F1820C0, "push ebp"), (0x6F1820CD, "cmp word ptr [edi + 0x2c], -2"), (0x6F1820D4, "call 0x6f183a30"),
                 (0x6F1820D9, "movss xmm0, dword ptr [ebp + 8]"), (0x6F1820E6, "call 0x6f18f030"),
                 (0x6F1820EB, "mov esi, dword ptr [edi + 0x20]"), (0x6F1820EE, "test esi, esi"),
                 (0x6F1820F0, "je 0x6f182145"), (0x6F1820F2, "test dword ptr [edi + 0x28], 0x10000"),
                 (0x6F1820F9, "jne 0x6f182145"), (0x6F182124, "call 0x6f139ae0"),
                 (0x6F182129, "mov ecx, dword ptr [edi + 0x28]"), (0x6F182131, "test ecx, 0x20000"),
                 (0x6F182137, "je 0x6f18214f"), (0x6F182139, "mov ecx, dword ptr [edi + 0x20]"),
                 (0x6F18213C, "call 0x6f12ee90"), (0x6F182141, "test eax, eax"), (0x6F182143, "jne 0x6f182193"),
                 (0x6F182145, "pop edi"), (0x6F18214C, "ret 0x10"), (0x6F18214F, "test ecx, 0x40000"),
                 (0x6F182155, "mov ecx, dword ptr [edi + 0x20]"), (0x6F182158, "je 0x6f182171"),
                 (0x6F18215A, "mov edx, dword ptr [0x6fbe3d70]"), (0x6F182160, "call 0x6f12faa0"),
                 (0x6F182165, "test eax, eax"), (0x6F182167, "jne 0x6f182193"), (0x6F18216E, "ret 0x10"),
                 (0x6F182171, "movss xmm0, dword ptr [ebp + 8]"), (0x6F182176, "mulss xmm0, dword ptr [0x6f95668c]"),
                 (0x6F18217E, "cvttss2si edx, xmm0"), (0x6F182182, "call 0x6f12ef70"), (0x6F182187, "test eax, eax"),
                 (0x6F182189, "jne 0x6f182193"), (0x6F182190, "ret 0x10")],
    0x6F1825E0: [(0x6F1825E0, "push ebp"), (0x6F1825E9, "cmp word ptr [esi + 0x2c], -2"), (0x6F1825EE, "jne 0x6f1825f5"),
                 (0x6F1825F0, "call 0x6f183a30"), (0x6F1825F5, "movss xmm0, dword ptr [ebp + 8]"),
                 (0x6F182602, "call 0x6f18f030"), (0x6F182607, "mov ecx, dword ptr [esi + 0x20]"),
                 (0x6F18260A, "test ecx, ecx"), (0x6F18260C, "je 0x6f1826b5"),
                 (0x6F182612, "mov eax, dword ptr [esi + 0x28]"), (0x6F182615, "test eax, 0x10000"),
                 (0x6F18261A, "jne 0x6f1826b5"), (0x6F182620, "test eax, 0x20000"), (0x6F182625, "je 0x6f18262e"),
                 (0x6F182627, "call 0x6f12ee90"), (0x6F18262C, "jmp 0x6f182658"), (0x6F18262E, "test eax, 0x40000"),
                 (0x6F182633, "je 0x6f182642"), (0x6F182635, "mov edx, dword ptr [0x6fbe3d70]"),
                 (0x6F18263B, "call 0x6f12faa0"), (0x6F182640, "jmp 0x6f182658"),
                 (0x6F182642, "movss xmm0, dword ptr [ebp + 8]"), (0x6F182647, "mulss xmm0, dword ptr [0x6f95668c]"),
                 (0x6F18264F, "cvttss2si edx, xmm0"), (0x6F182653, "call 0x6f12ef70"),
                 (0x6F182658, "lea eax, [esi + 0x64]"), (0x6F1826B9, "ret 4")],
    0x6F1826C0: [(0x6F1826C0, "push ebp"), (0x6F1826C9, "cmp word ptr [esi + 0x2c], -2"), (0x6F1826CE, "jne 0x6f1826d5"),
                 (0x6F1826D0, "call 0x6f183a30"), (0x6F1826D5, "movss xmm0, dword ptr [ebp + 8]"),
                 (0x6F1826E2, "call 0x6f18f030"), (0x6F1826E7, "mov ecx, dword ptr [esi + 0x20]"),
                 (0x6F1826EA, "test ecx, ecx"), (0x6F1826EC, "je 0x6f1827eb"),
                 (0x6F1826F2, "test dword ptr [esi + 0x28], 0x10000"), (0x6F1826F9, "jne 0x6f1827eb"),
                 (0x6F1826FF, "cmp dword ptr [esi + 0x94], 0"), (0x6F182706, "jne 0x6f182760"),
                 (0x6F182708, "movss xmm0, dword ptr [esi + 0x190]"), (0x6F182710, "mov edx, 1"),
                 (0x6F18271B, "call 0x6f12fb80"), (0x6F182720, "mov eax, dword ptr [esi + 0x28]"),
                 (0x6F182723, "mov ecx, dword ptr [esi + 0x20]"), (0x6F182726, "test eax, 0x20000"),
                 (0x6F18272B, "je 0x6f182734"), (0x6F18272D, "call 0x6f12ee90"), (0x6F182732, "jmp 0x6f18278b"),
                 (0x6F182734, "test eax, 0x40000"), (0x6F182739, "je 0x6f182748"),
                 (0x6F18273B, "mov edx, dword ptr [0x6fbe3d70]"), (0x6F182741, "call 0x6f12faa0"),
                 (0x6F182746, "jmp 0x6f18278b"), (0x6F182748, "movss xmm0, dword ptr [ebp + 8]"),
                 (0x6F18274D, "mulss xmm0, dword ptr [0x6f95668c]"), (0x6F182755, "cvttss2si edx, xmm0"),
                 (0x6F182759, "call 0x6f12ef70"), (0x6F18275E, "jmp 0x6f18278b"),
                 (0x6F182760, "movzx eax, word ptr [esi + 0x2c]"), (0x6F182764, "cmp ax, -1"),
                 (0x6F182768, "jg 0x6f18276e"), (0x6F18276A, "xor edx, edx"), (0x6F18276C, "jmp 0x6f182771"),
                 (0x6F18276E, "movsx edx, ax"), (0x6F182771, "movss xmm0, dword ptr [esi + 0xa0]"),
                 (0x6F182779, "mulss xmm0, dword ptr [0x6f95668c]"), (0x6F182781, "cvttss2si eax, xmm0"),
                 (0x6F182785, "push eax"), (0x6F182786, "call 0x6f12f500")],
    0x6F12FAA0: [(0x6F12FAA0, "push ebp"), (0x6F12FAA7, "mov ebx, ecx"), (0x6F12FAA9, "mov eax, edx"),
                 (0x6F12FAAB, "mov dword ptr [ebp - 8], eax"), (0x6F12FAAE, "mov ecx, dword ptr [ebx + 0x98]"),
                 (0x6F12FAB4, "test ecx, ecx"), (0x6F12FAB6, "je 0x6f12fac6"), (0x6F12FAB8, "call 0x6f77a4f0"),
                 (0x6F12FABD, "test eax, eax"), (0x6F12FABF, "jne 0x6f12fac6"),
                 (0x6F12FAC6, "test byte ptr [ebx + 0x94], 0x10"), (0x6F12FB46, "call 0x6f12faa0")],
    0x6F12EE90: [(0x6F12EE90, "push ebp"), (0x6F12EE95, "mov ebx, ecx"), (0x6F12EE97, "mov ecx, dword ptr [ebx + 0x98]"),
                 (0x6F12EE9F, "je 0x6f12eeaf"), (0x6F12EEA1, "call 0x6f77a340"), (0x6F12EEA6, "test eax, eax"),
                 (0x6F12EEA8, "jne 0x6f12eeaf"), (0x6F12EEAF, "test byte ptr [ebx + 0x94], 0x10"),
                 (0x6F12EF2B, "call 0x6f12ee90")],
    0x6F12EF70: [(0x6F12EF70, "push ebp"), (0x6F12EF77, "mov edi, ecx"), (0x6F12EF79, "mov eax, edx"),
                 (0x6F12EF7B, "mov dword ptr [ebp - 8], eax"), (0x6F12EF7E, "mov ecx, dword ptr [edi + 0x98]"),
                 (0x6F12EF86, "je 0x6f12ef96"), (0x6F12EF88, "call 0x6f77a360"), (0x6F12EF8D, "test eax, eax"),
                 (0x6F12EF8F, "jne 0x6f12ef96"), (0x6F12EF96, "test byte ptr [edi + 0x94], 0x10"),
                 (0x6F12F016, "call 0x6f12ef70"), (0x6F12F071, "call dword ptr [ebp - 4]")],
    0x6F77A340: [(0x6F77A340, "push esi"), (0x6F77A341, "push edi"), (0x6F77A342, "mov edi, ecx"),
                 (0x6F77A344, "mov esi, dword ptr [edi + 0x44]"), (0x6F77A347, "call 0x6f154930"),
                 (0x6F77A34C, "push eax"), (0x6F77A34D, "mov edx, esi"), (0x6F77A34F, "mov ecx, edi"),
                 (0x6F77A351, "call 0x6f77a1e0"), (0x6F77A356, "pop edi"), (0x6F77A357, "pop esi"), (0x6F77A358, "ret")],
    0x6F77A360: [(0x6F77A360, "mov eax, dword ptr [ecx + 0x4c]"), (0x6F77A363, "add eax, edx"),
                 (0x6F77A365, "mov edx, dword ptr [ecx + 0x44]"), (0x6F77A368, "push eax"),
                 (0x6F77A369, "call 0x6f77a1e0"), (0x6F77A36E, "ret")],
    0x6F77A4F0: [(0x6F77A4F0, "push edx"), (0x6F77A4F1, "mov edx, dword ptr [ecx + 0x44]"),
                 (0x6F77A4F4, "call 0x6f77a1e0"), (0x6F77A4F9, "ret")],
    0x6F154930: [(0x6F154930, "mov eax, dword ptr [0x6fbdabe4]"), (0x6F154935, "ret"),
                 (0x6F154940, "mov dword ptr [0x6fbdabe4], ecx"), (0x6F154946, "ret")],
    0x6F77A1E0: [(0x6F77A1E0, "push ebp"), (0x6F77A1E1, "mov ebp, esp"), (0x6F77A1E3, "push ecx"),
                 (0x6F77A1E4, "push esi"), (0x6F77A1E5, "push edi"), (0x6F77A1E6, "mov edi, ecx"),
                 (0x6F77A1E8, "mov esi, edx"), (0x6F77A1EA, "mov ecx, dword ptr [ebp + 8]"),
                 (0x6F77A1ED, "xorps xmm2, xmm2"), (0x6F77A1F0, "mov dword ptr [ebp - 4], esi"),
                 (0x6F77A1F3, "mov eax, dword ptr [edi + 0x54]"), (0x6F77A1F6, "test al, 0x20"),
                 (0x6F77A1F8, "je 0x6f77a205"), (0x6F77A1FA, "and eax, 0xffffffdf"), (0x6F77A1FD, "movaps xmm0, xmm2"),
                 (0x6F77A200, "mov dword ptr [edi + 0x54], eax"), (0x6F77A203, "jmp 0x6f77a219"),
                 (0x6F77A205, "mov eax, ecx"), (0x6F77A207, "sub eax, dword ptr [edi + 0x4c]"),
                 (0x6F77A20A, "movd xmm0, eax"), (0x6F77A20E, "cvtdq2ps xmm0, xmm0"),
                 (0x6F77A211, "mulss xmm0, dword ptr [0x6fb6a7a0]"), (0x6F77A219, "mov eax, dword ptr [edi + 0x54]"),
                 (0x6F77A21C, "or eax, dword ptr [0x6fbee63c]"), (0x6F77A222, "movss dword ptr [ebp + 8], xmm0"),
                 (0x6F77A227, "mov dword ptr [edi + 0x4c], ecx"), (0x6F77A22A, "test al, 8"),
                 (0x6F77A22C, "je 0x6f77a23d"), (0x6F77A22E, "movaps xmm0, xmm2"),
                 (0x6F77A231, "mov dword ptr [edi + 0x50], 0"), (0x6F77A238, "jmp 0x6f77a2bd"),
                 (0x6F77A23D, "movss xmm1, dword ptr [edi + 0x48]"), (0x6F77A242, "mulss xmm1, xmm0"),
                 (0x6F77A246, "comiss xmm1, xmm2"), (0x6F77A249, "jbe 0x6f77a25d"),
                 (0x6F77A24B, "addss xmm1, dword ptr [0x6f950d88]"), (0x6F77A253, "movaps xmm0, xmm1"),
                 (0x6F77A256, "call 0x6f7712e0"), (0x6F77A25B, "jmp 0x6f77a270"),
                 (0x6F77A25D, "movss xmm0, dword ptr [0x6f950d88]"), (0x6F77A265, "subss xmm0, xmm1"),
                 (0x6F77A269, "call 0x6f7712e0"), (0x6F77A26E, "neg eax"),
                 (0x6F77A270, "test byte ptr [edi + 0x54], 0x80"), (0x6F77A274, "mov dword ptr [edi + 0x50], eax"),
                 (0x6F77A277, "je 0x6f77a283"), (0x6F77A279, "push eax"), (0x6F77A27A, "mov edx, esi"),
                 (0x6F77A27C, "mov ecx, edi"), (0x6F77A27E, "call 0x6f77b8a0"),
                 (0x6F77A283, "movzx edx, byte ptr [edi + 0x58]"), (0x6F77A287, "mov eax, dword ptr [ebp - 4]"),
                 (0x6F77A28A, "mov ecx, edx"), (0x6F77A28C, "imul esi, edx, 0x8c"), (0x6F77A292, "shl ecx, 4"),
                 (0x6F77A295, "add ecx, dword ptr [edi + 8]"), (0x6F77A298, "add esi, dword ptr [eax + 0x18]"),
                 (0x6F77A29B, "mov eax, dword ptr [ecx]"), (0x6F77A29D, "sub eax, dword ptr [esi]"),
                 (0x6F77A29F, "add eax, dword ptr [edi + 0x50]"), (0x6F77A2A2, "push eax"), (0x6F77A2A3, "push ecx"),
                 (0x6F77A2A4, "push esi"), (0x6F77A2A5, "mov ecx, edi"), (0x6F77A2A7, "call 0x6f77ba30"),
                 (0x6F77A2AC, "test eax, eax"), (0x6F77A2AE, "jne 0x6f77a2b8"), (0x6F77A2B0, "pop edi"),
                 (0x6F77A2B1, "pop esi"), (0x6F77A2B2, "mov esp, ebp"), (0x6F77A2B4, "pop ebp"), (0x6F77A2B5, "ret 4"),
                 (0x6F77A2B8, "movss xmm0, dword ptr [ebp + 8]")],
    0x6F77BA30: [(0x6F77BA30, "push ebp"), (0x6F77BA31, "mov ebp, esp"), (0x6F77BA33, "sub esp, 8"),
                 (0x6F77BA36, "push esi"), (0x6F77BA37, "mov esi, edx"), (0x6F77BA39, "mov edx, dword ptr [ebp + 0xc]"),
                 (0x6F77BA3C, "push edi"), (0x6F77BA3D, "mov edi, ecx"), (0x6F77BA3F, "mov edx, dword ptr [edx + 4]"),
                 (0x6F77BA42, "mov eax, edx"), (0x6F77BA44, "and eax, 0x7fffffff"),
                 (0x6F77BA49, "mov dword ptr [ebp - 8], eax"), (0x6F77BA4C, "je 0x6f77bb28"),
                 (0x6F77BA52, "mov eax, dword ptr [ebp + 8]"), (0x6F77BA55, "xorps xmm0, xmm0"),
                 (0x6F77BA58, "movss xmm1, dword ptr [edi + 0x48]"), (0x6F77BA5D, "mulss xmm1, dword ptr [0x6fb6a7a0]"),
                 (0x6F77BA65, "push ebx"), (0x6F77BA66, "mov ecx, dword ptr [eax + 4]"), (0x6F77BA69, "xor ebx, ebx"),
                 (0x6F77BA6B, "sub ecx, dword ptr [eax]"), (0x6F77BA6D, "comiss xmm0, xmm1"),
                 (0x6F77BA70, "mov eax, dword ptr [ebp + 0x10]"), (0x6F77BA73, "mov dword ptr [ebp - 4], 0"),
                 (0x6F77BA7A, "jbe 0x6f77ba83"), (0x6F77BA7C, "test eax, eax"), (0x6F77BA7E, "sets bl"),
                 (0x6F77BA81, "jmp 0x6f77ba88"), (0x6F77BA83, "cmp eax, ecx"), (0x6F77BA85, "setge bl"),
                 (0x6F77BA88, "test ebx, ebx"), (0x6F77BA8A, "je 0x6f77bab8"), (0x6F77BA8C, "mov ebx, edx"),
                 (0x6F77BA8E, "shr ebx, 0x1f"), (0x6F77BA91, "mov dword ptr [ebp + 0x10], ebx"),
                 (0x6F77BA94, "mov ebx, dword ptr [ebp + 8]"), (0x6F77BA97, "test byte ptr [ebx + 0xc], 1"),
                 (0x6F77BA9B, "mov ebx, dword ptr [ebp + 0xc]"), (0x6F77BA9E, "je 0x6f77baa9"),
                 (0x6F77BAA0, "or edx, 0x80000000"), (0x6F77BAA6, "mov dword ptr [ebx + 4], edx"),
                 (0x6F77BAA9, "cmp dword ptr [ebp + 0x10], 0"), (0x6F77BAAD, "jne 0x6f77bac1"),
                 (0x6F77BAAF, "mov dword ptr [ebp - 4], 1"), (0x6F77BAB6, "jmp 0x6f77bac1"),
                 (0x6F77BAB8, "mov ebx, dword ptr [ebp + 0xc]"), (0x6F77BABB, "mov edx, dword ptr [ebp - 8]"),
                 (0x6F77BABE, "mov dword ptr [ebx + 4], edx"), (0x6F77BAC1, "mov edx, dword ptr [ebp + 8]"),
                 (0x6F77BAC4, "test byte ptr [edx + 0xc], 1"), (0x6F77BAC8, "jne 0x6f77bad7"),
                 (0x6F77BACA, "mov edx, ecx"), (0x6F77BACC, "mov ecx, eax"), (0x6F77BACE, "call 0x6f77be00"),
                 (0x6F77BAD3, "mov ecx, eax"), (0x6F77BAD5, "jmp 0x6f77bae4"), (0x6F77BAD7, "cmp eax, ecx"),
                 (0x6F77BAD9, "jg 0x6f77bae4"), (0x6F77BADB, "xor edx, edx"), (0x6F77BADD, "mov ecx, eax"),
                 (0x6F77BADF, "test eax, eax"), (0x6F77BAE1, "cmovs ecx, edx"),
                 (0x6F77BAE4, "mov eax, dword ptr [ebp + 8]"), (0x6F77BAE7, "mov eax, dword ptr [eax]"),
                 (0x6F77BAE9, "add eax, ecx"), (0x6F77BAEB, "cmp dword ptr [ebp - 4], 0"),
                 (0x6F77BAEF, "mov dword ptr [ebx], eax"), (0x6F77BAF1, "pop ebx"), (0x6F77BAF2, "je 0x6f77bb28"),
                 (0x6F77BAF4, "mov eax, dword ptr [edi + 0x3c]"), (0x6F77BAF7, "test eax, eax"),
                 (0x6F77BAF9, "je 0x6f77bb0e"), (0x6F77BAFB, "mov ecx, dword ptr [edi + 0x40]"), (0x6F77BAFE, "call eax"),
                 (0x6F77BB00, "test eax, eax"), (0x6F77BB02, "jne 0x6f77bb0e"), (0x6F77BB04, "pop edi"),
                 (0x6F77BB05, "xor eax, eax"), (0x6F77BB07, "pop esi"), (0x6F77BB08, "mov esp, ebp"),
                 (0x6F77BB0A, "pop ebp"), (0x6F77BB0B, "ret 0xc"), (0x6F77BB0E, "mov eax, dword ptr [edi + 8]"),
                 (0x6F77BB11, "add esi, esi"), (0x6F77BB13, "cmp dword ptr [eax + esi*8 + 8], 0"),
                 (0x6F77BB18, "je 0x6f77bb28"), (0x6F77BB1A, "mov ecx, dword ptr [eax + esi*8 + 0xc]"),
                 (0x6F77BB1E, "mov eax, dword ptr [eax + esi*8 + 8]"), (0x6F77BB22, "call eax"),
                 (0x6F77BB24, "test eax, eax"), (0x6F77BB26, "je 0x6f77bb04"), (0x6F77BB28, "pop edi"),
                 (0x6F77BB29, "mov eax, 1"), (0x6F77BB2E, "pop esi"), (0x6F77BB2F, "mov esp, ebp"),
                 (0x6F77BB31, "pop ebp"), (0x6F77BB32, "ret 0xc")],
    0x6F77BE00: [(0x6F77BE00, "push esi"), (0x6F77BE01, "mov esi, edx"), (0x6F77BE03, "test esi, esi"),
                 (0x6F77BE05, "jne 0x6f77be0b"), (0x6F77BE07, "xor eax, eax"), (0x6F77BE09, "pop esi"),
                 (0x6F77BE0A, "ret"), (0x6F77BE0B, "test ecx, ecx"), (0x6F77BE0D, "js 0x6f77be18"),
                 (0x6F77BE0F, "mov eax, ecx"), (0x6F77BE11, "cdq"), (0x6F77BE12, "idiv esi"), (0x6F77BE14, "pop esi"),
                 (0x6F77BE15, "mov eax, edx"), (0x6F77BE17, "ret"), (0x6F77BE18, "neg ecx"), (0x6F77BE1A, "mov eax, ecx"),
                 (0x6F77BE1C, "cdq"), (0x6F77BE1D, "idiv esi"), (0x6F77BE1F, "sub esi, edx"), (0x6F77BE21, "mov eax, esi"),
                 (0x6F77BE23, "pop esi"), (0x6F77BE24, "ret")],
    0x6F77B8A0: [(0x6F77B8A0, "push ebp"), (0x6F77B8A1, "mov ebp, esp"), (0x6F77B8A3, "push esi"),
                 (0x6F77B8A4, "mov esi, dword ptr [ecx + 0x5c]"), (0x6F77B8A7, "mov ecx, dword ptr [ecx + 0x60]"),
                 (0x6F77B8AA, "push edi"), (0x6F77B8AB, "mov edi, dword ptr [edx + 0x20]"), (0x6F77B8AE, "test ecx, ecx"),
                 (0x6F77B8B0, "je 0x6f77b8d0"), (0x6F77B8B2, "push ebx"), (0x6F77B8B3, "mov ebx, dword ptr [edi]"),
                 (0x6F77B8B5, "dec ecx"), (0x6F77B8B6, "xor edx, edx"), (0x6F77B8B8, "test ebx, ebx"),
                 (0x6F77B8BA, "je 0x6f77b8c3"), (0x6F77B8BC, "mov eax, dword ptr [esi]"),
                 (0x6F77B8BE, "add eax, dword ptr [ebp + 8]"), (0x6F77B8C1, "div ebx"),
                 (0x6F77B8C3, "mov dword ptr [esi], edx"), (0x6F77B8C5, "add edi, 4"), (0x6F77B8C8, "add esi, 4"),
                 (0x6F77B8CB, "test ecx, ecx"), (0x6F77B8CD, "jne 0x6f77b8b3"), (0x6F77B8CF, "pop ebx"),
                 (0x6F77B8D0, "pop edi"), (0x6F77B8D1, "pop esi"), (0x6F77B8D2, "pop ebp"), (0x6F77B8D3, "ret 4")],
    0x6F186D60: [(0x6F186D60, "mov dword ptr [0x6fbe3d70], ecx"), (0x6F186D66, "ret")],
    0x6F30D610: [(0x6F30D610, "mov ecx, 0xd"), (0x6F30D615, "call 0x6f04efb0"),
                 (0x6F30D61A, "mov eax, dword ptr [eax + 0x10]"), (0x6F30D61D, "mov eax, dword ptr [eax + 8]"),
                 (0x6F30D620, "mov eax, dword ptr [eax + 0x1c70]"), (0x6F30D626, "ret")],
    0x6F1C5BB0: [(0x6F1C5ED4, "call 0x6f30d610"), (0x6F1C5ED9, "mov ecx, eax"), (0x6F1C5EDB, "call 0x6f186d60")],
    0x6F35EFB0: [(0x6F35F6E8, "xor ecx, ecx"), (0x6F35F6EA, "call 0x6f186d60")],
    0x6F368480: [(0x6F3684EC, "call 0x6f30d610"), (0x6F3684F1, "mov ecx, eax"), (0x6F3684F3, "call 0x6f186d60")],
    0x6F12F500: [(0x6F12F500, "push ebp"), (0x6F12F526, "mov ebx, ecx"), (0x6F12F528, "mov ecx, dword ptr [ebx + 0x98]"),
                 (0x6F12F52E, "test ecx, ecx"), (0x6F12F530, "je 0x6f12f53a"), (0x6F12F532, "push dword ptr [ebp + 8]"),
                 (0x6F12F535, "call 0x6f77a370"), (0x6F12F53A, "test byte ptr [ebx + 0x94], 0x10")],
    0x6F77A370: [(0x6F77A370, "push ebp"), (0x6F77A371, "mov ebp, esp"), (0x6F77A373, "push esi"),
                 (0x6F77A374, "push dword ptr [ebp + 8]"), (0x6F77A377, "mov esi, ecx"), (0x6F77A379, "mov eax, edx"),
                 (0x6F77A37B, "shl eax, 4"), (0x6F77A37E, "imul ecx, edx, 0x8c"),
                 (0x6F77A384, "add eax, dword ptr [esi + 8]"), (0x6F77A387, "or dword ptr [esi + 0x54], 0x20"),
                 (0x6F77A38B, "push eax"), (0x6F77A38C, "mov eax, dword ptr [esi + 0x44]"),
                 (0x6F77A38F, "add ecx, dword ptr [eax + 0x18]"), (0x6F77A392, "push ecx"), (0x6F77A393, "mov ecx, esi"),
                 (0x6F77A395, "call 0x6f77ba30"), (0x6F77A39A, "pop esi"), (0x6F77A39B, "pop ebp"), (0x6F77A39C, "ret 4")],
    0x6F77A500: [(0x6F77A500, "push ebp"), (0x6F77A501, "mov ebp, esp"), (0x6F77A503, "movss xmm0, dword ptr [ebp + 8]"),
                 (0x6F77A508, "movss dword ptr [ecx + 0x48], xmm0"), (0x6F77A50D, "pop ebp")],
    0x6F183A30: [(0x6F183A38, "mov esi, ecx"), (0x6F183A3A, "mov dword ptr [ebp - 0x10], 0"), (0x6F183A41, "xor eax, eax"),
                 (0x6F183A43, "xor ebx, ebx"), (0x6F183A49, "mov ecx, dword ptr [esi + 0x20]"),
                 (0x6F183A4C, "test ecx, ecx"), (0x6F183A4E, "je 0x6f183a55"), (0x6F183A50, "call 0x6f134be0"),
                 (0x6F183A55, "mov dword ptr [ebp - 0xc], eax"), (0x6F183A58, "mov eax, dword ptr [esi + 0x28]"),
                 (0x6F183A5B, "mov edi, eax"), (0x6F183A5D, "and eax, 0xfbffffff"), (0x6F183A62, "and edi, 0x4000000"),
                 (0x6F183A68, "mov dword ptr [esi + 0x28], eax"), (0x6F183A6B, "cmp byte ptr [esi + 0x34], bl"),
                 (0x6F183A6E, "je 0x6f183aee"), (0x6F183A70, "movzx eax, byte ptr [esi + 0x35]"),
                 (0x6F183A74, "lea ecx, [eax*8]"), (0x6F183A7B, "sub ecx, eax"),
                 (0x6F183A7D, "mov eax, dword ptr [esi + 0x40]"), (0x6F183A80, "lea eax, [eax + ecx*4]"),
                 (0x6F183A83, "mov dword ptr [ebp - 4], eax"), (0x6F183A86, "test eax, eax"),
                 (0x6F183A88, "je 0x6f183aee"), (0x6F183A8A, "mov ecx, dword ptr [esi + 0x30]"),
                 (0x6F183A8D, "add eax, 8"), (0x6F183A90, "push eax"), (0x6F183A91, "call 0x6f1a2f40"),
                 (0x6F183A96, "mov ebx, dword ptr [ebp - 4]"), (0x6F183A99, "mov ecx, esi"),
                 (0x6F183A9B, "mov word ptr [esi + 0x2c], ax"), (0x6F183A9F, "mov eax, dword ptr [esi]"),
                 (0x6F183AA1, "push dword ptr [ebx + 4]"), (0x6F183AA4, "call dword ptr [eax + 0x20]"),
                 (0x6F183AA7, "test byte ptr [ebx], 0x80"), (0x6F183AAA, "je 0x6f183abb"),
                 (0x6F183AAC, "mov eax, dword ptr [esi]"), (0x6F183AAE, "push ecx"), (0x6F183AAF, "mov ecx, esi"),
                 (0x6F183AB1, "mov dword ptr [esp], 0x3f800000"), (0x6F183AB8, "call dword ptr [eax + 0x2c]"),
                 (0x6F183ABB, "mov ecx, dword ptr [ebx]"), (0x6F183ABD, "mov eax, ecx"), (0x6F183ABF, "and eax, 0x40"),
                 (0x6F183AC2, "mov edx, ecx"), (0x6F183AC4, "mov dword ptr [ebp - 0x10], eax"),
                 (0x6F183AC4, "mov dword ptr [ebp - 0x10], eax"), (0x6F183AC7, "mov ebx, ecx"),
                 (0x6F183AC9, "mov eax, ecx"), (0x6F183ACB, "and edx, 0x100"), (0x6F183AD1, "and eax, 0x800"),
                 (0x6F183AD6, "mov dword ptr [ebp - 8], edx"), (0x6F183AD9, "or edi, eax"), (0x6F183ADB, "and ebx, 0x200"),
                 (0x6F183AE1, "mov eax, dword ptr [ebp - 4]"), (0x6F183AE4, "and ecx, 0xfffff53f"),
                 (0x6F183AEA, "mov dword ptr [eax], ecx"), (0x6F183AEC, "jmp 0x6f183b00"),
                 (0x6F183AEE, "or eax, 0xffffffff"), (0x6F183AF1, "mov ecx, esi"),
                 (0x6F183AF3, "mov word ptr [esi + 0x2c], ax"), (0x6F183AF7, "mov eax, dword ptr [esi]"),
                 (0x6F183AF9, "push -1"), (0x6F183AFB, "call dword ptr [eax + 0x20]"), (0x6F183AFE, "xor edx, edx"),
                 (0x6F183B00, "mov ecx, dword ptr [esi + 0x20]"), (0x6F183B03, "test ecx, ecx"),
                 (0x6F183B05, "je 0x6f183b9a"), (0x6F183B0B, "test edx, edx"), (0x6F183B0D, "jne 0x6f183b28"),
                 (0x6F183B0F, "test ebx, ebx"), (0x6F183B11, "je 0x6f183b1a"), (0x6F183B13, "xor edx, edx"),
                 (0x6F183B15, "call 0x6f1330d0"), (0x6F183B1A, "movzx eax, word ptr [esi + 0x2c]"),
                 (0x6F183B1E, "cmp ax, -1"), (0x6F183B22, "jg 0x6f183b31"), (0x6F183B24, "xor edx, edx"),
                 (0x6F183B26, "jmp 0x6f183b34"), (0x6F183B2C, "lea edx, [ebx + 1]"), (0x6F183B31, "movsx edx, ax"),
                 (0x6F183B34, "mov ecx, dword ptr [esi + 0x20]"), (0x6F183B37, "neg edi"), (0x6F183B39, "sbb edi, edi"),
                 (0x6F183B3B, "and edi, 8"), (0x6F183B3E, "push edi"), (0x6F183B3F, "call 0x6f12fa70"),
                 (0x6F183B44, "mov eax, dword ptr [ebp - 8]"), (0x6F183B47, "test eax, eax"),
                 (0x6F183B49, "jne 0x6f183b4f"), (0x6F183B4B, "test ebx, ebx"), (0x6F183B4D, "je 0x6f183b5a"),
                 (0x6F183B4F, "mov edx, dword ptr [ebp - 0xc]"), (0x6F183B52, "mov ecx, dword ptr [esi + 0x20]"),
                 (0x6F183B55, "call 0x6f1330d0"), (0x6F183B5A, "cmp dword ptr [ebp - 0x10], 0"),
                 (0x6F183B5E, "je 0x6f183b9a"), (0x6F183B60, "mov eax, dword ptr [0x6fbe3d6c]"),
                 (0x6F183B65, "movzx ecx, word ptr [esi + 0x2c]"), (0x6F183B69, "add eax, 0x6b"),
                 (0x6F183B6C, "and eax, 0xff"), (0x6F183B71, "mov dword ptr [0x6fbe3d6c], eax"),
                 (0x6F183B76, "cmp cx, -1"), (0x6F183B7A, "jg 0x6f183b8e"),
                 (0x6F183B7C, "mov ecx, dword ptr [esi + 0x20]"), (0x6F183B7F, "xor edx, edx"), (0x6F183B81, "push eax"),
                 (0x6F183B82, "call 0x6f12f500"), (0x6F183B8D, "ret"), (0x6F183B8E, "movsx edx, cx"),
                 (0x6F183B91, "mov ecx, dword ptr [esi + 0x20]"), (0x6F183B94, "push eax"), (0x6F183B95, "call 0x6f12f500")],
    0x6F12FA70: [(0x6F12FA70, "push ebp"), (0x6F12FA71, "mov ebp, esp"), (0x6F12FA73, "mov ecx, dword ptr [ecx + 0x98]"),
                 (0x6F12FA79, "test ecx, ecx"), (0x6F12FA7B, "jne 0x6f12fa8a"), (0x6F12FA7D, "push 3"),
                 (0x6F12FA7F, "call 0x6f120622"), (0x6F12FA84, "xor eax, eax"), (0x6F12FA86, "pop ebp"),
                 (0x6F12FA87, "ret 4"), (0x6F12FA8A, "push dword ptr [ebp + 8]"), (0x6F12FA8D, "call 0x6f77a4a0"),
                 (0x6F12FA92, "neg eax"), (0x6F12FA94, "sbb eax, eax"), (0x6F12FA96, "neg eax"), (0x6F12FA98, "pop ebp"),
                 (0x6F12FA99, "ret 4")],
    0x6F77A4A0: [(0x6F77A4A0, "push ebp"), (0x6F77A4A1, "mov ebp, esp"), (0x6F77A4A3, "push esi"),
                 (0x6F77A4A4, "mov esi, dword ptr [ecx + 0x44]"), (0x6F77A4A7, "cmp edx, dword ptr [esi + 0xc]"),
                 (0x6F77A4AA, "jae 0x6f77a4b7"), (0x6F77A4AC, "mov eax, dword ptr [esi + 8]"),
                 (0x6F77A4AF, "lea edx, [edx + edx*2]"), (0x6F77A4B2, "movzx edx, byte ptr [eax + edx*4 + 8]"),
                 (0x6F77A4B7, "cmp edx, 0xff"), (0x6F77A4BD, "jne 0x6f77a4cd"), (0x6F77A4BF, "push 1"),
                 (0x6F77A4C1, "call 0x6f120622"), (0x6F77A4C6, "xor eax, eax"), (0x6F77A4C8, "pop esi"),
                 (0x6F77A4C9, "pop ebp"), (0x6F77A4CA, "ret 4"), (0x6F77A4CD, "push dword ptr [ebp + 8]"),
                 (0x6F77A4D0, "push edx"), (0x6F77A4D1, "mov edx, esi"), (0x6F77A4D3, "call 0x6f77b8e0"),
                 (0x6F77A4D8, "mov eax, 1"), (0x6F77A4DD, "pop esi"), (0x6F77A4DE, "pop ebp"), (0x6F77A4DF, "ret 4")],
    0x6F77A450: [(0x6F77A450, "push ebp"), (0x6F77A451, "mov ebp, esp"), (0x6F77A453, "push esi"),
                 (0x6F77A454, "push edi"), (0x6F77A455, "mov edi, ecx"), (0x6F77A457, "lea edx, [edx + edx*2]"),
                 (0x6F77A45A, "mov esi, dword ptr [edi + 0x44]"), (0x6F77A45D, "mov eax, dword ptr [esi + 8]"),
                 (0x6F77A460, "cmp byte ptr [eax + edx*4 + 8], 0xff"), (0x6F77A465, "lea ecx, [eax + edx*4]"),
                 (0x6F77A468, "jne 0x6f77a479"), (0x6F77A46A, "push 1"), (0x6F77A46C, "call 0x6f120622"),
                 (0x6F77A471, "pop edi"), (0x6F77A472, "xor eax, eax"), (0x6F77A474, "pop esi"), (0x6F77A475, "pop ebp"),
                 (0x6F77A476, "ret 4"), (0x6F77A479, "lea edx, [esi + 0x18]"), (0x6F77A47C, "call 0x6f77b2d0"),
                 (0x6F77A481, "push dword ptr [ebp + 8]"), (0x6F77A484, "mov edx, esi"), (0x6F77A486, "mov ecx, edi"),
                 (0x6F77A488, "push eax"), (0x6F77A489, "call 0x6f77b8e0"), (0x6F77A48E, "pop edi"),
                 (0x6F77A48F, "mov eax, 1"), (0x6F77A494, "pop esi"), (0x6F77A495, "pop ebp"), (0x6F77A496, "ret 4")],
    0x6F12FA10: [(0x6F12FA10, "push ebp"), (0x6F12FA11, "mov ebp, esp"), (0x6F12FA13, "mov ecx, dword ptr [ecx + 0x98]"),
                 (0x6F12FA19, "test ecx, ecx"), (0x6F12FA1B, "jne 0x6f12fa2a"), (0x6F12FA1D, "push 3"),
                 (0x6F12FA1F, "call 0x6f120622"), (0x6F12FA24, "xor eax, eax"), (0x6F12FA26, "pop ebp"),
                 (0x6F12FA27, "ret 4"), (0x6F12FA2A, "pop ebp"), (0x6F12FA2B, "jmp 0x6f77a450")],
    0x6F77B8E0: [(0x6F77B8E0, "push ebp"), (0x6F77B8E1, "mov ebp, esp"), (0x6F77B8E3, "sub esp, 0x10"),
                 (0x6F77B8E6, "push ebx"), (0x6F77B8E7, "push esi"), (0x6F77B8E8, "mov esi, ecx"),
                 (0x6F77B8EA, "mov ebx, edx"), (0x6F77B8EC, "push edi"), (0x6F77B8ED, "movzx edi, byte ptr [ebp + 8]"),
                 (0x6F77B8F1, "mov dword ptr [ebp - 8], ebx"), (0x6F77B8F4, "cmp edi, dword ptr [esi + 0xc]"),
                 (0x6F77B8F7, "jae 0x6f77ba26"), (0x6F77B8FD, "mov edx, dword ptr [ebp + 0xc]"),
                 (0x6F77B900, "test dl, 8"), (0x6F77B903, "je 0x6f77b909"),
                 (0x6F77B905, "or dword ptr [esi + 0x54], 0x20"), (0x6F77B909, "mov eax, dword ptr [ebx + 0x18]"),
                 (0x6F77B90C, "mov ebx, edx"), (0x6F77B90E, "imul ecx, edi, 0x8c"), (0x6F77B914, "shr ebx, 1"),
                 (0x6F77B916, "not ebx"), (0x6F77B918, "and ebx, 1"), (0x6F77B91B, "mov eax, dword ptr [ecx + eax]"),
                 (0x6F77B91E, "mov dword ptr [ebp - 0xc], eax"), (0x6F77B921, "movzx eax, byte ptr [esi + 0x58]"),
                 (0x6F77B925, "mov dword ptr [ebp - 4], eax"), (0x6F77B928, "mov eax, dword ptr [esi + 0x54]"),
                 (0x6F77B92B, "mov ecx, eax"), (0x6F77B92D, "and ecx, 0x40"),
                 (0x6F77B930, "mov dword ptr [ebp + 0xc], ecx"), (0x6F77B933, "je 0x6f77b939"),
                 (0x6F77B935, "test al, 0x10"), (0x6F77B937, "jne 0x6f77b93c"), (0x6F77B939, "or edx, 4"),
                 (0x6F77B93C, "mov cl, byte ptr [ebp + 8]"), (0x6F77B93F, "or eax, 0x40"),
                 (0x6F77B942, "mov byte ptr [esi + 0x58], cl"), (0x6F77B945, "mov dword ptr [esi + 0x54], eax"),
                 (0x6F77B948, "mov dword ptr [ebp + 8], 0"), (0x6F77B94F, "test al, al"), (0x6F77B951, "jns 0x6f77b96a"),
                 (0x6F77B953, "test dl, 4"), (0x6F77B956, "je 0x6f77b961"), (0x6F77B958, "mov dword ptr [ebp + 8], 0")],
    0x6F186820: [(0x6F186820, "push ebp"), (0x6F186821, "mov ebp, esp"), (0x6F186826, "and dword ptr [ebp + 8], 0xffffff"),
                 (0x6F18682E, "mov ebx, ecx"), (0x6F186830, "mov dword ptr [ebp - 4], edx"),
                 (0x6F18683C, "cmp byte ptr [ebx + 0x34], 0"), (0x6F186840, "je 0x6f186879"),
                 (0x6F186842, "movzx eax, byte ptr [ebx + 0x36]"), (0x6F18684F, "mov eax, dword ptr [ebx + 0x40]"),
                 (0x6F186852, "lea eax, [eax + ecx*4]"), (0x6F186859, "mov eax, dword ptr [eax + 0x10]"),
                 (0x6F18685C, "mov eax, dword ptr [eax]"), (0x6F186867, "mov eax, dword ptr [ebx + 0x30]"),
                 (0x6F18686A, "mov eax, dword ptr [eax + 0x24]"), (0x6F18686D, "mov eax, dword ptr [eax + ecx*4 + 0x10]"),
                 (0x6F186871, "not eax"), (0x6F186873, "and eax, 1"), (0x6F186876, "mov dword ptr [ebp - 0xc], eax"),
                 (0x6F186879, "cmp byte ptr [ebx + 0x34], 0"), (0x6F186886, "movzx eax, byte ptr [ebx + 0x35]"),
                 (0x6F186893, "mov eax, dword ptr [ebx + 0x40]"), (0x6F186899, "test eax, eax"),
                 (0x6F18689D, "mov eax, dword ptr [eax]"), (0x6F18689F, "and eax, 0x1000000"),
                 (0x6F1868A4, "mov dword ptr [ebp - 8], eax"), (0x6F1868A7, "lea ecx, [ebx + 0x34]"),
                 (0x6F1868AA, "call 0x6f1837e0"), (0x6F1868AF, "mov ecx, dword ptr [ebp + 8]"),
                 (0x6F1868B2, "mov esi, eax"), (0x6F1868B4, "and ecx, 0xfc0"),
                 (0x6F1868BA, "mov dword ptr [ebp - 0x10], esi"), (0x6F1868BD, "lea eax, [esi + 8]"),
                 (0x6F1868C0, "mov dword ptr [esi], ecx"), (0x6F1868C2, "mov dword ptr [esi + 4], 0xfffffffe"),
                 (0x6F1868C9, "cmp dword ptr [eax + 4], 1"), (0x6F1868CD, "jae 0x6f1868e0"),
                 (0x6F1868CF, "cmp dword ptr [eax], 1"), (0x6F1868D2, "jae 0x6f1868e0"), (0x6F1868D4, "push 1"),
                 (0x6F1868D8, "call 0x6f183f40"), (0x6F1868DD, "lea eax, [esi + 8]"),
                 (0x6F1868E0, "mov ecx, dword ptr [ebp - 4]"), (0x6F1868E3, "mov dword ptr [eax + 4], 1"),
                 (0x6F1868EA, "mov eax, dword ptr [esi + 0x10]"), (0x6F1868ED, "mov dword ptr [eax], ecx"),
                 (0x6F1868EF, "mov ecx, dword ptr [ebx + 0x20]"), (0x6F1868F2, "test ecx, ecx"),
                 (0x6F1868F4, "je 0x6f186a32"), (0x6F1868FA, "call 0x6f12f610"),
                 (0x6F1868FF, "mov ecx, dword ptr [ebp - 4]"), (0x6F186902, "cmp ecx, eax"),
                 (0x6F186904, "jae 0x6f186a32"), (0x6F18690A, "lea eax, [ebp - 0x30]"),
                 (0x6F18690F, "mov ecx, dword ptr [ebx + 0x20]"), (0x6F186912, "push eax"),
                 (0x6F186913, "call 0x6f12f630"), (0x6F186918, "mov eax, dword ptr [ebp - 0x28]"),
                 (0x6F18691B, "movd xmm0, eax"), (0x6F18691F, "cvtdq2pd xmm0, xmm0"), (0x6F186923, "shr eax, 0x1f"),
                 (0x6F186926, "addsd xmm0, qword ptr [eax*8 + 0x6f9517c0]"), (0x6F18692F, "mov eax, dword ptr [ebp + 8]"),
                 (0x6F186932, "cvtpd2ps xmm0, xmm0"), (0x6F186936, "divss xmm0, dword ptr [0x6f95668c]"),
                 (0x6F18693E, "movss dword ptr [ebp - 4], xmm0"), (0x6F186943, "test al, 3"),
                 (0x6F186945, "je 0x6f18699a"), (0x6F186947, "cmp dword ptr [ebp - 8], 0"), (0x6F18694B, "je 0x6f18697c"),
                 (0x6F18694D, "dec byte ptr [ebx + 0x34]"), (0x6F186950, "jne 0x6f18695a"),
                 (0x6F186952, "mov word ptr [ebx + 0x35], 0"), (0x6F186958, "jmp 0x6f186967"),
                 (0x6F18695A, "movzx eax, byte ptr [ebx + 0x35]"), (0x6F18695E, "xor edx, edx"), (0x6F186960, "inc eax"),
                 (0x6F186961, "div dword ptr [ebx + 0x3c]"), (0x6F186964, "mov byte ptr [ebx + 0x35], dl"),
                 (0x6F186967, "mov eax, 0xfffffffe"), (0x6F18696C, "mov ecx, ebx"),
                 (0x6F18696E, "mov word ptr [ebx + 0x2c], ax"), (0x6F186972, "mov eax, dword ptr [ebx]"),
                 (0x6F186974, "push -1"), (0x6F186976, "call dword ptr [eax + 0x20]"),
                 (0x6F186979, "mov eax, dword ptr [ebp + 8]"), (0x6F18697C, "cmp dword ptr [ebp - 0xc], 0"),
                 (0x6F186980, "je 0x6f18698e"), (0x6F186982, "test al, 2"), (0x6F186984, "jne 0x6f18698e"),
                 (0x6F186986, "lea ecx, [ebx + 0x34]"), (0x6F186989, "call 0x6f184260"),
                 (0x6F18698E, "fld dword ptr [ebp - 4]"), (0x6F186991, "pop edi"), (0x6F186994, "mov esp, ebp"),
                 (0x6F186997, "ret 4"), (0x6F18699A, "test eax, 0x1000"), (0x6F18699F, "je 0x6f186a08"),
                 (0x6F1869A1, "cmp byte ptr [ebx + 0x34], 0"), (0x6F1869A5, "je 0x6f1869bc"),
                 (0x6F1869A7, "movzx eax, byte ptr [ebx + 0x35]"), (0x6F1869B4, "mov eax, dword ptr [ebx + 0x40]"),
                 (0x6F1869BA, "jmp 0x6f1869be"), (0x6F1869BC, "xor eax, eax"),
                 (0x6F1869BE, "mov dword ptr [ebp + 8], eax"), (0x6F1869C1, "cmp esi, eax"), (0x6F1869C3, "je 0x6f1869de"),
                 (0x6F1869C5, "push dword ptr [ebp - 0x10]"), (0x6F1869C8, "mov esi, dword ptr [eax]"),
                 (0x6F1869CA, "mov ecx, eax"), (0x6F1869CC, "call 0x6f1816a0"),
                 (0x6F1869D1, "mov eax, dword ptr [ebp + 8]"), (0x6F1869D4, "lea ecx, [ebx + 0x34]"),
                 (0x6F1869D7, "mov dword ptr [eax], esi"), (0x6F1869D9, "call 0x6f184260"),
                 (0x6F1869DE, "mov eax, 0xfffffffe"), (0x6F1869E3, "mov ecx, ebx"),
                 (0x6F1869E5, "mov word ptr [ebx + 0x2c], ax"), (0x6F1869E9, "mov eax, dword ptr [ebx]"),
                 (0x6F1869EB, "call dword ptr [eax + 0x40]"), (0x6F1869EE, "cmp eax, -2"), (0x6F1869F1, "je 0x6f18698e"),
                 (0x6F1869F3, "mov eax, dword ptr [ebx]"), (0x6F1869F5, "mov ecx, ebx"), (0x6F1869F7, "push -1"),
                 (0x6F1869F9, "call dword ptr [eax + 0x20]"), (0x6F1869FC, "fld dword ptr [ebp - 4]"),
                 (0x6F1869FF, "pop edi"), (0x6F186A00, "pop esi"), (0x6F186A05, "ret 4"),
                 (0x6F186A08, "cmp byte ptr [ebx + 0x34], 1"), (0x6F186A0C, "jbe 0x6f1869de"),
                 (0x6F186A10, "dec byte ptr [ebx + 0x34]"), (0x6F186A13, "jne 0x6f186a1d"),
                 (0x6F186A15, "mov word ptr [ebx + 0x35], 0"), (0x6F186A1B, "jmp 0x6f186a2a"),
                 (0x6F186A1D, "movzx eax, byte ptr [ebx + 0x35]"), (0x6F186A21, "xor edx, edx"), (0x6F186A23, "inc eax"),
                 (0x6F186A24, "div dword ptr [ebx + 0x3c]"), (0x6F186A27, "mov byte ptr [ebx + 0x35], dl"),
                 (0x6F186A2A, "cmp byte ptr [ebx + 0x34], 1"), (0x6F186A2E, "ja 0x6f186a10"),
                 (0x6F186A30, "jmp 0x6f1869de"), (0x6F186A32, "dec byte ptr [ebx + 0x34]"), (0x6F186A35, "jne 0x6f186a3f"),
                 (0x6F186A37, "mov word ptr [ebx + 0x35], 0"), (0x6F186A3D, "jmp 0x6f186a4f"),
                 (0x6F186A3F, "movzx eax, byte ptr [ebx + 0x36]"), (0x6F186A43, "xor edx, edx"), (0x6F186A45, "dec eax"),
                 (0x6F186A46, "add eax, dword ptr [ebx + 0x3c]"), (0x6F186A49, "div dword ptr [ebx + 0x3c]"),
                 (0x6F186A4C, "mov byte ptr [ebx + 0x36], dl"), (0x6F186A4F, "test byte ptr [ebp + 8], 3"),
                 (0x6F186A53, "jne 0x6f186a83"), (0x6F186A55, "cmp byte ptr [ebx + 0x34], 1"),
                 (0x6F186A59, "jbe 0x6f186a83"), (0x6F186A5B, "jmp 0x6f186a60"), (0x6F186A5D, "lea ecx, [ecx]"),
                 (0x6F186A60, "dec byte ptr [ebx + 0x34]"), (0x6F186A63, "jne 0x6f186a6d"),
                 (0x6F186A65, "mov word ptr [ebx + 0x35], 0"), (0x6F186A6B, "jmp 0x6f186a7d"),
                 (0x6F186A6D, "movzx eax, byte ptr [ebx + 0x36]"), (0x6F186A73, "dec eax"),
                 (0x6F186A74, "add eax, dword ptr [ebx + 0x3c]"), (0x6F186A77, "div dword ptr [ebx + 0x3c]"),
                 (0x6F186A7A, "mov byte ptr [ebx + 0x36], dl"), (0x6F186A7D, "cmp byte ptr [ebx + 0x34], 1"),
                 (0x6F186A81, "ja 0x6f186a60"), (0x6F186A83, "fldz"), (0x6F186A85, "pop edi"), (0x6F186A86, "pop esi"),
                 (0x6F186A87, "pop ebx"), (0x6F186A88, "mov esp, ebp"), (0x6F186A8A, "pop ebp"), (0x6F186A8B, "ret 4")],
    0x6F186590: [(0x6F186590, "push ebp"), (0x6F186597, "mov ebx, ecx"), (0x6F186599, "mov dword ptr [ebp - 4], edx"),
                 (0x6F18659D, "mov esi, dword ptr [ebx + 0x30]"), (0x6F1865A0, "test esi, esi"),
                 (0x6F1865A2, "jne 0x6f1865ae"), (0x6F1865A4, "fldz"), (0x6F1865AB, "ret 8"),
                 (0x6F1865AE, "and dword ptr [ebp + 0xc], 0xffffff"), (0x6F186625, "lea ecx, [ebx + 0x34]"),
                 (0x6F186628, "call 0x6f1837e0"), (0x6F18662D, "mov edx, eax"),
                 (0x6F18662F, "mov eax, dword ptr [ebp + 0xc]"), (0x6F186637, "and ecx, 0xfc0"),
                 (0x6F18663D, "and eax, 4"), (0x6F186640, "mov dword ptr [edx], ecx"),
                 (0x6F186645, "mov ecx, dword ptr [ebp - 4]"), (0x6F186648, "push esi"), (0x6F186649, "push eax"),
                 (0x6F18664A, "push dword ptr [ebp - 4]"), (0x6F18664D, "mov ecx, dword ptr [ecx]"),
                 (0x6F18664F, "push dword ptr [ebp + 8]"), (0x6F186652, "mov dword ptr [edx + 4], ecx"),
                 (0x6F186655, "mov ecx, dword ptr [ebx + 0x30]"), (0x6F186658, "add ecx, 0x18"),
                 (0x6F18665B, "call 0x6f182ce0"), (0x6F186660, "mov eax, dword ptr [ebp - 8]"),
                 (0x6F186663, "cmp dword ptr [eax + 0xc], 0"), (0x6F186667, "jne 0x6f1866c1"),
                 (0x6F186669, "dec byte ptr [ebx + 0x34]"), (0x6F18666C, "jne 0x6f186676"),
                 (0x6F18666E, "mov word ptr [ebx + 0x35], 0"), (0x6F186674, "jmp 0x6f186686"),
                 (0x6F186676, "movzx eax, byte ptr [ebx + 0x36]"), (0x6F18667A, "xor edx, edx"), (0x6F18667C, "dec eax"),
                 (0x6F18667D, "add eax, dword ptr [ebx + 0x3c]"), (0x6F186680, "div dword ptr [ebx + 0x3c]"),
                 (0x6F186683, "mov byte ptr [ebx + 0x36], dl"), (0x6F186686, "mov eax, dword ptr [ebp + 0xc]"),
                 (0x6F186689, "test al, 3"), (0x6F18668B, "jne 0x6f1866b6"), (0x6F18668D, "cmp byte ptr [ebx + 0x34], 1"),
                 (0x6F186691, "jbe 0x6f1866b6"), (0x6F186693, "dec byte ptr [ebx + 0x34]"), (0x6F186696, "jne 0x6f1866a0"),
                 (0x6F186698, "mov word ptr [ebx + 0x35], 0"), (0x6F18669E, "jmp 0x6f1866b0"),
                 (0x6F1866A0, "movzx eax, byte ptr [ebx + 0x36]"), (0x6F1866A4, "xor edx, edx"), (0x6F1866A6, "dec eax"),
                 (0x6F1866A7, "add eax, dword ptr [ebx + 0x3c]"), (0x6F1866AA, "div dword ptr [ebx + 0x3c]"),
                 (0x6F1866AD, "mov byte ptr [ebx + 0x36], dl"), (0x6F1866B0, "cmp byte ptr [ebx + 0x34], 1"),
                 (0x6F1866B4, "ja 0x6f186693"), (0x6F1866B6, "fldz"), (0x6F1866B8, "pop edi"), (0x6F1866B9, "pop esi"),
                 (0x6F1866BA, "pop ebx"), (0x6F1866BB, "mov esp, ebp"), (0x6F1866BD, "pop ebp"), (0x6F1866BE, "ret 8"),
                 (0x6F1866C1, "mov edx, dword ptr [ebp + 0xc]"), (0x6F1866C4, "test dl, 0x30")],
    0x6F183970: [(0x6F183970, "push esi"), (0x6F183971, "mov esi, ecx"), (0x6F183973, "test esi, esi"),
                 (0x6F183975, "je 0x6f183a27"), (0x6F18397B, "mov eax, dword ptr [esi]"),
                 (0x6F18397D, "call dword ptr [eax + 0x68]"), (0x6F183980, "test eax, eax"), (0x6F183982, "je 0x6f183991"),
                 (0x6F183984, "mov eax, dword ptr [esi]"), (0x6F183986, "mov ecx, esi"),
                 (0x6F183988, "call dword ptr [eax + 0x6c]"), (0x6F18398B, "test eax, eax"),
                 (0x6F18398D, "jne 0x6f183991"), (0x6F18398F, "pop esi"), (0x6F183990, "ret"),
                 (0x6F183991, "cmp byte ptr [esi + 0x34], 0"), (0x6F183995, "je 0x6f1839ac"),
                 (0x6F183997, "movzx eax, byte ptr [esi + 0x35]"), (0x6F18399B, "lea ecx, [eax*8]"),
                 (0x6F1839A2, "sub ecx, eax"), (0x6F1839A4, "mov eax, dword ptr [esi + 0x40]"),
                 (0x6F1839A7, "lea edx, [eax + ecx*4]"), (0x6F1839AA, "jmp 0x6f1839ae"), (0x6F1839AC, "xor edx, edx"),
                 (0x6F1839AE, "movzx eax, word ptr [esi + 0x2c]"), (0x6F1839B2, "cmp ax, -1"),
                 (0x6F1839B6, "jle 0x6f1839de"), (0x6F1839B8, "cwde"), (0x6F1839B9, "lea ecx, [eax*8]"),
                 (0x6F1839C0, "sub ecx, eax"), (0x6F1839C2, "mov eax, dword ptr [esi + 0x30]"),
                 (0x6F1839C5, "mov eax, dword ptr [eax + 0x24]"), (0x6F1839C8, "mov eax, dword ptr [eax + ecx*4 + 0x10]"),
                 (0x6F1839CC, "not eax"), (0x6F1839CE, "test al, 1"), (0x6F1839D0, "jne 0x6f1839f5"),
                 (0x6F1839D2, "test edx, edx"), (0x6F1839D4, "je 0x6f1839de"), (0x6F1839D6, "test dword ptr [edx], 0x400"),
                 (0x6F1839DC, "jne 0x6f1839f5"), (0x6F1839DE, "cmp byte ptr [esi + 0x34], 1"),
                 (0x6F1839E2, "ja 0x6f1839fb"), (0x6F1839E4, "test edx, edx"), (0x6F1839E6, "je 0x6f183a27"),
                 (0x6F1839E8, "or dword ptr [edx], 0x1000000"), (0x6F1839EE, "mov eax, 1"), (0x6F1839F3, "pop esi"),
                 (0x6F1839F4, "ret"), (0x6F1839F5, "cmp byte ptr [esi + 0x34], 1"), (0x6F1839F9, "jbe 0x6f183a15"),
                 (0x6F1839FB, "dec byte ptr [esi + 0x34]"), (0x6F1839FE, "jne 0x6f183a08"),
                 (0x6F183A00, "mov word ptr [esi + 0x35], 0"), (0x6F183A06, "jmp 0x6f183a15"),
                 (0x6F183A08, "movzx eax, byte ptr [esi + 0x35]"), (0x6F183A0C, "xor edx, edx"), (0x6F183A0E, "inc eax"),
                 (0x6F183A0F, "div dword ptr [esi + 0x3c]"), (0x6F183A12, "mov byte ptr [esi + 0x35], dl"),
                 (0x6F183A15, "mov eax, 0xfffffffe"), (0x6F183A1A, "mov ecx, esi"),
                 (0x6F183A1C, "mov word ptr [esi + 0x2c], ax"), (0x6F183A20, "mov eax, dword ptr [esi]"),
                 (0x6F183A22, "push -1"), (0x6F183A24, "call dword ptr [eax + 0x20]"), (0x6F183A27, "mov eax, 1"),
                 (0x6F183A2C, "pop esi"), (0x6F183A2D, "ret")],
    0x6F12FA50: [(0x6F12FA50, "push ebp"), (0x6F12FA51, "mov ebp, esp"), (0x6F12FA53, "mov ecx, dword ptr [ecx + 0x98]"),
                 (0x6F12FA59, "test ecx, ecx"), (0x6F12FA5B, "je 0x6f12fa63"), (0x6F12FA5D, "pop ebp"),
                 (0x6F12FA5E, "jmp 0x6f778410"), (0x6F12FA63, "pop ebp"), (0x6F12FA64, "ret 4")],
    0x6F186E90: [(0x6F186E90, "push esi"), (0x6F186E91, "push edi"), (0x6F186E92, "mov edi, edx"),
                 (0x6F186E94, "mov esi, ecx"), (0x6F186E96, "call 0x6f183290"), (0x6F186E9B, "test edi, edi"),
                 (0x6F186E9D, "je 0x6f186eb6"), (0x6F186E9F, "mov ecx, edi"), (0x6F186EA1, "call 0x6f04f200"),
                 (0x6F186EA6, "push esi"), (0x6F186EA7, "mov edx, 0x6f183970"),
                 (0x6F186EAC, "mov dword ptr [esi + 0x20], eax"), (0x6F186EAF, "mov ecx, eax"),
                 (0x6F186EB1, "call 0x6f12fa50"), (0x6F186EB6, "pop edi")],
    0x6F185250: [(0x6F1853C5, "mov edx, 0x6f183970"), (0x6F1853CB, "call 0x6f12fa50")],
    0x6F186A90: [(0x6F186C2F, "mov edx, 0x6f183970"), (0x6F186C35, "call 0x6f12fa50")],
    0x6F6356E0: [(0x6F6356E0, "push ebp"), (0x6F6356E6, "mov eax, dword ptr [0x6fbe4238]"),
                 (0x6F6356EE, "mov ax, word ptr [eax + 0x2c]"), (0x6F6356F2, "mov edi, ecx"),
                 (0x6F6356F4, "movzx esi, word ptr [edi + 0x2c]"), (0x6F6356F8, "movzx edx, word ptr [edi + 0x2e]"),
                 (0x6F6356FC, "and ax, si"), (0x6F635709, "and edx, esi"), (0x6F635711, "test dx, dx"),
                 (0x6F63571C, "call dword ptr [eax + 0xf8]")],
    0x6F6A6050: [(0x6F6A6050, "push ebp"), (0x6F6A612F, "cmp dword ptr [ebp + 0xc], 0"), (0x6F6A6139, "je 0x6f6a6161"),
                 (0x6F6A613B, "mov edx, dword ptr [edx + 0x8c]"), (0x6F6A614D, "test edi, edi"),
                 (0x6F6A6151, "mov ecx, esi"), (0x6F6A6153, "sete al"), (0x6F6A6156, "push eax"),
                 (0x6F6A6157, "mov eax, dword ptr [edx + 0x90]"), (0x6F6A615D, "push 0"), (0x6F6A615F, "jmp 0x6f6a6171"),
                 (0x6F6A6161, "xor eax, eax"), (0x6F6A6163, "test edi, edi"), (0x6F6A6165, "push 1"),
                 (0x6F6A6167, "sete al"), (0x6F6A616A, "push eax"), (0x6F6A616B, "mov eax, dword ptr [edx + 0x8c]"),
                 (0x6F6A6171, "push 4"), (0x6F6A6173, "call eax"), (0x6F6A6175, "mov ecx, esi")],
    0x6F672D60: [(0x6F672E65, "call 0x6f67e7b0"), (0x6F672E98, "call 0x6f67e8c0"), (0x6F672EA9, "call 0x6f67e9d0"),
                 (0x6F672ECB, "call 0x6f67eb90")],
    0x6F66B7B0: [(0x6F66B7B0, "push ebp"), (0x6F66B7B5, "mov edi, dword ptr [ebp + 8]"), (0x6F66B7B8, "mov esi, ecx"),
                 (0x6F66B7BA, "push edi"), (0x6F66B7BB, "call 0x6f64be00"), (0x6F66B7C0, "cmp dword ptr [ebp + 0xc], 0"),
                 (0x6F66B7C4, "je 0x6f66b811"), (0x6F66B7C6, "mov eax, dword ptr [esi]"), (0x6F66B7CA, "push 1"),
                 (0x6F66B7CC, "push 0x200"), (0x6F66B7D1, "push 0"), (0x6F66B7D3, "mov eax, dword ptr [eax + 0x8c]"),
                 (0x6F66B7D9, "call eax"), (0x6F66B7DB, "fstp dword ptr [ebp + 8]"),
                 (0x6F66B7DE, "movss xmm0, dword ptr [ebp + 8]"), (0x6F66B7E3, "mov ecx, esi"),
                 (0x6F66B7E5, "ucomiss xmm0, dword ptr [0x6f950d84]"), (0x6F66B7EC, "push 1"), (0x6F66B7EE, "lahf"),
                 (0x6F66B7F2, "mov eax, dword ptr [esi]"), (0x6F66B7F4, "jp 0x6f66b803"),
                 (0x6F66B7F6, "mov eax, dword ptr [eax + 0x8c]"), (0x6F66B7FC, "push 0x200"),
                 (0x6F66B801, "jmp 0x6f66b80b"), (0x6F66B803, "mov eax, dword ptr [eax + 0x90]"), (0x6F66B809, "push 0"),
                 (0x6F66B80B, "push 4"), (0x6F66B80D, "call eax")],
    0x6F64C6A0: [(0x6F64C6A0, "push ebp"), (0x6F64C6A7, "mov edi, ecx"), (0x6F64C6B3, "cmp dword ptr [edi + 0x1fc], 0x20"),
                 (0x6F64C6BA, "jne 0x6f64c6c4"), (0x6F64C6BC, "call 0x6f64c650"), (0x6F64C71A, "cmp dword ptr [eax], 5"),
                 (0x6F64C71D, "jne 0x6f64c75d")],
    0x6F64C780: [(0x6F64C780, "push ebp"), (0x6F64C807, "push 0x11"), (0x6F64C809, "mov ecx, edi"),
                 (0x6F64C80B, "call 0x6f6776c0"), (0x6F64C86C, "call 0x6f6776c0"), (0x6F64C873, "call 0x6f64c440"),
                 (0x6F64C87B, "or ecx, eax"), (0x6F64C87D, "test ecx, ecx"), (0x6F64C87F, "je 0x6f64c89c")],
    0x6F67E8C0: [(0x6F67E8C0, "push ebp"), (0x6F67E8C7, "mov esi, ecx"),
                 (0x6F67E8C9, "test dword ptr [esi + 0x5c], 0x200"), (0x6F67E8D0, "je 0x6f67e9c7"),
                 (0x6F67E8D6, "and dword ptr [esi + 0x5c], 0xfffffffe"), (0x6F67E8DA, "push 0x1b"),
                 (0x6F67E8DC, "call 0x6f64c440")],
    0x6F67E9D0: [(0x6F67E9D0, "push ebp"), (0x6F67E9D7, "mov esi, ecx"),
                 (0x6F67E9D9, "test dword ptr [esi + 0x5c], 0x200"), (0x6F67E9E0, "je 0x6f67eaac"),
                 (0x6F67E9E6, "and dword ptr [esi + 0x5c], 0xfffffffe"), (0x6F67E9EA, "push 0x1b"),
                 (0x6F67E9EC, "call 0x6f6776c0")],
    0x6F67EB90: [(0x6F67EB90, "push ebp"), (0x6F67EBBB, "mov dword ptr [ebp - 0x48], ecx"),
                 (0x6F67EBBE, "and dword ptr [ecx + 0x5c], 0xfffffffe")],
    0x6F6147E0: [(0x6F6147E0, "push ebp"), (0x6F6147E8, "mov edi, ecx"), (0x6F6147EA, "mov esi, dword ptr [edi + 0x30]"),
                 (0x6F6147ED, "test esi, esi"), (0x6F6147EF, "jne 0x6f6147f8"), (0x6F6147F1, "call 0x6f038ae0"),
                 (0x6F6147F6, "mov esi, eax"), (0x6F6147F8, "push 0xb"), (0x6F6147FA, "mov ecx, esi"),
                 (0x6F6147FC, "call 0x6f6776c0")],
    0x6F61F880: [(0x6F61F937, "push 0x14"), (0x6F61F939, "mov ecx, edi"), (0x6F61F93B, "call 0x6f64c440")],
    0x6F62D500: [(0x6F62D508, "mov edi, ecx"), (0x6F62D50A, "mov esi, dword ptr [edi + 0x30]"),
                 (0x6F62D50D, "test esi, esi"), (0x6F62D50F, "jne 0x6f62d518"), (0x6F62D511, "call 0x6f038ae0"),
                 (0x6F62D516, "mov esi, eax"), (0x6F62D518, "push 0xb"), (0x6F62D51A, "mov ecx, esi"),
                 (0x6F62D51C, "call 0x6f64c440")],
    0x6F611010: [(0x6F6110B9, "mov ecx, dword ptr [esi + 0x30]"), (0x6F6110BC, "test ecx, ecx"),
                 (0x6F6110BE, "jne 0x6f6110c9"), (0x6F6110C0, "mov ecx, esi"), (0x6F6110C2, "call 0x6f038ae0"),
                 (0x6F6110C7, "mov ecx, eax"), (0x6F6110B4, "call 0x6f46e560")],
    0x6F613EF0: [(0x6F613EF0, "push ebp"), (0x6F613EF1, "mov ebp, esp"), (0x6F613EF3, "sub esp, 8"),
                 (0x6F613EF7, "mov esi, ecx"), (0x6F613EFA, "mov edi, dword ptr [esi + 0x30]"),
                 (0x6F613EFD, "test edi, edi"), (0x6F613EFF, "jne 0x6f613f08"), (0x6F613F01, "call 0x6f038ae0"),
                 (0x6F613F06, "mov edi, eax"), (0x6F613F08, "mov ecx, edi"), (0x6F613F0A, "call 0x6f46e560")],
    0x6F6145E0: [(0x6F614608, "mov edi, ecx"), (0x6F61460A, "mov dword ptr [ebp - 0x10], edi"),
                 (0x6F61460D, "mov ebx, dword ptr [edi + 0x30]"), (0x6F614610, "test ebx, ebx"),
                 (0x6F614612, "jne 0x6f61461b"), (0x6F614614, "call 0x6f038ae0"), (0x6F614619, "mov ebx, eax"),
                 (0x6F61461B, "mov ecx, ebx"), (0x6F61461D, "call 0x6f46e560")],
    0x6F62A1C0: [(0x6F62A1C0, "push ebp"), (0x6F62A263, "mov ecx, eax"), (0x6F62A265, "call 0x6f46e560"),
                 (0x6F62A26A, "mov ecx, dword ptr [edi + 0x30]"), (0x6F62A26D, "test ecx, ecx"),
                 (0x6F62A26F, "jne 0x6f62a27a"), (0x6F62A271, "mov ecx, edi"), (0x6F62A273, "call 0x6f038ae0"),
                 (0x6F62A278, "mov ecx, eax")],
    0x6F1330D0: [(0x6F1330D0, "mov ecx, dword ptr [ecx + 0x98]"), (0x6F1330D6, "test ecx, ecx"),
                 (0x6F1330D8, "jne 0x6f777b50"), (0x6F1330DE, "ret")],
    0x6F134BE0: [(0x6F134BE0, "mov ecx, dword ptr [ecx + 0x98]"), (0x6F134BE6, "test ecx, ecx"),
                 (0x6F134BE8, "jne 0x6f7784c0"), (0x6F134BEE, "xor eax, eax"), (0x6F134BF0, "ret")],
    0x6F777B50: [(0x6F777B50, "push edi"), (0x6F777B53, "mov eax, dword ptr [edi + 0x54]"), (0x6F777B56, "test al, al"),
                 (0x6F777B5A, "xor eax, eax"), (0x6F777B5C, "pop edi"), (0x6F777B5E, "test edx, edx"),
                 (0x6F777B60, "je 0x6f777b9b"), (0x6F777B66, "or eax, 0x10"),
                 (0x6F777B6C, "mov dword ptr [edi + 0x54], eax"), (0x6F777B93, "mov eax, 1"),
                 (0x6F777B9B, "and eax, 0xffffffef"), (0x6F777B9E, "mov dword ptr [edi + 0x54], eax")],
    0x6F7784C0: [(0x6F7784C0, "mov eax, dword ptr [ecx + 0x54]"), (0x6F7784C3, "and eax, 0x10"), (0x6F7784C6, "ret")],
    0x6F77A420: [(0x6F77A420, "test edx, edx"), (0x6F77A422, "je 0x6f77a429"),
                 (0x6F77A424, "or dword ptr [ecx + 0x54], 8"), (0x6F77A428, "ret"),
                 (0x6F77A429, "and dword ptr [ecx + 0x54], 0xfffffff7"), (0x6F77A42D, "ret")],
})
PINS_TITLES.update({
    0x6F653150: "CUnit vt+0x88 体 FUN_6f653150", 0x6F6A0B10: "挂件基类 vt+0x88 体 FUN_6f6a0b10",
    0x6F6356E0: "CUnit vt+0x98 体 FUN_6f6356e0", 0x6F182300: "CSpriteUber_ 绘制入口 FUN_6f182300（槽 +0xc）",
    0x6F1820C0: "CSpriteMini_ 绘制入口 FUN_6f1820c0（槽 +0xc）", 0x6F1825E0: "CSpriteMini_ 槽 +0x10 体 FUN_6f1825e0",
    0x6F1826C0: "CSpriteUber_ 槽 +0x10 体 FUN_6f1826c0", 0x6F12FAA0: "显式时间入口 FUN_6f12faa0", 0x6F12EE90: "全局帧钟入口 FUN_6f12ee90",
    0x6F12EF70: "步长入口 FUN_6f12ef70", 0x6F77A340: "帧钟推进体 FUN_6f77a340", 0x6F77A360: "步长推进体 FUN_6f77a360",
    0x6F77A4F0: "显式时间推进体 FUN_6f77a4f0", 0x6F154930: "帧钟读取体 FUN_6f154930", 0x6F77A1E0: "时间推进核 FUN_6f77a1e0",
    0x6F77BA30: "序列时间记录推进体 FUN_6f77ba30", 0x6F77BE00: "真取模体 FUN_6f77be00", 0x6F77B8A0: "全局序列钟推进体 FUN_6f77b8a0",
    0x6F186D60: "显式时间写体 FUN_6f186d60", 0x6F30D610: "游戏毫秒读取体 FUN_6f30d610", 0x6F1C5BB0: "显式时间写方甲 FUN_6f1c5bb0",
    0x6F35EFB0: "显式时间写方乙 FUN_6f35efb0", 0x6F368480: "显式时间写方丙 FUN_6f368480", 0x6F12F500: "置序列时刻入口 FUN_6f12f500",
    0x6F77A370: "置序列时刻体 FUN_6f77a370", 0x6F77A500: "速率写体 FUN_6f77a500", 0x6F183A30: "精灵序列初始化体 FUN_6f183a30",
    0x6F12FA70: "模型置序入口 FUN_6f12fa70", 0x6F77A4A0: "模型置序体 FUN_6f77a4a0", 0x6F77A450: "模型置序体（无引用入口的尾跳目标）FUN_6f77a450",
    0x6F12FA10: "零引用入口 FUN_6f12fa10", 0x6F77B8E0: "CAnim 置序体 FUN_6f77b8e0", 0x6F186820: "按索引请求体 FUN_6f186820",
    0x6F186590: "序列请求体 FUN_6f186590", 0x6F183970: "队尾推进体 FUN_6f183970", 0x6F12FA50: "模型回调登记入口 FUN_6f12fa50",
    0x6F186E90: "精灵挂模型体 FUN_6f186e90", 0x6F185250: "模型装载登记站甲 FUN_6f185250", 0x6F186A90: "模型装载登记站乙 FUN_6f186a90",
    0x6F6A6050: "双向站立请求体 FUN_6f6a6050", 0x6F66B7B0: "出生/站立切换体 FUN_6f66b7b0", 0x6F64C6A0: "单位站立切换回调 FUN_6f64c6a0",
    0x6F64C780: "单位行走切换回调 FUN_6f64c780", 0x6F672D60: "CUnit 槽 +0xc 更新体的四个死亡/腐朽/消散站 FUN_6f672d60",
    0x6F1330D0: "CAnim 旗 0x10 写入口 FUN_6f1330d0", 0x6F134BE0: "CAnim 旗 0x10 读入口 FUN_6f134be0",
    0x6F777B50: "CAnim 旗 0x10 写体 FUN_6f777b50", 0x6F7784C0: "CAnim 旗 0x10 读体 FUN_6f7784c0",
    0x6F77A420: "CAnim 旗 8 开关体 FUN_6f77a420", 0x6F12FB80: "模型派发前更新入口 FUN_6f12fb80", 0x6F6BC120: "出生/站立两路请求体 FUN_6f6bc120",
    0x6F67E8C0: "标签 2 请求体甲 FUN_6f67e8c0", 0x6F67E9D0: "标签 2 请求体乙 FUN_6f67e9d0", 0x6F67EB90: "标签 3 请求体 FUN_6f67eb90",
    0x6F611010: "技能宿主 FUN_6f611010", 0x6F613EF0: "增益宿主 FUN_6f613ef0", 0x6F6145E0: "技能宿主 FUN_6f6145e0",
    0x6F62A1C0: "技能宿主 FUN_6f62a1c0", 0x6F1DA540: "体 FUN_6f1da540", 0x6F6147E0: "体 FUN_6f6147e0", 0x6F61F880: "体 FUN_6f61f880",
    0x6F62D500: "体 FUN_6f62d500",
})

# S8 引擎侧调用站：键＝call 站；值＝(宿主入口, 自上一转移边界到 call 的指令窗 pins)
SITES = {
    0x6F6A0E95: (0x6F6A0D80, [(0x6F6A0E85, "mov eax, dword ptr [esi]"), (0x6F6A0E87, "mov ecx, esi"), (0x6F6A0E89, "push 0"), (0x6F6A0E8B, "push 0"), (0x6F6A0E8D, "push 0"), (0x6F6A0E8F, "mov eax, dword ptr [eax + 0x8c]"), (0x6F6A0E95, "call eax")]),
    0x6F6A0FFC: (0x6F6A0F60, [(0x6F6A0FEC, "mov eax, dword ptr [esi]"), (0x6F6A0FEE, "mov ecx, esi"), (0x6F6A0FF0, "push 0"), (0x6F6A0FF2, "push 0"), (0x6F6A0FF4, "push 0"), (0x6F6A0FF6, "mov eax, dword ptr [eax + 0x8c]"), (0x6F6A0FFC, "call eax")]),
    0x6F6A0B88: (0x6F6A0B10, [(0x6F6A0B78, "mov eax, dword ptr [esi]"), (0x6F6A0B7A, "mov ecx, esi"), (0x6F6A0B7C, "push 0"), (0x6F6A0B7E, "push 0"), (0x6F6A0B80, "push 4"), (0x6F6A0B82, "mov eax, dword ptr [eax + 0x8c]"), (0x6F6A0B88, "call eax")]),
    0x6F6A396D: (0x6F6A3650, [(0x6F6A395D, "mov eax, dword ptr [esi]"), (0x6F6A395F, "mov ecx, esi"), (0x6F6A3961, "push 0"), (0x6F6A3963, "push 0"), (0x6F6A3965, "push 1"), (0x6F6A3967, "mov eax, dword ptr [eax + 0x8c]"), (0x6F6A396D, "call eax")]),
    0x6F6A39BE: (0x6F6A3650, [(0x6F6A39AE, "mov eax, dword ptr [esi]"), (0x6F6A39B0, "mov ecx, esi"), (0x6F6A39B2, "push 0"), (0x6F6A39B4, "push 0"), (0x6F6A39B6, "push 4"), (0x6F6A39B8, "mov eax, dword ptr [eax + 0x8c]"), (0x6F6A39BE, "call eax")]),
    0x6F6A51F6: (0x6F6A5140, [(0x6F6A51E6, "mov eax, dword ptr [edi]"), (0x6F6A51E8, "mov ecx, edi"), (0x6F6A51EA, "push 1"), (0x6F6A51EC, "push 0"), (0x6F6A51EE, "push 4"), (0x6F6A51F0, "mov eax, dword ptr [eax + 0x8c]"), (0x6F6A51F6, "call eax")]),
    0x6F6110D7: (0x6F611010, [(0x6F6110C7, "mov ecx, eax"), (0x6F6110C9, "mov eax, dword ptr [ecx]"), (0x6F6110CB, "push 1"), (0x6F6110CD, "push 0"), (0x6F6110CF, "push 4"), (0x6F6110D1, "mov eax, dword ptr [eax + 0x8c]"), (0x6F6110D7, "call eax")]),
    0x6F613F1F: (0x6F613EF0, [(0x6F613F0F, "mov eax, dword ptr [edi]"), (0x6F613F11, "mov ecx, edi"), (0x6F613F13, "push 1"), (0x6F613F15, "push 0"), (0x6F613F17, "push 4"), (0x6F613F19, "mov eax, dword ptr [eax + 0x8c]"), (0x6F613F1F, "call eax")]),
    0x6F614632: (0x6F6145E0, [(0x6F614622, "mov eax, dword ptr [ebx]"), (0x6F614624, "mov ecx, ebx"), (0x6F614626, "push 1"), (0x6F614628, "push 0"), (0x6F61462A, "push 4"), (0x6F61462C, "mov eax, dword ptr [eax + 0x8c]"), (0x6F614632, "call eax")]),
    0x6F614811: (0x6F6147E0, [(0x6F614801, "mov eax, dword ptr [esi]"), (0x6F614803, "mov ecx, esi"), (0x6F614805, "push 1"), (0x6F614807, "push 0"), (0x6F614809, "push 4"), (0x6F61480B, "mov eax, dword ptr [eax + 0x8c]"), (0x6F614811, "call eax")]),
    0x6F61F953: (0x6F61F880, [(0x6F61F940, "mov eax, dword ptr [edi]"), (0x6F61F942, "mov ecx, edi"), (0x6F61F944, "push 1"), (0x6F61F946, "push 0x400"), (0x6F61F94B, "push 4"), (0x6F61F94D, "mov eax, dword ptr [eax + 0x8c]"), (0x6F61F953, "call eax")]),
    0x6F62A288: (0x6F62A1C0, [(0x6F62A278, "mov ecx, eax"), (0x6F62A27A, "mov eax, dword ptr [ecx]"), (0x6F62A27C, "push 1"), (0x6F62A27E, "push 0"), (0x6F62A280, "push 4"), (0x6F62A282, "mov eax, dword ptr [eax + 0x8c]"), (0x6F62A288, "call eax")]),
    0x6F62D531: (0x6F62D500, [(0x6F62D521, "mov eax, dword ptr [esi]"), (0x6F62D523, "mov ecx, esi"), (0x6F62D525, "push 1"), (0x6F62D527, "push 0"), (0x6F62D529, "push 4"), (0x6F62D52B, "mov eax, dword ptr [eax + 0x8c]"), (0x6F62D531, "call eax")]),
    0x6F630F51: (0x6F630F20, [(0x6F630F41, "mov edx, dword ptr [esi]"), (0x6F630F43, "mov ecx, esi"), (0x6F630F45, "push 0"), (0x6F630F47, "push 0"), (0x6F630F49, "push 4"), (0x6F630F4B, "mov edx, dword ptr [edx + 0x8c]"), (0x6F630F51, "call edx")]),
    0x6F63A22E: (0x6F63A1F0, [(0x6F63A21E, "mov eax, dword ptr [esi]"), (0x6F63A220, "mov ecx, esi"), (0x6F63A222, "push 1"), (0x6F63A224, "push 0"), (0x6F63A226, "push 1"), (0x6F63A228, "mov eax, dword ptr [eax + 0x8c]"), (0x6F63A22E, "call eax")]),
    0x6F64C72F: (0x6F64C6A0, [(0x6F64C71F, "mov eax, dword ptr [edi]"), (0x6F64C721, "mov ecx, edi"), (0x6F64C723, "push 1"), (0x6F64C725, "push 0"), (0x6F64C727, "push 4"), (0x6F64C729, "mov eax, dword ptr [eax + 0x8c]"), (0x6F64C72F, "call eax")]),
    0x6F64C752: (0x6F64C6A0, [(0x6F64C742, "mov eax, dword ptr [edi]"), (0x6F64C744, "mov ecx, edi"), (0x6F64C746, "push 1"), (0x6F64C748, "push 0x40"), (0x6F64C74A, "push 5"), (0x6F64C74C, "mov eax, dword ptr [eax + 0x8c]"), (0x6F64C752, "call eax")]),
    0x6F64C820: (0x6F64C780, [(0x6F64C810, "mov eax, dword ptr [edi]"), (0x6F64C812, "mov ecx, edi"), (0x6F64C814, "push 1"), (0x6F64C816, "push 0"), (0x6F64C818, "push 4"), (0x6F64C81A, "mov eax, dword ptr [eax + 0x8c]"), (0x6F64C820, "call eax")]),
    0x6F64C891: (0x6F64C780, [(0x6F64C881, "mov eax, dword ptr [edi]"), (0x6F64C883, "mov ecx, edi"), (0x6F64C885, "push 1"), (0x6F64C887, "push 0x40"), (0x6F64C889, "push 5"), (0x6F64C88B, "mov eax, dword ptr [eax + 0x8c]"), (0x6F64C891, "call eax")]),
    0x6F66B7D9: (0x6F66B7B0, [(0x6F66B7C6, "mov eax, dword ptr [esi]"), (0x6F66B7C8, "mov ecx, esi"), (0x6F66B7CA, "push 1"), (0x6F66B7CC, "push 0x200"), (0x6F66B7D1, "push 0"), (0x6F66B7D3, "mov eax, dword ptr [eax + 0x8c]"), (0x6F66B7D9, "call eax")]),
    0x6F678026: (0x6F677EF0, [(0x6F678013, "mov eax, dword ptr [ebx]"), (0x6F678015, "mov ecx, ebx"), (0x6F678017, "push 1"), (0x6F678019, "push 0x200"), (0x6F67801E, "push 4"), (0x6F678020, "mov eax, dword ptr [eax + 0x8c]"), (0x6F678026, "call eax")]),
    0x6F67E80B: (0x6F67E7B0, [(0x6F67E7D9, "push 1"), (0x6F67E7DB, "push 0"), (0x6F67E7DD, "push 1"), (0x6F67E7DF, "movdqu xmm0, xmmword ptr [eax]"), (0x6F67E7E3, "mov ecx, edi"), (0x6F67E7E5, "movdqu xmmword ptr [edi + 0x294], xmm0"), (0x6F67E7ED, "movdqu xmm0, xmmword ptr [eax + 0x10]"), (0x6F67E7F2, "movdqu xmmword ptr [edi + 0x2a4], xmm0"), (0x6F67E7FA, "mov eax, dword ptr [eax + 0x20]"), (0x6F67E7FD, "mov dword ptr [edi + 0x2b4], eax"), (0x6F67E803, "mov eax, dword ptr [edi]"), (0x6F67E805, "mov eax, dword ptr [eax + 0x8c]"), (0x6F67E80B, "call eax")]),
    0x6F67E8F1: (0x6F67E8C0, [(0x6F67E8E1, "mov eax, dword ptr [esi]"), (0x6F67E8E3, "mov ecx, esi"), (0x6F67E8E5, "push 0"), (0x6F67E8E7, "push 0"), (0x6F67E8E9, "push 2"), (0x6F67E8EB, "mov eax, dword ptr [eax + 0x8c]"), (0x6F67E8F1, "call eax")]),
    0x6F67EA01: (0x6F67E9D0, [(0x6F67E9F1, "mov eax, dword ptr [esi]"), (0x6F67E9F3, "mov ecx, esi"), (0x6F67E9F5, "push 0"), (0x6F67E9F7, "push 0"), (0x6F67E9F9, "push 2"), (0x6F67E9FB, "mov eax, dword ptr [eax + 0x8c]"), (0x6F67EA01, "call eax")]),
    0x6F67EBD0: (0x6F67EB90, [(0x6F67EBB5, "mov dword ptr fs:[0], eax"), (0x6F67EBBB, "mov dword ptr [ebp - 0x48], ecx"), (0x6F67EBBE, "and dword ptr [ecx + 0x5c], 0xfffffffe"), (0x6F67EBC2, "mov eax, dword ptr [ecx]"), (0x6F67EBC4, "push 1"), (0x6F67EBC6, "push 0"), (0x6F67EBC8, "push 3"), (0x6F67EBCA, "mov eax, dword ptr [eax + 0x8c]"), (0x6F67EBD0, "call eax")]),
    0x6F6B1FDB: (0x6F6B1EA0, [(0x6F6B1FCB, "mov eax, dword ptr [ebx]"), (0x6F6B1FCD, "mov ecx, ebx"), (0x6F6B1FCF, "push 1"), (0x6F6B1FD1, "push 0"), (0x6F6B1FD3, "push 1"), (0x6F6B1FD5, "mov eax, dword ptr [eax + 0x8c]"), (0x6F6B1FDB, "call eax")]),
    0x6F6B3565: (0x6F6B3550, [(0x6F6B3550, "push ebp"), (0x6F6B3551, "mov ebp, esp"), (0x6F6B3553, "push ecx"), (0x6F6B3554, "push esi"), (0x6F6B3555, "mov esi, ecx"), (0x6F6B3557, "push 1"), (0x6F6B3559, "push 0"), (0x6F6B355B, "push 1"), (0x6F6B355D, "mov eax, dword ptr [esi]"), (0x6F6B355F, "mov eax, dword ptr [eax + 0x8c]"), (0x6F6B3565, "call eax")]),
    0x6F6BAA01: (0x6F6BA9B0, [(0x6F6BA9EF, "xor edi, edi"), (0x6F6BA9F1, "mov eax, dword ptr [esi]"), (0x6F6BA9F3, "mov ecx, esi"), (0x6F6BA9F5, "push 1"), (0x6F6BA9F7, "push 0"), (0x6F6BA9F9, "push 1"), (0x6F6BA9FB, "mov eax, dword ptr [eax + 0x8c]"), (0x6F6BAA01, "call eax")]),
    0x6F6BC13F: (0x6F6BC120, [(0x6F6BC131, "mov eax, dword ptr [esi]"), (0x6F6BC133, "push 1"), (0x6F6BC135, "push 0"), (0x6F6BC137, "push 0"), (0x6F6BC139, "mov eax, dword ptr [eax + 0x8c]"), (0x6F6BC13F, "call eax")]),
    0x6F6BC190: (0x6F6BC120, [(0x6F6BC18A, "mov eax, dword ptr [eax + 0x8c]"), (0x6F6BC190, "call eax")]),
    0x6F1DA5C6: (0x6F1DA540, [(0x6F1DA5BD, "push eax"), (0x6F1DA5BE, "mov eax, dword ptr [esi + 0x8c]"), (0x6F1DA5C4, "mov ecx, edi"), (0x6F1DA5C6, "call eax")]),
    0x6F6A0EA9: (0x6F6A0D80, [(0x6F6A0E97, "mov eax, dword ptr [esi]"), (0x6F6A0E99, "fstp st(0)"), (0x6F6A0E9B, "push 0"), (0x6F6A0E9D, "push 0"), (0x6F6A0E9F, "push 4"), (0x6F6A0EA1, "mov eax, dword ptr [eax + 0x90]"), (0x6F6A0EA7, "mov ecx, esi"), (0x6F6A0EA9, "call eax")]),
    0x6F6A1010: (0x6F6A0F60, [(0x6F6A0FFE, "mov eax, dword ptr [esi]"), (0x6F6A1000, "fstp st(0)"), (0x6F6A1002, "push 0"), (0x6F6A1004, "push 0"), (0x6F6A1006, "push 4"), (0x6F6A1008, "mov eax, dword ptr [eax + 0x90]"), (0x6F6A100E, "mov ecx, esi"), (0x6F6A1010, "call eax")]),
    0x6F6A6147: (0x6F6A6050, [(0x6F6A613B, "mov edx, dword ptr [edx + 0x8c]"), (0x6F6A6141, "push 0"), (0x6F6A6143, "push 0"), (0x6F6A6145, "push 0"), (0x6F6A6147, "call edx")]),
    0x6F6A6173: (0x6F6A6050, [(0x6F6A6165, "push 1"), (0x6F6A6167, "sete al"), (0x6F6A616A, "push eax"), (0x6F6A616B, "mov eax, dword ptr [edx + 0x8c]"), (0x6F6A6171, "push 4"), (0x6F6A6173, "call eax")]),
    0x6F66B80D: (0x6F66B7B0, [(0x6F66B803, "mov eax, dword ptr [eax + 0x90]"), (0x6F66B809, "push 0"), (0x6F66B80B, "push 4"), (0x6F66B80D, "call eax")]),
    0x6F6BC183: (0x6F6BC120, [(0x6F6BC17D, "mov eax, dword ptr [eax + 0x90]"), (0x6F6BC183, "call eax")]),
    0x6F6A68B7: (0x6F6A6830, [(0x6F6A68A5, "fstp st(0)"), (0x6F6A68A7, "mov ecx, edi"), (0x6F6A68A9, "sete al"), (0x6F6A68AC, "push eax"), (0x6F6A68AD, "mov eax, dword ptr [edx + 0x90]"), (0x6F6A68B3, "push 0"), (0x6F6A68B5, "push 4"), (0x6F6A68B7, "call eax")]),
}


# ═══════════════════ S4–S8 通用小工具 ═══════════════════
def aligned_sites(b, target):
    """rel_sites 里「自宿主入口线性解码恰落该地址」的站点 [(站, 类型, 宿主)]；原字节命中而不落指令边界的剔除（计数回报）。"""
    out, bad = [], []
    for site, kind, host in b.rel_sites(target):
        if host is None:
            bad.append(site)
            continue
        ins = b.disasm(host, site - host + 16, stop_ret=False)
        k = bisect.bisect_right([a for a, _ in ins], site) - 1
        (out if 0 <= k < len(ins) and ins[k][0] == site else bad).append((site, kind, host))
    return out, bad


def sites_text(sites):
    return "／".join("0x%08x%s" % (s, "" if h is not None else "?") for s, _, h in sites)


def vt_slots(b, fn):
    """函数体作为虚表槽的全部 (RTTI 类名, 槽偏移)，来自非 .text 节 dword 引用；按 (类名, 偏移) 去重排序。"""
    out = set()
    for va, sec in b.dword_refs(fn):
        if sec != ".text":
            v = b.vtable_of(va)
            if v:
                out.add((v[1], va - v[0]))
    return sorted(out)


def cunit_slot(b, off):
    """CUnit 虚表槽 off 的函数体若为 .text 内地址则返回之。"""
    v = b.u32(VT_CUNIT + off)
    return v if b.tva <= v < b.tva + len(b.tbuf) else None


def scan_vtload_call(b, disp):
    """`mov r32,[reg+disp32]`（8B /r，mod=10）之后 3 条指令内 `call r32`（同寄存器）的站点 [(载入站, 调用站, 宿主)]。"""
    tva, buf = b.tva, b.tbuf
    regs = "eax ecx edx ebx esp ebp esi edi".split()
    out = []
    for i in range(len(buf) - 12):
        if buf[i] != 0x8B or (buf[i + 1] >> 6) != 2 or (buf[i + 1] & 7) == 4:
            continue
        if struct.unpack_from("<i", buf, i + 2)[0] != disp:
            continue
        dst, ent = (buf[i + 1] >> 3) & 7, b.func_of(tva + i)
        if ent is None:
            continue
        ins = b.disasm(ent, tva + i - ent + 16, stop_ret=False)
        addrs = [a for a, _ in ins]
        if tva + i not in addrs:
            continue
        for a, t in ins[addrs.index(tva + i) + 1:]:
            if a - (tva + i) > 12:
                break
            if t == "call %s" % regs[dst]:
                out.append((tva + i, a, ent))
                break
            if t.startswith("call") or t.startswith("j") or t == "ret":
                break
    return out


def imm_pushes(b, site):
    """自调用站沿函数内控制流逆向求支配它的三个实参 push。
    函数体＝自入口对线性解码指令做正向可达闭包；前驱＝〔前一条指令的顺序落入（前一条非 jmp／ret）〕∪〔目标＝本指令的转移指令〕。
    逆向每遇立即数 push 记一位（序＝标签、旗、模式字），集满 3 位该路径止；任一路径遇 call／ret／入口／非立即数 push 而未集满 ⇒ 整体作废。
    全部路径同一序列 → [标签, 旗, 模式字]，否则 None。"""
    ent = b.func_of(site)
    nxt = b.entries[bisect.bisect_right(b.entries, ent)]
    ins = b.disasm(ent, min(nxt - ent, 0x4000), stop_ret=False)
    text = dict(ins)
    if site not in text:
        return None
    addrs = [a for a, _ in ins]
    preds = {a: [] for a in addrs}
    queue, reach = [ent], {ent}
    for a in queue:
        mn, _, op = text[a].partition(" ")
        k = addrs.index(a) + 1
        fall = [] if k >= len(addrs) else [addrs[k]]
        try:
            tgt = [int(op, 0)] if mn == "jmp" or mn.startswith("j") and mn != "jmp" else []
        except ValueError:
            tgt = []
        if mn == "ret" or mn == "jmp":
            succ = tgt
        elif mn.startswith("j"):
            succ = tgt + fall
        else:
            succ = fall
        for s in succ:
            if s in preds:
                preds[s].append(a)
                if s not in reach:
                    reach.add(s)
                    queue.append(s)
    if site not in reach:
        return None
    seen, done, broken = {site: [()]}, set(), [False]
    stack = [site]
    while stack:
        a = stack.pop()
        for p in preds[a]:
            mn, _, op = text[p].partition(" ")
            new = []
            for s in seen[a]:
                if mn == "push":
                    try:
                        v = int(op, 0) & 0xFFFFFFFF
                    except ValueError:
                        broken[0] = True
                        continue
                    if len(s) == 2:
                        done.add(s + (v,))
                        continue
                    new.append(s + (v,))
                elif p == ent or mn in ("call", "ret"):
                    broken[0] = True
                else:
                    new.append(s)
            add = [s for s in new if s not in seen.setdefault(p, [])]
            if add:
                seen[p].extend(add)
                stack.append(p)
    if broken[0] or len(done) != 1:
        return None
    return list(done.pop())


# ═══════════════════ S4 精灵建立、虚表与旗标 ═══════════════════
F_DRAW_UBER, F_DRAW_MINI, F_INIT = 0x6F182300, 0x6F1820C0, 0x6F183A30
VT_TABLES = ((VT_UBER, ".?AVCSpriteUber_@@", F_DRAW_UBER, 0x6F1826C0),
             (VT_UBER_LEAF, ".?AV?$TAllocatedHandleObjectLeaf@VCSpriteUber_@@$0IA@@@", F_DRAW_UBER, 0x6F1826C0),
             (VT_MINI_LEAF, ".?AV?$TAllocatedHandleObjectLeaf@VCSpriteMini_@@$0BAA@@@", F_DRAW_MINI, 0x6F1825E0))


def sec_sprite(b):
    say("")
    say("S4 精灵建立、虚表与旗标（对局单位精灵的时钟支由旗位 0x40000 决定）")
    for ent in (0x6F1850D0, 0x6F180800, 0x6F6A0D80, 0x6F6A0F60, 0x6F634EF0, 0x6F186500, 0x6F186E70, 0x6F186F80, 0x6F186D40, 0x6F1870F0, 0x6F12F6A0,
                0x6F778080, 0x6F653150, 0x6F6A0B10, 0x6F6356E0):
        pins(b, ent, PINS[ent], "S4 " + PINS_TITLES[ent])
    for base, nm, draw, slot10 in VT_TABLES:
        vt = b.vtable_of(base + 0xC)
        check(vt == (base, nm, 0xC) and b.u32(base + 0xC) == draw and b.u32(base + 0x10) == slot10,
              "S4.1 虚表 0x%08x（RTTI %s）：槽 +0xc=0x%08x、槽 +0x10=0x%08x" % (base, nm, draw, slot10))
    n78, n7c, n88 = (len(vt_slots(b, f)) for f in (0x6F6A0D80, 0x6F6A0F60, 0x6F6A0B10))
    check((n78, n7c, n88) == (106, 106, 105) and (".?AVCUnit@@", 0x78) in vt_slots(b, 0x6F6A0D80) and (".?AVCUnit@@", 0x7C) in vt_slots(b, 0x6F6A0F60)
          and (".?AVCUnit@@", 0x88) not in vt_slots(b, 0x6F6A0B10) and vt_slots(b, 0x6F653150) == [(".?AVCUnit@@", 0x88)],
          "S4.2 建精灵体 FUN_6f6a0d80／换模型体 FUN_6f6a0f60 各为 %d／%d 张虚表的槽 +0x78／+0x7c（含 CUnit）；挂件基类槽 +0x88 体 FUN_6f6a0b10 为 %d 张虚表共用（不含 CUnit）；CUnit 的槽 +0x88 由 FUN_6f653150 覆写（体首调 FUN_6f6a0b10）" % (n78, n7c, n88))
    c500, bad = aligned_sites(b, 0x6F186500)
    check([s for s, _, _ in c500] == [0x6F6A0E04, 0x6F6A0FE7] and all(k == "call" for _, k, _ in c500) and [h for _, _, h in c500] == [0x6F6A0D80, 0x6F6A0F60]
          and not bad and not b.dword_refs(0x6F186500),
          "S4.3 旗位 0x40000 开关体 FUN_6f186500 的引用全集＝E8 直调 2 站（0x6f6a0e04∈建精灵体、0x6f6a0fe7∈换模型体；两站前皆 `mov edx, 1`），E9 与 dword 引用 0")
    ce70, bad = aligned_sites(b, 0x6F186E70)
    check([s for s, _, _ in ce70] == [0x6F2CECE5, 0x6F2CED5A] and {h for _, _, h in ce70} == {0x6F2CE650} and not bad and not b.dword_refs(0x6F186E70),
          "S4.4 旗位 0x20000 开关体 FUN_6f186e70 的引用全集＝E8 直调 2 站（0x6f2cece5／0x6f2ced5a，同在 FUN_6f2ce650），E9 与 dword 引用 0")
    hits = scan_modrm_disp(b, 0x28, lambda kind, imm: (kind == "or" and imm & 0x60000 != 0) or (kind == "and" and ~imm & 0x60000 != 0))
    for va, kind, imm, reg in hits:
        say("    立即数写 [reg+0x28] 触及位 0x60000：0x%08x %s [%s+0x28], 0x%x（宿主 0x%08x）" % (va, kind, reg, imm, b.func_of(va) or 0))
    inband = sorted(va for va, _, _, _ in hits if 0x6F180000 <= va < 0x6F190000)
    check(sorted(va for va, _, _, _ in hits) == [0x6F1170EB, 0x6F11A489, 0x6F11A494, 0x6F11A4A9, 0x6F11A4B4, 0x6F11A9E7, 0x6F11AB67, 0x6F186504, 0x6F18650C, 0x6F186E74, 0x6F186E7C,
                                                0x6F7DABF7, 0x6F7DAF81]
          and inband == [0x6F186504, 0x6F18650C, 0x6F186E74, 0x6F186E7C],
          "S4.5 全 .text「or／and 立即数到 [reg+0x28]」触及位 0x20000／0x40000 的指令共 %d 条：精灵带 0x6f18xxxx 内只有 FUN_6f186500／FUN_6f186e70 两体的 4 条；7 条在 0x6f11xxxx 另一类族（宿主归属未取证）；"
          "2 条是 0x6f7dab50 体内整字段清零（and 0）；"
          "位 0x20000 的精灵侧置位写方仅 FUN_6f186e70（2 站皆在胶合域 FUN_6f2ce650），单位建立路径不置该位" % len(hits))
    w28 = [(a, t) for a, t in b.disasm(0x6F6A0D80, 0x6F6A0F52 - 0x6F6A0D80, stop_ret=False) if a < 0x6F6A0F52 and "+ 0x28]" in t]
    say("    建精灵体内触及 [reg+0x28] 的指令：" + "；".join("0x%08x %s" % x for x in w28))
    check([(a, t) for a, t in w28 if t.startswith(("mov dword ptr [", "or ", "and "))] == [(0x6F6A0DB2, "mov dword ptr [esi + 0x28], eax")]
          and (0x6F6A0DA4, "cmp dword ptr [esi + 0x28], 0") in w28,
          "S4.6 建精灵体 FUN_6f6a0d80 体内对 [+0x28] 的唯一写是 `mov [esi+0x28],eax`（单位自身 +0x28＝精灵指针，0x6f6a0db2；`push [ebx+0x28]` 读的是描述块字段），对精灵旗标无直接写、全经被调体：构造 0 → `|0x400000`（FUN_6f180800）→ `|0x3000000`（FUN_6f186d40，掩码 0xff000000）→ `|7`（FUN_6f186f80，掩码 u16）→ `|0x40000`（FUN_6f186500）⇒ 静态顺序值 0x03440007；换模型体 FUN_6f6a0f60 同四写（次序 0x3000000／7／0x40000），工厂实参恒 1")
    check(b.f32(0x6F95668C) == 1000.0 and b.f32(0x6FB6A7A0) == 1.0 and abs(b.f32(0x6F956678) - 0.001) < 1e-9 and b.f32(0x6F950D88) == 0.5 and b.f32(0x6F950D8C) == 1.0,
          "S4.7 常数：[0x6f95668c]=1000.0f、[0x6fb6a7a0]=1.0f、[0x6f956678]=0.001f、[0x6f950d88]=0.5f、[0x6f950d8c]=1.0f")


# ═══════════════════ S5 时钟 ═══════════════════
CLOCK_ENTS = (0x6F182300, 0x6F1820C0, 0x6F1825E0, 0x6F1826C0)


def sec_clock(b):
    say("")
    say("S5 时间推进（精灵四入口的三分支派发 → 三个模型入口 → 推进核）")
    for ent in CLOCK_ENTS + (0x6F12FAA0, 0x6F12EE90, 0x6F12EF70, 0x6F12FB80, 0x6F77A340, 0x6F77A360, 0x6F77A4F0, 0x6F154930, 0x6F77A1E0, 0x6F77BA30, 0x6F77BE00,
                         0x6F77B8A0, 0x6F186D60, 0x6F30D610, 0x6F1C5BB0, 0x6F35EFB0, 0x6F368480, 0x6F12F500, 0x6F77A370, 0x6F77A500, 0x6F77A420):
        pins(b, ent, PINS[ent], "S5 " + PINS_TITLES[ent])
    for name, target, expect in (("显式时间入口 FUN_6f12faa0", F_EXPL_ENTRY, [0x6F12FB46, 0x6F182160, 0x6F1823C4, 0x6F18263B, 0x6F182741]),
                                 ("全局帧钟入口 FUN_6f12ee90", F_GCLK_ENTRY, [0x6F0A456A, 0x6F12EF2B, 0x6F18213C, 0x6F1823A4, 0x6F182627, 0x6F18272D, 0x6F1992FA, 0x6F763822]),
                                 ("步长入口 FUN_6f12ef70", F_DT_ENTRY, [0x6F12F016, 0x6F182182, 0x6F1823E6, 0x6F182653, 0x6F182759, 0x6F71518C, 0x6F74EA16, 0x6F751890]),
                                 ("置序列时刻入口 FUN_6f12f500", 0x6F12F500, [0x6F12F5BE, 0x6F182420, 0x6F182786, 0x6F183B82, 0x6F183B95, 0x6F1853B5, 0x6F18606D, 0x6F18657E,
                                                                        0x6F6F1FC7, 0x6F6F20D6, 0x6F6F2365, 0x6F751877]),
                                 ("时间推进核 FUN_6f77a1e0", F_ADVANCE, [0x6F77A351, 0x6F77A369, 0x6F77A4F4]),
                                 ("帧钟推进体 FUN_6f77a340", 0x6F77A340, [0x6F12EEA1]), ("步长推进体 FUN_6f77a360", 0x6F77A360, [0x6F12EF88]),
                                 ("显式时间推进体 FUN_6f77a4f0", 0x6F77A4F0, [0x6F12FAB8]), ("帧钟读取体 FUN_6f154930", 0x6F154930, [0x6F7033B1, 0x6F7327E3, 0x6F7781C3, 0x6F77A347, 0x6F78539F]),
                                 ("全局序列钟推进体 FUN_6f77b8a0", 0x6F77B8A0, [0x6F77A27E]), ("置序列时刻体 FUN_6f77a370", 0x6F77A370, [0x6F12F535]),
                                 ("速率写体 FUN_6f77a500", 0x6F77A500, [0x6F12FB9F]), ("序列初始化体 FUN_6f183a30", F_INIT, [0x6F1820D4, 0x6F182314, 0x6F1825F0, 0x6F1826D0]),
                                 ("游戏毫秒读取体 FUN_6f30d610", 0x6F30D610, [0x6F1C5ED4, 0x6F3684EC])):
        st, bad = aligned_sites(b, target)
        ok = [s for s, _, _ in st] == expect and all(k == "call" for _, k, _ in st) and not bad and not b.dword_refs(target)
        check(ok, "S5.1 %s 0x%08x 的引用全集＝E8 直调 %d 站（%s），E9 与 dword 引用 0" % (name, target, len(expect), sites_text(st)))
    st, bad = aligned_sites(b, 0x6F186D60)
    check([s for s, _, _ in st] == [0x6F1C5EDB, 0x6F35F6EA, 0x6F3684F3] and all(k == "call" for _, k, _ in st) and not bad and not b.dword_refs(0x6F186D60),
          "S5.2 显式时间写体 FUN_6f186d60（`mov [0x6fbe3d70],ecx; ret`）的引用全集＝E8 直调 3 站（0x6f1c5edb／0x6f35f6ea／0x6f3684f3）")
    refs = b.dword_refs(G_EXPL_TIME)
    check([a for a, _ in refs] == [0x6F18215C, 0x6F1823C0, 0x6F182637, 0x6F18273D, 0x6F186D62],
          "S5.3 显式时间槽 [0x6fbe3d70] 的全镜像 dword 引用恰 5：四个精灵入口各一读站＋写体一写站；读站宿主＝%s" % sorted({"0x%08x" % (b.func_of(a) or 0) for a, _ in refs}))
    refs = b.dword_refs(G_FRAME_CLK)
    check([a for a, _ in refs] == [0x6F154931, 0x6F154942],
          "S5.4 帧钟槽 [0x6fbdabe4] 的全镜像 dword 引用恰 2（读体 FUN_6f154930、写体 FUN_6f154940）")
    for va, nm in ((G_EXPL_TIME, "显式时间槽 0x6fbe3d70"), (G_FRAME_CLK, "帧钟槽 0x6fbdabe4"), (G_UNIT_TAGS, "词表槽 0x6fbed148"), (0x6FBEE63C, "OR 掩码槽 0x6fbee63c"),
                   (0x6FBE3D6C, "随机起始计数槽 0x6fbe3d6c")):
        raw = [s for s in b.secs if s[1] <= va < s[1] + s[4]]
        vir = [s for s in b.secs if s[1] <= va < s[1] + s[2]]
        check(len(vir) == 1 and not raw and vir[0][0] == ".data", "S5.5 %s 位于 .data 节未初始化尾部（虚拟尺寸 0x%x＞原始尺寸 0x%x，文件内无字节，静态初值 0，运行期值）" % (nm, vir[0][2], vir[0][4]) if len(vir) == 1 else check(False, "S5.5 %s 节归属异常" % nm))


# ═══════════════════ S6 序列字 0xfffe 支 → 模型置序 → CAnim 置序 ═══════════════════
def sec_bridge(b):
    say("")
    say("S6 序列字 0xfffe 支 → 模型置序 → CAnim 置序（动画对象 +0x58 的写方链）")
    for ent in (0x6F183A30, 0x6F12FA70, 0x6F77A4A0, 0x6F77A450, 0x6F12FA10, 0x6F77B8E0, 0x6F1330D0, 0x6F134BE0, 0x6F777B50, 0x6F7784C0):
        pins(b, ent, PINS[ent], "S6 " + PINS_TITLES[ent])
    st, bad = aligned_sites(b, F_MODEL_SETSEQ)
    check([s for s, _, _ in st] == [0x6F183B3F, 0x6F1853AA, 0x6F186058, 0x6F186BC6, 0x6F1987F6, 0x6F2E13ED, 0x6F2E5287, 0x6F2E7F6B, 0x6F2E7F89, 0x6F2EFCB2, 0x6F6F1FB4, 0x6F6F20CB,
                                   0x6F6F235A, 0x6F75186B, 0x6F76C8BB]
          and all(k == "call" for _, k, _ in st) and not bad and not b.dword_refs(F_MODEL_SETSEQ),
          "S6.1 模型置序入口 FUN_6f12fa70 的引用全集＝E8 直调 15 站（首站 0x6f183b3f∈精灵序列初始化体 FUN_6f183a30；余 14 站宿主＝%s），E9 与 dword 引用 0"
          % sorted({"0x%08x" % h for _, _, h in st if h != 0x6F183A30}))
    st, bad = aligned_sites(b, F_SETSEQ)
    check(st == [(0x6F77A489, "call", F_SETSEQ_DEAD), (0x6F77A4D3, "call", F_BRIDGE)] and not bad and not b.dword_refs(F_SETSEQ),
          "S6.2 CAnim 置序体 FUN_6f77b8e0 的引用全集＝E8 直调 2 站：0x6f77a489∈FUN_6f77a450、0x6f77a4d3∈FUN_6f77a4a0（两站分属两个函数体）")
    end_a, end_b = dict(b.disasm(F_BRIDGE, 0x50, stop_ret=False)).get(0x6F77A4DF), dict(b.disasm(F_SETSEQ_DEAD, 0x50, stop_ret=False)).get(0x6F77A496)
    check(end_a == "ret 4" and end_b == "ret 4" and b.read(F_SETSEQ_DEAD, 3) == b"\x55\x8b\xec" and b.read(F_BRIDGE, 3) == b"\x55\x8b\xec",
          "S6.3 两体边界：FUN_6f77a450＝0x6f77a450..0x6f77a496（`ret 4`），FUN_6f77a4a0＝0x6f77a4a0..0x6f77a4df（`ret 4`），各自以 `push ebp; mov ebp,esp` 起")
    st, bad = aligned_sites(b, F_SETSEQ_DEAD)
    check(st == [(0x6F12FA2B, "jmp", 0x6F12FA10)] and not bad and not b.dword_refs(F_SETSEQ_DEAD),
          "S6.4 FUN_6f77a450 的引用全集＝E9 尾跳 1 站（0x6f12fa2b∈FUN_6f12fa10），E8 与 dword 引用 0")
    check(not b.rel_sites(0x6F12FA10) and not b.dword_refs(0x6F12FA10) and b.read(0x6F12FA0C, 4) == b"\xcc\xcc\xcc\xcc" and b.read(0x6F12FA10, 3) == b"\x55\x8b\xec",
          "S6.5 FUN_6f12fa10＝0x6f12fa10 起的独立函数（前为 int3×4、`push ebp; mov ebp,esp` 序言；体内 `mov ecx,[ecx+0x98]` 后尾跳 FUN_6f77a450），全镜像 E8／E9／dword 引用 0 ⇒ 静态不可达的只有这一支")
    check(0x6F12FA10 not in b.e9_targets and b.func_of(0x6F12FA2B) == 0x6F12FA10 and b.func_of(0x6F77A489) == F_SETSEQ_DEAD and b.func_of(0x6F77A4D3) == F_BRIDGE,
          "S6.6 站点归属：0x6f12fa2b→FUN_6f12fa10、0x6f77a489→FUN_6f77a450、0x6f77a4d3→FUN_6f77a4a0")
    ins = dict(b.disasm(0x6F77B8E0, 0x100, stop_ret=False))
    check(ins.get(0x6F77B8ED) == "movzx edi, byte ptr [ebp + 8]" and ins.get(0x6F77B942) == "mov byte ptr [esi + 0x58], cl" and ins.get(0x6F77B93C) == "mov cl, byte ptr [ebp + 8]",
          "S6.7 CAnim 置序体 FUN_6f77b8e0：第三参（[ebp+8] 取低字节）先与 [anim+0xc] 比较、后写入 [anim+0x58]（0x6f77b942）；模型置序体 FUN_6f77a4a0 压入的第三参＝媒体序列号（data[8][seq*12+8] 映射后的 idx）")


# ═══════════════════ S7 按索引请求与队列末端 ═══════════════════
def sec_queue(b):
    say("")
    say("S7 按索引请求体、序列请求体与队列末端")
    for ent in (0x6F186820, 0x6F186590, 0x6F183970, 0x6F12FA50, 0x6F186E90, 0x6F185250, 0x6F186A90):
        pins(b, ent, PINS[ent], "S7 " + PINS_TITLES[ent])
    refs = b.dword_refs(0x6F183970)
    reg = []
    for va, sec in refs:
        ent = b.func_of(va - 1)
        ins = dict(b.disasm(ent, va - 1 - ent + 24, stop_ret=False))
        seq = [ins[x] for x in sorted(ins) if va - 1 <= x <= va + 12]
        reg.append(sec == ".text" and seq[0] == "mov edx, 0x6f183970" and "call 0x6f12fa50" in seq[1:5]
                   and not any(t.startswith(("mov edx", "pop edx", "xchg", "lea edx")) for t in seq[1:]))
    check([va for va, _ in refs] == [0x6F1853C6, 0x6F186C30, 0x6F186EA8] and all(reg),
          "S7.1 队尾推进体 FUN_6f183970 的全镜像引用恰 3，皆代码内立即数 `mov edx, 0x6f183970` 紧接 `call 0x6f12fa50`（登记站 0x6f1853cb∈FUN_6f185250、0x6f186c35∈FUN_6f186a90、0x6f186eb1∈精灵挂模型体 FUN_6f186e90）")
    st, bad = aligned_sites(b, 0x6F12FA50)
    check([s for s, _, _ in st] == [0x6F1853CB, 0x6F186C35, 0x6F186EB1, 0x6F7189B6, 0x6F75C046, 0x6F76C8E7] and [k for _, k, _ in st] == ["call", "call", "call", "call", "jmp", "call"] and not bad,
          "S7.2 模型回调登记入口 FUN_6f12fa50 的引用全集＝6 站（5 call＋1 jmp），其中 3 站登记 FUN_6f183970")
    st, bad = aligned_sites(b, 0x6F186590)
    check(0x6F6A0AF3 in [s for s, _, _ in st] and [h for s, _, h in st if s == 0x6F6A0AF3] == [0x6F6A0AE0] and not bad and all(k == "call" for _, k, _ in st)
          and not b.dword_refs(0x6F186590),
          "S7.3 序列请求体 FUN_6f186590 的引用全集＝E8 直调 %d 站（含单位漏斗内 0x6f6a0af3），E9 与 dword 引用 0" % len(st))
    ins = dict(b.disasm(0x6F186820, 0x300, stop_ret=False))
    check(ins.get(0x6F1868C2) == "mov dword ptr [esi + 4], 0xfffffffe" and ins.get(0x6F1868E3) == "mov dword ptr [eax + 4], 1" and ins.get(0x6F186902) == "cmp ecx, eax"
          and ins.get(0x6F186904) == "jae 0x6f186a32" and ins.get(0x6F1868FA) == "call 0x6f12f610" and ins.get(0x6F186936) == "divss xmm0, dword ptr [0x6f95668c]",
          "S7.4 按索引请求体 FUN_6f186820：环记录 +4 置 −2（按索引标记，非请求首 id）、+8 置 1、ids 列表=[索引]；索引 ≥ FUN_6f12f610(模型) 返回值 ⇒ 弹出并返回 0.0；时长＝FUN_6f12f630 给出的区间端点 ÷1000.0")


# ═══════════════════ S8 引擎侧调用谱 ═══════════════════
# (call 站, 槽位, (标签, 旗, 模式字)〔None＝实参非三个立即数〕, 宿主与对象)
S8_ROWS = [
    (0x6F6A0E95, 0x8C, (0, 0, 0), "建精灵体 FUN_6f6a0d80（挂件族槽 +0x78，106 表共用，含 CUnit）"),
    (0x6F6A0EA9, 0x90, (4, 0, 0), "同上"),
    (0x6F6A0FFC, 0x8C, (0, 0, 0), "换模型体 FUN_6f6a0f60（挂件族槽 +0x7c，106 表共用，含 CUnit）"),
    (0x6F6A1010, 0x90, (4, 0, 0), "同上"),
    (0x6F6A0B88, 0x8C, (4, 0, 0), "挂件基类槽 +0x88 体 FUN_6f6a0b10（105 表共用，不含 CUnit；CUnit 槽 +0x88＝FUN_6f653150 体首调入）"),
    (0x6F6A396D, 0x8C, (1, 0, 0), "FUN_6f6a3650（this=esi；体内取 [esi+0x28] 交精灵体）"),
    (0x6F6A39BE, 0x8C, (4, 0, 0), "同上"),
    (0x6F6A51F6, 0x8C, (4, 0, 1), "FUN_6f6a5140（this=edi；唯一调用站 0x6f6a5962∈CDestructable 槽 +0xc 体）"),
    (0x6F6110D7, 0x8C, (4, 0, 1), "CAbilityManaFlare 槽 +0x344；对象=[this+0x30]（零则 FUN_6f038ae0）经 FUN_6f46e560"),
    (0x6F613F1F, 0x8C, (4, 0, 1), "CBuffManaFlare 槽 +0x33c；对象同形"),
    (0x6F614632, 0x8C, (4, 0, 1), "CAbilityMagicLeash 槽 +0x388；对象同形"),
    (0x6F614811, 0x8C, (4, 0, 1), "FUN_6f6147e0；对象同形，且先 FUN_6f6776c0(对象,0xb)"),
    (0x6F61F953, 0x8C, (4, 0x400, 1), "CBuffManaFlare 槽 +0x360；先 FUN_6f64c440(对象,0x14)"),
    (0x6F62A288, 0x8C, (4, 0, 1), "CAbilityManaFlare 槽 +0x1a8；对象同形"),
    (0x6F62D531, 0x8C, (4, 0, 1), "FUN_6f62d500；对象同形，且先 FUN_6f64c440(对象,0xb)；唯一调用站宿主＝CAbilityLocustSwarm 槽 +0x428"),
    (0x6F630F51, 0x8C, (4, 0, 0), "FUN_6f630f20；对象＝FUN_6f65a140(…,0x502,1,−1) 返回值（对象归属未取证）"),
    (0x6F63A22E, 0x8C, (1, 0, 1), "FUN_6f63a1f0（this=esi；调用站宿主含 CItem 槽 +0x124／+0x128 体）"),
    (0x6F64C72F, 0x8C, (4, 0, 1), "FUN_6f64c6a0（this=单位；以立即数登记为精灵事件回调）"),
    (0x6F64C752, 0x8C, (5, 0x40, 1), "同上"),
    (0x6F64C820, 0x8C, (4, 0, 1), "FUN_6f64c780（同上；先 FUN_6f6776c0(this,0x11)）"),
    (0x6F64C891, 0x8C, (5, 0x40, 1), "同上"),
    (0x6F66B7D9, 0x8C, (0, 0x200, 1), "FUN_6f66b7b0（this=esi；调用站宿主含 CUnit 槽 +0x1ac／+0x40 体）"),
    (0x6F66B80D, 0x90, None, "同上；两路：(4,0x200,1) 经槽 +0x8c 或 (4,0,1) 经槽 +0x90"),
    (0x6F678026, 0x8C, (4, 0x200, 1), "FUN_6f677ef0（this=ebx，同对象调 FUN_6f6776c0；调用站宿主含 CEffectReincarnation 槽 +0x80、CAbilityAnimateDead 族槽 +0x438、CAbilityAncestralSpirit 槽 +0x424）"),
    (0x6F67E80B, 0x8C, (1, 0, 1), "FUN_6f67e7b0（this=edi；唯一调用站 0x6f672e65∈CUnit 槽 +0xc 体 FUN_6f672d60）"),
    (0x6F67E8F1, 0x8C, (2, 0, 0), "FUN_6f67e8c0（this=esi；[this+0x5c]&0x200 时清位并 FUN_6f64c440(this,0x1b)；调用站 0x6f672e98 同上体）"),
    (0x6F67EA01, 0x8C, (2, 0, 0), "FUN_6f67e9d0（this=esi；同门，先 FUN_6f6776c0(this,0x1b)；调用站 0x6f672ea9 同上体）"),
    (0x6F67EBD0, 0x8C, (3, 0, 1), "FUN_6f67eb90（this=ecx→[ebp−0x48]；调用站 0x6f672ecb 同上体）"),
    (0x6F6A6147, 0x8C, (0, 0, 0), "FUN_6f6a6050（this=esi；[ebp+0xc]≠0 时先调）"),
    (0x6F6A6173, None, None, "同上；两路：(4,0,(x==0)) 经槽 +0x90 或 (4,(x==0),1) 经槽 +0x8c"),
    (0x6F6B1FDB, 0x8C, (1, 0, 1), "CArtilleryLine 槽 +0xbc"),
    (0x6F6B3565, 0x8C, (1, 0, 1), "CBulletBase 槽 +0xa8"),
    (0x6F6BAA01, 0x8C, (1, 0, 1), "CEffectImage 槽 +0x9c"),
    (0x6F6BC13F, 0x8C, (0, 0, 1), "FUN_6f6bc120（this=esi；对象归属未取证）"),
    (0x6F6BC190, 0x8C, (4, 0, 1), "同上"),
    (0x6F6BC183, 0x90, (4, 0, 1), "同上"),
    (0x6F6A68B7, 0x90, None, "CDestructable 槽 +0x120 体 FUN_6f6a6830；(4,0,(x==0))，之前另经 FUN_6f6a0ad0 直请求 {4,0x1c} 旗 0"),
    (0x6F1DA5C6, 0x8C, None, "AddUnitAnimationProperties；(FUN_6f668db0(unit),0,1)"),
]
S8_VT = {0x6F6A0D80: (".?AVCUnit@@", 0x78), 0x6F6A0F60: (".?AVCUnit@@", 0x7C), 0x6F611010: (".?AVCAbilityManaFlare@@", 0x344), 0x6F613EF0: (".?AVCBuffManaFlare@@", 0x33C),
         0x6F6145E0: (".?AVCAbilityMagicLeash@@", 0x388), 0x6F61F880: (".?AVCBuffManaFlare@@", 0x360), 0x6F62A1C0: (".?AVCAbilityManaFlare@@", 0x1A8),
         0x6F6B1EA0: (".?AVCArtilleryLine@@", 0xBC), 0x6F6B3550: (".?AVCBulletBase@@", 0xA8), 0x6F6BA9B0: (".?AVCEffectImage@@", 0x9C), 0x6F6A6830: (".?AVCDestructable@@", 0x120)}
NET_SITES = (0x6F845FB8, 0x6F84EDF3, 0x6F84EFBB, 0x6F84FCE6, 0x6F8520BC)


def caller_vt(b, fn):
    """fn 的 E8 调用站宿主中为虚表槽者 → {(类名, 槽偏移)}。"""
    st, _ = aligned_sites(b, fn)
    out = set()
    for _, _, h in st:
        out |= set(vt_slots(b, h))
    return out


def sec_spectrum(b):
    say("")
    say("S8 引擎侧槽 +0x8c／+0x90 调用谱（挂件族对象的单位动画请求方；只列逐站核过对象归属者）")
    for site, _, _, _ in S8_ROWS:
        host, table = SITES[site]
        pins(b, host, table, "S8 站 0x%08x 指令窗（宿主 0x%08x）" % (site, host))
    for ent in (0x6F6A6050, 0x6F66B7B0, 0x6F64C6A0, 0x6F64C780, 0x6F672D60, 0x6F6BC120, 0x6F67E8C0, 0x6F67E9D0, 0x6F67EB90, 0x6F6147E0, 0x6F61F880, 0x6F62D500, 0x6F611010,
                0x6F613EF0, 0x6F6145E0, 0x6F62A1C0):
        pins(b, ent, PINS[ent], "S8 " + PINS_TITLES[ent])
    for k, (site, slot, args, note) in enumerate(S8_ROWS, 1):
        host, table = SITES[site]
        texts = [t for _, t in table]
        ok = texts[-1].startswith("call ") and (slot is None or any("+ 0x%x]" % slot in t for t in texts))
        if args is not None:
            ok = ok and imm_pushes(b, site) == list(args)
        if host in S8_VT:
            ok = ok and S8_VT[host] in vt_slots(b, host)
        shown = "(%d, 0x%x, %d)" % args if args is not None else "(非三立即数)"
        check(ok, "S8.%d 站 0x%08x 宿主 0x%08x 槽 +%s 实参 %s：%s" % (k, site, host, "两路" if slot is None else "0x%x" % slot, shown, note))
    hosts = {SITES[s][0] for s, _, _, _ in S8_ROWS}
    found, total = set(), {}
    for disp in (0x8C, 0x90):
        vc = scan_vcall(b, disp)
        lc = scan_vtload_call(b, disp)
        total[disp] = (len(vc), len(lc))
        found |= {s for s in vc if b.func_of(s) in hosts}
        found |= {c for _, c, h in lc if h in hosts}
    extra, missing = sorted(found - set(SITES)), sorted(set(SITES) - found)
    check(found == set(SITES), "S8.谱表完备性（多出站＝%s；缺站＝%s）：两种编码形（`call [reg+槽]` 全 .text %d／%d 站；`mov r,[reg+槽]; call r` %d／%d 站）落在上列宿主内的调用站恰为上列 %d 站" % (
        "／".join("0x%08x" % x for x in extra) or "无", "／".join("0x%08x" % x for x in missing) or "无", total[0x8C][0], total[0x90][0], total[0x8C][1], total[0x90][1], len(S8_ROWS)))
    check(all(all(n.startswith((".?AVNetProvider", ".?AUNetProvider")) for n, _ in vt_slots(b, b.func_of(s))) and vt_slots(b, b.func_of(s)) for s in NET_SITES),
          "S8.排除：以常量 (2／3／4／6,0,0) 调 `call [reg+0x90]` 的 5 站（0x6f845fb8／0x6f84edf3／0x6f84efbb／0x6f84fce6／0x6f8520bc）宿主皆 NetProvider 族虚方法，对象非挂件族，不入谱")
    upd = cunit_slot(b, 0xC)
    dsp = {f: [h for _, _, h in aligned_sites(b, f)[0]] for f in (0x6F67E7B0, 0x6F67E8C0, 0x6F67E9D0, 0x6F67EB90)}
    check(upd == 0x6F672D60 and all(v == [0x6F672D60] for v in dsp.values()),
          "S8.二级归属甲：FUN_6f67e7b0／e8c0／e9d0／eb90 四体的唯一调用站同在 CUnit 槽 +0xc 体 FUN_6f672d60（0x6f672e65／0x6f672e98／0x6f672ea9／0x6f672ecb）")
    hosts_b = {h for _, _, h in aligned_sites(b, 0x6F66B7B0)[0]}
    check(cunit_slot(b, 0x1AC) == 0x6F66C930 and cunit_slot(b, 0x40) == 0x6F673C30 and {0x6F66C930, 0x6F673C30} <= hosts_b and len(hosts_b) == 4,
          "S8.二级归属乙：FUN_6f66b7b0 的 4 个调用站宿主＝0x%x，其中含 CUnit 槽 +0x1ac 体 FUN_6f66c930 与槽 +0x40 体 FUN_6f673c30" % sorted(hosts_b)[0])
    reg = {}
    for fn in (0x6F64C6A0, 0x6F64C780):
        ok = not b.rel_sites(fn)
        sites = []
        for va, sec in b.dword_refs(fn):
            code = b.read(va - 1, 11)
            ok = ok and sec == ".text" and code[0] == 0x68 and code[5] == 0xE8 and va + 9 + struct.unpack_from("<i", code, 6)[0] == 0x6F18EDB0
            sites.append((va, b.func_of(va)))
        reg[fn] = sites
        check(ok and len(sites) == 3, "S8.二级归属丙：FUN_%x 的引用恰 3，皆代码内 `push <本函数>; call FUN_6f18edb0`（精灵事件回调登记形），登记站宿主＝%s" % (
            fn, sorted({"0x%08x" % (h or 0) for _, h in sites})))
    check({h for _, h in reg[0x6F64C6A0]} == {h for _, h in reg[0x6F64C780]} and 0x6F66C930 in {h for _, h in reg[0x6F64C6A0]} and 0x6F673C30 in {h for _, h in reg[0x6F64C6A0]},
          "S8.二级归属丁：两切换回调的 3 个登记站宿主同集，其中 2 个即 CUnit 槽 +0x1ac／+0x40 体")
    lvl = {0x6F6A5140: (".?AVCDestructable@@", 0xC), 0x6F62D500: (".?AVCAbilityLocustSwarm@@", 0x428), 0x6F677EF0: (".?AVCEffectReincarnation@@", 0x80),
           0x6F63A1F0: (".?AVCItem@@", 0x124)}
    for fn, exp in lvl.items():
        check(exp in caller_vt(b, fn), "S8.二级归属戊：FUN_%x 的调用站宿主含虚表槽 %s+0x%x" % (fn, exp[0], exp[1]))
    ins = dict(b.disasm(0x6F6A6050, 0x180, stop_ret=False))
    check(ins.get(0x6F6A612F) == "cmp dword ptr [ebp + 0xc], 0" and ins.get(0x6F6A6139) == "je 0x6f6a6161" and ins.get(0x6F6A613B) == "mov edx, dword ptr [edx + 0x8c]"
          and ins.get(0x6F6A615F) == "jmp 0x6f6a6171" and ins.get(0x6F6A6157) == "mov eax, dword ptr [edx + 0x90]" and ins.get(0x6F6A616B) == "mov eax, dword ptr [edx + 0x8c]",
          "S8.两路甲：FUN_6f6a6050 在 [ebp+0xc]≠0 时先经槽 +0x8c 调 (0,0,0)（0x6f6a6147）；随后两路汇于 `push 4; call eax`（0x6f6a6173）：经槽 +0x90 者 (4,0,(x==0))，经槽 +0x8c 者 (4,(x==0),1)")
    ins = dict(b.disasm(0x6F6BC120, 0x200, stop_ret=False))
    check(ins.get(0x6F6BC171) == "comiss xmm1, xmm0" and ins.get(0x6F6BC174) == "seta al" and ins.get(0x6F6BC17B) == "jne 0x6f6bc18a"
          and ins.get(0x6F6BC17D) == "mov eax, dword ptr [eax + 0x90]" and ins.get(0x6F6BC18A) == "mov eax, dword ptr [eax + 0x8c]",
          "S8.两路乙：FUN_6f6bc120 先经槽 +0x8c 调 (0,0,1)（0x6f6bc13f）；随后按 `comiss xmm1,xmm0; seta al` 两路经槽 +0x90（0x6f6bc183）或 +0x8c（0x6f6bc190）调同一实参 (4,0,1)")
    for fn in (0x6F67BB90, 0x6F675E90, 0x6F6A11C0, 0x6F6A1120, 0x6F6BBCC0, 0x6F6BC3B0, 0x6F6356E0):
        st, _ = aligned_sites(b, fn)
        refs = b.dword_refs(fn)
        vtonly = all(sec != ".text" and b.vtable_of(va) for va, sec in refs)
        check(not st and vtonly and len(refs) >= 1, "S8.入口封闭：FUN_%x 的 E8／E9 引用 0、dword 引用 %d 处全为虚表槽 ⇒ 只能经虚调进入" % (fn, len(refs)))


# ═══════════════════ 主流程 ═══════════════════
def main(argv):
    data = open(GAME, "rb").read()
    b = Bin(GAME)
    say("E-0332 单位动画链·字节面探针 v1（UANIM-EV，2026-12-04）")
    say("对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll；通道：capstone %s 线性解码逐指令 pins＋E8／E9 rel32 与全镜像 dword 字节扫描；零 REA job、零 War3.exe 启动" % capstone.__version__)
    sec_identity(b, data)
    sec_unit(b)
    sec_wordtable(b)
    sec_natives(b)
    sec_sprite(b)
    sec_clock(b)
    sec_bridge(b)
    sec_queue(b)
    sec_spectrum(b)
    say("")
    say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))
    text = "\n".join(OUT) + "\n"
    if "--check" in argv:
        old = open(SUMMARY, "rb").read() if os.path.exists(SUMMARY) else b""
        ok = old == text.encode("utf-8")
        print("CHECK %s evidence/summaries/e0332-unitanim-static.txt" % ("OK" if ok else "MISMATCH"))
        return 0 if ok else 1
    sys.stdout.write(text)
    if "--write" in argv:
        if COUNT[1]:
            print("REFUSE：%d 条 FAIL，不写摘要" % COUNT[1])
            return 1
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE evidence/summaries/e0332-unitanim-static.txt sha256=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 1 if COUNT[1] else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
