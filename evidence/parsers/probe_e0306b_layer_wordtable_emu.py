#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe v1  2026-12-01  E-0306 增补·三层装载的词表来源与序列请求语义：零桥字节面＋unicorn 真实字节执行

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝基准 e04d1716…09d0c3a）与同目录 Storm.dll
（sha256 f8f519cf…0e63eb，逐跑断言）。只读盘面、零 REA job、零 War3.exe 启动／attach、零 crates\\ 触碰。

两通道：
  字节面（capstone 自函数入口线性解码＋E8／E9／dword 全 .text 扫描＋直接调用闭包）——指令、调用站、函数指针引用、静态先后序；
  执行面（uc_emu32.py）——Game.dll 真实函数体在合成对象上执行；名表所用的 Storm 导出（#590 哈希／#504 分词／#507 复制／#509 比较）
  不用替身：把 Storm.dll 按其首选基址 0x15000000 一并映射，Game.dll 导入槽直接改指 Storm 真本体。手写件只有三类并在正文列出：
  CRT `_strnicmp`（Storm #509 的导入；ASCII 大小写不敏感比较）、Storm 分配器 #401（合成堆 bump 分配）、与结论无关的外围体记录桩。

用法: python -I probe_e0306b_layer_wordtable_emu.py <安装根目录> <输出摘要.txt>
  安装根目录＝含 Game.dll／Storm.dll／四个 MPQ 的目录；语料缺席时语料节按「缺席」登记。断言不全过 ⇒ 退出码 1 且不写摘要。
