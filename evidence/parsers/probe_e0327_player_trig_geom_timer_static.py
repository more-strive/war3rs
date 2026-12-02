# -*- coding: utf-8 -*-
"""E-0327 静态取证探针：玩家 22/24 ＋ 触发器/条件/事件 32 ＋ 组/点/矩形/区域 25 ＋ 计时器/时间 8
＝ common.j 87 名（全表 89 名）native 全链静态对齐与指令钉（零桥 Capstone）。

用法：
  python -I evidence/parsers/probe_e0327_player_trig_geom_timer_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0327_player_trig_geom_timer_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0327_player_trig_geom_timer_static.py --check  # 校验盘面摘要字节一致

只读盘面 Game.dll 1.27.0.52240、War3Patch.mpq(Scripts\\common.j) 与 crates/war3/src/jass/native_table.rs，
零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach。
"""
import hashlib
import os
import re
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0319_cache_hashtable_static import read_common_j  # noqa: E402
from probe_e0324_doodad_audio_static import (  # noqa: E402
    GAME_DLL_SHA256,
    family as audit_family,
    load_pe,
    parse_native_table,
    r32,
    rf32,
    rstr,
    va2off,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "e0327-player-trig-geom-timer-static.txt")
EXPECTED_COMMON_J_SHA256 = "9cb04da1c75dd30025d96fec12b4302c2f6a1f1a8c864b66d6cf52c65ecde924"

# 四族机械缺口（与 native_coverage_audit_e0211.rs 2026-12-03 main=fbb9a143 实测完全一致）
PLAYER_24 = [
    "ForceEnumPlayersCounted",
    "ForcePlayerStartLocation",
    "GetFilterPlayer",
    "GetPlayerColor",
    "GetPlayerHandicap",
    "GetPlayerHandicapXP",
    "GetPlayerScore",
    "GetPlayerStartLocationX",   # 仅注册表，common.j 未声明
    "GetPlayerStartLocationY",   # 仅注册表，common.j 未声明
    "GetPlayerTaxRate",
    "GetPlayerTeam",
    "GetPlayers",
    "GetTournamentFinishNowPlayer",
    "GetWinningPlayer",
    "IsLocationMaskedToPlayer",
    "IsMaskedToPlayer",
    "IsPlayerAlly",
    "IsPlayerEnemy",
    "IsPlayerRacePrefSet",
    "SetPlayerHandicap",
    "SetPlayerHandicapXP",
    "SetPlayerName",
    "SetPlayerOnScoreScreen",
    "SetPlayerTaxRate",
]
PLAYER_ONLY_TABLE_2 = ["GetPlayerStartLocationX", "GetPlayerStartLocationY"]

TRIG_32 = [
    "CreateDefeatCondition",
    "DefeatConditionSetDescription",
    "DestroyBoolExpr",
    "DestroyCondition",
    "DestroyDefeatCondition",
    "DisableTrigger",
    "EnableTrigger",
    "GetEventDamage",
    "GetEventDamageSource",
    "GetEventDetectingPlayer",
    "GetEventGameState",
    "GetEventPlayerChatString",
    "GetEventPlayerChatStringMatched",
    "GetEventPlayerState",
    "GetEventTargetUnit",
    "GetEventUnitState",
    "GetTriggerEvalCount",
    "GetTriggerEventId",
    "GetTriggerExecCount",
    "GetTriggerWidget",
    "GetTriggeringRegion",
    "GetTriggeringTrigger",
    "IsTriggerEnabled",
    "IsTriggerWaitOnSleeps",
    "ResetTrigger",
    "TriggerClearConditions",
    "TriggerRemoveAction",
    "TriggerRemoveCondition",
    "TriggerSleepAction",
    "TriggerSyncReady",
    "TriggerSyncStart",
    "TriggerWaitOnSleeps",
]

GEOM_25 = [
    "CreateRegion",
    "DefineStartLocationLoc",
    "FirstOfGroup",
    "GetLocationZ",
    "GetRectCenterX",
    "GetRectCenterY",
    "GroupClear",
    "IsLocationInRegion",
    "IsPointInRegion",
    "MoveLocation",
    "MoveRectTo",
    "MoveRectToLoc",
    "RectFromLoc",
    "RegionAddCell",
    "RegionAddCellAtLoc",
    "RegionAddRect",
    "RegionClearCell",
    "RegionClearCellAtLoc",
    "RegionClearRect",
    "RemoveRegion",
    "SetBlightRect",
    "SetRect",
    "SetRectFromLoc",
    "VolumeGroupReset",          # 交叉引用 E-0324 D5
    "VolumeGroupSetVolume",      # 交叉引用 E-0324 D5
]

TIMER_8 = [
    "ResumeTimer",
    "SetUnitBlendTime",
    "SetUnitFacingTimed",
    "SetUnitTimeScale",
    "TimerGetRemaining",
    "TimerGetTimeout",
    "UnitApplyTimedLife",
    "UnitPauseTimedLife",
]

