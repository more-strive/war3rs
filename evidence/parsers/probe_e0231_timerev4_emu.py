# -*- coding: utf-8 -*-
"""TIMER-EV4 真字节执行对拍探针（uc_emu32）：静态定谳的位级端到端验证。

用法：
  python -I evidence/parsers/probe_e0231_timerev4_emu.py          # 打印并自检
  python -I evidence/parsers/probe_e0231_timerev4_emu.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0231_timerev4_emu.py --check  # 校验盘面摘要字节一致

面（与 e0231-timerev4-static.txt 节对应）：
  EM1 W4-1 软减核 0x6f0528b0 vs 产品 soft_addsub 全等对拍（21 定向含 9.9-10.0 双列 LE/u32
      ＋500 组固定种子随机对＝521/521 零分歧；销案 e0231.md L1126 ~51 ulp 误记）。
  EM2 W4-2 FUN_6f036e70 300.0f 纪元重基主链端到端双帧真跑（推进支两段收割夹重基、跨界周期同帧
      二次触发、帧 1/帧 2 坐标系自洽、slot6 剩余时间跨纪元守恒＋EM2b ε 冲零边界）。
  EM3 W4-3 soft_fmod(x, 120.0) 整除域（k=0..10/100/-1/-2 全返 +0.0f）＋正数 k*120±8 ulp
      170 点零负值＋负超时 -130.0 经 Extended StartCore 0x6f0430d0 真跑落入分层且 mod<0。
  EM4 W4-3 臂D 末层 mod<0 真跑（不 hook 0x6f0434f0）：非周期终态 word[+0x16]==0 / ext+0x10=0x10
      / ext+0xc=0 / ext+8=0；周期终态 word[+0x16]==word[+0x14] / ext+0x10=0x12 / amount=120.0f。
  EM5 EV3 CAgentField::slot3 (0x6f043d80) 参数序与 CRlAgent 宿主读回＋FUN_6f0444e0 经
      0x6f044500 尾跳 0x6f043e10 端到端真跑。

零 REA job、零 crates/ 改动、零 War3.exe；FS 序言站镜像内直跳。
"""
import hashlib
import os
import random
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32
from uc_emu32 import Machine

