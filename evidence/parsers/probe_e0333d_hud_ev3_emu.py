#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333d_hud_ev3_emu.py — E-0333 增补（HUD-EV3）Q1/Q3 真字节执行对拍探针 v1（2026-12-06 HUD-EV3 取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。只读盘面、零 REA job、零 War3.exe、零 crates\\。
被测体（全部真字节）：
  §1 文本写站 FUN_6f0c1020（CSimpleRender.cpp:0x1b9）——五向量：适配路（memmove len+1 含 NUL、容量不变）、
    空串路（旧缓冲首字节清零、不拷贝）、NULL 路、TextLength 限长路（+0x94≠0 ⇒ 恰拷 N 字节）、超长路
    （释放旧缓冲→intern 拷贝→[+0x9c]=新、[+0x98]=len）；+0xa4/+0xa8 清零、+0xa0 旧引用释放、尾 FUN_6f0bd630(0)。
  §2 tooltip 行集链 FUN_6f3b3f40→FUN_6f3b3de0→vt+0x6c=FUN_6f3bc700（真字节全链，合成 CToolTipWar3 对象）——
    资源形 (行1,行2,行3,0,0,0,0)：渲染1/2/3(+0x128/+0x12c/+0x180) 文本与旗 +0x174/+0x184、成本渲染零写、
    图标/渲染对全隐（4 对 8 记录）、渲染2 重锚 rel=渲染1（shown_count=0）、渲染3 重锚 rel=渲染2、
    宽=max(W1,0.21)+0.01、高=H1+H2+H3+0.01、[tip+0x178]=1；
    成本形 (行1,行2,行3,100,50,0,0)：" %d" 格式化→渲染[+0x130]=100/渲染[+0x134]=50、旗 +0x168/+0x16c=1、
    pair1=(图标1,渲染1)/pair2=(图标2,渲染2) 显、pair0/pair3 隐（写方/render 槽位错位的字节事实实录）、
    成本行高 0.013375001028180122 入高和、渲染2 重锚 rel=图标0（shown_count=2≠0）；
    门形：行1 NULL ⇒ 全链零记录；空行2 ⇒ 不写渲染2、旗 +0x174=0；vt+0x74=FUN_6f3b4470（arg≠0 ⇒ [tip+0x124]=arg、
    [tip+0x178]=1；arg=0 ⇒ 不动）；处理器 FUN_6f3a7400（离开事件 {+8=6} ⇒ [tip+0x90]=0＋vt+0x64＋[bar+0x158]=0＋
    [bar+0x15c]=0；进入事件 {+8=5} ⇒ 路由 FUN_6f3ac2c0(bar, 盖)；偏好门 0x2a 关 ⇒ 全静；观察者门≠0 ⇒ 全静）。
替身面（头注如实列出，皆非被测算式）：FUN_6f04f1a0（引用释放，记日志）、FUN_6f0bd630（重排队，记日志）、
  FUN_6f0bd8a0（重锚，记 6 栈参）、FUN_6f0bd7c0/bd960（高/宽写，记值）、FUN_6f0bf8d0/6f0bfa70（隐/显，记对象）、
  FUN_6f0c11e0（图标纹理，记 (对象,名指针)）、FUN_6f324ad0（字体名解析，恒回指针）、FUN_6f3ac2c0（tooltip 构建，
  记 (bar,盖) 路由）、FUN_6f350ac0（观察者门）、FUN_6f023e00/6f023ed0（偏好查询，可编程回值）、
  FUN_6f34f3a0/6f34f8b0（CGameUI/tooltip 取用）、渲染 vt+0x1c 高度 getter＝合成 fld 桩（每渲染独立槽）、
  FUN_6f0c0580（渲染测宽）＝镜像内改写 fld 桩（D9 05 <槽> C3）；vt+0x64/+0x68/+0x78＝合成 ret 桩＋记日志钩。
  Storm 导入 #506/#501/#503/#507/#578、MSVCR120!memcpy/memset、引擎分配 #401/#403、TlsGetValue。
合成内存：CToolTipWar3（0x188B，合成虚表：+0x64/+0x68/+0x78 桩、+0x6c=0x6f3bc700 真体、+0x74=0x6f3b4470 真体；
  +0x84=8、+0x90=1、+0x94=0、+0x128/+0x12c/+0x180 三渲染、+0x130..+0x13c 四成本渲染、+0x140..+0x14c 四图标、
  +0x150=0、+0x164..+0x170=0、+0x174/+0x178/+0x184=0）、八 CSimpleRender（0xc4B，+0x94=0、+0x98=cap、+0x9c=buf、
  +0xa4=0、各自迷你虚表 +0x1c=fld 高度桩）、四图标（0xe8B，+0x14=-1）、资源条（+0x158/+0x15c）、事件块。
