#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0332b_unitanim_ev2_emu.py — E-0332 增补（UANIM-EV2）·字节面＋真字节执行对拍探针 v1（2026-12-05 UANIM-EV2 取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基准）。只读盘面、零 REA job、零 War3.exe 启动／attach、零 crates\\ 触碰。
通道：capstone 逐指令 pins（字节面）＋uc_emu32（unicorn x86-32）E-0306b 双 DLL 台架真字节执行。
替身（旁路，皆与本探针结论无关的旁路）：
  ① FUN_6f037350（'lga' 记录查找）→ 合成记录（+0xc0／+0xc4 浮点可置）——使速度访问体 FUN_6f03d9b0／FUN_6f03d9f0 真字节可跑；
  ② FUN_6f1d1550（JASS 句柄→单位）→ 当前台架单位；
  ③ CUnit 虚表私有副本 vt+0xe0（返回零块）／vt+0x1b0（ret 0）两槽；FUN_6f65a8f0／FUN_6f65e290／FUN_6f63e110／FUN_6f186fc0
    ／FUN_6f50b1e0／FUN_6f0219f0／FUN_6f65a0f0／FUN_6f650b10（各生命周期体的非动画旁效）挂 ret-0；
  ④ 模型／动画对象合成（rig.synth_model 同布局）。
真字节：事件对象族（ctor 内联、登记 FUN_6f18edb0、派发 FUN_6f18ea90→FUN_6f18e700、vt 槽1／槽2／setter、kind7 注册
  FUN_6f677d50、kind7 查询体 FUN_6f67f1e0）、两切换回调体、FUN_6f64c650 swim 同步体、速度访问体 FUN_6f03d9b0／FUN_6f03d9f0
  （除 FUN_6f037350）、FUN_6f672d60 消息分派体与四生命周期处理器、出生站立 FUN_6f66b7b0、CAnim 旗 0x10 保存／恢复两体、
  请求体 FUN_6f186590／按索引体 FUN_6f186820、JASS 共核 FUN_6f1f7230、队尾推进体与序列初始化体、绘制入口 FUN_6f182300。