依赖: capstone（本机 5.0.7）、unicorn 2.1.4（<仓库>/.local/pylib）、probe_e0042_uidref.Mpq、probe_e0295_menu_node_flags.chunks。
"""
import hashlib
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from uc_emu32 import EmuError, Machine, xr, unicorn  # noqa: E402

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
# 引擎初始化与装载回调指针
P_LOADCB = 0x6FB662EC                                  # 内容装载回调函数指针（槽 58 体内 call [此]）
F_INSTALL, F_SUBINIT, F_ENGINE_INIT, F_GAME_MAIN = 0x6F09C6E0, 0x6F09A430, 0x6F0280E0, 0x6F0297D0
F_ENTER_MM = 0x6F029710                                # SetScreen(2=MainMenuFrame, 0)
F_SETSCREEN, F_GLUE_GET, F_GLUE_CTOR, F_LOADER = 0x6F2E6520, 0x6F2C0920, 0x6F2A78C0, 0x6F2C2D10
G_GLUE = 0x6FBE5384
# 槽 58／装载终化／壳／胶合词表／名表
F_SLOT58, F_FINALIZE, F_SHELL, F_GLUE_TABLE, F_GLUE_REG = 0x6F0A38C0, 0x6F186A90, 0x6F33DF20, 0x6F33E5E0, 0x6F335320
F_TBL_NEW, F_TBL_EMPTYQ, F_TBL_REG, F_TBL_FIND, F_TBL_TOKEN = 0x6F18E390, 0x6F18E400, 0x6F18E490, 0x6F18E000, 0x6F18E410
F_MEDIA_CTOR, F_MEDIA_NEW = 0x6F1A16D0, 0x6F1A2E60
G_GLUE_TABLE = 0x6FBE5D84
DELIMS_VA = 0x6F95A550
# 序列栈／请求／选序／初始化／换队
F_REQ, F_MATCH, F_SEL, F_INIT, F_ENDED = 0x6F186590, 0x6F182CE0, 0x6F1A2F40, 0x6F183A30, 0x6F183970
F_CORE, F_CORE1, F_CONT_CB, F_SETCB = 0x6F2E9660, 0x6F2E9640, 0x6F2AEBE0, 0x6F186520
F_MM_HELPER, F_MM_VIRT, F_CONTENT = 0x6F2E3A50, 0x6F2D7C70, 0x6F0A3300
VT_SPRITE, VT_UBER, VT_SCREEN = 0x6F95A8A4, 0x6F9647BC, 0x6F95D2E4
F_SPRITE_CTOR, F_SCREEN_CTOR, F_UBER_CTOR, F_UBER_ALLOC = 0x6F0A2C20, 0x6F0C9BF0, 0x6F180800, 0x6F1850D0
F_DRAW, F_DRAW_TRAMP = 0x6F182300, 0x6F184F00
THUNK = {590: 0x6F120694, 504: 0x6F12068E, 507: 0x6F120688}   # Game.dll 内 Storm 导入转跳
INIT = (0x6F002E00, 0x6F002DE0, 0x6F002F70, 0x6F002CA0, 0x6F002F30)   # CRT 静态初始化（M5 先例）
CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
MODELS = [
    ("TopLeftPanel-Expansion", r"UI\Glues\SpriteLayers\Expansion\TopLeftPanel-Expansion.mdx"),
    ("TopRightPanel-Expansion", r"UI\Glues\SpriteLayers\Expansion\TopRightPanel-Expansion.mdx"),
    ("MainMenu3d", r"UI\Glues\MainMenu\MainMenu3d\MainMenu3d.mdx"),
    ("MainMenu3D_exp", r"UI\Glues\MainMenu\MainMenu3D_exp\MainMenu3D_exp.mdx"),
]
GLUE_WORDS = ["birth", "death", "stand", "morph", "alternate", "found", "mainmenu", "singleplayer", "singleplayerskirmish",
              "campaign", "multiplayer", "multiplayerpregamechat", "viewreplay", "battlenetchatroom", "battlenetcustom",
              "battlenetcustomcreate", "battlenetwelcome", "battlenetamm", "battlenetadvancedoptions", "battlenetchannel",
              "battlenetprofile", "battlenetteamchat", "battlenetuserlist", "options", "realmselection", "maincancelpanel"]

OUT = []
COUNT = [0, 0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


def f32(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def bits_f(b):
    return struct.unpack("<f", struct.pack("<I", b & 0xFFFFFFFF))[0]


def close(a, b, tol=2e-6):
    return abs(a - b) <= tol


def sgn32(v):
    """dword 按有符号 32 位解释。"""
    return v - (1 << 32) if v & 0x80000000 else v


class Bin:
    """PE 只读工具：节表、线性反汇编（入口到 ret 后的 int3／序言）、E8／E9 调用站、dword 引用、导出表、RTTI。"""

    def __init__(self, path):
        self.data = d = open(path, "rb").read()
        self.sha = hashlib.sha256(d).hexdigest()
        e = struct.unpack_from("<I", d, 0x3C)[0]
        nsec = struct.unpack_from("<H", d, e + 6)[0]
        optsz = struct.unpack_from("<H", d, e + 20)[0]
        opt = e + 24
        self.base = struct.unpack_from("<I", d, opt + 28)[0]
        self.size_of_image = struct.unpack_from("<I", d, opt + 56)[0]
        self.exp_rva = struct.unpack_from("<I", d, opt + 96)[0]
        self.imp_rva = struct.unpack_from("<I", d, opt + 104)[0]
        tbl = opt + optsz
        self.secs = []
        for i in range(nsec):
            s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
            self.secs.append((s[0:8].rstrip(b"\0").decode("ascii", "replace"),) + struct.unpack_from("<IIII", s, 8))
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self._func = {}
        self._edges = {}
        t = [s for s in self.secs if s[0] == ".text"][0]
        self.t_lo, self.t_hi = self.base + t[2], self.base + t[2] + t[3]     # 节元组＝(名, 虚长, 虚址, 原始长, 原始偏移)
        self.text = d[t[4]:t[4] + t[3]]

    def off(self, va):
        r = va - self.base
        for name, vsz, sva, rsz, roff in self.secs:
            if sva <= r < sva + rsz:
                return roff + r - sva
        raise ValueError("VA 0x%08x 不在任何节的原始数据内" % va)

    def rva2off(self, rva):
        for name, vsz, sva, rsz, roff in self.secs:
            if sva <= rva < sva + max(vsz, rsz):
                return roff + (rva - sva)
        return None

    def off2va(self, off):
        for name, vsz, sva, rsz, roff in self.secs:
            if roff <= off < roff + rsz:
                return self.base + sva + off - roff
        return None

    def bytes(self, va, n):
        o = self.off(va)
        return self.data[o:o + n]

    def word(self, va):
        return struct.unpack("<I", self.bytes(va, 4))[0]

    def fword(self, va):
        return struct.unpack("<f", self.bytes(va, 4))[0]

    def cstr(self, va, limit=96):
        o = self.off(va)
        return self.data[o:o + limit].split(b"\0", 1)[0].decode("latin-1")

    def func(self, entry, cap=0x4000, stop_at_ret=True):
        """入口线性解码；stop_at_ret＝在 ret 后紧跟 int3／序言处停（默认）；返回 [(地址, 长度, 文本)]。"""
        key = (entry, stop_at_ret, cap if not stop_at_ret else 0)
        if key not in self._func:
            code = self.bytes(entry, cap)
            out = []
            for ins in self.md.disasm(code, entry):
                out.append((ins.address, ins.size, ("%s %s" % (ins.mnemonic, ins.op_str)).strip()))
                if stop_at_ret and ins.mnemonic.startswith("ret"):
                    nxt = code[ins.address - entry + ins.size:ins.address - entry + ins.size + 3]
                    if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                        break
            self._func[key] = out
        return self._func[key]

    def span(self, start, end):
        """[start, end) 的线性解码（不在 ret 停；用于跨早退支的站点回溯）。"""
        return self.func(start, cap=max(end - start + 16, 16), stop_at_ret=False)[:max(0, (end - start) // 1)]

    def edges(self, entry):
        """直接调用边：call（任意目标）＋ jmp（仅目标落在本函数体之外的尾跳）。"""
        if entry not in self._edges:
            body = self.func(entry)
            end = body[-1][0] + body[-1][1] if body else entry
            out = []
            for a, n, t in body:
                p = t.split(" ", 1)
                if len(p) == 2 and p[0] in ("call", "jmp") and p[1].startswith("0x"):
                    tg = int(p[1], 16)
                    if p[0] == "call" or not (entry <= tg < end):
                        out.append((tg, a, p[0]))
            self._edges[entry] = out
        return self._edges[entry]

    def callers(self, target):
        """全 .text 的 E8／E9 rel32 字节型站点：[(站点, 形)]。"""
        out, k, t, b = [], 0, self.text, self.t_lo
        while True:
            k = t.find(b"\xe8", k)
            if k < 0 or k + 5 > len(t):
                break
            if b + k + 5 + struct.unpack_from("<i", t, k + 1)[0] == target:
                out.append((b + k, "call"))
            k += 1
        k = 0
        while True:
            k = t.find(b"\xe9", k)
            if k < 0 or k + 5 > len(t):
                break
            if b + k + 5 + struct.unpack_from("<i", t, k + 1)[0] == target:
                out.append((b + k, "jmp"))
            k += 1
        return sorted(out)

    def ptrs(self, target):
        """全镜像 dword 字节型出现：[(VA, 节)]。"""
        out, d, k, needle = [], self.data, 0, struct.pack("<I", target)
        while True:
            k = d.find(needle, k)
            if k < 0:
                break
            for name, vsz, sva, rsz, roff in self.secs:
                if roff <= k < roff + rsz:
                    out.append((self.base + sva + k - roff, name))
                    break
            else:
                out.append((None, None))
            k += 1
        return out

    def exports(self):
        o = self.rva2off(self.exp_rva)
        nfun, nnam = struct.unpack_from("<II", self.data, o + 20)
        nbase = struct.unpack_from("<I", self.data, o + 16)[0]
        afun, anam, aord = struct.unpack_from("<III", self.data, o + 28)
        fo, no, oo = self.rva2off(afun), self.rva2off(anam), self.rva2off(aord)
        byord, names = {}, {}
        for i in range(nfun):
            rva = struct.unpack_from("<I", self.data, fo + 4 * i)[0]
            if rva:
                byord[nbase + i] = self.base + rva
        for i in range(nnam):
            nr = struct.unpack_from("<I", self.data, no + 4 * i)[0]
            oi = struct.unpack_from("<H", self.data, oo + 2 * i)[0]
            so = self.rva2off(nr)
            names[nbase + oi] = self.data[so:self.data.index(b"\0", so)].decode("latin-1")
        return byord, names

    def imports(self):
        """{(dll, 名): IAT 槽 VA}（名＝序号 "#n" 或函数名）。"""
        out, p = {}, self.rva2off(self.imp_rva)
        while True:
            oft, _ts, _fc, name_rva, ft = struct.unpack_from("<IIIII", self.data, p)
            if not (oft or name_rva or ft):
                break
            so = self.rva2off(name_rva)
            dll = self.data[so:self.data.index(b"\0", so)].decode("latin-1")
            j = 0
            while True:
                v = struct.unpack_from("<I", self.data, self.rva2off((oft or ft) + 4 * j))[0]
                if v == 0:
                    break
                out[(dll, "#%d" % (v & 0xFFFF) if v & 0x80000000 else self.cstr(self.base + v + 2))] = self.base + ft + 4 * j
                j += 1
            p += 20
        return out

    def rtti(self, vt):
        return self.cstr(self.word(self.word(vt - 4) + 0xC) + 8)


def pins(b, entry, table, title):
    """逐指令断言：自真实入口线性解码，指令地址须恰为解码落点且文本一致。"""
    got = {a: t for a, _n, t in b.func(entry)}
    bad = ["0x%08x 期望 %r 实得 %r" % (a, t, got.get(a)) for a, t in sorted(table.items()) if got.get(a) != t]
    return check(not bad, "%s：%d 条逐指令断言（入口 0x%08x）%s" % (title, len(table), entry, "" if not bad else "——不符：" + "；".join(bad[:10])))


def closure(b, seeds, maxdepth):
    """多源直接调用闭包（边＝call＋体外尾跳）：返回 {体: 深度} 与父指针。"""
    seen, parent, frontier = {}, {}, []
    for tg, site in seeds:
        if b.t_lo <= tg < b.t_hi and tg not in seen:
            seen[tg], parent[tg], frontier = 0, (None, site), frontier + [tg]
    d = 0
    while frontier and d < maxdepth:
        nxt = []
        for f in frontier:
            for tg, site, _kind in b.edges(f):
                if b.t_lo <= tg < b.t_hi and tg not in seen:
                    seen[tg], parent[tg] = seen[f] + 1, (f, site)
                    nxt.append(tg)
        frontier, d = nxt, d + 1
    return seen, parent


def path_of(seen, parent, probe):
    if probe not in seen:
        return "不在闭包内"
    chain, cur = [], probe
    while parent[cur][0] is not None:
        f, site = parent[cur]
        chain.append("0x%08x --call@0x%08x-->" % (f, site))
        cur = f
    return "深度 %d：%s 0x%08x" % (seen[probe], " ".join(chain), probe)


GDT_ENTRY = lambda base, access: struct.pack("<Q", 0xFFFF | ((base & 0xFFFF) << 16) | (((base >> 16) & 0xFF) << 32)
                                             | (access << 40) | (0xF << 48) | (0x4 << 52) | (((base >> 24) & 0xFF) << 56))


def crt_memset(mm, ab):
    """CRT memset(dst, val, n)：cdecl（调用方清栈）。"""
    dst, val, n = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8)
    mm.w(dst, bytes([val & 0xFF]) * n)
    return 0, dst


NESTED_REGS = ("EAX", "EBX", "ECX", "EDX", "ESI", "EDI", "EBP", "ESP", "EFLAGS")
ALT_STACK_LO, ALT_STACK_SIZE = 0x00200000, 0x00100000   # 嵌套调用专用栈区（主栈 0x00100000..0x00200000 之外）


def nested_call(mm, entry, args):
    """钩子内嵌套调用：另开栈区（不冲外层栈帧）、保存并在调后恢复通用寄存器／标志／XMM／MXCSR；返回 eax。"""
    import uc_emu32
    mu = mm.mu
    if not hasattr(mm, "_alt_stack_ready"):
        mu.mem_map(ALT_STACK_LO, ALT_STACK_SIZE)
        mm._alt_stack_ready = True
    saved = {k: mu.reg_read(getattr(xr, "UC_X86_REG_" + k)) for k in NESTED_REGS}
    xmm = [mu.reg_read(getattr(xr, "UC_X86_REG_XMM%d" % i)) for i in range(8)]
    mxcsr = mu.reg_read(xr.UC_X86_REG_MXCSR)
    outer_top = uc_emu32.STACK_TOP
    uc_emu32.STACK_TOP = ALT_STACK_LO + ALT_STACK_SIZE
    try:
        eax, _esp = mm.call(entry, args=args)
    finally:
        uc_emu32.STACK_TOP = outer_top
    for k, v in saved.items():
        mu.reg_write(getattr(xr, "UC_X86_REG_" + k), v)
    for i, v in enumerate(xmm):
        mu.reg_write(getattr(xr, "UC_X86_REG_XMM%d" % i), v)
    mu.reg_write(xr.UC_X86_REG_MXCSR, mxcsr)
    return eax


def crt_qsort(mm, ab):
    """CRT qsort(base, n, size, cmp)：cdecl。比较器用被调方给的真实函数体逐对执行（嵌套调用，寄存器保存恢复），
    元素放在合成暂存区上比较（比较器只应读元素自身）；同序者保原序（稳定）。"""
    import functools
    base, n, size, cmp = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8), mm.r32(ab + 0xC)
    if n <= 1:
        return 0, 0
    scratch = mm.alloc(n * size)
    mm.w(scratch, mm.r(base, n * size))
    idx = list(range(n))
    calls = [0]

    def compare(i, j):
        calls[0] += 1
        v = sgn32(nested_call(mm, cmp, (scratch + i * size, scratch + j * size)))
        return -1 if v < 0 else (1 if v > 0 else 0)
    idx.sort(key=functools.cmp_to_key(compare))
    for k, i in enumerate(idx):
        mm.w(base + k * size, mm.r(scratch + i * size, size))
    mm.qsort_log.append((hex(base), n, size, hex(cmp), calls[0]))
    return 0, 0


class Rig:
    """x86-32 执行台：Game.dll 按首选基址映射＋FS/GDT（SEH 序言）＋Storm.dll 真本体并入
    （内存系统按 War3.exe 启动器的调用形建立；引擎分配器 #401／#403／#405 与名表所用的 #590／#504／#507／#509 都走 Storm 真体）。"""

    def __init__(self, game_path, storm_path):
        self.m = m = Machine(game_path)
        mu = m.mu
        mu.mem_map(0x50000, 0x1000)
        m.w32(0x50000, 0xFFFFFFFF)
        gdt = 0x3000
        mu.mem_map(gdt, 0x1000)
        mu.reg_write(xr.UC_X86_REG_GDTR, (0, gdt, 0x1000, 0))
        m.w(gdt + 8, GDT_ENTRY(0, 0x9B))
        m.w(gdt + 16, GDT_ENTRY(0, 0x93))
        m.w(gdt + 24, GDT_ENTRY(0x50000, 0x93))
        mu.reg_write(xr.UC_X86_REG_CS, 0x08)
        for r in (xr.UC_X86_REG_DS, xr.UC_X86_REG_SS, xr.UC_X86_REG_ES, xr.UC_X86_REG_GS):
            mu.reg_write(r, 0x10)
        mu.reg_write(xr.UC_X86_REG_FS, 0x18)
        self.gbin = Bin(game_path)
        self.gimp = self.gbin.imports()
        memset_slot = self.gbin.word(0x6F7716BA + 2)
        assert self.gbin.bytes(0x6F7716BA, 2) == b"\xff\x25"
        memset_keys = [k for k, v in self.gimp.items() if v == memset_slot]
        assert memset_keys == [("MSVCR120.dll", "memset")], memset_keys
        m.set_import(memset_keys[0], crt_memset)
        m.set_import(("MSVCR120.dll", "qsort"), crt_qsort)
        m.qsort_log = []
        m.install_msvcr_math()
        m.set_import(("MSVCR120.dll", "_except1"), lambda mm, ab: (0, 0))
        m.add_func_hook(0x6F77121F, lambda mm, ab: (0, 0))
        # ---- Storm.dll 真本体 ----
        self.sbin = sb = Bin(storm_path)
        # 执行台固定区：栈 0x00100000..、合成堆 0x10000000..0x14000000、导入桩 0x20000000..；Storm.dll 首选基址须整幅落在堆顶与导入桩区之间
        assert 0x14000000 <= sb.base and sb.base + sb.size_of_image <= 0x20000000, "Storm.dll 首选基址与执行台各区重叠"
        mu.mem_map(sb.base, (sb.size_of_image + 0xFFF) & ~0xFFF)
        mu.mem_write(sb.base, sb.data[:sb.secs[0][3]])
        for name, vsz, sva, rsz, roff in sb.secs:
            if rsz:
                mu.mem_write(sb.base + sva, sb.data[roff:roff + rsz])
        self.sord, self.snames = sb.exports()
        self.simp = sb.imports()
        self.sys_log = []            # Storm 分配器真本体触发的系统导入（按键计数）
        self.virt_top = 0x40000000   # VirtualAlloc 的合成区
        self.sys_counts = {}
        # Storm.dll 自己的导入：全部装分发桩（文件镜像里这些槽未解析）。
        for key, slot in self.simp.items():
            a = m.alloc(16)
            m.w(a, b"\xc3")
            m.add_func_hook(a, self._storm_import(key))
            m.w32(slot, a)
        # Storm 日志体与错误码体（不涉结论）：日志 0x1501c790（ret 0x18）挂空；0x1501d770＝SetLastError(code) 包装（实参 1）。
        m.add_func_hook(0x1501C790, lambda mm, ab: (6, 0))
        m.add_func_hook(0x1501D770, lambda mm, ab: (1, 0))
        # Storm 配置读取体 0x15036570（实参 4，ret 0x10）：三项 [Internal] 配置（Debug Memory／Protect Memory／Realloc Shuffle）
        # 按缺席处理（返回 0 ⇒ 三旗保持 0；本机安装目录无 Storm.ini 时原版同此）。
        m.add_func_hook(0x15036570, lambda mm, ab: (4, 0))
        self.bound = []
        # Storm 内存系统静态初始化体 0x1502c820（真实体）：建 0x100 张堆表的临界区、读三项配置、置 [0x15056f7c]=1
        m.call(0x1502C820)
        assert m.r32(0x15056F7C) == 1, "Storm 内存系统未建立（[0x15056f7c]≠1）"
        self.opt_shuffles = (m.r32(0x15056F74), m.r32(0x15056F78), m.r32(0x1505536C))
        # 原版启动器的调用形：War3.exe 0x00414e9b＝Storm#399(2, &{0, 回调, 上下文}) ⇒ 选择器 2 → 0x1502b090 建缺省堆实例。
        # War3.exe 的回调 0x00414e20 属启动器（统计回调），本台以记录桩代行（调用站 0x1502b1c1：两实参、无调用方清栈 ⇒ 回调自清 8）。
        self.launcher_calls = []
        self.launcher_cb = self.stub(lambda mm, ab: (self.launcher_calls.append((mm.r32(ab), mm.r32(ab + 4))), 2, 0)[1:])
        eax, _ = m.call(self.sord[399], args=(2, 0, self.launcher_cb, 0x00414E80))
        self.launcher_399 = eax
        for o, thunk in THUNK.items():
            self.bind(thunk, o)
        self.bind(self.thunk_for(("Storm.dll", "#509")), 509)
        # 引擎分配器转跳改指 Storm 真本体（#401 分配／#403 释放／#405 重分配）；此前装的 Python 替身此后不再被走到。
        for o, thunk in ((401, 0x6F120628), (403, 0x6F1205CE), (405, 0x6F12062E)):
            self.bind(thunk, o)
        self.storm_ready_sys = dict(self.sys_counts)
        for ent in INIT:
            m.call(ent)

    def _mapped(self, addr):
        try:
            self.m.mu.mem_read(addr, 1)
            return True
        except unicorn.UcError:
            return False

    @staticmethod
    def _rd_str(mm, p):
        out = b""
        while True:
            c = mm.r(p + len(out), 1)
            if c == b"\0":
                return out
            out += c

    def _storm_import(self, key):
        """Storm.dll 导入分发桩。系统导入（KERNEL32）：VirtualAlloc→合成区映射、临界区→空操作；CRT 内存／串函数给实现；
        其余命中即停机报键名（不计入结论面）。stdcall 的 argc 按被调体实参个数；cdecl（CRT）取 0。"""
        def fn(mm, ab):
            self.sys_counts[key] = self.sys_counts.get(key, 0) + 1
            dll, nm = key
            if dll == "KERNEL32.dll" and nm == "VirtualAlloc":
                lp, size = mm.r32(ab), mm.r32(ab + 4)
                if lp:
                    if not self._mapped(lp):
                        mm.mu.mem_map(lp, (max(size, 1) + 0xFFF) & ~0xFFF)
                    return 4, lp
                if not size:
                    return 4, 0
                p = self.virt_top
                mm.mu.mem_map(p, (size + 0xFFFF) & ~0xFFFF)
                self.virt_top += (size + 0xFFFF) & ~0xFFFF
                return 4, p
            if dll == "KERNEL32.dll" and nm in ("VirtualFree", "VirtualLock", "VirtualUnlock", "VirtualProtect"):
                return {"VirtualFree": 3, "VirtualLock": 2, "VirtualUnlock": 2, "VirtualProtect": 4}[nm], 1
            if dll == "KERNEL32.dll" and nm == "VirtualQuery":
                return 3, 0
            if dll == "KERNEL32.dll" and "CriticalSection" in nm:
                return 1, 0
            if dll == "KERNEL32.dll" and nm == "GetProcessHeap":
                return 0, 0x1BADB002
            if dll == "KERNEL32.dll" and nm == "HeapAlloc":
                return 3, mm.alloc(max(mm.r32(ab + 8), 1))
            if dll == "KERNEL32.dll" and nm == "HeapFree":
                return 3, 1
            if dll == "KERNEL32.dll" and nm in ("GetLastError", "SetLastError"):
                return 0, 0
            if dll == "KERNEL32.dll" and nm in ("QueryPerformanceCounter", "GetSystemTimeAsFileTime"):
                mm.w32(mm.r32(ab), 0x12345678, 0)
                return 1, 1
            if dll == "KERNEL32.dll" and nm == "OutputDebugStringA":
                return 1, 0
            if dll == "MSVCR120.dll" and nm in ("malloc", "_malloc_crt"):
                return 0, mm.alloc(max(mm.r32(ab), 1))
            if dll == "MSVCR120.dll" and nm in ("calloc", "_calloc_crt"):
                return 0, mm.alloc(max(mm.r32(ab) * mm.r32(ab + 4), 1))
            if dll == "MSVCR120.dll" and nm == "free":
                return 0, 0
            if dll == "MSVCR120.dll" and nm in ("memcpy", "memmove"):
                dst, src, n = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8)
                mm.w(dst, mm.r(src, n) if n else b"")
                return 0, dst
            if key == ("MSVCR120.dll", "memset"):
                dst, val, n = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8)
                mm.w(dst, bytes([val & 0xFF]) * n)
                return 0, dst
            if key == ("MSVCR120.dll", "_strnicmp"):
                a, b_, n = self._rd_str(mm, mm.r32(ab)), self._rd_str(mm, mm.r32(ab + 4)), mm.r32(ab + 8)
                for i in range(n):
                    x = a[i] if i < len(a) else 0
                    y = b_[i] if i < len(b_) else 0
                    x = x - 32 if 0x61 <= x <= 0x7A else x
                    y = y - 32 if 0x61 <= y <= 0x7A else y
                    if x != y:
                        return 0, 0xFFFFFFFF if x < y else 1
                    if x == 0:
                        return 0, 0
                return 0, 0
            raise EmuError("Storm.dll 导入未建模 %s!%s" % key)
        return fn

    def bind(self, thunk, ordinal):
        """把 Game.dll 导入转跳 thunk 所指的 IAT 槽改指 Storm 真本体；返回 (转跳 VA, IAT 槽, Storm 体 VA)。"""
        m = self.m
        assert m.r(thunk, 2) == b"\xff\x25", "0x%08x 不是导入转跳" % thunk
        slot = m.r32(thunk + 2)
        assert self.gimp[("Storm.dll", "#%d" % ordinal)] == slot, "转跳 0x%08x 的槽不是 Storm#%d" % (thunk, ordinal)
        m.w32(slot, self.sord[ordinal])
        self.bound.append((thunk, ordinal, slot, self.sord[ordinal]))
        return thunk, slot, self.sord[ordinal]

    def thunk_for(self, key):
        """Game.dll 内指向导入 key 的转跳 VA（全 .text 扫 ff 25 <槽>）。"""
        slot = self.gimp[key]
        needle, t, k = b"\xff\x25" + struct.pack("<I", slot), self.gbin.text, 0
        k = t.find(needle)
        assert k >= 0 and t.find(needle, k + 1) < 0, "导入 %s 的转跳站数≠1" % (key,)
        return self.gbin.t_lo + k

    def regs(self):
        return self.m.mu.reg_read(xr.UC_X86_REG_ECX), self.m.mu.reg_read(xr.UC_X86_REG_EDX)

    def recorder(self, log, argc=0, floats=0, ret=0):
        """记录桩：把 (ecx, edx, 栈参) 记进 log；返回 (argc, ret)。"""
        def fn(mm, ab):
            ecx, edx = self.regs()
            log.append((ecx, edx, [mm.rf(ab + 4 * i) if i < floats else mm.r32(ab + 4 * i) for i in range(argc)]))
            return argc, ret() if callable(ret) else ret
        return fn

    def stub(self, fn):
        a = self.m.alloc(16)
        self.m.mu.mem_write(a, b"\xc3")
        self.m.add_func_hook(a, fn)
        return a

    def rehook(self, addr, fn):
        """替换已挂函数钩子的实现；未挂过则新装（uc_emu32 的句柄按 dict 分派，改表即生效）。"""
        if addr in self.m.func_hooks:
            self.m.func_hooks[addr] = fn
        else:
            self.m.add_func_hook(addr, fn)


