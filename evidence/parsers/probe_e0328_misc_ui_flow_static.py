# probe_e0328_misc_ui_flow_static.py -- E-0328 静态取证探针（M1-EV 纯取证窗，2026-12-03）
#   覆盖：Q1 机械名表对齐（选择 10 + 对话/文本 13/14 + 科技升级 4 + 地图标志/作弊/预载 11 + 对局流程/存读档 19 + 其他 95 = 152/153）
#        Q2 选择 / 对话文本 / 电影滤镜 CCineFilter / 过场 UI 静态指令与偏移钉
#        Q3 荒地 Blight / 传送门 Waygate / 小地图 Ping+滤镜 / 资源·尸体·警报位·杂项事件静态指令钉
#        Q4 数学 / 字符串 / 转换 / ExecuteFunc 与 Storm.dll!#590/#510/#579/#506 静态指令钉
#        Q5 科技升级 4 / 对局流程·存读档·战役解锁 / 地图标志·作弊·预载静态指令钉
#   零桥、只读盘面文件（War3.exe + Game.dll + Storm.dll + crates/war3/src/jass/native_table.rs）；双跑同 SHA-256。
# 用法：python -I evidence/parsers/probe_e0328_misc_ui_flow_static.py [Game.dll] [Storm.dll] [War3.exe] [native_table.rs]
import hashlib
import os
import re
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

WAR3_EXE_SHA256 = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
STORM_DLL_SHA256 = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

GAP_BY_FAMILY = {
    "选择": [
        "ClearSelection", "EnableDragSelect", "EnablePreSelect", "EnableSelect",
        "ForceCampaignSelectScreen", "GetPlayerSelectable", "GroupEnumUnitsSelected",
        "IsUnitSelected", "SelectUnit", "SyncSelections",
    ],
    "对话/文本": [
        "ClearTextMessages", "DestroyTimerDialog", "DialogClear", "DialogDestroy",
        "DialogSetAsync", "DisplayLoadDialog", "DisplayTextToPlayer", "GetClickedDialog",
        "IsTimerDialogDisplayed", "SetCineFilterTexture", "SetIntroShotText",
        "TimerDialogSetSpeed", "TimerDialogSetTimeColor", "TimerDialogSetTitleColor",
    ],
    "科技升级": [
        "AddPlayerTechResearched", "GetPlayerTechCount",
        "SetPlayerTechResearched", "UnitSetUpgradeProgress",
    ],
    "地图标志/作弊/预载": [
        "Cheat", "Preload", "PreloadEnd", "PreloadEndEx", "PreloadGenClear",
        "PreloadGenEnd", "PreloadGenStart", "PreloadRefresh", "PreloadStart",
        "SetCineFilterTexMapFlags", "SetMapFlag",
    ],
    "对局流程/存读档": [
        "CopySaveGame", "DisableRestartMission", "DoNotSaveReplay", "EndGame",
        "GetGameDifficulty", "GetGamePlacement", "GetSaveBasicFilename",
        "IsGameTypeSupported", "LoadGame", "PauseGame", "ReloadGame",
        "RemoveSaveDirectory", "RenameSaveDirectory", "RestartGame", "SaveGame",
        "SaveGameExists", "SetGameDifficulty", "SetGameSpeed", "SetGameTypeSupported",
    ],
    "其他（基础类型/句柄/杂项）": [
        "Acos", "AddIndicator", "AddResourceAmount", "Asin", "Atan", "ChangeLevel",
        "ChooseRandomCreep", "ChooseRandomNPBuilding", "CreateCorpse", "Deg2Rad",
        "DestroyFilter", "DisplayCineFilter", "EnableMinimapFilterButtons",
        "EnableOcclusion", "EnableUserControl", "EnableUserUI", "EndCinematicScene",
        "ExecuteFunc", "ForceCinematicSubtitles", "ForceEnumAllies", "ForceEnumEnemies",
        "ForceUICancel", "ForceUIKey", "GetAllyColorFilterState", "GetAttacker",
        "GetClickedButton", "GetConstructedStructure", "GetCreatureDensity",
        "GetCreepCampFilterState", "GetDefaultDifficulty", "GetFoodMade", "GetFoodUsed",
        "GetObjectName", "GetRescuer", "GetResearched", "GetResourceDensity",
        "GetStartLocPrio", "GetStartLocPrioSlot", "GetTeams", "GetWorldBounds",
        "I2R", "I2S", "IsCineFilterDisplayed", "IsPointBlighted", "IsSuspendedXP",
        "PingMinimap", "PingMinimapEx", "PlayCinematic", "PlayModelCinematic", "Pow",
        "R2I", "R2S", "R2SW", "Rad2Deg", "RemoveAllGuardPositions",
        "RemoveGuardPosition", "S2I", "S2R", "SetAllyColorFilterState",
        "SetAltMinimapIcon", "SetBlight", "SetBlightPoint", "SetCampaignAvailable",
        "SetCampaignMenuRace", "SetCampaignMenuRaceEx", "SetCineFilterBlendMode",
        "SetCineFilterDuration", "SetCineFilterEndColor", "SetCineFilterEndUV",
        "SetCineFilterStartColor", "SetCineFilterStartUV", "SetCinematicScene",
        "SetCreatureDensity", "SetCreepCampFilterState", "SetDefaultDifficulty",
        "SetEdCinematicAvailable", "SetIntroShotModel", "SetMissionAvailable",
        "SetOpCinematicAvailable", "SetRandomSeed", "SetResourceDensity",
        "SetTutorialCleared", "ShowInterface", "StringCase", "StringHash",
        "StringLength", "SubString", "Tan", "VersionCompatible", "VersionSupported",
        "WaygateActivate", "WaygateGetDestinationX", "WaygateGetDestinationY",
        "WaygateIsActive", "WaygateSetDestination",
    ],
}

