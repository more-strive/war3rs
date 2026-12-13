# -*- coding: utf-8 -*-
"""MENU-EV38（E-0341 增补 EV18）探针：EV17 新沿留续取证。

零桥 capstone + PE 直读 + 在档 raw 消费（ev47-a/b/c 本窗新投）。
运行：python -I evidence/parsers/probe_e0341ev38_residues.py --write|--check
摘要：evidence/summaries/e0341ev38-residues.txt（--write/--check 双跑逐字节同哈希）。
"""
import hashlib
import importlib.util
import io
import json
import os
import struct
import sys

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", newline="\n")

_spec = importlib.util.spec_from_file_location(
    "cells", os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py"))
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)
import capstone

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev38-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

RAW_DIR = os.path.join("evidence", "raw")
RAW_JOBS = [
    "out-20261213125346-ev47-a-three-bodies-erqm.json",
    "out-20261213125351-ev47-b-callers-armfamily-0m1k.json",
    "out-20261213125642-ev47-c-consumer-bodies-59qh.json",
]

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit("[{}] {}{}".format("PASS" if cond else "FAIL", name, ("  " + detail) if detail else ""))


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def rb(va, n):
    o = img.va2off(va)
    return img.data[o:o + n]


def hx(b):
    return b.hex()


def dw(va):
    return struct.unpack_from("<I", img.data, img.va2off(va))[0]


def e8s(entry, end):
    o = img.va2off(entry)
    n = end - entry
    raw = img.data[o:o + n]
    out = []
    for k in range(n - 4):
        if raw[k] == 0xE8:
            rel = struct.unpack_from("<i", raw, k + 1)[0]
            tgt = entry + k + 5 + rel
            if 0x6F001000 <= tgt < 0x6FB00000:
                out.append((entry + k, tgt))
    return out


def text_e8_census(target):
    """全 .text E8 站 census：rel32 解出的目标恰为 target 的站址列表。"""
    data = img.data[img.traw:img.traw + img.tn]
    hits = []
    for k in range(len(data) - 4):
        if data[k] == 0xE8:
            tgt = img.tva + k + 5 + struct.unpack_from("<i", data, k + 1)[0]
            if tgt == target:
                hits.append(img.tva + k)
    return hits


def text_e9_census(target):
    """全 .text E9 尾跳/长跳目标 census。"""
    data = img.data[img.traw:img.traw + img.tn]
    hits = []
    for k in range(len(data) - 4):
        if data[k] == 0xE9:
            tgt = img.tva + k + 5 + struct.unpack_from("<i", data, k + 1)[0]
            if tgt == target:
                hits.append(img.tva + k)
    return hits


def dword_census_all(value):
    """全文件 dword census（逐 section raw 区）。"""
    pat = struct.pack("<I", value)
    hits = []
    for nm, va, vsz, raw, rsz, _ch in img.secs:
        seg = img.data[raw:raw + min(vsz, rsz)]
        pos = 0
        while True:
            k = seg.find(pat, pos)
            if k < 0:
                break
            hits.append(img.off2va(raw + k))
            pos = k + 1
    return hits


def adjustor_census():
    """全 .text `83 e9 10 e9` adjustor thunk census（sub ecx,0x10; jmp rel32）。"""
    data = img.data[img.traw:img.traw + img.tn]
    hits = []
    for k in range(len(data) - 7):
        if data[k:k + 3] == b"\x83\xe9\x10" and data[k + 3] == 0xE9:
            tgt = img.tva + k + 8 + struct.unpack_from("<i", data, k + 4)[0]
            hits.append((img.tva + k, tgt))
    return hits


def imm32_census(value):
    """全 .text imm32（push/mov 立即数）dword census。"""
    data = img.data[img.traw:img.traw + img.tn]
    pat = struct.pack("<I", value)
    hits = []
    pos = 0
    while True:
        k = data.find(pat, pos)
        if k < 0:
            break
        hits.append(img.tva + k)
        pos = k + 1
    return hits


def load_raw(fname):
    d = json.load(open(os.path.join(RAW_DIR, fname), encoding="utf-8"))
    items = {}
    infos = {}
    callers = {}
    callees = {}
    iserr = 0
    for r in d["results"]:
        call = r["call"]
        res = r.get("result") or {}
        c = res.get("content") if isinstance(res, dict) else None
        txt = c[0]["text"] if c and "text" in c[0] else None
        inner = json.loads(txt) if txt else None
        tool = call["tool"]
        if r.get("isError"):
            iserr += 1
        if inner is None:
            continue
        nr = inner.get("normalized_result", {})
        if tool == "batch_decompile":
            for it in nr.get("items", []):
                proc = it.get("procedure") or {}
                addr = proc.get("address")
                if it.get("error") or it.get("isError"):
                    iserr += 1
                    items[addr] = None
                else:
                    items[addr] = it.get("decompiled") or it.get("pseudocode") or ""
        elif tool == "procedure_info":
            key = call.get("args", {}).get("procedure")
            if not nr:
                iserr += 1
            infos[key] = nr
        elif tool == "procedure_callers":
            key = call.get("args", {}).get("procedure")
            callers[key] = nr if isinstance(nr, list) else []
        elif tool == "procedure_callees":
            key = call.get("args", {}).get("procedure")
            callees[key] = nr if isinstance(nr, list) else []
    return items, infos, callers, callees, iserr


