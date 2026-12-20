# -*- coding: utf-8 -*-
# R278 探针（RENDER-BAND7B-EV·probe_render_band7b_ev.py）：R277 沿留移交①主面取证
# ＝八件新钉 callee own-body 逐件 extent 复钉 join R277 PIN＋全 SEQ＋出站通道解析（Storm 桩带
#   既档域勘正三桩＋真新靶 0x6f1678c0）＋census 三通道＋站窗＋宿主候选＋57B 族差重导
#   （取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-band7b-ev-r278/
#   recon2→facts2.json→gen_probe2b·join 常量自 probe_render_band7_ev/band12_ev ast 提取），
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-band7b-ev.txt")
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


def import_slots():
    res = {}
    e0 = struct.unpack_from("<I", data, 0x3C)[0]
    dd = e0 + 0x18 + 0x60
    drva = struct.unpack_from("<I", data, dd + 8)[0]
    while True:
        d = rb(base + drva, 20)
        if len(d) < 20 or d[:12] == bytes(12):
            break
        oft, _ts, _fc, name_rva, ft = struct.unpack("<IIIII", d)
        dllb = rb(base + name_rva, 48)
        dll = dllb[:dllb.find(b"\0")].decode("ascii", "replace")
        if oft == 0:
            oft = ft
        k = 0
        while True:
            v = r32(base + oft + 4 * k)
            if not v:
                break
            if v & 0x80000000:
                nm = "#%d" % (v & 0xFFFF)
            else:
                sb = rb(base + v + 2, 64)
                nm = sb[:sb.find(b"\0")].decode("ascii", "replace")
            res["0x%08x" % (base + ft + 4 * k)] = "%s!%s" % (dll, nm)
            k += 1
        drva += 20
    return res


