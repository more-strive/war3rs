#!/usr/bin/env python3
"""probe_e0310_spell_emu.py — E-0310 非攻击技能与施法链（Spell/Ability）＋订单下发（Issue*Order）uc_emu32 真字节执行台对拍探针

在 Game.dll 真实 x86-32 机器字节上执行并对拍 Q1–Q4 核心契约与独立模型：
  1) Q1: CAbilityDefData 读取核 (GetMaxLevel 0x6f3f86c0 / GetManaCost 0x6f3f7380 / GetCooldown 0x6f3f6fd0 / GetRange 0x6f3fa330 / GetTargs 0x6f3fa750)；
  2) Q1: GetUnitAbilityLevel(0x6f1e5ef0) / SetUnitAbilityLevel(0x6f1f7140) / IncUnitAbilityLevel(0x6f1e7340, 实证 max+1 原版越界特性) / DecUnitAbilityLevel(0x6f1df1b0) / UnitMakeAbilityPermanent(0x6f1fafa0)；
  3) Q1: Player_SetAbilAvail(0x6f229900) 与 Player_IsAbilAvail(0x6f2097e0) 玩家禁用门闭环；
  4) Q1/Q2: CAbilitySpell_StartCooldown(0x6f418d20) / Abil_ResetCooldown(0x6f3da2a0, 0.01f 阈与 0xd01be 重排) / Spell_OnCooldownDone(0x6f3eedc0)；
  5) Q2: AAsp_vt3dc_PreCheck(0x6f3ded20) 全部 7 路门控返回码 (0xdd/illusion/0xd1/0xd2/0xb9/0xb8/0x54/0x00) 及 skip_mana/skip_silence 跳过分支；
  6) Q2: Spell_PhaseCheck(0x6f3e5490) 四态与 Spell_OnEffectCostCD(0x6f3da3c0) 扣蓝->vt+0x394 效果->vt+0x3a4 启动冷却完整时序及早退分支；
  7) Q3: GetSpellAbilityId(0x6f1e4dd0) 10 枚双事件码 (272..276 玩家 / 289..293 单位) 与非施法事件 null 门 + CAbilitySimpleSpell 目标坐标读取 (0x6f418230 / 0x6f418270)；
  8) Q4: Unit_CanIssueImm(0x6f680540) 三重禁用门 (+0x3c/+0x40/+0x44) 与内置 0xd0004/0xd0005、OrderErrorOk(0x6f1f1930) (0/0xdc)、GetIssuedOrderId(0x6f1e2b60) 6 枚订单事件码与 0xd0142 空订单哨兵。

用法：
  python -I evidence/parsers/probe_e0310_spell_emu.py [--write]
"""

import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from uc_emu32 import Machine, xr
from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL

SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0310-spell-emu.txt")


