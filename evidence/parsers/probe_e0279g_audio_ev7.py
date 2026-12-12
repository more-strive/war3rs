#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0279g 主探针（AUDIO-EV7 纯取证窗 2026-12-12，REA 共享热桥四 job raw 定点提取）：
SM 注册/注销原语自身语义＋SM callee 语义面八体＋X dword 常量槽四通道定谳。
  ① 注册原语 FUN_6f179ce0（53B）/注销原语 FUN_6f179e60（100B）/写表体 FUN_6f179d50（259B）体级：
     注册键＝STORM.DLL::Ordinal_580(名串,0,0,0) 64 位哈希高^低（thunk 0x6f819136 6B JMP [0x6f94e630]）；
     注册原语压 9 参调 thunk 借其 stdcall 清参弹出前 4 参（名串+3 零），残 5 参＋哈希二元组转传写表体；
     节点域装填全谱 {+0 键, +0x18/+0x30 哈希低, +0x1c/+0x34 哈希高, +0x20 旗, +0x24 X 槽内容拷贝,
     +0x28/+0x2c 参数域拷贝(SM 站 0=空), +0x38 名串指针, +0x3c "General" 标签, +0x40 回调}；
     重复注册＝同键 GetOrAdd 命中旧节点全域覆写；注销＝全链遍历按 [节点+0x40]==ECX 匹配逐节点
     （第二表清理 FUN_6f179980→主表双链摘除 FUN_6f17a2a0→虚调 [主表 vt+0] 节点释放）；
     未注册注销＝零命中零操作静默返。
  ② SM callee 语义面七体（6f33c300/6f33bb90/6f33a6d0/6f33d9d0/6f179f20/6f33ccd0/6f33afa0）＋
     在档零重证两件（6f144e30=E-0129 事实⑤；6f145160=增补⑬）＋补体 FUN_6f1451b0（128B 通道音量体）。
  ③ X 槽四通道定谳（注册站字节/写表体装填/分发参数解析消费/xrefs 全普查）：
     +0x24＝X 槽内容值快拷贝（旗×4B memcpy），由分发参数解析体 FUN_6f78a8c0 以 (+0x20 旗, +0x24/28/2c)
     为说明消费；0x6f989c30=4/0x6f989c34=3 零引用＝非 X 槽消费面（数据带残留）。
钉值纪律：全部期望值机械引用 REA raw normalized_result（先跑后钉）；哈希门 Game.dll e04d1716…。
raw 四件（jobs=audio-ev7a/ev7b/ev7c/ev7d/ev7e 五件）：
  out-20261212005658-audio-ev7a-regunreg-prims-0lpp.json
  out-20261212005704-audio-ev7b-sm-callees-71ut.json
  out-20261212005709-audio-ev7c-xslots-pyif.json
  out-20261212010203-audio-ev7d-dispatch-chain-r0e1.json
  out-20261212010659-audio-ev7e-abi-closure-ua6q.json