PIN = {'BASE': {'sha256': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}, 'EIGHT': ['0x6f15e890', '0x6f15e8d0', '0x6f15e910', '0x6f164ec0', '0x6f164f40', '0x6f165110', '0x6f15fc50', '0x6f15fcb0'], 'EXT': {'0x6f15e890': {'start': '0x6f15e890', 'end': '0x6f15e8c9', 'size': 57, 'insns_n': 21, 'form': 'ret4_cc', 'sha256': '416d36a014e380aeee001b1e116687d626a48b26ec028051e1bba8a4614467df', 'pre_cc': 3, 'prev_tail3': '946fc3', 'post_cc': 7, 'next_head8': '558bec8b450883f8', 'head8': '558bec8b450883f8', 'head16': '558bec8b450883f810731e8d48ff23c8'}, '0x6f15e8d0': {'start': '0x6f15e8d0', 'end': '0x6f15e909', 'size': 57, 'insns_n': 21, 'form': 'ret4_cc', 'sha256': '6bae99ed39a67d96ad147ba091c57e52f3f07fbbb9bdf4225a0b6d72be1e47ef', 'pre_cc': 7, 'prev_tail3': 'c20400', 'post_cc': 7, 'next_head8': '558bec8b450883f8', 'head8': '558bec8b450883f8', 'head16': '558bec8b450883f809731e8d48ff23c8'}, '0x6f15e910': {'start': '0x6f15e910', 'end': '0x6f15e949', 'size': 57, 'insns_n': 21, 'form': 'ret4_cc', 'sha256': 'aa7b38e313beb42910060224ccf528e0b010c207bd5a6170af5d1fde338764d9', 'pre_cc': 7, 'prev_tail3': 'c20400', 'post_cc': 7, 'next_head8': '558bec568bf1578b', 'head8': '558bec8b450883f8', 'head16': '558bec8b450883f815731e8d48ff23c8'}, '0x6f164ec0': {'start': '0x6f164ec0', 'end': '0x6f165108', 'size': 584, 'insns_n': 204, 'form': 'ret4_cc', 'sha256': '6699d20143fbd734b7a4ca477ef7b457da7131ed40ffbd6764415dd8c4fe7bdc', 'pre_cc': 4, 'prev_tail3': 'c21400', 'post_cc': 8, 'next_head8': '558bec51538bd956', 'head8': '558bec538b5d088b', 'head16': '558bec538b5d088bc356576a106afe8b'}, '0x6f164f40': {'start': '0x6f164f40', 'end': '0x6f165108', 'size': 456, 'insns_n': 151, 'form': 'ret4_cc', 'sha256': '1f9f87b885fb691a1745aed84a85c9afdd6e35f0971fe1da89497cdfb21460c9', 'pre_cc': 0, 'prev_tail3': 'c20400', 'post_cc': 8, 'next_head8': '558bec51538bd956', 'head8': '558bec83ec085356', 'head16': '558bec83ec085356578bf98b4d08897d'}, '0x6f165110': {'start': '0x6f165110', 'end': '0x6f16524f', 'size': 319, 'insns_n': 117, 'form': 'ret4_cc', 'sha256': '7509d601a2f095af61a4e0a9fb34f3dd5e0ac97835ca3a639a5da6371809703a', 'pre_cc': 8, 'prev_tail3': 'c20400', 'post_cc': 1, 'next_head8': '558bec568b750857', 'head8': '558bec51538bd956', 'head16': '558bec51538bd9568b7508578bfe8b4b'}, '0x6f15fc50': {'start': '0x6f15fc50', 'end': '0x6f15fd88', 'size': 312, 'insns_n': 130, 'form': 'ret4_cc', 'sha256': '45ac898c84dbb68632d1e0f0117699a23a242d47d1b56824ac7ae8283385156a', 'pre_cc': 15, 'prev_tail3': '4108c3', 'post_cc': 8, 'next_head8': '8b4104c3cccccccc', 'head8': '56578bf9b8b40500', 'head16': '56578bf9b8b4050000bab40500006a00'}, '0x6f15fcb0': {'start': '0x6f15fcb0', 'end': '0x6f15fd88', 'size': 216, 'insns_n': 89, 'form': 'ret4_cc', 'sha256': 'ad0c525b936902fb594b7a933e386767b4453132a75e21169fdf9cb8e884629a', 'pre_cc': 0, 'prev_tail3': 'ff6024', 'post_cc': 8, 'next_head8': '8b4104c3cccccccc', 'head8': '558bec5156578bf9', 'head16': '558bec5156578bf98d7744568975fcff'}}, 'SUBS': {'0x6f15e890': [{'off': '0x29', 'va': '0x6f15e8b9', 'form': 'ret4_nocc', 'next_head8': 'c7410c10000000b8'}], '0x6f15e8d0': [{'off': '0x29', 'va': '0x6f15e8f9', 'form': 'ret4_nocc', 'next_head8': 'c7410c09000000b8'}], '0x6f15e910': [{'off': '0x29', 'va': '0x6f15e939', 'form': 'ret4_nocc', 'next_head8': 'c7410c15000000b8'}], '0x6f164ec0': [{'off': '0x80', 'va': '0x6f164f40', 'form': 'ret4_nocc', 'next_head8': '558bec83ec085356'}], '0x6f164f40': [], '0x6f165110': [], '0x6f15fc50': [{'off': '0x4a', 'va': '0x6f15fc9a', 'form': 'ret_nocc', 'next_head8': 'ff1568e9946f3d33'}, {'off': '0x88', 'va': '0x6f15fcd8', 'form': 'ret_nocc', 'next_head8': '538da42400000000'}, {'off': '0xfc', 'va': '0x6f15fd4c', 'form': 'ret_nocc', 'next_head8': 'ff1568e9946f3d33'}, {'off': '0x120', 'va': '0x6f15fd70', 'form': 'ret_nocc', 'next_head8': '558bec8b45088b00'}], '0x6f15fcb0': [{'off': '0x28', 'va': '0x6f15fcd8', 'form': 'ret_nocc', 'next_head8': '538da42400000000'}, {'off': '0x9c', 'va': '0x6f15fd4c', 'form': 'ret_nocc', 'next_head8': 'ff1568e9946f3d33'}, {'off': '0xc0', 'va': '0x6f15fd70', 'form': 'ret_nocc', 'next_head8': '558bec8b45088b00'}]}, 'SEQ': {'0x6f15e890': [{'off': '0x0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '8b4508', 'mn': 'mov', 'ops': 'eax, dword ptr [ebp + 8]'}, {'off': '0x6', 'bytes': '83f810', 'mn': 'cmp', 'ops': 'eax, 0x10'}, {'off': '0x9', 'bytes': '731e', 'mn': 'jae', 'ops': '0x6f15e8b9'}, {'off': '0xb', 'bytes': '8d48ff', 'mn': 'lea', 'ops': 'ecx, [eax - 1]'}, {'off': '0xe', 'bytes': '23c8', 'mn': 'and', 'ops': 'ecx, eax'}, {'off': '0x10', 'bytes': '7409', 'mn': 'je', 'ops': '0x6f15e8ab'}, {'off': '0x12', 'bytes': '8bc1', 'mn': 'mov', 'ops': 'eax, ecx'}, {'off': '0x14', 'bytes': '8d48ff', 'mn': 'lea', 'ops': 'ecx, [eax - 1]'}, {'off': '0x17', 'bytes': '23c8', 'mn': 'and', 'ops': 'ecx, eax'}, {'off': '0x19', 'bytes': '75f7', 'mn': 'jne', 'ops': '0x6f15e8a2'}, {'off': '0x1b', 'bytes': 'b901000000', 'mn': 'mov', 'ops': 'ecx, 1'}, {'off': '0x20', 'bytes': '3bc1', 'mn': 'cmp', 'ops': 'eax, ecx'}, {'off': '0x22', 'bytes': '0f42c1', 'mn': 'cmovb', 'ops': 'eax, ecx'}, {'off': '0x25', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x26', 'bytes': 'c20400', 'mn': 'ret', 'ops': '4'}, {'off': '0x29', 'bytes': 'c7410c10000000', 'mn': 'mov', 'ops': 'dword ptr [ecx + 0xc], 0x10'}, {'off': '0x30', 'bytes': 'b810000000', 'mn': 'mov', 'ops': 'eax, 0x10'}, {'off': '0x35', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x36', 'bytes': 'c20400', 'mn': 'ret', 'ops': '4'}], '0x6f15e8d0': [{'off': '0x0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '8b4508', 'mn': 'mov', 'ops': 'eax, dword ptr [ebp + 8]'}, {'off': '0x6', 'bytes': '83f809', 'mn': 'cmp', 'ops': 'eax, 9'}, {'off': '0x9', 'bytes': '731e', 'mn': 'jae', 'ops': '0x6f15e8f9'}, {'off': '0xb', 'bytes': '8d48ff', 'mn': 'lea', 'ops': 'ecx, [eax - 1]'}, {'off': '0xe', 'bytes': '23c8', 'mn': 'and', 'ops': 'ecx, eax'}, {'off': '0x10', 'bytes': '7409', 'mn': 'je', 'ops': '0x6f15e8eb'}, {'off': '0x12', 'bytes': '8bc1', 'mn': 'mov', 'ops': 'eax, ecx'}, {'off': '0x14', 'bytes': '8d48ff', 'mn': 'lea', 'ops': 'ecx, [eax - 1]'}, {'off': '0x17', 'bytes': '23c8', 'mn': 'and', 'ops': 'ecx, eax'}, {'off': '0x19', 'bytes': '75f7', 'mn': 'jne', 'ops': '0x6f15e8e2'}, {'off': '0x1b', 'bytes': 'b901000000', 'mn': 'mov', 'ops': 'ecx, 1'}, {'off': '0x20', 'bytes': '3bc1', 'mn': 'cmp', 'ops': 'eax, ecx'}, {'off': '0x22', 'bytes': '0f42c1', 'mn': 'cmovb', 'ops': 'eax, ecx'}, {'off': '0x25', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x26', 'bytes': 'c20400', 'mn': 'ret', 'ops': '4'}, {'off': '0x29', 'bytes': 'c7410c09000000', 'mn': 'mov', 'ops': 'dword ptr [ecx + 0xc], 9'}, {'off': '0x30', 'bytes': 'b809000000', 'mn': 'mov', 'ops': 'eax, 9'}, {'off': '0x35', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x36', 'bytes': 'c20400', 'mn': 'ret', 'ops': '4'}], '0x6f15e910': [{'off': '0x0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '8b4508', 'mn': 'mov', 'ops': 'eax, dword ptr [ebp + 8]'}, {'off': '0x6', 'bytes': '83f815', 'mn': 'cmp', 'ops': 'eax, 0x15'}, {'off': '0x9', 'bytes': '731e', 'mn': 'jae', 'ops': '0x6f15e939'}, {'off': '0xb', 'bytes': '8d48ff', 'mn': 'lea', 'ops': 'ecx, [eax - 1]'}, {'off': '0xe', 'bytes': '23c8', 'mn': 'and', 'ops': 'ecx, eax'}, {'off': '0x10', 'bytes': '7409', 'mn': 'je', 'ops': '0x6f15e92b'}, {'off': '0x12', 'bytes': '8bc1', 'mn': 'mov', 'ops': 'eax, ecx'}, {'off': '0x14', 'bytes': '8d48ff', 'mn': 'lea', 'ops': 'ecx, [eax - 1]'}, {'off': '0x17', 'bytes': '23c8', 'mn': 'and', 'ops': 'ecx, eax'}, {'off': '0x19', 'bytes': '75f7', 'mn': 'jne', 'ops': '0x6f15e922'}, {'off': '0x1b', 'bytes': 'b901000000', 'mn': 'mov', 'ops': 'ecx, 1'}, {'off': '0x20', 'bytes': '3bc1', 'mn': 'cmp', 'ops': 'eax, ecx'}, {'off': '0x22', 'bytes': '0f42c1', 'mn': 'cmovb', 'ops': 'eax, ecx'}, {'off': '0x25', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x26', 'bytes': 'c20400', 'mn': 'ret', 'ops': '4'}, {'off': '0x29', 'bytes': 'c7410c15000000', 'mn': 'mov', 'ops': 'dword ptr [ecx + 0xc], 0x15'}, {'off': '0x30', 'bytes': 'b815000000', 'mn': 'mov', 'ops': 'eax, 0x15'}, {'off': '0x35', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x36', 'bytes': 'c20400', 'mn': 'ret', 'ops': '4'}], '0x6f164ec0': [{'off': '0x0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '53', 'mn': 'push', 'ops': 'ebx'}, {'off': '0x4', 'bytes': '8b5d08', 'mn': 'mov', 'ops': 'ebx, dword ptr [ebp + 8]'}, {'off': '0x7', 'bytes': '8bc3', 'mn': 'mov', 'ops': 'eax, ebx'}, {'off': '0x9', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0xa', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0xb', 'bytes': '6a10', 'mn': 'push', 'ops': '0x10'}, {'off': '0xd', 'bytes': '6afe', 'mn': 'push', 'ops': '-2'}, {'off': '0xf', 'bytes': '8bf1', 'mn': 'mov', 'ops': 'esi, ecx'}, {'off': '0x11', 'bytes': 'c1e004', 'mn': 'shl', 'ops': 'eax, 4'}, {'off': '0x14', 'bytes': '68d00bb86f', 'mn': 'push', 'ops': '0x6fb80bd0'}, {'off': '0x19', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0x1a', 'bytes': '894508', 'mn': 'mov', 'ops': 'dword ptr [ebp + 8], eax'}, {'off': '0x1d', 'bytes': '8b7e08', 'mn': 'mov', 'ops': 'edi, dword ptr [esi + 8]'}, {'off': '0x20', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x21', 'bytes': '891e', 'mn': 'mov', 'ops': 'dword ptr [esi], ebx'}, {'off': '0x23', 'bytes': 'e846b7fbff', 'mn': 'call', 'ops': '0x6f12062e', 'target': '0x6f12062e', 'in_extent': False}, {'off': '0x28', 'bytes': '894608', 'mn': 'mov', 'ops': 'dword ptr [esi + 8], eax'}, {'off': '0x2b', 'bytes': '85c0', 'mn': 'test', 'ops': 'eax, eax'}, {'off': '0x2d', 'bytes': '754a', 'mn': 'jne', 'ops': '0x6f164f39'}, {'off': '0x2f', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0x30', 'bytes': '6afe', 'mn': 'push', 'ops': '-2'}, {'off': '0x32', 'bytes': '68d00bb86f', 'mn': 'push', 'ops': '0x6fb80bd0'}, {'off': '0x37', 'bytes': 'ff7508', 'mn': 'push', 'ops': 'dword ptr [ebp + 8]'}, {'off': '0x3a', 'bytes': 'e829b7fbff', 'mn': 'call', 'ops': '0x6f120628', 'target': '0x6f120628', 'in_extent': False}, {'off': '0x3f', 'bytes': '894608', 'mn': 'mov', 'ops': 'dword ptr [esi + 8], eax'}, {'off': '0x42', 'bytes': '85ff', 'mn': 'test', 'ops': 'edi, edi'}, {'off': '0x44', 'bytes': '7433', 'mn': 'je', 'ops': '0x6f164f39'}, {'off': '0x46', 'bytes': '8b5604', 'mn': 'mov', 'ops': 'edx, dword ptr [esi + 4]'}, {'off': '0x49', 'bytes': '3bda', 'mn': 'cmp', 'ops': 'ebx, edx'}, {'off': '0x4b', 'bytes': '0f42d3', 'mn': 'cmovb', 'ops': 'edx, ebx'}, {'off': '0x4e', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0x50', 'bytes': '7418', 'mn': 'je', 'ops': '0x6f164f2a'}, {'off': '0x52', 'bytes': '33c0', 'mn': 'xor', 'ops': 'eax, eax'}, {'off': '0x54', 'bytes': '8b4e08', 'mn': 'mov', 'ops': 'ecx, dword ptr [esi + 8]'}, {'off': '0x57', 'bytes': '03c8', 'mn': 'add', 'ops': 'ecx, eax'}, {'off': '0x59', 'bytes': '7409', 'mn': 'je', 'ops': '0x6f164f24'}, {'off': '0x5b', 'bytes': 'f30f6f0438', 'mn': 'movdqu', 'ops': 'xmm0, xmmword ptr [eax + edi]'}, {'off': '0x60', 'bytes': 'f30f7f01', 'mn': 'movdqu', 'ops': 'xmmword ptr [ecx], xmm0'}, {'off': '0x64', 'bytes': '83c010', 'mn': 'add', 'ops': 'eax, 0x10'}, {'off': '0x67', 'bytes': '4a', 'mn': 'dec', 'ops': 'edx'}, {'off': '0x68', 'bytes': '75ea', 'mn': 'jne', 'ops': '0x6f164f14'}, {'off': '0x6a', 'bytes': '6a00', 'mn': 'push', 'ops': '0'}, {'off': '0x6c', 'bytes': '6afe', 'mn': 'push', 'ops': '-2'}, {'off': '0x6e', 'bytes': '68d00bb86f', 'mn': 'push', 'ops': '0x6fb80bd0'}, {'off': '0x73', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x74', 'bytes': 'e895b6fbff', 'mn': 'call', 'ops': '0x6f1205ce', 'target': '0x6f1205ce', 'in_extent': False}, {'off': '0x79', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x7a', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x7b', 'bytes': '5b', 'mn': 'pop', 'ops': 'ebx'}, {'off': '0x7c', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x7d', 'bytes': 'c20400', 'mn': 'ret', 'ops': '4'}, {'off': '0x80', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x81', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x83', 'bytes': '83ec08', 'mn': 'sub', 'ops': 'esp, 8'}, {'off': '0x86', 'bytes': '53', 'mn': 'push', 'ops': 'ebx'}, {'off': '0x87', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x88', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x89', 'bytes': '8bf9', 'mn': 'mov', 'ops': 'edi, ecx'}, {'off': '0x8b', 'bytes': '8b4d08', 'mn': 'mov', 'ops': 'ecx, dword ptr [ebp + 8]'}, {'off': '0x8e', 'bytes': '897df8', 'mn': 'mov', 'ops': 'dword ptr [ebp - 8], edi'}, {'off': '0x91', 'bytes': '8bd9', 'mn': 'mov', 'ops': 'ebx, ecx'}, {'off': '0x93', 'bytes': '8b5708', 'mn': 'mov', 'ops': 'edx, dword ptr [edi + 8]'}, {'off': '0x96', 'bytes': '8955fc', 'mn': 'mov', 'ops': 'dword ptr [ebp - 4], edx'}, {'off': '0x99', 'bytes': '3b4f04', 'mn': 'cmp', 'ops': 'ecx, dword ptr [edi + 4]'}, {'off': '0x9c', 'bytes': '0f8384000000', 'mn': 'jae', 'ops': '0x6f164fe6'}, {'off': '0xa2', 'bytes': '8d04cd00000000', 'mn': 'lea', 'ops': 'eax, [ecx*8]'}, {'off': '0xa9', 'bytes': '2bc1', 'mn': 'sub', 'ops': 'eax, ecx'}, {'off': '0xab', 'bytes': '8d1482', 'mn': 'lea', 'ops': 'edx, [edx + eax*4]'}, {'off': '0xae', 'bytes': '83c208', 'mn': 'add', 'ops': 'edx, 8'}, {'off': '0xb1', 'bytes': '8b7a04', 'mn': 'mov', 'ops': 'edi, dword ptr [edx + 4]'}, {'off': '0xb4', 'bytes': '85ff', 'mn': 'test', 'ops': 'edi, edi'}, {'off': '0xb6', 'bytes': '742c', 'mn': 'je', 'ops': '0x6f164fa4'}, {'off': '0xb8', 'bytes': '8b4a08', 'mn': 'mov', 'ops': 'ecx, dword ptr [edx + 8]'}, {'off': '0xbb', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0xbd', 'bytes': '7f04', 'mn': 'jg', 'ops': '0x6f164f83'}, {'off': '0xbf', 'bytes': 'f7d1', 'mn': 'not', 'ops': 'ecx'}, {'off': '0xc1', 'bytes': 'eb08', 'mn': 'jmp', 'ops': '0x6f164f8b', 'target': '0x6f164f8b', 'in_extent': True}, {'off': '0xc3', 'bytes': '8d4204', 'mn': 'lea', 'ops': 'eax, [edx + 4]'}, {'off': '0xc6', 'bytes': '2b4704', 'mn': 'sub', 'ops': 'eax, dword ptr [edi + 4]'}, {'off': '0xc9', 'bytes': '03c8', 'mn': 'add', 'ops': 'ecx, eax'}, {'off': '0xcb', 'bytes': '8939', 'mn': 'mov', 'ops': 'dword ptr [ecx], edi'}, {'off': '0xcd', 'bytes': '8b4a04', 'mn': 'mov', 'ops': 'ecx, dword ptr [edx + 4]'}, {'off': '0xd0', 'bytes': '8b4208', 'mn': 'mov', 'ops': 'eax, dword ptr [edx + 8]'}, {'off': '0xd3', 'bytes': '894104', 'mn': 'mov', 'ops': 'dword ptr [ecx + 4], eax'}, {'off': '0xd6', 'bytes': 'c7420400000000', 'mn': 'mov', 'ops': 'dword ptr [edx + 4], 0'}, {'off': '0xdd', 'bytes': 'c7420800000000', 'mn': 'mov', 'ops': 'dword ptr [edx + 8], 0'}, {'off': '0xe4', 'bytes': '8b7afc', 'mn': 'mov', 'ops': 'edi, dword ptr [edx - 4]'}, {'off': '0xe7', 'bytes': '85ff', 'mn': 'test', 'ops': 'edi, edi'}, {'off': '0xe9', 'bytes': '7429', 'mn': 'je', 'ops': '0x6f164fd4'}, {'off': '0xeb', 'bytes': '8b0a', 'mn': 'mov', 'ops': 'ecx, dword ptr [edx]'}, {'off': '0xed', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0xef', 'bytes': '7f04', 'mn': 'jg', 'ops': '0x6f164fb5'}, {'off': '0xf1', 'bytes': 'f7d1', 'mn': 'not', 'ops': 'ecx'}, {'off': '0xf3', 'bytes': 'eb08', 'mn': 'jmp', 'ops': '0x6f164fbd', 'target': '0x6f164fbd', 'in_extent': True}, {'off': '0xf5', 'bytes': '8d42fc', 'mn': 'lea', 'ops': 'eax, [edx - 4]'}, {'off': '0xf8', 'bytes': '2b4704', 'mn': 'sub', 'ops': 'eax, dword ptr [edi + 4]'}, {'off': '0xfb', 'bytes': '03c8', 'mn': 'add', 'ops': 'ecx, eax'}, {'off': '0xfd', 'bytes': '8939', 'mn': 'mov', 'ops': 'dword ptr [ecx], edi'}, {'off': '0xff', 'bytes': '8b4afc', 'mn': 'mov', 'ops': 'ecx, dword ptr [edx - 4]'}, {'off': '0x102', 'bytes': '8b02', 'mn': 'mov', 'ops': 'eax, dword ptr [edx]'}, {'off': '0x104', 'bytes': '894104', 'mn': 'mov', 'ops': 'dword ptr [ecx + 4], eax'}, {'off': '0x107', 'bytes': 'c742fc00000000', 'mn': 'mov', 'ops': 'dword ptr [edx - 4], 0'}, {'off': '0x10e', 'bytes': 'c70200000000', 'mn': 'mov', 'ops': 'dword ptr [edx], 0'}, {'off': '0x114', 'bytes': '8b7df8', 'mn': 'mov', 'ops': 'edi, dword ptr [ebp - 8]'}, {'off': '0x117', 'bytes': '43', 'mn': 'inc', 'ops': 'ebx'}, {'off': '0x118', 'bytes': '83c21c', 'mn': 'add', 'ops': 'edx, 0x1c'}, {'off': '0x11b', 'bytes': '3b5f04', 'mn': 'cmp', 'ops': 'ebx, dword ptr [edi + 4]'}, {'off': '0x11e', 'bytes': '7291', 'mn': 'jb', 'ops': '0x6f164f71'}, {'off': '0x120', 'bytes': '8b4d08', 'mn': 'mov', 'ops': 'ecx, dword ptr [ebp + 8]'}, {'off': '0x123', 'bytes': '8b55fc', 'mn': 'mov', 'ops': 'edx, dword ptr [ebp - 4]'}, {'off': '0x126', 'bytes': '6a10', 'mn': 'push', 'ops': '0x10'}, {'off': '0x128', 'bytes': '8d34cd00000000', 'mn': 'lea', 'ops': 'esi, [ecx*8]'}, {'off': '0x12f', 'bytes': '890f', 'mn': 'mov', 'ops': 'dword ptr [edi], ecx'}, {'off': '0x131', 'bytes': '6afe', 'mn': 'push', 'ops': '-2'}, {'off': '0x133', 'bytes': '2bf1', 'mn': 'sub', 'ops': 'esi, ecx'}, {'off': '0x135', 'bytes': '68c00ab86f', 'mn': 'push', 'ops': '0x6fb80ac0'}, {'off': '0x13a', 'bytes': 'c1e602', 'mn': 'shl', 'ops': 'esi, 2'}, {'off': '0x13d', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x13e', 'bytes': '52', 'mn': 'push', 'ops': 'edx'}, {'off': '0x13f', 'bytes': 'e82ab6fbff', 'mn': 'call', 'ops': '0x6f12062e', 'target': '0x6f12062e', 'in_extent': False}, {'off': '0x144', 'bytes': '894708', 'mn': 'mov', 'ops': 'dword ptr [edi + 8], eax'}, {'off': '0x147', 'bytes': '85c0', 'mn': 'test', 'ops': 'eax, eax'}, {'off': '0x149', 'bytes': '0f85f0000000', 'mn': 'jne', 'ops': '0x6f1650ff'}, {'off': '0x14f', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0x150', 'bytes': '6afe', 'mn': 'push', 'ops': '-2'}, {'off': '0x152', 'bytes': '68c00ab86f', 'mn': 'push', 'ops': '0x6fb80ac0'}, {'off': '0x157', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x158', 'bytes': 'e80bb6fbff', 'mn': 'call', 'ops': '0x6f120628', 'target': '0x6f120628', 'in_extent': False}, {'off': '0x15d', 'bytes': '8b55fc', 'mn': 'mov', 'ops': 'edx, dword ptr [ebp - 4]'}, {'off': '0x160', 'bytes': '894708', 'mn': 'mov', 'ops': 'dword ptr [edi + 8], eax'}, {'off': '0x163', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0x165', 'bytes': '0f84d4000000', 'mn': 'je', 'ops': '0x6f1650ff'}, {'off': '0x16b', 'bytes': '8b5f04', 'mn': 'mov', 'ops': 'ebx, dword ptr [edi + 4]'}, {'off': '0x16e', 'bytes': '395d08', 'mn': 'cmp', 'ops': 'dword ptr [ebp + 8], ebx'}, {'off': '0x171', 'bytes': '0f425d08', 'mn': 'cmovb', 'ops': 'ebx, dword ptr [ebp + 8]'}, {'off': '0x175', 'bytes': '85db', 'mn': 'test', 'ops': 'ebx, ebx'}, {'off': '0x177', 'bytes': '0f84b3000000', 'mn': 'je', 'ops': '0x6f1650f0'}, {'off': '0x17d', 'bytes': 'b9f8ffffff', 'mn': 'mov', 'ops': 'ecx, 0xfffffff8'}, {'off': '0x182', 'bytes': '8d4208', 'mn': 'lea', 'ops': 'eax, [edx + 8]'}, {'off': '0x185', 'bytes': '2bca', 'mn': 'sub', 'ops': 'ecx, edx'}, {'off': '0x187', 'bytes': '894d08', 'mn': 'mov', 'ops': 'dword ptr [ebp + 8], ecx'}, {'off': '0x18a', 'bytes': '8d9b00000000', 'mn': 'lea', 'ops': 'ebx, [ebx]'}, {'off': '0x190', 'bytes': '8d1401', 'mn': 'lea', 'ops': 'edx, [ecx + eax]'}, {'off': '0x193', 'bytes': '035708', 'mn': 'add', 'ops': 'edx, dword ptr [edi + 8]'}, {'off': '0x196', 'bytes': '7422', 'mn': 'je', 'ops': '0x6f16507a'}, {'off': '0x198', 'bytes': 'c7420400000000', 'mn': 'mov', 'ops': 'dword ptr [edx + 4], 0'}, {'off': '0x19f', 'bytes': 'c7420800000000', 'mn': 'mov', 'ops': 'dword ptr [edx + 8], 0'}, {'off': '0x1a6', 'bytes': 'c7420c00000000', 'mn': 'mov', 'ops': 'dword ptr [edx + 0xc], 0'}, {'off': '0x1ad', 'bytes': 'c7421000000000', 'mn': 'mov', 'ops': 'dword ptr [edx + 0x10], 0'}, {'off': '0x1b4', 'bytes': '8b4810', 'mn': 'mov', 'ops': 'ecx, dword ptr [eax + 0x10]'}, {'off': '0x1b7', 'bytes': '894a18', 'mn': 'mov', 'ops': 'dword ptr [edx + 0x18], ecx'}, {'off': '0x1ba', 'bytes': '8b7804', 'mn': 'mov', 'ops': 'edi, dword ptr [eax + 4]'}, {'off': '0x1bd', 'bytes': '85ff', 'mn': 'test', 'ops': 'edi, edi'}, {'off': '0x1bf', 'bytes': '742c', 'mn': 'je', 'ops': '0x6f1650ad'}, {'off': '0x1c1', 'bytes': '8b5008', 'mn': 'mov', 'ops': 'edx, dword ptr [eax + 8]'}, {'off': '0x1c4', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0x1c6', 'bytes': '7f04', 'mn': 'jg', 'ops': '0x6f16508c'}, {'off': '0x1c8', 'bytes': 'f7d2', 'mn': 'not', 'ops': 'edx'}, {'off': '0x1ca', 'bytes': 'eb08', 'mn': 'jmp', 'ops': '0x6f165094', 'target': '0x6f165094', 'in_extent': True}, {'off': '0x1cc', 'bytes': '8d4804', 'mn': 'lea', 'ops': 'ecx, [eax + 4]'}, {'off': '0x1cf', 'bytes': '2b4f04', 'mn': 'sub', 'ops': 'ecx, dword ptr [edi + 4]'}, {'off': '0x1d2', 'bytes': '03d1', 'mn': 'add', 'ops': 'edx, ecx'}, {'off': '0x1d4', 'bytes': '893a', 'mn': 'mov', 'ops': 'dword ptr [edx], edi'}, {'off': '0x1d6', 'bytes': '8b5004', 'mn': 'mov', 'ops': 'edx, dword ptr [eax + 4]'}, {'off': '0x1d9', 'bytes': '8b4808', 'mn': 'mov', 'ops': 'ecx, dword ptr [eax + 8]'}, {'off': '0x1dc', 'bytes': '894a04', 'mn': 'mov', 'ops': 'dword ptr [edx + 4], ecx'}, {'off': '0x1df', 'bytes': 'c7400400000000', 'mn': 'mov', 'ops': 'dword ptr [eax + 4], 0'}, {'off': '0x1e6', 'bytes': 'c7400800000000', 'mn': 'mov', 'ops': 'dword ptr [eax + 8], 0'}, {'off': '0x1ed', 'bytes': '8b78fc', 'mn': 'mov', 'ops': 'edi, dword ptr [eax - 4]'}, {'off': '0x1f0', 'bytes': '85ff', 'mn': 'test', 'ops': 'edi, edi'}, {'off': '0x1f2', 'bytes': '7429', 'mn': 'je', 'ops': '0x6f1650dd'}, {'off': '0x1f4', 'bytes': '8b10', 'mn': 'mov', 'ops': 'edx, dword ptr [eax]'}, {'off': '0x1f6', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0x1f8', 'bytes': '7f04', 'mn': 'jg', 'ops': '0x6f1650be'}, {'off': '0x1fa', 'bytes': 'f7d2', 'mn': 'not', 'ops': 'edx'}, {'off': '0x1fc', 'bytes': 'eb08', 'mn': 'jmp', 'ops': '0x6f1650c6', 'target': '0x6f1650c6', 'in_extent': True}, {'off': '0x1fe', 'bytes': '8d48fc', 'mn': 'lea', 'ops': 'ecx, [eax - 4]'}, {'off': '0x201', 'bytes': '2b4f04', 'mn': 'sub', 'ops': 'ecx, dword ptr [edi + 4]'}, {'off': '0x204', 'bytes': '03d1', 'mn': 'add', 'ops': 'edx, ecx'}, {'off': '0x206', 'bytes': '893a', 'mn': 'mov', 'ops': 'dword ptr [edx], edi'}, {'off': '0x208', 'bytes': '8b50fc', 'mn': 'mov', 'ops': 'edx, dword ptr [eax - 4]'}, {'off': '0x20b', 'bytes': '8b08', 'mn': 'mov', 'ops': 'ecx, dword ptr [eax]'}, {'off': '0x20d', 'bytes': '894a04', 'mn': 'mov', 'ops': 'dword ptr [edx + 4], ecx'}, {'off': '0x210', 'bytes': 'c740fc00000000', 'mn': 'mov', 'ops': 'dword ptr [eax - 4], 0'}, {'off': '0x217', 'bytes': 'c70000000000', 'mn': 'mov', 'ops': 'dword ptr [eax], 0'}, {'off': '0x21d', 'bytes': '8b7df8', 'mn': 'mov', 'ops': 'edi, dword ptr [ebp - 8]'}, {'off': '0x220', 'bytes': '83c01c', 'mn': 'add', 'ops': 'eax, 0x1c'}, {'off': '0x223', 'bytes': '8b4d08', 'mn': 'mov', 'ops': 'ecx, dword ptr [ebp + 8]'}, {'off': '0x226', 'bytes': '4b', 'mn': 'dec', 'ops': 'ebx'}, {'off': '0x227', 'bytes': '0f8563ffffff', 'mn': 'jne', 'ops': '0x6f165050'}, {'off': '0x22d', 'bytes': '8b55fc', 'mn': 'mov', 'ops': 'edx, dword ptr [ebp - 4]'}, {'off': '0x230', 'bytes': '6a00', 'mn': 'push', 'ops': '0'}, {'off': '0x232', 'bytes': '6afe', 'mn': 'push', 'ops': '-2'}, {'off': '0x234', 'bytes': '68c00ab86f', 'mn': 'push', 'ops': '0x6fb80ac0'}, {'off': '0x239', 'bytes': '52', 'mn': 'push', 'ops': 'edx'}, {'off': '0x23a', 'bytes': 'e8cfb4fbff', 'mn': 'call', 'ops': '0x6f1205ce', 'target': '0x6f1205ce', 'in_extent': False}, {'off': '0x23f', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x240', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x241', 'bytes': '5b', 'mn': 'pop', 'ops': 'ebx'}, {'off': '0x242', 'bytes': '8be5', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0x244', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x245', 'bytes': 'c20400', 'mn': 'ret', 'ops': '4'}], '0x6f164f40': [{'off': '0x0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '83ec08', 'mn': 'sub', 'ops': 'esp, 8'}, {'off': '0x6', 'bytes': '53', 'mn': 'push', 'ops': 'ebx'}, {'off': '0x7', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x8', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x9', 'bytes': '8bf9', 'mn': 'mov', 'ops': 'edi, ecx'}, {'off': '0xb', 'bytes': '8b4d08', 'mn': 'mov', 'ops': 'ecx, dword ptr [ebp + 8]'}, {'off': '0xe', 'bytes': '897df8', 'mn': 'mov', 'ops': 'dword ptr [ebp - 8], edi'}, {'off': '0x11', 'bytes': '8bd9', 'mn': 'mov', 'ops': 'ebx, ecx'}, {'off': '0x13', 'bytes': '8b5708', 'mn': 'mov', 'ops': 'edx, dword ptr [edi + 8]'}, {'off': '0x16', 'bytes': '8955fc', 'mn': 'mov', 'ops': 'dword ptr [ebp - 4], edx'}, {'off': '0x19', 'bytes': '3b4f04', 'mn': 'cmp', 'ops': 'ecx, dword ptr [edi + 4]'}, {'off': '0x1c', 'bytes': '0f8384000000', 'mn': 'jae', 'ops': '0x6f164fe6'}, {'off': '0x22', 'bytes': '8d04cd00000000', 'mn': 'lea', 'ops': 'eax, [ecx*8]'}, {'off': '0x29', 'bytes': '2bc1', 'mn': 'sub', 'ops': 'eax, ecx'}, {'off': '0x2b', 'bytes': '8d1482', 'mn': 'lea', 'ops': 'edx, [edx + eax*4]'}, {'off': '0x2e', 'bytes': '83c208', 'mn': 'add', 'ops': 'edx, 8'}, {'off': '0x31', 'bytes': '8b7a04', 'mn': 'mov', 'ops': 'edi, dword ptr [edx + 4]'}, {'off': '0x34', 'bytes': '85ff', 'mn': 'test', 'ops': 'edi, edi'}, {'off': '0x36', 'bytes': '742c', 'mn': 'je', 'ops': '0x6f164fa4'}, {'off': '0x38', 'bytes': '8b4a08', 'mn': 'mov', 'ops': 'ecx, dword ptr [edx + 8]'}, {'off': '0x3b', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0x3d', 'bytes': '7f04', 'mn': 'jg', 'ops': '0x6f164f83'}, {'off': '0x3f', 'bytes': 'f7d1', 'mn': 'not', 'ops': 'ecx'}, {'off': '0x41', 'bytes': 'eb08', 'mn': 'jmp', 'ops': '0x6f164f8b', 'target': '0x6f164f8b', 'in_extent': True}, {'off': '0x43', 'bytes': '8d4204', 'mn': 'lea', 'ops': 'eax, [edx + 4]'}, {'off': '0x46', 'bytes': '2b4704', 'mn': 'sub', 'ops': 'eax, dword ptr [edi + 4]'}, {'off': '0x49', 'bytes': '03c8', 'mn': 'add', 'ops': 'ecx, eax'}, {'off': '0x4b', 'bytes': '8939', 'mn': 'mov', 'ops': 'dword ptr [ecx], edi'}, {'off': '0x4d', 'bytes': '8b4a04', 'mn': 'mov', 'ops': 'ecx, dword ptr [edx + 4]'}, {'off': '0x50', 'bytes': '8b4208', 'mn': 'mov', 'ops': 'eax, dword ptr [edx + 8]'}, {'off': '0x53', 'bytes': '894104', 'mn': 'mov', 'ops': 'dword ptr [ecx + 4], eax'}, {'off': '0x56', 'bytes': 'c7420400000000', 'mn': 'mov', 'ops': 'dword ptr [edx + 4], 0'}, {'off': '0x5d', 'bytes': 'c7420800000000', 'mn': 'mov', 'ops': 'dword ptr [edx + 8], 0'}, {'off': '0x64', 'bytes': '8b7afc', 'mn': 'mov', 'ops': 'edi, dword ptr [edx - 4]'}, {'off': '0x67', 'bytes': '85ff', 'mn': 'test', 'ops': 'edi, edi'}, {'off': '0x69', 'bytes': '7429', 'mn': 'je', 'ops': '0x6f164fd4'}, {'off': '0x6b', 'bytes': '8b0a', 'mn': 'mov', 'ops': 'ecx, dword ptr [edx]'}, {'off': '0x6d', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0x6f', 'bytes': '7f04', 'mn': 'jg', 'ops': '0x6f164fb5'}, {'off': '0x71', 'bytes': 'f7d1', 'mn': 'not', 'ops': 'ecx'}, {'off': '0x73', 'bytes': 'eb08', 'mn': 'jmp', 'ops': '0x6f164fbd', 'target': '0x6f164fbd', 'in_extent': True}, {'off': '0x75', 'bytes': '8d42fc', 'mn': 'lea', 'ops': 'eax, [edx - 4]'}, {'off': '0x78', 'bytes': '2b4704', 'mn': 'sub', 'ops': 'eax, dword ptr [edi + 4]'}, {'off': '0x7b', 'bytes': '03c8', 'mn': 'add', 'ops': 'ecx, eax'}, {'off': '0x7d', 'bytes': '8939', 'mn': 'mov', 'ops': 'dword ptr [ecx], edi'}, {'off': '0x7f', 'bytes': '8b4afc', 'mn': 'mov', 'ops': 'ecx, dword ptr [edx - 4]'}, {'off': '0x82', 'bytes': '8b02', 'mn': 'mov', 'ops': 'eax, dword ptr [edx]'}, {'off': '0x84', 'bytes': '894104', 'mn': 'mov', 'ops': 'dword ptr [ecx + 4], eax'}, {'off': '0x87', 'bytes': 'c742fc00000000', 'mn': 'mov', 'ops': 'dword ptr [edx - 4], 0'}, {'off': '0x8e', 'bytes': 'c70200000000', 'mn': 'mov', 'ops': 'dword ptr [edx], 0'}, {'off': '0x94', 'bytes': '8b7df8', 'mn': 'mov', 'ops': 'edi, dword ptr [ebp - 8]'}, {'off': '0x97', 'bytes': '43', 'mn': 'inc', 'ops': 'ebx'}, {'off': '0x98', 'bytes': '83c21c', 'mn': 'add', 'ops': 'edx, 0x1c'}, {'off': '0x9b', 'bytes': '3b5f04', 'mn': 'cmp', 'ops': 'ebx, dword ptr [edi + 4]'}, {'off': '0x9e', 'bytes': '7291', 'mn': 'jb', 'ops': '0x6f164f71'}, {'off': '0xa0', 'bytes': '8b4d08', 'mn': 'mov', 'ops': 'ecx, dword ptr [ebp + 8]'}, {'off': '0xa3', 'bytes': '8b55fc', 'mn': 'mov', 'ops': 'edx, dword ptr [ebp - 4]'}, {'off': '0xa6', 'bytes': '6a10', 'mn': 'push', 'ops': '0x10'}, {'off': '0xa8', 'bytes': '8d34cd00000000', 'mn': 'lea', 'ops': 'esi, [ecx*8]'}, {'off': '0xaf', 'bytes': '890f', 'mn': 'mov', 'ops': 'dword ptr [edi], ecx'}, {'off': '0xb1', 'bytes': '6afe', 'mn': 'push', 'ops': '-2'}, {'off': '0xb3', 'bytes': '2bf1', 'mn': 'sub', 'ops': 'esi, ecx'}, {'off': '0xb5', 'bytes': '68c00ab86f', 'mn': 'push', 'ops': '0x6fb80ac0'}, {'off': '0xba', 'bytes': 'c1e602', 'mn': 'shl', 'ops': 'esi, 2'}, {'off': '0xbd', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0xbe', 'bytes': '52', 'mn': 'push', 'ops': 'edx'}, {'off': '0xbf', 'bytes': 'e82ab6fbff', 'mn': 'call', 'ops': '0x6f12062e', 'target': '0x6f12062e', 'in_extent': False}, {'off': '0xc4', 'bytes': '894708', 'mn': 'mov', 'ops': 'dword ptr [edi + 8], eax'}, {'off': '0xc7', 'bytes': '85c0', 'mn': 'test', 'ops': 'eax, eax'}, {'off': '0xc9', 'bytes': '0f85f0000000', 'mn': 'jne', 'ops': '0x6f1650ff'}, {'off': '0xcf', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0xd0', 'bytes': '6afe', 'mn': 'push', 'ops': '-2'}, {'off': '0xd2', 'bytes': '68c00ab86f', 'mn': 'push', 'ops': '0x6fb80ac0'}, {'off': '0xd7', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0xd8', 'bytes': 'e80bb6fbff', 'mn': 'call', 'ops': '0x6f120628', 'target': '0x6f120628', 'in_extent': False}, {'off': '0xdd', 'bytes': '8b55fc', 'mn': 'mov', 'ops': 'edx, dword ptr [ebp - 4]'}, {'off': '0xe0', 'bytes': '894708', 'mn': 'mov', 'ops': 'dword ptr [edi + 8], eax'}, {'off': '0xe3', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0xe5', 'bytes': '0f84d4000000', 'mn': 'je', 'ops': '0x6f1650ff'}, {'off': '0xeb', 'bytes': '8b5f04', 'mn': 'mov', 'ops': 'ebx, dword ptr [edi + 4]'}, {'off': '0xee', 'bytes': '395d08', 'mn': 'cmp', 'ops': 'dword ptr [ebp + 8], ebx'}, {'off': '0xf1', 'bytes': '0f425d08', 'mn': 'cmovb', 'ops': 'ebx, dword ptr [ebp + 8]'}, {'off': '0xf5', 'bytes': '85db', 'mn': 'test', 'ops': 'ebx, ebx'}, {'off': '0xf7', 'bytes': '0f84b3000000', 'mn': 'je', 'ops': '0x6f1650f0'}, {'off': '0xfd', 'bytes': 'b9f8ffffff', 'mn': 'mov', 'ops': 'ecx, 0xfffffff8'}, {'off': '0x102', 'bytes': '8d4208', 'mn': 'lea', 'ops': 'eax, [edx + 8]'}, {'off': '0x105', 'bytes': '2bca', 'mn': 'sub', 'ops': 'ecx, edx'}, {'off': '0x107', 'bytes': '894d08', 'mn': 'mov', 'ops': 'dword ptr [ebp + 8], ecx'}, {'off': '0x10a', 'bytes': '8d9b00000000', 'mn': 'lea', 'ops': 'ebx, [ebx]'}, {'off': '0x110', 'bytes': '8d1401', 'mn': 'lea', 'ops': 'edx, [ecx + eax]'}, {'off': '0x113', 'bytes': '035708', 'mn': 'add', 'ops': 'edx, dword ptr [edi + 8]'}, {'off': '0x116', 'bytes': '7422', 'mn': 'je', 'ops': '0x6f16507a'}, {'off': '0x118', 'bytes': 'c7420400000000', 'mn': 'mov', 'ops': 'dword ptr [edx + 4], 0'}, {'off': '0x11f', 'bytes': 'c7420800000000', 'mn': 'mov', 'ops': 'dword ptr [edx + 8], 0'}, {'off': '0x126', 'bytes': 'c7420c00000000', 'mn': 'mov', 'ops': 'dword ptr [edx + 0xc], 0'}, {'off': '0x12d', 'bytes': 'c7421000000000', 'mn': 'mov', 'ops': 'dword ptr [edx + 0x10], 0'}, {'off': '0x134', 'bytes': '8b4810', 'mn': 'mov', 'ops': 'ecx, dword ptr [eax + 0x10]'}, {'off': '0x137', 'bytes': '894a18', 'mn': 'mov', 'ops': 'dword ptr [edx + 0x18], ecx'}, {'off': '0x13a', 'bytes': '8b7804', 'mn': 'mov', 'ops': 'edi, dword ptr [eax + 4]'}, {'off': '0x13d', 'bytes': '85ff', 'mn': 'test', 'ops': 'edi, edi'}, {'off': '0x13f', 'bytes': '742c', 'mn': 'je', 'ops': '0x6f1650ad'}, {'off': '0x141', 'bytes': '8b5008', 'mn': 'mov', 'ops': 'edx, dword ptr [eax + 8]'}, {'off': '0x144', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0x146', 'bytes': '7f04', 'mn': 'jg', 'ops': '0x6f16508c'}, {'off': '0x148', 'bytes': 'f7d2', 'mn': 'not', 'ops': 'edx'}, {'off': '0x14a', 'bytes': 'eb08', 'mn': 'jmp', 'ops': '0x6f165094', 'target': '0x6f165094', 'in_extent': True}, {'off': '0x14c', 'bytes': '8d4804', 'mn': 'lea', 'ops': 'ecx, [eax + 4]'}, {'off': '0x14f', 'bytes': '2b4f04', 'mn': 'sub', 'ops': 'ecx, dword ptr [edi + 4]'}, {'off': '0x152', 'bytes': '03d1', 'mn': 'add', 'ops': 'edx, ecx'}, {'off': '0x154', 'bytes': '893a', 'mn': 'mov', 'ops': 'dword ptr [edx], edi'}, {'off': '0x156', 'bytes': '8b5004', 'mn': 'mov', 'ops': 'edx, dword ptr [eax + 4]'}, {'off': '0x159', 'bytes': '8b4808', 'mn': 'mov', 'ops': 'ecx, dword ptr [eax + 8]'}, {'off': '0x15c', 'bytes': '894a04', 'mn': 'mov', 'ops': 'dword ptr [edx + 4], ecx'}, {'off': '0x15f', 'bytes': 'c7400400000000', 'mn': 'mov', 'ops': 'dword ptr [eax + 4], 0'}, {'off': '0x166', 'bytes': 'c7400800000000', 'mn': 'mov', 'ops': 'dword ptr [eax + 8], 0'}, {'off': '0x16d', 'bytes': '8b78fc', 'mn': 'mov', 'ops': 'edi, dword ptr [eax - 4]'}, {'off': '0x170', 'bytes': '85ff', 'mn': 'test', 'ops': 'edi, edi'}, {'off': '0x172', 'bytes': '7429', 'mn': 'je', 'ops': '0x6f1650dd'}, {'off': '0x174', 'bytes': '8b10', 'mn': 'mov', 'ops': 'edx, dword ptr [eax]'}, {'off': '0x176', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0x178', 'bytes': '7f04', 'mn': 'jg', 'ops': '0x6f1650be'}, {'off': '0x17a', 'bytes': 'f7d2', 'mn': 'not', 'ops': 'edx'}, {'off': '0x17c', 'bytes': 'eb08', 'mn': 'jmp', 'ops': '0x6f1650c6', 'target': '0x6f1650c6', 'in_extent': True}, {'off': '0x17e', 'bytes': '8d48fc', 'mn': 'lea', 'ops': 'ecx, [eax - 4]'}, {'off': '0x181', 'bytes': '2b4f04', 'mn': 'sub', 'ops': 'ecx, dword ptr [edi + 4]'}, {'off': '0x184', 'bytes': '03d1', 'mn': 'add', 'ops': 'edx, ecx'}, {'off': '0x186', 'bytes': '893a', 'mn': 'mov', 'ops': 'dword ptr [edx], edi'}, {'off': '0x188', 'bytes': '8b50fc', 'mn': 'mov', 'ops': 'edx, dword ptr [eax - 4]'}, {'off': '0x18b', 'bytes': '8b08', 'mn': 'mov', 'ops': 'ecx, dword ptr [eax]'}, {'off': '0x18d', 'bytes': '894a04', 'mn': 'mov', 'ops': 'dword ptr [edx + 4], ecx'}, {'off': '0x190', 'bytes': 'c740fc00000000', 'mn': 'mov', 'ops': 'dword ptr [eax - 4], 0'}, {'off': '0x197', 'bytes': 'c70000000000', 'mn': 'mov', 'ops': 'dword ptr [eax], 0'}, {'off': '0x19d', 'bytes': '8b7df8', 'mn': 'mov', 'ops': 'edi, dword ptr [ebp - 8]'}, {'off': '0x1a0', 'bytes': '83c01c', 'mn': 'add', 'ops': 'eax, 0x1c'}, {'off': '0x1a3', 'bytes': '8b4d08', 'mn': 'mov', 'ops': 'ecx, dword ptr [ebp + 8]'}, {'off': '0x1a6', 'bytes': '4b', 'mn': 'dec', 'ops': 'ebx'}, {'off': '0x1a7', 'bytes': '0f8563ffffff', 'mn': 'jne', 'ops': '0x6f165050'}, {'off': '0x1ad', 'bytes': '8b55fc', 'mn': 'mov', 'ops': 'edx, dword ptr [ebp - 4]'}, {'off': '0x1b0', 'bytes': '6a00', 'mn': 'push', 'ops': '0'}, {'off': '0x1b2', 'bytes': '6afe', 'mn': 'push', 'ops': '-2'}, {'off': '0x1b4', 'bytes': '68c00ab86f', 'mn': 'push', 'ops': '0x6fb80ac0'}, {'off': '0x1b9', 'bytes': '52', 'mn': 'push', 'ops': 'edx'}, {'off': '0x1ba', 'bytes': 'e8cfb4fbff', 'mn': 'call', 'ops': '0x6f1205ce', 'target': '0x6f1205ce', 'in_extent': False}, {'off': '0x1bf', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x1c0', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x1c1', 'bytes': '5b', 'mn': 'pop', 'ops': 'ebx'}, {'off': '0x1c2', 'bytes': '8be5', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0x1c4', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x1c5', 'bytes': 'c20400', 'mn': 'ret', 'ops': '4'}], '0x6f165110': [{'off': '0x0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '51', 'mn': 'push', 'ops': 'ecx'}, {'off': '0x4', 'bytes': '53', 'mn': 'push', 'ops': 'ebx'}, {'off': '0x5', 'bytes': '8bd9', 'mn': 'mov', 'ops': 'ebx, ecx'}, {'off': '0x7', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x8', 'bytes': '8b7508', 'mn': 'mov', 'ops': 'esi, dword ptr [ebp + 8]'}, {'off': '0xb', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0xc', 'bytes': '8bfe', 'mn': 'mov', 'ops': 'edi, esi'}, {'off': '0xe', 'bytes': '8b4b08', 'mn': 'mov', 'ops': 'ecx, dword ptr [ebx + 8]'}, {'off': '0x11', 'bytes': '894dfc', 'mn': 'mov', 'ops': 'dword ptr [ebp - 4], ecx'}, {'off': '0x14', 'bytes': '3b7304', 'mn': 'cmp', 'ops': 'esi, dword ptr [ebx + 4]'}, {'off': '0x17', 'bytes': '734f', 'mn': 'jae', 'ops': '0x6f165178'}, {'off': '0x19', 'bytes': '8d3476', 'mn': 'lea', 'ops': 'esi, [esi + esi*2]'}, {'off': '0x1c', 'bytes': '8d7601', 'mn': 'lea', 'ops': 'esi, [esi + 1]'}, {'off': '0x1f', 'bytes': '8d34b1', 'mn': 'lea', 'ops': 'esi, [ecx + esi*4]'}, {'off': '0x22', 'bytes': '8d4efc', 'mn': 'lea', 'ops': 'ecx, [esi - 4]'}, {'off': '0x25', 'bytes': 'e886270000', 'mn': 'call', 'ops': '0x6f1678c0', 'target': '0x6f1678c0', 'in_extent': False}, {'off': '0x2a', 'bytes': '8b16', 'mn': 'mov', 'ops': 'edx, dword ptr [esi]'}, {'off': '0x2c', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0x2e', 'bytes': '7429', 'mn': 'je', 'ops': '0x6f165169'}, {'off': '0x30', 'bytes': '8b4e04', 'mn': 'mov', 'ops': 'ecx, dword ptr [esi + 4]'}, {'off': '0x33', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0x35', 'bytes': '7f04', 'mn': 'jg', 'ops': '0x6f16514b'}, {'off': '0x37', 'bytes': 'f7d1', 'mn': 'not', 'ops': 'ecx'}, {'off': '0x39', 'bytes': 'eb07', 'mn': 'jmp', 'ops': '0x6f165152', 'target': '0x6f165152', 'in_extent': True}, {'off': '0x3b', 'bytes': '8bc6', 'mn': 'mov', 'ops': 'eax, esi'}, {'off': '0x3d', 'bytes': '2b4204', 'mn': 'sub', 'ops': 'eax, dword ptr [edx + 4]'}, {'off': '0x40', 'bytes': '03c8', 'mn': 'add', 'ops': 'ecx, eax'}, {'off': '0x42', 'bytes': '8911', 'mn': 'mov', 'ops': 'dword ptr [ecx], edx'}, {'off': '0x44', 'bytes': '8b0e', 'mn': 'mov', 'ops': 'ecx, dword ptr [esi]'}, {'off': '0x46', 'bytes': '8b4604', 'mn': 'mov', 'ops': 'eax, dword ptr [esi + 4]'}, {'off': '0x49', 'bytes': '894104', 'mn': 'mov', 'ops': 'dword ptr [ecx + 4], eax'}, {'off': '0x4c', 'bytes': 'c70600000000', 'mn': 'mov', 'ops': 'dword ptr [esi], 0'}, {'off': '0x52', 'bytes': 'c7460400000000', 'mn': 'mov', 'ops': 'dword ptr [esi + 4], 0'}, {'off': '0x59', 'bytes': '47', 'mn': 'inc', 'ops': 'edi'}, {'off': '0x5a', 'bytes': '83c60c', 'mn': 'add', 'ops': 'esi, 0xc'}, {'off': '0x5d', 'bytes': '3b7b04', 'mn': 'cmp', 'ops': 'edi, dword ptr [ebx + 4]'}, {'off': '0x60', 'bytes': '72c0', 'mn': 'jb', 'ops': '0x6f165132'}, {'off': '0x62', 'bytes': '8b7508', 'mn': 'mov', 'ops': 'esi, dword ptr [ebp + 8]'}, {'off': '0x65', 'bytes': '8b4dfc', 'mn': 'mov', 'ops': 'ecx, dword ptr [ebp - 4]'}, {'off': '0x68', 'bytes': '6a10', 'mn': 'push', 'ops': '0x10'}, {'off': '0x6a', 'bytes': '6afe', 'mn': 'push', 'ops': '-2'}, {'off': '0x6c', 'bytes': '8d3c76', 'mn': 'lea', 'ops': 'edi, [esi + esi*2]'}, {'off': '0x6f', 'bytes': '8933', 'mn': 'mov', 'ops': 'dword ptr [ebx], esi'}, {'off': '0x71', 'bytes': '68480cb86f', 'mn': 'push', 'ops': '0x6fb80c48'}, {'off': '0x76', 'bytes': 'c1e702', 'mn': 'shl', 'ops': 'edi, 2'}, {'off': '0x79', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x7a', 'bytes': '51', 'mn': 'push', 'ops': 'ecx'}, {'off': '0x7b', 'bytes': 'e89eb4fbff', 'mn': 'call', 'ops': '0x6f12062e', 'target': '0x6f12062e', 'in_extent': False}, {'off': '0x80', 'bytes': '894308', 'mn': 'mov', 'ops': 'dword ptr [ebx + 8], eax'}, {'off': '0x83', 'bytes': '85c0', 'mn': 'test', 'ops': 'eax, eax'}, {'off': '0x85', 'bytes': '0f85ab000000', 'mn': 'jne', 'ops': '0x6f165246'}, {'off': '0x8b', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0x8c', 'bytes': '6afe', 'mn': 'push', 'ops': '-2'}, {'off': '0x8e', 'bytes': '68480cb86f', 'mn': 'push', 'ops': '0x6fb80c48'}, {'off': '0x93', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x94', 'bytes': 'e87fb4fbff', 'mn': 'call', 'ops': '0x6f120628', 'target': '0x6f120628', 'in_extent': False}, {'off': '0x99', 'bytes': '8b4dfc', 'mn': 'mov', 'ops': 'ecx, dword ptr [ebp - 4]'}, {'off': '0x9c', 'bytes': '894308', 'mn': 'mov', 'ops': 'dword ptr [ebx + 8], eax'}, {'off': '0x9f', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0xa1', 'bytes': '0f848f000000', 'mn': 'je', 'ops': '0x6f165246'}, {'off': '0xa7', 'bytes': '8b7b04', 'mn': 'mov', 'ops': 'edi, dword ptr [ebx + 4]'}, {'off': '0xaa', 'bytes': '3bf7', 'mn': 'cmp', 'ops': 'esi, edi'}, {'off': '0xac', 'bytes': '0f42fe', 'mn': 'cmovb', 'ops': 'edi, esi'}, {'off': '0xaf', 'bytes': '85ff', 'mn': 'test', 'ops': 'edi, edi'}, {'off': '0xb1', 'bytes': '7474', 'mn': 'je', 'ops': '0x6f165237'}, {'off': '0xb3', 'bytes': 'b8fcffffff', 'mn': 'mov', 'ops': 'eax, 0xfffffffc'}, {'off': '0xb8', 'bytes': '8d7104', 'mn': 'lea', 'ops': 'esi, [ecx + 4]'}, {'off': '0xbb', 'bytes': '2bc1', 'mn': 'sub', 'ops': 'eax, ecx'}, {'off': '0xbd', 'bytes': '894508', 'mn': 'mov', 'ops': 'dword ptr [ebp + 8], eax'}, {'off': '0xc0', 'bytes': '8d1430', 'mn': 'lea', 'ops': 'edx, [eax + esi]'}, {'off': '0xc3', 'bytes': '035308', 'mn': 'add', 'ops': 'edx, dword ptr [ebx + 8]'}, {'off': '0xc6', 'bytes': '741c', 'mn': 'je', 'ops': '0x6f1651f4'}, {'off': '0xc8', 'bytes': '8d4a04', 'mn': 'lea', 'ops': 'ecx, [edx + 4]'}, {'off': '0xcb', 'bytes': 'c70100000000', 'mn': 'mov', 'ops': 'dword ptr [ecx], 0'}, {'off': '0xd1', 'bytes': 'c7410400000000', 'mn': 'mov', 'ops': 'dword ptr [ecx + 4], 0'}, {'off': '0xd8', 'bytes': '8b46fc', 'mn': 'mov', 'ops': 'eax, dword ptr [esi - 4]'}, {'off': '0xdb', 'bytes': '8909', 'mn': 'mov', 'ops': 'dword ptr [ecx], ecx'}, {'off': '0xdd', 'bytes': 'f7d1', 'mn': 'not', 'ops': 'ecx'}, {'off': '0xdf', 'bytes': '8902', 'mn': 'mov', 'ops': 'dword ptr [edx], eax'}, {'off': '0xe1', 'bytes': '894a08', 'mn': 'mov', 'ops': 'dword ptr [edx + 8], ecx'}, {'off': '0xe4', 'bytes': '8d4efc', 'mn': 'lea', 'ops': 'ecx, [esi - 4]'}, {'off': '0xe7', 'bytes': 'e8c4260000', 'mn': 'call', 'ops': '0x6f1678c0', 'target': '0x6f1678c0', 'in_extent': False}, {'off': '0xec', 'bytes': '8b16', 'mn': 'mov', 'ops': 'edx, dword ptr [esi]'}, {'off': '0xee', 'bytes': '85d2', 'mn': 'test', 'ops': 'edx, edx'}, {'off': '0xf0', 'bytes': '7429', 'mn': 'je', 'ops': '0x6f16522b'}, {'off': '0xf2', 'bytes': '8b4e04', 'mn': 'mov', 'ops': 'ecx, dword ptr [esi + 4]'}, {'off': '0xf5', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0xf7', 'bytes': '7f04', 'mn': 'jg', 'ops': '0x6f16520d'}, {'off': '0xf9', 'bytes': 'f7d1', 'mn': 'not', 'ops': 'ecx'}, {'off': '0xfb', 'bytes': 'eb07', 'mn': 'jmp', 'ops': '0x6f165214', 'target': '0x6f165214', 'in_extent': True}, {'off': '0xfd', 'bytes': '8bc6', 'mn': 'mov', 'ops': 'eax, esi'}, {'off': '0xff', 'bytes': '2b4204', 'mn': 'sub', 'ops': 'eax, dword ptr [edx + 4]'}, {'off': '0x102', 'bytes': '03c8', 'mn': 'add', 'ops': 'ecx, eax'}, {'off': '0x104', 'bytes': '8911', 'mn': 'mov', 'ops': 'dword ptr [ecx], edx'}, {'off': '0x106', 'bytes': '8b0e', 'mn': 'mov', 'ops': 'ecx, dword ptr [esi]'}, {'off': '0x108', 'bytes': '8b4604', 'mn': 'mov', 'ops': 'eax, dword ptr [esi + 4]'}, {'off': '0x10b', 'bytes': '894104', 'mn': 'mov', 'ops': 'dword ptr [ecx + 4], eax'}, {'off': '0x10e', 'bytes': 'c70600000000', 'mn': 'mov', 'ops': 'dword ptr [esi], 0'}, {'off': '0x114', 'bytes': 'c7460400000000', 'mn': 'mov', 'ops': 'dword ptr [esi + 4], 0'}, {'off': '0x11b', 'bytes': '8b4508', 'mn': 'mov', 'ops': 'eax, dword ptr [ebp + 8]'}, {'off': '0x11e', 'bytes': '83c60c', 'mn': 'add', 'ops': 'esi, 0xc'}, {'off': '0x121', 'bytes': '4f', 'mn': 'dec', 'ops': 'edi'}, {'off': '0x122', 'bytes': '759c', 'mn': 'jne', 'ops': '0x6f1651d0'}, {'off': '0x124', 'bytes': '8b4dfc', 'mn': 'mov', 'ops': 'ecx, dword ptr [ebp - 4]'}, {'off': '0x127', 'bytes': '6a00', 'mn': 'push', 'ops': '0'}, {'off': '0x129', 'bytes': '6afe', 'mn': 'push', 'ops': '-2'}, {'off': '0x12b', 'bytes': '68480cb86f', 'mn': 'push', 'ops': '0x6fb80c48'}, {'off': '0x130', 'bytes': '51', 'mn': 'push', 'ops': 'ecx'}, {'off': '0x131', 'bytes': 'e888b3fbff', 'mn': 'call', 'ops': '0x6f1205ce', 'target': '0x6f1205ce', 'in_extent': False}, {'off': '0x136', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x137', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x138', 'bytes': '5b', 'mn': 'pop', 'ops': 'ebx'}, {'off': '0x139', 'bytes': '8be5', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0x13b', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x13c', 'bytes': 'c20400', 'mn': 'ret', 'ops': '4'}], '0x6f15fc50': [{'off': '0x0', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x1', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x2', 'bytes': '8bf9', 'mn': 'mov', 'ops': 'edi, ecx'}, {'off': '0x4', 'bytes': 'b8b4050000', 'mn': 'mov', 'ops': 'eax, 0x5b4'}, {'off': '0x9', 'bytes': 'bab4050000', 'mn': 'mov', 'ops': 'edx, 0x5b4'}, {'off': '0xe', 'bytes': '6a00', 'mn': 'push', 'ops': '0'}, {'off': '0x10', 'bytes': '2b4774', 'mn': 'sub', 'ops': 'eax, dword ptr [edi + 0x74]'}, {'off': '0x13', 'bytes': '3bc2', 'mn': 'cmp', 'ops': 'eax, edx'}, {'off': '0x15', 'bytes': '0f42d0', 'mn': 'cmovb', 'ops': 'edx, eax'}, {'off': '0x18', 'bytes': '8d4778', 'mn': 'lea', 'ops': 'eax, [edi + 0x78]'}, {'off': '0x1b', 'bytes': '034774', 'mn': 'add', 'ops': 'eax, dword ptr [edi + 0x74]'}, {'off': '0x1e', 'bytes': '52', 'mn': 'push', 'ops': 'edx'}, {'off': '0x1f', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0x20', 'bytes': 'ff7704', 'mn': 'push', 'ops': 'dword ptr [edi + 4]'}, {'off': '0x23', 'bytes': 'ff1538e9946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e938]', 'iat_slot': '0x6f94e938', 'iat_name': 'WS2_32.dll!#16'}, {'off': '0x29', 'bytes': '8bc8', 'mn': 'mov', 'ops': 'ecx, eax'}, {'off': '0x2b', 'bytes': '83f9ff', 'mn': 'cmp', 'ops': 'ecx, -1'}, {'off': '0x2e', 'bytes': '741a', 'mn': 'je', 'ops': '0x6f15fc9a'}, {'off': '0x30', 'bytes': '8b07', 'mn': 'mov', 'ops': 'eax, dword ptr [edi]'}, {'off': '0x32', 'bytes': '85c9', 'mn': 'test', 'ops': 'ecx, ecx'}, {'off': '0x34', 'bytes': '7507', 'mn': 'jne', 'ops': '0x6f15fc8d'}, {'off': '0x36', 'bytes': '8bcf', 'mn': 'mov', 'ops': 'ecx, edi'}, {'off': '0x38', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x39', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x3a', 'bytes': 'ff6024', 'mn': 'jmp', 'ops': 'dword ptr [eax + 0x24]'}, {'off': '0x3d', 'bytes': '6a01', 'mn': 'push', 'ops': '1'}, {'off': '0x3f', 'bytes': '51', 'mn': 'push', 'ops': 'ecx'}, {'off': '0x40', 'bytes': '6a00', 'mn': 'push', 'ops': '0'}, {'off': '0x42', 'bytes': '8bcf', 'mn': 'mov', 'ops': 'ecx, edi'}, {'off': '0x44', 'bytes': 'ff5020', 'mn': 'call', 'ops': 'dword ptr [eax + 0x20]'}, {'off': '0x47', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x48', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x49', 'bytes': 'c3', 'mn': 'ret', 'ops': ''}, {'off': '0x4a', 'bytes': 'ff1568e9946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e968]', 'iat_slot': '0x6f94e968', 'iat_name': 'WS2_32.dll!#111'}, {'off': '0x50', 'bytes': '3d33270000', 'mn': 'cmp', 'ops': 'eax, 0x2733'}, {'off': '0x55', 'bytes': '74f0', 'mn': 'je', 'ops': '0x6f15fc97'}, {'off': '0x57', 'bytes': '8b07', 'mn': 'mov', 'ops': 'eax, dword ptr [edi]'}, {'off': '0x59', 'bytes': '8bcf', 'mn': 'mov', 'ops': 'ecx, edi'}, {'off': '0x5b', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x5c', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x5d', 'bytes': 'ff6024', 'mn': 'jmp', 'ops': 'dword ptr [eax + 0x24]'}, {'off': '0x60', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x61', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x63', 'bytes': '51', 'mn': 'push', 'ops': 'ecx'}, {'off': '0x64', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x65', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x66', 'bytes': '8bf9', 'mn': 'mov', 'ops': 'edi, ecx'}, {'off': '0x68', 'bytes': '8d7744', 'mn': 'lea', 'ops': 'esi, [edi + 0x44]'}, {'off': '0x6b', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x6c', 'bytes': '8975fc', 'mn': 'mov', 'ops': 'dword ptr [ebp - 4], esi'}, {'off': '0x6f', 'bytes': 'ff1580e2946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e280]', 'iat_slot': '0x6f94e280', 'iat_name': 'KERNEL32.dll!EnterCriticalSection'}, {'off': '0x75', 'bytes': '837f04ff', 'mn': 'cmp', 'ops': 'dword ptr [edi + 4], -1'}, {'off': '0x79', 'bytes': '750d', 'mn': 'jne', 'ops': '0x6f15fcd8'}, {'off': '0x7b', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x7c', 'bytes': 'ff1584e2946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e284]', 'iat_slot': '0x6f94e284', 'iat_name': 'KERNEL32.dll!LeaveCriticalSection'}, {'off': '0x82', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x83', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x84', 'bytes': '8be5', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0x86', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x87', 'bytes': 'c3', 'mn': 'ret', 'ops': ''}, {'off': '0x88', 'bytes': '53', 'mn': 'push', 'ops': 'ebx'}, {'off': '0x89', 'bytes': '8da42400000000', 'mn': 'lea', 'ops': 'esp, [esp]'}, {'off': '0x90', 'bytes': '8b7770', 'mn': 'mov', 'ops': 'esi, dword ptr [edi + 0x70]'}, {'off': '0x93', 'bytes': '85f6', 'mn': 'test', 'ops': 'esi, esi'}, {'off': '0x95', 'bytes': '7e79', 'mn': 'jle', 'ops': '0x6f15fd60'}, {'off': '0x97', 'bytes': '6a00', 'mn': 'push', 'ops': '0'}, {'off': '0x99', 'bytes': 'ff7628', 'mn': 'push', 'ops': 'dword ptr [esi + 0x28]'}, {'off': '0x9c', 'bytes': 'c7462001000000', 'mn': 'mov', 'ops': 'dword ptr [esi + 0x20], 1'}, {'off': '0xa3', 'bytes': 'ff7630', 'mn': 'push', 'ops': 'dword ptr [esi + 0x30]'}, {'off': '0xa6', 'bytes': 'ff7704', 'mn': 'push', 'ops': 'dword ptr [edi + 4]'}, {'off': '0xa9', 'bytes': 'ff1544e9946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e944]', 'iat_slot': '0x6f94e944', 'iat_name': 'WS2_32.dll!#19'}, {'off': '0xaf', 'bytes': '8bd8', 'mn': 'mov', 'ops': 'ebx, eax'}, {'off': '0xb1', 'bytes': '83fbff', 'mn': 'cmp', 'ops': 'ebx, -1'}, {'off': '0xb4', 'bytes': '7446', 'mn': 'je', 'ops': '0x6f15fd4c'}, {'off': '0xb6', 'bytes': '8b4e28', 'mn': 'mov', 'ops': 'ecx, dword ptr [esi + 0x28]'}, {'off': '0xb9', 'bytes': '3bd9', 'mn': 'cmp', 'ops': 'ebx, ecx'}, {'off': '0xbb', 'bytes': '7c10', 'mn': 'jl', 'ops': '0x6f15fd1d'}, {'off': '0xbd', 'bytes': '8b07', 'mn': 'mov', 'ops': 'eax, dword ptr [edi]'}, {'off': '0xbf', 'bytes': '83c608', 'mn': 'add', 'ops': 'esi, 8'}, {'off': '0xc2', 'bytes': '6a01', 'mn': 'push', 'ops': '1'}, {'off': '0xc4', 'bytes': '51', 'mn': 'push', 'ops': 'ecx'}, {'off': '0xc5', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0xc6', 'bytes': '8bcf', 'mn': 'mov', 'ops': 'ecx, edi'}, {'off': '0xc8', 'bytes': 'ff501c', 'mn': 'call', 'ops': 'dword ptr [eax + 0x1c]'}, {'off': '0xcb', 'bytes': 'ebc3', 'mn': 'jmp', 'ops': '0x6f15fce0', 'target': '0x6f15fce0', 'in_extent': True}, {'off': '0xcd', 'bytes': '83fbff', 'mn': 'cmp', 'ops': 'ebx, -1'}, {'off': '0xd0', 'bytes': '742a', 'mn': 'je', 'ops': '0x6f15fd4c'}, {'off': '0xd2', 'bytes': '8b4e30', 'mn': 'mov', 'ops': 'ecx, dword ptr [esi + 0x30]'}, {'off': '0xd5', 'bytes': '8b4628', 'mn': 'mov', 'ops': 'eax, dword ptr [esi + 0x28]'}, {'off': '0xd8', 'bytes': '2bc3', 'mn': 'sub', 'ops': 'eax, ebx'}, {'off': '0xda', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0xdb', 'bytes': '8d0419', 'mn': 'lea', 'ops': 'eax, [ecx + ebx]'}, {'off': '0xde', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0xdf', 'bytes': '51', 'mn': 'push', 'ops': 'ecx'}, {'off': '0xe0', 'bytes': 'ff156ce4946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e46c]', 'iat_slot': '0x6f94e46c', 'iat_name': 'MSVCR120.dll!memmove'}, {'off': '0xe6', 'bytes': '295e28', 'mn': 'sub', 'ops': 'dword ptr [esi + 0x28], ebx'}, {'off': '0xe9', 'bytes': '83c40c', 'mn': 'add', 'ops': 'esp, 0xc'}, {'off': '0xec', 'bytes': 'ff75fc', 'mn': 'push', 'ops': 'dword ptr [ebp - 4]'}, {'off': '0xef', 'bytes': 'ff1584e2946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e284]', 'iat_slot': '0x6f94e284', 'iat_name': 'KERNEL32.dll!LeaveCriticalSection'}, {'off': '0xf5', 'bytes': '5b', 'mn': 'pop', 'ops': 'ebx'}, {'off': '0xf6', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0xf7', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0xf8', 'bytes': '8be5', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0xfa', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0xfb', 'bytes': 'c3', 'mn': 'ret', 'ops': ''}, {'off': '0xfc', 'bytes': 'ff1568e9946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e968]', 'iat_slot': '0x6f94e968', 'iat_name': 'WS2_32.dll!#111'}, {'off': '0x102', 'bytes': '3d33270000', 'mn': 'cmp', 'ops': 'eax, 0x2733'}, {'off': '0x107', 'bytes': '7407', 'mn': 'je', 'ops': '0x6f15fd60'}, {'off': '0x109', 'bytes': '8b07', 'mn': 'mov', 'ops': 'eax, dword ptr [edi]'}, {'off': '0x10b', 'bytes': '8bcf', 'mn': 'mov', 'ops': 'ecx, edi'}, {'off': '0x10d', 'bytes': 'ff5024', 'mn': 'call', 'ops': 'dword ptr [eax + 0x24]'}, {'off': '0x110', 'bytes': 'ff75fc', 'mn': 'push', 'ops': 'dword ptr [ebp - 4]'}, {'off': '0x113', 'bytes': 'ff1584e2946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e284]', 'iat_slot': '0x6f94e284', 'iat_name': 'KERNEL32.dll!LeaveCriticalSection'}, {'off': '0x119', 'bytes': '5b', 'mn': 'pop', 'ops': 'ebx'}, {'off': '0x11a', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x11b', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x11c', 'bytes': '8be5', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0x11e', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x11f', 'bytes': 'c3', 'mn': 'ret', 'ops': ''}, {'off': '0x120', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x121', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x123', 'bytes': '8b4508', 'mn': 'mov', 'ops': 'eax, dword ptr [ebp + 8]'}, {'off': '0x126', 'bytes': '8b00', 'mn': 'mov', 'ops': 'eax, dword ptr [eax]'}, {'off': '0x128', 'bytes': '8901', 'mn': 'mov', 'ops': 'dword ptr [ecx], eax'}, {'off': '0x12a', 'bytes': '8d4104', 'mn': 'lea', 'ops': 'eax, [ecx + 4]'}, {'off': '0x12d', 'bytes': '8900', 'mn': 'mov', 'ops': 'dword ptr [eax], eax'}, {'off': '0x12f', 'bytes': 'f7d0', 'mn': 'not', 'ops': 'eax'}, {'off': '0x131', 'bytes': '894108', 'mn': 'mov', 'ops': 'dword ptr [ecx + 8], eax'}, {'off': '0x134', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x135', 'bytes': 'c20400', 'mn': 'ret', 'ops': '4'}], '0x6f15fcb0': [{'off': '0x0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '51', 'mn': 'push', 'ops': 'ecx'}, {'off': '0x4', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x5', 'bytes': '57', 'mn': 'push', 'ops': 'edi'}, {'off': '0x6', 'bytes': '8bf9', 'mn': 'mov', 'ops': 'edi, ecx'}, {'off': '0x8', 'bytes': '8d7744', 'mn': 'lea', 'ops': 'esi, [edi + 0x44]'}, {'off': '0xb', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0xc', 'bytes': '8975fc', 'mn': 'mov', 'ops': 'dword ptr [ebp - 4], esi'}, {'off': '0xf', 'bytes': 'ff1580e2946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e280]', 'iat_slot': '0x6f94e280', 'iat_name': 'KERNEL32.dll!EnterCriticalSection'}, {'off': '0x15', 'bytes': '837f04ff', 'mn': 'cmp', 'ops': 'dword ptr [edi + 4], -1'}, {'off': '0x19', 'bytes': '750d', 'mn': 'jne', 'ops': '0x6f15fcd8'}, {'off': '0x1b', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x1c', 'bytes': 'ff1584e2946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e284]', 'iat_slot': '0x6f94e284', 'iat_name': 'KERNEL32.dll!LeaveCriticalSection'}, {'off': '0x22', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x23', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x24', 'bytes': '8be5', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0x26', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x27', 'bytes': 'c3', 'mn': 'ret', 'ops': ''}, {'off': '0x28', 'bytes': '53', 'mn': 'push', 'ops': 'ebx'}, {'off': '0x29', 'bytes': '8da42400000000', 'mn': 'lea', 'ops': 'esp, [esp]'}, {'off': '0x30', 'bytes': '8b7770', 'mn': 'mov', 'ops': 'esi, dword ptr [edi + 0x70]'}, {'off': '0x33', 'bytes': '85f6', 'mn': 'test', 'ops': 'esi, esi'}, {'off': '0x35', 'bytes': '7e79', 'mn': 'jle', 'ops': '0x6f15fd60'}, {'off': '0x37', 'bytes': '6a00', 'mn': 'push', 'ops': '0'}, {'off': '0x39', 'bytes': 'ff7628', 'mn': 'push', 'ops': 'dword ptr [esi + 0x28]'}, {'off': '0x3c', 'bytes': 'c7462001000000', 'mn': 'mov', 'ops': 'dword ptr [esi + 0x20], 1'}, {'off': '0x43', 'bytes': 'ff7630', 'mn': 'push', 'ops': 'dword ptr [esi + 0x30]'}, {'off': '0x46', 'bytes': 'ff7704', 'mn': 'push', 'ops': 'dword ptr [edi + 4]'}, {'off': '0x49', 'bytes': 'ff1544e9946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e944]', 'iat_slot': '0x6f94e944', 'iat_name': 'WS2_32.dll!#19'}, {'off': '0x4f', 'bytes': '8bd8', 'mn': 'mov', 'ops': 'ebx, eax'}, {'off': '0x51', 'bytes': '83fbff', 'mn': 'cmp', 'ops': 'ebx, -1'}, {'off': '0x54', 'bytes': '7446', 'mn': 'je', 'ops': '0x6f15fd4c'}, {'off': '0x56', 'bytes': '8b4e28', 'mn': 'mov', 'ops': 'ecx, dword ptr [esi + 0x28]'}, {'off': '0x59', 'bytes': '3bd9', 'mn': 'cmp', 'ops': 'ebx, ecx'}, {'off': '0x5b', 'bytes': '7c10', 'mn': 'jl', 'ops': '0x6f15fd1d'}, {'off': '0x5d', 'bytes': '8b07', 'mn': 'mov', 'ops': 'eax, dword ptr [edi]'}, {'off': '0x5f', 'bytes': '83c608', 'mn': 'add', 'ops': 'esi, 8'}, {'off': '0x62', 'bytes': '6a01', 'mn': 'push', 'ops': '1'}, {'off': '0x64', 'bytes': '51', 'mn': 'push', 'ops': 'ecx'}, {'off': '0x65', 'bytes': '56', 'mn': 'push', 'ops': 'esi'}, {'off': '0x66', 'bytes': '8bcf', 'mn': 'mov', 'ops': 'ecx, edi'}, {'off': '0x68', 'bytes': 'ff501c', 'mn': 'call', 'ops': 'dword ptr [eax + 0x1c]'}, {'off': '0x6b', 'bytes': 'ebc3', 'mn': 'jmp', 'ops': '0x6f15fce0', 'target': '0x6f15fce0', 'in_extent': True}, {'off': '0x6d', 'bytes': '83fbff', 'mn': 'cmp', 'ops': 'ebx, -1'}, {'off': '0x70', 'bytes': '742a', 'mn': 'je', 'ops': '0x6f15fd4c'}, {'off': '0x72', 'bytes': '8b4e30', 'mn': 'mov', 'ops': 'ecx, dword ptr [esi + 0x30]'}, {'off': '0x75', 'bytes': '8b4628', 'mn': 'mov', 'ops': 'eax, dword ptr [esi + 0x28]'}, {'off': '0x78', 'bytes': '2bc3', 'mn': 'sub', 'ops': 'eax, ebx'}, {'off': '0x7a', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0x7b', 'bytes': '8d0419', 'mn': 'lea', 'ops': 'eax, [ecx + ebx]'}, {'off': '0x7e', 'bytes': '50', 'mn': 'push', 'ops': 'eax'}, {'off': '0x7f', 'bytes': '51', 'mn': 'push', 'ops': 'ecx'}, {'off': '0x80', 'bytes': 'ff156ce4946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e46c]', 'iat_slot': '0x6f94e46c', 'iat_name': 'MSVCR120.dll!memmove'}, {'off': '0x86', 'bytes': '295e28', 'mn': 'sub', 'ops': 'dword ptr [esi + 0x28], ebx'}, {'off': '0x89', 'bytes': '83c40c', 'mn': 'add', 'ops': 'esp, 0xc'}, {'off': '0x8c', 'bytes': 'ff75fc', 'mn': 'push', 'ops': 'dword ptr [ebp - 4]'}, {'off': '0x8f', 'bytes': 'ff1584e2946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e284]', 'iat_slot': '0x6f94e284', 'iat_name': 'KERNEL32.dll!LeaveCriticalSection'}, {'off': '0x95', 'bytes': '5b', 'mn': 'pop', 'ops': 'ebx'}, {'off': '0x96', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0x97', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0x98', 'bytes': '8be5', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0x9a', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0x9b', 'bytes': 'c3', 'mn': 'ret', 'ops': ''}, {'off': '0x9c', 'bytes': 'ff1568e9946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e968]', 'iat_slot': '0x6f94e968', 'iat_name': 'WS2_32.dll!#111'}, {'off': '0xa2', 'bytes': '3d33270000', 'mn': 'cmp', 'ops': 'eax, 0x2733'}, {'off': '0xa7', 'bytes': '7407', 'mn': 'je', 'ops': '0x6f15fd60'}, {'off': '0xa9', 'bytes': '8b07', 'mn': 'mov', 'ops': 'eax, dword ptr [edi]'}, {'off': '0xab', 'bytes': '8bcf', 'mn': 'mov', 'ops': 'ecx, edi'}, {'off': '0xad', 'bytes': 'ff5024', 'mn': 'call', 'ops': 'dword ptr [eax + 0x24]'}, {'off': '0xb0', 'bytes': 'ff75fc', 'mn': 'push', 'ops': 'dword ptr [ebp - 4]'}, {'off': '0xb3', 'bytes': 'ff1584e2946f', 'mn': 'call', 'ops': 'dword ptr [0x6f94e284]', 'iat_slot': '0x6f94e284', 'iat_name': 'KERNEL32.dll!LeaveCriticalSection'}, {'off': '0xb9', 'bytes': '5b', 'mn': 'pop', 'ops': 'ebx'}, {'off': '0xba', 'bytes': '5f', 'mn': 'pop', 'ops': 'edi'}, {'off': '0xbb', 'bytes': '5e', 'mn': 'pop', 'ops': 'esi'}, {'off': '0xbc', 'bytes': '8be5', 'mn': 'mov', 'ops': 'esp, ebp'}, {'off': '0xbe', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0xbf', 'bytes': 'c3', 'mn': 'ret', 'ops': ''}, {'off': '0xc0', 'bytes': '55', 'mn': 'push', 'ops': 'ebp'}, {'off': '0xc1', 'bytes': '8bec', 'mn': 'mov', 'ops': 'ebp, esp'}, {'off': '0xc3', 'bytes': '8b4508', 'mn': 'mov', 'ops': 'eax, dword ptr [ebp + 8]'}, {'off': '0xc6', 'bytes': '8b00', 'mn': 'mov', 'ops': 'eax, dword ptr [eax]'}, {'off': '0xc8', 'bytes': '8901', 'mn': 'mov', 'ops': 'dword ptr [ecx], eax'}, {'off': '0xca', 'bytes': '8d4104', 'mn': 'lea', 'ops': 'eax, [ecx + 4]'}, {'off': '0xcd', 'bytes': '8900', 'mn': 'mov', 'ops': 'dword ptr [eax], eax'}, {'off': '0xcf', 'bytes': 'f7d0', 'mn': 'not', 'ops': 'eax'}, {'off': '0xd1', 'bytes': '894108', 'mn': 'mov', 'ops': 'dword ptr [ecx + 8], eax'}, {'off': '0xd4', 'bytes': '5d', 'mn': 'pop', 'ops': 'ebp'}, {'off': '0xd5', 'bytes': 'c20400', 'mn': 'ret', 'ops': '4'}]}, 'OUTB': {'0x6f15e890': [], '0x6f15e8d0': [], '0x6f15e910': [], '0x6f164ec0': [{'off': '0x23', 'mn': 'call', 'target': '0x6f12062e', 'known': False, 'target_pin': {'start': '0x6f12062e', 'end': '0x6f120766', 'size': 312, 'insns_n': 54, 'form': 'ret_cc', 'sha256': '043a15c072d523ec38ab28b93ce9860a0f0f184e36e87d65bbc46108f1bc65db', 'pre_cc': 0, 'prev_tail3': 'e6946f', 'post_cc': 10, 'next_head8': 'c601008bc1c3cccc', 'head8': 'ff257ce6946fff25', 'head16': 'ff257ce6946fff2580e6946fff2584e6'}}, {'off': '0x3a', 'mn': 'call', 'target': '0x6f120628', 'known': False, 'target_pin': {'start': '0x6f120628', 'end': '0x6f120766', 'size': 318, 'insns_n': 55, 'form': 'ret_cc', 'sha256': '9a5157c1f5e7c76318e22a9caebcd95889fc182be917766543058774da7e39b9', 'pre_cc': 0, 'prev_tail3': 'e6946f', 'post_cc': 10, 'next_head8': 'c601008bc1c3cccc', 'head8': 'ff2578e6946fff25', 'head16': 'ff2578e6946fff257ce6946fff2580e6'}}, {'off': '0x74', 'mn': 'call', 'target': '0x6f1205ce', 'known': False, 'target_pin': {'start': '0x6f1205ce', 'end': '0x6f120766', 'size': 408, 'insns_n': 70, 'form': 'ret_cc', 'sha256': '3f3ffcd44c9bfceab9ba83616531838562425f243bf107d3a841ab5dc338be0f', 'pre_cc': 1, 'prev_tail3': '0400cc', 'post_cc': 10, 'next_head8': 'c601008bc1c3cccc', 'head8': 'ff25c8e5946fff25', 'head16': 'ff25c8e5946fff25c4e5946fff25c0e5'}}, {'off': '0x13f', 'mn': 'call', 'target': '0x6f12062e', 'known': False, 'target_pin': {'start': '0x6f12062e', 'end': '0x6f120766', 'size': 312, 'insns_n': 54, 'form': 'ret_cc', 'sha256': '043a15c072d523ec38ab28b93ce9860a0f0f184e36e87d65bbc46108f1bc65db', 'pre_cc': 0, 'prev_tail3': 'e6946f', 'post_cc': 10, 'next_head8': 'c601008bc1c3cccc', 'head8': 'ff257ce6946fff25', 'head16': 'ff257ce6946fff2580e6946fff2584e6'}}, {'off': '0x158', 'mn': 'call', 'target': '0x6f120628', 'known': False, 'target_pin': {'start': '0x6f120628', 'end': '0x6f120766', 'size': 318, 'insns_n': 55, 'form': 'ret_cc', 'sha256': '9a5157c1f5e7c76318e22a9caebcd95889fc182be917766543058774da7e39b9', 'pre_cc': 0, 'prev_tail3': 'e6946f', 'post_cc': 10, 'next_head8': 'c601008bc1c3cccc', 'head8': 'ff2578e6946fff25', 'head16': 'ff2578e6946fff257ce6946fff2580e6'}}, {'off': '0x23a', 'mn': 'call', 'target': '0x6f1205ce', 'known': False, 'target_pin': {'start': '0x6f1205ce', 'end': '0x6f120766', 'size': 408, 'insns_n': 70, 'form': 'ret_cc', 'sha256': '3f3ffcd44c9bfceab9ba83616531838562425f243bf107d3a841ab5dc338be0f', 'pre_cc': 1, 'prev_tail3': '0400cc', 'post_cc': 10, 'next_head8': 'c601008bc1c3cccc', 'head8': 'ff25c8e5946fff25', 'head16': 'ff25c8e5946fff25c4e5946fff25c0e5'}}], '0x6f164f40': [{'off': '0xbf', 'mn': 'call', 'target': '0x6f12062e', 'known': False, 'target_pin': {'start': '0x6f12062e', 'end': '0x6f120766', 'size': 312, 'insns_n': 54, 'form': 'ret_cc', 'sha256': '043a15c072d523ec38ab28b93ce9860a0f0f184e36e87d65bbc46108f1bc65db', 'pre_cc': 0, 'prev_tail3': 'e6946f', 'post_cc': 10, 'next_head8': 'c601008bc1c3cccc', 'head8': 'ff257ce6946fff25', 'head16': 'ff257ce6946fff2580e6946fff2584e6'}}, {'off': '0xd8', 'mn': 'call', 'target': '0x6f120628', 'known': False, 'target_pin': {'start': '0x6f120628', 'end': '0x6f120766', 'size': 318, 'insns_n': 55, 'form': 'ret_cc', 'sha256': '9a5157c1f5e7c76318e22a9caebcd95889fc182be917766543058774da7e39b9', 'pre_cc': 0, 'prev_tail3': 'e6946f', 'post_cc': 10, 'next_head8': 'c601008bc1c3cccc', 'head8': 'ff2578e6946fff25', 'head16': 'ff2578e6946fff257ce6946fff2580e6'}}, {'off': '0x1ba', 'mn': 'call', 'target': '0x6f1205ce', 'known': False, 'target_pin': {'start': '0x6f1205ce', 'end': '0x6f120766', 'size': 408, 'insns_n': 70, 'form': 'ret_cc', 'sha256': '3f3ffcd44c9bfceab9ba83616531838562425f243bf107d3a841ab5dc338be0f', 'pre_cc': 1, 'prev_tail3': '0400cc', 'post_cc': 10, 'next_head8': 'c601008bc1c3cccc', 'head8': 'ff25c8e5946fff25', 'head16': 'ff25c8e5946fff25c4e5946fff25c0e5'}}], '0x6f165110': [{'off': '0x25', 'mn': 'call', 'target': '0x6f1678c0', 'known': False, 'target_pin': {'start': '0x6f1678c0', 'end': '0x6f167903', 'size': 67, 'insns_n': 29, 'form': 'ret_cc', 'sha256': 'e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa', 'pre_cc': 13, 'prev_tail3': '5f5ec3', 'post_cc': 13, 'next_head8': '56578bf98b470885', 'head8': '56578bf98b570885', 'head16': '56578bf98b570885d27e358b0703c28b'}}, {'off': '0x7b', 'mn': 'call', 'target': '0x6f12062e', 'known': False, 'target_pin': {'start': '0x6f12062e', 'end': '0x6f120766', 'size': 312, 'insns_n': 54, 'form': 'ret_cc', 'sha256': '043a15c072d523ec38ab28b93ce9860a0f0f184e36e87d65bbc46108f1bc65db', 'pre_cc': 0, 'prev_tail3': 'e6946f', 'post_cc': 10, 'next_head8': 'c601008bc1c3cccc', 'head8': 'ff257ce6946fff25', 'head16': 'ff257ce6946fff2580e6946fff2584e6'}}, {'off': '0x94', 'mn': 'call', 'target': '0x6f120628', 'known': False, 'target_pin': {'start': '0x6f120628', 'end': '0x6f120766', 'size': 318, 'insns_n': 55, 'form': 'ret_cc', 'sha256': '9a5157c1f5e7c76318e22a9caebcd95889fc182be917766543058774da7e39b9', 'pre_cc': 0, 'prev_tail3': 'e6946f', 'post_cc': 10, 'next_head8': 'c601008bc1c3cccc', 'head8': 'ff2578e6946fff25', 'head16': 'ff2578e6946fff257ce6946fff2580e6'}}, {'off': '0xe7', 'mn': 'call', 'target': '0x6f1678c0', 'known': False, 'target_pin': {'start': '0x6f1678c0', 'end': '0x6f167903', 'size': 67, 'insns_n': 29, 'form': 'ret_cc', 'sha256': 'e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa', 'pre_cc': 13, 'prev_tail3': '5f5ec3', 'post_cc': 13, 'next_head8': '56578bf98b470885', 'head8': '56578bf98b570885', 'head16': '56578bf98b570885d27e358b0703c28b'}}, {'off': '0x131', 'mn': 'call', 'target': '0x6f1205ce', 'known': False, 'target_pin': {'start': '0x6f1205ce', 'end': '0x6f120766', 'size': 408, 'insns_n': 70, 'form': 'ret_cc', 'sha256': '3f3ffcd44c9bfceab9ba83616531838562425f243bf107d3a841ab5dc338be0f', 'pre_cc': 1, 'prev_tail3': '0400cc', 'post_cc': 10, 'next_head8': 'c601008bc1c3cccc', 'head8': 'ff25c8e5946fff25', 'head16': 'ff25c8e5946fff25c4e5946fff25c0e5'}}], '0x6f15fc50': [{'kind': 'iat', 'off': '0x23', 'slot': '0x6f94e938', 'name': 'WS2_32.dll!#16'}, {'kind': 'indirect', 'off': '0x44', 'bytes': 'ff5020', 'ops': 'dword ptr [eax + 0x20]'}, {'kind': 'iat', 'off': '0x4a', 'slot': '0x6f94e968', 'name': 'WS2_32.dll!#111'}, {'kind': 'iat', 'off': '0x6f', 'slot': '0x6f94e280', 'name': 'KERNEL32.dll!EnterCriticalSection'}, {'kind': 'iat', 'off': '0x7c', 'slot': '0x6f94e284', 'name': 'KERNEL32.dll!LeaveCriticalSection'}, {'kind': 'iat', 'off': '0xa9', 'slot': '0x6f94e944', 'name': 'WS2_32.dll!#19'}, {'kind': 'indirect', 'off': '0xc8', 'bytes': 'ff501c', 'ops': 'dword ptr [eax + 0x1c]'}, {'kind': 'iat', 'off': '0xe0', 'slot': '0x6f94e46c', 'name': 'MSVCR120.dll!memmove'}, {'kind': 'iat', 'off': '0xef', 'slot': '0x6f94e284', 'name': 'KERNEL32.dll!LeaveCriticalSection'}, {'kind': 'iat', 'off': '0xfc', 'slot': '0x6f94e968', 'name': 'WS2_32.dll!#111'}, {'kind': 'indirect', 'off': '0x10d', 'bytes': 'ff5024', 'ops': 'dword ptr [eax + 0x24]'}, {'kind': 'iat', 'off': '0x113', 'slot': '0x6f94e284', 'name': 'KERNEL32.dll!LeaveCriticalSection'}], '0x6f15fcb0': [{'kind': 'iat', 'off': '0xf', 'slot': '0x6f94e280', 'name': 'KERNEL32.dll!EnterCriticalSection'}, {'kind': 'iat', 'off': '0x1c', 'slot': '0x6f94e284', 'name': 'KERNEL32.dll!LeaveCriticalSection'}, {'kind': 'iat', 'off': '0x49', 'slot': '0x6f94e944', 'name': 'WS2_32.dll!#19'}, {'kind': 'indirect', 'off': '0x68', 'bytes': 'ff501c', 'ops': 'dword ptr [eax + 0x1c]'}, {'kind': 'iat', 'off': '0x80', 'slot': '0x6f94e46c', 'name': 'MSVCR120.dll!memmove'}, {'kind': 'iat', 'off': '0x8f', 'slot': '0x6f94e284', 'name': 'KERNEL32.dll!LeaveCriticalSection'}, {'kind': 'iat', 'off': '0x9c', 'slot': '0x6f94e968', 'name': 'WS2_32.dll!#111'}, {'kind': 'indirect', 'off': '0xad', 'bytes': 'ff5024', 'ops': 'dword ptr [eax + 0x24]'}, {'kind': 'iat', 'off': '0xb3', 'slot': '0x6f94e284', 'name': 'KERNEL32.dll!LeaveCriticalSection'}]}, 'CEN': {'0x6f15e890': {'e8': ['0x6f163ae6', '0x6f165271'], 'e9': [], 'dw': [], 'stations': [{'site': '0x6f163ae6', 'win': {'before_hex': '76278b4e0c85c9750a578bce', 'after_hex': '8bc833d28bc7', 'before_at': '0x6f163ada'}, 'host_cand': {'cand_start': '0x6f163ac6', 'wall': 10, 'head8': 'cccccccccccccccc', 'back_dist': 32}}, {'site': '0x6f165271', 'win': {'before_hex': '741f8b4f0c85c9750a568bcf', 'after_hex': '8bc833d28bc6', 'before_at': '0x6f165265'}, 'host_cand': {'cand_start': '0x6f165108', 'wall': 8, 'head8': 'cccccccccccccccc', 'back_dist': 361}}], 'dw_ctx': {}}, '0x6f15e8d0': {'e8': ['0x6f163b36', '0x6f1652c1'], 'e9': [], 'dw': [], 'stations': [{'site': '0x6f163b36', 'win': {'before_hex': '76278b4f0c85c9750a568bcf', 'after_hex': '8bc833d28bc6', 'before_at': '0x6f163b2a'}, 'host_cand': {'cand_start': '0x6f163b15', 'wall': 11, 'head8': 'cccccccccccccccc', 'back_dist': 33}}, {'site': '0x6f1652c1', 'win': {'before_hex': '741f8b4f0c85c9750a568bcf', 'after_hex': '8bc833d28bc6', 'before_at': '0x6f1652b5'}, 'host_cand': {'cand_start': '0x6f165294', 'wall': 12, 'head8': 'cccccccccccccccc', 'back_dist': 45}}], 'dw_ctx': {}}, '0x6f15e910': {'e8': ['0x6f165311', '0x6f165931'], 'e9': [], 'dw': [], 'stations': [{'site': '0x6f165311', 'win': {'before_hex': '741f8b4f0c85c9750a568bcf', 'after_hex': '8bc833d28bc6', 'before_at': '0x6f165305'}, 'host_cand': {'cand_start': '0x6f1652e4', 'wall': 12, 'head8': 'cccccccccccccccc', 'back_dist': 45}}, {'site': '0x6f165931', 'win': {'before_hex': '3b1f76298b770c85f6750853', 'after_hex': '8bf033d28bc3', 'before_at': '0x6f165925'}, 'host_cand': {'cand_start': '0x6f165901', 'wall': 15, 'head8': 'cccccccccccccccc', 'back_dist': 48}}], 'dw_ctx': {}}, '0x6f164ec0': {'e8': ['0x6f163afe', '0x6f165289'], 'e9': [], 'dw': [], 'stations': [{'site': '0x6f163afe', 'win': {'before_hex': 'f185d274042bca03f9578bce', 'after_hex': '8b4e048bc1c1', 'before_at': '0x6f163af2'}, 'host_cand': {'cand_start': '0x6f163ac6', 'wall': 10, 'head8': 'cccccccccccccccc', 'back_dist': 56}}, {'site': '0x6f165289', 'win': {'before_hex': 'f185d274042bca03f1568bcf', 'after_hex': '5f5e5dc20800', 'before_at': '0x6f16527d'}, 'host_cand': {'cand_start': '0x6f165108', 'wall': 8, 'head8': 'cccccccccccccccc', 'back_dist': 385}}], 'dw_ctx': {}}, '0x6f164f40': {'e8': ['0x6f16196b', '0x6f163b4e', '0x6f1652d9'], 'e9': ['0x6f165351'], 'dw': [], 'stations': [{'site': '0x6f16196b', 'win': {'before_hex': '42040347343b027608508bca', 'after_hex': '8b473403c089', 'before_at': '0x6f16195f'}, 'host_cand': {'cand_start': '0x6f16188e', 'wall': 2, 'head8': 'cccc558bec535657', 'back_dist': 221}}, {'site': '0x6f163b4e', 'win': {'before_hex': 'f185d274042bca03f1568bcf', 'after_hex': '8b57048b4708', 'before_at': '0x6f163b42'}, 'host_cand': {'cand_start': '0x6f163b15', 'wall': 11, 'head8': 'cccccccccccccccc', 'back_dist': 57}}, {'site': '0x6f1652d9', 'win': {'before_hex': 'f185d274042bca03f1568bcf', 'after_hex': '5f5e5dc20800', 'before_at': '0x6f1652cd'}, 'host_cand': {'cand_start': '0x6f165294', 'wall': 12, 'head8': 'cccccccccccccccc', 'back_dist': 69}}], 'dw_ctx': {}}, '0x6f165110': {'e8': ['0x6f165329', '0x6f16594d'], 'e9': [], 'dw': [], 'stations': [{'site': '0x6f165329', 'win': {'before_hex': 'f185d274042bca03f1568bcf', 'after_hex': '5f5e5dc20800', 'before_at': '0x6f16531d'}, 'host_cand': {'cand_start': '0x6f1652e4', 'wall': 12, 'head8': 'cccccccccccccccc', 'back_dist': 69}}, {'site': '0x6f16594d', 'win': {'before_hex': 'd274068bce2bca03cb518bcf', 'after_hex': '8b47043bc30f', 'before_at': '0x6f165941'}, 'host_cand': {'cand_start': '0x6f165901', 'wall': 15, 'head8': 'cccccccccccccccc', 'back_dist': 76}}], 'dw_ctx': {}}, '0x6f15fc50': {'e8': ['0x6f16560a'], 'e9': [], 'dw': [], 'stations': [{'site': '0x6f16560a', 'win': {'before_hex': 'cccc558bec8b450c85c07509', 'after_hex': '5dc2080083f8', 'before_at': '0x6f1655fe'}, 'host_cand': {'cand_start': '0x6f1655f3', 'wall': 13, 'head8': 'cccccccccccccccc', 'back_dist': 23}}], 'dw_ctx': {}}, '0x6f15fcb0': {'e8': ['0x6f165618'], 'e9': [], 'dw': [], 'stations': [{'site': '0x6f165618', 'win': {'before_hex': 'a6ffff5dc2080083f8017505', 'after_hex': '5dc20800cccc', 'before_at': '0x6f16560c'}, 'host_cand': {'cand_start': '0x6f1655f3', 'wall': 13, 'head8': 'cccccccccccccccc', 'back_dist': 37}}], 'dw_ctx': {}}}, 'DIFF': [{'vs': '0x6f15e8d0', 'n_diff': 3, 'first_offs': ['0x8', '0x2c', '0x31'], 'ctx_hex': [['0x8', 'f810731e8d', 'f809731e8d'], ['0x2c', '0c10000000', '0c09000000'], ['0x31', 'b810000000', 'b809000000']]}, {'vs': '0x6f15e910', 'n_diff': 3, 'first_offs': ['0x8', '0x2c', '0x31'], 'ctx_hex': [['0x8', 'f810731e8d', 'f815731e8d'], ['0x2c', '0c10000000', '0c15000000'], ['0x31', 'b810000000', 'b815000000']]}], 'PCHK': {'ec0_f40': {'same_end': True, 'child_in_parent': True, 'child_pre_cc': 0, 'parent_subs_child': [{'off': '0x80', 'va': '0x6f164f40', 'form': 'ret4_nocc', 'next_head8': '558bec83ec085356'}]}, 'fc50_fcb0': {'same_end': True, 'child_in_parent': True, 'child_pre_cc': 0, 'parent_subs_child': []}}, 'NEW_REAL': {'start': '0x6f1678c0', 'end': '0x6f167903', 'size': 67, 'insns_n': 29, 'form': 'ret_cc', 'sha256': 'e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa', 'pre_cc': 13, 'prev_tail3': '5f5ec3', 'post_cc': 13, 'next_head8': '56578bf98b470885', 'head8': '56578bf98b570885', 'head16': '56578bf98b570885d27e358b0703c28b'}, 'PAD': {'0x6f12062e': {'slot': '0x6f94e67c', 'name': 'Storm.dll!#405'}, '0x6f120628': {'slot': '0x6f94e678', 'name': 'Storm.dll!#401'}, '0x6f1205ce': {'slot': '0x6f94e5c8', 'name': 'Storm.dll!#403'}}, 'W32': {'#1': 'accept', '#3': 'closesocket', '#6': 'getsockname', '#16': 'recv', '#17': 'recvfrom', '#19': 'send', '#111': 'WSAGetLastError'}, 'R277_JOIN': {'0x6f165250': {'sha256': 'd494ca2f40e6e55ebb145a11081a2207bf27d10ae30e863ad2fcb23fa45bf397', 'size': 68}, '0x6f1652a0': {'sha256': '14cd25b9da950cc6161c532ff09afb98ff2d258c5c09a25871e02458dd3de236', 'size': 68}, '0x6f1652f0': {'sha256': '3def3171c9d66cf81b223a3f3e4f85d2a185993ce4098e803fce3a6526af65a2', 'size': 68}, '0x6f165600': {'sha256': '98679e6754b0fa36b0626887588b1f99ede5948290813a8e63628a9db4df2277', 'size': 33}, '0x6f165630': {'sha256': 'c388503ac0ab3282ccb5d0959bd81caa24abe4b56ba21cb18e1a04089ea764fd', 'size': 37}}, 'PAD628_SHA': '9a5157c1f5e7c76318e22a9caebcd95889fc182be917766543058774da7e39b9', 'W32_LINE': '#111=WSAGetLastError/#16=recv/#19=send'}


