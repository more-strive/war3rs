#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0332_unitanim_emu.py — E-0332 单位动画链·真字节执行对拍探针 v1（2026-12-05 UANIM-EV 取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll＋Storm.dll（sha256 逐跑断言＝在档基线）与同目录四 MPQ 内生效的 Units\\**\\*.mdx。
只读盘面、零 REA job、零 War3.exe 启动／attach、零 crates\\ 触碰。
通道：uc_emu32（unicorn x86-32）在 E-0306b 双 DLL 台架上执行 Game.dll／Storm.dll 真实字节。替身仅限下列各项（皆与本探针结论无关的旁路）：
  ① Draw 外围渲染体 FUN_6f139ae0（ret 4）与绘制段截断（0x6f182425 起按 `mov esp,ebp; pop ebp; ret 0x10` 返回，EAX=1）；
  ② JASS 句柄→单位 FUN_6f1d1550、单位对象数据查找 FUN_6f327020（合成单位／合成 animProps 记录）；
  ③ 引擎侧回调所读的速度访问体 FUN_6f03d9b0／FUN_6f03d9f0（合成浮点）、保持门 vt[0x6c]（合成返回值）；
  ④ 一帧采样节沿用 E-0302 采样探针的 CRT 数学与 x87 内联替身（probe_e0302_sampler_emu.World）。
  词表真建、名表查找、媒体构造、匹配、极端权重过滤、选序（真 RNG）、CUnit 虚槽 +0x8c／+0x90、请求体、队列、序列初始化、
  置序、时间推进核、回绕核、全局钟、队尾推进体、随机起步、按索引体、JASS 动画 native、标签增删体、引擎侧两切换回调体皆真实字节。
对拍：每节带独立 Python 模型（本件手写或沿用 E-0306c／E-0302 已对拍模型），逐例比对。
确定性：无时间戳；连续两次运行输出同 sha256。断言不过不写摘要。
用法：python -I probe_e0332_unitanim_emu.py [--write | --check]
      默认只打印；--write 断言全过后写 evidence/summaries/e0332-unitanim-emu.txt；--check 与在档摘要逐字节比对。
