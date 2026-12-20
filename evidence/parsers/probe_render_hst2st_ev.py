# -*- coding: utf-8 -*-
# R273 探针（RENDER-HST2ST-EV·probe_render_hst2st_ev.py）：R268 沿留移交④「E8 两站宿主域窗」取证
# ＝两站宿主归容定谳＋候选边界勘正＋双站分派容器体级（取证窗·零桥 capstone＋PE 直读·零新 REA job）
# ＝查库先行＝空洞成立＝0x6f15ab55/0x6f15afec 两站宿主 own-body 全 SEQ 与真边界零在档（R268 注记五十三 BAND4-EV
#   仅钉 census 站窗＋宿主候选启发式 0x6f15aac3/0x6f15af93 非定谳）；0x6f15aac0/0x6f15af90/0x6f166c13/0x6f166c64/
#   0x6f8ba328/0x6f8ba388/0x6f8ba9f2 全库零在档＝本窗执行。
# ＝join 基准＝R268 注记五十三（census E8 恰 2 站＋候选启发式 extent/kind＋站窗 before/after）＋R270 注记五十七
#   （0x6f15ac40 构造体 extent·pre4·查体 0x6f164140·断开辅助 0x6f1604a0·标签 0x6f9636dc·Storm!#401 0x6f120628）
#   ＋R271 注记五十八（无缝零垫 pre_cc0 先例形）＋R264 注记四十八（host_of/host_contain 双通道先例形）＋V717 注记
#   五十（非函数边界勘正先例形）＋e0278（0x6f771234 __CxxFrameHandler3 IAT thunk·0x6f771125 __security_check_
#   cookie）＋e0341（0x6f166ba0 IOCP/OsTcp.cpp 投递头段引用级）＋0x6fb6a774 GS cookie 既档。
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-hst2st-ev-r272/recon*.py→facts_all.json
#   →gen_emit.py），零手抄；--write 双跑＋--check 复跑同哈希。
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
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-hst2st-ev.txt")
TEXT = next(s for s in secs if s[0] == ".text")
tva, troff, trsz = TEXT[1], TEXT[3], TEXT[4]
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


def body_walk(start, cap=8192):
    va = start
    insns = []
    while va - start < cap:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            return insns, va, "cc_wall"
        ins = next(md.disasm(b, va))
        nxt = va + ins.size
        if ins.mnemonic == "ret" and rb(nxt, 1) == b"\xcc":
            insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            return insns, nxt, "ret%s_cc" % ins.op_str
        insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va = nxt
    return insns, va, "too_long"


def fmt_seq(rows):
    return NL.join("%x|%s|%s|%s" % r for r in rows)


def cc_before(start, maxscan=64):
    n = 0
    while n < maxscan and rb(start - 1 - n, 1) == b"\xcc":
        n += 1
    return n


def cc_after(end, maxscan=64):
    n = 0
    while n < maxscan and rb(end + n, 1) == b"\xcc":
        n += 1
    return n


def census_e8e9(target):
    e8, e9 = [], []
    for i in range(len(TB) - 4):
        if TB[i] in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", TB, i + 1)[0]
            if tva + i + 5 + rel == target:
                (e8 if TB[i] == 0xE8 else e9).append(tva + i)
    return e8, e9


def census_dw(target):
    pat = struct.pack("<I", target)
    out = []
    j = data.find(pat)
    while j >= 0:
        nm = "?"
        for s in secs:
            nm2, va, rawoff, rawsz = s[0], s[1], s[3], s[4]
            if rawoff <= j < rawoff + rawsz:
                nm = "%s:0x%08x" % (nm2, va + (j - rawoff))
        out.append(nm)
        j = data.find(pat, j + 1)
    return out


def rva2off(rva):
    for s in secs:
        nm, va, rawoff, rawsz = s[0], s[1], s[3], s[4]
        rva_start = va - base
        if rva_start <= rva < rva_start + rawsz:
            return rawoff + (rva - rva_start)
    return None


def resolve_iat(slot_va):
    slot_rva = slot_va - base
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    dd_off = e_lfanew + 0x18 + 96
    imp_rva, _sz = struct.unpack_from("<II", data, dd_off + 8)
    off_desc = rva2off(imp_rva)
    i = 0
    while True:
        oft, ts, fc, name_rva, ft = struct.unpack_from("<IIIII", data, off_desc + i * 20)
        if oft == 0 and ft == 0:
            break
        t_rva = oft if oft else ft
        t_off = rva2off(t_rva)
        k = 0
        while True:
            v = struct.unpack_from("<I", data, t_off + k * 4)[0]
            if v == 0:
                break
            if ft + k * 4 == slot_rva:
                dll_off = rva2off(name_rva)
                dll = data[dll_off:data.find(b"\x00", dll_off)].decode("ascii", errors="replace")
                if v & 0x80000000:
                    return "%s!#%d" % (dll, v & 0x7FFFFFFF)
                hn = rva2off(v & 0x7FFFFFFF)
                return "%s!%s" % (dll, data[hn + 2:data.find(b"\x00", hn + 2)].decode("ascii", errors="replace"))
            k += 1
        i += 1
    return None


def extent(start):
    insns, end, form = body_walk(start)
    ccn = cc_before(start)
    pcn = cc_after(end)
    return insns, end, form, ccn, pcn


def seq_map(seq):
    m = {}
    for r in seq.split(NL):
        p = r.split("|")
        m[int(p[0], 16)] = p
    return m


def rowat(m, off):
    return m[int(off, 16)]