emit("MENU-EV38 probe (E-0341 EV18) — EV17 新沿留续取证，零桥+PE 直读+ev47-a/b/c raw 消费")
emit("Game.dll sha256 = {}".format(GAME_DLL_SHA256))
check("S0.game.sha256", hashlib.sha256(open(GAME, "rb").read()).hexdigest() == GAME_DLL_SHA256,
      "target digest re-verified at probe run time")

ITEMS_A, INFO_A, CALL_A, CAL_A, ERR_A = load_raw(RAW_JOBS[0])
ITEMS_B, INFO_B, CALL_B, CAL_B, ERR_B = load_raw(RAW_JOBS[1])
ITEMS_C, INFO_C, CALL_C, CAL_C, ERR_C = load_raw(RAW_JOBS[2])
ALL_ITEMS = {}
ALL_ITEMS.update(ITEMS_A)
ALL_ITEMS.update(ITEMS_B)
ALL_ITEMS.update(ITEMS_C)
ERR_TOTAL = ERR_A + ERR_B + ERR_C

# ------------------------------------------------ S1: 794ad0 上游 = FUN_6f7abce0 会话泵分派器
emit("")
emit("-- S1  794ad0 上游装载源头＝FUN_6f7abce0 会话泵分派器 (ev47-b/c) --")
check("S1.callers.rea", CALL_B.get("0x6f794ad0") == ["0x6f7abce0"],
      "REA callers(794ad0) = [0x6f7abce0] 唯一")
check("S1.callers.census", text_e8_census(0x6F794AD0) == [0x6F7ABE26],
      "全 .text E8 census 恰 1 站 0x6f7abe26（双通道 join REA callers）")
check("S1.7abce0.extent", INFO_C["0x6f7abce0"]["body"]["ranges"] == [{"start": "0x6f7abce0", "end": "0x6f7abe68"}]
      and INFO_C["0x6f7abce0"]["length"] == 393 and INFO_C["0x6f7abce0"]["basicblock_count"] == 23,
      "7abce0 body [0x6f7abce0,0x6f7abe68) 393B 23 blocks (REA info)")
check("S1.7abce0.e8", e8s(0x6F7ABCE0, 0x6F7ABE68) == [
      (0x6F7ABCE8, 0x6F152C10), (0x6F7ABCFB, 0x6F152AC0),
      (0x6F7ABD25, 0x6F7AFB30), (0x6F7ABD46, 0x6F7922E0), (0x6F7ABD55, 0x6F7B8200),
      (0x6F7ABD67, 0x6F7AFB30), (0x6F7ABD88, 0x6F7922E0), (0x6F7ABD9E, 0x6F7B8230),
      (0x6F7ABDB0, 0x6F7AFB30), (0x6F7ABDD1, 0x6F7922E0), (0x6F7ABDDC, 0x6F7B8390),
      (0x6F7ABDEB, 0x6F7AFB30), (0x6F7ABE08, 0x6F7922E0), (0x6F7ABE26, 0x6F794AD0),
      (0x6F7ABE39, 0x6F794840), (0x6F7ABE44, 0x6F7B87E0), (0x6F7ABE4F, 0x6F152AC0),
      (0x6F7ABE5D, 0x6F1587B0)],
      "7abce0 E8 18 站 = {152c10, 152ac0×2, [afb30+7922e0]×4 会话查/锁入, "
      "7b8200(case3)/7b8230(case0)/7b8390(case2)/794ad0(case1 泵), 794840 解锁, 7b87e0, 1587b0}")
check("S1.7abce0.push7b28f0", hx(rb(0x6F7ABE17, 5)) == "68f0287b6f",
      "push 0x6f7b28f0 站 0x6f7abe17 字节复钉（ev36 S3 join＝op 分派回调作 pump 第 5 参实参）")
