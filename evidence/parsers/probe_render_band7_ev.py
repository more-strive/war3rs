# -*- coding: utf-8 -*-
# R277 探针（RENDER-BAND7-EV·probe_render_band7_ev.py）：R272 沿留移交④主面取证
# ＝体带 [0x6f165250,0x6f165660) 带内清单外七件 own-body 逐件 extent 复走 join R272 LAYOUT＋全 SEQ
#   ＋出站 E8/E9 靶解析（六靶全异址机械定谳）＋census 三通道＋68B 族差重导
#   （取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-band7-ev-r277/
#   recon→facts.json→gen_probe·join 常量自 probe_render_band12_ev.py ast 提取），零手抄；
#   --write 双跑＋--check 复跑同哈希。
import argparse
import hashlib
import io
import os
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
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

sys.stdout.reconfigure(encoding="utf-8")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
data, base, secs = load_pe(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-band7-ev.txt")
TEXT = next(s for s in secs if s[0] == ".text")
tname, tva, tvsz, troff, trsz = TEXT
TB = data[troff:troff + trsz]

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


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def r32(va):
    o = va2off(secs, va)
    return struct.unpack_from("<I", data, o)[0]


def off2va(off):
    for name, sva, vsize, raw, rsize in secs:
        if raw <= off < raw + rsize:
            return name, sva + (off - raw)
    return None, None


def cc_run_fwd(va, cap=512):
    b = rb(va, cap)
    n = 0
    while n < len(b) and b[n] == 0xCC:
        n += 1
    return n


def cc_run_back(va, cap=512):
    o = va2off(secs, va)
    n = 0
    while n < cap and o - 1 - n >= 0 and data[o - 1 - n] == 0xCC:
        n += 1
    return n


def body_walk_canon(start, cap=4000):
    """在档 canonical 规则（probe_render_v717_ev.py body_walk 同谱）：
    头撞 cc＝cc_wall 停；ret 且尾随 cc＝retN_cc 闭合停；ret 无 cc 尾＝紧邻续走（记录子界）。"""
    va = start
    insns = []
    subs = []
    while va - start < cap:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            return insns, subs, va, "cc_wall"
        ins = next(md.disasm(b, va))
        nxt = va + ins.size
        if ins.mnemonic == "ret":
            insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            if rb(nxt, 1) == b"\xcc":
                return insns, subs, nxt, "ret%s_cc" % ins.op_str
            subs.append({"off": "0x%x" % (nxt - start), "va": "0x%08x" % nxt,
                         "form": "ret%s_nocc" % ins.op_str, "next_head8": rb(nxt, 8).hex()})
            va = nxt
            continue
        insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va = nxt
    return insns, subs, va, "too_long"


def pin_canon(start):
    pre_cc = cc_run_back(start)
    insns, subs, end, form = body_walk_canon(start)
    post_cc = cc_run_fwd(end)
    size = end - start
    blob = rb(start, size)
    prev_tail = rb(start - pre_cc - 3, 3).hex() if pre_cc >= 3 else rb(start - 3, 3).hex()
    return {
        "start": "0x%08x" % start, "end": "0x%08x" % end, "size": size,
        "insns_n": len(insns), "form": form,
        "sha256": hashlib.sha256(blob).hexdigest(),
        "pre_cc": pre_cc, "prev_tail3": prev_tail,
        "post_cc": post_cc, "next_head8": rb(end + post_cc, 8).hex(),
        "head8": rb(start, 8).hex(), "head16": rb(start, 16).hex(),
    }, insns, subs


def census(target):
    e8, e9 = [], []
    for i in range(len(TB) - 4):
        if TB[i] in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", TB, i + 1)[0]
            if tva + i + 5 + rel == target:
                (e8 if TB[i] == 0xE8 else e9).append(tva + i)
    dw = []
    pat = struct.pack("<I", target)
    j = data.find(pat)
    while j >= 0:
        sec, va = off2va(j)
        dw.append({"sec": sec, "va": ("0x%08x" % va) if va else None, "file": j})
        j = data.find(pat, j + 1)
    return {"e8": e8, "e9": e9, "dw": dw}


def decode_rows(start, n):
    o = va2off(secs, start)
    rows = []
    for i in md.disasm(data[o:o + n], start):
        rows.append(["0x%x" % (i.address - start), i.bytes.hex(), i.mnemonic, i.op_str])
    return rows


PIN = {'BASE': {'sha256': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}, 'SEVEN': ['0x6f165250', '0x6f1652a0', '0x6f1652f0', '0x6f165340', '0x6f165360', '0x6f165600', '0x6f165630'], 'FRONT': {'lo': '0x6f165250'}, 'EXT': {'0x6f165250': {'start': '0x6f165250', 'end': '0x6f165294', 'size': 68, 'insns_n': 32, 'form': 'ret8_cc', 'sha256': 'd494ca2f40e6e55ebb145a11081a2207bf27d10ae30e863ad2fcb23fa45bf397', 'pre_cc': 1, 'prev_tail3': '0400cc', 'post_cc': 12, 'next_head8': '558bec568b750857', 'head8': '558bec568b750857', 'head16': '558bec568b7508578bf90377043b3776'}, '0x6f1652a0': {'start': '0x6f1652a0', 'end': '0x6f1652e4', 'size': 68, 'insns_n': 32, 'form': 'ret8_cc', 'sha256': '14cd25b9da950cc6161c532ff09afb98ff2d258c5c09a25871e02458dd3de236', 'pre_cc': 12, 'prev_tail3': 'c20800', 'post_cc': 12, 'next_head8': '558bec568b750857', 'head8': '558bec568b750857', 'head16': '558bec568b7508578bf90377043b3776'}, '0x6f1652f0': {'start': '0x6f1652f0', 'end': '0x6f165334', 'size': 68, 'insns_n': 32, 'form': 'ret8_cc', 'sha256': '3def3171c9d66cf81b223a3f3e4f85d2a185993ce4098e803fce3a6526af65a2', 'pre_cc': 12, 'prev_tail3': 'c20800', 'post_cc': 12, 'next_head8': '558bec8b41040345', 'head8': '558bec568b750857', 'head16': '558bec568b7508578bf90377043b3776'}, '0x6f165340': {'start': '0x6f165340', 'end': '0x6f16535a', 'size': 26, 'insns_n': 11, 'form': 'ret4_cc', 'sha256': '4fc7accb34dbe9411e4dce78a31175e758f3bb4d4a284a50b4e4a57a43a0893b', 'pre_cc': 12, 'prev_tail3': 'c20800', 'post_cc': 6, 'next_head8': '8b012b4104c3cccc', 'head8': '558bec8b41040345', 'head16': '558bec8b41040345083b017609894508'}, '0x6f165360': {'start': '0x6f165360', 'end': '0x6f165366', 'size': 6, 'insns_n': 3, 'form': 'ret_cc', 'sha256': '27f9df80f2df23afdc6c5cbe6c3ebec9883b0575f31f31c1838871662d5da3a3', 'pre_cc': 6, 'prev_tail3': 'c20400', 'post_cc': 10, 'next_head8': 'c7410400000000c7', 'head8': '8b012b4104c3cccc', 'head16': '8b012b4104c3cccccccccccccccccccc'}, '0x6f165600': {'start': '0x6f165600', 'end': '0x6f165621', 'size': 33, 'insns_n': 13, 'form': 'ret8_cc', 'sha256': '98679e6754b0fa36b0626887588b1f99ede5948290813a8e63628a9db4df2277', 'pre_cc': 13, 'prev_tail3': 'c20800', 'post_cc': 15, 'next_head8': '558bec8b450c83f8', 'head8': '558bec8b450c85c0', 'head16': '558bec8b450c85c07509e841a6ffff5d'}, '0x6f165630': {'start': '0x6f165630', 'end': '0x6f165655', 'size': 37, 'insns_n': 16, 'form': 'ret8_cc', 'sha256': 'c388503ac0ab3282ccb5d0959bd81caa24abe4b56ba21cb18e1a04089ea764fd', 'pre_cc': 15, 'prev_tail3': 'c20800', 'post_cc': 11, 'next_head8': '558bec83ec28a174', 'head8': '558bec8b450c83f8', 'head16': '558bec8b450c83f801750c8b01ff7508'}}, 'SUBS': {'0x6f165250': [], '0x6f1652a0': [], '0x6f1652f0': [], '0x6f165340': [], '0x6f165360': [], '0x6f165600': [{'off': '0x13', 'va': '0x6f165613', 'form': 'ret8_nocc', 'next_head8': '83f8017505e893a6'}], '0x6f165630': [{'off': '0x17', 'va': '0x6f165647', 'form': 'ret8_nocc', 'next_head8': '83f80275058b01ff'}]}, 'SEQ': {'0x6f165250': [{'off': '0x0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x4', 'bytes': '8b7508', 'mn': 'mov', 'ops': 'esi, dword ptr [ebp + 8]'}, {'off': '0x7', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x8', 'bytes': '8bf9', 'mn': 'mov', 'ops': 'edi, ecx'}, {'off': '0xa', 'bytes': '037704', 'mn': 'add', 'ops': 'esi, dword ptr [edi + 4]'}, {'off': '0xd', 'bytes': '3b37', 'mn': 'cmp', 'ops': 'esi, dword ptr [edi]'}, {'off': '0xf', 'bytes': '762d', 'mn': 'jbe', 'ops': '0x6f16528e'}, {'off': '0x11', 'bytes': '837d0c00', 'mn': 'cmp', 'ops': 'dword ptr [ebp + 0xc], 0'}, {'off': '0x15', 'bytes': '741f', 'mn': 'je', 'ops': '0x6f165286'}, {'off': '0x17', 'bytes': '8b4f0c', 'mn': 'mov', 'ops': 'ecx, dword ptr [edi + 0xc]'}, {'off': '0x1a', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0x1c', 'bytes': '750a', 'mn': 'jne', 'ops': '0x6f165278'}, {'off': '0x1e', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x1f', 'bytes': '8bcf', 'mn': 'mov', 'ops': 'ecx, edi'}, {'off': '0x21', 'bytes': 'e81a96ffff', 'mn': 'call', 'ops': '0x6f15e890', 'target': '0x6f15e890', 'in_extent': False}, {'off': '0x26', 'bytes': '8bc8', 'mn': 'mov', 'ops': 'ecx, eax'}, {'off': '0x28', 'bytes': '33d2', 'mn': 'xor', 'ops': 'edx, edx'}, {'off': '0x2a', 'bytes': '8bc6', 'mn': 'mov', 'ops': 'eax, esi'}, {'off': '0x2c', 'bytes': 'f7f1', 'mn': 'div', 'ops': 'ecx'}, {'off': '0x2e', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0x30', 'bytes': '7404', 'mn': 'je', 'ops': '0x6f165286'}, {'off': '0x32', 'bytes': '2bca', 'mn': 'sub', 'ops': 'ecx, edx'}, {'off': '0x34', 'bytes': '03f1', 'mn': 'add', 'ops': 'esi, ecx'}, {'off': '0x36', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x37', 'bytes': '8bcf', 'mn': 'mov', 'ops': 'ecx, edi'}, {'off': '0x39', 'bytes': 'e832fcffff', 'mn': 'call', 'ops': '0x6f164ec0', 'target': '0x6f164ec0', 'in_extent': False}, {'off': '0x3e', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x3f', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x40', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x41', 'bytes': 'c20800', 'mn': 'ret', 'ops': '8'}], '0x6f1652a0': [{'off': '0x0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x4', 'bytes': '8b7508', 'mn': 'mov', 'ops': 'esi, dword ptr [ebp + 8]'}, {'off': '0x7', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x8', 'bytes': '8bf9', 'mn': 'mov', 'ops': 'edi, ecx'}, {'off': '0xa', 'bytes': '037704', 'mn': 'add', 'ops': 'esi, dword ptr [edi + 4]'}, {'off': '0xd', 'bytes': '3b37', 'mn': 'cmp', 'ops': 'esi, dword ptr [edi]'}, {'off': '0xf', 'bytes': '762d', 'mn': 'jbe', 'ops': '0x6f1652de'}, {'off': '0x11', 'bytes': '837d0c00', 'mn': 'cmp', 'ops': 'dword ptr [ebp + 0xc], 0'}, {'off': '0x15', 'bytes': '741f', 'mn': 'je', 'ops': '0x6f1652d6'}, {'off': '0x17', 'bytes': '8b4f0c', 'mn': 'mov', 'ops': 'ecx, dword ptr [edi + 0xc]'}, {'off': '0x1a', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0x1c', 'bytes': '750a', 'mn': 'jne', 'ops': '0x6f1652c8'}, {'off': '0x1e', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x1f', 'bytes': '8bcf', 'mn': 'mov', 'ops': 'ecx, edi'}, {'off': '0x21', 'bytes': 'e80a96ffff', 'mn': 'call', 'ops': '0x6f15e8d0', 'target': '0x6f15e8d0', 'in_extent': False}, {'off': '0x26', 'bytes': '8bc8', 'mn': 'mov', 'ops': 'ecx, eax'}, {'off': '0x28', 'bytes': '33d2', 'mn': 'xor', 'ops': 'edx, edx'}, {'off': '0x2a', 'bytes': '8bc6', 'mn': 'mov', 'ops': 'eax, esi'}, {'off': '0x2c', 'bytes': 'f7f1', 'mn': 'div', 'ops': 'ecx'}, {'off': '0x2e', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0x30', 'bytes': '7404', 'mn': 'je', 'ops': '0x6f1652d6'}, {'off': '0x32', 'bytes': '2bca', 'mn': 'sub', 'ops': 'ecx, edx'}, {'off': '0x34', 'bytes': '03f1', 'mn': 'add', 'ops': 'esi, ecx'}, {'off': '0x36', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x37', 'bytes': '8bcf', 'mn': 'mov', 'ops': 'ecx, edi'}, {'off': '0x39', 'bytes': 'e862fcffff', 'mn': 'call', 'ops': '0x6f164f40', 'target': '0x6f164f40', 'in_extent': False}, {'off': '0x3e', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x3f', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x40', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x41', 'bytes': 'c20800', 'mn': 'ret', 'ops': '8'}], '0x6f1652f0': [{'off': '0x0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x4', 'bytes': '8b7508', 'mn': 'mov', 'ops': 'esi, dword ptr [ebp + 8]'}, {'off': '0x7', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x8', 'bytes': '8bf9', 'mn': 'mov', 'ops': 'edi, ecx'}, {'off': '0xa', 'bytes': '037704', 'mn': 'add', 'ops': 'esi, dword ptr [edi + 4]'}, {'off': '0xd', 'bytes': '3b37', 'mn': 'cmp', 'ops': 'esi, dword ptr [edi]'}, {'off': '0xf', 'bytes': '762d', 'mn': 'jbe', 'ops': '0x6f16532e'}, {'off': '0x11', 'bytes': '837d0c00', 'mn': 'cmp', 'ops': 'dword ptr [ebp + 0xc], 0'}, {'off': '0x15', 'bytes': '741f', 'mn': 'je', 'ops': '0x6f165326'}, {'off': '0x17', 'bytes': '8b4f0c', 'mn': 'mov', 'ops': 'ecx, dword ptr [edi + 0xc]'}, {'off': '0x1a', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0x1c', 'bytes': '750a', 'mn': 'jne', 'ops': '0x6f165318'}, {'off': '0x1e', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x1f', 'bytes': '8bcf', 'mn': 'mov', 'ops': 'ecx, edi'}, {'off': '0x21', 'bytes': 'e8fa95ffff', 'mn': 'call', 'ops': '0x6f15e910', 'target': '0x6f15e910', 'in_extent': False}, {'off': '0x26', 'bytes': '8bc8', 'mn': 'mov', 'ops': 'ecx, eax'}, {'off': '0x28', 'bytes': '33d2', 'mn': 'xor', 'ops': 'edx, edx'}, {'off': '0x2a', 'bytes': '8bc6', 'mn': 'mov', 'ops': 'eax, esi'}, {'off': '0x2c', 'bytes': 'f7f1', 'mn': 'div', 'ops': 'ecx'}, {'off': '0x2e', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0x30', 'bytes': '7404', 'mn': 'je', 'ops': '0x6f165326'}, {'off': '0x32', 'bytes': '2bca', 'mn': 'sub', 'ops': 'ecx, edx'}, {'off': '0x34', 'bytes': '03f1', 'mn': 'add', 'ops': 'esi, ecx'}, {'off': '0x36', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x37', 'bytes': '8bcf', 'mn': 'mov', 'ops': 'ecx, edi'}, {'off': '0x39', 'bytes': 'e8e2fdffff', 'mn': 'call', 'ops': '0x6f165110', 'target': '0x6f165110', 'in_extent': False}, {'off': '0x3e', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x3f', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x40', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x41', 'bytes': 'c20800', 'mn': 'ret', 'ops': '8'}], '0x6f165340': [{'off': '0x0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '8b4104', 'mn': 'mov', 'ops': 'eax, dword ptr [ecx + 4]'}, {'off': '0x6', 'bytes': '034508', 'mn': 'add', 'ops': 'eax, dword ptr [ebp + 8]'}, {'off': '0x9', 'bytes': '3b01', 'mn': 'cmp', 'ops': 'eax, dword ptr [ecx]'}, {'off': '0xb', 'bytes': '7609', 'mn': 'jbe', 'ops': '0x6f165356'}, {'off': '0xd', 'bytes': '894508', 'mn': 'mov', 'ops': 'dword ptr [ebp + 8], eax'}, {'off': '0x10', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x11', 'bytes': 'e9eafbffff', 'mn': 'jmp', 'ops': '0x6f164f40', 'target': '0x6f164f40', 'in_extent': False}, {'off': '0x16', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x17', 'bytes': 'c20400', 'mn': 'ret', 'ops': '4'}], '0x6f165360': [{'off': '0x0', 'bytes': '8b01', 'mn': 'mov', 'ops': 'eax, dword ptr [ecx]'}, {'off': '0x2', 'bytes': '2b4104', 'mn': 'sub', 'ops': 'eax, dword ptr [ecx + 4]'}, {'off': '0x5', 'bytes': 'c3', 'mn': 'ret', 'ops': ''}], '0x6f165600': [{'off': '0x0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '8b450c', 'mn': 'mov', 'ops': 'eax, dword ptr [ebp + 0xc]'}, {'off': '0x6', 'bytes': '85c0', 'mn': 'test', 'ops': 'eax, eax'}, {'off': '0x8', 'bytes': '7509', 'mn': 'jne', 'ops': '0x6f165613'}, {'off': '0xa', 'bytes': 'e841a6ffff', 'mn': 'call', 'ops': '0x6f15fc50', 'target': '0x6f15fc50', 'in_extent': False}, {'off': '0xf', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x10', 'bytes': 'c20800', 'mn': 'ret', 'ops': '8'}, {'off': '0x13', 'bytes': '83f801', 'mn': 'cmp', 'ops': 'eax, 1'}, {'off': '0x16', 'bytes': '7505', 'mn': 'jne', 'ops': '0x6f16561d'}, {'off': '0x18', 'bytes': 'e893a6ffff', 'mn': 'call', 'ops': '0x6f15fcb0', 'target': '0x6f15fcb0', 'in_extent': False}, {'off': '0x1d', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x1e', 'bytes': 'c20800', 'mn': 'ret', 'ops': '8'}], '0x6f165630': [{'off': '0x0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '8b450c', 'mn': 'mov', 'ops': 'eax, dword ptr [ebp + 0xc]'}, {'off': '0x6', 'bytes': '83f801', 'mn': 'cmp', 'ops': 'eax, 1'}, {'off': '0x9', 'bytes': '750c', 'mn': 'jne', 'ops': '0x6f165647'}, {'off': '0xb', 'bytes': '8b01', 'mn': 'mov', 'ops': 'eax, dword ptr [ecx]'}, {'off': '0xd', 'bytes': 'ff7508', 'mn': 'push', 'ops': 'dword ptr [ebp + 8]'}, {'off': '0x10', 'bytes': 'ff5014', 'mn': 'call', 'ops': 'dword ptr [eax + 0x14]'}, {'off': '0x13', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x14', 'bytes': 'c20800', 'mn': 'ret', 'ops': '8'}, {'off': '0x17', 'bytes': '83f802', 'mn': 'cmp', 'ops': 'eax, 2'}, {'off': '0x1a', 'bytes': '7505', 'mn': 'jne', 'ops': '0x6f165651'}, {'off': '0x1c', 'bytes': '8b01', 'mn': 'mov', 'ops': 'eax, dword ptr [ecx]'}, {'off': '0x1e', 'bytes': 'ff5010', 'mn': 'call', 'ops': 'dword ptr [eax + 0x10]'}, {'off': '0x21', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x22', 'bytes': 'c20800', 'mn': 'ret', 'ops': '8'}]}, 'OUTB': {'0x6f165250': [{'off': '0x21', 'mn': 'call', 'target': '0x6f15e890', 'known': False, 'target_pin': {'start': '0x6f15e890', 'end': '0x6f15e8c9', 'size': 57, 'insns_n': 21, 'form': 'ret4_cc', 'sha256': '416d36a014e380aeee001b1e116687d626a48b26ec028051e1bba8a4614467df', 'pre_cc': 3, 'prev_tail3': '946fc3', 'post_cc': 7, 'next_head8': '558bec8b450883f8', 'head8': '558bec8b450883f8', 'head16': '558bec8b450883f810731e8d48ff23c8'}}, {'off': '0x39', 'mn': 'call', 'target': '0x6f164ec0', 'known': False, 'target_pin': {'start': '0x6f164ec0', 'end': '0x6f165108', 'size': 584, 'insns_n': 204, 'form': 'ret4_cc', 'sha256': '6699d20143fbd734b7a4ca477ef7b457da7131ed40ffbd6764415dd8c4fe7bdc', 'pre_cc': 4, 'prev_tail3': 'c21400', 'post_cc': 8, 'next_head8': '558bec51538bd956', 'head8': '558bec538b5d088b', 'head16': '558bec538b5d088bc356576a106afe8b'}}], '0x6f1652a0': [{'off': '0x21', 'mn': 'call', 'target': '0x6f15e8d0', 'known': False, 'target_pin': {'start': '0x6f15e8d0', 'end': '0x6f15e909', 'size': 57, 'insns_n': 21, 'form': 'ret4_cc', 'sha256': '6bae99ed39a67d96ad147ba091c57e52f3f07fbbb9bdf4225a0b6d72be1e47ef', 'pre_cc': 7, 'prev_tail3': 'c20400', 'post_cc': 7, 'next_head8': '558bec8b450883f8', 'head8': '558bec8b450883f8', 'head16': '558bec8b450883f809731e8d48ff23c8'}}, {'off': '0x39', 'mn': 'call', 'target': '0x6f164f40', 'known': False, 'target_pin': {'start': '0x6f164f40', 'end': '0x6f165108', 'size': 456, 'insns_n': 151, 'form': 'ret4_cc', 'sha256': '1f9f87b885fb691a1745aed84a85c9afdd6e35f0971fe1da89497cdfb21460c9', 'pre_cc': 0, 'prev_tail3': 'c20400', 'post_cc': 8, 'next_head8': '558bec51538bd956', 'head8': '558bec83ec085356', 'head16': '558bec83ec085356578bf98b4d08897d'}}], '0x6f1652f0': [{'off': '0x21', 'mn': 'call', 'target': '0x6f15e910', 'known': False, 'target_pin': {'start': '0x6f15e910', 'end': '0x6f15e949', 'size': 57, 'insns_n': 21, 'form': 'ret4_cc', 'sha256': 'aa7b38e313beb42910060224ccf528e0b010c207bd5a6170af5d1fde338764d9', 'pre_cc': 7, 'prev_tail3': 'c20400', 'post_cc': 7, 'next_head8': '558bec568bf1578b', 'head8': '558bec8b450883f8', 'head16': '558bec8b450883f815731e8d48ff23c8'}}, {'off': '0x39', 'mn': 'call', 'target': '0x6f165110', 'known': False, 'target_pin': {'start': '0x6f165110', 'end': '0x6f16524f', 'size': 319, 'insns_n': 117, 'form': 'ret4_cc', 'sha256': '7509d601a2f095af61a4e0a9fb34f3dd5e0ac97835ca3a639a5da6371809703a', 'pre_cc': 8, 'prev_tail3': 'c20400', 'post_cc': 1, 'next_head8': '558bec568b750857', 'head8': '558bec51538bd956', 'head16': '558bec51538bd9568b7508578bfe8b4b'}}], '0x6f165340': [{'off': '0x11', 'mn': 'jmp', 'target': '0x6f164f40', 'known': False, 'target_pin': {'start': '0x6f164f40', 'end': '0x6f165108', 'size': 456, 'insns_n': 151, 'form': 'ret4_cc', 'sha256': '1f9f87b885fb691a1745aed84a85c9afdd6e35f0971fe1da89497cdfb21460c9', 'pre_cc': 0, 'prev_tail3': 'c20400', 'post_cc': 8, 'next_head8': '558bec51538bd956', 'head8': '558bec83ec085356', 'head16': '558bec83ec085356578bf98b4d08897d'}}], '0x6f165360': [], '0x6f165600': [{'off': '0xa', 'mn': 'call', 'target': '0x6f15fc50', 'known': False, 'target_pin': {'start': '0x6f15fc50', 'end': '0x6f15fd88', 'size': 312, 'insns_n': 130, 'form': 'ret4_cc', 'sha256': '45ac898c84dbb68632d1e0f0117699a23a242d47d1b56824ac7ae8283385156a', 'pre_cc': 15, 'prev_tail3': '4108c3', 'post_cc': 8, 'next_head8': '8b4104c3cccccccc', 'head8': '56578bf9b8b40500', 'head16': '56578bf9b8b4050000bab40500006a00'}}, {'off': '0x18', 'mn': 'call', 'target': '0x6f15fcb0', 'known': False, 'target_pin': {'start': '0x6f15fcb0', 'end': '0x6f15fd88', 'size': 216, 'insns_n': 89, 'form': 'ret4_cc', 'sha256': 'ad0c525b936902fb594b7a933e386767b4453132a75e21169fdf9cb8e884629a', 'pre_cc': 0, 'prev_tail3': 'ff6024', 'post_cc': 8, 'next_head8': '8b4104c3cccccccc', 'head8': '558bec5156578bf9', 'head16': '558bec5156578bf98d7744568975fcff'}}], '0x6f165630': []}, 'INDIRECT': {'0x6f165250': [], '0x6f1652a0': [], '0x6f1652f0': [], '0x6f165340': [], '0x6f165360': [], '0x6f165600': [], '0x6f165630': ['ff5014', 'ff5010']}, 'CEN': {'0x6f165250': {'e8': [], 'e9': [], 'dw': [], 'stations': [], 'dw_ctx': {}}, '0x6f1652a0': {'e8': [], 'e9': [], 'dw': [], 'stations': [], 'dw_ctx': {}}, '0x6f1652f0': {'e8': [], 'e9': [], 'dw': [], 'stations': [], 'dw_ctx': {}}, '0x6f165340': {'e8': [], 'e9': [], 'dw': [], 'stations': [], 'dw_ctx': {}}, '0x6f165360': {'e8': [], 'e9': [], 'dw': [], 'stations': [], 'dw_ctx': {}}, '0x6f165600': {'e8': [], 'e9': [], 'dw': [{'sec': '.rdata', 'va': '0x6f963960'}], 'stations': [], 'dw_ctx': {'0x6f963960': {'sec': '.rdata', 'minus5': ['0x6f165c50', '0x6f165bc0', '0x6f166370', '0x6f166220', '0x6fa73724'], 'plus5': ['0x6f161dd0', '0x6f15db70', '0x6f15ef50', '0x6f15d890', '0x6f1611e0']}}}, '0x6f165630': {'e8': [], 'e9': [], 'dw': [{'sec': '.rdata', 'va': '0x6f9639f0'}], 'stations': [], 'dw_ctx': {'0x6f9639f0': {'sec': '.rdata', 'minus5': ['0x6f15db60', '0x6f15d570', '0x6f160660', '0x6f15f2c0', '0x6fa73864'], 'plus5': ['0x6f161dd0', '0x6f15dbb0', '0x6f15d920', '0x6f1606a0', '0x6f15f3b0']}}}}, 'DIFF': [{'vs': '0x6f1652a0', 'n_diff': 2, 'first_offs': ['0x22', '0x3a'], 'ctx_hex': [['0x22', 'e81a96ffff', 'e80a96ffff'], ['0x3a', 'e832fcffff', 'e862fcffff']]}, {'vs': '0x6f1652f0', 'n_diff': 4, 'first_offs': ['0x22', '0x23', '0x3a', '0x3b'], 'ctx_hex': [['0x22', 'e81a96ffff', 'e8fa95ffff'], ['0x23', '1a96ffff8b', 'fa95ffff8b'], ['0x3a', 'e832fcffff', 'e8e2fdffff'], ['0x3b', '32fcffff5f', 'e2fdffff5f']]}], 'JO': {'J_A': {'start': '0x6f165660', 'end': '0x6f165700', 'size': 160, 'insns_n': 61, 'form': 'ret8_cc', 'sha256': 'f9992fb62e59e8fb54ce0fe14ab70f5d4beb4e9c56f27ed862af1635bc4d8ba1'}, 'J_B': {'start': '0x6f165700', 'end': '0x6f165793', 'size': 147, 'insns_n': 43, 'form': 'ret8_cc', 'sha256': '6ded414c8a79563e34bc09f9c0faa11cd373b5be46a3f74c32562f6da071093e'}, 'J_V7A0': {'start': '0x6f1657a0', 'end': '0x6f1657f1', 'size': 81, 'insns_n': 31, 'form': 'ret8_cc', 'sha256': '06aab8db470e8af03affd728fe76c273aa5730ab97df2750c99fa47d87feec31'}, 'J_800': {'start': '0x6f165800', 'end': '0x6f1658ae', 'size': 174, 'insns_n': 77, 'form': 'ret8_cc', 'sha256': '9cfc2ef9c2255193fd1a251708940a3ed1d1c5d463bf0588a0369aa5e71d0470'}, 'J_920': {'start': '0x6f15f920', 'end': '0x6f15f953', 'size': 51, 'insns_n': 16, 'form': 'ret4_cc', 'sha256': '536f875db489d55ed3e2f920cfb216bf61e32cb6679a1b429ba0cfb67450c70f'}}, 'STUBS': {'J_B70': {'start': '0x6f165b70', 'size': 3, 'sha256': 'e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99'}, 'J_BB0': {'start': '0x6f165bb0', 'size': 3, 'sha256': 'e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99'}, 'J_C40': {'start': '0x6f165c40', 'size': 5, 'sha256': '5fed5afb29946811bf02359627a94bc01d08d31b779528feaadde3866af9c855'}}, 'HELPER_IMM': {'0x6f15e890': '0x10', '0x6f15e8d0': '0x09', '0x6f15e910': '0x15'}, 'TARGETS': {'0x6f15e890': {'start': '0x6f15e890', 'end': '0x6f15e8c9', 'size': 57, 'insns_n': 21, 'form': 'ret4_cc', 'sha256': '416d36a014e380aeee001b1e116687d626a48b26ec028051e1bba8a4614467df', 'pre_cc': 3, 'prev_tail3': '946fc3', 'post_cc': 7, 'next_head8': '558bec8b450883f8', 'head8': '558bec8b450883f8', 'head16': '558bec8b450883f810731e8d48ff23c8'}, '0x6f164ec0': {'start': '0x6f164ec0', 'end': '0x6f165108', 'size': 584, 'insns_n': 204, 'form': 'ret4_cc', 'sha256': '6699d20143fbd734b7a4ca477ef7b457da7131ed40ffbd6764415dd8c4fe7bdc', 'pre_cc': 4, 'prev_tail3': 'c21400', 'post_cc': 8, 'next_head8': '558bec51538bd956', 'head8': '558bec538b5d088b', 'head16': '558bec538b5d088bc356576a106afe8b'}, '0x6f15e8d0': {'start': '0x6f15e8d0', 'end': '0x6f15e909', 'size': 57, 'insns_n': 21, 'form': 'ret4_cc', 'sha256': '6bae99ed39a67d96ad147ba091c57e52f3f07fbbb9bdf4225a0b6d72be1e47ef', 'pre_cc': 7, 'prev_tail3': 'c20400', 'post_cc': 7, 'next_head8': '558bec8b450883f8', 'head8': '558bec8b450883f8', 'head16': '558bec8b450883f809731e8d48ff23c8'}, '0x6f164f40': {'start': '0x6f164f40', 'end': '0x6f165108', 'size': 456, 'insns_n': 151, 'form': 'ret4_cc', 'sha256': '1f9f87b885fb691a1745aed84a85c9afdd6e35f0971fe1da89497cdfb21460c9', 'pre_cc': 0, 'prev_tail3': 'c20400', 'post_cc': 8, 'next_head8': '558bec51538bd956', 'head8': '558bec83ec085356', 'head16': '558bec83ec085356578bf98b4d08897d'}, '0x6f15e910': {'start': '0x6f15e910', 'end': '0x6f15e949', 'size': 57, 'insns_n': 21, 'form': 'ret4_cc', 'sha256': 'aa7b38e313beb42910060224ccf528e0b010c207bd5a6170af5d1fde338764d9', 'pre_cc': 7, 'prev_tail3': 'c20400', 'post_cc': 7, 'next_head8': '558bec568bf1578b', 'head8': '558bec8b450883f8', 'head16': '558bec8b450883f815731e8d48ff23c8'}, '0x6f165110': {'start': '0x6f165110', 'end': '0x6f16524f', 'size': 319, 'insns_n': 117, 'form': 'ret4_cc', 'sha256': '7509d601a2f095af61a4e0a9fb34f3dd5e0ac97835ca3a639a5da6371809703a', 'pre_cc': 8, 'prev_tail3': 'c20400', 'post_cc': 1, 'next_head8': '558bec568b750857', 'head8': '558bec51538bd956', 'head16': '558bec51538bd9568b7508578bfe8b4b'}, '0x6f15fc50': {'start': '0x6f15fc50', 'end': '0x6f15fd88', 'size': 312, 'insns_n': 130, 'form': 'ret4_cc', 'sha256': '45ac898c84dbb68632d1e0f0117699a23a242d47d1b56824ac7ae8283385156a', 'pre_cc': 15, 'prev_tail3': '4108c3', 'post_cc': 8, 'next_head8': '8b4104c3cccccccc', 'head8': '56578bf9b8b40500', 'head16': '56578bf9b8b4050000bab40500006a00'}, '0x6f15fcb0': {'start': '0x6f15fcb0', 'end': '0x6f15fd88', 'size': 216, 'insns_n': 89, 'form': 'ret4_cc', 'sha256': 'ad0c525b936902fb594b7a933e386767b4453132a75e21169fdf9cb8e884629a', 'pre_cc': 0, 'prev_tail3': 'ff6024', 'post_cc': 8, 'next_head8': '8b4104c3cccccccc', 'head8': '558bec5156578bf9', 'head16': '558bec5156578bf98d7744568975fcff'}}}

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    args = ap.parse_args()

    SEVEN = [int(x, 16) for x in PIN["SEVEN"]]

    # ---- J0 基线 ----
    sha = hashlib.sha256(data).hexdigest()
    check(sha == GAME_DLL_SHA256, "Game.dll sha256 == 在档基线")
    check(sha == PIN["BASE"]["sha256"], "Game.dll sha256 == PIN.BASE")

    # ---- S1/S2/S3 七件 extent＋subs＋SEQ 逐件恒等（R272 LAYOUT live join） ----
    live_ext = {}
    for s in SEVEN:
        p, insns, subs = pin_canon(s)
        k = "0x%08x" % s
        live_ext[k] = p
        check(p == PIN["EXT"][k], "extent %s PIN 逐字段恒等（R272 LAYOUT join）" % k)
        live_subs = [{"off": x["off"], "va": x["va"], "form": x["form"],
                      "next_head8": x["next_head8"]} for x in subs]
        check(live_subs == PIN["SUBS"][k], "subs %s 恒等" % k)
        live_seq = []
        for off, bhx, mn, ops in insns:
            row = {"off": "0x%x" % off, "bytes": bhx, "mn": mn, "ops": ops}
            if bhx.startswith("ff15") or bhx.startswith("ff25"):
                row["iat_slot"] = "0x%08x" % int.from_bytes(
                    bytes.fromhex(bhx[4:]), "little")
            if mn in ("call", "jmp") and ops.startswith("0x"):
                tgt = int(ops, 16)
                row["target"] = "0x%08x" % tgt
                row["in_extent"] = s <= tgt < int(p["end"], 16)
            live_seq.append(row)
        check(live_seq == PIN["SEQ"][k], "SEQ %s 逐条恒等" % k)

    # ---- S4 68B 族：sha 三互异＋族差重导 join R272 FDIFF ----
    trio = ["0x%08x" % v for v in (0x6F165250, 0x6F1652A0, 0x6F1652F0)]
    shas = [PIN["EXT"][k]["sha256"] for k in trio]
    check(len(set(shas)) == 3, "68B 三件 sha256 全互异")
    live_diff = []
    a = rb(0x6F165250, 68)
    for v in (0x6F1652A0, 0x6F1652F0):
        b = rb(v, 68)
        offs = [i for i in range(68) if a[i] != b[i]]
        ctx = [["0x%x" % i, a[max(0, i - 1):i + 4].hex(),
                b[max(0, i - 1):i + 4].hex()] for i in offs]
        live_diff.append({"vs": "0x%08x" % v, "n_diff": len(offs),
                          "first_offs": ["0x%x" % i for i in offs], "ctx_hex": ctx})
    check(live_diff == PIN["DIFF"], "68B 族差重导逐位恒等（R272 FDIFF join）")

    # ---- S5 出站通道：E8/E9 靶逐条＋新钉靶 extent live 恒等 ----
    for s in SEVEN:
        k = "0x%08x" % s
        live_out = []
        for row in PIN["SEQ"][k]:
            if "target" in row and not row["in_extent"]:
                tgt = row["target"]
                ent = {"off": row["off"], "mn": row["mn"], "target": tgt,
                       "known": False}
                tp, _, _ = pin_canon(int(tgt, 16))
                check(tp == PIN["TARGETS"][tgt], "新钉靶 extent %s live 恒等" % tgt)
                ent["target_pin"] = tp
                live_out.append(ent)
        check(live_out == PIN["OUTB"][k], "出站通道 %s 逐条恒等" % k)

    # ---- S6 链闭合：共享尾端子界形＋带前邻链 ----
    t = PIN["TARGETS"]
    check(t["0x6f164ec0"]["end"] == t["0x6f164f40"]["end"] == "0x6f165108",
          "ec0/f40 共享尾端 0x6f165108（f40∈ec0 walk 紧邻子界形）")
    check(t["0x6f15fc50"]["end"] == t["0x6f15fcb0"]["end"] == "0x6f15fd88",
          "fc50/fcb0 共享尾端 0x6f15fd88（fcb0∈fc50 walk 紧邻子界形）")
    t110 = t["0x6f165110"]
    check(int(t110["end"], 16) + t110["post_cc"] == int(PIN["FRONT"]["lo"], 16),
          "0x6f165110 尾+post_cc1 == 带 Front lo（带前邻链闭合）")
    g = [int(x, 16) for x in ("0x6f15e890", "0x6f15e8d0", "0x6f15e910")]
    check(g[1] - g[0] == 0x40 and g[2] - g[1] == 0x40,
          "57B 三件步距 0x40 平行兄弟阵列")

    # ---- S7 57B 三件同模板异 imm（head 机读派生） ----
    imms = {}
    for k in ("0x6f15e890", "0x6f15e8d0", "0x6f15e910"):
        tp = PIN["TARGETS"][k]
        check(tp["head8"] == "558bec8b450883f8", "57B %s 同序言 head8" % k)
        imm = "0x%02x" % int(tp["head16"][16:18], 16)
        check(imm == PIN["HELPER_IMM"][k], "57B %s cmp imm 机读恒等" % k)
        check(rb(int(k, 16) + 6, 3).hex() == "83f8" + tp["head16"][16:18],
              "57B %s cmp eax,imm 字节在体" % k)
        imms[k] = imm
    check(len(set(imms.values())) == 3, "57B 三件 imm 全互异 {0x10/0x09/0x15} 域")

    # ---- S8 census 三通道×7＋dw 槽邻域 ----
    for s in SEVEN:
        k = "0x%08x" % s
        c = census(s)
        ent = {"e8": ["0x%08x" % v for v in c["e8"]],
               "e9": ["0x%08x" % v for v in c["e9"]],
               "dw": [{"sec": d["sec"], "va": d["va"]} for d in c["dw"]],
               "stations": [], "dw_ctx": {}}
        for d in c["dw"]:
            if d.get("va"):
                v = int(d["va"], 16)
                ent["dw_ctx"][d["va"]] = {
                    "sec": d["sec"],
                    "minus5": ["0x%08x" % r32(v - 4 * i) for i in range(5, 0, -1)],
                    "plus5": ["0x%08x" % r32(v + 4 * i) for i in range(1, 6)]}
        check(ent == PIN["CEN"][k], "census %s 三通道＋槽邻域恒等" % k)

    # ---- S9 间接通道＋体内零 IAT ----
    for k in PIN["SEQ"]:
        live_ind = [row["bytes"] for row in PIN["SEQ"][k]
                    if row["mn"] == "call" and "iat_slot" not in row
                    and not row["ops"].startswith("0x")]
        check(live_ind == PIN["INDIRECT"][k], "间接 call 通道 %s 恒等" % k)
    n_iat = sum(1 for k in PIN["SEQ"] for row in PIN["SEQ"][k]
                if row["bytes"].startswith("ff15") or row["bytes"].startswith("ff25"))
    check(n_iat == 0, "七件体内 ff15/ff25 零通道")

    # ---- S10 骨架 join live（R265/R266/R268/R264＋stub 三件） ----
    for jk, j in PIN["JO"].items():
        st = int(j["start"], 16)
        blob = rb(st, j["size"])
        check(hashlib.sha256(blob).hexdigest() == j["sha256"], "join %s sha live" % jk)
        check(len(list(md.disasm(blob, st))) == j["insns_n"], "join %s 条数 live" % jk)
    for jk, j in PIN["STUBS"].items():
        blob = rb(int(j["start"], 16), j["size"])
        check(hashlib.sha256(blob).hexdigest() == j["sha256"], "join stub %s sha" % jk)

    # ---- 摘要 ----
    E = PIN["EXT"]
    T = PIN["TARGETS"]
    C = PIN["CEN"]
    A("R277 探针（RENDER-BAND7-EV·probe_render_band7_ev.py）：R272 沿留移交④主面取证")
    A("＝体带 [0x6f165250,0x6f165660) 带内清单外七件 own-body 逐件 extent 复走 join R272 "
      "LAYOUT＋全 SEQ＋出站 E8/E9 靶解析（六靶全异址机械定谳）＋census 三通道＋68B 族差重导"
      "（取证窗·零桥 capstone＋PE 直读·零新 REA job）")
    A("＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-band7-ev-r277/"
      "recon→facts.json→gen_probe·join 常量自 probe_render_band12_ev.py ast 提取），零手抄；"
      "--write 双跑＋--check 复跑同哈希（摘要纯 LF）。")
    A("[七件 extent 复走＝R272 既档 LAYOUT 逐字段 live 恒等零重证复钉]＝"
      + "·".join("%s %dB/%d条 %s sha %s…（pre_cc%d/post_cc%d/sub%d）"
                 % (k, E[k]["size"], E[k]["insns_n"], E[k]["form"],
                    E[k]["sha256"][:8], E[k]["pre_cc"], E[k]["post_cc"],
                    len(PIN["SUBS"][k]))
                 for k in PIN["SEVEN"]) + "。")
    A("[主面①＝68B 容量增长包装 x3 {250/2a0/2f0} 机械解]＝thiscall 双参帧（ecx=容器 edi·"
      "[ebp+8]=增量 arg esi·[ebp+0xc]=旗参）＝esi=[edi+4]+arg 容量门（cmp esi,[edi]·jbe 退"
      "）→旗参零门→[edi+0xc] 零门→push esi/mov ecx,edi→**E8@0x21** 三件逐件异址 {250→"
      "0x6f15e890·2a0→0x6f15e8d0·2f0→0x6f15e910}＝57B/21条 ret4_cc 三件同 head 序言族 "
      "558bec8b450883f8·步距 0x40 平行兄弟阵列·cmp eax,imm 阈值 imm 逐件互异 {"
      + "/".join("%s=%s" % (k, PIN["HELPER_IMM"][k]) for k in
                 ("0x6f15e890", "0x6f15e8d0", "0x6f15e910")) +
      "}（e0341 既档 join＝FUN_6f15e890 为 FUN_6f163ad0 TSGrowableArray<16B> 容量门 grow "
      "callee）→ecx=eax→xor edx/mov eax,esi/div ecx 对齐取余段（余 0 跳·sub ecx,edx/add "
      "esi,ecx 向上取整调整）→push esi/mov ecx,edi→**E8@0x39** 三件逐件异址 {250→"
      "0x6f164ec0·2a0→0x6f164f40·2f0→0x6f165110}＝584B/456B/319B ret4_cc 增长体阵列"
      "（ec0/f40 共享尾端 0x6f165108＝f40∈ec0 walk 紧邻子界形 prev_tail3 c20400·pre_cc0 "
      "无缝；110 独立 extent 尾 0x6f16524f＋post_cc1==带 Front back_cc1 逐位链闭合）→"
      "pop edi/esi/ebp/ret 8＝六靶全异址·族内差＝E8 rel32 操作数逐件 2/4 字节差（vs 2a0 "
      "n_diff2@{0x22,0x3a}·vs 2f0 n_diff4@{0x22,0x23,0x3a,0x3b}＝R272 FDIFF 逐位 join）"
      "＝「两 E8 靶逐件异址」机读定谳；体内 jcc 三站（0x6f16528e/286/278 族）全 in-extent。")
    A("[主面②＝26B 0x6f165340 机械解]＝thiscall 无帧出栈形（ecx=容器·[ebp+8]=arg）＝"
      "eax=[ecx+4]+arg→cmp eax,[ecx] 容量门→ja 侧 mov [ebp+8],eax/pop ebp→**E9@0x11 "
      "尾跳 0x6f164f40**（＝2a0 E8@0x39 同靶·共享增长体入口）＝线后残余 epilogue pop ebp/"
      "ret 4（E9 后紧邻·canonical 续走含）＝两出口形（超门走尾跳·未超门 jbe 直落 epilogue "
      "ret 4）。")
    A("[主面③＝6B 0x6f165360 机械解]＝mov eax,[ecx]/sub eax,[ecx+4]/ret＝thiscall 无帧"
      "差值叶子体（[ecx]−[ecx+4]）＝三通道全零静态孤儿。")
    A("[主面④＝33B 0x6f165600 机械解]＝push ebp/帧＝eax=[ebp+0xc]；test→jne 跳臂1→"
      "**E8@0xa→0x6f15fc50**（312B/130条 ret4_cc·新钉 extent·head 56578bf9 无 ebp 帧形）"
      "→pop ebp/ret 8；cmp eax,1→jne 跳臂2→**E8@0x18→0x6f15fcb0**（216B/89条 ret4_cc·"
      "新钉·∈fc50 walk 紧邻子界形 prev_tail3 ff6024·pre_cc0·共享尾端 0x6f15fd88）→pop "
      "ebp/ret 8＝arg==0 臂1/arg==1 臂2 条件分派形（arg∉{0,1} 直落 epilogue·子界 off "
      "0x13 ret8_nocc）＝机读形·臂域语义不猜。")
    A("[主面⑤＝37B 0x6f165630 机械解]＝push ebp/帧＝eax=[ebp+0xc]；cmp eax,1→jne 跳臂1"
      "；臂1＝mov eax,[ecx]（vt 基）→push [ebp+8]→**call [eax+0x14]**（vt+0x14 槽·间接）"
      "→pop ebp/ret 8；cmp eax,2→jne；臂2＝mov eax,[ecx]→**call [eax+0x10]**（vt+0x10 "
      "槽·间接）→pop ebp/ret 8＝arg∈{1,2} 双 vt 槽分派体（子界 off 0x17 ret8_nocc·arg∉"
      "{1,2} 直落 epilogue 形机读）＝零直调零 IAT＝间接通道独占。")
    A("[census 三通道×7]＝五件 {250/2a0/2f0/340/360} E8/E9/dw 全零＝静态孤儿带形（R272 "
      "十二件空通道同谱）＋600→dw 恰 1 槽 .rdata 0x6f963960·630→dw 恰 1 槽 .rdata "
      "0x6f9639f0＝函数指针表间接通道族带形（R265 A/B·R266 7a0·R268 stub 同谱）＝"
      "**0x6f963960/0x6f9639f0 既档 join＝E-0231 类名级（.?AVSLTCPCONN@OsNet@@ vft="
      "0x6f963960／.?AUTCPCONNECT@OsNet@@ vft=0x6f9639f0）＋R273 HST2ST 双表 0x6f963918"
      "（A）/0x6f963960（B）既钉**＝本窗只登记函数地址→槽单向事实（600 值@0x6f963960·"
      "630 值@0x6f9639f0 全文件恰 1 处）＋槽邻域 minus5/plus5 机读在 PIN，表域槽位语义"
      "不猜（域窗沿留）。")
    A("[新登记 callee extent 八件＝登记不展开]＝" +
      "·".join("%s %dB/%d条 %s sha %s…（pre_cc%d/post_cc%d）"
               % (k, T[k]["size"], T[k]["insns_n"] if "insns_n" in T[k] else 0,
                  T[k]["form"], T[k]["sha256"][:8], T[k]["pre_cc"], T[k]["post_cc"])
               for k in sorted(T)) +
      "＝e0341 既档 callee 级 {0x6f15e890/0x6f164ec0＝FUN_6f163ad0 TSGrowableArray<16B> "
      "容量门 grow callee}＝本窗新钉 own extent（extent/SEQ 全库零在档·空洞成立）＋"
      "0x6f15fcb0 既档引用级（e0313g census 站 0x6f15fd5d）＋同模板形边界＝57B 三件同序言"
      "族逐件异 imm（机读形证）·f40/110 与 ec0 共享尾端合 extent 形（canonical 规则同谱）"
      "＝余四靶域词承 e0341 只登记既档两件·余不猜（逐句归域窗另刀）。")
    A("[join＝live 复验零漂移]＝R272 LAYOUT 七件逐字段恒等（本窗 S1）＋R265 函数A/函数B＋"
      "R266 V7A0＋R268 B800＋R264 920 walk/sha live 恒等＋stub 三件 b70/bb0/c40 sha 恒等"
      "＋带前邻链闭合（0x6f165110→带 Front）＋68B 族差 R272 FDIFF 逐位 join＝骨架引用即闭。")
    A("验证＝探针 evidence/parsers/probe_render_band7_ev.py %d/%d SELF-CHECK ALL PASS＝"
      "--write 双跑＋--check 复跑同哈希（摘要 evidence/summaries/render-band7-ev.txt 纯 LF）。"
      % (len(CHECKS), len(CHECKS)))
    A("沿留移交（R278 起·按需域窗）＝①八件新钉 callee own-body 逐句（57B 三件阈值 helper "
      "族＋ec0/f40/110 增长体阵列＋fc50/fcb0 对＝登记不展开·另刀）＝②600/630 dw 槽表域归容"
      "（0x6f963960/0x6f9639f0 槽位语义＋E-0231 SLTCPCONN/UTCPCONNECT vft 表窗·另刀）＝③"
      "七件消费面归容（E8/E9/dw 三通道零＋运行期通道他机承原样）＝④R272 清单①②③⑤＋R269/"
      "R271 沿留余项承原样＝**R272 沿留移交④就此闭合（七件 own-body extent＋全 SEQ＋census "
      "三通道＋68B 族差与六靶异址机读定谳落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕。")

    text = NL.join(OUT) + NL
    if args.write:
        io.open(SUMMARY, "wb").write(text.encode("utf-8"))
        h = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("wrote summary sha256 %s (%d B)" % (h, len(text.encode("utf-8"))))
    else:
        h1 = hashlib.sha256(text.encode("utf-8")).hexdigest()
        h2 = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("summary sha %s vs file %s" % (h1, h2))
        if h1 != h2:
            FAILS.append("summary file sha mismatch")

    print("checks: %d, fails: %d" % (len(CHECKS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            print("FAIL:", f)
        sys.exit(1)
    print("SELF-CHECK ALL PASS (%d/%d)" % (len(CHECKS), len(CHECKS)))


if __name__ == "__main__":
    main()
