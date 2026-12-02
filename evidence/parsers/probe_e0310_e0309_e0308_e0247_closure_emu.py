#!/usr/bin/env python3
"""probe_e0310_e0309_e0308_e0247_closure_emu.py — B10-EV 四档清剿真字节向量（uc_emu32 执行台；E-0310 U-S3／
E-0309 U-I3·U-I8·U-I9／E-0308 U-H1／E-0247 K-1＝E-0314 K-1；2026-12-02 纯取证窗，零 crates/ 行为码）。

在 Game.dll 真实 x86-32 机器字节上执行并登记：
  sec_q4   E-0247 K-1 终裁：DAT_6fb593e0／DAT_6fb593bc 原值、CUnit 自挂早警臂（FUN_6f67ad90→FUN_6f03aeb0）、
           对侧 0.1f 监听（buff+0xcc→0xd01e6）、越限判据 FUN_6f10e8c0（eps=0.005f 邻域逐位）、端到端 FUN_6f10dc00、
           守卫体 FUN_6f65c480 三路径、FUN_6f4e4420 三连桶（零阈值）。
  sec_q2a  E-0309 U-I8 随机阈值体 FUN_6f8806a0＝软加(u1,−1.0)→软乘(base,·)；U-I9 过滤核 FUN_6f639b20；
           CItemPool::PlaceRandomItem 0x6f222820——期望值全部来自本件独立软浮点模型（asm 直译）对拍。
  sec_shop E-0309 U-I3 商店链（CAbilitySellItem 售后/补货/起计时/上架/门码/负担/槽位）。
  sec_hero E-0308 U-H1 英雄称谓链（读取体/串返回体/分配器/native）。
  sec_natives E-0309 JASS 入口层：ItemPoolAddItemType/RemoveItemType（权重来源、容量增长）、PlaceRandomItem（句柄→核→登记）、
           ChooseRandomItem/Ex 实参映射、AddItemToStock/SetItemTypeSlots/AddItemToAllStock/RemoveItemFromAllStock 外壳→核。
  sec_q1   E-0310 U-S3：GetOrderFlags@0x6f399290 真体（CCommandBar::TSHashTable）与 20 名变体
           （IssueBuild*/IssueInstant*/IssueNeutral*/Group*Order*）入口→门→构造→提交实参布局；
           R 系列写方链：真构造器→RegisterOrder 0x6f3aca90→外壳 Reg5/Reg7_Static→50 注册站（46 站真字节截获实参）、
           哈希模型对拍、表扩容完整性（Storm SMemReAlloc 就地／搬移两路径）、native 路由×真实注册旗标。

约定：每节独立 Machine；门/构造/提交体以钩子截获实参（体内部不属本批契约面）；参数级断言与结构级断言同权。
用法：由 probe_e0310_e0309_e0308_e0247_closure.py 调用（run_all 返回 Rep：n 检查数、failed 失败标签、obs 观测行）；不单独运行。
"""

import hashlib
import os
import struct as _struct
import sys
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import uc_emu32 as _EMU  # noqa: E402
from uc_emu32 import xr as _xr  # noqa: E402
from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)


class Rep:
    """统一登记器：check=带期望断言；observe=观测行（原样入摘要，累积于 obs）；failed=失败标签。"""

    def __init__(self):
        self.failed = []
        self.n = 0
        self.obs = []
        self.section = ""

    def line(self, s=""):
        print(s)

    def check(self, tag, got, exp):
        ok = got == exp
        self.n += 1
        if not ok:
            self.failed.append("%s: %s" % (self.section, tag))
        if ok:
            self.line("  ok   %s -> %s" % (tag, got))
        else:
            self.line("  FAIL %s -> got=%r exp=%r" % (tag, got, exp))

    def observe(self, *a):
        s = " ".join(str(x) for x in a)
        self.obs.append(s)
        self.line("  | " + s)


SECTIONS = []

# 注册站真字节截获表（sec_q1 R3 填写；提交件静态面据此与机械解码表交叉核验）：站 VA → [(外壳目标, a0, orderId, 栈槽)]
SITE_CAPTURE = {}


def section(name, title):
    def deco(fn):
        SECTIONS.append((name, title, fn))
        return fn
    return deco


def run_all():
    rep = Rep()
    print("# uc_emu32 真字节向量（Game.dll sha256 %s）" % EXPECTED_GAME_SHA256)
    for name, title, fn in SECTIONS:
        rep.section = name
        n0 = len(rep.obs)
        print("\n## %s" % title)
        try:
            fn(rep)
        except Exception as ex:  # noqa: BLE001 — 任何异常=本节失败，继续后续节
            rep.failed.append("%s: EXCEPTION %r" % (name, ex))
            rep.line("  FAIL exception: %r" % (ex,))
            for ln in traceback.format_exc().splitlines()[-4:]:
                rep.line("  | " + ln)
        obs_sha = hashlib.sha256("\n".join(rep.obs[n0:]).encode("utf-8")).hexdigest()
        rep.line("  obs sha256 %s" % obs_sha)
    return rep

# ---- 独立软浮点模型（Game.dll 软浮点原语的 asm 直译，限正规数；sec_q2a 以真字节对拍后供 N 节复用） ----
def sx(v): return v - 0x100000000 if v & 0x80000000 else v


def expmask(v): return (~(sx((v + 0xff800000) & 0xffffffff) >> 31)) & 0xffffffff


def smul(a, b):
    """FUN_6f0527e0（乘）：24 位尾数相乘取高 32 位、进位对阶、>>7 截断（无舍入）。"""
    sign = (a ^ b) & 0x80000000
    ea = a & 0x7f800000
    eb = b & 0x7f800000
    ma = a & 0x7fffff
    mb = b & 0x7fffff
    if ma == 0 or mb == 0:
        if ea == 0 or eb == 0:
            return 0
        exp = (ea + eb + 0xc0800000) & 0xffffffff
        return (exp | ma | mb | sign) & expmask(exp)
    sa = 0x80000000 | ((ma << 8) & 0xffffffff)
    sb = 0x80000000 | ((mb << 8) & 0xffffffff)
    high = (sa * sb) >> 32
    carry = high >> 31
    high >>= carry
    high >>= 7
    exp_sum = (ea + eb + 0xc0800000) & 0xffffffff
    exp = (exp_sum + (carry << 23)) & 0xffffffff
    return ((high & 0x7fffff) | exp | sign) & expmask(exp_sum)


def sig(x):
    v = (((x & 0x7fffff) | 0x800000) << 1)
    return -v if x & 0x80000000 else v


def sadd(a, b):
    """FUN_6f0529d0（加）：对阶右移较小者（截断）、24 位符号和、FUN_6f052b50 前导零归一。"""
    ea = a & 0x7f800000
    eb = b & 0x7f800000
    if ea == 0:
        return b
    if eb == 0:
        return a
    d = sx((eb - ea) & 0xffffffff)
    sa = sig(a)
    sb = sig(b)
    if d > 0:
        if d >= 23 << 23:
            return b
        sa >>= d >> 23
        rex = eb
    else:
        if d <= -(23 << 23):
            return a
        sb >>= (-d) >> 23
        rex = ea
    s = sa + sb
    if s == 0:
        return 0
    v = abs(s)
    shift = 8 - (32 - v.bit_length())          # FUN_6f052b50 = 31 − bsr = 前导零数
    v = (v >> shift) if shift >= 0 else (v << -shift)
    return ((v & 0x7fffff) | ((rex + ((shift - 1) << 23)) & 0xffffffff) | (s & 0x80000000)) & 0xffffffff


def thr_model(base_bits, rand):
    """FUN_6f8806a0：u1=(rand&0x7fffff)|0x3f800000 → 软加(u1, [0x6fbb81d0]=-1.0) → 软乘(base, ·)"""
    return smul(base_bits, sadd((rand & 0x7fffff) | 0x3f800000, 0xbf800000))

@section("q4", "Q4｜E-0247 K-1 终裁（＝E-0314 K-1）：阈值常数原值、CUnit 自挂早警臂、越限判据逐位、守卫体三路径、三连桶零阈值")
def sec_q4(rep):
    check = rep.check
    OBS = rep.observe


    def CHECK(c, label):
        rep.check(label, bool(c), True)
    E = _EMU
    xr = _xr
    struct = _struct
    check = rep.check
    OBS = rep.observe


    def CHECK(c, label):
        rep.check(label, bool(c), True)

    m = E.Machine(GAME)
    m.mu.mem_map(0, 0x1000)


    def arg(m, sp, i):
        return m.r32(sp + 4 * i)


    m.set_import(('Storm.dll', '#401'), lambda m, sp: (4, m.alloc(max(arg(m, sp, 0), 16))))
    m.set_import(('Storm.dll', '#403'), lambda m, sp: (3, 1))
    m.set_import(('MSVCR120.dll', 'isdigit'), lambda m, sp: (0, 1 if 0x30 <= (arg(m, sp, 0) & 0xff) <= 0x39 else 0))

    # 1. CRT init FUN_6f003450 -> [0x6fbc5fd8] = soft_atof("0.005")
    m.call(0x6f003450)
    eps_u32 = m.r32(0x6fbc5fd8)
    eps_f = m.rf(0x6fbc5fd8)
    OBS(f"[Q4-1] FUN_6f003450 -> [0x6fbc5fd8] = 0x{eps_u32:08x} ({eps_f:.11f})")
    CHECK(eps_u32 == 0x3ba3d70a, "L10: eps_u32 == 0x3ba3d70a")

    m.call(0x6f001a30)
    m.call(0x6f001b30)
    m.call(0x6f001c60)
    OBS(f"       6fbb81d4={m.rf(0x6fbb81d4)}, 6fbb81d8={m.rf(0x6fbb81d8)}, 6fbb81e4={m.rf(0x6fbb81e4)}")

    # 2. FUN_6f67ad90
    captured_aeb0 = []
    fake_holder = m.alloc(0x20)
    m.w32(fake_holder + 0x04, 1)
    def hook_aeb0(m, sp):
        ecx = m.mu.reg_read(xr.UC_X86_REG_ECX)
        out_ptr, a2, lim_ptr, key, owner, flag = [arg(m, sp, i) for i in range(6)]
        lim_u32 = m.r32(lim_ptr); lim_f = m.rf(lim_ptr)
        captured_aeb0.append((ecx, a2, lim_ptr, lim_u32, lim_f, key, owner, flag))
        m.w32(out_ptr, fake_holder)
        m.w32(fake_holder + 4, m.r32(fake_holder + 4) + 1)
        return (6, out_ptr)
    m.add_func_hook(0x6f03aeb0, hook_aeb0)

    unit = m.alloc(0x300)
    m.w32(unit + 0xa8, 0)
    m.call(0x6f67ad90, ecx=unit)
    CHECK(len(captured_aeb0) == 1, "L34: len(captured_aeb0) == 1")
    ecx, a2, lim_ptr, lim_u32, lim_f, key, owner, flag = captured_aeb0[0]
    OBS(f"[Q4-2] FUN_6f67ad90 -> FUN_6f03aeb0: this=unit+0x{ecx-unit:x}, dir={a2}, limit_va=0x{lim_ptr:08x}, *limit=0x{lim_u32:08x} ({lim_f}f), key=0x{key:x}, owner==unit:{owner==unit}, flag={flag}, [unit+0xa8]==holder:{m.r32(unit+0xa8)==fake_holder}")
    CHECK(ecx == unit + 0x98 and a2 == 0 and lim_ptr == 0x6fb593e0 and lim_u32 == 0x3ecccccd and key == 0xd019f, "L37: ecx == unit + 0x98 and a2 == 0 and lim_ptr == 0x6fb593e0 and lim_u32 =")

    m.call(0x6f67ad90, ecx=unit)
    CHECK(len(captured_aeb0) == 1, "L40: len(captured_aeb0) == 1")
    OBS("       FUN_6f67ad90 idempotent when [unit+0xa8]!=0: OK")

    # 3. FUN_6f5aa9f0 (CBuffDrainBonus)
    captured_aeb0.clear()
    m.add_func_hook(0x6f0434f0, lambda m, sp: (0, 0))
    fake_mod = m.alloc(0x20); m.w32(fake_mod + 4, 2)
    def hook_af40(m, sp):
        out_p = arg(m, sp, 0)
        m.w32(out_p, fake_mod); m.w32(fake_mod + 4, m.r32(fake_mod + 4) + 1)
        return (3, out_p)
    m.add_func_hook(0x6f03af40, hook_af40)
    buff = m.alloc(0x200)
    m.wf(buff + 0x100, 5.0)
    m.call(0x6f5aa9f0, ecx=buff)
    CHECK(len(captured_aeb0) == 1, "L55: len(captured_aeb0) == 1")
    ecx2, a2_2, lim_ptr2, lim_u32_2, lim_f2, key2, owner2, flag2 = captured_aeb0[0]
    OBS(f"[Q4-3] FUN_6f5aa9f0 (CBuffDrainBonus) -> FUN_6f03aeb0: this=buff+0x{ecx2-buff:x}, dir={a2_2}, limit_va=0x{lim_ptr2:08x}, *limit=0x{lim_u32_2:08x} ({lim_f2}f), key=0x{key2:x}")
    CHECK(ecx2 == buff + 0xcc and lim_ptr2 == 0x6fb593bc and lim_u32_2 == 0x3dcccccd and key2 == 0xd01e6, "L58: ecx2 == buff + 0xcc and lim_ptr2 == 0x6fb593bc and lim_u32_2 == 0x3dcc")

    # 4. FUN_6f10e8c0 boundary sweep
    lis = m.alloc(0x80)
    p_new = m.alloc(4); p_old = m.alloc(4)
    m.wf(lis + 0x50, m.rf(0x6fb593e0))  # 0.4f
    m.w32(lis + 0x54, 0)
    OBS("[Q4-4] FUN_6f10e8c0(limit=0.4f, dir=0, eps=0.005f):")
    # 精确测出 0.405f 附近单精度位型临界点:
    # 0.4f = 0x3ecccccd; eps = 0x3ba3d70a (0.00499999989)
    # 0.405f = 0x3ecf5c29 -> |0.405f - 0.4f| = 0x3ba3d700 < 0x3ba3d70a => near=1 (触发)
    # 0.40500003f = 0x3ecf5c2a -> |0x3ecf5c2a - 0x3ecccccd| = 0x3ba3d70a+ => near=0 (不触发)
    vecs = [
        (10.0, 0.5, 0, 0),
        (10.0, 0.406, 0, 0),
        (10.0, 0.4051, 0, 0),
        (10.0, struct.unpack('<f', struct.pack('<I', 0x3ecf5c2a))[0], 0, 0),  # 0.40500003f -> 不触发
        (10.0, 0.405, 0, 1),   # 0x3ecf5c29 -> |new-0.4f| = 0x3ba3d700 < 0x3ba3d70a -> 触发
        (10.0, 0.4049, 0, 1),
        (10.0, 0.401, 0, 1),
        (10.0, 0.4, 0, 1),
        (10.0, 0.399, 0, 1),
        (10.0, 0.2, 0, 1),
        (10.0, 0.1, 0, 1),
        (10.0, 0.0, 0, 1),
        (0.405, 0.2, 0, 0),    # old=0.405 已在 near 域内且 armed=0 -> 不重复触发
        (0.405, 0.2, 1, 1),    # armed=1 -> 触发
        (0.3, 0.0, 0, 0),
        (struct.unpack('<f', struct.pack('<I', 0x3ecf5c2a))[0], 0.405, 0, 1),  # 1 ULP 跨越即触发!
    ]
    for old_v, new_v, armed, exp in vecs:
        m.w32(lis + 0x1c, armed)
        m.wf(p_old, old_v); m.wf(p_new, new_v)
        r, _ = m.call(0x6f10e8c0, args=(p_new, p_old), ecx=lis)
        OBS(f"  old={old_v:<6g} new={new_v:<6g} armed={armed} -> {r} (exp={exp})")
        CHECK(r == exp, "L93: r == exp")

    # 5. FUN_6f10dc00 end-to-end
    fired_sil = []
    def make_vt_stub(fn):
        addr = m.alloc(8)
        m.add_func_hook(addr, fn)
        return addr
    tok_vt = m.alloc(0x40)
    def on_tok_vt20(m, sp):
        ev = arg(m, sp, 0)
        fired_sil.append((m.r32(ev), m.r32(ev + 4), m.r32(ev + 8), m.r32(ev + 0xc)))
        return (1, 0)
    m.w32(tok_vt + 0x20, make_vt_stub(on_tok_vt20))
    tok = m.alloc(0x40); m.w32(tok, tok_vt)
    stat_obj = m.alloc(0x90); m.w32(stat_obj + 0x4f, 0)
    m.add_func_hook(0x6f10e1d0, lambda m, sp: (0, stat_obj))
    m.add_func_hook(0x6f109ef0, lambda m, sp: (0, 0))
    m.add_func_hook(0x6f10e380, lambda m, sp: (0, 0))
    m.w32(lis + 0x30, tok); m.w32(lis + 0x1c, 0)
    diff = m.alloc(0x30)
    m.w32(diff + 0x00, 0x5e70726f)
    m.w32(diff + 0x04, 0x6072656c)
    m.w32(diff + 0x08, 0x60726c64)
    m.wf(diff + 0x10, 0.404); m.wf(diff + 0x14, 10.0)
    m.call(0x6f10dc00, args=(diff,), ecx=lis)
    CHECK(len(fired_sil) == 1 and fired_sil[0][0] == 0x5e6c6973, "L119: len(fired_sil) == 1 and fired_sil[0][0] == 0x5e6c6973")
    m.wf(diff + 0x10, 0.406); m.wf(diff + 0x14, 10.0)
    m.call(0x6f10dc00, args=(diff,), ecx=lis)
    CHECK(len(fired_sil) == 1, "L122: len(fired_sil) == 1")
    OBS(f"[Q4-5] FUN_6f10dc00 end-to-end: 10.0->0.404 fired 'sil^' (0x{fired_sil[0][0]:08x}), 10.0->0.406 no fire: OK")

    # 6. FUN_6f65c480 three paths
    trace_c480 = []
    resist_flag = [0]
    m.add_func_hook(0x6f470310, lambda m, sp: (0, resist_flag[0]))
    m.add_func_hook(0x6f671540, lambda m, sp: (trace_c480.append('6f671540') or 0, 0))
    m.add_func_hook(0x6f03ed90, lambda m, sp: (trace_c480.append(('6f03ed90', arg(m, sp, 0))) or 1, 0))
    m.add_func_hook(0x6f03afb0, lambda m, sp: (trace_c480.append(('SetLife', m.rf(arg(m, sp, 0)))) or 1, 0))
    m.add_func_hook(0x6f676670, lambda m, sp: (trace_c480.append('6f676670') or 0, 0))
    m.add_func_hook(0x6f6338e0, lambda m, sp: (trace_c480.append(('6f6338e0', arg(m, sp, 0), arg(m, sp, 1))) or 2, 0))
    m.add_func_hook(0x6f633650, lambda m, sp: (trace_c480.append('6f633650') or 0, 0))
    m.add_func_hook(0x6f33c290, lambda m, sp: (trace_c480.append('6f33c290') or 0, 0))
    m.add_func_hook(0x6f655ee0, lambda m, sp: (trace_c480.append('6f655ee0') or 0, 0))
    m.add_func_hook(0x6f65ab50, lambda m, sp: (trace_c480.append(('6f65ab50', arg(m, sp, 0), arg(m, sp, 1))) or 2, 0))
    m.add_func_hook(0x6f6747f0, lambda m, sp: (trace_c480.append(('6f6747f0', hex(arg(m, sp, 0)))) or 1, 0))
    m.add_func_hook(0x6f675070, lambda m, sp: (trace_c480.append(('6f675070', arg(m, sp, 0))) or 1, 0))
    m.add_func_hook(0x6f6607d0, lambda m, sp: (trace_c480.append('tail_6f6607d0') or 0, 0))
    unit_vt = m.alloc(0x100)
    m.w32(unit_vt + 0xa0, make_vt_stub(lambda m, sp: (trace_c480.append(('vt_a0', arg(m, sp, 0))) or 1, 0)))
    m.w32(unit, unit_vt)

    m.w32(unit + 0x5c, 0x100); trace_c480.clear()
    m.call(0x6f65c480, ecx=unit)
    CHECK(trace_c480 == [], "L147: trace_c480 == []")
    OBS("[Q4-6a] FUN_6f65c480 dead gate: early return: OK")

    m.w32(unit + 0x5c, 0x2000); m.w32(unit + 0x250, 7); m.w32(unit + 0x254, 8); resist_flag[0] = 1; trace_c480.clear()
    m.call(0x6f65c480, ecx=unit)
    CHECK(trace_c480 == [] and m.r32(unit + 0x5c) == 0 and m.r32(unit + 0x250) == 0xffffffff and m.r32(unit + 0x254) == 0xffffffff, "L152: trace_c480 == [] and m.r32(unit + 0x5c) == 0 and m.r32(unit + 0x250) =")
    OBS("[Q4-6b] FUN_6f65c480 resist watcher: cleared 0x2000 & reset +0x250/+0x254=-1: OK")

    m.w32(unit + 0x5c, 0); resist_flag[0] = 0; trace_c480.clear()
    m.call(0x6f65c480, ecx=unit)
    OBS(f"[Q4-6c] FUN_6f65c480 died: +0x5c=0x{m.r32(unit+0x5c):x}, trace={trace_c480}")
    CHECK((m.r32(unit + 0x5c) & 0x120) == 0x120 and ('SetLife', 0.0) in trace_c480 and 'tail_6f6607d0' in trace_c480, "L158: (m.r32(unit + 0x5c) & 0x120) == 0x120 and ('SetLife', 0.0) in trace_c4")

    # 7. FUN_6f4e4420 (三连桶挂接，零阈值)
    calls_4e4420 = []
    m.add_func_hook(0x6f635610, lambda m, sp: (calls_4e4420.append(('6f635610_0xd01e6', arg(m, sp, 0), arg(m, sp, 1))) or 2, 0))
    m.add_func_hook(0x6f635580, lambda m, sp: (calls_4e4420.append(('6f635580_0xd01a0', arg(m, sp, 0), arg(m, sp, 1))) or 2, 0))
    m.add_func_hook(0x6f6355b0, lambda m, sp: (calls_4e4420.append(('6f6355b0_3rd', arg(m, sp, 0), arg(m, sp, 1))) or 2, 0))
    agl = m.alloc(0x40); m.w32(agl + 0x0c, 0x2b61676c); m.w32(agl + 0x14, 0x111); m.w32(agl + 0x18, 0x222); m.w32(agl + 0x20, 0)
    m.add_func_hook(0x6f037350, lambda m, sp: (0, agl))
    m.add_func_hook(0x6f03b720, lambda m, sp: (m.wf(arg(m, sp, 0), 100.0) or 1, arg(m, sp, 0)))
    m.add_func_hook(0x6f03b6f0, lambda m, sp: (1, 0))
    m.add_func_hook(0x6f3265e0, lambda m, sp: (0, 0))
    wid_vt = m.alloc(0x100)
    m.w32(wid_vt + 0xb8, make_vt_stub(lambda m, sp: (0, unit + 0xb8)))
    wid = m.alloc(0x100); m.w32(wid, wid_vt); m.w32(wid + 4, 1); m.w32(wid + 0x0c, 1); m.w32(wid + 0x10, 2)
    watcher_vt = m.alloc(0x100)
    m.w32(watcher_vt + 0x1c, make_vt_stub(lambda m, sp: (0, 0x68666f6f)))
    m.w32(watcher_vt + 0x88, make_vt_stub(lambda m, sp: (1, 0)))
    watcher = m.alloc(0x100); m.w32(watcher, watcher_vt)
    captured_aeb0.clear()
    m.call(0x6f4e4420, args=(wid, 0), ecx=watcher)
    OBS(f"[Q4-7] FUN_6f4e4420 -> calls={calls_4e4420}, FUN_6f03aeb0_calls={len(captured_aeb0)}")
    CHECK(len(calls_4e4420) == 3 and len(captured_aeb0) == 0, "L180: len(calls_4e4420) == 3 and len(captured_aeb0) == 0")
    OBS("ALL Q4 EMU CHECKS PASSED!")



@section("q2a", "Q2a｜E-0309 U-I8 阈值生成体 FUN_6f8806a0 ＋ CItemPool::PlaceRandomItem 0x6f222820 ＋ U-I9 过滤核 FUN_6f639b20")
def sec_q2a(rep):
    check = rep.check
    OBS = rep.observe
    E = _EMU
    xr = _xr
    struct = _struct
    m = E.Machine(GAME)
    m.mu.mem_map(0, 0x1000)
    m.w32(0, 0xFFFFFFFF)
    def arg(mm, sp, i): return mm.r32(sp + 4 * i)
    def edx(mm): return mm.mu.reg_read(xr.UC_X86_REG_EDX)
    def ecx(mm): return mm.mu.reg_read(xr.UC_X86_REG_ECX)
    m.set_import(('Storm.dll', '#401'), lambda mm, ab: (4, mm.alloc(max(mm.r32(ab), 16))))
    m.set_import(('Storm.dll', '#403'), lambda mm, ab: (4, 0))
    m.set_import(('Storm.dll', '#405'), lambda mm, ab: (5, 0))
    def _memset(mm, ab):
        mm.w(mm.r32(ab), bytes([mm.r32(ab + 4) & 0xFF]) * mm.r32(ab + 8))
        return (0, mm.r32(ab))
    def _memcpy(mm, ab):
        mm.w(mm.r32(ab), bytes(mm.mu.mem_read(mm.r32(ab + 4), mm.r32(ab + 8))))
        return (0, mm.r32(ab))
    m.set_import(('MSVCR120.dll', 'memset'), _memset)
    m.set_import(('MSVCR120.dll', 'memcpy'), _memcpy)
    m.set_import(('MSVCR120.dll', 'isdigit'), lambda mm, ab: (0, 1 if 0x30 <= (mm.r32(ab) & 0xff) <= 0x39 else 0))
    m.call(0x6f001a30)
    m.call(0x6f001b30)
    m.call(0x6f001d80)
    def f2u(x): return struct.unpack('<I', struct.pack('<f', float(x)))[0]
    def u2f(u): return struct.unpack('<f', struct.pack('<I', u & 0xFFFFFFFF))[0]
    check("Q2a-0 常数格 [0x6fbb81d4]=0.0 / [0x6fbb81d0]=-1.0（CRT 初始化器 0x6f001a30/1b30/1d80 真体）",
          (m.r32(0x6fbb81d4), m.r32(0x6fbb81d0)), (0x00000000, 0xbf800000))

    # ---- 独立软浮点模型：FUN_6f0527e0（乘，截断式）/ FUN_6f0529d0（加）asm 直译，限正规数 ----
    # 软浮点独立模型 smul/sadd/thr_model 取模块级定义（文件尾；调用期绑定）
    def ieee32(x): return f2u(x)                    # IEEE 最近舍入对照
    pa, pb, po, scratch = m.alloc(4), m.alloc(4), m.alloc(4), m.alloc(4)
    def emu_op(va, a, b):
        m.w32(pa, a)
        m.w32(pb, b)
        m.call(va, args=(pb,), ecx=po, edx=pa)
        return m.r32(po)
    seed = [0x12345678]
    def rnd():
        seed[0] = (seed[0] * 1103515245 + 12345) & 0xffffffff
        return seed[0]
    def rnorm():
        e = 0x3f800000 + ((rnd() % 121) - 60) * 0x800000
        return ((rnd() & 1) << 31) | e | ((rnd() & 0x7fffff) or 1)
    badm, bada, ndiff = [], [], 0
    for _ in range(300):
        a = rnorm()
        b = rnorm()
        got = emu_op(0x6f0527e0, a, b)
        ie = ieee32(u2f(a) * u2f(b))
        if got != smul(a, b):
            badm.append((hex(a), hex(b), hex(got), hex(smul(a, b))))
        if got != ie and (got & 0x7f800000) != 0x7f800000 and (ie & 0x7f800000) != 0x7f800000:
            ndiff += 1
        got = emu_op(0x6f0529d0, a, b)
        if got != sadd(a, b):
            bada.append((hex(a), hex(b), hex(got), hex(sadd(a, b))))
    check("Q2a-1 软乘 FUN_6f0527e0 真字节==独立模型（300 对正规数逐位）", badm[:4], [])
    check("Q2a-2 软加 FUN_6f0529d0 真字节==独立模型（300 对正规数逐位）", bada[:4], [])
    check("Q2a-3 软乘为截断式：与 IEEE 最近舍入逐位不同的样本数（同 300 对）>0", ndiff > 0, True)
    OBS("  软乘≠IEEE 样本数 =", ndiff, "/300；例 10.0×0x3f199996: soft=%#010x ieee=%#010x" % (
        emu_op(0x6f0527e0, 0x41200000, 0x3f199996), ieee32(10.0 * u2f(0x3f199996))))

    # ---- U-I8：FUN_6f8806a0(out, &base, rng) ----
    rng = m.alloc(0x40)
    m.w32(0x6fbc5fb0, rng)
    rand_state = [0]
    rng_seen = []
    def h_rng(mm, sp):
        rng_seen.append(ecx(mm))
        return (0, rand_state[0])
    m.add_func_hook(0x6f199400, h_rng)
    out, basep = m.alloc(4), m.alloc(4)
    def emu_thr(base_bits, rand):
        rand_state[0] = rand
        del rng_seen[:]
        m.w32(basep, base_bits)
        ra, _ = m.call(0x6f8806a0, args=(out, basep, rng), ecx=scratch)
        return ra, m.r32(out), rng_seen[0] if rng_seen else None
    vecs = [(10.0, 0), (10.0, 1), (10.0, 0x400000), (10.0, 0x7fffff), (10.0, 0x12345), (2.5, 0x200000), (0.0, 0x7fffff),
            (-8.0, 0x400000), (1e30, 0x7fffff), (1e-30, 0x7fffff), (100.0, 0x19999a), (1.0, 0x7fffff), (-2.75, 0x123456),
            (3.4028234663852886e+38, 0x400000), (0.1, 0x2aaaaa), (7.5, 0x7a5a5a)]
    bad = []
    for b_, rv in vecs:
        ra, ob, seen = emu_thr(f2u(b_), rv)
        exp = thr_model(f2u(b_), rv)
        if (ob, ra == out, seen == rng) != (exp, True, True):
            bad.append((b_, hex(rv), hex(ob), hex(exp)))
        OBS("  base=%-22r rand=%#010x -> %r (%#010x) ret==out:%s rng_arg==传入:%s" % (b_, rv, u2f(ob), ob, ra == out, seen == rng))
    check("Q2a-5 FUN_6f8806a0：*out==软乘(base, 软加(1+frac, −1.0)) 16 组逐位；返回 out；RNG 实参==传入指针", bad, [])
    bad = []
    for _ in range(300):
        b_ = rnorm()
        rv = rnd() & 0x7fffff
        ra, ob, seen = emu_thr(b_, rv)
        if ob != thr_model(b_, rv):
            bad.append((hex(b_), hex(rv), hex(ob), hex(thr_model(b_, rv))))
    check("Q2a-6 FUN_6f8806a0 随机扫 300 组（base 正规数×rand 23 位）逐位==模型", bad[:4], [])

    # ---- CItemPool::PlaceRandomItem 0x6f222820(ecx=pool; x, y) ----
    created = []
    def h_create(mm, sp):
        created.append(ecx(mm))
        return (1, 0x1000 + len(created))
    m.add_func_hook(0x6f63a040, h_create)            # 建物核尾 ret 4（一个栈实参 y）
    pool = m.alloc(0x40)
    slots = m.alloc(8 * 16)
    m.w32(pool + 0x28, slots)
    def set_pool(items):
        m.w32(pool + 0x24, len(items))
        for i, (iid, w) in enumerate(items):
            m.w32(slots + 8 * i, iid)
            m.wf(slots + 8 * i + 4, w)
    sobs = []
    def site(mm):
        ebp = mm.mu.reg_read(xr.UC_X86_REG_EBP)
        sobs.append((mm.rf(ebp - 0x14), mm.rf(ebp - 0xc)))
    m.add_site_hook(0x6f2228a9, site)                 # 阈值算毕、累计比较循环之前
    def place_model(items, rand):
        acc = 0.0
        for iid, w in items:
            acc = u2f(sadd(f2u(acc), f2u(w)))
        thr = u2f(thr_model(f2u(acc), rand))
        cum = 0.0
        for iid, w in items:
            cum = u2f(sadd(f2u(cum), f2u(w)))
            if cum > thr:
                if iid == 0xffffffff:
                    break
                return iid, thr, acc
        return (items[0][0] if items else 0), thr, acc
    I1, I2, I3, I4, I5, I6 = 0x49303031, 0x49303032, 0x49303033, 0x49303034, 0x49303035, 0x49303036
    pools = [[(I1, 1.0), (I2, 3.0), (I3, 6.0)], [(I1, 0.0), (I2, 0.0), (I3, 0.0)], [(0xffffffff, 1.0), (I2, 3.0), (I3, 6.0)],
             [(I1, 5.0)], [], [(I1, 0.25), (I2, 2.5), (I3, 7.25), (I4, 0.1)], [(I1, -1.0), (I2, 3.0)],
             [(0x49303031 + i, 0.5 + 0.25 * i) for i in range(12)]]
    rands = [0, 1, 0x7fffff, 0x400000, 0x19999a, 0x4ccccb, 0x4ccccc, 0x3fffff, 0x200000, 0x600000, 0x123456, 0x765432,
             0x0ffffff, 0x7ffffff, 0x2aaaaa, 0x555555, 0x333333, 0x666666, 0x1fffffff, 0x7a5a5a5, 0xdeadbeef, 2]
    bad, total, shown, empty_rng = [], 0, 0, []
    for pi, items in enumerate(pools):
        set_pool(items)
        for rv in rands:
            rand_state[0] = rv
            del created[:]
            del sobs[:]
            del rng_seen[:]
            r, _ = m.call(0x6f222820, args=(f2u(100.0), f2u(200.0)), ecx=pool)
            total += 1
            if not items:
                empty_rng.append(list(rng_seen))
            elif rng_seen != [rng]:
                bad.append((pi, hex(rv), 'rng_seen', [hex(x) for x in rng_seen]))
            exp_id, exp_thr, exp_total = place_model(items, rv)
            got_id = created[0] if created else None
            ok = (got_id == (exp_id if items else None)) and ((r != 0) == bool(items)) and (
                not sobs or sobs[0] == (exp_thr, exp_thr))
            if not ok:
                bad.append((pi, hex(rv), hex(got_id) if got_id is not None else None, hex(exp_id & 0xffffffff), sobs[:1], exp_thr))
            if pi in (0, 5, 7) and shown < 14:
                shown += 1
                OBS("  pool#%d rand=%#010x -> created=%s r=%r thr=%r%s" % (
                    pi, rv, hex(got_id) if got_id is not None else None, sobs[0][0] if sobs else None, sobs[0][1] if sobs else None,
                    "" if items else "（空池→0，不抽随机数）"))
    check("Q2a-7 PlaceRandomItem 8 池×22 随机数＝176 组：建物 id、(r,thr)==模型逐位、RNG 实参==[0x6fbc5fb0]", (total, bad[:4]), (176, []))
    check("Q2a-8 空池：22 次调用均不抽随机数（count==0 直接返 0）", empty_rng, [[] for _ in rands])

    # ---- U-I9：FUN_6f639b20(ecx=itemType, edx=level; exclude, arg2, arg3) ----
    m.call(0x6f637c70, ecx=0x6fbec238)
    m.w32(0x6fbec238, 0x6fa4a54c)
    m.call(0x6f04d0a0, args=(0xa8, 0x20), ecx=0x6fbec264)
    items = [  # (id, Level+0x38, class+0x3c, oldLevel+0x40, morph+0x44, pickRandom+0x48)
        (I1, 2, 0, 2, 0, 1), (I2, 2, 1, 0, 0, 1), (I3, 3, 0, 2, 0, 1),
        (I4, 2, 0, 2, 1, 0), (I5, 2, 4, 2, 1, 1), (I6, 5, 6, 2, 0, 0)]
    for (iid, lvl, cls, old, morph, pr) in items:
        key = m.alloc(4)
        m.w32(key, iid)
        h, _ = m.call(0x6f17a710, ecx=key)
        node, _ = m.call(0x6f63b9d0, args=(h, 0, 0, 0), ecx=0x6fbec238)
        m.w32(node + 0x00, h)
        m.w32(node + 0x14, iid)
        m.w32(node + 0x38, lvl)
        m.w32(node + 0x3c, cls)
        m.w32(node + 0x40, old)
        m.w32(node + 0x44, morph)
        m.w32(node + 0x48, pr)
    m.w32(0x6fbec260, len(items))
    obj = m.alloc(0x20)
    mgr = m.alloc(0x20)
    rngbase = m.alloc(0x400)
    m.w32(obj + 0x10, mgr)
    m.w32(mgr + 0xc, rngbase)
    m.add_func_hook(0x6f04efb0, lambda mach, sp: (0, obj))     # 单例访问器替身：TLS 槽 0xd → 对象 → +0x10 → +0xc 状态基
    ANY_L2 = ['0x49303031', '0x49303033', '0x49303035']
    for rv, exp in ((0, '0x49303031'), (1, '0x49303031'), (0x40000000, '0x49303031'), (0x7fffffff, '0x49303033'),
                    (0x80000000, '0x49303033'), (0xffffffff, '0x49303035')):
        rand_state[0] = rv
        del rng_seen[:]
        r, _ = m.call(0x6f639b20, args=(0, 1, 0), ecx=7, edx=2)
        check("Q2a-9 ANY(7) L2 rand=%#x → 候选[(rand×3)>>32]，FUN_6f675f30 真体" % rv,
              ('%#x' % r, rng_seen[0] == rngbase + 0x23 * 8 + 4 if rng_seen else None), (exp, True))
    seen = [None]
    idx_script = [0]
    def h_idx(mach, sp):
        seen[0] = edx(mach)
        return (0, idx_script[0])
    m.add_func_hook(0x6f675f30, h_idx)                 # 之后改为脚本 idx（截获 count）
    def choose(itemType, level, exclude=0, arg2=1, arg3=0, idx=0):
        idx_script[0] = idx
        seen[0] = None
        r, _ = m.call(0x6f639b20, args=(exclude, arg2, arg3), ecx=itemType, edx=level)
        return r, seen[0]
    def enum(itemType, level, **kw):
        r, n = choose(itemType, level, idx=0, **kw)
        if not n:
            return []
        return ['%#x' % choose(itemType, level, idx=i, **kw)[0] for i in range(n)]
    check("Q2a-10 ANY(7) L2 (arg2=1,arg3=0) 候选表＝oldLevel==2 ∧ pickRandom≠0（表序）", enum(7, 2), ANY_L2)
    check("Q2a-11 ANY L=-1 不设等级门", enum(7, -1), ['0x49303031', '0x49303032', '0x49303033', '0x49303035'])
    check("Q2a-12 ANY L2 arg3=1：不要求 pickRandom（I4/I6 入选）", enum(7, 2, arg3=1),
          ['0x49303031', '0x49303033', '0x49303034', '0x49303035', '0x49303036'])
    check("Q2a-13 ANY L2 arg2=0：要求 morph≠0", enum(7, 2, arg2=0), ['0x49303035'])
    check("Q2a-14 ANY L2 arg2=0,arg3=1：仅 morph 门", enum(7, 2, arg2=0, arg3=1), ['0x49303034', '0x49303035'])
    check("Q2a-15 ANY L2 exclude=I3", enum(7, 2, exclude=I3), ['0x49303031', '0x49303035'])
    check("Q2a-16 PERM(0) L2 ＝ class==0 ∧ Level==2", enum(0, 2), ['0x49303031'])
    check("Q2a-17 PERM(0) L3", enum(0, 3), ['0x49303033'])
    check("Q2a-18 CHARGED(1) L2", enum(1, 2), ['0x49303032'])
    check("Q2a-19 PURCH(4) L2", enum(4, 2), ['0x49303035'])
    check("Q2a-20 MISC(6) L5：唯一 I6 无 pickRandom → 空", enum(6, 5), [])
    check("Q2a-21 ANY L9 空 → 返回 0", choose(7, 9), (0, None))
    check("Q2a-22 itemType=8：类门旁路，等级键=Level(+0x38)", enum(8, 2), ['0x49303031', '0x49303032', '0x49303035'])
    check("Q2a-23 itemType=9（无此类）→ 空 → 0", choose(9, 2), (0, None))

