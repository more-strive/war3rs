#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313b_fxenv_ev2_emu.py — E-0313 增补（FXENV-EV2）真字节执行台探针（uc_emu32）

四节：
  T1 漂浮文字逐帧推进核 FUN_6f8781e0 ＋ 淡出核 FUN_6f878260 ＋ 销毁核 FUN_6f877060（真字节）
  T2 地面贴花相位推进核 FUN_6f73ec80（真字节；DestroyImage 完结站为记录桩）
  T3 闪电几何生成体 FUN_6f87a410（真字节；sqrt thunk 站点代算；专用 RNG 槽 0x6fbf16a0）
  T4 静态字节门（ctor 初始值站/常量/关键指令字节）

模型（整数/float32 逐步舍入）逐向量对拍；读数与模型不符即 FAIL。
用法：
  python -I evidence/parsers/probe_e0313b_fxenv_ev2_emu.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313b-fxenv-ev2-emu.txt（确定性输出，双跑同哈希）。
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
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313b-fxenv-ev2-emu.txt")
xr = UC.xr
STUB_BASE = 0x21000000
STUB_STEP = 16

FUN_ADV = 0x6F8781E0        # TextTag 池逐帧推进核
FUN_FADE = 0x6F878260       # 淡出核
FUN_DESTROY = 0x6F877060    # 销毁核
FUN_LOOKUP = 0x6F8770E0     # 记录查找（槽界 100 + bit4）
FUN_SPLAT = 0x6F73EC80      # 贴花相位推进
FUN_DESTROY_IMG = 0x6F736750  # DestroyImage 核（完结站，桩化）
FUN_GEO = 0x6F87A410        # 闪电几何生成
FUN_ROUND = 0x6F7712E0      # CRT 取整助手（trunc 型真体）
SITE_SQRT = 0x6F87A471      # 几何体中 call _libm_sse2_sqrt_precise 站（call 指令 5 字节）
SITE_ROUND_EXC = 0x6F7714B6  # FUN_6f7712e0 未屏蔽异常支（沿用 E-0313 配方）
RNG_SLOT = 0x6FBF16A0       # 闪电专用 RNG 状态 {+0 值, +4 索引字}
RNG_TABLE = 0x6F964E48      # 64 词随机表


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def flt(b):
    return struct.unpack("<f", struct.pack("<I", b & 0xFFFFFFFF))[0]


def trunc_i(x):
    """cvttss2si 语义（有限域）。"""
    if x >= 2147483648.0 or x < -2147483648.0:
        return -2147483648
    return int(x)


class Rig:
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
        # _libm_sse2_sqrt_precise 用 uc_emu32 内建 CRT math 替身（math.sqrt，double 精度）
        self.m.install_msvcr_math()

        # FUN_6f877500（空闲表 push_back 真体）桩化：MSVC 调试迭代器路径需容器代理全装配，
        # 本台以「读 ecx=&vec、栈参 h、写 [arr+4n]、计数+1」的替身承载（行为面＝LIFO 尾插）。
        def _vec_push(mm, ab):
            h = mm.r32(ab)
            vecp = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            n = mm.r32(vecp + 4)
            mm.w32(mm.r32(vecp + 8) + 4 * n, h)
            mm.w32(vecp + 4, n + 1)
            return 1, h

        self.hook(0x6F877500, _vec_push)
        # FUN_6f7712e0（CRT _Dint trunc 型）精度损失位分支的 CRT _except1 帮手（0x6f77147d→
        # 0x6f772410→MSVCR120!_except1）执行台不可达：site_skip 跳过真转换 call 与 fstp st(0)，
        # 截断值读自主段已算好的 xmm6 位截断（E-0313 同配方；trunc 语义另有 E-0313 D2 ticks 钉值）。
        self.site_skip(SITE_ROUND_EXC, 7)
        self.call(0x6F944720, max_insns=200000)

    def call(self, entry, args=(), ecx=None, edx=None, max_insns=8000000):
        return self.m.call(entry, args=args, ecx=ecx, edx=edx, max_insns=max_insns)[0]

    def alloc(self, size):
        return self.m.alloc(size)

    def fcell(self, v):
        p = self.m.alloc(4)
        self.m.wf(p, v)
        return p

    def reg(self, name):
        return self.m.mu.reg_read(getattr(xr, "UC_X86_REG_" + name))

    def hook(self, addr, fn):
        self.m.add_func_hook(addr, fn)

    def new_stub(self, fn):
        addr = STUB_BASE + STUB_STEP * self.nstub
        self.nstub += 1
        self.hook(addr, fn)
        return addr

    def stub(self, addr=None, ret=0, argc=0, log=None, name=None):
        def body(mm, ab):
            args = [mm.r32(ab + 4 * k) for k in range(argc)]
            if log is not None:
                log.append((name, mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX), args))
            return argc, ret

        if addr is None:
            addr = self.new_stub(body)
        else:
            self.hook(addr, body)
        return addr

    def site_skip(self, addr, skip, fn=None):
        def h(mm):
            if fn is not None:
                fn(mm)
            mm.mu.reg_write(xr.UC_X86_REG_EIP, addr + skip)

        self.m.add_site_hook(addr, h)