用法：python -I probe_e0279g_audio_ev7.py [--write]
摘要：evidence/summaries/e0279g-audio-ev7.txt（--write；自检全过才写；无时间戳/无环境值，双跑同 sha256）。
"""
import hashlib
import json
import os
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0279g-audio-ev7.txt")
out = []
CHECKS = []

RAWS = [
    "out-20261212005658-audio-ev7a-regunreg-prims-0lpp.json",
    "out-20261212005704-audio-ev7b-sm-callees-71ut.json",
    "out-20261212005709-audio-ev7c-xslots-pyif.json",
    "out-20261212010203-audio-ev7d-dispatch-chain-r0e1.json",
    "out-20261212010659-audio-ev7e-abi-closure-ua6q.json",
]
RAW_SHA = {
    "out-20261212005658-audio-ev7a-regunreg-prims-0lpp.json":
        "bae7d1ebe2e9218fc67f10fce3b145deda5fe079d6219fd459f19715e3fa5d3a",
    "out-20261212005704-audio-ev7b-sm-callees-71ut.json":
        "033450ed3bda67503dcd3d97d66651ff22844b7e6f9bb41bf558e3d224237f73",
    "out-20261212005709-audio-ev7c-xslots-pyif.json":
        "b7c4b86d7fe2bbdfb5bbed861c8f92bb8d6a0fe99086c59507b381fd36723b0e",
    "out-20261212010203-audio-ev7d-dispatch-chain-r0e1.json":
        "5f9c4802821b31ee2f9d0b79109b6c0f63c555cc073cb376eb307b49a3570bdf",
    "out-20261212010659-audio-ev7e-abi-closure-ua6q.json":
        "530bd8b33bc120a88f2981a185a524020a545276bf351ede0bf85c48a437ff92",
}

# (job文件, 结果序号, 工具名, 期望地址)
RAW_INDEX = {
    ("a", 0): "info 6f179ce0", ("a", 1): "pc 6f179ce0", ("a", 2): "asm 6f179ce0",
    ("a", 3): "callers 6f179ce0", ("a", 4): "callees 6f179ce0",
    ("a", 5): "info 6f179e60", ("a", 6): "pc 6f179e60", ("a", 7): "asm 6f179e60",
    ("a", 8): "callers 6f179e60", ("a", 9): "callees 6f179e60",
    ("a", 10): "info 6f179d50", ("a", 11): "pc 6f179d50", ("a", 12): "asm 6f179d50",
    ("a", 13): "callers 6f179d50", ("a", 14): "callees 6f179d50",
    ("b", 0): "info 6f33c300", ("b", 1): "pc 6f33c300", ("b", 2): "asm 6f33c300",
    ("b", 3): "callers 6f33c300", ("b", 4): "callees 6f33c300",
    ("b", 5): "info 6f33bb90", ("b", 6): "pc 6f33bb90", ("b", 7): "asm 6f33bb90",
    ("b", 8): "callers 6f33bb90", ("b", 9): "callees 6f33bb90",
    ("b", 10): "info 6f33a6d0", ("b", 11): "pc 6f33a6d0", ("b", 12): "asm 6f33a6d0",
    ("b", 13): "callers 6f33a6d0", ("b", 14): "callees 6f33a6d0",
    ("b", 15): "info 6f33d9d0", ("b", 16): "pc 6f33d9d0", ("b", 17): "asm 6f33d9d0",
    ("b", 18): "callers 6f33d9d0", ("b", 19): "callees 6f33d9d0",
    ("b", 20): "info 6f179f20", ("b", 21): "pc 6f179f20", ("b", 22): "asm 6f179f20",
    ("b", 23): "callers 6f179f20", ("b", 24): "callees 6f179f20",
    ("b", 25): "info 6f33ccd0", ("b", 26): "pc 6f33ccd0", ("b", 27): "asm 6f33ccd0",
    ("b", 28): "callers 6f33ccd0", ("b", 29): "callees 6f33ccd0",
    ("b", 30): "info 6f33afa0", ("b", 31): "pc 6f33afa0", ("b", 32): "asm 6f33afa0",
    ("b", 33): "callers 6f33afa0", ("b", 34): "callees 6f33afa0",
    ("c", 0): "rb 0x6f989c24x40", ("c", 1): "xr 0x6f989c24", ("c", 2): "xr 0x6f989c28",
    ("c", 3): "xr 0x6f989c2c", ("c", 4): "xr 0x6f989c30", ("c", 5): "xr 0x6f989c34",
    ("c", 6): "xr 0x6f989c38", ("c", 7): "rb 0x6f989c20x8",
    ("d", 0): "rb 0x6f33a050x96", ("d", 1): "rb 0x6f33a130x96",
    ("d", 2): "info 6f1772e0", ("d", 3): "pc 6f1772e0", ("d", 4): "asm 6f1772e0",
    ("d", 5): "info 6f178730", ("d", 6): "pc 6f178730", ("d", 7): "asm 6f178730",
    ("d", 8): "info 6f179980", ("d", 9): "pc 6f179980", ("d", 10): "asm 6f179980",
    ("d", 11): "info 6f17a2a0", ("d", 12): "pc 6f17a2a0", ("d", 13): "asm 6f17a2a0",
    ("d", 14): "info 6f1451b0", ("d", 15): "pc 6f1451b0", ("d", 16): "asm 6f1451b0",
    ("e", 0): "info 6f819136", ("e", 1): "asm 6f819136",
    ("e", 2): "info 6f179230", ("e", 3): "pc 6f179230", ("e", 4): "asm 6f179230",
    ("e", 5): "info 6f178cb0", ("e", 6): "pc 6f178cb0", ("e", 7): "asm 6f178cb0",
    ("e", 8): "info 6f177160", ("e", 9): "pc 6f177160", ("e", 10): "asm 6f177160",
}

DATA = {}  # key=(job,index) -> (tool, args, nr)


def load_raw():
    for fname in RAWS:
        tag = fname.split("-")[3][-1]  # audio-ev7a -> 'a'
        p = os.path.join(ROOT, "evidence", "raw", fname)
        doc = json.loads(open(p, encoding="utf-8").read())
        for i, res in enumerate(doc["results"]):
            inner = json.loads(res["result"]["content"][0]["text"])
            DATA[(tag, i)] = (res["call"]["tool"], res["call"]["args"],
                              inner.get("normalized_result"))


def w(s=""):
    out.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    if not cond:
        print("FAIL: %s %s" % (name, str(detail)[:400]))


def nr(tag, idx):
    return DATA[(tag, idx)][2]


def body_range(info):
    b = info["body"]["ranges"][0]
    return b["start"], b["end"], info["body"]["total_bytes"]


# ── 期望钉值（机械观测，先跑后钉）──────────────────────────────────────────
BODIES = {  # addr -> (start, end, bytes, blocks)
    0x6F179CE0: ("0x6f179ce0", "0x6f179d14", 53, 1),
    0x6F179E60: ("0x6f179e60", "0x6f179ec3", 100, 8),
    0x6F179D50: ("0x6f179d50", "0x6f179e52", 259, 10),
    0x6F33C300: ("0x6f33c300", "0x6f33c30a", 11, 1),
    0x6F33BB90: ("0x6f33bb90", "0x6f33bc15", 134, 10),
    0x6F33A6D0: ("0x6f33a6d0", "0x6f33a6ea", 27, 1),
    0x6F33D9D0: ("0x6f33d9d0", "0x6f33d9dc", 13, 1),
    0x6F179F20: ("0x6f179f20", "0x6f179f20", 1, 1),
    0x6F33CCD0: ("0x6f33ccd0", "0x6f33cce6", 23, 1),
    0x6F33AFA0: ("0x6f33afa0", "0x6f33b041", 162, 7),
    0x6F1772E0: ("0x6f1772e0", "0x6f177334", 85, 1),
    0x6F178730: ("0x6f178730", "0x6f1787cb", 156, 13),
    0x6F179980: ("0x6f179980", "0x6f1799d1", 82, 3),
    0x6F17A2A0: ("0x6f17a2a0", "0x6f17a318", 121, 12),
    0x6F1451B0: ("0x6f1451b0", "0x6f14522f", 128, 12),
    0x6F179230: ("0x6f179230", "0x6f1793ac", 381, 12),
    0x6F178CB0: ("0x6f178cb0", "0x6f178cc8", 25, 1),
    0x6F177160: ("0x6f177160", "0x6f1771b3", 84, 6),
    0x6F819136: ("0x6f819136", "0x6f81913b", 6, 1),
}
INFO_JOB = {
    0x6F179CE0: ("a", 0), 0x6F179E60: ("a", 5), 0x6F179D50: ("a", 10),
    0x6F33C300: ("b", 0), 0x6F33BB90: ("b", 5), 0x6F33A6D0: ("b", 10),
    0x6F33D9D0: ("b", 15), 0x6F179F20: ("b", 20), 0x6F33CCD0: ("b", 25),
    0x6F33AFA0: ("b", 30), 0x6F1772E0: ("d", 2), 0x6F178730: ("d", 5),
    0x6F179980: ("d", 8), 0x6F17A2A0: ("d", 11), 0x6F1451B0: ("d", 14),
    0x6F179230: ("e", 2), 0x6F178CB0: ("e", 5), 0x6F177160: ("e", 8),
    0x6F819136: ("e", 0),
}
PC_JOB = {
    0x6F179CE0: ("a", 1), 0x6F179E60: ("a", 6), 0x6F179D50: ("a", 11),
    0x6F33C300: ("b", 1), 0x6F33BB90: ("b", 6), 0x6F33A6D0: ("b", 11),
    0x6F33D9D0: ("b", 16), 0x6F179F20: ("b", 21), 0x6F33CCD0: ("b", 26),
    0x6F33AFA0: ("b", 31), 0x6F1772E0: ("d", 3), 0x6F178730: ("d", 6),
    0x6F179980: ("d", 9), 0x6F17A2A0: ("d", 12), 0x6F1451B0: ("d", 15),
    0x6F179230: ("e", 3), 0x6F178CB0: ("e", 6), 0x6F177160: ("e", 9),
}
ASM_JOB = {
    0x6F179CE0: ("a", 2), 0x6F179E60: ("a", 7), 0x6F179D50: ("a", 12),
    0x6F33C300: ("b", 2), 0x6F33BB90: ("b", 7), 0x6F33A6D0: ("b", 12),
    0x6F33D9D0: ("b", 17), 0x6F179F20: ("b", 22), 0x6F33CCD0: ("b", 27),
    0x6F33AFA0: ("b", 32), 0x6F1772E0: ("d", 4), 0x6F178730: ("d", 7),
    0x6F179980: ("d", 10), 0x6F17A2A0: ("d", 13), 0x6F1451B0: ("d", 16),
    0x6F179230: ("e", 4), 0x6F178CB0: ("e", 7), 0x6F177160: ("e", 10),
    0x6F819136: ("e", 1),
}
CALLERS = {
    0x6F179CE0: ["0x6f339df0", "0x6f35d2d0", "0x6f707f00", "0x6f736280",
                 "0x6f743aa0", "0x6f743ae0"],
    0x6F179E60: ["0x6f33d380", "0x6f35e0c0", "0x6f35e0f0", "0x6f35e110",
                 "0x6f35e130", "0x6f35e150", "0x6f35e170", "0x6f35e190",
                 "0x6f35e1a0", "0x6f35e1c0", "0x6f35e1e0", "0x6f35e1f0",
                 "0x6f35e220", "0x6f35e240", "0x6f35e260", "0x6f35e280",
                 "0x6f35e290", "0x6f35e2b0", "0x6f35e2e0", "0x6f35e300",
                 "0x6f7078a0", "0x6f73ec20", "0x6f743e50"],
    0x6F179D50: ["0x6f179ce0", "0x6f179d20"],
    0x6F33C300: [],
    0x6F33BB90: ["0x6f1f1e30", "0x6f1f1e50", "0x6f320950"],
    0x6F33A6D0: ["0x6f320900"],
    0x6F33D9D0: ["0x6f1c1f20"],
    0x6F179F20: ["0x6f320990", "0x6f707c00", "0x6f70a6c0", "0x6f743210"],
    0x6F33CCD0: ["0x6f320880"],
    0x6F33AFA0: ["0x6f0280e0", "0x6f1f15b0", "0x6f3208e0"],
}
CALLER_JOB = {
    0x6F179CE0: ("a", 3), 0x6F179E60: ("a", 8), 0x6F179D50: ("a", 13),
    0x6F33C300: ("b", 3), 0x6F33BB90: ("b", 8), 0x6F33A6D0: ("b", 13),
    0x6F33D9D0: ("b", 18), 0x6F179F20: ("b", 23), 0x6F33CCD0: ("b", 28),
    0x6F33AFA0: ("b", 33),
}
CALLEES = {
    0x6F179CE0: ["0x6f179d50", "0x6f819136"],
    0x6F179E60: ["0x6f179980", "0x6f17a2a0"],
    0x6F179D50: ["0x6f120628", "0x6f177160", "0x6f178730", "0x6f771a66"],
    0x6F33C300: ["0x6f32fb20"],
    0x6F33BB90: ["0x6f339670", "0x6f339be0", "0x6f33a300", "0x6f33ba00",
                 "0x6f33d2a0", "0x6f33d940"],
    0x6F33A6D0: ["0x6f18cab0", "0x6f32f420"],
    0x6F33D9D0: ["0x6f32b530"],
    0x6F179F20: [],
    0x6F33CCD0: ["0x6f1451b0"],
    0x6F33AFA0: ["0x6f057d50", "0x6f120634", "0x6f154d30", "0x6f31f1b0",
                 "0x6f332c00"],
}
CALLEE_JOB = {
    0x6F179CE0: ("a", 4), 0x6F179E60: ("a", 9), 0x6F179D50: ("a", 14),
    0x6F33C300: ("b", 4), 0x6F33BB90: ("b", 9), 0x6F33A6D0: ("b", 14),
    0x6F33D9D0: ("b", 19), 0x6F179F20: ("b", 24), 0x6F33CCD0: ("b", 29),
    0x6F33AFA0: ("b", 34),
}
RB_SITE = ("c", 0)
RB_PRE = ("c", 7)
RB_BAND0 = ("d", 0)
RB_BAND1 = ("d", 1)
BAND0_HEX = ("006a0033d2b93c9c986fe881fce3ff6a006a00682009326f6a0068249c986f"
             "ba01000000b9489c986fe862fce3ff6a006a00685009326f6a0068249c986f"
             "ba01000000b94c9c986fe843fce3ff6a006a00680009326f6a0068249c986f"
             "ba0100")
BAND1_HEX = ("e3ff6a006a0068e008326f6a0068249c986fba01000000b99c9c986fe88ff"
             "be3ff6a006a00689009326f6a0068289c986fba01000000b9ac9c986fe870f"
             "be3ff6a006a00686008326f6a0068389c986fba01000000b9b89c986fe851f"
             "be3ff51")
SLOT_HEX40 = ("080000000300000003000000040000000300000004000000534d52656c6f"
              "61640000000070730000")
SLOT_PRE_HEX8 = "0000000008000000"
XREFS = {
    0x6F989C24: ["0x6f33a06a", "0x6f33a089", "0x6f33a0a8", "0x6f33a13d"],
    0x6F989C28: ["0x6f33a0e0", "0x6f33a0ff", "0x6f33a15c"],
    0x6F989C2C: ["0x6f33a11e"],
    0x6F989C30: [],
    0x6F989C34: [],
    0x6F989C38: ["0x6f33a17b"],
}
XREF_JOB = {0x6F989C24: ("c", 1), 0x6F989C28: ("c", 2), 0x6F989C2C: ("c", 3),
            0x6F989C30: ("c", 4), 0x6F989C34: ("c", 5), 0x6F989C38: ("c", 6)}
# 注册站字节机械解码（站址 -> (名串址, 旗, X 槽, 回调)）——引用站内解码，ev7d 带核
SITES_DECODE = [
    (0x6F33A05A, 0x6F989C3C, 0, 0, 0x6F320970),          # SMReload（压参带在 0x6f33a050 前）
    (0x6F33A079, 0x6F989C48, 1, 0x6F989C24, 0x6F320920),  # ps
    (0x6F33A098, 0x6F989C4C, 1, 0x6F989C24, 0x6F320950),  # ptm
    (0x6F33A0B7, 0x6F989C50, 1, 0x6F989C24, 0x6F320900),  # SMLoadCustomSLK
    (0x6F33A0D0, 0x6F989C60, 0, 0, 0x6F320980),           # SMUnloadCustomSLK
    (0x6F33A0EF, 0x6F989C74, 1, 0x6F989C28, 0x6F3208C0),  # SMEnable
    (0x6F33A10E, 0x6F989C80, 1, 0x6F989C28, 0x6F3208A0),  # SMDisable
    (0x6F33A12D, 0x6F989C8C, 2, 0x6F989C2C, 0x6F320880),  # ChannelVolume
    (0x6F33A14C, 0x6F989C9C, 1, 0x6F989C24, 0x6F3208E0),  # SMEnvironment
    (0x6F33A16B, 0x6F989CAC, 1, 0x6F989C28, 0x6F320990),  # SMVerbose
    (0x6F33A18A, 0x6F989CB8, 1, 0x6F989C38, 0x6F320860),  # SM3DVolumeScale
]
X_VALUES = {0x6F989C24: 8, 0x6F989C28: 3, 0x6F989C2C: 3,
            0x6F989C30: 4, 0x6F989C34: 3, 0x6F989C38: 4}


def digest_gate():
    for fname, sha in RAW_SHA.items():
        p = os.path.join(ROOT, "evidence", "raw", fname)
        real = hashlib.sha256(open(p, "rb").read()).hexdigest()
        check("g0:raw-sha %s" % fname[4:26], real == sha, real)


def verify_bodies():
    for addr, (s, e, nb, blocks) in BODIES.items():
        tag, idx = INFO_JOB[addr]
        info = nr(tag, idx)
        check("g1:info-exist %x" % addr, isinstance(info, dict))
        st, en, tot = body_range(info)
        check("g1:body %x" % addr, (st, en, tot) == (s, e, nb),
              "%s %s %s" % (st, en, tot))
        check("g1:blocks %x" % addr, info["basicblock_count"] == blocks,
              info["basicblock_count"])
    check("g1:thunk-name", nr("e", 0)["name"] == "STORM.DLL::Ordinal_580",
          nr("e", 0)["name"])
    check("g1:thunk-target",
          nr("e", 0)["classification"]["thunk_target"] == "EXTERNAL:0xc1",
          nr("e", 0)["classification"]["thunk_target"])


def verify_asm_pins():
    asm_expect = {
        0x6F179CE0: ["PUSH dword ptr [EBP + 0x18]", "MOV EDI, ECX", "MOV ESI, EDX",
                     "PUSH 0x0", "PUSH EDI", "CALL 0x6f819136", "PUSH EDX",
                     "PUSH EAX", "MOV EDX, ESI", "MOV ECX, EDI",
                     "CALL 0x6f179d50", "RET 0x14"],
        0x6F179E60: ["MOV ESI, dword ptr [0x6fbe3c98]", "MOV EBX, ECX",
                     "CMP dword ptr [ESI + 0x40], EBX", "CALL 0x6f179980",
                     "MOV ECX, 0x6fbe3c8c", "CALL 0x6f17a2a0",
                     "CALL dword ptr [EAX]", "RET"],
        0x6F179D50: ["CALL 0x6f178730", "MOV dword ptr [EDI], ESI",
                     "MOV dword ptr [EDI + 0x18], ECX",
                     "MOV dword ptr [EDI + 0x1c], EAX",
                     "MOV dword ptr [EDI + 0x20], EBX",
                     "MOV dword ptr [EDI + 0x30], ECX",
                     "MOV dword ptr [EDI + 0x34], EAX",
                     "MOV dword ptr [EDI + 0x38], ESI",
                     "MOV EDX, 0x6f964414", "MOV dword ptr [EDI + 0x3c], EDX",
                     "CALL 0x6f177160", "CALL 0x6f120628", "PUSH 0x49e",
                     "MOV dword ptr [EDI + 0x24], EAX", "PUSH 0x4a6",
                     "MOV dword ptr [EDI + 0x28], EAX", "PUSH 0x4ae",
                     "MOV dword ptr [EDI + 0x2c], EAX",
                     "MOV dword ptr [EDI + 0x40], EAX", "RET 0x1c"],
        0x6F33C300: ["MOV ECX, dword ptr [0x6fb69490]", "JMP 0x6f32fb20"],
        0x6F33BB90: ["TEST EDI, EDI", "MOV ECX, dword ptr [0x6fbe5b60]",
                     "CALL 0x6f33d940", "CALL 0x6f33a300",
                     "MOV dword ptr [0x6fbe5b60], 0x0",
                     "TEST byte ptr [0x6fb694a4], 0x8", "PUSH 0x6f950d90",
                     "PUSH 0x21", "PUSH 0xa", "PUSH 0x7f", "CALL 0x6f339670",
                     "MOV [0x6fbe5b60], EAX", "CALL 0x6f33ba00",
                     "CALL 0x6f33d2a0", "CALL 0x6f339be0"],
        0x6F33A6D0: ["MOV ESI, EDX",
                     "CMOVZ ESI, dword ptr [0x6fb69490]",
                     "CALL 0x6f32f420", "JMP 0x6f18cab0"],
        0x6F33D9D0: ["PUSH 0x0", "MOV ECX, 0x6fbe5fe4", "CALL 0x6f32b530", "RET"],
        0x6F179F20: ["RET"],
        0x6F33CCD0: ["MOVSS XMM0, dword ptr [EBP + 0x8]", "PUSH ECX",
                     "MOVSS dword ptr [ESP], XMM0", "CALL 0x6f1451b0", "RET 0x4"],
        0x6F33AFA0: ["CMP dword ptr [0x6fbe61bc], 0x0", "PUSH 0x104",
                     "PUSH ESI", "PUSH 0x6fbe5948", "CALL 0x6f120634",
                     "CALL 0x6f154d30", "MOV ECX, dword ptr [0x6fbe61c0]",
                     "ADD ECX, dword ptr [0x6fb69488]",
                     "MOV ECX, 0x6fbe601c", "CALL 0x6f332c00",
                     "CALL 0x6f31f1b0", "MOV dword ptr [0x6fbe61c0], EDI",
                     "MOV ECX, 0x6f31fb20", "MOVD XMM0, EAX",
                     "CVTDQ2PD XMM0, XMM0", "SHR EAX, 0x1f",
                     "ADDSD XMM0, qword ptr [EAX*0x8 + 0x6f9517c0]",
                     "CVTPD2PS XMM0, XMM0",
                     "DIVSS XMM0, dword ptr [0x6f95668c]", "CALL 0x6f057d50",
                     "MOV [0x6fbe61bc], EAX"],
        0x6F1772E0: ["MOV EAX, dword ptr [EBP + 0x8]",
                     "MOV EAX, dword ptr [EAX + 0x40]",
                     "MOV dword ptr [EBP + -0xc], EAX", "CALL 0x6f178cb0",
                     "CALL dword ptr [EBP + -0xc]", "CALL 0x6f771125"],
        0x6F178730: ["CMP dword ptr [ESI + 0x24], -0x1", "CALL 0x6f178090",
                     "CALL 0x6f178cd0", "CALL dword ptr [EDX + 0x4]",
                     "LEA EDX, [ESI + 0x8]", "RET 0xc"],
        0x6F179980: ["MOV ECX, 0x6fbe3cb4", "CALL 0x6f179410",
                     "LEA EDI, [EAX + 0x18]", "CALL 0x6f1794a0",
                     "CALL 0x6f17a320", "CALL dword ptr [EDX]", "RET 0x8"],
        0x6F17A2A0: ["CMP dword ptr [ESI + 0x8], 0x0",
                     "MOV EDI, dword ptr [ESI + 0x4]",
                     "MOV dword ptr [ESI + 0x4], 0x0",
                     "MOV dword ptr [ESI + 0x8], 0x0",
                     "MOV dword ptr [EDX], 0x0",
                     "MOV dword ptr [EDX + 0x4], 0x0", "RET 0x4"],
        0x6F1451B0: ["CMP EDX, dword ptr [0x6fbda534]",
                     "MOVSS XMM0, dword ptr [EBP + 0x8]",
                     "COMISS XMM1, XMM0",
                     "MOVSS XMM2, dword ptr [0x6f950d8c]",
                     "MOV EAX, [0x6fbda538]", "LEA ECX, [EDX + EDX*0x4]",
                     "MOVSS dword ptr [EAX + ECX*0x4 + 0xc], XMM0",
                     "TEST byte ptr [0x6fb66f20], 0x4",
                     "CMP dword ptr [0x6fb66f30], 0x0", "SHL ESI, CL",
                     "CALL 0x6f174610", "RET 0x4"],
        0x6F179230: ["MOV ESI, ECX", "CALL 0x6f12070c",
                     "CMP byte ptr [0x6fbe3b88], AL",
                     "MOV ESI, 0x6fbe3b88", "CALL 0x6f12068e",
                     "CALL 0x6f819136", "XOR EDX, EAX",
                     "MOV ECX, 0x6fbe3c8c", "CALL 0x6f1793b0",
                     "CALL 0x6f1205d4", "PUSH dword ptr [EDI + 0x2c]",
                     "PUSH dword ptr [EDI + 0x28]",
                     "PUSH dword ptr [EDI + 0x24]",
                     "PUSH dword ptr [EDI + 0x20]", "CALL 0x6f78a8c0",
                     "CALL 0x6f1772e0", "CALL 0x6f1205ce", "PUSH 0x100",
                     "PUSH ESI", "PUSH 0x6fbe3b88", "CALL 0x6f120634",
                     "RET"],
        0x6F178CB0: ["CALL 0x6f771a66", "RET"],
        0x6F177160: ["MOV EDI, EDX", "MOV EBX, ECX", "CMP byte ptr [EDI], 0x0",
                     "MOV ECX, 0x6fbe3cb4", "CALL 0x6f179410",
                     "CALL 0x6f120694", "CALL 0x6f1787d0",
                     "MOV dword ptr [EAX], ESI",
                     "MOV dword ptr [EAX + 0x14], EDI", "CALL 0x6f1771c0",
                     "RET 0x8"],
        0x6F819136: ["JMP dword ptr [0x6f94e630]"],
    }
    for addr, pins in asm_expect.items():
        tag, idx = ASM_JOB[addr]
        text = str(nr(tag, idx))
        for pin in pins:
            check("g2:asm %x %s" % (addr, pin[:28]), pin in text, "")


def verify_callers_callees():
    for addr, exp in CALLERS.items():
        tag, idx = CALLER_JOB[addr]
        got = nr(tag, idx)
        check("g3:callers %x" % addr, got == exp, got)
    for addr, exp in CALLEES.items():
        tag, idx = CALLEE_JOB[addr]
        got = nr(tag, idx)
        check("g3:callees %x" % addr, got == exp, got)


def verify_bands_slots():
    rb0 = nr(*RB_SITE)
    check("g4:slot40-addr", rb0["address"] == "0x6f989c24")
    check("g4:slot40-hex", rb0["bytes_hex"] == SLOT_HEX40, rb0["bytes_hex"])
    check("g4:slot40-complete", rb0["complete"] is True)
    rbp = nr(*RB_PRE)
    check("g4:pre8-hex", rbp["bytes_hex"] == SLOT_PRE_HEX8, rbp["bytes_hex"])
    b0 = nr(*RB_BAND0)
    check("g4:band0-hex", b0["bytes_hex"] == BAND0_HEX, b0["bytes_hex"])
    b1 = nr(*RB_BAND1)
    check("g4:band1-hex", b1["bytes_hex"] == BAND1_HEX, b1["bytes_hex"])
    # X 槽值解码：40B 前六 dword + 名带首 8B（'SMReload\0\0\0\0'+'ps\0\0'）
    raw = bytes.fromhex(SLOT_HEX40)
    for k, (slot, val) in enumerate(X_VALUES.items()):
        check("g4:xval %x" % slot,
              int.from_bytes(raw[k * 4:k * 4 + 4], "little") == val)
    check("g4:nameband-smreload",
          raw[0x18:0x20] == b"SMReload", raw[0x18:0x20])
    check("g4:nameband-pad", raw[0x20:0x24] == b"\0\0\0\0", raw[0x20:0x24])
    check("g4:nameband-ps", raw[0x24:0x28] == b"ps\0\0", raw[0x24:0x28])
    pre = bytes.fromhex(SLOT_PRE_HEX8)
    check("g4:pre-slot0-is-zero",
          int.from_bytes(pre[0:4], "little") == 0)
    check("g4:pre-c24-is-8", int.from_bytes(pre[4:8], "little") == 8)
    for slot, exp in XREFS.items():
        got = nr(*XREF_JOB[slot])
        check("g4:xrefs %x" % slot, got == exp, got)


def verify_pc_pins():
    pc_expect = {
        0x6F179CE0: ["Ordinal_580()", "FUN_6f179d50("],
        0x6F179E60: ["DAT_6fbe3c98", "+ 0x40", "FUN_6f179980(",
                     "FUN_6f17a2a0(", "DAT_6fbe3c90"],
        0x6F179D50: ["FUN_6f178730(param_2 ^ param_1", "param_2 ^ param_1",
                     '"General"', '"CONSOLE.CPP"', "0x49e", "0x4a6", "0x4ae",
                     "FUN_6f177160(", "Ordinal_401(", "memcpy("],
        0x6F33C300: ["FUN_6f32fb20()"],
        0x6F33BB90: ["DAT_6fbe5b60", "FUN_6f33d940()", "FUN_6f33a300()",
                     "DAT_6fb694a4 & 8", "FUN_6f339670(0,0,0x7f,10,0x21",
                     "FUN_6f33ba00()", "FUN_6f33d2a0()", "FUN_6f339be0()"],
        0x6F33A6D0: ["FUN_6f32f420()", "FUN_6f18cab0()"],
        0x6F33D9D0: ["FUN_6f32b530(0)"],
        0x6F33CCD0: ["FUN_6f1451b0(param_1)"],
        0x6F33AFA0: ["DAT_6fbe61bc", "DAT_6fbe5948", "GetTickCount()",
                     "DAT_6fbe61c0 + DAT_6fb69488", "FUN_6f332c00(",
                     "FUN_6f31f1b0()", "FUN_6f057d50(", "1000.0"],
        0x6F1772E0: ["param_1 + 0x40", "FUN_6f178cb0()"],
        0x6F178730: ["in_ECX[9] == -1", "FUN_6f178090()", "FUN_6f178cd0(",
                     "in_ECX[7] + uVar5 * 0xc"],
        0x6F179980: ["FUN_6f179410(", "param_2 ^ param_1", "FUN_6f1794a0(",
                     "FUN_6f17a320(", "iVar1 + 0x18"],
        0x6F17A2A0: ["param_1 + 8", "param_1 + 4", "param_1 + 0xc",
                     "param_1 + 0x10"],
        0x6F1451B0: ["DAT_6fbda534", "1.0", "0.0", "DAT_6fbda538 + 0xc + in_ECX * 0x14",
                     "FUN_6f174610()"],
        0x6F179230: ['" ,;()\\"', "Ordinal_580(", "DAT_6fbe3b88",
                     '"Invalid command %s."', "FUN_6f1793b0(",
                     "FUN_6f78a8c0(", "iVar1 + 0x20", "iVar1 + 0x2c",
                     "FUN_6f1772e0(", '"CONSOLE.CPP"', "0x2fc", "0x2fd",
                     "Ordinal_501(&DAT_6fbe3b88,in_ECX,0x100)"],
        0x6F178CB0: ["memcpy(param_1,param_2,param_3)"],
        0x6F177160: ["FUN_6f179410(in_EDX)", "Ordinal_590()",
                     "FUN_6f1787d0(", "puVar3[5] = in_EDX",
                     "FUN_6f1771c0(param_1,param_2)"],
    }
    for addr, pins in pc_expect.items():
        tag, idx = PC_JOB[addr]
        text = str(nr(tag, idx))
        for pin in pins:
            check("g5:pc %x %s" % (addr, pin[:30]), pin in text, "")


def main():
    digest_gate()
    load_raw()
    check("g0:index-count", len(DATA) == len(RAW_INDEX), len(DATA))
    verify_bodies()
    verify_asm_pins()
    verify_callers_callees()
    verify_bands_slots()
    verify_pc_pins()

    total = len(CHECKS)
    ok = sum(1 for _n, good in CHECKS if good)
    globals()["OK"], globals()["TOTAL"] = ok, total
    w("== E-0279g AUDIO-EV7 摘要（SM 注册/注销原语＋callee 语义面八体＋X 槽四通道定谳）")
    w("== 探针 evidence/parsers/probe_e0279g_audio_ev7.py  自检 %d/%d %s"
      % (ok, total, "PASS" if ok == total else "FAIL"))
    w("== raw 五件 sha256 锚：")
    for fname, sha in RAW_SHA.items():
        w("   %s  %s" % (fname[4:], sha))
    w("== 数据源：REA 共享热桥 Ghidra 12.1.4，Game.dll e04d1716…0c3a（哈希门由 raw subject 断言）；")
    w("   零桥无 War3.exe 启动/attach/运行期探针/视觉判读；job 五件 evidence/jobs/audio-ev7a..ev7e-*.json。")
    w("")
    w("§A 注册/注销原语三体（体级；体界 Ghidra complete-inclusive-ranges）")
    w("  A1 注册原语 FUN_6f179ce0 体界 [0x6f179ce0,0x6f179d14) 53B 1blk；callers 恰 6＝")
    w("     {0x6f339df0 重建体, 0x6f35d2d0, 0x6f707f00, 0x6f736280, 0x6f743aa0, 0x6f743ae0}")
    w("     （勘正候选：e0279f 摘要邻接宿主第三件记 0x6f736200，REA 直查＝0x6f736280）；callees={0x6f179d50, 0x6f819136}。")
    w("     体（逐指令）：序言 PUSH EBP/ESI/EDI → PUSH [EBP+0x18] → MOV EDI,ECX(名串) → MOV ESI,EDX(旗)")
    w("       → PUSH [EBP+0x14] → PUSH [EBP+0x10] → PUSH [EBP+0xc] → PUSH [EBP+8]（5 栈参倒序重压）")
    w("       → PUSH 0;0;0 → PUSH EDI（名串第 9 压）→ CALL 0x6f819136＝STORM.DLL::Ordinal_580 thunk")
    w("       → PUSH EDX;PUSH EAX（thunk 返回哈希二元组）→ MOV EDX,ESI;MOV ECX,EDI → CALL FUN_6f179d50")
    w("       → POP EDI/ESI/EBP → RET 0x14。")
    w("  A2 STORM.DLL::Ordinal_580＝0x6f819136 6B 导入 thunk「JMP dword ptr [0x6f94e630]」")
    w("       （thunk_target EXTERNAL:0xc1；Ghidra 体级 evidence ev7e）。四参 stdcall 哈希（分发体调用形")
    w("       (名串,0,0,0)→EAX:EDX 64 位返回、注册原语 9 压参借其 stdcall 清参弹出前 4（名串+3 零）残 5 转")
    w("       传——与分发体 0x6f179291..0x6f17929a 压 4 参 CALL 同形互证）。")
    w("  A3 注册键＝Storm!#580(名串,0,0,0) 哈希高^低（EAX^EDX）——非时间戳；与分发体查表键同源（同函数同形）。")
    w("  A4 写表体 FUN_6f179d50 体界 [0x6f179d50,0x6f179e52) 259B 10blk；callers={0x6f179ce0, 0x6f179d20}")
    w("     （0x6f179d20 邻接包装体未 dump＝沿留）；callees={0x6f120628, 0x6f177160, 0x6f178730, 0x6f771a66}。")
    w("     thiscall ECX=名串, EDX=旗；栈参（低→高）＝[哈希低, 哈希高, X 槽址, 0, 回调, 0, 0]；RET 0x1c。")
    w("     节点装填全谱（GetOrAdd FUN_6f178730(ECX=0x6fbe3c8c TSHashTable, 键=哈希高^低, 0, 0) 返回节点 EDI）：")
    w("       +0x00 ＝ 键（param_2^param_1 ＝ 哈希高^低）")
    w("       +0x18 / +0x30 ＝ 哈希低（param_1）；+0x1c / +0x34 ＝ 哈希高（param_2）")
    w("       +0x20 ＝ 旗 edx；+0x38 ＝ 名串指针（in_ECX）")
    w("       +0x24 ＝ param_3=X 槽址内容拷贝（Ordinal_401(旗*4,\"CONSOLE.CPP\",0x49e,0) 分配＋")
    w("                memcpy(块, X 槽址, 旗*4)＝**X 槽内容值快照**（旗=1 拷 4B、=2 拷 8B、=0 拷 0B）")
    w("       +0x28 ＝ param_4 拷贝（Ordinal_401(旗*4,..,0x4a6,..)；SM 站传 0→跳过＝NULL）")
    w("       +0x2c ＝ param_6 拷贝（Ordinal_401(旗*4,..,0x4ae,..)；SM 站传 0→跳过＝NULL）")
    w("       +0x3c ＝ param_7（NULL 或 *p=='\\0' → \"General\"@0x6f964414；SM 站第 5 参恒 0→恒 \"General\"）")
    w("       +0x40 ＝ param_5 ＝ **回调指针**")
    w("     尾 FUN_6f177160(ECX=名串, EDX=\"General\"/param_7, 栈=[哈希低,哈希高])＝第二表 intern（见 E3）。")
    w("  A5 注销原语 FUN_6f179e60 体界 [0x6f179e60,0x6f179ec3) 100B 8blk；callers 恰 23＝")
    w("     {0x6f33d380 拆除体, 0x6f35e0c0..0x6f35e300 十九件, 0x6f7078a0, 0x6f73ec20, 0x6f743e50}")
    w("     （0x6f35e0c0..0x6f35e300＝0x6f35exxx 族十九体邻接站宿主）；callees={0x6f179980, 0x6f17a2a0}。")
    w("     体（thiscall ECX=注销匹配值；遍历链头 DAT_6fbe3c98、next=[节点+DAT_6fbe3c90 基+4]）：")
    w("       while (ESI=[0x6fbe3c98]) > 0：CMP [ESI+0x40], EBX(=ECX)——**匹配键=[节点+0x40]==ECX＝回调指针**；")
    w("       命中→FUN_6f179980(ECX=[节点+0x3c] 标签, 栈=[[节点+0x30],[节点+0x34]]=哈希二元组)")
    w("         →EDI=[ESI+0x40 之外的下一节点]（[0x6fbe3c90] 基链）→FUN_6f17a2a0(ECX=0x6fbe3c8c, 栈=[节点])")
    w("         →虚调 [主表对象 *DAT_6fbe3c8c+0](节点)＝节点释放→ESI=EDI 继续遍历（**摘除全部匹配节点**）；")
    w("       未命中→链推进；链尾（<=0）返。**未注册注销＝零命中零操作静默返（无告警无副作用）**。")
    w("  A6 重复注册/未注册注销行为定谳：")
    w("     ① 重复注册同名＝同键（Storm!#580 确定性哈希）→FUN_6f178730 GetOrAdd 命中旧节点→写表体")
    w("       全域覆写（+0x24 重新 Ordinal_401 分配拷贝——旧拷贝块无可见 free＝引擎侧泄漏面，静态不可证＝沿留）。")
    w("     ② 重复注册同回调不同名＝不同键→多节点共存；注销一次按回调匹配全摘（A5 循环）。")
    w("     ③ 未注册注销＝A5 零命中零操作静默返。")
    w("     ④ 名集合承载面（AUDIO-W6 登记「不可区分」）升级材料：节点 +0x38 存名串指针＋+0x24 存 X 值快照＋")
    w("       +0x3c 标签＋+0x40 回调——**同回调不同名可区分**（+0x38/+0x24 相异）；产品名集合承载（tick_exec")
    w("       register/unregister_cheat_command）对「同回调双名」不可区分＝差异面如实保留（消费窗按需升级）。")
    w("")
    w("§B 注册站字节链（ev7d read_bytes 双带 96B×2，hex 钉值全谱）")
    w("  B1 带 0x6f33a050 96B（SMReload/ps/ptm/SMLoadCustomSLK 四站）：%s" % BAND0_HEX)
    w("  B2 带 0x6f33a130 96B（ChannelVolume 尾/SMEnvironment/SMVerbose/SM3DVolumeScale 三站）：")
    w("     %s" % BAND1_HEX)
    w("  B3 机械解码（与 e0279f 配对表全对合，零矛盾）：站址→(名串址, 旗, X 槽, 回调)")
    for site, name, flag, x, cb in SITES_DECODE:
        w("     0x%x %-18s 名=0x%x 旗=%d X=%s 回调=0x%x"
          % (site, NAMES_OF[site], name, flag,
             ("0" if x == 0 else "0x%x" % x), cb))
    w("  B4 压参序（字节机械解码，ps 站例）：PUSH 0(PUSH 0;PUSH 回调;PUSH 0;PUSH X 槽)→MOV EDX,1→")
    w("     MOV ECX,名串→CALL——cdecl 五参 (X, 0, 回调, 0, 0)＝e0279f「栈参 (X,0,回调,0,0)」确认。")
    w("")
    w("§C X dword 常量槽四通道定谳（增补⑱②「语义未定谳」收口）")
    w("  C1 槽值域（ev7c read_bytes 0x6f989c24 40B）：{0x6f989c24=8, 0x6f989c28=3, 0x6f989c2c=3,")
    w("     0x6f989c30=4, 0x6f989c34=3, 0x6f989c38=4}；0x6f989c20=0（字面 0 槽 SMReload/SMUnloadCustomSLK")
    w("     用）；0x6f989c3c 起名带 'SMReload\\0\\0\\0\\0''ps\\0\\0'（对合 e0279f 配对表名串址）。")
    w("  C2 xrefs 全普查（ev7c）：0x6f989c24→4 站{ps 0x6f33a06a, ptm 0x6f33a089, SMLoadCustomSLK")
    w("     0x6f33a0a8, SMEnvironment 0x6f33a13d}；0x6f989c28→3 站{SMEnable 0x6f33a0e0, SMDisable")
    w("     0x6f33a0ff, SMVerbose 0x6f33a15c}；0x6f989c2c→1 站{ChannelVolume 0x6f33a11e}；0x6f989c38→")
    w("     1 站{SM3DVolumeScale 0x6f33a17b}；**0x6f989c30/0x6f989c34→零引用**。全部引用站∈重建体注册带")
    w("     （push imm32 操作数位），读侧零站——**X 槽只被注册站按址传**。")
    w("  C3 承载通道（写表体 A4）：X 槽址→param_3→+0x24＝**X 槽内容值快拷贝**（Ordinal_401(旗*4) 分配＋")
    w("     memcpy(X 槽址, 旗*4B)——旗=1 快照 4B=dword 值本身）。")
    w("  C4 消费通道（分发体 ev7e FUN_6f179230 体级）：查表节点→FUN_6f78a8c0(节点+0x20 旗, +0x24, +0x28,")
    w("     +0x2c, &参数串出参区, &local_ac, &local_b4)＝**参数解析体以 (+0x20 旗, +0x24/28/2c 三拷贝域)")
    w("     为说明解析命令参数**→FUN_6f1772e0(节点, 产物1, 产物2)→memcpy 产物到栈→CALL [节点+0x40]。")
    w("  C5 定谳＝**X 槽＝注册时按址快照的 dword 值源，内容（8/3/4）经节点 +0x24 进分发参数解析消费面**；")
    w("     FUN_6f78a8c0 未 dump＝快照值 8/3/4 的业务语义（参数缺省/容量/通道号候选）**不定谳＝沿留**")
    w("     （机械承载四通道闭合：注册站字节/写表体装填/分发消费/xrefs 全普查——增补⑱②「语义未定谳」")
    w("     升级为「机械面定谳＋值语义沿留」。0x6f989c30/34＝非 X 槽消费面（数据带残留值）。）")
    w("")
    w("§D 分发链四体（ev7d/ev7e；E-0328 在档分发描述的体级 dump 补齐）")
    w("  D1 分发主入口 FUN_6f179230 体界 [0x6f179230,0x6f1793ac) 381B 12blk（E-0328 Cheat native 落点）：")
    w("     ECX=输入串→Ordinal_508?(ECX=串, 0x6f9643f4, 0x7fffffff)（0x6f12070c）空且 DAT_6fbe3b88")
    w("     非 0→ESI=0x6fbe3b88（**'=' 复用缓存**）→Ordinal_504(&ESI, token[32], 0x20, \" ,;()\\\"\\t\", 0)")
    w("     分词首 token（0x20 容量；五分隔符集＝E-0283 增补④ 在档对合）→Storm!#580(token,0,0,0)→")
    w("     FUN_6f1793b0(哈希高^低, &哈希二元组出参)＝**主表 0x6fbe3c8c 查询**（ECX=0x6fbe3c8c）→")
    w("     miss→Ordinal_578(local_a8,0x80,\"Invalid command %s.\",token) 返 0；hit→")
    w("     FUN_6f78a8c0([节点+0x20],[节点+0x24],[节点+0x28],[节点+0x2c],&local_ac,&local_b8,&local_b4)")
    w("     →非 0→FUN_6f1772e0(节点, local_ac, local_b4)→Ordinal_403(local_ac,\"CONSOLE.CPP\",0x2fc,0)")
    w("     ＋local_b4 非 0 Ordinal_403(..,0x2fd,..)（产物块释放）→Ordinal_501(&DAT_6fbe3b88, 输入串, 0x100)")
    w("     （**'=' 复用缓存回写 0x100 cap**）→返 1。")
    w("  D2 分发尾段 FUN_6f1772e0 体界 [0x6f1772e0,0x6f177334) 85B：param_1=节点→EAX=[节点+0x40]（回调）")
    w("     存 [EBP-0xc]；栈 cookie（DAT_6fb6a774^EBP）；[EBP-0x8]=1→CALL 0x6f7720d0/0x6f7720e6")
    w("     （alloca/chkstk 注入形）→MOV EAX,ESP（记录栈基）→PUSH param_3→PUSH param_2→PUSH EAX→")
    w("     CALL FUN_6f178cb0→CALL [EBP-0xc]（**调 [节点+0x40]＝回调**）→LEA ESP,[EBP-0xc] 恢复→")
    w("     cookie 校验 CALL 0x6f771125→RET。作用域锚 0x6f177310/0x6f17731e/0x6f177324（SEH 形）。")
    w("  D3 FUN_6f178cb0 体界 [0x6f178cb0,0x6f178cc8) 25B＝memcpy 3 参 wrapper（CALL 0x6f771a66；")
    w("     返 dst）——**分发参数装填＝把解析产物 memcpy 到调用栈**，回调取参＝栈上拷贝区（cdecl 变参形）。")
    w("  D4 第二表 intern 写方 FUN_6f177160 体界 [0x6f177160,0x6f1771b3) 84B 6blk：in_ECX=名串, in_EDX=")
    w("     标签（\"General\"/param_7），栈=[哈希低,哈希高]；标签空→整跳过；FUN_6f179410(ECX=0x6fbe3cb4,")
    w("     EDX=标签) 查第二表→miss→Ordinal_509?(标签) strdup（0x6f120694）→FUN_6f1787d0(ECX=0x6fbe3cb4,")
    w("     [拷贝串,0,0])＝第二表 GetOrAdd→节点 [+0]=拷贝串、[+0x14]=标签→FUN_6f1771c0(ECX=节点, EDX=名串,")
    w("     栈=[哈希低,哈希高])。第二表内层键形/节点域＝**沿留**（0x6f179410/0x6f1794a0/0x6f1771c0 未 dump）。")
    w("  D5 主表 GetOrAdd FUN_6f178730 体界 [0x6f178730,0x6f1787cb) 156B 13blk：掩码 [ECX+0x24]==-1→")
    w("     FUN_6f178090 惰建；vt+4 虚调（桶基 [ECX+0x1c]+idx*0xc, param_2, param_3）＝查/建；未命中→")
    w("     空闲链 [ESI+8] 取 cell（双链摘除形）→MRU 链插头 [ESI+8]；RET 0xc 清 3 参。")
    w("  D6 摘除原语 FUN_6f17a2a0 体界 [0x6f17a2a0,0x6f17a318) 121B 12blk＝侵入式双链摘除（param=节点）：")
    w("     [节点+8]!=0 门→桶链对 [+4]/[+8] 互挂修复清零→MRU 链对 [+0xc]/[+0x10] 互挂修复清零；RET 0x4。")
    w("     （节点域 +4/+8=桶链、+0xc/+0x10=MRU 链——与 E-0279 增补⑰③ MRU cell +0x14/+0x18 系不同表布局。）")
    w("  D7 第二表清理 FUN_6f179980 体界 [0x6f179980,0x6f1799d1) 82B 3blk（ECX=标签, 栈=[哈希低,哈希高]）：")
    w("     FUN_6f179410(ECX=0x6fbe3cb4) 查→非 0→FUN_6f1794a0(哈希高^低, &局部二元组)→FUN_6f17a320(柄)")
    w("     →虚调 [第二表节点 vt+0](柄)。0x6f179410/0x6f1794a0/0x6f17a320 未 dump＝沿留。")
    w("")
    w("§E SM callee 语义面（增补⑱③ 沿留八体收口；六体本窗 dump＋两件在档零重证）")
    w("  E1 SMReload callee FUN_6f33c300 体界 11B 1blk＝`MOV ECX,[0x6fb69490]; JMP FUN_6f32fb20`——")
    w("     SMReload＝SM 对象 [0x6fb69490] 上的 SoundInfo 七表重装载尾跳（FUN_6f32fb20＝增补⑬ 在档）。")
    w("     callers=[]（尾跳注册形，Ghidra E8 callers 空）。")
    w("  E2 ptm callee FUN_6f33bb90 体界 [0x6f33bb90,0x6f33bc15) 134B 10blk＝**环境音源替换体**：")
    w("     ECX=新对象, EDX=次对象；ECX==0→ret 0；旧 [0x6fbe5b60]!=0→FUN_6f33d940(旧,EDX=1)＋")
    w("     FUN_6f33a300(旧)＋[0x6fbe5b60]=0（销旧）；master 门 [0x6fb694a4]&8→")
    w("     FUN_6f339670(ECX=新, EDX=0, 栈=(0,0x7f,10,0x21,&DAT_6f950d90))→[0x6fbe5b60]=柄；柄!=0→")
    w("     FUN_6f33ba00(柄,EDX=0)→iVar1；iVar1!=0∧次对象!=0→FUN_6f33d2a0(次对象)；FUN_6f339be0()")
    w("     →返 iVar1。callers={0x6f1f1e30, 0x6f1f1e50, 0x6f320950(ptm 处理体)}。")
    w("     0x6f339670＝装载（E-0151 在档播放链件）；0x6f950d90＝偏好表 0x6f950dd0 邻域（增补⑮）。")
    w("  E3 SMLoadCustomSLK callee FUN_6f33a6d0 体界 27B＝`ESI=EDX; if ESI==0: ESI=[0x6fb69490]；")
    w("     FUN_6f32f420(EDX=名); JMP FUN_6f18cab0(ECX=名)`——SLK 路径参数空则 SM 对象兜底；")
    w("     FUN_6f32f420/FUN_6f18cab0 未 dump＝沿留。callers={0x6f320900} 唯一。")
    w("  E4 SMUnloadCustomSLK callee FUN_6f33d9d0 体界 13B＝`PUSH 0; MOV ECX,0x6fbe5fe4; CALL FUN_6f32b530`")
    w("     ——固定对象 0x6fbe5fe4 的 FUN_6f32b530(0)（未 dump＝沿留）。Ghidra E8 callers={0x6f1c1f20} 唯一；")
    w("     处理体 0x6f320980 的引用形（尾跳/JMP）未计入 callers＝如实登记。")
    w("  E5 SMVerbose callee FUN_6f179f20 体界 [0x6f179f20,0x6f179f20) **1B＝纯 RET 空体**；callers 恰 4＝")
    w("     {0x6f320990(SMVerbose 处理体), 0x6f707c00, 0x6f70a6c0, 0x6f743210}——处理体调它＝零操作；")
    w("     VERBOSE 报告实际经处理体的虚槽 call [ecx+0xc] 完成（e0279f 在档）。")
    w("  E6 ChannelVolume callee FUN_6f33ccd0 体界 23B＝`MOVSS XMM0,[EBP+8]; PUSH ECX(通道);")
    w("     MOVSS [ESP],XMM0; CALL FUN_6f1451b0; RET 4`——float 栈参转传 thiscall。callers={0x6f320880}。")
    w("     **补体 FUN_6f1451b0** 体界 [0x6f1451b0,0x6f14522f) 128B 12blk＝通道音量设置体：")
    w("     EDX=ECX(通道)；CMP EDX,[0x6fbda534](通道上限) JC 过 else ret 0；float 钳位 [0,1.0]")
    w("     （1.0f@0x6f950d8c）→通道状态块 [[0x6fbda538]+通道*0x14+0xc]=v（**块步进 0x14、+0xc=音量槽**）；")
    w("     门 [0x6fb66f20]&4 ∧ [0x6fb66f30]!=0→重应用旗 1 else 0→FUN_6f174610(ECX=1<<通道, EDX=旗)")
    w("     ＝通道掩码重应用；ret 1。SM ChannelVolume 链全闭合：处理体 0x6f320880→6f33ccd0→6f1451b0。")
    w("  E7 SMEnvironment callee FUN_6f33afa0 体界 [0x6f33afa0,0x6f33b041) 162B 7blk＝**环境音源定时施加体**")
    w("     （E-0269⑦「声音环境深体」沿留闭合）：ECX=ESI=环境名串；DAT_6fbe61bc!=0→Ordinal_501")
    w("     (&DAT_6fbe5948, ESI, 0x104)（名缓冲 0x104 cap）；GetTickCount(0x6f154d30)→EDI；")
    w("     到时门 EDI>[0x6fbe61c0]+[0x6fb69488]→**施加支** FUN_6f332c00(ECX=0x6fbe601c)→非 0→")
    w("     FUN_6f31f1b0(ECX=EAX)；[0x6fbe61c0]=EDI；ret。未到时→再 Ordinal_501(&DAT_6fbe5948,ESI,0x104)→")
    w("     [0x6fb69488]ms→double（±0.5 符号修正表 [EAX*8+0x6f9517c0]）→÷1000.0f（0x6f95668c）→")
    w("     FUN_6f057d50(栈 float)→[0x6fbe61bc]=返值；ret。状态域组＝{0x6fbe61bc 间隔秒缓存, 0x6fbe61c0")
    w("     上次触发 tick, 0x6fb69488 间隔 ms 配置, 0x6fbe5948 名缓冲, 0x6fbe601c 施加查询对象}。")
    w("     callers={0x6f0280e0, 0x6f1f15b0(NewSoundEnvironment, E-0269 在档), 0x6f3208e0(SMEnvironment")
    w("     处理体)}。FUN_6f057d50/FUN_6f332c00/FUN_6f31f1b0 未 dump＝沿留。")
    w("  E8 在档零重证两件：ps callee FUN_6f144e30＝E-0129 事实⑤（HSOUND 引擎核 2585B 体级在档，处理体")
    w("     大栈参构造 [esp]=0x3f800000=1.0f＋push 0x7f＝提交形对合）；SM3DVolumeScale callee FUN_6f145160")
    w("     ＝增补⑬（距离因子钳写体：负→0、>1→1.0f 钳写 0x6fb66f28）。")
    w("")
    w("§F 适用范围与未决")
    w("  F1 适用范围：静态体级（REA Ghidra 12.1.4 normalized_result 伪码/汇编/info/调用面机械转录）＋")
    w("     真字节 hex 钉值（read_bytes 双带×96B＋X 槽 40B＋前槽 8B）。控制台运行期输入输出行为、")
    w("     Storm.dll!#580 哈希函数体（EXTERNAL:0xc1）、mss32 边界归 TR-HARNESS/Storm 域。")
    w("  F2 未决（沿留移交）：")
    w("     ① X 快照值 8/3/4 的业务语义＝FUN_6f78a8c0（参数解析体）未 dump（本窗零 dump——增补⑱③ 沿留形）；")
    w("     ② FUN_6f179d20（写表体第二 caller 邻接包装体）体未 dump；")
    w("     ③ 第二表 0x6fbe3cb4 内层（FUN_6f179410/0x6f1794a0/0x6f1771c0/0x6f17a320 键形与节点域）未 dump；")
    w("     ④ E2/E3/E4/E7 四 callee 的下游（FUN_6f33d940/6f33a300/6f339670/6f33ba00/6f33d2a0/6f339be0/")
    w("        6f32f420/6f18cab0/6f32b530/6f332c00/6f31f1b0/6f057d50）未 dump＝按需深潜面；")
    w("     ⑤ FUN_6f178090（主表惰建）/FUN_6f178cd0（保桶）未 dump（E-0279 增补⑰ 模型面同构对合）；")
    w("     ⑥ 重复注册 +0x24 旧拷贝块释放面＝静态不可证（Ordinal_401 分配、无可见 free）＝沿留；")
    w("     ⑦ e0279f 邻接宿主第三件 0x6f736200 vs REA 直查 0x6f736280＝勘正候选（登记开放）。")
    w("")
    w("自检 %d/%d %s" % (ok, total, "PASS" if ok == total else "FAIL"))


NAMES_OF = {site: name for site, name, _f, _x, _c in
            [(0x6F33A05A, "SMReload", 0, 0, 0x6F320970),
             (0x6F33A079, "ps", 1, 0x6F989C24, 0x6F320920),
             (0x6F33A098, "ptm", 1, 0x6F989C24, 0x6F320950),
             (0x6F33A0B7, "SMLoadCustomSLK", 1, 0x6F989C24, 0x6F320900),
             (0x6F33A0D0, "SMUnloadCustomSLK", 0, 0, 0x6F320980),
             (0x6F33A0EF, "SMEnable", 1, 0x6F989C28, 0x6F3208C0),
             (0x6F33A10E, "SMDisable", 1, 0x6F989C28, 0x6F3208A0),
             (0x6F33A12D, "ChannelVolume", 2, 0x6F989C2C, 0x6F320880),
             (0x6F33A14C, "SMEnvironment", 1, 0x6F989C24, 0x6F3208E0),
             (0x6F33A16B, "SMVerbose", 1, 0x6F989C28, 0x6F320990),
             (0x6F33A18A, "SM3DVolumeScale", 1, 0x6F989C38, 0x6F320860)]}

if __name__ == "__main__":
    main()
    text = "\n".join(out) + "\n"
    ok, total = globals()["OK"], globals()["TOTAL"]
    if ok == total:
        if WRITE:
            os.makedirs(os.path.dirname(SUMM), exist_ok=True)
            with open(SUMM, "wb") as f:
                f.write(text.encode("utf-8"))
            print("wrote %s sha256=%s"
                  % (SUMM, hashlib.sha256(text.encode("utf-8")).hexdigest()))
        else:
            print("SELFTEST %d/%d PASS (--check; add --write to write summary)"
                  % (ok, total))
    else:
        print("SELFTEST FAIL — 拒写摘要 (%d/%d)" % (ok, total))
        sys.exit(1)