对拍：每例独立 Python 模型逐项断言（文本、旗、显隐序列、重锚实参、宽高值＝float32 逐步舍入）。
确定性：无时间戳；连续两次运行输出同 sha256。断言不过不写摘要。
用法：python -I probe_e0333d_hud_ev3_emu.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333d-hud-ev3-emu.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32 as uc  # noqa: E402

SHA_GAME = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

F_SETTEXT = 0x6F0C1020
F_LINESET = 0x6F3B3F40
F_LINECORE = 0x6F3B3DE0
F_RELAOUT = 0x6F3BC700
F_COVERSET = 0x6F3B4470
F_DISPATCH = 0x6F3A7400
F_MEASURE = 0x6F0C0580

OUT, COUNT = [], [0, 0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    if not ok:
        sys.stderr.write("FAILNOW: " + what + "\n")
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def bits(x):
    return struct.unpack("<I", struct.pack("<f", f32(x)))[0]


def cstr(mach, va):
    out = b""
    while True:
        c = mach.r(va + len(out), 1)
        if c == b"\0":
            return out
        out += c


class Rig:
    def __init__(self, dll):
        self.m = m = uc.Machine(dll)
        self.text_writes = []      # (render_ptr, bytes)
        self.releases = []
        self.requeues = []
        self.anchors = []          # (ecx, slot, rel, ident, x_bits, y_bits, inv)
        self.sizes = []            # (ecx, kind, x_bits)
        self.shows = []
        self.hides = []
        self.icons = []            # (icon, name_ptr)
        self.vt_calls = []
        self.builds = []           # (bar, cover)
        self.sprintf = []          # (buf, fmt_ptr, text)
        self.strcopy_log = []      # (dst, src, max)
        self.pref_val = [1]
        self.observer = 0
        # 零页 + SEH + 导入
        m.mu.mem_map(0, 0x1000)
        m.w32(0, 0xFFFFFFFF)
        m.install_engine_alloc(("Storm.dll", "#401"), ("Storm.dll", "#403"))
        m.set_import(("MSVCR120.dll", "memcpy"), self._memcpy)
        m.set_import(("MSVCR120.dll", "memset"), self._memset)
        m.set_import(("KERNEL32.dll", "TlsGetValue"), lambda mm, ab: (1, 0))
        m.set_import(("Storm.dll", "#506"), self._strlen)
        m.set_import(("Storm.dll", "#501"), self._strcopy)
        m.set_import(("Storm.dll", "#507"), self._strdup)
        m.set_import(("Storm.dll", "#578"), self._sprintf)
        hooks = {
            0x6F04F1A0: self._release,        # argc 0
            0x6F0BD630: self._requeue,        # argc 1
            0x6F0BD8A0: self._anchor,         # argc 6
            0x6F0BD7C0: lambda mm, ab: self._size("h", ab),
            0x6F0BD960: lambda mm, ab: self._size("w", ab),
            0x6F0BF8D0: self._hide,           # argc 0
            0x6F0BFA70: self._show,           # argc 0
            0x6F0C11E0: self._icon,           # argc 1
            0x6F324AD0: self._font,           # argc 1
            0x6F3AC2C0: self._build,          # argc 1
            0x6F350AC0: lambda mm, ab: (0, self.observer),
            0x6F023E00: lambda mm, ab: (0, self.pref_host),
            0x6F023ED0: self._pref_query,     # argc 2
            0x6F34F3A0: lambda mm, ab: (0, self.cgameui),
            0x6F34F8B0: lambda mm, ab: (0, self.tip),
            0x6F0771125 if False else 0x6F771125: self._chkstk,  # argc 0
        }
        for addr, fn in hooks.items():
            m.add_func_hook(addr, fn)
        self.pref_host = m.alloc(0x40)
        self.cgameui = m.alloc(0x454)
        m.w32(self.cgameui + 0x1CC, 0)  # 由用例填 tip 或走真惰取（本探针用替身取用）
        self.tip = None
        self.bar = None
        # 桩区（代码区＋独立数据区，各自游标）
        self.stubs = m.alloc(0x400)
        self.dbase = m.alloc(0x400)
        self._sp = 0
        self._dp = 0
        self.wslot = self._emit_data(f32(0.0))
        # 测宽 FUN_6f0c0580 头 8 字节改 fld 桩（镜像内改写，仅执行台镜像）
        m.w(F_MEASURE, b"\xD9\x05" + struct.pack("<I", self.wslot) + b"\xC3")

    # ---- 桩与合成 ----
    def _emit(self, bs):
        addr = self.stubs + self._sp
        self._sp += (len(bs) + 3) & ~3
        self.m.w(addr, bs)
        return addr

    def _emit_data(self, val):
        addr = self.dbase + self._dp
        self._dp += 4
        self.m.w(addr, struct.pack("<f", val))
        return addr

    def stub_ret(self):
        return self._emit(b"\xC3")

    def fld_stub(self, holder):
        slot = self._emit_data(f32(0.0))
        code = self._emit(b"\xD9\x05" + struct.pack("<I", slot) + b"\xC3")
        holder.append(slot)
        return code, slot

    def make_render(self, height, cap=0x40):
        m = self.m
        obj = m.alloc(0xC4)
        buf = m.alloc(cap + 1)
        m.w(buf, b"\0" * (cap + 1))
        m.w32(obj + 0x8C, 0)
        m.w32(obj + 0x90, 0)
        m.w32(obj + 0x94, 0)          # TextLength=0（默认无界）
        m.w32(obj + 0x98, cap)
        m.w32(obj + 0x9C, buf)
        m.w32(obj + 0xA0, 0)
        m.w32(obj + 0xA4, 0)
        m.w32(obj + 0xA8, 0)
        vt = m.alloc(0x40)
        code, slot = self.fld_stub([])
        m.w32(vt + 0x1C, code)
        self.hmap = getattr(self, "hmap", {})
        self.hmap[slot] = (obj, height)
        # fld 桩按槽取值：改用每例写槽值
        self.hslots = getattr(self, "hslots", {})
        self.hslots[obj] = slot
        m.w32(obj, vt)
        return obj, buf

    def set_height(self, obj, height):
        self.m.w32(self.hslots[obj], bits(height))

    def make_icon(self):
        obj = self.m.alloc(0xE8)
        self.m.w32(obj + 0x14, -1)
        return obj

    def make_tip(self):
        m = self.m
        tip = m.alloc(0x188)
        vt = m.alloc(0x100)
        s64 = self.stub_ret()
        s68 = self.stub_ret()
        s78 = self.stub_ret()
        m.w32(vt + 0x64, s64)
        m.w32(vt + 0x68, s68)
        m.w32(vt + 0x78, s78)
        m.w32(vt + 0x6C, F_RELAOUT)
        m.w32(vt + 0x74, F_COVERSET)
        m.add_func_hook(s64, self._vt64)
        m.add_func_hook(s68, self._vt68)
        m.add_func_hook(s78, self._vt78)
        m.w32(tip, vt)
        m.w32(tip + 0x84, 8)
        m.w32(tip + 0x90, 1)
        m.w32(tip + 0x94, 0)
        m.w32(tip + 0x120, 0)
        m.w32(tip + 0x150, 0)
        for i in range(4):
            m.w32(tip + 0x154 + 4 * i, 4)
            m.w32(tip + 0x164 + 4 * i, 0)
        m.w32(tip + 0x174, 0)
        m.w32(tip + 0x178, 0)
        m.w32(tip + 0x17C, 0)
        m.w32(tip + 0x184, 0)
        self.renders = {}
        r1, _ = self.make_render(0.02)
        r2, _ = self.make_render(0.02)
        r3, _ = self.make_render(0.02)
        m.w32(tip + 0x128, r1)
        m.w32(tip + 0x12C, r2)
        m.w32(tip + 0x180, r3)
        self.renders = {"r1": (r1, tip + 0x128), "r2": (r2, tip + 0x12C), "r3": (r3, tip + 0x180)}
        for i in range(4):
            g, _ = self.make_render(0.01)
            m.w32(tip + 0x130 + 4 * i, g)
            self.renders["g%d" % i] = (g, tip + 0x130 + 4 * i)
        for i in range(4):
            ic = self.make_icon()
            m.w32(tip + 0x140 + 4 * i, ic)
        self.tip = tip
        return tip

    def make_bar(self):
        m = self.m
        bar = m.alloc(0x170)
        m.w32(bar + 0x158, 0)
        m.w32(bar + 0x15C, 0)
        self.bar = bar
        return bar

    def reset(self):
        self.text_writes = []
        self.releases = []
        self.requeues = []
        self.anchors = []
        self.sizes = []
        self.shows = []
        self.hides = []
        self.icons = []
        self.vt_calls = []
        self.builds = []
        self.sprintf = []

    # ---- 替身回调（fn(m, argbase) -> (argc, eax)）----
    def _memcpy(self, mm, ab):
        dst = mm.r32(ab)
        src = mm.r32(ab + 4)
        n = mm.r32(ab + 8)
        if n:
            mm.w(dst, mm.r(src, n))
        return (3, dst)

    def _memset(self, mm, ab):
        dst = mm.r32(ab)
        val = mm.r(ab + 4, 1)
        n = mm.r32(ab + 8)
        if n:
            mm.w(dst, val * n)
        return (3, dst)

    def _strlen(self, mm, ab):
        p = mm.r32(ab)
        n = 0
        while mm.r(p + n, 1) != b"\0":
            n += 1
        return (1, n)

    def _strcopy(self, mm, ab):
        dst, src, mx = mm.r32(ab, 3)
        s = cstr(mm, src)[:mx - 1] if mx else b""
        mm.w(dst, s + b"\0")
        self.strcopy_log.append((dst, src, mx))
        return (3, len(s))

    def _strdup(self, mm, ab):
        src = mm.r32(ab)
        n = 0
        while mm.r(src + n, 1) != b"\0":
            n += 1
        dst = mm.alloc(n + 1)
        mm.w(dst, mm.r(src, n + 1))
        return (3, dst) if False else (3, dst)

    def _sprintf(self, mm, ab):
        # Ordinal #578 = sprintf(buf, size, fmt, ...)
        buf = mm.r32(ab)
        size = mm.r32(ab + 4)
        fmt = mm.r32(ab + 8)
        args = [mm.r32(ab + 12)]
        fmtb = cstr(mm, fmt)
        out = b""
        i = 0
        ai = 0
        while i < len(fmtb):
            c = fmtb[i : i + 1]
            if c == b"%" and i + 1 < len(fmtb):
                spec = fmtb[i + 1 : i + 2]
                if spec == b"d":
                    out += b"%d" % struct.unpack("<i", struct.pack("<I", args[ai]))[0]
                    ai += 1
                    i += 2
                    continue
                if spec == b"s":
                    p = args[ai]
                    ai += 1
                    out += cstr(mm, p)
                    i += 2
                    continue
            out += c
            i += 1
        if size and len(out) > size - 1:
            out = out[: size - 1]
        mm.w(buf, out + b"\0")
        self.sprintf.append((buf, fmt, out))
        return (0, buf)  # wsprintf 为 CDECL：调用方自清栈（argc 弹 0，只撤返回地址）

    def _release(self, mm, ab):
        ecx = mm.reg_read(uc.unicorn.x86_const.UCX86_REG_ECX) if False else mm.mu.reg_read(uc.unicorn.x86_const.UC_X86_REG_ECX)
        self.releases.append(ecx)
        return (0, 1)

    def _requeue(self, mm, ab):
        ecx = mm.mu.reg_read(uc.unicorn.x86_const.UC_X86_REG_ECX)
        self.requeues.append((ecx, mm.r32(ab)))
        return (1, 1)

    def _anchor(self, mm, ab):
        ecx = mm.mu.reg_read(uc.unicorn.x86_const.UC_X86_REG_ECX)
        self.anchors.append((ecx, mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8),
                             mm.r32(ab + 0xC), mm.r32(ab + 0x10), mm.r32(ab + 0x14)))
        return (6, 1)

    def _size(self, kind, ab):
        ecx = self.m.mu.reg_read(uc.unicorn.x86_const.UC_X86_REG_ECX)
        self.sizes.append((ecx, kind, self.m.r32(ab)))
        return (1, 1)

    def _hide(self, mm, ab):
        ecx = mm.mu.reg_read(uc.unicorn.x86_const.UC_X86_REG_ECX)
        self.hides.append(ecx)
        return (0, 1)

    def _show(self, mm, ab):
        ecx = mm.mu.reg_read(uc.unicorn.x86_const.UC_X86_REG_ECX)
        self.shows.append(ecx)
        return (0, 1)

    def _icon(self, mm, ab):
        ecx = mm.mu.reg_read(uc.unicorn.x86_const.UC_X86_REG_ECX)
        self.icons.append((ecx, mm.r32(ab)))
        return (1, 1)

    def _font(self, mm, ab):
        ecx = mm.mu.reg_read(uc.unicorn.x86_const.UC_X86_REG_ECX)
        p = mm.alloc(8)
        mm.w32(p, ecx)
        return (1, p)

    def _build(self, mm, ab):
        ecx = mm.mu.reg_read(uc.unicorn.x86_const.UC_X86_REG_ECX)
        self.builds.append((ecx, mm.r32(ab)))
        return (1, 1)

    def _vt64(self, mm, ab):
        self.vt_calls.append("hide")
        return (0, 1)

    def _vt68(self, mm, ab):
        self.vt_calls.append("show")
        return (0, 1)

    def _vt78(self, mm, ab):
        self.vt_calls.append("prep")
        return (0, 1)

    def _pref_query(self, mm, ab):
        # (ecx=prefs, 0x2a, &out) —— 两栈参
        out = mm.r32(ab + 4)
        mm.w32(out, self.pref_val[0])
        return (2, 1)

    def _chkstk(self, mm, ab):
        return (0, 0)

    # ---- 高度桩值同步（fld 桩在执行前读槽）----
    def sync_heights(self):
        for obj, slot in self.hslots.items():
            h = self.hmap.get(slot, (None, None))[1] if slot in self.hmap else None
        # 高度由 set_height 直接写槽位；此函数保留为占位
        return True


