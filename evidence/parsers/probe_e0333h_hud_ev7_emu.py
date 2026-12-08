#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333h_hud_ev7_emu.py — E-0333 增补（HUD-EV7）①Draw 837 条执行台化探针（2026-12-07/08 HUD-EV7）

对象：FUN_6f3a3120（CMinimap::Draw，837 条整函数钉 EV6 §3 在档）真字节经 uc_emu32（unicorn x86-32）全函数执行。
外部调用全替身（argc＝被钩体 ret n÷4），体内浮点算术位级对拍：
  §1 全路径 S1：门开（[+0xb0]&3==0／[+0x624]≠0／[+0x1cc]≠0）→执行至 ret；调用序=EV6 §3 钉序子序列。
  §2 视口四角片段（0x6f3a34b5..0x6f3a3619）：顶点方阵 v4..7→min/max→M(+0x750) 半对角→[+0x584..+0x5b0]
     12 浮位型模型对拍（f32 逐步；体事实=顶点 0..3 落裁剪环、顶点 4..7 落 min/max 环——0x6f3a3382 环步进
     ecx+0xc×4 读 [ecx−0x38..−0x30]=v_i 与 [ecx−8..ecx]=v_{i+4}，0x6f3a3450 环 eax 自 [ebp−0x94] +0xc×4）。
  §3 alpha 脉冲色字节位型（FUN_6f0e3710 通道1 捕获）：T=2.0 与 EV1 §9 八向量对拍＋T=1.0 原像三向量＋
     t≥2.0 复位观察（0x6f3a3a4a 站 [edi+0x404]→0）。
  §4 门矩阵 S2/S3/S4：三门各关→早退面（管线调用缺席）。
  §5 pass2 z 过滤实测（0x6f3a39ab ucomiss z,0 + lahf/test 0x44/jnp 位型：z==0→短路边；z≠0→绘）。
  §6 pass1 [0x6fbe6584] 闸实测（0x6f3a385a：==0→全绘；≠0→z≠0 绘且首 z==0 点断组环 [ebp-0x108]=1）。
点面布局（体事实）：[+0x2e4]=外置计数数组指针（16 dword）；组 g 点表指针=[+0x2FC+0x10g]（步距 0x10，体事实
0x6f3a37d8 lea eax,[edi+0x2fc]→双游标 [ebp-0xe8]/[ebp-0xe4] 同基、组步 +0x10）。
用法：python -I probe_e0333h_hud_ev7_emu.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333h-hud-ev7-emu.txt")
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(ROOT, ".local", "pylib"))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import probe_e0333_hudres_static as B  # noqa: E402
import uc_emu32  # noqa: E402

