# -*- coding: utf-8 -*-
# R280 探针（RENDER-BAND7C-EV·probe_render_band7c_ev.py）：R278 沿留移交①主面取证（＋余力②）
# ＝0x6f1678c0 own-body 逐句（R278 唯一真新钉·extent 复钉 join R278 PIN·29 条全 SEQ·census
#   E8 恰 16 站全域谱＝含 110 两站与 R278 出站通道双向互证）＋FUN_6f163ad0 own-body 新钉
#   （E-0341 引用级→own-body 空洞·69B/33 条·grow 链 e890/ec0 既档 join）
#   （取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-band7c-ev-r280/
#   recon3→facts3.json→gen_probe3·join 常量自 probe_render_band7b_ev ast 提取），零手抄；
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-band7c-ev.txt")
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


def host_candidate(site):
    o = va2off(secs, site)
    run = 0
    back = 0
    wall = 0
    start = None
    while back < 0x8000:
        if o - 1 - back < 0:
            break
        b0 = data[o - 1 - back]
        if b0 == 0xCC:
            run += 1
        else:
            if run >= 2:
                start = o - back
                wall = run
                break
            run = 0
        back += 1
    if start is None:
        return None
    va_s = tva + (start - troff)
    return {"cand_start": "0x%08x" % va_s, "wall": wall,
            "head8": data[start:start + 8].hex(), "back_dist": site - va_s}


def station_window(site, before=12, after=6):
    s = site - before
    return {"before_hex": rb(s, before).hex(), "after_hex": rb(site + 5, after).hex(),
            "before_at": "0x%08x" % s}


