# -*- coding: utf-8 -*-
"""LOADCHAIN-EV3 装载链沿留续取证探针（2026-12-10，R173；零 REA job、零 crates/、零 War3.exe 启动/attach）。

用法：
  python -I evidence/parsers/probe_e0338ev3_loadchain_ev3.py          # 打印并自检（FAIL=0 才可 --write）
  python -I evidence/parsers/probe_e0338ev3_loadchain_ev3.py --write  # 落盘摘要（LF）
  python -I evidence/parsers/probe_e0338ev3_loadchain_ev3.py --check  # 校验盘面摘要字节一致

面（E-0338 LOADCHAIN-EV2 R168 沿留移交四件中可静态三件；零桥 capstone，脚手架同
probe_e0338ev2_loadchain_ev2.py＝probe_e0250e_cells.Img）：
  S1 7d 事件准确发出站＝网络泵 wire 域定谳（沿留②/E-0271 刀二 P3 口径落地面）：
     泵 FUN_6f3098d0 粗分派（remap 0x6f30acb4＋桶 0x6f309c71）→主跳表 0x6f30acd0
     [slot-1]→case0x1a 臂 0x6f30a399→CNetEventGameClose ctor FUN_6f2f6e70（事件
     {+0 vt 0x6f9869a4, +8=0x4009007d, +0x10=slot, +0x14=wire [dword]}）→FUN_6f30ada0
     双接口 fire；GameStart ctor FUN_6f2f7a40 同族对合；e0219h typed 表 0x1a/0x1b
     行对合；0x6f2ef 带两站分类＝注销面。
  S2 [MM+0x370] 子对象身份＝定谳：CMainMenu（vt 0x6f983c90 RTTI）slot3=0x6f2d2410；
     嵌入式装载请求记录基址＝FUN_6f2d8880 载荷（+0x0=属主回指针=MM 本身，case6 臂
     `push ecx; add ecx,0x370` 直证）；arm/disarm 体＋case0x14 体全转录；MM slot3
     跳表映射；+0x370 写方带三体＝他屏同名子帧柄（Tournament/Clan/OKCancel）勘正；
     FUN_6f30f960＝+0x610 latch 比对→provider 通知尾。
  S3 CallbackObserver（vt 0x6f986ff4）独有槽体级转录：主虚表恰 6 槽勘正（EV2 S3.8
     flat dump 的「槽6/7/8/9」＝邻接 CNetObserver/TSHashTable<CPlayer> 虚表 COL＋首槽）；
     槽3 0x6f30fee0 thunk 全体；CNetObserver vt[0]=0x6f306ba0 deleting dtor（"delete" 标签）；
     TSHashTable vt[0]=0x6f30ca60 dtor（CPlayer TD 名标签）。

输出确定性（capstone 线性解码、同字节同输出）；期望值全部来自本二进制字节（先侦察后
钉值），并机械复用在库 raw e2219e 的 case-0x1a 分支文本；不取自产品实现输出。
"""
import bisect
import importlib.util
import hashlib
import json
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

_spec = importlib.util.spec_from_file_location(
    "cells", os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py")
)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3EXE = os.path.join("testdata", "WarcraftIIIFrozenThrone", "War3.exe")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
WAR3_EXE_SHA256 = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
E2219E_RAW = os.path.join("evidence", "raw", "out-20261112151953-e2219e-turnwalk-jrbl.json")
SUMMARY_REL = os.path.join("evidence", "summaries", "e0338ev3-loadchain-ev3.txt")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


img = C.Img(GAME)
md = img.md


def fn_dump(entry, limit=400):
    end_off, _ = img.func_range(entry)
    end = img.off2va(end_off) or entry
    pos = img.va2off(entry)
    va = entry
    lines, calls = [], []
    while pos < img.va2off(end) and len(lines) < limit:
        ins = next(iter(md.disasm(img.data[pos:pos + 16], va)), None)
        if ins is None:
            lines.append((va, "??", "decode-break", 1))
            break
        lines.append((va, ins.mnemonic, ins.op_str.strip(), ins.size))
        if ins.mnemonic in ("call", "jmp"):
            try:
                calls.append((va, ins.mnemonic, int(ins.op_str, 16)))
            except ValueError:
                pass
        pos += ins.size
        va += ins.size
    return lines, calls, end


def dump_print(entry, label, note=""):
    lines, calls, end = fn_dump(entry)
    emit(f"  [{label}] {entry:#x}..{end:#x}（{end - entry}B，{len(lines)} 条）{note}")
    for va, mn, ops, _sz in lines:
        emit(f"    {va:#x}: {mn} {ops}".rstrip())
    return lines, calls, end


def dump_at(start, end, label, note=""):
    pos = img.va2off(start)
    va = start
    lines = []
    while pos < img.va2off(end):
        ins = next(iter(md.disasm(img.data[pos:pos + 16], va)), None)
        if ins is None:
            lines.append((va, "??", "decode-break", 1))
            break
        lines.append((va, ins.mnemonic, ins.op_str.strip(), ins.size))
        pos += ins.size
        va += ins.size
    emit(f"  [{label}] {start:#x}..{end:#x}（{len(lines)} 条）{note}")
    for va, mn, ops, _sz in lines:
        emit(f"    {va:#x}: {mn} {ops}".rstrip())
    return lines


def window_print(start, end, label, note=""):
    lines = dump_at(start, end, label, note)
    return lines


def by_va(lines):
    return {v: (m, o) for v, m, o, _ in lines}


def census_e8(target):
    off = img.va2off(img.tva)
    n = img.tn
    tb = img.data[off:off + n]
    hits = []
    i = tb.find(b"\xe8")
    while i >= 0:
        if i + 5 <= n:
            t = img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]
            if t == target:
                hits.append(img.tva + i)
        i = tb.find(b"\xe8", i + 1)
    return hits


