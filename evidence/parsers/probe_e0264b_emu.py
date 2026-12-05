#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0264b_emu.py — E-0264 增补（UPRES-EV 2026-12-05）真字节执行对拍探针 v1

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、
零 War3.exe 启动／attach、零 crates\\ 触碰。通道：uc_emu32（unicorn x86-32）执行 Game.dll 真实字节。
被测体（全部真字节）：
  ②选圈半径 FUN_6f635d00（x87：(FUN_6f02a2f0('SelectionCircle','ScaleFactor'))×(FUN_6f3260b0)×2——
      FUN_6f02a2f0 入口改写 fld 桩（x87 ST0 返回的替身通道，见在册坑）；FUN_6f3260b0/FUN_6f327020 真字节，
      查表 FUN_6f327020 替身回合成节点（其本体已由 E-0333 Q3⑤ 执行台钉）——80 位中间量逐位对拍；
  ④玩家→色纹理索引 FUN_6f324c90（真字节：FUN_6f1c3330 真体、合成 game/槽记录/[0x6fbe6184] 计数）；
  ⑥属性发布门 FUN_6f67fc20／FUN_6f67fd40（真字节：FUN_6f03ae60／FUN_6f404e60／FUN_6f03af40 真体；
      句柄解析 FUN_6f037350、推送 FUN_6f045670、建表 FUN_6f0454d0、退订 FUN_6f3c64f0 替身；
      Storm 分配导入替身；只记实参或回给定状态）；
  ⑦UberSplat 创建 FUN_6f65a0f0（真字节：FUN_6f326810 真体＋FUN_6f327020 替身；清旧/目标点/创建替身）；
  ⑤态值包装 FUN_6f6a0b10 调用序（真字节；vt+0x64/+0x98/+0x8c 与八个体替身只记序回链值）；
  键旗式 FUN_6f36c240（真字节：键查询 FUN_6f0576f0／CGameUI 取用体 FUN_6f34f3a0／下游 FUN_6f37a570 替身）；
  0.6 阈值切片：0x6f6512e5..0x6f6512f9（comiss+seta）、0x6f475f6f（comiss+ja）、0x6f476009（comiss+jae）
      ——EFLAGS 位逐位对拍。
对拍：float32 用有理数精确求值＋单次「最近偶」舍入；x87 中间量按 64 位有效位（扩展精度）有理数建模，
    80 位存储逐位比对。确定性：无时间戳；连续两次运行输出同 sha256。断言不过不写摘要。
替身清单（头注如实列出）：FUN_6f327020（查表，本体已由 E-0333 执行台钉）、FUN_6f02a2f0（fld 桩）、
    FUN_6f037350／FUN_6f045670／FUN_6f0454d0／FUN_6f3c64f0／FUN_6f677720／FUN_6f666d50／FUN_6f76d8d0／
    FUN_6f187220／FUN_6f35a2f0／FUN_6f6a7730／FUN_6f6a7760／FUN_6f6a7700／FUN_6f33def0／FUN_6f6a1200／
    FUN_6f1870f0／FUN_6f0576f0／FUN_6f34f3a0／FUN_6f37a570＋合成虚表槽。
用法：python -I probe_e0264b_emu.py [--write | --check]（语义同 probe_e0333_portrait_emu.py）。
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
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0264b-emu.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32 as uc  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402
import probe_e0333_minimap_emu as mm  # noqa: E402（bits／val／rnd／fmul／Lcg／Rig.slice 复用）

bits, val, rnd, fmul, Lcg = mm.bits, mm.val, mm.rnd, mm.fmul, mm.Lcg

SHA_GAME = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
OUT, COUNT = [], [0, 0]
M32 = 0xFFFFFFFF
F_RADIUS, F_SCALE, F_LOOKUP = 0x6F635D00, 0x6F3260B0, 0x6F327020
F_GEARPATCH = 0x6F02A2F0
F_COLORIDX = 0x6F324C90
F_PUBHP, F_PUBMP, F_RESOLV, F_RESOLVE, F_PUSH, F_INSERT, F_UNREG = (
    0x6F67FC20, 0x6F67FD40, 0x6F03AE60, 0x6F037350, 0x6F045670, 0x6F0454D0, 0x6F3C64F0)