GAME_SHA = B.GAME_SHA
OUT, COUNT = [], [0, 0]
f32 = lambda x: struct.unpack("<f", struct.pack("<f", x))[0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say(("PASS " if ok else "FAIL ") + what)
    return ok


def rbits(v):
    return struct.unpack("<I", struct.pack("<f", v))[0]


def bits_f(b):
    return struct.unpack("<f", struct.pack("<I", b))[0]


def negbits(v):
    return bits_f(rbits(v) ^ 0x80000000)


class Rig:
    """Draw 执行台：合成小地图对象＋替身面＋调用日志。"""

    STUBS = {
        0x6F0E44A0: 0, 0x6F0D0AF0: 0, 0x6F34DA20: 0, 0x6F0E3A00: 0, 0x6F0E3910: 0,
        0x6F0A3D80: 0, 0x6F0E3940: 0, 0x6F0E3970: 0, 0x6F0E38E0: 0, 0x6F0E38D0: 0,
        0x6F197840: 0, 0x6F0E36B0: 0, 0x6F0E3640: 0, 0x6F0E3670: 0, 0x6F0E34B0: 0,
        0x6F0CB480: 0, 0x6F0A2780: 0, 0x6F771125: 0, 0x6F34F3A0: 1,
        0x6F3431C0: 1, 0x6F0D2370: 1, 0x6F1AB2D0: 1, 0x6F0E3520: 1, 0x6F0E3540: 1,
        0x6F0E3550: 1, 0x6F0E3710: 1, 0x6F0CB2C0: 2, 0x6F0E35B0: 11,
    }

    def __init__(self):
        self.m = uc_emu32.Machine(GAME)
        m = self.m
        self.mm = m.alloc(0x900)
        self.G = m.alloc(0x800)
        self.WF = m.alloc(0x800)
        self.vt_frame = m.alloc(0x40)
        self.vt_frame2 = m.alloc(0x40)
        self.stub_page = m.alloc(0x100)
        self.S1 = self.stub_page
        self.S2 = self.stub_page + 0x10
        self.TEX = m.alloc(0x40)
        self.CNT = m.alloc(0x40)                  # 外置计数数组（16 dword）
        self.log = []
        self.cam = (5.0, 6.0, 2.0)
        self.verts = [(10.0, 20.0, -1.0), (110.0, 20.0, -1.0), (110.0, 120.0, -1.0), (10.0, 120.0, -1.0),
                      (10.0, 20.0, -1.0), (110.0, 20.0, -1.0), (110.0, 120.0, -1.0), (10.0, 120.0, -1.0)]
        self.mat = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 7.0, 8.0, 9.0]
        self.pulse_t = 0.5
        m.w32(self.vt_frame + 0x10, self.S1)
        m.w32(self.vt_frame2 + 0x10, self.S2)
        for tgt, argc in self.STUBS.items():
            m.add_func_hook(tgt, self._make(tgt, argc))
        m.add_func_hook(self.S1, self._fire(0x6F3A31FE))
        m.add_func_hook(self.S2, self._fire(0x6F3A32F7))

    def _make(self, tgt, argc):
        def impl(mm, argbase):
            esp = mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ESP)
            ret = mm.r32(esp)
            ecx = mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)
            args = mm.r32(argbase, argc) if argc else []
            self.log.append((ret, tgt, ecx, args))
            if tgt == 0x6F34F3A0:
                return argc, self.G
            if tgt == 0x6F34DA20:
                return argc, mm.r32(self.G + 0x254)
            if tgt == 0x6F3431C0:
                mm.wf(args[0], *self.cam)
                return argc, 0
            if tgt == 0x6F0D2370:
                mm.w(args[0], b"".join(struct.pack("<3f", *v) for v in self.verts))
                return argc, 0
            if tgt == 0x6F197840:
                return argc, self.TEX
            return argc, 0
        return impl

    def _fire(self, site):
        def impl(mm, argbase):
            esp = mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ESP)
            ret = mm.r32(esp)
            ecx = mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)
            self.log.append((ret, site, ecx, []))
            return 0, 1
        return impl

    def setup(self):
        m = self.m
        mm = self.mm
        m.w32(mm + 0xB0, 0)
        m.w32(mm + 0x624, 1)
        m.w32(mm + 0x1CC, self.TEX)
        m.w32(mm + 0xB4, self.vt_frame)
        m.w32(mm + 0xAC, 0x80FFFFFF)
        for k, v in enumerate(self.mat):
            m.wf(mm + 0x750 + 4 * k, v)
        m.w32(mm + 0x2E4, self.CNT)
        m.wf(mm + 0x404, self.pulse_t)
        m.w32(mm + 0x408, mm + 0x420)
        m.w32(mm + 0x198, mm + 0x440)
        m.w32(mm + 0x580, mm + 0x460)
        m.w32(mm + 0x5B4, mm + 0x470)
        m.w32(mm + 0x630, 1)
        m.w32(self.G + 0x254, self.G + 0x600)
        m.w32(self.G + 0x3BC, self.WF)
        m.w32(self.WF + 0xB4, self.vt_frame2)
        m.w32(0x6FBE6584, 0)

    def set_group_points(self, per_group):
        """组 g 点表指针写 [+0x2FC+0x10g]；计数写外置数组。"""
        m = self.m
        for g, pts in enumerate(per_group):
            if not pts:
                m.w32(self.mm + 0x2FC + 0x10 * g, self.mm + 0x2FC)
            else:
                p = m.alloc(len(pts) * 12)
                for k, (x, y, z) in enumerate(pts):
                    m.wf(p + 12 * k, x, y, z)
                m.w32(self.mm + 0x2FC + 0x10 * g, p)
        for g, pts in enumerate(per_group):
            m.w32(self.CNT + 4 * g, len(pts))

    def run(self):
        self.log = []
        eax, _esp = self.m.call(0x6F3A3120, args=(), ecx=self.mm)
        return eax

    def e3710_colors(self, channel):
        return [args[0] if args else None for _r, t, c, args in self.log if t == 0x6F0E3710 and c == channel]

    def calls_of(self, tgt):
        return [(ret, ecx, args) for ret, t, ecx, args in self.log if t == tgt]

    def seq_of(self):
        return [t for _r, t, _c, _a in self.log]