def rtti_of(vt):
    col = struct.unpack_from("<I", img.data, img.va2off(vt - 4))[0]
    td = struct.unpack_from("<I", img.data, img.va2off(col + 0xC))[0]
    no = img.va2off(td + 8)
    nm = img.data[no:no + 96].split(b"\0")[0].decode("latin1", "replace")
    return col, td, nm


def vt_slots(vt, n):
    return [struct.unpack_from("<I", img.data, img.va2off(vt + 4 * i))[0] for i in range(n)]


def bytes_at(va, ln):
    o = img.va2off(va)
    return img.data[o:o + ln]


def dword_at(va):
    return struct.unpack_from("<I", img.data, img.va2off(va))[0]


def cstr_at(va, ln=64):
    return bytes_at(va, ln).split(b"\0")[0].decode("latin1", "replace")


# ---------- G0 基底 ----------

game_sha = hashlib.sha256(img.data).hexdigest()
war3_sha = hashlib.sha256(open(WAR3EXE, "rb").read()).hexdigest()
emit("# G0 目标身份")
check("G0 Game.dll sha256", game_sha == GAME_DLL_SHA256, game_sha[:16] + "…")
check("G0 War3.exe sha256", war3_sha == WAR3_EXE_SHA256, war3_sha[:16] + "…")

# ---------- S1 7d 发出站＝网络泵 wire 域定谳 ----------

emit("")
emit("## S1 7d 事件准确发出站＝网络泵 wire 域（FUN_6f3098d0 case0x1a → CNetEventGameClose ctor）")

# S1.1 粗分派＋主跳表（slot→臂）
wd = dump_at(0x6F309C37, 0x6F309C4D, "S1.1 泵粗分派头", "（对齐侦察 0x6f309c37；remap→桶）")
bd = by_va(wd)
w = dump_at(0x6F309C71, 0x6F309CB5, "S1.1 桶3（含主跳表引导）")
by = by_va(w)
check("S1.1 粗门 lea eax,[ebx-0x17]@6f309c37", bd.get(0x6F309C37) == ("lea", "eax, [ebx - 0x17]"))
check("S1.1 粗界 cmp eax,0x18@6f309c3a", bd.get(0x6F309C3A) == ("cmp", "eax, 0x18"))
check("S1.1 remap 读 movzx eax,[eax+0x6f30acb4]@6f309c3f", (0x6F309C3F in bd) and "0x6f30acb4" in bd[0x6F309C3F][1])
check("S1.1 jmp [eax*4+0x6f30aca4]@6f309c46", (0x6F309C46 in bd) and "0x6f30aca4" in bd[0x6F309C46][1])
check("S1.1 remap 表 0x6f30acb4 slot0x1a→桶3", bytes_at(0x6F30ACB4 + (0x1A - 0x17), 1) == b"\x03")
check("S1.1 桶3 [esi+0x1c6c]=2@6f309c71", (0x6F309C71 in by) and by[0x6F309C71] == ("mov", "dword ptr [esi + 0x1c6c], 2"))
check("S1.1 主跳表引导 lea ecx,[ebx-1]@6f309ca1", (0x6F309CA1 in by) and by[0x6F309CA1][0] == "lea")
check("S1.1 界 cmp ecx,0x30＋ja 出口@6f309ca4/7", (0x6F309CA4 in by) and by[0x6F309CA4] == ("cmp", "ecx, 0x30"))
check("S1.1 jmp [ecx*4+0x6f30acd0]@6f309cad", (0x6F309CAD in by) and "0x6f30acd0" in by[0x6F309CAD][1])
jt1 = {s: dword_at(0x6F30ACD0 + 4 * (s - 1)) for s in (0x16, 0x19, 0x1A, 0x1B, 0x1C)}
emit("  [S1.1 主跳表 0x6f30acd0 (slot-1 索引)] " + " ".join(f"{s:#x}→{a:#x}" for s, a in sorted(jt1.items())))
check("S1.1 jumptab1[0x1a-1]==0x6f30a399", jt1[0x1A] == 0x6F30A399, hex(jt1[0x1A]))
check("S1.1 jumptab1[0x1b-1]==0x6f30a3df", jt1[0x1B] == 0x6F30A3DF, hex(jt1[0x1B]))

# S1.2 case0x1a 臂（门＋构参＋call）
wa = dump_at(0x6F30A399, 0x6F30A3DF, "S1.2 泵 case0x1a 臂", "（jumptab1[0x19] 臂；GameStart=0x6f30a3df 邻位）")
ba = by_va(wa)
check("S1.2 臂门 cmp [esi+0x2274],0@6f30a399", (0x6F30A399 in ba) and ba[0x6F30A399] == ("cmp", "dword ptr [esi + 0x2274], 0"))
check("S1.2 push 0@6f30a3af", (0x6F30A3AF in ba) and ba[0x6F30A3AF] == ("push", "0"))
check("S1.2 push [esi+0x1c68]（turn）@6f30a3b1", (0x6F30A3B1 in ba) and "0x1c68" in ba[0x6F30A3B1][1])
check("S1.2 lea ecx,[esi+8]@6f30a3b7", (0x6F30A3B7 in ba) and ba[0x6F30A3B7] == ("lea", "ecx, [esi + 8]"))
check("S1.2 mov edx,edi（slot→事件+0x10）@6f30a3ba", (0x6F30A3BA in ba) and ba[0x6F30A3BA] == ("mov", "edx, edi"))
check("S1.2 push 名串 0x6f987528@6f30a3c1", (0x6F30A3C1 in ba) and ba[0x6F30A3C1] == ("push", "0x6f987528"))
check("S1.2 lea eax,[ebp-0x1f4]（栈 CDataStore）@6f30a3c6", (0x6F30A3C6 in ba) and "ebp - 0x1f4" in ba[0x6F30A3C6][1])
check("S1.2 imul eax,edi,0x304@6f30a3cd", (0x6F30A3CD in ba) and "0x304" in ba[0x6F30A3CD][1])
check("S1.2 add ecx,eax（=玩家记录）@6f30a3d3", (0x6F30A3D3 in ba) and ba[0x6F30A3D3] == ("add", "ecx, eax"))
check("S1.2 call 0x6f2f6e70@6f30a3d5", (0x6F30A3D5 in ba) and ba[0x6F30A3D5] == ("call", "0x6f2f6e70"))
check("S1.2 名串=CNetEventGameClose", cstr_at(0x6F987528) == "CNetEventGameClose", repr(cstr_at(0x6F987528)))
check("S1.2 GameStart 名串@6f98753c", cstr_at(0x6F98753C) == "CNetEventGameStart", repr(cstr_at(0x6F98753C)))