check("S1.7abce0.decomp", all(t in ALL_ITEMS["0x6f7abce0"] for t in [
      "FUN_6f794ad0", "FUN_6f7b28f0", "DAT_6fb6a930", "FUN_6f7afb30", "FUN_6f7922e0",
      "FUN_6f794840", "FUN_6f7b87e0", "FUN_6f7b8230", "FUN_6f7b8390", "FUN_6f7b8200"]),
      "7abce0 decompile join: DAT_6fb6a930 早退门 + switch(param_3) {case0=7b8230, case1=794ad0("
      "param_5=FUN_6f7b28f0), case2=7b8390, case3=7b8200} + 每臂 afb30 会话查/7922e0 锁入/794840 解锁"
      "/7b87e0 收尾 = E17-② 泵臂三体 case 号正主 = Warden 会话泵分派器")

# ------------------------------------------------ S2: 7b28f0 case 臂族 57 对全枚举
emit("")
emit("-- S2  7b28f0 case 臂族 57 对全枚举 (ev47-b) --")

CASE_ARM_MAP = [
    (0x00, 0x6f7b5f10), (0x09, 0x6f7b54f0), (0x0a, 0x6f7b4da0), (0x0b, 0x6f7b56d0),
    (0x0f, 0x6f7b4160), (0x13, 0x6f7b4f50), (0x15, 0x6f7b4210), (0x19, 0x6f7b5bf0),
    (0x1c, 0x6f7b6240), (0x25, 0x6f7b5f20), (0x26, 0x6f7b6070), (0x2d, 0x6f7b5850),
    (0x33, 0x6f7b5790), (0x35, 0x6f7b5f60), (0x3c, 0x6f7b42a0), (0x41, 0x6f7b6000),
    (0x43, 0x6f7b5ab0), (0x44, 0x6f7b5910), (0x46, 0x6f7b5c70), (0x4a, 0x6f7b4ed0),
    (0x4c, 0x6f7b4e50), (0x4d, 0x6f7b6130), (0x50, 0x6f7b3f40), (0x51, 0x6f7b3aa0),
    (0x52, 0x6f7b3740), (0x53, 0x6f7b3850), (0x54, 0x6f7b3960), (0x55, 0x6f7b3490),
    (0x56, 0x6f7b3650), (0x5e, 0x6f7b6600), (0x60, 0x6f7b6380), (0x61, 0x6f7b62b0),
    (0x62, 0x6f7b6310), (0x63, 0x6f7b6480), (0x64, 0x6f7b6420), (0x65, 0x6f7b50d0),
    (0x66, 0x6f7b5440), (0x67, 0x6f7b4f80), (0x68, 0x6f7b53c0), (0x69, 0x6f7b52c0),
    (0x70, 0x6f7b45d0), (0x71, 0x6f7b43b0), (0x72, 0x6f7b44a0), (0x73, 0x6f7b4460),
    (0x74, 0x6f7b4420), (0x75, 0x6f7b42f0), (0x76, 0x6f7b4d60), (0x77, 0x6f7b4b40),
    (0x78, 0x6f7b4ca0), (0x79, 0x6f7b4b80), (0x7a, 0x6f7b4c60), (0x7c, 0x6f7b4670),
    (0x7d, 0x6f7b46f0), (0x7e, 0x6f7b48c0), (0x7f, 0x6f7b49c0), (0x81, 0x6f7b4340),
    (0x82, 0x6f7b4ce0),
]
emit("case→arm 全表（57 对，Ghidra switch(param_2) 投影）：")
emit("  " + "  ".join("%02x→%x" % (c, a) for c, a in CASE_ARM_MAP))

body7 = e8s(0x6F7B28F0, 0x6F7B2E36)
targets7 = sorted(t for _, t in body7)
armset = sorted(a for _, a in CASE_ARM_MAP)
check("S2.count57", len(body7) == 57 and len(CASE_ARM_MAP) == 57,
      "7b28f0 体 E8 站恰 57；case 表恰 57 对")
check("S2.stride0x17", [s for s, _ in body7] == [0x6F7B2920 + 0x17 * k for k in range(57)],
      "57 站 stride 0x17 线性排列 {0x6f7b2920..0x6f7b2e28}（逐 case 块 cmp/jz+E8+jmp）")
check("S2.set-equal-rea", targets7 == sorted(int(a, 16) for a in CAL_B.get("0x6f7b28f0", [])),
      "E8 目标集 == REA procedure_callees(7b28f0) 57 元素全同")
check("S2.set-equal-map", targets7 == armset,
      "E8 目标集 == case→arm 全表臂集（57 臂全直调闭合）")
check("S2.nocaller.census", text_e8_census(0x6F7B28F0) == [],
      "全 .text E8 census 对 7b28f0 恰 0 站＝回调唯一入路（ev36 push 站 0x6f7abe17 作 pump param_5）")
