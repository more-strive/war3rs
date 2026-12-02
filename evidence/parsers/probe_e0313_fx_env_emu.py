#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313_fx_env_emu.py — E-0313 昼夜/天空・天气/闪电/特效・图像/漂浮文字/地面贴花 真字节执行台探针（uc_emu32）

Game.dll 真实字节在 unicorn 上执行目标 native 入口与其内层核；只对「本窗范围外的子系统」
（JASS 串表、SLK 单元访问器、模型装载、纹理装载、UI 帧、域解析、句柄表）装替身/记录桩，桩清单逐节列在摘要里。
每节带独立的整数/IEEE 参考模型对拍；读数与模型不符即 FAIL。

用法：
  python -I evidence/parsers/probe_e0313_fx_env_emu.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313-fx-env-emu.txt（确定性输出，双跑同哈希）。
"""
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import uc_emu32 as UC  # noqa: E402
from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313-fx-env-emu.txt")
xr = UC.xr
STUB_BASE = 0x21000000  # 合成桩页（每桩一字节 ret；函数钩子在桩地址触发）
STUB_STEP = 16
HOST_PTR = 0x6FBE4238
MISC_GETTER = 0x6F02A4B0
STR_ACCESS = 0x6F0516F0


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def flt(b):
    return struct.unpack("<f", struct.pack("<I", b & 0xFFFFFFFF))[0]


def cvttss2si(b):
    """cvttss2si r32 的整数结果：NaN/越界 → 0x80000000（整数不定值），否则向零截断。"""
    v = flt(b)
    if v != v or v >= 2147483648.0 or v < -2147483648.0:
        return -2147483648
    return int(v)  # int() 向零截断


class Rig:
    """执行台：SEH 零页＋引擎分配器替身（#401/#403/#405）＋静态 cell 初始化＋桩/钩子工具。"""

    def __init__(self):
        self.m = UC.Machine(GAME)
        mu = self.m.mu
        mu.mem_map(0, 0x1000)
        mu.mem_map(STUB_BASE, 0x10000)
        mu.mem_write(STUB_BASE, b"\xc3" * 0x10000)
        self.nstub = 0
        names = {slot: (d, n) for d, n, slot, _ in self.m.imports}

        def tslot(va):
            assert self.m.r(va, 2) == b"\xff\x25", hex(va)
            return self.m.r32(va + 2)

        self.m.install_engine_alloc(names[tslot(0x6F120628)], names[tslot(0x6F1205CE)])
        realloc = names[tslot(0x6F12062E)]
        assert realloc == ("Storm.dll", "#405"), realloc

        def _realloc(mm, ab):
            old, size = mm.r32(ab), mm.r32(ab + 4)
            p = mm.alloc(size)
            if old:
                mm.mu.mem_write(p, bytes(mm.mu.mem_read(old, size)))
            return 5, p

        self.m.set_import(realloc, _realloc)
        self.m.set_import(("MSVCR120.dll", "isdigit"), lambda mm, ab: (0, 1 if 0x30 <= (mm.r32(ab) & 0xFF) <= 0x39 else 0))
        self.jass = {0: 0}
        self.run_thunks()

    def run_thunks(self):
        """执行 .text 首部静态初始化 thunk（mov edx,imm32; mov ecx,cell; jmp FUN_6f053b90＝Float(int)），先例 probe_e0250h_walk_emu。"""
        found = set()
        m = self.m
        for lo, hi in ((0x6F001A00, 0x6F001E80), (0x6F003400, 0x6F0039A0), (0x6F006E00, 0x6F006F80)):
            data = bytes(m.mu.mem_read(lo, hi - lo))
            for mm in re.finditer(rb"\xba(.{4})\xb9(.{4})\xe9", data, re.S):
                found.add((lo + mm.start(), struct.unpack("<i", mm.group(1))[0], struct.unpack("<I", mm.group(2))[0]))
        for va, _imm, _cell in sorted(found):
            self.call(va, max_insns=2000)
        self.call(0x6F944720, max_insns=200000)
        return sorted(found)

    # ---------- 调用与内存 ----------
    def call(self, entry, args=(), ecx=None, edx=None, max_insns=8000000):
        return self.m.call(entry, args=args, ecx=ecx, edx=edx, max_insns=max_insns)[0]

    def alloc(self, size):
        return self.m.alloc(size)

    def cstr(self, s):
        b = s.encode("ascii") + b"\0"
        p = self.m.alloc(len(b))
        self.m.w(p, b)
        return p

    def fcell(self, v):
        p = self.m.alloc(4)
        self.m.wf(p, v)
        return p

    def readcstr(self, va, n=64):
        return bytes(self.m.mu.mem_read(va, n)).split(b"\0", 1)[0].decode("ascii", "replace")

    def reg(self, name):
        return self.m.mu.reg_read(getattr(xr, "UC_X86_REG_" + name))

    # ---------- 钩子 ----------
    def hook(self, addr, fn):
        self.m.add_func_hook(addr, fn)

    def new_stub(self, fn):
        addr = STUB_BASE + STUB_STEP * self.nstub
        self.nstub += 1
        self.hook(addr, fn)
        return addr

    def stub(self, addr, ret=0, argc=0, log=None, name=None, fn=None):
        """替身：记录 (name, ecx, edx, [栈参…]) 到 log，返回固定值；fn 给定时以 fn 为桩体。"""
        def body(mm, ab):
            args = [mm.r32(ab + 4 * k) for k in range(argc)]
            if log is not None:
                log.append((name, mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX), args))
            return argc, ret
        self.hook(addr, fn if fn is not None else body)

    def vtable(self, slots, name="vt"):
        """合成虚表：slots={index: fn(machine,argbase)->(argc,eax) 或 真实函数地址}；未列槽位＝报错桩；返回虚表地址。"""
        n = max(slots) + 24 if slots else 24
        vt = self.m.alloc(4 * n)

        def mk(idx):
            def fn(mm, ab):
                raise UC.EmuError("意外虚调用 %s 槽 %d（返回地址 0x%08x）" % (name, idx, mm.r32(ab - 4)))
            return fn

        for i in range(n):
            s = slots.get(i)
            if s is None:
                self.m.w32(vt + 4 * i, self.new_stub(mk(i)))
            elif callable(s):
                self.m.w32(vt + 4 * i, self.new_stub(s))
            else:
                self.m.w32(vt + 4 * i, s)
        return vt

    def vlog(self, offs, log, name="vt", argc=0, ret=0):
        """记录型虚表：offs=字节偏移列表；每槽记录 (name, 字节偏移, ecx, edx, args)，返回 ret。"""
        table = {}
        for off in offs:
            def fn(mm, ab, _off=off):
                args = [mm.r32(ab + 4 * k) for k in range(argc)]
                log.append((name, _off, mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX), args))
                return argc, ret
            table[off // 4] = fn
        return self.vtable(table, name)

    def site_skip(self, addr, skip, fn=None):
        """站点钩子：在 addr 的指令执行前拦截，记录后把 EIP 推进 skip 字节（用于跳过 x87 返回的调用及其后的 fstp）。"""
        def h(mm):
            if fn is not None:
                fn(mm)
            mm.mu.reg_write(xr.UC_X86_REG_EIP, addr + skip)
        self.m.add_site_hook(addr, h)

    def stack_arg(self, k):
        """站点钩子里读「调用站尚未执行的 call」处的第 k 个栈参（esp+4k）。"""
        esp = self.reg("ESP")
        return self.m.r32(esp + 4 * k)

    # ---------- JASS 串表替身 ----------
    def str_id(self, s):
        i = len(self.jass) + 1
        self.jass[i] = self.cstr(s)
        return i

    def hook_strings(self, log=None):
        """FUN_6f0516f0(ecx=串 id)->cstr：id 0→0；其余查本台串表。"""
        rig = self

        def fn(mm, ab):
            sid = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            if log is not None:
                log.append(sid)
            return 0, rig.jass[sid]
        self.hook(STR_ACCESS, fn)


def _s32(x):
    x &= 0xFFFFFFFF
    return x - (1 << 32) if x & 0x80000000 else x


def _smant(x):
    """带符号 25 位尾数：((m|0x800000)<<1)，负数取二补。"""
    m = ((x & 0x7FFFFF) | 0x800000) << 1
    return -m if x & 0x80000000 else m


def soft_add_model(x, y):
    """FUN_6f0529d0(ecx=&out, edx=&X, 栈=&Y) 加法的整数模型：对齐右移与规格化右移均为算术移位（截断，无舍入位）。
    expX==0→Y；expY==0→X；expY-expX>=23→Y；expX-expY>=23→X；指数基＝较大者。"""
    ex, ey = x & 0x7F800000, y & 0x7F800000
    if ex == 0:
        return y
    if ey == 0:
        return x
    mx, my = _smant(x), _smant(y)
    d = _s32(ey - ex)
    if d > 0:
        if d >= 0x0B800000:
            return y
        mx >>= d >> 23
        base = ey
    elif d <= -0x0B800000:
        return x
    else:
        my >>= ((ex - ey) >> 23)
        base = ex
    s = mx + my
    if s == 0:
        return 0
    sign = 0x80000000 if s < 0 else 0
    s = abs(s)
    clz = 32 - s.bit_length()
    edx = 8 - clz
    s = (s >> edx) if edx >= 0 else (s << (-edx))
    out = (_s32(edx - 1) & 0x7FFFFF) << 23
    out = (out + base + (s & 0x7FFFFF)) & 0xFFFFFFFF
    return (out | sign) & 0xFFFFFFFF


def soft_sub_model(a, b):
    """FUN_6f0528b0(ecx=&out, edx=&A, 栈=&B)：A + (B^0x80000000)。"""
    return soft_add_model(a, b ^ 0x80000000)


def soft_mul_model(a, b):
    """FUN_6f0527e0(ecx=&out, edx=&A, 栈=&B) 乘法的整数模型：(m|0x800000)<<8 无符号 32 位相乘，高 32 位按首位右移后 >>7 取尾数（截断，无舍入位）。"""
    sg = (a ^ b) & 0x80000000
    ea, eb = a & 0x7F800000, b & 0x7F800000
    ma, mb = a & 0x7FFFFF, b & 0x7FFFFF
    if ma == 0 or mb == 0:
        if ea == 0 or eb == 0:
            return 0
        v = _s32(ea + eb + 0xC0800000)
        if v < 0x800000:
            return 0
        return (v | mb | ma | sg) & 0xFFFFFFFF
    prod = ((((mb | 0xFF800000) << 8) & 0xFFFFFFFF) * (((ma | 0xFF800000) << 8) & 0xFFFFFFFF))
    hi = prod >> 32
    top = hi >> 31
    mant = ((hi >> top) >> 7) & 0x7FFFFF
    esi = _s32(ea - 0x3F800000 + eb)
    if _s32(esi - 0x800000) < 0:  # 下溢门按未加进位的指数和判（lea eax,[esi-0x800000]）
        return 0
    return (mant | ((esi + (top << 23)) & 0xFFFFFFFF) | sg) & 0xFFFFFFFF


def recip_model(pe, b):
    """FUN_6f053ff0(ecx=&out, edx=&b) 近似倒数的整数模型：
    idx=m>>13；ecx=(((m<<19)>>13 | m<<19)>>13) | m<<19（低位重复的插值分数）；
    hi=((T[idx]-T[idx+1])×ecx)>>32；r=T[idx]-hi-exp+0x7e800000；r>=0x800000 才输出 sign|r，否则 0。"""
    m = b & 0x7FFFFF
    idx = m >> 13
    esi = (m << 19) & 0xFFFFFFFF
    ecx = (((((esi >> 13) | esi) & 0xFFFFFFFF) >> 13) | esi) & 0xFFFFFFFF
    t0 = pe.u32(0x6F952FC0 + 4 * idx)
    t1 = pe.u32(0x6F952FC4 + 4 * idx)
    hi = ((((t0 - t1) & 0xFFFFFFFF) * ecx) >> 32) & 0xFFFFFFFF
    edi = (t0 - hi - (b & 0x7F800000) + 0x7E800000) & 0xFFFFFFFF
    if _s32(edi - 0x800000) < 0:
        return 0
    return ((b & 0x80000000) | edi) & 0xFFFFFFFF


def fdiv_model(pe, a_bits, b_bits):
    """FUN_6f052af0 除法的整数模型：位同→1.0f；否则 a×recip(b)（引擎乘法整数模型）。"""
    if a_bits == b_bits:
        return 0x3F800000
    return soft_mul_model(a_bits, recip_model(pe, b_bits))


def ulp_dist(x, y):
    """两个同号 f32 位型的 ulp 距离（按位序）；异号返回 -1。"""
    if (x & 0x80000000) != (y & 0x80000000):
        return -1
    return abs((x & 0x7FFFFFFF) - (y & 0x7FFFFFFF))


MISC_KEYS = {}  # key -> float bits（各节按场景改写）


def cstr_at(mm, va, n=64):
    """从 Machine 读 NUL 结尾 ASCII 串。"""
    return bytes(mm.mu.mem_read(va, n)).split(b"\0", 1)[0].decode("ascii", "replace")


def hook_misc(r, log):
    """FUN_6f02a4b0(ecx=&out, edx=section cstr, 栈：key cstr, 0)＝「Misc」段浮点读：按 key 写回 MISC_KEYS 值并记录 (section, key, 写出值)。"""
    def fn(m, ab):
        sec, key = cstr_at(m, m.mu.reg_read(xr.UC_X86_REG_EDX)), cstr_at(m, m.r32(ab))
        val = MISC_KEYS.get(key, 0xDEADBEEF)
        m.w32(m.mu.reg_read(xr.UC_X86_REG_ECX), val)
        log.append((sec, key, val))
        return 2, 0
    r.hook(MISC_GETTER, fn)


def clamp_bits(vb, lob, hib):
    """引擎钳制序（COMISS 两步：lo>v→lo；再 v>hi→hi；无序比较不取）。"""
    v, lo, hi = flt(vb), flt(lob), flt(hib)
    if lo > v:
        v = lo
    if v > hi:
        v = hi
    return bits(v)


def fval(v, lo, lob, hib):
    """lo/hib 为 None 表示无界。"""
    if lob is None:
        return bits(v)
    return clamp_bits(bits(v), lob, hib)


def image_slot(r, world, h):
    """图像槽记录地址：数组=[世界+0x2cc]，步长 0xa0（数组扩容会搬家，每次现取）。"""
    return r.m.r32(world + 0x2CC) + 0xA0 * h


def section_d_img(pe, r, out, chk):
    """D1 图像 10 native（独立 Rig）。"""
    m = r.m
    lines = out
    world = r.alloc(0x2300)  # 世界单例壳（真体 FUN_6f70be00 0x22f0 B；图像表头 +0x2c4、数组指针 +0x2cc、纹理注册表 +0x2d4）
    m.w32(0x6FBEE158, world)
    slogs = []
    r.hook_strings(slogs)
    ss = []
    storm_str_hooks(r, ss)
    reg_lookups = []

    def _regfind(mm, ab):  # FUN_6f732e50(ecx=&注册表, 栈=&路径)->条目（替身：恒未命中；真体不弹栈参，调用方 FUN_6f73ca20 靠 mov esp,ebp 复位）
        reg_lookups.append(cstr_at(mm, mm.r32(ab)))
        return 0, 0
    r.hook(0x6F732E50, _regfind)

    def _regnew(mm, ab):  # FUN_6f72c1b0(ecx=注册表, 栈=&路径, 名, 0, 0) ret 0x10 → 新条目（+0=名、+0x14=&路径 → 其后比较相等走短路径；ECX=&路径）
        e = r.alloc(0x20)
        m.w32(e, mm.r32(ab + 4), 0, 0, 0, mm.r32(ab))
        mm.mu.reg_write(xr.UC_X86_REG_ECX, mm.r32(ab))
        return 4, e
    r.hook(0x6F72C1B0, _regnew)
    tex_loads = []
    fail_names = {"bad"}

    def _texload(mm, ab):  # FUN_6f6fe6d0(ecx=&路径, edx=&旗, 栈=extra, 1) ret 0x10：纹理装载替身（名 bad → 失败）
        path = cstr_at(mm, mm.mu.reg_read(xr.UC_X86_REG_ECX))
        fl = mm.r32(mm.mu.reg_read(xr.UC_X86_REG_EDX))
        tex_loads.append((path, fl, mm.r32(ab), mm.r32(ab + 4)))
        mm.w32(mm.mu.reg_read(xr.UC_X86_REG_EDX), fl | 5)
        return 2, 0 if path.split("\\")[-1].split(".")[0] in fail_names else 0x999
    r.hook(0x6F6FE6D0, _texload)
    tex_ref, tex_rel = [], []

    def _texref(mm, ab):  # FUN_6f04f200(ecx=纹理)（调用站 add esp,4 传 0）
        tex_ref.append(mm.mu.reg_read(xr.UC_X86_REG_ECX))
        return 0, 0x777 if mm.mu.reg_read(xr.UC_X86_REG_ECX) else 0
    r.hook(0x6F04F200, _texref)
    r.stub(0x6F04F1A0, 0, 0, tex_rel, "release")
    K = m.rf(0x6FA580CC)
    lines.append("\n## D1 图像 10 native（CreateImage 0x6f1de160→FUN_6f76d400→FUN_6f713250／FUN_6f73ca20／FUN_6f7176c0、setters→FUN_6f73c7c0..cbe0/ddc0、DestroyImage→FUN_6f736750 全链真字节；"
                 "世界单例为壳；纹理注册表/装载/引用释放与 Storm 串函数为替身；图像条目 0xa0 B ctor FUN_6f70d8e0、数组扩容 FUN_6f734a80、网格数组助手均为真体）")
    names = {k: r.str_id(v) for k, v in (("shad", "Shadow001"), ("img", "ReplaceableTextures\\Splats\\Force01"), ("bad", "bad"))}
    F = r.fcell
    hdr = lambda: m.r32(world + 0x2C4, 4)  # noqa: E731  表头 {容量, 计数, 数组, 增量}
    flags = lambda h: m.r32(image_slot(r, world, h) + 4)  # noqa: E731

    def create(key, size=(256.0, 256.0, 64.0), pos=(100.0, 200.0, 7.5), org=(0.0, 0.0, 0.0), typ=0):
        return r.call(0x6F1DE160, args=(names[key], F(size[0]), F(size[1]), F(size[2]), F(pos[0]), F(pos[1]), F(pos[2]), F(org[0]), F(org[1]), F(org[2]), typ))

    h0 = create("shad", typ=0)
    rec0 = image_slot(r, world, 0)
    a = m.r32(rec0, 3)
    b = m.rf(rec0 + 0xC, 3)
    c = m.rf(rec0 + 0x18, 2) + m.rf(rec0 + 0x20, 2)
    d = m.r32(rec0 + 0x28, 2)
    e = m.r32(rec0 + 0x48, 2)
    ok = (h0 == 0 and hdr()[:3] == [1, 1, m.r32(world + 0x2CC)] and a == [0, 0xB, 0] and b == [100.0, 200.0, 7.5] and c == [0.0, 0.0, 256.0, 256.0]
          and d == [2 - cvttss2si(bits(f32(256.0 * K)))] * 2 and e == [m.r32(0x6FB6A508), 0x777]
          and tex_loads == [("ReplaceableTextures\\Shadows\\Shadow001", 1, 0, 1)] and reg_lookups == ["ReplaceableTextures\\Shadows\\Shadow001"]
          and ss[:3] == [("copy", "Shadow001"), ("copy", "ReplaceableTextures\\Shadows\\"), ("cat", "ReplaceableTextures\\Shadows\\Shadow001")])
    chk("d1_create_image_shadow", ok, "h0=%d hdr=%s a=%s b=%s c=%s d=%s e=%s K=%r tex=%s ss=%s reg=%s cond=%s" % (
        h0, [hex(v) for v in hdr()], a, b, c, d, [hex(v) for v in e], K, tex_loads, ss[:4], reg_lookups,
        [h0 == 0, hdr()[:3] == [1, 1, m.r32(world + 0x2CC)], a == [0, 0xB, 0], b == [100.0, 200.0, 7.5], c == [0.0, 0.0, 256.0, 256.0], d == [2 - cvttss2si(bits(f32(256.0 * K)))] * 2,
         e == [m.r32(0x6FB6A508), 0x777], tex_loads == [(R"ReplaceableTextures\Shadows\Shadow001", 1, 0, 1)], reg_lookups == [R"ReplaceableTextures\Shadows\Shadow001"],
         ss[:3] == [("copy", "Shadow001"), ("copy", "ReplaceableTextures\\Shadows\\"), ("cat", R"ReplaceableTextures\Shadows\Shadow001")]]))
    lines.append("  CreateImage(file,sizeX,sizeY,sizeZ,posX,posY,posZ,originX,originY,originZ,imageType) → 句柄=槽号（−1=失败/空）；记录 0xa0 B：+0 imageType、+4 位域（ctor 后写 2＝位1 可见；置位位置后|=8 脏位；成功后|=1 占用 → 初值 0xb）、"
                 "+0xc..0x14 位置 vec3、+0x18/+0x1c origin(x,y)、+0x20/+0x24 size(x,y)（**sizeZ 与 originZ 不入记录**）、+0x28/+0x2c=2−trunc(size×%r)（SSE；网格细分数，FUN_6f7176c0 另建顶点/索引数组 +0x50/+0x60/+0x70/+0x90..0x98）、"
                 "+0x48 颜色=[0x6fb6a508](运行期 0xffffffff)、+0x4c 纹理引用=%s" % (K, ok))
    lines.append("  纹理路径（FUN_6f73ca20）：先 Storm #501 把 file 拷入路径缓冲；imageType==0 再改为「ReplaceableTextures\\Shadows\\」+file（#501/#503），否则即 file；"
                 "注册表 [世界+0x2d4] 查 FUN_6f732e50，未命中则 Storm #590 复制名并 FUN_6f72c1b0 建条目；装载旗=(旗&~0x3e)|1（type 4 → 2），FUN_6f6fe6d0(&路径,&旗,([0x6fbed448]!=0&&type==4)?1:0,1)")
    tex_loads.clear()
    reg_lookups.clear()
    ss.clear()
    h1 = create("img", size=(512.0, 128.0, 1.0), pos=(-5.0, 6.0, 0.0), org=(1.0, 2.0, 3.0), typ=2)
    h2 = create("bad", typ=0)
    h3 = create("img", size=(100.0, 100.0, 0.0), typ=4)
    r1, r2 = image_slot(r, world, 1), image_slot(r, world, 2)
    ok = (h1 == 1 and h2 == 0xFFFFFFFF and h3 == 2 and hdr() == [4, 3, m.r32(world + 0x2CC), 0]
          and m.r32(r1, 2) == [2, 0xB] and m.rf(r1 + 0x18, 4) == [1.0, 2.0, 512.0, 128.0] and m.rf(r1 + 0xC, 3) == [-5.0, 6.0, 0.0] and m.r32(r1 + 0x28, 2) == [6, 3]
          and m.r32(r2, 2) == [4, 0xB] and m.r32(r2 + 0x4C) == 0x777 and m.rf(r2 + 0x18, 2) == [0.0, 0.0] and m.rf(r2 + 0x20, 2) == [100.0, 100.0]
          and tex_loads == [("ReplaceableTextures\\Splats\\Force01", 1, 0, 1), ("ReplaceableTextures\\Shadows\\bad", 1, 0, 1), ("ReplaceableTextures\\Splats\\Force01", 2, 0, 1)])
    chk("d1_create_image_types_fail", ok, "h=%s hdr=%s r1=%s r2=%s d1=%s tex=%s cond=%s" % (
        (h1, h2, h3), [hex(v) for v in hdr()], m.r32(r1, 2), m.r32(r2, 2), m.r32(r1 + 0x28, 2), tex_loads,
        [h1 == 1 and h2 == 0xFFFFFFFF and h3 == 2, hdr() == [4, 3, m.r32(world + 0x2CC), 0], m.r32(r1, 2) == [2, 0xB], m.rf(r1 + 0x18, 4), m.rf(r1 + 0xC, 3), m.r32(r1 + 0x28, 2),
         m.r32(r2, 2) == [4, 0xB], hex(m.r32(r2 + 0x4C)), m.rf(r2 + 0x18, 2), m.rf(r2 + 0x20, 2)]))
    lines.append("  扩容：表头 {+0 容量,+4 计数,+8 数组,+0xc 增量} 在 +0x2c4；容量按 2 的幂增长（1→2→4→8…；n<8 时增量取 ≤n 的最高 2 幂且不写回，n≥8 时增量字段=8），无固定上限=%s" % ok)
    lines.append("  纹理装载失败 → 返 −1：该槽已占序号（计数照加）但位域停在 2（占用位 0）、+0x4c=0、位置/网格未写 → **下一次 CreateImage 立即复用此槽**（本例 type 4 的图像得到句柄 2）；size 512/128/100 → 细分 6/3/2（2+size/128）")
    tex_loads.clear()
    tex_rel.clear()
    r.call(0x6F1DF660, args=(h1,))
    a = flags(h1) == 0xA and m.r32(image_slot(r, world, h1) + 0x4C) == 0 and [(n, a) for n, a, _d, _x in tex_rel] == [("release", 0x777)] and m.r32(image_slot(r, world, h1) + 0x48) == m.r32(0x6FB6A508)
    h4 = create("shad", typ=0)
    b = h4 == 1 and m.r32(image_slot(r, world, 1), 2) == [0, 0xB] and m.r32(image_slot(r, world, 1) + 0x4C) == 0x777 and m.rf(image_slot(r, world, 1) + 0x18, 4) == [0.0, 0.0, 256.0, 256.0]
    h5 = create("img", typ=2)
    c = h5 == 3 and m.r32(image_slot(r, world, 3), 2) == [2, 0xB] and hdr()[1] == 4
    chk("d1_destroy_reuse", a and b and c, "%s %s %s h4=%d h5=%d" % (a, b, c, h4, h5))
    lines.append("  DestroyImage(h)→FUN_6f736750：释放纹理引用（rec+0x4c→FUN_6f04f1a0，清 0）、位域 &= ~1（0xb→0xa）；其余字段与可见位不动=%s；"
                 "CreateImage 取「首个占用位为 0 的槽」（FUN_6f713250 线性扫描）→ 句柄 1 被复用；全满时追加新槽（本例得 3）=%s" % (a, b and c))
    # setters
    r.call(0x6F1F5A20, args=(h0, F(11.0), F(22.0), F(33.0)))
    a = m.rf(image_slot(r, world, h0) + 0xC, 3) == [11.0, 22.0, 33.0] and flags(h0) == 0xB
    r.call(0x6F1F59F0, args=(h0, 1, F(500.0)))
    b = flags(h0) == 0x1B and m.rf(image_slot(r, world, h0) + 8) == 500.0
    r.call(0x6F1F59F0, args=(h0, 0, F(501.0)))
    b2 = flags(h0) == 0xB and m.rf(image_slot(r, world, h0) + 8) == 501.0
    r.call(0x6F1F59B0, args=(h0, 0x1AA, 0x2BB, 0x3CC, 0x4DD))
    c = m.r32(image_slot(r, world, h0) + 0x48) == ((0xDD << 24) | (0xAA << 16) | (0xBB << 8) | 0xCC) and flags(h0) == 0xB
    r.call(0x6F1F5A60, args=(h0, 1))
    d = flags(h0) == 0x2B
    r.call(0x6F1F5A80, args=(h0, 1))
    e = flags(h0) == 0x6B
    r.call(0x6F1F5AA0, args=(h0, 7))
    f = m.r32(image_slot(r, world, h0), 2) == [7, 0x6B]
    r.call(0x6F1F7E00, args=(h0, 0))
    g = flags(h0) == 0x69
    r.call(0x6F1F7E00, args=(h0, 1))
    g2 = flags(h0) == 0x6B
    chk("d1_image_setters", a and b and b2 and c and d and e and f and g and g2, "%s %s %s %s %s %s %s %s %s flags=%x" % (a, b, b2, c, d, e, f, g, g2, flags(h0)))
    lines.append("  SetImagePosition(h,x,y,z)：rec+0xc..0x14:=vec3、位域|=8（脏）；SetImageConstantHeight(h,flag,height)：位 4(0x10):=flag、rec+8:=height、脏；SetImageColor(h,r,g,b,a)：rec+0x48:=a<<24|r<<16|g<<8|b（各取低字节，**不置脏**）；"
                 "SetImageRender：位 5（0x20）；SetImageRenderAlways：位 6（0x40）；SetImageType：rec+0:=type（不置脏）；ShowImage：位 1（0x2）=flag（不置脏）=%s" % (a and b and b2 and c and d and e and f and g and g2))
    # SetImageAboveWater：第二段旗取自 native 第 3 个栈槽
    flags_log = []
    for slot3 in (0, 1):
        for flag in (0, 1):
            r.call(0x6F1F5990, args=(h0, flag, slot3))  # 第 3 参＝模拟 native 栈上第 3 槽残留（JASS 签名只有 2 参）
            flags_log.append(flags(h0))
    base = 0x6B
    ok = flags_log == [base, base | 0x200, base | 0x400, base | 0x600]
    chk("d1_set_image_above_water", ok, "flags=%s" % [hex(v) for v in flags_log])
    lines.append("  **SetImageAboveWater(h,flag) 原版怪癖**：FUN_6f73c770 以 flag 置位 9（0x200）＋脏，随后 FUN_6f73cbe0 以「native 第 3 个栈槽」（JASS 签名仅 2 参，值为调用时栈残留）置位 10（0x400）＋脏=%s" % ok)
    # h == -1 全部空操作；越界句柄无范围检查
    snap = m.r32(image_slot(r, world, h0), 40)
    r.call(0x6F1F5A20, args=(-1, F(1.0), F(1.0), F(1.0)))
    r.call(0x6F1F59F0, args=(-1, 1, F(1.0)))
    r.call(0x6F1F59B0, args=(-1, 1, 2, 3, 4))
    r.call(0x6F1F5990, args=(-1, 1, 1))
    r.call(0x6F1F5A60, args=(-1, 1))
    r.call(0x6F1F5A80, args=(-1, 1))
    r.call(0x6F1F5AA0, args=(-1, 1))
    r.call(0x6F1F7E00, args=(-1, 1))
    r.call(0x6F1DF660, args=(-1,))
    a = m.r32(image_slot(r, world, h0), 40) == snap and hdr()[1] == 4
    far = image_slot(r, world, 40)
    before = m.r32(far, 3)
    r.call(0x6F1F5AA0, args=(40, 123))  # 越界句柄：无范围检查
    b = m.r32(far, 3) == [123, before[1], before[2]]
    chk("d1_image_null_and_out_of_range", a and b, "%s %s" % (a, b))
    lines.append("  九个 native 均只判 h==-1（空操作）；**无句柄范围检查**：越界 h 直接按 数组+h×0xa0 读写（本例 h=40 写到数组外）=%s" % (a and b))


def install_image_stubs(r, tex_loads, tex_rel, ss, reg_lookups, fail_names=("bad",)):
    """图像/贴花共用的替身：纹理注册表、装载、引用、Storm 串函数。"""
    m = r.m
    storm_str_hooks(r, ss)

    def _regfind(mm, ab):  # FUN_6f732e50(ecx=&注册表, 栈=&路径)->条目（替身：恒未命中；真体不弹栈参，调用方 FUN_6f73ca20 靠 mov esp,ebp 复位）
        reg_lookups.append(cstr_at(mm, mm.r32(ab)))
        return 0, 0
    r.hook(0x6F732E50, _regfind)

    def _regnew(mm, ab):  # FUN_6f72c1b0(ecx=注册表, 栈=&路径, 名, 0, 0) ret 0x10 → 新条目（+0=名、+0x14=&路径 → 其后比较相等走短路径；ECX=&路径）
        e = r.alloc(0x20)
        m.w32(e, mm.r32(ab + 4), 0, 0, 0, mm.r32(ab))
        mm.mu.reg_write(xr.UC_X86_REG_ECX, mm.r32(ab))
        return 4, e
    r.hook(0x6F72C1B0, _regnew)

    def _texload(mm, ab):  # FUN_6f6fe6d0(ecx=&路径, edx=&旗, 栈=extra, 1) ret 0x10：纹理装载替身（主名在 fail_names → 失败）
        path = cstr_at(mm, mm.mu.reg_read(xr.UC_X86_REG_ECX))
        fl = mm.r32(mm.mu.reg_read(xr.UC_X86_REG_EDX))
        tex_loads.append((path, fl, mm.r32(ab), mm.r32(ab + 4)))
        mm.w32(mm.mu.reg_read(xr.UC_X86_REG_EDX), fl | 5)
        return 2, 0 if path.split("\\")[-1].split(".")[0] in fail_names else 0x999
    r.hook(0x6F6FE6D0, _texload)

    def _texref(mm, ab):  # FUN_6f04f200(ecx=纹理)
        return 0, 0x777 if mm.mu.reg_read(xr.UC_X86_REG_ECX) else 0
    r.hook(0x6F04F200, _texref)
    r.stub(0x6F04F1A0, 0, 0, tex_rel, "release")


class RcStrings:
    """RCString 替身（地址→串）：赋值 FUN_6f051310、拷贝 FUN_6f0512e0、追加 FUN_6f050e90、取 cstr FUN_6f050d00。"""

    def __init__(self, r):
        self.r, self.vals = r, {}
        tab = self

        def _set(mm, ab):  # FUN_6f051310(ecx=&rc, 栈=cstr) ret 4
            tab.vals[mm.mu.reg_read(xr.UC_X86_REG_ECX)] = cstr_at(mm, mm.r32(ab)) if mm.r32(ab) else ""
            return 1, 0
        r.hook(0x6F051310, _set)

        def _copy(mm, ab):  # FUN_6f0512e0(ecx=&dst, 栈=&src) ret 4
            tab.vals[mm.mu.reg_read(xr.UC_X86_REG_ECX)] = tab.vals.get(mm.r32(ab), "")
            return 1, 0
        r.hook(0x6F0512E0, _copy)

        def _app(mm, ab):  # FUN_6f050e90(ecx=&rc, 栈=cstr) ret 4：RCString 追加
            k = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            tab.vals[k] = tab.vals.get(k, "") + (cstr_at(mm, mm.r32(ab)) if mm.r32(ab) else "")
            return 1, 0
        r.hook(0x6F050E90, _app)

        def _get(mm, ab):  # FUN_6f050d00→FUN_6f0516f0(ecx=&rc)->cstr
            return 0, r.cstr(tab.vals.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), ""))
        r.hook(0x6F050D00, _get)
        r.stub(0x6F050A40, 0, 0, None, "rcstring_dtor")
        r.stub(0x6F7606D0, 0, 0, None, "ubersplat_info_dtor")


