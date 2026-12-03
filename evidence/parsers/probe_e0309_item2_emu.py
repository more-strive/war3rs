#!/usr/bin/env python3
"""probe_e0309_item2_emu.py — E-0309 增补五（ITEM2-EV）uc_emu32 真字节对拍主探针

覆盖 Q1–Q5 全部 33 名目标 native 及 Q2/Q3 静态 asm 内部体升级真字节：
  - Q1 内部核（11 体）：AInv_GetSlot / AInv_AddItem / AInv_AddToSlot / AInv_UsePowerup /
    Unit_AddItem / Unit_AddItemToSlot / AInv_RemoveItem / Unit_RemoveItem /
    Unit_RemoveItemFromSlot_core / CItem_Activate / CItem_Detach；
  - Q1 外壳（6 名）：UnitAddItem / UnitAddItemToSlotById / UnitRemoveItem /
    UnitRemoveItemFromSlot / UnitHasItem / UnitItemInSlot；
  - Q2 使用与掉落（6 名 + CItem_GetOrder + 派发核）：UnitDropItemPoint / UnitDropItemSlot /
    UnitDropItemTarget / UnitUseItem / UnitUseItemPoint / UnitUseItemTarget；
  - Q3 读写与事件（17 名，见 e0309_item2_emu_q345.py）；
  - Q4 枚举（3 名 + 回调，见 e0309_item2_emu_q345.py）；
  - Q5 RemoveItemFromStock 对账 + U-I15 计时器四原语与三余体（见 e0309_item2_emu_q345.py）。

用法：
  python -I evidence/parsers/probe_e0309_item2_emu.py [--write]
"""

import hashlib
import os
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from uc_emu32 import xr  # noqa: E402
from e0309_item2_emu_q345 import (  # noqa: E402
    EmuRig,
    f2u,
    u2f,
    fcc,
    read_cstr,
    run_q3,
    run_q4,
    run_q5,
)

GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3_EXE = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0309-item2-emu.txt")

EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_EXE_SHA256 = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"


