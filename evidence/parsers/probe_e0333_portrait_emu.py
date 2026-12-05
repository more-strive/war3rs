#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333_portrait_emu.py — E-0333 对局肖像／信息面板与 HP·MP 条 真字节执行对拍探针 v1（2026-12-05 HUD-EV 取证窗 Q3＋Q4）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、零 War3.exe 启动／attach、零 crates\\ 触碰。
通道：uc_emu32（unicorn x86-32）执行 Game.dll 真实字节。被测体（全部真字节）：
  软浮点三原语：乘 FUN_6f0527e0（整数码自写乘，下溢冲零）、近似倒数 FUN_6f053ff0（查表 0x6f952fc0 1025 项＋一步修正）、
      「安全除」FUN_6f052af0（位型相等→1.0f，否则 b·recip(a)）；
  生命比例 FUN_6f398ff0（CUnit vt+0x12c／+0x130 两虚取值→安全除）、上限读取 FUN_6f03ae60（[提供者+0x84]）、
  肖像 HP 文本色段 FUN_6f3bb8c0 片段 0x6f3bbdb2..0x6f3bbe47（切片内调真字节 FUN_6f398ff0，无替身）；
  信息条按索引取 Detail 帧 FUN_6f398dd0（跳转表 0x6f398e30）、Detail 切换 FUN_6f3b1220、
  单位外观定义查表 FUN_6f327020（哈希 FUN_6f17a710 真字节；桶链合成于 BSS 全局 0x6fbe6130／0x6fbe6138）与字段读取壳 FUN_6f324cd0（[节点+0x38]）；
  肖像 SetUnit FUN_6f3bd260（流程：门→类型键→去抖→取路径→装载→上色→换对象→双条→显隐→挂回调）。
替身面（头注如实列出，皆非被测算式；只记实参或回给定状态）：
  生命／上限虚槽 vt+0x12c／+0x130（合成虚表，回 rig 内 life／max）、句柄解析 FUN_6f037350（回提供者并记实参）、
  查表未命中的节点分配 FUN_6f32d970（回合成零节点，虚槽 0 记调用）、
  SetUnit 节：变体查询 FUN_6f46f440、路径壳 FUN_6f324cd0、模型装载 FUN_6f3b2ce0、存 wrapper FUN_6f3aeeb0、模型帧取 FUN_6f0a3300、
      所有者色 FUN_6f339390、顶点色 FUN_6f184f00、引用赋值 FUN_6f256b50（只做 *dst=*src，不计引用）、双条刷新 FUN_6f3bb8c0、
      存活查询 FUN_6f66ea60、显／隐 FUN_6f0bf8d0／6f0bfa70、回调注册 FUN_6f18edb0／6f18ec00、清肖像 FUN_6f38f650、wrapper 虚槽 +0x64 与 +0。
  未对拍（阻塞分支，见详情档）：GetLife FUN_6f03adf0 钳制式（在库 E-0314，只引用不复测）、肖像文本刷新门与条几何、
      FUN_6f3b2ce0 内部模型装载链、Detail 切换后各 Detail 体自身的刷新、世界空间血条发射体（未定位）。
对拍：每节独立 Python 模型——整数码运算按 32 位回绕逐指令转写；float32 运算用有理数精确求值后单次「最近偶」舍入；逐例逐位比对。
确定性：无时间戳；连续两次运行输出同 sha256。断言不过不写摘要。
用法：python -I probe_e0333_portrait_emu.py [--write | --check]（语义同 probe_e0333_hudres_emu.py）。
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
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333-portrait-emu.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32 as uc  # noqa: E402（import 失败时自动把 <仓库>/.local/pylib 并入 sys.path）
from unicorn import x86_const as xr  # noqa: E402
import probe_e0333_minimap_emu as mm  # noqa: E402（bits／val／rnd／fadd／fmul／fdiv／fneg／Lcg／Rig.slice 复用）

bits, val, rnd, fadd, fmul, fdiv, fneg, Lcg = mm.bits, mm.val, mm.rnd, mm.fadd, mm.fmul, mm.fdiv, mm.fneg, mm.Lcg

SHA_GAME = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
OUT, COUNT, M32 = [], [0, 0], 0xFFFFFFFF
NAN = float("nan")
F_MUL, F_RECIP, F_DIV, F_FRAC = 0x6F0527E0, 0x6F053FF0, 0x6F052AF0, 0x6F398FF0
F_MAXSTAT, F_RESOLVE, F_HASH, F_LOOKUP, F_PATH = 0x6F03AE60, 0x6F037350, 0x6F17A710, 0x6F327020, 0x6F324CD0
F_NODEALLOC, F_GETIDX, F_SWITCH, F_SETUNIT = 0x6F32D970, 0x6F398DD0, 0x6F3B1220, 0x6F3BD260
P_BUCKETS, P_MASK, P_NODEMGR = 0x6FBE6130, 0x6FBE6138, 0x6FBE6114
T_RECIP = 0x6F952FC0                      # .rdata 倒数表 1025×int（两张步距 4 的表首尾相接）
P_ZERO = 0x6FBB81D4                       # .data 浮点单元：0.0f（在库 E-0250，写站 FUN_6f001a30）
SL_HP = (0x6F3BBDB2, 0x6F3BBE47)         # 肖像 HP 文本色段（起于取对象、止于对 MP 条设色前）
C_06, C_05, C_255, C_2, C_03, C_08 = val(0x3F19999A), 0.5, 255.0, 2.0, val(0x3E99999A), val(0x3F4CCCCD)
ECX, EDX = xr.UC_X86_REG_ECX, xr.UC_X86_REG_EDX


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say(("[PASS] " if ok else "[FAIL] ") + what)
    return ok