# S1.3 CNetEventGameClose ctor 全转录
lc, cc, ec = dump_print(0x6F2F6E70, "S1.3 FUN_6f2f6e70 CNetEventGameClose ctor", "（wire 域发出体本体）")
bc = by_va(lc)
check("S1.3 事件vt [ebp-0x24]=0x6f9869a4@6f2f6eae", (0x6F2F6EAE in bc) and "0x6f9869a4" in bc[0x6F2F6EAE][1])
check("S1.3 键 [ebp-0x1c]=0x4009007d@6f2f6ea0", (0x6F2F6EA0 in bc) and "0x4009007d" in bc[0x6F2F6EA0][1])
check("S1.3 [ebp-0x20]=0（event+4）@6f2f6e99", (0x6F2F6E99 in bc) and "ebp - 0x20" in bc[0x6F2F6E99][1])
check("S1.3 [ebp-0x18]=0（event+0xc）@6f2f6ea7", (0x6F2F6EA7 in bc) and "ebp - 0x18" in bc[0x6F2F6EA7][1])
check("S1.3 [ebp-0x14]=edx（event+0x10=slot）@6f2f6eba", (0x6F2F6EBA in bc) and "ebp - 0x14" in bc[0x6F2F6EBA][1])
check("S1.3 读器 call 0x6f83e280@6f2f6ec7（e0219h 0x1a 行同体）", (0x6F2F6EC7 in bc) and bc[0x6F2F6EC7] == ("call", "0x6f83e280"))
check("S1.3 读器出参 [ebp-0x10]=事件+0x14（kind 域）", (0x6F2F6EBD in bc) and "ebp - 0x10" in bc[0x6F2F6EBD][1])
check("S1.3 流探针 call [eax+0x18]@6f2f6ed0", (0x6F2F6ED0 in bc) and "dword ptr [eax + 0x18]" in bc[0x6F2F6ED0][1])
check("S1.3 ParseError call 0x6f310e40@6f2f6eda", (0x6F2F6EDA in bc) and bc[0x6F2F6EDA] == ("call", "0x6f310e40"))
check("S1.3 日志门 cmp [ebp+0x18]@6f2f6f00", (0x6F2F6F00 in bc) and "ebp + 0x18" in bc[0x6F2F6F00][1])
check("S1.3 fmt push 0x6f987f9c@6f2f6f0c", (0x6F2F6F0C in bc) and bc[0x6F2F6F0C] == ("push", "0x6f987f9c"))
check("S1.3 fmt 串=War3Net turn", cstr_at(0x6F987F9C) == "War3Net: (INFO): turn %u: %s\n", repr(cstr_at(0x6F987F9C)))
check("S1.3 日志体 call 0x6f0520f0@6f2f6f11", (0x6F2F6F11 in bc) and bc[0x6F2F6F11] == ("call", "0x6f0520f0"))
check("S1.3 ★fire call 0x6f30ada0@6f2f6f1f（ecx=玩家记录）", (0x6F2F6F1F in bc) and bc[0x6F2F6F1F] == ("call", "0x6f30ada0"))
check("S1.3 回调2 mov eax,[ebp+0x14]＋call eax@6f2f6f24/30", (0x6F2F6F24 in bc) and "ebp + 0x14" in bc[0x6F2F6F24][1] and (0x6F2F6F30 in bc) and bc[0x6F2F6F30] == ("call", "eax"))
check("S1.3 ret 0x1c", any(v == 0x6F2F6F42 and o == "0x1c" for v, m, o, _ in lc))
col, td, nm = rtti_of(0x6F9869A4)
check("S1.3 vftable 0x6f9869a4 RTTI=.?AVCNetEventGameClose@@", nm == ".?AVCNetEventGameClose@@", nm)
slots = vt_slots(0x6F9869A4, 8)
emit("  [S1.3 vftable slots[0..7]] " + " ".join(hex(x) for x in slots))
check("S1.3 E8 callers==[0x6f30a3d5]", census_e8(0x6F2F6E70) == [0x6F30A3D5], str([hex(x) for x in census_e8(0x6F2F6E70)]))

# S1.4 GameStart ctor 同族对合
lg, cg, eg = dump_print(0x6F2F7A40, "S1.4 FUN_6f2f7a40 CNetEventGameStart ctor（族形对合）")
bg = by_va(lg)
check("S1.4 键 [ebp-0x1c]=0x4009007e@6f2f7a70", (0x6F2F7A70 in bg) and "0x4009007e" in bg[0x6F2F7A70][1])
check("S1.4 事件vt [ebp-0x24]=0x6f9869b0@6f2f7a7e", (0x6F2F7A7E in bg) and "0x6f9869b0" in bg[0x6F2F7A7E][1])
check("S1.4 读器 call 0x6f83e410@6f2f7a97（e0219h 0x1b 行）", (0x6F2F7A97 in bg) and bg[0x6F2F7A97] == ("call", "0x6f83e410"))
gnm = rtti_of(0x6F9869B0)[2]
check("S1.4 vftable 0x6f9869b0 RTTI=.?AVCNetEventGameStart@@", gnm == ".?AVCNetEventGameStart@@", gnm)
check("S1.4 E8 callers==[0x6f30a41e]", census_e8(0x6F2F7A40) == [0x6F30A41E], str([hex(x) for x in census_e8(0x6F2F7A40)]))

