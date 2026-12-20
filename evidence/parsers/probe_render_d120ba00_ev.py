# -*- coding: utf-8 -*-
# R289 探针（RENDER-D120BA00-EV·probe_render_d120ba00_ev.py）：R288 节沿留移交①兑现
# ＝两宿主 own-body 逐句深面（extent/SEQ 复走 join R288 PIN 零漂移＋逐句机械解
#   〔d120＝块本体卸挂＋b800 排空＋条件 typed-free 体〔tag 0x6f950b70 第二参 -1＝R282
#   d090/d0f0 同 tag 家族 join〕／ba00＝块头链卸挂前置段＋尾跳复用组合体 jmp b800〕
#   ＋两宿主自身 census 三通道全零＝静态孤儿对机读负证）
#   （取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自机械读数注入（builder .local/render-d120ba00-ev-r289/
#   recon.py→facts.json→gen_probe.py·join 常量自 probe_render_b800host_ev.py ast 提取），
#   零手抄；--write 双跑＋--check 复跑同哈希。
import argparse
import hashlib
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-d120ba00-ev.txt")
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


def body_walk_canon(start, cap=8000):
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
            if rb(nxt, 1) == bytes([0xCC]):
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
    return {
        "start": "0x%08x" % start, "end": "0x%08x" % end, "size": size,
        "insns_n": len(insns), "form": form,
        "sha256": hashlib.sha256(blob).hexdigest(),
        "pre_cc": pre_cc, "prev_tail3": rb(start - 3, 3).hex(),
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


PIN = {'BASE': {'sha256': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}, 'JOIN_R288': {'hosts': {'0x6f15d15c': {'true_head': '0x6f15d120', 'ext': {'start': '0x6f15d120', 'end': '0x6f15d182', 'size': 98, 'insns_n': 38, 'form': 'ret4_cc', 'sha256': 'f1d05adbcad900485df6a275e302bf2dbad680f039429157a561cdef4d6e39ff', 'pre_cc': 5, 'prev_tail3': 'cccccc', 'post_cc': 14, 'next_head8': '558bec568bf1e8b5', 'head8': '558bec568bf1578b', 'head16': '558bec568bf1578b7e1085ff742c8b4e'}, 'b800_call_rows': [{'off': '0x3c', 'va': '0x6f15d15c', 'bytes': 'e89fe6ffff', 'm': 'call', 'ops': '0x6f15b800'}]}, '0x6f15ba3d': {'true_head': '0x6f15ba00', 'ext': {'start': '0x6f15ba00', 'end': '0x6f15ba42', 'size': 66, 'insns_n': 26, 'form': 'cc_wall', 'sha256': '621729933c11a8d5d503dcfa5d7dcb011d005d5012b11aab63a788fbdd386b59', 'pre_cc': 1, 'prev_tail3': '5bc3cc', 'post_cc': 14, 'next_head8': '558bec6aff6806a5', 'head8': '538bd9578b7b1085', 'head16': '538bd9578b7b1085ff742e568b731485'}, 'b800_call_rows': [{'off': '0x3d', 'va': '0x6f15ba3d', 'bytes': 'e9befdffff', 'm': 'jmp', 'ops': '0x6f15b800'}]}}, 'seq': {'0x6f15d15c': [{'off': '0x0', 'va': '0x6f15d120', 'bytes': '55', 'm': 'push', 'ops': 'ebp'}, {'off': '0x1', 'va': '0x6f15d121', 'bytes': '8bec', 'm': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'va': '0x6f15d123', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x4', 'va': '0x6f15d124', 'bytes': '8bf1', 'm': 'mov', 'ops': 'esi, ecx'}, {'off': '0x6', 'va': '0x6f15d126', 'bytes': '57', 'm': 'push', 'ops': 'edi'}, {'off': '0x7', 'va': '0x6f15d127', 'bytes': '8b7e10', 'm': 'mov', 'ops': 'edi, dword ptr [esi + 0x10]'}, {'off': '0xa', 'va': '0x6f15d12a', 'bytes': '85ff', 'm': 'test', 'ops': 'edi, edi'}, {'off': '0xc', 'va': '0x6f15d12c', 'bytes': '742c', 'm': 'je', 'ops': '0x6f15d15a'}, {'off': '0xe', 'va': '0x6f15d12e', 'bytes': '8b4e14', 'm': 'mov', 'ops': 'ecx, dword ptr [esi + 0x14]'}, {'off': '0x11', 'va': '0x6f15d131', 'bytes': '85c9', 'm': 'test', 'ops': 'ecx, ecx'}, {'off': '0x13', 'va': '0x6f15d133', 'bytes': '7f04', 'm': 'jg', 'ops': '0x6f15d139'}, {'off': '0x15', 'va': '0x6f15d135', 'bytes': 'f7d1', 'm': 'not', 'ops': 'ecx'}, {'off': '0x17', 'va': '0x6f15d137', 'bytes': 'eb08', 'm': 'jmp', 'ops': '0x6f15d141'}, {'off': '0x19', 'va': '0x6f15d139', 'bytes': '8d4610', 'm': 'lea', 'ops': 'eax, [esi + 0x10]'}, {'off': '0x1c', 'va': '0x6f15d13c', 'bytes': '2b4704', 'm': 'sub', 'ops': 'eax, dword ptr [edi + 4]'}, {'off': '0x1f', 'va': '0x6f15d13f', 'bytes': '03c8', 'm': 'add', 'ops': 'ecx, eax'}, {'off': '0x21', 'va': '0x6f15d141', 'bytes': '8939', 'm': 'mov', 'ops': 'dword ptr [ecx], edi'}, {'off': '0x23', 'va': '0x6f15d143', 'bytes': '8b4e10', 'm': 'mov', 'ops': 'ecx, dword ptr [esi + 0x10]'}, {'off': '0x26', 'va': '0x6f15d146', 'bytes': '8b4614', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 0x14]'}, {'off': '0x29', 'va': '0x6f15d149', 'bytes': '894104', 'm': 'mov', 'ops': 'dword ptr [ecx + 4], eax'}, {'off': '0x2c', 'va': '0x6f15d14c', 'bytes': 'c7461000000000', 'm': 'mov', 'ops': 'dword ptr [esi + 0x10], 0'}, {'off': '0x33', 'va': '0x6f15d153', 'bytes': 'c7461400000000', 'm': 'mov', 'ops': 'dword ptr [esi + 0x14], 0'}, {'off': '0x3a', 'va': '0x6f15d15a', 'bytes': '8bce', 'm': 'mov', 'ops': 'ecx, esi'}, {'off': '0x3c', 'va': '0x6f15d15c', 'bytes': 'e89fe6ffff', 'm': 'call', 'ops': '0x6f15b800'}, {'off': '0x41', 'va': '0x6f15d161', 'bytes': 'f6450801', 'm': 'test', 'ops': 'byte ptr [ebp + 8], 1'}, {'off': '0x45', 'va': '0x6f15d165', 'bytes': '7413', 'm': 'je', 'ops': '0x6f15d17a'}, {'off': '0x47', 'va': '0x6f15d167', 'bytes': '85f6', 'm': 'test', 'ops': 'esi, esi'}, {'off': '0x49', 'va': '0x6f15d169', 'bytes': '740f', 'm': 'je', 'ops': '0x6f15d17a'}, {'off': '0x4b', 'va': '0x6f15d16b', 'bytes': '6a00', 'm': 'push', 'ops': '0'}, {'off': '0x4d', 'va': '0x6f15d16d', 'bytes': '6aff', 'm': 'push', 'ops': '-1'}, {'off': '0x4f', 'va': '0x6f15d16f', 'bytes': '68700b956f', 'm': 'push', 'ops': '0x6f950b70'}, {'off': '0x54', 'va': '0x6f15d174', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x55', 'va': '0x6f15d175', 'bytes': 'e85434fcff', 'm': 'call', 'ops': '0x6f1205ce'}, {'off': '0x5a', 'va': '0x6f15d17a', 'bytes': '5f', 'm': 'pop', 'ops': 'edi'}, {'off': '0x5b', 'va': '0x6f15d17b', 'bytes': '8bc6', 'm': 'mov', 'ops': 'eax, esi'}, {'off': '0x5d', 'va': '0x6f15d17d', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x5e', 'va': '0x6f15d17e', 'bytes': '5d', 'm': 'pop', 'ops': 'ebp'}, {'off': '0x5f', 'va': '0x6f15d17f', 'bytes': 'c20400', 'm': 'ret', 'ops': '4'}], '0x6f15ba3d': [{'off': '0x0', 'va': '0x6f15ba00', 'bytes': '53', 'm': 'push', 'ops': 'ebx'}, {'off': '0x1', 'va': '0x6f15ba01', 'bytes': '8bd9', 'm': 'mov', 'ops': 'ebx, ecx'}, {'off': '0x3', 'va': '0x6f15ba03', 'bytes': '57', 'm': 'push', 'ops': 'edi'}, {'off': '0x4', 'va': '0x6f15ba04', 'bytes': '8b7b10', 'm': 'mov', 'ops': 'edi, dword ptr [ebx + 0x10]'}, {'off': '0x7', 'va': '0x6f15ba07', 'bytes': '85ff', 'm': 'test', 'ops': 'edi, edi'}, {'off': '0x9', 'va': '0x6f15ba09', 'bytes': '742e', 'm': 'je', 'ops': '0x6f15ba39'}, {'off': '0xb', 'va': '0x6f15ba0b', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0xc', 'va': '0x6f15ba0c', 'bytes': '8b7314', 'm': 'mov', 'ops': 'esi, dword ptr [ebx + 0x14]'}, {'off': '0xf', 'va': '0x6f15ba0f', 'bytes': '85f6', 'm': 'test', 'ops': 'esi, esi'}, {'off': '0x11', 'va': '0x6f15ba11', 'bytes': '7f04', 'm': 'jg', 'ops': '0x6f15ba17'}, {'off': '0x13', 'va': '0x6f15ba13', 'bytes': 'f7d6', 'm': 'not', 'ops': 'esi'}, {'off': '0x15', 'va': '0x6f15ba15', 'bytes': 'eb08', 'm': 'jmp', 'ops': '0x6f15ba1f'}, {'off': '0x17', 'va': '0x6f15ba17', 'bytes': '8d4310', 'm': 'lea', 'ops': 'eax, [ebx + 0x10]'}, {'off': '0x1a', 'va': '0x6f15ba1a', 'bytes': '2b4704', 'm': 'sub', 'ops': 'eax, dword ptr [edi + 4]'}, {'off': '0x1d', 'va': '0x6f15ba1d', 'bytes': '03f0', 'm': 'add', 'ops': 'esi, eax'}, {'off': '0x1f', 'va': '0x6f15ba1f', 'bytes': '893e', 'm': 'mov', 'ops': 'dword ptr [esi], edi'}, {'off': '0x21', 'va': '0x6f15ba21', 'bytes': '8b4b10', 'm': 'mov', 'ops': 'ecx, dword ptr [ebx + 0x10]'}, {'off': '0x24', 'va': '0x6f15ba24', 'bytes': '8b4314', 'm': 'mov', 'ops': 'eax, dword ptr [ebx + 0x14]'}, {'off': '0x27', 'va': '0x6f15ba27', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x28', 'va': '0x6f15ba28', 'bytes': '894104', 'm': 'mov', 'ops': 'dword ptr [ecx + 4], eax'}, {'off': '0x2b', 'va': '0x6f15ba2b', 'bytes': 'c7431000000000', 'm': 'mov', 'ops': 'dword ptr [ebx + 0x10], 0'}, {'off': '0x32', 'va': '0x6f15ba32', 'bytes': 'c7431400000000', 'm': 'mov', 'ops': 'dword ptr [ebx + 0x14], 0'}, {'off': '0x39', 'va': '0x6f15ba39', 'bytes': '5f', 'm': 'pop', 'ops': 'edi'}, {'off': '0x3a', 'va': '0x6f15ba3a', 'bytes': '8bcb', 'm': 'mov', 'ops': 'ecx, ebx'}, {'off': '0x3c', 'va': '0x6f15ba3c', 'bytes': '5b', 'm': 'pop', 'ops': 'ebx'}, {'off': '0x3d', 'va': '0x6f15ba3d', 'bytes': 'e9befdffff', 'm': 'jmp', 'ops': '0x6f15b800'}]}}, 'LIVE': {'0x6f15d15c': {'ext': {'start': '0x6f15d120', 'end': '0x6f15d182', 'size': 98, 'insns_n': 38, 'form': 'ret4_cc', 'sha256': 'f1d05adbcad900485df6a275e302bf2dbad680f039429157a561cdef4d6e39ff', 'pre_cc': 5, 'prev_tail3': 'cccccc', 'post_cc': 14, 'next_head8': '558bec568bf1e8b5', 'head8': '558bec568bf1578b', 'head16': '558bec568bf1578b7e1085ff742c8b4e'}, 'seq': [{'off': '0x0', 'va': '0x6f15d120', 'bytes': '55', 'm': 'push', 'ops': 'ebp'}, {'off': '0x1', 'va': '0x6f15d121', 'bytes': '8bec', 'm': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'va': '0x6f15d123', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x4', 'va': '0x6f15d124', 'bytes': '8bf1', 'm': 'mov', 'ops': 'esi, ecx'}, {'off': '0x6', 'va': '0x6f15d126', 'bytes': '57', 'm': 'push', 'ops': 'edi'}, {'off': '0x7', 'va': '0x6f15d127', 'bytes': '8b7e10', 'm': 'mov', 'ops': 'edi, dword ptr [esi + 0x10]'}, {'off': '0xa', 'va': '0x6f15d12a', 'bytes': '85ff', 'm': 'test', 'ops': 'edi, edi'}, {'off': '0xc', 'va': '0x6f15d12c', 'bytes': '742c', 'm': 'je', 'ops': '0x6f15d15a'}, {'off': '0xe', 'va': '0x6f15d12e', 'bytes': '8b4e14', 'm': 'mov', 'ops': 'ecx, dword ptr [esi + 0x14]'}, {'off': '0x11', 'va': '0x6f15d131', 'bytes': '85c9', 'm': 'test', 'ops': 'ecx, ecx'}, {'off': '0x13', 'va': '0x6f15d133', 'bytes': '7f04', 'm': 'jg', 'ops': '0x6f15d139'}, {'off': '0x15', 'va': '0x6f15d135', 'bytes': 'f7d1', 'm': 'not', 'ops': 'ecx'}, {'off': '0x17', 'va': '0x6f15d137', 'bytes': 'eb08', 'm': 'jmp', 'ops': '0x6f15d141'}, {'off': '0x19', 'va': '0x6f15d139', 'bytes': '8d4610', 'm': 'lea', 'ops': 'eax, [esi + 0x10]'}, {'off': '0x1c', 'va': '0x6f15d13c', 'bytes': '2b4704', 'm': 'sub', 'ops': 'eax, dword ptr [edi + 4]'}, {'off': '0x1f', 'va': '0x6f15d13f', 'bytes': '03c8', 'm': 'add', 'ops': 'ecx, eax'}, {'off': '0x21', 'va': '0x6f15d141', 'bytes': '8939', 'm': 'mov', 'ops': 'dword ptr [ecx], edi'}, {'off': '0x23', 'va': '0x6f15d143', 'bytes': '8b4e10', 'm': 'mov', 'ops': 'ecx, dword ptr [esi + 0x10]'}, {'off': '0x26', 'va': '0x6f15d146', 'bytes': '8b4614', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 0x14]'}, {'off': '0x29', 'va': '0x6f15d149', 'bytes': '894104', 'm': 'mov', 'ops': 'dword ptr [ecx + 4], eax'}, {'off': '0x2c', 'va': '0x6f15d14c', 'bytes': 'c7461000000000', 'm': 'mov', 'ops': 'dword ptr [esi + 0x10], 0'}, {'off': '0x33', 'va': '0x6f15d153', 'bytes': 'c7461400000000', 'm': 'mov', 'ops': 'dword ptr [esi + 0x14], 0'}, {'off': '0x3a', 'va': '0x6f15d15a', 'bytes': '8bce', 'm': 'mov', 'ops': 'ecx, esi'}, {'off': '0x3c', 'va': '0x6f15d15c', 'bytes': 'e89fe6ffff', 'm': 'call', 'ops': '0x6f15b800'}, {'off': '0x41', 'va': '0x6f15d161', 'bytes': 'f6450801', 'm': 'test', 'ops': 'byte ptr [ebp + 8], 1'}, {'off': '0x45', 'va': '0x6f15d165', 'bytes': '7413', 'm': 'je', 'ops': '0x6f15d17a'}, {'off': '0x47', 'va': '0x6f15d167', 'bytes': '85f6', 'm': 'test', 'ops': 'esi, esi'}, {'off': '0x49', 'va': '0x6f15d169', 'bytes': '740f', 'm': 'je', 'ops': '0x6f15d17a'}, {'off': '0x4b', 'va': '0x6f15d16b', 'bytes': '6a00', 'm': 'push', 'ops': '0'}, {'off': '0x4d', 'va': '0x6f15d16d', 'bytes': '6aff', 'm': 'push', 'ops': '-1'}, {'off': '0x4f', 'va': '0x6f15d16f', 'bytes': '68700b956f', 'm': 'push', 'ops': '0x6f950b70'}, {'off': '0x54', 'va': '0x6f15d174', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x55', 'va': '0x6f15d175', 'bytes': 'e85434fcff', 'm': 'call', 'ops': '0x6f1205ce'}, {'off': '0x5a', 'va': '0x6f15d17a', 'bytes': '5f', 'm': 'pop', 'ops': 'edi'}, {'off': '0x5b', 'va': '0x6f15d17b', 'bytes': '8bc6', 'm': 'mov', 'ops': 'eax, esi'}, {'off': '0x5d', 'va': '0x6f15d17d', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x5e', 'va': '0x6f15d17e', 'bytes': '5d', 'm': 'pop', 'ops': 'ebp'}, {'off': '0x5f', 'va': '0x6f15d17f', 'bytes': 'c20400', 'm': 'ret', 'ops': '4'}], 'cen': {'e8': [], 'e9': [], 'dw': []}}, '0x6f15ba3d': {'ext': {'start': '0x6f15ba00', 'end': '0x6f15ba42', 'size': 66, 'insns_n': 26, 'form': 'cc_wall', 'sha256': '621729933c11a8d5d503dcfa5d7dcb011d005d5012b11aab63a788fbdd386b59', 'pre_cc': 1, 'prev_tail3': '5bc3cc', 'post_cc': 14, 'next_head8': '558bec6aff6806a5', 'head8': '538bd9578b7b1085', 'head16': '538bd9578b7b1085ff742e568b731485'}, 'seq': [{'off': '0x0', 'va': '0x6f15ba00', 'bytes': '53', 'm': 'push', 'ops': 'ebx'}, {'off': '0x1', 'va': '0x6f15ba01', 'bytes': '8bd9', 'm': 'mov', 'ops': 'ebx, ecx'}, {'off': '0x3', 'va': '0x6f15ba03', 'bytes': '57', 'm': 'push', 'ops': 'edi'}, {'off': '0x4', 'va': '0x6f15ba04', 'bytes': '8b7b10', 'm': 'mov', 'ops': 'edi, dword ptr [ebx + 0x10]'}, {'off': '0x7', 'va': '0x6f15ba07', 'bytes': '85ff', 'm': 'test', 'ops': 'edi, edi'}, {'off': '0x9', 'va': '0x6f15ba09', 'bytes': '742e', 'm': 'je', 'ops': '0x6f15ba39'}, {'off': '0xb', 'va': '0x6f15ba0b', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0xc', 'va': '0x6f15ba0c', 'bytes': '8b7314', 'm': 'mov', 'ops': 'esi, dword ptr [ebx + 0x14]'}, {'off': '0xf', 'va': '0x6f15ba0f', 'bytes': '85f6', 'm': 'test', 'ops': 'esi, esi'}, {'off': '0x11', 'va': '0x6f15ba11', 'bytes': '7f04', 'm': 'jg', 'ops': '0x6f15ba17'}, {'off': '0x13', 'va': '0x6f15ba13', 'bytes': 'f7d6', 'm': 'not', 'ops': 'esi'}, {'off': '0x15', 'va': '0x6f15ba15', 'bytes': 'eb08', 'm': 'jmp', 'ops': '0x6f15ba1f'}, {'off': '0x17', 'va': '0x6f15ba17', 'bytes': '8d4310', 'm': 'lea', 'ops': 'eax, [ebx + 0x10]'}, {'off': '0x1a', 'va': '0x6f15ba1a', 'bytes': '2b4704', 'm': 'sub', 'ops': 'eax, dword ptr [edi + 4]'}, {'off': '0x1d', 'va': '0x6f15ba1d', 'bytes': '03f0', 'm': 'add', 'ops': 'esi, eax'}, {'off': '0x1f', 'va': '0x6f15ba1f', 'bytes': '893e', 'm': 'mov', 'ops': 'dword ptr [esi], edi'}, {'off': '0x21', 'va': '0x6f15ba21', 'bytes': '8b4b10', 'm': 'mov', 'ops': 'ecx, dword ptr [ebx + 0x10]'}, {'off': '0x24', 'va': '0x6f15ba24', 'bytes': '8b4314', 'm': 'mov', 'ops': 'eax, dword ptr [ebx + 0x14]'}, {'off': '0x27', 'va': '0x6f15ba27', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x28', 'va': '0x6f15ba28', 'bytes': '894104', 'm': 'mov', 'ops': 'dword ptr [ecx + 4], eax'}, {'off': '0x2b', 'va': '0x6f15ba2b', 'bytes': 'c7431000000000', 'm': 'mov', 'ops': 'dword ptr [ebx + 0x10], 0'}, {'off': '0x32', 'va': '0x6f15ba32', 'bytes': 'c7431400000000', 'm': 'mov', 'ops': 'dword ptr [ebx + 0x14], 0'}, {'off': '0x39', 'va': '0x6f15ba39', 'bytes': '5f', 'm': 'pop', 'ops': 'edi'}, {'off': '0x3a', 'va': '0x6f15ba3a', 'bytes': '8bcb', 'm': 'mov', 'ops': 'ecx, ebx'}, {'off': '0x3c', 'va': '0x6f15ba3c', 'bytes': '5b', 'm': 'pop', 'ops': 'ebx'}, {'off': '0x3d', 'va': '0x6f15ba3d', 'bytes': 'e9befdffff', 'm': 'jmp', 'ops': '0x6f15b800'}], 'cen': {'e8': [], 'e9': [], 'dw': []}}}}

SITES = ['0x6f15d15c', '0x6f15ba3d']

live = {}
for sk in SITES:
    th = int(PIN["LIVE"][sk]["ext"]["start"], 16)
    live[sk] = {"ext": pin_canon(th)[0],
                "seq": [{"off": "0x%x" % o, "va": "0x%08x" % (th + o), "bytes": b,
                         "m": m, "ops": ops} for (o, b, m, ops) in pin_canon(th)[1]]}
    live[sk]["cen"] = census(th)


FIELDS = ("end", "size", "insns_n", "form", "sha256", "pre_cc", "prev_tail3",
          "post_cc", "next_head8", "head8", "head16")

# ================= S0 基线 =================
A("[S0] 基线")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == PIN["BASE"]["sha256"], "S0 sha")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == GAME_DLL_SHA256, "S0 GAME_DLL_SHA256 join")
A("  Game.dll sha256 == %s == GAME_DLL_SHA256 join" % PIN["BASE"]["sha256"])