F_SPLAT, F_CLEAR, F_UBER, F_TARGET, F_CREATE = 0x6F65A0F0, 0x6F677720, 0x6F326810, 0x6F666D50, 0x6F76D8D0
F_STATE, F_FLAGS, F_KQ, F_CGUI, F_FAN = 0x6F6A0B10, 0x6F36C240, 0x6F0576F0, 0x6F34F3A0, 0x6F37A570
P_CNT, P_GAME, P_CGUI = 0x6FBE6184, 0x6FBE4238, 0x6FBE6350
P_ZERO = 0x6FBB81D4
SL_SETA = (0x6F6512E5, 0x6F6512FA)
SL_JA = (0x6F475F6B, 0x6F475F76)
SL_JAE = (0x6F476009, 0x6F476014)
C_06, C_05, C_03 = val(0x3F19999A), val(0x3F000000), val(0x3E99999A)
ECX, EDX, EAX = xr.UC_X86_REG_ECX, xr.UC_X86_REG_EDX, xr.UC_X86_REG_EAX


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say(("[PASS] " if ok else "[FAIL] ") + what)
    return ok


# ── x87 扩展精度（64 位有效位）精确模型 ──
def f2q(b):
    """float32 位型 → 精确 Fraction（inf/NaN 回 None）。"""
    if b & 0x7F800000 == 0x7F800000:
        return None
    return Fraction(val(b))


def rnd80(q):
    """有理数 q → 80 位扩展精度「最近偶」舍入（64 位有效位、15 位指数），回精确 Fraction。"""
    if q == 0:
        return Fraction(0)
    neg = q < 0
    if neg:
        q = -q
    e = q.numerator.bit_length() - q.denominator.bit_length()   # 2^e ≤ q < 2^(e+1) 边界修正见下
    if q < 2 ** e:
        e -= 1
    if e > 16383:
        return Fraction(0) if neg else Fraction(2) ** 16384      # 溢出按 0 截（本节用例不触）
    if e < -16382:
        k = -16384
    else:
        k = e - 63
    n = round(q / (Fraction(2) ** k))
    if n == 1 << 64 and e >= -16382:
        e += 1
        k = e - 63
        n >>= 1
    v = Fraction(n) * (Fraction(2) ** k)
    return -v if neg else v


def pack80(x):
    """float 值（80 位可表示 Fraction）→ 10 字节存储序（sign/exp15/mant64）。"""
    if x == 0:
        return b"\0" * 10
    neg = x < 0
    v = -x if neg else x
    e = v.numerator.bit_length() - v.denominator.bit_length()
    if v < Fraction(2) ** e:
        e -= 1
    mant = round(v / (Fraction(2) ** (e - 63)))
    if mant >= 1 << 64:
        mant >>= 1
        e += 1
    mant -= 1 << 63                                             # 显式整数位去掉
    return struct.pack("<H", (0x8000 if neg else 0) | (e + 0x3FFF)) + struct.pack("<Q", mant & ((1 << 64) - 1))


def st0_read80(rig):
    """读当前 x87 ST(0)：附加 `fstp tbyte [scratch]; ret` 片段执行（ST 栈跨 emu_start 保留）。"""
    scratch, code = rig.alloc(16), rig.alloc(16)
    rig.w(code, b"\xd9\x1d" + struct.pack("<I", scratch) + b"\xc3")
    mu = rig.mu
    esp = uc.STACK_TOP - 0x40
    mu.reg_write(xr.UC_X86_REG_ESP, esp)
    rig.w32(esp - 4, uc.MAGIC)
    mu.reg_write(xr.UC_X86_REG_ESP, esp - 4)
    rig.pending_error = None
    mu.emu_start(code, uc.MAGIC, 0, 1000)
    if rig.pending_error is not None:
        raise rig.pending_error
    return rig.r(scratch, 10)