def ubr_rec(r, mgr, h):
    """贴花槽记录地址：mgr+0xc 为记录指针数组（[数组+h]=0x50 B 记录；数组会扩容搬家，每次现取）。"""
    return r.m.r32(r.m.r32(mgr + 0xC) + 4 * h)


def section_d_ubr(pe, r, out, chk):
    """D2 地面贴花 7 native（独立 Rig）。"""
    m = r.m
    lines = out
    world = r.alloc(0x2300)
    m.w32(0x6FBEE158, world)
    slogs = []
    r.hook_strings(slogs)
    ss, tex_loads, tex_rel, reg_lookups = [], [], [], []
    install_image_stubs(r, tex_loads, tex_rel, ss, reg_lookups)
    rc = RcStrings(r)
    r.site_skip(0x6F7714B6, 7)  # CRT 取整助手 FUN_6f7712e0（_Dint 截断型）的溢出/未屏蔽异常支：跳过 call [MSVCR120!_except1] 与 fstp st(0)（无用户浮点异常处理；结果随其后指令）
    cols, order = slk_col_stub(r)
    paths = []
    header = r.alloc(0x40)
    r.hook(0x6F17C020, lambda mm, ab: (paths.append(cstr_at(mm, mm.mu.reg_read(xr.UC_X86_REG_ECX))), (0, header))[1])
    struct = r.call(0x6F7656C0)
    lines.append("\n## D2 地面贴花 7 native（CreateUbersplat 0x6f1dee80→FUN_6f76d800→UberSplatData 读入器 FUN_6f763420→FUN_6f713ca0→FUN_6f7290b0→FUN_6f713250 图像槽（imageType=4）全链真字节；"
                 "世界单例为壳；SLK 单元仓储/哈希行工厂/纹理/RCString 为替身，条目 ctor FUN_6f70cb70、槽分配 FUN_6f713ca0、读入器、记录 ctor FUN_6f75f930/赋值 FUN_6f7615b0、取整 FUN_6f7712e0 均真体）")
    lines.append("  UberSplatData 列号结构 FUN_6f7656c0→FUN_6f766f90（单例 [0x6fbee134] 0x5c B，22 列；逐槽存入上一次 FUN_6f17bdf0(表头,列名) 的结果，[+4×(k+1)]=第 k 个列名）装载路径 %r，按调用序＝「%s」" % (
        paths[0] if paths else None, "」「".join(order)))
    EXP_COLS = ["Name", "comment", "Dir", "file", "Scale", "BirthTime", "PauseTime", "Decay", "BlendMode", "StartR", "StartG", "StartB", "StartA",
                "MiddleR", "MiddleG", "MiddleB", "MiddleA", "EndR", "EndG", "EndB", "EndA", "Sound"]
    chk("d2_ubersplat_columns", paths == ["Splats\\UberSplatData"] and order == EXP_COLS and m.r32(struct) == header
        and all(m.r32(struct + 4 * (k + 1)) == cols[n] for k, n in enumerate(order)), "paths=%s order=%s" % (paths, order))
    tab = SlkTable(r, order)
    rows_out = []

    def new_hash_row(mm, ab):  # FUN_6f768370(ecx=0x6fbee0fc, edx=名, 0, 0) ret 0xc
        row = r.alloc(0x80)
        rows_out.append(row)
        return 3, row
    r.hook(0x6F768370, new_hash_row)
    r.hook(0x6F76A490, lambda mm, ab: (1, 0))  # 哈希行缓存查表：恒未命中 → 走 SLK 读入
    create_args = []

    def log_create(mm):  # FUN_6f713250 入口：(name, &size2, &origin2, &pos3, type)
        esp = mm.mu.reg_read(xr.UC_X86_REG_ESP)
        a = [mm.r32(esp + 4 + 4 * k) for k in range(5)]
        create_args.append((cstr_at(mm, a[0]), [flt(mm.r32(a[1] + 4 * k)) for k in range(2)], [flt(mm.r32(a[2] + 4 * k)) for k in range(2)],
                            [flt(mm.r32(a[3] + 4 * k)) for k in range(3)], a[4]))
    m.add_site_hook(0x6F713250, log_create)
    F = r.fcell
    name_ids = {}

    def slk_row(name, scale, birth, pause, decay, srgba, mrgba, ergba, file=None):
        tab.add_row(name, {
            "Name": slk_cell(r, "S", r.cstr(name)), "comment": slk_cell(r, "S", r.cstr("x")), "Dir": slk_cell(r, "S", r.cstr("Textures")),
            "file": slk_cell(r, "S", r.cstr(file if file else name + ".blp")), "Scale": slk_cell(r, "F", bits(scale)), "BirthTime": slk_cell(r, "F", bits(birth)),
            "PauseTime": slk_cell(r, "F", bits(pause)), "Decay": slk_cell(r, "F", bits(decay)), "BlendMode": slk_cell(r, "I", 2),
            "StartR": slk_cell(r, "I", srgba[0]), "StartG": slk_cell(r, "I", srgba[1]), "StartB": slk_cell(r, "I", srgba[2]), "StartA": slk_cell(r, "I", srgba[3]),
            "MiddleR": slk_cell(r, "I", mrgba[0]), "MiddleG": slk_cell(r, "I", mrgba[1]), "MiddleB": slk_cell(r, "I", mrgba[2]), "MiddleA": slk_cell(r, "I", mrgba[3]),
            "EndR": slk_cell(r, "I", ergba[0]), "EndG": slk_cell(r, "I", ergba[1]), "EndB": slk_cell(r, "I", ergba[2]), "EndA": slk_cell(r, "I", ergba[3])})
        name_ids[name] = r.str_id(name)

    slk_row("SSSS", 1.0, 0.5, 60.0, 2.25, (255, 0, 0, 255), (0, 255, 0, 128), (0, 0, 255, 0))
    slk_row("FRAC", 3.0, 0.3, 1.7, 0.0, (1, 2, 3, 4), (5, 6, 7, 8), (9, 10, 11, 12))
    slk_row("BADX", 1.0, 0.5, 60.0, 2.25, (0, 0, 0, 0), (0, 0, 0, 0), (0, 0, 0, 0), file="bad")
    name_ids["NOPE"] = r.str_id("NOPE")

    def pack(rgba):  # (r,g,b,a) → dword A<<24|R<<16|G<<8|B（CreateUbersplat 与 SLK 颜色同构）
        return rgba[3] << 24 | rgba[0] << 16 | rgba[1] << 8 | rgba[2]

    def create(x, y, name, rgba, fp, nb):
        return r.call(0x6F1DEE80, args=(F(x), F(y), name_ids[name], rgba[0], rgba[1], rgba[2], rgba[3], fp, nb))

    def ticks(v):  # FUN_6f7712e0：trunc(v×256.0f)
        return cvttss2si(bits(f32(v * 256.0))) & 0xFFFFFFFF

    mgr = [0]

    def M():
        mgr[0] = m.r32(world + 0xB0)
        return mgr[0]

    # ---- 创建 ----
    C = (10, 20, 30, 40)
    h0 = create(100.0, 200.0, "SSSS", C, 0, 0)
    row = rows_out[0] if rows_out else 0
    img0 = image_slot(r, world, 0)
    rc0 = ubr_rec(r, M(), 0)
    ok = (h0 == 0 and m.r32(M()) == world and rows_out == [row] and m.r32(row + 0x60) == 1
          and m.rf(row + 0x20, 4) == [0.5, 60.0, 2.25, 1.0]
          and [hex(v) for v in m.r32(row + 0x30, 3)] == [hex(pack(s)) for s in ((255, 0, 0, 255), (0, 255, 0, 128), (0, 0, 255, 0))]
          and (rc.vals[row + 0x3C], rc.vals[row + 0x48], rc.vals[row + 0x54]) == ("SSSS.blp", "Textures", "Textures\\SSSS.blp")
          and ss[:2] == [("dup", "SSSS"), ("alloc", "SSSS")] and ("copy", "Textures\\SSSS.blp") in ss and ("dup", "Textures\\SSSS.blp") in ss
          and m.r32(rc0, 5) == [world, 0, ticks(0.5) + ticks(60.0) + ticks(2.25), 0, 0] and m.r32(rc0 + 0x14, 6) == [0] * 6
          and m.r32(rc0 + 0x2C, 7) == [0, pack(C), pack(C), pack(C), ticks(0.5), ticks(60.0), ticks(2.25)] and m.r32(rc0 + 0x48, 2) == [0, 0]
          and create_args == [("Textures\\SSSS.blp", [2.0, 2.0], [1.0, 1.0], [100.0, 200.0, 0.0], 4)]
          and m.r32(img0, 2) == [4, 0xB] and m.rf(img0 + 0xC, 3) == [100.0, 200.0, 0.0] and m.rf(img0 + 0x18, 4) == [1.0, 1.0, 2.0, 2.0]
          and tex_loads == [("Textures\\SSSS.blp", 2, 0, 1)] and slogs == [name_ids["SSSS"]])
    chk("d2_create_ubersplat", ok, "h0=%d row=%s rc=%s img=%s create=%s tex=%s ss=%s vals=%s" % (
        h0, [hex(v) for v in m.r32(row, 25)], [hex(v) for v in m.r32(rc0, 20)], [hex(v) for v in m.r32(img0, 9)], create_args, tex_loads, ss,
        [rc.vals.get(row + o) for o in (0x3C, 0x48, 0x54)]))
    lines.append("  读入器 FUN_6f763420(name,&row)：哈希表 [0x6fbee0fc]（FUN_6f769850 建/取行，Storm #590/#507 复制名）→ 行记录：+0x20 BirthTime、+0x24 PauseTime、+0x28 Decay、+0x2c Scale（float 列）、"
                 "+0x30 Start／+0x34 Middle／+0x38 End 颜色（各取四列低字节 A<<24|R<<16|G<<8|B；int 列为 float 单元走 cvttss2si）、+0x3c RCString file、+0x48 RCString Dir、+0x54 RCString Dir+「\\」+file、+0x60=1=%s" % ok)
    lines.append("  CreateUbersplat(x,y,name,r,g,b,a,forcePaused,noBirthTime)：颜色各取低字节打成 dword=a<<24|r<<16|g<<8|b；birth=noBirthTime?0:BirthTime、paused=forcePaused?0:PauseTime；"
                 "贴花槽记录 0x50 B（ctor FUN_6f70cb70）：+0 世界、+4 相位起始 tick、+8 总 tick、+0xc..0x28 两段颜色差（本 native 三段同为传入色→全 0）、**+0x2c=图像槽号**"
                 "（FUN_6f713250(imageType=4, file=行纹理路径, size=(2·Scale,2·Scale), origin=(Scale,Scale), pos=(x,y,0))）、+0x30 Start／+0x34 当前／+0x38 End 颜色、"
                 "+0x3c/+0x40/+0x44=birth/paused/Decay 的 tick=trunc(v×256)（FUN_6f7712e0）、+0x48=(|paused|<2^-22)、+0x4c=(|birth|<2^-22)；句柄=槽号，−1=空")
    create_args.clear()
    h1 = create(-7.25, 8.5, "FRAC", (0x1FF, 2, 3, 4), 0, 0)
    rc1 = ubr_rec(r, M(), 1)
    a = (h1 == 1 and m.r32(rc1 + 0x2C, 7) == [1, pack((0xFF, 2, 3, 4)), pack((0xFF, 2, 3, 4)), pack((0xFF, 2, 3, 4)), ticks(0.3), ticks(1.7), ticks(0.0)]
         and create_args == [("Textures\\FRAC.blp", [6.0, 6.0], [3.0, 3.0], [-7.25, 8.5, 0.0], 4)] and m.r32(rc1 + 8, 1) == [ticks(0.3) + ticks(1.7)])
    create_args.clear()
    h2 = create(0.0, 0.0, "SSSS", C, 1, 0)
    rc2 = ubr_rec(r, M(), 2)
    b = (h2 == 2 and m.r32(rc2 + 0x3C, 3) == [ticks(0.5), 0, ticks(2.25)] and m.r32(rc2 + 0x48, 2) == [1, 0]
         and create_args == [("Textures\\SSSS.blp", [2.0, 2.0], [1.0, 1.0], [0.0, 0.0, 0.0], 4)])
    h3 = create(0.0, 0.0, "SSSS", C, 0, 1)
    rc3 = ubr_rec(r, M(), 3)
    c = h3 == 3 and m.r32(rc3 + 0x3C, 3) == [0, ticks(60.0), ticks(2.25)] and m.r32(rc3 + 0x48, 2) == [0, 1]
    h4 = create(0.0, 0.0, "SSSS", C, 1, 1)
    rc4 = ubr_rec(r, M(), 4)
    d = h4 == 4 and m.r32(rc4 + 0x3C, 3) == [0, 0, ticks(2.25)] and m.r32(rc4 + 0x48, 2) == [1, 1] and m.r32(rc4 + 8, 1) == [ticks(2.25)]
    chk("d2_create_flags", a and b and c and d, "%s %s %s %s rc1=%s rc2=%s rc3=%s rc4=%s ca=%s" % (
        a, b, c, d, [hex(v) for v in m.r32(rc1 + 0x2C, 7)], [hex(v) for v in m.r32(rc2 + 0x3C, 3)], [hex(v) for v in m.r32(rc3 + 0x3C, 3)],
        [hex(v) for v in m.r32(rc4 + 0x3C, 3)], create_args))
    lines.append("  标志组合：forcePaused → paused 段=0（tick 0、+0x48=1）；noBirthTime → birth 段=0（jne 同时跳过 BirthTime 的装载与写入，tick 0、+0x4c=1）；颜色参数各取低字节；坐标原样入图像位置=%s" % (a and b and c and d))
    create_args.clear()
    tex_loads.clear()
    h5 = create(0.0, 0.0, "BADX", (1, 1, 1, 1), 0, 0)
    rc5 = ubr_rec(r, M(), 5)
    e = h5 == 0xFFFFFFFF and m.r32(rc5 + 0x2C, 1) == [0xFFFFFFFF] and create_args == [("Textures\\bad", [2.0, 2.0], [1.0, 1.0], [0.0, 0.0, 0.0], 4)] and tex_loads == [("Textures\\bad", 2, 0, 1)]
    create_args.clear()
    n_rows = len(rows_out)
    h6 = create(0.0, 0.0, "NOPE", (1, 1, 1, 1), 0, 0)
    f = h6 == 0xFFFFFFFF and create_args == [] and len(rows_out) == n_rows + 1 and [m.r32(M() + 8), m.r32(M() + 0x18)] == [6, 1]
    chk("d2_create_fail", e and f, "%s %s h5=%x h6=%x hdr=%s create=%s rows=%d free=%s" % (e, f, h5, h6, m.r32(M() + 4, 4), create_args, len(rows_out), m.r32(M() + 0x18, 2)))
    lines.append("  纹理装载失败 → 图像槽创建返 −1 → 贴花槽回收入空闲表（FUN_6f713ca0）→ 返 −1（槽号 5 被下一次创建复用）；SLK 无此行 → 读入器建兜底行但返 0 → 返 −1、不建槽=%s" % (e and f))
    # ---- 槽复用与无上限 ----
    h7 = create(0.0, 0.0, "SSSS", (1, 2, 3, 4), 0, 0)
    a = h7 == 5 and m.r32(ubr_rec(r, M(), 5) + 0x2C, 1) == [5]
    hs = [create(0.0, 0.0, "SSSS", (1, 2, 3, 4), 0, 0) for _k in range(130)]
    cap, cnt, arr, grow = m.r32(M() + 4, 4)
    b = hs == list(range(6, 136)) and cap >= 136 and cnt == 136 and all(m.r32(ubr_rec(r, M(), k) + 0x2C, 1) == [k] for k in (50, 99, 100, 135))
    chk("d2_slot_reuse_no_cap", a and b, "a=%s h7=%d cap=%d cnt=%d hs=%s" % (a, h7, cap, cnt, hs[:3] + hs[-2:]))
    lines.append("  槽分配 FUN_6f713ca0：空闲表（mgr+0x14..0x20）非空则弹末元素（LIFO），否则追加新记录（0x50 B，数组按需扩容）；**无固定上限**（本例连建到句柄 135）=%s" % (a and b))
    # ---- 销毁／别名怪癖 ----
    img135 = image_slot(r, world, 135)
    tex_rel.clear()
    r.call(0x6F1DF7F0, args=(135,))
    rel135 = [x for n, x, _d, _y in tex_rel if x == 0x777]
    a = (m.r32(ubr_rec(r, M(), 135) + 0x2C, 1) == [0xFFFFFFFF] and m.r32(img135 + 4, 1) == [0xA] and rel135 == [0x777]
          and [m.r32(M() + 8), m.r32(M() + 0x18)] == [136, 1] and m.r32(m.r32(M() + 0x1C), 1) == [135])
    tex_rel.clear()
    r.call(0x6F1DF7F0, args=(135,))
    b = [m.r32(M() + 8), m.r32(M() + 0x18)] == [136, 2] and m.r32(m.r32(M() + 0x1C), 2) == [135, 135] and [x for n, x, _d, _y in tex_rel if x == 0x777] == []
    r.call(0x6F1DF7F0, args=(500,))
    r.call(0x6F1DF7F0, args=(-1,))
    c = m.r32(M() + 0x18, 1) == [2] and m.r32(m.r32(M() + 0x1C), 2) == [135, 135]
    h8 = create(0.0, 0.0, "SSSS", (1, 2, 3, 4), 0, 0)
    h9 = create(0.0, 0.0, "SSSS", (5, 6, 7, 8), 0, 0)
    d = h8 == 135 and h9 == 135 and m.r32(M() + 0x18, 1) == [0] and m.r32(ubr_rec(r, M(), 135) + 0x30, 1) == [pack((5, 6, 7, 8))]
    chk("d2_destroy_alias", a and b and c and d, "%s %s %s %s h8=%d h9=%d hdr=%s free=%s" % (
        a, b, c, d, h8, h9, m.r32(M() + 4, 6), m.r32(m.r32(M() + 0x1C), 2) if m.r32(M() + 0x1C) else None))
    lines.append("  DestroyUbersplat(h)→FUN_6f736910：h≥计数（含 −1）→ 忽略；否则 FUN_6f736350（有图像则 DestroyImage(槽号)，+0x2c:=−1）并把 h 压入空闲表=%s；"
                 "**原版怪癖**：同句柄连销两次 → 空闲表出现重复 135 → 之后两次 CreateUbersplat 得到同一句柄（别名同一记录）=%s" % (a and c, b and d))
    # ---- setter 族 ----
    r.call(0x6F1DF7F0, args=(h9,))
    rcA = ubr_rec(r, M(), h0)
    imgA = image_slot(r, world, m.r32(rcA + 0x2C))
    r.call(0x6F1F7100, args=(h0, 1))
    a = m.r32(imgA + 4) == 0xB | 0x20 | 4
    r.call(0x6F1F7100, args=(h0, 0))
    a2 = m.r32(imgA + 4) == 0xB | 4
    r.call(0x6F1F7120, args=(h0, 1))
    b = m.r32(imgA + 4) == 0xB | 0x40 | 4
    r.call(0x6F1F7E50, args=(h0, 0))
    c = m.r32(imgA + 4) == (0xB & ~2) | 0x40 | 4
    r.call(0x6F1F7E50, args=(h0, 1))
    c2 = m.r32(imgA + 4) == 0xB | 0x40 | 4
    r.call(0x6F1F7100, args=(-1, 1))
    r.call(0x6F1F7120, args=(-1, 1))
    r.call(0x6F1F7E50, args=(-1, 1))
    e = m.r32(imgA + 4) == 0xB | 0x40 | 4
    m.w32(rcA + 0x2C, 0xFFFFFFFF)  # 无图像（已销毁）→ setter 全部空操作
    f0 = m.r32(imgA + 4)
    r.call(0x6F1F7100, args=(h0, 1))
    r.call(0x6F1F7120, args=(h0, 1))
    r.call(0x6F1F7E50, args=(h0, 1))
    f = m.r32(imgA + 4) == f0
    m.w32(rcA + 0x2C, 0)
    r.call(0x6F1F7100, args=(999, 1))
    chk("d2_ubersplat_setters", a and a2 and b and c and c2 and e and f, "%s %s %s %s %s %s %s flags=%x" % (a, a2, b, c, c2, e, f, m.r32(imgA + 4)))
    lines.append("  SetUbersplatRender/SetUbersplatRenderAlways/ShowUbersplat(h,flag)：记录有图像（+0x2c≠−1）时转调图像槽——SetImageRender(位5)并置图像位 2（0x4）、SetImageRenderAlways(位6)、ShowImage(位1)；"
                 "无图像或 h≥计数 → 空操作=%s" % (a and a2 and b and c and c2 and e and f))
    # ---- Reset / Finish ----
    m.w32(rcA + 0x4C, 0)
    r.call(0x6F1F3160, args=(h0,))
    a = m.r32(rcA + 4, 1) == [0]
    m.w32(rcA + 0x4C, 1)
    r.call(0x6F1F3160, args=(h0,))
    b = m.r32(rcA + 4, 1) == [ticks(0.5)]
    m.w32(rcA + 0x4C, 2)
    m.w32(rcA + 4, 0x777)
    r.call(0x6F1F3160, args=(h0,))
    c = m.r32(rcA + 4, 1) == [ticks(0.5) + ticks(60.0)]
    r.call(0x6F1F3160, args=(-1,))
    d = m.r32(rcA + 4, 1) == [ticks(0.5) + ticks(60.0)]
    chk("d2_reset_ubersplat", a and b and c and d, "%s %s %s %s" % (a, b, c, d))
    lines.append("  ResetUbersplat(h)→FUN_6f738df0：+4（相位起始 tick）:= 相位(+0x4c)==0→0、==1→+0x3c、否则 +0x3c++0x40=%s" % (a and b and c and d))
    for off, val in ((0x30, pack(C)), (0x34, pack((110, 120, 130, 140))), (0x38, pack((210, 220, 230, 240))), (0x3C, 128), (0x40, 15360), (0x48, 0), (0x4C, 0), (4, 0)):
        m.w32(rcA + off, val)
    r.call(0x6F1E0830, args=(h0,))
    e = ((m.r32(imgA + 4) & 0x40) != 0 and m.r32(rcA + 0x48, 2) == [0, 2] and m.r32(rcA + 4, 1) == [128 + 15360]
         and m.r32(rcA + 0x1C, 4) == [200, 200, 200, 200] and m.r32(rcA + 0xC, 4) == [0, 0, 0, 0] and m.r32(rcA + 0x34, 1) == [pack(C)])
    m.w32(rcA + 4, 999)  # 起始 tick 不早于 birth 段 → 不重算色
    r.call(0x6F1E0830, args=(h0,))
    e2 = m.r32(rcA + 4, 1) == [128 + 15360] and m.r32(rcA + 0x1C, 4) == [200, 200, 200, 200]
    m.w32(rcA + 4, 0x777)
    r.call(0x6F1E0830, args=(-1,))
    e3 = m.r32(rcA + 4, 1) == [0x777]
    chk("d2_finish_ubersplat", e and e2 and e3, "flags=%x rc48=%s rec4=%s deltas=%s colors=%s %s %s" % (
        m.r32(imgA + 4), m.r32(rcA + 0x48, 2), [15488, m.r32(rcA + 4)], m.r32(rcA + 0x1C, 4), bytes(m.mu.mem_read(rcA + 0x30, 12)).hex(), e2, e3))
    lines.append("  FinishUbersplat(h)（native 0x6f1e0830）→FUN_6f76db60：先 SetUbersplatRenderAlways(h,true)，再 FUN_6f73eb00(记录)：+0x48:=0、相位 +0x4c:=2（衰减段）、"
                 "若 +4<birth tick 则按 t=+4÷+0x3c 重算当前色字节（+0x34..+0x37 内存序 B,G,R,A＝Start＋第一段差×t，截断）与第二段色差（+0x1c..+0x28＝End−当前，序 A,R,G,B），+4:=birth+paused tick=%s" % (e and e2 and e3))