def cstr(m, va):
    out = b""
    while True:
        c = m.r(va + len(out), 1)
        if c == b"\0":
            return out
        out += c


def put(m, data):
    p = m.alloc(len(data) + 1)
    m.w(p, data + b"\0")
    return p


def x87_pop_f32(m):
    """弹出 x87 栈顶（ST0）为 float32：真实指令 fstp dword [out]; ret（x87 栈跨 Machine.call 保留；Machine.call 不动 x87）。"""
    if not hasattr(m, "_fstp_blob"):
        out = m.alloc(4)
        blob = m.alloc(16)
        m.w(blob, b"\xd9\x1d" + struct.pack("<I", out) + b"\xc3")
        m._fstp_blob, m._fstp_out = blob, out
    m.call(m._fstp_blob)
    return struct.unpack("<f", m.r(m._fstp_out, 4))[0]


# ═══════════════════════════ 字节面 ═══════════════════════════

F_HOST, F_SHIM, F_TBL_RESIZE, F_TBL_GROW, F_ARRAY_RESIZE = 0x6F027FB0, 0x6F0BF350, 0x6F18E0B0, 0x6F18D7E0, 0x6F18E270
S_REALLOC_CORE, S_GROW_INPLACE, S_MEM_INIT, S_CFG_READ = 0x1502B560, 0x1502AE30, 0x1502C820, 0x15036570
G_STORM_READY, G_OPT_PROTECT, G_OPT_SHUFFLE = 0x15056F7C, 0x15056F74, 0x15056F78


def branch_targets(b, entry):
    """函数体内全部条件／无条件转移指令的目标（站, 目标, 助记符）。"""
    out = []
    for a, n, t in b.func(entry):
        p = t.split(" ", 1)
        if len(p) == 2 and (p[0] == "jmp" or p[0].startswith("j")) and p[1].startswith("0x"):
            out.append((a, int(p[1], 16), p[0]))
    return out


def sec_identity(root, b, s, w):
    say("A. 目标身份")
    ok = check(b.sha == GAME_SHA, "A Game.dll sha256=%s…（基准）" % b.sha[:16])
    ok &= check(s.sha == STORM_SHA, "A Storm.dll sha256=%s…（本窗首次纳入执行面：内存系统与名表原语走其真本体）" % s.sha[:16])
    ok &= check(w.sha == "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2", "A War3.exe sha256=%s…（启动器；只读其调用形）" % w.sha[:16])
    return ok


