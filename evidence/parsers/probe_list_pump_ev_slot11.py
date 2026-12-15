# -*- coding: utf-8 -*-
"""LIST-PUMP-EV 探针：slot-11 泵侧调用链＋set 族七函数身份＋[+0x214] 写站谱＋slot-71 31 站照录（R400 沿留①②③④）。

用法：
  python -I evidence/parsers/probe_list_pump_ev_slot11.py          # 打印并自检
  python -I evidence/parsers/probe_list_pump_ev_slot11.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_list_pump_ev_slot11.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/list-pump-ev-20261215.md；menu 台账 R400 沿留①②③④）：
  Q1 slot11 泵侧调用链：E8/E9 直调共享体 FUN_6f297f70＝9 站（八壳尾调＋CMapList 覆写）；
     八壳类身份 COL→TD RTTI 解码；FUN_6f297f70 七类直装＋FUN_6f297fd0 零直调；
     call [reg+0x2C] disp32＝0／disp8 call＝26 站（e0313 §6 桥权威表 join）／jmp＝2 站
     （GS slot3 case5 尾跳 e0109 join＋FUN_6f851f20 成员 adjustor thunk）；
     CListBoxWar3/CMapList vt slot9＝FUN_6f099210（e0313 157 类走查体 join·泵链闭合）；
     走查体站 0x6f099446 ff 52 2c 复钉（e0313 §A）＝上游根派发站沿 e0313 §D1 沿留照录。
  Q2 set 族七函数身份：源路径锚＋RTTI＋在库 join——0x6f2902c0=COptionsMenu slot55（e0167）、
     0x6f292420=CBattleNetClanMateListBox init（e0152）、0x6f292970=CBattleNetFriendsListBox、
     0x6f293200=CBattleNetUserListBoxItem、0x6f293c70=CCheckListBoxItem、
     0x6f29b950=CEvent 发射型装载（3 caller）、0x6f29ff70=CBattleNetIconSelectBoxItem slot68；
     R400「set 族全归 LIST count」归类精化＝行项 init 三体（0x6f293200/0x6f293c70/0x6f29ff70）
     的 [+0x1f0] 站归 ROW 域（源路径锚/slot68 定谳）。
  Q3 [+0x214] 全部写站谱：probe_e0250e_bodies --fieldscan 全 .text 权威口径（subprocess 同仓
     零桥工具）＝94 站照录＋在库 join 五钉（ctor/slot55 尾/slot72/slot55 缺省体）。
  Q4 call [reg+0x11C] 31 站照录：菜单带 3 站 join（R400）＋CBattleNetChatActionMenu 行令牌体
     （e0277 join）＋World 域 27 站宿主照录（业务名逐站命名沿留）。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll。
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

SUMMARY_REL = os.path.join("evidence", "summaries", "list-pump-ev-slot11.txt")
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


# --- MSVC RTTI: vftable-4 -> COL{sig,offset,cd,PTD,PCD}; PTD+8 = ".?A...@@" name ---
def rtti_name(vft):
    if va2off(vft - 4) is None:
        return None
    prev = rd(vft - 4)
    if va2off(prev) is None:
        return None
    sig, _off, _cd, ptd, _pcd = struct.unpack_from("<5I", data, va2off(prev))
    if sig != 0 or va2off(ptd + 8) is None:
        return None
    o = va2off(ptd + 8)
    name = data[o:o + 300].split(b"\0", 1)[0].decode("ascii", "replace")
    return name if name.startswith(".?A") else None


def rstr(va, n=160):
    o = va2off(va)
    return data[o:o + n].split(b"\0", 1)[0].decode("ascii", "replace")


tsec = [(sva, raw, min(v, r)) for name, sva, v, raw, r in secs if name == ".text"][0]
sva, raw, sz = tsec
c = data[raw:raw + sz]

# E8 call-target anchor set over .text (heuristic function-entry oracle; bridge-resolve remains authority)
TARGETS = set()
for i in range(len(c) - 5):
    if c[i] == 0xE8:
        TARGETS.add((sva + i + 5 + struct.unpack_from("<i", c, i + 1)[0]) & 0xFFFFFFFF)


def find_entry(va):
    o = va2off(va)
    for _ in range(0x6000):
        if va in TARGETS:
            return va
        if data[o - 1] in (0xCC, 0xC3):
            return va
        va -= 1
        o -= 1
    return None


def census_e8e9(target):
    hits = []
    for i in range(len(c) - 5):
        if c[i] in (0xE8, 0xE9):
            t = (sva + i + 5 + struct.unpack_from("<i", c, i + 1)[0]) & 0xFFFFFFFF
            if t == target:
                hits.append(sva + i)
    return hits


def census_vcall_disp32(disp):
    hits = []
    for i in range(len(c) - 7):
        b0, b1 = c[i], c[i + 1]
        if b0 == 0xFF and b1 in (0x90, 0x91, 0x92, 0x93, 0x96, 0x97):
            if struct.unpack_from("<I", c, i + 2)[0] == disp:
                hits.append(sva + i)
    return hits


def census_vcall_disp8(disp):
    calls, jmps = [], []
    for i in range(len(c) - 3):
        b0, b1 = c[i], c[i + 1]
        if b0 != 0xFF:
            continue
        if 0x50 <= b1 <= 0x57 and b1 != 0x54 and c[i + 2] == disp:
            calls.append(sva + i)
        if 0x60 <= b1 <= 0x67 and c[i + 2] == disp:
            jmps.append(sva + i)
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


def disasm_bounded(entry, maxb=64):
    off = va2off(entry)
    code = data[off:off + maxb]
    out = []
    for x in md.disasm(code, entry):
        out.append((x.address, x.mnemonic, x.op_str))
        if x.mnemonic == "ret":
            k = x.address - entry + x.size
            if code[k:k + 1] == b"\xcc" or code[k:k + 3] == b"\x55\x8b\xec":
                break
    return out


def bodies_fieldscan_text():
    """Run the in-repo zero-bridge bodies CLI (authoritative fieldscan) and return its stdout."""
    p = subprocess.run(
        [sys.executable, "-I", BODIES, GAME, "--fieldscan", "0x6f001000", "0x6fa00000", "0x214"],
        capture_output=True, encoding="utf-8", errors="replace",
    )
    return p.stdout


# ---------------------------------------------------------------- fixed tables
# Q1: E8/E9 direct callers of shared slot11 body FUN_6f297f70 -> (station, host shell, RTTI class)
E8_SHARED = [
    (0x6F297DDE, 0x6F297DC0, ".?AVCBattleNetClanMateListBox@@"),
    (0x6F297E0E, 0x6F297DF0, ".?AVCBattleNetFriendsListBox@@"),
    (0x6F297E7E, 0x6F297E60, ".?AVCBattleNetNewsBox@@"),
    (0x6F297EAE, 0x6F297E90, ".?AVCBattleNetUserListBox@@"),
    (0x6F297EDE, 0x6F297EC0, ".?AVCCampaignListBox@@"),
    (0x6F297F0E, 0x6F297EF0, ".?AVCCheckListBox@@"),
    (0x6F298001, 0x6F297FD0, ".?AVCMapList@@"),
    (0x6F29802E, 0x6F298010, ".?AVCMapPreferenceBox@@"),
    (0x6F2D80FE, 0x6F2D80E0, ".?AVCBattleNetChatActionMenu@@"),
]

# Q1: seven classes whose vtable slot11 (+0x2c) holds FUN_6f297f70 directly
SHARED_SEVEN = [
    (0x6F976390, ".?AVCListBoxWar3@@"),
    (0x6F97989C, ".?AVCTeamColorMenu@@"),
    (0x6F97AFD0, ".?AVCBattleNetProfileListBox@@"),
    (0x6F992644, ".?AVCLeaderboardList@@"),
    (0x6F9931FC, ".?AVCQuestList@@"),
    (0x6F993500, ".?AVCQuestItemList@@"),
    (0x6F995184, ".?AVCMultiboardList@@"),
]

# Q1: 26 disp8 virtual-call stations, bridge-authoritative containers from e0313 (probe §6)
VCALL26_BRIDGE = {
    0x6F099446: 0x6F099210,
    0x6F0BA161: 0x6F0BA100,
    0x6F0E3273: 0x6F0E3260,
    0x6F0E9C11: 0x6F0E9B80,
    0x6F0EE575: 0x6F0EE530,
    0x6F0EE59E: 0x6F0EE530,
    0x6F0EE635: 0x6F0EE5D0,
    0x6F0EE68D: 0x6F0EE5D0,
    0x6F0EE8CE: 0x6F0EE890,
    0x6F0EE921: 0x6F0EE890,
    0x6F1090C3: 0x6F109080,
    0x6F11C10A: 0x6F11BFE0,
    0x6F14C841: 0x6F14C820,
    0x6F16435A: 0x6F164340,
    0x6F1648FA: 0x6F1648E0,
    0x6F164EAD: 0x6F164D90,
    0x6F183AB8: 0x6F183A30,
    0x6F6CBC37: 0x6F6CBB20,
    0x6F6CE21B: 0x6F6CE1D0,
    0x6F6CE3D6: 0x6F6CE3B0,
    0x6F6D030A: 0x6F6D02F0,
    0x6F78B27B: 0x6F78B260,
    0x6F85132D: 0x6F851290,
    0x6F85152D: 0x6F851500,
    0x6F8518C0: 0x6F851880,
    0x6F885361: 0x6F885310,
}

# Q2: (function, kind, proof token, evidence)
SET_FAMILY = [
    (0x6F2902C0, "frames", 0x6F979494, "COptionsMenu slot55（e0167/e0084 在库 join·53 vt-imm 站 0x6f9794xx 带）"),
    (0x6F292420, "anchor", 0x6F9777E0, "CBattleNetClanMateListBox init（e0152 源锚 join）"),
    (0x6F292970, "anchor", 0x6F9774C8, "CBattleNetFriendsListBox init（新·源锚）"),
    (0x6F293200, "anchor", 0x6F977968, "CBattleNetUserListBoxItem init（新·源锚·行项域）"),
    (0x6F293C70, "anchor", 0x6F977F58, "CCheckListBoxItem init（新·源锚·行项域）"),
    (0x6F29B950, "cevent", 0x6F952160, "CEvent 发射型装载（3 caller）"),
    (0x6F29FF70, "slot68", 0x6F97AAF8, "CBattleNetIconSelectBoxItem slot68（行项装载虚槽）"),
]

# Q3: known-station joins inside the 94-station [+0x214] roster
Q3_JOINS = [
    (0x6F288B0F, 0x6F288A90, "CListBoxWar3 ctor 清零（e0169 L92 join）"),
    (0x6F28DF2F, 0x6F28DF10, "CMapList slot72 脏标（e0317 L29 join）"),
    (0x6F28ED4F, 0x6F28EC60, "CBattleNetClanMateListBox slot55 尾旗（e0169 L128 join）"),
    (0x6F290048, 0x6F28FF90, "CListBoxWar3 slot55 尾旗（e0169 L128/R394 join）"),
    (0x6F29E633, 0x6F29E5B0, "CMapList ctor mode0 缺省体（e0320 L66 join）"),
]

# Q4: 31 stations of call [reg+0x11C] -> heuristic host (menu band 3 joins + world roster)
Q4_HOSTS = [
    (0x6F28E985, 0x6F28E770),
    (0x6F297F94, 0x6F297F70),
    (0x6F29BAF0, 0x6F29BA20),
    (0x6F2E1170, 0x6F2E0A00),
    (0x6F355122, 0x6F355118),
    (0x6F46DDC6, 0x6F46DD80),
    (0x6F49AFDF, 0x6F49AF30),
    (0x6F49E3FF, 0x6F49E370),
    (0x6F4EB1A6, 0x6F4EB170),
    (0x6F525F11, 0x6F525E50),
    (0x6F52F184, 0x6F52F120),
    (0x6F544505, 0x6F5444D0),
    (0x6F561030, 0x6F560F80),
    (0x6F56B73E, 0x6F56B6FC),
    (0x6F573B22, 0x6F573B10),
    (0x6F5A8B3F, 0x6F5A8B10),
    (0x6F5B3B7D, 0x6F5B3B30),
    (0x6F5BA060, 0x6F5B9FC0),
    (0x6F5BB2E2, 0x6F5BB2B0),
    (0x6F60ECB7, 0x6F60EC60),
    (0x6F60EFD9, 0x6F60EFD7),
    (0x6F62F1F2, 0x6F62F1E0),
    (0x6F67DD2F, 0x6F67DC40),
    (0x6F6AF8D3, 0x6F6AF815),
    (0x6F6B01E6, 0x6F6B0170),
    (0x6F6B03CE, 0x6F6B0320),
    (0x6F6B0556, 0x6F6B04E0),
    (0x6F6B09DC, 0x6F6B0930),
    (0x6F6B0CB1, 0x6F6B0C60),
    (0x6F6B1771, 0x6F6B1660),
    (0x6F6B6EC3, 0x6F6B6E70),
]


def run():
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    check("P0 game_dll_sha256", sha == GAME_DLL_SHA256, sha[:16])
    emit("")

    emit("## Q1 slot11 泵侧调用链（R400 沿留①）")
    hits = census_e8e9(0x6F297F70)
    check("q1_e8_direct_count", len(hits) == 9 and hits == [s for s, _, _ in E8_SHARED],
          f"E8/E9 直调共享体 FUN_6f297f70＝{len(hits)} 站")
    for st, host, cls in E8_SHARED:
        h = find_entry(st)
        ok = (h == host) and (host in TARGETS)
        emit(f"    0x{st:x} -> host 0x{host:x}（{cls} slot11 壳尾调）")
    shell_ok = all(find_entry(s) == h for s, h, _ in E8_SHARED)
    check("q1_e8_hosts_shells", shell_ok, "九站宿主＝八壳＋CMapList 覆写（启发式定界·E8 目标一致）")
    ids_ok = True
    for st, host, cls in E8_SHARED:
        refs = [a for sec, a in dword_refs(host) if sec == ".rdata"]
        found = any(rtti_name(a - 0x2C) == cls for a in refs)
        if not found:
            ids_ok = False
            emit(f"    !! 0x{host:x} rtti mismatch")
    check("q1_shell_rtti_ids", ids_ok, "八壳＋覆写类身份＝COL→TD RTTI 全解码（每壳唯一 .rdata slot11 安装）")
    refs_shared = [(sec, a) for sec, a in dword_refs(0x6F297F70) if sec == ".rdata"]
    got7 = [(a - 0x2C) for _, a in refs_shared]
    ok7 = sorted(got7) == sorted(vt for vt, _ in SHARED_SEVEN) and all(
        rtti_name(vt) == cls for vt, cls in SHARED_SEVEN
    )
    check("q1_shared_seven_vtables", len(refs_shared) == 7 and ok7,
          "FUN_6f297f70 七类直装 slot11（+e0223 五类表 join；CQuestItemList/CMultiboardList 新钉）")
    check("q1_cmaplist_override_zero_e8", census_e8e9(0x6F297FD0) == [], "CMapList slot11 覆写 FUN_6f297fd0＝零 E8/E9 直调")
    d32, _ = census_vcall_disp8(0x2C) and (census_vcall_disp32(0x2C), None)
    check("q1_vcall_disp32_zero", census_vcall_disp32(0x2C) == [], "call [reg+0x2C] disp32 形＝0 站（负结论）")
    calls8, jmps8 = census_vcall_disp8(0x2C)
    check("q1_vcall_disp8_call26", sorted(calls8) == sorted(VCALL26_BRIDGE),
          f"call [reg+0x2C] disp8 形＝{len(calls8)} 站（e0313 §6 桥权威容器表全 join）")
    check("q1_framehost_station", 0x6F099446 in calls8 and VCALL26_BRIDGE[0x6F099446] == 0x6F099210,
          "0x6f099446＝UI 走查体 FUN_6f099210 对控件派 slot11（e0313 §A 帧宿主派发站 join）")
    check("q1_vcall_jmp_two", sorted(jmps8) == [0x6F284418, 0x6F851F2C],
          "jmp [reg+0x2C] 形＝2 站（e0313 26 站面外增量）")
    check("q1_jmp_gs_slot3_case5", find_entry(0x6F284418) == 0x6F2843D0,
          "0x6f284418∈FUN_6f2843d0＝GS slot3 事件键分发器 case5 尾跳（e0109 L85 join：case0..9→vt+0x18+4k，+0x2C=case5）")
    body = dict((a, f"{m} {o}") for a, m, o in disasm_bounded(0x6F851F20))
    check("q1_jmp_adjustor_thunk",
          body.get(0x6F851F23) == "mov ecx, dword ptr [ecx + 0x2b4]"
          and body.get(0x6F851F29) == "mov eax, dword ptr [ecx]"
          and body.get(0x6F851F2B) == "pop ebp"
          and body.get(0x6F851F2C) == "jmp dword ptr [eax + 0x2c]",
          "0x6f851f2c∈FUN_6f851f20＝成员指针 adjustor thunk（[this+0x2b4] 成员→转派其 slot11·NetProvider 带）")
    check("q1_slot9_walkbody_join", rd(0x6F976390 + 0x24) == 0x6F099210 and rd(0x6F9785FC + 0x24) == 0x6F099210,
          "CListBoxWar3/CMapList vt slot9(+0x24)＝FUN_6f099210（e0313 157 类走查体集内 join＝泵链闭合到列表族）")
    off = va2off(0x6F099446)
    check("q1_walkbody_station_bytes", data[off:off + 3] == b"\xff\x52\x2c",
          "走查体站 0x6f099446 字节 ff 52 2c（call [edx+0x2C]·e0313 §A 复钉）")
    emit("    泵链全图＝CGameUI 根（上游根派发站＝e0313 §D1 沿留照录）→CGameUI vt 0x6f98dcd0 slot11=FUN_6f368480 独占帧宿主→"
         "UI 走查体 FUN_6f099210（157 类共享 slot9）站 0x6f099446 对控件派 slot11→CListBoxWar3 族 slot11=FUN_6f297f70 脏标消费门"
         "→[+0x214]→vt[72]／[+0x210]→vt[71]（R400）。")
    emit("")

    emit("## Q2 set 族七函数身份（R400 沿留②·源路径锚＋RTTI＋在库 join）")
    for fn, kind, token, label in SET_FAMILY:
        if kind == "frames":
            body_ins = disasm_bounded(fn, 0x4000)
            hits2 = [(a, o) for a, m, o in body_ins if o.strip().endswith(f"0x{token:x}")]
            src = rstr(token)
            check(f"q2_frames_0x{fn:x}", len(hits2) >= 1, f"{label}｜帧名串 {src!r} push 站 {len(hits2)}（在库身份 join 不重取）")
        elif kind == "anchor":
            body_ins = disasm_bounded(fn, 0x4000)
            hits2 = [(a, o) for a, m, o in body_ins if o.strip().endswith(f"0x{token:x}")]
            src = rstr(token)
            ok2 = len(hits2) >= 2 and "Source" in src
            check(f"q2_anchor_0x{fn:x}", ok2, f"{label}｜锚串 {src.rsplit('/', 1)[-1] if '/' in src else src!r}｜体内站 {len(hits2)}")
        elif kind == "cevent":
            body_ins = disasm_bounded(fn, 0x4000)
            hit3 = [a for a, m, o in body_ins if o.strip() == f"0x{token:x}"]
            callers = census_e8e9(fn)
            ok3 = rtti_name(token) == ".?AVCEvent@@" and callers == [0x6F296E81, 0x6F296E9D, 0x6F29B937]
            check(f"q2_cevent_0x{fn:x}", ok3, f"{label}｜CEvent RTTI＋callers {len(callers)} 站 {['0x%x' % x for x in callers]}")
        else:
            refs = dword_refs(fn)
            base_cand = None
            for _sec, a in refs:
                b = a
                for k in range(1, 100):
                    cand = a - 4 * k
                    nm = rtti_name(cand)
                    if nm:
                        base_cand = (cand, a - cand, nm)
                        break
                if base_cand:
                    break
            ok4 = len(refs) == 1 and base_cand and base_cand[2] == ".?AVCBattleNetIconSelectBoxItem@@"
            check(f"q2_slot68_0x{fn:x}", ok4,
                  f"{label}｜唯一 .rdata 安装 0x{refs[0][1]:x}＝vt 0x{base_cand[0]:x} slot 0x{base_cand[1]:x}（=slot68 行项装载·CMapListBoxItem vt[68] e0317④ 同形）")
    emit("    R400 归类精化＝set 族内行项域三体 0x6f293200（CBattleNetUserListBoxItem）／0x6f293c70（CCheckListBoxItem）／"
         "0x6f29ff70（CBattleNetIconSelectBoxItem slot68）——其 [+0x1f0] mov 站归 ROW 选中高亮底框槽域（行项对象），非 LIST 条目总数；"
         "与 R400 ROW 行项 ctor 族（0x6f294050/0x6f294260/0x6f294610·E-0317④）同域对合。"
         "R400 原文以「字节恒等钉」钉站归族成立，函数身份级归类按本节源路径锚/slot68 定谳精化。")
    emit("")

    emit("## Q3 [+0x214] 全部写站谱（R400 沿留③·bodies --fieldscan 权威口径）")
    out = bodies_fieldscan_text()
    strows = re.findall(r"  fn=0x([0-9a-f]{8})  0x([0-9a-f]{8}): (.+)", out)
    m = re.search(r"-- 站点 (\d+) 处", out)
    total = int(m.group(1)) if m else -1
    check("q3_fieldscan_total_94", total == 94 and len(strows) == 94, f"[+0x214] 写站＝{total} 站（bodies 权威扫描）")
    for st, fn, label in Q3_JOINS:
        hit = [r for r in strows if int(r[1], 16) == st and int(r[0], 16) == fn]
        check(f"q3_join_0x{st:x}", len(hit) == 1, f"{label}｜站 0x{st:x}∈fn 0x{fn:x}")
    seg_station = lambda lo, hi: [r for r in strows if lo <= int(r[1], 16) < hi]
    eng = seg_station(0x6F001000, 0x6F200000)
    netcmd = seg_station(0x6F200000, 0x6F287000)
    glue = seg_station(0x6F287000, 0x6F300000)
    world = seg_station(0x6F300000, 0x6FA00000)
    check("q3_glue_band_rows", len(glue) == 43, f"glue 带（0x6f287-0x6f300）站数＝{len(glue)}（列表族核心域）")
    check("q3_band_split", (len(eng), len(netcmd), len(glue), len(world)) == (11, 2, 43, 38)
          and len(eng) + len(netcmd) + len(glue) + len(world) == 94,
          f"域段分布＝引擎带 {len(eng)}／网络命令带 {len(netcmd)}／glue 带 {len(glue)}／World·JASS·网络带 {len(world)}")
    emit(f"    域段分布＝0x6f001-0x6f200 引擎带 {len(eng)} 站／0x6f20-0x6f287 网络命令带 {len(netcmd)} 站／"
         f"0x6f287-0x6f300 glue 带 {len(glue)} 站（列表族核心）／0x6f30-0x6fa0 World·JASS·网络带 {len(world)} 站"
         "＝跨类共用偏移照录（bodies 原始行全表见本探针输出留档口径）。")
    emit("")

    emit("## Q4 call [reg+0x11C] 31 站照录（R400 沿留④·World 域同槽站归属）")
    hits11 = census_vcall_disp32(0x11C)
    check("q4_count_31", len(hits11) == 31 and hits11 == [s for s, _ in Q4_HOSTS], f"31 站（R400 计数复验）")
    hosts_ok = all(find_entry(s) == h for s, h in Q4_HOSTS)
    check("q4_hosts_table", hosts_ok, "31 站宿主照录表全对（启发式定界）")
    check("q4_menu_band_three", find_entry(0x6F28E985) == 0x6F28E770 and find_entry(0x6F297F94) == 0x6F297F70
          and find_entry(0x6F29BAF0) == 0x6F29BA20,
          "菜单带 3 站 join：0x6f28e985∈内层体 0x6f28e770（slot-71 布流段·同槽异类选中旗 R400）／0x6f297f94∈FUN_6f297f70（slot11 门 vt[71] 站）／"
          "0x6f29baf0∈FUN_6f29ba20（装载体尾站 R400）")
    check("q4_chataction_join", find_entry(0x6F2E1170) == 0x6F2E0A00,
          "0x6f2e1170∈FUN_6f2e0a00＝CBattleNetChatActionMenu 行令牌体尾槽71 行帧重建站（e0277 事实① join）")
    emit("    World 域 27 站照录（宿主启发式定界；逐站业务名沿留同 e0313 沿留5 口径）：")
    for s, h in Q4_HOSTS[4:]:
        emit(f"      0x{s:x} -> 0x{h:x}")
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