def tt_rec(r, h):
    """TextTag 槽记录地址：池内嵌于 世界+0x2c8（FUN_6f265f80 add ecx,0x2c8）；+0xc 槽记录数组（0x34 B/条；扩容会搬家，每次现取）。"""
    m = r.m
    return m.r32(m.r32(m.r32(0x6FBE4238) + 0x1C) + 0x2C8 + 0xC) + 0x34 * h


def section_d_tt(pe, r, out, chk):
    """D3 漂浮文字 TextTag 13 native（独立 Rig）。"""
    m = r.m
    lines = out
    host = r.alloc(0x40)
    world = r.alloc(0x350)
    m.w32(0x6FBE4238, host)
    m.w32(host + 0x1C, world)
    DOM = (0x11111111, 0x22222222)
    unit = r.alloc(0x40)
    m.w32(unit + 0xC, DOM[0], DOM[1])  # 部件对象：+0xc/+0x10=域键
    dom = r.alloc(0x40)
    m.w32(dom + 0xC, 0x2B61676C, 0, 0)  # 域对象：+0xc='lga+' tag、+0x20=0
    wstats = {DOM: dom}
    r.hook(0x6F037350, lambda mm, ab: (0, wstats.get((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX)), 0)))
    lines.append("\n## D3 漂浮文字 TextTag 13 native（CreateTextTag 0x6f1dea90→FUN_6f265f80→FUN_6f876c70、DestroyTextTag→FUN_6f877060、各 setter→FUN_6f877f60..／FUN_6f876f90／FUN_6f878010／FUN_6f878100、"
                 "SetTextTagPosUnit→FUN_6f26dd10 全链真字节；池 ctor FUN_6f876550→FUN_6f878170（容量门＝静态 cell [0x6fb78224]=100）真体；"
                 "UI 帧工厂 FUN_6f0cece0/cea80/ceab0/cee40/cf250、帧管理器 FUN_6f0cebd0、屏 FUN_6f0ceb50、单位位置 FUN_6f666d50 为替身）")
    MISC_KEYS.clear()
    MISC_KEYS["GameFontHeight"] = bits(1.5)
    frame_log, fstyles, styles2, attach_log, fdel, susp = [], [], [], [], [], []

    def _frame(mm, ab):  # FUN_6f0cece0(帧管理器, x, y, 2, &frame, &样式, 0, 0, 0, 0, 字高) ret 0x2c
        frame_log.append((flt(mm.r32(ab)), flt(mm.r32(ab + 4)), mm.r32(ab + 8), mm.r32(ab + 0xC), flt(mm.r32(ab + 0x10)), mm.r32(mm.r32(ab + 0x14)), mm.r32(ab + 0x18), mm.r32(ab + 0x1C), mm.r32(ab + 0x20), flt(mm.r32(ab + 0x24))))
        fr = r.alloc(0x40)
        m.w32(fr, r.vtable({}, "uiframe"))
        for k in (0x10, 0x14):  # FUN_6f876c70 与 FUN_6f878010 的 &帧参数位（第 5/第 6 参）——调用方预先清 0
            pp = mm.r32(ab + k)
            if pp and mm.r32(pp) == 0:
                mm.w32(pp, fr)
        fstyles.append(fr)
        return 11, 1
    r.hook(0x6F0CECE0, _frame)

    def _setstyle(mm, ab):  # FUN_6f0cea80(ecx=frame, edx=&颜色, 栈=&A, &B, 旗) ret 0xc
        styles2.append(("setstyle", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(mm.r32(ab)), mm.r32(mm.r32(ab + 4)), mm.r32(ab + 8), mm.r32(ab + 0xC)))
        return 2, 0
    r.hook(0x6F0CEA80, _setstyle)
    r.hook(0x6F0CEAB0, lambda mm, ab: (attach_log.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab))), (0, 0))[1])  # FUN_6f0ceab0(ecx=屏, edx=frame) 真体 cdecl ret
    def _cee40(mm, ab):
        fdel.append(mm.mu.reg_read(xr.UC_X86_REG_ECX))
        return 0, 0
    r.hook(0x6F0CEE40, _cee40)  # FUN_6f0cee40(ecx=frame) 真体 cdecl ret（不弹参）
    r.hook(0x6F0CF250, lambda mm, ab: (susp.append(mm.mu.reg_read(xr.UC_X86_REG_ECX)), (0, 0))[1])  # FUN_6f0cf250(ecx=frame) 真体 cdecl ret（不弹参）
    widgets = {0x2001: unit}
    def _res(mm, ab):
        return 0, widgets.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)
    r.hook(0x6F1D1550, _res)  # 部件句柄解析替身
    m.wf(unit + 0x30, 3000.0, 4000.0, 5.0)

    def _unitpos(mm, ab):  # FUN_6f666d50(ecx=单位, edx=&pos, 栈=1) ret 8：写三 float
        mm.wf(mm.r32(ab), 3000.0, 4000.0, 5.0)
        return 2, 1
    r.hook(0x6F666D50, _unitpos)
    m.w32(unit, r.vtable({0xBC // 4: (lambda mm, ab: (0, bits(3.0)))}, "u2"))  # 单位 vt+0xbc：飞行高（x87 返回＝EAX 内位型）

    r.hook(0x6F76FAB0, lambda mm, ab: (3, 0))  # FUN_6f76fab0(ecx=-1, edx=0, 栈={x,y}, 1) ret 0xc（x87 返回）；替身弹 3 参、地面高经站点桩回填
    def _slot(mm, ab):  # FUN_6f8770e0(h) 槽定位替身：arr=[mgr+0xc]，记录=arr+0x34·h；h≥100 或位 0x10 → 0（真体语义）
        h = mm.r32(ab)
        if h >= 100:
            return 1, 0
        p = tt_rec(r, h)
        return 1, 0 if m.r32(p + 0x30) & 0x10 else p
    r.hook(0x6F8770E0, _slot)
    r.hook(0x6F1FBA20, lambda mm, ab: (0, r.jass.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))  # FUN_6f1fba20(ecx=串 id)「串解锁」真体 cdecl ret（不弹参）→ 替身零栈参
    r.hook(0x6F0CEA80, lambda mm, ab: (0, 0))  # FUN_6f0cea80(ecx=frame, edx=&色, 栈=&样式) 真体 cdecl ret  # FUN_6f0cea80(ecx=frame, edx=&色, 栈=&样式A) 真体内部调 FUN_6f0e06d0/6f0d6650（未建）→ 整替身
    def _gz(mm):  # fstp [ebp-0xc] 站点：替身无 x87 返回 → 写 0 并跳过 fstp（防写垃圾）
        mm.w32(mm.mu.reg_read(xr.UC_X86_REG_EBP) - 0xC, bits(0.0))
        mm.mu.reg_write(xr.UC_X86_REG_EIP, 0x6F6E96)
    r.site_skip(0x6F6E93, 3, _gz)  # 地面高替身值 0
    ns_flt = flt
    def _setpos(mm, ab):  # FUN_6f877fe0(h, &pos3) 替身：写记录 +0..+0x14
        h = mm.r32(ab)
        p = mm.r32(ab + 4)
        rec = tt_rec(r, h)
        mm.w32(rec, mm.r32(p), mm.r32(p + 4), mm.r32(p + 8))
        return 2, 0
    r.hook(0x6F877FE0, _setpos)
    m.set_import(("Storm.dll", "#506"), lambda mm, ab: (1, r.alloc(0x40)))  # 串构造（帧管理器真体使用）
    m.set_import(("Storm.dll", "#508"), lambda mm, ab: (1, 0))  # 串连接（同上）
    m.set_import(("Storm.dll", "#575"), lambda mm, ab: (2, mm.r32(ab)))  # 串查找（返回键本身）
    r.site_skip(0x6F021A3A, 7)  # FUN_6f0219f0 失败支：跳过 Storm #465 调用与 pop edi（eax 保持 0）
    r.stub(0x6F0CEBD0, 0, 2, None, "frame_mgr_ctor")  # FUN_6f0cebd0(ecx=&帧管理器, 栈=字高, 0) ret 8
    r.stub(0x6F0D0AF0, 0, 0, None, "pool_guard_ctor")
    # 池预构造：真体 FUN_6f876550（CGameState ctor 内建，与 native 同窗不可分拆），此处先跑真体再进 native
    None  # 预构造移到替身安装之后
    fmgr = r.alloc(0x40)
    ss = []
    storm_str_hooks(r, ss)  # 池 ctor 内 FUN_6f0cebd0 真体（帧管理器构造）需要 Storm #501/#503
    m.w32(0x6FBE4238, host)
    scr_holder = {}

    def _screen(mm, ab):  # FUN_6f0ceb50()：屏构造替身（返回值存 mgr+0x84）
        p = r.alloc(0x40)
        scr_holder["p"] = p
        return 0, p
    r.hook(0x6F0CEB50, _screen)
    r.call(0x6F876550, args=(fmgr, bits(0.05)), ecx=world + 0x2C8)  # 池预构造：FUN_6f876550(ecx=mgr, 栈=帧管理器, 0.05f)
    # ---- 创建 ----
    h = r.call(0x6F1DEA90)
    mg = world + 0x2C8  # 池内嵌（FUN_6f265f80 的 add ecx,0x2c8 证实非指针）
    rec = tt_rec(r, h)  # 槽记录＝数组[mg+0xc]+0x34·h（池 dump：+4 容量、+8 计数、+0xc 数组、+0x10 增量）
    dbg_rec = None
    try:
        dbg_rec = [hex(v) for v in m.r32(rec, 13)]
    except Exception:
        dbg_rec = ["crash"]
    ok = (h == 99 and m.r32(mg + 4) == 104 and m.r32(mg + 8) == 100 and m.r32(mg + 0x14) == 1 and m.r32(mg + 0x24) == 99
          and dbg_rec == ["0x0", "0x0", "0x0", "0x0", "0x0", "0x0", "0x0", "0x42c80000", "0x42b40000", "0xffffffff", "0xff", "0x0", "0x9"]
          and frame_log == [] and fstyles == [] and attach_log == [])
    chk("d3_create_texttag", ok, "h=%d mg=%s rec=%s frame=%s styles=%s attach=%s cond=%s" % (
        h, [hex(v) for v in m.r32(mg, 9)], dbg_rec, frame_log,
        [(("set", hex(x[2]), hex(x[4])) if isinstance(x, tuple) else ("frame", hex(x))) for x in fstyles], attach_log,
        [h == 99, m.r32(mg + 4) == 104, m.r32(mg + 8) == 100, m.r32(mg + 0x14) == 1, m.r32(mg + 0x24),
         dbg_rec, frame_log[0] if frame_log else None,
         styles2[0][4] if styles2 else None,
         attach_log]))
    lines.append("  池 ctor FUN_6f876550(mgr=世界+0x2c8, 0x3d4ccccd=0.05f)（CGameState ctor 内）：vt=[0x6fa67a50]、+4..0x10 全零、FUN_6f876610 清 +0x18 空闲表、FUN_6f0d0af0、FUN_6f878170 容量确保"
                 "（门 esi<[0x6fb78224]=100：槽/空闲表扩到 100，新增槽 +0x30=0x10「无帧」并压空闲表 esi..99）、FUN_6f0cebd0(帧管理器, 0.05f, 0)、FUN_6f0ceb50()→+0x84 屏")
    lines.append("  CreateTextTag()→FUN_6f876c70(mgr, &pos(0,0,0), &vel(0,0,0), …, 100.0f, 90.0f, &颜色=0xffffffff 白（FUN_6f265f80 传 0 给 &样式 → 帧创建块被 test edx,edx 跳过），1, 1, 0)：空闲表非空 → 弹末元素"
                 "（FUN_6f8774e0，初序 99,98,…,0）；记录 0x34 B：+0..0x14 位置/速度 vec3（0）、+0x1c lifespan=100.0、+0x20 fadepoint=90.0、+0x24 颜色=0xffffffff、+0x28=0xff、"
                 "**+0x2c=0 无 UI 帧**、+0x30 位域=9（1｜8）；句柄=槽号=%s" % ok)
    # ---- 池上限 ----
    hs = [r.call(0x6F1DEA90) for _k in range(99)]
    a = hs == list(range(98, -1, -1)) and m.r32(tt_rec(r, 0) + 0x30) == 9  # 槽 0 创建后 flags=9
    h_over = r.call(0x6F1DEA90)
    b = h_over == 0 and m.r32(mg + 0x14) == 100 and m.r32(mg + 0x18) != 0 and m.r32(m.r32(mg + 0x18)) == 0xDEAD and False  # 空闲表空：FUN_6f8771a0 判 [mgr+0x18]==0
    b = h_over == 0 and m.r32(mg + 0x14) == 100 and m.r32(mg + 0x24) == 0  # 空闲列表 {+0x24 计数}
    chk("d3_texttag_pool_limit", a and b, "a=%s b=%s hs=%s over=%d fl=%s" % (a, b, hs[:3] + hs[-2:], h_over, m.r32(mg + 0x24)))
    lines.append("  池布局（mg=世界+0x2c8 内嵌）：{+0 vt=[0x6fa67a50]、+4 槽容量（FUN_6f877dc0 扩到 104＝0x68）、+8 槽计数、+0xc 槽记录数组、+0x10 增量 8、+0x14 活跃数、+0x18 空闲容量、+0x1c 空闲计数、+0x20 空闲数组、+0x24 空闲计数②、+0x30 帧管理器、+0x84 屏}；"
                 "槽记录 0x34 B：+0..+0x14 位置/速度、+0x18 age、+0x1c lifespan、+0x20 fadepoint、+0x24 颜色、+0x28 初始 0xff、+0x2c UI帧、+0x30 位域")
    lines.append("  **池硬上限 100**（容量确保只到静态 cell [0x6fb78224]=100；建满 100 后 FUN_6f8771a0 判空闲表空 → FUN_6f876c70 返 −1 → native `neg+sbb` 得 0）＝JASS null；创建序 99→0 逆序填满=%s" % (a and b))
    # ---- setters ----
    P = r.fcell
    r.call(0x6F1F6CF0, args=(5, P(7.25)))
    a = m.rf(tt_rec(r, 5) + 0x18) == 7.25
    r.call(0x6F1F6D80, args=(5, P(88.0)))
    b = m.rf(tt_rec(r, 5) + 0x20) == 88.0  # Fadepoint→+0x20
    r.call(0x6F1F6DC0, args=(5, P(33.0)))
    c = m.rf(tt_rec(r, 5) + 0x1C) == 33.0  # Lifespan→+0x1c
    r.call(0x6F1F6D30, args=(5, 0x1AA, 0x2BB, 0x3CC, 0x4DD))
    d = m.r32(tt_rec(r, 5) + 0x24, 2) == [0xDDAABBCC, 0xFF] and m.r32(tt_rec(r, 5) + 0x30) == 9  # 包首 dword=b<<0|g<<8|r<<16|a<<24；+0x28 不动
    r.call(0x6F1F6E00, args=(5, 1))
    e = m.r32(tt_rec(r, 5) + 0x30) == 9  # Permanent(true)→位 3（初始已置）
    r.call(0x6F1F6E00, args=(5, 0))
    e2 = m.r32(tt_rec(r, 5) + 0x30) == 1  # Permanent(false) 清位 3
    r.call(0x6F1F6FC0, args=(5, P(1.0), P(2.0)))
    f = m.rf(tt_rec(r, 5) + 0xC, 3) == [1.0, 2.0, 0.0]  # Velocity→+0xc..0x14
    r.call(0x6F1F6F40, args=(5, 1))
    g = m.r32(tt_rec(r, 5) + 0x30) == (1 | 2) and susp == []  # Suspended(true)→位 1（0x2）＝FUN_6f878140（独立于 Visibility 位）
    r.call(0x6F1F6F40, args=(5, 0))
    g2 = m.r32(tt_rec(r, 5) + 0x30) == 1
    chk("d3_texttag_scalar_setters", a and b and c and d and e and e2 and f and g and g2, "%s %s %s %s %s %s %s %s %s flags=%x" % (
        a, b, c, d, e, e2, f, g, g2, m.r32(tt_rec(r, 5) + 0x30)))
    lines.append("  SetTextTagAge(h,age)→+0x18；Set…Fadepoint→**+0x20**；Set…Lifespan→**+0x1c**（创建时 +0x1c=100.0 lifespan、+0x20=90.0 fadepoint）；Set…Color(h,r,g,b,a)：+0x24:=a<<24|r<<16|g<<8|b（各取低字节，+0x28 保持 0xff）；Set…Permanent：位 3（0x8）；Set…Velocity(h,x,y)：+0xc..0x14:=(x,y,0)；"
                 "Set…Suspended(h,flag)→FUN_6f878140：位 1（0x2）＝flag（帧挂起/恢复 FUN_6f0cf250／FUN_6f0ceab0 为替身不计）=%s" % (a and b and c and d and e and e2 and f and g and g2))
    # Pos / PosUnit / Text / Visibility / Destroy
    r.call(0x6F1F6E30, args=(5, P(500.0), P(600.0), P(9.5)))
    rec5 = tt_rec(r, 5)
    a = m.rf(rec5, 3) == [500.0, 600.0, 9.5] and m.r32(rec5 + 0x30) == 1  # z=地面高(替身 0)+9.5；flags 不动（=1）
    r.call(0x6F1F6ED0, args=(5, 0x2001, P(2.5)))
    b = m.rf(rec5, 3) == [3000.0, 4000.0, 7.5]  # 5.0(z)+2.5(height)；vt+0xbc 飞行高为 x87 返回，替身未产 x87 值（真机 z=单位高+飞行高+height）
    slogs = []
    r.hook_strings(slogs)
    tstr = r.str_id("Hello")
    n_frames = len(fstyles)
    r.call(0x6F1F6F70, args=(5, tstr, P(1.25)))
    c = (len(fstyles) == n_frames + 1 and m.r32(rec5 + 0x2C) == fstyles[-1] and m.r32(rec5 + 0x30) == 1)  # flags 不动
    r.call(0x6F1F7020, args=(5, 0))
    c2 = m.r32(rec5 + 0x30) == 1 | 4  # Set…Visibility(false)→位 2（0x4）＝FUN_6f876f90（独立于 Suspended 位）
    r.call(0x6F1F7020, args=(5, 1))
    c3 = m.r32(rec5 + 0x30) == 1
    r.call(0x6F1F7020, args=(100, 0))  # h≥100 → 忽略
    fdel.clear()
    r.call(0x6F1DF760, args=(5,))
    d = (m.r32(mg + 0x14) == 99 and m.r32(m.r32(mg + 0x20), 1) == [5] and m.r32(rec5 + 0x30) == (1 | 0x10) and fdel == [rec5 + 0x2C])  # 有帧 → FUN_6f876f70 以 ecx=rec+0x2c（帧槽地址）调 FUN_6f0cee40；active 减一
    r.call(0x6F1DF760, args=(5,))
    d2 = (m.r32(m.r32(mg + 0x20), 1) == [5] and m.r32(mg + 0x24) == 1 and m.r32(mg + 0x14) == 99 and m.r32(rec5 + 0x30) == 0x11)
    h_new = r.call(0x6F1DEA90)
    h_new2 = r.call(0x6F1DEA90)
    e = h_new == 5 and h_new2 == 0 and m.r32(mg + 0x24) == 0 and m.r32(mg + 0x14) == 100 and m.r32(tt_rec(r, 5) + 0x30) == 9  # 重建：第一次弹 5（重初始化 flags=9、active+1）、第二次池空返 0
    chk("d3_texttag_pos_text_vis_destroy", a and b and c and c2 and c3 and d and d2 and e, "%s %s %s %s %s %s %s %s" % (a, b, c, c2, c3, d, d2, e))
    lines.append("  SetTextTagPos(h,x,y,z)→z=FUN_6f76fab0(-1,0,{x,y},1) 地面高＋z（x87 相加；替身 0 → 500,600,9.5）；Set…PosUnit(h,unit,height)→域门后 FUN_6f666d50(单位,&pos,1)＋单位 vt+0xbc 飞行高（x87）＋height；"
                 "Set…Text(h,text,height)→串解锁（FUN_6f1fba20，cdecl 零参）后 FUN_6f878010：有旧帧先删（FUN_6f0cee40→[+0x2c]=0）、"
                 "帧重建 FUN_6f0cece0(帧管理器, 0.25,0.25, 2, &frame, &样式, 0,0,0,0, height)＋FUN_6f0cea80(frame,&样式,&黑,&0,0)＋FUN_6f0ceab0(屏,frame)，[+0x2c]=新帧=%s；Set…Visibility(h,flag)→FUN_6f876f90：位 2（0x4）＝!flag（与 Suspended 的位 1 分属两位）；"
                 "DestroyTextTag(h)→FUN_6f877060：查得未销毁表项→FUN_6f876f70（有帧则 FUN_6f0cee40(rec+0x2c) 删帧）、置位 4（0x10）销毁、槽压回空闲表 [mg+0x20]、计数 [mg+0x24]+1、活跃数 [mg+0x14]−1=%s；"
                 "**同句柄双销被位 4（0x10）拦截**（空闲表仅 1 项 [5]、active 保持 99，不同于闪电/贴花的别名怪癖）→ 第一次 CreateTextTag 复用槽 5（重初始化 flags=9、active+1），第二次空闲表空返 0（JASS null）=%s" % (a and b and c and c2 and c3, d and d2, e))


def section_s(pe, r, out, chk):
    """S 节：软浮点整数模型谱（大 N 随机向量逐位对拍 + 引擎 vs IEEE ulp 分布）。"""
    import random
    lines = out
    rnd = random.Random(0xE313)
    m = r.m

    def vec(n):  # 有限数域：指数非全 1（NaN/Inf 分支沿留，见 lines 尾注）
        out = []
        while len(out) < n:
            a, b = rnd.getrandbits(32), rnd.getrandbits(32)
            if (a & 0x7F800000) != 0x7F800000 and (b & 0x7F800000) != 0x7F800000:
                out.append((a, b))
        return out

    lines.append("## S 软浮点整数模型谱（FUN_6f0529d0 加／6f0528b0 减／6f0527e0 乘／6f052af0 除＝近似倒数；各 3000 随机位型向量逐位对拍 + 引擎 vs IEEE ulp 分布）")
    for name, fn, model, ieee in (
            ("add", 0x6F0529D0, soft_add_model, lambda a, b: struct.pack("<f", flt(a) + flt(b))),
            ("sub", 0x6F0528B0, soft_sub_model, lambda a, b: struct.pack("<f", flt(a) - flt(b))),
            ("mul", 0x6F0527E0, soft_mul_model, lambda a, b: struct.pack("<f", flt(a) * flt(b))),
            ("div", 0x6F052AF0, lambda a, b: fdiv_model(pe, a, b), lambda a, b: struct.pack("<f", flt(a) / flt(b)))):
        bad = 0
        hist = {}
        for a, b in vec(3000):
            buf = r.alloc(12)
            m.wf(buf, flt(a), flt(b))
            r.call(fn, args=(buf + 4,), ecx=buf, edx=buf)  # FUN_6f0529d0(ecx=&out, edx=&A, 栈=&B) ret 4；结果写 [ecx]
            got = m.r32(buf)
            want = model(a, b)
            if got != want:
                bad += 1
                continue
            try:
                ib = ieee(a, b)
                iv = struct.unpack("<I", ib)[0]
                d = ulp_dist(got, iv)
                hist[d] = hist.get(d, 0) + 1
            except Exception:
                pass
        top = sorted(hist.items(), key=lambda kv: -kv[1])[:6]
        ok = bad == 0
        lines.append("  %s：模型逐位不符 %d/3000；引擎 vs IEEE ulp 分布 top=%s（ulp=-1=异号）" % (name, bad, top))
        chk("s_softfloat_" + name, ok, "不符 %d" % bad)
    lines.append("  结论：引擎软浮点 +−×÷ 在有限数域全部为自定义整数实现（截断、无舍入位；除＝近似倒数表 0x6f952fc0）——"
                 "E-0211 增补N「+−×=IEEE」勘误候选（乘 1 ulp 47%、除 ≤5 ulp 99%）；NaN/Inf 特殊值分支未建模（沿留）")


# =====================================================================================
# A. Q1 昼夜时间推进与天空模型（CGameState 时钟域）
# =====================================================================================
A_SCALE_STAT_KEYS = (0x51515151, 0x52525252)
A_TOD_STAT_KEYS = (0x53535353, 0x54545454)


class WorldRig:
    """合成宿主＋CGameState 壳：host+0x1c=world；域解析桩把 (keyLo,keyHi) 映射到合成 stat。"""

    def __init__(self, r, rearm_stub=True):
        self.r = r
        m = r.m
        self.host = r.alloc(0x40)
        m.w32(0x6FBE4238, self.host)
        self.world = r.alloc(0x350)
        m.w32(self.host + 0x1C, self.world)
        self.stats = {}
        m.w32(self.world + 0x64, A_SCALE_STAT_KEYS[0], A_SCALE_STAT_KEYS[1])
        m.w32(self.world + 0x30, A_TOD_STAT_KEYS[0], A_TOD_STAT_KEYS[1])
        self.scale_stat = self.new_stat(*A_SCALE_STAT_KEYS)
        self.tod_stat = self.new_stat(*A_TOD_STAT_KEYS)
        self.eval = {}
        self.notify = []
        r.hook(0x6F037350, self._resolve)

        def _ev(mm, ab):
            st = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            mm.w32(mm.r32(ab), self.eval.get(st, 0))
            return 1, mm.r32(ab)

        def _notify(mm, ab):
            st = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            self.notify.append((st, mm.r32(mm.r32(ab))))
            return 1, 0

        r.hook(0x6F10D790, _ev)   # 值评估桩：out=eval[stat]（真实体＝FUN_6f108e10 时间戳评估，本窗不取）
        r.hook(0x6F10E2C0, _notify)  # float 差报桩：记录 (stat, diff)
        self.rearm = []
        if rearm_stub:
            r.stub(0x6F26DF90, 0, 0, self.rearm, "rearm")

    def _resolve(self, m, ab):
        lo = m.mu.reg_read(xr.UC_X86_REG_ECX)
        hi = m.mu.reg_read(xr.UC_X86_REG_EDX)
        return 0, self.stats.get((lo, hi), 0)

    def new_stat(self, lo, hi):
        st = self.r.alloc(0x90)
        self.r.m.w32(st + 0x70, 0, 0)
        self.r.m.w32(st + 0x78, 0, 0, bits(-3.4028235e38), bits(3.4028235e38))
        self.stats[(lo, hi)] = st
        return st

    def set_stat(self, st, base=0.0, vel=0.0, lo=-3.4028235e38, hi=3.4028235e38, ev=0.0):
        self.r.m.w32(st + 0x78, bits(base), bits(vel), bits(lo), bits(hi))
        self.eval[st] = bits(ev)


def section_a(pe, r, out, chk):
    w = WorldRig(r)
    m = r.m
    lines = out
    log_misc = []
    hook_misc(r, log_misc)

    # ---- A1 Get/SetTimeOfDayScale：钳制读＋差报＋重挂门 ----
    lines.append("\n## A1 Get/SetTimeOfDayScale（native 0x6f1e5a50 / 0x6f1f7060 真字节；域解析/值评估/差报为记录桩）")
    cases = [  # (base, vel, eval, lo, hi)
        (1.0, 0.0, 0.0, -3.4028235e38, 3.4028235e38),
        (0.5, 0.0, 0.0, -3.4028235e38, 3.4028235e38),
        (10.0, 0.0, 0.0, 0.0, 1.0),
        (-3.0, 0.0, 0.0, 0.0, 1.0),
        (0.25, 2.0, 0.5, 0.0, 1.0),
        (0.25, 2.0, 0.5, 0.0, 0.75),
        (0.1, -1.0, 0.05, 0.0, 1.0),
    ]
    bad = 0
    lines.append("  base vel eval | lo hi | 引擎读数（位型） | 模型 | 写 2.5 后差报 diff（引擎 / 模型） | 重挂次数")
    for base, vel, ev, lo, hi in cases:
        w.set_stat(w.scale_stat, base, vel, lo, hi, ev)
        got = r.call(0x6F1E5A50)
        # 模型：引擎软浮点整数模型 clamp(base + vel×eval)，钳制序 lo>v→lo；再 v>hi→hi
        want = clamp_bits(soft_add_model(bits(base), soft_mul_model(bits(vel), bits(ev))), bits(lo), bits(hi))
        w.notify.clear()
        w.rearm.clear()
        m.w32(w.world + 0x6C, 0)
        newp = r.alloc(4)
        m.wf(newp, 2.5)
        r.call(0x6F1F7060, args=(newp,))
        diffs = [d for st, d in w.notify if st == w.scale_stat]
        dmodel = soft_sub_model(bits(2.5), want)
        ok = got == want and len(diffs) == 1 and diffs[0] == dmodel and len(w.rearm) == 1
        bad += 0 if ok else 1
        lines.append("  %-6g %-4g %-5g | %-6s %-6s | %08x (%.9g) | %08x | %s (%08x) | %d%s" % (
            base, vel, ev, lo if abs(lo) < 1e30 else "-FLT_MAX", hi if abs(hi) < 1e30 else "FLT_MAX", got, flt(got), want,
            " ".join("%08x" % d for d in diffs), dmodel, len(w.rearm), "" if ok else "   <-- MISMATCH"))
    chk("a1_scale_get_set", bad == 0, "不符 %d" % bad)

    # ---- A2 SuspendTimeOfDay：置位/清位、令牌释放序、清零重挂 ----
    lines.append("\n## A2 SuspendTimeOfDay（native 0x6f1f8870 真字节；令牌虚表为记录桩；FUN_6f26df90 重挂为记录桩）")
    vlog = []

    def new_token(rc):
        tok = r.alloc(0x10)
        vt = r.vlog([0, 8], vlog, "token", argc=0)
        m.w32(tok, vt, rc, 0, 0)
        return tok

    bad = 0
    seq = []
    m.w32(w.world + 0x6C, 0)
    m.w32(w.world + 0x70, new_token(1))
    vlog.clear()
    w.rearm.clear()
    r.call(0x6F1F8870, args=(1,))
    a = (m.r32(w.world + 0x6C), m.r32(w.world + 0x70), [v[1] for v in vlog], len(w.rearm))
    seq.append(("suspend(True) rc=1", a))
    ok = a == (1, 0, [8, 0], 0)
    bad += 0 if ok else 1
    lines.append("  suspend(True)，令牌引用计数=1 → flags=%d token=%d 虚调用序=%s 重挂=%d %s" % (a[0], a[1], a[2], a[3], "" if ok else "<-- MISMATCH"))
    m.w32(w.world + 0x70, new_token(2))
    vlog.clear()
    w.rearm.clear()
    r.call(0x6F1F8870, args=(1,))
    a = (m.r32(w.world + 0x6C), m.r32(w.world + 0x70), [v[1] for v in vlog], len(w.rearm))
    ok = a == (1, 0, [8], 0)
    bad += 0 if ok else 1
    lines.append("  suspend(True)，令牌引用计数=2 → flags=%d token=%d 虚调用序=%s（引用未归零不析构）%s" % (a[0], a[1], a[2], "" if ok else "<-- MISMATCH"))
    vlog.clear()
    r.call(0x6F1F8870, args=(1,))
    a = (m.r32(w.world + 0x6C), m.r32(w.world + 0x70), [v[1] for v in vlog])
    ok = a == (1, 0, [])
    bad += 0 if ok else 1
    lines.append("  suspend(True) 再调（无令牌）→ flags=%d 虚调用=%s %s" % (a[0], a[2], "" if ok else "<-- MISMATCH"))
    w.rearm.clear()
    r.call(0x6F1F8870, args=(0,))
    a = (m.r32(w.world + 0x6C), len(w.rearm))
    ok = a == (0, 1)
    bad += 0 if ok else 1
    lines.append("  suspend(False)，flags=1 → flags=%d 重挂=%d %s" % (a[0], a[1], "" if ok else "<-- MISMATCH"))
    w.rearm.clear()
    r.call(0x6F1F8870, args=(0,))
    a = (m.r32(w.world + 0x6C), len(w.rearm))
    ok = a == (0, 1)
    bad += 0 if ok else 1
    lines.append("  suspend(False) 再调（flags 已 0）→ flags=%d 重挂=%d（原版每次清位到 0 都重挂）%s" % (a[0], a[1], "" if ok else "<-- MISMATCH"))
    m.w32(w.world + 0x6C, 5)
    w.rearm.clear()
    r.call(0x6F1F8870, args=(0,))
    a = (m.r32(w.world + 0x6C), len(w.rearm))
    ok = a == (4, 0)
    bad += 0 if ok else 1
    lines.append("  suspend(False)，flags=5 → flags=%d 重挂=%d（余位非零不重挂）%s" % (a[0], a[1], "" if ok else "<-- MISMATCH"))
    m.w32(w.world + 0x6C, 0)
    w.set_stat(w.scale_stat, 1.0, 0.0)
    w.rearm.clear()
    r.call(0x6F1F7060, args=(r.alloc(4),))
    a = len(w.rearm)
    ok = a == 1
    bad += 0 if ok else 1
    lines.append("  SetTimeOfDayScale(0.0)，flags=0 → 重挂=%d %s" % (a, "" if ok else "<-- MISMATCH"))
    m.w32(w.world + 0x6C, 1)
    w.rearm.clear()
    r.call(0x6F1F7060, args=(r.alloc(4),))
    a = len(w.rearm)
    ok = a == 0
    bad += 0 if ok else 1
    lines.append("  SetTimeOfDayScale(0.0)，flags=1 → 重挂=%d（暂停中改速率不重挂）%s" % (a, "" if ok else "<-- MISMATCH"))
    chk("a2_suspend_resume", bad == 0, "不符 %d" % bad)


def install_clock_stubs(r, w, mover=True):
    """时钟域记录桩：FUN_6f03adf0 属性读（返回 scale_box）、FUN_6f03af40 推进器工厂、FUN_6f03aeb0 监听器工厂（真体均 ret 定长，桩按真体 argc 弹栈）。"""
    scale_box = {"v": bits(1.0)}
    movers = []
    listeners = []
    tokn = [0]

    def new_token():
        tokn[0] += 1
        tok = r.alloc(0x10)
        r.m.w32(tok, r.vlog([0, 8], [], "tok%d" % tokn[0]), 1, tokn[0], 0)
        return tok

    def _get(mm, ab):
        mm.w32(mm.r32(ab), scale_box["v"])
        return 1, 0

    def _mover(mm, ab):  # FUN_6f03af40(cell, &out, &rate, &extra) ret 0xc
        movers.append((mm.r32(ab + 8), mm.r32(mm.r32(ab + 4))))
        tok = new_token()
        mm.w32(mm.r32(ab), tok)
        return 3, mm.r32(ab)

    def _listener(mm, ab):  # FUN_6f03aeb0(cell, &out, dir, &limit, key, ctx, 0) ret 0x18
        listeners.append((flt(mm.r32(mm.r32(ab + 8))), mm.r32(ab + 4), mm.r32(ab + 12), mm.r32(ab + 16)))
        tok = new_token()
        mm.w32(mm.r32(ab), tok)
        return 6, mm.r32(ab)

    r.hook(0x6F03ADF0, _get)
    r.hook(0x6F03AEB0, _listener)
    if mover:
        r.hook(0x6F03AF40, _mover)
    return scale_box, movers, listeners


def section_a2(pe, r, out, chk):
    """A3 重挂速率／A4 回卷跳表（独立 Rig：桩集合与 section_a 不同）。"""
    w = WorldRig(r, rearm_stub=False)
    m = r.m
    lines = out
    log_misc = []
    hook_misc(r, log_misc)
    scale_box, movers, listeners = install_clock_stubs(r, w)

    def new_token():
        tok = r.alloc(0x10)
        m.w32(tok, r.vlog([0, 8], [], "tok-gate"), 1, 1, 0)
        return tok

    # ---- A3 FUN_6f26df90 重挂：速率公式与两段门 ----
    lines.append("\n## A3 FUN_6f26df90 重挂钟（真字节；Misc 读/推进器与监听器工厂/属性读为记录桩）")
    lines.append("  scale DayHours DayLength | 推进器速率（引擎位型，值） | 模型（fdiv(fmul(scale,DayHours),DayLength)） | IEEE a×h/l | ulp | 监听器 (limit, dir, key, ctx)")
    bad = 0
    cases = [(1.0, 24.0, 480.0), (0.5, 24.0, 480.0), (0.0, 24.0, 480.0), (2.0, 24.0, 480.0), (10.0, 24.0, 480.0), (0.1, 24.0, 480.0),
             (1.0, 24.0, 240.0), (3.0, 12.0, 600.0), (0.333, 24.0, 480.0), (-1.0, 24.0, 480.0), (0.07, 24.0, 480.0), (1.0, 24.0, 1440.0)]
    for sc, h, l in cases:
        scale_box["v"] = bits(sc)
        MISC_KEYS.clear()
        MISC_KEYS["DayLength"] = bits(l)
        MISC_KEYS["DayHours"] = bits(h)
        m.w32(w.world + 0x70, 0)
        m.w32(w.world + 0x74, 0)
        movers.clear()
        listeners.clear()
        log_misc.clear()
        r.call(0x6F26DF90, ecx=w.world)
        got = movers[0][1] if movers else None
        model = fdiv_model(pe, soft_mul_model(bits(sc), bits(h)), bits(l))
        ieee = bits(f32(f32(sc * h) / l)) if l else 0
        d = ulp_dist(got, ieee) if got is not None else None
        keys = [k for _s, k, _v in log_misc]
        ok = (got == model and keys == ["DayLength", "DayHours", "DayHours"]
              and listeners == [(h, 1, 0x80262, w.world)]
              and m.r32(w.world + 0x70) != 0 and m.r32(w.world + 0x74) != 0)
        bad += 0 if ok else 1
        lines.append("  %-6g %-8g %-9g | %08x (%.9g) | %08x | %08x | %s | (%g, %d, 0x%05x, world)%s" % (
            sc, h, l, got, flt(got), model, ieee, d, listeners[0][0] if listeners else float("nan"), listeners[0][1] if listeners else -1,
            listeners[0][2] if listeners else 0, "" if ok else "   <-- MISMATCH keys=%s" % keys))
    chk("a3_rearm_rate", bad == 0, "不符 %d" % bad)
    # 门：推进器令牌已在 → 跳过第一段（不再算速率、不读 DayLength）；监听器令牌已在 → 跳过第二段
    m.w32(w.world + 0x70, new_token())
    m.w32(w.world + 0x74, 0)
    movers.clear()
    listeners.clear()
    log_misc.clear()
    r.call(0x6F26DF90, ecx=w.world)
    ok = movers == [] and len(listeners) == 1 and [k for _s, k, _v in log_misc] == ["DayHours"]
    chk("a3_rearm_gate_mover", ok, "movers=%s listeners=%d" % (movers, len(listeners)))
    lines.append("  门①：[world+0x70] 已有推进器令牌 → 不再计算速率（Misc 仅读 DayHours 一次），监听器仍建=%s" % ok)
    m.w32(w.world + 0x70, 0)
    m.w32(w.world + 0x74, new_token())
    movers.clear()
    listeners.clear()
    log_misc.clear()
    old70 = m.r32(w.world + 0x70)
    r.call(0x6F26DF90, ecx=w.world)
    ok = len(movers) == 1 and listeners == [] and [k for _s, k, _v in log_misc] == ["DayLength", "DayHours"]
    chk("a3_rearm_gate_listener", ok, "movers=%d listeners=%s" % (len(movers), listeners))
    lines.append("  门②：[world+0x74] 已有上穿监听器 → 推进器仍建=%s，监听器不重建=%s" % (len(movers) == 1, listeners == []))

    # ---- A4 FUN_6f26b550 事件分派跳表 ----
    lines.append("\n## A4 CGameState::vt+0x0c FUN_6f26b550 按事件键分派（真字节；各臂被调体为记录桩）")
    hits = []
    for name, addr, argc in (("daynight", 0x6F266020, 0), ("b3f0", 0x6F26B3F0, 1), ("b620", 0x6F26B620, 0), ("b540", 0x6F26B540, 0),
                             ("de20", 0x6F26DE20, 1), ("e90", 0x6F233E90, 0)):
        r.stub(addr, 1, argc, hits, name)
    w.set_stat(w.tod_stat, 7.5)
    evt = r.alloc(0x10)
    idx_tab = bytes(m.mu.mem_read(0x6F26B5F0, 16))
    tg_tab = [m.r32(0x6F26B5D4 + 4 * k) for k in range(7)]
    label = {0x6F26B571: "wrap", 0x6F26B58D: "daynight", 0x6F26B59B: "b3f0", 0x6F26B5AA: "de20", 0x6F26B5B8: "b620", 0x6F26B5C6: "b540", 0x6F26B5CB: "ret1"}
    lines.append("  索引表 0x6f26b5f0[0..15]=" + idx_tab.hex(" ") + "；目标表 0x6f26b5d4=" + " ".join("0x%08x(%s)" % (t, label.get(t, "?")) for t in tg_tab))
    lines.append("  事件键 | 索引 | 目标臂 | 引擎实际命中 | eax | TIME_OF_DAY 差报")
    bad = 0
    for key in [0x80261] + list(range(0x80262, 0x80272)) + [0x80272, 0, 0x7FFFFF]:
        m.w32(evt, 0, 0, key)
        hits.clear()
        w.notify.clear()
        eax = r.call(0x6F26B550, args=(evt,), ecx=w.world)
        inside = 0 <= _s32(key + 0xFFF7FD9E) <= 15
        exp = label.get(tg_tab[idx_tab[key - 0x80262]], "?") if inside else "ret1(default)"
        names = [h[0] for h in hits]
        diffs = [d for st, d in w.notify if st == w.tod_stat]
        got = "wrap" if diffs else ("de20" if names[:1] == ["de20"] else ("+".join(names) if names else "ret1"))
        exp_names = {"wrap": [], "daynight": ["daynight"], "b3f0": ["b3f0"], "b620": ["b620"], "b540": ["b540"], "de20": ["de20", "e90"],
                     "ret1": [], "ret1(default)": []}[exp]
        ok = got == exp.replace("ret1(default)", "ret1") and names == exp_names and eax == 1
        if exp == "wrap":
            dm = soft_sub_model(0, clamp_bits(soft_add_model(bits(7.5), 0), bits(-3.4028235e38), bits(3.4028235e38)))
            ok = ok and diffs == [dm]
        bad += 0 if ok else 1
        lines.append("  0x%05x | %3s | %-12s | %-12s | %d | %s%s" % (
            key, ("%d" % idx_tab[key - 0x80262]) if inside else "-", exp, got, eax, " ".join("%08x" % d for d in diffs) if diffs else "-", "" if ok else "   <-- MISMATCH"))
    chk("a4_wrap_dispatch", bad == 0, "不符 %d" % bad)


def section_a3(pe, r, out, chk):
    """A5 昼夜判别／A6 模型与天空（独立 Rig：FUN_6f266020 须保持真体，不被 A4 的臂桩替换）。"""
    w = WorldRig(r, rearm_stub=False)
    m = r.m
    lines = out
    log_misc = []
    hook_misc(r, log_misc)
    scale_box, movers, listeners = install_clock_stubs(r, w)

    # ---- A5 FUN_6f266020 昼夜判别与 Dawn/Dusk 监听 ----
    lines.append("\n## A5 FUN_6f266020 昼夜判别（真字节；Misc 读/监听器工厂/整型读写/事件发射为记录桩；Dawn/Dusk 加减走真实软浮点）")
    vt_events = []
    int_writes = []
    isday_old = [0]
    ui_calls = []
    r.stub(0x6F039900, 0, 1, int_writes, "isday_set")
    r.hook(0x6F039860, lambda mm, ab: (0, isday_old[0]))

    def _ui(mm, ab):  # cdecl 五参（调用站 add esp,0x14）→ 桩不弹栈
        ui_calls.append([mm.r32(ab + 4 * k) for k in range(5)])
        return 0, 0

    r.hook(0x6F661060, _ui)

    def _vt5(mm, ab):
        vt_events.append((mm.r32(ab), mm.r32(ab + 4), mm.mu.reg_read(xr.UC_X86_REG_ECX)))
        return 2, 0

    vvt = r.vtable({4: 0x6F0562E0, 5: _vt5}, "world")
    m.w32(w.world, vvt)
    lis = listeners  # FUN_6f03aeb0 记录桩：(limit, dir, key, ctx)
    releases = []

    def old_tok():  # 既有的 Dawn/Dusk 监听令牌（引用计数 1；释放序 vt+8 → 计数归零 → vt+0）
        tok = r.alloc(0x10)
        m.w32(tok, r.vlog([0, 8], releases, "oldtok"), 1, 1, 0)
        return tok

    bad = 0
    eps = m.r32(0x6FB5939C)
    lines.append("  eps=[0x6fb5939c]=%08x (%.9g)；监听器实参 (dir, limit)：" % (eps, flt(eps))
                 + "T<Dawn：(1,Dawn+eps)→+0x78；Dawn<=T<Dusk：(0,Dawn-eps)→+0x78、(1,Dusk+eps)→+0x7c；T>=Dusk：(0,Dusk-eps)→+0x7c；"
                 + "入口先释放两枚旧令牌（各 vt+8 → 引用归零 → vt+0）")
    lines.append("  T | old | 监听器 (dir, limit 位型) | 占用槽 | isDay 写 | vt+0x14 事件键 | FUN_6f661060 实参")
    for T in (0.0, 5.99, 6.0, 6.01, 12.0, 17.99, 18.0, 23.99):
        for old in (0, 1):
            scale_box["v"] = bits(T)
            isday_old[0] = old
            MISC_KEYS.clear()
            MISC_KEYS["Dawn"] = bits(6.0)
            MISC_KEYS["Dusk"] = bits(18.0)
            m.w32(w.world + 0x78, old_tok())
            m.w32(w.world + 0x7C, old_tok())
            lis.clear()
            int_writes.clear()
            vt_events.clear()
            ui_calls.clear()
            releases.clear()
            r.call(0x6F266020, ecx=w.world)
            n_new = 1 if T < 6.0 or T >= 18.0 else 2
            rel_ok = [v[1] for v in releases] == [8, 0, 8, 0]
            dawn_p, dawn_m = soft_add_model(bits(6.0), eps), soft_sub_model(bits(6.0), eps)
            dusk_p, dusk_m = soft_add_model(bits(18.0), eps), soft_sub_model(bits(18.0), eps)
            if T < 6.0:
                exp_l, exp_slots, exp_day = [(1, dawn_p)], [0x78], 0
            elif T < 18.0:
                exp_l, exp_slots, exp_day = [(0, dawn_m), (1, dusk_p)], [0x78, 0x7C], 1
            else:
                exp_l, exp_slots, exp_day = [(0, dusk_m)], [0x7C], 0
            got_l = [(d, bits(lv)) for (lv, d, k, c) in lis]
            got_slots = [o for o, v in ((0x78, m.r32(w.world + 0x78)), (0x7C, m.r32(w.world + 0x7C))) if v not in (0, 0x11110000, 0x11110004)]
            exp_w = [exp_day] if exp_day != old else []
            exp_k = [0x80264 if exp_day else 0x80265] if exp_day != old else []
            ok = (got_l == exp_l and got_slots == exp_slots and [v[3][0] for v in int_writes] == exp_w
                  and [e[0] for e in vt_events] == exp_k and all(k == 0x80263 and c == w.world for (lv, d, k, c) in lis)
                  and len(ui_calls) == (1 if exp_day != old else 0)
                  and (not ui_calls or (ui_calls[0][0] == 0x6F266010 and ui_calls[0][2:] == [4, 6, 0x1F] and vt_events and ui_calls[0][1] == vt_events[0][1]))
                  and (not vt_events or vt_events[0][2] == w.world) and rel_ok and len(lis) == n_new)
            bad += 0 if ok else 1
            lines.append("  %-6g | %d | %s | %s | %s | %s | %s%s" % (
                T, old, " ".join("(%d, %08x=%.7g)" % (d, b, flt(b)) for (d, b) in got_l), "+".join("0x%x" % s for s in got_slots),
                [v[3][0] for v in int_writes], ["0x%05x" % e[0] for e in vt_events],
                ["(0x%08x, evt, %d, %d, 0x%x)" % tuple(u[:1] + u[2:]) for u in ui_calls], "" if ok else "   <-- MISMATCH"))
    chk("a5_daynight_eval", bad == 0, "不符 %d" % bad)

    # ---- A6 SetDayNightModels / SetSkyModel ----
    lines.append("\n## A6 SetDayNightModels(0x6f1f4940) / SetSkyModel(0x6f1f6650)（native 与光照域体 FUN_6f366f10/FUN_6f36d620 真字节；CGameUI getter/模型对象工厂/装载请求为记录桩）")
    ui_box = {"p": 0}
    r.hook(0x6F34F3A0, lambda mm, ab: (0, ui_box["p"]))  # ECX=1/EDX=0 寄存器传参，零栈参
    model_log = []

    def _new_model(mm, ab):  # FUN_6f1850d0(kind)：零栈参
        obj = r.alloc(0x80)
        m.w32(obj, r.vtable({0: (lambda a, b: (1, b))}, "model"), 0)
        model_log.append(("new", mm.mu.reg_read(xr.UC_X86_REG_ECX), obj))
        return 0, obj

    r.hook(0x6F1850D0, _new_model)

    def _default_name(mm, ab):  # FUN_6f6a7700(0,0,0) ret 0xc
        model_log.append(("default", [mm.r32(ab + 4 * k) for k in range(3)]))
        return 3, 0x5A5A5A5A

    r.hook(0x6F6A7700, _default_name)

    def _setname(mm, ab):  # FUN_6f186a90(obj, name, default) ret 4
        model_log.append(("setname", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX), mm.r32(ab)))
        return 1, 0

    r.hook(0x6F186A90, _setname)
    cb = []

    def _cb_a(mm, ab):  # FUN_6f18ed70(obj, cb, ctx, 0) ret 0xc，EDX=0
        cb.append(("ed70", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8), mm.mu.reg_read(xr.UC_X86_REG_EDX)))
        return 3, 0

    def _cb_b(mm, ab):  # FUN_6f18ecb0(obj, cb, ctx, 0) ret 0xc，EDX=1
        cb.append(("ecb0", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8), mm.mu.reg_read(xr.UC_X86_REG_EDX)))
        return 3, 0

    r.hook(0x6F18ED70, _cb_a)
    r.hook(0x6F18ECB0, _cb_b)
    loads = []
    for site in (0x6F366FA1, 0x6F367032, 0x6F36D6C7):  # call FUN_6f186590(obj, 1, 0, EDX=&tag) ret 8 后随 fstp st(0)：站点桩记录并跳过
        def _h(mm):
            esp = mm.mu.reg_read(xr.UC_X86_REG_ESP)
            tagp = mm.mu.reg_read(xr.UC_X86_REG_EDX)
            loads.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(esp), mm.r32(esp + 4), mm.r32(tagp)))  # 站点在 call 之前：栈顶即首参
            mm.mu.reg_write(xr.UC_X86_REG_ESP, esp + 8)
        r.site_skip(site, 7, _h)
    released = []
    r.stub(0x6F04F1A0, 0, 0, released, "release")  # 裸 ret：零栈参
    rcstr = []
    r.stub(0x6F051310, 0, 1, rcstr, "rcstr_assign")
    slogs = []
    r.hook_strings(slogs)
    light = r.alloc(0x400)
    ui = r.alloc(0x400)  # CGameUI 壳须覆盖 +0x3bc（光照域槽）
    m.w32(ui + 0x3BC, light)
    d_day, d_night, s_sky = r.str_id("DN_Day.mdx"), r.str_id("DN_Night.mdx"), r.str_id("Sky.mdx")
    bad = 0
    ui_box["p"] = 0
    r.call(0x6F1F4940, args=(d_day, d_night))
    r.call(0x6F1F6650, args=(s_sky,))
    ok = model_log == [] and cb == [] and loads == [] and rcstr == [] and slogs == []
    bad += 0 if ok else 1
    lines.append("  CGameUI 单例为空 → 两 native 零动作=%s" % ok)
    ui_box["p"] = ui
    r.call(0x6F1F4940, args=(d_day, d_night))
    day_obj, night_obj = m.r32(light + 0x338), m.r32(light + 0x33C)
    ok = (day_obj != 0 and night_obj != 0 and day_obj != night_obj
          and [x for x in model_log if x[0] == "setname"] == [("setname", day_obj, r.jass[d_day], 0x5A5A5A5A), ("setname", night_obj, r.jass[d_night], 0x5A5A5A5A)]
          and [x[1] for x in model_log if x[0] == "new"] == [1, 1]
          and cb == [("ed70", day_obj, 0x6F36EA90, light, 0, 0), ("ecb0", day_obj, 0x6F362650, light, 0, 1),
                     ("ed70", night_obj, 0x6F36EA90, light, 0, 0), ("ecb0", night_obj, 0x6F362650, light, 0, 1)]
          and loads == [(day_obj, 1, 0, 4), (night_obj, 1, 0, 4)] and rcstr == [] and m.r32(light + 0x354) == 0
          and [x for x in model_log if x[0] == "default"] == [("default", [0, 0, 0])] * 2)
    bad += 0 if ok else 1
    lines.append("  SetDayNightModels(day, night) → 惰建 day/night 模型对象各一（[light+0x338]/[light+0x33c]）；设名=各自串；"
                 "回调 (0x6f36ea90, ctx=light, 0)+(0x6f362650, ctx=light, 0, edx=1)；装载请求 FUN_6f186590(obj,1,0,&4)×2；天空槽与 RCString 不动=%s" % ok)
    model_log.clear()
    cb.clear()
    loads.clear()
    r.call(0x6F1F4940, args=(0, d_night))
    ok = (m.r32(light + 0x338) == day_obj and m.r32(light + 0x33C) == night_obj and m.r32(light + 0x33C) != 0
          and [x for x in model_log if x[0] == "new"] == [] and [x for x in model_log if x[0] == "setname"] == [("setname", night_obj, r.jass[d_night], 0x5A5A5A5A)]
          and len(loads) == 1 and loads[0][0] == night_obj and len(cb) == 2 and rcstr == [])
    bad += 0 if ok else 1
    lines.append("  SetDayNightModels(null, night) 再调 → day 段整体跳过（[light+0x338] 保持；native 仍以 id 0 调串函数得 NULL）；night 段复用既有对象并重设名/回调/装载=%s" % ok)
    model_log.clear()
    cb.clear()
    loads.clear()
    rcstr.clear()
    released.clear()
    r.call(0x6F1F6650, args=(s_sky,))
    sky_obj = m.r32(light + 0x354)
    ok = (sky_obj != 0 and [x for x in model_log if x[0] == "setname"] == [("setname", sky_obj, r.jass[s_sky], 0x5A5A5A5A)]
          and cb == [("ed70", sky_obj, 0x6F36EA90, light, 0, 0), ("ecb0", sky_obj, 0x6F36EA70, light, 0, 1)]
          and loads == [(sky_obj, 1, 0, 4)] and [(x[1], x[3][0]) for x in rcstr] == [(light + 0x348, r.jass[s_sky])] and released == [] and m.r32(light + 0x35C) == 0
          and model_log == [("new", 1, sky_obj), ("default", [0, 0, 0]), ("setname", sky_obj, r.jass[s_sky], 0x5A5A5A5A)])
    bad += 0 if ok else 1
    lines.append("  SetSkyModel(sky) → 旧 [light+0x354] 为空不释放；[light+0x354]=新对象(名=sky)、[light+0x35c]=0；"
                 "回调 (0x6f36ea90, light, 0)+(0x6f36ea70, light, 0, edx=1)；RCString[light+0x348]:=sky=%s" % ok)
    model_log.clear()
    cb.clear()
    loads.clear()
    rcstr.clear()
    released.clear()
    r.call(0x6F1F6650, args=(s_sky,))
    sky2 = m.r32(light + 0x354)
    ok = (released == [("release", sky_obj, 0, [])] and sky2 != 0 and sky2 != sky_obj and [(x[1], x[3][0]) for x in rcstr] == [(light + 0x348, r.jass[s_sky])]
          and [x for x in model_log if x[0] == "setname"] == [("setname", sky2, r.jass[s_sky], 0x5A5A5A5A)] and len(loads) == 1)
    bad += 0 if ok else 1
    lines.append("  SetSkyModel(sky) 再调（非空）→ 先 release 旧对象再建新对象（天空每次整体重建，不同于 day/night 的惰建复用）=%s" % ok)
    model_log.clear()
    cb.clear()
    loads.clear()
    rcstr.clear()
    released.clear()
    r.call(0x6F1F6650, args=(0,))
    ok = (released == [("release", sky2, 0, [])] and m.r32(light + 0x354) == 0 and m.r32(light + 0x35C) == 0
          and model_log == [] and cb == [] and loads == [] and [(x[1], x[3][0]) for x in rcstr] == [(light + 0x348, 0)])
    bad += 0 if ok else 1
    lines.append("  SetSkyModel(null) → release(旧对象)、[light+0x354]=0、[light+0x35c]=0、不建对象、RCString[light+0x348]:=0=%s" % ok)
    ok = slogs == [d_night, d_day, d_night, 0, s_sky, s_sky]
    bad += 0 if ok else 1
    lines.append("  串访问序 FUN_6f0516f0(night, day | night, 0 | sky | sky)：SetDayNightModels 对空 id 仍调串函数（id 0→NULL，由光照域体判零跳过）；SetSkyModel 入口判零不调=%s" % ok)
    chk("a6_models_sky", bad == 0, "不符 %d" % bad)