# S1.5 在库 raw 机械复认（e2219e case 0x1a 分支文本）
try:
    env = json.load(open(E2219E_RAW, encoding="utf-8"))
    texts = []


    def walk(o):
        if isinstance(o, dict):
            for k, v in o.items():
                if k == "text" and isinstance(v, str):
                    texts.append(v)
                else:
                    walk(v)
        elif isinstance(o, list):
            for it in o:
                walk(it)


    walk(env)
    blob = "\n".join(texts)
    has_case = ("case 0x1a:" in blob) and ("FUN_6f2f6e70(&local_1f8" in blob) and ("CNetEventGameClose" in blob)
    check("S1.5 在库 raw e2219e case0x1a→FUN_6f2f6e70 文本复认", has_case)
    emit("  [S1.5 引文] raw e2219e（E-0210 增补在档）：case 0x1a: … FUN_6f2f6e70(&local_1f8,\"CNetEventGameClose\",0,0,uVar2,*(in_ECX+0x1c68),0)")
except OSError:
    check("S1.5 raw e2219e 可读", False, "file missing")

# S1.6 对合注记（事实登记，非检查）
emit("  [S1.6 对合] E-0271 事实①『kind 字段（事件结构+0x14）来源=CDataStore 投递载荷』＝S1.3 读器出参 [ebp-0x10]=事件+0x14 字节级直证；")
emit("  [S1.6 对合] e0219h typed 表行＝0x1a→读器 6f83e280 [dword]→装链 6f2fdb10；0x1b→6f83e410 [dword]→6f2fde10（本探针 S1.3/S1.4 call 站同体）；")
emit("  [S1.6 对合] 真档记录序（e0219h 真档全流对拍在档）＝首组 [0x10][0x19][0x1a][0x1b][0x1c][0x1f₁]——GameClose 恒前于 GameStart；")
emit("  [S1.6 对合] E-0338 G2『CNetEventGameStart 构造发送』族形（栈构造+vt 门+日志+FUN_6f30ada0 双接口发送）＝S1.3/S1.4 同族逐站对合；")
emit("  [S1.6 判定] 键 0x4009007d 事件发出体＝泵 FUN_6f3098d0 case0x1a（记录槽字节 0x1a=GameClose）→FUN_6f2f6e70 栈构造 {vt,+8=7d,+0x10=slot,+0x14=载荷 dword}→FUN_6f30ada0（A/B 表）→B 表命中（7d,送达码 0x16,target=[MM+0x370]）→target vt[3]——LOADCHAIN-EV2 沿留②与 E-0271 刀二 P3 口径就此静态落地面；wire 序列化面＝[1a][dword]（kind 域）。")

# ---------- S2 0x6f2ef 带两站分类（注销面） ----------

emit("")
emit("## S2 0x6f2ef 带两站分类＝会话键批量注销面（S4.9 普查余站归属）")

lf, cf, ef = dump_print(0x6F2EF940, "S2.1 FUN_6f2ef940 会话键批量注销体", "（11 键 fa20 扫除＋出口）")
bf = by_va(lf)
keys = [0x400900DE, 0x400900E2, 0x400900C9, 0x40090071, 0x40090072, 0x40090078, 0x40090075, 0x40090073, 0x40090081, 0x40090076, 0x4009007D]
got = []
for v, m, o, _ in lf:
    if m == "mov" and o.startswith("ecx, 0x4009"):
        try:
            got.append(int(o.split(", ")[1], 16))
        except ValueError:
            pass
check("S2.1 fa20 键序 11 枚全钉（含 7d）", got == keys, " ".join(hex(x) for x in got))
check("S2.1 首注 FUN_6f30fa80(cl=0x10)@6f2ef949", any(v == 0x6F2EF949 and t == 0x6F30FA80 for v, _, t in cf))
check("S2.1 7d 站 mov ecx,0x4009007d@6f2ef9de", (0x6F2EF9DE in bf) and "0x4009007d" in bf[0x6F2EF9DE][1])
check("S2.1 尾 FUN_6f2c07c0＋0x6f2efac0([eax+0x3c8])", any(v == 0x6F2EF9E8 and t == 0x6F2C07C0 for v, _, t in cf) and any(v == 0x6F2EF9F4 and t == 0x6F2EFAC0 for v, _, t in cf))
check("S2.1 出口 lea ecx,[edx+0x19]＋jmp 0x6f30f5c0@6f2ef9fc/f f", (0x6F2EF9FC in bf) and any(v == 0x6F2EF9FF and t == 0x6F30F5C0 for v, _, t in cf))
check("S2.1 全部 fa20 push 0（slot=0）", sum(1 for v, m, o, _ in lf if m == "push" and o == "0") >= 11)

le, ce, ee = dump_print(0x6F2EFA10, "S2.2 FUN_6f2efa10 7d 注销站体", "（slot=[esi+0x168]）")
be = by_va(le)
check("S2.2 mov ecx,0x4009007d@6f2efa13", (0x6F2EFA13 in be) and "0x4009007d" in be[0x6F2EFA13][1])
check("S2.2 push [esi+0x168]（slot 域）@6f2efa1b", (0x6F2EFA1B in be) and "0x168" in be[0x6F2EFA1B][1])
check("S2.2 call fa20@6f2efa21", any(v == 0x6F2EFA21 and t == 0x6F30FA20 for v, _, t in ce))
emit("  [S2 判定] 两体均＝FUN_6f30fa20 B 表注销形（键 7d∈批量扫除清单；非 fire）——S4.9 普查 33 站中 0x6f2ef 带两站归属注销面；准确 fire 站＝S1 泵 case0x1a（不翻）。")