def sec_static(b, s, w):
    say("")
    say("B. 字节面：装载回调指针的写方／调用站／静态先后序；槽 58 与壳；Storm 侧重分配规则")
    # ---- B1 指针本体 ----
    refs = b.ptrs(P_LOADCB)
    check(b.word(P_LOADCB) == F_FINALIZE, "B1 文件镜像 [0x6fb662ec]＝0x%08x（FUN_6f186a90；初始化前的初值，M5 探针第 1425 行所读）" % b.word(P_LOADCB))
    check(sorted(v for v, _ in refs) == [0x6F09C6EB, 0x6F0A32F1, 0x6F0A38EE, 0x6F0BF380] and all(sec == ".text" for _, sec in refs),
          "B1 [0x6fb662ec] 全镜像 dword 引用恰 4 处、全在 .text：0x6f09c6eb（写）／0x6f0a32f1（取值体）／0x6f0a38ee（槽 58 调用站）／0x6f0bf380（内容刷新垫片调用站）；.data／.rdata 零引用")
    pins(b, F_INSTALL, {0x6F09C6E0: "test ecx, ecx", 0x6F09C6E2: "mov eax, 0x6f186a90", 0x6F09C6E7: "cmovne eax, ecx",
                        0x6F09C6EA: "mov dword ptr [0x6fb662ec], eax", 0x6F09C6EF: "ret"}, "B1 安装体 FUN_6f09c6e0（唯一写方：ecx≠0⇒指针=ecx，否则缺省 FUN_6f186a90）")
    pins(b, 0x6F0A32F0, {0x6F0A32F0: "mov eax, dword ptr [0x6fb662ec]", 0x6F0A32F5: "ret"}, "B1 取值体 0x6f0a32f0（只读）")
    pins(b, F_SHIM, {0x6F0BF37E: "mov edi, dword ptr [0x6fb662ec]", 0x6F0BF396: "call edi"}, "B1 内容刷新垫片 FUN_6f0bf350：取同一指针入 edi 后 call edi（E-0297 所记第三站；刷新路不在本窗范围）")
    # ---- B2 写方的调用站与静态序 ----
    check(b.callers(F_INSTALL) == [(0x6F028418, "call"), (0x6F09A45E, "jmp")] and b.ptrs(F_INSTALL) == [],
          "B2 安装体的调用站恰二：E8 0x6f028418∈引擎初始化体 FUN_6f0280e0；E9 尾跳 0x6f09a45e∈子初始化 FUN_6f09a430；零函数指针引用")
    check(b.callers(F_SUBINIT) == [(0x6F02840E, "call")] and b.ptrs(F_SUBINIT) == [], "B2 子初始化 FUN_6f09a430 的调用站恰一：0x6f02840e∈同一引擎初始化体")
    pins(b, F_SUBINIT, {0x6F09A43D: "mov edx, 4", 0x6F09A44B: "call 0x6f1759d0", 0x6F09A450: "call 0x6f099ba0", 0x6F09A457: "call 0x6f09c680",
                        0x6F09A45C: "xor ecx, ecx", 0x6F09A45E: "jmp 0x6f09c6e0"}, "B2 子初始化尾段（ecx=0 尾跳安装体 ⇒ 装缺省值）")
    pins(b, F_ENGINE_INIT, {0x6F02840E: "call 0x6f09a430", 0x6F028413: "mov ecx, 0x6f33df20", 0x6F028418: "call 0x6f09c6e0",
                           0x6F02843D: "call 0x6f029710"}, "B2 引擎初始化体 FUN_6f0280e0：0x6f02840e→0x6f028413／418→0x6f02843d")
    body = b.func(F_ENGINE_INIT)
    seg = [(a, t) for a, _n, t in body if 0x6F028418 < a <= 0x6F02843D]
    into = [(hex(site), hex(tg), mn) for site, tg, mn in branch_targets(b, F_ENGINE_INIT) if 0x6F028418 < tg <= 0x6F02843D]
    check(seg[-1][1] == "call 0x6f029710" and not any(t.startswith("j") or t.startswith("ret") for _a, t in seg) and not into,
          "B2 覆写站 0x6f028418 到 0x6f02843d 之间为直线代码（%d 条，无转移／返回；函数内无转移目标落入该区间）⇒ 任何执行到 0x6f02843d 的路径必先经覆写站" % (len(seg) - 1))
    # ---- B3 壳的引用 ----
    check(b.ptrs(F_SHELL) == [(0x6F028414, ".text")] and b.callers(F_SHELL) == [],
          "B3 壳 FUN_6f33df20：全镜像 dword 引用唯一＝0x6f028414（即指令 0x6f028413 `mov ecx, 0x6f33df20` 的立即数——E-0306 记作 push，勘正）；E8／E9 调用站 0")
    # ---- B4 覆写之后到三层装载的调用链 ----
    check(b.callers(F_ENTER_MM) == [(0x6F02843D, "call")], "B4 FUN_6f029710 的调用站恰一：0x6f02843d∈引擎初始化体")
    pins(b, F_ENTER_MM, {0x6F029710: "xor edx, edx", 0x6F029712: "lea ecx, [edx + 2]", 0x6F029715: "call 0x6f2e6520"}, "B4 FUN_6f029710＝SetScreen(2=MainMenuFrame, 0)")
    pins(b, F_SETSCREEN, {0x6F2E653A: "call 0x6f2c0920"}, "B4 SetScreen FUN_6f2e6520 内取胶合单例")
    pins(b, F_GLUE_GET, {0x6F2C0945: "mov eax, dword ptr [0x6fbe5384]", 0x6F2C094A: "test eax, eax", 0x6F2C094C: "jne 0x6f2c098b",
                         0x6F2C0976: "call 0x6f2a78c0", 0x6F2C0986: "mov dword ptr [0x6fbe5384], eax"}, "B4 胶合单例 getter FUN_6f2c0920（空则构造 CGlueMgr）")
    check(b.callers(F_GLUE_CTOR) == [(0x6F2C0976, "call")], "B4 CGlueMgr 构造 FUN_6f2a78c0 的调用站恰一：0x6f2c0976∈单例 getter")
    pins(b, F_GLUE_CTOR, {0x6F2A7989: "call 0x6f2c2d10"}, "B4 CGlueMgr 构造体内首建调用三层装载器")
    check(b.callers(F_LOADER) == [(0x6F2A7989, "call"), (0x6F2E27D9, "call")], "B4 三层装载器 FUN_6f2c2d10 的调用站恰二（E-0304 事实㊴ 同）")
    # ---- B5 直接调用闭包 ----
    direct = b.edges(F_ENGINE_INIT)
    before = sorted({(t, site) for t, site, _k in direct if site < 0x6F028418})
    after = sorted({(t, site) for t, site, _k in direct if site >= 0x6F028418})
    probes = (F_GLUE_GET, F_GLUE_CTOR, F_LOADER, F_SETSCREEN)
    seen_b, _pb = closure(b, before, 7)
    seen_a, pa = closure(b, after, 7)
    check(len(before) >= 40 and len(seen_b) >= 2000 and all(p not in seen_b for p in probes),
          "B5 引擎初始化体内覆写站之前的 %d 个被调体：直接调用闭包（深度≤7，%d 体）不含胶合单例 getter／CGlueMgr 构造／三层装载器／SetScreen" % (len(before), len(seen_b)))
    chain_ok = (pa.get(F_SETSCREEN) == (F_ENTER_MM, 0x6F029715) and pa.get(F_GLUE_GET) == (F_SETSCREEN, 0x6F2E653A)
                and pa.get(F_GLUE_CTOR) == (F_GLUE_GET, 0x6F2C0976) and pa.get(F_LOADER) == (F_GLUE_CTOR, 0x6F2A7989)
                and dict(after).get(F_ENTER_MM) == 0x6F02843D)
    check(chain_ok and all(p in seen_a for p in probes),
          "B5 覆写站之后的 %d 个被调体：闭包含四者，最短链＝0x6f02843d→FUN_6f029710 --0x6f029715--> SetScreen --0x6f2e653a--> 单例 getter --0x6f2c0976--> CGlueMgr 构造 --0x6f2a7989--> 三层装载器" % len(after))
    check(b.callers(F_HOST) == [(0x6F02983B, "call")] and b.ptrs(F_HOST) == [], "B5 引擎初始化的宿主 FUN_6f027fb0：调用站恰一 0x6f02983b∈GameMain")
    dmain = b.edges(F_GAME_MAIN)
    pre_main = sorted({(t, site) for t, site, _k in dmain if site < 0x6F02983B})
    seen_m, _pm = closure(b, pre_main, 7)
    seen_h, _ph = closure(b, [(F_HOST, 0x6F02983B)], 9)
    exp = b.exports()
    check(b.callers(F_GAME_MAIN) == [] and exp[1].get(1) == "GameMain" and exp[0].get(1) == F_GAME_MAIN
          and F_GLUE_GET not in seen_m and F_ENGINE_INIT not in seen_m and F_GLUE_GET not in seen_h and len(seen_h) >= 500,
          "B5 GameMain（导出 #1；零 E8／E9 调用站）：其调用宿主之前的 %d 个被调体闭包（%d 体）与宿主自身闭包（深度≤9，%d 体）均不含胶合单例 getter（前者亦不含引擎初始化体）" % (len(pre_main), len(seen_m), len(seen_h)))
    say("    ⇒ 静态序：GameMain→…→引擎初始化体 0x6f02840e（装缺省）→0x6f028418（覆写为壳）→0x6f02843d（SetScreen(2)→CGlueMgr 构造→三层装载器）。")
    # ---- B6 槽 58 与装载器 ----
    check(b.word(VT_SPRITE + 4 * 58) == F_SLOT58 and b.rtti(VT_SPRITE) == ".?AVCSpriteFrame@@",
          "B6 CSpriteFrame 虚表 0x6f95a8a4（RTTI .?AVCSpriteFrame@@）槽 58（+0xe8）＝FUN_6f0a38c0")
    pins(b, F_SLOT58, {0x6F0A38C7: "mov ecx, 1", 0x6F0A38CD: "call 0x6f1850d0", 0x6F0A38D2: "mov ecx, 0x6f95a550", 0x6F0A38D9: "call 0x6f18e390",
                       0x6F0A38E3: "push 0", 0x6F0A38E5: "push 0", 0x6F0A38E7: "push 0", 0x6F0A38E9: "push esi", 0x6F0A38EC: "call dword ptr [0x6fb662ec]",
                       0x6F0A3928: "ret 0xc"}, "B6 槽 58 FUN_6f0a38c0：建精灵→现建名表(0x6f95a550)→`call [0x6fb662ec]`(精灵, 名, 现建表, 0, 0, 0)")
    check(F_TBL_REG not in [t for t, _s, _k in b.edges(F_SLOT58)] and (F_FINALIZE not in [t for t, _s, _k in b.edges(F_SLOT58)]),
          "B6 槽 58 体内零登记调用、零对 FUN_6f186a90 的直调——终化只经函数指针到达")
    pins(b, F_LOADER, {0x6F2C2DF6: "push 0x6f765130", 0x6F2C2DFB: "push 0", 0x6F2C2DFE: "call dword ptr [edx + 0xe8]",
                       0x6F2C3003: "push 0", 0x6F2C3005: "push -1", 0x6F2C3008: "call dword ptr [edx + 0xe8]",
                       0x6F2C30DD: "push 0", 0x6F2C30DF: "push -1", 0x6F2C30E2: "call dword ptr [edx + 0xe8]",
                       0x6F2C2F3A: "call 0x6f186590", 0x6F2C302B: "call 0x6f186590", 0x6F2C3105: "call 0x6f186590"},
          "B6 三层装载器的三次槽 58 调用（Background (名,0,0x6f765130)／TopLeft、TopRight (名,-1,0)）与三处序列请求")
    pins(b, F_FINALIZE, {0x6F186C3A: "push dword ptr [ebp + 8]", 0x6F186C3D: "mov edx, dword ptr [ebx + 0x20]", 0x6F186C40: "mov ecx, edi",
                         0x6F186C42: "call 0x6f1a2e60", 0x6F186C5C: "mov dword ptr [ebx + 0x30], esi", 0x6F186CAA: "mov word ptr [ebx + 0x2c], ax",
                         0x6F186CB0: "push -1", 0x6F186CB2: "call dword ptr [eax + 0x20]"},
          "B6 装载终化 FUN_6f186a90：词表实参 [ebp+8] 原样压给 FUN_6f1a2e60(名, 模型, 词表)（→媒体构造），结果写 [精灵+0x30]，置待初始化字并通知槽 8")
    # ---- B7 壳与名表 ----
    pins(b, F_SHELL, {0x6F33DF25: "mov esi, dword ptr [ebp + 8]", 0x6F33DF2B: "mov edi, ecx", 0x6F33DF2D: "test esi, esi", 0x6F33DF2F: "je 0x6f33df3c",
                      0x6F33DF31: "mov ecx, esi", 0x6F33DF33: "call 0x6f18e400", 0x6F33DF38: "test eax, eax", 0x6F33DF3A: "je 0x6f33df43",
                      0x6F33DF3C: "call 0x6f33e5e0", 0x6F33DF41: "mov esi, eax", 0x6F33DF50: "push esi", 0x6F33DF51: "call 0x6f186a90",
                      0x6F33DF56: "mov edx, 0x6f765130", 0x6F33DF5D: "call 0x6f186d30", 0x6F33DF66: "ret 0x10"},
          "B7 壳 FUN_6f33df20：[ebp+8]==0 →取胶合表；否则调「表空」判定体，结果≠0（表空）→取胶合表，==0（表非空）→跳 0x6f33df43 保留传入表")
    pins(b, F_TBL_EMPTYQ, {0x6F18E400: "mov ecx, dword ptr [ecx + 0x18]", 0x6F18E403: "xor eax, eax", 0x6F18E405: "test ecx, ecx",
                           0x6F18E407: "cmovle ecx, eax", 0x6F18E40A: "test ecx, ecx", 0x6F18E40C: "sete al", 0x6F18E40F: "ret"},
          "B7 FUN_6f18e400＝「表空」判定：[表+0x18]≤0 ⇒ 1，否则 0（E-0306 事实⑥写作「==0 ⇒ 取胶合表」，条件值勘正）")
    pins(b, F_GLUE_TABLE, {0x6F33E5E0: "mov eax, dword ptr [0x6fbe5d84]", 0x6F33E5E5: "test eax, eax", 0x6F33E5E7: "jne 0x6f33e602",
                           0x6F33E5E9: "mov ecx, 0x6f95a550", 0x6F33E5EE: "call 0x6f18e390", 0x6F33E5F3: "mov dword ptr [0x6fbe5d84], eax",
                           0x6F33E5F8: "call 0x6f335320"}, "B7 胶合词表取用体 FUN_6f33e5e0（空则同 0x6f95a550 新建并经 FUN_6f335320 登记 26 词）")
    nreg = sum(1 for _a, _s, t in b.edges(F_GLUE_REG) if t == F_TBL_REG)
    reg_off = b.data.find(b"\xcc\xcc\xcc\xcc", b.off(F_GLUE_REG))       # 首个 int3×4 填充＝登记体终点（体界；体内有提前返回支）
    reg_end = b.off2va(reg_off)
    reg_sites = [site_ for site_, _k in b.callers(F_TBL_REG) if F_GLUE_REG <= site_ < reg_end]
    check(len(reg_sites) == 26 and reg_end - F_GLUE_REG <= 0x220 and b.callers(F_GLUE_REG) == [(0x6F33E5F8, "call")],
          "B7 登记体 FUN_6f335320（体长 0x%x，体界＝int3×4 填充）内 26 次 FUN_6f18e490（登记 (表, 词, id)）；登记体自身直调站唯一＝0x6f33e5f8∈取用体" % (reg_end - F_GLUE_REG))
    # ---- B8 Game.dll 名表扩容对重分配的依赖 ----
    pins(b, F_TBL_RESIZE, {0x6F18E12B: "call 0x6f12062e", 0x6F18E130: "mov dword ptr [ebx + 8], eax", 0x6F18E133: "test eax, eax",
                           0x6F18E135: "jne 0x6f18e1e6", 0x6F18E18B: "mov dword ptr [ecx], ecx", 0x6F18E18D: "not ecx", 0x6F18E191: "mov dword ptr [edx + 8], ecx"},
          "B8 桶记录数组扩容 FUN_6f18e0b0：Storm#405 重分配成功（非零）⇒ 立即返回（0x6f18e1e6）；仅失败回退路径的逐记录拷贝里重建自引用表头（[记录+4]=自身、[记录+8]=按位取反）")
    # ---- B9 Storm 侧 ----
    check(s.cstr(0x15042E1C) == "Internal" and s.cstr(0x15043D34) == "Realloc Shuffle" and s.cstr(0x15043D24) == "Protect Memory" and s.cstr(0x1504360C) == "Debug Memory",
          "B9 Storm.dll 字符串：0x15042e1c='Internal'、0x15043d34='Realloc Shuffle'、0x15043d24='Protect Memory'、0x1504360c='Debug Memory'")
    pins(s, S_MEM_INIT, {0x1502C820: "cmp dword ptr [0x15056f7c], 0", 0x1502C858: "push 0x15056f78", 0x1502C85F: "push 0x15043d34", 0x1502C864: "push 0x15042e1c",
                         0x1502C869: "call 0x15036570", 0x1502C89D: "mov dword ptr [0x15056f7c], 1", 0x1502C8A8: "ret"},
          "B9 Storm 内存系统静态初始化体 0x1502c820：读 [Internal] Realloc Shuffle → [0x15056f78]，置 [0x15056f7c]=1")
    pins(s, S_REALLOC_CORE, {0x1502B5A5: "cmp dword ptr [0x15056f78], ebx", 0x1502B5AB: "jne 0x1502b5d7", 0x1502B5C5: "push esi", 0x1502B5C7: "mov ecx, eax",
                             0x1502B5C9: "call 0x1502ae30", 0x1502B5CE: "test eax, eax", 0x1502B5D0: "cmovne ebx, dword ptr [ebp + 8]",
                             0x1502B60B: "call 0x1502b3b0"}, "B9 Storm 重分配核 0x1502b560：[0x15056f78]≠0 ⇒ 跳过原地增长；否则小块增长先调 0x1502ae30，成功（非零）⇒ 原地址")
    pins(s, S_GROW_INPLACE, {0x1502AE49: "cmp ecx, 0xfe7b", 0x1502AEE0: "cmp ecx, dword ptr [edi + 0x20]", 0x1502AEE5: "test byte ptr [ecx + 3], 2",
                             0x1502AEE9: "je 0x1502afca", 0x1502AEF6: "cmp edx, esi", 0x1502AEF8: "jb 0x1502aee0", 0x1502AFBC: "mov eax, 1", 0x1502AFCC: "xor eax, eax"},
          "B9 原地增长判定 0x1502ae30：沿后继块累加空闲块（[块+3] 位 1）直至够长或遇段前沿 [堆表+0x20]；遇非空闲块 ⇒ 返回 0（搬迁）")
    pins(s, 0x1503AAD0, {0x1503AB0B: "lea ecx, [eax - 0x61]", 0x1503AB0E: "cmp ecx, 0x19", 0x1503AB13: "sub eax, 0x20", 0x1503AB18: "cmp eax, 0x2f", 0x1503AB1B: "cmove eax, ebx"},
          "B9 Storm#590（串哈希）：a–z 转大写、'/'→'\\' 后再哈希（大小写不敏感）")
    pins(s, 0x1503A680, {0x1503A6B1: "call dword ptr [0x150412c0]", 0x1503A6BD: "ret 0xc"}, "B9 Storm#509（串比较）：两串非空 ⇒ 调 MSVCR120!_strnicmp")
    check(s.imports()[("MSVCR120.dll", "_strnicmp")] == 0x150412C0, "B9 Storm 导入槽 0x150412c0＝MSVCR120!_strnicmp")
    # ---- B10 启动器的调用形 ----
    wimp = w.imports()
    pins(w, 0x00414E80, {0x00414E8B: "push esi", 0x00414E8C: "push 0x414e20", 0x00414E91: "push 0", 0x00414E93: "push 2", 0x00414E9B: "call 0x456dae"},
          "B10 War3.exe 0x00414e80：Storm#399(2, 0, 0x414e20, this)（内联变参）")
    pins(w, 0x456DAE, {0x456DAE: "jmp dword ptr [0x45c3f8]"}, "B10 War3.exe 转跳 0x456dae→Storm#399")
    check(wimp[("Storm.dll", "#399")] == 0x45C3F8, "B10 War3.exe 导入槽 0x45c3f8＝Storm#399")