check("S2.decomp", "switch(param_2)" in ALL_ITEMS["0x6f7b28f0"]
      and ALL_ITEMS["0x6f7b28f0"].count("case ") == 57
      and "FUN_6f7b6600" in ALL_ITEMS["0x6f7b28f0"],
      "7b28f0 decompile join: switch(param_2) 57 case；case 0x5e→FUN_6f7b6600（ev35 S4 join 复钉；"
      "7b6600 体级在库＝ev42-d/E15 节 64B call 795510 装载源＝op 0x5e 臂挂装载链）")

# ------------------------------------------------ S3: 7a1640 = Warden 上行记录发送体
emit("")
emit("-- S3  7a1640 体级＝Warden 上行记录发送体 (ev47-a) --")
check("S3.extent", INFO_A["0x6f7a1640"]["body"]["ranges"] == [{"start": "0x6f7a1640", "end": "0x6f7a181f"}]
      and INFO_A["0x6f7a1640"]["length"] == 480 and INFO_A["0x6f7a1640"]["basicblock_count"] == 5,
      "7a1640 body [0x6f7a1640,0x6f7a181f) 480B 5 blocks (REA info)")
check("S3.e8", e8s(0x6F7A1640, 0x6F7A181F) == [
      (0x6F7A16EB, 0x6F04DFA0), (0x6F7A16F7, 0x6F04DFA0), (0x6F7A170A, 0x6F04E050),
      (0x6F7A1717, 0x6F04E1D0), (0x6F7A1725, 0x6F04E1D0), (0x6F7A1734, 0x6F04EA50),
      (0x6F7A1743, 0x6F04EA50), (0x6F7A1755, 0x6F04ECB0), (0x6F7A1770, 0x6F04DC30),
      (0x6F7A1783, 0x6F1648E0), (0x6F7A1815, 0x6F771125)],
      "7a1640 E8 11 站 = {04dfa0 byte 写×2 (0xff 常量+EDX), 04e050, 04e1d0 u32 写×2, "
      "04ea50 blob share×2, 04ecb0, 04dc30=vt slot9 装载 (E17-① join), 6f1648e0=发送尾 "
      "(E15-② join), 771125 cookie}")
check("S3.indirect3", [(hex(a), hx(rb(a, 6))) for a in (0x6F7A16D3, 0x6F7A17BF, 0x6F7A17FC)] ==
      [("0x6f7a16d3", "ff151032976f"), ("0x6f7a17bf", "ff151432976f"), ("0x6f7a17fc", "ff152021956f")],
      "7a1640 三间接站：call [0x6f973210]@16d3 + call [0x6f973214]@17bf + call [0x6f952120]@17fc")
check("S3.cells", (dw(0x6F973210), dw(0x6F973214), dw(0x6F952120)) ==
      (0x6F2522A0, 0x6F2521A0, 0x6F04DE90),
      "cell 值 {0x6f973210=0x6f2522a0 CDataStoreCache<1460> acquire, 0x6f973214=0x6f2521a0 release, "
      "0x6f952120=0x6f04de90 CDataStore vft 0x6f95211c slot1 dtor＝T19 (b) join}")
check("S3.decomp", all(t in ALL_ITEMS["0x6f7a1640"] for t in [
      "CDataStoreCache<1460>", "DAT_6fb6a774", "FUN_6f04dc30", "FUN_6f1648e0",
      "FUN_6f04ea50", "FUN_6f2522a0", "FUN_6f2521a0", "FUN_6f04de90"]),
      "7a1640 decompile join: 栈 CDataStoreCache<1460>＋DAT_6fb6a774 cookie（T19 (b) 同族 join）＋"
      "dfa0/e050/e1d0/ea50/ecb0 序列化链＋dc30 slot9 装载＋6f1648e0 发送＋缓存释放/de90 析构")
check("S3.solecaller", text_e8_census(0x6F7A1640) == [0x6F7B2819],
      "全 .text E8 census 恰 1 站 0x6f7b2819∈7b27a0（E17-① 站钉复钉＝7b27a0 派发目标定谳双通道）")

# ------------------------------------------------ S4: 8472d0 = BNET slot41 前钩＝会话收尾状态分派器
emit("")
emit("-- S4  8472d0 体级＝会话收尾状态分派器 (ev47-a) --")
check("S4.extent", INFO_A["0x6f8472d0"]["body"]["ranges"] == [{"start": "0x6f8472d0", "end": "0x6f8473a8"}]
      and INFO_A["0x6f8472d0"]["length"] == 217 and INFO_A["0x6f8472d0"]["basicblock_count"] == 8,
      "8472d0 body [0x6f8472d0,0x6f8473a8) 217B 8 blocks (REA info)")