SUMMARY_REL = os.path.join("evidence", "summaries", "e0231-timerev4-emu.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def fbits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def bfloat(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def hx(v):
    return f"0x{v & 0xFFFFFFFF:08X}"


def py_soft_addsub(abits, bbits):
    """逐字复刻 crates/war3/src/math/softfloat.rs::soft_addsub（独立参照模型）。"""
    ea = abits & 0x7F800000
    eb = bbits & 0x7F800000
    if ea == 0:
        return bbits & 0xFFFFFFFF
    if eb == 0:
        return abits & 0xFFFFFFFF

    def sig(bits):
        s = -1 if (bits & 0x80000000) else 0
        m = ((bits & 0x007FFFFF) | 0x00800000) << 1
        u = ((m ^ (s & 0xFFFFFFFF)) - (s & 0xFFFFFFFF)) & 0xFFFFFFFF
        return u - 0x100000000 if u >= 0x80000000 else u

    sa = sig(abits)
    sb = sig(bbits)
    d = eb - ea
    if d > 0:
        if d >= (23 << 23):
            return bbits & 0xFFFFFFFF
        sa >>= (d >> 23)
        res_exp = eb
    else:
        if d <= -(23 << 23):
            return abits & 0xFFFFFFFF
        sb >>= ((-d) >> 23)
        res_exp = ea
    s_u = (sa + sb) & 0xFFFFFFFF
    s_i = s_u - 0x100000000 if s_u >= 0x80000000 else s_u
    if s_i == 0:
        return 0
    sign = 0x80000000 if s_i < 0 else 0
    ab = abs(s_i)
    nlz = 32 - ab.bit_length()
    shift = 8 - nlz
    norm = (ab >> shift) if shift >= 0 else ((ab << (-shift)) & 0xFFFFFFFF)
    mant = norm & 0x007FFFFF
    exp = (res_exp + (((shift - 1) & 0xFFFFFFFF) << 23)) & 0xFFFFFFFF
    return (mant | exp | sign) & 0xFFFFFFFF


def run():
    data = open(GAME, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    check("Game.dll SHA-256 基线", sha.startswith("e04d1716603c075e"), sha[:16] + "…")
    emit("== TIMER-EV4 真字节执行对拍（uc_emu32）==")

    # ---------- EM1 W4-1 软减核 0x6f0528b0 vs 产品 soft_addsub 全等对拍 ----------
    emit("")
    emit("-- EM1 W4-1 软减核 0x6f0528b0 vs 产品 soft_addsub（21 定向＋500 固定种子随机） --")
    m1 = Machine(GAME)
    dst1 = m1.alloc(16)
    pa1 = m1.alloc(16)
    pb1 = m1.alloc(16)
    directed = [
        (12.5, 10.0), (9.9, 10.0), (5.25, 1.0), (0.3, 0.1), (0.1, 0.2),
        (0.0, 0.0), (-0.0, 0.0), (0.0, -0.0), (-0.0, -0.0),
        (1.0, 0.99999994), (300.0, 299.0), (300.0001, 300.0), (10.0, 9.9),
        (1e-4, 1e-4), (1e-38, 2e-38), (3.4028235e38, -3.4028235e38),
        (1.0, 1e-7), (1.0, 1e-8), (120.0, 119.99999), (-12.5, 10.0), (-9.9, -10.0),
    ]
    dir_bad = []
    u_99_10 = None
    le_99_10 = None
    for a, b in directed:
        ab, bb = fbits(a), fbits(b)
        m1.w32(pa1, ab)
        m1.w32(pb1, bb)
        m1.w32(dst1, 0xDEADBEEF)
        m1.call(0x6F0528B0, args=(pb1,), ecx=dst1, edx=pa1)
        got = m1.r32(dst1)
        got_le = m1.r(dst1, 4).hex()
        exp = py_soft_addsub(ab, bb ^ 0x80000000)
        if a == 9.9 and b == 10.0:
            u_99_10, le_99_10 = got, got_le
        if got != exp:
            dir_bad.append((a, b, hx(got), hx(exp)))
    emit(f"  soft_sub(9.9, 10.0): emu u32={hx(u_99_10)} (LE bytes={le_99_10}), prod soft_addsub={hx(py_soft_addsub(fbits(9.9), fbits(10.0)^0x80000000))}")

    rng = random.Random(0x20261208)
    rand_bad = []
    for _ in range(500):
        # 正常指数域 1..250（避开极端上溢/NaN 非合同域）＋随机符号与尾数，含大量相邻指数对
        ea = rng.choice([0, rng.randint(1, 240), rng.randint(120, 135)])
        eb = rng.choice([0, ea, max(1, ea + rng.randint(-25, 25))])
        ab = (rng.randint(0, 1) << 31) | (ea << 23) | rng.randint(0, 0x7FFFFF)
        bb = (rng.randint(0, 1) << 31) | (eb << 23) | rng.randint(0, 0x7FFFFF)
        m1.w32(pa1, ab)
        m1.w32(pb1, bb)
        m1.call(0x6F0528B0, args=(pb1,), ecx=dst1, edx=pa1)
        got = m1.r32(dst1)
        exp = py_soft_addsub(ab, bb ^ 0x80000000)
        if got != exp:
            rand_bad.append((hx(ab), hx(bb), hx(got), hx(exp)))
    check(
        "EM1a.9.9−10.0 勘误铁证：0x6f0528b0 真字节小端 00cdccbd = u32 0xBDCCCD00（非 e0231.md L1126 误抄之 0xBDCCCCCD），"
        "与产品 soft_addsub 逐位相等（0 ulp 分歧）",
        u_99_10 == 0xBDCCCD00 and le_99_10 == "00cdccbd"
        and py_soft_addsub(fbits(9.9), fbits(10.0) ^ 0x80000000) == 0xBDCCCD00,
        f"u32={hx(u_99_10)} LE={le_99_10}",
    )
    check(
        "EM1b.0x6f0528b0 vs 产品 soft_addsub 全等对拍：21 组定向＋500 组固定种子随机（0x20261208）＝521/521 零分歧",
        len(dir_bad) == 0 and len(rand_bad) == 0,
        f"dir_bad={len(dir_bad)} rand_bad={len(rand_bad)}",
    )

    # ---------- EM2 W4-2 FUN_6f036e70 300.0f 纪元重基主链端到端双帧真跑 ----------
    emit("")
    emit("-- EM2 W4-2 FUN_6f036e70 300.0f 纪元重基主链端到端双帧真跑 --")

    def hook_erase(m, ab):
        idx = m.r32(ab)
        n = m.r32(ab + 4)
        ecx = m.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)
        base_p = m.r32(ecx + 0xC)
        cnt = m.r32(ecx + 0x1C)
        for i in range(idx, cnt - n):
            m.w32(base_p + 4 * i, m.r32(base_p + 4 * (i + n)))
        m.w32(ecx + 0x1C, cnt - n)
        return 2, 0

    def hook_grow(m, ab):
        ecx = m.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)
        m.w32(ecx + 0x1C, m.r32(ecx + 0x1C) + 1)
        return 2, 0

    m2 = Machine(GAME)
    m2.add_func_hook(0x6F035AE0, hook_erase)
    m2.add_func_hook(0x6F032C60, hook_grow)
    m2.wf(0x6FBB81D4, 0.0)

    heap = m2.alloc(0x60)
    arr = m2.alloc(0x80)
    m2.w32(heap + 0x10, arr)
    m2.w32(heap + 0x20, 5)          # data[0]=哨兵, data[1..4]=4 节点
    m2.wf(heap + 0x40, 295.0)       # 局部堆钟 295.0f
    m2.w32(heap + 0x44, 0)          # 纪元计数 = 0
    m2.wf(heap + 0x48, 300.0)       # 固定纪元回绕周期 300.0f
    m2.w32(heap + 0x4C, 0)
    m2.w32(heap + 0x50, 10)

    fake_vt = m2.alloc(0x40)
    m2.w32(fake_vt + 0xC, 0x6F043E70)  # 借空址挂 slot3 观察钩
    cb_obj = m2.alloc(0x20)
    m2.w32(cb_obj, fake_vt)

    fire_log = []

    def cb_slot3(mm, ab):
        nd = mm.r32(ab)
        fire_log.append((
            mm.r32(nd + 0x14),
            mm.rf(nd + 4),
            mm.r32(nd + 4),
            mm.rf(heap + 0x40),
            mm.r32(heap + 0x44),
        ))
        return 1, 0

    m2.add_func_hook(0x6F043E70, cb_slot3)

    specs = [
        (1, 298.0, 0.0, 0),    # N1 单发：收割①触发（now=298, epoch=0）
        (2, 299.0, 2.5, 1),    # N2 周期 2.5：收割①触发→重臂 301.5→重基 1.5→收割②同帧再发→重臂 4.0
        (3, 300.5, 0.0, 0),    # N3 单发：越 300→重基 0.5→收割②触发（now=0.5, epoch=1）
        (4, 305.0, 0.0, 0),    # N4 单发：重基 5.0 留堆→帧 2 触发（now=5.0, epoch=1）
    ]
    m2.w32(arr, 0x41414141)
    nd_map = {}
    for idx, (seq, due, per, is_per) in enumerate(specs, start=1):
        blk = m2.alloc(0x30)
        nd = blk + 4
        m2.wf(nd + 4, due)
        m2.wf(nd + 8, per)
        m2.w32(nd + 0xC, heap)
        m2.w32(nd + 0x10, 0x20000 | (1 if is_per else 0))
        m2.w32(nd + 0x14, seq)
        m2.w32(nd + 0x18, cb_obj)
        m2.w32(arr + 4 * idx, nd)
        nd_map[seq] = nd

    pdt = m2.alloc(16)
    m2.wf(pdt, 7.0)  # Frame 1: cand=302.0 >= 300.0 -> carry=2.0
    m2.call(0x6F036E70, ecx=pdt, edx=heap)
    f1_now = m2.rf(heap + 0x40)
    f1_ep = m2.r32(heap + 0x44)
    f1_cnt = m2.r32(heap + 0x20)
    f1_fires = list(fire_log)
    # 实测 N4 跨纪元 remaining（CAgentTimer 基类 slot6 = 0x6f0438c0 读形 due - heap.now）
    # 直接调 0x6f043d10 (node::remaining: soft_sub(&node+4, &heap+0x40)) 验证！
    out_rem = m2.alloc(16)
    m2.call(0x6F043D10, args=(out_rem,), ecx=nd_map[4])
    rem_n4 = m2.rf(out_rem)
    emit(f"  帧1 (dt=7.0, cand=302>=300): now={f1_now} epoch={f1_ep} count={f1_cnt} N4_rem={rem_n4}")
    for rec in f1_fires:
        emit(f"    fire: seq={rec[0]} due={rec[1]} ({hx(rec[2])}) now_in_cb={rec[3]} epoch_in_cb={rec[4]}")

    m2.wf(pdt, 4.0)  # Frame 2: cand=6.0 < 300.0 -> 空转支
    m2.call(0x6F036E70, ecx=pdt, edx=heap)
    f2_now = m2.rf(heap + 0x40)
    f2_ep = m2.r32(heap + 0x44)
    f2_cnt = m2.r32(heap + 0x20)
    f2_fires = fire_log[len(f1_fires):]
    emit(f"  帧2 (dt=4.0, cand=6.0<300): now={f2_now} epoch={f2_ep} count={f2_cnt}")
    for rec in f2_fires:
        emit(f"    fire: seq={rec[0]} due={rec[1]} ({hx(rec[2])}) now_in_cb={rec[3]} epoch_in_cb={rec[4]}")

    check(
        "EM2a.帧1 跨 300s 纪元全序：收割①(N1@298,ep=0 / N2@299,ep=0→重臂 301.5)→重基(due-=300,ep 0→1)→"
        "now=carry(2.0)→收割②(N3@0.5,ep=1 / N2@1.5,ep=1 同帧二次触发→重臂 4.0)；"
        "N4 重基为 5.0 且 remaining=soft_sub(5.0,2.0)=3.0（与绝对差 305-302 守恒）",
        f1_now == 2.0 and f1_ep == 1 and f1_cnt == 3 and rem_n4 == 3.0
        and [(r[0], r[1], r[3], r[4]) for r in f1_fires] == [
            (1, 298.0, 298.0, 0),
            (2, 299.0, 299.0, 0),
            (3, 0.5, 0.5, 1),
            (2, 1.5, 1.5, 1),
        ],
        f"N4_rem={rem_n4}, fires={len(f1_fires)}",
    )
    check(
        "EM2b.帧2 新纪元自洽（dt=4.0, cand=6.0<300）：顺序触发 N2@4.0（重臂 6.5 留堆）与 N4@5.0，"
        "尾钟 now=6.0、epoch=1 保持、堆余 1 节点（count=2）",
        f2_now == 6.0 and f2_ep == 1 and f2_cnt == 2
        and [(r[0], r[1], r[3], r[4]) for r in f2_fires] == [
            (2, 4.0, 4.0, 1),
            (4, 5.0, 5.0, 1),
        ]
        and m2.rf(nd_map[2] + 4) == 6.5,
        f"N2_next_due={m2.rf(nd_map[2]+4)}",
    )

    # EM2c: ε 冲零门（carry = 5e-7 < WALKER_TOL 8e-7 -> carry 冲零为 +0.0f）
    m2c = Machine(GAME)
    m2c.wf(0x6FBB81D4, 0.0)
    hpc = m2c.alloc(0x60)
    arrc = m2c.alloc(0x20)
    m2c.w32(hpc + 0x10, arrc)
    m2c.w32(hpc + 0x20, 1)  # 空堆
    m2c.wf(hpc + 0x40, 1.0)
    m2c.w32(hpc + 0x44, 0)
    m2c.wf(hpc + 0x48, 1.0)
    pdtc = m2c.alloc(16)
    m2c.wf(pdtc, 5e-7)  # cand = 1.0 + 5e-7, carry = 5e-7 < 8e-7 -> clamp to 0.0
    m2c.call(0x6F036E70, ecx=pdtc, edx=hpc)
    check(
        "EM2c.推进支 ε 冲零门（[0x6fb59470]=8e-7）：carry=5e-7 < 8e-7 时 [堆+0x40] 冲零为 +0.0f (0x00000000) 且 epoch++",
        m2c.r32(hpc + 0x40) == 0 and m2c.r32(hpc + 0x44) == 1,
        f"now_bits={hx(m2c.r32(hpc+0x40))} epoch={m2c.r32(hpc+0x44)}",
    )

    # ---------- EM3 W4-3 soft_fmod(x, 120.0) 整除域 & 正数边界 & 负超时入臂D ----------
    emit("")
    emit("-- EM3 W4-3 soft_fmod(x, 120.0) 整除域／正数边界 170 点／负超时 -130.0 入分层臂 --")
    m3 = Machine(GAME)
    d3 = m3.alloc(16)
    pa3 = m3.alloc(16)
    pb3 = m3.alloc(16)
    yb = fbits(120.0)
    exact_ks = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 100, -1, -2]
    exact_res = []
    for k in exact_ks:
        m3.w32(pa3, fbits(float(k * 120)))
        m3.w32(pb3, yb)
        m3.call(0x6F053DF0, args=(pb3,), ecx=d3, edx=pa3)
        exact_res.append((k, m3.r32(d3)))
    neg_in_pos = []
    for k in range(1, 11):
        bu = fbits(float(k * 120))
        for du in range(-8, 9):
            m3.w32(pa3, bu + du)
            m3.w32(pb3, yb)
            m3.call(0x6F053DF0, args=(pb3,), ecx=d3, edx=pa3)
            u = m3.r32(d3)
            if u & 0x80000000:
                neg_in_pos.append((k, du, hx(u)))
    check(
        "EM3a.soft_fmod(k*120.0, 120.0) 整除域（k=0..10,100,-1,-2）全部精确返 +0.0f (0x00000000)",
        all(u == 0 for _, u in exact_res),
        f"14 点全 0x00000000",
    )
    check(
        "EM3b.正数域 k*120 ± 8 ulp（k=1..10 共 170 点）soft_fmod 恒 ≥ +0.0f（零负值）",
        len(neg_in_pos) == 0,
        f"neg_count={len(neg_in_pos)}",
    )

    # 负超时 -130.0 经 0x6f0430d0 (Extended StartCore) 真跑
    m3s = Machine(GAME)
    fam3 = m3s.alloc(0x60)
    hp3 = m3s.alloc(0x60)
    m3s.w32(0x6FBB82BC, fam3)
    m3s.w32(fam3 + 0x40, hp3)
    m3s.wf(hp3 + 0x40, 0.0)
    m3s.w32(hp3 + 0x50, 0)
    m3s.wf(0x6FBB8324, 120.0)
    m3s.wf(0x6FBB81D4, 0.0)
    fake_nd3 = m3s.alloc(0x20)
    m3s.add_func_hook(0x6F043670, lambda m, ab: (5, fake_nd3))
    ext3 = m3s.alloc(0x20)
    t_neg = m3s.alloc(16)
    m3s.wf(t_neg, -130.0)
    # 0x6f0430d0(owner=0, &timeout=t_neg, key=0x80204, periodic=0, layered_heap=0)
    m3s.call(0x6F0430D0, args=(0, t_neg, 0x80204, 0, 0), ecx=ext3)
    w14_neg, w16_neg = struct.unpack("<HH", m3s.r(ext3 + 0x14, 4))
    mod_neg_u = m3s.r32(ext3 + 0x18)
    flag_neg = m3s.r32(ext3 + 0x10)
    emit(f"  StartCore(timeout=-130.0): word14={w14_neg:#x} word16={w16_neg:#x} ext+0x10={flag_neg:#x} mod={hx(mod_neg_u)} ({bfloat(mod_neg_u)!r})")
    check(
        "EM3c.负超时 -130.0 经 StartCore 0x6f0430d0 真跑实证入分层且 mod<0："
        "word14=word16=0xFFFF（idiv=-1 截 16 位+movzx=65535≥1）、bit4 置位、mod=0xC1200005 (-10.0<0)",
        w14_neg == 0xFFFF and w16_neg == 0xFFFF and (flag_neg & 0x10) == 0x10 and mod_neg_u == 0xC1200005,
        f"w14={w14_neg:#x} w16={w16_neg:#x} mod={hx(mod_neg_u)}",
    )

    # ---------- EM4 W4-3 臂D 末层 mod<0 真跑（不 hook 0x6f0434f0！） ----------
    emit("")
    emit("-- EM4 W4-3 臂D 末层 mod<0 真跑（不 hook 0x6f0434f0）：非周期/周期 word[+0x16] 与 ext+0x10 终态 --")

    def run_arm_d(is_per):
        mm = Machine(GAME)
        mm.w32(0x6FB6A774, 0)
        mm.add_site_hook(0x6F043B7A, lambda m: m.mu.reg_write(uc_emu32.xr.UC_X86_REG_EIP, 0x6F043B80))
        mm.add_site_hook(0x6F043B92, lambda m: m.mu.reg_write(uc_emu32.xr.UC_X86_REG_EIP, 0x6F043B98))
        mm.add_site_hook(0x6F043C0F, lambda m: m.mu.reg_write(uc_emu32.xr.UC_X86_REG_EIP, 0x6F043C16))
        mm.add_site_hook(0x6F043CF1, lambda m: m.mu.reg_write(uc_emu32.xr.UC_X86_REG_EIP, 0x6F043CF8))
        fam = mm.alloc(0x60)
        hpA = mm.alloc(0x60)
        hpB = mm.alloc(0x60)
        mm.w32(0x6FBB82BC, fam)
        mm.w32(fam + 0x40, hpA)
        mm.w32(fam + 0x44, hpB)
        mm.wf(0x6FBB8324, 120.0)
        mm.wf(0x6FBB81D4, 0.0)
        fake_n = mm.alloc(0x20)
        cap670 = []
        mm.add_func_hook(0x6F043670, lambda m, ab: cap670.append(m.r32(ab + 8)) or (5, fake_n))
        ext = mm.alloc(0x20)
        evt = mm.alloc(0x20)
        nd = mm.alloc(0x20)
        own = mm.alloc(0x20)
        mm.w32(own + 4, 7)
        mm.w32(evt + 0x1C, 0x80204)
        mm.w32(ext + 8, own)
        mm.w32(ext + 0xC, nd)
        mm.w32(ext + 0x10, 0x10 | (2 if is_per else 0))
        mm.w(ext + 0x14, struct.pack("<HH", 3, 1))
        mm.wf(ext + 0x18, -1.0)
        mm.call(0x6F043B70, args=(evt,), ecx=ext)
        w14, w16 = struct.unpack("<HH", mm.r(ext + 0x14, 4))
        return {
            "w14": w14, "w16": w16, "ext10": mm.r32(ext + 0x10),
            "ext0c": mm.r32(ext + 0xC), "ext08": mm.r32(ext + 8),
            "own4": mm.r32(own + 4), "nd10": mm.r32(nd + 0x10),
            "cap670": cap670, "fake_n": fake_n, "own": own,
        }

    r_one = run_arm_d(False)
    r_per = run_arm_d(True)
    emit(f"  臂D 非周期(真跑 0x6f0434f0): w14={r_one['w14']} w16={r_one['w16']} ext+0x10={r_one['ext10']:#x} ext+0xc={r_one['ext0c']:#x} ext+8={r_one['ext08']:#x} own+4={r_one['own4']} nd+0x10={r_one['nd10']:#x} cap670={r_one['cap670']}")
    emit(f"  臂D 周期  (不调 0x6f0434f0): w14={r_per['w14']} w16={r_per['w16']} ext+0x10={r_per['ext10']:#x} ext+0xc={r_per['ext0c']:#x} own+4={r_per['own4']} nd+0x10={r_per['nd10']:#x} cap670={[hx(x) for x in r_per['cap670']]}")
    check(
        "EM4a.臂D 非周期终态（实跑 FUN_6f0434f0）：word[+0x16]==0（先减至 0 且 4f0 不改）、ext+0x10=0x10"
        "（bit4 残留/bit1·2 清）、ext+0xc=0、ext+8=0、owner+4 7→6（inc+4f0 dec+尾 dec 净-1）、nd+0x10=0x10000、670 零调",
        r_one["w16"] == 0 and r_one["ext10"] == 0x10 and r_one["ext0c"] == 0
        and r_one["ext08"] == 0 and r_one["own4"] == 6 and r_one["nd10"] == 0x10000
        and r_one["cap670"] == [],
        f"w16={r_one['w16']} ext+0x10={r_one['ext10']:#x}",
    )
    check(
        "EM4b.臂D 周期终态：word[+0x16] 重装为 word[+0x14]=3、ext+0x10=0x12、owner+4=7 净零、"
        "nd+0x10=0x10000、670 调 1 次 amount=120.0f (0x42F00000)",
        r_per["w16"] == 3 and r_per["ext10"] == 0x12 and r_per["ext0c"] == r_per["fake_n"]
        and r_per["own4"] == 7 and r_per["nd10"] == 0x10000 and r_per["cap670"] == [fbits(120.0)],
        f"w16={r_per['w16']} cap670={[hx(x) for x in r_per['cap670']]}",
    )

    # ---------- EM5 EV3 CAgentField::slot3 (0x6f043d80) & FUN_6f0444e0→0x6f044500→0x6f043e10 ----------
    emit("")
    emit("-- EM5 EV3 CAgentField::slot3 (0x6f043d80) 参数序与 FUN_6f0444e0 尾跳 0x6f044500 真跑 --")
    m5 = Machine(GAME)
    host = m5.alloc(0x80)
    htbl = m5.alloc(0x20)
    entry1 = m5.alloc(0x30)
    m5.w32(entry1 + 0x14, 0x00001234)
    m5.w32(entry1 + 0x18, 0x2B61676C)  # 'lga+'
    m5.w32(htbl + 0, 0)                # slot 0 = NULL
    m5.w32(htbl + 4, entry1)           # slot 1 = entry1
    m5.w32(host + 0x64, htbl)
    m5.w32(host + 0x74, 2)             # count = 2

    fld = m5.alloc(0x20)
    m5.w32(fld + 4, 10)
    m5.w32(fld + 8, 0xFFFFFFFF)
    m5.w32(fld + 0xC, 0xFFFFFFFF)
    # 越界 idx=2 -> 无写
    m5.call(0x6F043D80, args=(2, host), ecx=fld)
    oob_ok = (m5.r32(fld + 4) == 10 and m5.r32(fld + 8) == 0xFFFFFFFF)
    # 空槽 idx=0 -> 无写
    m5.call(0x6F043D80, args=(0, host), ecx=fld)
    null_ok = (m5.r32(fld + 4) == 10 and m5.r32(fld + 8) == 0xFFFFFFFF)
    # 命中 idx=1 -> 拷入 {+0x14,+0x18} 且 [+4]++
    m5.call(0x6F043D80, args=(1, host), ecx=fld)
    hit_ok = (m5.r32(fld + 4) == 11 and m5.r32(fld + 8) == 0x1234 and m5.r32(fld + 0xC) == 0x2B61676C)
    check(
        "EM5a.CAgentField::slot3 (0x6f043d80) 参数序与边界真跑：(idx=[ebp+8], host=[ebp+0xc]) 越界/空槽零写，"
        "命中 idx=1 写 [+8]=0x1234/[+0xc]='lga+' 且 [+4] 10→11",
        oob_ok and null_ok and hit_ok,
        f"fld+4={m5.r32(fld+4)} +8={hx(m5.r32(fld+8))} +c={hx(m5.r32(fld+0xC))}",
    )

    # FUN_6f0444e0 -> vt+0x10 (0x6f043e40) -> 0x6f039540 -> tail jmp 0x6f044500 -> 0x6f043e10 -> 0x6f10a830
    m5b = Machine(GAME)
    # 构造 [0x6fbe40a8] 全局句柄表对象：低位域 +0x1c=容量 8, +0xc=表基址
    hmgr = m5b.alloc(0x40)
    harr = m5b.alloc(0x80)
    hobj = m5b.alloc(0x60)
    sub_obj = m5b.alloc(0x60)
    m5b.w32(0x6FBE40A8, hmgr)
    m5b.w32(hmgr + 0xC, harr)
    m5b.w32(hmgr + 0x1C, 8)
    # handle id=3, tag=0x2B61676C
    m5b.w32(harr + 3 * 8, 0xFFFFFFFE)  # -2 有效哨
    m5b.w32(harr + 3 * 8 + 4, hobj)
    m5b.w32(hobj + 0x18, 0x2B61676C)
    m5b.w32(hobj + 0x30, sub_obj)
    m5b.w32(sub_obj + 0x54, 0xCAFEBABE)  # 传给 0x6f039540 的 ecx

    # 使用真实 CListener vtable (0x6f9525d4)，其 slot4 (+0x10)=0x6f043e40
    lstn = m5b.alloc(0x20)
    m5b.w32(lstn + 0, 0x6F9525D4)
    m5b.w32(lstn + 8, 3)
    m5b.w32(lstn + 0xC, 0x2B61676C)

    cap_9540 = []
    cap_a830 = []
    m5b.add_func_hook(0x6F039540, lambda m, ab: cap_9540.append((m.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX), m.r32(ab), m.r32(ab + 4))) or (2, 0))
    m5b.add_func_hook(0x6F10A830, lambda m, ab: cap_a830.append(m.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)) or (0, 0))
    m5b.call(0x6F0444E0, ecx=lstn)
    emit(f"  FUN_6f0444e0 真跑: 9540={[(hx(c), a, b) for c, a, b in cap_9540]} a830={[hx(x) for x in cap_a830]} end [+8,+c]=({hx(m5b.r32(lstn+8))},{hx(m5b.r32(lstn+0xC))})")
    check(
        "EM5b.FUN_6f0444e0 经 0x6f044500 尾跳 0x6f043e10 端到端真跑：先调 CListener vt+0x10 (0x6f043e40) 解析"
        " [0x6fbe40a8]→0x6f039540(ecx=0xCAFEBABE, id=3, 0)→尾跳 0x6f043e10→0x6f10a830(hobj)→[+8/+0xc] 复位 -1",
        cap_9540 == [(0xCAFEBABE, 3, 0)] and cap_a830 == [hobj]
        and m5b.r32(lstn + 8) == 0xFFFFFFFF and m5b.r32(lstn + 0xC) == 0xFFFFFFFF,
        "完整清理链一次贯穿",
    )