def run_q1_cores(dll_path, chk, lines):
    lines.append("\n## 1a. Q1 库存内部体（11 体）从静态 asm 升为 uc_emu32 真字节对拍")

    # --- AInv_GetSlot / AInv_AddItem / AInv_AddToSlot / AInv_RemoveItem / AInv_UsePowerup ---
    rig = EmuRig(dll_path)
    GS = rig.alloc(0x80)
    rig.w16(GS + 0x28, 1)  # local player = 1
    rig.w32(0x6FBE4238, GS)

    UNIT = rig.alloc(0x220)
    UNIT_VT = rig.alloc(0x100)
    unit_player = [1]
    rig.w32(UNIT_VT + 0x64, rig.make_stub(lambda r, _ab: (0, unit_player[0])))
    rig.w32(UNIT, UNIT_VT)
    rig.w32(UNIT + 0x5C, 0)

    AINV = rig.alloc(0x200)
    rig.w32(AINV + 0x30, UNIT)
    rig.w32(AINV + 0x50, 0)
    rig.w32(AINV + 0x6C, 6)
    rig.w32(AINV + 0xB8, 0)
    rig.w32(AINV + 0xBC, 0)  # no cooldown groups
    for i in range(6):
        rig.w32(AINV + 0x70 + i * 0xC, 0xFFFFFFFF)
        rig.w32(AINV + 0x74 + i * 0xC, 0xFFFFFFFF)

    inv_size = [6]
    rig.hook(0x6F53B1E0, lambda r, _ab: (0, inv_size[0]))

    pair_to_obj = {}
    def mk_item(tag_a, tag_b, flags=0x200):
        it = rig.alloc(0x100)
        rig.w32(it + 0x0C, tag_a)
        rig.w32(it + 0x10, tag_b)
        rig.w32(it + 0x20, flags)
        rig.w32(it + 0x30, fcc("ckng"))
        rig.w32(it + 0xF0, 0)  # no item cooldown timer
        rec = rig.alloc(0x20)
        rig.w32(rec + 0x0C, 0x2B61676C)
        rig.w32(rec + 0x14, tag_a)
        rig.w32(rec + 0x18, tag_b)
        pair_to_obj[(tag_a, tag_b)] = (it, rec)
        return it

    IT0 = mk_item(10, 1)
    IT1 = mk_item(11, 2)
    IT2 = mk_item(12, 3)
    IT3 = mk_item(13, 4)
    IT4 = mk_item(14, 5)
    IT5 = mk_item(15, 6)
    IT_EXTRA = mk_item(16, 7)

    rig.hook(0x6F044150, lambda r, _ab: (
        0,
        pair_to_obj.get((r.r32(r.reg(xr.UC_X86_REG_ECX)), r.r32(r.reg(xr.UC_X86_REG_ECX) + 4)), (0, 0))[0],
    ))
    rig.hook(0x6F037350, lambda r, _ab: (
        0,
        pair_to_obj.get((r.reg(xr.UC_X86_REG_ECX), r.reg(xr.UC_X86_REG_EDX)), (0, 0))[1],
    ))

    ev_log = []
    rig.hook(0x6F66E6A0, lambda r, _ab: (0, 1))  # skip selection refresh
    rig.hook(0x6F672B30, lambda r, _ab: (0, 1))
    rig.hook(0x6F676600, lambda r, _ab: (0, 0))
    rig.hook(0x6F359760, lambda r, _ab: (0, 0))
    rig.hook(0x6F3E4860, lambda r, _ab: (0, 0))
    rig.hook(0x6F639ED0, lambda r, _ab: (0, 0))
    rig.hook(0x6F6387F0, lambda r, ab: (
        ev_log.append(("activate", r.reg(xr.UC_X86_REG_ECX), r.r32(ab), r.r32(ab + 4), r.r32(ab + 8))) or (5, 0)
    ))
    rig.hook(0x6F63D220, lambda r, _ab: (ev_log.append(("detach", r.reg(xr.UC_X86_REG_ECX))) or (0, 0)))
    rig.hook(0x6F65D5C0, lambda r, ab: (ev_log.append(("pickup", r.reg(xr.UC_X86_REG_ECX), r.r32(ab))) or (1, 0)))
    rig.hook(0x6F33BC20, lambda r, _ab: (ev_log.append(("sound", read_cstr(r.m, r.reg(xr.UC_X86_REG_ECX)))) or (0, 0)))

    # AInv_GetSlot@0x6f53bbf0: empty, valid, oob 6, negative -1
    chk("Q1-GETSLOT-EMPTY", rig.call(0x6F53BBF0, (0,), ecx=AINV) == 0, "slot 0 empty -> 0")
    chk("Q1-GETSLOT-OOB6", rig.call(0x6F53BBF0, (6,), ecx=AINV) == 0, "slot 6 oob -> 0")
    chk("Q1-GETSLOT-NEG1", rig.call(0x6F53BBF0, (0xFFFFFFFF,), ecx=AINV) == 0, "slot -1 unsigned jb -> 0")

    # AInv_AddItem@0x6f524800 -> first free slot 0, then 1, then gap slot 2
    r0 = rig.call(0x6F524800, (IT0, 1), ecx=AINV)
    chk("Q1-ADDITEM-SLOT0",
        r0 == 1 and rig.call(0x6F53BBF0, (0,), ecx=AINV) == IT0 and
        ("pickup", UNIT, IT0) in ev_log and ("sound", "ItemGet") in ev_log,
        "IT0->slot0, emits pickup + plays ItemGet")

    # Illusion suppresses pickup event
    ev_log.clear()
    rig.w32(UNIT + 0x5C, 0x40000000)
    r1 = rig.call(0x6F524800, (IT1, 0), ecx=AINV)
    chk("Q1-ADDITEM-ILLUSION",
        r1 == 1 and rig.call(0x6F53BBF0, (1,), ecx=AINV) == IT1 and
        not any(e[0] == "pickup" for e in ev_log) and not any(e[0] == "sound" for e in ev_log),
        "IT1->slot1, illusion skips pickup & play_sound=0 skips ItemGet")
    rig.w32(UNIT + 0x5C, 0)

    # AInv_AddToSlot occupied slot fails; oob slot 6 fails; slot 3 succeeds; signed slot=-1 quirk!
    chk("Q1-ADD2SLOT-OCCUPIED", rig.call(0x6F524870, (IT2, 0, 0), ecx=AINV) == 0, "occupied slot 0 -> 0")
    chk("Q1-ADD2SLOT-OOB6", rig.call(0x6F524870, (IT2, 6, 0), ecx=AINV) == 0, "slot 6 >= size -> 0")
    rig.w32(AINV + 0x64, 0xDEADBEEF); rig.w32(AINV + 0x68, 0xCAFEBABE)
    neg_ok = rig.call(0x6F524870, (IT_EXTRA, 0xFFFFFFFF, 0), ecx=AINV)
    chk("Q1-ADD2SLOT-NEG1-QUIRK",
        neg_ok == 1 and (rig.r32(AINV + 0x64), rig.r32(AINV + 0x68)) == (16, 7),
        "signed jl allows slot=-1, GetSlot(-1)==0, writes pair to inv+0x64/+0x68 (engine quirk!)")
    chk("Q1-ADD2SLOT-SLOT3",
        rig.call(0x6F524870, (IT3, 3, 0), ecx=AINV) == 1 and rig.call(0x6F53BBF0, (3,), ecx=AINV) == IT3,
        "IT3 explicitly placed in slot 3")

    # Next AInv_AddItem picks first free slot = 2 (fills gap before 3!)
    chk("Q1-ADDITEM-FIRSTGAP",
        rig.call(0x6F524800, (IT2, 0), ecx=AINV) == 1 and rig.call(0x6F53BBF0, (2,), ecx=AINV) == IT2,
        "IT2 fills first free slot 2")

    # Fill slots 4, 5 then test full (6/6) -> 0
    rig.call(0x6F524800, (IT4, 0), ecx=AINV)
    rig.call(0x6F524800, (IT5, 0), ecx=AINV)
    chk("Q1-ADDITEM-FULL6",
        rig.call(0x6F53BBF0, (5,), ecx=AINV) == IT5 and rig.call(0x6F524800, (IT_EXTRA, 0), ecx=AINV) == 0,
        "full 6/6 -> AInv_AddItem returns 0")

    # AInv_RemoveItem@0x6f549070 removes slot 3 -> calls Detach + writes (-1,-1) + returns 1; absent -> 0
    ev_log.clear()
    rm_ok = rig.call(0x6F549070, (IT3,), ecx=AINV)
    chk("Q1-AINVREM-HIT",
        rm_ok == 1 and ("detach", IT3) in ev_log and
        rig.r32(AINV + 0x70 + 3 * 0xC) == 0xFFFFFFFF and rig.r32(AINV + 0x74 + 3 * 0xC) == 0xFFFFFFFF and
        rig.call(0x6F53BBF0, (3,), ecx=AINV) == 0,
        "removed IT3 -> Detach + slot3=(-1,-1)")
    chk("Q1-AINVREM-ABSENT", rig.call(0x6F549070, (IT_EXTRA,), ecx=AINV) == 0, "absent item -> 0")

    # AInv_UsePowerup@0x6f54e550 -> calls CItem_Activate(item, owner, is_powerup=1, slot=-1) + sound gate
    ev_log.clear()
    rig.call(0x6F54E550, (IT_EXTRA, 1), ecx=AINV)
    chk("Q1-USEPOWERUP",
        ("activate", IT_EXTRA, UNIT, 1, 0xFFFFFFFF) in ev_log and ("sound", "ItemGet") in ev_log,
        "AInv_UsePowerup -> CItem_Activate(is_powerup=1, slot=-1) + ItemGet")

    # --- Unit_AddItem@0x6f64be90 / Unit_AddItemToSlot@0x6f64bf00 / Unit_RemoveItem@0x6f6775b0 / Unit_RemoveItemFromSlot_core@0x6f677620 ---
    rig_u = EmuRig(dll_path)
    U = rig_u.alloc(0x220)
    U_VT = rig_u.alloc(0x100)
    U_POS = rig_u.alloc(0x20)
    rig_u.w32(U_VT + 0xB8, rig_u.make_stub(lambda r, _ab: (0, U_POS)))
    rig_u.w32(U, U_VT)
    INV = rig_u.alloc(0x100)
    rig_u.w32(INV + 0x50, 0)
    rig_u.w32(U + 0x1F8, INV)

    IT_N = rig_u.alloc(0x40); rig_u.w32(IT_N + 0x20, 0x200)
    IT_P = rig_u.alloc(0x40); rig_u.w32(IT_P + 0x20, 0xA00)  # bit11 powerup!

    u_st = {"can_add": 0, "datac": 1.0, "add_ret": 1, "rem_ret": 1, "slot_item": IT_N, "calls": []}
    rig_u.hook(0x6F651470, lambda r, ab: (u_st["calls"].append(("can_add", r.r32(ab), r.r32(ab + 4), r.r32(ab + 8))) or (3, u_st["can_add"])))
    rig_u.hook(0x6F524800, lambda r, ab: (u_st["calls"].append(("ainv_add", r.r32(ab), r.r32(ab + 4))) or (2, u_st["add_ret"])))
    rig_u.hook(0x6F524870, lambda r, ab: (u_st["calls"].append(("ainv_add2slot", r.r32(ab), r.r32(ab + 4), r.r32(ab + 8))) or (3, u_st["add_ret"])))
    rig_u.hook(0x6F54E550, lambda r, ab: (u_st["calls"].append(("ainv_pwr", r.r32(ab), r.r32(ab + 4))) or (2, 0)))
    rig_u.hook(0x6F549070, lambda r, ab: (u_st["calls"].append(("ainv_rem", r.r32(ab))) or (1, u_st["rem_ret"])))
    rig_u.hook(0x6F53BBF0, lambda r, ab: (1, u_st["slot_item"]))
    rig_u.hook(0x6F3F74D0, lambda r, ab: (rig_u.wf(r.r32(ab), u_st["datac"]) or (2, r.r32(ab))))
    def stub_pos(r, ab):
        out = r.r32(ab)
        r.wf(out, 512.0); r.wf(out + 4, -64.0); r.wf(out + 8, 0.0)
        return (1, out)
    rig_u.hook(0x6F03B720, stub_pos)
    rig_u.hook(0x6F63CC10, lambda r, ab: (
        u_st["calls"].append(("drop_at", r.reg(xr.UC_X86_REG_ECX), u2f(r.r32(r.r32(ab))), u2f(r.r32(r.r32(ab + 4))))) or (3, 0)
    ))

    # Unit_AddItem: normal vs powerup vs CanAdd fail vs no inv
    u_st["calls"].clear()
    chk("Q1-UADD-NORM", rig_u.call(0x6F64BE90, (IT_N, 1), ecx=U) == 1 and u_st["calls"] == [("can_add", 1, 0, 0), ("ainv_add", IT_N, 0)], "normal -> AInv_AddItem")
    u_st["calls"].clear()
    chk("Q1-UADD-PWR", rig_u.call(0x6F64BE90, (IT_P, 1), ecx=U) == 1 and u_st["calls"] == [("can_add", 1, 1, 0), ("ainv_pwr", IT_P, 0)], "powerup -> AInv_UsePowerup ret 1")
    u_st["can_add"] = 0x11; u_st["calls"].clear()
    chk("Q1-UADD-FULL", rig_u.call(0x6F64BE90, (IT_N, 1), ecx=U) == 0 and len(u_st["calls"]) == 1, "CanAdd=0x11 -> 0")
    u_st["can_add"] = 0

    # Unit_AddItemToSlot@0x6f64bf00: normal -> slot, powerup+DataC!=0 -> powerup, powerup+DataC==0 -> slot!
    u_st["calls"].clear(); u_st["datac"] = 1.0
    chk("Q1-UADDSLOT-NORM", rig_u.call(0x6F64BF00, (IT_N, 4, 1, 0), ecx=U) == 1 and ("ainv_add2slot", IT_N, 4, 1) in u_st["calls"], "normal -> AInv_AddToSlot(4)")
    u_st["calls"].clear(); u_st["datac"] = 1.0
    chk("Q1-UADDSLOT-PWR", rig_u.call(0x6F64BF00, (IT_P, 4, 1, 0), ecx=U) == 1 and ("ainv_pwr", IT_P, 1) in u_st["calls"], "powerup+DataC!=0 -> AInv_UsePowerup")
    u_st["calls"].clear(); u_st["datac"] = 0.0
    chk("Q1-UADDSLOT-PWR-NODATAC", rig_u.call(0x6F64BF00, (IT_P, 4, 1, 0), ecx=U) == 1 and ("ainv_add2slot", IT_P, 4, 1) in u_st["calls"], "powerup+DataC==0 -> falls through to AInv_AddToSlot")

    # Unit_RemoveItem@0x6f6775b0 & Unit_RemoveItemFromSlot_core@0x6f677620
    u_st["calls"].clear(); u_st["rem_ret"] = 1
    chk("Q1-UREM-HIT", rig_u.call(0x6F6775B0, (IT_N,), ecx=U) == 1 and u_st["calls"] == [("ainv_rem", IT_N), ("drop_at", IT_N, 512.0, -64.0)], "Unit_RemoveItem -> AInv_RemoveItem + DropAt(512,-64)")
    u_st["calls"].clear(); u_st["rem_ret"] = 0
    chk("Q1-UREM-MISS", rig_u.call(0x6F6775B0, (IT_N,), ecx=U) == 0 and u_st["calls"] == [("ainv_rem", IT_N)], "absent -> 0 no DropAt")
    u_st["calls"].clear(); u_st["rem_ret"] = 1; u_st["slot_item"] = IT_N
    chk("Q1-UREMSLOT-HIT", rig_u.call(0x6F677620, (2,), ecx=U) == IT_N and u_st["calls"].count(("drop_at", IT_N, 512.0, -64.0)) == 2, "Unit_RemoveItemFromSlot_core -> returns item ptr")
    u_st["slot_item"] = 0
    chk("Q1-UREMSLOT-EMPTY", rig_u.call(0x6F677620, (2,), ecx=U) == 0, "empty slot -> 0")

    # --- CItem_Activate@0x6f6387f0 & CItem_Detach@0x6f63d220 ---
    rig_a = EmuRig(dll_path)
    GS_A = rig_a.alloc(0x80)
    rig_a.w16(GS_A + 0x28, 0)
    rig_a.w32(0x6FBE4238, GS_A)

    PLR_A = rig_a.alloc(0x300)
    rig_a.w32(PLR_A + 0x254, 10)
    U_A = rig_a.alloc(0x220)
    U_A_VT = rig_a.alloc(0x80)
    rig_a.w32(U_A_VT + 0x64, rig_a.make_stub(lambda r, _ab: (0, 0)))
    rig_a.w32(U_A, U_A_VT)
    rig_a.w32(U_A + 0x0C, 70); rig_a.w32(U_A + 0x10, 71)
    rig_a.w32(U_A + 0x5C, 0)

    AINV_A = rig_a.alloc(0x80); rig_a.w32(AINV_A + 0x50, 0)
    IT_A = rig_a.alloc(0x120)
    IT_A_VT = rig_a.alloc(0x100)
    LIFE_VT = rig_a.alloc(0x20)
    act_log = []
    rig_a.w32(IT_A_VT + 0x84, rig_a.make_stub(lambda r, _ab: (act_log.append("hide") or (0, 0))))
    rig_a.w32(LIFE_VT + 0x00, rig_a.make_stub(lambda r, ab: (act_log.append(("destroy_life", u2f(r.r32(r.r32(ab))), r.r32(ab + 4))) or (2, 0))))
    rig_a.w32(IT_A, IT_A_VT)
    rig_a.w32(IT_A + 0x20, 0x200)
    rig_a.w32(IT_A + 0x30, fcc("ckng"))
    rig_a.w32(IT_A + 0x54, LIFE_VT)

    # Create 5 fake abilities with unique agl pairs
    ab_objs = []
    ab_v98_ret = [0]
    a_agl = {}
    u_rec = rig_a.alloc(0x20); rig_a.w32(u_rec + 0x0C, 0x2B61676C); rig_a.w32(u_rec + 0x14, 700); rig_a.w32(u_rec + 0x18, 701)
    a_agl[(70, 71)] = (U_A, u_rec)
    a_ptr_map = {(700, 701): U_A}
    for k in range(5):
        ao = rig_a.alloc(0x40)
        avt = rig_a.alloc(0x200)
        rig_a.w32(avt + 0x98, rig_a.make_stub(lambda r, ab, idx=k: (act_log.append(("v98", idx)) or (1, ab_v98_ret[0]))))
        rig_a.w32(avt + 0x9C, rig_a.make_stub(lambda r, ab, idx=k: (act_log.append(("v9c", idx)) or (1, 0))))
        rig_a.w32(avt + 0x1AC, rig_a.make_stub(lambda r, _ab, idx=k: (act_log.append(("v1ac", idx)) or (0, 0))))
        rig_a.w32(ao, avt)
        rig_a.w32(ao + 0x0C, 80 + k); rig_a.w32(ao + 0x10, 90 + k)
        rec = rig_a.alloc(0x20); rig_a.w32(rec + 0x0C, 0x2B61676C); rig_a.w32(rec + 0x14, 800 + k); rig_a.w32(rec + 0x18, 900 + k)
        a_agl[(80 + k, 90 + k)] = (ao, rec)
        a_ptr_map[(800 + k, 900 + k)] = ao
        ab_objs.append(ao)

    ab_list_str = rig_a.alloc(0x40)
    rig_a.wbytes(ab_list_str, b"AIx1,AIx2,AIx3,AIx4,AIx5\x00")
    ab_idx = [0]

    def stub_tok(r, ab):
        pptr = r.r32(ab)
        out = r.r32(ab + 4)
        cur = r.r32(pptr)
        s = read_cstr(r.m, cur)
        if not s:
            r.w8(out, 0)
            r.w32(pptr, 0)
            return (5, 0)
        parts = s.split(",", 1)
        tok = parts[0]
        r.wbytes(out, tok.encode("ascii") + b"\x00")
        r.w32(pptr, cur + len(tok) + 1 if len(parts) > 1 else cur + len(tok))
        return (5, 1)

    rig_a.hook(0x6F037350, lambda r, _ab: (0, a_agl.get((r.reg(xr.UC_X86_REG_ECX), r.reg(xr.UC_X86_REG_EDX)), (0, 0))[1]))
    rig_a.hook(0x6F044150, lambda r, _ab: (0, a_ptr_map.get((r.r32(r.reg(xr.UC_X86_REG_ECX)), r.r32(r.reg(xr.UC_X86_REG_ECX) + 4)), 0)))
    rig_a.hook(0x6F668890, lambda r, _ab: (0, PLR_A))
    rig_a.hook(0x6F04F110, lambda r, _ab: (1, 0))
    rig_a.hook(0x6F46F440, lambda r, _ab: (5, AINV_A))
    rig_a.hook(0x6F3F74D0, lambda r, ab: (rig_a.wf(r.r32(ab), 1.0) or (2, r.r32(ab))))
    rig_a.hook(0x6F638770, lambda r, _ab: (0, ab_list_str))
    rig_a.hook(0x6F050D00, lambda r, _ab: (0, r.reg(xr.UC_X86_REG_ECX)))
    rig_a.hook(0x6F12068E, stub_tok)
    rig_a.hook(0x6F04F160, lambda r, _ab: (0, fcc(read_cstr(r.m, r.reg(xr.UC_X86_REG_ECX))[:4])))
    rig_a.hook(0x6F6AD4E0, lambda r, _ab: (0, 0))
    rig_a.hook(0x6F6AA8E0, lambda r, _ab: (0, 0))
    def stub_add_ab(r, _ab):
        i = ab_idx[0]
        ab_idx[0] += 1
        act_log.append(("mount", i))
        return (3, ab_objs[i])
    rig_a.hook(0x6F454EB0, stub_add_ab)
    rig_a.hook(0x6F18CE10, lambda r, _ab: (act_log.append("warn_gt4") or (0, 0)))  # cdecl varargs!
    rig_a.hook(0x6F65D5C0, lambda r, ab: (act_log.append(("emit_pickup", r.r32(ab))) or (1, 0)))
    rig_a.hook(0x6F65C8B0, lambda r, ab: (act_log.append(("emit_drop", r.r32(ab))) or (1, 0)))
    rig_a.hook(0x6F63A1F0, lambda r, _ab: (act_log.append("destroy_63a1f0") or (0, 0)))
    rig_a.hook(0x6F471160, lambda r, ab: (act_log.append(("unmount", ab_objs.index(r.r32(ab)))) or (1, 0)))
    rig_a.hook(0x6F1CCE70, lambda r, _ab: (2, 0))

    # Non-powerup CItem_Activate: mounts exactly 4 of 5 abilities, warns, hides, increments [player+0x254], sets 0x100
    rig_a.w32(IT_A + 0x98, 4)  # pre-allocated 4-slot capacity in item
    rig_a.call(0x6F6387F0, (U_A, 0, 0, 1, 0), ecx=IT_A)
    chk("Q1-ACTIVATE-NORM-4CAP",
        "hide" in act_log and "warn_gt4" in act_log and
        [e[1] for e in act_log if e[0] == "mount"] == [0, 1, 2, 3] and
        rig_a.r32(PLR_A + 0x254) == 11 and (rig_a.r32(IT_A + 0x20) & 0x100) == 0x100 and
        (rig_a.r32(IT_A + 0x8C), rig_a.r32(IT_A + 0x90)) == (700, 701),
        "non-powerup hides, inc pickup stat 10->11, sets 0x100, caps 5 abilities at 4")

    # CItem_Detach@0x6f63d220: emits DROP, unmounts reverse 3->2->1->0, clears owner to (-1,-1)
    act_log.clear()
    rig_a.call(0x6F63D220, (), ecx=IT_A)
    chk("Q1-DETACH-REVERSE",
        act_log[0] == ("emit_drop", IT_A) and
        [e[1] for e in act_log if e[0] == "unmount"] == [3, 2, 1, 0] and
        (rig_a.r32(IT_A + 0x8C), rig_a.r32(IT_A + 0x90)) == (0xFFFFFFFF, 0xFFFFFFFF),
        "CItem_Detach emits DROP, unmounts reverse 3->2->1->0, clears owner (-1,-1)")

    # CItem_Detach on already unowned item -> no-op
    act_log.clear()
    rig_a.call(0x6F63D220, (), ecx=IT_A)
    chk("Q1-DETACH-UNOWNED", len(act_log) == 0, "unowned CItem_Detach -> no-op")

    # Powerup CItem_Activate (success -> emit_pickup + destroy_life + destroy_63a1f0, NO hide, stat not double-inc)
    act_log.clear(); ab_idx[0] = 0; ab_v98_ret[0] = 0
    rig_a.wbytes(ab_list_str, b"AIx1\x00")
    rig_a.w32(IT_A + 0x98, 1)
    rig_a.call(0x6F6387F0, (U_A, 1, 0xFFFFFFFF, 1, 0), ecx=IT_A)
    chk("Q1-ACTIVATE-PWR-OK",
        "hide" not in act_log and ("v98", 0) in act_log and ("v9c", 0) in act_log and
        ("emit_pickup", IT_A) in act_log and ("destroy_life", 0.0, 1) in act_log and
        "destroy_63a1f0" in act_log and rig_a.r32(PLR_A + 0x254) == 11,
        "powerup ok: no hide, v98+v9c, emit_pickup, destroy, pickedUpOnce skips stat inc")

    # Powerup CItem_Activate (fail vt+0x98!=0 -> rollback unmount + clear owner, NO destroy)
    act_log.clear(); ab_idx[0] = 0; ab_v98_ret[0] = 0x15
    rig_a.call(0x6F6387F0, (U_A, 1, 0xFFFFFFFF, 1, 0), ecx=IT_A)
    chk("Q1-ACTIVATE-PWR-FAIL",
        ("v98", 0) in act_log and ("v9c", 0) not in act_log and
        ("unmount", 0) in act_log and "destroy_63a1f0" not in act_log and
        (rig_a.r32(IT_A + 0x8C), rig_a.r32(IT_A + 0x90)) == (0xFFFFFFFF, 0xFFFFFFFF),
        "powerup fail(0x15): skips v9c, unmounts & clears owner, no destroy")


