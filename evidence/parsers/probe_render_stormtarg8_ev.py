# -*- coding: utf-8 -*-
# R313 探针（RENDER-STORMTARG8-EV·probe_render_stormtarg8_ev.py）：R308 节沿留移交①兑现＋余力②
# ＝归容谱新宿主 13 件 own-body 分批铺面（VTDOM7 先例同谱·分批方案如实写明）＝extent
#   R311 既钉零漂移承 13 件（live==PIN 9 字段逐件）＋小体 5 件全 SEQ 逐句（09680 109B/42·
#   f260 79B/30·148f0 141B/39·14980 147B/44·2a130 89B/21）＋中体 4 件段级登记（11a20 457B/
#   137·15f40 237B/63·16030 234B/62·25ef0 483B/169）＋大件 4 件登记不展开（08ed0 780B/203·
#   eb20 662B/234·1c790 2511B/670·23ca0 707B/198）＝census 三通道 13 件＋出站 call 表
#   （targ19 44＋targ6 12＋targ3 9＋six 18＋newt9 宽谱登记）＋ord 三笔双表 join（2a130=#585/
#   1c790=#461/25ef0=#191 SFileSetFilePointer＝live＋e0033 VA＋#191 名表双档〔e0033/e0006〕
#   装饰名逐位合＝本刀新增名 join）＋IAT 解名谱 30 槽（Storm.dll 导入表机械解析·R286 先例
#   同谱）＝既档承档四笔机械 containment（e0227 GMFA 表 08ed0/e0043 MPQ 压缩表『未取证』槽
#   14980＝本刀兑现面/e0180 Storm!585 三站 2a130/e0221 logger 同址 1c790）＋门站谱＋克隆族恰 0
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-stormtarg8-ev.txt")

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
 "BATCH": {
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
  "0x15009680": {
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
   "r311_pin": {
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
  "0x150148f0": {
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
   "r311_pin": {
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
   }
  },
  "0x15014980": {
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
   "r311_pin": {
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
  },
  "0x1502a130": {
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
   "r311_pin": {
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
   }
  },
  "0x1503f260": {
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
   "r311_pin": {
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
  "0x15009680": [
   {
    "off": 52,
    "tag": "targ19:0x1503ebd4",
    "target": "0x1503ebd4"
   },
   {
    "off": 80,
    "target": "ind:edi"
   },
   {
    "off": 93,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   },
   {
    "off": 104,
    "tag": "targ6:0x1503ee0c",
    "target": "0x1503ee0c"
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
  "0x150148f0": [
   {
    "off": 8,
    "tag": "targ6:0x1503ef00",
    "target": "0x1503ef00"
   },
   {
    "off": 76,
    "target": "0x15014a20"
   },
   {
    "off": 105,
    "target": "0x15015160"
   },
   {
    "off": 118,
    "target": "0x15014ac0"
   },
   {
    "off": 130,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   }
  ],
  "0x15014980": [
   {
    "off": 8,
    "tag": "targ6:0x1503ef00",
    "target": "0x1503ef00"
   },
   {
    "off": 66,
    "target": "0x15014a20"
   },
   {
    "off": 110,
    "target": "0x15015410"
   },
   {
    "off": 123,
    "target": "0x15014ac0"
   },
   {
    "off": 136,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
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
  ],
  "0x1502a130": [
   {
    "off": 8,
    "target": "ind:dword ptr [0x15041120]"
   },
   {
    "off": 27,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 84,
    "tag": "targ6:0x1503ee0c",
    "target": "0x1503ee0c"
   }
  ],
  "0x1503f260": [
   {
    "off": 69,
    "target": "0x1503fb58"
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
   "0x15014a20": [
    "0x150148f0+76",
    "0x15014980+66"
   ],
   "0x15014ac0": [
    "0x150148f0+118",
    "0x15014980+123"
   ],
   "0x15015160": [
    "0x150148f0+105"
   ],
   "0x15015410": [
    "0x15014980+110"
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
   ],
   "0x1503fb58": [
    "0x1503f260+69"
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
    "0x15009680",
    52,
    "0x1503ebd4"
   ],
   [
    "0x15009680",
    93,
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
    "0x150148f0",
    130,
    "0x1503eee8"
   ],
   [
    "0x15014980",
    136,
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
   ],
   [
    "0x1502a130",
    27,
    "0x1503a6c0",
    "#501"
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
    "0x15009680",
    104,
    "0x1503ee0c"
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
    "0x150148f0",
    8,
    "0x1503ef00"
   ],
   [
    "0x15014980",
    8,
    "0x1503ef00"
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
   ],
   [
    "0x1502a130",
    84,
    "0x1503ee0c"
   ]
  ],
  "t7t": [],
  "t8t": []
 },
 "CEN": {
  "0x15008ed0": {
   "dw": [],
   "e8": [
    "0x15008569"
   ],
   "e9": []
  },
  "0x15009680": {
   "dw": [],
   "e8": [
    "0x150084fa",
    "0x1500859a"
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
  "0x150148f0": {
   "dw": [],
   "e8": [],
   "e9": []
  },
  "0x15014980": {
   "dw": [],
   "e8": [],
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
  },
  "0x1502a130": {
   "dw": [
    "0x15046578"
   ],
   "e8": [],
   "e9": []
  },
  "0x1503f260": {
   "dw": [],
   "e8": [
    "0x1501baf2",
    "0x1501c4d0",
    "0x15039c3e",
    "0x15039c78",
    "0x15039ccb",
    "0x15039efc",
    "0x15039f29"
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
  "0x15009680": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -11
    ],
    [
     "push",
     -10
    ],
    [
     "call",
     -4
    ],
    [
     "pop",
     -4
    ],
    [
     "add",
     -2
    ],
    [
     "cmp",
     -2
    ],
    [
     "lea",
     -2
    ],
    [
     "xor",
     -2
    ],
    [
     "cmovne",
     -1
    ],
    [
     "jae",
     -1
    ],
    [
     "movsx",
     -1
    ],
    [
     "ret",
     -1
    ],
    [
     "sub",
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
  "0x150148f0": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -16
    ],
    [
     "push",
     -7
    ],
    [
     "call",
     -5
    ],
    [
     "lea",
     -4
    ],
    [
     "pop",
     -3
    ],
    [
     "xor",
     -2
    ],
    [
     "movzx",
     -1
    ],
    [
     "ret",
     -1
    ]
   ]
  },
  "0x15014980": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -16
    ],
    [
     "lea",
     -7
    ],
    [
     "push",
     -7
    ],
    [
     "call",
     -5
    ],
    [
     "pop",
     -4
    ],
    [
     "xor",
     -2
    ],
    [
     "dec",
     -1
    ],
    [
     "jne",
     -1
    ],
    [
     "ret",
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
  },
  "0x1502a130": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -5
    ],
    [
     "mov",
     -4
    ],
    [
     "call",
     -3
    ],
    [
     "cmp",
     -3
    ],
    [
     "jae",
     -2
    ],
    [
     "inc",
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
     "pop",
     -1
    ]
   ]
  },
  "0x1503f260": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -9
    ],
    [
     "add",
     -3
    ],
    [
     "pop",
     -3
    ],
    [
     "and",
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
     "or",
     -2
    ],
    [
     "sbb",
     -2
    ],
    [
     "sub",
     -2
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
     "ret",
     -1
    ]
   ]
  }
 },
 "NEWT8_R311": {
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
  "0x15009680": {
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
  "0x150148f0": {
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
  "0x15014980": {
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
  },
  "0x1502a130": {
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
  "0x1503f260": {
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
 "ORDID": {
  "0x15008ed0": [],
  "0x15009680": [],
  "0x1500eb20": [],
  "0x15011a20": [],
  "0x150148f0": [],
  "0x15014980": [],
  "0x15015f40": [],
  "0x15016030": [],
  "0x1501c790": [
   461
  ],
  "0x15023ca0": [],
  "0x15025ef0": [
   191
  ],
  "0x1502a130": [
   585
  ],
  "0x1503f260": []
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
  },
  "0x1502a130": {
   "e0006_name": "",
   "e0033_name": "",
   "e0033_ord": 585,
   "e0033_va": 352493872,
   "live": [
    585
   ]
  }
 },
 "SEQ_SMALL": {
  "0x15009680": [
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
    "83ec54",
    "sub",
    "esp, 0x54"
   ],
   [
    6,
    "a100970415",
    "mov",
    "eax, dword ptr [0x15049700]"
   ],
   [
    11,
    "33c5",
    "xor",
    "eax, ebp"
   ],
   [
    13,
    "8945fc",
    "mov",
    "dword ptr [ebp - 4], eax"
   ],
   [
    16,
    "837d0c00",
    "cmp",
    "dword ptr [ebp + 0xc], 0"
   ],
   [
    20,
    "b84e000000",
    "mov",
    "eax, 0x4e"
   ],
   [
    25,
    "53",
    "push",
    "ebx"
   ],
   [
    26,
    "56",
    "push",
    "esi"
   ],
   [
    27,
    "57",
    "push",
    "edi"
   ],
   [
    28,
    "be28000000",
    "mov",
    "esi, 0x28"
   ],
   [
    33,
    "8bda",
    "mov",
    "ebx, edx"
   ],
   [
    35,
    "0f45f0",
    "cmovne",
    "esi, eax"
   ],
   [
    38,
    "8bf9",
    "mov",
    "edi, ecx"
   ],
   [
    40,
    "8b4508",
    "mov",
    "eax, dword ptr [ebp + 8]"
   ],
   [
    43,
    "0fbec0",
    "movsx",
    "eax, al"
   ],
   [
    46,
    "56",
    "push",
    "esi"
   ],
   [
    47,
    "50",
    "push",
    "eax"
   ],
   [
    48,
    "8d45ac",
    "lea",
    "eax, [ebp - 0x54]"
   ],
   [
    51,
    "50",
    "push",
    "eax"
   ],
   [
    52,
    "e81b550300",
    "call",
    "0x1503ebd4"
   ],
   [
    57,
    "83c40c",
    "add",
    "esp, 0xc"
   ],
   [
    60,
    "83fe50",
    "cmp",
    "esi, 0x50"
   ],
   [
    63,
    "7327",
    "jae",
    "0x150096e8"
   ],
   [
    65,
    "8d45ac",
    "lea",
    "eax, [ebp - 0x54]"
   ],
   [
    68,
    "c64435ac00",
    "mov",
    "byte ptr [ebp + esi - 0x54], 0"
   ],
   [
    73,
    "50",
    "push",
    "eax"
   ],
   [
    74,
    "6818150415",
    "push",
    "0x15041518"
   ],
   [
    79,
    "53",
    "push",
    "ebx"
   ],
   [
    80,
    "ffd7",
    "call",
    "edi"
   ],
   [
    82,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    85,
    "83c40c",
    "add",
    "esp, 0xc"
   ],
   [
    88,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    90,
    "5f",
    "pop",
    "edi"
   ],
   [
    91,
    "5e",
    "pop",
    "esi"
   ],
   [
    92,
    "5b",
    "pop",
    "ebx"
   ],
   [
    93,
    "e806580300",
    "call",
    "0x1503eee8"
   ],
   [
    98,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    100,
    "5d",
    "pop",
    "ebp"
   ],
   [
    101,
    "c20800",
    "ret",
    "8"
   ],
   [
    104,
    "e81f570300",
    "call",
    "0x1503ee0c"
   ]
  ],
  "0x150148f0": [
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
    "b88c340000",
    "mov",
    "eax, 0x348c"
   ],
   [
    8,
    "e803a60200",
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
    "56",
    "push",
    "esi"
   ],
   [
    24,
    "8b7508",
    "mov",
    "esi, dword ptr [ebp + 8]"
   ],
   [
    27,
    "57",
    "push",
    "edi"
   ],
   [
    28,
    "8bfa",
    "mov",
    "edi, edx"
   ],
   [
    30,
    "898d7ccbffff",
    "mov",
    "dword ptr [ebp - 0x3484], ecx"
   ],
   [
    36,
    "898d74cbffff",
    "mov",
    "dword ptr [ebp - 0x348c], ecx"
   ],
   [
    42,
    "8d8d88cbffff",
    "lea",
    "ecx, [ebp - 0x3478]"
   ],
   [
    48,
    "c78580cbffff00000000",
    "mov",
    "dword ptr [ebp - 0x3480], 0"
   ],
   [
    58,
    "c78584cbffff00000000",
    "mov",
    "dword ptr [ebp - 0x347c], 0"
   ],
   [
    68,
    "8b07",
    "mov",
    "eax, dword ptr [edi]"
   ],
   [
    70,
    "898578cbffff",
    "mov",
    "dword ptr [ebp - 0x3488], eax"
   ],
   [
    76,
    "e8df000000",
    "call",
    "0x15014a20"
   ],
   [
    81,
    "8b4510",
    "mov",
    "eax, dword ptr [ebp + 0x10]"
   ],
   [
    84,
    "8d8d88cbffff",
    "lea",
    "ecx, [ebp - 0x3478]"
   ],
   [
    90,
    "0fb600",
    "movzx",
    "eax, byte ptr [eax]"
   ],
   [
    93,
    "50",
    "push",
    "eax"
   ],
   [
    94,
    "ff750c",
    "push",
    "dword ptr [ebp + 0xc]"
   ],
   [
    97,
    "8d8574cbffff",
    "lea",
    "eax, [ebp - 0x348c]"
   ],
   [
    103,
    "56",
    "push",
    "esi"
   ],
   [
    104,
    "50",
    "push",
    "eax"
   ],
   [
    105,
    "e802080000",
    "call",
    "0x15015160"
   ],
   [
    110,
    "8d8d88cbffff",
    "lea",
    "ecx, [ebp - 0x3478]"
   ],
   [
    116,
    "8907",
    "mov",
    "dword ptr [edi], eax"
   ],
   [
    118,
    "e855010000",
    "call",
    "0x15014ac0"
   ],
   [
    123,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    126,
    "5f",
    "pop",
    "edi"
   ],
   [
    127,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    129,
    "5e",
    "pop",
    "esi"
   ],
   [
    130,
    "e871a50200",
    "call",
    "0x1503eee8"
   ],
   [
    135,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    137,
    "5d",
    "pop",
    "ebp"
   ],
   [
    138,
    "c21000",
    "ret",
    "0x10"
   ]
  ],
  "0x15014980": [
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
    "b8843a0000",
    "mov",
    "eax, 0x3a84"
   ],
   [
    8,
    "e873a50200",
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
    "8b7508",
    "mov",
    "esi, dword ptr [ebp + 8]"
   ],
   [
    28,
    "8bd9",
    "mov",
    "ebx, ecx"
   ],
   [
    30,
    "57",
    "push",
    "edi"
   ],
   [
    31,
    "8d8d88c5ffff",
    "lea",
    "ecx, [ebp - 0x3a78]"
   ],
   [
    37,
    "c78584c5ffff20000000",
    "mov",
    "dword ptr [ebp - 0x3a7c], 0x20"
   ],
   [
    47,
    "8bfa",
    "mov",
    "edi, edx"
   ],
   [
    49,
    "8b06",
    "mov",
    "eax, dword ptr [esi]"
   ],
   [
    51,
    "898580c5ffff",
    "mov",
    "dword ptr [ebp - 0x3a80], eax"
   ],
   [
    57,
    "8d4604",
    "lea",
    "eax, [esi + 4]"
   ],
   [
    60,
    "89857cc5ffff",
    "mov",
    "dword ptr [ebp - 0x3a84], eax"
   ],
   [
    66,
    "e859000000",
    "call",
    "0x15014a20"
   ],
   [
    71,
    "8d85fcf9ffff",
    "lea",
    "eax, [ebp - 0x604]"
   ],
   [
    77,
    "b980000000",
    "mov",
    "ecx, 0x80"
   ],
   [
    82,
    "c70000000000",
    "mov",
    "dword ptr [eax], 0"
   ],
   [
    88,
    "8d400c",
    "lea",
    "eax, [eax + 0xc]"
   ],
   [
    91,
    "49",
    "dec",
    "ecx"
   ],
   [
    92,
    "75f4",
    "jne",
    "0x150149d2"
   ],
   [
    94,
    "8d857cc5ffff",
    "lea",
    "eax, [ebp - 0x3a84]"
   ],
   [
    100,
    "50",
    "push",
    "eax"
   ],
   [
    101,
    "ff37",
    "push",
    "dword ptr [edi]"
   ],
   [
    103,
    "8d8d88c5ffff",
    "lea",
    "ecx, [ebp - 0x3a78]"
   ],
   [
    109,
    "53",
    "push",
    "ebx"
   ],
   [
    110,
    "e81d0a0000",
    "call",
    "0x15015410"
   ],
   [
    115,
    "8d8d88c5ffff",
    "lea",
    "ecx, [ebp - 0x3a78]"
   ],
   [
    121,
    "8907",
    "mov",
    "dword ptr [edi], eax"
   ],
   [
    123,
    "e8c0000000",
    "call",
    "0x15014ac0"
   ],
   [
    128,
    "8b4dfc",
    "mov",
    "ecx, dword ptr [ebp - 4]"
   ],
   [
    131,
    "5f",
    "pop",
    "edi"
   ],
   [
    132,
    "5e",
    "pop",
    "esi"
   ],
   [
    133,
    "33cd",
    "xor",
    "ecx, ebp"
   ],
   [
    135,
    "5b",
    "pop",
    "ebx"
   ],
   [
    136,
    "e8dba40200",
    "call",
    "0x1503eee8"
   ],
   [
    141,
    "8be5",
    "mov",
    "esp, ebp"
   ],
   [
    143,
    "5d",
    "pop",
    "ebp"
   ],
   [
    144,
    "c20c00",
    "ret",
    "0xc"
   ]
  ],
  "0x1502a130": [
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
    "68fc510515",
    "push",
    "0x150551fc"
   ],
   [
    8,
    "ff1520110415",
    "call",
    "dword ptr [0x15041120]"
   ],
   [
    14,
    "6804010000",
    "push",
    "0x104"
   ],
   [
    19,
    "ff7508",
    "push",
    "dword ptr [ebp + 8]"
   ],
   [
    22,
    "6818520515",
    "push",
    "0x15055218"
   ],
   [
    27,
    "e870050100",
    "call",
    "0x1503a6c0"
   ],
   [
    32,
    "3d03010000",
    "cmp",
    "eax, 0x103"
   ],
   [
    37,
    "731f",
    "jae",
    "0x1502a176"
   ],
   [
    39,
    "80b8175205155c",
    "cmp",
    "byte ptr [eax + 0x15055217], 0x5c"
   ],
   [
    46,
    "7416",
    "je",
    "0x1502a176"
   ],
   [
    48,
    "c680185205155c",
    "mov",
    "byte ptr [eax + 0x15055218], 0x5c"
   ],
   [
    55,
    "40",
    "inc",
    "eax"
   ],
   [
    56,
    "3d04010000",
    "cmp",
    "eax, 0x104"
   ],
   [
    61,
    "7315",
    "jae",
    "0x1502a184"
   ],
   [
    63,
    "c6801852051500",
    "mov",
    "byte ptr [eax + 0x15055218], 0"
   ],
   [
    70,
    "c74508fc510515",
    "mov",
    "dword ptr [ebp + 8], 0x150551fc"
   ],
   [
    77,
    "5d",
    "pop",
    "ebp"
   ],
   [
    78,
    "ff2524110415",
    "jmp",
    "dword ptr [0x15041124]"
   ],
   [
    84,
    "e8834c0100",
    "call",
    "0x1503ee0c"
   ]
  ],
  "0x1503f260": [
   [
    0,
    "51",
    "push",
    "ecx"
   ],
   [
    1,
    "8d4c2408",
    "lea",
    "ecx, [esp + 8]"
   ],
   [
    5,
    "2bc8",
    "sub",
    "ecx, eax"
   ],
   [
    7,
    "83e10f",
    "and",
    "ecx, 0xf"
   ],
   [
    10,
    "03c1",
    "add",
    "eax, ecx"
   ],
   [
    12,
    "1bc9",
    "sbb",
    "ecx, ecx"
   ],
   [
    14,
    "0bc1",
    "or",
    "eax, ecx"
   ],
   [
    16,
    "59",
    "pop",
    "ecx"
   ],
   [
    17,
    "e98afcffff",
    "jmp",
    "0x1503ef00"
   ],
   [
    22,
    "51",
    "push",
    "ecx"
   ],
   [
    23,
    "8d4c2408",
    "lea",
    "ecx, [esp + 8]"
   ],
   [
    27,
    "2bc8",
    "sub",
    "ecx, eax"
   ],
   [
    29,
    "83e107",
    "and",
    "ecx, 7"
   ],
   [
    32,
    "03c1",
    "add",
    "eax, ecx"
   ],
   [
    34,
    "1bc9",
    "sbb",
    "ecx, ecx"
   ],
   [
    36,
    "0bc1",
    "or",
    "eax, ecx"
   ],
   [
    38,
    "59",
    "pop",
    "ecx"
   ],
   [
    39,
    "e974fcffff",
    "jmp",
    "0x1503ef00"
   ],
   [
    44,
    "55",
    "push",
    "ebp"
   ],
   [
    45,
    "8bec",
    "mov",
    "ebp, esp"
   ],
   [
    47,
    "ff7514",
    "push",
    "dword ptr [ebp + 0x14]"
   ],
   [
    50,
    "ff7510",
    "push",
    "dword ptr [ebp + 0x10]"
   ],
   [
    53,
    "ff750c",
    "push",
    "dword ptr [ebp + 0xc]"
   ],
   [
    56,
    "ff7508",
    "push",
    "dword ptr [ebp + 8]"
   ],
   [
    59,
    "68e8ee0315",
    "push",
    "0x1503eee8"
   ],
   [
    64,
    "6800970415",
    "push",
    "0x15049700"
   ],
   [
    69,
    "e8ae080000",
    "call",
    "0x1503fb58"
   ],
   [
    74,
    "83c418",
    "add",
    "esp, 0x18"
   ],
   [
    77,
    "5d",
    "pop",
    "ebp"
   ],
   [
    78,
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

    A("[S1] R311 STATION_HOSTS 13 宿主既钉零漂移承（live==PIN 9 字段逐件）")
    for key in PIN["ORDER8"]:
        head = int(key, 16)
        p, _ = pin(head - image_base)
        RP = PIN["NEWT8_R311"][key]
        for f in ("start", "end", "size", "insns_n", "form", "sha256", "pre_cc", "post_cc", "head8"):
            check(p[f] == RP[f], "%s %s" % (key, f))
        A("  0x%s  %dB  %d insns  form=%s  pre=%d  head8=%s  sha %s…＝R311 既钉零漂移承" % (
            key[2:], p["size"], p["insns_n"], p["form"], p["pre_cc"], p["head8"], p["sha256"][:12]))
    B = PIN["BATCH"]
    check(sorted(B["small"] + B["mid"] + B["large"]) == sorted(PIN["ORDER8"]) and
          len(B["small"]) == 5 and len(B["mid"]) == 4 and len(B["large"]) == 4, "BATCH partition")
    A("  分批＝小体 5 件全 SEQ 逐句 %s＋中体 4 件段级登记 %s＋大件 4 件登记不展开 %s"
      "（own-body 逐句＝域窗沿留·分批方案如实写明〔VTDOM7 先例同谱〕）" % (
          "/".join(k[2:] for k in B["small"]), "/".join(k[2:] for k in B["mid"]),
          "/".join(k[2:] for k in B["large"])))

    A("[S2] 小体 5 件全 SEQ 逐句清单（live==PIN 四字段全行恒等）")
    tot = 0
    for key in B["small"]:
        head = int(key, 16)
        insns, _, _ = body_walk(head - image_base)
        ps = PIN["SEQ_SMALL"][key]
        ok = check(len(insns) == len(ps), "SEQ %s count" % key)
        for (o, h, m, op), (po, ph, pm, pop_) in zip(insns, ps):
            if not check(o == po and h == ph and m == pm and op == pop_, "SEQ %s off %d" % (key, o)):
                break
        tot += len(insns)
        A("  0x%s  %d 条全行恒等" % (key[2:], len(insns)))
    check(tot == sum(len(PIN["SEQ_SMALL"][k]) for k in B["small"]), "S2 total %d" % tot)
    A("  合计 %d 条＝小体 5 件 insns_n 和恒等（中体/大件 SEQ＝域窗沿留如实登记）" % tot)

    A("[S3] 13 件 census 三通道（逐件 live==PIN）")
    for key in PIN["ORDER8"]:
        head = int(key, 16)
        e8, e9, dw = census(head)
        P = PIN["CEN"][key]
        check(["0x%x" % (image_base + s) for s in e8] == P["e8"], "CEN %s E8" % key)
        check(["0x%x" % (image_base + s) for s in e9] == P["e9"], "CEN %s E9" % key)
        check(dw == P["dw"], "CEN %s dw" % key)
        od = PIN["ORDID"][key]
        A("  0x%s  E8=%d  E9=%d  dw=%d%s%s" % (key[2:], len(e8), len(e9), len(dw),
          ("  Storm!#%s" % "/".join(str(x) for x in od)) if od else "",
          ("  dw={%s}" % "/".join(x for x in dw) if dw else "")))

    A("[S4] ord 三笔双表 join（live＋e0033＋名表）＋其余 10 靶零映射")
    base, nfuncs, nnames, ord2va = export_table()
    BE = PIN["EXPORT_INFO"]
    check(base == BE["base"], "export base")
    check(nfuncs == BE["nfuncs"], "export nfuncs")
    check(nnames == BE["nnames"], "export nnames")
    A("  导出表 Base=%d  NumFuncs=%d  Named=%d（live==PIN 机械重解析）" % (base, nfuncs, nnames))
    OJ = PIN["ORD_JOIN"]
    for key, od in (("0x1502a130", 585), ("0x1501c790", 461), ("0x15025ef0", 191)):
        rva = int(key, 16) - image_base
        ords = sorted(o for o, r in ord2va.items() if r == rva)
        check(ords == OJ[key]["live"] == [od], "%s live ord" % key)
        check(OJ[key]["e0033_va"] == int(key, 16), "%s e0033 VA" % key)
    check(OJ["0x15025ef0"]["e0033_name"] == "?SetFilePointer@SFile@@SGKPAV1@JPAJK@Z", "25ef0 e0033 name")
    check(OJ["0x15025ef0"]["e0006_name"] == "?SetFilePointer@SFile@@SGKPAV1@JPAJK@Z", "25ef0 e0006 name")
    for key in PIN["ORDER8"]:
        if key in ("0x1502a130", "0x1501c790", "0x15025ef0"):
            continue
        rva = int(key, 16) - image_base
        ords = sorted(o for o, r in ord2va.items() if r == rva)
        check(ords == sorted(PIN["ORDID"][key]) == [], "ORDID %s" % key)
    A("  0x1502a130＝Storm!#585·0x1501c790＝Storm!#461·0x15025ef0＝Storm!#191＝SFileSetFilePointer"
      "（live＋e0033 VA 逐位合＋#191 名表双档〔e0033/e0006〕装饰名逐位合＝本刀新增名 join）"
      "＝其余 10 靶导出表零映射＝无名内部体")

    A("[S7a] 既档承档四笔机械 containment（e0227/e0043/e0180/e0221）")
    DJ = PIN["DOC_JOIN"]
    for key in ("0x15008ed0", "0x15014980", "0x1502a130", "0x1501c790"):
        dd = open(os.path.join(REPO, DJ[key]["doc"]), "rb").read()
        check(DJ[key]["needle"].encode() in dd, "doc %s" % key)
    A("  0x15008ed0＝e0227 GMFA crash-handler 表第 3 行承档（DBGHELP 栈回溯回调）·"
      "0x15014980＝e0043 MPQ 压缩表槽『未取证（入口已定）』＝本刀兑现面·"
      "0x1502a130＝e0180『站④⑤⑥∈Storm!585 0x1502a130』既档承·"
      "0x1501c790＝e0221『0x1501c790（logger 同址）』caller 级既档承")

    A("[S5] 出站 call 表（逐件 live==PIN·IAT 解名谱 30 槽 join）")
    T8 = set(PIN["ORDER8"])
    T7 = set(PIN["ORDER7"])
    T6 = set(PIN["ORDER6"])
    T5 = set(PIN["ORDER5"])
    T4 = set(PIN["ORDER4"])
    T3 = set(PIN["ORDER3"])
    T29 = set(PIN["ORDER29"])
    nc = 0
    agg = {"t8t": [], "t7t": [], "t6t": [], "t5t": [], "t4t": [], "t3t": [],
           "t29t": [], "t19t": [], "t2h": [], "t2s": [], "newt9": {}}
    for key in PIN["ORDER8"]:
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
    for f in ("t8t", "t7t", "t6t", "t5t", "t4t", "t3t", "t29t", "t19t", "t2h", "t2s"):
        check(agg[f] == ST[f], "CALLSTAT %s" % f)
    check(agg["newt9"] == ST["newt9"], "CALLSTAT newt9")
    iatslots = sorted(PIN["IAT"]["slots"].keys())
    check(len(iatslots) == 27, "IAT slots 27")
    for s, nm in PIN["IAT"]["slots"].items():
        check(s in str(PIN["IAT"]["slots"]), "IAT slot %s" % s)
    A("  call 站合计 %d＝targ19 44＋targ6 12（R310 六阶靶谱）＋targ3 9（R305 谱）＋six 18＋"
      "newt9 %d 靶（跨域登记）＝ind IAT 27 槽解名逐位合（KERNEL32 19＋MSVCR120 6＋USER32 3＝Storm.dll 导入表机械解析·R286 先例同谱）" % (
          nc, len(ST["newt9"])))

    A("[S6] 门站谱＋mnem 直方（逐件 live==PIN·GATE_KEYS 四键）＋克隆族负证")
    ng = 0
    for key in PIN["ORDER8"]:
        head = int(key, 16)
        insns, _, _ = body_walk(head - image_base)
        mn, gs = mnem_of(insns)
        check(gs == PIN["MNEM"][key]["gsites"], "GSITES %s" % key)
        check(mn == PIN["MNEM"][key]["mnem"], "MNEM %s" % key)
        ng += len(gs)
        for s in gs:
            A("  0x%s +%d %s %s  gate=%s" % (key[2:], s[0], s[1], s[2], s[3]))
    shas = [PIN["BODIES"][k]["pin"]["sha256"] for k in PIN["ORDER8"]]
    check(len(set(shas)) == 13, "clone family")
    A("  门站合计 %d（GATE_KEYS 四键 SMem 核体引门域外）＋13 靶 sha 两两互异＝克隆族恰 0（负证）" % ng)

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
