#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0279h 主探针（AUDIO-EV8 纯取证窗 2026-12-12，REA 共享热桥九 job raw 定点提取）：
SM 分发参数解析体体级＋表内层七体＋callee 下游十体＋勘误裁定④＋释放面⑤补证。
  ① FUN_6f78a8c0（761B 51blk，callers=[0x6f179230] 全引擎唯一）＝命令参数解析体：
     ABI=(ECX=strtok 上下文值, 栈:[旗,类型码数组+0x24,缺省数组+0x28,缺省开关+0x2c,&缓冲,&尺寸,&串区])
     RET 0x1c；类型码 {2=串布尔("1"/"true"/"on"), 3=strtoul, 4=atof, 5=atoi, 8=字符串(第二遍写 char*),
     其余=失败}；X 快照值语义解锁＝8→串参/3→整参/4→浮点参；节点 +0x20 旗语义升级＝参数个数。
  ② 第二表 0x6fbe3cb4 内层（6f179410 按标签查找/6f1794a0 按命令键查找/6f1771c0 条目挂载/6f17a320
     摘除）＋FUN_6f179d20 35B 哈希先行 trampoline（ECX=旗, EDX=X 槽址, 栈=[哈希低,哈希高,0,回调,0,标签]，
     转传 ECX=0＝名串 NULL；caller 6f35d610 两站 XOR ECX/EDX byte 钉）＋主表惰建 6f178090/扩容 6f178cd0
     ＋补件 6f178870 内层 GetOrAdd。
  ③ callee 下游十体（6f33d940/6f33a300/6f33ba00/6f33d2a0/6f339be0/6f32f420/6f18cab0/6f32b530/
     6f332c00/6f31f1b0）＋在档零重证两件（6f339670=E-0149/E-0324/E-0129；6f057d50=E-0170）。
  ④ 勘误裁定＝e0279f「邻接宿主第三件 0x6f736200」应勘正为 FUN_6f736280（站 0x6f7362a9 byte 钉
     e8323aa4ff=CALL 0x6f179ce0；6f736200 体界 [..,0x6f73627c) 不含站；6f736280 两段体界含站）。
  ⑤ +0x24 释放面＝维持「泄漏面静态不可证」：清空入口 FUN_6f178060 双表 removeAll(0)（虚槽 [vt+0]
     ＝节点释放唯一静态可见通道）＋写表体重复注册路径汇编级复核（直接覆盖无 Ordinal_403）。
钉值纪律：全部期望值机械引用 REA raw normalized_result（先跑后钉）；哈希门 Game.dll e04d1716…。
raw 九件（jobs=audio-ev8a..ev8i 九件）：
  out-20261212012855-audio-ev8a-paramparse-eoxq.json
  out-20261212012907-audio-ev8b-tables-inner-zqoo.json
  out-20261212012908-audio-ev8c-callees-audio-kq8u.json
  out-20261212012908-audio-ev8d-callees-slk-env-2u8m.json
  out-20261212012909-audio-ev8e-adjudication-ysyl.json
  out-20261212013056-audio-ev8f-paramhelpers-0k3p.json
  out-20261212013129-audio-ev8g-sites-aoxc.json
  out-20261212013601-audio-ev8h-d20caller-5dnf.json
  out-20261212013634-audio-ev8i-teardown-rcwx.json
