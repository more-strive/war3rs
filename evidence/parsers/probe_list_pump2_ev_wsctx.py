# -*- coding: utf-8 -*-
"""LIST-PUMP2-EV 探针：slot11 门六直装类 [+0x214]/[+0x210] 写站语境＋World 域 27 站逐站业务名
＋e0313 根派发站照录＋CEvent 三宿主业务名（R401 沿留①②③④）。

用法：
  python -I evidence/parsers/probe_list_pump2_ev_wsctx.py          # 打印并自检
  python -I evidence/parsers/probe_list_pump2_ev_wsctx.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_list_pump2_ev_wsctx.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/list-pump2-ev-20261215.md；menu 台账 R401 沿留①②③④）：
  Q1 六直装类（CTeamColorMenu/CBattleNetProfileListBox/CLeaderboardList/CQuestList/
     CQuestItemList/CMultiboardList）各自 [+0x214]/[+0x210] 写站语境：vtable 全表 diff＋
     ctor→基类 ctor 清零＋slot55 覆写双旗＋CTeamColorMenu 槽行装载体 0x6f29eac0＋
     共享机械（slot21 键分派臂置旗族 b7xx＋[+0x210] 单写桩对 0x6f28eb60/0x6f28eb80）。
  Q2 World 域 27 站逐站业务名（e0313 沿留5 口径＝域归属＋RTTI/锚串/在库 join 命名，
     不深取体级）：buff/ability/missile/damage 族 vtable 成员三元组＋锚串 imm 站。
  Q3 e0313 根派发站照录（对局线域）：0x6f09bf29 `call [eax+0x24]` 字节钉＋FHDRV-EV5 §F join。
  Q4 FUN_6f290130/0x6f296e50/0x6f29b900 三宿主业务名：CMapPreferenceBox slot55 绑定体＋
     CEvent 缺席门/命中发射体（成员表查重极性对）。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll。
容器定界纪律：extent() 只在 ret 后随 CC/序言处收口（R401 修正规则）；指令操作数内
假 E8 字节会污染 TARGETS/find_entry（假 E8 双源坑），caller 容器仅在 extent 界内claim。
"""
import hashlib
import os
import re
import struct
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    va2off as _va2off_secs,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "list-pump2-ev-wsctx.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
BODIES = os.path.join("evidence", "parsers", "probe_e0250e_bodies.py")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

data, base, secs = load_pe(GAME)


def va2off(va):
    return _va2off_secs(secs, va)


def rd(va):
    return struct.unpack_from("<I", data, va2off(va))[0]


def rstr(va, n=160):
    o = va2off(va)
    if o is None:
        return None
    return data[o:o + n].split(b"\0", 1)[0].decode("ascii", "replace")


tsec = [(sva, raw, min(v, r)) for name, sva, v, raw, r in secs if name == ".text"][0]
sva, raw, sz = tsec
c = data[raw:raw + sz]


def disasm(entry, maxb):
    off = va2off(entry)
    return list(md.disasm(data[off:off + maxb], entry))


def extent_end(entry, maxb=0x8000):
    """linear-disasm end: first ret whose next byte is CC or next two bytes are 55 8b (R401 rule)."""
    end = None
    for x in disasm(entry, maxb):
        if x.mnemonic.startswith("ret"):
            nxt = x.address + x.size
            b = data[va2off(nxt):va2off(nxt) + 1]
            if b == b"\xcc" or data[va2off(nxt):va2off(nxt) + 2] == b"\x55\x8b":
                end = nxt
                break
    return end


def raw_e8_sites(target):
    """raw E8 byte sites (may contain operand-coincidence false sites; byte facts only)."""
    return [sva + i for i in range(len(c) - 5)
            if c[i] == 0xE8 and
            (sva + i + 5 + struct.unpack_from("<i", c, i + 1)[0]) & 0xFFFFFFFF == target]


def e8_callees(entry, maxb=0x8000):
    return [int(x.op_str, 16) for x in disasm(entry, maxb)
            if x.mnemonic == "call" and x.op_str.startswith("0x")]


def rtti_name(vft):
    if va2off(vft - 4) is None:
        return None
    prev = rd(vft - 4)
    if va2off(prev) is None:
        return None
    sig, _o, _cd, ptd, _pcd = struct.unpack_from("<5I", data, va2off(prev))
    if sig != 0 or va2off(ptd + 8) is None:
        return None
    o = va2off(ptd + 8)
    name = data[o:o + 300].split(b"\0", 1)[0].decode("ascii", "replace")
    return name if name.startswith(".?A") else None


def aligned_rdata_refs(val):
    hits = []
    for name, sva2, v, raw2, r in secs:
        if name != ".rdata":
            continue
        seg = data[raw2:raw2 + min(v, r)]
        for i in range(0, len(seg) - 3, 4):
            if struct.unpack_from("<I", seg, i)[0] == val:
                hits.append(sva2 + i)
    return hits


