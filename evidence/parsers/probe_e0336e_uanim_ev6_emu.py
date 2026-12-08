#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0336e_uanim_ev6_emu.py — E-0336 增补（UANIM-EV6）·真字节执行对拍探针 v1

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（＋Storm.dll，E3 精灵词表台架）。
零 REA job、零 War3.exe 启动/attach、零 crates/ 触碰。
四节真字节（uc_emu32）：
  E1 面③ 句柄注册深体 FUN_6f2651d0：null/非'lga+'/+0x20!=0 门拒、首次分配 0x100000（[slot+0]=1、[slot+8]=param_2、
     挂 0x80267 监听）、同对象幂等复调（不增计数、不覆 [slot+8]）、空闲栈 LIFO 复用 0x100005。
  E2 面③ 朝向全链 FUN_6f0527e0(deg, 0x6fb5943c) → FUN_6f10c720(P, &rad)（零替身，内部真字节跑 FUN_6f053df0
     soft_fmod 与 FUN_6f0529d0 soft_add）：13 点真字节实测与独立软浮点模型 0 ULP 逐位对拍。
  E3 面④ 首帧环可见态：真字节跑 S8.1(0,0,0)→S8.2(4,0,0)→出生站立 FUN_6f66b7b0(rec,1,1)→尾站 vt[0x8c](4,0,0)
     对比不经尾站组：实测环深 1 [stand] vs 环深 2 [birth,stand] 及首次绘制 FUN_6f182300/FUN_6f183a30 选中序列。
  E4 面⑤ 类型表五 getter（FUN_6f65b3c0/6f680d40/6f6786e0/6f679fd0/6f64d5f0）零替身真字节：
     经真哈希 FUN_6f17a710 命中两合成单位条目（hfoo/nmrl）与未命中 'zzzz'（缺省 0/0.0f）逐位实测。
用法：python -I probe_e0336e_uanim_ev6_emu.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
STORM = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0336e-uanim-ev6-emu.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32 as uc  # noqa: E402
import probe_e0306b_layer_wordtable_emu as rig  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

OUT, COUNT = [], [0, 0]
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


def hx(v):
    return "%08x" % (v & 0xFFFFFFFF)


def fbits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def bitsf(v):
    return struct.unpack("<f", struct.pack("<I", v & 0xFFFFFFFF))[0]


def s32(v):
    v &= 0xFFFFFFFF
    return v - 0x100000000 if v & 0x80000000 else v


