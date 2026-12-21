# -*- coding: utf-8 -*-
# R315 探针（RENDER-STORMTARG9-EV·probe_render_stormtarg9_ev.py·姊妹窗 FUNCDOM8 占 R314/一百一十八＝让号改取 R315/一百一十九）：R308 节沿留移交①兑现＋余力②
# ＝R313 沿留①②兑现＝大件 4 件 own-body 逐句展开＋中体 4 件 SEQ 全录＝8 件 SEQ 全录
#   1736 条（大件 08ed0 780B/203·eb20 662B/234·23ca0 707B/198·1c790 2511B/670＝203+234+198+
#   670＝1305 条＋中体 11a20 457B/137·15f40 237B/63·16030 234B/62·25ef0 483B/169＝431 条）
#   ＝extent/census/calls/gates＝R313 既钉零漂移承 8 件（live==PIN 逐件）＝ord 承（1c790=#461/
#   25ef0=#191 SFileSetFilePointer＝R313 双表 join 既钉承·live 复核）＝既档承档四笔 live 复核
#   （e0227/e0043/e0180/e0221）＋出站 call 表承（targ19 40＋targ6 8＋targ3 9＋six 17＋newt9 49
#   靶＝R313 CALLSTAT 既钉承）＋门站谱＋克隆族恰 0＝域词不猜·机读形登记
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-stormtarg9-ev.txt")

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
 "BATCH_R313": {
  "large": [
   "0x15008ed0",
   "0x1500eb20",
   "0x1501c790",
   "0x15023ca0"
  ],
  "mid": [
   "0x15011a20",
   "0x15015f40",
   "0x15016030",
   "0x15025ef0"
  ],
  "small": [
   "0x15009680",
   "0x150148f0",
   "0x15014980",
   "0x1502a130",
   "0x1503f260"
  ]
 },
 "BODIES": {
  "0x15008ed0": {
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
   "r311_pin": {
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
   }
  },
  "0x1500eb20": {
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
   "r311_pin": {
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
   }
  },
  "0x15011a20": {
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
   "r311_pin": {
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
   }
  },
  "0x15015f40": {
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
   "r311_pin": {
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
   }
  },
  "0x15016030": {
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
   "r311_pin": {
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
   }
  },
  "0x1501c790": {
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
   "r311_pin": {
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
   }
  },
  "0x15023ca0": {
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
   "r311_pin": {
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
   }
  },
  "0x15025ef0": {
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
   "r311_pin": {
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
   }
  }
 },
 "CALLS": {
  "0x15008ed0": [
   {
    "off": 8,
    "tag": "targ6:0x1503ef00",
    "target": "0x1503ef00"
   },
   {
    "off": 46,
    "target": "0x150091e0"
   },
   {
    "off": 51,
    "target": "ind:dword ptr [0x15041104]"
   },
   {
    "off": 70,
    "target": "0x150080c0"
   },
   {
    "off": 79,
    "target": "ind:dword ptr [0x15041118]"
   },
   {
    "off": 96,
    "target": "ind:dword ptr [0x1504baa0]"
   },
   {
    "off": 106,
    "target": "ind:dword ptr [0x1504bab0]"
   },
   {
    "off": 133,
    "target": "ind:dword ptr [0x15041140]"
   },
   {
    "off": 147,
    "target": "0x1503a610"
   },
   {
    "off": 169,
    "target": "ind:dword ptr [0x1504baa8]"
   },
   {
    "off": 179,
    "target": "ind:dword ptr [0x15041118]"
   },
   {
    "off": 213,
    "target": "ind:dword ptr [0x15041110]"
   },
   {
    "off": 239,
    "tag": "targ19:0x1503ebd4",
    "target": "0x1503ebd4"
   },
   {
    "off": 346,
    "target": "ind:dword ptr [0x1504ba8c]"
   },
   {
    "off": 383,
    "target": "ind:esi"
   },
   {
    "off": 411,
    "target": "0x15008d60"
   },
   {
    "off": 430,
    "target": "ind:dword ptr [0x15041118]"
   },
   {
    "off": 455,
    "target": "ind:esi"
   },
   {
    "off": 483,
    "target": "ind:esi"
   },
   {
    "off": 497,
    "target": "0x150091e0"
   },
   {
    "off": 524,
    "target": "ind:dword ptr [0x15041104]"
   },
   {
    "off": 531,
    "target": "ind:dword ptr [0x1504bab4]"
   },
   {
    "off": 566,
    "target": "ind:dword ptr [0x150412d8]"
   },
   {
    "off": 624,
    "target": "0x15009560"
   },
   {
    "off": 665,
    "target": "ind:dword ptr [0x15041118]"
   },
   {
    "off": 678,
    "target": "ind:esi"
   },
   {
    "off": 696,
    "target": "ind:dword ptr [0x15041120]"
   },
   {
    "off": 712,
    "target": "ind:dword ptr [0x150410f8]"
   },
   {
    "off": 733,
    "target": "ind:dword ptr [0x15041124]"
   },
   {
    "off": 744,
    "target": "ind:dword ptr [0x15041128]"
   },
   {
    "off": 756,
    "target": "ind:esi"
   },
   {
    "off": 769,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   }
  ],
  "0x1500eb20": [
   {
    "off": 5,
    "target": "0x1500e900"
   },
   {
    "off": 67,
    "tag": "targ19:0x1501d770",
    "target": "0x1501d770"
   },
   {
    "off": 80,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   },
   {
    "off": 96,
    "target": "0x1500ea60"
   },
   {
    "off": 164,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 279,
    "tag": "targ3:0x1503ac60",
    "target": "0x1503ac60"
   },
   {
    "off": 290,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 315,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 367,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 393,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 495,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 622,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 646,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   },
   {
    "off": 657,
    "tag": "targ6:0x1503ee0c",
    "target": "0x1503ee0c"
   }
  ],
  "0x15011a20": [
   {
    "off": 56,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 74,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 100,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 165,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 190,
    "target": "0x150115c0"
   },
   {
    "off": 257,
    "tag": "#569",
    "target": "0x1503a5e0"
   },
   {
    "off": 281,
    "tag": "#569",
    "target": "0x1503a5e0"
   },
   {
    "off": 317,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 351,
    "target": "0x150118e0"
   },
   {
    "off": 388,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   },
   {
    "off": 426,
    "target": "0x15011640"
   },
   {
    "off": 441,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   },
   {
    "off": 452,
    "tag": "targ6:0x1503ee0c",
    "target": "0x1503ee0c"
   }
  ],
  "0x15015f40": [
   {
    "off": 8,
    "tag": "targ6:0x1503ef00",
    "target": "0x1503ef00"
   },
   {
    "off": 134,
    "target": "0x15002160"
   },
   {
    "off": 153,
    "target": "0x15002470"
   },
   {
    "off": 171,
    "target": "0x150028b0"
   },
   {
    "off": 195,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   },
   {
    "off": 214,
    "target": "0x150028b0"
   },
   {
    "off": 226,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   }
  ],
  "0x15016030": [
   {
    "off": 8,
    "tag": "targ6:0x1503ef00",
    "target": "0x1503ef00"
   },
   {
    "off": 131,
    "target": "0x15003950"
   },
   {
    "off": 150,
    "target": "0x15003970"
   },
   {
    "off": 168,
    "target": "0x150037a0"
   },
   {
    "off": 192,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   },
   {
    "off": 211,
    "target": "0x150037a0"
   },
   {
    "off": 223,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   }
  ],
  "0x1501c790": [
   {
    "off": 8,
    "tag": "targ6:0x1503ef00",
    "target": "0x1503ef00"
   },
   {
    "off": 53,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   },
   {
    "off": 83,
    "target": "0x15029ef0"
   },
   {
    "off": 119,
    "tag": "targ19:0x1503ebd4",
    "target": "0x1503ebd4"
   },
   {
    "off": 155,
    "target": "ind:dword ptr [0x15041140]"
   },
   {
    "off": 175,
    "tag": "targ19:0x1503ebd4",
    "target": "0x1503ebd4"
   },
   {
    "off": 197,
    "target": "ind:dword ptr [0x1504116c]"
   },
   {
    "off": 208,
    "target": "ind:dword ptr [0x15041168]"
   },
   {
    "off": 233,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 246,
    "target": "0x1503a610"
   },
   {
    "off": 263,
    "target": "0x1503a610"
   },
   {
    "off": 296,
    "target": "0x1501d320"
   },
   {
    "off": 317,
    "target": "0x1501be80"
   },
   {
    "off": 335,
    "tag": "targ3:0x1503ae30",
    "target": "0x1503ae30"
   },
   {
    "off": 378,
    "target": "0x1501c340"
   },
   {
    "off": 415,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 442,
    "tag": "targ3:0x1503ae30",
    "target": "0x1503ae30"
   },
   {
    "off": 451,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 480,
    "tag": "targ3:0x1503ae30",
    "target": "0x1503ae30"
   },
   {
    "off": 489,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 513,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 525,
    "target": "ind:dword ptr [0x150411bc]"
   },
   {
    "off": 543,
    "target": "0x1501be80"
   },
   {
    "off": 561,
    "tag": "targ3:0x1503ae30",
    "target": "0x1503ae30"
   },
   {
    "off": 576,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 601,
    "target": "0x1501be80"
   },
   {
    "off": 617,
    "tag": "targ3:0x1503ae30",
    "target": "0x1503ae30"
   },
   {
    "off": 626,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 663,
    "target": "0x1501be80"
   },
   {
    "off": 679,
    "tag": "targ3:0x1503ae30",
    "target": "0x1503ae30"
   },
   {
    "off": 724,
    "target": "0x1501be80"
   },
   {
    "off": 740,
    "tag": "targ3:0x1503ae30",
    "target": "0x1503ae30"
   },
   {
    "off": 749,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 805,
    "target": "0x1501be80"
   },
   {
    "off": 821,
    "tag": "targ3:0x1503ae30",
    "target": "0x1503ae30"
   },
   {
    "off": 830,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 850,
    "target": "0x15008220"
   },
   {
    "off": 860,
    "target": "0x1501c270"
   },
   {
    "off": 892,
    "target": "ind:dword ptr [0x15041124]"
   },
   {
    "off": 928,
    "target": "ind:dword ptr [0x15041134]"
   },
   {
    "off": 945,
    "tag": "targ19:0x1503ebd4",
    "target": "0x1503ebd4"
   },
   {
    "off": 1051,
    "target": "0x15007fa0"
   },
   {
    "off": 1080,
    "target": "0x1501bd40"
   },
   {
    "off": 1110,
    "target": "ind:dword ptr [0x15041158]"
   },
   {
    "off": 1134,
    "target": "ind:dword ptr [0x150411b4]"
   },
   {
    "off": 1169,
    "target": "ind:dword ptr [0x15041154]"
   },
   {
    "off": 1181,
    "target": "ind:dword ptr [0x15041130]"
   },
   {
    "off": 1222,
    "target": "0x1501b800"
   },
   {
    "off": 1275,
    "tag": "targ19:0x1503ebd4",
    "target": "0x1503ebd4"
   },
   {
    "off": 1314,
    "target": "0x1501ba20"
   },
   {
    "off": 1363,
    "target": "0x15008430"
   },
   {
    "off": 1374,
    "target": "ind:dword ptr [0x15041130]"
   },
   {
    "off": 1415,
    "target": "0x1501b800"
   },
   {
    "off": 1420,
    "target": "0x15008650"
   },
   {
    "off": 1476,
    "target": "0x1501bd40"
   },
   {
    "off": 1506,
    "target": "ind:dword ptr [0x15041158]"
   },
   {
    "off": 1550,
    "target": "0x150085c0"
   },
   {
    "off": 1561,
    "target": "ind:dword ptr [0x15041130]"
   },
   {
    "off": 1602,
    "target": "0x1501b800"
   },
   {
    "off": 1607,
    "target": "0x15008850"
   },
   {
    "off": 1646,
    "tag": "targ19:0x1503ebd4",
    "target": "0x1503ebd4"
   },
   {
    "off": 1661,
    "target": "ind:dword ptr [0x15041134]"
   },
   {
    "off": 1688,
    "tag": "targ19:0x1503ebd4",
    "target": "0x1503ebd4"
   },
   {
    "off": 1722,
    "target": "0x1501bd40"
   },
   {
    "off": 1744,
    "target": "0x1501bcc0"
   },
   {
    "off": 1760,
    "target": "0x1501c2c0"
   },
   {
    "off": 1804,
    "target": "ind:dword ptr [0x1504c170]"
   },
   {
    "off": 1810,
    "target": "0x1501b990"
   },
   {
    "off": 1839,
    "target": "0x1501be80"
   },
   {
    "off": 1846,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 1907,
    "target": "0x1501be80"
   },
   {
    "off": 1914,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 1963,
    "target": "0x1501be80"
   },
   {
    "off": 1970,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 2028,
    "target": "0x1501be80"
   },
   {
    "off": 2035,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 2078,
    "target": "0x1501c270"
   },
   {
    "off": 2165,
    "target": "ind:eax"
   },
   {
    "off": 2178,
    "target": "0x1502cdb0"
   },
   {
    "off": 2190,
    "target": "ind:dword ptr [0x150413dc]"
   },
   {
    "off": 2201,
    "target": "ind:dword ptr [0x150413d0]"
   },
   {
    "off": 2235,
    "target": "ind:dword ptr [0x15041358]"
   },
   {
    "off": 2256,
    "target": "ind:dword ptr [0x15041124]"
   },
   {
    "off": 2270,
    "target": "0x1501b930"
   },
   {
    "off": 2300,
    "target": "ind:dword ptr [0x15041190]"
   },
   {
    "off": 2323,
    "target": "ind:esi"
   },
   {
    "off": 2326,
    "target": "ind:dword ptr [0x150411a8]"
   },
   {
    "off": 2351,
    "target": "ind:esi"
   },
   {
    "off": 2354,
    "target": "ind:dword ptr [0x150411a4]"
   },
   {
    "off": 2380,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   },
   {
    "off": 2458,
    "target": "ind:dword ptr [0x15041298]"
   },
   {
    "off": 2491,
    "tag": "self",
    "target": "0x1501c790"
   },
   {
    "off": 2502,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   }
  ],
  "0x15023ca0": [
   {
    "off": 42,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 62,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 124,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 136,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 200,
    "target": "0x15016460"
   },
   {
    "off": 235,
    "target": "0x1503a640"
   },
   {
    "off": 259,
    "target": "0x1503a640"
   },
   {
    "off": 290,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 309,
    "target": "ind:dword ptr [0x150412a8]"
   },
   {
    "off": 349,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 361,
    "target": "0x1503a640"
   },
   {
    "off": 381,
    "target": "0x15016390"
   },
   {
    "off": 405,
    "tag": "self",
    "target": "0x15023ca0"
   },
   {
    "off": 411,
    "target": "0x15016360"
   },
   {
    "off": 440,
    "target": "0x1503a610"
   },
   {
    "off": 464,
    "target": "0x1503a810"
   },
   {
    "off": 486,
    "target": "0x1503a680"
   },
   {
    "off": 503,
    "target": "0x15025860"
   },
   {
    "off": 520,
    "target": "0x15024e00"
   },
   {
    "off": 548,
    "target": "0x1503a680"
   },
   {
    "off": 565,
    "target": "0x15025860"
   },
   {
    "off": 582,
    "target": "0x15024e00"
   },
   {
    "off": 605,
    "target": "0x15025860"
   },
   {
    "off": 623,
    "target": "0x15024e00"
   },
   {
    "off": 651,
    "tag": "#403",
    "target": "0x1502be40"
   },
   {
    "off": 668,
    "target": "0x15016460"
   },
   {
    "off": 691,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   },
   {
    "off": 702,
    "tag": "targ6:0x1503ee0c",
    "target": "0x1503ee0c"
   }
  ],
  "0x15025ef0": [
   {
    "off": 8,
    "tag": "targ6:0x1503ef00",
    "target": "0x1503ef00"
   },
   {
    "off": 51,
    "target": "0x15028400"
   },
   {
    "off": 104,
    "target": "ind:dword ptr [0x15041278]"
   },
   {
    "off": 116,
    "target": "ind:dword ptr [0x15041274]"
   },
   {
    "off": 163,
    "target": "0x150037a0"
   },
   {
    "off": 192,
    "target": "0x15003950"
   },
   {
    "off": 204,
    "target": "ind:dword ptr [0x15041278]"
   },
   {
    "off": 268,
    "target": "0x150243f0"
   },
   {
    "off": 301,
    "target": "0x150290a0"
   },
   {
    "off": 316,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   },
   {
    "off": 342,
    "target": "0x150237b0"
   },
   {
    "off": 358,
    "target": "0x1503eab0"
   },
   {
    "off": 367,
    "target": "0x150290a0"
   },
   {
    "off": 382,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   }
  ]
 },
 "CALLSTAT": {
  "newt9": {
   "0x15002160": [
    "0x15015f40+134"
   ],
   "0x15002470": [
    "0x15015f40+153"
   ],
   "0x150028b0": [
    "0x15015f40+171",
    "0x15015f40+214"
   ],
   "0x150037a0": [
    "0x15016030+168",
    "0x15016030+211",
    "0x15025ef0+163"
   ],
   "0x15003950": [
    "0x15016030+131",
    "0x15025ef0+192"
   ],
   "0x15003970": [
    "0x15016030+150"
   ],
   "0x15007fa0": [
    "0x1501c790+1051"
   ],
   "0x150080c0": [
    "0x15008ed0+70"
   ],
   "0x15008220": [
    "0x1501c790+850"
   ],
   "0x15008430": [
    "0x1501c790+1363"
   ],
   "0x150085c0": [
    "0x1501c790+1550"
   ],
   "0x15008650": [
    "0x1501c790+1420"
   ],
   "0x15008850": [
    "0x1501c790+1607"
   ],
   "0x15008d60": [
    "0x15008ed0+411"
   ],
   "0x150091e0": [
    "0x15008ed0+46",
    "0x15008ed0+497"
   ],
   "0x15009560": [
    "0x15008ed0+624"
   ],
   "0x1500e900": [
    "0x1500eb20+5"
   ],
   "0x1500ea60": [
    "0x1500eb20+96"
   ],
   "0x150115c0": [
    "0x15011a20+190"
   ],
   "0x15011640": [
    "0x15011a20+426"
   ],
   "0x150118e0": [
    "0x15011a20+351"
   ],
   "0x15016360": [
    "0x15023ca0+411"
   ],
   "0x15016390": [
    "0x15023ca0+381"
   ],
   "0x15016460": [
    "0x15023ca0+200",
    "0x15023ca0+668"
   ],
   "0x1501b800": [
    "0x1501c790+1222",
    "0x1501c790+1415",
    "0x1501c790+1602"
   ],
   "0x1501b930": [
    "0x1501c790+2270"
   ],
   "0x1501b990": [
    "0x1501c790+1810"
   ],
   "0x1501ba20": [
    "0x1501c790+1314"
   ],
   "0x1501bcc0": [
    "0x1501c790+1744"
   ],
   "0x1501bd40": [
    "0x1501c790+1080",
    "0x1501c790+1476",
    "0x1501c790+1722"
   ],
   "0x1501be80": [
    "0x1501c790+317",
    "0x1501c790+543",
    "0x1501c790+601",
    "0x1501c790+663",
    "0x1501c790+724",
    "0x1501c790+805",
    "0x1501c790+1839",
    "0x1501c790+1907",
    "0x1501c790+1963",
    "0x1501c790+2028"
   ],
   "0x1501c270": [
    "0x1501c790+860",
    "0x1501c790+2078"
   ],
   "0x1501c2c0": [
    "0x1501c790+1760"
   ],
   "0x1501c340": [
    "0x1501c790+378"
   ],
   "0x1501d320": [
    "0x1501c790+296"
   ],
   "0x150237b0": [
    "0x15025ef0+342"
   ],
   "0x150243f0": [
    "0x15025ef0+268"
   ],
   "0x15024e00": [
    "0x15023ca0+520",
    "0x15023ca0+582",
    "0x15023ca0+623"
   ],
   "0x15025860": [
    "0x15023ca0+503",
    "0x15023ca0+565",
    "0x15023ca0+605"
   ],
   "0x15028400": [
    "0x15025ef0+51"
   ],
   "0x150290a0": [
    "0x15025ef0+301",
    "0x15025ef0+367"
   ],
   "0x15029ef0": [
    "0x1501c790+83"
   ],
   "0x1502cdb0": [
    "0x1501c790+2178"
   ],
   "0x1503a610": [
    "0x15008ed0+147",
    "0x1501c790+246",
    "0x1501c790+263",
    "0x15023ca0+440"
   ],
   "0x1503a640": [
    "0x15023ca0+235",
    "0x15023ca0+259",
    "0x15023ca0+361"
   ],
   "0x1503a680": [
    "0x15023ca0+486",
    "0x15023ca0+548"
   ],
   "0x1503a810": [
    "0x15023ca0+464"
   ],
   "0x1503eab0": [
    "0x15025ef0+358"
   ]
  },
  "t19t": [
   [
    "0x15008ed0",
    239,
    "0x1503ebd4"
   ],
   [
    "0x15008ed0",
    769,
    "0x1503eee8"
   ],
   [
    "0x1500eb20",
    67,
    "0x1501d770"
   ],
   [
    "0x1500eb20",
    80,
    "0x1503eee8"
   ],
   [
    "0x1500eb20",
    290,
    "0x1503ab50"
   ],
   [
    "0x1500eb20",
    315,
    "0x1503ab50"
   ],
   [
    "0x1500eb20",
    367,
    "0x1503ab50"
   ],
   [
    "0x1500eb20",
    393,
    "0x1503ab50"
   ],
   [
    "0x1500eb20",
    495,
    "0x1503ab50"
   ],
   [
    "0x1500eb20",
    646,
    "0x1503eee8"
   ],
   [
    "0x15011a20",
    56,
    "0x1503ab50"
   ],
   [
    "0x15011a20",
    74,
    "0x1503ab50"
   ],
   [
    "0x15011a20",
    100,
    "0x1503ab50"
   ],
   [
    "0x15011a20",
    388,
    "0x1503eee8"
   ],
   [
    "0x15011a20",
    441,
    "0x1503eee8"
   ],
   [
    "0x15015f40",
    195,
    "0x1503eee8"
   ],
   [
    "0x15015f40",
    226,
    "0x1503eee8"
   ],
   [
    "0x15016030",
    192,
    "0x1503eee8"
   ],
   [
    "0x15016030",
    223,
    "0x1503eee8"
   ],
   [
    "0x1501c790",
    53,
    "0x1503eee8"
   ],
   [
    "0x1501c790",
    119,
    "0x1503ebd4"
   ],
   [
    "0x1501c790",
    175,
    "0x1503ebd4"
   ],
   [
    "0x1501c790",
    451,
    "0x1503ab50"
   ],
   [
    "0x1501c790",
    489,
    "0x1503ab50"
   ],
   [
    "0x1501c790",
    576,
    "0x1503ab50"
   ],
   [
    "0x1501c790",
    626,
    "0x1503ab50"
   ],
   [
    "0x1501c790",
    749,
    "0x1503ab50"
   ],
   [
    "0x1501c790",
    830,
    "0x1503ab50"
   ],
   [
    "0x1501c790",
    945,
    "0x1503ebd4"
   ],
   [
    "0x1501c790",
    1275,
    "0x1503ebd4"
   ],
   [
    "0x1501c790",
    1646,
    "0x1503ebd4"
   ],
   [
    "0x1501c790",
    1688,
    "0x1503ebd4"
   ],
   [
    "0x1501c790",
    2380,
    "0x1503eee8"
   ],
   [
    "0x1501c790",
    2502,
    "0x1503eee8"
   ],
   [
    "0x15023ca0",
    42,
    "0x1503ab50"
   ],
   [
    "0x15023ca0",
    136,
    "0x1503ab50"
   ],
   [
    "0x15023ca0",
    349,
    "0x1503ab50"
   ],
   [
    "0x15023ca0",
    691,
    "0x1503eee8"
   ],
   [
    "0x15025ef0",
    316,
    "0x1503eee8"
   ],
   [
    "0x15025ef0",
    382,
    "0x1503eee8"
   ]
  ],
  "t29t": [],
  "t2h": [],
  "t2s": [
   [
    "0x1500eb20",
    164,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x1500eb20",
    622,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x15011a20",
    165,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x15011a20",
    257,
    "0x1503a5e0",
    "#569"
   ],
   [
    "0x15011a20",
    281,
    "0x1503a5e0",
    "#569"
   ],
   [
    "0x15011a20",
    317,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x1501c790",
    233,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x1501c790",
    415,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x1501c790",
    513,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x1501c790",
    1846,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x1501c790",
    1914,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x1501c790",
    1970,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x1501c790",
    2035,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x15023ca0",
    62,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x15023ca0",
    124,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x15023ca0",
    290,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x15023ca0",
    651,
    "0x1502be40",
    "#403"
   ]
  ],
  "t3t": [
   [
    "0x1500eb20",
    279,
    "0x1503ac60"
   ],
   [
    "0x1501c790",
    335,
    "0x1503ae30"
   ],
   [
    "0x1501c790",
    442,
    "0x1503ae30"
   ],
   [
    "0x1501c790",
    480,
    "0x1503ae30"
   ],
   [
    "0x1501c790",
    561,
    "0x1503ae30"
   ],
   [
    "0x1501c790",
    617,
    "0x1503ae30"
   ],
   [
    "0x1501c790",
    679,
    "0x1503ae30"
   ],
   [
    "0x1501c790",
    740,
    "0x1503ae30"
   ],
   [
    "0x1501c790",
    821,
    "0x1503ae30"
   ]
  ],
  "t4t": [],
  "t5t": [],
  "t6t": [
   [
    "0x15008ed0",
    8,
    "0x1503ef00"
   ],
   [
    "0x1500eb20",
    657,
    "0x1503ee0c"
   ],
   [
    "0x15011a20",
    452,
    "0x1503ee0c"
   ],
   [
    "0x15015f40",
    8,
    "0x1503ef00"
   ],
   [
    "0x15016030",
    8,
    "0x1503ef00"
   ],
   [
    "0x1501c790",
    8,
    "0x1503ef00"
   ],
   [
    "0x15023ca0",
    702,
    "0x1503ee0c"
   ],
   [
    "0x15025ef0",
    8,
    "0x1503ef00"
   ]
  ],
  "t7t": [],
  "t8t": [],
  "t9t": []
 },
 "CEN": {
  "0x15008ed0": {
   "dw": [],
   "e8": [
    "0x15008569"
   ],
   "e9": []
  },
  "0x1500eb20": {
   "dw": [],
   "e8": [
    "0x1503c0e3"
   ],
   "e9": []
  },
  "0x15011a20": {
   "dw": [],
   "e8": [
    "0x15011cc5"
   ],
   "e9": []
  },
  "0x15015f40": {
   "dw": [],
   "e8": [
    "0x150147af"
   ],
   "e9": []
  },
  "0x15016030": {
   "dw": [
    "0x1502460c"
   ],
   "e8": [
    "0x150147d9"
   ],
   "e9": []
  },
  "0x1501c790": {
   "dw": [
    "0x15046388"
   ],
   "e8": [
    "0x1501bc9d",
    "0x1501c782",
    "0x1501d14b",
    "0x1501d6ee",
    "0x1501ebf6",
    "0x1501fffb",
    "0x1502089a",
    "0x15023629",
    "0x1502a3a9",
    "0x1502a3e0",
    "0x1502a860",
    "0x1502a89f",
    "0x1502a8da",
    "0x1502b0d4",
    "0x1502b241",
    "0x1502b39e",
    "0x1502b3fd",
    "0x1502b4bf",
    "0x1502b4df",
    "0x1502b823",
    "0x1502b859",
    "0x1502ba29",
    "0x1502bb54",
    "0x1502bd41",
    "0x1502be71",
    "0x1502bf71",
    "0x1502bfc1",
    "0x1502c031",
    "0x1502c0c8",
    "0x1502c12b",
    "0x1502c1b1",
    "0x1502c1e1",
    "0x1502c2ca",
    "0x1502c331",
    "0x1502c3d1",
    "0x1502c407",
    "0x1502c444",
    "0x1502c47a",
    "0x1502c608",
    "0x1502c701",
    "0x1502c738",
    "0x1502c776",
    "0x1502c7ad",
    "0x1502c8d8"
   ],
   "e9": []
  },
  "0x15023ca0": {
   "dw": [],
   "e8": [
    "0x15023e35",
    "0x15023fbf",
    "0x15024026",
    "0x1502406e"
   ],
   "e9": []
  },
  "0x15025ef0": {
   "dw": [
    "0x15045f50"
   ],
   "e8": [
    "0x150242e9",
    "0x15024306"
   ],
   "e9": []
  }
 },
 "DOC_JOIN": {
  "0x15008ed0": {
   "doc": "docs/evidence/e0227.md",
   "needle": "0x15008ed0"
  },
  "0x15014980": {
   "doc": "docs/evidence/e0043.md",
   "needle": "0x15014980"
  },
  "0x1501c790": {
   "doc": "docs/evidence/e0221.md",
   "needle": "0x1501c790"
  },
  "0x1502a130": {
   "doc": "docs/evidence/e0180.md",
   "needle": "0x1502a130"
  }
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
  "slots": {
   "0x150410f8": "KERNEL32.dll!FreeLibrary",
   "0x15041104": "KERNEL32.dll!GetCurrentProcess",
   "0x15041110": "KERNEL32.dll!GetCurrentThread",
   "0x15041118": "KERNEL32.dll!GetLastError",
   "0x15041120": "KERNEL32.dll!EnterCriticalSection",
   "0x15041124": "KERNEL32.dll!LeaveCriticalSection",
   "0x15041128": "KERNEL32.dll!DeleteCriticalSection",
   "0x15041130": "KERNEL32.dll!CloseHandle",
   "0x15041134": "KERNEL32.dll!GetLocalTime",
   "0x15041140": "KERNEL32.dll!GetModuleFileNameA",
   "0x15041154": "KERNEL32.dll!WriteFile",
   "0x15041158": "KERNEL32.dll!CreateFileA",
   "0x15041168": "KERNEL32.dll!FindClose",
   "0x1504116c": "KERNEL32.dll!FindFirstFileA",
   "0x15041190": "KERNEL32.dll!GetVersion",
   "0x150411a4": "KERNEL32.dll!TerminateProcess",
   "0x150411a8": "KERNEL32.dll!GetExitCodeProcess",
   "0x150411b4": "KERNEL32.dll!SetFilePointer",
   "0x150411bc": "KERNEL32.dll!OutputDebugStringA",
   "0x15041274": "MSVCR120.dll!ftell",
   "0x15041278": "MSVCR120.dll!fseek",
   "0x15041298": "MSVCR120.dll!_vsnprintf",
   "0x150412a8": "MSVCR120.dll!_stat64i32",
   "0x150412d8": "MSVCR120.dll!qsort",
   "0x15041358": "USER32.dll!MessageBoxA",
   "0x150413d0": "USER32.dll!IsWindowVisible",
   "0x150413dc": "USER32.dll!IsWindow"
  }
 },
 "MNEM": {
  "0x15008ed0": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -58
    ],
    [
     "mov",
     -46
    ],
    [
     "call",
     -32
    ],
    [
     "lea",
     -10
    ],
    [
     "test",
     -9
    ],
    [
     "add",
     -8
    ],
    [
     "cmp",
     -6
    ],
    [
     "je",
     -5
    ],
    [
     "jmp",
     -5
    ],
    [
     "jne",
     -5
    ],
    [
     "pop",
     -4
    ],
    [
     "jb",
     -3
    ],
    [
     "xor",
     -3
    ],
    [
     "inc",
     -2
    ],
    [
     "jns",
     -2
    ],
    [
     "dec",
     -1
    ],
    [
     "jbe",
     -1
    ],
    [
     "nop",
     -1
    ],
    [
     "or",
     -1
    ],
    [
     "ret",
     -1
    ]
   ]
  },
  "0x1500eb20": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -55
    ],
    [
     "push",
     -19
    ],
    [
     "cmp",
     -17
    ],
    [
     "lea",
     -15
    ],
    [
     "call",
     -14
    ],
    [
     "jne",
     -12
    ],
    [
     "inc",
     -10
    ],
    [
     "add",
     -9
    ],
    [
     "test",
     -9
    ],
    [
     "and",
     -8
    ],
    [
     "je",
     -8
    ],
    [
     "xor",
     -8
    ],
    [
     "movzx",
     -7
    ],
    [
     "pop",
     -6
    ],
    [
     "shr",
     -6
    ],
    [
     "sbb",
     -5
    ],
    [
     "sub",
     -4
    ],
    [
     "jmp",
     -3
    ],
    [
     "neg",
     -3
    ],
    [
     "ret",
     -3
    ],
    [
     "dec",
     -2
    ],
    [
     "jae",
     -2
    ],
    [
     "jb",
     -1
    ],
    [
     "jl",
     -1
    ],
    [
     "jle",
     -1
    ],
    [
     "movdqu",
     -1
    ],
    [
     "movq",
     -1
    ],
    [
     "nop",
     -1
    ],
    [
     "or",
     -1
    ],
    [
     "shl",
     -1
    ],
    [
     "xorps",
     -1
    ]
   ]
  },
  "0x15011a20": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -36
    ],
    [
     "push",
     -16
    ],
    [
     "call",
     -13
    ],
    [
     "test",
     -10
    ],
    [
     "lea",
     -9
    ],
    [
     "pop",
     -8
    ],
    [
     "je",
     -7
    ],
    [
     "xor",
     -7
    ],
    [
     "cmp",
     -6
    ],
    [
     "add",
     -5
    ],
    [
     "jne",
     -5
    ],
    [
     "jmp",
     -4
    ],
    [
     "dec",
     -2
    ],
    [
     "jae",
     -2
    ],
    [
     "ret",
     -2
    ],
    [
     "sub",
     -2
    ],
    [
     "cmovle",
     -1
    ],
    [
     "inc",
     -1
    ],
    [
     "jge",
     -1
    ]
   ]
  },
  "0x15015f40": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -28
    ],
    [
     "call",
     -7
    ],
    [
     "lea",
     -6
    ],
    [
     "pop",
     -6
    ],
    [
     "push",
     -5
    ],
    [
     "xor",
     -3
    ],
    [
     "ret",
     -2
    ],
    [
     "test",
     -2
    ],
    [
     "cmove",
     -1
    ],
    [
     "cmp",
     -1
    ],
    [
     "je",
     -1
    ],
    [
     "jne",
     -1
    ]
   ]
  },
  "0x15016030": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -28
    ],
    [
     "call",
     -7
    ],
    [
     "lea",
     -6
    ],
    [
     "pop",
     -6
    ],
    [
     "push",
     -4
    ],
    [
     "xor",
     -3
    ],
    [
     "ret",
     -2
    ],
    [
     "test",
     -2
    ],
    [
     "cmove",
     -1
    ],
    [
     "cmp",
     -1
    ],
    [
     "je",
     -1
    ],
    [
     "jne",
     -1
    ]
   ]
  },
  "0x1501c790": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -184
    ],
    [
     "mov",
     -135
    ],
    [
     "call",
     -93
    ],
    [
     "lea",
     -74
    ],
    [
     "je",
     -28
    ],
    [
     "test",
     -25
    ],
    [
     "cmp",
     -24
    ],
    [
     "add",
     -23
    ],
    [
     "jmp",
     -15
    ],
    [
     "xor",
     -14
    ],
    [
     "sub",
     -10
    ],
    [
     "jne",
     -9
    ],
    [
     "pop",
     -8
    ],
    [
     "cmovne",
     -4
    ],
    [
     "retf",
     -4
    ],
    [
     "ret",
     -3
    ],
    [
     "cmove",
     -2
    ],
    [
     "dec",
     -2
    ],
    [
     "jle",
     -2
    ],
    [
     "movzx",
     -2
    ],
    [
     "or",
     -2
    ],
    [
     "and",
     -1
    ],
    [
     "inc",
     -1
    ],
    [
     "ja",
     -1
    ],
    [
     "jg",
     -1
    ],
    [
     "jns",
     -1
    ],
    [
     "nop",
     -1
    ],
    [
     "sete",
     -1
    ]
   ]
  },
  "0x15023ca0": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -56
    ],
    [
     "mov",
     -44
    ],
    [
     "call",
     -28
    ],
    [
     "test",
     -15
    ],
    [
     "je",
     -11
    ],
    [
     "lea",
     -10
    ],
    [
     "jne",
     -7
    ],
    [
     "cmp",
     -5
    ],
    [
     "jmp",
     -5
    ],
    [
     "pop",
     -4
    ],
    [
     "add",
     -3
    ],
    [
     "sub",
     -3
    ],
    [
     "inc",
     -2
    ],
    [
     "jae",
     -2
    ],
    [
     "xor",
     -2
    ],
    [
     "ret",
     -1
    ]
   ]
  },
  "0x15025ef0": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -50
    ],
    [
     "push",
     -21
    ],
    [
     "call",
     -14
    ],
    [
     "jmp",
     -11
    ],
    [
     "pop",
     -10
    ],
    [
     "add",
     -8
    ],
    [
     "sub",
     -6
    ],
    [
     "test",
     -6
    ],
    [
     "xor",
     -6
    ],
    [
     "cmp",
     -5
    ],
    [
     "je",
     -5
    ],
    [
     "lea",
     -5
    ],
    [
     "dec",
     -4
    ],
    [
     "jle",
     -3
    ],
    [
     "ret",
     -3
    ],
    [
     "jne",
     -2
    ],
    [
     "pushal",
     -2
    ],
    [
     "aaa",
     -1
    ],
    [
     "adc",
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
     "jg",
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
     "not",
     -1
    ]
   ]
  }
 },
 "NEWT9_R313": {
  "0x15008ed0": {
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
  "0x1500eb20": {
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
  "0x15011a20": {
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
  "0x15015f40": {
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
  "0x15016030": {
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
  "0x1501c790": {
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
  "0x15023ca0": {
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
  "0x15025ef0": {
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
  }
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
 "ORDER8": [
  "0x15008ed0",
  "0x15009680",
  "0x1500eb20",
  "0x15011a20",
  "0x150148f0",
  "0x15014980",
  "0x15015f40",
  "0x15016030",
  "0x1501c790",
  "0x15023ca0",
  "0x15025ef0",
  "0x1502a130",
  "0x1503f260"
 ],
 "ORDER9": [
  "0x15008ed0",
  "0x1500eb20",
  "0x15011a20",
  "0x15015f40",
  "0x15016030",
  "0x1501c790",
  "0x15023ca0",
  "0x15025ef0"
 ],
 "ORDID": {
  "0x15008ed0": [],
  "0x1500eb20": [],
  "0x15011a20": [],
  "0x15015f40": [],
  "0x15016030": [],
  "0x1501c790": [
   461
  ],
  "0x15023ca0": [],
  "0x15025ef0": [
   191
  ]
 },
 "ORD_JOIN": {
  "0x1501c790": {
   "e0006_name": "",
   "e0033_name": "",
   "e0033_ord": 461,
   "e0033_va": 352438160,
   "live": [
    461
   ]
  },
  "0x15025ef0": {
   "e0006_name": "?SetFilePointer@SFile@@SGKPAV1@JPAJK@Z",
   "e0033_name": "?SetFilePointer@SFile@@SGKPAV1@JPAJK@Z",
   "e0033_ord": 191,
   "e0033_va": 352476912,
   "live": [
    191
   ]
  }
 },
 "SEQ9_TARGETS": [
  "0x15008ed0",
  "0x1500eb20",
  "0x15011a20",
  "0x15015f40",
  "0x15016030",
  "0x1501c790",
  "0x15023ca0",
  "0x15025ef0"
 ],
 "SEQ_FULL": {
  "0x15008ed0": [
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
    "b818050100",
    "mov",
    "eax, 0x10518"
   ],
   [
    8,
    "e823600300",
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
    "53",
    "push",
    "ebx"
   ],
   [
    24,
    "56",
    "push",
    "esi"
   ],
   [
    25,
    "57",
    "push",
    "edi"
   ],
   [
    26,
    "8b7d08",
    "mov",
    "edi, dword ptr [ebp + 8]"
   ],
   [
    29,
    "8bf2",
    "mov",
    "esi, edx"
   ],
   [
    31,
    "898df0fafeff",
    "mov",
    "dword ptr [ebp - 0x10510], ecx"
   ],
   [
    37,
    "8bd7",
    "mov",
    "edx, edi"
   ],
   [
    39,
    "6830190415",
    "push",
    "0x15041930"
   ],
   [
    44,
    "8bce",
    "mov",
    "ecx, esi"
   ],
   [
    46,
    "e8dd020000",
    "call",
    "0x150091e0"
   ],
   [
    51,
    "ff1504110415",
    "call",
    "dword ptr [0x15041104]"
   ],
   [
    57,
    "8bd8",
    "mov",
    "ebx, eax"
   ],
   [
    59,
    "b984ba0415",
    "mov",
    "ecx, 0x1504ba84"
   ],
   [
    64,
    "899de8fafeff",
    "mov",
    "dword ptr [ebp - 0x10518], ebx"
   ],
   [
    70,
    "e8a5f1ffff",
    "call",
    "0x150080c0"
   ],
   [
    75,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    77,
    "7511",
    "jne",
    "0x15008f30"
   ],
   [
    79,
    "ff1518110415",
    "call",
    "dword ptr [0x15041118]"
   ],
   [
    85,
    "50",
    "push",
    "eax"
   ],
   [
    86,
    "6850190415",
    "push",
    "0x15041950"
   ],
   [
    91,
    "e945020000",
    "jmp",
    "0x15009175"
   ],
   [
    96,
    "ff15a0ba0415",
    "call",
    "dword ptr [0x1504baa0]"
   ],
   [
    102,
    "83c814",
    "or",
    "eax, 0x14"
   ],
   [
    105,
    "50",
    "push",
    "eax"
   ],
   [
    106,
    "ff15b0ba0415",
    "call",
    "dword ptr [0x1504bab0]"
   ],
   [
    112,
    "6804010000",
    "push",
    "0x104"
   ],
   [
    117,
    "8d85f8feffff",
    "lea",
    "eax, [ebp - 0x108]"
   ],
   [
    123,
    "c685f8feffff00",
    "mov",
    "byte ptr [ebp - 0x108], 0"
   ],
   [
    130,
    "50",
    "push",
    "eax"
   ],
   [
    131,
    "6a00",
    "push",
    "0"
   ],
   [
    133,
    "ff1540110415",
    "call",
    "dword ptr [0x15041140]"
   ],
   [
    139,
    "b25c",
    "mov",
    "dl, 0x5c"
   ],
   [
    141,
    "8d8df8feffff",
    "lea",
    "ecx, [ebp - 0x108]"
   ],
   [
    147,
    "e8a8160300",
    "call",
    "0x1503a610"
   ],
   [
    152,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    154,
    "7403",
    "je",
    "0x15008f6f"
   ],
   [
    156,
    "c60000",
    "mov",
    "byte ptr [eax], 0"
   ],
   [
    159,
    "6a01",
    "push",
    "1"
   ],
   [
    161,
    "8d85f8feffff",
    "lea",
    "eax, [ebp - 0x108]"
   ],
   [
    167,
    "50",
    "push",
    "eax"
   ],
   [
    168,
    "53",
    "push",
    "ebx"
   ],
   [
    169,
    "ff15a8ba0415",
    "call",
    "dword ptr [0x1504baa8]"
   ],
   [
    175,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    177,
    "7511",
    "jne",
    "0x15008f94"
   ],
   [
    179,
    "ff1518110415",
    "call",
    "dword ptr [0x15041118]"
   ],
   [
    185,
    "50",
    "push",
    "eax"
   ],
   [
    186,
    "687c190415",
    "push",
    "0x1504197c"
   ],
   [
    191,
    "e9e1010000",
    "jmp",
    "0x15009175"
   ],
   [
    196,
    "8b85f0fafeff",
    "mov",
    "eax, dword ptr [ebp - 0x10510]"
   ],
   [
    202,
    "a900000200",
    "test",
    "eax, 0x20000"
   ],
   [
    207,
    "0f84fd000000",
    "je",
    "0x150090a2"
   ],
   [
    213,
    "ff1510110415",
    "call",
    "dword ptr [0x15041110]"
   ],
   [
    219,
    "68a4000000",
    "push",
    "0xa4"
   ],
   [
    224,
    "8985ecfafeff",
    "mov",
    "dword ptr [ebp - 0x10514], eax"
   ],
   [
    230,
    "8d8558ffffff",
    "lea",
    "eax, [ebp - 0xa8]"
   ],
   [
    236,
    "6a00",
    "push",
    "0"
   ],
   [
    238,
    "50",
    "push",
    "eax"
   ],
   [
    239,
    "e8105c0300",
    "call",
    "0x1503ebd4"
   ],
   [
    244,
    "8b4510",
    "mov",
    "eax, dword ptr [ebp + 0x10]"
   ],
   [
    247,
    "83c40c",
    "add",
    "esp, 0xc"
   ],
   [
    250,
    "8b4d0c",
    "mov",
    "ecx, dword ptr [ebp + 0xc]"
   ],
   [
    253,
    "33db",
    "xor",
    "ebx, ebx"
   ],
   [
    255,
    "898570ffffff",
    "mov",
    "dword ptr [ebp - 0x90], eax"
   ],
   [
    261,
    "8b4514",
    "mov",
    "eax, dword ptr [ebp + 0x14]"
   ],
   [
    264,
    "898d58ffffff",
    "mov",
    "dword ptr [ebp - 0xa8], ecx"
   ],
   [
    270,
    "c78560ffffff03000000",
    "mov",
    "dword ptr [ebp - 0xa0], 3"
   ],
   [
    280,
    "c78578ffffff03000000",
    "mov",
    "dword ptr [ebp - 0x88], 3"
   ],
   [
    290,
    "89857cffffff",
    "mov",
    "dword ptr [ebp - 0x84], eax"
   ],
   [
    296,
    "c7458403000000",
    "mov",
    "dword ptr [ebp - 0x7c], 3"
   ],
   [
    303,
    "90",
    "nop",
    ""
   ],
   [
    304,
    "6a00",
    "push",
    "0"
   ],
   [
    306,
    "ff3598ba0415",
    "push",
    "dword ptr [0x1504ba98]"
   ],
   [
    312,
    "8d8558ffffff",
    "lea",
    "eax, [ebp - 0xa8]"
   ],
   [
    318,
    "ff3590ba0415",
    "push",
    "dword ptr [0x1504ba90]"
   ],
   [
    324,
    "6a00",
    "push",
    "0"
   ],
   [
    326,
    "6a00",
    "push",
    "0"
   ],
   [
    328,
    "50",
    "push",
    "eax"
   ],
   [
    329,
    "ffb5ecfafeff",
    "push",
    "dword ptr [ebp - 0x10514]"
   ],
   [
    335,
    "ffb5e8fafeff",
    "push",
    "dword ptr [ebp - 0x10518]"
   ],
   [
    341,
    "684c010000",
    "push",
    "0x14c"
   ],
   [
    346,
    "ff158cba0415",
    "call",
    "dword ptr [0x1504ba8c]"
   ],
   [
    352,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    354,
    "744a",
    "je",
    "0x1500907e"
   ],
   [
    356,
    "83bd58ffffff00",
    "cmp",
    "dword ptr [ebp - 0xa8], 0"
   ],
   [
    363,
    "7519",
    "jne",
    "0x15009056"
   ],
   [
    365,
    "8b85f0fafeff",
    "mov",
    "eax, dword ptr [ebp - 0x10510]"
   ],
   [
    371,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    373,
    "792f",
    "jns",
    "0x15009076"
   ],
   [
    375,
    "6a00",
    "push",
    "0"
   ],
   [
    377,
    "68e0190415",
    "push",
    "0x150419e0"
   ],
   [
    382,
    "57",
    "push",
    "edi"
   ],
   [
    383,
    "ffd6",
    "call",
    "esi"
   ],
   [
    385,
    "83c40c",
    "add",
    "esp, 0xc"
   ],
   [
    388,
    "eb1a",
    "jmp",
    "0x15009070"
   ],
   [
    390,
    "3b5d18",
    "cmp",
    "ebx, dword ptr [ebp + 0x18]"
   ],
   [
    393,
    "7215",
    "jb",
    "0x15009070"
   ],
   [
    395,
    "8b8df0fafeff",
    "mov",
    "ecx, dword ptr [ebp - 0x10510]"
   ],
   [
    401,
    "8d8558ffffff",
    "lea",
    "eax, [ebp - 0xa8]"
   ],
   [
    407,
    "50",
    "push",
    "eax"
   ],
   [
    408,
    "57",
    "push",
    "edi"
   ],
   [
    409,
    "8bd6",
    "mov",
    "edx, esi"
   ],
   [
    411,
    "e8f0fcffff",
    "call",
    "0x15008d60"
   ],
   [
    416,
    "8b85f0fafeff",
    "mov",
    "eax, dword ptr [ebp - 0x10510]"
   ],
   [
    422,
    "43",
    "inc",
    "ebx"
   ],
   [
    423,
    "83fb64",
    "cmp",
    "ebx, 0x64"
   ],
   [
    426,
    "7284",
    "jb",
    "0x15009000"
   ],
   [
    428,
    "eb24",
    "jmp",
    "0x150090a2"
   ],
   [
    430,
    "ff1518110415",
    "call",
    "dword ptr [0x15041118]"
   ],
   [
    436,
    "8bc8",
    "mov",
    "ecx, eax"
   ],
   [
    438,
    "8b85f0fafeff",
    "mov",
    "eax, dword ptr [ebp - 0x10510]"
   ],
   [
    444,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    446,
    "7912",
    "jns",
    "0x150090a2"
   ],
   [
    448,
    "51",
    "push",
    "ecx"
   ],
   [
    449,
    "68b4190415",
    "push",
    "0x150419b4"
   ],
   [
    454,
    "57",
    "push",
    "edi"
   ],
   [
    455,
    "ffd6",
    "call",
    "esi"
   ],
   [
    457,
    "8b85f0fafeff",
    "mov",
    "eax, dword ptr [ebp - 0x10510]"
   ],
   [
    463,
    "83c40c",
    "add",
    "esp, 0xc"
   ],
   [
    466,
    "a900004000",
    "test",
    "eax, 0x400000"
   ],
   [
    471,
    "0f84ce000000",
    "je",
    "0x1500917b"
   ],
   [
    477,
    "6812160415",
    "push",
    "0x15041612"
   ],
   [
    482,
    "57",
    "push",
    "edi"
   ],
   [
    483,
    "ffd6",
    "call",
    "esi"
   ],
   [
    485,
    "83c408",
    "add",
    "esp, 8"
   ],
   [
    488,
    "8bd7",
    "mov",
    "edx, edi"
   ],
   [
    490,
    "8bce",
    "mov",
    "ecx, esi"
   ],
   [
    492,
    "68201a0415",
    "push",
    "0x15041a20"
   ],
   [
    497,
    "e81a010000",
    "call",
    "0x150091e0"
   ],
   [
    502,
    "8d85f4fafeff",
    "lea",
    "eax, [ebp - 0x1050c]"
   ],
   [
    508,
    "c785f4fafeff00000000",
    "mov",
    "dword ptr [ebp - 0x1050c], 0"
   ],
   [
    518,
    "50",
    "push",
    "eax"
   ],
   [
    519,
    "68008b0015",
    "push",
    "0x15008b00"
   ],
   [
    524,
    "ff1504110415",
    "call",
    "dword ptr [0x15041104]"
   ],
   [
    530,
    "50",
    "push",
    "eax"
   ],
   [
    531,
    "ff15b4ba0415",
    "call",
    "dword ptr [0x1504bab4]"
   ],
   [
    537,
    "6890980015",
    "push",
    "0x15009890"
   ],
   [
    542,
    "6804010000",
    "push",
    "0x104"
   ],
   [
    547,
    "ffb5f4fafeff",
    "push",
    "dword ptr [ebp - 0x1050c]"
   ],
   [
    553,
    "8985e8fafeff",
    "mov",
    "dword ptr [ebp - 0x10518], eax"
   ],
   [
    559,
    "8d85f8fafeff",
    "lea",
    "eax, [ebp - 0x10508]"
   ],
   [
    565,
    "50",
    "push",
    "eax"
   ],
   [
    566,
    "ff15d8120415",
    "call",
    "dword ptr [0x150412d8]"
   ],
   [
    572,
    "83c410",
    "add",
    "esp, 0x10"
   ],
   [
    575,
    "c785ecfafeff00000000",
    "mov",
    "dword ptr [ebp - 0x10514], 0"
   ],
   [
    585,
    "83bdf4fafeff00",
    "cmp",
    "dword ptr [ebp - 0x1050c], 0"
   ],
   [
    592,
    "763e",
    "jbe",
    "0x15009160"
   ],
   [
    594,
    "8d9df8fafeff",
    "lea",
    "ebx, [ebp - 0x10508]"
   ],
   [
    600,
    "eb06",
    "jmp",
    "0x15009130"
   ],
   [
    602,
    "8d9b00000000",
    "lea",
    "ebx, [ebx]"
   ],
   [
    608,
    "8b8df0fafeff",
    "mov",
    "ecx, dword ptr [ebp - 0x10510]"
   ],
   [
    614,
    "8bd6",
    "mov",
    "edx, esi"
   ],
   [
    616,
    "53",
    "push",
    "ebx"
   ],
   [
    617,
    "ffb300010000",
    "push",
    "dword ptr [ebx + 0x100]"
   ],
   [
    623,
    "57",
    "push",
    "edi"
   ],
   [
    624,
    "e81b040000",
    "call",
    "0x15009560"
   ],
   [
    629,
    "8b85ecfafeff",
    "mov",
    "eax, dword ptr [ebp - 0x10514]"
   ],
   [
    635,
    "81c304010000",
    "add",
    "ebx, 0x104"
   ],
   [
    641,
    "40",
    "inc",
    "eax"
   ],
   [
    642,
    "8985ecfafeff",
    "mov",
    "dword ptr [ebp - 0x10514], eax"
   ],
   [
    648,
    "3b85f4fafeff",
    "cmp",
    "eax, dword ptr [ebp - 0x1050c]"
   ],
   [
    654,
    "72d0",
    "jb",
    "0x15009130"
   ],
   [
    656,
    "83bde8fafeff00",
    "cmp",
    "dword ptr [ebp - 0x10518], 0"
   ],
   [
    663,
    "7512",
    "jne",
    "0x1500917b"
   ],
   [
    665,
    "ff1518110415",
    "call",
    "dword ptr [0x15041118]"
   ],
   [
    671,
    "50",
    "push",
    "eax"
   ],
   [
    672,
    "68301a0415",
    "push",
    "0x15041a30"
   ],
   [
    677,
    "57",
    "push",
    "edi"
   ],
   [
    678,
    "ffd6",
    "call",
    "esi"
   ],
   [
    680,
    "83c40c",
    "add",
    "esp, 0xc"
   ],
   [
    683,
    "ff0d88ba0415",
    "dec",
    "dword ptr [0x1504ba88]"
   ],
   [
    689,
    "753b",
    "jne",
    "0x150091be"
   ],
   [
    691,
    "68c0ba0415",
    "push",
    "0x1504bac0"
   ],
   [
    696,
    "ff1520110415",
    "call",
    "dword ptr [0x15041120]"
   ],
   [
    702,
    "a184ba0415",
    "mov",
    "eax, dword ptr [0x1504ba84]"
   ],
   [
    707,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    709,
    "7411",
    "je",
    "0x150091a8"
   ],
   [
    711,
    "50",
    "push",
    "eax"
   ],
   [
    712,
    "ff15f8100415",
    "call",
    "dword ptr [0x150410f8]"
   ],
   [
    718,
    "c70584ba041500000000",
    "mov",
    "dword ptr [0x1504ba84], 0"
   ],
   [
    728,
    "68c0ba0415",
    "push",
    "0x1504bac0"
   ],
   [
    733,
    "ff1524110415",
    "call",
    "dword ptr [0x15041124]"
   ],
   [
    739,
    "68c0ba0415",
    "push",
    "0x1504bac0"
   ],
   [
    744,
    "ff1528110415",
    "call",
    "dword ptr [0x15041128]"
   ],
   [
    750,
    "6812160415",
    "push",
    "0x15041612"
   ],
   [
    755,
    "57",
    "push",
    "edi"
   ],
   [
    756,
    "ffd6",
    "call",
    "esi"
   ],
   [
    758,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    761,
    "83c408",
    "add",
    "esp, 8"
   ],
   [
    764,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    766,
    "5f",
    "pop",
    "edi"
   ],
   [
    767,
    "5e",
    "pop",
    "esi"
   ],
   [
    768,
    "5b",
    "pop",
    "ebx"
   ],
   [
    769,
    "e8125d0300",
    "call",
    "0x1503eee8"
   ],
   [
    774,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    776,
    "5d",
    "pop",
    "ebp"
   ],
   [
    777,
    "c21400",
    "ret",
    "0x14"
   ]
  ],
  "0x1500eb20": [
   [
    0,
    "b9e0ba0415",
    "mov",
    "ecx, 0x1504bae0"
   ],
   [
    5,
    "e8d6fdffff",
    "call",
    "0x1500e900"
   ],
   [
    10,
    "b801000000",
    "mov",
    "eax, 1"
   ],
   [
    15,
    "c3",
    "ret",
    ""
   ],
   [
    16,
    "55",
    "push",
    "ebp"
   ],
   [
    17,
    "8bec",
    "mov",
    "ebp, esp"
   ],
   [
    19,
    "83ec48",
    "sub",
    "esp, 0x48"
   ],
   [
    22,
    "a100970415",
    "mov",
    "eax, dword ptr [0x15049700]"
   ],
   [
    27,
    "33c5",
    "xor",
    "eax, ebp"
   ],
   [
    29,
    "8945fc",
    "mov",
    "dword ptr [ebp - 4], eax"
   ],
   [
    32,
    "8b450c",
    "mov",
    "eax, dword ptr [ebp + 0xc]"
   ],
   [
    35,
    "8945b8",
    "mov",
    "dword ptr [ebp - 0x48], eax"
   ],
   [
    38,
    "f7d8",
    "neg",
    "eax"
   ],
   [
    40,
    "53",
    "push",
    "ebx"
   ],
   [
    41,
    "8b5d08",
    "mov",
    "ebx, dword ptr [ebp + 8]"
   ],
   [
    44,
    "1bc9",
    "sbb",
    "ecx, ecx"
   ],
   [
    46,
    "8bc3",
    "mov",
    "eax, ebx"
   ],
   [
    48,
    "f7d8",
    "neg",
    "eax"
   ],
   [
    50,
    "1bc0",
    "sbb",
    "eax, eax"
   ],
   [
    52,
    "23c8",
    "and",
    "ecx, eax"
   ],
   [
    54,
    "8b4510",
    "mov",
    "eax, dword ptr [ebp + 0x10]"
   ],
   [
    57,
    "f7d8",
    "neg",
    "eax"
   ],
   [
    59,
    "1bc0",
    "sbb",
    "eax, eax"
   ],
   [
    61,
    "85c8",
    "test",
    "eax, ecx"
   ],
   [
    63,
    "751a",
    "jne",
    "0x1500eb7b"
   ],
   [
    65,
    "6a57",
    "push",
    "0x57"
   ],
   [
    67,
    "e808ec0000",
    "call",
    "0x1501d770"
   ],
   [
    72,
    "33c0",
    "xor",
    "eax, eax"
   ],
   [
    74,
    "5b",
    "pop",
    "ebx"
   ],
   [
    75,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    78,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    80,
    "e873030300",
    "call",
    "0x1503eee8"
   ],
   [
    85,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    87,
    "5d",
    "pop",
    "ebp"
   ],
   [
    88,
    "c21000",
    "ret",
    "0x10"
   ],
   [
    91,
    "b9e0ba0415",
    "mov",
    "ecx, 0x1504bae0"
   ],
   [
    96,
    "e8dbfeffff",
    "call",
    "0x1500ea60"
   ],
   [
    101,
    "837d1400",
    "cmp",
    "dword ptr [ebp + 0x14], 0"
   ],
   [
    105,
    "741a",
    "je",
    "0x1500eba5"
   ],
   [
    107,
    "83fb42",
    "cmp",
    "ebx, 0x42"
   ],
   [
    110,
    "7410",
    "je",
    "0x1500eba0"
   ],
   [
    112,
    "81fb01000f00",
    "cmp",
    "ebx, 0xf0001"
   ],
   [
    118,
    "7408",
    "je",
    "0x1500eba0"
   ],
   [
    120,
    "81fb6200ff00",
    "cmp",
    "ebx, 0xff0062"
   ],
   [
    126,
    "7505",
    "jne",
    "0x1500eba5"
   ],
   [
    128,
    "bb2100f000",
    "mov",
    "ebx, 0xf00021"
   ],
   [
    133,
    "8bc3",
    "mov",
    "eax, ebx"
   ],
   [
    135,
    "8bcb",
    "mov",
    "ecx, ebx"
   ],
   [
    137,
    "83e003",
    "and",
    "eax, 3"
   ],
   [
    140,
    "c1e902",
    "shr",
    "ecx, 2"
   ],
   [
    143,
    "83e107",
    "and",
    "ecx, 7"
   ],
   [
    146,
    "c1e104",
    "shl",
    "ecx, 4"
   ],
   [
    149,
    "6a10",
    "push",
    "0x10"
   ],
   [
    151,
    "8d80a01e0415",
    "lea",
    "eax, [eax + 0x15041ea0]"
   ],
   [
    157,
    "03c1",
    "add",
    "eax, ecx"
   ],
   [
    159,
    "50",
    "push",
    "eax"
   ],
   [
    160,
    "8d45dc",
    "lea",
    "eax, [ebp - 0x24]"
   ],
   [
    163,
    "50",
    "push",
    "eax"
   ],
   [
    164,
    "e8f7ba0200",
    "call",
    "0x1503a6c0"
   ],
   [
    169,
    "8bcb",
    "mov",
    "ecx, ebx"
   ],
   [
    171,
    "c645f100",
    "mov",
    "byte ptr [ebp - 0xf], 0"
   ],
   [
    175,
    "c1e906",
    "shr",
    "ecx, 6"
   ],
   [
    178,
    "8bc1",
    "mov",
    "eax, ecx"
   ],
   [
    180,
    "c1e902",
    "shr",
    "ecx, 2"
   ],
   [
    183,
    "83e003",
    "and",
    "eax, 3"
   ],
   [
    186,
    "0fb680981e0415",
    "movzx",
    "eax, byte ptr [eax + 0x15041e98]"
   ],
   [
    193,
    "8845ec",
    "mov",
    "byte ptr [ebp - 0x14], al"
   ],
   [
    196,
    "8bc1",
    "mov",
    "eax, ecx"
   ],
   [
    198,
    "83e003",
    "and",
    "eax, 3"
   ],
   [
    201,
    "c1e902",
    "shr",
    "ecx, 2"
   ],
   [
    204,
    "0fb680981e0415",
    "movzx",
    "eax, byte ptr [eax + 0x15041e98]"
   ],
   [
    211,
    "8845ed",
    "mov",
    "byte ptr [ebp - 0x13], al"
   ],
   [
    214,
    "8bc1",
    "mov",
    "eax, ecx"
   ],
   [
    216,
    "83e003",
    "and",
    "eax, 3"
   ],
   [
    219,
    "c1e902",
    "shr",
    "ecx, 2"
   ],
   [
    222,
    "0fb680981e0415",
    "movzx",
    "eax, byte ptr [eax + 0x15041e98]"
   ],
   [
    229,
    "8845ee",
    "mov",
    "byte ptr [ebp - 0x12], al"
   ],
   [
    232,
    "8bc1",
    "mov",
    "eax, ecx"
   ],
   [
    234,
    "83e003",
    "and",
    "eax, 3"
   ],
   [
    237,
    "c1e902",
    "shr",
    "ecx, 2"
   ],
   [
    240,
    "83e103",
    "and",
    "ecx, 3"
   ],
   [
    243,
    "0fb680981e0415",
    "movzx",
    "eax, byte ptr [eax + 0x15041e98]"
   ],
   [
    250,
    "8845ef",
    "mov",
    "byte ptr [ebp - 0x11], al"
   ],
   [
    253,
    "0fb681981e0415",
    "movzx",
    "eax, byte ptr [ecx + 0x15041e98]"
   ],
   [
    260,
    "8845f0",
    "mov",
    "byte ptr [ebp - 0x10], al"
   ],
   [
    263,
    "f6c320",
    "test",
    "bl, 0x20"
   ],
   [
    266,
    "7410",
    "je",
    "0x1500ec3c"
   ],
   [
    268,
    "6a10",
    "push",
    "0x10"
   ],
   [
    270,
    "68201f0415",
    "push",
    "0x15041f20"
   ],
   [
    275,
    "8d45ec",
    "lea",
    "eax, [ebp - 0x14]"
   ],
   [
    278,
    "50",
    "push",
    "eax"
   ],
   [
    279,
    "e824c00200",
    "call",
    "0x1503ac60"
   ],
   [
    284,
    "56",
    "push",
    "esi"
   ],
   [
    285,
    "57",
    "push",
    "edi"
   ],
   [
    286,
    "8d45ec",
    "lea",
    "eax, [ebp - 0x14]"
   ],
   [
    289,
    "50",
    "push",
    "eax"
   ],
   [
    290,
    "e809bf0200",
    "call",
    "0x1503ab50"
   ],
   [
    295,
    "83f802",
    "cmp",
    "eax, 2"
   ],
   [
    298,
    "7267",
    "jb",
    "0x1500ecb3"
   ],
   [
    300,
    "8d7dec",
    "lea",
    "edi, [ebp - 0x14]"
   ],
   [
    303,
    "83ef02",
    "sub",
    "edi, 2"
   ],
   [
    306,
    "8d45ec",
    "lea",
    "eax, [ebp - 0x14]"
   ],
   [
    309,
    "be241f0415",
    "mov",
    "esi, 0x15041f24"
   ],
   [
    314,
    "50",
    "push",
    "eax"
   ],
   [
    315,
    "e8f0be0200",
    "call",
    "0x1503ab50"
   ],
   [
    320,
    "03c7",
    "add",
    "eax, edi"
   ],
   [
    322,
    "8a08",
    "mov",
    "cl, byte ptr [eax]"
   ],
   [
    324,
    "3a0e",
    "cmp",
    "cl, byte ptr [esi]"
   ],
   [
    326,
    "751a",
    "jne",
    "0x1500ec82"
   ],
   [
    328,
    "84c9",
    "test",
    "cl, cl"
   ],
   [
    330,
    "7412",
    "je",
    "0x1500ec7e"
   ],
   [
    332,
    "8a4801",
    "mov",
    "cl, byte ptr [eax + 1]"
   ],
   [
    335,
    "3a4e01",
    "cmp",
    "cl, byte ptr [esi + 1]"
   ],
   [
    338,
    "750e",
    "jne",
    "0x1500ec82"
   ],
   [
    340,
    "83c002",
    "add",
    "eax, 2"
   ],
   [
    343,
    "83c602",
    "add",
    "esi, 2"
   ],
   [
    346,
    "84c9",
    "test",
    "cl, cl"
   ],
   [
    348,
    "75e4",
    "jne",
    "0x1500ec62"
   ],
   [
    350,
    "33c0",
    "xor",
    "eax, eax"
   ],
   [
    352,
    "eb05",
    "jmp",
    "0x1500ec87"
   ],
   [
    354,
    "1bc0",
    "sbb",
    "eax, eax"
   ],
   [
    356,
    "83c801",
    "or",
    "eax, 1"
   ],
   [
    359,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    361,
    "7528",
    "jne",
    "0x1500ecb3"
   ],
   [
    363,
    "8d45ec",
    "lea",
    "eax, [ebp - 0x14]"
   ],
   [
    366,
    "50",
    "push",
    "eax"
   ],
   [
    367,
    "e8bcbe0200",
    "call",
    "0x1503ab50"
   ],
   [
    372,
    "83c0fe",
    "add",
    "eax, -2"
   ],
   [
    375,
    "83f810",
    "cmp",
    "eax, 0x10"
   ],
   [
    378,
    "0f8311010000",
    "jae",
    "0x1500edb1"
   ],
   [
    384,
    "c64405ec00",
    "mov",
    "byte ptr [ebp + eax - 0x14], 0"
   ],
   [
    389,
    "8d45ec",
    "lea",
    "eax, [ebp - 0x14]"
   ],
   [
    392,
    "50",
    "push",
    "eax"
   ],
   [
    393,
    "e8a2be0200",
    "call",
    "0x1503ab50"
   ],
   [
    398,
    "83f802",
    "cmp",
    "eax, 2"
   ],
   [
    401,
    "739f",
    "jae",
    "0x1500ec52"
   ],
   [
    403,
    "8a45ec",
    "mov",
    "al, byte ptr [ebp - 0x14]"
   ],
   [
    406,
    "8d4dec",
    "lea",
    "ecx, [ebp - 0x14]"
   ],
   [
    409,
    "33ff",
    "xor",
    "edi, edi"
   ],
   [
    411,
    "84c0",
    "test",
    "al, al"
   ],
   [
    413,
    "740e",
    "je",
    "0x1500eccd"
   ],
   [
    415,
    "90",
    "nop",
    ""
   ],
   [
    416,
    "3c7e",
    "cmp",
    "al, 0x7e"
   ],
   [
    418,
    "7401",
    "je",
    "0x1500ecc5"
   ],
   [
    420,
    "47",
    "inc",
    "edi"
   ],
   [
    421,
    "8a4101",
    "mov",
    "al, byte ptr [ecx + 1]"
   ],
   [
    424,
    "41",
    "inc",
    "ecx"
   ],
   [
    425,
    "84c0",
    "test",
    "al, al"
   ],
   [
    427,
    "75f3",
    "jne",
    "0x1500ecc0"
   ],
   [
    429,
    "47",
    "inc",
    "edi"
   ],
   [
    430,
    "33c9",
    "xor",
    "ecx, ecx"
   ],
   [
    432,
    "85ff",
    "test",
    "edi, edi"
   ],
   [
    434,
    "7e0e",
    "jle",
    "0x1500ece2"
   ],
   [
    436,
    "8a440ddc",
    "mov",
    "al, byte ptr [ebp + ecx - 0x24]"
   ],
   [
    440,
    "41",
    "inc",
    "ecx"
   ],
   [
    441,
    "3c41",
    "cmp",
    "al, 0x41"
   ],
   [
    443,
    "7501",
    "jne",
    "0x1500ecde"
   ],
   [
    445,
    "47",
    "inc",
    "edi"
   ],
   [
    446,
    "3bcf",
    "cmp",
    "ecx, edi"
   ],
   [
    448,
    "7cf2",
    "jl",
    "0x1500ecd4"
   ],
   [
    450,
    "a1281f0415",
    "mov",
    "eax, dword ptr [0x15041f28]"
   ],
   [
    455,
    "0f57c0",
    "xorps",
    "xmm0, xmm0"
   ],
   [
    458,
    "8945bc",
    "mov",
    "dword ptr [ebp - 0x44], eax"
   ],
   [
    461,
    "0fb6052c1f0415",
    "movzx",
    "eax, byte ptr [0x15041f2c]"
   ],
   [
    468,
    "8845c0",
    "mov",
    "byte ptr [ebp - 0x40], al"
   ],
   [
    471,
    "8d45bc",
    "lea",
    "eax, [ebp - 0x44]"
   ],
   [
    474,
    "50",
    "push",
    "eax"
   ],
   [
    475,
    "f30f7f45c1",
    "movdqu",
    "xmmword ptr [ebp - 0x3f], xmm0"
   ],
   [
    480,
    "66c745d90000",
    "mov",
    "word ptr [ebp - 0x27], 0"
   ],
   [
    486,
    "660fd645d1",
    "movq",
    "qword ptr [ebp - 0x2f], xmm0"
   ],
   [
    491,
    "c645db00",
    "mov",
    "byte ptr [ebp - 0x25], 0"
   ],
   [
    495,
    "e83cbe0200",
    "call",
    "0x1503ab50"
   ],
   [
    500,
    "4f",
    "dec",
    "edi"
   ],
   [
    501,
    "8d75bc",
    "lea",
    "esi, [ebp - 0x44]"
   ],
   [
    504,
    "03f0",
    "add",
    "esi, eax"
   ],
   [
    506,
    "8d4dec",
    "lea",
    "ecx, [ebp - 0x14]"
   ],
   [
    509,
    "33d2",
    "xor",
    "edx, edx"
   ],
   [
    511,
    "0fb6443ddc",
    "movzx",
    "eax, byte ptr [ebp + edi - 0x24]"
   ],
   [
    516,
    "8806",
    "mov",
    "byte ptr [esi], al"
   ],
   [
    518,
    "46",
    "inc",
    "esi"
   ],
   [
    519,
    "3855ec",
    "cmp",
    "byte ptr [ebp - 0x14], dl"
   ],
   [
    522,
    "7454",
    "je",
    "0x1500ed80"
   ],
   [
    524,
    "8d642400",
    "lea",
    "esp, [esp]"
   ],
   [
    528,
    "8a01",
    "mov",
    "al, byte ptr [ecx]"
   ],
   [
    530,
    "3c7e",
    "cmp",
    "al, 0x7e"
   ],
   [
    532,
    "750b",
    "jne",
    "0x1500ed41"
   ],
   [
    534,
    "66c7065e31",
    "mov",
    "word ptr [esi], 0x315e"
   ],
   [
    539,
    "83c602",
    "add",
    "esi, 2"
   ],
   [
    542,
    "41",
    "inc",
    "ecx"
   ],
   [
    543,
    "eb3a",
    "jmp",
    "0x1500ed7b"
   ],
   [
    545,
    "807c3ddb41",
    "cmp",
    "byte ptr [ebp + edi - 0x25], 0x41"
   ],
   [
    550,
    "7525",
    "jne",
    "0x1500ed6d"
   ],
   [
    552,
    "85d2",
    "test",
    "edx, edx"
   ],
   [
    554,
    "7521",
    "jne",
    "0x1500ed6d"
   ],
   [
    556,
    "8a443dda",
    "mov",
    "al, byte ptr [ebp + edi - 0x26]"
   ],
   [
    560,
    "83ef02",
    "sub",
    "edi, 2"
   ],
   [
    563,
    "c645be41",
    "mov",
    "byte ptr [ebp - 0x42], 0x41"
   ],
   [
    567,
    "ba01000000",
    "mov",
    "edx, 1"
   ],
   [
    572,
    "66c7062044",
    "mov",
    "word ptr [esi], 0x4420"
   ],
   [
    577,
    "c646023d",
    "mov",
    "byte ptr [esi + 2], 0x3d"
   ],
   [
    581,
    "884603",
    "mov",
    "byte ptr [esi + 3], al"
   ],
   [
    584,
    "83c604",
    "add",
    "esi, 4"
   ],
   [
    587,
    "eb0e",
    "jmp",
    "0x1500ed7b"
   ],
   [
    589,
    "4f",
    "dec",
    "edi"
   ],
   [
    590,
    "8806",
    "mov",
    "byte ptr [esi], al"
   ],
   [
    592,
    "41",
    "inc",
    "ecx"
   ],
   [
    593,
    "8a443ddc",
    "mov",
    "al, byte ptr [ebp + edi - 0x24]"
   ],
   [
    597,
    "884601",
    "mov",
    "byte ptr [esi + 1], al"
   ],
   [
    600,
    "83c602",
    "add",
    "esi, 2"
   ],
   [
    603,
    "803900",
    "cmp",
    "byte ptr [ecx], 0"
   ],
   [
    606,
    "75b0",
    "jne",
    "0x1500ed30"
   ],
   [
    608,
    "8b7d10",
    "mov",
    "edi, dword ptr [ebp + 0x10]"
   ],
   [
    611,
    "8d45bc",
    "lea",
    "eax, [ebp - 0x44]"
   ],
   [
    614,
    "57",
    "push",
    "edi"
   ],
   [
    615,
    "50",
    "push",
    "eax"
   ],
   [
    616,
    "ff75b8",
    "push",
    "dword ptr [ebp - 0x48]"
   ],
   [
    619,
    "c60600",
    "mov",
    "byte ptr [esi], 0"
   ],
   [
    622,
    "e82db90200",
    "call",
    "0x1503a6c0"
   ],
   [
    627,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    630,
    "8d45bc",
    "lea",
    "eax, [ebp - 0x44]"
   ],
   [
    633,
    "2bf0",
    "sub",
    "esi, eax"
   ],
   [
    635,
    "46",
    "inc",
    "esi"
   ],
   [
    636,
    "3bfe",
    "cmp",
    "edi, esi"
   ],
   [
    638,
    "5f",
    "pop",
    "edi"
   ],
   [
    639,
    "1bc0",
    "sbb",
    "eax, eax"
   ],
   [
    641,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    643,
    "5e",
    "pop",
    "esi"
   ],
   [
    644,
    "40",
    "inc",
    "eax"
   ],
   [
    645,
    "5b",
    "pop",
    "ebx"
   ],
   [
    646,
    "e83d010300",
    "call",
    "0x1503eee8"
   ],
   [
    651,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    653,
    "5d",
    "pop",
    "ebp"
   ],
   [
    654,
    "c21000",
    "ret",
    "0x10"
   ],
   [
    657,
    "e856000300",
    "call",
    "0x1503ee0c"
   ]
  ],
  "0x15011a20": [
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
    "81ec14010000",
    "sub",
    "esp, 0x114"
   ],
   [
    9,
    "a100970415",
    "mov",
    "eax, dword ptr [0x15049700]"
   ],
   [
    14,
    "33c5",
    "xor",
    "eax, ebp"
   ],
   [
    16,
    "8945fc",
    "mov",
    "dword ptr [ebp - 4], eax"
   ],
   [
    19,
    "8b4508",
    "mov",
    "eax, dword ptr [ebp + 8]"
   ],
   [
    22,
    "53",
    "push",
    "ebx"
   ],
   [
    23,
    "56",
    "push",
    "esi"
   ],
   [
    24,
    "57",
    "push",
    "edi"
   ],
   [
    25,
    "8bf9",
    "mov",
    "edi, ecx"
   ],
   [
    27,
    "c685fcfeffff00",
    "mov",
    "byte ptr [ebp - 0x104], 0"
   ],
   [
    34,
    "8995f4feffff",
    "mov",
    "dword ptr [ebp - 0x10c], edx"
   ],
   [
    40,
    "8985ecfeffff",
    "mov",
    "dword ptr [ebp - 0x114], eax"
   ],
   [
    46,
    "803f00",
    "cmp",
    "byte ptr [edi], 0"
   ],
   [
    49,
    "0f8440010000",
    "je",
    "0x15011b97"
   ],
   [
    55,
    "57",
    "push",
    "edi"
   ],
   [
    56,
    "e8f3900200",
    "call",
    "0x1503ab50"
   ],
   [
    61,
    "8985f8feffff",
    "mov",
    "dword ptr [ebp - 0x108], eax"
   ],
   [
    67,
    "8d85fcfeffff",
    "lea",
    "eax, [ebp - 0x104]"
   ],
   [
    73,
    "50",
    "push",
    "eax"
   ],
   [
    74,
    "e8e1900200",
    "call",
    "0x1503ab50"
   ],
   [
    79,
    "83f801",
    "cmp",
    "eax, 1"
   ],
   [
    82,
    "7309",
    "jae",
    "0x15011a7d"
   ],
   [
    84,
    "be01000000",
    "mov",
    "esi, 1"
   ],
   [
    89,
    "33db",
    "xor",
    "ebx, ebx"
   ],
   [
    91,
    "eb14",
    "jmp",
    "0x15011a91"
   ],
   [
    93,
    "8d85fcfeffff",
    "lea",
    "eax, [ebp - 0x104]"
   ],
   [
    99,
    "50",
    "push",
    "eax"
   ],
   [
    100,
    "e8c7900200",
    "call",
    "0x1503ab50"
   ],
   [
    105,
    "8bf0",
    "mov",
    "esi, eax"
   ],
   [
    107,
    "33db",
    "xor",
    "ebx, ebx"
   ],
   [
    109,
    "85f6",
    "test",
    "esi, esi"
   ],
   [
    111,
    "747d",
    "je",
    "0x15011b0e"
   ],
   [
    113,
    "8b85f8feffff",
    "mov",
    "eax, dword ptr [ebp - 0x108]"
   ],
   [
    119,
    "8d8dfcfeffff",
    "lea",
    "ecx, [ebp - 0x104]"
   ],
   [
    125,
    "2bc1",
    "sub",
    "eax, ecx"
   ],
   [
    127,
    "8985f8feffff",
    "mov",
    "dword ptr [ebp - 0x108], eax"
   ],
   [
    133,
    "4e",
    "dec",
    "esi"
   ],
   [
    134,
    "03c6",
    "add",
    "eax, esi"
   ],
   [
    136,
    "8d8405fcfeffff",
    "lea",
    "eax, [ebp + eax - 0x104]"
   ],
   [
    143,
    "3d00010000",
    "cmp",
    "eax, 0x100"
   ],
   [
    148,
    "7d33",
    "jge",
    "0x15011ae9"
   ],
   [
    150,
    "6800010000",
    "push",
    "0x100"
   ],
   [
    155,
    "8d85fcfeffff",
    "lea",
    "eax, [ebp - 0x104]"
   ],
   [
    161,
    "57",
    "push",
    "edi"
   ],
   [
    162,
    "03c6",
    "add",
    "eax, esi"
   ],
   [
    164,
    "50",
    "push",
    "eax"
   ],
   [
    165,
    "e8f68b0200",
    "call",
    "0x1503a6c0"
   ],
   [
    170,
    "8b1548940415",
    "mov",
    "edx, dword ptr [0x15049448]"
   ],
   [
    176,
    "8d8dfcfeffff",
    "lea",
    "ecx, [ebp - 0x104]"
   ],
   [
    182,
    "33c0",
    "xor",
    "eax, eax"
   ],
   [
    184,
    "85d2",
    "test",
    "edx, edx"
   ],
   [
    186,
    "50",
    "push",
    "eax"
   ],
   [
    187,
    "0f4ed0",
    "cmovle",
    "edx, eax"
   ],
   [
    190,
    "e8ddfaffff",
    "call",
    "0x150115c0"
   ],
   [
    195,
    "8bd8",
    "mov",
    "ebx, eax"
   ],
   [
    197,
    "85db",
    "test",
    "ebx, ebx"
   ],
   [
    199,
    "750c",
    "jne",
    "0x15011af5"
   ],
   [
    201,
    "85f6",
    "test",
    "esi, esi"
   ],
   [
    203,
    "7421",
    "je",
    "0x15011b0e"
   ],
   [
    205,
    "8b85f8feffff",
    "mov",
    "eax, dword ptr [ebp - 0x108]"
   ],
   [
    211,
    "ebb0",
    "jmp",
    "0x15011aa5"
   ],
   [
    213,
    "8b7320",
    "mov",
    "esi, dword ptr [ebx + 0x20]"
   ],
   [
    216,
    "81fe00010000",
    "cmp",
    "esi, 0x100"
   ],
   [
    222,
    "0f83e0000000",
    "jae",
    "0x15011be4"
   ],
   [
    228,
    "c68435fcfeffff00",
    "mov",
    "byte ptr [ebp + esi - 0x104], 0"
   ],
   [
    236,
    "eb01",
    "jmp",
    "0x15011b0f"
   ],
   [
    238,
    "4e",
    "dec",
    "esi"
   ],
   [
    239,
    "85db",
    "test",
    "ebx, ebx"
   ],
   [
    241,
    "0f84a1000000",
    "je",
    "0x15011bb8"
   ],
   [
    247,
    "8a1437",
    "mov",
    "dl, byte ptr [edi + esi]"
   ],
   [
    250,
    "03fe",
    "add",
    "edi, esi"
   ],
   [
    252,
    "b9d41f0415",
    "mov",
    "ecx, 0x15041fd4"
   ],
   [
    257,
    "e8ba8a0200",
    "call",
    "0x1503a5e0"
   ],
   [
    262,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    264,
    "7418",
    "je",
    "0x15011b42"
   ],
   [
    266,
    "8d9b00000000",
    "lea",
    "ebx, [ebx]"
   ],
   [
    272,
    "8a5701",
    "mov",
    "dl, byte ptr [edi + 1]"
   ],
   [
    275,
    "47",
    "inc",
    "edi"
   ],
   [
    276,
    "b9d41f0415",
    "mov",
    "ecx, 0x15041fd4"
   ],
   [
    281,
    "e8a28a0200",
    "call",
    "0x1503a5e0"
   ],
   [
    286,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    288,
    "75ee",
    "jne",
    "0x15011b30"
   ],
   [
    290,
    "8b85f4feffff",
    "mov",
    "eax, dword ptr [ebp - 0x10c]"
   ],
   [
    296,
    "8d8dfcfeffff",
    "lea",
    "ecx, [ebp - 0x104]"
   ],
   [
    302,
    "68ffffff7f",
    "push",
    "0x7fffffff"
   ],
   [
    307,
    "51",
    "push",
    "ecx"
   ],
   [
    308,
    "8918",
    "mov",
    "dword ptr [eax], ebx"
   ],
   [
    310,
    "897014",
    "mov",
    "dword ptr [eax + 0x14], esi"
   ],
   [
    313,
    "83c004",
    "add",
    "eax, 4"
   ],
   [
    316,
    "50",
    "push",
    "eax"
   ],
   [
    317,
    "e85e8b0200",
    "call",
    "0x1503a6c0"
   ],
   [
    322,
    "803f00",
    "cmp",
    "byte ptr [edi], 0"
   ],
   [
    325,
    "7509",
    "jne",
    "0x15011b70"
   ],
   [
    327,
    "f7430800000300",
    "test",
    "dword ptr [ebx + 8], 0x30000"
   ],
   [
    334,
    "753f",
    "jne",
    "0x15011baf"
   ],
   [
    336,
    "8b95f4feffff",
    "mov",
    "edx, dword ptr [ebp - 0x10c]"
   ],
   [
    342,
    "8d85f0feffff",
    "lea",
    "eax, [ebp - 0x110]"
   ],
   [
    348,
    "50",
    "push",
    "eax"
   ],
   [
    349,
    "8bcf",
    "mov",
    "ecx, edi"
   ],
   [
    351,
    "e85cfdffff",
    "call",
    "0x150118e0"
   ],
   [
    356,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    358,
    "7447",
    "je",
    "0x15011bcf"
   ],
   [
    360,
    "03bdf0feffff",
    "add",
    "edi, dword ptr [ebp - 0x110]"
   ],
   [
    366,
    "803f00",
    "cmp",
    "byte ptr [edi], 0"
   ],
   [
    369,
    "0f85c0feffff",
    "jne",
    "0x15011a57"
   ],
   [
    375,
    "5f",
    "pop",
    "edi"
   ],
   [
    376,
    "5e",
    "pop",
    "esi"
   ],
   [
    377,
    "b801000000",
    "mov",
    "eax, 1"
   ],
   [
    382,
    "5b",
    "pop",
    "ebx"
   ],
   [
    383,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    386,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    388,
    "e83fd30200",
    "call",
    "0x1503eee8"
   ],
   [
    393,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    395,
    "5d",
    "pop",
    "ebp"
   ],
   [
    396,
    "c20400",
    "ret",
    "4"
   ],
   [
    399,
    "c7433801000000",
    "mov",
    "dword ptr [ebx + 0x38], 1"
   ],
   [
    406,
    "ebdf",
    "jmp",
    "0x15011b97"
   ],
   [
    408,
    "8b85ecfeffff",
    "mov",
    "eax, dword ptr [ebp - 0x114]"
   ],
   [
    414,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    416,
    "740d",
    "je",
    "0x15011bcf"
   ],
   [
    418,
    "57",
    "push",
    "edi"
   ],
   [
    419,
    "ba65001085",
    "mov",
    "edx, 0x85100065"
   ],
   [
    424,
    "8bc8",
    "mov",
    "ecx, eax"
   ],
   [
    426,
    "e871faffff",
    "call",
    "0x15011640"
   ],
   [
    431,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    434,
    "33c0",
    "xor",
    "eax, eax"
   ],
   [
    436,
    "5f",
    "pop",
    "edi"
   ],
   [
    437,
    "5e",
    "pop",
    "esi"
   ],
   [
    438,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    440,
    "5b",
    "pop",
    "ebx"
   ],
   [
    441,
    "e80ad30200",
    "call",
    "0x1503eee8"
   ],
   [
    446,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    448,
    "5d",
    "pop",
    "ebp"
   ],
   [
    449,
    "c20400",
    "ret",
    "4"
   ],
   [
    452,
    "e823d20200",
    "call",
    "0x1503ee0c"
   ]
  ],
  "0x15015f40": [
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
    "b828940400",
    "mov",
    "eax, 0x49428"
   ],
   [
    8,
    "e8b38f0200",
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
    "8b4508",
    "mov",
    "eax, dword ptr [ebp + 8]"
   ],
   [
    26,
    "57",
    "push",
    "edi"
   ],
   [
    27,
    "8bfa",
    "mov",
    "edi, edx"
   ],
   [
    29,
    "8985d86bfbff",
    "mov",
    "dword ptr [ebp - 0x49428], eax"
   ],
   [
    35,
    "8b450c",
    "mov",
    "eax, dword ptr [ebp + 0xc]"
   ],
   [
    38,
    "8b5510",
    "mov",
    "edx, dword ptr [ebp + 0x10]"
   ],
   [
    41,
    "8985dc6bfbff",
    "mov",
    "dword ptr [ebp - 0x49424], eax"
   ],
   [
    47,
    "8b07",
    "mov",
    "eax, dword ptr [edi]"
   ],
   [
    49,
    "8985e86bfbff",
    "mov",
    "dword ptr [ebp - 0x49418], eax"
   ],
   [
    55,
    "8d851c6cfbff",
    "lea",
    "eax, [ebp - 0x493e4]"
   ],
   [
    61,
    "8985106cfbff",
    "mov",
    "dword ptr [ebp - 0x493f0], eax"
   ],
   [
    67,
    "8985186cfbff",
    "mov",
    "dword ptr [ebp - 0x493e8], eax"
   ],
   [
    73,
    "8d85106cfbff",
    "lea",
    "eax, [ebp - 0x493f0]"
   ],
   [
    79,
    "6a38",
    "push",
    "0x38"
   ],
   [
    81,
    "898de46bfbff",
    "mov",
    "dword ptr [ebp - 0x4941c], ecx"
   ],
   [
    87,
    "8d8dd86bfbff",
    "lea",
    "ecx, [ebp - 0x49428]"
   ],
   [
    93,
    "68c02c0415",
    "push",
    "0x15042cc0"
   ],
   [
    98,
    "c785146cfbffe0930400",
    "mov",
    "dword ptr [ebp - 0x493ec], 0x493e0"
   ],
   [
    108,
    "c785f86bfbffd05d0115",
    "mov",
    "dword ptr [ebp - 0x49408], 0x15015dd0"
   ],
   [
    118,
    "c785fc6bfbff205e0115",
    "mov",
    "dword ptr [ebp - 0x49404], 0x15015e20"
   ],
   [
    128,
    "8985006cfbff",
    "mov",
    "dword ptr [ebp - 0x49400], eax"
   ],
   [
    134,
    "e895c1feff",
    "call",
    "0x15002160"
   ],
   [
    139,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    141,
    "754d",
    "jne",
    "0x1501601c"
   ],
   [
    143,
    "56",
    "push",
    "esi"
   ],
   [
    144,
    "8d5004",
    "lea",
    "edx, [eax + 4]"
   ],
   [
    147,
    "8d8dd86bfbff",
    "lea",
    "ecx, [ebp - 0x49428]"
   ],
   [
    153,
    "e892c4feff",
    "call",
    "0x15002470"
   ],
   [
    158,
    "8bf0",
    "mov",
    "esi, eax"
   ],
   [
    160,
    "8d8dd86bfbff",
    "lea",
    "ecx, [ebp - 0x49428]"
   ],
   [
    166,
    "83fe01",
    "cmp",
    "esi, 1"
   ],
   [
    169,
    "7423",
    "je",
    "0x1501600e"
   ],
   [
    171,
    "e8c0c8feff",
    "call",
    "0x150028b0"
   ],
   [
    176,
    "85f6",
    "test",
    "esi, esi"
   ],
   [
    178,
    "b8fbffffff",
    "mov",
    "eax, 0xfffffffb"
   ],
   [
    183,
    "0f44f0",
    "cmove",
    "esi, eax"
   ],
   [
    186,
    "8bc6",
    "mov",
    "eax, esi"
   ],
   [
    188,
    "5e",
    "pop",
    "esi"
   ],
   [
    189,
    "5f",
    "pop",
    "edi"
   ],
   [
    190,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    193,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    195,
    "e8e08e0200",
    "call",
    "0x1503eee8"
   ],
   [
    200,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    202,
    "5d",
    "pop",
    "ebp"
   ],
   [
    203,
    "c20c00",
    "ret",
    "0xc"
   ],
   [
    206,
    "8b85ec6bfbff",
    "mov",
    "eax, dword ptr [ebp - 0x49414]"
   ],
   [
    212,
    "8907",
    "mov",
    "dword ptr [edi], eax"
   ],
   [
    214,
    "e895c8feff",
    "call",
    "0x150028b0"
   ],
   [
    219,
    "5e",
    "pop",
    "esi"
   ],
   [
    220,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    223,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    225,
    "5f",
    "pop",
    "edi"
   ],
   [
    226,
    "e8c18e0200",
    "call",
    "0x1503eee8"
   ],
   [
    231,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    233,
    "5d",
    "pop",
    "ebp"
   ],
   [
    234,
    "c20c00",
    "ret",
    "0xc"
   ]
  ],
  "0x15016030": [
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
    "b8e0b70000",
    "mov",
    "eax, 0xb7e0"
   ],
   [
    8,
    "e8c38e0200",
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
    "8b4508",
    "mov",
    "eax, dword ptr [ebp + 8]"
   ],
   [
    26,
    "57",
    "push",
    "edi"
   ],
   [
    27,
    "8bfa",
    "mov",
    "edi, edx"
   ],
   [
    29,
    "89852048ffff",
    "mov",
    "dword ptr [ebp - 0xb7e0], eax"
   ],
   [
    35,
    "8b450c",
    "mov",
    "eax, dword ptr [ebp + 0xc]"
   ],
   [
    38,
    "bac02c0415",
    "mov",
    "edx, 0x15042cc0"
   ],
   [
    43,
    "89852448ffff",
    "mov",
    "dword ptr [ebp - 0xb7dc], eax"
   ],
   [
    49,
    "898d2c48ffff",
    "mov",
    "dword ptr [ebp - 0xb7d4], ecx"
   ],
   [
    55,
    "8d8d2048ffff",
    "lea",
    "ecx, [ebp - 0xb7e0]"
   ],
   [
    61,
    "8b07",
    "mov",
    "eax, dword ptr [edi]"
   ],
   [
    63,
    "89853048ffff",
    "mov",
    "dword ptr [ebp - 0xb7d0], eax"
   ],
   [
    69,
    "8d856448ffff",
    "lea",
    "eax, [ebp - 0xb79c]"
   ],
   [
    75,
    "89855848ffff",
    "mov",
    "dword ptr [ebp - 0xb7a8], eax"
   ],
   [
    81,
    "89856048ffff",
    "mov",
    "dword ptr [ebp - 0xb7a0], eax"
   ],
   [
    87,
    "8d855848ffff",
    "lea",
    "eax, [ebp - 0xb7a8]"
   ],
   [
    93,
    "6a38",
    "push",
    "0x38"
   ],
   [
    95,
    "c7855c48ffff98b70000",
    "mov",
    "dword ptr [ebp - 0xb7a4], 0xb798"
   ],
   [
    105,
    "c7854048ffffd05d0115",
    "mov",
    "dword ptr [ebp - 0xb7c0], 0x15015dd0"
   ],
   [
    115,
    "c7854448ffff205e0115",
    "mov",
    "dword ptr [ebp - 0xb7bc], 0x15015e20"
   ],
   [
    125,
    "89854848ffff",
    "mov",
    "dword ptr [ebp - 0xb7b8], eax"
   ],
   [
    131,
    "e898d8feff",
    "call",
    "0x15003950"
   ],
   [
    136,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    138,
    "754d",
    "jne",
    "0x15016109"
   ],
   [
    140,
    "56",
    "push",
    "esi"
   ],
   [
    141,
    "8d5004",
    "lea",
    "edx, [eax + 4]"
   ],
   [
    144,
    "8d8d2048ffff",
    "lea",
    "ecx, [ebp - 0xb7e0]"
   ],
   [
    150,
    "e8a5d8feff",
    "call",
    "0x15003970"
   ],
   [
    155,
    "8bf0",
    "mov",
    "esi, eax"
   ],
   [
    157,
    "8d8d2048ffff",
    "lea",
    "ecx, [ebp - 0xb7e0]"
   ],
   [
    163,
    "83fe01",
    "cmp",
    "esi, 1"
   ],
   [
    166,
    "7423",
    "je",
    "0x150160fb"
   ],
   [
    168,
    "e8c3d6feff",
    "call",
    "0x150037a0"
   ],
   [
    173,
    "85f6",
    "test",
    "esi, esi"
   ],
   [
    175,
    "b8fbffffff",
    "mov",
    "eax, 0xfffffffb"
   ],
   [
    180,
    "0f44f0",
    "cmove",
    "esi, eax"
   ],
   [
    183,
    "8bc6",
    "mov",
    "eax, esi"
   ],
   [
    185,
    "5e",
    "pop",
    "esi"
   ],
   [
    186,
    "5f",
    "pop",
    "edi"
   ],
   [
    187,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    190,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    192,
    "e8f38d0200",
    "call",
    "0x1503eee8"
   ],
   [
    197,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    199,
    "5d",
    "pop",
    "ebp"
   ],
   [
    200,
    "c20800",
    "ret",
    "8"
   ],
   [
    203,
    "8b853448ffff",
    "mov",
    "eax, dword ptr [ebp - 0xb7cc]"
   ],
   [
    209,
    "8907",
    "mov",
    "dword ptr [edi], eax"
   ],
   [
    211,
    "e898d6feff",
    "call",
    "0x150037a0"
   ],
   [
    216,
    "5e",
    "pop",
    "esi"
   ],
   [
    217,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    220,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    222,
    "5f",
    "pop",
    "edi"
   ],
   [
    223,
    "e8d48d0200",
    "call",
    "0x1503eee8"
   ],
   [
    228,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    230,
    "5d",
    "pop",
    "ebp"
   ],
   [
    231,
    "c20800",
    "ret",
    "8"
   ]
  ],
  "0x1501c790": [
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
    "b8e81d0000",
    "mov",
    "eax, 0x1de8"
   ],
   [
    8,
    "e863270200",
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
    "833dd8bf041500",
    "cmp",
    "dword ptr [0x1504bfd8], 0"
   ],
   [
    30,
    "8b4514",
    "mov",
    "eax, dword ptr [ebp + 0x14]"
   ],
   [
    33,
    "57",
    "push",
    "edi"
   ],
   [
    34,
    "8b7d0c",
    "mov",
    "edi, dword ptr [ebp + 0xc]"
   ],
   [
    37,
    "898528e2ffff",
    "mov",
    "dword ptr [ebp - 0x1dd8], eax"
   ],
   [
    43,
    "7413",
    "je",
    "0x1501c7d0"
   ],
   [
    45,
    "33c0",
    "xor",
    "eax, eax"
   ],
   [
    47,
    "5f",
    "pop",
    "edi"
   ],
   [
    48,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    51,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    53,
    "e81e270200",
    "call",
    "0x1503eee8"
   ],
   [
    58,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    60,
    "5d",
    "pop",
    "ebp"
   ],
   [
    61,
    "c21800",
    "ret",
    "0x18"
   ],
   [
    64,
    "833d98c1041500",
    "cmp",
    "dword ptr [0x1504c198], 0"
   ],
   [
    71,
    "75e4",
    "jne",
    "0x1501c7bd"
   ],
   [
    73,
    "c70598c1041501000000",
    "mov",
    "dword ptr [0x1504c198], 1"
   ],
   [
    83,
    "e808d70000",
    "call",
    "0x15029ef0"
   ],
   [
    88,
    "683b0f0000",
    "push",
    "0xf3b"
   ],
   [
    93,
    "8d85b5e3ffff",
    "lea",
    "eax, [ebp - 0x1c4b]"
   ],
   [
    99,
    "c78530e2ffff00000000",
    "mov",
    "dword ptr [ebp - 0x1dd0], 0"
   ],
   [
    109,
    "6a00",
    "push",
    "0"
   ],
   [
    111,
    "50",
    "push",
    "eax"
   ],
   [
    112,
    "c685b4e3ffff00",
    "mov",
    "byte ptr [ebp - 0x1c4c], 0"
   ],
   [
    119,
    "e8c8230200",
    "call",
    "0x1503ebd4"
   ],
   [
    124,
    "83c40c",
    "add",
    "esp, 0xc"
   ],
   [
    127,
    "c685f0fbffff00",
    "mov",
    "byte ptr [ebp - 0x410], 0"
   ],
   [
    134,
    "8d85f0fbffff",
    "lea",
    "eax, [ebp - 0x410]"
   ],
   [
    140,
    "c685f4fcffff00",
    "mov",
    "byte ptr [ebp - 0x30c], 0"
   ],
   [
    147,
    "6804010000",
    "push",
    "0x104"
   ],
   [
    152,
    "50",
    "push",
    "eax"
   ],
   [
    153,
    "6a00",
    "push",
    "0"
   ],
   [
    155,
    "ff1540110415",
    "call",
    "dword ptr [0x15041140]"
   ],
   [
    161,
    "6840010000",
    "push",
    "0x140"
   ],
   [
    166,
    "8d8534e2ffff",
    "lea",
    "eax, [ebp - 0x1dcc]"
   ],
   [
    172,
    "6a00",
    "push",
    "0"
   ],
   [
    174,
    "50",
    "push",
    "eax"
   ],
   [
    175,
    "e890230200",
    "call",
    "0x1503ebd4"
   ],
   [
    180,
    "83c40c",
    "add",
    "esp, 0xc"
   ],
   [
    183,
    "8d8534e2ffff",
    "lea",
    "eax, [ebp - 0x1dcc]"
   ],
   [
    189,
    "50",
    "push",
    "eax"
   ],
   [
    190,
    "8d85f0fbffff",
    "lea",
    "eax, [ebp - 0x410]"
   ],
   [
    196,
    "50",
    "push",
    "eax"
   ],
   [
    197,
    "ff156c110415",
    "call",
    "dword ptr [0x1504116c]"
   ],
   [
    203,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    205,
    "7407",
    "je",
    "0x1501c866"
   ],
   [
    207,
    "50",
    "push",
    "eax"
   ],
   [
    208,
    "ff1568110415",
    "call",
    "dword ptr [0x15041168]"
   ],
   [
    214,
    "6804010000",
    "push",
    "0x104"
   ],
   [
    219,
    "8d8560e2ffff",
    "lea",
    "eax, [ebp - 0x1da0]"
   ],
   [
    225,
    "50",
    "push",
    "eax"
   ],
   [
    226,
    "8d85f4fcffff",
    "lea",
    "eax, [ebp - 0x30c]"
   ],
   [
    232,
    "50",
    "push",
    "eax"
   ],
   [
    233,
    "e842de0100",
    "call",
    "0x1503a6c0"
   ],
   [
    238,
    "b22e",
    "mov",
    "dl, 0x2e"
   ],
   [
    240,
    "8d8df4fcffff",
    "lea",
    "ecx, [ebp - 0x30c]"
   ],
   [
    246,
    "e885dd0100",
    "call",
    "0x1503a610"
   ],
   [
    251,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    253,
    "7410",
    "je",
    "0x1501c89f"
   ],
   [
    255,
    "b22e",
    "mov",
    "dl, 0x2e"
   ],
   [
    257,
    "8d8df4fcffff",
    "lea",
    "ecx, [ebp - 0x30c]"
   ],
   [
    263,
    "e874dd0100",
    "call",
    "0x1503a610"
   ],
   [
    268,
    "c60000",
    "mov",
    "byte ptr [eax], 0"
   ],
   [
    271,
    "53",
    "push",
    "ebx"
   ],
   [
    272,
    "8b5d08",
    "mov",
    "ebx, dword ptr [ebp + 8]"
   ],
   [
    275,
    "8d85f8fdffff",
    "lea",
    "eax, [ebp - 0x208]"
   ],
   [
    281,
    "56",
    "push",
    "esi"
   ],
   [
    282,
    "6800010000",
    "push",
    "0x100"
   ],
   [
    287,
    "50",
    "push",
    "eax"
   ],
   [
    288,
    "53",
    "push",
    "ebx"
   ],
   [
    289,
    "c685f8fdffff00",
    "mov",
    "byte ptr [ebp - 0x208], 0"
   ],
   [
    296,
    "e8630a0000",
    "call",
    "0x1501d320"
   ],
   [
    301,
    "80bdf8fdffff00",
    "cmp",
    "byte ptr [ebp - 0x208], 0"
   ],
   [
    308,
    "7521",
    "jne",
    "0x1501c8e7"
   ],
   [
    310,
    "53",
    "push",
    "ebx"
   ],
   [
    311,
    "0fb7c3",
    "movzx",
    "eax, bx"
   ],
   [
    314,
    "33c9",
    "xor",
    "ecx, ecx"
   ],
   [
    316,
    "50",
    "push",
    "eax"
   ],
   [
    317,
    "e8aef5ffff",
    "call",
    "0x1501be80"
   ],
   [
    322,
    "50",
    "push",
    "eax"
   ],
   [
    323,
    "8d85f8fdffff",
    "lea",
    "eax, [ebp - 0x208]"
   ],
   [
    329,
    "6800010000",
    "push",
    "0x100"
   ],
   [
    334,
    "50",
    "push",
    "eax"
   ],
   [
    335,
    "e84ce50100",
    "call",
    "0x1503ae30"
   ],
   [
    340,
    "83c414",
    "add",
    "esp, 0x14"
   ],
   [
    343,
    "8b5d10",
    "mov",
    "ebx, dword ptr [ebp + 0x10]"
   ],
   [
    346,
    "85ff",
    "test",
    "edi, edi"
   ],
   [
    348,
    "742e",
    "je",
    "0x1501c91c"
   ],
   [
    350,
    "803f00",
    "cmp",
    "byte ptr [edi], 0"
   ],
   [
    353,
    "7429",
    "je",
    "0x1501c91c"
   ],
   [
    355,
    "83fbfe",
    "cmp",
    "ebx, -2"
   ],
   [
    358,
    "7405",
    "je",
    "0x1501c8fd"
   ],
   [
    360,
    "83fbfd",
    "cmp",
    "ebx, -3"
   ],
   [
    363,
    "751f",
    "jne",
    "0x1501c91c"
   ],
   [
    365,
    "6800010000",
    "push",
    "0x100"
   ],
   [
    370,
    "8d95f0f2ffff",
    "lea",
    "edx, [ebp - 0xd10]"
   ],
   [
    376,
    "8bcf",
    "mov",
    "ecx, edi"
   ],
   [
    378,
    "e831faffff",
    "call",
    "0x1501c340"
   ],
   [
    383,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    385,
    "8d8df0f2ffff",
    "lea",
    "ecx, [ebp - 0xd10]"
   ],
   [
    391,
    "0f44cf",
    "cmove",
    "ecx, edi"
   ],
   [
    394,
    "8bf9",
    "mov",
    "edi, ecx"
   ],
   [
    396,
    "8db5f0f3ffff",
    "lea",
    "esi, [ebp - 0xc10]"
   ],
   [
    402,
    "85ff",
    "test",
    "edi, edi"
   ],
   [
    404,
    "7410",
    "je",
    "0x1501c936"
   ],
   [
    406,
    "6800080000",
    "push",
    "0x800"
   ],
   [
    411,
    "57",
    "push",
    "edi"
   ],
   [
    412,
    "8bc6",
    "mov",
    "eax, esi"
   ],
   [
    414,
    "50",
    "push",
    "eax"
   ],
   [
    415,
    "e88cdd0100",
    "call",
    "0x1503a6c0"
   ],
   [
    420,
    "03f0",
    "add",
    "esi, eax"
   ],
   [
    422,
    "85db",
    "test",
    "ebx, ebx"
   ],
   [
    424,
    "7e20",
    "jle",
    "0x1501c95a"
   ],
   [
    426,
    "53",
    "push",
    "ebx"
   ],
   [
    427,
    "8d85f0fbffff",
    "lea",
    "eax, [ebp - 0x410]"
   ],
   [
    433,
    "68dc350415",
    "push",
    "0x150435dc"
   ],
   [
    438,
    "2bc6",
    "sub",
    "eax, esi"
   ],
   [
    440,
    "50",
    "push",
    "eax"
   ],
   [
    441,
    "56",
    "push",
    "esi"
   ],
   [
    442,
    "e8e1e40100",
    "call",
    "0x1503ae30"
   ],
   [
    447,
    "83c410",
    "add",
    "esp, 0x10"
   ],
   [
    450,
    "56",
    "push",
    "esi"
   ],
   [
    451,
    "e8f8e10100",
    "call",
    "0x1503ab50"
   ],
   [
    456,
    "03f0",
    "add",
    "esi, eax"
   ],
   [
    458,
    "8b4508",
    "mov",
    "eax, dword ptr [ebp + 8]"
   ],
   [
    461,
    "0fb7c0",
    "movzx",
    "eax, ax"
   ],
   [
    464,
    "50",
    "push",
    "eax"
   ],
   [
    465,
    "8d85f0fbffff",
    "lea",
    "eax, [ebp - 0x410]"
   ],
   [
    471,
    "68e4350415",
    "push",
    "0x150435e4"
   ],
   [
    476,
    "2bc6",
    "sub",
    "eax, esi"
   ],
   [
    478,
    "50",
    "push",
    "eax"
   ],
   [
    479,
    "56",
    "push",
    "esi"
   ],
   [
    480,
    "e8bbe40100",
    "call",
    "0x1503ae30"
   ],
   [
    485,
    "83c410",
    "add",
    "esp, 0x10"
   ],
   [
    488,
    "56",
    "push",
    "esi"
   ],
   [
    489,
    "e8d2e10100",
    "call",
    "0x1503ab50"
   ],
   [
    494,
    "03f0",
    "add",
    "esi, eax"
   ],
   [
    496,
    "8d85f0fbffff",
    "lea",
    "eax, [ebp - 0x410]"
   ],
   [
    502,
    "2bc6",
    "sub",
    "eax, esi"
   ],
   [
    504,
    "50",
    "push",
    "eax"
   ],
   [
    505,
    "8d85f8fdffff",
    "lea",
    "eax, [ebp - 0x208]"
   ],
   [
    511,
    "50",
    "push",
    "eax"
   ],
   [
    512,
    "56",
    "push",
    "esi"
   ],
   [
    513,
    "e82add0100",
    "call",
    "0x1503a6c0"
   ],
   [
    518,
    "8d85f0f3ffff",
    "lea",
    "eax, [ebp - 0xc10]"
   ],
   [
    524,
    "50",
    "push",
    "eax"
   ],
   [
    525,
    "ff15bc110415",
    "call",
    "dword ptr [0x150411bc]"
   ],
   [
    531,
    "8d85f8fdffff",
    "lea",
    "eax, [ebp - 0x208]"
   ],
   [
    537,
    "b901000000",
    "mov",
    "ecx, 1"
   ],
   [
    542,
    "50",
    "push",
    "eax"
   ],
   [
    543,
    "e8ccf4ffff",
    "call",
    "0x1501be80"
   ],
   [
    548,
    "50",
    "push",
    "eax"
   ],
   [
    549,
    "8d85f0f3ffff",
    "lea",
    "eax, [ebp - 0xc10]"
   ],
   [
    555,
    "6800080000",
    "push",
    "0x800"
   ],
   [
    560,
    "50",
    "push",
    "eax"
   ],
   [
    561,
    "e86ae40100",
    "call",
    "0x1503ae30"
   ],
   [
    566,
    "83c410",
    "add",
    "esp, 0x10"
   ],
   [
    569,
    "8d85f0f3ffff",
    "lea",
    "eax, [ebp - 0xc10]"
   ],
   [
    575,
    "50",
    "push",
    "eax"
   ],
   [
    576,
    "e87be10100",
    "call",
    "0x1503ab50"
   ],
   [
    581,
    "8db5f0f3ffff",
    "lea",
    "esi, [ebp - 0xc10]"
   ],
   [
    587,
    "b902000000",
    "mov",
    "ecx, 2"
   ],
   [
    592,
    "03f0",
    "add",
    "esi, eax"
   ],
   [
    594,
    "8d85f0fbffff",
    "lea",
    "eax, [ebp - 0x410]"
   ],
   [
    600,
    "50",
    "push",
    "eax"
   ],
   [
    601,
    "e892f4ffff",
    "call",
    "0x1501be80"
   ],
   [
    606,
    "50",
    "push",
    "eax"
   ],
   [
    607,
    "8d85f0fbffff",
    "lea",
    "eax, [ebp - 0x410]"
   ],
   [
    613,
    "2bc6",
    "sub",
    "eax, esi"
   ],
   [
    615,
    "50",
    "push",
    "eax"
   ],
   [
    616,
    "56",
    "push",
    "esi"
   ],
   [
    617,
    "e832e40100",
    "call",
    "0x1503ae30"
   ],
   [
    622,
    "83c410",
    "add",
    "esp, 0x10"
   ],
   [
    625,
    "56",
    "push",
    "esi"
   ],
   [
    626,
    "e849e10100",
    "call",
    "0x1503ab50"
   ],
   [
    631,
    "03f0",
    "add",
    "esi, eax"
   ],
   [
    633,
    "85ff",
    "test",
    "edi, edi"
   ],
   [
    635,
    "7477",
    "je",
    "0x1501ca84"
   ],
   [
    637,
    "803f00",
    "cmp",
    "byte ptr [edi], 0"
   ],
   [
    640,
    "7472",
    "je",
    "0x1501ca84"
   ],
   [
    642,
    "8d4305",
    "lea",
    "eax, [ebx + 5]"
   ],
   [
    645,
    "83f804",
    "cmp",
    "eax, 4"
   ],
   [
    648,
    "7743",
    "ja",
    "0x1501ca5d"
   ],
   [
    650,
    "ff2485e8d00115",
    "jmp",
    "dword ptr [eax*4 + 0x1501d0e8]"
   ],
   [
    657,
    "b904000000",
    "mov",
    "ecx, 4"
   ],
   [
    662,
    "57",
    "push",
    "edi"
   ],
   [
    663,
    "e854f4ffff",
    "call",
    "0x1501be80"
   ],
   [
    668,
    "50",
    "push",
    "eax"
   ],
   [
    669,
    "8d85f0fbffff",
    "lea",
    "eax, [ebp - 0x410]"
   ],
   [
    675,
    "2bc6",
    "sub",
    "eax, esi"
   ],
   [
    677,
    "50",
    "push",
    "eax"
   ],
   [
    678,
    "56",
    "push",
    "esi"
   ],
   [
    679,
    "e8f4e30100",
    "call",
    "0x1503ae30"
   ],
   [
    684,
    "83c410",
    "add",
    "esp, 0x10"
   ],
   [
    687,
    "eb3b",
    "jmp",
    "0x1501ca7c"
   ],
   [
    689,
    "b905000000",
    "mov",
    "ecx, 5"
   ],
   [
    694,
    "ebde",
    "jmp",
    "0x1501ca26"
   ],
   [
    696,
    "b906000000",
    "mov",
    "ecx, 6"
   ],
   [
    701,
    "ebd7",
    "jmp",
    "0x1501ca26"
   ],
   [
    703,
    "b90b000000",
    "mov",
    "ecx, 0xb"
   ],
   [
    708,
    "ebd0",
    "jmp",
    "0x1501ca26"
   ],
   [
    710,
    "b90e000000",
    "mov",
    "ecx, 0xe"
   ],
   [
    715,
    "ebc9",
    "jmp",
    "0x1501ca26"
   ],
   [
    717,
    "53",
    "push",
    "ebx"
   ],
   [
    718,
    "57",
    "push",
    "edi"
   ],
   [
    719,
    "b903000000",
    "mov",
    "ecx, 3"
   ],
   [
    724,
    "e817f4ffff",
    "call",
    "0x1501be80"
   ],
   [
    729,
    "50",
    "push",
    "eax"
   ],
   [
    730,
    "8d85f0fbffff",
    "lea",
    "eax, [ebp - 0x410]"
   ],
   [
    736,
    "2bc6",
    "sub",
    "eax, esi"
   ],
   [
    738,
    "50",
    "push",
    "eax"
   ],
   [
    739,
    "56",
    "push",
    "esi"
   ],
   [
    740,
    "e8b7e30100",
    "call",
    "0x1503ae30"
   ],
   [
    745,
    "83c414",
    "add",
    "esp, 0x14"
   ],
   [
    748,
    "56",
    "push",
    "esi"
   ],
   [
    749,
    "e8cee00100",
    "call",
    "0x1503ab50"
   ],
   [
    754,
    "03f0",
    "add",
    "esi, eax"
   ],
   [
    756,
    "817d0800001085",
    "cmp",
    "dword ptr [ebp + 8], 0x85100000"
   ],
   [
    763,
    "b812160415",
    "mov",
    "eax, 0x15041612"
   ],
   [
    768,
    "8b8d28e2ffff",
    "mov",
    "ecx, dword ptr [ebp - 0x1dd8]"
   ],
   [
    774,
    "750c",
    "jne",
    "0x1501caa4"
   ],
   [
    776,
    "85c9",
    "test",
    "ecx, ecx"
   ],
   [
    778,
    "0f45c1",
    "cmovne",
    "eax, ecx"
   ],
   [
    781,
    "b907000000",
    "mov",
    "ecx, 7"
   ],
   [
    786,
    "eb0a",
    "jmp",
    "0x1501caae"
   ],
   [
    788,
    "85c9",
    "test",
    "ecx, ecx"
   ],
   [
    790,
    "0f45c1",
    "cmovne",
    "eax, ecx"
   ],
   [
    793,
    "b908000000",
    "mov",
    "ecx, 8"
   ],
   [
    798,
    "50",
    "push",
    "eax"
   ],
   [
    799,
    "898518e2ffff",
    "mov",
    "dword ptr [ebp - 0x1de8], eax"
   ],
   [
    805,
    "e8c6f3ffff",
    "call",
    "0x1501be80"
   ],
   [
    810,
    "50",
    "push",
    "eax"
   ],
   [
    811,
    "8d85f0fbffff",
    "lea",
    "eax, [ebp - 0x410]"
   ],
   [
    817,
    "2bc6",
    "sub",
    "eax, esi"
   ],
   [
    819,
    "50",
    "push",
    "eax"
   ],
   [
    820,
    "56",
    "push",
    "esi"
   ],
   [
    821,
    "e866e30100",
    "call",
    "0x1503ae30"
   ],
   [
    826,
    "83c410",
    "add",
    "esp, 0x10"
   ],
   [
    829,
    "56",
    "push",
    "esi"
   ],
   [
    830,
    "e87de00100",
    "call",
    "0x1503ab50"
   ],
   [
    835,
    "03f0",
    "add",
    "esi, eax"
   ],
   [
    837,
    "833d1877051500",
    "cmp",
    "dword ptr [0x15057718], 0"
   ],
   [
    844,
    "0f85fa020000",
    "jne",
    "0x1501cddc"
   ],
   [
    850,
    "e839b7feff",
    "call",
    "0x15008220"
   ],
   [
    855,
    "b99cc10415",
    "mov",
    "ecx, 0x1504c19c"
   ],
   [
    860,
    "e87ff7ffff",
    "call",
    "0x1501c270"
   ],
   [
    865,
    "8b15b4c10415",
    "mov",
    "edx, dword ptr [0x1504c1b4]"
   ],
   [
    871,
    "689cc10415",
    "push",
    "0x1504c19c"
   ],
   [
    876,
    "899524e2ffff",
    "mov",
    "dword ptr [ebp - 0x1ddc], edx"
   ],
   [
    882,
    "c705b4c1041500000000",
    "mov",
    "dword ptr [0x1504c1b4], 0"
   ],
   [
    892,
    "ff1524110415",
    "call",
    "dword ptr [0x15041124]"
   ],
   [
    898,
    "8b8524e2ffff",
    "mov",
    "eax, dword ptr [ebp - 0x1ddc]"
   ],
   [
    904,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    906,
    "7405",
    "je",
    "0x1501cb21"
   ],
   [
    908,
    "8b4004",
    "mov",
    "eax, dword ptr [eax + 4]"
   ],
   [
    911,
    "eb02",
    "jmp",
    "0x1501cb23"
   ],
   [
    913,
    "33c0",
    "xor",
    "eax, eax"
   ],
   [
    915,
    "89852ce2ffff",
    "mov",
    "dword ptr [ebp - 0x1dd4], eax"
   ],
   [
    921,
    "8d85a4e3ffff",
    "lea",
    "eax, [ebp - 0x1c5c]"
   ],
   [
    927,
    "50",
    "push",
    "eax"
   ],
   [
    928,
    "ff1534110415",
    "call",
    "dword ptr [0x15041134]"
   ],
   [
    934,
    "6a30",
    "push",
    "0x30"
   ],
   [
    936,
    "8d8574e3ffff",
    "lea",
    "eax, [ebp - 0x1c8c]"
   ],
   [
    942,
    "6a00",
    "push",
    "0"
   ],
   [
    944,
    "50",
    "push",
    "eax"
   ],
   [
    945,
    "e88e200200",
    "call",
    "0x1503ebd4"
   ],
   [
    950,
    "8b8d24e2ffff",
    "mov",
    "ecx, dword ptr [ebp - 0x1ddc]"
   ],
   [
    956,
    "83c40c",
    "add",
    "esp, 0xc"
   ],
   [
    959,
    "a16cc10415",
    "mov",
    "eax, dword ptr [0x1504c16c]"
   ],
   [
    964,
    "c78574e3ffff01000000",
    "mov",
    "dword ptr [ebp - 0x1c8c], 1"
   ],
   [
    974,
    "898578e3ffff",
    "mov",
    "dword ptr [ebp - 0x1c88], eax"
   ],
   [
    980,
    "85c9",
    "test",
    "ecx, ecx"
   ],
   [
    982,
    "7417",
    "je",
    "0x1501cb7f"
   ],
   [
    984,
    "8b01",
    "mov",
    "eax, dword ptr [ecx]"
   ],
   [
    986,
    "8b00",
    "mov",
    "eax, dword ptr [eax]"
   ],
   [
    988,
    "89857ce3ffff",
    "mov",
    "dword ptr [ebp - 0x1c84], eax"
   ],
   [
    994,
    "8b01",
    "mov",
    "eax, dword ptr [ecx]"
   ],
   [
    996,
    "8b400c",
    "mov",
    "eax, dword ptr [eax + 0xc]"
   ],
   [
    999,
    "898580e3ffff",
    "mov",
    "dword ptr [ebp - 0x1c80], eax"
   ],
   [
    1005,
    "eb14",
    "jmp",
    "0x1501cb93"
   ],
   [
    1007,
    "c7857ce3ffff00000000",
    "mov",
    "dword ptr [ebp - 0x1c84], 0"
   ],
   [
    1017,
    "c78580e3ffff00000000",
    "mov",
    "dword ptr [ebp - 0x1c80], 0"
   ],
   [
    1027,
    "6a08",
    "push",
    "8"
   ],
   [
    1029,
    "8d8584e3ffff",
    "lea",
    "eax, [ebp - 0x1c7c]"
   ],
   [
    1035,
    "33c9",
    "xor",
    "ecx, ecx"
   ],
   [
    1037,
    "50",
    "push",
    "eax"
   ],
   [
    1038,
    "8b852ce2ffff",
    "mov",
    "eax, dword ptr [ebp - 0x1dd4]"
   ],
   [
    1044,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    1046,
    "8bd0",
    "mov",
    "edx, eax"
   ],
   [
    1048,
    "0f94c1",
    "sete",
    "cl"
   ],
   [
    1051,
    "e8f0b3feff",
    "call",
    "0x15007fa0"
   ],
   [
    1056,
    "6804010000",
    "push",
    "0x104"
   ],
   [
    1061,
    "8d8570e2ffff",
    "lea",
    "eax, [ebp - 0x1d90]"
   ],
   [
    1067,
    "baf0330415",
    "mov",
    "edx, 0x150433f0"
   ],
   [
    1072,
    "50",
    "push",
    "eax"
   ],
   [
    1073,
    "6a00",
    "push",
    "0"
   ],
   [
    1075,
    "b9f4330415",
    "mov",
    "ecx, 0x150433f4"
   ],
   [
    1080,
    "e873f1ffff",
    "call",
    "0x1501bd40"
   ],
   [
    1085,
    "6a00",
    "push",
    "0"
   ],
   [
    1087,
    "6880000000",
    "push",
    "0x80"
   ],
   [
    1092,
    "6a04",
    "push",
    "4"
   ],
   [
    1094,
    "6a00",
    "push",
    "0"
   ],
   [
    1096,
    "6a03",
    "push",
    "3"
   ],
   [
    1098,
    "6800000040",
    "push",
    "0x40000000"
   ],
   [
    1103,
    "8d8570e2ffff",
    "lea",
    "eax, [ebp - 0x1d90]"
   ],
   [
    1109,
    "50",
    "push",
    "eax"
   ],
   [
    1110,
    "ff1558110415",
    "call",
    "dword ptr [0x15041158]"
   ],
   [
    1116,
    "89851ce2ffff",
    "mov",
    "dword ptr [ebp - 0x1de4], eax"
   ],
   [
    1122,
    "83f8ff",
    "cmp",
    "eax, -1"
   ],
   [
    1125,
    "7464",
    "je",
    "0x1501cc5b"
   ],
   [
    1127,
    "6a02",
    "push",
    "2"
   ],
   [
    1129,
    "6a00",
    "push",
    "0"
   ],
   [
    1131,
    "6a00",
    "push",
    "0"
   ],
   [
    1133,
    "50",
    "push",
    "eax"
   ],
   [
    1134,
    "ff15b4110415",
    "call",
    "dword ptr [0x150411b4]"
   ],
   [
    1140,
    "83f8ff",
    "cmp",
    "eax, -1"
   ],
   [
    1143,
    "741e",
    "je",
    "0x1501cc27"
   ],
   [
    1145,
    "6a00",
    "push",
    "0"
   ],
   [
    1147,
    "8d8520e2ffff",
    "lea",
    "eax, [ebp - 0x1de0]"
   ],
   [
    1153,
    "50",
    "push",
    "eax"
   ],
   [
    1154,
    "6a30",
    "push",
    "0x30"
   ],
   [
    1156,
    "8d8574e3ffff",
    "lea",
    "eax, [ebp - 0x1c8c]"
   ],
   [
    1162,
    "50",
    "push",
    "eax"
   ],
   [
    1163,
    "ffb51ce2ffff",
    "push",
    "dword ptr [ebp - 0x1de4]"
   ],
   [
    1169,
    "ff1554110415",
    "call",
    "dword ptr [0x15041154]"
   ],
   [
    1175,
    "ffb51ce2ffff",
    "push",
    "dword ptr [ebp - 0x1de4]"
   ],
   [
    1181,
    "ff1530110415",
    "call",
    "dword ptr [0x15041130]"
   ],
   [
    1187,
    "833d70c1041500",
    "cmp",
    "dword ptr [0x1504c170], 0"
   ],
   [
    1194,
    "741f",
    "je",
    "0x1501cc5b"
   ],
   [
    1196,
    "8d8570e2ffff",
    "lea",
    "eax, [ebp - 0x1d90]"
   ],
   [
    1202,
    "50",
    "push",
    "eax"
   ],
   [
    1203,
    "6a0f",
    "push",
    "0xf"
   ],
   [
    1205,
    "6804010000",
    "push",
    "0x104"
   ],
   [
    1210,
    "8d9530e2ffff",
    "lea",
    "edx, [ebp - 0x1dd0]"
   ],
   [
    1216,
    "8d8db4e3ffff",
    "lea",
    "ecx, [ebp - 0x1c4c]"
   ],
   [
    1222,
    "e8a5ebffff",
    "call",
    "0x1501b800"
   ],
   [
    1227,
    "8b852ce2ffff",
    "mov",
    "eax, dword ptr [ebp - 0x1dd4]"
   ],
   [
    1233,
    "bafc350415",
    "mov",
    "edx, 0x150435fc"
   ],
   [
    1238,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    1240,
    "c685f8feffff00",
    "mov",
    "byte ptr [ebp - 0x108], 0"
   ],
   [
    1247,
    "6803010000",
    "push",
    "0x103"
   ],
   [
    1252,
    "b9f4350415",
    "mov",
    "ecx, 0x150435f4"
   ],
   [
    1257,
    "8d85f9feffff",
    "lea",
    "eax, [ebp - 0x107]"
   ],
   [
    1263,
    "0f44ca",
    "cmove",
    "ecx, edx"
   ],
   [
    1266,
    "6a00",
    "push",
    "0"
   ],
   [
    1268,
    "50",
    "push",
    "eax"
   ],
   [
    1269,
    "898d1ce2ffff",
    "mov",
    "dword ptr [ebp - 0x1de4], ecx"
   ],
   [
    1275,
    "e8441f0200",
    "call",
    "0x1503ebd4"
   ],
   [
    1280,
    "8b8d1ce2ffff",
    "mov",
    "ecx, dword ptr [ebp - 0x1de4]"
   ],
   [
    1286,
    "8d85f8feffff",
    "lea",
    "eax, [ebp - 0x108]"
   ],
   [
    1292,
    "83c40c",
    "add",
    "esp, 0xc"
   ],
   [
    1295,
    "8d95f0f3ffff",
    "lea",
    "edx, [ebp - 0xc10]"
   ],
   [
    1301,
    "6804010000",
    "push",
    "0x104"
   ],
   [
    1306,
    "50",
    "push",
    "eax"
   ],
   [
    1307,
    "8d85a4e3ffff",
    "lea",
    "eax, [ebp - 0x1c5c]"
   ],
   [
    1313,
    "50",
    "push",
    "eax"
   ],
   [
    1314,
    "e869edffff",
    "call",
    "0x1501ba20"
   ],
   [
    1319,
    "8bc8",
    "mov",
    "ecx, eax"
   ],
   [
    1321,
    "898d20e2ffff",
    "mov",
    "dword ptr [ebp - 0x1de0], ecx"
   ],
   [
    1327,
    "83f9ff",
    "cmp",
    "ecx, -1"
   ],
   [
    1330,
    "7430",
    "je",
    "0x1501ccf4"
   ],
   [
    1332,
    "8b852ce2ffff",
    "mov",
    "eax, dword ptr [ebp - 0x1dd4]"
   ],
   [
    1338,
    "33d2",
    "xor",
    "edx, edx"
   ],
   [
    1340,
    "50",
    "push",
    "eax"
   ],
   [
    1341,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    1343,
    "b802000000",
    "mov",
    "eax, 2"
   ],
   [
    1348,
    "0f45c2",
    "cmovne",
    "eax, edx"
   ],
   [
    1351,
    "ba00c40115",
    "mov",
    "edx, 0x1501c400"
   ],
   [
    1356,
    "50",
    "push",
    "eax"
   ],
   [
    1357,
    "51",
    "push",
    "ecx"
   ],
   [
    1358,
    "b901000400",
    "mov",
    "ecx, 0x40001"
   ],
   [
    1363,
    "e848b7feff",
    "call",
    "0x15008430"
   ],
   [
    1368,
    "ffb520e2ffff",
    "push",
    "dword ptr [ebp - 0x1de0]"
   ],
   [
    1374,
    "ff1530110415",
    "call",
    "dword ptr [0x15041130]"
   ],
   [
    1380,
    "833d70c1041500",
    "cmp",
    "dword ptr [0x1504c170], 0"
   ],
   [
    1387,
    "741f",
    "je",
    "0x1501cd1c"
   ],
   [
    1389,
    "8d85f8feffff",
    "lea",
    "eax, [ebp - 0x108]"
   ],
   [
    1395,
    "50",
    "push",
    "eax"
   ],
   [
    1396,
    "6a0f",
    "push",
    "0xf"
   ],
   [
    1398,
    "6804010000",
    "push",
    "0x104"
   ],
   [
    1403,
    "8d9530e2ffff",
    "lea",
    "edx, [ebp - 0x1dd0]"
   ],
   [
    1409,
    "8d8db4e3ffff",
    "lea",
    "ecx, [ebp - 0x1c4c]"
   ],
   [
    1415,
    "e8e4eaffff",
    "call",
    "0x1501b800"
   ],
   [
    1420,
    "e82fb9feff",
    "call",
    "0x15008650"
   ],
   [
    1425,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    1427,
    "0f84ae000000",
    "je",
    "0x1501cdd7"
   ],
   [
    1433,
    "833d64c0041500",
    "cmp",
    "dword ptr [0x1504c064], 0"
   ],
   [
    1440,
    "0f85a1000000",
    "jne",
    "0x1501cdd7"
   ],
   [
    1446,
    "8b8d1ce2ffff",
    "mov",
    "ecx, dword ptr [ebp - 0x1de4]"
   ],
   [
    1452,
    "8d85f8feffff",
    "lea",
    "eax, [ebp - 0x108]"
   ],
   [
    1458,
    "6804010000",
    "push",
    "0x104"
   ],
   [
    1463,
    "50",
    "push",
    "eax"
   ],
   [
    1464,
    "8d85a4e3ffff",
    "lea",
    "eax, [ebp - 0x1c5c]"
   ],
   [
    1470,
    "ba04360415",
    "mov",
    "edx, 0x15043604"
   ],
   [
    1475,
    "50",
    "push",
    "eax"
   ],
   [
    1476,
    "e8e7efffff",
    "call",
    "0x1501bd40"
   ],
   [
    1481,
    "6a00",
    "push",
    "0"
   ],
   [
    1483,
    "6880000000",
    "push",
    "0x80"
   ],
   [
    1488,
    "6a02",
    "push",
    "2"
   ],
   [
    1490,
    "6a00",
    "push",
    "0"
   ],
   [
    1492,
    "6a03",
    "push",
    "3"
   ],
   [
    1494,
    "6800000040",
    "push",
    "0x40000000"
   ],
   [
    1499,
    "8d85f8feffff",
    "lea",
    "eax, [ebp - 0x108]"
   ],
   [
    1505,
    "50",
    "push",
    "eax"
   ],
   [
    1506,
    "ff1558110415",
    "call",
    "dword ptr [0x15041158]"
   ],
   [
    1512,
    "89851ce2ffff",
    "mov",
    "dword ptr [ebp - 0x1de4], eax"
   ],
   [
    1518,
    "83f8ff",
    "cmp",
    "eax, -1"
   ],
   [
    1521,
    "7454",
    "je",
    "0x1501cdd7"
   ],
   [
    1523,
    "8b9524e2ffff",
    "mov",
    "edx, dword ptr [ebp - 0x1ddc]"
   ],
   [
    1529,
    "8d8d20e2ffff",
    "lea",
    "ecx, [ebp - 0x1de0]"
   ],
   [
    1535,
    "51",
    "push",
    "ecx"
   ],
   [
    1536,
    "6a01",
    "push",
    "1"
   ],
   [
    1538,
    "8bc8",
    "mov",
    "ecx, eax"
   ],
   [
    1540,
    "c78520e2ffffe0bf0415",
    "mov",
    "dword ptr [ebp - 0x1de0], 0x1504bfe0"
   ],
   [
    1550,
    "e81db8feff",
    "call",
    "0x150085c0"
   ],
   [
    1555,
    "ffb51ce2ffff",
    "push",
    "dword ptr [ebp - 0x1de4]"
   ],
   [
    1561,
    "ff1530110415",
    "call",
    "dword ptr [0x15041130]"
   ],
   [
    1567,
    "833d70c1041500",
    "cmp",
    "dword ptr [0x1504c170], 0"
   ],
   [
    1574,
    "741f",
    "je",
    "0x1501cdd7"
   ],
   [
    1576,
    "8d85f8feffff",
    "lea",
    "eax, [ebp - 0x108]"
   ],
   [
    1582,
    "50",
    "push",
    "eax"
   ],
   [
    1583,
    "6a0f",
    "push",
    "0xf"
   ],
   [
    1585,
    "6804010000",
    "push",
    "0x104"
   ],
   [
    1590,
    "8d9530e2ffff",
    "lea",
    "edx, [ebp - 0x1dd0]"
   ],
   [
    1596,
    "8d8db4e3ffff",
    "lea",
    "ecx, [ebp - 0x1c4c]"
   ],
   [
    1602,
    "e829eaffff",
    "call",
    "0x1501b800"
   ],
   [
    1607,
    "e874bafeff",
    "call",
    "0x15008850"
   ],
   [
    1612,
    "833d70c1041500",
    "cmp",
    "dword ptr [0x1504c170], 0"
   ],
   [
    1619,
    "0f84b9000000",
    "je",
    "0x1501cea2"
   ],
   [
    1625,
    "6803010000",
    "push",
    "0x103"
   ],
   [
    1630,
    "8d85f9feffff",
    "lea",
    "eax, [ebp - 0x107]"
   ],
   [
    1636,
    "c685f8feffff00",
    "mov",
    "byte ptr [ebp - 0x108], 0"
   ],
   [
    1643,
    "6a00",
    "push",
    "0"
   ],
   [
    1645,
    "50",
    "push",
    "eax"
   ],
   [
    1646,
    "e8d11d0200",
    "call",
    "0x1503ebd4"
   ],
   [
    1651,
    "83c40c",
    "add",
    "esp, 0xc"
   ],
   [
    1654,
    "8d85a4e3ffff",
    "lea",
    "eax, [ebp - 0x1c5c]"
   ],
   [
    1660,
    "50",
    "push",
    "eax"
   ],
   [
    1661,
    "ff1534110415",
    "call",
    "dword ptr [0x15041134]"
   ],
   [
    1667,
    "6803010000",
    "push",
    "0x103"
   ],
   [
    1672,
    "8d8571e2ffff",
    "lea",
    "eax, [ebp - 0x1d8f]"
   ],
   [
    1678,
    "c68570e2ffff00",
    "mov",
    "byte ptr [ebp - 0x1d90], 0"
   ],
   [
    1685,
    "6a00",
    "push",
    "0"
   ],
   [
    1687,
    "50",
    "push",
    "eax"
   ],
   [
    1688,
    "e8a71d0200",
    "call",
    "0x1503ebd4"
   ],
   [
    1693,
    "83c40c",
    "add",
    "esp, 0xc"
   ],
   [
    1696,
    "8d8570e2ffff",
    "lea",
    "eax, [ebp - 0x1d90]"
   ],
   [
    1702,
    "ba08360415",
    "mov",
    "edx, 0x15043608"
   ],
   [
    1707,
    "8bca",
    "mov",
    "ecx, edx"
   ],
   [
    1709,
    "6804010000",
    "push",
    "0x104"
   ],
   [
    1714,
    "50",
    "push",
    "eax"
   ],
   [
    1715,
    "8d85a4e3ffff",
    "lea",
    "eax, [ebp - 0x1c5c]"
   ],
   [
    1721,
    "50",
    "push",
    "eax"
   ],
   [
    1722,
    "e8f1eeffff",
    "call",
    "0x1501bd40"
   ],
   [
    1727,
    "6804010000",
    "push",
    "0x104"
   ],
   [
    1732,
    "8d95f8feffff",
    "lea",
    "edx, [ebp - 0x108]"
   ],
   [
    1738,
    "8d8d70e2ffff",
    "lea",
    "ecx, [ebp - 0x1d90]"
   ],
   [
    1744,
    "e85beeffff",
    "call",
    "0x1501bcc0"
   ],
   [
    1749,
    "ba04010000",
    "mov",
    "edx, 0x104"
   ],
   [
    1754,
    "8d8df8feffff",
    "lea",
    "ecx, [ebp - 0x108]"
   ],
   [
    1760,
    "e84bf4ffff",
    "call",
    "0x1501c2c0"
   ],
   [
    1765,
    "6804010000",
    "push",
    "0x104"
   ],
   [
    1770,
    "ffb530e2ffff",
    "push",
    "dword ptr [ebp - 0x1dd0]"
   ],
   [
    1776,
    "8d85b4e3ffff",
    "lea",
    "eax, [ebp - 0x1c4c]"
   ],
   [
    1782,
    "8bd3",
    "mov",
    "edx, ebx"
   ],
   [
    1784,
    "50",
    "push",
    "eax"
   ],
   [
    1785,
    "ffb528e2ffff",
    "push",
    "dword ptr [ebp - 0x1dd8]"
   ],
   [
    1791,
    "8d85f8fdffff",
    "lea",
    "eax, [ebp - 0x208]"
   ],
   [
    1797,
    "50",
    "push",
    "eax"
   ],
   [
    1798,
    "8d8df8feffff",
    "lea",
    "ecx, [ebp - 0x108]"
   ],
   [
    1804,
    "ff1570c10415",
    "call",
    "dword ptr [0x1504c170]"
   ],
   [
    1810,
    "e8e9eaffff",
    "call",
    "0x1501b990"
   ],
   [
    1815,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    1817,
    "8d85f0fbffff",
    "lea",
    "eax, [ebp - 0x410]"
   ],
   [
    1823,
    "747c",
    "je",
    "0x1501cf2d"
   ],
   [
    1825,
    "2bc6",
    "sub",
    "eax, esi"
   ],
   [
    1827,
    "837d1800",
    "cmp",
    "dword ptr [ebp + 0x18], 0"
   ],
   [
    1831,
    "50",
    "push",
    "eax"
   ],
   [
    1832,
    "7444",
    "je",
    "0x1501cefe"
   ],
   [
    1834,
    "b90d000000",
    "mov",
    "ecx, 0xd"
   ],
   [
    1839,
    "e8bcefffff",
    "call",
    "0x1501be80"
   ],
   [
    1844,
    "50",
    "push",
    "eax"
   ],
   [
    1845,
    "56",
    "push",
    "esi"
   ],
   [
    1846,
    "e8f5d70100",
    "call",
    "0x1503a6c0"
   ],
   [
    1851,
    "b803010000",
    "mov",
    "eax, 0x103"
   ],
   [
    1856,
    "c78528e2ffff30000000",
    "mov",
    "dword ptr [ebp - 0x1dd8], 0x30"
   ],
   [
    1866,
    "898530e2ffff",
    "mov",
    "dword ptr [ebp - 0x1dd0], eax"
   ],
   [
    1872,
    "be07000000",
    "mov",
    "esi, 7"
   ],
   [
    1877,
    "c7852ce2ffff02000000",
    "mov",
    "dword ptr [ebp - 0x1dd4], 2"
   ],
   [
    1887,
    "c78524e2ffff06000000",
    "mov",
    "dword ptr [ebp - 0x1ddc], 6"
   ],
   [
    1897,
    "e9ab000000",
    "jmp",
    "0x1501cfa9"
   ],
   [
    1902,
    "b90c000000",
    "mov",
    "ecx, 0xc"
   ],
   [
    1907,
    "e878efffff",
    "call",
    "0x1501be80"
   ],
   [
    1912,
    "50",
    "push",
    "eax"
   ],
   [
    1913,
    "56",
    "push",
    "esi"
   ],
   [
    1914,
    "e8b1d70100",
    "call",
    "0x1503a6c0"
   ],
   [
    1919,
    "b804010000",
    "mov",
    "eax, 0x104"
   ],
   [
    1924,
    "c78524e2ffff06000000",
    "mov",
    "dword ptr [ebp - 0x1ddc], 6"
   ],
   [
    1934,
    "898530e2ffff",
    "mov",
    "dword ptr [ebp - 0x1dd0], eax"
   ],
   [
    1940,
    "be07000000",
    "mov",
    "esi, 7"
   ],
   [
    1945,
    "33c0",
    "xor",
    "eax, eax"
   ],
   [
    1947,
    "eb6c",
    "jmp",
    "0x1501cf99"
   ],
   [
    1949,
    "2bc6",
    "sub",
    "eax, esi"
   ],
   [
    1951,
    "837d1800",
    "cmp",
    "dword ptr [ebp + 0x18], 0"
   ],
   [
    1955,
    "50",
    "push",
    "eax"
   ],
   [
    1956,
    "7441",
    "je",
    "0x1501cf77"
   ],
   [
    1958,
    "b90a000000",
    "mov",
    "ecx, 0xa"
   ],
   [
    1963,
    "e840efffff",
    "call",
    "0x1501be80"
   ],
   [
    1968,
    "50",
    "push",
    "eax"
   ],
   [
    1969,
    "56",
    "push",
    "esi"
   ],
   [
    1970,
    "e879d70100",
    "call",
    "0x1503a6c0"
   ],
   [
    1975,
    "b801010000",
    "mov",
    "eax, 0x101"
   ],
   [
    1980,
    "c78528e2ffff30000000",
    "mov",
    "dword ptr [ebp - 0x1dd8], 0x30"
   ],
   [
    1990,
    "898530e2ffff",
    "mov",
    "dword ptr [ebp - 0x1dd0], eax"
   ],
   [
    1996,
    "be02000000",
    "mov",
    "esi, 2"
   ],
   [
    2001,
    "c7852ce2ffff01000000",
    "mov",
    "dword ptr [ebp - 0x1dd4], 1"
   ],
   [
    2011,
    "c78524e2ffff00000000",
    "mov",
    "dword ptr [ebp - 0x1ddc], 0"
   ],
   [
    2021,
    "eb32",
    "jmp",
    "0x1501cfa9"
   ],
   [
    2023,
    "b909000000",
    "mov",
    "ecx, 9"
   ],
   [
    2028,
    "e8ffeeffff",
    "call",
    "0x1501be80"
   ],
   [
    2033,
    "50",
    "push",
    "eax"
   ],
   [
    2034,
    "56",
    "push",
    "esi"
   ],
   [
    2035,
    "e838d70100",
    "call",
    "0x1503a6c0"
   ],
   [
    2040,
    "33c0",
    "xor",
    "eax, eax"
   ],
   [
    2042,
    "898530e2ffff",
    "mov",
    "dword ptr [ebp - 0x1dd0], eax"
   ],
   [
    2048,
    "898524e2ffff",
    "mov",
    "dword ptr [ebp - 0x1ddc], eax"
   ],
   [
    2054,
    "8d7001",
    "lea",
    "esi, [eax + 1]"
   ],
   [
    2057,
    "89852ce2ffff",
    "mov",
    "dword ptr [ebp - 0x1dd4], eax"
   ],
   [
    2063,
    "c78528e2ffff10000000",
    "mov",
    "dword ptr [ebp - 0x1dd8], 0x10"
   ],
   [
    2073,
    "b980c10415",
    "mov",
    "ecx, 0x1504c180"
   ],
   [
    2078,
    "e8bdf2ffff",
    "call",
    "0x1501c270"
   ],
   [
    2083,
    "8b8530e2ffff",
    "mov",
    "eax, dword ptr [ebp - 0x1dd0]"
   ],
   [
    2089,
    "0b8528e2ffff",
    "or",
    "eax, dword ptr [ebp - 0x1dd8]"
   ],
   [
    2095,
    "0d00200500",
    "or",
    "eax, 0x52000"
   ],
   [
    2100,
    "898530e2ffff",
    "mov",
    "dword ptr [ebp - 0x1dd0], eax"
   ],
   [
    2106,
    "8b852ce2ffff",
    "mov",
    "eax, dword ptr [ebp - 0x1dd4]"
   ],
   [
    2112,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    2114,
    "0f45f0",
    "cmovne",
    "esi, eax"
   ],
   [
    2117,
    "89b520e2ffff",
    "mov",
    "dword ptr [ebp - 0x1de0], esi"
   ],
   [
    2123,
    "8b3598940415",
    "mov",
    "esi, dword ptr [0x15049498]"
   ],
   [
    2129,
    "85f6",
    "test",
    "esi, esi"
   ],
   [
    2131,
    "7e2d",
    "jle",
    "0x1501d012"
   ],
   [
    2133,
    "eb09",
    "jmp",
    "0x1501cff0"
   ],
   [
    2135,
    "8da42400000000",
    "lea",
    "esp, [esp]"
   ],
   [
    2142,
    "8bff",
    "mov",
    "edi, edi"
   ],
   [
    2144,
    "ffb518e2ffff",
    "push",
    "dword ptr [ebp - 0x1de8]"
   ],
   [
    2150,
    "8d85f8fdffff",
    "lea",
    "eax, [ebp - 0x208]"
   ],
   [
    2156,
    "53",
    "push",
    "ebx"
   ],
   [
    2157,
    "57",
    "push",
    "edi"
   ],
   [
    2158,
    "50",
    "push",
    "eax"
   ],
   [
    2159,
    "ff7508",
    "push",
    "dword ptr [ebp + 8]"
   ],
   [
    2162,
    "8b4608",
    "mov",
    "eax, dword ptr [esi + 8]"
   ],
   [
    2165,
    "ffd0",
    "call",
    "eax"
   ],
   [
    2167,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    2169,
    "744a",
    "je",
    "0x1501d055"
   ],
   [
    2171,
    "8b7604",
    "mov",
    "esi, dword ptr [esi + 4]"
   ],
   [
    2174,
    "85f6",
    "test",
    "esi, esi"
   ],
   [
    2176,
    "7fde",
    "jg",
    "0x1501cff0"
   ],
   [
    2178,
    "e899fd0000",
    "call",
    "0x1502cdb0"
   ],
   [
    2183,
    "8bf0",
    "mov",
    "esi, eax"
   ],
   [
    2185,
    "85f6",
    "test",
    "esi, esi"
   ],
   [
    2187,
    "7418",
    "je",
    "0x1501d035"
   ],
   [
    2189,
    "56",
    "push",
    "esi"
   ],
   [
    2190,
    "ff15dc130415",
    "call",
    "dword ptr [0x150413dc]"
   ],
   [
    2196,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    2198,
    "740b",
    "je",
    "0x1501d033"
   ],
   [
    2200,
    "56",
    "push",
    "esi"
   ],
   [
    2201,
    "ff15d0130415",
    "call",
    "dword ptr [0x150413d0]"
   ],
   [
    2207,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    2209,
    "7502",
    "jne",
    "0x1501d035"
   ],
   [
    2211,
    "33f6",
    "xor",
    "esi, esi"
   ],
   [
    2213,
    "8b8530e2ffff",
    "mov",
    "eax, dword ptr [ebp - 0x1dd0]"
   ],
   [
    2219,
    "50",
    "push",
    "eax"
   ],
   [
    2220,
    "8d85f4fcffff",
    "lea",
    "eax, [ebp - 0x30c]"
   ],
   [
    2226,
    "50",
    "push",
    "eax"
   ],
   [
    2227,
    "8d85f0f3ffff",
    "lea",
    "eax, [ebp - 0xc10]"
   ],
   [
    2233,
    "50",
    "push",
    "eax"
   ],
   [
    2234,
    "56",
    "push",
    "esi"
   ],
   [
    2235,
    "ff1558130415",
    "call",
    "dword ptr [0x15041358]"
   ],
   [
    2241,
    "8bf0",
    "mov",
    "esi, eax"
   ],
   [
    2243,
    "eb06",
    "jmp",
    "0x1501d05b"
   ],
   [
    2245,
    "8bb520e2ffff",
    "mov",
    "esi, dword ptr [ebp - 0x1de0]"
   ],
   [
    2251,
    "6880c10415",
    "push",
    "0x1504c180"
   ],
   [
    2256,
    "ff1524110415",
    "call",
    "dword ptr [0x15041124]"
   ],
   [
    2262,
    "3bb524e2ffff",
    "cmp",
    "esi, dword ptr [ebp - 0x1ddc]"
   ],
   [
    2268,
    "750c",
    "jne",
    "0x1501d07a"
   ],
   [
    2270,
    "e8bde8ffff",
    "call",
    "0x1501b930"
   ],
   [
    2275,
    "b801000000",
    "mov",
    "eax, 1"
   ],
   [
    2280,
    "eb50",
    "jmp",
    "0x1501d0ca"
   ],
   [
    2282,
    "3bb52ce2ffff",
    "cmp",
    "esi, dword ptr [ebp - 0x1dd4]"
   ],
   [
    2288,
    "74f1",
    "je",
    "0x1501d073"
   ],
   [
    2290,
    "c705d8bf041501000000",
    "mov",
    "dword ptr [0x1504bfd8], 1"
   ],
   [
    2300,
    "ff1590110415",
    "call",
    "dword ptr [0x15041190]"
   ],
   [
    2306,
    "8b3504110415",
    "mov",
    "esi, dword ptr [0x15041104]"
   ],
   [
    2312,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    2314,
    "7920",
    "jns",
    "0x1501d0bc"
   ],
   [
    2316,
    "8d8520e2ffff",
    "lea",
    "eax, [ebp - 0x1de0]"
   ],
   [
    2322,
    "50",
    "push",
    "eax"
   ],
   [
    2323,
    "ffd6",
    "call",
    "esi"
   ],
   [
    2325,
    "50",
    "push",
    "eax"
   ],
   [
    2326,
    "ff15a8110415",
    "call",
    "dword ptr [0x150411a8]"
   ],
   [
    2332,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    2334,
    "740c",
    "je",
    "0x1501d0bc"
   ],
   [
    2336,
    "81bd20e2ffff03010000",
    "cmp",
    "dword ptr [ebp - 0x1de0], 0x103"
   ],
   [
    2346,
    "750c",
    "jne",
    "0x1501d0c8"
   ],
   [
    2348,
    "ff751c",
    "push",
    "dword ptr [ebp + 0x1c]"
   ],
   [
    2351,
    "ffd6",
    "call",
    "esi"
   ],
   [
    2353,
    "50",
    "push",
    "eax"
   ],
   [
    2354,
    "ff15a4110415",
    "call",
    "dword ptr [0x150411a4]"
   ],
   [
    2360,
    "33c0",
    "xor",
    "eax, eax"
   ],
   [
    2362,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    2365,
    "5e",
    "pop",
    "esi"
   ],
   [
    2366,
    "5b",
    "pop",
    "ebx"
   ],
   [
    2367,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    2369,
    "c70598c1041500000000",
    "mov",
    "dword ptr [0x1504c198], 0"
   ],
   [
    2379,
    "5f",
    "pop",
    "edi"
   ],
   [
    2380,
    "e8071e0200",
    "call",
    "0x1503eee8"
   ],
   [
    2385,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    2387,
    "5d",
    "pop",
    "ebp"
   ],
   [
    2388,
    "c21800",
    "ret",
    "0x18"
   ],
   [
    2391,
    "90",
    "nop",
    ""
   ],
   [
    2392,
    "56",
    "push",
    "esi"
   ],
   [
    2393,
    "ca0115",
    "retf",
    "0x1501"
   ],
   [
    2396,
    "4f",
    "dec",
    "edi"
   ],
   [
    2397,
    "ca0115",
    "retf",
    "0x1501"
   ],
   [
    2400,
    "48",
    "dec",
    "eax"
   ],
   [
    2401,
    "ca0115",
    "retf",
    "0x1501"
   ],
   [
    2404,
    "41",
    "inc",
    "ecx"
   ],
   [
    2405,
    "ca0115",
    "retf",
    "0x1501"
   ],
   [
    2408,
    "21ca",
    "and",
    "edx, ecx"
   ],
   [
    2410,
    "0115cccccccc",
    "add",
    "dword ptr [0xcccccccc], edx"
   ],
   [
    2416,
    "55",
    "push",
    "ebp"
   ],
   [
    2417,
    "8bec",
    "mov",
    "ebp, esp"
   ],
   [
    2419,
    "81ec04080000",
    "sub",
    "esp, 0x804"
   ],
   [
    2425,
    "a100970415",
    "mov",
    "eax, dword ptr [0x15049700]"
   ],
   [
    2430,
    "33c5",
    "xor",
    "eax, ebp"
   ],
   [
    2432,
    "8945fc",
    "mov",
    "dword ptr [ebp - 4], eax"
   ],
   [
    2435,
    "56",
    "push",
    "esi"
   ],
   [
    2436,
    "8b750c",
    "mov",
    "esi, dword ptr [ebp + 0xc]"
   ],
   [
    2439,
    "8d4520",
    "lea",
    "eax, [ebp + 0x20]"
   ],
   [
    2442,
    "50",
    "push",
    "eax"
   ],
   [
    2443,
    "ff751c",
    "push",
    "dword ptr [ebp + 0x1c]"
   ],
   [
    2446,
    "8d85fcf7ffff",
    "lea",
    "eax, [ebp - 0x804]"
   ],
   [
    2452,
    "68ff070000",
    "push",
    "0x7ff"
   ],
   [
    2457,
    "50",
    "push",
    "eax"
   ],
   [
    2458,
    "ff1598120415",
    "call",
    "dword ptr [0x15041298]"
   ],
   [
    2464,
    "83c410",
    "add",
    "esp, 0x10"
   ],
   [
    2467,
    "c645fb00",
    "mov",
    "byte ptr [ebp - 5], 0"
   ],
   [
    2471,
    "8d85fcf7ffff",
    "lea",
    "eax, [ebp - 0x804]"
   ],
   [
    2477,
    "ff7518",
    "push",
    "dword ptr [ebp + 0x18]"
   ],
   [
    2480,
    "ff7514",
    "push",
    "dword ptr [ebp + 0x14]"
   ],
   [
    2483,
    "50",
    "push",
    "eax"
   ],
   [
    2484,
    "ff7510",
    "push",
    "dword ptr [ebp + 0x10]"
   ],
   [
    2487,
    "56",
    "push",
    "esi"
   ],
   [
    2488,
    "ff7508",
    "push",
    "dword ptr [ebp + 8]"
   ],
   [
    2491,
    "e840f6ffff",
    "call",
    "0x1501c790"
   ],
   [
    2496,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    2499,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    2501,
    "5e",
    "pop",
    "esi"
   ],
   [
    2502,
    "e88d1d0200",
    "call",
    "0x1503eee8"
   ],
   [
    2507,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    2509,
    "5d",
    "pop",
    "ebp"
   ],
   [
    2510,
    "c3",
    "ret",
    ""
   ]
  ],
  "0x15023ca0": [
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
    "81ec44010000",
    "sub",
    "esp, 0x144"
   ],
   [
    9,
    "a100970415",
    "mov",
    "eax, dword ptr [0x15049700]"
   ],
   [
    14,
    "33c5",
    "xor",
    "eax, ebp"
   ],
   [
    16,
    "8945fc",
    "mov",
    "dword ptr [ebp - 4], eax"
   ],
   [
    19,
    "8b4508",
    "mov",
    "eax, dword ptr [ebp + 8]"
   ],
   [
    22,
    "53",
    "push",
    "ebx"
   ],
   [
    23,
    "56",
    "push",
    "esi"
   ],
   [
    24,
    "8bf1",
    "mov",
    "esi, ecx"
   ],
   [
    26,
    "8985c0feffff",
    "mov",
    "dword ptr [ebp - 0x140], eax"
   ],
   [
    32,
    "57",
    "push",
    "edi"
   ],
   [
    33,
    "56",
    "push",
    "esi"
   ],
   [
    34,
    "8bda",
    "mov",
    "ebx, edx"
   ],
   [
    36,
    "89b5bcfeffff",
    "mov",
    "dword ptr [ebp - 0x144], esi"
   ],
   [
    42,
    "e8816e0100",
    "call",
    "0x1503ab50"
   ],
   [
    47,
    "6804010000",
    "push",
    "0x104"
   ],
   [
    52,
    "8bf8",
    "mov",
    "edi, eax"
   ],
   [
    54,
    "8d85f8feffff",
    "lea",
    "eax, [ebp - 0x108]"
   ],
   [
    60,
    "56",
    "push",
    "esi"
   ],
   [
    61,
    "50",
    "push",
    "eax"
   ],
   [
    62,
    "e8dd690100",
    "call",
    "0x1503a6c0"
   ],
   [
    67,
    "80bc3df7feffff5c",
    "cmp",
    "byte ptr [ebp + edi - 0x109], 0x5c"
   ],
   [
    75,
    "741d",
    "je",
    "0x15023d0a"
   ],
   [
    77,
    "c6843df8feffff5c",
    "mov",
    "byte ptr [ebp + edi - 0x108], 0x5c"
   ],
   [
    85,
    "47",
    "inc",
    "edi"
   ],
   [
    86,
    "81ff04010000",
    "cmp",
    "edi, 0x104"
   ],
   [
    92,
    "0f835c020000",
    "jae",
    "0x15023f5e"
   ],
   [
    98,
    "c6843df8feffff00",
    "mov",
    "byte ptr [ebp + edi - 0x108], 0"
   ],
   [
    106,
    "b804010000",
    "mov",
    "eax, 0x104"
   ],
   [
    111,
    "8db5f8feffff",
    "lea",
    "esi, [ebp - 0x108]"
   ],
   [
    117,
    "2bc7",
    "sub",
    "eax, edi"
   ],
   [
    119,
    "03f7",
    "add",
    "esi, edi"
   ],
   [
    121,
    "50",
    "push",
    "eax"
   ],
   [
    122,
    "53",
    "push",
    "ebx"
   ],
   [
    123,
    "56",
    "push",
    "esi"
   ],
   [
    124,
    "e89f690100",
    "call",
    "0x1503a6c0"
   ],
   [
    129,
    "8d85f8feffff",
    "lea",
    "eax, [ebp - 0x108]"
   ],
   [
    135,
    "50",
    "push",
    "eax"
   ],
   [
    136,
    "e8236e0100",
    "call",
    "0x1503ab50"
   ],
   [
    141,
    "8bd8",
    "mov",
    "ebx, eax"
   ],
   [
    143,
    "8985c4feffff",
    "mov",
    "dword ptr [ebp - 0x13c], eax"
   ],
   [
    149,
    "80bc1df7feffff5c",
    "cmp",
    "byte ptr [ebp + ebx - 0x109], 0x5c"
   ],
   [
    157,
    "7423",
    "je",
    "0x15023d62"
   ],
   [
    159,
    "c6841df8feffff5c",
    "mov",
    "byte ptr [ebp + ebx - 0x108], 0x5c"
   ],
   [
    167,
    "43",
    "inc",
    "ebx"
   ],
   [
    168,
    "899dc4feffff",
    "mov",
    "dword ptr [ebp - 0x13c], ebx"
   ],
   [
    174,
    "81fb04010000",
    "cmp",
    "ebx, 0x104"
   ],
   [
    180,
    "0f8304020000",
    "jae",
    "0x15023f5e"
   ],
   [
    186,
    "c6841df8feffff00",
    "mov",
    "byte ptr [ebp + ebx - 0x108], 0"
   ],
   [
    194,
    "ffb5c0feffff",
    "push",
    "dword ptr [ebp - 0x140]"
   ],
   [
    200,
    "e8f326ffff",
    "call",
    "0x15016460"
   ],
   [
    205,
    "8bf8",
    "mov",
    "edi, eax"
   ],
   [
    207,
    "85ff",
    "test",
    "edi, edi"
   ],
   [
    209,
    "0f84d4010000",
    "je",
    "0x15023f4b"
   ],
   [
    215,
    "eb07",
    "jmp",
    "0x15023d80"
   ],
   [
    217,
    "8da42400000000",
    "lea",
    "esp, [esp]"
   ],
   [
    224,
    "68ffffff7f",
    "push",
    "0x7fffffff"
   ],
   [
    229,
    "6858390415",
    "push",
    "0x15043958"
   ],
   [
    234,
    "57",
    "push",
    "edi"
   ],
   [
    235,
    "e8b0680100",
    "call",
    "0x1503a640"
   ],
   [
    240,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    242,
    "0f849e010000",
    "je",
    "0x15023f36"
   ],
   [
    248,
    "68ffffff7f",
    "push",
    "0x7fffffff"
   ],
   [
    253,
    "685c390415",
    "push",
    "0x1504395c"
   ],
   [
    258,
    "57",
    "push",
    "edi"
   ],
   [
    259,
    "e898680100",
    "call",
    "0x1503a640"
   ],
   [
    264,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    266,
    "0f8486010000",
    "je",
    "0x15023f36"
   ],
   [
    272,
    "b804010000",
    "mov",
    "eax, 0x104"
   ],
   [
    277,
    "2bc3",
    "sub",
    "eax, ebx"
   ],
   [
    279,
    "50",
    "push",
    "eax"
   ],
   [
    280,
    "8d85f8feffff",
    "lea",
    "eax, [ebp - 0x108]"
   ],
   [
    286,
    "57",
    "push",
    "edi"
   ],
   [
    287,
    "03c3",
    "add",
    "eax, ebx"
   ],
   [
    289,
    "50",
    "push",
    "eax"
   ],
   [
    290,
    "e8f9680100",
    "call",
    "0x1503a6c0"
   ],
   [
    295,
    "8d85c8feffff",
    "lea",
    "eax, [ebp - 0x138]"
   ],
   [
    301,
    "50",
    "push",
    "eax"
   ],
   [
    302,
    "8d85f8feffff",
    "lea",
    "eax, [ebp - 0x108]"
   ],
   [
    308,
    "50",
    "push",
    "eax"
   ],
   [
    309,
    "ff15a8120415",
    "call",
    "dword ptr [0x150412a8]"
   ],
   [
    315,
    "83c408",
    "add",
    "esp, 8"
   ],
   [
    318,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    320,
    "0f8550010000",
    "jne",
    "0x15023f36"
   ],
   [
    326,
    "8b85cefeffff",
    "mov",
    "eax, dword ptr [ebp - 0x132]"
   ],
   [
    332,
    "a900400000",
    "test",
    "eax, 0x4000"
   ],
   [
    337,
    "7452",
    "je",
    "0x15023e45"
   ],
   [
    339,
    "803dc0c5041500",
    "cmp",
    "byte ptr [0x1504c5c0], 0"
   ],
   [
    346,
    "741a",
    "je",
    "0x15023e16"
   ],
   [
    348,
    "56",
    "push",
    "esi"
   ],
   [
    349,
    "e84e6d0100",
    "call",
    "0x1503ab50"
   ],
   [
    354,
    "50",
    "push",
    "eax"
   ],
   [
    355,
    "68c0c50415",
    "push",
    "0x1504c5c0"
   ],
   [
    360,
    "56",
    "push",
    "esi"
   ],
   [
    361,
    "e832680100",
    "call",
    "0x1503a640"
   ],
   [
    366,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    368,
    "0f8420010000",
    "je",
    "0x15023f36"
   ],
   [
    374,
    "8d85f8feffff",
    "lea",
    "eax, [ebp - 0x108]"
   ],
   [
    380,
    "50",
    "push",
    "eax"
   ],
   [
    381,
    "e86e25ffff",
    "call",
    "0x15016390"
   ],
   [
    386,
    "8bf8",
    "mov",
    "edi, eax"
   ],
   [
    388,
    "85ff",
    "test",
    "edi, edi"
   ],
   [
    390,
    "0f840a010000",
    "je",
    "0x15023f36"
   ],
   [
    396,
    "8b8dbcfeffff",
    "mov",
    "ecx, dword ptr [ebp - 0x144]"
   ],
   [
    402,
    "8bd6",
    "mov",
    "edx, esi"
   ],
   [
    404,
    "57",
    "push",
    "edi"
   ],
   [
    405,
    "e866feffff",
    "call",
    "0x15023ca0"
   ],
   [
    410,
    "57",
    "push",
    "edi"
   ],
   [
    411,
    "e82025ffff",
    "call",
    "0x15016360"
   ],
   [
    416,
    "e9f1000000",
    "jmp",
    "0x15023f36"
   ],
   [
    421,
    "a900800000",
    "test",
    "eax, 0x8000"
   ],
   [
    426,
    "0f84e6000000",
    "je",
    "0x15023f36"
   ],
   [
    432,
    "b22e",
    "mov",
    "dl, 0x2e"
   ],
   [
    434,
    "8d8df8feffff",
    "lea",
    "ecx, [ebp - 0x108]"
   ],
   [
    440,
    "e8b3670100",
    "call",
    "0x1503a610"
   ],
   [
    445,
    "68e6000000",
    "push",
    "0xe6"
   ],
   [
    450,
    "8bf8",
    "mov",
    "edi, eax"
   ],
   [
    452,
    "8d85f8feffff",
    "lea",
    "eax, [ebp - 0x108]"
   ],
   [
    458,
    "6838390415",
    "push",
    "0x15043938"
   ],
   [
    463,
    "50",
    "push",
    "eax"
   ],
   [
    464,
    "e89b690100",
    "call",
    "0x1503a810"
   ],
   [
    469,
    "8bd8",
    "mov",
    "ebx, eax"
   ],
   [
    471,
    "85ff",
    "test",
    "edi, edi"
   ],
   [
    473,
    "747c",
    "je",
    "0x15023ef7"
   ],
   [
    475,
    "68ffffff7f",
    "push",
    "0x7fffffff"
   ],
   [
    480,
    "6860390415",
    "push",
    "0x15043960"
   ],
   [
    485,
    "57",
    "push",
    "edi"
   ],
   [
    486,
    "e8f5670100",
    "call",
    "0x1503a680"
   ],
   [
    491,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    493,
    "752a",
    "jne",
    "0x15023eb9"
   ],
   [
    495,
    "56",
    "push",
    "esi"
   ],
   [
    496,
    "b970c40415",
    "mov",
    "ecx, 0x1504c470"
   ],
   [
    501,
    "8807",
    "mov",
    "byte ptr [edi], al"
   ],
   [
    503,
    "e8c4190000",
    "call",
    "0x15025860"
   ],
   [
    508,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    510,
    "7557",
    "jne",
    "0x15023ef7"
   ],
   [
    512,
    "50",
    "push",
    "eax"
   ],
   [
    513,
    "50",
    "push",
    "eax"
   ],
   [
    514,
    "56",
    "push",
    "esi"
   ],
   [
    515,
    "b970c40415",
    "mov",
    "ecx, 0x1504c470"
   ],
   [
    520,
    "e8530f0000",
    "call",
    "0x15024e00"
   ],
   [
    525,
    "c7401c01000000",
    "mov",
    "dword ptr [eax + 0x1c], 1"
   ],
   [
    532,
    "895818",
    "mov",
    "dword ptr [eax + 0x18], ebx"
   ],
   [
    535,
    "eb77",
    "jmp",
    "0x15023f30"
   ],
   [
    537,
    "68ffffff7f",
    "push",
    "0x7fffffff"
   ],
   [
    542,
    "6864390415",
    "push",
    "0x15043964"
   ],
   [
    547,
    "57",
    "push",
    "edi"
   ],
   [
    548,
    "e8b7670100",
    "call",
    "0x1503a680"
   ],
   [
    553,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    555,
    "752a",
    "jne",
    "0x15023ef7"
   ],
   [
    557,
    "56",
    "push",
    "esi"
   ],
   [
    558,
    "b970c40415",
    "mov",
    "ecx, 0x1504c470"
   ],
   [
    563,
    "8807",
    "mov",
    "byte ptr [edi], al"
   ],
   [
    565,
    "e886190000",
    "call",
    "0x15025860"
   ],
   [
    570,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    572,
    "7519",
    "jne",
    "0x15023ef7"
   ],
   [
    574,
    "50",
    "push",
    "eax"
   ],
   [
    575,
    "50",
    "push",
    "eax"
   ],
   [
    576,
    "56",
    "push",
    "esi"
   ],
   [
    577,
    "b970c40415",
    "mov",
    "ecx, 0x1504c470"
   ],
   [
    582,
    "e8150f0000",
    "call",
    "0x15024e00"
   ],
   [
    587,
    "c7401c02000000",
    "mov",
    "dword ptr [eax + 0x1c], 2"
   ],
   [
    594,
    "895818",
    "mov",
    "dword ptr [eax + 0x18], ebx"
   ],
   [
    597,
    "eb39",
    "jmp",
    "0x15023f30"
   ],
   [
    599,
    "56",
    "push",
    "esi"
   ],
   [
    600,
    "b970c40415",
    "mov",
    "ecx, 0x1504c470"
   ],
   [
    605,
    "e85e190000",
    "call",
    "0x15025860"
   ],
   [
    610,
    "6a00",
    "push",
    "0"
   ],
   [
    612,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    614,
    "7518",
    "jne",
    "0x15023f20"
   ],
   [
    616,
    "50",
    "push",
    "eax"
   ],
   [
    617,
    "56",
    "push",
    "esi"
   ],
   [
    618,
    "b970c40415",
    "mov",
    "ecx, 0x1504c470"
   ],
   [
    623,
    "e8ec0e0000",
    "call",
    "0x15024e00"
   ],
   [
    628,
    "c7401c00000000",
    "mov",
    "dword ptr [eax + 0x1c], 0"
   ],
   [
    635,
    "895818",
    "mov",
    "dword ptr [eax + 0x18], ebx"
   ],
   [
    638,
    "eb10",
    "jmp",
    "0x15023f30"
   ],
   [
    640,
    "6803010000",
    "push",
    "0x103"
   ],
   [
    645,
    "6838390415",
    "push",
    "0x15043938"
   ],
   [
    650,
    "53",
    "push",
    "ebx"
   ],
   [
    651,
    "e8107f0000",
    "call",
    "0x1502be40"
   ],
   [
    656,
    "8b9dc4feffff",
    "mov",
    "ebx, dword ptr [ebp - 0x13c]"
   ],
   [
    662,
    "ffb5c0feffff",
    "push",
    "dword ptr [ebp - 0x140]"
   ],
   [
    668,
    "e81f25ffff",
    "call",
    "0x15016460"
   ],
   [
    673,
    "8bf8",
    "mov",
    "edi, eax"
   ],
   [
    675,
    "85ff",
    "test",
    "edi, edi"
   ],
   [
    677,
    "0f8535feffff",
    "jne",
    "0x15023d80"
   ],
   [
    683,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    686,
    "5f",
    "pop",
    "edi"
   ],
   [
    687,
    "5e",
    "pop",
    "esi"
   ],
   [
    688,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    690,
    "5b",
    "pop",
    "ebx"
   ],
   [
    691,
    "e890af0100",
    "call",
    "0x1503eee8"
   ],
   [
    696,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    698,
    "5d",
    "pop",
    "ebp"
   ],
   [
    699,
    "c20400",
    "ret",
    "4"
   ],
   [
    702,
    "e8a9ae0100",
    "call",
    "0x1503ee0c"
   ]
  ],
  "0x15025ef0": [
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
    "b80c100000",
    "mov",
    "eax, 0x100c"
   ],
   [
    8,
    "e803900100",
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
    "8b4510",
    "mov",
    "eax, dword ptr [ebp + 0x10]"
   ],
   [
    26,
    "53",
    "push",
    "ebx"
   ],
   [
    27,
    "8b5d08",
    "mov",
    "ebx, dword ptr [ebp + 8]"
   ],
   [
    30,
    "56",
    "push",
    "esi"
   ],
   [
    31,
    "57",
    "push",
    "edi"
   ],
   [
    32,
    "8985f8efffff",
    "mov",
    "dword ptr [ebp - 0x1008], eax"
   ],
   [
    38,
    "33f6",
    "xor",
    "esi, esi"
   ],
   [
    40,
    "8d7b24",
    "lea",
    "edi, [ebx + 0x24]"
   ],
   [
    43,
    "8bcf",
    "mov",
    "ecx, edi"
   ],
   [
    45,
    "89bdf4efffff",
    "mov",
    "dword ptr [ebp - 0x100c], edi"
   ],
   [
    51,
    "e8d8240000",
    "call",
    "0x15028400"
   ],
   [
    56,
    "8b03",
    "mov",
    "eax, dword ptr [ebx]"
   ],
   [
    58,
    "83f804",
    "cmp",
    "eax, 4"
   ],
   [
    61,
    "0f872a010000",
    "ja",
    "0x1502605d"
   ],
   [
    67,
    "ff24857c600215",
    "jmp",
    "dword ptr [eax*4 + 0x1502607c]"
   ],
   [
    74,
    "8b4514",
    "mov",
    "eax, dword ptr [ebp + 0x14]"
   ],
   [
    77,
    "83e800",
    "sub",
    "eax, 0"
   ],
   [
    80,
    "740e",
    "je",
    "0x15025f50"
   ],
   [
    82,
    "48",
    "dec",
    "eax"
   ],
   [
    83,
    "7407",
    "je",
    "0x15025f4c"
   ],
   [
    85,
    "48",
    "dec",
    "eax"
   ],
   [
    86,
    "7519",
    "jne",
    "0x15025f61"
   ],
   [
    88,
    "6a02",
    "push",
    "2"
   ],
   [
    90,
    "eb06",
    "jmp",
    "0x15025f52"
   ],
   [
    92,
    "6a01",
    "push",
    "1"
   ],
   [
    94,
    "eb02",
    "jmp",
    "0x15025f52"
   ],
   [
    96,
    "6a00",
    "push",
    "0"
   ],
   [
    98,
    "ff750c",
    "push",
    "dword ptr [ebp + 0xc]"
   ],
   [
    101,
    "ff7304",
    "push",
    "dword ptr [ebx + 4]"
   ],
   [
    104,
    "ff1578120415",
    "call",
    "dword ptr [0x15041278]"
   ],
   [
    110,
    "83c40c",
    "add",
    "esp, 0xc"
   ],
   [
    113,
    "ff7304",
    "push",
    "dword ptr [ebx + 4]"
   ],
   [
    116,
    "ff1574120415",
    "call",
    "dword ptr [0x15041274]"
   ],
   [
    122,
    "83c404",
    "add",
    "esp, 4"
   ],
   [
    125,
    "e9e9000000",
    "jmp",
    "0x1502605b"
   ],
   [
    130,
    "8b4514",
    "mov",
    "eax, dword ptr [ebp + 0x14]"
   ],
   [
    133,
    "83e800",
    "sub",
    "eax, 0"
   ],
   [
    136,
    "740c",
    "je",
    "0x15025f86"
   ],
   [
    138,
    "48",
    "dec",
    "eax"
   ],
   [
    139,
    "0f8591000000",
    "jne",
    "0x15026012"
   ],
   [
    145,
    "8b7d0c",
    "mov",
    "edi, dword ptr [ebp + 0xc]"
   ],
   [
    148,
    "eb46",
    "jmp",
    "0x15025fcc"
   ],
   [
    150,
    "8b4320",
    "mov",
    "eax, dword ptr [ebx + 0x20]"
   ],
   [
    153,
    "8b7d0c",
    "mov",
    "edi, dword ptr [ebp + 0xc]"
   ],
   [
    156,
    "3bf8",
    "cmp",
    "edi, eax"
   ],
   [
    158,
    "7d3a",
    "jge",
    "0x15025fca"
   ],
   [
    160,
    "8b4b1c",
    "mov",
    "ecx, dword ptr [ebx + 0x1c]"
   ],
   [
    163,
    "e808d8fdff",
    "call",
    "0x150037a0"
   ],
   [
    168,
    "8b431c",
    "mov",
    "eax, dword ptr [ebx + 0x1c]"
   ],
   [
    171,
    "bac02c0415",
    "mov",
    "edx, 0x15042cc0"
   ],
   [
    176,
    "6a38",
    "push",
    "0x38"
   ],
   [
    178,
    "897004",
    "mov",
    "dword ptr [eax + 4], esi"
   ],
   [
    181,
    "8b4b1c",
    "mov",
    "ecx, dword ptr [ebx + 0x1c]"
   ],
   [
    184,
    "8b4318",
    "mov",
    "eax, dword ptr [ebx + 0x18]"
   ],
   [
    187,
    "8901",
    "mov",
    "dword ptr [ecx], eax"
   ],
   [
    189,
    "8b4b1c",
    "mov",
    "ecx, dword ptr [ebx + 0x1c]"
   ],
   [
    192,
    "e89bd9fdff",
    "call",
    "0x15003950"
   ],
   [
    197,
    "6a00",
    "push",
    "0"
   ],
   [
    199,
    "6a18",
    "push",
    "0x18"
   ],
   [
    201,
    "ff7304",
    "push",
    "dword ptr [ebx + 4]"
   ],
   [
    204,
    "ff1578120415",
    "call",
    "dword ptr [0x15041278]"
   ],
   [
    210,
    "83c40c",
    "add",
    "esp, 0xc"
   ],
   [
    213,
    "897320",
    "mov",
    "dword ptr [ebx + 0x20], esi"
   ],
   [
    216,
    "eb02",
    "jmp",
    "0x15025fcc"
   ],
   [
    218,
    "2bf8",
    "sub",
    "edi, eax"
   ],
   [
    220,
    "85ff",
    "test",
    "edi, edi"
   ],
   [
    222,
    "7e3f",
    "jle",
    "0x1502600f"
   ],
   [
    224,
    "33f6",
    "xor",
    "esi, esi"
   ],
   [
    226,
    "85ff",
    "test",
    "edi, edi"
   ],
   [
    228,
    "7e39",
    "jle",
    "0x1502600f"
   ],
   [
    230,
    "8bc7",
    "mov",
    "eax, edi"
   ],
   [
    232,
    "2bc6",
    "sub",
    "eax, esi"
   ],
   [
    234,
    "3d00100000",
    "cmp",
    "eax, 0x1000"
   ],
   [
    239,
    "7607",
    "jbe",
    "0x15025fe8"
   ],
   [
    241,
    "b800100000",
    "mov",
    "eax, 0x1000"
   ],
   [
    246,
    "eb04",
    "jmp",
    "0x15025fec"
   ],
   [
    248,
    "8bc7",
    "mov",
    "eax, edi"
   ],
   [
    250,
    "2bc6",
    "sub",
    "eax, esi"
   ],
   [
    252,
    "8d8df8efffff",
    "lea",
    "ecx, [ebp - 0x1008]"
   ],
   [
    258,
    "51",
    "push",
    "ecx"
   ],
   [
    259,
    "50",
    "push",
    "eax"
   ],
   [
    260,
    "8d95fcefffff",
    "lea",
    "edx, [ebp - 0x1004]"
   ],
   [
    266,
    "8bcb",
    "mov",
    "ecx, ebx"
   ],
   [
    268,
    "e8efe3ffff",
    "call",
    "0x150243f0"
   ],
   [
    273,
    "85c0",
    "test",
    "eax, eax"
   ],
   [
    275,
    "7412",
    "je",
    "0x15026017"
   ],
   [
    277,
    "03b5f8efffff",
    "add",
    "esi, dword ptr [ebp - 0x1008]"
   ],
   [
    283,
    "3bf7",
    "cmp",
    "esi, edi"
   ],
   [
    285,
    "7cc7",
    "jl",
    "0x15025fd6"
   ],
   [
    287,
    "8d7b24",
    "lea",
    "edi, [ebx + 0x24]"
   ],
   [
    290,
    "8b7320",
    "mov",
    "esi, dword ptr [ebx + 0x20]"
   ],
   [
    293,
    "eb46",
    "jmp",
    "0x1502605d"
   ],
   [
    295,
    "8b8df4efffff",
    "mov",
    "ecx, dword ptr [ebp - 0x100c]"
   ],
   [
    301,
    "e87e300000",
    "call",
    "0x150290a0"
   ],
   [
    306,
    "5f",
    "pop",
    "edi"
   ],
   [
    307,
    "5e",
    "pop",
    "esi"
   ],
   [
    308,
    "33c0",
    "xor",
    "eax, eax"
   ],
   [
    310,
    "5b",
    "pop",
    "ebx"
   ],
   [
    311,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    314,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    316,
    "e8b78e0100",
    "call",
    "0x1503eee8"
   ],
   [
    321,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    323,
    "5d",
    "pop",
    "ebp"
   ],
   [
    324,
    "c21000",
    "ret",
    "0x10"
   ],
   [
    327,
    "ff7514",
    "push",
    "dword ptr [ebp + 0x14]"
   ],
   [
    330,
    "ffb5f8efffff",
    "push",
    "dword ptr [ebp - 0x1008]"
   ],
   [
    336,
    "ff750c",
    "push",
    "dword ptr [ebp + 0xc]"
   ],
   [
    339,
    "ff733c",
    "push",
    "dword ptr [ebx + 0x3c]"
   ],
   [
    342,
    "e865d7ffff",
    "call",
    "0x150237b0"
   ],
   [
    347,
    "eb0e",
    "jmp",
    "0x1502605b"
   ],
   [
    349,
    "ff7514",
    "push",
    "dword ptr [ebp + 0x14]"
   ],
   [
    352,
    "8b550c",
    "mov",
    "edx, dword ptr [ebp + 0xc]"
   ],
   [
    355,
    "8b4b40",
    "mov",
    "ecx, dword ptr [ebx + 0x40]"
   ],
   [
    358,
    "e8558a0100",
    "call",
    "0x1503eab0"
   ],
   [
    363,
    "8bf0",
    "mov",
    "esi, eax"
   ],
   [
    365,
    "8bcf",
    "mov",
    "ecx, edi"
   ],
   [
    367,
    "e83c300000",
    "call",
    "0x150290a0"
   ],
   [
    372,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    375,
    "8bc6",
    "mov",
    "eax, esi"
   ],
   [
    377,
    "5f",
    "pop",
    "edi"
   ],
   [
    378,
    "5e",
    "pop",
    "esi"
   ],
   [
    379,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    381,
    "5b",
    "pop",
    "ebx"
   ],
   [
    382,
    "e8758e0100",
    "call",
    "0x1503eee8"
   ],
   [
    387,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    389,
    "5d",
    "pop",
    "ebp"
   ],
   [
    390,
    "c21000",
    "ret",
    "0x10"
   ],
   [
    393,
    "8d4900",
    "lea",
    "ecx, [ecx]"
   ],
   [
    396,
    "3a5f02",
    "cmp",
    "bl, byte ptr [edi + 2]"
   ],
   [
    399,
    "15725f0215",
    "adc",
    "eax, 0x15025f72"
   ],
   [
    404,
    "37",
    "aaa",
    ""
   ],
   [
    405,
    "60",
    "pushal",
    ""
   ],
   [
    406,
    "021537600215",
    "add",
    "dl, byte ptr [0x15026037]"
   ],
   [
    412,
    "4d",
    "dec",
    "ebp"
   ],
   [
    413,
    "60",
    "pushal",
    ""
   ],
   [
    414,
    "021556578bf9",
    "add",
    "dl, byte ptr [0xf98b5756]"
   ],
   [
    420,
    "8b5708",
    "mov",
    "edx, dword ptr [edi + 8]"
   ],
   [
    423,
    "85d2",
    "test",
    "edx, edx"
   ],
   [
    425,
    "7e35",
    "jle",
    "0x150260d0"
   ],
   [
    427,
    "8b07",
    "mov",
    "eax, dword ptr [edi]"
   ],
   [
    429,
    "03c2",
    "add",
    "eax, edx"
   ],
   [
    431,
    "8b30",
    "mov",
    "esi, dword ptr [eax]"
   ],
   [
    433,
    "85f6",
    "test",
    "esi, esi"
   ],
   [
    435,
    "74ef",
    "je",
    "0x15026094"
   ],
   [
    437,
    "8b5004",
    "mov",
    "edx, dword ptr [eax + 4]"
   ],
   [
    440,
    "85d2",
    "test",
    "edx, edx"
   ],
   [
    442,
    "7f04",
    "jg",
    "0x150260b0"
   ],
   [
    444,
    "f7d2",
    "not",
    "edx"
   ],
   [
    446,
    "eb07",
    "jmp",
    "0x150260b7"
   ],
   [
    448,
    "8bc8",
    "mov",
    "ecx, eax"
   ],
   [
    450,
    "2b4e04",
    "sub",
    "ecx, dword ptr [esi + 4]"
   ],
   [
    453,
    "03d1",
    "add",
    "edx, ecx"
   ],
   [
    455,
    "8932",
    "mov",
    "dword ptr [edx], esi"
   ],
   [
    457,
    "8b10",
    "mov",
    "edx, dword ptr [eax]"
   ],
   [
    459,
    "8b4804",
    "mov",
    "ecx, dword ptr [eax + 4]"
   ],
   [
    462,
    "894a04",
    "mov",
    "dword ptr [edx + 4], ecx"
   ],
   [
    465,
    "c70000000000",
    "mov",
    "dword ptr [eax], 0"
   ],
   [
    471,
    "c7400400000000",
    "mov",
    "dword ptr [eax + 4], 0"
   ],
   [
    478,
    "ebc4",
    "jmp",
    "0x15026094"
   ],
   [
    480,
    "5f",
    "pop",
    "edi"
   ],
   [
    481,
    "5e",
    "pop",
    "esi"
   ],
   [
    482,
    "c3",
    "ret",
    ""
   ]
  ]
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

    A("[S1] R313 既钉零漂移承 8 件（extent/census/calls/gates live==PIN）")
    for key in PIN["ORDER9"]:
        head = int(key, 16)
        p, _ = pin(head - image_base)
        RP = PIN["NEWT9_R313"][key]
        for f in ("start", "end", "size", "insns_n", "form", "sha256", "pre_cc", "post_cc", "head8"):
            check(p[f] == RP[f], "%s %s" % (key, f))
        A("  0x%s  %dB  %d insns  form=%s  pre=%d  head8=%s  sha %s…＝R313 既钉零漂移承" % (
            key[2:], p["size"], p["insns_n"], p["form"], p["pre_cc"], p["head8"], p["sha256"][:12]))

    A("[S2] 8 件全 SEQ 逐句清单（live==PIN 四字段全行恒等·本刀新钉面）")
    tot = 0
    for key in PIN["SEQ9_TARGETS"]:
        head = int(key, 16)
        insns, _, _ = body_walk(head - image_base)
        ps = PIN["SEQ_FULL"][key]
        ok = check(len(insns) == len(ps), "SEQ %s count" % key)
        for (o, h, m, op), (po, ph, pm, pop_) in zip(insns, ps):
            if not check(o == po and h == ph and m == pm and op == pop_, "SEQ %s off %d" % (key, o)):
                break
        tot += len(insns)
        A("  0x%s  %d 条全行恒等" % (key[2:], len(insns)))
    check(tot == sum(len(PIN["SEQ_FULL"][k]) for k in PIN["SEQ9_TARGETS"]) == 1736,
          "S2 total %d != 1736" % tot)
    A("  合计 %d 条＝8 件 insns_n 和恒等（大件 4＋中体 4＝R313 沿留①②兑现面）" % tot)

    A("[S3] 8 件 census 三通道（R313 既钉零漂移承·live==PIN）")
    for key in PIN["ORDER9"]:
        head = int(key, 16)
        e8, e9, dw = census(head)
        P = PIN["CEN"][key]
        check(["0x%x" % (image_base + s) for s in e8] == P["e8"], "CEN %s E8" % key)
        check(["0x%x" % (image_base + s) for s in e9] == P["e9"], "CEN %s E9" % key)
        check(dw == P["dw"], "CEN %s dw" % key)
        od = PIN["ORDID"][key]
        A("  0x%s  E8=%d  E9=%d  dw=%d%s" % (key[2:], len(e8), len(e9), len(dw),
          ("  Storm!#%s" % "/".join(str(x) for x in od)) if od else ""))

    A("[S4] ord 承（1c790=#461/25ef0=#191 live＋e0033/e0006 名表·live==PIN）")
    base, nfuncs, nnames, ord2va = export_table()
    BE = PIN["EXPORT_INFO"]
    check(base == BE["base"], "export base")
    check(nfuncs == BE["nfuncs"], "export nfuncs")
    check(nnames == BE["nnames"], "export nnames")
    A("  导出表 Base=%d  NumFuncs=%d  Named=%d（live==PIN 机械重解析）" % (base, nfuncs, nnames))
    OJ = PIN["ORD_JOIN"]
    for key, od in (("0x1501c790", 461), ("0x15025ef0", 191)):
        rva = int(key, 16) - image_base
        ords = sorted(o for o, r in ord2va.items() if r == rva)
        check(ords == OJ[key]["live"] == [od], "%s live ord" % key)
        check(OJ[key]["e0033_va"] == int(key, 16), "%s e0033 VA" % key)
    check(OJ["0x15025ef0"]["e0033_name"] == "?SetFilePointer@SFile@@SGKPAV1@JPAJK@Z", "25ef0 e0033 name")
    check(OJ["0x15025ef0"]["e0006_name"] == "?SetFilePointer@SFile@@SGKPAV1@JPAJK@Z", "25ef0 e0006 name")
    for key in PIN["ORDER9"]:
        if key in ("0x1501c790", "0x15025ef0"):
            continue
        rva = int(key, 16) - image_base
        ords = sorted(o for o, r in ord2va.items() if r == rva)
        check(ords == sorted(PIN["ORDID"][key]) == [], "ORDID %s" % key)
    A("  0x1501c790＝Storm!#461·0x15025ef0＝Storm!#191＝SFileSetFilePointer（R313 双表 join 既钉承·"
      "名表装饰名逐位合）＝其余 6 靶导出表零映射＝无名内部体")

    A("[S7a] 既档承档四笔机械 containment（e0227/e0043/e0180/e0221＝R313 既钉承 live 复核）")
    DJ = PIN["DOC_JOIN"]
    for key in ("0x15008ed0", "0x15014980", "0x1502a130", "0x1501c790"):
        dd = open(os.path.join(REPO, DJ[key]["doc"]), "rb").read()
        check(DJ[key]["needle"].encode() in dd, "doc %s" % key)
    A("  08ed0＝e0227 GMFA 表承·14980＝e0043 MPQ 压缩表『未取证』槽＝R313 兑现面·"
      "2a130＝e0180 Storm!585 三站承·1c790＝e0221 logger 同址承")

    A("[S5] 出站 call 表（逐件 live==PIN·R313 既钉零漂移承）")
    nc = 0
    agg = {"t9t": [], "t8t": [], "t7t": [], "t6t": [], "t5t": [], "t4t": [], "t3t": [],
           "t29t": [], "t19t": [], "t2h": [], "t2s": [], "newt9": {}}
    T9 = set(PIN["ORDER9"])
    T8 = set(PIN["ORDER8"])
    T7 = set(PIN["ORDER7"])
    T6 = set(PIN["ORDER6"])
    T5 = set(PIN["ORDER5"])
    T4 = set(PIN["ORDER4"])
    T3 = set(PIN["ORDER3"])
    T29 = set(PIN["ORDER29"])
    for key in PIN["ORDER9"]:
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
                elif op in T9:
                    tag = "targ9:" + op
                    agg["t9t"].append([key, o, op])
                elif op in T8:
                    tag = "targ8:" + op
                    agg["t8t"].append([key, o, op])
                elif op in T7:
                    tag = "targ7:" + op
                    agg["t7t"].append([key, o, op])
                elif op in T6:
                    tag = "targ6:" + op
                    agg["t6t"].append([key, o, op])
                elif op in T5:
                    tag = "targ5:" + op
                    agg["t5t"].append([key, o, op])
                elif op in T4:
                    tag = "targ4:" + op
                    agg["t4t"].append([key, o, op])
                elif op in T3:
                    tag = "targ3:" + op
                    agg["t3t"].append([key, o, op])
                elif op in T29:
                    tag = "targ29:" + op
                    agg["t29t"].append([key, o, op])
                elif op in PIN["ORDER19"]:
                    tag = "targ19:" + op
                    agg["t19t"].append([key, o, op])
                elif op in PIN["HOSTS19"]:
                    tag = "host:" + op
                    agg["t2h"].append([key, o, op])
                elif six_of_rva(tv - image_base):
                    tag = six_of_rva(tv - image_base)
                    agg["t2s"].append([key, o, op, tag])
                else:
                    agg["newt9"].setdefault(op, []).append("%s+%d" % (key, o))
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
    for f in ("t9t", "t8t", "t7t", "t6t", "t5t", "t4t", "t3t", "t29t", "t19t", "t2h", "t2s"):
        check(agg[f] == ST[f], "CALLSTAT %s" % f)
    check(agg["newt9"] == ST["newt9"], "CALLSTAT newt9")
    iatn = sorted(PIN["IAT"]["slots"].keys())
    A("  call 站合计 %d＝targ19 40＋targ6 8（R310 六阶靶谱承）＋targ3 9（R305 谱承）＋six 17＋"
      "newt9 %d 靶（跨域登记承）＝ind IAT 槽解名承（%d 槽·KERNEL32/MSVCR120/USER32 谱）" % (
          nc, len(ST["newt9"]), len(iatn)))

    A("[S6] 门站谱＋mnem 直方（逐件 live==PIN·GATE_KEYS 四键）＋克隆族负证")
    ng = 0
    for key in PIN["ORDER9"]:
        head = int(key, 16)
        insns, _, _ = body_walk(head - image_base)
        mn, gs = mnem_of(insns)
        check(gs == PIN["MNEM"][key]["gsites"], "GSITES %s" % key)
        check(mn == PIN["MNEM"][key]["mnem"], "MNEM %s" % key)
        ng += len(gs)
        for s in gs:
            A("  0x%s +%d %s %s  gate=%s" % (key[2:], s[0], s[1], s[2], s[3]))
    shas = [PIN["NEWT9_R313"][k]["sha256"] for k in PIN["ORDER9"]]
    check(len(set(shas)) == 8, "clone family")
    A("  门站合计 %d（GATE_KEYS 四键 SMem 核体引门域外）＋8 靶 sha 两两互异＝克隆族恰 0（负证）" % ng)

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