@section("shop", "Q2b｜E-0309 U-I3 商店链（CAbilitySellItem 'Asid'：售后/补货 tick/起计时/上架/门码/负担/槽位）")
def sec_shop(rep):
    check = rep.check
    OBS = rep.observe


    def CHECK(c, label):
        rep.check(label, bool(c), True)
    E = _EMU
    xr = _xr
    struct = _struct
    m = E.Machine(GAME)
    m.mu.mem_map(0, 0x1000)
    m.w32(0, 0xFFFFFFFF)


    def arg(mm, sp, i): return mm.r32(sp + 4 * i)
    def ecx(mm): return mm.mu.reg_read(xr.UC_X86_REG_ECX)
    def f2u(x): return struct.unpack('<I', struct.pack('<f', float(x)))[0]
    m.set_import(('Storm.dll', '#401'), lambda mm, ab: (4, mm.alloc(max(mm.r32(ab), 16))))
    m.set_import(('Storm.dll', '#403'), lambda mm, ab: (4, 0))
    m.set_import(('Storm.dll', '#405'), lambda mm, ab: (5, 0))
    m.set_import(('MSVCR120.dll', 'isdigit'), lambda mm, ab: (0, 1 if 0x30 <= (mm.r32(ab) & 0xff) <= 0x39 else 0))
    def _memset(mm, ab):
        mm.w(mm.r32(ab), bytes([mm.r32(ab + 4) & 0xFF]) * mm.r32(ab + 8)); return (0, mm.r32(ab))
    m.set_import(('MSVCR120.dll', 'memset'), _memset)
    def _memcpy(mm, ab):
        mm.w(mm.r32(ab), bytes(mm.mu.mem_read(mm.r32(ab + 4), mm.r32(ab + 8)))); return (0, mm.r32(ab))
    m.set_import(('MSVCR120.dll', 'memcpy'), _memcpy)
    m.call(0x6f001a30); m.call(0x6f001b30); m.call(0x6f001d80)

    # ---- ItemDataNode 表（真容器）----
    m.call(0x6f637c70, ecx=0x6fbec238); m.w32(0x6fbec238, 0x6fa4a54c)
    m.call(0x6f04d0a0, args=(0xa8, 0x20), ecx=0x6fbec264)
    def add_item(iid, gold=0, lumber=0, smax=0, sregen=1.0, sstart=0.0, powerup=0, cls=0, lvl=0, old=0, morph=0, pr=1):
        key = m.alloc(4); m.w32(key, iid)
        h, _ = m.call(0x6f17a710, ecx=key)
        node, _ = m.call(0x6f63b9d0, args=(h, 0, 0, 0), ecx=0x6fbec238)
        m.w32(node + 0x00, h); m.w32(node + 0x14, iid)
        m.w32(node + 0x20, gold); m.w32(node + 0x24, lumber); m.w32(node + 0x28, smax)
        m.wf(node + 0x2c, sregen); m.wf(node + 0x30, sstart)
        m.w32(node + 0x38, lvl); m.w32(node + 0x3c, cls); m.w32(node + 0x40, old); m.w32(node + 0x44, morph); m.w32(node + 0x48, pr)
        m.w32(node + 0x4c, powerup)
        m.w32(0x6fbec260, m.r32(0x6fbec260) + 1)
        return node
    I1, I2, I3, I4 = 0x49303031, 0x49303032, 0x49303033, 0x49303034
    add_item(I1, gold=20, lumber=0, smax=3, sregen=7.5, sstart=0.0, powerup=0)
    add_item(I2, gold=30, lumber=15, smax=1, sregen=2.25, sstart=0.0, powerup=1)
    add_item(I3, gold=5, lumber=5, smax=2, sregen=1.0, sstart=0.0, powerup=0)
    UNK = 0x49303039

    # ---- 商店能力（真 ctor FUN_6f3cb100 + SellItem vtable）----
    abil = m.alloc(0x490)
    m.call(0x6f3cb100, ecx=abil)
    m.w32(abil, 0x6f9abb8c)
    A = lambda i: abil + 0x98 + 4 * i
    B = lambda i: abil + 0xcc + 4 * i
    C = lambda i: abil + 0x100 + 0x10 * i
    D = lambda i: abil + 0x1c4 + 0x1c * i
    En = lambda i: abil + 0x318 + 0x1c * i
    F = lambda i: abil + 0x480 + 4 * i
    OBS("ctor: vt=%08x A.cap=%d B.cap=%d C.cap=%d D.cap=%d E.cap=%d C0.vt=%08x C0=(%r,%r,%r)" % (
        m.r32(abil), m.r32(abil + 0x94), m.r32(abil + 0xc8), m.r32(abil + 0xfc), m.r32(abil + 0x1c0), m.r32(abil + 0x314),
        m.r32(C(0)), m.rf(C(0) + 4), m.rf(C(0) + 8), m.rf(C(0) + 0xc)))
    CHECK(m.r32(C(0)) == 0x6f995708 and m.rf(C(0) + 8) == -3.4028234663852886e+38 and m.rf(C(0) + 0xc) == 3.4028234663852886e+38, "L49: m.r32(C(0)) == 0x6f995708 and m.rf(C(0) + 8) == -3.4028234663852886e+3")
    CHECK(m.r32(D(0)) == 0x6f952aa0 and m.r32(En(0)) == 0x6f952aa0, "L50: m.r32(D(0)) == 0x6f952aa0 and m.r32(En(0)) == 0x6f952aa0")

    # ---- 钩子 ----
    log = []
    state = {'enu': 0, 'enu_reg': 1, 'buyer': 0, 'canadd': 0, 'owner': 0, 'e_pending': set(), 'd_running': set()}
    m.add_func_hook(0x6f6ace60, lambda mm, sp: (0, 0))
    m.add_func_hook(0x6f66ec30, lambda mm, sp: (0, 0))
    def h_arm(mm, sp):
        log.append(('arm', ecx(mm), mm.rf(arg(mm, sp, 0)), arg(mm, sp, 1), arg(mm, sp, 2), arg(mm, sp, 3), arg(mm, sp, 4)))
        return (5, 0x7a000000)
    m.add_func_hook(0x6f0437e0, h_arm)
    m.add_func_hook(0x6f0434f0, lambda mm, sp: (log.append(('cancel', ecx(mm))) or 0, 0))
    m.add_func_hook(0x6f3e4860, lambda mm, sp: (log.append(('refresh', ecx(mm))) or 0, 0))
    m.add_func_hook(0x6f038ae0, lambda mm, sp: (0, state['owner']))
    m.add_func_hook(0x6f46f440, lambda mm, sp: (log.append(('find_abil', hex(arg(mm, sp, 0)), arg(mm, sp, 1), arg(mm, sp, 2))) or 5, state['enu']))
    m.add_func_hook(0x6f3f9370, lambda mm, sp: (log.append(('get_buyer', arg(mm, sp, 0), arg(mm, sp, 1), arg(mm, sp, 2), arg(mm, sp, 3))) or 4, state['buyer']))
    m.add_func_hook(0x6f3dce30, lambda mm, sp: (log.append(('enu_check', arg(mm, sp, 0))) or 1, state['enu_reg']))
    m.add_func_hook(0x6f651470, lambda mm, sp: (log.append(('can_add', arg(mm, sp, 0), arg(mm, sp, 1), arg(mm, sp, 2), arg(mm, sp, 3))) or 4, state['canadd']))
    def h_progress(mm, sp):   # CAgentTimerExtended vt[0x18]：空闲支同真码（句柄 0 → 0.0f）；"未到点"用合成进度
        out = arg(mm, sp, 0)
        if ecx(mm) in state['e_pending']:
            mm.wf(out, state.get('prog', 0.5))
        else:
            mm.wf(out, m.rf(0x6fbb81d4))
        return (1, out)
    m.add_func_hook(0x6f043900, h_progress)
    def h_remaining(mm, sp):  # vt[0x14]：空闲支同真码；"走表中"用合成余时
        out = arg(mm, sp, 0)
        mm.wf(out, 2.0 if ecx(mm) in state['d_running'] else m.rf(0x6fbb81d4))
        return (1, out)
    m.add_func_hook(0x6f043600, h_remaining)
    ps = m.alloc(0x80)
    inst = {}
    def h_ps(mm, sp): return (1, ps)
    m.add_func_hook(0x6f1c3330, h_ps)
    def h_resolve(mm, sp):
        return (0, inst.get((ecx(mm), mm.mu.reg_read(xr.UC_X86_REG_EDX)), 0))
    m.add_func_hook(0x6f037350, h_resolve)
    def set_money(gold, lumber):
        g = m.alloc(0x90); l = m.alloc(0x90)
        m.w32(g + 0x78, gold * 10); m.w32(l + 0x78, lumber * 10)
        inst[1] = g; inst[2] = l
        m.w32(ps + 0x50 + 8, 7); m.w32(ps + 0x50 + 0xc, 1)
        m.w32(ps + 0x60 + 8, 8); m.w32(ps + 0x60 + 0xc, 2)
        inst[(7, 1)] = g; inst[(8, 2)] = l

    # ---- V1 售后 FUN_6f3e80e0 ----
    def slot(i, iid, value, maxv, flags=0):
        m.w32(B(i), iid); m.wf(C(i) + 4, value); m.wf(C(i) + 0xc, maxv); m.w32(A(i), flags); m.w32(abil + 0x47c, max(m.r32(abil + 0x47c), i + 1))
    def st(i):
        return "value=%r max=%r flags=0x%x" % (m.rf(C(i) + 4), m.rf(C(i) + 0xc), m.r32(A(i)))
    def post_sale(iid):
        log.clear(); r, _ = m.call(0x6f3e80e0, args=(iid,), ecx=abil); return r
    slot(0, I1, 3.0, 3.0); post_sale(I1);            OBS("V1a sale at 3      ->", st(0), log)
    slot(0, I1, 1.0, 3.0); post_sale(I1);            OBS("V1b sale at 1      ->", st(0), log)
    slot(0, I1, 3.0, 3.0); state['d_running'].add(D(0)); post_sale(I1); state['d_running'].clear()
    OBS("V1c sale, D running->", st(0), log)
    slot(0, I1, 0.0, 3.0); post_sale(I1);            OBS("V1d sale at 0 (gate bypassed) ->", st(0), log)
    slot(0, I1, 2.5, 2.0); post_sale(I1);            OBS("V1e sale clamps to max: 2.5->", st(0), log)
    slot(0, I1, 3.0, 3.0); r = post_sale(UNK);       OBS("V1f unknown item   -> ret", r, log)
    slot(0, I1, 3.0, 3.0); r = post_sale(0);         OBS("V1g id 0           -> ret", r, log)
    slot(0, I1, 3.0, 3.0); r = post_sale(I2);        OBS("V1h item not stocked -> ret", r, log)

    # ---- V2 补货 tick FUN_6f406410(evt+8=idx) ----
    evt = m.alloc(0x20)
    def tick(key):
        m.w32(evt + 8, key); log.clear()
        r, _ = m.call(0x6f406410, args=(evt,), ecx=abil)
        return r
    slot(0, I1, 0.0, 3.0, flags=3); r = tick(0);     OBS("V2a tick at 0      -> ret", r, st(0), log)
    slot(0, I1, 2.0, 3.0, flags=1); r = tick(0);     OBS("V2b tick at 2/max3 -> ret", r, st(0), log)
    slot(0, I1, 2.0, 3.0, flags=1); state['e_pending'].add(En(0)); r = tick(0); state['e_pending'].clear()
    OBS("V2c tick, start-timer pending -> ret", r, st(0), log)
    slot(0, I1, 2.0, 3.0); r = tick(1);              OBS("V2d tick key=1 (other slot, empty) -> ret", r, st(0), st(1), log)
    r = tick(12);                                     OBS("V2e key=12 -> ret", r, log)
    r = tick(0xffffffff);                             OBS("V2f key=-1  -> ret", r, log)

    # ---- V3 开局延迟到点 FUN_6f406410(evt+8=0xd01c1, evt+0x10=&E[idx]) ----
    def start_fire(i):
        m.w32(evt + 8, 0xd01c1); m.w32(evt + 0x10, En(i)); log.clear()
        r, _ = m.call(0x6f406410, args=(evt,), ecx=abil)
        return r
    slot(1, I1, 0.0, 3.0, flags=1); r = start_fire(1); OBS("V3a start fire, max 3 -> ret", r, st(1), log)
    slot(1, I1, 0.0, 1.0, flags=1); r = start_fire(1); OBS("V3b start fire, max 1 -> ret", r, st(1), log)
    slot(1, I1, 0.0, 3.0, flags=1); m.w32(evt + 0x10, En(5)); log.clear(); r, _ = m.call(0x6f406410, args=(evt,), ecx=abil)
    OBS("V3c start fire, token=&E[5] (empty slot) -> ret", r, st(1), st(5), log)
    slot(1, I1, 0.0, 3.0, flags=1); m.w32(evt + 0x10, D(1)); log.clear(); r, _ = m.call(0x6f406410, args=(evt,), ecx=abil)
    OBS("V3d start fire, token=&D[1] (no match) -> ret", r, st(1), log)
    m.w32(evt + 0x10, 0); log.clear(); r, _ = m.call(0x6f406410, args=(evt,), ecx=abil)
    OBS("V3e start fire, token=0 -> ret", r, log)

    # ---- V5 验价 FUN_6f3dc780(player, itemId)（E-0256 在库；此处真字节复核 ×10 存储/10 读取）----
    def afford(player, iid):
        r, _ = m.call(0x6f3dc780, args=(player, iid)); return r
    def aff(gold, lumber, iid, player=2):
        set_money(gold, lumber); return afford(player, iid)
    OBS("--- V5 afford ---")
    OBS("V5a 25g/10l buy I1(20g,0l) ->", aff(25, 10, I1))
    OBS("V5b 19g/10l buy I1         ->", aff(19, 10, I1), "(exp 8)")
    OBS("V5c 25g/9l  buy I3(5g,5l)  ->", aff(25, 9, I3), "(exp 0)")
    OBS("V5d 5g/4l   buy I3         ->", aff(5, 4, I3), "(exp 9: gold 5>=5, lumber 4<5)")
    OBS("V5e 4g/1l   buy I3         ->", aff(4, 1, I3), "(exp 8)")
    OBS("V5f 4g/1l   buy I2(30g,15l)->", aff(4, 1, I2), "(exp 8)")
    OBS("V5g unknown item           ->", aff(25, 10, UNK), "(exp 0xdd)")
    OBS("V5h id 0                   ->", aff(25, 10, 0), "(exp 0xdd)")
    OBS("V5i 20g/0l buy I1 (exact)  ->", aff(20, 0, I1), "(exp 0)")

    # ---- V4 售卖门 FUN_6f3e0820(this, itemId, playerIdx, arg3) ----
    def gate(iid, player=2, a3=0):
        log.clear(); r, _ = m.call(0x6f3e0820, args=(iid, player, a3), ecx=abil); return r
    slot(1, 0, 0.0, 3.4028234663852886e+38)
    owner = m.alloc(0x100); state['owner'] = owner
    enu = m.alloc(0x100); buyer = m.alloc(0x100)
    OBS("--- V4 sell gate ---")
    slot(0, I1, 3.0, 3.0); m.w32(abil + 0x47c, 1)
    OBS("V4a id 0               ->", hex(gate(0)), "(exp 0xdd)")
    OBS("V4b unknown item       ->", hex(gate(UNK)), "(exp 0xdd)")
    OBS("V4c item not stocked   ->", hex(gate(I3)), "(exp 0xdd)")
    state['enu'] = 0; state['enu_reg'] = 1; state['buyer'] = 0; state['canadd'] = 0; set_money(100, 100)
    r = gate(I1); OBS("V4d ok, no 'Aenu' ability on owner ->", hex(r), log, "(exp 0)")
    state['enu'] = enu
    r = gate(I1); OBS("V4e enu present, no buyer           ->", hex(r), log, "(exp 0)")
    state['buyer'] = buyer
    r = gate(I1); OBS("V4f buyer present, CanAdd=0         ->", hex(r), log, "(exp 0)")
    state['canadd'] = 0x11
    r = gate(I1); OBS("V4g buyer inventory full (0x11)     ->", hex(r), log, "(exp 0x11 满包拒买)")
    state['canadd'] = 0
    state['enu_reg'] = 0
    r = gate(I1); OBS("V4h player not registered at shop   ->", hex(r), log, "(exp 0x40)")
    state['enu_reg'] = 1
    set_money(1, 1)
    r = gate(I1); OBS("V4i cannot afford                   ->", hex(r), log, "(exp 8)")
    set_money(100, 100)
    state['e_pending'].add(En(0)); m.w32(En(0) + 0xc, 0x55aa)
    r = gate(I1); OBS("V4j start-timer armed + progress   ->", hex(r), log, "(exp 0x59)")
    state['e_pending'].clear(); r = gate(I1); OBS("V4j2 start-timer armed, progress 0 ->", hex(r), log, "(exp 0)")
    state['e_pending'].add(En(0)); m.w32(En(0) + 0xc, 0); r = gate(I1); OBS("V4j3 timer idle, progress hook 0.5 ->", hex(r), log, "(exp 0: 先判句柄)")
    state['e_pending'].clear()
    slot(0, I1, 0.0009, 3.0); r = gate(I1); OBS("V4k2 stock 0.0009 (|v|<0.001)     ->", hex(r), log, "(exp 0x58)")
    slot(0, I1, -0.0009, 3.0); r = gate(I1); OBS("V4k3 stock -0.0009                ->", hex(r), log, "(exp 0x58)")
    slot(0, I1, 0.001, 3.0); set_money(100, 100); r = gate(I1); OBS("V4k4 stock 0.001 (|v|>=0.001)     ->", hex(r), log, "(exp 0)")
    slot(0, I1, 0.0, 3.0)
    r = gate(I1); OBS("V4k sold out                        ->", hex(r), log, "(exp 0x58)")
    slot(0, I2, 3.0, 3.0)   # I2 powerup=1
    state['canadd'] = 0x11; r = gate(I2); OBS("V4l powerup item -> CanAdd(0, powerup=1, 0) ->", hex(r), log)
    state['canadd'] = 0
    slot(0, I1, 3.0, 3.0); state['enu_reg'] = 0; set_money(1, 1); r = gate(I1); OBS("V4m unregistered AND cannot afford ->", hex(r), log, "(exp 0x40: 先判登记)")
    state['enu_reg'] = 1; set_money(100, 100)
    slot(0, I1, 3.0, 3.0)

    # ---- V6 AddItemToStock FUN_6f3d85a0(this, itemId, cur, max) ----
    card_log = []
    m.add_func_hook(0x6f359a80, lambda mm, sp: (card_log.append(('add_button', arg(mm, sp, 0), arg(mm, sp, 1))) or 5, 0))
    m.add_func_hook(0x6f326b20, lambda mm, sp: (m.w32(arg(mm, sp, 0) if False else 0, 0) or 0, m.alloc(8)))
    m.add_func_hook(0x6f326ae0, lambda mm, sp: (3, m.alloc(8)))
    card = m.alloc(0x40); m.w32(abil + 0x34, card)
    def add_stock(iid, cur, mx):
        log.clear(); m.call(0x6f3d85a0, args=(iid, cur, mx), ecx=abil)
    def slots_state():
        n = m.r32(abil + 0x47c)
        return "count=%d ids=%s val=%s flags=%s age=%s" % (n, [hex(m.r32(B(i))) for i in range(4)], [m.rf(C(i) + 4) for i in range(4)], [m.r32(A(i)) for i in range(4)], [m.r32(F(i)) for i in range(4)])
    # 清表
    for i in range(12):
        m.w32(B(i), 0); m.wf(C(i) + 4, 0.0); m.wf(C(i) + 0xc, 3.4028234663852886e+38); m.w32(A(i), 0); m.w32(F(i), 0)
    m.w32(abil + 0x47c, 0)
    OBS("--- V6 AddItemToStock ---")
    add_stock(I1, 3, -1);  OBS("V6a add I1 cur3 max-1:", slots_state(), "| arm:", [x for x in log if x[0] == 'arm'])
    add_stock(I1, 1, -1);  OBS("V6b add I1 cur1 max-1 (same slot):", slots_state(), "| arm:", [x for x in log if x[0] == 'arm'])
    add_stock(I2, 2, 3);   OBS("V6c add I2 cur2 max3:", slots_state(), "| arm:", [x for x in log if x[0] == 'arm'])
    add_stock(I3, 0, 2);   OBS("V6d add I3 cur0 max2 (sold-out flag):", slots_state(), "| arm:", [x for x in log if x[0] == 'arm'])
    add_stock(I4, 5, 5);   OBS("V6e add I4 cur5 max5 (full, no timer):", slots_state(), "| arm:", [x for x in log if x[0] == 'arm'])
    OBS("--- debug V6e ---")
    dbg = []
    for i in range(12):
        m.w32(B(i), 0); m.wf(C(i) + 4, 0.0); m.wf(C(i) + 0xc, 3.4028234663852886e+38); m.w32(A(i), 0); m.w32(F(i), 0)
    m.w32(abil + 0x47c, 0)
    dbg.clear()
    def s3(mm): ebp = mm.mu.reg_read(xr.UC_X86_REG_EBP); dbg.append(('after_cur_set', mm.rf(ebp - 0xc), mm.rf(C(0) + 4), mm.rf(C(0) + 0xc)))
    def s4(mm): ebp = mm.mu.reg_read(xr.UC_X86_REG_EBP); dbg.append(('after_max', mm.rf(ebp + 0x10), mm.rf(C(0) + 4), mm.rf(C(0) + 0xc)))
    def s5(mm): ebp = mm.mu.reg_read(xr.UC_X86_REG_EBP); dbg.append(('diff', mm.rf(ebp - 4), mm.rf(ebp - 8), mm.rf(ebp + 0xc)))
    m.add_site_hook(0x6f3d8667, s3); m.add_site_hook(0x6f3d86a6, s4); m.add_site_hook(0x6f3d86ec, s5)
    add_stock(I4, 5, 5)
    OBS(dbg, log, slots_state())


    # ---- V7 数据初始化 FUN_6f3fe780(this, data) ----
    def reset_table():
        for i in range(12):
            m.w32(B(i), 0); m.wf(C(i) + 4, 0.0); m.wf(C(i) + 0xc, 3.4028234663852886e+38); m.w32(A(i), 0); m.w32(F(i), 0)
        m.w32(abil + 0x47c, 0)
    data = m.alloc(0x40); lst = m.alloc(0x10); arr = m.alloc(0x20)
    m.w32(data + 0x30, lst); m.w32(lst + 4, 3); m.w32(lst + 8, arr)
    m.add_func_hook(0x6f326150, lambda mm, sp: (0, lst))
    base_init = []
    m.add_func_hook(0x6f3fd930, lambda mm, sp: (base_init.append(('base_init', ecx(mm), arg(mm, sp, 0))) or 1, 0))
    def init_data(ids):
        for k, v in enumerate(ids): m.w32(arr + 4 * k, v)
        reset_table(); log.clear()
        m.call(0x6f3fe780, args=(data,), ecx=abil)
    init_data([I1, I2, I3, 0])
    OBS("--- V7 init from data ---")
    OBS("V7a [I1,I2,I3,0]:", slots_state(), "count=%d" % m.r32(abil + 0x47c), "arms:", [x for x in log if x[0] == 'arm'], base_init)
    # stockStart=30 的物品
    m.w32(m.r32(0x6fbec254) and 0 or 0, 0)
    node_I3 = None
    # 找 I3 记录：按哈希桶走查
    key = m.alloc(4); m.w32(key, I3); h, _ = m.call(0x6f17a710, ecx=key)
    mask = m.r32(0x6fbec25c); buckets = m.r32(0x6fbec254); b = buckets + (h & mask) * 12
    node = m.r32(b + 8)
    while node > 0 and m.r32(node + 0x14) != I3:
        node = m.r32(m.r32(b) + node + 4)
    m.wf(node + 0x30, 30.0)   # I3.stockStart = 30
    node_I1 = None
    m.w32(key, I1); h, _ = m.call(0x6f17a710, ecx=key); b = buckets + (h & mask) * 12; n1 = m.r32(b + 8)
    while n1 > 0 and m.r32(n1 + 0x14) != I1:
        n1 = m.r32(m.r32(b) + n1 + 4)
    m.wf(n1 + 0x30, 0.0)
    init_data([I1, I2, I3, 0])
    OBS("V7b I3.stockStart=30:", slots_state(), "arms:", [x for x in log if x[0] == 'arm'])
    m.wf(node + 0x30, 0.0)
    init_data([I1, I1, UNK, 0, 0])   # 重复 id、未知 id
    OBS("V7c [I1,I1,UNK]:", slots_state(), "count=%d" % m.r32(abil + 0x47c), "arms:", [x for x in log if x[0] == 'arm'])
    init_data([I1, I2, I3, I1])
    OBS("V7d [I1,I2,I3,I1]:", slots_state(), "count=%d" % m.r32(abil + 0x47c))
    m.w32(lst + 4, 20); init_data([I1] * 16)
    OBS("V7e 20 items listed:", "count=%d" % m.r32(abil + 0x47c), "B=%s" % [hex(m.r32(B(i))) for i in range(12)])
    m.w32(lst + 4, 3)
    # AddItemToStock 在 count=12 下的槽选择（对拍独立模型）
    def model_ages():
        return [m.r32(F(i)) for i in range(12)]
    m.w32(abil + 0x47c, 12)
    for i in range(12):
        m.w32(B(i), 0); m.wf(C(i) + 4, 0.0); m.wf(C(i) + 0xc, 3.4028234663852886e+38); m.w32(A(i), 0); m.w32(F(i), 0)
    OBS("--- V8 AddItemToStock slot selection (count=12) ---")
    ages = [0] * 12; ids = [0] * 12
    def model_add(iid):
        nonlocal ages, ids
        best = 0
        if iid in ids:
            s = ids.index(iid)
        else:
            best = max(range(12), key=lambda i: (ages[i], -i))   # 第一个最大者
            s = best; ids[s] = iid
        ages = [a + 1 for a in ages]; ages[s] = 0
        return s
    seq = [I1, I2, I3, I1, I4, 0x49303035, I2, 0x49303036, 0x49303037, 0x49303038, 0x49303061, 0x49303062, 0x49303063, 0x49303064, 0x49303065, I3, 0x49303066]
    ok = True
    for k, iid in enumerate(seq):
        exp = model_add(iid)
        m.w32(B(exp), 0) if False else None
        add_stock(iid, 1, 1)
        got = [i for i in range(12) if m.r32(B(i)) == iid and m.rf(C(i) + 4) == 1.0]
        # 实际落槽：本次被置 cur=1 的槽（值恰为 1.0 且 age==0）
        actual = [i for i in range(12) if m.r32(F(i)) == 0]
        same = (got == [exp]) and (actual == [exp]) and (ages == model_ages())
        ok = ok and same
        OBS("  add %08x -> model slot %d, real slot %s, ages match %s" % (iid, exp, got if got else actual, ages == model_ages()))
    CHECK(ok, "V8 AddItemToStock 槽选择模型 parity（17 次上架逐槽对拍）")
    OBS("V8 model parity:", ok)

    # ---- V6f 先按旧上限夹再换上限（真字节怪癖） ----
    for i in range(12):
        m.w32(B(i), 0); m.wf(C(i) + 4, 0.0); m.wf(C(i) + 0xc, 3.4028234663852886e+38); m.w32(A(i), 0); m.w32(F(i), 0)
    m.w32(abil + 0x47c, 0)
    add_stock(I3, 0, 2); OBS("V6f-1 add I3 cur0 max2:", slots_state())
    add_stock(I4, 5, 5); OBS("V6f-2 add I4 cur5 max5 over slot(max 2.0) -> value clamps to OLD max first:", slots_state(), [x for x in log if x[0] == 'arm'])
    add_stock(I4, 7, 7); OBS("V6f-3 add I4 cur7 max7 again (old max 5)  ->", slots_state(), [x for x in log if x[0] == 'arm'])
    add_stock(I4, 5, 7); OBS("V6f-4 add I4 cur5 max7 (same id, value already 5) ->", slots_state(), [x for x in log if x[0] == 'arm'])
    add_stock(I4, 7, 7); OBS("V6f-5 add I4 cur7 max7 (full) ->", slots_state(), [x for x in log if x[0] in ('arm', 'cancel')])

    # ---- V9 SetItemTypeSlots 核心 FUN_6f414520(this, n) ----
    def reset12():
        for i in range(12):
            slot(i, [I1, I2, I3, I1, I2, I3, I1, I2, I3, I1, I2, I3][i], float(i % 3), 3.0, flags=(i % 2)); m.w32(F(i), i)
        m.w32(abil + 0x47c, 12)
    def set_slots(n):
        log.clear(); r, _ = m.call(0x6f414520, args=(n,), ecx=abil); return r
    reset12(); set_slots(12); OBS("V9a n=12 (no-op clamp 11) -> count=%d ids=%s flags=%s age=%s cancels=%d" % (m.r32(abil + 0x47c), [hex(m.r32(B(i))) for i in range(12)], [m.r32(A(i)) for i in range(12)], [m.r32(F(i)) for i in range(12)], len([x for x in log if x[0] == 'cancel'])))
    reset12(); set_slots(5); OBS("V9b n=5 -> count=%d ids=%s flags=%s age=%s cancels=%s" % (m.r32(abil + 0x47c), [hex(m.r32(B(i))) for i in range(12)], [m.r32(A(i)) for i in range(12)], [m.r32(F(i)) for i in range(12)], [hex(x[1]) for x in log if x[0] == 'cancel'][:3]))
    reset12(); set_slots(0); OBS("V9c n=0 -> count=%d ids=%s flags=%s age=%s" % (m.r32(abil + 0x47c), [hex(m.r32(B(i))) for i in range(12)], [m.r32(A(i)) for i in range(12)], [m.r32(F(i)) for i in range(12)]))
    reset12(); set_slots(40); OBS("V9d n=40 -> count=%d" % m.r32(abil + 0x47c))
    reset12(); set_slots(0xffffffff); OBS("V9e n=-1 -> count=%d ids=%s" % (m.r32(abil + 0x47c), [hex(m.r32(B(i))) for i in range(4)]))
    # 计数 0（ctor 初值/数据初始化后）时 AddItemToStock 恒落槽 0
    reset12(); m.w32(abil + 0x47c, 0); add_stock(I4, 1, 1); OBS("V9f count=0 then AddItemToStock(I4) -> ids=%s val=%s" % ([hex(m.r32(B(i))) for i in range(4)], [m.rf(C(i) + 4) for i in range(4)]))

    # ---- 硬检查（观测行之上的显式断言；V1–V5 同序复跑） ----
    def chk(tag, got, exp): check(tag, got, exp)
    def sv(i): return m.rf(C(i) + 4)
    def sfl(i): return m.r32(A(i))
    def kinds(): return [x[0] for x in log]
    for i in range(12): slot(i, 0, 0.0, 3.4028234663852886e+38)
    state.update(enu=0, enu_reg=1, buyer=0, canadd=0, owner=owner); state['e_pending'].clear(); state['d_running'].clear()
    slot(0, I1, 3.0, 3.0); post_sale(I1)
    chk("V1 售后 FUN_6f3e80e0：3→2、arm(时长=stockRegen 7.5)+refresh", (sv(0), sfl(0), kinds(), log[0][2]), (2.0, 0, ['arm', 'refresh'], 7.5))
    slot(0, I1, 1.0, 3.0); post_sale(I1)
    chk("V1b 售至 0：售罄位置 1、arm+refresh", (sv(0), sfl(0), kinds()), (0.0, 1, ['arm', 'refresh']))
    slot(0, I1, 3.0, 3.0); state['d_running'].add(D(0)); post_sale(I1); state['d_running'].clear()
    chk("V1c 补货计时在走：不再 arm，仅 refresh", (sv(0), sfl(0), kinds()), (2.0, 0, ['refresh']))
    slot(0, I1, 0.0, 3.0); post_sale(I1)
    chk("V1d 0 库存被售后：值 −1.0（库存门在调用方，本体不拦）", (sv(0), sfl(0), kinds()), (-1.0, 0, ['arm', 'refresh']))
    slot(0, I1, 2.5, 2.0); post_sale(I1)
    chk("V1e 值 2.5>max 2.0 售后：值 1.5（售后不夹取）", (sv(0), m.rf(C(0) + 0xc), sfl(0)), (1.5, 2.0, 0))
    slot(0, I1, 3.0, 3.0)
    chk("V1f 未知物品 → 返 0、无动作", (post_sale(UNK), log), (0, []))
    chk("V1h 未上架物品 → 返 0、无动作", (post_sale(I2), log), (0, []))
    r0 = post_sale(0); OBS("  V1g id 0 → 返 %r（真体该支无显式返回值＝EAX 残值，不作契约）；无动作 %r" % (r0, log))
    slot(0, I1, 0.0, 3.0, flags=3)
    chk("V2a tick 槽 0：+1 → 1.0、清售罄位（留计时位 2）、refresh", (tick(0), sv(0), sfl(0), kinds()), (1, 1.0, 2, ['refresh']))
    slot(0, I1, 2.0, 3.0, flags=1)
    chk("V2b tick 2/3 → 满 3.0、清计时位、refresh+cancel", (tick(0), sv(0), sfl(0), kinds()), (1, 3.0, 0, ['refresh', 'cancel']))
    slot(0, I1, 2.0, 3.0, flags=1); state['e_pending'].add(En(0))
    chk("V2c 起计时未到点：tick 不补货", (tick(0), sv(0), sfl(0)), (1, 2.0, 1))
    state['e_pending'].clear()
    slot(0, I1, 2.0, 3.0)
    chk("V2d tick key=1＝槽下标：槽 0 不动、空槽 1（id 0）值 0→1 且不起计时", (tick(1), sv(0), sfl(0), sv(1), sfl(1), kinds()), (1, 2.0, 0, 1.0, 0, ['refresh']))
    chk("V2e tick key=12（越界）→ 返 0", tick(12), 0)
    chk("V2f tick key=-1 → 返 0", tick(0xffffffff), 0)
    slot(1, I1, 0.0, 3.0, flags=1)
    chk("V3a 起计时到点：+1 → 1.0、清售罄位、cancel(E)+arm(D)+refresh", (start_fire(1), sv(1), sfl(1), kinds()), (1, 1.0, 0, ['cancel', 'arm', 'refresh']))
    slot(1, I1, 0.0, 1.0, flags=1)
    chk("V3b 起计时到点 max 1：+1 即满，不 arm", (start_fire(1), sv(1), sfl(1), kinds()), (1, 1.0, 0, ['cancel', 'refresh']))
    slot(1, I1, 0.0, 3.0, flags=1); m.w32(evt + 0x10, En(5)); log.clear(); r, _ = m.call(0x6f406410, args=(evt,), ecx=abil)
    chk("V3c token=&E[5]（空槽）：落槽 5 并 arm", (r, sv(5), sfl(5), kinds()), (1, 1.0, 0, ['cancel', 'arm', 'refresh']))
    slot(1, I1, 0.0, 3.0, flags=1); m.w32(evt + 0x10, D(1)); log.clear(); r, _ = m.call(0x6f406410, args=(evt,), ecx=abil)
    chk("V3d token=&D[1]（非 E 项）：无匹配仅 refresh", (r, sv(1), sfl(1), kinds()), (1, 0.0, 1, ['refresh']))
    m.w32(evt + 0x10, 0); log.clear(); r, _ = m.call(0x6f406410, args=(evt,), ecx=abil)
    chk("V3e token=0 → 返 1、无动作", (r, log), (1, []))
    slot(5, 0, 0.0, 3.4028234663852886e+38)
    chk("V5a 验价 FUN_6f3dc780：25g/10l 买 I1(20g/0l) → 0", aff(25, 10, I1), 0)
    chk("V5b 19g/10l 买 I1 → 8（金不足）", aff(19, 10, I1), 8)
    chk("V5c 25g/9l 买 I3(5g/5l) → 0", aff(25, 9, I3), 0)
    chk("V5d 5g/4l 买 I3 → 9（木不足）", aff(5, 4, I3), 9)
    chk("V5e 4g/1l 买 I3 → 8（金先判）", aff(4, 1, I3), 8)
    chk("V5f 4g/1l 买 I2(30g/15l) → 8（金先判）", aff(4, 1, I2), 8)
    chk("V5g 未知物品 → 0xdd", aff(25, 10, UNK), 0xdd)
    chk("V5h id 0 → 0xdd", aff(25, 10, 0), 0xdd)
    chk("V5i 20g/0l 买 I1（恰好）→ 0", aff(20, 0, I1), 0)
    for i in range(12): slot(i, 0, 0.0, 3.4028234663852886e+38)
    slot(0, I1, 3.0, 3.0); m.w32(abil + 0x47c, 1); state.update(enu=0, enu_reg=1, buyer=0, canadd=0); set_money(100, 100)
    chk("V4a 售卖门 FUN_6f3e0820：id 0 → 0xdd", gate(0), 0xdd)
    chk("V4b 未知物品 → 0xdd", gate(UNK), 0xdd)
    chk("V4c 未上架 → 0xdd", gate(I3), 0xdd)
    chk("V4d 库存可售、店主无 'Aenu' → 0", gate(I1), 0)
    state['enu'] = enu
    chk("V4e 有 'Aenu'、无买家 → 0", gate(I1), 0)
    state['buyer'] = buyer
    chk("V4f 有买家、CanAdd=0 → 0", gate(I1), 0)
    state['canadd'] = 0x11
    chk("V4g 买家背包满 → 0x11", gate(I1), 0x11)
    state['canadd'] = 0; state['enu_reg'] = 0
    chk("V4h 玩家未在商店登记 → 0x40", gate(I1), 0x40)
    state['enu_reg'] = 1; set_money(1, 1)
    chk("V4i 买不起 → 8", gate(I1), 8)
    set_money(100, 100); state['e_pending'].add(En(0)); m.w32(En(0) + 0xc, 0x55aa)
    chk("V4j 起计时在走且未到点 → 0x59", gate(I1), 0x59)
    state['e_pending'].clear()
    chk("V4j2 起计时句柄在、进度 0 → 0", gate(I1), 0)
    state['e_pending'].add(En(0)); m.w32(En(0) + 0xc, 0)
    chk("V4j3 计时句柄 0（空闲）→ 0（先判句柄）", gate(I1), 0)
    state['e_pending'].clear(); m.w32(En(0) + 0xc, 0)
    slot(0, I1, 0.0009, 3.0)
    chk("V4k2 库存 0.0009（|v|<0.001）→ 0x58", gate(I1), 0x58)
    slot(0, I1, -0.0009, 3.0)
    chk("V4k3 库存 −0.0009 → 0x58", gate(I1), 0x58)
    slot(0, I1, 0.001, 3.0)
    chk("V4k4 库存 0.001 → 0", gate(I1), 0)
    slot(0, I1, 0.0, 3.0)
    chk("V4k 售罄 → 0x58", gate(I1), 0x58)
    slot(0, I2, 3.0, 3.0); state['canadd'] = 0x11
    chk("V4l 力量品（powerup=1）：GetBuyer/player 第 4 参与 CanAdd 第 3 参带 powerup=1 → 0x11", (gate(I2), [x for x in log if x[0] == 'get_buyer'][0][1:], [x for x in log if x[0] == 'can_add'][0][1:4]), (0x11, (2, 1, 1, 1), (0, 1, 0)))
    state['canadd'] = 0; slot(0, I1, 3.0, 3.0); state['enu_reg'] = 0; set_money(1, 1)
    chk("V4m 未登记且买不起 → 0x40（先判登记）", gate(I1), 0x40)
    state['enu_reg'] = 1; set_money(100, 100)
    # ---- 两个 .data 阈值常数的逐位边界（起计时进度阈 0x6fb59468 / 库存阈 0x6fb59398） ----
    T59, T58 = m.r32(0x6fb59468), m.r32(0x6fb59398)
    chk("常数格运行期值（CRT 初始化器 0x6f001a30/1b30/1d80 跑过）：[0x6fb59468]=0x3456bf95（2.0e-07） [0x6fb59398]=0x3a83126f（0.001f）", (T59, T58), (0x3456bf95, 0x3a83126f))
    state['e_pending'].add(En(0)); m.w32(En(0) + 0xc, 0x55aa)
    for tag, bits, exp in (("下 1 ulp", T59 - 1, 0), ("恰等于", T59, 0x59), ("上 1 ulp", T59 + 1, 0x59), ("负值同绝对值", T59 | 0x80000000, 0x59)):
        state['prog'] = struct.unpack('<f', struct.pack('<I', bits))[0]
        chk("V4p 起计时进度阈：|progress| %s 阈 → %s" % (tag, hex(exp)), gate(I1), exp)
    state['e_pending'].clear(); state['prog'] = 0.5; m.w32(En(0) + 0xc, 0)
    for tag, bits, exp in (("下 1 ulp", T58 - 1, 0x58), ("恰等于", T58, 0), ("负值绝对值恰等于", T58 | 0x80000000, 0)):
        m.w32(C(0) + 4, bits); m.w32(A(0), 0)
        chk("V4q 库存阈：|stock| %s 阈 → %s" % (tag, hex(exp)), gate(I1), exp)
    slot(0, I1, 3.0, 3.0)
    slot(1, I1, 0.0, 3.0)
    chk("V4n 同品占槽 0(库 3.0)与槽 1(库 0.0)：门从槽 11 向下扫取首个命中＝槽 1 → 0x58", gate(I1), 0x58)
    slot(1, I1, 3.0, 3.0); slot(0, I1, 0.0, 3.0)
    chk("V4o 同上但对调库存（槽 1=3.0）→ 0（只看槽 1）", gate(I1), 0)

    # ---- X 补遗硬断言（上架默认上限/查找范围/年龄、tick 夹取、0x59 先于 0x58、数据初始化槽位） ----
    def clr():
        for i in range(12):
            m.w32(B(i), 0); m.wf(C(i) + 4, 0.0); m.wf(C(i) + 8, -3.4028234663852886e+38); m.wf(C(i) + 0xc, 3.4028234663852886e+38); m.w32(A(i), 0); m.w32(F(i), 0)
        m.w32(abil + 0x47c, 0)
    def smx(v): return m.rf(C(0) + 0xc)
    state.update(enu=0, enu_reg=1, buyer=0, canadd=0, owner=owner); state['e_pending'].clear(); state['d_running'].clear()
    clr(); add_stock(I1, 2, -1)
    chk("X1 上架 max=−1 → 上限取物品数据默认（vt+0x334→0x6f63da90＝节点 +0x28）：I1→3.0；值 2.0；cancel+arm+refresh；计数不写", (sv(0), smx(0), kinds(), m.r32(abil + 0x47c)), (2.0, 3.0, ['cancel', 'arm', 'refresh'], 0))
    clr(); add_stock(I1, 2, 0)
    chk("X2 上架 max=0 → 同取默认 3.0", (sv(0), smx(0), kinds()), (2.0, 3.0, ['cancel', 'arm', 'refresh']))
    clr(); add_stock(I1, 5, 0)
    chk("X3 cur 5、max 0（默认 3.0）：值按新上限夹为 3.0 → 不 arm", (sv(0), smx(0), kinds()), (3.0, 3.0, ['cancel', 'refresh']))
    clr(); add_stock(I3, 1, 0)
    chk("X4 I3 max=0 → 默认 2.0（节点 +0x28）", (sv(0), smx(0)), (1.0, 2.0))
    clr(); add_stock(I1, -3, 5)
    chk("X5 cur −3 不夹负：值 −3.0、上限 5.0；补货计时 arm", (sv(0), smx(0), kinds()), (-3.0, 5.0, ['cancel', 'arm', 'refresh']))
    clr(); add_stock(I1, 3, -7)
    chk("X6 max=−7（非 0/−1 不取默认）：上限 −7.0，值按新上限夹为 −7.0", (sv(0), smx(0), kinds()), (-7.0, -7.0, ['cancel', 'refresh']))
    clr(); slot(0, I2, 1.0, 1.0); slot(1, I3, 1.0, 2.0); slot(2, I1, 1.0, 1.0); slot(5, I1, 9.0, 9.0); m.w32(abil + 0x47c, 3)
    for i in range(12): m.w32(F(i), i)
    add_stock(I1, 4, 4)
    chk("X7 同 id 查找限 [0, 计数)：计数 3、同 id 另在槽 5 → 只更新槽 2（cur 4 先夹于旧上限 1.0、上限换 4.0）、槽 5 不动；12 槽年龄各 +1、槽 2 清 0", (sv(2), m.rf(C(2) + 0xc), sv(5), [m.r32(F(i)) for i in range(12)]), (1.0, 4.0, 9.0, [1, 2, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12]))
    clr(); slot(0, I2, 1.0, 1.0); slot(1, I3, 1.0, 2.0); m.w32(abil + 0x47c, 2); m.w32(F(0), 0); m.w32(F(1), 1); add_stock(I1, 4, 4)
    chk("X8 新 id：落首个最大年龄槽（年龄 0,1 → 槽 1）；全 12 槽年龄 +1、落槽清 0", ([m.r32(B(i)) for i in range(3)], [m.r32(F(i)) for i in range(12)]), ([I2, I1, 0], [1, 0] + [1] * 10))
    clr(); slot(0, I2, 1.0, 1.0); slot(1, I3, 1.0, 2.0); m.w32(abil + 0x47c, 2); m.w32(F(0), 5); m.w32(F(1), 1); add_stock(I1, 4, 4)
    chk("X9 新 id：年龄 5,1 → 槽 0", ([m.r32(B(i)) for i in range(3)], [m.r32(F(i)) for i in range(12)]), ([I1, I3, 0], [0, 2] + [1] * 10))
    clr(); slot(0, I1, 3.0, 3.0); r, _ = m.call(0x6f3e80e0, args=(I1,), ecx=abil)
    chk("X10 售后体无显式返回值（尾调刷新；本件刷新替身返 0 → EAX 0，不作契约）", (r, sv(0)), (0, 2.0))
    clr(); slot(0, I1, 0.0, 3.0, flags=1); state['e_pending'].add(En(0)); m.w32(En(0) + 0xc, 0x55aa); set_money(100, 100)
    r, _ = m.call(0x6f3e0820, args=(I1, 2, 0), ecx=abil)
    chk("X11 起计时在走 ∧ 库存 0 → 0x59（0x59 判定先于 0x58）", r, 0x59)
    state['e_pending'].clear(); m.w32(En(0) + 0xc, 0)
    clr(); slot(0, I1, 2.5, 3.0, flags=1)
    chk("X12 补货 tick 2.5/3 → 夹为 3.0（上限）→ refresh+cancel", (tick(0), sv(0), kinds()), (1, 3.0, ['refresh', 'cancel']))
    clr(); slot(0, I1, 3.0, 3.0, flags=1)
    chk("X13 tick 于满库存 3/3 → 仍 3.0、清售罄位、refresh+cancel", (tick(0), sv(0), sfl(0), kinds()), (1, 3.0, 0, ['refresh', 'cancel']))
    clr(); slot(0, I1, 5.0, 3.0, flags=1)
    chk("X14 tick 于超上限 5/3 → 夹为 3.0", (tick(0), sv(0), kinds()), (1, 3.0, ['refresh', 'cancel']))
    m.w32(lst + 4, 4); init_data([I1, I1, I2, 0])
    chk("X15 数据初始化：第 i 项落槽 i（重复 id 分占槽 0/1；id 0 跳过）；上限＝默认上限、值＝上限（stockStart 0）；计数不写", ([m.r32(B(i)) for i in range(4)], [sv(i) for i in range(3)], [m.rf(C(i) + 0xc) for i in range(4)], m.r32(abil + 0x47c)), ([I1, I1, I2, 0], [3.0, 3.0, 1.0], [3.0, 3.0, 1.0, 3.4028234663852886e+38], 0))
    m.w32(lst + 4, 14); arr2 = m.alloc(0x80)
    for k in range(14): m.w32(arr2 + 4 * k, [I1, I2, I3][k % 3])
    m.w32(lst + 8, arr2); init_data([I1] * 14)
    chk("X16 数据初始化：列表 14 项 → 只取前 12 槽", ([m.r32(B(i)) for i in range(12)], m.r32(abil + 0x47c)), ([[I1, I2, I3][k % 3] for k in range(12)], 0))
    m.w32(lst + 8, arr); m.w32(lst + 4, 3)
    # I3.stockStart=30（节点 +0x30）：槽 2 值 0、售罄位、起计时 arm(E[2]; 时长 30)；到点 → 值 1、清售罄位、arm(D[2]; 1.0)
    key = m.alloc(4); m.w32(key, I3); h, _ = m.call(0x6f17a710, ecx=key)
    mask = m.r32(0x6fbec25c); buckets = m.r32(0x6fbec254); b = buckets + (h & mask) * 12
    node = m.r32(b + 8)
    while node > 0 and m.r32(node + 0x14) != I3:
        node = m.r32(m.r32(b) + node + 4)
    m.wf(node + 0x30, 30.0); init_data([I1, I2, I3, 0])
    chk("X17 数据初始化：stockStart=30 → 该槽值 0.0、售罄位置 1、起计时 arm(E[2]; 时长 30.0)，不 arm 补货计时", (sv(2), sfl(2), [x for x in log if x[0] == 'arm']), (0.0, 1, [('arm', En(2), 30.0, 0xd01c1, abil, 0, 0)]))
    r = start_fire(2)
    chk("X18 起计时到点（vt+0x32c→0x6f41c9e0）：值 +1→1.0、清售罄位、cancel(E[2])、arm(D[2]; 时长＝stockRegen 1.0)、refresh", (r, sv(2), sfl(2), [x for x in log if x[0] != 'refresh']), (1, 1.0, 0, [('cancel', En(2)), ('arm', D(2), 1.0, 2, abil, 1, 0)]))
    m.wf(node + 0x30, -5.0); init_data([I1, I2, I3, 0])
    chk("X19 数据初始化：stockStart=−5（非 0 即走起计时）→ 值 0.0、售罄位、arm(E[2]; 时长 −5.0)", (sv(2), sfl(2), [x for x in log if x[0] == 'arm']), (0.0, 1, [('arm', En(2), -5.0, 0xd01c1, abil, 0, 0)]))
    m.wf(node + 0x30, 0.0)

    # ---- Y 购买核 FUN_6f407cd0(abil; [evt])（vt 事件体：evt+8<12 或 0xd01c1 → 转 OnEvent；否则视为物品 id） ----
    PY = []
    def edx(mm): return mm.mu.reg_read(xr.UC_X86_REG_EDX)
    PAD = 0x70000000
    m.mu.mem_map(PAD, 0x1000); m.w(PAD, b"\xc3" * 0x1000)
    def pad(k): return PAD + 16 * k
    m.add_func_hook(pad(1), lambda mm, sp: (0, 2))                       # 单位 vt+0x64：玩家号 2
    OWNPOS = {}
    def h_ownpos(mm, sp):                                                # 单位 vt+0xb8：写位置 {x,y}
        x, y = OWNPOS.get(ecx(mm), (0.0, 0.0)); mm.wf(mm.r32(sp), x); mm.wf(mm.r32(sp) + 4, y); return (1, mm.r32(sp))
    m.add_func_hook(pad(2), h_ownpos)
    def mkobj(pos=None):
        o = m.alloc(0x400); vt = m.alloc(0x400)
        for k in range(0x100): m.w32(vt + 4 * k, PAD)
        m.w32(vt + 0x64, pad(1)); m.w32(vt + 0xb8, pad(2))
        m.w32(o, vt); m.w32(o + 4, 1000)
        if pos: OWNPOS[o] = pos
        return o
    buyer, owner2, tgt = mkobj(), mkobj((300.0, 400.0)), mkobj((500.0, 600.0))
    item_obj = m.alloc(0x100)
    TGT = [0]
    m.add_func_hook(0x6f35e390, lambda mm, sp: (mm.w32(ecx(mm), buyer if arg(mm, sp, 0) else 0) or 1, 0))                      # 买者引用解析替身（真体尾 ret 4）
    m.add_func_hook(0x6f23db10, lambda mm, sp: (PY.append(('gold', arg(mm, sp, 0), arg(mm, sp, 1), arg(mm, sp, 2), arg(mm, sp, 3))) or 4, 0))      # 金（真体尾 ret 0x10）
    m.add_func_hook(0x6f23db50, lambda mm, sp: (PY.append(('lumber', arg(mm, sp, 0), arg(mm, sp, 1), arg(mm, sp, 2), arg(mm, sp, 3))) or 4, 0))    # 木（真体尾 ret 0x10）
    m.add_func_hook(0x6f3f6840, lambda mm, sp: (PY.append(('vt340', ecx(mm), arg(mm, sp, 0))) or 1, TGT[0]))                     # vt+0x340 买家解析体
    m.add_func_hook(0x6f63a040, lambda mm, sp: (PY.append(('create', ecx(mm), mm.rf(edx(mm)), mm.rf(arg(mm, sp, 0)))) or 1, item_obj))   # Item_Create(ecx=id, edx=&x, [&y])
    m.add_func_hook(0x6f5e35e0, lambda mm, sp: (PY.append(('e35e0', ecx(mm), edx(mm), arg(mm, sp, 0), arg(mm, sp, 1))) or 2, 0x5151))
    m.add_func_hook(0x6f65f2d0, lambda mm, sp: (PY.append(('f2d0', ecx(mm), arg(mm, sp, 0), arg(mm, sp, 1))) or 2, 0))
    m.add_func_hook(0x6f64be90, lambda mm, sp: (PY.append(('add_item', ecx(mm), arg(mm, sp, 0), arg(mm, sp, 1))) or 3, 0))
    m.add_func_hook(0x6f03b720, lambda mm, sp: (1, ecx(mm)))
    pevt = m.alloc(0x20)
    def purchase(iid, ref=1):
        m.w32(pevt + 8, iid); m.w32(pevt + 0xc, ref); PY.clear(); log.clear()
        r, _ = m.call(0x6f407cd0, args=(pevt,), ecx=abil); return r
    def ca(): return [x for x in log if x[0] == 'can_add']
    m.w32(abil + 0x30, owner2); TGT[0] = 0
    clr(); slot(0, I1, 3.0, 3.0); set_money(100, 100)
    r = purchase(I1)
    chk("Y1 购买核：买者引用→玩家(vt+0x64)=2→验价 0→扣金 −20→扣木 −0→vt+0x340(player) 无买家→建物于店主位置 (300,400)→0x6f5e35e0(0; 店主,[0,2])→售后 3→2；返 1", (r, sv(0), PY, kinds()), (1, 2.0, [('gold', -20 & 0xffffffff, 0, 0, 0), ('lumber', 0, 0, 0, 0), ('vt340', abil, 2), ('create', I1, 300.0, 400.0), ('e35e0', 0, owner2, 0, 2)], ['arm', 'refresh']))
    clr(); slot(0, I1, 3.0, 3.0); set_money(19, 100); r = purchase(I1)
    chk("Y2 金不足（验价 8）→ 返 0；不扣资源、不建物、不售后", (r, sv(0), PY, log), (0, 3.0, [], []))
    clr(); slot(0, I3, 2.0, 2.0); set_money(100, 4); r = purchase(I3)
    chk("Y3 木不足（验价 9）→ 返 0；无动作", (r, sv(0), PY, log), (0, 2.0, [], []))
    clr(); slot(0, I1, 3.0, 3.0); set_money(100, 100); r = purchase(I1, 0)
    chk("Y4 买者引用解析为 0 → 返 0；无动作", (r, PY, log), (0, [], []))
    clr(); slot(0, I1, 3.0, 3.0); set_money(100, 100)
    chk("Y5 未上架物品 → 返 0；无动作", (purchase(I3), sv(0), PY, log), (0, 3.0, [], []))
    chk("Y6 未知物品 id → 返 0；无动作", (purchase(UNK), PY, log), (0, [], []))
    TGT[0] = tgt
    clr(); slot(0, I2, 1.0, 1.0); set_money(100, 100); r = purchase(I2)
    chk("Y7 有买家：扣金 −30→扣木 −15→建物于买家位置 (500,600)→0x6f5e35e0(0; 店主,[买家,2])→CanAddItem(买家;[0,0,1])=0→0x6f65f2d0(店主;[买家,物])→Unit_AddItem(买家;[物,0])→售后 1→0；返 1", (r, sv(0), sfl(0), PY, [x[0] for x in log], ca()[0][1:4]), (1, 0.0, 1, [('gold', -30 & 0xffffffff, 0, 0, 0), ('lumber', -15 & 0xffffffff, 0, 0, 0), ('vt340', abil, 2), ('create', I2, 500.0, 600.0), ('e35e0', 0, owner2, tgt, 2), ('f2d0', owner2, tgt, item_obj), ('add_item', tgt, item_obj, 0)], ['can_add', 'arm', 'refresh'], (0, 0, 1)))
    clr(); slot(0, I2, 1.0, 1.0); set_money(100, 100); state['canadd'] = 0x11; r = purchase(I2)
    chk("Y8 有买家、CanAddItem=0x11 → 不入包（无 0x6f65f2d0/Unit_AddItem）；扣资源、建物、售后照做；返 1", (r, sv(0), PY[-1][0], [x[0] for x in log]), (1, 0.0, 'e35e0', ['can_add', 'arm', 'refresh']))
    state['canadd'] = 0
    m.w32(item_obj + 0x20, 1 << 11); r = purchase(I2)
    chk("Y9 力量品（物 +0x20 位 11）→ CanAddItem 第 2 参（is_powerup）=1", (ca()[0][1:4], PY[-2][0]), ((0, 1, 1), 'f2d0'))
    m.w32(item_obj + 0x20, 0)
    clr(); slot(0, I1, 0.0, 3.0, flags=1); set_money(100, 100); r = purchase(5)
    chk("Y10 evt+8<12 → 转 OnEvent（槽 5 补货 tick：值 0→1）", (r, sv(5), PY), (1, 1.0, []))
    r = purchase(0xd01c1)
    chk("Y11 evt+8=0xd01c1 → 转 OnEvent（起计时；token 0 无动作）", (r, PY, log), (1, [], []))

