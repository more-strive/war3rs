#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333_minimap_emu.py — E-0333 对局小地图（CMinimap）换算式真字节执行对拍探针 v1（2026-12-05 HUD-EV 取证窗 Q2）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、零 War3.exe 启动／attach、零 crates\\ 触碰。
通道：uc_emu32（unicorn x86-32）执行 Game.dll 真实字节。被测体（全部真字节，零替身）：
  叶函数：矩阵乘 FUN_6f1a8140（3×3 列主序 C=A×B）、向量变换 FUN_6f0d0c20（out[r] = ((v.x·m[r] + v.y·m[3+r]) + v.z·m[6+r])）、
          点累加变换 FUN_6f1ab2d0（acc[0x24+r·4] += 同式）；
  函数体内切片（自起址执行到止址，止址站点钩取数后置 EIP＝哨兵；切片内无调用、无替身）：
    ping 写入 FUN_6f393280 片段 0x6f3932de..0x6f3933d6（世界→像素＋钳制）、
    Draw FUN_6f3a3120 三片段：相机目标→像素 0x6f3a3220..0x6f3a32ba、视口矩形四角偏移 0x6f3a34b5..0x6f3a361f、alpha 脉冲 0x6f3a377d..0x6f3a37ca、
    按下 FUN_6f3a2e10 片段 0x6f3a2ebf..0x6f3a2f18（(u,v)→世界）、拖拽 FUN_6f3a2fa0 片段 0x6f3a301b..0x6f3a3099（同式＋拖拽事件填充）；
    ctor FUN_6f382140 三片段：渐变表填充 0x6f382ed1..0x6f382eec（[edi+0x5fc][i]=0xff−i）、两处容器长度写 0x6f382f27..0x6f382f34／0x6f382feb..0x6f382ff8
    （E-0259「in_ECX[0x17e]=0x100、0x17f[i]=0xff−i、0x68=2／0x6c=2」的 dword 下标读法：+0x5f8／+0x5fc／+0x1a0／+0x1b0）。
  未对拍（阻塞分支，见详情档）：基矩阵 +0x654／+0x678／+0x69c／+0x708／+0x6e4 的构建（FUN_6f0d3340→0x6f1a85a0／0x6f1a9110）、
    重建体内矩阵合成段（四条 movdqu 写站的来源）、相机视口地面多边形与裁剪、单位点两遍绘制、事件结构 +0x24／+0x28 的产生方；
    无穷大与「无效运算默认 NaN」的位型不在建模集内（输入只含有限值与单个传入的 NaN）。