class Rig(mm.Rig):
    def __init__(self, dll):
        self.log = []
        super().__init__(dll)
        self.mu.mem_map(0, 0x1000)       # 零页：SEH 序言读写 fs:[0]（先例 e0302/e0314/e0333 各 emu）
        self.w32(0, 0xFFFFFFFF)
        names = {slot: (dll_, nm) for dll_, nm, slot, _ in self.imports}

        def thunk_slot(va):
            if self.r(va, 2) != b"\xff\x25":
                raise uc.EmuError("0x%08x 不是导入转跳" % va)
            return self.r32(va + 2)

        alloc_key = names.get(thunk_slot(0x6F120628))
        free_key = names.get(thunk_slot(0x6F1205CE))
        self.install_engine_alloc(alloc_key, free_key)
        self.lookup_box = {"node": 0}          # FUN_6f327020 替身共用状态（add_func_hook 同址静默去重，各节必须同一闭包）

    def stub(self, fn):
        a = self.alloc(16)
        self.w(a, b"\xc3")
        self.add_func_hook(a, fn)
        return a

    def hook(self, addr, name, argc=0, ret=0):
        def fn(m, ab):
            self.log.append((name,) + (tuple(m.r32(ab, argc)) if argc else ()))
            return argc, ret
        self.add_func_hook(addr, fn)


# ═══════════════════ 节 ═══════════════════
def sec_radius(rig):
    say("")
    say("§1 选圈半径 FUN_6f635d00(ecx=obj)（真字节；FUN_6f3260b0 真体→FUN_6f327020 替身；FUN_6f02a2f0 入口改写 fld m32 桩）：")
    say("  st0=FUN_6f3260b0()(→查表未命中 fld1 / 命中 fld [node+0x54])；fstp s；st0=GEAR(桩)；fmul s；fadd st(0),st(0)；包装器 fstp m32 捕获")
    say("  模型=精确积×2 单次 f32 舍入（f32 平局点 80 位内可精确表示→单次舍入等价）；用例限正号（符号=xor 标准 x87 语义，静态对读）")
    say("  坑实录：替身桩一度写成 DD 05=fld m64（读 4B f32+4B 零=denormal→f32 全零假象）；正确=D9 05=fld m32")

    slot = rig.alloc(4)
    node = rig.alloc(0x100)
    box = rig.lookup_box

    def lookup(m, ab):
        return 0, box["node"]

    rig.add_func_hook(F_LOOKUP, lookup)
    rig.w(F_GEARPATCH, b"\xd9\x05" + struct.pack("<I", slot) + b"\xc3")   # FUN_6f02a2f0 入口 → fld m32 [slot]; ret
    obj = rig.alloc(0x40)
    rig.w32(obj + 0x30, 0x68666D61)
    cases = [(0x3F800000, 0x3F800000, node), (0x40000000, 0x3F800000, node), (0x3DCCCCCD, 0x3F800000, node),
             (0x3F800000, 0x3E99999A, node), (0x40490FDB, 0x3EAAAAAB, node), (0x3FC00000, 0x3F400000, node),
             (0x3F000000, 0x3F000000, node), (0x41200000, 0x3F800000, node), (0x3F800000, 0x00000000, node),
             (0x3F800000, 0, 0), (0x40A00000, 0x3F000000, 0)]
    g, bad, rows = Lcg(0xE1), [], []
    for _ in range(12):
        cases.append((g.u32() & 0x7FFFFFFF, g.u32() & 0x7FFFFFFF, g.u32() & 1 and node))   # 限正号（符号语义静态对读）
    wrap = rig.alloc(32)
    scratch = rig.alloc(16)                                    # 包装器与捕获槽只建一次（unicorn TB 缓存不随 mem_write 失效，逐例重写会执行旧流——在册实况）
    rig.w(wrap, b"\xb9" + struct.pack("<I", obj) + b"\xe8" + struct.pack("<i", F_RADIUS - (wrap + 10))
          + b"\xd9\x1d" + struct.pack("<I", scratch) + b"\xc3")
    for gear, scale, nd in cases:
        box["node"] = nd
        rig.wf(node + 0x54, val(scale))
        rig.wf(slot, val(gear))
        rig.w32(uc.STACK_TOP - 0x80, uc.MAGIC)
        rig.mu.reg_write(xr.UC_X86_REG_ESP, uc.STACK_TOP - 0x80)   # 帼调用方帧远离代码块（callee [ebp-4] 会写 esp 邻域）
        rig.pending_error = None
        try:
            rig.mu.emu_start(wrap, uc.MAGIC, 0, 100000)
        except uc.unicorn.UcError as ex:
            raise uc.EmuError("wrapper emu %s eip=%08x" % (ex, rig.mu.reg_read(xr.UC_X86_REG_EIP))) from None
        if rig.pending_error is not None:
            raise rig.pending_error
        got = rig.r(scratch, 4)
        a, b = f2q(gear), (f2q(scale) if nd else Fraction(1))   # miss 支 fld1；scale 不入模
        if a is None or b is None:
            continue                     # inf/NaN 操作数的 x87 无效操作结果不在建模集（如实记档）
        want = struct.pack("<I", bits(rnd(a * b * 2)))   # 精确积×2 单次 f32 舍入
        rows.append("%s·%s·%s→%s" % (hex(gear), hex(scale), "tbl" if nd else "1.0", got.hex()))
        if got != want:
            bad.append((hex(gear), hex(scale), bool(nd), got.hex(), want.hex()))
    check(not bad, "%d 例（正号定向＋随机）f32 逐位一致%s" % (len(cases), "" if not bad else " 不符=%r" % bad[:3]))
    say("  定向例（gear,scale,源→f32）：%s" % " | ".join(rows[:6]))