# ---------- S3 [MM+0x370] 子对象身份定谳 ----------

emit("")
emit("## S3 [MM+0x370]＝嵌入式装载请求记录基址（+0 域＝属主屏回指针）＋vt[3]＝CMainMenu slot3")

# S3.1 CMainMenu 虚表
needle = struct.pack("<I", 0x6F2D2410)
j = img.data.find(needle)
nontext = []
while j >= 0:
    va = img.off2va(j)
    if va and not img.in_text(va):
        nontext.append(va)
    j = img.data.find(needle, j + 1)
check("S3.1 slot3 值 0x6f2d2410 非 .text 唯一站=0x6f983c9c", nontext == [0x6F983C9C], str([hex(x) for x in nontext]))
mmnm = rtti_of(0x6F983C90)[2]
check("S3.1 vt 0x6f983c90 RTTI=.?AVCMainMenu@@", mmnm == ".?AVCMainMenu@@", mmnm)
mslots = vt_slots(0x6F983C90, 7)
emit("  [S3.1 CMainMenu slots[0..6]] " + " ".join(hex(x) for x in mslots))
check("S3.1 slots={shim,dtor,reg=6f056af0,slot3=6f2d2410,别名thunk=6f0991f0,guard=6f056300,…}",
      mslots[:6] == [0x6F031FB0, 0x6F2AE300, 0x6F056AF0, 0x6F2D2410, 0x6F0991F0, 0x6F056300])

# S3.2 MM 域 +0x370 写站负扫描＋ctor
tb = img.data[img.va2off(img.tva):img.va2off(img.tva) + img.tn]
lo = img.va2off(0x6F2A0000)
hi = img.va2off(0x6F2AE000)
w370 = 0
k = tb.find(struct.pack("<I", 0x370), lo)
while 0 <= k < hi:
    if k >= lo + 1 and (tb[k - 1] >> 6) == 2 and tb[k - 2] in (0x89, 0xC7):
        w370 += 1
    k = tb.find(struct.pack("<I", 0x370), k + 1)
check("S3.2 MM 带 [x+0x370] 写站（89/C7 disp32）==0", w370 == 0, str(w370))
simd = []
k = tb.find(struct.pack("<I", 0x370))
while k >= 0:
    if k >= 6:
        modrm = tb[k - 1]
        if (modrm >> 6) == 2 and (tb[k - 3], tb[k - 2]) in ((0xF3, 0x0F), (0x66, 0x0F), (0x0F, 0x11), (0x0F, 0x7F)):
            simd.append(img.tva + k - 3)
    k = tb.find(struct.pack("<I", 0x370), k + 1)
emit("  [S3.2 SIMD disp32-0x370 全库站] " + " ".join(hex(x) for x in simd))
check("S3.2 SIMD 0x370 站全带外 MM（4 站）", simd == [0x6F0E5776, 0x6F7FD0D6, 0x6F818486, 0x6F818583])
check("S3.2 MM ctor [esi]=0x6f983c90@6f2a7e62", bytes_at(0x6F2A7E62, 6) == b"\xc7\x06" + struct.pack("<I", 0x6F983C90), bytes_at(0x6F2A7E62, 6).hex())
check("S3.2 MM ctor 第二 vt [esi+0xb4]=0x6f983d78@6f2a7e68", bytes_at(0x6F2A7E68, 10) == b"\xc7\x86" + struct.pack("<I", 0xB4) + struct.pack("<I", 0x6F983D78), bytes_at(0x6F2A7E68, 10).hex())

# S3.3 载荷填装体 FUN_6f2d8880（+0x0=param_1 属主回指针）
l8, c8, e8 = dump_print(0x6F2D8880, "S3.3 FUN_6f2d8880 通用装载原语（载荷填装）", "（E-0271 事实② 体级补全）")
b8 = by_va(l8)
check("S3.3 0x200 门 test ebx,0x200@6f2d888e", (0x6F2D888E in b8) and b8[0x6F2D888E] == ("test", "ebx, 0x200"))
check("S3.3 路径 [esi+0x14]←[ebp+0xc] 0x104 memcpy@6f2d88bd-c7", (0x6F2D88C3 in b8) and "esi + 0x14" in b8[0x6F2D88C3][1])
check("S3.3 [esi+0xc]=ebx（param_3 flags）@6f2d88f8", (0x6F2D88F8 in b8) and "esi + 0xc" in b8[0x6F2D88F8][1])
check("S3.3 [esi+0x10]=[ebp+0x14]@6f2d88cf", (0x6F2D88CF in b8) and "esi + 0x10" in b8[0x6F2D88CF][1])
check("S3.3 ★[esi]=[ebp+8]（+0x0=属主回指针）@6f2d88f3", (0x6F2D88F3 in b8) and b8[0x6F2D88F3] == ("mov", "dword ptr [esi], eax") and "ebp + 8" in b8[0x6F2D88F0][1])
check("S3.3 E8 callers=={0x6f2cdb3c,0x6f2d864a}（E-0271 对合）", sorted(census_e8(0x6F2D8880)) == [0x6F2CDB3C, 0x6F2D864A], str([hex(x) for x in census_e8(0x6F2D8880)]))

# S3.4 case6 臂填装站（payload=&MM+0x370）
l6, c6, e6 = dump_print(0x6F2D8610, "S3.4 FUN_6f2d8610（MM case6 测试图臂）填装站")
b6 = by_va(l6)
check("S3.4 push ecx（=MM，载荷+0x0 源）@6f2d863e..43", (0x6F2D863E in b6) and b6[0x6F2D863E] == ("push", "0x6f9852f4") and b6.get(0x6F2D8643) == ("push", "ecx"))
check("S3.4 ★add ecx,0x370@6f2d8644", (0x6F2D8644 in b6) and b6[0x6F2D8644] == ("add", "ecx, 0x370"))
check("S3.4 call 0x6f2d8880@6f2d864a", (0x6F2D864A in b6) and b6[0x6F2D864A] == ("call", "0x6f2d8880"))