# =====================================================================================
# B. Q2 特效与闪电
# =====================================================================================
class LightningRig:
    """真实闪电管理器：ctor FUN_6f879fa0(0x30 B) 真字节；FUN_6f766760 取管理器替身恒返本管理器。"""

    def __init__(self, r):
        self.r = r
        self.mgr = r.alloc(0x30)
        r.call(0x6F879FA0, ecx=self.mgr)
        rig = self
        r.hook(0x6F766760, lambda mm, ab: (0, rig.mgr))

    def rec(self, idx):
        return self.r.m.r32(self.r.m.r32(self.mgr + 8) + 4 * idx)

    def flags(self, idx):
        return self.r.m.r32(self.r.m.r32(self.mgr + 0x28) + 4 * idx)

    def free_list(self):
        m = self.r.m
        n, arr = m.r32(self.mgr + 0x14), m.r32(self.mgr + 0x18)
        return [m.r32(arr + 4 * k) for k in range(n)]

    def active(self):
        m = self.r.m
        return [m.r32(m.r32(self.mgr + 8) + 4 * k) for k in range(m.r32(self.mgr + 4))]


def pack_color(r, g, b, a):
    """SetLightningColor 打包模型：byte=(int)(c×255.0f) 截断后取低 8 位；A<<24|R<<16|G<<8|B。"""
    return sum(((cvttss2si(soft_mul_model(bits(c), bits(255.0))) & 0xFF) << s) for c, s in ((a, 24), (r, 16), (g, 8), (b, 0)))