# ═══════════════════════════ 执行面：小工具 ═══════════════════════════

U = sys.modules["uc_emu32"]
STACK_RET = U.STACK_TOP - 0x100          # Machine.call 的返回时 ESP（被调方自清栈）


def load_corpus(root):
    """按覆盖序取四个模型的 SEQS（132 字节/条：名[80]、起、止、moveSpeed、nonLooping、rarity、syncPoint…）；缺席记 None。"""
    from probe_e0042_uidref import Mpq
    from probe_e0295_menu_node_flags import chunks
    out = {}
    for name, inner in MODELS:
        data, arch = None, None
        for a in CHAIN:
            p = os.path.join(root, a)
            if not os.path.exists(p):
                continue
            data = Mpq(p).read(inner)
            if data is not None:
                arch = a
                break
        if data is None:
            out[name] = None
            continue
        seqs = None
        for t, payload in chunks(data):
            if t == "SEQS":
                seqs = [payload[i:i + 132] for i in range(0, len(payload) - 131, 132)]
        recs = []
        for s in seqs:
            st, en, mv, nl = struct.unpack_from("<4I", s, 80)
            rar, = struct.unpack_from("<f", s, 96)
            recs.append({"name": s[:80].split(b"\0", 1)[0].decode("latin-1"), "start": st, "end": en, "move": mv, "non_loop": nl, "rarity": rar})
        out[name] = {"arch": arch, "sha": hashlib.sha256(data).hexdigest(), "size": len(data), "seqs": recs}
    return out


def synth_model(r, seqs, weight_override=None):
    """按 getter 读体合成模型侧序列表（真实 FUN_6f12f630→FUN_6f777dc0→FUN_6f778ab0 直接读它）：
    模型[+0x98]→序列对象；序列对象[+0x44]→序列数据 {+8 索引表（12 字节/条，字节 +8＝记录号，0xff＝无）、+0xc 序列数、+0x18 区间记录基}；
    区间记录 0x8c 字节/条：+0 起、+4 止、+8 moveSpeed、+0xc nonLooping、+0x10 rarity、+0x3c 名[80]。weight_override＝{序号: 权重}（仅对照例用）。"""
    m = r.m
    model, obj, data = m.alloc(0x100), m.alloc(0x80), m.alloc(0x40)
    m.w32(model + 0x98, obj)
    m.w32(obj + 0x44, data)
    idxmap, recs = m.alloc(12 * len(seqs)), m.alloc(0x8C * len(seqs))
    for i, s in enumerate(seqs):
        m.w32(idxmap + 12 * i + 8, i & 0xFF)
        rp = recs + 0x8C * i
        m.w32(rp, s["start"], s["end"], s["move"], s["non_loop"])
        w = (weight_override or {}).get(i, s["rarity"])
        m.wf(rp + 0x10, w)
        nm = s["name"].encode("latin-1")[:79]
        m.w(rp + 0x3C, nm + b"\0" * (80 - len(nm)))
    m.w32(data + 8, idxmap, len(seqs), 0, 0, recs)
    return model


def build_media(r, model, tab):
    """真实媒体构造 FUN_6f1a16d0(媒体, 0, (模型, 词表))；返回 (媒体, 记录表)。"""
    m = r.m
    media = m.alloc(0x58)
    m.call(F_MEDIA_CTOR, edx=0, args=(model, tab), ecx=media)
    _cap, cnt, ptr, _gran = m.r32(media + 0x1C, 4)
    recs = []
    for i in range(cnt):
        rp = ptr + 0x1C * i
        ic, n_, ip, ig = m.r32(rp, 4)
        recs.append({"ids": list(m.r32(ip, n_)) if ip and n_ else [], "flags": m.r32(rp + 0x10), "dur_ms": m.r32(rp + 0x14), "weight": m.rf(rp + 0x18)})
    return media, recs


def tbl_find(r, tab, word):
    eax, _ = r.m.call(F_TBL_FIND, args=(put(r.m, word.encode("latin-1")),), ecx=tab + 0xC)
    return r.m.r32(eax + 0x18) if eax else None


def tbl_lookup(r, tab, s):
    """真实分词查找 FUN_6f18e410(表, &游标, &出参)：返回 [(返回, id 或 None)…至返回 0]。"""
    m = r.m
    cur, out = m.alloc(4), m.alloc(4)
    m.w32(cur, put(m, s.encode("latin-1")))
    res = []
    for _ in range(8):
        eax, _ = m.call(F_TBL_TOKEN, edx=cur, args=(out,), ecx=tab)
        res.append((eax, m.r32(out) if eax else None))
        if not eax:
            break
    return res


def st0_float(mu):
    """x87 栈顶 ST0（80 位）→ float。"""
    v = mu.reg_read(xr.UC_X86_REG_ST0) & ((1 << 80) - 1)
    mant, exp, sign = v & ((1 << 64) - 1), (v >> 64) & 0x7FFF, (v >> 79) & 1
    val = 0.0 if exp == 0 else float(mant) * 2.0 ** (exp - 16383 - 63)
    return -val if sign else val


def sec_pointer(r):
    m = r.m
    say("")
    say("C. 执行：装载回调指针的安装序（安装体与子初始化为真实体；子初始化的三个被调体以记录桩代行）")
    check(m.r32(P_LOADCB) == F_FINALIZE, "C1 执行台起步时 [0x6fb662ec]＝0x%08x（文件镜像初值；Storm 内存系统已按启动器调用形建立）" % m.r32(P_LOADCB))
    log = {"layer": [], "inst": []}
    m.add_func_hook(0x6F1759D0, r.recorder(log["layer"], 4, floats=1))
    m.add_func_hook(0x6F099BA0, lambda mm, ab: (0, 0x11110000))
    m.add_func_hook(0x6F09C680, r.recorder(log["inst"], 0))
    eax, esp = m.call(F_SUBINIT)
    check(m.r32(P_LOADCB) == F_FINALIZE and eax == F_FINALIZE and esp == STACK_RET and len(log["layer"]) == 1 and len(log["inst"]) == 1
          and log["layer"][0][1] == 4 and log["layer"][0][2] == [1.0, 0, 0x6F09BE30, 0x6FBB9E20] and log["inst"][0][0] == 0x11110000,
          "C2 真实子初始化 FUN_6f09a430：层登记 (edx=4, 实参 (1.0f, 0, 0x6f09be30, 0x6fbb9e20))、安装器（ecx＝上一返回值）、尾跳安装体（ecx=0）⇒ 指针＝缺省 0x%08x" % m.r32(P_LOADCB))
    m.call(F_INSTALL, ecx=F_SHELL)
    check(m.r32(P_LOADCB) == F_SHELL, "C3 真实安装体 FUN_6f09c6e0(ecx=FUN_6f33df20) ⇒ 指针＝壳")
    m.call(F_INSTALL, ecx=0)
    check(m.r32(P_LOADCB) == F_FINALIZE, "C4 真实安装体(ecx=0) ⇒ 指针回缺省")
    m.call(F_SUBINIT)
    m.call(F_INSTALL, ecx=F_SHELL)
    check(m.r32(P_LOADCB) == F_SHELL, "C5 按静态序执行（0x6f02840e 子初始化 → 0x6f028418 安装壳）⇒ 终值＝壳")
    m.call(F_INSTALL, ecx=F_SHELL)
    m.call(F_SUBINIT)
    m.call(F_SUBINIT)
    m.call(F_INSTALL, ecx=F_SHELL)


