# -*- coding: utf-8 -*-
# R311 探针（RENDER-STORMTARG7-EV·probe_render_stormtarg7_ev.py）：R308 节沿留移交①兑现＋余力②
# ＝七阶新靶 1 枚 own-body 逐句展开＝extent 首钉（ef79 131B/47 ret_cc pre0＝head8 85c0750f
#   非标序言形〔85c0 test eax,eax 起头·内点续流形·R265 PRO_BACK 非标序言族同谱新形〕）＝
#   内点入身体形（ef79 ⊂ ef00＝R310 targ6 体·恰至体尾）＝全 SEQ 47 条＋census（E8=1 唯一站
#   0x1503ef66∈ef00 体＝ef00 自含调用图谱形）＋出站 call 表 6 站（targ3 3＝effd×2＋efec·
#   targ29 2＝fae0/fb25·栈槽 ind 1＝[ebp+0x14] 回调槽直呼无 IAT）＋ord 零映射＝无名内部体＋
#   NEWT7 双向 census 交叉核 misses=0＝余力②＝ee0c/ef00 跨域 caller 站宿主归容谱＝16 站逐站
#   三通道机读（ee0c 6 站 6 宿主＋ef00 10 站 9 宿主＝0x15035480 既钉承＋off 0x8 同构形族 5 宿主
#   {8ed0/148f0/14980/15f40/16030}＋E9 双站同宿主 0x1503f260 79B/30）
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-stormtarg7-ev.txt")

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
  "0x1503ef79": {
   "pin": {
    "end": "0x1503effc",
    "form": "ret_cc",
    "head16": "85c0750fff751856ff750cff7508e871",
    "head8": "85c0750fff751856",
    "insns_n": 47,
    "next_head8": "6a1468505d0415e8",
    "post_cc": 1,
    "pre_cc": 0,
    "prev_tail3": "8b45e0",
    "sha256": "3fd7d9c96247cb139c76daef57241eaa1492b77ee1691e7dbcfc11898f008582",
    "size": 131,
    "start": "0x1503ef79"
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
     "750f",
     "jne",
     "0x1503ef8c"
    ],
    [
     4,
     "ff7518",
     "push",
     "dword ptr [ebp + 0x18]"
    ],
    [
     7,
     "56",
     "push",
     "esi"
    ],
    [
     8,
     "ff750c",
     "push",
     "dword ptr [ebp + 0xc]"
    ],
    [
     11,
     "ff7508",
     "push",
     "dword ptr [ebp + 8]"
    ],
    [
     14,
     "e871000000",
     "call",
     "0x1503effd"
    ],
    [
     19,
     "c3",
     "ret",
     ""
    ],
    [
     20,
     "6a0c",
     "push",
     "0xc"
    ],
    [
     22,
     "68305d0415",
     "push",
     "0x15045d30"
    ],
    [
     27,
     "e8470b0000",
     "call",
     "0x1503fae0"
    ],
    [
     32,
     "8365e400",
     "and",
     "dword ptr [ebp - 0x1c], 0"
    ],
    [
     36,
     "8b5d0c",
     "mov",
     "ebx, dword ptr [ebp + 0xc]"
    ],
    [
     39,
     "8bc3",
     "mov",
     "eax, ebx"
    ],
    [
     41,
     "8b7d10",
     "mov",
     "edi, dword ptr [ebp + 0x10]"
    ],
    [
     44,
     "0fafc7",
     "imul",
     "eax, edi"
    ],
    [
     47,
     "8b7508",
     "mov",
     "esi, dword ptr [ebp + 8]"
    ],
    [
     50,
     "03f0",
     "add",
     "esi, eax"
    ],
    [
     52,
     "897508",
     "mov",
     "dword ptr [ebp + 8], esi"
    ],
    [
     55,
     "8365fc00",
     "and",
     "dword ptr [ebp - 4], 0"
    ],
    [
     59,
     "4f",
     "dec",
     "edi"
    ],
    [
     60,
     "897d10",
     "mov",
     "dword ptr [ebp + 0x10], edi"
    ],
    [
     63,
     "780c",
     "js",
     "0x1503efc6"
    ],
    [
     65,
     "2bf3",
     "sub",
     "esi, ebx"
    ],
    [
     67,
     "897508",
     "mov",
     "dword ptr [ebp + 8], esi"
    ],
    [
     70,
     "8bce",
     "mov",
     "ecx, esi"
    ],
    [
     72,
     "ff5514",
     "call",
     "dword ptr [ebp + 0x14]"
    ],
    [
     75,
     "ebee",
     "jmp",
     "0x1503efb4"
    ],
    [
     77,
     "33c0",
     "xor",
     "eax, eax"
    ],
    [
     79,
     "40",
     "inc",
     "eax"
    ],
    [
     80,
     "8945e4",
     "mov",
     "dword ptr [ebp - 0x1c], eax"
    ],
    [
     83,
     "c745fcfeffffff",
     "mov",
     "dword ptr [ebp - 4], 0xfffffffe"
    ],
    [
     90,
     "e814000000",
     "call",
     "0x1503efec"
    ],
    [
     95,
     "e8480b0000",
     "call",
     "0x1503fb25"
    ],
    [
     100,
     "c21000",
     "ret",
     "0x10"
    ],
    [
     103,
     "8b7d10",
     "mov",
     "edi, dword ptr [ebp + 0x10]"
    ],
    [
     106,
     "8b5d0c",
     "mov",
     "ebx, dword ptr [ebp + 0xc]"
    ],
    [
     109,
     "8b7508",
     "mov",
     "esi, dword ptr [ebp + 8]"
    ],
    [
     112,
     "8b45e4",
     "mov",
     "eax, dword ptr [ebp - 0x1c]"
    ],
    [
     115,
     "85c0",
     "test",
     "eax, eax"
    ],
    [
     117,
     "750b",
     "jne",
     "0x1503effb"
    ],
    [
     119,
     "ff7514",
     "push",
     "dword ptr [ebp + 0x14]"
    ],
    [
     122,
     "57",
     "push",
     "edi"
    ],
    [
     123,
     "53",
     "push",
     "ebx"
    ],
    [
     124,
     "56",
     "push",
     "esi"
    ],
    [
     125,
     "e802000000",
     "call",
     "0x1503effd"
    ],
    [
     130,
     "c3",
     "ret",
     ""
    ]
   ]
  }
 },
 "CALLS": {
  "0x1503ef79": [
   {
    "off": 14,
    "tag": "targ3:0x1503effd",
    "target": "0x1503effd"
   },
   {
    "off": 27,
    "tag": "targ29:0x1503fae0",
    "target": "0x1503fae0"
   },
   {
    "off": 72,
    "target": "ind:dword ptr [ebp + 0x14]"
   },
   {
    "off": 90,
    "tag": "targ3:0x1503efec",
    "target": "0x1503efec"
   },
   {
    "off": 95,
    "tag": "targ29:0x1503fb25",
    "target": "0x1503fb25"
   },
   {
    "off": 125,
    "tag": "targ3:0x1503effd",
    "target": "0x1503effd"
   }
  ]
 },
 "CALLSTAT": {
  "newt6": {},
  "t19t": [],
  "t29t": [
   [
    "0x1503ef79",
    27,
    "0x1503fae0"
   ],
   [
    "0x1503ef79",
    95,
    "0x1503fb25"
   ]
  ],
  "t2h": [],
  "t2s": [],
  "t3t": [
   [
    "0x1503ef79",
    14,
    "0x1503effd"
   ],
   [
    "0x1503ef79",
    90,
    "0x1503efec"
   ],
   [
    "0x1503ef79",
    125,
    "0x1503effd"
   ]
  ],
  "t4t": [],
  "t5t": [],
  "t6t": [],
  "t7t": []
 },
 "CEN": {
  "0x1503ef79": {
   "dw": [],
   "e8": [
    "0x1503ef66"
   ],
   "e9": []
  }
 },
 "CEN_PREV": {
  "0x1503ee0c": {
   "dw": [],
   "e8": [
    "0x150096e8",
    "0x1500edb1",
    "0x15011be4",
    "0x15023f5e",
    "0x1502a184",
    "0x150357f4"
   ],
   "e9": []
  },
  "0x1503ef00": {
   "dw": [],
   "e8": [
    "0x15008ed8",
    "0x150148f8",
    "0x15014988",
    "0x15015f48",
    "0x15016038",
    "0x1501c798",
    "0x15025ef8",
    "0x15035488"
   ],
   "e9": [
    "0x1503f271",
    "0x1503f287"
   ]
  }
 },
 "CONTAIN": {
  "0x1503ef79": "0x1503ef00"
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
  "slots": {}
 },
 "MNEM": {
  "0x1503ef79": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -14
    ],
    [
     "push",
     -10
    ],
    [
     "call",
     -6
    ],
    [
     "ret",
     -3
    ],
    [
     "and",
     -2
    ],
    [
     "jne",
     -2
    ],
    [
     "test",
     -2
    ],
    [
     "add",
     -1
    ],
    [
     "dec",
     -1
    ],
    [
     "imul",
     -1
    ],
    [
     "inc",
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
    ],
    [
     "xor",
     -1
    ]
   ]
  }
 },
 "NEWT7_R310": {
  "0x1503ef79": [
   "0x1503ef00+102"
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
 "ORDER6": [
  "0x15035290",
  "0x15035410",
  "0x1503ee0c",
  "0x1503ef00"
 ],
 "ORDER7": [
  "0x1503ef79"
 ],
 "ORDID": {
  "0x1503ef79": []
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
 },
 "STATION_HOSTS": {
  "0x1503ee0c": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503ee0c",
    "membership": True,
    "pin": {
     "end": "0x150096ed",
     "form": "cc_wall",
     "head16": "558bec83ec54a10097041533c58945fc",
     "head8": "558bec83ec54a100",
     "insns_n": 42,
     "next_head8": "558bec53565768c8",
     "post_cc": 3,
     "pre_cc": 13,
     "prev_tail3": "cccccc",
     "sha256": "077ca95fd883de0c7ea887ffef0f62bded85a1dbbd8fd826cc565177af9cc88f",
     "size": 109,
     "start": "0x15009680"
    },
    "site": "0x150096e8",
    "site_off": 104,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503ee0c",
    "membership": True,
    "pin": {
     "end": "0x1500edb6",
     "form": "cc_wall",
     "head16": "b9e0ba0415e8d6fdffffb801000000c3",
     "head8": "b9e0ba0415e8d6fd",
     "insns_n": 234,
     "next_head8": "558bec83ec5ca100",
     "post_cc": 10,
     "pre_cc": 1,
     "prev_tail3": "00c3cc",
     "sha256": "c47f7d7f090ce6a9a03ca9d2041dd93b412e386e2f273477bd0b5a6ca0c96221",
     "size": 662,
     "start": "0x1500eb20"
    },
    "site": "0x1500edb1",
    "site_off": 657,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503ee0c",
    "membership": True,
    "pin": {
     "end": "0x15011be9",
     "form": "cc_wall",
     "head16": "558bec81ec14010000a10097041533c5",
     "head8": "558bec81ec140100",
     "insns_n": 137,
     "next_head8": "558bec81ec200100",
     "post_cc": 7,
     "pre_cc": 1,
     "prev_tail3": "0c00cc",
     "sha256": "5ed53a1e78c0ff58655ac29c4963741f11e37d45a6c46c725517c73f5b7d95ad",
     "size": 457,
     "start": "0x15011a20"
    },
    "site": "0x15011be4",
    "site_off": 452,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503ee0c",
    "membership": True,
    "pin": {
     "end": "0x15023f63",
     "form": "cc_wall",
     "head16": "558bec81ec44010000a10097041533c5",
     "head8": "558bec81ec440100",
     "insns_n": 198,
     "next_head8": "558bec81ec080100",
     "post_cc": 13,
     "pre_cc": 5,
     "prev_tail3": "cccccc",
     "sha256": "8bd5acd33f56a0fe66c436c5802aba59f8b4500a1d6a4d5ff79dff97c7807ca3",
     "size": 707,
     "start": "0x15023ca0"
    },
    "site": "0x15023f5e",
    "site_off": 702,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503ee0c",
    "membership": True,
    "pin": {
     "end": "0x1502a189",
     "form": "cc_wall",
     "head16": "558bec68fc510515ff15201104156804",
     "head8": "558bec68fc510515",
     "insns_n": 21,
     "next_head8": "558bec518b4d088d",
     "post_cc": 7,
     "pre_cc": 8,
     "prev_tail3": "cccccc",
     "sha256": "a18864d5ed2e6ad9032074b12ad7b1b1084aa99fc6502b682581be5146d7c50c",
     "size": 89,
     "start": "0x1502a130"
    },
    "site": "0x1502a184",
    "site_off": 84,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503ee0c",
    "membership": True,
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
    "site": "0x150357f4",
    "site_off": 884,
    "stream": True
   }
  ],
  "0x1503ef00": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503ef00",
    "membership": True,
    "pin": {
     "end": "0x150091dc",
     "form": "ret0x14_cc",
     "head16": "558becb818050100e823600300a10097",
     "head8": "558becb818050100",
     "insns_n": 203,
     "next_head8": "558bec83ec54a100",
     "post_cc": 4,
     "pre_cc": 11,
     "prev_tail3": "cccccc",
     "sha256": "ce919d3ac4bf16121e0df91d1e705724ba9ee73a5fab0c1a2af70c42c298b699",
     "size": 780,
     "start": "0x15008ed0"
    },
    "site": "0x15008ed8",
    "site_off": 8,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503ef00",
    "membership": True,
    "pin": {
     "end": "0x1501497d",
     "form": "ret0x10_cc",
     "head16": "558becb88c340000e803a60200a10097",
     "head8": "558becb88c340000",
     "insns_n": 39,
     "next_head8": "558becb8843a0000",
     "post_cc": 3,
     "pre_cc": 4,
     "prev_tail3": "cccccc",
     "sha256": "0d4230256857349d335aa7cb06b24fa8261e58a8e359d1e48e8fdc2d3b4b29f0",
     "size": 141,
     "start": "0x150148f0"
    },
    "site": "0x150148f8",
    "site_off": 8,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503ef00",
    "membership": True,
    "pin": {
     "end": "0x15014a13",
     "form": "ret0xc_cc",
     "head16": "558becb8843a0000e873a50200a10097",
     "head8": "558becb8843a0000",
     "insns_n": 44,
     "next_head8": "566840e4011568b0",
     "post_cc": 13,
     "pre_cc": 3,
     "prev_tail3": "cccccc",
     "sha256": "5f2ee94670b364758d0fbacb90cab1a9b3625cfe466af45ad442ee898afa5f4e",
     "size": 147,
     "start": "0x15014980"
    },
    "site": "0x15014988",
    "site_off": 8,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503ef00",
    "membership": True,
    "pin": {
     "end": "0x1501602d",
     "form": "ret0xc_cc",
     "head16": "558becb828940400e8b38f0200a10097",
     "head8": "558becb828940400",
     "insns_n": 63,
     "next_head8": "558becb8e0b70000",
     "post_cc": 3,
     "pre_cc": 7,
     "prev_tail3": "cccccc",
     "sha256": "f164602b572c3aa2244dfed6af98a7e9b763a1e3e8a3ab04ba1fd33a97580851",
     "size": 237,
     "start": "0x15015f40"
    },
    "site": "0x15015f48",
    "site_off": 8,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503ef00",
    "membership": True,
    "pin": {
     "end": "0x1501611a",
     "form": "ret8_cc",
     "head16": "558becb8e0b70000e8c38e0200a10097",
     "head8": "558becb8e0b70000",
     "insns_n": 62,
     "next_head8": "558bec8b450c83ec",
     "post_cc": 6,
     "pre_cc": 3,
     "prev_tail3": "cccccc",
     "sha256": "e429dcf2cbe2508b21589e3894cb042399eb8dcb2d336920e8dca45d2df96058",
     "size": 234,
     "start": "0x15016030"
    },
    "site": "0x15016038",
    "site_off": 8,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503ef00",
    "membership": True,
    "pin": {
     "end": "0x1501d15f",
     "form": "ret_cc",
     "head16": "558becb8e81d0000e863270200a10097",
     "head8": "558becb8e81d0000",
     "insns_n": 670,
     "next_head8": "558bec81ec4c0100",
     "post_cc": 1,
     "pre_cc": 1,
     "prev_tail3": "0415cc",
     "sha256": "b8bd7140d9aac8d9e492c07e577189a39a52bf43881cc27c0522b7d5faa111bd",
     "size": 2511,
     "start": "0x1501c790"
    },
    "site": "0x1501c798",
    "site_off": 8,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503ef00",
    "membership": True,
    "pin": {
     "end": "0x150260d3",
     "form": "ret_cc",
     "head16": "558becb80c100000e803900100a10097",
     "head8": "558becb80c100000",
     "insns_n": 169,
     "next_head8": "56578bf98b470885",
     "post_cc": 13,
     "pre_cc": 11,
     "prev_tail3": "cccccc",
     "sha256": "1007909c126a18df2b5d68d295a9d22147c94f8d17826d2ff109506eafa28f8a",
     "size": 483,
     "start": "0x15025ef0"
    },
    "site": "0x15025ef8",
    "site_off": 8,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503ef00",
    "membership": True,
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
    "site": "0x15035488",
    "site_off": 8,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": False,
    "edge_target": None,
    "membership": True,
    "pin": {
     "end": "0x1503f2af",
     "form": "ret_cc",
     "head16": "518d4c24082bc883e10f03c11bc90bc1",
     "head8": "518d4c24082bc883",
     "insns_n": 30,
     "next_head8": "566880000000ff15",
     "post_cc": 1,
     "pre_cc": 10,
     "prev_tail3": "cccccc",
     "sha256": "2222fb803c0bf3ada03135d3927dd4488554116c69ae3f27af0ee93ae6feb012",
     "size": 79,
     "start": "0x1503f260"
    },
    "site": "0x1503f271",
    "site_off": 17,
    "stream": True,
    "via": "E9"
   },
   {
    "attempts": 1,
    "edge": False,
    "edge_target": None,
    "membership": True,
    "pin": {
     "end": "0x1503f2af",
     "form": "ret_cc",
     "head16": "518d4c24082bc883e10f03c11bc90bc1",
     "head8": "518d4c24082bc883",
     "insns_n": 30,
     "next_head8": "566880000000ff15",
     "post_cc": 1,
     "pre_cc": 10,
     "prev_tail3": "cccccc",
     "sha256": "2222fb803c0bf3ada03135d3927dd4488554116c69ae3f27af0ee93ae6feb012",
     "size": 79,
     "start": "0x1503f260"
    },
    "site": "0x1503f287",
    "site_off": 39,
    "stream": True,
    "via": "E9"
   }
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

    A("[S1] R310 NEWT7 join＋双向 census 交叉核（misses=0）")
    ok = check(set(PIN["NEWT7_R310"].keys()) == set(PIN["ORDER7"]) and len(PIN["ORDER7"]) == 1,
               "R310 NEWT7 keys != ORDER7 1")
    miss = 0
    for key in PIN["ORDER7"]:
        head = int(key, 16)
        e8, _, _ = census(head)
        e8set = set("0x%x" % (image_base + s) for s in e8)
        for site in PIN["NEWT7_R310"][key]:
            caller, off = site.rsplit("+", 1)
            sv = "0x%x" % (int(caller, 16) + int(off))
            if sv not in e8set:
                miss += 1
    check(miss == 0, "NEWT7 census cross misses %d" % miss)
    A("  R310 NEWT7 %d 枚键集==本刀 ORDER7 1＝%s；双向交叉核＝R310 登记站 %d 站全落 census E8＝misses %d"
      "（站 0x1503ef66∈0x1503ef00 体＝ef00 自含调用图谱形）" % (
          len(PIN["NEWT7_R310"]), "恒等" if ok else "MISMATCH",
          sum(len(v) for v in PIN["NEWT7_R310"].values()), miss))

    A("[S2] ef79 extent live==PIN 首钉（内点入身体形 CONTAIN 机读·非标序言形登记）")
    key = PIN["ORDER7"][0]
    P = PIN["BODIES"][key]["pin"]
    head = int(key, 16)
    p, _ = pin(head - image_base)
    ok = True
    ok &= check(p["start"] == P["start"], "start")
    ok &= check(p["end"] == P["end"], "end")
    ok &= check(p["size"] == P["size"], "size")
    ok &= check(p["insns_n"] == P["insns_n"], "insns")
    ok &= check(p["form"] == P["form"], "form")
    ok &= check(p["sha256"] == P["sha256"], "sha")
    ok &= check(p["pre_cc"] == P["pre_cc"], "pre_cc")
    ok &= check(p["post_cc"] == P["post_cc"], "post_cc")
    ok &= check(p["head8"] == P["head8"], "head8")
    ct = PIN["CONTAIN"].get(key)
    A("  0x%s  %dB  %d insns  form=%s  pre=%d%s  head8=%s＝非标序言形（85c0 test eax,eax 起头＝"
      "内点续流形·R265 PRO_BACK 非标序言族同谱新形）" % (
          key[2:], p["size"], p["insns_n"], p["form"], p["pre_cc"],
          ("  ⊂29:%s" % ct[2:] if ct else ""), p["head8"]))

    A("[S3] ef79 全 SEQ 逐句清单（live==PIN 四字段全行恒等）")
    insns, _, _ = body_walk(head - image_base)
    ps = PIN["BODIES"][key]["seq"]
    check(len(insns) == len(ps), "SEQ count")
    for (o, h, m, op), (po, ph, pm, pop_) in zip(insns, ps):
        check(o == po and h == ph and m == pm and op == pop_, "SEQ off %d" % o)
    A("  0x%s  %d 条全行恒等" % (key[2:], len(insns)))

    A("[S4] census 三通道（live==PIN）")
    e8, e9, dw = census(head)
    P = PIN["CEN"][key]
    check(["0x%x" % (image_base + s) for s in e8] == P["e8"], "CEN E8")
    check(["0x%x" % (image_base + s) for s in e9] == P["e9"], "CEN E9")
    check(dw == P["dw"], "CEN dw")
    A("  0x%s  E8=%d  E9=%d  dw=%d  E8={%s}＝唯一站∈ef00 体（自含调用图）" % (
        key[2:], len(e8), len(e9), len(dw), "/".join("0x%x" % (image_base + s) for s in e8)))

    A("[S5] Storm 导出表 ord 零映射（live 重解析==PIN＝无名内部体）")
    base, nfuncs, nnames, ord2va = export_table()
    BE = PIN["EXPORT_INFO"]
    check(base == BE["base"], "export base")
    check(nfuncs == BE["nfuncs"], "export nfuncs")
    check(nnames == BE["nnames"], "export nnames")
    A("  导出表 Base=%d  NumFuncs=%d  Named=%d（live==PIN 机械重解析）" % (base, nfuncs, nnames))
    rva = head - image_base
    ords = sorted(o for o, r in ord2va.items() if r == rva)
    check(ords == sorted(PIN["ORDID"][key]) == [], "ORDID")
    A("  ef79 导出表零映射＝无名内部体（ef00 内点）")

    A("[S6] 出站 call 表 6 站（live==PIN·targ3/targ29/栈槽 ind 归属）")
    insns, _, _ = body_walk(head - image_base)
    cs = []
    t3t, t29t, ind_stack = [], [], []
    T3 = set(PIN["ORDER3"])
    T29 = set(PIN["ORDER29"])
    for o, h, m, op in insns:
        if m != "call":
            continue
        tgt = op if op.startswith("0x") else "ind:%s" % op
        tag = None
        if op.startswith("0x"):
            if op == key:
                tag = "self"
            elif op in T3:
                tag = "targ3:" + op
                t3t.append([key, o, op])
            elif op in T29:
                tag = "targ29:" + op
                t29t.append([key, o, op])
            elif op in set(PIN["ORDER5"]):
                tag = "targ5:" + op
            elif op in set(PIN["ORDER4"]):
                tag = "targ4:" + op
            elif op in set(PIN["ORDER6"]):
                tag = "targ6:" + op
            elif op in set(PIN["ORDER19"]):
                tag = "targ19:" + op
            elif op in set(PIN["HOSTS19"]):
                tag = "host:" + op
            else:
                tag = "newt"
        else:
            ind_stack.append([key, o, tgt])
        ent = {"off": o, "target": tgt}
        if tag is not None:
            ent["tag"] = tag
        cs.append(ent)
        A("  0x%s +%d -> %s%s" % (key[2:], o, tgt, ("(%s)" % tag) if tag else ""))
    check(cs == PIN["CALLS"][key], "CALLS")
    ST = PIN["CALLSTAT"]
    check(t3t == ST["t3t"] and t29t == ST["t29t"], "CALLSTAT")
    check(len(ind_stack) == 1, "ind count")
    A("  call 站合计 %d＝targ3 3（effd×2＋efec＝R305 targ3 谱·同 ef00 出站谱重叠承）＋targ29 2 "
      "（fae0/fb25＝R304 targ29 谱）＋栈槽 ind 1 {ind:[ebp+0x14]＝回调槽直呼·无 IAT 槽}" % len(cs))

    A("[S7] 余力②＝ee0c/ef00 跨域 caller 站宿主归容谱（16 站逐站三通道机读）")
    n_ok = 0
    for tgt in ("0x1503ee0c", "0x1503ef00"):
        lst = PIN["STATION_HOSTS"][tgt]
        # live census 站集==PIN 站集
        e8l, e9l, _ = census(int(tgt, 16))
        live = ["0x%x" % (image_base + s) for s in e8l] +                [("0x%x" % (image_base + s)) for s in e9l]
        pinsites = [h["site"] for h in lst]
        check(sorted(live) == sorted(pinsites), "%s station set" % tgt)
        A("  %s 站 %d 个（E8 %d＋E9 %d）：" % (tgt, len(lst),
          len(PIN["CEN_PREV"][tgt]["e8"]), len(PIN["CEN_PREV"][tgt]["e9"])))
        for h in lst:
            check(h.get("unresolved") is not True, "%s unresolved" % h["site"])
            hp = h["pin"]
            h0 = int(hp["start"], 16)
            hpv, hins = pin(h0 - image_base)
            for f in ("start", "end", "size", "insns_n", "form", "sha256", "pre_cc", "post_cc", "head8"):
                check(hpv[f] == hp[f], "host %s %s" % (h["site"], f))
            check(h0 <= int(h["site"], 16) < int(hp["end"], 16), "membership %s" % h["site"])
            soff = int(h["site"], 16) - h0
            sm = [s for s in hins if s[0] == soff]
            check(bool(sm), "stream %s" % h["site"])
            if h.get("via") == "E9":
                check(sm and sm[0][2] == "jmp", "edge E9 %s" % h["site"])
                nm = "（E9 jmp 站）"
            else:
                check(sm and sm[0][2] == "call" and sm[0][3] == tgt, "edge %s" % h["site"])
                nm = ""
            n_ok += 1
            A("    %s → 宿主 %s %dB/%d %s off 0x%x  mem/stream/edge=True/True/%s%s" % (
                h["site"], hp["start"], hp["size"], hp["insns_n"], hp["form"], soff,
                "True" if sm else "?", nm))
    check(n_ok == 16, "station total 16")
    A("  归容谱＝ee0c 6 站 6 宿主（含 0x15035480＝R308 targ5 既钉承）＋ef00 10 站 9 宿主"
      "（0x15035480 既钉承＋off 0x8 同构形族 5 宿主 {8ed0/148f0/14980/15f40/16030}＋E9 双站同宿主 "
      "0x1503f260 79B/30）＝跨域 caller 宿主 extent 全首钉登记＝域窗沿留承")

    A("[S8] 门站谱＋mnem 直方（live==PIN·GATE_KEYS 四键）")
    insns, _, _ = body_walk(head - image_base)
    mn, gs = mnem_of(insns)
    check(gs == PIN["MNEM"][key]["gsites"], "GSITES")
    check(mn == PIN["MNEM"][key]["mnem"], "MNEM")
    for s in gs:
        A("  0x%s +%d %s %s  gate=%s" % (key[2:], s[0], s[1], s[2], s[3]))
    A("  门站合计 %d（GATE_KEYS 四键 SMem 核体引门域外）" % len(gs))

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