def section_b(pe, r, out, chk):
    m = r.m
    lines = out
    lm = LightningRig(r)
    r.hook_strings()
    tex_set = []
    r.hook(0x6F87B310, lambda mm, ab: (tex_set.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab))), (1, 0))[1])
    r.stub(0x6F04F200, 0x777, 0, None, None)

    # ---- B1 SetLightningColor：截断打包 ----
    lines.append("\n## B1 SetLightningColor(0x6f1f5e00)→FUN_6f76f580→FUN_6f87b1e0（native 与访问体真字节；管理器为真实构造；记录由真实 FUN_6f87a1f0 建）")
    A, B = r.alloc(12), r.alloc(12)
    m.wf(A, 1.0, 2.0, 3.0)
    m.wf(B, 4.0, 5.0, 6.0)
    r.call(0x6F87A1F0, args=(A, B, bits(1.0), bits(2.0), 0x11223344, bits(3.0), bits(4.0), bits(5.0), 0x777), ecx=lm.mgr)
    rec = lm.rec(0)
    ok = (m.r32(rec, 3) == [bits(1.0), bits(2.0), bits(3.0)] and m.r32(rec + 0xC, 3) == [bits(4.0), bits(5.0), bits(6.0)]
          and m.rf(rec + 0x18) == 1.0 and m.rf(rec + 0x1C) == 2.0 and m.r32(rec + 0x38) == 0x11223344
          and m.rf(rec + 0x3C) == 3.0 and m.rf(rec + 0x40) == 4.0 and m.rf(rec + 0x44) == 5.0 and m.r32(rec + 0x48) == 1
          and tex_set == [(rec, 0x777)] and lm.active() == [rec] and lm.flags(0) == 1)
    chk("b3_create_record_layout", ok, "rec=%s" % [hex(v) for v in m.r32(rec, 0x4c // 4)])
    lines.append("  FUN_6f87a1f0(mgr,&A,&B,f0,f1,color,f2,f3,f4,tex) ret 0x24 →索引 0：记录 +0=A(x,y,z)、+0xc=B、+0x18=f0、+0x1c=f1、+0x38=color、+0x3c=f2、+0x40=f3、+0x44=f4、+0x48 脏位=1；FUN_6f87b310(rec,tex)；活动表=[rec]、旗表=1=%s" % ok)
    vecs = [(1.0, 1.0, 1.0, 1.0), (0.0, 0.0, 0.0, 0.0), (0.5, 0.25, 0.75, 1.0), (1.5, 2.0, -0.5, -1.0), (255.0, 256.5, 1e10, float("nan")),
            (float("inf"), 0.003, 0.004, -0.004), (0.1, 0.2, 0.3, 0.4), (0.996, 0.99, 1.004, 2.55), (-0.0039, 8388608.0, 1e-40, -0.0)]
    bad = 0
    lines.append("  r g b a（JASS real）| 引擎 [rec+0x38] | 模型 A<<24|R<<16|G<<8|B（逐分量 (int)(c×255) &0xff）| IEEE 钳制对照")
    for rr, gg, bb, aa in vecs:
        pr, pg, pb, pa = r.fcell(rr), r.fcell(gg), r.fcell(bb), r.fcell(aa)
        h = r.call(0x6F1F5E00, args=(1, pr, pg, pb, pa))
        got = m.r32(rec + 0x38)
        model = pack_color(rr, gg, bb, aa)
        ieee = 0
        for c, s in ((aa, 24), (rr, 16), (gg, 8), (bb, 0)):
            v = max(0.0, min(255.0, f32(c * 255.0))) if c == c else 0.0
            ieee |= (int(v) & 0xFF) << s
        bad += 0 if (h == 1 and got == model) else 1
        lines.append("  %-8g %-8g %-8g %-8g | %08x | %08x | %08x%s" % (rr, gg, bb, aa, got, model, ieee, "" if got == model else "   <-- MISMATCH"))
    chk("b1_set_color_pack", bad == 0, "不符 %d" % bad)
    h = r.call(0x6F1F5E00, args=(0, pr, pg, pb, pa))
    chk("b1_set_color_null", h == 0, "h=0 → %d" % h)
    lines.append("  SetLightningColor(h=0) → 0，不触管理器")

    # ---- B2 GetLightningColor*：byte÷255.0（引擎除法整数模型） ----
    lines.append("\n## B2 GetLightningColorA/R/G/B(0x6f1e2fb0/0x6f1e30a0/0x6f1e3050/0x6f1e3000)→FUN_6f76dee0→FUN_6f87a740（真字节；int→real 与除法走真实软浮点）")
    bad = 0
    lines.append("  [rec+0x38] | 引擎 A R G B（位型） | 模型 fdiv(byte,255) | IEEE byte/255 | ulp")
    for color in (0xFFFFFFFF, 0x00000000, 0x8040C020, 0x01FFFE80, 0x7F7F7F7F, 0x12345678, 0xFE100000):
        m.w32(rec + 0x38, color)
        got = [r.call(fn, args=(1,)) for fn in (0x6F1E2FB0, 0x6F1E30A0, 0x6F1E3050, 0x6F1E3000)]  # JASS real 返回值＝EAX 内的 float 位型
        comp = [(color >> 24) & 0xFF, (color >> 16) & 0xFF, (color >> 8) & 0xFF, color & 0xFF]
        model = [fdiv_model(pe, bits(float(c)), bits(255.0)) for c in comp]
        ieee = [bits(float(c) / 255.0) for c in comp]
        bad += 0 if got == model else 1
        lines.append("  %08x | %s | %s | %s | %s" % (color, " ".join("%08x" % v for v in got), " ".join("%08x" % v for v in model),
                                                    " ".join("%08x" % v for v in ieee), " ".join(str(ulp_dist(a, b)) for a, b in zip(got, ieee))))
    chk("b2_get_color_unpack", bad == 0, "不符 %d" % bad)
    got = [r.call(fn, args=(0,)) for fn in (0x6F1E2FB0, 0x6F1E30A0, 0x6F1E3050, 0x6F1E3000)]
    chk("b2_get_color_null", got == [0, 0, 0, 0], str(got))
    lines.append("  h=0 → 四 getter 均返 0（空 real）")

    # ---- B3 AddLightning/Ex・MoveLightning/Ex・DestroyLightning 全链 ----
    lines.append("\n## B3 AddLightning/Ex・MoveLightning/Ex・DestroyLightning（native 真字节；地面高 FUN_6f6320b0 与 checkVisibility FUN_6f1c0130 为站点/记录桩；LightningData 行查表 FUN_6f76a310 为记录桩）")
    rows = {}
    lookups = []
    rowlog = []

    def _lookup(mm, ab):  # FUN_6f76a310(ecx=表, edx=?, 栈=name) ret 4
        name = cstr_at(mm, mm.r32(ab))
        lookups.append(name)
        return 1, rows.get(name, 0)

    r.hook(0x6F76A310, _lookup)
    r.stub(0x6F762860, 0, 0, rowlog, "FUN_6f762860")
    gz_calls = []
    gz = {"on": False}

    def gz_model(x, y):
        return bits(f32(100.0 + f32(x * 0.001) + f32(y * 0.002)))

    def site_call(tag):
        def h(mm):
            esp = mm.mu.reg_read(xr.UC_X86_REG_ESP)
            gz_calls.append((tag, flt(mm.r32(esp)), flt(mm.r32(esp + 4)), mm.r32(esp + 8), mm.mu.reg_read(xr.UC_X86_REG_ECX)))  # 站点在 call 之前：[esp]=x,[esp+4]=y,[esp+8]=1
            mm.mu.reg_write(xr.UC_X86_REG_ESP, esp + 12)  # 被跳过的真实体 ret 0xc
            gz["on"] = True
        return h

    def site_fstp(slot_off):
        def h(mm):
            ebp = mm.mu.reg_read(xr.UC_X86_REG_EBP)
            if gz["on"]:
                tag, x, y, _f, _c = gz_calls[-1]
                mm.w32(ebp + slot_off, gz_model(x, y))
        return h

    for call_site, fstp_site, slot, tag in ((0x6F1DA039, 0x6F1DA056, 0x18, "z2"), (0x6F1DA064, 0x6F1DA07A, 0x14, "z1"),
                                            (0x6F1F0D89, 0x6F1F0DA6, 0x18, "z2"), (0x6F1F0DB4, 0x6F1F0DCA, 0x14, "z1")):
        r.site_skip(call_site, 5, site_call(tag))
        r.site_skip(fstp_site, 3, site_fstp(slot))
    cc = {"v": [0, 0]}
    cc_log = []

    def _vis(mm, ab):  # FUN_6f1c0130(ecx=host, &pt, flag, 4, flag2) ret 0x10
        v = cc["v"][len(cc_log) % 2]
        cc_log.append((flt(mm.r32(mm.r32(ab))), mm.r32(ab + 4), mm.r32(ab + 8), mm.r32(ab + 12), v))
        return 4, v

    r.hook(0x6F1C0130, _vis)
    name_id = r.str_id("CLPB")
    row = r.alloc(0x80)
    m.wf(row + 0x20, 2.0, 0.5, 0.0)
    m.w32(row + 0x28, 0xFF2040C0)
    m.wf(row + 0x2C, 0.05, 50.0, 100.0)
    m.w32(row + 0x50, 0x33330000, 1)
    rows["CLPB"] = row
    x1, y1, z1, x2, y2, z2 = (r.fcell(v) for v in (1000.0, 500.0, 7.0, 2000.0, 3000.0, 9.0))
    h1 = r.call(0x6F1DA090, args=(name_id, 0, x1, y1, z1, x2, y2, z2))
    rec1 = lm.rec(h1 - 1)
    exp_rec1 = dict(pos=[1000.0, 500.0, 7.0], end=[2000.0, 3000.0, 9.0], f18=2.0, f1c=0.5, col=0xFF2040C0, f3c=0.05, f40=50.0, f44=100.0)
    ok = (h1 == 2 and lookups == ["CLPB"] and rowlog == [] and m.rf(rec1, 3) == exp_rec1["pos"] and m.rf(rec1 + 0xC, 3) == exp_rec1["end"]
          and m.rf(rec1 + 0x18) == 2.0 and m.rf(rec1 + 0x1C) == 0.5 and m.r32(rec1 + 0x38) == 0xFF2040C0 and m.r32(rec1 + 0x3C) == bits(0.05)
          and m.rf(rec1 + 0x40) == 50.0 and m.rf(rec1 + 0x44) == 100.0 and tex_set[-1] == (rec1, 0x777) and cc_log == [])
    chk("b3_add_lightning_ex", ok, "h1=%d lookups=%s cc=%s" % (h1, lookups, cc_log))
    lines.append("  AddLightningEx(name,checkCliff=0,x1,y1,z1,x2,y2,z2) → 行查表 FUN_6f76a310('CLPB')；句柄=索引+1；记录 +0=起点、+0xc=终点、+0x18=行+0x20、+0x1c=行+0x24、+0x38=行+0x28、+0x3c=行+0x2c、+0x40=行+0x30、+0x44=行+0x34；checkCliff=0 不调可见性核=%s" % ok)
    # checkVisibility 门：r1≠0 → 建；r1=0∧r2≠0 → 建；r1=r2=0 → 返 0 不建
    for r1, r2, exp_h in ((1, 0, 3), (0, 1, 4), (0, 0, 0)):
        cc["v"] = [r1, r2]
        n0 = len(lm.active())
        gz["on"] = False
        h = r.call(0x6F1DA090, args=(name_id, 1, x1, y1, z1, x2, y2, z2))
        exp_cc = [(1000.0, 0, 4, 0, r1)] + ([] if r1 else [(2000.0, 0, 4, 0, r2)])
        ok = h == exp_h and cc_log == exp_cc and len(lm.active()) == n0 + (1 if exp_h else 0)
        chk("b3_check_visibility_%d%d" % (r1, r2), ok, "h=%d cc=%s" % (h, cc_log))
        cc_log.clear()
        lines.append("  checkVisibility=1：(r1,r2)=(%d,%d) → 先测起点 (x1,y1)＝FUN_6f1c0130(host,&pt,0,4,0)，r1=0 再测终点 (x2,y2)；结果句柄=%d（两测皆 0 → 返 0 不建记录）" % (r1, r2, h))
    cc["v"] = [0, 0]
    # 空名/未知名
    h = r.call(0x6F1DA090, args=(0, 0, x1, y1, z1, x2, y2, z2))
    unk = r.str_id("NOPE")
    lookups.clear()
    rowlog.clear()
    h_unk = r.call(0x6F1DA090, args=(unk, 0, x1, y1, z1, x2, y2, z2))
    ok = h == 0 and h_unk == 0 and lookups == ["NOPE"] and [x[0] for x in rowlog] == ["FUN_6f762860"] and rowlog[0][1] == r.jass[unk]
    chk("b3_add_lightning_badname", ok, "h=%d unk=%d lookups=%s rowlog=%s" % (h, h_unk, lookups, rowlog))
    lines.append("  空名 → 0（不查表）；未知名 → 查表 miss → FUN_6f762860(按路径单行装载) 替身返 0 → −1+1=0")
    rows["NOPE"] = row
    m.w32(row + 0x54, 0)
    h_rowbad = r.call(0x6F1DA090, args=(unk, 0, x1, y1, z1, x2, y2, z2))
    chk("b3_add_lightning_row_notex", h_rowbad == 0, str(h_rowbad))
    m.w32(row + 0x54, 1)
    del rows["NOPE"]
    lines.append("  行在表但 [row+0x54]==0（无纹理名） → −1+1=0")
    # AddLightning（非 Ex）：z 取地面高
    gz["on"] = False
    gz_calls.clear()
    h2 = r.call(0x6F1DA010, args=(name_id, 0, x1, y1, x2, y2))
    rec2 = lm.rec(h2 - 1)
    ok = (h2 != 0 and gz_calls == [("z2", 2000.0, 3000.0, 1, 0xFFFFFFFF), ("z1", 1000.0, 500.0, 1, 0xFFFFFFFF)]
          and m.rf(rec2, 3) == [1000.0, 500.0, flt(gz_model(1000.0, 500.0))] and m.rf(rec2 + 0xC, 3) == [2000.0, 3000.0, flt(gz_model(2000.0, 3000.0))])
    chk("b3_add_lightning_groundz", ok, "h2=%d gz=%s rec=%s/%s" % (h2, gz_calls, m.rf(rec2, 3), m.rf(rec2 + 0xC, 3)))
    lines.append("  AddLightning(name,checkCliff,x1,y1,x2,y2)：先对终点 (x2,y2) 后对起点 (x1,y1) 调 FUN_6f6320b0(ecx=-1,edx=0,{x,y},1) 取 z（替身模型 100+0.001x+0.002y），再走 AddLightningEx 全链=%s" % ok)
    # MoveLightningEx / MoveLightning
    cc_log.clear()
    pos0, end0 = m.rf(rec2, 3), m.rf(rec2 + 0xC, 3)
    ret = r.call(0x6F1F0DE0, args=(h2, 1, x2, y2, z2, x1, y1, z1))
    ok = (ret == 0 and cc_log == [(2000.0, 0, 4, 0, 0), (1000.0, 0, 4, 0, 0)] and m.rf(rec2, 3) == pos0 and m.rf(rec2 + 0xC, 3) == end0)
    chk("b3_move_lightning_ex_blocked", ok, "ret=%d cc=%s" % (ret, cc_log))
    lines.append("  MoveLightningEx(h,checkVisibility=1,…)：先测新起点 (x1,y1) 再测新终点 (x2,y2)（本例实参起点=(2000,3000)）；两测皆 0 → 不改端点、返 0=%s" % ok)
    cc_log.clear()
    ret = r.call(0x6F1F0DE0, args=(h2, 0, x2, y2, z2, x1, y1, z1))
    ok = (ret == 1 and cc_log == [] and m.rf(rec2, 3) == [2000.0, 3000.0, 9.0] and m.rf(rec2 + 0xC, 3) == [1000.0, 500.0, 7.0] and m.r32(rec2 + 0x48) == 1)
    chk("b3_move_lightning_ex", ok, "ret=%d" % ret)
    lines.append("  MoveLightningEx(h,checkVisibility=0,x1,y1,z1,x2,y2,z2)：记录 +0:=(x1,y1,z1)、+0xc:=(x2,y2,z2)、+0x48:=1，返 1=%s" % ok)
    ret0 = r.call(0x6F1F0DE0, args=(0, 0, x2, y2, z2, x1, y1, z1))
    chk("b3_move_lightning_ex_null", ret0 == 0, str(ret0))
    gz["on"] = False
    gz_calls.clear()
    ret = r.call(0x6F1F0D60, args=(h2, 0, x1, y1, x2, y2))
    ok = (ret == 1 and gz_calls == [("z2", 2000.0, 3000.0, 1, 0xFFFFFFFF), ("z1", 1000.0, 500.0, 1, 0xFFFFFFFF)]
          and m.rf(rec2, 3) == [1000.0, 500.0, flt(gz_model(1000.0, 500.0))] and m.rf(rec2 + 0xC, 3) == [2000.0, 3000.0, flt(gz_model(2000.0, 3000.0))])
    chk("b3_move_lightning_groundz", ok, "ret=%d gz=%s" % (ret, gz_calls))
    lines.append("  MoveLightning（非 Ex）：同序取两端地面高后走 MoveLightningEx；h=0 → 返 0")
    # DestroyLightning：清表项＋索引入空闲表；同句柄二次销毁＝重复入表 → 两次新建同索引
    n_act0 = m.r32(lm.mgr + 4)
    ret = r.call(0x6F1DF6D0, args=(h2,))
    ok = ret == 1 and lm.flags(h2 - 1) == 0 and lm.rec(h2 - 1) == rec2 and lm.free_list() == [h2 - 1] and m.r32(lm.mgr + 4) == n_act0
    chk("b3_destroy_lightning", ok, "ret=%d free=%s act=%d" % (ret, lm.free_list(), m.r32(lm.mgr + 4)))
    lines.append("  DestroyLightning(h)→FUN_6f87a930：旗表项 [mgr+0x28][idx]:=0、活动表项与计数不动（记录指针留在活动表、对象不释放）、索引压入空闲表、返 1")
    ret = r.call(0x6F1DF6D0, args=(h2,))
    fl = lm.free_list()
    chk("b3_destroy_lightning_twice", ret == 1 and fl == [h2 - 1, h2 - 1], "free=%s" % fl)
    ha = r.call(0x6F1DA090, args=(name_id, 0, x1, y1, z1, x2, y2, z2))
    hb = r.call(0x6F1DA090, args=(name_id, 0, x1, y1, z1, x2, y2, z2))
    chk("b3_destroy_twice_alias", ha == h2 and hb == h2 and lm.free_list() == [] and lm.flags(h2 - 1) == 1 and lm.rec(ha - 1) == lm.rec(hb - 1),
        "ha=%d hb=%d free=%s" % (ha, hb, lm.free_list()))
    lines.append("  **原版怪癖**：同一句柄连销两次 → 空闲表出现重复索引 → 之后两次 AddLightning 得到同一句柄（两条闪电别名同一记录）：ha=%d hb=%d h2=%d" % (ha, hb, h2))
    ret0 = r.call(0x6F1DF6D0, args=(0,))
    chk("b3_destroy_lightning_null", ret0 == 0, str(ret0))
    lines.append("  DestroyLightning(h=0) → 返 0")


def slk_cell(r, tag, value):
    """合成 SLK 单元：[cell]=类型字节（'F' float／'I' int／'S' string），[cell+4]=值。"""
    c = r.alloc(8)
    r.m.w32(c, ord(tag), value)
    return c


def slk_col_stub(r):
    """FUN_6f17bdf0(ecx=表头, edx=列名)->列对象 替身：列对象 +0x24=列号（＝首次被查询的次序）。返回 (cols{列名->列对象}, order[列号->列名])。"""
    cols, order = {}, []

    def fn(mm, ab):
        name = cstr_at(mm, mm.mu.reg_read(xr.UC_X86_REG_EDX))
        if name not in cols:
            c = r.alloc(0x40)
            r.m.w32(c + 0x24, len(order))
            cols[name] = c
            order.append(name)
        return 0, cols[name]
    r.hook(0x6F17BDF0, fn)
    return cols, order


DEBUG_CELLS = False


class SlkTable:
    """SLK 表替身：按名找行 FUN_6f17bd90（仅测非零）＋按名取游标 FUN_6f17bd00（+0x20=仓储、+0x24=行名）＋单元仓储 vt[5](仓储, 列号, 行名)->单元。"""

    def __init__(self, r, order):
        self.r, self.m, self.order = r, r.m, order
        self.cells = {}  # (行名, 列名) -> 单元
        self.rows = {}   # 行名 -> True
        self.cursors = {}
        tab = self

        def get_cell(mm, ab):  # vt[5](仓储, 列号, 行名)：栈顶=列号（[列对象+0x24] 的值）、+4=行名 cstr
            colid, row_name = mm.r32(ab), cstr_at(mm, mm.r32(ab + 4))
            return 2, tab.cells.get((row_name, tab.order[colid]), 0)
        store = r.alloc(0x20)
        r.m.w32(store, r.vtable({5: get_cell}, "slkstore"))

        def find_row(mm, ab):  # FUN_6f17bd90(ecx=表头, edx=行名)->非零=有此行（调用站只测非零）
            return 0, 1 if cstr_at(mm, mm.mu.reg_read(xr.UC_X86_REG_EDX)) in tab.rows else 0

        def cursor(mm, ab):  # FUN_6f17bd00(ecx=表头, edx=行名)->游标（+0x20=仓储、+0x24=行名 cstr）
            key = mm.mu.reg_read(xr.UC_X86_REG_EDX)
            if key not in tab.cursors:
                cur = r.alloc(0x40)
                r.m.w32(cur + 0x20, store, key)
                tab.cursors[key] = cur
            return 0, tab.cursors[key]
        r.hook(0x6F17BD90, find_row)
        r.hook(0x6F17BD00, cursor)

    def add_row(self, name, colmap):
        self.rows[name] = True
        for col, cell in colmap.items():
            self.cells[(name, col)] = cell


def storm_str_hooks(r, log):
    """Storm 串函数替身：#501 SStrCopy(dst,src,max)、#503 SStrCat(dst,src,max)、#590 复制串(name)、#507 分配串(name,文件名,行号)。"""

    def copy(mm, ab):
        dst, src, mx = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8)
        s = cstr_at(mm, src)[: max(0, mx - 1)]
        mm.w(dst, s.encode("ascii") + b"\0")
        log.append(("copy", s))
        return 3, dst
    r.m.set_import(("Storm.dll", "#501"), copy)

    def cat(mm, ab):
        dst, src, mx = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8)
        s = (cstr_at(mm, dst) + cstr_at(mm, src))[: max(0, mx - 1)]
        mm.w(dst, s.encode("ascii") + b"\0")
        log.append(("cat", s))
        return 3, dst
    r.m.set_import(("Storm.dll", "#503"), cat)

    def dup(mm, ab):
        p = r.cstr(cstr_at(mm, mm.r32(ab)))
        log.append(("dup", cstr_at(mm, p)))
        return 1, p
    r.m.set_import(("Storm.dll", "#590"), dup)

    def allocstr(mm, ab):
        p = r.cstr(cstr_at(mm, mm.r32(ab)))
        log.append(("alloc", cstr_at(mm, p)))
        return 3, p
    r.m.set_import(("Storm.dll", "#507"), allocstr)


def section_b_slk(pe, r, out, chk):
    """B4 列号结构／B5 单行读入器／B6 AddLightningEx 端到端（独立 Rig）。"""
    m = r.m
    lines = out
    lines.append("\n## B4 LightningData 列号结构（FUN_6f7653d0 惰建→FUN_6f17c020 装载→FUN_6f766cb0 真字节；SLK 装载与按名找列 FUN_6f17bdf0 为替身）")
    lm = LightningRig(r)
    slogs = []
    r.hook_strings(slogs)
    paths = []
    header = r.alloc(0x40)

    def _load(mm, ab):  # FUN_6f17c020(ecx=路径) -> 表头
        paths.append(cstr_at(mm, mm.mu.reg_read(xr.UC_X86_REG_ECX)))
        return 0, header
    r.hook(0x6F17C020, _load)
    cols, order = slk_col_stub(r)
    struct = r.call(0x6F7653D0)
    struct2 = r.call(0x6F7653D0)
    ok = (paths == ["Splats\\LightningData"] and m.r32(struct) == header and struct2 == struct and m.r32(0x6FBEE124) == struct
          and all(m.r32(struct + 4 * (k + 1)) == cols[n] for k, n in enumerate(order)) and len(order) == 13)
    chk("b4_lightning_columns", ok, "paths=%s n=%d" % (paths, len(order)))
    lines.append("  装载路径 %r → [0x6fbee124] 单例（0x38 B，二次调用复用）：[0]=表头；逐槽存入上一次 FUN_6f17bdf0(表头,列名) 的结果，按调用序＝「%s」=%s"
                 % (paths[0] if paths else None, "」「".join(order), ok))
    lines.append("  即 结构[+4×(k+1)]=第 k 个列名；记 S=结构：+4 Name、+8 comment、+0xc Dir、+0x10 file、+0x14 AvgSegLen、+0x18 Width、+0x1c A、+0x20 R、+0x24 G、+0x28 B、+0x2c NoiseScale、+0x30 TexCoordScale、+0x34 Duration")

    # ---- B5 单行读入器 ----
    lines.append("\n## B5 单行读入器 FUN_6f762860／记录构造 FUN_6f75f480／行赋值 FUN_6f7614d0／取数 FUN_6f764610（真字节；单元仓储/行工厂/RCString/纹理为替身；"
                 "单元访问器 FUN_6f17c1a0/bf30/bff0 真字节）")
    tab = SlkTable(r, order)
    ss = []
    storm_str_hooks(r, ss)
    tex_loads = []

    def _texload(mm, ab):  # FUN_6f6fe6d0(ecx=&路径, edx=&旗, 0, 1) ret 0x10
        tex_loads.append(cstr_at(mm, mm.mu.reg_read(xr.UC_X86_REG_ECX)))
        mm.w32(mm.mu.reg_read(xr.UC_X86_REG_EDX), mm.r32(mm.mu.reg_read(xr.UC_X86_REG_EDX)) | 5)
        return 4, 0x999
    r.hook(0x6F6FE6D0, _texload)
    rcsets = []

    def _rcset(mm, ab):  # FUN_6f051310(ecx=&RCString, 栈=cstr) ret 4
        rcsets.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab)))
        mm.w32(mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab), 1, 0)
        return 1, 0
    r.hook(0x6F051310, _rcset)
    rccopy = []

    def _rccopy(mm, ab):  # FUN_6f0512e0(ecx=&dst RCString, 栈=&src RCString) ret 4
        dst, src = mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab)
        rccopy.append((dst, src))
        mm.w32(dst, mm.r32(src), mm.r32(src + 4), mm.r32(src + 8))
        return 1, 0
    r.hook(0x6F0512E0, _rccopy)
    released = []
    r.stub(0x6F04F1A0, 0, 0, released, "release")
    r.stub(0x6F050A40, 0, 0, None, "rcstring_dtor")
    r.stub(0x6F760520, 0, 0, None, "info_dtor")
    tex_ref = []

    def _texref(mm, ab):  # FUN_6f04f200(ecx=纹理)（调用站 add esp,4 传 0）
        tex_ref.append(mm.mu.reg_read(xr.UC_X86_REG_ECX))
        return 0, 0x777 if mm.mu.reg_read(xr.UC_X86_REG_ECX) else 0
    r.hook(0x6F04F200, _texref)
    rows_out = []

    def new_row(mm, ab):  # FUN_6f769610／FUN_6f768190 (ecx=0x6fbee030, edx=名, 0, 0) ret 8
        row = r.alloc(0x80)
        rows_out.append(row)
        return 2, row
    r.hook(0x6F769610, new_row)
    r.hook(0x6F768190, new_row)
    r.hook(0x6F76A310, lambda mm, ab: (1, 0))  # 行缓存查表：恒未命中 → 走 SLK 读入
    tex_set = []
    r.hook(0x6F87B310, lambda mm, ab: (tex_set.append(mm.r32(ab)), (1, 0))[1])
    name_id = r.str_id("CLPB")
    tab.add_row("CLPB", {
        "Name": slk_cell(r, "S", r.cstr("CLPB")), "comment": slk_cell(r, "S", r.cstr("zap")),
        "Dir": slk_cell(r, "S", r.cstr("Textures")), "file": slk_cell(r, "S", r.cstr("CLPB.blp")),
        "AvgSegLen": slk_cell(r, "F", bits(0.1)), "Width": slk_cell(r, "I", 100),          # int 单元读作 float：cvtdq2ps
        "A": slk_cell(r, "F", bits(255.9)), "R": slk_cell(r, "I", 0x1AA), "G": slk_cell(r, "I", 300), "B": slk_cell(r, "I", 0xFFFFFFFF),
        "NoiseScale": slk_cell(r, "I", 2), "TexCoordScale": slk_cell(r, "F", bits(3.5)), "Duration": slk_cell(r, "F", bits(0.75))})
    tab.add_row("DIRLESS", {"Name": slk_cell(r, "S", r.cstr("DIRLESS")), "Dir": slk_cell(r, "S", r.cstr("")), "file": slk_cell(r, "S", r.cstr("D.blp")),
                            "A": slk_cell(r, "I", 0x12), "R": slk_cell(r, "I", 0x34), "G": slk_cell(r, "I", 0x56), "B": slk_cell(r, "I", 0x78)})
    tab.add_row("NOFILE", {"Name": slk_cell(r, "S", r.cstr("NOFILE")), "Dir": slk_cell(r, "S", r.cstr("X")),
                           "AvgSegLen": slk_cell(r, "F", bits(2.0)), "Width": slk_cell(r, "F", bits(-1.5))})  # file 单元缺失
    nofile_id = r.str_id("NOFILE")
    dirless_id = r.str_id("DIRLESS")
    nope_id = r.str_id("NOPE")
    x1, y1, z1, x2, y2, z2 = (r.fcell(v) for v in (1000.0, 500.0, 7.0, 2000.0, 3000.0, 9.0))
    h = r.call(0x6F1DA090, args=(name_id, 0, x1, y1, z1, x2, y2, z2))
    rec = lm.rec(h - 1)
    row = rows_out[0] if rows_out else 0
    exp_color = (cvttss2si(bits(255.9)) & 0xFF) << 24 | 0xAA << 16 | (300 & 0xFF) << 8 | 0xFF
    def rcname(e):  # RCString 赋值记录 (地址, cstr) → 串（NULL → None）
        return cstr_at(m, e[1]) if e[1] else None
    ok = (h == 1 and len(rows_out) == 1 and tex_loads == ["Textures\\CLPB.blp"] and ss == [("copy", "Textures"), ("cat", "Textures\\"), ("cat", "Textures\\CLPB.blp")]
          and m.r32(row + 0x20) == bits(0.1) and m.rf(row + 0x24) == 100.0 and m.r32(row + 0x28) == exp_color and m.rf(row + 0x2C) == 2.0
          and m.rf(row + 0x30) == 3.5 and m.rf(row + 0x34) == 0.75 and m.r32(row + 0x54) == 1 and m.r32(row + 0x50) == 0x777
          and [rcname(e) for e in rcsets] == ["CLPB.blp", "Textures"] and rcsets[1][0] - rcsets[0][0] == 0xC
          and [(a - row, s - rcsets[0][0]) for a, s in rccopy] == [(0x38, 0x0), (0x44, 0xC)] and tex_ref == [0x999, 0x777]  # src=栈上记录 +0x38/+0x44
          and m.r32(rec + 0x18) == bits(0.1) and m.rf(rec + 0x1C) == 100.0 and m.r32(rec + 0x38) == exp_color and m.r32(rec + 0x3C) == bits(2.0)
          and m.rf(rec + 0x40) == 3.5 and m.rf(rec + 0x44) == 0.75 and tex_set[-1] == 0x777)
    chk("b5_lightning_row_to_record", ok, "h=%d tex=%s ss=%s rcsets=%s rccopy=%s texref=%s rec=%s" % (
        h, tex_loads, ss, [(hex(a), hex(p)) for a, p in rcsets], [(hex(a), hex(b)) for a, b in rccopy], [hex(v) for v in tex_ref], [hex(v) for v in m.r32(rec, 19)]))
    lines.append("  AddLightningEx('CLPB') 端到端：纹理路径=Dir+「\\」+file=%r；行记录 +0x20=AvgSegLen(0.1)、+0x24=Width（int 单元 100→100.0）、+0x38=RCString file、+0x44=RCString dir、+0x50=纹理、+0x54=1=%s"
                 % (tex_loads[0] if tex_loads else None, ok))
    lines.append("  颜色打包：A 为 float 单元 255.9 → cvttss2si=255；R/G/B 取 int 低字节（0x1AA/300/-1 → AA/2C/FF）→ [行+0x28]=%08x；"
                 "闪电记录 +0x18=AvgSegLen、+0x1c=Width、+0x38=颜色、+0x3c=NoiseScale、+0x40=TexCoordScale、+0x44=Duration" % exp_color)
    # Dir 为空串 → 仅 file；file 单元缺失 → 不装纹理、旗仍为 1
    rows_out.clear()
    tex_loads.clear()
    ss.clear()
    h2 = r.call(0x6F1DA090, args=(dirless_id, 0, x1, y1, z1, x2, y2, z2))
    row2 = rows_out[0] if rows_out else 0
    ok = (h2 == 2 and tex_loads == ["\\D.blp"] and [s for _, s in ss] == ["", "\\", "\\D.blp"] and m.r32(row2 + 0x28) == 0x12345678
          and m.rf(row2 + 0x20) == 0.0 and m.rf(row2 + 0x24) == 0.0 and m.rf(row2 + 0x34) == 0.0 and m.r32(row2 + 0x54) == 1
          and [rcname(e) for e in rcsets[-2:]] == ["D.blp", ""])
    chk("b5_lightning_empty_dir", ok, "h2=%d tex=%s ss=%s row2=%s" % (h2, tex_loads, ss, [hex(v) for v in m.r32(row2, 22)] if row2 else None))
    lines.append("  **Dir 为空串仍拼「\\」**：路径=「\\」+file=%r（Storm #501/#503 串函数替身）；缺失的 float 列读作 0.0；颜色仍按四列低字节拼=%s" % (tex_loads[0] if tex_loads else None, ok))
    rows_out.clear()
    tex_loads.clear()
    ss.clear()
    h3 = r.call(0x6F1DA090, args=(nofile_id, 0, x1, y1, z1, x2, y2, z2))
    row3 = rows_out[0] if rows_out else 0
    ok = (h3 == 3 and tex_loads == [] and ss == [] and m.r32(row3 + 0x50) == 0 and m.r32(row3 + 0x54) == 1 and m.rf(row3 + 0x24) == -1.5
          and rcsets[-2][1] == 0 and rcname(rcsets[-1]) == "X" and rcsets[-1][0] - rcsets[-2][0] == 0xC)
    chk("b5_lightning_no_file", ok, "h3=%d tex=%s row3=%s" % (h3, tex_loads, [hex(v) for v in m.r32(row3, 22)] if row3 else None))
    lines.append("  file 单元缺失 → 不装纹理（[行+0x50]=0）、RCString[+0x38]:=NULL、[+0x44]:='X'，旗 [+0x54] 仍为 1（句柄照常建立）=%s" % ok)
    rows_out.clear()
    tex_loads.clear()
    ss.clear()
    h4 = r.call(0x6F1DA090, args=(nope_id, 0, x1, y1, z1, x2, y2, z2))
    row4 = rows_out[0] if rows_out else 0
    rd = m.r32(row4, 22)
    ok = (h4 == 0 and tex_loads == [] and [s for _, s in ss] == ["NOPE", "NOPE"]
          and [v for k, v in enumerate(rd) if k not in (2, 7, 15, 18)] == [0] * 18 and rd[2] != 0 and rd[7] != 0  # +8/+0x1c=名；+0x3c/+0x48=RCString 计数（替身写 1）
          and m.r32(lm.mgr + 4) == 3 and slogs == [name_id, dirless_id, nofile_id, nope_id])
    chk("b5_lightning_unknown_row", ok, "h4=%d ss=%s row4=%s" % (h4, ss, [hex(v) for v in m.r32(row4, 22)] if row4 else None))
    lines.append("  SLK 无此行 → 兜底行（全零、+0x54=0，Storm #590/#507 复制名）→ FUN_6f764610 判 [+0x54]==0 返 −1 → −1+1=0（句柄 0）=%s" % ok)


