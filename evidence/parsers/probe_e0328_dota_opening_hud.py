# probe_e0328_dota_opening_hud.py v2 — E-0328 增补：DotA v6.83d 普通开局 HUD 显隐/输入的
# 脚本静态可达性核（零桥；只读磁盘语料，不启动/附加任何原版进程）。
#
# 目的（取证窗 B｜未选英雄时的 HUD 显隐与输入）：
#   - 从 map config / main / 注册事件 / 计时器 / ExecuteFunc / Blizzard.j 包装函数逐层
#     追到实际可达的 ShowInterface / EnableUserUI / EnableUserControl / CinematicModeBJ
#     调用点，区分「普通无命令开局」与「显式触发（-ah 聊天命令）」两条路径；
#   - 记录 config 的 10 个玩家槽/阵营与 main 首选中单位（'ncop' Circle of Power）；
#   - 核生效 Blizzard.j（覆盖序 War3Patch > War3xLocal > War3x > war3，E-0130）里
#     CinematicModeBJ → CinematicModeExBJ → ShowInterface/EnableUserControl 的包装展开
#     与 bj_CINEMODE_INTERFACEFADE / bj_gameStarted 门槛。
#
# 纪律：
#   - 地图脚本/Blizzard.j 原文属游戏资产：只解到仓外临时目录，不入库不打印正文；
#     本报告只输出 SHA-256 / 大小 / 字节锚 / 计数 / 行号与最小摘录。
#   - 全为确定性计数/字符串检索与哈希；语义判断另在 docs/evidence/e0328.md 增补节。
#   - MPQ 读取器复用 probe_e0130_mpq_effective.Arch（与 E-0212 探针同法）。
# 用法: python -I probe_e0328_dota_opening_hud.py [--write|--check]
# 输出确定性：无时间戳；--write 写 evidence/summaries/e0328-dota-opening-hud.txt 并打印同文；
# 连续两次运行 stdout 同 sha256。

import hashlib
import os
import re
import struct
import sys
import tempfile
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch

WAR3_SHA256 = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
DOTA = ROOT / "testdata" / "DotA v6.83d.w3x"
SUMMARY = ROOT / "evidence" / "summaries" / "e0328-dota-opening-hud.txt"
NESTED_MPQ_OFFSET = 0x200
DOTA_SHA256 = "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c"

MAP_TOP_NAMES = ["war3map.j", "scripts\\war3map.j", "war3map.w3i", "war3map.w3e"]
CHAIN = [
    ("War3Patch.mpq", 8),
    ("War3xLocal.mpq", 3),
    ("War3x.mpq", 1),
    ("war3.mpq", 0),
]
UI_NATIVES = [
    "ShowInterface", "EnableUserUI", "EnableUserControl", "CinematicModeBJ",
    "CinematicModeExBJ", "StopCinematic", "SetCinematicScene", "EndCinematicScene",
    "PlayCinematic", "PlayModelCinematic", "ForceCinematicSubtitles",
]
BJ_WRAPPERS = [
    "CustomVictoryDialogBJ", "CustomDefeatDialogBJ", "ShowInterfaceForceOn",
    "ShowInterfaceForceOff", "CinematicFadeCommonBJ", "FinishCinematicFadeBJ",
    "SetUserControlForceOn", "SetUserControlForceOff",
]


def sha256_bytes(b):
    return hashlib.sha256(b).hexdigest()


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def find_lines(lines, name):
    pat = re.compile(r"\b" + re.escape(name) + r"\b")
    return [i + 1 for i, l in enumerate(lines) if pat.search(l)]


def count_call(lines, name):
    pat = re.compile(r"\bcall\s+" + re.escape(name) + r"\s*\(")
    return [i + 1 for i, l in enumerate(lines) if pat.search(l)]


def function_bounds(lines):
    """顶层 function 名 -> (起始行 1-based, endfunction 行 1-based)。"""
    out = {}
    cur = None
    start = None
    for i, l in enumerate(lines):
        m = re.match(r"^\s*function\s+(\w+)\s+takes\b", l)
        if m:
            cur, start = m.group(1), i + 1
            continue
        if l.strip() == "endfunction" and cur:
            out[cur] = (start, i + 1)
            cur = None
    return out


def enclosing(lines, ln):
    for i in range(ln - 1, -1, -1):
        if lines[i].lstrip().startswith("function "):
            return i + 1, lines[i].strip()
    return None