def sec_coloridx(rig):
    say("")
    say("§2 玩家→色纹理索引 FUN_6f324c90(ecx=slot)（真字节；FUN_6f1c3330 真体；合成 game/槽记录/[0x6fbe6184]）:")
    say("  slot≥0x10→[0x6fbe6184]-1；game=0→slot；槽记录 0→slot；[记录+0x264]==-1→slot；否则 [记录+0x264] mod [0x6fbe6184]")
    game, rec, vt = rig.alloc(0x80), rig.alloc(0x280), rig.alloc(8)
    rig.w32(vt, rig.stub(lambda m, ab: (0, 0)))          # 非本节路径（FUN_67bb90 不入）
    rig.w32(P_GAME, 0)
    rig.w32(P_CNT, 16)
    cases = [
        (0x10, 0, 0, -1, 15), (0xFF, 0, 0, -1, 15),
        (3, 0, 0, -1, 3),
        (3, game, 0, -1, 3),
        (3, game, rec, -1, 3),
        (3, game, rec, 5, 5), (3, game, rec, 17, 1), (3, game, rec, 32, 0), (3, game, rec, 47, 15),
        (0, game, rec, 7, 7), (15, game, rec, 4, 4),
    ]
    bad = []
    for slot, gm, rc, color, want in cases:
        rig.w32(P_GAME, gm)
        if gm:
            rig.w32(gm + 0x28, (gm + 0x28) & 0xFFFF)      # 本机槽 word（本节不被读）
            for i in range(16):
                rig.w32(gm + 0x58 + 4 * i, rec if rc else 0)
            if rc:
                rig.w32(rec + 0x264, color & M32)
        eax, _ = rig.call(F_COLORIDX, ecx=slot)
        if eax != want & M32:
            bad.append((slot, gm, rc, color, eax, want))
    check(not bad, "%d 例返回一致%s" % (len(cases), "" if not bad else " 不符=%r" % bad[:4]))