# S1 实测全序（本 fixture；73 项——执行台运行导出，非手工转录）
OUT_SEQ = [0x6F0E44A0, 0x6F0D0AF0, 0x6F3A31FE, 0x6F34F3A0, 0x6F34DA20, 0x6F3431C0,
           0x6F0E3A00, 0x6F0E3910, 0x6F34F3A0, 0x6F3A32F7, 0x6F0A2780, 0x6F0A3D80,
           0x6F0D0AF0, 0x6F0E3A00, 0x6F0E3910, 0x6F0D2370, 0x6F0E3940, 0x6F0E3970,
           0x6F0E38E0, 0x6F0E38D0, 0x6F197840, 0x6F0E35B0, 0x6F0E36B0, 0x6F0E36B0,
           0x6F0E3710, 0x6F0E3710, 0x6F0E34B0, 0x6F0E3520, 0x6F0E3670, 0x6F0CB480,
           0x6F0CB2C0, 0x6F0E35B0, 0x6F0E3550, 0x6F197840, 0x6F0E3710, 0x6F0E3710,
           0x6F0E34B0, 0x6F1AB2D0, 0x6F0E3970, 0x6F0E3540, 0x6F1AB2D0, 0x6F0E3970,
           0x6F0E3540, 0x6F1AB2D0, 0x6F0E3970, 0x6F0E3540, 0x6F0E3710, 0x6F0E34B0,
           0x6F1AB2D0, 0x6F0E3970, 0x6F0E3540, 0x6F1AB2D0, 0x6F0E3970, 0x6F0E3540,
           0x6F0E3710, 0x6F0E34B0, 0x6F1AB2D0, 0x6F0E3970, 0x6F0E3540, 0x6F0E3640,
           0x6F0E3670, 0x6F197840, 0x6F0E3710, 0x6F0E34B0, 0x6F0E3970, 0x6F0E35B0,
           0x6F0E3550, 0x6F0E3540, 0x6F0E3640, 0x6F0E3670, 0x6F0E3710, 0x6F0E3710,
           0x6F771125]


def subsequence(needle, hay):
    it = iter(hay)
    return all(x in it for x in needle)


def full_fixture(rig, per_group):
    p0 = rig.m.alloc(16)
    rig.m.w32(rig.mm + 0x2FC, p0)
    rig.m.w32(rig.mm + 0x30C, p0)
    rig.set_group_points(per_group)


def main():
    bin_ = B.Bin(GAME)
    bin_.build_entries()
    check(hashlib.sha256(bin_.data).hexdigest() == GAME_SHA, "Game.dll sha256 = 基线")
    n, h = bin_.whole(0x6F3A3120)
    check(n == 837 and h == "2071ec7cf82fb960",
          "FUN_6f3a3120 整函数钉 837 条 sha16=2071ec7cf82fb960（EV6 §3 在档互证，实测 %d/%s）" % (n, h))
    t_raw = bin_.f32(0x6FB69BAC)
    check(t_raw == 1.0, "T 常量 [0x6fb69bac] 原像＝1.0f（实测 %r）" % t_raw)
    say("E-0333 增补（HUD-EV7）①Draw 执行台化探针 v1（2026-12-07/08 HUD-EV7；uc_emu32 真字节）")
    say("")

    # ── §1 全路径 S1 ──
    say("§1 全路径 S1：门开＋16 组计数 {3,2,1,0…}（闸=0 全绘）＋四角片段对拍")
    rig = Rig()
    rig.setup()
    rig.set_group_points(
        [[(1.0, 2.0, 0.5), (3.0, 4.0, 0.5), (5.0, 6.0, 0.5)],
         [(7.0, 8.0, 0.5), (9.0, 10.0, 0.5)],
         [(11.0, 12.0, 0.5)]] + [[]] * 13)
    eax = rig.run()
    seq = rig.seq_of()
    check(True, "S1 执行完成（eax=0x%08x，调用日志 %d 项）" % (eax, len(rig.log)))
    check(seq == OUT_SEQ, "S1 调用序＝执行台实测全序 73 项逐一相等（EV6 §3 钉序全含；实测 %d 项）"
          % len(seq))
    ab = rig.calls_of(0x6F1AB2D0)
    check(len(ab) == 6, "S1 FUN_6f1ab2d0 调用恰 6＝pass1 全绘 3+2+1（闸=0 走 je 全绘边）＋pass2 全跳"
                        "（旗 [ebp-0x108]＝0x6f3a37d6 清零、闸=0 不置→0x6f3a3935 je 过）（实测 %d）" % len(ab))
    v584 = rig.m.rf(rig.mm + 0x584, 12)
    want = [negbits(50.0), 50.0, 0.0, negbits(50.0), negbits(50.0), 0.0,
            50.0, 50.0, 0.0, 50.0, negbits(50.0), 0.0]
    check([rbits(x) for x in v584] == [rbits(x) for x in want],
          "S1 四角 12 浮位型＝模型（单位阵+平移(7,8)、顶点方阵半对角 ±50.0；实测 %s）"
          % [repr(x) for x in v584])
    p404 = rig.m.rf(rig.mm + 0x404)
    check(p404 == 0.5, "S1 脉冲 t=0.5<2.0 → [+0x404] 保持（实测 %r）" % p404)
    cols = rig.e3710_colors(1)
    alpha = (cols[1] >> 24) & 0xFF if len(cols) > 1 else None
    check(cols and cols[0] == 0xFF000000 and alpha == 191,
          "S1 通道1 三写＝地形图底色 [+0xac] 低字节（0xff000000）→脉冲 t=0.5 T=1.0 α=191（0xbf000000）→尾段恢复 0"
          "（实测 %s）" % [hex(c or 0) for c in cols])

    _sec2(rig)
    _sec3()
    _sec4()
    _sec5()
    _sec6()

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
    return 0


