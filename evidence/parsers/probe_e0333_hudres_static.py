#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333_hudres_static.py — E-0333 对局 HUD·资源条链＋四态背板联动 字节面探针 v1（2026-12-05 HUD-EV 取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线 e04d1716…09d0c3a）。只读盘面、零 REA job、
零 War3.exe 启动／attach、零 crates\\ 触碰。语料面另读同目录四 MPQ 与 testdata 两张图（按名提取复用 probe_e0130_mpq_effective.Arch，
纯内存、不落盘；地图切 0x200 处 MPQ 头）。
通道：capstone 自函数入口线性解码——(1) 整函数钉（自入口线性解码到 ret 或在册跳转表基址：指令条数＋全文 sha256；无 ret 的尾跳体顺延至下一止点，钉范围随之含相邻体，仍确定）；(2) 逐地址引证（该址指令文本须含给定片段）；
(3) E8／E9 rel32 与全镜像 dword 引用扫描（引用址按宿主函数入口线性解码定位所在指令）；(4) 虚表／RTTI 读取；跳转表直读。
函数归属：入口表＝16 字节对齐 ∧〔被 E8 引用 ∨ 非 .text 节内有 dword 指向它 ∨ 其前 ≥2 个 int3〕（E9 尾跳目标不单独成入口）。
用法：python -I probe_e0333_hudres_static.py [--write | --check | --gen]
      默认只打印；--write 断言全过后写 evidence/summaries/e0333-hudres-static.txt；--check 与在档摘要逐字节比对；
      --gen 只打印整函数钉期望表（开发期取值用，不写摘要）。