用法：python -I probe_e0279h_audio_ev8.py [--write]
摘要：evidence/summaries/e0279h-audio-ev8.txt（--write；自检全过才写；无时间戳/无环境值，双跑同 sha256）。
"""
import hashlib
import json
import os
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0279h-audio-ev8.txt")
out = []
CHECKS = []
DATA = {}

RAWS = [
    "out-20261212012855-audio-ev8a-paramparse-eoxq.json",
    "out-20261212012907-audio-ev8b-tables-inner-zqoo.json",
    "out-20261212012908-audio-ev8c-callees-audio-kq8u.json",
    "out-20261212012908-audio-ev8d-callees-slk-env-2u8m.json",
    "out-20261212012909-audio-ev8e-adjudication-ysyl.json",
    "out-20261212013056-audio-ev8f-paramhelpers-0k3p.json",
    "out-20261212013129-audio-ev8g-sites-aoxc.json",
    "out-20261212013601-audio-ev8h-d20caller-5dnf.json",
    "out-20261212013634-audio-ev8i-teardown-rcwx.json",
]
RAW_SHA = {
    "out-20261212012855-audio-ev8a-paramparse-eoxq.json":
        "bcbff1a1c1d73ec61d1175d852f73678b991d2cc8112c419420a72f33f9d494e",
    "out-20261212012907-audio-ev8b-tables-inner-zqoo.json":
        "951cd08677bbf1c877d2b9a0bac04f6b8ba4d7d2db5574e827da42df2a287a5c",
    "out-20261212012908-audio-ev8c-callees-audio-kq8u.json":
        "1b5635ffe3c1c77b46910b3c5df3fcb24b9419ef1fa37d5be109b24ca144ba74",
    "out-20261212012908-audio-ev8d-callees-slk-env-2u8m.json":
        "f7a857f8b77b0e489a359aad99df9d853dc52235055a956a877ed27cd28d7851",
    "out-20261212012909-audio-ev8e-adjudication-ysyl.json":
        "151fcdb8f970d8162758fa3713e5d1c079be1a44fff8e80eb226a65be9e9154d",
    "out-20261212013056-audio-ev8f-paramhelpers-0k3p.json":
        "1e94128cd9a0498fbe51ee114c850399c86d2e3a2db853a20eaf6724eb699c95",
    "out-20261212013129-audio-ev8g-sites-aoxc.json":
        "69518f42372228ff5f720476b9c69930debd484f25bbf36c5a71eb43f28a23bc",
    "out-20261212013601-audio-ev8h-d20caller-5dnf.json":
        "856fe81fdc10861bed177267cb3efafe998266e9b7e842470d8130cd8a860b95",
    "out-20261212013634-audio-ev8i-teardown-rcwx.json":
        "d1fabac0bf74396513a5b8dd354f5ce256685225d6e064e764219eca36095c6e",
}

# 每 job 的 calls 序：体序×5(info/pc/asm/callers/callees)；a 另有 refin5/refout6；e/f/g/i 见 RAW_INDEX
INFO_JOB = {}
JOBS_ORDER = {
    "b": ["0x6f179d20", "0x6f179410", "0x6f1794a0", "0x6f1771c0",
          "0x6f17a320", "0x6f178090", "0x6f178cd0"],
    "c": ["0x6f33d940", "0x6f33a300", "0x6f33ba00", "0x6f33d2a0", "0x6f339be0"],
    "d": ["0x6f32f420", "0x6f18cab0", "0x6f32b530", "0x6f332c00", "0x6f31f1b0"],
    "f": ["0x6f78a7b0", "0x6f78a820", "0x6f78a730"],
}


def load_raw():
    for fname in RAWS:
        tag = fname.split("-")[3][-1]  # audio-ev8a -> 'a'
        p = os.path.join(ROOT, "evidence", "raw", fname)
        doc = json.loads(open(p, encoding="utf-8").read())
        for i, res in enumerate(doc["results"]):
            inner = json.loads(res["result"]["content"][0]["text"])
            DATA[(tag, i)] = (res["call"]["tool"], res["call"]["args"],
                              inner.get("normalized_result"))
    for tag, bodies in JOBS_ORDER.items():
        for bi, b in enumerate(bodies):
            INFO_JOB[int(b, 16)] = (tag, bi * 5)
    INFO_JOB[0x6F78A8C0] = ("a", 0)
    INFO_JOB[0x6F736200] = ("e", 1)
    INFO_JOB[0x6F736280] = ("e", 2)
    INFO_JOB[0x6F178870] = ("h", 1)
    INFO_JOB[0x6F178220] = ("i", 1)
    INFO_JOB[0x6F1782B0] = ("i", 3)


def w(s=""):
    out.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    if not cond:
        print("FAIL: %s %s" % (name, str(detail)[:400]))


def nr(tag, idx):
    return DATA[(tag, idx)][2]


def tool_of(tag, idx):
    return DATA[(tag, idx)][0]


def body_range(info):
    b = info["body"]["ranges"][0]
    return b["start"], b["end"], info["body"]["total_bytes"]


# ── 期望钉值（机械观测，先跑后钉）──────────────────────────────────────────
BODIES = {  # addr -> (start, end, bytes, blocks)
    0x6F78A8C0: ("0x6f78a8c0", "0x6f78abb8", 761, 51),
    0x6F179D20: ("0x6f179d20", "0x6f179d42", 35, 1),
    0x6F179410: ("0x6f179410", "0x6f179499", 138, 11),
    0x6F1794A0: ("0x6f1794a0", "0x6f1794f4", 85, 10),
    0x6F1771C0: ("0x6f1771c0", "0x6f177218", 89, 3),
    0x6F17A320: ("0x6f17a320", "0x6f17a398", 121, 12),
    0x6F178090: ("0x6f178090", "0x6f1780e4", 85, 5),
    0x6F178CD0: ("0x6f178cd0", "0x6f178d58", 137, 13),
    0x6F33D940: ("0x6f33d940", "0x6f33d978", 57, 6),
    0x6F33A300: ("0x6f33a300", "0x6f33a33b", 60, 9),
    0x6F33BA00: ("0x6f33ba00", "0x6f33bb8d", 398, 24),
    0x6F33D2A0: ("0x6f33d2a0", "0x6f33d2b1", 18, 1),
    0x6F339BE0: ("0x6f339be0", "0x6f339c52", 115, 7),
    0x6F32F420: ("0x6f32f420", "0x6f32f435", 22, 4),
    0x6F18CAB0: ("0x6f18cab0", "0x6f18caf7", 72, 3),
    0x6F32B530: ("0x6f32b530", "0x6f32b5be", 143, 13),
    0x6F332C00: ("0x6f332c00", "0x6f332c72", 115, 8),
    0x6F31F1B0: ("0x6f31f1b0", "0x6f31f1cb", 28, 3),
    0x6F78A7B0: ("0x6f78a7b0", "0x6f78a813", 100, 7),
    0x6F78A820: ("0x6f78a820", "0x6f78a839", 26, 3),
    0x6F78A730: ("0x6f78a730", "0x6f78a7a3", 116, 3),
    0x6F178870: ("0x6f178870", "0x6f17890b", 156, 13),
    0x6F178220: ("0x6f178220", "0x6f1782ae", 143, 13),
    0x6F1782B0: ("0x6f1782b0", "0x6f17833e", 143, 13),
    0x6F736200: ("0x6f736200", "0x6f73627c", 125, 9),
}

CALLERS = {
    0x6F78A8C0: ["0x6f179230"],
    0x6F179D20: ["0x6f35cff0", "0x6f35d050", "0x6f35d090", "0x6f35d0d0",
                 "0x6f35d110", "0x6f35d150", "0x6f35d1c0", "0x6f35d220",
                 "0x6f35d290", "0x6f35d310", "0x6f35d3a0", "0x6f35d3e0",
                 "0x6f35d450", "0x6f35d490", "0x6f35d4c0", "0x6f35d500",
                 "0x6f35d5d0", "0x6f35d610"],
    0x6F179410: ["0x6f177160", "0x6f179980"],
    0x6F1794A0: ["0x6f1771c0", "0x6f177690", "0x6f179980", "0x6f1799e0"],
    0x6F1771C0: ["0x6f177160"],
    0x6F17A320: ["0x6f177690", "0x6f1776c0", "0x6f179980", "0x6f1799e0"],
    0x6F178090: ["0x6f178730"],
    0x6F178CD0: ["0x6f178730"],
    0x6F33D940: ["0x6f22c100", "0x6f2ee490", "0x6f2ee650", "0x6f32de80",
                 "0x6f335b70", "0x6f33bb90", "0x6f33d870", "0x6f33e200",
                 "0x6f33f980"],
    0x6F33A300: ["0x6f21d3d0", "0x6f22c100", "0x6f2ee490", "0x6f2ee650",
                 "0x6f32de80", "0x6f335b70", "0x6f33bb90", "0x6f33d870",
                 "0x6f33f980"],
    0x6F33BA00: ["0x6f222a00", "0x6f2e91e0", "0x6f2edb00", "0x6f33bb90",
                 "0x6f33e200"],
    0x6F33D2A0: ["0x6f1f7050", "0x6f33bb90"],
    0x6F339BE0: ["0x6f33bb90"],
    0x6F32F420: ["0x6f33a6d0"],
    0x6F18CAB0: ["0x6f0943d0", "0x6f186170", "0x6f186a90", "0x6f33a6d0"],
    0x6F32B530: ["0x6f31ae80", "0x6f321d90", "0x6f32fb20", "0x6f33d9d0"],
    0x6F332C00: ["0x6f33afa0"],
    0x6F31F1B0: ["0x6f33afa0"],
    0x6F78A7B0: ["0x6f78a840", "0x6f78a8c0"],
    0x6F78A820: ["0x6f78a840", "0x6f78a8c0"],
    0x6F78A730: ["0x6f78a8c0"],
}

CALLEES = {
    0x6F78A8C0: ["EXTERNAL:0x12b", "EXTERNAL:0x13c", "EXTERNAL:0x145",
                 "0x6f1205ce", "0x6f120628", "0x6f120682", "0x6f12068e",
                 "0x6f1206e2", "0x6f12070c", "0x6f78a730", "0x6f78a7b0",
                 "0x6f78a820"],
    0x6F179D20: ["0x6f179d50"],
    0x6F1771C0: ["0x6f178870", "0x6f1794a0"],
    0x6F178090: ["0x6f179f40", "0x6f17a4a0"],
    0x6F178CD0: ["0x6f177960"],
    0x6F33D940: ["0x6f144c10", "0x6f145dc0", "0x6f32f200"],
    0x6F33A300: ["0x6f04f1a0", "0x6f144c10"],
    0x6F33BA00: ["0x6f0653d0", "0x6f144b30", "0x6f144c10", "0x6f145020",
                 "0x6f18ce10", "0x6f32a9b0", "0x6f32f200"],
    0x6F33D2A0: ["0x6f33d1a0"],
    0x6F339BE0: ["0x6f057790", "0x6f057d50", "0x6f33a250"],
    0x6F32F420: ["0x6f32f820"],
    0x6F18CAB0: ["0x6f04f7a0", "0x6f04f840", "0x6f04f870", "0x6f1205ce",
                 "0x6f18cb00"],
    0x6F32B530: ["0x6f33ef90"],
    0x6F332C00: ["0x6f120682", "0x6f120694"],
    0x6F31F1B0: ["0x6f145720", "0x6f145820"],
}

CALLER_JOB = {}  # addr -> (tag, callers_idx) 由 JOBS_ORDER 推导
for _t, _bl in JOBS_ORDER.items():
    for _bi, _b in enumerate(_bl):
        CALLER_JOB[int(_b, 16)] = (_t, _bi * 5 + 3)
CALLER_JOB[0x6F78A8C0] = ("a", 3)
CALLER_JOB[0x6F178060] = ("h", 4)
PC_JOB = {}  # addr -> (tag, pc_idx)
for _t, _bl in JOBS_ORDER.items():
    for _bi, _b in enumerate(_bl):
        PC_JOB[int(_b, 16)] = (_t, _bi * 5 + 1)
PC_JOB[0x6F78A8C0] = ("a", 1)
PC_JOB[0x6F178870] = ("h", 2)
PC_JOB[0x6F178060] = ("h", 3)
PC_JOB[0x6F178220] = ("i", 2)
PC_JOB[0x6F1782B0] = ("i", 4)
ASM_JOB = {}  # addr -> (tag, asm_idx)
for _t, _bl in JOBS_ORDER.items():
    for _bi, _b in enumerate(_bl):
        ASM_JOB[int(_b, 16)] = (_t, _bi * 5 + 2)
ASM_JOB[0x6F78A8C0] = ("a", 2)
ASM_JOB[0x6F35D610] = ("h", 0)
ASM_JOB[0x6F178060] = ("i", 0)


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
    # 6f736280 非连续两段体界
    b = nr("e", 2)["body"]
    check("g1:6f736280-ranges",
          [(x["start"], x["end"]) for x in b["ranges"]] ==
          [("0x6f736280", "0x6f7362b9"), ("0x6f7362c0", "0x6f7362ea")] and
          b["total_bytes"] == 101 and b["non_contiguous"] is True,
          json.dumps(b)[:300])
    # ev8i info 两体非重复性（143/143 同构双表 removeAll）
    check("g1:178220-len", nr("i", 1)["length"] == 143)
    check("g1:1782b0-len", nr("i", 3)["length"] == 143)


def verify_asm_pins():
    asm_expect = {
        0x6F78A8C0: [
            "0x6f78a8c9: PUSH ECX", "0x6f78a8ca: MOV dword ptr [EBP + -0x18], EDX",
            "0x6f78a8cd: MOV dword ptr [EBP + -0x20], ECX",
            "0x6f78a8d0: CALL 0x6f1206e2", "0x6f78a8dd: PUSH 0x6fa5d114",
            "0x6f78a8e6: CALL 0x6f120628", "0x6f78a8f1: MOV ECX, EBX",
            "0x6f78a8f6: MOV EDX, dword ptr [EBP + 0x10]",
            "0x6f78a8fc: CALL 0x6f78a7b0",
            "0x6f78a93b: OR EAX, 0xffffffff", "0x6f78a940: STOSD.REP ES:EDI",
            "0x6f78a954: SUB dword ptr [EBP + 0xc], EDI",
            "0x6f78a972: CALL 0x6f12068e", "0x6f78a97a: CMP byte ptr [EAX], 0x0",
            "0x6f78a97f: CMP dword ptr [EBP + 0x14], ESI",
            "0x6f78a982: JZ 0x6f78ab3a", "0x6f78a988: MOV ESI, 0x1",
            "0x6f78a99a: CALL 0x6f78a820", "0x6f78a9d7: JMP dword ptr [EAX*0x4 + 0x6f78abbc]",
            "0x6f78a9f3: PUSH 0x6f95135c", "0x6f78a9fb: CALL 0x6f12070c",
            "0x6f78aa09: PUSH 0x6fa5d120", "0x6f78aa11: CALL 0x6f120682",
            "0x6f78aa1f: PUSH 0x6fa5d128", "0x6f78aa27: CALL 0x6f120682",
            "0x6f78aa33: XOR EAX, EAX", "0x6f78aa3f: MOV EAX, 0x1",
            "0x6f78aa62: CALL dword ptr [0x6f94e404]",
            "0x6f78aa6e: FSTP float ptr [EBP + -0x24]",
            "0x6f78aa90: CALL dword ptr [0x6f94e39c]",
            "0x6f78aab0: CALL dword ptr [0x6f94e3e0]",
            "0x6f78aad3: MOV dword ptr [EAX], ECX",
            "0x6f78aada: MOV ECX, dword ptr [EBP + 0x20]",
            "0x6f78aae5: CALL 0x6f78a730",
            "0x6f78ab10: MOV EAX, dword ptr [EDI + EDX*0x4]",
            "0x6f78ab13: CMP EAX, -0x1",
            "0x6f78ab1b: PUSH dword ptr [EBP + 0x10]",
            "0x6f78ab1e: MOV ESI, dword ptr [ECX]",
            "0x6f78ab20: ADD ESI, EAX",
            "0x6f78ab27: CALL 0x6f78a820", "0x6f78ab2c: MOV dword ptr [EAX], ESI",
            "0x6f78ab42: PUSH 0x102", "0x6f78ab54: PUSH 0x103",
            "0x6f78ab6e: PUSH 0x105", "0x6f78ab89: PUSH 0x106",
            "0x6f78abb6: RET 0x1c",
        ],
        0x6F179D20: [
            "0x6f179d23: PUSH dword ptr [EBP + 0x1c]",
            "0x6f179d26: PUSH dword ptr [EBP + 0x18]",
            "0x6f179d29: PUSH dword ptr [EBP + 0x14]",
            "0x6f179d2c: PUSH dword ptr [EBP + 0x10]",
            "0x6f179d2f: PUSH EDX",
            "0x6f179d30: PUSH dword ptr [EBP + 0xc]",
            "0x6f179d33: MOV EDX, ECX", "0x6f179d35: XOR ECX, ECX",
            "0x6f179d37: PUSH dword ptr [EBP + 0x8]",
            "0x6f179d3a: CALL 0x6f179d50", "0x6f179d40: RET 0x18",
        ],
        0x6F35D610: [
            "0x6f35d61b: MOV EDX, 0x6f35c7e0", "0x6f35d620: MOV CL, 0x22",
            "0x6f35d63b: MOV EDX, 0x6f98db90",
            "0x6f35d640: MOV ECX, 0x6f98daf0", "0x6f35d645: CALL 0x6f324070",
            "0x6f35d64c: MOV ESI, EDX", "0x6f35d655: MOV EDX, 0x6f98db94",
            "0x6f35d65a: MOV EDI, EAX", "0x6f35d65c: CALL 0x6f324070",
            "0x6f35d665: PUSH 0x6f35d7b0", "0x6f35d66a: PUSH 0x0",
            "0x6f35d672: PUSH EDI", "0x6f35d673: XOR EDX, EDX",
            "0x6f35d675: XOR ECX, ECX", "0x6f35d677: CALL 0x6f179d20",
            "0x6f35d680: PUSH 0x6f35dcf0", "0x6f35d688: PUSH dword ptr [EBP + -0x4]",
            "0x6f35d68b: XOR EDX, EDX", "0x6f35d68d: XOR ECX, ECX",
            "0x6f35d68f: CALL 0x6f179d20",
            "0x6f35d69a: RET",
        ],
        0x6F178060: [
            "0x6f178060: PUSH 0x0", "0x6f178062: MOV ECX, 0x6fbe3c8c",
            "0x6f178067: CALL 0x6f178220", "0x6f17806c: PUSH 0x0",
            "0x6f17806e: MOV ECX, 0x6fbe3cb4",
            "0x6f178073: CALL 0x6f1782b0", "0x6f178078: RET",
        ],
    }
    for addr, lines in asm_expect.items():
        tag, idx = ASM_JOB[addr]
        check("g2:tool-asm %x" % addr, tool_of(tag, idx) == "procedure_assembly")
        asm = nr(tag, idx)
        if not isinstance(asm, str):
            asm = json.dumps(asm)
        for ln in lines:
            check("g2:asm %x %s" % (addr, ln.split(":")[0].strip()), ln in asm, ln)
    # ev8g inspect_native_instruction：站 byte 钉＋容器裁定
    ini = nr("g", 1)
    check("g3:ini-bytes", ini["bytes"] == "e8323aa4ff" and ini["length"] == 5,
          ini.get("bytes"))
    check("g3:ini-call", ini["mnemonic"] == "CALL" and
          ini["raw_disassembly"] == "CALL 0x6f179ce0", ini.get("raw_disassembly"))
    check("g3:ini-proc", ini["procedure"] == "0x6f736280", ini.get("procedure"))
    # ev8g resolve_containing_procedure 三件
    rcp = nr("g", 0)
    check("g3:rcp-62a9", rcp["found"] is True and
          rcp["procedure"]["address"] == "0x6f736280", json.dumps(rcp)[:200])
    check("g3:rcp-005380", nr("g", 2)["found"] is False and
          nr("g", 2)["reason"] == "not_in_procedure", json.dumps(nr("g", 2))[:200])
    rcp3 = nr("g", 3)
    check("g3:rcp-178062", rcp3["found"] is True and
          rcp3["procedure"]["address"] == "0x6f178060" and
          rcp3["procedure"]["body"]["ranges"][0]["start"] == "0x6f178060" and
          rcp3["procedure"]["body"]["ranges"][0]["end"] == "0x6f178078",
          json.dumps(rcp3)[:260])


def verify_callers_callees():
    for addr, expect in CALLERS.items():
        tag, idx = CALLER_JOB[addr]
        check("g4:tool-callers %x" % addr, tool_of(tag, idx) == "procedure_callers")
        got = nr(tag, idx)
        check("g4:callers %x" % addr, got == expect, json.dumps(got)[:400])
    for addr, expect in CALLEES.items():
        tag, idx = CALLER_JOB[addr][0], CALLER_JOB[addr][1] + 1
        got = nr(tag, idx)
        check("g4:callees %x" % addr, got == expect, json.dumps(got)[:400])
    # 清空入口 caller 链
    check("g4:178060-callers", nr("h", 4) == ["0x6f174d50"], nr("h", 4))
    check("g4:174d50-callers", nr("i", 5) == [], nr("i", 5))


def verify_pc_pins():
    pc_expect = {
        0x6F78A8C0: [
            "local_20 = Ordinal_506()", "Ordinal_401(local_20,\"Param.cpp\",0x99,0)",
            "FUN_6f78a7b0(param_5,param_6)",
            "Ordinal_401(param_1 * 4,\"Param.cpp\",0xa4,0)",
            "*puVar8 = 0xffffffff", "Ordinal_504(local_24,local_8,local_20,local_1c,0)",
            "*local_8 == '\\0'", "FUN_6f78a820(param_3)",
            "&DAT_6f95135c", "&DAT_6fa5d120", "&DAT_6fa5d128",
            "1.4013e-45", "strtoul(local_8,(char **)0x0,0)", "atof(local_8)",
            "atoi(local_8)", "*local_14 = local_18",
            "FUN_6f78a730(local_8,iVar6 + 1)", "iVar6 != -1",
            "Ordinal_403(puVar7,\"Param.cpp\",0x102,0)",
            "Ordinal_403(local_8,\"Param.cpp\",0x103,0)",
            "Ordinal_403(*param_5,\"Param.cpp\",0x105,0)",
            "Ordinal_403(*param_7,\"Param.cpp\",0x106,0)",
        ],
        0x6F179D20: ["FUN_6f179d50(param_1,param_2,in_EDX,param_3,param_4,param_5,param_6)"],
        0x6F179410: ["*(int *)(in_ECX + 0x24) == -1", "Ordinal_590(param_1)",
                     "puVar1[5] == param_1", "Ordinal_509(puVar1[5],param_1,0x7fffffff)"],
        0x6F1794A0: ["*(uint *)(in_ECX + 0x24) == 0xffffffff",
                     "puVar2[6] == *param_2", "puVar2[7] == param_2[1]"],
        0x6F1771C0: ["uVar3 = param_2 ^ param_1", "FUN_6f1794a0(uVar3,&local_10)",
                     "FUN_6f178870(uVar3,0,0)", "puVar2[6] = param_1",
                     "puVar2[7] = param_2", "puVar2[8] = local_8"],
        0x6F17A320: ["*(int *)(param_1 + 8) != 0",
                     "*(undefined4 *)(param_1 + 4) = 0"],
        0x6F178090: ["*(undefined4 *)(in_ECX + 0x24) = 3", "FUN_6f179f40(4)",
                     "*piVar3 = 4", "piVar3[2] = ~(uint)piVar1"],
        0x6F178CD0: ["0x1ffe < *(uint *)(in_ECX + 0x24)",
                     "0xd < *(uint *)(in_ECX + 0x10)",
                     "FUN_6f177960(*(uint *)(in_ECX + 0x24) * 2 + 2)"],
        0x6F33D940: ["FUN_6f144c10()", "FUN_6f32f200(4,1)", "FUN_6f145dc0()",
                     "FUN_6f32f200(3,1)"],
        0x6F33A300: ["*(int *)(in_ECX + 8) != 0", "FUN_6f04f1a0()",
                     "*(int *)(in_ECX + 0x1d0) = in_ECX"],
        0x6F33BA00: ["in_ECX[0x73] != 0", "DAT_6fb694a4 & 8",
                     "master sounds disabled, aborting",
                     "FUN_6f32f200((in_ECX[0x73] == 0) * '\\x02' + '\\x06',1)",
                     "Sound: %s has 0 volume.", "FUN_6f145020(in_ECX + 0x50",
                     "FUN_6f32a9b0()", "FUN_6f144b30()",
                     "FUN_6f32f200(2 - (uint)(in_EDX != 0),1)"],
        0x6F33D2A0: ["FUN_6f33d1a0(0,in_ECX)"],
        0x6F339BE0: ["DAT_6fbe61d0", "FUN_6f057790()", "FUN_6f33a250()",
                     "DAT_6fb69494 = 1", "DAT_6fbe61d4 = 1000",
                     "DAT_6fbe5b54 = 1", "FUN_6f057d50(0x3d4ccccd)"],
        0x6F32F420: ["FUN_6f32f820(&DAT_6fbe5fe4,0)"],
        0x6F18CAB0: ["FUN_6f04f870()", "FUN_6f04f7a0(0)", "FUN_6f04f840()",
                     "FUN_6f18cb00()", "\"SysMessage.cpp\",0x94"],
        0x6F32B530: ["in_ECX[4] = 0", "FUN_6f33ef90()", "param_1 == 0"],
        0x6F332C00: ["*(int *)(in_ECX + 0x24) == -1", "Ordinal_590(param_1)",
                     "*(uint *)(iVar1 + 4) == uVar2",
                     "Ordinal_509(*(undefined4 *)(iVar1 + 0x18),param_1,0x7fffffff)"],
        0x6F31F1B0: ["*(uint *)(in_ECX + 0x1c) < 0x1a", "FUN_6f145820()",
                     "FUN_6f145720()"],
        0x6F78A7B0: ["in_EDX == 0", "*param_2 = in_ECX * 4",
                     "Ordinal_401(uVar3,\"Param.cpp\",0x33,0)"],
        0x6F78A820: ["return *(int *)(param_1 + in_EDX * 4) + in_ECX",
                     "return in_ECX + in_EDX * 4"],
        0x6F78A730: ["Ordinal_401(sVar1 + param_2,\"Param.cpp\",0x15,0)",
                     "Ordinal_403(*in_ECX,\"Param.cpp\",0x1a,0)",
                     "*in_ECX = _Dst", "*in_EDX = sVar1 + param_2"],
        0x6F178870: ["in_ECX[9] == -1", "FUN_6f178150()", "FUN_6f178df0(uVar5)",
                     "(**(code **)(*in_ECX + 4))(in_ECX[7] + uVar5 * 0xc,param_2,param_3)"],
        0x6F178220: ["in_ECX[4] = 0", "param_1 == 0",
                     "(**(code **)*in_ECX)(iVar3)"],
        0x6F1782B0: ["in_ECX[4] = 0", "FUN_6f17a4f0()"],
        0x6F178060: ["FUN_6f178220(0)", "FUN_6f1782b0(0)"],
    }
    for addr, lines in pc_expect.items():
        tag, idx = PC_JOB[addr]
        check("g5:tool-pc %x" % addr, tool_of(tag, idx) == "procedure_pseudo_code")
        pc = nr(tag, idx)
        if not isinstance(pc, str):
            pc = json.dumps(pc)
        for ln in lines:
            check("g5:pc %x %s" % (addr, ln[:28]), ln in pc, ln)


def verify_adjudication():
    # xrefs 全普查 16 站
    x = nr("e", 0)
    check("g6:xrefs-16", isinstance(x, list) and len(x) == 16, json.dumps(x)[:300])
    for site in ["0x6f33a05a", "0x6f7362a9", "0x6f35d2ff", "0x6f707f3a",
                 "0x6f743acf", "0x6f743b00"]:
        check("g6:xref %s" % site, site in x)
    # 裁定两体界已在 g1（BODIES 6f736200 + g1:6f736280-ranges）
    # 主表/链头 xrefs
    x8c = nr("e", 3)
    check("g6:xref-3c8c", x8c == ["0x6f005380", "0x6f178062", "0x6f1792bb",
                                  "0x6f179d68", "0x6f179e88", "0x6f179e9e",
                                  "0x6f179ea3", "0x6f179ef5", "0x6f179f01",
                                  "0x6f179f0c", "0x6f179f11", "0x6f945aa2",
                                  "0x6f945aae"], json.dumps(x8c)[:400])
    x98 = nr("e", 4)
    check("g6:xref-3c98", x98 == ["0x6f179e62", "0x6f945add", "0x6f945afd",
                                  "0x6f945b0f"], json.dumps(x98)[:200])
    # BSS 静息态全零
    rb = nr("e", 5)
    check("g6:bss-zero", rb["bytes_hex"] == "00" * 16 and rb["complete"] is True,
          rb.get("bytes_hex"))


def verify_strings():
    rb1 = nr("f", 15)
    check("g7:str-1", rb1["bytes_hex"] == "310000007465787175616c6974790000",
          rb1.get("bytes_hex"))
    rb2 = nr("f", 16)
    check("g7:str-true", rb2["bytes_hex"] == "74727565000000006f6e000004caac6f",
          rb2.get("bytes_hex"))
    rb3 = nr("f", 17)
    check("g7:str-on", rb3["bytes_hex"] == "6f6e000004caac6fe0af786fe0b1786f",
          rb3.get("bytes_hex"))


def build_summary():
    w("== E-0279h AUDIO-EV8 摘要（SM 分发参数解析体＋表内层七体＋callee 下游十体＋勘误裁定④＋释放面⑤补证）")
    w("== 探针 evidence/parsers/probe_e0279h_audio_ev8.py  自检 %d/%d PASS" % (globals()["OK"], globals()["TOTAL"]))
    w("== raw 九件 sha256 锚：")
    for fname in RAWS:
        w("   %s  %s" % (fname, RAW_SHA[fname]))
    w("== 数据源：REA 共享热桥 Ghidra 12.1.4，Game.dll e04d1716…0c3a（哈希门由 raw subject 断言）；")
    w("   零桥无 War3.exe 启动/attach/运行期探针/视觉判读；job 九件 evidence/jobs/audio-ev8a..ev8i-*.json。")
    w("")
    w("§A 分发参数解析体 FUN_6f78a8c0 体级（X 快照值 8/3/4 业务语义解锁＝增补⑲⑤① 收口）")
    w("  A1 体界 [0x6f78a8c0,0x6f78abb8) 761B 51blk；callers=[0x6f179230] 唯一＝SM 分发主入口")
    w("     全引擎唯一消费站；callees={EXTERNAL:0x12b/0x13c/0x145(CRT strtoul/atof/atoi IAT),")
    w("     Ordinal_401/403/504/506/508/509 thunk 族(0x6f1205ce/628/68e/6e2/70c/682), 6f78a730/6f78a7b0/6f78a820}。")
    w("  A2 ABI＝(ECX=strtok 上下文值〔命令名后剩余串〕, 栈:[旗, 类型码数组(+0x24), 缺省数组(+0x28),")
    w("     缺省开关(+0x2c), &args缓冲(param_5), &缓冲尺寸(param_6), &串区缓冲(param_7)]) RET 0x1c；")
    w("     返 1 成功/0 失败。dispatch 侧继承链（ev7e raw）：0x6f179277 MOV [EBP-0xAC],ESI＝strtok_s 上下文")
    w("     →0x6f17927e LEA EAX,[EBP-0xAC] 首分词（命令名 token）→0x6f17930b MOV ECX,[EBP-0xAC]")
    w("     →0x6f179337 CALL＝6f78a8c0 入口 0x6f78a8c9/cd PUSH ECX/MOV [EBP-0x20],ECX 复制本地帧续分词")
    w("     ＝每命令独立解析全参、状态不回传 dispatch。")
    w("  A3 参数类型码表（+0x24 快照块逐 dword switch，跳表 [EAX*4+0x6f78abbc]，spec∈2..8 否则失败）：")
    w("     2＝串布尔：Ordinal_508(0x6f12070c) 比对 \"1\"@0x6f95135c、Ordinal_509(0x6f120682) 比对")
    w("        \"true\"@0x6fa5d120/\"on\"@0x6fa5d128（0x7fffffff 上限）——命中任一→存 1（位形 1.4013e-45")
    w("        ＝整型 store 浮点读），全未命中→存 0（0x6f78aa3f/aa33 双站钉）")
    w("     3＝strtoul(s,0,0)（IAT [0x6f94e39c]）无符号整；4＝atof（IAT [0x6f94e404]）浮点")
    w("        （FSTP/MOVSS 存槽）；5＝atoi（IAT [0x6f94e3e0]）整")
    w("     8＝字符串：spec_copy[i]=串区偏移登记（0x6f78aad3 MOV [EAX],ECX）→FUN_6f78a730(token,len+1)")
    w("        追加串区（ECX=param_7=&串区, EDX=&尺寸）；第二遍扫描 0x6f78ab10..2c spec_copy[i]!=-1→")
    w("        *slot=串区基址+偏移＝char* 写入。")
    w("  A4 SM 站 X 值语义定谳＝8→1 个字符串参、3→1 个 strtoul 整参、4→1 个 atof 浮点参")
    w("     （+0x20＝参数个数〔旗语义升级＝非布尔旗〕，+0x24 快照块＝类型码数组；")
    w("     ps/ptm/SMLoadCustomSLK/SMEnvironment＝{8} 串参，SMEnable/SMDisable/SMVerbose/ChannelVolume")
    w("     ＝{3} 整参，SM3DVolumeScale＝{4} 浮点参）。e0279d 旧模型「+0x24/28/2c 帮助串」勘正＝")
    w("     {+0x24 类型码数组快照, +0x28 缺省值数组, +0x2c 缺省开关}（SM 站后两者恒 NULL/0）。")
    w("  A5 缺省面＝token 耗尽且 param_4(+0x2c)!=0→bVar4=1 后续参数拷缺省数组槽")
    w("     （FUN_6f78a820(param_3 缺省数组, ECX=param_4, EDX=i)）；param_4==0（SM 恒）→缺参＝")
    w("     解析失败返 0（dispatch 静默返 0，无 \"Invalid command\" 报文——该报文仅查表 miss 路径）。")
    w("  A6 助体三件：FUN_6f78a7b0(ECX=旗, EDX=缺省数组, 栈:[&缓冲出参,&尺寸出参])＝分配")
    w("     （count*4 或 max(defaults[i]+4)，Ordinal_401(\"Param.cpp\",0x33)）；FUN_6f78a820(缺省数组,")
    w("     ECX=基址, EDX=i)＝值槽寻址（缺省数组 NULL→基址+i*4；非 NULL→缺省数组[i]+基址＝变长槽）；")
    w("     FUN_6f78a730(串,len+1, ECX=&串区, EDX=&尺寸)＝追加式串区 grow（Ordinal_401 0x15＋memcpy")
    w("     旧块＋Ordinal_403 0x1a＋尾接）。失败路径＝Ordinal_403 释放 spec_copy/工作缓冲/args 缓冲/")
    w("     串区四块（0x102/0x103/0x105/0x106 站）＋三出参清零返 0。")
    w("")
    w("§B 第二表 0x6fbe3cb4 内层＋写表第二 caller＋主表惰建/扩容（增补⑲⑤②③⑤ 收口；七体＋补件两体）")
    w("  B1 FUN_6f179d20 体界 35B 1blk＝哈希先行 trampoline：ABI=(ECX=旗, EDX=X 槽址,")
    w("     栈:[哈希低,哈希高,0,回调,0,标签])→MOV EDX,ECX/XOR ECX,ECX/CALL FUN_6f179d50＝")
    w("     转传 (ECX=0＝名串 NULL, EDX=旗, 栈同序)＝节点 +0x38 名串=NULL 注册形。callers 恰 18＝")
    w("     {0x6f35cff0..0x6f35d610 0x6f35dxxx 族}（E-0266 弃权确认族宿主域）；代表站 FUN_6f35d610")
    w("     两站 byte 钉：0x6f35d673/0x6f35d68d XOR EDX,EDX＋0x6f35d675/0x6f35d68f XOR ECX,ECX＝")
    w("     旗=0、X=NULL；哈希源 FUN_6f324070(ECX=0x6f98daf0, EDX=0x6f98db90/0x6f98db94)→EAX:EDX")
    w("     二元组（E-0266 在档 CNetCommandCheatDefeat/Victory 对合）；回调 0x6f35d7b0/0x6f35dcf0")
    w("     （E-0266 在档）；弃权族注册旗=0＝与 SMReload 同零参形。")
    w("  B2 FUN_6f179410 138B 11blk＝第二表按标签串查找（ECX=表，mask==-1 早退返 0；Ordinal_590(标签)")
    w("     串哈希→桶链；node+0x00==哈希 ∧ node+0x14==标签（Ordinal_509 比对））；")
    w("     callers={0x6f177160 intern, 0x6f179980 清理}。")
    w("  B3 FUN_6f1794a0 85B 10blk＝第二表按命令键查找（键=哈希高^低；node+0x00==键 ∧ node+0x18/+0x1c")
    w("     ==哈希二元组）；callers={0x6f1771c0, 0x6f177690, 0x6f179980, 0x6f1799e0}（后两件＝")
    w("     EV7 未覆盖旁站＝沿留）。")
    w("  B4 FUN_6f1771c0 89B 3blk＝第二表命令条目挂载（FUN_6f1794a0 miss→FUN_6f178870(键,0,0)")
    w("     GetOrAdd→节点 {+0x00 键, +0x18 哈希低, +0x1c 哈希高, +0x20 名串}）；callers=[0x6f177160] 唯一。")
    w("  B5 FUN_6f17a320 121B 12blk＝第二表节点摘除（[节点+8]!=0 门→+0x04/+0x08 桶链对与")
    w("     +0x0c/+0x10 MRU 链对修复清零＝主表 FUN_6f17a2a0 同布局同构）；callers={0x6f177690,")
    w("     0x6f1776c0, 0x6f179980, 0x6f1799e0}。")
    w("  B6 FUN_6f178090 85B 5blk＝主表惰建（mask [ECX+0x24]=3 起步＝4 桶；FUN_6f179f40(4)；")
    w("     空桶自链哨兵 {*bucket=4, bucket[1]=&bucket[1], bucket[2]=~&bucket[1]}）；")
    w("     callers=[0x6f178730 主表 GetOrAdd] 唯一。")
    w("  B7 FUN_6f178cd0 137B 13blk＝扩容触发（mask>0x1ffe 早退返 0＝8191 桶上限；计数 [ECX+0x10]")
    w("     <4→0 else -=3；param 桶链逐节点 ++，>0xd(13)→[ECX+0x10]=0＋FUN_6f177960(mask*2+2)＝")
    w("     桶数倍增＋2；返 1）；callers=[0x6f178730] 唯一＝GetOrAdd 每 insert 检查。")
    w("  B8 补件 FUN_6f178870 156B 13blk＝内层表 GetOrAdd 同族（mask==-1→FUN_6f178150；")
    w("     FUN_6f178df0 扩容检查；vt+4 虚槽查建；freelist [ECX+8] 弹出＋MRU 插头）＝6f178730")
    w("     主表 GetOrAdd 同模板异实例。")
    w("")
    w("§C callee 下游十体（增补⑲⑤④「按需深潜面」收口；＋在档零重证两件）")
    w("  C1 FUN_6f33d940 57B 6blk＝按旗选类停播体（ECX=对象, EDX=旗；EDX!=0∧FUN_6f144c10→")
    w("     FUN_6f32f200(4,1)；else FUN_6f145dc0＋FUN_6f32f200(3,1)）＝E-0129 停止链")
    w("     「FUN_6f32f200(类,1) 按类停」体级闭合；callers 恰 9＝{0x6f22c100,0x6f2ee490,0x6f2ee650,")
    w("     0x6f32de80,0x6f335b70,0x6f33bb90 ptm,0x6f33d870 音乐全停,0x6f33e200,0x6f33f980}。")
    w("  C2 FUN_6f33a300 60B 9blk＝延迟释放/引用计数体（[ECX+8]!=0 门；FUN_6f144c10()==0→")
    w("     FUN_6f04f1a0()；[ECX+0x1d0]!=0∧[ECX+4]>1→FUN_6f04f1a0()；[ECX+0x1d0]=ECX 自引用登记）；")
    w("     callers 恰 9（含 ptm/音乐全停，多 0x6f21d3d0）。")
    w("  C3 FUN_6f33ba00 398B 24blk＝起播裁决体（ECX=声音对象）：[ECX+0x1cc]!=0→类旗 8 else 3；")
    w("     master 门 [0x6fb694a4]&8==0→虚槽 [SM vt+0xc](SM,0,\"master sounds disabled, aborting\")")
    w("     ＝VERBOSE 虚槽报告站（EV7 E5 VERBOSE 链对合）；类别门组 ([+0x1c]&2 vs 0x10 / &0x10 vs")
    w("     0x20 / &8 vs 0x400)→虚槽 [vt+0x10]()；FUN_6f144c10 判定→FUN_6f32f200(类,1) 停播回退；")
    w("     起播支 [ECX+0x1d0]=0→FUN_6f32a9b0→FUN_6f144b30→音量 0 告警 FUN_6f18ce10(4,")
    w("     \"Sound: %s has 0 volume.\")（E-0129 事实⑥ 对合）→FUN_6f145020(&obj+0x50, SM, -1)→")
    w("     返 3→FUN_6f32f200(0,1)；尾 FUN_6f32f200(2-(EDX!=0),1)。callers={0x6f222a00,0x6f2e91e0,")
    w("     0x6f2edb00 E-0129 事实⑥ 循环帧站,0x6f33bb90 ptm,0x6f33e200}。")
    w("  C4 FUN_6f33d2a0 18B 1blk＝薄宿主尾转传 FUN_6f33d1a0(0,ECX)；callers={0x6f1f7050,0x6f33bb90}。")
    w("  C5 FUN_6f339be0 115B 7blk＝收尾体（挂起句柄 DAT_6fbe61d0/61cc 非 0→FUN_6f057790 杀柄＋清零；")
    w("     FUN_6f33a250()!=0→DAT_6fb69494=1＋DAT_6fbe61d4=1000＋DAT_6fbe5b54=1＋")
    w("     DAT_6fbe61cc=FUN_6f057d50(0x3d4ccccd=0.08f)＝屏乐定时重布防（E-0129 事实⑤ 同值 0.08f））；")
    w("     callers=[0x6f33bb90 ptm] 唯一。")
    w("  C6 FUN_6f32f420 22B 4blk＝SLK 路径装载薄壳（ECX=名串非空→FUN_6f32f820(&DAT_6fbe5fe4,0)＝")
    w("     固定对象 0x6fbe5fe4 装载调用——与 SMUnloadCustomSLK 固定对象同址）；callers=[0x6f33a6d0] 唯一。")
    w("  C7 FUN_6f18cab0 72B 3blk＝SysMessage.cpp 消息派发体（FUN_6f04f870 门→FUN_6f04f7a0(0)+")
    w("     FUN_6f04f840+FUN_6f18cb00+Ordinal_403(buf,\"SysMessage.cpp\",0x94)）；callers={0x6f0943d0,")
    w("     0x6f186170,0x6f186a90,0x6f33a6d0}＝E-0297「内容装载完成终化」语境 join 确证。")
    w("  C8 FUN_6f32b530 143B 13blk＝TSHashTable removeAll(param) 同族（[表+0x10]=0＋FUN_6f33ef90＋")
    w("     桶链遍历；param==0→虚槽 [vt+0](节点)；非 0→摘链回 freelist）＝固定对象 0x6fbe5fe4 表清空；")
    w("     callers={0x6f31ae80,0x6f321d90,0x6f32fb20 SMReload callee,0x6f33d9d0 SMUnloadCustomSLK")
    w("     callee}＝SMReload/SMUnloadCustomSLK 共用清空通道。")
    w("  C9 FUN_6f332c00 115B 8blk＝环境表按串查找体（ECX=0x6fbe601c 表，mask==-1→0；Ordinal_590(名)")
    w("     →桶链；node+0x04==哈希 ∧ node+0x18==名（Ordinal_509））；callers=[0x6f33afa0] 唯一。")
    w("  C10 FUN_6f31f1b0 28B 3blk＝环境施加薄壳（[节点+0x1c]<0x1a(26) 门→FUN_6f145820＋")
    w("     FUN_6f145720）；callers=[0x6f33afa0] 唯一。")
    w("  C11 在档零重证两件：FUN_6f339670＝E-0149（HLOOPINGSOUND 工厂 864B）/E-0324（flags&0xbe==0")
    w("     →|0x80＋fadeIn/fadeOut 经 6f31fe20 max(u32,1) 夹取）/E-0129 事实⑥/E-0283 位字消费表；")
    w("     FUN_6f057d50＝E-0170（建柄包装 asm 体级在档：ECX=thunk、EDX=CEventTimer、6f04efb0 取键→")
    w("     6f060690 入队）。")
    w("")
    w("§D 勘误裁定④＝e0279f「邻接宿主第三件 0x6f736200」应勘正为 FUN_6f736280（三通道定谳）")
    w("  D1 xrefs(0x6f179ce0) 全普查 16 站＝11 SM 站（0x6f33a05a..0x6f33a18a）＋{0x6f35d2ff,")
    w("     0x6f707f3a, 0x6f7362a9, 0x6f743acf, 0x6f743b00}；0x6f7362a9＝争议站。")
    w("  D2 byte 钉（ev8g inspect_native_instruction@0x6f7362a9）：e8 32 3a a4 ff＝CALL 0x6f179ce0")
    w("     （5B 直调）。")
    w("  D3 体界裁定：FUN_6f736200＝[0x6f736200,0x6f73627c) 125B 9blk（不含站；E-0300 在档体＝")
    w("     地形注册表追加 API，callee 零 6f179ce0）；FUN_6f736280＝[0x6f736280,0x6f7362b9)∪")
    w("     [0x6f7362c0,0x6f7362ea) 101B 7blk 两段（含站）；resolve_containing_procedure(0x6f7362a9)")
    w("     ＝FUN_6f736280。")
    w("  D4 裁定＝e0279f 摘要「邻接 5 站宿主第三件 0x6f736200」记法勘正为 FUN_6f736280；")
    w("     0x6f736200＝独立真身仍在档不涉及；capstone 归因错位机理＝0x6f73627c..0x6f736280 间隙")
    w("     函数边界未被线性扫描识别。e0279f 摘要受影响行归其域窗勘误（本件 sha 锁不改）。")
    w("")
    w("§E +0x24 释放面⑤＝维持「泄漏面静态不可证」＋材料升级（增补⑲⑤⑥ 收口）")
    w("  E1 清空入口 FUN_6f178060 25B＝主表+第二表双 removeAll(0)（byte 钉：PUSH 0/MOV ECX,")
    w("     0x6fbe3c8c/CALL FUN_6f178220＋PUSH 0/MOV ECX,0x6fbe3cb4/CALL FUN_6f1782b0/RET）；")
    w("     callers=[0x6f174d50] 唯一，FUN_6f174d50 自身 callers=[]（非 E8 直调进入形态登记）。")
    w("  E2 FUN_6f178220/6f1782b0 各 143B 13blk 双表同构 removeAll(param)＝[表+0x10] 计数清零＋")
    w("     FUN_6f17a4a0/6f17a4f0 复位＋桶链遍历：param==0→虚槽 [vt+0](节点)（节点释放唯一静态可见")
    w("     通道）；param!=0→摘链回 freelist 不释放。")
    w("  E3 重复注册 +0x24 覆写面汇编级复核（ev7a 写表体 0x6f179db7..e3）：param_3 非 0→重新")
    w("     Ordinal_401(旗*4,\"Param..\"@0x6f9643c0,0x49e) 分配＋memcpy 写 [EDI+0x24]＝旧块指针直接")
    w("     被覆盖、无 Ordinal_403 站＝**维持「泄漏面静态不可证」（vt+0 虚槽目标＝运行期 vtable")
    w("     静态不可解）**；+0x28/+0x2c 拷贝臂同构面（0x4a6/0x4ae 站）。")
    w("  E4 DAT_6fbe3c8c xrefs 13 站＝{0x6f005380(数据带 not_in_procedure), 0x6f178062 清空入口,")
    w("     0x6f1792bb 分发, 0x6f179d68 写表, 0x6f179e88..f11 注销六站, 0x6f945aa2/ae(数据带)}；")
    w("     0x6fbe3c98 链头 xrefs 4 站＝{0x6f179e62 注销, 0x6f945add/afd/b0f 数据带}；")
    w("     0x6fbe3c88..c97 16B read_bytes 全零＝BSS 静息态（表对象运行期建）实证。")
    w("")
    w("§F 适用范围与未决")
    w("  F1 适用范围：静态体级（REA Ghidra 12.1.4 normalized_result 伪码/汇编/info/调用面/xrefs/")
    w("     read_bytes 机械转录）＋真字节 hex 钉值。控制台运行期输入输出行为、CRT strtoul/atof/atoi")
    w("     实现体、Storm Ordinal_590 串哈希函数体归 TR-HARNESS/Storm 域。")
    w("  F2 未决（沿留移交，低优）：")
    w("     ① FUN_6f33ba00 下游四体（FUN_6f32a9b0/6f144b30/6f145020/6f18ce10）；")
    w("     ② FUN_6f33d1a0（6f33d2a0 目标体）＋FUN_6f33a250（6f339be0 门源）＋FUN_6f144c10")
    w("        （C1/C2/C3 共同判定门源，全库高频）；")
    w("     ③ FUN_6f31f1b0 下游（FUN_6f145820/6f145720）＋FUN_6f32f820（C6 目标体）＋FUN_6f18cb00")
    w("        （C7 下游）；")
    w("     ④ 表族助体（FUN_6f178df0/6f178150/6f1787d0/6f177960/6f179f40/6f17a4a0/6f17a4f0）＋")
    w("        第二表旁站（FUN_6f177690/6f1776c0/6f1799e0）＋FUN_6f78a840（6f78a7b0 第二 caller＝")
    w("        参数解析变体宿主候选）；")
    w("     ⑤ FUN_6f174d50（清空入口 caller，callers=[]＝非 E8 直调进入形态）与其上游；")
    w("     ⑥ X 类型码 2/5 的现役用户宿主（全库 X 槽值域 8/3/4；2/5 仅非 SM 宿主可达＝5 邻接宿主")
    w("        {0x6f35d2d0 族/0x6f707f00/0x6f736280/0x6f743aa0/0x6f743ae0} 注册带）；")
    w("     ⑦ FUN_6f324070 哈希源槽值域（0x6f98daf0/0x6f98db90/0x6f98db94 数据带，E-0266 域）。")
    w("")
    w("自检 %d/%d PASS" % (globals()["OK"], globals()["TOTAL"]))


def main():
    load_raw()
    digest_gate()
    verify_bodies()
    verify_asm_pins()
    verify_callers_callees()
    verify_pc_pins()
    verify_adjudication()
    verify_strings()
    globals()["TOTAL"] = len(CHECKS)
    globals()["OK"] = sum(1 for _n, good in CHECKS if good)
    build_summary()  # AUDIO-REG-FIX-W 2026-12-12：补 main() 缺失的 build_summary() 调用（旧缺致 --write 落盘 1B 空标记）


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
        print("SELFTEST %d/%d FAIL" % (ok, total))
        sys.exit(1)