def run_q1_wrappers(dll_path, chk, lines):
    lines.append("\n## 1b. Q1 库存环 6 名 native 外壳真字节对拍")
    rig = EmuRig(dll_path)
    GS, REG = rig.alloc(0x80), rig.alloc(0x80)
    rig.w32(0x6FBE4238, GS)

    U1 = rig.alloc(0x220); U2 = rig.alloc(0x220)
    U_VT = rig.alloc(0x100)
    U_POS = rig.alloc(0x20)
    rig.w32(U_VT + 0xB8, rig.make_stub(lambda r, _ab: (0, U_POS)))
    rig.w32(U1, U_VT); rig.w32(U2, U_VT); rig.w32(U2 + 4, 2)
    IT = rig.alloc(0x100); rig.w32(IT + 0x20, 0x200)
    rig.w32(IT + 0x8C, 0xFFFFFFFF); rig.w32(IT + 0x90, 0xFFFFFFFF)

    st = {"has_inv": 1, "can_add": 0, "prev_owner": 0, "prev_live": 1, "has_item": 1, "slot_item": IT, "log": []}
    rig.hook(0x6F1D1550, lambda r, _ab: (0, U1 if r.reg(xr.UC_X86_REG_ECX) == 0x100 else 0))
    rig.hook(0x6F1CFC50, lambda r, _ab: (0, IT if r.reg(xr.UC_X86_REG_ECX) == 0x200 else 0))
    rig.hook(0x6F6518D0, lambda r, _ab: (0, st["has_inv"]))
    rig.hook(0x6F651470, lambda r, ab: (3, st["can_add"]))
    rig.hook(0x6F1E2A90, lambda r, _ab: (0, st["prev_owner"]))
    rig.hook(0x6F1B9690, lambda r, ab: (rig.w32(r.reg(xr.UC_X86_REG_ECX), r.r32(ab)) or (1, r.reg(xr.UC_X86_REG_ECX))))
    rig.hook(0x6F037810, lambda r, _ab: (0, st["prev_live"]))
    rig.hook(0x6F6775B0, lambda r, ab: (st["log"].append(("u_rem", r.reg(xr.UC_X86_REG_ECX), r.r32(ab))) or (1, 1)))
    rig.hook(0x6F64BE90, lambda r, ab: (st["log"].append(("u_add", r.reg(xr.UC_X86_REG_ECX), r.r32(ab), r.r32(ab + 4))) or (2, 1)))
    rig.hook(0x6F64BF00, lambda r, ab: (st["log"].append(("u_add_slot", r.r32(ab), r.r32(ab + 4), r.r32(ab + 8), r.r32(ab + 12))) or (4, 1)))
    rig.hook(0x6F63A040, lambda r, ab: (st["log"].append(("create_item", r.reg(xr.UC_X86_REG_ECX))) or (1, IT)))
    rig.hook(0x6F03B720, lambda r, ab: (1, r.r32(ab)))
    rig.hook(0x6F677620, lambda r, ab: (st["log"].append(("u_remslot", r.r32(ab))) or (1, st["slot_item"])))
    rig.hook(0x6F3599F0, lambda r, _ab: (0, 0))
    rig.hook(0x6F66A800, lambda r, ab: (1, st["has_item"]))
    rig.hook(0x6F6678B0, lambda r, ab: (1, st["slot_item"]))
    rig.hook(0x6F1C3200, lambda r, _ab: (0, REG))
    rig.hook(0x6F2651D0, lambda r, ab: (2, 0x99001 if r.r32(ab) == IT else 0))

    # UnitAddItem@0x6f1fa610
    chk("Q1W-ADD-NIL", (rig.call(0x6F1FA610, (0, 0x200)), rig.call(0x6F1FA610, (0x100, 0))) == (0, 0), "nil unit/item -> 0")
    st["prev_owner"] = U2; st["log"].clear()
    chk("Q1W-ADD-TRANSFER",
        rig.call(0x6F1FA610, (0x100, 0x200)) == 1 and st["log"] == [("u_rem", U2, IT), ("u_add", U1, IT, 1)],
        "UnitAddItem strips prev owner U2 first, then Unit_AddItem(U1, IT, 1)")

    # UnitAddItemToSlotById@0x6f1fa7b0
    st["log"].clear(); st["has_inv"] = 0
    chk("Q1W-ADDSLOT-CREATES-FIRST",
        rig.call(0x6F1FA7B0, (0x100, fcc("ckng"), 3)) == 0 and st["log"] == [("create_item", fcc("ckng"))],
        "no inv still creates item at unit pos and returns 0")
    st["log"].clear(); st["has_inv"] = 1; rig.w32(IT + 0x20, 0x200)
    chk("Q1W-ADDSLOT-OK",
        rig.call(0x6F1FA7B0, (0x100, fcc("ckng"), 3)) == 1 and (rig.r32(IT + 0x20) & 0x100) == 0x100 and
        ("u_add_slot", IT, 3, 1, 0) in st["log"],
        "sets 0x100 and calls 0x6f64bf00(IT, slot=3, sound=1, skip=0)")

    # UnitRemoveItem / UnitRemoveItemFromSlot / UnitHasItem / UnitItemInSlot
    st["log"].clear()
    rig.call(0x6F1FB170, (0x100, 0x200))
    chk("Q1W-REM-OK", st["log"] == [("u_rem", U1, IT)], "UnitRemoveItem -> Unit_RemoveItem")
    st["log"].clear(); st["slot_item"] = IT
    chk("Q1W-REMSLOT-OK", rig.call(0x6F1FB1B0, (0x100, 2)) == 0x99001 and st["log"] == [("u_remslot", 2)], "UnitRemoveItemFromSlot -> handle")
    st["slot_item"] = 0
    chk("Q1W-REMSLOT-EMPTY", rig.call(0x6F1FB1B0, (0x100, 2)) == 0, "UnitRemoveItemFromSlot empty -> 0")
    st["has_item"] = 1
    chk("Q1W-HASITEM", (rig.call(0x6F1FAD90, (0x100, 0x200)), rig.call(0x6F1FAD90, (0, 0x200))) == (1, 0), "UnitHasItem hit=1 nil=0")
    st["slot_item"] = IT
    chk("Q1W-ITEMINSLOT", (rig.call(0x6F1FAF50, (0x100, 1)), rig.call(0x6F1FAF50, (0, 1))) == (0x99001, 0), "UnitItemInSlot hit=handle nil=0")