def sar(v, n):
    """32 位算术右移（结果按 32 位截断）。"""
    v &= M32
    return ((v >> n) - (1 << (32 - n))) & M32 if v & 0x80000000 else v >> n


# ═══════════════════ 软浮点模型（逐指令转写） ═══════════════════
def safemul(a, b):
    """FUN_6f0527e0(ecx=out, edx=&b, 栈参 &a；ret 4)：*out = a·b（整数码自写；阶码和回绕或下溢→0）。"""
    sign = (a ^ b) & 0x80000000
    ea, eb = a & 0x7F800000, b & 0x7F800000
    ma, mb = a & 0x7FFFFF, b & 0x7FFFFF
    if mb == 0 or ma == 0:                  # 零尾数：±2^k、±0、inf、尾数为 0 的 NaN
        if ea == 0 or eb == 0:
            return 0
        ecx = (ea + 0xC0800000) & M32
        eax = (eb + ecx) & M32
        ecx = eax
        eax = (eax + 0xFF800000) & M32
        ecx |= ma
        eax = (~sar(eax, 31)) & M32
        ecx |= mb
        ecx |= sign
        return ecx & eax
    ma |= 0xFF800000
    mb |= 0xFF800000
    esi = (eb - 0x3F800000) & M32
    eax, ebx = (ma << 8) & M32, (mb << 8) & M32
    esi = (esi + ea) & M32
    edx = (eax * ebx) >> 32
    cl = edx >> 31
    edx >>= cl
    edx >>= 7
    eax = (esi - 0x800000) & M32
    ecx = ((cl << 23) + esi) & M32
    edx = (edx & 0x7FFFFF) | ecx | sign
    return edx & ((~sar(eax, 31)) & M32)


def recip(x, T):
    """FUN_6f053ff0(ecx=&out, edx=&x)：*out ≈ 1/x——查表 T（0x6f952fc0，T[i+1] 为第二表项）＋一步修正；阶码字段 <1 → 0。"""
    ebx = x
    esi = ebx & 0x7FFFFF
    edx = esi >> 13
    esi = (esi << 19) & M32
    ecx = (((esi >> 13) | esi) & M32) >> 13
    ecx |= esi
    edi = T[edx]
    eax = (edi - T[edx + 1]) & M32
    eax_exp = ebx & 0x7F800000
    edi = (edi - ((eax * ecx) >> 32)) & M32
    edi = (edi - eax_exp) & M32
    ebx &= 0x80000000
    edi = (edi + 0x7E800000) & M32
    ebx |= edi
    eax = (~sar((edi - 0x800000) & M32, 31)) & M32
    return ebx & eax


def safediv(a, b):
    """FUN_6f052af0(ecx=&out, edx=&b, 栈参 &a；ret 4)：a、b 位型相等→1.0f，否则 *out = b·recip(a)。"""
    return 0x3F800000 if a == b else safemul(b, recip(a, TB))   # a=栈参（被除数），b=edx（除数）⇒ b·recip(a)


def life_frac(life, mx):
    """FUN_6f398ff0(ecx=unit, 栈参 &out；ret 4)：上限与 0.0f（[0x6fbb81d4]）comiss 相等（±0）→0.0f；否则安全除（无序亦走除）。"""
    return 0 if mx in (0, 0x80000000) else safediv(mx, life)


def cvtt(x):
    """cvttss2si：向零截断；NaN／越界→0x80000000。"""
    if x != x or not -2147483648.0 <= x < 2147483648.0:
        return 0x80000000
    return int(x) & M32


def sgn(x):
    return math.copysign(1.0, x)


def fadd2(a, b):
    """SSE 加减（含 ±inf；inf−inf→NaN）；有限值走精确模型。"""
    if math.isinf(a) or math.isinf(b):
        if math.isinf(a) and math.isinf(b) and sgn(a) != sgn(b):
            return NAN
        return a if math.isinf(a) else b
    return fadd(a, b)


def fmul2(a, b):
    """SSE 乘（含 ±inf；inf·0→NaN）。"""
    if math.isinf(a) or math.isinf(b):
        if a == 0 or b == 0:
            return NAN
        return math.copysign(math.inf, sgn(a) * sgn(b))
    return fmul(a, b)


def fdiv2(a, b):
    """SSE 除（含 ±inf；inf÷inf→NaN；有限÷inf→±0）。"""
    if math.isinf(a) or math.isinf(b):
        if math.isinf(a):
            return NAN if math.isinf(b) else math.copysign(math.inf, sgn(a) * sgn(b))
        return 0.0 if sgn(a) == sgn(b) else -0.0
    return fdiv(a, b)