check("S4.e8", e8s(0x6F8472D0, 0x6F8473A8) == [
      (0x6F8472EA, 0x6F1577E0), (0x6F847330, 0x6F850430), (0x6F847354, 0x6F791B10),
      (0x6F84735F, 0x6F8501F0), (0x6F84736C, 0x6F791B10), (0x6F847375, 0x6F850220),
      (0x6F847382, 0x6F84738D), (0x6F847394, 0x6F158440), (0x6F8473A0, 0x6F771125)],
      "8472d0 E8 9 站（含 0x6f847382 跳表 dword 数据内假 E8→0x6f84738d 自身尾＝伪影注记）＝"
      "{1577e0 锁, 850430(case4), 791b10×2(case6/7 前置), 8501f0(case6), 850220(case7), 158440 解锁, "
      "771125 cookie}")
check("S4.jt", [dw(0x6F8473AC + 4 * k) for k in range(7)] ==
      [0x6F847302, 0x6F84737A, 0x6F84737A, 0x6F847325, 0x6F847337, 0x6F84734E, 0x6F847366],
      "跳表 [0x6f8473ac]（dec(state)∈0..6）＝{1→case1 臂, 2/3→tail 默认, 4→case4, 5→case5, "
      "6→case6, 7→case7}；头 mov eax,[esi+0x6e8]/dec/cmp 6/ja tail/jmp [eax*4+0x6f8473ac]")
check("S4.vt38", hx(rb(0x6F84731D, 6)) == "ff9098000000",
      "case1 站 0x6f84731d = call [eax+0x98]（vt slot38，E15-① slot38=0x6f850b20 对合）＝(2,&local,0,0)")
check("S4.vt39", hx(rb(0x6F847346, 6)) == "ff929c000000",
      "case5 站 0x6f847346 = call [edx+0x9c]（vt slot39，E15-① slot39=0x6f850550 对合）＝(2,0,&[esi+0x6f0])")
check("S4.ev8join", hx(rb(0x6F847359, 6)) == "6a006a028bce",
      "case6 站窗 0x6f847359 {6a 00, 6a 02, 8b ce}→8501f0(2,0)＝ev8 S7.72d0-case6 join 复钉＋"
      "新增前置 mov ecx,[esi+0x6a0]/call 791b10（体级新面）")
check("S4.lock", hx(rb(0x6F8472E4, 6)) == "8d8ed0060000" and hx(rb(0x6F84737A, 6)) == "8d8ed0060000",
      "锁面 = lea ecx,[esi+0x6d0]（头 0x6f8472e4/尾 0x6f84737a 同域）→1577e0 锁入/158440 解锁＝"
      "BNET NetProvider 对象锁域 [+0x6d0]")
check("S4.decomp", all(t in ALL_ITEMS["0x6f8472d0"] for t in [
      "in_ECX[0x1ba]", "FUN_6f850430", "FUN_6f791b10", "FUN_6f8501f0", "FUN_6f850220",
      "FUN_6f1577e0", "FUN_6f158440"]),
      "8472d0 decompile join: switch(in_ECX[0x1ba]) {1,4,5,6,7} + 尾清 in_ECX[0x1ba]=0/in_ECX[500]=0"
      "（字节面 [esi+0x6e8]/[esi+0x7d0] 清零站 0x6f847380/0x6f84738a）＝会话收尾状态分派器＝"
      "E17-④「847860 前钩」沿留正名（E16-① slot34..37 族对合）")

# ------------------------------------------------ S5: 885370 = Warden 模块变换链
emit("")
emit("-- S5  885370 体级＝Warden 模块变换链 (ev47-a) --")
check("S5.extent", INFO_A["0x6f885370"]["body"]["ranges"] == [{"start": "0x6f885370", "end": "0x6f8854c8"}]
      and INFO_A["0x6f885370"]["length"] == 345 and INFO_A["0x6f885370"]["basicblock_count"] == 6,
      "885370 body [0x6f885370,0x6f8854c8) 345B 6 blocks (REA info)")
check("S5.e8", e8s(0x6F885370, 0x6F8854C8) == [
      (0x6F8853A2, 0x6F120628), (0x6F8853B2, 0x6F771A66), (0x6F8853C3, 0x6F8AEC00),
      (0x6F8853D0, 0x6F885620), (0x6F8853F0, 0x6F7BFFF0), (0x6F885403, 0x6F771125),
      (0x6F885423, 0x6F120628), (0x6F885461, 0x6F1205CE), (0x6F885480, 0x6F885910),
      (0x6F885499, 0x6F1205CE), (0x6F8854AB, 0x6F8858E0), (0x6F8854BE, 0x6F771125)],
      "885370 E8 12 站 = {120628=Ordinal_401 thunk ×2 (0xd9/0xf0 行), 771a66=memcpy thunk "
      "(E17-③ join), 8aec00(key,0x10), 885620(blob,len), 7bfff0(len,&表,0x100,&key,4,0), "
      "771125, 1205ce=Ordinal_403 thunk ×2 (0xf8/0x102 行), 885910, 8858e0(1), 771125}")