"""
import bisect
import hashlib
import os
import re
import struct
import sys
import tempfile

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
GAME = os.path.join(GAME_DIR, "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333-hudres-static.txt")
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
        self._lines = {}

    def read(self, va, n):
        for name, sva, vsize, raw, rsize in self.secs:
            if sva <= va < sva + min(vsize, rsize):
                return self.data[raw + va - sva:raw + va - sva + n]
        raise SystemExit("VA 0x%x 不在任何节内" % va)

    def sec(self, va):
        for name, sva, vsize, raw, rsize in self.secs:
            if sva <= va < sva + max(vsize, rsize):
                return name
        return "?"

    def u32(self, va):
        return struct.unpack("<I", self.read(va, 4))[0]

    def i32(self, va):
        return struct.unpack("<i", self.read(va, 4))[0]

    def f32(self, va):
        return struct.unpack("<f", self.read(va, 4))[0]

    def cstr(self, va):
        b = self.read(va, 256)
        return b.split(b"\0", 1)[0].decode("latin-1")

    def lines(self, entry, n=0x4000):
        """自 entry 线性解码到「ret 且其后为 int3 或 55 8b ec」或在册跳转表基址 JT_BASES 止：[(地址, 文本)]（缓存）。
        无 ret 的尾跳体顺延至下一止点（钉范围随之含相邻体，仍确定）。"""
        if entry in self._lines:
            return self._lines[entry]
        code = self.read(entry, n)
        out = []
        for i in self.md.disasm(code, entry):
            if i.address in JT_BASES:
                break
            out.append((i.address, ("%s %s" % (i.mnemonic, i.op_str)).strip()))
            if i.mnemonic == "ret":
                nxt = code[i.address - entry + i.size:i.address - entry + i.size + 3]
                if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                    break
        self._lines[entry] = out
        return out

    def whole(self, entry):
        ls = self.lines(entry)
        return len(ls), hashlib.sha256("\n".join("%08x %s" % x for x in ls).encode("utf-8")).hexdigest()[:16]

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

    def callers(self, target):
        return [(a, h) for a, k, h in self.rel_sites(target) if k == "call"]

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

    def ins_at(self, site):
        """引用址所在指令：自宿主入口线性解码，取覆盖 [site, site+4) 的那条指令 → (指令址, 文本)；无则 None。"""
        ent = self.func_of(site)
        if ent is None or site - ent > 0x4000:
            return None
        code = self.read(ent, site - ent + 16)
        for i in self.md.disasm(code, ent):
            if i.address <= site < i.address + i.size:
                return i.address, ("%s %s" % (i.mnemonic, i.op_str)).strip()
            if i.address > site:
                break
        return None

    def vtable_name(self, vt):
        """虚表基址（首槽地址）→ RTTI 类名；无则 None。"""
        try:
            col = self.u32(vt - 4)
            if self.u32(col) not in (0, 1):
                return None
            return self.cstr(self.u32(col + 12) + 8)
        except SystemExit:
            return None

    def vt_slots(self, vt, cap=128):
        """虚表基址起的代码槽地址列表（遇首个非 .text 值止）。"""
        out = []
        for i in range(cap):
            v = self.u32(vt + 4 * i)
            if self.sec(v) != ".text":
                break
            out.append(v)
        return out


# ═══════════════════ 地址（Game.dll 首选基址） ═══════════════════
VT_BAR, VT_HANDLER, VT_COVER = 0x6F993E54, 0x6F993E38, 0x6F993DC8
VT_CTL_FAMILY = ((0x6F95B050, "CTextFrame"), (0x6F95CBF4, "CControl"), (0x6F95B318, "CButtonFrame"),
                 (0x6F95B884, "CCheckBox"), (0x6F95B468, "CSlider"), (0x6F95BCBC, "CEditBox"))
F_SETEN, F_STATE_TEST, F_CAP_TEST, F_DEFFLAG_TEST = 0x6F0A95F0, 0x6F0BE360, 0x6F0BE380, 0x6F0A9490
F_STATE_SET, F_STATE_CLR, F_STATE_CHANGED, F_EVT_FIRE, F_FOURSTATE = 0x6F0BE2D0, 0x6F0BF2F0, 0x6F0BEFD0, 0x6F0BE4F0, 0x6F0BF4F0
F_TXT_REGEN, F_GRAY, F_ALLY_ARMS, F_ALLY_SETEABLE, F_ALLY_REFRESH = 0x6F0AA2D0, 0x6F0A9700, 0x6F39ED80, 0x6F392290, 0x6F3A8FC0
F_READ_GOLD, F_READ_LUMB, F_READ_FOOD_USED, F_READ_FOOD_CAP = 0x6F247D30, 0x6F248080, 0x6F247D20, 0x6F247CE0
F_CELL, F_SLOT, F_FOODCEIL, F_UPKEEP_T, F_TIER, F_UPKEEP_FMT = 0x6F1C3360, 0x6F1C3330, 0x6F029EC0, 0x6F02AC00, 0x6F3BEB90, 0x6F3BEC10
F_SETTEXT, F_SETCOLOR = 0x6F0C1020, 0x6F0BFA30
F_ST_GOLD, F_ST_LUMB, F_ST_FOOD, F_ST_UPKEEP = 0x6F3B0E00, 0x6F3B1560, 0x6F3B3960, 0x6F3B4960
F_ISOBS, F_SET_G, F_SET_L, F_CLAMP, F_RESET, F_TICK = 0x6F350AC0, 0x6F38D250, 0x6F38D400, 0x6F3A5820, 0x6F38F820, 0x6F3A4980
F_BROADCAST, F_EMIT, F_COVER_ENTER, F_COVER_LEAVE, F_HOVER = 0x6F3B2860, 0x6F24A5D0, 0x6F3A2460, 0x6F3A29C0, 0x6F3A7400
F_BUILD, F_BAR_CTOR, F_L10N, F_TOOLTIP, F_REFRESH, F_COVER_BIND = 0x6F397B60, 0x6F383C30, 0x6F090B00, 0x6F3AC2C0, 0x6F3B9220, 0x6F3B4720
F_ROW_WRITE, F_ROW_NORM, F_ROW_GET, F_CACHE_RESET = 0x6F029470, 0x6F029EA0, 0x6F1FB6D0, 0x6F02B330
F_REG_GET, F_REG_HAS, F_REG_LIST = 0x6F021FB0, 0x6F022250, 0x6F022080
F_SLOT_REBIND = 0x6F3B2950        # 联盟对话框槽帧换绑体（体语义未对拍）
F_PREBUILD, F_GETCHILD, F_REFRESH66, F_COVER_HL_SET = 0x6F0BE5A0, 0x6F0BE850, 0x6F0AC320, 0x6F3B46F0
F_ONEVENT, F_EV_JMP, F_OBS_REG, F_OBS_UNREG, F_OBS_FIRE, F_OBS_DISPATCH = 0x6F3A07D0, 0x6F3A0870, 0x6F056AF0, 0x6F056E00, 0x6F0562E0, 0x6F056300
BINDERS = (0x6F24BAF0, 0x6F24BC80, 0x6F24BBA0, 0x6F24BD30, 0x6F24B930, 0x6F24BA10)
UNBINDERS = (0x6F24D730, 0x6F24D770, 0x6F24D750, 0x6F24D790, 0x6F24D6F0, 0x6F24D710)
OBS_PRIMS = (0x6F0565E0, 0x6F056B10, 0x6F056340, 0x6F0566C0, 0x6F0562D0, 0x6F055D30)
P_ACC_G, P_ACC_L, P_HOST = 0x6FBE6574, 0x6FBE6578, 0x6FBE4238
P_UPKEEP_SENT, P_UPKEEP_ROW, P_FOOD_SENT = 0x6FB59310, 0x6FB592F0, 0x6FB5930C
T_UPKEEP_DEF, T_FOOD_DEF = 0x6F951E40, 0x6F951E90
JT_ONEVENT, JT_UPKEEP_FMT, JT_EMIT, JT_PREBUILD = 0x6F3A0854, 0x6F3BEDA4, 0x6F24A794, 0x6F0BE83C
JT_BASES = frozenset((JT_ONEVENT, JT_UPKEEP_FMT, JT_EMIT, JT_PREBUILD))   # 在册跳转表基址：函数线性解码到此止（其后为表数据）
ACC_CLEAR = 0x6F38F9B0           # 两累加域清零体（函数体中段，非入口）
# 整函数钉对象（入口）：指令条数与全文 sha256 期望由 --gen 取值后填入
WHOLE = (F_SLOT, F_CELL, F_READ_GOLD, F_READ_LUMB, F_READ_FOOD_USED, F_READ_FOOD_CAP, F_FOODCEIL, F_UPKEEP_T, F_TIER, F_UPKEEP_FMT,
         F_L10N, F_SETTEXT, F_SETCOLOR, F_ST_GOLD, F_ST_LUMB, F_ST_FOOD, F_ST_UPKEEP, F_ISOBS, F_ONEVENT, F_EV_JMP,
         F_OBS_REG, F_OBS_UNREG) + OBS_PRIMS + BINDERS + UNBINDERS + (
         F_EMIT, F_SET_G, F_SET_L, F_CLAMP, F_RESET, F_TICK, F_BROADCAST, F_REFRESH, F_COVER_BIND, F_COVER_ENTER, F_COVER_LEAVE, F_HOVER,
         F_TOOLTIP, F_BUILD, F_BAR_CTOR, F_ROW_WRITE, F_ROW_NORM, F_ROW_GET, F_CACHE_RESET, F_REG_GET, F_REG_HAS, F_REG_LIST,
         F_SETEN, F_STATE_TEST, F_CAP_TEST, F_DEFFLAG_TEST, F_STATE_SET, F_STATE_CLR, F_STATE_CHANGED, F_EVT_FIRE, F_FOURSTATE, F_GRAY,
         F_TXT_REGEN, F_ALLY_ARMS, F_ALLY_SETEABLE, F_ALLY_REFRESH, F_PREBUILD, F_GETCHILD, F_REFRESH66, F_COVER_HL_SET,
         0x6F249300, 0x6F23DE10, 0x6F35A2D0, 0x6F383D10, 0x6F38B190, F_SLOT_REBIND, 0x6F391FB0)
WHOLE_EXP = {                    # 入口 → (条数, sha256 前 16)——开发期由 --gen 取值
    0x6F1C3330: (6, 'ce429072af162f3c'),
    0x6F1C3360: (20, '6e0b3838805ff936'),
    0x6F247D30: (10, '710a19f114ad06e4'),
    0x6F248080: (10, '1b6e1cfe53849f4e'),
    0x6F247D20: (17, '1aaab3058a710fce'),
    0x6F247CE0: (18, '6500bf920f749d85'),
    0x6F029EC0: (41, 'c4c7eb13a52a4223'),
    0x6F02AC00: (103, '6fa54f693f642842'),
    0x6F3BEB90: (41, '2140dedd7cb01790'),
    0x6F3BEC10: (139, '22cda8bca889a997'),
    0x6F090B00: (44, '63e5c1a88b901636'),
    0x6F0C1020: (64, 'de7b680f909ff107'),
    0x6F0BFA30: (15, 'da202ff5b20ebce7'),
    0x6F3B0E00: (62, 'd1e5751639d83f2c'),
    0x6F3B1560: (62, 'e035cc1644bf2f5e'),
    0x6F3B3960: (84, '406ef44d41cb1a08'),
    0x6F3B4960: (34, 'cd032088efbf52c3'),
    0x6F350AC0: (12, 'b2f35ee0432ece8b'),
    0x6F3A07D0: (49, 'bd4041adfa597225'),
    0x6F3A0870: (42, 'ac23229c0f2379d3'),
    0x6F056AF0: (150, '51471c0eb4c657ee'),
    0x6F056E00: (9, 'b9a4080be9e5830b'),
    0x6F0565E0: (51, '735f35720c4ebeff'),
    0x6F056B10: (129, '9a01f4f42387c2dc'),
    0x6F056340: (152, '5d572efca57e3e39'),
    0x6F0566C0: (2, 'e66db554fb8875e0'),
    0x6F0562D0: (2, '93145914a317a862'),
    0x6F055D30: (12, '96ac193839e6f356'),
    0x6F24BAF0: (60, '7a790e5fd5f1761c'),
    0x6F24BC80: (60, 'adeccd33a6a20be5'),
    0x6F24BBA0: (61, '14c370713627bc63'),
    0x6F24BD30: (61, '3ae96e3d0ce1d201'),
    0x6F24B930: (60, 'f77f6c284094c170'),
    0x6F24BA10: (60, 'a7b03bc120680895'),
    0x6F24D730: (7, '44ee0bf2772f2ef2'),
    0x6F24D770: (7, 'cf06ec021234e828'),
    0x6F24D750: (7, 'e5c50240ee2b1217'),
    0x6F24D790: (7, '59a3d09d4e1c50c3'),
    0x6F24D6F0: (7, 'cb9ceaffc7135f66'),
    0x6F24D710: (7, '716151f4fb8472c7'),
    0x6F24A5D0: (142, 'eaf9185e093954eb'),
    0x6F38D250: (18, '96e99b76a97f620d'),
    0x6F38D400: (18, '988cd8215c61d4f5'),
    0x6F3A5820: (101, '8f57e5f1070df895'),
    0x6F38F820: (13, '56a674c9dc823fac'),
    0x6F3A4980: (17, '5fbcfeb72a9eb636'),
    0x6F3B2860: (69, '2d9a673fb434864c'),
    0x6F3B9220: (236, '0954b5ad8bbff41d'),
    0x6F3B4720: (12, '2db96337d7b28c71'),
    0x6F3A2460: (27, '5078ce50b866bd7e'),
    0x6F3A29C0: (22, '51f7943cac46b6cb'),
    0x6F3A7400: (44, '037cc47d1b1641f3'),
    0x6F3AC2C0: (432, 'ae9f790b9e1d973f'),
    0x6F397B60: (285, 'a58cc3b50b5cb455'),
    0x6F383C30: (62, '1297143358237387'),
    0x6F029470: (71, '155475cc2a0157d5'),
    0x6F029EA0: (4, '9a362c8a7c65f6a1'),
    0x6F1FB6D0: (2, '370f96af1b74b897'),
    0x6F02B330: (33, '68571ae8e6d8bdb9'),
    0x6F021FB0: (33, '77350a74711281ae'),
    0x6F022250: (28, '273f5a08fb0eb8f3'),
    0x6F022080: (50, 'fca3ea42a3fa1f89'),
    0x6F0A95F0: (88, 'ff224b3a105a8e46'),
    0x6F0BE360: (9, '705fe2aeace42ce0'),
    0x6F0BE380: (9, '8187818dcdbd6165'),
    0x6F0A9490: (10, '173c9afdbbc0d38b'),
    0x6F0BE2D0: (15, '57c16eb837bc4c2b'),
    0x6F0BF2F0: (16, '60e33e9c72326fef'),
    0x6F0BEFD0: (25, 'ac3667847b81be1e'),
    0x6F0BE4F0: (15, 'efd231ef8db50164'),
    0x6F0BF4F0: (191, '0c7109fcd4788dc1'),
    0x6F0A9700: (36, '5da40e552cfc7e99'),
    0x6F0AA2D0: (135, '6c2380d63c4e7d7a'),
    0x6F39ED80: (138, '5e29f43b1e5ae150'),
    0x6F392290: (21, '1a8e1b8daf08d87d'),
    0x6F3A8FC0: (153, '2ca2667895acfaf4'),
    0x6F0BE5A0: (192, '8bab1c7244769203'),
    0x6F0BE850: (137, '60cebb2c4e26fe23'),
    0x6F0AC320: (17, '78797c8a00243e0b'),
    0x6F3B46F0: (6, '71b788edf2c91e79'),
    0x6F249300: (6, '97ea2c180c9c218c'),
    0x6F23DE10: (12, '08073e149070c1f0'),
    0x6F35A2D0: (12, 'ad678341a97fbd76'),
    0x6F383D10: (12, '94e6f90ba580bc2c'),
    0x6F38B190: (18, '2dfffb603d611158'),
    0x6F3B2950: (183, '87c856116a030212'),
    0x6F391FB0: (51, '23681bc00638a843'),
}
WHOLE_MID = {ACC_CLEAR: (0x6F38F9B0, 0x6F38F9C8)}   # 中段体：起址、止址（不含）


def sec_identity(b):
    data = open(GAME, "rb").read()
    got = hashlib.sha256(data).hexdigest()
    check(got == GAME_SHA, "Game.dll sha256 = %s" % got)
    say("通道：capstone %s 线性解码；入口表 %d 项" % (capstone.__version__, len(b.build_entries())))


def sec_vtables(b):
    say("")
    say("§1 虚表与 RTTI")
    for vt, name, n, keys in ((VT_BAR, ".?AVCResourceBar@@", 28, {0x24: F_BUILD, 0x34: F_TICK, 0x6C: F_ONEVENT}),
                              (VT_HANDLER, ".?AVCResourceBarEventHandler@@", 6, {0x8: F_OBS_REG, 0xC: F_EV_JMP, 0x10: F_OBS_FIRE, 0x14: F_OBS_DISPATCH}),
                              (VT_COVER, ".?AVCResourceCover@@", 27, {0x5C: F_COVER_ENTER, 0x60: F_COVER_LEAVE})):
        slots = b.vt_slots(vt)
        ok = b.vtable_name(vt) == name and len(slots) == n and all(slots[off // 4] == fn for off, fn in keys.items())
        say("  %s vt 0x%08x %d 槽：%s" % (name, vt, len(slots), " ".join("+0x%02x=%08x" % (4 * i, v) for i, v in enumerate(slots))))
        check(ok, "%s 虚表 0x%08x：%d 槽；%s" % (name, vt, n, "、".join("+0x%02x=FUN_%08x" % (o, f) for o, f in keys.items())))
    after = b.u32(VT_BAR + 28 * 4)
    say("  CResourceBar 虚表 28 槽后首 dword＝0x%08x（%r，串数据非代码槽）" % (after, b.read(VT_BAR + 28 * 4, 8)))
    check(after == 0x454B5055 and len(b.vt_slots(VT_HANDLER)) == 6 and len(b.vt_slots(VT_COVER)) == 27,
          "资源条 28 槽／盖 27 槽／处理器 6 槽即各虚表全长（vt_slots 止于首个非 .text 值）⇒ 皆短于控制族 68 槽，资源条族虚表不挂状态位槽 vt+0x10c／+0xf0／+0x108")
    for vt, name, n, own108, ownf0 in ((0x6F95B050, "CTextFrame", 68, F_TXT_REGEN, F_STATE_CHANGED), (0x6F95CBF4, "CControl", 68, F_FOURSTATE, F_STATE_CHANGED),
                                       (0x6F95B318, "CButtonFrame", 68, 0x6F0AADD0, F_STATE_CHANGED), (0x6F95B884, "CCheckBox", 68, 0x6F0AC700, F_STATE_CHANGED),
                                       (0x6F95B468, "CSlider", 70, 0x6F0AB550, 0x6F0AB310), (0x6F95BCBC, "CEditBox", 69, 0x6F0B0A70, 0x6F0AFC90)):
        slots = b.vt_slots(vt)
        ok = b.vtable_name(vt) == ".?AV%s@@" % name and len(slots) == n and slots[0x10C // 4] == F_SETEN \
            and slots[0x104 // 4] == F_GETCHILD and slots[0x108 // 4] == own108 and slots[0xF0 // 4] == ownf0
        if ownf0 != F_STATE_CHANGED:
            ok = ok and any(t == "call 0x6f0befd0" for a, t in b.lines(ownf0))
        say("  %s vt 0x%08x %d 槽：+0x10c=%08x +0xf0=%08x +0x104=%08x +0x108=%08x" % (name, vt, len(slots), slots[0x10C // 4], slots[0xF0 // 4], slots[0x104 // 4], slots[0x108 // 4]))
        check(ok, "%s vt 0x%08x %d 槽：+0x10c=FUN_6f0a95f0、+0x104=FUN_6f0be850、+0x108=FUN_%08x；+0xf0＝%s" % (
            name, vt, n, own108, "FUN_6f0befd0（基类）" if ownf0 == F_STATE_CHANGED else "FUN_%08x（本类覆写，其内调基类 FUN_6f0befd0）" % ownf0))
    refs = b.dword_refs(F_SETEN)
    hosts = sorted({b.vtable_name(va - 0x10C) for va, sn in refs if sn == ".rdata"})
    check(len(refs) == 65 and all(sn == ".rdata" for va, sn in refs) and all(hosts) and not b.rel_sites(F_SETEN),
          "FUN_6f0a95f0：E8／E9 引用 0；dword 引用 %d 处全为 .rdata 虚表 +0x10c 槽（%d 类，含 CTextFrame／CControl／CButtonFrame／CCheckBox／CSlider／CEditBox）⇒ 只能经 vt+0x10c 进入"
          % (len(refs), len(hosts)))


def sec_whole(b):
    say("")
    say("§2 整函数钉（自入口线性解码到 ret 或在册跳转表基址：指令条数＋全文 sha256 前 16 位）")
    bad = []
    for ent in WHOLE:
        n, h = b.whole(ent)
        if WHOLE_EXP.get(ent) != (n, h):
            bad.append((ent, n, h))
        say("  FUN_%08x %3d 条 %s" % (ent, n, h))
    for start, end in WHOLE_MID.values():
        blob = b.read(start, end - start)
        h = hashlib.sha256(blob).hexdigest()[:16]
        say("  0x%08x..0x%08x %d 字节 sha256 %s" % (start, end, len(blob), h))
        if h != MID_EXP[start]:
            bad.append((start, len(blob), h))
    check(not bad, "%d 体整函数钉＋%d 中段体字节钉与在档期望逐项相同%s" % (len(WHOLE), len(WHOLE_MID), "" if not bad else " 不符=%r" % bad[:4]))


# ═══════════════════ 逐地址引证（地址, 指令文本须含片段） ═══════════════════
CITES = {
    "§3a 读原语与格读取壳": (
        (F_SLOT, r"0x58"), (0x6F1C3376, "lea ecx, [esi - 1]"), (0x6F1C3384, "and ecx, 0xfffffff7"), (0x6F1C3387, "add ecx, 0xa"), (F_READ_GOLD, "0x66666667"), (F_READ_LUMB, "0x66666667"),
        (F_READ_FOOD_USED, "0x66666667"), (F_READ_FOOD_CAP, r"\[esi \+ 0x80\]"), (F_READ_FOOD_CAP, r"\[esi \+ 0xa0\]"),
        (F_READ_FOOD_CAP, "call 0x6f029ec0")),
    "§3b 食物上限全局 FUN_6f029ec0／行选择子写方 FUN_6f029470／缓存复位 FUN_6f02b330": (
        (0x6F029EC0, r"\[0x6fb5930c\]"), (0x6F029EC5, "cmp eax, -1"), (0x6F029EE7, "0x6f951b14"), (0x6F029EE2, "0x6f951f54"),
        (0x6F029EEE, "call 0x6f022250"), (0x6F029F05, "call 0x6f022080"), (0x6F029F0A, r"\[0x6fb5930c\], eax"), (0x6F029F14, "0x6fb5930c"),
        (0x6F029F2C, "0x12c"), (0x6F029F3F, r"\[0x6fb592f0\], 1"), (0x6F029F4D, "0x6f951e90"),
        (0x6F02947A, "call 0x6f029930"), (0x6F0294CA, "0x6f951c24"), (0x6F0294F2, "0x57415233"), (0x6F0294FB, r"\[0x6fb592f0\], edi"),
        (0x6F029511, r"\[0x6fb592f0\], 0"), (F_ROW_NORM, r"\[0x6fb592f0\], 1"), (0x6F029EA9, "cmovbe eax"), (F_ROW_GET, r"\[0x6fb592f0\]"),
        (0x6F02B335, r"\[0x6fb5930c\], 0xffffffff"), (0x6F02B33F, r"\[0x6fb59310\], 0xffffffff"), (0x6F02B353, "0x6fb59314"),
        (0x6F02B3F3, "0x6fb59334")),
    "§3c 维护阈值表 FUN_6f02ac00／档位 FUN_6f3beb90／文案 FUN_6f3bec10": (
        (0x6F02AC0C, r"\[0x6fb59310\], -1"), (0x6F02AC81, "0x6f951e40"), (0x6F02AC88, r"\[0x6fb59310\], eax"), (0x6F02AC6F, r"\[0x6fb592f0\]"),
        (0x6F3BEBA6, r"\[esi \+ 0xf0\]"), (0x6F3BEBB5, r"\[edi \+ 0x150\]"), (0x6F3BEBCE, "call 0x6f247d20"), (0x6F3BEBDD, "call 0x6f02ac00"),
        (0x6F3BEBEF, "jge 0x6f3bebfd"), (0x6F3BEBFE, r"lea eax, \[esi \+ 1\]"),
        (0x6F3BEC42, r"\[edi \+ 0x150\]"), (0x6F3BEC53, "push 1"), (0x6F3BEC96, "mov ecx, 0x6f965c00"), (0x6F3BECC3, "0x6f3beda4"),
        (0x6F3BED70, "push 0x6f972c44")),
    "§3d 四读数站": (
        (0x6F3B0E26, r"\[edi \+ 0xf0\]"), (0x6F3B0E35, r"\[esi \+ 0x150\]"), (0x6F3B0E4C, r"\[edi \+ 0x50\]"), (0x6F3B0E6C, "push 0x6f964e34"),
        (0x6F3B0E7C, r"\[esi \+ 0x124\]"), (0x6F3B0E89, "call 0x6f0c1020"), (0x6F3B0E8E, r"\[esi \+ 0x158\]"), (0x6F3B0E9D, r"\[esi \+ 0x134\]"),
        (0x6F3B0EA8, "call 0x6f3ac2c0"), (0x6F3B1586, r"\[edi \+ 0xf0\]"), (0x6F3B15AC, r"\[edi \+ 0x60\]"), (0x6F3B15DC, r"\[esi \+ 0x128\]"),
        (0x6F3B15FD, r"\[esi \+ 0x138\]"), (0x6F3B3995, r"\[esi \+ 0x150\]"), (0x6F3B39C5, "push 0x6f994000"), (0x6F3B3A09, "0xffff0000"),
        (0x6F3B3A15, "0xffffffff"), (0x6F3B3A35, r"\[esi \+ 0x15c\]"), (0x6F3B4979, "call 0x6f3beb90"), (0x6F3B4981, "call 0x6f3bec10"),
        (0x6F3B4986, r"\[esi \+ 0x12c\]"), (0x6F3B49A4, r"\[esi \+ 0x13c\]"),
        (0x6F0C1054, r"\[esi \+ 0x94\]"), (0x6F0C1076, r"\[esi \+ 0x98\]"), (0x6F0C1026, r"\[esi \+ 0x9c\]"), (0x6F0C10D9, r"\[esi \+ 0xa0\], 0"),
        (0x6F0BFA3A, r"\[ecx \+ 0x68\]"), (0x6F0BFA41, r"\[ecx \+ 0x6b\]"), (0x6F0BFA48, r"\[ecx \+ 0x6a\]"), (0x6F0BFA4E, r"\[ecx \+ 0x69\]")),
    "§3e tick FUN_6f3a4980／广播体 FUN_6f3b2860／ctor FUN_6f383c30": (
        (0x6F3A4983, r"\[esi \+ 0x154\], 0"), (0x6F3A498C, r"\[esi \+ 0x154\], 1"), (0x6F3A499B, r"\[eax \+ 0x28\]"), (0x6F3A49A0, "call 0x6f3b2860"),
        (0x6F3A49A5, r"\[esi \+ 0x144\]"), (0x6F3A49B0, "call 0x6f3b0bc0"), (0x6F3A49B7, "call 0x6f3b18e0"), (0x6F3A49BD, "ret 4"),
        (0x6F3B2866, r"\[ebx \+ 0x150\]"), (0x6F3B288D, r"\[ebx \+ 0x150\], eax"), (0x6F3B28A0, "push 0"), (0x6F3B28B1, "push 1"), (0x6F3B28C0, "push 3"),
        (0x6F3B28CF, "push 4"), (0x6F3B28DE, "push 2"), (0x6F3B28ED, "push 2"),
        (0x6F383C64, "0x6f993e54"), (0x6F383C6A, r"\[esi \+ 0x150\], 0xc"), (0x6F383C74, "0x154"), (0x6F383C7E, "0x158"), (0x6F383C88, "0x15c"),
        (0x6F383C99, "0x160"), (0x6F383CB1, "call 0x6f120628"), (0x6F383CC7, "call 0x6f383d10")),
    "§3f 资源盖与悬停": (
        (0x6F3A2463, r"\[esi \+ 0x70\]"), (0x6F3A246C, r"\[ecx \+ 0x90\], 1"), (0x6F3A2476, r"\[eax \+ 0x68\]"), (0x6F3A2479, "push 4"),
        (0x6F3A2487, "call 0x6f34f3a0"), (0x6F3A248C, r"\[eax \+ 0x1ac\]"), (0x6F3A2495, r"\[esi \+ 0x124\], 0"), (0x6F3A249E, r"\[esi \+ 0x128\]"),
        (0x6F3A24B5, "push 0x6fb69bb8"), (0x6F3A24BC, r"\[eax \+ 0xc\]"),
        (0x6F3A29C3, r"\[esi \+ 0x70\]"), (0x6F3A29CC, r"\[ecx \+ 0x90\], 1"), (0x6F3A29D6, r"\[eax \+ 0x68\]"), (0x6F3A29E2, r"\[esi \+ 0x124\], 0"),
        (0x6F3A29EB, r"\[esi \+ 0x12c\]"), (0x6F3A2A09, r"\[eax \+ 0xc\]"),
        (0x6F3A7407, "call 0x6f350ac0"), (0x6F3A7410, "call 0x6f023e00"), (0x6F3A7420, "push 0x2a"), (0x6F3A7424, "call 0x6f023ed0"),
        (0x6F3A7434, "call 0x6f34f3a0"), (0x6F3A743B, "call 0x6f34f8b0"), (0x6F3A7447, r"\[ecx \+ 8\], 5"), (0x6F3A7451, r"\[eax \+ 0x90\], 0"),
        (0x6F3A745B, r"\[edx \+ 0x64\]"), (0x6F3A745E, r"\[esi \+ 0x158\], 0"), (0x6F3A7468, r"\[esi \+ 0x15c\], 0"), (0x6F3A747E, "call 0x6f3ac2c0"),
        (0x6F3B472D, r"\[ecx \+ 0x128\], eax"), (0x6F3B4736, r"\[ecx \+ 0x12c\], eax"), (0x6F3B473C, r"\[ecx \+ 0x124\], edx"), (0x6F3B4743, "ret 0xc"),
        (0x6F3B46F6, r"\[ecx \+ 0x70\], eax")),
    "§3g 联盟槽 setter 链": (
        (F_RESET, r"\[esi \+ 0x17c\]"), (F_RESET, "call 0x6f38d250"), (F_RESET, r"\[esi \+ 0x180\]"), (F_RESET, "call 0x6f38d400"),
        (0x6F3A5827, "mov ecx, 1"), (0x6F3A582C, "call 0x6f0576f0"), (0x6F3A5835, r"\[esi \+ 0x16c\]"), (0x6F3A583D, r"\[esi \+ 0x168\]"),
        (0x6F3A5858, "imul ebx, eax"), (0x6F3A585B, r"\[ecx \+ 0x28\]"), (0x6F3A5860, "call 0x6f1c3330"), (0x6F3A586A, "sub eax, 0"),
        (0x6F3A586D, "je 0x6f3a58d9"), (0x6F3A5870, "jne 0x6f3a5931"), (0x6F3A5876, "add ecx, 0x60"), (0x6F3A5891, r"\[esi \+ 0x180\]"),
        (0x6F3A58B5, "0x6fbe6578"), (0x6F3A58C9, "call 0x6f38d400"), (0x6F3A58D9, "add ecx, 0x50"), (0x6F3A58F4, r"\[esi \+ 0x17c\]"),
        (0x6F3A5918, "0x6fbe6574"), (0x6F3A592C, "call 0x6f38d250"), (0x6F3A5939, "ret 8")),
    "§3h 控件状态位写方与四态切换体": (
        (0x6F0A95F3, r"\[ebp \+ 8\], 0"), (0x6F0A95F7, "je 0x6f0a9606"), (0x6F0A9601, "jmp 0x6f0be2d0"), (0x6F0A960E, "jmp 0x6f0bf2f0"),
        (0x6F0BE363, r"\[ecx \+ 0x1d4\]"), (0x6F0BE383, r"\[ecx \+ 0x1cc\]"), (0x6F0A9493, r"\[ecx \+ 0x1f0\]"),
        (0x6F0BE2D3, r"\[ecx \+ 0x1d4\]"), (0x6F0BE2D9, r"\[ecx \+ 0x1d8\]"), (0x6F0BE2DF, "or edx, eax"), (0x6F0BE2E4, r"\[ecx \+ 0x1d4\], edx"),
        (0x6F0BE2EC, "je 0x6f0be2fa"), (0x6F0BE2F4, r"\[eax \+ 0xf0\]"), (0x6F0BF2F6, r"\[ecx \+ 0x1d4\]"), (0x6F0BF2FE, "and edx, eax"),
        (0x6F0BF300, r"\[ecx \+ 0x1d8\]"), (0x6F0BF316, r"\[eax \+ 0xf0\]"),
        (0x6F0BEFDC, "cmp dword ptr [0x6fbb9d98], esi"), (0x6F0BEFE6, "call 0x6f0be360"), (0x6F0BEFF4, "call 0x6f09cca0"), (0x6F0BEFFB, "call 0x6f0be4f0"),
        (0x6F0BF004, r"\[eax \+ 0x108\]"), (0x6F0BE4F1, "push 0x40090068"), (0x6F0BE4F8, "call 0x6f0566d0"), (0x6F0BE4FD, "0x6fb664c4"),
        (0x6F0BE50A, "cmovne edx, ecx"), (0x6F0BE517, "push 0x6fb664bc"), (0x6F0BE51C, r"\[eax \+ 0x10\]"),
        (0x6F0BF4F2, "push 0x10"), (0x6F0BF4F6, "call 0x6f0be380"), (0x6F0BF505, r"\[eax \+ 0x104\]"), (0x6F0BF52E, "push 0x40"), (0x6F0BF579, "push 0x20"),
        (0x6F0BF58A, r"\[esi \+ 0x1bc\], 0"), (0x6F0BF599, "call 0x6f0be5a0"), (0x6F0BF5B8, r"\[esi \+ 0x1bc\]"), (0x6F0BF5DA, r"\[esi \+ 0x1c0\]"),
        (0x6F0BF5FC, r"\[esi \+ 0x1c4\]"), (0x6F0BF626, r"\[esi \+ 0x1c8\]"), (0x6F0BF634, r"\[esi \+ 0x1b8\]"), (0x6F0BF648, r"\[eax \+ 0xd0\]"),
        (0x6F0BF652, r"\[eax \+ 0xd4\]"), (0x6F0BF658, r"inc dword ptr \[edi \+ 4\]"), (0x6F0BF665, r"dec dword ptr \[ecx \+ 4\]"),
        (0x6F0BF685, r"\[eax \+ 0xd8\]"), (0x6F0BF6CD, "call dword ptr [eax]"),
        (0x6F0BE5D4, "0x6f0be83c"), (0x6F0BE5F4, "push 0x1dc"), (0x6F0BE5F9, "call 0x6f120628"), (0x6F0BE616, "call 0x6f0a4700"),
        (0x6F0BE647, "call 0x6f0bd750"), (0x6F0BE654, r"\[eax \+ 0xd0\]")),
    "§3i 文本帧状态色前段 FUN_6f0aa2d0 与灰度体 FUN_6f0a9700": (
        (0x6F0AA2EC, r"\[esi \+ 0x204\]"), (0x6F0AA30F, r"\[esi \+ 0x1ec\], 0"), (0x6F0AA333, r"\[eax \+ 0x10\]"), (0x6F0AA34B, "call 0x6f0be360"),
        (0x6F0AA356, "push 0x80"), (0x6F0AA35B, "call 0x6f0a9490"), (0x6F0AA364, r"\[esi \+ 0x1fc\]"), (0x6F0AA375, "call 0x6f0a9700"),
        (0x6F0AA37C, "push 0x200"), (0x6F0AA38A, "push 0x10"), (0x6F0AA38E, "call 0x6f0be360"), (0x6F0AA397, "push 1"), (0x6F0AA39B, "call 0x6f0be380"),
        (0x6F0AA3A4, "push 2"), (0x6F0AA3A8, "call 0x6f0be360"), (0x6F0AA3B1, r"\[esi \+ 0x1f8\]"), (0x6F0AA3B9, r"\[esi \+ 0x1f4\]"),
        (0x6F0AA3BF, r"\[ebp - 4\], eax"), (0x6F0AA47D, "call 0x6f17f6e0"), (0x6F0AA4B3, "call 0x6f0bf4f0"),
        (0x6F0A970F, "imul eax, eax, 0x97"), (0x6F0A971F, "imul eax, ecx, 0x4d"), (0x6F0A9736, "lea eax, [ecx*8]"), (0x6F0A973D, "sub eax, ecx"), (0x6F0A973F, "shl eax, 2"), (0x6F0A9750, "mov byte ptr [edi], bl"),
        (0x6F0A9758, r"\[esi \+ 3\]")),
    "§3j 联盟槽显隐臂 FUN_6f39ed80／FUN_6f392290 与刷新 FUN_6f3a8fc0": (
        (0x6F39ED9E, r"\[esi \+ 0x38\]"), (0x6F39EDA5, "and eax, 0x100"), (0x6F39EDB6, "and edx, 0x200"), (0x6F39EDAC, r"\[edi \+ 0x18c\]"),
        (0x6F39EDC8, "call 0x6f0be360"), (0x6F39EDCD, r"\[edi \+ 0x190\]"), (0x6F39EDE7, r"\[edi \+ 0x194\]"), (0x6F39EDF1, r"\[eax \+ 0x10c\]"),
        (0x6F39EE10, "call 0x6f0bf2f0"), (0x6F39EE17, "call 0x6f0ac320"), (0x6F39EE26, r"\[eax \+ 0x10c\]"), (0x6F39EE2F, r"\[ebp - 8\], 0"),
        (0x6F39EE33, "je 0x6f39eeb3"), (0x6F39EE37, "je 0x6f39ee3d"), (0x6F39EE3B, "je 0x6f39eeb3"), (0x6F39EE47, "mov ecx, 0x6f98f06c"),
        (0x6F39EE4C, "call 0x6f324ad0"), (0x6F39EE58, "call 0x6f0a62a0"), (0x6F39EE67, "mov ecx, 0x6f98f07c"), (0x6F39EE87, r"\[eax \+ 0x10c\]"),
        (0x6F39EE97, r"\[eax \+ 0x10c\]"), (0x6F39EE9D, r"\[edi \+ 0x174\], 1"), (0x6F39EEB5, "call 0x6f38f820"), (0x6F39EEC4, "mov ecx, 0x6f98f08c"),
        (0x6F39EEE4, "mov ecx, 0x6f98f0a4"), (0x6F39EF04, r"\[eax \+ 0x10c\]"), (0x6F39EF14, r"\[eax \+ 0x10c\]"), (0x6F39EF1A, r"\[edi \+ 0x174\], 0"),
        (0x6F39229B, r"\[edi \+ 0x1a0\]"), (0x6F3922A3, r"\[eax \+ 0x10c\]"), (0x6F3922A9, r"\[edi \+ 0x1a4\]"), (0x6F3922BA, r"\[edi \+ 0x174\]"),
        (0x6F3922C0, "call 0x6f39ed80"),
        (0x6F3A8FDB, r"\[ecx \+ 0x30\]"), (0x6F3A8FE4, r"\[esi \+ 0x38\]"), (0x6F3A8FFB, "and ecx, 0x100"), (0x6F3A9007, "and ecx, 0x200"),
        (0x6F3A9017, "and edx, 0x400"), (0x6F3A9034, "call 0x6f1c3330"), (0x6F3A9043, r"\[edi \+ 0x270\], 0"), (0x6F3A9050, r"\[edi \+ 0xf0\]"),
        (0x6F3A9061, "call 0x6f249300"), (0x6F3A906A, r"\[edi \+ 0x30\]"), (0x6F3A9071, "call 0x6f3b2950"), (0x6F3A9080, "call 0x6f391fb0"),
        (0x6F3A9094, "call 0x6f23de10"), (0x6F3A9099, r"\[eax \+ 0x38\]"), (0x6F3A90B6, "call 0x6f392290"), (0x6F3A90BF, r"\[eax \+ 0xd4\]"),
        (0x6F3A90D5, "cmp ebx, 0xc"), (0x6F3A90FA, r"\[eax \+ 0xd0\]"), (0x6F3A9109, r"\[ecx \+ 0xc0\]"), (0x6F3A9114, r"\[ebx \+ 0x19c\]"),
        (0x6F3A9122, "call 0x6f0be360"), (0x6F3A912F, "call 0x6f0be2d0"), (0x6F3A9143, "call 0x6f0bf2f0"), (0x6F3A914A, "call 0x6f0ac320"),
        (0x6F3A915F, r"\[eax \+ 0x10c\]"), (0x6F3A9165, "call 0x6f38f9b0"), (0x6F3A9173, r"\[eax \+ 0x10c\]"), (0x6F3A9179, "call 0x6f38f9b0"),
        (0x6F249300, r"\[ecx \+ 0x30\]"), (0x6F24930C, r"\[ecx \+ 0x28\], dx"), (0x6F23DE10, r"\[ecx \+ 0x38\], 0"), (0x6F23DE15, "lea esi, [ecx + 0x38]"), (0x6F23DE22, "call 0x6f23f770"), (0x6F23DE27, r"\[esi\]"),
        (0x6F0AC321, "push 0x400c0064"), (0x6F0AC328, "call 0x6f0566d0"), (0x6F0AC33F, "call 0x6f0be360"), (0x6F0AC352, r"\[eax \+ 0x10\]")),
}
MID_EXP = {0x6f38f9b0: '0818b05a2753f160'}


def sec_cites(b):
    say("")
    say("§3 逐地址引证（该址指令文本须含片段；指令全文见整函数钉）")
    bad, total = [], 0
    for title, items in CITES.items():
        say("  " + title)
        for addr, frag in items:
            ent = b.func_of(addr)
            txt = None
            if ent is not None:
                ls = b.lines(ent, addr - ent + 16)
                for a, t in ls:
                    if a == addr:
                        txt = t
                        break
                    if a > addr:
                        break
                if txt is not None and not re.search(frag, txt) and ent == addr:
                    hit = [t for a, t in ls if re.search(frag if "\\" in frag else re.escape(frag), t)]
                    if hit:
                        txt = "[函数体 %d 处含] %s" % (len(hit), hit[0])
            total += 1
            if txt is None or not re.search(frag if "\\" in frag else re.escape(frag), txt):
                bad.append((addr, frag, txt))
            else:
                say("    0x%08x  %s" % (addr, txt))
    check(not bad, "%d 条逐地址引证全部命中%s" % (total, "" if not bad else " 未中=%r" % bad[:6]))


def sec_census(b):
    say("")
    say("§4 引用普查（E8／E9 rel32 与全镜像 dword 字节扫描；宿主＝入口表归属）")

    def show_sites(target, label):
        st = b.rel_sites(target)
        say("  %s：%d 站" % (label, len(st)))
        for a, k, h in st:
            say("    0x%08x %s 宿主 FUN_%s" % (a, k, "%08x" % h if h else "?"))
        return st
    for g, name, want in ((P_ACC_G, "联盟黄金累加域 [0x6fbe6574]", {0x6F38D26B, ACC_CLEAR + 2, 0x6F3A591A}),
                          (P_ACC_L, "联盟木材累加域 [0x6fbe6578]", {0x6F38D41B, ACC_CLEAR + 12, 0x6F3A58B7})):
        refs = b.dword_refs(g)
        rows = [(va, b.func_of(va), b.ins_at(va)) for va, sn in refs]
        say("  %s：dword 引用 %d 处" % (name, len(rows)))
        for va, h, ins in rows:
            say("    0x%08x 宿主 FUN_%08x  %s" % (va, h or 0, ins[1] if ins else "?"))
        check({va for va, sn in refs} == want and all(sn == ".text" for va, sn in refs),
              "%s：全镜像 dword 引用恰 3 处（setter 累加、清零体、钳制臂读），无其他引用" % name)
    for g, name in ((P_FOOD_SENT, "食物上限缓存 [0x6fb5930c]"), (P_UPKEEP_SENT, "维护阈值表缓存 [0x6fb59310]")):
        refs = b.dword_refs(g)
        hosts = {}
        for va, sn in refs:
            hosts.setdefault(b.func_of(va) or 0, []).append((va, b.ins_at(va)))
        for h, lst in sorted(hosts.items()):
            for va, ins in lst:
                say("    %s 0x%08x 宿主 FUN_%08x  %s" % (name, va, h, ins[1] if ins else "?"))
        writes = [va for va, sn in refs if b.ins_at(va) and b.ins_at(va)[1].startswith("mov") and re.search(r"ptr \[[^\]]+\], ", b.ins_at(va)[1])]
        check({h for h in hosts} == ({F_FOODCEIL, F_CACHE_RESET} if g == P_FOOD_SENT else {F_UPKEEP_T, F_CACHE_RESET})
              and len(writes) == (5 if g == P_FOOD_SENT else 3),
              "%s：引用宿主恰 FUN_%08x 与缓存复位 FUN_6f02b330；写站 %d 处（mov 目的操作数，含立即数 1／0x12c／−1 复位）" % (
                  name, F_FOODCEIL if g == P_FOOD_SENT else F_UPKEEP_T, len(writes)))
    refs = b.dword_refs(P_UPKEEP_ROW)
    kinds = {}
    for va, sn in refs:
        ins = b.ins_at(va)
        txt = ins[1] if ins else "?"
        mn = txt.split()[0] if txt != "?" else "?"
        kinds.setdefault(mn, []).append((va, b.func_of(va), txt))
    for mn in sorted(kinds):
        say("  行选择子 [0x6fb592f0] 指令形 %s：%d 处" % (mn, len(kinds[mn])))
        if mn == "mov" and any("], " in t and "ptr [0x6fb592f0]," in t for _, _, t in kinds[mn]):
            for va, h, t in kinds[mn]:
                if "ptr [0x6fb592f0]," in t:
                    say("    写站（指令址）0x%08x 宿主 FUN_%08x  %s" % (b.ins_at(va)[0], h or 0, t))
    writes = sorted(b.ins_at(va)[0] for va, sn in refs if b.ins_at(va) and b.ins_at(va)[1].startswith("mov dword ptr [0x6fb592f0],"))
    check(len(refs) == 56 and all(sn == ".text" for va, sn in refs) and writes == [0x6F0294FB, 0x6F029511] and all(b.func_of(w) == F_ROW_WRITE for w in writes),
          "行选择子 [0x6fb592f0]：全镜像 dword 引用 %d 处全在 .text；写站恰 2（0x6f0294fb 写 edi、0x6f029511 写 0），同在 FUN_6f029470" % len(refs))
    say("  行选择子调用站：FUN_6f029470 ← %s；缓存复位 FUN_6f02b330 ← E9 尾跳 %s（E8 直调 %d）" % (
        ["0x%08x" % a for a, h in b.callers(F_ROW_WRITE)], ["0x%08x@FUN_%08x" % (a, h or 0) for a, k, h in b.rel_sites(F_CACHE_RESET) if k == "jmp"],
        len(b.callers(F_CACHE_RESET))))
    check([a for a, h in b.callers(F_ROW_WRITE)] == [0x6F028034] and not b.callers(F_CACHE_RESET)
          and sorted(a for a, k, h in b.rel_sites(F_CACHE_RESET) if k == "jmp") == [0x6F02A5D6, 0x6F02A6B6]
          and sorted({h for a, k, h in b.rel_sites(F_CACHE_RESET) if k == "jmp"}) == [0x6F02A5A0, 0x6F02A690],
          "行选择子写方 FUN_6f029470 唯一调用站 0x6f028034；缓存复位 FUN_6f02b330 无 E8 直调、E9 尾跳恰 2 站（0x6f02a5d6 宿主 FUN_6f02a5a0、0x6f02a6b6 宿主 FUN_6f02a690）")
    def hs(lst):
        return "、".join("FUN_%08x" % h for h in sorted(set(lst))) or "空"

    for fn, label, want_e8, want_e9, want_hosts, want_e9_hosts, want_refs in (
            (ACC_CLEAR, "清零体 0x6f38f9b0", 2, 0, {F_ALLY_REFRESH}, set(), 0),
            (F_SET_G, "setter FUN_6f38d250", 3, 0, {F_RESET, F_CLAMP}, set(), 0), (F_SET_L, "setter FUN_6f38d400", 3, 0, {F_RESET, F_CLAMP}, set(), 0),
            (F_RESET, "复位 FUN_6f38f820", 2, 0, {F_ALLY_ARMS, F_SLOT_REBIND}, set(), 0),
            (F_CLAMP, "钳制臂 FUN_6f3a5820", 3, 0, {0x6F39F9B0}, set(), 0),
            (F_TOOLTIP, "tooltip 构建体 FUN_6f3ac2c0", 5, 0, {F_HOVER, F_ST_GOLD, F_ST_LUMB, F_ST_FOOD, F_ST_UPKEEP}, set(), 0),
            (F_HOVER, "悬停处理 FUN_6f3a7400", 1, 0, {F_ONEVENT}, set(), 0),
            (F_ALLY_SETEABLE, "FUN_6f392290", 1, 0, {F_ALLY_REFRESH}, set(), 0),
            (F_ALLY_REFRESH, "联盟对话框刷新 FUN_6f3a8fc0", 2, 0, {0x6F38BA30, 0x6F3938E0}, set(), 0),
            (F_SLOT_REBIND, "槽帧换绑 FUN_6f3b2950", 1, 0, {F_ALLY_REFRESH}, set(), 0), (0x6F391FB0, "FUN_6f391fb0", 1, 0, {F_ALLY_REFRESH}, set(), 0),
            (F_ALLY_ARMS, "显隐臂 FUN_6f39ed80", 4, 0, {0x6F391FB0, F_ALLY_SETEABLE, 0x6F39F9B0, F_SLOT_REBIND}, set(), 0),
            (F_COVER_BIND, "盖绑定 FUN_6f3b4720", 4, 0, {F_BUILD}, set(), 0),
            (F_EVT_FIRE, "FUN_6f0be4f0", 1, 0, {F_STATE_CHANGED}, set(), 0),
            (F_ROW_NORM, "行规范化 FUN_6f029ea0", 0, 0, set(), set(), 0), (F_COVER_HL_SET, "盖高亮帧写方 FUN_6f3b46f0", 0, 0, set(), set(), 0),
            (F_FOURSTATE, "四态切换体 FUN_6f0bf4f0", 11, 2, None, {0x6F0B4230}, "rdata"), (F_STATE_CHANGED, "FUN_6f0befd0", 21, 1, None, {0x6F298940}, "rdata"),
            (F_ROW_GET, "行取值 FUN_6f1fb6d0", 0, 0, set(), set(), (0x6F1ECD28, ".text")),
            (F_COVER_ENTER, "盖进入 FUN_6f3a2460", 0, 0, set(), set(), (VT_COVER + 0x5C, ".rdata")),
            (F_COVER_LEAVE, "盖离开 FUN_6f3a29c0", 0, 0, set(), set(), (VT_COVER + 0x60, ".rdata")),
            (F_BUILD, "建帧 FUN_6f397b60", 0, 0, set(), set(), (VT_BAR + 0x24, ".rdata")),
            (F_ONEVENT, "OnEvent FUN_6f3a07d0", 0, 0, set(), set(), (VT_BAR + 0x6C, ".rdata")),
            (F_TICK, "tick FUN_6f3a4980", 0, 0, set(), set(), (VT_BAR + 0x34, ".rdata")),
            (F_EV_JMP, "事件分派壳 FUN_6f3a0870", 0, 0, set(), set(), (VT_HANDLER + 0xC, ".rdata"))):
        st = b.rel_sites(fn)
        e8 = [h for a, k, h in st if k == "call"]
        e9 = [h for a, k, h in st if k == "jmp"]
        refs = b.dword_refs(fn)
        for a, k, h in st:
            say("    0x%08x %s 宿主 FUN_%s" % (a, k, "%08x" % h if h else "?"))
        ok = len(e8) == want_e8 and len(e9) == want_e9 and set(e9) == want_e9_hosts and (want_hosts is None or set(e8) == want_hosts)
        if want_refs == 0:
            ok = ok and not refs
        elif isinstance(want_refs, str):
            ok = ok and bool(refs) and all(sn == "." + want_refs for va, sn in refs)
        else:
            ok = ok and refs == [want_refs]
        where = {0: "无 dword 引用", "rdata": "dword 引用 %d 处全为 .rdata 虚表槽" % len(refs)}
        detail = ""
        if isinstance(want_refs, tuple) and b.sec(want_refs[0]) == ".text" and b.ins_at(want_refs[0]):
            detail = "；指令 0x%08x `%s` 宿主 FUN_%08x" % (b.ins_at(want_refs[0]) + (b.func_of(want_refs[0]),))
        check(ok, "%s：E8 调用站 %d（宿主 %s）；E9 尾跳站 %d（宿主 %s）；%s" % (
            label, want_e8, hs(e8) if want_hosts is not None else "%d 个体" % len(set(e8)), want_e9, hs(e9),
            where[want_refs] if want_refs in where else "dword 引用恰 0x%08x（%s）" % want_refs + detail))
    for fn, label in ((F_FOODCEIL, "食物上限 FUN_6f029ec0"), (F_UPKEEP_T, "阈值项 FUN_6f02ac00"), (F_SETTEXT, "文本站 FUN_6f0c1020"),
                      (F_ISOBS, "观察者门 FUN_6f350ac0"), (F_BROADCAST, "广播体 FUN_6f3b2860"), (F_REFRESH, "四站刷新 FUN_6f3b9220"),
                      (F_TIER, "档位 FUN_6f3beb90"), (F_UPKEEP_FMT, "文案 FUN_6f3bec10"),
                      (F_STATE_SET, "置位体 FUN_6f0be2d0"), (F_STATE_CLR, "清位体 FUN_6f0bf2f0"), (F_PREBUILD, "四态预建 FUN_6f0be5a0"), (0x6F391FB0, "FUN_6f391fb0")):
        cs = b.callers(fn)
        hosts = sorted({h for a, h in cs if h})
        say("  %s：E8 调用站 %d，宿主 %d：%s" % (label, len(cs), len(hosts), " ".join("FUN_%08x" % h for h in hosts)))
        check(len(cs) > 0, "%s：E8 调用站 %d 处（宿主 %d 个，列表在上）" % (label, len(cs), len(hosts)))
    refs = b.dword_refs(F_EMIT)
    check(not b.rel_sites(F_EMIT) and refs == [(0x6F971700, ".rdata")] and b.vtable_name(0x6F9716F4) == ".?AVCPlayerWar3@@" and b.u32(0x6F9716F4 + 0xC) == F_EMIT,
          "发射站 FUN_6f24a5d0：无 E8／E9；dword 引用恰 1＝虚表 0x6f9716f4（RTTI .?AVCPlayerWar3@@）+0xc 槽 ⇒ 只经该虚表槽进入")
    cs = b.callers(F_BROADCAST)
    for a, h in cs:
        say("    广播体调用站 0x%08x 宿主 FUN_%08x" % (a, h or 0))
    check(sorted({h for a, h in cs}) == [0x6F356F30, 0x6F359B30, F_TICK],
          "广播体 FUN_6f3b2860 的 E8 调用站宿主恰三：tick FUN_6f3a4980、FUN_6f356f30、FUN_6f359b30（后二者语义未证）")


def sec_negative(b):
    say("")
    say("§5 负结论两通道之字节面（执行台面见 e0333-hudres-emu.txt §7／§8／§10）")
    ent = set(b.build_entries())

    def direct(fn):
        return {int(t.split()[1], 16) for a, t in b.lines(fn) if t.startswith("call 0x")}

    def writers(group):
        return sorted(fn for fn in group if any(t in ("call 0x6f0c1020", "jmp 0x6f0c1020") for a, t in b.lines(fn)))

    slots = b.vt_slots(VT_BAR) + b.vt_slots(VT_HANDLER)
    d1 = set(slots)
    for fn in slots:
        d1 |= {c for c in direct(fn) if c in ent}
    d2 = set(d1)
    for fn in d1:
        d2 |= {c for c in direct(fn) if c in ent}
    six = [0x6F3B0BC0, F_ST_GOLD, F_ST_LUMB, 0x6F3B18E0, F_ST_FOOD, F_ST_UPKEEP]
    w1, w2 = writers(d1), writers(d2)
    say("  资源条 28 槽＋处理器 6 槽：一层 E8 闭包 %d 体、二层 %d 体（被调须为入口表内函数）；闭包内调文本站 FUN_6f0c1020 者：%s" % (
        len(d1), len(d2), " ".join("FUN_%08x" % f for f in w2)))
    touches = sorted(fn for fn in d1 if any(t in ("call 0x6f38d250", "call 0x6f38d400", "call 0x6f38f9b0") or "0x6fbe6574" in t
                                                   or "0x6fbe6578" in t for a, t in b.lines(fn)))
    tick = sorted(t for a, t in b.lines(F_TICK) if t.startswith("call 0x"))
    check(w1 == six and w2 == six and not touches and tick == ["call 0x6f3b0bc0", "call 0x6f3b18e0", "call 0x6f3b2860"],
          "资源条族一层／二层 E8 闭包内写文本帧者恰六体：四读数站＋FPS／内存文本体 ⇒ 资源条四文本帧无其他写方、无逐帧累加驱动；"
          "一层闭包内无体调联盟 setter／清零体或读两累加域（资源条与联盟累加域零交集）；tick 直接调用恰三（广播体＋FPS／内存体）")
    e9 = sorted({h for a, k, h in b.rel_sites(F_SETTEXT) if k == "jmp"})
    check(not b.dword_refs(F_SETTEXT) and len(b.callers(F_SETTEXT)) == 77 and e9 == [0x6F0BB950, 0x6F0BB9F0, 0x6F0BBC10] and not [f for f in e9 if f in d2],
          "文本站 FUN_6f0c1020 无 dword 引用 ⇒ 文本只经 E8 调用站（全镜像 77 站）与 E9 尾跳（3 站，宿主皆不在资源条族二层闭包内）写入；"
          "上条闭包扫描（call＋jmp）覆盖资源条族全部写方")
    for st, e9_host in ((F_ST_GOLD, None), (F_ST_LUMB, None), (F_ST_UPKEEP, None), (F_ST_FOOD, F_REFRESH)):
        cs = sorted(h for a, h in b.callers(st))
        e9 = sorted(h for a, k, h in b.rel_sites(st) if k == "jmp")
        check(cs == ([F_ONEVENT] if e9_host else [F_ONEVENT, F_REFRESH]) and e9 == ([e9_host] if e9_host else []),
              "读数站 FUN_%08x 的调用站宿主恰 OnEvent FUN_6f3a07d0 与四站刷新 FUN_6f3b9220%s" % (st, "（后者为 E9 尾跳）" if e9_host else ""))
    check([h for a, h in b.callers(F_REFRESH)] == [F_BROADCAST] and sorted(direct(F_BROADCAST) & set(range(0x6F383000, 0x6F3BF000))) == [F_REFRESH],
          "四站刷新 FUN_6f3b9220 的 E8 调用站宿主恰广播体 FUN_6f3b2860；广播体在资源条模块带 [0x6f383000,0x6f3bf000) 内的直接被调恰四站刷新")
    check(not b.rel_sites(F_COVER_ENTER) and not b.rel_sites(F_COVER_LEAVE) and not b.rel_sites(F_COVER_HL_SET) and not b.dword_refs(F_COVER_HL_SET),
          "资源盖进入／离开只经虚表槽 +0x5c／+0x60 进入（无 E8／E9）；盖 +0x70 写方 FUN_6f3b46f0 无 E8／E9／dword 引用（注册式调用未证）")


def sec_tables(b):
    say("")
    say("§6 跳转表与常量数据")
    for base, n, label, want in ((JT_ONEVENT, 7, "分发器 FUN_6f3a07d0 跳转表 0x6f3a0854", None),
                                 (JT_UPKEEP_FMT, 4, "文案 FUN_6f3bec10 跳转表 0x6f3beda4", {0: 0x6F3BECCA, 1: 0x6F3BECCA, 2: 0x6F3BECEC, 3: 0x6F3BED0E}),
                                 (JT_EMIT, 8, "发射站 FUN_6f24a5d0 跳转表 0x6f24a794", None),
                                 (JT_PREBUILD, 4, "四态预建 FUN_6f0be5a0 跳转表 0x6f0be83c", None)):
        vals = [b.u32(base + 4 * k) for k in range(n)]
        say("  %s：%s" % (label, " ".join("0x%08x" % v for v in vals)))
        ok = all(b.sec(v) == ".text" for v in vals) and (want is None or all(vals[k] == v for k, v in want.items()))
        check(ok, "%s：%d 项全为 .text 地址%s" % (label, n, "" if want is None else "；项 0／1 同指 0x6f3becca、项 2＝0x6f3becec、项 3＝0x6f3bed0e"))
        JT_EXP[base] = vals
    blob = b"".join(struct.pack("<I", v) for base in (JT_ONEVENT, JT_UPKEEP_FMT, JT_EMIT, JT_PREBUILD) for v in JT_EXP[base])
    check(hashlib.sha256(blob).hexdigest()[:16] == JT_SHA, "四张跳转表共 %d 项字节钉 sha256 前 16 位＝在档期望" % (7 + 4 + 8 + 4))
    tab = [b.i32(T_UPKEEP_DEF + 4 * k) for k in range(20)]
    food = [b.i32(T_FOOD_DEF + 4 * k) for k in range(2)]
    check(tab == [40, 70] + [10000] * 8 + [50, 80] + [10000] * 8 and food == [90, 100],
          "维护阈值缺省表 0x6f951e40＝[40,70,10000×8]‖[50,80,10000×8]；食物上限缺省 0x6f951e90＝[90,100]")
    strs = {0x6F964E34: "%u", 0x6F994000: "%u/%u", 0x6F972C44: " %d", 0x6F965C00: " ", 0x6F951B14: "Misc", 0x6F951F54: "FoodCeiling",
            0x6F951C24: ".w3g", 0x6F993F28: "ResourceBarGoldText", 0x6F993F3C: "ResourceBarLumberText", 0x6F993F54: "ResourceBarUpkeepText",
            0x6F993F6C: "ResourceBarSupplyText", 0x6F98F06C: "AllianceGold", 0x6F98F07C: "AllianceLumber"}
    bad = [va for va, s in strs.items() if b.cstr(va) != s]
    for va in (0x6F98F08C, 0x6F98F0A4):
        say("  0x%08x %r" % (va, b.cstr(va)))
    check(not bad, "%d 个串常量逐字节相同（%%u／%%u/%%u／\" %%d\"／\" \"／Misc／FoodCeiling／.w3g／四文本帧模板名／AllianceGold／AllianceLumber）%s" % (
        len(strs), "" if not bad else " 不符=%r" % bad))
    found = {}
    for a, t in b.lines(F_BUILD):
        for imm in re.findall(r"0x[0-9a-f]{8}", t):
            v = int(imm, 16)
            if 0x3C000000 <= v <= 0x3E800000 or v == 0xC0FFFF40 or v in (0x6F993F28, 0x6F993F3C, 0x6F993F54, 0x6F993F6C):
                found.setdefault(imm, t)
    say("  建帧体 FUN_6f397b60 内常量：%s" % "；".join("%s@`%s`" % (k, v) for k, v in sorted(found.items())))
    check("0x3c99999a" in found and "0x3d933333" in found and "0xc0ffff40" in found and "0x3c800000" in found
          and all("0x%08x" % v in found for v in (0x6F993F28, 0x6F993F3C, 0x6F993F54, 0x6F993F6C)),
          "建帧体含盖几何 0x3c99999a(=0.01875)／0x3d933333(=0.071875)、FPS／内存帧高 0x3c800000(=0.015625) 与色 0xc0ffff40、四文本帧模板名")
    say("  浮点值：0x3c99999a=%r 0x3d933333=%r 0x3c800000=%r" % (struct.unpack("<f", struct.pack("<I", 0x3C99999A))[0],
                                                          struct.unpack("<f", struct.pack("<I", 0x3D933333))[0],
                                                          struct.unpack("<f", struct.pack("<I", 0x3C800000))[0]))


JT_EXP = {}
JT_SHA = "c09c3b3282388147"


def sec_corpus():
    say("")
    say("§7 语料面：UI\\MiscData.txt（四 MPQ 按名）、war3mapMisc.txt（两图）、Scripts\\Common.j（War3Patch.mpq）——按名提取复用 probe_e0130_mpq_effective.Arch")
    sys.path.insert(0, HERE)
    from probe_e0130_mpq_effective import Arch
    rows = []
    for nm, want in (("War3Patch.mpq", (9954, "d097d3cbb4a03719")), ("War3xLocal.mpq", None), ("War3x.mpq", (9790, "1cea8de34b852f6d")),
                     ("war3.mpq", (7060, "cadf7bfe15269494"))):
        arch = Arch(nm, 0, os.path.join(GAME_DIR, nm))
        blob, err = arch.read_file(b"UI\\MiscData.txt")
        arch.close()
        if blob is None:
            rows.append((nm, None, err))
            say("  %s UI\\MiscData.txt：%s" % (nm, err))
            continue
        text = blob.decode("latin-1").replace("\r", "")
        secs = re.findall(r"(?m)^\[(\w+)\]", text)
        keys = set(re.findall(r"(?m)^(\w+)=", text))
        hit = sorted(keys & {"UpkeepUsage", "FoodCeiling", "TradingIncSmall", "TradingIncLarge"})
        sha = hashlib.sha256(blob).hexdigest()
        say("  %s UI\\MiscData.txt：%d 字节 sha256 %s；节 %d 个＝%s；UpkeepUsage／FoodCeiling／TradingInc* 键命中＝%s" % (
            nm, len(blob), sha, len(secs), ",".join(secs), hit or "无"))
        rows.append((nm, (len(blob), sha[:16], hit), None))
    check(rows[0][1] and rows[0][1][:2] == (9954, "d097d3cbb4a03719") and rows[1][1] is None and rows[2][1][:2] == (9790, "1cea8de34b852f6d")
          and rows[3][1][:2] == (7060, "cadf7bfe15269494") and all(r[1] is None or not r[1][2] for r in rows),
          "三 MPQ 的 UI\\MiscData.txt 均无 UpkeepUsage／FoodCeiling／TradingIncSmall／TradingIncLarge 键（War3xLocal.mpq 无该文件）⇒ 维护阈值／食物上限／交易增量不走 UI\\MiscData.txt")
    maps = ((os.path.join(ROOT, "testdata", "DotA v6.83d.w3x"), (1758, "75d1a959a5ca1469")),
            (os.path.join(GAME_DIR, "Maps", "2_20260811174946.w3x"), None))
    for path, want in maps:
        raw = open(path, "rb").read()
        off = raw.find(b"MPQ\x1a")
        tmp = tempfile.NamedTemporaryFile(delete=False, suffix=".mpq")
        tmp.write(raw[off:])
        tmp.close()
        arch = Arch("map", 0, tmp.name)
        blob, err = arch.read_file(b"war3mapMisc.txt")
        arch.close()
        try:
            os.unlink(tmp.name)
        except OSError:
            pass
        assert blob is not None, (path, err)
        text = blob.decode("latin-1").replace("\r", "")
        misc = text.split("[Misc]", 1)[1].split("\n[", 1)[0]
        kv = dict(line.split("=", 1) for line in misc.splitlines() if "=" in line and not line.startswith("//"))
        sha = hashlib.sha256(blob).hexdigest()
        say("  %s（MPQ 头 @0x%x）war3mapMisc.txt：%d 字节 sha256 %s；TradingIncSmall=%s TradingIncLarge=%s UpkeepUsage=%s FoodCeiling=%s" % (
            os.path.basename(path), off, len(blob), sha, kv.get("TradingIncSmall"), kv.get("TradingIncLarge"), kv.get("UpkeepUsage"), kv.get("FoodCeiling", "（无键）")))
        rows.append((os.path.basename(path), (len(blob), sha[:16], kv), None))
    check(rows[4][1][2].get("TradingIncSmall") == "0" and rows[4][1][2].get("TradingIncLarge") == "0"
          and rows[4][1][2].get("UpkeepUsage") == ",".join(["10000"] * 8) and rows[4][1][:2] == (1758, "75d1a959a5ca1469")
          and rows[5][1][2].get("TradingIncSmall") == "0" and rows[5][1][2].get("TradingIncLarge") == "0"
          and rows[5][1][2].get("UpkeepUsage") == ",".join(["10000"] * 8) and "FoodCeiling" not in rows[4][1][2] and "FoodCeiling" not in rows[5][1][2],
          "两图 war3mapMisc.txt [Misc]：TradingIncSmall=0、TradingIncLarge=0、UpkeepUsage=10000×8、无 FoodCeiling 键")
    arch = Arch("War3Patch.mpq", 0, os.path.join(GAME_DIR, "War3Patch.mpq"))
    cj, err = arch.read_file(b"Scripts\\Common.j")
    arch.close()
    assert cj is not None, err
    ps = dict(re.findall(r"constant playerstate (PLAYER_STATE_\w+)\s*=\s*ConvertPlayerState\((\d+)\)", cj.decode("latin-1")))
    say("  Scripts\\Common.j：%d 字节；PLAYER_STATE 常量 %d 个" % (len(cj), len(ps)))
    want = {"PLAYER_STATE_GAME_RESULT": "0", "PLAYER_STATE_RESOURCE_GOLD": "1", "PLAYER_STATE_RESOURCE_LUMBER": "2",
            "PLAYER_STATE_RESOURCE_FOOD_CAP": "4", "PLAYER_STATE_RESOURCE_FOOD_USED": "5", "PLAYER_STATE_FOOD_CAP_CEILING": "6",
            "PLAYER_STATE_ALLIED_VICTORY": "8", "PLAYER_STATE_OBSERVER": "11", "PLAYER_STATE_GOLD_UPKEEP_RATE": "13", "PLAYER_STATE_LUMBER_UPKEEP_RATE": "14"}
    bad = {k: (ps.get(k), v) for k, v in want.items() if ps.get(k) != v}
    check(not bad, "common.j PLAYER_STATE：GAME_RESULT=0、RESOURCE_GOLD=1、RESOURCE_LUMBER=2、FOOD_CAP=4、FOOD_USED=5、FOOD_CAP_CEILING=6、ALLIED_VICTORY=8、OBSERVER=11、GOLD_UPKEEP_RATE=13、LUMBER_UPKEEP_RATE=14"
                   "（格＝容器+0x40+idx×16 ⇒ +0x40／+0x50／+0x60／+0x80／+0x90／+0xa0／+0xc0／+0xf0／+0x110／+0x120）%s" % ("" if not bad else " 不符=%r" % bad))


# ═══════════════════ 主流程 ═══════════════════
def main(argv):
    b = Bin(GAME)
    if "--gen" in argv:
        for ent in WHOLE:
            n, h = b.whole(ent)
            print("    0x%08X: (%d, %r)," % (ent, n, h))
        print("MID_EXP = {%#x: %r}" % (ACC_CLEAR, hashlib.sha256(b.read(ACC_CLEAR, WHOLE_MID[ACC_CLEAR][1] - ACC_CLEAR)).hexdigest()[:16]))
        return 0
    say("E-0333 对局 HUD·资源条链＋四态背板联动 字节面探针 v1（HUD-EV，2026-12-05）")
    say("对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll；通道：capstone %s 线性解码＋E8／E9 rel32 与全镜像 dword 字节扫描；零 REA job、零 War3.exe 启动" % capstone.__version__)
    sec_identity(b)
    sec_vtables(b)
    sec_whole(b)
    sec_cites(b)
    sec_census(b)
    sec_negative(b)
    sec_tables(b)
    sec_corpus()
    say("")
    say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))
    text = "\n".join(OUT) + "\n"
    if "--check" in argv:
        old = open(SUMMARY, "rb").read() if os.path.exists(SUMMARY) else b""
        ok = old == text.encode("utf-8")
        print("CHECK %s evidence/summaries/e0333-hudres-static.txt" % ("OK" if ok else "MISMATCH"))
        return 0 if ok else 1
    sys.stdout.write(text)
    if "--write" in argv:
        if COUNT[1]:
            print("REFUSE：%d 条 FAIL，不写摘要" % COUNT[1])
            return 1
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE evidence/summaries/e0333-hudres-static.txt sha256=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 1 if COUNT[1] else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