# ================= S1 extent/SEQ 复走 join R288 PIN =================
A("[S1] 两宿主 extent/SEQ 复走 join R288 PIN（零漂移）")
for sk in SITES:
    le = live[sk]["ext"]
    je = PIN["JOIN_R288"]["hosts"][sk]["ext"]
    okj = all(le[f] == je[f] for f in FIELDS)
    check(okj, "S1 %s ext join" % sk)
    lp = PIN["LIVE"][sk]["ext"]
    okp = all(le[f] == lp[f] for f in FIELDS)
    check(okp, "S1 %s ext pin" % sk)
    ls = live[sk]["seq"]
    js = PIN["JOIN_R288"]["seq"][sk]
    ps = PIN["LIVE"][sk]["seq"]
    same = len(ls) == len(js) == len(ps) and all(
        a["off"] == b["off"] and a["bytes"] == b["bytes"] and a["m"] == b["m"] and a["ops"] == b["ops"]
        for a, b, c2 in zip(ls, js, ps))
    check(same, "S1 %s seq" % sk)
    A("  %s → 真头 %s [%s,%s) %dB/%d %s sha=%s… live==R288PIN==LIVEPIN 三向全等" %
      (sk, PIN["LIVE"][sk]["ext"]["start"], je["start"], je["end"], je["size"],
       je["insns_n"], je["form"], je["sha256"][:8]))
    A("    全 SEQ %d 条逐行恒等" % len(ls))