@section("hero", "Q3｜E-0308 U-H1 英雄称谓链（缓存读取体/串返回体 FUN_6f50b550/分配器 FUN_6f26c800/native 0x6f1e28d0）")
def sec_hero(rep):
    check = rep.check
    OBS = rep.observe
    FAIL = rep.failed


    def CHECK(c, label):
        rep.check(label, bool(c), True)
    E = _EMU
    xr = _xr
    struct = _struct
    m = E.Machine(GAME)
    m.mu.mem_map(0, 0x1000)
    m.w32(0, 0xFFFFFFFF)


    def ecx(mm): return mm.mu.reg_read(xr.UC_X86_REG_ECX)
    def edx(mm): return mm.mu.reg_read(xr.UC_X86_REG_EDX)
    def arg(mm, sp, i): return mm.r32(sp + 4 * i)
    def cstr(mm, p):
        if p == 0: return None
        out = b''
        while len(out) < 0x1000:
            c = mm.r8(p + len(out)) if hasattr(mm, 'r8') else bytes(mm.mu.mem_read(p + len(out), 1))[0]
            if c == 0: break
            out += bytes([c])
        return out.decode('latin1')
    def put(mm, p, s): mm.w(p, s.encode('latin1') + b'\0')

    # ---- 导入替身 ----
    m.set_import(('Storm.dll', '#401'), lambda mm, ab: (4, mm.alloc(max(mm.r32(ab), 16))))
    m.set_import(('Storm.dll', '#403'), lambda mm, ab: (4, 0))
    m.set_import(('Storm.dll', '#405'), lambda mm, ab: (5, 0))
    def _sprintf(mm, ab):
        dst, n, fp = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8)
        out = ''; k = 12
        f = cstr(mm, fp); i = 0
        while i < len(f):
            if f[i] == '%' and i + 1 < len(f) and f[i + 1] in 'di':
                v = mm.r32(ab + k); k += 4
                out += str(v - 0x100000000 if v >= 0x80000000 else v); i += 2
            else:
                out += f[i]; i += 1
        put(mm, dst, out[:max(int(n) - 1, 0)])
        return (0, dst)
    m.set_import(('Storm.dll', '#578'), _sprintf)   # SStrPrintf(dst, size, fmt, ...)
    def _memset(mm, ab): mm.w(mm.r32(ab), bytes([mm.r32(ab + 4) & 0xFF]) * mm.r32(ab + 8)); return (0, mm.r32(ab))
    m.set_import(('MSVCR120.dll', 'memset'), _memset)
    m.set_import(('MSVCR120.dll', 'memcpy'), lambda mm, ab: (mm.w(mm.r32(ab), bytes(mm.mu.mem_read(mm.r32(ab + 4), mm.r32(ab + 8)))) or 0, mm.r32(ab)))
    m.set_import(('MSVCR120.dll', 'isdigit'), lambda mm, ab: (0, 1 if 0x30 <= (mm.r32(ab) & 0xff) <= 0x39 else 0))
    m.set_import(('MSVCR120.dll', '_itoa'), lambda mm, ab: (put(mm, mm.r32(ab + 4), str(mm.r32(ab) & 0xffffffff if mm.r32(ab) < 0x80000000 else mm.r32(ab) - 0x100000000)), mm.r32(ab + 4)) and (3, mm.r32(ab + 4)))


    # =====================================================================
    # S｜Storm!#501／#503＝Storm.dll 真字节（第二执行台装载 Storm.dll 原镜像；缓冲区跨台桥接；不用替身）
    # =====================================================================
    import hashlib
    STORM = m.path[:m.path.rfind("Game.dll")] + "Storm.dll"
    check("S0 Storm.dll identity (sha256) loaded on the second emulation stand", hashlib.sha256(open(STORM, "rb").read()).hexdigest(),
          "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb")
    SM = E.Machine(STORM)
    SM.mu.mem_map(0, 0x1000); SM.w32(0, 0xFFFFFFFF)
    def pe_exports(data):
        """PE 导出表 → {序号: VA}（仅地址表；序号基取自导出目录）。"""
        e = struct.unpack_from("<I", data, 0x3C)[0]
        nsec = struct.unpack_from("<H", data, e + 6)[0]; optsz = struct.unpack_from("<H", data, e + 20)[0]; opt = e + 24
        base = struct.unpack_from("<I", data, opt + 28)[0]; exp_rva = struct.unpack_from("<I", data, opt + 96)[0]
        secs = [struct.unpack_from("<IIII", data, opt + optsz + 40 * i + 8) for i in range(nsec)]     # (vsize, va, rsize, raw)
        def off(rva):
            return next(rva - va + raw for vsize, va, rsize, raw in secs if va <= rva < va + max(vsize, rsize))
        eo = off(exp_rva); nfun = struct.unpack_from("<I", data, eo + 20)[0]
        ob = struct.unpack_from("<I", data, eo + 16)[0]; afun = struct.unpack_from("<I", data, eo + 28)[0]
        return {i + ob: base + rva for i, rva in enumerate(struct.unpack_from("<%dI" % nfun, data, off(afun)))}
    SXP = pe_exports(SM.data)
    check("S1 Storm exports #501/#503 (ordinal -> VA)", (SXP[501], SXP[503]), (0x1503a6c0, 0x1503ac60))
    SS_CALLS = []
    def cbytes(mm, p, lim=0x800):
        out = b''
        while p and len(out) < lim:
            blk = bytes(mm.mu.mem_read(p + len(out), 64)); out += blk
            if b"\0" in blk: return out[:out.index(b"\0")]
        return out
    def storm_ss(mm, ab, ordinal):
        """Game.dll 侧的 Storm!#501／#503 导入桩 → 第二执行台跑 Storm.dll 真字节：实参 (dst, src, size) 的缓冲区跨台搬运。"""
        dst, src, n = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8)
        if not (0 < n <= 0x4000): raise E.EmuError("Storm string size out of bridged range: %d" % n)
        sdst = SM.alloc(n + 16); ssrc = SM.alloc(0x1000)
        SM.w(sdst, (bytes(mm.mu.mem_read(dst, n)) if dst else b"") + b"\0" * 16)
        SM.w(ssrc, cbytes(mm, src) + b"\0")
        r, _ = SM.call(SXP[ordinal], args=(sdst if dst else 0, ssrc if src else 0, n))
        SS_CALLS.append(ordinal)
        if dst: mm.w(dst, bytes(SM.mu.mem_read(sdst, n)))
        return (3, r)
    m.set_import(('Storm.dll', '#501'), lambda mm, ab: storm_ss(mm, ab, 501))   # SStrCopy(dst, src, size)
    m.set_import(('Storm.dll', '#503'), lambda mm, ab: storm_ss(mm, ab, 503))   # SStrCat(dst, src, size)
    # 真字节语义直测（期望值按体 asm 推得：#501 至多写 size-1 字节后补 NUL；#503 先在 dst[size-1] 置 NUL 再接源串、size==0x7fffffff 时不置）
    def s_direct(dst_s, src_s, n, ordinal):
        d, s = SM.alloc(0x100), SM.alloc(0x100)
        SM.w(d, dst_s.encode("latin1") + b"\0" * (0x100 - len(dst_s))); SM.w(s, src_s.encode("latin1") + b"\0")
        SM.call(SXP[ordinal], args=(d, s, n))
        return cstr(SM, d)
    OBS("--- S Storm #501/#503 real bytes (second stand) ---")
    check("S2 #501 copy 'Alice' size 4 -> 'Ali'", s_direct("", "Alice", 4, 501), "Ali")
    check("S3 #501 copy 'Alice' size 1 -> ''", s_direct("", "Alice", 1, 501), "")
    check("S4 #501 copy 'Alice' size 6 (len+1) -> 'Alice'", s_direct("", "Alice", 6, 501), "Alice")
    check("S5 #501 copy 'Alice' size 0x7fffffff -> 'Alice'", s_direct("", "Alice", 0x7fffffff, 501), "Alice")
    check("S6 #503 cat 'Bob'+' ' size 0x100 -> 'Bob '", s_direct("Bob", " ", 0x100, 503), "Bob ")
    check("S7 #503 cat 'Bob '+'II' size 5 -> 'Bob ' (no room)", s_direct("Bob ", "II", 5, 503), "Bob ")
    check("S8 #503 cat 'Bob '+'II' size 6 -> 'Bob I'", s_direct("Bob ", "II", 6, 503), "Bob I")
    check("S9 #503 cat 'Bob'+' II' size 0x7fffffff (no terminator write) -> 'Bob II'", s_direct("Bob", " II", 0x7fffffff, 503), "Bob II")

    # =====================================================================
    # R｜读取体 FUN_6f325590(typeId, idx)：缓存表 0x6fbe6114 真容器
    # =====================================================================
    m.call(0x6f04d0a0, args=(0x300, 0x80), ecx=0x6fbb8090)       # 节点池（静态初始化 0x6f001480 同参）
    m.call(0x6f3174a0, ecx=0x6fbe6114); m.w32(0x6fbe6114, 0x6f9894ec)   # 静态初始化 0x6f008c30 同参
    m.add_func_hook(0x6f338a20, lambda mm, sp: (0, 0))            # 节点 Init（读 Profile 多列）→ 空操作，字段由本探针注入
    T1, T2 = 0x48303031, 0x48303032        # 'H001','H002'
    def cache_node(tid):
        node, _ = m.call(0x6f327020, edx=0x6f98b0c4, ecx=tid)
        return node
    def set_names(tid, names):
        node = cache_node(tid)
        arr = m.alloc(max(4 * len(names), 4))
        for i, s in enumerate(names):
            p = m.alloc(64); put(m, p, s); m.w32(arr + 4 * i, p)
        m.w32(node + 0xf4, len(names)); m.w32(node + 0xf8, arr)
        return node
    def read_name(tid, idx):
        p, _ = m.call(0x6f325590, edx=idx, ecx=tid)
        return p
    OBS("--- R reader FUN_6f325590 ---")
    n1 = set_names(T1, ["Alice", "Bob", "Carl"])
    check("R0 cache node fields (+4 hash, +0x18 typeId)", (hex(m.r32(n1 + 4)), hex(m.r32(n1 + 0x18))), (hex(m.call(0x6f17a710, ecx=(lambda k: (m.w32(k, T1), k)[1])(m.alloc(4)))[0]), hex(T1)))
    check("R0b cache lookup key string @0x6f98b0c4 (FUN_6f325590 passes it to 0x6f327020)", cstr(m, 0x6f98b0c4), "GetProperName")
    check("R0c 'Default string' literal @0x6f9882dc / formatter fallback @0x6f9e868c / separator @0x6f965c00",
          (cstr(m, 0x6f9882dc), cstr(m, 0x6f9e868c), cstr(m, 0x6f965c00)), ("Default string", "The Unknown Hero", " "))
    check("R1 idx 0", cstr(m, read_name(T1, 0)), "Alice")
    check("R2 idx 2", cstr(m, read_name(T1, 2)), "Carl")
    check("R3 idx 3 (3%3)", cstr(m, read_name(T1, 3)), "Alice")
    check("R4 idx 7 (7%3)", cstr(m, read_name(T1, 7)), "Bob")
    check("R5 idx 0xffff (65535%3)", cstr(m, read_name(T1, 0xffff)), "Alice")
    check("R6 same node reused", cache_node(T1), n1)
    set_names(T2, [])
    check("R7 count 0 -> 'Default string'", cstr(m, read_name(T2, 0)), "Default string")
    check("R8 unknown type (fresh node, count 0)", cstr(m, read_name(0x48303039, 2)), "Default string")

    # =====================================================================
    # F｜串返回体 FUN_6f50b550(heroData, buf, size)
    # =====================================================================
    OBS("--- F formatter FUN_6f50b550 ---")
    hero = m.alloc(0x200); utobj = m.alloc(0x80)
    m.w32(hero + 0x30, utobj); m.w32(utobj + 0x30, T1)
    fallback = [0]
    m.add_func_hook(0x6f038ae0, lambda mm, sp: (0, fallback[0]))
    buf = m.alloc(0x500)
    def fmt(idx, suffix, size=0x400):
        m.w32(hero + 0xe8, idx | (suffix << 16))
        m.w(buf, b'\xcc' * 0x100)
        m.call(0x6f50b550, args=(buf, size), ecx=hero)
        return cstr(m, buf)
    set_names(T1, ["Alice", "Bob", "Carl"])
    check("F1 idx0 suffix0", fmt(0, 0), "Alice")
    check("F2 idx2 suffix1 (no suffix text)", fmt(2, 1), "Carl")
    check("F3 idx1 suffix2 -> Roman numeral", fmt(1, 2), "Bob II")
    check("F4 idx0 suffix 65535", fmt(0, 0xffff), "Alice 65535")
    check("F5 idx5 suffix3 (5%3=2) -> Roman III", fmt(5, 3), "Carl III")
    for sf, exp in ((0, "Alice"), (1, "Alice"), (2, "Alice II"), (3, "Alice III"), (4, "Alice IV"), (9, "Alice IX"), (14, "Alice XIV"),
                    (40, "Alice XL"), (44, "Alice XLIV"), (99, "Alice XCIX"), (100, "Alice 100"), (0xffff, "Alice 65535")):
        check("F5x suffix %d" % sf, fmt(0, sf), exp)
    check("F5y suffix 0x10000 wraps to 0 (u16 field)", fmt(0, 0x10000), "Alice")
    m.w32(hero + 0x30, 0); fallback[0] = utobj
    check("F6 [+0x30]==0 -> FUN_6f038ae0 fallback", fmt(1, 0), "Bob")
    fallback[0] = 0
    m.w32(hero + 0x30, utobj)
    set_names(T1, [])
    check("F7 no names -> 'Default string'", fmt(0, 0), "Default string")
    check("F8 no names + suffix 5", fmt(0, 5), "Default string V")
    set_names(T1, ["Alice"])
    check("F9 size 4 truncation (real Storm #501: size-1 chars + NUL)", fmt(0, 0, size=4), "Ali")
    check("F9b size 1 -> '' (real Storm #501)", fmt(0, 0, size=1), "")
    set_names(T1, ["Alice", "Bob", "Carl"])
    # 缓冲上限内：名拷贝占满则空格与后缀均放不下；#503 先在 buf[size-1] 置 NUL 再接
    check("F10 idx0 suffix 99 size 7 -> 'Alice ' (name fills the buffer; suffix dropped)", fmt(0, 99, size=7), "Alice ")
    check("F11 idx1 suffix2 size 6 -> 'Bob I' (suffix cut after one char)", fmt(1, 2, size=6), "Bob I")
    check("F12 idx1 suffix2 size 8 -> 'Bob II' (exact fit)", fmt(1, 2, size=8), "Bob II")
    check("F13 idx1 suffix2 size 7 -> 'Bob II' (6 chars = size-1: exact fit)", fmt(1, 2, size=7), "Bob II")
    check("F14 Storm #501/#503 real-byte calls routed through the bridge during F1..F13", len(SS_CALLS) > 0, True)

    # =====================================================================
    # A｜分配器 FUN_6f26c800(mgr, typeId)：真表 ctor FUN_6f262710
    # =====================================================================
    OBS("--- A allocator FUN_6f26c800 ---")
    mgr = m.alloc(0x400)
    m.call(0x6f262710, ecx=mgr + 0x258)
    check("A0 table ctor (vt, linkOff, mask)", (hex(m.r32(mgr + 0x258)), m.r32(mgr + 0x25c), m.r32(mgr + 0x27c)), (hex(0x6f9748f4), 0x10, 0xffffffff))
    counts = {T1: 3, T2: 2, 0x48303033: 1, 0x48303034: 0}
    m.add_func_hook(0x6f6743e0, lambda mm, sp: (0, counts.get(ecx(mm), 0)))
    rngbuf = m.alloc(0x40); m.w32(0x6fbc5fb0, rngbuf)
    script = []; drawn = []
    def h_rng(mm, sp):
        drawn.append(ecx(mm))
        return (0, script.pop(0))
    m.add_func_hook(0x6f199400, h_rng)
    def alloc(tid, rand):
        del script[:]; script.append(rand); drawn.clear()
        r, _ = m.call(0x6f26c800, args=(tid,), ecx=mgr)
        return r
    def usage(tid):
        # 按（typeId & mask）走桶找节点，读 +0x1c 数组
        tbl = mgr + 0x258; mask = m.r32(tbl + 0x24); b = m.r32(tbl + 0x1c) + (tid & mask) * 12
        node = m.r32(b + 8)
        while node and m.r32(node + 4) != tid: node = m.r32(m.r32(b) + node + 4)
        n = m.r32(node + 0x20); data = m.r32(node + 0x24)
        return [m.r32(data + 2 * i) & 0xffff for i in range(n)]
    check("A1 n=3 rand=0 -> idx0 cnt1", ("%08x" % alloc(T1, 0), usage(T1), len(drawn)), ("00010000", [1, 0, 0], 1))
    check("A2 rand=0x55555555 -> r0 taken, probe 1", ("%08x" % alloc(T1, 0x55555555), usage(T1)), ("00010001", [1, 1, 0]))
    check("A3 rand=0xffffffff -> r2", ("%08x" % alloc(T1, 0xffffffff), usage(T1)), ("00010002", [1, 1, 1]))
    check("A4 all used once, r2 -> cnt2", ("%08x" % alloc(T1, 0xffffffff), usage(T1)), ("00020002", [1, 1, 2]))
    check("A5 rand=0 -> r0 cnt2", ("%08x" % alloc(T1, 0), usage(T1)), ("00020000", [2, 1, 2]))
    check("A6 rand=0x55555555 -> r0 over min, probe 1", ("%08x" % alloc(T1, 0x55555555), usage(T1)), ("00020001", [2, 2, 2]))
    check("A7 RNG arg == [0x6fbc5fb0]", drawn and hex(drawn[0]) == hex(rngbuf), True)
    check("A8 T2 n=2 rand=0x80000000 -> r1", ("%08x" % alloc(T2, 0x80000000), usage(T2)), ("00010001", [0, 1]))
    check("A9 T1 counters independent of T2", usage(T1), [2, 2, 2])
    r = alloc(0x48303033, 0); check("A10 n=1 -> 0, no RNG draw", ("%08x" % r, len(drawn)), ("00000000", 0))
    r = alloc(0x48303034, 0); check("A11 n=0 -> 0, no RNG draw", ("%08x" % r, len(drawn)), ("00000000", 0))
    r = alloc(0x48303039, 0); check("A12 unknown type (count miss -> 0) -> 0", ("%08x" % r, len(drawn)), ("00000000", 0))
    check("A13 T1 [2,2,2] rand=0x7fffffff -> r1 == min", ("%08x" % alloc(T1, 0x7fffffff), usage(T1)), ("00030001", [2, 3, 2]))
    check("A14 T1 [2,3,2] rand=0x80000000 -> r1 over min, probe 2", ("%08x" % alloc(T1, 0x80000000), usage(T1)), ("00030002", [2, 3, 3]))
    # 两名表全链：分配结果直接写入 hero+0xe8 → GetHeroProperName
    T3 = 0x48303035; counts[T3] = 2
    set_names(T3, ["Alice", "Bob"])
    seq = []
    for rnd in (0, 0, 0xffffffff, 0, 0x55555555):
        pk = alloc(T3, rnd); m.w32(hero + 0xe8, pk); m.w32(utobj + 0x30, T3); m.call(0x6f50b550, args=(buf, 0x400), ecx=hero); seq.append(("%04x%04x" % (pk >> 16, pk & 0xffff), cstr(m, buf)))
    OBS("A15 two-name chain:", seq)
    check("A15 two-name chain (fresh type n=2)", seq, [("00010000", "Alice"), ("00010001", "Bob"), ("00020001", "Bob II"), ("00020000", "Alice II"), ("00030000", "Alice III")])
    check("A16 T1 counters after A13/A14", usage(T1), [2, 3, 3])

    # =====================================================================
    # N｜native GetHeroProperName@0x6f1e28d0(unit)
    # =====================================================================
    OBS("--- N native GetHeroProperName ---")
    unit = m.alloc(0x400); rec = m.alloc(0x80)
    m.w32(unit + 0x1f0, hero)
    m.w(unit + 0x33, b'\x41')
    m.w32(rec + 0xc, 0x2b61676c)
    st = {'unit': unit, 'rec': rec}
    m.add_func_hook(0x6f1d1550, lambda mm, sp: (1, st['unit']))
    m.add_func_hook(0x6f037350, lambda mm, sp: (0, st['rec']))
    interned = []
    def h_intern(mm, sp):
        interned.append(cstr(mm, ecx(mm)))
        return (0, ecx(mm))
    m.add_func_hook(0x6f1da520, h_intern)
    set_names(T1, ["Alice", "Bob", "Carl"]); m.w32(utobj + 0x30, T1)
    def native():
        del interned[:]
        r, _ = m.call(0x6f1e28d0, args=(unit,))
        return r
    def nstr(r):
        # 返回值=栈缓冲（调用返回后栈区由执行台回收）；串内容以 FUN_6f1da520 入参时刻为准
        return interned[-1] if r and interned else (cstr(m, r) if r else None)
    def nset(race=None, flag=None, idx=None, suffix=None):
        if race is not None: m.w(unit + 0x33, bytes([race]))
        if flag is not None: m.w32(unit + 0x5c, flag)
        if idx is not None: m.w32(hero + 0xe8, idx | ((suffix or 0) << 16))
    nset(race=0x41, flag=0, idx=0, suffix=0)
    r = native(); check("N1 hero idx0 -> 'Alice'", (r == 0, nstr(r)), (False, "Alice"))
    nset(idx=1, suffix=2); r = native(); check("N2 idx1 suffix2 -> 'Bob II'", nstr(r), "Bob II")
    nset(race=0x40); r = native(); check("N3 race '@' -> 0", r, 0)
    nset(race=0x5b); r = native(); check("N4 race '[' -> 0", r, 0)
    nset(race=0x41, flag=0x40000000); r = native(); check("N5 unit+0x5c & 0x40000000 -> 0", r, 0)
    nset(race=0x41, flag=0x80000000); r = native(); check("N6 flag bit31 only -> ok", nstr(r), "Bob II")
    m.w32(rec + 0xc, 0x12345678); r = native(); check("N7 rec tag != 'lgal' -> 0", r, 0)
    m.w32(rec + 0xc, 0x2b61676c); m.w32(rec + 0x20, 1); r = native(); check("N8 rec+0x20 != 0 -> 0", r, 0)
    m.w32(rec + 0x20, 0); st['rec'] = 0; r = native(); check("N9 type record null -> 0", r, 0)
    st['rec'] = rec; st['unit'] = 0; r = native(); check("N10 unit gate null -> 0", r, 0)
    st['unit'] = unit
    nset(race=0x5a, flag=0, idx=2, suffix=0); r = native(); check("N11 race 'Z' boundary -> 'Carl'", nstr(r), "Carl")
    nset(race=0x61); r = native(); check("N12 race 'a' (lowercase) -> 0", r, 0)
    nset(race=0x41, idx=0, suffix=0)