def hp_color(frac):
    """肖像 HP 文本色段（frac=float32 值）：字节序 [ebp−0x11c]=B=0、−0x11b=G、−0x11a=R、−0x119=A=0xff。"""
    if frac > C_06:
        g, r = 0xFF, cvtt(fadd2(255.0, fneg(fmul2(fmul2(fadd2(frac, fneg(C_05)), C_255), C_2)))) & 0xFF
    elif frac > C_03:
        r, g = 0xFF, cvtt(fmul2(fdiv2(frac, C_06), C_255)) & 0xFF
    else:
        r, g = 0xFF, cvtt(fmul2(fdiv2(frac, C_08), C_255)) & 0xFF
    return 0xFF000000 | (r << 16) | (g << 8)


TB = []


def ulps(x, y):
    """两个 float32 值相距多少个 float32 步长（按较小者的末位计，四舍五入）。"""
    if x == y:
        return 0
    lo = min(abs(x), abs(y))
    if lo == 0:
        return 1 << 30
    e = math.frexp(lo)[1]
    step = math.ldexp(1.0, e - 24) if e >= -125 else 2.0 ** -149     # float32 末位（正规／次正规）
    return int(round(abs(x - y) / step))


# ═══════════════════ 合成内存小工具 ═══════════════════
class Rig(mm.Rig):
    def __init__(self, dll):
        self.log = []
        super().__init__(dll)
        self.mu.mem_map(0, 0x1000)      # 零页：SEH 序言读写 fs:[0]（uc_emu32 FS 基址 0；先例 e0302／e0314／hudres_emu）
        self.w32(0, 0xFFFFFFFF)         # SEH 链尾

    def stub(self, fn):
        a = self.alloc(16)
        self.w(a, b"\xc3")
        self.add_func_hook(a, fn)
        return a

    def hook(self, addr, name, argc=0, ret=0, state=None, key=None):
        """记实参的替身：fn(m, argbase)→(argc, ret)；state＋key 给定时回 state[key]。"""
        def fn(m, ab):
            self.log.append((name,) + (tuple(m.r32(ab, argc)) if argc else ()))
            return argc, (state[key] if key else ret)
        self.add_func_hook(addr, fn)

    def getters(self, st):
        """生命／上限两虚槽替身（合成虚表用）：vt+0x12c 回 out 指针并写 life；vt+0x130 写 max。"""
        def g_life(m, ab):
            o = m.r32(ab)
            m.w32(o, st["life"])
            return 1, o

        def g_max(m, ab):
            m.w32(m.r32(ab), st["max"])
            return 1, 0xDEAD
        return g_life, g_max


def unit_with(rig, g_life, g_max):
    vt, unit = rig.alloc(0x140), rig.alloc(0x20)
    rig.w32(vt + 0x12C, rig.stub(g_life))
    rig.w32(vt + 0x130, rig.stub(g_max))
    rig.w32(unit, vt)
    return unit


# ═══════════════════ 节 ═══════════════════
def sec_mul(rig, T):
    say("")
    say("§1 乘 FUN_6f0527e0(ecx=out, edx=&b, 栈参 &a；ret 4)：整数码自写乘——sign=a^b；尾数各补 0xff800000 后左移 8 做 64 位乘，")
    say("  取高 32 位、按积的 bit63 右移、再右移 7 位取低 23 位；阶码字段＝(ea+eb−0x3f800000)+(bit63<<23)；(该和−0x800000) 为负→0；")
    say("  任一尾数为 0（±2^k、±0、inf、零尾数 NaN）：另一方阶码字段为 0→0，否则 阶码和−0x3f800000 | 两尾数 | sign（阶码字段−1 为负→0）")
    g, bad = Lcg(101), []
    rnd32 = lambda: g.u32() | ((g.u32() & 1) << 31)  # noqa: E731
    cases = [(rnd32(), rnd32()) for _ in range(96)]
    cases += [(0x3F800000, 0x3F800000), (0x3F800000, 0x40000000), (0, 0x40000000), (0x80000000, 0x40000000), (0x7F800000, 0x3F800000),
              (0x3F800000, 0x7F800000), (0x7FC00000, 0x3F800000), (0x3F800000, 0x7FC00000), (0x00000001, 0x3F800000), (0x00000001, 0x007FFFFF),
              (0x7F000000, 0x7F000000), (0x7E800000, 0x7E800000), (0x00800000, 0x00800000), (0x3F7FFFFF, 0x3F7FFFFF), (0xBF000000, 0x40000000)]
    for k, (a, b) in enumerate(cases):
        pa, pb, out = rig.alloc(4), rig.alloc(4), rig.alloc(4)
        rig.w32(pa, a)
        rig.w32(pb, b)
        rig.w32(out, 0xDEADBEEF)
        eax, _ = rig.call(F_MUL, args=(pa,), ecx=out, edx=pb)
        got, want = rig.r32(out), safemul(a, b)
        if got != want or eax != out:
            bad.append((hex(a), hex(b), hex(got), hex(want)))
    check(not bad, "%d 例（96 随机全位型＋15 定向：±0／最小次正规／inf／NaN／阶码和回绕／下溢冲零）out 逐位一致且 eax=out%s" % (
        len(cases), "" if not bad else " 不符=%r" % bad[:4]))


