# -*- coding: utf-8 -*-
# R308 探针（RENDER-STORMTARG5-EV·probe_render_stormtarg5_ev.py）：R307 节沿留移交①兑现＋余力②
# ＝五阶新靶 2 枚 own-body 逐句展开＝extent 首钉（0x15035480 955B/258 ret_cc pre1·
#   0x15035820 27B/10 ret_cc pre0）＋全 SEQ 268 条＋census 三通道＋出站 call 表（targ19 5 站
#   ＋targ5 1＝35820→35480＋ind IAT 3 槽 {0x15041260＝MSVCR120!_snprintf×3/0x15041290＝
#   memmove/0x150412bc＝strstr}＋35480 +945 self 自递归＋六阶新靶 4 {ef00/35290/35410/ee0c}）
#   ＋ord 零映射＝无名内部体＋NEWT5 双向 census 交叉核 misses=0＋克隆族恰 0＝余力②＝
#   a3f0 第二 caller 站 0x1503b8dc 宿主归容＝0x1503b8b0 51B/23 ret_cc（membership/stream/
#   edge 三通道全 True·edge→0x1503a3f0 逐位合·回扫 attempt 恰 1）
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-stormtarg5-ev.txt")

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
 "B8DC_HOST": {
  "attempts": [
   {
    "att": 0,
    "back": 44,
    "cand": "0x1503b8b0",
    "covers_site": True,
    "end": "0x1503b8e3",
    "form": "ret_cc",
    "insns_n": 23,
    "size": 51,
    "wall_at": "0x1503b8af"
   }
  ],
  "edge": True,
  "edge_target": "0x1503a3f0",
  "head8": "558bec8b4d088b55",
  "insns_n": 23,
  "membership": True,
  "pin": {
   "end": "0x1503b8e3",
   "form": "ret_cc",
   "head16": "558bec8b4d088b5510f7d98bc21bc9f7",
   "head8": "558bec8b4d088b55",
   "insns_n": 23,
   "next_head8": "558bec5153578bfa",
   "post_cc": 13,
   "pre_cc": 13,
   "prev_tail3": "cccccc",
   "sha256": "53a2d6ee3df894d9a8676342a692fe184d928a24b891d21e402f0589c988a234",
   "size": 51,
   "start": "0x1503b8b0"
  },
  "site": "0x1503b8dc",
  "site_off": 44,
  "size": 51,
  "stream": True
 },
 "BASE_STORM": {
  "sha256": "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
 },
 "BODIES": {
  "0x15035480": {
   "pin": {
    "end": "0x1503583b",
    "form": "ret_cc",
    "head16": "558becb824190000e8739a0000a10097",
    "head8": "558becb824190000",
    "insns_n": 258,
    "next_head8": "ff0524770515c3cc",
    "post_cc": 5,
    "pre_cc": 1,
    "prev_tail3": "5dc3cc",
    "sha256": "da41351d01231b2b922c27176960e98fd79377e6a1003cba6b49000ff99c4018",
    "size": 955,
    "start": "0x15035480"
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
     "b824190000",
     "mov",
     "eax, 0x1924"
    ],
    [
     8,
     "e8739a0000",
     "call",
     "0x1503ef00"
    ],
    [
     13,
     "a100970415",
     "mov",
     "eax, dword ptr [0x15049700]"
    ],
    [
     18,
     "33c5",
     "xor",
     "eax, ebp"
    ],
    [
     20,
     "8945fc",
     "mov",
     "dword ptr [ebp - 4], eax"
    ],
    [
     23,
     "8b450c",
     "mov",
     "eax, dword ptr [ebp + 0xc]"
    ],
    [
     26,
     "53",
     "push",
     "ebx"
    ],
    [
     27,
     "8b5d10",
     "mov",
     "ebx, dword ptr [ebp + 0x10]"
    ],
    [
     30,
     "48",
     "dec",
     "eax"
    ],
    [
     31,
     "56",
     "push",
     "esi"
    ],
    [
     32,
     "57",
     "push",
     "edi"
    ],
    [
     33,
     "8b7d08",
     "mov",
     "edi, dword ptr [ebp + 8]"
    ],
    [
     36,
     "03c7",
     "add",
     "eax, edi"
    ],
    [
     38,
     "68fc030000",
     "push",
     "0x3fc"
    ],
    [
     43,
     "8985f8e6ffff",
     "mov",
     "dword ptr [ebp - 0x1908], eax"
    ],
    [
     49,
     "8d8500f3ffff",
     "lea",
     "eax, [ebp - 0xd00]"
    ],
    [
     55,
     "6a00",
     "push",
     "0"
    ],
    [
     57,
     "50",
     "push",
     "eax"
    ],
    [
     58,
     "899de4e6ffff",
     "mov",
     "dword ptr [ebp - 0x191c], ebx"
    ],
    [
     64,
     "89bddce6ffff",
     "mov",
     "dword ptr [ebp - 0x1924], edi"
    ],
    [
     70,
     "c785fcf2ffff00000000",
     "mov",
     "dword ptr [ebp - 0xd04], 0"
    ],
    [
     80,
     "e8ff960000",
     "call",
     "0x1503ebd4"
    ],
    [
     85,
     "68f8070000",
     "push",
     "0x7f8"
    ],
    [
     90,
     "8d8504f7ffff",
     "lea",
     "eax, [ebp - 0x8fc]"
    ],
    [
     96,
     "c785fcf6ffff00000000",
     "mov",
     "dword ptr [ebp - 0x904], 0"
    ],
    [
     106,
     "6a00",
     "push",
     "0"
    ],
    [
     108,
     "50",
     "push",
     "eax"
    ],
    [
     109,
     "c78500f7ffff00000000",
     "mov",
     "dword ptr [ebp - 0x900], 0"
    ],
    [
     119,
     "e8d8960000",
     "call",
     "0x1503ebd4"
    ],
    [
     124,
     "68fc0b0000",
     "push",
     "0xbfc"
    ],
    [
     129,
     "8d8500e7ffff",
     "lea",
     "eax, [ebp - 0x1900]"
    ],
    [
     135,
     "c785fce6ffff00000000",
     "mov",
     "dword ptr [ebp - 0x1904], 0"
    ],
    [
     145,
     "6a00",
     "push",
     "0"
    ],
    [
     147,
     "50",
     "push",
     "eax"
    ],
    [
     148,
     "e8bb960000",
     "call",
     "0x1503ebd4"
    ],
    [
     153,
     "83c424",
     "add",
     "esp, 0x24"
    ],
    [
     156,
     "c785e8e6ffff00000000",
     "mov",
     "dword ptr [ebp - 0x1918], 0"
    ],
    [
     166,
     "33d2",
     "xor",
     "edx, edx"
    ],
    [
     168,
     "8d8500e7ffff",
     "lea",
     "eax, [ebp - 0x1900]"
    ],
    [
     174,
     "8995f0e6ffff",
     "mov",
     "dword ptr [ebp - 0x1910], edx"
    ],
    [
     180,
     "8985ece6ffff",
     "mov",
     "dword ptr [ebp - 0x1914], eax"
    ],
    [
     186,
     "eb06",
     "jmp",
     "0x15035542"
    ],
    [
     188,
     "8b95f0e6ffff",
     "mov",
     "edx, dword ptr [ebp - 0x1910]"
    ],
    [
     194,
     "8a03",
     "mov",
     "al, byte ptr [ebx]"
    ],
    [
     196,
     "43",
     "inc",
     "ebx"
    ],
    [
     197,
     "899df4e6ffff",
     "mov",
     "dword ptr [ebp - 0x190c], ebx"
    ],
    [
     203,
     "3c25",
     "cmp",
     "al, 0x25"
    ],
    [
     205,
     "7572",
     "jne",
     "0x150355c1"
    ],
    [
     207,
     "8d85e8e6ffff",
     "lea",
     "eax, [ebp - 0x1918]"
    ],
    [
     213,
     "50",
     "push",
     "eax"
    ],
    [
     214,
     "8d95e0e6ffff",
     "lea",
     "edx, [ebp - 0x1920]"
    ],
    [
     220,
     "8d8df4e6ffff",
     "lea",
     "ecx, [ebp - 0x190c]"
    ],
    [
     226,
     "8d73ff",
     "lea",
     "esi, [ebx - 1]"
    ],
    [
     229,
     "e826fdffff",
     "call",
     "0x15035290"
    ],
    [
     234,
     "8b9df4e6ffff",
     "mov",
     "ebx, dword ptr [ebp - 0x190c]"
    ],
    [
     240,
     "8bc8",
     "mov",
     "ecx, eax"
    ],
    [
     242,
     "8b85ece6ffff",
     "mov",
     "eax, dword ptr [ebp - 0x1914]"
    ],
    [
     248,
     "8b95e8e6ffff",
     "mov",
     "edx, dword ptr [ebp - 0x1918]"
    ],
    [
     254,
     "8970fc",
     "mov",
     "dword ptr [eax - 4], esi"
    ],
    [
     257,
     "8bc3",
     "mov",
     "eax, ebx"
    ],
    [
     259,
     "2bc6",
     "sub",
     "eax, esi"
    ],
    [
     261,
     "8bb5ece6ffff",
     "mov",
     "esi, dword ptr [ebp - 0x1914]"
    ],
    [
     267,
     "8906",
     "mov",
     "dword ptr [esi], eax"
    ],
    [
     269,
     "895604",
     "mov",
     "dword ptr [esi + 4], edx"
    ],
    [
     272,
     "83c60c",
     "add",
     "esi, 0xc"
    ],
    [
     275,
     "89b5ece6ffff",
     "mov",
     "dword ptr [ebp - 0x1914], esi"
    ],
    [
     281,
     "85c9",
     "test",
     "ecx, ecx"
    ],
    [
     283,
     "7e9f",
     "jle",
     "0x1503553c"
    ],
    [
     285,
     "8b85e0e6ffff",
     "mov",
     "eax, dword ptr [ebp - 0x1920]"
    ],
    [
     291,
     "898495fcf2ffff",
     "mov",
     "dword ptr [ebp + edx*4 - 0xd04], eax"
    ],
    [
     298,
     "42",
     "inc",
     "edx"
    ],
    [
     299,
     "8995e8e6ffff",
     "mov",
     "dword ptr [ebp - 0x1918], edx"
    ],
    [
     305,
     "3995f0e6ffff",
     "cmp",
     "dword ptr [ebp - 0x1910], edx"
    ],
    [
     311,
     "7d83",
     "jge",
     "0x1503553c"
    ],
    [
     313,
     "8995f0e6ffff",
     "mov",
     "dword ptr [ebp - 0x1910], edx"
    ],
    [
     319,
     "eb81",
     "jmp",
     "0x15035542"
    ],
    [
     321,
     "84c0",
     "test",
     "al, al"
    ],
    [
     323,
     "0f8579ffffff",
     "jne",
     "0x15035542"
    ],
    [
     329,
     "33c9",
     "xor",
     "ecx, ecx"
    ],
    [
     331,
     "85d2",
     "test",
     "edx, edx"
    ],
    [
     333,
     "7e76",
     "jle",
     "0x15035645"
    ],
    [
     335,
     "8b4514",
     "mov",
     "eax, dword ptr [ebp + 0x14]"
    ],
    [
     338,
     "0f57c9",
     "xorps",
     "xmm1, xmm1"
    ],
    [
     341,
     "8d70f8",
     "lea",
     "esi, [eax - 8]"
    ],
    [
     344,
     "8d58fc",
     "lea",
     "ebx, [eax - 4]"
    ],
    [
     347,
     "eb03",
     "jmp",
     "0x150355e0"
    ],
    [
     349,
     "8d4900",
     "lea",
     "ecx, [ecx]"
    ],
    [
     352,
     "8b848dfcf2ffff",
     "mov",
     "eax, dword ptr [ebp + ecx*4 - 0xd04]"
    ],
    [
     359,
     "83f803",
     "cmp",
     "eax, 3"
    ],
    [
     362,
     "774b",
     "ja",
     "0x15035637"
    ],
    [
     364,
     "ff2485fc570315",
     "jmp",
     "dword ptr [eax*4 + 0x150357fc]"
    ],
    [
     371,
     "8b4304",
     "mov",
     "eax, dword ptr [ebx + 4]"
    ],
    [
     374,
     "83c304",
     "add",
     "ebx, 4"
    ],
    [
     377,
     "83c604",
     "add",
     "esi, 4"
    ],
    [
     380,
     "8984cdfcf6ffff",
     "mov",
     "dword ptr [ebp + ecx*8 - 0x904], eax"
    ],
    [
     387,
     "eb3b",
     "jmp",
     "0x15035640"
    ],
    [
     389,
     "8b4608",
     "mov",
     "eax, dword ptr [esi + 8]"
    ],
    [
     392,
     "83c308",
     "add",
     "ebx, 8"
    ],
    [
     395,
     "83c608",
     "add",
     "esi, 8"
    ],
    [
     398,
     "8984cdfcf6ffff",
     "mov",
     "dword ptr [ebp + ecx*8 - 0x904], eax"
    ],
    [
     405,
     "8b4604",
     "mov",
     "eax, dword ptr [esi + 4]"
    ],
    [
     408,
     "8984cd00f7ffff",
     "mov",
     "dword ptr [ebp + ecx*8 - 0x900], eax"
    ],
    [
     415,
     "eb1f",
     "jmp",
     "0x15035640"
    ],
    [
     417,
     "f20f104608",
     "movsd",
     "xmm0, qword ptr [esi + 8]"
    ],
    [
     422,
     "83c308",
     "add",
     "ebx, 8"
    ],
    [
     425,
     "83c608",
     "add",
     "esi, 8"
    ],
    [
     428,
     "f20f1184cdfcf6ffff",
     "movsd",
     "qword ptr [ebp + ecx*8 - 0x904], xmm0"
    ],
    [
     437,
     "eb09",
     "jmp",
     "0x15035640"
    ],
    [
     439,
     "f20f118ccdfcf6ffff",
     "movsd",
     "qword ptr [ebp + ecx*8 - 0x904], xmm1"
    ],
    [
     448,
     "41",
     "inc",
     "ecx"
    ],
    [
     449,
     "3bca",
     "cmp",
     "ecx, edx"
    ],
    [
     451,
     "7c9b",
     "jl",
     "0x150355e0"
    ],
    [
     453,
     "3bbdf8e6ffff",
     "cmp",
     "edi, dword ptr [ebp - 0x1908]"
    ],
    [
     459,
     "0f8387010000",
     "jae",
     "0x150357d8"
    ],
    [
     465,
     "8bb5e4e6ffff",
     "mov",
     "esi, dword ptr [ebp - 0x191c]"
    ],
    [
     471,
     "8d8dfce6ffff",
     "lea",
     "ecx, [ebp - 0x1904]"
    ],
    [
     477,
     "8d4900",
     "lea",
     "ecx, [ecx]"
    ],
    [
     480,
     "8a06",
     "mov",
     "al, byte ptr [esi]"
    ],
    [
     482,
     "46",
     "inc",
     "esi"
    ],
    [
     483,
     "89b5e4e6ffff",
     "mov",
     "dword ptr [ebp - 0x191c], esi"
    ],
    [
     489,
     "84c0",
     "test",
     "al, al"
    ],
    [
     491,
     "0f8467010000",
     "je",
     "0x150357d8"
    ],
    [
     497,
     "3c25",
     "cmp",
     "al, 0x25"
    ],
    [
     499,
     "7408",
     "je",
     "0x1503567d"
    ],
    [
     501,
     "8807",
     "mov",
     "byte ptr [edi], al"
    ],
    [
     503,
     "47",
     "inc",
     "edi"
    ],
    [
     504,
     "e94f010000",
     "jmp",
     "0x150357cc"
    ],
    [
     509,
     "8bf1",
     "mov",
     "esi, ecx"
    ],
    [
     511,
     "8d85fcfeffff",
     "lea",
     "eax, [ebp - 0x104]"
    ],
    [
     517,
     "83c10c",
     "add",
     "ecx, 0xc"
    ],
    [
     520,
     "898de0e6ffff",
     "mov",
     "dword ptr [ebp - 0x1920], ecx"
    ],
    [
     526,
     "8b5e04",
     "mov",
     "ebx, dword ptr [esi + 4]"
    ],
    [
     529,
     "53",
     "push",
     "ebx"
    ],
    [
     530,
     "ff36",
     "push",
     "dword ptr [esi]"
    ],
    [
     532,
     "50",
     "push",
     "eax"
    ],
    [
     533,
     "e8669b0000",
     "call",
     "0x1503f200"
    ],
    [
     538,
     "83c40c",
     "add",
     "esp, 0xc"
    ],
    [
     541,
     "81fb00010000",
     "cmp",
     "ebx, 0x100"
    ],
    [
     547,
     "0f834b010000",
     "jae",
     "0x150357f4"
    ],
    [
     553,
     "8d8dfcfeffff",
     "lea",
     "ecx, [ebp - 0x104]"
    ],
    [
     559,
     "c6841dfcfeffff00",
     "mov",
     "byte ptr [ebp + ebx - 0x104], 0"
    ],
    [
     567,
     "e854fdffff",
     "call",
     "0x15035410"
    ],
    [
     572,
     "8b5608",
     "mov",
     "edx, dword ptr [esi + 8]"
    ],
    [
     575,
     "8995f4e6ffff",
     "mov",
     "dword ptr [ebp - 0x190c], edx"
    ],
    [
     581,
     "83bc95fcf2ffff02",
     "cmp",
     "dword ptr [ebp + edx*4 - 0xd04], 2"
    ],
    [
     589,
     "7556",
     "jne",
     "0x15035725"
    ],
    [
     591,
     "8d85fcfeffff",
     "lea",
     "eax, [ebp - 0x104]"
    ],
    [
     597,
     "685c3e0415",
     "push",
     "0x15043e5c"
    ],
    [
     602,
     "50",
     "push",
     "eax"
    ],
    [
     603,
     "ff15bc120415",
     "call",
     "dword ptr [0x150412bc]"
    ],
    [
     609,
     "8bf0",
     "mov",
     "esi, eax"
    ],
    [
     611,
     "83c408",
     "add",
     "esp, 8"
    ],
    [
     614,
     "85f6",
     "test",
     "esi, esi"
    ],
    [
     616,
     "7435",
     "je",
     "0x1503571f"
    ],
    [
     618,
     "8bce",
     "mov",
     "ecx, esi"
    ],
    [
     620,
     "8d5101",
     "lea",
     "edx, [ecx + 1]"
    ],
    [
     623,
     "90",
     "nop",
     ""
    ],
    [
     624,
     "8a01",
     "mov",
     "al, byte ptr [ecx]"
    ],
    [
     626,
     "41",
     "inc",
     "ecx"
    ],
    [
     627,
     "84c0",
     "test",
     "al, al"
    ],
    [
     629,
     "75f9",
     "jne",
     "0x150356f0"
    ],
    [
     631,
     "2bca",
     "sub",
     "ecx, edx"
    ],
    [
     633,
     "8d41ff",
     "lea",
     "eax, [ecx - 1]"
    ],
    [
     636,
     "50",
     "push",
     "eax"
    ],
    [
     637,
     "8d4602",
     "lea",
     "eax, [esi + 2]"
    ],
    [
     640,
     "50",
     "push",
     "eax"
    ],
    [
     641,
     "8d4603",
     "lea",
     "eax, [esi + 3]"
    ],
    [
     644,
     "50",
     "push",
     "eax"
    ],
    [
     645,
     "ff1590120415",
     "call",
     "dword ptr [0x15041290]"
    ],
    [
     651,
     "66a1603e0415",
     "mov",
     "ax, word ptr [0x15043e60]"
    ],
    [
     657,
     "83c40c",
     "add",
     "esp, 0xc"
    ],
    [
     660,
     "668906",
     "mov",
     "word ptr [esi], ax"
    ],
    [
     663,
     "a0623e0415",
     "mov",
     "al, byte ptr [0x15043e62]"
    ],
    [
     668,
     "884602",
     "mov",
     "byte ptr [esi + 2], al"
    ],
    [
     671,
     "8b95f4e6ffff",
     "mov",
     "edx, dword ptr [ebp - 0x190c]"
    ],
    [
     677,
     "8b8c95fcf2ffff",
     "mov",
     "ecx, dword ptr [ebp + edx*4 - 0xd04]"
    ],
    [
     684,
     "33c0",
     "xor",
     "eax, eax"
    ],
    [
     686,
     "83f904",
     "cmp",
     "ecx, 4"
    ],
    [
     689,
     "0f8784000000",
     "ja",
     "0x150357bb"
    ],
    [
     695,
     "ff248d0c580315",
     "jmp",
     "dword ptr [ecx*4 + 0x1503580c]"
    ],
    [
     702,
     "ffb4d5fcf6ffff",
     "push",
     "dword ptr [ebp + edx*8 - 0x904]"
    ],
    [
     709,
     "8d85fcfeffff",
     "lea",
     "eax, [ebp - 0x104]"
    ],
    [
     715,
     "50",
     "push",
     "eax"
    ],
    [
     716,
     "8b85f8e6ffff",
     "mov",
     "eax, dword ptr [ebp - 0x1908]"
    ],
    [
     722,
     "2bc7",
     "sub",
     "eax, edi"
    ],
    [
     724,
     "40",
     "inc",
     "eax"
    ],
    [
     725,
     "50",
     "push",
     "eax"
    ],
    [
     726,
     "57",
     "push",
     "edi"
    ],
    [
     727,
     "ff1560120415",
     "call",
     "dword ptr [0x15041260]"
    ],
    [
     733,
     "83c410",
     "add",
     "esp, 0x10"
    ],
    [
     736,
     "eb59",
     "jmp",
     "0x150357bb"
    ],
    [
     738,
     "ffb4d500f7ffff",
     "push",
     "dword ptr [ebp + edx*8 - 0x900]"
    ],
    [
     745,
     "ffb4d5fcf6ffff",
     "push",
     "dword ptr [ebp + edx*8 - 0x904]"
    ],
    [
     752,
     "8d85fcfeffff",
     "lea",
     "eax, [ebp - 0x104]"
    ],
    [
     758,
     "50",
     "push",
     "eax"
    ],
    [
     759,
     "8b85f8e6ffff",
     "mov",
     "eax, dword ptr [ebp - 0x1908]"
    ],
    [
     765,
     "2bc7",
     "sub",
     "eax, edi"
    ],
    [
     767,
     "40",
     "inc",
     "eax"
    ],
    [
     768,
     "50",
     "push",
     "eax"
    ],
    [
     769,
     "57",
     "push",
     "edi"
    ],
    [
     770,
     "ff1560120415",
     "call",
     "dword ptr [0x15041260]"
    ],
    [
     776,
     "83c414",
     "add",
     "esp, 0x14"
    ],
    [
     779,
     "eb2e",
     "jmp",
     "0x150357bb"
    ],
    [
     781,
     "f20f1084d5fcf6ffff",
     "movsd",
     "xmm0, qword ptr [ebp + edx*8 - 0x904]"
    ],
    [
     790,
     "83ec08",
     "sub",
     "esp, 8"
    ],
    [
     793,
     "f20f110424",
     "movsd",
     "qword ptr [esp], xmm0"
    ],
    [
     798,
     "ebd0",
     "jmp",
     "0x15035770"
    ],
    [
     800,
     "8d85fcfeffff",
     "lea",
     "eax, [ebp - 0x104]"
    ],
    [
     806,
     "50",
     "push",
     "eax"
    ],
    [
     807,
     "8b85f8e6ffff",
     "mov",
     "eax, dword ptr [ebp - 0x1908]"
    ],
    [
     813,
     "2bc7",
     "sub",
     "eax, edi"
    ],
    [
     815,
     "40",
     "inc",
     "eax"
    ],
    [
     816,
     "50",
     "push",
     "eax"
    ],
    [
     817,
     "57",
     "push",
     "edi"
    ],
    [
     818,
     "ff1560120415",
     "call",
     "dword ptr [0x15041260]"
    ],
    [
     824,
     "83c40c",
     "add",
     "esp, 0xc"
    ],
    [
     827,
     "8bb5e4e6ffff",
     "mov",
     "esi, dword ptr [ebp - 0x191c]"
    ],
    [
     833,
     "03f8",
     "add",
     "edi, eax"
    ],
    [
     835,
     "8b8de0e6ffff",
     "mov",
     "ecx, dword ptr [ebp - 0x1920]"
    ],
    [
     841,
     "4e",
     "dec",
     "esi"
    ],
    [
     842,
     "03f3",
     "add",
     "esi, ebx"
    ],
    [
     844,
     "3bbdf8e6ffff",
     "cmp",
     "edi, dword ptr [ebp - 0x1908]"
    ],
    [
     850,
     "0f8288feffff",
     "jb",
     "0x15035660"
    ],
    [
     856,
     "8b4dfc",
     "mov",
     "ecx, dword ptr [ebp - 4]"
    ],
    [
     859,
     "c60700",
     "mov",
     "byte ptr [edi], 0"
    ],
    [
     862,
     "33cd",
     "xor",
     "ecx, ebp"
    ],
    [
     864,
     "2bbddce6ffff",
     "sub",
     "edi, dword ptr [ebp - 0x1924]"
    ],
    [
     870,
     "8bc7",
     "mov",
     "eax, edi"
    ],
    [
     872,
     "5f",
     "pop",
     "edi"
    ],
    [
     873,
     "5e",
     "pop",
     "esi"
    ],
    [
     874,
     "5b",
     "pop",
     "ebx"
    ],
    [
     875,
     "e8f8960000",
     "call",
     "0x1503eee8"
    ],
    [
     880,
     "8be5",
     "mov",
     "esp, ebp"
    ],
    [
     882,
     "5d",
     "pop",
     "ebp"
    ],
    [
     883,
     "c3",
     "ret",
     ""
    ],
    [
     884,
     "e813960000",
     "call",
     "0x1503ee0c"
    ],
    [
     889,
     "8d4900",
     "lea",
     "ecx, [ecx]"
    ],
    [
     892,
     "f355",
     "push",
     "ebp"
    ],
    [
     894,
     "0315f3550315",
     "add",
     "edx, dword ptr [0x150355f3]"
    ],
    [
     900,
     "0556031521",
     "add",
     "eax, 0x21150356"
    ],
    [
     905,
     "56",
     "push",
     "esi"
    ],
    [
     906,
     "03153e570315",
     "add",
     "edx, dword ptr [0x1503573e]"
    ],
    [
     912,
     "3e57",
     "push",
     "edi"
    ],
    [
     914,
     "031562570315",
     "add",
     "edx, dword ptr [0x15035762]"
    ],
    [
     920,
     "8d5703",
     "lea",
     "edx, [edi + 3]"
    ],
    [
     923,
     "15a0570315",
     "adc",
     "eax, 0x150357a0"
    ],
    [
     928,
     "55",
     "push",
     "ebp"
    ],
    [
     929,
     "8bec",
     "mov",
     "ebp, esp"
    ],
    [
     931,
     "ff7510",
     "push",
     "dword ptr [ebp + 0x10]"
    ],
    [
     934,
     "ff750c",
     "push",
     "dword ptr [ebp + 0xc]"
    ],
    [
     937,
     "6800001000",
     "push",
     "0x100000"
    ],
    [
     942,
     "ff7508",
     "push",
     "dword ptr [ebp + 8]"
    ],
    [
     945,
     "e84afcffff",
     "call",
     "0x15035480"
    ],
    [
     950,
     "83c410",
     "add",
     "esp, 0x10"
    ],
    [
     953,
     "5d",
     "pop",
     "ebp"
    ],
    [
     954,
     "c3",
     "ret",
     ""
    ]
   ]
  },
  "0x15035820": {
   "pin": {
    "end": "0x1503583b",
    "form": "ret_cc",
    "head16": "558becff7510ff750c6800001000ff75",
    "head8": "558becff7510ff75",
    "insns_n": 10,
    "next_head8": "ff0524770515c3cc",
    "post_cc": 5,
    "pre_cc": 0,
    "prev_tail3": "570315",
    "sha256": "41028b4bbda07f8e4a23c514c026d742be8db7e3d81a549f93156941b1c873a7",
    "size": 27,
    "start": "0x15035820"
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
     "ff7510",
     "push",
     "dword ptr [ebp + 0x10]"
    ],
    [
     6,
     "ff750c",
     "push",
     "dword ptr [ebp + 0xc]"
    ],
    [
     9,
     "6800001000",
     "push",
     "0x100000"
    ],
    [
     14,
     "ff7508",
     "push",
     "dword ptr [ebp + 8]"
    ],
    [
     17,
     "e84afcffff",
     "call",
     "0x15035480"
    ],
    [
     22,
     "83c410",
     "add",
     "esp, 0x10"
    ],
    [
     25,
     "5d",
     "pop",
     "ebp"
    ],
    [
     26,
     "c3",
     "ret",
     ""
    ]
   ]
  }
 },
 "CALLS": {
  "0x15035480": [
   {
    "off": 8,
    "target": "0x1503ef00"
   },
   {
    "off": 80,
    "tag": "targ19:0x1503ebd4",
    "target": "0x1503ebd4"
   },
   {
    "off": 119,
    "tag": "targ19:0x1503ebd4",
    "target": "0x1503ebd4"
   },
   {
    "off": 148,
    "tag": "targ19:0x1503ebd4",
    "target": "0x1503ebd4"
   },
   {
    "off": 229,
    "target": "0x15035290"
   },
   {
    "off": 533,
    "tag": "targ19:0x1503f200",
    "target": "0x1503f200"
   },
   {
    "off": 567,
    "target": "0x15035410"
   },
   {
    "off": 603,
    "target": "ind:dword ptr [0x150412bc]"
   },
   {
    "off": 645,
    "target": "ind:dword ptr [0x15041290]"
   },
   {
    "off": 727,
    "target": "ind:dword ptr [0x15041260]"
   },
   {
    "off": 770,
    "target": "ind:dword ptr [0x15041260]"
   },
   {
    "off": 818,
    "target": "ind:dword ptr [0x15041260]"
   },
   {
    "off": 875,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   },
   {
    "off": 884,
    "target": "0x1503ee0c"
   },
   {
    "off": 945,
    "tag": "self",
    "target": "0x15035480"
   }
  ],
  "0x15035820": [
   {
    "off": 17,
    "tag": "targ5:0x15035480",
    "target": "0x15035480"
   }
  ]
 },
 "CALLSTAT": {
  "newt6": {
   "0x15035290": [
    "0x15035480+229"
   ],
   "0x15035410": [
    "0x15035480+567"
   ],
   "0x1503ee0c": [
    "0x15035480+884"
   ],
   "0x1503ef00": [
    "0x15035480+8"
   ]
  },
  "t19t": [
   [
    "0x15035480",
    80,
    "0x1503ebd4"
   ],
   [
    "0x15035480",
    119,
    "0x1503ebd4"
   ],
   [
    "0x15035480",
    148,
    "0x1503ebd4"
   ],
   [
    "0x15035480",
    533,
    "0x1503f200"
   ],
   [
    "0x15035480",
    875,
    "0x1503eee8"
   ]
  ],
  "t29t": [],
  "t2h": [],
  "t2s": [],
  "t3t": [],
  "t4t": [],
  "t5t": [
   [
    "0x15035820",
    17,
    "0x15035480"
   ]
  ]
 },
 "CEN": {
  "0x15035480": {
   "dw": [],
   "e8": [
    "0x15035831",
    "0x1503a416"
   ],
   "e9": []
  },
  "0x15035820": {
   "dw": [],
   "e8": [
    "0x1503a441"
   ],
   "e9": []
  }
 },
 "CONTAIN": {},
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
 "IAT": {
  "dlls": [
   "MSVCR120.dll",
   "VERSION.dll",
   "KERNEL32.dll",
   "USER32.dll",
   "GDI32.dll",
   "COMDLG32.dll",
   "ADVAPI32.dll"
  ],
  "slots": {
   "0x15041260": "MSVCR120.dll!_snprintf",
   "0x15041290": "MSVCR120.dll!memmove",
   "0x150412bc": "MSVCR120.dll!strstr"
  }
 },
 "MNEM": {
  "0x15035480": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -71
    ],
    [
     "push",
     -42
    ],
    [
     "lea",
     -25
    ],
    [
     "add",
     -23
    ],
    [
     "call",
     -15
    ],
    [
     "jmp",
     -12
    ],
    [
     "cmp",
     -10
    ],
    [
     "inc",
     -9
    ],
    [
     "sub",
     -7
    ],
    [
     "test",
     -6
    ],
    [
     "movsd",
     -5
    ],
    [
     "pop",
     -5
    ],
    [
     "xor",
     -5
    ],
    [
     "jne",
     -4
    ],
    [
     "je",
     -3
    ],
    [
     "dec",
     -2
    ],
    [
     "ja",
     -2
    ],
    [
     "jae",
     -2
    ],
    [
     "jle",
     -2
    ],
    [
     "ret",
     -2
    ],
    [
     "adc",
     -1
    ],
    [
     "jb",
     -1
    ],
    [
     "jge",
     -1
    ],
    [
     "jl",
     -1
    ],
    [
     "nop",
     -1
    ],
    [
     "xorps",
     -1
    ]
   ]
  },
  "0x15035820": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -5
    ],
    [
     "add",
     -1
    ],
    [
     "call",
     -1
    ],
    [
     "mov",
     -1
    ],
    [
     "pop",
     -1
    ],
    [
     "ret",
     -1
    ]
   ]
  }
 },
 "NEWT5_R307": {
  "0x15035480": [
   "0x1503a3f0+38"
  ],
  "0x15035820": [
   "0x1503a3f0+81"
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
 "ORDER4": [
  "0x1503a3f0",
  "0x1503fb4c"
 ],
 "ORDER5": [
  "0x15035480",
  "0x15035820"
 ],
 "ORDID": {
  "0x15035480": [],
  "0x15035820": []
 },
 "SELFREC": [
  [
   "0x15035480",
   945
  ]
 ],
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

    A("[S1] R307 NEWT5 join＋双向 census 交叉核（misses=0）")
    ok = check(sorted(PIN["NEWT5_R307"].keys()) == sorted(PIN["ORDER5"]) and len(PIN["ORDER5"]) == 2,
               "R307 NEWT5 keys != ORDER5 2")
    miss = 0
    for key in PIN["ORDER5"]:
        head = int(key, 16)
        e8, _, _ = census(head)
        e8set = set("0x%x" % (image_base + s) for s in e8)
        for site in PIN["NEWT5_R307"][key]:
            caller, off = site.rsplit("+", 1)
            sv = "0x%x" % (int(caller, 16) + int(off))
            if sv not in e8set:
                miss += 1
    check(miss == 0, "NEWT5 census cross misses %d" % miss)
    A("  R307 NEWT5 %d 枚键集==本刀 ORDER5 2＝%s；双向交叉核＝R307 登记站 %d 站全落 census E8＝misses %d" % (
        len(PIN["NEWT5_R307"]), "恒等" if ok else "MISMATCH",
        sum(len(v) for v in PIN["NEWT5_R307"].values()), miss))

    A("[S2] 2 靶 extent live==PIN 首钉")
    for key in PIN["ORDER5"]:
        P = PIN["BODIES"][key]["pin"]
        head = int(key, 16)
        p, _ = pin(head - image_base)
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
        ct = PIN["CONTAIN"].get(key)
        A("  0x%s  %dB  %d insns  form=%s  pre=%d%s%s  head8=%s" % (
            key[2:], p["size"], p["insns_n"], p["form"], p["pre_cc"],
            ("  Storm!#%s" % "/".join(str(x) for x in PIN["ORDID"][key])) if PIN["ORDID"][key] else "",
            ("  ⊂:%s" % ct[2:] if ct else ""), p["head8"]))

    A("[S3] 2 靶全 SEQ 逐句清单（逐件 live==PIN 四字段全行恒等）")
    tot = 0
    for key in PIN["ORDER5"]:
        head = int(key, 16)
        insns, _, _ = body_walk(head - image_base)
        ps = PIN["BODIES"][key]["seq"]
        ok = check(len(insns) == len(ps), "SEQ %s count" % key)
        for (o, h, m, op), (po, ph, pm, pop_) in zip(insns, ps):
            if not check(o == po and h == ph and m == pm and op == pop_, "SEQ %s off %d" % (key, o)):
                break
        tot += len(insns)
        A("  0x%s  %d 条全行恒等" % (key[2:], len(insns)))
    check(tot == sum(PIN["BODIES"][k]["pin"]["insns_n"] for k in PIN["ORDER5"]),
          "S3 total %d" % tot)
    A("  合计 %d 条＝2 靶 insns_n 和恒等" % tot)

    A("[S4] census 三通道（逐件 live==PIN）")
    for key in PIN["ORDER5"]:
        head = int(key, 16)
        e8, e9, dw = census(head)
        P = PIN["CEN"][key]
        check(["0x%x" % (image_base + s) for s in e8] == P["e8"], "CEN %s E8" % key)
        check(["0x%x" % (image_base + s) for s in e9] == P["e9"], "CEN %s E9" % key)
        check(dw == P["dw"], "CEN %s dw" % key)
        od = PIN["ORDID"][key]
        A("  0x%s  E8=%d  E9=%d  dw=%d%s  E8={%s}" % (key[2:], len(e8), len(e9), len(dw),
          ("  Storm!#%s" % "/".join(str(x) for x in od)) if od else "",
          "/".join("0x%x" % (image_base + s) for s in e8)))

    A("[S5] Storm 导出表 ord 零映射（live 重解析==PIN＝无名内部体）")
    base, nfuncs, nnames, ord2va = export_table()
    BE = PIN["EXPORT_INFO"]
    check(base == BE["base"], "export base")
    check(nfuncs == BE["nfuncs"], "export nfuncs")
    check(nnames == BE["nnames"], "export nnames")
    A("  导出表 Base=%d  NumFuncs=%d  Named=%d（live==PIN 机械重解析）" % (base, nfuncs, nnames))
    for key in PIN["ORDER5"]:
        rva = int(key, 16) - image_base
        ords = sorted(o for o, r in ord2va.items() if r == rva)
        check(ords == sorted(PIN["ORDID"][key]) == [], "ORDID %s" % key)
    A("  本刀 2 靶（35480/35820）导出表零映射＝无名内部体")

    A("[S6] 出站 call 表（逐件 live==PIN·targ19/targ5/ind IAT 解名/self/newt6 归属）")
    nc = 0
    t5t, t4t, t3t, t29t, t19t, t2h, t2s, newt6, selfr = [], [], [], [], [], [], [], {}, []
    T5 = set(PIN["ORDER5"])
    T4 = set(PIN["ORDER4"])
    T3 = set(PIN["ORDER3"])
    T29 = set(PIN["ORDER29"])
    for key in PIN["ORDER5"]:
        head = int(key, 16)
        insns, _, _ = body_walk(head - image_base)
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
                elif op in T5:
                    tag = "targ5:" + op
                    t5t.append([key, o, op])
                elif op in T4:
                    tag = "targ4:" + op
                    t4t.append([key, o, op])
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
                    newt6.setdefault(op, []).append("%s+%d" % (key, o))
            else:
                pass
            ent = {"off": o, "target": tgt}
            if tag is not None:
                ent["tag"] = tag
            cs.append(ent)
            nm = ""
            if op.startswith("ind:dword ptr ["):
                slot = op[len("ind:dword ptr ["):-1]
                nm = ("＝%s" % PIN["IAT"]["slots"][slot]) if slot in PIN["IAT"]["slots"] else ""
            A("  0x%s +%d -> %s%s%s" % (key[2:], o, tgt, ("(%s)" % tag) if tag else "", nm))
            if tag == "self":
                selfr.append([key, o])
        check(cs == PIN["CALLS"][key], "CALLS %s" % key)
        nc += len(cs)
    ST = PIN["CALLSTAT"]
    check(t5t == ST["t5t"] and t4t == ST["t4t"] and t3t == ST["t3t"], "CALLSTAT dirs")
    check(t29t == ST["t29t"] and t19t == ST["t19t"] and t2h == ST["t2h"] and t2s == ST["t2s"],
          "CALLSTAT rest")
    check(newt6 == ST["newt6"], "CALLSTAT newt6")
    check(selfr == PIN["SELFREC"], "SELFREC")
    for slot in ("0x15041260", "0x15041290", "0x150412bc"):
        check(slot in PIN["IAT"]["slots"], "IAT slot %s" % slot)
    check(PIN["IAT"]["slots"]["0x15041260"] == "MSVCR120.dll!_snprintf"
          and PIN["IAT"]["slots"]["0x15041290"] == "MSVCR120.dll!memmove"
          and PIN["IAT"]["slots"]["0x150412bc"] == "MSVCR120.dll!strstr", "IAT names")
    A("  call 站合计 %d＝targ19 5（0x1503ebd4×3＋0x1503f200＋0x1503eee8）＋targ5 1（35820→35480）"
      "＋ind IAT 4 {0x150412bc＝MSVCR120!strstr/0x15041290＝memmove/0x15041260＝_snprintf×3}＝导入表解名逐位合"
      "＋self 自递归 1（35480 +945）＋六阶新靶 4 {0x1503ef00/0x15035290/0x15035410/0x1503ee0c 登记}" % nc)

    A("[S7] 余力②＝a3f0 第二 caller 站 0x1503b8dc 宿主归容（三通道机读）")
    B = PIN["B8DC_HOST"]
    H = B["pin"]
    h0 = int(H["start"], 16)
    Hp, hins = pin(h0 - image_base)
    for f in ("start", "end", "size", "insns_n", "form", "sha256", "pre_cc", "post_cc", "head8"):
        check(Hp[f] == H[f], "b8dc host %s" % f)
    check(h0 <= int(B["site"], 16) < int(H["end"], 16), "membership")
    site_off = int(B["site"], 16) - h0
    sm = [s for s in hins if s[0] == site_off]
    check(bool(sm) and sm[0][2] == "call", "stream")
    check(sm and sm[0][3] == "0x1503a3f0", "edge target")
    A("  站 0x1503b8dc → 宿主 0x1503b8b0（[0x1503b8b0,0x%s) %dB/%d %s·off 0x%x·head8 %s）"
      "＝membership/stream/edge 三通道全 True·edge→0x1503a3f0＝a3f0 既档承逐位合" % (
          H["end"], H["size"], H["insns_n"], H["form"], B["site_off"], H["head8"]))
    A("  宿主形＝neg/sbb 双哨兵差值门（miss 臂 push 0x57→call 0x1501d770 raise 既档承＋xor eax,eax 返 0／"
      "过门臂 push [ebp+0x14]/[ebp+8]/edx→call 0x1503a3f0 三栈参直传形＝e0323 内业链承）＝域词不猜机读形登记")
    check(len(B["attempts"]) == 1 and B["attempts"][0]["covers_site"] is True, "backscan attempts")
    A("  回扫配方＝最近 cc 墙后首字节（无缝体内逐字节回退至首 cc 位）＝attempt 恰 1 命中")

    A("[S8] 门站谱＋mnem 直方（逐件 live==PIN·GATE_KEYS 四键）＋克隆族负证")
    ng = 0
    for key in PIN["ORDER5"]:
        head = int(key, 16)
        insns, _, _ = body_walk(head - image_base)
        mn, gs = mnem_of(insns)
        check(gs == PIN["MNEM"][key]["gsites"], "GSITES %s" % key)
        check(mn == PIN["MNEM"][key]["mnem"], "MNEM %s" % key)
        ng += len(gs)
        for s in gs:
            A("  0x%s +%d %s %s  gate=%s" % (key[2:], s[0], s[1], s[2], s[3]))
    shas = [PIN["BODIES"][k]["pin"]["sha256"] for k in PIN["ORDER5"]]
    check(len(set(shas)) == 2, "clone family")
    A("  门站合计 %d（GATE_KEYS 四键 SMem 核体引门域外）＋2 靶 sha 两两互异＝克隆族恰 0（负证）" % ng)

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