def f2u(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def u2f(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def fcc(s):
    return struct.unpack(">I", s.encode("ascii"))[0]


def main():
    write_mode = "--write" in sys.argv
    dll_path = os.path.join(ROOT, GAME_DLL_REL)
    m = Machine(dll_path)

    # Map page 0 for SEH fs:[0] if unmapped
    try:
        m.mu.mem_map(0, 0x1000)
    except Exception:
        pass
    m.w32(0, 0xFFFFFFFF)

    checks = []

    def chk(name, got, exp):
        ok = got == exp
        checks.append((name, ok, f"got={got!r} exp={exp!r}"))

    lines = []
    lines.append("# E-0310 非攻击技能与施法链＋订单下发 uc_emu32 真字节对拍摘要")
    lines.append(f"Game.dll sha256: {EXPECTED_GAME_SHA256}")

    # ==================================================================
    # 1. Q1: CAbilityDefData stride-0x68 readers
    # ==================================================================
    DEF = m.alloc(0x80)
    LV_ARR = m.alloc(0x68 * 3)
    m.w32(DEF + 0x2C, 1)  # valid
    m.w32(DEF + 0x3C, 3)  # levels = 3
    m.w32(DEF + 0x50, 3)  # array len = 3
    m.w32(DEF + 0x54, LV_ARR)

    lv_specs = [
        # (targs, cast, dur, herodur, cost, cool, area, rng)
        (0x0011, 0.25, 6.0, 3.0, 75, 10.0, 200.0, 600.0),
        (0x0033, 0.50, 8.0, 4.0, 90, 8.5, 250.0, 700.0),
        (0x0077, 0.75, 10.0, 5.0, 110, 7.0, 300.0, 800.0),
    ]
    for idx, (targs, cast, dur, hdur, cost, cool, area, rng) in enumerate(lv_specs):
        base = LV_ARR + idx * 0x68
        m.w32(base + 0x00, targs)
        m.w32(base + 0x04, f2u(cast))
        m.w32(base + 0x08, f2u(dur))
        m.w32(base + 0x0C, f2u(hdur))
        m.w32(base + 0x10, cost)
        m.w32(base + 0x14, f2u(cool))
        m.w32(base + 0x18, f2u(area))
        m.w32(base + 0x1C, f2u(rng))

    ABIL = m.alloc(0x200)
    OUT_F = m.alloc(0x10)
    m.w32(ABIL + 0x34, fcc("AHbz"))
    m.w32(ABIL + 0x50, 0)
    m.w32(ABIL + 0x54, DEF)

    lines.append("\n## 1. Q1 CAbilityDefData (stride 0x68) 逐级读取真字节对拍")
    maxlv, _ = m.call(0x6F3F86C0, (), ecx=ABIL)
    chk("def_max_level", maxlv, 3)
    for lv_i, (targs, _cast, _dur, _hdur, cost, cool, _area, rng) in enumerate(lv_specs):
        got_targs, _ = m.call(0x6F3FA750, (lv_i,), ecx=ABIL)
        got_cost, _ = m.call(0x6F3F7380, (lv_i,), ecx=ABIL)
        m.w32(OUT_F, 0xDEADBEEF)
        m.call(0x6F3F6FD0, (OUT_F, lv_i), ecx=ABIL)
        got_cool = m.r32(OUT_F)
        m.w32(OUT_F, 0xDEADBEEF)
        m.call(0x6F3FA330, (OUT_F, lv_i), ecx=ABIL)
        got_rng = m.r32(OUT_F)
        chk(f"def_lv{lv_i}_targs", got_targs, targs)
        chk(f"def_lv{lv_i}_cost", got_cost, cost)
        chk(f"def_lv{lv_i}_cool", got_cool, f2u(cool))
        chk(f"def_lv{lv_i}_rng", got_rng, f2u(rng))
        lines.append(f"  lv0={lv_i}: targs=0x{got_targs:x}, cost={got_cost}, cool={u2f(got_cool):.1f}, rng={u2f(got_rng):.1f}")

    # Out-of-bounds level (-1 and 3) -> default 0 / 0.0f
    oob_cost, _ = m.call(0x6F3F7380, (3,), ecx=ABIL)
    neg_cost, _ = m.call(0x6F3F7380, (0xFFFFFFFF,), ecx=ABIL)
    m.w32(OUT_F, 0xDEADBEEF)
    m.call(0x6F3F6FD0, (OUT_F, 3), ecx=ABIL)
    oob_cool = m.r32(OUT_F)
    chk("def_oob_cost", oob_cost, 0)
    chk("def_neg_cost", neg_cost, 0)
    chk("def_oob_cool", oob_cool, 0)

    # Null CAbilityDefData -> GetMaxLevel returns 1
    ABIL_NODEF = m.alloc(0x80)
    m.w32(ABIL_NODEF + 0x54, 0)
    m.add_func_hook(0x6F68EDF0, lambda mach, sp: (0, 0))
    maxlv_def, _ = m.call(0x6F3F86C0, (), ecx=ABIL_NODEF)
    chk("def_null_max_level", maxlv_def, 1)
    lines.append(f"  oob/neg cost=({oob_cost},{neg_cost}), oob_cool={u2f(oob_cool):.1f}, null_def maxLevel={maxlv_def}")

    # ==================================================================
    # 2. Q1: Get/Set/Inc/DecUnitAbilityLevel & UnitMakeAbilityPermanent
    # ==================================================================
    UNIT = m.alloc(0x280)
    AGL = m.alloc(0x40)
    m.w32(AGL + 0x0C, 0x2B61676C)  # '+agl'
    m.w32(AGL + 0x20, 0)           # alive
    m.w32(UNIT + 0x0C, 1)
    m.w32(UNIT + 0x10, 1)

    # Synthetic CAbility vtable with real CAbility_IncLevel (0x6f3fd550) & DecLevel (0x6f3e7f30)
    VT_ABIL_TEST = m.alloc(0x400)
    m.w32(VT_ABIL_TEST + 0x2E4, 0x6F3FD550)
    m.w32(VT_ABIL_TEST + 0x2E8, 0x6F3E7F30)
    m.w32(ABIL + 0x00, VT_ABIL_TEST)
    m.w32(ABIL + 0x30, UNIT)
    m.w32(ABIL + 0x38, 0)  # permanent refcount

    q1_state = {"unit": UNIT, "abil": ABIL}
    # 0x6f1d1550 (__fastcall resolve unit, ret 0)
    m.add_func_hook(0x6F1D1550, lambda mach, sp: (0, q1_state["unit"]))
    # 0x6f037350 (__fastcall resolve agile proxy, ret 0)
    m.add_func_hook(0x6F037350, lambda mach, sp: (0, AGL))
    # 0x6f46f440 (Unit_FindAbility, __thiscall, 5 stack args -> ret 0x14)
    m.add_func_hook(0x6F46F440, lambda mach, sp: (5, q1_state["abil"]))

    lines.append("\n## 2. Q1 Get/Set/Inc/DecUnitAbilityLevel & UnitMakeAbilityPermanent 真字节对拍")
    # GetUnitAbilityLevel: null unit -> 0, null abil -> 0, lv0=0 -> 1, lv0=2 -> 3
    q1_state["unit"] = 0
    r_null_u, _ = m.call(0x6F1E5EF0, (1, fcc("AHbz")))
    q1_state["unit"] = UNIT
    q1_state["abil"] = 0
    r_null_a, _ = m.call(0x6F1E5EF0, (1, fcc("AHbz")))
    q1_state["abil"] = ABIL
    m.w32(ABIL + 0x50, 0)
    r_lv1, _ = m.call(0x6F1E5EF0, (1, fcc("AHbz")))
    m.w32(ABIL + 0x50, 2)
    r_lv3, _ = m.call(0x6F1E5EF0, (1, fcc("AHbz")))
    chk("get_lv_null_unit", r_null_u, 0)
    chk("get_lv_null_abil", r_null_a, 0)
    chk("get_lv_0based_0", r_lv1, 1)
    chk("get_lv_0based_2", r_lv3, 3)

    # SetUnitAbilityLevel: clamp [1, max=3], refresh [+0x4c] targs
    m.w32(ABIL + 0x50, 0)
    s_high, _ = m.call(0x6F1F7140, (1, fcc("AHbz"), 9))
    targs_after_3 = m.r32(ABIL + 0x4C)
    s_low, _ = m.call(0x6F1F7140, (1, fcc("AHbz"), 0))
    targs_after_1 = m.r32(ABIL + 0x4C)
    s_mid, _ = m.call(0x6F1F7140, (1, fcc("AHbz"), 2))
    targs_after_2 = m.r32(ABIL + 0x4C)
    chk("set_lv_clamp_high", s_high, 3)
    chk("set_lv_targs_3", targs_after_3, 0x0077)
    chk("set_lv_clamp_low", s_low, 1)
    chk("set_lv_targs_1", targs_after_1, 0x0011)
    chk("set_lv_mid", s_mid, 2)
    chk("set_lv_targs_2", targs_after_2, 0x0033)

    # IncUnitAbilityLevel: verify authentic WC3 max+1 quirk (0-based < max_1based)
    m.w32(ABIL + 0x50, 1)  # 1-based lv=2
    inc1, _ = m.call(0x6F1E7340, (1, fcc("AHbz")))  # 1 < 3 -> 0-based 2 (ret 3)
    inc2, _ = m.call(0x6F1E7340, (1, fcc("AHbz")))  # 2 < 3 -> 0-based 3 (ret 4 = max+1!)
    inc3, _ = m.call(0x6F1E7340, (1, fcc("AHbz")))  # 3 >= 3 -> stay 0-based 3 (ret 4)
    chk("inc_lv_2_to_3", inc1, 3)
    chk("inc_lv_3_to_4_quirk", inc2, 4)
    chk("inc_lv_4_cap", inc3, 4)

    # DecUnitAbilityLevel: stops at 0-based 0 (ret 1)
    m.w32(ABIL + 0x50, 1)
    dec1, _ = m.call(0x6F1DF1B0, (1, fcc("AHbz")))  # 1 -> 0 (ret 1)
    dec2, _ = m.call(0x6F1DF1B0, (1, fcc("AHbz")))  # 0 <= 0 -> stay 0 (ret 1)
    chk("dec_lv_2_to_1", dec1, 1)
    chk("dec_lv_1_floor", dec2, 1)

    # UnitMakeAbilityPermanent: refcount [+0x38] += 1 / -= 1
    m.w32(ABIL + 0x38, 0)
    p1, _ = m.call(0x6F1FAFA0, (1, 1, fcc("AHbz")))
    rc1 = m.r32(ABIL + 0x38)
    p2, _ = m.call(0x6F1FAFA0, (1, 1, fcc("AHbz")))
    rc2 = m.r32(ABIL + 0x38)
    p3, _ = m.call(0x6F1FAFA0, (1, 0, fcc("AHbz")))
    rc3 = m.r32(ABIL + 0x38)
    chk("perm_inc1", (p1, rc1), (1, 1))
    chk("perm_inc2", (p2, rc2), (1, 2))
    chk("perm_dec1", (p3, rc3), (1, 1))
    lines.append(
        f"  Get=(nullU:{r_null_u},nullA:{r_null_a},lv0:{r_lv1},lv2:{r_lv3}), "
        f"Set=(9->{s_high},0->{s_low},2->{s_mid}), Inc=(2->{inc1}->{inc2}->{inc3}[max+1]), "
        f"Dec=(2->{dec1}->{dec2}), Perm=[+0x38]:0->{rc1}->{rc2}->{rc3}"
    )

    # ==================================================================
    # 3. Q1: Player_SetAbilAvail (0x6f229900) & Player_IsAbilAvail (0x6f2097e0)
    # ==================================================================
    AVAIL_ENTRY = m.alloc(0x40)
    m.w32(AVAIL_ENTRY + 0x18, 0)
    avail_state = {"present": False}

    # Hook 0x6f211700 (__thiscall(abilId, createIfMissing) -> ret 8)
    def hook_avail_get(mach, sp):
        create = mach.r32(sp + 4)
        if not avail_state["present"] and create == 0:
            return (2, 0)
        avail_state["present"] = True
        return (2, AVAIL_ENTRY)

    m.add_func_hook(0x6F211700, hook_avail_get)
    lines.append("\n## 3. Q1 Player_SetAbilAvail (0x6f229900) / Player_IsAbilAvail (0x6f2097e0)")
    av0, _ = m.call(0x6F2097E0, (fcc("AHbz"),), ecx=0x10000)
    m.call(0x6F229900, (fcc("AHbz"), 0), ecx=0x10000)
    av1, _ = m.call(0x6F2097E0, (fcc("AHbz"),), ecx=0x10000)
    m.call(0x6F229900, (fcc("AHbz"), 1), ecx=0x10000)
    av2, _ = m.call(0x6F2097E0, (fcc("AHbz"),), ecx=0x10000)
    chk("player_avail_default", av0, 1)
    chk("player_avail_disable", av1, 0)
    chk("player_avail_enable", av2, 1)
    lines.append(f"  default={av0} -> SetAvail(0)={av1} -> SetAvail(1)={av2}")

    # ==================================================================
    # 4. Q1/Q2: StartCooldown (0x6f418d20), ResetCooldown (0x6f3da2a0), OnCooldownDone (0x6f3eedc0)
    # ==================================================================
    cd_log = {"canceled": 0, "started": [], "rem_f32": 0.0}
    CD_TIMER_VT = m.alloc(0x40)
    CD_CELL_VT = m.alloc(0x40)

    # Stub timer->vt[0x18](&out_rem) -> ret 4
    TRAMP_TIMER_REM = m.alloc(0x20)
    m.w(TRAMP_TIMER_REM, b"\xC2\x04\x00")
    m.w32(CD_TIMER_VT + 0x18, TRAMP_TIMER_REM)

    def hook_timer_rem(mach, sp):
        out_p = mach.r32(sp)
        mach.w32(out_p, f2u(cd_log["rem_f32"]))
        return (1, out_p)

    m.add_func_hook(TRAMP_TIMER_REM, hook_timer_rem)

    TRAMP_CELL_SET = m.alloc(0x20)
    m.w(TRAMP_CELL_SET, b"\xC2\x08\x00")
    m.w32(CD_CELL_VT + 0x00, TRAMP_CELL_SET)
    m.add_func_hook(TRAMP_CELL_SET, lambda mach, sp: (2, 0))

    # Hook timer cancel 0x6f0434f0 (__thiscall, 0 stack args -> ret 0)
    def hook_timer_cancel(mach, sp):
        cd_log["canceled"] += 1
        return (0, 0)

    # Hook timer start 0x6f043700 (__thiscall(&dur, evId, target, 0, 0) -> ret 0x14)
    def hook_timer_start(mach, sp):
        dur_p = mach.r32(sp)
        ev_id = mach.r32(sp + 4)
        dur_u = mach.r32(dur_p)
        cd_log["started"].append((ev_id, dur_u))
        return (5, 0)

    m.add_func_hook(0x6F0434F0, hook_timer_cancel)
    m.add_func_hook(0x6F043700, hook_timer_start)
    m.add_func_hook(0x6F3E4860, lambda mach, sp: (0, 0))  # UI notify

    SPELL = m.alloc(0x200)
    m.w32(SPELL + 0x20, 0)
    m.w32(SPELL + 0x30, UNIT)
    m.w32(SPELL + 0x50, 0)
    m.w32(SPELL + 0x54, DEF)
    m.w32(SPELL + 0xB0, CD_CELL_VT)
    m.w32(SPELL + 0xD0, CD_TIMER_VT)

    lines.append("\n## 4. Q1/Q2 冷却启动/重置 (0.01f)/到期真字节对拍")
    CD_ARG = m.alloc(8)
    m.w32(CD_ARG, f2u(12.0))
    m.call(0x6F418D20, (CD_ARG,), ecx=SPELL)
    chk("cd_start_bit9", (m.r32(SPELL + 0x20) >> 9) & 1, 1)
    chk("cd_start_timer", cd_log["started"][-1], (0xD01BE, f2u(12.0)))

    # ResetCooldown when rem <= 0.01f -> skip
    cd_log["canceled"] = 0
    cd_log["started"].clear()
    cd_log["rem_f32"] = 0.005
    m.call(0x6F3DA2A0, (), ecx=SPELL)
    chk("cd_reset_skip_small", (cd_log["canceled"], len(cd_log["started"])), (0, 0))

    # ResetCooldown when rem = 5.0f > 0.01f -> cancel + reschedule 0.01f (0x3c23d70a) ev=0xd01be
    cd_log["rem_f32"] = 5.0
    m.call(0x6F3DA2A0, (), ecx=SPELL)
    chk("cd_reset_resched", (cd_log["canceled"], cd_log["started"]), (1, [(0xD01BE, 0x3C23D70A)]))

    # OnCooldownDone clears bit9 (0x200)
    m.call(0x6F3EEDC0, (), ecx=SPELL)
    chk("cd_done_clears_bit9", (m.r32(SPELL + 0x20) >> 9) & 1, 0)
    lines.append(
        f"  StartCooldown(12.0)->bit9=1,ev=0xd01be; Reset(0.005)->skip; "
        f"Reset(5.0)->cancel+resched(0.01f/0x3c23d70a,ev=0xd01be); Done->bit9=0"
    )

    # ==================================================================
    # 5. Q2: AAsp_vt3dc_PreCheck (0x6f3ded20) — all 7 error paths
    # ==================================================================
    VT_SPELL_TEST = m.alloc(0x440)
    pre_state = {"has_mana": 1, "can_use": 1, "is_item": 0, "item_has_chg": 1}

    def make_vt_stub(ret_n, fn):
        addr = m.alloc(0x10)
        if ret_n == 0:
            m.w(addr, b"\xC3")
        else:
            m.w(addr, struct.pack("<BH", 0xC2, ret_n * 4))
        m.add_func_hook(addr, fn)
        return addr

    m.w32(VT_SPELL_TEST + 0x268, make_vt_stub(1, lambda mach, sp: (1, pre_state["can_use"])))
    m.w32(VT_SPELL_TEST + 0x314, make_vt_stub(0, lambda mach, sp: (0, pre_state["is_item"])))
    m.w32(VT_SPELL_TEST + 0x370, make_vt_stub(1, lambda mach, sp: (1, pre_state["has_mana"])))
    m.add_func_hook(0x6F400490, lambda mach, sp: (0, 1))
    m.add_func_hook(0x6F3FC050, lambda mach, sp: (0, pre_state["item_has_chg"]))
    m.w32(SPELL + 0x00, VT_SPELL_TEST)

    lines.append("\n## 5. Q2 AAsp_vt3dc_PreCheck (0x6f3ded20) 全 7 级门控真字节对拍")
    pre_cases = [
        ("disable_3c",       dict(c3c=1, u5c=0,          mana=1, fl=0,     c44=0, use=1, item=0, chg=1, sm=0, ss=0), 0xDD),
        ("illusion_u5c",     dict(c3c=0, u5c=0x40000000, mana=1, fl=0,     c44=0, use=1, item=0, chg=1, sm=0, ss=0), 0xDD),
        ("no_mana",          dict(c3c=0, u5c=0,          mana=0, fl=0,     c44=0, use=1, item=0, chg=1, sm=0, ss=0), 0xD1),
        ("no_mana_skipped",  dict(c3c=0, u5c=0,          mana=0, fl=0,     c44=0, use=1, item=0, chg=1, sm=1, ss=0), 0x00),
        ("on_cooldown",      dict(c3c=0, u5c=0,          mana=1, fl=0x200, c44=0, use=1, item=0, chg=1, sm=0, ss=0), 0xD2),
        ("cd_bit31_bypass",  dict(c3c=0, u5c=0,          mana=1, fl=0x80000200, c44=0, use=1, item=0, chg=1, sm=0, ss=0), 0x00),
        ("silenced_44",      dict(c3c=0, u5c=0,          mana=1, fl=0,     c44=1, use=1, item=0, chg=1, sm=0, ss=0), 0xB9),
        ("silence_skipped",  dict(c3c=0, u5c=0,          mana=1, fl=0,     c44=1, use=1, item=0, chg=1, sm=0, ss=1), 0x00),
        ("player_disabled",  dict(c3c=0, u5c=0,          mana=1, fl=0,     c44=0, use=0, item=0, chg=1, sm=0, ss=0), 0xB8),
        ("item_no_charge",   dict(c3c=0, u5c=0,          mana=1, fl=0,     c44=0, use=1, item=1, chg=0, sm=0, ss=0), 0x54),
        ("all_pass",         dict(c3c=0, u5c=0,          mana=1, fl=0,     c44=0, use=1, item=0, chg=1, sm=0, ss=0), 0x00),
    ]
    for cname, cfg, exp in pre_cases:
        m.w32(SPELL + 0x3C, cfg["c3c"])
        m.w32(UNIT + 0x5C, cfg["u5c"])
        m.w32(SPELL + 0x20, cfg["fl"])
        m.w32(SPELL + 0x44, cfg["c44"])
        pre_state["has_mana"] = cfg["mana"]
        pre_state["can_use"] = cfg["use"]
        pre_state["is_item"] = cfg["item"]
        pre_state["item_has_chg"] = cfg["chg"]
        got, _ = m.call(0x6F3DED20, (cfg["ss"], cfg["sm"]), ecx=SPELL)
        chk(f"precheck_{cname}", got, exp)
        lines.append(f"  {cname:18s} -> 0x{got:02x} (exp 0x{exp:02x})")

    # ==================================================================
    # 6. Q2: Spell_PhaseCheck (0x6f3e5490) & Spell_OnEffectCostCD (0x6f3da3c0)
    # ==================================================================
    lines.append("\n## 6. Q2 Spell_PhaseCheck (0x6f3e5490) 与 Spell_OnEffectCostCD (0x6f3da3c0)")
    for hm, cd_bit, exp in [(0, 0, 0), (0, 0x200, 0), (1, 0x200, 0), (1, 0, 1)]:
        pre_state["has_mana"] = hm
        m.w32(SPELL + 0x20, cd_bit)
        got, _ = m.call(0x6F3E5490, (1,), ecx=SPELL)
        chk(f"phasechk_m{hm}_cd{int(cd_bit!=0)}", got, exp)
    lines.append("  Spell_PhaseCheck(hasMana,onCD): (0,0)->0, (0,1)->0, (1,1)->0, (1,0)->1")

    # Setup Spell_OnEffectCostCD hooks
    eff_log = []
    eff_state = {"mana_cost": 75, "on_effect_ret": 1, "cd_val": 10.0}
    m.w32(VT_SPELL_TEST + 0x3D4, make_vt_stub(0, lambda mach, sp: (0, eff_state["mana_cost"])))
    m.w32(VT_SPELL_TEST + 0x394, make_vt_stub(0, lambda mach, sp: (eff_log.append("effect"), (0, eff_state["on_effect_ret"]))[1]))
    m.w32(VT_SPELL_TEST + 0x2EC, make_vt_stub(2, lambda mach, sp: (mach.w32(mach.r32(sp), f2u(eff_state["cd_val"])), (2, mach.r32(sp)))[1]))
    m.w32(VT_SPELL_TEST + 0x3C0, make_vt_stub(0, lambda mach, sp: (0, 0)))
    m.w32(VT_SPELL_TEST + 0x3A4, make_vt_stub(1, lambda mach, sp: (eff_log.append(f"start_cd:{u2f(mach.r32(mach.r32(sp))):.1f}"), (1, 0))[1]))

    def hook_spend_mana(mach, sp):
        cost_p = mach.r32(sp + 4)
        eff_log.append(f"spend_mana:{u2f(mach.r32(cost_p)):.1f}")
        return (3, 0)

    m.add_func_hook(0x6F67C940, hook_spend_mana)
    m.add_func_hook(0x6F3DE070, lambda mach, sp: (0, 0))
    m.add_func_hook(0x6F40A0A0, lambda mach, sp: (1, 0))
    m.add_func_hook(0x6F3FB010, lambda mach, sp: (0, 0))
    m.add_func_hook(0x6F67C930, lambda mach, sp: (1, 0))

    # Case A: normal spell (mana=75, effect=1, cd=10.0)
    eff_log.clear()
    m.w32(SPELL + 0x20, 0)
    pre_state["is_item"] = 0
    eff_state.update(mana_cost=75, on_effect_ret=1, cd_val=10.0)
    m.call(0x6F3DA3C0, (), ecx=SPELL)
    chk("eff_normal_seq", eff_log[:], ["spend_mana:75.0", "effect", "start_cd:10.0"])

    # Case B: on_effect_ret=0 -> early return (no cooldown)
    eff_log.clear()
    eff_state.update(mana_cost=50, on_effect_ret=0, cd_val=10.0)
    m.call(0x6F3DA3C0, (), ecx=SPELL)
    chk("eff_abort_no_cd", eff_log[:], ["spend_mana:50.0", "effect"])

    # Case C: mana=0, cd=0 -> skip spend_mana & start_cd
    eff_log.clear()
    eff_state.update(mana_cost=0, on_effect_ret=1, cd_val=0.0)
    m.call(0x6F3DA3C0, (), ecx=SPELL)
    chk("eff_zero_cost_cd", eff_log[:], ["effect"])
    lines.append(f"  OnEffectCostCD: normal=['spend_mana:75.0','effect','start_cd:10.0'], abort=['spend_mana:50.0','effect'], zero=['effect']")

    # ==================================================================
    # 7. Q3: GetSpellAbilityId (0x6f1e4dd0) 10 event codes & SimpleSpell target X/Y
    # ==================================================================
    EV_PLAYER_SPELL = m.alloc(0x80)
    EV_UNIT_SPELL = m.alloc(0x80)
    ABIL_P = m.alloc(0x60)
    ABIL_U = m.alloc(0x60)
    m.w32(ABIL_P + 0x34, fcc("AHbz"))
    m.w32(ABIL_U + 0x34, fcc("AHhb"))

    # Use handle-resolution hook 0x6f044150 (__thiscall on CAgentPtr)
    # Distinguish by pointer address of CAgentPtr!
    m.w32(EV_PLAYER_SPELL + 0x44, 1)
    m.w32(EV_PLAYER_SPELL + 0x48, 1)
    m.w32(EV_UNIT_SPELL + 0x2C, 1)
    m.w32(EV_UNIT_SPELL + 0x30, 1)

    EV_UNIT_P_INNER = m.alloc(0x80)
    m.w32(EV_UNIT_P_INNER + 0x2C, 1)
    m.w32(EV_UNIT_P_INNER + 0x30, 1)

    # Also prepare Q4 order event objects & unit ability list for 0x6f044150
    EV_PLAYER_ORD = m.alloc(0x80)
    EV_UNIT_ORD = m.alloc(0x80)
    ORD_P = m.alloc(0x60)
    ORD_U = m.alloc(0x60)
    m.w32(ORD_P + 0x24, 0xD0079)  # blizzard
    m.w32(ORD_U + 0x24, 0xD007C)  # holybolt
    m.w32(EV_PLAYER_ORD + 0x44, 1)
    m.w32(EV_PLAYER_ORD + 0x48, 1)
    EV_UNIT_ORD_P_INNER = m.alloc(0x80)
    m.w32(EV_UNIT_ORD_P_INNER + 0x38, 1)
    m.w32(EV_UNIT_ORD_P_INNER + 0x3C, 1)
    m.w32(EV_UNIT_ORD + 0x38, 1)
    m.w32(EV_UNIT_ORD + 0x3C, 1)

    q34_state = {"ev_id": 0, "ord_null": False, "unit_abil_head": 0}
    UNIT_ORD = m.alloc(0x280)

    def hook_resolve_cagentptr(mach, sp):
        ptr = mach.mu.reg_read(xr.UC_X86_REG_ECX)
        if ptr == EV_PLAYER_SPELL + 0x44:
            return (0, EV_UNIT_P_INNER)
        if ptr == EV_UNIT_P_INNER + 0x2C:
            return (0, ABIL_P)
        if ptr == EV_UNIT_SPELL + 0x2C:
            return (0, ABIL_U)
        if ptr == EV_PLAYER_ORD + 0x44:
            return (0, EV_UNIT_ORD_P_INNER)
        if ptr == EV_UNIT_ORD_P_INNER + 0x38:
            return (0, 0 if q34_state["ord_null"] else ORD_P)
        if ptr == EV_UNIT_ORD + 0x38:
            return (0, 0 if q34_state["ord_null"] else ORD_U)
        if ptr == UNIT_ORD + 0x1DC:
            return (0, q34_state["unit_abil_head"])
        return (0, 0)

    m.add_func_hook(0x6F044150, hook_resolve_cagentptr)
    m.add_func_hook(0x6F1E5D90, lambda mach, sp: (0, q34_state["ev_id"]))
    m.add_func_hook(0x6F1E4310, lambda mach, sp: (0, EV_PLAYER_SPELL))
    m.add_func_hook(0x6F1E4F30, lambda mach, sp: (0, EV_UNIT_SPELL))
    m.add_func_hook(0x6F1E42D0, lambda mach, sp: (0, EV_PLAYER_ORD))
    m.add_func_hook(0x6F1E34F0, lambda mach, sp: (0, EV_UNIT_ORD))

    lines.append("\n## 7. Q3 GetSpellAbilityId (0x6f1e4dd0) 10 事件码与 SimpleSpell 目标坐标真字节对拍")
    for ev in (271, 272, 273, 274, 275, 276, 277, 288, 289, 290, 291, 292, 293, 294):
        q34_state["ev_id"] = ev
        got, _ = m.call(0x6F1E4DD0, ())
        exp = fcc("AHbz") if 272 <= ev <= 276 else (fcc("AHhb") if 289 <= ev <= 293 else 0)
        chk(f"get_spell_id_ev{ev}", got, exp)
    lines.append("  ev 272..276 -> 'AHbz', ev 289..293 -> 'AHhb', ev {271,277,288,294} -> 0 (14/14)")

    # SimpleSpell_GetTgtX (0x6f418230) & GetTgtY (0x6f418270)
    SSPELL = m.alloc(0x140)
    m.w32(SSPELL + 0xF8, f2u(-512.25))
    m.w32(SSPELL + 0x100, f2u(1024.75))
    m.call(0x6F418230, (OUT_F,), ecx=SSPELL)
    got_tx = m.r32(OUT_F)
    m.call(0x6F418270, (OUT_F,), ecx=SSPELL)
    got_ty = m.r32(OUT_F)
    chk("simplespell_tgt_x", got_tx, f2u(-512.25))
    chk("simplespell_tgt_y", got_ty, f2u(1024.75))
    lines.append(f"  SimpleSpell TargetX={u2f(got_tx):.2f} ([+0xf8]), TargetY={u2f(got_ty):.2f} ([+0x100])")

    # ==================================================================
    # 8. Q4: Unit_CanIssueImm (0x6f680540), OrderErrorOk (0x6f1f1930), GetIssuedOrderId (0x6f1e2b60)
    # ==================================================================
    lines.append("\n## 8. Q4 Unit_CanIssueImm (0x6f680540) / OrderErrorOk / GetIssuedOrderId 真字节对拍")
    for err_in, exp_ok in [(0, 1), (0xDC, 1), (0xDD, 0), (0xB9, 0), (0xD1, 0), (0xD2, 0)]:
        got, _ = m.call(0x6F1F1930, (), ecx=err_in)
        chk(f"order_err_ok_{err_in:#x}", got, exp_ok)

    # Unit_CanIssueImm (0x6f680540, __thiscall(orderId, playerIdx, itemSource) -> ret 0xc)
    ABIL_ORD = m.alloc(0x100)
    VT_ORD_ABIL = m.alloc(0x300)
    ord_abil_state = {"vt_a0": 0, "vt_264_ret": 0}
    m.w32(VT_ORD_ABIL + 0xA0, make_vt_stub(0, lambda mach, sp: (0, ord_abil_state["vt_a0"])))
    m.w32(VT_ORD_ABIL + 0x264, make_vt_stub(3, lambda mach, sp: (3, ord_abil_state["vt_264_ret"])))
    m.w32(ABIL_ORD + 0x00, VT_ORD_ABIL)
    m.w32(ABIL_ORD + 0x24, 0xFFFFFFFF)
    m.w32(ABIL_ORD + 0x28, 0xFFFFFFFF)

    m.w32(UNIT_ORD + 0x1DC, 1)
    m.w32(UNIT_ORD + 0x1E0, 1)
    q34_state["unit_abil_head"] = ABIL_ORD

    # Built-in 0xd0005 -> always 0; 0xd0004 (stop) -> 0 if alive else 0xdd if bit8(0x100)
    m.w32(UNIT_ORD + 0x5C, 0)
    c_d0005, _ = m.call(0x6F680540, (0xD0005, 0, 0), ecx=UNIT_ORD)
    c_d0004_ok, _ = m.call(0x6F680540, (0xD0004, 0, 0), ecx=UNIT_ORD)
    m.w32(UNIT_ORD + 0x5C, 0x100)
    c_d0004_dead, _ = m.call(0x6F680540, (0xD0004, 0, 0), ecx=UNIT_ORD)
    m.w32(UNIT_ORD + 0x5C, 0)
    chk("can_imm_d0005", c_d0005, 0)
    chk("can_imm_d0004_alive", c_d0004_ok, 0)
    chk("can_imm_d0004_dead", c_d0004_dead, 0xDD)

    # Ability triple disable count gate (+0x40 -> 0xdd, +0x3c -> 0xb9, +0x44 -> 0xb9, all 0 -> 0)
    for cname, c3c, c40, c44, exp in [
        ("hidden_40", 0, 1, 0, 0xDD),
        ("disable_3c", 1, 0, 0, 0xB9),
        ("silence_44", 0, 0, 1, 0xB9),
        ("ready", 0, 0, 0, 0x00),
    ]:
        m.w32(ABIL_ORD + 0x3C, c3c)
        m.w32(ABIL_ORD + 0x40, c40)
        m.w32(ABIL_ORD + 0x44, c44)
        got, _ = m.call(0x6F680540, (0xD0079, 0, 0), ecx=UNIT_ORD)
        chk(f"can_imm_{cname}", got, exp)

    # GetIssuedOrderId (0x6f1e2b60): 38..40 -> 0xd0079, 75..77 -> 0xd007c, others -> 0, null order -> 0xd0142
    q34_state["ord_null"] = False
    for ev in (37, 38, 39, 40, 41, 74, 75, 76, 77, 78):
        q34_state["ev_id"] = ev
        got, _ = m.call(0x6F1E2B60, ())
        exp = 0xD0079 if 38 <= ev <= 40 else (0xD007C if 75 <= ev <= 77 else 0)
        chk(f"get_order_id_ev{ev}", got, exp)
    q34_state["ord_null"] = True
    q34_state["ev_id"] = 75
    got_ord_null, _ = m.call(0x6F1E2B60, ())
    chk("get_order_id_null_sentinel", got_ord_null, 0xD0142)
    lines.append(
        f"  OrderErrorOk(0/0xdc=1,else=0); CanIssueImm(0xd0005=0,0xd0004=0/0xdd, +40=0xdd,+3c=0xb9,+44=0xb9,ok=0); "
        f"GetIssuedOrderId(38..40->0xd0079,75..77->0xd007c,else->0,null->0xd0142)"
    )

    # ==================================================================
    # Summary & self-check gate
    # ==================================================================
    passed = sum(1 for _, ok, _ in checks if ok)
    failed = [c for c in checks if not c[1]]
    lines.append(f"\n## 自检结果: {passed}/{len(checks)} PASS")
    for nm, ok, det in failed:
        lines.append(f"  FAIL {nm}: {det}")

    text = "\n".join(lines) + "\n"
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print(f"probe_e0310_spell_emu: {passed}/{len(checks)} PASS, sha256={sha}")
    if failed:
        for nm, _, det in failed:
            print(f"  FAIL: {nm} ({det})")
        sys.exit(1)

    if write_mode:
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(f"WROTE {SUMMARY_OUT}")


if __name__ == "__main__":
    main()
