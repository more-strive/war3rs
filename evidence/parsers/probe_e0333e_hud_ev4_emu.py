#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333e_hud_ev4_emu.py — E-0333 增补（HUD-EV4）Q7/Q8 真字节执行对拍探针 v1（2026-12-07 HUD-EV4）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。只读盘面、零 REA job、零 War3.exe、零 crates\\。
被测真字节体：
  §1 FUN_6f0529d0 软加（ecx=&out, edx=&a, 栈参 &b; ret 4）＝*out = a + b（float32 逐位）。
  §2 FUN_6f053510 上取整体（ecx=&out, edx=&in）＝ceil 到整值浮点（|x|<1→+0.0f 经 [0x6fbb81d4]/[0x6fbb81d8]；整数与 ±inf/NaN 恒等；300+ 随机点＋边界对拍 math.ceil 零失配）。
  §3 FUN_6f052f30 截断（ecx=&f）＝float→int 向零截断（_ftol 族）。
  §4 FUN_6f3bb8c0 肖像双条全体：五门独立早退／存活门／缓存去抖／宽门恰等／色段阈等／MP 链（无量化无色写）。
     替身：渲染态对（6f0e3ab0/6f0e3980）、CGameUI 取用（6f34f3a0）、建帧几何字体色站（6f0bfb10/6f0bd8a0/6f0bd960/
     6f0bd7c0/6f0c0c20/6f0c1400/6f0bfa30/6f0bffc0/6f324ad0/6f0c0b40）、文本写（6f0c1020）、测宽（6f0c0580，
     经 fstp 站拦截注入受控宽度）、profile 浮点（6f02a2f0 经 fstp 站拦截）、修饰求和器（6f46f570 写受控加数）、
     MP 读数（6f03ae60/6f03adf0 写受控值）；真字节：6f37e570/6f66ea60/6f0529d0/6f053510/6f052f30/6f398ff0
     （wrapper vt 合成：+0x12c/+0x130 替身单栈参 ret 4 形——与 FUN_6f398ff0 在档契约同形）。
  §5 FUN_6f3a0420 事件分派体：跳转表五臂逐码（忙门 65/66/67、0x50068→清忙位体真跑、0x50069→取消+重放实参）；
     真字节：分派体+FUN_6f3924a0+FUN_6f38f650；替身：6f7c0420/6f0a3a10/6f0bf8d0/6f34f3a0/6f355080/
     6f3b5ca0/6f3b5e50/6f3afc70/6f0aac60。
  §6 FUN_6f3afd10 装载编排全体＋FUN_6f355ef0 触发壳：清肖像→路径→装载链→动画应用→忙位写→两事件投递条件；
     真字节：两体；替身：6f324cd0/6f3b2ce0/6f0a3300/6f7c0480/6f3afd10（触发壳内）/6f3b3370/6f357690/
     6f023e00/6f023ed0。
用法：python -I probe_e0333e_hud_ev4_emu.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333e-hud-ev4-emu.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32 as uc  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

F_ADD = 0x6F0529D0
F_QUANT = 0x6F053510
F_TRUNC = 0x6F052F30
F_BARS = 0x6F3BB8C0
F_DISPATCH = 0x6F3A0420
F_CLEARBUSY = 0x6F3924A0
F_CLEARPORTRAIT = 0x6F38F650
F_ORCH = 0x6F3AFD10
F_SHELL = 0x6F355EF0
TAG = 0x2B61676C  # 'lga+'