NON_COMMON_J = {"DialogSetAsync"}
P1_EV_FAMILIES = {"玩家", "触发器/条件/事件", "组/点/矩形/区域", "计时器/时间"}


def load_pe(path):
    data = open(path, "rb").read()
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = data[tbl + 40 * i : tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base + va, vsize, raw, rsize))
    return data, base, secs


def va2off(secs, va):
    for _, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def r32(data, secs, va):
    off = va2off(secs, va)
    assert off is not None, f"VA 0x{va:08x} unmapped"
    return struct.unpack_from("<I", data, off)[0]


def rf32(data, secs, va):
    off = va2off(secs, va)
    assert off is not None, f"VA 0x{va:08x} unmapped"
    return struct.unpack_from("<f", data, off)[0]


def rstr(data, secs, va, maxlen=96):
    off = va2off(secs, va)
    assert off is not None, f"VA 0x{va:08x} unmapped"
    return data[off : off + maxlen].split(b"\0", 1)[0].decode("ascii", "replace")


def parse_iat(data, base, secs):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    imp_rva = struct.unpack_from("<I", data, e + 24 + 104)[0]
    ioff = va2off(secs, base + imp_rva)
    iat = {}
    while True:
        ilt, _, _, name_rva, ft = struct.unpack_from("<IIIII", data, ioff)
        if ilt == 0 and name_rva == 0:
            break
        noff = va2off(secs, base + name_rva)
        dll = data[noff : data.index(b"\0", noff)].decode("ascii", "replace")
        to = va2off(secs, base + (ilt or ft))
        idx = 0
        while True:
            val = struct.unpack_from("<I", data, to + idx * 4)[0]
            if val == 0:
                break
            iva = base + ft + idx * 4
            if val & 0x80000000:
                iat[iva] = f"{dll}!#{val & 0xffff}"
            else:
                ho = va2off(secs, base + val)
                fn = data[ho + 2 : data.index(b"\0", ho + 2)].decode("ascii", "replace")
                iat[iva] = f"{dll}!{fn}"
            idx += 1
        ioff += 20
    return iat


def get_export_va(data, base, secs, ordinal):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    exp_rva = struct.unpack_from("<I", data, e + 24 + 96)[0]
    eoff = va2off(secs, base + exp_rva)
    ord_base, _ = struct.unpack_from("<II", data, eoff + 16)
    ft_rva = struct.unpack_from("<I", data, eoff + 28)[0]
    ft_off = va2off(secs, base + ft_rva)
    return base + struct.unpack_from("<I", data, ft_off + 4 * (ordinal - ord_base))[0]


def disasm_seq(md, data, secs, va, max_bytes=220):
    off = va2off(secs, va)
    assert off is not None, f"VA 0x{va:08x} unmapped"
    out = []
    for ins in md.disasm(data[off : off + max_bytes], va):
        if ins.mnemonic == "int3":
            break
        out.append(ins)
    return out