def sec_shell(r):
    m = r.m
    say("")
    say("D. 执行：现建表为空 ⇒ 壳换用胶合词表（名表原语与分配器皆 Storm 真本体）")
    T0 = m.call(F_TBL_NEW, ecx=DELIMS_VA)[0]
    check(m.r32(T0) == 0x6F964A54 and cstr(m, m.r32(T0 + 8)) == b' \t\r\n",;' and m.call(F_TBL_EMPTYQ, ecx=T0)[0] == 1,
          "D1 真实 FUN_6f18e390(0x6f95a550)＝槽 58 现建的那张表：虚表 0x6f964a54、分词集 %r、「表空」判定体 FUN_6f18e400 返回 1" % cstr(m, m.r32(T0 + 8)))
    TN = m.call(F_TBL_NEW, ecx=DELIMS_VA)[0]
    m.call(F_TBL_REG, edx=put(m, b"Foo"), args=(0x5A,), ecx=TN)
    check(m.call(F_TBL_EMPTYQ, ecx=TN)[0] == 0 and tbl_find(r, TN, "Foo") == 0x5A and tbl_find(r, TN, "foo") == 0x5A,
          "D1 对照：同式新建并登记一词（Foo=0x5a）后判定体返回 0；大小写两形皆查得 0x5a")
    grow = []          # 桶记录数组的每次 Storm#405 调用：(旧址, 新长, 新址)
    m.add_site_hook(0x6F18E12B, lambda mm: grow.append([mm.r32(mm.mu.reg_read(xr.UC_X86_REG_ESP)), mm.r32(mm.mu.reg_read(xr.UC_X86_REG_ESP) + 4), None]))
    m.add_site_hook(0x6F18E130, lambda mm: grow[-1].__setitem__(2, mm.mu.reg_read(xr.UC_X86_REG_EAX)))
    TG = m.call(F_GLUE_TABLE)[0]
    r.TG, r.T0, r.TN = TG, T0, TN
    arr = m.r32(TG + 0xC + 0x1C)
    ev = [tuple(e) for e in grow]
    bad = [w for i, w in enumerate(GLUE_WORDS) if tbl_find(r, TG, w) != i]
    check(m.r32(G_GLUE_TABLE) == TG and m.call(F_TBL_EMPTYQ, ecx=TG)[0] == 0 and r.opt_shuffles == (0, 0, 0)
          and (0, 0x30, arr) in ev and (arr, 0x60, arr) in ev and m.r32(TG + 0xC + 0x24) == 7 and not bad,
          "D2 真实取用体 FUN_6f33e5e0（真实登记体 26 词）：桶记录数组先由 Storm#405(0,0x30) 取址 0x%08x，登记途中扩容 Storm#405(0x%08x,0x60) 原地返回同址（[Internal] Realloc Shuffle＝0 ⇒ 走原地增长判定）；掩码 7；26 词全部解析到各自 id" % (arr, arr))
    # D3 对照：打开 Realloc Shuffle（Storm 自带的分配器调试项；观测量为该旗下的真实行为）
    m.w32(G_OPT_SHUFFLE, 1)
    del grow[:]
    rounds = []
    m.add_site_hook(0x6F18D7E0, lambda mm: rounds.append(None))
    T2 = m.call(F_TBL_NEW, ecx=DELIMS_VA)[0]
    m.call(F_GLUE_REG, ecx=T2)
    m.w32(G_OPT_SHUFFLE, 0)
    events2 = [(e[0], e[1], e[2]) for e in grow]
    lost2 = sum(1 for w in GLUE_WORDS if tbl_find(r, T2, w) is None)
    check(len(rounds) == 2 and all(ev[2] == 0 for ev in events2) and m.r32(T2 + 0xC + 0x1C) == 0 and m.r32(T2 + 0xC + 0x24) == 0xFFFFFFFF and lost2 == 26,
          "D3 对照（置 [Internal] Realloc Shuffle＝1 后同式建表并登记 26 词，再复位）：同一条登记路走了两轮增长（掩码 3→7→15；默认单轮 3→7）且两轮的 Storm#405 均返回 0（失败；该调试项的内部机制不在本窗范围）⇒ 回退路径反复重建后表终态不可用（数组指针 0、掩码 −1），26/26 词查不到——即 Game.dll 这张表在该登记规模下的可用性以「重分配不搬块」为前提，默认配置（D2）满足")
    # D4 分词查找
    want = {"MainMenu Birth": [(1, 6), (1, 0), (0, None)], "MainMenu Stand": [(1, 6), (1, 2), (0, None)], "MainMenu Death": [(1, 6), (1, 1), (0, None)],
            "Stand Alternate": [(1, 2), (1, 4), (0, None)], "Death": [(1, 1), (0, None)], "Birth": [(1, 0), (0, None)], "Stand": [(1, 2), (0, None)],
            "Options RealmSelection": [(1, 23), (1, 24), (0, None)], "Morph": [(1, 3), (0, None)], "Found": [(1, 5), (0, None)]}
    got = {s: tbl_lookup(r, TG, s) for s in want}
    check(got == want, "D4 真实分词查找 FUN_6f18e410（Storm#504 分词→#590 哈希→#509 比较）× 胶合表：%s" % "；".join(
        "%s→%s" % (s, [x[1] for x in v if x[0]]) for s, v in got.items()))
    check(all(tbl_lookup(r, T0, s) == [(0, None)] for s in ("MainMenu Birth", "Death", "Options")),
          "D4 对照·现建空表：对 'MainMenu Birth'／'Death'／'Options' 首词即查无（M5 事实㊴ 所见形态，只对「表空」成立）")
    # D5 Storm 序号事实
    h590 = 0x6F120694
    th509 = r.thunk_for(("Storm.dll", "#509"))
    pairs = GLUE_WORDS + ["Stand", "Birth", "Death", "AllyPing", "MainMenu3D_exp", "SinglePlayerSkirmish"]
    hash_ci = all(m.call(h590, args=(put(m, w.encode()),))[0] == m.call(h590, args=(put(m, w.upper().encode()),))[0] for w in pairs)
    nicmp = [m.call(th509, args=(put(m, a.encode()), put(m, b.encode()), 0x7FFFFFFF))[0] for a, b in (("MainMenu", "mainmenu"), ("mainmenu", "stand"), ("BIRTH", "birth"))]
    check(hash_ci and nicmp[0] == 0 and nicmp[1] != 0 and nicmp[2] == 0,
          "D5 Storm#590 真体：%d 个词的大小写两形哈希相同；Storm#509 真体：('MainMenu','mainmenu')＝0、('mainmenu','stand')≠0、('BIRTH','birth')＝0 ⇒ 名表匹配大小写不敏感" % len(pairs))
    # D6 壳
    sprite = m.alloc(0x400)
    m.call(0x6F180800, ecx=sprite)          # 内层真构造（外层 FUN_6f1850d0 的对象池头在文件镜像为零，见 uc 经验⑧）
    fin, d30 = [], []
    m.add_func_hook(F_FINALIZE, r.recorder(fin, 4))
    m.add_func_hook(0x6F186D30, r.recorder(d30, 0))          # thiscall，第二参走 EDX，零栈参（裸 ret）
    name = put(m, b"UI\\Glues\\x.mdx")
    ok = True
    for tab, want_tab in ((0, TG), (T0, TG), (TG, TG), (TN, TN)):
        del fin[:], d30[:]
        eax, esp = m.call(F_SHELL, edx=name, args=(tab, 0x14, 0x15, 0x16), ecx=sprite)
        ok = ok and fin == [(sprite, name, [want_tab, 0x14, 0x15, 0x16])] and d30 == [(sprite, 0x6F765130, [])] and esp == STACK_RET
    check(ok, "D6 真实壳 FUN_6f33df20(精灵, 名, 表, 0x14, 0x15, 0x16)：表＝0／现建空表 ⇒ 送给 FUN_6f186a90 的是胶合表；表＝胶合表／登记过一词的非空表 ⇒ 原表；四例其余三实参原样、尾调 FUN_6f186d30(精灵, 0x6f765130)、ret 0x10")


def sec_slot58(r):
    m = r.m
    say("")
    say("E. 执行：槽 58 全链——默认指针（帧路）与壳指针（胶合路）各自送给装载终化的词表")
    fin = []
    r.rehook(F_FINALIZE, r.recorder(fin, 4))                 # D6 挂过同名钩子，这里换实现
    m.add_func_hook(0x6F186FA0, r.recorder([], 1))          # 精灵侧旗初始化（走模型虚表；uc 经验⑦ 以替身代行，不在本窗结论面）
    r.sprite = m.alloc(0x400)
    m.call(0x6F180800, ecx=r.sprite)                       # 内层真构造（外层池分配以桩代行，见 uc 经验⑧）
    r.rehook(F_UBER_ALLOC, lambda mm, ab: (0, r.sprite))
    par = m.alloc(0x800)
    m.call(F_SCREEN_CTOR, ecx=par)
    fr = m.alloc(0x400)
    m.call(F_SPRITE_CTOR, args=(par, 0, 0), ecx=fr)
    name = put(m, b"UI\\Glues\\SpriteLayers\\x.mdx")
    m.call(F_INSTALL, ecx=0)                                     # 回到帧路初值（C/D 节末态指针＝壳）
    del fin[:]
    m.call(F_SLOT58, args=(name, 0, 0x6F765130), ecx=fr)     # 栈参＝(名, param_2=0, param_3=回调)
    t1 = fin[-1][2][0] if fin else 0
    check(bool(fin) and fin[0][0] == r.sprite and fin[0][1] == name and t1 not in (0, r.TG) and m.call(F_TBL_EMPTYQ, ecx=t1)[0] == 1,
          "E1 默认指针（帧路初值）下真实槽 58：装载终化收到的是「槽 58 体内现建的新表 0x%08x」（空、非胶合表）——M5 事实㊴ 的「帧路现建空表」在这一段成立（读数 fin=%s）" % (t1, [(hex(a), hex(b), [hex(x) for x in c]) for a, b, c in fin]))
    m.call(F_INSTALL, ecx=F_SHELL)                               # 引擎初始化体 0x6f028418 的覆写（C5 已证次序）
    del fin[:]
    m.call(F_SLOT58, args=(name, -1, 0), ecx=fr)             # 栈参＝(名, param_2=-1, param_3=0)
    check(bool(fin) and fin[0][0] == r.sprite and fin[0][1] == name and fin[0][2][0] == r.TG,
          "E2 覆写后的指针（壳）下同一真实槽 58：装载终化收到的是胶合词表 0x%08x——引擎常驻配置下三层装载走这一条" % r.TG)


def mk_media_sprite(r, media):
    """最小合成精灵（M5 mk_sprite 同式）：私有虚表副本（槽 8＝vt+0x20／槽 16＝vt+0x40 记录桩）＋媒体指针＋序列字＋请求环；
    不跑真实构造（其内嵌子件链会走模型更新器，不在本窗结论面——M5 事实㉞ 已另证）。"""
    m = r.m
    S = m.alloc(0x400)
    vt = m.alloc(4 * 40)
    m.w(vt, m.r(VT_UBER, 4 * 40))
    m.w32(S, vt)
    m.w32(S + 0x20, m.alloc(0x100))
    m.w32(S + 0x30, media)
    m.w32(S + 0x2C, 0xFFFFFFFE)
    m.w32(S + 0x3C, 4)
    m.w32(S + 0x40, m.alloc(4 * 0x1C))
    log = {"slot8": [], "slot16": []}

    def s8(mm, ab):
        log["slot8"].append(mm.r32(ab))
        return 1, 0

    def s16(mm, ab):
        cur = mm.r32(S + 0x2C) & 0xFFFF
        log["slot16"].append(cur)
        return 0, cur if cur != 0xFFFE else 0xFFFF
    m.w32(vt + 0x20, r.stub(s8))
    m.w32(vt + 0x40, r.stub(s16))
    return S, log