def run_q2(dll_path, chk, lines):
    lines.append("\n## 2. Q2 使用与掉落 6 名 ＋ CItem_GetOrder ＋ 派发边界真字节对拍")
    # 2a. CItem_GetOrder@0x6f63ab40
    rig_o = EmuRig(dll_path)
    IT = rig_o.alloc(0x100)
    AB = rig_o.alloc(0x40); AB_VT = rig_o.alloc(0x40)
    ab_4cc = [fcc("AAsp")]
    rig_o.w32(AB_VT + 0x1C, rig_o.make_stub(lambda r, _ab: (0, ab_4cc[0])))
    rig_o.w32(AB, AB_VT); rig_o.w32(AB + 4, 2)
    rig_o.w32(IT + 0x98, 1); rig_o.w32(IT + 0x9C, 1); rig_o.w32(IT + 0xA0, 2)
    slot_ret = [2]
    rig_o.hook(0x6F63ADA0, lambda r, _ab: (0, slot_ret[0]))
    rig_o.hook(0x6F044150, lambda r, _ab: (0, AB))
    rig_o.hook(0x6F02FBF0, lambda r, _ab: (0, 1 if r.reg(xr.UC_X86_REG_ECX) == r.reg(xr.UC_X86_REG_EDX) else 0))

    rig_o.w32(IT + 0x20, 0)  # not usable
    chk("Q2-GETORD-UNUSABLE", rig_o.call(0x6F63AB40, (0,), ecx=IT) == 0xD0142, "unusable & ignore=0 -> 0xd0142")
    chk("Q2-GETORD-IGNORE", rig_o.call(0x6F63AB40, (1,), ecx=IT) == 0xD002A, "unusable & ignore=1 slot2 -> 0xd002a")
    rig_o.w32(IT + 0x20, 0x200)  # usable
    slot_ret[0] = 0
    chk("Q2-GETORD-SLOT0", rig_o.call(0x6F63AB40, (0,), ecx=IT) == 0xD0028, "slot0 -> 0xd0028")
    slot_ret[0] = 5
    chk("Q2-GETORD-SLOT5", rig_o.call(0x6F63AB40, (0,), ecx=IT) == 0xD002D, "slot5 -> 0xd002d")
    ab_4cc[0] = fcc("AIab")  # passive non-AAsp
    chk("Q2-GETORD-NO-AASP", rig_o.call(0x6F63AB40, (0,), ecx=IT) == 0xD0142, "non-AAsp -> 0xd0142")

    # 2b. 6 Use/Drop native wrappers
    rig = EmuRig(dll_path)
    U = rig.alloc(0x100); U_VT = rig.alloc(0x80)
    rig.w32(U_VT + 0x64, rig.make_stub(lambda r, _ab: (0, 4)))  # owner player 4
    rig.w32(U, U_VT)
    IT2 = rig.alloc(0x80); WGT = rig.alloc(0x80)
    st = {"has_item": 1, "inv_size": 6, "ord": 0xD0029, "disp": []}
    rig.hook(0x6F1D1550, lambda r, _ab: (0, U if r.reg(xr.UC_X86_REG_ECX) == 0x100 else 0))
    rig.hook(0x6F1CFC50, lambda r, _ab: (0, IT2 if r.reg(xr.UC_X86_REG_ECX) == 0x200 else 0))
    rig.hook(0x6F1D17D0, lambda r, _ab: (0, WGT if r.reg(xr.UC_X86_REG_ECX) == 0x300 else 0))
    rig.hook(0x6F6518D0, lambda r, _ab: (0, 1))
    rig.hook(0x6F66A800, lambda r, _ab: (1, st["has_item"]))
    rig.hook(0x6F66DFE0, lambda r, _ab: (0, st["inv_size"]))
    rig.hook(0x6F63AB40, lambda r, _ab: (1, st["ord"]))
    # All 6 dispatchers are __cdecl (argc=0)!
    rig.hook(0x6F1E9140, lambda r, ab: (st["disp"].append(("drop_pt", r.r32(ab), r.r32(ab + 4), r.r32(ab + 8), r.r32(ab + 12), r.r32(ab + 16))) or (0, 1)))
    rig.hook(0x6F1E96C0, lambda r, ab: (st["disp"].append(("drop_slot", r.r32(ab), r.r32(ab + 4), r.r32(ab + 8))) or (0, 1)))
    rig.hook(0x6F1E91F0, lambda r, ab: (st["disp"].append(("drop_tgt", r.r32(ab), r.r32(ab + 4), r.r32(ab + 8), r.r32(ab + 12))) or (0, 1)))
    rig.hook(0x6F1E90D0, lambda r, ab: (st["disp"].append(("use_imm", r.r32(ab), r.r32(ab + 4), r.r32(ab + 8), r.r32(ab + 12))) or (0, 1)))
    rig.hook(0x6F1E94B0, lambda r, ab: (st["disp"].append(("use_pt", r.r32(ab), r.r32(ab + 4), r.r32(ab + 8), r.r32(ab + 12), r.r32(ab + 16), r.r32(ab + 20))) or (0, 1)))
    rig.hook(0x6F1E9710, lambda r, ab: (st["disp"].append(("use_tgt", r.r32(ab), r.r32(ab + 4), r.r32(ab + 8), r.r32(ab + 12), r.r32(ab + 16))) or (0, 1)))

    px, py = rig.alloc(4), rig.alloc(4)
    chk("Q2-DROP-PT-OK", rig.call(0x6F1FAC20, (0x100, 0x200, px, py)) == 1 and st["disp"][-1] == ("drop_pt", 0x100, 0xD0021, px, py, 0x200), "order=0xd0021")
    chk("Q2-DROP-SLOT-BOUNDS",
        (rig.call(0x6F1FAC80, (0x100, 0x200, 0xFFFFFFFF)), rig.call(0x6F1FAC80, (0x100, 0x200, 6))) == (0, 0),
        "slot=-1 and slot=6 rejected")
    chk("Q2-DROP-SLOT-0-5",
        rig.call(0x6F1FAC80, (0x100, 0x200, 0)) == 1 and st["disp"][-1] == ("drop_slot", 0x100, 0xD0022, 0x200) and
        rig.call(0x6F1FAC80, (0x100, 0x200, 5)) == 1 and st["disp"][-1] == ("drop_slot", 0x100, 0xD0027, 0x200),
        "slot 0->0xd0022, slot 5->0xd0027")
    chk("Q2-DROP-TGT-NILW", rig.call(0x6F1FACF0, (0x100, 0x200, 0)) == 0, "nil widget -> 0")
    chk("Q2-DROP-TGT-OK", rig.call(0x6F1FACF0, (0x100, 0x200, 0x300)) == 1 and st["disp"][-1] == ("drop_tgt", 0x100, 0xD0021, 0x300, 0x200), "order=0xd0021")

    chk("Q2-USE-IMM-OK", rig.call(0x6F1FB430, (0x100, 0x200)) == 1 and st["disp"][-1] == ("use_imm", U, 4, IT2, 0xD0029), "UnitUseItem -> 0x6f1e90d0")
    chk("Q2-USE-PT-OK", rig.call(0x6F1FB4A0, (0x100, 0x200, px, py)) == 1 and st["disp"][-1] == ("use_pt", U, 4, IT2, 0xD0029, px, py), "UnitUseItemPoint -> 0x6f1e94b0")
    chk("Q2-USE-TGT-NILW", rig.call(0x6F1FB510, (0x100, 0x200, 0)) == 0, "UnitUseItemTarget nil widget -> 0")
    chk("Q2-USE-TGT-OK", rig.call(0x6F1FB510, (0x100, 0x200, 0x300)) == 1 and st["disp"][-1] == ("use_tgt", U, 4, IT2, 0xD0029, WGT), "UnitUseItemTarget -> 0x6f1e9710")

    st["has_item"] = 0
    chk("Q2-NOT-OWNED-ALL6",
        (rig.call(0x6F1FAC20, (0x100, 0x200, px, py)),
         rig.call(0x6F1FAC80, (0x100, 0x200, 0)),
         rig.call(0x6F1FACF0, (0x100, 0x200, 0x300)),
         rig.call(0x6F1FB430, (0x100, 0x200)),
         rig.call(0x6F1FB4A0, (0x100, 0x200, px, py)),
         rig.call(0x6F1FB510, (0x100, 0x200, 0x300))) == (0, 0, 0, 0, 0, 0),
        "all 6 return 0 when Unit_HasItem == 0")

    # 2c. DropTarget fallback dispatcher 0x6f1e91f0 (real bytes: target gate fail -> point gate fallback!)
    rig_d = EmuRig(dll_path)
    DU = rig_d.alloc(0x80); DU_VT = rig_d.alloc(0x100)
    DW = rig_d.alloc(0x80); DW_VT = rig_d.alloc(0x100)
    DI = rig_d.alloc(0x80); DPOS = rig_d.alloc(0x20)
    rig_d.w32(DU_VT + 0x64, rig_d.make_stub(lambda r, _ab: (0, 2)))
    rig_d.w32(DU_VT + 0xB8, rig_d.make_stub(lambda r, _ab: (0, DPOS)))
    rig_d.w32(DW_VT + 0xB8, rig_d.make_stub(lambda r, _ab: (0, DPOS)))
    rig_d.w32(DU, DU_VT); rig_d.w32(DW, DW_VT)
    dst = {"tgt_gate": 0, "pt_gate": 0, "orders": []}
    rig_d.hook(0x6F1D1550, lambda r, _ab: (0, DU))
    rig_d.hook(0x6F1D17D0, lambda r, _ab: (0, DW if r.reg(xr.UC_X86_REG_ECX) == 0x300 else DI))
    rig_d.hook(0x6F680780, lambda r, _ab: (5, dst["tgt_gate"]))
    rig_d.hook(0x6F6806D0, lambda r, _ab: (6, dst["pt_gate"]))
    def stub_pos_d(r, ab):
        o = r.r32(ab); r.wf(o, 11.0); r.wf(o + 4, 22.0); r.wf(o + 8, 0.0); return (1, o)
    rig_d.hook(0x6F03B720, stub_pos_d)
    rig_d.hook(0x6F67E540, lambda r, ab: (
        dst["orders"].append((r.reg(xr.UC_X86_REG_ECX), r.r32(ab + 4), r.r32(ab + 8), u2f(r.r32(r.r32(ab + 12))), u2f(r.r32(r.r32(ab + 16))))) or (9, 0xABCD)
    ))
    rig_d.hook(0x6F662BF0, lambda r, _ab: (1, 0))

    chk("Q2-DROPTGT-DIRECT", rig_d.call(0x6F1E91F0, (0x100, 0xD0021, 0x300, 0x200)) == 1 and dst["orders"][-1] == (0xD0021, DW, DI, 11.0, 22.0), "target gate 0 -> direct target order")
    dst["tgt_gate"] = 0x55; dst["pt_gate"] = 0xDC
    chk("Q2-DROPTGT-FALLBACK-PT", rig_d.call(0x6F1E91F0, (0x100, 0xD0021, 0x300, 0x200)) == 1 and dst["orders"][-1] == (0xD0021, 0, DI, 11.0, 22.0), "target gate fail -> fallback pt gate(0xdc) target=0")
    dst["tgt_gate"] = 0x55; dst["pt_gate"] = 0x55
    chk("Q2-DROPTGT-BOTH-FAIL", rig_d.call(0x6F1E91F0, (0x100, 0xD0021, 0x300, 0x200)) == 0, "both gates fail -> 0")

    # 2d. DropPoint dispatcher 0x6f1e9140 (real bytes: gate 0 / 0xdc pass, other -> 0)
    dpx, dpy = rig_d.alloc(4), rig_d.alloc(4)
    rig_d.wf(dpx, 33.0); rig_d.wf(dpy, 44.0)
    dst["pt_gate"] = 0
    chk("Q2-DROPPT-DISP-0", rig_d.call(0x6F1E9140, (0x100, 0xD0021, dpx, dpy, 0x200)) == 1 and dst["orders"][-1] == (0xD0021, 0, DI, 33.0, 44.0), "0x6f1e9140 gate=0 -> 1")
    dst["pt_gate"] = 0xDC
    chk("Q2-DROPPT-DISP-DC", rig_d.call(0x6F1E9140, (0x100, 0xD0021, dpx, dpy, 0x200)) == 1, "0x6f1e9140 gate=0xdc -> 1")
    dst["pt_gate"] = 0x55
    chk("Q2-DROPPT-DISP-FAIL", rig_d.call(0x6F1E9140, (0x100, 0xD0021, dpx, dpy, 0x200)) == 0, "0x6f1e9140 gate=0x55 -> 0")