# ================= S2 census 静态孤儿负证 =================
A("[S2] 两宿主自身 census 三通道全零＝静态孤儿对机读负证")
for sk in SITES:
    lc = live[sk]["cen"]
    pc = PIN["LIVE"][sk]["cen"]
    ok = lc["e8"] == pc["e8"] and lc["e9"] == pc["e9"] and len(lc["dw"]) == len(pc["dw"])
    check(ok, "S2 %s census" % sk)
    check(len(pc["e8"]) == 0 and len(pc["e9"]) == 0 and len(pc["dw"]) == 0, "S2 %s zero" % sk)
    A("  %s 真头 %s：E8=0/E9=0/dw=0 live＝静态孤儿（运行期通道他机承原样·R277 五件/R286 三件同谱）" %
      (sk, PIN["LIVE"][sk]["ext"]["start"]))

# ================= S3 逐句机械解钉值抽验 =================
A("[S3] 逐句机械解钉值抽验（机读形·live）")
def seq_at(sk, off):
    for s in live[sk]["seq"]:
        if s["off"] == "0x%x" % off:
            return s
    return None
# d120
s = seq_at("0x6f15d15c", 0x7)
check(s and s["m"] == "mov" and "[esi + 0x10]" in s["ops"], "S3 d120 chain head")
s = seq_at("0x6f15d15c", 0x2c)
check(s and "[esi + 0x10]" in s["ops"] and ", 0" in s["ops"], "S3 d120 clear")
s = seq_at("0x6f15d15c", 0x3c)
check(s and s["m"] == "call" and s["ops"] == "0x6f15b800", "S3 d120 b800 call")
s = seq_at("0x6f15d15c", 0x41)
check(s and s["m"] == "test" and "byte ptr [ebp + 8], 1" == s["ops"], "S3 d120 bit0 gate")
s = seq_at("0x6f15d15c", 0x4f)
check(s and "0x6f950b70" in s["ops"], "S3 d120 tag")
s = seq_at("0x6f15d15c", 0x5f)
check(s and s["m"] == "ret" and s["ops"] == "4", "S3 d120 ret4")
A("  d120＝块本体卸挂（[esi+0x10] 链域→jg/not 四步摘链→双清零）＋call b800 off 0x3c＋栈参 bit0 门＋typed free {0,-1,tag 0x6f950b70,obj}＝**R282 d090/d0f0 同 tag 家族 join（第二参 -1 形机读如实）**＋ret 4")
# ba00
s = seq_at("0x6f15ba3d", 0x4)
check(s and s["m"] == "mov" and "[ebx + 0x10]" in s["ops"], "S3 ba00 chain head")
s = seq_at("0x6f15ba3d", 0x3a)
check(s and s["m"] == "mov" and s["ops"] == "ecx, ebx", "S3 ba00 ecx=ebx")
s = seq_at("0x6f15ba3d", 0x3d)
check(s and s["m"] == "jmp" and s["ops"] == "0x6f15b800", "S3 ba00 tail jmp")
A("  ba00＝块头链卸挂前置段（[ebx+0x10] 域→jg/not 四步摘链→双清零）＋ecx=ebx→**jmp 0x6f15b800 尾跳复用组合体**（控制流完整进入 b800＝卸挂前缀复用形·域词不猜）")

# ================= 结果 =================
A("")
A("SELF-CHECK: %d checks, %d failed" % (len(CHECKS), len(FAILS)))
if FAILS:
    for f in FAILS:
        print("FAIL:", f)
    sys.exit(1)
body = NL.join(OUT) + NL
src_hash = hashlib.sha256(open(os.path.abspath(__file__), "rb").read()).hexdigest()
A("probe sha256(self)=%s" % src_hash)

ap = argparse.ArgumentParser()
ap.add_argument("--write", action="store_true")
ap.add_argument("--check", action="store_true")
args = ap.parse_args()
if args.write:
    with open(SUMMARY, "w", encoding="utf-8", newline="") as f:
        f.write(body)
    print("summary written:", SUMMARY)
elif args.check:
    cur = open(SUMMARY, "rb").read().decode("utf-8")
    if cur != body:
        print("CHECK FAILED: summary drift")
        sys.exit(1)
    print("CHECK OK: summary identical")