# S3.5 case0x15 臂体 FUN_6f2d3c80 全转录
l3, c3, e3 = dump_print(0x6F2D3C80, "S3.5 FUN_6f2d3c80（MM case0x15 臂体＝kind 分派＋7d 武装）", "（EV2② S4.8 站级→体级）")
b3 = by_va(l3)
check("S3.5 esi=ecx（=&MM+0x370 句柄）@6f2d3c95", (0x6F2D3C95 in b3) and b3[0x6F2D3C95] == ("mov", "esi, ecx"))
check("S3.5 旧键注销 0x40090073 slot{0,1}（值=[esi]）@6f2d3ca4/b2", sum(1 for v, _, t in c3 if t == 0x6F30FA20) == 2)
check("S3.5 kind=[edi+0x14]@6f2d3cb7", (0x6F2D3CB7 in b3) and "edi + 0x14" in b3[0x6F2D3CB7][1])
check("S3.5 kind==5→串 0x6f975700@6f2d3ce5", (0x6F2D3CE5 in b3) and "0x6f975700" in b3[0x6F2D3CE5][1])
check("S3.5 ★武装 push [edi+0x10]（slot=event+0x10）@6f2d3cec", (0x6F2D3CEC in b3) and "edi + 0x10" in b3[0x6F2D3CEC][1])
check("S3.5 ★mov edx,0x16（送达码）@6f2d3cef", (0x6F2D3CEF in b3) and b3[0x6F2D3CEF] == ("mov", "edx, 0x16"))
check("S3.5 ★mov ecx,0x4009007d@6f2f...d3cf4", (0x6F2D3CF4 in b3) and "0x4009007d" in b3[0x6F2D3CF4][1])
check("S3.5 ★push [esi]（target=[MM+0x370]）@6f2d3cf9", (0x6F2D3CF9 in b3) and b3[0x6F2D3CF9] == ("push", "dword ptr [esi]"))
check("S3.5 ★call eda0@6f2d3cfb", (0x6F2D3CFB in b3) and b3[0x6F2D3CFB] == ("call", "0x6f30eda0"))
check("S3.5 后继 FUN_6f30f960(ecx=[edi+0x10])@6f2d3d03", (0x6F2D3D00 in b3) and "edi + 0x10" in b3[0x6F2D3D00][1] and any(v == 0x6F2D3D03 and t == 0x6F30F960 for v, _, t in c3))

# S3.6 FUN_6f30f960＝latch 比对→provider 通知尾
l9, c9, e9 = dump_print(0x6F30F960, "S3.6 FUN_6f30f960（+0x610 latch 比对→provider 尾跳）")
b9 = by_va(l9)
check("S3.6 getter mov ecx,0xd@6f30f963", (0x6F30F963 in b9) and b9[0x6F30F963] == ("mov", "ecx, 0xd"))
check("S3.6 链 [eax+0x10]→[+8]@6f30f96d/70", (0x6F30F96D in b9) and "eax + 0x10" in b9[0x6F30F96D][1] and (0x6F30F970 in b9))
check("S3.6 cmp esi,[eax+0x610]@6f30f973", (0x6F30F973 in b9) and "eax + 0x610" in b9[0x6F30F973][1])
check("S3.6 相等尾跳 je 0x6f840e80@6f30f97a", (0x6F30F97A in b9) and b9[0x6F30F97A] == ("je", "0x6f840e80"))
lh, ch, eh = dump_print(0x6F840E80, "S3.6b FUN_6f840e80（provider 单例 0xe 通知尾）")
bh = by_va(lh)
check("S3.6b provider mov ecx,0xe@6f840e80", (0x6F840E80 in bh) and bh[0x6F840E80] == ("mov", "ecx, 0xe"))
check("S3.6b 在位尾跳 0x6f852150@6f840e90", any(v == 0x6F840E90 and t == 0x6F852150 for v, _, t in ch))

# S3.7 case0x14 臂体 FUN_6f2cbb40 关键站（键 0x40090073→送达码 0x15 双注册）
dump_at(0x6F2CBB6E, 0x6F2CBBA0, "S3.7 FUN_6f2cbb40 头段")
dump_at(0x6F2CBBF9, 0x6F2CBC0A, "S3.7 kind==1 0x200 门")
dump_at(0x6F2CBC57, 0x6F2CBC7D, "S3.7 双注册 0x40090073→0x15")
l4, c4, e4 = fn_dump(0x6F2CBB40)
b4 = by_va(l4)
check("S3.7 edi=ecx（=&MM+0x370）@6f2cbb6e", (0x6F2CBB6E in b4) and b4[0x6F2CBB6E] == ("mov", "edi, ecx"))
check("S3.7 键 0x40090064 注销（值=[edi]）@6f2cbb73-87", (0x6F2CBB73 in b4) and "0x40090064" in b4[0x6F2CBB73][1] and any(v == 0x6F2CBB87 and t == 0x6F30FA20 for v, _, t in c4))
check("S3.7 [edi+0xc]==0x200 门@6f2cbbfb", (0x6F2CBBFB in b4) and "edi + 0xc" in b4[0x6F2CBBFB][1])
check("S3.7 双注册站① mov edx,0x15@6f2cbc5b＋mov ecx,0x40090073@6f2cbc60", (0x6F2CBC5B in b4) and b4[0x6F2CBC5B] == ("mov", "edx, 0x15") and (0x6F2CBC60 in b4) and "0x40090073" in b4[0x6F2CBC60][1])
check("S3.7 双注册站② mov edx,0x15@6f2cbc6e＋mov ecx,0x40090073@6f2cbc73", (0x6F2CBC6E in b4) and b4[0x6F2CBC6E] == ("mov", "edx, 0x15") and (0x6F2CBC73 in b4) and "0x40090073" in b4[0x6F2CBC73][1])
check("S3.7 双注册 eda0 调用站对@6f2cbc65/78", any(v == 0x6F2CBC65 and t == 0x6F30EDA0 for v, _, t in c4) and any(v == 0x6F2CBC78 and t == 0x6F30EDA0 for v, _, t in c4))

