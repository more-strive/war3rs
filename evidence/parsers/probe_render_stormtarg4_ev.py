# -*- coding: utf-8 -*-
# R307 探针（RENDER-STORMTARG4-EV·probe_render_stormtarg4_ev.py）：R305 节沿留移交①兑现
# ＝四阶新靶 2 枚 own-body 逐句展开＝extent live==PIN 首钉（0x1503a3f0 118B/48 ret8_cc pre15·
#   0x1503fb4c 30B/5 cc_wall pre0＝5 槽 ff25 尾跳带）＋全 SEQ 53 条＋census 三通道＋出站 call 表
#   （a3f0→IAT _vsnprintf/vsprintf＋五阶新靶 2 {0x15035480/0x15035820}）＋ord 零映射＝无名内部体
#   ＋内点入身体形 1 枚（fb4c ⊂ fb3a＝R304 targ29 体）＋NEWT4 双向 census 交叉核 misses=0
#   ＋克隆族恰 0＝既档承档机读 join 三笔＝e0323（[0x15057720] 全局门双站＋IAT [0x15041298]＝
#   MSVCR120!_vsnprintf 回落＝本刀导入表解名逐位合）＋e0331（#578 引擎委托体承）＋e0134
#   （ae30 尾调站 0x1503ae5d 既档＝本刀 S1 cross 同站）＝IAT 解名谱（Storm.dll 导入表机械解析
#   ＝R286 先例同谱）：fb4c 五槽＝MSVCR120 CRT 支撑尾跳带 {_amsg_exit/__CppXcptFilter/
#   _except_handler4_common/??1type_info/?terminate@@YAXXZ}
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-stormtarg4-ev.txt")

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
  "0x1503a3f0": {
   "pin": {
    "end": "0x1503a466",
    "form": "ret8_cc",
    "head16": "558bec568bf2578bf985f67461ff750c",
    "head8": "558bec568bf2578b",
    "insns_n": 48,
    "next_head8": "f20f1025f83f0415",
    "post_cc": 10,
    "pre_cc": 15,
    "prev_tail3": "cccccc",
    "sha256": "f7dbb578452377df5c7f0be05f946ee06da03cd6f089e63856e29e1a59fc4060",
    "size": 118,
    "start": "0x1503a3f0"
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
     "56",
     "push",
     "esi"
    ],
    [
     4,
     "8bf2",
     "mov",
     "esi, edx"
    ],
    [
     6,
     "57",
     "push",
     "edi"
    ],
    [
     7,
     "8bf9",
     "mov",
     "edi, ecx"
    ],
    [
     9,
     "85f6",
     "test",
     "esi, esi"
    ],
    [
     11,
     "7461",
     "je",
     "0x1503a45e"
    ],
    [
     13,
     "ff750c",
     "push",
     "dword ptr [ebp + 0xc]"
    ],
    [
     16,
     "ff7508",
     "push",
     "dword ptr [ebp + 8]"
    ],
    [
     19,
     "81feffffff7f",
     "cmp",
     "esi, 0x7fffffff"
    ],
    [
     25,
     "742c",
     "je",
     "0x1503a437"
    ],
    [
     27,
     "833d2077051500",
     "cmp",
     "dword ptr [0x15057720], 0"
    ],
    [
     34,
     "56",
     "push",
     "esi"
    ],
    [
     35,
     "57",
     "push",
     "edi"
    ],
    [
     36,
     "7407",
     "je",
     "0x1503a41d"
    ],
    [
     38,
     "e865b0ffff",
     "call",
     "0x15035480"
    ],
    [
     43,
     "eb06",
     "jmp",
     "0x1503a423"
    ],
    [
     45,
     "ff1598120415",
     "call",
     "dword ptr [0x15041298]"
    ],
    [
     51,
     "83c410",
     "add",
     "esp, 0x10"
    ],
    [
     54,
     "3bc6",
     "cmp",
     "eax, esi"
    ],
    [
     56,
     "7236",
     "jb",
     "0x1503a460"
    ],
    [
     58,
     "8d46ff",
     "lea",
     "eax, [esi - 1]"
    ],
    [
     61,
     "c6043800",
     "mov",
     "byte ptr [eax + edi], 0"
    ],
    [
     65,
     "5f",
     "pop",
     "edi"
    ],
    [
     66,
     "5e",
     "pop",
     "esi"
    ],
    [
     67,
     "5d",
     "pop",
     "ebp"
    ],
    [
     68,
     "c20800",
     "ret",
     "8"
    ],
    [
     71,
     "833d2077051500",
     "cmp",
     "dword ptr [0x15057720], 0"
    ],
    [
     78,
     "57",
     "push",
     "edi"
    ],
    [
     79,
     "740e",
     "je",
     "0x1503a44f"
    ],
    [
     81,
     "e8dab3ffff",
     "call",
     "0x15035820"
    ],
    [
     86,
     "83c40c",
     "add",
     "esp, 0xc"
    ],
    [
     89,
     "5f",
     "pop",
     "edi"
    ],
    [
     90,
     "5e",
     "pop",
     "esi"
    ],
    [
     91,
     "5d",
     "pop",
     "ebp"
    ],
    [
     92,
     "c20800",
     "ret",
     "8"
    ],
    [
     95,
     "ff156c120415",
     "call",
     "dword ptr [0x1504126c]"
    ],
    [
     101,
     "83c40c",
     "add",
     "esp, 0xc"
    ],
    [
     104,
     "5f",
     "pop",
     "edi"
    ],
    [
     105,
     "5e",
     "pop",
     "esi"
    ],
    [
     106,
     "5d",
     "pop",
     "ebp"
    ],
    [
     107,
     "c20800",
     "ret",
     "8"
    ],
    [
     110,
     "33c0",
     "xor",
     "eax, eax"
    ],
    [
     112,
     "5f",
     "pop",
     "edi"
    ],
    [
     113,
     "5e",
     "pop",
     "esi"
    ],
    [
     114,
     "5d",
     "pop",
     "ebp"
    ],
    [
     115,
     "c20800",
     "ret",
     "8"
    ]
   ]
  },
  "0x1503fb4c": {
   "pin": {
    "end": "0x1503fb6a",
    "form": "cc_wall",
    "head16": "ff2534120415ff2530120415ff252c12",
    "head8": "ff2534120415ff25",
    "insns_n": 5,
    "next_head8": "558bec8b450833d2",
    "post_cc": 6,
    "pre_cc": 0,
    "prev_tail3": "120415",
    "sha256": "993cdd72af56a9385e247ba1df4a0b23e5e11341f649008ac11d4b1574255d7f",
    "size": 30,
    "start": "0x1503fb4c"
   },
   "seq": [
    [
     0,
     "ff2534120415",
     "jmp",
     "dword ptr [0x15041234]"
    ],
    [
     6,
     "ff2530120415",
     "jmp",
     "dword ptr [0x15041230]"
    ],
    [
     12,
     "ff252c120415",
     "jmp",
     "dword ptr [0x1504122c]"
    ],
    [
     18,
     "ff2528120415",
     "jmp",
     "dword ptr [0x15041228]"
    ],
    [
     24,
     "ff2524120415",
     "jmp",
     "dword ptr [0x15041224]"
    ]
   ]
  }
 },
 "CALLS": {
  "0x1503a3f0": [
   {
    "off": 38,
    "target": "0x15035480"
   },
   {
    "off": 45,
    "target": "ind:dword ptr [0x15041298]"
   },
   {
    "off": 81,
    "target": "0x15035820"
   },
   {
    "off": 95,
    "target": "ind:dword ptr [0x1504126c]"
   }
  ],
  "0x1503fb4c": []
 },
 "CALLSTAT": {
  "newt4": {
   "0x15035480": [
    "0x1503a3f0+38"
   ],
   "0x15035820": [
    "0x1503a3f0+81"
   ]
  },
  "t19t": [],
  "t29t": [],
  "t2h": [],
  "t2s": [],
  "t3t": [],
  "t4t": []
 },
 "CEN": {
  "0x1503a3f0": {
   "dw": [],
   "e8": [
    "0x1503ae5d",
    "0x1503b8dc"
   ],
   "e9": []
  },
  "0x1503fb4c": {
   "dw": [],
   "e8": [
    "0x1503f044"
   ],
   "e9": []
  }
 },
 "CONTAIN": {
  "0x1503fb4c": "0x1503fb3a"
 },
 "DOC_JOIN": {
  "e0134_site": "0x1503ae5d",
  "e0323_gate": "0x15057720"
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
  "slots": {
   "0x15041224": "MSVCR120.dll!_amsg_exit",
   "0x15041228": "MSVCR120.dll!__CppXcptFilter",
   "0x1504122c": "MSVCR120.dll!_except_handler4_common",
   "0x15041230": "MSVCR120.dll!??1type_info@@UAE@XZ",
   "0x15041234": "MSVCR120.dll!?terminate@@YAXXZ",
   "0x1504126c": "MSVCR120.dll!vsprintf",
   "0x15041298": "MSVCR120.dll!_vsnprintf"
  }
 },
 "MNEM": {
  "0x1503a3f0": {
   "gsites": [],
   "mnem": [
    [
     "pop",
     -12
    ],
    [
     "push",
     -8
    ],
    [
     "call",
     -4
    ],
    [
     "cmp",
     -4
    ],
    [
     "je",
     -4
    ],
    [
     "mov",
     -4
    ],
    [
     "ret",
     -4
    ],
    [
     "add",
     -3
    ],
    [
     "jb",
     -1
    ],
    [
     "jmp",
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
  "0x1503fb4c": {
   "gsites": [],
   "mnem": [
    [
     "jmp",
     -5
    ]
   ]
  }
 },
 "NEWT4_R305": {
  "0x1503a3f0": [
   "0x1503ae30+45"
  ],
  "0x1503fb4c": [
   "0x1503effd+71"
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
 "ORDID": {
  "0x1503a3f0": [],
  "0x1503fb4c": []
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

    A("[S1] R305 NEWT4 join＋双向 census 交叉核（misses=0）")
    ok = check(sorted(PIN["NEWT4_R305"].keys()) == sorted(PIN["ORDER4"]) and len(PIN["ORDER4"]) == 2,
               "R305 NEWT4 keys != ORDER4 2")
    miss = 0
    for key in PIN["ORDER4"]:
        head = int(key, 16)
        e8, _, _ = census(head)
        e8set = set("0x%x" % (image_base + s) for s in e8)
        for site in PIN["NEWT4_R305"][key]:
            caller, off = site.rsplit("+", 1)
            sv = "0x%x" % (int(caller, 16) + int(off))
            if sv not in e8set:
                miss += 1
    check(miss == 0, "NEWT4 census cross misses %d" % miss)
    A("  R305 NEWT4 %d 枚键集==本刀 ORDER4 2＝%s；双向交叉核＝R305 登记站 %d 站全落 census E8＝misses %d"
      "（a3f0 站 0x1503ae5d＝e0134 既档承同站）" % (
          len(PIN["NEWT4_R305"]), "恒等" if ok else "MISMATCH",
          sum(len(v) for v in PIN["NEWT4_R305"].values()), miss))

    A("[S2] 2 靶 extent live==PIN 首钉（内点入身体形 CONTAIN 机读）")
    for key in PIN["ORDER4"]:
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
        A("  0x%s  %dB  %d insns  form=%s  pre=%d%s%s" % (
            key[2:], p["size"], p["insns_n"], p["form"], p["pre_cc"],
            ("  Storm!#%s" % "/".join(str(x) for x in PIN["ORDID"][key])) if PIN["ORDID"][key] else "",
            ("  ⊂29:%s" % ct[2:] if ct else "")))

    # e0323 既档机读 join（[0x15057720] 全局门双站＋IAT [0x15041298]）
    e23 = open(os.path.join(REPO, "docs", "evidence", "e0323.md"), "rb").read()
    check(e23.count(b"0x15057720") >= 1 and b"MSVCR120!_vsnprintf" in e23
          and b"0x15041298" in e23 and b"0x1503a3f0" in e23, "e0323 tokens")
    Pa = PIN["BODIES"]["0x1503a3f0"]["seq"]
    gates23 = [s for s in Pa if "0x15057720" in s[3]]
    iat23 = [s for s in Pa if "0x15041298" in s[3]]
    check(len(gates23) == 2 and len(iat23) == 1, "e0323 gate/iat live")
    check(PIN["IAT"]["slots"].get("0x15041298") == "MSVCR120.dll!_vsnprintf", "IAT 41298 name")
    A("  0x1503a3f0＝e0323 既档承档机读 join（[0x15057720] 全局门双站 +27/+71＝逐位合·"
      "IAT [0x15041298]→MSVCR120!_vsnprintf＝导入表解名逐位合）")

    # e0331/e0134/e0294 既档承档
    e31 = open(os.path.join(REPO, "docs", "evidence", "e0331.md"), "rb").read()
    check(b"0x1503a3f0" in e31 and "委托".encode() in e31, "e0331 tokens")
    e13 = open(os.path.join(REPO, "docs", "evidence", "e0134.md"), "rb").read()
    check(b"0x1503ae5d" in e13, "e0134 site token")
    e94 = open(os.path.join(REPO, "docs", "evidence", "e0294.md"), "rb").read()
    check(b"0x1503a3f0" in e94, "e0294 token")
    A("  0x1503a3f0＝e0331/e0134/e0294 既档承档 join（#578 引擎委托体·ae30 尾调站 0x1503ae5d 既档·"
      "e0294『Storm!506 校验壳内业＝Storm 域沿留』＝本刀兑现）")

    A("[S3] 2 靶全 SEQ 逐句清单（逐件 live==PIN 四字段全行恒等）")
    tot = 0
    for key in PIN["ORDER4"]:
        head = int(key, 16)
        insns, _, _ = body_walk(head - image_base)
        ps = PIN["BODIES"][key]["seq"]
        ok = check(len(insns) == len(ps), "SEQ %s count" % key)
        for (o, h, m, op), (po, ph, pm, pop_) in zip(insns, ps):
            if not check(o == po and h == ph and m == pm and op == pop_, "SEQ %s off %d" % (key, o)):
                break
        tot += len(insns)
        A("  0x%s  %d 条全行恒等" % (key[2:], len(insns)))
    check(tot == sum(PIN["BODIES"][k]["pin"]["insns_n"] for k in PIN["ORDER4"]),
          "S3 total %d" % tot)
    A("  合计 %d 条＝2 靶 insns_n 和恒等" % tot)

    A("[S4] census 三通道（逐件 live==PIN）")
    for key in PIN["ORDER4"]:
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
    for key in PIN["ORDER4"]:
        rva = int(key, 16) - image_base
        ords = sorted(o for o, r in ord2va.items() if r == rva)
        check(ords == sorted(PIN["ORDID"][key]) == [], "ORDID %s" % key)
    A("  本刀 2 靶（a3f0/fb4c）导出表零映射＝无名内部体（a3f0＝Storm 内业·fb4c＝垫带形）")

    A("[S6] 出站 call 表（逐件 live==PIN·IAT 解名谱 join）")
    nc = 0
    t4t, t3t, t29t, t19t, t2h, t2s, newt5 = [], [], [], [], [], [], {}
    T4 = set(PIN["ORDER4"])
    T3 = set(PIN["ORDER3"])
    T29 = set(PIN["ORDER29"])
    for key in PIN["ORDER4"]:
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
                    newt5.setdefault(op, []).append("%s+%d" % (key, o))
            ent = {"off": o, "target": tgt}
            if tag is not None:
                ent["tag"] = tag
            cs.append(ent)
            nm = ""
            if op.startswith("ind:dword ptr ["):
                slot = op[len("ind:dword ptr ["):-1]
                nm = ("＝%s" % PIN["IAT"]["slots"][slot]) if slot in PIN["IAT"]["slots"] else ""
            A("  0x%s +%d -> %s%s%s" % (key[2:], o, tgt, ("(%s)" % tag) if tag else "", nm))
        check(cs == PIN["CALLS"][key], "CALLS %s" % key)
        nc += len(cs)
    ST = PIN["CALLSTAT"]
    check(t4t == ST["t4t"] and t3t == ST["t3t"] and t29t == ST["t29t"], "CALLSTAT dirs")
    check(t19t == ST["t19t"] and t2h == ST["t2h"] and t2s == ST["t2s"], "CALLSTAT rest")
    check(newt5 == ST["newt4"], "CALLSTAT newt5")
    check(PIN["IAT"]["slots"].get("0x1504126c") == "MSVCR120.dll!vsprintf", "IAT 4126c name")
    A("  call 站合计 %d＝ind 2 {IAT 0x15041298＝MSVCR120!_vsnprintf·IAT 0x1504126c＝MSVCR120!vsprintf"
      "＝导入表解名逐位合}＋五阶新靶 2 {0x15035480/0x15035820 登记}" % nc)

    A("[S7] fb4c 五槽 ff25 尾跳带 IAT 解名谱（live==PIN）")
    Pb = PIN["BODIES"]["0x1503fb4c"]["seq"]
    for s in Pb:
        check(s[2] == "jmp" and s[3].startswith("dword ptr ["), "fb4c thunk %d" % s[0])
        slot = s[3][len("dword ptr ["):-1]
        check(slot in PIN["IAT"]["slots"], "fb4c slot %s" % slot)
        A("  +%d jmp [%s] ＝ %s" % (s[0], slot, PIN["IAT"]["slots"][slot]))
    check(len(Pb) == 5, "fb4c slots n")
    A("  fb4c＝5 槽 ff25 尾跳带（MSVCR120 CRT 支撑槽谱）＝垫带形非独立函数（⊂fb3a·R268 垫带谱同族）"
      "＝effd 站 0x1503f044 call 入首槽＝jmp [0x15041234]→MSVCR120!terminate 尾跳")

    A("[S8] 门站谱＋mnem 直方（逐件 live==PIN·GATE_KEYS 四键）＋克隆族负证")
    ng = 0
    for key in PIN["ORDER4"]:
        head = int(key, 16)
        insns, _, _ = body_walk(head - image_base)
        mn, gs = mnem_of(insns)
        check(gs == PIN["MNEM"][key]["gsites"], "GSITES %s" % key)
        check(mn == PIN["MNEM"][key]["mnem"], "MNEM %s" % key)
        ng += len(gs)
        for s in gs:
            A("  0x%s +%d %s %s  gate=%s" % (key[2:], s[0], s[1], s[2], s[3]))
    shas = [PIN["BODIES"][k]["pin"]["sha256"] for k in PIN["ORDER4"]]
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