def sec_recip(rig, T):
    say("")
    say("§2 近似倒数 FUN_6f053ff0(ecx=&out, edx=&x)：idx=尾数>>13；smear=((m<<19)>>13|再>>13)|(m<<19)；r=T[idx]−高32((T[idx]−T[idx+1])·smear)；")
    say("  阶码字段＝r−阶码(x)+0x7e800000，并符号位；(该值−0x800000) 为负→0；T=0x6f952fc0（1025 项，两表首尾相接）")
    g, bad = Lcg(202), []
    rnd32 = lambda: g.u32() | ((g.u32() & 1) << 31)  # noqa: E731
    cases = [(rnd32(),) for _ in range(96)]
    cases += [(0x3F800000,), (0x40000000,), (0x3F000000,), (0,), (0x80000000,), (0x7F800000,), (0xFF800000,), (0x7FC00000,), (0x00000001,), (0x00800000,), (0x3F7FFFFF,), (0x3F800001,)]
    for k, (x,) in enumerate(cases):
        p, out = rig.alloc(4), rig.alloc(4)
        rig.w32(p, x)
        rig.w32(out, 0xDEADBEEF)
        eax, _ = rig.call(F_RECIP, ecx=out, edx=p)
        got, want = rig.r32(out), recip(x, T)
        if got != want or eax != out or rig.r32(p) != x:
            bad.append((hex(x), hex(got), hex(want)))
    r1 = recip(0x3F800000, T)
    check(not bad and r1 == 0x3F800000, "%d 例（96 随机全位型＋12 定向）out 逐位一致、eax=out、入参未被改写；recip(1.0)=1.0f%s" % (
        len(cases), "" if not bad else " 不符=%r" % bad[:4]))
    p = rig.alloc(4)                       # 原位写（调用点形态：edx 与 ecx 同指一槽）
    rig.w32(p, 0x40490FDB)
    rig.call(F_RECIP, ecx=p, edx=p)
    check(rig.r32(p) == recip(0x40490FDB, T), "原位写：*p=recip(*p)（0x40490fdb=3.14159… → 0x%08x）" % recip(0x40490FDB, T))


def sec_div(rig):
    say("")
    say("§3 「安全除」FUN_6f052af0(ecx=&out, edx=&b, 栈参 &a；ret 4)：a、b 位型相等→1.0f；否则 b·recip(a)——非 IEEE 除法")
    g, bad = Lcg(303), []
    rnd32 = lambda: g.u32() | ((g.u32() & 1) << 31)  # noqa: E731
    cases = [(rnd32(), rnd32()) for _ in range(64)]
    cases += [(0x3F800000, 0x3F800000), (0x3F800000, 0x40000000), (0, 0x80000000), (0x80000000, 0), (0x40490FDB, 0x3F800000), (0x7FC00000, 0x3F800000), (0x3F800000, 0)]
    for k, (a, b) in enumerate(cases):
        pa, pb, out = rig.alloc(4), rig.alloc(4), rig.alloc(4)
        rig.w32(pa, a)
        rig.w32(pb, b)
        rig.w32(out, 0xDEADBEEF)
        eax, _ = rig.call(F_DIV, args=(pa,), ecx=out, edx=pb)
        got, want = rig.r32(out), safediv(a, b)
        if got != want or eax != out:
            bad.append((hex(a), hex(b), hex(got), hex(want)))
    check(not bad, "%d 例（64 随机全位型＋7 定向：相等／+0 对 −0 不相等／NaN／除 0）out 逐位一致且 eax=out%s" % (
        len(cases), "" if not bad else " 不符=%r" % bad[:4]))
    worst, cnt = 0, 0
    for _ in range(4000):
        mx = float(g.f() * 400.0)
        if not mx > 0:
            continue
        life = g.f() * mx if g.u32() & 1 else mx
        got = val(safediv(bits(mx), bits(life)))
        d = ulps(got, fdiv(life, mx))
        worst = max(worst, d)
        cnt += got != fdiv(life, mx)
    check(worst <= 8, "与 IEEE 除法的偏差（4000 组 life∈[0,max]、max∈(0,400]：模型值对 IEEE 商）：最大 %d ulp，不等 %d 组" % (worst, cnt))


def sec_frac(rig):
    say("")
    say("§4 生命比例 FUN_6f398ff0(ecx=unit, 栈参 &out；ret 4)：max=vt+0x130(unit,&t)；max 与 [0x6fbb81d4](=0.0f，E-0250) comiss 相等→out=0.0f；")
    say("  否则 life=vt+0x12c(unit,&t)（eax=指针）→FUN_6f052af0(ecx=&out, edx=&life, 栈参 &max)=life·recip(max)；eax=out。（大于／小于／无序皆走除；仅相等回 0）")
    st = {}
    unit = unit_with(rig, *rig.getters(st))
    rig.w32(P_ZERO, 0)
    g, bad, rows = Lcg(404), [], []
    rnd32 = lambda: g.u32() | ((g.u32() & 1) << 31)  # noqa: E731
    cases = [(rnd32(), rnd32()) for _ in range(48)]
    cases += [(0x3F800000, 0), (0x3F800000, 0x80000000), (0x3F800000, 0x7FC00000), (0x42C80000, 0x42C80000), (0x40000000, 0x42C80000),
              (0x3F000000, 0x42C80000), (0xBF000000, 0x42C80000), (0x7FC00000, 0x42C80000), (0, 0x42C80000), (0x42480000, 0x40490FDB)]
    for k, (life, mx) in enumerate(cases):
        st["life"], st["max"] = life, mx
        out = rig.alloc(4)
        rig.w32(out, 0xDEADBEEF)
        eax, _ = rig.call(F_FRAC, args=(out,), ecx=unit)
        want = life_frac(life, mx)
        if rig.r32(out) != want or eax != out:
            bad.append((hex(life), hex(mx), hex(rig.r32(out)), hex(want)))
        if 48 <= k <= 56:
            rows.append("%r" % val(want))
    check(not bad, "%d 例（48 随机全位型＋10 定向：上限 ±0／上限 NaN／相等→1.0／过血／半血／负／生命 NaN／零）out 逐位一致且 eax=out%s" % (
        len(cases), "" if not bad else " 不符=%r" % bad[:4]))
    say("  定向例输出：%s" % " ".join(rows))