def sec_request(r):
    m = r.m
    say("")
    say("F. 执行：语料×胶合词表→请求矩阵→队列播放（媒体构造、请求体、选序体、初始化体、队尾推进体皆真实字节；语料为生效档面板模型 SEQS）")
    corp = load_corpus(r.corpus_root)
    c = corp["TopRightPanel-Expansion"]
    media, recs = build_media(r, synth_model(r, c["seqs"]), r.TG)
    byname = {}
    for rec, s in zip(recs, c["seqs"]):
        byname.setdefault(s["name"], rec)
    want = {"Death": {1}, "Birth": {0}, "Stand": {2}, "Stand Alternate": {2, 4}, "MainMenu Birth": {0, 6}, "MainMenu Stand": {2, 6},
            "MainMenu Death": {1, 6}, "Options Birth": {0, 23}, "RealmSelection Birth": {0, 24}}
    order = "；".join("%s→%s" % (nm, byname[nm]["ids"]) for nm in want)
    check(len(recs) == 62 and all(byname[nm]["ids"] and set(byname[nm]["ids"]) == w for nm, w in want.items()) and c["sha"].startswith("cc779477"),
          "F1 TopRightPanel-Expansion（%s，sha %s…，62 序列）× 胶合表·真实媒体构造：关键序列的 id 集合逐一命中（媒体记录内 ids 数组的排列＝查找命中序，非请求序）：%s" % (c["arch"], c["sha"][:8], order))
    S, log = mk_media_sprite(r, media)
    dur = {s["name"]: (s["end"] - s["start"]) / 1000.0 for s in c["seqs"]}

    def snapshot():
        depth, head, tail = m.r(S + 0x34, 1)[0], m.r(S + 0x35, 1)[0], m.r(S + 0x36, 1)[0]
        q = []
        for i in range(depth):
            k = (head + i) % 4
            rp = m.r32(S + 0x40) + 0x1C * k
            raw = m.r32(rp, 5)
            ip = raw[4] if len(raw) > 4 else 0
            q.append({"raw": raw[:4], "ids": list(m.r32(ip, raw[2])) if ip and raw[2] else []})
        return {"ret": None, "depth": depth, "head": head, "tail": tail, "sw": m.r32(S + 0x2C) & 0xFFFF, "q": q,
                "s8": list(log["slot8"]), "s16": list(log["slot16"])}

    def req(ids, flag):
        arr = m.alloc(4 * max(len(ids), 1))
        m.w32(arr, *ids)
        mark = (len(log["slot8"]), len(log["slot16"]))
        m.call(F_REQ, edx=arr, args=(len(ids), flag), ecx=S)
        ret = x87_pop_f32(m)
        got = snapshot()
        got["ret"] = ret
        got["s8"] = got["s8"][mark[0]:]
        got["s16"] = got["s16"][mark[1]:]
        return got

    W = {w: i for i, w in enumerate(GLUE_WORDS)}
    IDX = {s["name"]: i for i, s in enumerate(c["seqs"])}
    g = req([W["mainmenu"], W["birth"]], 0)
    check(close(g["ret"], dur["MainMenu Birth"]) and g["depth"] == 1 and g["sw"] == 0xFFFE and g["s16"] == [0xFFFE] and g["s8"] == [0xFFFFFFFF]
          and g["q"][0]["raw"][1] == 6 and g["q"][0]["ids"] == [IDX["MainMenu Birth"]],
          "F2 进场请求 {mainmenu, birth} 旗 0（真实请求体；旗 0＝替换当前记录，栈深 0→1）：命中 MainMenu Birth ⇒ 返回其时长 %.3f s、序列字 0xfffe（待初始化）；"
          "查当前序列的槽 16 收到 0xfffe（未初始化）⇒ 通知槽 8(−1)；环记录 +4＝请求首 id 6、+0xc 起＝命中的媒体序列号 [MainMenu Birth=%d]（读数 ret=%.3f depth=%d head=%d tail=%d sw=%04x s8=%s s16=%s raw=%s ids=%s）" % (
              g["ret"], IDX["MainMenu Birth"], g["ret"], g["depth"], g["head"], g["tail"], g["sw"], [hex(x) for x in g["s8"]], [hex(x) for x in g["s16"]],
              [hex(x) for x in g["q"][0]["raw"]], g["q"][0]["ids"]))
    g = req([W["mainmenu"], W["stand"]], 1)
    check(close(g["ret"], dur["MainMenu Stand"]) and g["depth"] == 2 and g["sw"] == 0xFFFE and g["s8"] == [] and g["s16"] == []
          and g["q"][1]["ids"] == [IDX["MainMenu Stand"]],
          "F2 驻留请求 {mainmenu, stand} 旗 1（旗 1＝入队不替换）：命中 MainMenu Stand ⇒ 返回时长 %.3f s、入队到栈深 2（队＝[Birth, Stand]）、"
          "序列字保持 0xfffe、槽 8／16 零调用（读数 ret=%.3f depth=%d head=%d tail=%d sw=%04x s8=%s s16=%s ids=%s）" % (
              g["ret"], g["ret"], g["depth"], g["head"], g["tail"], g["sw"], [hex(x) for x in g["s8"]], [hex(x) for x in g["s16"]], g["q"][1]["ids"]))
    S2, log2 = mk_media_sprite(r, media)
    m.S2, m.log2 = S2, log2

    def req2(ids, flag):
        arr = m.alloc(4 * max(len(ids), 1))
        m.w32(arr, *ids)
        mark = (len(log2["slot8"]), len(log2["slot16"]))
        m.call(F_REQ, edx=arr, args=(len(ids), flag), ecx=S2)
        ret = x87_pop_f32(m)
        return ret, m.r(S2 + 0x34, 1)[0], (log2["slot8"][mark[0]:], log2["slot16"][mark[1]:])
    ret, d2, calls2 = req2([W["stand"]], 0)
    check(close(ret, dur["Stand"]) and d2 == 1,
          "F3 请求 {stand} 旗 0（对照·单命中）：id 集 ⊆{2} 的序列唯一＝Stand（Stand Alternate 还差 alternate）⇒ 返回 Stand 时长 %.3f s、栈深 1（读数 ret=%.3f depth=%d）" % (ret, ret, d2))
    ret, d2, calls2 = req2([W["stand"], W["alternate"]], 0)
    check(close(ret, dur["Stand Alternate"]) and d2 == 1,
          "F3 请求 {stand, alternate} 旗 0（对照·多命中；旗 0＝替换当前 ⇒ 栈深保持 1）：Stand 与 Stand Alternate 都完全命中 ⇒ 选序体按权重抽取（语料 rarity 全 0）"
          "选中 Stand Alternate，返回其时长 %.3f s（读数 ret=%.3f depth=%d s8=%s s16=%s）——多命中的抽取归属由真实选序体给出，不预设先/后命中优先" % (ret, ret, d2, [hex(x) for x in calls2[0]], [hex(x) for x in calls2[1]]))
    # F4 初始化（首绘）：真实 FUN_6f183a30 从队头取记录
    dr = {"fa70": [], "ef70": [], "sub": []}
    r.rehook(0x6F12FA70, r.recorder(dr["fa70"], 1))
    r.rehook(0x6F12F500, r.recorder([], 1))
    r.rehook(0x6F1330D0, lambda mm, ab: (0, 0))
    r.rehook(0x6F139AE0, lambda mm, ab: (2, 1))
    r.rehook(0x6F134BE0, lambda mm, ab: (0, 0))
    r.rehook(0x6F133600, lambda mm, ab: (0, 0))
    for addr in (0x6F12FB80, 0x6F12EE90, 0x6F12FAA0, 0x6F12F7E0):
        r.rehook(addr, lambda mm, ab: (0, 0))
    m.add_site_hook(0x6F12EF70, lambda mm: dr["ef70"].append(mm.mu.reg_read(xr.UC_X86_REG_EDX)))
    m.add_site_hook(0x6F18F030, lambda mm: dr["sub"].append(mm.rf(mm.mu.reg_read(xr.UC_X86_REG_ESP) + 4)))
    m.w32(0x6FBEE648, m.alloc(0x4000))
    eax, _ = m.call(F_DRAW_TRAMP, args=(0, 0), edx=0, ecx=S)
    seq0 = m.r32(S + 0x2C) & 0xFFFF
    check(eax == 1 and seq0 == IDX["MainMenu Birth"] and dr["fa70"] and dr["fa70"][-1][1] == IDX["MainMenu Birth"]
          and m.r(S + 0x34, 1)[0] == 2 and log["slot8"][-1] == 6,
          "F4 首绘（真实 FUN_6f184f00→槽 3 Draw→真实初始化体 FUN_6f183a30）：从队头记录经真实选序体选序 ⇒ 序列字＝%d（MainMenu Birth 的媒体序号）、"
          "模型置序 FUN_6f12fa70(模型, %d, …)、通知槽 8(6＝请求首 id)；栈深保持 2（Birth 待播完）（读数 eax=%x sw=%04x depth=%d fa70=%s s8 尾=%s）" % (
              IDX["MainMenu Birth"], IDX["MainMenu Birth"], eax, seq0, m.r(S + 0x34, 1)[0], [(hex(a), b, c) for a, b, c in dr["fa70"][-2:]], hex(log["slot8"][-1])))
    # F5 Birth 播完 → 队尾推进体（真实 FUN_6f183970）弹到 Stand
    m.w32(0x6FBE3D70, 0)                      # 显式时刻通道归零（推进通道旗语义沿 E-0302 事实⑤；本例不推进钟）
    eax, _ = m.call(F_ENDED, ecx=S)
    sw2 = m.r32(S + 0x2C) & 0xFFFF
    d5, h5 = m.r(S + 0x34, 1)[0], m.r(S + 0x35, 1)[0]
    check(eax == 1 and sw2 == 0xFFFE and d5 == 1 and h5 == 1 and log["slot8"][-1] == 0xFFFFFFFF,
          "F5 队头（MainMenu Birth，非循环）播完·真实队尾推进体 FUN_6f183970：栈深 2→1、队头推进到 MainMenu Stand、序列字 0xfffe（待初始化）、通知槽 8(−1)（读数 eax=%x sw=%04x depth=%d head=%d s8 尾=%s）" % (
              eax, sw2, d5, h5, hex(log["slot8"][-1])))
    eax, _ = m.call(F_DRAW_TRAMP, args=(0, 0), edx=0, ecx=S)
    seq1 = m.r32(S + 0x2C) & 0xFFFF
    check(eax == 1 and seq1 == IDX["MainMenu Stand"] and log["slot8"][-1] == 6,
          "F5 再绘：从队头选序 ⇒ 序列字＝%d（MainMenu Stand 的媒体序号）、通知槽 8(6＝请求首 id)、模型置序 FUN_6f12fa70(模型, %d, …)——进场 Birth→Stand 接续在真实队列体上成立（读数 eax=%x sw=%04x s8 尾=%s）" % (
              IDX["MainMenu Stand"], IDX["MainMenu Stand"], eax, seq1, hex(log["slot8"][-1])))