def section_b_fx(pe, r, out, chk):
    """B7 特效入口／B9 effecttype 跳表／B8 DestroyEffect 边界（独立 Rig）。"""
    m = r.m
    lines = out
    w = WorldRig(r)
    slogs = []
    r.hook_strings(slogs)
    DOM = (0x11111111, 0x22222222)
    unit = r.alloc(0x40)
    m.w32(unit + 0xC, 0x2B61676C, 0, 0)  # 域对象壳：+0xc tag 'lga+'、+0x10、+0x14
    w.stats[DOM] = unit
    handles = []

    def _reg(mm, ab):  # FUN_6f2651d0(ecx=world, 栈=对象, 0) ret 8 → 句柄登记替身
        handles.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab), mm.r32(ab + 4)))
        return 2, 0x100000 + len(handles)
    r.hook(0x6F2651D0, _reg)
    made, vt41 = [], []

    def _mk(mm, ab):  # FUN_6f6ba350(ecx=&out, 0, 0, flag) ret 0xc：特效对象工厂替身
        obj = r.alloc(0x80)
        m.w32(obj + 0xC, DOM[0], DOM[1])
        m.w32(obj + 4, 2)  # 引用计数：FUN_6f6ba510 末尾 dec 一次
        m.w32(obj, r.vlog([0xA4], vt41, "fxobj", argc=7, ret=0x55))
        made.append((obj, [mm.r32(ab + 4 * k) for k in range(3)]))
        mm.w32(mm.mu.reg_read(xr.UC_X86_REG_ECX), obj)
        return 3, obj
    r.hook(0x6F6BA350, _mk)
    gz_calls, gz = [], {}

    def gz_model(x, y):
        return bits(f32(100.0 + f32(x * 0.001) + f32(y * 0.002)))

    def site_call(mm):  # FUN_6f6ba467：call FUN_6f6320b0(ecx=-1, edx=0, {x,y}, 1)（x87 返回，被调体 ret 0xc）
        esp = mm.mu.reg_read(xr.UC_X86_REG_ESP)
        x, y = flt(mm.r32(esp)), flt(mm.r32(esp + 4))
        gz_calls.append((x, y, mm.r32(esp + 8), mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX)))
        gz["v"] = gz_model(x, y)
        mm.mu.reg_write(xr.UC_X86_REG_ESP, esp + 12)

    def site_fstp(mm):  # 0x6f6ba483：fstp [ebp-4]
        if "v" in gz:
            mm.w32(mm.mu.reg_read(xr.UC_X86_REG_EBP) - 4, gz.pop("v"))
    r.site_skip(0x6F6BA467, 5, site_call)
    r.site_skip(0x6F6BA483, 3, site_fstp)

    arm_log = []  # 取值臂调用记录（B9 起使用）

    def reset():
        for lst in (made, vt41, gz_calls, handles, arm_log):
            lst.clear()

    # ---- B7a AddSpecialEffect ----
    lines.append("\n## B7 特效入口 AddSpecialEffect/Loc/Target・AddSpellEffect*・GetAbilityEffect*（native 与 FUN_6f1d9c10/9c70/6f6ba440/6f6ba510/6f1e1520 真字节；"
                 "特效对象工厂/句柄登记/位置与部件解析/附加点装载/定向特效工厂/能力数据取值为记录桩；地面高 FUN_6f6320b0 为站点桩）")
    name_id = r.str_id("Abilities\\Spells\\Human\\Thunderclap\\ThunderClapCaster.mdx")
    xp, yp = r.fcell(1000.0), r.fcell(500.0)
    h = r.call(0x6F1DA240, args=(name_id, xp, yp))
    obj = made[0][0] if made else 0
    v = vt41[0] if vt41 else None
    ok = (h == 0x100001 and slogs == [name_id] and made == [(obj, [0, 0, 0])] and gz_calls == [(1000.0, 500.0, 1, 0xFFFFFFFF, 0)]
          and v is not None and v[:3] == ("fxobj", 0xA4, obj) and v[3] == yp and v[4][0] == xp and v[4][1] == yp
          and m.r32(v[4][2]) == gz_model(1000.0, 500.0) and v[4][3] == 0x6FBB81D4 and m.r32(0x6FBB81D4) == 0
          and v[4][4] == r.jass[name_id] and v[4][5:] == [1, 0] and handles == [(w.world, obj, 0)] and m.r32(obj + 4) == 1)
    chk("b7_add_special_effect", ok, "h=%x gz=%s vt41=%s handles=%s" % (h, gz_calls, [(hex(v[2]), [hex(a) for a in v[4]]) for v in vt41], [(hex(a), hex(b), c) for a, b, c in handles]))
    lines.append("  AddSpecialEffect(modelPath, x, y) → FUN_6f1d9c10(路径,&x,&y) → FUN_6f6ba440(&x,&y,路径,0)：先取地面高 z=FUN_6f6320b0(ecx=-1,edx=0,{x,y},1)；"
                 "工厂 FUN_6f6ba350(&out,0,0,flag=([0x18]!=0)?2:0=0) → 对象 vt+0xa4(obj,&x,&y,&z,&0.0f[0x6fbb81d4],路径,1,extra=0)；"
                 "域门（对象域=单位域且 [+0x20]==0）→ FUN_6f2651d0(world,obj,0) 登记句柄=%s" % ok)
    reset()
    slogs.clear()
    h0 = r.call(0x6F1DA240, args=(0, xp, yp))
    ok = h0 == 0x100001 and vt41[0][4][4] == 0 and len(made) == 1 and slogs == [0]
    chk("b7_add_special_effect_null_name", ok, "h0=%x vt41=%s" % (h0, vt41))
    lines.append("  modelPath=null（串 id 0 → cstr NULL）→ 不设门：对象照建、vt+0xa4 收到空路径、句柄照常返回=%s" % ok)
    reset()
    m.w32(unit + 0x20, 1)
    h = r.call(0x6F1DA240, args=(name_id, xp, yp))
    a = h == 0 and len(made) == 1 and handles == []
    m.w32(unit + 0x20, 0)
    m.w32(unit + 0xC, 0x2B45496D)
    h = r.call(0x6F1DA240, args=(name_id, xp, yp))
    b = h == 0 and handles == []
    m.w32(unit + 0xC, 0x2B61676C)
    del w.stats[DOM]
    h = r.call(0x6F1DA240, args=(name_id, xp, yp))
    c = h == 0 and handles == []
    w.stats[DOM] = unit
    chk("b7_add_special_effect_domain_gate", a and b and c, "%s %s %s" % (a, b, c))
    lines.append("  域门三种失败（单位域 [+0x20]!=0／域 tag 非 'lga+'／域解析为空）→ 对象已建但返回 null、不登记句柄=%s" % (a and b and c))
    reset()
    locs = {}

    def _loc(mm, ab):  # FUN_6f1d0010(ecx=位置句柄)->位置对象（替身）
        return 0, locs.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)
    r.hook(0x6F1D0010, _loc)
    loc = r.alloc(0x40)
    m.wf(loc + 0x24, 2222.0, 3333.0)
    locs[0x1002] = loc
    slogs.clear()
    h = r.call(0x6F1DA260, args=(name_id, 0x1002))
    v = vt41[0] if vt41 else None
    ok = (h == 0x100001 and gz_calls == [(2222.0, 3333.0, 1, 0xFFFFFFFF, 0)] and v is not None and flt(m.r32(v[4][0])) == 2222.0 and flt(m.r32(v[4][1])) == 3333.0
          and v[4][4] == r.jass[name_id] and slogs == [name_id])
    chk("b7_add_special_effect_loc", ok, "h=%x gz=%s" % (h, gz_calls))
    lines.append("  AddSpecialEffectLoc(modelPath, whichLocation) → FUN_6f1d0010(句柄) 取位置对象（空 → null）；x=[位置+0x24]、y=[位置+0x28] 栈上拷贝后走 AddSpecialEffect=%s" % ok)
    reset()
    slogs.clear()
    h = r.call(0x6F1DA260, args=(name_id, 0x1003))
    ok = h == 0 and made == [] and gz_calls == [] and handles == [] and slogs == []
    chk("b7_add_special_effect_loc_null", ok, "h=%x made=%d slogs=%s" % (h, len(made), slogs))
    lines.append("  位置句柄解析为空 → 直接返 null（不取串、不建对象）=%s" % ok)

    # ---- B7b AddSpecialEffectTarget ----
    widgets = {}

    def _widget(mm, ab):  # FUN_6f1d17d0(ecx=部件句柄)->部件对象（替身）
        return 0, widgets.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)
    r.hook(0x6F1D17D0, _widget)
    poss = {}
    r.hook(0x6F6A0AD0, lambda mm, ab: (0, poss.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))  # [this+0x28] 位置对象
    tok_logs = []
    token_arrays = {}

    def _tok(mm, ab):  # FUN_6f1f85a0(ecx=附加点串 id, edx=&串列表) 替身：按「 」切段入表（真体＝Storm #504 以 " " 与 0x10 分块逐段入表）
        sid = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        s = r.readcstr(r.jass[sid]) if sid and sid in r.jass and r.jass[sid] else ""
        toks = [t for t in s.split(" ") if t]
        arr = r.alloc(4 * max(1, len(toks)))
        for k, t in enumerate(toks):
            m.w32(arr + 4 * k, r.cstr(t))
        if toks:
            mm.w32(mm.mu.reg_read(xr.UC_X86_REG_EDX), 64, len(toks), arr, 0x40)  # 容量 64／增量 0x40（真体达到 0x40 段后的口径）
        else:
            mm.w32(mm.mu.reg_read(xr.UC_X86_REG_EDX), 0, 0, 0, 0)  # 空串：真体不入段，列表保持全零
        token_arrays[s] = arr
        tok_logs.append((sid, s, toks))
        return 0, 0
    r.hook(0x6F1F85A0, _tok)
    extra_names = {}

    def _names(mm, ab):  # FUN_6f323020(ecx=[部件+0x30])->串列表结构 {x, 计数, 数组}（替身；真体＝FUN_6f327020 结果 +0x114）
        nl = extra_names.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), [])
        arr = r.alloc(4 * max(1, len(nl)))
        for k, t in enumerate(nl):
            m.w32(arr + 4 * k, r.cstr(t))
        st = r.alloc(0x10)
        m.w32(st, 0, len(nl), arr)
        return 0, st
    r.hook(0x6F323020, _names)
    attach = []

    def _attach(mm, ab):  # FUN_6f185ca0(ecx=位置对象, edx=段名数组, 栈=段数, 0) ret 8
        attach.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX), mm.r32(ab), mm.r32(ab + 4)))
        return 2, 0x77
    r.hook(0x6F185CA0, _attach)
    tgt = []

    def _tgt(mm, ab):  # FUN_6f6ba4a0(ecx=部件, edx=路径, 栈=附加点 id, 0, 段名数组, 段数) ret 0x10
        tgt.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), cstr_at(mm, mm.mu.reg_read(xr.UC_X86_REG_EDX)), mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8), mm.r32(ab + 0xC)))
        obj = r.alloc(0x80)
        m.w32(obj + 0xC, DOM[0], DOM[1])
        return 4, obj
    r.hook(0x6F6BA4A0, _tgt)
    widget = r.alloc(0x60)
    pos = r.alloc(0x20)
    m.w32(widget + 0x30, 0x55)
    widgets[0x2001] = widget
    poss[widget] = pos
    extra_names[0x55] = ["SpriteExtra"]
    att1 = r.str_id("hand left")
    reset()
    slogs.clear()
    h = r.call(0x6F1DA2A0, args=(name_id, 0x2001, att1))
    arr = token_arrays.get("hand left", 0)
    ok = (h == 0x100001 and tok_logs == [(att1, "hand left", ["hand", "left"])] and arr != 0
          and tgt == [(widget, cstr_at(m, r.jass[name_id]), 0x77, 0, arr, 3)] and attach == [(pos, arr, 3, 0)]
          and [r.readcstr(p) for p in m.r32(arr, 3)] == ["hand", "left", "SpriteExtra"]
          and len(handles) == 1 and handles[0][0] == w.world and handles[0][2] == 0 and slogs == [name_id])
    chk("b7_add_special_effect_target", ok, "h=%x tok=%s attach=%s tgt=%s arr=%x toks=%s handles=%s slogs=%s" % (
        h, tok_logs, [(hex(a), hex(b), c, d) for a, b, c, d in attach], tgt, arr, [r.readcstr(p) for p in m.r32(arr, 3)] if arr else None,
        [(hex(a), hex(b), c) for a, b, c in handles], slogs))
    lines.append("  AddSpecialEffectTarget(modelPath, widget, attachPointName) → FUN_6f1d9c70(路径,部件,附加点串)：附加点串按「 」切段入表（FUN_6f1f85a0）；"
                 "段数非零时再追加部件的附加名表（[部件+0x30]→FUN_6f323020，FUN_6f1a1ea0 真字节追加）→ FUN_6f185ca0(位置对象, 段名数组, 总段数, 0) 得附加点 id → "
                 "FUN_6f6ba4a0(部件, 路径, id, 0, 段名数组, 总段数) → FUN_6f2651d0 登记句柄；本例 'hand left'＋['SpriteExtra'] → 数组 [hand,left,SpriteExtra]、段数 3=%s" % ok)
    tgt.clear()
    attach.clear()
    tok_logs.clear()
    slogs.clear()
    att0 = r.str_id("")
    h = r.call(0x6F1DA2A0, args=(name_id, 0x2001, att0))
    ok = h == 0 and tok_logs == [(att0, "", [])] and tgt == [] and attach == [] and len(handles) == 1 and slogs == [name_id]
    chk("b7_add_special_effect_target_empty_attach", ok, "h=%x tok=%s tgt=%s attach=%s nh=%d slogs=%s" % (h, tok_logs, tgt, attach, len(handles), slogs))
    lines.append("  **附加点串为空（段数 0）→ 返 null**：不取附加点、不建对象、不登记句柄=%s" % ok)
    tgt.clear()
    attach.clear()
    tok_logs.clear()
    slogs.clear()
    poss.clear()
    h = r.call(0x6F1DA2A0, args=(name_id, 0x2001, att1))
    ok = h == 0 and tgt == [] and attach == [] and tok_logs == [] and slogs == [name_id]
    chk("b7_add_special_effect_target_no_pos", ok, "h=%x" % h)
    poss[widget] = pos
    widgets.pop(0x2001)
    slogs.clear()
    h = r.call(0x6F1DA2A0, args=(name_id, 0x2001, att1))
    ok = h == 0 and slogs == [] and tgt == []
    chk("b7_add_special_effect_target_null_widget", ok, "h=%x slogs=%s" % (h, slogs))
    widgets[0x2001] = widget
    lines.append("  部件句柄解析为空 → null（不取串）；部件无位置对象（FUN_6f6a0ad0 为空）→ null（取串后止）")

    # ---- B9 AddSpellEffect* 与 effecttype 跳表 ----
    lines.append("\n## B9 effecttype 跳表 FUN_6f1e1520(ecx=能力码, edx=effecttype, 栈=index)（真字节；六个能力数据取值臂与缺省臂为记录桩）")
    arms = (0x6F3265E0, 0x6F323430, 0x6F326340, 0x6F322E60, 0x6F324730, 0x6F3244A0, 0x6F323C60)
    path_of = {}
    for a in arms:
        def _arm(mm, ab, _a=a):  # 取值臂 (ecx=能力码, edx=index)，零栈参（FUN_6f1e1520 自身 ret 4 弹出 index）
            arm_log.append((_a, mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX)))
            return 0, path_of.get((_a, mm.mu.reg_read(xr.UC_X86_REG_EDX)), 0)
        r.hook(a, _arm)
    AHFS = 0x41486673  # 'AHfs'
    codes = {}

    def _code(mm, ab):  # FUN_6f1c25d0(ecx=宿主, 栈=串)->能力码（替身：已知名表）
        s = cstr_at(mm, mm.r32(ab))
        v = {"AHfs": AHFS}.get(s, 0xFFFFFFFF)
        codes[s] = v
        return 1, v
    r.hook(0x6F1C25D0, _code)
    jass_ids = []

    def _tojass(mm, ab):  # FUN_6f1da520(ecx=路径 cstr)（替身：空 → 0；登记并返回 JASS 串 id）
        if mm.mu.reg_read(xr.UC_X86_REG_ECX) == 0:
            return 0, 0
        jass_ids.append(cstr_at(mm, mm.mu.reg_read(xr.UC_X86_REG_ECX)))
        return 0, 0x4000 + len(jass_ids)
    r.hook(0x6F1DA520, _tojass)

    def set_paths(path, idx=0):  # 让每个取值臂对 (臂, idx) 返回 path
        path_of.clear()
        for a in arms:
            path_of[(a, idx)] = path
    table = []
    for t in range(0, 8):
        reset()
        p = r.cstr("P%d" % t)
        set_paths(p)
        h = r.call(0x6F1DA2F0, args=(AHFS, t, xp, yp))  # AddSpellEffectById(abilityId, t, x, y)：index 恒 0
        table.append((t, h, arm_log[0] if arm_log else None, r.readcstr(vt41[-1][4][4]) if vt41 else None))
    exp_arm = {1: 0x6F3265E0, 2: 0x6F323430, 3: 0x6F326340, 4: 0x6F322E60, 5: 0x6F324730, 6: 0x6F3244A0}
    ok = all(h == 0x100001 and log == (exp_arm.get(t, 0x6F323C60), AHFS, 0) and pth == "P%d" % t for (t, h, log, pth) in table)
    chk("b9_effecttype_jump_table", ok, "table=%s" % [(t, hex(hh), log, pth) for (t, hh, log, pth) in table])
    lines.append("  type=edx：dec edx; >5 → 缺省臂；跳表 0x6f1e1584（type−1）：" + "；".join(
        "type %d → FUN_%x" % (t, a) for t, a in sorted(exp_arm.items())) + "；type 0 与 ≥7 → 缺省臂 FUN_6f323c60（各臂实参 ecx=能力码、edx=index，零栈参）=%s" % ok)
    lines.append("  AddSpellEffectById(abilityId, t, x, y) → 路径非空则走 FUN_6f1d9c10(路径,&x,&y) 同 AddSpecialEffect（地面高、vt+0xa4、域门、句柄登记）")
    reset()
    set_paths(0)
    h = r.call(0x6F1DA2F0, args=(AHFS, 1, xp, yp))
    set_paths(r.cstr(""))
    h2 = r.call(0x6F1DA2F0, args=(AHFS, 1, xp, yp))
    ok = h == 0 and h2 == 0 and made == [] and handles == []
    chk("b9_spell_effect_empty_path", ok, "h=%x h2=%x made=%d" % (h, h2, len(made)))
    lines.append("  取值臂返回空（NULL 或空串）→ 返 null，不建对象=%s" % ok)
    n1 = r.str_id("AHfs")
    n_bad = r.str_id("XXXX")
    p_by = r.cstr("ByName")
    set_paths(p_by)
    reset()
    h = r.call(0x6F1DA2D0, args=(n1, 2, xp, yp))  # AddSpellEffect(名, t, x, y)
    a_ok = h == 0x100001 and arm_log == [(0x6F323430, AHFS, 0)] and handles[0][0] == w.world and r.readcstr(vt41[0][4][4]) == "ByName"
    reset()
    h = r.call(0x6F1DA2D0, args=(n_bad, 2, xp, yp))
    b_ok = h == 0 and arm_log == [] and made == [] and codes["XXXX"] == 0xFFFFFFFF
    reset()
    p_bad = r.cstr("BadName")
    set_paths(p_bad)
    tgt.clear()
    h = r.call(0x6F1DA3C0, args=(n_bad, 2, 0x2001, att1))  # AddSpellEffectTarget(名, t, widget, attach)
    c_ok = h == 0x100001 and arm_log == [(0x6F323430, 0, 0)] and len(tgt) == 1 and tgt[0][:4] == (widget, cstr_at(m, p_bad), 0x77, 0) and tgt[0][5] == 3
    reset()
    jass_ids.clear()
    set_paths(p_by, 1)
    j1 = r.call(0x6F1E15A0, args=(n1, 3, 1))     # GetAbilityEffect(名, t, index)
    j2 = r.call(0x6F1E15A0, args=(n_bad, 3, 1))
    j3 = r.call(0x6F1E15D0, args=(AHFS, 3, 1))   # GetAbilityEffectById
    j4 = r.call(0x6F1E15D0, args=(AHFS, 3, 5))
    set_paths(0, 5)
    j5 = r.call(0x6F1E15D0, args=(AHFS, 3, 5))
    d_ok = (j1 == 0x4001 and j2 == 0 and j3 == 0x4002 and j4 == 0 and j5 == 0 and jass_ids == [cstr_at(m, p_by)] * 2
            and arm_log == [(0x6F326340, AHFS, 1), (0x6F326340, AHFS, 1), (0x6F326340, AHFS, 5), (0x6F326340, AHFS, 5)])
    chk("b9_spell_effect_name_variants", a_ok and b_ok and c_ok and d_ok, "%s %s %s %s j=%s ids=%s tgt=%s arm=%s" % (
        a_ok, b_ok, c_ok, d_ok, [hex(v) for v in (j1, j2, j3, j4, j5)], jass_ids, tgt, [(hex(a), hex(ab), ix) for a, ab, ix in arm_log]))
    lines.append("  名称变体：FUN_6f1d9b60(名)=FUN_6f1c25d0(宿主,串) 的能力码（−1→0）；AddSpellEffect/AddSpellEffectLoc 与 GetAbilityEffect 对码 0 设门返 null；"
                 "**AddSpellEffectTarget 例外**：其门比较的是 −1（FUN_6f1d9b60 永不返回 −1），未知名以能力码 0 进入取值臂=%s" % (a_ok and b_ok and c_ok and d_ok))
    lines.append("  GetAbilityEffect(名, t, index)/GetAbilityEffectById(id, t, index)：路径 → FUN_6f1da520(ecx=路径)（空路径 → 0）→ cstr 转 JASS 串 id；index 原样转 edx")
    p_loc = r.cstr("LocPath")
    set_paths(p_loc)
    reset()
    h = r.call(0x6F1DA320, args=(AHFS, 1, 0x1002))  # AddSpellEffectByIdLoc(id, t, whichLocation)
    ok = h == 0x100001 and arm_log == [(0x6F3265E0, AHFS, 0)] and gz_calls == [(2222.0, 3333.0, 1, 0xFFFFFFFF, 0)] and r.readcstr(vt41[0][4][4]) == "LocPath"
    reset()
    h = r.call(0x6F1DA360, args=(n1, 1, 0x1002))   # AddSpellEffectLoc(名, t, whichLocation)
    ok2 = h == 0x100001 and arm_log == [(0x6F3265E0, AHFS, 0)] and gz_calls == [(2222.0, 3333.0, 1, 0xFFFFFFFF, 0)]
    reset()
    tgt.clear()
    arm_log.clear()
    h = r.call(0x6F1DA3E0, args=(AHFS, 6, 0x2001, att1))  # AddSpellEffectTargetById(abilityId, t, widget, attach)
    ok3 = h == 0x100001 and arm_log == [(0x6F3244A0, AHFS, 0)] and len(tgt) == 1 and tgt[0][:4] == (widget, cstr_at(m, p_loc), 0x77, 0) and tgt[0][5] == 3
    reset()
    tgt.clear()
    h = r.call(0x6F1DA3E0, args=(AHFS, 0, 0x2001, att1))  # type 0 → 缺省臂
    ok4 = h == 0x100001 and arm_log == [(0x6F323C60, AHFS, 0)] and len(tgt) == 1
    chk("b9_spell_effect_loc_target", ok and ok2 and ok3 and ok4, "%s %s %s %s tgt=%s arm=%s h=%x" % (ok, ok2, ok3, ok4, tgt, [(hex(a), hex(ab), ix) for a, ab, ix in arm_log], h))
    lines.append("  AddSpellEffectLoc/ByIdLoc → 位置对象 x/y 后走 ById；AddSpellEffectTargetById(type, widget, attach) 与名称变体共用公共体 0x6f1da3e0（实参 (abilityId, t, widget, attach)：ecx=abilityId、edx=t）=%s"
                 % (ok and ok2 and ok3 and ok4))