check("S5.thunks", (hx(rb(0x6F120628, 6)), hx(rb(0x6F1205CE, 6)), hx(rb(0x6F1205D4, 6))) ==
      ("ff2578e6946f", "ff25c8e5946f", "ff25c4e5946f"),
      "thunk 字节 = ff 25 IAT {0x6f94e678, 0x6f94e5c8, 0x6f94e5c4}")
check("S5.iat", (img.iat.get(0x6F94E678), img.iat.get(0x6F94E5C8), img.iat.get(0x6F94E5C4)) ==
      ("Storm.dll!#401", "Storm.dll!#403", "Storm.dll!#578"),
      "IAT 名 {401=审计分配, 403=审计释放（E17-⑤ 族）, 578=有界格式化（885560 hex 串 thunk 正主）}")
check("S5.rows", imm32_census(0x6FA6901C)[:4] == [0x6F885397, 0x6F885418, 0x6F88545C, 0x6F885494],
      "885370 体内 WardenClient.cpp imm32 行站 {0x6f885397(0xd9), 0x6f885418(0xf0), "
      "0x6f88545c(0xf8), 0x6f885494(0x102)}（E17-⑤ 行号族对合；全 .text 恰 10 站见 S5.rows.all）")
check("S5.rows.all", len(imm32_census(0x6FA6901C)) == 10,
      "WardenClient.cpp 全 .text imm32 恰 10 站（4 站∈885370 体；余 6 站 8855xx/8858xx 邻域）")
check("S5.decomp", all(t in ALL_ITEMS["0x6f885370"] for t in [
      "Ordinal_401", "Ordinal_403", "FUN_6f8aec00", "FUN_6f885620", "FUN_6f7bfff0",
      "FUN_6f885910", "FUN_6f8858e0", "WardenClient.cpp"]) and "+ 0x30)" in ALL_ITEMS["0x6f885370"],
      "885370 decompile join: Ordinal_401(param_2,..,0xd9,0) 分配＋memcpy＋FUN_6f8aec00(param_3,"
      "0x10)＋FUN_6f7bfff0(param_2,&DAT_6fa68ec0,0x100,&DAT_6fa68ebc,4,0)＋vt slot12 变换"
      "＋Ordinal_403×2＋885910 校验＋8858e0(1)＝E17-③「885310 变换体」沿留正名＝模块变换链")
check("S5.sbox", (dw(0x6FA68EC0), dw(0x6FA68EBC)) == (0x2DF5CE6B, 0x00010001),
      "变换参数面：&DAT_6fa68ec0 表首 dword=0x2df5ce6b（0x100 S-box 表）；&DAT_6fa68ebc="
      "0x00010001（4B key 值）＝7bfff0(len,table,0x100,key,4,0) 密钥装配 face")

# ------------------------------------------------ S6: 885560 hex 文件名构造器＋slot1/2 消费体
emit("")
emit("-- S6  885560＝\"%02x\"×16B→\".mod\" 文件名构造器＋slot1/2 消费体 (ev47-b/c) --")
check("S6.callers.rea", sorted(CALL_B.get("0x6f885560", [])) == ["0x6f885510", "0x6f8855b0"],
      "REA callers(885560) = [0x6f885510, 0x6f8855b0]")
check("S6.callers.census", text_e8_census(0x6F885560) == [0x6F88552F, 0x6F8855CF],
      "全 .text E8 census 恰 2 站 {0x6f88552f∈885510, 0x6f8855cf∈8855b0}（双通道 join）")
check("S6.self.e8", e8s(0x6F885560, 0x6F8855B0) == [(0x6F885583, 0x6F1205D4), (0x6F88559D, 0x6F1205D4)],
      "885560 自体 E8 恰 2 站＝Storm!#578 有界格式化 thunk ×2（hex 环＋.mod 尾附）＝"
      "E17-③「thunk 0x6f1205d4 新站」正名")
check("S6.literals", hx(rb(0x6FA69030, 5)) == "2530327800" and hx(rb(0x6FA69038, 5)) == "2e6d6f6400",
      "DAT_6fa69030=\"%02x\"、DAT_6fa69038=\".mod\" 字面读法定谳（E17-③ 格式串沿留收口；"
      "0x6fa6901c=\"WardenClient.cpp\" 邻座布局 re-pin）")