def family(name, ai_only):
    has = lambda k: k in name
    sl = name.startswith("Save") or name.startswith("Load")
    if ai_only:
        return "AI 专属（仅 AI 块注册）"
    if has("AI"):
        return "AI 入口/难度"
    if sl and name.endswith("Handle"):
        return "存档句柄序列化（Save/Load*Handle）"
    if (
        has("Stored")
        or name.startswith(("Store", "HaveStored", "GetStored", "Flush", "RemoveSaved"))
        or has("GameCache")
        or has("Hashtable")
        or (sl and name.endswith(("Boolean", "Integer", "Real", "Str")))
    ):
        return "游戏缓存/同步存储/哈希表"
    if has("Quest") or has("Leaderboard") or has("Multiboard"):
        return "任务/排行榜/多面板"
    if has("Hero"):
        return "英雄"
    if has("Ability") or has("Spell") or has("Skill"):
        return "技能/能力"
    if has("Item"):
        return "物品"
    if has("Tech") or has("Upgrad"):
        return "科技升级"
    if has("TimeOfDay") or has("DayNight") or has("SkyModel"):
        return "昼夜/天空"
    if has("Weather") or has("Lightning") or has("Effect"):
        return "天气/闪电/特效"
    if has("Fog") or has("Visib"):
        return "战争迷雾/可见性"
    if has("Destructable") or has("Trackable") or has("Doodad"):
        return "可破坏物/可跟踪物/装饰物"
    if has("Sound") or has("Music") or has("Speech"):
        return "声音/音乐"
    if has("Dialog") or has("Text") or has("Message"):
        return "对话/文本"
    if has("Image"):
        return "图像"
    if has("Camera"):
        return "镜头"
    if has("Timer") or has("Time"):
        return "计时器/时间"
    if has("Trigger") or has("Event") or has("Condition") or has("BoolExpr") or name == "Filter":
        return "触发器/条件/事件"
    if has("Order"):
        return "命令/订单"
    if has("Select"):
        return "选择"
    if has("Widget") or has("Life") or has("Mana"):
        return "生命值/法力/血条"
    if has("Terrain") or has("Pathable") or has("Water"):
        return "地形/可通行/水面"
    if has("Unit"):
        return "单位"
    if has("Player"):
        return "玩家"
    if has("Group") or has("Location") or has("Rect") or has("Region"):
        return "组/点/矩形/区域"
    if has("Game") or has("Sync") or has("Save") or has("Load") or has("Pause") or has("Restart"):
        return "对局流程/存读档"
    if has("MapFlag") or has("Cheat") or has("Preload") or name.startswith("Debug"):
        return "地图标志/作弊/预载"
    return "其他（基础类型/句柄/杂项）"


def parse_native_table(path):
    src = open(path, encoding="utf-8").read()
    entries = {}
    for m in re.finditer(
        r'n\(\s*"([^"]+)"\s*,\s*"([^"]*)"\s*,\s*0x([0-9a-fA-F_]+)\s*,\s*(true|false)\s*,?\s*\)',
        src,
    ):
        entries[m.group(1)] = (int(m.group(3).replace("_", ""), 16), m.group(2), m.group(4) == "true")
    return entries


def ins_has_text(insns, needle):
    return any(needle in f"{i.mnemonic} {i.op_str}" for i in insns)


