# -*- coding: utf-8 -*-
"""MENUSLOT218-EV 探针：slot-71 行记录 [+0x218] 写站谱（谁置位）＋置位语义定谳（menu 台账 R431 沿留④）。

用法：
  python -I evidence/parsers/probe_menuslot218_ev_writesites.py          # 打印并自检
  python -I evidence/parsers/probe_menuslot218_ev_writesites.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_menuslot218_ev_writesites.py --check  # 校验盘面摘要字节一致

面（任务书 MENUSLOT218-EV；menu 台账 R431 沿留④；e0169 增补节承载）：
  Q1 构造期清零：CListBoxWar3 ctor FUN_6f288a90 三旗连清带（+0x210@0x6f288b05／+0x214@0x6f288b0f/
     +0x218@0x6f288b19）字节钉；CMapList ctor FUN_6f288bc0 站 0x6f288bf0 call 基 ctor＝初始化沿承。
  Q2 slot-71 FUN_6f28e690 双读站＋尾清站字节钉：宽度参重算门 0x6f28e887（eax=0 源 0x6f28e873；
     bVar3 本pass可见性切换旗 test ebx/ebx）＋逐行 SetWidth 门 0x6f28e93d（local_8=[ebp-4]）＋
     尾清 0x6f28e9cd（每轮布流结束消费即清）。
  Q3 slot94 全清 FUN_6f29ab20：+0x210=1@0x6f29ab95／+0x218=1@0x6f29ab9f 成对（E-0122 字段面
     本窗补站级字节钉）；14 表直装全谱＋CCheckListBox/CMapPreferenceBox 两 wrapper 覆写
     （0x6f29ab00/0x6f29abb0 = [+0x240]=0＋单写桩＋jmp 基体＝16/16 覆盖闭合）。
  Q4 slot76 虚 setter FUN_6f28ec50（E-0163 单字段面）：体级 16B 转录；E8/E9 直调=0；
     全映像（.text/.rdata/.data）dword 引用恰 16＝全为 .rdata vt+0x130 安装（16 表 RTTI 全表）；
     call/jmp [reg+0x130] 全 .text＝118 站、glue 带零站＝纯虚槽 API 面静态零调用。
  Q5 全 .text disp32 0x218 写站普查（bodies --fieldscan 权威口径）＝68 站；
     glue 带 0x6f287-0x6f300 段恰 6 函数 6 站（本面 4 站＋异类 2 站）。
  Q6 glue 带读+写普查（--fieldscan-any）＝60 站；列表族 R/W 全表＋异类归函照录。
  Q7 异类归因钉：COptionsMenu+0x218='SubgroupCheckBox' 帧柄（slot55 绑定＋E-0272 装载读＋
     E-0337 OK 写回读→偏好 id0x3b）；CBattleNetProfileListBoxItem+0x218='LadderLevelMinusOneMarker'
     帧柄（e0118 +dc join）；CTextFrame+0x218=字符间距（E-0224 勘误域）；CEditBox+0x218=选区端
     （E-0108）。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach、零视觉判读；只读盘面 Game.dll。
"""
import hashlib
import os
import re
import struct
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    va2off as _va2off_secs,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "menuslot218-ev-writesites.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
BODIES = os.path.join("evidence", "parsers", "probe_e0250e_bodies.py")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


data, base, secs = load_pe(GAME)


def va2off(va):
    return _va2off_secs(secs, va)


def rd(va, n):
    o = va2off(va)
    return data[o:o + n]


def hexb(va, n):
    return rd(va, n).hex()


def rd32(va):
    o = va2off(va)
    return struct.unpack_from("<I", data, o)[0]


def rtti_name(vft):
    if va2off(vft - 4) is None:
        return None
    prev = rd32(vft - 4)
    if va2off(prev) is None:
        return None
    sig, _off, _cd, ptd, _pcd = struct.unpack_from("<5I", data, va2off(prev))
    if sig != 0 or va2off(ptd + 8) is None:
        return None
    o = va2off(ptd + 8)
    name = data[o:o + 300].split(b"\0", 1)[0].decode("ascii", "replace")
    return name if name.startswith(".?A") else None