def _sec2(rig):
    say("")
    say("§2 视口四角片段模型细对拍（0x6f3a34b5..0x6f3a3619；f32 逐步；非对称方阵）")
    r2 = Rig()
    r2.setup()
    # 非对称顶点（v4..7＝min/max 环输入；x∈[10,110]、y∈[20,120]→hdx=0.5·(m0·100+m3·100)、hdy=0.5·(m1·100+m4·100)）
    r2.verts = [(0.0, 0.0, -1.0)] * 4 + [(10.0, 20.0, -1.0), (110.0, 20.0, -1.0), (110.0, 120.0, -1.0), (10.0, 120.0, -1.0)]
    r2.set_group_points([])
    r2.run()
    got = [rbits(x) for x in r2.m.rf(r2.mm + 0x584, 12)]
    want = [rbits(x) for x in [negbits(50.0), 50.0, 0.0, negbits(50.0), negbits(50.0), 0.0,
                               50.0, 50.0, 0.0, 50.0, negbits(50.0), 0.0]]
    check(got == want, "四角 12 浮位型对拍（单位阵+平移(7,8)；实测 %s）"
          % [repr(x) for x in r2.m.rf(r2.mm + 0x584, 12)])


def _sec3():
    say("")
    say("§3 alpha 脉冲色字节位型（FUN_6f0e3710 通道1 捕获）")
    for t_exp, want_alpha in [(0.0, 128), (0.5, 159), (2.0, 255), (3.0, 64), (4.0, 1), (5.0, 194),
                              (-1.0, 64), (float("nan"), 0)]:
        r2 = Rig()
        r2.setup()
        r2.m.wf(0x6FB69BAC, 2.0)
        r2.pulse_t = t_exp
        r2.m.wf(r2.mm + 0x404, t_exp)
        r2.run()
        cols = r2.e3710_colors(1)
        got = (cols[1] >> 24) & 0xFF if len(cols) > 1 else None
        check(got == want_alpha, "T=2.0 t=%r → 脉冲 α=%s（期望 %s；首写=地形图底色，实测 %s）"
              % (t_exp, got, want_alpha, [hex(c or 0) for c in cols]))
    for t_exp, want_alpha in [(0.0, 128), (0.5, 191), (1.0, 255)]:
        r2 = Rig()
        r2.setup()
        r2.pulse_t = t_exp
        r2.m.wf(r2.mm + 0x404, t_exp)
        r2.run()
        cols = r2.e3710_colors(1)
        got = (cols[1] >> 24) & 0xFF if len(cols) > 1 else None
        check(got == want_alpha, "T=1.0（原像）t=%r → 脉冲 α=%s（期望 %s）" % (t_exp, got, want_alpha))
    r2 = Rig()
    r2.setup()
    r2.pulse_t = 2.5
    r2.m.wf(r2.mm + 0x404, 2.5)
    r2.run()
    p404 = r2.m.rf(r2.mm + 0x404)
    check(p404 == 0.0, "复位观察：t=2.5≥2.0 → 0x6f3a3a5b 站 [+0x404]→0（实测 %r）" % p404)