def main():
    out = []
    A = out.append
    fails = []

    def chk(tag, cond, detail=""):
        if cond:
            A("[PASS] %s %s" % (tag, detail))
        else:
            fails.append(tag)
            A("[FAIL] %s %s" % (tag, detail))

    A("E-0328 增补探针：DotA v6.83d 普通开局 HUD 显隐/输入脚本静态可达性（probe_e0328_dota_opening_hud.py v2，零桥）")
    A("基准：War3.exe sha256=%s" % WAR3_SHA256)
    A("基准：Game.dll sha256=%s" % GAME_DLL_SHA256)
    A("语料：testdata/DotA v6.83d.w3x（磁盘只读）；提取物仅落仓外临时目录，不入库")
    A("")

    # ---- T0 身份 ----
    A("== T0 身份与提取 ==")
    p_war3 = os.path.join(CORPUS, "War3.exe")
    p_dll = os.path.join(CORPUS, "Game.dll")
    war3_sha = sha256_file(p_war3)
    dll_sha = sha256_file(p_dll)
    chk("T0.war3", war3_sha == WAR3_SHA256, "sha256=%s" % war3_sha)
    chk("T0.gamedll", dll_sha == GAME_DLL_SHA256, "sha256=%s" % dll_sha)
    blob = open(DOTA, "rb").read()
    dota_sha = sha256_bytes(blob)
    if dota_sha != DOTA_SHA256:
        sys.exit("DotA 语料哈希不符，实际 SHA-256 为 " + dota_sha)
    chk("T0.map_sha", dota_sha == DOTA_SHA256)
    A("  map sha256=%s size=%d hm3w=%s nested_mpq@0x200=%s" % (
        dota_sha, len(blob), blob[:4] == b"HM3W",
        blob[NESTED_MPQ_OFFSET:NESTED_MPQ_OFFSET + 4] == b"MPQ\x1a"))

    present = {}
    shop_members = (
        rb"Units\NightElfUnitStrings.txt",
        rb"Units\UndeadUnitStrings.txt",
        rb"Units\HumanUnitStrings.txt",
    )
    with tempfile.TemporaryDirectory(prefix="e0328-opening-hud-") as tmp:
        sliced = Path(tmp) / "dota_nested.mpq"
        sliced.write_bytes(blob[NESTED_MPQ_OFFSET:])
        arc = Arch("custom-DotA683d", 0, sliced)
        try:
            for name in MAP_TOP_NAMES:
                d, err = arc.read_file(name.encode("ascii"))
                present[name] = (None if d is None else len(d), err, None if d is None else sha256_bytes(d))
            jdata, err = arc.read_file(rb"scripts\war3map.j")
            if err is not None:
                sys.exit("无法读取地图脚本，MPQ 读取结果为 " + err)
            shop_tables = [arc.read_file(name)[0] for name in shop_members]
        finally:
            arc.close()
    A("  map 内名位: war3map.j=%s scripts\\war3map.j=%s（E-0212 顶名未命中/回落命中同源）" % (
        present["war3map.j"][0], present["scripts\\war3map.j"][0]))
    chk("T0.map_top_miss", present["war3map.j"][0] is None)
    jsha = sha256_bytes(jdata)
    jtext = jdata.decode("utf-8")
    jlines = jtext.splitlines()
    chk("T0.script_sha", jsha == "2419cc4a7ebff0ef833acea42179bc78cce71c97e1087d7b5d9b6aeb364d9933" and len(jdata) == 3169637,
        "scripts\\war3map.j size=%d sha256=%s lines=%d" % (len(jdata), jsha, len(jlines)))
    chk("T0.crlf_only", jdata.count(b"\r\n") == jdata.count(b"\n") == 98425,
        "lf=%d crlf=%d bare_lf=%d（全 CRLF，无裸 LF）" % (
            jdata.count(b"\n"), jdata.count(b"\r\n"), jdata.count(b"\n") - jdata.count(b"\r\n")))

    # ---- T1 生效 Blizzard.j / common.j（覆盖序首中） ----
    A("")
    A("== T1 生效 Blizzard.j/common.j（覆盖序 War3Patch(8) > War3xLocal(3) > War3x(1) > war3(0)） ==")
    bj_eff = None
    bj_eff_sha = None
    cj_eff_sha = None
    for fn, prio in CHAIN:
        p = os.path.join(CORPUS, fn)
        a = Arch(fn, prio, p)
        bj, bj_err = a.read_file(b"Scripts\\Blizzard.j")
        cj, cj_err = a.read_file(b"Scripts\\common.j")
        A("  %-14s prio=%d Blizzard.j=%s common.j=%s" % (
            fn, prio, "none" if bj is None else "%dB sha256=%s" % (len(bj), sha256_bytes(bj)[:16]),
            "none" if cj is None else "%dB sha256=%s" % (len(cj), sha256_bytes(cj)[:16])))
        if fn == "War3Patch.mpq":
            bj_eff = bj
            bj_eff_sha = sha256_bytes(bj)
            cj_eff_sha = sha256_bytes(cj)
    chk("T1.effective_bj", bj_eff is not None and len(bj_eff) == 451847
        and bj_eff_sha == "d290865bd673f8394f4e6fb7b4d6720412fed3a447877523cec9e54e65b8e62c",
        "生效 Blizzard.j=War3Patch.mpq 451847B sha256=%s" % bj_eff_sha)
    chk("T1.effective_cj", cj_eff_sha == "9cb04da1c75dd30025d96fec12b4302c2f6a1f1a8c864b66d6cf52c65ecde924",
        "生效 common.j sha256=%s" % cj_eff_sha)
    bjlines = bj_eff.decode("utf-8", "replace").splitlines()

    # ---- T2 地图脚本 UI 调用普查 ----
    A("")
    A("== T2 scripts\\war3map.j 界面/过场/选择调用普查（行号 1-based） ==")
    for name in UI_NATIVES:
        r = find_lines(jlines, name)
        A("  %-24s lines=%d %s" % (name, len(r), r[:12]))
    for name in ["SelectUnit", "ClearSelection", "ClearSelectionForPlayer", "SelectUnitAddForPlayer",
                 "ExecuteFunc", "TimerStart", "TriggerRegisterTimerEvent", "TriggerSleepAction",
                 "PauseGame", "TimerGetElapsed"]:
        r = find_lines(jlines, name)
        A("  %-24s lines=%d %s" % (name, len(r), r[:12]))
    chk("T2.no_showinterface", find_lines(jlines, "ShowInterface") == [])
    chk("T2.no_enableuserui", find_lines(jlines, "EnableUserUI") == [])
    chk("T2.enableusercontrol", find_lines(jlines, "EnableUserControl") == [29448, 29453])
    chk("T2.cinematicmodebj", find_lines(jlines, "CinematicModeBJ") == [29445, 29455])
    chk("T2.no_cine_ex", find_lines(jlines, "CinematicModeExBJ") == [])
    chk("T2.no_extra_cine", all(find_lines(jlines, k) == [] for k in
        ["StopCinematic", "SetCinematicScene", "EndCinematicScene", "PlayCinematic", "PlayModelCinematic",
         "ForceCinematicSubtitles"]))
    chk("T2.no_bj_ui_wrappers", all(find_lines(jlines, k) == [] for k in BJ_WRAPPERS))
    chk("T2.selectunit_lines", find_lines(jlines, "SelectUnit") == [10814, 77575, 77603, 77664, 77824, 77839, 77868, 77882, 77947])
    chk("T2.clearselection_lines", find_lines(jlines, "ClearSelection") == [10813, 40303, 77574, 77602, 77663, 77823, 77838, 77867, 77881, 77946])

    # ---- T3 C52 / C82 / FF2 / ZB2 可达链 ----
    A("")
    A("== T3 电影模式调用链（C52 ← C82 ← ZB2/FF2） ==")
    fb = function_bounds(jlines)
    for fn in ["C52", "C62", "C72", "C82", "ZB2", "ZE2", "FF2", "AH_RegisterCommands",
               "AH_RegisterCommands_Delayed", "DB2", "PMI", "M4I", "HA1", "InitTrig_Map",
               "main", "config", "InitCustomTeams"]:
        A("  func %-28s %s" % (fn, fb.get(fn)))
    chk("T3.c52_bounds", fb.get("C52") == (29444, 29456))
    chk("T3.c82_bounds", fb.get("C82") == (29501, 29504))
    chk("T3.zb2_bounds", fb.get("ZB2") == (31626, 31649))
    chk("T3.ze2_bounds", fb.get("ZE2") == (31650, 31653))
    chk("T3.ff2_bounds", fb.get("FF2") == (31669, 31690))
    chk("T3.db2_bounds", fb.get("DB2") == (29882, 29988))
    chk("T3.main_bounds", fb.get("main") == (91235, 98237))
    chk("T3.config_bounds", fb.get("config") == (98238, 98425))
    # C52 体内调用点逐行
    c52_calls = {}
    for i in range(29443, 29456):
        for nm in ["CinematicModeBJ", "PauseGame", "TriggerSleepAction", "EnableUserControl", "CO2", "M4I"]:
            # CO2 出现在 if 条件中而非 call 语句；其余为 call。
            if re.search(r"\b" + nm + r"\s*\(", jlines[i]):
                c52_calls.setdefault(nm, []).append(i + 1)
    A("  C52 调用点: %s" % c52_calls)
    chk("T3.c52_calls", c52_calls == {
        "CinematicModeBJ": [29445, 29455], "PauseGame": [29446], "TriggerSleepAction": [29447, 29449],
        "EnableUserControl": [29448, 29453], "CO2": [29450], "M4I": [29454]})
    A("  C52 行摘录: 29445=%s | 29448=%s | 29450=%s | 29453=%s | 29455=%s" % (
        jlines[29444].strip(), jlines[29447].strip(), jlines[29449].strip(),
        jlines[29452].strip(), jlines[29454].strip()))
    # 引用计数（静态）
    refs = {k: find_lines(jlines, k) for k in
            ["C52", "C82", "C72", "ZB2", "ZE2", "FF2", "AH_RegisterCommands",
             "AH_RegisterCommands_Delayed", "DB2", "M4I"]}
    for k, v in refs.items():
        A("  refs %-28s %s" % (k, v[:12]))
    chk("T3.c52_only_caller", refs["C52"] == [29444, 29502])
    chk("T3.c82_callers", refs["C82"] == [29501, 31645, 31684])
    chk("T3.c82_called_by_zb2_ff2", enclosing(jlines, 31645)[1].startswith("function ZB2")
        and enclosing(jlines, 31684)[1].startswith("function FF2"))
    chk("T3.zb2_only_exec", refs["ZB2"] == [31626, 31651]
        and 'ExecuteFunc("ZB2")' in jlines[31650])
    chk("T3.ze2_only_reg", refs["ZE2"] == [31650, 31657]
        and "TriggerAddCondition(t,Condition(function ZE2))" in jlines[31656])
    chk("T3.ah_reg_orphan", refs["AH_RegisterCommands"] == [31654]
        and refs["AH_RegisterCommands_Delayed"] == [31664]
        and all(not re.search(r"\bcall\s+AH_RegisterCommands\b", l) for l in jlines)
        and all('ExecuteFunc("AH_RegisterCommands' not in l for l in jlines),
        "仅函数定义行，零 call / 零 ExecuteFunc 引用")
    chk("T3.ff2_registration", refs["FF2"] == [29964, 31669]
        and 'call PMI("FF2",AH)' in jlines[29963])
    chk("T3.db2_chat_action", refs["DB2"] == [29882, 97752]
        and "TriggerAddAction(t,function DB2)" in jlines[97751])
    dialog_chat = [i + 1 for i in range(97740, 97752)
                   if "TriggerRegisterPlayerChatEvent(t," in jlines[i]]
    A("  DB2 聊天触发器注册行=%s" % dialog_chat)
    chk("T3.db2_chat_players", dialog_chat == list(range(97742, 97752)))
    chk("T3.ah_local", '"-ah"' in jlines[29910] and "CB2" not in jlines[29910])
    # FF2 体内门槛
    ff2_gate = {
        "elapsed_gt60": [i + 1 for i in range(31668, 31690) if "TimerGetElapsed(M))>60" in jlines[i]],
        "elapsed_lt15": [i + 1 for i in range(31668, 31690) if "TimerGetElapsed(M))<15" in jlines[i]],
        "player_WO": [i + 1 for i in range(31668, 31690) if "GetTriggerPlayer()!=WO" in jlines[i]],
        "IL_false": [i + 1 for i in range(31668, 31690) if "IL==false" in jlines[i]],
        "uk2": [i + 1 for i in range(31668, 31690) if "set UK=2" in jlines[i]],
    }
    A("  FF2 门槛: %s" % ff2_gate)
    chk("T3.ff2_gates", ff2_gate["elapsed_gt60"] == [31670] and ff2_gate["elapsed_lt15"] == [31673]
        and ff2_gate["player_WO"] == [31677] and ff2_gate["IL_false"] == [31681] and ff2_gate["uk2"] == [31683])
    zb2_gate = {
        "mode1": [i + 1 for i in range(31625, 31649) if '"-mode1"' in jlines[i]],
        "mode2": [i + 1 for i in range(31625, 31649) if '"-mode2"' in jlines[i]],
        "elapsed_gt60": [i + 1 for i in range(31625, 31649) if "TimerGetElapsed(M))>60" in jlines[i]],
        "elapsed_lt15": [i + 1 for i in range(31625, 31649) if "TimerGetElapsed(M))<15" in jlines[i]],
    }
    A("  ZB2 门槛: %s" % zb2_gate)
    chk("T3.zb2_gates", zb2_gate == {"mode1": [31628], "mode2": [31629],
        "elapsed_gt60": [31633], "elapsed_lt15": [31636]})
    chk("T3.wo_init", [i + 1 for i in range(3740, 3765) if re.search(r"set WO=", jlines[i])] != [])

    # ---- T4 计时器 M ----
    A("")
    A("== T4 计时器 M 创建/启动与 elapsed 语义 ==")
    m_create = [i + 1 for i, l in enumerate(jlines) if re.search(r"\bset M=CreateTimer\(\)", l)]
    m_start = [i + 1 for i, l in enumerate(jlines) if "TimerStart(M,99999" in l]
    A("  M=CreateTimer lines=%s TimerStart(M,99999) lines=%s" % (m_create, m_start))
    A("  HA1=%s InitTrig_Map=%s（HA1 体 7417..7482；main 内联同段 92674..）" % (fb.get("HA1"), fb.get("InitTrig_Map")))
    trig_map_call = [i + 1 for i, l in enumerate(jlines) if "call HA1()" in l]
    A("  call HA1() lines=%s" % trig_map_call)
    chk("T4.timer_m", m_create == [7419, 92675] and m_start == [7427, 92683])
    chk("T4.ha1", fb.get("HA1") == (7417, 7482) and trig_map_call == [7484])

    # ---- T5 config 玩家槽与 main 首选中 ----
    A("")
    A("== T5 config 槽位/阵营与 main 首选中单位 ==")
    cfg = jlines[98237:98425]
    cfg_text = "\n".join(cfg)
    players_cfg = [int(x) for x in re.findall(r"SetPlayerController\(Player\((\d+)\),MAP_CONTROL_USER\)", cfg_text)]
    races = re.findall(r"SetPlayerRacePreference\(Player\((\d+)\),(RACE_PREF_\w+)\)", cfg_text)
    A("  SetPlayers=%s SetTeams=%s Placement=%s" % (
        "SetPlayers(10)" in cfg_text, "SetTeams(10)" in cfg_text,
        "MAP_PLACEMENT_TEAMS_TOGETHER" in cfg_text))
    A("  user_players=%s" % players_cfg)
    A("  races=%s" % races)
    sl = re.findall(r"DefineStartLocation\((\d+),(-?[\d.]+),(-?[\d.]+)\)", cfg_text)
    A("  start_locations=%s count=%d" % (sl[:2], len(sl)))
    chk("T5.config_players", players_cfg == [1, 2, 3, 4, 5, 7, 8, 9, 10, 11]
        and len(re.findall(r"DefineStartLocation\(", cfg_text)) == 10)
    chk("T5.config_races", races == [("1", "RACE_PREF_NIGHTELF"), ("2", "RACE_PREF_NIGHTELF"),
        ("3", "RACE_PREF_NIGHTELF"), ("4", "RACE_PREF_NIGHTELF"), ("5", "RACE_PREF_NIGHTELF"),
        ("7", "RACE_PREF_UNDEAD"), ("8", "RACE_PREF_UNDEAD"), ("9", "RACE_PREF_UNDEAD"),
        ("10", "RACE_PREF_UNDEAD"), ("11", "RACE_PREF_UNDEAD")])
    bo = [i + 1 for i in range(7416, 7446) if jlines[i].startswith("set BO[")]
    co = [i + 1 for i in range(7416, 7446) if jlines[i].startswith("set CO[")]
    A("  BO/CO 赋值行: BO=%s CO=%s" % (bo, co))
    chk("T5.bo_co", len(bo) == 6 and len(co) == 6 and "set BO[1]=Player(1)" == jlines[7432]
        and "set CO[1]=Player(7)" == jlines[7438])
    # main 内首选中（ClearSelectionForPlayer + SelectUnitAddForPlayer 成对）
    main_sel = []
    for i in range(91234, 98237):
        if "SelectUnitAddForPlayer(" in jlines[i]:
            prev = jlines[i - 1] if i > 0 else ""
            main_sel.append((i + 1, jlines[i].strip(), prev.strip()))
    A("  main SelectUnitAddForPlayer 站数=%d 首/末=%s / %s" % (
        len(main_sel), main_sel[0][0] if main_sel else None, main_sel[-1][0] if main_sel else None))
    for ln, cur, prev in main_sel:
        A("    L%d %s | prev=%s" % (ln, cur, prev))
    chk("T5.main_initial_selection", len(main_sel) == 10
        and all(prev.startswith("call ClearSelectionForPlayer(") for _, _, prev in main_sel)
        and main_sel[0][0] == 93212 and main_sel[-1][0] == 93293)
    ncop = re.findall(r"CreateUnit\(Player\(\d+\),(\d+),", "\n".join(jlines[93208:93298]))
    A("  main 首选中单位 CreateUnit 4CC 数值=%s（0x%08x=%r；10 枚同型=%s）" % (
        sorted(set(ncop)), int("1852010352"), int("1852010352").to_bytes(4, "big"),
        len(ncop) == 10 and set(ncop) == {"1852010352"}))
    chk("T5.main_ncop_units", len(ncop) == 10 and set(ncop) == {"1852010352"}
        and int("1852010352").to_bytes(4, "big") == b"ncop")
    alpha_line = jlines[93197].strip()
    A("  Z01 线 93198=%s（远端玩家 alpha=25；本地 255）" % alpha_line)
    chk("T5.z01_alpha", alpha_line == "set Z01=25"
        and "SetUnitVertexColor(CT0,255,255,255,Z01)" in jlines[93215])

    # ---- T6 生效 Blizzard.j 包装展开 ----
    A("")
    A("== T6 生效 Blizzard.j：CinematicModeBJ 包装与 UI 调用点 ==")
    for nm in ["ShowInterface", "EnableUserUI", "EnableUserControl", "CinematicModeBJ",
               "CinematicModeExBJ", "SetCinematicScene", "EndCinematicScene",
               "ForceCinematicSubtitles", "SetUserControlForceOn", "SetUserControlForceOff"]:
        r = find_lines(bjlines, nm)
        A("  BJ %-24s lines=%s" % (nm, r[:12]))
    bjfb = function_bounds(bjlines)
    A("  BJ func CinematicModeExBJ=%s CinematicModeBJ=%s MarkGameStarted=%s" % (
        bjfb.get("CinematicModeExBJ"), bjfb.get("CinematicModeBJ"), bjfb.get("MarkGameStarted")))
    chk("T6.bj_cine_bounds", bjfb.get("CinematicModeExBJ") == (6501, 6561)
        and bjfb.get("CinematicModeBJ") == (6564, 6566))
    const_fade = [i + 1 for i, l in enumerate(bjlines) if re.search(r"bj_CINEMODE_INTERFACEFADE\s*=\s*0\.50", l)]
    const_gate = [i + 1 for i, l in enumerate(bjlines) if re.search(r"bj_GAME_STARTED_THRESHOLD\s*=\s*0\.01", l)]
    A("  bj_CINEMODE_INTERFACEFADE=0.50 line=%s；bj_GAME_STARTED_THRESHOLD=0.01 line=%s" % (const_fade, const_gate))
    chk("T6.consts", const_fade == [114] and const_gate == [36])
    A("  CinematicModeBJ 体 6564-6566: %s" % " | ".join(x.strip() for x in bjlines[6563:6566]))
    A("  CinematicModeExBJ 6522/6523/6544/6545: %s | %s | %s | %s" % (
        bjlines[6521].strip(), bjlines[6522].strip(), bjlines[6543].strip(), bjlines[6544].strip()))
    chk("T6.cine_true", "call ShowInterface(false, interfaceFadeTime)" in bjlines[6521]
        and "call EnableUserControl(false)" in bjlines[6522])
    chk("T6.cine_false", "call ShowInterface(true, interfaceFadeTime)" in bjlines[6543]
        and "call EnableUserControl(true)" in bjlines[6544])
    chk("T6.cine_bj_wrapper", "call CinematicModeExBJ(cineMode, forForce, bj_CINEMODE_INTERFACEFADE)" in bjlines[6564])
    game_started_set = [i + 1 for i, l in enumerate(bjlines) if re.search(r"set bj_gameStarted\s*=\s*true", l)]
    A("  set bj_gameStarted=true lines=%s；MarkGameStarted=%s" % (game_started_set, bjfb.get("MarkGameStarted")))
    chk("T6.bj_game_started", game_started_set == [10062] and bjfb.get("MarkGameStarted") == (10061, 10064))
    bj_init_ui = []
    for fn in ["InitRescuableBehaviorBJ", "InitSummonableCaps", "InitQueuedTriggers"]:
        s, e = bjfb.get(fn, (0, 0))
        txt = "\n".join(bjlines[s - 1:e]) if s else ""
        if any(re.search(r"\b" + k + r"\b", txt) for k in ["ShowInterface", "EnableUserUI", "EnableUserControl", "CinematicMode"]):
            bj_init_ui.append(fn)
    chk("T6.map_init_bj_clean", bj_init_ui == [], "map main 调用的 BJ init 函数内 UI 调用=%s" % bj_init_ui)
    # 地图 main 调用的 BJ 函数名清点（抽查无 UI 包装）
    main_body = "\n".join(jlines[91234:98237])
    main_calls = sorted(set(re.findall(r"\bcall\s+(\w+)\s*\(", main_body)))
    bj_ui_in_main = [c for c in main_calls if c in ["CustomVictoryDialogBJ", "CustomDefeatDialogBJ",
        "ShowInterfaceForceOn", "ShowInterfaceForceOff", "CinematicModeBJ", "CinematicModeExBJ",
        "EnableUserControl", "EnableUserUI", "ShowInterface"]]
    A("  main 直接调用命中 UI/BJ 包装集=%s（main 调用集合 %d 名）" % (bj_ui_in_main, len(main_calls)))
    chk("T6.main_no_ui", bj_ui_in_main == [])

    # ---- T8 英雄选取/其余选择点（区分「未取得英雄」与「当前空选」） ----
    A("")
    A("== T8 英雄选取与其余选择点（未取得英雄 ≠ 当前空选） ==")
    init_cop = find_lines(jlines, "InitTrig_Circle_of_Power")
    hd1_lines = find_lines(jlines, "HD1")
    A("  InitTrig_Circle_of_Power refs=%s；HD1 refs=%s（仅定义+被死触发器调用）" % (
        init_cop, hd1_lines))
    chk("T8.cop_trigger_dead", init_cop == [8089] and hd1_lines == [7936, 8090]
        and "call HD1()" in jlines[8089])
    # main 之外的 Clear/Select 点按函数归属统计
    sel_groups = {}
    for i, l in enumerate(jlines):
        if "ClearSelectionForPlayer(" in l or "SelectUnitAddForPlayer(" in l:
            f = enclosing(jlines, i + 1)
            name = f[1].split()[1] if f and len(f[1].split()) > 1 else "?"
            sel_groups.setdefault(name, []).append(i + 1)
    A("  Clear/Select 调用归属函数=%s" % sorted(sel_groups))
    chk("T8.selection_sites", sel_groups["HD1"] == [
        7970, 7971, 7979, 7980, 7988, 7989, 7997, 7998, 8006, 8007,
        8015, 8016, 8024, 8025, 8033, 8034, 8042, 8043, 8051, 8052]
        and sel_groups["main"] == [
            93211, 93212, 93220, 93221, 93229, 93230, 93238, 93239, 93247, 93248,
            93256, 93257, 93265, 93266, 93274, 93275, 93283, 93284, 93292, 93293]
        and len(sel_groups) == 27)
    # 库存站属于 II0/BL0 两间商店。另核对被出售对象的 4CC 与资源节。
    stock0 = [i + 1 for i, l in enumerate(jlines)
              if re.search(r"AddUnitToStock\((II0|BL0),1747989059,0,0\)", l)]
    stock12 = [i + 1 for i, l in enumerate(jlines)
               if "AddUnitToStock(II0,1747989059,1,2)" in l or "AddUnitToStock(BL0,1747989059,1,2)" in l]
    A("  h02C=1747989059 初始库存 0 站=%s；改 1,2 站=%s" % (stock0, stock12))
    chk("T8.shop_stock_sites", stock0 == [7708, 7931, 92959, 93177] and stock12 == [32828, 32830])
    for member, table, rawcode, expected in zip(
        shop_members, shop_tables, (b"e025", b"u00Q", b"h02C"),
        (b"Ancient of Wonders", b"Tomb of Relics", b"Observer Wards"),
    ):
        pattern = rb"(?m)^\[" + rawcode + rb'\]\r?\nName="' + expected + rb'"\r?$'
        chk("T8.object_" + rawcode.decode("ascii"),
            table is not None and re.search(pattern, table) is not None,
            "%s sha256=%s" % (member.decode("ascii"), sha256_bytes(table) if table else "missing"))
    chk("T8.shop_owners",
        "set II0=CreateUnit(EO,1697657397," in jlines[92875]
        and "set BL0=CreateUnit(EO,1966092369," in jlines[93095]
        and (1697657397).to_bytes(4, "big") == b"e025"
        and (1966092369).to_bytes(4, "big") == b"u00Q"
        and (1747989059).to_bytes(4, "big") == b"h02C")
    # 选人出售触发器：YB2/KV2/L72 三体不含任何界面/控制权/选择 native
    sell_handlers = {}
    for fn in ["YB2", "KV2", "L72"]:
        s, e = fb.get(fn, (0, 0))
        body = "\n".join(jlines[s - 1:e]) if s else ""
        hits = [nm for nm in UI_NATIVES + BJ_WRAPPERS + ["SelectUnit", "ClearSelection",
                "SelectUnitAddForPlayer", "ClearSelectionForPlayer"] if re.search(r"\b" + nm + r"\b", body)]
        sell_handlers[fn] = (s, e, hits)
    A("  EVENT_UNIT_SELL 处理体=%s" % sell_handlers)
    chk("T8.sell_handlers_clean", all(v[2] == [] for v in sell_handlers.values())
        and sell_handlers["YB2"][:2] == (33947, 33978)
        and sell_handlers["KV2"][:2] == (35817, 35848)
        and sell_handlers["L72"][:2] == (36111, 36129))
    # 初始 'ncop' 自带能力 A141/A1WI → JQO 施法链是 glyph，不是 UI 切换
    spell_chain = [i + 1 for i, l in enumerate(jlines) if "GetSpellAbilityId()==1093743665" in l]
    A("  A141/A1WI 施法判定站=%s（JQO→JPO→JTO glyph 链，无 ShowInterface/EnableUser*）" % spell_chain)
    chk("T8.glyph_not_ui", spell_chain == [21023] and 'call JQO()' in jlines[22474])
    A("  选择事件注册：97470 EVENT_PLAYER_UNIT_SELECTED / 97473 EVENT_PLAYER_UNIT_DESELECTED；条件 UVO/UZO 无 UI native")

    # ---- T7 结论行（静态可达性） ----
    A("")
    A("== T7 静态可达性结论 ==")
    A("  R1 普通无命令路径的已查脚本站点未见上述界面调用。引擎侧启动显隐见证据档")
    A("  R2 已识别的脚本路径=聊天命令 \"-ah\" → DB2(29964 PMI(\"FF2\",AH), AH=DC2==\"-ah\" 29911) → ExecuteFunc(\"FF2\") → FF2 门(TimerGetElapsed(M) ∈[15,60] ∧ GetTriggerPlayer()==WO ∧ IL==false) → C82 → C52")
    A("  R3 C52 序：CinematicModeBJ(true) [→CinematicModeExBJ→ShowInterface(false,0.5)+EnableUserControl(false)] → PauseGame(false) → EnableUserControl(false) → CO2() → EnableUserControl(true) → M4I(1) → CinematicModeBJ(false) [→ShowInterface(true,0.5)+EnableUserControl(true)]")
    A("  R4 \"-mode1\"/\"-mode2\" 路径(ZB2/ZE2/AH_RegisterCommands) 在脚本内零注册/零调用引用=静态死代码；不排除引擎侧按名调用未证")
    A("  R5 FF2 的计时门为闭区间 [15,60]，M 在 7419/92675 创建，7427/92683 启动")
    A("  R6 config：10 个 MAP_CONTROL_USER 槽 Player(1..5) NIGHTELF + Player(7..11) UNDEAD，10 队，起点 10 槽同坐标；main 为每槽 CreateUnit 'ncop'(1852010352) 并 ClearSelectionForPlayer+SelectUnitAddForPlayer 首选中（10 对，93211..93293）")
    A("  R7 bj_gameStarted 定时器阈值为 0.01s（10062/10069）。回调已执行且本地 force 门满足时，CinematicModeBJ 传入 0.50")
    A("  R8 地图脚本未调用 CustomVictoryDialogBJ/CustomDefeatDialogBJ/ShowInterfaceForce*/CinematicFade*/SetUserControlForce*=0；Blizzard.j ShowInterface/EnableUserUI/EnableUserControl 的其余调用点不在普通开局路径")
    A("  R9 main 对各本地玩家有 'ncop' 选择请求，实际选集待核。h02C 为两间商店的 Observer Wards。YB2/KV2/L72 函数体中未见直接 UI/选择调用")
    A("")
    A("== 验证 ==")
    A("零桥只读探针；未启动/附加 War3.exe；未修改 crates/；资产不入库。")
    A("PASS=%d FAIL=%d" % (sum(1 for l in out if l.startswith("[PASS]")), len(fails)))
    if fails:
        A("FAILED: %s" % ",".join(fails))
    text = "\n".join(out) + "\n"

    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    if mode == "--write":
        if fails:
            print(text, end="")
            sys.exit(1)
        os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(text, end="")
    elif mode == "--check":
        cur = open(SUMMARY, "r", encoding="utf-8").read()
        same = cur == text
        print("CHECK same=%s sha256=%s bytes=%d" % (
            same, sha256_bytes(text.encode("utf-8")), len(text.encode("utf-8"))))
        if not same:
            sys.exit(1)
    else:
        print(text, end="")
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
