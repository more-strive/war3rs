# -*- coding: utf-8 -*-
# R305 探针（RENDER-STORMTARG3-EV·probe_render_stormtarg3_ev.py）：R304 节沿留移交①兑现
# ＝三阶新靶 6 枚 own-body 逐句展开＝extent live==PIN（4 首钉＋0x1503ae30 e0134 既档 join
#   ＋0x1503ba80 e0221 既档真界 join〔naive walk 缝合假界越界勘注＝真界以 e0221 为准＝R644 同谱
#   ·指令计数 195（档·不含尾 ret 读法）vs 196（本刀 bounded 全含尾 ret）＝差 1 笔如实登记〕）
#   ＋全 SEQ 逐句清单＋census 三通道＋出站 call 表（t3t/t29t/t19t/newt4）＋ord 身份
#   {#503 ac60/#578 ae30 导出表机读＋e0033/e0006 既档 join}＋内点入身体形 1 枚
#   （efec ⊂ ef8d＝R304 targ29 体）＋NEWT29 双向 census 交叉核 misses=0＋克隆族恰 0
#   ＝newt4 {0x1503a3f0＝e0331 既档承档（#578 引擎委托体）·0x1503fb4c＝四阶新靶登记}
# ＝域词不猜·机读形登记（取证窗续棒·Storm.dll 语料零桥直读＝纯 PE 文件解析机读·零新
#   REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自 Storm.dll 机械读数注入（builder .local/stormtarg3-ev-r305/
#   build_stormtarg3.py→facts13.json·join 常量自 probe_render_stormtarg2_ev.py PIN ast
#   提取＝R304 NEWT29 6 靶登记＋ORDER29/ORDER19/HOSTS19/SIXSPAN），零手抄。
import argparse
import hashlib
import os
import re
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(5):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))

sys.stdout.reconfigure(encoding="utf-8")
STORM = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
sdata = open(STORM, "rb").read()
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-stormtarg3-ev.txt")

# 既档 doc-join 常量（自 e0134/e0221 机械摘录·非手抄机读）：ae30 extent/shell＝e0134 既档
# （[0x1503ae30,0x1503ae64) 参数校验壳）；ba80 真界＝e0221 既档（[0x1503ba80,0x1503bc76)
# 195 指令 ret 4 @0x1503bc73·哈希核）＝naive walk 缝合假界越界勘注（真界以 e0221 为准）。
E0134_JOIN = {"end": 0x1503ae64}
E0221_JOIN = {"end": 0x1503bc76, "insns_doc": 195, "ret_site": 0x1503bc73}

pe_off = struct.unpack_from("<I", sdata, 0x3C)[0]
opt_off = pe_off + 24
image_base = struct.unpack_from("<I", sdata, opt_off + 28)[0]
sec_off = opt_off + struct.unpack_from("<H", sdata, pe_off + 20)[0]
nsec = struct.unpack_from("<H", sdata, pe_off + 6)[0]
secs = []
for i in range(nsec):
    sname = sdata[sec_off + i * 40: sec_off + i * 40 + 8].rstrip(b"\x00").decode()
    vsz, va, rsz, roff = struct.unpack_from("<IIII", sdata, sec_off + i * 40 + 8)
    secs.append((sname, va, max(vsz, rsz), roff, rsz))
tva, tvsz, troff, trsz = secs[0][1], secs[0][2], secs[0][3], secs[0][4]
TBs = sdata[troff:troff + trsz]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

CHECKS = []
FAILS = []


def check(cond, msg):
    CHECKS.append(bool(cond))
    if not cond:
        FAILS.append(msg)
    return bool(cond)


OUT = []


def A(s):
    OUT.append(s)
    print(s)


def rva2off(rva):
    for sname, va, sz, roff, rsz in secs:
        if va <= rva < va + sz:
            o = roff + (rva - va)
            if roff <= o < roff + rsz:
                return o
    return None


def rb_rva(rva, n):
    o = rva2off(rva)
    return sdata[o:o + n] if o is not None else b""


def cc_run_fwd(rva, cap=512):
    b = rb_rva(rva, cap)
    n = 0
    while n < len(b) and b[n] == 0xCC:
        n += 1
    return n


def cc_run_back(rva, cap=512):
    o = rva2off(rva)
    n = 0
    while n < cap and o - 1 - n >= 0 and sdata[o - 1 - n] == 0xCC:
        n += 1
    return n