def sec_hpcolor(rig):
    say("")
    say("§5 肖像 HP 文本色段 0x6f3bbdb2..0x6f3bbe47（edi=肖像；[edi+0x238]=对象；切片内调真字节 FUN_6f398ff0，无替身）：")
    say("  frac=生命比例；色块初值 0xff00ff00（B=0、G=255、R=0、A=255）；frac>0.6：G=255、R=截断(255−((frac−0.5)·255)·2) 取低 8 位；")
    say("  否则 R=255、G=截断((frac÷d)·255) 取低 8 位，d＝0.6（frac>0.3）或 0.8（其余，含 NaN）——0.3 处不连续")
    st = {}
    unit = unit_with(rig, *rig.getters(st))
    por = rig.alloc(0x250)
    rig.w32(por + 0x238, unit)

    def take(m):
        bp = m.mu.reg_read(xr.UC_X86_REG_EBP)
        return {"color": m.r32(bp - 0x11C), "frac": m.r32(bp - 0x124)}

    g, bad, rows = Lcg(505), [], []
    one = 0x3F800000
    cases = [(bits(x), one) for x in (-0.5, 0.0, 0.1, C_03, 0.3000001, 0.5, C_06, 0.600001, 0.9, 1.0, 1.5, math.inf, NAN)]
    cases += [(bits(g.f() * 2.0 - 0.5), bits(g.f() * 200.0)) for _ in range(40)]
    for k, (life, mx) in enumerate(cases):
        st["life"], st["max"] = life, mx
        out = rig.slice(SL_HP, {"edi": por}, take)
        fb = life_frac(life, mx)
        want = {"color": hp_color(val(fb)), "frac": fb}
        if out != want:
            bad.append((k, out, want))
        if k < 13:
            c = want["color"]
            rows.append("%s→(%d,%d)" % ("nan" if val(fb) != val(fb) else "%.4g" % val(fb), (c >> 16) & 0xFF, (c >> 8) & 0xFF))
    say("  定向例 frac→(R,G)：%s" % " ".join(rows))
    check(not bad, "%d 例（13 定向＋40 随机）色块 dword 与比例位型逐位一致%s" % (len(cases), "" if not bad else " 不符=%r" % bad[:3]))


def sec_maxstat(rig):
    say("")
    say("§6 上限读取 FUN_6f03ae60(ecx=stat 块, 栈参 &out；ret 4)：句柄对 (块+8, 块+0xc)→FUN_6f037350→提供者；*out=[提供者+0x84]；eax=out")
    seen = []
    prov = rig.alloc(0x90)
    rig.w32(prov + 0x84, 0x42C80000)

    def resolve(m, ab):
        seen.append((m.mu.reg_read(ECX), m.mu.reg_read(EDX)))
        return 0, prov

    rig.add_func_hook(F_RESOLVE, resolve)
    st, out = rig.alloc(0x10), rig.alloc(4)
    rig.w32(st + 8, 0x11112222, 0x33334444)
    rig.w32(out, 0xDEADBEEF)
    eax, _ = rig.call(F_MAXSTAT, args=(out,), ecx=st)
    ok = rig.r32(out) == 0x42C80000 and eax == out and seen == [(0x11112222, 0x33334444)]
    rig.w32(prov + 0x84, 0)
    st2 = rig.alloc(0x10)
    rig.w32(st2 + 8, 0x55556666, 0x77778888)
    rig.call(F_MAXSTAT, args=(out,), ecx=st2)
    check(ok and rig.r32(out) == 0 and seen[-1] == (0x55556666, 0x77778888), "out=[提供者+0x84]、eax=out；解析体收到 (块+8, 块+0xc)=(0x11112222, 0x33334444)；改 [+0x84]=0 与另一句柄对亦然")


def sec_getidx(rig):
    say("")
    say("§7 按索引取 Detail 帧 FUN_6f398dd0(ecx=CInfoBar, 栈参 idx；ret 4)：idx≤7 走跳转表 0x6f398e30——0..6→[this+0x12c+4·idx]，7→0；idx>7→0")
    obj = rig.alloc(0x160)
    vals = [0x51510000 + 0x10 * i for i in range(7)]
    rig.w32(obj + 0x12C, *vals)
    got = [rig.call(F_GETIDX, args=(i,), ecx=obj)[0] for i in range(10)] + [rig.call(F_GETIDX, args=(0xFFFFFFFF,), ecx=obj)[0]]
    check(got == vals + [0, 0, 0, 0], "idx=0..9 与 0xffffffff 的返回：%s" % " ".join("%08x" % v for v in got))