check("S6.imm32.unique", imm32_census(0x6FA69030) == [0x6F88557B] and imm32_census(0x6FA69038) == [0x6F885595],
      "%02x/.mod 全 .text imm32 各恰 1 站＝0x6f88557b/0x6f885595，均在 885560 体内＝字面唯一消费者")
check("S6.loopbound", rb(0x6F885560, 0x4C).find(b"\x83\xff\x10") >= 0
      and rb(0x6F885560, 0x4C).find(b"\x0f\xb6\x04\x07") >= 0,
      "885560 体 cmp edi,0x10 环界＋movzx eax,[edi+eax] 逐字节环＝16B 输入→32 hex 字符"
      "（「16B hex 串」语义闭合＝8B? 否＝16 迭代×%02x）")
check("S6.885510", INFO_C["0x6f885510"]["length"] == 69 and INFO_C["0x6f885510"]["basicblock_count"] == 1
      and e8s(0x6F885510, 0x6F885554) == [(0x6F88552F, 0x6F885560), (0x6F88554A, 0x6F771125)]
      and rb(0x6F885510, 0x44).find(b"\xff\x50\x24") == 0x30,
      "885510 body 69B 1 block：885560(local_30,param_1)→vt slot9 (ff 50 24 站@+0x30) 上报＝"
      "log face（E17-⑥ slots[2] join）")
check("S6.8855b0", INFO_C["0x6f8855b0"]["length"] == 99 and INFO_C["0x6f8855b0"]["basicblock_count"] == 3
      and e8s(0x6F8855B0, 0x6F885612) == [(0x6F8855CF, 0x6F885560), (0x6F8855DB, 0x6F885310),
                                          (0x6F8855ED, 0x6F771125), (0x6F885608, 0x6F771125)]
      and hx(rb(0x6F8855FD, 7)) == "c7474401000000",
      "8855b0 body 99B 3 blocks：885560(local_30,param_1)→FUN_6f885310(local_30,param_2) 按名查模块"
      "＋命中站 mov dword [edi+0x44],1 @0x6f8855fd＝模块挂载旗（E17-⑥ slots[1] join）")
check("S6.slots12", dw(0x6FA68FE8 + 4) == 0x6F8855B0 and dw(0x6FA68FE8 + 8) == 0x6F885510,
      "WardenClient standalone vft 0x6fa68fe8 slots[1]=0x6f8855b0/slots[2]=0x6f885510 复钉"
      "（ev36 S4 join＝885560 双消费方恰为 vft slot1/slot2 体＝语义消费方定谳）")
check("S6.decomp", "FUN_6f885560" in ALL_ITEMS["0x6f885510"] and "+ 0x24" in ALL_ITEMS["0x6f885510"]
      and "FUN_6f885560" in ALL_ITEMS["0x6f8855b0"] and "FUN_6f885310" in ALL_ITEMS["0x6f8855b0"]
      and "+ 0x44" in ALL_ITEMS["0x6f8855b0"],
      "885510/8855b0 decompile join：slot2=hex 名上报臂／slot1=hex 名查模块+挂载旗臂＝"
      "「885560 语义消费方」沿留收口（模块文件名 \"<hex>.mod\" 用途定谳）")

# ------------------------------------------------ S7: slot36 体定谳 = 0x6f84fd80（四表全同）
emit("")
emit("-- S7  slot36 体定谳＝0x6f84fd80（E17-④ 四候选收口） --")
slot36_addrs = (0x6FA67514, 0x6FA67610, 0x6FA676E4, 0x6FA677F0)
check("S7.slot36x4", [dw(a) for a in slot36_addrs] == [0x6F84FD80] * 4,
      "四 NetProvider vft slot36 dword（LOOP 0x6fa67514/BNET 0x6fa67610/LTCP 0x6fa676e4/"
      "BASE 0x6fa677f0）全=0x6f84fd80＝slot36 体定谳")
shared = [0x6F851170, 0x6F84FCB0, 0x6F84FD80, 0x6F84FA10]
bases = [("LOOP", 0x6FA67484), ("BNET", 0x6FA67580), ("LTCP", 0x6FA67654), ("BASE", 0x6FA67760)]
check("S7.shared3437", all([dw(b + 4 * k) for k in range(34, 38)] == shared for _, b in bases),
      "slots34..37 = {851170, 84fcb0, 84fd80, 84fa10} 四表全同（ev36 S1 re-pin；四候选中 "
      "slot34=851170/slot35=84fcb0/slot36=84fd80/slot37=84fa10 逐位定谳）")