def ws2_ordinal_names():
    """本机 SysWOW64 ws2_32.dll 静态导出表序号名（R265 先例机读）。"""
    root = os.environ.get("SystemRoot", r"C:\Windows")
    wd = open(os.path.join(root, "SysWOW64", "ws2_32.dll"), "rb").read()
    pe = struct.unpack_from("<I", wd, 0x3C)[0]
    nsec = struct.unpack_from("<H", wd, pe + 6)[0]
    opt_size = struct.unpack_from("<H", wd, pe + 20)[0]
    magic = struct.unpack_from("<H", wd, pe + 24)[0]
    dd_off = pe + 24 + (96 if magic == 0x10B else 112)
    exp_rva = struct.unpack_from("<I", wd, dd_off)[0]
    NULB = bytes([0])

    def r2o(rva):
        s0 = pe + 24 + opt_size
        for i in range(nsec):
            h = s0 + 40 * i
            vsz, va, rsz, roff = struct.unpack_from("<IIII", wd, h + 8)
            if va <= rva < va + max(vsz, rsz):
                return roff + (rva - va)
        return None

    eo = r2o(exp_rva)
    nname = struct.unpack_from("<I", wd, eo + 24)[0]
    wbase = struct.unpack_from("<I", wd, eo + 16)[0]
    aofn = r2o(struct.unpack_from("<I", wd, eo + 32)[0])
    aono = r2o(struct.unpack_from("<I", wd, eo + 36)[0])
    res = {}
    for i in range(nname):
        ordn = struct.unpack_from("<H", wd, aono + 2 * i)[0] + wbase
        nrva = struct.unpack_from("<I", wd, aofn + 4 * i)[0]
        no = r2o(nrva)
        res.setdefault(ordn, wd[no:wd.index(NULB, no)].decode("ascii", "replace"))
    return res


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    args = ap.parse_args()

    IATS = import_slots()
    EIGHT = [int(x, 16) for x in PIN["EIGHT"]]

    # ---- J0 基线 ----
    sha = hashlib.sha256(data).hexdigest()
    check(sha == GAME_DLL_SHA256, "Game.dll sha256 == 在档基线")
    check(sha == PIN["BASE"]["sha256"], "Game.dll sha256 == PIN.BASE")

    # ---- S1/S2/S3 八件 extent＋subs＋SEQ 逐件恒等（R277 PIN 复钉 join） ----
    for s in EIGHT:
        k = "0x%08x" % s
        p, insns, subs = pin_canon(s)
        check(p == PIN["EXT"][k], "extent %s PIN 逐字段恒等（R277 复钉 join）" % k)
        live_subs = [{"off": x["off"], "va": x["va"], "form": x["form"],
                      "next_head8": x["next_head8"]} for x in subs]
        check(live_subs == PIN["SUBS"][k], "subs %s 恒等" % k)
        live_seq = []
        for off, bhx, mn, ops in insns:
            row = {"off": "0x%x" % off, "bytes": bhx, "mn": mn, "ops": ops}
            if bhx.startswith("ff15") or bhx.startswith("ff25"):
                slot = int.from_bytes(bytes.fromhex(bhx[4:]), "little")
                row["iat_slot"] = "0x%08x" % slot
                row["iat_name"] = IATS.get("0x%08x" % slot)
            if mn in ("call", "jmp") and ops.startswith("0x"):
                tgt = int(ops, 16)
                row["target"] = "0x%08x" % tgt
                row["in_extent"] = s <= tgt < int(p["end"], 16)
            live_seq.append(row)
        check(live_seq == PIN["SEQ"][k], "SEQ %s 逐条恒等" % k)

    # ---- S4 57B 三件族差重导＋imm 三处定位 ----
    a = rb(0x6F15E890, 57)
    for d in PIN["DIFF"]:
        b = rb(int(d["vs"], 16), 57)
        offs = [i for i in range(57) if a[i] != b[i]]
        ctx = [["0x%x" % i, a[max(0, i - 1):i + 4].hex(),
                b[max(0, i - 1):i + 4].hex()] for i in offs]
        got = {"vs": d["vs"], "n_diff": len(offs),
               "first_offs": ["0x%x" % i for i in offs], "ctx_hex": ctx}
        check(got == d, "57B 族差重导 %s 恒等" % d["vs"])
    imms = {}
    for k in ("0x6f15e890", "0x6f15e8d0", "0x6f15e910"):
        blob = rb(int(k, 16), 57)
        imms[k] = {"cmp_imm": blob[8],
                   "slot_imm": int.from_bytes(blob[0x2c:0x30], "little"),
                   "ret_imm": int.from_bytes(blob[0x31:0x35], "little")}
    check(imms["0x6f15e890"] == {"cmp_imm": 0x10, "slot_imm": 0x10, "ret_imm": 0x10},
          "e890 imm 三处 {0x10} 机读")
    check(imms["0x6f15e8d0"] == {"cmp_imm": 9, "slot_imm": 9, "ret_imm": 9},
          "e8d0 imm 三处 {9} 机读")
    check(imms["0x6f15e910"] == {"cmp_imm": 0x15, "slot_imm": 0x15, "ret_imm": 0x15},
          "e910 imm 三处 {0x15} 机读")
    check(len({v["cmp_imm"] for v in imms.values()}) == 3, "三件 imm 全互异")

    # ---- S5 出站通道逐条＋靶甄别（桩带 join／真新靶） ----
    for k in PIN["EIGHT"]:
        live_out = []
        for row in PIN["SEQ"][k]:
            if "target" in row and not row["in_extent"]:
                tgt = row["target"]
                ent = {"off": row["off"], "mn": row["mn"], "target": tgt}
                if tgt in PIN["PAD"]:
                    ent["known"] = False
                    tp, _, _ = pin_canon(int(tgt, 16))
                    ent["target_pin"] = tp
                elif int(tgt, 16) in (0x6F165250, 0x6F1652A0, 0x6F1652F0,
                                      0x6F165340, 0x6F165360, 0x6F165600, 0x6F165630):
                    ent["known"] = True
                    ent["known_kind"] = "r277_seven"
                else:
                    ent["known"] = False
                    tp, _, _ = pin_canon(int(tgt, 16))
                    ent["target_pin"] = tp
                live_out.append(ent)
            elif row["mn"] == "call" and "iat_slot" not in row \
                    and not row["ops"].startswith("0x"):
                live_out.append({"kind": "indirect", "off": row["off"],
                                 "bytes": row["bytes"], "ops": row["ops"]})
            elif "iat_slot" in row:
                live_out.append({"kind": "iat", "off": row["off"],
                                 "slot": row["iat_slot"], "name": row["iat_name"]})
        check(live_out == PIN["OUTB"][k], "出站通道 %s 逐条恒等" % k)

    # ---- S6 桩带三靶＝Storm 既档域 join（PADBAND 形态学） ----
    for t, v in PIN["PAD"].items():
        tp, _, _ = pin_canon(int(t, 16))
        check(tp["head8"].startswith("ff25"), "桩靶 %s head ff25 形" % t)
        slot = int.from_bytes(bytes.fromhex(tp["head8"][4:12]), "little")
        check("0x%08x" % slot == v["slot"], "桩靶 %s slot 机读恒等" % t)
        check(IATS.get("0x%08x" % slot) == v["name"], "桩靶 %s = %s" % (t, v["name"]))
        check(tp["end"] == "0x6f120766", "桩靶 %s walk 同尾 0x6f120766" % t)
    check(PIN["PAD"]["0x6f120628"]["name"] == "Storm.dll!#401", "桩 #401 alloc 既档 join")
    check(PIN["PAD"]["0x6f1205ce"]["name"] == "Storm.dll!#403", "桩 #403 free 既档 join")
    check(PIN["PAD"]["0x6f12062e"]["name"] == "Storm.dll!#405", "桩 #405 垫带桩2 既档序号")
    p628, _, _ = pin_canon(0x6F120628)
    check(p628["sha256"] == PIN["PAD628_SHA"] and
          p628["sha256"] == "9a5157c1f5e7c76318e22a9caebcd95889fc182be917766543058774da7e39b9",
          "0x6f120628 walk sha == R269/R275 既档垫带指纹（逐位 join）")

    # ---- S7 真新靶 0x6f1678c0 extent live ----
    tp, _, _ = pin_canon(0x6F1678C0)
    check(tp == PIN["NEW_REAL"], "真新靶 0x6f1678c0 extent live 恒等")

    # ---- S8 census 三通道×8＋站窗＋宿主候选＋dw 槽邻域 ----
    for k in PIN["EIGHT"]:
        s = int(k, 16)
        c = census(s)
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
        check(ent == PIN["CEN"][k], "census %s 三通道＋站窗＋槽邻域恒等" % k)

    # ---- S9 父子 walk 关系（ec0⊃f40 子界形·fc50⊃fcb0 直穿形） ----
    pchk = PIN["PCHK"]
    ec0, f40 = PIN["EXT"]["0x6f164ec0"], PIN["EXT"]["0x6f164f40"]
    fc50, fcb0 = PIN["EXT"]["0x6f15fc50"], PIN["EXT"]["0x6f15fcb0"]
    check(ec0["end"] == f40["end"] and int(f40["start"], 16) > int(ec0["start"], 16)
          and int(f40["end"], 16) <= int(ec0["end"], 16) and f40["pre_cc"] == 0
          and pchk["ec0_f40"]["parent_subs_child"], "ec0⊃f40 ret4_nocc 子界形核")
    check(fc50["end"] == fcb0["end"] and int(fcb0["start"], 16) > int(fc50["start"], 16)
          and int(fcb0["end"], 16) <= int(fc50["end"], 16) and fcb0["pre_cc"] == 0
          and not pchk["fc50_fcb0"]["parent_subs_child"], "fc50⊃fcb0 直穿嵌套形核")

    # ---- S10 ws2_32 序号名 join（R265 先例机读） ----
    W = ws2_ordinal_names()
    for kk, vv in PIN["W32"].items():
        check(W.get(int(kk[1:])) == vv, "ws2_32 %s=%s join" % (kk, vv))

    # ---- S11 R277 七件骨架 sha 抽查 join ----
    for k, v in PIN["R277_JOIN"].items():
        blob = rb(int(k, 16), v["size"])
        check(hashlib.sha256(blob).hexdigest() == v["sha256"], "R277 骨架 %s sha live" % k)

    # ---- 摘要 ----
    E = PIN["EXT"]
    A("R278 探针（RENDER-BAND7B-EV·probe_render_band7b_ev.py）：R277 沿留移交①主面取证")
    A("＝R277 新钉八件 callee own-body 逐件 extent 复钉 join R277 PIN＋全 SEQ＋出站通道解析"
      "（Storm 桩带既档域勘正三桩＋真新靶 0x6f1678c0）＋census 三通道＋站窗＋宿主候选＋57B "
      "族差重导（取证窗·零桥 capstone＋PE 直读·零新 REA job）")
    A("＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-band7b-ev-r278/"
      "recon2→facts2.json→gen_probe2b·join 常量自 probe_render_band7_ev/band12_ev ast 提取），"
      "零手抄；--write 双跑＋--check 复跑同哈希（摘要纯 LF）。")
    A("[八件 extent 复钉＝R277 PIN 逐字段 live 恒等零重证复钉]＝"
      + "·".join("%s %dB/%d条 %s sha %s…（pre_cc%d/post_cc%d/sub%d）"
                 % (k, E[k]["size"], E[k]["insns_n"], E[k]["form"],
                    E[k]["sha256"][:8], E[k]["pre_cc"], E[k]["post_cc"],
                    len(PIN["SUBS"][k]))
                 for k in PIN["EIGHT"]) + "。")
    A("[主面①＝57B 三件 {0x6f15e890/0x6f15e8d0/0x6f15e910}＝容量规范化原语（读法演进如实登记"
      "＝R277「阈值 helper·grow」收窄正名）]＝thiscall (ecx·[ebp+8]=请求量)＝eax=[ebp+8]→cmp "
      "eax,imm 门→jae 紧邻子界臂（off 0x29 ret4_nocc）＝[ecx+0xc]=imm 容量域写＋mov eax,imm 返"
      "；<imm 臂＝lea ecx,[eax-1]/and ecx,eax 两段 2 幂判定→mov ecx,1/cmp/cmovb eax,ecx＝向上"
      "取 2 幂返＝imm 三处 {cmp@0x8·[ecx+0xc]@0x2d·mov@0x31} 逐件互异 {0x10/9/0x15}＝族差恰 "
      "3 字节 imm×3 重导定位（R277 head16 单点读法补全）＝e0341 既档 join 承原（FUN_6f163ad0 "
      "TSGrowableArray<16B> 容量门 callee）。")
    A("[主面②＝0x6f164ec0 584B/204 条双单元合 extent（子界 0x6f164f40 ret4_nocc@off 0x80）＋"
      "**Storm 桩带既档域勘正＝R277「新钉靶」三件正名非函数**]＝chunkA（off 0x0–0x7f·32 条）扩"
      "容臂＝shl eax,4（count*16＝16B 元素定量）→**E8×3 全打 Storm 桩带 {0x6f12062e=#405 桩2"
      "·0x6f120628=#401 alloc·0x6f1205ce=#403 free}（slot 机读 {0x6f94e67c/0x6f94e678/"
      "0x6f94e5c8}＋R269/R275 既档 sha 9a5157c1 逐位 join＝桩带内点 canonical walk 伪 extent"
      "·非函数·同尾 0x6f120766＝R275 尾真身 join）**＝#405(5 参 {size,old,tag 0x6fb80bd0,-2,"
      "0x10})→#401(4 参 {new,tag,-2,size})→movdqu 逐 16B 拷贝循环→#403(4 参 {0,tag,-2,old})"
      "＝旧块释放→ret 4＝「分配-拷贝-释放」形（标签常量 0x6fb80bd0 机读·内容语义不猜）；chunkB/C"
      "（off 0x80–0x245＝f40 段）＝0x1c=28B 槽步长逐槽摘链重排循环（对称摘链对 jg/not/jmp＋相"
      "对基址回填＋双清零）→count 写回→二次扩容（#405(5 参 tag 0x6fb80ac0)→#401→新块清零段＋"
      "[edx+0x18]=[[eax+0x10]]→同款重排循环 dec ebx）→#403 free→mov esp,ebp/ret 4。")
    A("[主面③＝0x6f164f40 456B/151 条独立 walk]＝即 ec0 chunkB/C（pre_cc0 无缝＝ec0 walk "
      "ret4_nocc 子界首·E9 入站恰 1＝0x6f165351＝R277 26B 尾跳既档 join）；E8 入站 3 站 "
      "{0x6f16196b/0x6f163b4e/0x6f1652d9}。")
    A("[主面④＝0x6f165110 319B/117 条＝12B 元素域重排+扩容体]＝thiscall (ecx·[ebp+8]=count)"
      "＝esi*3+1 定位（lea [esi+esi*2]+1＝12B 步长 0xc）→**E8 0x6f1678c0 两站（67B/29 ret_cc"
      " 真新 extent·head 56578bf9 无帧形·登记不展开＝本刀唯一真新钉）**→12B 元素摘链对循环→"
      "二次扩容 #405/#401（tag 0x6fb80c48 第三枚）→新块清零＋链回填负计数形变体→同款循环→"
      "#403 free→epilogue ret 4；E8 入站 2 站 {0x6f165329/0x6f16594d}。")
    A("[主面⑤＝0x6f15fc50 312B/130 条四臂合装体（subs×4）＋0x6f15fcb0 216B/89 条三臂同构独走"
      "（直穿嵌套形）]＝fc50 臂A（无帧 thiscall）＝**recv 臂**＝edx=min(0x5b4-[edi+0x74],0x5b4)"
      "（0x5b4=1460 缓冲量纲＝R269 2D00 既档 join）→eax=[edi+0x78]+[edi+0x74] 写指针→"
      "**WS2_32!#16**（#111=WSAGetLastError/#16=recv/#19=send）{sock,buf,len}→-1 臂 "
      "#111/0x2733 门→[eax+0x24] 断链（slot9）/0→同臂/>0→call [eax+0x20]（slot8 收到通知·push "
      "1/len/0）＝臂B＝**哨兵臂**（EnterCS [edi+0x44]→[edi+4]==-1 快速退＝R268 B800 同谱形）＝"
      "臂C（主路）＝esi=[edi+0x70] 会话域→[esi+0x20]=1 发送旗写→**WS2_32!#19 send** "
      "{sock,[esi+0x30],[esi+0x28],0}→全发完臂 call [eax+0x1c]（slot7·push 1/量/缓冲+8）/部分臂 "
      "**memmove** 缓冲头搬移 [esi+0x28] 扣减→LeaveCS＝臂D（off 0x120 ret4_nocc）＝节点构造微体"
      "（[[ebp+8]]→[ecx]/[ecx+4] 自指/[ecx+8]=not）ret 4＝fcb0＝臂B/C/D 独立同构（IAT 槽/常量/"
      "序列逐臂同形·pre_cc0＝fc50 walk 直穿其起点＝直穿嵌套非子界·与 ec0⊃f40 ret4_nocc 子界形"
      "两形态机械差如实登记）＝600 arg∈{0,1} 双臂分派（R277 既档 join）。")
    A("[census 三通道×8]＝e890 E8 {0x6f163ae6∈FUN_6f163ad0 域＋0x6f165271}·e8d0 {0x6f163b36"
      "＋0x6f1652c1}·e910 {0x6f165311＋0x6f165931∈R273 沿留①域}·ec0 {0x6f163afe＋"
      "0x6f165289}·f40 {0x6f16196b·0x6f163b4e·0x6f1652d9}＋E9 {0x6f165351＝R277 26B 尾跳既"
      "档 join}·110 {0x6f165329·0x6f16594d}·fc50 {0x6f16560a＝R277 600 臂1 既档 join}·"
      "fcb0 {0x6f165618＝600 臂2 既档 join}＝**0x6f163ad0 body 内站 0x6f163ae6 调 e890＝"
      "E-0341「FUN_6f163ad0→FUN_6f15e890 grow」既档 callee 关系机读直证**＝e0313g 既档 "
      "0x6f15fcb0 行与本窗 E8 机读并立如实注记（其站 0x6f15fd5d∈fc50 extent·非 E8/E9 "
      "通道＝域通道自证不归一）；站窗＋宿主候选逐站机读在 PIN＝dw 全零×8（0x6f963960/"
      "0x6f9639f0 表域归容＝DWSLOT 窗承原样·本刀零触碰）。")
    A("[join＝live 复验零漂移]＝R277 PIN 八件逐字段恒等（S1）＋R277 七件骨架 sha 抽查 "
      "live（S11）＋桩带三靶 slot/名/同尾/R269 指纹四重（S6）＋ws2_32 序号名机读 join "
      "（S10）＝骨架引用即闭。")
    A("验证＝探针 evidence/parsers/probe_render_band7b_ev.py %d/%d SELF-CHECK ALL PASS＝"
      "--write 双跑＋--check 复跑同哈希（摘要 evidence/summaries/render-band7b-ev.txt 纯 LF）。"
      % (len(CHECKS), len(CHECKS)))
    A("沿留移交（R279 起·按需域窗）＝①真新靶 0x6f1678c0 own-body 逐句（67B/29·登记不展开"
      "·另刀）＝②FUN_6f163ad0 own-body（E-0341 既档 caller 宿主·TSGrowableArray<16B> 槽分配"
      "体·站 0x6f163ae6 直证·另刀）＝③新 E8 站宿主归容 {0x6f165931/0x6f16594d∈R273 沿留①域"
      "·0x6f16196b·0x6f163ae6/b36/afe/b4e}＝④dw 槽表域归容＝DWSLOT 窗承原样＝⑤八件消费面/"
      "运行期通道＝他机承原样＝⑥R277/R272/R269/R271 沿留余项承原样＝**R277 沿留移交①就此闭合"
      "（八件 own-body extent＋全 SEQ 754 条＋census 三通道＋桩带勘正三桩＋真新靶甄别落档不"
      "落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）"
      "或台账 R278 节「R277 沿留移交①就此闭合」句核落库＝提交后收班。")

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