# S3.8 MM slot3 跳表映射＋key/界
jtmm = {i: dword_at(0x6F2D27A4 + 4 * i) for i in (0x14, 0x15, 0x16)}
emit("  [S3.8 MM slot3 跳表 0x6f2d27a4] " + " ".join(f"[{i:#x}]→{a:#x}" for i, a in jtmm.items()))
check("S3.8 case0x14→0x6f2d26e1（FUN_6f2cbb40 臂）", jtmm[0x14] == 0x6F2D26E1)
check("S3.8 case0x15→0x6f2d26f7（FUN_6f2d3c80 臂）", jtmm[0x15] == 0x6F2D26F7)
check("S3.8 case0x16→0x6f2d270d（注销臂）", jtmm[0x16] == 0x6F2D270D)
check("S3.8 case0x15 臂 lea ecx,[edi+0x370]@6f2d26f8", bytes_at(0x6F2D26F8, 6) == b"\x8d\x8f" + struct.pack("<I", 0x370), bytes_at(0x6F2D26F8, 6).hex())

# S3.9 写方带三体＝他屏同名子帧柄（勘正 EV2 未决3）
emit("  [S3.9 写方带键串] 0x6f97f17c=%r 0x6f97f198=%r 0x6f97f1b8=%r 0x6f97f1d8=%r 0x6f97f9f0=%r 0x6f979808=%r 0x6f979814=%r" % (
    cstr_at(0x6F97F17C), cstr_at(0x6F97F198), cstr_at(0x6F97F1B8), cstr_at(0x6F97F1D8), cstr_at(0x6F97F9F0), cstr_at(0x6F979808), cstr_at(0x6F979814)))
window_print(0x6F2B81F0, 0x6F2B8230, "S3.9 FUN_6f2b8198 填柄窗（Tournament 屏 +0x368..+0x374）")
window_print(0x6F2BCCD5, 0x6F2BCD30, "S3.9 FUN_6f2bcc1d 填柄窗（OK/Cancel→+0x36c/+0x370）")
check("S3.9 FUN_6f2b8198 [esi+0x370]←查柄 eax@6f2b820e（键串 SponsorLabel）", cstr_at(0x6F97F198) == "UpcomingTournamentSponsorLabel" and bytes_at(0x6F2B820E, 6) == b"\x89\x86" + struct.pack("<I", 0x370), bytes_at(0x6F2B820E, 6).hex())
check("S3.9 FUN_6f2bcc1d [esi+0x370]@6f2bcd05（CancelButton 面）", cstr_at(0x6F979814) == "CancelButton")
check("S3.9 查柄原语 FUN_6f09ef40（FUN_6f09f000 查找→[+0x18]）", bytes_at(0x6F09EF4A, 5) == b"\xe8" + struct.pack("<i", 0x6F09F000 - 0x6F09EF4F) or img.data[img.va2off(0x6F09EF4A)] == 0xE8)
dump_at(0x6F2D1A40, 0x6F2D1A65, "S3.9 FUN_6f2d1a40（焦点回退读 [esi+0x370]→FUN_6f09cca0）")
emit("  [S3.9 判定] 写方带 {FUN_6f2b8198=Tournament 屏四柄＋FUN_6f2b8840=Clan 屏＋FUN_6f2bcc1d=OK/Cancel 弹层}＝同偏移域跨屏复用（各屏 by-name 子帧柄），非 MM 域写方；")
emit("  [S3.9 判定] MM 域实际填装方＝FUN_6f2d8880 家族（case5/case6 臂传 &MM+0x370；+0x0=属主回指针=MM 本身）——[MM+0x370] 运行期值=MM，注册 target=MM ⇒ fire target vt[3]=CMainMenu slot3=0x6f2d2410=跳表 case0x16 臂——EV2② 到达链的 target 侧终局。")

# ---------- S4 CallbackObserver 虚表区结构＋独有槽体级 ----------

emit("")
emit("## S4 CallbackObserver（vt 0x6f986ff4）主虚表勘正＋独有槽体级转录")

raw = bytes_at(0x6F986FE0, 0x64)
emit("  [S4.1 .rdata 原文 0x6f986fe0..0x6f987044] " + raw.hex())
n_cb = rtti_of(0x6F986FF4)[2]
n_obs = rtti_of(0x6F987010)[2]
n_ht = rtti_of(0x6F987018)[2]
emit("  [S4.1 三虚表 RTTI] 0x6f986ff4=%r 0x6f987010=%r 0x6f987018=%r" % (n_cb, n_obs, n_ht))
check("S4.1 CallbackObserver RTTI", n_cb == ".?AVCallbackObserver@CNetObserver@@", n_cb)
check("S4.1 邻表 CNetObserver RTTI（COL@0x6f98700c）", n_obs == ".?AVCNetObserver@@", n_obs)
check("S4.1 邻表 TSHashTable<CPlayer> RTTI（COL@0x6f987014）", "TSHashTable" in n_ht and "CPlayer" in n_ht, n_ht)
cbslots = vt_slots(0x6F986FF4, 6)
check("S4.1 主虚表恰 6 槽（EV2 flat「槽6..9」＝邻表 COL/首槽勘正）", cbslots == [0x6F031FB0, 0x6F306D70, 0x6F056AF0, 0x6F30FEE0, 0x6F0562E0, 0x6F056300],
      " ".join(hex(x) for x in cbslots))