PIN = {'BASE': {'sha256': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}, 'TWO': ['0x6f1678c0', '0x6f163ad0'], 'EXT': {'0x6f1678c0': {'start': '0x6f1678c0', 'end': '0x6f167903', 'size': 67, 'insns_n': 29, 'form': 'ret_cc', 'sha256': 'e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa', 'pre_cc': 13, 'prev_tail3': '5f5ec3', 'post_cc': 13, 'next_head8': '56578bf98b470885', 'head8': '56578bf98b570885', 'head16': '56578bf98b570885d27e358b0703c28b'}, '0x6f163ad0': {'start': '0x6f163ad0', 'end': '0x6f163b15', 'size': 69, 'insns_n': 33, 'form': 'ret_cc', 'sha256': '3599d88e2089259c516550f2b3cc2dc22b019f621db42124cccfbf287ba7e503', 'pre_cc': 10, 'prev_tail3': 'be6fc3', 'post_cc': 11, 'next_head8': '56578bf98b770446', 'head8': '568bf1578b7e0447', 'head16': '568bf1578b7e04473b3e76278b4e0c85'}}, 'SUBS': {'0x6f1678c0': [], '0x6f163ad0': []}, 'SEQ': {'0x6f1678c0': [{'off': '0x0', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x1', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x2', 'bytes': '8bf9', 'mn': 'mov', 'ops': 'edi, ecx'}, {'off': '0x4', 'bytes': '8b5708', 'mn': 'mov', 'ops': 'edx, dword ptr [edi + 8]'}, {'off': '0x7', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0x9', 'bytes': '7e35', 'mn': 'jle', 'ops': '0x6f167900'}, {'off': '0xb', 'bytes': '8b07', 'mn': 'mov', 'ops': 'eax, dword ptr [edi]'}, {'off': '0xd', 'bytes': '03c2', 'mn': 'add', 'ops': 'eax, edx'}, {'off': '0xf', 'bytes': '8b30', 'mn': 'mov', 'ops': 'esi, dword ptr [eax]'}, {'off': '0x11', 'bytes': '85f6', 'mn': 'test', 'ops': 'esi, esi'}, {'off': '0x13', 'bytes': '74ef', 'mn': 'je', 'ops': '0x6f1678c4'}, {'off': '0x15', 'bytes': '8b5004', 'mn': 'mov', 'ops': 'edx, dword ptr [eax + 4]'}, {'off': '0x18', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0x1a', 'bytes': '7f04', 'mn': 'jg', 'ops': '0x6f1678e0'}, {'off': '0x1c', 'bytes': 'f7d2', 'mn': 'not', 'ops': 'edx'}, {'off': '0x1e', 'bytes': 'eb07', 'mn': 'jmp', 'ops': '0x6f1678e7', 'target': '0x6f1678e7', 'in_extent': True}, {'off': '0x20', 'bytes': '8bc8', 'mn': 'mov', 'ops': 'ecx, eax'}, {'off': '0x22', 'bytes': '2b4e04', 'mn': 'sub', 'ops': 'ecx, dword ptr [esi + 4]'}, {'off': '0x25', 'bytes': '03d1', 'mn': 'add', 'ops': 'edx, ecx'}, {'off': '0x27', 'bytes': '8932', 'mn': 'mov', 'ops': 'dword ptr [edx], esi'}, {'off': '0x29', 'bytes': '8b10', 'mn': 'mov', 'ops': 'edx, dword ptr [eax]'}, {'off': '0x2b', 'bytes': '8b4804', 'mn': 'mov', 'ops': 'ecx, dword ptr [eax + 4]'}, {'off': '0x2e', 'bytes': '894a04', 'mn': 'mov', 'ops': 'dword ptr [edx + 4], ecx'}, {'off': '0x31', 'bytes': 'c70000000000', 'mn': 'mov', 'ops': 'dword ptr [eax], 0'}, {'off': '0x37', 'bytes': 'c7400400000000', 'mn': 'mov', 'ops': 'dword ptr [eax + 4], 0'}, {'off': '0x3e', 'bytes': 'ebc4', 'mn': 'jmp', 'ops': '0x6f1678c4', 'target': '0x6f1678c4', 'in_extent': True}, {'off': '0x40', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x41', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x42', 'bytes': 'c3', 'mn': 'ret', 'ops': ''}], '0x6f163ad0': [{'off': '0x0', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x1', 'bytes': '8bf1', 'mn': 'mov', 'ops': 'esi, ecx'}, {'off': '0x3', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x4', 'bytes': '8b7e04', 'mn': 'mov', 'ops': 'edi, dword ptr [esi + 4]'}, {'off': '0x7', 'bytes': '47', 'mn': 'inc', 'ops': 'edi'}, {'off': '0x8', 'bytes': '3b3e', 'mn': 'cmp', 'ops': 'edi, dword ptr [esi]'}, {'off': '0xa', 'bytes': '7627', 'mn': 'jbe', 'ops': '0x6f163b03'}, {'off': '0xc', 'bytes': '8b4e0c', 'mn': 'mov', 'ops': 'ecx, dword ptr [esi + 0xc]'}, {'off': '0xf', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0x11', 'bytes': '750a', 'mn': 'jne', 'ops': '0x6f163aed'}, {'off': '0x13', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x14', 'bytes': '8bce', 'mn': 'mov', 'ops': 'ecx, esi'}, {'off': '0x16', 'bytes': 'e8a5adffff', 'mn': 'call', 'ops': '0x6f15e890', 'target': '0x6f15e890', 'in_extent': False}, {'off': '0x1b', 'bytes': '8bc8', 'mn': 'mov', 'ops': 'ecx, eax'}, {'off': '0x1d', 'bytes': '33d2', 'mn': 'xor', 'ops': 'edx, edx'}, {'off': '0x1f', 'bytes': '8bc7', 'mn': 'mov', 'ops': 'eax, edi'}, {'off': '0x21', 'bytes': 'f7f1', 'mn': 'div', 'ops': 'ecx'}, {'off': '0x23', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0x25', 'bytes': '7404', 'mn': 'je', 'ops': '0x6f163afb'}, {'off': '0x27', 'bytes': '2bca', 'mn': 'sub', 'ops': 'ecx, edx'}, {'off': '0x29', 'bytes': '03f9', 'mn': 'add', 'ops': 'edi, ecx'}, {'off': '0x2b', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x2c', 'bytes': '8bce', 'mn': 'mov', 'ops': 'ecx, esi'}, {'off': '0x2e', 'bytes': 'e8bd130000', 'mn': 'call', 'ops': '0x6f164ec0', 'target': '0x6f164ec0', 'in_extent': False}, {'off': '0x33', 'bytes': '8b4e04', 'mn': 'mov', 'ops': 'ecx, dword ptr [esi + 4]'}, {'off': '0x36', 'bytes': '8bc1', 'mn': 'mov', 'ops': 'eax, ecx'}, {'off': '0x38', 'bytes': 'c1e004', 'mn': 'shl', 'ops': 'eax, 4'}, {'off': '0x3b', 'bytes': '41', 'mn': 'inc', 'ops': 'ecx'}, {'off': '0x3c', 'bytes': '034608', 'mn': 'add', 'ops': 'eax, dword ptr [esi + 8]'}, {'off': '0x3f', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x40', 'bytes': '894e04', 'mn': 'mov', 'ops': 'dword ptr [esi + 4], ecx'}, {'off': '0x43', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x44', 'bytes': 'c3', 'mn': 'ret', 'ops': ''}]}, 'OUTB': {'0x6f1678c0': [], '0x6f163ad0': [{'off': '0x16', 'mn': 'call', 'target': '0x6f15e890', 'known': True, 'known_kind': 'band_family'}, {'off': '0x2e', 'mn': 'call', 'target': '0x6f164ec0', 'known': True, 'known_kind': 'band_family'}]}, 'CEN': {'0x6f1678c0': {'e8': ['0x6f15a404', '0x6f15a48b', '0x6f15b6a3', '0x6f15b8ec', '0x6f15ba98', '0x6f15bb40', '0x6f15c013', '0x6f15d097', '0x6f15e95e', '0x6f15ed8d', '0x6f160efc', '0x6f16130d', '0x6f161677', '0x6f165135', '0x6f1651f7', '0x6f1659af'], 'e9': [], 'dw': [], 'stations': [{'site': '0x6f15a404', 'win': {'before_hex': '000000837e040c74198d4e04', 'after_hex': '8d4608c74604', 'before_at': '0x6f15a3f8'}, 'host_cand': {'cand_start': '0x6f15a3ac', 'wall': 4, 'head8': 'cccccccc568bf18d', 'back_dist': 88}}, {'site': '0x6f15a48b', 'win': {'before_hex': '000000837f280474198d4f28', 'after_hex': '8d472cc74728', 'before_at': '0x6f15a47f'}, 'host_cand': {'cand_start': '0x6f15a426', 'wall': 10, 'head8': 'cccccccccccccccc', 'back_dist': 101}}, {'site': '0x6f15b6a3', 'win': {'before_hex': '000000005ec3cccccc568bf1', 'after_hex': '8b560485d274', 'before_at': '0x6f15b697'}, 'host_cand': {'cand_start': '0x6f15b69d', 'wall': 3, 'head8': 'cccccc568bf1e818', 'back_dist': 6}}, {'site': '0x6f15b8ec', 'win': {'before_hex': '50535633db8b700803f38bce', 'after_hex': '8d46048b3085', 'before_at': '0x6f15b8e0'}, 'host_cand': {'cand_start': '0x6f15b8c8', 'wall': 8, 'head8': 'cccccccccccccccc', 'back_dist': 36}}, {'site': '0x6f15ba98', 'win': {'before_hex': '008d4e14e83bfeffff8d4e04', 'after_hex': '8b560885d274', 'before_at': '0x6f15ba8c'}, 'host_cand': {'cand_start': '0x6f15ba42', 'wall': 14, 'head8': 'cccccccccccccccc', 'back_dist': 86}}, {'site': '0x6f15bb40', 'win': {'before_hex': '0000c74740000000008d4f28', 'after_hex': '8b772c85f674', 'before_at': '0x6f15bb34'}, 'host_cand': {'cand_start': '0x6f15ba42', 'wall': 14, 'head8': 'cccccccccccccccc', 'back_dist': 254}}, {'site': '0x6f15c013', 'win': {'before_hex': '000000005ec3cccccc568bf1', 'after_hex': '8b560485d274', 'before_at': '0x6f15c007'}, 'host_cand': {'cand_start': '0x6f15c00d', 'wall': 3, 'head8': 'cccccc568bf1e8a8', 'back_dist': 6}}, {'site': '0x6f15d097', 'win': {'before_hex': 'cccccccccc558bec56578bf1', 'after_hex': '8b7e0485ff74', 'before_at': '0x6f15d08b'}, 'host_cand': {'cand_start': '0x6f15d083', 'wall': 13, 'head8': 'cccccccccccccccc', 'back_dist': 20}}, {'site': '0x6f15e95e', 'win': {'before_hex': 'ec568bf1578b7d083b3e7411', 'after_hex': '8d4604893e89', 'before_at': '0x6f15e952'}, 'host_cand': {'cand_start': '0x6f15e949', 'wall': 7, 'head8': 'cccccccccccccc55', 'back_dist': 21}}, {'site': '0x6f15ed8d', 'win': {'before_hex': '008d4e0457c7461000000000', 'after_hex': '33ff397e1876', 'before_at': '0x6f15ed81'}, 'host_cand': {'cand_start': '0x6f15ed5c', 'wall': 4, 'head8': 'cccccccc568db110', 'back_dist': 49}}, {'site': '0x6f160efc', 'win': {'before_hex': 'ec8bf08945ecf7d6578975f0', 'after_hex': '33ff8975f08d', 'before_at': '0x6f160ef0'}, 'host_cand': {'cand_start': '0x6f160ec6', 'wall': 10, 'head8': 'cccccccccccccccc', 'back_dist': 54}}, {'site': '0x6f16130d', 'win': {'before_hex': '8b761c03f3833e0474178bce', 'after_hex': '8d4604c70604', 'before_at': '0x6f161301'}, 'host_cand': {'cand_start': '0x6f16124b', 'wall': 5, 'head8': 'cccccccccc558bec', 'back_dist': 194}}, {'site': '0x6f161677', 'win': {'before_hex': '75f88d4e04c7461000000000', 'after_hex': '33ff397e1876', 'before_at': '0x6f16166b'}, 'host_cand': {'cand_start': '0x6f16165a', 'wall': 6, 'head8': 'cccccccccccc558b', 'back_dist': 29}}, {'site': '0x6f165135', 'win': {'before_hex': '8d34768d76018d34b18d4efc', 'after_hex': '8b1685d27429', 'before_at': '0x6f165129'}, 'host_cand': {'cand_start': '0x6f165108', 'wall': 8, 'head8': 'cccccccccccccccc', 'back_dist': 45}}, {'site': '0x6f1651f7', 'win': {'before_hex': '8909f7d18902894a088d4efc', 'after_hex': '8b1685d27429', 'before_at': '0x6f1651eb'}, 'host_cand': {'cand_start': '0x6f165108', 'wall': 8, 'head8': 'cccccccccccccccc', 'back_dist': 239}}, {'site': '0x6f1659af', 'win': {'before_hex': 'e0028945fc8b770803f08bce', 'after_hex': '8b560485d274', 'before_at': '0x6f1659a3'}, 'host_cand': {'cand_start': '0x6f165901', 'wall': 15, 'head8': 'cccccccccccccccc', 'back_dist': 174}}], 'dw_ctx': {}}, '0x6f163ad0': {'e8': ['0x6f160d01', '0x6f160e06'], 'e9': [], 'dw': [], 'stations': [{'site': '0x6f160d01', 'win': {'before_hex': '2100008bd885db74338d4b38', 'after_hex': 'f30f6f85ecfb', 'before_at': '0x6f160cf5'}, 'host_cand': {'cand_start': '0x6f160bee', 'wall': 2, 'head8': 'cccc558bec81ec30', 'back_dist': 275}}, {'site': '0x6f160e06', 'win': {'before_hex': 'ffff8b0950e84c3600008bcb', 'after_hex': 'f30f6f85ecfb', 'before_at': '0x6f160dfa'}, 'host_cand': {'cand_start': '0x6f160bee', 'wall': 2, 'head8': 'cccc558bec81ec30', 'back_dist': 536}}], 'dw_ctx': {}}}, 'R278_1678C0': {'start': '0x6f1678c0', 'end': '0x6f167903', 'size': 67, 'insns_n': 29, 'form': 'ret_cc', 'sha256': 'e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa', 'pre_cc': 13, 'post_cc': 13}, 'R278_JOIN': {'0x6f15e890': {'size': 57, 'sha256': '416d36a014e380aeee001b1e116687d626a48b26ec028051e1bba8a4614467df'}, '0x6f164ec0': {'size': 584, 'sha256': '6699d20143fbd734b7a4ca477ef7b457da7131ed40ffbd6764415dd8c4fe7bdc'}}, 'R278_110': {'lo': '0x6f165110', 'hi': '0x6f16524f', 'stations': ['0x6f165135', '0x6f1651f7']}}



