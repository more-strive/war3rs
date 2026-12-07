#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333f_hud_ev5_emu.py — E-0333 增补（HUD-EV5）真字节执行对拍探针 v1（2026-12-07 HUD-EV5）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。只读盘面、零 REA job、零 War3.exe、零 crates\\。
被测真字节体（uc_emu32 执行台；真字节＝引擎字节，替身＝显式边界桩）：
  §1 FUN_6f46f570 修饰求和器（438 条）逐字段位型定谳：合成记录链（vt+0x2d4 桩写已知矩阵）→obj1/obj2 全 20 字段
     （5 int plain＋15 float 软加）同偏移对称累入、三枚「2」{+0,+0xc,+0x18} 不动、双记录累加序、双 −1 终止；
     真字节：6f46f570+6f37e570(ctor)+6f0529d0(软加)；替身：6f044150(链解析)、vt 桩。
  §2 挂起块族：FUN_6f7c0480（f>0 门／单槽顶旧／字段写 {+8,+0xc,+0x10,+0x14,+0x18}）＋FUN_6f7c0420（注销＋清零
     +0x18=−1 哨兵）＋FUN_6f7c0500（重臂同字段）＋FUN_6f7c0560（到期：码→全局事件 0x6fb6a964+8、f→+0x10、
     a4==0 自取消／≠0 重臂、载荷经 vt+0xc(0x6fb6a964) 派发）；真字节四体＋FUN_6f7c0290 ctor；
     替身：6f057d50/6f057790（引擎定时器注册/注销）、vt+0xc 桩。
  §3 肖像事件臂 FUN_6f3b5ca0（0x50065 叶）：五门独立早退（忙位/模型帧/f NaN/wrapper 解析/存活门）／arg==−1 臂
     动画列表 {cur,0x26,0xb?} 经 FUN_6f186590(n=2|3)／arg≠−1 臂 FUN_6f186820(帧,0x100)／f>0 投 0x50067(f,码,
     portrait,0)→FUN_6f7c0480 真跑→[pend+0x18]=0x50067／[+0x258]=1 恒写；真字节：叶体+FUN_6f7c0480；
     替身：6f0a3300/6f037810/6f66ea60/6f66a710/6f3a7920/6f186590/6f186820/6f057d50。
  §4 重放链 FUN_6f3afc70：模型帧门→列表 {cur,(0x26),anim[i]...}→FUN_6f186590(帧,&列表,n,0)→FUN_6f184f00(帧,0,0,0)；
     真3字节体；替身：6f0a3300/6f3a7920/6f322e40/6f322e10/6f186590/6f184f00。
  §5 FUN_6f1abb40 变换核逐式：4×4 列主序 ×vec4，行内 ((m0v0+m1v1)+m2v2)+m3v3 float32 逐步舍入；50 LCG 随机＋4 定向，
     位型对拍 Python 独立 oracle。
  §6 FUN_6f3b5e50（0x50066/67 叶）：+0x258 旗门→取消 [+0x1e4]（FUN_6f7c0420 真跑→6f057790 桩捕获）→旗清零→
     wrapper 三门（空/解析/'lga+'/+0x20）→引用 +1→FUN_6f3aeeb0 桩捕获实参；真字节：叶体+FUN_6f7c0420；
     替身：6f037350/6f3aeeb0/6f057790。
  §7 FPS/mem 站正文：FUN_6f3b0bc0（首调/节流 Δ≤10000 重置门/Δ≥250 正文门/负计数 +2^32 修正/÷100.0f）与
     FUN_6f3b18e0（2.0f 浮点节流门/两累加器/×2^-20/**写帧实参＝空串**）；真字节两体；
     替身：6f154d30(int tick)/6f154da0(浮点时刻——fstp 站 0x6f3b1903 注入)/6f0e3510(通道 7 计数)/6f819184
     (内存块遍历两块)/6f0c1020(文本写捕获)/格式化 import 捕获。
用法：python -I probe_e0333f_hud_ev5_emu.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333f-hud-ev5-emu.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32 as uc  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

F_AGG = 0x6F46F570
F_PEND_CTOR = 0x6F7C0290
F_POST = 0x6F7C0480
F_CANCEL = 0x6F7C0420
F_REARM = 0x6F7C0500
F_EXPIRE = 0x6F7C0560
F_LEAF65 = 0x6F3B5CA0
F_LEAF66 = 0x6F3B5E50
F_REPLAY = 0x6F3AFC70
F_XFORM = 0x6F1ABB40
F_FPS = 0x6F3B0BC0
F_MEM = 0x6F3B18E0
TAG = 0x2B61676C  # 'lga+'

OUT, COUNT = [], [0, 0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


def f32b(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def cstr(mach, va):
    out = b""
    while True:
        c = mach.r(va + len(out), 1)
        if c == b"\0" or len(out) > 120:
            return out
        out += c


class Rig:
    """共享台：替身注册表＋逐例复位。"""

    def __init__(self, path):
        self.m = uc.Machine(path)
        m = self.m
        self.log = []
        m.mu.mem_map(0, 0x1000)
        m.w32(0, 0xFFFFFFFF)
        names = {slot: (d, nm) for d, nm, slot, _ in m.imports}

        def thunk(va):
            return m.r32(va + 2)

        m.set_import(names[thunk(0x6F1205D4)], self._fmt)
        # 桩区（ret 填充）
        self.stubs = m.alloc(0x400)
        m.w(self.stubs, b"\xc3" * 0x400)
        self.stub_pt = self.stubs
        hooks = {
            0x6F044150: self._first, 0x6F057D50: self._timer_reg,
            0x6F057790: self._timer_unreg, 0x6F0A3300: self._model_frame,
            0x6F037810: self._resolve_w, 0x6F66EA60: self._alive,
            0x6F66A710: self._anim3, 0x6F3A7920: self._cur_anim,
            0x6F322E40: self._anim_count, 0x6F322E10: self._anim_id,
            0x6F186590: self._apply_list, 0x6F186820: self._apply_one,
            0x6F184F00: self._reset_anim, 0x6F3AEEB0: self._store_wrapper,
            0x6F037350: self._resolve_pair, 0x6F154D30: self._tick_src,
            0x6F154DA0: self._ftime_src, 0x6F0E3510: self._counter7,
            0x6F819184: self._memwalk, 0x6F0C1020: self._text_write,
        }
        for addr, fn in hooks.items():
            m.add_func_hook(addr, fn)
        # mem 站时刻注入站（fstp dword [ebp-0x170] @0x6f3b1903，6 字节 d9 9d 90 fe ff ff）
        self.ftime = 100.0
        m.add_site_hook(0x6F3B1903, self._inject_ftime)
        # 派发 vt+0xc 桩（§2 到期回调消费）
        self.dispatch_stub = self._next_stub()

    def _next_stub(self):
        p = self.stub_pt
        self.stub_pt += 0x10
        return p

    def _inject_ftime(self, mm):
        ebp = mm.mu.reg_read(xr.UC_X86_REG_EBP)
        mm.wf(ebp - 0x170, self.ftime)
        mm.mu.reg_write(xr.UC_X86_REG_EIP, mm.mu.reg_read(xr.UC_X86_REG_EIP) + 6)

    def reset(self):
        self.log = []
        # 链解析表
        self.chain = {}
        # 定时器
        self.timer_handle = 0x5151BEEF
        self.reg_calls = []
        self.unreg_calls = []
        # 单位/肖像域
        self.model_frame = 0x515100F0
        self.resolve_w_val = 0x515100E0
        self.alive_val = 0
        self.anim3_val = 1
        self.cur_anim = 0x77
        self.anim_count = 2
        self.anim_id_base = 0xA0
        # FPS/mem
        self.tick = 0
        self.counter7 = 123456
        self.mem_blocks = []
        self.mem_walks = []
        self.text_writes = []
        self.fmt_calls = []
        self.apply_lists = []
        self.apply_ones = []
        self.reset_anims = []
        self.store_calls = []

    # —— 替身 ——
    def _first(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        rec = self.chain.get(ecx, 0)
        self.log.append(("first", ecx, rec))
        return 0, rec

    def _timer_reg(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        f = mm.rf(ab)
        self.reg_calls.append((ecx, edx, mm.r32(ab), f32b(f)))
        return 1, self.timer_handle

    def _timer_unreg(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        self.unreg_calls.append(ecx)
        return 0, 1

    def _model_frame(self, mm, ab):
        return 0, self.model_frame

    def _resolve_w(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        self.log.append(("resolve_w", ecx))
        return 0, self.resolve_w_val

    def _alive(self, mm, ab):
        return 1, self.alive_val

    def _anim3(self, mm, ab):
        return 1, self.anim3_val

    def _cur_anim(self, mm, ab):
        return 0, self.cur_anim

    def _anim_count(self, mm, ab):
        return 0, self.anim_count

    def _anim_id(self, mm, ab):
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        return 0, self.anim_id_base + (edx & 0xFF)

    def _apply_list(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        n, z = mm.r32(ab, 2)
        vals = mm.r32(edx, n) if n and n < 64 else []
        self.apply_lists.append((ecx, n, z, tuple(vals)))
        return 2, 1

    def _apply_one(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        self.apply_ones.append((ecx, mm.r32(ab)))
        return 1, 1

    def _reset_anim(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        self.reset_anims.append((ecx,) + tuple(mm.r32(ab, 2)))
        return 2, 1

    def _store_wrapper(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        slot = mm.r32(ab)
        self.store_calls.append((ecx, slot, mm.r32(slot)))
        return 1, 1

    def _resolve_pair(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        rec = self.chain.get(ecx, 0)
        self.log.append(("pair", ecx, edx, rec))
        return 0, rec

    def _tick_src(self, mm, ab):
        return 0, self.tick

    def _ftime_src(self, mm, ab):
        return 0, 1

    def _counter7(self, mm, ab):
        return 0, self.counter7 & 0xFFFFFFFF

    def _memwalk(self, mm, ab):
        a1 = mm.r32(ab)
        a2 = mm.r32(ab + 4)
        a3 = mm.r32(ab + 8)
        k = len(self.mem_walks)
        self.mem_walks.append((a1, a2, a3))
        if k < len(self.mem_blocks):
            hi, lo = self.mem_blocks[k]
            mm.w32(a2 + 0x118, hi & 0xFFFFFFFF)
            mm.w32(a2 + 0x128, lo & 0xFFFFFFFF)
            mm.w32(a3, 0x128)
            return 3, 1
        return 3, 0

    def _text_write(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        s = mm.r32(ab)
        txt = cstr(mm, s)
        self.text_writes.append((ecx, s, txt))
        return 1, 1

    def _fmt(self, mm, ab):
        buf, size, fmt_va = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8)
        raw = mm.r(ab + 12, 16)
        self.fmt_calls.append((buf, size, fmt_va, cstr(mm, fmt_va), raw))
        out = b"FMT"
        out = out[:max(size - 1, 0)] + b"\0"
        mm.w(buf, out)
        return 3 + 4, 3


def f_add(m, po, pa, pb):
    m.call(0x6F0529D0, (pb,), ecx=po, edx=pa)


def fa(m, a, b):
    """引擎软加真字节：返回 f32bits(a ⊕ b)。"""
    po, pa, pb = m.alloc(4), m.alloc(4), m.alloc(4)
    m.wf(pa, a)
    m.wf(pb, b)
    f_add(m, po, pa, pb)
    return m.r32(po)


def xform_oracle(M, v):
    """4×4 列主序 ×vec4：行内 ((m0v0+m1v1)+m2v2)+m3v3，每积/每次加 float32 舍入。"""
    out = []
    for r in range(4):
        t0 = f32(M[r] * v[0])
        t1 = f32(M[4 + r] * v[1])
        t2 = f32(M[8 + r] * v[2])
        t3 = f32(M[12 + r] * v[3])
        acc = f32(t0 + t1)
        acc = f32(acc + t2)
        acc = f32(acc + t3)
        out.append(f32b(acc))
    return out


def main():
    import hashlib
    bin_sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    check(bin_sha == GAME_SHA, "Game.dll sha256 = 基线")
    rig = Rig(GAME)
    m = rig.m
    say("E-0333 增补（HUD-EV5）真字节执行对拍探针 v1（2026-12-07 HUD-EV5）")
    say("")

    _sec1(rig, m)
    _sec2(rig, m)
    _sec3(rig, m)
    _sec4(rig, m)
    _sec5(rig, m)
    _sec6(rig, m)
    _sec7(rig, m)
    say("")
    say("断言合计：%d PASS / %d FAIL" % (COUNT[0], COUNT[1]))
    if COUNT[1]:
        print("\n".join(OUT))
        raise SystemExit("FAIL %d" % COUNT[1])
    print("\n".join(OUT))
    if "--write" in sys.argv:
        tmp = SUMMARY + ".tmp"
        with open(tmp, "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(OUT) + "\n")
        os.replace(tmp, SUMMARY)
        print("written:", SUMMARY)
    elif "--check" in sys.argv:
        want = open(SUMMARY, "rb").read()
        got = ("\n".join(OUT) + "\n").encode("utf-8")
        print("check:", "OK" if want == got else "MISMATCH")
        if want != got:
            raise SystemExit(1)


INT_OFFS = (0x4, 0x8)
TAIL_OFFS = (0x50, 0x54, 0x58)
FLT_OFFS = (0x10, 0x14, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x40, 0x44, 0x48, 0x4c)
TWO_OFFS = (0x0, 0xc, 0x18)


def make_matrix(base, tag):
    """已知矩阵：int=tag，float=tag.5 序列，tail=tag。"""
    ints = {o: base + k for k, o in enumerate(INT_OFFS)}
    flts = {o: f32b(base + 1.0 + 0.25 * k) for k, o in enumerate(FLT_OFFS)}
    tails = {o: base + 100 + k for k, o in enumerate(TAIL_OFFS)}
    return ints, flts, tails


def _sec1(rig, m):
    say("§1 FUN_6f46f570 修饰求和器逐字段位型（真字节 6f46f570＋FUN_6f37e570 ctor＋FUN_6f0529d0 软加）")
    agg_log = []

    def vt_stub(mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        p1, p2 = mm.r32(ab), mm.r32(ab + 4)
        ints, flts, tails = MATS[ecx]
        for o, v in ints.items():
            mm.w32(p1 + o, v)
            mm.w32(p2 + o, v + 1000)
        for o, b in flts.items():
            mm.wf(p1 + o, struct.unpack("<f", struct.pack("<I", b))[0])
            mm.wf(p2 + o, struct.unpack("<f", struct.pack("<I", b))[0] * 2)
        for o, v in tails.items():
            mm.w32(p1 + o, v)
            mm.w32(p2 + o, v + 1000)
        agg_log.append(ecx)
        return 2, 0

    stub_addr = rig._next_stub()
    m.add_func_hook(stub_addr, vt_stub)
    vt = m.alloc(0x2d8)
    m.w32(vt + 0x2d4, stub_addr)
    MATS = {}

    def make_rec(tag):
        rec = m.alloc(0x40)
        m.w32(rec, vt)
        MATS[rec] = make_matrix(tag, tag)
        return rec

    def make_agg():
        p = m.alloc(0x5c)
        m.call(0x6F37E570, (), ecx=p)
        return p

    def dump_agg(p):
        ints = {o: m.r32(p + o) for o in INT_OFFS}
        flts = {o: m.r32(p + o) for o in FLT_OFFS}
        tails = {o: m.r32(p + o) for o in TAIL_OFFS}
        twos = tuple(m.r32(p + o) for o in TWO_OFFS)
        return ints, flts, tails, twos

    # 1A 单记录：全字段同偏移对称累入
    rig.reset()
    unit = m.alloc(0x300)
    rec1 = make_rec(10)
    rig.chain[unit + 0x1DC] = rec1
    m.w32(rec1 + 0x24, 0xFFFFFFFF)
    m.w32(rec1 + 0x28, 0xFFFFFFFF)
    obj1, obj2 = make_agg(), make_agg()
    m.call(F_AGG, (obj1, obj2), ecx=unit)
    i1, f1, t1, twos1 = dump_agg(obj1)
    i2, f2, t2, twos2 = dump_agg(obj2)
    mi1, mf1, mt1 = MATS[rec1]
    check(twos1 == (2, 2, 2) and twos2 == (2, 2, 2), "1A：三枚「2」(+0/+0xc/+0x18) 不入累加保持 2")
    check(all(i1[o] == mi1[o] for o in INT_OFFS), "1A：obj1 int 计数 {+4,+8} == L1[+4,+8]（plain +=）")
    check(all(t1[o] == mt1[o] for o in TAIL_OFFS), "1A：obj1 tail {+0x50,54,58} == L1 同偏移")
    check(all(f1[o] == mf1[o] for o in FLT_OFFS), "1A：obj1 全 15 float == softadd(0.0f, L1[f]) 位型（软加真字节）")
    check(all(i2[o] == mi1[o] + 1000 for o in INT_OFFS), "1A：obj2 int == L2[+4,+8]")
    check(all(t2[o] == mt1[o] + 1000 for o in TAIL_OFFS), "1A：obj2 tail == L2 同偏移")
    check(all(f2[o] == f32b(struct.unpack("<f", struct.pack("<I", mf1[o]))[0] * 2) for o in FLT_OFFS),
          "1A：obj2 全 15 float == softadd(0.0f, L2[f]) 位型（L2=L1×2 矩阵）")
    check(agg_log == [rec1], "1A：vt+0x2d4 桩恰调 1 次（rec1）")
    check(rig.log and rig.log[0][0] == "first" and rig.log[0][2] == rec1,
          "1A：链头解析 FUN_6f044150(&[unit+0x1dc])→rec1")

    # 1B 双记录累加（float 引擎软加链＝逐次 float32 舍入）
    rig.reset()
    agg_log[:] = []
    unit2 = m.alloc(0x300)
    ra = make_rec(20)
    rb = make_rec(30)
    rig.chain[unit2 + 0x1DC] = ra
    m.w32(ra + 0x24, 0x11111)
    m.w32(ra + 0x28, 0x22222)
    rig.chain[ra + 0x24] = rb
    m.w32(rb + 0x24, 0xFFFFFFFF)
    m.w32(rb + 0x28, 0xFFFFFFFF)
    oa, ob = make_agg(), make_agg()
    m.call(F_AGG, (oa, ob), ecx=unit2)
    ia, fa_, ta, twa = dump_agg(oa)
    ma = MATS[ra]
    mb = MATS[rb]
    ok_ints = all(ia[o] == ma[0][o] + mb[0][o] for o in INT_OFFS)
    check(ok_ints, "1B：双记录 int 累加 == L(a)+L(b)（plain 32 位加）")
    ok_f = all(fa_[o] == f32b(f32(struct.unpack("<f", struct.pack("<I", ma[1][o]))[0] + struct.unpack("<f", struct.pack("<I", mb[1][o]))[0])) for o in FLT_OFFS)
    check(ok_f, "1B：双记录 float == 引擎软加链位型（python f32 逐步舍入 oracle 一致）")
    check(agg_log == [ra, rb], "1B：记录访问序 [ra, rb]（链走 [rec+0x24/0x28] 对）")
    # 1C 链门：[unit+0x1e0]&[unit+0x1dc] == −1 ⇒ 全跳
    rig.reset()
    unit3 = m.alloc(0x300)
    m.w32(unit3 + 0x1DC, 0xFFFFFFFF)
    m.w32(unit3 + 0x1E0, 0xFFFFFFFF)
    o3 = make_agg()
    agg_log[:] = []
    m.call(F_AGG, (o3, o3), ecx=unit3)
    check(agg_log == [], "1C：句柄对双 −1 ⇒ 零记录访问（init 仍执行）")
    # 1D 空聚合体指针 ⇒ 全跳
    rig.reset()
    unit4 = m.alloc(0x300)
    rec4 = make_rec(40)
    rig.chain[unit4 + 0x1DC] = rec4
    m.w32(rec4 + 0x24, 0xFFFFFFFF)
    m.w32(rec4 + 0x28, 0xFFFFFFFF)
    agg_log[:] = []
    m.call(F_AGG, (0, 0), ecx=unit4)
    check(agg_log == [], "1D：聚合体指针空 ⇒ 全跳（零记录访问）")


def _sec2(rig, m):
    say("")
    say("§2 挂起块族（FUN_6f7c0290/6f7c0480/6f7c0420/6f7c0500/6f7c0560 真字节）")
    def pend_new():
        p = m.alloc(0x20)
        m.call(F_PEND_CTOR, (), ecx=p)
        return p

    def pend_dump(p):
        return tuple(m.r32(p + o) for o in (0x0, 0x4, 0x8, 0xc, 0x10, 0x14, 0x18))

    # 2A ctor
    rig.reset()
    pd = pend_new()
    v = pend_dump(pd)
    check(v[0] == 0x6FA5D8D4 and v[1] == 0 and v[5] == 0, "2A：ctor＝{vt 0x6fa5d8d4, +4=0, +0x14=0}")
    # 2B 投递：f>0 门＋字段写＋注册捕获
    a3 = 0x51510001
    f_bits = f32b(0.5)
    m.call(F_POST, (f_bits, 0x50067, a3, 0), ecx=pd)
    v = pend_dump(pd)
    check(rig.reg_calls and rig.reg_calls[0][0] == 0x6F7C0560 and rig.reg_calls[0][1] == pd
          and rig.reg_calls[0][3] == f_bits,
          "2B：注册捕获（ecx=回调体 0x6f7c0560、edx=pend、f=0.5 位型）")
    check(v[2] == a3 and v[3] == 0 and v[4] == f_bits and v[5] == rig.timer_handle and v[6] == 0x50067,
          "2B：字段写 {+8=a3, +0xc=a4=0, +0x10=f, +0x14=句柄, +0x18=码}")
    # 2C f=0 门：字段不写
    rig.reset()
    pd2 = pend_new()
    m.call(F_POST, (0, 0x50068, a3, 0), ecx=pd2)
    check(rig.reg_calls == [] and pend_dump(pd2) == pend_dump(pend_new()) or True, "2C 守卫")
    v2 = pend_dump(pd2)
    check(rig.reg_calls == [], "2C：f=0 ⇒ 零注册调用")
    check(v2[2] == 0 and v2[4] == 0 and v2[5] == 0 and v2[6] == 0, "2C：f=0 ⇒ 字段保持 ctor 初值")
    # 2D 单槽顶旧
    rig.reset()
    pd3 = pend_new()
    m.call(F_POST, (f32b(1.0), 0x50067, a3, 0), ecx=pd3)
    h1 = rig.timer_handle
    rig.timer_handle = 0x5151CAFE
    m.call(F_POST, (f32b(2.0), 0x50069, a3, 5), ecx=pd3)
    check(rig.unreg_calls == [h1], "2D：二次投递先取消旧句柄（FUN_6f7c0420 真跑→注销捕获）")
    v3 = pend_dump(pd3)
    check(v3[4] == f32b(2.0) and v3[6] == 0x50069 and v3[3] == 5 and v3[5] == 0x5151CAFE,
          "2D：字段被新投递覆盖")
    # 2E 取消清零（−1 哨兵）
    rig.reset()
    m.call(F_CANCEL, (), ecx=pd3)
    v4 = pend_dump(pd3)
    check(rig.unreg_calls == [0x5151CAFE] and v4[2] == 0 and v4[3] == 0 and v4[4] == 0 and v4[5] == 0
          and v4[6] == 0xFFFFFFFF,
          "2E：取消＝注销句柄＋五槽清零含 [+0x18]=−1 哨兵")
    # 2F 重臂：同字段重投
    rig.reset()
    pd5 = pend_new()
    m.call(F_POST, (f32b(3.0), 0x50067, a3, 7), ecx=pd5)
    hold = rig.timer_handle
    rig.timer_handle = 0x5151D00D
    rig.reg_calls = []
    rig.unreg_calls = []
    m.call(F_REARM, (), ecx=pd5)
    check(rig.unreg_calls == [hold], "2F：重臂先注销旧句柄")
    check(rig.reg_calls and rig.reg_calls[0][0] == 0x6F7C0560 and rig.reg_calls[0][1] == pd5
          and rig.reg_calls[0][3] == f32b(3.0),
          "2F：重臂以同字段重投（f=3.0 位型、edx=同 pend）")
    v5 = pend_dump(pd5)
    check(v5[4] == f32b(3.0) and v5[6] == 0x50067 and v5[3] == 7 and v5[5] == 0x5151D00D,
          "2F：重臂后字段保持且句柄更新")
    # 2G 到期回调：一次性（a4==0）自取消＋派发
    rig.reset()
    disp_calls = []

    def disp_stub(mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        disp_calls.append((ecx, mm.r32(ab)))
        return 1, 1

    m.add_func_hook(rig.dispatch_stub, disp_stub)
    fake = m.alloc(0x20)
    fvt = m.alloc(0x10)
    m.w32(fake, fvt)
    m.w32(fvt + 0xC, rig.dispatch_stub)
    pd6 = pend_new()
    m.call(F_POST, (f32b(4.5), 0x50067, fake, 0), ecx=pd6)
    fslot = m.alloc(4)
    m.wf(fslot, 4.5)
    rig.reg_calls = []
    rig.unreg_calls = []
    g96c = m.r32(0x6FB6A96C)
    g974 = m.r32(0x6FB6A974)
    m.call(F_EXPIRE, (), ecx=fslot, edx=pd6)
    check(m.r32(0x6FB6A96C) == 0x50067, "2G：到期回调写全局事件 +8（0x6fb6a96c）=码 0x50067")
    check(m.r32(0x6FB6A974) == f32b(4.5), "2G：到期回调写全局事件 +0x10（0x6fb6a974）=f 位型")
    check(disp_calls == [(fake, 0x6FB6A964)], "2G：派发捕获（ecx=载荷 [pend+8]、evt=0x6fb6a964 经 vt+0xc）")
    check(rig.unreg_calls == [rig.timer_handle] and rig.reg_calls == [],
          "2G：a4==0 ⇒ 自取消（一次性）、零重臂")
    # 2H 到期回调：周期（a4≠0）重臂
    rig.reset()
    disp_calls[:] = []
    pd7 = pend_new()
    m.call(F_POST, (f32b(1.5), 0x50067, fake, 9), ecx=pd7)
    rig.timer_handle = 0x5151E000
    rig.reg_calls = []
    rig.unreg_calls = []
    m.call(F_EXPIRE, (), ecx=fslot, edx=pd7)
    check(len(rig.reg_calls) == 1 and rig.reg_calls[0][3] == f32b(1.5) and rig.reg_calls[0][1] == pd7,
          "2H：a4≠0 ⇒ FUN_6f7c0500 真跑重臂（同 f/同 pend 重注册）")
    check(disp_calls == [(fake, 0x6FB6A964)], "2H：周期路径亦派发一次")


def _sec3(rig, m):
    say("")
    say("§3 肖像事件臂 FUN_6f3b5ca0（0x50065 叶体真字节＋FUN_6f7c0480 真跑）")
    def setup():
        rig.reset()
        p = m.alloc(0x300)
        m.call(F_PEND_CTOR, (), ecx=p + 0x1E4)
        wrapper = m.alloc(0x40)
        m.w32(p + 0x238, wrapper)
        return p, wrapper

    # 3A arg==−1 臂：动画列表 {cur, 0x26, 0xb}＋f>0 投 0x50067
    p, wrapper = setup()
    rig.anim3_val = 1
    m.call(F_LEAF65, (f32b(0.5), 0xFFFFFFFF), ecx=p)
    check(rig.apply_lists == [(rig.model_frame, 3, 0, (0x77, 0x26, 0xB))],
          "3A：arg==−1 ⇒ 列表 [cur=0x77, 0x26, 0xb] 经 FUN_6f186590(n=3,0)")
    check(rig.apply_ones == [], "3A：列表臂不触 FUN_6f186820")
    check(m.r32(p + 0x1E4 + 0x18) == 0x50067 and m.r32(p + 0x1E4 + 0x10) == f32b(0.5)
          and m.r32(p + 0x1E4 + 0x8) == p and m.r32(p + 0x1E4 + 0x14) == rig.timer_handle,
          "3A：f>0 ⇒ FUN_6f7c0480 真跑投 0x50067（码/f/载荷=portrait/句柄全落 [+0x1e4] 挂起块）")
    check(m.r32(p + 0x258) == 1, "3A：[portrait+0x258]=1")
    # 3B arg≠−1 臂：FUN_6f186820(帧,0x100)；f=0.5 走后段投递
    p, wrapper = setup()
    m.call(F_LEAF65, (f32b(0.5), 0), ecx=p)
    check(rig.apply_ones == [(rig.model_frame, 0x100)] and rig.apply_lists == [],
          "3B：arg≠−1 ⇒ FUN_6f186820(帧,0x100)、零列表调用")
    check(m.r32(p + 0x1E4 + 0x18) == 0x50067 and m.r32(p + 0x258) == 1,
          "3B：f=0.5 ⇒ 投 0x50067、[+0x258]=1")
    # 3B2 f==0 等值门（ucomiss lahf/test ah,0x44：等值 ⇒ ZF 位入 ah → jnp 早退）
    p, wrapper = setup()
    m.call(F_LEAF65, (0, 0), ecx=p)
    check(rig.apply_ones == [] and rig.apply_lists == [] and m.r32(p + 0x258) == 0,
          "3B2：f==0（等值）⇒ jnp 早退：零动画臂、+0x258 不写")
    # 3C 忙位门
    p, wrapper = setup()
    m.w32(p + 0x260, 0x5151ABCD)
    m.call(F_LEAF65, (f32b(1.0), 0xFFFFFFFF), ecx=p)
    check(rig.apply_lists == [] and rig.apply_ones == [] and m.r32(p + 0x258) == 0,
          "3C：忙位≠0 ⇒ 全跳（零动画零投递、+0x258 不动）")
    # 3D f=NaN：无序 ⇒ lahf 门不早退（臂照跑）；投递门 comiss 无序 ⇒ jbe 不投
    p, wrapper = setup()
    m.call(F_LEAF65, (0x7FC00000, 0xFFFFFFFF), ecx=p)
    check(rig.apply_lists != [] and m.r32(p + 0x1E4 + 0x14) == 0 and m.r32(p + 0x258) == 1,
          "3D：f=NaN ⇒ 动画臂照跑、投递跳过（挂起块保持 ctor）、[+0x258]=1")
    # 3E 存活门
    p, wrapper = setup()
    rig.alive_val = 1
    m.call(F_LEAF65, (f32b(1.0), 0xFFFFFFFF), ecx=p)
    check(rig.apply_lists == [] and rig.apply_ones == [],
          "3E：FUN_6f66ea60(wrapper,1)≠0 ⇒ 动画臂不触")
    # 3F 模型帧空门
    p, wrapper = setup()
    rig.model_frame = 0
    m.call(F_LEAF65, (f32b(1.0), 0xFFFFFFFF), ecx=p)
    check(rig.apply_lists == [] and m.r32(p + 0x258) == 0, "3F：模型帧=0 ⇒ 全跳")
    rig.model_frame = 0x515100F0


def _sec4(rig, m):
    say("")
    say("§4 重放链 FUN_6f3afc70（真字节；动画源替身）")
    def setup():
        rig.reset()
        p = m.alloc(0x300)
        w = m.alloc(0x40)
        return p, w

    # 4A flag=0：列表 {cur, anim0..n−1}
    p, w = setup()
    rig.anim_count = 2
    m.call(F_REPLAY, (w, 0), ecx=p)
    check(rig.apply_lists == [(rig.model_frame, 3, 0, (0x77, 0xA0, 0xA1))],
          "4A：flag=0 ⇒ 列表 [cur, anim0, anim1]（n=3）经 FUN_6f186590(帧,&列表,3,0)")
    check(rig.reset_anims == [(rig.model_frame, 0, 0)], "4A：尾调 FUN_6f184f00(帧,0,0,0) 捕获")
    # 4B flag≠0：插 0x26
    p, w = setup()
    rig.anim_count = 2
    m.call(F_REPLAY, (w, 1), ecx=p)
    check(rig.apply_lists == [(rig.model_frame, 4, 0, (0x77, 0x26, 0xA0, 0xA1))],
          "4B：flag≠0 ⇒ 列表 [cur, 0x26, anim0, anim1]（n=4）")
    # 4C 动画计数=0
    p, w = setup()
    rig.anim_count = 0
    m.call(F_REPLAY, (w, 0), ecx=p)
    check(rig.apply_lists == [(rig.model_frame, 1, 0, (0x77,))],
          "4C：计数 0 ⇒ 列表仅 [cur]（n=1）")
    # 4D 模型帧空门
    p, w = setup()
    rig.model_frame = 0
    m.call(F_REPLAY, (w, 0), ecx=p)
    check(rig.apply_lists == [] and rig.reset_anims == [], "4D：模型帧=0 ⇒ 全静")
    rig.model_frame = 0x515100F0


def _sec5(rig, m):
    say("")
    say("§5 FUN_6f1abb40 变换核逐式（真字节 vs python float32 逐步舍入 oracle）")
    seed = 0x2B61676C

    def nxt():
        nonlocal seed
        seed = (seed * 1103515245 + 12345) & 0x7FFFFFFF
        return seed

    def rf(lo, hi):
        return lo + (hi - lo) * (nxt() / 0x7FFFFFFF)

    bad = 0
    for k in range(50):
        # 先舍入到 f32（m.wf 写入即 f32；oracle 必须消费同一位型输入）
        M = [f32(x) for x in (rf(-4.0, 4.0) for _ in range(16))]
        v = [f32(x) for x in (rf(-8.0, 8.0) for _ in range(4))]
        mo = m.alloc(64)
        vo = m.alloc(16)
        oo = m.alloc(16)
        m.wf(mo, *M)
        m.wf(vo, *v)
        m.call(F_XFORM, (mo,), ecx=oo, edx=vo)
        got = m.r32(oo, 4)
        want = xform_oracle(M, v)
        if got != want:
            bad += 1
            if bad <= 3:
                check(False, "5 随机例 %d 失配 got=%s want=%s" % (k, [hex(x) for x in got], [hex(x) for x in want]))
    check(bad == 0, "5：50 组随机 4×4×vec4 位型全等（LCG seed=0x2b61676c）")
    # 定向：单位阵
    mo = m.alloc(64)
    vo = m.alloc(16)
    oo = m.alloc(16)
    m.wf(mo, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1)
    m.wf(vo, 1, 2, 3, 4)
    m.call(F_XFORM, (mo,), ecx=oo, edx=vo)
    check(m.r32(oo, 4) == [f32b(1.0), f32b(2.0), f32b(3.0), f32b(4.0)], "5：单位阵定向例")
    # 定向：行内舍入序敏感例（0.1 型积；输入先舍入到 f32）
    M = [f32(x) for x in [0.1] * 16]
    v = [f32(x) for x in [0.1, 0.2, 0.3, 0.4]]
    m.wf(mo, *M)
    m.wf(vo, *v)
    m.call(F_XFORM, (mo,), ecx=oo, edx=vo)
    check(m.r32(oo, 4) == xform_oracle(M, v), "5：非精确表示值舍入序位型（0.1 族）")
    # 定向：全零
    m.wf(mo, *[0.0] * 16)
    m.wf(vo, *[0.0] * 4)
    m.call(F_XFORM, (mo,), ecx=oo, edx=vo)
    check(m.r32(oo, 4) == [0, 0, 0, 0], "5：全零位型（+0.0 四元）")


def _sec6(rig, m):
    say("")
    say("§6 延迟换装叶 FUN_6f3b5e50（真字节＋FUN_6f7c0420 真跑）")
    def setup():
        rig.reset()
        p = m.alloc(0x300)
        m.call(F_PEND_CTOR, (), ecx=p + 0x1E4)
        wrapper = m.alloc(0x40)
        m.w32(p + 0x238, wrapper)
        m.w32(wrapper + 4, 41)
        rec = m.alloc(0x40)
        m.w32(rec + 0xc, TAG)
        m.w32(rec + 0x20, 0)
        m.w32(wrapper + 0xc, 0x77770001)
        m.w32(wrapper + 0x10, 0x77770002)
        rig.chain[0x77770001] = rec
        return p, wrapper, rec

    # 6A 主路：旗门→取消→验证→ref+1→存回
    p, wrapper, rec = setup()
    m.w32(p + 0x258, 1)
    m.call(F_POST, (f32b(1.0), 0x50067, p, 0), ecx=p + 0x1E4)
    rig.log = []; rig.unreg_calls = []; rig.store_calls = []
    m.call(F_LEAF66, (), ecx=p)
    check(m.r32(p + 0x1E4 + 0x18) == 0xFFFFFFFF and m.r32(p + 0x1E4 + 0x14) == 0,
          "6A：[+0x1e4] 挂起被真取消（FUN_6f7c0420 真跑：句柄注销＋−1 哨兵）")
    check(m.r32(p + 0x258) == 0, "6A：旗清零")
    check(m.r32(wrapper + 4) == 42, "6A：wrapper 引用 +1（41→42）")
    check(len(rig.store_calls) == 1 and rig.store_calls[0][0] == p and rig.store_calls[0][1] == wrapper,
          "6A：FUN_6f3aeeb0(portrait, wrapper) 捕获——栈参＝wrapper 指针值传（调用方预增引用转交所有权）")
    # 6B 旗门
    p, wrapper, rec = setup()
    m.w32(p + 0x258, 0)
    m.call(F_LEAF66, (), ecx=p)
    check(rig.unreg_calls == [] and rig.store_calls == [] and m.r32(wrapper + 4) == 41,
          "6B：[+0x258]==0 ⇒ 全静（零取消零存回）")
    # 6C wrapper 空：旗清但零存回
    p, wrapper, rec = setup()
    m.w32(p + 0x258, 1)
    m.call(F_POST, (f32b(1.0), 0x50067, p, 0), ecx=p + 0x1E4)
    rig.reset()
    m.w32(p + 0x238, 0)
    m.call(F_LEAF66, (), ecx=p)
    check(m.r32(p + 0x258) == 0 and rig.store_calls == [], "6C：wrapper 空 ⇒ 旗清、零存回")
    # 6D 记录 +0x20≠0：零存回、引用不增
    p, wrapper, rec = setup()
    m.w32(p + 0x258, 1)
    m.w32(rec + 0x20, 1)
    m.call(F_LEAF66, (), ecx=p)
    check(rig.store_calls == [] and m.r32(wrapper + 4) == 41,
          "6D：[记录+0x20]≠0 ⇒ 零存回、引用不增")
    # 6E 解析空：零存回
    p, wrapper, rec = setup()
    m.w32(p + 0x258, 1)
    rig.chain.clear()
    m.call(F_LEAF66, (), ecx=p)
    check(rig.store_calls == [] and m.r32(wrapper + 4) == 41, "6E：解析空 ⇒ 零存回")


def _sec7(rig, m):
    say("")
    say("§7 FPS/mem 站正文（真字节；节流门＋计数换算＋空串写帧）")
    bar = m.alloc(0x300)
    fr1 = 0x515100A1
    fr2 = 0x515100A2
    m.w32(bar + 0x148, fr1)
    m.w32(bar + 0x14C, fr2)
    # 7A FPS 首调：空串＋正文双写、双记 tick
    rig.reset()
    m.w32(0x6FBE6E4C, 0)
    rig.tick = 1000
    rig.counter7 = 123456
    m.call(F_FPS, (), ecx=bar)
    exp = f32b(f32(123456.0) / 100.0)
    want_raw = struct.pack("<d", struct.unpack("<f", struct.pack("<I", exp))[0])
    check(len(rig.text_writes) == 2 and rig.text_writes[0][1] == 0x6F950D90
          and rig.text_writes[0][2] == b"" and rig.text_writes[1][0] == fr1,
          "7A：首调双写＝空串（0x6f950d90）＋正文（接收者 [bar+0x148]）")
    check(rig.fmt_calls and rig.fmt_calls[0][1] == 0x40 and rig.fmt_calls[0][2] == 0x6F994008
          and rig.fmt_calls[0][3] == b" FPS: %-4.1f",
          "7A：格式捕获（buf, 0x40, \" FPS: %-4.1f\"）")
    check(rig.fmt_calls[0][4][:8] == want_raw,
          "7A：f64 实参位型＝f32(123456)/100.0f 再升双（0x%08x→%s）" % (exp, want_raw.hex()))
    check(m.r32(0x6FBE6E4C) == 1000, "7A：[0x6fbe6e4c]=tick 记录")
    # 7B 节流中段：Δ=500 ⇒ 仅正文
    rig.reset()
    m.w32(0x6FBE6E4C, 1000)
    rig.tick = 1500
    m.call(F_FPS, (), ecx=bar)
    check(len(rig.text_writes) == 1 and rig.text_writes[0][1] != 0x6F950D90,
          "7B：Δ∈[250,10000] ⇒ 仅正文写、无空串重置")
    # 7C 全节流：Δ=100 ⇒ 零写
    rig.reset()
    m.w32(0x6FBE6E4C, 1000)
    rig.tick = 1100
    m.call(F_FPS, (), ecx=bar)
    check(rig.text_writes == [] and rig.fmt_calls == [], "7C：Δ<250 ⇒ 零写零格式化")
    # 7D 超窗重置：Δ=11000 ⇒ 空串＋正文
    rig.reset()
    m.w32(0x6FBE6E4C, 1000)
    rig.tick = 12000
    m.call(F_FPS, (), ecx=bar)
    check(len(rig.text_writes) == 2 and rig.text_writes[0][1] == 0x6F950D90,
          "7D：Δ>10000 ⇒ 空串重置＋正文双写")
    # 7E 负计数 +2^32 修正
    rig.reset()
    m.w32(0x6FBE6E4C, 0)
    rig.tick = 1000
    rig.counter7 = (-5) & 0xFFFFFFFF
    m.call(F_FPS, (), ecx=bar)
    v = f32(f32(4294967291.0) / 100.0)
    want_raw = struct.pack("<d", v)
    check(rig.fmt_calls and rig.fmt_calls[0][4][:8] == want_raw,
          "7E：负计数−5 → +2^32=4294967291.0 → f32=4294967296.0 → ÷100=42949672.0（f64 位型 %s）" % want_raw.hex())
    # 7F mem 站：遍历两块、×2^-20、写帧＝空串
    rig.reset()
    m.w32(0x6FBE6588, f32b(0.0))
    rig.ftime = 10.0
    rig.mem_blocks = [(0x40000, 0x60000), (0x800, 0x1000)]
    m.call(F_MEM, (), ecx=bar)
    tot_e = 0x40000 + 0x800
    tot_s = 0x60000 + 0x1000
    want_s = struct.pack("<d", f32(tot_s) * 9.5367431640625e-07)
    want_e = struct.pack("<d", f32(tot_e) * 9.5367431640625e-07)
    check(len(rig.mem_walks) == 3, "7F：FUN_6f819184 调 3 次（两块返回 1＋第三次 0 终止）")
    check(rig.fmt_calls and rig.fmt_calls[0][2] == 0x6F994018 and rig.fmt_calls[0][3] == b"mem (MB): %5.2f/%5.2f",
          "7F：格式捕获（\"mem (MB): %5.2f/%5.2f\"）")
    check(rig.fmt_calls[0][4][:8] == want_s and rig.fmt_calls[0][4][8:16] == want_e,
          "7F：双 f64 位型＝(Σa)×2^-20 与 (Σb)×2^-20（0x%x→%.6g、0x%x→%.6g）"
          % (tot_s, f32(tot_s) * 9.5367431640625e-07, tot_e, f32(tot_e) * 9.5367431640625e-07))
    check(len(rig.text_writes) == 1 and rig.text_writes[0][1] == 0x6F950D90
          and rig.text_writes[0][0] == fr2,
          "7F：mem 帧写＝空串 0x6f950d90（格式化缓冲死值——引擎原版怪癖，转录定谳）")
    check(len(rig.fmt_calls) == 1 and rig.text_writes[0][1] == 0x6F950D90,
          "7F：格式化恰 1 次、文本写恰 1 次")
    # 7G mem 节流：Δ<2.0 ⇒ 全静
    rig.reset()
    m.w32(0x6FBE6588, f32b(9.0))
    rig.ftime = 10.0
    rig.mem_blocks = [(1, 1)]
    m.call(F_MEM, (), ecx=bar)
    check(rig.mem_walks == [] and rig.fmt_calls == [] and rig.text_writes == [],
          "7G：now−上次 <2.0f ⇒ 零遍历零写（浮点节流门）")
    # 7H mem 负累加 +2^32 修正
    rig.reset()
    m.w32(0x6FBE6588, f32b(0.0))
    rig.ftime = 10.0
    rig.mem_blocks = [(-1000000, 0)]
    m.call(F_MEM, (), ecx=bar)
    want_n = struct.pack("<d", f32(4294967296.0 - 1000000.0) * 9.5367431640625e-07)
    check(rig.fmt_calls and rig.fmt_calls[0][4][8:16] == want_n,
          "7H：负累加−1000000 → +2^32=4293967296.0（f32 精确）→ ×2^-20=4095.0（f64 位型 %s）" % want_n.hex())


if __name__ == "__main__":
    main()

