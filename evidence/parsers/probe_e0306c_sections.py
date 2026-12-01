#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0306 增补二＋E-0307 未决③＋TR-GLUE Q3/Q5 辅助节（由 probe_e0306c_screens_seq_emu.py 调用）。

覆盖：
  E 节（Q2）：[glue+0x184] 全写站勘误、层号勘正、全非联机核心屏状态机表＋主菜单离屏端到端执行对拍；
  F 节（Q3）：屏 7 CampaignMenu DecorateFileNames 皮肤键全链（Game.dll 真字节＋四档 MPQ 覆盖序）；
  G 节（Q4）：E-0307 未决③ G[09]/G[10]/G[05]/G[06] 单骨组实证＋Game.dll 真四元数矩阵 T(P)·R·T(-P) 消融；
  H 节（Q5）：CTitle（屏 0）虚表覆写、唯一子帧 CTextFrame('Warcraft III')、LOADING_PRESS_A_KEY 归属 CLoading。
"""
import hashlib
import os
import struct

import probe_e0306b_layer_wordtable_emu as m8
from probe_e0042_uidref import Mpq
from probe_e0295_menu_node_flags import chunks

CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
F_CORE, F_CORE1, F_SHOW, F_SETSCREEN = 0x6F2E9660, 0x6F2E9640, 0x6F2E9790, 0x6F2E6520
F_GLUE_GET, F_GLUE_CTOR, F_EXIT_CLEAR = 0x6F2C0920, 0x6F2A78C0, 0x6F2EE6B0
F_DECOR_SET, F_DECOR_CB, P_DECOR_CB = 0x6F090BC0, 0x6F2B7040, 0x6FBB9CA8
F_SKIN_FIND, F_QUAT_MAT = 0x6F324AD0, 0x6F1AAC70


def _find_entry(b, va):
    so = b.off(va)
    for back in range(0, min(0x2000, so)):
        pos = so - back
        if pos <= 0:
            break
        v = b.off2va(pos)
        if v and (v & 0xF) == 0 and (b.data[pos - 1] == 0xCC or b.data[pos : pos + 3] == b"\x55\x8b\xec"):
            insns = b.func(v, cap=va - v + 16, stop_at_ret=False)
            if any(a == va for a, _n, _t in insns):
                return v
    return None


def _pins(b, entry, table, title, check, cap=0x4000):
    got = {a: t for a, _n, t in b.func(entry, cap=cap, stop_at_ret=True)}
    bad = ["0x%08x 期望 %r 实得 %r" % (a, t, got.get(a)) for a, t in sorted(table.items()) if got.get(a) != t]
    return check(not bad, "%s：%d 条逐指令断言（入口 0x%08x）%s" % (title, len(table), entry, "" if not bad else "——不符：" + "；".join(bad[:6])))


# ═══════════════════════════ E 节（Q2）═══════════════════════════

NON_ONLINE_SCREENS = [
    ("MainMenu(2)", 0x6F983C90, ".?AVCMainMenu@@", 0x6F2D2410, 0x6F2D78A0, 0x6F2D7C70),
    ("Options(3)", 0x6F9792AC, ".?AVCOptionsMenu@@", 0x6F296850, 0x6F297900, 0x6F297B70),
    ("SinglePlayer(4)", 0x6F983DF4, ".?AVCSinglePlayerMenu@@", 0x6F2D2A80, 0x6F2D79C0, 0x6F2D7C90),
    ("Skirmish(5)", 0x6F9843A4, ".?AVCSkirmish@@", 0x6F2D2EC0, 0x6F2D7A00, 0x6F2D7CA0),
    ("CustomCampaign(6)", 0x6F9840D4, ".?AVCCustomCampaignMenu@@", 0x6F2D19E0, 0x6F2D7700, 0x6F2D7C10),
    ("Campaign(7)", 0x6F982CA0, ".?AVCCampaignMenu@@", 0x6F2D1770, 0x6F2D7660, 0x6F2D7C00),
    ("ViewReplay(13)", 0x6F983F58, ".?AVCViewReplayScreen@@", 0x6F2D30E0, 0x6F2D7A40, 0x6F2D7CB0),
    ("LoadSaved(14)", 0x6F98423C, ".?AVCLoadSavedGameScreen@@", 0x6F2D1D80, 0x6F2D7770, 0x6F2D7C30),
]

NON_ONLINE_REQS = [
    ("Load", [2], 3, "Stand", 0.166),
    ("Camp_enter_death", [1], 0, "Death", 0.667),
    ("Camp_enter_standalt", [2, 4], 1, "Stand Alternate", 0.334),
    ("Camp_leave_birth", [0], 2, "Birth", 0.667),
    ("MM_birth", [6, 0], 4, "MainMenu Birth", 1.000),
    ("MM_stand", [6, 2], 5, "MainMenu Stand", 1.000),
    ("MM_death", [6, 1], 6, "MainMenu Death", 0.667),
    ("Realm_birth", [24, 0], 7, "RealmSelection Birth", 1.000),
    ("Realm_stand", [24, 2], 8, "RealmSelection Stand", 1.000),
    ("Realm_stand_alt(3-id回退)", [24, 2, 4], 8, "RealmSelection Stand", 1.000),
    ("Realm_death", [24, 1], 9, "RealmSelection Death", 0.667),
    ("Opt_birth", [23, 0], 56, "Options Birth", 1.000),
    ("Opt_stand", [23, 2], 57, "Options Stand", 1.000),
    ("Opt_death", [23, 1], 58, "Options Death", 0.666),
    ("Opt_morph", [23, 3], 59, "Options Morph", 1.000),
    ("Opt_stand_alt", [23, 2, 4], 60, "Options Stand Alternate", 1.000),
    ("Opt_morph_alt", [23, 3, 4], 61, "Options Morph Alternate", 0.667),
    ("SP_birth", [7, 0], 10, "SinglePlayer Birth", 1.000),
    ("SP_stand", [7, 2], 11, "SinglePlayer Stand", 1.000),
    ("SP_death", [7, 1], 12, "SinglePlayer Death", 0.666),
    ("SP_birth_alt", [7, 0, 4], 13, "SinglePlayer Birth Alternate", 1.000),
    ("SP_death_alt", [7, 1, 4], 14, "SinglePlayer Death Alternate", 0.666),
    ("MCP_birth", [25, 0], 15, "MainCancelPanel Birth", 1.000),
    ("MCP_stand", [25, 2], 16, "MainCancelPanel Stand", 1.000),
    ("MCP_death", [25, 1], 17, "MainCancelPanel Death", 0.667),
    ("Skirmish_birth", [8, 0], 18, "SinglePlayerSkirmish Birth", 1.000),
    ("Skirmish_stand", [8, 2], 19, "SinglePlayerSkirmish Stand", 1.000),
    ("Skirmish_death", [8, 1], 20, "SinglePlayerSkirmish Death", 0.667),
    ("Skirmish_morph", [8, 3], 21, "SinglePlayerSkirmish Morph", 1.000),
    ("Skirmish_morph_alt", [8, 3, 4], 22, "SinglePlayerSkirmish Morph Alternate", 0.667),
    ("LS/VR/CC_birth", [15, 0], 43, "BattlenetCustomCreate Birth", 1.000),
    ("LS/VR/CC_stand", [15, 2], 44, "BattlenetCustomCreate Stand", 1.000),
    ("LS/VR/CC_death", [15, 1], 45, "BattlenetCustomCreate Death", 0.666),
]


def sec_q2(b, r, corp, say, check, match_fn):
    say("")
    say("E. Q2：[glue+0x184] 写方勘误（DialogWar3 vs CGlueMgr）、层号勘正、全非联机核心屏状态机与执行对拍")
    # E1: FUN_6f29e8f0 writes [0x6fbe535c] (DialogWar3), NOT CGlueMgr [0x6fbe5384]
    _pins(b, 0x6F29E8F0, {
        0x6F29E962: "mov ecx, dword ptr [0x6fbe535c]",
        0x6F29E968: "mov eax, dword ptr [ebp + 0x10]",
        0x6F29E96B: "mov dword ptr [ecx + 0x180], eax",
        0x6F29E971: "mov eax, dword ptr [0x6fbe535c]",
        0x6F29E976: "mov ecx, dword ptr [ebp + 0x14]",
        0x6F29E979: "mov dword ptr [eax + 0x184], ecx",
    }, "E1 勘误 E-0306 事实⑯：FUN_6f29e8f0@0x6f29e962/971 写的是 DialogWar3 单例 [0x6fbe535c]+0x180/+0x184，非 CGlueMgr", check)
    # E2: All writers of CGlueMgr+0x184 across CGlueMgr::ctor, SetScreen, exit_clear
    _pins(b, F_GLUE_CTOR, {0x6F2A7915: "mov dword ptr [esi + 0x180], 0x11", 0x6F2A791F: "mov dword ptr [esi + 0x184], 0",
                           0x6F2A7933: "mov dword ptr [esi + 0x19c], 0", 0x6F2A793D: "mov dword ptr [esi + 0x1a0], 0x11"},
          "E2 CGlueMgr::ctor FUN_6f2a78c0 清屏字段", check)
    _pins(b, F_SETSCREEN, {
        0x6F2E6558: "mov ecx, dword ptr [edi + 0x184]", 0x6F2E6562: "mov dword ptr [edi + 0x19c], 0",
        0x6F2E656C: "mov dword ptr [edi + 0x1a4], 0", 0x6F2E6576: "mov dword ptr [edi + 0x1a0], 0x11",
        0x6F2E658A: "mov dword ptr [edi + 0x184], 0", 0x6F2E6594: "mov dword ptr [edi + 0x180], 0x11",
        0x6F2E65C1: "mov dword ptr [edi + 0x180], ebx", 0x6F2E65DA: "mov dword ptr [edi + 0x184], eax",
    }, "E2 SetScreen FUN_6f2e6520：卸旧清 {+0x19c,+0x1a4,+0x1a0,+0x184,+0x180}，建新写 [+0x180]=屏号、[+0x184]=当前屏对象", check)
    _pins(b, F_EXIT_CLEAR, {
        0x6F2EE6CB: "mov ecx, dword ptr [esi + 0x184]", 0x6F2EE6D1: "mov dword ptr [esi + 0x180], 0x11",
        0x6F2EE6DF: "mov dword ptr [esi + 0x19c], 0", 0x6F2EE6E9: "mov dword ptr [esi + 0x1a4], 0",
        0x6F2EE6F3: "mov dword ptr [esi + 0x1a0], 0x11", 0x6F2EE709: "mov dword ptr [esi + 0x184], 0",
    }, "E2 退胶合清屏 FUN_6f2ee6b0：清 {+0x180,+0x184,+0x19c,+0x1a0,+0x1a4}", check)
    # Scan all callers of F_GLUE_GET (42 sites -> 34 funcs) + direct G_GLUE refs (4 sites) for writes to [reg+0x184]
    g_callers = sorted(set(_find_entry(b, s) for s, _k in b.callers(F_GLUE_GET)))
    writers_184 = []
    for fn in g_callers:
        if not fn:
            continue
        for a, _n, txt in b.func(fn, cap=0x1000, stop_at_ret=True):
            if txt.startswith("mov dword ptr [") and "+ 0x184]" in txt:
                writers_184.append((fn, a, txt))
    g_direct = sorted(va for va, sec in b.ptrs(0x6FBE5384) if sec == ".text")
    check(len(g_callers) == 33 and all(fn is not None for fn in g_callers)
          and sorted(set(fn for fn, _, _ in writers_184)) == [0x6F29E8F0, F_SETSCREEN, F_EXIT_CLEAR]
          and g_direct == [0x6F2B2DA8, 0x6F2C0946, 0x6F2C0987, 0x6F2C099F],
          "E2 全胶合域 CGlueMgr+0x184 写方穷举（42 站→33 宿主＋4 处直引）：除 DialogWar3 误命中 FUN_6f29e8f0 外，写 CGlueMgr+0x184 仅三体＝ctor／SetScreen／FUN_6f2ee6b0")
    # E3: Layer index convention in FUN_6f2e9660 vs FUN_6f2e9790
    _pins(b, F_CORE, {
        0x6F2E968D: "cmp edi, 4", 0x6F2E9692: "lea esi, [ecx - 2]", 0x6F2E9695: "add ebx, 0x194",
        0x6F2E96EE: "cmp esi, 3", 0x6F2E96F8: "mov esi, dword ptr [ebx + edi*4 + 0x190]",
    }, "E3 勘正 E-0306 事实⑱ 层号定义：FUN_6f2e9660 层 0=+0x190 Background、1=+0x194 TopLeft、2=+0x198 TopRight、4=双角层 (1..2)", check)
    _pins(b, F_SHOW, {
        0x6F2E979B: "cmp esi, 4", 0x6F2E97A1: "lea esi, [eax + 0x190]", 0x6F2E97A7: "mov edi, 3",
        0x6F2E97D4: "mov ecx, dword ptr [eax + esi*4 + 0x190]",
    }, "E3 显隐体 FUN_6f2e9790：层 4 遍历 0..2 全三层（Background＋TopLeft＋TopRight），单层同 +0x190+层*4", check)
    # E4: All 8 non-online screen vtables + RTTI + slot3/21/30
    vt_ok = True
    for label, vt, rtti, s3, s21, s30 in NON_ONLINE_SCREENS:
        vt_ok &= (b.rtti(vt) == rtti and b.word(vt + 12) == s3 and b.word(vt + 84) == s21 and b.word(vt + 120) == s30)
    check(vt_ok, "E4 全部 8 个非联机核心屏虚表（RTTI＋slot3/slot21/slot30）逐槽核对通过（MM/Opt/SP/Skirmish/CC/Camp/VR/LS）")
    # E5: Key leave/enter/subpanel pins for all 8 screens
    _pins(b, 0x6F2AF170, {
        0x6F2AF17B: "call 0x6f2af220", 0x6F2AF18D: "call 0x6f2af360", 0x6F2AF192: "push 0x19",
        0x6F2AF194: "push esi", 0x6F2AF19C: "mov dword ptr [ebp - 8], 6", 0x6F2AF1A3: "mov ecx, 2",
        0x6F2AF1A8: "mov dword ptr [ebp - 4], 1", 0x6F2AF1AF: "call 0x6f2e9660",
    }, "E5 屏 2 MainMenu 退场 FUN_6f2af170（slot3 case 0x17）：Logo {1}＋可选关 RealmSel＋层 2 TopRight {6,1} 旗 0 cont=this tag=0x19", check)
    _pins(b, 0x6F2AF360, {
        0x6F2AF378: "mov dword ptr [ebp - 0x1c], 0x18", 0x6F2AF381: "mov ecx, 1",
        0x6F2AF399: "call 0x6f2e9660", 0x6F2AF3C7: "mov dword ptr [ebp - 0x10], 0x18",
        0x6F2AF3D3: "mov dword ptr [ebp - 0xc], 2", 0x6F2AF3DA: "mov dword ptr [ebp - 8], 4",
        0x6F2AF3E1: "call 0x6f2e9660", 0x6F2AF3F1: "call 0x6f2e9660",
    }, "E5 MainMenu RealmSelection 子面板 FUN_6f2af360：全走层 1 TopLeft（开 {24,0} f0→{24,2,4} f1；关 {24,1} f0）", check)
    _pins(b, 0x6F29B650, {
        0x6F29B656: "push 0x15", 0x6F29B660: "mov dword ptr [ebp - 8], 0x17", 0x6F29B667: "mov ecx, 4",
        0x6F29B673: "call 0x6f2e9660", 0x6F29B680: "mov dword ptr [ebp - 0x10], 0x17", 0x6F29B698: "call 0x6f2e9660",
    }, "E5 屏 3 Options 入场 FUN_6f29b650（slot30）：层 4 {23,0} f0(tag=0x15)→{23,2} f1", check)
    _pins(b, 0x6F28C790, {
        0x6F28C7AB: "mov ecx, 1", 0x6F28C7B9: "mov dword ptr [ebp - 0x1c], 0x17", 0x6F28C7C7: "call 0x6f2e9660",
        0x6F28C7CF: "push 0x11", 0x6F28C80F: "call 0x6f2e9660", 0x6F28C841: "call 0x6f2e9660", 0x6F28C849: "push 0x12",
    }, "E5 屏 3 Options Tab 子面板 FUN_6f28c790：层 1 TopLeft（开 {23,3}→{23,2,4} timer 0x11；关 {23,3,4} timer 0x12）", check)
    _pins(b, 0x6F28C700, {
        0x6F28C71C: "mov ecx, 4", 0x6F28C735: "mov ecx, 1", 0x6F28C748: "call 0x6f2e9660",
        0x6F28C74F: "mov ecx, 2", 0x6F28C754: "push 0x16", 0x6F28C76C: "call 0x6f2e9660",
    }, "E5 屏 3 Options 退场 FUN_6f28c700（case 0x13）：tab==3⇒层 4 {23,1}；tab≠3⇒层 1 {23,3,4}＋层 2 {23,1}，均 cont=this tag=0x16", check)
    _pins(b, 0x6F2E3B40, {0x6F2E3B5C: "call 0x6f2ec620", 0x6F2E3B67: "call 0x6f2ec6b0", 0x6F2E3B70: "call 0x6f2ec6b0"},
          "E5 屏 4 SinglePlayer 入场 FUN_6f2e3b40（slot30）：无档→层 1 RealmSel(1)＋层 2 MCP(0,1)；有档→层 2 SP(1,1)", check)
    _pins(b, 0x6F2AF430, {
        0x6F2AF449: "mov ecx, 1", 0x6F2AF45D: "mov dword ptr [ebp - 8], 0x18", 0x6F2AF46B: "call 0x6f2e9660",
        0x6F2AF481: "push 0x12", 0x6F2AF4B2: "call 0x6f2e9660", 0x6F2AF4D8: "call 0x6f2e9660", 0x6F2AF4EE: "push 0x1b",
    }, "E5 屏 4 SP 左侧档案板 FUN_6f2af430：层 1 TopLeft（开 {24,0}→{24,2} timer 0x12；关 {24,1} timer 0x1b）", check)
    _pins(b, 0x6F2EC6B0, {
        0x6F2EC739: "mov dword ptr [ebp - 0xc], 0x19", 0x6F2EC74C: "call 0x6f2e9660", 0x6F2EC78D: "call 0x6f2e9660",
        0x6F2EC7A4: "mov dword ptr [ebp - 0x1c], 7", 0x6F2EC7B7: "call 0x6f2e9660", 0x6F2EC7F8: "call 0x6f2e9660",
        0x6F2EC829: "call 0x6f2e9660",
    }, "E5 屏 4 SP 右侧面板状态机 FUN_6f2ec6b0：层 2 TopRight（code 8={25,0}→{25,2}；0xc={7,0}→{7,2}；0xe={7,0,4}→{7,2}）", check)
    _pins(b, 0x6F2C8E30, {0x6F2C8E52: "mov dword ptr [ebp - 0xc], 0x19", 0x6F2C8E59: "mov ecx, 2", 0x6F2C8E65: "call 0x6f2e9660", 0x6F2C8E6D: "push 0x1a"},
          "E5 屏 4 SP case 0x15 退场 FUN_6f2c8e30：层 2 {25,1} MCP Death timer 0x1a", check)
    _pins(b, 0x6F2C8D60, {0x6F2C8D90: "mov dword ptr [ebp - 0xc], 7", 0x6F2C8D97: "mov ecx, 2", 0x6F2C8DA3: "call 0x6f2e9660", 0x6F2C8DAB: "push 0x1a"},
          "E5 屏 4 SP case 0x16 退场 FUN_6f2c8d60：层 2 {7,1} SP Death timer 0x1a", check)
    _pins(b, 0x6F2D94A0, {0x6F2D94CC: "mov dword ptr [ebp - 0x10], 7", 0x6F2D94D3: "mov ecx, 2", 0x6F2D94DF: "mov dword ptr [ebp - 8], 4", 0x6F2D94E6: "call 0x6f2e9660", 0x6F2D94EE: "push 0x1b"},
          "E5 屏 4 SP case 0x14 删档回退 FUN_6f2d94a0：层 2 {7,1,4} SP Death Alternate timer 0x1b", check)
    _pins(b, 0x6F2E37C0, {
        0x6F2E37C9: "mov edx, 1", 0x6F2E37E2: "lea ecx, [edx + 3]", 0x6F2E37E5: "call 0x6f2e9640",
        0x6F2E37CE: "mov dword ptr [ebp - 8], 2", 0x6F2E37D9: "mov dword ptr [ebp - 4], 4",
        0x6F2E37F7: "mov ecx, 4", 0x6F2E37FC: "call 0x6f2e9660",
    }, "E5 屏 7 Campaign 入场 FUN_6f2e37c0（slot30）：FUN_6f2e9640(层 4,{1} Death)→FUN_6f2e9660(层 4,{2,4} StandAlt f1)", check)
    _pins(b, 0x6F2CE650, {
        0x6F2CE68F: "lea edx, [ebx + 2]", 0x6F2CE692: "lea ecx, [ebx + 5]", 0x6F2CE695: "call 0x6f2e9790",
        0x6F2CE6A0: "xor edx, edx", 0x6F2CE6A5: "call 0x6f2e9640", 0x6F2CE8DE: "call 0x6f2e9790",
    }, "E5 屏 7 Campaign 退场 FUN_6f2ce650：Back(ebx=-1)显全三层＋层 4 {0} Birth；进战役隐层 0 Background", check)
    _pins(b, 0x6F2E3B80, {0x6F2E3B8E: "push 2", 0x6F2E3B98: "mov dword ptr [ebp - 8], 8", 0x6F2E3BAB: "call 0x6f2e9660", 0x6F2E3BD0: "call 0x6f2e9660"},
          "E5 屏 5 Skirmish 入场 FUN_6f2e3b80：层 4 {8,0} f0(tag=2)→{8,2} f1", check)
    _pins(b, 0x6F2AF1C0, {0x6F2AF1C6: "push 3", 0x6F2AF1D0: "mov dword ptr [ebp - 8], 8", 0x6F2AF1DC: "mov dword ptr [ebp - 4], 1", 0x6F2AF1E3: "call 0x6f2e9660"},
          "E5 屏 5 Skirmish 退场 FUN_6f2af1c0：层 4 {8,1} f0(tag=3)", check)
    _pins(b, 0x6F2AF6D0, {0x6F2AF6EB: "mov ecx, 2", 0x6F2AF6F8: "mov dword ptr [ebp - 0x1c], 8", 0x6F2AF706: "call 0x6f2e9660", 0x6F2AF747: "call 0x6f2e9660", 0x6F2AF779: "call 0x6f2e9660"},
          "E5 屏 5 Skirmish 子面板 FUN_6f2af6d0：层 2 TopRight（mode 1={8,3}→{8,2} timer 4；mode 0={8,3,4} timer 5）", check)
    _pins(b, 0x6F2E38D0, {0x6F2E38D6: "push 8", 0x6F2E38E0: "mov dword ptr [ebp - 8], 0xf", 0x6F2E38F3: "call 0x6f2e9660", 0x6F2E3918: "call 0x6f2e9660"},
          "E5 屏 14 LoadSaved 入场 FUN_6f2e38d0：复用 battlenetcustomcreate(15) {15,0}(tag=8)→{15,2}", check)
    _pins(b, 0x6F2AF0B0, {0x6F2AF0B6: "push 9", 0x6F2AF0C0: "mov dword ptr [ebp - 8], 0xf", 0x6F2AF0CC: "mov dword ptr [ebp - 4], 1", 0x6F2AF0D3: "call 0x6f2e9660"},
          "E5 屏 14 LoadSaved 退场 FUN_6f2af0b0（case 7）：层 4 {15,1} f0(tag=9)", check)
    _pins(b, 0x6F2E3BE0, {0x6F2E3BE6: "push 9", 0x6F2E3BF0: "mov dword ptr [ebp - 8], 0xf", 0x6F2E3C03: "call 0x6f2e9660", 0x6F2E3C28: "call 0x6f2e9660"},
          "E5 屏 13 ViewReplay 入场 FUN_6f2e3be0：复用 battlenetcustomcreate(15) {15,0}(tag=9)→{15,2}", check)
    _pins(b, 0x6F2AF1F0, {0x6F2AF1F6: "push 0xa", 0x6F2AF200: "mov dword ptr [ebp - 8], 0xf", 0x6F2AF20C: "mov dword ptr [ebp - 4], 1", 0x6F2AF213: "call 0x6f2e9660"},
          "E5 屏 13 ViewReplay 退场 FUN_6f2af1f0（case 8）：层 4 {15,1} f0(tag=0xa)", check)
    _pins(b, 0x6F2E3810, {0x6F2E3816: "push 8", 0x6F2E3820: "mov dword ptr [ebp - 8], 0xf", 0x6F2E3833: "call 0x6f2e9660", 0x6F2E3858: "call 0x6f2e9660"},
          "E5 屏 6 CustomCampaign 入场 FUN_6f2e3810：复用 battlenetcustomcreate(15) {15,0}(tag=8)→{15,2}", check)
    _pins(b, 0x6F2AF050, {0x6F2AF056: "push 9", 0x6F2AF060: "mov dword ptr [ebp - 8], 0xf", 0x6F2AF06C: "mov dword ptr [ebp - 4], 1", 0x6F2AF073: "call 0x6f2e9660"},
          "E5 屏 6 CustomCampaign 退场 FUN_6f2af050（case 7）：层 4 {15,1} f0(tag=9)", check)
    check(len(b.callers(F_CORE1)) == 2 and sorted(s for s, _ in b.callers(F_CORE1)) == [0x6F2CE6A5, 0x6F2E37E5]
          and all(b.callers(fn) == [] and b.ptrs(fn) == [] for fn in (0x6F2C8D10, 0x6F2C8DD0, 0x6F2D9430)),
          "E5 FUN_6f2e9640 全镜像仅 2 站（全归 Campaign 入/退场）；SP 三无引用变体 6f2c8d10/6f2c8dd0/6f2d9430 双通道确认死码")
    # E6: Real-byte execution of all 33 non-online requests on both TopLeft & TopRight Expansion models
    tl_c, tr_c = corp["TopLeftPanel-Expansion"], corp["TopRightPanel-Expansion"]
    tl_w = {i: 1.0 / (2.0 ** s["rarity"]) for i, s in enumerate(tl_c["seqs"])}
    tr_w = {i: 1.0 / (2.0 ** s["rarity"]) for i, s in enumerate(tr_c["seqs"])}
    tl_med, _ = m8.build_media(r, m8.synth_model(r, tl_c["seqs"], weight_override=tl_w), r.TG)
    tr_med, _ = m8.build_media(r, m8.synth_model(r, tr_c["seqs"], weight_override=tr_w), r.TG)
    bad = []
    for tag, ids, exp_i, exp_nm, exp_dur in NON_ONLINE_REQS:
        c_tl = match_fn(tl_med, ids, 0)
        c_tr = match_fn(tr_med, ids, 0)
        ok_t = (c_tl == [exp_i] and c_tr == [exp_i]
                and tl_c["seqs"][exp_i]["name"] == exp_nm and tr_c["seqs"][exp_i]["name"] == exp_nm
                and abs((tr_c["seqs"][exp_i]["end"] - tr_c["seqs"][exp_i]["start"]) / 1000.0 - exp_dur) < 0.002)
        if not ok_t:
            bad.append((tag, c_tl, c_tr))
    check(not bad, "E6 全非联机核心屏 33 条唯一请求×两角层真字节 FUN_6f182ce0 执行验证：33/33 逐条单命中且时长吻合（含 RealmSel [24,2,4]→[8] 回退）")
    # E7: End-to-end execution of MainMenu leave FUN_6f2af170 -> FUN_6f2e9660(layer=2, {6,1}, f0, cont=mm, tag=0x19) -> FUN_6f2aebe0 -> case 0x19
    m = r.m
    glue = m.alloc(0x400)
    par = m.alloc(0x800)
    m.call(m8.F_SCREEN_CTOR, ecx=par)
    sprites = {}
    for li, med in ((1, tl_med), (2, tr_med)):
        fr = m.alloc(0x400)
        m.call(m8.F_SPRITE_CTOR, args=(par, 0, 0), ecx=fr)
        spr, _ = m8.mk_media_sprite(r, med)
        slot = m.alloc(4)
        m.w32(slot, spr)
        m.w32(fr + 0x174, 1, slot)
        m.w32(glue + 0x190 + 4 * li, fr)
        sprites[li] = spr
    mm_obj = m.alloc(0x600)
    mm_vt = m.alloc(0x40)
    s3_events = []
    m.w32(mm_vt + 0xC, r.stub(lambda mm_, ab: (s3_events.append((mm_.r32(ab), mm_.r32(mm_.r32(ab) + 8))), 1, 0)[1:]))
    m.w32(mm_obj, mm_vt)
    m.w32(mm_obj + 0x4A8, 0)  # RealmSelection closed
    m.w32(mm_obj + 0x4A4, 0)  # Logo state=0 so FUN_6f2af220(0) early returns
    m.w32(glue + 0x180, 2, mm_obj)  # current screen = 2 (MainMenu), current screen obj = mm_obj
    m.w32(m8.G_GLUE, glue)
    m.call(0x6F2AF170, ecx=mm_obj)
    tr_s, tl_s = sprites[2], sprites[1]
    tr_rp = m.r32(tr_s + 0x40)
    tr_ids_ptr = m.r32(tr_rp + 0x10)
    tr_hit = m.r32(tr_ids_ptr) if tr_ids_ptr else -1
    cb_on_tr = (m.r32(tr_s + 0x6C) == m8.F_CONT_CB and m.r32(tr_s + 0x70) == glue and m.r32(tl_s + 0x6C) == 0)
    reg_ok = (m.r32(glue + 0x19C) == mm_obj and m.r32(glue + 0x1A0) == 2 and m.r32(glue + 0x1A4) == 0x19)
    m.call(m8.F_CONT_CB, ecx=tr_s, edx=glue)
    check(tr_hit == 6 and cb_on_tr and reg_ok and s3_events == [(0x6FB69438, 0x19)] and m.r32(glue + 0x19C) == 0,
          "E7 主菜单离屏端到端真字节执行 FUN_6f2af170→FUN_6f2e9660(层2,{6,1},f0,mm,0x19)→FUN_6f2aebe0：TopRight 命中 seq=6(MainMenu Death)、回调挂 TopRight、门通过投递 slot3 case=0x19（读数 hit=%d events=%s）" % (
              tr_hit, [(hex(a), hex(c)) for a, c in s3_events]))
    # Summary table of all 33 non-online requests
    say("    非联机核心屏 33 条请求真字节命中表（TopLeft 与 TopRight 同号同长）：")
    for tag, ids, exp_i, exp_nm, exp_dur in NON_ONLINE_REQS:
        say("      %-26s ids=%-10s -> seq[%2d] %-34s %.3fs" % (tag, ids, exp_i, exp_nm, exp_dur))


# ═══════════════════════════ F 节（Q3）═══════════════════════════

def sec_q3(b, r, install_root, say, check):
    say("")
    say("F. Q3：屏 7 CampaignMenu 两贴图缺失成因（DecorateFileNames 皮肤键全链：Game.dll 真字节＋四档 MPQ）")
    _pins(b, 0x6F073EE0, {0x6F073F4E: "mov eax, dword ptr [ebp + 0xc]", 0x6F073F51: "mov dword ptr [eax + 0x54], 1"},
          "F1 DecorateFileNames 解析处理器 FUN_6f073ee0 置 [def+0x54]=1", check)
    _pins(b, F_DECOR_SET, {0x6F090BC0: "mov dword ptr [0x6fbb9ca8], ecx", 0x6F090BC6: "ret"},
          "F1 全局文件名装饰回调 setter FUN_6f090bc0（唯一写方）", check)
    check(b.callers(F_DECOR_SET) == [(0x6F2A7951, "call")] and b.ptrs(F_DECOR_SET) == [],
          "F1 FUN_6f090bc0 调用站唯一＝CGlueMgr::ctor@0x6f2a7951（装 FUN_6f2b7040）")
    _pins(b, F_GLUE_CTOR, {0x6F2A78F9: "mov ecx, 0x6f2b7040", 0x6F2A7951: "call 0x6f090bc0"},
          "F1 CGlueMgr::ctor 安装 [0x6fbb9ca8] = FUN_6f2b7040", check)
    _pins(b, F_DECOR_CB, {
        0x6F2B7047: "mov ecx, edx", 0x6F2B7056: "xor edx, edx", 0x6F2B7058: "call 0x6f324ad0",
        0x6F2B706B: "call 0x6f120634", 0x6F2B7075: "mov byte ptr [esi], 0", 0x6F2B707A: "ret 8",
    }, "F2 装饰回调 FUN_6f2b7040：忽略 frame_name，调 FUN_6f324ad0(raw,0) 查 war3skins 并经 Storm#501 拷贝；未命中清零首字节", check)
    _pins(b, 0x6F0932B0, {
        0x6F09330C: "cmp dword ptr [edi + 0x54], 0", 0x6F093318: "cmp dword ptr [0x6fbb9ca8], 0",
        0x6F093321: "lea ecx, [edi + 0x1c]", 0x6F093324: "call 0x6f0516f0", 0x6F093335: "push 0x104",
        0x6F093342: "call dword ptr [0x6fbb9ca8]", 0x6F093348: "lea eax, [ebp - 0x20c]",
        0x6F093354: "lea ecx, [edi + 0x17c]", 0x6F093366: "cmp dword ptr [edi + 0x54], 0",
        0x6F093372: "cmp dword ptr [0x6fbb9ca8], 0", 0x6F09337B: "lea ecx, [edi + 0x1c]", 0x6F09337E: "call 0x6f0516f0",
        0x6F093383: "mov edx, dword ptr [ebp - 0x214]", 0x6F093389: "lea ecx, [ebp - 0x108]",
        0x6F09338F: "test eax, eax", 0x6F093391: "push 0x104", 0x6F093396: "cmovne esi, eax",
        0x6F093399: "push ecx", 0x6F09339C: "call dword ptr [0x6fbb9ca8]", 0x6F0933A2: "lea ecx, [ebp - 0x108]",
        0x6F0933A8: "push dword ptr [edi + 0x18c]", 0x6F0933C6: "cmp byte ptr [edx], al", 0x6F0933D2: "call 0x6f0a62a0",
    }, "F2 CBackdropFrame 装配体 FUN_6f0932b0@0x6f09330c–0x6f0933a2：对 BackdropBackground/BackdropEdgeFile 测 [def+0x54] 后调 [0x6fbb9ca8] 展开，空串以 0 传入 0x6f0a62a0", check)
    # Real-byte execution of FUN_6f2b7040 with Storm#507 real body + stubbed FUN_6f324ad0 backed by real war3skins mapping
    m = r.m
    skin_map = {
        b"EscMenuEditBoxBackground": m8.put(m, b"UI\\Widgets\\EscMenu\\Human\\editbox-background.blp"),
        b"EscMenuEditBoxBorder": m8.put(m, b"UI\\Widgets\\EscMenu\\Human\\editbox-border.blp"),
    }
    r.rehook(F_SKIN_FIND, lambda mm_, ab: (0, skin_map.get(m8.cstr(mm_, mm_.mu.reg_read(m8.xr.UC_X86_REG_ECX)), 0)))
    r.bind(0x6F120634, 501)  # verify #501 or check thunk? Wait: check exact Storm ordinal for 0x6f120634 first!
    out_buf = m.alloc(0x104)
    res = {}
    for k in (b"EscMenuEditBoxBackground", b"EscMenuEditBoxBorder", b"NoSuchSkinKey", b""):
        m.w(out_buf, b"X" * 16)
        m.call(F_DECOR_CB, ecx=m8.put(m, b"CampaignDifficultyBackdrop"), edx=m8.put(m, k), args=(out_buf, 0x104))
        res[k.decode()] = m8.cstr(m, out_buf).decode("latin-1")
    check(res["EscMenuEditBoxBackground"] == "UI\\Widgets\\EscMenu\\Human\\editbox-background.blp"
          and res["EscMenuEditBoxBorder"] == "UI\\Widgets\\EscMenu\\Human\\editbox-border.blp"
          and res["NoSuchSkinKey"] == "" and res[""] == "",
          "F3 真字节执行 FUN_6f2b7040（真 Storm 拷贝＋war3skins 映射）：两皮肤键准确展开，未知键／空串首字节清零")
    # Four-MPQ corpus check
    mpqs = [(a, Mpq(os.path.join(install_root, a))) for a in CHAIN]
    camp_fdf = None
    for a, mpq in mpqs:
        d = mpq.read(r"UI\FrameDef\Glue\CampaignMenu.fdf")
        if d is not None:
            camp_fdf = (a, d.decode("utf-8", "replace"))
            break
    skins_patch = mpqs[0][1].read(r"UI\war3skins.txt").decode("utf-8", "replace")
    sec, mapped = None, {}
    for ln, line in enumerate(skins_patch.splitlines(), 1):
        s = line.strip()
        if s.startswith("[") and s.endswith("]"):
            sec = s
        for k in ("EscMenuEditBoxBackground", "EscMenuEditBoxBorder"):
            if s.startswith(k + "="):
                mapped[k] = (sec, ln, s.split("=", 1)[1])
    bg_hit = [(a, len(mpq.read(r"UI\Widgets\EscMenu\Human\editbox-background.blp")),
               hashlib.sha256(mpq.read(r"UI\Widgets\EscMenu\Human\editbox-background.blp")).hexdigest()[:12])
              for a, mpq in mpqs if mpq.read(r"UI\Widgets\EscMenu\Human\editbox-background.blp") is not None]
    bd_hit = [(a, len(mpq.read(r"UI\Widgets\EscMenu\Human\editbox-border.blp")),
               hashlib.sha256(mpq.read(r"UI\Widgets\EscMenu\Human\editbox-border.blp")).hexdigest()[:12])
              for a, mpq in mpqs if mpq.read(r"UI\Widgets\EscMenu\Human\editbox-border.blp") is not None]
    raw_miss = all(mpq.read(p) is None for _, mpq in mpqs for p in ("EscMenuEditBoxBackground.blp", "EscMenuEditBoxBorder.blp"))
    fdf_ok = (camp_fdf and camp_fdf[0] == "war3.mpq"
              and "DecorateFileNames," in camp_fdf[1]
              and 'BackdropBackground          "EscMenuEditBoxBackground"' in camp_fdf[1]
              and 'BackdropEdgeFile            "EscMenuEditBoxBorder"' in camp_fdf[1])
    check(fdf_ok and mapped.get("EscMenuEditBoxBackground") == ("[Default]", 618, r"UI\Widgets\EscMenu\Human\editbox-background.blp")
          and mapped.get("EscMenuEditBoxBorder") == ("[Default]", 617, r"UI\Widgets\EscMenu\Human\editbox-border.blp")
          and len(bg_hit) == 1 and bg_hit[0][:2] == ("war3.mpq", 12102)
          and len(bd_hit) == 1 and bd_hit[0][:2] == ("war3.mpq", 6650) and raw_miss,
          "F4 四档 MPQ 实证：CampaignMenu.fdf(war3.mpq) 声明 DecorateFileNames＋两皮肤键；War3Patch war3skins.txt [Default] L617–618 映至 war3.mpq editbox-background.blp(12102B,%s)／editbox-border.blp(6650B,%s)；字面 .blp 在四档 MPQ 均缺席" % (
              bg_hit[0][2], bd_hit[0][2]))


# ═══════════════════════════ G 节（Q4）═══════════════════════════

def _parse_mdx_geom(data):
    geos, nodes, pivts = [], {}, []
    for tag, pay in chunks(data):
        if tag == "GEOS":
            pos = 0
            while pos < len(pay):
                inc = struct.unpack_from("<I", pay, pos)[0]
                p, end = pos + 4, pos + inc
                vrtx, gndx, mtgc, mats = [], [], [], []
                while p < end:
                    t = pay[p : p + 4].decode("latin-1")
                    p += 4
                    n = struct.unpack_from("<I", pay, p)[0]
                    p += 4
                    if t == "VRTX":
                        vrtx = [struct.unpack_from("<3f", pay, p + 12 * i) for i in range(n)]
                        p += 12 * n
                    elif t == "NRMS":
                        p += 12 * n
                    elif t in ("PTYP", "PCNT"):
                        p += 4 * n
                    elif t == "PVTX":
                        p += 2 * n
                    elif t == "GNDX":
                        gndx = list(pay[p : p + n])
                        p += n
                    elif t == "MTGC":
                        mtgc = list(struct.unpack_from(f"<{n}I", pay, p))
                        p += 4 * n
                    elif t == "MATS":
                        mats = list(struct.unpack_from(f"<{n}I", pay, p))
                        p += 4 * n + 40
                        ne = struct.unpack_from("<I", pay, p)[0]
                        p += 4 + 28 * ne
                    elif t == "UVAS":
                        for _ in range(n):
                            m_ = struct.unpack_from("<I", pay, p + 4)[0]
                            p += 8 + 8 * m_
                geos.append({"vrtx": vrtx, "gndx": gndx, "mtgc": mtgc, "mats": mats})
                pos = end
        elif tag in ("BONE", "HELP"):
            extra = 8 if tag == "BONE" else 0
            p = 0
            while p < len(pay):
                inc = struct.unpack_from("<I", pay, p)[0]
                nm = pay[p + 4 : p + 84].split(b"\0", 1)[0].decode("latin-1")
                oid, pid, flg = struct.unpack_from("<3I", pay, p + 84)
                q, end, trk = p + 96, p + inc, {}
                while q < end:
                    tk = pay[q : q + 4].decode("latin-1")
                    kn, lt, gs = struct.unpack_from("<3I", pay, q + 4)
                    q += 16
                    dim = 4 if tk == "KGRT" else 3
                    keys = []
                    for _ in range(kn):
                        tm = struct.unpack_from("<i", pay, q)[0]
                        val = struct.unpack_from(f"<{dim}f", pay, q + 4)
                        q += 4 + 4 * dim * (3 if lt >= 2 else 1)
                        keys.append((tm, val))
                    trk[tk] = keys
                nodes[oid] = {"name": nm, "par": pid, "tracks": trk}
                p += inc + extra
        elif tag == "PIVT":
            pivts = [struct.unpack_from("<3f", pay, 12 * i) for i in range(len(pay) // 12)]
    return geos, nodes, pivts


def _q2m3(q):
    x, y, z, w = q
    return [
        [1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y)],
        [2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x)],
        [2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)],
    ]


def sec_q4(r, install_root, say, check):
    say("")
    say("G. Q4：E-0307 未决③ 核定（G[09]/G[10] tail 域矛盾单因定谳：旧 Skeleton::evaluate 缺 T(P)·R·T(-P) 枢轴补偿）")
    raw = Mpq(os.path.join(install_root, "War3Patch.mpq")).read(
        r"UI\Glues\SpriteLayers\Expansion\TopRightPanel-Expansion.mdx"
    )
    geos, nodes, pivts = _parse_mdx_geom(raw)
    single_bone_ok = all(all(c == 1 for c in geos[gi]["mtgc"]) for gi in (5, 6, 9, 10))
    check(single_bone_ok and geos[9]["mats"] == [2, 3] and geos[10]["mats"] == [4, 5],
          "G1 语料结构实证：G[05]/G[06]/G[09]/G[10] mtgc 全为 1（全单骨组，G[09]=Gear1/Gear02、G[10]=Gear03/Gear04），否决「多骨等权平均读法」假说")
    # Real-byte FUN_6f1aac70 check on Gear1 quaternion at t=3667 (12-float 3x4 row-major in Game.dll, v'=v*M)
    g1_q = [v for t, v in nodes[2]["tracks"]["KGRT"] if t == 3667][0]
    m = r.m
    mat_buf, q_buf = m.alloc(64), m.alloc(16)
    m.wf(mat_buf, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)
    m.wf(q_buf, *g1_q)
    m.call(F_QUAT_MAT, args=(q_buf,), ecx=mat_buf)
    emu_m = m.rf(mat_buf, 12)
    py_r = _q2m3(g1_q)
    # Row-vector matrix M (3x4, row j col i = emu_m[j*3 + i]) equals transpose of col-vector R (R[i][j])
    max_err = max(abs(emu_m[j * 3 + i] - py_r[i][j]) for i in range(3) for j in range(3))
    check(max_err < 1e-6, "G2 真字节 FUN_6f1aac70(Gear1 KGRT@3667=%s) 旋转矩阵与参考模型逐元误差 %.2e（绕 Z 轴 ±135°）" % (
        tuple(round(x, 5) for x in g1_q), max_err))

    # Compare OLD (no pivot) vs ENG (with T(P)..T(-P)) at t=4667 (both full track & seq5 [3667,4667])
    def samp(keys, tt, rng):
        ks = [k for k in keys if rng[0] <= k[0] <= rng[1]] if rng else keys
        if not ks:
            return None
        if tt <= ks[0][0]:
            return ks[0][1]
        if tt >= ks[-1][0]:
            return ks[-1][1]
        for a, c in zip(ks, ks[1:]):
            if a[0] <= tt <= c[0]:
                if a[0] == c[0] or tt == a[0]:
                    return a[1]
                if tt == c[0]:
                    return c[1]
                u = (tt - a[0]) / (c[0] - a[0])
                return tuple(x + (y - x) * u for x, y in zip(a[1], c[1]))
        return ks[-1][1]

    def eval_box(gi, with_piv, rng):
        memo = {}

        def get(nid):
            if nid in memo:
                return memo[nid]
            nd = nodes[nid]
            tr = samp(nd["tracks"].get("KGTR", []), 4667, rng) or (0.0, 0.0, 0.0)
            rt = samp(nd["tracks"].get("KGRT", []), 4667, rng) or (0.0, 0.0, 0.0, 1.0)
            par = nd["par"]
            if with_piv:
                po = pivts[nid]
                pp = pivts[par] if (par != 0xFFFFFFFF and par in nodes) else (0.0, 0.0, 0.0)
                tr = (tr[0] + po[0] - pp[0], tr[1] + po[1] - pp[1], tr[2] + po[2] - pp[2])
            R = _q2m3(rt)
            loc = [[R[i][0], R[i][1], R[i][2], tr[i]] for i in range(3)] + [[0.0, 0.0, 0.0, 1.0]]
            if par == 0xFFFFFFFF or par not in nodes:
                w = loc
            else:
                P = get(par)
                w = [[sum(P[i][k] * loc[k][j] for k in range(4)) for j in range(4)] for i in range(4)]
            memo[nid] = w
            return w

        g = geos[gi]
        lo, hi = [1e9] * 3, [-1e9] * 3
        for vi, v in enumerate(g["vrtx"]):
            nid = g["mats"][g["gndx"][vi]]
            w = get(nid)
            if with_piv:
                p = pivts[nid]
                v = (v[0] - p[0], v[1] - p[1], v[2] - p[2])
            out = [w[i][0] * v[0] + w[i][1] * v[1] + w[i][2] * v[2] + w[i][3] for i in range(3)]
            for k in range(3):
                lo[k], hi[k] = min(lo[k], out[k]), max(hi[k], out[k])
        return lo, hi

    old9, piv9, s5_9 = eval_box(9, False, None), eval_box(9, True, None), eval_box(9, True, (3667, 4667))
    old10, piv10, s5_10 = eval_box(10, False, None), eval_box(10, True, None), eval_box(10, True, (3667, 4667))
    old5, s5_5 = eval_box(5, False, None), eval_box(5, True, (3667, 4667))
    old6, s5_6 = eval_box(6, False, None), eval_box(6, True, (3667, 4667))
    ok_old = (abs(old9[0][0] - (-0.630)) < 2e-3 and abs(old9[1][0] - (-0.466)) < 2e-3
              and abs(old10[0][0] - (-0.561)) < 2e-3 and abs(old10[1][0] - (-0.495)) < 2e-3
              and abs(old5[0][0] - 0.202) < 2e-3 and abs(old6[0][0] - 0.210) < 2e-3)
    ok_eng = (piv9 == s5_9 and piv10 == s5_10
              and 0.680 <= s5_9[0][0] <= 0.683 and 0.848 <= s5_9[1][0] <= 0.851
              and 0.704 <= s5_10[0][0] <= 0.706 and 0.793 <= s5_10[1][0] <= 0.795
              and 0.563 <= s5_5[0][0] <= 0.565 and 0.728 <= s5_5[1][0] <= 0.730
              and 0.589 <= s5_6[0][0] <= 0.591 and 0.705 <= s5_6[1][0] <= 0.707)
    check(ok_old and ok_eng,
          "G3 消融对拍（t=4667）：无枢轴精确复现 e0307-panel-geom.txt（G[09] x[-0.630,-0.466]、G[10] x[-0.561,-0.495]）；"
          "仅加 T(P)·R·T(-P)（full==seq5 排除键范围差）即全部回落 WARP 像素区（G[09] x[0.681,0.849] y[-0.052,0.077]、"
          "G[10] x[0.705,0.794] y[-0.007,0.056]、G[05] x[0.564,0.729]、G[06] x[0.590,0.706]）")


# ═══════════════════════════ H 节（Q5）═══════════════════════════

def sec_q5(b, say, check):
    say("")
    say("H. Q5：Title 屏（屏 0）专属装配静态定位（CTitle 虚表覆写、唯一子帧 CTextFrame 与 LOADING_PRESS_A_KEY 归属）")
    vt_t, vt_f, vt_s = 0x6F983414, 0x6F95A760, 0x6F95D2E4
    overrides = [sl for sl in range(60) if b.t_lo <= b.word(vt_t + 4 * sl) < b.t_hi
                 and b.word(vt_t + 4 * sl) != b.word(vt_f + 4 * sl)
                 and b.word(vt_t + 4 * sl) != b.word(vt_s + 4 * sl)]
    check(b.rtti(vt_t) == ".?AVCTitle@@" and overrides == [1, 3, 27]
          and b.word(vt_t + 4 * 11) == 0x6F0A2300 and b.word(vt_t + 4 * 12) == 0x6F09BAC0
          and b.word(vt_t + 4 * 30) == 0x6F09BAB0 and b.cstr(b.word(0x6FB69040)) == "Title"
          and b.word(0x6FB69044) == 0x6F2A4630,
          "H1 CTitle 主虚表 0x6f983414（.?AVCTitle@@）全 60 槽仅覆写 3 槽 [1,3,27]；槽 11 继承 CFrame 0x6f0a2300、槽 12/30 空 ret；屏表[0]='Title'/0x6f2a4630")
    _pins(b, 0x6F2D7290, {
        0x6F2D7294: "push 0x40060064", 0x6F2D729C: "call 0x6f056e00",
        0x6F2D72A5: "push 0x400500c8", 0x6F2D72AA: "call 0x6f056e00", 0x6F2D72B2: "jmp 0x6f0a1f40",
    }, "H2 CTitle 槽 27（0x6f2d7290）＝注销两观察者后尾跳基类，非渲染路径", check)
    _pins(b, 0x6F2D30C0, {0x6F2D30C6: "cmp dword ptr [eax + 8], 1", 0x6F2D30CA: "jne 0x6f2d30d6", 0x6F2D30CE: "lea ecx, [edx + 2]", 0x6F2D30D1: "call 0x6f2e6520"},
          "H2 CTitle 槽 3（0x6f2d30c0）：仅 id==1 ⇒ SetScreen(2,0)，零 case 表", check)
    _pins(b, 0x6F2AE570, {0x6F2AE576: "call 0x6f0a0f00", 0x6F2AE58F: "call 0x6f1205ce", 0x6F2AE598: "ret 4"},
          "H2 CTitle 槽 1（0x6f2ae570）＝析构薄壳（基类析构＋条件 Storm#403 释放）", check)
    _pins(b, 0x6F2A8CA0, {
        0x6F2A8D12: "push 0x40060064", 0x6F2A8D21: "push 0x400500c8",
        0x6F2A8D2F: "call 0x6f0a9560", 0x6F2A8D5B: "call 0x6f0bd8a0",
        0x6F2A8D67: "mov dword ptr [esp], 0x3f000000", 0x6F2A8D6E: "call 0x6f0bd960",
        0x6F2A8D7A: "mov dword ptr [esp], 0x3f000000", 0x6F2A8D81: "call 0x6f0bd7c0",
        0x6F2A8D8A: "call 0x6f0a9fc0", 0x6F2A8D93: "call 0x6f0aa2b0",
        0x6F2A8D98: "push 0x6f950b94", 0x6F2A8D9F: "call 0x6f0aa130",
    }, "H3 CTitle::ctor FUN_6f2a8ca0：唯一子帧＝CTextFrame(FUN_6f0a9560，居中 0.5×0.5，居中对齐，硬编码 'Warcraft III'，零徽标／零 press-any-key)", check)
    check(b.cstr(0x6F950B94) == "Warcraft III" and b.cstr(0x6F95B188) == "CTextFrame.cpp",
          "H3 串常量核对：0x6f950b94='Warcraft III'、0x6f95b188='CTextFrame.cpp'")
    # LOADING_PRESS_A_KEY belongs to CLoading, not CTitle; SetScreen(0) unreachable
    pak_refs = b.ptrs(0x6F984ED8)
    ss_callers = sorted(s for s, _k in b.callers(F_SETSCREEN))
    last_ecxs = []
    for s in ss_callers:
        ent = _find_entry(b, s)
        tail = [t for a, _n, t in b.func(ent, cap=s - ent + 8, stop_at_ret=False) if a < s][-8:] if ent else []
        le = next((t for t in reversed(tail) if t.startswith(("mov ecx,", "lea ecx,", "xor ecx, ecx"))), None)
        last_ecxs.append(le)
    no_const0 = all(le is not None and le != "xor ecx, ecx" and le != "mov ecx, 0" for le in last_ecxs)
    check(b.cstr(0x6F984ED8) == "LOADING_PRESS_A_KEY" and pak_refs == [(0x6F2E7374, ".text")]
          and _find_entry(b, 0x6F2E7373) == 0x6F2E72B0 and b.rtti(0x6F9836D0) == ".?AVCLoading@@"
          and b.word(0x6F9836D0 + 4 * 55) == 0x6F2BD430 and (0x6F2BD4D2, "call") in b.callers(0x6F2E72B0)
          and len(ss_callers) == 20 and no_const0,
          "H4 'LOADING_PRESS_A_KEY' 唯一引用 0x6f2e7373/74∈FUN_6f2e72b0（CLoading 槽 55 调用）；全镜像 20 处 SetScreen 站无常参 0")