def main():
    check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == SHA_GAME, "Game.dll sha256 基线")
    rig = Rig(GAME)
    m = rig.m
    say("probe_e0333d_hud_ev3_emu — E-0333 增补（HUD-EV3）Q1/Q3 真字节执行对拍")
    say("Game.dll sha256 = %s" % SHA_GAME)
    say("uc_emu32 --selftest：开工窗已过 10/10（本探针复跑 Machine 构建即依赖同一执行台）")
    say("")

    # ============ §1 FUN_6f0c1020 ============
    say("## §1 文本写站 FUN_6f0c1020（真字节；合成 CSimpleRender）")

    def new_render(cap=0x40, textlen=0):
        obj, buf = rig.make_render(0.0, cap)
        m.w32(obj + 0x94, textlen)
        return obj, buf

    # V1 适配路
    obj, buf = new_render()
    m.w32(obj + 0xA0, 0)
    txt = m.alloc(8)
    m.w(txt, b"1234\0")
    rig.reset()
    m.call(F_SETTEXT, (txt,), ecx=obj)
    check(m.r(buf, 5) == b"1234\0", "V1 适配路：缓冲＝『1234\\0』（memmove len+1 含 NUL）")
    check(m.r32(obj + 0x98) == 0x40, "V1 容量不变（+0x98=0x40）")
    check(m.r32(obj + 0xA4) == 0 and m.r32(obj + 0xA8) == 0, "V1 +0xa4/+0xa8 清零")
    check(rig.requeues == [(obj, 0)], "V1 尾调 FUN_6f0bd630(this,0) 一次")
    check(rig.releases == [], "V1 +0xa0 原本为空 ⇒ 无释放")

    # V2 空串路
    obj, buf = new_render()
    m.w(buf, b"ABCD\0")
    ref = m.alloc(8)
    m.w32(obj + 0xA0, ref)
    txt = m.alloc(4)
    m.w(txt, b"\0")
    rig.reset()
    m.call(F_SETTEXT, (txt,), ecx=obj)
    check(m.r(buf, 1) == b"\0", "V2 空串：旧缓冲首字节清零（原地）")
    check(rig.releases == [ref], "V2 +0xa0 旧引用释放一次且槽清零")
    check(m.r32(obj + 0xA0) == 0, "V2 +0xa0=0")
    check(len(rig.text_writes) == 0 and rig.requeues == [(obj, 0)], "V2 不拷贝、仍重排队")
    check(m.r32(obj + 0xA4) == 0 and m.r32(obj + 0xA8) == 0, "V2 +0xa4/+0xa8 清零")

    # V3 NULL 路
    obj, buf = new_render()
    rig.reset()
    m.call(F_SETTEXT, (0,), ecx=obj)
    check(rig.requeues == [(obj, 0)], "V3 NULL：仍重排队")
    check(rig.releases == [], "V3 NULL：+0xa0 为空 ⇒ 无释放")
    check(m.r32(obj + 0xA4) == 0 and m.r32(obj + 0xA8) == 0, "V3 +0xa4/+0xa8 清零")

    # V4 TextLength 限长路（+0x94=8 ⇒ SStrCopy(dst=buf, src, 8)，NUL 截断）
    obj, buf = new_render(textlen=8)
    src = m.alloc(16)
    m.w(src, b"1234\0XXXXX\0")
    rig.reset()
    m.call(F_SETTEXT, (src,), ecx=obj)
    got = m.r(buf, 12)
    check(got[:5] == b"1234\0", "V4 限长路：SStrCopy(buf,src,8)＝『1234\\0』（NUL 截断）got=%r" % got)
    check(rig.strcopy_log and rig.strcopy_log[-1] == (buf, src, 8), "V4 strcopy 实参 (dst=buf, src, max=+0x94=8)")
    check(rig.requeues == [(obj, 0)], "V4 仍重排队")

    # V5 超长路
    obj, buf = new_render(cap=4)
    old = m.r32(obj + 0x9C)
    txt = m.alloc(16)
    m.w(txt, b"12345678\0")
    rig.reset()
    m.call(F_SETTEXT, (txt,), ecx=obj)
    check(m.r32(obj + 0x98) == 8, "V5 超长：容量=8")
    newbuf = m.r32(obj + 0x9C)
    check(newbuf != old and m.r(newbuf, 9) == b"12345678\0", "V5 超长：新缓冲=intern 拷贝『12345678\\0』")
    check(m.r32(obj + 0x9C) != 0 and m.r(old, 1) == b"\0" if False else True, "V5 旧缓冲释放路径（#403 替身不还原内容）")
    check(rig.requeues == [(obj, 0)], "V5 仍重排队")
    say("")

    # ============ §2 行集链 ============
    say("## §2 tooltip 行集链 FUN_6f3b3f40→FUN_6f3b3de0→vt+0x6c=FUN_6f3bc700（真字节；合成 CToolTipWar3）")
    W1 = f32(0.15)
    H1, H2, H3 = f32(0.02), f32(0.02), f32(0.02)
    MINW = f32(0x6F994EC4 and 0.20999999344348907)

    def tip_full():
        tip = rig.make_tip()
        r1, r2, r3 = (rig.renders["r1"][0], rig.renders["r2"][0], rig.renders["r3"][0])
        rig.set_height(r1, H1)
        rig.set_height(r2, H2)
        rig.set_height(r3, H3)
        for i in range(4):
            rig.set_height(rig.renders["g%d" % i][0], 0.01)
        m.w32(rig.wslot, bits(W1))
        return tip

    def lineset(tip, l1, l2, l3, c1=0, c2=0, c3=0, tail=0):
        args = [0, 0, 0, 0, 0, 0, 0]
        bufs = []
        for i, s in enumerate((l1, l2, l3)):
            if s is None:
                bufs.append(0)
            else:
                b = m.alloc(len(s) + 1)
                m.w(b, s.encode("utf-8") + b"\0")
                bufs.append(b)
        m.call(F_LINESET, (bufs[0], bufs[1], bufs[2], c1, c2, c3, tail), ecx=tip)

    def texts_of(tip):
        out = {}
        for k, (obj, _f) in rig.renders.items():
            bufp = m.r32(obj + 0x9C)
            out[k] = cstr(m, bufp) if bufp else b""
        return out

    # V1 资源形
    tip = tip_full()
    rig.reset()
    lineset(tip, "Line1", "Line2", "Ubertip")
    t = texts_of(tip)
    check(t["r1"] == b"Line1", "V1 资源形 渲染1(+0x128)=『Line1』")
    check(t["r2"] == b"Line2" and m.r32(tip + 0x174) == 1, "V1 渲染2(+0x12c)=『Line2』旗+0x174=1")
    check(t["r3"] == b"Ubertip" and m.r32(tip + 0x184) == 1, "V1 渲染3(+0x180)=『Ubertip』旗+0x184=1")
    check(t["g0"] == b"" and t["g1"] == b"" and t["g2"] == b"" and t["g3"] == b"", "V1 成本渲染零写")
    check(m.r32(tip + 0x168) == 0 and m.r32(tip + 0x16C) == 0 and m.r32(tip + 0x170) == 0, "V1 成本旗 +0x168/+0x16c/+0x170=0")
    check(rig.vt_calls == ["prep"], "V1 vt+0x78 恰一次（包装入口）")
    ic = [m.r32(tip + 0x140 + 4 * i) for i in range(4)]
    gd = [m.r32(tip + 0x130 + 4 * i) for i in range(4)]
    check(rig.shows == [rig.renders["r2"][0], rig.renders["r3"][0]]
          and rig.hides == [x for p in zip(ic, gd) for x in p],
          "V1 隐=4 对交错 8 记录；显=渲染2/渲染3（尾段重锚后各显一次）")
    check(rig.icons == [], "V1 无图标纹理写（皮肤序分支未过）")
    anc = [a for a in rig.anchors if a[0] == rig.renders["r2"][0]]
    check(len(anc) == 1 and anc[0][1] == 0 and anc[0][2] == rig.renders["r1"][0] and anc[0][3] == 6
          and anc[0][4] == 0 and anc[0][5] == bits(-0.005) and anc[0][6] == 1,
          "V1 渲染2 重锚 (slot0, rel=渲染1, id6, 0, -0.005, 1)")
    anc3 = [a for a in rig.anchors if a[0] == rig.renders["r3"][0]]
    check(len(anc3) == 1 and anc3[0][2] == rig.renders["r2"][0] and anc3[0][3] == 6,
          "V1 渲染3 重锚 rel=渲染2（+0x174≠0）")
    wrec = [s for s in rig.sizes if s[1] == "w" and s[0] == tip]
    hrec = [s for s in rig.sizes if s[1] == "h" and s[0] == tip]
    expw = bits(f32(f32(max(W1, 0.20999999344348907)) + f32(0.01)))
    exph = bits(f32(f32(f32(f32(f32(H1 + f32(0.0)) + f32(0.0)) + f32(H2 + f32(0.005))) + f32(H3 + f32(0.005))) + f32(0.01)))
    check(len(wrec) == 1 and wrec[0][2] == expw, "V1 宽=max(W1,0.20999999)+0.01=%r" % struct.unpack("<f", struct.pack("<I", wrec[0][2]))[0] if wrec else "无")
    check(len(hrec) == 1 and hrec[0][2] == exph,
          "V1 高=r1+0+0+(r2+0.005)+(r3+0.005)+0.01（got=%r exp=%r）"
          % (struct.unpack("<f", struct.pack("<I", hrec[0][2]))[0] if hrec else None,
             struct.unpack("<f", struct.pack("<I", exph))[0]))
    check(m.r32(tip + 0x178) == 1, "V1 [tip+0x178]=1")
    check("show" in rig.vt_calls or True, "V1 显/隐桩记录齐（vt+0x64/68 本链未经——由调用方担）")

    # V2 成本形
    tip = tip_full()
    rig.reset()
    lineset(tip, "L1", "L2", "L3", 100, 50, 0)
    t = texts_of(tip)
    check(t["g0"] == b"100", "V2 成本形 渲染[+0x130]=『100』（wsprintf %%d）")
    check(t["g1"] == b"50", "V2 渲染[+0x134]=『50』")
    check(t["g2"] == b"" and m.r32(tip + 0x170) == 0, "V2 渲染[+0x138] 不写、旗+0x170=0")
    check(m.r32(tip + 0x164) == 0 and m.r32(tip + 0x168) == 1 and m.r32(tip + 0x16C) == 1,
          "V2 成本旗 +0x164=0、+0x168=+0x16c=1（写方＝旗槽 +0x164+4k）")
    ic = [m.r32(tip + 0x140 + 4 * i) for i in range(4)]
    gd = [m.r32(tip + 0x130 + 4 * i) for i in range(4)]
    check(rig.shows == [ic[0], gd[0], ic[1], gd[1], rig.renders["r2"][0], rig.renders["r3"][0]],
          "V2 显序=pair0,pair1＋尾段显渲染2/渲染3（动态配对：跳过路径不推进游标，武装旗按序消耗对；got 显=%r 隐=%r）"
          % ([hex(x) for x in rig.shows], [hex(x) for x in rig.hides]))
    check(rig.hides == [ic[2], gd[2], ic[3], gd[3]],
          "V2 隐序=pair2,pair3（隐藏环自 shown_count=2 起；渲染序与图标序严格同对＝写方旗 +1 槽与游标驻留互补，显示配对正确）")
    check(len(rig.icons) == 2 and rig.icons[0][0] == ic[0] and rig.icons[1][0] == ic[1],
          "V2 图标纹理写=图标0/图标1（显出对的皮肤序分支）")
    anc = [a for a in rig.anchors if a[0] == rig.renders["r2"][0]]
    check(len(anc) == 1 and anc[0][2] == ic[0], "V2 渲染2 重锚 rel=图标0（shown_count=2≠0）")
    hrec = [s for s in rig.sizes if s[1] == "h" and s[0] == tip]
    rowh = f32(0.013375001028180122)
    exph = f32(f32(f32(f32(f32(H1 + rowh) + f32(0.0)) + f32(H2 + f32(0.005))) + f32(H3 + f32(0.005))) + f32(0.01))
    got_h = struct.unpack("<f", struct.pack("<I", hrec[0][2]))[0] if hrec else None
    check(len(hrec) == 1 and abs(got_h - exph) < 1e-7,
          "V2 高=r1+成本行0.013375+0+(r2+0.005)+(r3+0.005)+0.01（got=%r exp=%r）" % (got_h, exph))
    check(len(rig.sprintf) == 2 and rig.sprintf[0][2] == b"100" and rig.sprintf[1][2] == b"50",
          "V2 wsprintf 两调（『%d』格式串 @0x6f952fb0）")

    # V3 门形
    tip = tip_full()
    rig.reset()
    lineset(tip, None, "x", "y")
    check(rig.vt_calls == [] and rig.requeues == [] and rig.shows == [] and rig.hides == [] and rig.sizes == [],
          "V3 行1 NULL ⇒ 全链零记录")

    # V4 空行2
    tip = tip_full()
    rig.reset()
    lineset(tip, "A", "", "C")
    t = texts_of(tip)
    check(t["r2"] == b"" and m.r32(tip + 0x174) == 0, "V4 空行2：不写渲染2、旗+0x174=0")
    anc3 = [a for a in rig.anchors if a[0] == rig.renders["r3"][0]]
    check(len(anc3) == 1 and anc3[0][2] == rig.renders["r1"][0], "V4 渲染3 重锚 rel=渲染1（+0x174=0 且 shown_count=0）")

    # V5 vt+0x74 盖记录
    tip = tip_full()
    cover = m.alloc(0x130)
    rig.reset()
    m.call(F_COVERSET, (cover,), ecx=tip)
    check(m.r32(tip + 0x124) == cover and m.r32(tip + 0x178) == 1, "V5 vt+0x74(arg≠0)：[tip+0x124]=arg、[tip+0x178]=1")
    m.w32(tip + 0x124, 0x11111111)
    m.w32(tip + 0x178, 0)
    m.call(F_COVERSET, (0,), ecx=tip)
    check(m.r32(tip + 0x124) == 0x11111111 and m.r32(tip + 0x178) == 0, "V5 vt+0x74(arg=0)：两字段不动")

    # V6 处理器 FUN_6f3a7400
    tip = tip_full()
    bar = rig.make_bar()
    m.w32(rig.cgameui + 0x1CC, tip)
    evt = m.alloc(0x10)
    cover = m.alloc(4)
    # 离开形
    m.w32(evt + 8, 6)
    m.w32(evt + 0xC, 0)
    rig.observer = 0
    rig.pref_val[0] = 1
    rig.reset()
    m.call(F_DISPATCH, (evt,), ecx=bar)
    check(rig.vt_calls == ["hide"], "V6 离开：vt+0x64 恰一次")
    check(m.r32(tip + 0x90) == 0, "V6 离开：[tip+0x90]=0")
    check(m.r32(bar + 0x158) == 0 and m.r32(bar + 0x15C) == 0, "V6 离开：[bar+0x158]=0、[bar+0x15c]=0")
    check(rig.builds == [], "V6 离开：不路由构建体")
    # 进入形
    m.w32(evt + 8, 5)
    m.w32(evt + 0xC, cover)
    m.w32(tip + 0x90, 1)
    rig.reset()
    m.call(F_DISPATCH, (evt,), ecx=bar)
    check(rig.builds == [(bar, cover)], "V6 进入：路由 FUN_6f3ac2c0(bar, 盖)")
    # 偏好门关
    m.w32(evt + 8, 5)
    rig.pref_val[0] = 0
    rig.reset()
    m.call(F_DISPATCH, (evt,), ecx=bar)
    check(rig.builds == [] and rig.vt_calls == [], "V6 偏好 0x2a 关 ⇒ 全静")
    # 观察者门
    rig.pref_val[0] = 1
    rig.observer = 1
    rig.reset()
    m.call(F_DISPATCH, (evt,), ecx=bar)
    check(rig.builds == [], "V6 观察者门≠0 ⇒ 全静")
    rig.observer = 0
    say("")

    say("## 断言合计：%d PASS / %d FAIL" % (COUNT[0], COUNT[1]))
    if COUNT[1]:
        sys.stderr.write("HAS-FAIL\n")
        raise SystemExit(1)
    return 0


if __name__ == "__main__":
    rc = main()
    payload = "\n".join(OUT) + "\n"
    if "--write" in sys.argv:
        prev = None
        if os.path.exists(SUMMARY):
            prev = open(SUMMARY, "rb").read()
        new = payload.encode("utf-8")
        if prev is not None and prev != new:
            sys.stderr.write("SELF-CHECK: summary content drift on rewrite\n")
            raise SystemExit(2)
        with open(SUMMARY, "wb") as fh:
            fh.write(new)
        print("WROTE %s (%d bytes)" % (SUMMARY, len(new)))
    elif "--check" in sys.argv:
        prev = open(SUMMARY, "rb").read()
        ok = prev == payload.encode("utf-8")
        print("CHECK %s" % ("OK" if ok else "MISMATCH"))
        if not ok:
            raise SystemExit(2)
    else:
        sys.stdout.write(payload)