def sec_switch(rig):
    say("")
    say("§8 Detail 切换 FUN_6f3b1220(ecx=CInfoBar, 栈参 idx；ret 4)：idx==[+0x128] 或 idx==0→不动；否则旧帧 [+0x90]=0、虚槽 +0x64，")
    say("  新帧=FUN_6f398dd0(idx)、[+0x128]=idx、[+0x12c]=新帧，新帧非 0 则 [+0x90]=1、虚槽 +0x68")
    log, vt = [], rig.alloc(0x80)
    rig.w32(vt + 0x64, rig.stub(lambda m, ab: (log.append((m.mu.reg_read(ECX), 0x64)), (0, 0))[1]))
    rig.w32(vt + 0x68, rig.stub(lambda m, ab: (log.append((m.mu.reg_read(ECX), 0x68)), (0, 0))[1]))
    bar, fr = rig.alloc(0x160), [rig.alloc(0x100) for _ in range(7)]
    rig.w32(bar + 0x130, *fr[1:])              # 槽 i（1..6）→[this+0x12c+4·i]；[+0x12c] 为当前帧
    for f in fr[1:]:
        rig.w32(f, vt)
    AA = [0xAA] * 6
    bad = []

    def run(cur_idx, cur, idx, empty=()):
        log.clear()
        rig.w32(bar + 0x128, cur_idx, cur)
        for f in fr[1:]:
            rig.w32(f + 0x90, 0xAA)
        for off in empty:
            rig.w32(bar + off, 0)
        rig.call(F_SWITCH, args=(idx,), ecx=bar)
        return list(log), rig.r32(bar + 0x128), rig.r32(bar + 0x12C), [rig.r32(f + 0x90) for f in fr[1:]]

    for name, got, want in (
            ("同 idx", run(3, fr[3], 3), ([], 3, fr[3], AA)),
            ("idx 0", run(5, fr[5], 0), ([], 5, fr[5], AA)),
            ("切到 7", run(3, fr[3], 7), ([(fr[3], 0x64)], 7, 0, [0xAA, 0xAA, 0, 0xAA, 0xAA, 0xAA])),
            ("空→5", run(0, 0, 5), ([(fr[5], 0x68)], 5, fr[5], [0xAA, 0xAA, 0xAA, 0xAA, 1, 0xAA])),
            ("3→5", run(3, fr[3], 5), ([(fr[3], 0x64), (fr[5], 0x68)], 5, fr[5], [0xAA, 0xAA, 0, 0xAA, 1, 0xAA])),
            ("目标帧空", run(0, 0, 4, (0x13C,)), ([], 4, 0, AA)),
            ("idx 9", run(0, 0, 9), ([], 9, 0, AA))):
        if got != want:
            bad.append((name, got))
    check(not bad, "7 例（同 idx／idx 0 不动；切到 7 只隐旧帧；空→5 只显新帧；3→5 先隐后显；目标帧空只隐；idx 9 记索引不显）调用序、字段与帧 [+0x90] 逐项一致%s" % (
        "" if not bad else " 不符=%r" % (bad,)))


def sec_lookup(rig):
    say("")
    say("§9 单位外观定义查表 FUN_6f327020(ecx=键 4CC, edx=表对象；栈内存键)：哈希 FUN_6f17a710(真字节)→桶=[0x6fbe6130]+(h&[0x6fbe6138])·12；")
    say("  链节点 [+4]==h 且 [+0x18]==键→回节点；未命中→FUN_6f32d970(0x6fbe6114,h,0,0) 建节点、填 [+4]=h、[+0x18]=键、调虚槽 0。FUN_6f324cd0(ecx=键)=[节点+0x38]")
    log = []
    buckets, zc = rig.alloc(8 * 12), rig.alloc(8)
    rig.w32(P_BUCKETS, buckets)
    rig.w32(P_MASK, 7)
    node, nn, path, kp, vt = rig.alloc(0x40), rig.alloc(0x40), rig.alloc(16), rig.alloc(4), rig.alloc(8)
    rig.w(path, b"units\\human\\footman\\footman_portrait\0")
    rig.w32(vt, rig.stub(lambda m, ab: (log.append(("init", m.mu.reg_read(ECX))), (0, 0))[1]))
    rig.w32(nn, vt)

    def node_alloc(m, ab):
        log.append(("alloc", m.mu.reg_read(ECX)) + tuple(m.r32(ab, 3)))
        return 3, nn

    rig.add_func_hook(F_NODEALLOC, node_alloc)
    key = 0x68666D61                                   # 'amfh'
    rig.w32(kp, key)
    h = rig.call(F_HASH, ecx=kp)[0]
    rig.w32(node + 4, h)
    rig.w32(node + 0x18, key)
    rig.w32(node + 0x38, path)
    rig.w32(buckets + (h & 7) * 12, (zc - node - 4) & M32, 0, node)   # 链基取「基+节点+4」落在零格 ⇒ 链尾
    eax, _ = rig.call(F_LOOKUP, ecx=key, edx=0x6F98A938)
    eax2 = rig.call(F_PATH, ecx=key)[0]
    ok_hit = eax == node and eax2 == path and not log
    rig.w32(kp, key + 1)
    h2 = rig.call(F_HASH, ecx=kp)[0]
    eax3 = rig.call(F_PATH, ecx=key + 1)[0]
    ok_miss = (eax3 == 0 and rig.r32(nn + 4) == h2 and rig.r32(nn + 0x18) == key + 1
               and log == [("alloc", P_NODEMGR, h2, 0, 0), ("init", nn)])
    check(ok_hit and ok_miss, "命中：FUN_6f327020 回节点、零调用；FUN_6f324cd0 回 [节点+0x38]=路径指针；未命中键：%s" % (
        "建节点（实参 (0x6fbe6114,h,0,0)）、[+4]=h、[+0x18]=键、虚槽 0 各调一次、[+0x38]=0 ⇒ 回 0" if ok_miss else "不符 log=%r" % (log,)))


