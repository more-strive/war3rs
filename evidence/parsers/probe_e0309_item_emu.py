#!/usr/bin/env python3
"""probe_e0309_item_emu.py — E-0309 物品与库存系统（Item & Inventory）uc_emu32 真字节执行台对拍探针

覆盖 Q1/Q2/Q4/Q5 核心函数在 Game.dll 真实 x86-32 字节上的执行与独立模型逐位对拍：
  1) Q1: CItemClass 串→枚举 (0x6f63a8e0, 9 组输入含原版拼写 'miscellanous' 与未知串→7)；
  2) Q1: SetItemCharges (0x6f1f5b50, 负/零/正三态夹紧与 CItem+0x20 bit12=0x1000 哨兵位)；
  3) Q2: Unit_HasInventory (0x6f6518d0, 正常/死亡/幻象/无槽/vt+0x268=0 五态)；
  4) Q2: AInv_GetSize (0x6f53b1e0, min(level_slots, [ainv+0x6c]) 四组边界)；
  5) Q2: Unit_CanAddItem (0x6f651470, 全部 6 路返回码 0/0x12/0x98/0xd4/0xd6/0x11)；
  6) Q4: CAbilityAttributeBonus::vt+0x2d4 (0x6f53d100) 与 CAbilityAttributeModSkill::vt+0x2d4 (0x6f53d510)
         写入 buf1+0x50(STR)/+0x54(AGI)/+0x58(INT)，以及 Defense/MoveSpeed/AttackSpeedBonus 三族写入槽；
  7) Q5: ItemPool_Add (0x6f2098a0, 新增两项 + 同 itemId 覆写权重)。

用法：
  python -I evidence/parsers/probe_e0309_item_emu.py [--write]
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

SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0309-item-emu.txt")


def f2u(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def fcc(s):
    return struct.unpack(">I", s.encode("ascii"))[0]


def read_cstr(m, va):
    if va == 0:
        return ""
    b = bytearray()
    for i in range(64):
        c = m.r(va + i, 1)[0]
        if c == 0:
            break
        b.append(c)
    return b.decode("ascii", "replace")


def main():
    write_mode = "--write" in sys.argv
    dll_path = os.path.join(ROOT, GAME_DLL_REL)
    m = Machine(dll_path)

    checks = []

    def chk(name, got, exp):
        ok = got == exp
        checks.append((name, ok, f"got={got!r} exp={exp!r}"))

    lines = []
    lines.append("# E-0309 物品与库存系统（Item & Inventory）uc_emu32 真字节对拍摘要")
    lines.append(f"Game.dll sha256: {EXPECTED_GAME_SHA256}")

    # ------------------------------------------------------------------
    # 1. Q1: CItemClass string -> enum (0x6f63a8e0, __fastcall(ecx=str))
    # Hook Storm SStrCmpI (0x6f120682, __stdcall(s1, s2, maxlen) -> ret 0xc)
    # ------------------------------------------------------------------
    def hook_sstrcmpi(mach, sp):
        s1 = read_cstr(mach, mach.r32(sp)).lower()
        s2 = read_cstr(mach, mach.r32(sp + 4)).lower()
        r = 0 if s1 == s2 else (-1 if s1 < s2 else 1)
        return (3, r & 0xFFFFFFFF)

    m.add_func_hook(0x6F120682, hook_sstrcmpi)

    lines.append("\n## 1. Q1 CItemClass 串→枚举 (0x6f63a8e0)")
    class_cases = [
        ("Permanent", 0),
        ("charged", 1),
        ("PowerUp", 2),
        ("Artifact", 3),
        ("Purchasable", 4),
        ("Campaign", 5),
        ("Miscellanous", 6),
        ("UnknownClass", 7),
        (None, 7),
    ]
    for s, exp in class_cases:
        if s is None:
            ptr = 0
        else:
            ptr = m.alloc(0x40)
            m.w(ptr, s.encode("ascii") + b"\x00")
        ret, _ = m.call(0x6F63A8E0, (), ecx=ptr)
        chk(f"item_class_{s}", ret, exp)
        lines.append(f"  {s!r:16s} -> {ret} (exp {exp})")

    # ------------------------------------------------------------------
    # 2. Q1: SetItemCharges (0x6f1f5b50, __cdecl(hitem, charges))
    # ------------------------------------------------------------------
    ITEM = m.alloc(0x100)
    m.add_func_hook(0x6F1CFC50, lambda mach, sp: (0, ITEM))
    m.add_func_hook(0x6F3599F0, lambda mach, sp: (0, 0))

    lines.append("\n## 2. Q1 SetItemCharges (0x6f1f5b50) 夹紧与 0x1000 哨兵位")
    for chg_in, exp_chg, exp_bit12 in [(-5, 0, 1), (0, 0, 1), (7, 7, 0)]:
        m.w32(ITEM + 0x20, 0x200)
        m.w32(ITEM + 0x84, 99)
        m.call(0x6F1F5B50, (1, chg_in & 0xFFFFFFFF))
        got_chg = m.r32(ITEM + 0x84)
        got_bit12 = (m.r32(ITEM + 0x20) >> 12) & 1
        chk(f"set_charges_{chg_in}_val", got_chg, exp_chg)
        chk(f"set_charges_{chg_in}_bit12", got_bit12, exp_bit12)
        lines.append(f"  in={chg_in:3d} -> charges={got_chg}, bit12(0x1000)={got_bit12}")

    # ------------------------------------------------------------------
    # 3. Q2: Unit_HasInventory (0x6f6518d0, __thiscall(unit))
    # ------------------------------------------------------------------
    UNIT = m.alloc(0x300)
    AINV = m.alloc(0x200)
    AINV_VT = m.alloc(0x400)
    STUB_VT268 = m.alloc(0x10)
    m.w(STUB_VT268, b"\xc2\x04\x00")
    vt268_ret = [1]
    m.add_func_hook(STUB_VT268, lambda mach, sp: (1, vt268_ret[0]))
    m.w32(AINV_VT + 0x268, STUB_VT268)
    m.w32(AINV, AINV_VT)

    lines.append("\n## 3. Q2 Unit_HasInventory (0x6f6518d0) 五态对拍")
    for label, flags, inv_ptr, v268, exp in [
        ("alive_with_inv", 0x00000000, AINV, 1, 1),
        ("dead_non_illusion", 0x80000000, AINV, 1, 0),
        ("dead_illusion", 0xC0000000, AINV, 1, 1),
        ("no_inv_ptr", 0x00000000, 0, 1, 0),
        ("vt268_disabled", 0x00000000, AINV, 0, 0),
    ]:
        vt268_ret[0] = v268
        m.w32(UNIT + 0x5C, flags)
        m.w32(UNIT + 0x1F8, inv_ptr)
        ret, _ = m.call(0x6F6518D0, (), ecx=UNIT)
        chk(f"has_inv_{label}", ret, exp)
        lines.append(f"  {label:20s} -> {ret} (exp {exp})")

    # ------------------------------------------------------------------
    # 4. Q2: AInv_GetSize (0x6f53b1e0, __thiscall(ainv))
    # ------------------------------------------------------------------
    level_slots = [6]

    def hook_get_slots_f32(mach, sp):
        out_ptr = mach.r32(sp)
        mach.w32(out_ptr, f2u(level_slots[0]))
        return (2, out_ptr)

    m.add_func_hook(0x6F3F7410, hook_get_slots_f32)
    m.add_func_hook(
        0x6F052F30,
        lambda mach, sp: (0, int(struct.unpack("<f", struct.pack("<I", mach.r32(mach.mu.reg_read(xr.UC_X86_REG_ECX))))[0])),
    )

    lines.append("\n## 4. Q2 AInv_GetSize (0x6f53b1e0) 容量钳制")
    for lv_s, cap, exp in [(6, 6, 6), (2, 6, 2), (8, 6, 6), (0, 6, 0)]:
        level_slots[0] = lv_s
        m.w32(AINV + 0x50, 0)
        m.w32(AINV + 0x6C, cap)
        ret, _ = m.call(0x6F53B1E0, (), ecx=AINV)
        chk(f"ainv_size_{lv_s}_{cap}", ret, exp)
        lines.append(f"  level_slots={lv_s}, cap={cap} -> {ret} (exp {exp})")

    # ------------------------------------------------------------------
    # 5. Q2: Unit_CanAddItem (0x6f651470, __thiscall(unit, flag1, is_powerup, strict))
    # ------------------------------------------------------------------
    can_6528a0 = [1]
    can_pwr = [1]
    is_full = [0]
    m.add_func_hook(0x6F6528A0, lambda mach, sp: (0, can_6528a0[0]))
    m.add_func_hook(0x6F5272E0, lambda mach, sp: (0, can_pwr[0]))
    m.add_func_hook(0x6F540CC0, lambda mach, sp: (0, is_full[0]))

    lines.append("\n## 5. Q2 Unit_CanAddItem (0x6f651470) 六路返回码")
    vt268_ret[0] = 1
    for label, uflags, inv_p, f1, pwr, strict, c8a0, cpwr, full, exp in [
        ("ok_normal", 0, AINV, 1, 0, 0, 1, 1, 0, 0x00),
        ("err_no_inv", 0, 0, 1, 0, 0, 1, 1, 0, 0x12),
        ("err_flag_100", 0x100, AINV, 1, 0, 0, 1, 1, 0, 0x98),
        ("err_6528a0", 0, AINV, 0, 0, 0, 0, 1, 0, 0xD4),
        ("err_powerup_dis", 0, AINV, 1, 1, 0, 1, 0, 0, 0xD6),
        ("err_full", 0, AINV, 1, 0, 0, 1, 1, 1, 0x11),
    ]:
        can_6528a0[0] = c8a0
        can_pwr[0] = cpwr
        is_full[0] = full
        m.w32(UNIT + 0x5C, uflags)
        m.w32(UNIT + 0x1F8, inv_p)
        ret, _ = m.call(0x6F651470, (f1, pwr, strict), ecx=UNIT)
        chk(f"can_add_{label}", ret, exp)
        lines.append(f"  {label:18s} -> 0x{ret:02x} (exp 0x{exp:02x})")

    # ------------------------------------------------------------------
    # 6. Q4: CAbilityAttributeBonus (0x6f53d100) & CAbilityAttributeModSkill (0x6f53d510)
    #        + Defense/MoveSpeed/AttackSpeedBonus
    # ------------------------------------------------------------------
    ABIL = m.alloc(0x100)
    HERO = m.alloc(0x200)
    BUF1 = m.alloc(0x100)
    BUF2 = m.alloc(0x100)
    m.add_func_hook(0x6F398630, lambda mach, sp: (0, 20))
    m.add_func_hook(0x6F398E50, lambda mach, sp: (0, 20))
    m.add_func_hook(0x6F399500, lambda mach, sp: (0, 20))

    def hook_misc_f32(mach, sp):
        out_p = mach.mu.reg_read(xr.UC_X86_REG_ECX)
        mach.w32(out_p, 0)
        return (2, out_p)

    m.add_func_hook(0x6F02A4B0, hook_misc_f32)
    m.w32(UNIT + 0x1F0, HERO)

    lines.append("\n## 6. Q4 物品属性加成 vt+0x2d4 绿字写入槽对拍")
    m.w(BUF1, b"\x00" * 0x80)
    m.w(BUF2, b"\x00" * 0x80)
    m.w32(ABIL + 0x30, UNIT)
    m.w32(ABIL + 0x8C, 5)   # AGI
    m.w32(ABIL + 0x90, 7)   # INT
    m.w32(ABIL + 0x94, 11)  # STR
    m.call(0x6F53D100, (BUF1, BUF2), ecx=ABIL)
    s_got, a_got, i_got = m.r32(BUF1 + 0x50), m.r32(BUF1 + 0x54), m.r32(BUF1 + 0x58)
    chk("attr_bonus_str", s_got, 11)
    chk("attr_bonus_agi", a_got, 5)
    chk("attr_bonus_int", i_got, 7)
    lines.append(f"  CAbilityAttributeBonus(0x6f53d100): STR(+0x50)={s_got} AGI(+0x54)={a_got} INT(+0x58)={i_got}")

    m.w(BUF1, b"\x00" * 0x80)
    m.w32(ABIL + 0x80, 2)   # AGI
    m.w32(ABIL + 0x84, 4)   # INT
    m.w32(ABIL + 0x88, 6)   # STR
    m.call(0x6F53D510, (BUF1, BUF2), ecx=ABIL)
    s_got, a_got, i_got = m.r32(BUF1 + 0x50), m.r32(BUF1 + 0x54), m.r32(BUF1 + 0x58)
    chk("attr_modskill_str", s_got, 6)
    chk("attr_modskill_agi", a_got, 2)
    chk("attr_modskill_int", i_got, 4)
    lines.append(f"  CAbilityAttributeModSkill(0x6f53d510): STR(+0x50)={s_got} AGI(+0x54)={a_got} INT(+0x58)={i_got}")

    m.add_func_hook(0x6F53F2F0, lambda mach, sp: (0, 0))
    m.add_func_hook(0x6F53F330, lambda mach, sp: (0, 0))
    m.add_func_hook(0x6F53F2B0, lambda mach, sp: (0, 0))
    m.w(BUF1, b"\x00" * 0x80)
    m.w32(ABIL + 0x20, 0x80)
    m.w32(ABIL + 0x88, f2u(5.0))
    m.call(0x6F53D920, (BUF1, BUF2), ecx=ABIL)
    chk("def_bonus_off24", m.r32(BUF1 + 0x24), f2u(5.0))
    m.w32(ABIL + 0x88, f2u(60.0))
    m.call(0x6F53D960, (BUF1, BUF2), ecx=ABIL)
    chk("ms_bonus_off28", m.r32(BUF1 + 0x28), f2u(60.0))
    m.w32(ABIL + 0x88, f2u(0.15))
    m.call(0x6F53D0C0, (BUF1, BUF2), ecx=ABIL)
    chk("as_bonus_off1c", m.r32(BUF1 + 0x1C), f2u(0.15))
    chk("as_bonus_off20", m.r32(BUF1 + 0x20), f2u(0.15))
    lines.append("  Defense(+0x24)=5.0 MoveSpeed(+0x28)=60.0 AttackSpeed(+0x1c/+0x20)=0.15 PASS")

    # ------------------------------------------------------------------
    # 7. Q5: ItemPool_Add (0x6f2098a0, __thiscall(pool, itemId, &weight))
    # ------------------------------------------------------------------
    POOL = m.alloc(0x40)
    POOL_ARR = m.alloc(0x100)
    W_PTR = m.alloc(0x10)
    m.w32(POOL + 0x20, 8)
    m.w32(POOL + 0x24, 0)
    m.w32(POOL + 0x28, POOL_ARR)

    lines.append("\n## 7. Q5 ItemPool_Add (0x6f2098a0) 新增与同键覆写对拍")
    for iid_s, w in [("ckng", 1.5), ("phea", 2.5), ("ckng", 4.0)]:
        m.w32(W_PTR, f2u(w))
        m.call(0x6F2098A0, (fcc(iid_s), W_PTR), ecx=POOL)
    cnt = m.r32(POOL + 0x24)
    id0, w0 = m.r32(POOL_ARR), m.r32(POOL_ARR + 4)
    id1, w1 = m.r32(POOL_ARR + 8), m.r32(POOL_ARR + 12)
    chk("pool_count", cnt, 2)
    chk("pool_slot0_id", id0, fcc("ckng"))
    chk("pool_slot0_w", w0, f2u(4.0))
    chk("pool_slot1_id", id1, fcc("phea"))
    chk("pool_slot1_w", w1, f2u(2.5))
    lines.append(f"  count={cnt}, slot0=(0x{id0:08x}, 4.0), slot1=(0x{id1:08x}, 2.5)")

    # ------------------------------------------------------------------
    # 8. Supplement 1 (U-I1): CItem_ConsumeCharge (0x6f63df90) 4 states
    # ------------------------------------------------------------------
    ITEM_LIFE_VT = m.alloc(0x20)
    STUB_DESTROY = m.alloc(0x10)
    m.w(STUB_DESTROY, b"\xc2\x08\x00")
    destroyed_cnt = [0]
    use_ev_cnt = [0]
    m.add_func_hook(STUB_DESTROY, lambda mach, sp: (2, destroyed_cnt.__setitem__(0, destroyed_cnt[0] + 1) or 0))
    m.w32(ITEM_LIFE_VT, STUB_DESTROY)
    m.add_func_hook(0x6F660470, lambda mach, sp: (1, use_ev_cnt.__setitem__(0, use_ev_cnt[0] + 1) or 0))
    m.add_func_hook(0x6F63A1F0, lambda mach, sp: (0, 0))
    m.add_func_hook(0x6F359900, lambda mach, sp: (0, 0))
    m.add_func_hook(0x6F044150, lambda mach, sp: (0, UNIT))

    lines.append("\n## 8. 增补一 U-I1 CItem_ConsumeCharge (0x6f63df90) 四态对拍")
    for label, flg, chg0, exp_chg, exp_ev, exp_des in [
        ("charged_remain", 0x240, 3, 2, 1, 0),
        ("perishable_zero", 0x240, 1, 0, 1, 1),
        ("nonperish_zero", 0x200, 1, 0, 1, 0),
        ("infinite_flag1000", 0x1240, 0, 0, 1, 0),
    ]:
        destroyed_cnt[0] = 0
        use_ev_cnt[0] = 0
        m.w32(ITEM + 0x20, flg)
        m.w32(ITEM + 0x54, ITEM_LIFE_VT)
        m.w32(ITEM + 0x84, chg0)
        m.w32(ITEM + 0x8C, 1)
        m.w32(ITEM + 0x90, 2)
        m.call(0x6F63DF90, (), ecx=ITEM)
        got_chg = m.r32(ITEM + 0x84)
        chk(f"consume_{label}_chg", got_chg, exp_chg)
        chk(f"consume_{label}_ev", use_ev_cnt[0], exp_ev)
        chk(f"consume_{label}_des", destroyed_cnt[0], exp_des)
        lines.append(f"  {label:18s} -> chg={got_chg} ev={use_ev_cnt[0]} des={destroyed_cnt[0]}")

    # ------------------------------------------------------------------
    # 9. Supplement 1 (U-I4): ItemPool_PlaceRandom (0x6f222820) & ItemPool_Remove (0x6f226c60)
    # ------------------------------------------------------------------
    rng_val = [0.0]
    created_id = [0]

    def hook_rng_range(mach, sp):
        out_p = mach.r32(sp)
        mach.w32(out_p, f2u(rng_val[0]))
        return (3, out_p)

    def hook_create_item(mach, sp):
        created_id[0] = mach.mu.reg_read(xr.UC_X86_REG_ECX)
        return (1, ITEM)

    m.add_func_hook(0x6F8806A0, hook_rng_range)
    m.add_func_hook(0x6F63A040, hook_create_item)
    X_PTR = m.alloc(0x10)
    Y_PTR = m.alloc(0x10)

    lines.append("\n## 9. 增补一 U-I4 ItemPool_PlaceRandom (0x6f222820) 与 Remove (0x6f226c60) 对拍")
    # Pool currently has slot0=(ckng, 4.0), slot1=(phea, 2.5); total=6.5
    for r_in, exp_id in [(0.5, fcc("ckng")), (4.0, fcc("phea")), (6.4, fcc("phea"))]:
        rng_val[0] = r_in
        created_id[0] = 0
        m.call(0x6F222820, (X_PTR, Y_PTR), ecx=POOL)
        chk(f"pool_pick_r_{r_in}", created_id[0], exp_id)
        lines.append(f"  pick(r={r_in}) -> 0x{created_id[0]:08x} (exp 0x{exp_id:08x})")

    # Remove 'ckng' -> slot0 becomes 'phea', count=1
    m.call(0x6F226C60, (fcc("ckng"),), ecx=POOL)
    chk("pool_after_remove_cnt", m.r32(POOL + 0x24), 1)
    chk("pool_after_remove_slot0", m.r32(POOL_ARR), fcc("phea"))
    lines.append(f"  after Remove('ckng'): count={m.r32(POOL + 0x24)}, slot0=0x{m.r32(POOL_ARR):08x}")

    passed = sum(1 for _, ok, _ in checks if ok)
    total = len(checks)
    lines.append(f"\n## 自检结果: {passed}/{total} PASS")
    for name, ok, det in checks:
        if not ok:
            lines.append(f"  FAIL: {name} ({det})")

    text = "\n".join(lines) + "\n"
    print(f"probe_e0309_item_emu: {passed}/{total} PASS")
    if passed != total:
        for name, ok, det in checks:
            if not ok:
                print(f"  FAIL: {name} ({det})")
        sys.exit(1)

    if write_mode:
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
        print(f"WROTE {SUMMARY_OUT} sha256={sha}")


if __name__ == "__main__":
    main()