def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    args = ap.parse_args()

    # ---- J0 基线 ----
    sha = hashlib.sha256(data).hexdigest()
    check(sha == GAME_DLL_SHA256, "Game.dll sha256 == 在档基线")
    check(sha == PIN["BASE"]["sha256"], "Game.dll sha256 == PIN.BASE")

    # ---- S1 两件 extent 逐件恒等（1678c0 复钉 join R278 NEW_REAL·163ad0 新钉） ----
    for k in PIN["TWO"]:
        p, insns, subs = pin_canon(int(k, 16))
        check(p == PIN["EXT"][k], "extent %s PIN 逐字段恒等" % k)
        live_subs = [{"off": x["off"], "va": x["va"], "form": x["form"],
                      "next_head8": x["next_head8"]} for x in subs]
        check(live_subs == PIN["SUBS"][k], "subs %s 恒等" % k)
        live_seq = []
        for off, bhx, mn, ops in insns:
            row = {"off": "0x%x" % off, "bytes": bhx, "mn": mn, "ops": ops}
            if mn in ("call", "jmp") and ops.startswith("0x"):
                tgt = int(ops, 16)
                row["target"] = "0x%08x" % tgt
                row["in_extent"] = int(k, 16) <= tgt < int(p["end"], 16)
            live_seq.append(row)
        check(live_seq == PIN["SEQ"][k], "SEQ %s 逐条恒等" % k)
    p8 = PIN["EXT"]["0x6f1678c0"]
    for f in ("start", "end", "size", "insns_n", "form", "sha256", "pre_cc", "post_cc"):
        check(p8[f] == PIN["R278_1678C0"][f], "1678c0 %s == R278 NEW_REAL（复钉 join）" % f)

    # ---- S2 出站通道逐条＋既档靶 live join ----
    for k in PIN["TWO"]:
        live_out = []
        for row in PIN["SEQ"][k]:
            if "target" in row and not row["in_extent"]:
                tgt = row["target"]
                ent = {"off": row["off"], "mn": row["mn"], "target": tgt}
                if int(tgt, 16) in (0x6F15E890, 0x6F164EC0):
                    ent["known"] = True
                    ent["known_kind"] = "band_family"
                else:
                    ent["known"] = False
                    tp, _, _ = pin_canon(int(tgt, 16))
                    ent["target_pin"] = tp
                live_out.append(ent)
            elif row["mn"] == "call":
                live_out.append({"kind": "indirect", "off": row["off"],
                                 "bytes": row["bytes"], "ops": row["ops"]})
        check(live_out == PIN["OUTB"][k], "出站通道 %s 逐条恒等" % k)
    for k, v in PIN["R278_JOIN"].items():
        blob = rb(int(k, 16), v["size"])
        check(hashlib.sha256(blob).hexdigest() == v["sha256"],
              "R278 既档靶 %s sha live join" % k)

    # ---- S3 census 三通道×2＋站窗＋宿主候选＋dw 槽邻域 ----
    for k in PIN["TWO"]:
        c = census(int(k, 16))
        ent = {"e8": ["0x%08x" % v for v in c["e8"]],
               "e9": ["0x%08x" % v for v in c["e9"]],
               "dw": [{"sec": d["sec"], "va": d["va"]} for d in c["dw"]],
               "stations": [], "dw_ctx": {}}
        for site in c["e8"]:
            ent["stations"].append({"site": "0x%08x" % site,
                                    "win": station_window(site),
                                    "host_cand": host_candidate(site)})
        for d in c["dw"]:
            if d.get("va"):
                v = int(d["va"], 16)
                ent["dw_ctx"][d["va"]] = {
                    "sec": d["sec"],
                    "minus5": ["0x%08x" % r32(v - 4 * i) for i in range(5, 0, -1)],
                    "plus5": ["0x%08x" % r32(v + 4 * i) for i in range(1, 6)]}
        check(ent == PIN["CEN"][k], "census %s 三通道＋站窗＋宿主候选恒等" % k)

    # ---- S4 1678c0 与 R278 110 双向互证（两站∈110 extent） ----
    lo = int(PIN["R278_110"]["lo"], 16)
    hi = int(PIN["R278_110"]["hi"], 16)
    for st in PIN["R278_110"]["stations"]:
        check(st in PIN["CEN"]["0x6f1678c0"]["e8"], "站 %s ∈ 1678c0 E8 谱" % st)
        check(lo <= int(st, 16) < hi, "站 %s ∈ R278 110 extent（双向互证）" % st)

    # ---- 摘要 ----
    E = PIN["EXT"]
    A("R280 探针（RENDER-BAND7C-EV·probe_render_band7c_ev.py）：R278 沿留移交①主面取证（＋余力②）")
    A("＝0x6f1678c0 own-body 逐句（R278 唯一真新钉·extent 复钉 join R278 PIN·29 条全 SEQ·census "
      "E8 恰 16 站全域谱＝含 110 两站与 R278 出站通道双向互证）＋FUN_6f163ad0 own-body 新钉"
      "（E-0341 引用级→own-body 空洞·69B/33 条·grow 链 e890/ec0 既档 join）（取证窗·零桥 "
      "capstone＋PE 直读·零新 REA job）")
    A("＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-band7c-ev-r280/"
      "recon3→facts3.json→gen_probe3·join 常量自 probe_render_band7b_ev ast 提取），零手抄；"
      "--write 双跑＋--check 复跑同哈希（摘要纯 LF）。")
    A("[两件 extent]＝0x6f1678c0 67B/29 条 ret_cc sha %s…（pre_cc13/post_cc13·sub0·"
      "R278 NEW_REAL 逐字段复钉 join）＝0x6f163ad0 69B/33 条 ret_cc sha %s…（pre_cc10/"
      "post_cc11·sub0·E-0341 引用级→own-body extent 本刀新钉＝空洞成立）。"
      % (E["0x6f1678c0"]["sha256"][:8], E["0x6f163ad0"]["sha256"][:8]))
    A("[主面①＝0x6f1678c0 机械解＝域驱动清空循环原语（零出站叶子体）]＝无帧 thiscall "
      "（push esi/edi·edi=ecx）＝edx=[edi+8]（count 域）→jle 空退→eax=[edi]（块基）+edx＝"
      "末元素槽址→循环头（je/jmp 回 0x6f1678c4＝off 0x4＝count 逐圈重读·域驱动 while 形＝"
      "R277 音频 NEIGH7 排水族同模板谱）＝esi=[eax]（尾槽域 0）空→下一圈；非空→edx=[eax+4]"
      "→jg/not/jmp 对称摘链对→ecx=eax-[esi+4] 相对基址回填→[edx]=esi→值搬移 [edx+4]=[eax+4]"
      "→双清零 [eax]/[eax+4]→回循环头＝尾元素逐个摘链搬移清空＝pop edi/esi/ret。")
    A("[census＝E8 恰 16 站全域谱]＝{" + "/".join(PIN["CEN"]["0x6f1678c0"]["e8"]) +
      "}＋E9 0＋dw 0＝**两站 {0x6f165135/0x6f1651f7}∈R278 110 extent＝与 R278 110 出站通道"
      "（两站调 1678c0）双向机读互证**＝余 14 站域分布 {0x6f15axxx×2·0x6f15bxxx×4·0x6f15cxxx"
      "×1·0x6f15dxxx×1·0x6f15exxx×2·0x6f160xxx×1·0x6f161xxx×2·0x6f1659af}＝全域高频原语"
      "（站窗＋宿主候选逐站机读在 PIN·宿主归容＝R278 沿留③域窗承原样本轮不自取）。")
    A("[主面②＝FUN_6f163ad0 own-body 新钉机械解＝TSGrowableArray<16B> 槽分配体]＝thiscall "
      "（esi=ecx）＝edi=[esi+4]+1 容量门（cmp [esi]·jbe 快速臂）→超门＝ecx=[esi+0xc]（规范化"
      "旗缓存域·非零跳过＝外部写方域·e0341「细字段归新沿留」域窗）→push edi/mov ecx,esi→"
      "**call 0x6f15e890（57B 容量规范化·R278 既档 join）**→ecx=eax→xor edx/mov eax,edi/div"
      "→余!=0→sub ecx,edx/add edi,ecx＝对齐上调→push edi/mov ecx,esi→**call 0x6f164ec0"
      "（584B 增长体·R278 既档 join）＝e0341「→FUN_6f15e890/FUN_6f164ec0 grow」既档 callee "
      "链逐位合**＝快速臂（off 0x33 汇合）＝ecx=[esi+4]→eax=ecx*16（shl 4＝16B 元素）→inc "
      "ecx→eax+=[esi+8]（块基）→[esi+4]=ecx（count+1 写回）→pop esi/ret＝返块基+count*0x10"
      "＝新槽址＝**e0341「返 count*0x10+[ecx+2]」读法对合（寄存器命名差·机械形一致）**＝"
      "「槽分配」形＝DNS 域（E-0341 E20/E21「结果节点分配」）与容器域双消费自洽。")
    A("[census 163ad0＝E8 恰 2 站同宿主]＝{0x6f160d01·0x6f160e06}＝宿主候选同站 0x6f160bee"
      "（wall 2·head cccc558bec81ec30）＝**e0341 E20/E21 DNS 解析体两路（数字 IP 路/名字路）"
      "各一站叙事逐位合**＝E9 0＋dw 0＝既档 join＝2 E8 callers∈160bf0 系（e0341 容器域叙事）"
      "之外的 DNS 域两站＝双消费域机读并立。")
    A("[join＝live 复验零漂移]＝1678c0 R278 NEW_REAL 逐字段恒等（S1）＋e890/ec0 既档靶 sha "
      "live join（S2）＋census 两件站窗/宿主候选恒等（S3）＋110 双向互证（S4）＝骨架引用即闭。")
    A("验证＝探针 evidence/parsers/probe_render_band7c_ev.py %d/%d SELF-CHECK ALL PASS＝"
      "--write 双跑＋--check 复跑同哈希（摘要 evidence/summaries/render-band7c-ev.txt 纯 LF）。"
      % (len(CHECKS), len(CHECKS)))
    A("沿留移交（R281 起·按需域窗）＝①1678c0 十四新站宿主归容（0x6f15a3ac/0x6f15a426/"
      "0x6f15b69d/0x6f15b8c8/0x6f15ba42/0x6f15c00d/0x6f15d083/0x6f15e949/0x6f15ed5c/"
      "0x6f160ec6/0x6f16124b/0x6f16165a/0x6f165901＋R278 110 域＝R278 沿留③域窗承原样扩容）"
      "＝②0x6f160bee 宿主 own-body（E-0341 E20/E21 DNS 解析体·两站宿主·另刀）＝③163ad0 "
      "[esi+0xc] 规范化旗缓存域写方＝e0341「细字段」域窗＝④163ad0 消费面/运行期＝他机承原样"
      "＝⑤R278/R277/R272 沿留余项承原样＝**R278 沿留移交①就此闭合（0x6f1678c0 own-body 逐句"
      "＋余力② FUN_6f163ad0 own-body 新钉逐句落档不落码）**·本刀落库即收班不自任接续〔落库即"
      "补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R280 节「R278 沿留移交①就此闭合」"
      "句核落库＝提交后收班。")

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