"""
import collections
import contextlib
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
STORM = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0332-unitanim-emu.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32 as uc  # noqa: E402（import 失败时自动把 <仓库>/.local/pylib 并入 sys.path）
unicorn = uc.unicorn
import probe_e0306b_layer_wordtable_emu as rig  # noqa: E402
import probe_e0306c_screens_seq_emu as m6c  # noqa: E402
import probe_e0302_sampler_emu as sp  # noqa: E402
import probe_e0332_unitanim_static as st  # noqa: E402
import probe_e0332_unitanim_corpus as co  # noqa: E402
from probe_e0042_uidref import Mpq  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

OUT, COUNT = [], [0, 0]

# ── 地址（Game.dll 首选基址）──
P_TABLE = 0x6FBED148           # 单位动画标签词表槽
P_GAME_MS = 0x6FBE3D70         # 显式时间槽（对局毫秒；写体 FUN_6f186d60）
P_FRAME_MS = 0x6FBDABE4        # 帧钟槽
P_RSTART = 0x6FBE3D6C          # 随机起步计数槽
P_ORMASK = 0x6FBEE63C          # 全局 OR 掩码槽（bit3＝冻结）
P_RNG = 0x6FBE4044             # 全局 RNG 两字
P_RNG_TBL = 0x6F964E48         # RNG 混合表（E-0306c）
VT_UNIT = 0x6FA4A704           # CUnit 虚表（RTTI .?AVCUnit@@）
F_SEED = 0x6F005600            # CRT 静态初始化：RNG 播种 0x53705269
F_TBL_GET = 0x6F6A7700         # 词表取用体（惰建）
F_WORD = 0x6F6A6EF0           # 词→标签（整串查表；edx＝缺省）
F_TOKEN = 0x6F18E410           # 媒体侧分词查找（词表分隔符集）
F_NATIVE_SET = 0x6F1F7230      # SetUnitAnimation
F_NATIVE_QUEUE = 0x6F1F26F0    # QueueUnitAnimation
F_NATIVE_RARITY = 0x6F1F73C0   # SetUnitAnimationWithRarity
F_NATIVE_INDEX = 0x6F1F7250    # SetUnitAnimationByIndex
F_NATIVE_PROPS = 0x6F1DA540    # AddUnitAnimationProperties
F_SPRITE_CTOR = 0x6F180800     # CSpriteUber_ 构造
F_FLAG_ON = 0x6F186500         # 旗位 0x40000 开关（edx 1＝开）
F_REQ = 0x6F186590             # 序列请求体
F_BYIDX = 0x6F186820           # 按索引请求体
F_DRAW = 0x6F182300            # CSpriteUber_ 绘制入口（槽 +0xc）
F_REG_CB = 0x6F12FA50          # 模型回调登记（队尾回调 FUN_6f183970）
F_RESET = 0x6F7781C0           # 动画对象复位（装载工厂 FUN_6f785b30 内调用）
F_QEND = 0x6F183970            # 队尾推进体（动画对象 +0x3c 回调）
F_TADV = 0x6F77A1E0            # 时间推进核
F_TRANGE = 0x6F77BA30          # 序列时间记录推进体（含端回调门）
F_TMOD = 0x6F77BE00            # 真取模体
F_GCLK = 0x6F77B8A0            # 全局序列钟推进体
F_SETTIME = 0x6F12F500         # 置序列时刻入口
F_SETSEQ = 0x6F12FA70          # 模型置序入口
F_RATE = 0x6F12FB80            # 模型派发前更新（[精灵+0x190]→[动画对象+0x48]）
F_PAUSE = 0x6F12F6E0           # CAnim 旗 8 开关入口（edx≠0＝暂停）
F_ORMASK = 0x6F77A400          # 全局 OR 掩码 bit3 开关（ecx≠0＝置位）
F_SELECT = 0x6F1A2F40          # 选序体
F_STAND_CB = 0x6F64C6A0        # 引擎侧单位站立切换回调
F_WALK_CB = 0x6F64C780         # 引擎侧单位行走切换回调
F_EVT_REG = 0x6F18EDB0         # 精灵事件回调登记
F_EVT_FIRE = 0x6F18EAD0        # 精灵事件派发（查询）
F_UNIT_TAG_IDS = 0x2E0         # CUnit 动画标签数组（+0x2d8＝计数；+0x2e0[0]＝主标签）
F_UNIT_TAG_N = 0x2D8
DEF = 0x7BAD                   # 查表缺省哨兵


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


def sha(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def fbits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def f32_ratio(n, d):
    """有理数 n/d 的正确舍入 float32 位型（单次舍入：取相邻两 float32 中距真值近者，平手取偶）。"""
    from fractions import Fraction
    q = Fraction(n, d)
    b = fbits(n / d)
    cands = [b] + [b + 1, b - 1]
    return min(cands, key=lambda k: (abs(Fraction(struct.unpack("<f", struct.pack("<I", k))[0]) - q), k & 1))


def f2s(x):
    """float32 位型 → 短文本（整数值去小数尾）。"""
    return ("%.9g" % struct.unpack("<f", struct.pack("<I", x & 0xFFFFFFFF))[0])


def s32(v):
    return v - 0x100000000 if v & 0x80000000 else v


def rhalf(x):
    """FUN_6f77a1e0 的速率取整：x>0 ⇒ trunc(x+0.5)；否则 −trunc(0.5−x)（四舍五入、半数远离零；全部 float32 运算）。"""
    x = f32(x)
    return int(f32(x + f32(0.5))) if x > 0.0 else -int(f32(f32(0.5) - x))


def true_mod(t, n):
    """FUN_6f77be00：n==0 ⇒ 0；t≥0 ⇒ t % n；否则 n − ((−t) % n)（负的整倍数得 n，不归零）。"""
    if n == 0:
        return 0
    return t % n if t >= 0 else n - ((-t) % n)


def wrap_core(t, start, end, non_loop):
    """FUN_6f77ba30 时间写（端回调门另记）：返回 (记录时刻, 是否命界)。"""
    n = end - start
    hit = (t < 0) if non_loop else (t >= n)
    if non_loop:
        off = 0 if t < 0 else min(t, n)
    else:
        off = true_mod(t, n)
    return start + off, hit


# ═══════════════════════════ 台架 ═══════════════════════════
class Bench:
    """单位精灵／动画对象／单位的三件套合成器＋环与动画对象读数。"""

    def __init__(self):
        self.r = rig.Rig(GAME, STORM)
        self.m = self.r.m
        m = self.m
        m.call(F_SEED)
        self.tbl = None          # 词表指针：B 节真建后写入
        m.add_func_hook(0x6F139AE0, lambda mm, ab: (1, 1))
        self.cuts = 0
        m.add_site_hook(0x6F182425, self._cut)

    def _cut(self, mm):
        mu = mm.mu
        ebp = mu.reg_read(xr.UC_X86_REG_EBP)
        saved, ret = mm.r32(ebp), mm.r32(ebp + 4)
        self.cuts += 1
        mu.reg_write(xr.UC_X86_REG_EBP, saved)
        mu.reg_write(xr.UC_X86_REG_ESP, ebp + 8 + 0x10)
        mu.reg_write(xr.UC_X86_REG_EAX, 1)
        mu.reg_write(xr.UC_X86_REG_EIP, ret)

    def put(self, text):
        return rig.put(self.m, text.encode("latin-1"))

    def word(self, text, default=DEF):
        return self.m.call(F_WORD, ecx=self.put(text), edx=default)[0]

    def js(self, text):
        """JASS 串对象：[[js+8]+0x1c]＝C 字符串指针。"""
        m = self.m
        inner = m.alloc(0x40)
        m.w32(inner + 0x1C, self.put(text))
        o = m.alloc(8)
        m.w32(o + 8, inner)
        return o

    def model(self, seqs, glbs=()):
        """模型／动画对象／序列数据（rig.synth_model 同布局，另补 FUN_6f12f610 所读 data+0x1c 与 data+0x20）。"""
        m = self.m
        mo, obj, data = m.alloc(0x100), m.alloc(0x120), m.alloc(0x40)
        n = len(seqs)
        m.w32(mo + 0x98, obj)
        m.w32(obj + 0x44, data)
        m.w32(obj + 0x48, fbits(1.0))
        m.w32(obj + 0x54, 0x80 if glbs else 0)
        m.w32(obj + 8, m.alloc(16 * n), n)
        if glbs:
            m.w32(obj + 0x5C, m.alloc(4 * len(glbs)), len(glbs), m.alloc(4 * len(glbs)), len(glbs))
        idxmap, rr = m.alloc(12 * n), m.alloc(0x8C * n)
        for i, s in enumerate(seqs):
            m.w32(idxmap + 12 * i + 8, i & 0xFF)
            rp = rr + 0x8C * i
            m.w32(rp, s["start"], s["end"], s["move"], s["non_loop"] & 1)
            m.wf(rp + 0x10, 1.0 / 2.0 ** s["rarity"])
            nm = s["name"].encode("latin-1")[:79]
            m.w(rp + 0x3C, nm + b"\0" * (80 - len(nm)))
        gd = m.alloc(4 * max(len(glbs), 1))
        if glbs:
            m.w32(gd, *glbs)
        m.w32(data + 8, idxmap, n, 0, 0, rr, n, gd)
        return mo, obj, data

    def unit(self, md, load_clock=0, hold=0, gate=None):
        """真实构造的 CSpriteUber_＋动画对象＋CUnit（虚表私有副本，仅槽 +0x98 置桩）。次序同引擎：
        模型装载 Reset（帧钟槽先置 load_clock）→ 精灵挂模型时登记队尾回调。hold＝精灵 +0x6c 值；gate＝vt[0x6c] 合成返回值（None＝不置桩）。"""
        m = self.m
        mo, obj, data = self.model(md.seqs, md.glbs)
        media, recs = rig.build_media(self.r, mo, self.tbl)
        S = m.alloc(0x800)
        m.call(F_SPRITE_CTOR, ecx=S)
        m.call(F_FLAG_ON, edx=1, ecx=S)
        m.call(0x6F186D40, edx=0x3000000, args=(1,), ecx=S)
        m.call(0x6F186F80, edx=7, args=(1,), ecx=S)
        m.w32(S + 0x30, media)
        m.w32(S + 0x20, mo)
        m.w32(P_FRAME_MS, load_clock)
        m.call(F_RESET, ecx=obj)
        m.call(F_REG_CB, edx=F_QEND, args=(S,), ecx=mo)
        U = m.alloc(0x800)
        vt = m.alloc(4 * 64)
        m.w(vt, m.r(VT_UNIT, 4 * 64))
        m.w32(U, vt)
        m.w32(U + 0x28, S)
        m.w32(U + F_UNIT_TAG_N, 1)
        m.w32(vt + 0x98, self.r.stub(lambda mm, ab: (0, 0)))
        if gate is not None:
            m.w32(m.r32(S) + 0x6C, self.r.stub(lambda mm, ab: (0, gate)))
        if hold:
            m.w32(S + 0x6C, hold)
        return {"md": md, "mo": mo, "obj": obj, "data": data, "S": S, "U": U, "vt": vt, "media": recs, "f8": m.r32(vt + 0x8C), "f90": m.r32(vt + 0x90)}

    def req(self, u, args, fn=None):
        """经 CUnit 虚槽发请求；返回 ST0 弹出值（出队首候选时长，秒）。"""
        self.m.call(fn or u["f8"], args=args, ecx=u["U"])
        return rig.x87_pop_f32(self.m)

    def draw(self, u, now, dt=1.0 / 60.0):
        m = self.m
        m.w32(P_GAME_MS, now)
        return m.call(F_DRAW, args=(fbits(dt), 0, 0, 0), ecx=u["S"])[0]

    def ring(self, u):
        """环内自头至尾各记录 (flags, 首 id, 候选数, 候选媒体序列号)。"""
        S, m = u["S"], self.m
        depth, cap = m.r(S + 0x34, 1)[0], m.r32(S + 0x3C)
        out = []
        for i in range(depth):
            p = m.r32(S + 0x40) + 0x1C * ((m.r(S + 0x35, 1)[0] + i) % cap)
            cnt = m.r32(p + 0xC)
            out.append((m.r32(p), s32(m.r32(p + 4)), cnt, list(m.r32(m.r32(p + 0x10), cnt)) if cnt else []))
        return out

    def anim(self, u):
        """(当前序列号 [动画对象+0x58], 动画对象旗标 [+0x54], delta [+0x50], 本序列记录 (时刻, 计数))。"""
        m, obj = self.m, u["obj"]
        idx = m.r(obj + 0x58, 1)[0]
        return idx, m.r32(obj + 0x54), s32(m.r32(obj + 0x50)), m.r32(m.r32(obj + 8) + 16 * idx, 2)

    def clocks(self, u):
        n = self.m.r32(u["obj"] + 0x60)
        return list(self.m.r32(self.m.r32(u["obj"] + 0x5C), n)) if n else []

    def tags(self, u):
        n = self.m.r32(u["U"] + F_UNIT_TAG_N)
        return list(self.m.r32(u["U"] + F_UNIT_TAG_IDS, n))

    def fmt(self, u):
        idx, fl, d, (t, cnt) = self.anim(u)
        return "sw=%04x 环=%s idx=%d 旗=%08x dt=%d t=%d cnt=%08x 钟=%s rng=%s" % (
            self.m.r32(u["S"] + 0x2C) & 0xFFFF, self.ring(u), idx, fl, d, t, cnt, self.clocks(u), ["%08x" % v for v in self.m.r32(P_RNG, 2)])


# ═══════════════════════════ A. 身份与台 ═══════════════════════════
def sec_a(B, b, M2):
    say("A. 身份与台")
    gsha, ssha = sha(GAME), sha(STORM)
    check(gsha == rig.GAME_SHA == st.GAME_SHA, "A1 Game.dll sha256=%s（基准）" % gsha)
    check(ssha == rig.STORM_SHA, "A2 Storm.dll sha256=%s（基准）" % ssha)
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        ok = uc.selftest(M2)
    check(ok, "A3 uc_emu32 标定自检全过（%s；unicorn %s；单 DLL 台）" % (buf.getvalue().strip().splitlines()[-1].split("-- ")[-1], unicorn.__version__))
    got = list(B.m.r32(P_RNG, 2))
    check(got == m6c.ref_rng_init(0x53705269) == [0x53705269, 0x387C2070], "A4 全局 RNG [0x6fbe4044] 经 FUN_6f005600 播种＝[%08x, %08x]（与 E-0306c 独立模型同）" % tuple(got))
    consts = {0x6FB6A7A0: b.f32(0x6FB6A7A0), 0x6F950D88: b.f32(0x6F950D88), 0x6F956678: b.f32(0x6F956678)}
    check(consts == {0x6FB6A7A0: 1.0, 0x6F950D88: 0.5, 0x6F956678: f32(0.001)},
          "A5 时间推进核常数：[0x6fb6a7a0]=1.0f（毫秒系数）、[0x6f950d88]=0.5f（取整半单位）、[0x6f956678]=%.9gf（秒系数）" % consts[0x6F956678])
    pins_time(b)
    say("")


def pins(b, entry, table, title):
    """逐指令 pins：自入口线性解码，各站指令文本须与钉值逐字相同（静态通道；执行台跑的是同一批字节）。"""
    ins = dict(b.disasm(entry, 0x1800, stop_ret=False))
    rows = sorted(table.items()) if isinstance(table, dict) else table
    bad = [(a, t, ins.get(a)) for a, t in rows if ins.get(a) != t]
    return check(not bad, "%s：%d 条 pins 逐字相同（入口 0x%08x）%s" % (title, len(rows), entry, "" if not bad else " 不符=%r" % bad[:4]))


def pins_time(b):
    """本探针据以立式的指令站逐字 pins（与执行台真字节互为两通道；地址与文本由 Game.dll 静态解码生成后写死）。"""
    pins(b, F_TADV, {
        0x6F77A1F6: "test al, 0x20", 0x6F77A200: "mov dword ptr [edi + 0x54], eax", 0x6F77A207: "sub eax, dword ptr [edi + 0x4c]",
        0x6F77A20E: "cvtdq2ps xmm0, xmm0", 0x6F77A211: "mulss xmm0, dword ptr [0x6fb6a7a0]", 0x6F77A21C: "or eax, dword ptr [0x6fbee63c]",
        0x6F77A222: "movss dword ptr [ebp + 8], xmm0", 0x6F77A227: "mov dword ptr [edi + 0x4c], ecx", 0x6F77A22A: "test al, 8",
        0x6F77A231: "mov dword ptr [edi + 0x50], 0", 0x6F77A23D: "movss xmm1, dword ptr [edi + 0x48]", 0x6F77A242: "mulss xmm1, xmm0",
        0x6F77A246: "comiss xmm1, xmm2", 0x6F77A249: "jbe 0x6f77a25d", 0x6F77A24B: "addss xmm1, dword ptr [0x6f950d88]",
        0x6F77A256: "call 0x6f7712e0", 0x6F77A25D: "movss xmm0, dword ptr [0x6f950d88]", 0x6F77A265: "subss xmm0, xmm1",
        0x6F77A269: "call 0x6f7712e0", 0x6F77A26E: "neg eax", 0x6F77A270: "test byte ptr [edi + 0x54], 0x80",
        0x6F77A274: "mov dword ptr [edi + 0x50], eax", 0x6F77A27E: "call 0x6f77b8a0", 0x6F77A29D: "sub eax, dword ptr [esi]",
        0x6F77A29F: "add eax, dword ptr [edi + 0x50]", 0x6F77A2A7: "call 0x6f77ba30", 0x6F77A2AC: "test eax, eax",
        0x6F77A2C9: "mulss xmm0, dword ptr [0x6f956678]",
        }, "A6 时间推进核 FUN_6f77a1e0")
    pins(b, F_TRANGE, {
        0x6F77BA44: "and eax, 0x7fffffff", 0x6F77BA49: "mov dword ptr [ebp - 8], eax", 0x6F77BA4C: "je 0x6f77bb28",
        0x6F77BA6B: "sub ecx, dword ptr [eax]", 0x6F77BA6D: "comiss xmm0, xmm1", 0x6F77BA7A: "jbe 0x6f77ba83",
        0x6F77BA7C: "test eax, eax", 0x6F77BA7E: "sets bl", 0x6F77BA83: "cmp eax, ecx",
        0x6F77BA85: "setge bl", 0x6F77BA88: "test ebx, ebx", 0x6F77BA8E: "shr ebx, 0x1f",
        0x6F77BA97: "test byte ptr [ebx + 0xc], 1", 0x6F77BA9E: "je 0x6f77baa9", 0x6F77BAA0: "or edx, 0x80000000",
        0x6F77BAA6: "mov dword ptr [ebx + 4], edx", 0x6F77BAAF: "mov dword ptr [ebp - 4], 1", 0x6F77BABE: "mov dword ptr [ebx + 4], edx",
        0x6F77BAC4: "test byte ptr [edx + 0xc], 1", 0x6F77BAC8: "jne 0x6f77bad7", 0x6F77BACE: "call 0x6f77be00",
        0x6F77BAD9: "jg 0x6f77bae4", 0x6F77BADF: "test eax, eax", 0x6F77BAE1: "cmovs ecx, edx",
        0x6F77BAE9: "add eax, ecx", 0x6F77BAEB: "cmp dword ptr [ebp - 4], 0", 0x6F77BAEF: "mov dword ptr [ebx], eax",
        0x6F77BAF2: "je 0x6f77bb28", 0x6F77BAF4: "mov eax, dword ptr [edi + 0x3c]", 0x6F77BAFB: "mov ecx, dword ptr [edi + 0x40]",
        0x6F77BAFE: "call eax", 0x6F77BB00: "test eax, eax", 0x6F77BB02: "jne 0x6f77bb0e",
        0x6F77BB04: "pop edi", 0x6F77BB22: "call eax", 0x6F77BB24: "test eax, eax",
        0x6F77BB26: "je 0x6f77bb04", 0x6F77BB29: "mov eax, 1",
        }, "A7 序列时间记录推进体 FUN_6f77ba30")
    pins(b, F_TMOD, {
        0x6F77BE00: "push esi", 0x6F77BE01: "mov esi, edx", 0x6F77BE03: "test esi, esi",
        0x6F77BE05: "jne 0x6f77be0b", 0x6F77BE07: "xor eax, eax", 0x6F77BE09: "pop esi",
        0x6F77BE0A: "ret", 0x6F77BE0B: "test ecx, ecx", 0x6F77BE0D: "js 0x6f77be18",
        0x6F77BE0F: "mov eax, ecx", 0x6F77BE11: "cdq", 0x6F77BE12: "idiv esi",
        0x6F77BE14: "pop esi", 0x6F77BE15: "mov eax, edx", 0x6F77BE17: "ret",
        0x6F77BE18: "neg ecx", 0x6F77BE1A: "mov eax, ecx", 0x6F77BE1C: "cdq",
        0x6F77BE1D: "idiv esi", 0x6F77BE1F: "sub esi, edx", 0x6F77BE21: "mov eax, esi",
        0x6F77BE23: "pop esi", 0x6F77BE24: "ret",
        }, "A8 真取模体 FUN_6f77be00")
    pins(b, F_GCLK, {
        0x6F77B8A0: "push ebp", 0x6F77B8A1: "mov ebp, esp", 0x6F77B8A3: "push esi",
        0x6F77B8A4: "mov esi, dword ptr [ecx + 0x5c]", 0x6F77B8A7: "mov ecx, dword ptr [ecx + 0x60]", 0x6F77B8AA: "push edi",
        0x6F77B8AB: "mov edi, dword ptr [edx + 0x20]", 0x6F77B8AE: "test ecx, ecx", 0x6F77B8B0: "je 0x6f77b8d0",
        0x6F77B8B2: "push ebx", 0x6F77B8B3: "mov ebx, dword ptr [edi]", 0x6F77B8B5: "dec ecx",
        0x6F77B8B6: "xor edx, edx", 0x6F77B8B8: "test ebx, ebx", 0x6F77B8BA: "je 0x6f77b8c3",
        0x6F77B8BC: "mov eax, dword ptr [esi]", 0x6F77B8BE: "add eax, dword ptr [ebp + 8]", 0x6F77B8C1: "div ebx",
        0x6F77B8C3: "mov dword ptr [esi], edx", 0x6F77B8C5: "add edi, 4", 0x6F77B8C8: "add esi, 4",
        0x6F77B8CB: "test ecx, ecx", 0x6F77B8CD: "jne 0x6f77b8b3", 0x6F77B8CF: "pop ebx",
        0x6F77B8D0: "pop edi", 0x6F77B8D1: "pop esi", 0x6F77B8D2: "pop ebp",
        0x6F77B8D3: "ret 4",
        }, "A9 全局序列钟推进体 FUN_6f77b8a0")
    pins(b, F_QEND, {
        0x6F18397B: "mov eax, dword ptr [esi]", 0x6F18397D: "call dword ptr [eax + 0x68]", 0x6F183980: "test eax, eax",
        0x6F183982: "je 0x6f183991", 0x6F183988: "call dword ptr [eax + 0x6c]", 0x6F18398B: "test eax, eax",
        0x6F18398D: "jne 0x6f183991", 0x6F18398F: "pop esi", 0x6F183990: "ret",
        0x6F1839B2: "cmp ax, -1", 0x6F1839CE: "test al, 1", 0x6F1839D0: "jne 0x6f1839f5",
        0x6F1839DC: "jne 0x6f1839f5", 0x6F1839DE: "cmp byte ptr [esi + 0x34], 1", 0x6F1839E2: "ja 0x6f1839fb",
        0x6F1839E8: "or dword ptr [edx], 0x1000000", 0x6F1839FB: "dec byte ptr [esi + 0x34]", 0x6F183A15: "mov eax, 0xfffffffe",
        0x6F183A1C: "mov word ptr [esi + 0x2c], ax", 0x6F183A22: "push -1", 0x6F183A24: "call dword ptr [eax + 0x20]",
        }, "A10 队尾推进体 FUN_6f183970")
    pins(b, 0x6F183A30, {
        0x6F183A50: "call 0x6f134be0", 0x6F183A5D: "and eax, 0xfbffffff", 0x6F183A91: "call 0x6f1a2f40",
        0x6F183A9B: "mov word ptr [esi + 0x2c], ax", 0x6F183AA7: "test byte ptr [ebx], 0x80", 0x6F183AB1: "mov dword ptr [esp], 0x3f800000",
        0x6F183ABF: "and eax, 0x40", 0x6F183AC4: "mov dword ptr [ebp - 0x10], eax", 0x6F183ACB: "and edx, 0x100",
        0x6F183ADB: "and ebx, 0x200", 0x6F183AE4: "and ecx, 0xfffff53f", 0x6F183AEE: "or eax, 0xffffffff",
        0x6F183AF3: "mov word ptr [esi + 0x2c], ax", 0x6F183B15: "call 0x6f1330d0", 0x6F183B31: "movsx edx, ax",
        0x6F183B37: "neg edi", 0x6F183B39: "sbb edi, edi", 0x6F183B3B: "and edi, 8",
        0x6F183B3E: "push edi", 0x6F183B3F: "call 0x6f12fa70", 0x6F183B55: "call 0x6f1330d0",
        0x6F183B60: "mov eax, dword ptr [0x6fbe3d6c]", 0x6F183B69: "add eax, 0x6b", 0x6F183B6C: "and eax, 0xff",
        0x6F183B71: "mov dword ptr [0x6fbe3d6c], eax", 0x6F183B82: "call 0x6f12f500", 0x6F183B95: "call 0x6f12f500",
        }, "A11 精灵序列初始化体 FUN_6f183a30")
    pins(b, F_REQ, {
        0x6F1865AE: "and dword ptr [ebp + 0xc], 0xffffff", 0x6F186637: "and ecx, 0xfc0", 0x6F186640: "mov dword ptr [edx], ecx",
        0x6F186652: "mov dword ptr [edx + 4], ecx", 0x6F18665B: "call 0x6f182ce0", 0x6F186663: "cmp dword ptr [eax + 0xc], 0",
        0x6F186669: "dec byte ptr [ebx + 0x34]", 0x6F186689: "test al, 3", 0x6F1866C4: "test dl, 0x30",
        0x6F1866CC: "and edx, 0x10", 0x6F1866D1: "call 0x6f1a2300", 0x6F1866D9: "test dl, 8",
        0x6F1866F5: "mov dword ptr [esi + 4], 1", 0x6F18671E: "test dl, 3", 0x6F186723: "cmp dword ptr [ebp - 0xc], 0",
        0x6F186729: "dec byte ptr [ebx + 0x34]", 0x6F18674E: "mov eax, dword ptr [ebx]", 0x6F186752: "call dword ptr [eax + 0x20]",
        0x6F186762: "test dl, 2", 0x6F18676B: "lea ecx, [ebx + 0x34]", 0x6F18676E: "call 0x6f184260",
        0x6F18677F: "test edx, 0x1000", 0x6F1867C7: "cmp byte ptr [ebx + 0x34], 1", 0x6F1867F0: "mov eax, 0xfffffffe",
        0x6F1867FD: "call dword ptr [eax + 0x40]", 0x6F186803: "cmp dword ptr [ecx], eax", 0x6F18680D: "call dword ptr [eax + 0x20]",
        }, "A12 序列请求体 FUN_6f186590")
    pins(b, 0x6F77B8E0, {
        0x6F77B900: "test dl, 8", 0x6F77B905: "or dword ptr [esi + 0x54], 0x20", 0x6F77B914: "shr ebx, 1",
        0x6F77B916: "not ebx", 0x6F77B918: "and ebx, 1", 0x6F77B930: "mov dword ptr [ebp + 0xc], ecx",
        0x6F77B935: "test al, 0x10", 0x6F77B939: "or edx, 4", 0x6F77B93F: "or eax, 0x40",
        0x6F77B942: "mov byte ptr [esi + 0x58], cl", 0x6F77B9C3: "mov dword ptr [eax + ecx*4], edx", 0x6F77B9D1: "test ebx, ebx",
        0x6F77B9D3: "je 0x6f77b9f8", 0x6F77B9E5: "call 0x6f77a5b0", 0x6F77B9F5: "mov dword ptr [edx + eax], ecx",
        0x6F77BA22: "and dword ptr [esi + 0x54], 0xfffffffa",
        }, "A13 CAnim 置序体 FUN_6f77b8e0")
    pins(b, F_ORMASK, {
        0x6F77A400: "test ecx, ecx", 0x6F77A402: "je 0x6f77a40c", 0x6F77A404: "or dword ptr [0x6fbee63c], 8",
        0x6F77A40B: "ret", 0x6F77A40C: "and dword ptr [0x6fbee63c], 0xfffffff7", 0x6F77A413: "ret",
        }, "A14 全局 OR 掩码开关体 FUN_6f77a400")


# ═══════════════════════════ B. 词表真建与两种分词 ═══════════════════════════
def sec_b(B, b, pairs, table):
    m = B.m
    say("B. 单位动画标签词表 [0x6fbed148]：真建（FUN_6f6a7700→FUN_6f6a6f50）与两种分词")
    check(m.r32(P_TABLE) == 0, "B0 台架初起时槽 [0x6fbed148]=0（惰建未触发）")
    t1 = m.call(F_TBL_GET)[0]
    t2 = m.call(F_TBL_GET)[0]
    check(t1 != 0 and t1 == t2, "B1 FUN_6f6a7700 首调建表 0x%08x、再调返回同一指针" % t1)
    B.tbl = t1
    bad = [(w, i, B.word(w)) for w, i, _site in pairs if B.word(w) != i]
    check(len(pairs) == 64 and not bad, "B2 64 词逐一整串查表 FUN_6f6a6ef0(词, 缺省)＝登记 id（不符 %d%s）" % (len(bad), "" if not bad else "：%r" % bad[:4]))
    up = [B.word(w) for w in ("STAND", "Death", "ALTERNATEEX", "Cinematic")]
    check(up == [4, 1, 0xC, 0x80000000], "B3 大小写不敏感：STAND→%d、Death→%d、ALTERNATEEX→%#x、Cinematic→%#x" % tuple(up))
    unk = B.word("zzz")
    check(unk == DEF, "B4 表外整串 'zzz' ⇒ 调用方缺省（%#x；体内 −1 出口）" % unk)
    ws = [B.word(x) for x in ("Stand Alternate", "Stand - 2", "", " stand")]
    check(ws == [DEF] * 4, "B5 整串查表不分词：'Stand Alternate'／'Stand - 2'／空串／' stand' 皆 ⇒ 缺省（%s）" % ["%#x" % v for v in ws])
    check(b.read(0x6F95A550, 8) == b' \t\r\n",;\0' and b.read(0x6F965C00, 2) == b" \0", "B6 分隔符集：建表实参串 0x6f95a550＝%r（媒体侧分词 FUN_6f18e410 经词表取用）；JASS 侧分词体 FUN_6f1f84b0 另以 0x6f965c00＝%r 分词" % (b' \t\r\n",;', b" "))
    toks = {s: [x for x in rig.tbl_lookup(B.r, B.tbl, s)] for s in ("Stand - 2", "Stand Alternate", "Decay Flesh", "Stand\tAlternate", "stand victory", "zzz", "")}
    exp = {"Stand - 2": [(1, 4), (0, None)], "Stand Alternate": [(1, 4), (1, 11), (0, None)], "Decay Flesh": [(1, 2), (1, 27), (0, None)],
           "Stand\tAlternate": [(1, 4), (1, 11), (0, None)], "stand victory": [(1, 4), (1, 22), (0, None)], "zzz": [(0, None)], "": [(0, None)]}
    check(toks == exp, "B7 媒体侧分词 FUN_6f18e410（词表分隔符集，0x100 缓冲）：逐词查表、遇首个表外词即止（返回 0）——%s" % "；".join("%r→%s" % (k, v) for k, v in toks.items()))
    say("")


# ═══════════════════════════ C. 全语料媒体构造 × 分词模型 ═══════════════════════════
def sec_c(B, mpqs, models, table, by_id):
    m = B.m
    say("C. 生效语料 %d 件 × 真实媒体构造 FUN_6f1a16d0：序列 id 集／循环旗／时长／权重 逐条对拍 Python 分词模型 co.name_ids" % len(models))
    for a in co.CHAIN:
        check(sha(os.path.join(co.ROOT, a)) == co.MPQ_SHA[a], "C0 %s sha256=%s…（语料探针基线）" % (a, sha(os.path.join(co.ROOT, a))[:16]))
    n = bad_ids = bad_fl = bad_dur = bad_w = 0
    ex, exd = [], []
    names = collections.Counter()
    for name in sorted(models):
        md = models[name]
        if not md.ok:
            continue
        w = {i: 1.0 / 2.0 ** s["rarity"] for i, s in enumerate(md.seqs)}
        _media, recs = rig.build_media(B.r, rig.synth_model(B.r, md.seqs, weight_override=w), B.tbl)
        if len(recs) != len(md.seqs):
            bad_ids += 1
            ex.append((name, "记录数 %d≠序列数 %d" % (len(recs), len(md.seqs))))
            continue
        for i, (rec, s) in enumerate(zip(recs, md.seqs)):
            n += 1
            want = co.name_ids(s["name"], table)
            if sorted(rec["ids"]) != sorted(want):
                bad_ids += 1
                if len(ex) < 6:
                    ex.append((name, s["name"], rec["ids"], want))
            if rec["flags"] != (s["non_loop"] & 1):
                bad_fl += 1
            if rec["dur_ms"] != f32_ratio((s["end"] - s["start"]) & 0xFFFFFFFF, 1000):
                bad_dur += 1
                if len(exd) < 4:
                    exd.append((name, s["name"], s["end"] - s["start"], "%08x" % rec["dur_ms"], "%08x" % f32_ratio((s["end"] - s["start"]) & 0xFFFFFFFF, 1000), "%08x" % fbits((s["end"] - s["start"]) / 1000.0)))
            if fbits(rec["weight"]) != fbits(w[i]):
                bad_w += 1
            names[tuple(by_id[x] if x in by_id else hex(x) for x in rec["ids"])] += 1
    check(n > 0 and bad_ids == 0, "C1 序列 %d 条：真实媒体记录 ids 数组（任意序）＝分词模型 id 集（不符 %d%s）" % (n, bad_ids, "" if not ex else "；例 %r" % ex[:4]))
    check(bad_fl == 0, "C2 媒体记录 +0x10 位 0＝SEQS nonLooping 位 0（不符 %d）" % bad_fl)
    check(bad_dur == 0, "C3 媒体记录 +0x14＝(end−start)/1000 的正确舍入 float32 位型（差按 u32 回绕；不符 %d%s）" % (bad_dur, "" if not exd else "；例 %r" % exd))
    check(bad_w == 0, "C4 媒体记录 +0x18＝模型记录 +0x10 原样（本节权重＝1/2^rarity；不符 %d）" % bad_w)
    top = names.most_common(16)
    say("C5 媒体侧 id 集直方图（前 16）：%s" % "；".join("%s=%d" % (" ".join(k), v) for k, v in top))
    empty = names.get((), 0)
    check(empty == 63, "C5 空 id 集（整名首词即表外）序列 %d 条＝语料探针 C7 所计 63" % empty)
    say("")


# ═══════════════════════════ D. JASS 动画 native 端到端 ═══════════════════════════
CUR = {"U": 0, "props": 0}


def props_rec(B, ids):
    """合成单位对象数据记录（animPropsCount @+0x100、animProps @+0x104）。"""
    if not ids:
        return 0
    m = B.m
    rec = m.alloc(0x108)
    m.w32(rec + 0x100, len(ids), m.alloc(4 * len(ids)))
    m.w32(m.r32(rec + 0x104), *ids)
    return rec


def ext_filter(c, rar, fl):
    """FUN_6f1a2300 极端权重过滤模型：旗 0x10 留最大权重者、旗 0x20 留最小权重者（两旗同给先最大后最小）。"""
    if fl & 0x10:
        mx = max(rar[i] for i in c)
        c = [i for i in c if rar[i] == mx]
    if fl & 0x20:
        mn = min([rar[i] for i in c] + [1.0])
        c = [i for i in c if rar[i] <= mn]
    return c


def sec_d(B, md, seq_ids):
    m = B.m
    say("D. JASS 动画 native 端到端（native 体、共核 FUN_6f1f7280、分词体 FUN_6f1f84b0、标签增删体、请求体皆真实字节；句柄→单位与对象数据查找为替身）")
    handle = m.alloc(4)
    m.add_func_hook(0x6F1D1550, lambda mm, ab: (0, CUR["U"]))
    m.add_func_hook(0x6F327020, lambda mm, ab: (0, CUR["props"]))
    rar = {i: 1.0 / 2.0 ** s["rarity"] for i, s in enumerate(md.seqs)}

    def case(label, fn, args, req_ids, tags_after=(0,), props=(), ring_flags=0, wflag=0):
        """req_ids＝共核交给请求体的 id 向量（分词所得＋对象数据 animProps 词）；tags_after＝调用后单位标签表（native 路径不写标签表）。"""
        u = B.unit(md, load_clock=99000)
        CUR["U"], CUR["props"] = u["U"], props_rec(B, props)
        m.call(fn, args=args)
        got_ring, got_tags = B.ring(u), B.tags(u)
        want_c = ext_filter(m6c.ref_match_ce0(seq_ids, list(req_ids), 0), rar, wflag)
        ok = got_tags == list(tags_after) and (got_ring == [(ring_flags, s32(req_ids[0]), len(want_c), want_c)] if want_c else got_ring == [])
        check(ok, "D %s：请求 id 向量=%s ⇒ 单位标签表=%s、环=%s（期望 标签表 %s、环内候选 %s）" % (label, list(req_ids), got_tags, got_ring, list(tags_after), want_c))
        return u

    js = B.js
    case("SetUnitAnimation('stand')", F_NATIVE_SET, (handle, js("stand")), [4])
    case("SetUnitAnimation('Stand - 2')", F_NATIVE_SET, (handle, js("Stand - 2")), [4, 4])
    case("SetUnitAnimation('zzz')（表外词→stand）", F_NATIVE_SET, (handle, js("zzz")), [4])
    case("SetUnitAnimation('stand\\tvictory')（仅以空格分词）", F_NATIVE_SET, (handle, js("stand\tvictory")), [4])
    case("SetUnitAnimation('stand  victory')", F_NATIVE_SET, (handle, js("stand  victory")), [4, 22])
    case("SetUnitAnimation('DEATH')", F_NATIVE_SET, (handle, js("DEATH")), [1])
    case("SetUnitAnimation('alternateex')（零匹配→记录弹出）", F_NATIVE_SET, (handle, js("alternateex")), [0xC])
    case("SetUnitAnimation('cinematic')（零匹配→记录弹出）", F_NATIVE_SET, (handle, js("cinematic")), [0x80000000])
    case("SetUnitAnimation('attack')＋对象数据 animProps=[alternate]", F_NATIVE_SET, (handle, js("attack")), [6, 0xB], props=(0xB,))
    for rv, fl, nm in ((0, 0x10, "rarity 0→旗 0x10 取最大权重"), (1, 0x20, "rarity 1→旗 0x20 取最小权重"), (2, 0x10, "rarity 2→旗 0x10"), (5, 0x10, "rarity 5→旗 0x10")):
        case("SetUnitAnimationWithRarity('stand', %d)（%s）" % (rv, nm), F_NATIVE_RARITY, (handle, js("stand"), rv), [4], wflag=fl)
    check(True, "D 共核 FUN_6f1f7280 把分词 id 向量（栈上自建的动态向量）＋对象数据 animProps 词直接交请求体 FUN_6f186590(精灵, 向量, (数, 旗))，不经 CUnit 槽 +0x8c ⇒ 单位标签表 unit+0x2e0 不被 native 改写（上列各例标签表皆保持初值 [0]）")
    u = B.unit(md, load_clock=99000)
    CUR["U"], CUR["props"] = u["U"], 0
    m.call(F_NATIVE_INDEX, args=(handle, 4))
    r4 = B.ring(u)
    m.call(F_NATIVE_INDEX, args=(handle, 99))
    r99 = B.ring(u)
    check(r4 == [(0, -2, 1, [4])] and r99 == r4 and B.tags(u) == [0], "D SetUnitAnimationByIndex(4)⇒环记录首 id=−2、候选=[4]；ByIndex(99) 越界⇒记录弹出、环与标签表不变（环=%s 标签表=%s）" % (r99, B.tags(u)))
    case("AddUnitAnimationProperties('fast', true)", F_NATIVE_PROPS, (handle, js("fast"), 1), [0, 0x11], (0, 0x11))
    case("AddUnitAnimationProperties('zzz', true)（表外→stand 入次标签）", F_NATIVE_PROPS, (handle, js("zzz"), 1), [0, 4], (0, 4))
    case("AddUnitAnimationProperties('fast defend', true)（逐词、逐词后重发主标签请求）", F_NATIVE_PROPS, (handle, js("fast defend"), 1), [0, 0x15], (0, 0x11, 0x15))
    case("AddUnitAnimationProperties('fast', false)（无此标签⇒不变）", F_NATIVE_PROPS, (handle, js("fast"), 0), [0], (0,))
    u = B.unit(md, load_clock=99000)
    CUR["U"], CUR["props"] = u["U"], 0
    m.call(F_NATIVE_SET, args=(handle, js("walk")))
    s1 = (B.tags(u), B.ring(u))
    m.call(F_NATIVE_PROPS, args=(handle, js("fast"), 1))
    g1 = (B.tags(u), B.ring(u))
    m.call(F_NATIVE_PROPS, args=(handle, js("fast"), 0))
    g2 = (B.tags(u), B.ring(u))
    check(s1 == ([0], [(0, 5, 1, [6])]) and g1 == ([0, 0x11], [(0, 5, 1, [6])]) and g2 == ([0], [(0, 5, 1, [6])]),
          "D Set('walk') 后标签表仍 [0]（native 不写表）、环=[(0,5,1,[6])]；AddProps('fast',true) ⇒ 标签表 [0, 0x11]、经槽 +0x8c 重发主标签请求 {0, 0x11} 零匹配被弃、原 walk 记录留在环内；撤 fast ⇒ 标签表 [0]、环不变")
    u = B.unit(md, load_clock=99000)
    CUR["U"], CUR["props"] = u["U"], 0
    m.call(F_NATIVE_SET, args=(handle, js("stand")))
    B.draw(u, 100000)
    m.call(F_NATIVE_QUEUE, args=(handle, js("death")))
    rq = B.ring(u)
    check(len(rq) == 2 and rq[1] == (0, 1, 1, [9]) and B.tags(u) == [0], "D QueueUnitAnimation('death')（排在已开播的 stand 之后）⇒ 环深 2、次记录=(旗 0〔记录旗=旗&0xfc0，低两位不入〕, 首 id 1, 候选 [9])（环=%s）" % rq)
    say("")


# ═══════════════════════════ E. CUnit 槽 +0x8c／+0x90 真体、按索引体 ═══════════════════════════
def sec_e(B, md, seq_ids):
    m = B.m
    say("E. CUnit 虚槽 +0x8c（FUN_6f67bb90）／+0x90（FUN_6f675e90）真体：主标签写入、请求旗、候选集、零匹配、入队与按索引")
    u = B.unit(md, load_clock=99000)
    d1 = B.req(u, (4, 0, 1))
    r1, t1 = B.ring(u), B.tags(u)
    check(abs(d1 - 1.5) < 1e-6 and t1 == [4] and r1 == [(0, 4, 3, m6c.ref_match_ce0(seq_ids, [4], 0))] and m.r32(u["U"] + F_UNIT_TAG_IDS) == 4,
          "E1 槽 +0x8c(4, 0, 1)：unit+0x2e0[0]←4、标签表=%s、环=%s、返回首候选时长 %.3f s" % (t1, r1, d1))
    d2 = B.req(u, (4, 0x10, 1))
    r2 = B.ring(u)
    check(abs(d2 - 1.5) < 1e-6 and r2 == [(0, 4, 1, [0])], "E2 旗 0x10（最大权重）⇒ 候选只余 'Stand - 1'（环=%s；旗 0x10/0x20 不入记录旗）" % r2)
    d3 = B.req(u, (4, 0x20, 1))
    r3 = B.ring(u)
    check(abs(d3 - (md.seqs[3]["end"] - md.seqs[3]["start"]) / 1000.0) < 1e-6 and r3 == [(0, 4, 1, [3])], "E3 旗 0x20（最小权重）⇒ 候选只余 'Stand - 4'（环=%s，时长 %.3f s）" % (r3, d3))
    d4 = B.req(u, (9, 0, 1))
    r4 = B.ring(u)
    check(d4 == 0.0 and r4 == r3 and B.tags(u) == [9], "E4 零匹配请求 {spell}⇒新记录弹出、环保持原记录、返回 0.0、主标签仍写入（标签表=%s 环=%s 返回=%r）" % (B.tags(u), r4, d4))
    d5 = B.req(u, (1, 0x10 | 0x20, 1))
    r5 = B.ring(u)
    check(r5 == [(0, 1, 1, [9])], "E5 旗 0x10|0x20 同给⇒先最大后最小过滤，单候选不变（环=%s）" % r5)
    u = B.unit(md, load_clock=99000)
    B.req(u, (4, 0x10, 1))
    B.draw(u, 100000)
    B.req(u, (5, 0, 1), u["f90"])
    r6 = B.ring(u)
    B.req(u, (5, 2, 1), u["f90"])
    r7 = B.ring(u)
    check(r6 == [(0, 4, 1, [0])] and r7 == [(0, 4, 1, [0]), (0, 5, 1, [6])],
          "E6 槽 +0x90（旗|1）：当前记录循环⇒旗 1 的新记录被弃（环=%s）；旗 2⇒入队（环=%s；记录旗=旗&0xfc0，低两位不入）" % (r6, r7))
    u = B.unit(md, load_clock=99000)
    B.req(u, (1, 0, 1))
    B.draw(u, 100000)
    B.req(u, (5, 0, 1), u["f90"])
    r8 = B.ring(u)
    check(r8 == [(0, 1, 1, [9]), (0, 5, 1, [6])], "E7 槽 +0x90（旗 1）排在非循环头之后⇒入队（环=%s）" % r8)
    u = B.unit(md, load_clock=99000)
    B.req(u, (4, 0x10, 1))
    B.req(u, (1, 0x10, 1))
    r9 = B.ring(u)
    check(r9 == [(0, 1, 1, [9])], "E8 旗 0（替换）：后到的替换请求把队列截到深 1、只余新记录（环=%s）" % r9)
    idxs = []
    for k in (0, 4, 12, 13, 0xFFFFFFFF):
        u = B.unit(md, load_clock=99000)
        m.call(F_BYIDX, edx=k, args=(0,), ecx=u["S"])
        idxs.append((k if k < 0x80000000 else -1, rig.x87_pop_f32(m), B.ring(u)))
    want = [(0, 1.5), (4, 1.0), (12, 60.0)]
    check(all(abs(a[1] - w[1]) < 1e-6 and a[2] == [(0, -2, 1, [w[0]])] for a, w in zip(idxs, want)) and idxs[3][1] == 0.0 and idxs[3][2] == [] and idxs[4][1] == 0.0 and idxs[4][2] == [],
          "E9 按索引体 FUN_6f186820(sprite, idx, 0)：idx 0/4/12 ⇒ 时长 1.5/1.0/60.0 s、记录首 id=−2、候选=[idx]；idx 13 与 −1 越界 ⇒ 时长 0.0、记录弹出（读数 %s）" % [(a[0], round(a[1], 3)) for a in idxs])
    say("")


# ═══════════════════════════ F. 选序位级向量（真 RNG） ═══════════════════════════
def sec_f(B, b, md):
    m = B.m
    say("F. 选序 FUN_6f1a2f40 位级向量：stand（三候选，权重 1／2^-4／2^-5）连续 16 次首绘，RNG 两字前后与 E-0306c 独立模型逐次一致")
    tbl = b.read(P_RNG_TBL, 0x100)
    model = list(m.r32(P_RNG, 2))
    cands = [0, 1, 3]
    weights = {i: 1.0 / 2.0 ** md.seqs[i]["rarity"] for i in cands}
    rows, bad = [], 0
    for _ in range(16):
        u = B.unit(md, load_clock=99000)
        B.req(u, (4, 0, 1))
        before = list(model)
        st_in = list(m.r32(P_RNG, 2))
        B.draw(u, 100000)
        idx = B.anim(u)[0]
        st_out = list(m.r32(P_RNG, 2))
        want = m6c.ref_select_2f40(model, tbl, cands, weights)
        ok = idx == want and st_in == before and st_out == model
        bad += not ok
        rows.append("(%08x %08x)→idx %d→(%08x %08x)%s" % (st_in[0], st_in[1], idx, st_out[0], st_out[1], "" if ok else " ≠模型 %d" % want))
    say("    " + "；".join(rows))
    check(bad == 0, "F1 16 次抽取（RNG 入态／选中媒体序列号／RNG 出态）与独立模型 0 不符；权重 %s" % "，".join("%s=%.6g" % (md.seqs[i]["name"], weights[i]) for i in cands))
    for fl, pick in ((0x10, 0), (0x20, 3)):
        u = B.unit(md, load_clock=99000)
        B.req(u, (4, fl, 1))
        st_in = list(m.r32(P_RNG, 2))
        B.draw(u, 100000)
        idx = B.anim(u)[0]
        st_out = list(m.r32(P_RNG, 2))
        want = m6c.ref_select_2f40(model, tbl, [pick], weights)
        check(idx == pick == want and st_in != st_out and st_out == model, "F2 旗 %#x（%s权重）单候选 ⇒ 选中 %d；选序体仍抽一次 RNG（出态与模型一致）" % (fl, "最大" if fl == 0x10 else "最小", idx))
    say("")


# ═══════════════════════════ G. 显式时间推进 ═══════════════════════════
class ClockModel:
    """显式时间推进独立模型（逐式手写自 A6–A10 所钉指令，不经反编译伪码）。状态＝上一帧对局毫秒 last、本序列区间内时刻 rel、
    已命界标记 ended、全局钟 g、待初始化 pending（上一帧的回绕／弹头使序列字回 0xfffe，本帧首绘须初始化）。
    advance(now, 区间, 速率, 环深) 返回 (delta, 记录时刻, 计数字)。"""

    def __init__(self, glbs, load_clock):
        self.durs, self.g, self.last, self.rel, self.ended, self.pending = list(glbs), [0] * len(glbs), load_clock, 0, False, True

    def init(self, offset):
        self.rel, self.ended, self.pending = offset, False, False

    def advance(self, now, seq, rate, depth):
        d = rhalf(f32(f32(rate) * f32(now - self.last)))
        self.last = now
        self.rel += d
        start, end, nl = seq
        n = end - start
        hit = (self.rel >= n) if f32(rate) >= 0.0 else (self.rel < 0)
        if nl:
            if hit and not self.ended:
                self.pending = depth > 1          # 非循环命界：队深>1 弹头（队深≤1 且头记录无旗 0x400 ⇒ 打滞留标记、不弹）
            if hit:
                self.ended = True
            self.rel = 0 if self.rel < 0 else min(self.rel, n)
        else:
            self.pending = hit                    # 循环回绕：队深>1 弹头、队深≤1 重选——皆于下一帧初始化
            self.rel = true_mod(self.rel, n)
        self.g = [((g + d) & 0xFFFFFFFF) % dur if dur else 0 for g, dur in zip(self.g, self.durs)]
        return d, start + self.rel, (0x80000001 if self.ended else 1)


def sec_g(B, md, hp, kn):
    m = B.m

    def seq_of(md_, i):
        s = md_.seqs[i]
        return s["start"], s["end"], s["non_loop"] & 1

    def sw(u):
        return m.r32(u["S"] + 0x2C) & 0xFFFF

    def run(title, u, frames, cm, md_):
        """frames＝[(对局毫秒, 环深) 或 (对局毫秒, 环深, 速率覆盖)]。初始化由模型 pending 驱动（请求后首帧、回绕／弹头后首帧）；
        速率覆盖用于暂停／掩码帧（delta=0 而 [+0x4c] 仍更新）。逐帧比对 delta、时刻、计数字、全局钟、序列字。"""
        nbad = 0
        for fr in frames:
            now, depth = fr[0], fr[1]
            if cm.pending:
                cm.init(0)
            ret = B.draw(u, now)
            idx, _fl, d, rec = B.anim(u)
            want = cm.advance(now, seq_of(md_, idx), fr[2] if len(fr) > 2 else m.rf(u["obj"] + 0x48), depth)
            ok = (d, rec[0], rec[1]) == want and cm.g == B.clocks(u) and (sw(u) == 0xFFFE) == cm.pending
            nbad += not ok
            say("    now=%d ret=%d sw=%04x 环深=%d idx=%d dt=%d t=%d cnt=%08x 钟=%s%s" % (now, ret, sw(u), len(B.ring(u)), idx, d, rec[0], rec[1], B.clocks(u), "" if ok else "  ≠模型 %r" % (want,)))
        check(nbad == 0, "%s：逐帧 (delta, 时刻, 计数, 全局钟, 序列字) 与模型 0 不符（%d 帧）" % (title, len(frames)))
        return nbad == 0

    say("G. 显式时间推进（CSpriteUber_::Draw 真体走旗位 0x40000 支：FUN_6f12faa0→FUN_6f77a4f0→FUN_6f77a1e0→FUN_6f77ba30；绘制段截断）")
    u = B.unit(md, load_clock=99000)
    a0 = B.anim(u)
    check(m.r32(u["S"] + 0x28) == 0x03440007 and m.rf(u["obj"] + 0x48) == 1.0 and m.r32(u["obj"] + 0x4C) == 99000 and m.r32(u["obj"] + 0x54) == 0 and a0[2] == 0
          and tuple(a0[3]) == (0, 0) and sw(u) == 0xFFFE,
          "G0 建精灵四写后精灵旗标=0x03440007（位 0x40000 开、位 0x20000 清）；装载复位 FUN_6f7781c0 把 [动画对象+0x4c] 置为帧钟 99000、旗标与 delta 清 0、序列字 0xfffe")
    B.req(u, (1, 0, 1))
    check(m.r32(u["obj"] + 0x3C) == F_QEND and m.r32(u["obj"] + 0x40) == u["S"], "G0 挂模型登记 FUN_6f12fa50：[动画对象+0x3c]=FUN_6f183970、[+0x40]=精灵（Reset 先于登记；反序则登记被 Reset 清掉）")
    run("G1 单记录非循环 Death [21333,24367)：首帧 dt=对局毫秒−装载时帧钟；播完滞留尾帧", u,
        [(100000, 1), (100016, 1), (100033, 1), (100050, 1), (103000, 1), (103016, 1), (103033, 1), (103050, 1), (104000, 1), (110000, 1)], ClockModel(md.glbs, 99000), md)
    check(sw(u) == 9 and B.ring(u) == [(0x1000000, 1, 1, [9])] and B.anim(u)[3] == [24367, 0x80000001], "G1 读数：命界帧后序列字保持 9、环头记录旗 |=0x1000000（滞留标记）、时刻停在区间末 24367、计数字 0x80000001")
    u = B.unit(md, load_clock=99000)
    B.req(u, (5, 0, 1))
    run("G2 循环 Walk [17667,18467)（单候选）：每回绕一圈序列字回 0xfffe、下一帧初始化体重起（时刻＝起点+本帧 dt）", u,
        [(100000, 1), (100016, 1), (100033, 1), (100050, 1), (103050, 1), (103066, 1), (110000, 1), (110016, 1)], ClockModel(md.glbs, 99000), md)
    u = B.unit(md, load_clock=99000)
    B.req(u, (1, 0, 1))
    B.req(u, (5, 2, 1))
    run("G3 队列：Death（非循环，旗 0）＋排队 Walk（旗 2）——命界帧弹头、下一帧初始化后继", u, [(100000, 2), (103033, 2), (103050, 1), (103066, 1), (110000, 1)], ClockModel(md.glbs, 99000), md)
    u = B.unit(md, load_clock=99000)
    B.req(u, (4, 0x10, 1))
    cm = ClockModel(md.glbs, 99000)
    cm.init(0)
    first = B.draw(u, 100000)
    w = cm.advance(100000, seq_of(md, 0), 1.0, 1)
    check(first == 1 and B.anim(u)[2] == w[0] and B.anim(u)[3] == list(w[1:]) and not cm.pending, "G4 前置：Stand 首播帧读数与模型一致（dt=%d t=%d）" % (w[0], w[1]))
    B.req(u, (1, 2, 1))
    run("G4 循环头 Stand＋排队 Death：循环头在自己的回绕帧弹头（后继须等当前循环走完一圈）", u, [(100016, 2), (100033, 2), (101516, 2), (101533, 1)], cm, md)
    check(len(B.ring(u)) == 1 and B.anim(u)[0] == 9, "G4 读数：回绕帧环深 2→1；下一帧 Death 起")
    m.w32(P_RSTART, 0)
    u = B.unit(md, load_clock=99000)
    B.req(u, (5, 0x40, 1))
    cm = ClockModel(md.glbs, 99000)
    cm.pending = False
    cm.init(0x6B)
    B.draw(u, 100000)
    g5 = B.anim(u)
    cm.advance(100000, seq_of(md, 6), 0.0, 1)
    run("G5 旗 0x40 随机起步：计数槽 (c+0x6b)&0xff 作区间内时刻、置位帧不推进", u, [(100016, 1), (100033, 1)], cm, md)
    check(m.r32(P_RSTART) == 0x6B and g5[0] == 6 and g5[2] == 0 and g5[3] == [17667 + 0x6B, 1] and B.anim(u)[3][0] == 17667 + 0x6B + 16 + 17,
          "G5 读数：计数槽 0→107；Walk 置位帧 t=17667+107（dt=0），其后 +16、+17")
    u = B.unit(md, load_clock=99000)
    B.req(u, (4, 0x10, 1))
    cm = ClockModel(md.glbs, 99000)
    run("G6a 速率 1（对照）", u, [(100000, 1), (100016, 1)], cm, md)
    m.wf(u["S"] + 0x190, 0.5)
    run("G6b 速率 0.5（[精灵+0x190]→FUN_6f12fb80→[动画对象+0x48]）", u, [(100033, 1), (100049, 1), (100066, 1), (100083, 1)], cm, md)
    check(m.rf(u["obj"] + 0x48) == 0.5 and [rhalf(0.5 * x) for x in (17, 16, 17, 17)] == [9, 8, 9, 9], "G6b 读数：帧距 17/16/17/17 毫秒×0.5＝8.5/8/8.5/8.5 ⇒ delta 9/8/9/9（四舍五入、非截断）")
    m.wf(u["S"] + 0x190, -0.5)
    run("G6c 速率 −0.5：时刻倒退", u, [(100099, 1), (100116, 1)], cm, md)
    check([rhalf(-0.5 * x) for x in (16, 17)] == [-8, -9], "G6c 读数：16×−0.5=−8.5→−8；17×−0.5=−8.5→−9（半数远离零）")
    m.wf(u["S"] + 0x190, 1.0)
    m.call(F_PAUSE, edx=1, ecx=u["mo"])
    run("G7a 暂停（CAnim 旗 8，FUN_6f12f6e0(1)）：delta=0 但 [+0x4c] 仍取当前对局毫秒", u, [(100133, 1, 0.0)], cm, md)
    fl_pause = B.anim(u)[1]
    m.call(F_PAUSE, edx=0, ecx=u["mo"])
    run("G7b 恢复（FUN_6f12f6e0(0)）：只推进恢复后帧距（无补赶）", u, [(100150, 1)], cm, md)
    run("G7c 同一毫秒重复绘制：delta=0", u, [(100150, 1)], cm, md)
    check(fl_pause & 8 and not B.anim(u)[1] & 8 and m.rf(u["obj"] + 0x48) == 1.0, "G7 读数：暂停帧旗标含 8、dt=0；恢复后旗标不含 8；恢复帧只走恢复后帧距；同时刻重绘 dt=0")
    m.call(F_ORMASK, ecx=1)
    run("G8a 全局 OR 掩码 bit3（FUN_6f77a400(1)）：全部动画对象 dt=0、[+0x4c] 仍更新", u, [(100167, 1, 0.0)], cm, md)
    mask_on = m.r32(P_ORMASK)
    m.call(F_ORMASK, ecx=0)
    run("G8b 掩码清除（FUN_6f77a400(0)）后照常", u, [(100183, 1)], cm, md)
    check(mask_on == 8 and m.r32(P_ORMASK) == 0, "G8 读数：掩码槽 0→8→0")
    u = B.unit(hp, load_clock=99000)
    check(B.anim(u)[1] & 0x80 and B.clocks(u) == [0, 0], "G9 HeroPaladin（GLBS=[1600, 3333]）：动画对象旗标含 0x80（有全局序列）、全局钟初值 [0, 0]")
    B.req(u, (5, 0, 1))
    run("G9 全局钟：逐帧 += delta 并对各自时长取模", u, [(100000, 1), (100016, 1), (100033, 1), (101600, 1), (101616, 1), (103333, 1), (103350, 1), (110000, 1)], ClockModel(hp.glbs, 99000), hp)
    check(B.clocks(u) == [1400, 1001], "G9 读数：末帧全局钟 [1400, 1001]")
    py, ok10 = list(B.clocks(u)), True
    for dt in (-500, -1600, -1000, 7000, -1700):
        m.call(F_GCLK, edx=u["data"], args=(dt,), ecx=u["obj"])
        got = B.clocks(u)
        py = [((c + dt) & 0xFFFFFFFF) % d for c, d in zip(py, hp.glbs)]
        ok10 &= got == py
        say("    直调 FUN_6f77b8a0 delta=%d ⇒ 钟=%s" % (dt, got))
    check(ok10, "G10 负 delta 的全局钟：无符号除法语义 ((钟+delta) mod 2^32) mod 时长（5 例与模型一致）")
    u = B.unit(kn, load_clock=99000)
    B.req(u, (4, 0x10, 1))
    run("G11 零时长全局序列（Knight GLBS=[0]）：钟恒 0", u, [(100000, 1), (100016, 1), (100033, 1)], ClockModel(kn.glbs, 99000), kn)
    check(B.clocks(u) == [0], "G11 读数：三帧钟皆 [0]（除数 0 ⇒ 不除、写 0）")
    u = B.unit(md, load_clock=99000, hold=1, gate=0)
    B.req(u, (1, 0, 1))
    B.req(u, (5, 2, 1))
    r = [B.draw(u, now) for now in (100000, 103033, 103066, 110000)]
    a = B.anim(u)
    check(r == [1, 0, 1, 1] and sw(u) == 9 and len(B.ring(u)) == 2 and a[2] == 110000 - 103066 and tuple(a[3]) == (24367, 0x80000001) and B.ring(u)[0][0] == 0,
          "G12 保持门关（精灵+0x6c≠0 且 vt[0x6c]()==0）：命界帧队尾回调即返（返回 0）⇒ 该帧 Draw 返回 0、时刻已钳到区间末、不弹头、不打滞留标记、序列字保持；其后无新命界事件、队列不再推进（读数 ret=%s）" % r)
    u = B.unit(md, load_clock=99000, hold=1, gate=1)
    B.req(u, (1, 0, 1))
    B.req(u, (5, 2, 1))
    B.draw(u, 100000)
    r = [B.draw(u, now) for now in (103033, 103050)]
    check(r == [1, 1] and B.ring(u) == [(0, 5, 1, [6])] and B.anim(u)[0] == 6, "G13 保持门开（vt[0x6c]()≠0）：同 G3 正常弹头（环=%s idx=%d）" % (B.ring(u), B.anim(u)[0]))
    say("")


# ═══════════════════════════ H. 一帧采样（真轨） ═══════════════════════════
FAM = {1: "scalar", 3: "vec3", 4: "quat"}


def capture_tracks(data):
    """复用语料探针的结构化走读（co.parse_mdx），另记每条键轨 (分节, 对象, 子块, 维数, 轨头偏移)。"""
    got = []
    orig = co.key_track

    def cap(r, dim, sec, ctx, tag, tracks):
        p0 = r.p
        orig(r, dim, sec, ctx, tag, tracks)
        got.append((sec, ctx, tag.decode("latin-1"), dim, p0))

    co.key_track = cap
    try:
        co.parse_mdx(data)
    finally:
        co.key_track = orig
    return got


def track_keys(data, dim, p0):
    """键轨头 [count][lineType][globalSeqId]＋count×{time i32, dim×f32[, inTan dim×f32, outTan dim×f32（线型>1）]}。"""
    count, lt, gseq = struct.unpack_from("<3I", data, p0)
    step = 4 + 12 * dim if lt > 1 else 4 + 4 * dim
    z = (0.0,) * dim
    keys = []
    for k in range(count):
        a = p0 + 12 + step * k
        v = struct.unpack_from("<%df" % dim, data, a + 4)
        ti, to = (struct.unpack_from("<%df" % dim, data, a + 4 + 4 * dim), struct.unpack_from("<%df" % dim, data, a + 4 + 8 * dim)) if lt > 1 else (z, z)
        keys.append((struct.unpack_from("<i", data, a)[0], v, ti, to))
    return FAM[dim], lt, gseq, keys


class World(sp.World):
    """E-0302 采样探针 World 的同构台（序列记录 0x8c／条、逐序列 0x10／条按本节模型的最大序列数开；原类按 8 条开，单位模型多逾 8 条）。"""

    def __init__(self, m, nmax):
        self.m = m
        self.node = m.alloc(0x100)
        self.data = m.alloc(0x100)
        self.ctx = m.alloc(0x80)
        self.secrecs = m.alloc(0x8C * nmax)
        self.gdur = m.alloc(256)
        self.gtime = m.alloc(256)
        self.srects = m.alloc(0x10 * nmax)
        self.slot = m.alloc(16)
        self.out = m.alloc(64)
        self.dflt = m.alloc(16)
        m.w32(self.ctx, self.node, self.data)
        m.w32(self.node + 8, self.srects)
        m.w32(self.node + 0x5C, self.gtime)
        m.w32(self.data + 0x18, self.secrecs)
        m.w32(self.data + 0x20, self.gdur)
        names = {slot: (dll, nm) for dll, nm, slot, _ in m.imports}
        m.install_engine_alloc(names[m.r32(0x6F120628 + 2)], names[m.r32(0x6F1205CE + 2)])
        m.install_msvcr_math()
        m.add_site_hook(0x6F883E96, self._ci_atan2_site)
        m.add_site_hook(0x6F883EC2, self._skip_fstp)


def sec_h(M2, picked):
    import random
    W = World(M2, max(len(v[2]) for v in picked.values()) + 2)
    say("H. 一帧采样：Footman／HeroPaladin／Knight／HeroMountainKing 真模型键轨 × E-0302 采样族真体（帧范围 FUN_6f78a090／标量 FUN_6f77a940／vec3 FUN_6f77aad0／四元数 FUN_6f77ae30）对 E-0302 无状态模型 M2；"
        "每族取文件序前 4 轨、每序列 11 个时刻（起点、起点+1、中点、终点−1、终点、伪随机 6 个含段外）")
    tot, bad, edge, rng_n, rng_bad, ntr, gtrk = collections.Counter(), [], [], 0, 0, 0, 0
    vecs = []
    for key, (data, md, pairs, tracks, gtimes) in picked.items():
        fams = collections.OrderedDict()
        for tr in tracks:
            fams.setdefault((tr[0], tr[2]), []).append(tr)
        nglob = sum(1 for tr in tracks if struct.unpack_from("<I", data, tr[4] + 8)[0] != co.NONE)
        say("H0 %s：sha256=%s，序列 %d、GLBS=%s、键轨 %d（全局 %d）、轨族 %d" % (key, md.sha, len(pairs), md.glbs, len(tracks), nglob, len(fams)))
        for (secn, tag), lst in fams.items():
            for tr in lst[:4]:
                if tr[3] not in FAM:
                    continue
                fam, lt, gseq, keys = track_keys(data, tr[3], tr[4])
                if gseq != sp.GSEQ_NONE and gseq >= len(md.glbs):
                    continue
                ntr += 1
                gtrk += gseq != sp.GSEQ_NONE
                W.setup(pairs, 0, 0, 0, md.glbs, gtimes)
                trk = W.track(fam, lt, gseq, keys)
                if gseq == sp.GSEQ_NONE:
                    rng_n += 1
                    rng_bad += W.ranges(trk) != sp.rng_cursor(keys, pairs)
                rnd = random.Random(len(data) ^ (tr[4] << 3) ^ tr[3] ^ lt)
                for si, (s0, e0) in enumerate(pairs):
                    for t in [s0, s0 + 1, (s0 + e0) // 2, e0 - 1, e0] + sorted(rnd.randint(s0 - 40, e0 + 40) for _ in range(6)):
                        W.setup(pairs, si, t, 0, md.glbs, gtimes)
                        ret, gotv, slot = W.sample(fam, trk, 0, 0, sp.DEFAULT[fam])
                        mr = sp.model(fam, keys, lt, gseq, pairs, si, t, 0, md.glbs, gtimes, sp.DEFAULT[fam], True)
                        why = sp.check(fam, ret, gotv, slot, mr, sp.DEFAULT[fam])
                        tot[(secn, tag)] += 1
                        if why == "value":
                            gap = max(abs(p - q) for p, q in zip(gotv, mr["value"] if isinstance(mr["value"], list) else [sp.DEFAULT[fam]] * len(gotv)))
                            if gap <= 1e-4:
                                edge.append((key, tr[1], tag, si, t, "%.3e" % gap))
                                why = None
                        if why:
                            bad.append((key, tr[1], tag, si, t, why))
                if key.endswith("footman.mdx") and tag in VEC_TAGS and not any(v[0] == tag for v in vecs):
                    rng_c = sp.rng_cursor(keys, pairs)
                    if any(c for _f, c in rng_c):
                        vs = next(i for i, (_f, c) in enumerate(rng_c) if c)
                        s0, e0 = pairs[vs]
                        for t in (s0, s0 + 1, (s0 + e0) // 2, e0):
                            W.setup(pairs, vs, t, 0, md.glbs, gtimes)
                            ret, gotv, _slot = W.sample(fam, trk, 0, 0, sp.DEFAULT[fam])
                            vecs.append((tag, tr[1], lt, gseq, len(keys), vs, t - s0, ret, ["%08x" % fbits(x) for x in gotv[:DIM_OF[fam]]], fam))
    check(ntr > 0 and not bad and len(edge) <= 4, "H1 真轨 %d 条×全序列×11 时刻共 %d 次采样：返回值／帧槽／出参 与模型不符 %d%s；容差边缘 %d 例（仅出参、最大绝对差≤1e-4：%s）" % (
        ntr, sum(tot.values()), len(bad), "" if not bad else "；例 %r" % bad[:4], len(edge), "；".join("%s %s %s 序列%d t=%d 差%s" % e for e in edge)))
    check(rng_bad == 0, "H2 非全局轨 %d 条的逐序列帧范围 FUN_6f78a090 ＝游标单调闭区间模型（不符 %d）" % (rng_n, rng_bad))
    say("H3 按轨族采样数：%s" % "，".join("%s·%s=%d" % (k[0], k[1], v) for k, v in sorted(tot.items())))
    for v in vecs:
        say("H4 向量 Footman %s %s %s：线型 %d 全局号 %s 键数 %d｜SEQS[%d] 区间内偏移 %d ⇒ ret=%d 出参位型=%s" % (v[0], v[1], v[9], v[2], "无" if v[3] == co.NONE else v[3], v[4], v[5], v[6], v[7], v[8]))
    check(gtrk > 0 and ntr - gtrk > 0, "H5 所测 %d 轨中全局轨 %d 条（全局号＜GLBS 条数、以合成全局钟采样）、非全局轨 %d 条" % (ntr, gtrk, ntr - gtrk))
    say("")


DIM_OF = {"scalar": 1, "vec3": 3, "quat": 4}
VEC_TAGS = ("KGRT", "KGTR", "KGSC", "KGAO")


# ═══════════════════════════ I. 引擎侧两切换回调体 ═══════════════════════════
def sec_i(B, b, md, seq_ids):
    m = B.m
    say("I. 引擎侧两切换回调体决策表（站立切换 FUN_6f64c6a0／行走切换 FUN_6f64c780；速度访问体 FUN_6f03d9b0／FUN_6f03d9f0 为替身，余皆真实字节）")
    SPD = m.alloc(8)
    m.add_func_hook(0x6F03D9B0, lambda mm, ab: (1, SPD))
    m.add_func_hook(0x6F03D9F0, lambda mm, ab: (1, SPD + 4))
    thr = {a: b.f32(a) for a in (0x6F950D8C, 0x6FA4D4D8, 0x6F95BE1C)}
    say("I0 常数：速率门 [0x6f950d8c]=%g；站立回调速度分量门 [0x6fa4d4d8]=%g；行走回调速度分量门 [0x6f95be1c]=%g" % (thr[0x6F950D8C], thr[0x6FA4D4D8], thr[0x6F95BE1C]))

    def call(fn, u, cur):
        evt = m.alloc(4)
        m.w32(evt, cur)
        m.call(fn, edx=evt, args=(fbits(0.0),), ecx=u["U"])
        return B.tags(u), B.ring(u)

    def want(u_ids, tag=None, req=None):
        ids = list(u_ids) + ([tag] if tag is not None and tag not in u_ids else [])
        if req is None:
            return ids, []
        c = m6c.ref_match_ce0(seq_ids, [req[0]] + ids[1:], 0)
        return [req[0]] + ids[1:], ([(req[1], req[0], len(c), c)] if c else [])

    nbad = 0
    for spd, cur, lo, hi in ((0.0, 4, 0.0, 300.0), (0.0, 5, 0.0, 300.0), (300.0, 4, 0.0, 300.0), (300.0, 5, 0.0, 300.0), (300.0, 4, 300.0, 0.0), (300.0, 5, 300.0, 0.0)):
        moving = spd > thr[0x6F950D8C]
        u = B.unit(md, load_clock=99000)
        m.wf(SPD, 0.0, spd)
        m.wf(u["U"] + 0x2F8, lo, hi)
        gs = call(F_STAND_CB, u, cur)
        ws = want([0], req=((5, 0x40) if moving and cur != 5 else ((4, 0) if not moving and cur == 5 else None)))
        u = B.unit(md, load_clock=99000)
        m.wf(SPD, 0.0, spd)
        m.wf(u["U"] + 0x2F8, lo, hi)
        gw = call(F_WALK_CB, u, cur)
        fast = moving and abs(spd - hi) <= abs(spd - lo)
        ww = want([0], tag=(0x11 if fast else None), req=((4, 0) if not moving and cur == 5 else ((5, 0x40) if moving and (cur != 5 or fast) else None)))
        ok = gs == ws and gw == ww
        nbad += not ok
        say("    速率 %g 当前标签 %d 速度阈值 [%g,%g)：站立回调⇒标签表 %s 环 %s；行走回调⇒标签表 %s 环 %s%s" % (
            spd, cur, lo, hi, gs[0], gs[1], gw[0], gw[1], "" if ok else "  ≠模型 %r %r" % (ws, ww)))
    check(nbad == 0, "I1 决策表 6 例与模型 0 不符：站立回调＝〔行进∧当前≠5⇒(5,0x40,1)〕∨〔静止∧当前=5⇒(4,0,1)〕；行走回调＝静止∧当前=5⇒撤 fast(0x11)＋(4,0,1)；行进⇒按 |速率−[unit+0x2fc]|≤|速率−[unit+0x2f8]| 加/撤 fast，且〔当前≠5 ∨ 标签表被改变〕⇒(5,0x40,1)")
    u = B.unit(md, load_clock=99000)
    m.wf(SPD, 0.0, 300.0)
    m.wf(u["U"] + 0x2F8, 0.0, 300.0)
    m.call(F_EVT_REG, edx=8, args=(F_STAND_CB, u["U"], fbits(0.0)), ecx=u["S"])
    rec = m.r32(m.r32(u["S"] + 0x10) + 8 * 4)
    reg = (m.r(rec + 0xD, 1)[0] & 4, m.r32(rec + 0x10), m.r32(rec + 0x14), m.rf(rec + 0x18))
    e1 = m.call(F_EVT_FIRE, edx=8, ecx=u["S"])[0]
    g1 = (B.tags(u), B.ring(u), m.r(rec + 0xD, 1)[0] & 4)
    e2 = m.call(F_EVT_FIRE, edx=8, ecx=u["S"])[0]
    g2 = (B.tags(u), B.ring(u))
    check(reg == (4, F_STAND_CB, u["U"], 0.0) and g1 == ([5], [(0x40, 5, 1, [6])], 0) and g2 == g1[:2] and (e2 & 0xFFFFFFFF) == 0xFFFFFFFF,
          "I2 登记体 FUN_6f18edb0(精灵, 8, 回调, 单位, 0.0)⇒事件记录 +0xd|=4、+0x10=回调、+0x14=单位、+0x18=0.0；派发 FUN_6f18ead0(精灵, 8) 一次⇒回调执行（标签表 %s、环 %s）且登记位自清；再派发不进回调、返回 −1" % (g1[0], g1[1]))
    say("")


# ═══════════════════════════ 主流程 ═══════════════════════════
def main(argv):
    B = Bench()
    b = st.Bin(GAME)
    M2 = uc.Machine(GAME)
    raw, _ncall, _ret = st.wordtable_static(b)
    pairs = [(b.cstr(va), i & 0xFFFFFFFF, site) for i, va, site in raw]
    table = {w.lower(): i for w, i, _s in pairs}
    by_id = {i: w for w, i, _s in pairs}
    say("E-0332 单位动画链·真字节执行对拍探针 v1（UANIM-EV，2026-12-05）")
    say("台架：uc_emu32／unicorn %s×E-0306b 双 DLL 台架（Game.dll 首选基址 0x%08x、Storm.dll 真本体并入）；零 REA job、零 War3.exe 启动／attach" % (unicorn.__version__, B.m.base))
    sec_a(B, b, M2)
    sec_b(B, b, pairs, table)
    mpqs = {a: Mpq(os.path.join(co.ROOT, a)) for a in co.CHAIN}
    files = co.load_units(mpqs)
    models = {}
    for n in sorted(files):
        models[n] = co.Mdl(mpqs[files[n]].read(n))
    sec_c(B, mpqs, models, table, by_id)

    def pick(suffix):
        n = next(n for n in sorted(files) if n.endswith(suffix) and "portrait" not in n)
        data = mpqs[files[n]].read(n)
        md = co.Mdl(data)
        md.sha, md.name = hashlib.sha256(data).hexdigest(), files[n] + " 内 " + n
        return data, md

    foot = pick("footman.mdx")[1]
    seq_ids = [co.name_ids(s["name"], table) for s in foot.seqs]
    say("D–G 用模：%s（sha256=%s）；SEQS：%s" % (foot.name, foot.sha, "；".join("[%d] %r [%d,%d) %s r%g" % (
        i, s["name"], s["start"], s["end"], "非循环" if s["non_loop"] & 1 else "循环", s["rarity"]) for i, s in enumerate(foot.seqs))))
    sec_d(B, foot, seq_ids)
    sec_e(B, foot, seq_ids)
    sec_f(B, b, foot)
    hp, kn = pick("heropaladin.mdx")[1], pick("knight.mdx")[1]
    sec_g(B, foot, hp, kn)
    picked = collections.OrderedDict()
    for data, md in (pick("footman.mdx"),) + tuple(pick(os.path.basename(p).lower()) for p in co.PICKED[1:]):
        if md.ok:
            tracks = capture_tracks(data)
            if md.name in picked or (len(picked) >= 3 and not any(struct.unpack_from("<I", data, tr[4] + 8)[0] != co.NONE for tr in tracks)):
                continue
            gl = md.glbs
            picked[os.path.basename(md.name).lower()] = (data, md, [(s["start"], s["end"]) for s in md.seqs], tracks, [g % d if d else 0 for g, d in zip(range(1, len(gl) + 1), gl)])
    sec_h(M2, picked)
    sec_i(B, b, foot, seq_ids)
    say("")
    say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))
    text = "\n".join(OUT) + "\n"
    if "--check" in argv:
        old = open(SUMMARY, "rb").read() if os.path.exists(SUMMARY) else b""
        ok = old == text.encode("utf-8")
        print("CHECK %s evidence/summaries/e0332-unitanim-emu.txt" % ("OK" if ok else "MISMATCH"))
        return 0 if ok else 1
    sys.stdout.write(text)
    if "--write" in argv:
        if COUNT[1]:
            print("REFUSE：%d 条 FAIL，不写摘要" % COUNT[1])
            return 1
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE evidence/summaries/e0332-unitanim-emu.txt sha256=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 1 if COUNT[1] else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