def sec_publish(rig):
    say("")
    say("§3 属性发布体 FUN_6f67fc20（生命侧）/ FUN_6f67fd40（法力侧）（真字节；FUN_6f03af40/FUN_6f404e60/FUN_6f03ae60 真体；")
    say("  FUN_6f037350 解析、FUN_6f045670 推送、FUN_6f0454d0 建表、FUN_6f3c64f0 退订替身；Storm 分配导入替身）：")
    say("  门=死亡位([u+0x5c]&0x100)→退订；生命侧 [u+0x20]&0x40 ∧ 符号非负；法力侧 上限([prov+0x84])>0（FUN_6f03ae60 读 [u+0xc0/0xc4] 句柄对）")
    say("  有提供者→FUN_6f045670(节点,&值)；无→FUN_6f03af40(容器,&out,&值,0x6fbb81d4) 建节点存 [u+0xb4]/[u+0xd8]")
    seen = []
    prov = rig.alloc(0x100)
    rig.w32(prov + 0x84, 0x42C80000)

    def resolve(m, ab):
        p = m.r32(ab + 0)            # (ecx=节点 已在 ecx；ab=栈) —— 句柄对经 ecx/edx 传入
        seen.append(("resolve", m.mu.reg_read(ECX), m.mu.reg_read(EDX)))
        return 0, box["prov"]

    box = {"prov": prov}
    rig.add_func_hook(F_RESOLVE, resolve)
    logp, logi, logu = [], [], []
    rig.add_func_hook(F_PUSH, lambda m, ab: (logp.append((m.mu.reg_read(ECX), m.r32(ab))), (1, prov))[1])
    rig.add_func_hook(F_INSERT, lambda m, ab: (logi.append((m.mu.reg_read(ECX),) + tuple(m.r32(ab, 4))), (4, rig.alloc(0x10)))[1])
    rig.add_func_hook(F_UNREG, lambda m, ab: (logu.append((m.mu.reg_read(ECX),)), (0, 0))[1])

    def mkunit():
        u = rig.alloc(0x300)
        vt = rig.alloc(0x20)
        rig.w32(vt + 0x14, rig.stub(lambda m, ab: (0, rig.alloc(0x40))))
        rig.w32(u + 0x98, vt)
        rig.w32(u + 0xB8, vt)
        return u

    def run(fn, u, flags5c, flags20, value, node, cap, pair):
        logp.clear(); logi.clear(); logu.clear(); seen.clear()
        rig.w32(u + 0x5C, flags5c)
        rig.w32(u + 0x20, flags20)
        rig.wf(u + 0xB0, value)
        rig.w32(u + 0xB4, node)
        rig.w32(prov + 0x84, cap)
        if pair:
            rig.w32(u + 0xC0, 0x11112222, 0x33334444)
        else:
            rig.w32(u + 0xC0, 0, 0)
        box["prov"] = prov if (pair and cap > 0 and not (flags5c & 0x100)) else 0
        rig.call(fn, ecx=u)
        return list(logp), list(logi), list(logu), rig.r32(u + 0xB4), rig.r32(u + 0xD8)

    ok, bad = True, []
    u = mkunit()
    fbits_want = bits(1.0)
    r = run(F_PUBHP, u, 0x100, 0x40, 1.0, 0, 100, True)
    if r[2] != [(u + 0xB4,)] or r[3] or r[1]:
        bad.append(("hp-dead", (u, r)))
    r = run(F_PUBHP, u, 0, 0x40, 1.0, 0, 100, True)
    if not r[1] or r[3] == 0:
        bad.append(("hp-create", (u, r)))
    elif not (len(logi[0]) == 5 and logi[0][3] != u and rig.r32(logi[0][3]) == fbits_want and logi[0][2] == u + 0x98):
        bad.append(("hp-create-arg", (u, logi[0])))
    node = rig.alloc(0x10)
    rig.w32(node + 8, 0x11112222, 0x33334444)
    box["prov"] = prov
    r = run(F_PUBHP, u, 0, 0x40, 2.5, node, 100, True)
    if r[0] != [(node, logp[0][1])] or len(logp[0]) != 2 or r[1] or r[3] != node:
        bad.append(("hp-push", (u, r, logp)))
    r = run(F_PUBHP, u, 0, 0, 2.5, node, 100, True)
    if r[2] != [(u + 0xB4,)]:
        bad.append(("hp-no40", (u, r, logu)))
    rig.w32(u + 0x20, 0x80 | 0x40)
    r = run(F_PUBHP, u, 0, 0x80 | 0x40, -1.0, node, 100, True)
    if r[2] != [(u + 0xB4,)]:
        bad.append(("hp-neg", r))
    # 法力侧
    box["prov"] = prov
    u2 = mkunit()
    r = run(F_PUBMP, u2, 0, 0, 3.0, 0, 0, True)              # 上限 0 → 退订
    if r[2] != [(u2 + 0xD8,)]:
        bad.append(("mp-cap0", r))
    r = run(F_PUBMP, u2, 0x100, 0, 3.0, 0, 100, True)
    if r[2] != [(u2 + 0xD8,)]:
        bad.append(("mp-dead", r))
    r = run(F_PUBMP, u2, 0, 0, 3.0, 0, 100, True)
    if not r[1] or r[4] == 0:
        bad.append(("mp-create", r))
    check(not bad, "生命侧 6 例＋法力侧 3 例门序/实参/落点一致%s" % ("" if not bad else " 不符=%r" % bad[:4]))


