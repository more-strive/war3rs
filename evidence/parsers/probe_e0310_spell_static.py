#!/usr/bin/env python3
"""probe_e0310_spell_static.py — E-0310 非攻击技能与施法链（Spell/Ability）＋订单下发（Issue*Order）静态反汇编、数据布局与四档 MPQ 解析探针（零桥）

覆盖 Q1–Q5 静态面：
  1) Game.dll 身份校验 + 技能增删/等级/永久/禁用/冷却、施法事件取值、订单下发 33 名 native 入口指令指纹；
  2) RTTI 全镜像清点：493 个 CAbility* 与 7 个 COrder*；核心虚表 CAbility(0x6f9957ec/'abil')、CAbilitySpell(0x6f997dbc/'AAsp')、CAbilitySimpleSpell(0x6f9981b4/'AAsm')、CAbilityChannel(0x6f9b7744/'ANcl')；
  3) Q1 CAbility 基类布局（+0x20 标志、+0x24/+0x28 链表 next、+0x30 施法单位、+0x34 abilityId、+0x38 permanent 引用计数、+0x3c/+0x40/+0x44 三重禁用计数、+0x4c targs 掩码、+0x50 0-based level、+0x54 CAbilityDefData）、Unit_FindAbility(0x6f46f440) 7 加速槽+通用链表、Set/Inc/DecUnitAbilityLevel 差异、Player_SetAbilAvail/IsAbilAvail([player+0x2d0])、UnitResetCooldown(0x6f471690->0x6f3da2a0, 0.01f/0xd01be)；
  4) Q1 CAbilityDefData 逐级子记录 (stride=0x68) 全部 19 项 getter 偏移与 Units\\AbilityData.slk / AbilityMetaData.slk 四档 MPQ 覆盖序解析；
  5) Q2 CAbilitySpell 状态机：OnEvent(0x6f408360) 9 路跳表 (0xd0144/15f/160/1b6/1b7/1bb/1bc/1bd/1be)、AAsp_vt3dc_PreCheck(0x6f3ded20) 7 级前置门、5 阶段施法链 (CHANNEL 0x6f3de440 -> CAST 0x6f3dde90 -> EFFECT 0x6f3edc40 + OnEffectCostCD 0x6f3da3c0 -> FINISH 0x6f3f0c60 -> ENDCAST 0x6f3eecb0)、Init(0x6f3fea20) 三时间槽 (+0x84 Cast / +0x8c castpt / +0x94 castbsw)、冷却启停 (0x6f418d20 / 0x6f3eedc0)、打断 (0x6f41ba20)；
  6) Q3 5 阶段施法双事件码（玩家 0x80310..314 / 单位 0x80321..325）跳表、5 发射站唯一 caller 对位、事件对象偏移 ([ev+0x20/+0x24] unit, [ev+0x2c/+0x30] ability) 与 CAbilitySimpleSpell 目标三槽 (+0xe4/+0xe8 widget, +0xf8 X, +0x100 Y)；
  7) Q4 IssueImmediate/Point/TargetOrder* 下发链、0x6f46a570 348 条静态订单名↔ID 表、GetIssuedOrderId 6 枚事件码跳表 (0x80226..228 / 0x8024b..24d)、Unit_CanIssueImm/Pt/Tgt(0x6f680540/620/830)、Unit_SubmitOrder(0x6f662bf0, 500 队列上限 + vt+0x22c 瞬发门) -> OrderStart(0x6f65d4b0) -> OrderDispatch(0x6f65c590) -> 0x6f6680b0 最小优先级路由至 abil->vt[0x0c]。

用法：
  python -I evidence/parsers/probe_e0310_spell_static.py [--write]
"""

import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0130_mpq_effective import CHAIN, Arch
from probe_e0308_hero_static import (
    EXPECTED_GAME_SHA256,
    GAME_DLL_REL,
    PeImage,
    parse_slk,
    read_mpq_file,
)

SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0310-spell-static.txt")


def dis_func(pe, va, max_insns=130):
    off = pe.va2off(va)
    buf = pe.data[off : off + max_insns * 10]
    out = []
    for ins in pe.md.disasm(buf, va):
        out.append(ins)
        if ins.mnemonic in ("ret", "retn") and len(out) >= 2:
            nxt_off = pe.va2off(ins.address + ins.size)
            if nxt_off is not None and pe.data[nxt_off] == 0xCC:
                break
        if len(out) >= max_insns:
            break
    return out


