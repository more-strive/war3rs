#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313c_fxenv_ev3_emu.py — E-0313 增补（FXENV-EV3）真字节执行台探针（uc_emu32）

六节：
  S 闪电专用 RNG 槽 0x6fbf16a0 开局状态定谳（新 uc 实例只跑初始化；T3 复用残留复现）
  F 闪电每帧体 FUN_6f87b3b0 fmod 相位（FUN_6f771fe0 thunk 补真 x87 语义；实参精度与转换序）
  U 每帧体脏位重生成：UV/索引装配（边界对 0.0/0.5、内点 u=(float)edx×inv、v=0/1、字身份序）
  J 每帧无条件二次生成＋0.75/0.25 抖动（非对角 A/B；NS×len 噪声幅度确认向量）
  M 管理器逐记录壳 FUN_6f87b640 逆序遍历＋旗表跳过（FUN_6f87b3b0 记录桩观察）
  L 光照回调三体（FUN_6f36ea90/6f362650/6f36ea70）＋Q5 差报方向（FUN_6f03afb0/FUN_6f0528b0）

模型（整数/float32 逐步舍入）逐向量对拍；读数与模型不符即 FAIL。
用法：
  python -I evidence/parsers/probe_e0313c_fxenv_ev3_emu.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313c-fxenv-ev3-emu.txt（确定性输出，双跑同哈希）。