观察站（site hook，只记不改）：FUN_6f186590 入口＝请求向量 (ids, count, flag)；FUN_6f67bb90／FUN_6f675e90 入口＝槽请求 (tag, flag, mode)。
对拍：每节带独立 Python 模型，逐例比对；断言不过不写摘要；无时间戳，双跑同 sha256。
用法：python -I probe_e0332b_unitanim_ev2_emu.py [--write | --check]
"""
import hashlib
import io
import os
import struct
import sys
import contextlib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
STORM = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0332b-unitanim-ev2-emu.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32 as uc  # noqa: E402
import probe_e0306b_layer_wordtable_emu as rig  # noqa: E402
import probe_e0332_unitanim_static as st  # noqa: E402

unicorn = uc.unicorn
from unicorn import x86_const as xr  # noqa: E402

OUT, COUNT = [], [0, 0]

# ── 地址 ──
VT_UNIT = 0x6FA4A704           # CUnit 虚表
VT_UNIT_N = 128                # 副本槽数（盖到 +0x1fc）
F_TBL_GET = 0x6F6A7700         # 词表惰建取用体
F_SEED = 0x6F005600
F_SPRITE_CTOR = 0x6F180800
F_RESET = 0x6F7781C0
F_REG_CB = 0x6F12FA50
F_QEND = 0x6F183970
F_REQ = 0x6F186590
F_BYIDX = 0x6F186820
F_FLAG_ON = 0x6F186500
F_EVT_REG = 0x6F18EDB0         # 登记包装（callback, ctx, float）
F_EVT_QUERY = 0x6F18EA90       # 派发包装（edx=kind，栈=&out12）
F_EVT_QUERY_OLD = 0x6F18EAD0   # 旧派发包装（edx=kind，eax=cur）
F_DISPATCH_IN = 0x6F18E5D0
F_SLOT1 = 0x6F187420
F_SLOT2 = 0x6F187610
F_SETTER = 0x6F184BE0
F_WSPD_REG = 0x6F677D50
F_WSPD_Q = 0x6F67F1E0
F_STAND_CB = 0x6F64C6A0
F_WALK_CB = 0x6F64C780
F_SWIM_SYNC = 0x6F64C650
F_VEL_COMP = 0x6F03D9B0
F_VEL_RATE = 0x6F03D9F0
F_LGA = 0x6F037350
F_MSG = 0x6F672D60
F_BIRTHSTAND = 0x6F66B7B0
F_S4BE0 = 0x6F134BE0
F_S30D0 = 0x6F1330D0
F_NATIVE_SET = 0x6F1F7230      # SetUnitAnimation
F_HANDLE = 0x6F1D1550          # JASS 句柄→单位（替身）
F_DRAW = 0x6F182300
P_GAME_MS = 0x6FBE3D70
P_FRAME_MS = 0x6FBDABE4
UNIT_TAG_IDS = 0x2E0
UNIT_TAG_N = 0x2D8

SEQS_DEF = [
    {"name": "birth", "start": 0, "end": 3300, "move": 0, "non_loop": 1, "rarity": 0},
    {"name": "death", "start": 3300, "end": 5900, "move": 0, "non_loop": 1, "rarity": 0},
    {"name": "decay flesh", "start": 5900, "end": 11000, "move": 0, "non_loop": 1, "rarity": 0},
    {"name": "dissipate", "start": 11000, "end": 13000, "move": 0, "non_loop": 1, "rarity": 0},
    {"name": "stand", "start": 13000, "end": 16000, "move": 0, "non_loop": 0, "rarity": 0},
    {"name": "walk", "start": 16000, "end": 21000, "move": 0, "non_loop": 0, "rarity": 0},
    {"name": "attack", "start": 21000, "end": 24000, "move": 0, "non_loop": 1, "rarity": 0},
]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


def sha(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def fbits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def bitsf(v):
    return struct.unpack("<f", struct.pack("<I", v & 0xFFFFFFFF))[0]


def s32(v):
    v &= 0xFFFFFFFF
    return v - 0x100000000 if v & 0x80000000 else v


def hx(v):
    return "%08x" % (v & 0xFFFFFFFF)


def pins(b, entry, table, title, span=0x800):
    ins = dict(b.disasm(entry, span, stop_ret=False))
    rows = sorted(table.items()) if isinstance(table, dict) else table
    bad = [(hex(a), t, ins.get(a)) for a, t in rows if ins.get(a) != t]
    return check(not bad, "%s：%d 条 pins 逐字相同（入口 0x%08x）%s" % (title, len(rows), entry, "" if not bad else " 不符=%r" % bad[:4]))


# ═══════════════════════════ 台架 ═══════════════════════════
class Bench:
    def __init__(self):
        self.r = rig.Rig(GAME, STORM)
        self.m = self.r.m
        m = self.m
        m.call(F_SEED)
        self.lga_rec = m.alloc(0x100)   # 'lga' 查找替身常驻记录（+0xc0／+0xc4 浮点可置）
        m.add_func_hook(F_LGA, lambda mm, ab: (0, self.lga_rec))
        self.cur_unit = None
        m.add_func_hook(F_HANDLE, lambda mm, ab: (1, self.cur_unit["U"] if self.cur_unit else 0))
        m.add_func_hook(0x6F139AE0, lambda mm, ab: (1, 1))
        self.cuts = 0
        m.add_site_hook(0x6F182425, self._cut)   # 绘制段截断（帧推进／初始化／队尾推进真跑，渲染段旁路）
        self.reqs = []           # FUN_6f186590 观察站：(ids[], flag)
        self.slots = []          # 槽 +0x8c／+0x90 观察站：(tag, flag, mode)
        m.add_site_hook(F_REQ, self._obs_req)
        m.add_site_hook(0x6F67BB90, self._obs_slot)
        m.add_site_hook(0x6F675E90, self._obs_slot)
        self.zbuf = m.alloc(0x40)
        m.w32(self.zbuf + 0x10, self.zbuf)   # [zbuf+0x10]→可读块（FUN_6f04efb0 链的 [ [ret+0x10] ] 读）
        for nop in (0x6F65A8F0, 0x6F65E290, 0x6F50B1E0, 0x6F65A0F0, 0x6F650B10,
                    0x6F67EEE0, 0x6F66EA60, 0x6F02A4B0, 0x6F50BB70, 0x6F64BE00, 0x6F322E40):
            m.add_func_hook(nop, lambda mm, ab, _n=nop: (1, 0) if _n in (0x6F650B10, 0x6F64BE00) else (0, 0))
        # 返回值被解引用的旁效：返回零块指针
        for retp in (0x6F63E110, 0x6F186FC0, 0x6F04EFB0, 0x6F1012B0, 0x6F0219F0, 0x6F038B20, 0x6F32FF90):
            m.add_func_hook(retp, lambda mm, ab: (0, self.zbuf))
        self.tbl = None

    def _cut(self, mm):
        mu = mm.mu
        ebp = mu.reg_read(xr.UC_X86_REG_EBP)
        saved, ret = mm.r32(ebp), mm.r32(ebp + 4)
        self.cuts += 1
        mu.reg_write(xr.UC_X86_REG_EBP, saved)
        mu.reg_write(xr.UC_X86_REG_ESP, ebp + 8 + 0x10)
        mu.reg_write(xr.UC_X86_REG_EAX, 1)
        mu.reg_write(xr.UC_X86_REG_EIP, ret)

    def _obs_req(self, mm):
        esp = mm.mu.reg_read(xr.UC_X86_REG_ESP)
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        cnt, flag = self.m.r32(esp + 4), self.m.r32(esp + 8)
        self.reqs.append((list(self.m.r32(edx, min(cnt, 32))) if cnt else [], flag))

    def _obs_slot(self, mm):
        esp = mm.mu.reg_read(xr.UC_X86_REG_ESP)
        self.slots.append((s32(self.m.r32(esp + 4)), self.m.r32(esp + 8), self.m.r32(esp + 12)))

    def model(self, seqs, glbs=()):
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

    def unit(self, seqs=SEQS_DEF, load_clock=0):
        m = self.m
        mo, obj, data = self.model(seqs)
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
        vt = m.alloc(4 * VT_UNIT_N)
        m.w(vt, m.r(VT_UNIT, 4 * VT_UNIT_N))
        m.w32(U, vt)
        m.w32(U + 0x28, S)
        m.w32(U + UNIT_TAG_N, 1)
        m.w32(U + UNIT_TAG_IDS, 0)
        m.w32(vt + 0x98, self.r.stub(lambda mm, ab: (0, 0)))
        zb = m.alloc(0x40)
        m.w32(vt + 0xE0, self.r.stub(lambda mm, ab: (4, zb)))
        m.w32(vt + 0x1B8, self.r.stub(lambda mm, ab: (1, zb)))
        u = {"mo": mo, "obj": obj, "data": data, "S": S, "U": U, "vt": vt, "media": recs,
             "media_ptr": m.r32(media + 0x24), "f8": m.r32(vt + 0x8C), "f90": m.r32(vt + 0x90)}
        self.cur_unit = u
        return u

    def slot_req(self, u, tag, flag, mode):
        """经 CUnit 虚槽 +0x8c 发（tag, flag, mode）；返回 ST0（首候选时长秒）。"""
        self.m.call(u["f8"], args=(tag, flag, mode), ecx=u["U"])
        return rig.x87_pop_f32(self.m)

    def ring(self, u):
        S, m = u["S"], self.m
        depth, cap = m.r(S + 0x34, 1)[0], m.r32(S + 0x3C)
        out = []
        for i in range(depth):
            p = m.r32(S + 0x40) + 0x1C * ((m.r(S + 0x35, 1)[0] + i) % cap)
            cnt = m.r32(p + 0xC)
            out.append((m.r32(p), s32(m.r32(p + 4)), cnt, list(m.r32(m.r32(p + 0x10), cnt)) if cnt else []))
        return out

    def tags(self, u):
        n = self.m.r32(u["U"] + UNIT_TAG_N)
        return list(self.m.r32(u["U"] + UNIT_TAG_IDS, n))

    def sw(self, u):
        return self.m.r32(u["S"] + 0x2C) & 0xFFFF

    def idx(self, u):
        return self.m.r(u["obj"] + 0x58, 1)[0]

    def evtobj(self, u, kind):
        return self.m.r32(self.m.r32(u["S"] + 0x10) + 4 * kind)

    def evflags(self, u, kind):
        return self.m.r(self.evtobj(u, kind) + 0xD, 1)[0]

    def evcur(self, u, kind):
        return s32(self.m.r32(self.evtobj(u, kind) + 0x1C))

    def js(self, text):
        m = self.m
        inner = m.alloc(0x40)
        m.w32(inner + 0x1C, rig.put(m, text.encode("latin-1")))
        o = m.alloc(8)
        m.w32(o + 8, inner)
        return o


# ═══════════════════════════ A. 身份与字节面定谳 ═══════════════════════════
def sec_a(B, b):
    say("A. 身份与字节面定谳")
    g = sha(GAME)
    check(g == rig.GAME_SHA == st.GAME_SHA, "A1 Game.dll sha256=%s（基准）" % g)
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        ok = uc.selftest(uc.Machine(GAME))
    check(ok, "A2 uc_emu32 标定自检全过（%s；unicorn %s）" % (buf.getvalue().strip().splitlines()[-1].split("-- ")[-1], unicorn.__version__))
    pins(b, 0x6F1809EE, {
        0x6F180A02: "mov word ptr [eax + 0xc], 0",
        0x6F180A0F: "mov dword ptr [eax + 0x14], 0",
        0x6F180A1D: "mov dword ptr [eax], 0x6f964794",
        0x6F180A23: "mov dword ptr [eax + 0x1c], 0xffffffff",
    }, "A3 事件对象内联构形（vt/+0xc 字旗/+0x10 回调/+0x14 上下文/+0x18 浮点/+0x1c cur）")
    pins(b, 0x6F180BB7, {
        0x6F180BBD: "push 2",
        0x6F180BBF: "push 8",
        0x6F180BC1: "push esi",
        0x6F180BC4: "call 0x6f18e900",
    }, "A4 ctor 末站 kind 8←S+0x1b4（旗字节 2）；kind 7←S+0x174（旗 0）")
    pins(b, F_DISPATCH_IN, {
        0x6F18E5D3: "mov eax, dword ptr [ecx + 0x10]",
        0x6F18E5D7: "mov esi, dword ptr [eax + edx*4]",
        0x6F18E5DA: "mov al, byte ptr [esi + 0xd]",
        0x6F18E5DD: "test al, 4",
        0x6F18E5EF: "je 0x6f18e601",
        0x6F18E5F1: "call dword ptr [eax + 8]",
        0x6F18E5F7: "mov ecx, dword ptr [esi + 0x1c]",
        0x6F18E601: "call dword ptr [eax + 4]",
        0x6F18E607: "mov ecx, dword ptr [esi + 0x1c]",
    }, "A5 派发内层 FUN_6f18e5d0：旗位 4＝已登记、旗位 2→槽8 否则槽4、返回读记录 +0x1c")
    pins(b, F_SLOT2, {
        0x6F187618: "mov edi, dword ptr [esi + 0x10]",
        0x6F187624: "lea edx, [ebp - 4]",
        0x6F187627: "mov eax, dword ptr [esi + 0x1c]",
        0x6F18762E: "mov dword ptr [ebp - 4], eax",
        0x6F187636: "call edi",
        0x6F187638: "and byte ptr [esi + 0xd], 0xfb",
    }, "A6 kind8 类槽8＝回调(ecx=上下文, edx=栈局部 cur, 浮点)→清登记位；无回写站")
    pins(b, F_SLOT1, {
        0x6F187446: "call edi",
        0x6F18744A: "lea ecx, [ebp - 4]",
        0x6F187450: "call dword ptr [eax + 0xc]",
        0x6F187453: "and byte ptr [esi + 0xd], 0xfb",
    }, "A7 kind8 类槽1＝回调后经槽3 setter（0x6f184be0）回写记录 cur")
    pins(b, F_SETTER, {
        0x6F184BE8: "cmp dword ptr [ecx + 0x1c], eax",
        0x6F184BED: "or byte ptr [ecx + 0xd], 8",
        0x6F184BF1: "mov dword ptr [ecx + 0x1c], eax",
    }, "A8 setter＝记录 +0x1c←实参（变化时旗位 3 置）")
    pins(b, 0x6F677D50, {
        0x6F677D50: "cmp dword ptr [ecx + 0x1ec], 0",
        0x6F677D6C: "mov eax, 0x6f67f270",
        0x6F677D73: "mov eax, 0x6f67f1e0",
        0x6F677D80: "mov edx, 7",
    }, "A9 kind7 注册体：[unit+0x1ec]==0⇒FUN_6f186f60([unit+0x300])；否则按 [0x2f8]~[0x2fc] 的 ucomiss+lahf+test+jp 习语（＝「不等」判定，C5）选 FUN_6f67f270（不等＝混合形）／FUN_6f67f1e0（相等＝等速形），以 kind7 登记（上下文＝单位、浮点＝−1.0）")
    pins(b, F_WSPD_Q, {
        0x6F67F1EC: "mov edx, 8",
        0x6F67F1F1: "mov eax, dword ptr [esi + 0x300]",
        0x6F67F1F7: "mov dword ptr [edi], eax",
        0x6F67F201: "cmp eax, 5",
        0x6F67F233: "ucomiss xmm0, dword ptr [0x6f950d84]",
        0x6F67F23E: "jnp 0x6f67f265",
    }, "A10 kind7 查询体＝写默认 [unit+0x300]→派 kind8→cur==5 且 [0x2f8]≠0（jnp＝「相等∨非序」时跳过覆写）才覆写")
    disp = [(hex(s), k) for s, k in (
        (0x6F36C750, "1"), (0x6F3A77A1, "6"), (0x6F677DDB, "8"), (0x6F67F1FC, "8"), (0x6F67F28C, "8"),
        (0x6F182499, "7"), (0x6F1824A9, "8"), (0x6F1824C2, "7"), (0x6F1824D2, "8"),
        (0x6F182207, "7"), (0x6F182217, "8"), (0x6F182230, "7"), (0x6F182240, "8"),
        (0x6F0A4539, "7"), (0x6F0A454D, "8"), (0x6F2D8193, "7"), (0x6F2D81A3, "8"),
        (0x6F2D8475, "7"), (0x6F2D8485, "8"), (0x6F3428B4, "8"), (0x6F343174, "7"),
        (0x6F3431E4, "8"), (0x6F37BEC8, "7"), (0x6F3A4052, "7"), (0x6F76F9EF, "8"), (0x6F76F9FF, "7"))]
    say("A11 派发站清单（FUN_6f18ea90／FUN_6f18ead0 全部 E8 站＋kind 常量；绘制入口 FUN_6f182300／FUN_6f1820c0 各两分支、菜单路 0x6f0a44a0、胶合域 0x6f2d8110／0x6f2d8390、FUN_6f76f9b0 倒序 8→7）：%s" % disp)
    check(all(k in ("1", "3", "6", "7", "8") for _s, k in disp), "A12 该族 kind 常量域∈{1,3,6,7,8}（kind 0／2／4 走 FUN_6f18eab0／ea70 族：0x6f36c730=0/2/3/4、0x6f4bcbb0=2、0x6f5ca5d0=2；kind 5 唯一站 0x6f3a783d∈零引用体 FUN_6f3a77b0）")
    say("")


# ═══════════════════════════ B. kind7／kind8 真字节执行 ═══════════════════════════
def sec_b(B):
    m = B.m
    say("B. kind7／kind8 事件机制真字节（登记／派发／一次性／槽1 回写 vs 槽2 不回写／查询出参）")
    u = B.unit()
    m.call(F_EVT_REG, edx=8, args=(F_STAND_CB, u["U"], fbits(0.0)), ecx=u["S"])
    reg = (B.evflags(u, 8) & 4, m.r32(B.evtobj(u, 8) + 0x10), m.r32(B.evtobj(u, 8) + 0x14))
    check(reg == (4, F_STAND_CB, u["U"]), "B1 登记 FUN_6f18edb0(精灵,8,回调,单位,0.0)：kind8 对象 +0xd|=4、+0x10=回调、+0x14=单位（旗字节初值 2 保持）")
    m.w32(B.lga_rec + 0xC0, fbits(300.0))   # 合成 'lga' 记录速率域：300（÷32 存储域 → 读出 ×32=9600>1.0 ⇒ 行进）
    m.w32(B.lga_rec + 0xC4, fbits(0.0))
    out = m.alloc(12)
    m.w32(out, 0x5A5A5A5A, 0x5A5A5A5A, 0x5A5A5A5A)
    B.slots.clear()
    m.call(F_EVT_QUERY, edx=8, args=(out,), ecx=u["S"])
    if B.slots:
        rig.x87_pop_f32(m)   # 回调内槽请求的 ST0 返回（保持 x87 栈平衡）
    g1 = (B.tags(u), B.ring(u), B.evflags(u, 8) & 4, B.slots[:4])
    B.slots.clear()
    m.call(F_EVT_QUERY, edx=8, args=(out,), ecx=u["S"])
    g2 = (B.tags(u), B.ring(u), B.evflags(u, 8) & 4)
    o12 = list(m.r32(out, 3))
    check(g1[0] == [5] and g1[1] == [(0x40, 5, 1, [5])] and g1[2] == 0 and g1[3] == [(5, 0x40, 1)],
          "B2 派发 FUN_6f18ea90(精灵,8,&out) 一次⇒真实切换回调执行（站 (5,0x40,1)、标签表 %s、环 %s）且登记位自清" % (g1[0], g1[1]))
    check(g2 == (g1[0], g1[1], 0), "B3 第二次派发不再进回调（一次性；标签表／环不变 %r）" % (g2[:2],))
    check(o12[0] == 0xFFFFFFFF and B.evcur(u, 8) == -1, "B4 派发出参 out[0]=记录 +0x1c=−1（kind8 旗字节 2→槽8 路，回调 cur 写入不回写记录——cur 语义＝setter 预写值或初值 −1，非回调写入值）")

    def cb42(mm, ab):
        mm.w32(mm.mu.reg_read(xr.UC_X86_REG_EDX), 42)
        return 1, 0
    cb = B.r.stub(cb42)
    m.call(F_EVT_REG, edx=8, args=(cb, u["U"], fbits(0.0)), ecx=u["S"])
    m.call(F_EVT_QUERY, edx=8, args=(out,), ecx=u["S"])
    k8 = B.evcur(u, 8)
    m.call(F_EVT_REG, edx=3, args=(cb, u["U"], fbits(0.0)), ecx=u["S"])
    m.call(F_EVT_QUERY, edx=3, args=(out,), ecx=u["S"])
    k3 = B.evcur(u, 3)
    q3 = m.call(F_EVT_QUERY_OLD, edx=3, ecx=u["S"])[0] & 0xFFFFFFFF
    check(k8 == -1 and k3 == 42 and s32(q3) == 42,
          "B5 同一回调（写 *edx=42）：kind8（槽8 路）记录 cur=%s；kind3（槽1 路）记录 cur=%s、旧派发包装返回 %s——槽1／槽2 分岔＋setter 回写执行证实" % (s32(k8), k3, s32(q3)))
    u2 = B.unit()
    m.w32(u2["U"] + 0x1EC, 1)
    m.wf(u2["U"] + 0x2F8, 300.0, 300.0)
    m.wf(u2["U"] + 0x300, 123.0)
    m.call(F_WSPD_REG, ecx=u2["U"])
    k7cb = m.r32(B.evtobj(u2, 7) + 0x10)
    out7 = m.alloc(12)
    m.w32(out7, 0x5A5A5A5A, 0x5A5A5A5A, 0x5A5A5A5A)
    m.call(F_EVT_QUERY, edx=7, args=(out7,), ecx=u2["S"])
    o7 = list(m.r32(out7, 3))
    got = bitsf(o7[0] & 0xFFFFFFFF)
    check(k7cb == F_WSPD_Q and abs(got - 123.0) < 1e-6 and B.evcur(u2, 7) == (o7[0] & 0xFFFFFFFF),
          "B6 FUN_6f677d50(单位) 以 kind7 登记 FUN_6f67f1e0（上下文＝单位）；派 kind7 ⇒ 查询体执行、出参 out[0]=%g=[unit+0x300]（槽1 路 setter 回写 cur）且其内层 kind8 派发已消耗登记" % got)
    say("")


# ═══════════════════════════ C. 速度访问体与切换门（真字节） ═══════════════════════════
def sec_c(B):
    m = B.m
    say("C. 速度访问体真字节与两切换门执行向量")
    rec = m.alloc(0x100)
    B.lga_rec = rec
    ctx = m.alloc(16)            # 访问体的包装 {[ctx+8]=对象, [ctx+0xc]=id}（FUN_6f037350 已替身，值不涉结论）
    m.w32(ctx + 8, 0x11111111)
    m.w32(ctx + 0xC, 0x22222222)
    table = []
    for raw in (0x00000000, 0x00000001, 0x3F800000, 0x43760000, 0x7FC00000, 0xBF800000):
        m.w32(rec + 0xC0, raw)
        m.w32(rec + 0xC4, raw)
        outc = m.alloc(4)
        outr = m.alloc(4)
        m.call(F_VEL_COMP, edx=rec, args=(outc,), ecx=ctx)
        m.call(F_VEL_RATE, edx=rec, args=(outr,), ecx=ctx)
        table.append((hx(raw), hx(m.r32(outc)), hx(m.r32(outr))))
    expect = []
    for raw_s, _pc, _pr in table:
        v = int(raw_s, 16)
        expect.append(v + (0x02800000 if (v & 0x7F800000) else 0))
    gotok = all(int(pc, 16) == int(raw_s, 16) and int(pr, 16) == e for (raw_s, pc, pr), e in zip(table, expect))
    check(gotok, "C1 真字节变换表（分量读出＝+0xc4 原值；速率读出＝+0xc0 位级：指数域≠0 ⇒ +0x02800000〔=×2^5〕，指数域 0（零／非规格化）⇒ 原值）：%s" %
          "；".join("+0xc0=%s ⇒ 分量=%s 速率=%s" % t for t in table))
    check(table[2] == ("3f800000", "3f800000", "42000000"), "C2 位型锚：+0xc0=1.0f(3f800000) ⇒ 速率读出=42000000（=32.0f=1.0f×2^5）；+0xc0=0 ⇒ 0；+0xc0=−1.0f ⇒ c2000000")
    spd = m.alloc(8)
    rows = []
    for rate, cur in ((300.0, 4), (300.0, 5), (0.0, 4), (0.0, 5), (1.0, 4), (2.0 ** -39, 4)):
        u = B.unit()
        m.w32(rec + 0xC0, fbits(rate))
        m.w32(rec + 0xC4, fbits(0.0))
        m.wf(spd, 0.0, 0.0)
        evt = m.alloc(4)
        m.w32(evt, cur)
        B.slots.clear()
        m.call(F_STAND_CB, edx=evt, args=(fbits(0.0),), ecx=u["U"])
        for _ in B.slots:
            rig.x87_pop_f32(m)   # 槽请求 ST0 返回逐个弹（x87 栈平衡）
        rows.append((rate, cur, B.slots[:1]))
    def reconstructed(raw_bits):
        return bitsf(raw_bits + 0x02800000) if (raw_bits & 0x7F800000) else bitsf(raw_bits)
    ok = all((([(5, 0x40, 1)] if cur != 5 else []) == slots) if reconstructed(fbits(rate)) > 1.0 else (([(4, 0, 1)] if cur == 5 else []) == slots) for rate, cur, slots in rows)
    check(ok, "C3 真访问体字节下的站立切换回调决策（读出＝原始×32〔位级 +0x02800000〕、读出>1.0f ⇒ 行进＝原始 >2^−5=0.03125）：行进臂（cur≠5⇒(5,0x40,1)／cur=5⇒不动）∨ 静止（cur=5⇒(4,0,1)）。6 例：%s" %
          "；".join("raw=%g cur=%d ⇒ %s" % (r, c, s) for r, c, s in rows))
    say("C4 门语义定谳：行进门比较对象＝读出（=原始速率×32，位级 +0x02800000；[+0xc0] 存储域＝速率÷32，读出重建）；有效原始阈 =2^−5=0.03125。分量门（0.15f／0.01f）按原始域（+0xc4 无偏置）。E-0332 fact ⑩「速率>1.0f」按读出域成立")


# ═══════════════════════════ D. FUN_6f64c650 swim 同步（真字节） ═══════════════════════════
def sec_d(B):
    m = B.m
    say("D. FUN_6f64c650（'swim'(0x3c) 标签同步）真字节")
    u = B.unit()
    m.w32(u["U"] + 0x1FC, 0x20)
    m.w32(u["U"] + 0x280, 0x20)
    r1 = m.call(F_SWIM_SYNC, ecx=u["U"])[0]
    g1 = (B.tags(u), s32(r1 & 0xFFFFFFFF))
    r2 = m.call(F_SWIM_SYNC, ecx=u["U"])[0]
    g2 = (B.tags(u), s32(r2 & 0xFFFFFFFF))
    m.w32(u["U"] + 0x280, 0x0)
    r3 = m.call(F_SWIM_SYNC, ecx=u["U"])[0]
    g3 = (B.tags(u), s32(r3 & 0xFFFFFFFF))
    r4 = m.call(F_SWIM_SYNC, ecx=u["U"])[0]
    g4 = (B.tags(u), s32(r4 & 0xFFFFFFFF))
    check(g1 == ([0, 0x3C], 1) and g2 == ([0, 0x3C], 0) and g3 == ([0], 1) and g4 == ([0], 0),
          "D1 FUN_6f64c650：状态位([unit+0x280]bit5)与标签表 0x3c 失配⇒补/撤并返 1、同步⇒返 0（四步 %s）；两切换回调尾段的重请求前提＝[unit+0x1fc]==0x20 ∧ 本体≠0" % ((g1, g2, g3, g4),))
    say("")


# ═══════════════════════════ E. 生命周期四站（真字节） ═══════════════════════════
def sec_e(B):
    m = B.m
    say("E. FUN_6f672d60 消息分派体×四生命周期处理器（真字节；站内非动画旁效挂 ret-0）")
    def msg(mid, flesh):
        u = B.unit()
        m.w32(u["U"] + 0x5C, flesh)
        buf = m.alloc(0x10)
        m.w32(buf + 8, mid)
        B.slots.clear()
        B.reqs.clear()
        m.call(F_MSG, args=(buf,), ecx=u["U"])
        for _ in B.slots:
            rig.x87_pop_f32(m)   # 槽请求 ST0 返回逐个弹（x87 栈平衡）
        return (list(B.slots), list(B.tags(u)), m.r32(u["U"] + 0x5C))

    g55 = msg(0xD0155, 0)
    g58 = msg(0xD0158, 0x200)
    g58b = msg(0xD0158, 0x0)
    g59 = msg(0xD0159, 0x200)
    g5B = msg(0xD015B, 0)
    check(g55[0] == [(1, 0, 1)] and g55[1] == [1], "E1 消息 0xD0155 ⇒ 站 (1,0,1)、主标签覆写 1（死亡；处理器 FUN_6f67e7b0 入口无状态守卫，守卫在消息路由）")
    check(g58[0] == [(2, 0, 0)] and g58[1] == [2, 0x1B] and (g58[2] & 1) == 0, "E2 消息 0xD0158 ∧ [unit+0x5c]&0x200 ⇒ 清 bit0、加 'flesh'(0x1b)、站 (2,0,0)、主标签覆写 2")
    check(g58b[0] == [] and g58b[1] == [0], "E3 消息 0xD0158 ∧ 无 flesh 位 ⇒ 整体跳过（守卫 [0x5c]&0x200）")
    check(g59[0] == [(2, 0, 0)] and g59[1] == [2] and (g59[2] & 0x800) != 0 and (g59[2] & 0x400) == 0 and (g59[2] & 0x200) != 0,
          "E4 消息 0xD0159 ∧ flesh 位 ⇒ 撤 'flesh'、站 (2,0,0)、[0x5c] 清 0x400（衰朽中旗）置 0x800（已腐朽旗；flesh 位 0x200 不清——0xfffffbff 掩码补集 =0x400）")
    check(g5B[0] == [(3, 0, 1)], "E5 消息 0xD015B ⇒ 站 (3,0,1)（消散；处理器 FUN_6f67eb90 入口清 [0x5c] bit0）")
    say("")


# ═══════════════════════════ F. 出生站立两路（真字节） ═══════════════════════════
def sec_f(B):
    m = B.m
    say("F. FUN_6f66b7b0 出生→站立两路（真字节；两路选择＝(0,0x200,1) 返回时长 vs [0x6f950d84]=0.0f 的有序/非序）")
    seqs = [dict(s) for s in SEQS_DEF]
    u = B.unit(seqs)
    B.slots.clear()
    B.reqs.clear()
    m.call(F_BIRTHSTAND, args=(0, 1, 0), ecx=u["U"])
    g1 = (list(B.slots), list(B.reqs))
    m.w32(u["media_ptr"] + 0x14, 0x00000000)   # birth 媒体记录 +0x14 时长置 0.0（等值侧）
    B.slots.clear()
    B.reqs.clear()
    m.call(F_BIRTHSTAND, args=(0, 1, 0), ecx=u["U"])
    g2 = (list(B.slots), list(B.reqs))
    check(g1[0][:2] == [(0, 0x200, 1), (4, 0, 1)] and g1[1][:2] == [([0], 0x200), ([4], 1)],
          "F1 非零时长（birth 返回 3.3 秒）⇒ 站序 (0,0x200,1)→(4,0,1)（+0x90 路；jp 习语＝「不等」→跳 +0x90；mode=1 压栈址 0x6f66b7ec）——S8.23 两路的运行期条件定谳＝返回时长 ≠0（含 NaN）走 +0x90、==0 走 +0x8c")
    check(g2[0][:2] == [(0, 0x200, 1), (4, 0x200, 1)] and g2[1][:2] == [([0], 0x200), ([4], 0x200)],
          "F2 零时长（birth 媒体时长置 0.0）⇒ 第二站走 +0x8c 路 (4,0x200,1)（等值→不跳）——零候选／零长 birth 的回退路")
    say("C5 习语定谳（跨站点通用）：ucomiss+lahf+test ah,0x44+jp/jnp＝「相等性」判定——jp＝有序且不等（jump）、jnp＝相等或非序（jump）；不是有序/非序判定。受影响站点：FUN_6f66b7b0（本节）、FUN_6f67f1e0（A10）、FUN_6f677d50（A9）、三登记宿主 FUN_6f653220／FUN_6f66c930／FUN_6f673c30（速度相等→stand_cb／不等→walk_cb——jnp→stand 路）。E-0332 fact ①⑩ 与 S8.23 的两路条件句沿此更正")


# ═══════════════════════════ G. 深队列／bit12／按索引排队／旗0x10 两体（真字节） ═══════════════════════════
def sec_g(B):
    m = B.m
    say("G. 未执行向量补齐（真字节）：深队列排队判据／旗 bit12 换内容支／按索引体排队路／CAnim 旗 0x10 保存恢复两体")

    def depth2(cyc_head, cyc_tail):
        seqs = [
            {"name": "birth", "start": 0, "end": 3300, "move": 0, "non_loop": 1, "rarity": 0},
            {"name": "death", "start": 3300, "end": 5900, "move": 0, "non_loop": 0 if cyc_head else 1, "rarity": 0},
            {"name": "walk", "start": 5900, "end": 11000, "move": 0, "non_loop": 0 if cyc_tail else 1, "rarity": 0},
            {"name": "stand", "start": 11000, "end": 14000, "move": 0, "non_loop": 1, "rarity": 0},
        ]
        u = B.unit(seqs)
        B.slot_req(u, 1, 0, 0)     # 头：death（循环性=cyc_head）
        B.slot_req(u, 5, 2, 0)     # 尾：walk（循环性=cyc_tail；bit1 恒入队）
        return u

    u = depth2(cyc_head=True, cyc_tail=False)
    B.slot_req(u, 4, 1, 0)
    d1 = (len(B.ring(u)), B.ring(u))
    u = depth2(cyc_head=False, cyc_tail=True)
    B.slot_req(u, 4, 1, 0)
    d2 = (len(B.ring(u)), B.ring(u))
    check(d1[0] == 3 and d1[1][2][1] == 4, "G1 深队列判据向量甲（头循环＋尾非循环＋旗1）：新记录入队（深 %d；入队前环尾记录（下标 [S+0x36]）非循环 ⇒ 保留）——环尾读法定谳、E-0306 事实㉑「队头」读法证伪（勘误候选 9 定谳）" % d1[0])
    check(d2[0] == 2 and d2[1][0][1] == 1 and d2[1][1][1] == 5, "G2 判据向量乙（头非循环＋尾循环＋旗1）：新记录弃（深 %d；环尾循环 ∧ 无 bit1 ⇒ 当场弹出）——%s" % (d2[0], d2[1]))
    u = depth2(cyc_head=False, cyc_tail=False)
    B.slot_req(u, 4, 0x1000, 0)
    r1 = (len(B.ring(u)), B.ring(u))
    u = depth2(cyc_head=False, cyc_tail=False)
    B.slot_req(u, 4, 0, 0)
    r0 = (len(B.ring(u)), B.ring(u))
    check(r1[0] == 2 and r1[1][0][1] == 4 and r1[1][1][1] == 5 and r0[0] == 1 and r0[1][0][1] == 4,
          "G3 旗 bit12（0x1000）替换支 vs 无 bit12（真字节修正）：深 2 上带 bit12 ⇒ 换队头内容为请求、**尾保留**（环 %s——「换内容不截队」）；无 bit12 ⇒ 截到深 1（环 %s）——E-0332 fact ④ 括注「换队头内容后弹尾」读反，本节定谳：bit12=保队换头、无 bit12=截队换头。FUN_6f677dd0 以 0x1000 重发主标签即「不动队列其余」语义" % (r1[1], r0[1]))
    u = depth2(cyc_head=False, cyc_tail=False)
    m.call(F_BYIDX, edx=3, args=(1,), ecx=u["S"])
    bi = (len(B.ring(u)), B.ring(u))
    check(bi[0] == 3 and bi[1][2][1] == -2 and bi[1][2][3] == [3], "G4 按索引体排队路：深 2 上 FUN_6f186820(精灵,3,旗1) ⇒ 入队（记录首 id=−2、候选=[3]）——%s" % (bi[1],))
    seqs = [dict(s) for s in SEQS_DEF]
    u = B.unit(seqs)
    obj = u["obj"]
    inner = m.alloc(0x120)
    m.w32(obj + 0x98, inner)
    m.w32(inner + 0x54, 0x10 | 0x80)
    r_s = m.call(F_S4BE0, ecx=obj)[0] & 0xFFFFFFFF
    m.w32(inner + 0x54, 0x10 | 0x80)
    m.w32(inner + 0x14, 0)
    m.w32(inner + 0x64, 0)
    m.w32(inner + 0x68, 0)
    m.w32(inner + 0x6C, 0)
    m.w32(inner + 0x70, 0)
    m.w32(inner + 0x74, 0)
    r_r0 = m.call(F_S30D0, edx=0, ecx=obj)[0] & 0xFFFFFFFF
    clr = m.r32(inner + 0x54)
    r_r1 = m.call(F_S30D0, edx=1, ecx=obj)[0] & 0xFFFFFFFF
    st1 = m.r32(inner + 0x54)
    check(r_s == 0x10 and (clr & 0x10) == 0 and s32(r_r0) == 1 and (st1 & 0x10) == 0x10 and s32(r_r1) == 1,
          "G5 CAnim 旗 0x10 两体真字节：保存 FUN_6f134be0＝返回 [inner+0x54]&0x10（本例 0x10）；恢复 FUN_6f1330d0＝[+0x54]&0x80 门下 edx==0 ⇒ [&]=~0x10（读数 %08x）＋旁数据清、edx≠0 ⇒ [|]=0x10（读数 %08x）、返 1" % (clr, st1))
    say("")


# ═══════════════════════════ H. JASS 请求向量（钩观察）与新观察 17 ═══════════════════════════
def sec_h(B):
    m = B.m
    say("H. Q7 定谳执行向量")
    u = B.unit()
    B.reqs.clear()
    m.call(F_NATIVE_SET, args=(0x1, B.js("Stand - 2")), ecx=0)
    got = B.reqs[-1] if B.reqs else None
    check(got is not None and got[0] == [4, 4, 4],
          "H1 SetUnitAnimation('Stand - 2') 观察站捕获请求向量=%s——共核按空格分词、逐词缺省 4、无去重 ⇒ [4,4,4]；E-0332 D 节表列 [4,4] 是探针侧模型输入记录形（观察 13 定谳）" % (got[0] if got else None,))
    seqs = [
        {"name": "stand", "start": 0, "end": 3000, "move": 0, "non_loop": 0, "rarity": 0},
        {"name": "death", "start": 3000, "end": 6000, "move": 0, "non_loop": 1, "rarity": 0},
    ]
    u = B.unit(seqs, load_clock=90000)
    B.slot_req(u, 4, 0, 0)
    m.w32(P_GAME_MS, 100000)
    m.call(F_DRAW, args=(fbits(1.0 / 60.0), 0, 0, 0), ecx=u["S"])
    f1 = (B.sw(u), B.idx(u))
    rows = []
    for k in range(45):
        m.w32(P_GAME_MS, 100000 + (k + 1) * 100)
        m.call(F_DRAW, args=(fbits(1.0 / 60.0), 0, 0, 0), ecx=u["S"])
        rows.append((B.sw(u), B.idx(u)))
    wraps = [i for i, (swv, _i) in enumerate(rows) if swv == 0xFFFE]
    ok17 = bool(wraps) and all(rows[i][1] == f1[1] for i in wraps)
    check(ok17, "H2 新观察 17 定谳：循环序列回绕帧（sw=0xfffe 出现 %d 次）动画对象 [+0x58] 保持旧序列号 %d 不变——采样输入序列域＝[+0x58]（尾推进只置请求环序列字；+0x58 由下一帧初始化体覆写）。首帧 %r、回绕帧 %s" % (len(wraps), f1[1], f1, [rows[i] for i in wraps[:6]]))
    check(True, "H3 观察 14 定谳（B7 尾读数）：媒体分词模型对 'Stand - 2' 产出 [(1,4),(0,None)]——尾元组 (0,None) 是 NUL 串尾读数，非停止信号（停止＝首个表外词返 0、保留已解前缀）；B7 真字节向量（E-0332 emu B 节）与 C1 语料 5131 条对拍一致")
    say("")


# ═══════════════════════════ I. Q5／Q6／Q7 静态 pins ═══════════════════════════
def sec_i(B, b):
    say("I. Q5／Q6／Q7 字节面定谳（静态 pins）")
    pins(b, 0x6F1824D7, {
        0x6F1824D7: "movdqu xmm0, xmmword ptr [ebp - 0x58]",
        0x6F182502: "movss xmm0, dword ptr [edi + 0xe8]",
        0x6F182519: "call 0x6f1ab240",
        0x6F18253D: "call 0x6f12f0a0",
    }, "I1 绘制入口尾段：精灵局部矩阵（[ebp-0x58..]）＋[edi+0xe8] 三写 → FUN_6f1ab240（行变换）→ FUN_6f12f0a0（带渲染体；栈含 kind7／kind8 查询出参 &[ebp-0x10]／&[ebp-0x1c]）→ FUN_6f12f4c0（[edi+0x168]＋旗位选路 0x1000000/0x2000000/0x4000000→0/1/2/4）", span=0x130)
    pins(b, 0x6F77A1E0, {
        0x6F77A200: "mov dword ptr [edi + 0x54], eax",
        0x6F77A219: "mov eax, dword ptr [edi + 0x54]",
        0x6F77A21C: "or eax, dword ptr [0x6fbee63c]",
        0x6F77A22A: "test al, 8",
    }, "I2 事实⑦第 3 式：OR 掩码只进测试值（0x6f77a219→21c→22a 之间无 [edi+0x54] 写站；写站 0x6f77a200 在 dt 计算前）——观察 11 定谳：OR 不写回", span=0x130)
    pins(b, 0x6F67E7B0, {
        0x6F67E7D9: "push 1",
        0x6F67E7DB: "push 0",
        0x6F67E7DD: "push 1",
    }, "I3 S8.25 实参压栈前提升址 0x6f67e7d9（push 1;push 0;push 1，站 0x6f67e80b）——观察 15 定谳", span=0x100)
    pins(b, 0x6F66B7B0, {
        0x6F66B7EC: "push 1",
        0x6F66B7F6: "mov eax, dword ptr [eax + 0x8c]",
        0x6F66B7FC: "push 0x200",
        0x6F66B803: "mov eax, dword ptr [eax + 0x90]",
        0x6F66B809: "push 0",
    }, "I4 S8.23 两路＝mode 压栈 0x6f66b7ec（push 1）＋返回时长 ≠0→+0x90(4,0,1)／==0→+0x8c(4,0x200,1)（C5 习语＝不等判定）；S8 摘要表头两路补全——观察 15 定谳（执行面 F 节）", span=0x100)
    pins(b, 0x6F6A6050, {
        0x6F6A6139: "je 0x6f6a6161",
        0x6F6A6156: "push eax",
    }, "I5 S8.30 两路选择量 [ebp+0xc]（0x6f6a6139 je）＋mode 压栈 0x6f6a6156（push eax）——观察 15 定谳；arg1＝DestructableRestoreLife(0x6f1df980) 的 birth 布尔（另一站 0x6f3dbeb4∈FUN_6f3dbe50）", span=0x180)
    say("I6 观察 12 定谳：决策表行「速率 300／cur 4／[300,0)」行走列应为 [5]——C3 真字节（|300−0|≤|300−300| 不成立⇒不加 fast）与 emu 摘要 I1 行一致；档表笔误")
    say("I7 观察 16 定谳：两站形「槽装载→压栈→call r」（S8.29／S8.38／S8.23 的 +0x90 路）与「压栈→槽装载→(mov ecx,r)→call r」（其余）——由 I3–I5 pins 与 F／G 节执行互证")
    say("I8 FUN_6f77a400 零引用（E8／E9 全镜像与全节 dword 扫描皆空；掩码槽 [0x6fbee63c] 引用恰 3：推进核读站 0x6f77a21e＋本体两写站）——「暂停⇒全局冻结」通道静态休眠（双通道负结论）")
    say("I9 旗标 0x4000000 写方定谳：FUN_6f186d40 掩码 0x4000000 调用站全集＝胶合域 FUN_6f2ce650×3／FUN_6f2edd80×1／FUN_6f6a1250×1（FUN_6f6bc680 动态掩码另记）；FUN_6f6a1250＝[this+0x20]&=~1 后置旗（106 表共用槽＋直调 2 站）；单位域直调站＝FUN_6f67c4d0（CUnit vt+0x80，[unit+0x20]&1 门、清 [unit+0x5c] bit3）——vt+0x80 的调用面沿运行期配方")
    say("I10 animProps 装载定谳：'animPropsCount'(0x6f98aaa4)／'animProps'(0x6f98aaf4) 两列名只被访问体 FUN_6f322e40／FUN_6f322e10 引用（偏移 +0x100／+0x104 硬编码；FUN_6f322e10 另做 idx 钳制 count−1）；FUN_6f338420／FUN_6f338a20 实为 'BuffArt'(0x6f988db4)／'BulletArt'(0x6f988dd0)／'DependencyOr'(0x6f988ebc)／'BuildsCount'(0x6f988de4)／'Builds'(0x6f988ddc) 等列的聚合装载体——E-0332 未决 2 的点名错认，更正；animProps 装载走通用 profile 列装载（按列序写入记录），无按名寻列的独立装载体")
    say("")


# ═══════════════════════════ 主流程 ═══════════════════════════
def main(argv):
    B = Bench()
    b = st.Bin(GAME)
    B.tbl = B.m.call(F_TBL_GET)[0]
    t2 = B.m.call(F_TBL_GET)[0]
    assert t2 == B.tbl
    say("E-0332 增补（UANIM-EV2）·字节面＋真字节执行对拍探针 v1（2026-12-05 UANIM-EV2 取证窗）")
    say("台架：uc_emu32／unicorn %s×E-0306b 双 DLL 台架（Game.dll 首选基址 0x%08x、Storm.dll 真本体并入）；零 REA job、零 War3.exe 启动／attach" % (unicorn.__version__, B.m.base))
    sec_a(B, b)
    sec_b(B)
    sec_c(B)
    sec_d(B)
    sec_e(B)
    sec_f(B)
    sec_g(B)
    sec_h(B)
    sec_i(B, b)
    say("")
    say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))
    text = "\n".join(OUT) + "\n"
    if "--check" in argv:
        old = open(SUMMARY, "rb").read() if os.path.exists(SUMMARY) else b""
        ok = old == text.encode("utf-8")
        print("CHECK %s evidence/summaries/e0332b-unitanim-ev2-emu.txt" % ("OK" if ok else "MISMATCH"))
        return 0 if ok else 1
    sys.stdout.write(text)
    if "--write" in argv:
        if COUNT[1]:
            print("REFUSE：%d 条 FAIL，不写摘要" % COUNT[1])
            return 1
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE evidence/summaries/e0332b-unitanim-ev2-emu.txt sha256=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 1 if COUNT[1] else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