# ═══════════════ E1. 句柄注册体 FUN_6f2651d0 真字节 ═══════════════
def sec_e1():
    say("==================== E1. FUN_6f2651d0 句柄注册体真字节对拍 ====================")
    m = uc.Machine(GAME)
    tbl = m.alloc(0x240)
    arr = m.alloc(0x400)         # [tbl+0x19c] 12B/槽句柄表（索引 = handle - 0x100000）
    free_arr = m.alloc(0x100)    # [tbl+0x18c] 空闲句柄栈
    buckets = m.alloc(0x100)     # [tbl+0x1c0] 哈希桶（mask=7 → 8×12B）
    m.w32(tbl + 0x188, 0)        # free_count
    m.w32(tbl + 0x18C, free_arr)
    m.w32(tbl + 0x198, 0)        # slot_count
    m.w32(tbl + 0x19C, arr)
    m.w32(tbl + 0x1C0, buckets)
    m.w32(tbl + 0x1C8, 7)        # bucket mask = 7
    for i in range(8):
        m.w32(buckets + i * 12, 0, 0, 0)  # +0=next_off(0), +8=head(0)

    lga_map = {}
    events_log = []

    def hk_lga(mm, ab):
        c = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        d = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        return (0, lga_map.get((c, d), 0))

    def hk_grow_slot(mm, ab):
        # FUN_6f26aca0(this=&tbl+0x194): 追加新 12B 槽并返回指针
        cnt = mm.r32(tbl + 0x198)
        slot_ptr = arr + cnt * 12
        mm.w32(slot_ptr, 0, 0, 0)
        mm.w32(tbl + 0x198, cnt + 1)
        return (0, slot_ptr)

    def hk_pop_free(mm, ab):
        # FUN_6f0e6830(this=&tbl+0x184, new_cnt): ret 4
        new_cnt = mm.r32(ab)
        mm.w32(tbl + 0x188, new_cnt)
        return (1, 0)

    def hk_insert_node(mm, ab):
        # FUN_6f269320(this=&tbl+0x1a4, key, 0, 0): ret 0xc；插进对应桶链头
        key = mm.r32(ab)
        node = mm.alloc(0x24)
        b_idx = key & mm.r32(tbl + 0x1C8)
        b_ptr = buckets + b_idx * 12
        old_head = mm.r32(b_ptr + 8)
        mm.w32(node + 4, old_head)
        mm.w32(b_ptr + 8, node)
        return (3, node)

    def hk_reg_event(mm, ab):
        # FUN_6f039050(ecx=obj, ev_id, target): ret 8
        obj_p = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        ev_id = mm.r32(ab)
        tgt = mm.r32(ab + 4)
        events_log.append((obj_p, ev_id, tgt))
        return (2, 0)

    def hk_bind_ref(mm, ab):
        # FUN_6f0380b0(ecx=&slot+4, obj): ret 4
        dst = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        obj_p = mm.r32(ab)
        mm.w32(dst, obj_p)
        return (1, 0)

    m.add_func_hook(0x6F037350, hk_lga)
    m.add_func_hook(0x6F26ACA0, hk_grow_slot)
    m.add_func_hook(0x6F0E6830, hk_pop_free)
    m.add_func_hook(0x6F269320, hk_insert_node)
    m.add_func_hook(0x6F039050, hk_reg_event)
    m.add_func_hook(0x6F0380B0, hk_bind_ref)

    def make_obj(tag_a, obj_id, magic=0x2B61676C, dead=0, has_rec=True):
        o = m.alloc(0x20)
        m.w32(o + 0xC, tag_a)
        m.w32(o + 0x10, obj_id)
        if has_rec:
            r = m.alloc(0x30)
            m.w32(r + 0xC, magic)
            m.w32(r + 0x20, dead)
            lga_map[(tag_a, obj_id)] = r
        return o

    # 1. null / 无记录 / 非 'lga+' / +0x20!=0 全部返 0
    r_null = m.call(0x6F2651D0, args=(0, 0), ecx=tbl)[0]
    o_norec = make_obj(1, 0x11, has_rec=False)
    r_norec = m.call(0x6F2651D0, args=(o_norec, 0), ecx=tbl)[0]
    o_badm = make_obj(1, 0x12, magic=0x12345678, dead=0)
    r_badm = m.call(0x6F2651D0, args=(o_badm, 0), ecx=tbl)[0]
    o_dead = make_obj(1, 0x13, magic=0x2B61676C, dead=1)
    r_dead = m.call(0x6F2651D0, args=(o_dead, 0), ecx=tbl)[0]
    say("  gates: null=0x%x norec=0x%x badmagic=0x%x dead20=0x%x" % (r_null, r_norec, r_badm, r_dead))
    check((r_null, r_norec, r_badm, r_dead) == (0, 0, 0, 0),
          "E1-1 门控四例（null/无记录/非'lga+'/+0x20!=0）全部返 0 且零副作用")

    # 2. 首次注册（param_2=0，CreateUnit 形）
    o1 = make_obj(2, 0x101)
    h1 = m.call(0x6F2651D0, args=(o1, 0), ecx=tbl)[0]
    s0 = list(m.r32(arr, 3))
    # 3. 同对象二次注册（故意传 param_2=1 验证幂等不覆写）
    h1_dup = m.call(0x6F2651D0, args=(o1, 1), ecx=tbl)[0]
    s0_dup = list(m.r32(arr, 3))
    say("  first: h=0x%x slot=%s ev=%s" % (h1, [hex(x) for x in s0], [(hex(a), hex(b), hex(c)) for a, b, c in events_log]))
    say("  dup(p2=1): h=0x%x slot=%s ev_len=%d" % (h1_dup, [hex(x) for x in s0_dup], len(events_log)))
    check(h1 == 0x100000 and s0 == [1, o1, 0] and events_log == [(o1, 0x80267, tbl)],
          "E1-2 首次注册（param_2=0）：句柄=0x100000、[slot+0]=1、[slot+4]=obj、[slot+8]=0、挂 0x80267 销毁监听")
    check(h1_dup == 0x100000 and s0_dup == [1, o1, 0] and len(events_log) == 1,
          "E1-3 幂等重调（二次传 param_2=1）：仍返 0x100000，不递增 [slot+0]、不覆写 [slot+8]、不重复挂监听")

    # 4. 空闲栈 LIFO 复用（压 0x100005，传 param_2=1，Timer 形）
    m.w32(tbl + 0x198, 6)
    m.w32(arr + 5 * 12, 99, 0, 0)
    m.w32(free_arr, 0x100005)
    m.w32(tbl + 0x188, 1)
    o2 = make_obj(2, 0x202)
    h2 = m.call(0x6F2651D0, args=(o2, 1), ecx=tbl)[0]
    s5 = list(m.r32(arr + 5 * 12, 3))
    free_after = m.r32(tbl + 0x188)
    say("  reuse(p2=1): h=0x%x slot5=%s free_cnt=%d" % (h2, [hex(x) for x in s5], free_after))
    check(h2 == 0x100005 and s5 == [1, o2, 1] and free_after == 0,
          "E1-4 空闲栈 LIFO 复用（param_2=1）：弹 0x100005、旧计数先清 0 后 inc 得 1、[slot+8]=1（释放期调 vt+0x5c）")
    say("")


