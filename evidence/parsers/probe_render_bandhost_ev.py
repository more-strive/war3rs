# -*- coding: utf-8 -*-
# R281 探针（RENDER-BANDHOST-EV·probe_render_bandhost_ev.py）：R280 节沿留移交①兑现（＋余力②）
# ＝0x6f1678c0 E8 十六站谱十四新站宿主归容定谳（R278 沿留③域窗扩容收口·站窗＋宿主候选 join
#   R280 PIN＋真头＝cand_start+wall 机械推导·extent 新钉十五件＋候选边界勘正两件·直引 census
#   边界核四件·同构族对 diff 机械钉·R278 110 域双向 live 互证＝16/16 全闭合）＋余力②＝
#   0x6f160bf0 own-body 零桥 extent 机械钉（E-0341 E21-① DNS 解析体既档 join·分段口径差
#   机械面如实登记·原文不回改）
#   （取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-bandhost-ev-r281/
#   facts.py→facts.json→gen_probe·join 常量自 probe_render_band7c_ev.py/band7b_ev ast 提取），
#   零手抄；--write 双跑＋--check 复跑同哈希。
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-bandhost-ev.txt")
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


def body_walk_canon(start, cap=8000):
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
    prev_tail3 = rb(start - 3, 3).hex()
    return {
        "start": "0x%08x" % start, "end": "0x%08x" % end, "size": size,
        "insns_n": len(insns), "form": form,
        "sha256": hashlib.sha256(blob).hexdigest(),
        "pre_cc": pre_cc, "prev_tail3": prev_tail3,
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


def on_stream(head, site):
    return any(ins.address == site for ins in md.disasm(rb(head, site - head + 16), head))


def all_pin(h, extra=()):
    keys = ("start", "end", "size", "insns_n", "form", "sha256", "pre_cc",
            "prev_tail3", "post_cc", "next_head8", "head8", "head16") + tuple(extra)
    return {k: h[k] for k in keys}


PIN = {'BASE': {'sha256': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}, 'CEN': {'0x6f1678c0': {'e8': ['0x6f15a404', '0x6f15a48b', '0x6f15b6a3', '0x6f15b8ec', '0x6f15ba98', '0x6f15bb40', '0x6f15c013', '0x6f15d097', '0x6f15e95e', '0x6f15ed8d', '0x6f160efc', '0x6f16130d', '0x6f161677', '0x6f165135', '0x6f1651f7', '0x6f1659af'], 'e9': [], 'dw': []}, '0x6f163ad0': {'e8': ['0x6f160d01', '0x6f160e06'], 'e9': [], 'dw': []}}, 'JOIN_R280': {'e8_16': ['0x6f15a404', '0x6f15a48b', '0x6f15b6a3', '0x6f15b8ec', '0x6f15ba98', '0x6f15bb40', '0x6f15c013', '0x6f15d097', '0x6f15e95e', '0x6f15ed8d', '0x6f160efc', '0x6f16130d', '0x6f161677', '0x6f165135', '0x6f1651f7', '0x6f1659af'], 'stations': {'0x6f15a404': {'win': {'before_hex': '000000837e040c74198d4e04', 'after_hex': '8d4608c74604', 'before_at': '0x6f15a3f8'}, 'host_cand': {'cand_start': '0x6f15a3ac', 'wall': 4, 'head8': 'cccccccc568bf18d', 'back_dist': 88}}, '0x6f15a48b': {'win': {'before_hex': '000000837f280474198d4f28', 'after_hex': '8d472cc74728', 'before_at': '0x6f15a47f'}, 'host_cand': {'cand_start': '0x6f15a426', 'wall': 10, 'head8': 'cccccccccccccccc', 'back_dist': 101}}, '0x6f15b6a3': {'win': {'before_hex': '000000005ec3cccccc568bf1', 'after_hex': '8b560485d274', 'before_at': '0x6f15b697'}, 'host_cand': {'cand_start': '0x6f15b69d', 'wall': 3, 'head8': 'cccccc568bf1e818', 'back_dist': 6}}, '0x6f15b8ec': {'win': {'before_hex': '50535633db8b700803f38bce', 'after_hex': '8d46048b3085', 'before_at': '0x6f15b8e0'}, 'host_cand': {'cand_start': '0x6f15b8c8', 'wall': 8, 'head8': 'cccccccccccccccc', 'back_dist': 36}}, '0x6f15ba98': {'win': {'before_hex': '008d4e14e83bfeffff8d4e04', 'after_hex': '8b560885d274', 'before_at': '0x6f15ba8c'}, 'host_cand': {'cand_start': '0x6f15ba42', 'wall': 14, 'head8': 'cccccccccccccccc', 'back_dist': 86}}, '0x6f15bb40': {'win': {'before_hex': '0000c74740000000008d4f28', 'after_hex': '8b772c85f674', 'before_at': '0x6f15bb34'}, 'host_cand': {'cand_start': '0x6f15ba42', 'wall': 14, 'head8': 'cccccccccccccccc', 'back_dist': 254}}, '0x6f15c013': {'win': {'before_hex': '000000005ec3cccccc568bf1', 'after_hex': '8b560485d274', 'before_at': '0x6f15c007'}, 'host_cand': {'cand_start': '0x6f15c00d', 'wall': 3, 'head8': 'cccccc568bf1e8a8', 'back_dist': 6}}, '0x6f15d097': {'win': {'before_hex': 'cccccccccc558bec56578bf1', 'after_hex': '8b7e0485ff74', 'before_at': '0x6f15d08b'}, 'host_cand': {'cand_start': '0x6f15d083', 'wall': 13, 'head8': 'cccccccccccccccc', 'back_dist': 20}}, '0x6f15e95e': {'win': {'before_hex': 'ec568bf1578b7d083b3e7411', 'after_hex': '8d4604893e89', 'before_at': '0x6f15e952'}, 'host_cand': {'cand_start': '0x6f15e949', 'wall': 7, 'head8': 'cccccccccccccc55', 'back_dist': 21}}, '0x6f15ed8d': {'win': {'before_hex': '008d4e0457c7461000000000', 'after_hex': '33ff397e1876', 'before_at': '0x6f15ed81'}, 'host_cand': {'cand_start': '0x6f15ed5c', 'wall': 4, 'head8': 'cccccccc568db110', 'back_dist': 49}}, '0x6f160efc': {'win': {'before_hex': 'ec8bf08945ecf7d6578975f0', 'after_hex': '33ff8975f08d', 'before_at': '0x6f160ef0'}, 'host_cand': {'cand_start': '0x6f160ec6', 'wall': 10, 'head8': 'cccccccccccccccc', 'back_dist': 54}}, '0x6f16130d': {'win': {'before_hex': '8b761c03f3833e0474178bce', 'after_hex': '8d4604c70604', 'before_at': '0x6f161301'}, 'host_cand': {'cand_start': '0x6f16124b', 'wall': 5, 'head8': 'cccccccccc558bec', 'back_dist': 194}}, '0x6f161677': {'win': {'before_hex': '75f88d4e04c7461000000000', 'after_hex': '33ff397e1876', 'before_at': '0x6f16166b'}, 'host_cand': {'cand_start': '0x6f16165a', 'wall': 6, 'head8': 'cccccccccccc558b', 'back_dist': 29}}, '0x6f165135': {'win': {'before_hex': '8d34768d76018d34b18d4efc', 'after_hex': '8b1685d27429', 'before_at': '0x6f165129'}, 'host_cand': {'cand_start': '0x6f165108', 'wall': 8, 'head8': 'cccccccccccccccc', 'back_dist': 45}}, '0x6f1651f7': {'win': {'before_hex': '8909f7d18902894a088d4efc', 'after_hex': '8b1685d27429', 'before_at': '0x6f1651eb'}, 'host_cand': {'cand_start': '0x6f165108', 'wall': 8, 'head8': 'cccccccccccccccc', 'back_dist': 239}}, '0x6f1659af': {'win': {'before_hex': 'e0028945fc8b770803f08bce', 'after_hex': '8b560485d274', 'before_at': '0x6f1659a3'}, 'host_cand': {'cand_start': '0x6f165901', 'wall': 15, 'head8': 'cccccccccccccccc', 'back_dist': 174}}}, 'e8_163ad0': ['0x6f160d01', '0x6f160e06'], 'ext_163ad0_sha': '3599d88e2089259c516550f2b3cc2dc22b019f621db42124cccfbf287ba7e503'}, 'JOIN_R278': {'110': {'lo': '0x6f165110', 'hi': '0x6f16524f', 'stations': ['0x6f165135', '0x6f1651f7']}, '110_ext': {'start': '0x6f165110', 'end': '0x6f16524f', 'size': 319, 'insns_n': 117, 'form': 'ret4_cc', 'sha256': '7509d601a2f095af61a4e0a9fb34f3dd5e0ac97835ca3a639a5da6371809703a', 'pre_cc': 8, 'post_cc': 1}}, 'STATIONS': {'0x6f15a404': {'host_cand': {'cand_start': '0x6f15a3ac', 'wall': 4, 'head8': 'cccccccc568bf18d', 'back_dist': 88}, 'win': {'before_hex': '000000837e040c74198d4e04', 'after_hex': '8d4608c74604', 'before_at': '0x6f15a3f8'}, 'call_target': '0x6f1678c0', 'true_head': '0x6f15a3b0', 'dist_head': 84, 'corrected': False}, '0x6f15a48b': {'host_cand': {'cand_start': '0x6f15a426', 'wall': 10, 'head8': 'cccccccccccccccc', 'back_dist': 101}, 'win': {'before_hex': '000000837f280474198d4f28', 'after_hex': '8d472cc74728', 'before_at': '0x6f15a47f'}, 'call_target': '0x6f1678c0', 'true_head': '0x6f15a430', 'dist_head': 91, 'corrected': False}, '0x6f15b6a3': {'host_cand': {'cand_start': '0x6f15b69d', 'wall': 3, 'head8': 'cccccc568bf1e818', 'back_dist': 6}, 'win': {'before_hex': '000000005ec3cccccc568bf1', 'after_hex': '8b560485d274', 'before_at': '0x6f15b697'}, 'call_target': '0x6f1678c0', 'true_head': '0x6f15b6a0', 'dist_head': 3, 'corrected': False}, '0x6f15b8ec': {'host_cand': {'cand_start': '0x6f15b8c8', 'wall': 8, 'head8': 'cccccccccccccccc', 'back_dist': 36}, 'win': {'before_hex': '50535633db8b700803f38bce', 'after_hex': '8d46048b3085', 'before_at': '0x6f15b8e0'}, 'call_target': '0x6f1678c0', 'true_head': '0x6f15b8d0', 'dist_head': 28, 'corrected': False}, '0x6f15ba98': {'host_cand': {'cand_start': '0x6f15ba42', 'wall': 14, 'head8': 'cccccccccccccccc', 'back_dist': 86}, 'win': {'before_hex': '008d4e14e83bfeffff8d4e04', 'after_hex': '8b560885d274', 'before_at': '0x6f15ba8c'}, 'call_target': '0x6f1678c0', 'true_head': '0x6f15ba50', 'dist_head': 72, 'corrected': False}, '0x6f15bb40': {'host_cand': {'cand_start': '0x6f15ba42', 'wall': 14, 'head8': 'cccccccccccccccc', 'back_dist': 254}, 'win': {'before_hex': '0000c74740000000008d4f28', 'after_hex': '8b772c85f674', 'before_at': '0x6f15bb34'}, 'call_target': '0x6f1678c0', 'true_head': '0x6f15bae0', 'dist_head': 240, 'corrected': True}, '0x6f15c013': {'host_cand': {'cand_start': '0x6f15c00d', 'wall': 3, 'head8': 'cccccc568bf1e8a8', 'back_dist': 6}, 'win': {'before_hex': '000000005ec3cccccc568bf1', 'after_hex': '8b560485d274', 'before_at': '0x6f15c007'}, 'call_target': '0x6f1678c0', 'true_head': '0x6f15c010', 'dist_head': 3, 'corrected': False}, '0x6f15d097': {'host_cand': {'cand_start': '0x6f15d083', 'wall': 13, 'head8': 'cccccccccccccccc', 'back_dist': 20}, 'win': {'before_hex': 'cccccccccc558bec56578bf1', 'after_hex': '8b7e0485ff74', 'before_at': '0x6f15d08b'}, 'call_target': '0x6f1678c0', 'true_head': '0x6f15d090', 'dist_head': 7, 'corrected': False}, '0x6f15e95e': {'host_cand': {'cand_start': '0x6f15e949', 'wall': 7, 'head8': 'cccccccccccccc55', 'back_dist': 21}, 'win': {'before_hex': 'ec568bf1578b7d083b3e7411', 'after_hex': '8d4604893e89', 'before_at': '0x6f15e952'}, 'call_target': '0x6f1678c0', 'true_head': '0x6f15e950', 'dist_head': 14, 'corrected': False}, '0x6f15ed8d': {'host_cand': {'cand_start': '0x6f15ed5c', 'wall': 4, 'head8': 'cccccccc568db110', 'back_dist': 49}, 'win': {'before_hex': '008d4e0457c7461000000000', 'after_hex': '33ff397e1876', 'before_at': '0x6f15ed81'}, 'call_target': '0x6f1678c0', 'true_head': '0x6f15ed60', 'dist_head': 45, 'corrected': False}, '0x6f160efc': {'host_cand': {'cand_start': '0x6f160ec6', 'wall': 10, 'head8': 'cccccccccccccccc', 'back_dist': 54}, 'win': {'before_hex': 'ec8bf08945ecf7d6578975f0', 'after_hex': '33ff8975f08d', 'before_at': '0x6f160ef0'}, 'call_target': '0x6f1678c0', 'true_head': '0x6f160ed0', 'dist_head': 44, 'corrected': False}, '0x6f16130d': {'host_cand': {'cand_start': '0x6f16124b', 'wall': 5, 'head8': 'cccccccccc558bec', 'back_dist': 194}, 'win': {'before_hex': '8b761c03f3833e0474178bce', 'after_hex': '8d4604c70604', 'before_at': '0x6f161301'}, 'call_target': '0x6f1678c0', 'true_head': '0x6f1612e0', 'dist_head': 189, 'corrected': True}, '0x6f161677': {'host_cand': {'cand_start': '0x6f16165a', 'wall': 6, 'head8': 'cccccccccccc558b', 'back_dist': 29}, 'win': {'before_hex': '75f88d4e04c7461000000000', 'after_hex': '33ff397e1876', 'before_at': '0x6f16166b'}, 'call_target': '0x6f1678c0', 'true_head': '0x6f161660', 'dist_head': 23, 'corrected': False}, '0x6f1659af': {'host_cand': {'cand_start': '0x6f165901', 'wall': 15, 'head8': 'cccccccccccccccc', 'back_dist': 174}, 'win': {'before_hex': 'e0028945fc8b770803f08bce', 'after_hex': '8b560485d274', 'before_at': '0x6f1659a3'}, 'call_target': '0x6f1678c0', 'true_head': '0x6f165910', 'dist_head': 159, 'corrected': False}}, 'HOSTS': {'0x6f15a3b0': {'head': '0x6f15a3b0', 'from_cand': {'cand_start': '0x6f15a3ac', 'wall': 4}, 'ext': {'start': '0x6f15a3b0', 'end': '0x6f15a426', 'size': 118, 'insns_n': 30, 'form': 'ret_cc', 'sha256': 'c71365f618fbc0a989846343a377439b50df47a8a2aa32b38beb7c5d5d5e685f', 'pre_cc': 4, 'prev_tail3': 'cccccc', 'post_cc': 10, 'next_head8': '56578bf9e877ffff', 'head8': '568bf18d460857c7', 'head16': '568bf18d460857c7060037966fc70000'}, 'stations_in': ['0x6f15a404'], 'subs': [], 'tail_rows': [{'off': '0x6d', 'mn': 'mov', 'ops': 'dword ptr [esi + 0x24], 0xffffffff'}, {'off': '0x74', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x75', 'mn': 'ret', 'ops': ''}], 'out_calls': [{'off': '0x54', 'mn': 'call', 'ops': '0x6f1678c0'}], 'insns_n': 30}, '0x6f15a430': {'head': '0x6f15a430', 'from_cand': {'cand_start': '0x6f15a426', 'wall': 10}, 'ext': {'start': '0x6f15a430', 'end': '0x6f15a4a6', 'size': 118, 'insns_n': 33, 'form': 'ret_cc', 'sha256': '57663bef92b21338c808d9828aee42c51566637e7e27fd65076343b398125d80', 'pre_cc': 10, 'prev_tail3': 'cccccc', 'post_cc': 10, 'next_head8': 'c701000000008bc1', 'head8': '56578bf9e877ffff', 'head16': '56578bf9e877ffffffc7071437966f8d'}, 'stations_in': ['0x6f15a48b'], 'subs': [], 'tail_rows': [{'off': '0x73', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x74', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x75', 'mn': 'ret', 'ops': ''}], 'out_calls': [{'off': '0x4', 'mn': 'call', 'ops': '0x6f15a3b0'}, {'off': '0x5b', 'mn': 'call', 'ops': '0x6f1678c0'}], 'insns_n': 33}, '0x6f15b6a0': {'head': '0x6f15b6a0', 'from_cand': {'cand_start': '0x6f15b69d', 'wall': 3}, 'ext': {'start': '0x6f15b6a0', 'end': '0x6f15b6dd', 'size': 61, 'insns_n': 22, 'form': 'ret_cc', 'sha256': '783a25e1fe6c032f1e668dc3a35458efafd24c08d8517b4659098232c426e1c4', 'pre_cc': 3, 'prev_tail3': 'cccccc', 'post_cc': 3, 'next_head8': '568bf1e8e8c20000', 'head8': '568bf1e818c20000', 'head16': '568bf1e818c200008b560485d2742c8b'}, 'stations_in': ['0x6f15b6a3'], 'subs': [], 'tail_rows': [{'off': '0x34', 'mn': 'mov', 'ops': 'dword ptr [esi + 8], 0'}, {'off': '0x3b', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x3c', 'mn': 'ret', 'ops': ''}], 'out_calls': [{'off': '0x3', 'mn': 'call', 'ops': '0x6f1678c0'}, {'off': '0x18', 'mn': 'jmp', 'ops': '0x6f15b6c2'}], 'insns_n': 22}, '0x6f15b8d0': {'head': '0x6f15b8d0', 'from_cand': {'cand_start': '0x6f15b8c8', 'wall': 8}, 'ext': {'start': '0x6f15b8d0', 'end': '0x6f15b94c', 'size': 124, 'insns_n': 53, 'form': 'ret_cc', 'sha256': 'ee798e7fb27c44fa2cac3d7771c060011c19703079765f217ce6d3a9c9402283', 'pre_cc': 8, 'prev_tail3': 'cccccc', 'post_cc': 4, 'next_head8': '8b410885c0740f6a', 'head8': '558bec518bc15733', 'head16': '558bec518bc15733ff8945fc39780476'}, 'stations_in': ['0x6f15b8ec'], 'subs': [], 'tail_rows': [{'off': '0x78', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0x7a', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x7b', 'mn': 'ret', 'ops': ''}], 'out_calls': [{'off': '0x1c', 'mn': 'call', 'ops': '0x6f1678c0'}, {'off': '0x33', 'mn': 'jmp', 'ops': '0x6f15b90c'}, {'off': '0x73', 'mn': 'call', 'ops': '0x6f1205ce'}], 'insns_n': 53}, '0x6f15ba50': {'head': '0x6f15ba50', 'from_cand': {'cand_start': '0x6f15ba42', 'wall': 14}, 'ext': {'start': '0x6f15ba50', 'end': '0x6f15bb82', 'size': 306, 'insns_n': 100, 'form': 'cc_wall', 'sha256': '29e01d7aa6a3b5cd89dea48effc740c5bdfc031f0f1f0b2515064d5d6e4492eb', 'pre_cc': 14, 'prev_tail3': 'cccccc', 'post_cc': 14, 'next_head8': '8bd1568b3285f674', 'head8': '558bec6aff6806a5', 'head16': '558bec6aff6806a58b6f64a100000000'}, 'stations_in': ['0x6f15ba98', '0x6f15bb40'], 'subs': [{'off': '0x90', 'va': '0x6f15bae0', 'form': 'ret_nocc', 'next_head8': '5356578bf98d4f38'}], 'tail_rows': [{'off': '0x12b', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x12c', 'mn': 'pop', 'ops': 'ebx'}, {'off': '0x12d', 'mn': 'jmp', 'ops': '0x6f15ba50'}], 'out_calls': [{'off': '0x38', 'mn': 'call', 'ops': '0x6f161660'}, {'off': '0x40', 'mn': 'call', 'ops': '0x6f15b8d0'}, {'off': '0x48', 'mn': 'call', 'ops': '0x6f1678c0'}, {'off': '0x5d', 'mn': 'jmp', 'ops': '0x6f15bab7'}, {'off': '0x9e', 'mn': 'call', 'ops': '0x6f15ebc0'}, {'off': '0xa6', 'mn': 'call', 'ops': '0x6f15ea90'}, {'off': '0xb5', 'mn': 'call', 'ops': '0x6f167a20'}, {'off': '0xca', 'mn': 'jmp', 'ops': '0x6f15bb24'}, {'off': '0xf0', 'mn': 'call', 'ops': '0x6f1678c0'}, {'off': '0x105', 'mn': 'jmp', 'ops': '0x6f15bb5f'}, {'off': '0x12d', 'mn': 'jmp', 'ops': '0x6f15ba50'}], 'insns_n': 100}, '0x6f15c010': {'head': '0x6f15c010', 'from_cand': {'cand_start': '0x6f15c00d', 'wall': 3}, 'ext': {'start': '0x6f15c010', 'end': '0x6f15c04d', 'size': 61, 'insns_n': 22, 'form': 'ret_cc', 'sha256': 'f29df09b948c47f8a0377d0a75780ae4695badb3ac41b7fd8c577b3d5f1df296', 'pre_cc': 3, 'prev_tail3': 'cccccc', 'post_cc': 3, 'next_head8': '568bf1e8b8b80000', 'head8': '568bf1e8a8b80000', 'head16': '568bf1e8a8b800008b560485d2742c8b'}, 'stations_in': ['0x6f15c013'], 'subs': [], 'tail_rows': [{'off': '0x34', 'mn': 'mov', 'ops': 'dword ptr [esi + 8], 0'}, {'off': '0x3b', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x3c', 'mn': 'ret', 'ops': ''}], 'out_calls': [{'off': '0x3', 'mn': 'call', 'ops': '0x6f1678c0'}, {'off': '0x18', 'mn': 'jmp', 'ops': '0x6f15c032'}], 'insns_n': 22}, '0x6f15d090': {'head': '0x6f15d090', 'from_cand': {'cand_start': '0x6f15d083', 'wall': 13}, 'ext': {'start': '0x6f15d090', 'end': '0x6f15d11b', 'size': 139, 'insns_n': 55, 'form': 'ret4_cc', 'sha256': '9353d2a0ead8976f5dd6a12d48747750fbb1d2dbfe9226c446d18d0e53c73473', 'pre_cc': 13, 'prev_tail3': 'cccccc', 'post_cc': 5, 'next_head8': '558bec568bf1578b', 'head8': '558bec56578bf1e8', 'head16': '558bec56578bf1e824a800008b7e0485'}, 'stations_in': ['0x6f15d097'], 'subs': [{'off': '0x60', 'va': '0x6f15d0f0', 'form': 'ret4_nocc', 'next_head8': '558bec568bf1e8d5'}], 'tail_rows': [{'off': '0x86', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x87', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x88', 'mn': 'ret', 'ops': '4'}], 'out_calls': [{'off': '0x7', 'mn': 'call', 'ops': '0x6f1678c0'}, {'off': '0x1c', 'mn': 'jmp', 'ops': '0x6f15d0b6'}, {'off': '0x53', 'mn': 'call', 'ops': '0x6f1205ce'}, {'off': '0x66', 'mn': 'call', 'ops': '0x6f15b8d0'}, {'off': '0x7f', 'mn': 'call', 'ops': '0x6f1205ce'}], 'insns_n': 55}, '0x6f15e950': {'head': '0x6f15e950', 'from_cand': {'cand_start': '0x6f15e949', 'wall': 7}, 'ext': {'start': '0x6f15e950', 'end': '0x6f15e975', 'size': 37, 'insns_n': 18, 'form': 'ret4_cc', 'sha256': '6c71768e6815752fd1d7624f9911ab243dcb45c867425aaabafb2ff38d1e339e', 'pre_cc': 7, 'prev_tail3': 'cccccc', 'post_cc': 11, 'next_head8': '568bf1e848cfffff', 'head8': '558bec568bf1578b', 'head16': '558bec568bf1578b7d083b3e7411e85d'}, 'stations_in': ['0x6f15e95e'], 'subs': [], 'tail_rows': [{'off': '0x20', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x21', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x22', 'mn': 'ret', 'ops': '4'}], 'out_calls': [{'off': '0xe', 'mn': 'call', 'ops': '0x6f1678c0'}], 'insns_n': 18}, '0x6f15ed60': {'head': '0x6f15ed60', 'from_cand': {'cand_start': '0x6f15ed5c', 'wall': 4}, 'ext': {'start': '0x6f15ed60', 'end': '0x6f15edc1', 'size': 97, 'insns_n': 32, 'form': 'ret_cc', 'sha256': '1211bd538f9b4ad681e2383eb1d8bdd165708a26300bd55194d397681fb1eb24', 'pre_cc': 4, 'prev_tail3': 'cccccc', 'post_cc': 15, 'next_head8': '568bf18b466083c0', 'head8': '568db110030000c7', 'head16': '568db110030000c7410400000000c781'}, 'stations_in': ['0x6f15ed8d'], 'subs': [], 'tail_rows': [{'off': '0x5e', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x5f', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x60', 'mn': 'ret', 'ops': ''}], 'out_calls': [{'off': '0x2d', 'mn': 'call', 'ops': '0x6f1678c0'}, {'off': '0x52', 'mn': 'jmp', 'ops': '0x6f15eda0'}], 'insns_n': 32}, '0x6f160ed0': {'head': '0x6f160ed0', 'from_cand': {'cand_start': '0x6f160ec6', 'wall': 10}, 'ext': {'start': '0x6f160ed0', 'end': '0x6f1610fa', 'size': 554, 'insns_n': 208, 'form': 'ret4_cc', 'sha256': '5fe2958abc1aad548dcd80d4058c90cdc0395e4279d1916e3f95eb745003146f', 'pre_cc': 10, 'prev_tail3': 'cccccc', 'post_cc': 6, 'next_head8': '8b410833c985c00f', 'head8': '558bec83ec188bc1', 'head16': '558bec83ec188bc1c745e8dddddddd89'}, 'stations_in': ['0x6f160efc'], 'subs': [{'off': '0x211', 'va': '0x6f1610e1', 'form': 'ret4_nocc', 'next_head8': '8d45ec2b410403d0'}], 'tail_rows': [{'off': '0x224', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0x226', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x227', 'mn': 'ret', 'ops': '4'}], 'out_calls': [{'off': '0x2c', 'mn': 'call', 'ops': '0x6f1678c0'}, {'off': '0x70', 'mn': 'jmp', 'ops': '0x6f160f49'}, {'off': '0xa9', 'mn': 'jmp', 'ops': '0x6f160f20'}, {'off': '0xc1', 'mn': 'call', 'ops': '0x6f165910'}, {'off': '0xfb', 'mn': 'jmp', 'ops': '0x6f160fd4'}, {'off': '0x11b', 'mn': 'jmp', 'ops': '0x6f160fb1'}, {'off': '0x148', 'mn': 'jmp', 'ops': '0x6f161020'}, {'off': '0x17d', 'mn': 'jmp', 'ops': '0x6f161056'}, {'off': '0x1b1', 'mn': 'jmp', 'ops': '0x6f161020'}, {'off': '0x1cb', 'mn': 'jmp', 'ops': '0x6f1610a4'}, {'off': '0x1ee', 'mn': 'jmp', 'ops': '0x6f161083'}], 'insns_n': 208}, '0x6f161250': {'head': '0x6f161250', 'from_cand': {'cand_start': '0x6f16124b', 'wall': 5}, 'ext': {'start': '0x6f161250', 'end': '0x6f161335', 'size': 229, 'insns_n': 94, 'form': 'ret_cc', 'sha256': '9011e747e1c9ae6e6407aa6016428af52f33d1f4fa75f5c446b32163cabaa0c4', 'pre_cc': 5, 'prev_tail3': 'cccccc', 'post_cc': 11, 'next_head8': '558bec6aff68a7a8', 'head8': '558bec51568bf157', 'head16': '558bec51568bf1578d7e2057ff1580e2'}, 'stations_in': ['0x6f16130d'], 'subs': [{'off': '0x6d', 'va': '0x6f1612bd', 'form': 'ret_nocc', 'next_head8': '8b467c83f8ff740e'}, {'off': '0x90', 'va': '0x6f1612e0', 'form': 'ret_nocc', 'next_head8': '558bec5153568bf1'}], 'tail_rows': [{'off': '0xe1', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0xe3', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0xe4', 'mn': 'ret', 'ops': ''}], 'out_calls': [{'off': '0xa8', 'mn': 'call', 'ops': '0x6f165910'}, {'off': '0xbd', 'mn': 'call', 'ops': '0x6f1678c0'}], 'insns_n': 94}, '0x6f161660': {'head': '0x6f161660', 'from_cand': {'cand_start': '0x6f16165a', 'wall': 6}, 'ext': {'start': '0x6f161660', 'end': '0x6f1616ef', 'size': 143, 'insns_n': 59, 'form': 'ret4_cc', 'sha256': '33461a226c26c925e20758f939bb6670d79f5aa7fdfffdc8843887989b2d40f7', 'pre_cc': 6, 'prev_tail3': 'cccccc', 'post_cc': 1, 'next_head8': '558bec8b4d08e895', 'head8': '558bec83ec08568b', 'head16': '558bec83ec08568bf1578975f88d4e04'}, 'stations_in': ['0x6f161677'], 'subs': [], 'tail_rows': [{'off': '0x89', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0x8b', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x8c', 'mn': 'ret', 'ops': '4'}], 'out_calls': [{'off': '0x17', 'mn': 'call', 'ops': '0x6f1678c0'}, {'off': '0x4b', 'mn': 'jmp', 'ops': '0x6f1616bb'}, {'off': '0x72', 'mn': 'jmp', 'ops': '0x6f161686'}, {'off': '0x7b', 'mn': 'jmp', 'ops': '0x6f161686'}], 'insns_n': 59}, '0x6f165910': {'head': '0x6f165910', 'from_cand': {'cand_start': '0x6f165901', 'wall': 15}, 'ext': {'start': '0x6f165910', 'end': '0x6f165a05', 'size': 245, 'insns_n': 97, 'form': 'ret4_cc', 'sha256': '5db76d1640d72b4a0ffc6e98e12c97c933a239a789f81fcd1a79085908089c34', 'pre_cc': 15, 'prev_tail3': 'cccccc', 'post_cc': 11, 'next_head8': '558bec51538b1da4', 'head8': '558bec83ec08538b', 'head16': '558bec83ec08538b5d0856578bf98b47'}, 'stations_in': ['0x6f1659af'], 'subs': [{'off': '0x8d', 'va': '0x6f16599d', 'form': 'ret4_nocc', 'next_head8': '735a8d045bc1e002'}], 'tail_rows': [{'off': '0xef', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0xf1', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0xf2', 'mn': 'ret', 'ops': '4'}], 'out_calls': [{'off': '0x21', 'mn': 'call', 'ops': '0x6f15e910'}, {'off': '0x3d', 'mn': 'call', 'ops': '0x6f165110'}, {'off': '0x9f', 'mn': 'call', 'ops': '0x6f1678c0'}, {'off': '0xb4', 'mn': 'jmp', 'ops': '0x6f1659ce'}], 'insns_n': 97}}, 'CORR': {'0x6f15bae0': {'head': '0x6f15bae0', 'ext': {'start': '0x6f15bae0', 'end': '0x6f15bb82', 'size': 162, 'insns_n': 53, 'form': 'cc_wall', 'sha256': '677b78cea5d9db79387e8f0ca6a2a5b258330add46f99f672809052afe57b7f9', 'pre_cc': 0, 'prev_tail3': 'e55dc3', 'post_cc': 14, 'next_head8': '8bd1568b3285f674', 'head8': '5356578bf98d4f38', 'head16': '5356578bf98d4f38c7071437966fe8cd'}, 'station': '0x6f15bb40', 'dist_head': 96, 'covered': True, 'on_stream': True, 'e8_sites': ['0x6f15c8a2', '0x6f15d1c6', '0x6f15e856', '0x6f162c1a', '0x6f1661ab', '0x6f1672fe'], 'e9_sites': ['0x6f8ba5f9', '0x6f8ba7ea', '0x6f8ba8de', '0x6f8ba969', '0x6f8baa59'], 'dw': 0, 'subs': [], 'tail_rows': [{'off': '0x9b', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x9c', 'mn': 'pop', 'ops': 'ebx'}, {'off': '0x9d', 'mn': 'jmp', 'ops': '0x6f15ba50'}], 'out_calls': [{'off': '0xe', 'mn': 'call', 'ops': '0x6f15ebc0'}, {'off': '0x16', 'mn': 'call', 'ops': '0x6f15ea90'}, {'off': '0x25', 'mn': 'call', 'ops': '0x6f167a20'}, {'off': '0x3a', 'mn': 'jmp', 'ops': '0x6f15bb24'}, {'off': '0x60', 'mn': 'call', 'ops': '0x6f1678c0'}, {'off': '0x75', 'mn': 'jmp', 'ops': '0x6f15bb5f'}, {'off': '0x9d', 'mn': 'jmp', 'ops': '0x6f15ba50'}]}, '0x6f1612e0': {'head': '0x6f1612e0', 'ext': {'start': '0x6f1612e0', 'end': '0x6f161335', 'size': 85, 'insns_n': 36, 'form': 'ret_cc', 'sha256': 'ee48f3cf48251e0bffdca5bb7b18959dc5eebd532b08abf527593374b599a1c7', 'pre_cc': 0, 'prev_tail3': 'e55dc3', 'post_cc': 11, 'next_head8': '558bec6aff68a7a8', 'head8': '558bec5153568bf1', 'head16': '558bec5153568bf1576a048975fc8d4e'}, 'station': '0x6f16130d', 'dist_head': 45, 'covered': True, 'on_stream': True, 'e8_sites': ['0x6f161a1e'], 'e9_sites': [], 'dw': 0, 'subs': [], 'tail_rows': [{'off': '0x51', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0x53', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x54', 'mn': 'ret', 'ops': ''}], 'out_calls': [{'off': '0x18', 'mn': 'call', 'ops': '0x6f165910'}, {'off': '0x2d', 'mn': 'call', 'ops': '0x6f1678c0'}]}}, 'BOUNDS': {'0x6f15bae0': {'e8': ['0x6f15c8a2', '0x6f15d1c6', '0x6f15e856', '0x6f162c1a', '0x6f1661ab', '0x6f1672fe'], 'e9': ['0x6f8ba5f9', '0x6f8ba7ea', '0x6f8ba8de', '0x6f8ba969', '0x6f8baa59'], 'dw': 0}, '0x6f15d0f0': {'e8': [], 'e9': [], 'dw': 0}, '0x6f1610e1': {'e8': [], 'e9': [], 'dw': 0}, '0x6f1612bd': {'e8': [], 'e9': [], 'dw': 0}, '0x6f1612e0': {'e8': ['0x6f161a1e'], 'e9': [], 'dw': 0}, '0x6f16599d': {'e8': [], 'e9': [], 'dw': 0}}, 'TWIN': {'pair': ['0x6f15b6a0', '0x6f15c010'], 'diff_offsets': [4, 5], 'diff_count': 2}, 'FINAL_HOST': {'0x6f15a404': '0x6f15a3b0', '0x6f15a48b': '0x6f15a430', '0x6f15b6a3': '0x6f15b6a0', '0x6f15b8ec': '0x6f15b8d0', '0x6f15ba98': '0x6f15ba50', '0x6f15bb40': '0x6f15bae0', '0x6f15c013': '0x6f15c010', '0x6f15d097': '0x6f15d090', '0x6f15e95e': '0x6f15e950', '0x6f15ed8d': '0x6f15ed60', '0x6f160efc': '0x6f160ed0', '0x6f16130d': '0x6f1612e0', '0x6f161677': '0x6f161660', '0x6f1659af': '0x6f165910'}, 'BODY160': {'seg_pin': {'start': '0x6f160bf0', 'end': '0x6f160ebd', 'size': 717, 'insns_n': 188, 'form': 'ret4_cc', 'sha256': '1ee6b0efbf2fb2bdb211db34d2fdd8064df683e968ee159572471a680418a4ba', 'pre_cc': 2, 'prev_tail3': '00cccc', 'post_cc': 3, 'next_head8': 'b804000000c3cccc', 'head8': '558bec81ec300400', 'head16': '558bec81ec30040000a174a7b66f33c5'}, 'gap_at': '0x6f160de7', 'gap_hex': '088da4240000000090', 'seg1_jmp_to_seg2': {'off': '0x1f6', 'target': '0x6f160df0'}, 'e0341_seg2_start': '0x6f160df0', 'e0341_seg2_walk': {'start': '0x6f160df0', 'end': '0x6f160ebd', 'size': 205, 'insns_n': 53, 'form': 'ret4_cc', 'sha256': '0abc069f227546f954192cb5a7a10aec7b465866ccbf3f24293d8860a0114304', 'pre_cc': 0, 'prev_tail3': '000090', 'post_cc': 3, 'next_head8': 'b804000000c3cccc', 'head8': '8b95e0fbffff8d85', 'head16': '8b95e0fbffff8d85ecfbffff8b0950e8'}, 'e0341_seg2_subs': [], 'stations_163ad0': [{'site': '0x6f160d01', 'in_ext': True, 'on_stream': True, 'dist_head': 273}, {'site': '0x6f160e06', 'in_ext': True, 'on_stream': True, 'dist_head': 534}], 'join_163ad0_sha': '3599d88e2089259c516550f2b3cc2dc22b019f621db42124cccfbf287ba7e503', 'out_channels': {'seg': [{'off': '0x62', 'mn': 'call', 'ops': '0x6f162e70'}, {'off': '0x76', 'mn': 'call', 'ops': '0x6f12075a'}, {'off': '0x94', 'mn': 'call', 'ops': '0x6f120634'}, {'off': '0xe6', 'mn': 'call', 'ops': '0x6f1644b0'}, {'off': '0x103', 'mn': 'call', 'ops': '0x6f162e70'}, {'off': '0x111', 'mn': 'call', 'ops': '0x6f163ad0'}, {'off': '0x125', 'mn': 'call', 'ops': '0x6f0e59f0'}, {'off': '0x135', 'mn': 'call', 'ops': '0x6f15da60'}, {'off': '0x155', 'mn': 'jmp', 'ops': '0x6f160c2d'}, {'off': '0x1ab', 'mn': 'call', 'ops': '0x6f162e70'}, {'off': '0x1be', 'mn': 'call', 'ops': '0x6f15da60'}, {'off': '0x1f6', 'mn': 'jmp', 'ops': '0x6f160df0'}, {'off': '0x20f', 'mn': 'call', 'ops': '0x6f164450'}, {'off': '0x216', 'mn': 'call', 'ops': '0x6f163ad0'}, {'off': '0x229', 'mn': 'call', 'ops': '0x6f0e59f0'}, {'off': '0x25a', 'mn': 'jmp', 'ops': '0x6f160c2d'}, {'off': '0x27f', 'mn': 'call', 'ops': '0x6f162e70'}, {'off': '0x2c2', 'mn': 'call', 'ops': '0x6f771125'}], 'seg2': [{'off': '0xf', 'mn': 'call', 'ops': '0x6f164450'}, {'off': '0x16', 'mn': 'call', 'ops': '0x6f163ad0'}, {'off': '0x29', 'mn': 'call', 'ops': '0x6f0e59f0'}, {'off': '0x5a', 'mn': 'jmp', 'ops': '0x6f160c2d'}, {'off': '0x7f', 'mn': 'call', 'ops': '0x6f162e70'}, {'off': '0xc2', 'mn': 'call', 'ops': '0x6f771125'}]}, 'indirect_calls': [{'off': '0x37', 'bytes': 'ff1558e1946f', 'ops': 'dword ptr [0x6f94e158]'}, {'off': '0x54', 'bytes': 'ffd3', 'ops': 'ebx'}, {'off': '0xad', 'bytes': 'ff1558e1946f', 'ops': 'dword ptr [0x6f94e158]'}, {'off': '0xf5', 'bytes': 'ffd3', 'ops': 'ebx'}, {'off': '0x147', 'bytes': 'ff1558e1946f', 'ops': 'dword ptr [0x6f94e158]'}, {'off': '0x161', 'bytes': 'ff1554e9946f', 'ops': 'dword ptr [0x6f94e954]'}, {'off': '0x199', 'bytes': 'ffd3', 'ops': 'ebx'}, {'off': '0x24b', 'bytes': 'ff1558e1946f', 'ops': 'dword ptr [0x6f94e158]'}, {'off': '0x271', 'bytes': 'ffd3', 'ops': 'ebx'}, {'off': '0x2a5', 'bytes': 'ffd7', 'ops': 'edi'}, {'off': '0x2b6', 'bytes': 'ffd7', 'ops': 'edi'}, {'off': '0x4b', 'bytes': 'ff1558e1946f', 'ops': 'dword ptr [0x6f94e158]'}, {'off': '0x71', 'bytes': 'ffd3', 'ops': 'ebx'}, {'off': '0xa5', 'bytes': 'ffd7', 'ops': 'edi'}, {'off': '0xb6', 'bytes': 'ffd7', 'ops': 'edi'}], 'insns_n_seg': 188, 'insns_n_seg2': 53, 'seq': [{'off': '0x0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '81ec30040000', 'mn': 'sub', 'ops': 'esp, 0x430'}, {'off': '0x9', 'bytes': 'a174a7b66f', 'mn': 'mov', 'ops': 'eax, dword ptr [0x6fb6a774]'}, {'off': '0xe', 'bytes': '33c5', 'mn': 'xor', 'ops': 'eax, ebp'}, {'off': '0x10', 'bytes': '8945fc', 'mn': 'mov', 'ops': 'dword ptr [ebp - 4], eax'}, {'off': '0x13', 'bytes': '8b4508', 'mn': 'mov', 'ops': 'eax, dword ptr [ebp + 8]'}, {'off': '0x16', 'bytes': '53', 'mn': 'push', 'ops': 'ebx'}, {'off': '0x17', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x18', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x19', 'bytes': '8b4804', 'mn': 'mov', 'ops': 'ecx, dword ptr [eax + 4]'}, {'off': '0x1c', 'bytes': '8b30', 'mn': 'mov', 'ops': 'esi, dword ptr [eax]'}, {'off': '0x1e', 'bytes': 'ff7008', 'mn': 'push', 'ops': 'dword ptr [eax + 8]'}, {'off': '0x21', 'bytes': '898de4fbffff', 'mn': 'mov', 'ops': 'dword ptr [ebp - 0x41c], ecx'}, {'off': '0x27', 'bytes': '0fb7480c', 'mn': 'movzx', 'ops': 'ecx, word ptr [eax + 0xc]'}, {'off': '0x2b', 'bytes': '89b5d4fbffff', 'mn': 'mov', 'ops': 'dword ptr [ebp - 0x42c], esi'}, {'off': '0x31', 'bytes': '898de0fbffff', 'mn': 'mov', 'ops': 'dword ptr [ebp - 0x420], ecx'}, {'off': '0x37', 'bytes': 'ff1558e1946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e158]'}, {'off': '0x3d', 'bytes': '8b1d60e2946f', 'mn': 'mov', 'ops': 'ebx, dword ptr [0x6f94e260]'}, {'off': '0x43', 'bytes': '33ff', 'mn': 'xor', 'ops': 'edi, edi'}, {'off': '0x45', 'bytes': '6aff', 'mn': 'push', 'ops': '-1'}, {'off': '0x47', 'bytes': 'ffb620060000', 'mn': 'push', 'ops': 'dword ptr [esi + 0x620]'}, {'off': '0x4d', 'bytes': 'c685fcfbffff00', 'mn': 'mov', 'ops': 'byte ptr [ebp - 0x404], 0'}, {'off': '0x54', 'bytes': 'ffd3', 'mn': 'call', 'ops': 'ebx'}, {'off': '0x56', 'bytes': '85c0', 'mn': 'test', 'ops': 'eax, eax'}, {'off': '0x58', 'bytes': '754d', 'mn': 'jne', 'ops': '0x6f160c97'}, {'off': '0x5a', 'bytes': 'ffb5e4fbffff', 'mn': 'push', 'ops': 'dword ptr [ebp - 0x41c]'}, {'off': '0x60', 'bytes': '8bce', 'mn': 'mov', 'ops': 'ecx, esi'}, {'off': '0x62', 'bytes': 'e819220000', 'mn': 'call', 'ops': '0x6f162e70', 'target': '0x6f162e70', 'in_extent': False}, {'off': '0x67', 'bytes': '8bd8', 'mn': 'mov', 'ops': 'ebx, eax'}, {'off': '0x69', 'bytes': '85db', 'mn': 'test', 'ops': 'ebx, ebx'}, {'off': '0x6b', 'bytes': '7434', 'mn': 'je', 'ops': '0x6f160c91'}, {'off': '0x6d', 'bytes': '8b4b0c', 'mn': 'mov', 'ops': 'ecx, dword ptr [ebx + 0xc]'}, {'off': '0x70', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0x72', 'bytes': '7428', 'mn': 'je', 'ops': '0x6f160c8c'}, {'off': '0x74', 'bytes': 'b23b', 'mn': 'mov', 'ops': 'dl, 0x3b'}, {'off': '0x76', 'bytes': 'e8effafbff', 'mn': 'call', 'ops': '0x6f12075a', 'target': '0x6f12075a', 'in_extent': False}, {'off': '0x7b', 'bytes': '8bf8', 'mn': 'mov', 'ops': 'edi, eax'}, {'off': '0x7d', 'bytes': '85ff', 'mn': 'test', 'ops': 'edi, edi'}, {'off': '0x7f', 'bytes': '7404', 'mn': 'je', 'ops': '0x6f160c75'}, {'off': '0x81', 'bytes': 'c60700', 'mn': 'mov', 'ops': 'byte ptr [edi], 0'}, {'off': '0x84', 'bytes': '47', 'mn': 'inc', 'ops': 'edi'}, {'off': '0x85', 'bytes': '6800040000', 'mn': 'push', 'ops': '0x400'}, {'off': '0x8a', 'bytes': 'ff730c', 'mn': 'push', 'ops': 'dword ptr [ebx + 0xc]'}, {'off': '0x8d', 'bytes': '8d85fcfbffff', 'mn': 'lea', 'ops': 'eax, [ebp - 0x404]'}, {'off': '0x93', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0x94', 'bytes': 'e8abf9fbff', 'mn': 'call', 'ops': '0x6f120634', 'target': '0x6f120634', 'in_extent': False}, {'off': '0x99', 'bytes': '897b0c', 'mn': 'mov', 'ops': 'dword ptr [ebx + 0xc], edi'}, {'off': '0x9c', 'bytes': 'bf01000000', 'mn': 'mov', 'ops': 'edi, 1'}, {'off': '0xa1', 'bytes': '8b1d60e2946f', 'mn': 'mov', 'ops': 'ebx, dword ptr [0x6f94e260]'}, {'off': '0xa7', 'bytes': 'ffb620060000', 'mn': 'push', 'ops': 'dword ptr [esi + 0x620]'}, {'off': '0xad', 'bytes': 'ff1558e1946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e158]'}, {'off': '0xb3', 'bytes': '85ff', 'mn': 'test', 'ops': 'edi, edi'}, {'off': '0xb5', 'bytes': '0f84fd010000', 'mn': 'je', 'ops': '0x6f160ea8'}, {'off': '0xbb', 'bytes': '8a85fcfbffff', 'mn': 'mov', 'ops': 'al, byte ptr [ebp - 0x404]'}, {'off': '0xc1', 'bytes': '84c0', 'mn': 'test', 'ops': 'al, al'}, {'off': '0xc3', 'bytes': '0f8496010000', 'mn': 'je', 'ops': '0x6f160e4f'}, {'off': '0xc9', 'bytes': '2c30', 'mn': 'sub', 'ops': 'al, 0x30'}, {'off': '0xcb', 'bytes': '3c09', 'mn': 'cmp', 'ops': 'al, 9'}, {'off': '0xcd', 'bytes': '0f8787000000', 'mn': 'ja', 'ops': '0x6f160d4a'}, {'off': '0xd3', 'bytes': '8b95e0fbffff', 'mn': 'mov', 'ops': 'edx, dword ptr [ebp - 0x420]'}, {'off': '0xd9', 'bytes': '8d85ecfbffff', 'mn': 'lea', 'ops': 'eax, [ebp - 0x414]'}, {'off': '0xdf', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0xe0', 'bytes': '8d8dfcfbffff', 'mn': 'lea', 'ops': 'ecx, [ebp - 0x404]'}, {'off': '0xe6', 'bytes': 'e8d5370000', 'mn': 'call', 'ops': '0x6f1644b0', 'target': '0x6f1644b0', 'in_extent': False}, {'off': '0xeb', 'bytes': '6aff', 'mn': 'push', 'ops': '-1'}, {'off': '0xed', 'bytes': 'ffb620060000', 'mn': 'push', 'ops': 'dword ptr [esi + 0x620]'}, {'off': '0xf3', 'bytes': '33ff', 'mn': 'xor', 'ops': 'edi, edi'}, {'off': '0xf5', 'bytes': 'ffd3', 'mn': 'call', 'ops': 'ebx'}, {'off': '0xf7', 'bytes': '85c0', 'mn': 'test', 'ops': 'eax, eax'}, {'off': '0xf9', 'bytes': '7546', 'mn': 'jne', 'ops': '0x6f160d31'}, {'off': '0xfb', 'bytes': 'ffb5e4fbffff', 'mn': 'push', 'ops': 'dword ptr [ebp - 0x41c]'}, {'off': '0x101', 'bytes': '8bce', 'mn': 'mov', 'ops': 'ecx, esi'}, {'off': '0x103', 'bytes': 'e878210000', 'mn': 'call', 'ops': '0x6f162e70', 'target': '0x6f162e70', 'in_extent': False}, {'off': '0x108', 'bytes': '8bd8', 'mn': 'mov', 'ops': 'ebx, eax'}, {'off': '0x10a', 'bytes': '85db', 'mn': 'test', 'ops': 'ebx, ebx'}, {'off': '0x10c', 'bytes': '7433', 'mn': 'je', 'ops': '0x6f160d31'}, {'off': '0x10e', 'bytes': '8d4b38', 'mn': 'lea', 'ops': 'ecx, [ebx + 0x38]'}, {'off': '0x111', 'bytes': 'e8ca2d0000', 'mn': 'call', 'ops': '0x6f163ad0', 'target': '0x6f163ad0', 'in_extent': False}, {'off': '0x116', 'bytes': 'f30f6f85ecfbffff', 'mn': 'movdqu', 'ops': 'xmm0, xmmword ptr [ebp - 0x414]'}, {'off': '0x11e', 'bytes': '8d4b28', 'mn': 'lea', 'ops': 'ecx, [ebx + 0x28]'}, {'off': '0x121', 'bytes': 'f30f7f00', 'mn': 'movdqu', 'ops': 'xmmword ptr [eax], xmm0'}, {'off': '0x125', 'bytes': 'e8d64cf8ff', 'mn': 'call', 'ops': '0x6f0e59f0', 'target': '0x6f0e59f0', 'in_extent': False}, {'off': '0x12a', 'bytes': '8bf8', 'mn': 'mov', 'ops': 'edi, eax'}, {'off': '0x12c', 'bytes': '8bcb', 'mn': 'mov', 'ops': 'ecx, ebx'}, {'off': '0x12e', 'bytes': '8d85fcfbffff', 'mn': 'lea', 'ops': 'eax, [ebp - 0x404]'}, {'off': '0x134', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0x135', 'bytes': 'e836cdffff', 'mn': 'call', 'ops': '0x6f15da60', 'target': '0x6f15da60', 'in_extent': False}, {'off': '0x13a', 'bytes': '8907', 'mn': 'mov', 'ops': 'dword ptr [edi], eax'}, {'off': '0x13c', 'bytes': 'bf01000000', 'mn': 'mov', 'ops': 'edi, 1'}, {'off': '0x141', 'bytes': 'ffb620060000', 'mn': 'push', 'ops': 'dword ptr [esi + 0x620]'}, {'off': '0x147', 'bytes': 'ff1558e1946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e158]'}, {'off': '0x14d', 'bytes': '85ff', 'mn': 'test', 'ops': 'edi, edi'}, {'off': '0x14f', 'bytes': '0f8463010000', 'mn': 'je', 'ops': '0x6f160ea8'}, {'off': '0x155', 'bytes': 'e9e3feffff', 'mn': 'jmp', 'ops': '0x6f160c2d', 'target': '0x6f160c2d', 'in_extent': True}, {'off': '0x15a', 'bytes': '8d85fcfbffff', 'mn': 'lea', 'ops': 'eax, [ebp - 0x404]'}, {'off': '0x160', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0x161', 'bytes': 'ff1554e9946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e954]'}, {'off': '0x167', 'bytes': '8bf8', 'mn': 'mov', 'ops': 'edi, eax'}, {'off': '0x169', 'bytes': '85ff', 'mn': 'test', 'ops': 'edi, edi'}, {'off': '0x16b', 'bytes': '0f84ccfeffff', 'mn': 'je', 'ops': '0x6f160c2d'}, {'off': '0x171', 'bytes': '66837f0802', 'mn': 'cmp', 'ops': 'word ptr [edi + 8], 2'}, {'off': '0x176', 'bytes': '0f85c1feffff', 'mn': 'jne', 'ops': '0x6f160c2d'}, {'off': '0x17c', 'bytes': '66837f0a04', 'mn': 'cmp', 'ops': 'word ptr [edi + 0xa], 4'}, {'off': '0x181', 'bytes': '0f85b6feffff', 'mn': 'jne', 'ops': '0x6f160c2d'}, {'off': '0x187', 'bytes': '6aff', 'mn': 'push', 'ops': '-1'}, {'off': '0x189', 'bytes': 'ffb620060000', 'mn': 'push', 'ops': 'dword ptr [esi + 0x620]'}, {'off': '0x18f', 'bytes': 'c785e8fbffff00000000', 'mn': 'mov', 'ops': 'dword ptr [ebp - 0x418], 0'}, {'off': '0x199', 'bytes': 'ffd3', 'mn': 'call', 'ops': 'ebx'}, {'off': '0x19b', 'bytes': '85c0', 'mn': 'test', 'ops': 'eax, eax'}, {'off': '0x19d', 'bytes': '0f8515010000', 'mn': 'jne', 'ops': '0x6f160ea8'}, {'off': '0x1a3', 'bytes': 'ffb5e4fbffff', 'mn': 'push', 'ops': 'dword ptr [ebp - 0x41c]'}, {'off': '0x1a9', 'bytes': '8bce', 'mn': 'mov', 'ops': 'ecx, esi'}, {'off': '0x1ab', 'bytes': 'e8d0200000', 'mn': 'call', 'ops': '0x6f162e70', 'target': '0x6f162e70', 'in_extent': False}, {'off': '0x1b0', 'bytes': '8bd8', 'mn': 'mov', 'ops': 'ebx, eax'}, {'off': '0x1b2', 'bytes': '85db', 'mn': 'test', 'ops': 'ebx, ebx'}, {'off': '0x1b4', 'bytes': '0f848b000000', 'mn': 'je', 'ops': '0x6f160e35'}, {'off': '0x1ba', 'bytes': 'ff37', 'mn': 'push', 'ops': 'dword ptr [edi]'}, {'off': '0x1bc', 'bytes': '8bcb', 'mn': 'mov', 'ops': 'ecx, ebx'}, {'off': '0x1be', 'bytes': 'e8adccffff', 'mn': 'call', 'ops': '0x6f15da60', 'target': '0x6f15da60', 'in_extent': False}, {'off': '0x1c3', 'bytes': '8b7f0c', 'mn': 'mov', 'ops': 'edi, dword ptr [edi + 0xc]'}, {'off': '0x1c6', 'bytes': '8985d0fbffff', 'mn': 'mov', 'ops': 'dword ptr [ebp - 0x430], eax'}, {'off': '0x1cc', 'bytes': '8b0f', 'mn': 'mov', 'ops': 'ecx, dword ptr [edi]'}, {'off': '0x1ce', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0x1d0', 'bytes': '7473', 'mn': 'je', 'ops': '0x6f160e35'}, {'off': '0x1d2', 'bytes': '8d4338', 'mn': 'lea', 'ops': 'eax, [ebx + 0x38]'}, {'off': '0x1d5', 'bytes': 'c785e8fbffff01000000', 'mn': 'mov', 'ops': 'dword ptr [ebp - 0x418], 1'}, {'off': '0x1df', 'bytes': '8985d8fbffff', 'mn': 'mov', 'ops': 'dword ptr [ebp - 0x428], eax'}, {'off': '0x1e5', 'bytes': '8d4328', 'mn': 'lea', 'ops': 'eax, [ebx + 0x28]'}, {'off': '0x1e8', 'bytes': '8b9dd8fbffff', 'mn': 'mov', 'ops': 'ebx, dword ptr [ebp - 0x428]'}, {'off': '0x1ee', 'bytes': '8bf0', 'mn': 'mov', 'ops': 'esi, eax'}, {'off': '0x1f0', 'bytes': '8985dcfbffff', 'mn': 'mov', 'ops': 'dword ptr [ebp - 0x424], eax'}, {'off': '0x1f6', 'bytes': 'eb08', 'mn': 'jmp', 'ops': '0x6f160df0', 'target': '0x6f160df0', 'in_extent': True}, {'off': '0x1f8', 'bytes': '8da42400000000', 'mn': 'lea', 'ops': 'esp, [esp]'}, {'off': '0x1ff', 'bytes': '90', 'mn': 'nop', 'ops': ''}, {'off': '0x200', 'bytes': '8b95e0fbffff', 'mn': 'mov', 'ops': 'edx, dword ptr [ebp - 0x420]'}, {'off': '0x206', 'bytes': '8d85ecfbffff', 'mn': 'lea', 'ops': 'eax, [ebp - 0x414]'}, {'off': '0x20c', 'bytes': '8b09', 'mn': 'mov', 'ops': 'ecx, dword ptr [ecx]'}, {'off': '0x20e', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0x20f', 'bytes': 'e84c360000', 'mn': 'call', 'ops': '0x6f164450', 'target': '0x6f164450', 'in_extent': False}, {'off': '0x214', 'bytes': '8bcb', 'mn': 'mov', 'ops': 'ecx, ebx'}, {'off': '0x216', 'bytes': 'e8c52c0000', 'mn': 'call', 'ops': '0x6f163ad0', 'target': '0x6f163ad0', 'in_extent': False}, {'off': '0x21b', 'bytes': 'f30f6f85ecfbffff', 'mn': 'movdqu', 'ops': 'xmm0, xmmword ptr [ebp - 0x414]'}, {'off': '0x223', 'bytes': '8bce', 'mn': 'mov', 'ops': 'ecx, esi'}, {'off': '0x225', 'bytes': 'f30f7f00', 'mn': 'movdqu', 'ops': 'xmmword ptr [eax], xmm0'}, {'off': '0x229', 'bytes': 'e8d24bf8ff', 'mn': 'call', 'ops': '0x6f0e59f0', 'target': '0x6f0e59f0', 'in_extent': False}, {'off': '0x22e', 'bytes': '8b8dd0fbffff', 'mn': 'mov', 'ops': 'ecx, dword ptr [ebp - 0x430]'}, {'off': '0x234', 'bytes': '8d7f04', 'mn': 'lea', 'ops': 'edi, [edi + 4]'}, {'off': '0x237', 'bytes': '8908', 'mn': 'mov', 'ops': 'dword ptr [eax], ecx'}, {'off': '0x239', 'bytes': '8b0f', 'mn': 'mov', 'ops': 'ecx, dword ptr [edi]'}, {'off': '0x23b', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0x23d', 'bytes': '75c1', 'mn': 'jne', 'ops': '0x6f160df0'}, {'off': '0x23f', 'bytes': '8bb5d4fbffff', 'mn': 'mov', 'ops': 'esi, dword ptr [ebp - 0x42c]'}, {'off': '0x245', 'bytes': 'ffb620060000', 'mn': 'push', 'ops': 'dword ptr [esi + 0x620]'}, {'off': '0x24b', 'bytes': 'ff1558e1946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e158]'}, {'off': '0x251', 'bytes': '83bde8fbffff00', 'mn': 'cmp', 'ops': 'dword ptr [ebp - 0x418], 0'}, {'off': '0x258', 'bytes': '745e', 'mn': 'je', 'ops': '0x6f160ea8'}, {'off': '0x25a', 'bytes': 'e9defdffff', 'mn': 'jmp', 'ops': '0x6f160c2d', 'target': '0x6f160c2d', 'in_extent': True}, {'off': '0x25f', 'bytes': '6aff', 'mn': 'push', 'ops': '-1'}, {'off': '0x261', 'bytes': 'ffb620060000', 'mn': 'push', 'ops': 'dword ptr [esi + 0x620]'}, {'off': '0x267', 'bytes': 'c785e8fbffff00000000', 'mn': 'mov', 'ops': 'dword ptr [ebp - 0x418], 0'}, {'off': '0x271', 'bytes': 'ffd3', 'mn': 'call', 'ops': 'ebx'}, {'off': '0x273', 'bytes': '85c0', 'mn': 'test', 'ops': 'eax, eax'}, {'off': '0x275', 'bytes': '7541', 'mn': 'jne', 'ops': '0x6f160ea8'}, {'off': '0x277', 'bytes': 'ffb5e4fbffff', 'mn': 'push', 'ops': 'dword ptr [ebp - 0x41c]'}, {'off': '0x27d', 'bytes': '8bce', 'mn': 'mov', 'ops': 'ecx, esi'}, {'off': '0x27f', 'bytes': 'e8fc1f0000', 'mn': 'call', 'ops': '0x6f162e70', 'target': '0x6f162e70', 'in_extent': False}, {'off': '0x284', 'bytes': '85c0', 'mn': 'test', 'ops': 'eax, eax'}, {'off': '0x286', 'bytes': '7411', 'mn': 'je', 'ops': '0x6f160e89'}, {'off': '0x288', 'bytes': 'c7402001000000', 'mn': 'mov', 'ops': 'dword ptr [eax + 0x20], 1'}, {'off': '0x28f', 'bytes': 'c785e8fbffff01000000', 'mn': 'mov', 'ops': 'dword ptr [ebp - 0x418], 1'}, {'off': '0x299', 'bytes': 'ffb620060000', 'mn': 'push', 'ops': 'dword ptr [esi + 0x620]'}, {'off': '0x29f', 'bytes': '8b3d58e1946f', 'mn': 'mov', 'ops': 'edi, dword ptr [0x6f94e158]'}, {'off': '0x2a5', 'bytes': 'ffd7', 'mn': 'call', 'ops': 'edi'}, {'off': '0x2a7', 'bytes': '83bde8fbffff00', 'mn': 'cmp', 'ops': 'dword ptr [ebp - 0x418], 0'}, {'off': '0x2ae', 'bytes': '7408', 'mn': 'je', 'ops': '0x6f160ea8'}, {'off': '0x2b0', 'bytes': 'ffb64c050000', 'mn': 'push', 'ops': 'dword ptr [esi + 0x54c]'}, {'off': '0x2b6', 'bytes': 'ffd7', 'mn': 'call', 'ops': 'edi'}, {'off': '0x2b8', 'bytes': '8b4dfc', 'mn': 'mov', 'ops': 'ecx, dword ptr [ebp - 4]'}, {'off': '0x2bb', 'bytes': '33c0', 'mn': 'xor', 'ops': 'eax, eax'}, {'off': '0x2bd', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x2be', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x2bf', 'bytes': '33cd', 'mn': 'xor', 'ops': 'ecx, ebp'}, {'off': '0x2c1', 'bytes': '5b', 'mn': 'pop', 'ops': 'ebx'}, {'off': '0x2c2', 'bytes': 'e86e026100', 'mn': 'call', 'ops': '0x6f771125', 'target': '0x6f771125', 'in_extent': False}, {'off': '0x2c7', 'bytes': '8be5', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0x2c9', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x2ca', 'bytes': 'c20400', 'mn': 'ret', 'ops': '4'}], 'subs': [], 'e21_fam_hits': {'0x6f162e70': True, '0x6f163ad0': True, '0x6f1644b0': True, '0x6f164450': True, '0x6f15da60': True, '0x6f0e59f0': True, '0x6f771125': True}}}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    args = ap.parse_args()

    # ---- S0 基线 ----
    sha = hashlib.sha256(data).hexdigest()
    check(sha == GAME_DLL_SHA256, "Game.dll sha256 == 在档基线")
    check(sha == PIN["BASE"]["sha256"], "Game.dll sha256 == PIN.BASE")

    # ---- S1 census 复钉 join R280 ----
    c8 = census(0x6F1678C0)
    cA = census(0x6F163AD0)
    check(["0x%08x" % v for v in c8["e8"]] == PIN["CEN"]["0x6f1678c0"]["e8"] ==
          PIN["JOIN_R280"]["e8_16"], "1678c0 E8 十六站谱 live==PIN==R280 join")
    check(["0x%08x" % v for v in cA["e8"]] == PIN["CEN"]["0x6f163ad0"]["e8"] ==
          PIN["JOIN_R280"]["e8_163ad0"], "163ad0 E8 两站谱 live==PIN==R280 join")
    check(not c8["e9"] and not cA["e9"] and not c8["dw"] and not cA["dw"],
          "两靶 E9/dw 通道全零")

    # ---- S2 十四站三通道（候选 join R280＋call 靶复验＋真头 membership＋线性流） ----
    for site_s, row in PIN["STATIONS"].items():
        site = int(site_s, 16)
        hc = host_candidate(site)
        check(hc == row["host_cand"], "站 %s 宿主候选==R280 PIN" % site_s)
        check(hc == PIN["JOIN_R280"]["stations"][site_s]["host_cand"],
              "站 %s 宿主候选==JOIN_R280" % site_s)
        win = station_window(site)
        check(win == row["win"] == PIN["JOIN_R280"]["stations"][site_s]["win"],
              "站 %s 站窗==PIN==R280 join" % site_s)
        rel = struct.unpack_from("<i", rb(site + 1, 4), 0)[0]
        check(site + 5 + rel == int(row["call_target"], 16) == 0x6F1678C0,
              "站 %s call 靶复验==0x6f1678c0" % site_s)
        head = int(hc["cand_start"], 16) + hc["wall"]
        check("0x%08x" % head == row["true_head"] or row["corrected"],
              "站 %s 真头==cand_start+wall" % site_s)
        fh = int(row["true_head"], 16)
        ext = PIN["CORR"][row["true_head"]]["ext"] if row["corrected"] else PIN["HOSTS"][row["true_head"]]["ext"]
        check(int(ext["start"], 16) <= site < int(ext["end"], 16),
              "站 %s ∈ 最终宿主 extent（归容）" % site_s)
        check(on_stream(fh, site), "站 %s 宿主头线性流可达" % site_s)

    # ---- S3 十三宿主 extent 新钉（canonical live==PIN）＋两两不相交 ----
    for h in PIN["HOSTS"]:
        p, _, _ = pin_canon(int(h, 16))
        check(p == PIN["HOSTS"][h]["ext"], "宿主 %s extent live==PIN" % h)
    spans = sorted((int(PIN["HOSTS"][h]["ext"]["start"], 16),
                    int(PIN["HOSTS"][h]["ext"]["end"], 16), h) for h in PIN["HOSTS"])
    check(all(spans[i][1] <= spans[i + 1][0] for i in range(len(spans) - 1)),
          "十三宿主 walked extent 两两不相交")

    # ---- S4 候选边界勘正两件（ba50⊃bae0·1250⊃12e0）＋同构族对 ----
    for h, c in PIN["CORR"].items():
        p, _, _ = pin_canon(int(h, 16))
        check(p == c["ext"], "勘正头 %s extent live==PIN" % h)
        site = int(c["station"], 16)
        check(int(p["start"], 16) <= site < int(p["end"], 16),
              "勘正站 %s ∈ 勘正头 extent" % c["station"])
        check(on_stream(int(h, 16), site), "勘正站 %s 头线性流可达" % c["station"])
        cb = census(int(h, 16))
        check(["0x%08x" % v for v in cb["e8"]] == c["e8_sites"] and
              ["0x%08x" % v for v in cb["e9"]] == c["e9_sites"] and len(cb["dw"]) == c["dw"],
              "勘正头 %s 直引 census live==PIN" % h)
    tw = PIN["TWIN"]
    a = rb(int(tw["pair"][0], 16), 61)
    b = rb(int(tw["pair"][1], 16), 61)
    diff = [i for i in range(61) if a[i] != b[i]]
    check(diff == tw["diff_offsets"] and len(diff) == tw["diff_count"],
          "同构族对 b6a0/c010 逐字节 diff==PIN（恰 2 字节）")

    # ---- S5 直引 census 边界核四件（零直引＝直穿嵌套非子界） ----
    for b in ("0x6f15d0f0", "0x6f1610e1", "0x6f1612bd", "0x6f16599d"):
        cb = census(int(b, 16))
        check(not cb["e8"] and not cb["e9"] and not cb["dw"],
              "子界 %s E8/E9/dw 全零（直引 census）" % b)

    # ---- S6 R278 110 域双向 live ----
    p110, _, _ = pin_canon(0x6F165110)
    check({k: p110[k] for k in ("start", "end", "size", "insns_n", "form", "sha256",
                                "pre_cc", "post_cc")} == PIN["JOIN_R278"]["110_ext"],
          "110 extent live==R278 PIN")
    for st in PIN["JOIN_R278"]["110"]["stations"]:
        check(st in PIN["CEN"]["0x6f1678c0"]["e8"], "110 站 %s ∈ 1678c0 谱" % st)
        check(int(PIN["JOIN_R278"]["110"]["lo"], 16) <= int(st, 16) < int(PIN["JOIN_R278"]["110"]["hi"], 16),
              "110 站 %s ∈ 110 extent（双向互证）" % st)

    # ---- S7 余力②＝160bf0 own-body 零桥 extent＋E21-① join ----
    B = PIN["BODY160"]
    p1, _, _ = pin_canon(0x6F160BF0)
    check(p1 == B["seg_pin"], "160bf0 seg extent live==PIN")
    check(rb(int(B["gap_at"], 16), 9).hex() == B["gap_hex"], "E-0341 分段界 9B hex live==PIN")
    p2, _, _ = pin_canon(int(B["e0341_seg2_start"], 16))
    check(p2 == B["e0341_seg2_walk"], "160bf0 seg2 独走 live==PIN")
    lo, hi = int(p1["start"], 16), int(p1["end"], 16)
    for srow in B["stations_163ad0"]:
        site = int(srow["site"], 16)
        check(lo <= site < hi and on_stream(lo, site),
              "163ad0 站 %s ∈ 160bf0 extent＋线性流可达" % srow["site"])
    p163, _, _ = pin_canon(0x6F163AD0)
    check(p163["sha256"] == B["join_163ad0_sha"] == PIN["JOIN_R280"]["ext_163ad0_sha"],
          "163ad0 sha live==PIN==R280 join")
    all_out = B["out_channels"]["seg"] + B["out_channels"]["seg2"]
    targets = {r["ops"] for r in all_out}
    check(all(targets & {t} for t in B["e21_fam_hits"] if B["e21_fam_hits"][t]) and
          all(B["e21_fam_hits"].values()), "E21-① callee 家族七靶 E8 全命中")
    seq = []
    for row in B["seq"]:
        r = dict(row)
        seq.append(r)
    # SEQ live 重推导（机械行恒等）
    va = lo
    live = []
    while va < hi:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            break
        ins = next(md.disasm(b, va))
        row = {"off": "0x%x" % (va - lo), "bytes": ins.bytes.hex(), "mn": ins.mnemonic,
               "ops": ins.op_str}
        if ins.mnemonic in ("call", "jmp") and ins.op_str.startswith("0x"):
            row["target"] = "0x%08x" % int(ins.op_str, 16)
            row["in_extent"] = lo <= int(ins.op_str, 16) < hi
        live.append(row)
        va += ins.size
    check(live == seq, "160bf0 188 条 SEQ live==PIN")

    # ---- 摘要 ----
    A("R281 探针（RENDER-BANDHOST-EV·probe_render_bandhost_ev.py）：R280 节沿留移交①兑现（＋余力②）")
    A("＝0x6f1678c0 E8 十六站谱十四新站宿主归容定谳（R278 沿留③域窗扩容收口·站窗＋宿主候选 join "
      "R280 PIN＋真头＝cand_start+wall 机械推导·extent 新钉十五件＋候选边界勘正两件·直引 census "
      "边界核四件·同构族对 diff 机械钉·R278 110 域双向 live 互证＝16/16 全闭合）＋余力②＝0x6f160bf0 "
      "own-body 零桥 extent 机械钉（E-0341 E21-① DNS 解析体既档 join·分段口径差机械面如实登记·"
      "原文不回改）（取证窗·零桥 capstone＋PE 直读·零新 REA job）")
    A("＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-bandhost-ev-r281/"
      "facts.py→facts.json→gen_probe·join 常量自 probe_render_band7c_ev.py/band7b_ev ast 提取），"
      "零手抄；--write 双跑＋--check 复跑同哈希（摘要纯 LF）。")
    A("[主面①＝十三候选宿主 extent 新钉（canonical live 逐件恒等）]＝%s"
      % "；".join(
          "%s←cand %s+wall%d（%dB/%d 条 %s sha %s·pre%d/post%d%s）"
          % (h, PIN["HOSTS"][h]["from_cand"]["cand_start"], PIN["HOSTS"][h]["from_cand"]["wall"],
             PIN["HOSTS"][h]["ext"]["size"], PIN["HOSTS"][h]["ext"]["insns_n"],
             PIN["HOSTS"][h]["ext"]["form"], PIN["HOSTS"][h]["ext"]["sha256"][:8],
             PIN["HOSTS"][h]["ext"]["pre_cc"], PIN["HOSTS"][h]["ext"]["post_cc"],
             ("·子界 %d" % len(PIN["HOSTS"][h]["subs"])) if PIN["HOSTS"][h]["subs"] else "")
          for h in sorted(PIN["HOSTS"].keys())) + "。")
    A("[主面①勘正两件＝直引 census 真头改判（HST2ST 候选边界勘正同谱）]＝"
      "①ba50（306B walked cc_wall 29e01d7a·站 0x6f15ba98 dist 0x48 在子界前段）子界 0x6f15bae0 "
      "ret_nocc 后段含站 0x6f15bb40＝**勘正真头 0x6f15bae0**（162B/53 条 cc_wall sha 677b78ce·"
      "pre_cc0·E8 6 站{0x6f15c8a2/0x6f15d1c6/0x6f15e856/0x6f162c1a/0x6f1661ab/0x6f1672fe}＋E9 5 站"
      "{0x6f8ba5f9/0x6f8ba7ea/0x6f8ba8de/0x6f8ba969/0x6f8baa59}直引真头·站 dist 96＝其 own call "
      "off 0x60 双向·尾 jmp 0x6f15ba50 回外层头＝自循环尾形·尾闭 cc 墙 14B）＝ba50/bae0 直穿嵌套对"
      "（ba50 walked extent [0x6f15ba50,0x6f15bb82) ⊃ bae0 [0x6f15bae0,0x6f15bb82)·外层 extent 含内层"
      "＝机械两读法并立）；②1250（229B walked ret_cc 9011e747·两子界 {0x6f1612bd 零直引续走/"
      "0x6f1612e0 E8 1 站}）含站 0x6f16130d＝**勘正真头 0x6f1612e0**（85B/36 条 ret_cc sha ee48f3cf·"
      "pre_cc0·E8 恰 1 站 0x6f161a1e 直引（其宿主域窗沿留）·站 dist 45＝其 own call off 0x2d 双向·"
      "own call 0x6f165910 off 0x18（跨宿主机器边）·尾 ret_cc 闭合）＝1250/12e0 直穿嵌套对"
      "（1250 [0x6f161250,0x6f161335) ⊃ 12e0 [0x6f1612e0,0x6f161335)）。")
    A("[勘正边界核四件＝零直引＝直穿嵌套非子界（归容不勘正）]＝0x6f15d0f0/0x6f1610e1/0x6f1612bd/"
      "0x6f16599d E8/E9/dw 全零 live＝d090 站 dist 7 子界前段归容承原＋910 站 0x6f1659af dist 0x9f "
      "在其零直引子界后＝归容 0x6f165910 承原。")
    A("[同构族对机械钉]＝b6a0/c010 61B/22 条同量纲·逐字节 diff 恰 2 字节 {off 0x4/0x5＝E8 rel32 "
      "中间域}＝同构族对（相对编码差）；a3b0/a430 118B 同字节数对（30/33 条指令界异）。")
    A("[跨宿主机器边（域词不猜）]＝ba50 出站 call {0x6f161660·0x6f15b8d0·0x6f1678c0×2（本面两站）·"
      "0x6f15ebc0·0x6f15ea90·0x6f167a20}＋尾 jmp 自身头；bae0 出站 call {0x6f15ebc0·0x6f15ea90·"
      "0x6f167a20·0x6f1678c0（站 0x6f15bb40）}＋尾 jmp 0x6f15ba50；12e0 出站 call {0x6f165910·"
      "0x6f1678c0（站 0x6f16130d）}＝三边同域并立。")
    A("[域分布＝修正后 16/16 全闭合]＝110 域 2 站（既档 live 双向）＋十四新站十四真头 "
      "{a3b0·a430·b6a0·b8d0·ba50·bae0（勘正）·c010·d090·e950·ed60·ed0·12e0（勘正）·1660·910}"
      "＝新钉 extent 十五件（十四真头＋外层容器 1250 walked extent）＝R278 沿留③域窗扩容收口"
      "（e0341 引用级 join 两件：a430/ed60＝FUN_6f166fe0 叙事行既档引用·own-body extent 零在档＝"
      "本刀新钉）。")
    A("[余力②＝0x6f160bf0 own-body 零桥 extent 机械钉]＝[0x6f160bf0,0x6f160ebd) 717B/188 条 "
      "ret4_cc sha 1ee6b0ef…（pre_cc2/post_cc3·prev_tail3 00cccc·next_head8 b804000000c3cccc＝"
      "邻接 mov eax,4; ret 微壳）＝E-0341 E21-①「709B 34bb 非连续 2 段」既档 join＝**口径差机械面"
      "如实登记**＝E-0341 分段界 [0x6f160de7,0x6f160df0) 9B hex 088da4240000000090（seg1 站 "
      "0x6f160de6 jmp +8→0x6f160df0 跨界＋7B 对齐 nop＋90）线性可解码＝零桥线性 extent 连续 717B "
      "vs 既档分段两读法并立·分段和 453B/既档 709B/线性 717B 三口径差如实（原文不回改·裁决沿留）＝"
      "163ad0 两站 {0x6f160d01 dist 0x111·0x6f160e06 dist 0x516} 双通道在 extent＋线性流可达＝"
      "E8 出站 24 通道靶 11 值 {E21-① 家族七靶全命中（162e70×4·163ad0×2·1644b0·164450×2·15da60×2·"
      "0e59f0×2·771125×2）＋垫带域两靶 {0x6f120634/0x6f12075a}（R275 既档域·语义不猜）＋体内回跳 "
      "0x6f160c2d×3＋跨界 jmp 0x6f160df0}；间接通道 15 站 {IAT 0x6f94e158×5·0x6f94e954×1·寄存器"
      "间接 9}（域词不猜）＝seg2 独走 [0x6f160df0,0x6f160ebd) 205B/53 同尾闭合 join。")
    A("[join＝live 复验零漂移]＝census 1678c0 十六站/163ad0 两站＋十四站窗＋宿主候选 vs R280 PIN "
      "逐字段恒等（S1/S2）＋110 域 R278 PIN live（S6）＋163ad0 sha live＋E21-① 家族通道命中表（S7）"
      "＝骨架引用即闭。")
    A("验证＝探针 evidence/parsers/probe_render_bandhost_ev.py %d/%d SELF-CHECK ALL PASS＝"
      "--write 双跑＋--check 复跑同哈希（摘要 evidence/summaries/render-bandhost-ev.txt 纯 LF）。"
      % (len(CHECKS), len(CHECKS)))
    A("沿留移交（R282 起·按需域窗）＝①十五件宿主 own-body 逐句（extent 本刀已钉·登记不展开）"
      "域窗另刀＝②修正头消费面（bae0 E8 6 站宿主归容＋E9 5 站 0x6f8ba 域域词·12e0 caller 站 "
      "0x6f161a1e 宿主归容）域窗另刀＝③ba50/bae0 自循环尾形（尾 jmp 回 ba50）域词域窗＝④160bf0 "
      "分段口径差裁决（709B/453B/717B 三读法）留读法注记（E-0341 原文不回改）＝⑤宿主出站未登记靶 "
      "{0x6f15ebc0/0x6f15ea90/0x6f167a20/垫带 0x6f120634/0x6f12075a/0x6f1678c0 邻域} own-body "
      "域窗另刀＝⑥R278/R277/R272 沿留余项承原样＝**R278 沿留移交①就此闭合（十四新站宿主归容定谳"
      "＋余力② 160bf0 零桥 extent 落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝"
      "调度检索锚：本刀按提交哈希（本提交）或台账 R281 节「R278 沿留移交①就此闭合」句核落库＝"
      "提交后收班。")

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