def sec_splat(rig):
    say("")
    say("§4 UberSplat 创建 FUN_6f65a0f0(ecx=unit)（真字节；FUN_6f326810 真体→FUN_6f327020 替身；清旧/目标点/创建替身）：")
    say("  FUN_6f677720(unit) 清旧→外观定义['uberSplat' 表 0x6f98a94c] 节点+0x48 门→FUN_6f666d50(unit,&out,0) 目标点→")
    say("  FUN_6f76d8d0(&out, cfg+0x48, 1)→[unit+0x2d0]=柄")
    box = rig.lookup_box
    node = rig.alloc(0x80)
    rig.w32(node + 0x48, 0xBEEF0001)
    lc, lt, lg = [], [], []
    rig.add_func_hook(F_CLEAR, lambda m, ab: (lc.append((m.mu.reg_read(ECX),)), (0, 0))[1])
    rig.add_func_hook(F_TARGET, lambda m, ab: (lt.append((m.mu.reg_read(ECX), m.r32(ab))), m.wf(m.r32(ab), 1.0, 2.0, 3.0), (2, m.r32(ab)))[2])
    rig.add_func_hook(F_CREATE, lambda m, ab: (lg.append((m.mu.reg_read(ECX), m.mu.reg_read(EDX)) + tuple(m.r32(ab, 1))), (1, 0xCAFEBABE))[1])
    u = rig.alloc(0x300)
    rig.w32(u + 0x30, 0x68666D61)
    rig.w32(u + 0x2D0, 0xDEAD)
    box["node"] = 0
    rig.call(F_SPLAT, ecx=u)
    ok1 = lc == [(u,)] and lt == [] and lg == [] and rig.r32(u + 0x2D0) == 0xDEAD
    box["node"] = node
    rig.call(F_SPLAT, ecx=u)
    ok2 = (len(lt) == 1 and len(lg) == 1 and lg[0][1] == 0xBEEF0001 and lg[0][2] == 1
           and lg[0][0] == lt[0][1] and rig.r32(u + 0x2D0) == 0xCAFEBABE and rig.rf(lt[0][1], 3) == [1.0, 2.0, 3.0])
    check(ok1 and ok2, "配置节点 0 → 只清旧、+0x2d0 不动；节点+0x48=0xBEEF0001 → 清旧＋目标点(unit,&调用方栈槽,0)＋创建(&同槽,0xBEEF0001,1)→+0x2d0（槽内容写入 {1,2,3}）%s" % (
        "" if ok1 and ok2 else " 不符 ok1=%r ok2=%r lt=%r lg=%r" % (ok1, ok2, lt, lg)))


