# -*- coding: utf-8 -*-
# R310 探针（RENDER-STORMTARG6-EV·probe_render_stormtarg6_ev.py·姊妹窗 FUNCDOM6 占 R309/一百一十三＝让号改取 R310/一百一十四）：R308 节沿留移交①兑现＋余力②
# ＝六阶新靶 4 枚 own-body 逐句展开＝extent 首钉（35290 382B/200 cc_wall pre10·35410 111B/51
#   ret_cc pre3·ee0c 235B/55 cc_wall pre0·ef00 252B/91 ret_cc pre9＝非标序言形 518d4c24 起头）＋
#   内点入身体形 1 枚（ee0c ⊂ ec16＝R304 targ29 体）＋全 SEQ 401 条＋census 三通道（ef00 E8=8/
#   E9=2 宽谱）＋出站 call 表（targ3 3＝effd×2＋efec·targ29 7＝ee18/fdc4/ecd4/fae0×2/fb25×2·
#   ind IAT 3 {0x15041264＝MSVCR120!strchr/0x15041268＝isdigit/0x15041290＝memmove}＋七阶新靶
#   1 {0x1503ef79}）＋ord 零映射＝无名内部体＋NEWT6 双向 census 交叉核 misses=0＋克隆族恰 0＝
#   余力②＝b8b0 宿主 caller 谱＝Storm!#581（live 导出表＋e0033 既档 406 条 join 581→b8b0 双逐位
#   合）＝extent 51B/23＝R308 B8DC_HOST 既钉零漂移承＝caller 谱 E8 0/E9 0＝Storm 域内静态零直呼
#   ＋dw 数据槽 1 {0x15046568}＝间接通道谱形＋导出外部入口他机承＝差值门域词 UNPROVEN 承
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-stormtarg6-ev.txt")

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
 "B8B0": {
  "census": {
   "dw": [
    "0x15046568"
   ],
   "e8": [],
   "e9": []
  },
  "e0033_entries": 406,
  "e0033_ord": 352565424,
  "hosts": [],
  "ord_live": [
   581
  ],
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
  }
 },
 "BASE_STORM": {
  "sha256": "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
 },
 "BODIES": {
  "0x15035290": {
   "pin": {
    "end": "0x1503540e",
    "form": "cc_wall",
    "head16": "558bec83ec0c53568b318bc25733ff89",
    "head8": "558bec83ec0c5356",
    "insns_n": 200,
    "next_head8": "558bec516a2451ff",
    "post_cc": 2,
    "pre_cc": 10,
    "prev_tail3": "cccccc",
    "sha256": "7aa00f750d30838c320bfaa7ff9940a8d229f19f2a4ed9a1ff31822dcf446a38",
    "size": 382,
    "start": "0x15035290"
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
     "56",
     "push",
     "esi"
    ],
    [
     8,
     "8b31",
     "mov",
     "esi, dword ptr [ecx]"
    ],
    [
     10,
     "8bc2",
     "mov",
     "eax, edx"
    ],
    [
     12,
     "57",
     "push",
     "edi"
    ],
    [
     13,
     "33ff",
     "xor",
     "edi, edi"
    ],
    [
     15,
     "8945f8",
     "mov",
     "dword ptr [ebp - 8], eax"
    ],
    [
     18,
     "894df4",
     "mov",
     "dword ptr [ebp - 0xc], ecx"
    ],
    [
     21,
     "8938",
     "mov",
     "dword ptr [eax], edi"
    ],
    [
     23,
     "8a06",
     "mov",
     "al, byte ptr [esi]"
    ],
    [
     25,
     "46",
     "inc",
     "esi"
    ],
    [
     26,
     "0fbed8",
     "movsx",
     "ebx, al"
    ],
    [
     29,
     "53",
     "push",
     "ebx"
    ],
    [
     30,
     "8845ff",
     "mov",
     "byte ptr [ebp - 1], al"
    ],
    [
     33,
     "ff1568120415",
     "call",
     "dword ptr [0x15041268]"
    ],
    [
     39,
     "83c404",
     "add",
     "esp, 4"
    ],
    [
     42,
     "85c0",
     "test",
     "eax, eax"
    ],
    [
     44,
     "740b",
     "je",
     "0x150352c9"
    ],
    [
     46,
     "8d3cbf",
     "lea",
     "edi, [edi + edi*4]"
    ],
    [
     49,
     "8d7fe8",
     "lea",
     "edi, [edi - 0x18]"
    ],
    [
     52,
     "8d3c7b",
     "lea",
     "edi, [ebx + edi*2]"
    ],
    [
     55,
     "ebde",
     "jmp",
     "0x150352a7"
    ],
    [
     57,
     "807dff24",
     "cmp",
     "byte ptr [ebp - 1], 0x24"
    ],
    [
     61,
     "7517",
     "jne",
     "0x150352e6"
    ],
    [
     63,
     "85ff",
     "test",
     "edi, edi"
    ],
    [
     65,
     "740a",
     "je",
     "0x150352dd"
    ],
    [
     67,
     "8b4d08",
     "mov",
     "ecx, dword ptr [ebp + 8]"
    ],
    [
     70,
     "8d47ff",
     "lea",
     "eax, [edi - 1]"
    ],
    [
     73,
     "8901",
     "mov",
     "dword ptr [ecx], eax"
    ],
    [
     75,
     "ebca",
     "jmp",
     "0x150352a7"
    ],
    [
     77,
     "8b4d08",
     "mov",
     "ecx, dword ptr [ebp + 8]"
    ],
    [
     80,
     "33c0",
     "xor",
     "eax, eax"
    ],
    [
     82,
     "8901",
     "mov",
     "dword ptr [ecx], eax"
    ],
    [
     84,
     "ebc1",
     "jmp",
     "0x150352a7"
    ],
    [
     86,
     "33ff",
     "xor",
     "edi, edi"
    ],
    [
     88,
     "83fb78",
     "cmp",
     "ebx, 0x78"
    ],
    [
     91,
     "77ba",
     "ja",
     "0x150352a7"
    ],
    [
     93,
     "0fb68394530315",
     "movzx",
     "eax, byte ptr [ebx + 0x15035394]"
    ],
    [
     100,
     "ff248578530315",
     "jmp",
     "dword ptr [eax*4 + 0x15035378]"
    ],
    [
     107,
     "803e6c",
     "cmp",
     "byte ptr [esi], 0x6c"
    ],
    [
     110,
     "75a7",
     "jne",
     "0x150352a7"
    ],
    [
     112,
     "8b45f8",
     "mov",
     "eax, dword ptr [ebp - 8]"
    ],
    [
     115,
     "46",
     "inc",
     "esi"
    ],
    [
     116,
     "c70002000000",
     "mov",
     "dword ptr [eax], 2"
    ],
    [
     122,
     "eb9b",
     "jmp",
     "0x150352a7"
    ],
    [
     124,
     "803e36",
     "cmp",
     "byte ptr [esi], 0x36"
    ],
    [
     127,
     "7596",
     "jne",
     "0x150352a7"
    ],
    [
     129,
     "807e0134",
     "cmp",
     "byte ptr [esi + 1], 0x34"
    ],
    [
     133,
     "7590",
     "jne",
     "0x150352a7"
    ],
    [
     135,
     "8b45f8",
     "mov",
     "eax, dword ptr [ebp - 8]"
    ],
    [
     138,
     "83c602",
     "add",
     "esi, 2"
    ],
    [
     141,
     "c70002000000",
     "mov",
     "dword ptr [eax], 2"
    ],
    [
     147,
     "eb82",
     "jmp",
     "0x150352a7"
    ],
    [
     149,
     "8b45f8",
     "mov",
     "eax, dword ptr [ebp - 8]"
    ],
    [
     152,
     "c70001000000",
     "mov",
     "dword ptr [eax], 1"
    ],
    [
     158,
     "8b4df4",
     "mov",
     "ecx, dword ptr [ebp - 0xc]"
    ],
    [
     161,
     "b801000000",
     "mov",
     "eax, 1"
    ],
    [
     166,
     "5f",
     "pop",
     "edi"
    ],
    [
     167,
     "8931",
     "mov",
     "dword ptr [ecx], esi"
    ],
    [
     169,
     "5e",
     "pop",
     "esi"
    ],
    [
     170,
     "5b",
     "pop",
     "ebx"
    ],
    [
     171,
     "8be5",
     "mov",
     "esp, ebp"
    ],
    [
     173,
     "5d",
     "pop",
     "ebp"
    ],
    [
     174,
     "c20400",
     "ret",
     "4"
    ],
    [
     177,
     "8b45f8",
     "mov",
     "eax, dword ptr [ebp - 8]"
    ],
    [
     180,
     "8b4df4",
     "mov",
     "ecx, dword ptr [ebp - 0xc]"
    ],
    [
     183,
     "5f",
     "pop",
     "edi"
    ],
    [
     184,
     "c70003000000",
     "mov",
     "dword ptr [eax], 3"
    ],
    [
     190,
     "b801000000",
     "mov",
     "eax, 1"
    ],
    [
     195,
     "8931",
     "mov",
     "dword ptr [ecx], esi"
    ],
    [
     197,
     "5e",
     "pop",
     "esi"
    ],
    [
     198,
     "5b",
     "pop",
     "ebx"
    ],
    [
     199,
     "8be5",
     "mov",
     "esp, ebp"
    ],
    [
     201,
     "5d",
     "pop",
     "ebp"
    ],
    [
     202,
     "c20400",
     "ret",
     "4"
    ],
    [
     205,
     "8b45f8",
     "mov",
     "eax, dword ptr [ebp - 8]"
    ],
    [
     208,
     "8b4df4",
     "mov",
     "ecx, dword ptr [ebp - 0xc]"
    ],
    [
     211,
     "5f",
     "pop",
     "edi"
    ],
    [
     212,
     "c70004000000",
     "mov",
     "dword ptr [eax], 4"
    ],
    [
     218,
     "33c0",
     "xor",
     "eax, eax"
    ],
    [
     220,
     "8931",
     "mov",
     "dword ptr [ecx], esi"
    ],
    [
     222,
     "5e",
     "pop",
     "esi"
    ],
    [
     223,
     "5b",
     "pop",
     "ebx"
    ],
    [
     224,
     "8be5",
     "mov",
     "esp, ebp"
    ],
    [
     226,
     "5d",
     "pop",
     "ebp"
    ],
    [
     227,
     "c20400",
     "ret",
     "4"
    ],
    [
     230,
     "8bff",
     "mov",
     "edi, edi"
    ],
    [
     232,
     "5d",
     "pop",
     "ebp"
    ],
    [
     233,
     "53",
     "push",
     "ebx"
    ],
    [
     234,
     "03152e530315",
     "add",
     "edx, dword ptr [0x1503532e]"
    ],
    [
     240,
     "41",
     "inc",
     "ecx"
    ],
    [
     241,
     "53",
     "push",
     "ebx"
    ],
    [
     242,
     "03150c530315",
     "add",
     "edx, dword ptr [0x1503530c]"
    ],
    [
     248,
     "25530315fb",
     "and",
     "eax, 0xfb150353"
    ],
    [
     253,
     "52",
     "push",
     "edx"
    ],
    [
     254,
     "0315a7520315",
     "add",
     "edx, dword ptr [0x150352a7]"
    ],
    [
     260,
     "0006",
     "add",
     "byte ptr [esi], al"
    ],
    [
     262,
     "06",
     "push",
     "es"
    ],
    [
     263,
     "06",
     "push",
     "es"
    ],
    [
     264,
     "06",
     "push",
     "es"
    ],
    [
     265,
     "06",
     "push",
     "es"
    ],
    [
     266,
     "06",
     "push",
     "es"
    ],
    [
     267,
     "06",
     "push",
     "es"
    ],
    [
     268,
     "06",
     "push",
     "es"
    ],
    [
     269,
     "06",
     "push",
     "es"
    ],
    [
     270,
     "06",
     "push",
     "es"
    ],
    [
     271,
     "06",
     "push",
     "es"
    ],
    [
     272,
     "06",
     "push",
     "es"
    ],
    [
     273,
     "06",
     "push",
     "es"
    ],
    [
     274,
     "06",
     "push",
     "es"
    ],
    [
     275,
     "06",
     "push",
     "es"
    ],
    [
     276,
     "06",
     "push",
     "es"
    ],
    [
     277,
     "06",
     "push",
     "es"
    ],
    [
     278,
     "06",
     "push",
     "es"
    ],
    [
     279,
     "06",
     "push",
     "es"
    ],
    [
     280,
     "06",
     "push",
     "es"
    ],
    [
     281,
     "06",
     "push",
     "es"
    ],
    [
     282,
     "06",
     "push",
     "es"
    ],
    [
     283,
     "06",
     "push",
     "es"
    ],
    [
     284,
     "06",
     "push",
     "es"
    ],
    [
     285,
     "06",
     "push",
     "es"
    ],
    [
     286,
     "06",
     "push",
     "es"
    ],
    [
     287,
     "06",
     "push",
     "es"
    ],
    [
     288,
     "06",
     "push",
     "es"
    ],
    [
     289,
     "06",
     "push",
     "es"
    ],
    [
     290,
     "06",
     "push",
     "es"
    ],
    [
     291,
     "06",
     "push",
     "es"
    ],
    [
     292,
     "06",
     "push",
     "es"
    ],
    [
     293,
     "06",
     "push",
     "es"
    ],
    [
     294,
     "06",
     "push",
     "es"
    ],
    [
     295,
     "06",
     "push",
     "es"
    ],
    [
     296,
     "06",
     "push",
     "es"
    ],
    [
     297,
     "0006",
     "add",
     "byte ptr [esi], al"
    ],
    [
     299,
     "06",
     "push",
     "es"
    ],
    [
     300,
     "06",
     "push",
     "es"
    ],
    [
     301,
     "06",
     "push",
     "es"
    ],
    [
     302,
     "06",
     "push",
     "es"
    ],
    [
     303,
     "06",
     "push",
     "es"
    ],
    [
     304,
     "06",
     "push",
     "es"
    ],
    [
     305,
     "06",
     "push",
     "es"
    ],
    [
     306,
     "06",
     "push",
     "es"
    ],
    [
     307,
     "06",
     "push",
     "es"
    ],
    [
     308,
     "06",
     "push",
     "es"
    ],
    [
     309,
     "06",
     "push",
     "es"
    ],
    [
     310,
     "06",
     "push",
     "es"
    ],
    [
     311,
     "06",
     "push",
     "es"
    ],
    [
     312,
     "06",
     "push",
     "es"
    ],
    [
     313,
     "06",
     "push",
     "es"
    ],
    [
     314,
     "06",
     "push",
     "es"
    ],
    [
     315,
     "06",
     "push",
     "es"
    ],
    [
     316,
     "06",
     "push",
     "es"
    ],
    [
     317,
     "06",
     "push",
     "es"
    ],
    [
     318,
     "06",
     "push",
     "es"
    ],
    [
     319,
     "06",
     "push",
     "es"
    ],
    [
     320,
     "06",
     "push",
     "es"
    ],
    [
     321,
     "06",
     "push",
     "es"
    ],
    [
     322,
     "06",
     "push",
     "es"
    ],
    [
     323,
     "06",
     "push",
     "es"
    ],
    [
     324,
     "06",
     "push",
     "es"
    ],
    [
     325,
     "06",
     "push",
     "es"
    ],
    [
     326,
     "06",
     "push",
     "es"
    ],
    [
     327,
     "0101",
     "add",
     "dword ptr [ecx], eax"
    ],
    [
     329,
     "0202",
     "add",
     "al, byte ptr [edx]"
    ],
    [
     331,
     "0206",
     "add",
     "al, byte ptr [esi]"
    ],
    [
     333,
     "0306",
     "add",
     "eax, dword ptr [esi]"
    ],
    [
     335,
     "06",
     "push",
     "es"
    ],
    [
     336,
     "06",
     "push",
     "es"
    ],
    [
     337,
     "06",
     "push",
     "es"
    ],
    [
     338,
     "06",
     "push",
     "es"
    ],
    [
     339,
     "06",
     "push",
     "es"
    ],
    [
     340,
     "0406",
     "add",
     "al, 6"
    ],
    [
     342,
     "06",
     "push",
     "es"
    ],
    [
     343,
     "0406",
     "add",
     "al, 6"
    ],
    [
     345,
     "0106",
     "add",
     "dword ptr [esi], eax"
    ],
    [
     347,
     "06",
     "push",
     "es"
    ],
    [
     348,
     "0106",
     "add",
     "dword ptr [esi], eax"
    ],
    [
     350,
     "06",
     "push",
     "es"
    ],
    [
     351,
     "06",
     "push",
     "es"
    ],
    [
     352,
     "06",
     "push",
     "es"
    ],
    [
     353,
     "06",
     "push",
     "es"
    ],
    [
     354,
     "06",
     "push",
     "es"
    ],
    [
     355,
     "06",
     "push",
     "es"
    ],
    [
     356,
     "06",
     "push",
     "es"
    ],
    [
     357,
     "06",
     "push",
     "es"
    ],
    [
     358,
     "06",
     "push",
     "es"
    ],
    [
     359,
     "0101",
     "add",
     "dword ptr [ecx], eax"
    ],
    [
     361,
     "0202",
     "add",
     "al, byte ptr [edx]"
    ],
    [
     363,
     "0206",
     "add",
     "al, byte ptr [esi]"
    ],
    [
     365,
     "0106",
     "add",
     "dword ptr [esi], eax"
    ],
    [
     367,
     "06",
     "push",
     "es"
    ],
    [
     368,
     "0506060604",
     "add",
     "eax, 0x4060606"
    ],
    [
     373,
     "06",
     "push",
     "es"
    ],
    [
     374,
     "06",
     "push",
     "es"
    ],
    [
     375,
     "0406",
     "add",
     "al, 6"
    ],
    [
     377,
     "0106",
     "add",
     "dword ptr [esi], eax"
    ],
    [
     379,
     "06",
     "push",
     "es"
    ],
    [
     380,
     "01cc",
     "add",
     "esp, ecx"
    ]
   ]
  },
  "0x15035410": {
   "pin": {
    "end": "0x1503547f",
    "form": "ret_cc",
    "head16": "558bec516a2451ff156412041583c408",
    "head8": "558bec516a2451ff",
    "insns_n": 51,
    "next_head8": "558becb824190000",
    "post_cc": 1,
    "pre_cc": 3,
    "prev_tail3": "cccccc",
    "sha256": "ba57d03d644e876c32c65cee5025a05794fce01dc1046563ac972617ec758b14",
    "size": 111,
    "start": "0x15035410"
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
     "51",
     "push",
     "ecx"
    ],
    [
     4,
     "6a24",
     "push",
     "0x24"
    ],
    [
     6,
     "51",
     "push",
     "ecx"
    ],
    [
     7,
     "ff1564120415",
     "call",
     "dword ptr [0x15041264]"
    ],
    [
     13,
     "83c408",
     "add",
     "esp, 8"
    ],
    [
     16,
     "8945fc",
     "mov",
     "dword ptr [ebp - 4], eax"
    ],
    [
     19,
     "85c0",
     "test",
     "eax, eax"
    ],
    [
     21,
     "7454",
     "je",
     "0x1503547b"
    ],
    [
     23,
     "0fbe48ff",
     "movsx",
     "ecx, byte ptr [eax - 1]"
    ],
    [
     27,
     "53",
     "push",
     "ebx"
    ],
    [
     28,
     "8b1d68120415",
     "mov",
     "ebx, dword ptr [0x15041268]"
    ],
    [
     34,
     "56",
     "push",
     "esi"
    ],
    [
     35,
     "8d70ff",
     "lea",
     "esi, [eax - 1]"
    ],
    [
     38,
     "57",
     "push",
     "edi"
    ],
    [
     39,
     "51",
     "push",
     "ecx"
    ],
    [
     40,
     "8bf8",
     "mov",
     "edi, eax"
    ],
    [
     42,
     "ffd3",
     "call",
     "ebx"
    ],
    [
     44,
     "83c404",
     "add",
     "esp, 4"
    ],
    [
     47,
     "85c0",
     "test",
     "eax, eax"
    ],
    [
     49,
     "7413",
     "je",
     "0x15035456"
    ],
    [
     51,
     "8bfe",
     "mov",
     "edi, esi"
    ],
    [
     53,
     "0fbe47ff",
     "movsx",
     "eax, byte ptr [edi - 1]"
    ],
    [
     57,
     "8d77ff",
     "lea",
     "esi, [edi - 1]"
    ],
    [
     60,
     "50",
     "push",
     "eax"
    ],
    [
     61,
     "ffd3",
     "call",
     "ebx"
    ],
    [
     63,
     "83c404",
     "add",
     "esp, 4"
    ],
    [
     66,
     "85c0",
     "test",
     "eax, eax"
    ],
    [
     68,
     "75ed",
     "jne",
     "0x15035443"
    ],
    [
     70,
     "8b55fc",
     "mov",
     "edx, dword ptr [ebp - 4]"
    ],
    [
     73,
     "8bca",
     "mov",
     "ecx, edx"
    ],
    [
     75,
     "8d7101",
     "lea",
     "esi, [ecx + 1]"
    ],
    [
     78,
     "8bff",
     "mov",
     "edi, edi"
    ],
    [
     80,
     "8a01",
     "mov",
     "al, byte ptr [ecx]"
    ],
    [
     82,
     "41",
     "inc",
     "ecx"
    ],
    [
     83,
     "84c0",
     "test",
     "al, al"
    ],
    [
     85,
     "75f9",
     "jne",
     "0x15035460"
    ],
    [
     87,
     "2bce",
     "sub",
     "ecx, esi"
    ],
    [
     89,
     "8d4201",
     "lea",
     "eax, [edx + 1]"
    ],
    [
     92,
     "51",
     "push",
     "ecx"
    ],
    [
     93,
     "50",
     "push",
     "eax"
    ],
    [
     94,
     "57",
     "push",
     "edi"
    ],
    [
     95,
     "ff1590120415",
     "call",
     "dword ptr [0x15041290]"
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
     "5b",
     "pop",
     "ebx"
    ],
    [
     107,
     "8be5",
     "mov",
     "esp, ebp"
    ],
    [
     109,
     "5d",
     "pop",
     "ebp"
    ],
    [
     110,
     "c3",
     "ret",
     ""
    ]
   ]
  },
  "0x1503ee0c": {
   "pin": {
    "end": "0x1503eef7",
    "form": "cc_wall",
    "head16": "558bec6a08e8020000005dc3558bec81",
    "head8": "558bec6a08e80200",
    "insns_n": 55,
    "next_head8": "518d4c24042bc81b",
    "post_cc": 9,
    "pre_cc": 0,
    "prev_tail3": "e55dc3",
    "sha256": "407c2299bfeed097e1a90e07d928629a9a5b90cb64813d500704e6e7f3a9f7d6",
    "size": 235,
    "start": "0x1503ee0c"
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
     "6a08",
     "push",
     "8"
    ],
    [
     5,
     "e802000000",
     "call",
     "0x1503ee18"
    ],
    [
     10,
     "5d",
     "pop",
     "ebp"
    ],
    [
     11,
     "c3",
     "ret",
     ""
    ],
    [
     12,
     "55",
     "push",
     "ebp"
    ],
    [
     13,
     "8bec",
     "mov",
     "ebp, esp"
    ],
    [
     15,
     "81ec1c030000",
     "sub",
     "esp, 0x31c"
    ],
    [
     21,
     "6a17",
     "push",
     "0x17"
    ],
    [
     23,
     "e89c0f0000",
     "call",
     "0x1503fdc4"
    ],
    [
     28,
     "85c0",
     "test",
     "eax, eax"
    ],
    [
     30,
     "7405",
     "je",
     "0x1503ee31"
    ],
    [
     32,
     "8b4d08",
     "mov",
     "ecx, dword ptr [ebp + 8]"
    ],
    [
     35,
     "cd29",
     "int",
     "0x29"
    ],
    [
     37,
     "a3888f0515",
     "mov",
     "dword ptr [0x15058f88], eax"
    ],
    [
     42,
     "890d848f0515",
     "mov",
     "dword ptr [0x15058f84], ecx"
    ],
    [
     48,
     "8915808f0515",
     "mov",
     "dword ptr [0x15058f80], edx"
    ],
    [
     54,
     "891d7c8f0515",
     "mov",
     "dword ptr [0x15058f7c], ebx"
    ],
    [
     60,
     "8935788f0515",
     "mov",
     "dword ptr [0x15058f78], esi"
    ],
    [
     66,
     "893d748f0515",
     "mov",
     "dword ptr [0x15058f74], edi"
    ],
    [
     72,
     "668c15a08f0515",
     "mov",
     "word ptr [0x15058fa0], ss"
    ],
    [
     79,
     "668c0d948f0515",
     "mov",
     "word ptr [0x15058f94], cs"
    ],
    [
     86,
     "668c1d708f0515",
     "mov",
     "word ptr [0x15058f70], ds"
    ],
    [
     93,
     "668c056c8f0515",
     "mov",
     "word ptr [0x15058f6c], es"
    ],
    [
     100,
     "668c25688f0515",
     "mov",
     "word ptr [0x15058f68], fs"
    ],
    [
     107,
     "668c2d648f0515",
     "mov",
     "word ptr [0x15058f64], gs"
    ],
    [
     114,
     "9c",
     "pushfd",
     ""
    ],
    [
     115,
     "8f05988f0515",
     "pop",
     "dword ptr [0x15058f98]"
    ],
    [
     121,
     "8b4500",
     "mov",
     "eax, dword ptr [ebp]"
    ],
    [
     124,
     "a38c8f0515",
     "mov",
     "dword ptr [0x15058f8c], eax"
    ],
    [
     129,
     "8b4504",
     "mov",
     "eax, dword ptr [ebp + 4]"
    ],
    [
     132,
     "a3908f0515",
     "mov",
     "dword ptr [0x15058f90], eax"
    ],
    [
     137,
     "8d4508",
     "lea",
     "eax, [ebp + 8]"
    ],
    [
     140,
     "a39c8f0515",
     "mov",
     "dword ptr [0x15058f9c], eax"
    ],
    [
     145,
     "8b85e4fcffff",
     "mov",
     "eax, dword ptr [ebp - 0x31c]"
    ],
    [
     151,
     "a1908f0515",
     "mov",
     "eax, dword ptr [0x15058f90]"
    ],
    [
     156,
     "a3948e0515",
     "mov",
     "dword ptr [0x15058e94], eax"
    ],
    [
     161,
     "c705888e0515090400c0",
     "mov",
     "dword ptr [0x15058e88], 0xc0000409"
    ],
    [
     171,
     "c7058c8e051501000000",
     "mov",
     "dword ptr [0x15058e8c], 1"
    ],
    [
     181,
     "c705988e051501000000",
     "mov",
     "dword ptr [0x15058e98], 1"
    ],
    [
     191,
     "6a04",
     "push",
     "4"
    ],
    [
     193,
     "58",
     "pop",
     "eax"
    ],
    [
     194,
     "6bc000",
     "imul",
     "eax, eax, 0"
    ],
    [
     197,
     "8b4d08",
     "mov",
     "ecx, dword ptr [ebp + 8]"
    ],
    [
     200,
     "89889c8e0515",
     "mov",
     "dword ptr [eax + 0x15058e9c], ecx"
    ],
    [
     206,
     "68dc470415",
     "push",
     "0x150447dc"
    ],
    [
     211,
     "e8f0fdffff",
     "call",
     "0x1503ecd4"
    ],
    [
     216,
     "8be5",
     "mov",
     "esp, ebp"
    ],
    [
     218,
     "5d",
     "pop",
     "ebp"
    ],
    [
     219,
     "c3",
     "ret",
     ""
    ],
    [
     220,
     "3b0d00970415",
     "cmp",
     "ecx, dword ptr [0x15049700]"
    ],
    [
     226,
     "7502",
     "jne",
     "0x1503eef2"
    ],
    [
     228,
     "f3c3",
     "repz ret",
     ""
    ],
    [
     230,
     "e91afeffff",
     "jmp",
     "0x1503ed11"
    ]
   ]
  },
  "0x1503ef00": {
   "pin": {
    "end": "0x1503effc",
    "form": "ret_cc",
    "head16": "518d4c24042bc81bc0f7d023c88bc425",
    "head8": "518d4c24042bc81b",
    "insns_n": 91,
    "next_head8": "6a1468505d0415e8",
    "post_cc": 1,
    "pre_cc": 9,
    "prev_tail3": "cccccc",
    "sha256": "e7dee103620302640e423e0b0f499b7e26acef62d12a70f30eef254c0862966d",
    "size": 252,
    "start": "0x1503ef00"
   },
   "seq": [
    [
     0,
     "51",
     "push",
     "ecx"
    ],
    [
     1,
     "8d4c2404",
     "lea",
     "ecx, [esp + 4]"
    ],
    [
     5,
     "2bc8",
     "sub",
     "ecx, eax"
    ],
    [
     7,
     "1bc0",
     "sbb",
     "eax, eax"
    ],
    [
     9,
     "f7d0",
     "not",
     "eax"
    ],
    [
     11,
     "23c8",
     "and",
     "ecx, eax"
    ],
    [
     13,
     "8bc4",
     "mov",
     "eax, esp"
    ],
    [
     15,
     "2500f0ffff",
     "and",
     "eax, 0xfffff000"
    ],
    [
     20,
     "3bc8",
     "cmp",
     "ecx, eax"
    ],
    [
     22,
     "720a",
     "jb",
     "0x1503ef22"
    ],
    [
     24,
     "8bc1",
     "mov",
     "eax, ecx"
    ],
    [
     26,
     "59",
     "pop",
     "ecx"
    ],
    [
     27,
     "94",
     "xchg",
     "esp, eax"
    ],
    [
     28,
     "8b00",
     "mov",
     "eax, dword ptr [eax]"
    ],
    [
     30,
     "890424",
     "mov",
     "dword ptr [esp], eax"
    ],
    [
     33,
     "c3",
     "ret",
     ""
    ],
    [
     34,
     "2d00100000",
     "sub",
     "eax, 0x1000"
    ],
    [
     39,
     "8500",
     "test",
     "dword ptr [eax], eax"
    ],
    [
     41,
     "ebe9",
     "jmp",
     "0x1503ef14"
    ],
    [
     43,
     "6a10",
     "push",
     "0x10"
    ],
    [
     45,
     "68105d0415",
     "push",
     "0x15045d10"
    ],
    [
     50,
     "e8a90b0000",
     "call",
     "0x1503fae0"
    ],
    [
     55,
     "33f6",
     "xor",
     "esi, esi"
    ],
    [
     57,
     "8975e4",
     "mov",
     "dword ptr [ebp - 0x1c], esi"
    ],
    [
     60,
     "8975e0",
     "mov",
     "dword ptr [ebp - 0x20], esi"
    ],
    [
     63,
     "8975fc",
     "mov",
     "dword ptr [ebp - 4], esi"
    ],
    [
     66,
     "3b7510",
     "cmp",
     "esi, dword ptr [ebp + 0x10]"
    ],
    [
     69,
     "7d12",
     "jge",
     "0x1503ef59"
    ],
    [
     71,
     "8b4d08",
     "mov",
     "ecx, dword ptr [ebp + 8]"
    ],
    [
     74,
     "ff5514",
     "call",
     "dword ptr [ebp + 0x14]"
    ],
    [
     77,
     "8b450c",
     "mov",
     "eax, dword ptr [ebp + 0xc]"
    ],
    [
     80,
     "014508",
     "add",
     "dword ptr [ebp + 8], eax"
    ],
    [
     83,
     "46",
     "inc",
     "esi"
    ],
    [
     84,
     "8975e4",
     "mov",
     "dword ptr [ebp - 0x1c], esi"
    ],
    [
     87,
     "ebe9",
     "jmp",
     "0x1503ef42"
    ],
    [
     89,
     "33c0",
     "xor",
     "eax, eax"
    ],
    [
     91,
     "40",
     "inc",
     "eax"
    ],
    [
     92,
     "8945e0",
     "mov",
     "dword ptr [ebp - 0x20], eax"
    ],
    [
     95,
     "c745fcfeffffff",
     "mov",
     "dword ptr [ebp - 4], 0xfffffffe"
    ],
    [
     102,
     "e80e000000",
     "call",
     "0x1503ef79"
    ],
    [
     107,
     "e8b50b0000",
     "call",
     "0x1503fb25"
    ],
    [
     112,
     "c21400",
     "ret",
     "0x14"
    ],
    [
     115,
     "8b75e4",
     "mov",
     "esi, dword ptr [ebp - 0x1c]"
    ],
    [
     118,
     "8b45e0",
     "mov",
     "eax, dword ptr [ebp - 0x20]"
    ],
    [
     121,
     "85c0",
     "test",
     "eax, eax"
    ],
    [
     123,
     "750f",
     "jne",
     "0x1503ef8c"
    ],
    [
     125,
     "ff7518",
     "push",
     "dword ptr [ebp + 0x18]"
    ],
    [
     128,
     "56",
     "push",
     "esi"
    ],
    [
     129,
     "ff750c",
     "push",
     "dword ptr [ebp + 0xc]"
    ],
    [
     132,
     "ff7508",
     "push",
     "dword ptr [ebp + 8]"
    ],
    [
     135,
     "e871000000",
     "call",
     "0x1503effd"
    ],
    [
     140,
     "c3",
     "ret",
     ""
    ],
    [
     141,
     "6a0c",
     "push",
     "0xc"
    ],
    [
     143,
     "68305d0415",
     "push",
     "0x15045d30"
    ],
    [
     148,
     "e8470b0000",
     "call",
     "0x1503fae0"
    ],
    [
     153,
     "8365e400",
     "and",
     "dword ptr [ebp - 0x1c], 0"
    ],
    [
     157,
     "8b5d0c",
     "mov",
     "ebx, dword ptr [ebp + 0xc]"
    ],
    [
     160,
     "8bc3",
     "mov",
     "eax, ebx"
    ],
    [
     162,
     "8b7d10",
     "mov",
     "edi, dword ptr [ebp + 0x10]"
    ],
    [
     165,
     "0fafc7",
     "imul",
     "eax, edi"
    ],
    [
     168,
     "8b7508",
     "mov",
     "esi, dword ptr [ebp + 8]"
    ],
    [
     171,
     "03f0",
     "add",
     "esi, eax"
    ],
    [
     173,
     "897508",
     "mov",
     "dword ptr [ebp + 8], esi"
    ],
    [
     176,
     "8365fc00",
     "and",
     "dword ptr [ebp - 4], 0"
    ],
    [
     180,
     "4f",
     "dec",
     "edi"
    ],
    [
     181,
     "897d10",
     "mov",
     "dword ptr [ebp + 0x10], edi"
    ],
    [
     184,
     "780c",
     "js",
     "0x1503efc6"
    ],
    [
     186,
     "2bf3",
     "sub",
     "esi, ebx"
    ],
    [
     188,
     "897508",
     "mov",
     "dword ptr [ebp + 8], esi"
    ],
    [
     191,
     "8bce",
     "mov",
     "ecx, esi"
    ],
    [
     193,
     "ff5514",
     "call",
     "dword ptr [ebp + 0x14]"
    ],
    [
     196,
     "ebee",
     "jmp",
     "0x1503efb4"
    ],
    [
     198,
     "33c0",
     "xor",
     "eax, eax"
    ],
    [
     200,
     "40",
     "inc",
     "eax"
    ],
    [
     201,
     "8945e4",
     "mov",
     "dword ptr [ebp - 0x1c], eax"
    ],
    [
     204,
     "c745fcfeffffff",
     "mov",
     "dword ptr [ebp - 4], 0xfffffffe"
    ],
    [
     211,
     "e814000000",
     "call",
     "0x1503efec"
    ],
    [
     216,
     "e8480b0000",
     "call",
     "0x1503fb25"
    ],
    [
     221,
     "c21000",
     "ret",
     "0x10"
    ],
    [
     224,
     "8b7d10",
     "mov",
     "edi, dword ptr [ebp + 0x10]"
    ],
    [
     227,
     "8b5d0c",
     "mov",
     "ebx, dword ptr [ebp + 0xc]"
    ],
    [
     230,
     "8b7508",
     "mov",
     "esi, dword ptr [ebp + 8]"
    ],
    [
     233,
     "8b45e4",
     "mov",
     "eax, dword ptr [ebp - 0x1c]"
    ],
    [
     236,
     "85c0",
     "test",
     "eax, eax"
    ],
    [
     238,
     "750b",
     "jne",
     "0x1503effb"
    ],
    [
     240,
     "ff7514",
     "push",
     "dword ptr [ebp + 0x14]"
    ],
    [
     243,
     "57",
     "push",
     "edi"
    ],
    [
     244,
     "53",
     "push",
     "ebx"
    ],
    [
     245,
     "56",
     "push",
     "esi"
    ],
    [
     246,
     "e802000000",
     "call",
     "0x1503effd"
    ],
    [
     251,
     "c3",
     "ret",
     ""
    ]
   ]
  }
 },
 "CALLS": {
  "0x15035290": [
   {
    "off": 33,
    "target": "ind:dword ptr [0x15041268]"
   }
  ],
  "0x15035410": [
   {
    "off": 7,
    "target": "ind:dword ptr [0x15041264]"
   },
   {
    "off": 42,
    "target": "ind:ebx"
   },
   {
    "off": 61,
    "target": "ind:ebx"
   },
   {
    "off": 95,
    "target": "ind:dword ptr [0x15041290]"
   }
  ],
  "0x1503ee0c": [
   {
    "off": 5,
    "tag": "targ29:0x1503ee18",
    "target": "0x1503ee18"
   },
   {
    "off": 23,
    "tag": "targ29:0x1503fdc4",
    "target": "0x1503fdc4"
   },
   {
    "off": 211,
    "tag": "targ29:0x1503ecd4",
    "target": "0x1503ecd4"
   }
  ],
  "0x1503ef00": [
   {
    "off": 50,
    "tag": "targ29:0x1503fae0",
    "target": "0x1503fae0"
   },
   {
    "off": 74,
    "target": "ind:dword ptr [ebp + 0x14]"
   },
   {
    "off": 102,
    "target": "0x1503ef79"
   },
   {
    "off": 107,
    "tag": "targ29:0x1503fb25",
    "target": "0x1503fb25"
   },
   {
    "off": 135,
    "tag": "targ3:0x1503effd",
    "target": "0x1503effd"
   },
   {
    "off": 148,
    "tag": "targ29:0x1503fae0",
    "target": "0x1503fae0"
   },
   {
    "off": 193,
    "target": "ind:dword ptr [ebp + 0x14]"
   },
   {
    "off": 211,
    "tag": "targ3:0x1503efec",
    "target": "0x1503efec"
   },
   {
    "off": 216,
    "tag": "targ29:0x1503fb25",
    "target": "0x1503fb25"
   },
   {
    "off": 246,
    "tag": "targ3:0x1503effd",
    "target": "0x1503effd"
   }
  ]
 },
 "CALLSTAT": {
  "newt6": {
   "0x1503ef79": [
    "0x1503ef00+102"
   ]
  },
  "t19t": [],
  "t29t": [
   [
    "0x1503ee0c",
    5,
    "0x1503ee18"
   ],
   [
    "0x1503ee0c",
    23,
    "0x1503fdc4"
   ],
   [
    "0x1503ee0c",
    211,
    "0x1503ecd4"
   ],
   [
    "0x1503ef00",
    50,
    "0x1503fae0"
   ],
   [
    "0x1503ef00",
    107,
    "0x1503fb25"
   ],
   [
    "0x1503ef00",
    148,
    "0x1503fae0"
   ],
   [
    "0x1503ef00",
    216,
    "0x1503fb25"
   ]
  ],
  "t2h": [],
  "t2s": [],
  "t3t": [
   [
    "0x1503ef00",
    135,
    "0x1503effd"
   ],
   [
    "0x1503ef00",
    211,
    "0x1503efec"
   ],
   [
    "0x1503ef00",
    246,
    "0x1503effd"
   ]
  ],
  "t4t": [],
  "t5t": [],
  "t6t": []
 },
 "CEN": {
  "0x15035290": {
   "dw": [],
   "e8": [
    "0x15035565"
   ],
   "e9": []
  },
  "0x15035410": {
   "dw": [],
   "e8": [
    "0x150356b7"
   ],
   "e9": []
  },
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
  "0x1503ee0c": "0x1503ec16"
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
   "0x15041264": "MSVCR120.dll!strchr",
   "0x15041268": "MSVCR120.dll!isdigit",
   "0x15041290": "MSVCR120.dll!memmove"
  }
 },
 "MNEM": {
  "0x15035290": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -91
    ],
    [
     "mov",
     -34
    ],
    [
     "add",
     -23
    ],
    [
     "pop",
     -13
    ],
    [
     "jmp",
     -6
    ],
    [
     "cmp",
     -5
    ],
    [
     "jne",
     -4
    ],
    [
     "lea",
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
     "ret",
     -3
    ],
    [
     "je",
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
     "call",
     -1
    ],
    [
     "ja",
     -1
    ],
    [
     "movsx",
     -1
    ],
    [
     "movzx",
     -1
    ],
    [
     "sub",
     -1
    ]
   ]
  },
  "0x15035410": {
   "gsites": [],
   "mnem": [
    [
     "push",
     -12
    ],
    [
     "mov",
     -10
    ],
    [
     "add",
     -4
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
     "pop",
     -4
    ],
    [
     "test",
     -4
    ],
    [
     "je",
     -2
    ],
    [
     "jne",
     -2
    ],
    [
     "movsx",
     -2
    ],
    [
     "inc",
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
  "0x1503ee0c": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -29
    ],
    [
     "push",
     -6
    ],
    [
     "pop",
     -4
    ],
    [
     "call",
     -3
    ],
    [
     "ret",
     -2
    ],
    [
     "cmp",
     -1
    ],
    [
     "imul",
     -1
    ],
    [
     "int",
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
     "jne",
     -1
    ],
    [
     "lea",
     -1
    ],
    [
     "pushfd",
     -1
    ],
    [
     "repz ret",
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
  "0x1503ef00": {
   "gsites": [],
   "mnem": [
    [
     "mov",
     -28
    ],
    [
     "push",
     -13
    ],
    [
     "call",
     -10
    ],
    [
     "ret",
     -5
    ],
    [
     "and",
     -4
    ],
    [
     "inc",
     -3
    ],
    [
     "jmp",
     -3
    ],
    [
     "sub",
     -3
    ],
    [
     "test",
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
     "cmp",
     -2
    ],
    [
     "jne",
     -2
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
     "jb",
     -1
    ],
    [
     "jge",
     -1
    ],
    [
     "js",
     -1
    ],
    [
     "lea",
     -1
    ],
    [
     "not",
     -1
    ],
    [
     "pop",
     -1
    ],
    [
     "sbb",
     -1
    ],
    [
     "xchg",
     -1
    ]
   ]
  }
 },
 "NEWT6_R308": {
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
 "ORDID": {
  "0x15035290": [],
  "0x15035410": [],
  "0x1503ee0c": [],
  "0x1503ef00": []
 },
 "R308_HOST_PIN": {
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

    A("[S1] R308 NEWT6 join＋双向 census 交叉核（misses=0）")
    ok = check(set(PIN["NEWT6_R308"].keys()) == set(PIN["ORDER6"]) and len(PIN["ORDER6"]) == 4,
               "R308 NEWT6 keys != ORDER6 4")
    miss = 0
    for key in PIN["ORDER6"]:
        head = int(key, 16)
        e8, _, _ = census(head)
        e8set = set("0x%x" % (image_base + s) for s in e8)
        for site in PIN["NEWT6_R308"][key]:
            caller, off = site.rsplit("+", 1)
            sv = "0x%x" % (int(caller, 16) + int(off))
            if sv not in e8set:
                miss += 1
    check(miss == 0, "NEWT6 census cross misses %d" % miss)
    A("  R308 NEWT6 %d 枚键集==本刀 ORDER6 4＝%s；双向交叉核＝R308 登记站 %d 站全落 census E8＝misses %d" % (
        len(PIN["NEWT6_R308"]), "恒等" if ok else "MISMATCH",
        sum(len(v) for v in PIN["NEWT6_R308"].values()), miss))

    A("[S2] 4 靶 extent live==PIN 首钉（内点入身体形 CONTAIN 机读·ef00 非标序言形登记）")
    for key in PIN["ORDER6"]:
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
        std = "非标序言形" if p["head8"][:2] != "55" else ""
        A("  0x%s  %dB  %d insns  form=%s  pre=%d%s%s%s  head8=%s" % (
            key[2:], p["size"], p["insns_n"], p["form"], p["pre_cc"],
            ("  Storm!#%s" % "/".join(str(x) for x in PIN["ORDID"][key])) if PIN["ORDID"][key] else "",
            ("  ⊂29:%s" % ct[2:] if ct else ""), ("  " + std if std else ""), p["head8"]))

    A("[S3] 4 靶全 SEQ 逐句清单（逐件 live==PIN 四字段全行恒等）")
    tot = 0
    for key in PIN["ORDER6"]:
        head = int(key, 16)
        insns, _, _ = body_walk(head - image_base)
        ps = PIN["BODIES"][key]["seq"]
        ok = check(len(insns) == len(ps), "SEQ %s count" % key)
        for (o, h, m, op), (po, ph, pm, pop_) in zip(insns, ps):
            if not check(o == po and h == ph and m == pm and op == pop_, "SEQ %s off %d" % (key, o)):
                break
        tot += len(insns)
        A("  0x%s  %d 条全行恒等" % (key[2:], len(insns)))
    check(tot == sum(PIN["BODIES"][k]["pin"]["insns_n"] for k in PIN["ORDER6"]),
          "S3 total %d" % tot)
    A("  合计 %d 条＝4 靶 insns_n 和恒等" % tot)

    A("[S4] census 三通道（逐件 live==PIN）")
    for key in PIN["ORDER6"]:
        head = int(key, 16)
        e8, e9, dw = census(head)
        P = PIN["CEN"][key]
        check(["0x%x" % (image_base + s) for s in e8] == P["e8"], "CEN %s E8" % key)
        check(["0x%x" % (image_base + s) for s in e9] == P["e9"], "CEN %s E9" % key)
        check(dw == P["dw"], "CEN %s dw" % key)
        od = PIN["ORDID"][key]
        A("  0x%s  E8=%d  E9=%d  dw=%d%s  E8={%s}%s" % (key[2:], len(e8), len(e9), len(dw),
          ("  Storm!#%s" % "/".join(str(x) for x in od)) if od else "",
          "/".join("0x%x" % (image_base + s) for s in e8),
          ("  E9={%s}" % "/".join("0x%x" % (image_base + s) for s in e9) if e9 else "")))

    A("[S5] Storm 导出表 ord 零映射（live 重解析==PIN＝无名内部体）")
    base, nfuncs, nnames, ord2va = export_table()
    BE = PIN["EXPORT_INFO"]
    check(base == BE["base"], "export base")
    check(nfuncs == BE["nfuncs"], "export nfuncs")
    check(nnames == BE["nnames"], "export nnames")
    A("  导出表 Base=%d  NumFuncs=%d  Named=%d（live==PIN 机械重解析）" % (base, nfuncs, nnames))
    for key in PIN["ORDER6"]:
        rva = int(key, 16) - image_base
        ords = sorted(o for o, r in ord2va.items() if r == rva)
        check(ords == sorted(PIN["ORDID"][key]) == [], "ORDID %s" % key)
    A("  本刀 4 靶导出表零映射＝无名内部体")

    A("[S6] 出站 call 表（逐件 live==PIN·targ3/targ29/ind IAT 解名/newt7 归属）")
    nc = 0
    t6t, t5t, t4t, t3t, t29t, t19t, t2h, t2s, newt7 = [], [], [], [], [], [], [], [], {}
    T6 = set(PIN["ORDER6"])
    T5 = set(PIN["ORDER5"])
    T4 = set(PIN["ORDER4"])
    T3 = set(PIN["ORDER3"])
    T29 = set(PIN["ORDER29"])
    for key in PIN["ORDER6"]:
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
                elif op in T6:
                    tag = "targ6:" + op
                    t6t.append([key, o, op])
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
                    newt7.setdefault(op, []).append("%s+%d" % (key, o))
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
    check(t6t == ST["t6t"] and t5t == ST["t5t"] and t4t == ST["t4t"] and t3t == ST["t3t"], "CALLSTAT dirs")
    check(t29t == ST["t29t"] and t19t == ST["t19t"] and t2h == ST["t2h"] and t2s == ST["t2s"], "CALLSTAT rest")
    check(newt7 == ST["newt6"], "CALLSTAT newt7")
    for slot in ("0x15041264", "0x15041268", "0x15041290"):
        check(slot in PIN["IAT"]["slots"], "IAT slot %s" % slot)
    check(PIN["IAT"]["slots"]["0x15041264"] == "MSVCR120.dll!strchr"
          and PIN["IAT"]["slots"]["0x15041268"] == "MSVCR120.dll!isdigit"
          and PIN["IAT"]["slots"]["0x15041290"] == "MSVCR120.dll!memmove", "IAT names")
    A("  call 站合计 %d＝targ3 3（ef00→effd×2＋efec＝R305 targ3 谱）＋targ29 7（ee0c→ee18/fdc4/ecd4·"
      "ef00→fae0×2/fb25×2＝R304 targ29 谱）＋ind IAT 3 {0x15041264＝MSVCR120!strchr/"
      "0x15041268＝isdigit/0x15041290＝memmove}＝导入表解名逐位合＋七阶新靶 1 {0x1503ef79 登记}" % nc)

    A("[S7] 余力②＝b8b0 宿主 caller 谱＋ord 身份 join（Storm!#581）")
    B = PIN["B8B0"]
    H = B["pin"]
    h0 = int(H["start"], 16)
    Hp, hins = pin(h0 - image_base)
    for f in ("start", "end", "size", "insns_n", "form", "sha256", "pre_cc", "post_cc", "head8"):
        check(Hp[f] == H[f], "b8b0 %s" % f)
    # R308 B8DC_HOST pin 零漂移 join（本刀 extent＝R308 宿主归容既钉承）
    check(PIN["R308_HOST_PIN"] == H, "R308 host pin zero-drift join")
    # ord join：live==#581==e0033 既档
    rva = h0 - image_base
    ords = sorted(o for o, r in ord2va.items() if r == rva)
    check(ords == B["ord_live"] == [581], "b8b0 live ord 581")
    check(B["e0033_ord"] == h0 and B["e0033_entries"] == 406, "e0033 ord join")
    A("  0x1503b8b0＝Storm!#581（live 导出表逐位合＋e0033 既档 406 条 join 581→0x1503b8b0）＝extent 51B/23 "
      "ret_cc＝R308 B8DC_HOST 既钉零漂移承〔sha %s…〕" % H["sha256"][:16])
    # caller 谱
    e8, e9, dw = census(h0)
    check(["0x%x" % (image_base + s) for s in e8] == B["census"]["e8"], "b8b0 census e8")
    check(["0x%x" % (image_base + s) for s in e9] == B["census"]["e9"], "b8b0 census e9")
    check(dw == B["census"]["dw"], "b8b0 census dw")
    check(len(e8) == 0 and len(e9) == 0, "b8b0 zero direct callers")
    A("  caller 谱＝E8 0＋E9 0＝Storm 域内静态零直呼＋dw 数据槽 1 {0x15046568}＝间接通道谱形"
      "（R265 A/B 同款间接通道谱承）＋导出序号外部入口＝他机/运行期承＝差值门域词 UNPROVEN 承不猜")

    A("[S8] 门站谱＋mnem 直方（逐件 live==PIN·GATE_KEYS 四键）＋克隆族负证")
    ng = 0
    for key in PIN["ORDER6"]:
        head = int(key, 16)
        insns, _, _ = body_walk(head - image_base)
        mn, gs = mnem_of(insns)
        check(gs == PIN["MNEM"][key]["gsites"], "GSITES %s" % key)
        check(mn == PIN["MNEM"][key]["mnem"], "MNEM %s" % key)
        ng += len(gs)
        for s in gs:
            A("  0x%s +%d %s %s  gate=%s" % (key[2:], s[0], s[1], s[2], s[3]))
    shas = [PIN["BODIES"][k]["pin"]["sha256"] for k in PIN["ORDER6"]]
    check(len(set(shas)) == 4, "clone family")
    A("  门站合计 %d（GATE_KEYS 四键 SMem 核体引门域外）＋4 靶 sha 两两互异＝克隆族恰 0（负证）" % ng)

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