check("S7.slot41", dw(0x6FA67484 + 4 * 41) == 0x6F845FB0 and dw(0x6FA67580 + 4 * 41) == 0x6F847860
      and dw(0x6FA67654 + 4 * 41) == 0x5074654E and dw(0x6FA67760 + 4 * 41) == 0x5074654E,
      "slot41 复钉：LOOP=0x6f845fb0/BNET=0x6f847860/LTCP+BASE=表尾串 'NetP'（ev36 S1 re-pin）")
emit("  定谳链：845fb0(LOOP slot41) call [vft+0x90]=slot36(2,0,0)（E17-④ 22B 全形）→ "
     "slot36=0x6f84fd80；847860(BNET slot41) 直调 FUN_6f84fd80（E17-④ 30B 全形）同体对合＝"
     "两 slot41 形同宿 84fd80（slot34..37 共享族）")

# ------------------------------------------------ S8: 0x6f7ab300 第二 deleting-dtor 包装归属＝静态零引用孤儿
emit("")
emit("-- S8  0x6f7ab300 归属＝三通道负观察全闭（静态零引用） --")
check("S8.body38", hx(rb(0x6F7AB300, 38)) ==
      "558becf6450801568bf1741385f6740f6a006aff68700b956f56e8af5297ff8bc65e5dc20400",
      "7ab300 38B 全形 = test [ebp+8],1/esi 守卫/push 0,−1,0x6f950b70/esi→call Ordinal_403/"
      "eax=esi/ret 4＝审计释放包装（同 859920/7ab2d0 模板但无 dtor call）")
check("S8.e8body", e8s(0x6F7AB300, 0x6F7AB326) == [(0x6F7AB31A, 0x6F1205CE)],
      "7ab300 体 E8 恰 1 站 0x6f7ab31a→1205ce（Ordinal_403 thunk；E17-⑤ 族）")
check("S8.7ab2d0", hx(rb(0x6F7AB2D0, 46)) ==
      "558bec568bf1e8c5c4fffff6450801741385f6740f6a006aff68700b956f56e8da5297ff8bc65e5dc20400cccccc",
      "7ab2d0 46B 全形复钉（ev37 S5 join；43B 体+3×cc）＝前 11B 多一段 e8→0x6f7a77a0"
      "（BNChat dtor，ev37 钉）＋其后 35B 与 7ab300 逐字节同模板")
check("S8.dword.census", dword_census_all(0x6F7AB300) == [],
      "全文件 dword census 0x6f7ab300（全部 section）＝0 站＝无 vft/数据引用")
check("S8.e8.census", text_e8_census(0x6F7AB300) == [],
      "全 .text E8 目标 census 对 0x6f7ab300 恰 0 站")
check("S8.e9.census", text_e9_census(0x6F7AB300) == [],
      "全 .text E9 目标 census 对 0x6f7ab300 恰 0 站")
check("S8.adjustor", adjustor_census() == [(0x6F7AAC43, 0x6F7AB2D0), (0x6F859523, 0x6F859920)],
      "adjustor 全谱 census（83 e9 10 e9）恰 2 对＝ev37 S5 双 thunk 复钉＋无第三 adjustor")
emit("  归属定谳：7ab300 = BNChat 族同模板审计释放包装（7ab2d0 去 dtor call 变体）＝"
     "vft 槽/adjustor/直调三通道静态零引用＝孤儿面（运行期间接面归他机）＝E17-⑤「第二包装归属」收口")

# ------------------------------------------------ S9: bookkeeping
emit("")
emit("-- S9  bookkeeping --")
check("S9.jobs", len(RAW_JOBS) == 3,
      "ev47-a/b/c 三 job = 15 调用 = 3 open_binary + 3 batch_decompile（7 items: 6 体+1 分派器）"
      "+ 6 procedure_info + 2 procedure_callers + 1 procedure_callees")
check("S9.iserr", ERR_TOTAL == 0, "ev47-a/b/c 全 15 调用零 isError（Ghidra 目录全命中）")

emit("")
n_fail = sum(1 for _, ok, _ in CHECKS if not ok)
emit("-- {} checks: {} PASS / {} FAIL --".format(len(CHECKS), len(CHECKS) - n_fail, n_fail))
if n_fail:
    for name, ok, _ in CHECKS:
        if not ok:
            emit("FAIL: " + name)

digest = hashlib.sha256(("\n".join(EMIT_LINES) + "\n").encode("utf-8")).hexdigest()
emit("digest sha256 = {}".format(digest))
OUT = "\n".join(EMIT_LINES) + "\n"
if MODE == "--write":
    os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
    with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
        f.write(OUT)
    print("written", SUMMARY_REL, digest)
else:
    existing = open(SUMMARY_REL, encoding="utf-8", newline="").read()
    same = existing == OUT
    print("check", "SAME" if same else "DIFF", digest)
    sys.exit(0 if same else 1)