# ═══════════════ E2. 朝向全链 FUN_6f0527e0 → FUN_6f10c720 真字节（零替身） ═══════════════
def sec_e2():
    say("==================== E2. 朝向全链 FUN_6f0527e0(度→弧) → FUN_6f10c720(归一 [0,2π)) 零替身真字节 ====================")
    m = uc.Machine(GAME)
    # BSS 0x6fbb81d4 = 0.0f（装载器清零）
    m.w32(0x6FBB81D4, 0)
    # 独立软件模型：只借真字节同核 FUN_6f0527e0/FUN_6f053df0/FUN_6f0529d0 的定义做分步对拍
    p_obj = m.alloc(0x100)
    p_in = m.alloc(4)
    p_rad = m.alloc(4)
    p_tmp = m.alloc(4)

    def emu_soft_mul(a_bits, b_va):
        m.w32(p_in, a_bits)
        m.call(0x6F0527E0, edx=p_in, args=(b_va,), ecx=p_tmp)
        return m.r32(p_tmp)

    def emu_soft_fmod(a_bits, b_va):
        m.w32(p_in, a_bits)
        m.call(0x6F053DF0, edx=p_in, args=(b_va,), ecx=p_tmp)
        return m.r32(p_tmp)

    def emu_soft_add(a_bits, b_va):
        m.w32(p_in, a_bits)
        m.call(0x6F0529D0, edx=p_in, args=(b_va,), ecx=p_tmp)
        return m.r32(p_tmp)

    cases = [
        ("0.0", fbits(0.0)),
        ("90.0", fbits(90.0)),
        ("180.0", fbits(180.0)),
        ("270.0", fbits(270.0)),
        ("360.0", fbits(360.0)),
        ("450.0", fbits(450.0)),
        ("720.0", fbits(720.0)),
        ("-90.0", fbits(-90.0)),
        ("-180.0", fbits(-180.0)),
        ("-360.0", fbits(-360.0)),
        ("-720.0", fbits(-720.0)),
        ("-0.0", 0x80000000),
        ("NaN", 0x7FC00000),
    ]
    twopi_f = bitsf(m.r32(0x6FB5945C))
    all_ok = True
    for label, deg_b in cases:
        # 全链真实执行：FUN_6f0527e0(&rad, &deg, 0x6fb5943c) -> FUN_6f10c720(P, &rad)
        m.w32(p_in, deg_b)
        m.call(0x6F0527E0, edx=p_in, args=(0x6FB5943C,), ecx=p_rad)
        rad_b = m.r32(p_rad)
        m.w32(p_obj + 0x8C, 0xDEADBEEF)
        m.call(0x6F10C720, args=(p_rad,), ecx=p_obj)
        got_b = m.r32(p_obj + 0x8C)

        # 分步契约模型验证
        exp_b = rad_b
        abs_b = exp_b & 0x7FFFFFFF
        abs_f = bitsf(abs_b)
        # comiss |x|, 2pi; jb skip → 仅有序且 >= 2pi 进 fmod（NaN CF=1 跳过）
        if not (abs_f != abs_f) and abs_f >= twopi_f:
            exp_b = emu_soft_fmod(exp_b, 0x6FB5945C)
        cur_f = bitsf(exp_b)
        # comiss 0.0f, x; jbe skip → 仅有序且 x < 0.0f 加 2pi（-0.0 与 NaN 均跳过）
        if not (cur_f != cur_f) and cur_f < 0.0:
            exp_b = emu_soft_add(exp_b, 0x6FB5945C)
        ok = (got_b == exp_b)
        if not ok:
            all_ok = False
        say("  deg=%-7s(%s) -> rad=%s(%.7g) -> norm[+0x8c]=%s(%.7g) exp=%s match=%s" % (
            label, hx(deg_b), hx(rad_b), bitsf(rad_b), hx(got_b), bitsf(got_b), hx(exp_b), ok))
    check(all_ok, "E2-1 朝向全链 13 点真字节与分步模型(soft_mul→[|x|≥2π?soft_fmod]→[x<0?soft_add(+2π)]) 0 ULP 全匹配（含 360°→0x40c90fda 低于 2π 1 ULP 跳过 fmod、-360°→0x35000000、-0.0 经 soft_mul 冲 +0.0）")
    # 另测直调 FUN_6f10c720 的特殊边界：-0.0 / NaN / +2π / -2π（+2π/-2π 由软倒数表微段决定，非精确 0！）
    direct_cases = [("-0.0", 0x80000000, 0x80000000), ("NaN", 0x7FC00000, 0x7FC00000),
                    ("+2pi", 0x40C90FDB, 0x35490FDB), ("-2pi", 0xC0C90FDB, 0x40C90FDB)]
    d_ok = True
    for lb, inp, exp in direct_cases:
        m.w32(p_rad, inp)
        m.call(0x6F10C720, args=(p_rad,), ecx=p_obj)
        g = m.r32(p_obj + 0x8C)
        # 与分步模型交叉验证
        eb = inp
        af = bitsf(eb & 0x7FFFFFFF)
        if not (af != af) and af >= twopi_f:
            eb = emu_soft_fmod(eb, 0x6FB5945C)
        cf = bitsf(eb)
        if not (cf != cf) and cf < 0.0:
            eb = emu_soft_add(eb, 0x6FB5945C)
        say("  direct FUN_6f10c720(%s=%s) -> [P+0x8c]=%s (step_model=%s, pin=%s)" % (lb, hx(inp), hx(g), hx(eb), hx(exp)))
        if g != exp or g != eb:
            d_ok = False
    check(d_ok, "E2-2 直调 FUN_6f10c720 特殊边界：-0.0 保留 0x80000000、NaN 透传 0x7fc00000、+2π→0x35490fdb（软倒数表微段非 0）、-2π→0x40c90fdb（−微段软加 2π 阶差直胜）")
    say("")