PIN = PIN = {'cand_A': {'cand': '0x6f15aac3', 'end': '0x6f15ab92', 'size': 207, 'insns_n': 70, 'form': 'ret0x20_cc', 'head8': '6aff6828a38b6f64', 'pre_byte': 'ec', 'pro3_before': '558bec'}, 'cand_B': {'cand': '0x6f15af93', 'end': '0x6f15b036', 'size': 163, 'insns_n': 57, 'form': 'ret0x1c_cc', 'head8': '6aff6888a38b6f64', 'pre_byte': 'ec', 'pro3_before': '558bec'}, 'host_A': {'start': '0x6f15aac0', 'end': '0x6f15ab92', 'size': 210, 'insns_n': 72, 'form': 'ret0x20_cc', 'sha256': '8fa945e7418a1b8781dee175620bffeb947eb481f12d4d4492384107428e63f8', 'head8': '558bec6aff6828a3', 'pre_cc_n': 0, 'prev_tail3': '5dc218', 'post_cc_n': 14, 'next_head8': '558bec8b45088901', 'next_body': '0x6f15aba0', 'site': '0x6f15ab55', 'site_off': '0x95', 'st_before12': '108b4d2485c9740951508bce', 'st_after12': '8bcee8df95000085c074128b', 'site_bytes': 'e8a6ac0000', 'site_insn': 'call 0x6f165800', 'census_e8': ['0x6f166c13'], 'census_e9': [], 'census_dw': [], 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|6828a38b6f|push|0x6f8ba328\na|64a100000000|mov|eax, dword ptr fs:[0]\n10|50|push|eax\n11|51|push|ecx\n12|56|push|esi\n13|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n18|33c5|xor|eax, ebp\n1a|50|push|eax\n1b|8d45f4|lea|eax, [ebp - 0xc]\n1e|64a300000000|mov|dword ptr fs:[0], eax\n24|8bf1|mov|esi, ecx\n26|8975f0|mov|dword ptr [ebp - 0x10], esi\n29|ff751c|push|dword ptr [ebp + 0x1c]\n2c|ff7518|push|dword ptr [ebp + 0x18]\n2f|ff7514|push|dword ptr [ebp + 0x14]\n32|ff7510|push|dword ptr [ebp + 0x10]\n35|ff7508|push|dword ptr [ebp + 8]\n38|e8d3050000|call|0x6f15b0d0\n3d|6a00|push|0\n3f|56|push|esi\n40|ff750c|push|dword ptr [ebp + 0xc]\n43|c7061839966f|mov|dword ptr [esi], 0x6f963918\n49|c7863006000001000000|mov|dword ptr [esi + 0x630], 1\n53|ff7604|push|dword ptr [esi + 4]\n56|c745fc00000000|mov|dword ptr [ebp - 4], 0\n5d|ff15f0e2946f|call|dword ptr [0x6f94e2f0]\n63|85c0|test|eax, eax\n65|751c|jne|0x6f15ab43\n67|50|push|eax\n68|8bce|mov|ecx, esi\n6a|e871590000|call|0x6f1604a0\n6f|8bc6|mov|eax, esi\n71|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n74|64890d00000000|mov|dword ptr fs:[0], ecx\n7b|59|pop|ecx\n7c|5e|pop|esi\n7d|8be5|mov|esp, ebp\n7f|5d|pop|ebp\n80|c22000|ret|0x20\n83|8b4520|mov|eax, dword ptr [ebp + 0x20]\n86|85c0|test|eax, eax\n88|7410|je|0x6f15ab5a\n8a|8b4d24|mov|ecx, dword ptr [ebp + 0x24]\n8d|85c9|test|ecx, ecx\n8f|7409|je|0x6f15ab5a\n91|51|push|ecx\n92|50|push|eax\n93|8bce|mov|ecx, esi\n95|e8a6ac0000|call|0x6f165800\n9a|8bce|mov|ecx, esi\n9c|e8df950000|call|0x6f164140\na1|85c0|test|eax, eax\na3|7412|je|0x6f15ab77\na5|8b4e60|mov|ecx, dword ptr [esi + 0x60]\na8|6a01|push|1\naa|56|push|esi\nab|e810770000|call|0x6f162280\nb0|8bce|mov|ecx, esi\nb2|e8a9b60000|call|0x6f166220\nb7|8bce|mov|ecx, esi\nb9|e8c2540000|call|0x6f160040\nbe|8bc6|mov|eax, esi\nc0|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\nc3|64890d00000000|mov|dword ptr fs:[0], ecx\nca|59|pop|ecx\ncb|5e|pop|esi\ncc|8be5|mov|esp, ebp\nce|5d|pop|ebp\ncf|c22000|ret|0x20'}, 'host_B': {'start': '0x6f15af90', 'end': '0x6f15b036', 'size': 166, 'insns_n': 59, 'form': 'ret0x1c_cc', 'sha256': '390e674bfe3dcff947b256ab6a50c81feeb0c0bb3b06fb2ce8b5c1ab1ec4ed28', 'head8': '558bec6aff6888a3', 'pre_cc_n': 2, 'prev_tail3': '5dc214', 'post_cc_n': 10, 'next_head8': '558bec6aff68c3a3', 'next_body': '0x6f15b040', 'site': '0x6f15afec', 'site_off': '0x5c', 'st_before12': '108b452085c0740950518bce', 'st_after12': '8bcee8489100006a0185c075', 'site_bytes': 'e80fa80000', 'site_insn': 'call 0x6f165800', 'census_e8': ['0x6f166c64'], 'census_e9': [], 'census_dw': [], 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|6888a38b6f|push|0x6f8ba388\na|64a100000000|mov|eax, dword ptr fs:[0]\n10|50|push|eax\n11|51|push|ecx\n12|56|push|esi\n13|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n18|33c5|xor|eax, ebp\n1a|50|push|eax\n1b|8d45f4|lea|eax, [ebp - 0xc]\n1e|64a300000000|mov|dword ptr fs:[0], eax\n24|8bf1|mov|esi, ecx\n26|8975f0|mov|dword ptr [ebp - 0x10], esi\n29|ff7518|push|dword ptr [ebp + 0x18]\n2c|ff7514|push|dword ptr [ebp + 0x14]\n2f|ff7510|push|dword ptr [ebp + 0x10]\n32|ff750c|push|dword ptr [ebp + 0xc]\n35|ff7508|push|dword ptr [ebp + 8]\n38|e803010000|call|0x6f15b0d0\n3d|8b4d1c|mov|ecx, dword ptr [ebp + 0x1c]\n40|c745fc00000000|mov|dword ptr [ebp - 4], 0\n47|c7066039966f|mov|dword ptr [esi], 0x6f963960\n4d|85c9|test|ecx, ecx\n4f|7410|je|0x6f15aff1\n51|8b4520|mov|eax, dword ptr [ebp + 0x20]\n54|85c0|test|eax, eax\n56|7409|je|0x6f15aff1\n58|50|push|eax\n59|51|push|ecx\n5a|8bce|mov|ecx, esi\n5c|e80fa80000|call|0x6f165800\n61|8bce|mov|ecx, esi\n63|e848910000|call|0x6f164140\n68|6a01|push|1\n6a|85c0|test|eax, eax\n6c|751b|jne|0x6f15b019\n6e|8bce|mov|ecx, esi\n70|e89b540000|call|0x6f1604a0\n75|8bc6|mov|eax, esi\n77|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n7a|64890d00000000|mov|dword ptr fs:[0], ecx\n81|59|pop|ecx\n82|5e|pop|esi\n83|8be5|mov|esp, ebp\n85|5d|pop|ebp\n86|c21c00|ret|0x1c\n89|8b4e60|mov|ecx, dword ptr [esi + 0x60]\n8c|56|push|esi\n8d|e85e720000|call|0x6f162280\n92|8bc6|mov|eax, esi\n94|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n97|64890d00000000|mov|dword ptr fs:[0], ecx\n9e|59|pop|ecx\n9f|5e|pop|esi\na0|8be5|mov|esp, ebp\na2|5d|pop|ebp\na3|c21c00|ret|0x1c'}, 'container': {'start': '0x6f166ba0', 'end': '0x6f166c7b', 'size': 219, 'insns_n': 68, 'form': 'ret0x18_cc', 'sha256': '0de9cb23299f2575b94ae8787a13c3f1a3a28ccbd9be721e1860a4e35eb4258f', 'head8': '558bec6aff68f2a9', 'pre_cc_n': 2, 'prev_tail3': '5dc208', 'post_cc_n': 5, 'next_head8': '558bec83ec085356', 'next_body': '0x6f166c80', 'census_e8': ['0x6f15f3f6', '0x6f15f434', '0x6f1664bb'], 'census_e9': [], 'census_dw': [], 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68f2a98b6f|push|0x6f8ba9f2\na|64a100000000|mov|eax, dword ptr fs:[0]\n10|50|push|eax\n11|83ec08|sub|esp, 8\n14|56|push|esi\n15|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n1a|33c5|xor|eax, ebp\n1c|50|push|eax\n1d|8d45f4|lea|eax, [ebp - 0xc]\n20|64a300000000|mov|dword ptr fs:[0], eax\n26|8bf1|mov|esi, ecx\n28|83be1806000000|cmp|dword ptr [esi + 0x618], 0\n2f|6a00|push|0\n31|7457|je|0x6f166c2a\n33|68dc0a0000|push|0xadc\n38|68dc36966f|push|0x6f9636dc\n3d|6850060000|push|0x650\n42|e8419afbff|call|0x6f120628\n47|8945f0|mov|dword ptr [ebp - 0x10], eax\n4a|8945ec|mov|dword ptr [ebp - 0x14], eax\n4d|c745fc00000000|mov|dword ptr [ebp - 4], 0\n54|85c0|test|eax, eax\n56|7471|je|0x6f166c69\n58|ff751c|push|dword ptr [ebp + 0x1c]\n5b|8bc8|mov|ecx, eax\n5d|ff7518|push|dword ptr [ebp + 0x18]\n60|ff7514|push|dword ptr [ebp + 0x14]\n63|ff7510|push|dword ptr [ebp + 0x10]\n66|ff750c|push|dword ptr [ebp + 0xc]\n69|ff7508|push|dword ptr [ebp + 8]\n6c|ffb618060000|push|dword ptr [esi + 0x618]\n72|56|push|esi\n73|e8a83effff|call|0x6f15aac0\n78|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n7b|64890d00000000|mov|dword ptr fs:[0], ecx\n82|59|pop|ecx\n83|5e|pop|esi\n84|8be5|mov|esp, ebp\n86|5d|pop|ebp\n87|c21800|ret|0x18\n8a|68e60a0000|push|0xae6\n8f|68dc36966f|push|0x6f9636dc\n94|6830060000|push|0x630\n99|e8ea99fbff|call|0x6f120628\n9e|8945ec|mov|dword ptr [ebp - 0x14], eax\na1|8945f0|mov|dword ptr [ebp - 0x10], eax\na4|c745fc01000000|mov|dword ptr [ebp - 4], 1\nab|85c0|test|eax, eax\nad|741a|je|0x6f166c69\naf|ff751c|push|dword ptr [ebp + 0x1c]\nb2|8bc8|mov|ecx, eax\nb4|ff7518|push|dword ptr [ebp + 0x18]\nb7|ff7514|push|dword ptr [ebp + 0x14]\nba|ff7510|push|dword ptr [ebp + 0x10]\nbd|ff750c|push|dword ptr [ebp + 0xc]\nc0|ff7508|push|dword ptr [ebp + 8]\nc3|56|push|esi\nc4|e82743ffff|call|0x6f15af90\nc9|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\ncc|64890d00000000|mov|dword ptr fs:[0], ecx\nd3|59|pop|ecx\nd4|5e|pop|esi\nd5|8be5|mov|esp, ebp\nd7|5d|pop|ebp\nd8|c21800|ret|0x18'}, 'station_A': {'station': '0x6f166c13', 'off': '0x73', 'on_boundary': True, 'row': '73|e8a83effff|call|0x6f15aac0', 'before12': '750cff7508ffb61806000056', 'after12': '8b4df464890d00000000595e'}, 'station_B': {'station': '0x6f166c64', 'off': '0xc4', 'on_boundary': True, 'row': 'c4|e82743ffff|call|0x6f15af90', 'before12': '7514ff7510ff750cff750856', 'after12': '8b4df464890d00000000595e'}, 'eh_A': {'start': '0x6f8ba328', 'rows': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4af4|mov|ecx, dword ptr [edx - 0xc]\na|33c8|xor|ecx, eax\nc|e8ec6debff|call|0x6f771125\n11|b874a9ad6f|mov|eax, 0x6fada974\n16|e9f16eebff|jmp|0x6f771234', 'funcinfo': '0x6fada974', 'funcinfo_magic': 429065506, 'funcinfo_sec': '.rdata', 'dw_sites': ['0x6f15aac6']}, 'eh_B': {'start': '0x6f8ba388', 'rows': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4af4|mov|ecx, dword ptr [edx - 0xc]\na|33c8|xor|ecx, eax\nc|e88c6debff|call|0x6f771125\n11|b8a0a9ad6f|mov|eax, 0x6fada9a0\n16|e9916eebff|jmp|0x6f771234', 'funcinfo': '0x6fada9a0', 'funcinfo_magic': 429065506, 'funcinfo_sec': '.rdata', 'dw_sites': ['0x6f15af96']}, 'eh_C': {'start': '0x6f8ba9f2', 'rows': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4af0|mov|ecx, dword ptr [edx - 0x10]\na|33c8|xor|ecx, eax\nc|e82267ebff|call|0x6f771125\n11|b8d0abad6f|mov|eax, 0x6fadabd0\n16|e92768ebff|jmp|0x6f771234', 'funcinfo': '0x6fadabd0', 'funcinfo_magic': 429065506, 'funcinfo_sec': '.rdata', 'dw_sites': ['0x6f166ba6']}, 'vt_A': ['6f1655d0', '6f161dd0', '6f15db40', '6f15ef50', '6f15d510', '6f1611d0', '6f160040', '6f15f860'], 'vt_B': ['6f165600', '6f161dd0', '6f15db70', '6f15ef50', '6f15d890', '6f1611e0', '6f160080', '6f15f860'], 'init5': {'start': '0x6f15b0d0', 'end': '0x6f15b152', 'size': 130, 'insns_n': 37, 'form': 'ret0x14_cc', 'sha256': 'a72b15feadbebf65842e11b4e1be8ab1111fff55b0579deb0df0d53435e8d22c', 'head8': '558bec56ff75188b', 'pre_cc_n': 7, 'prev_tail3': '5dc204', 'post_cc_n': 14, 'next_head8': 'c74104ffffffff8b', 'next_body': '0x6f15b160', 'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|ff7518|push|dword ptr [ebp + 0x18]\n7|8bf1|mov|esi, ecx\n9|ff7514|push|dword ptr [ebp + 0x14]\nc|ff7510|push|dword ptr [ebp + 0x10]\nf|ff750c|push|dword ptr [ebp + 0xc]\n12|ff7508|push|dword ptr [ebp + 8]\n15|e8e6fbffff|call|0x6f15acd0\n1a|c706d038966f|mov|dword ptr [esi], 0x6f9638d0\n20|8d466c|lea|eax, [esi + 0x6c]\n23|c70000000000|mov|dword ptr [eax], 0\n29|c7400400000000|mov|dword ptr [eax + 4], 0\n30|8900|mov|dword ptr [eax], eax\n32|f7d0|not|eax\n34|894670|mov|dword ptr [esi + 0x70], eax\n37|8d4518|lea|eax, [ebp + 0x18]\n3a|6a04|push|4\n3c|50|push|eax\n3d|6a08|push|8\n3f|c7466800000000|mov|dword ptr [esi + 0x68], 0\n46|68ffff0000|push|0xffff\n4b|ff7604|push|dword ptr [esi + 4]\n4e|c7467400000000|mov|dword ptr [esi + 0x74], 0\n55|c7451801000000|mov|dword ptr [ebp + 0x18], 1\n5c|ff154ce9946f|call|dword ptr [0x6f94e94c]\n62|8d4514|lea|eax, [ebp + 0x14]\n65|c7451401000000|mov|dword ptr [ebp + 0x14], 1\n6c|50|push|eax\n6d|687e660480|push|0x8004667e\n72|ff7604|push|dword ptr [esi + 4]\n75|ff1514e9946f|call|dword ptr [0x6f94e914]\n7b|8bc6|mov|eax, esi\n7d|5e|pop|esi\n7e|5d|pop|ebp\n7f|c21400|ret|0x14'}, 'chain_A': [{'start': '0x6f15aba0', 'end': '0x6f15abca', 'size': 42, 'insns_n': 11, 'form': 'ret4_cc', 'sha256': 'c5fd6ac282f299bb8a59f5c481eed1e02c1665a50dcaedf3e7cab587c105872b', 'post_cc_n': 6, 'next_body': '0x6f15abd0', 'next_head8': '558bec8b45088901'}, {'start': '0x6f15abd0', 'end': '0x6f15abfa', 'size': 42, 'insns_n': 11, 'form': 'ret4_cc', 'sha256': 'c5fd6ac282f299bb8a59f5c481eed1e02c1665a50dcaedf3e7cab587c105872b', 'post_cc_n': 6, 'next_body': '0x6f15ac00', 'next_head8': '558bec8b45088901'}, {'start': '0x6f15ac00', 'end': '0x6f15ac2a', 'size': 42, 'insns_n': 11, 'form': 'ret4_cc', 'sha256': '76363286b89389a4008437ac1717b888e1636cdf3a5b20f0cafcbcfab384b380', 'post_cc_n': 6, 'next_body': '0x6f15ac30', 'next_head8': '558bec8b45088901'}, {'start': '0x6f15ac30', 'end': '0x6f15ac3e', 'size': 14, 'insns_n': 7, 'form': 'ret4_cc', 'sha256': '78603997abf26bcb8cb909caff592370a0a6bf6a508556ada8021d4ddd751be1', 'post_cc_n': 2, 'next_body': '0x6f15ac40', 'next_head8': '558bec56ff75148b'}], 'r270_join_pre4_ac40': '0400cccc', 'iat': {'0x6f94e2f0': 'KERNEL32.dll!CreateIoCompletionPort', '0x6f94e280': 'KERNEL32.dll!EnterCriticalSection', '0x6f94e284': 'KERNEL32.dll!LeaveCriticalSection', '0x6f94e944': 'WS2_32.dll!#19', '0x6f94e968': 'WS2_32.dll!#111'}, 'cfg_A': {'seh_push1': {'off': '0x3', 'bytes': '6aff', 'mnem': 'push', 'op': '-1'}, 'seh_push2': {'off': '0x5', 'bytes': '6828a38b6f', 'mnem': 'push', 'op': '0x6f8ba328'}, 'fs_read': {'off': '0xa', 'bytes': '64a100000000', 'mnem': 'mov', 'op': 'eax, dword ptr fs:[0]'}, 'cookie_load': {'off': '0x13', 'bytes': 'a174a7b66f', 'mnem': 'mov', 'op': 'eax, dword ptr [0x6fb6a774]'}, 'cookie_xor': {'off': '0x18', 'bytes': '33c5', 'mnem': 'xor', 'op': 'eax, ebp'}, 'fs_write': {'off': '0x1e', 'bytes': '64a300000000', 'mnem': 'mov', 'op': 'dword ptr fs:[0], eax'}, 'esi': {'off': '0x24', 'bytes': '8bf1', 'mnem': 'mov', 'op': 'esi, ecx'}, 'this_save': {'off': '0x26', 'bytes': '8975f0', 'mnem': 'mov', 'op': 'dword ptr [ebp - 0x10], esi'}, 'init5': {'off': '0x38', 'bytes': 'e8d3050000', 'mnem': 'call', 'op': '0x6f15b0d0'}, 'vt_write': {'off': '0x43', 'bytes': 'c7061839966f', 'mnem': 'mov', 'op': 'dword ptr [esi], 0x6f963918'}, 'size_set': {'off': '0x49', 'bytes': 'c7863006000001000000', 'mnem': 'mov', 'op': 'dword ptr [esi + 0x630], 1'}, 'iat_call': {'off': '0x5d', 'bytes': 'ff15f0e2946f', 'mnem': 'call', 'op': 'dword ptr [0x6f94e2f0]'}, 'branch_jne': {'off': '0x65', 'bytes': '751c', 'mnem': 'jne', 'op': '0x6f15ab43'}, 'fail_call': {'off': '0x6a', 'bytes': 'e871590000', 'mnem': 'call', 'op': '0x6f1604a0'}, 'gate1': {'off': '0x83', 'bytes': '8b4520', 'mnem': 'mov', 'op': 'eax, dword ptr [ebp + 0x20]'}, 'gate2': {'off': '0x8a', 'bytes': '8b4d24', 'mnem': 'mov', 'op': 'ecx, dword ptr [ebp + 0x24]'}, 'gate_je1': {'off': '0x88', 'bytes': '7410', 'mnem': 'je', 'op': '0x6f15ab5a'}, 'gate_je2': {'off': '0x8f', 'bytes': '7409', 'mnem': 'je', 'op': '0x6f15ab5a'}, 'site': {'off': '0x95', 'bytes': 'e8a6ac0000', 'mnem': 'call', 'op': '0x6f165800'}, 'bodycheck': {'off': '0x9c', 'bytes': 'e8df950000', 'mnem': 'call', 'op': '0x6f164140'}, 'body_je': {'off': '0xa3', 'bytes': '7412', 'mnem': 'je', 'op': '0x6f15ab77'}, 'dis1': {'off': '0xab', 'bytes': 'e810770000', 'mnem': 'call', 'op': '0x6f162280'}, 'dis2': {'off': '0xb2', 'bytes': 'e8a9b60000', 'mnem': 'call', 'op': '0x6f166220'}, 'join_call': {'off': '0xb9', 'bytes': 'e8c2540000', 'mnem': 'call', 'op': '0x6f160040'}, 'ret1': {'off': '0x80', 'bytes': 'c22000', 'mnem': 'ret', 'op': '0x20'}, 'ret2': {'off': '0xcf', 'bytes': 'c22000', 'mnem': 'ret', 'op': '0x20'}}, 'cfg_B': {'seh_push1': {'off': '0x3', 'bytes': '6aff', 'mnem': 'push', 'op': '-1'}, 'seh_push2': {'off': '0x5', 'bytes': '6888a38b6f', 'mnem': 'push', 'op': '0x6f8ba388'}, 'esi': {'off': '0x24', 'bytes': '8bf1', 'mnem': 'mov', 'op': 'esi, ecx'}, 'init5': {'off': '0x38', 'bytes': 'e803010000', 'mnem': 'call', 'op': '0x6f15b0d0'}, 'ecx_arg': {'off': '0x3d', 'bytes': '8b4d1c', 'mnem': 'mov', 'op': 'ecx, dword ptr [ebp + 0x1c]'}, 'vt_write': {'off': '0x47', 'bytes': 'c7066039966f', 'mnem': 'mov', 'op': 'dword ptr [esi], 0x6f963960'}, 'gate_je1': {'off': '0x4f', 'bytes': '7410', 'mnem': 'je', 'op': '0x6f15aff1'}, 'gate_je2': {'off': '0x56', 'bytes': '7409', 'mnem': 'je', 'op': '0x6f15aff1'}, 'gate2': {'off': '0x51', 'bytes': '8b4520', 'mnem': 'mov', 'op': 'eax, dword ptr [ebp + 0x20]'}, 'site': {'off': '0x5c', 'bytes': 'e80fa80000', 'mnem': 'call', 'op': '0x6f165800'}, 'bodycheck': {'off': '0x63', 'bytes': 'e848910000', 'mnem': 'call', 'op': '0x6f164140'}, 'push1': {'off': '0x68', 'bytes': '6a01', 'mnem': 'push', 'op': '1'}, 'branch_jne': {'off': '0x6c', 'bytes': '751b', 'mnem': 'jne', 'op': '0x6f15b019'}, 'fail_call': {'off': '0x70', 'bytes': 'e89b540000', 'mnem': 'call', 'op': '0x6f1604a0'}, 'dis1': {'off': '0x8d', 'bytes': 'e85e720000', 'mnem': 'call', 'op': '0x6f162280'}, 'ret1': {'off': '0x86', 'bytes': 'c21c00', 'mnem': 'ret', 'op': '0x1c'}, 'ret2': {'off': '0xa3', 'bytes': 'c21c00', 'mnem': 'ret', 'op': '0x1c'}}, 'cfg_C': {'gate': {'off': '0x28', 'bytes': '83be1806000000', 'mnem': 'cmp', 'op': 'dword ptr [esi + 0x618], 0'}, 'gate_je': {'off': '0x31', 'bytes': '7457', 'mnem': 'je', 'op': '0x6f166c2a'}, 'alloc1_tag': {'off': '0x33', 'bytes': '68dc0a0000', 'mnem': 'push', 'op': '0xadc'}, 'alloc1_file': {'off': '0x38', 'bytes': '68dc36966f', 'mnem': 'push', 'op': '0x6f9636dc'}, 'alloc1_size': {'off': '0x3d', 'bytes': '6850060000', 'mnem': 'push', 'op': '0x650'}, 'alloc1_call': {'off': '0x42', 'bytes': 'e8419afbff', 'mnem': 'call', 'op': '0x6f120628'}, 'alloc2_tag': {'off': '0x8a', 'bytes': '68e60a0000', 'mnem': 'push', 'op': '0xae6'}, 'alloc2_size': {'off': '0x94', 'bytes': '6830060000', 'mnem': 'push', 'op': '0x630'}, 'alloc2_call': {'off': '0x99', 'bytes': 'e8ea99fbff', 'mnem': 'call', 'op': '0x6f120628'}, 'try0': {'off': '0x4d', 'bytes': 'c745fc00000000', 'mnem': 'mov', 'op': 'dword ptr [ebp - 4], 0'}, 'try1': {'off': '0xa4', 'bytes': 'c745fc01000000', 'mnem': 'mov', 'op': 'dword ptr [ebp - 4], 1'}, 'fail_je1': {'off': '0x56', 'bytes': '7471', 'mnem': 'je', 'op': '0x6f166c69'}, 'fail_je2': {'off': '0xad', 'bytes': '741a', 'mnem': 'je', 'op': '0x6f166c69'}, 'ecxn1': {'off': '0x5b', 'bytes': '8bc8', 'mnem': 'mov', 'op': 'ecx, eax'}, 'ecxn2': {'off': '0xb2', 'bytes': '8bc8', 'mnem': 'mov', 'op': 'ecx, eax'}, 'ret1': {'off': '0x87', 'bytes': 'c21800', 'mnem': 'ret', 'op': '0x18'}, 'ret2': {'off': '0xd8', 'bytes': 'c21800', 'mnem': 'ret', 'op': '0x18'}}}