def sec_core(r):
    m = r.m
    say("")
    say("G. 执行：三层序列核 FUN_6f2e9660 与接续回调 FUN_6f2aebe0（核、内容取件、回调登记、触发判定皆真实字节）")
    media = r.media
    glue = m.alloc(0x400)
    par = m.alloc(0x800)
    m.call(F_SCREEN_CTOR, ecx=par)                           # 帧构造的父对象须是真帧（M5 C2 同）；胶合字段在合成对象上
    sprites = {}
    for li in (1, 2):
        fr = m.alloc(0x400)
        m.call(F_SPRITE_CTOR, args=(par, 0, 0), ecx=fr)
        spr, _lg = mk_media_sprite(r, media)
        slot = m.alloc(4)
        m.w32(slot, spr)
        m.w32(fr + 0x174, 1, slot)
        m.w32(glue + 0x190 + 4 * li, fr)
        sprites[li] = spr
    m.w32(glue + 0x180, 2, 2)                                # [+0x180]=当前屏 2（MainMenu）、[+0x184]=2
    m.w32(G_GLUE, glue)
    check(m.call(F_GLUE_GET)[0] == glue, "G1 合成胶合单例经真实 getter 返回（[0x6fbe5384]）")
    cont = m.alloc(0x40)
    cvt = m.alloc(16)
    clog = []
    m.w32(cvt + 0xC, r.stub(lambda mm, ab: (clog.append(mm.r32(ab)), 1, 0)[1:]))
    m.w32(cont, cvt)
    ids = m.alloc(8)
    m.w32(ids, 6, 0)
    eax, esp = m.call(F_CORE, edx=ids, args=(2, 0, cont, 0x18), ecx=4)
    ret = x87_pop_f32(m)
    tl, tr = sprites[1], sprites[2]
    check(esp == STACK_RET and close(ret, 1.0) and m.r32(glue + 0x19C) == cont and m.r32(glue + 0x1A4) == 0x18
          and m.r32(glue + 0x1A0) == m.r32(glue + 0x180) == 2 and m.r32(tl + 0x6C) == F_CONT_CB and m.r32(tl + 0x70) == glue
          and m.r32(tr + 0x6C) == 0,
          "G2 真实核 FUN_6f2e9660(层 4, 个数 2, 旗 0, 接续, ids={6,0}, 附加 0x18)：对 TopLeft／TopRight 两层各取内容精灵并各跑一次真实请求体，"
          "返回两层时长的较大者 %.3f s（x87 栈顶）；接续三字段 [glue+0x19c]=接续对象、[+0x1a4]=附加 0x18、[+0x1a0]=[+0x180]=当前屏 2；"
          "接续回调经精灵槽 28（真实 FUN_6f1845d0：[+0x6c]=回调、[+0x70]=上下文）登记在时长较大（并列取先遍历）的 TopLeft 精灵上，TopRight 未登记" % ret)
    m.w32(glue + 0x184, cont)          # 预挂期望接续（门的比较对象；该字段唯一写方见 H3 的 FUN_6f29e8f0 钉值）
    eax, _ = m.call(F_CONT_CB, ecx=tl, edx=glue)
    check(eax == 1 and clog == [0x6FB69438] and m.r32(glue + 0x19C) == 0 and m.r32(glue + 0x1A4) == 0
          and m.r32(glue + 0x1A0) == 2 and m.r32(0x6FB69440) == 0x18 and m.r32(tl + 0x6C) == 0,
          "G3 真实接续回调 FUN_6f2aebe0(TopLeft 精灵, glue)——触发支（预挂 [glue+0x184]=接续对象后）：先注销槽 28（[精灵+0x6c]→0）；"
          "门＝[glue+0x19c]≠0 ∧ ＝[glue+0x184] ∧ [glue+0x1a0]≠0x11 ∧ ＝[glue+0x180] ⇒ 触发：[0x6fb69440]=附加 0x18、接续对象槽 3 被调一次（实参 0x6fb69438）、"
          "[glue+0x19c]／[+0x1a4] 清零（[+0x1a0] 触发支不写，保持登记值 2；「清为 0x11」只在不触发支）（读数 eax=%x clog=%s）" % (eax, [hex(x) for x in clog]))
    clog[:] = []
    m.call(F_CORE, edx=ids, args=(2, 0, cont, 0x18), ecx=4)              # 再登记（[glue+0x180] 仍＝2）
    x87_pop_f32(m)
    m.w32(glue + 0x184, cont)                                            # 再预挂
    m.w32(glue + 0x180, 0x11)                                            # 当前屏改为 ScoreScreen(0x11)
    eax, _ = m.call(F_CONT_CB, ecx=tl, edx=glue)
    check(eax == 1 and clog == [] and m.r32(glue + 0x19C) == 0 and m.r32(glue + 0x1A4) == 0 and m.r32(glue + 0x1A0) == 0x11,
          "G4 对照（不触发支）：预挂后把 [glue+0x180] 改为 0x11（ScoreScreen）再调回调 ⇒ 门第四判 [glue+0x1a0]=[+0x180]=0x11 判否 ⇒ 不触发（接续对象槽 3 零调用），三字段仍清为 {0, 0, 0x11}（读数 eax=%x clog=%s）" % (eax, clog))


def core_site_args(b, site):
    """站点实参回溯（M7 site_args 同式）：先「自 int3×4 边界入口线性解码到站（不在 ret 停）」；解码未恰好落在站点上时，
    退化为「最长一致解码链」（自站点前最多 0x200 字节内的每个起点尝试，取恰达站点的最长链）。
    返回 (层, pushes, ids) 或 None。"""
    k = b.off(site)
    while k > 4 and not (b.data[k - 4:k] == b"\xcc\xcc\xcc\xcc" and b.data[k] != 0xCC):
        k -= 1
    start = b.off2va(k)
    body = b.func(start, cap=site - start + 8, stop_at_ret=False)
    end_of_last = None
    chain = []
    for a, n, t in body:
        if a >= site:
            break
        chain.append((a, t))
        end_of_last = a + n
    if end_of_last != site:
        chain = []          # 线性解码跨过站点（字节被更长指令吞掉）⇒ 走最长一致链回退
    if not chain:
        so, best = b.off(site), None
        for s in range(so - 0x200, so):
            a0 = b.off2va(s)
            if a0 is None:
                continue
            lst = []
            a = s
            while a < so:
                ins = next(b.md.disasm(b.data[a:so + 8], b.off2va(a)), None)
                if ins is None:
                    lst = None
                    break
                lst.append((ins.address, ("%s %s" % (ins.mnemonic, ins.op_str)).strip()))
                a += ins.size
                if a == so:
                    if best is None or len(lst) > len(best):
                        best = lst
                    break
            if lst is None:
                continue
        chain = [(a, t) for a, t in (best or [])]
    if not chain:
        return None
    last = max([i for i, (_a, t) in enumerate(chain) if t.startswith(("call 0x6f2e9660", "call 0x6f186590"))] or [-1])
    tail = chain[last + 1:]
    layer = None
    for _a, t in chain:                      # 层号可能在上一次调用之前编组：全链取最后一个 mov ecx, imm
        if t.startswith("mov ecx, "):
            try:
                layer = int(t.split(", ")[1], 0)
            except ValueError:
                pass
    pushes = [t.split(", ")[-1] for _a, t in tail if t.startswith("push")]
    lea_d = None
    for _a, t in tail:
        if t.startswith("lea edx, [ebp"):
            try:
                body = t.split("ebp", 1)[1].rstrip("]").replace(" ", "")
                sign = -1 if body.startswith("-") else 1
                lea_d = sign * int(body.lstrip("+-"), 16)
            except Exception:
                lea_d = None
    ids = []
    if lea_d is not None:
        for _a, t in tail:
            if not t.startswith("mov dword ptr [ebp"):
                continue
            try:
                disp = t[len("mov dword ptr [ebp"):].split("]")[0].replace(" ", "")
                sign = -1 if disp.startswith("-") else 1
                d = sign * int(disp.lstrip("+-"), 16)
                v = int(t.rsplit(", ", 1)[1], 0)
            except ValueError:
                continue
            if d in (lea_d, lea_d + 4) and v not in ids:
                ids.append(v)
    return layer, pushes, ids


def sec_screens(b):
    say("")
    say("H. 静态：CMainMenu 虚表槽位（未决④）与全部核调用站的逐屏参数（未决⑤ 铺底）")
    hit = None
    for va, sec in b.ptrs(F_MM_VIRT):
        if sec != ".rdata":
            continue
        for back in range(0, 1024, 4):
            cand = va - back
            try:
                rtti_ptr = b.word(cand - 4)
                if not (0x6F000000 <= rtti_ptr < 0x6FCD0000):
                    continue
                col = b.word(rtti_ptr + 0xC)
                name = b.cstr(col + 8, 64)
            except Exception:
                continue
            if ".?AV" in name:
                hit = (cand, name, (va - cand) // 4)
                break
        if hit:
            break
    ok = hit is not None and hit[0] == 0x6F983C90 and hit[1] == ".?AVCMainMenu@@" and hit[2] == 30 and b.word(0x6F983D08) == F_MM_VIRT
    check(ok, "H1 0x6f2d7c70＝CMainMenu 虚表（基址 0x6f983c90，[虚表−4]＝RTTI 定位符 0x6fa81640 ⇒ .?AVCMainMenu@@）的槽 30（0x6f983d08＝基址+120＝+0x78）——E-0166 槽表对账归档主")
    w184 = [(site, modrm) for site, modrm in
            [(b.t_lo + k, b.text[k + 1]) for k in range(len(b.text) - 6)
             if b.text[k] == 0x89 and (b.text[k + 1] & 0xC7) == 0x80 and struct.unpack_from("<I", b.text, k + 2)[0] == 0x184]]
    pins(b, 0x6F29E8F0, {0x6F29E968: "mov eax, dword ptr [ebp + 0x10]", 0x6F29E96B: "mov dword ptr [ecx + 0x180], eax",
                         0x6F29E976: "mov ecx, dword ptr [ebp + 0x14]", 0x6F29E979: "mov dword ptr [eax + 0x184], ecx"},
          "H3 [glue+0x184]（接续门的预挂比较对象）的全 .text 写站唯一＝FUN_6f29e8f0（0x6f29e979）：与 [glue+0x180] 同站成对写（栈参 +0x10/+0x14）；"
          "核 FUN_6f2e9660 与回调 FUN_6f2aebe0 体内零对该字段的写站——预挂由屏机制侧完成（宿主归属不在本窗范围）")
    check(len(w184) == 1 and w184[0][0] == 0x6F29E979, "H3 对照：disp32==0x184 的写形（mov [reg+0x184], reg）全 .text 恰 1 站")
    rows = []
    for site, kind in b.callers(F_CORE):
        if kind != "call":
            continue
        got = core_site_args(b, site)
        rows.append((site, got))
    got_rows = [(s, g) for s, g in rows if g]
    check(len(rows) == 90 and len(got_rows) == 90,
          "H2 FUN_6f2e9660 的 E8 调用站恰 90，全部 90 站回溯出（层, push 尾窗, ids）（int3×4 边界入口；个别站层号取全链最后一个 mov ecx, imm）")
    by_screen = {}
    for site, g in got_rows:
        layer, pushes, ids = g
        for w in sorted(set(x for x in ids if x >= 5)):
            by_screen.setdefault(w, []).append((site, layer, pushes[-2:], sorted(ids)))
    GL = {i: w for i, w in enumerate(GLUE_WORDS)}
    for w in (15, 24, 25):
        rows_w = by_screen.get(w, [])
        ent = [r for r in rows_w if r[2] and r[2][0] == "push 0"]
        std = [r for r in rows_w if r[2] and r[2][0] == "push 1"]
        check(bool(ent) and bool(std) and all(r[1] in (1, 2, 4) for r in rows_w),
              "H2 %s屏（%s=0x%x）：核站 %d 处，其中进场（首 push＝旗 0）%d、驻留（首 push＝旗 1）%d；层号 ∈ {1,2,4}（单层站层号＝该屏动画的角层归属：RealmSelection 用 Background(1)、MainCancelPanel 用 TopLeft(2)、Options 两路并存）——全表见摘要尾" % (
                  GL[w].capitalize(), GL[w], w, len(rows_w), len(ent), len(std)))
    dist = {GL[w]: len(rs) for w, rs in by_screen.items()}
    say("    各屏词的核站计数（可解码 80 站）：%s（共 %d 站含屏词）" % (
        "，".join("%s×%d" % kv for kv in sorted(dist.items())), sum(dist.values())))
    for site, g in sorted(got_rows):
        layer, pushes, ids = g
        words = "，".join(GL[x] for x in sorted(set(i for i in ids if i >= 5))) or "—"
        say("    0x%08x 层=%s push尾=%s ids=%s（屏词：%s）" % (site, layer if layer is not None else "?", pushes[-2:], ids, words))
    for site, g in rows:
        if g is None:
            say("    0x%08x 未解码" % site)


def main(install_root, dst):
    game = os.path.join(install_root, "Game.dll")
    storm = os.path.join(install_root, "Storm.dll")
    war3 = os.path.join(install_root, "War3.exe")
    gb, sb, wb = Bin(game), Bin(storm), Bin(war3)
    sec_identity(install_root, gb, sb, wb)
    sec_static(gb, sb, wb)
    r = Rig(game, storm)
    r.corpus_root = install_root
    r.TG = None
    sec_pointer(r)
    sec_shell(r)
    if r.TG is None:
        r.TG = r.m.call(F_GLUE_TABLE)[0]
    corp = load_corpus(install_root)["TopRightPanel-Expansion"]
    r.media, _recs = build_media(r, synth_model(r, corp["seqs"]), r.TG)
    sec_slot58(r)
    sec_request(r)
    sec_core(r)
    sec_screens(gb)
    say("")
    say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))
    text = "\n".join(OUT) + "\n"
    if COUNT[1] == 0 and dst:
        open(dst, "wb").write(text.encode("utf-8"))
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stdout.write(text if COUNT[1] == 0 else "断言有失败，摘要不落盘（见上）\n")
    return COUNT[1] == 0


if __name__ == "__main__":
    root = sys.argv[1] if len(sys.argv) > 1 else os.path.normpath(os.path.join(HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone"))
    sys.exit(0 if main(root, sys.argv[2] if len(sys.argv) > 2 else None) else 1)