def main():
    run()
    passed = sum(1 for _, ok in CHECKS if ok)
    total = len(CHECKS)
    failed = total - passed
    emit("")
    emit(f"SUMMARY: {passed}/{total} PASS, {failed} FAIL")
    text = "\n".join(EMIT_LINES) + "\n"
    if "--write" in sys.argv:
        assert failed == 0, f"存在 {failed} 条 FAIL，拒绝落盘"
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        with open(SUMMARY_REL, "wb") as f:
            f.write(text.encode("utf-8"))
        h = hashlib.sha256(text.encode("utf-8")).hexdigest()
        print(f"WROTE {SUMMARY_REL} ({len(text.encode('utf-8'))} B) sha256={h} ({passed}/{total} PASS)")
    elif "--check" in sys.argv:
        assert failed == 0, f"存在 {failed} 条 FAIL"
        disk = open(SUMMARY_REL, "rb").read()
        gen = text.encode("utf-8")
        assert disk == gen, "盘面摘要与生成字节不一致"
        print(f"CHECK OK {SUMMARY_REL} ({len(gen)} B) sha256={hashlib.sha256(gen).hexdigest()} ({passed}/{total} PASS)")
    else:
        print(text, end="")
        if failed:
            sys.exit(1)


if __name__ == "__main__":
    main()