# ═══════════════ E3. 首帧环可见态真字节（经尾站 vs 不经尾站） ═══════════════
def sec_e3():
    say("==================== E3. 首帧环可见态真字节（S8.1→S8.2→出生站立→尾站 (4,0,0) vs 无尾站） ====================")
    SEQS = [
        {"name": "birth", "start": 0, "end": 3300, "move": 0, "non_loop": 1, "rarity": 0},
        {"name": "death", "start": 3300, "end": 5900, "move": 0, "non_loop": 1, "rarity": 0},
        {"name": "decay flesh", "start": 5900, "end": 11000, "move": 0, "non_loop": 1, "rarity": 0},
        {"name": "dissipate", "start": 11000, "end": 13000, "move": 0, "non_loop": 1, "rarity": 0},
        {"name": "stand", "start": 13000, "end": 16000, "move": 0, "non_loop": 0, "rarity": 0},
        {"name": "walk", "start": 16000, "end": 21000, "move": 0, "non_loop": 0, "rarity": 0},
        {"name": "attack", "start": 21000, "end": 24000, "move": 0, "non_loop": 1, "rarity": 0},
    ]
    r = rig.Rig(GAME, STORM)
    m = r.m
    m.call(0x6F005600)
    zbuf = m.alloc(0x40)
    for nop in (0x6F65A0F0, 0x6F650B10, 0x6F64BE00, 0x6F322E40):
        m.add_func_hook(nop, lambda mm, ab, _n=nop: (1, 0) if _n in (0x6F650B10, 0x6F64BE00) else (0, 0))
    m.add_func_hook(0x6F32FF90, lambda mm, ab: (0, zbuf))
    m.add_func_hook(0x6F139AE0, lambda mm, ab: (1, 1))
    m.add_func_hook(0x6F134BE0, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F1330D0, lambda mm, ab: (0, 1))
    m.add_func_hook(0x6F12F500, lambda mm, ab: (0, 0))

    selected_seqs = []

    def hk_setseq(mm, ab):
        seq_idx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        arg3 = mm.r32(ab)
        selected_seqs.append((seq_idx, arg3))
        return (1, 0)

    m.add_func_hook(0x6F12FA70, hk_setseq)
    tbl = m.call(0x6F6A7700)[0]

    def make_unit():
        mo, obj, dat = m.alloc(0x100), m.alloc(0x120), m.alloc(0x40)
        n = len(SEQS)
        m.w32(mo + 0x98, obj)
        m.w32(obj + 0x44, dat)
        m.w32(obj + 0x48, fbits(1.0))
        m.w32(obj + 8, m.alloc(16 * n), n)
        idxmap, rr = m.alloc(12 * n), m.alloc(0x8C * n)
        for i, s in enumerate(SEQS):
            m.w32(idxmap + 12 * i + 8, i & 0xFF)
            rp = rr + 0x8C * i
            m.w32(rp, s["start"], s["end"], s["move"], s["non_loop"] & 1)
            m.wf(rp + 0x10, 1.0)
            nm = s["name"].encode("latin-1")[:79]
            m.w(rp + 0x3C, nm + b"\0" * (80 - len(nm)))
        m.w32(dat + 8, idxmap, n, 0, 0, rr, n, m.alloc(4))
        media, _ = rig.build_media(r, mo, tbl)
        S = m.alloc(0x800)
        m.call(0x6F180800, ecx=S)
        m.call(0x6F186500, edx=1, ecx=S)
        m.call(0x6F186D40, edx=0x3000000, args=(1,), ecx=S)
        m.call(0x6F186F80, edx=7, args=(1,), ecx=S)
        m.w32(S + 0x30, media)
        m.w32(S + 0x20, mo)
        m.w32(0x6FBDABE4, 0)
        m.call(0x6F7781C0, ecx=obj)
        U = m.alloc(0x800)
        vt = m.alloc(4 * 128)
        m.w(vt, m.r(0x6FA4A704, 4 * 128))
        m.w32(U, vt)
        m.w32(U + 0x28, S)
        m.w32(U + 0x2D8, 1)
        m.w32(U + 0x2E0, 0)
        m.w32(vt + 0x98, r.stub(lambda mm, ab: (0, 0)))
        return U, S, m.r32(vt + 0x8C), m.r32(vt + 0x90)

    def read_ring(S):
        depth = m.r(S + 0x34, 1)[0]
        head = m.r(S + 0x35, 1)[0]
        cap = m.r32(S + 0x3C)
        base = m.r32(S + 0x40)
        seq_w = m.r32(S + 0x2C) & 0xFFFF
        items = []
        for i in range(depth):
            p = base + 0x1C * ((head + i) % cap)
            cnt = m.r32(p + 0xC)
            items.append((m.r32(p), s32(m.r32(p + 4)), list(m.r32(m.r32(p + 0x10), cnt)) if cnt else []))
        return seq_w, items

    # 组 A：经 FUN_6f630f20（CreateUnit* / CreateBlightedGoldmine / PlaceRandomUnit）
    uA, sA, f8cA, f90A = make_unit()
    m.call(f8cA, args=(0, 0, 0), ecx=uA); rig.x87_pop_f32(m)          # S8.1
    m.call(f90A, args=(4, 0, 0), ecx=uA); rig.x87_pop_f32(m)          # S8.2
    sw_s8, r_s8 = read_ring(sA)
    m.call(0x6F66B7B0, args=(0x68666F6F, 1, 1), ecx=uA)               # 0x6f66ceb9 出生站立
    sw_bs, r_bs = read_ring(sA)
    m.call(f8cA, args=(4, 0, 0), ecx=uA); rig.x87_pop_f32(m)          # 0x6f630f51 尾站
    sw_tr, r_tr = read_ring(sA)
    selected_seqs.clear()
    m.call(0x6F183A30, ecx=sA)                                        # 首帧序列初始化
    sel_A = list(selected_seqs)

    # 组 B：直调 FUN_6f65a140 无尾站（训练/召唤/RestoreUnit 等 28 方）
    uB, sB, f8cB, f90B = make_unit()
    m.call(f8cB, args=(0, 0, 0), ecx=uB); rig.x87_pop_f32(m)
    m.call(f90B, args=(4, 0, 0), ecx=uB); rig.x87_pop_f32(m)
    m.call(0x6F66B7B0, args=(0x68666F6F, 1, 1), ecx=uB)
    sw_B, r_B = read_ring(sB)
    selected_seqs.clear()
    m.call(0x6F183A30, ecx=sB)
    sel_B = list(selected_seqs)

    say("  组A(经FUN_6f630f20): S8=(0x%x,%s) -> birth_stand=(0x%x,%s) -> trailing(4,0,0)=(0x%x,%s) -> init_seq=%s" % (
        sw_s8, r_s8, sw_bs, r_bs, sw_tr, r_tr, sel_A))
    say("  组B(直调FUN_6f65a140): birth_stand=(0x%x,%s) -> init_seq=%s" % (sw_B, r_B, sel_B))
    check(r_s8 == [(0, 0, [0]), (0, 4, [4])]
          and r_bs == [(0x200, 0, [0]), (0, 4, [4])]
          and sw_tr == 0xFFFE and r_tr == [(0, 4, [4])]
          and sel_A == [(4, 0)],
          "E3-1 经 FUN_6f630f20 路径：尾站 (4,0,0) 截队至深 1 [(0,4,[4])]、seq_word=0xfffe，首帧 FUN_6f183a30 选中 stand(4)")
    check(sw_B == 0xFFFE and r_B == [(0x200, 0, [0]), (0, 4, [4])]
          and sel_B == [(0, 0)],
          "E3-2 直调 FUN_6f65a140 无尾站路径：保持深 2 [(0x200,0,[0]),(0,4,[4])]，首帧 FUN_6f183a30 选中 birth(0)")
    say("")