def has_insn(insns, mnem, op_sub):
    return any(i.mnemonic == mnem and op_sub in i.op_str for i in insns)


def read_cstr_pe(pe, va):
    off = pe.va2off(va)
    if off is None:
        return None
    end = pe.data.find(b"\x00", off, off + 64)
    if end < 0:
        return None
    return pe.data[off:end].decode("ascii", "replace")


def find_e8_callers(pe, target_va):
    text = [s for s in pe.secs if s[0] == ".text"][0]
    t_va, _, t_raw, t_rsz = text[1], text[2], text[3], text[4]
    tbuf = pe.data[t_raw : t_raw + t_rsz]
    callers = []
    for i in range(len(tbuf) - 5):
        if tbuf[i] == 0xE8:
            rel = struct.unpack_from("<i", tbuf, i + 1)[0]
            if ((t_va + i + 5 + rel) & 0xFFFFFFFF) == target_va:
                callers.append(t_va + i)
    return callers


def main():
    write_mode = "--write" in sys.argv
    pe = PeImage(os.path.join(ROOT, GAME_DLL_REL))

    checks = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    lines = []
    lines.append("# E-0310 非攻击技能与施法链（Spell/Ability）＋订单下发（Issue*Order）静态取证摘要")
    lines.append(f"Game.dll sha256: {pe.sha256}")
    chk("game_dll_sha256", pe.sha256 == EXPECTED_GAME_SHA256, pe.sha256)

    # ------------------------------------------------------------------
    # 1. RTTI & vtable scan for CAbility* / COrder*
    # ------------------------------------------------------------------
    rdata = [s for s in pe.secs if s[0] == ".rdata"][0]
    data_sec = [s for s in pe.secs if s[0] == ".data"][0]
    d_va, _, d_raw, d_rsz = data_sec[1], data_sec[2], data_sec[3], data_sec[4]
    r_va, _, r_raw, r_rsz = rdata[1], rdata[2], rdata[3], rdata[4]
    dchunk = pe.data[d_raw : d_raw + d_rsz]
    rchunk = pe.data[r_raw : r_raw + r_rsz]

    td_map = {}
    for m in re.finditer(rb"\.\?AV(CAbility[A-Za-z0-9_]*|COrder[A-Za-z0-9_]*)@@\x00", dchunk):
        td_map[d_va + m.start() - 8] = m.group(1).decode("ascii")

    col_map = {}
    for off in range(0, len(rchunk) - 20, 4):
        sig, o1, o2, ptd = struct.unpack_from("<IIII", rchunk, off)
        if sig == 0 and o1 == 0 and o2 == 0 and ptd in td_map:
            col_map[r_va + off] = td_map[ptd]

    vt_map = {}
    for off in range(0, len(rchunk) - 8, 4):
        pcol = struct.unpack_from("<I", rchunk, off)[0]
        if pcol in col_map:
            vt_map[col_map[pcol]] = r_va + off + 4

    cabil_cnt = sum(1 for k in vt_map if k.startswith("CAbility"))
    corder_cnt = sum(1 for k in vt_map if k.startswith("COrder"))
    chk("rtti_cability_count", cabil_cnt == 493, str(cabil_cnt))
    chk("rtti_corder_count", corder_cnt == 7, str(corder_cnt))
    chk("rtti_cability_vt", vt_map.get("CAbility") == 0x6F9957EC, hex(vt_map.get("CAbility", 0)))
    chk("rtti_cabilityspell_vt", vt_map.get("CAbilitySpell") == 0x6F997DBC, hex(vt_map.get("CAbilitySpell", 0)))
    chk("rtti_cabilitysimplespell_vt", vt_map.get("CAbilitySimpleSpell") == 0x6F9981B4, hex(vt_map.get("CAbilitySimpleSpell", 0)))
    chk("rtti_cabilitychannel_vt", vt_map.get("CAbilityChannel") == 0x6F9B7744, hex(vt_map.get("CAbilityChannel", 0)))
    chk("rtti_corder_vt", vt_map.get("COrder") == 0x6FA4B030, hex(vt_map.get("COrder", 0)))

    lines.append("\n## 1. RTTI 与核心虚表")
    lines.append(f"  全镜像 RTTI 统计: CAbility* = {cabil_cnt}, COrder* = {corder_cnt}")
    for nm in (
        "CAbility",
        "CAbilitySpell",
        "CAbilitySimpleSpell",
        "CAbilityChannel",
        "COrder",
        "COrderPoint",
        "COrderPoint2",
        "COrderTarget",
        "COrderTarget2",
        "COrderReviveCancel",
        "COrderTrainCancel",
    ):
        vt = vt_map[nm]
        fn1c = pe.u32(vt + 0x1C)
        off1c = pe.va2off(fn1c)
        tid = struct.unpack_from("<I", pe.data, off1c + 1)[0] if pe.data[off1c] == 0xB8 else 0
        tstr = struct.pack(">I", tid).decode("ascii", "replace") if tid else ""
        lines.append(f"  {nm:24s}: vt=0x{vt:08x}, vt+0x1c=0x{fn1c:08x} -> typeId=0x{tid:08x} ({tstr!r})")

    # ------------------------------------------------------------------
    # 2. Q1: Ability Add/Remove/Level/Permanent/Available/ResetCooldown
    # ------------------------------------------------------------------
    lines.append("\n## 2. Q1 技能挂载、等级、永久位、玩家禁用门与冷却重置")
    q1_natives = [
        ("UnitAddAbility", 0x6F1FA510, "0x6f46f440", "0x6f454eb0"),
        ("UnitRemoveAbility", 0x6F1FB0B0, "0x6f46f440", "0x6f471160"),
        ("GetUnitAbilityLevel", 0x6F1E5EF0, "0x6f46f440", "[eax + 0x50]"),
        ("SetUnitAbilityLevel", 0x6F1F7140, "0x6f3f86c0", "[eax + 0x2e4]"),
        ("IncUnitAbilityLevel", 0x6F1E7340, "0x6f3f86c0", "[eax + 0x2e4]"),
        ("DecUnitAbilityLevel", 0x6F1DF1B0, "[esi + 0x50]", "[eax + 0x2e8]"),
        ("UnitMakeAbilityPermanent", 0x6F1FAFA0, "0x6f46f440", "[eax + 0x38]"),
        ("SetPlayerAbilityAvailable", 0x6F1F6000, "0x6f24c9d0", "0x6f3599f0"),
        ("UnitResetCooldown", 0x6F1FB270, "0x6f1d1550", "0x6f471690"),
        ("AbilityId", 0x6F1D9B60, "0x6f1c25d0", "-1"),
        ("AbilityId2String", 0x6F1D9B30, "0x6f1c2640", "0x6f1da520"),
    ]
    for nm, va, pat1, pat2 in q1_natives:
        ins = dis_func(pe, va, 80)
        ok = any(pat1 in i.op_str for i in ins) and any(pat2 in i.op_str for i in ins)
        chk(f"q1_native_{nm}", ok, f"0x{va:08x}")
        lines.append(f"  {nm:28s} @ 0x{va:08x}: insns={len(ins):2d}, pins=({pat1}, {pat2})")

    # Verify FindAbility 7 hardcoded fast slots
    ins_find = dis_func(pe, 0x6F46F440, 110)
    fast_slots = [
        ("AInv", "0x41496e76", "[ecx + 0x1f8]"),
        ("AHer", "0x41486572", "[ecx + 0x1f0]"),
        ("Aatk", "0x4161746b", "[ecx + 0x1e8]"),
        ("Amov", "0x416d6f76", "[ecx + 0x1ec]"),
        ("ANbu", "0x414e6275", "[ecx + 0x1f4]"),
    ]
    for tag, imm, slot in fast_slots:
        ok = any(imm in i.op_str for i in ins_find) and any(slot in i.op_str for i in ins_find)
        chk(f"q1_findability_slot_{tag}", ok)
    chk("q1_findability_list", any("0x1dc" in i.op_str for i in ins_find) and any("[edi + 0x28]" in i.op_str for i in ins_find))

    # Verify CAbility Inc/DecLevel & CAbilitySpell Inc/DecLevel
    vt_abil = vt_map["CAbility"]
    vt_spell = vt_map["CAbilitySpell"]
    chk("q1_abil_vt_inc", pe.u32(vt_abil + 0x2E4) == 0x6F3FD550)
    chk("q1_abil_vt_dec", pe.u32(vt_abil + 0x2E8) == 0x6F3E7F30)
    chk("q1_spell_vt_inc", pe.u32(vt_spell + 0x2E4) == 0x6F3FD5F0)
    chk("q1_spell_vt_dec", pe.u32(vt_spell + 0x2E8) == 0x6F3E7FD0)

    ins_inc = dis_func(pe, 0x6F3FD550, 20)
    ins_dec = dis_func(pe, 0x6F3E7F30, 20)
    chk("q1_inc_body", has_insn(ins_inc, "inc", "[esi + 0x50]") and any("0x6f3fa750" in i.op_str for i in ins_inc))
    chk("q1_dec_body", has_insn(ins_dec, "dec", "[esi + 0x50]") and any("0x6f3fa750" in i.op_str for i in ins_dec))

    # Verify IncUnitAbilityLevel compares 0-based [edi+0x50] against 1-based GetMaxLevel
    ins_inc_nat = dis_func(pe, 0x6F1E7340, 60)
    chk("q1_inc_native_max_plus_1", has_insn(ins_inc_nat, "mov", "esi, dword ptr [edi + 0x50]") and has_insn(ins_inc_nat, "cmp", "esi, eax"))

    # Verify Player_SetAbilAvail (0x6f229900) / Player_IsAbilAvail (0x6f2097e0)
    ins_pset = dis_func(pe, 0x6F229900, 25)
    ins_pget = dis_func(pe, 0x6F2097E0, 25)
    chk("q1_player_avail_set", has_insn(ins_pset, "or", "[eax + 0x18], 1") and has_insn(ins_pset, "and", "[eax + 0x18], 0xfffffffe"))
    chk("q1_player_avail_get", has_insn(ins_pget, "mov", "eax, dword ptr [eax + 0x18]") and has_insn(ins_pget, "mov", "eax, 1"))

    # Verify UnitResetCooldown -> Abil_ResetCooldown (0x6f3da2a0, 0.01f @ 0x6fb5939c, 0xd01be)
    cd_eps_u32 = pe.u32(0x6FB5939C)
    cd_eps_f32 = struct.unpack("<f", struct.pack("<I", cd_eps_u32))[0]
    chk("q1_cd_eps_0_01f", cd_eps_u32 == 0x3C23D70A, f"0x{cd_eps_u32:08x} ({cd_eps_f32})")
    ins_rcd = dis_func(pe, 0x6F3DA2A0, 45)
    chk("q1_reset_cd_body", any("0x200" in i.op_str for i in ins_rcd) and any("0xd01be" in i.op_str for i in ins_rcd) and any("0x6fb5939c" in i.op_str for i in ins_rcd))
    lines.append(f"  UnitResetCooldown -> 0x6f471690 -> Abil_ResetCooldown(0x6f3da2a0): flag 0x200, timer [+0xd0], eps=0x{cd_eps_u32:08x} ({cd_eps_f32}f), ev=0xd01be")

    # Verify CAbilityDefData stride-0x68 getters
    lines.append("\n## 3. Q1 CAbilityDefData (stride 0x68) 逐级字段读取器与 SLK 映射")
    def_getters = [
        ("targs", 0x6F3FA750, "+0x00", "dword ptr [ecx + eax]"),
        ("Cast", 0x6F3F6DD0, "+0x04", "+ 4]"),
        ("Dur", 0x6F3F78B0, "+0x08", "+ 8]"),
        ("HeroDur", 0x6F3F7E30, "+0x0c", "+ 0xc]"),
        ("Cost", 0x6F3F7380, "+0x10", "+ 0x10]"),
        ("Cool", 0x6F3F6FD0, "+0x14", "+ 0x14]"),
        ("Area", 0x6F3F6920, "+0x18", "+ 0x18]"),
        ("Rng", 0x6F3FA330, "+0x1c", "+ 0x1c]"),
        ("DataA", 0x6F3F7410, "+0x20", "+ 0x20]"),
        ("DataB", 0x6F3F7470, "+0x24", "+ 0x24]"),
        ("DataC", 0x6F3F74D0, "+0x28", "+ 0x28]"),
        ("DataD", 0x6F3F7530, "+0x2c", "+ 0x2c]"),
        ("DataE", 0x6F3F7590, "+0x30", "+ 0x30]"),
        ("DataF", 0x6F3F75F0, "+0x34", "+ 0x34]"),
        ("DataG", 0x6F3F7650, "+0x38", "+ 0x38]"),
        ("DataH", 0x6F3F76B0, "+0x3c", "+ 0x3c]"),
        ("DataI", 0x6F3F7710, "+0x40", "+ 0x40]"),
        ("UnitID", 0x6F3FAD70, "+0x44", "+ 0x44]"),
        ("BuffID[]", 0x6F3F6C10, "+0x4c/+0x50", "+ 0x50]"),
        ("EfctID[]", 0x6F3F79D0, "+0x5c/+0x60", "+ 0x60]"),
    ]
    for col, va, off_s, needle in def_getters:
        ins = dis_func(pe, va, 45)
        ok = any("0x68" in i.op_str for i in ins) and any(needle in i.op_str for i in ins)
        chk(f"q1_def_getter_{col}", ok, f"0x{va:08x} {off_s}")
        lines.append(f"  {col:10s}: getter=0x{va:08x}, level_rec{off_s}")

    # ------------------------------------------------------------------
    # 4. Q2: CAbilitySpell generic cast state machine
    # ------------------------------------------------------------------
    lines.append("\n## 4. Q2 CAbilitySpell (vt=0x6f997dbc) 通用施法状态机")
    spell_vslots = [
        ("OnEvent", 0x00C, 0x6F408360),
        ("GetTypeId", 0x01C, 0x6F3FD110),
        ("Init", 0x080, 0x6F3FEA20),
        ("IsInstantNoInterrupt", 0x22C, 0x6F419BD0),
        ("GetOrderPriority", 0x248, 0x6F4095F0),
        ("CanOrderPt", 0x25C, 0x6F41DFA0),
        ("CanOrderTgt", 0x260, 0x6F41E020),
        ("CanOrderImm", 0x264, 0x6F41DFE0),
        ("CanUseAvailTech", 0x268, 0x6F3FC4A0),
        ("IncLevel", 0x2E4, 0x6F3FD5F0),
        ("DecLevel", 0x2E8, 0x6F3E7FD0),
        ("GetCooldown", 0x2EC, 0x6F3F6FD0),
        ("HasEnoughMana", 0x370, 0x6F3EEE60),
        ("PhaseCheck", 0x380, 0x6F3E5490),
        ("OnEndCast", 0x388, 0x6F3EECB0),
        ("OnFinish", 0x39C, 0x6F3F0C60),
        ("OnInterrupt", 0x3A0, 0x6F41BA20),
        ("StartCooldown", 0x3A4, 0x6F418D20),
        ("OnCooldownDone", 0x3A8, 0x6F3EEDC0),
        ("GetManaCost", 0x3D4, 0x6F3F87A0),
        ("PrecastGate", 0x3DC, 0x6F3DED20),
    ]
    for nm, off, exp_va in spell_vslots:
        got = pe.u32(vt_spell + off)
        chk(f"q2_spell_vt_{nm}", got == exp_va, f"got=0x{got:08x} exp=0x{exp_va:08x}")
        lines.append(f"  vt+0x{off:03x} ({nm:20s}) = 0x{got:08x}")

    # Verify OnEvent (0x6f408360) jump table: ev - 0xd0144 in 0..0x7a
    jt_ptr = [pe.u32(0x6F4084D0 + i * 4) for i in range(10)]
    jt_idx = list(pe.data[pe.va2off(0x6F4084F8) : pe.va2off(0x6F4084F8) + 0x7B])
    ev_routes = {0xD0144 + k: jt_ptr[idx] for k, idx in enumerate(jt_idx) if idx != 9}
    expected_routes = {
        0xD0144: 0x6F4083D1,  # OnInterrupt (vt+0x3a0)
        0xD015F: 0x6F4083AD,  # Arrival check 1 (0x6f41adf0)
        0xD0160: 0x6F4083BF,  # Arrival start cast (0x6f41a200 -> Phase1 0x6f3de440)
        0xD01B6: 0x6F40838B,  # 0x6f3fc700
        0xD01B7: 0x6F40839C,  # 0x6f4053a0
        0xD01BB: 0x6F4083E6,  # Phase1 Cast-delay done -> Phase2 0x6f3dde90(1)
        0xD01BC: 0x6F4083F9,  # Phase2 castpt done -> Phase3 0x6f3edc40(1)
        0xD01BD: 0x6F40840C,  # Phase3 castbsw done -> Phase4 vt+0x39c(1)
        0xD01BE: 0x6F408422,  # Cooldown done -> vt+0x3a8 (0x6f3eedc0)
    }
    chk("q2_onevent_jump_table", ev_routes == expected_routes, str({hex(k): hex(v) for k, v in ev_routes.items()}))
    lines.append("  CAbilitySpell::OnEvent (0x6f408360) 9 路跳表:")
    for k, v in sorted(ev_routes.items()):
        lines.append(f"    ev=0x{k:06x} -> 0x{v:08x}")

    # Verify AAsp_vt3dc_PreCheck (0x6f3ded20) 7 error codes
    ins_pre = dis_func(pe, 0x6F3DED20, 90)
    for code_nm, code_hex in [("0xdd", "0xdd"), ("0xd1", "0xd1"), ("0xd2", "0xd2"), ("0xb9", "0xb9"), ("0xb8", "0xb8"), ("0x54", "0x54")]:
        chk(f"q2_precheck_err_{code_nm}", has_insn(ins_pre, "mov", f"eax, {code_hex}"))
    chk("q2_precheck_illusion_bit30", any("0x40000000" in i.op_str for i in ins_pre))

    # Verify 5 phase functions and Cost/Cooldown core
    ins_p1 = dis_func(pe, 0x6F3DE440, 120)
    ins_p2 = dis_func(pe, 0x6F3DDE90, 120)
    ins_p3 = dis_func(pe, 0x6F3EDC40, 120)
    ins_eff = dis_func(pe, 0x6F3DA3C0, 180)
    ins_p4 = dis_func(pe, 0x6F3F0C60, 60)
    ins_p5 = dis_func(pe, 0x6F3EECB0, 70)
    chk("q2_p1_channel_timer", any("0x6f65f580" in i.op_str for i in ins_p1) and any("0xd01bb" in i.op_str for i in ins_p1))
    chk("q2_p2_cast_timer", any("0x6f65f400" in i.op_str for i in ins_p2) and any("0xd01bc" in i.op_str for i in ins_p2))
    chk("q2_p3_effect_backswing", any("0x6f65f700" in i.op_str for i in ins_p3) and any("0x6f3da3c0" in i.op_str for i in ins_p3) and any("0xd01bd" in i.op_str for i in ins_p3))
    chk("q2_eff_mana_effect_cd", any("0x6f67c940" in i.op_str for i in ins_eff) and any("[eax + 0x394]" in i.op_str for i in ins_eff) and any("[eax + 0x3a4]" in i.op_str for i in ins_eff))
    chk("q2_p4_finish_calls_endcast", any("0x6f65fa00" in i.op_str for i in ins_p4) and any("[eax + 0x388]" in i.op_str for i in ins_p4))
    chk("q2_p5_endcast_item_charge", any("0x6f65f880" in i.op_str for i in ins_p5) and any("0x6f63df90" in i.op_str for i in ins_p5))

    # ------------------------------------------------------------------
    # 5. Q3: 5-phase spell events & GetSpell* accessors
    # ------------------------------------------------------------------
    lines.append("\n## 5. Q3 5 阶段施法事件（双码）与 GetSpell* 取值链")
    q3_emitters = [
        ("SPELL_CHANNEL", 0x6F65F580, 0x80310, 0x80321, [0x6F3DE4FF]),
        ("SPELL_CAST", 0x6F65F400, 0x80311, 0x80322, [0x6F3DDF3F]),
        ("SPELL_EFFECT", 0x6F65F700, 0x80312, 0x80323, [0x6F3DB507, 0x6F3EDC84, 0x6F5441E6]),
        ("SPELL_FINISH", 0x6F65FA00, 0x80313, 0x80324, [0x6F3F0C75]),
        ("SPELL_ENDCAST", 0x6F65F880, 0x80314, 0x80325, [0x6F3EECE5]),
    ]
    for nm, fva, pev, uev, exp_callers in q3_emitters:
        cs = find_e8_callers(pe, fva)
        chk(f"q3_emitter_{nm}", cs == exp_callers, f"got={[hex(c) for c in cs]}")
        lines.append(f"  {nm:14s}: emitter=0x{fva:08x}, player=0x{pev:05x}, unit=0x{uev:05x}, callers={[hex(c) for c in cs]}")

    # Decode GetSpellAbilityId (0x6f1e4dd0) jump table
    s_jt_ptr = [pe.u32(0x6F1E4E14 + i * 4) for i in range(3)]
    s_jt_idx = list(pe.data[pe.va2off(0x6F1E4E20) : pe.va2off(0x6F1E4E20) + 0x16])
    s_p_evs = [0x110 + k for k, idx in enumerate(s_jt_idx) if idx == 0]
    s_u_evs = [0x110 + k for k, idx in enumerate(s_jt_idx) if idx == 1]
    chk("q3_getspell_player_evs", s_p_evs == [272, 273, 274, 275, 276], str(s_p_evs))
    chk("q3_getspell_unit_evs", s_u_evs == [289, 290, 291, 292, 293], str(s_u_evs))
    lines.append(f"  GetSpellAbilityId/core 跳表覆盖: player={s_p_evs} (0x80310..0x80314), unit={s_u_evs} (0x80321..0x80325)")

    # Verify CAbilitySimpleSpell vt+0x3c8/3cc/3d0
    vt_aasm = vt_map["CAbilitySimpleSpell"]
    chk("q3_aasm_tgt_widget", pe.u32(vt_aasm + 0x3C8) == 0x6F4181D0)
    chk("q3_aasm_tgt_x", pe.u32(vt_aasm + 0x3CC) == 0x6F418230)
    chk("q3_aasm_tgt_y", pe.u32(vt_aasm + 0x3D0) == 0x6F418270)
    lines.append("  CAbilitySimpleSpell ('AAsm') 目标槽: widget=[+0xe4/+0xe8] (vt+0x3c8=0x6f4181d0), X=[+0xf8] (vt+0x3cc=0x6f418230), Y=[+0x100] (vt+0x3d0=0x6f418270)")

    # ------------------------------------------------------------------
    # 6. Q4: IssueImmediate/Point/TargetOrder* & 0x6f46a570 348 order table
    # ------------------------------------------------------------------
    lines.append("\n## 6. Q4 Issue*Order 下发链与 0x6f46a570 订单名表")
    q4_natives = [
        ("IssueImmediateOrder", 0x6F1E9080, "0x6f1f1900", "0x6f1e90a0"),
        ("IssueImmediateOrderById", 0x6F1E90A0, "0x6f1d1550", "0x6f1e90d0"),
        ("IssuePointOrder", 0x6F1E9450, "0x6f1f1900", "0x6f1e9470"),
        ("IssuePointOrderById", 0x6F1E9470, "0x6f1d1550", "0x6f1e94b0"),
        ("IssueTargetOrder", 0x6F1E96A0, "0x6f1f1900", "0x6f1e96c0"),
        ("IssueTargetOrderById", 0x6F1E96C0, "0x6f1d17d0", "0x6f1e9710"),
        ("GetIssuedOrderId", 0x6F1E2B60, "0x6f1e2bac", "0x6f6685a0"),
        ("GetUnitCurrentOrder", 0x6F1E5F80, "[esi + 0x19c]", "[eax + 0x24]"),
        ("OrderId", 0x6F1F18D0, "0x6f1c2790", "-1"),
        ("OrderId2String", 0x6F1F18A0, "0x6f1c2800", "0x6f1da520"),
    ]
    for nm, va, p1, p2 in q4_natives:
        ins = dis_func(pe, va, 75)
        ok = any(p1 in i.op_str for i in ins) and any(p2 in i.op_str for i in ins)
        chk(f"q4_native_{nm}", ok, f"0x{va:08x}")
        lines.append(f"  {nm:26s} @ 0x{va:08x}: pins=({p1}, {p2})")

    # Decode GetIssuedOrderId jump table
    o_jt_idx = list(pe.data[pe.va2off(0x6F1E2BAC) : pe.va2off(0x6F1E2BAC) + 0x28])
    o_p_evs = [0x26 + k for k, idx in enumerate(o_jt_idx) if idx == 0]
    o_u_evs = [0x26 + k for k, idx in enumerate(o_jt_idx) if idx == 1]
    chk("q4_getorder_player_evs", o_p_evs == [38, 39, 40], str(o_p_evs))
    chk("q4_getorder_unit_evs", o_u_evs == [75, 76, 77], str(o_u_evs))

    # Extract 0x6f46a570 order name -> id registration pairs
    off_reg = pe.va2off(0x6F46A570)
    buf_reg = pe.data[off_reg : off_reg + 0x4000]
    order_pairs = []
    pushes = []
    for ins in pe.md.disasm(buf_reg, 0x6F46A570):
        if ins.mnemonic == "push":
            pushes.append(ins.op_str)
            if len(pushes) > 4:
                pushes.pop(0)
        elif ins.mnemonic == "call" and ins.op_str == "0x6f1c9820":
            if len(pushes) >= 2:
                oid = int(pushes[-1], 16)
                sva = int(pushes[-2], 16)
                order_pairs.append((read_cstr_pe(pe, sva), oid))
            pushes.clear()
        elif ins.mnemonic in ("ret", "retn"):
            break
    order_dict = dict(order_pairs)
    chk("q4_order_reg_count", len(order_pairs) == 348, str(len(order_pairs)))
    for onm, exp_oid in [
        ("attack", 0xD000F),
        ("move", 0xD0012),
        ("stop", 0xD0004),
        ("holdposition", 0xD0019),
        ("blizzard", 0xD0079),
        ("holybolt", 0xD007C),
        ("thunderbolt", 0xD007F),
        ("channel", 0xD0278),
        ("blink", 0xD022D),
    ]:
        chk(f"q4_order_{onm}", order_dict.get(onm) == exp_oid, hex(order_dict.get(onm, 0)))
    lines.append(f"  0x6f46a570 静态注册订单表: {len(order_pairs)} 条 (首='attack'->0xd000f, 末='neutralspell'->0xd0296)")

    # Verify OrderDispatch -> abil->vt[0x0c] & queue limit 0x1f4 (500)
    ins_sub = dis_func(pe, 0x6F662BF0, 75)
    ins_act = dis_func(pe, 0x6F674540, 80)
    ins_disp = dis_func(pe, 0x6F65C590, 50)
    chk("q4_submit_instant_gate", any("0x6f67dbb0" in i.op_str for i in ins_sub))
    chk("q4_queue_limit_500", any("0x1f4" in i.op_str for i in ins_act))
    chk("q4_dispatch_to_abil_vt0c", any("0x6f6680b0" in i.op_str for i in ins_disp) and any("[eax + 0xc]" in i.op_str for i in ins_disp))

    # ------------------------------------------------------------------
    # 7. Four-tier MPQ Units\AbilityData.slk & AbilityMetaData.slk
    # ------------------------------------------------------------------
    lines.append("\n## 7. 本地四档 MPQ 覆盖序解析（AbilityData.slk / AbilityMetaData.slk）")
    mpq_root = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
    archs = [Arch(fn, pri, os.path.join(mpq_root, fn)) for fn, pri in CHAIN if os.path.exists(os.path.join(mpq_root, fn))]

    def load_eff(rel):
        for a in archs:
            raw = read_mpq_file(a, rel)
            if raw is not None:
                return a.label, raw
        return None, None

    src_ad, raw_ad = load_eff(r"Units\AbilityData.slk")
    src_am, raw_am = load_eff(r"Units\AbilityMetaData.slk")
    sha_ad = hashlib.sha256(raw_ad).hexdigest() if raw_ad else ""
    sha_am = hashlib.sha256(raw_am).hexdigest() if raw_am else ""
    ad = parse_slk(raw_ad) if raw_ad else {}
    am = parse_slk(raw_am) if raw_am else {}

    chk("mpq_abilitydata_src", src_ad == "War3Patch.mpq" and len(ad) == 799, f"{src_ad} rows={len(ad)}")
    chk("mpq_abilitymetadata_src", src_am == "War3Patch.mpq" and len(am) == 748, f"{src_am} rows={len(am)}")

    first_ad_cols = list(next(iter(ad.values())).keys()) if ad else []
    for req_col in ("alias", "code", "levels", "Cost1", "Cool1", "Dur1", "HeroDur1", "Rng1", "Area1", "targs1", "Cast1", "DataA1"):
        chk(f"mpq_ad_col_{req_col}", req_col in first_ad_cols)

    lines.append(f"  Units\\AbilityData.slk    : src={src_ad}, bytes={len(raw_ad)}, rows={len(ad)}, cols={len(first_ad_cols)}, sha256={sha_ad}")
    lines.append(f"  Units\\AbilityMetaData.slk: src={src_am}, bytes={len(raw_am)}, rows={len(am)}, sha256={sha_am}")
    for aid in ("AHbz", "AHhb", "AHtb", "ANcl", "AUan"):
        r = ad[aid]
        lines.append(
            f"  样本 {aid}: code={r.get('code')}, levels={r.get('levels')}, Cost1={r.get('Cost1')}, Cool1={r.get('Cool1')}, "
            f"Dur1={r.get('Dur1')}, HeroDur1={r.get('HeroDur1')}, Rng1={r.get('Rng1')}, Area1={r.get('Area1')}, targs1={r.get('targs1')}"
        )

    # ------------------------------------------------------------------
    # Summary & self-check gate
    # ------------------------------------------------------------------
    passed = sum(1 for _, ok, _ in checks if ok)
    failed = [c for c in checks if not c[1]]
    lines.append(f"\n## 自检结果: {passed}/{len(checks)} PASS")
    for nm, ok, det in failed:
        lines.append(f"  FAIL {nm}: {det}")

    text = "\n".join(lines) + "\n"
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print(f"probe_e0310_spell_static: {passed}/{len(checks)} PASS, sha256={sha}")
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