tsec = [(sva, raw, min(v, r)) for name, sva, v, raw, r in secs if name == ".text"][0]
sva, raw, sz = tsec
c = data[raw:raw + sz]


def census_e8e9(target):
    hits = []
    for i in range(len(c) - 5):
        if c[i] in (0xE8, 0xE9):
            t = (sva + i + 5 + struct.unpack_from("<i", c, i + 1)[0]) & 0xFFFFFFFF
            if t == target:
                hits.append(sva + i)
    return hits


def census_vcall_disp32(disp):
    """call/jmp dword ptr [reg+disp32]（mod=10；rm∈{0,1,2,3,5,6,7}；rm=100 SIB 形不含）。"""
    calls, jmps = [], []
    mods = {0x80 | (reg << 3) | rm for reg in (2, 4) for rm in (0, 1, 2, 3, 5, 6, 7)}
    for i in range(len(c) - 6):
        b0, b1 = c[i], c[i + 1]
        if b0 == 0xFF and b1 in mods:
            if struct.unpack_from("<I", c, i + 2)[0] == disp:
                (calls if (b1 >> 3 & 7) == 2 else jmps).append(sva + i)
    return calls, jmps


def dword_refs(val):
    hits = []
    for name, sva2, v, raw2, r in secs:
        if name in (".text", ".rdata", ".data"):
            seg = data[raw2:raw2 + min(v, r)]
            for i in range(0, len(seg) - 3, 4):
                if struct.unpack_from("<I", seg, i)[0] == val:
                    hits.append((name, sva2 + i))
    return hits


def bodies_cli(*args):
    p = subprocess.run([sys.executable, "-I", BODIES, GAME, *args],
                       capture_output=True, encoding="utf-8", errors="replace")
    return p.stdout


def parse_fieldscan(text):
    rows = []
    for ln in text.splitlines():
        m = re.match(r"\s+fn=(0x[0-9a-f]+)\s+(0x[0-9a-f]+): (.+?)\s+\[([RW])\]", ln)
        if m:
            rows.append((int(m.group(1), 16), int(m.group(2), 16), m.group(3), m.group(4)))
    tot = re.search(r"站点 (\d+) 处", text)
    return rows, (int(tot.group(1)) if tot else -1)


# ---------------------------------------------------------------- fixed tables
# Q4: slot76 FUN_6f28ec50 的 16 表安装（install_va = vt+0x130；e0163「单字段 this+0x218」体 join）
INSTALLS_16 = [
    (0x6F9764C0, 0x6F976390, ".?AVCListBoxWar3@@"),
    (0x6F9767D0, 0x6F9766A0, ".?AVCBattleNetUserListBox@@"),
    (0x6F976AD4, 0x6F9769A4, ".?AVCBattleNetNewsBox@@"),
    (0x6F976DD8, 0x6F976CA8, ".?AVCBattleNetFriendsListBox@@"),
    (0x6F9770DC, 0x6F976FAC, ".?AVCBattleNetClanMateListBox@@"),
    (0x6F977E74, 0x6F977D44, ".?AVCCheckListBox@@"),
    (0x6F97872C, 0x6F9785FC, ".?AVCMapList@@"),
    (0x6F978B6C, 0x6F978A3C, ".?AVCMapPreferenceBox@@"),
    (0x6F979068, 0x6F978F38, ".?AVCCampaignListBox@@"),
    (0x6F9799CC, 0x6F97989C, ".?AVCTeamColorMenu@@"),
    (0x6F97B100, 0x6F97AFD0, ".?AVCBattleNetProfileListBox@@"),
    (0x6F97D674, 0x6F97D544, ".?AVCBattleNetChatActionMenu@@"),
    (0x6F992774, 0x6F992644, ".?AVCLeaderboardList@@"),
    (0x6F99332C, 0x6F9931FC, ".?AVCQuestList@@"),
    (0x6F993630, 0x6F993500, ".?AVCQuestItemList@@"),
    (0x6F9952B4, 0x6F995184, ".?AVCMultiboardList@@"),
]