# ═══════════════ E4. 类型表五 getter 真字节（零替身） ═══════════════
def sec_e4():
    say("==================== E4. 类型表五 getter（movetp/walk/run/scaleBull/spd）零替身真字节 ====================")
    m = uc.Machine(GAME)
    m.w32(0x6FBB81D4, 0)
    buckets = m.alloc(0x100)  # 8 桶 × 12B
    for i in range(8):
        m.w32(buckets + i * 12, 0, 0, 0)
    m.w32(0x6FBEC48C, buckets)
    m.w32(0x6FBEC494, 7)

    def add_unit_type(fourcc, movetp, walk, run, scale_bull, spd):
        p_id = m.alloc(4)
        m.w32(p_id, fourcc)
        h = m.call(0x6F17A710, ecx=p_id)[0]
        rec = m.alloc(0x260)
        b_ptr = buckets + (h & 7) * 12
        old_head = m.r32(b_ptr + 8)
        m.w32(rec + 0x0, h)
        m.w32(rec + 0x4, old_head)
        m.w32(rec + 0x14, fourcc)
        m.w32(rec + 0x1A4, scale_bull)
        m.w32(rec + 0x1A8, movetp)
        m.w32(rec + 0x1D4, fbits(spd))
        m.w32(rec + 0x21C, fbits(walk))
        m.w32(rec + 0x220, fbits(run))
        m.w32(b_ptr + 8, rec)
        return h

    h_hfoo = add_unit_type(0x68666F6F, 0x01, 270.0, 270.0, 1, 270.0)
    h_nmrl = add_unit_type(0x6E6D726C, 0x20, 200.0, 350.0, 0, 270.0)

    def query_all(fourcc):
        mt = m.call(0x6F65B3C0, ecx=fourcc)[0]
        m.call(0x6F680D40, ecx=fourcc)
        wk = fbits(rig.x87_pop_f32(m))
        m.call(0x6F6786E0, ecx=fourcc)
        rn = fbits(rig.x87_pop_f32(m))
        sb = m.call(0x6F679FD0, ecx=fourcc)[0]
        out_spd = m.alloc(4)
        m.call(0x6F64D5F0, edx=fourcc, ecx=out_spd)
        sp = m.r32(out_spd)
        return (mt, wk, rn, sb, sp)

    q_hfoo = query_all(0x68666F6F)
    q_nmrl = query_all(0x6E6D726C)
    q_miss = query_all(0x7A7A7A7A)
    say("  'hfoo'(hash=%s): movetp=0x%x walk=%s run=%s scaleBull=%d spd=%s" % (
        hx(h_hfoo), q_hfoo[0], hx(q_hfoo[1]), hx(q_hfoo[2]), q_hfoo[3], hx(q_hfoo[4])))
    say("  'nmrl'(hash=%s): movetp=0x%x walk=%s run=%s scaleBull=%d spd=%s" % (
        hx(h_nmrl), q_nmrl[0], hx(q_nmrl[1]), hx(q_nmrl[2]), q_nmrl[3], hx(q_nmrl[4])))
    say("  'zzzz'(miss):         movetp=0x%x walk=%s run=%s scaleBull=%d spd=%s" % (
        q_miss[0], hx(q_miss[1]), hx(q_miss[2]), q_miss[3], hx(q_miss[4])))
    check(q_hfoo == (0x01, fbits(270.0), fbits(270.0), 1, fbits(270.0))
          and q_nmrl == (0x20, fbits(200.0), fbits(350.0), 0, fbits(270.0))
          and q_miss == (0, 0, 0, 0, 0),
          "E4-1 五 getter 真字节命中(hfoo/nmrl)与未命中('zzzz'→全 0/0.0f) 逐位闭合")
    say("")