def sec_setunit():
    say("")
    say("§10 肖像 SetUnit FUN_6f3bd260(ecx=肖像, 栈参 wrapper, force；ret 8)——流程门与调用序（主体真字节；替身见头注，栈实参照录）：")
    say("  [+0x260]≠0→不动；wrapper 空／解析空／[对象+0xc]≠'lga+'／[对象+0x20]≠0→不动；[wrapper+0x5c]&0x100→清肖像后返回（先于变体查询）；")
    say("  类型键=[wrapper+0x30]（变体查询非 0→[变体+0xa8]）；force==0 且 [肖像+0x238]==wrapper 且 [+0x23c]==类型键→跳过重装；")
    say("  否则 取路径(类型键)→装载(路径,0)→wrapper 引用+1→存 wrapper→模型帧非 0：查色(wrapper,[wrapper+0x24])→取帧→所有者色(帧,色)→取帧→顶点色(帧,0,0,0)；")
    say("  尾段：换对象、[+0x23c]=类型键、双条刷新、帧 [+0x240]：存活∧[wrapper+0x20]&8→隐(FUN_6f0bf8d0=自父链摘除)否则显(FUN_6f0bfa70=挂入父链)；帧 [+0x244]：上限法力>0→显否则隐；")
    say("  再取模型帧(&[肖像+0x238])，非 0→挂回调 (6,0x6f3a7760,&[肖像+0x238])／(5,0x6f3a77b0,&[肖像+0x238])；出口 wrapper 引用−1，归零调其虚槽 0")
    rig = Rig(GAME)
    st = {"agent": 0, "variant": 0, "path": 0, "frame": 0, "alive": 0, "colorobj": 0x777}
    L = rig.log
    rig.add_func_hook(F_RESOLVE, lambda m, ab: (L.append(("resolve", m.mu.reg_read(ECX), m.mu.reg_read(EDX))), (0, st["agent"]))[1])
    for addr, name, argc, key in ((0x6F46F440, "variant", 1, "variant"), (F_PATH, "path", 0, "path"), (0x6F0A3300, "frame", 0, "frame"),
                                  (0x6F66EA60, "alive", 1, "alive")):
        rig.hook(addr, name, argc, state=st, key=key)
    for addr, name, argc in ((0x6F3B2CE0, "load", 2), (0x6F3AEEB0, "keep", 0), (0x6F184F00, "setcolor", 2), (0x6F3BB8C0, "bars", 0),
                              (0x6F0BF8D0, "hide", 0), (0x6F0BFA70, "show", 0), (0x6F18EDB0, "listen6", 3), (0x6F18EC00, "listen5", 3), (0x6F38F650, "clear", 0)):
        rig.hook(addr, name, argc)
    rig.add_func_hook(0x6F339390, lambda m, ab: (L.append(("owner", m.mu.reg_read(ECX), m.mu.reg_read(EDX))), (0, 0))[1])
    rig.add_func_hook(0x6F256B50, lambda m, ab: (L.append(("assign", m.mu.reg_read(ECX), m.r32(ab))), m.w32(m.mu.reg_read(ECX), m.r32(m.r32(ab))), (1, 0))[2])
    vtA = rig.alloc(0x80)
    rig.w32(vtA + 0x64, rig.stub(lambda m, ab: (L.append(("color", m.mu.reg_read(ECX), m.r32(ab))), (1, st["colorobj"]))[1]))
    rig.w32(vtA, rig.stub(lambda m, ab: (L.append(("dtor", m.mu.reg_read(ECX))), (0, 0))[1]))
    this, arg, prev = rig.alloc(0x270), rig.alloc(0xD0), rig.alloc(0x20)
    hp, mp, frame, path = rig.alloc(0x10), rig.alloc(0x10), rig.alloc(0x10), rig.alloc(16)
    rig.w32(this + 0x238, prev)
    rig.w32(this + 0x240, hp)
    rig.w32(this + 0x244, mp)
    rig.w32(arg, vtA)
    rig.w32(arg + 0xC, 0xAAAA0001, 0xBBBB0001)
    rig.w32(arg + 0x24, 0x5A)
    rig.w32(arg + 0x30, 0x68666D61)
    rig.w32(arg + 0xC0, 0xAAAA0002, 0xBBBB0002)
    agent, var = rig.alloc(0x90), rig.alloc(0xB0)          # 解析体对两处句柄对皆回同一对象：[+0xc] 标签、[+0x84] 上限法力
    rig.w32(agent + 0xC, 0x2B61676C)
    rig.w32(var + 0xA8, 0x68666D62)
    A, T = arg, this
    SLOT = uc.STACK_TOP - 0x100 - 8               # m.call 压参后 wrapper 实参槽（[ebp+8]）
    st.update(agent=agent, path=path, frame=frame, alive=1)

    def run(ref=2, a=arg, force=0, **kw):
        st.update(agent=agent, variant=0, frame=frame, alive=1, path=path)
        st.update(kw)
        L.clear()
        rig.w32(this + 0x238, prev)
        rig.w32(this + 0x23C, 0x6F6F6F6F)
        rig.w32(arg + 4, ref)
        rig.call(F_SETUNIT, args=(a, force), ecx=this)
        return list(L)

    def tail(hp_evt, mp_evt, listen=True):
        out = [("assign", T + 0x238, SLOT), ("bars",), ("alive", 1), (hp_evt,), ("resolve", 0xAAAA0002, 0xBBBB0002), (mp_evt,), ("frame",)]
        if listen:
            out += [("listen6", 0x6F3A7760, T + 0x238, 0), ("listen5", 0x6F3A77B0, T + 0x238, 0)]
        return out

    head = [("resolve", 0xAAAA0001, 0xBBBB0001), ("variant", 0x41556E50)]
    reload = [("path",), ("load", path, 0), ("keep",), ("frame",)]
    color = [("color", A, 0x5A), ("frame",), ("owner", frame, st["colorobj"]), ("frame",), ("setcolor", 0, 0)]
    bad = []
    rig.w32(this + 0x260, 1)
    r = run()
    if r != [] or rig.r32(arg + 4) != 1:
        bad.append(("busy", r, rig.r32(arg + 4)))
    rig.w32(this + 0x260, 0)
    r = run(a=0)
    if r != []:
        bad.append(("null", r))
    r = run(agent=0)
    if r != head[:1]:
        bad.append(("unresolved", r))
    rig.w32(agent + 0xC, 0x68666D61)
    r = run()
    if r != head[:1]:
        bad.append(("tag", r))
    rig.w32(agent + 0xC, 0x2B61676C)
    rig.w32(agent + 0x20, 5)
    r = run()
    if r != head[:1]:
        bad.append(("flag20", r))
    rig.w32(agent + 0x20, 0)
    rig.w32(arg + 0x5C, 0x100)
    r = run()
    if r != head[:1] + [("clear",)]:
        bad.append(("hidebit", r))
    rig.w32(arg + 0x5C, 0)
    rig.w32(agent + 0x84, 0x42C80000)
    L.clear()                                     # 同对象同类型（[+0x238]==wrapper、[+0x23c]==类型键）且 force==0
    rig.w32(this + 0x238, A)
    rig.w32(this + 0x23C, 0x68666D61)
    rig.w32(arg + 4, 2)
    rig.call(F_SETUNIT, args=(arg, 0), ecx=this)
    r = list(L)
    want_same = head + tail("show", "show")
    if r != want_same or rig.r32(this + 0x23C) != 0x68666D61 or rig.r32(arg + 4) != 1:
        bad.append(("same", r, want_same, rig.r32(this + 0x23C), rig.r32(arg + 4)))
    rig.w32(arg + 0x20, 8)
    r = run(alive=0)
    if r != head + reload + color + tail("show", "show"):
        bad.append(("dead", r))
    r = run()
    if r != head + reload + color + tail("hide", "show"):
        bad.append(("alive-flag8", r))
    rig.w32(arg + 0x20, 0)
    rig.w32(agent + 0x84, 0)
    r = run(force=1)
    if r != head + reload + color + tail("show", "hide") or rig.r32(arg + 4) != 2:
        bad.append(("force", r, rig.r32(arg + 4)))
    r = run(force=1, frame=0)
    if r != head + reload + tail("show", "hide", False):
        bad.append(("noframe", r))
    r = run(force=1, frame=0, variant=var)
    if r != head + [("path",), ("load", path, 0), ("keep",), ("frame",)] + tail("show", "hide", False) or rig.r32(this + 0x23C) != 0x68666D62:
        bad.append(("variant", r))
    rig.w32(agent + 0xC, 0x68666D61)
    r = run(ref=1)
    if r != head[:1] + [("dtor", A)]:
        bad.append(("dtor", r))
    check(not bad, "12 例（忙位／空参／解析空／标签不符／+0x20 非 0／隐位→清肖像／同对象同类型去抖／亡故显帧＋0x240／存活∧+0x20 位 8 隐帧＋0x240／force 走重装与上色链／无模型帧不挂回调／变体类型键／引用归零调析构）调用序、字段与引用计数逐项一致%s" % (
        "" if not bad else " 不符=%r" % (bad,)))


def main():
    global TB
    check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == SHA_GAME, "Game.dll sha256 = 基线")
    rig = Rig(GAME)
    TB = rig.r32(T_RECIP, 1025)
    say("  倒数表 0x6f952fc0：1025 项，T[0]=0x%08x T[1]=0x%08x T[1023]=0x%08x T[1024]=0x%08x" % (TB[0], TB[1], TB[1023], TB[1024]))
    sec_mul(rig, TB)
    sec_recip(rig, TB)
    sec_div(rig)
    sec_frac(rig)
    sec_hpcolor(rig)
    sec_maxstat(rig)
    sec_getidx(rig)
    sec_switch(rig)
    sec_lookup(rig)
    sec_setunit()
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