def section_b_fx2(pe, r, out, chk):
    """B8 DestroyEffect 边界（独立 Rig）。"""
    m = r.m
    lines = out
    w = WorldRig(r)
    DOM = (0x11111111, 0x22222222)
    unit = r.alloc(0x40)
    m.w32(unit + 0xC, 0x2B61676C, 0, 0)  # 宿主域对象壳：+0xc tag 'lga+'、+0x10、+0x14（位 31＝死亡）
    w.stats[DOM] = unit
    lines.append("\n## B8 DestroyEffect(0x6f1df5b0)→FUN_6f1cf250→FUN_6f1d38c0→vt+0x9c FUN_6f6ba9b0／FUN_6f6baa70（全链真字节；"
                 "句柄表基址/类型判定 FUN_6f02fbf0/定时器/Misc 读为替身，x87 取时长调用 call eax(0x6f6baa01) 为站点桩）")
    log_misc = []
    hook_misc(r, log_misc)
    MISC_KEYS.clear()
    MISC_KEYS["EffectDeathTime"] = bits(5.0)
    tb = r.alloc(0x100)
    m.w32(w.world + 0x19C, tb)  # FUN_6f268380：代理=[基+句柄×12−0xbffffc]
    r.hook(0x6F02FBF0, lambda mm, ab: (0, 1 if mm.mu.reg_read(xr.UC_X86_REG_EDX) == 0x2B45496D else 0))  # 类型判定替身（'mIE+'）
    dtors, vt5c, vt1c = [], [], []

    def new_fx(vt9c, keys=DOM, rc=1):
        # 键为字节偏移：vt+0 析构、vt+0x1c 接口查询（返自身）、vt+0x5c 立即销毁、vt+0x8c（调用站 0x6f6baa01 以站点桩拦截，永不被调）、vt+0x9c 销毁入口
        slots = {0: (lambda mm, ab: (dtors.append(mm.mu.reg_read(xr.UC_X86_REG_ECX)), (0, 0))[1]),
                 0x1C: (lambda mm, ab: (vt1c.append(mm.mu.reg_read(xr.UC_X86_REG_ECX)), (0, mm.mu.reg_read(xr.UC_X86_REG_ECX)))[1]),
                 0x5C: (lambda mm, ab: (vt5c.append(mm.mu.reg_read(xr.UC_X86_REG_ECX)), (0, 0))[1]),
                 0x8C: 0x6F0562E0, 0x9C: vt9c}
        obj = r.alloc(0x100)
        m.w32(obj + 0xC, keys[0], keys[1])
        m.w32(obj + 4, rc)
        m.w32(obj, r.vtable({k // 4: v for k, v in slots.items()}, "fxdest"))
        return obj
    cancels, timers, dur_calls, pend = [], [], [], {}
    r.stub(0x6F0434F0, 0, 0, cancels, "cancel")  # (ecx=&定时器) 裸 ret

    def _arm_timer(mm, ab):  # FUN_6f043700(ecx=&定时器, 栈=&时长, 0xd01c4, this, 0, 旗) ret 0x14
        timers.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab), [mm.r32(ab + 4 * k) for k in range(1, 5)]))
        return 5, 0
    r.hook(0x6F043700, _arm_timer)

    def dur_call(mm):  # 0x6f6baa01：call eax＝[vt+0x8c]（ecx=this，栈 1,0,1；被调体 ret 0xc，x87 返回）
        esp = mm.mu.reg_read(xr.UC_X86_REG_ESP)
        dur_calls.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(esp), mm.r32(esp + 4), mm.r32(esp + 8)))
        mm.mu.reg_write(xr.UC_X86_REG_ESP, esp + 12)
    r.site_skip(0x6F6BAA01, 2, dur_call)
    r.site_skip(0x6F6BAA03, 3, lambda mm: mm.w32(mm.mu.reg_read(xr.UC_X86_REG_EBP) - 4, pend.pop("v", 0)))
    lines.append("  dur=vt+0x8c(this,1,0,1)（死亡动画时长，x87）；宿主死亡 edi＝对象域为 'lga+' ∧ [+0x20]==0 ∧ [+0x14] 最高位为 1")
    lines.append("  dur | 宿主死亡 | 引擎动作（立即＝FUN_6f0434f0(&this[0x2c])＋vt+0x5c(this)；定时＝FUN_6f043700(&this[0x2c],&dur,0xd01c4,this,0,旗)）")
    bad = 0
    for dur in (0.0, 0.5, -1.0, float("nan")):
        for dying in (0, 1):
            m.w32(unit + 0x14, 0x80000000 if dying else 0)
            obj = new_fx(0x6F6BA9B0)
            m.w32(tb + 0x10, obj)  # 句柄 0x100001 的代理
            cancels.clear()
            timers.clear()
            vt5c.clear()
            dtors.clear()
            vt1c.clear()
            log_misc.clear()
            pend["v"] = bits(dur)
            r.call(0x6F1DF5B0, args=(0x100001,), max_insns=400000)
            misc_read = [k for (_s, k, _v) in log_misc]
            common = dur_calls[-1] == (obj, 1, 0, 1) and vt1c == [obj] and m.r32(obj + 4) == 1 and dtors == []
            if dur == 0.0 and dying:
                exp = "立即销毁"
                ok = cancels == [("cancel", obj + 0x2C, 0x22222222, [])] and vt5c == [obj] and timers == [] and misc_read == []
            elif dying:
                exp = "定时=死亡时长(旗 1)"
                ok = (len(timers) == 1 and timers[0][0] == obj + 0x2C and timers[0][2] == [0xD01C4, obj, 0, 1] and m.r32(timers[0][1]) == bits(dur)
                      and cancels == [] and vt5c == [] and misc_read == [])
            else:
                exp = "定时=EffectDeathTime(旗 0)"
                ok = (len(timers) == 1 and timers[0][0] == obj + 0x2C and timers[0][2] == [0xD01C4, obj, 0, 0] and m.r32(timers[0][1]) == bits(5.0)
                      and cancels == [] and vt5c == [] and misc_read == ["EffectDeathTime"])
            ok = ok and common
            bad += 0 if ok else 1
            lines.append("  %-4g | %d | %s%s" % (dur, dying, exp, "" if ok else "   <-- MISMATCH cancels=%s timers=%s misc=%s vt5c=%s" % (
                [(n, hex(a), hex(b), c) for n, a, b, c in cancels], [(hex(a), hex(b), c) for a, b, c in timers], misc_read, [hex(v) for v in vt5c])))
    chk("b8_destroy_effect_boundary", bad == 0, "不符 %d" % bad)
    lines.append("  即：无死亡动画（dur==0）∧宿主死亡 → 立即销毁；有死亡动画（dur≠0，含 NaN 与负值：ucomiss 无序入 jp）∧宿主死亡 → 以该时长起定时器（旗 1）；"
                 "宿主存活 → 无论 dur 一律以 Misc「EffectDeathTime」起定时器（旗 0）；引用计数进出平衡、不析构")
    # Fogged 变体
    m.w32(unit + 0x14, 0x80000000)
    K2 = (0x77777777, 0x88888888)
    unit2 = r.alloc(0x40)  # 第二宿主对象：+0xc/+0x10=域键 → 域对象 dom2（tag 'lga+'）
    m.w32(unit2 + 0xC, K2[0], K2[1])
    dom2 = r.alloc(0x40)
    m.w32(dom2 + 0xC, 0x2B61676C, 0, 0)
    w.stats[K2] = dom2
    vt98 = []
    m.w32(unit2, r.vtable({0x98 // 4: (lambda mm, ab: (vt98.append(mm.mu.reg_read(xr.UC_X86_REG_ECX)), (0, 0))[1])}, "unit2"))
    fog_obj = []
    r.hook(0x6F044150, lambda mm, ab: (fog_obj.append(mm.mu.reg_read(xr.UC_X86_REG_ECX)), (0, unit2))[1])
    obj = new_fx(0x6F6BAA70)
    m.w32(obj + 0x78, 0x55555555, 0x66666666)
    m.w32(tb + 0x10, obj)

    def fog_run():
        for lst in (fog_obj, vt98, cancels, timers, vt5c):
            lst.clear()
        pend["v"] = bits(1.0)
        r.call(0x6F1DF5B0, args=(0x100001,), max_insns=400000)
    fog_run()
    a = (fog_obj == [obj + 0x78] and vt98 == [unit2] and cancels == [] and len(timers) == 1 and timers[0][2] == [0xD01C4, obj, 0, 1] and m.r32(timers[0][1]) == bits(1.0))
    m.w32(obj + 0x7C, 0xFFFFFFFF)  # 键 (x,-1)：按位与非 -1 → 仍取宿主
    fog_run()
    b = fog_obj == [obj + 0x78] and vt98 == [unit2] and len(timers) == 1
    m.w32(obj + 0x78, 0xFFFFFFFF)  # 键 (-1,-1) → 跳过宿主查询
    fog_run()
    c = fog_obj == [] and vt98 == [] and len(timers) == 1 and timers[0][2] == [0xD01C4, obj, 0, 1]
    m.w32(obj + 0x78, 0x55555555)
    m.w32(obj + 0x7C, 0x66666666)
    m.w32(dom2 + 0x20, 1)  # 宿主域门失败 → 不调 vt+0x98
    fog_run()
    d = fog_obj == [obj + 0x78] and vt98 == [] and len(timers) == 1
    m.w32(dom2 + 0x20, 0)
    m.w32(dom2 + 0xC, 0x2B45496D)  # 宿主 tag 非 'lga+' → 不调 vt+0x98
    fog_run()
    e = fog_obj == [obj + 0x78] and vt98 == [] and len(timers) == 1
    chk("b8_destroy_effect_fogged", a and b and c and d and e, "%s %s %s %s %s fog=%s vt98=%s timers=%s" % (a, b, c, d, e, [hex(v) for v in fog_obj], [hex(v) for v in vt98], timers))
    lines.append("  CEffectImageFogged 的 vt+0x9c＝FUN_6f6baa70：([this+0x78]&[this+0x7c])≠-1 → FUN_6f044150(&this[0x78]) 取宿主对象，过域门（'lga+'∧[+0x20]==0）后调宿主 vt+0x98(宿主)，"
                 "再尾跳 FUN_6f6ba9b0（本对象的宿主与死亡判定）=%s" % (a and b and c and d and e))
    # 句柄门：0／<0x100000／表项空／代理域门不过
    m.w32(tb + 0x10, 0)
    n0 = len(dur_calls)
    rets = [r.call(0x6F1DF5B0, args=(h_,)) for h_ in (0, 5, 0x100001)]
    obj = new_fx(0x6F6BA9B0)
    m.w32(tb + 0x10, obj)
    m.w32(unit + 0x20, 1)  # FUN_6f1cf250 的域门：单位域 [+0x20]!=0 → 不取对象
    rets.append(r.call(0x6F1DF5B0, args=(0x100001,)))
    m.w32(unit + 0x20, 0)
    gate_ok = len(dur_calls) == n0
    pend["v"] = bits(0.0)
    rets.append(r.call(0x6F1DF5B0, args=(0x100001,), max_insns=400000))
    ok = gate_ok and len(dur_calls) == n0 + 1
    chk("b8_destroy_effect_handle_gates", ok, "%s rets=%s" % (gate_ok, [hex(v) for v in rets]))
    lines.append("  句柄门：h=0 或 h<0x100000 → 0；表项空或代理域门（单位域 [+0x20]==0）不过 → 0；均不触发 vt+0x9c（返回值＝尾跳残留，void native 不计）=%s" % ok)


def section_c(pe, r, out, chk):
    """C 节（Q3 天气）：natives→天气管理器→记录（独立 Rig）。"""
    m = r.m
    lines = out
    lines.append("\n## C1 天气管理器惰建与 512 网格（AddWeatherEffect 0x6f1da650／FUN_6f76d8e0／FUN_6f771060／FUN_6f727fd0／FUN_6f7445a0／FUN_6f745ed0 真字节；"
                 "世界单例为合成壳（真体 FUN_6f70be00 0x22f0 B）；地形查询 FUN_6f71ea10／FUN_6f722b10 与每格原型工厂 FUN_6f745280 为替身）")
    world = r.alloc(0x2300)
    m.w32(0x6FBEE158, world)
    BOUNDS = (-2048.0, -1024.0, 4096.0, 3072.0)  # minX, minY, maxX, maxY → 世界 +0xc4
    m.wf(world + 0xC4, *BOUNDS)
    m.w32(world + 0x970, 0)  # 选项位：bit12＝天气总开关
    vt_calls = []

    def _vt(mm, ab):  # [世界+0x22ec](ecx=音名, edx=旗, 栈=中心y, 中心x, 半高, 半宽)（调用站不清栈→被调方弹 4 参）
        vt_calls.append((cstr_at(mm, mm.mu.reg_read(xr.UC_X86_REG_ECX)), mm.mu.reg_read(xr.UC_X86_REG_EDX), [mm.r32(ab + 4 * k) for k in range(4)]))
        return 4, 0
    m.w32(world + 0x22EC, r.new_stub(_vt))  # 世界对象 +0x22ec＝音区回调函数指针字段（非虚表槽）
    rects = {}

    def _rect(mm, ab):  # FUN_6f1d0790(ecx=rect 句柄)->rect 对象（替身）
        return 0, rects.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)
    r.hook(0x6F1D0790, _rect)
    terrain_q = []
    r.hook(0x6F71EA10, lambda mm, ab: (terrain_q.append(("FUN_6f71ea10", [flt(mm.r32(mm.r32(ab) + 4 * k)) for k in range(4)])), (1, 0x5A))[1])  # (ecx=世界, &rect4) ret 4
    height_q = []

    def hz_call(mm):  # 0x6f74609a：call FUN_6f722b10(ecx=世界, &center)（x87 返回，被调体弹 1 参）
        esp = mm.mu.reg_read(xr.UC_X86_REG_ESP)
        p = mm.r32(esp)
        height_q.append((flt(mm.r32(p)), flt(mm.r32(p + 4))))
        mm.mu.reg_write(xr.UC_X86_REG_ESP, esp + 4)
    r.site_skip(0x6F74609A, 5, hz_call)
    r.site_skip(0x6F74606C, 3, lambda mm: mm.w32(mm.mu.reg_read(xr.UC_X86_REG_EBP) - 0x14, bits(f32(7.0 + 0.01 * len(height_q)))))  # fstp [ebp-0x14]
    db = r.alloc(0x10)
    r.stub(0x6F706560, db, 0, None, "weather_db")  # 天气文本库单例 [0x6fbed484]（TerrainArt\Weather）替身
    protos, factory_log = [], []

    def _factory(mm, ab):  # FUN_6f745280(ecx=网格单元, 栈=effectId（记录内存序，即字节翻转后）) ret 4：单元内按 effectId 建原型（0x230 B，+0x1d8 引用计数）并增引用；返回值调用站不存
        cell = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        eid = mm.r32(ab)
        p = r.alloc(0x240)
        m.w32(p + 0x1D8, 1)
        m.w32(p + 0x1DC, eid)
        protos.append(p)
        factory_log.append((cell, eid))
        return 1, p
    r.hook(0x6F745280, _factory)
    set_calls, rel_calls = [], []
    r.stub(0x6F746EE0, 0, 2, set_calls, "proto_enable")  # (ecx=原型, 栈=effectId, 旗) ret 8；edx 为调用站残留不计
    r.stub(0x6F746850, 0, 1, rel_calls, "proto_release")  # (ecx=原型, 栈=effectId) ret 4；edx 为调用站残留不计

    def _memset(mm, ab):  # FUN_6f7716ba(dst, c, n) cdecl
        mm.w(mm.r32(ab), bytes([mm.r32(ab + 4) & 0xFF]) * mm.r32(ab + 8))
        return 0, mm.r32(ab)
    r.hook(0x6F7716BA, _memset)
    names = {0x69616C52: "RainLight", 0x6161524C: "LightRays", 0x58585858: "", 0x2D2D2D2D: "-"}  # 键＝记录内存序（字节翻转后）的 effectId

    def _name(mm, ab):  # FUN_6f7457c0(ecx=库, 栈=effectId, &buf, 0x104) ret 0xc
        s = names.get(mm.r32(ab), "Other")
        mm.w(mm.r32(ab + 4), s.encode("ascii") + b"\0")
        return 3, 0
    r.hook(0x6F7457C0, _name)
    warns = []

    def _loc(mm, ab):  # FUN_6f700320(ecx=键, edx=&buf, 栈=容量, 0) ret 8：取本地化串（替身＝键本身）
        mm.w(mm.mu.reg_read(xr.UC_X86_REG_EDX), cstr_at(mm, mm.mu.reg_read(xr.UC_X86_REG_ECX)).encode("ascii") + b"\0")
        return 2, 0

    def _sprintf(mm, ab):  # Storm #578 SSPrintF(buf, size, fmt, a, b) cdecl 5 参
        fmt = cstr_at(mm, mm.r32(ab + 8))
        s = fmt % (cstr_at(mm, mm.r32(ab + 0xC)), mm.r32(ab + 0x10))
        mm.w(mm.r32(ab), s.encode("ascii") + b"\0")
        return 0, len(s)
    r.hook(0x6F700320, _loc)
    r.m.set_import(("Storm.dll", "#578"), _sprintf)
    r.hook(0x6F7029F0, lambda mm, ab: (warns.append((cstr_at(mm, mm.mu.reg_read(xr.UC_X86_REG_ECX)), mm.mu.reg_read(xr.UC_X86_REG_EDX))), (0, 0))[1])  # 显示警告(ecx=&串, edx=级别)

    def add_rect(handle, x1, y1, x2, y2):
        o = r.alloc(0x40)
        m.wf(o + 0x24, x1, y1, x2, y2)
        rects[handle] = o
        return o
    RLAI, LRAA, NOPE = 0x526C6169, 0x4C526161, 0x58585858
    add_rect(0x3001, 0.0, 0.0, 1024.0, 512.0)
    add_rect(0x3002, -99999.0, -99999.0, 99999.0, 99999.0)
    add_rect(0x3003, 1024.0, 512.0, 0.0, 0.0)
    add_rect(0x3004, 10.5, 20.25, 1024.9, 512.1)
    add_rect(0x3005, 511.9, 511.9, 512.0, 512.0)
    add_rect(0x3006, 4096.0, 3072.0, 4096.0, 3072.0)
    h_null = r.call(0x6F1DA650, args=(0x3009, RLAI))
    ok = h_null == 0 and m.r32(world + 0x78C) == 0
    chk("c1_null_rect", ok, "h=%x mgr=%x" % (h_null, m.r32(world + 0x78C)))
    lines.append("  AddWeatherEffect(rect=null, id) → FUN_6f1d0790 解析为空 → 返 null，管理器不惰建=%s" % ok)
    cell = 512.0
    y_ext = int(f32(f32(BOUNDS[3] - BOUNDS[1]) / cell)) + 1
    x_ext = int(f32(f32(BOUNDS[2] - BOUNDS[0]) / cell)) + 1
    h0 = r.call(0x6F1DA650, args=(0x3001, RLAI))
    mgr = m.r32(world + 0x78C)
    cells_arr, n_cells = m.r32(mgr + 0x1C), m.r32(mgr + 0x18)
    cell_index = {m.r32(cells_arr + 4 * k): k for k in range(n_cells)}
    rec_at = lambda k: m.r32(mgr + 0x3C) + 0x2C * k  # noqa: E731  记录 0x2c B/条
    recs = lambda: [rec_at(k) for k in range(m.r32(mgr + 0x38))]  # noqa: E731
    handles_now = lambda: [m.r32(x) for x in recs()]  # noqa: E731

    def rec_of(h):  # 按句柄现取记录指针（记录数组扩容会搬家，旧指针即失效）
        for x in recs():
            if m.r32(x) == h:
                return x
        return 0
    rec0 = recs()[0] if m.r32(mgr + 0x38) else 0
    c38 = m.r32(cells_arr + 4 * 38)
    exp_rect0 = (0.0, 0.0, 1024.0, 512.0)
    got_rect0 = m.rf(rec0 + 0x18, 4)
    exp_cells = [x * y_ext + y for x in (4, 5, 6) for y in (2, 3)]
    cell_rects = {(cx, cy): m.rf(m.r32(cells_arr + 4 * (cx * y_ext + cy)), 4) for cx in range(x_ext) for cy in range(y_ext)}
    ok = (h0 == 0 and mgr != 0 and m.r32(mgr) == world and m.r32(mgr + 0x44) == 0 and m.rf(mgr + 4, 4) == list(BOUNDS)
          and n_cells == x_ext * y_ext == 117 and m.r32(mgr + 0x14) >= n_cells
          and all(cell_rects[(cx, cy)] == [f32(cx * cell + BOUNDS[0]), f32(cy * cell + BOUNDS[1]), f32(f32(cx * cell + BOUNDS[0]) + cell), f32(f32(cy * cell + BOUNDS[1]) + cell)]
                  for cx in range(x_ext) for cy in range(y_ext))
          and recs() == [rec0] and m.r32(rec0, 2) == [0, 0x69616C52] and got_rect0 == list(exp_rect0) and m.r32(rec0 + 0x28) == 0
          and m.r32(rec0 + 0xC) == 6 and [cell_index[c] for c, _e in factory_log] == exp_cells and all(e == 0x69616C52 for _c, e in factory_log)
          and [m.r32(m.r32(rec0 + 0x10) + 4 * k) for k in range(6)] == [m.r32(cells_arr + 4 * k) for k in exp_cells] and m.r32(rec0 + 8) >= 6
          and len(height_q) == 117 and len(terrain_q) == 117)
    chk("c1_add_weather_effect", ok, "h0=%d mgr=%x n_cells=%d recs=%d rect=%s n_factory=%d cells=%s cond=%s" % (
        h0, mgr, n_cells, len(recs()), got_rect0, len(factory_log), [cell_index.get(c) for c, _e in factory_log[:8]],
        [m.r32(mgr) == world, m.r32(mgr + 0x44), m.rf(mgr + 4, 4), m.r32(mgr + 0x14), cell_rects[(0, 0)], cell_rects[(12, 8)], recs() == [rec0], m.r32(rec0, 2),
         m.r32(rec0 + 0xC), [cell_index[c] for c, _e in factory_log], [m.r32(m.r32(rec0 + 0x10) + 4 * k) for k in range(6)] == [m.r32(cells_arr + 4 * k) for k in exp_cells],
         m.r32(rec0 + 8), len(height_q), len(terrain_q), [hex(v) for v in m.r32(m.r32(rec0 + 0x10), 6)], [hex(m.r32(cells_arr + 4 * exp_cells[0])), hex(m.r32(cells_arr + 4 * exp_cells[1]))]]))
    lines.append("  首次调用惰建管理器：FUN_6f771060→[0x6fbee158] 世界单例；FUN_6f727fd0(世界,1) 分配 0x48 B、ctor FUN_6f7445a0(mgr,世界)：[mgr+0]=世界、[mgr+4..0x10]=世界 +0xc4 的 16 B 地图界、"
                 "[mgr+0x44]=1 → FUN_6f745ed0 建 512 网格单元（每格 0x2c B：+0 x0、+4 y0、+8 x1、+0xc y1、+0x10 地面高、+0x14..0x20 列表头、+0x28 地形查询结果）；"
                 "列数=%d、行数=%d、单元索引=列×行数+行，共 %d 格；随后 FUN_6f745ac0(mgr,(世界[+0x970]>>12)&1) 置总开关=%s" % (x_ext, y_ext, n_cells, ok))
    lines.append("  AddWeatherEffect(whichRect, effectId) → rect 对象 +0x24/+0x28/+0x2c/+0x30 = x1/y1/x2/y2 → FUN_6f7453f0(mgr,&rect4,effectId)：**effectId 字节翻转后入记录**（JASS 整数 0x526C6169 'RLai' → 记录 +4=0x69616c52，即内存序串 \"RLai\"；原型工厂与音名查询都用翻转值）；句柄=最小未用非负整数（首条=0）；"
                 "记录 0x2c B：+0 句柄、+4 effectId、+8..0x14 覆盖网格单元指针表头（容量/计数/数组/增量）、+0x18..0x24 钳制后的 rect4(x1,y1,x2,y2)、+0x28 使能旗（**新建即为 0=禁用**）")
    lines.append("  覆盖单元数＝(x1c−x0c+1)×(y1c−y0c+1)，其中 c=trunc((坐标−地图下界)÷512.0f)（SSE 除法＋cvttss2si），序为先列后行；对每个单元调 FUN_6f745280(单元, effectId)（单元内按 effectId 建/复用原型并增引用，返回值不存），"
                 "**记录 +8..0x14 的指针数组存的是被覆盖的网格单元指针**；本例 rect (0,0,1024,512) → 列 4..6、行 2..3 → 6 个，单元索引 %s" % exp_cells)
    # 钳制／退化／小数／零面积
    h1 = r.call(0x6F1DA650, args=(0x3002, LRAA))
    rec1 = recs()[1]
    n1 = len(factory_log)
    exp_rect1 = list(BOUNDS)
    ok = (h1 == 1 and m.rf(rec1 + 0x18, 4) == exp_rect1 and m.r32(rec1 + 0xC) == 117 and m.r32(rec1, 2) == [1, 0x6161524C]
          and [cell_index[c] for c, _e in factory_log[6:]] == list(range(117)) and all(e == 0x6161524C for _c, e in factory_log[6:]))
    dbg_clamp = [h1 == 1, m.rf(rec1 + 0x18, 4), m.r32(rec1 + 0xC), m.r32(rec1, 2), [cell_index[c] for c, _e in factory_log[6:8]], len(factory_log), sorted(e for _c, e in factory_log[6:])[:1]]
    chk("c1_rect_clamp", ok, "h1=%d rect=%s n=%d dbg=%s" % (h1, m.rf(rec1 + 0x18, 4), m.r32(rec1 + 0xC), dbg_clamp))
    lines.append("  越界 rect (−99999,−99999,99999,99999) → 逐坐标钳到地图界（comiss 序：>上界取上界、≤下界取下界）→ 覆盖全部 %d 格=%s" % (n_cells, ok))
    factory_log.clear()
    h2 = r.call(0x6F1DA650, args=(0x3003, RLAI))
    rec2 = recs()[2]
    ok = h2 == 2 and factory_log == [] and m.r32(rec2 + 0xC) == 0 and m.rf(rec2 + 0x18, 4) == [1024.0, 512.0, 0.0, 0.0]
    chk("c1_degenerate_rect", ok, "h2=%d n=%d factory=%d" % (h2, m.r32(rec2 + 0xC), len(factory_log)))
    lines.append("  退化 rect（x1>x2 且 y1>y2，钳制不改序）→ 行/列数为负 → 不建原型（计数 0），记录与句柄照常建立=%s" % ok)
    factory_log.clear()
    h3 = r.call(0x6F1DA650, args=(0x3004, RLAI))
    rec3 = recs()[3]
    exp3 = [x * y_ext + y for x in (4, 5, 6) for y in (2, 3)]

    def gcells(v, lo):
        return int(f32(f32(v - lo) / cell))
    x0c, x1c, y0c, y1c = gcells(10.5, BOUNDS[0]), gcells(1024.9, BOUNDS[0]), gcells(20.25, BOUNDS[1]), gcells(512.1, BOUNDS[1])
    ok = (h3 == 3 and m.rf(rec3 + 0x18, 4) == [10.5, 20.25, f32(1024.9), f32(512.1)] and [cell_index[c] for c, _e in factory_log] == exp3
          and (x0c, x1c, y0c, y1c) == (4, 6, 2, 3))
    chk("c1_fractional_rect", ok, "h3=%d cells=%s model=%s rect=%s" % (h3, [cell_index[c] for c, _e in factory_log], (x0c, x1c, y0c, y1c), m.rf(rec3 + 0x18, 4)))
    lines.append("  小数 rect：记录保留原值（钳制不动），格下标 cvttss2si 截断（本例 (10.5,20.25,1024.9,512.1) → x0c..=%s → 6 格）=%s" % ((x0c, x1c, y0c, y1c), ok))
    factory_log.clear()
    h4 = r.call(0x6F1DA650, args=(0x3005, RLAI))
    rec4 = recs()[4]
    exp4 = [x * y_ext + y for x in (4, 5) for y in (2, 3)]
    ok = (h4 == 4 and m.r32(rec4 + 0xC) == 4 and [cell_index[c] for c, _e in factory_log] == exp4
          and (gcells(511.9, BOUNDS[0]), gcells(512.0, BOUNDS[0]), gcells(511.9, BOUNDS[1]), gcells(512.0, BOUNDS[1])) == (4, 5, 2, 3))
    chk("c1_tiny_rect", ok, "h4=%d n=%d cells=%s" % (h4, m.r32(rec4 + 0xC), [cell_index[c] for c, _e in factory_log]))
    lines.append("  跨格线的窄 rect (511.9,511.9,512,512) → x0c=4,x1c=5,y0c=2,y1c=3 → 2×2=4 格=%s" % ok)
    factory_log.clear()
    h5 = r.call(0x6F1DA650, args=(0x3006, NOPE))
    rec5 = recs()[5]
    ok = (h5 == 5 and m.r32(rec5, 2) == [5, NOPE] and m.r32(rec5 + 0xC) == 1 and [cell_index[c] for c, _e in factory_log] == [12 * y_ext + 8]
          and m.rf(rec5 + 0x18, 4) == [4096.0, 3072.0, 4096.0, 3072.0])
    chk("c1_corner_point", ok, "h5=%d n=%d cells=%s" % (h5, m.r32(rec5 + 0xC), [cell_index[c] for c, _e in factory_log]))
    lines.append("  地图右上角单点 rect → 1 格（末格）；未登记的 effectId 不设门，原样入记录（其参数由原型侧读 Weather 文本库）=%s" % ok)

    # ---- C2 Enable / Remove ----
    lines.append("\n## C2 EnableWeatherEffect(0x6f1e0090→FUN_6f746f30)／RemoveWeatherEffect(0x6f1f3000→FUN_6f746910)（真字节；每格原型使能/释放 FUN_6f746ee0/6f746850 为记录桩）")
    factory_log.clear()
    set_calls.clear()
    rel_calls.clear()
    vt_calls.clear()
    r.call(0x6F1E0090, args=(h0, 1))
    cells0 = [m.r32(cells_arr + 4 * k) for k in exp_cells]
    ok = (m.r32(rec_of(h0) + 0x28) == 1 and [(n, a, x) for n, a, _d, x in set_calls] == [("proto_enable", c, [0x69616C52, 1]) for c in cells0] and factory_log == [])
    dbg_enable = vt_calls
    chk("c2_enable", ok, "flag=%d set0=%s exp0=%s vt=%s" % (m.r32(rec_of(h0) + 0x28), set_calls[:1], ("proto_enable", cells0[0], [0x69616C52, 1]),
                                                         [(n, f, [hex(v) for v in xs]) for n, f, xs in vt_calls]))
    lines.append("  Enable(h, true)：记录 +0x28:=1；对记录里每个单元调 FUN_6f746ee0(单元, effectId, 1)（单元内按 effectId 找到原型后置使能）；"
                 "随后 FUN_6f746fd0(mgr,序号,(总开关&&旗)?1:0)：总开关 [mgr+0x44]=0（选项位 bit12=0）→ 旗 0，音名非空仍调 [世界+0x22ec](音名, 0, 中心y, 中心x, 高, 宽)=%s" % ok)
    set_calls.clear()
    vt_calls.clear()
    r.call(0x6F1E0090, args=(h0, 1))
    ok = set_calls == [] and vt_calls == []
    chk("c2_enable_idempotent", ok, "set=%d vt=%d" % (len(set_calls), len(vt_calls)))
    lines.append("  Enable(h, true) 重复（旗已是 1）→ 直接返回，不触碰原型=%s" % ok)
    vt_calls.clear()
    r.call(0x6F1E0090, args=(h0, 0))
    ok = (m.r32(rec_of(h0) + 0x28) == 0 and [(n, a, x) for n, a, _d, x in set_calls] == [("proto_enable", c, [0x69616C52, 0]) for c in cells0])
    dbg_disable = vt_calls
    chk("c2_disable", ok, "flag=%d set=%d vt=%s" % (m.r32(rec_of(h0) + 0x28), len(set_calls), [(n, f, [hex(v) for v in xs]) for n, f, xs in dbg_disable]))
    lines.append("  Enable(h, false)：记录 +0x28:=0；对每个单元 FUN_6f746ee0(单元, effectId, 0)；[世界+0x22ec](音名, 0, …)=%s" % ok)
    # 总开关=1 → 通知
    m.w32(world + 0x970, 1 << 12)
    set_calls.clear()
    vt_calls.clear()
    warns.clear()
    r.call(0x6F745AC0, args=(1,), ecx=mgr)  # FUN_6f745ac0(mgr, 旗)：总开关切换
    a = m.r32(mgr + 0x44) == 1 and vt_calls == []
    set_calls.clear()
    vt_calls.clear()
    r.call(0x6F1E0090, args=(h0, 1))
    exp_vt = [("RainLight", 1, [bits(f32(v)) for v in (f32(f32(0.0 + 512.0) * 0.5), f32(f32(0.0 + 1024.0) * 0.5), f32(512.0 - 0.0), f32(1024.0 - 0.0))])]  # 中心y, 中心x, 高, 宽
    ok = (len(set_calls) == 6 and vt_calls == exp_vt)
    chk("c2_enable_notify", a and ok, "vt=%s exp=%s" % ([(n, f, [hex(v) for v in xs]) for n, f, xs in vt_calls], [(n, f, [hex(v) for v in xs]) for n, f, xs in exp_vt]))
    lines.append("  总开关=1 ∧ Enable(h,true) → FUN_6f746fd0(mgr,记录序号,1)：取音名（FUN_6f7457c0(库,effectId,串)）非空且非「-」且 [世界+0x22ec] 非空 → 回调(ecx=音名, edx=旗, 栈序=中心y, 中心x, 高, 宽)（SSE：中心=(a+b)×0.5f、高=y2−y1、宽=x2−x1）=%s" % (a and ok))
    set_calls.clear()
    vt_calls.clear()
    r.call(0x6F1E0090, args=(h0, 0))
    ok = len(set_calls) == 6 and vt_calls == [("RainLight", 0, exp_vt[0][2])]
    chk("c2_disable_notify", ok, "vt=%s" % vt_calls)
    lines.append("  Enable(h,false)（总开关=1）→ 单元 FUN_6f746ee0(单元,effectId,0)×6＋[世界+0x22ec](音名, 0, …)=%s" % ok)
    set_calls.clear()
    vt_calls.clear()
    r.call(0x6F1E0090, args=(h5, 1))  # effectId 未登记 → 音名空 → 不通知
    ok = len(set_calls) == 1 and vt_calls == []
    chk("c2_enable_no_sound", ok, "set=%d vt=%s" % (len(set_calls), vt_calls))
    lines.append("  音名为空（或「-」）的 effectId → 只置旗与单元使能，不调回调=%s" % ok)
    set_calls.clear()
    vt_calls.clear()
    warns.clear()
    r.call(0x6F1E0090, args=(77, 1))
    ok = warns == [("WESTRING_WARNING_BADWEATHEREFFECT: 77", 0)] and set_calls == [] and vt_calls == []
    chk("c2_enable_unknown_handle", ok, "warns=%s" % warns)
    lines.append("  **未知句柄 → 本地化警告「WESTRING_WARNING_BADWEATHEREFFECT: <句柄>」显示（FUN_6f7029f0(ecx=&串, edx=0)）后返回**=%s" % ok)
    # Remove
    rel_calls.clear()
    warns.clear()
    r.call(0x6F1F3000, args=(h2,))
    ok = (m.r32(mgr + 0x38) == 5 and rel_calls == [] and warns == [] and handles_now() == [0, 1, 5, 3, 4])
    chk("c2_remove", ok, "n=%d rel=%d warns=%s handles=%s" % (m.r32(mgr + 0x38), len(rel_calls), warns, [m.r32(rec, 1)[0] for rec in recs()]))
    lines.append("  Remove(h)：对每个单元 FUN_6f746850(单元, effectId)（单元内原型引用计数 −1，归零则析构并移出单元列表）；记录以「末条覆盖被删槽」法移除（计数 −1）；本条无单元故零调用=%s" % ok)
    rel_calls.clear()
    r.call(0x6F1F3000, args=(h0,))
    ok = (m.r32(mgr + 0x38) == 4 and handles_now() == [4, 1, 5, 3] and [(n, a, x) for n, a, _d, x in rel_calls] == [("proto_release", c, [0x69616C52]) for c in cells0])
    chk("c2_remove_swap", ok, "handles=%s rel=%s exp=%s" % (handles_now(), rel_calls[:1], ("proto_release", cells0[0], [0x69616C52])))
    lines.append("  Remove(首条) → 末条（句柄 4）搬到槽 0：句柄序变为 %s；单元按覆盖序 FUN_6f746850(单元, effectId) 释放=%s" % (handles_now(), ok))
    warns.clear()
    r.call(0x6F1F3000, args=(h0,))
    ok = warns == [("WESTRING_WARNING_BADWEATHEREFFECT: 0", 0)] and m.r32(mgr + 0x38) == 4
    chk("c2_remove_unknown_handle", ok, "warns=%s n=%d" % (warns, m.r32(mgr + 0x38)))
    lines.append("  Remove(已删句柄) → 同样的本地化警告后返回，记录不变=%s" % ok)
    factory_log.clear()
    add_rect(0x3007, 0.0, 0.0, 0.0, 0.0)
    h6 = r.call(0x6F1DA650, args=(0x3007, RLAI))
    h7 = r.call(0x6F1DA650, args=(0x3007, RLAI))
    ok = h6 == 0 and h7 == 2 and handles_now() == [4, 1, 5, 3, 0, 2]
    chk("c2_handle_reuse", ok, "h6=%d h7=%d handles=%s" % (h6, h7, handles_now()))
    lines.append("  **句柄复用**：Add 取「最小未用非负整数」（FUN_6f745bd0 逐个试 0..计数−1，都占用则取计数）→ 删 0、2 后新 Add 依次得 0、2；**首条天气句柄为 0**（JASS 的 null 值）=%s" % ok)


def main():
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    args = ap.parse_args()
    chk_log = []
    checks = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    pe = PeImage(GAME)
    lines = ["# E-0313 昼夜/天空·天气/闪电/特效·图像/漂浮文字/地面贴花 真字节执行台（uc_emu32）",
             "# Game.dll sha256=" + EXPECTED_GAME_SHA256]
    for fn in (section_a, section_a2, section_a3, section_b, section_b_slk, section_b_fx, section_b_fx2,
               section_c, section_d_img, section_d_ubr, section_d_tt, section_s):
        r = Rig()  # 每节独立执行台（分节口径；hook 首挂生效原则下不可串跑）
        fn(pe, r, lines, chk)
    npass = sum(1 for c in checks if c[1])
    lines.append("checks: %d / %d" % (npass, len(checks)))
    for name, ok, detail in checks:
        if not ok:
            lines.append("FAIL %s %s" % (name, detail))
    NL = chr(10)
    text = chr(10).join(lines) + NL
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print("checks: %d / %d" % (npass, len(checks)))
    print("sha256", sha)
    if args.write:
        assert npass == len(checks), "FAIL present; refusing write"
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline=NL) as f:
            f.write(text)
        print("written", SUMMARY_OUT)


if __name__ == "__main__":
    main()