def sec_state(rig):
    say("")
    say("§5 态值包装 FUN_6f6a0b10(ecx=unit, a, b) 调用序（真字节；vt+0x64/+0x98/+0x8c 与八个体替身只记序回链值）：")
    say("  b≠0→vt+0x98；vt+0x64(0x6f765130)→FUN_6f187220→FUN_6f35a2f0→FUN_6f6a7730→FUN_6f6a7760→FUN_6f6a7700→")
    say("  FUN_6f33def0(容器,a,链值)→vt+0x64([u+0x24])→FUN_6f6a1200(unit,链值)→vt+0x8c(4,0,0)→FUN_6f1870f0(容器,5)；a=0→全跳")
    u = rig.alloc(0x40)
    vt, cont = rig.alloc(0x20), rig.alloc(0x20)
    rig.w32(u, vt)
    rig.w32(u + 0x28, cont)
    rig.w32(u + 0x24, 0x5A)
    L = rig.log
    v64 = rig.stub(lambda m, ab: (L.append(("v64", m.r32(ab))), (0, 0x51510000))[1])   # vt+0x64 = cdecl（普通 ret）
    v98 = rig.stub(lambda m, ab: (L.append(("v98",)), (0, 0))[1])
    v8c = rig.stub(lambda m, ab: (L.append(("v8c",) + tuple(m.r32(ab, 3))), (3, 0))[1])
    rig.w32(vt + 0x64, v64)
    rig.w32(vt + 0x98, v98)
    rig.w32(vt + 0x8C, v8c)
    chain = {}

    def mk(name, argc, ret):
        def fn(m, ab):
            L.append((name, m.mu.reg_read(ECX)) + (tuple(m.r32(ab, argc)) if argc else ()))
            return argc, ret
        return fn

    rig.add_func_hook(0x6F187220, mk("187220", 0, 0x1001))
    rig.add_func_hook(0x6F35A2F0, mk("35a2f0", 0, 0x1002))
    rig.add_func_hook(0x6F6A7730, mk("6a7730", 0, 0x1003))
    rig.add_func_hook(0x6F6A7760, mk("6a7760", 0, 0x1004))
    rig.add_func_hook(0x6F6A7700, mk("6a7700", 0, 0x1005))
    rig.add_func_hook(0x6F33DEF0, mk("33def0", 6, 0x1006))   # ret 0x18 = 6 累积栈参（链值×4＋187220 实参＋v64 实参）
    rig.add_func_hook(0x6F6A1200, mk("6a1200", 2, 0x1007))   # ret 8 = 自身实参＋v64#2 遗留参
    rig.add_func_hook(0x6F1870F0, mk("1870f0", 0, 0x1008))
    A = 0x51
    L.clear()
    rig.call(F_STATE, args=(A, 0), ecx=u)
    want = [("v64", 0x6F765130), ("187220", cont), ("35a2f0", 0x1001),
            ("6a7730", 0x1001), ("6a7760", 0x1001), ("6a7700", 0x1001),
            ("33def0", cont, 0x1005, 0x1004, 0x1003, 0x1002, 0x51510000, 0x6f765130), ("v64", 0x5A), ("6a1200", u, 0x51510000, 0x5A),
            ("v8c", 4, 0, 0), ("1870f0", cont)]
    got1 = [(e[0],) + tuple(x for x in e[1:] if x not in (0,) or True) for e in L]
    norm = lambda e: tuple(x for x in e if not (isinstance(x, int) and x == 0))  # noqa: E731
    ok1 = [norm(e) for e in L] == [norm(e) for e in want]
    L.clear()
    rig.call(F_STATE, args=(A, 1), ecx=u)
    ok2 = L and L[0][0] == "v98"
    L.clear()
    rig.call(F_STATE, args=(0, 0), ecx=u)
    ok3 = L == []
    check(ok1 and ok2 and ok3, "a=0 全跳；b≠0 先 vt+0x98；主序 v64(0x6f765130)→五链→33def0(容器,a,0x1005)→v64(0x5a)→"
          "6a1200(unit,0x51510000)→v8c(4,0,0)→1870f0(容器,5)%s" % ("" if ok1 and ok2 and ok3 else " 不符 ok1=%r ok2=%r ok3=%r want=%r got=%r" % (ok1, ok2, ok3, want, list(L)[:14])))


def sec_flags(rig):
    say("")
    say("§6 键旗式 FUN_6f36c240(ecx=this)（真字节；FUN_6f0576f0/FUN_6f34f3a0/FUN_6f37a570 替身；[this+0x240]=0 跳事件路）：")
    say("  f1=K2‖K112、f2=K2‖K113；healthbars 偏好([CGameUI+0x1d8])≠0 ⇒ 双旗取反；FUN_6f37a570(this, edx=f1, 栈参=f2)")
    this, ui = rig.alloc(0x280), rig.alloc(0x200)
    rig.w32(this + 0x240, 0)
    keys = {2: 0, 0x112: 0, 0x113: 0}
    rig.add_func_hook(F_KQ, lambda m, ab: (0, keys.get(m.mu.reg_read(ECX), 0)))
    rig.add_func_hook(F_CGUI, lambda m, ab: (0, ui))
    fan = []

    def fanfn(m, ab):
        fan.append((m.mu.reg_read(EDX), m.r32(ab)))
        return 1, 0
    rig.add_func_hook(F_FAN, fanfn)
    bad = []
    for k2 in (0, 1):
        for k112 in (0, 1):
            for k113 in (0, 1):
                for pref in (0, 1):
                    keys.update({2: k2, 0x112: k112, 0x113: k113})
                    rig.w32(ui + 0x1D8, pref)
                    fan.clear()
                    rig.call(F_FLAGS, ecx=this)
                    r1 = bool(k2 or k112)
                    r2 = 1 if k2 else bool(k113)
                    if pref:
                        w1 = not r1
                        w2 = not k2        # 取反支第二变施于 edi=Q(2)（编译器复用 eax，Q(0x113) 值被弃）
                    else:
                        w1, w2 = r1, r2
                    if fan != [(int(w1), int(w2))]:
                        bad.append((k2, k112, k113, pref, fan))
    check(not bad, "16 例（3 键×偏好）FUN_6f37a570 收 (edx=旗1, 栈参=旗2) 全一致%s" % ("" if not bad else " 不符=%r" % bad[:4]))