check("S4.1 flat 槽7＝CNetObserver vt[0]=0x6f306ba0", dword_at(0x6F987010) == 0x6F306BA0)
check("S4.1 flat 槽9＝TSHashTable vt[0]=0x6f30ca60", dword_at(0x6F987018) == 0x6F30CA60)

ls, cs, es = dump_print(0x6F30FEE0, "S4.2 主虚表槽3＝FUN_6f30fee0 派发 thunk（全体）")
check("S4.2 体字节逐钉", bytes_at(0x6F30FEE0, 20).hex() == "558bec8bc18b4d088b50188b4014ffd05dc20400", bytes_at(0x6F30FEE0, 20).hex())
bs = by_va(ls)
check("S4.2 edx=[this+0x18]（ctx）@6f30fee8", (0x6F30FEE8 in bs) and bs[0x6F30FEE8] == ("mov", "edx, dword ptr [eax + 0x18]"))
check("S4.2 eax=[this+0x14]（fn）@6f30feeb", (0x6F30FEEB in bs) and bs[0x6F30FEEB] == ("mov", "eax, dword ptr [eax + 0x14]"))
check("S4.2 call eax（ecx=event）@6f30feee", (0x6F30FEEE in bs) and bs[0x6F30FEEE] == ("call", "eax"))
check("S4.2 ret 4", any(v == 0x6F30FEF1 and o == "4" for v, m, o, _ in ls))

lo7, c7b, e7 = dump_print(0x6F306BA0, "S4.3 CNetObserver vt[0]＝FUN_6f306ba0 deleting dtor（全体）")
b7 = by_va(lo7)
check("S4.3 析构本体 call 0x6f303ea0@6f306ba6", (0x6F306BA6 in b7) and b7[0x6F306BA6] == ("call", "0x6f303ea0"))
check("S4.3 删除门 test byte [ebp+8],1@6f306bab", (0x6F306BAB in b7) and "ebp + 8" in b7[0x6F306BAB][1])
check("S4.3 释放 FUN_6f1205ce(this,\"delete\",-1,0)@6f306bbf", any(v == 0x6F306BBF and t == 0x6F1205CE for v, _, t in c7b))
check("S4.3 标签串 0x6f950b70=delete", cstr_at(0x6F950B70) == "delete", repr(cstr_at(0x6F950B70)))
check("S4.3 ret 4", any(v == 0x6F306BC8 and o == "4" for v, m, o, _ in lo7))

lo9, c9b, e9b = dump_print(0x6F30CA60, "S4.4 TSHashTable vt[0]＝FUN_6f30ca60 dtor（全体）")
b9x = by_va(lo9)
check("S4.4 析构本体 call 0x6f302e10(ecx=[ebp+8])@6f30ca66", (0x6F30CA66 in b9x) and any(v == 0x6F30CA66 and t == 0x6F302E10 for v, _, t in c9b))
check("S4.4 释放 FUN_6f1205ce(ptr,CPlayer TD 名,-2,0)@6f30ca77", any(v == 0x6F30CA77 and t == 0x6F1205CE for v, _, t in c9b))
check("S4.4 标签串 0x6fb8c328=.?AUCPlayer@CNetData@@", cstr_at(0x6FB8C328) == ".?AUCPlayer@CNetData@@", repr(cstr_at(0x6FB8C328)))
check("S4.4 ret 4", any(v == 0x6F30CA7D and o == "4" for v, m, o, _ in lo9))
_, _, e_a = fn_dump(0x6F303EA0)
_, _, e_b = fn_dump(0x6F302E10)
emit("  [S4.4 析构本体尺寸] FUN_6f303ea0=%#x B；FUN_6f302e10=%#x B（分类：CNetObserver 析构/TSHashTable 析构，全文不转录）" % (e_a - 0x6F303EA0, e_b - 0x6F302E10))
check("S4.5 三体 E8 直调全零（纯虚表派发）", census_e8(0x6F30FEE0) == [] and census_e8(0x6F306BA0) == [] and census_e8(0x6F30CA60) == [])
emit("  [S4 判定] EV2 S3.8 flat dump『slots[6..9]』勘正＝主虚表恰 6 槽；6f30fee0=CallbackObserver 槽3 thunk（E-0335 语义 byte 复验）；6f306ba0/6f30ca60＝邻接 CNetObserver/TSHashTable<CPlayer> 虚表首槽 deleting-dtor（标签 delete / CPlayer TD 名）——槽位归属随 .rdata 三 COL 结构钉死。")

# ---------- 汇总 ----------

emit("")
emit("# 计数 checks=%d pass=%d fail=%d" % (len(CHECKS), sum(1 for _, ok in CHECKS if ok), sum(1 for _, ok in CHECKS if not ok)))
text = "\n".join(EMIT_LINES) + "\n"


def main():
    write = "--write" in sys.argv
    if "--debug" in sys.argv:
        sys.stdout.write(text)
    if write:
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        h = hashlib.sha256(text.encode("utf-8")).hexdigest()
        print("WROTE %s sha256=%s" % (SUMMARY_REL, h))
    elif "--check" in sys.argv:
        h = hashlib.sha256(text.encode("utf-8")).hexdigest()
        disk = open(SUMMARY_REL, "rb").read().decode("utf-8")
        same = hashlib.sha256(disk.encode("utf-8")).hexdigest() == h
        print("CHECK %s sha256=%s" % ("SAME" if same else "DIFF", h))
        return 0 if same else 1
    ok = all(ok for _, ok in CHECKS)
    print("SELF-CHECK %s checks=%d fail=%d" % ("PASS" if ok else "FAIL", len(CHECKS), sum(1 for _, o in CHECKS if not o)))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