def text_imm_sites(val):
    pat = struct.pack("<I", val)
    sites, idx = [], 0
    while True:
        j = c.find(pat, idx)
        if j < 0:
            break
        sites.append(sva + j)
        idx = j + 1
    return sites


def vt_join(fn, maxback=200):
    """(ref, vt, slot, class) for each aligned .rdata ref with COL within maxback dwords."""
    out = []
    for A in aligned_rdata_refs(fn):
        for k in range(1, maxback):
            vt = A - 4 * k
            nm = rtti_name(vt)
            if nm:
                out.append((A, vt, (A - vt) // 4, nm))
                break
    return out


def strs_bounded(entry):
    e = extent_end(entry)
    if e is None:
        return None, []
    out = []
    for x in disasm(entry, e - entry):
        for m in re.finditer(r"0x([0-9a-f]{8})", x.op_str):
            v = int(m.group(1), 16)
            if not (0x6F800000 <= v < 0x6FA00000):
                continue
            s = rstr(v, 140)
            if s and len(s) >= 4 and s.isprintable():
                out.append(s)
    return e, out


def bodies_fieldscan(disp):
    p = subprocess.run(
        [sys.executable, "-I", BODIES, GAME, "--fieldscan", "0x6f001000", "0x6fa00000", disp],
        capture_output=True, encoding="utf-8", errors="replace",
    )
    rows = []
    for ln in p.stdout.splitlines():
        m = re.match(r"  fn=0x([0-9a-f]{8})  0x([0-9a-f]{8}): (.+?)\s+\[W\]", ln)
        if m:
            rows.append((int(m.group(2), 16), int(m.group(1), 16), m.group(3)))
    return rows


def census_vcall_disp32(disp):
    hits = []
    for i in range(len(c) - 7):
        b0, b1 = c[i], c[i + 1]
        if b0 == 0xFF and b1 in (0x90, 0x91, 0x92, 0x93, 0x96, 0x97):
            if struct.unpack_from("<I", c, i + 2)[0] == disp:
                hits.append(sva + i)
    return hits


# ---------------------------------------------------------------- fixed tables
BASE_VT = 0x6F976390  # CListBoxWar3
SIX = [
    (0x6F97989C, "CTeamColorMenu", {1: 0x6F28B000, 3: 0x6F296B80, 14: 0x6F297A70, 21: 0x6F297930,
                                    26: 0x6F2975C0, 27: 0x6F297590, 50: 0x6F2923B0, 55: 0x6F290FB0,
                                    59: 0x6F296050, 60: 0x6F298DD0, 73: 0x6F2919A0, 74: 0x6F28D9C0}),
    (0x6F97AFD0, "CBattleNetProfileListBox", {1: 0x6F28A7F0, 3: 0x6F296290, 55: 0x6F28F070,
                                              59: 0x6F295FD0, 73: 0x6F291950, 74: 0x6F28D670}),
    (0x6F992644, "CLeaderboardList", {1: 0x6F38AB90, 73: 0x6F398FA0, 74: 0x6F390340}),
    (0x6F9931FC, "CQuestList", {1: 0x6F38AFE0, 73: 0x6F398FC0, 74: 0x6F3903F0}),
    (0x6F993500, "CQuestItemList", {1: 0x6F38AEC0, 59: 0x6F39F3D0, 73: 0x6F398FB0, 74: 0x6F3903C0}),
    (0x6F995184, "CMultiboardList", {1: 0x6F3BFEF0, 73: 0x6F3C0AD0, 74: 0x6F3C0510}),
]
HUD_CTORS = {
    "CLeaderboardList": 0x6F381FC0,
    "CQuestList": 0x6F383A40,
    "CQuestItemList": 0x6F383910,
    "CMultiboardList": 0x6F3BF420,
}
BASE_CTOR = 0x6F288A90
B7XX = [0x6F29B7A0, 0x6F29B880, 0x6F29BB80, 0x6F29BC00, 0x6F29BC80, 0x6F29BD30]
SLOT21_ARMS = [
    (0x6F2976ED, 0x6F29BC00), (0x6F29770F, 0x6F29BB80), (0x6F297720, 0x6F29B880),
    (0x6F297731, 0x6F29B7A0), (0x6F297742, 0x6F29BD30), (0x6F297753, 0x6F29BC80),
]
SLOT94 = {0x6F978A3C: ("CMapPreferenceBox", 0x6F29ABB0), 0x6F977D44: ("CCheckListBox", 0x6F29AB00)}

# Q2: (station, host, business name, join tag)
WORLD27 = [
    (0x6F355122, 0x6F355118, "buff 注册/提示域宿主（'RegisterBuffOnce'/'Tool tip missing!'/MiniMapAllyButton 纹理键·零 E8 零 vt＝间接寻址面）", "新"),
    (0x6F46DDC6, 0x6F46DD80, "Unit_InsertAbil 单位能力链头插", "e0310/e0278 join"),
    (0x6F49AFDF, 0x6F49AF30, "CBuffAuraThorns slot63 光环荆棘 buff 体（CAbilityCouple.cpp 锚）", "新"),
    (0x6F49E3FF, 0x6F49E370, "CBuffAuraVampiric 光环吸血 buff 体（'IllusionsCanRestoreLife'）", "新"),
    (0x6F4EB1A6, 0x6F4EB170, "CMissileCarrionSwarm::DamageTarget 腐肉蜂群伤害目标体", "新·e0250e A 类 join"),
    (0x6F525F11, 0x6F525E50, "CBuffItemVampirePotion 物品吸血药水 buff 体（'MagicImmunesResistLeech'）", "新"),
    (0x6F52F184, 0x6F52F120, "伤害/杂项 misc 读形宿主（DAT_6fbb81d4 比较·'InvulnSummonDispelDamage'/'PingColor'）", "e0313 附录/e0313y join"),
    (0x6F544505, 0x6F5444D0, "回复/再生 buff 族共享 slot3 体（CBuffRejuvination/CBuffRegeneration/CBuffRegenLife/CBuffRegenMana/CBuffEatTree）", "新"),
    (0x6F561030, 0x6F560F80, "CAbilityThorns/CAbilityThornyShield slot63 荆棘能力体", "新"),
    (0x6F56B73E, 0x6F56B6FC, "CAbility 域 'BuildingAngle' misc 读形宿主（零 E8 零 vt＝间接寻址面）", "新"),
    (0x6F573B22, 0x6F573B10, "0x6f57 带无串宿主（自递归·间接寻址面）", "新"),
    (0x6F5A8B3F, 0x6F5A8B10, "CBuffFrostArmor slot63 霜甲 buff 体", "新"),
    (0x6F5B3B7D, 0x6F5B3B30, "CMissileDrain slot33 抽取弹道体", "e0313t/u Drain join"),
    (0x6F5BA060, 0x6F5B9FC0, "CAbilityHolyBolt vt+0x424 施法级体", "e0310 AHhb join"),
    (0x6F5BB2E2, 0x6F5BB2B0, "伤害/misc 读形宿主（TRef 期望值域·DAT_6fbb81d4 push）", "e0250e A 类 join"),
    (0x6F60ECB7, 0x6F60EC60, "CMissileManaBurn slot33 魔法燃烧弹道体", "e0313t/u ManaBurn join"),
    (0x6F60EFD9, 0x6F60EFD7, "形态域宿主（'MorphAlternateDisable'）", "新"),
    (0x6F62F1F2, 0x6F62F1E0, "CSaveGame 域宿主（CSaveGame.h 锚×2＋'%s%d'＋delete 重载语境）", "新"),
    (0x6F67DD2F, 0x6F67DC40, "CUnit::ReceiveDamage 承伤管线（CUnit vt slot72=+0x120）", "E-0240/e0313 join"),
    (0x6F6AF8D3, 0x6F6AF815, "伤害免疫门域宿主（'MagicImmunesResistDamage'）", "新"),
    (0x6F6B01E6, 0x6F6B0170, "炮兵族共享 slot51 弹道体（CArtillery/CMissileSummonFactory/ClusterRockets/FragShards/BallsOfFire/FrostBreath/CBuffArtillery/PlagueToss/ArtilleryLine 九表）", "新·e0257 AttackGate caller join"),
    (0x6F6B03CE, 0x6F6B0320, "弹道更新域宿主（AttackGateHost_Query caller·e0257 join）", "e0257 join"),
    (0x6F6B0556, 0x6F6B04E0, "弹道更新域宿主（AttackGateHost_Query caller·e0257 join）", "e0257 join"),
    (0x6F6B09DC, 0x6F6B0930, "CArtilleryLine slot54 炮兵线弹道体", "新"),
    (0x6F6B0CB1, 0x6F6B0C60, "CMissileBounce slot51 反弹弹道体（+0xcc 槽 e0250h join）", "e0250e/h join"),
    (0x6F6B1771, 0x6F6B1660, "闪电/弹道共用缩放结算体（EV8 §C param_2 写通 0 join；callers=ChainLightning/Drain/ForkedLightning/LightningAttack/Morph）", "e0313x/EV8 join"),
    (0x6F6B6EC3, 0x6F6B6E70, "CMissile 族弹道更新域 callee（FUN_6f6afb60 直接目标·e0250 join）", "E-0250 join"),
]
VT_TRIPLES = [
    (0x6F49AF30, 0x6F9BBE64, 0x6F9BBD68, 63, ".?AVCBuffAuraThorns@@"),
    (0x6F49E370, 0x6F9BCD08, 0x6F9BCB98, 92, ".?AVCBuffAuraVampiric@@"),
    (0x6F525E50, 0x6F9F6B00, 0x6F9F6990, 92, ".?AVCBuffItemVampirePotion@@"),
    (0x6F5444D0, 0x6F9F9430, 0x6F9F9424, 3, ".?AVCBuffRejuvination@@"),
    (0x6F5444D0, 0x6F9F9BE4, 0x6F9F9BD8, 3, ".?AVCBuffRegeneration@@"),
    (0x6F560F80, 0x6FA020E4, 0x6FA01FE8, 63, ".?AVCAbilityThorns@@"),
    (0x6F560F80, 0x6FA02440, 0x6FA02344, 63, ".?AVCAbilityThornyShield@@"),
    (0x6F5A8B10, 0x6FA31040, 0x6FA30F44, 63, ".?AVCBuffFrostArmor@@"),
    (0x6F5B3B30, 0x6FA203AC, 0x6FA20328, 33, ".?AVCMissileDrain@@"),
    (0x6F60EC60, 0x6FA3F154, 0x6FA3F0D0, 33, ".?AVCMissileManaBurn@@"),
    (0x6F67DC40, 0x6FA4A824, 0x6FA4A704, 72, ".?AVCUnit@@"),
    (0x6F6B0930, 0x6FA50654, 0x6FA5057C, 54, ".?AVCArtilleryLine@@"),
    (0x6F6B0C60, 0x6F9EBF18, 0x6F9EBE4C, 51, ".?AVCMissileBounce@@"),
]
ART51_REFS = [0x6FA055B4, 0x6FA05ADC, 0x6FA06634, 0x6FA160D0, 0x6FA16518,
              0x6FA16EDC, 0x6FA25600, 0x6FA41B10, 0x6FA50648]
STRINGS_PINS = [
    (0x6F355118, "RegisterBuffOnce"), (0x6F355118, "Tool tip missing!"),
    (0x6F4EB170, "CMissileCarrionSwarm::DamageTarget"),
    (0x6F52F120, "InvulnSummonDispelDamage"), (0x6F52F120, "PingAdvisorColor"),
    (0x6F60EFD7, "MorphAlternateDisable"),
    (0x6F62F1E0, "Game/CSaveGame.h"), (0x6F6AF815, "MagicImmunesResistDamage"),
    (0x6F49AF30, "unit\\CAbilityCouple.cpp"), (0x6F49E370, "IllusionsCanRestoreLife"),
    (0x6F525E50, "MagicImmunesResistLeech"),
]


def run():
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    check("p0_game_dll_sha256", sha == GAME_DLL_SHA256, sha[:16])
    emit("")

    r214 = bodies_fieldscan("0x214")
    r210 = bodies_fieldscan("0x210")
    check("q1_roster_214_94", len(r214) == 94, f"[+0x214] 写站＝{len(r214)}（bodies 权威复扫·R401 同口径）")
    emit(f"    [+0x210] 写站＝{len(r210)}（本窗新扫·权威口径）")
    emit("")

    emit("## Q1 六直装类 [+0x214]/[+0x210] 写站语境（R401 沿留①）")
    # --- vtable full diff (byte facts) ---
    vt_ok = True
    for vt, name, expect in SIX:
        got = {}
        for off in range(0, 0x160, 4):
            if rd(vt + off) != rd(BASE_VT + off):
                got[off // 4] = rd(vt + off)
        if got != expect:
            vt_ok = False
            emit(f"    !! {name} overrides mismatch: {got}")
    check("q1_vtable_diffs", vt_ok,
          "六类 vtable 全表 diff（0..0x160）＝glue 两类自有带 0x6f28-0x6f29／HUD 四类自有带 0x6f38-0x6f3c（slot1/73/74[/59] 覆写族）")
    # --- four HUD: ctor -> base ctor; own overrides zero stations ---
    hud_ctor_ok = all(BASE_CTOR in e8_callees(f, 0x3000) for f in HUD_CTORS.values())
    check("q1_hud_ctors_call_base", hud_ctor_ok,
          "四 HUD ctor（0x6f381fc0/0x6f383a40/0x6f383910/0x6f3bf420）E8 调基类 ctor 0x6f288a90＝[+0x214]/[+0x210]=0 清零站 0x6f288b0f/0x6f288b05 沿承")
    fns214 = {fn for _, fn, _ in r214}
    fns210 = {fn for _, fn, _ in r210}
    hud_own = []
    for vt, name, expect in SIX[2:]:
        hud_own += [f for f in [HUD_CTORS[name]] + list(expect.values())
                    if f in fns214 or f in fns210]
    check("q1_hud_own_zero_stations", hud_own == [],
          "四 HUD 类自有带（ctor＋slot1/73/74[/59] 覆写族）[+0x214]/[+0x210] 写站＝0＝写语境全沿承基类机械（ctor 清零＋slot55 基尾旗 0x6f28ff90＋slot11 门 FUN_6f297f70）")
    # --- CTeamColorMenu ---
    e = extent_end(0x6F290FB0)
    ok = (e == 0x6F2910BB and data[va2off(e):va2off(e) + 1] == b"\xcc"
          and (0x6F2910A2, 0x6F290FB0) in [(st, fn) for st, fn, _ in r210]
          and (0x6F2910AC, 0x6F290FB0) in [(st, fn) for st, fn, _ in r214])
    check("q1_teamcolor_slot55", ok,
          "CTeamColorMenu slot55 覆写 0x6f290fb0（extent [..0x6f2910bb)·CC 收口）＝[+0x210]=1@0x6f2910a2＋[+0x214]=1@0x6f2910ac 绑定尾双旗（同基 slot55 尾形）")
    e2, s2 = strs_bounded(0x6F29EAC0)
    ok2 = ((0x6F29ECEA, 0x6F29EAC0) in [(st, fn) for st, fn, _ in r210]
           and (0x6F29ECE0, 0x6F29EAC0) in [(st, fn) for st, fn, _ in r214]
           and e2 == 0x6F29ED7F and data[va2off(e2):va2off(e2) + 1] == b"\xcc"
           and s2 == ["TEAM", "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\Glue/CPlayerSlot.cpp",
                      "%s %u", "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\Glue/CPlayerSlot.cpp",
                      "REFEREE", "OBSERVER"])
    check("q1_teamcolor_slotloader", ok2,
          "CTeamColorMenu 槽行装载体 0x6f29eac0（extent [..0x6f29ed7f)）＝[+0x210]=1@0x6f29ecea＋[+0x214]=1@0x6f29ece0 双旗｜锚串 CPlayerSlot.cpp×2＋分节 TEAM/REFEREE/OBSERVER＝CPlayerSlot 域槽行装载语境")
    eA, sA = strs_bounded(0x6F296060)
    eB, sB = strs_bounded(0x6F298EC0)
    ok3 = (eA == 0x6F2960C1 and eB == 0x6F298F4A and sA == ["TeamColorMenu"] and sB == ["TeamColorMenu"]
           and 0x6F29EAC0 in e8_callees(0x6F296060) and 0x6F29EAC0 in e8_callees(0x6F298EC0)
           and raw_e8_sites(0x6F296060) == [0x6F296B22] and raw_e8_sites(0x6F298EC0) == [0x6F296B19])
    check("q1_teamcolor_reload_pair", ok3,
          "重载宿主对 0x6f296060/0x6f298ec0（extent 界内·各 push 'TeamColorMenu' 帧名）→ 0x6f29eac0；唯一 E8 caller 站＝小转发对 0x6f296b22/0x6f296b19（字节窗 e8+5d+c20400 各自 ret 4）；转发对自身的上游触发面＝沿留")
    ok4 = (extent_end(0x6F297690) == 0x6F2978A1
           and data[va2off(0x6F2978A1):va2off(0x6F2978A1) + 1] == b"\xcc"
           and all(e8_callees(0x6F297690, st - 0x6F297690 + 0x10)[-1:] == [tgt] or tgt in e8_callees(0x6F297690, 0x6F2978A1 - 0x6F297690)
                   for st, tgt in SLOT21_ARMS))
    arms_seen = [(st, e8_callees(0x6F297690, 0x6F2978A1 - 0x6F297690).count(tgt)) for st, tgt in SLOT21_ARMS]
    b7210 = all(sum(1 for st, fn, _ in r210 if fn == f) == 1 for f in B7XX)
    check("q1_slot21_arms", ok4 and b7210,
          "基类 slot21 0x6f297690（extent [..0x6f2978a1)·CC 收口）＝键码分派臂六站各调置旗族 b7xx（" +
          " ".join(f"0x{st:x}→0x{tgt:x}" for st, tgt in SLOT21_ARMS) + "）；置旗族六体各恰 1 站 [+0x210]=1＝行重绑脏旗")
    body21 = disasm(0x6F297930, 0x14)
    ok5 = (len(body21) >= 3 and body21[0].mnemonic == "call" and body21[0].op_str == "0x6f292270"
           and body21[1].op_str == "eax, 1" and body21[2].mnemonic.startswith("ret"))
    check("q1_teamcolor_slot21", ok5,
          "CTeamColorMenu slot21 覆写 0x6f297930＝call 0x6f292270（slot52 隐伴生清扫体·MENU-EV24 R210 join）＋mov eax,1＋ret 4＝清扫+确认 thunk")
    # --- CBattleNetProfileListBox ---
    e = extent_end(0x6F28F070)
    ok6 = (e == 0x6F28F16D and data[va2off(e):va2off(e) + 1] == b"\xcc"
           and (0x6F28F155, 0x6F28F070) in [(st, fn) for st, fn, _ in r210]
           and (0x6F28F15F, 0x6F28F070) in [(st, fn) for st, fn, _ in r214]
           and BASE_CTOR in e8_callees(0x6F288190, 0x3000))
    check("q1_profile_slot55_ctor", ok6,
          "CBattleNetProfileListBox slot55 覆写 0x6f28f070（extent [..0x6f28f16d)）＝[+0x210]=1@0x6f28f155＋[+0x214]=1@0x6f28f15f 双旗｜ctor 0x6f288190 E8 调基类 ctor（清零沿承）")
    anc = 0x6F97B3C0
    anc_sites = [s for s in text_imm_sites(anc)]
    e_anchor = extent_end(0x6F28B490)
    nb_movs = {x.address: x.op_str for x in disasm(0x6F28B562, 0x190)
               if x.mnemonic == "mov" and x.address in (0x6F28B5D1, 0x6F28B5D8, 0x6F28B5DF)}
    push_bliz = disasm(0x6F28B690, 5)
    push_cust = disasm(0x6F28B6EE, 5)
    tail_shape = [(x.address, x.mnemonic, x.op_str) for x in disasm(0x6F28B545, 0x20)]
    ok7 = (rstr(anc) == "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\Glue/CBattleNetProfileListBox.cpp"
           and 0x6F28B49D in anc_sites and e_anchor == 0x6F28B562
           and data[va2off(e_anchor):va2off(e_anchor) + 1] == b"\xcc"
           and nb_movs.get(0x6F28B5D1) == "edx, 0x6f965f60" and nb_movs.get(0x6F28B5D8) == "edx, 0x6f951c24"
           and nb_movs.get(0x6F28B5DF) == "edx, 0x6f978810"
           and [rstr(v) for v in (0x6F965F60, 0x6F951C24, 0x6F978810)] == [".w3z", ".w3g", ".w3n"]
           and len(push_bliz) == 1 and push_bliz[0].op_str == "0x6f978818" and rstr(0x6F978818) == "Blizzard"
           and len(push_cust) == 1 and push_cust[0].op_str == "0x6f9670d4" and rstr(0x6F9670D4) == "CustomSaves"
           and (0x6F28B552, 0x6F28B490) in [(st, fn) for st, fn, _ in r210]
           and any(a == 0x6F28B545 and m == "mov" and o == "eax, dword ptr [edi]" for a, m, o in tail_shape)
           and any(a == 0x6F28B54C and m == "call" and o == "dword ptr [eax + 0x15c]" for a, m, o in tail_shape)
           and any(a == 0x6F28B552 and m == "mov" and o == "dword ptr [edi + 0x210], 1" for a, m, o in tail_shape)
           and any(m.startswith("ret") and o == "4" for a, m, o in tail_shape if a >= 0x6F28B552))
    check("q1_profile_anchor_host", ok7,
          "锚宿主 0x6f28b490（extent [..0x6f28b562)·CC 收口）＝CBattleNetProfileListBox.cpp 锚 imm 站 0x6f28b49d（push 锚＋push 0x185/0x90→call 0x6f120628）"
          "＋尾段 slot87 虚调 [eax+0x15c]@0x6f28b54c 后 [+0x210]=1@0x6f28b552 置行重绑脏旗·ret 4（装载→置旗·bodies 名册 fn=0x6f28b490 在案）；"
          "邻域窗 0x6f28b562..（体界未定＝站级钉照录）＝'.w3z'/'.w3g'/'.w3n' mov edx 站 0x6f28b5d1/d8/df（rdata 0x6f965f60/0x6f951c24/0x6f978810）"
          "＋push 'Blizzard'@0x6f28b690（0x6f978818）／push 'CustomSaves'@0x6f28b6ee（0x6f9670d4）＝存档/自定义图列表装载语境")
    # --- dirty stub pair + slot94 ---
    st1 = disasm(0x6F28EB60, 0x20)
    st2 = disasm(0x6F28EB80, 0x20)
    ok8 = ([(x.mnemonic, x.op_str) for x in st1[:6]] ==
           [("push", "ebp"), ("mov", "ebp, esp"), ("mov", "eax, dword ptr [ebp + 8]"),
            ("mov", "dword ptr [ecx + 0x24c], eax"), ("mov", "dword ptr [ecx + 0x210], 1"), ("pop", "ebp")]
           and st1[6].op_str == "4"
           and [(x.mnemonic, x.op_str) for x in st2[:6]] ==
           [("push", "ebp"), ("mov", "ebp, esp"), ("mov", "eax, dword ptr [ebp + 8]"),
            ("mov", "dword ptr [ecx + 0x244], eax"), ("mov", "dword ptr [ecx + 0x210], 1"), ("pop", "ebp")]
           and st2[6].op_str == "4"
           and all(rd(vt + 0x178) == fn for vt, (cls, fn) in SLOT94.items())
           and raw_e8_sites(0x6F28EB60) == [0x6F29ABBF] and raw_e8_sites(0x6F28EB80) == [0x6F29AB0F])
    check("q1_dirty_stub_pair_slot94", ok8,
          "[+0x210] 单写桩对＝0x6f28eb60（参→[+0x24c]＋[+0x210]=1·ret 4）／0x6f28eb80（参→[+0x244]＋[+0x210]=1）；调用者＝CMapPreferenceBox slot94（vt 0x6f978a3c+0x178=0x6f29abb0·站 0x6f29abbf）／CCheckListBox slot94（vt 0x6f977d44+0x178=0x6f29ab00·站 0x6f29ab0f）")
    # --- shared count+flags primitive ---
    ok9 = ((0x6F0A93A6, 0x6F0A9390) in [(st, fn) for st, fn, _ in r210]
           and (0x6F0A93AF, 0x6F0A9390) in [(st, fn) for st, fn, _ in r214]
           and len(raw_e8_sites(0x6F0A9390)) == 32)
    check("q1_shared_count_flags_primitive", ok9,
          "共享计数+双旗写原语 0x6f0a9390（引擎带）＝[+0x210],eax@0x6f0a93a6＋[+0x214],eax@0x6f0a93af 双站成对；全 .text E8 站＝32（含 set 族 0x6f292x/0x6f293x 带站）＝批量装载族共尾")
    emit("    六类语境小结＝四 HUD 类零自有写站（全沿承）／CTeamColorMenu＝slot55 双旗＋槽行装载体双旗＋slot21 清扫 thunk／"
         "CBattleNetProfileListBox＝slot55 双旗＋锚宿主零旗；共享机械＝基 ctor 清零＋slot21 分派臂置旗族 b7xx＋slot94 单写桩对＋计数双旗原语 0x6f0a9390。")
    emit("")

    emit("## Q2 World 域 27 站逐站业务名（R401 沿留②·e0313 沿留5 口径）")
    hits11 = census_vcall_disp32(0x11C)
    station_map = {st: host for st, host, _, _ in WORLD27}
    world_sts = [s for s in hits11 if s >= 0x6F300000]
    check("q2_world_band_27", len(hits11) == 31 and len(world_sts) == 27
          and all(s in station_map for s in world_sts),
          f"call [reg+0x11C] 全 .text＝{len(hits11)} 站（R401 复验）·World 带＝{len(world_sts)} 站全在业务名表")
    for fn, ref, vt, slot, nm in VT_TRIPLES:
        got = vt_join(fn, 220)
        hit = [g for g in got if g[0] == ref and g[3] == nm]
        if vt is not None:
            ok11 = hit and hit[0][1] == vt and hit[0][2] == slot
            check(f"q2_vt_0x{fn:x}_0x{ref:x}", bool(ok11),
                  f"{nm}｜ref 0x{ref:x}＝vt 0x{vt:x} slot {slot}（COL 回溯≤220）")
        else:
            ok12 = bool(hit)
            check(f"q2_vt_0x{fn:x}_0x{ref:x}", ok12, f"{nm}｜ref 0x{ref:x} COL 回溯命中（槽距超界照录）")
    art = aligned_rdata_refs(0x6F6B0170)
    check("q2_artillery_slot51_refs", sorted(art) == sorted(ART51_REFS),
          f"0x6f6b0170＝炮兵族九表 slot51 共享体（refs {len(art)}＝CArtillery/CMissileSummonFactory/ClusterRockets/FragShards/BallsOfFire/FrostBreath/CBuffArtillery/PlagueToss/ArtilleryLine）")
    holy_ok = any(rtti_name(A - 0x424) == ".?AVCAbilityHolyBolt@@" for A in aligned_rdata_refs(0x6F5B9FC0))
    check("q2_holybolt_vt424", holy_ok, "0x6f5b9fc0＝CAbilityHolyBolt vt+0x424（e0310 AHhb 行 join·slot 265）")
    unit_ok = rd(0x6FA4A704 + 0x120) == 0x6F67DC40
    check("q2_cunit_vt_slot72", unit_ok, "CUnit vt 0x6fa4a704+0x120 直读＝0x6f67dc40（E-0240 承伤管线·e0313 方法验证锚同钉）")
    str_ok = True
    for fn, s in STRINGS_PINS:
        found = False
        o0 = va2off(fn)
        for x in md.disasm(data[o0:o0 + 0x3000], fn):
            for m in re.finditer(r"0x([0-9a-f]{8})", x.op_str):
                v = int(m.group(1), 16)
                full = rstr(v, 200)
                if full and s in full:
                    found = True
                    break
            if found:
                break
        if not found:
            str_ok = False
            emit(f"    !! 0x{fn:x} missing string {s!r}")
    check("q2_string_pins", str_ok, f"锚串/业务串 imm 站 {len(STRINGS_PINS)} 钉全中（窗内 imm 事实·容器界按 extent 另claim的仅 Q1 面）")
    emit("    域归属小结＝World 域 27 站全为 buff/ability/missile/damage 族＋CSaveGame＋misc 读形的同槽（+0x11C）异类面——"
         "与 R401『World 域 27 站宿主照录』逐站对合；对局线域所有权照录（消费归 battle 线窗）。")
    for st, host, name, join in WORLD27:
        emit(f"      0x{st:x} -> 0x{host:x}  {name}｜{join}")
    emit("")

    emit("## Q3 e0313 根派发站照录（R401 沿留③·对局线域照录不深取）")
    b1 = data[va2off(0x6F09BF29):va2off(0x6F09BF29) + 3]
    b2 = data[va2off(0x6F09BF22):va2off(0x6F09BF22) + 7]
    check("q3_root_station_bytes", b1 == b"\xff\x50\x24" and b2 == b"\x8b\x01\x68\xcc\x9d\xbb\x6f",
          "根派发站 0x6f09bf29 字节 ff 50 24（call [eax+0x24]＝根 slot9 walk）＋0x6f09bf22 字节 8b 01 68 cc 9d bb 6f（mov eax,[ecx]＋push 0x6fbb9dcc）＝e0313g §11/e0313i §5 复钉")
    emit("    照录归属＝泵链上游根派发站＝0x6f09bf29∈FUN_6f09be30 尾窗（层回调·world_entry 帧走查驱动 e0170 ⑤）——"
         "站主＝FUN_6f09be30，根实例＝become-root 全局 [0x6fbb9d88]；EV6 §D.1『根派发站未逐』已由 e0313 增补 FHDRV-EV5 §F/§G.4 闭。"
         "对局线域（e0313）所有权照录，本窗不重开（登记归属＝零深取）。")
    emit("")

    emit("## Q4 CEvent 三宿主业务名（R401 沿留④）")
    mp = rd(0x6F978A3C + 0xDC)
    anc_site = text_imm_sites(0x6F978C50)
    cal_bounded = [x.op_str for x in disasm(0x6F290130, 0xCB) if x.mnemonic == "call"]
    ok13 = (mp == 0x6F290130 and anc_site == [0x6F290136]
            and raw_e8_sites(0x6F290130) == []
            and cal_bounded == ["0x6f09ef40", "0x6f0bf320", "dword ptr [eax + 0x108]", "dword ptr [eax + 0x108]",
                                "0x6f0ab3b0", "dword ptr [eax + 0xd0]", "0x6f0ab340", "0x6f0bf290"])
    check("q4_mappref_slot55", ok13,
          "FUN_6f290130＝CMapPreferenceBox slot55 FDF 绑定体（vt 0x6f978a3c+0xdc 直读同值｜'MapPreferenceScrollBar' imm 站 0x6f290136｜零 E8 caller＝纯虚槽面｜call 0x6f090b00 按名取串原语 join）")
    b = disasm(0x6F296E50, 0x60)
    ok14 = (b[0].mnemonic == "push" and any(x.op_str == "0x6f29b950" for x in b)
            and any(x.address == 0x6F296E62 and x.op_str == "esi, dword ptr [ebx + 0x1f8]" for x in b)
            and any(x.address == 0x6F296E6C and x.op_str == "ecx, dword ptr [ebx + 0x1fc]" for x in b)
            and any(x.address == 0x6F296E5D and x.op_str == "edi, dword ptr [eax + 0xc]" for x in b))
    check("q4_absent_fire_host", ok14,
          "FUN_6f296e50＝CEvent 缺席门发射体：[this+0x1f8]=条数／[this+0x1fc]=表基／arg+0xc=id 查重（4B 步）；缺席→call FUN_6f29b950（站 0x6f296e81·CEvent 发射型装载 R401 已钉）返 1／在表→返 0；唯一 E8 caller 站 0x6f296233（0x6f2962 带·容器界未定＝照录）")
    b2 = disasm(0x6F29B900, 0x50)
    ok15 = (any(x.op_str == "0x6f29b950" for x in b2)
            and any(x.address == 0x6F29B909 and x.op_str == "edi, dword ptr [eax + 0x204]" for x in b2)
            and any(x.address == 0x6F29B913 and x.op_str == "edx, dword ptr [eax + 0x208]" for x in b2)
            and any(x.address == 0x6F29B925 and x.op_str == "edx, 0x20" for x in b2)
            and raw_e8_sites(0x6F29B900) == [0x6F2D5B72])
    check("q4_hit_fire_host", ok15,
          "FUN_6f29b900＝CEvent 命中发射体（极性与 0x6f296e50 相反）：[this+0x204]=条数／[this+0x208]+8=表基／0x20 步 stride 查重（arg=ecx 参）；命中→0x6f29b934→call FUN_6f29b950（站 0x6f29b937）／缺席→xor eax,eax 返 0；唯一 E8 caller 站 0x6f2d5b72∈0x6f2d5a8c（BattleNet 带·CC 界内核）")
    emit("    R401 caller 三站归位＝{0x6f296e81/0x6f296e9d∈0x6f296e50 体段（发射站对·0x6f296e90 起点为体内续段非独立函数候选＝照录）, 0x6f29b937∈0x6f29b900}；"
         "两发射体＝R400/R401『CEvent 发射型装载 FUN_6f29b950』的成员表查重门宿主（缺席门/命中门极性对）。")
    emit("")

    n_pass = sum(1 for _, ok in CHECKS if ok)
    emit(f"总计 {len(CHECKS)} 检查，FAIL={len(CHECKS) - n_pass}")
    return len(CHECKS) - n_pass


def main():
    fails = run()
    text = "\n".join(EMIT_LINES) + "\n"
    if "--write" in sys.argv:
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(f"[write] {SUMMARY_REL} ({len(text.encode('utf-8'))} bytes)")
    elif "--check" in sys.argv:
        want = open(SUMMARY_REL, "rb").read().decode("utf-8")
        print("[check]", "IDENTICAL" if want == text else "MISMATCH")
        if want != text:
            fails = fails or 1
    else:
        print(text)
    if "--write" in sys.argv and fails:
        os.remove(SUMMARY_REL)
        print("[write] FAIL>0 -> summary removed")
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