# Q3: slot94 FUN_6f29ab20 直接安装 14 表（vt+0x178）；CCheckListBox/CMapPreferenceBox 走 wrapper 覆写
SLOT94_INSTALLS_14 = [(vt, vt + 0x178, nm) for _, vt, nm in INSTALLS_16
                      if nm not in (".?AVCCheckListBox@@", ".?AVCMapPreferenceBox@@")]

GLUE_LO, GLUE_HI = 0x6F287000, 0x6F300000
LIST_CORE_LO, LIST_CORE_HI = 0x6F288A90, 0x6F2A0000
LIST_FNS = (0x6F288A90, 0x6F28E690, 0x6F28EC50, 0x6F29AB20)

# Q6: 列表族 R/W 全表（fieldscan-any glue 带）
LIST_RW = [
    (0x6F288A90, 0x6F288B19, "mov    dword ptr [esi + 0x218], 0", "W"),
    (0x6F28E690, 0x6F28E887, "cmp    dword ptr [esi + 0x218], eax", "R"),
    (0x6F28E690, 0x6F28E93D, "cmp    dword ptr [esi + 0x218], 0", "R"),
    (0x6F28E690, 0x6F28E9CD, "mov    dword ptr [esi + 0x218], 0", "W"),
    (0x6F28EC50, 0x6F28EC56, "mov    dword ptr [ecx + 0x218], eax", "W"),
    (0x6F29AB20, 0x6F29AB9F, "mov    dword ptr [esi + 0x218], 1", "W"),
]