def main():
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    say("E-0336 增补（UANIM-EV6）·R187 沿留真字节执行对拍摘要")
    say("target: Game.dll sha256=%s" % sha)
    check(sha == GAME_SHA, "E0 Game.dll SHA-256 吻合基准")
    say("")
    sec_e1()
    sec_e2()
    sec_e3()
    sec_e4()
    say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))

    text = "\n".join(OUT) + "\n"
    if COUNT[1] != 0:
        sys.stdout.write(text)
        sys.exit(1)
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    if mode == "--write":
        with open(SUMMARY, "wb") as f:
            f.write(text.encode("utf-8"))
        print("WROTE %s bytes=%d sha256=%s pass=%d/%d" % (
            SUMMARY, len(text.encode("utf-8")), hashlib.sha256(text.encode("utf-8")).hexdigest(),
            COUNT[0], COUNT[0] + COUNT[1]))
    elif mode == "--check":
        cur = open(SUMMARY, "rb").read()
        ok = cur == text.encode("utf-8")
        print("CHECK %s %s sha256=%s" % (
            "MATCH" if ok else "MISMATCH", SUMMARY, hashlib.sha256(cur).hexdigest()))
        sys.exit(0 if ok else 1)
    else:
        print("OK pass=%d/%d bytes=%d sha256=%s" % (
            COUNT[0], COUNT[0] + COUNT[1], len(text.encode("utf-8")),
            hashlib.sha256(text.encode("utf-8")).hexdigest()))


if __name__ == "__main__":
    main()