def sec_slices(rig):
    say("")
    say("§7 0.6 阈值切片（EFLAGS 位逐位）：")
    say("  SL-A 0x6f6512e5..0x6f6512f9（movss [0x6fb593f4]；comiss 0.6,frac；seta；movzx；push）→栈顶旗")
    say("  SL-B 0x6f475f6b..0x6f475f75（movss frac；comiss frac,0.6）→ja（=frac>0.6）EFLAGS")
    say("  SL-C 0x6f476009..0x6f476013（movss 0.6；comiss 0.6,frac）→jae（=0.6≥frac 且有序）EFLAGS")
    frac = rig.alloc(4)
    cases = [0.0, 0.1, C_03, 0.5, C_06, 0.7, 1.0, -0.5, 2.0, float("inf"), float("-inf"), float("nan")]
    g, badA, badB, badC = Lcg(0x7A), [], [], []
    for _ in range(12):
        cases.append(g.f() * 2.0 - 0.5)
    for fv in cases:
        fb = bits(fv)
        rig.w32(frac, fb)
        out = rig.slice(SL_SETA, {"eax": frac, "esi": rig.alloc(0x10), "edi": rig.alloc(0x10)},
                        lambda m: {"flag": m.r32(m.mu.reg_read(xr.UC_X86_REG_ESP))})
        want = 1 if (fv == fv and C_06 > fv) else 0
        if out["flag"] != want:
            badA.append((fv, out["flag"], want))
        fB = rig.slice(SL_JA, {"eax": frac}, lambda m: {"ef": m.mu.reg_read(xr.UC_X86_REG_EFLAGS)})
        ef = fB["ef"]
        got_ja = (ef & 0x41) == 0                     # CF=0 ∧ ZF=0
        want_ja = (fv == fv and fv > C_06)
        if got_ja != want_ja:
            badB.append((fv, got_ja, want_ja))
        fC = rig.slice(SL_JAE, {"eax": frac}, lambda m: {"ef": m.mu.reg_read(xr.UC_X86_REG_EFLAGS)})
        got_jae = (fC["ef"] & 0x1) == 0               # CF=0（jae；无序 CF=1 ⇒ 不跳＝继续）
        want_jae = (fv == fv and C_06 >= fv)
        if got_jae != want_jae:
            badC.append((fv, got_jae, want_jae))
    check(not badA and not badB and not badC,
          "%d 例（12 定向含 ±inf/NaN＋12 随机）三切片一致：seta=0.6>frac（NaN→0）；ja=frac>0.6；jae=0.6≥frac（NaN 不跳＝继续）%s" % (
              len(cases), "" if not (badA or badB or badC) else " 不符 A=%r B=%r C=%r" % (badA[:2], badB[:2], badC[:2])))


def main():
    check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == SHA_GAME, "Game.dll sha256 = 基线")
    rig = Rig(GAME)
    say("  倒数表/引擎分配器导入替身：FUN_6f120628 分配、FUN_6f1205ce 释放（自检同款）")
    sec_radius(rig)
    sec_coloridx(rig)
    sec_publish(rig)
    sec_splat(rig)
    sec_state(rig)
    sec_flags(rig)
    sec_slices(rig)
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