def main():
    write_mode = "--write" in sys.argv
    game_sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    exe_sha = hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest()

    lines = []
    checks = []

    def chk(tag, cond, detail):
        checks.append((tag, bool(cond), detail))
        st = "PASS" if cond else "FAIL"
        lines.append(f"[{st}] {tag}: {detail}")

    lines.append("# E-0309 增补五（ITEM2-EV）uc_emu32 真字节对拍摘要")
    lines.append(f"Game.dll sha256: {game_sha}")
    lines.append(f"War3.exe sha256: {exe_sha}")
    chk("BIN-GAME", game_sha == EXPECTED_GAME_SHA256, f"sha256={game_sha}")
    chk("BIN-EXE", exe_sha == EXPECTED_EXE_SHA256, f"sha256={exe_sha}")

    run_q1_cores(GAME_DLL, chk, lines)
    run_q1_wrappers(GAME_DLL, chk, lines)
    run_q2(GAME_DLL, chk, lines)
    run_q3(GAME_DLL, chk, lines)
    run_q4(GAME_DLL, chk, lines)
    run_q5(GAME_DLL, chk, lines)

    passed = sum(1 for _, ok, _ in checks if ok)
    total = len(checks)
    lines.append(f"\n# TOTAL: {passed}/{total} PASS")

    out_text = "\n".join(lines) + "\n"
    out_sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    print(f"probe_e0309_item2_emu: {passed}/{total} PASS, sha256={out_sha}")

    if passed != total:
        for tag, ok, detail in checks:
            if not ok:
                print(f"  [FAIL] {tag}: {detail}")
        if write_mode:
            print("ERROR: --write refused due to failing checks", file=sys.stderr)
        sys.exit(1)

    if write_mode:
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(out_text)
        print(f"Wrote {SUMMARY_OUT}")


if __name__ == "__main__":
    main()