def main():
    A("RENDER-HST2ST-EV R273 probe: two E8-station host settle + candidate boundary correction + dual-station dispatcher container")
    # ---- S1 candidate refutation (R268 band4 heuristic join + true prologue prefix) ----
    for key, cand_pin in (("A", PIN["cand_A"]), ("B", PIN["cand_B"])):
        cand = int(cand_pin["cand"], 16)
        insns, end, form = body_walk(cand)
        check("0x%08x" % end == cand_pin["end"], "cand %s end %s" % (key, cand_pin["end"]))
        check(end - cand == cand_pin["size"], "cand %s size %d" % (key, cand_pin["size"]))
        check(len(insns) == cand_pin["insns_n"], "cand %s insns %d" % (key, cand_pin["insns_n"]))
        check(form == cand_pin["form"], "cand %s form %s" % (key, cand_pin["form"]))
        check(rb(cand, 8).hex() == cand_pin["head8"], "cand %s head8 %s" % (key, cand_pin["head8"]))
        # refutation: no cc wall before candidate; 55 8b ec immediately at cand-3
        check(cc_before(cand) == 0, "cand %s pre-wall cc run 0 (non-boundary marker)" % key)
        check(rb(cand - 1, 1).hex() == cand_pin["pre_byte"], "cand %s pre byte %s" % (key, cand_pin["pre_byte"]))
        check(rb(cand - 3, 3) == b"\x55\x8b\xec" and cand_pin["pro3_before"] == "558bec",
              "cand %s prologue prefix 558bec at cand-3 (boundary = cand-3)" % key)
    # ---- S2/S3 true hosts extent + SEQ + CFG ----
    for key in ("A", "B"):
        p = PIN["host_" + key]
        ts = int(p["start"], 16)
        insns, end, form, ccn, pcn = extent(ts)
        check("0x%08x" % end == p["end"], "host %s end" % key)
        check(end - ts == p["size"], "host %s size %d" % (key, p["size"]))
        check(len(insns) == p["insns_n"], "host %s insns %d" % (key, p["insns_n"]))
        check(form == p["form"], "host %s form %s" % (key, p["form"]))
        check(hashlib.sha256(rb(ts, end - ts)).hexdigest() == p["sha256"], "host %s sha256" % key)
        check(rb(ts, 8).hex() == p["head8"], "host %s head8 %s" % (key, p["head8"]))
        check(ccn == p["pre_cc_n"], "host %s pre-wall cc %d" % (key, ccn))
        check(rb(ts - 1 - ccn - 3, 3).hex() == p["prev_tail3"], "host %s prev tail3 %s" % (key, p["prev_tail3"]))
        check(pcn == p["post_cc_n"], "host %s post cc %d" % (key, pcn))
        check(rb(end + pcn, 8).hex() == p["next_head8"], "host %s next head8" % key)
        check("0x%08x" % (end + pcn) == p["next_body"], "host %s next body" % key)
        live = fmt_seq(insns)
        check(live == p["seq"], "host %s SEQ %d rows exact" % (key, p["insns_n"]))
        smap = seq_map(p["seq"])
        cfg = PIN["cfg_" + key]
        for nm, rr in cfg.items():
            if nm == "site":
                continue
            row = rowat(smap, rr["off"])
            check(row[1] == rr["bytes"] and row[2] == rr["mnem"] and row[3] == rr["op"],
                  "host %s cfg %s @%s" % (key, nm, rr["off"]))
        # site row on instruction boundary
        soff = int(p["site_off"], 16)
        check(soff in set(int(r[0], 16) for r in smap.values()), "host %s site off 0x%x on boundary" % (key, soff))
        srow = rowat(smap, p["site_off"])
        check(srow[1] == p["site_bytes"] and srow[3] == "0x6f165800",
              "host %s site row bytes %s op %s" % (key, p["site_bytes"], srow[3]))
        site = int(p["site"], 16)
        check(site - ts == soff, "host %s site addr offset consistent" % key)
    # host A specific semantic anchors
    smapA = seq_map(PIN["host_A"]["seq"])
    check(rowat(smapA, PIN["cfg_A"]["seh_push1"]["off"])[3] == "-1", "host A seh push -1")
    check(rowat(smapA, PIN["cfg_A"]["seh_push2"]["off"])[3] == "0x6f8ba328", "host A seh handler label")
    check(rowat(smapA, PIN["cfg_A"]["iat_call"]["off"])[1] == "ff15f0e2946f", "host A IAT ff15 [0x6f94e2f0]")
    # host B specific
    smapB = seq_map(PIN["host_B"]["seq"])
    check(rowat(smapB, PIN["cfg_B"]["seh_push2"]["off"])[3] == "0x6f8ba388", "host B seh handler label")
    check(rowat(smapB, PIN["cfg_B"]["vt_write"]["off"])[3].find("0x6f963960") >= 0, "host B vt write")
    # ---- S4 R268 station window join ----
    for key in ("A", "B"):
        p = PIN["host_" + key]
        o = int(p["site"], 16) - tva
        check(TB[o - 12:o].hex() == p["st_before12"], "R268 station %s before12 join" % key)
        check(TB[o + 5:o + 5 + 12].hex() == p["st_after12"], "R268 station %s after12 join" % key)
    # ---- S5 census hosts ----
    for key in ("A", "B"):
        p = PIN["host_" + key]
        ts = int(p["start"], 16)
        e8, e9 = census_e8e9(ts)
        check(["0x%08x" % x for x in e8] == p["census_e8"], "host %s census E8 == %s" % (key, p["census_e8"]))
        check(len(e9) == 0 and len(p["census_e9"]) == 0, "host %s census E9 == 0" % key)
        check(census_dw(ts) == [] and p["census_dw"] == [], "host %s census dw == 0" % key)
    # eh label dw sites == owner push stations
    for key, owner in (("A", int(PIN["host_A"]["start"], 16)),
                       ("B", int(PIN["host_B"]["start"], 16)),
                       ("C", int(PIN["container"]["start"], 16))):
        want = "0x%08x" % (owner + 6)
        got = PIN["eh_" + key]["dw_sites"]
        check(got == [want], "eh label %s dw sites == [%s] (owner push) got %s" % (key, want, got))
    # ---- S6 container extent + SEQ + dual stations ----
    cp = PIN["container"]
    cs = int(cp["start"], 16)
    insns, end, form, ccn, pcn = extent(cs)
    check("0x%08x" % end == cp["end"], "container end")
    check(end - cs == cp["size"], "container size %d" % cp["size"])
    check(len(insns) == cp["insns_n"], "container insns %d" % cp["insns_n"])
    check(form == cp["form"], "container form %s" % cp["form"])
    check(hashlib.sha256(rb(cs, end - cs)).hexdigest() == cp["sha256"], "container sha256")
    check(rb(cs, 8).hex() == cp["head8"], "container head8")
    check(ccn == cp["pre_cc_n"], "container pre-wall cc %d" % ccn)
    check(rb(cs - 1 - ccn - 3, 3).hex() == cp["prev_tail3"], "container prev tail3 %s" % cp["prev_tail3"])
    check(pcn == cp["post_cc_n"], "container post cc %d" % pcn)
    check(rb(end + pcn, 8).hex() == cp["next_head8"] and "0x%08x" % (end + pcn) == cp["next_body"],
          "container next body")
    check(fmt_seq(insns) == cp["seq"], "container SEQ %d rows exact" % cp["insns_n"])
    smapC = seq_map(cp["seq"])
    for nm, rr in PIN["cfg_C"].items():
        row = rowat(smapC, rr["off"])
        check(row[1] == rr["bytes"] and row[2] == rr["mnem"] and row[3] == rr["op"],
              "container cfg %s @%s" % (nm, rr["off"]))
    for nm in ("A", "B"):
        st = PIN["station_" + nm]
        soff = int(st["off"], 16)
        check(soff in set(int(r[0], 16) for r in smapC.values()), "container station %s on boundary" % nm)
        row = rowat(smapC, st["off"])
        check(row[1] == st["row"].split("|")[1] and row[3] == st["row"].split("|")[3],
              "container station %s row" % nm)
        o = int(st["station"], 16) - tva
        check(TB[o - 12:o].hex() == st["before12"], "container station %s before12" % nm)
        check(TB[o + 5:o + 5 + 12].hex() == st["after12"], "container station %s after12" % nm)
    # ---- S7 container census ----
    e8, e9 = census_e8e9(cs)
    check(["0x%08x" % x for x in e8] == cp["census_e8"], "container census E8 == %s" % cp["census_e8"])
    check(len(e9) == 0, "container census E9 == 0")
    check(census_dw(cs) == [], "container census dw == 0")
    # ---- S8 eh stubs ----
    for key in ("A", "B", "C"):
        ep = PIN["eh_" + key]
        dv = int(ep["start"], 16)
        va = dv
        rows = []
        for _ in range(14):
            b = rb(va, 16)
            ins = next(md.disasm(b, va))
            rows.append("%x|%s|%s|%s" % (ins.address - dv, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            if ins.mnemonic in ("jmp", "ret"):
                break
            va += ins.size
        live = NL.join(rows)
        check(live == ep["rows"], "eh stub %s rows exact" % key)
        check(ep["funcinfo_magic"] == 0x19930522 and ep["funcinfo_sec"] == ".rdata",
              "eh stub %s FuncInfo magic 0x19930522 .rdata" % key)
        last = rows[-1].split("|")
        check(last[2] == "jmp" and last[3] == "0x6f771234", "eh stub %s tail jmp __CxxFrameHandler3 thunk" % key)
        ck = [r for r in rows if "call|0x6f771125" in r]
        check(len(ck) == 1, "eh stub %s __security_check_cookie call site" % key)
    # ---- S9 vt slot reads ----
    for nm in ("A", "B"):
        vt_va = 0x6F963918 if nm == "A" else 0x6F963960
        slots = ["%08x" % struct.unpack_from("<I", rb(vt_va + i * 4, 4))[0] for i in range(8)]
        check(slots == PIN["vt_" + nm], "vt %s 8 slots" % nm)
    check(PIN["vt_A"][1] == PIN["vt_B"][1] and PIN["vt_A"][3] == PIN["vt_B"][3]
          and PIN["vt_A"][7] == PIN["vt_B"][7], "vt A/B shared slots idx1/3/7 equal")
    check(PIN["vt_A"][0] != PIN["vt_B"][0], "vt A/B slot0 differ (two concrete classes)")
    # ---- S10 IAT names ----
    for slot, want in PIN["iat"].items():
        live = resolve_iat(int(slot, 16))
        check(live == want, "IAT %s == %s" % (slot, want))
    # ---- S11 boundary chain A + R270 join ----
    for i, b in enumerate(PIN["chain_A"]):
        st = int(b["start"], 16)
        ins2, e2, f2 = body_walk(st)
        check("0x%08x" % e2 == b["end"], "chain A[%d] end" % i)
        check(e2 - st == b["size"], "chain A[%d] size %d" % (i, b["size"]))
        check(len(ins2) == b["insns_n"], "chain A[%d] insns %d" % (i, b["insns_n"]))
        check(f2 == b["form"], "chain A[%d] form %s" % (i, b["form"]))
        check(hashlib.sha256(rb(st, e2 - st)).hexdigest() == b["sha256"], "chain A[%d] sha" % i)
        p2 = cc_after(e2)
        check(p2 == b["post_cc_n"], "chain A[%d] post cc %d" % (i, p2))
    ca = PIN["chain_A"]
    check(ca[0]["sha256"] == ca[1]["sha256"], "chain A twin pair 0x6f15aba0/0x6f15abd0 same sha")
    last = ca[-1]
    check(rb(int(last["next_body"], 16) - 4, 4).hex() == PIN["r270_join_pre4_ac40"],
          "R270 join: pre4 of 0x6f15ac40 == %s" % PIN["r270_join_pre4_ac40"])
    check(ca[-1]["next_body"] == "0x6f15ac40", "chain A last next body == R270 0x6f15ac40")
    check("0x%08x" % (int(last["end"], 16) + last["post_cc_n"]) == last["next_body"],
          "chain A last cc wall ends at next body")
    # ---- S12 callee init5 ----
    ip = PIN["init5"]
    st5 = int(ip["start"], 16)
    ins5, e5, f5, _, _ = extent(st5)
    check("0x%08x" % e5 == ip["end"] and e5 - st5 == ip["size"], "init5 extent")
    check(len(ins5) == ip["insns_n"] and f5 == ip["form"], "init5 insns/form")
    check(hashlib.sha256(rb(st5, e5 - st5)).hexdigest() == ip["sha256"], "init5 sha")
    check(fmt_seq(ins5) == ip["seq"], "init5 SEQ exact")

    A("")
    A("**主面①＝宿主 A 真边界 0x6f15aac0 own-body 全 SEQ（[0x6f15aac0,0x6f15ab92) 210B/72 条 ret0x20_cc sha "
      "%s…·pre 墙 cc0＝prev tail3 c21800（前体 ret 0x18 无缝零垫·R271 同谱）／post cc14→次体 0x6f15aba0）"
      % PIN["host_A"]["sha256"][:8])
    A("**主面②＝宿主 B 真边界 0x6f15af90 own-body 全 SEQ（[0x6f15af90,0x6f15b036) 166B/59 条 ret0x1c_cc sha "
      "%s…·pre 墙 cc2＝prev tail3 c21400／post cc10→次体 0x6f15b040）"
      % PIN["host_B"]["sha256"][:8])
    A("**候选勘正＝0x6f15aac3/0x6f15af93 非函数边界证伪＝R268 启发式候选即 SEH 帧起点（push -1 6aff 形态学近似·"
      "V717 勘正同谱）＝真界各前 3B（0x6f15aac0/0x6f15af90＝55 8b ec 序言·候选前零 cc 墙）；候选 extent walk 尾"
      "（0x6f15ab92/0x6f15b036·ret0x20_cc/ret0x1c_cc·207B/70·163B/57）与 R268 PIN 逐位 join＝启发式体尾读法有效·"
      "仅起点读法差三字节")
    A("**站内偏移归容＝host_of 双通道＝站 0x6f15ab55∈宿主 A 站内偏 0x95（e8a6ac0000 call 0x6f165800·指令边界机读"
      "证）／站 0x6f15afec∈宿主 B 站内偏 0x5c（e80fa80000 call 0x6f165800）＝R268 站窗 before/after 逐位 join；"
      "host_contain＝两站宿主唯一静态 caller 站 0x6f166c13/0x6f166c64 同容器 0x6f166ba0（站内偏 0x73/0xc4·指令边界"
      "机读证）＝双站同容器")
    A("**宿主 A 机械形＝thiscall 8 栈参（ret 0x20）SEH+GS 帧（push -1/push 0x6f8ba328/fs:[0] 装链/cookie "
      "0x6fb6a774^ebp·既档 join）＝esi=ecx（this）→push 5 参 call 0x6f15b0d0（init5·130B/37 ret0x14_cc extent 本窗"
      "新钉）→vt 写 [esi]=0x6f963918＋[esi+0x630]=1→push {0,esi,[ebp+0xc],[esi+4]} call [0x6f94e2f0]＝"
      "KERNEL32!CreateIoCompletionPort（IAT 机读解名·sock [esi+4] 关联完成端口 [ebp+0xc]·key=this·flags=0 机械形）"
      "→eax==0 败臂 call 0x6f1604a0（e0341 断开辅助既档·push eax+ecx=esi）返 this／eax!=0→门 [ebp+0x20]/[ebp+0x24] "
      "test/je→push ecx/push eax→**站 0x6f15ab55 call 0x6f165800（R268 send 面·R268 既档 own-body join）**→查体 "
      "call 0x6f164140（R270 既档 join）→eax!=0 断开臂 call 0x6f162280（R270 形）＋call 0x6f166220→汇合 call "
      "0x6f160040→返 this ret 0x20（双出口对称）")
    A("**宿主 B 机械形＝thiscall 7 栈参（ret 0x1c）同 SEH+GS 帧（handler 0x6f8ba388）＝esi=ecx→push 5 参 call "
      "0x6f15b0d0（同 init5）→ecx=[ebp+0x1c]→vt 写 [esi]=0x6f963960→门 [ebp+0x1c]/[ebp+0x20] test/je 直跳 "
      "0x6f15aff1（跳过 send）→**站 0x6f15afec call 0x6f165800**→查体 0x6f164140→eax==0 call 0x6f1604a0（ecx=esi "
      "单参形·与 A push eax 形机械差如实）／eax!=0 jne 0x6f15b019→call 0x6f162280（mov ecx,[esi+0x60]+push esi 形）"
      "→返 this ret 0x1c（双出口对称）＝B 无 IOCP 通道（零 IAT 调）")
    A("**容器 0x6f166ba0 own-body 全 SEQ（[0x6f166ba0,0x6f166c7b) 219B/68 条 ret0x18_cc sha %s…·pre 墙 cc2＝"
      "prev tail3 c20800／post cc5→次体 0x6f166c80）＝OsTcp 连接对象构造分派双臂体＝esi=ecx（this）→门 cmp "
      "[esi+0x618],0→**臂1（非零）**：alloc 0x650（push 0xadc/push 0x6f9636dc「W32\\OsTcp.cpp」标签既档 join/"
      "push 0x650→call 0x6f120628＝Storm!#401 既档 join）→ecx=eax（新块）→push 8 参 {esi·[esi+0x618]·arg1..6}→"
      "**站 0x6f166c13 call 0x6f15aac0（宿主 A·站内偏 0x73）**／**臂2（零）**：alloc 0x630（tag 0xae6）→ecx=eax→"
      "push 7 参 {esi·arg1..6}→**站 0x6f166c64 call 0x6f15af90（宿主 B·站内偏 0xc4）**＝门选臂定谳＝[esi+0x618] "
      "旗选 IOCP/非 IOCP 双构造臂（域词不猜·机械形）＝两臂 alloc 败臂 je 0x6f166c69 共享退口 ret 0x18"
      % PIN["container"]["sha256"][:8])
    A("**caller 谱＝宿主 A/B E8 各恰 1 站 {0x6f166c13/0x6f166c64}·E9 0·dw 0（数据通道全零）＝两站宿主唯一静态入口"
      "即容器；容器 census E8 恰 3 站 {0x6f15f3f6/0x6f15f434/0x6f1664bb}·E9 0·dw 0（e0341 FUN_6f15f400 IOCP 分派"
      "域邻接·站容器归容沿留）＝eh 标签 dw 各恰 1 站＝属主 push 站（0x6f15aac6/0x6f15af96/0x6f166ba6·q2teardown 同"
      "谱）")
    A("**SEH 域＝三 eh handler 桩 0x6f8ba328/0x6f8ba388/0x6f8ba9f2 同构 7 条（mov edx,[esp+8]→lea eax,[edx+0xc]"
      "→mov ecx,[edx-0xc]/[edx-0x10]（C 桩 -0x10 异）→xor→call 0x6f771125 __security_check_cookie 既档 join→mov "
      "eax FuncInfo {0x6fada974/0x6fada9a0/0x6fadabd0}（magic 0x19930522 .rdata 机读×3）→jmp 0x6f771234 "
      "__CxxFrameHandler3 IAT thunk 既档 join〔e0278〕）＝宿主/容器全 /GS+SEH 帧（MSVC x86 __ehhandler 形）")
    A("**vt 域＝[esi] 双表 0x6f963918（A）/0x6f963960（B）各 8 槽机读＝共享槽 {2=0x6f161dd0·4=0x6f15ef50·"
      "8=0x6f15f860}＋异槽 A {1=0x6f1655d0·3=0x6f15db40·5=0x6f15d510·6=0x6f1611d0·7=0x6f160040}／B {1=0x6f165600·"
      "3=0x6f15db70·5=0x6f15d890·6=0x6f1611e0·7=0x6f160080}（B 槽 6/7＝R266 槽窗既钉 0x6f1611e0/0x6f160080 join；"
      "A 槽 7 0x6f160040＝宿主 A 汇合 call 靶机读同址 join）＝双具体类 vt 对（类归属语义不猜·表形域窗沿留）"
      "＋边界链 A→0x6f15ac40＝0x6f15aba0/0x6f15abd0 双胞胎同 sha c5fd6ac2…＋0x6f15ac00＋0x6f15ac30..3e（ret4）"
      "＋cc2→0x6f15ac40（pre4 0400cccc＝R270 既档 join 逐位）")
    A("")
    n_pass = sum(CHECKS)
    print("SELF-CHECK: %d/%d PASS" % (n_pass, len(CHECKS)))
    if FAILS:
        for f in FAILS:
            print("FAIL: " + f)
        sys.exit(1)
    print("SELF-CHECK ALL PASS")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    if not (args.write or args.check):
        ap.error("need --write or --check")
    main()
    text = NL.join(OUT) + NL
    if args.write:
        io.open(SUMMARY, "w", encoding="utf-8", newline="").write(text)
        h = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("wrote summary sha256 %s (%d B)" % (h, len(text.encode("utf-8"))))
    else:
        h1 = hashlib.sha256(text.encode("utf-8")).hexdigest()
        h2 = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("summary sha %s vs file %s" % (h1, h2))
        assert h1 == h2, "summary hash mismatch"
        print("summary hash MATCH")