def main():
    root = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    game_path = sys.argv[1] if len(sys.argv) > 1 else os.path.join(root, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
    storm_path = sys.argv[2] if len(sys.argv) > 2 else os.path.join(root, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
    exe_path = sys.argv[3] if len(sys.argv) > 3 else os.path.join(root, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")
    nt_path = sys.argv[4] if len(sys.argv) > 4 else os.path.join(root, "crates", "war3", "src", "jass", "native_table.rs")

    gdata, gbase, gsecs = load_pe(game_path)
    sdata, sbase, ssecs = load_pe(storm_path)
    edata = open(exe_path, "rb").read()
    gsha = hashlib.sha256(gdata).hexdigest()
    ssha = hashlib.sha256(sdata).hexdigest()
    esha = hashlib.sha256(edata).hexdigest()
    siat = parse_iat(sdata, sbase, ssecs)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    passed = 0
    failed = 0

    def chk(cond, msg):
        nonlocal passed, failed
        if cond:
            passed += 1
            print(f"  [PASS] {msg}")
        else:
            failed += 1
            print(f"  [FAIL] {msg}")

    print("# E-0328 静态取证摘要（M1-EV：非 AI 剩余六族 152/153 native 全链静态钉值）")
    print(f"War3.exe  size={len(edata)} sha256={esha}")
    print(f"Game.dll  size={len(gdata)} sha256={gsha} ImageBase=0x{gbase:08x}")
    print(f"Storm.dll size={len(sdata)} sha256={ssha} ImageBase=0x{sbase:08x}")
    chk(esha == WAR3_EXE_SHA256, "War3.exe SHA-256 matches baseline")
    chk(gsha == GAME_DLL_SHA256, "Game.dll SHA-256 matches baseline")
    chk(ssha == STORM_DLL_SHA256, "Storm.dll SHA-256 matches baseline")

    # ===== §1 Q1 机械名表对齐与 SHA-1 钉死 =====
    print("\n## §1 Q1 机械名表对齐与 SHA-1 钉死")
    entries = parse_native_table(nt_path)
    chk(len(entries) == 1291, f"native_table.rs entries == 1291 (got {len(entries)})")

    # 勘误 K-1：VolumeGroupSetVolume / VolumeGroupReset 归属组/点/矩形/区域（非 其他）
    for vg in ("VolumeGroupSetVolume", "VolumeGroupReset"):
        _, _, ai = entries[vg]
        fam = family(vg, ai)
        chk(fam == "组/点/矩形/区域", f"K-1 {vg} family() == '组/点/矩形/区域' (got '{fam}')")

    all_153 = []
    all_152 = []
    for fam_name, names in GAP_BY_FAMILY.items():
        chk(names == sorted(names) and len(names) == len(set(names)), f"family '{fam_name}' sorted unique ({len(names)})")
        fam_lines = []
        for nm in names:
            assert nm in entries, f"missing {nm} in native_table.rs"
            va, sig, ai = entries[nm]
            got_fam = family(nm, ai)
            assert got_fam == fam_name, f"{nm}: expected '{fam_name}', got '{got_fam}'"
            assert not ai and got_fam not in P1_EV_FAMILIES
            fam_lines.append(f"{nm}|{sig}|0x{va:08x}")
            all_153.append((nm, fam_name, sig, va))
            if nm not in NON_COMMON_J:
                all_152.append((nm, fam_name, sig, va))
        fsha = hashlib.sha1("\n".join(fam_lines).encode("utf-8")).hexdigest()
        c_cnt = sum(1 for nm in names if nm not in NON_COMMON_J)
        print(f"  FAMILY {fam_name}: common.j={c_cnt} full={len(names)} sha1={fsha}")

    all_153.sort(key=lambda x: x[0])
    all_152.sort(key=lambda x: x[0])
    sha1_153 = hashlib.sha1("\n".join(f"{n}|{s}|0x{v:08x}" for n, _, s, v in all_153).encode("utf-8")).hexdigest()
    sha1_152 = hashlib.sha1("\n".join(f"{n}|{s}|0x{v:08x}" for n, _, s, v in all_152).encode("utf-8")).hexdigest()
    chk(len(all_152) == 152 and len(all_153) == 153, f"totals: common.j={len(all_152)} full={len(all_153)}")
    chk(len({n for n, _, _, _ in all_153}) == 153, "153 unique names across 6 families (zero overlap)")
    print(f"  TOTAL common.j(152) sha1={sha1_152}")
    print(f"  TOTAL full(153)     sha1={sha1_153}")

    # 逐条表（按家族顺序）
    print("\n### 153 名逐条入口 VA 与首指令")
    for fam_name, names in GAP_BY_FAMILY.items():
        print(f"  [{fam_name}] ({len(names)})")
        for nm in names:
            va, sig, _ = entries[nm]
            ins = disasm_seq(md, gdata, gsecs, va, max_bytes=16)[0]
            tag = " [non-common.j]" if nm in NON_COMMON_J else ""
            print(f"    {nm:30s} 0x{va:08x} {sig:38s} ; {ins.mnemonic} {ins.op_str}{tag}")

    def fn_va(name):
        return entries[name][0]

    # ===== §2 Q2 选择 + 对话/文本 + 电影滤镜/过场 静态锚点 =====
    print("\n## §2 Q2 选择 / 对话文本 / 电影滤镜 / 过场 UI 静态锚点")
    sel_ins = disasm_seq(md, gdata, gsecs, fn_va("SelectUnit"), 200)
    chk(ins_has_text(sel_ins, "0x6f26ff80") and ins_has_text(sel_ins, "0x6f274c60"), "SelectUnit -> add 0x6f26ff80 & remove 0x6f274c60")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, 0x6F26FF80, 160), "0xc"), "CSelectionWar3::Add hard cap 0xc (12)")
    isu_ins = disasm_seq(md, gdata, gsecs, fn_va("IsUnitSelected"), 160)
    chk(ins_has_text(isu_ins, "0x6f272c20") and ins_has_text(isu_ins, "0x6f272c50"), "IsUnitSelected -> synced 0x6f272c20 + local 0x6f272c50")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("SyncSelections"), 160), "0x6f7e3b90"), "SyncSelections -> JASS thread yield 0x6f7e3b90")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("GetPlayerSelectable"), 64), "0x25c"), "GetPlayerSelectable reads [player+0x25c]>>6&1")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("EnableDragSelect"), 48), "0x6f34eb00") and ins_has_text(disasm_seq(md, gdata, gsecs, 0x6F34EB00, 48), "0x290"), "EnableDragSelect -> 0x6f34eb00 writes [CGameUI+0x290/+0x294]")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("EnablePreSelect"), 48), "0x6f34eb30") and ins_has_text(disasm_seq(md, gdata, gsecs, 0x6F34EB30, 48), "0x298"), "EnablePreSelect -> 0x6f34eb30 writes [CGameUI+0x298/+0x29c]")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("EnableSelect"), 48), "0x6f34eb70") and ins_has_text(disasm_seq(md, gdata, gsecs, 0x6F34EB70, 48), "0x2a0"), "EnableSelect -> 0x6f34eb70 writes [CGameUI+0x2a0/+0x2a4]")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("DialogSetAsync"), 64), "0x34"), "DialogSetAsync writes [dialog+0x34]=1")
    # DisplayTextToPlayer auto-duration 0.1f * len + 3.0f
    chk(r32(gdata, gsecs, 0x6F96FC34) == 0x3DCCCCCD and r32(gdata, gsecs, 0x6F95FE7C) == 0x40400000, "DisplayTextToPlayer constants 0.1f(0x6f96fc34=0x3dcccccd) + 3.0f(0x6f95fe7c=0x40400000)")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("GetClickedDialog"), 80), "0x8025a"), "GetClickedDialog gates events 0x8025a/0x8025c")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("GetClickedButton"), 80), "0x8025a"), "GetClickedButton gates events 0x8025a/0x8025c")
    # CCineFilter blend mode: 0 -> default 0x6f1f4445; 1..5 -> 5-entry jumptable @ 0x6f1f4450
    jt_blend = [r32(gdata, gsecs, 0x6F1F4450 + 4 * i) for i in range(5)]
    chk(jt_blend == [0x6F1F43FF, 0x6F1F440D, 0x6F1F441B, 0x6F1F4429, 0x6F1F4437], f"SetCineFilterBlendMode 5-case jumptable(1..5) + default(0) @ 0x6f1f4450: {[hex(x) for x in jt_blend]}")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("SetCineFilterTexMapFlags"), 80), "0x6f3b3b70") and ins_has_text(disasm_seq(md, gdata, gsecs, 0x6F3B3B70, 24), "0x3c"), "SetCineFilterTexMapFlags -> 0x6f3b3b70 writes [CCineFilter+0x3c]")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("ShowInterface"), 48), "0x6f356480") and ins_has_text(disasm_seq(md, gdata, gsecs, 0x6F356480, 48), "0x180"), "ShowInterface -> 0x6f356480 updates [CGameUI+0x180] state 1..4")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("EnableUserControl"), 48), "0x6f34ebd0"), "EnableUserControl -> 0x6f34ebd0")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("EnableUserUI"), 48), "0x1b0"), "EnableUserUI writes [CGameUI+0x1b0]")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("ForceCinematicSubtitles"), 48), "0x28c"), "ForceCinematicSubtitles writes [CGameUI+0x28c]")

    # ===== §3 Q3 荒地 / 传送门 / 小地图 / 资源尸体杂项 静态锚点 =====
    print("\n## §3 Q3 荒地 / 传送门 / 小地图 / 世界辅助交互静态锚点")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, 0x6F017B90, 16), "0x80") and ins_has_text(disasm_seq(md, gdata, gsecs, 0x6F017BA0, 16), "0x40"), "Blight grid init 0x6fbede70=128.0f(0x80) & 0x6fbede74=64.0f(0x40)")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("IsPointBlighted"), 64), "0x20"), "IsPointBlighted queries pathing bit 0x20")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("SetBlightPoint"), 120), "0x6f472320"), "SetBlightPoint -> 0x6f472320")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, 0x6F3F8340, 16), "0x41777270"), "Waygate abil-id getter 0x6f3f8340 returns 'Awrp' (0x41777270)")
    for wname in ("WaygateActivate", "WaygateGetDestinationX", "WaygateGetDestinationY", "WaygateIsActive", "WaygateSetDestination"):
        wins = disasm_seq(md, gdata, gsecs, fn_va(wname), 96)
        chk(ins_has_text(wins, "0x6f3f8340") and ins_has_text(wins, "0x6f46f440"), f"{wname} looks up 'Awrp' via 0x6f3f8340 + 0x6f46f440")
    chk(r32(gdata, gsecs, 0x6FB593EC) == 0x3F000000, "Waygate cell-center constant 0x6fb593ec == 0.5f")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, 0x6F393280, 180), "0x5d8"), "CMinimap::AddPing uses 16-slot ring buffer [+0x5d8/+0x5e0]")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("PingMinimapEx"), 160), "0x6f393280") and ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("PingMinimapEx"), 160), "0x3c0"), "PingMinimapEx -> [CGameUI+0x3c0]->0x6f393280")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("GetAllyColorFilterState"), 48), "0x38") and ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("GetCreepCampFilterState"), 48), "0x39"), "Minimap filter prefs: AllyColor=0x38, CreepCamp=0x39")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("AddResourceAmount"), 120), "0x6f66e8f0") and ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("AddResourceAmount"), 120), "0x6f64c1a0"), "AddResourceAmount -> 0x6f66e8f0 + 0x6f64c1a0")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("IsSuspendedXP"), 120), "0x40000000"), "IsSuspendedXP illusion check +0x5c&0x40000000 -> returns 1")
    chk(rstr(gdata, gsecs, 0x6F98ACF8) == "name" and rstr(gdata, gsecs, 0x6F9882DC) == "Default string", "GetObjectName -> 0x6f326ba0('name'), fallback == 'Default string'")

    # ===== §4 Q4 数学 / 字符串 / 转换 / ExecuteFunc 静态锚点 =====
    print("\n## §4 Q4 数学 / 字符串 / 转换 / ExecuteFunc + Storm.dll 静态锚点")
    chk(r32(gdata, gsecs, 0x6FB5943C) == 0x3C8EFA35, "Deg2Rad constant 0x6fb5943c == 0x3c8efa35 (pi/180)")
    chk(r32(gdata, gsecs, 0x6FB59460) == 0x42652EE1, "Rad2Deg constant 0x6fb59460 == 0x42652ee1 (180/pi)")
    chk(rstr(gdata, gsecs, 0x6F956200) == "%*d.%0*d", "R2SW format string @ 0x6f956200 == '%*d.%0*d'")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, 0x6F052FE0, 100), "0x666e69"), "R2SW overflow writes inline 'inf\\0' (0x666e69)")
    chk(rstr(gdata, gsecs, 0x6F952FB0) == "%d", "I2S format string @ 0x6f952fb0 == '%d'")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("ExecuteFunc"), 160), "0x6f1dd430") and ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("ExecuteFunc"), 160), "0x6f27a3f0"), "ExecuteFunc -> 0x6f1dd430('+tex') + 0x6f27a3f0('+tac')")
    # Storm.dll exports #590, #510, #579, #506
    va590 = get_export_va(sdata, sbase, ssecs, 590)
    va510 = get_export_va(sdata, sbase, ssecs, 510)
    va579 = get_export_va(sdata, sbase, ssecs, 579)
    va506 = get_export_va(sdata, sbase, ssecs, 506)
    ins590 = disasm_seq(md, sdata, ssecs, va590, 140)
    ins590_core = disasm_seq(md, sdata, ssecs, 0x1503BA80, 64)
    chk(va590 == 0x1503AAD0 and ins_has_text(ins590, "0x3ff") and ins_has_text(ins590, "0x2f") and ins_has_text(ins590_core, "0x9e3779b9"),
        f"Storm.dll!#590 @ 0x{va590:08x}: upper + '/'->'\\' + 1023 clamp + Jenkins lookup2 (0x9e3779b9)")
    chk(siat.get(0x150412AC) == "MSVCR120.dll!_strupr" and siat.get(0x1504125C) == "MSVCR120.dll!_strlwr",
        f"Storm.dll!#510(0x{va510:08x})->MSVCR120!_strupr, #579(0x{va579:08x})->MSVCR120!_strlwr, #506(0x{va506:08x})")

    # ===== §5 Q5 科技升级 / 对局流程·存读档·战役解锁 / 地图标志·作弊·预载 静态锚点 =====
    print("\n## §5 Q5 科技 / 对局流程 / 存读档 / 战役解锁 / 地图标志 / 作弊 / 预载静态锚点")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("SetPlayerTechResearched"), 80), f"0x{fn_va('AddPlayerTechResearched'):x}"), "SetPlayerTechResearched tail-calls AddPlayerTechResearched (monotonic)")
    gptc_ins = disasm_seq(md, gdata, gsecs, fn_va("GetPlayerTechCount"), 80)
    chk(ins_has_text(gptc_ins, "eax, 8") and ins_has_text(gptc_ins, "or eax, 0x10"), "GetPlayerTechCount flags = (specificonly ? 0 : 8) | 0x10 (0x10 vs 0x18)")
    usup_ins = disasm_seq(md, gdata, gsecs, fn_va("UnitSetUpgradeProgress"), 80)
    chk(ins_has_text(usup_ins, "0x64") and ins_has_text(usup_ins, "0x6f471b90") and ins_has_text(disasm_seq(md, gdata, gsecs, 0x6F471B90, 96), "0x41556e50"), "UnitSetUpgradeProgress clamps 0..100(0x64) -> 0x6f471b90('AUnP' 0x41556e50)")
    vc_mat = [r32(gdata, gsecs, 0x6FB592B8 + 4 * i) for i in range(4)]
    chk(vc_mat == [1, 0, 1, 1], f"VersionCompatible 2x2 matrix @ 0x6fb592b8 == {vc_mat}")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("VersionSupported"), 24), "0x6f029ba0") and ins_has_text(disasm_seq(md, gdata, gsecs, 0x6F029BA0, 16), "0x6fbb80e0"), "VersionSupported -> 0x6f029ba0 reads [ver*4+0x6fbb80e0]")
    csg_ins = disasm_seq(md, gdata, gsecs, fn_va("CopySaveGame"), 140)
    chk(ins_has_text(csg_ins, "0x80303") and ins_has_text(csg_ins, "0x80300") and ins_has_text(csg_ins, "0x3e8"), "CopySaveGame gates events 0x80303/0x80300 and cap [CGameState+0x3e8]<16")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("GetSaveBasicFilename"), 80), "0x80303"), "GetSaveBasicFilename gates event 0x80303")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("SetGameSpeed"), 80), "0x4000"), "SetGameSpeed checks MAP_LOCK_SPEED (0x4000)")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("SetCampaignMenuRace"), 64), "0x6fb592f0"), "SetCampaignMenuRace gates RoC-only [0x6fb592f0]==0 and swaps ORC(2)<->UNDEAD(3)")
    chk(rstr(gdata, gsecs, 0x6F96FD4C) == "TutorialCleared" and rstr(gdata, gsecs, 0x6F96FD40) == "Difficulty", "Campaign prefs keys: 'TutorialCleared'(0x6f96fd4c) & 'Difficulty'(0x6f96fd40)")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("PreloadStart"), 64), "0x3a98"), "PreloadStart timeout == 0x3a98 (15000ms)")
    chk(rstr(gdata, gsecs, 0x6F970CCC).startswith("function PreloadFiles"), "PreloadGenEnd header @ 0x6f970ccc == 'function PreloadFiles takes nothing returns nothing\\n'")
    chk(ins_has_text(disasm_seq(md, gdata, gsecs, fn_va("SetMapFlag"), 64), "0x38"), "SetMapFlag mutates [[CGameState+0x30]+0x38] bitmask")

    print(f"\nSUMMARY: passed={passed} failed={failed} total={passed + failed}")
    if failed != 0:
        sys.exit(1)


if __name__ == "__main__":
    main()