合成内存：CMinimap（0x818 字节零填充，只写矩阵与钳制域）、ping 环表（16×0x28）、事件对象、成栈上的 ebp 帧（帧输入由节预置）。
对拍：每节独立 Python 模型——每步 float32 运算用有理数精确求值后单次「最近偶」舍入到 float32（含次正规），次序照指令流；逐例逐位比对。
确定性：无时间戳；连续两次运行输出同 sha256。断言不过不写摘要。
用法：python -I probe_e0333_minimap_emu.py [--write | --check]（语义同 probe_e0333_hudres_emu.py）。
"""
import hashlib
import math
import os
import struct
import sys
from fractions import Fraction

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333-minimap-emu.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32 as uc  # noqa: E402（import 失败时自动把 <仓库>/.local/pylib 并入 sys.path）
unicorn = uc.unicorn
from unicorn import x86_const as xr  # noqa: E402

SHA_GAME = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
OUT, COUNT = [], [0, 0]
NAN = float("nan")
TWO = Fraction(2)

# ── 地址（Game.dll 首选基址）──
F_MATMUL, F_VECXFM, F_W2S = 0x6F1A8140, 0x6F0D0C20, 0x6F1AB2D0
SL_PING = (0x6F3932DE, 0x6F3933D6)      # FUN_6f393280：世界→像素＋钳制（止于置活动位 0x6f3933d6 前）
SL_CAM = (0x6F3A3220, 0x6F3A32BA)       # Draw：相机目标→像素（起于 x／y 两处装载；止于 call 0x6f0e3a00 前）
SL_VIEW = (0x6F3A34B5, 0x6F3A361F)      # Draw：视口矩形四角偏移（止于 call 0x6f0e38e0 前）
SL_ALPHA = (0x6F3A377D, 0x6F3A37CA)     # Draw：alpha 脉冲（止于写色 [esp] 前）
SL_PRESS = (0x6F3A2EBF, 0x6F3A2F18)     # 按下：(u,v)→世界（止于 call 0x6f383100 前）
SL_DRAG = (0x6F3A301B, 0x6F3A3099)      # 拖拽：(u,v)→世界＋拖拽事件填充（止于虚派发前）
SL_GRAD = (0x6F382ED1, 0x6F382EEC)     # ctor FUN_6f382140：渐变表填充（[edi+0x5fc][i]=0xff−i；止于 mov edx,2）
SL_CAP1 = (0x6F382F27, 0x6F382F34)     # ctor：lea eax,[edi+0x19c]；[eax+4]=2（止于 xor eax,eax）
SL_CAP2 = (0x6F382FEB, 0x6F382FF8)     # ctor：lea eax,[edi+0x1ac]；[eax+4]=2
P_PERIOD = 0x6FB69BAC                   # .data 浮点：alpha 脉冲周期 T（像内初值 1.0f）
M_PING, M_CLICK = 0x750, 0x72C          # M(+0x750) 世界→小地图像素；M(+0x72c) 小地图→世界
VT_DRAG_EVT = 0x6F992578                # CMinimapDragEvent 虚表
REG = {"eax": xr.UC_X86_REG_EAX, "ebx": xr.UC_X86_REG_EBX, "ecx": xr.UC_X86_REG_ECX, "edx": xr.UC_X86_REG_EDX,
       "esi": xr.UC_X86_REG_ESI, "edi": xr.UC_X86_REG_EDI}


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say(("[PASS] " if ok else "[FAIL] ") + what)
    return ok


def sha(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


# ── float32 精确模型 ──
def bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def val(b):
    return struct.unpack("<f", struct.pack("<I", b & 0xFFFFFFFF))[0]


def sbit(x):
    return bool(bits(x) >> 31)


def rnd(q):
    """有理数 q → float32「最近偶」单次舍入（含次正规、溢出），回 Python float（float32 值在双精度中精确）。"""
    if q == 0:
        return 0.0
    neg = q < 0
    if neg:
        q = -q
    e = q.numerator.bit_length() - q.denominator.bit_length()
    below = q.numerator < (q.denominator << e) if e >= 0 else (q.numerator << -e) < q.denominator
    if below:
        e -= 1
    if e > 127:
        return -math.inf if neg else math.inf
    k = -149 if e < -126 else e - 23
    n = round(q / (TWO ** k))
    if e >= -126 and n == 1 << 24:
        e += 1
        k = e - 23
        n >>= 1
    v = float(n) * (2.0 ** k)
    return -v if neg else v


def fadd(a, b):
    if a != a or b != b:
        return NAN
    if a == 0 and b == 0:
        return -0.0 if sbit(a) and sbit(b) else 0.0
    return rnd(Fraction(a) + Fraction(b))


def fmul(a, b):
    if a != a or b != b:
        return NAN
    if a == 0 or b == 0:
        return -0.0 if sbit(a) != sbit(b) else 0.0
    return rnd(Fraction(a) * Fraction(b))


def fdiv(a, b):
    if a != a or b != b:
        return NAN
    if a == 0:
        return -0.0 if sbit(a) != sbit(b) else 0.0
    return rnd(Fraction(a) / Fraction(b))


def fneg(x):
    """xorps／subss 取负语义：翻转符号位（+0.0→−0.0）；NaN 位型原样翻转符号。"""
    return val(bits(x) ^ 0x80000000)


def apply(M, v0, v1, v2=1.0):
    """FUN_6f0d0c20／各切片同构式：out[r] = ((v0·m[r] + v1·m[3+r]) + v2·m[6+r])，m 为 9 元存储序。"""
    return [fadd(fadd(fmul(v0, M[r]), fmul(v1, M[3 + r])), fmul(v2, M[6 + r])) for r in range(3)]


def clamp(v, lo, hi):
    """comiss lo,v；ja→lo；否则 comiss v,hi；jbe→v（无序亦走 jbe）；否则 hi。"""
    if lo > v:
        return lo
    if v <= hi or v != v or hi != hi:
        return v
    return hi


class Lcg:
    def __init__(self, seed):
        self.s = seed

    def u32(self):
        self.s = (self.s * 1103515245 + 12345) & 0x7FFFFFFF
        return self.s

    def fbits(self):
        """随机有限 float32 位型：尾数全随机、指数落 [2^−20, 2^20)。"""
        r = self.u32()
        return ((r >> 15) & 1) << 31 | (107 + ((r >> 23) & 0xFF) % 41) << 23 | (r & 0x7FFFFF)

    def f(self):
        return val(self.fbits())


def put_mat(rig, obj, off, M):
    rig.wf(obj + off, *M)


class Rig(uc.Machine):
    def slice(self, span, regs, take, pre=None):
        """自 span[0] 执行到 span[1]（不含）：regs＝通用寄存器初值（其余置毒值）；pre(machine, frame)→帧输入预置；take(machine)→止点取数。"""
        mu = self.mu
        frame = uc.STACK_TOP - 0x800
        for k, nm in enumerate(("eax", "ebx", "ecx", "edx", "esi", "edi")):
            mu.reg_write(REG[nm], uc.POISON + k * 0x1000)
        mu.reg_write(xr.UC_X86_REG_EBP, frame)
        mu.reg_write(xr.UC_X86_REG_ESP, frame - 0x200)
        for nm, v in regs.items():
            mu.reg_write(REG[nm], v & 0xFFFFFFFF)
        for i in range(8):
            mu.reg_write(getattr(xr, "UC_X86_REG_XMM%d" % i), 0)
        mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
        self.w(frame - 0x400, b"\0" * 0x500)
        if pre is not None:
            pre(self, frame)
        out = {}

        def stop(m):
            out.update(take(m))
            m.mu.reg_write(xr.UC_X86_REG_EIP, uc.MAGIC)

        self.site_hooks[span[1]] = stop
        h = mu.hook_add(unicorn.UC_HOOK_CODE, self._site_cb, begin=span[1], end=span[1])
        self.pending_error = None
        try:
            mu.emu_start(span[0], uc.MAGIC, 0, 200000)
        except unicorn.UcError as ex:
            raise uc.EmuError("切片模拟异常 %s @0x%08x（起址 0x%08x）" % (ex, mu.reg_read(xr.UC_X86_REG_EIP), span[0])) from None
        finally:
            mu.hook_del(h)
            del self.site_hooks[span[1]]
        if self.pending_error is not None:
            raise self.pending_error
        if mu.reg_read(xr.UC_X86_REG_EIP) != uc.MAGIC:
            raise uc.EmuError("切片未达止址 0x%08x（eip=0x%08x）" % (span[1], mu.reg_read(xr.UC_X86_REG_EIP)))
        return out


# ═══════════════════ 节 ═══════════════════
def sec_matmul(rig):
    say("")
    say("§1 矩阵乘 FUN_6f1a8140(ecx=dst, edx=B, 栈参 A；ret 4)：3×3 列主序 C=A×B——C[3c+r] = ((A[r]·B[3c] + A[3+r]·B[3c+1]) + A[6+r]·B[3c+2])；eax=dst")
    g, bad = Lcg(11), []
    for k in range(64):
        A = [g.f() for _ in range(9)]
        B = [g.f() for _ in range(9)]
        if k == 0:
            A = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
        if k == 1:
            B = [-0.0] * 9
        a, bb, dst = rig.alloc(36), rig.alloc(36), rig.alloc(36)
        rig.wf(a, *A)
        rig.wf(bb, *B)
        rig.w32(dst, *([0xDEADBEEF] * 9))
        eax, _ = rig.call(F_MATMUL, args=(a,), ecx=dst, edx=bb)
        want = [bits(fadd(fadd(fmul(A[r], B[3 * c]), fmul(A[3 + r], B[3 * c + 1])), fmul(A[6 + r], B[3 * c + 2])))
                for c in range(3) for r in range(3)]
        got = rig.r32(dst, 9)
        if got != want or eax != dst:
            bad.append((k, got, want))
    check(not bad, "64 例九元逐位一致（含 eax=dst；例 0 恒等左因子、例 1 全 −0.0 右因子 ⇒ 符号随 A；随机尾数／指数 [2^−20,2^20)）%s" % ("" if not bad else " 不符=%r" % bad[:2]))


def sec_vecxfm(rig):
    say("")
    say("§2 向量变换 FUN_6f0d0c20(ecx=out, edx=v, 栈参 M；ret 4)：out[r] = ((v.x·m[r] + v.y·m[3+r]) + v.z·m[6+r])；eax=out")
    g, bad = Lcg(22), []
    for k in range(64):
        M = [g.f() for _ in range(9)]
        v = [1.0, 0.0, 0.0] if k == 0 else [g.f() for _ in range(3)]
        mo, vo, out = rig.alloc(36), rig.alloc(12), rig.alloc(12)
        rig.wf(mo, *M)
        rig.wf(vo, *v)
        rig.w32(out, 0xDEADBEEF, 0xDEADBEEF, 0xDEADBEEF)
        eax, _ = rig.call(F_VECXFM, args=(mo,), ecx=out, edx=vo)
        want = [bits(x) for x in apply(M, *v)]
        got = rig.r32(out, 3)
        if got != want or eax != out:
            bad.append((k, got, want))
    check(not bad, "64 例三元逐位一致（含 eax=out；例 0 v=(1,0,0) ⇒ out=(m[0], m[1], m[2])）%s" % ("" if not bad else " 不符=%r" % bad[:2]))


def sec_w2s(rig):
    say("")
    say("§3 点累加变换 FUN_6f1ab2d0(ecx=状态块, 栈参 点 p；ret 4)：acc[0x24+r·4] = acc + ((p.x·b[r] + p.y·b[3+r]) + p.z·b[6+r])，b=状态块 +0..+0x20")
    g, bad = Lcg(33), []
    for k in range(64):
        B = [g.f() for _ in range(9)]
        p = [g.f() for _ in range(3)]
        acc = [g.f() for _ in range(3)]
        st, po = rig.alloc(0x40), rig.alloc(12)
        rig.wf(st, *B)
        rig.wf(st + 0x24, *acc)
        rig.wf(st + 0x34, 7.5)
        rig.wf(po, *p)
        s = apply(B, *p)
        want = [bits(fadd(acc[r], s[r])) for r in range(3)]
        rig.call(F_W2S, args=(po,), ecx=st)
        got = rig.r32(st + 0x24, 3) + rig.r32(st + 0x34, 1)
        if got != want + [bits(7.5)]:
            bad.append((k, got, want))
    check(not bad, "64 例累加器三元逐位一致；+0x34 哨兵不变%s" % ("" if not bad else " 不符=%r" % bad[:2]))


def sec_ping(rig):
    say("")
    say("§4 ping 写入片段 FUN_6f393280 0x6f3932de..0x6f3933d6（ebx=小地图, edi=环表, esi=槽×0x28, [ebp+8]=x、[ebp+0xc]=y、[ebp+0x10]=z）：")
    say("  (px,py,pz) = apply(M(+0x750), x, y)；px = clamp(px, [+0x648], [+0x650])；py = clamp(py, [+0x644], [+0x64c])；")
    say("  槽 +8／+0xc 先存未钳值后被钳后值覆写；槽 +0x10 存 pz 后清 0；[ebp+0x10] 置 1.0f")
    g, bad = Lcg(44), []
    obj, tab = rig.alloc(0x818), rig.alloc(16 * 0x28)
    rig.w32(obj + 0x5D8, tab)
    rig.w32(obj + 0x5E0, 3)
    cases = [([g.f() for _ in range(9)], g.f() / 64.0, g.f() / 64.0, g.f() / 8.0, g.f() / 8.0 + 300.0) for _ in range(40)]
    cases += [([1.0, 0, 0, 0, 1, 0, 0, 0, 1], 5.0, 7.0, 0.0, 100.0), ([1.0, 0, 0, 0, 1, 0, 0, 0, 1], -5.0, 150.0, 0.0, 100.0),
              ([1.0, 0, 0, 0, 1, 0, 0, 0, 1], 50.0, 50.0, 50.0, 50.0), ([1.0, 0, 0, 0, 1, 0, 0, 0, 1], NAN, 3.0, 0.0, 100.0),
              ([1.0, 0, 0, 0, 1, 0, 0, 0, 1], 3.0, NAN, 0.0, 100.0)]
    rows = []
    for k, (M, x, y, lo, hi) in enumerate(cases):
        put_mat(rig, obj, M_PING, M)
        rig.wf(obj + 0x644, lo)                 # py 下界
        rig.wf(obj + 0x648, lo + 1.0)           # px 下界（两域错开，防串用）
        rig.wf(obj + 0x64C, hi)                 # py 上界
        rig.wf(obj + 0x650, hi + 2.0)           # px 上界
        rig.w32(tab, 0x10000, 0, 0, 0, 0, 0, 0, 0)   # 槽 0：对象指针非 0，其余清零
        out = rig.slice(SL_PING, {"ebx": obj, "edi": tab, "esi": 0}, lambda m: {"px": m.r32(tab + 8), "py": m.r32(tab + 0xC), "pz": m.r32(tab + 0x10),
                                                                              "z1": m.r32(m.mu.reg_read(xr.UC_X86_REG_EBP) + 0x10)},
                        lambda m, fr: m.wf(fr + 8, x, y, 0.0, 2.5))
        px, py, pz = apply(M, x, y)
        want = {"px": bits(clamp(px, lo + 1.0, hi + 2.0)), "py": bits(clamp(py, lo, hi)), "pz": 0, "z1": 0x3F800000}
        if out != want:
            bad.append((k, out, want))
        if 40 <= k <= 44:
            rows.append((x, y, val(out["px"]), val(out["py"])))
    say("  定向例（x, y → px, py）：%s" % rows)
    check(not bad, "45 例（40 随机矩阵＋界内／越界／域退化为点／x 为 NaN／y 为 NaN）槽 +8／+0xc／+0x10 与 [ebp+0x10] 逐位一致%s" % ("" if not bad else " 不符=%r" % bad[:3]))


def sec_cam(rig):
    say("")
    say("§5 Draw 相机目标→像素片段 0x6f3a3220..0x6f3a32ba（edi=小地图；[ebp−0x130]=x、[ebp−0x12c]=y）：[ebp−0x118／−0x11c／−0x114] = apply(M(+0x750), x, y)，无钳制")
    g, bad = Lcg(55), []
    obj = rig.alloc(0x818)

    def take(m):
        bp = m.mu.reg_read(xr.UC_X86_REG_EBP)
        return {"xyz": [m.r32(bp - 0x118), m.r32(bp - 0x11C), m.r32(bp - 0x114)], "in": [m.r32(bp - 0x130), m.r32(bp - 0x12C)]}

    for k in range(40):
        M = [g.f() for _ in range(9)]
        x, y = g.f(), g.f()
        put_mat(rig, obj, M_PING, M)
        out = rig.slice(SL_CAM, {"edi": obj}, take, lambda m, fr: m.wf(fr - 0x130, x, y))
        want = {"xyz": [bits(v) for v in apply(M, x, y)], "in": [bits(x), bits(y)]}
        if out != want:
            bad.append((k, out, want))
    check(not bad, "40 例三元逐位一致（与 §4 同系数同次序，差在无钳制）；两输入未被改写%s" % ("" if not bad else " 不符=%r" % bad[:2]))


def sec_view(rig):
    say("")
    say("§6 Draw 视口矩形片段 0x6f3a34b5..0x6f3a361f（edi=小地图；[ebp−0xe8]／[ebp−0xe4]＝对角 1 的 (x,y)、[ebp−0x108]／[ebp−0x104]＝对角 2 的 (x,y)）：")
    say("  c1 = apply(M(+0x750), x1, y1)，c2 = apply(M(+0x750), x2, y2)；hdx = (c2.x−c1.x)·0.5，hdy = (c2.y−c1.y)·0.5；")
    say("  [+0x584]=(−hdx,hdy,0)、[+0x590]=(−hdx,−hdy,0)、[+0x59c]=(hdx,hdy,0)、[+0x5a8]=(hdx,−hdy,0)（负号＝xorps 符号掩码）")
    g, bad = Lcg(66), []
    obj = rig.alloc(0x818)

    def take(m):
        bp = m.mu.reg_read(xr.UC_X86_REG_EBP)
        return {"w": [m.r32(bp - 0xE8), m.r32(bp - 0xE4), m.r32(bp - 0x108), m.r32(bp - 0x104)], "c": m.r32(obj + 0x584, 12)}

    for k in range(40):
        M = [g.f() for _ in range(9)]
        x1, y1, x2, y2 = (g.f() for _ in range(4))
        put_mat(rig, obj, M_PING, M)
        rig.w32(obj + 0x584, *([0xDEADBEEF] * 12))
        out = rig.slice(SL_VIEW, {"edi": obj}, take, lambda m, fr: (m.wf(fr - 0xE8, x1, y1), m.wf(fr - 0x108, x2, y2)))
        c1, c2 = apply(M, x1, y1), apply(M, x2, y2)
        hdx, hdy = fmul(fadd(c2[0], fneg(c1[0])), 0.5), fmul(fadd(c2[1], fneg(c1[1])), 0.5)
        bx, by = bits(hdx), bits(hdy)
        want_c = [bx ^ 0x80000000, by, 0, bx ^ 0x80000000, by ^ 0x80000000, 0, bx, by, 0, bx, by ^ 0x80000000, 0]
        if out["c"] != want_c or out["w"] != [bits(x1), bits(y1), bits(x2), bits(y2)]:
            bad.append((k, out["c"], want_c))
    check(not bad, "40 例四角 12 元逐位一致（z 恒 +0.0）；四个输入量未被改写%s" % ("" if not bad else " 不符=%r" % bad[:2]))


def sec_click(rig):
    say("")
    say("§7 按下片段 0x6f3a2ebf..0x6f3a2f18（esi=小地图, edi=事件；u=[evt+0x24]、v=[evt+0x28]）：wx = ((v·m[3] + u·m[0]) + m[6])，wy = ((u·m[1] + v·m[4]) + m[7])，m=M(+0x72c)")
    g, bad = Lcg(77), []
    obj, evt = rig.alloc(0x818), rig.alloc(0x40)
    for k in range(40):
        M = [g.f() for _ in range(9)]
        u, v = (0.0, 0.0) if k == 0 else (g.f(), g.f())
        put_mat(rig, obj, M_CLICK, M)
        rig.wf(evt + 0x24, u, v)
        out = rig.slice(SL_PRESS, {"esi": obj, "edi": evt}, lambda m: (lambda bp: {"p": [m.r32(bp + 8), m.r32(bp - 0x10)]})(
            m.mu.reg_read(xr.UC_X86_REG_EBP)))
        if out["p"] != [bits(w) for w in apply(M, u, v)[:2]]:
            bad.append((k, out["p"], apply(M, u, v)[:2]))
    check(not bad, "40 例（含 u=v=0 ⇒ (m[6], m[7] 常数列)）[ebp+8]／[ebp−0x10] 逐位一致%s" % ("" if not bad else " 不符=%r" % bad[:2]))
    say("")
    say("§8 拖拽片段 0x6f3a301b..0x6f3a3099（同系数；eax=0 为门查询返回值，[esi+0x60c]=拖拽中按钮）：")
    say("  [ebp−0x28]=0x6f992578（CMinimapDragEvent 虚表）、[ebp−0x20]=0x10065、[ebp−0x18]=按钮、[ebp−0x14]=wx、[ebp−0x10]=wy；[ebp−0x24]／[ebp−0x1c]／[ebp−4]=0")
    bad = []
    for k in range(20):
        M = [g.f() for _ in range(9)]
        u, v, btn = g.f(), g.f(), g.u32() | 1
        put_mat(rig, obj, M_CLICK, M)
        rig.wf(evt + 0x24, u, v)
        rig.w32(obj + 0x60C, btn)
        out = rig.slice(SL_DRAG, {"esi": obj, "edi": evt, "eax": 0}, lambda m: (lambda bp: {"ev": [m.r32(bp + d) for d in (-0x28, -0x24, -0x20, -0x1C, -0x18, -0x14, -0x10, -4)]})(
            m.mu.reg_read(xr.UC_X86_REG_EBP)))
        wx, wy = apply(M, u, v)[:2]
        if out["ev"] != [VT_DRAG_EVT, 0, 0x10065, 0, btn, bits(wx), bits(wy), 0]:
            bad.append((k, out["ev"]))
    check(not bad, "20 例事件块八元（虚表／+4／+8=0x10065／+0xc／+0x10 按钮／+0x14 wx／+0x18 wy／[ebp−4]）逐位一致%s" % ("" if not bad else " 不符=%r" % bad[:2]))


def sec_alpha(rig):
    say("")
    say("§9 Draw alpha 脉冲片段 0x6f3a377d..0x6f3a37ca（edi=小地图；t=[+0x404]，T=[0x6fb69bac]）：")
    say("  t′ = (t ≤ T) ? t : 2.0f − t（comiss 无序亦走此支）；alpha = cvttss2si(t′/T·127.0f + 128.0f) 取低 8 位；色 = alpha << 24")
    obj = rig.alloc(0x818)
    bad, rows = [], []
    k = 0
    for T in (1.0, 2.0, 0.75):
        rig.wf(P_PERIOD, T)
        for t in (0.0, T * 0.25, T, T * 1.5, T * 2.0, T * 2.5, -1.0, NAN):
            rig.wf(obj + 0x404, t)
            out = rig.slice(SL_ALPHA, {"edi": obj}, lambda m: {"eax": m.mu.reg_read(xr.UC_X86_REG_EAX)})
            tp = t if t <= T or t != t else fadd(2.0, fneg(t))
            q = fadd(fmul(fdiv(tp, T), 127.0), 128.0)
            a = 0x80000000 if q != q or not -2147483648.0 <= q < 2147483648.0 else int(q)
            want = (a & 0xFF) << 24
            if out["eax"] != want:
                bad.append((k, T, t, out["eax"], want))
            if T == 2.0:
                rows.append(out["eax"] >> 24)
            k += 1
    say("  T=2.0 时 (t=0, 0.5, 2, 3, 4, 5, −1, NaN) → alpha：%s" % rows)
    check(not bad, "24 例 eax 逐位一致（含 t=0／t=T／t=2T 周期折返／越周期／t<0／NaN ⇒ cvttss2si 定值 0x80000000 取低 8 位＝0）%s" % ("" if not bad else " 不符=%r" % bad[:3]))
    rig.wf(P_PERIOD, 1.0)      # 复位像内 .data 合成写（像内初值 1.0f）


def sec_ctor(rig):
    say("")
    say("§10 ctor FUN_6f382140 渐变表片段 0x6f382ed1..0x6f382eec（edi=小地图；表指针=[edi+0x5fc]）：表[i] = 0xff − i，i = 0..0xff；表外一字不写")
    obj = rig.alloc(0x818)
    bad = []
    for k, guard in enumerate((0xDEADBEEF, 0x13572468)):
        tab = rig.alloc(4 * (0x100 + 3))
        rig.w32(tab, *([guard] * (0x100 + 3)))
        rig.w32(obj + 0x5FC, tab + 4)       # 表起点前后各留哨兵
        out = rig.slice(SL_GRAD, {"edi": obj}, lambda m: {"edx": m.mu.reg_read(xr.UC_X86_REG_EDX)})
        got = rig.r32(tab, 0x100 + 3)
        want = [guard] + [0xFF - i for i in range(0x100)] + [guard, guard]
        if got != want or out["edx"] != 0x100:
            bad.append((k, [hex(x) for x in got[:5]], [hex(x) for x in got[-5:]]))
    check(not bad, "2 例（两种哨兵；表前 1 项／表后 2 项哨兵不变）256 项逐项一致%s" % ("" if not bad else " 不符=%r" % bad[:2]))
    say("")
    say("§11 ctor 两处容器长度写 0x6f382f27..0x6f382f34／0x6f382feb..0x6f382ff8（edi=小地图）：lea eax,[edi+0x19c]／[edi+0x1ac] 后 [eax+4]=2 ⇒ [+0x1a0]=2、[+0x1b0]=2")
    bad = []
    for span, base in ((SL_CAP1, 0x19C), (SL_CAP2, 0x1AC)):
        rig.w32(obj + 0x19C, *([0xDEADBEEF] * 7))      # +0x19c..+0x1b4 七槽全置哨兵
        out = rig.slice(span, {"edi": obj}, lambda m: {"eax": m.mu.reg_read(xr.UC_X86_REG_EAX)})
        got = rig.r32(obj + 0x19C, 7)
        want = [2 if 0x19C + 4 * i == base + 4 else 0xDEADBEEF for i in range(7)]
        if out["eax"] != obj + base or got != want:
            bad.append((hex(span[0]), hex(out["eax"] - obj), [hex(x) for x in got]))
    check(not bad, "2 站 eax＝容器基址（+0x19c／+0x1ac）、仅 +0x1a0／+0x1b0 两槽写 2（邻槽哨兵不变）%s" % ("" if not bad else " 不符=%r" % bad[:2]))


def main():
    check(sha(GAME) == SHA_GAME, "Game.dll sha256 = 基线")
    rig = Rig(GAME)
    sec_matmul(rig)
    sec_vecxfm(rig)
    sec_w2s(rig)
    sec_ping(rig)
    sec_cam(rig)
    sec_view(rig)
    sec_click(rig)
    sec_alpha(rig)
    sec_ctor(rig)
    say("")
    say("合计：PASS %d／FAIL %d" % (COUNT[0], COUNT[1]))
    text = "\n".join(OUT) + "\n"
    mode = [a for a in sys.argv[1:] if a in ("--write", "--check")]
    if mode and mode[0] == "--write":
        if COUNT[1]:
            print(text, end="")
            raise SystemExit("断言不过，不写摘要（FAIL=%d）" % COUNT[1])
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        print("已写出 %s（%d 字节，sha256 %s）" % (SUMMARY, len(text.encode("utf-8")), hashlib.sha256(text.encode("utf-8")).hexdigest()))
        return 0
    if mode and mode[0] == "--check":
        with open(SUMMARY, "rb") as fh:
            want = fh.read()
        if want != text.encode("utf-8"):
            raise SystemExit("--check 不一致：在档摘要与本次输出不同")
        print("--check 一致（%d 字节，sha256 %s）" % (len(want), hashlib.sha256(want).hexdigest()))
        return 0
    print(text, end="")
    return 0 if COUNT[1] == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
