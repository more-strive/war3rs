# -*- coding: utf-8 -*-
# R316 探针（RENDER-STORMTARG10-EV·probe_render_stormtarg10_ev.py）：R315 节沿留移交①兑现
# ＝R315 沿留①兑现＝newt9 48 靶宽谱甄别归容铺面〔沿留写「49 靶」＝实测 48 靶 79 站＝数字
#   勘正候选如实登记〕＝48 靶 extent/census/calls/gates/ord 首钉登记面（甄别归容优先于逐句·
#   不硬凑全录＝SEQ 域窗沿留承·分批 25 小体/17 中体/6 大体如实）＝**甄别归容＝79 站 caller
#   三通道逐站机读＝79/79 全解零 unresolved＝归容零新宿主定谳**（79 站宿主全落已钉体＝8 件
#   宿主/48 靶自身互调/R313 既钉体）＝ord 谱 10/48（#462/#271/#546/#518/#570/#508/#509/#507
#   无名＋#161/?Enter@SCritSect@@QAEXXZ＋#169/?Leave@SCritSect@@QAEXXZ＝SCritSect 名 join 新增
#   ＝e0033 双档逐位合）＝其余 38 靶零映射＝出站 call 表归属谱逐层承＋门站谱＋克隆族恰 0＝
#   walk-cap 伪界候选如实登记＝域词不猜·机读形登记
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-stormtarg10-ev.txt")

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
  "0x15002160": {
   "pin": {
    "end": "0x15005040",
    "form": "too_long",
    "head16": "8b442408508b442408506a006a086a0f",
    "head8": "8b442408508b4424",
    "insns_n": 4058,
    "next_head8": "660990b016000003",
    "post_cc": 0,
    "pre_cc": 12,
    "prev_tail3": "cccccc",
    "sha256": "cdf14114a3e6fb48fcae2d53b1bd8d500c4ac463cd8aff014675d8cb4573ddbf",
    "size": 12000,
    "start": "0x15002160"
   }
  },
  "0x15002470": {
   "pin": {
    "end": "0x15005351",
    "form": "too_long",
    "head16": "51535556578be985ed8bfa897c24100f",
    "head8": "51535556578be985",
    "insns_n": 4011,
    "next_head8": "bb10000000757f0f",
    "post_cc": 0,
    "pre_cc": 0,
    "prev_tail3": "909090",
    "sha256": "aee46efe01db04d7e6a4b904d28a384fe18b9bf2873358c05ec05d84b1faad01",
    "size": 12001,
    "start": "0x15002470"
   }
  },
  "0x150028b0": {
   "pin": {
    "end": "0x15005790",
    "form": "too_long",
    "head16": "568bf185f657747a8b461c85c074738b",
    "head8": "568bf185f657747a",
    "insns_n": 3893,
    "next_head8": "568bf1578bfa81e6",
    "post_cc": 0,
    "pre_cc": 0,
    "prev_tail3": "909090",
    "sha256": "5b537b8492a252452f0863399f9b486d52cd3612919bb4f33b46a6630254d1ca",
    "size": 12000,
    "start": "0x150028b0"
   }
  },
  "0x150037a0": {
   "pin": {
    "end": "0x15006681",
    "form": "too_long",
    "head16": "568bf185f674308b461c85c074298b4e",
    "head8": "568bf185f674308b",
    "insns_n": 3833,
    "next_head8": "49eb058b4e2c2bca",
    "post_cc": 0,
    "pre_cc": 0,
    "prev_tail3": "909090",
    "sha256": "fe71e2df9c0ef85ee702e00f471fae43537b6401b5ecd4f048f64b174552d374",
    "size": 12001,
    "start": "0x150037a0"
   }
  },
  "0x15003950": {
   "pin": {
    "end": "0x15006831",
    "form": "too_long",
    "head16": "8b4424045052ba0f000000e880feffff",
    "head8": "8b4424045052ba0f",
    "insns_n": 3798,
    "next_head8": "0f8485030000c700",
    "post_cc": 0,
    "pre_cc": 0,
    "prev_tail3": "909090",
    "sha256": "be0196213a857f89bbc884c6650af2a4330626a6613633718756abe5aa2bfc1d",
    "size": 12001,
    "start": "0x15003950"
   }
  },
  "0x15003970": {
   "pin": {
    "end": "0x15006850",
    "form": "too_long",
    "head16": "515355568bf185f6570f84790300008b",
    "head8": "515355568bf185f6",
    "insns_n": 3787,
    "next_head8": "8b44241885c00f84",
    "post_cc": 0,
    "pre_cc": 0,
    "prev_tail3": "909090",
    "sha256": "500326ea3388255f6cc2dc71b0a1eab30a61ab5a8f1bf528089aa40d13079efc",
    "size": 12000,
    "start": "0x15003970"
   }
  },
  "0x15007fa0": {
   "pin": {
    "end": "0x150080bf",
    "form": "ret8_cc",
    "head16": "558bec83ec248955ec894df0837d0800",
    "head8": "558bec83ec248955",
    "insns_n": 93,
    "next_head8": "568bf1ff4604833e",
    "post_cc": 1,
    "pre_cc": 7,
    "prev_tail3": "cccccc",
    "sha256": "911572beb099c9d2c28a7d09bc9733031824504f83e5dd2a5ca401d69b1a603d",
    "size": 287,
    "start": "0x15007fa0"
   }
  },
  "0x150080c0": {
   "pin": {
    "end": "0x15008211",
    "form": "ret_cc",
    "head16": "568bf1ff4604833e007407b801000000",
    "head8": "568bf1ff4604833e",
    "insns_n": 115,
    "next_head8": "b984ba0415e996fe",
    "post_cc": 15,
    "pre_cc": 1,
    "prev_tail3": "0800cc",
    "sha256": "c71ce891da9c176b3a07e47e3b0c3a980c3201212c62c26080ca61174e465aa7",
    "size": 337,
    "start": "0x150080c0"
   }
  },
  "0x15008220": {
   "pin": {
    "end": "0x1500822a",
    "form": "cc_wall",
    "head16": "b984ba0415e996feffffcccccccccccc",
    "head8": "b984ba0415e996fe",
    "insns_n": 2,
    "next_head8": "558bec81ec700100",
    "post_cc": 6,
    "pre_cc": 15,
    "prev_tail3": "cccccc",
    "sha256": "5a8309d43ebddbbba8af5e3538ee9fee9c1c7ad993a1e49a448c2df20285eb49",
    "size": 10,
    "start": "0x15008220"
   }
  },
  "0x15008430": {
   "pin": {
    "end": "0x150085bb",
    "form": "ret0xc_cc",
    "head16": "558bec83ec148955f8894dfc6880ba04",
    "head8": "558bec83ec148955",
    "insns_n": 125,
    "next_head8": "558bec83ec1c5356",
    "post_cc": 5,
    "pre_cc": 8,
    "prev_tail3": "cccccc",
    "sha256": "c356b210fde2463cd607d32c1ed4887d79061fd318424a82d4f9489d66d910d8",
    "size": 395,
    "start": "0x15008430"
   }
  },
  "0x150085c0": {
   "pin": {
    "end": "0x15008642",
    "form": "ret8_cc",
    "head16": "558bec83ec1c53565733ff8bf26880ba",
    "head8": "558bec83ec1c5356",
    "insns_n": 49,
    "next_head8": "b984ba0415e866fa",
    "post_cc": 14,
    "pre_cc": 5,
    "prev_tail3": "cccccc",
    "sha256": "f5556bf9c9f00bbbd3d1a910472fb01753ad1fbc6bf879914cf9d2b21c2c692c",
    "size": 130,
    "start": "0x150085c0"
   }
  },
  "0x15008650": {
   "pin": {
    "end": "0x150086b4",
    "form": "ret_cc",
    "head16": "b984ba0415e866faffff85c074535333",
    "head8": "b984ba0415e866fa",
    "insns_n": 27,
    "next_head8": "558bec81ecd80000",
    "post_cc": 12,
    "pre_cc": 14,
    "prev_tail3": "cccccc",
    "sha256": "a8c7f3717bb7604c5ad9af4aeb1fcba2196a76166646cf78c50b10b68cdee47c",
    "size": 100,
    "start": "0x15008650"
   }
  },
  "0x15008850": {
   "pin": {
    "end": "0x15008894",
    "form": "ret_cc",
    "head16": "ff0d88ba0415753b68c0ba0415ff1520",
    "head8": "ff0d88ba0415753b",
    "insns_n": 15,
    "next_head8": "558bec81ec840300",
    "post_cc": 12,
    "pre_cc": 2,
    "prev_tail3": "c3cccc",
    "sha256": "9c009cda70989a5378c07124865c3833ae740f1bf1d12269f4486b92931a2539",
    "size": 68,
    "start": "0x15008850"
   }
  },
  "0x15008d60": {
   "pin": {
    "end": "0x15008ec5",
    "form": "ret8_cc",
    "head16": "558bec81ec3c020000a10097041533c5",
    "head8": "558bec81ec3c0200",
    "insns_n": 116,
    "next_head8": "558becb818050100",
    "post_cc": 11,
    "pre_cc": 9,
    "prev_tail3": "cccccc",
    "sha256": "c72cc106f585d539a93ceef94737efd33e1984658af1864447d00a1909a39e02",
    "size": 357,
    "start": "0x15008d60"
   }
  },
  "0x150091e0": {
   "pin": {
    "end": "0x15009277",
    "form": "ret4_cc",
    "head16": "558bec83ec54a10097041533c58945fc",
    "head8": "558bec83ec54a100",
    "insns_n": 52,
    "next_head8": "558bec51538b5d08",
    "post_cc": 9,
    "pre_cc": 4,
    "prev_tail3": "cccccc",
    "sha256": "1262b41ab3fb6cf1e8fd716120331239499943a3ff147673637a38b16213605c",
    "size": 151,
    "start": "0x150091e0"
   }
  },
  "0x15009560": {
   "pin": {
    "end": "0x15009673",
    "form": "ret0xc_cc",
    "head16": "558bec81ec4c020000a10097041533c5",
    "head8": "558bec81ec4c0200",
    "insns_n": 88,
    "next_head8": "558bec83ec54a100",
    "post_cc": 13,
    "pre_cc": 8,
    "prev_tail3": "cccccc",
    "sha256": "1f1aece99a7821b1e4307eb848349001c441feb649ca43ae6d8ef20048fcb2fc",
    "size": 275,
    "start": "0x15009560"
   }
  },
  "0x1500e900": {
   "pin": {
    "end": "0x1500e96f",
    "form": "ret_cc",
    "head16": "5356578bf9bb020000008d77188d4900",
    "head8": "5356578bf9bb0200",
    "insns_n": 40,
    "next_head8": "558bec8b45088d04",
    "post_cc": 1,
    "pre_cc": 11,
    "prev_tail3": "cccccc",
    "sha256": "3ea9a4c53e984a773ef65da546c130c12941fa21394dff840d8b01f825d75e46",
    "size": 111,
    "start": "0x1500e900"
   }
  },
  "0x1500ea60": {
   "pin": {
    "end": "0x1500eadb",
    "form": "ret_cc",
    "head16": "578bf9837f30007570566a086a7e687c",
    "head8": "578bf9837f300075",
    "insns_n": 46,
    "next_head8": "8b0183f842742b3d",
    "post_cc": 5,
    "pre_cc": 13,
    "prev_tail3": "cccccc",
    "sha256": "be7138e1d65223b46d1ed2fa6086157820beede12fabcb60ecc8c37947d77a3b",
    "size": 123,
    "start": "0x1500ea60"
   }
  },
  "0x150115c0": {
   "pin": {
    "end": "0x15011637",
    "form": "ret4_cc",
    "head16": "558bec83ec0853568bc18bf257508945",
    "head8": "558bec83ec085356",
    "insns_n": 52,
    "next_head8": "558bec81ec140200",
    "post_cc": 9,
    "pre_cc": 2,
    "prev_tail3": "00cccc",
    "sha256": "8f2faee2bdcbe773dbb07fd0e0d8927d0b2913f19f20df441c394813e6e2e798",
    "size": 119,
    "start": "0x150115c0"
   }
  },
  "0x15011640": {
   "pin": {
    "end": "0x1501177c",
    "form": "ret4_cc",
    "head16": "558bec81ec14020000a10097041533c5",
    "head8": "558bec81ec140200",
    "insns_n": 86,
    "next_head8": "558bec83ec1c5657",
    "post_cc": 4,
    "pre_cc": 9,
    "prev_tail3": "cccccc",
    "sha256": "0d464bdb4221a81f22509ebfdab60baa34b7c90a2a6db33e2eb3015e0dffd9be",
    "size": 316,
    "start": "0x15011640"
   }
  },
  "0x150118e0": {
   "pin": {
    "end": "0x15011952",
    "form": "ret4_cc",
    "head16": "558bec518b45085356578bfac7000000",
    "head8": "558bec518b450853",
    "insns_n": 50,
    "next_head8": "558bec83ec0c5356",
    "post_cc": 14,
    "pre_cc": 6,
    "prev_tail3": "cccccc",
    "sha256": "5f04cf2a2163b22c51c315ae4733d4f95b1dc8bcf085c0aede41766c8158c14c",
    "size": 114,
    "start": "0x150118e0"
   }
  },
  "0x15016360": {
   "pin": {
    "end": "0x1501638b",
    "form": "ret4_cc",
    "head16": "558bec568b750885f6741bffb6040100",
    "head8": "558bec568b750885",
    "insns_n": 16,
    "next_head8": "558bec83ec34a100",
    "post_cc": 5,
    "pre_cc": 5,
    "prev_tail3": "cccccc",
    "sha256": "561cd03ae0d4fec1669313e6aabd829f243f73a785506f0e558cdb3adee7b62e",
    "size": 43,
    "start": "0x15016360"
   }
  },
  "0x15016390": {
   "pin": {
    "end": "0x15016457",
    "form": "ret4_cc",
    "head16": "558bec83ec34a10097041533c58945fc",
    "head8": "558bec83ec34a100",
    "insns_n": 76,
    "next_head8": "558bec568b75088b",
    "post_cc": 9,
    "pre_cc": 5,
    "prev_tail3": "cccccc",
    "sha256": "12e13a7d13b00c36b5964e9ea6945d075480f5c33ac4f2d39d2e80d26a355d2b",
    "size": 199,
    "start": "0x15016390"
   }
  },
  "0x15016460": {
   "pin": {
    "end": "0x150164e9",
    "form": "ret4_cc",
    "head16": "558bec568b75088b8e040100008d8608",
    "head8": "558bec568b75088b",
    "insns_n": 48,
    "next_head8": "558bec83ec38a100",
    "post_cc": 7,
    "pre_cc": 9,
    "prev_tail3": "cccccc",
    "sha256": "ec07dfab377ed196c2e6b5bbb5201ed025d0b119b600f85e443bc5219ba62d27",
    "size": 137,
    "start": "0x15016460"
   }
  },
  "0x1501b800": {
   "pin": {
    "end": "0x1501b842",
    "form": "ret0xc_cc",
    "head16": "558bec5356578bfa8bd98b55108bf28d",
    "head8": "558bec5356578bfa",
    "insns_n": 34,
    "next_head8": "833dd0bf04150053",
    "post_cc": 14,
    "pre_cc": 13,
    "prev_tail3": "cccccc",
    "sha256": "3a1fa45f1553d9d2f8360e3fd2f7dec838a94552f9df7992705fb51edec5cde5",
    "size": 66,
    "start": "0x1501b800"
   }
  },
  "0x1501b930": {
   "pin": {
    "end": "0x1501b96a",
    "form": "cc_wall",
    "head16": "558bec6afe68405a0415688cf2031564",
    "head8": "558bec6afe68405a",
    "insns_n": 19,
    "next_head8": "eb09b801000000c3",
    "post_cc": 1,
    "pre_cc": 12,
    "prev_tail3": "cccccc",
    "sha256": "694c2f35b65c88fd7b2c8f8312ac5f86ba8ad0b13b066780b22237ef294c471e",
    "size": 58,
    "start": "0x1501b930"
   }
  },
  "0x1501b990": {
   "pin": {
    "end": "0x1501b9c5",
    "form": "ret_cc",
    "head16": "5657688833041533f6ff153c1104158b",
    "head8": "5657688833041533",
    "insns_n": 21,
    "next_head8": "56578bf98b470885",
    "post_cc": 11,
    "pre_cc": 1,
    "prev_tail3": "5dc3cc",
    "sha256": "ca7ab03b3dd759d6f39cc5825026a071c548741e7b6e73b0d2914fb5ccc42b79",
    "size": 53,
    "start": "0x1501b990"
   }
  },
  "0x1501ba20": {
   "pin": {
    "end": "0x1501bb55",
    "form": "ret0xc_cc",
    "head16": "558bec81ec1c010000a10097041533c5",
    "head8": "558bec81ec1c0100",
    "insns_n": 99,
    "next_head8": "558bec81ec7c0200",
    "post_cc": 11,
    "pre_cc": 2,
    "prev_tail3": "c3cccc",
    "sha256": "a4ef447b29edc6e9c43b9f04afbfd259515470a25aaf9240f1f8f16549bf0756",
    "size": 309,
    "start": "0x1501ba20"
   }
  },
  "0x1501bcc0": {
   "pin": {
    "end": "0x1501bd37",
    "form": "ret4_cc",
    "head16": "558bec83ec08538a195633f68955f857",
    "head8": "558bec83ec08538a",
    "insns_n": 57,
    "next_head8": "558bec81ec140200",
    "post_cc": 9,
    "pre_cc": 10,
    "prev_tail3": "cccccc",
    "sha256": "90f440f1231be62d2aaab0841c2ab84f2e4ec881dc33d5d48b47e405a62bdef5",
    "size": 119,
    "start": "0x1501bcc0"
   }
  },
  "0x1501bd40": {
   "pin": {
    "end": "0x1501be71",
    "form": "ret0xc_cc",
    "head16": "558bec81ec14020000a10097041533c5",
    "head8": "558bec81ec140200",
    "insns_n": 99,
    "next_head8": "568bf16800010000",
    "post_cc": 15,
    "pre_cc": 9,
    "prev_tail3": "cccccc",
    "sha256": "aaf40923bff045c67fd7a5a927809b1e8149275be067d73a8ee5b3017c778608",
    "size": 305,
    "start": "0x1501bd40"
   }
  },
  "0x1501be80": {
   "pin": {
    "end": "0x1501beb2",
    "form": "ret_cc",
    "head16": "568bf1680001000068b8c104158d8600",
    "head8": "568bf16800010000",
    "insns_n": 15,
    "next_head8": "558bec53568bf18b",
    "post_cc": 14,
    "pre_cc": 15,
    "prev_tail3": "cccccc",
    "sha256": "3195f38390f998395f1e011a5341fc6cb9ba85c157ab61e94143993e2f90d690",
    "size": 50,
    "start": "0x1501be80"
   }
  },
  "0x1501c270": {
   "pin": {
    "end": "0x1501c2b5",
    "form": "ret_cc",
    "head16": "57688c9404158bf9ff15f010041585c0",
    "head8": "57688c9404158bf9",
    "insns_n": 20,
    "next_head8": "538a19565733f633",
    "post_cc": 11,
    "pre_cc": 8,
    "prev_tail3": "cccccc",
    "sha256": "42d60cd166fd0acb750b4d950f89a176602898a06194ca0c7dc1ea8330af52d6",
    "size": 69,
    "start": "0x1501c270"
   }
  },
  "0x1501c2c0": {
   "pin": {
    "end": "0x1501c2fb",
    "form": "ret_cc",
    "head16": "538a19565733f633ff84db742a4a8bff",
    "head8": "538a19565733f633",
    "insns_n": 31,
    "next_head8": "6864c004156a0068",
    "post_cc": 5,
    "pre_cc": 11,
    "prev_tail3": "cccccc",
    "sha256": "e9136c268b0bf5a878bdccbb337127afa6bcf54d9cef54669f44d163b5b0c87d",
    "size": 59,
    "start": "0x1501c2c0"
   }
  },
  "0x1501c340": {
   "pin": {
    "end": "0x1501c3f3",
    "form": "ret4_cc",
    "head16": "558bec56578bf98bf257e801e8010083",
    "head8": "558bec56578bf98b",
    "insns_n": 72,
    "next_head8": "558bec81ec080800",
    "post_cc": 13,
    "pre_cc": 0,
    "prev_tail3": "0415c3",
    "sha256": "b3bbc4c8372436eaf2af69bd20662e823efe86d131ce4ed2cc13d15271dd57d7",
    "size": 179,
    "start": "0x1501c340"
   }
  },
  "0x1501d320": {
   "pin": {
    "end": "0x1501d416",
    "form": "ret_cc",
    "head16": "558bec8b4510578b7d0c8bcff7d91bc9",
    "head8": "558bec8b4510578b",
    "insns_n": 77,
    "next_head8": "a198c10415c3cccc",
    "post_cc": 10,
    "pre_cc": 0,
    "prev_tail3": "c20c00",
    "sha256": "429e62269a9e4b26221a8d5a912f42783bb5ff28658b16aaeb1196354dfc7fc2",
    "size": 246,
    "start": "0x1501d320"
   }
  },
  "0x150237b0": {
   "pin": {
    "end": "0x15023896",
    "form": "ret0x10_cc",
    "head16": "558bec8b451085c07413833800740e6a",
    "head8": "558bec8b451085c0",
    "insns_n": 69,
    "next_head8": "558bec8b4508a3ac",
    "post_cc": 10,
    "pre_cc": 12,
    "prev_tail3": "cccccc",
    "sha256": "9f26327e6a681b6ed2ee4f4d9ccf16020ae6f47afeb27cf0d70e921ea57c375d",
    "size": 230,
    "start": "0x150237b0"
   }
  },
  "0x150243f0": {
   "pin": {
    "end": "0x150244a9",
    "form": "ret8_cc",
    "head16": "558bec538b1d7c120415568bf1578b7d",
    "head8": "558bec538b1d7c12",
    "insns_n": 77,
    "next_head8": "558bec807d08000f",
    "post_cc": 7,
    "pre_cc": 4,
    "prev_tail3": "cccccc",
    "sha256": "3f9cfa3d132a40a07a12e393b5d178a809eb6d8e8178171123972ff66a7047ac",
    "size": 185,
    "start": "0x150243f0"
   }
  },
  "0x15024e00": {
   "pin": {
    "end": "0x15024e5e",
    "form": "ret0xc_cc",
    "head16": "558bec538b5d085657538bf9e8bf5c01",
    "head8": "558bec538b5d0856",
    "insns_n": 38,
    "next_head8": "558bec83ec3ca100",
    "post_cc": 2,
    "pre_cc": 7,
    "prev_tail3": "cccccc",
    "sha256": "7868d837e65d95e6ba5db8a6a8275240e6a3be2667f2c0006bd0955d290d8323",
    "size": 94,
    "start": "0x15024e00"
   }
  },
  "0x15025860": {
   "pin": {
    "end": "0x150258d2",
    "form": "ret4_cc",
    "head16": "558bec538bd9837b24ff750733c05b5d",
    "head8": "558bec538bd9837b",
    "insns_n": 50,
    "next_head8": "558bec51538bd989",
    "post_cc": 14,
    "pre_cc": 7,
    "prev_tail3": "cccccc",
    "sha256": "1596132dd5f257fb1f26a7aa57ee9937fccedd24012cdadd10a42abf185b1001",
    "size": 114,
    "start": "0x15025860"
   }
  },
  "0x15028400": {
   "pin": {
    "end": "0x15028408",
    "form": "ret_cc",
    "head16": "51ff1520110415c3cccccccccccccccc",
    "head8": "51ff1520110415c3",
    "insns_n": 3,
    "next_head8": "558bec5153578b3d",
    "post_cc": 8,
    "pre_cc": 1,
    "prev_tail3": "0400cc",
    "sha256": "104fba49a23662c0adceb3e8003afde9a80a77af23118754e3734ed52ee6f8ba",
    "size": 8,
    "start": "0x15028400"
   }
  },
  "0x150290a0": {
   "pin": {
    "end": "0x150290a8",
    "form": "ret_cc",
    "head16": "51ff1524110415c3cccccccccccccccc",
    "head8": "51ff1524110415c3",
    "insns_n": 3,
    "next_head8": "9090909090909090",
    "post_cc": 8,
    "pre_cc": 5,
    "prev_tail3": "cccccc",
    "sha256": "973580370f6c7c17ae5f8f71c4b84d22af5830b8ac27c02f831c86f2080cd988",
    "size": 8,
    "start": "0x150290a0"
   }
  },
  "0x15029ef0": {
   "pin": {
    "end": "0x15029f7b",
    "form": "ret_cc",
    "head16": "558bec51535657bf8851051533db8bff",
    "head8": "558bec51535657bf",
    "insns_n": 47,
    "next_head8": "558bec68fc510515",
    "post_cc": 5,
    "pre_cc": 1,
    "prev_tail3": "0400cc",
    "sha256": "979eb0b526765cc6987a0be21f59fb9b608c002692a22f4ebf1122367f265bf5",
    "size": 139,
    "start": "0x15029ef0"
   }
  },
  "0x1502cdb0": {
   "pin": {
    "end": "0x1502cdb6",
    "form": "ret_cc",
    "head16": "a1a0730515c3cccccccccccccccccccc",
    "head8": "a1a0730515c3cccc",
    "insns_n": 2,
    "next_head8": "558bec8b450885c0",
    "post_cc": 10,
    "pre_cc": 14,
    "prev_tail3": "cccccc",
    "sha256": "0124f8bdbb6ff6cb5a529231bcc033bcc1a9ad02104f0eb8d91db9362c7c9cd8",
    "size": 6,
    "start": "0x1502cdb0"
   }
  },
  "0x1503a610": {
   "pin": {
    "end": "0x1503a63f",
    "form": "ret_cc",
    "head16": "538ada85c9750b6a57e85231feff33c0",
    "head8": "538ada85c9750b6a",
    "insns_n": 22,
    "next_head8": "558bec568b75088b",
    "post_cc": 1,
    "pre_cc": 10,
    "prev_tail3": "cccccc",
    "sha256": "e4985ba60fa37e42f047bdd73f698a5ad10fcefd825c55f7112b47405d7eb9d2",
    "size": 47,
    "start": "0x1503a610"
   }
  },
  "0x1503a640": {
   "pin": {
    "end": "0x1503a80a",
    "form": "ret0xc_cc",
    "head16": "558bec568b75088bd6f7da578b7d0c1b",
    "head8": "558bec568b75088b",
    "insns_n": 197,
    "next_head8": "558bec538b5d0885",
    "post_cc": 6,
    "pre_cc": 1,
    "prev_tail3": "5bc3cc",
    "sha256": "b995cda767c10456148bfc926add3621223e731fb1c60158be8c73a58e491a95",
    "size": 458,
    "start": "0x1503a640"
   }
  },
  "0x1503a680": {
   "pin": {
    "end": "0x1503a80a",
    "form": "ret0xc_cc",
    "head16": "558bec568b75088bd6f7da578b7d0c1b",
    "head8": "558bec568b75088b",
    "insns_n": 166,
    "next_head8": "558bec538b5d0885",
    "post_cc": 6,
    "pre_cc": 0,
    "prev_tail3": "c20c00",
    "sha256": "3cc563e4179f887d9f6ed815ec6c60ec5982e26668d5e9a67fcf71447bb578c0",
    "size": 394,
    "start": "0x1503a680"
   }
  },
  "0x1503a810": {
   "pin": {
    "end": "0x1503a858",
    "form": "ret0xc_cc",
    "head16": "558bec538b5d0885db750e6a57e84e2f",
    "head8": "558bec538b5d0885",
    "insns_n": 34,
    "next_head8": "558bec518b4d0885",
    "post_cc": 8,
    "pre_cc": 6,
    "prev_tail3": "cccccc",
    "sha256": "3e8f383792577f609417cdad2628be3de459c19e7c50c5349756ca9c18d86c5d",
    "size": 72,
    "start": "0x1503a810"
   }
  },
  "0x1503eab0": {
   "pin": {
    "end": "0x1503eb93",
    "form": "ret4_cc",
    "head16": "558bec568bf18b4e04f6c101740733c0",
    "head8": "558bec568bf18b4e",
    "insns_n": 80,
    "next_head8": "558bec0faf55086a",
    "post_cc": 13,
    "pre_cc": 10,
    "prev_tail3": "cccccc",
    "sha256": "1e283d5422d5e7d96dda459f776b9bf1372b4bb0cb7aa84babcdf04490d5bded",
    "size": 227,
    "start": "0x1503eab0"
   }
  }
 },
 "CALLS": {
  "0x15002160": [
   {
    "off": 18,
    "target": "0x15002180"
   },
   {
    "off": 231,
    "target": "ind:dword ptr [edi + 0x20]"
   },
   {
    "off": 328,
    "target": "ind:dword ptr [edi + 0x20]"
   },
   {
    "off": 342,
    "target": "ind:dword ptr [edi + 0x20]"
   },
   {
    "off": 356,
    "target": "ind:dword ptr [edi + 0x20]"
   },
   {
    "off": 383,
    "target": "ind:dword ptr [edi + 0x20]"
   },
   {
    "off": 580,
    "target": "0x15003d90"
   },
   {
    "off": 741,
    "tag": "targ10:0x150028b0",
    "target": "0x150028b0"
   },
   {
    "off": 1358,
    "target": "ind:dword ptr [eax*4 + 0x150448b8]"
   },
   {
    "off": 1414,
    "target": "0x15003fa0"
   },
   {
    "off": 1427,
    "target": "0x15003e50"
   },
   {
    "off": 1920,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 1936,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 1952,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 1968,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 1977,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 2064,
    "target": "0x15002bc0"
   },
   {
    "off": 2146,
    "target": "0x15004280"
   },
   {
    "off": 2308,
    "target": "0x15004280"
   },
   {
    "off": 2478,
    "target": "0x15004280"
   },
   {
    "off": 2917,
    "target": "0x15005790"
   },
   {
    "off": 3089,
    "target": "0x15002bc0"
   },
   {
    "off": 3225,
    "target": "0x15003120"
   },
   {
    "off": 3690,
    "target": "0x15004280"
   },
   {
    "off": 3857,
    "target": "0x15004280"
   },
   {
    "off": 4431,
    "target": "0x15002bc0"
   },
   {
    "off": 4599,
    "target": "0x15003120"
   },
   {
    "off": 4989,
    "target": "0x15004280"
   },
   {
    "off": 5255,
    "target": "0x15004280"
   },
   {
    "off": 5529,
    "target": "0x15004280"
   },
   {
    "off": 5726,
    "target": "0x150065a0"
   },
   {
    "off": 5737,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 5861,
    "target": "ind:dword ptr [esi + 0x20]"
   },
   {
    "off": 5963,
    "target": "0x15005920"
   },
   {
    "off": 5996,
    "target": "ind:eax"
   },
   {
    "off": 6046,
    "target": "0x150058b0"
   },
   {
    "off": 6080,
    "target": "0x150065a0"
   },
   {
    "off": 6091,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 6139,
    "target": "0x150037e0"
   },
   {
    "off": 6472,
    "target": "0x150059d0"
   },
   {
    "off": 6537,
    "target": "0x150058b0"
   },
   {
    "off": 7174,
    "target": "ind:dword ptr [0x150412ec]"
   },
   {
    "off": 7201,
    "target": "ind:dword ptr [0x15041220]"
   },
   {
    "off": 8632,
    "target": "0x150047f0"
   },
   {
    "off": 8645,
    "target": "0x150047f0"
   },
   {
    "off": 8665,
    "target": "0x15004d30"
   },
   {
    "off": 8685,
    "target": "0x15004d30"
   },
   {
    "off": 8698,
    "target": "0x150047f0"
   },
   {
    "off": 8802,
    "target": "0x15003e50"
   },
   {
    "off": 9696,
    "target": "0x15004e10"
   },
   {
    "off": 9713,
    "target": "0x15004e10"
   },
   {
    "off": 9723,
    "target": "0x15005310"
   },
   {
    "off": 9848,
    "target": "0x15005720"
   },
   {
    "off": 10117,
    "target": "0x15004c50"
   },
   {
    "off": 10166,
    "target": "0x15004c50"
   },
   {
    "off": 10290,
    "target": "0x15004c50"
   }
  ],
  "0x15002470": [
   {
    "off": 574,
    "target": "ind:dword ptr [eax*4 + 0x150448b8]"
   },
   {
    "off": 630,
    "target": "0x15003fa0"
   },
   {
    "off": 643,
    "target": "0x15003e50"
   },
   {
    "off": 1136,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 1152,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 1168,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 1184,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 1193,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 1280,
    "target": "0x15002bc0"
   },
   {
    "off": 1362,
    "target": "0x15004280"
   },
   {
    "off": 1524,
    "target": "0x15004280"
   },
   {
    "off": 1694,
    "target": "0x15004280"
   },
   {
    "off": 2133,
    "target": "0x15005790"
   },
   {
    "off": 2305,
    "target": "0x15002bc0"
   },
   {
    "off": 2441,
    "target": "0x15003120"
   },
   {
    "off": 2906,
    "target": "0x15004280"
   },
   {
    "off": 3073,
    "target": "0x15004280"
   },
   {
    "off": 3647,
    "target": "0x15002bc0"
   },
   {
    "off": 3815,
    "target": "0x15003120"
   },
   {
    "off": 4205,
    "target": "0x15004280"
   },
   {
    "off": 4471,
    "target": "0x15004280"
   },
   {
    "off": 4745,
    "target": "0x15004280"
   },
   {
    "off": 4942,
    "target": "0x150065a0"
   },
   {
    "off": 4953,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 5077,
    "target": "ind:dword ptr [esi + 0x20]"
   },
   {
    "off": 5179,
    "target": "0x15005920"
   },
   {
    "off": 5212,
    "target": "ind:eax"
   },
   {
    "off": 5262,
    "target": "0x150058b0"
   },
   {
    "off": 5296,
    "target": "0x150065a0"
   },
   {
    "off": 5307,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 5355,
    "target": "0x150037e0"
   },
   {
    "off": 5688,
    "target": "0x150059d0"
   },
   {
    "off": 5753,
    "target": "0x150058b0"
   },
   {
    "off": 6390,
    "target": "ind:dword ptr [0x150412ec]"
   },
   {
    "off": 6417,
    "target": "ind:dword ptr [0x15041220]"
   },
   {
    "off": 7848,
    "target": "0x150047f0"
   },
   {
    "off": 7861,
    "target": "0x150047f0"
   },
   {
    "off": 7881,
    "target": "0x15004d30"
   },
   {
    "off": 7901,
    "target": "0x15004d30"
   },
   {
    "off": 7914,
    "target": "0x150047f0"
   },
   {
    "off": 8018,
    "target": "0x15003e50"
   },
   {
    "off": 8912,
    "target": "0x15004e10"
   },
   {
    "off": 8929,
    "target": "0x15004e10"
   },
   {
    "off": 8939,
    "target": "0x15005310"
   },
   {
    "off": 9064,
    "target": "0x15005720"
   },
   {
    "off": 9333,
    "target": "0x15004c50"
   },
   {
    "off": 9382,
    "target": "0x15004c50"
   },
   {
    "off": 9506,
    "target": "0x15004c50"
   }
  ],
  "0x150028b0": [
   {
    "off": 48,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 64,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 80,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 96,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 105,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 192,
    "target": "0x15002bc0"
   },
   {
    "off": 274,
    "target": "0x15004280"
   },
   {
    "off": 436,
    "target": "0x15004280"
   },
   {
    "off": 606,
    "target": "0x15004280"
   },
   {
    "off": 1045,
    "target": "0x15005790"
   },
   {
    "off": 1217,
    "target": "0x15002bc0"
   },
   {
    "off": 1353,
    "target": "0x15003120"
   },
   {
    "off": 1818,
    "target": "0x15004280"
   },
   {
    "off": 1985,
    "target": "0x15004280"
   },
   {
    "off": 2559,
    "target": "0x15002bc0"
   },
   {
    "off": 2727,
    "target": "0x15003120"
   },
   {
    "off": 3117,
    "target": "0x15004280"
   },
   {
    "off": 3383,
    "target": "0x15004280"
   },
   {
    "off": 3657,
    "target": "0x15004280"
   },
   {
    "off": 3854,
    "target": "0x150065a0"
   },
   {
    "off": 3865,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 3989,
    "target": "ind:dword ptr [esi + 0x20]"
   },
   {
    "off": 4091,
    "target": "0x15005920"
   },
   {
    "off": 4124,
    "target": "ind:eax"
   },
   {
    "off": 4174,
    "target": "0x150058b0"
   },
   {
    "off": 4208,
    "target": "0x150065a0"
   },
   {
    "off": 4219,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 4267,
    "target": "0x150037e0"
   },
   {
    "off": 4600,
    "target": "0x150059d0"
   },
   {
    "off": 4665,
    "target": "0x150058b0"
   },
   {
    "off": 5302,
    "target": "ind:dword ptr [0x150412ec]"
   },
   {
    "off": 5329,
    "target": "ind:dword ptr [0x15041220]"
   },
   {
    "off": 6760,
    "target": "0x150047f0"
   },
   {
    "off": 6773,
    "target": "0x150047f0"
   },
   {
    "off": 6793,
    "target": "0x15004d30"
   },
   {
    "off": 6813,
    "target": "0x15004d30"
   },
   {
    "off": 6826,
    "target": "0x150047f0"
   },
   {
    "off": 6930,
    "target": "0x15003e50"
   },
   {
    "off": 7824,
    "target": "0x15004e10"
   },
   {
    "off": 7841,
    "target": "0x15004e10"
   },
   {
    "off": 7851,
    "target": "0x15005310"
   },
   {
    "off": 7976,
    "target": "0x15005720"
   },
   {
    "off": 8245,
    "target": "0x15004c50"
   },
   {
    "off": 8294,
    "target": "0x15004c50"
   },
   {
    "off": 8418,
    "target": "0x15004c50"
   }
  ],
  "0x150037a0": [
   {
    "off": 30,
    "target": "0x150065a0"
   },
   {
    "off": 41,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 165,
    "target": "ind:dword ptr [esi + 0x20]"
   },
   {
    "off": 267,
    "target": "0x15005920"
   },
   {
    "off": 300,
    "target": "ind:eax"
   },
   {
    "off": 350,
    "target": "0x150058b0"
   },
   {
    "off": 384,
    "target": "0x150065a0"
   },
   {
    "off": 395,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 443,
    "target": "0x150037e0"
   },
   {
    "off": 776,
    "target": "0x150059d0"
   },
   {
    "off": 841,
    "target": "0x150058b0"
   },
   {
    "off": 1478,
    "target": "ind:dword ptr [0x150412ec]"
   },
   {
    "off": 1505,
    "target": "ind:dword ptr [0x15041220]"
   },
   {
    "off": 2936,
    "target": "0x150047f0"
   },
   {
    "off": 2949,
    "target": "0x150047f0"
   },
   {
    "off": 2969,
    "target": "0x15004d30"
   },
   {
    "off": 2989,
    "target": "0x15004d30"
   },
   {
    "off": 3002,
    "target": "0x150047f0"
   },
   {
    "off": 3106,
    "target": "0x15003e50"
   },
   {
    "off": 4000,
    "target": "0x15004e10"
   },
   {
    "off": 4017,
    "target": "0x15004e10"
   },
   {
    "off": 4027,
    "target": "0x15005310"
   },
   {
    "off": 4152,
    "target": "0x15005720"
   },
   {
    "off": 4421,
    "target": "0x15004c50"
   },
   {
    "off": 4470,
    "target": "0x15004c50"
   },
   {
    "off": 4594,
    "target": "0x15004c50"
   },
   {
    "off": 8501,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 8514,
    "target": "0x15006d10"
   },
   {
    "off": 8561,
    "target": "ind:eax"
   },
   {
    "off": 8594,
    "target": "ind:dword ptr [edi + 0x20]"
   },
   {
    "off": 8623,
    "target": "ind:dword ptr [edi + 0x20]"
   },
   {
    "off": 8638,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 8660,
    "target": "ind:dword ptr [edi + 0x20]"
   },
   {
    "off": 8678,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 8686,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 8730,
    "target": "ind:ebx"
   },
   {
    "off": 8978,
    "target": "0x150073e0"
   },
   {
    "off": 9006,
    "target": "0x15006610"
   },
   {
    "off": 9271,
    "target": "0x15007410"
   },
   {
    "off": 9602,
    "target": "ind:dword ptr [esi + 0x20]"
   },
   {
    "off": 9846,
    "target": "0x15006d20"
   },
   {
    "off": 10384,
    "target": "0x15007280"
   },
   {
    "off": 10420,
    "target": "0x15006610"
   },
   {
    "off": 10442,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 10510,
    "target": "0x15006650"
   },
   {
    "off": 10537,
    "target": "0x15006d10"
   },
   {
    "off": 10662,
    "target": "0x15007410"
   },
   {
    "off": 10721,
    "target": "0x15007410"
   },
   {
    "off": 10935,
    "target": "0x15007410"
   },
   {
    "off": 11040,
    "target": "0x15007410"
   },
   {
    "off": 11131,
    "target": "0x15007410"
   },
   {
    "off": 11159,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 11264,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 11326,
    "target": "0x15007410"
   },
   {
    "off": 11354,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 11412,
    "target": "0x15007410"
   },
   {
    "off": 11501,
    "target": "0x15007410"
   },
   {
    "off": 11550,
    "target": "0x15007410"
   },
   {
    "off": 11627,
    "target": "0x15007410"
   },
   {
    "off": 11698,
    "target": "0x15007410"
   },
   {
    "off": 11800,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 11813,
    "target": "0x15006d10"
   },
   {
    "off": 11847,
    "target": "ind:eax"
   },
   {
    "off": 11861,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 11870,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 11878,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 11910,
    "target": "ind:dword ptr [eax + 0x20]"
   }
  ],
  "0x15003950": [
   {
    "off": 11,
    "target": "0x150037e0"
   },
   {
    "off": 344,
    "target": "0x150059d0"
   },
   {
    "off": 409,
    "target": "0x150058b0"
   },
   {
    "off": 1046,
    "target": "ind:dword ptr [0x150412ec]"
   },
   {
    "off": 1073,
    "target": "ind:dword ptr [0x15041220]"
   },
   {
    "off": 2504,
    "target": "0x150047f0"
   },
   {
    "off": 2517,
    "target": "0x150047f0"
   },
   {
    "off": 2537,
    "target": "0x15004d30"
   },
   {
    "off": 2557,
    "target": "0x15004d30"
   },
   {
    "off": 2570,
    "target": "0x150047f0"
   },
   {
    "off": 2674,
    "target": "0x15003e50"
   },
   {
    "off": 3568,
    "target": "0x15004e10"
   },
   {
    "off": 3585,
    "target": "0x15004e10"
   },
   {
    "off": 3595,
    "target": "0x15005310"
   },
   {
    "off": 3720,
    "target": "0x15005720"
   },
   {
    "off": 3989,
    "target": "0x15004c50"
   },
   {
    "off": 4038,
    "target": "0x15004c50"
   },
   {
    "off": 4162,
    "target": "0x15004c50"
   },
   {
    "off": 8069,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 8082,
    "target": "0x15006d10"
   },
   {
    "off": 8129,
    "target": "ind:eax"
   },
   {
    "off": 8162,
    "target": "ind:dword ptr [edi + 0x20]"
   },
   {
    "off": 8191,
    "target": "ind:dword ptr [edi + 0x20]"
   },
   {
    "off": 8206,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 8228,
    "target": "ind:dword ptr [edi + 0x20]"
   },
   {
    "off": 8246,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 8254,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 8298,
    "target": "ind:ebx"
   },
   {
    "off": 8546,
    "target": "0x150073e0"
   },
   {
    "off": 8574,
    "target": "0x15006610"
   },
   {
    "off": 8839,
    "target": "0x15007410"
   },
   {
    "off": 9170,
    "target": "ind:dword ptr [esi + 0x20]"
   },
   {
    "off": 9414,
    "target": "0x15006d20"
   },
   {
    "off": 9952,
    "target": "0x15007280"
   },
   {
    "off": 9988,
    "target": "0x15006610"
   },
   {
    "off": 10010,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 10078,
    "target": "0x15006650"
   },
   {
    "off": 10105,
    "target": "0x15006d10"
   },
   {
    "off": 10230,
    "target": "0x15007410"
   },
   {
    "off": 10289,
    "target": "0x15007410"
   },
   {
    "off": 10503,
    "target": "0x15007410"
   },
   {
    "off": 10608,
    "target": "0x15007410"
   },
   {
    "off": 10699,
    "target": "0x15007410"
   },
   {
    "off": 10727,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 10832,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 10894,
    "target": "0x15007410"
   },
   {
    "off": 10922,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 10980,
    "target": "0x15007410"
   },
   {
    "off": 11069,
    "target": "0x15007410"
   },
   {
    "off": 11118,
    "target": "0x15007410"
   },
   {
    "off": 11195,
    "target": "0x15007410"
   },
   {
    "off": 11266,
    "target": "0x15007410"
   },
   {
    "off": 11368,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 11381,
    "target": "0x15006d10"
   },
   {
    "off": 11415,
    "target": "ind:eax"
   },
   {
    "off": 11429,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 11438,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 11446,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 11478,
    "target": "ind:dword ptr [eax + 0x20]"
   },
   {
    "off": 11685,
    "target": "0x15007550"
   }
  ],
  "0x15003970": [
   {
    "off": 312,
    "target": "0x150059d0"
   },
   {
    "off": 377,
    "target": "0x150058b0"
   },
   {
    "off": 1014,
    "target": "ind:dword ptr [0x150412ec]"
   },
   {
    "off": 1041,
    "target": "ind:dword ptr [0x15041220]"
   },
   {
    "off": 2472,
    "target": "0x150047f0"
   },
   {
    "off": 2485,
    "target": "0x150047f0"
   },
   {
    "off": 2505,
    "target": "0x15004d30"
   },
   {
    "off": 2525,
    "target": "0x15004d30"
   },
   {
    "off": 2538,
    "target": "0x150047f0"
   },
   {
    "off": 2642,
    "target": "0x15003e50"
   },
   {
    "off": 3536,
    "target": "0x15004e10"
   },
   {
    "off": 3553,
    "target": "0x15004e10"
   },
   {
    "off": 3563,
    "target": "0x15005310"
   },
   {
    "off": 3688,
    "target": "0x15005720"
   },
   {
    "off": 3957,
    "target": "0x15004c50"
   },
   {
    "off": 4006,
    "target": "0x15004c50"
   },
   {
    "off": 4130,
    "target": "0x15004c50"
   },
   {
    "off": 8037,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 8050,
    "target": "0x15006d10"
   },
   {
    "off": 8097,
    "target": "ind:eax"
   },
   {
    "off": 8130,
    "target": "ind:dword ptr [edi + 0x20]"
   },
   {
    "off": 8159,
    "target": "ind:dword ptr [edi + 0x20]"
   },
   {
    "off": 8174,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 8196,
    "target": "ind:dword ptr [edi + 0x20]"
   },
   {
    "off": 8214,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 8222,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 8266,
    "target": "ind:ebx"
   },
   {
    "off": 8514,
    "target": "0x150073e0"
   },
   {
    "off": 8542,
    "target": "0x15006610"
   },
   {
    "off": 8807,
    "target": "0x15007410"
   },
   {
    "off": 9138,
    "target": "ind:dword ptr [esi + 0x20]"
   },
   {
    "off": 9382,
    "target": "0x15006d20"
   },
   {
    "off": 9920,
    "target": "0x15007280"
   },
   {
    "off": 9956,
    "target": "0x15006610"
   },
   {
    "off": 9978,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 10046,
    "target": "0x15006650"
   },
   {
    "off": 10073,
    "target": "0x15006d10"
   },
   {
    "off": 10198,
    "target": "0x15007410"
   },
   {
    "off": 10257,
    "target": "0x15007410"
   },
   {
    "off": 10471,
    "target": "0x15007410"
   },
   {
    "off": 10576,
    "target": "0x15007410"
   },
   {
    "off": 10667,
    "target": "0x15007410"
   },
   {
    "off": 10695,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 10800,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 10862,
    "target": "0x15007410"
   },
   {
    "off": 10890,
    "target": "ind:dword ptr [esi + 0x24]"
   },
   {
    "off": 10948,
    "target": "0x15007410"
   },
   {
    "off": 11037,
    "target": "0x15007410"
   },
   {
    "off": 11086,
    "target": "0x15007410"
   },
   {
    "off": 11163,
    "target": "0x15007410"
   },
   {
    "off": 11234,
    "target": "0x15007410"
   },
   {
    "off": 11336,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 11349,
    "target": "0x15006d10"
   },
   {
    "off": 11383,
    "target": "ind:eax"
   },
   {
    "off": 11397,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 11406,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 11414,
    "target": "ind:dword ptr [edi + 0x24]"
   },
   {
    "off": 11446,
    "target": "ind:dword ptr [eax + 0x20]"
   },
   {
    "off": 11653,
    "target": "0x15007550"
   }
  ],
  "0x15007fa0": [
   {
    "off": 70,
    "target": "0x15007feb"
   },
   {
    "off": 183,
    "target": "ind:dword ptr [0x1504114c]"
   },
   {
    "off": 261,
    "target": "ind:dword ptr [0x1504114c]"
   }
  ],
  "0x150080c0": [
   {
    "off": 25,
    "target": "ind:dword ptr [0x1504111c]"
   },
   {
    "off": 36,
    "target": "ind:dword ptr [0x15041120]"
   },
   {
    "off": 47,
    "target": "ind:dword ptr [0x1504113c]"
   },
   {
    "off": 75,
    "target": "ind:ebx"
   },
   {
    "off": 94,
    "target": "ind:ebx"
   },
   {
    "off": 113,
    "target": "ind:ebx"
   },
   {
    "off": 132,
    "target": "ind:ebx"
   },
   {
    "off": 151,
    "target": "ind:ebx"
   },
   {
    "off": 170,
    "target": "ind:ebx"
   },
   {
    "off": 185,
    "target": "ind:ebx"
   },
   {
    "off": 200,
    "target": "ind:ebx"
   },
   {
    "off": 215,
    "target": "ind:ebx"
   },
   {
    "off": 230,
    "target": "ind:ebx"
   },
   {
    "off": 245,
    "target": "ind:ebx"
   },
   {
    "off": 260,
    "target": "ind:ebx"
   },
   {
    "off": 275,
    "target": "ind:ebx"
   },
   {
    "off": 287,
    "target": "ind:dword ptr [0x15041124]"
   },
   {
    "off": 303,
    "target": "ind:dword ptr [0x150410f8]"
   },
   {
    "off": 314,
    "target": "ind:dword ptr [0x15041124]"
   },
   {
    "off": 325,
    "target": "ind:dword ptr [0x15041128]"
   }
  ],
  "0x15008220": [],
  "0x15008430": [
   {
    "off": 17,
    "target": "ind:dword ptr [0x150410f0]"
   },
   {
    "off": 155,
    "target": "0x150084d0"
   },
   {
    "off": 202,
    "tag": "targ8:0x15009680",
    "target": "0x15009680"
   },
   {
    "off": 234,
    "target": "0x150096f0"
   },
   {
    "off": 271,
    "target": "0x150097a0"
   },
   {
    "off": 313,
    "tag": "targ9:0x15008ed0",
    "target": "0x15008ed0"
   },
   {
    "off": 347,
    "target": "0x15009280"
   },
   {
    "off": 362,
    "tag": "targ8:0x15009680",
    "target": "0x15009680"
   },
   {
    "off": 373,
    "tag": "host:0x15009a20",
    "target": "0x15009a20"
   },
   {
    "off": 383,
    "target": "ind:dword ptr [0x150410f4]"
   }
  ],
  "0x150085c0": [
   {
    "off": 23,
    "target": "ind:dword ptr [0x150410f0]"
   },
   {
    "off": 37,
    "target": "ind:dword ptr [0x15041114]"
   },
   {
    "off": 77,
    "target": "ind:dword ptr [0x1504110c]"
   },
   {
    "off": 92,
    "target": "ind:dword ptr [0x1504112c]"
   },
   {
    "off": 99,
    "target": "ind:dword ptr [0x15041130]"
   },
   {
    "off": 113,
    "target": "ind:dword ptr [0x150410f4]"
   }
  ],
  "0x15008650": [
   {
    "off": 5,
    "tag": "targ10:0x150080c0",
    "target": "0x150080c0"
   },
   {
    "off": 39,
    "target": "ind:dword ptr [0x15041120]"
   },
   {
    "off": 55,
    "target": "ind:dword ptr [0x150410f8]"
   },
   {
    "off": 76,
    "target": "ind:dword ptr [0x15041124]"
   },
   {
    "off": 87,
    "target": "ind:dword ptr [0x15041128]"
   }
  ],
  "0x15008850": [
   {
    "off": 13,
    "target": "ind:dword ptr [0x15041120]"
   },
   {
    "off": 29,
    "target": "ind:dword ptr [0x150410f8]"
   },
   {
    "off": 50,
    "target": "ind:dword ptr [0x15041124]"
   },
   {
    "off": 61,
    "target": "ind:dword ptr [0x15041128]"
   }
  ],
  "0x15008d60": [
   {
    "off": 79,
    "target": "0x150088a0"
   },
   {
    "off": 99,
    "target": "ind:eax"
   },
   {
    "off": 112,
    "target": "ind:esi"
   },
   {
    "off": 131,
    "target": "ind:eax"
   },
   {
    "off": 144,
    "target": "ind:esi"
   },
   {
    "off": 158,
    "target": "ind:dword ptr [0x15041118]"
   },
   {
    "off": 175,
    "target": "ind:esi"
   },
   {
    "off": 264,
    "target": "ind:esi"
   },
   {
    "off": 277,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   },
   {
    "off": 333,
    "target": "ind:esi"
   },
   {
    "off": 346,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   }
  ],
  "0x150091e0": [
   {
    "off": 32,
    "target": "ind:edi"
   },
   {
    "off": 71,
    "target": "ind:edi"
   },
   {
    "off": 80,
    "target": "ind:edi"
   },
   {
    "off": 119,
    "target": "ind:edi"
   },
   {
    "off": 127,
    "target": "ind:edi"
   },
   {
    "off": 140,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   }
  ],
  "0x15009560": [
   {
    "off": 56,
    "tag": "targ19:0x1503ebd4",
    "target": "0x1503ebd4"
   },
   {
    "off": 85,
    "target": "ind:dword ptr [0x15041104]"
   },
   {
    "off": 92,
    "target": "ind:dword ptr [0x1504ba9c]"
   },
   {
    "off": 129,
    "target": "ind:esi"
   },
   {
    "off": 149,
    "target": "ind:esi"
   },
   {
    "off": 172,
    "target": "ind:esi"
   },
   {
    "off": 180,
    "target": "ind:esi"
   },
   {
    "off": 210,
    "target": "ind:dword ptr [0x15041104]"
   },
   {
    "off": 217,
    "target": "ind:dword ptr [0x1504bab8]"
   },
   {
    "off": 227,
    "target": "ind:dword ptr [0x15041118]"
   },
   {
    "off": 240,
    "target": "ind:esi"
   },
   {
    "off": 251,
    "target": "ind:esi"
   },
   {
    "off": 264,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   }
  ],
  "0x1500e900": [
   {
    "off": 23,
    "target": "0x15014110"
   },
   {
    "off": 67,
    "target": "0x15014110"
   },
   {
    "off": 95,
    "tag": "#403",
    "target": "0x1502be40"
   }
  ],
  "0x1500ea60": [
   {
    "off": 24,
    "tag": "#401",
    "target": "0x1502b830"
   },
   {
    "off": 52,
    "target": "0x15013b10"
   },
   {
    "off": 71,
    "target": "0x150144c0"
   },
   {
    "off": 96,
    "target": "0x15013b10"
   },
   {
    "off": 115,
    "target": "0x150144c0"
   }
  ],
  "0x150115c0": [
   {
    "off": 17,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 65,
    "target": "ind:dword ptr [0x150412c4]"
   },
   {
    "off": 73,
    "target": "ind:dword ptr [0x150412c0]"
   }
  ],
  "0x15011640": [
   {
    "off": 109,
    "target": "0x1503c110"
   },
   {
    "off": 115,
    "target": "ind:dword ptr [0x15041410]"
   },
   {
    "off": 149,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 166,
    "target": "ind:dword ptr [0x150412bc]"
   },
   {
    "off": 194,
    "target": "ind:dword ptr [0x15041414]"
   },
   {
    "off": 218,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 249,
    "tag": "targ3:0x1503ac60",
    "target": "0x1503ac60"
   },
   {
    "off": 255,
    "tag": "targ19:0x1501d770",
    "target": "0x1501d770"
   },
   {
    "off": 291,
    "target": "ind:dword ptr [ebp - 0x208]"
   },
   {
    "off": 305,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   }
  ],
  "0x150118e0": [
   {
    "off": 40,
    "target": "0x15011780"
   },
   {
    "off": 78,
    "tag": "targ10:0x150115c0",
    "target": "0x150115c0"
   }
  ],
  "0x15016360": [
   {
    "off": 17,
    "target": "ind:dword ptr [0x15041168]"
   },
   {
    "off": 33,
    "tag": "#403",
    "target": "0x1502be40"
   }
  ],
  "0x15016390": [
   {
    "off": 32,
    "tag": "#401",
    "target": "0x1502b830"
   },
   {
    "off": 103,
    "target": "ind:dword ptr [0x150412a8]"
   },
   {
    "off": 149,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   },
   {
    "off": 174,
    "tag": "#403",
    "target": "0x1502be40"
   },
   {
    "off": 188,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   }
  ],
  "0x15016460": [
   {
    "off": 25,
    "target": "ind:dword ptr [0x1504116c]"
   },
   {
    "off": 83,
    "target": "ind:dword ptr [0x15041170]"
   }
  ],
  "0x1501b800": [
   {
    "off": 49,
    "tag": "targ19:0x1503f200",
    "target": "0x1503f200"
   }
  ],
  "0x1501b930": [],
  "0x1501b990": [
   {
    "off": 9,
    "target": "ind:dword ptr [0x1504113c]"
   },
   {
    "off": 27,
    "target": "ind:dword ptr [0x150410fc]"
   },
   {
    "off": 37,
    "target": "ind:eax"
   },
   {
    "off": 42,
    "target": "ind:dword ptr [0x150410f8]"
   }
  ],
  "0x1501ba20": [
   {
    "off": 47,
    "target": "ind:dword ptr [0x15041134]"
   },
   {
    "off": 79,
    "tag": "targ10:0x1501bd40",
    "target": "0x1501bd40"
   },
   {
    "off": 109,
    "target": "ind:dword ptr [0x15041158]"
   },
   {
    "off": 143,
    "tag": "targ19:0x1503f200",
    "target": "0x1503f200"
   },
   {
    "off": 177,
    "target": "0x15008230"
   },
   {
    "off": 190,
    "target": "0x1501c4a0"
   },
   {
    "off": 210,
    "tag": "targ8:0x1503f260",
    "target": "0x1503f260"
   },
   {
    "off": 226,
    "target": "ind:ebx"
   },
   {
    "off": 255,
    "target": "0x1501c4a0"
   },
   {
    "off": 277,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 298,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   }
  ],
  "0x1501bcc0": [],
  "0x1501bd40": [
   {
    "off": 64,
    "target": "ind:dword ptr [0x15041140]"
   },
   {
    "off": 81,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 90,
    "tag": "targ10:0x1503a610",
    "target": "0x1503a610"
   },
   {
    "off": 108,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 125,
    "tag": "targ3:0x1503ac60",
    "target": "0x1503ac60"
   },
   {
    "off": 133,
    "target": "ind:dword ptr [0x150411c0]"
   },
   {
    "off": 143,
    "target": "ind:dword ptr [0x15041118]"
   },
   {
    "off": 162,
    "target": "ind:dword ptr [0x150411c4]"
   },
   {
    "off": 238,
    "target": "ind:dword ptr [0x150412d4]"
   },
   {
    "off": 261,
    "target": "ind:dword ptr [0x150412d4]"
   },
   {
    "off": 281,
    "tag": "targ3:0x1503ac60",
    "target": "0x1503ac60"
   },
   {
    "off": 294,
    "tag": "targ19:0x1503eee8",
    "target": "0x1503eee8"
   }
  ],
  "0x1501be80": [
   {
    "off": 20,
    "target": "0x1503c110"
   },
   {
    "off": 26,
    "target": "ind:dword ptr [0x15041410]"
   }
  ],
  "0x1501c270": [
   {
    "off": 8,
    "target": "ind:dword ptr [0x150410f0]"
   },
   {
    "off": 23,
    "target": "ind:dword ptr [0x1504111c]"
   },
   {
    "off": 34,
    "target": "ind:dword ptr [0x1504111c]"
   },
   {
    "off": 41,
    "target": "ind:dword ptr [0x15041120]"
   },
   {
    "off": 54,
    "target": "ind:dword ptr [0x150410f4]"
   },
   {
    "off": 61,
    "target": "ind:dword ptr [0x15041120]"
   }
  ],
  "0x1501c2c0": [],
  "0x1501c340": [
   {
    "off": 10,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 52,
    "target": "ind:dword ptr [0x1504129c]"
   },
   {
    "off": 75,
    "tag": "#501",
    "target": "0x1503a6c0"
   },
   {
    "off": 86,
    "target": "ind:dword ptr [0x1504129c]"
   },
   {
    "off": 134,
    "tag": "targ3:0x1503ac60",
    "target": "0x1503ac60"
   },
   {
    "off": 142,
    "tag": "targ3:0x1503ac60",
    "target": "0x1503ac60"
   },
   {
    "off": 154,
    "tag": "targ3:0x1503ac60",
    "target": "0x1503ac60"
   }
  ],
  "0x1501d320": [
   {
    "off": 36,
    "target": "ind:dword ptr [0x150411b0]"
   },
   {
    "off": 55,
    "target": "ind:dword ptr [0x150410f0]"
   },
   {
    "off": 76,
    "target": "ind:esi"
   },
   {
    "off": 83,
    "target": "ind:esi"
   },
   {
    "off": 92,
    "target": "ind:dword ptr [0x150410f4]"
   },
   {
    "off": 103,
    "target": "ind:dword ptr [0x15041120]"
   },
   {
    "off": 128,
    "target": "0x1501b850"
   },
   {
    "off": 182,
    "target": "ind:dword ptr [0x15041124]"
   },
   {
    "off": 222,
    "target": "ind:dword ptr [0x150411b8]"
   }
  ],
  "0x150237b0": [
   {
    "off": 17,
    "tag": "targ19:0x1501d770",
    "target": "0x1501d770"
   },
   {
    "off": 35,
    "target": "ind:dword ptr [0x15041120]"
   },
   {
    "off": 58,
    "target": "ind:dword ptr [0x15041124]"
   },
   {
    "off": 78,
    "target": "ind:dword ptr [0x150411b4]"
   },
   {
    "off": 217,
    "target": "ind:dword ptr [0x15041124]"
   }
  ],
  "0x150243f0": [
   {
    "off": 61,
    "target": "ind:ebx"
   },
   {
    "off": 84,
    "tag": "targ10:0x15003970",
    "target": "0x15003970"
   }
  ],
  "0x15024e00": [
   {
    "off": 12,
    "target": "0x1503aad0"
   },
   {
    "off": 28,
    "target": "0x15024bd0"
   },
   {
    "off": 61,
    "tag": "#403",
    "target": "0x1502be40"
   },
   {
    "off": 77,
    "tag": "targ10:0x1503a810",
    "target": "0x1503a810"
   }
  ],
  "0x15025860": [
   {
    "off": 24,
    "target": "0x1503aad0"
   },
   {
    "off": 65,
    "tag": "targ10:0x1503a680",
    "target": "0x1503a680"
   }
  ],
  "0x15028400": [
   {
    "off": 1,
    "target": "ind:dword ptr [0x15041120]"
   }
  ],
  "0x150290a0": [
   {
    "off": 1,
    "target": "ind:dword ptr [0x15041124]"
   }
  ],
  "0x15029ef0": [
   {
    "off": 17,
    "target": "ind:dword ptr [0x15041120]"
   },
   {
    "off": 69,
    "target": "ind:dword ptr [0x15041154]"
   },
   {
    "off": 81,
    "target": "ind:dword ptr [0x150410d8]"
   },
   {
    "off": 115,
    "target": "ind:dword ptr [0x15041124]"
   }
  ],
  "0x1502cdb0": [],
  "0x1503a610": [
   {
    "off": 9,
    "tag": "targ19:0x1501d770",
    "target": "0x1501d770"
   }
  ],
  "0x1503a640": [
   {
    "off": 29,
    "tag": "targ19:0x1501d770",
    "target": "0x1501d770"
   },
   {
    "off": 49,
    "target": "ind:dword ptr [0x150412c4]"
   },
   {
    "off": 93,
    "tag": "targ19:0x1501d770",
    "target": "0x1501d770"
   },
   {
    "off": 113,
    "target": "ind:dword ptr [0x150412c0]"
   },
   {
    "off": 156,
    "tag": "targ19:0x1501d770",
    "target": "0x1501d770"
   }
  ],
  "0x1503a680": [
   {
    "off": 29,
    "tag": "targ19:0x1501d770",
    "target": "0x1501d770"
   },
   {
    "off": 49,
    "target": "ind:dword ptr [0x150412c0]"
   },
   {
    "off": 92,
    "tag": "targ19:0x1501d770",
    "target": "0x1501d770"
   }
  ],
  "0x1503a810": [
   {
    "off": 13,
    "tag": "targ19:0x1501d770",
    "target": "0x1501d770"
   },
   {
    "off": 28,
    "tag": "targ19:0x1503ab50",
    "target": "0x1503ab50"
   },
   {
    "off": 45,
    "tag": "#401",
    "target": "0x1502b830"
   },
   {
    "off": 55,
    "tag": "targ19:0x1503f200",
    "target": "0x1503f200"
   }
  ],
  "0x1503eab0": [
   {
    "off": 76,
    "tag": "targ10:0x150037a0",
    "target": "0x150037a0"
   },
   {
    "off": 119,
    "tag": "targ10:0x150037a0",
    "target": "0x150037a0"
   },
   {
    "off": 187,
    "target": "0x150037e0"
   },
   {
    "off": 198,
    "target": "0x1503e720"
   }
  ]
 },
 "CALLSTAT": {
  "newt": {
   "0x15002180": [
    "0x15002160+18"
   ],
   "0x15002bc0": [
    "0x15002160+2064",
    "0x15002160+3089",
    "0x15002160+4431",
    "0x15002470+1280",
    "0x15002470+2305",
    "0x15002470+3647",
    "0x150028b0+192",
    "0x150028b0+1217",
    "0x150028b0+2559"
   ],
   "0x15003120": [
    "0x15002160+3225",
    "0x15002160+4599",
    "0x15002470+2441",
    "0x15002470+3815",
    "0x150028b0+1353",
    "0x150028b0+2727"
   ],
   "0x150037e0": [
    "0x15002160+6139",
    "0x15002470+5355",
    "0x150028b0+4267",
    "0x150037a0+443",
    "0x15003950+11",
    "0x1503eab0+187"
   ],
   "0x15003d90": [
    "0x15002160+580"
   ],
   "0x15003e50": [
    "0x15002160+1427",
    "0x15002160+8802",
    "0x15002470+643",
    "0x15002470+8018",
    "0x150028b0+6930",
    "0x150037a0+3106",
    "0x15003950+2674",
    "0x15003970+2642"
   ],
   "0x15003fa0": [
    "0x15002160+1414",
    "0x15002470+630"
   ],
   "0x15004280": [
    "0x15002160+2146",
    "0x15002160+2308",
    "0x15002160+2478",
    "0x15002160+3690",
    "0x15002160+3857",
    "0x15002160+4989",
    "0x15002160+5255",
    "0x15002160+5529",
    "0x15002470+1362",
    "0x15002470+1524",
    "0x15002470+1694",
    "0x15002470+2906",
    "0x15002470+3073",
    "0x15002470+4205",
    "0x15002470+4471",
    "0x15002470+4745",
    "0x150028b0+274",
    "0x150028b0+436",
    "0x150028b0+606",
    "0x150028b0+1818",
    "0x150028b0+1985",
    "0x150028b0+3117",
    "0x150028b0+3383",
    "0x150028b0+3657"
   ],
   "0x150047f0": [
    "0x15002160+8632",
    "0x15002160+8645",
    "0x15002160+8698",
    "0x15002470+7848",
    "0x15002470+7861",
    "0x15002470+7914",
    "0x150028b0+6760",
    "0x150028b0+6773",
    "0x150028b0+6826",
    "0x150037a0+2936",
    "0x150037a0+2949",
    "0x150037a0+3002",
    "0x15003950+2504",
    "0x15003950+2517",
    "0x15003950+2570",
    "0x15003970+2472",
    "0x15003970+2485",
    "0x15003970+2538"
   ],
   "0x15004c50": [
    "0x15002160+10117",
    "0x15002160+10166",
    "0x15002160+10290",
    "0x15002470+9333",
    "0x15002470+9382",
    "0x15002470+9506",
    "0x150028b0+8245",
    "0x150028b0+8294",
    "0x150028b0+8418",
    "0x150037a0+4421",
    "0x150037a0+4470",
    "0x150037a0+4594",
    "0x15003950+3989",
    "0x15003950+4038",
    "0x15003950+4162",
    "0x15003970+3957",
    "0x15003970+4006",
    "0x15003970+4130"
   ],
   "0x15004d30": [
    "0x15002160+8665",
    "0x15002160+8685",
    "0x15002470+7881",
    "0x15002470+7901",
    "0x150028b0+6793",
    "0x150028b0+6813",
    "0x150037a0+2969",
    "0x150037a0+2989",
    "0x15003950+2537",
    "0x15003950+2557",
    "0x15003970+2505",
    "0x15003970+2525"
   ],
   "0x15004e10": [
    "0x15002160+9696",
    "0x15002160+9713",
    "0x15002470+8912",
    "0x15002470+8929",
    "0x150028b0+7824",
    "0x150028b0+7841",
    "0x150037a0+4000",
    "0x150037a0+4017",
    "0x15003950+3568",
    "0x15003950+3585",
    "0x15003970+3536",
    "0x15003970+3553"
   ],
   "0x15005310": [
    "0x15002160+9723",
    "0x15002470+8939",
    "0x150028b0+7851",
    "0x150037a0+4027",
    "0x15003950+3595",
    "0x15003970+3563"
   ],
   "0x15005720": [
    "0x15002160+9848",
    "0x15002470+9064",
    "0x150028b0+7976",
    "0x150037a0+4152",
    "0x15003950+3720",
    "0x15003970+3688"
   ],
   "0x15005790": [
    "0x15002160+2917",
    "0x15002470+2133",
    "0x150028b0+1045"
   ],
   "0x150058b0": [
    "0x15002160+6046",
    "0x15002160+6537",
    "0x15002470+5262",
    "0x15002470+5753",
    "0x150028b0+4174",
    "0x150028b0+4665",
    "0x150037a0+350",
    "0x150037a0+841",
    "0x15003950+409",
    "0x15003970+377"
   ],
   "0x15005920": [
    "0x15002160+5963",
    "0x15002470+5179",
    "0x150028b0+4091",
    "0x150037a0+267"
   ],
   "0x150059d0": [
    "0x15002160+6472",
    "0x15002470+5688",
    "0x150028b0+4600",
    "0x150037a0+776",
    "0x15003950+344",
    "0x15003970+312"
   ],
   "0x150065a0": [
    "0x15002160+5726",
    "0x15002160+6080",
    "0x15002470+4942",
    "0x15002470+5296",
    "0x150028b0+3854",
    "0x150028b0+4208",
    "0x150037a0+30",
    "0x150037a0+384"
   ],
   "0x15006610": [
    "0x150037a0+9006",
    "0x150037a0+10420",
    "0x15003950+8574",
    "0x15003950+9988",
    "0x15003970+8542",
    "0x15003970+9956"
   ],
   "0x15006650": [
    "0x150037a0+10510",
    "0x15003950+10078",
    "0x15003970+10046"
   ],
   "0x15006d10": [
    "0x150037a0+8514",
    "0x150037a0+10537",
    "0x150037a0+11813",
    "0x15003950+8082",
    "0x15003950+10105",
    "0x15003950+11381",
    "0x15003970+8050",
    "0x15003970+10073",
    "0x15003970+11349"
   ],
   "0x15006d20": [
    "0x150037a0+9846",
    "0x15003950+9414",
    "0x15003970+9382"
   ],
   "0x15007280": [
    "0x150037a0+10384",
    "0x15003950+9952",
    "0x15003970+9920"
   ],
   "0x150073e0": [
    "0x150037a0+8978",
    "0x15003950+8546",
    "0x15003970+8514"
   ],
   "0x15007410": [
    "0x150037a0+9271",
    "0x150037a0+10662",
    "0x150037a0+10721",
    "0x150037a0+10935",
    "0x150037a0+11040",
    "0x150037a0+11131",
    "0x150037a0+11326",
    "0x150037a0+11412",
    "0x150037a0+11501",
    "0x150037a0+11550",
    "0x150037a0+11627",
    "0x150037a0+11698",
    "0x15003950+8839",
    "0x15003950+10230",
    "0x15003950+10289",
    "0x15003950+10503",
    "0x15003950+10608",
    "0x15003950+10699",
    "0x15003950+10894",
    "0x15003950+10980",
    "0x15003950+11069",
    "0x15003950+11118",
    "0x15003950+11195",
    "0x15003950+11266",
    "0x15003970+8807",
    "0x15003970+10198",
    "0x15003970+10257",
    "0x15003970+10471",
    "0x15003970+10576",
    "0x15003970+10667",
    "0x15003970+10862",
    "0x15003970+10948",
    "0x15003970+11037",
    "0x15003970+11086",
    "0x15003970+11163",
    "0x15003970+11234"
   ],
   "0x15007550": [
    "0x15003950+11685",
    "0x15003970+11653"
   ],
   "0x15007feb": [
    "0x15007fa0+70"
   ],
   "0x15008230": [
    "0x1501ba20+177"
   ],
   "0x150084d0": [
    "0x15008430+155"
   ],
   "0x150088a0": [
    "0x15008d60+79"
   ],
   "0x15009280": [
    "0x15008430+347"
   ],
   "0x150096f0": [
    "0x15008430+234"
   ],
   "0x150097a0": [
    "0x15008430+271"
   ],
   "0x15011780": [
    "0x150118e0+40"
   ],
   "0x15013b10": [
    "0x1500ea60+52",
    "0x1500ea60+96"
   ],
   "0x15014110": [
    "0x1500e900+23",
    "0x1500e900+67"
   ],
   "0x150144c0": [
    "0x1500ea60+71",
    "0x1500ea60+115"
   ],
   "0x1501b850": [
    "0x1501d320+128"
   ],
   "0x1501c4a0": [
    "0x1501ba20+190",
    "0x1501ba20+255"
   ],
   "0x15024bd0": [
    "0x15024e00+28"
   ],
   "0x1503aad0": [
    "0x15024e00+12",
    "0x15025860+24"
   ],
   "0x1503c110": [
    "0x15011640+109",
    "0x1501be80+20"
   ],
   "0x1503e720": [
    "0x1503eab0+198"
   ]
  },
  "t10t": [
   [
    "0x15002160",
    741,
    "0x150028b0"
   ],
   [
    "0x15008650",
    5,
    "0x150080c0"
   ],
   [
    "0x150118e0",
    78,
    "0x150115c0"
   ],
   [
    "0x1501ba20",
    79,
    "0x1501bd40"
   ],
   [
    "0x1501bd40",
    90,
    "0x1503a610"
   ],
   [
    "0x150243f0",
    84,
    "0x15003970"
   ],
   [
    "0x15024e00",
    77,
    "0x1503a810"
   ],
   [
    "0x15025860",
    65,
    "0x1503a680"
   ],
   [
    "0x1503eab0",
    76,
    "0x150037a0"
   ],
   [
    "0x1503eab0",
    119,
    "0x150037a0"
   ]
  ],
  "t19t": [
   [
    "0x15008d60",
    277,
    "0x1503eee8"
   ],
   [
    "0x15008d60",
    346,
    "0x1503eee8"
   ],
   [
    "0x150091e0",
    140,
    "0x1503eee8"
   ],
   [
    "0x15009560",
    56,
    "0x1503ebd4"
   ],
   [
    "0x15009560",
    264,
    "0x1503eee8"
   ],
   [
    "0x150115c0",
    17,
    "0x1503ab50"
   ],
   [
    "0x15011640",
    255,
    "0x1501d770"
   ],
   [
    "0x15011640",
    305,
    "0x1503eee8"
   ],
   [
    "0x15016390",
    149,
    "0x1503eee8"
   ],
   [
    "0x15016390",
    188,
    "0x1503eee8"
   ],
   [
    "0x1501b800",
    49,
    "0x1503f200"
   ],
   [
    "0x1501ba20",
    143,
    "0x1503f200"
   ],
   [
    "0x1501ba20",
    298,
    "0x1503eee8"
   ],
   [
    "0x1501bd40",
    108,
    "0x1503ab50"
   ],
   [
    "0x1501bd40",
    294,
    "0x1503eee8"
   ],
   [
    "0x1501c340",
    10,
    "0x1503ab50"
   ],
   [
    "0x150237b0",
    17,
    "0x1501d770"
   ],
   [
    "0x1503a610",
    9,
    "0x1501d770"
   ],
   [
    "0x1503a640",
    29,
    "0x1501d770"
   ],
   [
    "0x1503a640",
    93,
    "0x1501d770"
   ],
   [
    "0x1503a640",
    156,
    "0x1501d770"
   ],
   [
    "0x1503a680",
    29,
    "0x1501d770"
   ],
   [
    "0x1503a680",
    92,
    "0x1501d770"
   ],
   [
    "0x1503a810",
    13,
    "0x1501d770"
   ],
   [
    "0x1503a810",
    28,
    "0x1503ab50"
   ],
   [
    "0x1503a810",
    55,
    "0x1503f200"
   ]
  ],
  "t29t": [],
  "t2h": [
   [
    "0x15008430",
    373,
    "0x15009a20"
   ]
  ],
  "t2s": [
   [
    "0x1500e900",
    95,
    "0x1502be40",
    "#403"
   ],
   [
    "0x1500ea60",
    24,
    "0x1502b830",
    "#401"
   ],
   [
    "0x15011640",
    149,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x15011640",
    218,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x15016360",
    33,
    "0x1502be40",
    "#403"
   ],
   [
    "0x15016390",
    32,
    "0x1502b830",
    "#401"
   ],
   [
    "0x15016390",
    174,
    "0x1502be40",
    "#403"
   ],
   [
    "0x1501ba20",
    277,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x1501bd40",
    81,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x1501c340",
    75,
    "0x1503a6c0",
    "#501"
   ],
   [
    "0x15024e00",
    61,
    "0x1502be40",
    "#403"
   ],
   [
    "0x1503a810",
    45,
    "0x1502b830",
    "#401"
   ]
  ],
  "t3t": [
   [
    "0x15011640",
    249,
    "0x1503ac60"
   ],
   [
    "0x1501bd40",
    125,
    "0x1503ac60"
   ],
   [
    "0x1501bd40",
    281,
    "0x1503ac60"
   ],
   [
    "0x1501c340",
    134,
    "0x1503ac60"
   ],
   [
    "0x1501c340",
    142,
    "0x1503ac60"
   ],
   [
    "0x1501c340",
    154,
    "0x1503ac60"
   ]
  ],
  "t4t": [],
  "t5t": [],
  "t6t": [],
  "t7t": [],
  "t8t": [
   [
    "0x15008430",
    202,
    "0x15009680"
   ],
   [
    "0x15008430",
    362,
    "0x15009680"
   ],
   [
    "0x1501ba20",
    210,
    "0x1503f260"
   ]
  ],
  "t9t": [
   [
    "0x15008430",
    313,
    "0x15008ed0"
   ]
  ]
 },
 "CEN": {
  "0x15002160": {
   "dw": [],
   "e8": [
    "0x15015fc6"
   ],
   "e9": []
  },
  "0x15002470": {
   "dw": [],
   "e8": [
    "0x15015fd9"
   ],
   "e9": []
  },
  "0x150028b0": {
   "dw": [],
   "e8": [
    "0x15002445",
    "0x15015feb",
    "0x15016016"
   ],
   "e9": []
  },
  "0x150037a0": {
   "dw": [],
   "e8": [
    "0x150160d8",
    "0x15016103",
    "0x15023bca",
    "0x15025f93",
    "0x1503e72c",
    "0x1503e757",
    "0x1503e879",
    "0x1503e985",
    "0x1503ea80",
    "0x1503eafc",
    "0x1503eb27"
   ],
   "e9": []
  },
  "0x15003950": {
   "dw": [],
   "e8": [
    "0x150160b3",
    "0x1502543f",
    "0x15025fb0"
   ],
   "e9": []
  },
  "0x15003970": {
   "dw": [],
   "e8": [
    "0x150160c6",
    "0x15024444",
    "0x1503ea04"
   ],
   "e9": []
  },
  "0x15007fa0": {
   "dw": [],
   "e8": [
    "0x1501cbab"
   ],
   "e9": []
  },
  "0x150080c0": {
   "dw": [],
   "e8": [
    "0x15007f16",
    "0x15008655",
    "0x150086df",
    "0x15008f16",
    "0x150098f9"
   ],
   "e9": [
    "0x15008225"
   ]
  },
  "0x15008220": {
   "dw": [],
   "e8": [
    "0x1501cae2"
   ],
   "e9": []
  },
  "0x15008430": {
   "dw": [],
   "e8": [
    "0x1501cce3"
   ],
   "e9": []
  },
  "0x150085c0": {
   "dw": [],
   "e8": [
    "0x1501cd9e"
   ],
   "e9": []
  },
  "0x15008650": {
   "dw": [],
   "e8": [
    "0x1501cd1c"
   ],
   "e9": []
  },
  "0x15008850": {
   "dw": [],
   "e8": [
    "0x1501cdd7"
   ],
   "e9": []
  },
  "0x15008d60": {
   "dw": [],
   "e8": [
    "0x1500906b"
   ],
   "e9": []
  },
  "0x150091e0": {
   "dw": [],
   "e8": [
    "0x15008efe",
    "0x150090c1",
    "0x1500929a",
    "0x150096ff",
    "0x150097d3"
   ],
   "e9": []
  },
  "0x15009560": {
   "dw": [],
   "e8": [
    "0x15009140"
   ],
   "e9": []
  },
  "0x1500e900": {
   "dw": [
    "0x15041c73",
    "0x1504aba3"
   ],
   "e8": [
    "0x1500eb25"
   ],
   "e9": []
  },
  "0x1500ea60": {
   "dw": [
    "0x15028ec1"
   ],
   "e8": [
    "0x1500eb80",
    "0x1500edd8",
    "0x1500ef5e",
    "0x1500f11e"
   ],
   "e9": []
  },
  "0x150115c0": {
   "dw": [],
   "e8": [
    "0x1501192e",
    "0x15011ade"
   ],
   "e9": []
  },
  "0x15011640": {
   "dw": [],
   "e8": [
    "0x1501199a",
    "0x15011bca",
    "0x15011d5b",
    "0x150120e6"
   ],
   "e9": []
  },
  "0x150118e0": {
   "dw": [],
   "e8": [
    "0x15011b7f",
    "0x15011ce0"
   ],
   "e9": []
  },
  "0x15016360": {
   "dw": [],
   "e8": [
    "0x15023e3b",
    "0x15023fc5",
    "0x1502402c",
    "0x15024074"
   ],
   "e9": []
  },
  "0x15016390": {
   "dw": [],
   "e8": [
    "0x15023e1d",
    "0x15023f8b",
    "0x15023f9c",
    "0x1502400f",
    "0x15024057"
   ],
   "e9": []
  },
  "0x15016460": {
   "dw": [],
   "e8": [
    "0x15023d68",
    "0x15023f3c"
   ],
   "e9": []
  },
  "0x1501b800": {
   "dw": [
    "0x1500e218",
    "0x15010b29",
    "0x15011e59",
    "0x150138e1",
    "0x15016354",
    "0x150191e1",
    "0x15019d53",
    "0x1501ae3e",
    "0x1501b378",
    "0x1501e0b4",
    "0x150221d3",
    "0x150236e6",
    "0x15023908",
    "0x15024144",
    "0x150246a4",
    "0x15024708",
    "0x1502471c",
    "0x15024742",
    "0x15024eb6",
    "0x15024f59",
    "0x15024fa2",
    "0x15025025",
    "0x15025090",
    "0x15025105",
    "0x1502513e",
    "0x15025804",
    "0x150259f6",
    "0x15026136",
    "0x15026792",
    "0x1502a913",
    "0x1502b3a7",
    "0x1502ce17",
    "0x1502f726",
    "0x15030302",
    "0x150333d4",
    "0x15033d81",
    "0x1503534d",
    "0x15036329",
    "0x1503633e",
    "0x1503c0b5",
    "0x1503cfa1",
    "0x1505dcbf"
   ],
   "e8": [
    "0x1501cc56",
    "0x1501cd17",
    "0x1501cdd2"
   ],
   "e9": []
  },
  "0x1501b930": {
   "dw": [],
   "e8": [
    "0x1501d06e"
   ],
   "e9": []
  },
  "0x1501b990": {
   "dw": [],
   "e8": [
    "0x1501cea2"
   ],
   "e9": []
  },
  "0x1501ba20": {
   "dw": [],
   "e8": [
    "0x1501ccb2"
   ],
   "e9": []
  },
  "0x1501bcc0": {
   "dw": [],
   "e8": [
    "0x1501ce60"
   ],
   "e9": []
  },
  "0x1501bd40": {
   "dw": [],
   "e8": [
    "0x1501ba6f",
    "0x1501cbc8",
    "0x1501cd54",
    "0x1501ce4a",
    "0x1501d19d"
   ],
   "e9": []
  },
  "0x1501be80": {
   "dw": [],
   "e8": [
    "0x1501bc0b",
    "0x1501c8cd",
    "0x1501c9af",
    "0x1501c9e9",
    "0x1501ca27",
    "0x1501ca64",
    "0x1501cab5",
    "0x1501cebf",
    "0x1501cf03",
    "0x1501cf3b",
    "0x1501cf7c"
   ],
   "e9": []
  },
  "0x1501c270": {
   "dw": [],
   "e8": [
    "0x1501caec",
    "0x1501cfae"
   ],
   "e9": []
  },
  "0x1501c2c0": {
   "dw": [],
   "e8": [
    "0x1501ce70"
   ],
   "e9": []
  },
  "0x1501c340": {
   "dw": [],
   "e8": [
    "0x1501c90a"
   ],
   "e9": []
  },
  "0x1501d320": {
   "dw": [
    "0x1504638c"
   ],
   "e8": [
    "0x1501c8b8"
   ],
   "e9": []
  },
  "0x150237b0": {
   "dw": [
    "0x15046090"
   ],
   "e8": [
    "0x1500f6f6",
    "0x1500f9a2",
    "0x1500fa2b",
    "0x1500fd14",
    "0x150111a9",
    "0x15024319",
    "0x15024334",
    "0x1502435d",
    "0x15026046"
   ],
   "e9": []
  },
  "0x150243f0": {
   "dw": [],
   "e8": [
    "0x150242f9",
    "0x15025a6f",
    "0x15025ffc"
   ],
   "e9": []
  },
  "0x15024e00": {
   "dw": [],
   "e8": [
    "0x15023ea8",
    "0x15023ee6",
    "0x15023f0f"
   ],
   "e9": []
  },
  "0x15025860": {
   "dw": [],
   "e8": [
    "0x15023e97",
    "0x15023ed5",
    "0x15023efd",
    "0x150245a9",
    "0x150245ed",
    "0x1502465e"
   ],
   "e9": []
  },
  "0x15028400": {
   "dw": [
    "0x15045ed8",
    "0x1505a04f"
   ],
   "e8": [
    "0x1502426d",
    "0x150258f4",
    "0x15025a14",
    "0x15025b47",
    "0x15025bef",
    "0x15025f23"
   ],
   "e9": []
  },
  "0x150290a0": {
   "dw": [
    "0x15045ef8"
   ],
   "e8": [
    "0x150243b3",
    "0x150259b4",
    "0x15025a53",
    "0x15025a79",
    "0x15025add",
    "0x15025aee",
    "0x15025b9c",
    "0x15025c0a",
    "0x1502601d",
    "0x1502605f"
   ],
   "e9": []
  },
  "0x15029ef0": {
   "dw": [
    "0x150464dc"
   ],
   "e8": [
    "0x1501c7e3",
    "0x15029a29",
    "0x1503c03a"
   ],
   "e9": []
  },
  "0x1502cdb0": {
   "dw": [
    "0x1504646c"
   ],
   "e8": [
    "0x1501c58b",
    "0x1501d012"
   ],
   "e9": []
  },
  "0x1503a610": {
   "dw": [
    "0x1504653c",
    "0x15046544"
   ],
   "e8": [
    "0x15008f63",
    "0x15009940",
    "0x1501bd9a",
    "0x1501c886",
    "0x1501c897",
    "0x1501f332",
    "0x1501f35c",
    "0x15022497",
    "0x15022ed6",
    "0x15022ee6",
    "0x15023e58",
    "0x15024595",
    "0x15024ed2",
    "0x15025341",
    "0x15025487",
    "0x1502934a",
    "0x15029359",
    "0x1502983d"
   ],
   "e9": []
  },
  "0x1503a640": {
   "dw": [
    "0x15046444"
   ],
   "e8": [
    "0x15023d8b",
    "0x15023da3",
    "0x15023e09",
    "0x1502460b"
   ],
   "e9": []
  },
  "0x1503a680": {
   "dw": [
    "0x15046448"
   ],
   "e8": [
    "0x15023e86",
    "0x15023ec4",
    "0x15025357",
    "0x150258a1",
    "0x1503e6e2"
   ],
   "e9": []
  },
  "0x1503a810": {
   "dw": [
    "0x15046440"
   ],
   "e8": [
    "0x15011fcd",
    "0x15022e35",
    "0x15023e70",
    "0x15024e4d",
    "0x150252ad",
    "0x1502531b",
    "0x15025330",
    "0x150254f5",
    "0x150255e4",
    "0x150256d4",
    "0x15025791"
   ],
   "e9": []
  },
  "0x1503eab0": {
   "dw": [],
   "e8": [
    "0x1502437f",
    "0x150243a1",
    "0x15026056"
   ],
   "e9": []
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
 "MNEM": {
  "0x15002160": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -1757
    ],
    [
     "pop",
     -227
    ],
    [
     "cmp",
     -219
    ],
    [
     "nop",
     -186
    ],
    [
     "add",
     -149
    ],
    [
     "inc",
     -135
    ],
    [
     "test",
     -125
    ],
    [
     "push",
     -123
    ],
    [
     "jne",
     -110
    ],
    [
     "je",
     -103
    ],
    [
     "sub",
     -93
    ],
    [
     "xor",
     -85
    ],
    [
     "lea",
     -72
    ],
    [
     "movzx",
     -71
    ],
    [
     "dec",
     -63
    ],
    [
     "jmp",
     -59
    ],
    [
     "ret",
     -59
    ],
    [
     "call",
     -56
    ],
    [
     "shl",
     -48
    ],
    [
     "shr",
     -45
    ],
    [
     "and",
     -38
    ],
    [
     "or",
     -28
    ],
    [
     "jl",
     -24
    ],
    [
     "jle",
     -24
    ],
    [
     "jbe",
     -20
    ],
    [
     "jge",
     -17
    ],
    [
     "jb",
     -16
    ],
    [
     "jg",
     -13
    ],
    [
     "rep movsb",
     -13
    ],
    [
     "rep movsd",
     -13
    ],
    [
     "ja",
     -11
    ],
    [
     "jae",
     -10
    ],
    [
     "sete",
     -10
    ],
    [
     "setne",
     -6
    ],
    [
     "imul",
     -4
    ],
    [
     "neg",
     -4
    ],
    [
     "adc",
     -3
    ],
    [
     "rep stosd",
     -3
    ],
    [
     "sbb",
     -3
    ],
    [
     "div",
     -2
    ],
    [
     "not",
     -2
    ],
    [
     "rep stosb",
     -2
    ],
    [
     "sar",
     -2
    ],
    [
     "cdq",
     -1
    ],
    [
     "cli",
     -1
    ],
    [
     "lds",
     -1
    ],
    [
     "mul",
     -1
    ],
    [
     "popfd",
     -1
    ]
   ]
  },
  "0x15002470": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -1764
    ],
    [
     "cmp",
     -201
    ],
    [
     "pop",
     -201
    ],
    [
     "nop",
     -172
    ],
    [
     "add",
     -160
    ],
    [
     "inc",
     -146
    ],
    [
     "test",
     -127
    ],
    [
     "push",
     -111
    ],
    [
     "jne",
     -105
    ],
    [
     "sub",
     -101
    ],
    [
     "je",
     -96
    ],
    [
     "xor",
     -83
    ],
    [
     "movzx",
     -73
    ],
    [
     "jmp",
     -68
    ],
    [
     "lea",
     -67
    ],
    [
     "dec",
     -63
    ],
    [
     "ret",
     -53
    ],
    [
     "shl",
     -53
    ],
    [
     "call",
     -48
    ],
    [
     "shr",
     -47
    ],
    [
     "or",
     -39
    ],
    [
     "and",
     -36
    ],
    [
     "jle",
     -29
    ],
    [
     "jbe",
     -20
    ],
    [
     "jl",
     -20
    ],
    [
     "jb",
     -16
    ],
    [
     "jge",
     -15
    ],
    [
     "rep movsb",
     -13
    ],
    [
     "rep movsd",
     -13
    ],
    [
     "ja",
     -11
    ],
    [
     "jae",
     -10
    ],
    [
     "jg",
     -10
    ],
    [
     "sete",
     -10
    ],
    [
     "setne",
     -6
    ],
    [
     "imul",
     -4
    ],
    [
     "adc",
     -3
    ],
    [
     "div",
     -2
    ],
    [
     "neg",
     -2
    ],
    [
     "not",
     -2
    ],
    [
     "rep stosd",
     -2
    ],
    [
     "sar",
     -2
    ],
    [
     "sbb",
     -2
    ],
    [
     "cdq",
     -1
    ],
    [
     "cli",
     -1
    ],
    [
     "lds",
     -1
    ],
    [
     "popfd",
     -1
    ],
    [
     "rep stosb",
     -1
    ]
   ]
  },
  "0x150028b0": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -1746
    ],
    [
     "cmp",
     -191
    ],
    [
     "nop",
     -166
    ],
    [
     "pop",
     -162
    ],
    [
     "add",
     -158
    ],
    [
     "inc",
     -151
    ],
    [
     "sub",
     -107
    ],
    [
     "push",
     -106
    ],
    [
     "test",
     -103
    ],
    [
     "jne",
     -86
    ],
    [
     "movzx",
     -84
    ],
    [
     "je",
     -80
    ],
    [
     "xor",
     -77
    ],
    [
     "jmp",
     -74
    ],
    [
     "lea",
     -71
    ],
    [
     "dec",
     -63
    ],
    [
     "shl",
     -63
    ],
    [
     "or",
     -49
    ],
    [
     "ret",
     -47
    ],
    [
     "call",
     -45
    ],
    [
     "shr",
     -45
    ],
    [
     "jle",
     -37
    ],
    [
     "and",
     -30
    ],
    [
     "jl",
     -19
    ],
    [
     "jb",
     -17
    ],
    [
     "jbe",
     -16
    ],
    [
     "jge",
     -15
    ],
    [
     "ja",
     -11
    ],
    [
     "jae",
     -11
    ],
    [
     "rep movsb",
     -10
    ],
    [
     "rep movsd",
     -10
    ],
    [
     "sete",
     -9
    ],
    [
     "jg",
     -8
    ],
    [
     "setne",
     -6
    ],
    [
     "imul",
     -4
    ],
    [
     "adc",
     -3
    ],
    [
     "neg",
     -2
    ],
    [
     "not",
     -2
    ],
    [
     "sbb",
     -2
    ],
    [
     "cdq",
     -1
    ],
    [
     "cli",
     -1
    ],
    [
     "div",
     -1
    ],
    [
     "lds",
     -1
    ],
    [
     "popfd",
     -1
    ],
    [
     "rep stosd",
     -1
    ],
    [
     "sar",
     -1
    ]
   ]
  },
  "0x150037a0": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -1764
    ],
    [
     "pop",
     -184
    ],
    [
     "add",
     -180
    ],
    [
     "cmp",
     -170
    ],
    [
     "push",
     -138
    ],
    [
     "nop",
     -133
    ],
    [
     "inc",
     -128
    ],
    [
     "sub",
     -95
    ],
    [
     "jmp",
     -85
    ],
    [
     "movzx",
     -82
    ],
    [
     "lea",
     -75
    ],
    [
     "jne",
     -72
    ],
    [
     "test",
     -72
    ],
    [
     "je",
     -68
    ],
    [
     "call",
     -67
    ],
    [
     "shl",
     -65
    ],
    [
     "dec",
     -59
    ],
    [
     "or",
     -56
    ],
    [
     "shr",
     -54
    ],
    [
     "ret",
     -53
    ],
    [
     "xor",
     -53
    ],
    [
     "jle",
     -36
    ],
    [
     "and",
     -27
    ],
    [
     "jae",
     -18
    ],
    [
     "jb",
     -15
    ],
    [
     "jge",
     -15
    ],
    [
     "jl",
     -12
    ],
    [
     "ja",
     -10
    ],
    [
     "jg",
     -9
    ],
    [
     "jbe",
     -5
    ],
    [
     "adc",
     -4
    ],
    [
     "imul",
     -4
    ],
    [
     "neg",
     -4
    ],
    [
     "div",
     -3
    ],
    [
     "not",
     -3
    ],
    [
     "sbb",
     -3
    ],
    [
     "setne",
     -2
    ],
    [
     "aad",
     -1
    ],
    [
     "cdq",
     -1
    ],
    [
     "cli",
     -1
    ],
    [
     "lds",
     -1
    ],
    [
     "popfd",
     -1
    ],
    [
     "rep movsb",
     -1
    ],
    [
     "rep movsd",
     -1
    ],
    [
     "rep stosd",
     -1
    ],
    [
     "sar",
     -1
    ],
    [
     "sete",
     -1
    ]
   ]
  },
  "0x15003950": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -1773
    ],
    [
     "add",
     -182
    ],
    [
     "pop",
     -164
    ],
    [
     "cmp",
     -159
    ],
    [
     "push",
     -135
    ],
    [
     "inc",
     -129
    ],
    [
     "nop",
     -122
    ],
    [
     "sub",
     -100
    ],
    [
     "jmp",
     -92
    ],
    [
     "movzx",
     -89
    ],
    [
     "lea",
     -79
    ],
    [
     "test",
     -74
    ],
    [
     "jne",
     -67
    ],
    [
     "shl",
     -65
    ],
    [
     "dec",
     -61
    ],
    [
     "call",
     -60
    ],
    [
     "je",
     -60
    ],
    [
     "or",
     -57
    ],
    [
     "shr",
     -55
    ],
    [
     "xor",
     -50
    ],
    [
     "ret",
     -45
    ],
    [
     "jle",
     -36
    ],
    [
     "and",
     -27
    ],
    [
     "jae",
     -20
    ],
    [
     "jb",
     -18
    ],
    [
     "jge",
     -14
    ],
    [
     "ja",
     -11
    ],
    [
     "jl",
     -11
    ],
    [
     "jg",
     -8
    ],
    [
     "jbe",
     -5
    ],
    [
     "adc",
     -4
    ],
    [
     "imul",
     -4
    ],
    [
     "div",
     -3
    ],
    [
     "not",
     -3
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
     "setne",
     -2
    ],
    [
     "aad",
     -1
    ],
    [
     "cdq",
     -1
    ],
    [
     "cli",
     -1
    ],
    [
     "lds",
     -1
    ],
    [
     "popfd",
     -1
    ],
    [
     "rep movsb",
     -1
    ],
    [
     "rep movsd",
     -1
    ],
    [
     "rep stosd",
     -1
    ],
    [
     "sar",
     -1
    ],
    [
     "sete",
     -1
    ]
   ]
  },
  "0x15003970": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -1774
    ],
    [
     "add",
     -182
    ],
    [
     "pop",
     -164
    ],
    [
     "cmp",
     -160
    ],
    [
     "push",
     -133
    ],
    [
     "inc",
     -129
    ],
    [
     "nop",
     -109
    ],
    [
     "sub",
     -100
    ],
    [
     "jmp",
     -93
    ],
    [
     "movzx",
     -89
    ],
    [
     "lea",
     -80
    ],
    [
     "test",
     -74
    ],
    [
     "jne",
     -67
    ],
    [
     "shl",
     -65
    ],
    [
     "dec",
     -61
    ],
    [
     "je",
     -61
    ],
    [
     "call",
     -59
    ],
    [
     "or",
     -57
    ],
    [
     "shr",
     -55
    ],
    [
     "xor",
     -50
    ],
    [
     "ret",
     -44
    ],
    [
     "jle",
     -36
    ],
    [
     "and",
     -27
    ],
    [
     "jae",
     -21
    ],
    [
     "jb",
     -18
    ],
    [
     "jge",
     -14
    ],
    [
     "ja",
     -11
    ],
    [
     "jl",
     -11
    ],
    [
     "jg",
     -8
    ],
    [
     "jbe",
     -5
    ],
    [
     "adc",
     -4
    ],
    [
     "imul",
     -4
    ],
    [
     "div",
     -3
    ],
    [
     "not",
     -3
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
     "setne",
     -2
    ],
    [
     "aad",
     -1
    ],
    [
     "cdq",
     -1
    ],
    [
     "cli",
     -1
    ],
    [
     "lds",
     -1
    ],
    [
     "popfd",
     -1
    ],
    [
     "rep movsb",
     -1
    ],
    [
     "rep movsd",
     -1
    ],
    [
     "rep stosd",
     -1
    ],
    [
     "sar",
     -1
    ],
    [
     "sete",
     -1
    ]
   ]
  },
  "0x15007fa0": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -44
    ],
    [
     "jmp",
     -9
    ],
    [
     "cmp",
     -7
    ],
    [
     "push",
     -6
    ],
    [
     "je",
     -5
    ],
    [
     "add",
     -3
    ],
    [
     "call",
     -3
    ],
    [
     "pop",
     -3
    ],
    [
     "jb",
     -2
    ],
    [
     "test",
     -2
    ],
    [
     "and",
     -1
    ],
    [
     "imul",
     -1
    ],
    [
     "ja",
     -1
    ],
    [
     "jae",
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
     "shl",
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
  },
  "0x150080c0": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -36
    ],
    [
     "call",
     -20
    ],
    [
     "mov",
     -19
    ],
    [
     "je",
     -14
    ],
    [
     "test",
     -13
    ],
    [
     "pop",
     -7
    ],
    [
     "ret",
     -3
    ],
    [
     "cmp",
     -1
    ],
    [
     "inc",
     -1
    ],
    [
     "xor",
     -1
    ]
   ]
  },
  "0x15008220": {
   "gsites": [],
   "mnem": [
    [
     "jmp",
     -1
    ],
    [
     "mov",
     -1
    ]
   ]
  },
  "0x15008430": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -57
    ],
    [
     "push",
     -22
    ],
    [
     "je",
     -11
    ],
    [
     "call",
     -10
    ],
    [
     "and",
     -7
    ],
    [
     "cmp",
     -5
    ],
    [
     "pop",
     -4
    ],
    [
     "jmp",
     -3
    ],
    [
     "or",
     -3
    ],
    [
     "add",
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
  "0x150085c0": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -15
    ],
    [
     "push",
     -15
    ],
    [
     "call",
     -6
    ],
    [
     "pop",
     -4
    ],
    [
     "lea",
     -2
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
    ],
    [
     "ret",
     -1
    ],
    [
     "sub",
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
  "0x15008650": {
   "gsites": [],
   "mnem": [
    [
     "call",
     -5
    ],
    [
     "push",
     -5
    ],
    [
     "mov",
     -4
    ],
    [
     "je",
     -2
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
     "xor",
     -2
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
     "jne",
     -1
    ],
    [
     "pop",
     -1
    ],
    [
     "setne",
     -1
    ]
   ]
  },
  "0x15008850": {
   "gsites": [],
   "mnem": [
    [
     "call",
     -4
    ],
    [
     "push",
     -4
    ],
    [
     "mov",
     -2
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
  "0x15008d60": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -35
    ],
    [
     "mov",
     -23
    ],
    [
     "call",
     -11
    ],
    [
     "lea",
     -10
    ],
    [
     "pop",
     -8
    ],
    [
     "test",
     -7
    ],
    [
     "add",
     -5
    ],
    [
     "je",
     -4
    ],
    [
     "jns",
     -3
    ],
    [
     "xor",
     -3
    ],
    [
     "cmove",
     -2
    ],
    [
     "cmp",
     -2
    ],
    [
     "ret",
     -2
    ],
    [
     "sub",
     -1
    ]
   ]
  },
  "0x150091e0": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -17
    ],
    [
     "mov",
     -10
    ],
    [
     "call",
     -6
    ],
    [
     "movdqu",
     -4
    ],
    [
     "pop",
     -4
    ],
    [
     "lea",
     -2
    ],
    [
     "movdqa",
     -2
    ],
    [
     "movq",
     -2
    ],
    [
     "xor",
     -2
    ],
    [
     "add",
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
  "0x15009560": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -32
    ],
    [
     "mov",
     -15
    ],
    [
     "call",
     -13
    ],
    [
     "add",
     -7
    ],
    [
     "lea",
     -4
    ],
    [
     "pop",
     -4
    ],
    [
     "test",
     -4
    ],
    [
     "je",
     -3
    ],
    [
     "xor",
     -2
    ],
    [
     "jmp",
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
     "sub",
     -1
    ]
   ]
  },
  "0x1500e900": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -9
    ],
    [
     "mov",
     -7
    ],
    [
     "call",
     -3
    ],
    [
     "je",
     -3
    ],
    [
     "pop",
     -3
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
     "test",
     -2
    ],
    [
     "dec",
     -1
    ],
    [
     "jl",
     -1
    ],
    [
     "jne",
     -1
    ],
    [
     "movq",
     -1
    ],
    [
     "ret",
     -1
    ],
    [
     "xor",
     -1
    ],
    [
     "xorps",
     -1
    ]
   ]
  },
  "0x1500ea60": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -28
    ],
    [
     "lea",
     -6
    ],
    [
     "call",
     -5
    ],
    [
     "mov",
     -2
    ],
    [
     "pop",
     -2
    ],
    [
     "cmp",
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
  "0x150115c0": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -14
    ],
    [
     "push",
     -8
    ],
    [
     "pop",
     -4
    ],
    [
     "test",
     -4
    ],
    [
     "call",
     -3
    ],
    [
     "je",
     -3
    ],
    [
     "cmp",
     -2
    ],
    [
     "jle",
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
     "inc",
     -1
    ],
    [
     "jg",
     -1
    ],
    [
     "jmp",
     -1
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
     "neg",
     -1
    ],
    [
     "ret",
     -1
    ],
    [
     "sbb",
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
  },
  "0x15011640": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -24
    ],
    [
     "mov",
     -17
    ],
    [
     "call",
     -10
    ],
    [
     "lea",
     -9
    ],
    [
     "cmp",
     -5
    ],
    [
     "je",
     -4
    ],
    [
     "pop",
     -4
    ],
    [
     "jmp",
     -3
    ],
    [
     "xor",
     -3
    ],
    [
     "add",
     -2
    ],
    [
     "jne",
     -2
    ],
    [
     "ret",
     -1
    ],
    [
     "sub",
     -1
    ],
    [
     "test",
     -1
    ]
   ]
  },
  "0x150118e0": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -17
    ],
    [
     "pop",
     -8
    ],
    [
     "push",
     -7
    ],
    [
     "test",
     -4
    ],
    [
     "call",
     -2
    ],
    [
     "je",
     -2
    ],
    [
     "lea",
     -2
    ],
    [
     "ret",
     -2
    ],
    [
     "xor",
     -2
    ],
    [
     "cmovg",
     -1
    ],
    [
     "cmovle",
     -1
    ],
    [
     "cmp",
     -1
    ],
    [
     "jne",
     -1
    ]
   ]
  },
  "0x15016360": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -7
    ],
    [
     "call",
     -2
    ],
    [
     "mov",
     -2
    ],
    [
     "pop",
     -2
    ],
    [
     "je",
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
  "0x15016390": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -18
    ],
    [
     "push",
     -13
    ],
    [
     "pop",
     -6
    ],
    [
     "call",
     -5
    ],
    [
     "lea",
     -5
    ],
    [
     "test",
     -5
    ],
    [
     "jne",
     -4
    ],
    [
     "xor",
     -4
    ],
    [
     "cmp",
     -3
    ],
    [
     "je",
     -3
    ],
    [
     "sub",
     -3
    ],
    [
     "add",
     -2
    ],
    [
     "ret",
     -2
    ],
    [
     "dec",
     -1
    ],
    [
     "inc",
     -1
    ],
    [
     "jbe",
     -1
    ]
   ]
  },
  "0x15016460": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -10
    ],
    [
     "lea",
     -9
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
     "test",
     -4
    ],
    [
     "jne",
     -3
    ],
    [
     "ret",
     -3
    ],
    [
     "call",
     -2
    ],
    [
     "je",
     -2
    ],
    [
     "sub",
     -2
    ],
    [
     "cmp",
     -1
    ],
    [
     "xor",
     -1
    ]
   ]
  },
  "0x1501b800": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -8
    ],
    [
     "push",
     -7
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
     "inc",
     -2
    ],
    [
     "jge",
     -2
    ],
    [
     "call",
     -1
    ],
    [
     "imul",
     -1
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
     "ret",
     -1
    ],
    [
     "sub",
     -1
    ],
    [
     "test",
     -1
    ]
   ]
  },
  "0x1501b930": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -9
    ],
    [
     "mov",
     -6
    ],
    [
     "xor",
     -2
    ],
    [
     "lea",
     -1
    ],
    [
     "sub",
     -1
    ]
   ]
  },
  "0x1501b990": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -6
    ],
    [
     "call",
     -4
    ],
    [
     "mov",
     -3
    ],
    [
     "je",
     -2
    ],
    [
     "pop",
     -2
    ],
    [
     "test",
     -2
    ],
    [
     "ret",
     -1
    ],
    [
     "xor",
     -1
    ]
   ]
  },
  "0x1501ba20": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -27
    ],
    [
     "push",
     -26
    ],
    [
     "call",
     -11
    ],
    [
     "lea",
     -9
    ],
    [
     "pop",
     -4
    ],
    [
     "test",
     -4
    ],
    [
     "je",
     -3
    ],
    [
     "jne",
     -3
    ],
    [
     "cmp",
     -2
    ],
    [
     "sub",
     -2
    ],
    [
     "xor",
     -2
    ],
    [
     "add",
     -1
    ],
    [
     "cmovg",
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
     "or",
     -1
    ],
    [
     "ret",
     -1
    ]
   ]
  },
  "0x1501bcc0": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -15
    ],
    [
     "cmp",
     -5
    ],
    [
     "je",
     -4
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
     "test",
     -4
    ],
    [
     "xor",
     -4
    ],
    [
     "inc",
     -3
    ],
    [
     "sub",
     -3
    ],
    [
     "jne",
     -2
    ],
    [
     "lea",
     -2
    ],
    [
     "cmova",
     -1
    ],
    [
     "dec",
     -1
    ],
    [
     "jae",
     -1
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
     "nop",
     -1
    ],
    [
     "ret",
     -1
    ]
   ]
  },
  "0x1501bd40": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -32
    ],
    [
     "mov",
     -15
    ],
    [
     "call",
     -12
    ],
    [
     "lea",
     -6
    ],
    [
     "movzx",
     -6
    ],
    [
     "test",
     -5
    ],
    [
     "je",
     -4
    ],
    [
     "pop",
     -4
    ],
    [
     "cmp",
     -3
    ],
    [
     "jne",
     -3
    ],
    [
     "add",
     -2
    ],
    [
     "jmp",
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
     "ret",
     -1
    ],
    [
     "sub",
     -1
    ]
   ]
  },
  "0x1501be80": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -5
    ],
    [
     "mov",
     -3
    ],
    [
     "call",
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
     "pop",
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
  "0x1501c270": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -7
    ],
    [
     "call",
     -6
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
     "jne",
     -1
    ],
    [
     "mov",
     -1
    ],
    [
     "test",
     -1
    ]
   ]
  },
  "0x1501c2c0": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -5
    ],
    [
     "cmp",
     -4
    ],
    [
     "je",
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
     "test",
     -3
    ],
    [
     "inc",
     -2
    ],
    [
     "jne",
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
     "dec",
     -1
    ],
    [
     "jae",
     -1
    ],
    [
     "ret",
     -1
    ]
   ]
  },
  "0x1501c340": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -21
    ],
    [
     "pop",
     -11
    ],
    [
     "call",
     -7
    ],
    [
     "mov",
     -7
    ],
    [
     "cmp",
     -6
    ],
    [
     "jne",
     -4
    ],
    [
     "ret",
     -3
    ],
    [
     "add",
     -2
    ],
    [
     "dec",
     -2
    ],
    [
     "jb",
     -2
    ],
    [
     "lea",
     -2
    ],
    [
     "test",
     -2
    ],
    [
     "jae",
     -1
    ],
    [
     "je",
     -1
    ],
    [
     "xor",
     -1
    ]
   ]
  },
  "0x1501d320": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -17
    ],
    [
     "mov",
     -15
    ],
    [
     "call",
     -9
    ],
    [
     "pop",
     -5
    ],
    [
     "test",
     -5
    ],
    [
     "jne",
     -4
    ],
    [
     "neg",
     -4
    ],
    [
     "ret",
     -3
    ],
    [
     "sbb",
     -3
    ],
    [
     "cmp",
     -2
    ],
    [
     "je",
     -2
    ],
    [
     "jmp",
     -2
    ],
    [
     "xor",
     -2
    ],
    [
     "and",
     -1
    ],
    [
     "cmovne",
     -1
    ],
    [
     "lea",
     -1
    ],
    [
     "shr",
     -1
    ]
   ]
  },
  "0x150237b0": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -18
    ],
    [
     "push",
     -10
    ],
    [
     "call",
     -5
    ],
    [
     "je",
     -5
    ],
    [
     "pop",
     -5
    ],
    [
     "cmp",
     -4
    ],
    [
     "jmp",
     -3
    ],
    [
     "ret",
     -3
    ],
    [
     "test",
     -3
    ],
    [
     "add",
     -2
    ],
    [
     "dec",
     -2
    ],
    [
     "jns",
     -2
    ],
    [
     "neg",
     -2
    ],
    [
     "jae",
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
     "or",
     -1
    ],
    [
     "sub",
     -1
    ]
   ]
  },
  "0x150243f0": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -26
    ],
    [
     "pop",
     -12
    ],
    [
     "push",
     -8
    ],
    [
     "je",
     -5
    ],
    [
     "cmp",
     -4
    ],
    [
     "test",
     -4
    ],
    [
     "add",
     -3
    ],
    [
     "ret",
     -3
    ],
    [
     "sub",
     -3
    ],
    [
     "call",
     -2
    ],
    [
     "xor",
     -2
    ],
    [
     "jle",
     -1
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
     "neg",
     -1
    ],
    [
     "sbb",
     -1
    ]
   ]
  },
  "0x15024e00": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -15
    ],
    [
     "mov",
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
     "je",
     -2
    ],
    [
     "cmp",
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
  "0x15025860": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -11
    ],
    [
     "pop",
     -10
    ],
    [
     "push",
     -8
    ],
    [
     "ret",
     -3
    ],
    [
     "test",
     -3
    ],
    [
     "and",
     -2
    ],
    [
     "call",
     -2
    ],
    [
     "cmp",
     -2
    ],
    [
     "jne",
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
     "je",
     -1
    ],
    [
     "jg",
     -1
    ],
    [
     "jle",
     -1
    ]
   ]
  },
  "0x15028400": {
   "gsites": [],
   "mnem": [
    [
     "call",
     -1
    ],
    [
     "push",
     -1
    ],
    [
     "ret",
     -1
    ]
   ]
  },
  "0x150290a0": {
   "gsites": [],
   "mnem": [
    [
     "call",
     -1
    ],
    [
     "push",
     -1
    ],
    [
     "ret",
     -1
    ]
   ]
  },
  "0x15029ef0": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -13
    ],
    [
     "mov",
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
     "je",
     -3
    ],
    [
     "test",
     -3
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
     "jb",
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
     "xor",
     -1
    ]
   ]
  },
  "0x1502cdb0": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -1
    ],
    [
     "ret",
     -1
    ]
   ]
  },
  "0x1503a610": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -3
    ],
    [
     "test",
     -3
    ],
    [
     "jne",
     -2
    ],
    [
     "pop",
     -2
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
     "xor",
     -2
    ],
    [
     "call",
     -1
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
     "inc",
     -1
    ],
    [
     "je",
     -1
    ],
    [
     "lea",
     -1
    ]
   ]
  },
  "0x1503a640": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -36
    ],
    [
     "pop",
     -34
    ],
    [
     "push",
     -19
    ],
    [
     "test",
     -14
    ],
    [
     "add",
     -12
    ],
    [
     "sub",
     -12
    ],
    [
     "je",
     -11
    ],
    [
     "ret",
     -10
    ],
    [
     "lea",
     -9
    ],
    [
     "jne",
     -7
    ],
    [
     "neg",
     -6
    ],
    [
     "sbb",
     -6
    ],
    [
     "call",
     -5
    ],
    [
     "inc",
     -4
    ],
    [
     "jns",
     -3
    ],
    [
     "or",
     -3
    ],
    [
     "xor",
     -3
    ],
    [
     "and",
     -2
    ],
    [
     "shr",
     -1
    ]
   ]
  },
  "0x1503a680": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -30
    ],
    [
     "pop",
     -28
    ],
    [
     "test",
     -13
    ],
    [
     "push",
     -12
    ],
    [
     "add",
     -11
    ],
    [
     "je",
     -11
    ],
    [
     "sub",
     -11
    ],
    [
     "lea",
     -9
    ],
    [
     "ret",
     -8
    ],
    [
     "jne",
     -6
    ],
    [
     "inc",
     -4
    ],
    [
     "neg",
     -4
    ],
    [
     "sbb",
     -4
    ],
    [
     "call",
     -3
    ],
    [
     "jns",
     -3
    ],
    [
     "or",
     -3
    ],
    [
     "xor",
     -3
    ],
    [
     "and",
     -2
    ],
    [
     "shr",
     -1
    ]
   ]
  },
  "0x1503a810": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -13
    ],
    [
     "pop",
     -6
    ],
    [
     "call",
     -4
    ],
    [
     "mov",
     -4
    ],
    [
     "ret",
     -2
    ],
    [
     "add",
     -1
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
  "0x1503eab0": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -19
    ],
    [
     "pop",
     -11
    ],
    [
     "je",
     -7
    ],
    [
     "push",
     -5
    ],
    [
     "test",
     -5
    ],
    [
     "call",
     -4
    ],
    [
     "lea",
     -4
    ],
    [
     "ret",
     -4
    ],
    [
     "cmp",
     -3
    ],
    [
     "or",
     -3
    ],
    [
     "xor",
     -3
    ],
    [
     "add",
     -2
    ],
    [
     "dec",
     -2
    ],
    [
     "jmp",
     -2
    ],
    [
     "jne",
     -2
    ],
    [
     "and",
     -1
    ],
    [
     "jae",
     -1
    ],
    [
     "jbe",
     -1
    ],
    [
     "sub",
     -1
    ]
   ]
  }
 },
 "NEWHOST_COUNT": 0,
 "NEWT10_R315": {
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
 "ORDER10": [
  "0x15002160",
  "0x15002470",
  "0x150028b0",
  "0x150037a0",
  "0x15003950",
  "0x15003970",
  "0x15007fa0",
  "0x150080c0",
  "0x15008220",
  "0x15008430",
  "0x150085c0",
  "0x15008650",
  "0x15008850",
  "0x15008d60",
  "0x150091e0",
  "0x15009560",
  "0x1500e900",
  "0x1500ea60",
  "0x150115c0",
  "0x15011640",
  "0x150118e0",
  "0x15016360",
  "0x15016390",
  "0x15016460",
  "0x1501b800",
  "0x1501b930",
  "0x1501b990",
  "0x1501ba20",
  "0x1501bcc0",
  "0x1501bd40",
  "0x1501be80",
  "0x1501c270",
  "0x1501c2c0",
  "0x1501c340",
  "0x1501d320",
  "0x150237b0",
  "0x150243f0",
  "0x15024e00",
  "0x15025860",
  "0x15028400",
  "0x150290a0",
  "0x15029ef0",
  "0x1502cdb0",
  "0x1503a610",
  "0x1503a640",
  "0x1503a680",
  "0x1503a810",
  "0x1503eab0"
 ],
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
  "0x15002160": [],
  "0x15002470": [],
  "0x150028b0": [],
  "0x150037a0": [],
  "0x15003950": [],
  "0x15003970": [],
  "0x15007fa0": [],
  "0x150080c0": [],
  "0x15008220": [],
  "0x15008430": [],
  "0x150085c0": [],
  "0x15008650": [],
  "0x15008850": [],
  "0x15008d60": [],
  "0x150091e0": [],
  "0x15009560": [],
  "0x1500e900": [],
  "0x1500ea60": [],
  "0x150115c0": [],
  "0x15011640": [],
  "0x150118e0": [],
  "0x15016360": [],
  "0x15016390": [],
  "0x15016460": [],
  "0x1501b800": [],
  "0x1501b930": [],
  "0x1501b990": [],
  "0x1501ba20": [],
  "0x1501bcc0": [],
  "0x1501bd40": [],
  "0x1501be80": [],
  "0x1501c270": [],
  "0x1501c2c0": [],
  "0x1501c340": [],
  "0x1501d320": [
   462
  ],
  "0x150237b0": [
   271
  ],
  "0x150243f0": [],
  "0x15024e00": [],
  "0x15025860": [],
  "0x15028400": [
   161
  ],
  "0x150290a0": [
   169
  ],
  "0x15029ef0": [
   546
  ],
  "0x1502cdb0": [
   518
  ],
  "0x1503a610": [
   570,
   572
  ],
  "0x1503a640": [
   508
  ],
  "0x1503a680": [
   509
  ],
  "0x1503a810": [
   507
  ],
  "0x1503eab0": []
 },
 "ORD_JOIN": {
  "0x1501d320": {
   "e0033_name": "",
   "e0033_ord": 462,
   "e0033_va": 352441120,
   "live": [
    462
   ]
  },
  "0x150237b0": {
   "e0033_name": "",
   "e0033_ord": 271,
   "e0033_va": 352466864,
   "live": [
    271
   ]
  },
  "0x15028400": {
   "e0033_name": "?Enter@SCritSect@@QAEXXZ",
   "e0033_ord": 161,
   "e0033_va": 352486400,
   "live": [
    161
   ]
  },
  "0x150290a0": {
   "e0033_name": "?Leave@SCritSect@@QAEXXZ",
   "e0033_ord": 169,
   "e0033_va": 352489632,
   "live": [
    169
   ]
  },
  "0x15029ef0": {
   "e0033_name": "",
   "e0033_ord": 546,
   "e0033_va": 352493296,
   "live": [
    546
   ]
  },
  "0x1502cdb0": {
   "e0033_name": "",
   "e0033_ord": 518,
   "e0033_va": 352505264,
   "live": [
    518
   ]
  },
  "0x1503a610": {
   "e0033_name": "",
   "e0033_ord": 570,
   "e0033_va": 352560656,
   "live": [
    570,
    572
   ]
  },
  "0x1503a640": {
   "e0033_name": "",
   "e0033_ord": 508,
   "e0033_va": 352560704,
   "live": [
    508
   ]
  },
  "0x1503a680": {
   "e0033_name": "",
   "e0033_ord": 509,
   "e0033_va": 352560768,
   "live": [
    509
   ]
  },
  "0x1503a810": {
   "e0033_name": "",
   "e0033_ord": 507,
   "e0033_va": 352561168,
   "live": [
    507
   ]
  }
 },
 "RECIPIENTS": {
  "0x15002160": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15002160",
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
    "site": "0x15015fc6",
    "site_off": 134,
    "stream": True
   }
  ],
  "0x15002470": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15002470",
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
    "site": "0x15015fd9",
    "site_off": 153,
    "stream": True
   }
  ],
  "0x150028b0": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x150028b0",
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
    "site": "0x15015feb",
    "site_off": 171,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x150028b0",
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
    "site": "0x15016016",
    "site_off": 214,
    "stream": True
   }
  ],
  "0x150037a0": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x150037a0",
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
    "site": "0x150160d8",
    "site_off": 168,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x150037a0",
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
    "site": "0x15016103",
    "site_off": 211,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x150037a0",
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
    "site": "0x15025f93",
    "site_off": 163,
    "stream": True
   }
  ],
  "0x15003950": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15003950",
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
    "site": "0x150160b3",
    "site_off": 131,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15003950",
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
    "site": "0x15025fb0",
    "site_off": 192,
    "stream": True
   }
  ],
  "0x15003970": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15003970",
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
    "site": "0x150160c6",
    "site_off": 150,
    "stream": True
   }
  ],
  "0x15007fa0": [
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x15007fa0",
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
    "site": "0x1501cbab",
    "site_off": 1051,
    "stream": True
   }
  ],
  "0x150080c0": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x150080c0",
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
    "site": "0x15008f16",
    "site_off": 70,
    "stream": True
   }
  ],
  "0x15008220": [
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x15008220",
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
    "site": "0x1501cae2",
    "site_off": 850,
    "stream": True
   }
  ],
  "0x15008430": [
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x15008430",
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
    "site": "0x1501cce3",
    "site_off": 1363,
    "stream": True
   }
  ],
  "0x150085c0": [
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x150085c0",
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
    "site": "0x1501cd9e",
    "site_off": 1550,
    "stream": True
   }
  ],
  "0x15008650": [
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x15008650",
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
    "site": "0x1501cd1c",
    "site_off": 1420,
    "stream": True
   }
  ],
  "0x15008850": [
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x15008850",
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
    "site": "0x1501cdd7",
    "site_off": 1607,
    "stream": True
   }
  ],
  "0x15008d60": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15008d60",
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
    "site": "0x1500906b",
    "site_off": 411,
    "stream": True
   }
  ],
  "0x150091e0": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x150091e0",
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
    "site": "0x15008efe",
    "site_off": 46,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x150091e0",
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
    "site": "0x150090c1",
    "site_off": 497,
    "stream": True
   }
  ],
  "0x15009560": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15009560",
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
    "site": "0x15009140",
    "site_off": 624,
    "stream": True
   }
  ],
  "0x1500e900": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1500e900",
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
    "site": "0x1500eb25",
    "site_off": 5,
    "stream": True
   }
  ],
  "0x1500ea60": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1500ea60",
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
    "site": "0x1500eb80",
    "site_off": 96,
    "stream": True
   }
  ],
  "0x150115c0": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x150115c0",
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
    "site": "0x15011ade",
    "site_off": 190,
    "stream": True
   }
  ],
  "0x15011640": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15011640",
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
    "site": "0x15011bca",
    "site_off": 426,
    "stream": True
   }
  ],
  "0x150118e0": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x150118e0",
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
    "site": "0x15011b7f",
    "site_off": 351,
    "stream": True
   }
  ],
  "0x15016360": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15016360",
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
    "site": "0x15023e3b",
    "site_off": 411,
    "stream": True
   }
  ],
  "0x15016390": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15016390",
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
    "site": "0x15023e1d",
    "site_off": 381,
    "stream": True
   }
  ],
  "0x15016460": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15016460",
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
    "site": "0x15023d68",
    "site_off": 200,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15016460",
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
    "site": "0x15023f3c",
    "site_off": 668,
    "stream": True
   }
  ],
  "0x1501b800": [
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501b800",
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
    "site": "0x1501cc56",
    "site_off": 1222,
    "stream": True
   },
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501b800",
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
    "site": "0x1501cd17",
    "site_off": 1415,
    "stream": True
   },
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501b800",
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
    "site": "0x1501cdd2",
    "site_off": 1602,
    "stream": True
   }
  ],
  "0x1501b930": [
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501b930",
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
    "site": "0x1501d06e",
    "site_off": 2270,
    "stream": True
   }
  ],
  "0x1501b990": [
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501b990",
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
    "site": "0x1501cea2",
    "site_off": 1810,
    "stream": True
   }
  ],
  "0x1501ba20": [
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501ba20",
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
    "site": "0x1501ccb2",
    "site_off": 1314,
    "stream": True
   }
  ],
  "0x1501bcc0": [
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501bcc0",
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
    "site": "0x1501ce60",
    "site_off": 1744,
    "stream": True
   }
  ],
  "0x1501bd40": [
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501bd40",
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
    "site": "0x1501cbc8",
    "site_off": 1080,
    "stream": True
   },
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501bd40",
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
    "site": "0x1501cd54",
    "site_off": 1476,
    "stream": True
   },
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501bd40",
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
    "site": "0x1501ce4a",
    "site_off": 1722,
    "stream": True
   }
  ],
  "0x1501be80": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1501be80",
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
    "site": "0x1501c8cd",
    "site_off": 317,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1501be80",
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
    "site": "0x1501c9af",
    "site_off": 543,
    "stream": True
   },
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501be80",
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
    "site": "0x1501c9e9",
    "site_off": 601,
    "stream": True
   },
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501be80",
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
    "site": "0x1501ca27",
    "site_off": 663,
    "stream": True
   },
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501be80",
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
    "site": "0x1501ca64",
    "site_off": 724,
    "stream": True
   },
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501be80",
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
    "site": "0x1501cab5",
    "site_off": 805,
    "stream": True
   },
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501be80",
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
    "site": "0x1501cebf",
    "site_off": 1839,
    "stream": True
   },
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501be80",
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
    "site": "0x1501cf03",
    "site_off": 1907,
    "stream": True
   },
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501be80",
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
    "site": "0x1501cf3b",
    "site_off": 1963,
    "stream": True
   },
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501be80",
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
    "site": "0x1501cf7c",
    "site_off": 2028,
    "stream": True
   }
  ],
  "0x1501c270": [
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501c270",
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
    "site": "0x1501caec",
    "site_off": 860,
    "stream": True
   },
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501c270",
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
    "site": "0x1501cfae",
    "site_off": 2078,
    "stream": True
   }
  ],
  "0x1501c2c0": [
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1501c2c0",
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
    "site": "0x1501ce70",
    "site_off": 1760,
    "stream": True
   }
  ],
  "0x1501c340": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1501c340",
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
    "site": "0x1501c90a",
    "site_off": 378,
    "stream": True
   }
  ],
  "0x1501d320": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1501d320",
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
    "site": "0x1501c8b8",
    "site_off": 296,
    "stream": True
   }
  ],
  "0x150237b0": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x150237b0",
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
    "site": "0x15026046",
    "site_off": 342,
    "stream": True
   }
  ],
  "0x150243f0": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x150243f0",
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
    "site": "0x15025ffc",
    "site_off": 268,
    "stream": True
   }
  ],
  "0x15024e00": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15024e00",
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
    "site": "0x15023ea8",
    "site_off": 520,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15024e00",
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
    "site": "0x15023ee6",
    "site_off": 582,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15024e00",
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
    "site": "0x15023f0f",
    "site_off": 623,
    "stream": True
   }
  ],
  "0x15025860": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15025860",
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
    "site": "0x15023e97",
    "site_off": 503,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15025860",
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
    "site": "0x15023ed5",
    "site_off": 565,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15025860",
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
    "site": "0x15023efd",
    "site_off": 605,
    "stream": True
   }
  ],
  "0x15028400": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15028400",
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
    "site": "0x15025f23",
    "site_off": 51,
    "stream": True
   }
  ],
  "0x150290a0": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x150290a0",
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
    "site": "0x1502601d",
    "site_off": 301,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x150290a0",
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
    "site": "0x1502605f",
    "site_off": 367,
    "stream": True
   }
  ],
  "0x15029ef0": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x15029ef0",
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
    "site": "0x1501c7e3",
    "site_off": 83,
    "stream": True
   }
  ],
  "0x1502cdb0": [
   {
    "attempts": 2,
    "edge": True,
    "edge_target": "0x1502cdb0",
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
    "site": "0x1501d012",
    "site_off": 2178,
    "stream": True
   }
  ],
  "0x1503a610": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503a610",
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
    "site": "0x15008f63",
    "site_off": 147,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503a610",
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
    "site": "0x1501c886",
    "site_off": 246,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503a610",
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
    "site": "0x1501c897",
    "site_off": 263,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503a610",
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
    "site": "0x15023e58",
    "site_off": 440,
    "stream": True
   }
  ],
  "0x1503a640": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503a640",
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
    "site": "0x15023d8b",
    "site_off": 235,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503a640",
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
    "site": "0x15023da3",
    "site_off": 259,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503a640",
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
    "site": "0x15023e09",
    "site_off": 361,
    "stream": True
   }
  ],
  "0x1503a680": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503a680",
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
    "site": "0x15023e86",
    "site_off": 486,
    "stream": True
   },
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503a680",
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
    "site": "0x15023ec4",
    "site_off": 548,
    "stream": True
   }
  ],
  "0x1503a810": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503a810",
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
    "site": "0x15023e70",
    "site_off": 464,
    "stream": True
   }
  ],
  "0x1503eab0": [
   {
    "attempts": 1,
    "edge": True,
    "edge_target": "0x1503eab0",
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
    "site": "0x15026056",
    "site_off": 358,
    "stream": True
   }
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
 },
 "UNRESOLVED_TOTAL": 0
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

    A("[S1] 48 靶 extent live==PIN 首钉（登记面·不逐句＝域窗沿留）")
    for key in PIN["ORDER10"]:
        head = int(key, 16)
        p, _ = pin(head - image_base)
        P = PIN["BODIES"][key]["pin"]
        for f in ("start", "end", "size", "insns_n", "form", "sha256", "pre_cc", "post_cc", "head8"):
            check(p[f] == P[f], "%s %s" % (key, f))
    sizes = [(k, PIN["BODIES"][k]["pin"]["size"], PIN["BODIES"][k]["pin"]["form"]) for k in PIN["ORDER10"]]
    small = [k for k, s, f in sizes if s < 150]
    mid = [k for k, s, f in sizes if 150 <= s < 500]
    large = [k for k, s, f in sizes if s >= 500]
    check(len(small) == 25 and len(mid) == 17 and len(large) == 6, "size dist 25/17/6")
    toolong = [k for k, s, f in sizes if f == "too_long"]
    for k in toolong:
        A("  0x%s  %d insns form=too_long＝walk-cap 伪界候选如实登记（数据驱动跳转域·域窗沿留）" % (
            k[2:], PIN["BODIES"][k]["pin"]["insns_n"]))
    A("  48 靶 extent 首钉登记面 live==PIN 逐件 9 字段全绿＝分批 25 小体/17 中体/6 大体"
      "（甄别归容优先于逐句·不硬凑全录＝域窗沿留承）")

    A("[S2] 48 靶 census 三通道（逐件 live==PIN）")
    n_e8 = 0
    for key in PIN["ORDER10"]:
        head = int(key, 16)
        e8, e9, dw = census(head)
        P = PIN["CEN"][key]
        check(["0x%x" % (image_base + s) for s in e8] == P["e8"], "CEN %s E8" % key)
        check(["0x%x" % (image_base + s) for s in e9] == P["e9"], "CEN %s E9" % key)
        check(dw == P["dw"], "CEN %s dw" % key)
        n_e8 += len(e8)
    A("  48 靶 census 三通道 live==PIN 全绿＝E8 站合计 %d（caller 谱宽域承）" % n_e8)

    A("[S3] 48 靶出站 call 表（逐件 live==PIN·归属谱承）")
    nc = 0
    agg = {"t10t": [], "t9t": [], "t8t": [], "t7t": [], "t6t": [], "t5t": [], "t4t": [], "t3t": [],
           "t29t": [], "t19t": [], "t2h": [], "t2s": [], "newt": {}}
    T10 = set(PIN["ORDER10"])
    T9 = set(PIN["ORDER9"])
    T8 = set(PIN["ORDER8"])
    T7 = set(PIN["ORDER7"])
    T6 = set(PIN["ORDER6"])
    T5 = set(PIN["ORDER5"])
    T4 = set(PIN["ORDER4"])
    T3 = set(PIN["ORDER3"])
    T29 = set(PIN["ORDER29"])
    for key in PIN["ORDER10"]:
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
                elif op in T10:
                    tag = "targ10:" + op
                    agg["t10t"].append([key, o, op])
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
                    agg["newt"].setdefault(op, []).append("%s+%d" % (key, o))
            ent = {"off": o, "target": tgt}
            if tag is not None:
                ent["tag"] = tag
            cs.append(ent)
        check(cs == PIN["CALLS"][key], "CALLS %s" % key)
        nc += len(cs)
    ST = PIN["CALLSTAT"]
    for f in ("t10t", "t9t", "t8t", "t7t", "t6t", "t5t", "t4t", "t3t", "t29t", "t19t", "t2h", "t2s"):
        check(agg[f] == ST[f], "CALLSTAT %s" % f)
    check(agg["newt"] == ST["newt"], "CALLSTAT newt")
    A("  call 站合计 %d＝归属谱逐层承（targ10 内聚 %d·targ9 %d·targ8 %d·targ7 %d·targ6 %d·"
      "targ5 %d·targ4 %d·targ3 %d·targ29 %d·targ19 %d·host %d·six %d·newt %d 靶）" % (
          nc, len(ST["t10t"]), len(ST["t9t"]), len(ST["t8t"]), len(ST["t7t"]), len(ST["t6t"]),
          len(ST["t5t"]), len(ST["t4t"]), len(ST["t3t"]), len(ST["t29t"]), len(ST["t19t"]),
          len(ST["t2h"]), len(ST["t2s"]), len(ST["newt"])))

    A("[S4] 甄别归容＝79 站 caller 三通道逐站机读（membership/stream/edge）")
    n_ok = 0
    unresolved = 0
    newhosts = set()
    pinned = set(PIN["BODIES"].keys()) | set(PIN["ORDER9"]) | set(PIN["ORDER8"])
    for tgt in PIN["ORDER10"]:
        for h in PIN["RECIPIENTS"][tgt]:
            if h.get("unresolved"):
                unresolved += 1
                continue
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
            else:
                check(sm and sm[0][2] == "call" and sm[0][3] == tgt, "edge %s" % h["site"])
            if hp["start"] not in pinned:
                newhosts.add(hp["start"])
            n_ok += 1
    check(unresolved == PIN["UNRESOLVED_TOTAL"] == 0, "unresolved total")
    check(n_ok == 79, "station total 79")
    check(len(newhosts) == PIN["NEWHOST_COUNT"] == 0, "new-host zero＝归容闭合")
    A("  79/79 站归容全解（membership/stream/edge 全 True·零 unresolved）＝**归容零新宿主定谳**"
      "（79 站宿主全落已钉体＝R315 8 件宿主/48 靶自身互调/R313 既钉体＝甄别闭合）＝域词 UNPROVEN 承")

    A("[S5] ord 谱＝10/48 编号靶双表 join＋SCritSect 名 join 新增")
    base, nfuncs, nnames, ord2va = export_table()
    BE = PIN["EXPORT_INFO"]
    check(base == BE["base"], "export base")
    check(nfuncs == BE["nfuncs"], "export nfuncs")
    check(nnames == BE["nnames"], "export nnames")
    A("  导出表 Base=%d  NumFuncs=%d  Named=%d（live==PIN 机械重解析）" % (base, nfuncs, nnames))
    OJ = PIN["ORD_JOIN"]
    check(len(OJ) == 10, "ord join count 10")
    for key, v in OJ.items():
        rva = int(key, 16) - image_base
        ords = sorted(o for o, r in ord2va.items() if r == rva)
        check(ords == v["live"], "%s live ord" % key)
        check(v["e0033_va"] == int(key, 16), "%s e0033 VA" % key)
    check(OJ["0x15028400"]["e0033_name"] == "?Enter@SCritSect@@QAEXXZ", "161 name")
    check(OJ["0x150290a0"]["e0033_name"] == "?Leave@SCritSect@@QAEXXZ", "169 name")
    for key in PIN["ORDER10"]:
        if key in OJ:
            continue
        rva = int(key, 16) - image_base
        ords = sorted(o for o, r in ord2va.items() if r == rva)
        check(ords == sorted(PIN["ORDID"][key]) == [], "ORDID %s" % key)
    for key, v in sorted(OJ.items()):
        A("  %s＝Storm!#%d%s" % (key, v["e0033_ord"],
          ("＝%s" % v["e0033_name"]) if v["e0033_name"] else ""))
    A("  10/48 编号（#462/#271/#546/#518/#570/#508/#509/#507 无名＋#161/?Enter@SCritSect@@QAEXXZ＋"
      "#169/?Leave@SCritSect@@QAEXXZ 名表双档逐位合＝SCritSect Enter/Leave 名 join 新增）＝"
      "其余 38 靶零映射＝无名内部体")

    A("[S6] 门站谱＋mnem 直方（逐件 live==PIN·GATE_KEYS 四键）＋克隆族负证")
    ng = 0
    for key in PIN["ORDER10"]:
        head = int(key, 16)
        insns, _, _ = body_walk(head - image_base)
        mn, gs = mnem_of(insns)
        check(gs == PIN["MNEM"][key]["gsites"], "GSITES %s" % key)
        check(mn == PIN["MNEM"][key]["mnem"], "MNEM %s" % key)
        ng += len(gs)
        for s in gs:
            A("  0x%s +%d %s %s  gate=%s" % (key[2:], s[0], s[1], s[2], s[3]))
    shas = [PIN["BODIES"][k]["pin"]["sha256"] for k in PIN["ORDER10"]]
    check(len(set(shas)) == 48, "clone family")
    A("  门站合计 %d（GATE_KEYS 四键 SMem 核体引门域外）＋48 靶 sha 两两互异＝克隆族恰 0（负证）" % ng)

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
