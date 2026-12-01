#!/usr/bin/env python3
"""probe_e0311_quest_board_static.py — E-0311 任务（Quest）／排行榜（Leaderboard）／多面板（Multiboard）静态取证探针（零桥）

覆盖 Q1–Q4 静态面：
  1) Game.dll 与 Storm.dll 身份核对，IAT 导入核验（MSVCR120!qsort / Storm!#508=strncmp / Storm!#509=_strnicmp）；
  2) 全量 13 个核心类 RTTI/COL/vtable/ctor/vt+0x5c 与 6 个 CAgent 派生类 CRT 精确 sizeof；
  3) Q1 任务系统：CQuest/CQuestItem/CQuestManager 布局、5 位标志掩码与初值 0x16、3 串路径（含 IconPath 绕过 TRIGSTR）、
     CQuest::vt+0x5c 递归清子项但不调 CAgent::vt+0x5c、FlashQuestDialogButton/ForceQuestDialogUpdate 刷新链；
  4) Q2 排行榜：CLeaderboardWar3 懒建门、CLeaderboard/CLeaderboardItemData 布局（含 showIcon 初值恒 0）、ARGB8888 打包、
     6 排序比较器与 MSVCR120!qsort + Storm!#508、CPlayer+0x2f0/2f4 绑定槽与本地玩家门、高度更新 24 行上限；
  5) Q3 多面板：CMultiboardWar3/CMultiboardItemWar3/CMultiboard/CMultiboardRowData/CMultiboardElementData 布局、
     SetRowCount 缩容递增下标 bug 与扩容 6 项拷贝、SetColumnCount 死循环清理与扩容 5 项拷贝（无 defaultItemValue）、
     E-0209 事件 0x1a0387/0x1a0388/0x1a0389 语义闭合与 CGameUI+0x3ac/+0x3b0 压制位；
  6) Q4 全部 75 个 native（Quest 21 + Leaderboard 27 + Multiboard 27）逐一入口指令核验与三类归档。

用法：
  python -I evidence/parsers/probe_e0311_quest_board_static.py [--write]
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

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage
from uc_emu32 import Machine

STORM_DLL_REL = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
NATIVE_TABLE_REL = os.path.join("crates", "war3", "src", "jass", "native_table.rs")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0311-quest-board-static.txt")


def dis_func(pe, va, max_insns=160):
    off = pe.va2off(va)
    buf = pe.data[off : off + max_insns * 12]
    out = []
    for ins in pe.md.disasm(buf, va):
        if ins.mnemonic == "int3":
            break
        out.append(ins)
        if ins.mnemonic in ("ret", "retn", "jmp") and len(out) >= 1:
            nxt_off = pe.va2off(ins.address + ins.size)
            if nxt_off is not None and pe.data[nxt_off] == 0xCC:
                break
        if len(out) >= max_insns:
            break
    return out


def has_insn(insns, mnem, op_sub=""):
    return any(i.mnemonic == mnem and op_sub in i.op_str for i in insns)


def read_cstr(pe, va, maxlen=96):
    off = pe.va2off(va)
    if off is None:
        return None
    end = pe.data.find(b"\x00", off, off + maxlen)
    if end == -1:
        return None
    return pe.data[off:end].decode("latin1", errors="replace")


def parse_75_natives():
    path = os.path.join(ROOT, NATIVE_TABLE_REL)
    text = open(path, "r", encoding="utf-8").read()
    pat = re.compile(
        r'n\(\s*"([^"]+)",\s*"([^"]+)",\s*(0x[0-9a-fA-F_]+),\s*(true|false),?\s*\)',
        re.DOTALL,
    )
    rows = []
    for m in pat.finditer(text):
        name, sig, va_s, _ = m.groups()
        if any(k in name for k in ("Quest", "Leaderboard", "Multiboard")) and not name.startswith(
            ("Save", "Load")
        ):
            rows.append((name, sig, int(va_s.replace("_", ""), 16)))
    return rows


# 全部 75 个 native 分类：
#   DATA_PURE  : 纯数据读写（无 UI 帧强依赖，可直接 headless 闭合）
#   DATA_UI    : 数据读写＋同步/触发 UI 帧（核心数据语义可 headless 闭合，UI 帧留渲染边界）
#   UI_ONLY    : 纯 UI 动作/全局 UI 压制（headless 仅记录状态或无操作）
NATIVE_CLASS = {
    # Quest (21)
    "CreateQuest": ("DATA_UI", "CQuestManager+0x28 尾插 CQuest(flags=0x16)；置 [gs+0x3c4]=1 并启用任务按钮"),
    "DestroyQuest": ("DATA_PURE", "CQuestManager+0x2c 摘链释放节点＋CQuest::vt+0x5c 递归清子项(不调自身 CAgent::vt+0x5c)"),
    "FlashQuestDialogButton": ("UI_ONLY", "[gs+0x3c4]=1→ForceQuestUpdate→EnableQuestBtn(1)→播 QuestLogModified＋未打开时闪烁"),
    "ForceQuestDialogUpdate": ("UI_ONLY", "仅 [gui+0x1b4]==[gui+0x240](任务框已开)时调 CQuestDialog::0x6f3abe30 重建"),
    "IsQuestCompleted": ("DATA_PURE", "读 CQuest+0x24 bit0(0x01)，null→0"),
    "IsQuestDiscovered": ("DATA_PURE", "读 CQuest+0x24 bit2(0x04)，null→0"),
    "IsQuestEnabled": ("DATA_PURE", "读 CQuest+0x24 bit4(0x10)，null→0"),
    "IsQuestFailed": ("DATA_PURE", "读 CQuest+0x24 bit3(0x08)，null→0"),
    "IsQuestItemCompleted": ("DATA_PURE", "读 CQuestItem+0x24 bit0(0x01)，null→0"),
    "IsQuestRequired": ("DATA_PURE", "读 CQuest+0x24 bit1(0x02)，null→0"),
    "QuestCreateItem": ("DATA_PURE", "分配 CQuestItem(flags=0) 并尾插 CQuest+0x2c 链表；null→0"),
    "QuestItemSetCompleted": ("DATA_PURE", "写 CQuestItem+0x24 bit0(0x01)，null→静默"),
    "QuestItemSetDescription": ("DATA_PURE", "0x6f1fba20(含 TRIGSTR)→写 CQuestItem+0x28 RCString"),
    "QuestSetCompleted": ("DATA_PURE", "写 CQuest+0x24 bit0(0x01)"),
    "QuestSetDescription": ("DATA_PURE", "0x6f1fba20(含 TRIGSTR)→写 CQuest+0x40 RCString"),
    "QuestSetDiscovered": ("DATA_PURE", "写 CQuest+0x24 bit2(0x04)"),
    "QuestSetEnabled": ("DATA_PURE", "写 CQuest+0x24 bit4(0x10)"),
    "QuestSetFailed": ("DATA_PURE", "写 CQuest+0x24 bit3(0x08)"),
    "QuestSetIconPath": ("DATA_PURE", "0x6f0516f0(原串无 TRIGSTR 展开)→写 CQuest+0x4c RCString"),
    "QuestSetRequired": ("DATA_PURE", "写 CQuest+0x24 bit1(0x02)"),
    "QuestSetTitle": ("DATA_PURE", "0x6f1fba20(含 TRIGSTR)→写 CQuest+0x34 RCString"),
    # Leaderboard (27)
    "CreateLeaderboard": ("DATA_PURE", "分配 CLeaderboardWar3(0x44B)；底层 CLeaderboard 帧延迟至首次 0x6f214320 懒建"),
    "DestroyLeaderboard": ("DATA_UI", "CLBWar3_Display(0)→CLBWar3::vt+0x5c(0x6f20ff10)卸载帧并调 CAgent::vt+0x5c"),
    "IsLeaderboardDisplayed": ("DATA_UI", "读 CLeaderboard 帧可见位 ([lb+0xb0]&3)==0；null→0"),
    "LeaderboardAddItem": ("DATA_UI", "分配 CLeaderboardItemData(0x70B)尾插列表；showIcon 恒 0，颜色取玩家队色 0x6f3266a0"),
    "LeaderboardClear": ("DATA_UI", "清空 CLeaderboardList 链表([+0x1f0]=0)并标脏"),
    "LeaderboardDisplay": ("DATA_UI", "仅当 lb==PlayerGetLeaderboard(LocalPlayer) 时切换显示并挂 CGameUI+0x3a8"),
    "LeaderboardGetItemCount": ("DATA_PURE", "读 CLeaderboardList+0x1f0；null→0"),
    "LeaderboardGetLabelText": ("DATA_UI", "读 LeaderboardTitle(+0x16c)文本转 JASS 串；null→0"),
    "LeaderboardGetPlayerIndex": ("DATA_PURE", "顺序扫链表匹配 item+0x64==player_slot；未找到或 null→-1"),
    "LeaderboardHasPlayerItem": ("DATA_PURE", "调 GetPlayerIndex!=-1；null→0"),
    "LeaderboardRemoveItem": ("DATA_UI", "按 0-based 索引删节点并 [list+0x1f0]--；越界静默"),
    "LeaderboardRemovePlayerItem": ("DATA_UI", "GetPlayerIndex→若!=-1 则 RemoveItem"),
    "LeaderboardSetItemLabel": ("DATA_UI", "0x6f1fba20→写 item+0x48 RCString 并标脏"),
    "LeaderboardSetItemLabelColor": ("DATA_UI", "ARGB8888 低8位截断→写 item+0x68 并标脏"),
    "LeaderboardSetItemStyle": ("DATA_UI", "依次写 item+0x58(showLabel)/+0x5c(showValue)/+0x60(showIcon)并标脏"),
    "LeaderboardSetItemValue": ("DATA_UI", "写 item+0x54(i32)并标脏"),
    "LeaderboardSetItemValueColor": ("DATA_UI", "ARGB8888 低8位截断→写 item+0x6c 并标脏"),
    "LeaderboardSetLabel": ("DATA_UI", "写标题帧+代理+0x30 缓存；非空串顺带 ShowTitle(1)否则 ShowTitle(0)"),
    "LeaderboardSetLabelColor": ("DATA_UI", "写默认+0x180 并遍历覆写全部现有项+0x68"),
    "LeaderboardSetSizeByItemCount": ("DATA_UI", "写 lb+0x194 并按 min(count,24)重算帧高(0x6f38e570)"),
    "LeaderboardSetStyle": ("DATA_UI", "写代理+0x3c/标题显隐+默认+0x188/+0x18c/+0x190 并批量覆写全部现有项"),
    "LeaderboardSetValueColor": ("DATA_UI", "写默认+0x184 并遍历覆写全部现有项+0x6c"),
    "LeaderboardSortItemsByLabel": ("DATA_UI", "拷贝数组→MSVCR120!qsort(Storm!#508 strncmp 大小写敏感)→清空重插"),
    "LeaderboardSortItemsByPlayer": ("DATA_UI", "拷贝数组→MSVCR120!qsort(item+0x64 差值)→清空重插"),
    "LeaderboardSortItemsByValue": ("DATA_UI", "拷贝数组→MSVCR120!qsort(item+0x54 差值)→清空重插"),
    "PlayerGetLeaderboard": ("DATA_PURE", "读 CPlayer+0x2f0/2f4 CAgentPtr 句柄对并经 0x6f2651d0 转 Hleaderboard；null→0"),
    "PlayerSetLeaderboard": ("DATA_UI", "写 CPlayer+0x2f0/2f4；若目标玩家为本地玩家则自动 CLBWar3_Display(1)"),
    # Multiboard (27)
    "CreateMultiboard": ("DATA_PURE", "分配 CMultiboardWar3(0x50B)；底层 CMultiboard 帧延迟至首次 0x6f2143d0 懒建"),
    "DestroyMultiboard": ("DATA_UI", "CMBWar3::vt+0x5c(0x6f20ff40)卸载帧并调 CAgent::vt+0x5c"),
    "IsMultiboardDisplayed": ("DATA_PURE", "直读 CMultiboardWar3+0x28；null→0"),
    "IsMultiboardMinimized": ("DATA_PURE", "直读 CMultiboardWar3+0x2c；null→0"),
    "MultiboardClear": ("DATA_UI", "依次 SetRowCount(0)→SetColumnCount(0)"),
    "MultiboardDisplay": ("DATA_UI", "写代理+0x28→重算布局→CGameUI::SetMultiboard(+0x3ac，受 +0x3b0 压制门控制)"),
    "MultiboardGetColumnCount": ("DATA_PURE", "直读 CMultiboardWar3+0x4c；null→0"),
    "MultiboardGetItem": ("DATA_PURE", "分配 CMultiboardItemWar3(0x30B)持板强引用+0x24 及坐标(+0x28=row,+0x2c=col)；不校验越界"),
    "MultiboardGetRowCount": ("DATA_PURE", "直读 CMultiboardWar3+0x48；null→0"),
    "MultiboardGetTitleText": ("DATA_PURE", "直读 CMultiboardWar3+0x38 RCString 转 JASS 串；null→0"),
    "MultiboardMinimize": ("DATA_UI", "写代理+0x2c→触发 CMultiboard 0x6f3c10b0(最小化)/0x6f3c0fb0(展开)"),
    "MultiboardReleaseItem": ("DATA_PURE", "调 CMultiboardItemWar3::vt+0x5c(0x6f0385d0)释放代理句柄，不销毁网格单元"),
    "MultiboardSetColumnCount": ("DATA_UI", "写代理+0x4c→逐行改列宽(缩容释放尾格；扩容留旧格，新格拷贝 5 缺省项不含 defaultValue)"),
    "MultiboardSetItemIcon": ("DATA_UI", "查格(row,col)→0x6f1fba20 写 elem+0x20 并标脏；越界静默"),
    "MultiboardSetItemStyle": ("DATA_UI", "查格→依次写 elem+0x18(showValue)与 elem+0x1c(showIcon)并标脏"),
    "MultiboardSetItemValue": ("DATA_UI", "查格→0x6f1fba20 写 elem+0x08 并标脏"),
    "MultiboardSetItemValueColor": ("DATA_UI", "ARGB8888 低8位截断→查格写 elem+0x14 并标脏"),
    "MultiboardSetItemWidth": ("DATA_UI", "解指针 f32→查格写 elem+0x2c 并标脏"),
    "MultiboardSetItemsIcon": ("DATA_UI", "更新默认+0x184 并遍历全部现有格写 elem+0x20"),
    "MultiboardSetItemsStyle": ("DATA_UI", "更新默认+0x17c/+0x180 并遍历全部现有格写 elem+0x18/+0x1c"),
    "MultiboardSetItemsValue": ("DATA_UI", "更新默认+0x16c 并遍历全部现有格写 elem+0x08"),
    "MultiboardSetItemsValueColor": ("DATA_UI", "ARGB8888 低8位截断→更新默认+0x178 并遍历全部现有格写 elem+0x14"),
    "MultiboardSetItemsWidth": ("DATA_UI", "解指针 f32→更新默认+0x190 并遍历全部现有格写 elem+0x2c"),
    "MultiboardSetRowCount": ("DATA_UI", "写代理+0x48→缩容递增下标删行(原版残留 bug)／扩容新建行并拷贝全部 6 缺省项"),
    "MultiboardSetTitleText": ("DATA_UI", "0x6f1fba20→写代理+0x38 并同步标题帧+重算布局"),
    "MultiboardSetTitleTextColor": ("DATA_UI", "ARGB8888 低8位截断→写代理+0x44 并同步标题帧色"),
    "MultiboardSuppressDisplay": ("UI_ONLY", "写 CGameUI+0x3b0 压制位并重调 SetMultiboard(+0x3ac)"),
}


def main():
    write_mode = "--write" in sys.argv
    game_path = os.path.join(ROOT, GAME_DLL_REL)
    storm_path = os.path.join(ROOT, STORM_DLL_REL)
    pe = PeImage(game_path)
    gm = Machine(game_path)
    sm = Machine(storm_path)

    checks = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    lines = []
    lines.append("# E-0311 任务（Quest）／排行榜（Leaderboard）／多面板（Multiboard）静态取证摘要")
    lines.append(f"Game.dll sha256: {pe.sha256}")
    storm_sha = hashlib.sha256(sm.data).hexdigest()
    lines.append(f"Storm.dll sha256: {storm_sha}")
    chk("game_dll_sha256", pe.sha256 == EXPECTED_GAME_SHA256, pe.sha256)

    # 1. IAT resolution (Game.dll & Storm.dll)
    g_imap = {slot: (dll, nm) for dll, nm, slot, _ in gm.imports}
    s_imap = {slot: (dll, nm) for dll, nm, slot, _ in sm.imports}
    lines.append("\n## 1. 关键 IAT 导入核验")
    for slot, exp, tag in [
        (0x6F94E42C, ("MSVCR120.dll", "qsort"), "iat_game_qsort"),
        (0x6F94E70C, ("Storm.dll", "#508"), "iat_game_storm508"),
        (0x6F94E678, ("Storm.dll", "#401"), "iat_game_storm401"),
        (0x6F94E5C8, ("Storm.dll", "#403"), "iat_game_storm403"),
    ]:
        got = g_imap.get(slot)
        chk(tag, got == exp, f"got={got} exp={exp}")
        lines.append(f"  Game.dll  IAT 0x{slot:08x} -> {got}")

    # Verify Storm.dll #508 (0x1503a640 -> 0x150412c4) and #509 (0x1503a680 -> 0x150412c0)
    s508_imp = s_imap.get(0x150412C4)
    s509_imp = s_imap.get(0x150412C0)
    chk("storm_508_strncmp", s508_imp == ("MSVCR120.dll", "strncmp"), str(s508_imp))
    chk("storm_509_strnicmp", s509_imp == ("MSVCR120.dll", "_strnicmp"), str(s509_imp))
    lines.append(f"  Storm.dll #508 (0x1503a640) -> IAT 0x150412c4 = {s508_imp} (大小写敏感)")
    lines.append(f"  Storm.dll #509 (0x1503a680) -> IAT 0x150412c0 = {s509_imp} (大小写不敏感)")

    # 2. RTTI + vtable + CRT sizeof verification
    rdata = [s for s in pe.secs if s[0] == ".rdata"][0]
    data_sec = [s for s in pe.secs if s[0] == ".data"][0]
    d_va, _, d_raw, d_rsz = data_sec[1], data_sec[2], data_sec[3], data_sec[4]
    r_va, _, r_raw, r_rsz = rdata[1], rdata[2], rdata[3], rdata[4]
    dchunk = pe.data[d_raw : d_raw + d_rsz]
    rchunk = pe.data[r_raw : r_raw + r_rsz]

    td_map = {}
    for m in re.finditer(rb"\.\?A[VU]([A-Za-z0-9_]*(?:Quest|Leaderboard|Multiboard)[A-Za-z0-9_]*)@@\x00", dchunk):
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

    lines.append("\n## 2. 13 核心类 RTTI / vtable / sizeof 核验")
    expected_vts = [
        ("CQuest", 0x6F9703C0),
        ("CQuestItem", 0x6F9702A8),
        ("CQuestManager", 0x6F97044C),
        ("CLeaderboardWar3", 0x6F970918),
        ("CMultiboardWar3", 0x6F970A24),
        ("CMultiboardItemWar3", 0x6F970AB4),
        ("CLeaderboard", 0x6F99293C),
        ("CLeaderboardItemData", 0x6F992638),
        ("CLeaderboardList", 0x6F992644),
        ("CMultiboard", 0x6F99532C),
        ("CMultiboardRowData", 0x6F995028),
        ("CMultiboardElementData", 0x6F99501C),
        ("CMultiboardList", 0x6F995184),
    ]
    for cls, exp_vt in expected_vts:
        got_vt = vt_map.get(cls, 0)
        chk(f"rtti_{cls}", got_vt == exp_vt, f"got=0x{got_vt:08x} exp=0x{exp_vt:08x}")
        lines.append(f"  {cls:26s} vt=0x{got_vt:08x}")

    # CRT sizeof for the 6 CAgent classes + vt+0x5c
    agent_specs = [
        ("CQuest", 0x6F006BD0, 0x58, 0x6F9703C0, 0x6F200E00, 0x6F210000),
        ("CQuestItem", 0x6F006B70, 0x34, 0x6F9702A8, 0x6F200F20, 0x6F0385D0),
        ("CQuestManager", 0x6F006BA0, 0x3C, 0x6F97044C, 0x6F200FD0, 0x6F2100F0),
        ("CLeaderboardWar3", 0x6F006AE0, 0x44, 0x6F970918, 0x6F2008B0, 0x6F20FF10),
        ("CMultiboardWar3", 0x6F006B40, 0x50, 0x6F970A24, 0x6F200A20, 0x6F20FF40),
        ("CMultiboardItemWar3", 0x6F006B10, 0x30, 0x6F970AB4, 0x6F200990, 0x6F0385D0),
    ]
    lines.append("\n## 3. 六个 CAgent 派生类 CRT 池 sizeof 与 vt+0x5c 槽")
    for cls, crt_va, exp_sz, vt, ctor, exp_s23 in agent_specs:
        insns = dis_func(pe, crt_va, 12)
        got_sz = None
        for ins in insns:
            if ins.mnemonic == "push" and ins.op_str.startswith("0x"):
                v = int(ins.op_str, 16)
                if 0x10 <= v <= 0x200:
                    got_sz = v
                    break
        s23 = pe.u32(vt + 0x5C)
        chk(f"sizeof_{cls}", got_sz == exp_sz, f"got={got_sz} exp={exp_sz}")
        chk(f"s23_{cls}", s23 == exp_s23, f"got=0x{s23:08x} exp=0x{exp_s23:08x}")
        lines.append(
            f"  {cls:22s} crt=0x{crt_va:08x} sizeof=0x{got_sz:x}({got_sz}B) ctor=0x{ctor:08x} vt+0x5c=0x{s23:08x}"
        )

    # 4. Q1 Quest static fingerprints
    lines.append("\n## 4. Q1 任务系统静态指纹")
    q_s23_ins = dis_func(pe, 0x6F210000, 120)
    # Verify CQuest::vt+0x5c does NOT call CAgent::vt+0x5c (0x6f0385d0)
    chk("cquest_s23_no_base_call", not has_insn(q_s23_ins, "call", "0x6f0385d0") and not has_insn(q_s23_ins, "jmp", "0x6f0385d0"))
    qm_s23_ins = dis_func(pe, 0x6F2100F0, 180)
    chk("cquestmgr_s23_calls_base", has_insn(qm_s23_ins, "call", "0x6f0385d0"))
    q_icon_ins = dis_func(pe, 0x6F1F2640, 30)
    q_title_ins = dis_func(pe, 0x6F1F26A0, 30)
    q_desc_ins = dis_func(pe, 0x6F1F2580, 30)
    chk("quest_icon_raw_str_0x6f0516f0", has_insn(q_icon_ins, "call", "0x6f0516f0") and not has_insn(q_icon_ins, "call", "0x6f1fba20"))
    chk("quest_title_trigstr_0x6f1fba20", has_insn(q_title_ins, "call", "0x6f1fba20") and has_insn(q_title_ins, "lea", "0x34"))
    chk("quest_desc_trigstr_0x6f1fba20", has_insn(q_desc_ins, "call", "0x6f1fba20") and has_insn(q_desc_ins, "lea", "0x40"))
    chk("quest_flash_sound_str", read_cstr(pe, 0x6F98DA0C) == "QuestLogModified")
    flash_ins = dis_func(pe, 0x6F1E08A0, 35)
    force_ins = dis_func(pe, 0x6F1E0E20, 10)
    chk("quest_flash_chain", has_insn(flash_ins, "call", "0x6f355170") and has_insn(flash_ins, "call", "0x6f34f230"))
    chk("quest_force_chain", has_insn(force_ins, "jmp", "0x6f355170"))
    lines.append("  CQuest+0x24 flags: 0x01=completed, 0x02=required, 0x04=discovered, 0x08=failed, 0x10=enabled (CreateQuest 初值=0x16)")
    lines.append("  CQuest strings: +0x34=title(TRIGSTR), +0x40=desc(TRIGSTR), +0x4c=iconPath(0x6f0516f0 原串无 TRIGSTR)")
    lines.append("  CQuest::vt+0x5c(0x6f210000): 递归清子项(+0x30)并调 CQuestItem::vt+0x5c，未调自身 CAgent::vt+0x5c(0x6f0385d0)")
    lines.append("  FlashQuestDialogButton(0x6f1e08a0): [gs+0x3c4]=1 -> ForceUpdate(0x6f355170) -> EnableBtn(0x6f34eb60) -> Flash(0x6f34f230, 'QuestLogModified')")

    # 5. Q2 Leaderboard static fingerprints
    lines.append("\n## 5. Q2 排行榜静态指纹")
    clb_add_ins = dis_func(pe, 0x6F38D2B0, 120)
    chk("clb_item_sizeof_0x70", has_insn(clb_add_ins, "push", "0x70"))
    chk("clb_item_showicon_zero", has_insn(clb_add_ins, "mov", "dword ptr [esi + 0x60], 0"))
    chk("clb_item_teamcolor_call", has_insn(clb_add_ins, "call", "0x6f3266a0"))
    clb_sort_ins = dis_func(pe, 0x6F3B5260, 160)
    chk("clb_sort_calls_qsort", has_insn(clb_sort_ins, "call", "0x6f94e42c"))
    for cmp_va, tag in [
        (0x6F3B54A0, "cmp_label_asc"),
        (0x6F3B54D0, "cmp_label_desc"),
        (0x6F3B54F0, "cmp_player_asc"),
        (0x6F3B5510, "cmp_player_desc"),
        (0x6F3B5530, "cmp_value_asc"),
        (0x6F3B5550, "cmp_value_desc"),
    ]:
        chk(f"clb_sort_ref_{tag}", has_insn(clb_sort_ins, "mov", f"0x{cmp_va:x}"))
    clb_upsz_ins = dis_func(pe, 0x6F38E570, 50)
    chk("clb_size_cap_24", has_insn(clb_upsz_ins, "mov", "edi, 0x18"))
    lb_disp_ins = dis_func(pe, 0x6F1EFD70, 40)
    chk("lb_display_local_gate", has_insn(lb_disp_ins, "call", "0x6f248060") and has_insn(lb_disp_ins, "cmp", "eax, esi"))
    chk("clb_frame_name_str", read_cstr(pe, 0x6F9709A8) == "Leaderboard")
    lines.append("  CLeaderboardWar3 懒建门 0x6f214320 -> 'Leaderboard' (CLeaderboard 0x198B, vt=0x6f99293c)")
    lines.append("  CLeaderboardItemData (0x70B, vt=0x6f992638): +0x48 label, +0x54 value, +0x58 showLabel, +0x5c showValue, +0x60 showIcon(创建恒0), +0x64 player_slot, +0x68/+0x6c ARGB")
    lines.append("  CLeaderboardList::SortItems(0x6f3b5260): MSVCR120!qsort 非稳定排序，6 比较器 0x6f3b54a0..0x6f3b5550 (Label=Storm!#508 strncmp)")
    lines.append("  CPlayer+0x2f0/+0x2f4 绑定槽；LeaderboardDisplay 仅对本地玩家当前绑定板生效；CLB_UpdateSize 上限 min(count, 24)")

    # 6. Q3 Multiboard static fingerprints
    lines.append("\n## 6. Q3 多面板静态指纹")
    cmb_ctor_ins = dis_func(pe, 0x6F3BF210, 90)
    chk("cmb_default_width_003", has_insn(cmb_ctor_ins, "mov", "0x3cf5c28f"))
    chk("cmb_default_icon_key", read_cstr(pe, 0x6F995448) == "MultiboardDefaultIcon")
    elem_ctor_ins = dis_func(pe, 0x6F3BF360, 70)
    chk("cmbelem_ctor_width_001", has_insn(elem_ctor_ins, "mov", "0x3c23d70a"))
    setrow_ins = dis_func(pe, 0x6F3C1F70, 150)
    chk("cmb_setrow_shrink_inc_bug", has_insn(setrow_ins, "call", "dword ptr [eax + 0x174]") and has_insn(setrow_ins, "inc", "esi"))
    chk("cmb_setrow_copies_defval", has_insn(setrow_ins, "lea", "[ebx + 0x16c]"))
    colcb_ins = dis_func(pe, 0x6F3C05B0, 120)
    # Check dead shrink loop: cmp esi, eax; jbe ...; jae ...
    dead_loop = any(
        colcb_ins[k].mnemonic == "cmp"
        and colcb_ins[k + 1].mnemonic == "jbe"
        and colcb_ins[k + 2].mnemonic == "jae"
        for k in range(len(colcb_ins) - 2)
    )
    chk("cmb_setcol_dead_ui_cleanup", dead_loop)
    chk("cmb_setcol_calls_resize", has_insn(colcb_ins, "call", "0x6f3c1ba0"))
    # E-0209 events 0x1a0387/88/89
    ev87 = dis_func(pe, 0x6F3C10B0, 80)
    ev88 = dis_func(pe, 0x6F3C0FB0, 80)
    ev89 = dis_func(pe, 0x6F3C1420, 160)
    chk("cmb_ev87_minimize", has_insn(ev87, "mov", "dword ptr [edi + 0x1b8], 1") and has_insn(ev87, "push", "0x1a0388"))
    chk("cmb_ev88_maximize", has_insn(ev88, "mov", "dword ptr [edi + 0x1b8], 0") and has_insn(ev88, "push", "0x1a0387"))
    chk("cmb_ev89_ally_share_4col", has_insn(ev89, "cmp", "edi, 0xc") and has_insn(ev89, "mov", "0x3dcccccd"))
    chk("cmb_frame_name_str", read_cstr(pe, 0x6F970B50) == "Multiboard")
    chk("cmb_skin_keys", read_cstr(pe, 0x6F995524) == "GoldIcon" and read_cstr(pe, 0x6F995530) == "LumberIcon" and read_cstr(pe, 0x6F99553C) == "SupplyIcon")
    lines.append("  CMultiboard (0x1bcB, vt=0x6f99532c): +0x16c defaultValue, +0x178 defaultColor(0xffffffff), +0x17c/+0x180 showVal/Icon(1/1), +0x184 defaultIcon('MultiboardDefaultIcon'), +0x190 defaultWidth(0.03f), +0x1ac list, +0x1b0/+0x1b4 row/col, +0x1b8 minimized")
    lines.append("  CMultiboardRowData(0x58B, +0x48..54 TSGrowableArray) -> CMultiboardElementData(0x34B: +0x08 val, +0x14 color, +0x18 showVal, +0x1c showIcon, +0x20 icon, +0x2c width)")
    lines.append("  SetRowCount(0x6f3c1f70): 缩容递增 esi 调 RemoveItem(esi) 留残行 bug；扩容拷贝 6 缺省项含 defaultValue")
    lines.append("  SetColumnCount(0x6f3c18f0->0x6f3c05b0): UI 清理循环退化为 jbe+jae 死码；CMBRow_ResizeArr(0x6f3c1ba0) 释尾格；扩容拷贝 5 缺省项(不含 defaultValue)")
    lines.append("  E-0209 事件闭合: 0x1a0387=最小化([+0x1b8]=1, 偏好 0x3c=0), 0x1a0388=展开([+0x1b8]=0, 偏好 0x3c=1), 0x1a0389=同盟资源共享 4 列自动重建")

    # 7. Q4 All 75 natives table verification
    natives = parse_75_natives()
    chk("native_count_75", len(natives) == 75, f"got={len(natives)}")
    chk("native_class_complete", set(n for n, _, _ in natives) == set(NATIVE_CLASS.keys()))

    counts = {"DATA_PURE": 0, "DATA_UI": 0, "UI_ONLY": 0}
    lines.append("\n## 7. Q4 全部 75 个 Native 入口核验与归档表")
    for name, sig, va in natives:
        insns = dis_func(pe, va, 40)
        ok_entry = len(insns) >= 4
        chk(f"native_{name}", ok_entry, f"0x{va:08x} insns={len(insns)}")
        cat, desc = NATIVE_CLASS[name]
        counts[cat] += 1
        lines.append(f"  0x{va:08x} | {cat:9s} | {name:32s} | {sig:26s} | {desc}")

    lines.append(
        f"\n  归档汇总: total={len(natives)} (DATA_PURE={counts['DATA_PURE']}, DATA_UI={counts['DATA_UI']}, UI_ONLY={counts['UI_ONLY']})"
    )

    passed = sum(1 for _, ok, _ in checks if ok)
    failed = sum(1 for _, ok, _ in checks if not ok)
    lines.append(f"\n## 自检结果: {passed}/{len(checks)} PASS (FAIL={failed})")
    for name, ok, detail in checks:
        if not ok:
            lines.append(f"  [FAIL] {name}: {detail}")

    out_text = "\n".join(lines) + "\n"
    sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    print(f"probe_e0311_quest_board_static: {passed}/{len(checks)} PASS, FAIL={failed}, sha256={sha}")
    if failed > 0:
        for name, ok, detail in checks:
            if not ok:
                print(f"  FAIL {name}: {detail}")
        sys.exit(1)

    if write_mode:
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(out_text)
        print(f"WROTE {SUMMARY_OUT} ({len(out_text)} bytes, sha256={sha})")


if __name__ == "__main__":
    main()