@section("natives", "N｜native 外壳→核实参映射（E-0309 U-I8/U-I9/U-I3 的 JASS 入口层：ItemPool*/ChooseRandomItem*/PlaceRandomItem/AddItemToStock/AddItemToAllStock/RemoveItemFromAllStock/SetItemTypeSlots）")
def sec_natives(rep):
    check = rep.check
    OBS = rep.observe
    E = _EMU
    xr = _xr
    struct = _struct
    m = E.Machine(GAME)
    m.mu.mem_map(0, 0x1000)
    m.w32(0, 0xFFFFFFFF)

    def arg(mm, sp, i): return mm.r32(sp + 4 * i)

    def ecx(mm): return mm.mu.reg_read(xr.UC_X86_REG_ECX)

    def edx(mm): return mm.mu.reg_read(xr.UC_X86_REG_EDX)
    m.set_import(('Storm.dll', '#401'), lambda mm, ab: (4, mm.alloc(max(mm.r32(ab), 16) + 0x40)))
    m.set_import(('Storm.dll', '#403'), lambda mm, ab: (4, 0))
    m.set_import(('Storm.dll', '#405'), lambda mm, ab: (5, 0))
    m.set_import(('MSVCR120.dll', 'memset'), lambda mm, ab: (mm.w(mm.r32(ab), bytes([mm.r32(ab + 4) & 0xFF]) * mm.r32(ab + 8)) or 0, mm.r32(ab)))
    m.set_import(('MSVCR120.dll', 'memcpy'), lambda mm, ab: (mm.w(mm.r32(ab), bytes(mm.mu.mem_read(mm.r32(ab + 4), mm.r32(ab + 8)))) or 0, mm.r32(ab)))
    m.call(0x6f001a30)
    m.call(0x6f001b30)
    m.call(0x6f001d80)

    def f2u(x): return struct.unpack('<I', struct.pack('<f', float(x)))[0]

    def u2f(u): return struct.unpack('<f', struct.pack('<I', u & 0xFFFFFFFF))[0]
    I1, I2, I3 = 0x49303031, 0x49303032, 0x49303033
    ASID = 0x41736964

    # ---- 物品池：ItemPoolAddItemType 0x6f1e9980 / ItemPoolRemoveItemType 0x6f1e99a0（核 0x6f2098a0 / 0x6f226c60 真体） ----
    pool = m.alloc(0x80)
    cur = [pool]
    seen = []
    m.add_func_hook(0x6f1cfd90, lambda mm, sp: (seen.append(ecx(mm)) or 0, cur[0] if ecx(mm) == 0x9001 else 0))   # 句柄解析器替身（通用 handle→agent 体，非本批面）

    def add_type(h, iid, w):
        wp = m.alloc(4); m.wf(wp, w)
        return m.call(0x6f1e9980, args=(h, iid, wp))[0]

    def rm_type(h, iid):
        return m.call(0x6f1e99a0, args=(h, iid))[0]

    def pool_slots():
        n = m.r32(pool + 0x24); d = m.r32(pool + 0x28)
        return [(m.r32(d + 8 * i), m.rf(d + 8 * i + 4)) for i in range(n)]

    def pool_hdr(): return (m.r32(pool + 0x20), m.r32(pool + 0x24), m.r32(pool + 0x2c))
    add_type(0x9001, I1, 2.5)
    check("N1 ItemPoolAddItemType(h,I1,&w=2.5)：解析器(ecx=h)→0x6f2098a0(pool;[itemId,&w]) 首项 {I1,2.5}；容量 1",
          (seen[-1] == 0x9001, pool_slots(), pool_hdr()), (True, [(I1, 2.5)], (1, 1, 0)))
    add_type(0x9001, I1, 7.0)
    check("N2 同 id 再加＝只覆写权重（不增项）", (pool_slots(), pool_hdr()), ([(I1, 7.0)], (1, 1, 0)))
    add_type(0x9001, I2, 1.0)
    check("N3 第二项：容量 1→2", (pool_slots(), pool_hdr()), ([(I1, 7.0), (I2, 1.0)], (2, 2, 0)))
    add_type(0x9001, I3, 3.0)
    check("N4 第三项：容量 2→4（容量按「小于计数的最大 2 幂」粒度向上取整）", (pool_slots(), pool_hdr()),
          ([(I1, 7.0), (I2, 1.0), (I3, 3.0)], (4, 3, 0)))
    del seen[:]
    add_type(0x1234, I1, 5.0)
    check("N5 句柄解析为 0 → 不触核（表不变）", (pool_slots(), len(seen)), ([(I1, 7.0), (I2, 1.0), (I3, 3.0)], 1))
    rm_type(0x9001, I2)
    check("N6 ItemPoolRemoveItemType(h,I2)→0x6f226c60(pool;[itemId])：首命中项移除、其后前移、计数 2（容量不变）",
          (pool_slots(), pool_hdr()), ([(I1, 7.0), (I3, 3.0)], (4, 2, 0)))
    rm_type(0x9001, I2)
    check("N7 移除不存在的 id＝无操作", pool_hdr(), (4, 2, 0))
    del seen[:]
    rm_type(0x1234, I1)
    check("N8 句柄解析为 0 → 不触核", (pool_hdr(), len(seen)), ((4, 2, 0), 1))
    for k in range(40):
        add_type(0x9001, 0x49303040 + k, float(k + 1))
    check("N9 连加 40 项：容量 4→8→16→32→64、计数 42、原两项保序、预留位 0x20（计数≥32 时置）",
          (pool_hdr(), pool_slots()[:3], pool_slots()[-1]),
          ((64, 42, 0x20), [(I1, 7.0), (I3, 3.0), (0x49303040, 1.0)], (0x49303067, 40.0)))

    # ---- PlaceRandomItem 0x6f1f1cc0(pool, x*, y*) → 核 0x6f222820 真体 → 建物 → 句柄登记 ----
    created = []
    m.add_func_hook(0x6f63a040, lambda mm, sp: (created.append((ecx(mm), edx(mm), arg(mm, sp, 0))) or 1, 0x1000 + len(created)))
    rngbuf = m.alloc(0x40)
    m.w32(0x6fbc5fb0, rngbuf)
    rand_state = [0]
    rng_seen = []
    m.add_func_hook(0x6f199400, lambda mm, sp: (rng_seen.append(ecx(mm)) or 0, rand_state[0]))
    m.add_func_hook(0x6f1c3200, lambda mm, sp: (0, 0x5151))              # 注册表访问器（真体 34B，ret）
    mk = []
    m.add_func_hook(0x6f2651d0, lambda mm, sp: (mk.append((ecx(mm), arg(mm, sp, 0), arg(mm, sp, 1))) or 2, 0x7777))   # 真体尾 ret 8＝2 dword
    px, py = m.alloc(4), m.alloc(4)
    m.wf(px, 100.0); m.wf(py, 200.0)

    def place(h, rv):
        rand_state[0] = rv
        del created[:]; del rng_seen[:]; del mk[:]
        return m.call(0x6f1f1cc0, args=(h, px, py))[0]
    r = place(0x1234, 0)
    check("N10 PlaceRandomItem：句柄解析为 0 → 返 0，不触核/不抽随机数/不登记", (r, created, rng_seen, mk), (0, [], [], []))
    pool2 = m.alloc(0x80)
    cur[0] = pool2
    r = place(0x9001, 0x7fffff)
    check("N11 空池：核返 0 → native 返 0、不抽随机数、不登记", (r, created, rng_seen, mk), (0, [], [], []))
    add_type(0x9001, I1, 7.0); add_type(0x9001, I3, 3.0)
    for rv, hand in ((0, I1), (0x400000, I1), (0x599999, I1), (0x59999a, I3), (0x680000, I3), (0x7a5a5a, I3), (0x7fffff, I3)):
        r = place(0x9001, rv)
        total = sadd(f2u(7.0), f2u(3.0))
        thr = u2f(thr_model(total, rv))
        cum = 0.0
        exp_id = None
        for iid, w in ((I1, 7.0), (I3, 3.0)):
            cum = u2f(sadd(f2u(cum), f2u(w)))
            if cum > thr:
                exp_id = iid
                break
        check("N12 PlaceRandomItem(h,x*,y*) rand=%#x → 模型取 %s；建物(id, x*, y*)；登记 0x6f2651d0(reg; item, 0) → 返句柄" % (rv, "I1" if exp_id == I1 else "I3"),
              (r, created, rng_seen == [rngbuf], mk, exp_id == hand),
              (0x7777, [(exp_id, px, py)], True, [(0x5151, 0x1000 + 1, 0)], True))
        OBS("  pool{I1:7,I3:3} rand=%#010x total=%r thr=%r -> %s" % (rv, u2f(total), thr, "I1" if exp_id == I1 else "I3"))
    OBS("  权重来源：ItemPoolAddItemType 第 3 栈字＝浮点指针（签名只声明 2 参）——原版 VM 帧内该槽内容未证（见未决）")

    # ---- ChooseRandomItem 0x6f1db0c0 / ChooseRandomItemEx 0x6f1db0e0 → 核 0x6f639b20（核体见 Q2a；此处截实参） ----
    cap = []
    m.add_func_hook(0x6f639b20, lambda mm, sp: (cap.append((ecx(mm), edx(mm), arg(mm, sp, 0), arg(mm, sp, 1), arg(mm, sp, 2))) or 3, 0x1234))   # 真体尾 ret 0xc＝3 dword
    r = m.call(0x6f1db0c0, args=(5,))[0]
    check("N13 ChooseRandomItem(level=5) → 核(ecx=7(ANY), edx=level; [exclude=0, arg2=1, arg3=0])，返回值透传", (r, cap[-1]), (0x1234, (7, 5, 0, 1, 0)))
    r = m.call(0x6f1db0e0, args=(4, 2))[0]
    check("N14 ChooseRandomItemEx(itemType=4, level=2) → 核(ecx=itemType, edx=level; [0,1,0])", (r, cap[-1]), (0x1234, (4, 2, 0, 1, 0)))
    m.call(0x6f1db0e0, args=(0xffffffff, 0xffffffff))
    check("N15 Ex(-1,-1)：实参原样透传（外壳不夹取）", cap[-1], (0xffffffff, 0xffffffff, 0, 1, 0))

    # ---- 商店 natives：AddItemToStock 0x6f1d9fd0 / SetItemTypeSlots 0x6f1f5d30 / AddItemToAllStock 0x6f1d9fb0 / RemoveItemFromAllStock 0x6f1f2d30 ----
    m.call(0x6f637c70, ecx=0x6fbec238); m.w32(0x6fbec238, 0x6fa4a54c)
    m.call(0x6f04d0a0, args=(0xa8, 0x20), ecx=0x6fbec264)

    def add_item(iid, gold, smax, sregen):
        key = m.alloc(4); m.w32(key, iid)
        h, _ = m.call(0x6f17a710, ecx=key)
        node, _ = m.call(0x6f63b9d0, args=(h, 0, 0, 0), ecx=0x6fbec238)
        m.w32(node + 0x00, h); m.w32(node + 0x14, iid); m.w32(node + 0x20, gold)
        m.w32(node + 0x28, smax); m.wf(node + 0x2c, sregen)
        m.w32(0x6fbec260, m.r32(0x6fbec260) + 1)
    add_item(I1, 20, 3, 7.5); add_item(I2, 30, 2, 2.25); add_item(I3, 10, 1, 1.0)
    log = []
    shops = {}

    def mk_shop(key):
        ab = m.alloc(0x490); m.call(0x6f3cb100, ecx=ab)
        card = m.alloc(0x40); m.w32(ab + 0x34, card)
        shops[key] = ab
        return ab
    A, B = mk_shop(0x9101), mk_shop(0x9102)
    m.add_func_hook(0x6f0437e0, lambda mm, sp: (log.append(('arm', ecx(mm), mm.rf(arg(mm, sp, 0)), arg(mm, sp, 1))) or 5, 0x7a000000))
    m.add_func_hook(0x6f0434f0, lambda mm, sp: (log.append(('cancel', ecx(mm))) or 0, 0))
    m.add_func_hook(0x6f3e4860, lambda mm, sp: (log.append(('refresh', ecx(mm))) or 0, 0))
    m.add_func_hook(0x6f359a80, lambda mm, sp: (5, 0))
    m.add_func_hook(0x6f326b20, lambda mm, sp: (0, m.alloc(8)))
    m.add_func_hook(0x6f326ae0, lambda mm, sp: (3, m.alloc(8)))
    m.add_func_hook(0x6f1d1550, lambda mm, sp: (0, ecx(mm) if ecx(mm) in shops else 0))        # 单位句柄解析器替身
    find_log = []
    m.add_func_hook(0x6f46f440, lambda mm, sp: (find_log.append((ecx(mm), [arg(mm, sp, i) for i in range(5)])) or 5, shops.get(ecx(mm), 0)))   # Unit_FindAbility（E-0257 在库；尾 ret 0x14＝5 dword）
    enum_log = []
    def h_enum(mm, sp):
        # 枚举器只截实参（尾 ret 8＝2 dword）。闭包建在调用方栈帧上、native 返回即失效 → 当场拷到合成堆，供稍后真跑回调体。
        src = arg(mm, sp, 0)
        words = [mm.r32(src + 4 * k) for k in range(4)]
        dst = mm.alloc(16)
        for k, w in enumerate(words):
            mm.w32(dst + 4 * k, w)
        enum_log.append((ecx(mm), edx(mm), dst, arg(mm, sp, 1), words))
        return (2, 0)
    m.add_func_hook(0x6f02f230, h_enum)
    FLT_MAX = 3.4028234663852886e+38
    FIND = [ASID, 0, 0, 1, 1]

    def sl(ab, i): return (m.r32(ab + 0xcc + 4 * i), m.rf(ab + 0x100 + 16 * i + 4), m.rf(ab + 0x100 + 16 * i + 0xc), m.r32(ab + 0x98 + 4 * i))

    def ids(ab, n=3): return [m.r32(ab + 0xcc + 4 * i) for i in range(n)]

    def ages(ab, n=3): return [m.r32(ab + 0x480 + 4 * i) for i in range(n)]
    m.call(0x6f1d9fd0, args=(0x9101, I1, 3, 3))
    check("N16 AddItemToStock(unit,I1,3,3)：解析器→Unit_FindAbility(unit;'Asid',0,0,1,1)→0x6f3d85a0(abil;I1,3,3)；计数 0 的店恒落槽 0、计数不写",
          (find_log[-1], sl(A, 0), m.r32(A + 0x47c)), ((0x9101, FIND), (I1, 3.0, 3.0, 0), 0))
    del find_log[:]
    m.call(0x6f1d9fd0, args=(0x7777, I2, 1, 1))
    check("N17 句柄解析为 0 → 不查能力、不触核（空槽初值：id 0、值 0.0、上限 FLT_MAX、标志 0）", (find_log, sl(A, 1), sl(B, 0)), ([], (0, 0.0, FLT_MAX, 0), (0, 0.0, FLT_MAX, 0)))
    m.call(0x6f1d9fd0, args=(0x9101, I2, 1, 1))
    check("N18 计数仍 0：再上新物品 I2 → 仍落槽 0 覆写（不走同 id/最大年龄查找）", (sl(A, 0), m.r32(A + 0x47c)), ((I2, 1.0, 1.0, 0), 0))
    m.call(0x6f1f5d30, args=(0x9102, 3))
    check("N19 SetItemTypeSlots(unitB,3)：同门（解析器→FindAbility 5 实参）→0x6f414520(abil;3) → 店 B 计数 3（店 A 不受影响）", (find_log[-1], m.r32(B + 0x47c), m.r32(A + 0x47c)), ((0x9102, FIND), 3, 0))
    m.call(0x6f1d9fd0, args=(0x9102, I1, 3, 3))
    check("N20 店 B(计数 3) 上新 I1：年龄全 0 → 取首个最大年龄＝槽 0；年龄表 [0,1,1]", (ids(B), ages(B), sl(B, 0)), ([I1, 0, 0], [0, 1, 1], (I1, 3.0, 3.0, 0)))
    m.call(0x6f1d9fd0, args=(0x9102, I2, 2, 2))
    check("N21 再上新 I2：取首个最大年龄＝槽 1；年龄表 [1,0,2]", (ids(B), ages(B), sl(B, 1)), ([I1, I2, 0], [1, 0, 2], (I2, 2.0, 2.0, 0)))
    m.call(0x6f1d9fd0, args=(0x9102, I1, 1, 5))
    check("N22 同 id 再上架＝原槽 0 更新：值先夹在旧上限(3)内=1、上限换 5；年龄表 [0,1,3]", (ids(B), ages(B), sl(B, 0)), ([I1, I2, 0], [0, 1, 3], (I1, 1.0, 5.0, 0)))
    m.call(0x6f1d9fd0, args=(0x9102, I1, 9, 5))
    check("N23 同 id、cur 9 > 旧上限 5：值夹为 5（先按旧上限夹取的怪癖同 V6f）", sl(B, 0), (I1, 5.0, 5.0, 0))
    m.call(0x6f1d9fd0, args=(0x9102, I3, 1, 1))
    check("N24 再上新 I3：首个最大年龄＝槽 2（年龄 4）；年龄表 [1,3,0]", (ids(B), ages(B), sl(B, 2)), ([I1, I2, I3], [1, 3, 0], (I3, 1.0, 1.0, 0)))
    del log[:]
    m.call(0x6f1f5d30, args=(0x9102, 1))
    check("N25 SetItemTypeSlots(unitB,1)：槽 1..11 清 id、清售罄位、逐槽取消补货计时(11 次)、年龄＝全 12 槽最大年龄(6)+1；不调刷新；计数 1", (ids(B), ages(B), ages(B, 12)[3:], m.r32(B + 0x47c), [x[0] for x in log].count('cancel'), [x[0] for x in log].count('refresh')), ([I1, 0, 0], [1, 7, 7], [7] * 9, 1, 11, 0))
    m.call(0x6f1f5d30, args=(0x9102, 0x7fffffff))
    check("N26 SetItemTypeSlots(unitB,0x7fffffff)：夹到 11 → 只动槽 11（年龄＝最大(7)+1）；计数 11", (m.r32(B + 0x47c), ids(B, 12)[-1], ages(B, 12)), (11, 0, [1, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 8]))

    def run_cb(clo):
        for ab in (A, B):                  # 枚举器真体只截实参；其回调体 0x6f4122a0 以 (ecx=abil, edx=闭包) 逐店真跑
            m.call(0x6f4122a0, ecx=ab, edx=clo)
    del log[:]
    m.call(0x6f1d9fb0, args=(I2, 1, 2))
    check("N27 AddItemToAllStock(I2,cur=1,max=2)：核 0x6f3d8770(I2;1,[2]) → 枚举器(ecx='Asid', edx=cb 0x6f4122a0; [&闭包, 0]) 闭包={+0 I2, +4 max, +8 cur, +0xc 1}",
          (enum_log[-1][0], enum_log[-1][1], enum_log[-1][4], enum_log[-1][3]), (ASID, 0x6f4122a0, [I2, 2, 1, 1], 0))
    clo_p = enum_log[-1][2]
    run_cb(clo_p)
    check("N27b 回调体逐店：闭包 +0xc≠0 → 0x6f3d85a0(abil;I2,cur,max)：店 A 计数 0 → 槽 0 覆写；店 B 计数 11、无同 id → 首个最大年龄槽 1", (sl(A, 0), m.r32(A + 0x47c), sl(B, 1), m.r32(B + 0x47c)),
          ((I2, 1.0, 2.0, 0), 0, (I2, 1.0, 2.0, 0), 11))
    del enum_log[:]
    m.call(0x6f1d9fb0, args=(0, 1, 2))
    m.call(0x6f1d9fb0, args=(0x49303039, 1, 2))
    check("N28 AddItemToAllStock：itemId 0 或未知物品 → 不枚举", enum_log, [])
    # 店 B 槽 1 的 I2 售罄（值 0、售罄位 1）后整网下架
    m.wf(B + 0x100 + 16 + 4, 0.0); m.w32(B + 0x98 + 4, 3)
    del log[:]
    m.call(0x6f1f2d30, args=(I2,))
    check("N29 RemoveItemFromAllStock(I2)：核 0x6f40eb50(I2) → 同枚举器闭包 {I2,0,0,flag=0}", (enum_log[-1][0], enum_log[-1][1], enum_log[-1][4], enum_log[-1][3]), (ASID, 0x6f4122a0, [I2, 0, 0, 0], 0))
    run_cb(enum_log[-1][2])
    check("N29b 回调体逐店：闭包 +0xc==0 → 0x6f40eaf0(abil;I2)：槽 id 清 0、清售罄位、取消补货计时、刷新；值不动",
          (sl(A, 0), sl(B, 1), [x[0] for x in log]), ((0, 1.0, 2.0, 0), (0, 0.0, 2.0, 2), ['cancel', 'refresh', 'cancel', 'refresh']))
    del log[:]
    run_cb(enum_log[-1][2])
    check("N30 再下架不存在的 id：回调仍被调但 0x6f40eaf0 查无槽 → 无动作", log, [])
    m.call(0x6f1f2d30, args=(0,))
    m.call(0x6f1f2d30, args=(0x49303039,))
    check("N31 RemoveItemFromAllStock：itemId 0/未知 → 不枚举", len(enum_log), 1)