OUT, COUNT = [], [0, 0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


def sha(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def f32bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def cstr(mach, va):
    out = b""
    while True:
        c = mach.r(va + len(out), 1)
        if c == b"\0" or len(out) > 200:
            return out
        out += c


def mini_wsprintf(m, ab):
    """Storm #578（0x6f1205d4）：(buf, size, fmt, ...)；只支持字面段＋%u。"""
    buf, size, fmt_va = m.r32(ab), m.r32(ab + 4), m.r32(ab + 8)
    fmt = cstr(m, fmt_va).decode("ascii")
    parts = fmt.split("%u")
    vals = [m.r32(ab + 12 + 4 * k) for k in range(len(parts) - 1)]
    out = b""
    for k, seg in enumerate(parts):
        out += seg.encode("ascii", "replace")
        if k < len(vals):
            out += str(vals[k] & 0xFFFFFFFF).encode("ascii")
    out = out[:max(size - 1, 0)] + b"\0"
    m.w(buf, out)
    return 3 + len(vals), 0


class Rig:
    """§4–§6 共享台：替身注册表＋逐例复位。"""

    def __init__(self, path):
        self.m = uc.Machine(path)
        m = self.m
        self.log = []
        m.mu.mem_map(0, 0x1000)      # 零页：SEH 序言读写 fs:[0]（uc_emu32 FS 基址 0；先例 e0302/e0306b/e0333d）
        m.w32(0, 0xFFFFFFFF)         # SEH 链尾
        names = {slot: (d, nm) for d, nm, slot, _ in m.imports}

        def thunk(va):
            return m.r32(va + 2)

        m.install_engine_alloc(*[names[thunk(v)] for v in (0x6F120628, 0x6F1205CE)])
        m.set_import(names[thunk(0x6F1205D4)], mini_wsprintf)
        # 合成对象
        self.gameui = m.alloc(0x800)
        self.parent = m.alloc(0x40)
        m.w32(self.gameui + 0x428, self.parent)
        self.font = 0x51510F00
        # 替身桩地址（堆内 ret 填充）
        self.stubs = m.alloc(0x100)
        m.w(self.stubs, b"\xc3" * 0x100)
        hooks = {
            0x6F0E3AB0: self._state_save, 0x6F0E3980: self._state_set,
            0x6F34F3A0: self._cgameui, 0x6F0BFB10: self._ctor_render,
            0x6F0BD8A0: self._pass7, 0x6F0BD960: self._pass1, 0x6F0BD7C0: self._pass1,
            0x6F0C0C20: self._pass1, 0x6F0C1400: self._pass1,
            0x6F0BFA30: self._colour, 0x6F0BFFC0: self._pass2,
            0x6F324AD0: self._font, 0x6F0C0B40: self._pass1,
            0x6F02A2F0: self._profile, 0x6F0C1020: self._text,
            0x6F0C0580: self._measure, 0x6F46F570: self._aggregate,
            0x6F03AE60: self._mana_max, 0x6F03ADF0: self._mana_cur,
            0x6F3B5CA0: self._leaf2, 0x6F3B5E50: self._leaf0,
            0x6F7C0420: self._cancel, 0x6F0A3A10: self._store_model,
            0x6F0BF8D0: self._hide, 0x6F355080: self._ui_call,
            0x6F3AFC70: self._apply, 0x6F0AAC60: self._tail,
            0x6F324CD0: self._path, 0x6F3B2CE0: self._loadchain,
            0x6F0A3300: self._model_frame, 0x6F7C0480: self._post,
            0x6F3B3370: self._leaf7, 0x6F357690: self._pass6,
            0x6F023E00: self._pref, 0x6F023ED0: self._pref_set,
            0x6F037810: self._resolve1,
        }
        for addr, fn in hooks.items():
            m.add_func_hook(addr, fn)
        # fstp 站拦截：注入受控值并跳过 fstp m32（6 字节）
        self.font_scale = f32bits(1.0)
        self.width = f32bits(0.05)
        m.add_site_hook(0x6F3BBADF, self._inject(-0x11C, "font_scale", 6))
        m.add_site_hook(0x6F3BBC1C, self._inject(-0x11C, "font_scale", 6))
        m.add_site_hook(0x6F3BBD8B, self._inject(-0x120, "width", 6))
        m.add_site_hook(0x6F3BBF77, self._inject(-0x120, "width", 6))

    def _inject(self, disp, key, skip):
        def fn(mm):
            ebp = mm.mu.reg_read(xr.UC_X86_REG_EBP)
            val = getattr(self, key)
            mm.w32(ebp + disp, val)
            mm.mu.reg_write(xr.UC_X86_REG_EIP, mm.mu.reg_read(xr.UC_X86_REG_EIP) + skip)
        return fn

    def reset(self):
        self.log = []
        self.a_vals = (0.0, 0.0, 0.0, 0.0)   # A+0x38/3c/40/44
        self.b_vals = (0.0, 0.0, 0.0, 0.0)   # B+0x38/3c/40/44
        self.life = 100.0
        self.umax = 200.0
        self.mana_cur = 50.0
        self.mana_max = 100.0

    # —— 替身实现 ——
    def _state_save(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        for k, p in enumerate([ecx, edx, mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8), mm.r32(ab + 12)]):
            mm.wf(p, 1.0)
        self.log.append(("save6", ecx, edx, tuple(mm.r32(ab, 4))))
        return 4, 1

    def _state_set(self, mm, ab):
        self.log.append(("set6", mm.rf(ab, 6)))
        return 6, 1

    def _cgameui(self, mm, ab):
        return 0, self.gameui

    def _ctor_render(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        self.log.append(("ctor_render", mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8), ecx))
        return 3, ecx

    def _pass7(self, mm, ab):
        self.log.append(("anchor", mm.rf(ab, 4), mm.r32(ab + 16), mm.r32(ab + 20), mm.r32(ab + 24)))
        return 7, 1

    def _pass1(self, mm, ab):
        self.log.append(("op1", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab)))
        return 1, 1

    def _pass2(self, mm, ab):
        self.log.append(("op2", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.rf(ab, 2)))
        return 2, 1

    def _pass6(self, mm, ab):
        self.log.append(("op6", mm.rf(ab, 6)))
        return 6, 1

    def _colour(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        self.log.append(("colour", ecx, mm.r32(mm.r32(ab))))
        return 1, 1

    def _font(self, mm, ab):
        self.log.append(("font", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX), mm.rf(ab)))
        return 1, self.font

    def _profile(self, mm, ab):
        self.log.append(("profile", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX)))
        return 1, 0

    def _text(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        buf = mm.r32(ab)
        self.log.append(("text", ecx, buf, cstr(mm, buf)))
        return 1, 1

    def _measure(self, mm, ab):
        return 0, 0

    def _aggregate(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        a_ptr, b_ptr = mm.r32(ab), mm.r32(ab + 4)
        for off, v in zip((0x38, 0x3C, 0x40, 0x44), self.a_vals):
            mm.wf(a_ptr + off, v)
        for off, v in zip((0x38, 0x3C, 0x40, 0x44), self.b_vals):
            mm.wf(b_ptr + off, v)
        self.log.append(("aggregate", ecx, a_ptr, b_ptr, self.a_vals, self.b_vals))
        return 2, 1

    def _mana_max(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        mm.wf(mm.r32(ab), self.mana_max)
        self.log.append(("mana_max", ecx, mm.r32(ab)))
        return 1, 1

    def _mana_cur(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        mm.wf(mm.r32(ab), self.mana_cur)
        self.log.append(("mana_cur", ecx, mm.r32(ab)))
        return 1, 1

    def _leaf2(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        self.log.append(("leaf2", hex(ecx), mm.rf(ab), mm.r32(ab + 4)))
        return 2, 1

    def _leaf0(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        self.log.append(("leaf0", hex(ecx)))
        return 0, 1

    def _cancel(self, mm, ab):
        self.log.append(("cancel", mm.mu.reg_read(xr.UC_X86_REG_ECX)))
        return 0, 1

    def _store_model(self, mm, ab):
        self.log.append(("store_model", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab, 3)))
        return 3, 1

    def _hide(self, mm, ab):
        self.log.append(("hide", mm.mu.reg_read(xr.UC_X86_REG_ECX)))
        return 0, 1

    def _ui_call(self, mm, ab):
        self.log.append(("ui_call", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab)))
        return 1, 1

    def _apply(self, mm, ab):
        self.log.append(("apply", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab), mm.r32(ab + 4)))
        return 2, 1

    def _tail(self, mm, ab):
        self.log.append(("tail", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab)))
        return 1, 1

    def _path(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        self.log.append(("path", ecx))
        return 0, self.ppath

    def _loadchain(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        a0 = mm.r32(ab)
        self.log.append(("loadchain", ecx, cstr(mm, a0) if 0x10000000 <= a0 < 0x10100000 else a0, mm.r32(ab + 4)))
        return 2, 1

    def _model_frame(self, mm, ab):
        self.log.append(("model_frame", mm.mu.reg_read(xr.UC_X86_REG_ECX)))
        return 0, 0

    def _post(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        self.log.append(("post", ecx, mm.rf(ab), mm.r32(ab + 4), mm.r32(ab + 8), mm.r32(ab + 12)))
        return 4, 1

    def _pref(self, mm, ab):
        self.log.append(("pref_get",))
        return 0, self.gameui

    def _leaf7(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        self.log.append(("leaf7", hex(ecx), mm.r32(ab, 4), mm.rf(ab + 16, 2), mm.r32(ab + 24)))
        return 7, 1

    def _resolve1(self, mm, ab):
        """FUN_6f037810 替身：单句柄解析臂用（0x50065/66 臂门）；恒非空。"""
        self.log.append(("resolve1", mm.mu.reg_read(xr.UC_X86_REG_ECX)))
        return 0, mm.mu.reg_read(xr.UC_X86_REG_ECX)

    def _pref_set(self, mm, ab):
        self.log.append(("pref_set", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab), mm.r32(ab + 4)))
        return 2, 1


def setup_case(rig, m, life=100.0, umax=200.0, mana_cur=50.0, mana_max=100.0,
               alive=True, hidden8=False, state20=0, busy=0, tag_dyn=TAG,
               wrapper_hook=None, cache=None, fresh_bars=False, width=0.05,
               a_vals=(0.0, 0.0, 0.0, 0.0), b_vals=(0.0, 0.0, 0.0, 0.0)):
    """布置 §4 一例；返回 (portrait, wrapper)。"""
    rig.reset()
    rig.life, rig.umax, rig.mana_cur, rig.mana_max = life, umax, mana_cur, mana_max
    rig.width = f32bits(width)
    rig.a_vals, rig.b_vals = a_vals, b_vals
    portrait = m.alloc(0x300)
    wrapper = m.alloc(0x300)
    rec = m.alloc(0x40)
    pool = m.alloc(0x40)
    lowt = m.alloc(0x40)
    m.w32(0x6FBE40A8, pool)
    m.w32(pool + 0xC, lowt)
    m.w32(pool + 0x1C, 1)
    m.w32(lowt + 0, 0xFFFFFFFE)
    m.w32(lowt + 4, rec)
    m.w32(rec + 0xC, TAG)
    m.w32(rec + 0x18, tag_dyn)
    m.w32(rec + 0x20, state20)
    vt = m.alloc(0x400)
    m.w32(vt + 0x12C, rig.stubs + 0x10)
    m.w32(vt + 0x130, rig.stubs + 0x20)

    def life_stub(mm, ab):
        out = mm.r32(ab)
        mm.wf(out, rig.life)
        return 1, out

    def max_stub(mm, ab):
        out = mm.r32(ab)
        mm.wf(out, rig.umax)
        return 1, out

    m.add_func_hook(rig.stubs + 0x10, life_stub)
    m.add_func_hook(rig.stubs + 0x20, max_stub)
    m.w32(wrapper, vt)
    m.w32(wrapper + 0xC, 0)            # 句柄（低表 idx0）
    m.w32(wrapper + 0x10, tag_dyn)
    m.w32(wrapper + 0x5C, 0x10000 if alive else 0)
    m.w32(wrapper + 0x20, 8 if hidden8 else 0)
    m.w32(wrapper + 0xB8, 0)
    if wrapper_hook:
        wrapper_hook(wrapper)
    m.w32(portrait + 0x238, wrapper)
    m.w32(portrait + 0x23C, 0)
    if fresh_bars:
        m.w32(portrait + 0x240, 0)
        m.w32(portrait + 0x244, 0)
    else:
        m.w32(portrait + 0x240, 0x51512000)
        m.w32(portrait + 0x244, 0x51512100)
    if cache is None:
        cache = (0, 0, 0, 0)
    m.w32(portrait + 0x248, cache[0])
    m.w32(portrait + 0x24C, cache[1])
    m.w32(portrait + 0x250, cache[2])
    m.w32(portrait + 0x254, cache[3])
    m.w32(portrait + 0x260, busy)
    m.w32(portrait + 0x258, 0)
    return portrait, wrapper, rec


def main():
    check(sha(GAME) == GAME_SHA, "Game.dll sha256 = 基线")
    rig = Rig(GAME)
    m = rig.m
    say("E-0333 增补（HUD-EV4）Q7/Q8 真字节执行对拍探针 v1（替身清单见头注）")
    say("")

    # ── §1 软加 ──
    say("§1 FUN_6f0529d0 软加定谳（out=ecx, a=edx, b=栈参；float32 逐位）")
    po, pa, pb = m.alloc(8), m.alloc(8), m.alloc(8)
    # (a, b, 期望位型, 注)——后三例＝引擎软加对 IEEE 的实现差异（实测登记，非 IEEE 值）
    cases1 = [(6.0, 4.0, 10.0, "常规"), (3.0, 5.0, 8.0, "常规"), (2.5, 4.0, 6.5, "常规"),
              (0.0, 7.0, 7.0, "零路"), (7.0, 0.0, 7.0, "零路"), (1.0, 1.0, 2.0, "常规"),
              (-3.0, 2.0, -1.0, "符号"), (1e6, 1e-3, 1e6, "大差"), (1e20, 10.0, 1e20, "大差"),
              (0.0, -0.0, -0.0, "引擎差异：IEEE (+0)+(−0)=+0，引擎软加回 −0.0"),
              (float("inf"), 1.0, float("inf"), "inf"),
              (float("-inf"), float("inf"), 0.0, "引擎差异：IEEE (−inf)+(+inf)=NaN，引擎软加回 +0.0"),
              (float("nan"), 1.0, float("nan"), "NaN 传播"), (1.0, float("nan"), float("nan"), "NaN 传播")]
    for a, b, want, note in cases1:
        m.w32(pa, f32bits(a))
        m.w32(pb, f32bits(b))
        m.call(F_ADD, (pb,), ecx=po, edx=pa)
        got = m.rf(po)
        ok = struct.pack("<f", got) == struct.pack("<f", want)
        check(ok, "a=%r b=%r → 位型 0x%08x（%s；期望 0x%08x）" % (
            a, b, f32bits(got), note, f32bits(want)))

    # ── §2 上取整 ──
    say("")
    say("§2 FUN_6f053510 上取整体（ecx=&out, edx=&in）＝ceil 到整值浮点；|x|<1 → +0.0f（经 [0x6fbb81d4]/[0x6fbb81d8] 两 BSS 单元）；NaN/±inf/整数恒等")
    po2, pi2 = m.alloc(8), m.alloc(8)
    cases2 = [(0.0, 0.0), (-0.0, 0.0), (0.5, 0.0), (-0.5, 0.0), (0.3, 0.0), (0.9, 0.0),
              (-0.9, 0.0), (1.0, 1.0), (1.2, 2.0), (1.9, 2.0), (-1.2, -1.0), (-1.9, -1.0),
              (-2.5, -2.0), (2.5, 3.0), (7.75, 8.0), (111.5, 112.0), (300.25, 301.0),
              (420.0, 420.0), (1.5, 2.0), (2.0 ** 24, 2.0 ** 24), (1e18, 1e18),
              (float("inf"), float("inf")), (float("-inf"), float("-inf")),
              (float("nan"), float("nan"))]
    import math as _math
    for x, want in cases2:
        m.w32(pi2, f32bits(x))
        eax, _ = m.call(F_QUANT, (), ecx=po2, edx=pi2)
        got = m.rf(po2)
        ok = struct.pack("<f", got) == struct.pack("<f", want)
        check(ok, "in=%r → 位型 0x%08x（ceil 模型 %r 0x%08x；out指针=eax）" % (
            x, f32bits(got), want, f32bits(want)))
    bad = 0
    import random as _random
    rnd = _random.Random(7)
    for _ in range(200):
        x = rnd.uniform(-5000, 5000)
        want = 0.0 if abs(x) < 1 else float(_math.ceil(x))
        m.w32(pi2, f32bits(x))
        m.call(F_QUANT, (), ecx=po2, edx=pi2)
        if struct.pack("<f", m.rf(po2)) != struct.pack("<f", want):
            bad += 1
    check(bad == 0, "§2 随机 200 点对拍 math.ceil 模型失配=%d" % bad)

    # ── §3 截断 ──
    say("")
    say("§3 FUN_6f052f30 截断（ecx=&f；float→int 向零）")
    pf3 = m.alloc(8)
    cases3 = [(0.9, 0), (1.9, 1), (-0.9, 0), (-1.9, -1), (420.0, 420),
              (2147483520.0, 2147483520), (2.0 ** 31, -2147483648),
              (float("inf"), 0), (float("nan"), -2147483648), (300.25, 300)]
    for x, want in cases3:
        m.w32(pf3, f32bits(x))
        got, _ = m.call(F_TRUNC, (), ecx=pf3)
        got = struct.unpack("<i", struct.pack("<I", got))[0]
        check(got == want, "in=%r → %d（期望 %d）" % (x, got, want))

    main2(rig, m)


def kinds(rig):
    return [t[0] for t in rig.log]


def texts(rig):
    return [t[3].decode("ascii", "replace") for t in rig.log if t[0] == "text"]


def colours(rig):
    return [(t[1], t[2]) for t in rig.log if t[0] == "colour"]


def main2(rig, m):
    say("")
    # ── §4 FUN_6f3bb8c0 肖像双条全体向量 ──
    say("§4 FUN_6f3bb8c0 全体向量（替身＝渲染态对/CGameUI/建帧站/文本写/测宽/求和器/MP 读数；真字节＝门/存活/量化/截断/软加/色段/生命比例）")

    # V1 五门逐门独立早退：log 全空
    p, w, rec = setup_case(rig, m, busy=0x1234)
    m.call(F_BARS, (), ecx=p)
    check(rig.log == [], "V1a 忙位≠0（+0x260=0x1234）⇒ 全静（渲染态保存都不到；实测 %r）" % (kinds(rig),))
    p, w, rec = setup_case(rig, m)
    m.w32(p + 0x238, 0)
    m.call(F_BARS, (), ecx=p)
    check(rig.log == [], "V1b wrapper 空 ⇒ 全静")
    p, w, rec = setup_case(rig, m)
    m.w32(w + 0x10, 0xBEEF)  # 句柄对标签与记录不符 ⇒ 解析 0
    m.call(F_BARS, (), ecx=p)
    check(rig.log == [], "V1c 句柄解析空 ⇒ 全静")
    p, w, rec = setup_case(rig, m)
    m.w32(rec + 0xC, 0x11223344)
    m.call(F_BARS, (), ecx=p)
    check(rig.log == [], "V1d 记录标签≠'lga+' ⇒ 全静")
    p, w, rec = setup_case(rig, m, state20=1)
    m.call(F_BARS, (), ecx=p)
    check(rig.log == [], "V1e [记录+0x20]≠0 ⇒ 全静")

    # V2 正常路形状（缓存未初始化）：save6→set6→aggregate→text→colour→mana_max→mana_cur→text
    p, w, rec = setup_case(rig, m, life=200.0, umax=200.0)
    m.call(F_BARS, (), ecx=p)
    ks = kinds(rig)
    check(ks == ["save6", "set6", "aggregate", "text", "colour", "mana_max", "mana_cur", "mana_max", "text", "set6"],
          "V2 正常路替身序列＝save6→set6→aggregate→text→colour→mana_max(门)→mana_cur→mana_max(值)→text→set6(尾恢复)"
          "（实测 %r）" % (ks,))
    check(texts(rig)[0] == "200 / 200", "V2 HP 文本＝「200 / 200」（wsprintf 真格式化；实测 %r）" % (texts(rig),))
    check(texts(rig)[1] == "50 / 100", "V2 MP 文本＝「50 / 100」")
    check(m.r32(p + 0x248) == 200 and m.r32(p + 0x24C) == 200, "V2 HP 缓存写（+0x248/+0x24c＝200/200）")
    check(m.r32(p + 0x250) == 50 and m.r32(p + 0x254) == 100, "V2 MP 缓存写（+0x250/+0x254＝50/100）")
    check(colours(rig) == [(0x51512000, 0xFF00FF00)], "V2 frac=1.0（life==max 恒等路）⇒ HP 色 0xff00ff00（实测 %r）" % (colours(rig),))

    # V3 缓存命中：无文本无色写；缓存仍重写
    p, w, rec = setup_case(rig, m, life=200.0, umax=200.0, cache=(200, 200, 50, 100))
    m.call(F_BARS, (), ecx=p)
    ks = kinds(rig)
    check("text" not in ks and "colour" not in ks and "aggregate" in ks and "mana_max" in ks,
          "V3 缓存两对全等 ⇒ 无文本/无色写（aggregate/mana 读照跑；实测 %r）" % (ks,))
    check(m.r32(p + 0x248) == 200 and m.r32(p + 0x254) == 100, "V3 缓存仍无条件重写")

    # V4 缓存单侧异：文本写
    p, w, rec = setup_case(rig, m, life=200.0, umax=200.0, cache=(200, 199, 50, 100))
    m.call(F_BARS, (), ecx=p)
    check(texts(rig) == ["200 / 200"],
          "V4 HP 上限缓存异 ⇒ HP 文本写（实测 %r）" % (texts(rig),))

    # V5 宽门恰等/两侧
    p, w, rec = setup_case(rig, m, life=200.0, umax=200.0, width=0.078125)
    m.call(F_BARS, (), ecx=p)
    check(texts(rig) == ["200 / 200", "50 / 100"], "V5a 宽=0.078125 恰等（jbe）⇒ 文本保留（实测 %r）" % (texts(rig),))
    p, w, rec = setup_case(rig, m, life=200.0, umax=200.0, width=0.079)
    m.call(F_BARS, (), ecx=p)
    check(texts(rig) == ["200 / 200", "", "50 / 100", ""],
          "V5b 宽>阈 ⇒ 追加置空串（HP/MP 各一；实测 %r）" % (texts(rig),))

    # V6 色段阈等与两端（umax=1.0 使 frac=life·recip(1.0)=life 恒等）
    p, w, rec = setup_case(rig, m, life=0.6000000238418579, umax=1.0)
    m.call(F_BARS, (), ecx=p)
    check(colours(rig)[0][1] == 0xFFFFFF00, "V6a frac==0.6 常量（0x3f19999a）→ comiss 等 ⇒ jbe 臂2→/0.6→G=255 ⇒ 色 0xffffff00（实测 0x%08x）" % colours(rig)[0][1])
    p, w, rec = setup_case(rig, m, life=0.30000001192092896, umax=1.0)
    m.call(F_BARS, (), ecx=p)
    check(colours(rig)[0][1] == 0xFFFF5F00, "V6b frac==0.3 常量 → 臂2b /0.8·255=95.6→95 ⇒ 色 0xffff5f00（实测 0x%08x）" % colours(rig)[0][1])
    p, w, rec = setup_case(rig, m, life=0.0, umax=1.0)
    m.call(F_BARS, (), ecx=p)
    check(colours(rig)[0][1] == 0xFFFF0000, "V6c frac=0.0 → 臂2b G=0 ⇒ 红 0xffff0000（实测 0x%08x）" % colours(rig)[0][1])
    p, w, rec = setup_case(rig, m, life=float("nan"), umax=1.0)
    m.call(F_BARS, (), ecx=p)
    check(colours(rig)[0][1] == 0xFFFF0000, "V6d life NaN → cvttss2si(NaN·255) 低 8 位=0 ⇒ (255,0) 红（实测 0x%08x）" % colours(rig)[0][1])
    p, w, rec = setup_case(rig, m, life=100.0, umax=0.0)
    m.call(F_BARS, (), ecx=p)
    check(colours(rig)[0][1] == 0xFFFF0000, "V6e max=0.0 → 生命比例 0.0f 出口（[0x6fbb81d4] 比较）⇒ 红（实测 0x%08x）" % colours(rig)[0][1])
    p, w, rec = setup_case(rig, m, life=float("inf"), umax=1.0)
    m.call(F_BARS, (), ecx=p)
    check(colours(rig)[0][1] == 0xFF00FF00, "V6f life=inf → R=cvttss2si(255−inf·510)=0x80000000 低 8 位=0 ⇒ (0,255) 绿（实测 0x%08x）" % colours(rig)[0][1])

    # V7 存活门
    p, w, rec = setup_case(rig, m, alive=True, hidden8=True)
    m.call(F_BARS, (), ecx=p)
    ks = kinds(rig)
    check("colour" not in ks and "mana_max" in ks and m.r32(p + 0x248) == 0,
          "V7a 存活∧[+0x20]&8 ⇒ HP 段跳（无色写/缓存不动）但 MP 段照跑（实测 %r）" % (ks,))
    p, w, rec = setup_case(rig, m, alive=False)
    m.call(F_BARS, (), ecx=p)
    check("colour" in kinds(rig), "V7b 亡故（存活门 0）⇒ HP 段照跑")

    # V8 MP 门
    p, w, rec = setup_case(rig, m, mana_max=0.0)
    m.call(F_BARS, (), ecx=p)
    check("mana_cur" not in kinds(rig) and len(texts(rig)) == 1,
          "V8a MP 上限=0.0 ⇒ MP 段全跳（实测 %r／%r）" % (kinds(rig), texts(rig)))
    p, w, rec = setup_case(rig, m, mana_max=float("nan"))
    m.call(F_BARS, (), ecx=p)
    check("mana_cur" not in kinds(rig), "V8b MP 上限 NaN（comiss 无序 jbe）⇒ MP 全跳")

    # V9 修饰加数接线（B/A 槽逐字段）
    p, w, rec = setup_case(rig, m, life=100.0, umax=200.0, mana_cur=50.0, mana_max=100.0,
                           a_vals=(1.5, 0.5, 0.25, 0.125), b_vals=(10.0, 2.0, 100.0, 1.0))
    m.call(F_BARS, (), ecx=p)
    check(texts(rig)[0] == "112 / 301" and texts(rig)[1] == "52 / 101",
          "V9 修饰加数：HP=trunc(ceil(100+[-0x84](1.5)+[-0xe0](10)))/trunc(ceil(200+[-0x7c](0.25)+[-0xd8](100)))＝「112 / 301」、"
          "MP=trunc(50+[-0x80](2)+[-0xdc](0.5))/trunc(100+[-0x78](1)+[-0xd4](0.125))＝「52 / 101」（MP 侧无 ceil；实测 %r）"
          % (texts(rig),))
    agg = [t for t in rig.log if t[0] == "aggregate"]
    check(agg and agg[0][1] == w and m.r32(agg[0][2] + 0x38) == f32bits(1.5) and m.r32(agg[0][3] + 0x38) == f32bits(10.0),
          "V9 求和器调用形 (ecx=wrapper, &A=[ebp-0x118], &B=[ebp-0xbc])；A/B 槽 +0x38 受控值落位")

    # V10 量化边界与 NaN 截断
    p, w, rec = setup_case(rig, m, life=float("nan"), umax=200.0, mana_cur=float("nan"), mana_max=100.0, width=0.05)
    m.call(F_BARS, (), ecx=p)
    check(m.r32(p + 0x248) == 0x80000000 and m.r32(p + 0x250) == 0x80000000,
          "V10 NaN 现值 → 截断 0x80000000（HP 量化路与 MP 直截断路一致；实测 hp=0x%08x mp=0x%08x）"
          % (m.r32(p + 0x248), m.r32(p + 0x250)))
    check(texts(rig)[0] == "2147483648 / 200", "V10 HP 文本 %%u 渲染＝「2147483648 / 200」（实测 %r）" % (texts(rig),))

    # V11 懒建（双条槽空 → 两次 ctor_render + 几何/字体/底色站 + 存槽）
    p, w, rec = setup_case(rig, m, fresh_bars=True)
    m.call(F_BARS, (), ecx=p)
    ctors = [t for t in rig.log if t[0] == "ctor_render"]
    check(len(ctors) == 2 and ctors[0][1] == rig.parent and ctors[0][2] == 2 and ctors[0][3] == 0
          and ctors[1][1] == rig.parent,
          "V11 懒建两次 FUN_6f0bfb10(父帧, 2, 0)（断言行 0x1b1/0x1bf＝static §2 钉；实测 %r）" % (ctors,))
    check(m.r32(p + 0x240) != 0 and m.r32(p + 0x244) != 0, "V11 懒建后两槽非零（引擎分配替身）")
    fonts = [t for t in rig.log if t[0] == "font"]
    check(len(fonts) == 2 and fonts[0][1] == 0x6F97756C and fonts[0][3] == 1.0
          and fonts[1][1] == 0x6F97756C,
          "V11 字体解析 FUN_6f324ad0(ecx=MasterFont, 栈=比例 1.0) 恰两次（profile 键 'PortraitStats'＝FUN_6f02a2f0 "
          "的 edx 实参；实测 %r）" % (fonts,))

    say("")
    # ── §5 FUN_6f3a0420 事件分派 ──
    say("§5 FUN_6f3a0420 分派臂逐码（真字节＝分派体+清忙位体+清肖像；替身＝叶体/取消/存模型/隐/CGameUI/重放/尾调）")
    p2 = m.alloc(0x300)
    m.w32(p2 + 0x200, 0x51513000)
    m.w32(p2 + 0x21C, 0x51513100)
    m.w32(p2 + 0x238, 0)
    m.w32(p2 + 0x240, 0x51512000)
    m.w32(p2 + 0x244, 0x51512100)
    evt = m.alloc(0x40)
    wrapper2 = m.alloc(0x100)
    m.w32(wrapper2 + 4, 1)

    def run_evt(code, busy=0):
        rig.reset()
        m.w32(p2 + 0x260, busy)
        m.w32(p2 + 0x258, 7)
        m.w32(evt + 8, code)
        m.w32(evt + 0x10, wrapper2)
        m.w32(evt + 0x14, 0x4444)
        m.wf(evt + 0x18, 3.5)
        eax, _ = m.call(F_DISPATCH, (evt,), ecx=p2)
        return eax

    run_evt(0x50065, busy=0x77)
    check([t[0] for t in rig.log if t[0] in ("leaf", "apply")] == [],
          "S1a 0x50065 忙门（busy≠0）⇒ 叶体不调（实测 %r）" % (kinds(rig),))
    m.w32(p2 + 0x238, wrapper2)
    run_evt(0x50065)
    leaf = [t for t in rig.log if t[0] == "leaf2"]
    check(len(leaf) == 1 and leaf[0][1] == hex(p2) and leaf[0][2] == 3.5 and leaf[0][3] == 0x4444,
          "S1b 0x50065 叶体＝FUN_6f3b5ca0(p2, [evt+0x18]f=3.5, [evt+0x14]=0x4444)（实测 %r）" % (leaf,))
    run_evt(0x50066)
    check([t[0] for t in rig.log if t[0].startswith("leaf")] == ["leaf0"],
          "S1c 0x50066 臂叶＝FUN_6f3b5e50(p2)（实测 %r）" % ([t for t in rig.log if t[0].startswith("leaf")],))
    run_evt(0x50067)
    check([t[0] for t in rig.log if t[0].startswith("leaf")] == ["leaf0"],
          "S1d 0x50067 臂叶＝FUN_6f3b5e50（无 evt 对比门；实测 %r）" % ([t for t in rig.log if t[0].startswith("leaf")],))
    m.w32(p2 + 0x238, 0)
    run_evt(0x50068, busy=0x88)
    check(m.r32(p2 + 0x260) == 0, "S2a 0x50068 → 清忙位体真跑：[+0x260] 归零（写站 0x6f3924a9）")
    cancels = [t[1] for t in rig.log if t[0] == "cancel"]
    check(cancels == [p2 + 0x200, p2 + 0x21C, p2 + 0x1E4],
          "S2b 取消三队列：清忙位体 +0x200/+0x21c →清肖像 +0x1e4（实测 %s）"
          % (", ".join("0x%08x" % c for c in cancels),))
    check(m.r32(p2 + 0x258) == 0 and m.r32(p2 + 0x238) == 0, "S2c 清肖像副作用：[+0x258]=0、wrapper 引用域清零")
    hides = [t[1] for t in rig.log if t[0] == "hide"]
    check(hides[-2:] == [0x51512000, 0x51512100], "S2d 清肖像隐双条（FUN_6f0bf8d0 于 [+0x240]/[+0x244]；实测尾两 %s）"
          % (", ".join("0x%08x" % h for h in hides[-2:]),))
    check(tuple([t for t in rig.log if t[0] == "ui_call"][-1][1:]) == (rig.gameui, 1),
          "S2e 清忙位体尾调 FUN_6f355080(CGameUI,1)")
    run_evt(0x50069, busy=0x5AA5)
    cancels = [t[1] for t in rig.log if t[0] == "cancel"]
    check(cancels == [p2 + 0x21C],
          "S3a 0x50069 → 仅取消 [+0x21c]（实测 %s）"
          % (", ".join("0x%08x" % c for c in cancels),))
    apps = [t for t in rig.log if t[0] == "apply"]
    check(apps and apps[0][1] == p2 and apps[0][2] == 0x5AA5 and apps[0][3] == 0,
          "S3b 0x50069 → FUN_6f3afc70(p2, 忙位 wrapper 0x5aa5, 0)（实测 %r）" % (apps,))
    run_evt(0x50064)
    check(kinds(rig) == ["tail"], "S4 未知码 0x50064 ⇒ 直落尾调（实测 %r）" % (kinds(rig),))
    run_evt(0x50068)
    check(sum(1 for t in rig.log if t[0] == "tail") == 1, "S5 每次分派尾调 FUN_6f0aac60 恰一次")

    say("")
    # ── §6 FUN_6f3afd10 装载编排 + FUN_6f355ef0 触发壳 ──
    say("§6 FUN_6f3afd10 编排全体（真字节；替身＝路径/装载链/模型帧/动画应用/事件投递）＋FUN_6f355ef0 触发壳")
    rig.ppath = m.alloc(0x40)
    m.w(rig.ppath, b"Units\\Human\\Peasant\\Peasant.mdl\0")
    p3 = m.alloc(0x300)
    m.w32(p3 + 0x200, 0x51514000)
    m.w32(p3 + 0x21C, 0x51514100)
    W3 = 0x51515000

    def run_orch(f1, f2, a2=0x77):
        rig.reset()
        m.w32(p3 + 0x260, 0)
        m.w32(p3 + 0x238, 0)
        eax, _ = m.call(F_ORCH, (W3, a2, f32bits(f1), f32bits(f2)), ecx=p3)
        return eax

    run_orch(1.0, 2.0)
    ks = kinds(rig)
    check(ks == ["cancel", "store_model", "path", "loadchain", "apply", "model_frame", "post"],
          "O1 编排序＝清肖像(+0x1e4 取消→存模型)→路径→装载链→动画应用→模型帧→投递（实测 %r）" % (ks,))
    check(m.r32(p3 + 0x260) == W3, "O2 忙位写站生效：[+0x260]=wrapper（0x6f3afd4d）")
    posts = [t for t in rig.log if t[0] == "post"]
    check(len(posts) == 1 and posts[0][1] == p3 + 0x200 and posts[0][2] == 1.0
          and posts[0][3] == 0x50068 and posts[0][4] == p3 and posts[0][5] == 0,
          "O3 无条件投 0x50068→[+0x200]（f=[ebp+0x10]=1.0，载荷=肖像；实测 %r）" % (posts,))
    apps = [t for t in rig.log if t[0] == "apply"]
    check(apps[0][1] == p3 and apps[0][2] == W3 and apps[0][3] == 1, "O4 FUN_6f3afc70(p3, wrapper, flag=[ebp+0x14]>0=1)")
    lcs = [t for t in rig.log if t[0] == "loadchain"]
    check(lcs[0][1] == p3 and lcs[0][2] == b"Units\\Human\\Peasant\\Peasant.mdl" and lcs[0][3] == 0x77,
          "O5 装载链 (ecx=肖像, 路径=FUN_6f324cd0(wrapper), arg2)")

    run_orch(2.0, 1.0)
    posts = [t for t in rig.log if t[0] == "post"]
    check(len(posts) == 2 and posts[1][1] == p3 + 0x21C and posts[1][2] == 1.0 and posts[1][3] == 0x50069,
          "O6 [ebp+0x10]>[ebp+0x14]（2>1）⇒ 条件投 0x50069→[+0x21c]（f=[ebp+0x14]=1.0；实测 %r）" % (posts,))
    run_orch(5.0, 0.0)
    posts = [t for t in rig.log if t[0] == "post"]
    check(len(posts) == 1, "O7a [ebp+0x14]==0.0（ucomiss 有序等）⇒ 不投 0x50069（实测 %d 投）" % (len(posts) - 1,))
    run_orch(5.0, float("nan"))
    posts = [t for t in rig.log if t[0] == "post"]
    check(len(posts) == 1, "O7b [ebp+0x14]=NaN → comiss 无序 jbe ⇒ 不投 0x50069（实测 %d 投）" % (len(posts) - 1,))
    run_orch(1.0, 1.0)
    posts = [t for t in rig.log if t[0] == "post"]
    check(len(posts) == 1, "O7c [ebp+0x10]==[ebp+0x14]（jbe）⇒ 不投 0x50069（实测 %d 投）" % (len(posts) - 1,))
    run_orch(1.0, 0.0, a2=0x11)
    apps = [t for t in rig.log if t[0] == "apply"]
    check(apps[0][3] == 0, "O8 flag=[ebp+0x14]>0：0.0 ⇒ seta=0（实测 flag=%r）" % (apps[0][3],))

    # 触发壳（FUN_6f3afd10 转替身）
    m.add_func_hook(F_ORCH, lambda mm, ab: shell_orch(mm, ab, rig))
    cg = m.alloc(0x800)
    m.w32(cg + 0x180, 0)
    m.w32(cg + 0x28C, 0)
    m.w32(cg + 0x3F4, p3)
    m.w32(cg + 0x400, 0x51516000)
    m.w32(cg + 0x428, rig.parent)

    def run_shell(slot180, wrapper):
        rig.reset()
        m.w32(cg + 0x180, slot180)
        eax, _ = m.call(F_SHELL, (wrapper, 0x33, f32bits(4.0), 0, f32bits(1.0), f32bits(2.0)), ecx=cg)
        return eax

    run_shell(1, W3)
    leaves = [t for t in rig.log if t[0] == "leaf7"]
    orchs = [t for t in rig.log if t[0] == "orch"]
    check(len(leaves) == 1 and leaves[0][1] == "0x51516000" and not orchs,
          "O9 [CGameUI+0x180]∈{1,3} ⇒ 分支装载 FUN_6f3b3370([CGameUI+0x400], 7 栈参)（不触发编排；实测 %r orch=%r）"
          % (leaves, orchs))
    run_shell(0, W3)
    orchs = [t for t in rig.log if t[0] == "orch"]
    sixes = [t for t in rig.log if t[0] == "op6"]
    check(len(orchs) == 1 and orchs[0][1] == p3
          and orchs[0][2] == [W3, 0x33, f32bits(1.0), f32bits(2.0)],
          "O10 正常路：FUN_6f3afd10(ecx=[CGameUI+0x3f4], wrapper, a2, f1, f2)（实测 %r）" % (orchs,))
    check(len(sixes) == 1, "O10b 壳尾段 FUN_6f357690 恰一次（实测 %r）" % (sixes,))
    run_shell(0, 0)
    check(not [t for t in rig.log if t[0] == "orch"], "O11 wrapper=0 ⇒ 编排不调（实测 %r）" % (kinds(rig),))

    say("")
    say("")
    say("合计：PASS %d／FAIL %d" % (COUNT[0], COUNT[1]))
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


def shell_orch(mm, ab, rig):
    rig.log.append(("orch", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab, 4)))
    return 4, 0


if __name__ == "__main__":
    main()