def run():
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    check("P0 game_dll_sha256", sha == GAME_DLL_SHA256, sha[:16])
    emit("")

    # ---------------- Q1 构造期清零 ----------------
    emit("## Q1 构造期清零（CListBoxWar3 ctor FUN_6f288a90 三旗连清带）")
    for va, want, tag in [
        (0x6F288B05, "c7861002000000000000", "[+0x210]=0"),
        (0x6F288B0F, "c7861402000000000000", "[+0x214]=0"),
        (0x6F288B19, "c7861802000000000000", "[+0x218]=0"),
    ]:
        check(f"q1_ctor_{tag.strip('[]=')}", hexb(va, 10) == want,
              f"0x{va:x} = {tag}（{hexb(va, 10)}）")
    check("q1_cmaplist_ctor_chain", hexb(0x6F288BF0, 5) == "e89bfeffff",
          f"CMapList ctor 0x6f288bc0 站 0x6f288bf0 call 0x6f288a90（{hexb(0x6F288BF0, 5)}）＝初始化沿承")
    emit("")

    # ---------------- Q2 slot-71 双读站＋尾清站 ----------------
    emit("## Q2 slot-71 FUN_6f28e690 门站＋尾清站（字节钉）")
    for va, n, want, tag in [
        (0x6F28E873, 2, "33c0", "xor eax,eax（cmp 参 0 源）"),
        (0x6F28E883, 2, "85db", "test ebx,ebx（bVar3＝本 pass 可见性切换旗）"),
        (0x6F28E885, 2, "7508", "jne 0x6f28e88f"),
        (0x6F28E887, 6, "398618020000", "cmp [esi+0x218],eax（宽度参重算门·读站一）"),
        (0x6F28E88D, 2, "7459", "je 0x6f28e8e8（旗 0∧无切换→跳过重算）"),
        (0x6F28E937, 4, "837dfc00", "cmp [ebp-4],0（local_8 门）"),
        (0x6F28E93B, 2, "7509", "jne 0x6f28e946"),
        (0x6F28E93D, 7, "83be1802000000", "cmp [esi+0x218],0（逐行 SetWidth 门·读站二）"),
        (0x6F28E944, 2, "7427", "je 0x6f28e96d（旗 0∧local_8=0→跳过 SetWidth）"),
        (0x6F28E968, 5, "e8f3efe2ff", "call FUN_6f0bd960 SetWidth"),
        (0x6F28E9CD, 10, "c7861802000000000000", "[+0x218]=0（尾清·消费即清）"),
        (0x6F28E9DC, 1, "c3", "ret"),
    ]:
        check(f"q2_{tag.split('（')[0]}_{hex(va)}", hexb(va, n) == want,
              f"0x{va:x} = {tag}")
    emit("")

    # ---------------- Q3 slot94 全清 ----------------
    emit("## Q3 slot94 全清 FUN_6f29ab20（+0x210/+0x218 成对置 1·16/16 表覆盖）")
    check("q3_slot94_pair_210", hexb(0x6F29AB95, 10) == "c7861002000001000000",
          f"0x6f29ab95 [+0x210]=1（{hexb(0x6F29AB95, 10)}）")
    check("q3_slot94_pair_218", hexb(0x6F29AB9F, 10) == "c7861802000001000000",
          f"0x6f29ab9f [+0x218]=1（{hexb(0x6F29AB9F, 10)}·E-0122 字段面站级补钉）")
    check("q3_slot94_ret", hexb(0x6F29ABA9, 2) == "5ec3", "0x6f29aba9 pop esi; ret")
    got94 = []
    for name, refva in dword_refs(0x6F29AB20):
        if name == ".rdata":
            got94.append((refva - 0x178, refva))
    want94 = sorted((vt, ref) for vt, ref, _ in SLOT94_INSTALLS_14)
    ok94 = len(got94) == 14 and sorted(got94) == want94
    check("q3_slot94_installs_14", ok94,
          f"FUN_6f29ab20 .rdata 安装＝{len(got94)} 表（vt+0x178；余两表走 wrapper）")
    for va, want_head in [
        (0x6F29AB00, "568bf16a01c7864002000000000000"),
        (0x6F29ABB0, "568bf16a01c7864002000000000000"),
    ]:
        check(f"q3_wrapper_{hex(va)}", hexb(va, 15) == want_head,
              f"{hex(va)} 头 15B＝push esi; mov esi,ecx; push 1; [esi+0x240]=0")
    check("q3_wrapper_cc_jmp", hexb(0x6F29AB17, 5) == "e904000000",
          "CCheckListBox wrapper 尾 jmp 0x6f29ab20（基体）")
    check("q3_wrapper_cpb_jmp", hexb(0x6F29ABC7, 5) == "e954ffffff",
          "CMapPreferenceBox wrapper 尾 jmp 0x6f29ab20（基体）＝16/16 覆盖闭合")
    emit("")

    # ---------------- Q4 slot76 虚 setter ----------------
    emit("## Q4 slot76 虚 setter FUN_6f28ec50（纯虚槽 API 面·静态零调用）")
    check("q4_slot76_body", hexb(0x6F28EC50, 16) == "558bec8b45088981180200005dc20400",
          "体级 16B＝mov eax,[ebp+8]; mov [ecx+0x218],eax; pop ebp; ret 4")
    e8hits = census_e8e9(0x6F28EC50)
    check("q4_slot76_e8e9_zero", e8hits == [],
          f"E8/E9 直调＝{len(e8hits)} 站（通道 A·负结论）")
    refs = dword_refs(0x6F28EC50)
    rdata_refs = [(n, a) for n, a in refs if n == ".rdata"]
    ok_inst = len(refs) == 16 and len(rdata_refs) == 16
    got = sorted(a for _, a in rdata_refs)
    want = sorted(va for va, _, _ in INSTALLS_16)
    check("q4_slot76_refs16", ok_inst and got == want,
          f"全映像 dword 引用＝{len(refs)} 全 .rdata＝vt+0x130 安装（通道 B·负结论）")
    ids_ok = all(rtti_name(vt) == nm for _, vt, nm in INSTALLS_16)
    check("q4_slot76_rtti_16", ids_ok,
          "16 表 RTTI 全解码＝列表族 16 类（CListBoxWar3…CMultiboardList）同装同值缺省体")
    vcalls_c, vcalls_j = census_vcall_disp32(0x130)
    vtotal = len(vcalls_c) + len(vcalls_j)
    check("q4_vcall130_total", vtotal == 118,
          f"call/jmp [reg+0x130] 全 .text＝{vtotal} 站")
    btxt = bodies_cli("--vcall", "0x130")
    bsites = sorted(int(m.group(1), 16) for m in re.finditer(r"(0x[0-9a-f]+): (?:call|jmp)\s+dword ptr \[", btxt))
    btot = re.search(r"站点 (\d+) 处", btxt)
    mine = sorted(vcalls_c + vcalls_j)
    check("q4_vcall130_bodies_cross", bsites == mine and btot and int(btot.group(1)) == 118,
          f"bodies --vcall 0x130＝{btot.group(1) if btot else '?'} 站逐站同集互证＝{len(bsites)}")
    glue_band = [s for s in mine if GLUE_LO <= s < GLUE_HI]
    check("q4_vcall130_glue_zero", glue_band == [],
          f"glue 带 [0x{GLUE_LO:x},0x{GLUE_HI:x}) 站数＝{len(glue_band)}（通道 C·负结论）＝纯虚槽面静态零调用")
    emit("")

    # ---------------- Q5 全 .text 写站普查 ----------------
    emit("## Q5 全 .text disp32 0x218 写站普查（bodies --fieldscan 权威口径）")
    rows, tot = parse_fieldscan(bodies_cli("--fieldscan", "0x6f001000", "0x6fa00000", "0x218"))
    check("q5_fieldscan_total", tot == 68 and len(rows) == 68,
          f"[+0x218] 写站全 .text＝{tot} 站")
    core_rows = [r for r in rows if LIST_CORE_LO <= r[0] < LIST_CORE_HI]
    ok_core = len(core_rows) == 6 and sorted(set(r[0] for r in core_rows)) == sorted(list(LIST_FNS) + [0x6F28F170, 0x6F2902C0])
    check("q5_listcore_six", ok_core,
          "列表族核带 [0x6f288a90,0x6f2a0000) 恰 6 函数 6 站＝列表族 4 站＋异类 2 站（0x6f28f170/0x6f2902c0）")
    for fn, st, txt, rw in core_rows:
        emit(f"    fn=0x{fn:x}  0x{st:x}: {txt}  [{rw}]")
    band_defs = [
        ("引擎带 0x6f001-0x6f200", 0x6F001000, 0x6F200000),
        ("网络命令带 0x6f20-0x6f287", 0x6F200000, 0x6F287000),
        ("glue 带 0x6f287-0x6f300", 0x6F287000, 0x6F300000),
        ("World/JASS/网络带 0x6f30-0x6fa0", 0x6F300000, 0x6FA00000),
    ]
    band_counts = {nm: sum(1 for r in rows if lo <= r[0] < hi) for nm, lo, hi in band_defs}
    check("q5_band_split", tuple(band_counts.values()) == (11, 12, 18, 27),
          "域段分布＝" + "／".join(f"{nm} {n}" for nm, n in band_counts.items()) + "（glue 带 18＝列表族核 6＋装配/SS/script/装载存档异类 12 照录）")
    emit("    glue 带 12 照录站＝fn 0x6f2a5f30/0x6f2a62e0/0x6f2a70c0/0x6f2a8440（装配·SS 域）/"
         "0x6f2b8da0/0x6f2b92c0/0x6f2b9d60/0x6f2baa70/0x6f2bcd60（script·jass 域）/"
         "0x6f2d7060（装载域）/0x6f2f1980/0x6f2f2060（存档域·E-0082 +0x218←+0x20c 回拷对域）")
    emit("")

    # ---------------- Q6 glue 带读+写普查 ----------------
    emit("## Q6 列表族核带读+写普查（--fieldscan-any）")
    rows6, tot6 = parse_fieldscan(bodies_cli("--fieldscan-any", hex(LIST_CORE_LO), hex(LIST_CORE_HI), "0x218"))
    check("q6_any_total", tot6 == 13 and len(rows6) == 13,
          f"列表族核带 [0x{LIST_CORE_LO:x},0x{LIST_CORE_HI:x}) R/W 站＝{tot6}（列表族 6＋异类 7）")
    for fn, st, txt, rw in LIST_RW:
        hit = [r for r in rows6 if r[1] == st and r[3] == rw]
        check(f"q6_list_{hex(st)}_{rw}", len(hit) == 1, f"0x{st:x} [{rw}] {txt.strip()}")
    excl = [(r[1], r[0], r[3]) for r in rows6
            if r[0] in (0x6F28F170, 0x6F2902C0, 0x6F295030, 0x6F29B260)]
    check("q6_exclude_class_stations", len(excl) == 7,
          f"异类站照录＝{len(excl)}（0x6f28f237/f2d1 ladder 面柄；0x6f29039e/044b/04d7 "
          f"SubgroupCheckBox 柄；0x6f2951b1 E-0272 装载读；0x6f29b2f4 E-0337 OK 写回读）")
    for st, fn, rw in excl:
        emit(f"    0x{st:x}  fn=0x{fn:x}  [{rw}]")
    emit("")

    # ---------------- Q7 异类归因钉 ----------------
    emit("## Q7 异类归因钉")
    s1 = rd(0x6F979534, 20).split(b"\0", 1)[0]
    check("q7_subgroup_checkbox", s1 == b"SubgroupCheckBox",
          f"0x6f979534＝'{s1.decode('ascii', 'replace')}'（COptionsMenu slot55 绑定 +0x218 柄·异类）")
    s2 = rd(0x6F97B1E4, 32).split(b"\0", 1)[0]
    check("q7_ladder_marker", s2 == b"LadderLevelMinusOneMarker",
          f"0x6f97b1e4＝'{s2.decode('ascii', 'replace')}'（CBattleNetProfileListBoxItem slot55 绑定 +0x218 柄·e0118 +dc join·异类）")
    check("q7_ctextframe_spacing", hexb(0x6F0A9F8E, 8) == "f30f118118020000",
          "0x6f0a9f8e movss [ecx+0x218],xmm0＝CTextFrame 字符间距 setter（E-0224 勘误域·异类）")
    check("q7_ctextframe_ctor", hexb(0x6F0A90FB, 10) == "c7861802000000000000",
          "0x6f0a90fb＝CTextFrame ctor +0x218=0（E-0224 构造 0·异类）")
    check("q7_ceditbox_sel", hexb(0x6F0AE343, 10) == "c7861802000000000000",
          "0x6f0ae343＝CEditBox ctor +0x218=0 选区端清零（E-0108 ctor 清零站 join·异类）")
    emit("")

    # ---------------- 语义定谳 ----------------
    emit("## 语义定谳（登记文本；探针只锁字节与谱）")
    emit("    [+0x218]＝列表族「行宽需重施加」粘滞旗（dword）：置位＝slot94 全清尾段"
         "（与 [+0x210]=1 成对·16/16 表同源含两 wrapper 尾跳）；slot76 虚 setter 为引擎开放 API 面"
         "（16 表同装缺省体）但全图静态零调用；清零＝每轮 slot-71 布流尾段（0x6f28e9cd 消费即清）；"
         "读＝slot-71 双门（0x6f28e887 宽度参重算门／0x6f28e93d 逐行 SetWidth 门）与"
         "「本 pass 滚动条可见性切换」OR 合流。构造期三旗连清（+0x210/+0x214/+0x218）="
         "CListBoxWar3 ctor，CMapList 经基 ctor 沿承。")
    emit("")
    emit(f"## 自检：{sum(1 for _, ok in CHECKS if ok)}/{len(CHECKS)} PASS")
    return len(CHECKS) - sum(1 for _, ok in CHECKS if ok)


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