def body_walk(start_rva, cap=12000):
    insns, va = [], start_rva
    b0 = rb_rva(start_rva, 1)
    if not b0 or b0 == bytes([0xCC]):
        return insns, va, "cc_wall"
    while va - start_rva < cap:
        b = rb_rva(va, 16)
        if not b or b[0] == 0xCC:
            return insns, va, "cc_wall"
        ins = next(md.disasm(b, image_base + va))
        nxt_rva = va + ins.size
        if ins.mnemonic == "ret":
            insns.append((ins.address - (image_base + start_rva), ins.bytes.hex(), ins.mnemonic, ins.op_str))
            if rb_rva(nxt_rva, 1) == bytes([0xCC]):
                return insns, nxt_rva, "ret%s_cc" % ins.op_str
            va = nxt_rva
            continue
        insns.append((ins.address - (image_base + start_rva), ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va = nxt_rva
    return insns, va, "too_long"


def pin(start_rva):
    pre = cc_run_back(start_rva)
    insns, end, form = body_walk(start_rva)
    post = cc_run_fwd(end)
    size = end - start_rva
    blob = rb_rva(start_rva, size)
    return {
        "start": "0x%x" % (image_base + start_rva), "end": "0x%x" % (image_base + end),
        "size": size, "insns_n": len(insns), "form": form,
        "sha256": hashlib.sha256(blob).hexdigest(),
        "pre_cc": pre, "prev_tail3": rb_rva(start_rva - 3, 3).hex(),
        "post_cc": post, "next_head8": rb_rva(end + post, 8).hex(),
        "head8": rb_rva(start_rva, 8).hex(), "head16": rb_rva(start_rva, 16).hex(),
    }, insns


def census(target_va):
    target_rva = target_va - image_base
    e8, e9 = [], []
    for i in range(len(TBs) - 4):
        if TBs[i] in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", TBs, i + 1)[0]
            if tva + i + 5 + rel == target_rva:
                (e8 if TBs[i] == 0xE8 else e9).append(tva + i)
    dw = []
    pat = struct.pack("<I", target_rva)
    j = sdata.find(pat)
    while j >= 0:
        rva = None
        for sname, va, sz, roff, rsz in secs:
            if roff <= j < roff + rsz:
                rva = va + (j - roff)
        dw.append(("0x%x" % (image_base + rva)) if rva is not None else None)
        j = sdata.find(pat, j + 1)
    return e8, e9, [x for x in dw if x]


def export_table():
    exp_rva = struct.unpack_from("<I", sdata, opt_off + 96)[0]
    exp_off = None
    for sname, va, sz, roff, rsz in secs:
        if va <= exp_rva < va + sz:
            exp_off = roff + (exp_rva - va)
    base = struct.unpack_from("<I", sdata, exp_off + 16)[0]
    nfuncs = struct.unpack_from("<I", sdata, exp_off + 20)[0]
    nnames = struct.unpack_from("<I", sdata, exp_off + 24)[0]
    eat_rva = struct.unpack_from("<I", sdata, exp_off + 28)[0]
    eat_off = None
    for sname, va, sz, roff, rsz in secs:
        if va <= eat_rva < va + sz:
            eat_off = roff + (eat_rva - va)
    m = {}
    for i in range(nfuncs):
        fn_rva = struct.unpack_from("<I", sdata, eat_off + i * 4)[0]
        if fn_rva:
            m[base + i] = fn_rva
    return base, nfuncs, nnames, m


GATE_KEYS = ["0x15056f7c", "0x15057388", "0x15055368", "0x15056f74"]

PIN = {
 "BASE_STORM": {
  "sha256": "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
 },
 "BODIES": {
  "0x1503ac60": {
   "pin": {
    "end": "0x1503ae2a",
    "form": "ret0xc_cc",
    "head16": "558bec8b55088bcaf7d9538b5d0c1bc9",
    "head8": "558bec8b55088bca",
    "insns_n": 180,
    "next_head8": "558bec8b4d088b55",
    "post_cc": 6,
    "pre_cc": 13,
    "prev_tail3": "cccccc",
    "sha256": "0f18d7673b398006c75b86fd56f834e34ff8c6df6e1d323ea0c0154ad163b776",
    "size": 458,
    "start": "0x1503ac60"
   },
   "seq": [
    [
     0,
     "55",
     "push",
     "ebp"
    ],
    [
     1,
     "8bec",
     "mov",
     "ebp, esp"
    ],
    [
     3,
     "8b5508",
     "mov",
     "edx, dword ptr [ebp + 8]"
    ],
    [
     6,
     "8bca",
     "mov",
     "ecx, edx"
    ],
    [
     8,
     "f7d9",
     "neg",
     "ecx"
    ],
    [
     10,
     "53",
     "push",
     "ebx"
    ],
    [
     11,
     "8b5d0c",
     "mov",
     "ebx, dword ptr [ebp + 0xc]"
    ],
    [
     14,
     "1bc9",
     "sbb",
     "ecx, ecx"
    ],
    [
     16,
     "8bc3",
     "mov",
     "eax, ebx"
    ],
    [
     18,
     "f7d8",
     "neg",
     "eax"
    ],
    [
     20,
     "1bc0",
     "sbb",
     "eax, eax"
    ],
    [
     22,
     "85c8",
     "test",
     "eax, ecx"
    ],
    [
     24,
     "750e",
     "jne",
     "0x1503ac88"
    ],
    [
     26,
     "6a57",
     "push",
     "0x57"
    ],
    [
     28,
     "e8ef2afeff",
     "call",
     "0x1501d770"
    ],
    [
     33,
     "33c0",
     "xor",
     "eax, eax"
    ],
    [
     35,
     "5b",
     "pop",
     "ebx"
    ],
    [
     36,
     "5d",
     "pop",
     "ebp"
    ],
    [
     37,
     "c20c00",
     "ret",
     "0xc"
    ],
    [
     40,
     "8b4510",
     "mov",
     "eax, dword ptr [ebp + 0x10]"
    ],
    [
     43,
     "85c0",
     "test",
     "eax, eax"
    ],
    [
     45,
     "74f2",
     "je",
     "0x1503ac81"
    ],
    [
     47,
     "56",
     "push",
     "esi"
    ],
    [
     48,
     "57",
     "push",
     "edi"
    ],
    [
     49,
     "8d78ff",
     "lea",
     "edi, [eax - 1]"
    ],
    [
     52,
     "83ceff",
     "or",
     "esi, 0xffffffff"
    ],
    [
     55,
     "03fa",
     "add",
     "edi, edx"
    ],
    [
     57,
     "8bca",
     "mov",
     "ecx, edx"
    ],
    [
     59,
     "3dffffff7f",
     "cmp",
     "eax, 0x7fffffff"
    ],
    [
     64,
     "7403",
     "je",
     "0x1503aca5"
    ],
    [
     66,
     "c60700",
     "mov",
     "byte ptr [edi], 0"
    ],
    [
     69,
     "f6c203",
     "test",
     "dl, 3"
    ],
    [
     72,
     "7416",
     "je",
     "0x1503acc0"
    ],
    [
     74,
     "8d9b00000000",
     "lea",
     "ebx, [ebx]"
    ],
    [
     80,
     "803900",
     "cmp",
     "byte ptr [ecx], 0"
    ],
    [
     83,
     "745c",
     "je",
     "0x1503ad11"
    ],
    [
     85,
     "41",
     "inc",
     "ecx"
    ],
    [
     86,
     "f6c103",
     "test",
     "cl, 3"
    ],
    [
     89,
     "75f5",
     "jne",
     "0x1503acb0"
    ],
    [
     91,
     "eb03",
     "jmp",
     "0x1503acc0"
    ],
    [
     93,
     "8d4900",
     "lea",
     "ecx, [ecx]"
    ],
    [
     96,
     "8b01",
     "mov",
     "eax, dword ptr [ecx]"
    ],
    [
     98,
     "2bf0",
     "sub",
     "esi, eax"
    ],
    [
     100,
     "83c104",
     "add",
     "ecx, 4"
    ],
    [
     103,
     "8d90fffefe7e",
     "lea",
     "edx, [eax + 0x7efefeff]"
    ],
    [
     109,
     "33d6",
     "xor",
     "edx, esi"
    ],
    [
     111,
     "0bf0",
     "or",
     "esi, eax"
    ],
    [
     113,
     "81e201010181",
     "and",
     "edx, 0x81010101"
    ],
    [
     119,
     "89550c",
     "mov",
     "dword ptr [ebp + 0xc], edx"
    ],
    [
     122,
     "74e4",
     "je",
     "0x1503acc0"
    ],
    [
     124,
     "84c0",
     "test",
     "al, al"
    ],
    [
     126,
     "742e",
     "je",
     "0x1503ad0e"
    ],
    [
     128,
     "8bd0",
     "mov",
     "edx, eax"
    ],
    [
     130,
     "c1ea08",
     "shr",
     "edx, 8"
    ],
    [
     133,
     "84d2",
     "test",
     "dl, dl"
    ],
    [
     135,
     "7420",
     "je",
     "0x1503ad09"
    ],
    [
     137,
     "a90000ff00",
     "test",
     "eax, 0xff0000"
    ],
    [
     142,
     "7414",
     "je",
     "0x1503ad04"
    ],
    [
     144,
     "a9000000ff",
     "test",
     "eax, 0xff000000"
    ],
    [
     149,
     "740a",
     "je",
     "0x1503ad01"
    ],
    [
     151,
     "8b450c",
     "mov",
     "eax, dword ptr [ebp + 0xc]"
    ],
    [
     154,
     "a3dc770515",
     "mov",
     "dword ptr [0x150577dc], eax"
    ],
    [
     159,
     "ebbf",
     "jmp",
     "0x1503acc0"
    ],
    [
     161,
     "49",
     "dec",
     "ecx"
    ],
    [
     162,
     "eb0d",
     "jmp",
     "0x1503ad11"
    ],
    [
     164,
     "83e902",
     "sub",
     "ecx, 2"
    ],
    [
     167,
     "eb08",
     "jmp",
     "0x1503ad11"
    ],
    [
     169,
     "83e903",
     "sub",
     "ecx, 3"
    ],
    [
     172,
     "eb03",
     "jmp",
     "0x1503ad11"
    ],
    [
     174,
     "83e904",
     "sub",
     "ecx, 4"
    ],
    [
     177,
     "2bcf",
     "sub",
     "ecx, edi"
    ],
    [
     179,
     "f6c303",
     "test",
     "bl, 3"
    ],
    [
     182,
     "7418",
     "je",
     "0x1503ad30"
    ],
    [
     184,
     "85c9",
     "test",
     "ecx, ecx"
    ],
    [
     186,
     "7414",
     "je",
     "0x1503ad30"
    ],
    [
     188,
     "8a03",
     "mov",
     "al, byte ptr [ebx]"
    ],
    [
     190,
     "43",
     "inc",
     "ebx"
    ],
    [
     191,
     "880439",
     "mov",
     "byte ptr [ecx + edi], al"
    ],
    [
     194,
     "84c0",
     "test",
     "al, al"
    ],
    [
     196,
     "0f84b8000000",
     "je",
     "0x1503ade2"
    ],
    [
     202,
     "41",
     "inc",
     "ecx"
    ],
    [
     203,
     "f6c303",
     "test",
     "bl, 3"
    ],
    [
     206,
     "75e8",
     "jne",
     "0x1503ad18"
    ],
    [
     208,
     "83c103",
     "add",
     "ecx, 3"
    ],
    [
     211,
     "0f898f000000",
     "jns",
     "0x1503adc8"
    ],
    [
     217,
     "8b03",
     "mov",
     "eax, dword ptr [ebx]"
    ],
    [
     219,
     "83ef03",
     "sub",
     "edi, 3"
    ],
    [
     222,
     "2bf0",
     "sub",
     "esi, eax"
    ],
    [
     224,
     "83c304",
     "add",
     "ebx, 4"
    ],
    [
     227,
     "8d90fffefe7e",
     "lea",
     "edx, [eax + 0x7efefeff]"
    ],
    [
     233,
     "33d6",
     "xor",
     "edx, esi"
    ],
    [
     235,
     "0bf0",
     "or",
     "esi, eax"
    ],
    [
     237,
     "81e201010181",
     "and",
     "edx, 0x81010101"
    ],
    [
     243,
     "89550c",
     "mov",
     "dword ptr [ebp + 0xc], edx"
    ],
    [
     246,
     "7524",
     "jne",
     "0x1503ad7c"
    ],
    [
     248,
     "890439",
     "mov",
     "dword ptr [ecx + edi], eax"
    ],
    [
     251,
     "83c104",
     "add",
     "ecx, 4"
    ],
    [
     254,
     "7965",
     "jns",
     "0x1503adc5"
    ],
    [
     256,
     "8b03",
     "mov",
     "eax, dword ptr [ebx]"
    ],
    [
     258,
     "2bf0",
     "sub",
     "esi, eax"
    ],
    [
     260,
     "83c304",
     "add",
     "ebx, 4"
    ],
    [
     263,
     "8d90fffefe7e",
     "lea",
     "edx, [eax + 0x7efefeff]"
    ],
    [
     269,
     "33d6",
     "xor",
     "edx, esi"
    ],
    [
     271,
     "0bf0",
     "or",
     "esi, eax"
    ],
    [
     273,
     "81e201010181",
     "and",
     "edx, 0x81010101"
    ],
    [
     279,
     "89550c",
     "mov",
     "dword ptr [ebp + 0xc], edx"
    ],
    [
     282,
     "74dc",
     "je",
     "0x1503ad58"
    ],
    [
     284,
     "84c0",
     "test",
     "al, al"
    ],
    [
     286,
     "7435",
     "je",
     "0x1503adb5"
    ],
    [
     288,
     "8b750c",
     "mov",
     "esi, dword ptr [ebp + 0xc]"
    ],
    [
     291,
     "8bd0",
     "mov",
     "edx, eax"
    ],
    [
     293,
     "c1ea08",
     "shr",
     "edx, 8"
    ],
    [
     296,
     "84d2",
     "test",
     "dl, dl"
    ],
    [
     298,
     "0f8488000000",
     "je",
     "0x1503ae18"
    ],
    [
     304,
     "a90000ff00",
     "test",
     "eax, 0xff0000"
    ],
    [
     309,
     "7468",
     "je",
     "0x1503adff"
    ],
    [
     311,
     "890439",
     "mov",
     "dword ptr [ecx + edi], eax"
    ],
    [
     314,
     "a9000000ff",
     "test",
     "eax, 0xff000000"
    ],
    [
     319,
     "744e",
     "je",
     "0x1503adef"
    ],
    [
     321,
     "83c104",
     "add",
     "ecx, 4"
    ],
    [
     324,
     "8935dc770515",
     "mov",
     "dword ptr [0x150577dc], esi"
    ],
    [
     330,
     "7919",
     "jns",
     "0x1503adc5"
    ],
    [
     332,
     "8b03",
     "mov",
     "eax, dword ptr [ebx]"
    ],
    [
     334,
     "83c304",
     "add",
     "ebx, 4"
    ],
    [
     337,
     "84c0",
     "test",
     "al, al"
    ],
    [
     339,
     "75ce",
     "jne",
     "0x1503ad83"
    ],
    [
     341,
     "880439",
     "mov",
     "byte ptr [ecx + edi], al"
    ],
    [
     344,
     "2b4d08",
     "sub",
     "ecx, dword ptr [ebp + 8]"
    ],
    [
     347,
     "8d040f",
     "lea",
     "eax, [edi + ecx]"
    ],
    [
     350,
     "5f",
     "pop",
     "edi"
    ],
    [
     351,
     "5e",
     "pop",
     "esi"
    ],
    [
     352,
     "5b",
     "pop",
     "ebx"
    ],
    [
     353,
     "5d",
     "pop",
     "ebp"
    ],
    [
     354,
     "c20c00",
     "ret",
     "0xc"
    ],
    [
     357,
     "83c703",
     "add",
     "edi, 3"
    ],
    [
     360,
     "83e903",
     "sub",
     "ecx, 3"
    ],
    [
     363,
     "7412",
     "je",
     "0x1503addf"
    ],
    [
     365,
     "8d4900",
     "lea",
     "ecx, [ecx]"
    ],
    [
     368,
     "8a03",
     "mov",
     "al, byte ptr [ebx]"
    ],
    [
     370,
     "8d5b01",
     "lea",
     "ebx, [ebx + 1]"
    ],
    [
     373,
     "880439",
     "mov",
     "byte ptr [ecx + edi], al"
    ],
    [
     376,
     "84c0",
     "test",
     "al, al"
    ],
    [
     378,
     "7406",
     "je",
     "0x1503ade2"
    ],
    [
     380,
     "41",
     "inc",
     "ecx"
    ],
    [
     381,
     "75f1",
     "jne",
     "0x1503add0"
    ],
    [
     383,
     "c60700",
     "mov",
     "byte ptr [edi], 0"
    ],
    [
     386,
     "2b4d08",
     "sub",
     "ecx, dword ptr [ebp + 8]"
    ],
    [
     389,
     "8d040f",
     "lea",
     "eax, [edi + ecx]"
    ],
    [
     392,
     "5f",
     "pop",
     "edi"
    ],
    [
     393,
     "5e",
     "pop",
     "esi"
    ],
    [
     394,
     "5b",
     "pop",
     "ebx"
    ],
    [
     395,
     "5d",
     "pop",
     "ebp"
    ],
    [
     396,
     "c20c00",
     "ret",
     "0xc"
    ],
    [
     399,
     "83c103",
     "add",
     "ecx, 3"
    ],
    [
     402,
     "2b4d08",
     "sub",
     "ecx, dword ptr [ebp + 8]"
    ],
    [
     405,
     "8d040f",
     "lea",
     "eax, [edi + ecx]"
    ],
    [
     408,
     "5f",
     "pop",
     "edi"
    ],
    [
     409,
     "5e",
     "pop",
     "esi"
    ],
    [
     410,
     "5b",
     "pop",
     "ebx"
    ],
    [
     411,
     "5d",
     "pop",
     "ebp"
    ],
    [
     412,
     "c20c00",
     "ret",
     "0xc"
    ],
    [
     415,
     "66890439",
     "mov",
     "word ptr [ecx + edi], ax"
    ],
    [
     419,
     "c644390200",
     "mov",
     "byte ptr [ecx + edi + 2], 0"
    ],
    [
     424,
     "83c102",
     "add",
     "ecx, 2"
    ],
    [
     427,
     "2b4d08",
     "sub",
     "ecx, dword ptr [ebp + 8]"
    ],
    [
     430,
     "8d040f",
     "lea",
     "eax, [edi + ecx]"
    ],
    [
     433,
     "5f",
     "pop",
     "edi"
    ],
    [
     434,
     "5e",
     "pop",
     "esi"
    ],
    [
     435,
     "5b",
     "pop",
     "ebx"
    ],
    [
     436,
     "5d",
     "pop",
     "ebp"
    ],
    [
     437,
     "c20c00",
     "ret",
     "0xc"
    ],
    [
     440,
     "66890439",
     "mov",
     "word ptr [ecx + edi], ax"
    ],
    [
     444,
     "41",
     "inc",
     "ecx"
    ],
    [
     445,
     "2b4d08",
     "sub",
     "ecx, dword ptr [ebp + 8]"
    ],
    [
     448,
     "8d040f",
     "lea",
     "eax, [edi + ecx]"
    ],
    [
     451,
     "5f",
     "pop",
     "edi"
    ],
    [
     452,
     "5e",
     "pop",
     "esi"
    ],
    [
     453,
     "5b",
     "pop",
     "ebx"
    ],
    [
     454,
     "5d",
     "pop",
     "ebp"
    ],
    [
     455,
     "c20c00",
     "ret",
     "0xc"
    ]
   ]
  },
  "0x1503ae30": {
   "pin": {
    "end": "0x1503ae64",
    "form": "ret_cc",
    "head16": "558bec8b4d088b5510f7d98bc21bc9f7",
    "head8": "558bec8b4d088b55",
    "insns_n": 24,
    "next_head8": "558bec83ec08538b",
    "post_cc": 12,
    "pre_cc": 6,
    "prev_tail3": "cccccc",
    "sha256": "720ebd1a7feb07f2e8b22fb02a3167b68cce7a6e10397968d4198894b3e92145",
    "size": 52,
    "start": "0x1503ae30"
   },
   "seq": [
    [
     0,
     "55",
     "push",
     "ebp"
    ],
    [
     1,
     "8bec",
     "mov",
     "ebp, esp"
    ],
    [
     3,
     "8b4d08",
     "mov",
     "ecx, dword ptr [ebp + 8]"
    ],
    [
     6,
     "8b5510",
     "mov",
     "edx, dword ptr [ebp + 0x10]"
    ],
    [
     9,
     "f7d9",
     "neg",
     "ecx"
    ],
    [
     11,
     "8bc2",
     "mov",
     "eax, edx"
    ],
    [
     13,
     "1bc9",
     "sbb",
     "ecx, ecx"
    ],
    [
     15,
     "f7d8",
     "neg",
     "eax"
    ],
    [
     17,
     "1bc0",
     "sbb",
     "eax, eax"
    ],
    [
     19,
     "85c8",
     "test",
     "eax, ecx"
    ],
    [
     21,
     "750b",
     "jne",
     "0x1503ae52"
    ],
    [
     23,
     "6a57",
     "push",
     "0x57"
    ],
    [
     25,
     "e82229feff",
     "call",
     "0x1501d770"
    ],
    [
     30,
     "33c0",
     "xor",
     "eax, eax"
    ],
    [
     32,
     "5d",
     "pop",
     "ebp"
    ],
    [
     33,
     "c3",
     "ret",
     ""
    ],
    [
     34,
     "8b4d08",
     "mov",
     "ecx, dword ptr [ebp + 8]"
    ],
    [
     37,
     "8d4514",
     "lea",
     "eax, [ebp + 0x14]"
    ],
    [
     40,
     "50",
     "push",
     "eax"
    ],
    [
     41,
     "52",
     "push",
     "edx"
    ],
    [
     42,
     "8b550c",
     "mov",
     "edx, dword ptr [ebp + 0xc]"
    ],
    [
     45,
     "e88ef5ffff",
     "call",
     "0x1503a3f0"
    ],
    [
     50,
     "5d",
     "pop",
     "ebp"
    ],
    [
     51,
     "c3",
     "ret",
     ""
    ]
   ]
  },
  "0x1503ba80": {
   "pin": {
    "end": "0x1503bc76",
    "form": "seamless",
    "head16": "558bec83ec0c538bc28bd18945f88bc8",
    "head8": "558bec83ec0c538b",
    "insns_n": 196,
    "next_head8": "8bff05bc0315fcbb",
    "post_cc": 0,
    "pre_cc": 8,
    "prev_tail3": "cccccc",
    "ret_op": "4",
    "ret_site": "0x1503bc73",
    "sha256": "00eb8fded2e2efe4918951a7fb4916d34e40ab63fa3ef8c19276260a3f0de9a0",
    "size": 502,
    "start": "0x1503ba80"
   },
   "seq": [
    [
     0,
     "55",
     "push",
     "ebp"
    ],
    [
     1,
     "8bec",
     "mov",
     "ebp, esp"
    ],
    [
     3,
     "83ec0c",
     "sub",
     "esp, 0xc"
    ],
    [
     6,
     "53",
     "push",
     "ebx"
    ],
    [
     7,
     "8bc2",
     "mov",
     "eax, edx"
    ],
    [
     9,
     "8bd1",
     "mov",
     "edx, ecx"
    ],
    [
     11,
     "8945f8",
     "mov",
     "dword ptr [ebp - 8], eax"
    ],
    [
     14,
     "8bc8",
     "mov",
     "ecx, eax"
    ],
    [
     16,
     "8955f4",
     "mov",
     "dword ptr [ebp - 0xc], edx"
    ],
    [
     19,
     "894dfc",
     "mov",
     "dword ptr [ebp - 4], ecx"
    ],
    [
     22,
     "56",
     "push",
     "esi"
    ],
    [
     23,
     "beb979379e",
     "mov",
     "esi, 0x9e3779b9"
    ],
    [
     28,
     "8bde",
     "mov",
     "ebx, esi"
    ],
    [
     30,
     "57",
     "push",
     "edi"
    ],
    [
     31,
     "8b7d08",
     "mov",
     "edi, dword ptr [ebp + 8]"
    ],
    [
     34,
     "83f80c",
     "cmp",
     "eax, 0xc"
    ],
    [
     37,
     "0f82f2000000",
     "jb",
     "0x1503bb9d"
    ],
    [
     43,
     "b8abaaaaaa",
     "mov",
     "eax, 0xaaaaaaab"
    ],
    [
     48,
     "f7e1",
     "mul",
     "ecx"
    ],
    [
     50,
     "c1ea03",
     "shr",
     "edx, 3"
    ],
    [
     53,
     "895508",
     "mov",
     "dword ptr [ebp + 8], edx"
    ],
    [
     56,
     "8b55f4",
     "mov",
     "edx, dword ptr [ebp - 0xc]"
    ],
    [
     59,
     "eb03",
     "jmp",
     "0x1503bac0"
    ],
    [
     61,
     "8d4900",
     "lea",
     "ecx, [ecx]"
    ],
    [
     64,
     "0fb64a07",
     "movzx",
     "ecx, byte ptr [edx + 7]"
    ],
    [
     68,
     "0fb64206",
     "movzx",
     "eax, byte ptr [edx + 6]"
    ],
    [
     72,
     "c1e108",
     "shl",
     "ecx, 8"
    ],
    [
     75,
     "03c8",
     "add",
     "ecx, eax"
    ],
    [
     77,
     "0fb64205",
     "movzx",
     "eax, byte ptr [edx + 5]"
    ],
    [
     81,
     "c1e108",
     "shl",
     "ecx, 8"
    ],
    [
     84,
     "03c8",
     "add",
     "ecx, eax"
    ],
    [
     86,
     "0fb64204",
     "movzx",
     "eax, byte ptr [edx + 4]"
    ],
    [
     90,
     "03f0",
     "add",
     "esi, eax"
    ],
    [
     92,
     "c1e108",
     "shl",
     "ecx, 8"
    ],
    [
     95,
     "0fb6420a",
     "movzx",
     "eax, byte ptr [edx + 0xa]"
    ],
    [
     99,
     "03f1",
     "add",
     "esi, ecx"
    ],
    [
     101,
     "0fb64a0b",
     "movzx",
     "ecx, byte ptr [edx + 0xb]"
    ],
    [
     105,
     "c1e108",
     "shl",
     "ecx, 8"
    ],
    [
     108,
     "03c8",
     "add",
     "ecx, eax"
    ],
    [
     110,
     "0fb64209",
     "movzx",
     "eax, byte ptr [edx + 9]"
    ],
    [
     114,
     "c1e108",
     "shl",
     "ecx, 8"
    ],
    [
     117,
     "03c8",
     "add",
     "ecx, eax"
    ],
    [
     119,
     "0fb64208",
     "movzx",
     "eax, byte ptr [edx + 8]"
    ],
    [
     123,
     "03f8",
     "add",
     "edi, eax"
    ],
    [
     125,
     "c1e108",
     "shl",
     "ecx, 8"
    ],
    [
     128,
     "0fb64202",
     "movzx",
     "eax, byte ptr [edx + 2]"
    ],
    [
     132,
     "03f9",
     "add",
     "edi, ecx"
    ],
    [
     134,
     "0fb64a03",
     "movzx",
     "ecx, byte ptr [edx + 3]"
    ],
    [
     138,
     "c1e108",
     "shl",
     "ecx, 8"
    ],
    [
     141,
     "03c8",
     "add",
     "ecx, eax"
    ],
    [
     143,
     "0fb64201",
     "movzx",
     "eax, byte ptr [edx + 1]"
    ],
    [
     147,
     "c1e108",
     "shl",
     "ecx, 8"
    ],
    [
     150,
     "03c8",
     "add",
     "ecx, eax"
    ],
    [
     152,
     "0fb602",
     "movzx",
     "eax, byte ptr [edx]"
    ],
    [
     155,
     "c1e108",
     "shl",
     "ecx, 8"
    ],
    [
     158,
     "83c20c",
     "add",
     "edx, 0xc"
    ],
    [
     161,
     "03c8",
     "add",
     "ecx, eax"
    ],
    [
     163,
     "8bc7",
     "mov",
     "eax, edi"
    ],
    [
     165,
     "c1e80d",
     "shr",
     "eax, 0xd"
    ],
    [
     168,
     "2bcf",
     "sub",
     "ecx, edi"
    ],
    [
     170,
     "2bce",
     "sub",
     "ecx, esi"
    ],
    [
     172,
     "2bf7",
     "sub",
     "esi, edi"
    ],
    [
     174,
     "03d9",
     "add",
     "ebx, ecx"
    ],
    [
     176,
     "8b4dfc",
     "mov",
     "ecx, dword ptr [ebp - 4]"
    ],
    [
     179,
     "33d8",
     "xor",
     "ebx, eax"
    ],
    [
     181,
     "2bf3",
     "sub",
     "esi, ebx"
    ],
    [
     183,
     "8bc3",
     "mov",
     "eax, ebx"
    ],
    [
     185,
     "c1e008",
     "shl",
     "eax, 8"
    ],
    [
     188,
     "33f0",
     "xor",
     "esi, eax"
    ],
    [
     190,
     "2bfe",
     "sub",
     "edi, esi"
    ],
    [
     192,
     "8bc6",
     "mov",
     "eax, esi"
    ],
    [
     194,
     "2bfb",
     "sub",
     "edi, ebx"
    ],
    [
     196,
     "c1e80d",
     "shr",
     "eax, 0xd"
    ],
    [
     199,
     "33f8",
     "xor",
     "edi, eax"
    ],
    [
     201,
     "2bdf",
     "sub",
     "ebx, edi"
    ],
    [
     203,
     "8bc7",
     "mov",
     "eax, edi"
    ],
    [
     205,
     "c1e80c",
     "shr",
     "eax, 0xc"
    ],
    [
     208,
     "2bde",
     "sub",
     "ebx, esi"
    ],
    [
     210,
     "33d8",
     "xor",
     "ebx, eax"
    ],
    [
     212,
     "2bf7",
     "sub",
     "esi, edi"
    ],
    [
     214,
     "2bf3",
     "sub",
     "esi, ebx"
    ],
    [
     216,
     "8bc3",
     "mov",
     "eax, ebx"
    ],
    [
     218,
     "c1e010",
     "shl",
     "eax, 0x10"
    ],
    [
     221,
     "33f0",
     "xor",
     "esi, eax"
    ],
    [
     223,
     "2bfe",
     "sub",
     "edi, esi"
    ],
    [
     225,
     "8bc6",
     "mov",
     "eax, esi"
    ],
    [
     227,
     "2bfb",
     "sub",
     "edi, ebx"
    ],
    [
     229,
     "c1e805",
     "shr",
     "eax, 5"
    ],
    [
     232,
     "33f8",
     "xor",
     "edi, eax"
    ],
    [
     234,
     "2bdf",
     "sub",
     "ebx, edi"
    ],
    [
     236,
     "8bc7",
     "mov",
     "eax, edi"
    ],
    [
     238,
     "c1e803",
     "shr",
     "eax, 3"
    ],
    [
     241,
     "2bde",
     "sub",
     "ebx, esi"
    ],
    [
     243,
     "33d8",
     "xor",
     "ebx, eax"
    ],
    [
     245,
     "2bf7",
     "sub",
     "esi, edi"
    ],
    [
     247,
     "8bc3",
     "mov",
     "eax, ebx"
    ],
    [
     249,
     "2bf3",
     "sub",
     "esi, ebx"
    ],
    [
     251,
     "c1e00a",
     "shl",
     "eax, 0xa"
    ],
    [
     254,
     "33f0",
     "xor",
     "esi, eax"
    ],
    [
     256,
     "2bfe",
     "sub",
     "edi, esi"
    ],
    [
     258,
     "8bc6",
     "mov",
     "eax, esi"
    ],
    [
     260,
     "2bfb",
     "sub",
     "edi, ebx"
    ],
    [
     262,
     "c1e80f",
     "shr",
     "eax, 0xf"
    ],
    [
     265,
     "33f8",
     "xor",
     "edi, eax"
    ],
    [
     267,
     "83e90c",
     "sub",
     "ecx, 0xc"
    ],
    [
     270,
     "ff4d08",
     "dec",
     "dword ptr [ebp + 8]"
    ],
    [
     273,
     "894dfc",
     "mov",
     "dword ptr [ebp - 4], ecx"
    ],
    [
     276,
     "0f8526ffffff",
     "jne",
     "0x1503bac0"
    ],
    [
     282,
     "8b45f8",
     "mov",
     "eax, dword ptr [ebp - 8]"
    ],
    [
     285,
     "03f8",
     "add",
     "edi, eax"
    ],
    [
     287,
     "8d41ff",
     "lea",
     "eax, [ecx - 1]"
    ],
    [
     290,
     "83f80a",
     "cmp",
     "eax, 0xa"
    ],
    [
     293,
     "7763",
     "ja",
     "0x1503bc0a"
    ],
    [
     295,
     "ff248578bc0315",
     "jmp",
     "dword ptr [eax*4 + 0x1503bc78]"
    ],
    [
     302,
     "0fb6420a",
     "movzx",
     "eax, byte ptr [edx + 0xa]"
    ],
    [
     306,
     "c1e018",
     "shl",
     "eax, 0x18"
    ],
    [
     309,
     "03f8",
     "add",
     "edi, eax"
    ],
    [
     311,
     "0fb64209",
     "movzx",
     "eax, byte ptr [edx + 9]"
    ],
    [
     315,
     "c1e010",
     "shl",
     "eax, 0x10"
    ],
    [
     318,
     "03f8",
     "add",
     "edi, eax"
    ],
    [
     320,
     "0fb64208",
     "movzx",
     "eax, byte ptr [edx + 8]"
    ],
    [
     324,
     "c1e008",
     "shl",
     "eax, 8"
    ],
    [
     327,
     "03f8",
     "add",
     "edi, eax"
    ],
    [
     329,
     "0fb64207",
     "movzx",
     "eax, byte ptr [edx + 7]"
    ],
    [
     333,
     "c1e018",
     "shl",
     "eax, 0x18"
    ],
    [
     336,
     "03f0",
     "add",
     "esi, eax"
    ],
    [
     338,
     "0fb64206",
     "movzx",
     "eax, byte ptr [edx + 6]"
    ],
    [
     342,
     "c1e010",
     "shl",
     "eax, 0x10"
    ],
    [
     345,
     "03f0",
     "add",
     "esi, eax"
    ],
    [
     347,
     "0fb64205",
     "movzx",
     "eax, byte ptr [edx + 5]"
    ],
    [
     351,
     "c1e008",
     "shl",
     "eax, 8"
    ],
    [
     354,
     "03f0",
     "add",
     "esi, eax"
    ],
    [
     356,
     "0fb64204",
     "movzx",
     "eax, byte ptr [edx + 4]"
    ],
    [
     360,
     "03f0",
     "add",
     "esi, eax"
    ],
    [
     362,
     "0fb64203",
     "movzx",
     "eax, byte ptr [edx + 3]"
    ],
    [
     366,
     "c1e018",
     "shl",
     "eax, 0x18"
    ],
    [
     369,
     "03d8",
     "add",
     "ebx, eax"
    ],
    [
     371,
     "0fb64202",
     "movzx",
     "eax, byte ptr [edx + 2]"
    ],
    [
     375,
     "c1e010",
     "shl",
     "eax, 0x10"
    ],
    [
     378,
     "03d8",
     "add",
     "ebx, eax"
    ],
    [
     380,
     "0fb64201",
     "movzx",
     "eax, byte ptr [edx + 1]"
    ],
    [
     384,
     "c1e008",
     "shl",
     "eax, 8"
    ],
    [
     387,
     "03d8",
     "add",
     "ebx, eax"
    ],
    [
     389,
     "0fb602",
     "movzx",
     "eax, byte ptr [edx]"
    ],
    [
     392,
     "03d8",
     "add",
     "ebx, eax"
    ],
    [
     394,
     "2bdf",
     "sub",
     "ebx, edi"
    ],
    [
     396,
     "8bc7",
     "mov",
     "eax, edi"
    ],
    [
     398,
     "2bde",
     "sub",
     "ebx, esi"
    ],
    [
     400,
     "c1e80d",
     "shr",
     "eax, 0xd"
    ],
    [
     403,
     "33d8",
     "xor",
     "ebx, eax"
    ],
    [
     405,
     "2bf7",
     "sub",
     "esi, edi"
    ],
    [
     407,
     "2bf3",
     "sub",
     "esi, ebx"
    ],
    [
     409,
     "8bc3",
     "mov",
     "eax, ebx"
    ],
    [
     411,
     "c1e008",
     "shl",
     "eax, 8"
    ],
    [
     414,
     "33f0",
     "xor",
     "esi, eax"
    ],
    [
     416,
     "2bfe",
     "sub",
     "edi, esi"
    ],
    [
     418,
     "8bc6",
     "mov",
     "eax, esi"
    ],
    [
     420,
     "2bfb",
     "sub",
     "edi, ebx"
    ],
    [
     422,
     "c1e80d",
     "shr",
     "eax, 0xd"
    ],
    [
     425,
     "33f8",
     "xor",
     "edi, eax"
    ],
    [
     427,
     "2bdf",
     "sub",
     "ebx, edi"
    ],
    [
     429,
     "8bc7",
     "mov",
     "eax, edi"
    ],
    [
     431,
     "2bde",
     "sub",
     "ebx, esi"
    ],
    [
     433,
     "c1e80c",
     "shr",
     "eax, 0xc"
    ],
    [
     436,
     "33d8",
     "xor",
     "ebx, eax"
    ],
    [
     438,
     "2bf7",
     "sub",
     "esi, edi"
    ],
    [
     440,
     "2bf3",
     "sub",
     "esi, ebx"
    ],
    [
     442,
     "8bc3",
     "mov",
     "eax, ebx"
    ],
    [
     444,
     "c1e010",
     "shl",
     "eax, 0x10"
    ],
    [
     447,
     "33f0",
     "xor",
     "esi, eax"
    ],
    [
     449,
     "2bfe",
     "sub",
     "edi, esi"
    ],
    [
     451,
     "8bc6",
     "mov",
     "eax, esi"
    ],
    [
     453,
     "2bfb",
     "sub",
     "edi, ebx"
    ],
    [
     455,
     "c1e805",
     "shr",
     "eax, 5"
    ],
    [
     458,
     "33f8",
     "xor",
     "edi, eax"
    ],
    [
     460,
     "2bdf",
     "sub",
     "ebx, edi"
    ],
    [
     462,
     "8bc7",
     "mov",
     "eax, edi"
    ],
    [
     464,
     "2bde",
     "sub",
     "ebx, esi"
    ],
    [
     466,
     "c1e803",
     "shr",
     "eax, 3"
    ],
    [
     469,
     "33d8",
     "xor",
     "ebx, eax"
    ],
    [
     471,
     "2bf7",
     "sub",
     "esi, edi"
    ],
    [
     473,
     "2bf3",
     "sub",
     "esi, ebx"
    ],
    [
     475,
     "8bcb",
     "mov",
     "ecx, ebx"
    ],
    [
     477,
     "c1e10a",
     "shl",
     "ecx, 0xa"
    ],
    [
     480,
     "33f1",
     "xor",
     "esi, ecx"
    ],
    [
     482,
     "2bfe",
     "sub",
     "edi, esi"
    ],
    [
     484,
     "c1ee0f",
     "shr",
     "esi, 0xf"
    ],
    [
     487,
     "2bfb",
     "sub",
     "edi, ebx"
    ],
    [
     489,
     "33fe",
     "xor",
     "edi, esi"
    ],
    [
     491,
     "8bc7",
     "mov",
     "eax, edi"
    ],
    [
     493,
     "5f",
     "pop",
     "edi"
    ],
    [
     494,
     "5e",
     "pop",
     "esi"
    ],
    [
     495,
     "5b",
     "pop",
     "ebx"
    ],
    [
     496,
     "8be5",
     "mov",
     "esp, ebp"
    ],
    [
     498,
     "5d",
     "pop",
     "ebp"
    ],
    [
     499,
     "c20400",
     "ret",
     "4"
    ]
   ]
  },
  "0x1503efec": {
   "pin": {
    "end": "0x1503effc",
    "form": "ret_cc",
    "head16": "85c0750bff7514575356e802000000c3",
    "head8": "85c0750bff751457",
    "insns_n": 8,
    "next_head8": "6a1468505d0415e8",
    "post_cc": 1,
    "pre_cc": 0,
    "prev_tail3": "8b45e4",
    "sha256": "b85019eb6534fb36cf11642e2b7662f717d7d3382fa857437492bf8d2efd6076",
    "size": 16,
    "start": "0x1503efec"
   },
   "seq": [
    [
     0,
     "85c0",
     "test",
     "eax, eax"
    ],
    [
     2,
     "750b",
     "jne",
     "0x1503effb"
    ],
    [
     4,
     "ff7514",
     "push",
     "dword ptr [ebp + 0x14]"
    ],
    [
     7,
     "57",
     "push",
     "edi"
    ],
    [
     8,
     "53",
     "push",
     "ebx"
    ],
    [
     9,
     "56",
     "push",
     "esi"
    ],
    [
     10,
     "e802000000",
     "call",
     "0x1503effd"
    ],
    [
     15,
     "c3",
     "ret",
     ""
    ]
   ]
  },
  "0x1503effd": {
   "pin": {
    "end": "0x1503f05b",
    "form": "ret0x10_cc",
    "head16": "6a1468505d0415e8d70a00008365fc00",
    "head8": "6a1468505d0415e8",
    "insns_n": 27,
    "next_head8": "ff25d0120415cccc",
    "post_cc": 1,
    "pre_cc": 1,
    "prev_tail3": "00c3cc",
    "sha256": "3add7566a1efeac794930f1b01082a1b5073de3b5d04107dac2dd67f919b754e",
    "size": 94,
    "start": "0x1503effd"
   },
   "seq": [
    [
     0,
     "6a14",
     "push",
     "0x14"
    ],
    [
     2,
     "68505d0415",
     "push",
     "0x15045d50"
    ],
    [
     7,
     "e8d70a0000",
     "call",
     "0x1503fae0"
    ],
    [
     12,
     "8365fc00",
     "and",
     "dword ptr [ebp - 4], 0"
    ],
    [
     16,
     "ff4d10",
     "dec",
     "dword ptr [ebp + 0x10]"
    ],
    [
     19,
     "783a",
     "js",
     "0x1503f04c"
    ],
    [
     21,
     "8b4d08",
     "mov",
     "ecx, dword ptr [ebp + 8]"
    ],
    [
     24,
     "2b4d0c",
     "sub",
     "ecx, dword ptr [ebp + 0xc]"
    ],
    [
     27,
     "894d08",
     "mov",
     "dword ptr [ebp + 8], ecx"
    ],
    [
     30,
     "ff5514",
     "call",
     "dword ptr [ebp + 0x14]"
    ],
    [
     33,
     "ebed",
     "jmp",
     "0x1503f00d"
    ],
    [
     35,
     "8b45ec",
     "mov",
     "eax, dword ptr [ebp - 0x14]"
    ],
    [
     38,
     "8945e4",
     "mov",
     "dword ptr [ebp - 0x1c], eax"
    ],
    [
     41,
     "8b45e4",
     "mov",
     "eax, dword ptr [ebp - 0x1c]"
    ],
    [
     44,
     "8b00",
     "mov",
     "eax, dword ptr [eax]"
    ],
    [
     46,
     "8945e0",
     "mov",
     "dword ptr [ebp - 0x20], eax"
    ],
    [
     49,
     "8b45e0",
     "mov",
     "eax, dword ptr [ebp - 0x20]"
    ],
    [
     52,
     "813863736de0",
     "cmp",
     "dword ptr [eax], 0xe06d7363"
    ],
    [
     58,
     "740b",
     "je",
     "0x1503f044"
    ],
    [
     60,
     "c745dc00000000",
     "mov",
     "dword ptr [ebp - 0x24], 0"
    ],
    [
     67,
     "8b45dc",
     "mov",
     "eax, dword ptr [ebp - 0x24]"
    ],
    [
     70,
     "c3",
     "ret",
     ""
    ],
    [
     71,
     "e8030b0000",
     "call",
     "0x1503fb4c"
    ],
    [
     76,
     "8b65e8",
     "mov",
     "esp, dword ptr [ebp - 0x18]"
    ],
    [
     79,
     "c745fcfeffffff",
     "mov",
     "dword ptr [ebp - 4], 0xfffffffe"
    ],
    [
     86,
     "e8cd0a0000",
     "call",
     "0x1503fb25"
    ],
    [
     91,
     "c21000",
     "ret",
     "0x10"
    ]
   ]
  },
  "0x1503f650": {
   "pin": {
    "end": "0x1503f6fa",
    "form": "ret0x10_cc",
    "head16": "57565333ff8b4424140bc07d14478b54",
    "head8": "57565333ff8b4424",
    "insns_n": 70,
    "next_head8": "b901000000f20f10",
    "post_cc": 6,
    "pre_cc": 7,
    "prev_tail3": "cccccc",
    "sha256": "8964dcf0d769cb61dd4354feac00491ae8c1b34eb9627a4c5ec2d4350243d395",
    "size": 170,
    "start": "0x1503f650"
   },
   "seq": [
    [
     0,
     "57",
     "push",
     "edi"
    ],
    [
     1,
     "56",
     "push",
     "esi"
    ],
    [
     2,
     "53",
     "push",
     "ebx"
    ],
    [
     3,
     "33ff",
     "xor",
     "edi, edi"
    ],
    [
     5,
     "8b442414",
     "mov",
     "eax, dword ptr [esp + 0x14]"
    ],
    [
     9,
     "0bc0",
     "or",
     "eax, eax"
    ],
    [
     11,
     "7d14",
     "jge",
     "0x1503f671"
    ],
    [
     13,
     "47",
     "inc",
     "edi"
    ],
    [
     14,
     "8b542410",
     "mov",
     "edx, dword ptr [esp + 0x10]"
    ],
    [
     18,
     "f7d8",
     "neg",
     "eax"
    ],
    [
     20,
     "f7da",
     "neg",
     "edx"
    ],
    [
     22,
     "83d800",
     "sbb",
     "eax, 0"
    ],
    [
     25,
     "89442414",
     "mov",
     "dword ptr [esp + 0x14], eax"
    ],
    [
     29,
     "89542410",
     "mov",
     "dword ptr [esp + 0x10], edx"
    ],
    [
     33,
     "8b44241c",
     "mov",
     "eax, dword ptr [esp + 0x1c]"
    ],
    [
     37,
     "0bc0",
     "or",
     "eax, eax"
    ],
    [
     39,
     "7d14",
     "jge",
     "0x1503f68d"
    ],
    [
     41,
     "47",
     "inc",
     "edi"
    ],
    [
     42,
     "8b542418",
     "mov",
     "edx, dword ptr [esp + 0x18]"
    ],
    [
     46,
     "f7d8",
     "neg",
     "eax"
    ],
    [
     48,
     "f7da",
     "neg",
     "edx"
    ],
    [
     50,
     "83d800",
     "sbb",
     "eax, 0"
    ],
    [
     53,
     "8944241c",
     "mov",
     "dword ptr [esp + 0x1c], eax"
    ],
    [
     57,
     "89542418",
     "mov",
     "dword ptr [esp + 0x18], edx"
    ],
    [
     61,
     "0bc0",
     "or",
     "eax, eax"
    ],
    [
     63,
     "7518",
     "jne",
     "0x1503f6a9"
    ],
    [
     65,
     "8b4c2418",
     "mov",
     "ecx, dword ptr [esp + 0x18]"
    ],
    [
     69,
     "8b442414",
     "mov",
     "eax, dword ptr [esp + 0x14]"
    ],
    [
     73,
     "33d2",
     "xor",
     "edx, edx"
    ],
    [
     75,
     "f7f1",
     "div",
     "ecx"
    ],
    [
     77,
     "8bd8",
     "mov",
     "ebx, eax"
    ],
    [
     79,
     "8b442410",
     "mov",
     "eax, dword ptr [esp + 0x10]"
    ],
    [
     83,
     "f7f1",
     "div",
     "ecx"
    ],
    [
     85,
     "8bd3",
     "mov",
     "edx, ebx"
    ],
    [
     87,
     "eb41",
     "jmp",
     "0x1503f6ea"
    ],
    [
     89,
     "8bd8",
     "mov",
     "ebx, eax"
    ],
    [
     91,
     "8b4c2418",
     "mov",
     "ecx, dword ptr [esp + 0x18]"
    ],
    [
     95,
     "8b542414",
     "mov",
     "edx, dword ptr [esp + 0x14]"
    ],
    [
     99,
     "8b442410",
     "mov",
     "eax, dword ptr [esp + 0x10]"
    ],
    [
     103,
     "d1eb",
     "shr",
     "ebx, 1"
    ],
    [
     105,
     "d1d9",
     "rcr",
     "ecx, 1"
    ],
    [
     107,
     "d1ea",
     "shr",
     "edx, 1"
    ],
    [
     109,
     "d1d8",
     "rcr",
     "eax, 1"
    ],
    [
     111,
     "0bdb",
     "or",
     "ebx, ebx"
    ],
    [
     113,
     "75f4",
     "jne",
     "0x1503f6b7"
    ],
    [
     115,
     "f7f1",
     "div",
     "ecx"
    ],
    [
     117,
     "8bf0",
     "mov",
     "esi, eax"
    ],
    [
     119,
     "f764241c",
     "mul",
     "dword ptr [esp + 0x1c]"
    ],
    [
     123,
     "8bc8",
     "mov",
     "ecx, eax"
    ],
    [
     125,
     "8b442418",
     "mov",
     "eax, dword ptr [esp + 0x18]"
    ],
    [
     129,
     "f7e6",
     "mul",
     "esi"
    ],
    [
     131,
     "03d1",
     "add",
     "edx, ecx"
    ],
    [
     133,
     "720e",
     "jb",
     "0x1503f6e5"
    ],
    [
     135,
     "3b542414",
     "cmp",
     "edx, dword ptr [esp + 0x14]"
    ],
    [
     139,
     "7708",
     "ja",
     "0x1503f6e5"
    ],
    [
     141,
     "7207",
     "jb",
     "0x1503f6e6"
    ],
    [
     143,
     "3b442410",
     "cmp",
     "eax, dword ptr [esp + 0x10]"
    ],
    [
     147,
     "7601",
     "jbe",
     "0x1503f6e6"
    ],
    [
     149,
     "4e",
     "dec",
     "esi"
    ],
    [
     150,
     "33d2",
     "xor",
     "edx, edx"
    ],
    [
     152,
     "8bc6",
     "mov",
     "eax, esi"
    ],
    [
     154,
     "4f",
     "dec",
     "edi"
    ],
    [
     155,
     "7507",
     "jne",
     "0x1503f6f4"
    ],
    [
     157,
     "f7da",
     "neg",
     "edx"
    ],
    [
     159,
     "f7d8",
     "neg",
     "eax"
    ],
    [
     161,
     "83da00",
     "sbb",
     "edx, 0"
    ],
    [
     164,
     "5b",
     "pop",
     "ebx"
    ],
    [
     165,
     "5e",
     "pop",
     "esi"
    ],
    [
     166,
     "5f",
     "pop",
     "edi"
    ],
    [
     167,
     "c21000",
     "ret",
     "0x10"
    ]
   ]
  }
 },
 "CALLS": {
  "0x1503ac60": [
   {
    "off": 28,
    "tag": "targ19:0x1501d770",
    "target": "0x1501d770"
   }
  ],
  "0x1503ae30": [
   {
    "off": 25,
    "tag": "targ19:0x1501d770",
    "target": "0x1501d770"
   },
   {
    "off": 45,
    "target": "0x1503a3f0"
   }
  ],
  "0x1503ba80": [],
  "0x1503efec": [
   {
    "off": 10,
    "tag": "targ3:0x1503effd",
    "target": "0x1503effd"
   }
  ],
  "0x1503effd": [
   {
    "off": 7,
    "tag": "targ29:0x1503fae0",
    "target": "0x1503fae0"
   },
   {
    "off": 30,
    "target": "ind:dword ptr [ebp + 0x14]"
   },
   {
    "off": 71,
    "target": "0x1503fb4c"
   },
   {
    "off": 86,
    "tag": "targ29:0x1503fb25",
    "target": "0x1503fb25"
   }
  ],
  "0x1503f650": []
 },
 "CALLSTAT": {
  "newt4": {
   "0x1503a3f0": [
    "0x1503ae30+45"
   ],
   "0x1503fb4c": [
    "0x1503effd+71"
   ]
  },
  "t19t": [
   [
    "0x1503ac60",
    28,
    "0x1501d770"
   ],
   [
    "0x1503ae30",
    25,
    "0x1501d770"
   ]
  ],
  "t29t": [
   [
    "0x1503effd",
    7,
    "0x1503fae0"
   ],
   [
    "0x1503effd",
    86,
    "0x1503fb25"
   ]
  ],
  "t2h": [],
  "t2s": [],
  "t3t": [
   [
    "0x1503efec",
    10,
    "0x1503effd"
   ]
  ]
 },
 "CEN": {
  "0x1503ac60": {
   "dw": [
    "0x15046430"
   ],
   "e8": [
    "0x1500ec37",
    "0x15011739",
    "0x15013bff",
    "0x1501bdbd",
    "0x1501be59",
    "0x1501c3c6",
    "0x1501c3ce",
    "0x1501c3da",
    "0x1501c456",
    "0x1501f34d",
    "0x150224b2",
    "0x15023758",
    "0x15023fed",
    "0x15024003",
    "0x1502463b",
    "0x1502464d",
    "0x15024e8f",
    "0x15024ef1",
    "0x15024f24",
    "0x15024f2e",
    "0x15024f77",
    "0x15024fd3",
    "0x15024ffe",
    "0x1502504f",
    "0x15025059",
    "0x15025065",
    "0x150250c3",
    "0x150250cd",
    "0x15025619",
    "0x1502570e",
    "0x15025dd0",
    "0x15029850",
    "0x15029858",
    "0x150312c7",
    "0x15031372",
    "0x15035bd6",
    "0x15035d2f",
    "0x15035eb1",
    "0x15036031",
    "0x15036200",
    "0x150363c6"
   ],
   "e9": []
  },
  "0x1503ae30": {
   "dw": [
    "0x1504655c"
   ],
   "e8": [
    "0x15009caf",
    "0x15009d29",
    "0x1501bba3",
    "0x1501bc2a",
    "0x1501c8df",
    "0x1501c94a",
    "0x1501c970",
    "0x1501c9c1",
    "0x1501c9f9",
    "0x1501ca37",
    "0x1501ca74",
    "0x1501cac5",
    "0x1501d6ad",
    "0x1501d6c9",
    "0x1501d717",
    "0x150362c1",
    "0x15036540"
   ],
   "e9": []
  },
  "0x1503ba80": {
   "dw": [],
   "e8": [
    "0x1503ab37"
   ],
   "e9": []
  },
  "0x1503efec": {
   "dw": [],
   "e8": [
    "0x1503efd3"
   ],
   "e9": []
  },
  "0x1503effd": {
   "dw": [],
   "e8": [
    "0x1503ef87",
    "0x1503eff6"
   ],
   "e9": []
  },
  "0x1503f650": {
   "dw": [],
   "e8": [
    "0x1503a54a"
   ],
   "e9": []
  }
 },
 "CONTAIN29": {
  "0x1503efec": "0x1503ef8d"
 },
 "E0134_JOIN": {
  "end": 352562788
 },
 "E0221_JOIN": {
  "end": 352566390,
  "insns": 195,
  "ret_site": 352566387
 },
 "EXPORT_INFO": {
  "base": 101,
  "nfuncs": 814,
  "nnames": 54
 },
 "GATE_KEYS": [
  "0x15056f7c",
  "0x15057388",
  "0x15055368",
  "0x15056f74"
 ],
 "HOSTS19": {
  "0x15009a20": {
   "end": "0x15009a87",
   "form": "ret_cc",
   "head16": "558bec83ec5ca10097041533c58945fc",
   "head8": "558bec83ec5ca100",
   "insns_n": 40,
   "next_head8": "558bec81ecc80000",
   "post_cc": 9,
   "pre_cc": 5,
   "prev_tail3": "cccccc",
   "sha256": "8ecd05b4ef7cb24fbe497f3594cd2aefd858be6f02c2204b9acd6650d4fd32c5",
   "size": 103,
   "start": "0x15009a20"
  },
  "0x1502a350": {
   "end": "0x1502a50c",
   "form": "ret0x14_cc",
   "head16": "558bec83ec088b4508538b5d0c0fb6c0",
   "head8": "558bec83ec088b45",
   "insns_n": 151,
   "next_head8": "558bec83ec48833d",
   "post_cc": 4,
   "pre_cc": 12,
   "prev_tail3": "cccccc",
   "sha256": "591efcd48c63875eb67c37f7dbc1707945148aa76d49db09ba16d4c3566620c2",
   "size": 444,
   "start": "0x1502a350"
  },
  "0x1502a830": {
   "end": "0x1502a91e",
   "form": "ret8_cc",
   "head16": "558bec568bf185f6753285d274276881",
   "head8": "558bec568bf185f6",
   "insns_n": 81,
   "next_head8": "558bec83ec2ca100",
   "post_cc": 2,
   "pre_cc": 11,
   "prev_tail3": "cccccc",
   "sha256": "c6ecda562684b3c08e374ef88ae8f2087e2d30d8ab19c187bc20c0c740d11df9",
   "size": 238,
   "start": "0x1502a830"
  },
  "0x1502b090": {
   "end": "0x1502b206",
   "form": "ret4_cc",
   "head16": "558bec81ec60020000a10097041533c5",
   "head8": "558bec81ec600200",
   "insns_n": 107,
   "next_head8": "558bec833d7c6f05",
   "post_cc": 10,
   "pre_cc": 9,
   "prev_tail3": "cccccc",
   "sha256": "c4b114b01b39a19bc04e85c93ccf670a71247bf235b79d3069b440a9d1b8f669",
   "size": 374,
   "start": "0x1502b090"
  },
  "0x1502b210": {
   "end": "0x1502b36d",
   "form": "ret0xc_cc",
   "head16": "558bec833d7c6f0515007530687d0010",
   "head8": "558bec833d7c6f05",
   "insns_n": 111,
   "next_head8": "833d7c6f05150075",
   "post_cc": 3,
   "pre_cc": 10,
   "prev_tail3": "cccccc",
   "sha256": "00145d3ac8482c2ebc7540a136891e251c5de049ad3fe3254cbbd435c01505c8",
   "size": 349,
   "start": "0x1502b210"
  },
  "0x1502b370": {
   "end": "0x1502b4ec",
   "form": "cc_wall",
   "head16": "833d7c6f051500752f687d001085e8ed",
   "head8": "833d7c6f05150075",
   "insns_n": 116,
   "next_head8": "558bec515356578b",
   "post_cc": 4,
   "pre_cc": 3,
   "prev_tail3": "cccccc",
   "sha256": "7c79a279f037526ed32e60be1301410b1dd19f551c1d751a2c17e22c6ae07649",
   "size": 380,
   "start": "0x1502b370"
  },
  "0x1502b800": {
   "end": "0x1502b82e",
   "form": "ret4_cc",
   "head16": "558bec56578bf18bfa56e8611fffff83",
   "head8": "558bec56578bf18b",
   "insns_n": 21,
   "next_head8": "558bec51833d7c6f",
   "post_cc": 2,
   "pre_cc": 5,
   "prev_tail3": "cccccc",
   "sha256": "c9e3fd51807c62b865e724440a3e2583d9e1c1f0be3017ef324126841c1ed259",
   "size": 46,
   "start": "0x1502b800"
  },
  "0x1502b920": {
   "end": "0x1502b9db",
   "form": "ret_cc",
   "head16": "558bec51833d7c6f0515000f84a10000",
   "head8": "558bec51833d7c6f",
   "insns_n": 56,
   "next_head8": "558bec81ec300200",
   "post_cc": 5,
   "pre_cc": 15,
   "prev_tail3": "cccccc",
   "sha256": "58cb2e12eae184beb6e36f8f1200b788aa64615c8ee7e61ac3549170b1cbd4e0",
   "size": 187,
   "start": "0x1502b920"
  },
  "0x1502b9e0": {
   "end": "0x1502bb15",
   "form": "ret8_cc",
   "head16": "558bec81ec30020000a10097041533c5",
   "head8": "558bec81ec300200",
   "insns_n": 94,
   "next_head8": "558bec83ec0c833d",
   "post_cc": 11,
   "pre_cc": 5,
   "prev_tail3": "cccccc",
   "sha256": "897867a0c2df9c5bc77dbcec13c24f68b1b6c56a98fc7b362f35645bab5e1def",
   "size": 309,
   "start": "0x1502b9e0"
  },
  "0x1502bb20": {
   "end": "0x1502bd01",
   "form": "ret0x10_cc",
   "head16": "558bec83ec0c833d7c6f051500753268",
   "head8": "558bec83ec0c833d",
   "insns_n": 180,
   "next_head8": "558bec833d7c6f05",
   "post_cc": 15,
   "pre_cc": 11,
   "prev_tail3": "cccccc",
   "sha256": "fe50d8ec6f4c0c1620fa9ea06ae821f1a230d228755746047ac11b72997786e8",
   "size": 481,
   "start": "0x1502bb20"
  },
  "0x1502bd10": {
   "end": "0x1502be3c",
   "form": "ret0xc_cc",
   "head16": "558bec833d7c6f0515007530687d0010",
   "head8": "558bec833d7c6f05",
   "insns_n": 103,
   "next_head8": "558bec833d7c6f05",
   "post_cc": 4,
   "pre_cc": 15,
   "prev_tail3": "cccccc",
   "sha256": "958e2d7677c7d816399905c7d52b856dfdb4647e29330c05e171e157d844be4c",
   "size": 300,
   "start": "0x1502bd10"
  },
  "0x1502bf40": {
   "end": "0x1502bf8b",
   "form": "ret8_cc",
   "head16": "558bec833d7c6f0515007530687d0010",
   "head8": "558bec833d7c6f05",
   "insns_n": 23,
   "next_head8": "558bec833d7c6f05",
   "post_cc": 5,
   "pre_cc": 9,
   "prev_tail3": "cccccc",
   "sha256": "521b92f73d4f8dc9b7c04a1c68501ceeaa635c997f6b8582640a8b73e714bb67",
   "size": 75,
   "start": "0x1502bf40"
  },
  "0x1502bf90": {
   "end": "0x1502bffe",
   "form": "ret4_cc",
   "head16": "558bec833d7c6f0515007530687d0010",
   "head8": "558bec833d7c6f05",
   "insns_n": 35,
   "next_head8": "558bec833d7c6f05",
   "post_cc": 2,
   "pre_cc": 5,
   "prev_tail3": "cccccc",
   "sha256": "7ded9bf28655fbbfa1ec569a4126af3078414042651aa3d323f9d9b059d72a20",
   "size": 110,
   "start": "0x1502bf90"
  },
  "0x1502c000": {
   "end": "0x1502c09c",
   "form": "ret0xc_cc",
   "head16": "558bec833d7c6f0515007531687d0010",
   "head8": "558bec833d7c6f05",
   "insns_n": 56,
   "next_head8": "558bec833d7c6f05",
   "post_cc": 4,
   "pre_cc": 2,
   "prev_tail3": "00cccc",
   "sha256": "4e694253a81c560e983fcfbfdf53f01ef054fd26afe67a063bd1e59d1a040d97",
   "size": 156,
   "start": "0x1502c000"
  },
  "0x1502c0a0": {
   "end": "0x1502c17e",
   "form": "ret0xc_cc",
   "head16": "558bec833d7c6f05150075296a016a00",
   "head8": "558bec833d7c6f05",
   "insns_n": 70,
   "next_head8": "558bec833d7c6f05",
   "post_cc": 2,
   "pre_cc": 4,
   "prev_tail3": "cccccc",
   "sha256": "65ac31c3b19b4dcc39962d08aa9c8e0d98532f41fe6afdc162d2b23eac4ee7c2",
   "size": 222,
   "start": "0x1502c0a0"
  },
  "0x1502c180": {
   "end": "0x1502c2f2",
   "form": "cc_wall",
   "head16": "558bec833d7c6f0515007530687d0010",
   "head8": "558bec833d7c6f05",
   "insns_n": 111,
   "next_head8": "558bec833d7c6f05",
   "post_cc": 14,
   "pre_cc": 2,
   "prev_tail3": "00cccc",
   "sha256": "9c7105b38a5c84c8334044f05a12a37db8372683e78460a0691b3ce36059fb90",
   "size": 370,
   "start": "0x1502c180"
  },
  "0x1502c300": {
   "end": "0x1502c399",
   "form": "ret4_cc",
   "head16": "558bec833d7c6f0515007530687d0010",
   "head8": "558bec833d7c6f05",
   "insns_n": 50,
   "next_head8": "558bec833d7c6f05",
   "post_cc": 7,
   "pre_cc": 14,
   "prev_tail3": "cccccc",
   "sha256": "013217e8053894efa141e173351be1417c3a9e0548a6ec4d271380fc49c5467e",
   "size": 153,
   "start": "0x1502c300"
  },
  "0x1502c3a0": {
   "end": "0x1502c51e",
   "form": "ret0xc_cc",
   "head16": "558bec833d7c6f0515007530687d0010",
   "head8": "558bec833d7c6f05",
   "insns_n": 131,
   "next_head8": "558bec538b5d0c56",
   "post_cc": 2,
   "pre_cc": 7,
   "prev_tail3": "cccccc",
   "sha256": "fa430da6adbaa7e0cdc0feec13b335d8144e31f72a24fa85b7c46f9cc5bcce30",
   "size": 382,
   "start": "0x1502c3a0"
  },
  "0x1502c5e0": {
   "end": "0x1502c6c3",
   "form": "ret0x10_cc",
   "head16": "558bec833d7c6f05150075296a016a00",
   "head8": "558bec833d7c6f05",
   "insns_n": 79,
   "next_head8": "558bec833d7c6f05",
   "post_cc": 13,
   "pre_cc": 8,
   "prev_tail3": "cccccc",
   "sha256": "0fa9a7d75590271183531c1c75a2e719beedccbdab7c2f645c565c11962fbc3f",
   "size": 227,
   "start": "0x1502c5e0"
  },
  "0x1502c6d0": {
   "end": "0x1502c814",
   "form": "ret0xc_cc",
   "head16": "558bec833d7c6f0515007531687d0010",
   "head8": "558bec833d7c6f05",
   "insns_n": 110,
   "next_head8": "833d7c6f05150075",
   "post_cc": 12,
   "pre_cc": 13,
   "prev_tail3": "cccccc",
   "sha256": "3510a0da60186fec8cc33619ac8ced097d6dae76322a3a9d3ba8532e98f82757",
   "size": 324,
   "start": "0x1502c6d0"
  },
  "0x1502c820": {
   "end": "0x1502c8a9",
   "form": "ret_cc",
   "head16": "833d7c6f051500757f535657686c5305",
   "head8": "833d7c6f05150075",
   "insns_n": 35,
   "next_head8": "558bec833d7c6f05",
   "post_cc": 7,
   "pre_cc": 12,
   "prev_tail3": "cccccc",
   "sha256": "47eb9e0d43039aa06a40b46f26f4c2fe782e8ac6a3fc1edf3b3102646cbfda96",
   "size": 137,
   "start": "0x1502c820"
  }
 },
 "MNEM": {
  "0x1503ac60": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -32
    ],
    [
     "pop",
     -22
    ],
    [
     "je",
     -19
    ],
    [
     "test",
     -18
    ],
    [
     "sub",
     -14
    ],
    [
     "lea",
     -13
    ],
    [
     "add",
     -11
    ],
    [
     "jne",
     -6
    ],
    [
     "ret",
     -6
    ],
    [
     "inc",
     -5
    ],
    [
     "jmp",
     -5
    ],
    [
     "push",
     -5
    ],
    [
     "or",
     -4
    ],
    [
     "xor",
     -4
    ],
    [
     "and",
     -3
    ],
    [
     "jns",
     -3
    ],
    [
     "cmp",
     -2
    ],
    [
     "neg",
     -2
    ],
    [
     "sbb",
     -2
    ],
    [
     "shr",
     -2
    ],
    [
     "call",
     -1
    ],
    [
     "dec",
     -1
    ]
   ]
  },
  "0x1503ae30": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -6
    ],
    [
     "push",
     -4
    ],
    [
     "call",
     -2
    ],
    [
     "neg",
     -2
    ],
    [
     "pop",
     -2
    ],
    [
     "ret",
     -2
    ],
    [
     "sbb",
     -2
    ],
    [
     "jne",
     -1
    ],
    [
     "lea",
     -1
    ],
    [
     "test",
     -1
    ],
    [
     "xor",
     -1
    ]
   ]
  },
  "0x1503ba80": {
   "gsites": [],
   "mnem": [
    [
     "sub",
     -38
    ],
    [
     "mov",
     -35
    ],
    [
     "add",
     -25
    ],
    [
     "shl",
     -24
    ],
    [
     "movzx",
     -23
    ],
    [
     "xor",
     -18
    ],
    [
     "shr",
     -13
    ],
    [
     "pop",
     -4
    ],
    [
     "push",
     -4
    ],
    [
     "cmp",
     -2
    ],
    [
     "jmp",
     -2
    ],
    [
     "lea",
     -2
    ],
    [
     "dec",
     -1
    ],
    [
     "ja",
     -1
    ],
    [
     "jb",
     -1
    ],
    [
     "jne",
     -1
    ],
    [
     "mul",
     -1
    ],
    [
     "ret",
     -1
    ]
   ]
  },
  "0x1503efec": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -4
    ],
    [
     "call",
     -1
    ],
    [
     "jne",
     -1
    ],
    [
     "ret",
     -1
    ],
    [
     "test",
     -1
    ]
   ]
  },
  "0x1503effd": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -12
    ],
    [
     "call",
     -4
    ],
    [
     "push",
     -2
    ],
    [
     "ret",
     -2
    ],
    [
     "and",
     -1
    ],
    [
     "cmp",
     -1
    ],
    [
     "dec",
     -1
    ],
    [
     "je",
     -1
    ],
    [
     "jmp",
     -1
    ],
    [
     "js",
     -1
    ],
    [
     "sub",
     -1
    ]
   ]
  },
  "0x1503f650": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -21
    ],
    [
     "neg",
     -6
    ],
    [
     "or",
     -4
    ],
    [
     "div",
     -3
    ],
    [
     "jne",
     -3
    ],
    [
     "pop",
     -3
    ],
    [
     "push",
     -3
    ],
    [
     "sbb",
     -3
    ],
    [
     "xor",
     -3
    ],
    [
     "cmp",
     -2
    ],
    [
     "dec",
     -2
    ],
    [
     "inc",
     -2
    ],
    [
     "jb",
     -2
    ],
    [
     "jge",
     -2
    ],
    [
     "mul",
     -2
    ],
    [
     "rcr",
     -2
    ],
    [
     "shr",
     -2
    ],
    [
     "add",
     -1
    ],
    [
     "ja",
     -1
    ],
    [
     "jbe",
     -1
    ],
    [
     "jmp",
     -1
    ],
    [
     "ret",
     -1
    ]
   ]
  }
 },
 "NAIVE_NOTE": {
  "0x1503ba80": {
   "naive_end": "0x1503bca4",
   "naive_form": "cc_wall",
   "naive_insns_n": 206,
   "naive_size": 548
  }
 },
 "NEWT29_R304": {
  "0x1503ac60": [
   "0x15035e20+145"
  ],
  "0x1503ae30": [
   "0x1501d640+109",
   "0x1501d640+137",
   "0x1501d640+215"
  ],
  "0x1503ba80": [
   "0x1503a9e0+343"
  ],
  "0x1503efec": [
   "0x1503ef8d+70"
  ],
  "0x1503effd": [
   "0x1503ef8d+105"
  ],
  "0x1503f650": [
   "0x1503a4f0+90"
  ]
 },
 "ORDER19": [
  "0x1501d740",
  "0x1501d770",
  "0x1502a510",
  "0x1502aa70",
  "0x1502ab50",
  "0x1502ad10",
  "0x1502ad60",
  "0x1502afe0",
  "0x1502b3b0",
  "0x1502b4f0",
  "0x1502b560",
  "0x15035840",
  "0x15036570",
  "0x1503ab50",
  "0x1503b9f0",
  "0x1503c120",
  "0x1503ebd4",
  "0x1503eee8",
  "0x1503f200"
 ],
 "ORDER29": [
  "0x15009d80",
  "0x1501d640",
  "0x15027de0",
  "0x15027e20",
  "0x1502a920",
  "0x1502abf0",
  "0x1502ade0",
  "0x1502ae30",
  "0x1502b680",
  "0x1502b790",
  "0x15035850",
  "0x15035e20",
  "0x1503a4f0",
  "0x1503a9e0",
  "0x1503ec16",
  "0x1503ecb6",
  "0x1503ecd4",
  "0x1503ee18",
  "0x1503ef8d",
  "0x1503face",
  "0x1503fad4",
  "0x1503fada",
  "0x1503fae0",
  "0x1503fb25",
  "0x1503fb3a",
  "0x1503fb40",
  "0x1503fb46",
  "0x1503fb52",
  "0x1503fdc4"
 ],
 "ORDER3": [
  "0x1503ac60",
  "0x1503ae30",
  "0x1503ba80",
  "0x1503efec",
  "0x1503effd",
  "0x1503f650"
 ],
 "ORDID": {
  "0x1503ac60": [
   503
  ],
  "0x1503ae30": [
   578
  ],
  "0x1503ba80": [],
  "0x1503efec": [],
  "0x1503effd": [],
  "0x1503f650": []
 },
 "SIXSPAN": {
  "#401": [
   178224,
   178449
  ],
  "#403": [
   179776,
   179969
  ],
  "#405": [
   182448,
   182654
  ],
  "#461": [
   116624,
   119135
  ],
  "#501": [
   239296,
   239626
  ],
  "#569": [
   239072,
   239110
  ]
 }
}