TARGET_FAMILIES = [
    ("玩家", PLAYER_24),
    ("触发器/条件/事件", TRIG_32),
    ("组/点/矩形/区域", GEOM_25),
    ("计时器/时间", TIMER_8),
]


def disasm_one(md, data, secs, va):
    off = va2off(secs, va)
    assert off is not None, f"VA 0x{va:08x} unmapped"
    ins = next(md.disasm(data[off : off + 16], va))
    return f"{ins.mnemonic} {ins.op_str}".strip()


def va_list_sha1(names, nt):
    h = hashlib.sha1()
    for n in names:
        va, sig, _ = nt[n]
        h.update(f"{n}|0x{va:08x}|{sig}\n".encode("utf-8"))
    return h.hexdigest()


def run():
    lines = []
    pass_cnt = 0
    fail_cnt = 0

    def emit(s=""):
        lines.append(s)

    def check(tag, cond, detail=""):
        nonlocal pass_cnt, fail_cnt
        if cond:
            pass_cnt += 1
            emit(f"  [PASS] {tag}" + (f" ({detail})" if detail else ""))
        else:
            fail_cnt += 1
            emit(f"  [FAIL] {tag}" + (f" ({detail})" if detail else ""))

    dll_path = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
    nt_path = os.path.join(ROOT, "crates", "war3", "src", "jass", "native_table.rs")

    data, base, secs = load_pe(dll_path)
    dll_sha = hashlib.sha256(data).hexdigest()
    cj_src, cj_bytes = read_common_j()
    cj_sha = hashlib.sha256(cj_bytes).hexdigest()
    cj_text = cj_bytes.decode("utf-8", "replace")
    cj_natives = set(re.findall(r"^\s*(?:constant\s+)?native\s+([A-Za-z0-9_]+)\s+takes\b", cj_text, re.M))
    nt = parse_native_table(nt_path)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    emit("=== E-0327 静态取证探针摘要（玩家 22/24 ＋ 触发器/条件/事件 32 ＋ 组/点/矩形/区域 25 ＋ 计时器/时间 8） ===")
    emit(f"Game.dll sha256 = {dll_sha} ({len(data)} B)")
    emit(f"common.j sha256 = {cj_sha} ({len(cj_bytes)} B, natives={len(cj_natives)})")
    emit(f"native_table.rs entries = {len(nt)}")
    check("ID.1 Game.dll SHA-256", dll_sha == GAME_DLL_SHA256)
    check("ID.2 common.j SHA-256", cj_sha == EXPECTED_COMMON_J_SHA256)
    check("ID.3 native_table len == 1291", len(nt) == 1291, str(len(nt)))

    # ---------------- Q1: 机械名表对齐 ----------------
    emit("\n--- Q1: 机械名表对齐与入口 VA SHA-1 ---")
    by_fam = {}
    for name, (va, sig, ai_only) in nt.items():
        by_fam.setdefault(audit_family(name, ai_only), []).append(name)
    for k in by_fam:
        by_fam[k].sort()

    expected_totals = {
        "玩家": (57, 55, 33, 24, 22),
        "触发器/条件/事件": (64, 64, 32, 32, 32),
        "组/点/矩形/区域": (43, 43, 18, 25, 25),
        "计时器/时间": (17, 17, 9, 8, 8),
    }
    all_89 = []
    all_87 = []
    for fam_name, gap_list in TARGET_FAMILIES:
        full_list = by_fam[fam_name]
        cj_list = [n for n in full_list if n in cj_natives]
        gap_cj = [n for n in gap_list if n in cj_natives]
        tot_all, tot_cj, armed_exp, gap_all_exp, gap_cj_exp = expected_totals[fam_name]
        check(
            f"Q1.{fam_name}.counts",
            len(full_list) == tot_all
            and len(cj_list) == tot_cj
            and len(gap_list) == gap_all_exp
            and len(gap_cj) == gap_cj_exp
            and set(gap_list).issubset(set(full_list))
            and len(gap_list) == len(set(gap_list)),
            f"all={len(full_list)} cj={len(cj_list)} gap_all={len(gap_list)} gap_cj={len(gap_cj)} armed={tot_all - len(gap_list)}",
        )
        all_89.extend(gap_list)
        all_87.extend(gap_cj)
        emit(f"  FAM [{fam_name}] gap_all({len(gap_list)})_VA_SHA1 = {va_list_sha1(gap_list, nt)}")
        if len(gap_cj) != len(gap_list):
            emit(f"  FAM [{fam_name}] gap_cj({len(gap_cj)})_VA_SHA1  = {va_list_sha1(gap_cj, nt)}")

    all_89_sorted = sorted(all_89)
    all_87_sorted = sorted(all_87)
    check("Q1.merged.89_87", len(all_89_sorted) == 89 and len(all_87_sorted) == 87 and len(set(all_89_sorted)) == 89)
    check(
        "Q1.player_only_table_2",
        sorted(set(all_89_sorted) - set(all_87_sorted)) == sorted(PLAYER_ONLY_TABLE_2),
        ",".join(PLAYER_ONLY_TABLE_2),
    )
    emit(f"  ALL_89_VA_SHA1 = {va_list_sha1(all_89_sorted, nt)}")
    emit(f"  ALL_87_VA_SHA1 = {va_list_sha1(all_87_sorted, nt)}")

    emit("\n  [89 名入口 VA 与签名全表]")
    for fam_name, gap_list in TARGET_FAMILIES:
        emit(f"  # {fam_name} ({len(gap_list)})")
        for n in gap_list:
            va, sig, _ = nt[n]
            cj_flag = "common.j" if n in cj_natives else "TABLE_ONLY"
            emit(f"    {n:34s} 0x{va:08x} {cj_flag:10s} {sig}")

    # ---------------- Q2: 玩家族 24 名静态指令与常量钉 ----------------
    emit("\n--- Q2: 玩家族 24 名静态指令、常量与 GetPlayerScore 25 臂跳表 ---")
    # CRT 浮点常量初始化验证
    crt_pins = [
        ("CRT.neg1_6fbb81d0", 0x6f001d80, "or edx, 0xffffffff", 0x6f001d83, "mov ecx, 0x6fbb81d0"),
        ("CRT.zero_6fbb81d4", 0x6f001a30, "xor edx, edx", 0x6f001a32, "mov ecx, 0x6fbb81d4"),
        ("CRT.one_6fbb81d8", 0x6f001b30, "mov edx, 1", 0x6f001b35, "mov ecx, 0x6fbb81d8"),
        ("CRT.two_6fbb81dc", 0x6f001be0, "mov edx, 2", 0x6f001be5, "mov ecx, 0x6fbb81dc"),
        ("CRT.hundred_6fbb8248", 0x6f001a60, "mov edx, 0x64", 0x6f001a65, "mov ecx, 0x6fbb8248"),
        ("CRT.blight128_6fbede70", 0x6f017b90, "mov edx, 0x80", 0x6f017b95, "mov ecx, 0x6fbede70"),
        ("CRT.blight64_6fbede74", 0x6f017ba0, "mov edx, 0x40", 0x6f017ba5, "mov ecx, 0x6fbede74"),
    ]
    for tag, va1, exp1, va2, exp2 in crt_pins:
        got1, got2 = disasm_one(md, data, secs, va1), disasm_one(md, data, secs, va2)
        check(tag, got1 == exp1 and got2 == exp2, f"{got1} ; {got2}")

    # .rdata / .data 浮点常量
    rdata_floats = [
        ("CONST.handicap_eps_0.001", 0x6fb59398, 0x3a83126f),
        ("CONST.handicap_min_0.01", 0x6fb5939c, 0x3c23d70a),
        ("CONST.half_0.5", 0x6fb593ec, 0x3f000000),
        ("CONST.facing_gate_0.1", 0x6fb593bc, 0x3dcccccd),
        ("CONST.deg2rad", 0x6fb5943c, 0x3c8efa35),
        ("CONST.eps_2e-7", 0x6fb59468, 0x3456bf95),
        ("CONST.blend_max_1.0", 0x6f950d8c, 0x3f800000),
        ("CONST.blend_eps_2.384e-7", 0x6f95a884, 0x34800000),
    ]
    for tag, va, exp_u32 in rdata_floats:
        u = r32(data, secs, va)
        f = rf32(data, secs, va)
        check(tag, u == exp_u32, f"0x{va:08x}=0x{u:08x} ({f!r})")
    check("CONST.facing_tick_str_0.03", rstr(data, secs, 0x6f952320, 16) == "0.03", "0x6f952320='0.03'")

    q2_ins_pins = [
        ("Q2.ForceEnumPlayersCounted.core", 0x6f1e0de0, "call 0x6f211270"),
        ("Q2.ForceEnumPlayersCounted.limit_slot", 0x6f211320, "lea ecx, [ebx + 0x40]"),
        ("Q2.ForceEnumPlayersCounted.limit_cmp", 0x6f211328, "cmp eax, dword ptr [ebp + 0xc]"),
        ("Q2.ForceEnumPlayersCounted.loop_12", 0x6f2113f4, "cmp edi, 0xc"),
        ("Q2.ForcePlayerStartLocation.c4", 0x6f1c295d, "mov dword ptr [edx + edi + 0xc4], 1"),
        ("Q2.ForcePlayerStartLocation.d4", 0x6f1c2968, "mov dword ptr [edx + edi + 0xd4], 1"),
        ("Q2.ForcePlayerStartLocation.274", 0x6f1c2973, "mov dword ptr [eax + 0x274], esi"),
        ("Q2.GetFilterPlayer.slot8", 0x6f1e24bb, "push 8"),
        ("Q2.GetEnumPlayer.slot11_contrast", 0x6f1e219b, "push 0xb"),
        ("Q2.GetPlayerColor.off264", 0x6f1e3cb1, "mov eax, dword ptr [eax + 0x264]"),
        ("Q2.GetPlayerHandicap.null_1f", 0x6f1e3cef, "mov eax, dword ptr [0x6fbb81d8]"),
        ("Q2.GetPlayerHandicap.off29c", 0x6f1e3cf6, "mov eax, dword ptr [eax + 0x29c]"),
        ("Q2.GetPlayerHandicapXP.null_1f", 0x6f1e3d0f, "mov eax, dword ptr [0x6fbb81d8]"),
        ("Q2.GetPlayerHandicapXP.off2a4", 0x6f1e3d16, "mov eax, dword ptr [eax + 0x2a4]"),
        ("Q2.GetPlayerScore.range25", 0x6f1e3dad, "cmp eax, 0x19"),
        ("Q2.GetPlayerScore.jtbl", 0x6f1e3dbe, "jmp dword ptr [eax*4 + 0x6f1e3f58]"),
        ("Q2.GetPlayerStartLocationX.stride", 0x6f1e4031, "imul ecx, dword ptr [eax + 0x274], 0x2c"),
        ("Q2.GetPlayerStartLocationX.offac", 0x6f1e403d, "mov eax, dword ptr [ecx + eax + 0xac]"),
        ("Q2.GetPlayerStartLocationY.fold4", 0x6f1e4067, "add eax, 4"),
        ("Q2.GetPlayerStartLocationY.stride", 0x6f1e406a, "imul ecx, eax, 0x2c"),
        ("Q2.GetPlayerTaxRate.gold", 0x6f1e4154, "call 0x6f247d50"),
        ("Q2.GetPlayerTaxRate.lumber", 0x6f1e4145, "call 0x6f2480a0"),
        ("Q2.GetPlayerTaxRate.gold_off1e4", 0x6f247d56, "mov eax, dword ptr [ecx + eax*4 + 0x1e4]"),
        ("Q2.GetPlayerTaxRate.lumber_off218", 0x6f2480a6, "mov eax, dword ptr [ecx + eax*4 + 0x218]"),
        ("Q2.SetPlayerTaxRate.lock_flag_0x100", 0x6f1f638b, "test dword ptr [eax + 0x38], 0x100"),
        ("Q2.SetPlayerTaxRate.gold_uclamp100", 0x6f24cdae, "cmovb edx, dword ptr [ebp + 8]"),
        ("Q2.SetPlayerTaxRate.lumber_uclamp100", 0x6f24cf1e, "cmovb edx, dword ptr [ebp + 8]"),
        ("Q2.GetPlayerTeam.off278", 0x6f1c339b, "mov eax, dword ptr [eax + 0x278]"),
        ("Q2.GetPlayers.off44", 0x6f1e4355, "mov eax, dword ptr [eax + 0x44]"),
        ("Q2.GetTournamentFinishNowPlayer.evt", 0x6f1e5a8a, "cmp eax, 0x80302"),
        ("Q2.GetWinningPlayer.evt", 0x6f1e67ea, "cmp eax, 0x80200"),
        ("Q2.GetWinningPlayer.slot3", 0x6f1e67ff, "push 3"),
        ("Q2.IsLocationMaskedToPlayer.fwd", 0x6f1e7dcf, "call 0x6f1e7ef0"),
        ("Q2.IsMaskedToPlayer.inner", 0x6f1e7f37, "call 0x6f1e7e70"),
        ("Q2.IsMaskedToPlayer.fog_core", 0x6f1e7edc, "call 0x6f1c3010"),
        ("Q2.IsMaskedToPlayer.eq1", 0x6f1e7ee1, "dec eax"),
        ("Q2.IsPlayerAlly.passive_off38", 0x6f1e806f, "lea ecx, [eax + 0x38]"),
        ("Q2.IsPlayerEnemy.invert", 0x6f1e80d7, "inc eax"),
        ("Q2.IsPlayerRacePrefSet.off25c", 0x6f1e81a1, "mov eax, dword ptr [eax + 0x25c]"),
        ("Q2.IsPlayerRacePrefSet.mask_no_0x40", 0x6f1e81aa, "and eax, 0xffffffbf"),
        ("Q2.SetPlayerHandicap.eps_cmp", 0x6f1f6164, "comiss xmm0, dword ptr [ebp - 4]"),
        ("Q2.SetPlayerHandicap.unit_cb", 0x6f1f6180, "push 0x6f1da800"),
        ("Q2.SetPlayerHandicap.stat298", 0x6f1f61bf, "lea ecx, [esi + 0x298]"),
        ("Q2.SetPlayerHandicapXP.stat2a0", 0x6f1f6227, "lea ecx, [edx + 0x2a0]"),
        ("Q2.SetPlayerName.off24", 0x6f1f625b, "lea ecx, [esi + 0x24]"),
        ("Q2.SetPlayerOnScoreScreen.off31c", 0x6f1f6292, "mov dword ptr [eax + 0x31c], ecx"),
    ]
    for tag, va, exp in q2_ins_pins:
        got = disasm_one(md, data, secs, va)
        check(tag, got == exp, f"0x{va:08x}: {got}")

    # GetPlayerScore 25 项跳表指纹
    jt_addrs = [r32(data, secs, 0x6f1e3f58 + i * 4) for i in range(25)]
    jt_sha1 = hashlib.sha1("".join(f"{i}:{a:08x}\n" for i, a in enumerate(jt_addrs)).encode()).hexdigest()
    check("Q2.GetPlayerScore.jt25_valid", len(set(jt_addrs)) == 25 and jt_addrs[0] == 0x6f1e3dc5 and jt_addrs[24] == 0x6f1e3f45, f"sha1={jt_sha1}")
    check("Q2.GetPlayerScore.div10_magic", disasm_one(md, data, secs, 0x6f24876d) == "mov eax, 0xcccccccd")

    # ---------------- Q3: 触发器/条件/事件族 32 名静态指令钉 ----------------
    emit("\n--- Q3: 触发器/条件/事件族 32 名静态指令与事件码门控 ---")
    q3_ins_pins = [
        ("Q3.CreateDefeatCondition.4cc", 0x6f214bc0, "mov eax, 0x2b646663"),
        ("Q3.DefeatConditionSetDesc.off28", 0x6f1df2eb, "lea ecx, [esi + 0x28]"),
        ("Q3.DestroyDefeatCondition.core", 0x6f1df5a2, "call 0x6f210340"),
        ("Q3.DestroyBoolExpr.vt5c", 0x6f1df524, "jmp dword ptr [edx + 0x5c]"),
        ("Q3.DestroyCondition.cache_rm", 0x6f1df550, "call 0x6f26c5f0"),
        ("Q3.DisableTrigger.stat64_0", 0x6f1dfc5f, "push 0"),
        ("Q3.EnableTrigger.stat64_1", 0x6f1e001f, "push 1"),
        ("Q3.IsTriggerEnabled.stat64", 0x6f1e84c1, "lea ecx, [eax + 0x64]"),
        ("Q3.GetTriggerEvalCount.off58", 0x6f1e5d61, "mov eax, dword ptr [eax + 0x58]"),
        ("Q3.GetTriggerExecCount.off5c", 0x6f1e5de1, "mov eax, dword ptr [eax + 0x5c]"),
        ("Q3.ResetTrigger.clr58", 0x6f1f314f, "mov dword ptr [eax + 0x58], 0"),
        ("Q3.ResetTrigger.clr5c", 0x6f1f3156, "mov dword ptr [eax + 0x5c], 0"),
        ("Q3.IsTriggerWaitOnSleeps.off78", 0x6f1e84e1, "mov eax, dword ptr [eax + 0x78]"),
        ("Q3.TriggerWaitOnSleeps.off78", 0x6f1fa502, "mov dword ptr [eax + 0x78], ecx"),
        ("Q3.GetTriggerEventId.slot6", 0x6f1e5d9b, "push 6"),
        ("Q3.GetTriggerWidget.slot1", 0x6f1e5e3b, "push 1"),
        ("Q3.GetTriggeringTrigger.slot2", 0x6f1e5edb, "push 2"),
        ("Q3.GetCurrentEventReg.slot4", 0x6f1e5dbb, "push 4"),
        ("Q3.GetCurrentEventData.slot5", 0x6f1e5d7b, "push 5"),
        ("Q3.GetTriggeringRegion.evt5_6", 0x6f1e5e55, "add eax, -5"),
        ("Q3.GetTriggeringRegion.off34", 0x6f1e5e6a, "mov esi, dword ptr [eax + 0x34]"),
        ("Q3.GetEventDamage.off30_nogate", 0x6f1e21e5, "mov eax, dword ptr [eax + 0x30]"),
        ("Q3.GetEventDamageSource.off34_nogate", 0x6f1e2205, "lea ecx, [eax + 0x34]"),
        ("Q3.GetEventDetectingPlayer.evt80237", 0x6f1e226a, "cmp eax, 0x80237"),
        ("Q3.GetEventDetectingPlayer.bug_jne_ret0", 0x6f1e228f, "jne 0x6f1e2271"),
        ("Q3.GetEventDetectingPlayer.bug_push0", 0x6f1e229e, "push 0"),
        ("Q3.GetEventGameState.evt80203", 0x6f1e22ba, "cmp eax, 0x80203"),
        ("Q3.GetEventGameState.off40", 0x6f1e22cd, "mov ecx, dword ptr [eax + 0x40]"),
        ("Q3.GetEventPlayerChatString.evt80260", 0x6f1e22ea, "cmp eax, 0x80260"),
        ("Q3.GetEventPlayerChatString.off2c", 0x6f1e2306, "lea ecx, [eax + 0x2c]"),
        ("Q3.GetEventPlayerChatStringMatched.evt80260", 0x6f1e232a, "cmp eax, 0x80260"),
        ("Q3.GetEventPlayerChatStringMatched.off50", 0x6f1e233d, "lea ecx, [eax + 0x50]"),
        ("Q3.CPlayerChatEvent.fwd_80210_80260", 0x6f25ede9, "sub eax, 0x50"),
        ("Q3.GetEventPlayerState.evt8020b", 0x6f1e235a, "cmp eax, 0x8020b"),
        ("Q3.GetEventPlayerState.off44_lt26", 0x6f1e2370, "cmp ecx, 0x1a"),
        ("Q3.GetEventTargetUnit.evt60_61", 0x6f1e2385, "add eax, -0x3c"),
        ("Q3.GetEventTargetUnit.inner", 0x6f1e23a2, "call 0x6f668640"),
        ("Q3.GetEventUnitState.evt8023b", 0x6f1e23da, "cmp eax, 0x8023b"),
        ("Q3.GetEventUnitState.off2c_lt4", 0x6f1e23f0, "cmp ecx, 4"),
        ("Q3.TriggerClearConditions.list38", 0x6f278ec0, "mov eax, dword ptr [edi + 0x38]"),
        ("Q3.TriggerRemoveAction.list44", 0x6f27b7d4, "mov esi, dword ptr [ecx + 0x44]"),
        ("Q3.TriggerRemoveCondition.list38", 0x6f27b8b4, "mov esi, dword ptr [ecx + 0x38]"),
        ("Q3.TriggerSleepAction.core", 0x6f1fa489, "jmp 0x6f7e3b90"),
        ("Q3.TriggerSleepAction.tls5", 0x6f7e3b97, "mov ecx, 5"),
        ("Q3.TriggerSleepAction.flag34", 0x6f7e3bab, "mov dword ptr [esi + 0x34], 1"),
        ("Q3.TriggerSleepAction.dur40", 0x6f7e3bb8, "mov dword ptr [esi + 0x40], eax"),
        ("Q3.TriggerSyncStart.flag3c", 0x6f7e3c14, "mov dword ptr [eax + 0x3c], 1"),
        ("Q3.TriggerSyncReady.cmd_a0063", 0x6f253590, "mov dword ptr [ebp - 0x24], 0xa0063"),
        ("Q3.TriggerSyncReady.sleep_wait", 0x6f1fa4b1, "jmp 0x6f7e3b90"),
    ]
    for tag, va, exp in q3_ins_pins:
        got = disasm_one(md, data, secs, va)
        check(tag, got == exp, f"0x{va:08x}: {got}")

    # ---------------- Q4: 组/点/矩形/区域族 25 名静态指令钉 ----------------
    emit("\n--- Q4: 组/点/矩形/区域族 25 名静态指令与格坐标量化/荒地对齐 ---")
    q4_ins_pins = [
        ("Q4.CreateRegion.4cc_rag", 0x6f1de68f, "mov ecx, 0x2b616772"),
        ("Q4.RemoveRegion.vt5c", 0x6f1f2e04, "jmp dword ptr [edx + 0x5c]"),
        ("Q4.DefineStartLocationLoc.core", 0x6f1df352, "call 0x6f1cd480"),
        ("Q4.DefineStartLocation.off_ac", 0x6f1cd493, "mov dword ptr [edx + 0xac], ecx"),
        ("Q4.DefineStartLocation.off_b0", 0x6f1cd499, "mov dword ptr [edx + 0xb0], eax"),
        ("Q4.DefineStartLocation.off_d0", 0x6f1cd49f, "mov dword ptr [edx + 0xd0], 1"),
        ("Q4.FirstOfGroup.idx0", 0x6f1e0860, "push 0"),
        ("Q4.FirstOfGroup.core", 0x6f1e0865, "call 0x6f272910"),
        ("Q4.GroupClear.vt0c", 0x6f20be76, "jmp dword ptr [eax + 0xc]"),
        ("Q4.GetLocationZ.terrain", 0x6f6320d1, "call 0x6f76fab0"),
        ("Q4.GetLocationZ.walkable", 0x6f6320fd, "call 0x6f76e630"),
        ("Q4.MoveLocation.off24", 0x6f1f0ed9, "mov dword ptr [eax + 0x24], edx"),
        ("Q4.MoveLocation.off28", 0x6f1f0edc, "mov dword ptr [eax + 0x28], ecx"),
        ("Q4.GetRectCenterX.mul05", 0x6f1e450a, "push 0x6fb593ec"),
        ("Q4.GetRectCenterY.mul05", 0x6f1e454b, "push 0x6fb593ec"),
        ("Q4.MoveRectTo.core", 0x6f1f0f18, "call 0x6f1f0f60"),
        ("Q4.MoveRectToLoc.core", 0x6f1f0f50, "call 0x6f1f0f60"),
        ("Q4.SetRect.clamp_p1", 0x6f1ef78e, "call 0x6f02f150"),
        ("Q4.SetRect.write", 0x6f1ef7f9, "call 0x6f2298d0"),
        ("Q4.SetRectFromLoc.clamp_p1", 0x6f1f653a, "call 0x6f02f150"),
        ("Q4.RectFromLoc.clamp_p1", 0x6f1f2887, "call 0x6f02f150"),
        ("Q4.IsLocationInRegion.fwd", 0x6f1e7d8f, "call 0x6f1e8270"),
        ("Q4.IsPointInRegion.div32_exp", 0x6f042879, "lea edx, [eax - 0x2800000]"),
        ("Q4.IsPointInRegion.floor", 0x6f0428f7, "call 0x6f053a90"),
        ("Q4.IsPointInRegion.query", 0x6f042927, "call 0x6f0f9550"),
        ("Q4.RegionAddCell.flag1", 0x6f1f29af, "push 1"),
        ("Q4.RegionClearCell.flag0", 0x6f1f2a5f, "push 0"),
        ("Q4.RegionAddCellAtLoc.fwd", 0x6f1f29e9, "call 0x6f1f29a0"),
        ("Q4.RegionClearCellAtLoc.fwd", 0x6f1f2a99, "call 0x6f1f2a50"),
        ("Q4.RegionAddRect.flag1", 0x6f1f2a40, "push 1"),
        ("Q4.RegionClearRect.flag0", 0x6f1f2af0, "push 0"),
        ("Q4.RegionRect.max_plus1_y", 0x6f041cbd, "lea ecx, [edi + 1]"),
        ("Q4.RegionRect.max_plus1_x", 0x6f041cca, "inc ecx"),
        ("Q4.RegionRect.loop_apply", 0x6f042c0e, "call 0x6f0fa0c0"),
        ("Q4.SetBlightRect.core", 0x6f1f4082, "call 0x6f472530"),
        ("Q4.SetBlightRect.pathbit_0x20", 0x6f472713, "mov dl, 0x20"),
        ("Q4.SetBlightRect.fog_apply", 0x6f472765, "call 0x6f473a70"),
        ("Q4.VolumeGroupReset.e0324_xref", 0x6f1fb6f0, "jmp 0x6f33c310"),
        ("Q4.VolumeGroupSetVolume.e0324_xref", 0x6f1fb706, "mov edx, 0x3e8"),
    ]
    for tag, va, exp in q4_ins_pins:
        got = disasm_one(md, data, secs, va)
        check(tag, got == exp, f"0x{va:08x}: {got}")

    # ---------------- Q5: 计时器/时间族 8 名静态指令钉 ----------------
    emit("\n--- Q5: 计时器/时间族 8 名静态指令与 CBuffTimedLife 虚表 ---")
    btlf_vt = 0x6f9afda8
    check("Q5.BTLF.vt_onEvent", r32(data, secs, btlf_vt + 0x00c) == 0x6f513c00)
    check("Q5.BTLF.vt_pause", r32(data, secs, btlf_vt + 0x0e8) == 0x6f513cc0)
    check("Q5.BTLF.vt_unpause", r32(data, secs, btlf_vt + 0x0ec) == 0x6f515840)
    check("Q5.BTLF.vt_onRemove_kill", r32(data, secs, btlf_vt + 0x1a8) == 0x6f514df0)
    check("Q5.BTLF.vt_apply", r32(data, secs, btlf_vt + 0x31c) == 0x6f512ff0)
    check("Q5.BTLF.vt_startTimer", r32(data, secs, btlf_vt + 0x34c) == 0x6f5153f0)

    buff_4ccs = [
        ("BUan", 0x6f4b8b90, 0x4255616e),
        ("BFig", 0x6f5c63a0, 0x42466967),
        ("BEfn", 0x6f5c63d0, 0x4245666e),
        ("Bhwd", 0x6f5c6400, 0x42687764),
        ("Bplg", 0x6f4b8dd0, 0x42706c67),
        ("Brai", 0x6f53baa0, 0x42726169),
        ("BHwe", 0x6f57b990, 0x42487765),
        ("BTLF", 0x6f511fa0, 0x42544c46),
    ]
    for name4, va, exp_imm in buff_4ccs:
        got = disasm_one(md, data, secs, va)
        check(f"Q5.TimedLife.4cc_{name4}", got == f"mov eax, 0x{exp_imm:x}", f"0x{va:08x}: {got}")

    q5_ins_pins = [
        ("Q5.ResumeTimer.paused_bit", 0x6f227e9b, "test byte ptr [eax + 0x12], 1"),
        ("Q5.ResumeTimer.ev80272", 0x6f227eb3, "push 0x80272"),
        ("Q5.ResumeTimer.rem_off50", 0x6f227ea1, "mov eax, dword ptr [ecx + 0x50]"),
        ("Q5.TimerGetRemaining.vt18", 0x6f21557a, "call dword ptr [edx + 0x18]"),
        ("Q5.TimerGetRemaining.paused50", 0x6f215587, "mov ecx, dword ptr [edx + 0x50]"),
        ("Q5.TimerGetTimeout.off48", 0x6f216126, "mov ecx, dword ptr [ecx + 0x48]"),
        ("Q5.UnitApplyTimedLife.inner", 0x6f1fa96a, "call 0x6f46e1f0"),
        ("Q5.UnitApplyTimedLife.food_gate", 0x6f1fa96f, "test dword ptr [edi + 0x64], 0x200"),
        ("Q5.UnitApplyTimedLife.food_clear", 0x6f1fa9a5, "and dword ptr [edi + 0x64], 0xfffffcff"),
        ("Q5.BTLF.set_summoned_bit", 0x6f513003, "or dword ptr [esi + 0x248], 4"),
        ("Q5.BTLF.arm_bit80", 0x6f51273c, "or dword ptr [esi + 0x20], 0x80"),
        ("Q5.BTLF.timer_ev_d01c4", 0x6f51541c, "push 0xd01c4"),
        ("Q5.BTLF.expire_match_d01c4", 0x6f513999, "cmp dword ptr [eax + 8], 0xd01c4"),
        ("Q5.BTLF.expire_kill_vt124", 0x6f514e3f, "call dword ptr [eax + 0x124]"),
        ("Q5.UnitPauseTimedLife.pause_vte8", 0x6f470f11, "call dword ptr [eax + 0xe8]"),
        ("Q5.UnitPauseTimedLife.unpause_vtec", 0x6f470f19, "call dword ptr [eax + 0xec]"),
        ("Q5.SetUnitBlendTime.clamp_max1", 0x6f635d4f, "movss xmm2, dword ptr [0x6f950d8c]"),
        ("Q5.SetUnitBlendTime.eps_cmp", 0x6f635d79, "movss xmm0, dword ptr [0x6f95a884]"),
        ("Q5.SetUnitTimeScale.off300", 0x6f67afff, "movss dword ptr [ecx + 0x300], xmm0"),
        ("Q5.SetUnitTimeScale.gate_1ec", 0x6f67aff3, "cmp dword ptr [ecx + 0x1ec], 0"),
        ("Q5.SetUnitFacingTimed.gate_0.1", 0x6f1f7523, "movss xmm0, dword ptr [0x6fb593bc]"),
        ("Q5.SetUnitFacingTimed.imm_fwd", 0x6f1f753d, "call 0x6f1f74e0"),
        ("Q5.SetUnitFacingTimed.tick_0.03", 0x6f1f758f, "mov edx, 0x6f952320"),
        ("Q5.SetUnitFacingTimed.commit", 0x6f1f7622, "call 0x6f03ef00"),
    ]
    for tag, va, exp in q5_ins_pins:
        got = disasm_one(md, data, secs, va)
        check(tag, got == exp, f"0x{va:08x}: {got}")

    emit(f"\nSUMMARY: PASS={pass_cnt} FAIL={fail_cnt}")
    out_text = "\n".join(lines) + "\n"
    out_sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    return out_text, out_sha, pass_cnt, fail_cnt


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    out_text, out_sha, pass_cnt, fail_cnt = run()
    summary_path = os.path.join(ROOT, SUMMARY_REL)
    if mode == "--write":
        assert fail_cnt == 0, f"refuse --write with FAIL={fail_cnt}"
        os.makedirs(os.path.dirname(summary_path), exist_ok=True)
        with open(summary_path, "wb") as f:
            f.write(out_text.encode("utf-8"))
        print(f"WROTE {SUMMARY_REL} ({len(out_text.encode('utf-8'))} B) sha256={out_sha} PASS={pass_cnt} FAIL={fail_cnt}")
    elif mode == "--check":
        disk = open(summary_path, "rb").read()
        disk_sha = hashlib.sha256(disk).hexdigest()
        assert fail_cnt == 0 and disk == out_text.encode("utf-8"), f"mismatch disk={disk_sha} gen={out_sha} FAIL={fail_cnt}"
        print(f"CHECK OK {SUMMARY_REL} sha256={out_sha} PASS={pass_cnt} FAIL={fail_cnt}")
    else:
        print(out_text)
        print(f"SHA256={out_sha}")
    sys.exit(0 if fail_cnt == 0 else 1)


if __name__ == "__main__":
    main()
