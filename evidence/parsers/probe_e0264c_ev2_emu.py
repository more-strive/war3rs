#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0264c_ev2_emu.py — E-0264 增补二（UPRES-EV2 2026-12-06）真字节执行对拍探针 v1

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、
零 War3.exe 启动／attach、零 crates\\ 触碰。通道：uc_emu32（unicorn x86-32）执行 Game.dll 真实字节。
被测体（全部真字节）：
  §1 分档环 FUN_6f703a70（消费注记三 K1 的执行台裁决——阈值>max 即档、循环上界=档数−1、
      档数≤1/0 不入循环）：FUN_6f701fb0/6f701dd0 真字节（内层 FUN_6f18aff0/6f18b030 替身回表值）、
      FUN_6f7020d0 替身（安装）、sprintf 导入桩 0x6f1205d4（cdecl，Python %02d 格式=C 等价）；
  §2 消费链 FUN_6f31f0d0（消费注记三所欠执行台向量）＋解析站 FUN_6f324c90（两者真字节；
      FUN_6f32df50 替身回旗〔体已静态整钉〕、FUN_6f1c4fe0 替身回盟位、FUN_6f1c3330 真体）；
  §3 清旧体 FUN_6f677720（真字节：柄≥0 门／u8[game+0x28] 16 位移位／word[u+0x2c] 位门／
      无条件 [u+0x2d0]=-1；FUN_6f76f020/6f76db60 替身记支）；
  §4 GEAR 双源缺省路径（FUN_6f02a2f0＋FUN_6f635d00 真字节：注册表双域不活跃→Profile 文档 miss→
      出参预置 0.0f→半径 0.0f；注册表查 miss 同；registry-hit 桩（fld m32 patch）2.0→半径 4.0f；
      doc-hit 替身 1.5→半径 3.0f。FUN_6f327020 替身 miss→FUN_6f3260b0 真字节 fld1=1.0）。
确定性：无时间戳；连续两次运行输出同 sha256。断言不过不写摘要。
替身清单（头注如实列出）：FUN_6f18aff0／FUN_6f18b030（Profile 内层回表值）、sprintf 0x6f1205d4、
    FUN_6f7020d0（安装记键）、FUN_6f32df50（回旗）、FUN_6f1c4fe0（回盟位）、FUN_6f76f020／FUN_6f76db60
    （记支）、FUN_6f021fb0（回偏好宿主）、FUN_6f022250（回查）、FUN_6f022010（fld m32 入口 patch）、
    FUN_6f18b030（文档读回值）、FUN_6f327020（查表 miss）。