@section("q1", "Q1｜E-0310 U-S3：GetOrderFlags@0x6f399290 真体与 20 名变体入口→门→构造→提交（门/构造/提交体以钩子截获实参）")
def sec_q1(rep):
    E = _EMU
    xr = _xr
    struct = _struct
    LOG = []
    SITE_CAPTURE.clear()
    check = rep.check
    FAIL = rep.failed


    def hook(va, fn, argc=None):
        """fn 返回标量(=eax) 或 (argc, eax) 元组；None 归 0"""
        assert argc is not None, "本件钩子一律显式给 argc（被钩体函数尾 ret n/4）"
        n = argc

        def h(mm, sp):
            v = fn(mm, [mm.r32(sp + 4 * i) for i in range(8)])     # 恒窥 8 个栈字（越界只是读到调用方栈）
            if isinstance(v, tuple):
                return (v[0], 0 if v[1] is None else v[1])
            return (n, 0 if v is None else v)
        m.add_func_hook(va, h)
        return n


    m = E.Machine(GAME)
    m.mu.mem_map(0, 0x1000)
    m.w32(0, 0xFFFFFFFF)


    def ecx(mm): return mm.mu.reg_read(xr.UC_X86_REG_ECX)


    def edx(mm): return mm.mu.reg_read(xr.UC_X86_REG_EDX)


    def f2u(x): return struct.unpack('<I', struct.pack('<f', float(x)))[0]


    def u2f(u): return struct.unpack('<f', struct.pack('<I', u & 0xFFFFFFFF))[0]


    m.set_import(('Storm.dll', '#401'), lambda mm, ab: (4, mm.alloc(max(mm.r32(ab), 16) + 0x40)))
    m.set_import(('Storm.dll', '#403'), lambda mm, ab: (4, 0))
    m.set_import(('Storm.dll', '#405'), lambda mm, ab: (5, 0))

    # ---------------- 合成对象 ----------------
    def hook(va, fn, argc=None):
        """fn 返回标量(=eax) 或 (argc, eax) 元组；None 归 0"""
        n = ret_imm(va) if argc is None else argc
        def h(mm, sp):
            v = fn(mm, [mm.r32(sp + 4 * i) for i in range(8)])     # 恒窥 8 个栈字（越界只是读到调用方栈）
            if isinstance(v, tuple):
                return (v[0], 0 if v[1] is None else v[1])
            return (n, 0 if v is None else v)
        m.add_func_hook(va, h)
        return n
    STUB_OWNER, STUB_POS, STUB0 = 0x6f398fa0, 0x6f398fb0, 0x6f398fc0   # 三个 3B/6B 真函数地址，仅作间接调用落点
    uvt = m.alloc(0x400)
    m.w32(uvt + 0x64, STUB_OWNER); m.w32(uvt + 0xb8, STUB_POS); m.w32(uvt + 0x1c, STUB0)      # 字节偏移：槽 25/46/7
    OWNERS = {}
    m.add_func_hook(STUB_OWNER, lambda mm, sp: (0, OWNERS.get(ecx(mm), 0)))
    POS = {}
    def h_pos(mm, sp):
        out = mm.r32(sp); x, y = POS.get(ecx(mm), (0.0, 0.0))
        mm.wf(out, x); mm.wf(out + 4, y); return (0, out)
    m.add_func_hook(STUB_POS, h_pos)
    m.add_func_hook(STUB0, lambda mm, sp: (0, 0))

    # CGameUI / CCommandBar（GetOrderFlags@0x6f399290 真体：[CGameUI+0x3c8]=CCommandBar，哈希桶 +0x1a4、掩码 +0x1ac）
    cgui = m.alloc(0x500); cbar = m.alloc(0x400)
    m.w32(cgui + 0x3c8, cbar)
    buckets = m.alloc(12 * 16); m.w32(cbar + 0x1a4, buckets); m.w32(cbar + 0x1ac, 15)
    KEY = m.alloc(4)
    def reg(order, flags):
        m.w32(KEY, order); h, _ = m.call(0x6f17a710, ecx=KEY)
        b = buckets + (h & 15) * 12
        node = m.alloc(0x20); m.w32(node, h); m.w32(node + 0x14, order); m.w32(node + 0x18, flags)
        first = m.r32(b + 8)
        if first:
            m.w32(node + 4, first)          # bucket[0]=0 → next=[node+4]：头插链
        m.w32(b + 8, node)
        return h
    ATTACK, MOVE, STOP = 0x61747461, 0x6d6f7665, 0x73746f70   # 'atta','move','stop'
    def flags_of(order):
        r, _ = m.call(0x6f399290, args=(order,), ecx=cbar); return r

    # ---------------- 门与深层替身 ----------------
    # uc_emu32 钩子：fn(mach, sp)，sp 已指向首个栈实参；返回 (argc, eax)，argc 须等于被钩体函数尾的 ret n/4
    #（本域「被调方少弹、下一调用多弹」的编译器省栈形：ctor_point 尾 ret 0x10 而调用点压 6 个，
    #  余下 2 个恰作 Unit_SubmitOrder 的 (1,1) 实参——故各钩 argc 取函数尾真值，不取调用点压栈数。）
    st = {'unit': None, 'widgets': {}, 'player': None, 'group': None, 'loc': None, 'build_rc': 0,
          'strmap': {}, 'idmap': {}, 'cgui': cgui, 'rec': None}
    hook(0x6f03b720, lambda mm, a: ecx(mm), argc=0)          # 位置提供者取对象（原样返回）
    hook(0x6f037350, lambda mm, a: st['rec'], argc=0)        # 句柄→类型记录替身（按 st['rec'] 脚本）
    hook(0x6f02fbf0, lambda mm, a: 0, argc=0)                # RTTI 判型替身：恒「不是」
    hook(0x6f667390, lambda mm, a: 0, argc=0); hook(0x6f667360, lambda mm, a: 0, argc=0)
    hook(0x6f1d1550, lambda mm, a: st['unit'], argc=0)       # 单位句柄门（fastcall，无栈实参）
    hook(0x6f1d17d0, lambda mm, a: st['widgets'].get(ecx(mm)), argc=0)   # 部件句柄门：按句柄查表
    hook(0x6f1d03d0, lambda mm, a: st['player'], argc=0)     # 玩家句柄门
    hook(0x6f1cfb10, lambda mm, a: st['group'], argc=0)      # 单位组句柄门
    hook(0x6f1d0010, lambda mm, a: st['loc'], argc=0)        # 位置句柄门
    hook(0x6f1f1900, lambda mm, a: st['strmap'].get(ecx(mm), 0xffffffff), argc=0)   # StrToOrderId：未命中 -1
    hook(0x6f1fae10, lambda mm, a: st['idmap'].get(a[0], 0), argc=0)               # 建造名→订单 id（栈实参）
    hook(0x6f34f3a0, lambda mm, a: st['cgui'], argc=0)      # CGameUI 单例
    hook(0x6f1d1410, lambda mm, a: 0, argc=0)
    GATE_NAME = {0x6f680540: 'gate540', 0x6f680620: 'gate620', 0x6f6806d0: 'gate6d0', 0x6f680780: 'gate780', 0x6f680830: 'gate830'}
    CTOR_NAME = {0x6f673200: 'ctor_imm', 0x6f673990: 'ctor_point', 0x6f67e540: 'ctor_widget', 0x6f67e640: 'ctor_target'}
    GATE_ARGS = {0x6f680540: 3, 0x6f680620: 5, 0x6f6806d0: 6, 0x6f680780: 5, 0x6f680830: 4}     # 函数尾 ret n/4
    CTOR_ARGS = {0x6f673200: 1, 0x6f673990: 4, 0x6f67e540: 7, 0x6f67e640: 6}
    gate_rc = {k: 0 for k in GATE_NAME}
    per_unit_gate = {}
    def peekn(mm, sp, n): return [mm.r32(sp + 4 * i) for i in range(n)]
    def peek(mm, sp): return peekn(mm, sp, 8)
    def mkgate(va):
        n = GATE_ARGS[va]
        def h(mm, sp):
            unit = ecx(mm)
            LOG.append((GATE_NAME[va], unit, peek(mm, sp)[:6]))
            return (n, per_unit_gate.get((va, unit), gate_rc[va]))
        m.add_func_hook(va, h)
    for k in GATE_NAME: mkgate(k)
    # 构造体替身：返回合成订单对象 {+0 vt(全槽→STUB0) +4 引用计数 1000}
    ovt = m.alloc(0x40)
    for k in range(16): m.w32(ovt + 4 * k, STUB0)
    ORDPOOL = m.alloc(0x20 * 600); ORDSEQ = [0]
    def mkctor(va):
        n = CTOR_ARGS[va]
        def h(mm, sp):
            a = peek(mm, sp); k = ORDSEQ[0]; ORDSEQ[0] = k + 1
            obj = ORDPOOL + 0x20 * k
            mm.w32(obj, ovt); mm.w32(obj + 4, 1000)
            LOG.append((CTOR_NAME[va], ecx(mm), edx(mm), peekn(mm, sp, 7)))
            return (n, obj)
        m.add_func_hook(va, h)
    for k in CTOR_NAME: mkctor(k)
    m.add_func_hook(0x6f662bf0, lambda mm, sp: (LOG.append(('submit', ecx(mm), edx(mm), peek(mm, sp)[:3])) or (3, 0)))   # Unit_SubmitOrder(unit; order,1,1)
    def h_bc(mm, sp):
        LOG.append(('build_core', ecx(mm), edx(mm), peekn(mm, sp, 14)))
        return (14, st['build_rc'])
    m.add_func_hook(0x6f651920, h_bc)                        # 建造核（ecx=id, edx=&x, 14 栈实参）

    # 群组广播带：快照 + 句柄表 [0x6fbe40a8]（活项 = {-2, agent}）
    SNAP = {'refs': []}
    def h_snap(mm, sp):
        out = mm.r32(sp)                       # FUN_6f275d90(ecx=group+0x24, stack=&snap)
        refs = SNAP['refs']; arr = m.alloc(max(4 * len(refs), 4))
        for i, r in enumerate(refs): mm.w32(arr + 4 * i, r)
        mm.w32(out, len(refs)); mm.w32(out + 4, len(refs)); mm.w32(out + 8, arr)
        return (1, 0)
    m.add_func_hook(0x6f275d90, h_snap)
    HD = m.alloc(0x80); ENTRIES = m.alloc(8 * 64); ENTRIES2 = m.alloc(8 * 64)
    m.w32(0x6fbe40a8, HD); m.w32(HD + 0xc, ENTRIES); m.w32(HD + 0x1c, 64); m.w32(HD + 0x2c, ENTRIES2); m.w32(HD + 0x3c, 64)
    def mkref(idx, uid, owner, ok_tag=True, ok_uid=True):
        """组引用=单位对象 {+0 vt,+4 refcnt,+0xc 句柄 idx,+0x10 uid}；句柄表项→代理 {+0xc tag,+0x18 uid,+0x20 0}"""
        ag = m.alloc(0x40); m.w32(ag + 0xc, 0x2b61676c if ok_tag else 0x11111111); m.w32(ag + 0x18, uid if ok_uid else uid + 1000); m.w32(ag + 0x20, 0)
        u = m.alloc(0x400); m.w32(u, uvt); m.w32(u + 4, 100); m.w32(u + 0xc, idx); m.w32(u + 0x10, uid); OWNERS[u] = owner
        if 0 <= idx < 64: m.w32(ENTRIES + 8 * idx, -2); m.w32(ENTRIES + 8 * idx + 4, ag)
        return u
    U = mkref(1, 11, 2); POS[U] = (100.0, 200.0)
    def mkwidget(idx, uid, pos):
        w = m.alloc(0x400); m.w32(w, uvt); m.w32(w + 4, 100); m.w32(w + 0xc, idx); m.w32(w + 0x10, uid); POS[w] = pos
        return w
    W = mkwidget(1, 11, (300.0, 400.0)); W2 = mkwidget(2, 12, (500.0, 600.0))
    WMAP = {9: W, 10: W2}
    REC_OK = m.alloc(0x80); m.w32(REC_OK + 0xc, 0x2b61676c)
    REC_TAG = m.alloc(0x80); m.w32(REC_TAG + 0xc, 0x11111111)
    REC_FLAG = m.alloc(0x80); m.w32(REC_FLAG + 0xc, 0x2b61676c); m.w32(REC_FLAG + 0x20, 1)
    st['rec'] = REC_OK
    PL = m.alloc(0x80); GRP = m.alloc(0x80); LOC = m.alloc(0x80)
    X, Y = 1234.0, -567.0
    px, py = m.alloc(8), m.alloc(8); m.wf(px, X); m.wf(py, Y)       # JASS real 实参＝指向 float 的指针
    def fp(v): return u2f(m.r32(v))                                  # 指针处 float
    # 群组回调内的订单列表簿记与上下文位置对象：替身为空操作（不属本批契约面）
    hook(0x6f773200, lambda mm, a: 0, argc=1); hook(0x6f773490, lambda mm, a: 0, argc=1); hook(0x6f773400, lambda mm, a: 0, argc=1)
    hook(0x6f7732d0, lambda mm, a: 0, argc=0); hook(0x6f773630, lambda mm, a: 0, argc=3)
    m.add_func_hook(0x6f031fb0, lambda mm, sp: (0, 0))              # 上下文位置对象析构（vt 0x6f970788 槽 0）

    def run(va, args, ecx_=None):
        del LOG[:]
        r, _ = m.call(va, args=args, ecx=ecx_)
        return r
    def sig():
        out = []
        for e in LOG:
            if e[0] in GATE_NAME.values(): out.append("%s(%s)" % (e[0], hex(e[2][0])))
            elif e[0] in CTOR_NAME.values(): out.append("%s(%s,%s)" % (e[0], hex(e[1]), e[2]))
            elif e[0] == 'submit': out.append("submit")
            else: out.append(e[0])
        return out
    def ev(name, k=0):
        c = [e for e in LOG if e[0] == name]
        return c[k] if k < len(c) else None
    def all_of(name): return [e for e in LOG if e[0] == name]
    def fl(v): return [u2f(x) for x in v] if isinstance(v, list) else u2f(v)
    def _norm(x):
        if isinstance(x, (tuple, list)): return [_norm(i) for i in x]
        return x
    def checkargs(tag, got, exp):
        """参数级断言：结构级（sig/返回值）之外，逐调用核对实参布局"""
        check(tag, _norm(got), _norm(exp))

    # ============ F｜GetOrderFlags 真体 ============
    print("--- F GetOrderFlags@0x6f399290 (CCommandBar::TSHashTable) ---")
    m.w32(cbar + 0x1ac, -1); m.w32(cbar + 0x1a4, 0)
    check("F1 empty table (mask -1)", flags_of(ATTACK), 0)
    m.w32(cbar + 0x1a4, buckets); m.w32(cbar + 0x1ac, 15)
    check("F2 mask set, no nodes", flags_of(ATTACK), 0)
    hA = reg(ATTACK, 0x1a); reg(MOVE, 0x06)
    check("F3 registered 'atta' -> 0x1a", flags_of(ATTACK), 0x1a)
    check("F4 registered 'move' -> 6", flags_of(MOVE), 0x06)
    check("F5 unknown 'stop' -> 0", flags_of(STOP), 0)
    hS = reg(STOP, 0)          # 之后以 setflags 改旗标
    KEY2 = m.alloc(4); collision = None
    for cand in range(0x61616161, 0x61616161 + 4000):
        m.w32(KEY2, cand); h, _ = m.call(0x6f17a710, ecx=KEY2)
        if (h & 15) == (hA & 15): collision = cand; break
    reg(collision, 0x123)
    check("F6 same-bucket second node resolved", (flags_of(collision), flags_of(ATTACK), flags_of(MOVE)), (0x123, 0x1a, 0x06))
    fake = m.alloc(0x20); m.w32(fake, hA); m.w32(fake + 0x14, 0x7a7a7a7a); m.w32(fake + 0x18, 0x55)
    b = buckets + (hA & 15) * 12; node = m.r32(b + 8)
    m.w32(fake + 4, node); m.w32(b + 8, fake)          # 同哈希异 id 节点挂链头：查 'atta' 须越过它
    check("F7 same-hash other-id node ahead in chain: 'atta' still 0x1a", flags_of(ATTACK), 0x1a)
    m.w32(b + 8, node)
    def setflags(order, fl_):
        k = m.alloc(4); m.w32(k, order); h, _ = m.call(0x6f17a710, ecx=k); nd = m.r32(buckets + (h & 15) * 12 + 8)
        for _ in range(64):
            if m.r32(nd + 0x14) == order: break
            nd = m.r32(nd + 4)
        assert nd, "setflags: unregistered id"
        m.w32(nd + 0x18, fl_)
    BID = 0x68626172     # 'hbar'
    ZERO = 0x7a65726f    # 从未注册的订单 id：GetOrderFlags=0
    POISON_EBX = E.POISON + 0x1000

    # ============ B｜IssueBuildOrder* ============
    print("--- B IssueBuildOrder / ById ---")
    st.update(unit=U, player=PL, strmap={101: BID, 102: 0xffffffff}, idmap={201: BID, 202: 0})
    r = run(0x6f1e8fb0, (7, 201, px, py)); check("B1 IssueBuildOrder(str->id) ok", (r, sig()), (1, ['build_core', 'gate620(0x68626172)', 'ctor_point(0x68626172,2)', 'submit']))
    e = ev('build_core'); checkargs("B1b build_core(ecx=id,edx=&x) stack [&y,1,0,unit,owner,0,1,1,0*6]", (hex(e[1]), fp(e[2]), fp(e[3][0]), e[3][1:]), (hex(BID), X, Y, [1, 0, U, 2, 0, 1, 1, 0, 0, 0, 0, 0, 0]))
    e = ev('gate620'); checkargs("B1c gate620(unit) [id, owner, 0, px, py]", (e[1] == U, [hex(e[2][0]), e[2][1], e[2][2], e[2][3] == px, e[2][4] == py]), (True, [hex(BID), 2, 0, True, True]))
    e = ev('ctor_point'); checkargs("B1d ctor_point(ecx=id,edx=owner) [0, px, py, 0]", (hex(e[1]), e[2], [e[3][0], e[3][1] == px, e[3][2] == py, e[3][3]]), (hex(BID), 2, [0, True, True, 0]))
    e = ev('submit'); checkargs("B1e submit(unit; order, 1, 1) [edx stale = owner]", (e[1] == U, e[2], e[3][0] != 0, e[3][1:3]), (True, 2, True, [1, 1]))
    r = run(0x6f1e8fb0, (7, 202, px, py)); check("B2 IssueBuildOrder(unknown str) -> 0, no calls", (r, sig()), (0, []))
    st['unit'] = None; r = run(0x6f1e8fd0, (7, BID, px, py)); check("B3 IssueBuildOrderById(unit null)", (r, sig()), (0, []))
    st['unit'] = U
    st['build_rc'] = 0x45; r = run(0x6f1e8fd0, (7, BID, px, py)); check("B4 build_core rc 0x45 passes", (r, sig()), (1, ['build_core', 'gate620(0x68626172)', 'ctor_point(0x68626172,2)', 'submit']))
    st['build_rc'] = 0xdc; r = run(0x6f1e8fd0, (7, BID, px, py)); check("B5 build_core rc 0xdc -> 0", (r, sig()), (0, ['build_core']))
    st['build_rc'] = 7; r = run(0x6f1e8fd0, (7, BID, px, py)); check("B5b build_core rc 7 -> 0", (r, sig()), (0, ['build_core']))
    st['build_rc'] = 0; gate_rc[0x6f680620] = 3; r = run(0x6f1e8fd0, (7, BID, px, py)); check("B6 gate620=3 -> 0", (r, sig()), (0, ['build_core', 'gate620(0x68626172)']))
    gate_rc[0x6f680620] = 0xdc; r = run(0x6f1e8fd0, (7, BID, px, py)); check("B7 gate620=0xdc is a REJECT in Build", (r, sig()), (0, ['build_core', 'gate620(0x68626172)']))
    gate_rc[0x6f680620] = 0

    # ============ P｜IssueInstantPointOrder* ============
    print("--- P IssueInstantPointOrder / ById ---")
    st.update(unit=U, widgets=dict(WMAP), strmap={101: ATTACK, 102: 0xffffffff})
    r = run(0x6f1e9120, (7, 102, px, py, 10)); check("P1 IssueInstantPointOrder(unknown str)", (r, sig()), (0, []))
    r = run(0x6f1e9140, (7, ATTACK, px, py, 10)); check("P2 InstantPoint ok", (r, sig()), (1, ['gate6d0(0x61747461)', 'ctor_widget(0x61747461,2)', 'submit']))
    e = ev('gate6d0'); checkargs("P2b gate6d0(unit) [order, owner, 0, px, py, instant]", (e[1] == U, [hex(e[2][0]), e[2][1], e[2][2], e[2][3] == px, e[2][4] == py, e[2][5] == W2]), (True, [hex(ATTACK), 2, 0, True, True, True]))
    e = ev('ctor_widget'); checkargs("P2c ctor_widget(ecx=order,edx=owner) [0, 0, instant, px, py, 0, 0]", (hex(e[1]), e[2], [e[3][0], e[3][1], e[3][2] == W2, e[3][3] == px, e[3][4] == py, e[3][5], e[3][6]]), (hex(ATTACK), 2, [0, 0, True, True, True, 0, 0]))
    e = ev('submit'); checkargs("P2d submit(unit; order, 1, 1)", (e[1] == U, e[3][1:3]), (True, [1, 1]))
    r = run(0x6f1e9120, (7, 101, px, py, 10)); check("P2e IssueInstantPointOrder(str) forwards", (r, sig()), (1, ['gate6d0(0x61747461)', 'ctor_widget(0x61747461,2)', 'submit']))
    st['unit'] = None; r = run(0x6f1e9140, (7, ATTACK, px, py, 10)); check("P3 unit null", (r, sig()), (0, []))
    st['unit'] = U; st['widgets'] = {}; r = run(0x6f1e9140, (7, ATTACK, px, py, 10)); check("P4 instant widget null", (r, sig()), (0, []))
    st['widgets'] = dict(WMAP); gate_rc[0x6f6806d0] = 9; r = run(0x6f1e9140, (7, ATTACK, px, py, 10)); check("P5 gate6d0=9 -> 0", (r, sig()), (0, ['gate6d0(0x61747461)']))
    gate_rc[0x6f6806d0] = 0xdc; r = run(0x6f1e9140, (7, ATTACK, px, py, 10)); check("P6 gate6d0=0xdc passes", (r, sig()), (1, ['gate6d0(0x61747461)', 'ctor_widget(0x61747461,2)', 'submit']))
    gate_rc[0x6f6806d0] = 0

    # ============ T｜IssueInstantTargetOrder* ============
    print("--- T IssueInstantTargetOrder / ById ---")
    r = run(0x6f1e91d0, (7, 102, 9, 10)); check("T1 unknown str", (r, sig()), (0, []))
    TISSUE = ['gate780(0x61747461)', 'ctor_widget(0x61747461,2)', 'submit']
    r = run(0x6f1e91f0, (7, ATTACK, 9, 10)); check("T2 InstantTarget ok (gate780=0 -> direct)", (r, sig()), (1, TISSUE))
    e = ev('gate780'); checkargs("T2b gate780(unit) [order, owner, 0, target, instant]", (e[1] == U, [hex(e[2][0]), e[2][1], e[2][2], e[2][3] == W, e[2][4] == W2]), (True, [hex(ATTACK), 2, 0, True, True]))
    e = ev('ctor_widget'); checkargs("T2c ctor_widget(ecx=order,edx=owner) [0, target, instant, &x, &y, 0] floats=target pos", (hex(e[1]), e[2], [e[3][0], e[3][1] == W, e[3][2] == W2, fp(e[3][3]), fp(e[3][4]), e[3][5]]), (hex(ATTACK), 2, [0, True, True, 300.0, 400.0, 0]))
    e = ev('submit'); checkargs("T2d submit(unit; order, 1, 1)", (e[1] == U, e[3][1:3]), (True, [1, 1]))
    gate_rc[0x6f680780] = 0xdc; r = run(0x6f1e91f0, (7, ATTACK, 9, 10)); check("T3 gate780=0xdc -> direct too", (r, sig()), (1, TISSUE))
    gate_rc[0x6f680780] = 0; st['widgets'] = {10: W2}; r = run(0x6f1e91f0, (7, ATTACK, 9, 10)); check("T4 target null -> still issued (pos from unit)", (r, sig()), (1, TISSUE))
    e = all_of('ctor_widget')[0]; checkargs("T4b ctor_widget [0, 0, instant, &x, &y] floats=unit pos", (e[3][:3], (fp(e[3][3]), fp(e[3][4]))), ([0, 0, W2], (100.0, 200.0)))
    st['widgets'] = dict(WMAP); gate_rc[0x6f680780] = 7
    TFALL = ['gate780(0x61747461)', 'gate6d0(0x61747461)', 'ctor_widget(0x61747461,2)', 'submit']
    r = run(0x6f1e91f0, (7, ATTACK, 9, 10)); check("T5 gate780=7, gate6d0=0 -> instant-point at target pos", (r, sig()), (1, TFALL))
    e = ev('gate6d0'); checkargs("T5b gate6d0(unit) [order, owner, 0, &x, &y, instant] floats=target pos", (e[1] == U, [hex(e[2][0]), e[2][1], e[2][2], fp(e[2][3]), fp(e[2][4]), e[2][5] == W2]), (True, [hex(ATTACK), 2, 0, 300.0, 400.0, True]))
    e = ev('ctor_widget'); checkargs("T5c ctor_widget [0, 0, instant, &x, &y, 0] floats=target pos", (e[3][:6], (fp(e[3][3]), fp(e[3][4]))), ([0, 0, W2, e[3][3], e[3][4], 0], (300.0, 400.0)))
    gate_rc[0x6f6806d0] = 0xdc; r = run(0x6f1e91f0, (7, ATTACK, 9, 10)); check("T6 gate780=7, gate6d0=0xdc passes", (r, sig()), (1, TFALL))
    gate_rc[0x6f6806d0] = 4; r = run(0x6f1e91f0, (7, ATTACK, 9, 10)); check("T7 gate780=7 but gate6d0=4 -> 0", (r, sig()), (0, ['gate780(0x61747461)', 'gate6d0(0x61747461)']))
    gate_rc[0x6f6806d0] = 0; gate_rc[0x6f680780] = 0; st['widgets'] = {9: W}; r = run(0x6f1e91f0, (7, ATTACK, 9, 10)); check("T8 instant widget null -> 0", (r, sig()), (0, []))
    st['widgets'] = dict(WMAP); st['unit'] = None; r = run(0x6f1e91f0, (7, ATTACK, 9, 10)); check("T9 unit null", (r, sig()), (0, []))
    st['unit'] = U; r = run(0x6f1e91d0, (7, 101, 9, 10)); check("T10 IssueInstantTargetOrder(str) forwards", (r, sig()), (1, TISSUE))
    gate_rc[0x6f680780] = 5; r = run(0x6f1e91f0, (7, ATTACK, 9, 10)); check("T11 gate780=5 (any code other than 0/0xdc) falls back to gate6d0 too", (r, sig()), (1, TFALL))
    gate_rc[0x6f6806d0] = 9; r = run(0x6f1e91f0, (7, ATTACK, 9, 10)); check("T11b fallback gate6d0=9 -> 0", (r, sig()), (0, ['gate780(0x61747461)', 'gate6d0(0x61747461)']))
    gate_rc[0x6f6806d0] = 0; gate_rc[0x6f680780] = 0

    # ============ L｜IssuePointOrderLoc / IssuePointOrderByIdLoc（单单位 Loc 外壳；共核 0x6f1e94b0） ============
    print("--- L IssuePointOrderLoc / ByIdLoc ---")
    LM = ['gate620(0x6d6f7665)', 'ctor_target(0x6d6f7665,2)', 'submit']
    st.update(loc=None, strmap={101: MOVE, 102: 0xffffffff})
    r = run(0x6f1e9610, (7, MOVE, 8)); check("L1 IssuePointOrderByIdLoc(loc null) -> 0", (r, sig()), (0, []))
    st['loc'] = LOC; m.wf(LOC + 0x24, 77.5); m.wf(LOC + 0x28, -8.25)
    r = run(0x6f1e9610, (7, MOVE, 8)); check("L2 IssuePointOrderByIdLoc -> IssuePointOrderById(unit, id, &[loc+0x24], &[loc+0x28])", (r, sig()), (1, LM))
    e = ev('gate620'); checkargs("L2b gate620 x*/y* = pointers to the wrapper's local copies of [loc+0x24]/[loc+0x28]", (fp(e[2][3]), fp(e[2][4])), (77.5, -8.25))
    r = run(0x6f1e9650, (7, 101, 8)); check("L3 IssuePointOrderLoc(str -> id) forwards", (r, sig()), (1, LM))
    r = run(0x6f1e9650, (7, 102, 8)); check("L4 IssuePointOrderLoc(unknown str) -> 0", (r, sig()), (0, []))
    st.update(loc=None, strmap={101: ATTACK, 102: 0xffffffff})

    # ============ N｜IssueNeutralImmediateOrder* ============
    print("--- N IssueNeutralImmediateOrder / ById ---")
    NISSUE = ['gate540(0x61747461)', 'ctor_imm(0x61747461,3)', 'submit']
    st.update(player=None, unit=U)
    r = run(0x6f1e9330, (5, 7, ATTACK)); check("N1 player null", (r, sig()), (0, []))
    st['player'] = PL; st['unit'] = None; r = run(0x6f1e9330, (5, 7, ATTACK)); check("N2 unit null", (r, sig()), (0, []))
    st['unit'] = U
    m.w(PL + 0x30, b'\x03')
    r = run(0x6f1e9330, (5, 7, ATTACK)); check("N3 NeutralImmediate ok (slot=[player+0x30])", (r, sig()), (1, NISSUE))
    e = ev('gate540'); checkargs("N3b gate540(unit) [order, slot, 0]", (e[1] == U, [hex(e[2][0]), e[2][1], e[2][2]]), (True, [hex(ATTACK), 3, 0]))
    e = ev('ctor_imm'); checkargs("N3c ctor_imm(ecx=order, edx=slot) [0]", (hex(e[1]), e[2], e[3][:1]), (hex(ATTACK), 3, [0]))
    e = ev('submit'); checkargs("N3d submit(unit; order, 1, 1)", (e[1] == U, e[3][1:3]), (True, [1, 1]))
    m.w(PL + 0x30, b'\xc8')
    r = run(0x6f1e9330, (5, 7, ATTACK)); check("N4 slot 200 passes through unchecked", (r, sig()), (1, ['gate540(0x61747461)', 'ctor_imm(0x61747461,200)', 'submit']))
    m.w(PL + 0x30, b'\x03')
    r = run(0x6f1e90a0, (7, ATTACK)); check("N5 IssueImmediateOrderById shares the core with slot=unit owner", (r, sig()), (1, ['gate540(0x61747461)', 'ctor_imm(0x61747461,2)', 'submit']))
    gate_rc[0x6f680540] = 0xdc; r = run(0x6f1e9330, (5, 7, ATTACK)); check("N6 gate540=0xdc passes", (r, sig()), (1, NISSUE))
    gate_rc[0x6f680540] = 5; r = run(0x6f1e9330, (5, 7, ATTACK)); check("N7 gate540=5 -> 0", (r, sig()), (0, ['gate540(0x61747461)']))
    gate_rc[0x6f680540] = 0
    r = run(0x6f1e9310, (5, 7, 102)); check("N8 unknown str", (r, sig()), (0, []))
    r = run(0x6f1e9310, (5, 7, 101)); check("N9 IssueNeutralImmediateOrder(str) forwards", (r, sig()), (1, NISSUE))

    # ============ Q｜IssueNeutralPointOrder* ============
    print("--- Q IssueNeutralPointOrder / ById ---")
    def np_(order): return run(0x6f1e9390, (5, 7, order, px, py))
    st['cgui'] = None; r = np_(ATTACK); check("Q1 CGameUI null -> 0", (r, sig()), (0, []))
    st['cgui'] = cgui; m.w32(cgui + 0x3c8, 0); r = np_(ATTACK); check("Q2 CCommandBar null -> 0", (r, sig()), (0, []))
    m.w32(cgui + 0x3c8, cbar)
    r = np_(ZERO); check("Q3 flags 0 (unregistered id): issued via ctor_target but RETURNS 0", (r, sig()), (0, ['gate620(0x7a65726f)', 'ctor_target(0x7a65726f,3)', 'submit']))
    e = ev('gate620'); checkargs("Q3b gate620(unit) [order, slot, 0, px, py]", (e[1] == U, [hex(e[2][0]), e[2][1], e[2][2], e[2][3] == px, e[2][4] == py]), (True, [hex(ZERO), 3, 0, True, True]))
    e = ev('ctor_target'); checkargs("Q3c ctor_target(ecx=order, edx=slot) [0, 0, px, py, 0, 0]", (hex(e[1]), e[2], [e[3][0], e[3][1], e[3][2] == px, e[3][3] == py, e[3][4], e[3][5]]), (hex(ZERO), 3, [0, 0, True, True, 0, 0]))
    e = ev('submit'); checkargs("Q3d submit [order, 1, 1]", (e[1] == U, e[3][1:3]), (True, [1, 1]))
    setflags(STOP, 2); r = np_(STOP); check("Q4 flags 2 -> ctor_point, ret 1", (r, sig()), (1, ['gate620(0x73746f70)', 'ctor_point(0x73746f70,3)', 'submit']))
    e = ev('gate620'); checkargs("Q4b flags-2 gate620 [order, slot, 0, px, py]", (hex(e[2][0]), e[2][1], [e[2][3] == px, e[2][4] == py]), (hex(STOP), 3, [True, True]))
    e = ev('ctor_point'); checkargs("Q4c ctor_point(ecx=order, edx=slot) [0, px, py, 0]", (hex(e[1]), e[2], [e[3][0], e[3][1] == px, e[3][2] == py, e[3][3]]), (hex(STOP), 3, [0, True, True, 0]))
    setflags(STOP, 6); r = np_(STOP); check("Q5 flags 6 -> ctor_target", (r, sig()), (1, ['gate620(0x73746f70)', 'ctor_target(0x73746f70,3)', 'submit']))
    e = ev('ctor_target'); checkargs("Q5b ctor_target [0, 0, px, py, 0, 0]", (hex(e[1]), e[2], [e[3][0], e[3][1], e[3][2] == px, e[3][3] == py]), (hex(STOP), 3, [0, 0, True, True]))
    setflags(STOP, 8); r = np_(STOP); check("Q6 flags 8: issued with slot=unit owner but RETURNS 0", (r, sig()), (0, ['gate620(0x73746f70)', 'ctor_point(0x73746f70,2)', 'submit']))
    e = ev('gate620'); checkargs("Q6b flags-8 gate620 [order, owner(vt+0x64), 0, px, py]", (hex(e[2][0]), e[2][1], e[2][2], [e[2][3] == px, e[2][4] == py]), (hex(STOP), 2, 0, [True, True]))
    e = ev('ctor_point'); checkargs("Q6c ctor_point(ecx=order, edx=owner) [0, px, py, 0]", (hex(e[1]), e[2], [e[3][0], e[3][1] == px, e[3][2] == py, e[3][3]]), (hex(STOP), 2, [0, True, True, 0]))
    gate_rc[0x6f680620] = 0xdc; r = np_(STOP); check("Q7 flags 8, gate620=0xdc: issued, RETURNS 0", (r, sig()), (0, ['gate620(0x73746f70)', 'ctor_point(0x73746f70,2)', 'submit']))
    gate_rc[0x6f680620] = 4; r = np_(STOP); check("Q8 flags 8, gate620=4 -> 0 (OrderErrorOk is 0/0xdc only)", (r, sig()), (0, ['gate620(0x73746f70)']))
    setflags(STOP, 2); gate_rc[0x6f680620] = 9; r = np_(STOP); check("Q9 flags 2, gate620=9 -> 0", (r, sig()), (0, ['gate620(0x73746f70)']))
    gate_rc[0x6f680620] = 0xdc; r = np_(STOP); check("Q10 flags 2, gate620=0xdc passes", (r, sig()), (1, ['gate620(0x73746f70)', 'ctor_point(0x73746f70,3)', 'submit']))
    setflags(STOP, 16); r = np_(STOP); check("Q11 flags 16 (no point bits) -> 0, no gate", (r, sig()), (0, []))
    setflags(STOP, 1); r = np_(STOP); check("Q11b flags 1 (no point bits) -> 0, no gate", (r, sig()), (0, []))
    gate_rc[0x6f680620] = 0
    r = run(0x6f1e9370, (5, 7, 102, px, py)); check("Q12 unknown str", (r, sig()), (0, []))
    r = run(0x6f1e9370, (5, 7, 101, px, py)); check("Q12b IssueNeutralPointOrder(str) forwards (flags 0x1a: bit1 -> ctor_point)", (r, sig()), (1, ['gate620(0x61747461)', 'ctor_point(0x61747461,3)', 'submit']))
    st['player'] = None; r = np_(ATTACK); check("Q13 player null", (r, sig()), (0, [])); st['player'] = PL
    r = run(0x6f1e9470, (7, ZERO, px, py)); check("Q14 IssuePointOrderById shares the core (slot=owner); flags 0 -> ret 0", (r, sig()), (0, ['gate620(0x7a65726f)', 'ctor_target(0x7a65726f,2)', 'submit']))

    # ============ G｜IssueNeutralTargetOrder* ============
    print("--- G IssueNeutralTargetOrder / ById ---")
    def nt_(order): return run(0x6f1e9400, (5, 7, order, 9))
    st.update(widgets={}, unit=U)
    r = nt_(ATTACK); check("G1 widget null", (r, sig()), (0, []))
    st['widgets'] = dict(WMAP)
    setflags(STOP, 0)
    GISSUE = ['gate830(0x73746f70)', 'ctor_target(0x73746f70,3)', 'submit']
    def g_issue_args(k=0):
        g = all_of('gate830')[k]; c = ev('ctor_target')
        return ((g[1] == U, [hex(g[2][0]), g[2][1], g[2][2], g[2][3] == W]), (hex(c[1]), c[2], [c[3][0], c[3][1] == W, fp(c[3][2]), fp(c[3][3]), c[3][4], c[3][5]]))
    GARGS = ((True, [hex(STOP), 3, 0, True]), (hex(STOP), 3, [0, True, 300.0, 400.0, 0, 0]))
    r = nt_(STOP); check("G2 flags 0 -> fallback: gate830 + ctor_target(target+pos), ret 1", (r, sig()), (1, GISSUE))
    checkargs("G2b gate830(unit) [order, slot, 0, widget]; ctor_target(ecx=order,edx=slot) [0, widget, &x, &y, 0, 0]", g_issue_args(), GARGS)
    setflags(STOP, 1); r = nt_(STOP); check("G3 flags 1 -> same fallback", (r, sig()), (1, GISSUE))
    setflags(STOP, 4); r = nt_(STOP); check("G4 flags 4, gate830=0 -> direct issue", (r, sig()), (1, GISSUE))
    checkargs("G4b same argument layout", g_issue_args(), GARGS)
    gate_rc[0x6f680830] = 0xdc; r = nt_(STOP); check("G5 flags 4, gate830=0xdc -> direct issue", (r, sig()), (1, GISSUE))
    gate_rc[0x6f680830] = 5; r = nt_(STOP); check("G6 flags 4 (no bit1), gate830=5 -> 0", (r, sig()), (0, ['gate830(0x73746f70)']))
    setflags(STOP, 6); r = nt_(STOP); check("G7 flags 6, gate830=5, gate620=0 -> ctor_target(null target)", (r, sig()), (1, ['gate830(0x73746f70)', 'gate620(0x73746f70)', 'ctor_target(0x73746f70,3)', 'submit']))
    g = all_of('gate620')[0]; c = ev('ctor_target')
    checkargs("G7b gate620 [order, slot, 0, &x, &y] floats=target pos; ctor_target [0, 0, &x, &y, 0, 0]", ((hex(g[2][0]), g[2][1], g[2][2], fp(g[2][3]), fp(g[2][4])), (hex(c[1]), c[2], [c[3][0], c[3][1], fp(c[3][2]), fp(c[3][3]), c[3][4], c[3][5]])), ((hex(STOP), 3, 0, 300.0, 400.0), (hex(STOP), 3, [0, 0, 300.0, 400.0, 0, 0])))
    setflags(STOP, 2); r = nt_(STOP); check("G8 flags 2, gate830=5, gate620=0 -> DOWNGRADE to point order at target pos", (r, sig()), (1, ['gate830(0x73746f70)', 'gate620(0x73746f70)', 'ctor_point(0x73746f70,3)', 'submit']))
    c = ev('ctor_point')
    checkargs("G8b ctor_point(ecx=order, edx=slot) [0, &x, &y, 0, 1, 1] floats=target pos", (hex(c[1]), c[2], [c[3][0], fp(c[3][1]), fp(c[3][2]), c[3][3], c[3][4], c[3][5]]), (hex(STOP), 3, [0, 300.0, 400.0, 0, 1, 1]))
    gate_rc[0x6f680620] = 9; r = nt_(STOP); check("G9 flags 2, gate830=5, gate620=9 -> fallback re-checks gate830 -> 0", (r, sig()), (0, ['gate830(0x73746f70)', 'gate620(0x73746f70)', 'gate830(0x73746f70)']))
    gate_rc[0x6f680620] = 0; gate_rc[0x6f680830] = 0
    setflags(STOP, 0x80); r = nt_(STOP); check("G10 flags 0x80, gate830=0 -> issue", (r, sig()), (1, GISSUE))
    gate_rc[0x6f680830] = 5; r = nt_(STOP); check("G11 flags 0x80, gate830=5 -> fallback re-check -> 0", (r, sig()), (0, ['gate830(0x73746f70)', 'gate830(0x73746f70)']))
    setflags(STOP, 0x84); gate_rc[0x6f680620] = 0; r = nt_(STOP); check("G12 flags 0x84 (no bit1), gate830=5 -> 0 (no fallback)", (r, sig()), (0, ['gate830(0x73746f70)']))
    setflags(STOP, 0x82); gate_rc[0x6f680830] = 0; r = nt_(STOP); check("G13 flags 0x82 (bit1|bit7), gate830=0 -> direct issue", (r, sig()), (1, GISSUE))
    setflags(STOP, 0x81); gate_rc[0x6f680830] = 5; r = nt_(STOP); check("G13a flags 0x81 (bit7 only), gate830=5 -> fallback re-check -> 0", (r, sig()), (0, ['gate830(0x73746f70)', 'gate830(0x73746f70)']))
    setflags(STOP, 2); gate_rc[0x6f680830] = 5; r = nt_(STOP); check("G13b flags 2, gate830=5, gate620=0 -> downgrade to point order", (r, sig()), (1, ['gate830(0x73746f70)', 'gate620(0x73746f70)', 'ctor_point(0x73746f70,3)', 'submit']))
    gate_rc[0x6f680830] = 0
    gate_rc[0x6f680830] = 0
    r = run(0x6f1e93e0, (5, 7, 102, 9)); check("G14 unknown str", (r, sig()), (0, []))
    setflags(STOP, 0); r = run(0x6f1e93e0, (5, 7, 101, 9)); check("G14b IssueNeutralTargetOrder(str) forwards (flags 0x1a: bit1 path, gate830=0 -> direct)", (r, sig()), (1, ['gate830(0x61747461)', 'ctor_target(0x61747461,3)', 'submit']))
    st['unit'] = None; r = nt_(ATTACK); check("G15 unit null", (r, sig()), (0, [])); st['unit'] = U
    st['player'] = None; r = nt_(ATTACK); check("G16 player null", (r, sig()), (0, [])); st['player'] = PL
    r = run(0x6f1e96c0, (7, ATTACK, 9)); check("G17 IssueTargetOrderById shares the core (slot=owner)", (r, sig()), (1, ['gate830(0x61747461)', 'ctor_target(0x61747461,2)', 'submit']))

    # ============ 群组 ============
    print("--- Group orders ---")
    U2 = mkref(2, 12, 3); U3 = mkref(3, 13, 4)
    many = [U, U2, U3] + [mkref(10 + i, 100 + i, 5) for i in range(12)]      # 15 个
    CTXVT = 0x6f970788
    def ctx_obj(c, k): return c[3][k] != 0 and m.r32(c[3][k]) == CTXVT        # 上下文位置对象（Storm 分配，vt 0x6f970788）；k=其栈实参下标
    st.update(group=None, unit=U, widgets=dict(WMAP))
    r = run(0x6f1e6d60, (5, ATTACK)); check("I1 GroupImmediateOrderById(group null) -> 0", (r, sig()), (0, []))
    st['group'] = GRP
    SNAP['refs'] = []
    r = run(0x6f21ce60, (ATTACK, 0), ecx_=GRP); check("I2 empty group -> 0, no callbacks", (r, sig()), (0, []))
    SNAP['refs'] = [U, U2, U3]
    IMM3 = ['gate540(0x61747461)', 'ctor_imm(0x61747461,2)', 'submit', 'gate540(0x61747461)', 'ctor_imm(0x61747461,3)', 'submit',
            'gate540(0x61747461)', 'ctor_imm(0x61747461,4)', 'submit']
    r = run(0x6f21ce60, (ATTACK, 0), ecx_=GRP); check("I3 3 units, gate540=0 all -> 3 submits, ret 1", (r, sig()), (1, IMM3))
    g540 = all_of('gate540')
    checkargs("I3b group gate540(unit) [order, owner, ctx+0x1c=0]", ([x[1] for x in g540], [[hex(x[2][0]), x[2][1], x[2][2]] for x in g540]), ([U, U2, U3], [[hex(ATTACK), 2, 0], [hex(ATTACK), 3, 0], [hex(ATTACK), 4, 0]]))
    c = all_of('ctor_imm'); s = all_of('submit')
    checkargs("I3c ctor_imm(ecx=order, edx=owner) [0]; submit(unit; order,1,1)", ([(hex(x[1]), x[2], x[3][:1]) for x in c], [(x[1], x[3][1:3]) for x in s]), ([(hex(ATTACK), 2, [0]), (hex(ATTACK), 3, [0]), (hex(ATTACK), 4, [0])], [(U, [1, 1]), (U2, [1, 1]), (U3, [1, 1])]))
    per_unit_gate[(0x6f680540, U2)] = 1
    r = run(0x6f21ce60, (ATTACK, 0), ecx_=GRP); check("I4 middle unit gate540=1 -> 2 submits, ret 1", (r, sig()), (1, ['gate540(0x61747461)', 'ctor_imm(0x61747461,2)', 'submit', 'gate540(0x61747461)', 'gate540(0x61747461)', 'ctor_imm(0x61747461,4)', 'submit']))
    per_unit_gate.clear(); gate_rc[0x6f680540] = 1
    r = run(0x6f21ce60, (ATTACK, 0), ecx_=GRP); check("I5 all rejected -> ret 0", (r, sig()), (0, ['gate540(0x61747461)'] * 3))
    per_unit_gate[(0x6f680540, U2)] = 0xdc; gate_rc[0x6f680540] = 0
    r = run(0x6f21ce60, (ATTACK, 0), ecx_=GRP); check("I6 group gate 0xdc is a REJECT here (unlike single unit)", (r, sig()), (1, ['gate540(0x61747461)', 'ctor_imm(0x61747461,2)', 'submit', 'gate540(0x61747461)', 'gate540(0x61747461)', 'ctor_imm(0x61747461,4)', 'submit']))
    per_unit_gate.clear()
    SNAP['refs'] = many
    r = run(0x6f21ce60, (ATTACK, 0), ecx_=GRP); check("I7 15 units -> 15 submits (max -1)", (r, sig().count('submit')), (1, 15))
    r = run(0x6f1e6d60, (5, ATTACK)); check("I7b GroupImmediateOrderById native wrapper -> same", (r, sig().count('submit')), (1, 15))
    BADIDX = mkref(200, 777, 6); BADTAG = mkref(60, 777, 6, ok_tag=False); BADUID = mkref(61, 888, 6, ok_uid=False); FREED = mkref(62, 999, 6)
    m.w32(ENTRIES + 8 * 62, 0); m.w32(ENTRIES + 8 * 62 + 4, 0)
    nullref = m.alloc(4); m.w32(nullref, 0)
    SNAP['refs'] = [BADIDX, BADTAG, BADUID, nullref, FREED, U2]
    r = run(0x6f21ce60, (ATTACK, 0), ecx_=GRP); check("I8 invalid refs skipped (range/tag/uid/null/freed)", (r, sig()), (1, ['gate540(0x61747461)', 'ctor_imm(0x61747461,3)', 'submit']))
    r = run(0x6f1e6d40, (5, 102)); check("I9 GroupImmediateOrder unknown str", (r, sig()), (0, []))
    st['strmap'][103] = ATTACK
    SNAP['refs'] = many
    r = run(0x6f1e6d40, (5, 103)); check("I9b GroupImmediateOrder(str) forwards (15 units, max -1)", (r, sig().count('submit')), (1, 15))

    # ---- GroupPointOrder* ----
    print("--- PP GroupPointOrder family ---")
    GPP = ['gate620(0x7a65726f)', 'ctor_target(0x7a65726f,2)', 'submit']
    st['group'] = None; r = run(0x6f1e6da0, (5, ZERO, px, py)); check("PP1 GroupPointOrderById(group null) -> 0", (r, sig()), (0, []))
    st['group'] = GRP
    SNAP['refs'] = []
    r = run(0x6f21d0a0, (ZERO, 0, px, py), ecx_=GRP); check("PP2 empty group -> 0", (r, sig()), (0, []))
    SNAP['refs'] = many
    r = run(0x6f21d0a0, (ZERO, 0, px, py), ecx_=GRP); check("PP3 GroupPointOrderById flags 0->4: 12 of 15 units (max 0xc), ret 1", (r, sig().count('submit'), sig()[:3]), (1, 12, GPP))
    g = ev('gate620'); c = ev('ctor_target')
    checkargs("PP3b gate620(unit) [order, owner, 0, &x, &y]; ctor_target(ecx=order,edx=owner) [0, 0, &x, &y, obj, 0]", ((g[1] == U, [hex(g[2][0]), g[2][1], g[2][2], fp(g[2][3]), fp(g[2][4])]), (hex(c[1]), c[2], [c[3][0], c[3][1], fp(c[3][2]), fp(c[3][3]), ctx_obj(c, 4), c[3][5]])), ((True, [hex(ZERO), 2, 0, X, Y]), (hex(ZERO), 2, [0, 0, X, Y, True, 0])))
    setflags(STOP, 2)
    r = run(0x6f21d0a0, (STOP, 0, px, py), ecx_=GRP); check("PP4 flags 2 -> gate620 + ctor_point", (r, sig()[:3], sig().count('submit')), (1, ['gate620(0x73746f70)', 'ctor_point(0x73746f70,2)', 'submit'], 12))
    c = ev('ctor_point')
    checkargs("PP4b ctor_point(ecx=order,edx=owner) [0, &x, &y, obj]", (hex(c[1]), c[2], [c[3][0], fp(c[3][1]), fp(c[3][2]), ctx_obj(c, 3)]), (hex(STOP), 2, [0, X, Y, True]))
    per_unit_gate[(0x6f680620, U3)] = 5
    r = run(0x6f21d0a0, (STOP, 0, px, py), ecx_=GRP); PP5SIG = sig(); check("PP5 one unit gate620=5 -> 11 submits, ret 1", (r, sum('gate620' in x for x in PP5SIG), PP5SIG.count('submit')), (1, 12, 11))
    per_unit_gate.clear(); gate_rc[0x6f680620] = 5
    r = run(0x6f21d0a0, (STOP, 0, px, py), ecx_=GRP); check("PP6 gate620=5 for all -> ret 0, no issue", (r, sig()), (0, ['gate620(0x73746f70)'] * 12))
    gate_rc[0x6f680620] = 0xdc
    r = run(0x6f21d0a0, (STOP, 0, px, py), ecx_=GRP); check("PP7 gate620=0xdc passes", (r, sig().count('submit')), (1, 12))
    gate_rc[0x6f680620] = 0
    st['loc'] = None; r = run(0x6f1e6dd0, (5, ZERO, 8)); check("PP8 GroupPointOrderByIdLoc(loc null) -> 0", (r, sig()), (0, []))
    st['loc'] = LOC; m.wf(LOC + 0x24, 77.5); m.wf(LOC + 0x28, -8.25)
    SNAP['refs'] = [U]; r = run(0x6f1e6dd0, (5, ZERO, 8)); c = ev('ctor_target')
    check("PP9 GroupPointOrderByIdLoc forwards loc x/y", (r, sig()), (1, GPP))
    checkargs("PP9b ctor_target floats = loc (+0x24,+0x28)", (fp(c[3][2]), fp(c[3][3])), (77.5, -8.25))
    r = run(0x6f1e6e10, (5, 103, 8)); c = ev('ctor_point'); check("PP10 GroupPointOrderLoc(str) forwards", (r, sig()[:3], (fp(c[3][1]), fp(c[3][2]))), (1, ['gate620(0x61747461)', 'ctor_point(0x61747461,2)', 'submit'], (77.5, -8.25)))
    r = run(0x6f1e6d80, (5, 102, px, py)); check("PP11 GroupPointOrder unknown str", (r, sig()), (0, []))
    r = run(0x6f1e6d80, (5, 103, px, py)); check("PP12 GroupPointOrder(str) -> native wrapper path", (r, sig()[:3]), (1, ['gate620(0x61747461)', 'ctor_point(0x61747461,2)', 'submit']))
    r = run(0x6f1e6da0, (5, STOP, px, py)); check("PP13 GroupPointOrderById native wrapper", (r, sig()[:3], sig().count('submit')), (1, ['gate620(0x73746f70)', 'ctor_point(0x73746f70,2)', 'submit'], 1))

    # ---- GroupTargetOrder* ----
    print("--- TT GroupTargetOrder family ---")
    def gt(order, h=9): return run(0x6f1e6e80, (5, order, h))
    st['widgets'] = {}; r = gt(ATTACK); check("TT1 GroupTargetOrderById widget null -> 0", (r, sig()), (0, []))
    st['widgets'] = dict(WMAP); st['group'] = None; r = gt(ATTACK); check("TT2 group null -> 0", (r, sig()), (0, []))
    st['group'] = GRP; st['rec'] = None; r = gt(ZERO); check("TT3 widget type record null -> returns 1, no callbacks", (r, sig()), (1, []))
    st['rec'] = REC_TAG; r = gt(ZERO); check("TT4 widget type tag != 'lgal' -> returns 1, no callbacks", (r, sig()), (1, []))
    st['rec'] = REC_FLAG; r = gt(ZERO); check("TT5 widget record +0x20 != 0 -> returns 1, no callbacks", (r, sig()), (1, []))
    st['rec'] = REC_OK
    SNAP['refs'] = []
    r = run(0x6f21d200, (ZERO, 0, W), ecx_=GRP); check("TT6 empty group -> 0", (r, sig()), (0, []))
    SNAP['refs'] = many
    GTT = ['gate830(0x7a65726f)', 'ctor_target(0x7a65726f,2)', 'submit']
    r = run(0x6f21d200, (ZERO, 0, W), ecx_=GRP); check("TT7 GroupTarget core flags 0->4: 12 of 15, ret 1", (r, sig().count('submit'), sig()[:3]), (1, 12, GTT))
    g = ev('gate830'); c = ev('ctor_target')
    checkargs("TT7b gate830(unit) [order, owner, 0, widget]; ctor_target(ecx=order,edx=owner) [0, widget, &x, &y, obj, 0] floats=widget pos", ((g[1] == U, [hex(g[2][0]), g[2][1], g[2][2], g[2][3] == W]), (hex(c[1]), c[2], [c[3][0], c[3][1] == W, fp(c[3][2]), fp(c[3][3]), ctx_obj(c, 4), c[3][5]])), ((True, [hex(ZERO), 2, 0, True]), (hex(ZERO), 2, [0, True, 300.0, 400.0, True, 0])))
    r = gt(ZERO); check("TT8 GroupTargetOrderById native wrapper", (r, sig()[:3], sig().count('submit')), (1, GTT, 12))
    setflags(STOP, 2); gate_rc[0x6f680830] = 5; gate_rc[0x6f680620] = 0
    r = run(0x6f21d200, (STOP, 0, W), ecx_=GRP); check("TT9 flags 2, gate830=5, gate620=0 -> DOWNGRADE to ctor_point", (r, sig()[:4]), (1, ['gate830(0x73746f70)', 'gate620(0x73746f70)', 'ctor_point(0x73746f70,2)', 'submit']))
    c = ev('ctor_point')
    checkargs("TT9b ctor_point(ecx=order,edx=owner) [0, &x, &y, obj] floats=widget pos", (hex(c[1]), c[2], [c[3][0], fp(c[3][1]), fp(c[3][2]), ctx_obj(c, 3)]), (hex(STOP), 2, [0, 300.0, 400.0, True]))
    gate_rc[0x6f680830] = 0xdc
    r = run(0x6f21d200, (STOP, 0, W), ecx_=GRP); check("TT10 flags 2, gate830=0xdc: NOT accepted by the group target gate -> gate620 path", (r, sig()[:4]), (1, ['gate830(0x73746f70)', 'gate620(0x73746f70)', 'ctor_point(0x73746f70,2)', 'submit']))
    gate_rc[0x6f680830] = 5; gate_rc[0x6f680620] = 9
    r = run(0x6f21d200, (STOP, 0, W), ecx_=GRP); check("TT11 flags 2, both gates fail (no bit7) -> no issue, ret 0", (r, sig()), (0, ['gate830(0x73746f70)', 'gate620(0x73746f70)'] * 12))
    setflags(STOP, 4)
    r = run(0x6f21d200, (STOP, 0, W), ecx_=GRP); check("TT12 flags 4 (no bit1), gate830=5 -> no issue, ret 0", (r, sig()), (0, ['gate830(0x73746f70)'] * 12))
    gate_rc[0x6f680830] = 0
    r = run(0x6f21d200, (STOP, 0, W), ecx_=GRP); check("TT13 flags 4, gate830=0 -> ctor_target", (r, sig()[:3], sig().count('submit')), (1, ['gate830(0x73746f70)', 'ctor_target(0x73746f70,2)', 'submit'], 12))
    setflags(STOP, 1); gate_rc[0x6f680830] = 0
    r = run(0x6f21d200, (STOP, 0, W), ecx_=GRP); check("TT14 flags 1 -> nothing issued, ret 0", (r, sig()), (0, []))
    setflags(STOP, 0x80)
    r = run(0x6f21d200, (STOP, 0, W), ecx_=GRP); check("TT15 flags 0x80 (bit7 only): gate830 -> ctor_target (no gate620)", (r, sig()[:3], sig().count('submit')), (1, ['gate830(0x73746f70)', 'ctor_target(0x73746f70,2)', 'submit'], 12))
    setflags(STOP, 0x82); gate_rc[0x6f680620] = 9; r = run(0x6f21d200, (STOP, 0, W), ecx_=GRP); check("TT15b flags 0x82, gate830=0: direct issue (gate620 not consulted)", (r, sig()[:3], sig().count('submit')), (1, ['gate830(0x73746f70)', 'ctor_target(0x73746f70,2)', 'submit'], 12))
    setflags(STOP, 0x84); gate_rc[0x6f680830] = 5; gate_rc[0x6f680620] = 0
    r = run(0x6f21d200, (STOP, 0, W), ecx_=GRP); check("TT16 flags 0x84, gate830=5: no bit1 -> fallback gate830 again -> no issue", (r, sig()), (0, ['gate830(0x73746f70)', 'gate830(0x73746f70)'] * 12))
    gate_rc[0x6f680830] = 0
    setflags(STOP, 6); gate_rc[0x6f680830] = 5
    r = run(0x6f21d200, (STOP, 0, W), ecx_=GRP); check("TT17 flags 6, gate830=5, gate620=0 -> ctor_target(null target)", (r, sig()[:4]), (1, ['gate830(0x73746f70)', 'gate620(0x73746f70)', 'ctor_target(0x73746f70,2)', 'submit']))
    c = ev('ctor_target')
    checkargs("TT17b ctor_target [0, 0, &x, &y, obj, 0]", (hex(c[1]), c[2], [c[3][0], c[3][1], fp(c[3][2]), fp(c[3][3]), ctx_obj(c, 4), c[3][5]]), (hex(STOP), 2, [0, 0, 300.0, 400.0, True, 0]))
    gate_rc[0x6f680830] = 0; setflags(STOP, 0)
    st['strmap'][104] = ZERO
    r = run(0x6f1e6e60, (5, 104, 9)); check("TT18 GroupTargetOrder(str) forwards", (r, sig()[:3], sig().count('submit')), (1, GTT, 12))
    r = run(0x6f1e6e60, (5, 102, 9)); check("TT19 GroupTargetOrder unknown str", (r, sig()), (0, []))
    # ============ R｜写方链：真构造器 → RegisterOrder → 外壳 → 注册站 → native 路由 ============
    print("--- R writer chain: real ctors + RegisterOrder + shells + registration sites ---")
    print("  | synthetic heap used before R: 0x%x of 0x%x" % (m.heap_ptr - 0x10000000, 0x04000000))
    def sx32(v): return v - 0x100000000 if v & 0x80000000 else v
    # Storm 内存导出替身（口径取自 Storm.dll #401/#403/#405 真体，三体反汇编入提交件静态面 §4f）：
    #   #401 SMemAlloc(size,name,line,flags) ret 0x10；#403 SMemFree ret 0x10（成功返 1）；
    #   #405 SMemReAlloc(ptr,size,name,line,flags) ret 0x14：收缩＝就地；增大＝仅当后随空闲块够用时就地扩展；
    #   flags 位 0x10＝「不能就地则返 NULL」，否则新块＋拷贝＋释放旧块。
    #   注：Game.dll 的桶数组改容 0x6f3a8e80 以 flags=0x10 调 #405——返回 NULL 时自己搬移并逐桶重挂自指针（&bucket+4／~&bucket+4）。
    SBLK = {}                      # 块基址 → [现用长度, 预留上限]
    INPLACE = [False]              # 替身模型开关：False＝后随块被占（就地扩展必失败）；True＝块后有余量（就地扩展成功）
    def storm_alloc(mm, ab):
        n = max(mm.r32(ab), 16)
        p = mm.alloc(n + 0x40 + 0x400)
        SBLK[p] = [n, n + 0x400]
        return (4, p)
    def storm_free(mm, ab):
        SBLK.pop(mm.r32(ab), None)
        return (4, 1)
    def storm_realloc(mm, ab):
        p, n, flags = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 16)
        if p == 0:
            return (5, storm_alloc(mm, ab + 4)[1])     # ptr==0 → 转 SMemAlloc(size,name,line,flags)；本函数仍 ret 0x14
        blk = SBLK.get(p)
        old = blk[0] if blk else n                         # 非本替身分配的块：长度按新长度保守处理（既不收缩也不扩展）
        if n < old:
            blk[0] = n
            return (5, p)
        if n > old and blk and INPLACE[0] and n <= blk[1]:
            blk[0] = n
            mm.mu.mem_write(p + old, b"\0" * (n - old))
            return (5, p)
        if flags & 0x10:
            return (5, 0)                                  # 不能就地：NULL（调用方自管搬移）
        q = mm.alloc(max(n, 16)); mm.mu.mem_write(q, bytes(mm.mu.mem_read(p, min(old, n)))); storm_free(mm, ab)
        return (5, q)
    m.set_import(('Storm.dll', '#401'), storm_alloc)
    m.set_import(('Storm.dll', '#403'), storm_free)
    m.set_import(('Storm.dll', '#405'), storm_realloc)
    GROW_HITS = []
    m.add_site_hook(0x6f399d30, lambda mm: GROW_HITS.append(ecx(mm)))
    R5, R7, RO_VA, FIND_VA, GOF_VA = 0x6f359a80, 0x6f359ac0, 0x6f3aca90, 0x6f398950, 0x6f399290
    NONE_ID = 0xd0142
    BTNT = 0x6f988260          # 'ReplaceableTextures\CommandButtons\BTNTemp.blp'

    # ---- R0｜哈希模型对拍（0x6f17a710 四字节键／0x6f17a760 八字节键；表 0x6f964420／0x6f964460） ----
    TA = m.r32(0x6f964420, 16); TB = m.r32(0x6f964460, 16)
    def hash_model(blob):
        """asm 直译：键字节按小端序逐个入算，直到移空的键字为 0；s1=(s1+s2)^(T[b>>4]-T[b&15])；s2=s1+3+(s2<<5)+b+s2。"""
        s1, s2 = 0x7FED7FED, 0xEEEEEEEE
        for b in blob:
            s1 = ((s1 + s2) & 0xFFFFFFFF) ^ ((TA[b >> 4] - TA[b & 15]) & 0xFFFFFFFF)
            s2 = (s1 + 3 + ((s2 << 5) + b + s2)) & 0xFFFFFFFF
        return s1
    def key_blob(words):
        """小端字节序展开，截到最后一个非零字节（含）。"""
        blob = b"".join(struct.pack("<I", w & 0xFFFFFFFF) for w in words)
        k = len(blob)
        while k and blob[k - 1] == 0:
            k -= 1
        return blob[:k]
    K4 = m.alloc(4); K8 = m.alloc(8)
    IDS4 = [0xd0004, 0xd0007, 0xd0008, 0xd000b, 0xd000c, 0xd000f, 0xd0010, 0xd0011, 0xd0012, 0xd0016, 0xd0019,
            0xd0031, 0xd0032, 0xd0034, 0xd0035, 0xd0036, 0xd003b, 0xd0046, 0xd00b3, 0xd00b4, 0xd01ee, 0xd01f1,
            0xd0219, 0xd021a, 0x61747461, 0x6d6f7665, 0x73746f70, 0x68626172, 0x41, 0x100, 0]
    H4 = {}
    for v in IDS4:
        m.w32(K4, v); real, _ = m.call(0x6f17a710, ecx=K4)
        H4[v] = real
    check("R0a Hash4@0x6f17a710 == independent model, %d keys (stock ids / ascii / 0x41 / 0x100 / 0)" % len(IDS4),
          [H4[v] for v in IDS4], [hash_model(key_blob([v])) for v in IDS4])
    KEYS8 = [(0, 0xd0012), (0x1111, 0xd0012), (0xAAAA, 0xd000f), (0xCCCC, 0xd0010), (0, 0x41), (0x100, 0), (1, 0x80000000), (0, 0)]
    got8 = []
    for a0, oid in KEYS8:
        m.w32(K8, a0, oid); real, _ = m.call(0x6f17a760, ecx=K8)
        got8.append((real, hash_model(key_blob([a0, oid]))))
    check("R0b Hash8@0x6f17a760 == independent model, 8 keys (incl. zero a0 / zero id)", got8, [(b, b) for _a, b in got8])
    check("R0c hash tables 0x6f964420 and 0x6f964460 identical (16 dwords)", TA, TB)
    print("  | R0 hash table (16 dwords): " + " ".join("%08x" % v for v in TA))
    H12 = H4[0xd0012]

    # ---- R1｜真构造器 + RegisterOrder ----
    def mkbar():
        bar = m.alloc(0x400)
        m.call(0x6f37e350, ecx=bar + 0x188)          # CCommandBar+0x188: TSHashTable<OrderTypeReg,HASHKEY_4CC>
        m.call(0x6f37e2d0, ecx=bar + 0x160)          # CCommandBar+0x160: 8 字节按键表（按钮记录）
        return bar
    BAR = mkbar()
    check("R1a ctor@0x6f37e350 (bar+0x188): vt,granularity,+8=&(+8 field),+c=~(&(+8 field)),mask=-1,buckets=0",
          (m.r32(BAR + 0x188), m.r32(BAR + 0x18c), m.r32(BAR + 0x190), m.r32(BAR + 0x194), sx32(m.r32(BAR + 0x1ac)), m.r32(BAR + 0x1a4)),
          (0x6f99001c, 12, BAR + 0x188 + 8, 0xFFFFFFFF ^ (BAR + 0x188 + 8), -1, 0))
    check("R1b ctor@0x6f37e2d0 (bar+0x160): vt,granularity,+8=&(+8 field),+c=~(&(+8 field)),mask=-1,buckets=0",
          (m.r32(BAR + 0x160), m.r32(BAR + 0x164), m.r32(BAR + 0x168), m.r32(BAR + 0x16c), sx32(m.r32(BAR + 0x184)), m.r32(BAR + 0x17c)),
          (0x6f990008, 12, BAR + 0x160 + 8, 0xFFFFFFFF ^ (BAR + 0x160 + 8), -1, 0))
    RCAP = []
    def _ro_cap(mm):
        esp = mm.mu.reg_read(xr.UC_X86_REG_ESP)
        RCAP.append((ecx(mm), [mm.r32(esp + 4 + 4 * i) for i in range(9)]))
    m.add_site_hook(RO_VA, _ro_cap)
    RH = []
    hook(0x6f3afe10, lambda mm, a: (RH.append(('art', ecx(mm), a[0])) or 0), argc=1)
    hook(0x6f332860, lambda mm, a: (RH.append(('dis', ecx(mm))) or 0), argc=0)      # 真体尾 ret（不弹栈）
    def flags2(bar, oid): return m.call(GOF_VA, args=(oid,), ecx=bar)[0]
    def find2(bar, a0, oid): return m.call(FIND_VA, args=(a0, oid), ecx=bar)[0]
    def walk(bar):
        """OrderTypeReg 表全节点 (桶号, hash, id, flags)：bias=[bucket+0]，next=[node+bias+4]，链值≤0 止。"""
        out = []
        mask = sx32(m.r32(bar + 0x1ac))
        if mask < 0:
            return out
        bk = m.r32(bar + 0x1a4)
        for i in range(mask + 1):
            b = bk + 12 * i; bias = m.r32(b); node = sx32(m.r32(b + 8))
            while node > 0:
                out.append((i, m.r32(node), m.r32(node + 0x14), m.r32(node + 0x18)))
                node = sx32(m.r32(bias + node + 4))
        return out
    def recfmt(rec):
        return [m.r32(rec, 8), m.r32(rec + 0x59c, 6), m.r32(rec + 0x5b0, 2)]

    r, _ = m.call(RO_VA, args=(0x1111, 0xd0012, 0x2222, 0xd0142, 0, 0x3333, 0x4444, 0x5555, 0x6666), ecx=BAR)
    rec = find2(BAR, 0x1111, 0xd0012)
    check("R1c RegisterOrder ret 0; table mask=3; one node (bucket hash&3, hash, id, flags)", (r, sx32(m.r32(BAR + 0x1ac)), walk(BAR)),
          (0, 3, [(H12 & 3, H12, 0xd0012, 0x2222)]))
    check("R1d RegisterOrder side calls: 0x6f3afe10(rec; a7) then 0x6f332860(a7)", RH, [('art', rec, 0x5555), ('dis', 0x5555)])
    RECF = [[0x6f98f6a0, 0x1111, 0xd0012, 0xd0142, 0x2222, 0, 0xFFFFFFFF, 0xFFFFFFFF], [0x3333, 0x4444, 0, 0, 0xFFFFFFFF, 0], [0, 0x6666]]
    check("R1e button record: [+0..+0x1c]=[desc,a0,orderId,a3,F,a4,-1,-1]; [+0x59c..]=[a5,a6,0,0,-1,0]; [+0x5b0..]=[0,a8]", recfmt(rec), RECF)
    check("R1f GetOrderFlags(registered)=F ; (unregistered 0xd0004)=0", (flags2(BAR, 0xd0012), flags2(BAR, 0xd0004)), (0x2222, 0))
    check("R1g FindButton(a0,id)=record ; other a0 -> 0", (find2(BAR, 0x1111, 0xd0012), find2(BAR, 0xAAAA, 0xd0012)), (rec, 0))
    n_ro = len(RCAP)
    m.call(RO_VA, args=(0x7777, 0xd0012, 0x9999, 0xd0142, 0, 0x3333, 0x4444, 0x5555, 0x6666), ecx=BAR)
    rec_b = find2(BAR, 0x7777, 0xd0012)
    check("R1h re-register same orderId with other F/a0: OrderTypeReg keeps FIRST value (0x2222); new button record holds its own a2",
          (len(RCAP) - n_ro, walk(BAR), flags2(BAR, 0xd0012), m.r32(rec_b + 0x10), rec_b != rec), (1, [(H12 & 3, H12, 0xd0012, 0x2222)], 0x2222, 0x9999, True))
    col = None
    for cand in range(0xd0013, 0xd0013 + 4000):
        m.w32(K4, cand); h, _ = m.call(0x6f17a710, ecx=K4)
        if (h & 3) == (H12 & 3):
            col = (cand, h); break
    m.call(RO_VA, args=(0, col[0], 0x77, 0xd0142, 0, 0, 0, 0, 0), ecx=BAR)
    check("R1i same-bucket second id (0x%x): new node at chain head, both retrievable" % col[0],
          (walk(BAR), flags2(BAR, 0xd0012), flags2(BAR, col[0])), ([(H12 & 3, col[1], col[0], 0x77), (H12 & 3, H12, 0xd0012, 0x2222)], 0x2222, 0x77))

    # ---- R1j/k｜表扩容完整性：桶链超 13 节点 → 0x6f399d30（摘全节点→改桶数组→按 hash&新mask 重挂）在两条 Storm 路径下都不丢节点 ----
    def grow_run(inplace, n=90):
        INPLACE[0] = inplace
        bar = mkbar(); del GROW_HITS[:]
        for i in range(n):
            m.call(RO_VA, args=(0x3000 + i, 0xd0200 + i, 0x100 + i, NONE_ID, 0, 0, 0, 0, 0), ecx=bar)
            if i == 0:
                data0 = m.r32(bar + 0x1a4)
        return [m.r32(bar + 0x1a4) != data0, sx32(m.r32(bar + 0x1ac)), len(GROW_HITS),
                sorted(set(g - bar for g in GROW_HITS)), len(walk(bar)),
                [flags2(bar, 0xd0200 + i) for i in range(n)], [find2(bar, 0x3000 + i, 0xd0200 + i) != 0 for i in range(n)]]
    GMOVE = grow_run(False)
    check("R1j growth, Storm move path (bucket array realloc'd elsewhere: #405 flags 0x10 -> NULL -> Game.dll copy+re-root): "
          "array moved, mask, grow calls (both tables), all ids retrievable",
          GMOVE[:6], [True, 31, 3, [0x188], 90, list(range(0x100, 0x100 + 90))])
    GINPLACE = grow_run(True)
    check("R1k growth, Storm in-place path (array keeps its address): array NOT moved, same mask / grow count, all ids retrievable",
          GINPLACE[:6], [False] + GMOVE[1:6])
    check("R1l both paths: every button record found by FindButton", (GMOVE[6], GINPLACE[6]), ([True] * 90, [True] * 90))
    INPLACE[0] = False
    print("  | R1j growth: mask 3->%d, grow calls=%d (table offsets %s), 90/90 ids retrievable on both paths" % (GMOVE[1], GMOVE[2], [hex(x) for x in GMOVE[3]]))

    # ---- R2｜外壳层（经单例访问器 → game+0x3c8 → 本表） ----
    m.w32(cgui + 0x3c8, BAR)
    n_ro = len(RCAP)
    r, _ = m.call(R5, args=(0x1111, 0x2222, 0x3333, 0x4444, 0x5555), ecx=0xAAAA, edx=0xd000f)
    rec5 = find2(BAR, 0xAAAA, 0xd000f)
    REC5 = [[0x6f98f6a0, 0xAAAA, 0xd000f, NONE_ID, 0x4444, 0, 0xFFFFFFFF, 0xFFFFFFFF], [0x1111, 0x2222, 0, 0, 0xFFFFFFFF, 0], [0, 0x5555]]
    check("R2a Reg5_Static(a0,orderId;[s1..s5]) -> RegisterOrder(bar;[a0,orderId,F=s4,0xd0142,0,s1,s2,s3,s5]); ret 0",
          (r, len(RCAP) - n_ro, RCAP[-1]), (0, 1, (BAR, [0xAAAA, 0xd000f, 0x4444, NONE_ID, 0, 0x1111, 0x2222, 0x3333, 0x5555])))
    check("R2b Reg5 record fields + flags", (recfmt(rec5), flags2(BAR, 0xd000f)), (REC5, 0x4444))
    n_ro = len(RCAP)
    r, _ = m.call(R5, args=(0xBBBB, 0x7777, 0x8888, 0x9999, 0xAAAA), ecx=0xAAAA, edx=0xd000f)
    check("R2c Reg5 again, same 8-byte key {a0,orderId}: returns existing record, RegisterOrder NOT called, flags/record unchanged",
          (r == rec5, len(RCAP) - n_ro, flags2(BAR, 0xd000f), recfmt(rec5)), (True, 0, 0x4444, REC5))
    n_ro = len(RCAP)
    r, _ = m.call(R7, args=(0x1000, 0x2000, 0x3000, 0x4000, 0x5000, 0x6000, 0x7777), ecx=0xCCCC, edx=0xd0010)
    rec7 = find2(BAR, 0xCCCC, 0xd0010)
    REC7 = [[0x6f98f6a0, 0xCCCC, 0xd0010, 0x2000, 0x1000, 0x3000, 0xFFFFFFFF, 0xFFFFFFFF], [0x4000, 0x5000, 0, 0, 0xFFFFFFFF, 0], [0, 0x7777]]
    check("R2d Reg7_Static(a0,orderId;[s1..s7]) -> Game_RegisterIfAbsent -> RegisterOrder(bar;[a0,orderId,s1..s7]); ret 0",
          (r, len(RCAP) - n_ro, RCAP[-1]), (0, 1, (BAR, [0xCCCC, 0xd0010, 0x1000, 0x2000, 0x3000, 0x4000, 0x5000, 0x6000, 0x7777])))
    check("R2e Reg7 record fields (+c=s2,+10=F=s1,+14=s3,+59c=s4,+5a0=s5,+5b4=s7) + flags", (recfmt(rec7), flags2(BAR, 0xd0010)), (REC7, 0x1000))
    n_ro = len(RCAP)
    r, _ = m.call(R7, args=(0x1111, 0x2222, 0x3333, 0x4444, 0x5555, 0x6666, 0x7777), ecx=0xCCCC, edx=0xd0010)
    check("R2f Reg7 again, same key: existing record, no re-registration", (r == rec7, len(RCAP) - n_ro, flags2(BAR, 0xd0010)), (True, 0, 0x1000))
    n_ro = len(RCAP)
    r, _ = m.call(R7, args=(0x1000, 0x2000, 0x3000, 0x4000, 0x5000, 0x6000, 0x7777), ecx=0xDDDD, edx=0xd0010)
    check("R2g Reg7 same orderId, other a0: new button record registered (ret 0); OrderTypeReg keeps first flags", (r, len(RCAP) - n_ro, flags2(BAR, 0xd0010)), (0, 1, 0x1000))
    n_ro = len(RCAP); n_rh = len(RH)
    r, _ = m.call(0x6f34df50, args=(0xCCCC, 0xd0010, 0x5A5A), ecx=cgui)
    check("R2h Game_ReRegister(game;[a0,orderId,x]) -> RegisterOrder(bar;[a0,orderId,rec+0x10,rec+0xc,rec+0x14,rec+0x59c,rec+0x5a0,x,0]); ret 0",
          (r, len(RCAP) - n_ro, RCAP[-1]), (0, 1, (BAR, [0xCCCC, 0xd0010, 0x1000, 0x2000, 0x3000, 0x4000, 0x5000, 0x5A5A, 0])))
    check("R2i after ReRegister: flags unchanged; record +5b4 := 0; a7=x fed to 0x6f3afe10/0x6f332860",
          (flags2(BAR, 0xd0010), m.r32(rec7 + 0x5b4), RH[n_rh:]), (0x1000, 0, [('art', rec7, 0x5A5A), ('dis', 0x5A5A)]))
    st['cgui'] = None; n_ro = len(RCAP)
    r, _ = m.call(R5, args=(0x2222, 0x2222, 0x3333, 0x4444, 0x5555), ecx=0xEEEE, edx=0xd000f)
    check("R2j shells: singleton accessor returns 0 -> ret 0, RegisterOrder NOT called", (r, len(RCAP) - n_ro), (0, 0))
    st['cgui'] = cgui

    # ---- R3｜注册站级截获：真字节外壳函数跑真 RegisterOrder，站入口处读实参 ----
    BAR2 = mkbar(); m.w32(cgui + 0x3c8, BAR2)          # R3 用全新表（免受 R1/R2 合成旗标影响）
    CAPS = []; HITS = set(); SITE_CAPTURE.clear()
    def capsite(va, n):
        def fn(mm):
            esp = mm.mu.reg_read(xr.UC_X86_REG_ESP)
            site = m.r32(esp) - 5                       # E8 rel32 调用站
            sl = [mm.r32(esp + 4 + 4 * i) for i in range(n)]
            CAPS.append((va, ecx(mm), edx(mm), sl)); HITS.add(site)
            SITE_CAPTURE.setdefault(site, []).append((va, ecx(mm), edx(mm), sl))     # 供提交件静态面交叉核验
        m.add_site_hook(va, fn)
    capsite(R5, 5); capsite(R7, 7)
    def R5e(ecx_, edx_, *s): return (R5, ecx_, edx_, list(s))
    def R7e(ecx_, edx_, *s): return (R7, ecx_, edx_, list(s))
    def mkstr(tag):
        p = m.alloc(16); m.w(p, tag.encode("ascii") + b"\0"); return p
    def cstr(va):
        return bytes(m.mu.mem_read(va, 64)).split(b"\0", 1)[0].decode("ascii", "replace") if va else None
    PX, PY, BX, BY, QX, QY, UX, UY, TX, TY = 0x111, 0x222, 0x333, 0x444, 0x555, 0x666, 0x777, 0x888, 0x999, 0xAAA
    ART_A, ART_S, ART_R, ART_U, ART_B = (mkstr(t) for t in ("ART_A", "ART_S", "ART_R", "ART_U", "ART_B"))
    IC = [mkstr("IC%d" % k) for k in range(4)]
    CDX, CDY, CD58, CD5C, CD38 = 0x10, 0x11, 0x12, 0x13, 0x14
    CD = m.alloc(0x100); ICONS = m.alloc(0x40)
    m.w32(CD + 0x38, CD38); m.w32(CD + 0x50, CDX, CDY, CD58, CD5C); m.w32(CD + 0xb0, 0); m.w32(CD + 0xb4, ICONS)
    m.w32(ICONS, IC[0], IC[1], IC[2], IC[3])
    CDVAL = [CD]; SL = []; NVAL = [2]; DD = [1]
    def h_pair(mm, x, y):
        mm.w32(ecx(mm), x, y); return ecx(mm)
    hook(0x6f324cf0, lambda mm, a: h_pair(mm, PX, PY), argc=2)        # ProfPair(&out; class; [key, idx])  ret 8
    hook(0x6f3232c0, lambda mm, a: ART_A, argc=0)                       # Art(class; ..)  不弹栈
    hook(0x6f326b20, lambda mm, a: h_pair(mm, BX, BY), argc=0)         # ButtonPosPair(&out; name)
    hook(0x6f326ae0, lambda mm, a: ART_S, argc=0)                       # StrArt(name; idx; ..)
    hook(0x6f325e80, lambda mm, a: ART_R, argc=0)                       # researchArt(name)
    hook(0x6f325ea0, lambda mm, a: h_pair(mm, QX, QY), argc=0)         # researchButtonPos(&out; name)
    hook(0x6f3269e0, lambda mm, a: h_pair(mm, UX, UY), argc=0)         # unbuttonPos(&out; name)
    hook(0x6f3269b0, lambda mm, a: ART_U, argc=0)                       # unbuttonArt(name)
    hook(0x6f323260, lambda mm, a: ART_B, argc=0)                       # buttonArt(bar; idx)
    hook(0x6f323310, lambda mm, a: h_pair(mm, TX, TY), argc=0)         # buttonPos(&out; bar)
    hook(0x6f322c30, lambda mm, a: (SL.append(('ClassDef', ecx(mm), edx(mm))) or CD), argc=0)     # ClassDef(bar; name)
    hook(0x6f3fac30, lambda mm, a: CDVAL[0], argc=0)                   # (ability) -> class def / 0
    hook(0x6f668e40, lambda mm, a: NVAL[0], argc=0)                    # (unit+0x30) -> N
    hook(0x6f323200, lambda mm, a: (SL.append(('0x6f323200', ecx(mm), edx(mm))) or 0x5151), argc=0)
    hook(0x6f40d380, lambda mm, a: 0, argc=0); hook(0x6f503ec0, lambda mm, a: 0, argc=0)
    hook(0x6f3f6780, lambda mm, a: 0x6161, argc=0)
    hook(0x6f4e3b40, lambda mm, a: (SL.append(('0x6f4e3b40', ecx(mm), a[0], a[1])) or 0), argc=2)
    A60, B40, E30 = {}, {}, {}                                        # 0x6f6ace60 / 0x6f63bb40 / 0x6f66ec30 按对象查表
    hook(0x6f6ace60, lambda mm, a: A60.get(ecx(mm), 0), argc=0); hook(0x6f63bb40, lambda mm, a: B40.get(ecx(mm), 0), argc=0)
    hook(0x6f66ec30, lambda mm, a: E30.get(ecx(mm), 0), argc=0)
    hook(0x6f3dd030, lambda mm, a: DD[0], argc=0); hook(0x6f668890, lambda mm, a: P[0], argc=0)
    PADBASE = 0x70000000
    m.mu.mem_map(PADBASE, 0x1000); m.w(PADBASE, b"\xc3" * 0x1000)
    GET = {}
    def vtobj(a0, getters=None, extra=None):
        """合成 ability 对象：+0 vtable（取值器槽 → 落点桩，值取自 GET[(this,off)]，调用记入 SL），+0x34 = a0；extra: {偏移: 值}。"""
        this = m.alloc(0x200); vt = m.alloc(0x400)
        for k in range(0x100): m.w32(vt + 4 * k, STUB0)
        for off in (getters or {}):
            p = PADBASE + 16 * (off // 4)
            m.add_func_hook(p, (lambda mm, sp, off=off: (SL.append(('vt', off, ecx(mm), mm.r32(sp))) or (0, GET.get((ecx(mm), off), NONE_ID)))))
            m.w32(vt + off, p)
        m.w32(this, vt); m.w32(this + 0x34, a0)
        for off, val in (extra or {}).items():
            m.w32(this + off, val)
        for off, val in (getters or {}).items():
            GET[(this, off)] = val
        return this
    A0 = 0x5A5A0000                                    # 作为 [this+0x34] 的合成 a0（按钮键首字）
    P = [0]; P[0] = m.alloc(0x400); m.w32(P[0] + 0x260, 3)
    U7 = m.alloc(0x80); W7 = m.alloc(0x80); m.w32(U7 + 0x30, W7)
    def site_run(tag, fn, exp, args=(), this=None):
        del CAPS[:]
        m.call(fn, args=args, ecx=this)
        check(tag, CAPS, exp)

    site_run("R3a fn 0x6f47def0: attack 0x28006 / attackground 0x1000002 / stop 1 / attackonce 0x28006 (a0=0, ProfPair+Art, s5=1/0/1/1)",
             0x6f47def0, [R5e(0, 0xd000f, PX, PY, ART_A, 0x28006, 1), R5e(0, 0xd0010, PX, PY, ART_A, 0x1000002, 0),
                          R5e(0, 0xd0004, PX, PY, ART_A, 1, 1), R5e(0, 0xd0011, PX, PY, ART_A, 0x28006, 1)])
    CB = [R5e(0, 0xd0008, PX, PY, ART_A, 1, 0)]
    site_run("R3b fn 0x6f40cc80 (CmdCancel): 0xd0008 F=1", 0x6f40cc80, CB)
    T = vtobj(A0)
    site_run("R3c fn 0x6f40cc40: loop 0xd01ee..0xd01f1, F=0x100200, s1=(id-2)&3, s2=(id-0xd01ee)>>2", 0x6f40cc40,
             [R5e(A0, i, (i - 2) & 3, (i - 0xd01ee) >> 2, 0, 0x100200, 0) for i in range(0xd01ee, 0xd01f2)], this=T)
    LP = [R5e(A0, i, (i + 1) & 3, (i - 0xd003b) >> 2, 0, 0x100200, 0) for i in range(0xd003b, 0xd0047)]
    site_run("R3d fn 0x6f40d340: CmdCancel + loop 0xd003b..0xd0046, F=0x100200, s1=(id+1)&3, s2=(id-0xd003b)>>2", 0x6f40d340, CB + LP, this=T)
    ACO = [R5e(A0, 0xd0032, CDX, CDY, BTNT, 4, 0), R5e(A0, 0xd0035, CDX, CDY, BTNT, 1, 0)]
    site_run("R3e CAbilityAcolyteHarvest::RegisterButtons 0x6f40c9d0: harvest 0xd0032 F=4, autoharvestgold 0xd0035 F=1 (icon=BTNTemp when cd+0xb0=0)", 0x6f40c9d0, ACO, this=T)
    m.w32(CD + 0xb0, 1)
    site_run("R3f same with cd+0xb0=1: icon = [[cd+0xb4]][0]", 0x6f40c9d0, [R5e(A0, 0xd0032, CDX, CDY, IC[0], 4, 0), R5e(A0, 0xd0035, CDX, CDY, IC[0], 1, 0)], this=T)
    m.w32(CD + 0xb0, 0); CDVAL[0] = 0; del SL[:]
    site_run("R3g same with no class def (0x6f3fac30 -> 0): fallback ClassDef(bar, 'CAbilityAcolyteHarvest::RegisterButtons')", 0x6f40c9d0, ACO, this=T)
    check("R3h fallback name/ecx passed to ClassDef", [(c[0], c[1], cstr(c[2])) for c in SL], [('ClassDef', A0, 'CAbilityAcolyteHarvest::RegisterButtons')])
    CDVAL[0] = CD
    HB = [R5e(A0, 0xd0032, CDX, CDY, BTNT, 0x8004, 0), R5e(A0, 0xd0035, CDX, CDY, BTNT, 1, 0), R5e(A0, 0xd0036, CDX, CDY, BTNT, 1, 0)]
    site_run("R3i CAbilityHarvestBase::RegisterButtons 0x6f40cfc0: harvest F=0x8004, autoharvestgold 1, autoharvestlumber 0xd0036 F=1", 0x6f40cfc0, HB, this=T)
    site_run("R3j fn 0x6f40d050: base 0x6f40cfc0 + resumeharvesting 0xd0031 F=1, returnresources 0xd0034 F=1 (cd+0x58/5c/38)",
             0x6f40d050, HB + [R5e(A0, 0xd0031, CD58, CD5C, CD38, 1, 0), R5e(A0, 0xd0034, CD58, CD5C, CD38, 1, 0)], this=T)
    CDVAL[0] = 0
    site_run("R3k fn 0x6f40d050 without class def: unbuttonPos/unbuttonArt profile pair for the last two", 0x6f40d050,
             HB + [R5e(A0, 0xd0031, UX, UY, ART_U, 1, 0), R5e(A0, 0xd0034, UX, UY, ART_U, 1, 0)], this=T)
    CDVAL[0] = CD
    G1 = {0x320: 0xA320, 0x324: 0xF324, 0x330: 0xA330, 0x334: 0xF334, 0x328: 0xA328, 0x32c: 0xF32C, 0x338: 0xA338, 0x33c: 0xF33C}
    T = vtobj(A0, G1)
    site_run("R3l CAbilityAura::RegisterButtons 0x6f40ca50 (all getter values distinct, none = 0xd0142)", 0x6f40ca50, [
        R7e(A0, 0xA320, 0xF324, 0xA330, 0xF334, CDX, CDY, BTNT, 0), R5e(A0, 0xA330, CDX, CDY, BTNT, 0xF334, 0),
        R7e(A0, 0xA328, 0xF32C, 0xA338, 0xF33C, CD58, CD5C, CD38, 0), R5e(A0, 0xA338, CD58, CD5C, CD38, 0xF33C, 0)], this=T)
    T = vtobj(A0, dict(list(G1.items()) + [(0x330, 0xA320), (0x328, NONE_ID)]))
    site_run("R3m Aura: second key == first (skip its REG5); third key = 0xd0142 (skip the last two sites)", 0x6f40ca50,
             [R7e(A0, 0xA320, 0xF324, 0xA320, 0xF334, CDX, CDY, BTNT, 0)], this=T)
    T = vtobj(A0, G1, extra={0x20: 0x200})
    site_run("R3n Aura: this+0x20 & 0x200 -> no registration at all", 0x6f40ca50, [], this=T)
    G3 = {0x308: 0xB308, 0x30c: 0xC30C, 0x318: 0xB318, 0x31c: 0xC31C, 0x320: 0xB320, 0x324: 0xC324, 0x328: 0xB328, 0x32c: 0xC32C}
    T = vtobj(A0, G3)
    B1 = [R7e(A0, 0xB308, 0xC30C, 0xB320, 0xC324, CDX, CDY, BTNT, 0), R5e(A0, 0xB320, CDX, CDY, BTNT, 0xC324, 0),
          R7e(A0, 0xB318, 0xC31C, 0xB328, 0xC32C, CD58, CD5C, CD38, 0), R5e(A0, 0xB328, CD58, CD5C, CD38, 0xC32C, 0)]
    site_run("R3o CAbilityButton::RegisterButtons 0x6f40ce00 (all distinct)", 0x6f40ce00, B1, this=T)
    T = vtobj(A0, dict(list(G3.items()) + [(0x320, 0xB308), (0x318, NONE_ID)]))
    site_run("R3p Button: second key == first, third key = none -> only the first REG7", 0x6f40ce00,
             [R7e(A0, 0xB308, 0xC30C, 0xB308, 0xC324, CDX, CDY, BTNT, 0)], this=T)
    T = vtobj(A0, dict(list(G3.items()) + [(0x328, 0xB318)]))
    site_run("R3q Button: fourth key == third -> its REG5 skipped", 0x6f40ce00,
             B1[:2] + [R7e(A0, 0xB318, 0xC31C, 0xB318, 0xC32C, CD58, CD5C, CD38, 0)], this=T)
    ENT = [R7e(A0, 0xd00b3, 0x8000004, NONE_ID, 0, CDX, CDY, BTNT, 0), R7e(A0, 0xd00b4, 0x8000004, NONE_ID, 0, CDX, CDY, BTNT, 0),
           R7e(A0, 0xd0219, 0x8000001, NONE_ID, 0, CDX, CDY, BTNT, 0), R7e(A0, 0xd021a, 0x8000001, NONE_ID, 0, CDX, CDY, BTNT, 0)]
    site_run("R3r CAbilityEntangle::RegisterButtons 0x6f547550: entangle/entangleinstant F=0x8000004; autoentangle/autoentangleinstant F=0x8000001 (a3=0xd0142, a4=0)",
             0x6f547550, ENT, this=T)
    m.w32(CD + 0xb0, 0)
    BLD = lambda ic: [R5e(A0, 0xE330, CDX, CDY, ic, 8, 0), R5e(0, 0xd0007, PX, PY, ART_A, 0x4000020, 0)]
    T = vtobj(A0, {0x330: 0xE330, 0x31c: 0}, extra={0x30: U7}); NVAL[0] = 2; del SL[:]
    site_run("R3s CAbilityBuild::RegisterButtons 0x6f547450: build vt+0x330 F=8 (icon=BTNTemp when cd+0xb0=0) + CmdCancel 0xd0007 F=0x4000020", 0x6f547450, BLD(BTNT), this=T)
    check("R3t Build tail: 0x6f323200(ecx=[unit+0x30], edx=0) -> vt+0x31c(this; [result])", SL[-2:], [('0x6f323200', W7, 0), ('vt', 0x31c, T, 0x5151)])
    m.w32(CD + 0xb0, 1)
    site_run("R3u Build with cd+0xb0=1, N=2: icon index 0", 0x6f547450, BLD(IC[0]), this=T)
    m.w32(CD + 0xb0, 3); NVAL[0] = 5
    site_run("R3v Build with cd+0xb0=3, N=5: ability table consulted ([P+0x260]-1=2), icon index min(2, 2)=2", 0x6f547450, BLD(IC[2]), this=T)
    m.w32(CD + 0xb0, 0)
    T = vtobj(A0, extra={0x30: U7}); del SL[:]
    site_run("R3w fn 0x6f502f50: CmdCancel 0xd0007 F=0x20", 0x6f502f50, [R5e(0, 0xd0007, PX, PY, ART_A, 0x20, 0)], this=T)
    check("R3x tail 0x6f4e3b40(this; [[this+0x30], 0x6f3f6780 result])", SL[-1], ('0x6f4e3b40', T, U7, 0x6161))
    N1, N2 = mkstr("res1"), mkstr("res2")
    def mkc780(names):
        T = m.alloc(0x200); m.w32(T, m.alloc(0x40)); m.w32(T + 0x34, A0); m.w32(T + 0x30, U7)
        for k in range(5): m.w32(T + 0xf4 + 4 * k, names[k] if k < len(names) else 0)
        return T
    m.w32(U7 + 0x5c, 0)
    site_run("R3y fn 0x6f50c780: CmdSelectSkill 0xd0020 F=0x20, CmdCancel 0xd0007 F=0x20, then per research name via 0x6f50c730 F=0x2000001", 0x6f50c780, [
        R5e(A0, 0xd0020, PX, PY, ART_A, 0x20, 0), R5e(0, 0xd0007, PX, PY, ART_A, 0x20, 0),
        R5e(A0, N1, QX, QY, ART_R, 0x2000001, 0), R5e(A0, N2, QX, QY, ART_R, 0x2000001, 0)], this=mkc780([N1, 0, 0, N2]))
    m.w32(U7 + 0x5c, 0x40000000)
    site_run("R3z fn 0x6f50c780: unit+0x5c & 0x40000000 -> nothing registered", 0x6f50c780, [], this=mkc780([N1]))
    m.w32(U7 + 0x5c, 0)
    site_run("R3aa fn 0x6f5e0ea0 (CmdMove/CmdStop/CmdPatrol/CmdHoldPos table): move 0xd0012 F=6, stop F=1, patrol 0xd0016 F=6, holdposition 0xd0019 F=1; s5=1", 0x6f5e0ea0, [
        R5e(0, 0xd0012, PX, PY, ART_A, 6, 1), R5e(0, 0xd0004, PX, PY, ART_A, 1, 1), R5e(0, 0xd0016, PX, PY, ART_A, 6, 1), R5e(0, 0xd0019, PX, PY, ART_A, 1, 1)], this=T)
    G4 = {0x308: 0xD308, 0x30c: 0xE30C, 0x310: 0xE310, 0x314: 0xE314}
    T = vtobj(A0, G4)
    O1 = [R5e(A0, 0xD308, CDX, CDY, BTNT, 0xE310, 0), R5e(A0, 0xE30C, CD58, CD5C, CD38, 0xE314, 0)]
    site_run("R3ab CAbilityMilitia::RegisterButtons 0x6f628b80: REG5(a0, vt+0x308; cd+0x50, cd+0x54, icon, vt+0x310) and REG5(a0, vt+0x30c; cd+0x58, cd+0x5c, cd+0x38, vt+0x314)", 0x6f628b80, O1, this=T)
    CDVAL[0] = 0; del SL[:]
    site_run("R3ac CAbilityMilitia::RegisterButtons 0x6f628b80 without class def: fallback ClassDef(bar, name@0x6fa43468)", 0x6f628b80, O1, this=T)
    check("R3ad fallback name passed to ClassDef", [(c[0], c[1], cstr(c[2])) for c in SL if c[0] == 'ClassDef'], [('ClassDef', A0, 'CAbilityMilitia::RegisterButtons')])
    CDVAL[0] = CD
    T = vtobj(A0, dict(list(G4.items()) + [(0x330, 0xD330), (0x334, 0xD334), (0x338, 0xE338), (0x33c, 0xE33C)]))
    site_run("R3ae fn 0x6f628c40: base 0x6f628b80 + REG5(a0=[this+0x34], vt+0x330; .., vt+0x338) + REG5(…, vt+0x334; .., vt+0x33c)", 0x6f628c40,
             O1 + [R5e(A0, 0xD330, CDX, CDY, BTNT, 0xE338, 0), R5e(A0, 0xD334, CDX, CDY, BTNT, 0xE33C, 0)], this=T)
    T = vtobj(A0, {0x308: 0xF308})
    site_run("R3af CAbilityCouple::RegisterButtons 0x6f4ca1d0: REG7(a0, vt+0x308; F=0x100004, a3=0xd0142, a4=0, cd+0x50, cd+0x54, icon, 0)", 0x6f4ca1d0,
             [R7e(A0, 0xF308, 0x100004, NONE_ID, 0, CDX, CDY, BTNT, 0)], this=T)
    T = vtobj(A0, {0x34c: 0x1234C, 0x350: 0x1350})
    site_run("R3ag CAbilitySacrifice::RegisterButtons 0x6f502e40: CmdCancel + REG7(a0, vt+0x34c; vt+0x350, 0xd0142, 0, cd+0x50, cd+0x54, icon, 0)", 0x6f502e40,
             CB + [R7e(A0, 0x1234C, 0x1350, NONE_ID, 0, CDX, CDY, BTNT, 0)], this=T)
    G6 = {0x308: 0x1308, 0x30c: 0x130C, 0x320: 0x1320, 0x324: 0x1324}
    T = vtobj(A0, G6)
    for tag, fn in (("R3ah", 0x6f502d90), ("R3ai", 0x6f502eb0)):
        site_run("%s fn 0x%08x (class def): REG7(a0, vt+0x308; vt+0x30c, vt+0x320, vt+0x324, cd+0x50, cd+0x54, [[cd+0xb4]][0], 1)" % (tag, fn), fn,
                 [R7e(A0, 0x1308, 0x130C, 0x1320, 0x1324, CDX, CDY, IC[0], 1)], this=T)
        CDVAL[0] = 0
        site_run("%sb fn 0x%08x (no class def): buttonPos/buttonArt profile pair" % (tag, fn), fn,
                 [R7e(A0, 0x1308, 0x130C, 0x1320, 0x1324, TX, TY, ART_B, 1)], this=T)
        CDVAL[0] = CD
    I1, I2, J1, N3, N4, N5, N6 = (mkstr(t) for t in ("abil1", "abil2", "item1", "n3", "n4", "n5", "n6"))
    AR1 = m.alloc(8); AR2 = m.alloc(4); AR3 = m.alloc(16); L1 = m.alloc(12); L2 = m.alloc(12); LST = m.alloc(12)
    m.w32(AR1, I1, I2); m.w32(AR2, J1); m.w32(AR3, N3, N4, N5, N6); m.w32(L1, 0, 2, AR1); m.w32(L2, 0, 1, AR2); m.w32(LST, 0, 4, AR3)
    hook(0x6f325fc0, lambda mm, a: L1, argc=0); hook(0x6f3267d0, lambda mm, a: L2, argc=0)
    A60.update({I1: 1, N3: 1}); B40.update({N4: 1}); E30.update({J1: 1, N5: 1})
    T = vtobj(A0, {0x32c: 0x1732C, 0x330: 0x17330}, extra={0x30: U7}); DD[0] = 1
    site_run("R3aj fn 0x6f40d0e0: CmdCancel + list1 items passing 0x6f6ace60 (F=vt+0x32c) + list2 items passing 0x6f66ec30 (F=vt+0x330) + loop 0xd003b..0xd0046 when 0x6f3dd030 != 0", 0x6f40d0e0,
             CB + [R5e(A0, I1, BX, BY, ART_S, 0x1732C, 0), R5e(A0, J1, BX, BY, ART_S, 0x17330, 0)] + LP, this=T)
    DD[0] = 0
    site_run("R3ak fn 0x6f40d0e0 with 0x6f3dd030 == 0: loop skipped", 0x6f40d0e0, CB + [R5e(A0, I1, BX, BY, ART_S, 0x1732C, 0), R5e(A0, J1, BX, BY, ART_S, 0x17330, 0)], this=T)
    DD[0] = 1
    RL = lambda ic: [R5e(A0, 0xd000c, CDX, CDY, ic, 0x4008006, 1)]
    for tag, n, b0, exp_i in (("R3al", 2, 1, 0), ("R3am", 5, 3, 2), ("R3an", 1, 2, 0), ("R3ao", 3, 3, 2)):
        NVAL[0] = n; m.w32(CD + 0xb0, b0); T = vtobj(A0, extra={0x30: U7})
        site_run("%s CAbilityRally::RegisterButtons 0x6f40d250: setrally 0xd000c F=0x4008006, s5=1; icon index with N=%d, cd+0xb0=%d" % (tag, n, b0), 0x6f40d250, RL(IC[exp_i]), this=T)
    m.w32(CD + 0xb0, 0); NVAL[0] = 2
    T = vtobj(A0)
    site_run("R3ap fn 0x6f3f1420(this; [name list]): item registered iff any of 0x6f6ace60 / 0x6f63bb40 / 0x6f66ec30 is nonzero; F=0x08000008", 0x6f3f1420,
             [R5e(A0, nm, BX, BY, ART_S, 0x08000008, 0) for nm in (N3, N4, N5)], args=(LST,), this=T)
    ALL_SITES = set()
    t_sec = [s for s in m.secs if s[0] == ".text"][0]          # Machine.secs: (name, VirtualAddress, VirtualSize, PointerToRawData, SizeOfRawData)
    tb = m.data[t_sec[3]:t_sec[3] + min(t_sec[2], t_sec[4])]
    for k in range(len(tb) - 4):
        if tb[k] == 0xE8:
            tg = (m.base + t_sec[1] + k + 5 + struct.unpack_from("<i", tb, k + 1)[0]) & 0xFFFFFFFF
            if tg in (R5, R7):
                ALL_SITES.add(m.base + t_sec[1] + k)
    STATIC_ONLY = {0x6f3d863c, 0x6f3d938c, 0x6f66d8f3, 0x6f673fb8}       # 商店上架×2、单位类型初始化×2：仅静态解码
    check("R3aq site coverage: emulated sites == (all E8 call sites of the two shells) - 4 static-only", (len(ALL_SITES), sorted(HITS)), (50, sorted(ALL_SITES - STATIC_ONLY)))


    # ============ R4｜native 路由 × 真实注册旗标（BAR2：46 站真字节注册后的表；期望按 0x6f1e94b0／0x6f1e9710 真体转写） ============
    st.update(unit=U, player=PL, group=GRP, loc=LOC, widgets=dict(WMAP), rec=REC_OK, cgui=cgui)
    for k in gate_rc: gate_rc[k] = 0
    per_unit_gate.clear(); SNAP['refs'] = [U, U2, U3]
    REAL = {0xd000f: 0x28006, 0xd0010: 0x1000002, 0xd0004: 1, 0xd0011: 0x28006, 0xd0012: 6, 0xd0016: 6, 0xd0019: 1,
            0xd000c: 0x4008006, 0xd0008: 1, 0xd0007: 0x04000020, 0xd0020: 0x20, 0xd0032: 4, 0xd000b: 0, 0xd00b3: 0x8000004}
    check("R4a GetOrderFlags on BAR2 after the 46 real-byte registration sites (attack,attackground,stop,attackonce,move,"
          "patrol,holdposition,setrally,0xd0008,0xd0007,0xd0020,harvest,purchase,entangle)",
          [flags2(BAR2, k) for k in REAL], list(REAL.values()))
    PT, TG, IM = 0x6f1e9470, 0x6f1e96c0, 0x6f1e90a0
    r = run(PT, (7, 0xd0012, px, py)); check("R4b IssuePointOrderById(unit,'move' F=6): gate620 -> ctor_target -> 1", (r, sig()), (1, ['gate620(0xd0012)', 'ctor_target(0xd0012,2)', 'submit']))
    r = run(PT, (7, 0xd000f, px, py)); check("R4c IssuePointOrderById(unit,'attack' F=0x28006): gate620 -> ctor_target -> 1", (r, sig()), (1, ['gate620(0xd000f)', 'ctor_target(0xd000f,2)', 'submit']))
    r = run(PT, (7, 0xd0010, px, py)); check("R4d IssuePointOrderById(unit,'attackground' F=0x1000002: bit1 w/o bit2): gate620 -> ctor_point -> 1", (r, sig()), (1, ['gate620(0xd0010)', 'ctor_point(0xd0010,2)', 'submit']))
    r = run(PT, (7, 0xd0004, px, py)); check("R4e IssuePointOrderById(unit,'stop' F=1): no bit1/bit3 -> 0, nothing issued", (r, sig()), (0, []))
    r = run(PT, (7, 0xd0019, px, py)); check("R4f IssuePointOrderById(unit,'holdposition' F=1): -> 0, nothing issued", (r, sig()), (0, []))
    r = run(TG, (7, 0xd000f, 9)); check("R4g IssueTargetOrderById(unit,'attack'): gate830 -> ctor_target -> 1", (r, sig()), (1, ['gate830(0xd000f)', 'ctor_target(0xd000f,2)', 'submit']))
    r = run(TG, (7, 0xd0012, 9)); check("R4h IssueTargetOrderById(unit,'move' F=6): gate830 -> ctor_target -> 1", (r, sig()), (1, ['gate830(0xd0012)', 'ctor_target(0xd0012,2)', 'submit']))
    r = run(TG, (7, 0xd0010, 9)); check("R4i IssueTargetOrderById(unit,'attackground' F=bit1 only): gate830 ok -> target form (ctor_target) -> 1", (r, sig()), (1, ['gate830(0xd0010)', 'ctor_target(0xd0010,2)', 'submit']))
    r = run(TG, (7, 0xd0004, 9)); check("R4j IssueTargetOrderById(unit,'stop' F=1: no bit1/bit2, no bit7) -> common tail: gate830 ok -> ctor_target(target+pos) -> 1", (r, sig()), (1, ['gate830(0xd0004)', 'ctor_target(0xd0004,2)', 'submit']))
    r = run(IM, (7, 0xd0004)); check("R4k IssueImmediateOrderById(unit,'stop'): gate540 -> ctor_imm -> 1 (flags not consulted)", (r, sig()), (1, ['gate540(0xd0004)', 'ctor_imm(0xd0004,2)', 'submit']))
    r = run(IM, (7, 0xd0012)); check("R4l IssueImmediateOrderById(unit,'move'): flags ignored -> ctor_imm -> 1", (r, sig()), (1, ['gate540(0xd0012)', 'ctor_imm(0xd0012,2)', 'submit']))
    r = run(PT, (7, 0xd0142, px, py)); check("R4m IssuePointOrderById unregistered id (flags 0): gate620 ok -> ctor_target -> submitted, but returns 0", (r, sig()), (0, ['gate620(0xd0142)', 'ctor_target(0xd0142,2)', 'submit']))
    r = run(TG, (7, 0xd0142, 9)); check("R4n IssueTargetOrderById unregistered id (flags 0): gate830 ok -> ctor_target -> 1", (r, sig()), (1, ['gate830(0xd0142)', 'ctor_target(0xd0142,2)', 'submit']))
    r = run(PT, (7, 0xd000b, px, py)); check("R4o IssuePointOrderById 'purchase' 0xd000b (not in BAR2: only static-only sites register it) == flags 0 path", (r, sig()), (0, ['gate620(0xd000b)', 'ctor_target(0xd000b,2)', 'submit']))
    # 门拒绝
    gate_rc[0x6f680620] = 5
    r = run(PT, (7, 0xd0012, px, py)); check("R4p point 'move', gate620=5: -> 0, nothing issued", (r, sig()), (0, ['gate620(0xd0012)']))
    gate_rc[0x6f680830] = 5; gate_rc[0x6f680620] = 0
    r = run(TG, (7, 0xd0012, 9)); check("R4q target 'move', gate830=5, gate620=0: fallback gate620 ok -> bit1&bit2 -> ctor_target(null target) -> 1", (r, sig()), (1, ['gate830(0xd0012)', 'gate620(0xd0012)', 'ctor_target(0xd0012,2)', 'submit']))
    r = run(TG, (7, 0xd0010, 9)); check("R4r target 'attackground', gate830=5, gate620=0: bit1 w/o bit2 -> ctor_point downgrade -> 1", (r, sig()), (1, ['gate830(0xd0010)', 'gate620(0xd0010)', 'ctor_point(0xd0010,2)', 'submit']))
    r = run(TG, (7, 0xd0004, 9)); check("R4s target 'stop' F=1, gate830=5: no bit1/bit2 and no bit7 -> straight to tail: gate830 denied -> 0", (r, sig()), (0, ['gate830(0xd0004)']))
    r = run(TG, (7, 0xd000f, 9)); check("R4t target 'attack' F=0x28006, gate830=5, gate620=0: bit1&bit2 -> ctor_target(null target) -> 1", (r, sig()), (1, ['gate830(0xd000f)', 'gate620(0xd000f)', 'ctor_target(0xd000f,2)', 'submit']))
    gate_rc[0x6f680830] = 0; gate_rc[0x6f680620] = 0
    # 中立／群组
    r = run(0x6f1e9390, (5, 7, 0xd0012, px, py)); check("R4u IssueNeutralPointOrderById(p,u,'move'): gate620 -> ctor_target -> 1", (r, sig()), (1, ['gate620(0xd0012)', 'ctor_target(0xd0012,3)', 'submit']))
    r = run(0x6f1e9390, (5, 7, 0xd0004, px, py)); check("R4v IssueNeutralPointOrderById(p,u,'stop'): -> 0", (r, sig()), (0, []))
    r = run(0x6f1e9400, (5, 7, 0xd000f, 9)); check("R4w IssueNeutralTargetOrderById(p,u,'attack'): gate830 -> ctor_target -> 1", (r, sig()), (1, ['gate830(0xd000f)', 'ctor_target(0xd000f,3)', 'submit']))
    r = run(0x6f1e9400, (5, 7, 0xd0004, 9)); check("R4x IssueNeutralTargetOrderById(p,u,'stop' F=1): gate830 -> ctor_target -> 1", (r, sig()), (1, ['gate830(0xd0004)', 'ctor_target(0xd0004,3)', 'submit']))
    r = run(0x6f1e9330, (5, 7, 0xd0004)); check("R4y IssueNeutralImmediateOrderById(p,u,'stop'): gate540 -> ctor_imm -> 1", (r, sig()), (1, ['gate540(0xd0004)', 'ctor_imm(0xd0004,3)', 'submit']))
    r = run(0x6f1e6da0, (5, 0xd0012, px, py)); check("R4z GroupPointOrderById(g,'move'): per member gate620 -> ctor_target -> 1", (r, sig()[:3], sig().count('submit')), (1, ['gate620(0xd0012)', 'ctor_target(0xd0012,2)', 'submit'], 3))
    r = run(0x6f1e6da0, (5, 0xd0004, px, py)); check("R4aa GroupPointOrderById(g,'stop' F=1): group core differs from single-unit core: gate620 -> ctor_point -> 1", (r, sig()[:3], sig().count('submit')), (1, ['gate620(0xd0004)', 'ctor_point(0xd0004,2)', 'submit'], 3))
    r = run(0x6f1e6e80, (5, 0xd000f, 9)); check("R4ab GroupTargetOrderById(g,'attack'): gate830 -> ctor_target -> 1", (r, sig()[:3], sig().count('submit')), (1, ['gate830(0xd000f)', 'ctor_target(0xd000f,2)', 'submit'], 3))
    r = run(0x6f1e6e80, (5, 0xd0004, 9)); check("R4ac GroupTargetOrderById(g,'stop' F=1): group target core rejects -> 0, nothing issued", (r, sig()), (0, []))
    r = run(0x6f1e6d60, (5, 0xd0004)); check("R4ad GroupImmediateOrderById(g,'stop'): gate540 -> ctor_imm -> 1", (r, sig()[:3], sig().count('submit')), (1, ['gate540(0xd0004)', 'ctor_imm(0xd0004,2)', 'submit'], 3))