def six_of_rva(rva):
    for od, sp in PIN["SIXSPAN"].items():
        if sp[0] <= rva < sp[1]:
            return od
    return None


def mnem_of(insns):
    mn = {}
    gs = []
    for o, h, m, op in insns:
        mn[m] = mn.get(m, 0) + 1
        for g in GATE_KEYS:
            if g in op:
                gs.append([o, m, op, g])
    out = sorted([[m, -c] for m, c in mn.items()], key=lambda x: (x[1], x[0]))
    return out, gs


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    args = ap.parse_args()

    A("[S0] 双基线")
    disk = hashlib.sha256(sdata).hexdigest()
    check(disk == PIN["BASE_STORM"]["sha256"], "Storm.dll sha mismatch")
    A("  Storm.dll sha256 == %s == PIN.BASE_STORM join（语料零桥直读机读）" % PIN["BASE_STORM"]["sha256"])

    A("[S1] R304 NEWT29 join＋双向 census 交叉核（misses=0）")
    ok = check(sorted(PIN["NEWT29_R304"].keys()) == sorted(PIN["ORDER3"]) and len(PIN["ORDER3"]) == 6,
               "R304 NEWT29 keys != ORDER3 6")
    miss = 0
    for key in PIN["ORDER3"]:
        head = int(key, 16)
        e8, _, _ = census(head)
        e8set = set("0x%x" % (image_base + s) for s in e8)
        for site in PIN["NEWT29_R304"][key]:
            caller, off = site.rsplit("+", 1)
            sv = "0x%x" % (int(caller, 16) + int(off))
            if sv not in e8set:
                miss += 1
    check(miss == 0, "NEWT29 census cross misses %d" % miss)
    A("  R304 NEWT29 %d 枚键集==本刀 ORDER3 6＝%s；双向交叉核＝R304 登记站 %d 站全落 census E8＝misses %d" % (
        len(PIN["NEWT29_R304"]), "恒等" if ok else "MISMATCH",
        sum(len(v) for v in PIN["NEWT29_R304"].values()), miss))

    A("[S2] 6 靶 extent live==PIN（4 首钉＋ae30/ba80 既档 join·内点入身体形 CONTAIN 机读）")
    for key in PIN["ORDER3"]:
        P = PIN["BODIES"][key]["pin"]
        head = int(key, 16)
        p, _ = pin(head - image_base)
        if key == "0x1503ba80":
            # ba80＝e0221 既档真界（naive walk 缝合假界越界勘注＝R644 同谱）：bounded 重钉
            bound_off = E0221_JOIN["end"] - head
            insns_nv, end_nv, form_nv = body_walk(head - image_base)
            seq = [x for x in insns_nv if x[0] < bound_off]
            post = cc_run_fwd(E0221_JOIN["end"] - image_base)
            blob = rb_rva(head - image_base, bound_off)
            p = {
                "start": "0x%x" % head, "end": "0x%x" % E0221_JOIN["end"],
                "size": bound_off, "insns_n": len(seq), "form": "seamless",
                "sha256": hashlib.sha256(blob).hexdigest(),
                "pre_cc": p["pre_cc"], "prev_tail3": p["prev_tail3"],
                "post_cc": post, "next_head8": rb_rva(E0221_JOIN["end"] - image_base + post, 8).hex(),
                "head8": p["head8"], "head16": p["head16"],
            }
        ok = True
        ok &= check(p["start"] == P["start"], "%s start" % key)
        ok &= check(p["end"] == P["end"], "%s end" % key)
        ok &= check(p["size"] == P["size"], "%s size" % key)
        ok &= check(p["insns_n"] == P["insns_n"], "%s insns" % key)
        ok &= check(p["form"] == P["form"], "%s form" % key)
        ok &= check(p["sha256"] == P["sha256"], "%s sha" % key)
        ok &= check(p["pre_cc"] == P["pre_cc"], "%s pre_cc" % key)
        ok &= check(p["post_cc"] == P["post_cc"], "%s post_cc" % key)
        ok &= check(p["head8"] == P["head8"], "%s head8" % key)
        ct = PIN["CONTAIN29"].get(key)
        A("  0x%s  %dB  %d insns  form=%s  pre=%d%s%s" % (
            key[2:], p["size"], p["insns_n"], p["form"], p["pre_cc"],
            ("  Storm!#%s" % "/".join(str(x) for x in PIN["ORDID"][key])) if PIN["ORDID"][key] else "",
            ("  ⊂29:%s" % ct[2:] if ct else "")))

    # e0134 既档 join（ae30 extent＋24 条参数校验壳）
    e34 = open(os.path.join(REPO, "docs", "evidence", "e0134.md"), "rb").read()
    m34 = re.search(rb"\[0x1503ae30,\s*(0x[0-9a-f]+)\)", e34)
    check(m34 is not None and int(m34.group(1), 16) == E0134_JOIN["end"], "e0134 extent end")
    Pa = PIN["BODIES"]["0x1503ae30"]["pin"]
    check(E0134_JOIN["end"] - int("0x1503ae30", 16) == Pa["size"] and Pa["insns_n"] == 24,
          "e0134 join size/insns")
    A("  0x1503ae30 extent＝e0134 既档 join（[0x1503ae30,0x%x) %dB/24 条参数校验壳＝零漂移）" % (
        E0134_JOIN["end"], Pa["size"]))

    # e0221 既档真界 join（ba80 extent＋ret 站）
    e21 = open(os.path.join(REPO, "docs", "evidence", "e0221.md"), "rb").read()
    m21 = re.search(rb"0x1503ba80,\s*0x1503bc76\)", e21)
    check(m21 is not None, "e0221 extent")
    check(b"0x1503bc73" in e21 and b"195" in e21, "e0221 ret site/insns tokens")
    Pb = PIN["BODIES"]["0x1503ba80"]["pin"]
    check(E0221_JOIN["end"] - int("0x1503ba80", 16) == Pb["size"], "e0221 join size")
    NV = PIN["NAIVE_NOTE"]["0x1503ba80"]
    check(NV["naive_size"] > Pb["size"], "naive overrun sanity")
    A("  0x1503ba80 extent＝e0221 既档真界 join（[0x1503ba80,0x%x) %dB·ret 4 @0x1503bc73＝零漂移"
      "·naive walk 缝合假界越界勘注＝naive %dB/%d %s 至 %s 撞 cc＝真界以 e0221 为准〔R644 同谱〕"
      "·指令计数 195（档·不含尾 ret 读法）vs %d（本刀 bounded 全含尾 ret）＝差 1 笔如实登记）" % (
          E0221_JOIN["end"], Pb["size"], NV["naive_size"], NV["naive_insns_n"],
          NV["naive_form"], NV["naive_end"], Pb["insns_n"]))

    A("[S3] 6 靶全 SEQ 逐句清单（逐件 live==PIN 四字段全行恒等）")
    tot = 0
    for key in PIN["ORDER3"]:
        head = int(key, 16)
        insns, _, _ = body_walk(head - image_base)
        if key == "0x1503ba80":
            bound_off = E0221_JOIN["end"] - head
            insns = [x for x in insns if x[0] < bound_off]
        ps = PIN["BODIES"][key]["seq"]
        ok = check(len(insns) == len(ps), "SEQ %s count" % key)
        for (o, h, m, op), (po, ph, pm, pop_) in zip(insns, ps):
            if not check(o == po and h == ph and m == pm and op == pop_, "SEQ %s off %d" % (key, o)):
                break
        tot += len(insns)
        A("  0x%s  %d 条全行恒等" % (key[2:], len(insns)))
    check(tot == sum(PIN["BODIES"][k]["pin"]["insns_n"] for k in PIN["ORDER3"]),
          "S3 total %d" % tot)
    A("  合计 %d 条＝6 靶 insns_n 和恒等" % tot)

    A("[S4] census 三通道（逐件 live==PIN）")
    for key in PIN["ORDER3"]:
        head = int(key, 16)
        e8, e9, dw = census(head)
        P = PIN["CEN"][key]
        check(["0x%x" % (image_base + s) for s in e8] == P["e8"], "CEN %s E8" % key)
        check(["0x%x" % (image_base + s) for s in e9] == P["e9"], "CEN %s E9" % key)
        check(dw == P["dw"], "CEN %s dw" % key)
        od = PIN["ORDID"][key]
        A("  0x%s  E8=%d  E9=%d  dw=%d%s%s" % (key[2:], len(e8), len(e9), len(dw),
          ("  Storm!#%s" % "/".join(str(x) for x in od)) if od else "",
          ("  dw@%s" % ",".join(dw) if dw else "")))

    A("[S5] Storm 导出表 ord 身份（live 重解析==PIN＋e0033/e0006 既档 join）")
    base, nfuncs, nnames, ord2va = export_table()
    BE = PIN["EXPORT_INFO"]
    check(base == BE["base"], "export base")
    check(nfuncs == BE["nfuncs"], "export nfuncs")
    check(nnames == BE["nnames"], "export nnames")
    A("  导出表 Base=%d  NumFuncs=%d  Named=%d（live==PIN 机械重解析）" % (base, nfuncs, nnames))
    for key in PIN["ORDER3"]:
        rva = int(key, 16) - image_base
        ords = sorted(o for o, r in ord2va.items() if r == rva)
        check(ords == sorted(PIN["ORDID"][key]), "ORDID %s" % key)
    e33 = open(os.path.join(REPO, "evidence", "summaries", "e0033-storm-ordinals.txt"), "rb").read()
    m33 = {}
    for mm in re.finditer(rb"(?m)^(\d+)\s+(0x[0-9a-fA-F]+)\s*$", e33):
        m33[int(mm.group(1))] = int(mm.group(2), 16)
    check(m33.get(503) == 0x1503ac60 and m33.get(578) == 0x1503ae30, "e0033 #503/#578 VA join")
    e06raw = open(os.path.join(REPO, "evidence", "summaries", "e0006-storm-ordinals.txt"), "rb").read()
    m06 = {}
    for ln6 in e06raw.split(b"\r\n"):
        p6 = ln6.split(b"\t")
        if len(p6) >= 3 and p6[0].strip().isdigit():
            m06[int(p6[0])] = int(p6[1].strip(), 16)
    for o, key in ((503, "0x1503ac60"), (578, "0x1503ae30")):
        if o in m06:
            check(m06[o] == int(key, 16), "e0006 #%d VA" % o)
    A("  本刀 6 靶 ord＝{#503 0x1503ac60/#578 0x1503ae30}导出表机读＋e0033 既档 406 条 join＋e0006 既档 join"
      "·其余 4 靶（ba80/efec/effd/f650）导出表零映射＝无名内部体")

    A("[S6] 出站 call 表（逐件 live==PIN·targ3/targ29/targ19/newt4 归属）")
    nc = 0
    t3t, t29t, t19t, t2h, t2s, newt4 = [], [], [], [], [], {}
    T3 = set(PIN["ORDER3"])
    T29 = set(PIN["ORDER29"])
    for key in PIN["ORDER3"]:
        head = int(key, 16)
        insns, _, _ = body_walk(head - image_base)
        if key == "0x1503ba80":
            bound_off = E0221_JOIN["end"] - head
            insns = [x for x in insns if x[0] < bound_off]
        cs = []
        for o, h, m, op in insns:
            if m != "call":
                continue
            tgt = op if op.startswith("0x") else "ind:%s" % op
            tag = None
            if op.startswith("0x"):
                tv = int(op, 16)
                if op == key:
                    tag = "self"
                elif op in T3:
                    tag = "targ3:" + op
                    t3t.append([key, o, op])
                elif op in T29:
                    tag = "targ29:" + op
                    t29t.append([key, o, op])
                elif op in PIN["ORDER19"]:
                    tag = "targ19:" + op
                    t19t.append([key, o, op])
                elif op in PIN["HOSTS19"]:
                    tag = "host:" + op
                    t2h.append([key, o, op])
                elif six_of_rva(tv - image_base):
                    tag = six_of_rva(tv - image_base)
                    t2s.append([key, o, op, tag])
                else:
                    newt4.setdefault(op, []).append("%s+%d" % (key, o))
            ent = {"off": o, "target": tgt}
            if tag is not None:
                ent["tag"] = tag
            cs.append(ent)
            A("  0x%s +%d -> %s%s" % (key[2:], o, tgt, ("(%s)" % tag) if tag else ""))
        check(cs == PIN["CALLS"][key], "CALLS %s" % key)
        nc += len(cs)
    ST = PIN["CALLSTAT"]
    check(t3t == ST["t3t"] and t29t == ST["t29t"] and t19t == ST["t19t"], "CALLSTAT dirs")
    check(t2h == ST["t2h"] and t2s == ST["t2s"], "CALLSTAT host/six")
    check(newt4 == ST["newt4"], "CALLSTAT newt4")
    A("  call 站合计 %d＝t3t %d＋t29t %d＋t19t %d（ac60/ae30→0x1501d770＝raise 原语·e0134/e0294 既档承）"
      "＋t2h 0＋t2s 0＋四阶新靶 2 {0x1503a3f0＝e0331 既档承档（#578 引擎委托体·委托 MSVCR !_vsnprintf）"
      "·0x1503fb4c＝四阶新靶登记}" % (nc, len(t3t), len(t29t), len(t19t)))

    A("[S7] 门站谱＋mnem 直方（逐件 live==PIN）")
    ng = 0
    for key in PIN["ORDER3"]:
        head = int(key, 16)
        insns, _, _ = body_walk(head - image_base)
        if key == "0x1503ba80":
            bound_off = E0221_JOIN["end"] - head
            insns = [x for x in insns if x[0] < bound_off]
        mn, gs = mnem_of(insns)
        check(gs == PIN["MNEM"][key]["gsites"], "GSITES %s" % key)
        check(mn == PIN["MNEM"][key]["mnem"], "MNEM %s" % key)
        ng += len(gs)
        for s in gs:
            A("  0x%s +%d %s %s  gate=%s" % (key[2:], s[0], s[1], s[2], s[3]))
    A("  门站合计 %d（GATE_KEYS 四键全域·6 靶体内零命中＝SMem 核体引门域外）" % ng)

    A("[S8] 克隆族负证（6 靶 sha 两两互异＝克隆族恰 0）")
    shas = [PIN["BODIES"][k]["pin"]["sha256"] for k in PIN["ORDER3"]]
    check(len(set(shas)) == 6, "clone family")
    A("  6 靶 sha256 两两互异＝克隆族恰 0（负证）")

    n_pass = sum(CHECKS)
    total = len(CHECKS)
    A("")
    A("SELF-CHECK %d/%d %s" % (n_pass, total, "ALL PASS" if not FAILS else "FAIL"))
    if FAILS:
        for f in FAILS[:40]:
            print("FAIL:", f)

    if args.write:
        body = NL.join(OUT) + NL
        with open(SUMMARY, "wb") as fh:
            fh.write(body.encode("utf-8"))
        print("summary written:", SUMMARY)
        print("summary sha256:", hashlib.sha256(body.encode("utf-8")).hexdigest())
    return 0 if not FAILS else 1


if __name__ == "__main__":
    sys.exit(main())