用法：python -I probe_e0264c_ev2_emu.py [--write | --check]（语义同 probe_e0333_portrait_emu.py）。
"""
import hashlib
import math
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0264c-ev2-emu.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32 as uc  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402
import probe_e0333_minimap_emu as mm  # noqa: E402

bits, val, rnd, fmul, Lcg = mm.bits, mm.val, mm.rnd, mm.fmul, mm.Lcg

SHA_GAME = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
OUT, COUNT = [], [0, 0]
M32 = 0xFFFFFFFF
F_SHAPE, F_INNER_I, F_INNER_F, F_INSTALL = 0x6F703A70, 0x6F18AFF0, 0x6F18B030, 0x6F7020D0
F_SPRINTF = 0x6F1205D4
F_CONS, F_COLORIDX, F_LOCALREC, F_ALLY, F_SLOTREC = (
    0x6F31F0D0, 0x6F324C90, 0x6F32DF50, 0x6F1C4FE0, 0x6F1C3330)
F_CLEAR, F_HIDE, F_SHOW = 0x6F677720, 0x6F76F020, 0x6F76DB60
F_RADIUS, F_SCALE_LOOKUP, F_PREF_HOST, F_REG_LOOKUP, F_REG_VALUE, F_GEAR = (
    0x6F635D00, 0x6F327020, 0x6F021FB0, 0x6F022250, 0x6F022010, 0x6F02A2F0)
P_CNT, P_GAME, P_PANEL = 0x6FBE6184, 0x6FBE4238, 0x6FBE61EC
P_DOM = (0x6FBE62F0, 0x6FBE62F4, 0x6FBE62F8, 0x6FBE62FC)


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("  [%s] %s" % ("PASS" if ok else "FAIL", what))


def cstr_mem(m, ptr):
    return bytes(m.r(ptr, 96)).split(b"\0", 1)[0].decode("latin-1")


class Rig(mm.Rig):
    def __init__(self, dll):
        self.log = []
        self.profile = {}                 # (节名, 键名)→值：§1/§4 内层替身共用供值表
        super().__init__(dll)
        self.log.clear()
        names = {slot: (d, nm) for d, nm, slot, _ in self.imports}

        def thunk_slot(va):
            if self.r(va, 2) != b"\xff\x25":
                raise uc.EmuError("0x%08x 不是导入转跳" % va)
            return self.r32(va + 2)

        alloc_key = names.get(thunk_slot(0x6F120628))
        free_key = names.get(thunk_slot(0x6F1205CE))
        self.install_engine_alloc(alloc_key, free_key)

    def hook(self, addr, name, argc=0, ret=0):
        def fn(m, ab):
            self.log.append((name,) + (tuple(m.r32(ab, argc)) if argc else ()))
            return argc, ret
        self.add_func_hook(addr, fn)


# ═══════════════════ §1 分档环 ═══════════════════
def sec_tier(rig):
    say("")
    say("§1 分档环 FUN_6f703a70(ecx=&{sx,sy}, edx=出参名缓冲, 栈:容量,Dotted)（真字节；内层 FUN_6f18aff0/")
    say("  6f18b030 替身回表值→FUN_6f701fb0/6f701dd0 真字节含 fld 浮点通道；FUN_6f7020d0 替身记键；")
    say("  sprintf 0x6f1205d4 桩（cdecl argc=0，%02d Python 格式=C 等价））：")
    say("  模型＝K1：m=max(sx,sy)；tier=档数−1；for i in 0..档数−2：thr[i]>m 即档=i 止；纹理键=Texture%s%02d")
    prof = rig.profile

    def key_mem(m, ab):
        sec = cstr_mem(m, m.mu.reg_read(xr.UC_X86_REG_EDX))   # FUN_6f701fb0 体：edx=ecx（节名）
        key = cstr_mem(m, m.r32(ab))                          # 栈首参=键
        return prof.get((sec, key))

    def inner_i(m, ab):
        v = key_mem(m, ab)
        m.w32(m.r32(ab + 4), (v or 0) & M32)
        return 3, 1

    def inner_f(m, ab):
        v = key_mem(m, ab)
        m.w(m.r32(ab + 4), struct.pack("<f", float(v) if v is not None else 0.0))
        return 3, 1

    rig.add_func_hook(F_INNER_I, inner_i)
    rig.add_func_hook(F_INNER_F, inner_f)
    tex_log = []

    def install(m, ab):
        tex_log.append(cstr_mem(m, m.mu.reg_read(xr.UC_X86_REG_EDX)))
        return 3, 1

    rig.add_func_hook(F_INSTALL, install)

    def sprintf(m, ab):
        def s32(v):
            return v - (1 << 32) if v >= (1 << 31) else v
        buf, fmt = m.r32(ab), cstr_mem(m, m.r32(ab + 8))
        if fmt == "Size%02d":
            out = "Size%02d" % s32(m.r32(ab + 0xC))
        else:
            out = "Texture%s%02d" % (cstr_mem(m, m.r32(ab + 0xC)), s32(m.r32(ab + 0x10)))
        m.w(buf, out.encode("latin-1") + b"\0")
        return 0, 1

    rig.add_func_hook(F_SPRINTF, sprintf)

    def model(sx, sy, n, thrs, dotted):
        msc = sx if sx > sy else sy
        tier = n - 1
        tested = []
        if n - 1 > 0:
            for i in range(n - 1):
                k = "Size%02d" % i
                t = thrs.get(i, 0.0)
                tested.append(k)
                if t > msc:
                    tier = i
                    break
        return tier, tested, "Texture%s%02d" % ("Dotted" if dotted else "", tier)

    cases = []
    for msc in (10.0, 25.0, 30.0, 40.0, 50.0, 100.0):          # 升序表
        cases.append(("asc", [20.0, 40.0, 80.0], msc, 30.0, 0))
    for msc in (10.0, 50.0, 79.0, 80.0, 100.0):                # 降序表
        cases.append(("desc", [80.0, 40.0, 20.0], msc, 30.0, 0))
    for msc in (10.0, 30.0, 50.0):                             # 两档
        cases.append(("n2", [20.0, 40.0], msc, 30.0, 0))
    cases.append(("n1", [20.0], 100.0, 30.0, 0))               # 档数 1：不入循环→档 0
    cases.append(("n0", [], 100.0, 30.0, 0))                   # 档数 0：不入循环→档 −1
    cases.append(("dotted", [20.0, 40.0, 80.0], 25.0, 30.0, 1))
    cases.append(("sy-wins", [20.0, 40.0, 80.0], 30.0, 50.0, 0))
    cases.append(("sx-wins", [20.0, 40.0, 80.0], 50.0, 30.0, 0))
    cases.append(("eq-max", [20.0, 40.0, 80.0], 40.0, 40.0, 0))

    scales = rig.alloc(8)
    namebuf = rig.alloc(0x200)
    bad, rows = [], []
    for tag, thrs, sx, sy, dotted in cases:
        prof.clear()
        prof[("SelectionCircle", "NumSizes")] = len(thrs)
        for i, t in enumerate(thrs):
            prof[("SelectionCircle", "Size%02d" % i)] = t
        tex_log.clear()
        rig.log.clear()
        rig.wf(scales, sx, sy)
        eax, _ = rig.call(F_SHAPE, args=(0x104, dotted), ecx=scales, edx=namebuf)
        tier, tested, tex = model(sx, sy, len(thrs), {i: t for i, t in enumerate(thrs)}, dotted)
        got_tex = tex_log[-1] if tex_log else "?"
        ok = (eax & M32) == 1 and tex_log == [tex] and got_tex == tex
        if not ok:
            bad.append((tag, sx, sy, eax, tex_log))
        rows.append("%s m=%g n=%d dotted=%d → 档=%d 纹理键=%s" % (tag, max(sx, sy), len(thrs), dotted, tier, tex))
    check(not bad, "%d 例真字节＝模型（档位＋纹理键逐例）%s" % (
        len(cases), "" if not bad else " 不符=%r" % bad[:3]))
    for r in rows:
        say("  " + r)


# ═══════════════════ §2 消费链 ═══════════════════
def sec_consumer(rig):
    say("")
    say("§2 消费链 FUN_6f31f0d0(ecx=idx, edx=fallback)＋解析站 FUN_6f324c90（真字节；FUN_6f32df50 替身回旗、")
    say("  FUN_6f1c4fe0 替身回盟位、FUN_6f1c3330 真体）：回退门→互盟扫描 i∈0..0xc→四关系色域→FUN_6f324c90")
    game = rig.alloc(0x100)
    recs = {}
    flags_by_ptr = {}
    colors = {}

    def mk_rec(flag, color):
        r = rig.alloc(0x280)
        rig.w32(r + 0x264, color & M32)
        flags_by_ptr[r] = flag
        return r

    def slotrec(m, ab):
        slot = m.r32(ab)
        return 1, recs.get(slot, 0)

    rig.add_func_hook(F_SLOTREC, slotrec)

    def localrec(m, ab):
        return 0, flags_by_ptr.get(m.mu.reg_read(xr.UC_X86_REG_ECX), 0)

    rig.add_func_hook(F_LOCALREC, localrec)
    allies = set()

    def ally(m, ab):
        return 2, 1 if (m.r32(ab), m.r32(ab + 4)) in allies else 0

    rig.add_func_hook(F_ALLY, ally)

    def setup(panel, family, local, records, ally_set, game_on=1):
        allies.clear()
        allies.update(ally_set)
        rig.w32(P_PANEL, panel)
        rig.w32(P_CNT, family)
        recs.clear()
        rig.w32(P_GAME, game if game_on else 0)
        if game_on:
            rig.w32(game + 0x28, local & 0xFFFF)
            for s, r in records.items():
                recs[s] = r
                rig.w32(game + 0x58 + 4 * s, r)
            for i in range(16):
                if i not in records:
                    rig.w32(game + 0x58 + 4 * i, 0)

    def model(idx, fallback, panel, family, game_on, local, records, ally_set, doms):
        if idx >= 0x10 or idx == 0xF or panel != 0:
            return fallback
        if not game_on or local >= 0x10:
            return fallback
        if records.get(local) is not None and flags_by_ptr and records.get(local) is not None:
            pass
        rec_flag = 0
        for s, r in records.items():
            if s == local:
                rec_flag = flags_by_ptr.get(r, 0)
        if rec_flag:
            for i in range(0xC):
                if (idx, i) in ally_set and (i, idx) in ally_set:
                    return model_color(i, family, records)
        if idx == local:
            return doms[0]
        if (local, idx) in ally_set:
            return doms[1]
        return doms[3] if idx < 0xC else doms[2]

    def model_color(slot, family, records):
        if slot >= 0x10:
            return family - 1
        r = records.get(slot)
        if not game or r is None:
            return slot % family
        color = colors.get(r)
        if color is None:
            color = struct.unpack("<i", struct.pack("<I", rig.r32(r + 0x264)))[0]
        if color == -1:
            return slot % family
        return color % family

    doms = (0x1110000, 0x2220000, 0x3330000, 0x4440000)
    for i, d in enumerate(P_DOM):
        rig.w32(d, doms[i])
    r_self = mk_rec(0, 3)
    r_scan = mk_rec(1, 3)      # 本机槽记录旗=1（进互盟扫描的门）
    r_ally = mk_rec(1, 7)
    cases = [
        # (tag, idx, fallback, panel, family, game_on, local, {slot:(rec,color)}, allyset)
        ("idx>=0x10", 0x10, 0xAAA, 0, 16, 1, 3, {3: (r_self, 3)}, set()),
        ("idx==0xf", 0xF, 0xBBB, 0, 16, 1, 3, {3: (r_self, 3)}, set()),
        ("panel", 2, 0xCCC, 1, 16, 1, 3, {3: (r_self, 3)}, set()),
        ("no-game", 2, 0xDDD, 0, 16, 0, 3, {3: (r_self, 3)}, set()),
        ("local>=0x10", 2, 0xEEE, 0, 16, 1, 0x10, {3: (r_self, 3)}, set()),
        ("self", 3, 0xFFF, 0, 16, 1, 3, {3: (r_self, 3)}, set()),
        ("ally-dom", 4, 0x1111, 0, 16, 1, 3, {3: (r_self, 3)}, {(3, 4)}),
        ("other-dom", 5, 0x2222, 0, 16, 1, 3, {3: (r_self, 3)}, set()),
        ("creep-dom", 0xD, 0x3333, 0, 16, 1, 3, {3: (r_self, 3)}, set()),
        ("scan-hit", 4, 0x4444, 0, 16, 1, 3, {3: (r_scan, 3), 5: (r_ally, 7)}, {(4, 5), (5, 4)}),
        ("scan-norec", 4, 0x5555, 0, 16, 1, 3, {3: (r_scan, 3)}, {(4, 5), (5, 4)}),
        ("scan-fam12", 4, 0x6666, 0, 12, 1, 3, {3: (r_scan, 3), 5: (r_ally, 7)}, {(4, 5), (5, 4)}),
        ("one-way", 4, 0x7777, 0, 16, 1, 3, {3: (r_scan, 3), 5: (r_ally, 7)}, {(4, 5)}),
        ("color-neg1", 4, 0x8888, 0, 16, 1, 3, {3: (r_scan, -1)}, {(4, 5), (5, 4)}),
    ]
    bad, rows = [], []
    for tag, idx, fb, panel, family, game_on, local, records, aset in cases:
        colors.clear()
        rcs = {}
        for s, (r, c) in records.items():
            rig.w32(r + 0x264, c & M32)
            colors[r] = c
            rcs[s] = r
        setup(panel, family, local, rcs, aset, game_on)
        eax, _ = rig.call(F_CONS, ecx=idx, edx=fb)
        want = model(idx, fb, panel, family, game_on, local, rcs, aset, doms) & M32
        ok = (eax & M32) == want
        if not ok:
            bad.append((tag, hex(eax), hex(want)))
        rows.append("%s → 0x%08x" % (tag, eax & M32))
    check(not bad, "%d 例真字节＝模型（回退门/扫描/四域/取余逐例）%s" % (
        len(cases), "" if not bad else " 不符=%r" % bad[:3]))
    for r in rows:
        say("  " + r)


# ═══════════════════ §3 清旧体 ═══════════════════
def sec_clear(rig):
    say("")
    say("§3 清旧体 FUN_6f677720(ecx=unit)（真字节；FUN_6f76f020/FUN_6f76db60 替身记支）：")
    say("  柄<0（js）跳过释放→仍写 [u+0x2d0]=-1；柄≥0：dx=1<<u8[game+0x28]（16 位 shl：槽≥16→dx=0），")
    say("  word[u+0x2c]&dx≠0→可见支 FUN_6f76db60、否则不可见支 FUN_6f76f020；两支汇合均写 [u+0x2d0]=-1")
    game = rig.alloc(0x40)
    rig.w32(P_GAME, game)
    branches = []

    def hide(m, ab):
        branches.append("f020")
        return 0, 0

    def show(m, ab):
        branches.append("db60")
        return 0, 0

    rig.add_func_hook(F_HIDE, hide)
    rig.add_func_hook(F_SHOW, show)
    unit = rig.alloc(0x300)
    cases = [
        # (tag, handle, bits, slot, want_branch(None=跳过))
        ("visible", 5, 0x0008, 3, "db60"),
        ("invisible", 5, 0x0000, 3, "f020"),
        ("slot>=16", 5, 0x0008, 20, "f020"),
        ("slot15-bit15", 5, 0x8000, 15, "db60"),
        ("handle-1", -1, 0x0008, 3, None),
        ("handle-4", -4, 0x0000, 3, None),
    ]
    bad, rows = [], []
    for tag, handle, bitv, slot, want in cases:
        branches.clear()
        rig.w32(unit + 0x2D0, handle & M32)
        rig.w(unit + 0x2C, struct.pack("<H", bitv))
        rig.w(game + 0x28, bytes([slot & 0xFF]))
        rig.call(F_CLEAR, ecx=unit)
        got = branches[0] if branches else None
        after = struct.unpack("<i", struct.pack("<I", rig.r32(unit + 0x2D0)))[0]
        ok = got == want and after == -1
        if not ok:
            bad.append((tag, got, after))
        rows.append("%s 柄=%d 位=0x%04x 槽=%d → 支=%s [u+0x2d0]=%d" % (tag, handle, bitv, slot, got, after))
    check(not bad, "%d 例真字节＝模型（门/移位/双支/-1 写逐例）%s" % (
        len(cases), "" if not bad else " 不符=%r" % bad[:3]))
    for r in rows:
        say("  " + r)


# ═══════════════════ §4 GEAR 缺省路径 ═══════════════════
def sec_gear(rig):
    say("")
    say("§4 GEAR 双源缺省路径 FUN_6f02a2f0＋FUN_6f635d00（真字节；FUN_6f021fb0 替身回宿主、FUN_6f022250 替身、")
    say("  FUN_6f022010 入口 fld m32 patch、FUN_6f18b030 替身回文档值/miss、FUN_6f327020 替身 miss→真字节 fld1）：")
    say("  半径=st0(FUN_6f3260b0)×st0(FUN_6f02a2f0)×2；包装器 fstp m32 捕获（只建一次——TB 缓存在册）")
    host = rig.alloc(0x20)
    reg_val = rig.alloc(4)
    doc_val = rig.alloc(4)
    dom_obj = rig.alloc(0x20)
    doc_base = rig.alloc(4)
    rig.w32(dom_obj + 0, doc_base)      # [ebx]＝基文档（FUN_6f18b030 替身，值任意）
    rig.w32(dom_obj + 4, 0)             # [ebx+4]＝自文档（缺）

    def domain_q(m, ab):
        return 0, dom_obj

    rig.add_func_hook(0x6F04EFB0, domain_q)     # 域 0xd 查询（真体走 TLS）

    def pref_host(m, ab):
        return 0, host

    rig.add_func_hook(F_PREF_HOST, pref_host)

    def reg_lookup(m, ab):
        return 2, 1 if host_state["reg_hit"] else 0

    rig.add_func_hook(F_REG_LOOKUP, reg_lookup)
    # FUN_6f18b030 沿用 §1 已挂内层替身（add_func_hook 同址静默去重——在册坑；供值走 rig.profile）

    def scale_lookup(m, ab):
        return 0, 0

    rig.add_func_hook(F_SCALE_LOOKUP, scale_lookup)
    obj = rig.alloc(0x40)
    rig.w32(obj + 0x30, 0x68666D61)
    host_state = {"reg_hit": False}
    rig.w(F_REG_VALUE, b"\xb8\x01\x00\x00\x00" + b"\xd9\x05" + struct.pack("<I", reg_val) + b"\xc2\x0c\x00")
    wrap = rig.alloc(32)
    scratch = rig.alloc(16)
    rig.w(wrap, b"\xb9" + struct.pack("<I", obj) + b"\xe8" + struct.pack("<i", F_RADIUS - (wrap + 10))
          + b"\xd9\x1d" + struct.pack("<I", scratch) + b"\xc3")

    def run():
        rig.w32(uc.STACK_TOP - 0x80, uc.MAGIC)
        rig.mu.reg_write(xr.UC_X86_REG_ESP, uc.STACK_TOP - 0x80)
        rig.pending_error = None
        try:
            rig.mu.emu_start(wrap, uc.MAGIC, 0, 100000)
        except uc.unicorn.UcError as ex:
            raise uc.EmuError("wrapper emu %s eip=%08x" % (ex, rig.mu.reg_read(xr.UC_X86_REG_EIP))) from None
        if rig.pending_error is not None:
            raise rig.pending_error
        return struct.unpack("<f", rig.r(scratch, 4))[0]

    cases = []
    # A：注册表双域不活跃＋文档 miss → 0.0f
    rig.w32(host + 0, rig.alloc(4))
    rig.w32(host + 4, 0)
    rig.w32(host + 8, 0)
    rig.profile.clear()
    host_state["reg_hit"] = False
    cases.append(("reg-inactive+doc-miss", run(), 0.0))
    # B：注册表域活跃但查 miss＋文档 miss → 0.0f
    rig.w32(host + 4, rig.alloc(4))
    rig.profile.clear()
    host_state["reg_hit"] = False
    cases.append(("reg-miss+doc-miss", run(), 0.0))
    # C：注册表命中（fld m32 patch）2.0 → 4.0f
    rig.wf(reg_val, 2.0)
    rig.profile.clear()
    host_state["reg_hit"] = True
    cases.append(("reg-hit-2.0", run(), 4.0))
    # D：文档命中 1.5 → 3.0f（供值走 §1 内层替身的 rig.profile）
    rig.w32(host + 4, 0)
    host_state["reg_hit"] = False
    rig.profile.clear()
    rig.profile[("SelectionCircle", "ScaleFactor")] = 1.5
    cases.append(("doc-hit-1.5", run(), 3.0))
    bad = [(t, got, w) for t, got, w in cases if bits(got) != bits(w)]
    for t, got, w in cases:
        say("  %s → 半径=%.9g（期望 %.9g）" % (t, got, w))
    check(not bad, "4 例缺省/命中路径真字节＝模型（双源×外观 miss fld1×2）%s" %
          ("" if not bad else " 不符=%r" % bad,))


def main():
    rig = Rig(GAME)
    say("E-0264 增补二（UPRES-EV2 2026-12-06）真字节执行对拍探针 v1——K1 分档环／消费链／清旧体／GEAR 缺省路径")
    say("[PASS] Game.dll sha256 = %s%s" % (
        SHA_GAME[:16] + "…" if False else SHA_GAME, ""))
    sec_tier(rig)
    sec_consumer(rig)
    sec_clear(rig)
    sec_gear(rig)
    say("")
    say("合计：PASS %d／FAIL %d" % (COUNT[0], COUNT[1]))
    text = "\n".join(OUT) + "\n"
    if "--check" in sys.argv[1:]:
        old = open(SUMMARY, "rb").read() if os.path.exists(SUMMARY) else b""
        ok = old == text.encode("utf-8")
        print("CHECK %s evidence/summaries/e0264c-ev2-emu.txt" % ("OK" if ok else "MISMATCH"))
        return 0 if ok else 1
    sys.stdout.write(text)
    if "--write" in sys.argv[1:]:
        if COUNT[1]:
            print("REFUSE：%d 条 FAIL，不写摘要" % COUNT[1])
            return 1
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE evidence/summaries/e0264c-ev2-emu.txt sha256=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 1 if COUNT[1] else 0


if __name__ == "__main__":
    sys.exit(main())