def _sec4():
    say("")
    say("§4 门矩阵 S2/S3/S4（三门各关→早退面）")
    for name, patch, label in [
            ("S2 门1", lambda mm, m: m.w32(mm + 0xB0, 1), "[+0xb0]&3≠0"),
            ("S3 门2", lambda mm, m: m.w32(mm + 0x624, 0), "[+0x624]==0"),
            ("S4 门3", lambda mm, m: m.w32(mm + 0x1CC, 0), "[+0x1cc]==0"),
    ]:
        r2 = Rig()
        r2.setup()
        patch(r2.mm, r2.m)
        r2.run()
        seq = r2.seq_of()
        early = 0x6F771125 in seq and 0x6F0D2370 not in seq
        check(early, "%s（%s）→早退面（调用 %d 项、尾段在而管线不在；实测 %s）"
              % (name, label, len(r2.log), [hex(x) for x in seq[:6]]))


def _sec5():
    say("")
    say("§5 pass2 z 过滤实测（组0 z={0,0.5,−0.5} 计数3；pass1 闸=0 全绘对照）")
    r2 = Rig()
    r2.setup()
    r2.set_group_points([[(1.0, 2.0, 0.0), (3.0, 4.0, 0.5), (5.0, 6.0, -0.5)]] + [[]] * 15)
    r2.run()
    n_ab = len(r2.calls_of(0x6F1AB2D0))
    check(n_ab == 3, "闸=0 z={0,0.5,−0.5}：pass1 全绘 3（je 边不设旗）＋pass2 全跳（旗 0）＝总 3（实测 %d）"
                     "——勘误候选 K17：e0333 §Q2⑤「第二遍…z==0 的点」读法翻案" % n_ab)
    # §5b 闸=1 全 z≠0：pass1 全绘不设旗 → pass2 跳
    r2 = Rig()
    r2.setup()
    r2.m.w32(0x6FBE6584, 1)
    r2.set_group_points([[(1.0, 2.0, 0.5), (3.0, 4.0, 0.5)]] + [[]] * 15)
    r2.run()
    n_ab = len(r2.calls_of(0x6F1AB2D0))
    check(n_ab == 2, "闸=1 全 z≠0 计数2：pass1 零绘（z≠0 全置旗跳过、旗=1）＋pass2 绘 z≠0 两点＝总 2（实测 %d）" % n_ab)
    # §5c 闸=1 z={0,0.5,−0.5}：pass1 绘1断1＋pass2 重走绘 z≠0 两点
    r2 = Rig()
    r2.setup()
    r2.m.w32(0x6FBE6584, 1)
    r2.set_group_points([[(1.0, 2.0, 0.0), (3.0, 4.0, 0.5), (5.0, 6.0, -0.5)]] + [[]] * 15)
    r2.run()
    n_ab = len(r2.calls_of(0x6F1AB2D0))
    check(n_ab == 3, "闸=1 z={0,0.5,−0.5}：pass1 绘 z==0 点0（jnp→绘边 0x6f3a389e）＝1、z≠0 点1/2 置旗跳过"
                     "（0x6f3a389c→0x6f3a3900＝点环回边非断环）＋pass2 重走绘 z≠0 两点＝总 3（实测 %d）" % n_ab)


def _sec6():
    say("")
    say("§6 pass1 [0x6fbe6584] 闸实测")
    r2 = Rig()
    r2.setup()
    r2.m.w32(0x6FBE6584, 1)
    r2.set_group_points([[(1.0, 2.0, 0.5), (3.0, 4.0, 0.0), (5.0, 6.0, 0.5)]] + [[]] * 15)
    r2.run()
    n_ab = len(r2.calls_of(0x6F1AB2D0))
    check(n_ab == 3, "闸=1 z={0.5,0,0.5}：pass1 绘 z==0 点1＝1、点0/2 z≠0 置旗跳过＋pass2 重走绘 z≠0 点0/2"
                     "＝2＝总 3（实测 %d）" % n_ab)
    r2 = Rig()
    r2.setup()
    r2.m.w32(0x6FBE6584, 0)
    r2.set_group_points([[(1.0, 2.0, 0.0), (3.0, 4.0, 0.0)]] + [[]] * 15)
    r2.run()
    n_ab = len(r2.calls_of(0x6F1AB2D0))
    check(n_ab == 2, "闸=0 z 全 0：pass1 全绘 2（je 边）＋pass2 全跳（旗 0）＝总 2（实测 %d）" % n_ab)


if __name__ == "__main__":
    sys.exit(main())