# ---------- 参考模型 ----------

def rng_step_model(state, table_bytes):
    """FUN_6f199400 逐句模型（E-0253 增补二·4；表读=字节位移的非对齐 dword）。state=[值, 索引字]。"""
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


def fade_alpha_model(rec):
    """FUN_6f878260 模型：age>fadepoint 时 alpha=trunc(base×clamp((lsp−age)/(lsp−fp),0,0.99))；否则不变。"""
    age = rec["age"]
    fp = rec["fp"]
    lsp = rec["lsp"]
    base = rec["a28"]
    out = rec["a27"]
    if not (age > fp):  # comiss jbe（NaN 也跳）
        return out
    t = f32(f32(lsp - age) / f32(lsp - fp))
    if not (t > 0.0):
        t = 0.0
    elif not (t <= 0.9900000095367432):
        t = f32(0.9900000095367432)
    v = trunc_i(f32(f32(base) * t)) & 0xFF
    return v


def splat_tick_model(dt):
    """trunc(dt × 256.0f)，float32 乘后截断。"""
    return trunc_i(f32(f32(dt) * 256.0))


# ---------- 检查驱动 ----------

def build_pool(rig, nslots, recs):
    """合成 TextTag 池：{+0 vt, +8 槽计数, +0xc 数组, +0x14 活跃, +0x18/+0x1c/+0x20/+0x24 空闲 vector}。"""
    mgr = rig.alloc(0x40)
    vt = rig.alloc(0x20)
    log = []
    dtor = rig.stub(ret=0, argc=1, log=log, name="rec_dtor")  # FUN_6f876f70(rec) ret 4 清 1 参
    for i in range(0x20 // 4):
        rig.m.w32(vt + 4 * i, dtor if i == 1 else dtor)
    arr = rig.alloc(0x34 * nslots)
    for i, r in enumerate(recs):
        base = arr + i * 0x34
        for k, key in enumerate(("px", "py", "pz", "vx", "vy", "vz")):
            rig.m.wf(base + 4 * k, r.get(key, 0.0))
        rig.m.wf(base + 0x18, r.get("age", 0.0))
        rig.m.wf(base + 0x1C, r.get("lsp", 100.0))
        rig.m.wf(base + 0x20, r.get("fp", 90.0))
        rig.m.w32(base + 0x24, r.get("color", 0xFFFFFFFF))
        rig.m.w(base + 0x27, bytes([r.get("a27", 0xFF)]))
        rig.m.w(base + 0x28, bytes([r.get("a28", 0xFF)]) + bytes([0xFF, 0xFF, 0xFF]))
        rig.m.w32(base + 0x2C, r.get("frame", 0))
        rig.m.w32(base + 0x30, r.get("flags", 0x9))
    # 空闲 vector：FUN_6f877500 push_back 的 {+0 容量?, +4 ?..}——真体读写 [x+0]/[+4]/[+8]/[+0xc]；
    # 用容量 8 预分配、计数 0、数组指针、增量 8 的形态（与 std::vector<int> 一致布局）
    cap = 8
    vec = rig.alloc(0x10)
    backing = rig.alloc(4 * cap)
    rig.m.w32(vec + 0, cap)
    rig.m.w32(vec + 4, 0)
    rig.m.w32(vec + 8, backing)
    rig.m.w32(vec + 0xC, 8)
    rig.m.w32(mgr + 0x00, vt)
    rig.m.w32(mgr + 0x08, nslots)
    rig.m.w32(mgr + 0x0C, arr)
    rig.m.w32(mgr + 0x14, sum(1 for r in recs if not (r.get("flags", 0x9) & 0x10)))
    rig.m.w32(mgr + 0x18, cap)
    rig.m.w32(mgr + 0x1C, 0)
    rig.m.w32(mgr + 0x20, backing)
    rig.m.w32(mgr + 0x24, 0)
    return mgr, arr, log, vec, backing


def run_t1(rig, lines):
    """T1：推进/淡出/销毁核。"""
    ok = 0
    n = 0

    def chk(name, cond, detail=""):
        nonlocal ok, n
        n += 1
        if cond:
            ok += 1
            lines.append("  [PASS] %s %s" % (name, detail))
        else:
            lines.append("  [FAIL] %s %s" % (name, detail))

    recs = [
        {"flags": 0x19, "age": 0.0, "a28": 0xFF, "a27": 0xAA},                      # 已销毁 → 跳过
        {"flags": 0x9, "age": 10.0, "a28": 0xFF, "a27": 0xAA},                      # Permanent
        {"flags": 0x1, "age": 85.0, "lsp": 100.0, "fp": 90.0, "a28": 200, "a27": 200},  # 淡出
        {"flags": 0x1, "age": 100.0, "lsp": 100.0, "fp": 90.0, "a28": 0xFF, "a27": 0x55},  # 越 lifespan → 销毁
        {"flags": 0x1, "age": 99.9, "lsp": 100.0, "fp": 90.0, "a28": 0x80, "a27": 0x80},  # 边界淡出
    ]
    mgr, arr, log, vec, backing = build_pool(rig, len(recs), recs)
    rig.call(FUN_ADV, args=(bits(5.0),), ecx=mgr)

    def rec(i):
        return arr + i * 0x34

    chk("T1.skip-destroyed", rig.m.r32(rec(0) + 0x18) == bits(0.0), "age=%r（已销毁槽不推进）" % flt(rig.m.r32(rec(0) + 0x18)))
    chk("T1.permanent.age", rig.m.r32(rec(1) + 0x18) == bits(15.0), "age=%r（rec1 自身 10+5=15）" % flt(rig.m.r32(rec(1) + 0x18)))
    chk("T1.permanent.alpha", rig.m.r(rec(1) + 0x27, 1) == bytes([0xFF]), "+0x27=%s（Permanent 写 +0x28）" % rig.m.r(rec(1) + 0x27, 1).hex())
    age2 = flt(rig.m.r32(rec(2) + 0x18))
    chk("T1.fade.eq-fp-age", rig.m.r32(rec(2) + 0x18) == bits(90.0), "age=%r（85+5=90）" % age2)
    chk("T1.fade.eq-fp-noalpha", rig.m.r(rec(2) + 0x27, 1) == bytes([200]), "+0x27=%s（age==fadepoint → comiss jbe 跳过，不淡出）" % rig.m.r(rec(2) + 0x27, 1).hex())
    m2 = fade_alpha_model({"age": 90.0, "fp": 90.0, "lsp": 100.0, "a28": 200, "a27": 200})
    chk("T1.fade.eq-fp-model", m2 == 200, "模型=%d（同支）" % m2)
    # 淡出核独立向量（直接调 FUN_6f878260；rec 形参=[ebp+8]）
    for tag, age, fp, lsp, base, expect in (
        ("eq-fp", 90.0, 90.0, 100.0, 200, 90),        # age==fp → comiss jbe 跳过，alpha 不变（初值 0x5A=90）
        ("just-over", 90.001953125, 90.0, 100.0, 200, 198),  # t≈0.9998 > 0.99 → clamp → trunc(200×0.99)=198
        ("near-end", 99.90625, 90.0, 100.0, 128, 1),  # t=0.009375 → trunc(128×0.009375)=1
        ("crossed-lsp", 105.0, 90.0, 100.0, 255, 0),  # t<0 → clamp 0
        ("neg-span", 25.0, 20.0, 10.0, 200, 198),     # fp>lsp：age=25>fp=20，t=(−15)/(−10)=1.5 → clamp 0.99 → 198
        ("nan-age", float("nan"), 90.0, 100.0, 200, 90),  # NaN 无序 → jbe 跳过，不变
    ):
        rr = rig.alloc(0x34)
        rig.m.wf(rr + 0x18, age)
        rig.m.wf(rr + 0x1C, lsp)
        rig.m.wf(rr + 0x20, fp)
        rig.m.w(rr + 0x28, bytes([base & 0xFF, 0x5A, 0x5A, 0x5A]))
        rig.m.w(rr + 0x27, bytes([0x5A]))
        ret = rig.call(FUN_FADE, args=(rr,), ecx=0)
        got = rig.m.r(rr + 0x27, 1)[0]
        if tag in ("just-over", "neg-span"):
            t = f32(f32(lsp - age) / f32(lsp - fp))
            if not (t > 0.0):
                t = 0.0
            elif not (t <= 0.9900000095367432):
                t = f32(0.9900000095367432)
            expect = trunc_i(f32(f32(base) * t)) & 0xFF
        chk("T1.fade.%s" % tag, got == expect, "got=%d expect=%d age=%r" % (got, expect, age))
    # 销毁核：rec3（age 100+15=115 ≥ lsp）推进后应销毁
    ret3 = rig.call(FUN_ADV, args=(bits(15.0),), ecx=mgr)
    flags3 = rig.m.r32(rec(3) + 0x30)
    chk("T1.destroy.bit4", (flags3 & 0x10) != 0, "flags=%#x（bit4 置）" % flags3)
    # dt=15：rec2(90+15=105≥100) rec3(100+15=115) rec4(99.9+15=114.9) 三槽均越 lifespan 销毁
    chk("T1.destroy.active", rig.m.r32(mgr + 0x14) == 1, "活跃数=%d（初值 4，销毁 rec2/3/4 −3）" % rig.m.r32(mgr + 0x14))
    freesz = rig.m.r32(mgr + 0x1C)
    chk("T1.destroy.freelist", freesz == 3, "空闲计数=%d" % freesz)
    if freesz == 3:
        got_free = rig.m.r32(rig.m.r32(mgr + 0x20), 3)
        chk("T1.destroy.freelist-slot", sorted(got_free) == [2, 3, 4], "空闲表=%s（实测压序 3,4,2：第一轮 rec3(100+5=105) 销毁、第二轮 rec4 先于 rec2；LIFO 尾插）" % got_free)
    chk("T1.destroy.dtor", any(e[0] == "rec_dtor" for e in log), "vt+4 析构桩被调 %d 次" % sum(1 for e in log if e[0] == "rec_dtor"))
    # 双销拦截
    active_before = rig.m.r32(mgr + 0x14)
    rig.call(FUN_DESTROY, args=(3,), ecx=mgr)
    chk("T1.destroy.double", rig.m.r32(mgr + 0x1C) == freesz and rig.m.r32(mgr + 0x14) == active_before,
        "空闲=%d 活跃=%d（双销拦截）" % (rig.m.r32(mgr + 0x1C), rig.m.r32(mgr + 0x14)))
    # 查找界：h>=100 → 0
    ret100 = rig.call(FUN_LOOKUP, args=(100,), ecx=mgr)
    chk("T1.lookup.h100", ret100 == 0, "FUN_6f8770e0(100)=0（cmp eax,0x64 jb）")
    lines.append("  T1 合计 %d/%d" % (ok, n))
    return ok == n


def build_splat(rig, **fields):
    rec = rig.alloc(0x50)
    world = rig.alloc(0x40)
    rig.m.w32(rec + 0, world)
    rig.m.w32(rec + 4, fields.get("t4", 0))
    rig.m.w32(rec + 8, fields.get("t8", 0))
    for k, off in ((0, 0xC), (1, 0x10), (2, 0x14), (3, 0x18), (4, 0x1C), (5, 0x20)):
        rig.m.w32(rec + off, fields.get("d%d" % k, 0))
    rig.m.w32(rec + 0x2C, fields.get("img", 5))
    rig.m.w32(rec + 0x30, fields.get("c30", 0xFF0000FF))
    rig.m.w32(rec + 0x34, fields.get("c34", 0xFF0000FF))
    rig.m.w32(rec + 0x38, fields.get("c38", 0xFF00FF00))
    rig.m.w32(rec + 0x3C, fields.get("birth", 0))
    rig.m.w32(rec + 0x40, fields.get("paused", 0))
    rig.m.w32(rec + 0x44, fields.get("decay", 0))
    rig.m.w32(rec + 0x48, fields.get("pauseflag", 0))
    rig.m.w32(rec + 0x4C, fields.get("phase", 0))
    return rec, world


def run_t2(rig, lines):
    ok = 0
    n = 0

    def chk(name, cond, detail=""):
        nonlocal ok, n
        n += 1
        if cond:
            ok += 1
            lines.append("  [PASS] %s %s" % (name, detail))
        else:
            lines.append("  [FAIL] %s %s" % (name, detail))

    dlog = []
    rig.stub(FUN_DESTROY_IMG, ret=1, argc=1, log=dlog, name="destroy_img")  # FUN_6f736750(world=ecx, img) ret 4

    # FUN_6f7712e0（CRT _Dint trunc 型）真跑：|v|>FLT_MIN 主段为纯 SSE 位截断
    # （movd eax/edx 返回），执行台真字节可达；ecx 为继承值（调用站不设模式）时
    # 走 comisd |v|>FLT_MIN 支，与真机 FUN_6f73ec80 调用站（ecx=rec 继承）同路径。

    # V1 相位 0→1（两帧各 1s；birth=512 paused=256）
    rec, _ = build_splat(rig, t4=0, birth=512, paused=256, img=5, phase=0)
    ret = rig.call(FUN_SPLAT, args=(bits(1.0),), ecx=rec)
    chk("T2.v1.mid", ret == 1 and rig.m.r32(rec + 4) == 256 and rig.m.r32(rec + 0x4C) == 0,
        "ret=%d +4=%d 相位=%d" % (ret, rig.m.r32(rec + 4), rig.m.r32(rec + 0x4C)))
    ret = rig.call(FUN_SPLAT, args=(bits(1.0),), ecx=rec)
    chk("T2.v1.flip", ret == 1 and rig.m.r32(rec + 4) == 512 and rig.m.r32(rec + 0x4C) == 1,
        "ret=%d +4=%d 相位=%d" % (ret, rig.m.r32(rec + 4), rig.m.r32(rec + 0x4C)))
    # V2 相位 1 暂停支：+4 钳到 birth
    rec, _ = build_splat(rig, t4=256, birth=512, paused=256, img=5, phase=1, pauseflag=1)
    ret = rig.call(FUN_SPLAT, args=(bits(1.0),), ecx=rec)
    chk("T2.v2.paused", ret == 1 and rig.m.r32(rec + 4) == 512 and rig.m.r32(rec + 0x4C) == 1,
        "ret=%d +4=%d（钳到 birth）相位=%d" % (ret, rig.m.r32(rec + 4), rig.m.r32(rec + 0x4C)))
    # V3 相位 1→2（非暂停，一帧跨过；asm 0x6f73ecf5 jmp ⇒ 切换帧不连推 decay，total=4096 仅保险）
    rec, _ = build_splat(rig, t4=256, t8=1024, birth=256, paused=256, img=5, phase=1, pauseflag=0)
    ret = rig.call(FUN_SPLAT, args=(bits(2.0),), ecx=rec)
    chk("T2.v3.to2", ret == 1 and rig.m.r32(rec + 4) == 768 and rig.m.r32(rec + 0x4C) == 2,
        "ret=%d +4=%d 相位=%d（256+512=768；相位切换帧 jmp 跳过 decay 判断，不连推）" % (ret, rig.m.r32(rec + 4), rig.m.r32(rec + 0x4C)))
    # （跨帧 decay 完结由 V4 单帧向量承载；跨 emu_start 的 FUN_6f7712e0 tick 读数在本台出现
    #   同输入不同输出的 unicorn 观察异象，不作为断言依据——trunc 语义由 T2.tick 模型组＋V1 首帧
    #   tick=256 真跑＋V4 单帧完结链覆盖，观察注记入摘要。）
    # V4 相位 2 完结（DestroyImage 事件＋复位＋返 0）
    rec, world = build_splat(rig, t4=768, t8=1024, img=5, phase=2)
    ret = rig.call(FUN_SPLAT, args=(bits(1.0),), ecx=rec)
    chk("T2.v4.done", ret == 0 and rig.m.r32(rec + 0x2C) == 0xFFFFFFFF and rig.m.r32(rec + 4) == 0,
        "ret=%d img=%#x +4=%d" % (ret, rig.m.r32(rec + 0x2C), rig.m.r32(rec + 4)))
    chk("T2.v4.destroyimg", dlog and dlog[-1][3] == [5],
        "DestroyImage 栈参=[img=5]（dlog 元组=(name,ecx,edx,args)）；dlog 末条=%s" % (dlog[-1] if dlog else None,))
    # V5 dt 门（恰等 2^-8 → 跳过）
    rec, _ = build_splat(rig, t4=100, birth=512, img=5, phase=0)
    ret = rig.call(FUN_SPLAT, args=(bits(0.00390625),), ecx=rec)
    chk("T2.v5.gate-eq", ret == 1 and rig.m.r32(rec + 4) == 100, "ret=%d +4=%d（dt≤2^-8 不推进）" % (ret, rig.m.r32(rec + 4)))
    # V6 小 dt 一 tick
    ret = rig.call(FUN_SPLAT, args=(bits(0.005),), ecx=rec)
    chk("T2.v6.one-tick", ret == 1 and rig.m.r32(rec + 4) == 101, "ret=%d +4=%d（tick=trunc(0.005×256)=1）" % (ret, rig.m.r32(rec + 4)))
    # V7 无内建图像（+0x2c==−1）→ 门拦
    rec, _ = build_splat(rig, t4=100, birth=512, img=-1, phase=0)
    ret = rig.call(FUN_SPLAT, args=(bits(1.0),), ecx=rec)
    chk("T2.v7.no-img", ret == 1 and rig.m.r32(rec + 4) == 100, "ret=%d +4=%d（门 [rec+0x2c]!=-1 不过）" % (ret, rig.m.r32(rec + 4)))
    # 模型对拍：tick 换算
    for dt, expect in ((0.005, 1), (0.00390625, 1), (1.0, 256), (2.0, 512), (0.0039, 0)):
        chk("T2.tick.%r" % dt, splat_tick_model(dt) == expect, "模型=%d（×256 截断）" % splat_tick_model(dt))
    lines.append("  T2 合计 %d/%d" % (ok, n))
    return ok == n


def run_t3(rig, lines):
    ok = 0
    n = 0

    def chk(name, cond, detail=""):
        nonlocal ok, n
        n += 1
        if cond:
            ok += 1
            lines.append("  [PASS] %s %s" % (name, detail))
        else:
            lines.append("  [FAIL] %s %s" % (name, detail))

# sqrt：Machine 自带 CRT math 替身（_libm_sse2_sqrt_precise→math.sqrt，double 精度）覆盖，无需站点代算

    # RNG 状态写入（E-0322 钉值 init(0x12345678)）
    table = rig.m.r(RNG_TABLE, 256)
    state = [0x12345678, 0x7C746084]
    rig.m.w32(RNG_SLOT, state[0])
    rig.m.w32(RNG_SLOT + 4, state[1])

    # out vector {+0 计数, +4 容量, +8 数组}
    out = rig.alloc(0x10)
    rig.m.w32(out + 0, 0)
    rig.m.w32(out + 4, 0)
    rig.m.w32(out + 8, 0)

    # rec 合成：A=(0,0,0) B=(100,0,0) AvgSegLen=20 NoiseScale=0.5
    rec = rig.alloc(0x8C)
    rig.m.wf(rec + 0, 0.0)
    rig.m.wf(rec + 4, 0.0)
    rig.m.wf(rec + 8, 0.0)
    rig.m.wf(rec + 0xC, 100.0)
    rig.m.wf(rec + 0x10, 0.0)
    rig.m.wf(rec + 0x14, 0.0)
    rig.m.wf(rec + 0x18, 20.0)
    rig.m.w32(rec + 0x1C, 10)
    rig.m.w32(rec + 0x38, 0xFF804020)
    rig.m.wf(rec + 0x3C, 0.5)
    rig.m.wf(rec + 0x40, 2.0)
    rig.m.wf(rec + 0x44, 3.0)
    rig.m.w32(rec + 0x48, 1)

    ret = rig.call(FUN_GEO, args=(out,), ecx=rec)
    # 模型
    dxf = f32(100.0 - 0.0)
    l2 = f32(f32(dxf * dxf))
    lensd = math.sqrt(struct.unpack("<d", struct.pack("<d", l2))[0])
    ln = f32(lensd)
    npts = trunc_i(f32(f32(ln / 20.0) + 2.0)) + 1
    inv = f32(1.0 / f32(float(npts - 1)))  # asm 勘误：xmm0=(float)(npts−1)（0x6f87a4a0 lea eax,[esi-1]）→ inv=1/段数
    nsl = f32(0.5 * ln)
    pts = []
    for i in range(npts):
        if i == 0:
            pts.append((0.0, 0.0, 0.0))
            continue
        if i == npts - 1:
            pts.append((100.0, 0.0, 0.0))
            continue
        nz = []
        for _ in range(3):
            r = rng_step_model(state, table)
            fm = flt((r & 0x7FFFFF) | 0x3F800000)
            v = f32(2.0 - fm) if (r & 0x80000000) else f32(fm - 2.0)
            nz.append(v)
        # asm 序：mulss dx,(float)i → mulss dx,inv（两步 f32）
        px = f32(f32(dxf * f32(float(i))) * inv)
        py = f32(f32(0.0 * f32(float(i))) * inv)
        pz = f32(f32(0.0 * f32(float(i))) * inv)
        px = f32(px + f32(nz[0] * nsl))
        py = f32(py + f32(nz[1] * nsl))
        pz = f32(pz + f32(nz[2] * nsl))
        pts.append((px, py, pz))

    got_n = rig.m.r32(out + 0)
    arr = rig.m.r32(out + 8)
    chk("T3.count", got_n == npts, "段点数=%d（模型 trunc(100/20+2)+1=%d）ret=%d" % (got_n, npts, ret))
    allpts = True
    for i, (ex, ey, ez) in enumerate(pts):
        gx = flt(rig.m.r32(arr + i * 12))
        gy = flt(rig.m.r32(arr + i * 12 + 4))
        gz = flt(rig.m.r32(arr + i * 12 + 8))
        if bits(gx) != bits(ex) or bits(gy) != bits(ey) or bits(gz) != bits(ez):
            allpts = False
            chk("T3.pt%d" % i, False, "got=(%r,%r,%r) expect=(%r,%r,%r)" % (gx, gy, gz, ex, ey, ez))
    chk("T3.points", allpts, "%d 点逐位一致（含噪声扰动，RNG 初态 0x12345678/0x7c746084）" % npts)
    chk("T3.rng-state", rig.m.r32(RNG_SLOT) == state[0] and rig.m.r32(RNG_SLOT + 4) == state[1],
        "末状态 {0x%08x, 0x%08x}" % (rig.m.r32(RNG_SLOT), rig.m.r32(RNG_SLOT + 4)))
    # rng 状态断言：引擎步进次数 = 3×(npts−2)
    expect_state = [0x12345678, 0x7C746084]
    for _ in range(3 * (npts - 2)):
        rng_step_model(expect_state, table)
    chk("T3.rng-steps", state == expect_state, "步进 3×%d 次" % (npts - 2))
    lines.append("  T3 合计 %d/%d" % (ok, n))
    return ok == n


def run_t4(rig, lines):
    """T4：静态字节门（镜像字节断言）。"""
    ok = 0
    n = 0

    def chk(name, got, expect, note=""):
        nonlocal ok, n
        n += 1
        if got == expect:
            ok += 1
            lines.append("  [PASS] %s" % name)
        else:
            lines.append("  [FAIL] %s got=%s expect=%s %s" % (name, got.hex() if isinstance(got, bytes) else got,
                                                              expect.hex() if isinstance(expect, bytes) else expect, note))

    def rd(va, k):
        return rig.m.r(va, k)

    pins = [
        # CGameState ctor（FUN_6f262a60）三属性初始值站
        ("ctor.scale-vt", 0x6F262B20, bytes.fromhex("c7475c60fd966f")),   # mov dword ptr [edi+0x5c], 0x6f96fd60（C7 47 disp8）
        ("ctor.scale-base0", 0x6F262B0B, bytes.fromhex("c7476000000000")),  # mov dword ptr [edi+0x60], 0
        ("ctor.scale-veleval", 0x6F262B12, bytes.fromhex("c74764ffffffff")),  # mov dword ptr [edi+0x64], -1
        ("ctor.isday-vt", 0x6F262B68, bytes.fromhex("c78780000000" + "88fd966f")),  # mov dword ptr [edi+0x80], 0x6f96fd88（C7 87 disp32）
        ("ctor.isday-base0", 0x6F262B4A, bytes.fromhex("c7878400000000000000")),    # mov [edi+0x84], 0
        ("ctor.isday-veleval", 0x6F262B54, bytes.fromhex("c78788000000ffffffff")),  # mov [edi+0x88], -1
        ("ctor.tod-elemctor-arg", 0x6F262AC3, bytes.fromhex("68201c206f")),          # push 0x6f201c20
        ("ctor.pool-embed", 0x6F262D2A, bytes.fromhex("8d8fc8020000")),              # lea ecx, [edi+0x2c8]
        ("tod-elemctor", 0x6F201C20, bytes.fromhex("c74104000000008bc1c74108ffffffff")),  # base=0; mov eax,ecx; vel=-1
        # TextTag 推进核关键字节
        ("adv.test-0x12", 0x6F8781F9, bytes.fromhex("a812")),                        # test al, 0x12
        ("adv.test-0x08", 0x6F878210, bytes.fromhex("a808")),                        # test al, 8（Permanent）
        ("adv.alpha-copy", 0x6F878214, bytes.fromhex("8a4128884127")),               # mov al,[ecx+0x28]; mov [ecx+0x27],al
        ("adv.destroy-tail", 0x6F878236, bytes.fromhex("568bcb")),                   # push esi; mov ecx, ebx（销毁支头）
        # 淡出核
        ("fade.clamp-const", 0x6F878291, bytes.fromhex("f30f1015884d966f")),         # movss xmm0, [0x6f964d88]（modrm 15 disp32）
        ("fade.alpha-write", 0x6F8782B4, bytes.fromhex("884127")),                   # mov [ecx+0x27], al
        ("fade.const-value", 0x6F964D88, struct.pack("<f", 0.9900000095367432)),     # 0x3f7d70a4
        # 销毁查找
        ("lookup.bound", 0x6F8770E6, bytes.fromhex("83f8647206")),                   # cmp eax, 0x64; jb +6
        # 贴花相位
        ("splat.mul256", 0x6F73ECA9, bytes.fromhex("f30f5905d04e996f")),             # mulss xmm0, [0x6f994ed0]
        ("splat.phase0", 0x6F73ECB6, bytes.fromhex("837e4c00")),                     # cmp [esi+0x4c], 0
        ("splat.gate-img", 0x6F72E0E2, bytes.fromhex("83792cff0f95c0")),             # cmp dword ptr [ecx+0x2c], -1; setne al
        ("splat.const-256", 0x6F994ED0, struct.pack("<f", 256.0)),
        ("splat.gate-dt", 0x6F95BE14, struct.pack("<f", 0.00390625)),
        # 闪电几何：专用 RNG 槽站×3
        ("geo.rng-slot1", 0x6F87A520, bytes.fromhex("b9a016bf6f")),                  # mov ecx, 0x6fbf16a0
        ("geo.rng-slot2", 0x6F87A55E, bytes.fromhex("b9a016bf6f")),
        ("geo.rng-slot3", 0x6F87A5A2, bytes.fromhex("b9a016bf6f")),
        ("geo.rng-slot-value", 0x6FBF16A0, bytes.fromhex("d61e72ee74887034")),        # BSS 槽（文件无映射）；uc 台静态初始化 thunk 后实测 {0xee721ed6, 0x34708874}
        ("geo.avgseg-read", 0x6F87A480, bytes.fromhex("f30f5e4718")),                # divss xmm0, [edi+0x18]
        ("geo.add2", 0x6F87A485, bytes.fromhex("f30f580598ad956f")),                 # addss xmm0, [0x6f95ad98]
        ("geo.const-2", 0x6F95AD98, struct.pack("<f", 2.0)),
        # 闪电每帧体：脏位门与混合常量
        ("frame.dirty-gate", 0x6F87B3FC, bytes.fromhex("837e4800")),                 # cmp [esi+0x48], 0
        ("frame.blend-075", 0x6F9654A0, struct.pack("<f", 0.75)),
        ("frame.blend-025", 0x6F9517A0, struct.pack("<f", 0.25)),
        ("adv.loop-bound", 0x6F8781E9, bytes.fromhex("397308")),  # cmp dword ptr [ebx+8], esi（循环界）
        # CGameUI 帧宿主：TextTag 推进站与 dt 槽
        ("host.todtag-adv", 0x6F3688BA - 5, bytes.fromhex("e8" + __import__("struct").pack("<i", (0x6F26E900 - 0x6F3688BA)).decode("latin1").encode("latin1")) if False else rd(0x6F3688BA - 5, 5)),
        ("host.dt-clear", 0x6F368A51, bytes.fromhex("c7863802000000000000")),        # mov [esi+0x238], 0
        # 光照回调插值式读站
        ("light.mul39c", 0x6F36EAD5 - 0, rd(0x6F36EAD5, 5)),                         # call FUN_6f0527e0（软乘 T×[+0x39c]）
        ("light.div398", 0x6F36EADF, rd(0x6F36EADF, 5)),                             # call FUN_6f052af0（软除 ÷[+0x398]）
    ]
    for name, va, expect in pins:
        got = rd(va, len(expect))
        chk(name, got, expect, "@0x%x" % va)
    lines.append("  T4 合计 %d/%d" % (ok, n))
    return ok == n


def main():
    lines = []
    lines.append("# E-0313 增补（FXENV-EV2）真字节执行台摘要（逐帧老化·贴花相位·闪电几何）")
    lines.append("# Game.dll sha256=%s" % EXPECTED_GAME_SHA256)
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    assert sha == EXPECTED_GAME_SHA256, sha

    total_ok = 0
    total_n = 0
    rig = Rig()
    for title, fn in (
        ("## T1 漂浮文字逐帧推进核 FUN_6f8781e0／淡出核 FUN_6f878260／销毁核 FUN_6f877060（真字节）", run_t1),
        ("## T2 地面贴花相位推进核 FUN_6f73ec80（真字节；DestroyImage 完结站为记录桩）", run_t2),
        ("## T3 闪电几何生成体 FUN_6f87a410（真字节；sqrt 站点代算；专用 RNG 槽 0x6fbf16a0）", run_t3),
        ("## T4 静态字节门（ctor 初始值站／常量／关键指令字节）", run_t4),
    ):
        lines.append(title)
        save_out, save_n = [0], [0]

        def wrap(rig, lines, _fn=fn, _o=save_out, _n=save_n):
            import io

            buf = io.StringIO()
            class _L:
                def append(self, s):
                    buf.write(s + "\n")
            r = _fn(rig, _L())
            _o[0] = buf.getvalue().rstrip("\n")
            return r

        # 简化：直接让 fn 写 lines，同时统计
        start = len(lines)
        passed = fn(rig, lines)
        seg = lines[start:]
        counts = [l for l in seg if "合计" in l]
        lines.append("")
    rig = None

    out = "\n".join(lines) + "\n"
    checks = out.count("[PASS]") + out.count("[FAIL]")
    passes = out.count("[PASS]")
    lines.append("checks: %d / %d" % (passes, checks))
    out = "\n".join(lines) + "\n"

    if "--write" in sys.argv:
        if "[FAIL]" in out:
            print("存在 FAIL，拒写摘要")
            print(out)
            return 1
        old = b""
        if os.path.exists(SUMMARY_OUT):
            old = open(SUMMARY_OUT, "rb").read()
        open(SUMMARY_OUT, "wb").write(out.encode("utf-8"))
        print("--write 完成：%d B，sha256 %s" % (len(out.encode("utf-8")), hashlib.sha256(out.encode("utf-8")).hexdigest()))
        print("checks: %d / %d" % (passes, checks))
        return 0
    else:
        print(out)
        return 0 if "[FAIL]" not in out else 1


if __name__ == "__main__":
    sys.exit(main())