"""
import hashlib
import math
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import uc_emu32 as UC  # noqa: E402
from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313c-fxenv-ev3-emu.txt")
xr = UC.xr
STUB_BASE = 0x21000000
STUB_STEP = 16

FUN_PERFRAME = 0x6F87B3B0     # 闪电记录每帧体
FUN_SHELL = 0x6F87B640        # 闪电管理器逐记录壳
FUN_GEO = 0x6F87A410          # 几何生成体
FUN_REGSTATIC = 0x6F77121F    # 静态析构登记壳（stub）
FUN_FMOD_THUNK = 0x6F771FE0   # CRT fmod 导入 thunk（jmp [0x6f94e3f8]）
SITE_FMOD_DIVIDEND = 0x6F87B3DD  # fld [ebp-0x10]（除被除数）站
SITE_FMOD_CALL = 0x6F87B3EB      # call FUN_6f771fe0 站（[ebp-0x10]=除数）
SITE_ROUND_EXC = 0x6F7714B6      # FUN_6f7712e0 未屏蔽异常支（E-0313 配方）
RNG_SLOT = 0x6FBF16A0
RNG_TABLE = 0x6F964E48
BUF_VEC = 0x6FBF16A8             # 全局缓冲 {+0 count, +4 cap, +8 array}
BUF_FLAGS = 0x6FBF16B4
FMOD_SLOT = None                 # patch 后分配

FUN_LIGHT_A = 0x6F36EA90
FUN_LIGHT_B = 0x6F362650
FUN_LIGHT_C = 0x6F36EA70
STUB_GAME_GET = 0x6F1C3200
STUB_GRID_RESOLVE = 0x6F2676D0
STUB_ATTR_READ = 0x6F03ADF0
FUN_SOFT_SUB = 0x6F0528B0
FUN_ATTR_WRITE = 0x6F03AFB0
STUB_DOMAIN_RESOLVE = 0x6F037350
STUB_VAL_EVAL = 0x6F10D790
STUB_DIFF_RECV = 0x6F10E2C0


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def flt(b):
    return struct.unpack("<f", struct.pack("<I", b & 0xFFFFFFFF))[0]


def trunc_i(x):
    if x >= 2147483648.0 or x < -2147483648.0:
        return -2147483648
    return int(x)


def ulp_diff(a, b):
    """两个同号 float 的 ulp 距离（粗粒度对拍用）。"""
    ia = struct.unpack("<i", struct.pack("<f", a))[0]
    ib = struct.unpack("<i", struct.pack("<f", b))[0]
    return abs(ia - ib)


class Rig:
    def __init__(self, run_crt_init=True):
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
        self.m.install_msvcr_math()

        def _regstatic(mm, ab):
            self.regstatic_log.append(1)
            return 0, -1

        self.regstatic_log = []
        self.hook(FUN_REGSTATIC, _regstatic)   # cdecl argc=0（调用方 add esp,4 自清）
        self.site_skip(SITE_ROUND_EXC, 7)
        if run_crt_init:
            self.call(0x6F944720, max_insns=200000)

    def call(self, entry, args=(), ecx=None, edx=None, max_insns=8000000):
        return self.m.call(entry, args=args, ecx=ecx, edx=edx, max_insns=max_insns)[0]

    def alloc(self, size):
        return self.m.alloc(size)

    def reg(self, name):
        return self.m.mu.reg_read(getattr(xr, "UC_X86_REG_" + name))

    def hook(self, addr, fn):
        self.m.add_func_hook(addr, fn)

    def site(self, addr, fn):
        self.m.add_site_hook(addr, fn)

    def site_skip(self, addr, skip):
        def h(mm):
            mm.mu.reg_write(xr.UC_X86_REG_EIP, addr + skip)
        self.site(addr, h)

    def stub_addr(self, fn):
        addr = STUB_BASE + STUB_STEP * self.nstub
        self.nstub += 1
        self.hook(addr, fn)
        return addr


# ---------- 参考模型 ----------

def rng_step_model(state, table_bytes):
    """FUN_6f199400 逐句模型（E-0253 增补二·4）。state=[值, 索引字]。"""
    w = state[1]
    b24 = (w >> 24) & 0xFF
    b16 = (w >> 16) & 0xFF
    b8 = (w >> 8) & 0xFF
    b0 = w & 0xFF
    old = state[0]
    b24 -= 4
    if b24 < 0:
        b24 += 0xBC
    b16 -= 0x0C
    if b16 < 0:
        b16 += 0xD4
    b8 -= 0x18
    if b8 < 0:
        b8 += 0xEC
    b0 -= 0x1C
    if b0 < 0:
        b0 += 0xF4
    t24 = struct.unpack_from("<I", table_bytes, b24)[0]
    t16 = struct.unpack_from("<I", table_bytes, b16)[0]
    t8 = struct.unpack_from("<I", table_bytes, b8)[0]
    t0 = struct.unpack_from("<I", table_bytes, b0)[0]
    mixed = (((t24 << 1) | (t24 >> 31)) & 0xFFFFFFFF) ^ (((t16 << 2) | (t16 >> 30)) & 0xFFFFFFFF) \
        ^ (((t8 << 3) | (t8 >> 29)) & 0xFFFFFFFF) ^ t0
    new = (old + mixed) & 0xFFFFFFFF
    state[0] = new
    state[1] = (b24 << 24) | (b16 << 16) | (b8 << 8) | b0
    return new


def rng_init_model(seed):
    """FUN_6f1ae7e0：init(seed) = {seed, (seed%61)<<2 | (seed%59)<<10 | (seed%53)<<18 | (seed%47)<<26}。"""
    return [seed & 0xFFFFFFFF,
            (((seed % 61) << 2) | ((seed % 59) << 10) | ((seed % 53) << 18) | ((seed % 47) << 26)) & 0xFFFFFFFF]


def geo_points_model(A, B, ASL, NS, state, table_bytes):
    """FUN_6f87a410 模型（EV3 非对角确认版）：噪声幅度系数 = NS×len（EV2 契约读法，本班非对角向量确认）；
    基向量 = A + (d×i)×inv 先存、噪声原地逐分量加（乘序两步 f32）。"""
    dx = f32(B[0] - A[0])
    dy = f32(B[1] - A[1])
    dz = f32(B[2] - A[2])
    l2 = f32(f32(f32(dx * dx) + f32(dy * dy)) + f32(dz * dz))
    ln = f32(math.sqrt(l2))
    npts = trunc_i(f32(f32(ln / ASL) + 2.0)) + 1
    inv = f32(1.0 / f32(float(npts - 1)))
    nsl = f32(NS * ln)
    pts = []
    for i in range(npts):
        if i == 0:
            pts.append(tuple(A))
            continue
        if i == npts - 1:
            pts.append(tuple(B))
            continue
        nz = []
        for _ in range(3):
            r = rng_step_model(state, table_bytes)
            fm = flt((r & 0x7FFFFF) | 0x3F800000)
            v = f32(2.0 - fm) if (r & 0x80000000) else f32(fm - 2.0)
            nz.append(v)
        bx = f32(f32(f32(dx * f32(float(i))) * inv) + A[0])
        by = f32(f32(f32(dy * f32(float(i))) * inv) + A[1])
        bz = f32(f32(f32(dz * f32(float(i))) * inv) + A[2])
        bx = f32(bx + f32(nz[0] * nsl))
        by = f32(by + f32(nz[1] * nsl))
        bz = f32(bz + f32(nz[2] * nsl))
        pts.append((bx, by, bz))
    return pts


def blend_model(rec_v, buf_v, i):
    return f32(f32(rec_v[i] * 0.75) + f32(buf_v[i] * 0.25))


def uv_pairs_model(n):
    """每帧体 UV 装配模型：内点对 u=(float)edx×inv（edx=2k）、v=0/1；边界 4 对 (0,0.5)/(1,0.5)。"""
    inv = f32(1.0 / f32(float(2 * n - 2)))
    pairs = []
    for k in range(0, n):
        edx = 2 * k
        u = f32(float(edx) * inv)
        pairs.append((u, 0.0))
        pairs.append((u, 1.0))
    pairs[0] = (0.0, 0.5)
    pairs[1] = (0.0, 0.5)
    pairs[2 * n - 2] = (1.0, 0.5)
    pairs[2 * n - 1] = (1.0, 0.5)
    return pairs


def make_lightning_rec(rig, A, B, ASL, NS, TCS, dur, dirty):
    rec = rig.alloc(0x8C)
    rig.m.wf(rec + 0x00, A[0]); rig.m.wf(rec + 0x04, A[1]); rig.m.wf(rec + 0x08, A[2])
    rig.m.wf(rec + 0x0C, B[0]); rig.m.wf(rec + 0x10, B[1]); rig.m.wf(rec + 0x14, B[2])
    rig.m.wf(rec + 0x18, ASL)
    rig.m.w32(rec + 0x38, 0xFF804020)
    rig.m.wf(rec + 0x3C, NS)
    rig.m.wf(rec + 0x40, TCS)
    rig.m.wf(rec + 0x44, dur)
    rig.m.w32(rec + 0x48, dirty)
    # 点向量 {+0x4c count, +0x50 cap, +0x54 array} 清零（由引擎 resize 分配）
    rig.m.w32(rec + 0x4C, 0); rig.m.w32(rec + 0x50, 0); rig.m.w32(rec + 0x54, 0)
    for base in (0x58, 0x64, 0x70):
        rig.m.w32(rec + base, 0); rig.m.w32(rec + base + 4, 0); rig.m.w32(rec + base + 8, 0)
    rig.m.w32(rec + 0x7C, 0)
    return rec


def make_mgr(rig, recs, flags):
    mgr = rig.alloc(0x30)
    tab = rig.alloc(4 * len(recs))
    for i, r in enumerate(recs):
        rig.m.w32(tab + 4 * i, r)
    ft = rig.alloc(4 * len(flags))
    for i, fl in enumerate(flags):
        rig.m.w32(ft + 4 * i, fl)
    rig.m.w32(mgr + 4, len(recs))
    rig.m.w32(mgr + 8, tab)
    rig.m.w32(mgr + 0x28, ft)
    return mgr


# ---------- 检查驱动 ----------

class Checks:
    def __init__(self, lines):
        self.lines = lines
        self.ok = 0
        self.n = 0

    def chk(self, name, cond, detail=""):
        self.n += 1
        if cond:
            self.ok += 1
            self.line("  [PASS] %s %s" % (name, detail))
        else:
            self.line("  [FAIL] %s %s" % (name, detail))

    def line(self, s):
        self.lines.append(s)
        print(s)


def run_s(lines):
    """S：RNG 槽开局状态定谳（全新 Machine，只跑 CRT 初始化）。"""
    lines.append("## S 闪电专用 RNG 槽 0x6fbf16a0 开局状态（全新实例；只跑静态初始化）")
    c = Checks(lines)
    img = PeImage(GAME)
    table = img.data[img.va2off(RNG_TABLE): img.va2off(RNG_TABLE) + 256]

    m0 = UC.Machine(GAME)
    m0.mu.mem_map(0, 0x1000)
    try:
        pre = m0.r32(RNG_SLOT, 2)
    except Exception:
        pre = None
    c.chk("S.pre-init", pre in ([0, 0], None),
          "初始化前槽=%s（BSS 零态或未映射）" % (pre,))
    del m0

    rig = Rig(run_crt_init=True)
    post = rig.m.r32(RNG_SLOT, 2)
    c.chk("S.post-crt-init", post == [0, 0], "CRT 初始化（0x6f944720 全表）后槽={0x%08x, 0x%08x}" % tuple(post))
    want = rng_init_model(0)
    c.chk("S.init0-model", want == [0, 0], "init(0) 模型={0x%08x, 0x%08x}（种子站 0x6f019200 push 0）" % tuple(want))

    # T3 复用残留复现：从 E-0322 钉值 init(0x12345678) 步进 18 次 == 旧 T4 geo.rng-slot-value 门值
    st = [0x12345678, 0x7C746084]
    for _ in range(18):
        rng_step_model(st, table)
    c.chk("S.t3-contamination", st == [0xEE721ED6, 0x34708874],
          "{0x12345678,0x7c746084} 步进 18 次={0x%08x, 0x%08x}＝旧 T4 geo.rng-slot-value 门值（同台复用残留，非开局态）" % tuple(st))
    c.line("  S 合计 %d/%d" % (c.ok, c.n))
    lines.append("  S 合计 %d/%d" % (c.ok, c.n))
    return c.ok == c.n


def patch_fmod(rig, checks):
    """改写 FUN_6f771fe0 thunk：弹两参（st0=除数,st1=被除数）、压 python fmod 结果；site hook 记被除数/算结果。"""
    mu = rig.m.mu
    raw = rig.m.r(FUN_FMOD_THUNK, 6)
    checks.chk("S.fmod-thunk-bytes", raw == b"\xff\x25" + struct.pack("<I", 0x6F94E3F8),
               "thunk=jmp [0x6f94e3f8]（%s）" % raw.hex())
    pad = rig.m.r(FUN_FMOD_THUNK + 6, 8)
    checks.chk("S.fmod-thunk-pad", pad == b"\xcc" * 8, "thunk 后 int3 垫区可覆写（%s）" % pad.hex())
    slot = rig.alloc(8)
    rig.fmod_slot = slot
    state = {"dividend": None}

    def h_div(mm):
        ebp = mm.mu.reg_read(xr.UC_X86_REG_EBP)
        state["dividend"] = struct.unpack("<d", mm.r(ebp - 0x10, 8))[0]

    def h_call(mm):
        ebp = mm.mu.reg_read(xr.UC_X86_REG_EBP)
        divisor = struct.unpack("<d", mm.r(ebp - 0x10, 8))[0]
        res = math.fmod(state["dividend"], divisor)
        mm.w(slot, struct.pack("<d", res))

    rig.site(SITE_FMOD_DIVIDEND, h_div)
    rig.site(SITE_FMOD_CALL, h_call)
    patch = struct.pack("<BB", 0xDD, 0x05) + struct.pack("<I", slot) \
        + bytes([0xD9, 0xCA, 0xDD, 0xD8, 0xDD, 0xD8, 0xC3])
    rig.m.w(FUN_FMOD_THUNK, patch)


def run_f(rig, lines):
    """F：fmod 相位向量（dirty=0、点数 2 → 重生成/抖动支全跳，只有相位推进）。"""
    lines.append("## F 每帧体 fmod 相位（FUN_6f87b3b0 真字节；FUN_6f771fe0 thunk 补真语义）")
    c = Checks(lines)

    def phase_vec(tag, scale, dt, phase0, expect_desc):
        rec = make_lightning_rec(rig, (0.0, 0.0, 0.0), (1.0, 0.0, 0.0), 10.0, 0.5, scale, 0.0, 0)
        # 点向量预置 2 点（引擎 resize 复算会分配；此处直接预置 count/cap/array 稳态）
        arr = rig.alloc(24)
        rig.m.wf(arr, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0)
        rig.m.w32(rec + 0x4C, 2); rig.m.w32(rec + 0x50, 2); rig.m.w32(rec + 0x54, arr)
        rig.m.wf(rec + 0x7C, phase0)
        rig.call(FUN_PERFRAME, args=(bits(dt),), ecx=rec)
        got = rig.m.r32(rec + 0x7C)
        return got

    v = phase_vec("V1", 2.0, 0.3, 0.5, "")
    d = f32(f32(0.3) + f32(0.5))
    want = struct.unpack("<I", struct.pack("<f", math.fmod(d, 2.0)))[0]
    c.chk("F.v1-scale2", v == want, "scale=2.0 dt=0.3 phase0=0.5 → 0x%08x（模型 (double)(f32和) mod (double)scale→f32 = 0x%08x）" % (v, want))
    v = phase_vec("V1b", 2.0, 0.6, 1.7, "")
    d = f32(f32(0.6) + f32(1.7))
    want = struct.unpack("<I", struct.pack("<f", math.fmod(d, 2.0)))[0]
    c.chk("F.v1b-wrap", v == want, "wrap 向量 0x%08x（模型 0x%08x）" % (v, want))
    v = phase_vec("V2", 0.0, 0.5, 0.75, "")
    c.chk("F.v2-zero-clear", v == 0, "scale=0 → 清 0（ucomiss/la/test 0x44/jnp 相等支）")
    v = phase_vec("V3", float("nan"), 0.5, 0.25, "")
    c.chk("F.v3-nan-fmod", (v & 0x7F800000) == 0x7F800000 and (v & 0x7FFFFF) != 0,
          "scale=NaN → 走 fmod 支，结果 NaN 位型 0x%08x" % v)
    v = phase_vec("V4", 2.0, -0.5, 0.2, "")
    d = f32(f32(-0.5) + f32(0.2))
    want = struct.unpack("<I", struct.pack("<f", math.fmod(d, 2.0)))[0]
    c.chk("F.v4-neg-dt", v == want, "负 dt → fmod 保号 0x%08x（模型 0x%08x，无钳制）" % (v, want))
    c.line("  F 合计 %d/%d" % (c.ok, c.n))
    lines.append("  F 合计 %d/%d" % (c.ok, c.n))
    return c.ok == c.n


def run_u(rig, lines, table):
    """U：脏位重生成全链（非对角 A/B；UV/索引装配；抖动两帧；缓存命中支）。"""
    lines.append("## U 每帧体脏位重生成＋UV/索引装配＋0.75/0.25 抖动（真字节，非对角）")
    c = Checks(lines)
    A = (10.0, 20.0, 30.0)
    B = (110.0, 120.0, 30.0)
    ASL = 20.0
    NS = 0.5
    state = [0x12345678, 0x7C746084]
    rig.m.w32(RNG_SLOT, state[0]); rig.m.w32(RNG_SLOT + 4, state[1])
    rec = make_lightning_rec(rig, A, B, ASL, NS, 2.0, 3.0, 1)
    # 帧一：dirty=1
    rig.call(FUN_PERFRAME, args=(bits(0.1),), ecx=rec)
    # 模型：gen1（rec 点）→ UV 装配 → gen2（全局缓冲）→ blend
    s1 = list(state)
    pts1 = geo_points_model(A, B, ASL, NS, s1, table)
    s2 = list(s1)
    pts2 = geo_points_model(A, B, ASL, NS, s2, table)
    n = len(pts1)
    got_pts1 = []
    arr = rig.m.r32(rec + 0x54)
    for i in range(n):
        got_pts1.append(struct.unpack("<3f", rig.m.r(arr + 12 * i, 12)))
    want_pts1 = []
    for i in range(n):
        if i == 0:
            want_pts1.append(tuple(pts1[0]))
        else:
            want_pts1.append((blend_model(pts1[i], pts2[i], 0),
                              blend_model(pts1[i], pts2[i], 1),
                              blend_model(pts1[i], pts2[i], 2)))
    allp = all(bits(g[k]) == bits(w[k]) for g, w in zip(got_pts1, want_pts1) for k in range(3))
    c.chk("U.frame1-points", allp, "帧一 %d 点逐位一致（gen1 存储→blend gen2；点 0 不抖动）" % n)
    c.chk("U.frame1-count", rig.m.r32(rec + 0x4C) == n and rig.m.r32(rec + 0x50) == n,
          "点向量 count=cap=%d（resize 精确配额）" % n)
    c.chk("U.frame1-rng", rig.m.r32(RNG_SLOT) == s2[0] and rig.m.r32(RNG_SLOT + 4) == s2[1],
          "RNG 末态 {0x%08x, 0x%08x}（两代各 3×(n−2)=9 步）" % (rig.m.r32(RNG_SLOT), rig.m.r32(RNG_SLOT + 4)))
    # UV 对
    inv = f32(1.0 / f32(float(2 * n - 2)))
    want_pairs = uv_pairs_model(n)
    uv_arr = rig.m.r32(rec + 0x6C)
    got_pairs = [struct.unpack("<2f", rig.m.r(uv_arr + 8 * k, 8)) for k in range(2 * n)]
    okp = all(bits(g[0]) == bits(w[0]) and bits(g[1]) == bits(w[1]) for g, w in zip(got_pairs, want_pairs))
    c.chk("U.uv-pairs", okp, "%d UV 对逐位一致（内点 v=0.0/1.0 交替；首末列 4 对=(0或1, 0.5) 常量覆写）" % (2 * n))
    c.chk("U.uv-cache", rig.m.r32(rec + 0x64) == 2 * n and rig.m.r32(rec + 0x68) == 2 * n,
          "UV 向量 count=cap=2·n=%d（缓存字段 [+0x68]=cap）" % (2 * n))
    # 索引字：身份序 0..2n−1
    w_arr = rig.m.r32(rec + 0x78)
    got_w = list(struct.unpack("<%dH" % (2 * n), rig.m.r(w_arr, 4 * n)))
    c.chk("U.idx-words", got_w == list(range(2 * n)), "索引字=身份序 0..%d" % (2 * n - 1))
    # 向量 B（+0x58）：12B 元素 ×2n，零填充
    b_arr = rig.m.r32(rec + 0x60)
    got_b = rig.m.r(b_arr, 12 * 2 * n)
    c.chk("U.vecB-zero", got_b == b"\x00" * (12 * 2 * n) and rig.m.r32(rec + 0x58) == 2 * n and rig.m.r32(rec + 0x5C) == 2 * n,
          "向量 B（+0x58）= 2·n×12B 全零（resize 零填充，本帧体不写值）")
    c.chk("U.dirty-cleared", rig.m.r32(rec + 0x48) == 0, "帧尾脏位清 0")
    c.chk("U.buf-init", (rig.m.r32(BUF_FLAGS) & 1) == 1 and rig.m.r32(BUF_VEC + 4) == n,
          "全局缓冲惰初始化一次（[0x6fbf16b4]bit0=1，cap=%d）；FUN_6f77121f 调 %d 次" % (n, len(rig.regstatic_log)))
    c.chk("U.regstatic-once", len(rig.regstatic_log) == 1, "登记壳恰调 1 次（惰初始化门）")
    # 帧二：dirty=0（每帧无条件部分）
    rig.call(FUN_PERFRAME, args=(bits(0.1),), ecx=rec)
    s3 = list(s2)
    pts3 = geo_points_model(A, B, ASL, NS, s3, table)
    got_pts2 = []
    for i in range(n):
        got_pts2.append(struct.unpack("<3f", rig.m.r(arr + 12 * i, 12)))
    want_pts2 = []
    for i in range(n):
        prev = want_pts1[i]
        if i == 0:
            want_pts2.append(prev)
        else:
            want_pts2.append((blend_model(prev, pts3[i], 0), blend_model(prev, pts3[i], 1), blend_model(prev, pts3[i], 2)))
    allp2 = all(bits(g[k]) == bits(w[k]) for g, w in zip(got_pts2, want_pts2) for k in range(3))
    c.chk("U.frame2-points", allp2, "帧二（dirty=0）%d 点逐位一致（无重生成，仅 gen3+blend＝逐帧抖动）" % n)
    c.chk("U.frame2-rng", rig.m.r32(RNG_SLOT) == s3[0] and rig.m.r32(RNG_SLOT + 4) == s3[1],
          "RNG 末态 {0x%08x, 0x%08x}（仅一代 9 步）" % (rig.m.r32(RNG_SLOT), rig.m.r32(RNG_SLOT + 4)))
    # 帧三：dirty=1 且 n 不变 → UV 缓存命中（不重建 UV，点仍抖动）
    rig.m.w32(rec + 0x48, 1)
    rig.m.wf(uv_arr + 8 * 3, 7.0, 8.0)  # canary 写入 pairs[3]
    rig.call(FUN_PERFRAME, args=(bits(0.1),), ecx=rec)
    canary = struct.unpack("<2f", rig.m.r(uv_arr + 8 * 3, 8))
    c.chk("U.cache-hit-uv", canary == (7.0, 8.0), "缓存命中（2n==[+0x68]）→ UV 不重建（canary 保留）")
    s4 = list(s3)
    ptsR = geo_points_model(A, B, ASL, NS, s4, table)   # 脏帧先重生成 rec 点（缓存命中只跳 UV）
    pts4 = geo_points_model(A, B, ASL, NS, s4, table)   # 再生成全局缓冲
    got_pts3 = [struct.unpack("<3f", rig.m.r(arr + 12 * i, 12)) for i in range(n)]
    want_pts3 = []
    for i in range(n):
        want_pts3.append(ptsR[i] if i == 0 else
                         (blend_model(ptsR[i], pts4[i], 0), blend_model(ptsR[i], pts4[i], 1), blend_model(ptsR[i], pts4[i], 2)))
    allp3 = all(bits(g[k]) == bits(w[k]) for g, w in zip(got_pts3, want_pts3) for k in range(3))
    c.chk("U.cache-hit-points", allp3, "缓存命中帧 %d 点仍逐位抖动（gen4+blend）" % n)
    c.chk("U.cache-hit-dirty", rig.m.r32(rec + 0x48) == 0, "脏位清 0")
    # UV 点检查首点=纯 A（不抖动）
    c.chk("U.point0-anchored", bits(got_pts1[0][0]) == bits(A[0]) and bits(got_pts1[0][1]) == bits(A[1]) and bits(got_pts1[0][2]) == bits(A[2]),
          "点 0 = A 原值（blend 环 i=1..n−1）")
    c.line("  U 合计 %d/%d" % (c.ok, c.n))
    lines.append("  U 合计 %d/%d" % (c.ok, c.n))
    return c.ok == c.n


def run_m(lines):
    """M：管理器逐记录壳逆序遍历＋旗表跳过（FUN_6f87b3b0 记录桩）。"""
    lines.append("## M 管理器逐记录壳 FUN_6f87b640（真字节；FUN_6f87b3b0 记录桩）")
    c = Checks(lines)
    rig = Rig(run_crt_init=False)
    seen = []

    def _perframe_stub(mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        dt = mm.r32(ab)
        seen.append((ecx, dt))
        return 1, 0

    rig.hook(FUN_PERFRAME, _perframe_stub)  # argc=1（ret 4）
    r0, r1, r2 = rig.alloc(0x10), rig.alloc(0x10), rig.alloc(0x10)
    mgr = make_mgr(rig, [r0, r1, r2], [1, 0, 1])
    rig.call(FUN_SHELL, args=(bits(0.25),), ecx=mgr)
    c.chk("M.order", seen == [(r2, bits(0.25)), (r0, bits(0.25))],
          "处理序=[slot2, slot0]（esi 逆序 dec 遍历 count−1→0；slot1 旗=0 跳过）")
    c.chk("M.dt-value", all(d == bits(0.25) for _, d in seen), "dt 以值传参进每帧体（push 槽 movss 装载）")
    c.line("  M 合计 %d/%d" % (c.ok, c.n))
    lines.append("  M 合计 %d/%d" % (c.ok, c.n))
    return c.ok == c.n


def run_l(rig, lines):
    """L：光照回调三体＋Q5 差报方向。"""
    lines.append("## L 光照回调读数三体（真字节）＋Q5 差报方向定谳")
    c = Checks(lines)
    # --- light A：out=([light+0x398]×T)÷[light+0x39c]（字节流：soft_mul(edx=&+0x398,栈=&T)；软除除数=遗留 push &[+0x39c]） ---
    ggame = rig.alloc(0x40)
    gattr = rig.alloc(0x40)
    gT_bits = [bits(0.5)]
    rig.hook(STUB_GAME_GET, lambda mm, ab: (0, ggame))            # ecx=[0x6fbe4238]→game
    rig.hook(STUB_GRID_RESOLVE, lambda mm, ab: (1, gattr))        # (game, 2)→attr
    rig.hook(STUB_ATTR_READ, lambda mm, ab: mm.w32(mm.r32(ab), gT_bits[0]) or (1, 0))  # (attr,&out)→*out=T 位型

    def lightA(tag, a, b, T):
        light = rig.alloc(0x3A8)
        rig.m.wf(light + 0x398, a)
        rig.m.wf(light + 0x39C, b)
        out = rig.alloc(8)
        gT_bits[0] = bits(T)
        rig.call(FUN_LIGHT_A, args=(0,), ecx=light, edx=out)
        return struct.unpack("<f", rig.m.r(out, 4))[0]

    v = lightA("A1", 2.0, 3.0, 0.5)
    ieee = f32(f32(f32(2.0) * f32(0.5)) / f32(3.0))
    c.chk("L.A1", ulp_diff(v, ieee) <= 4, "a=+0x398=2 b=+0x39c=3 T=0.5 → 0x%08x（=（a×T)÷b；IEEE %r≈1/3，|Δ|≤4 ulp＝软除 LUT 谱 §S）" % (bits(v), ieee))
    v = lightA("A2", 7.0, 3.0, 0.5)
    ieee = f32(f32(f32(7.0) * f32(0.5)) / f32(3.0))
    c.chk("L.A2", ulp_diff(v, ieee) <= 4, "a=7 b=3 T=0.5 → 0x%08x（IEEE %r）" % (bits(v), ieee))
    v = lightA("A3", 2.0, 3.0, 0.0)
    c.chk("L.A3-t0", bits(v) == 0, "T=0 → 0x00000000")
    # --- light B：[light+0x19c]→FUN_6f3431c0→FUN_6f18ea90→FUN_6f18e700 取槽 edx=8 的 12B ---
    light = rig.alloc(0x3A8)
    inner = rig.alloc(0x40)
    tbl = rig.alloc(0x80)
    srec = rig.alloc(0x40)
    rig.m.w32(light + 0x19C, inner)
    rig.m.w32(inner + 0x34, inner + 0x80)      # [obj+0x34]（FUN_6f3431c0 读；edx=8 由它设）
    rig.m.w32(inner + 0x80 + 0x10, tbl)        # [inner+0x10]=槽表（FUN_6f18e700 读）
    rig.m.w32(tbl + 4 * 8, srec)               # 槽 edx=8（被 push 的 3 不参与选址）
    rig.m.w32(srec + 0x0D, 0)                  # bit4=0 → 不走刷新回调
    rig.m.wf(srec + 0x1C, 1.5, -2.25, 3.75)
    out = rig.alloc(8)
    rig.call(FUN_LIGHT_B, args=(0,), ecx=light, edx=out)
    got = struct.unpack("<3f", rig.m.r(out, 12))
    c.chk("L.B", bits(got[0]) == bits(1.5) and bits(got[1]) == bits(-2.25) and bits(got[2]) == bits(3.75),
          "槽 edx=8 [srec+0x1c] 12B 快照透传（真字节三体直跑）")
    # --- light C：[light+0x18c] 12B 直拷 ---
    rig.m.wf(light + 0x18C, 9.0, 8.0, 7.0)
    out = rig.alloc(8)
    rig.call(FUN_LIGHT_C, args=(0,), ecx=light, edx=out)
    got = struct.unpack("<3f", rig.m.r(out, 12))
    c.chk("L.C", bits(got[0]) == bits(9.0) and bits(got[1]) == bits(8.0) and bits(got[2]) == bits(7.0),
          "[+0x18c] 12B 直拷")
    # --- Q5：FUN_6f0528b0 微向量（dst=*edx−*栈参） ---
    outc = rig.alloc(8)
    pa = rig.alloc(8); rig.m.wf(pa, 2.5)
    pb = rig.alloc(8); rig.m.wf(pb, 1.0)
    rig.call(FUN_SOFT_SUB, args=(pb,), ecx=outc, edx=pa)
    got = struct.unpack("<f", rig.m.r(outc, 4))[0]
    c.chk("Q5.softsub", bits(got) == 0x3FC00000, "soft_sub(edx=&2.5, 栈=&1.0) → 0x3fc00000＝*edx−*栈参（1.5）")
    # --- Q5：FUN_6f03afb0 端到端（域解析/值求值/差报接收全桩；v 以指针传入＝JASS 浮点按引用） ---
    dom = rig.alloc(0x100)
    rig.m.wf(dom + 0x78, 0.0)     # 基加项
    rig.m.wf(dom + 0x7C, 1.0)     # 乘项
    rig.m.wf(dom + 0x80, -1.0e30)  # 下限
    rig.m.wf(dom + 0x84, 1.0e30)   # 上限
    attr = rig.alloc(0x20)
    rig.m.w32(attr + 8, attr)      # FUN_6f037350 桩的 ecx/edx 占位
    rig.m.w32(attr + 0xC, attr)
    vcell = rig.alloc(8)
    cap = {}

    def _dom(mm, ab):
        return 0, dom

    def _eval(mm, ab):
        p = mm.r32(ab)
        mm.w32(p, gcur_bits[0])
        return 1, p

    def _recv(mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        cap["ecx"] = ecx
        cap["diffp"] = mm.r32(ab)
        cap["diff"] = struct.unpack("<f", mm.r(mm.r32(ab), 4))[0]
        return 1, 0

    rig.hook(STUB_DOMAIN_RESOLVE, _dom)
    rig.hook(STUB_VAL_EVAL, _eval)
    rig.hook(STUB_DIFF_RECV, _recv)
    gcur_bits = [bits(1.0)]
    rig.m.wf(vcell, 2.5)
    rig.call(FUN_ATTR_WRITE, args=(vcell,), ecx=attr)
    c.chk("Q5.diff-1to2.5", bits(cap["diff"]) == 0x3FC00000 and cap["ecx"] == dom,
          "cur=1.0 v=2.5 → 差报 0x%08x＝v−cur＝新−旧（A1 行 1 同值；接收方 ecx=域）" % bits(cap["diff"]))
    gcur_bits[0] = bits(0.05)
    rig.call(FUN_ATTR_WRITE, args=(vcell,), ecx=attr)
    c.chk("Q5.diff-.05to2.5", bits(cap["diff"]) == 0x401CCCCC,
          "cur=0.05 v=2.5 → 0x%08x（A1 行 7 同值 2.45）" % bits(cap["diff"]))
    c.line("  L 合计 %d/%d" % (c.ok, c.n))
    lines.append("  L 合计 %d/%d" % (c.ok, c.n))
    return c.ok == c.n


def main():
    lines = []
    lines.append("# E-0313 增补（FXENV-EV3）真字节执行台摘要（闪电每帧体·RNG 开局·光照读数·差报方向）")
    lines.append("# Game.dll sha256=%s" % EXPECTED_GAME_SHA256)
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    assert sha == EXPECTED_GAME_SHA256, sha
    try:
        sys.stdout.write("")
    except Exception:
        pass

    img = PeImage(GAME)
    table = img.data[img.va2off(RNG_TABLE): img.va2off(RNG_TABLE) + 256]

    total_ok = 0
    total_n = 0

    # S：独立实例
    s_ok = run_s(lines)

    # 主台
    rig = Rig(run_crt_init=True)

    # patch fmod（thunk 字节校验两查，单独小节）
    lines.append("")
    lines.append("## S2 FUN_6f771fe0 fmod thunk 补真语义（弹两参压一参；site hook 记被除数/算除数）")
    pc = Checks(lines)
    patch_fmod(rig, pc)

    f_ok = run_f(rig, lines)
    u_ok = run_u(rig, lines, table)
    l_ok = run_l(rig, lines)
    m_ok = run_m(lines)

    # 汇总（S/S2/F/U/L/M 各自带合计）
    body = "\n".join(lines)
    checks = body.count("[PASS]") + body.count("[FAIL]")
    passes = body.count("[PASS]")
    lines.append("")
    lines.append("checks: %d / %d" % (passes, checks))
    out = "\n".join(lines) + "\n"

    if "--write" in sys.argv:
        if "[FAIL]" in out:
            print("存在 FAIL，拒写摘要")
            print(out)
            return 1
        open(SUMMARY_OUT, "wb").write(out.encode("utf-8"))
        h = hashlib.sha256(out.encode("utf-8")).hexdigest()
        print("--write 完成：%d B，sha256 %s" % (len(out.encode("utf-8")), h))
        print("checks: %d / %d" % (passes, checks))
        return 0
    print(out)
    return 0 if "[FAIL]" not in out else 1


if __name__ == "__main__":
    sys.exit(main())
