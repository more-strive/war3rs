# -*- coding: utf-8 -*-
# R287 探针（RENDER-CLONEFAM-EV·probe_render_clonefam_ev.py）：R285 节沿留移交③兑现＋余力②兑现
# ＝主面＝克隆家族扩员面新三件 own-body 逐句 {0x6f167870/0x6f167ac0/0x6f167990}＝67870/67ac0
#   克隆对 SEQ 逐行三字段恒等＋sha 四向家族恒等（R280 1678c0 PIN join ast 提取＝逐句承 R280
#   既档零重证·0x6f167a20 逐句承 UNREG5 R284 既档零重证）＋990 独立体 63B/27 逐句＝余力②＝
#   R285 census 未知宿主站 43 个宿主候选归容定谳（通道 A 41 站＋通道 B 2 站·零未决·29 唯一
#   宿主＝24 件 extent 首钉＋R283 四件既钉 join＋e0341 FUN_6f163420 引用级 join）
#   （取证窗续棒·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/fixhead-ev-r282/
#   recon6.py→facts3.json→dump_hosts.py→gen_probe2·join 常量自 probe_render_fixhead_ev.py/
#   probe_render_band7c_ev.py ast 提取），零手抄；--write 双跑＋复跑同哈希。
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-clonefam-ev.txt")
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
    """在档 canonical 规则（R281–R285 同谱）：头撞 cc＝cc_wall 停；ret 且尾随 cc＝retN_cc
    闭合停；ret 无 cc 尾＝紧邻续走（记录子界）。"""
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


def cand_va(off):
    for name, sva, vsize, raw, rsize in secs:
        if raw <= off < raw + rsize:
            return sva + (off - raw)
    return None


def host_channel_a(site, cap_back=0x8000):
    o = va2off(secs, site)
    run = back = wall = 0
    cand = None
    while back < cap_back:
        if o - 1 - back < 0:
            break
        if data[o - 1 - back] == 0xCC:
            run += 1
        else:
            if run >= 2:
                cand = o - back
                wall = run
                break
            run = 0
        back += 1
    if cand is None:
        return None
    return {"cand_start": cand_va(cand), "wall": wall, "head": cand_va(cand) + wall}


def host_channel_b(site, cap_back=0x8000):
    o = va2off(secs, site)
    back = 0
    while back < cap_back:
        if o - 1 - back < 0:
            return None
        if data[o - 1 - back] == 0xCC:
            j = back
            while data[o - 1 - j] == 0xCC:
                j += 1
            return {"head": cand_va(o - j + 1), "sep_cc": j - back}
        back += 1
    return None


def on_stream(head, site):
    return any(ins.address == site for ins in md.disasm(rb(head, site - head + 16), head))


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
        sva = None
        for name, s, vsz, raw, rsz in secs:
            if raw <= j < raw + rsz:
                sva = s
        dw.append(("0x%08x" % (sva + (j - raw))) if sva is not None else None)
        j = data.find(pat, j + 1)
    return e8, e9, [x for x in dw if x]


PIN = {"BASE": {"sha256": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"}, "BODIES3": {"0x6f167870": {"pin": {"end": "0x6f1678b3", "form": "ret_cc", "head16": "56578bf98b570885d27e358b0703c28b", "head8": "56578bf98b570885", "insns_n": 29, "next_head8": "56578bf98b570885", "post_cc": 13, "pre_cc": 1, "prev_tail3": "5ec3cc", "sha256": "e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa", "size": 67, "start": "0x6f167870", "subs": []}, "seq": [[0, "56", "push", "esi"], [1, "57", "push", "edi"], [2, "8bf9", "mov", "edi, ecx"], [4, "8b5708", "mov", "edx, dword ptr [edi + 8]"], [7, "85d2", "test", "edx, edx"], [9, "7e35", "jle", "0x6f1678b0"], [11, "8b07", "mov", "eax, dword ptr [edi]"], [13, "03c2", "add", "eax, edx"], [15, "8b30", "mov", "esi, dword ptr [eax]"], [17, "85f6", "test", "esi, esi"], [19, "74ef", "je", "0x6f167874"], [21, "8b5004", "mov", "edx, dword ptr [eax + 4]"], [24, "85d2", "test", "edx, edx"], [26, "7f04", "jg", "0x6f167890"], [28, "f7d2", "not", "edx"], [30, "eb07", "jmp", "0x6f167897"], [32, "8bc8", "mov", "ecx, eax"], [34, "2b4e04", "sub", "ecx, dword ptr [esi + 4]"], [37, "03d1", "add", "edx, ecx"], [39, "8932", "mov", "dword ptr [edx], esi"], [41, "8b10", "mov", "edx, dword ptr [eax]"], [43, "8b4804", "mov", "ecx, dword ptr [eax + 4]"], [46, "894a04", "mov", "dword ptr [edx + 4], ecx"], [49, "c70000000000", "mov", "dword ptr [eax], 0"], [55, "c7400400000000", "mov", "dword ptr [eax + 4], 0"], [62, "ebc4", "jmp", "0x6f167874"], [64, "5f", "pop", "edi"], [65, "5e", "pop", "esi"], [66, "c3", "ret", ""]]}, "0x6f167990": {"pin": {"end": "0x6f1679cf", "form": "ret_cc", "head16": "56578bf98b470885c07e318b3085f674", "head8": "56578bf98b470885", "insns_n": 27, "next_head8": "56578bf98b570885", "post_cc": 1, "pre_cc": 1, "prev_tail3": "5ec3cc", "sha256": "d4f27db7afd8151fec24d6def8a1194311142ec908e30a1af65e9d3b9fa22861", "size": 63, "start": "0x6f167990", "subs": []}, "seq": [[0, "56", "push", "esi"], [1, "57", "push", "edi"], [2, "8bf9", "mov", "edi, ecx"], [4, "8b4708", "mov", "eax, dword ptr [edi + 8]"], [7, "85c0", "test", "eax, eax"], [9, "7e31", "jle", "0x6f1679cc"], [11, "8b30", "mov", "esi, dword ptr [eax]"], [13, "85f6", "test", "esi, esi"], [15, "74f3", "je", "0x6f167994"], [17, "8b5004", "mov", "edx, dword ptr [eax + 4]"], [20, "85d2", "test", "edx, edx"], [22, "7f04", "jg", "0x6f1679ac"], [24, "f7d2", "not", "edx"], [26, "eb07", "jmp", "0x6f1679b3"], [28, "8bc8", "mov", "ecx, eax"], [30, "2b4e04", "sub", "ecx, dword ptr [esi + 4]"], [33, "03d1", "add", "edx, ecx"], [35, "8932", "mov", "dword ptr [edx], esi"], [37, "8b10", "mov", "edx, dword ptr [eax]"], [39, "8b4804", "mov", "ecx, dword ptr [eax + 4]"], [42, "894a04", "mov", "dword ptr [edx + 4], ecx"], [45, "c70000000000", "mov", "dword ptr [eax], 0"], [51, "c7400400000000", "mov", "dword ptr [eax + 4], 0"], [58, "ebc8", "jmp", "0x6f167994"], [60, "5f", "pop", "edi"], [61, "5e", "pop", "esi"], [62, "c3", "ret", ""]]}, "0x6f167ac0": {"pin": {"end": "0x6f167b03", "form": "ret_cc", "head16": "56578bf98b570885d27e358b0703c28b", "head8": "56578bf98b570885", "insns_n": 29, "next_head8": "558bec83ec085356", "post_cc": 13, "pre_cc": 13, "prev_tail3": "cccccc", "sha256": "e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa", "size": 67, "start": "0x6f167ac0", "subs": []}, "seq": [[0, "56", "push", "esi"], [1, "57", "push", "edi"], [2, "8bf9", "mov", "edi, ecx"], [4, "8b5708", "mov", "edx, dword ptr [edi + 8]"], [7, "85d2", "test", "edx, edx"], [9, "7e35", "jle", "0x6f167b00"], [11, "8b07", "mov", "eax, dword ptr [edi]"], [13, "03c2", "add", "eax, edx"], [15, "8b30", "mov", "esi, dword ptr [eax]"], [17, "85f6", "test", "esi, esi"], [19, "74ef", "je", "0x6f167ac4"], [21, "8b5004", "mov", "edx, dword ptr [eax + 4]"], [24, "85d2", "test", "edx, edx"], [26, "7f04", "jg", "0x6f167ae0"], [28, "f7d2", "not", "edx"], [30, "eb07", "jmp", "0x6f167ae7"], [32, "8bc8", "mov", "ecx, eax"], [34, "2b4e04", "sub", "ecx, dword ptr [esi + 4]"], [37, "03d1", "add", "edx, ecx"], [39, "8932", "mov", "dword ptr [edx], esi"], [41, "8b10", "mov", "edx, dword ptr [eax]"], [43, "8b4804", "mov", "ecx, dword ptr [eax + 4]"], [46, "894a04", "mov", "dword ptr [edx + 4], ecx"], [49, "c70000000000", "mov", "dword ptr [eax], 0"], [55, "c7400400000000", "mov", "dword ptr [eax + 4], 0"], [62, "ebc4", "jmp", "0x6f167ac4"], [64, "5f", "pop", "edi"], [65, "5e", "pop", "esi"], [66, "c3", "ret", ""]]}}, "CEN43": [{"form": "ret4_cc", "head": "0x6f15d9a0", "insns": 18, "off": 6, "sha": "5d68b623cde9c2619d668b5fd1dc3d1f6aa8ffe8f1089e6da932ad2432df176d", "site": "0x6f15d9a6", "size": 43, "verdict": "A"}, {"form": "ret4_cc", "head": "0x6f15d9d0", "insns": 18, "off": 6, "sha": "3b0375fe181dc725c0c0da8e6efaf33c43f289e6ea788f4d32a7be6ba1a67609", "site": "0x6f15d9d6", "size": 43, "verdict": "A"}, {"form": "ret4_cc", "head": "0x6f15daf0", "insns": 17, "off": 22, "sha": "89b87763369b4541d826b490e588feb6d976374d4849849164c2adefec9bea6c", "site": "0x6f15db06", "size": 38, "verdict": "A"}, {"form": "ret_cc", "head": "0x6f15ec80", "insns": 35, "off": 41, "sha": "df2bacbe9c84c6064f6a59bff68d9cc8e1f758ed67bea2a9bc7f8f2c42fd0d8f", "site": "0x6f15eca9", "size": 85, "verdict": "A"}, {"form": "ret_cc", "head": "0x6f15ff00", "insns": 17, "off": 32, "sha": "cb999c72a8fbb801f02b0d73d40d4347e45b2bb944220db56ef24178a3727876", "site": "0x6f15ff20", "size": 45, "verdict": "A"}, {"form": "ret_cc", "head": "0x6f15ff30", "insns": 17, "off": 32, "sha": "e7b656bc8b94f299e3784893ceb12029a52a34a0cfca10669c7adfc8a665c42a", "site": "0x6f15ff50", "size": 45, "verdict": "A"}, {"form": "ret_cc", "head": "0x6f15ff60", "insns": 17, "off": 32, "sha": "94774d4972a5b4f8200067e396be01acdac4f3cfcd360fb5dd745fc4372989ed", "site": "0x6f15ff80", "size": 45, "verdict": "A"}, {"form": "ret_cc", "head": "0x6f15ff90", "insns": 9, "off": 3, "sha": "8ed59b384063c2f3d60d3da241086f4841736b8a093706ae1f5d2e1dd06c5b05", "site": "0x6f15ff93", "size": 21, "verdict": "A"}, {"form": "ret_cc", "head": "0x6f15ffb0", "insns": 9, "off": 3, "sha": "074b6a2bb28f5b40489224a12a96e589f433de10b6f30b9194b72b383bfc5b45", "site": "0x6f15ffb3", "size": 21, "verdict": "A"}, {"form": "ret_cc", "head": "0x6f15ffd0", "insns": 9, "off": 3, "sha": "0c3914085b3649c8397f7702c3c3f5f8a33721f2a3961c24e89db208285ad462", "site": "0x6f15ffd3", "size": 21, "verdict": "A"}, {"form": "ret4_cc", "head": "0x6f160260", "insns": 25, "off": 29, "sha": "57b61b6720229b8c4cfd0473df09ad587c45e7a609c22f817edc34d7ede4977a", "site": "0x6f16027d", "size": 57, "verdict": "A"}, {"form": "ret4_cc", "head": "0x6f1602a0", "insns": 27, "off": 33, "sha": "656119a607f52b709d69421cf1c89f639ebe9652a513b0d9586387272ea0a927", "site": "0x6f1602c1", "size": 61, "verdict": "A"}, {"form": "ret0x10_cc", "head": "0x6f1609c0", "insns": 186, "off": 343, "sep_cc": 1, "sha": "9b818d8d6d26032a35a04a996ae895abdbaaf505d3afb9dad1a3a29cf45b7b2d", "site": "0x6f160b17", "size": 558, "verdict": "B"}, {"form": "ret4_cc", "head": "0x6f163420", "insns": 465, "off": 868, "sha": "5112c62c367882d746730f9bece6ae62f9ceaa4dbbb26d6dcaaedb947eb3ad1d", "site": "0x6f163784", "size": 1305, "verdict": "A"}, {"form": "ret4_cc", "head": "0x6f163420", "insns": 465, "off": 1110, "sha": "5112c62c367882d746730f9bece6ae62f9ceaa4dbbb26d6dcaaedb947eb3ad1d", "site": "0x6f163876", "size": 1305, "verdict": "A"}, {"form": "ret_cc", "head": "0x6f165cb0", "insns": 13, "off": 18, "sha": "e3754a8343a52e85697a9343f11dbcc23ec8bb17f9eb47620ab498f2dc51ce4a", "site": "0x6f165cc2", "size": 37, "verdict": "A"}, {"form": "ret_cc", "head": "0x6f165ce0", "insns": 13, "off": 18, "sha": "9fb05a7d28a5c0a617548db6bef27eb97cab07fea6543997f16f69bf756e9eeb", "site": "0x6f165cf2", "size": 37, "verdict": "A"}, {"form": "ret_cc", "head": "0x6f165d10", "insns": 13, "off": 18, "sha": "f333a3bec9f9108ab5c830f3bb2e006bacf2d6fb3f09274f4ffee07e4ca84462", "site": "0x6f165d22", "size": 37, "verdict": "A"}, {"form": "ret0x18_cc", "head": "0x6f1664e0", "insns": 118, "off": 58, "sha": "a72264d33d48d71dee08ea805eecdb6bbee299b441c78b47e138028a81515ad6", "site": "0x6f16651a", "size": 350, "verdict": "A"}, {"form": "ret0x18_cc", "head": "0x6f1664e0", "insns": 118, "off": 102, "sha": "a72264d33d48d71dee08ea805eecdb6bbee299b441c78b47e138028a81515ad6", "site": "0x6f166546", "size": 350, "verdict": "A"}, {"form": "ret4_cc", "head": "0x6f166640", "insns": 125, "off": 64, "sha": "278530cbe9476669c305a3b8891ddf42e7151d11117d58df3bd1ac08caede25b", "site": "0x6f166680", "size": 379, "verdict": "A"}, {"form": "ret4_cc", "head": "0x6f166640", "insns": 125, "off": 102, "sha": "278530cbe9476669c305a3b8891ddf42e7151d11117d58df3bd1ac08caede25b", "site": "0x6f1666a6", "size": 379, "verdict": "A"}, {"form": "ret_cc", "head": "0x6f1667c0", "insns": 76, "off": 187, "sha": "6dafb5b122a25ff9b0ff72e93f11b522708747849cfb503474bca836ea57d3f1", "site": "0x6f16687b", "size": 271, "verdict": "A"}, {"form": "ret_cc", "head": "0x6f1667c0", "insns": 76, "off": 218, "sha": "6dafb5b122a25ff9b0ff72e93f11b522708747849cfb503474bca836ea57d3f1", "site": "0x6f16689a", "size": 271, "verdict": "A"}, {"form": "ret0xc_cc", "head": "0x6f166980", "insns": 133, "off": 88, "sha": "582749594b69116f2f7395b38f851a05e8f29aa4cbf19fa01ce1de72c72c774b", "site": "0x6f1669d8", "size": 385, "verdict": "A"}, {"form": "ret0xc_cc", "head": "0x6f166980", "insns": 133, "off": 122, "sha": "582749594b69116f2f7395b38f851a05e8f29aa4cbf19fa01ce1de72c72c774b", "site": "0x6f1669fa", "size": 385, "verdict": "A"}, {"form": "ret8_cc", "head": "0x6f166b10", "insns": 52, "off": 44, "sha": "eab482fe48861fe2b3ddb2d1beefa2da255a1e8831fbe496fcf7cd4d360345ac", "site": "0x6f166b3c", "size": 142, "verdict": "A"}, {"form": "ret8_cc", "head": "0x6f166b10", "insns": 52, "off": 83, "sha": "eab482fe48861fe2b3ddb2d1beefa2da255a1e8831fbe496fcf7cd4d360345ac", "site": "0x6f166b63", "size": 142, "verdict": "A"}, {"form": "ret_cc", "head": "0x6f167ff0", "insns": 53, "off": 168, "sha": "def5e4dd7b5712a8e724082572dd4e3ab97a6155f34370fe129d88798ffd9813", "site": "0x6f168098", "size": 221, "verdict": "A"}, {"form": "cc_wall", "head": "0x6f8ba620", "insns": 57, "off": 141, "sha": "f2faa4656055a7da49286bbfc876f444c3806350cff58998b004b110f7e0b77b", "site": "0x6f8ba6ad", "size": 203, "verdict": "A"}, {"form": "cc_wall", "head": "0x6f8ba620", "insns": 57, "off": 149, "sha": "f2faa4656055a7da49286bbfc876f444c3806350cff58998b004b110f7e0b77b", "site": "0x6f8ba6b5", "size": 203, "verdict": "A"}, {"form": "cc_wall", "head": "0x6f8ba7b0", "insns": 22, "off": 6, "sha": "1e4b483a48ec558ae899a1d09852fc64696b7d64f889c94e725e370ce8535283", "site": "0x6f8ba7b6", "size": 103, "verdict": "A"}, {"form": "cc_wall", "head": "0x6f8ba7b0", "insns": 22, "off": 17, "sha": "1e4b483a48ec558ae899a1d09852fc64696b7d64f889c94e725e370ce8535283", "site": "0x6f8ba7c1", "size": 103, "verdict": "A"}, {"form": "cc_wall", "head": "0x6f8ba7b0", "insns": 22, "off": 28, "sha": "1e4b483a48ec558ae899a1d09852fc64696b7d64f889c94e725e370ce8535283", "site": "0x6f8ba7cc", "size": 103, "verdict": "A"}, {"form": "cc_wall", "head": "0x6f8ba7b0", "insns": 22, "off": 39, "sha": "1e4b483a48ec558ae899a1d09852fc64696b7d64f889c94e725e370ce8535283", "site": "0x6f8ba7d7", "size": 103, "verdict": "A"}, {"form": "cc_wall", "head": "0x6f8ba7b0", "insns": 22, "off": 50, "sha": "1e4b483a48ec558ae899a1d09852fc64696b7d64f889c94e725e370ce8535283", "site": "0x6f8ba7e2", "size": 103, "verdict": "A"}, {"form": "cc_wall", "head": "0x6f8ba8d0", "insns": 14, "off": 6, "sep_cc": 1, "sha": "67fbb5dfaa743e0168824ca2cc1722beb904f5f78cb8e72c8e7bef99bcc5d249", "site": "0x6f8ba8d6", "size": 59, "verdict": "B"}, {"form": "cc_wall", "head": "0x6f8ba910", "insns": 15, "off": 19, "sha": "189359dc35ea7412b3ec08bbc71943dd4de32803e176b6d965b392af5dac4462", "site": "0x6f8ba923", "size": 59, "verdict": "A"}, {"form": "cc_wall", "head": "0x6f8ba910", "insns": 15, "off": 27, "sha": "189359dc35ea7412b3ec08bbc71943dd4de32803e176b6d965b392af5dac4462", "site": "0x6f8ba92b", "size": 59, "verdict": "A"}, {"form": "cc_wall", "head": "0x6f8ba950", "insns": 16, "off": 6, "sha": "e800ebbe151d1d172b898835be9ca158858bff16a9802f24b1c4b5d67ae750cf", "site": "0x6f8ba956", "size": 70, "verdict": "A"}, {"form": "cc_wall", "head": "0x6f8ba950", "insns": 16, "off": 17, "sha": "e800ebbe151d1d172b898835be9ca158858bff16a9802f24b1c4b5d67ae750cf", "site": "0x6f8ba961", "size": 70, "verdict": "A"}, {"form": "cc_wall", "head": "0x6f8baa40", "insns": 16, "off": 6, "sha": "3aec0672cc8f2215aa7e577626440f529d5ea20e7b4fca68ba6654c7ec0e694c", "site": "0x6f8baa46", "size": 70, "verdict": "A"}, {"form": "cc_wall", "head": "0x6f8baa40", "insns": 16, "off": 17, "sha": "3aec0672cc8f2215aa7e577626440f529d5ea20e7b4fca68ba6654c7ec0e694c", "site": "0x6f8baa51", "size": 70, "verdict": "A"}], "FAMILY_SHA": "e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa", "HOSTS_CEN": {"0x6f15d9a0": {"end": "0x6f15d9cb", "form": "ret4_cc", "head16": "558bec568bf1e835f1fffff645080174", "head8": "558bec568bf1e835", "insns_n": 18, "next_head8": "558bec568bf1e8b5", "post_cc": 5, "pre_cc": 10, "prev_tail3": "cccccc", "sha256": "5d68b623cde9c2619d668b5fd1dc3d1f6aa8ffe8f1089e6da932ad2432df176d", "size": 43, "start": "0x6f15d9a0", "subs": []}, "0x6f15d9d0": {"end": "0x6f15d9fb", "form": "ret4_cc", "head16": "558bec568bf1e8b5f1fffff645080174", "head8": "558bec568bf1e8b5", "insns_n": 18, "next_head8": "558bec568bf1e835", "post_cc": 5, "pre_cc": 5, "prev_tail3": "cccccc", "sha256": "3b0375fe181dc725c0c0da8e6efaf33c43f289e6ea788f4d32a7be6ba1a67609", "size": 43, "start": "0x6f15d9d0", "subs": []}, "0x6f15daf0": {"end": "0x6f15db16", "form": "ret4_cc", "head16": "558bec56578b7d0881c1100300006a00", "head8": "558bec56578b7d08", "insns_n": 17, "next_head8": "c20400cccccccccc", "post_cc": 10, "pre_cc": 11, "prev_tail3": "cccccc", "sha256": "89b87763369b4541d826b490e588feb6d976374d4849849164c2adefec9bea6c", "size": 38, "start": "0x6f15daf0", "subs": []}, "0x6f15ec80": {"end": "0x6f15ecd5", "form": "ret_cc", "head16": "558bec515356578bf98d4710508945fc", "head8": "558bec515356578b", "insns_n": 35, "next_head8": "558bec83ec0c8bc1", "post_cc": 11, "pre_cc": 9, "prev_tail3": "cccccc", "sha256": "df2bacbe9c84c6064f6a59bff68d9cc8e1f758ed67bea2a9bc7f8f2c42fd0d8f", "size": 85, "start": "0x6f15ec80", "subs": []}, "0x6f15ff00": {"end": "0x6f15ff2d", "form": "ret_cc", "head16": "568bf18b46108d14408b068d04d083c0", "head8": "568bf18b46108d14", "insns_n": 17, "next_head8": "568bf18b46108d14", "post_cc": 3, "pre_cc": 10, "prev_tail3": "cccccc", "sha256": "cb999c72a8fbb801f02b0d73d40d4347e45b2bb944220db56ef24178a3727876", "size": 45, "start": "0x6f15ff00", "subs": []}, "0x6f15ff30": {"end": "0x6f15ff5d", "form": "ret_cc", "head16": "568bf18b46108d14408b068d04d083c0", "head8": "568bf18b46108d14", "insns_n": 17, "next_head8": "568bf18b46108d14", "post_cc": 3, "pre_cc": 3, "prev_tail3": "cccccc", "sha256": "e7b656bc8b94f299e3784893ceb12029a52a34a0cfca10669c7adfc8a665c42a", "size": 45, "start": "0x6f15ff30", "subs": []}, "0x6f15ff60": {"end": "0x6f15ff8d", "form": "ret_cc", "head16": "568bf18b46108d14408b068d04d083c0", "head8": "568bf18b46108d14", "insns_n": 17, "next_head8": "568bf1e8e8dcffff", "post_cc": 3, "pre_cc": 3, "prev_tail3": "cccccc", "sha256": "94774d4972a5b4f8200067e396be01acdac4f3cfcd360fb5dd745fc4372989ed", "size": 45, "start": "0x6f15ff60", "subs": []}, "0x6f15ff90": {"end": "0x6f15ffa5", "form": "ret_cc", "head16": "568bf1e8e8dcffff8b460433c93b460c", "head8": "568bf1e8e8dcffff", "insns_n": 9, "next_head8": "568bf1e858ddffff", "post_cc": 11, "pre_cc": 3, "prev_tail3": "cccccc", "sha256": "8ed59b384063c2f3d60d3da241086f4841736b8a093706ae1f5d2e1dd06c5b05", "size": 21, "start": "0x6f15ff90", "subs": []}, "0x6f15ffb0": {"end": "0x6f15ffc5", "form": "ret_cc", "head16": "568bf1e858ddffff8b460433c93b460c", "head8": "568bf1e858ddffff", "insns_n": 9, "next_head8": "568bf1e8c8ddffff", "post_cc": 11, "pre_cc": 11, "prev_tail3": "cccccc", "sha256": "074b6a2bb28f5b40489224a12a96e589f433de10b6f30b9194b72b383bfc5b45", "size": 21, "start": "0x6f15ffb0", "subs": []}, "0x6f15ffd0": {"end": "0x6f15ffe5", "form": "ret_cc", "head16": "568bf1e8c8ddffff8b460433c93b460c", "head8": "568bf1e8c8ddffff", "insns_n": 9, "next_head8": "51ff15bce2946fc3", "post_cc": 11, "pre_cc": 11, "prev_tail3": "cccccc", "sha256": "0c3914085b3649c8397f7702c3c3f5f8a33721f2a3961c24e89db208285ad462", "size": 21, "start": "0x6f15ffd0", "subs": []}, "0x6f160260": {"end": "0x6f160299", "form": "ret4_cc", "head16": "558bec56578b7d088bf785ff75038d71", "head8": "558bec56578b7d08", "insns_n": 25, "next_head8": "558bec56578b7d08", "post_cc": 7, "pre_cc": 7, "prev_tail3": "cccccc", "sha256": "57b61b6720229b8c4cfd0473df09ad587c45e7a609c22f817edc34d7ede4977a", "size": 57, "start": "0x6f160260", "subs": []}, "0x6f1602a0": {"end": "0x6f1602dd", "form": "ret4_cc", "head16": "558bec56578b7d0885ff74068b3103f7", "head8": "558bec56578b7d08", "insns_n": 27, "next_head8": "558bec56578b7d08", "post_cc": 3, "pre_cc": 7, "prev_tail3": "cccccc", "sha256": "656119a607f52b709d69421cf1c89f639ebe9652a513b0d9586387272ea0a927", "size": 61, "start": "0x6f1602a0", "subs": []}, "0x6f1609c0": {"end": "0x6f160bee", "form": "ret0x10_cc", "head16": "558bec6aff6868a88b6f64a100000000", "head8": "558bec6aff6868a8", "insns_n": 186, "next_head8": "558bec81ec300400", "post_cc": 2, "pre_cc": 1, "prev_tail3": "0800cc", "sha256": "9b818d8d6d26032a35a04a996ae895abdbaaf505d3afb9dad1a3a29cf45b7b2d", "size": 558, "start": "0x6f1609c0", "subs": [{"form": "ret0x10_nocc", "next_head8": "8b4510f7d81bc074", "off": "0x52", "va": "0x6f160a12"}]}, "0x6f163420": {"end": "0x6f163939", "form": "ret4_cc", "head16": "558bec6aff6830a98b6f64a100000000", "head8": "558bec6aff6830a9", "insns_n": 465, "next_head8": "8d412850ff1584e2", "post_cc": 7, "pre_cc": 2, "prev_tail3": "00cccc", "sha256": "5112c62c367882d746730f9bece6ae62f9ceaa4dbbb26d6dcaaedb947eb3ad1d", "size": 1305, "start": "0x6f163420", "subs": []}, "0x6f165cb0": {"end": "0x6f165cd5", "form": "ret_cc", "head16": "568bf18b46043b460c7507c7460c0000", "head8": "568bf18b46043b46", "insns_n": 13, "next_head8": "568bf18b46043b46", "post_cc": 11, "pre_cc": 7, "prev_tail3": "cccccc", "sha256": "e3754a8343a52e85697a9343f11dbcc23ec8bb17f9eb47620ab498f2dc51ce4a", "size": 37, "start": "0x6f165cb0", "subs": []}, "0x6f165ce0": {"end": "0x6f165d05", "form": "ret_cc", "head16": "568bf18b46043b460c7507c7460c0000", "head8": "568bf18b46043b46", "insns_n": 13, "next_head8": "568bf18b46043b46", "post_cc": 11, "pre_cc": 11, "prev_tail3": "cccccc", "sha256": "9fb05a7d28a5c0a617548db6bef27eb97cab07fea6543997f16f69bf756e9eeb", "size": 37, "start": "0x6f165ce0", "subs": []}, "0x6f165d10": {"end": "0x6f165d35", "form": "ret_cc", "head16": "568bf18b46043b460c7507c7460c0000", "head8": "568bf18b46043b46", "insns_n": 13, "next_head8": "558bec6aff686ea9", "post_cc": 11, "pre_cc": 11, "prev_tail3": "cccccc", "sha256": "f333a3bec9f9108ab5c830f3bb2e006bacf2d6fb3f09274f4ffee07e4ca84462", "size": 37, "start": "0x6f165d10", "subs": []}, "0x6f1664e0": {"end": "0x6f16663e", "form": "ret0x18_cc", "head16": "558bec83ec185356578b7d088bd9895d", "head8": "558bec83ec185356", "insns_n": 118, "next_head8": "558bec83ec1ca174", "post_cc": 2, "pre_cc": 7, "prev_tail3": "cccccc", "sha256": "a72264d33d48d71dee08ea805eecdb6bbee299b441c78b47e138028a81515ad6", "size": 350, "start": "0x6f1664e0", "subs": [{"form": "ret0x18_nocc", "next_head8": "6a0068280e000068", "off": "0xb4", "va": "0x6f166594"}]}, "0x6f166640": {"end": "0x6f1667bb", "form": "ret4_cc", "head16": "558bec83ec1ca174a7b66f33c58945fc", "head8": "558bec83ec1ca174", "insns_n": 125, "next_head8": "558bec83ec145357", "post_cc": 5, "pre_cc": 2, "prev_tail3": "00cccc", "sha256": "278530cbe9476669c305a3b8891ddf42e7151d11117d58df3bd1ac08caede25b", "size": 379, "start": "0x6f166640", "subs": [{"form": "ret4_nocc", "next_head8": "6a00be0100000056", "off": "0xb7", "va": "0x6f1666f7"}]}, "0x6f1667c0": {"end": "0x6f1668cf", "form": "ret_cc", "head16": "558bec83ec1453578bf9ffb74c050000", "head8": "558bec83ec145357", "insns_n": 76, "next_head8": "558bec51568bf183", "post_cc": 1, "pre_cc": 5, "prev_tail3": "cccccc", "sha256": "6dafb5b122a25ff9b0ff72e93f11b522708747849cfb503474bca836ea57d3f1", "size": 271, "start": "0x6f1667c0", "subs": []}, "0x6f166980": {"end": "0x6f166b01", "form": "ret0xc_cc", "head16": "558bec6aff68b1a98b6f64a100000000", "head8": "558bec6aff68b1a9", "insns_n": 133, "next_head8": "558bec83ec148b45", "post_cc": 15, "pre_cc": 6, "prev_tail3": "cccccc", "sha256": "582749594b69116f2f7395b38f851a05e8f29aa4cbf19fa01ce1de72c72c774b", "size": 385, "start": "0x6f166980", "subs": [{"form": "ret0xc_nocc", "next_head8": "8b450c8bce894614", "off": "0xef", "va": "0x6f166a6f"}]}, "0x6f166b10": {"end": "0x6f166b9e", "form": "ret8_cc", "head16": "558bec83ec148b45080f57c056570fb7", "head8": "558bec83ec148b45", "insns_n": 52, "next_head8": "558bec6aff68f2a9", "post_cc": 2, "pre_cc": 15, "prev_tail3": "cccccc", "sha256": "eab482fe48861fe2b3ddb2d1beefa2da255a1e8831fbe496fcf7cd4d360345ac", "size": 142, "start": "0x6f166b10", "subs": []}, "0x6f167ff0": {"end": "0x6f1680cd", "form": "ret_cc", "head16": "a1cc36be6f568b3564e1946f85c07421", "head8": "a1cc36be6f568b35", "insns_n": 53, "next_head8": "683835be6f680202", "post_cc": 3, "pre_cc": 2, "prev_tail3": "c3cccc", "sha256": "def5e4dd7b5712a8e724082572dd4e3ab97a6155f34370fe129d88798ffd9813", "size": 221, "start": "0x6f167ff0", "subs": []}, "0x6f8ba620": {"end": "0x6f8ba6eb", "form": "cc_wall", "head16": "8b4df083c108e9c5247aff8b4df083c1", "head8": "8b4df083c108e9c5", "insns_n": 57, "next_head8": "6860b6156f6a016a", "post_cc": 5, "pre_cc": 7, "prev_tail3": "cccccc", "sha256": "f2faa4656055a7da49286bbfc876f444c3806350cff58998b004b110f7e0b77b", "size": 203, "start": "0x6f8ba620", "subs": [{"form": "ret_nocc", "next_head8": "8b4df081c1180500", "off": "0x50", "va": "0x6f8ba670"}, {"form": "ret_nocc", "next_head8": "8b4df081c1200600", "off": "0x76", "va": "0x6f8ba696"}, {"form": "ret_nocc", "next_head8": "8b5424088d420c8b", "off": "0xb0", "va": "0x6f8ba6d0"}]}, "0x6f8ba7b0": {"end": "0x6f8ba817", "form": "cc_wall", "head16": "8d8d9cfcffffe9a5208aff8d8d7cfcff", "head8": "8d8d9cfcffffe9a5", "insns_n": 22, "next_head8": "8b45f0508b45ec50", "post_cc": 9, "pre_cc": 15, "prev_tail3": "cccccc", "sha256": "1e4b483a48ec558ae899a1d09852fc64696b7d64f889c94e725e370ce8535283", "size": 103, "start": "0x6f8ba7b0", "subs": []}, "0x6f8ba8d0": {"end": "0x6f8ba90b", "form": "cc_wall", "head16": "8d8d9cfcffffe9851f8aff8d4dace9fd", "head8": "8d8d9cfcffffe985", "insns_n": 14, "next_head8": "8d4de4e9c80c8aff", "post_cc": 5, "pre_cc": 1, "prev_tail3": "ebffcc", "sha256": "67fbb5dfaa743e0168824ca2cc1722beb904f5f78cb8e72c8e7bef99bcc5d249", "size": 59, "start": "0x6f8ba8d0", "subs": []}, "0x6f8ba910": {"end": "0x6f8ba94b", "form": "cc_wall", "head16": "8d4de4e9c80c8aff8d4dd8e9400e8aff", "head8": "8d4de4e9c80c8aff", "insns_n": 15, "next_head8": "8d8d9cfcffffe905", "post_cc": 5, "pre_cc": 5, "prev_tail3": "cccccc", "sha256": "189359dc35ea7412b3ec08bbc71943dd4de32803e176b6d965b392af5dac4462", "size": 59, "start": "0x6f8ba910", "subs": []}, "0x6f8ba950": {"end": "0x6f8ba996", "form": "cc_wall", "head16": "8d8d9cfcffffe9051f8aff8d8d90fcff", "head8": "8d8d9cfcffffe905", "insns_n": 16, "next_head8": "8b45f0508b45ec50", "post_cc": 10, "pre_cc": 5, "prev_tail3": "cccccc", "sha256": "e800ebbe151d1d172b898835be9ca158858bff16a9802f24b1c4b5d67ae750cf", "size": 70, "start": "0x6f8ba950", "subs": []}, "0x6f8baa40": {"end": "0x6f8baa86", "form": "cc_wall", "head16": "8d8d9cfcffffe9151e8aff8d8d90fcff", "head8": "8d8d9cfcffffe915", "insns_n": 16, "next_head8": "8b4df083c104e925", "post_cc": 10, "pre_cc": 4, "prev_tail3": "cccccc", "sha256": "3aec0672cc8f2215aa7e577626440f529d5ea20e7b4fca68ba6654c7ec0e694c", "size": 70, "start": "0x6f8baa40", "subs": []}}, "JOIN_R280_1678C0": {"end": "0x6f167903", "form": "ret_cc", "head8": "56578bf98b570885", "insns_n": 29, "post_cc": 13, "pre_cc": 13, "sha256": "e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa", "size": 67}, "JOIN_R283": {"0x6f8ba7b0": {"head8": "8d8d9cfcffffe9a5", "post": 9, "pre": 15, "sha": "1e4b483a48ec558ae899a1d09852fc64696b7d64f889c94e725e370ce8535283", "size": 103}, "0x6f8ba8d0": {"head8": "8d8d9cfcffffe985", "post": 5, "pre": 1, "sha": "67fbb5dfaa743e0168824ca2cc1722beb904f5f78cb8e72c8e7bef99bcc5d249", "size": 59}, "0x6f8ba950": {"head8": "8d8d9cfcffffe905", "post": 10, "pre": 5, "sha": "e800ebbe151d1d172b898835be9ca158858bff16a9802f24b1c4b5d67ae750cf", "size": 70}, "0x6f8baa40": {"head8": "8d8d9cfcffffe915", "post": 10, "pre": 4, "sha": "3aec0672cc8f2215aa7e577626440f529d5ea20e7b4fca68ba6654c7ec0e694c", "size": 70}}, "ORDER3": ["0x6f167870", "0x6f167ac0", "0x6f167990"], "SEQ280_BYTES_MN": [["56", "push"], ["57", "push"], ["8bf9", "mov"], ["8b5708", "mov"], ["85d2", "test"], ["7e35", "jle"], ["8b07", "mov"], ["03c2", "add"], ["8b30", "mov"], ["85f6", "test"], ["74ef", "je"], ["8b5004", "mov"], ["85d2", "test"], ["7f04", "jg"], ["f7d2", "not"], ["eb07", "jmp"], ["8bc8", "mov"], ["2b4e04", "sub"], ["03d1", "add"], ["8932", "mov"], ["8b10", "mov"], ["8b4804", "mov"], ["894a04", "mov"], ["c70000000000", "mov"], ["c7400400000000", "mov"], ["ebc4", "jmp"], ["5f", "pop"], ["5e", "pop"], ["c3", "ret"]]}


def assert_pin(key, P, tag):
    head = int(key, 16)
    p, _, _ = pin_canon(head)
    ok = True
    ok &= check(p["start"] == P["start"], "%s start" % tag)
    ok &= check(p["end"] == P["end"], "%s end" % tag)
    ok &= check(p["size"] == P["size"], "%s size" % tag)
    ok &= check(p["insns_n"] == P["insns_n"], "%s insns" % tag)
    ok &= check(p["form"] == P["form"], "%s form" % tag)
    ok &= check(p["sha256"] == P["sha256"], "%s sha" % tag)
    ok &= check(p["pre_cc"] == P["pre_cc"], "%s pre_cc" % tag)
    ok &= check(p["prev_tail3"] == P["prev_tail3"], "%s prev_tail3" % tag)
    ok &= check(p["post_cc"] == P["post_cc"], "%s post_cc" % tag)
    ok &= check(p["next_head8"] == P["next_head8"], "%s next_head8" % tag)
    ok &= check(p["head8"] == P["head8"], "%s head8" % tag)
    return ok, p


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    args = ap.parse_args()

    A("[S0] 基线")
    disk = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    check(disk == GAME_DLL_SHA256 == PIN["BASE"]["sha256"], "Game.dll sha mismatch")
    A("  Game.dll sha256 == e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a == GAME_DLL_SHA256 == PIN.BASE join")

    A("[S1] 克隆家族三件 extent 复钉 join R285 PIN（零漂移）")
    for key in PIN["ORDER3"]:
        P = PIN["BODIES3"][key]["pin"]
        ok, p = assert_pin(key, P, "0x" + key[2:])
        A("  0x%s  %dB  %d insns  form=%s  sha=%s…  pre=%d post=%d  head8=%s  [JOIN285]" % (
            key[2:], p["size"], p["insns_n"], p["form"], p["sha256"][:16], p["pre_cc"], p["post_cc"], p["head8"]))

    A("[S2] 克隆家族四向 sha 恒等＋克隆对 SEQ 逐行三字段恒等＋R280 1678c0 SEQ join（逐句承 R280 既档零重证）")
    pa, ia, _ = pin_canon(int("0x6f167870", 16))
    pc, ic, _ = pin_canon(int("0x6f167ac0", 16))
    J = PIN["JOIN_R280_1678C0"]
    check(pa["sha256"] == pc["sha256"] == J["sha256"] == PIN["FAMILY_SHA"], "family sha mismatch")
    check(pa["size"] == pc["size"] == J["size"] == 67, "family size")
    check(pa["insns_n"] == pc["insns_n"] == J["insns_n"] == 29, "family insns")
    for (oa, ba, ma, _a), (oc, bc, mc, _c) in zip(ia, ic):
        check(oa == oc and ba == bc and ma == mc, "clone pair row diverge off 0x%x" % oa)
    seq87 = PIN["BODIES3"]["0x6f167870"]["seq"]
    seq280 = PIN["SEQ280_BYTES_MN"]
    ok = check(len(seq87) == len(seq280) == 29, "SEQ280 row count")
    for (o, h, m, op), (b28, m28) in zip(seq87, seq280):
        check(h == b28 and m == m28, "SEQ280 join bytes/mn diverge off %d" % o)
    A("  0x6f167870 ↔ 0x6f167ac0 ↔ 0x6f1678c0（R280 PIN join）↔ 0x6f167a20（R284 注记七十七既档引用）＝四向 sha %s…  67B/29" % pa["sha256"][:16])
    A("  67870/67ac0 克隆对 SEQ 逐行 off/bytes/mnemonic 恒等（29 行·op_str 绝对 VA 差域）＋67870 SEQ 逐行 bytes/mnemonic == R280 1678c0 SEQ（逐句承 R280 既档零重证）")
    A("  67870 pre_cc1（prev_tail3 5ec3cc 无缝形）/67ac0 pre_cc13（prev_tail3 cccccc 墙基形）＝同字节异壁环境双读法并立")

    A("[S3] 0x6f167990 独立体 own-body 逐句（63B/27 全 SEQ＋机读解）＋克隆件循环核相对结构同形对拍")
    key = "0x6f167990"
    head = int(key, 16)
    _, insns, _ = pin_canon(head)
    ps = PIN["BODIES3"][key]["seq"]
    ok = check(len(insns) == len(ps) == 27, "990 row count")
    for (o, h, m, op), (po, ph, pm, pop_) in zip(insns, ps):
        check(o == po and h == ph and m == pm and op == pop_, "990 SEQ off %d" % o)
    A("  0x6f167990  27 条全行恒等")
    # 990 shape: [edi+8] gate, no [edi] base-walk step, unroll loop with unlink 4-step
    check(any(m == "mov" and op == "eax, dword ptr [edi + 8]" for o, h, m, op in insns), "990 [edi+8] gate missing")
    check(not any(m == "mov" and op == "eax, dword ptr [edi]" for o, h, m, op in insns), "990 has [edi] base-walk (expect none)")
    check(sum(1 for o, h, m, op in insns if m == "jmp" and op.startswith("0x")) == 2, "990 jmp != 2")
    check(sum(1 for o, h, m, op in insns if m == "ret" and op == "") == 1, "990 ret != 1")
    A("  机读解＝裸链摘除循环体＝push esi/edi→mov edi,ecx→[edi+8] 计数门 jle 尾→循环头 {[eax] 节点非零门→[eax+4] 计数门 jg/not→双链摘除四步（ecx=eax-[esi+4]→[edx]=esi/[edx+4]=ecx→[eax]=0/[eax+4]=0）→jmp 回}→pop edi/esi/ret（caller 清栈）＝无 [edi] 基址走链步（870 有）＝域词不猜")
    # clone body loop-core shape: with base-walk
    check(any(m == "mov" and op == "eax, dword ptr [edi]" for o, h, m, op in ia), "870 [edi] base-walk missing")
    check(any(m == "add" and op == "eax, edx" for o, h, m, op in ia), "870 add eax,edx missing")
    A("  克隆件（67870/67ac0/1678c0 家族）机读解＝带基址走链链摘除循环体＝[edi] 基址＋[edi+8] 计数→add eax,edx 表走→循环核四步与 990 同形（相对结构）＝逐句承 R280 既档")

    A("[S4] 43 站宿主候选归容定谳（通道 A 41＋通道 B 2·零未决·逐站 live 对拍）")
    na = nb = 0
    for r in PIN["CEN43"]:
        site = int(r["site"], 16)
        if r["verdict"] == "A":
            ha = host_channel_a(site)
            check(ha is not None and ha["head"] == int(r["head"], 16), "%s A head" % r["site"])
            na += 1
        elif r["verdict"] == "B":
            hb = host_channel_b(site)
            check(hb is not None and hb["head"] == int(r["head"], 16) and hb["sep_cc"] == r["sep_cc"],
                  "%s B head" % r["site"])
            nb += 1
        else:
            check(False, "%s unexpected UNRESOLVED" % r["site"])
        P = PIN["HOSTS_CEN"][r["head"]]
        ph, _, _ = pin_canon(int(r["head"], 16))
        check(ph["sha256"] == P["sha256"] and ph["size"] == P["size"], "%s host extent" % r["site"])
        A("  %s  ->  %s  0x%s  %dB/%d %s sha %s… off 0x%x%s" % (
            r["site"], r["verdict"], r["head"][2:], P["size"], P["insns_n"], P["form"],
            P["sha256"][:16], r["off"], (" sep_cc=%d" % r["sep_cc"]) if r.get("sep_cc") else ""))
    A("  verdicts＝A %d 站＋B %d 站＝43 站全归容·零未决" % (na, nb))

    A("[S5] 29 唯一宿主 extent 面＝24 件首钉＋R283 四件既钉 join＋e0341 FUN_6f163420 引用级 join")
    joins283 = 0
    for hk, P in PIN["HOSTS_CEN"].items():
        ph, _, _ = pin_canon(int(hk, 16))
        J = PIN["JOIN_R283"].get(hk)
        if J:
            ok = check(ph["sha256"] == J["sha"] and ph["size"] == J["size"] and ph["head8"] == J["head8"],
                       "%s JOIN283" % hk)
            check(int(ph["pre_cc"]) == J["pre"] and int(ph["post_cc"]) == J["post"], "%s JOIN283 pre/post" % hk)
            joins283 += 1
            A("  0x%s  %dB/%d %s sha %s…  [JOIN283 live 零漂移]" % (hk[2:], P["size"], P["insns_n"], P["form"], P["sha256"][:16]))
        elif hk == "0x6f163420":
            A("  0x6f163420  %dB/%d %s sha %s…  [e0341 FUN_6f163420 LOOP 泵既档引用级 join·extent live]" % (
                P["size"], P["insns_n"], P["form"], P["sha256"][:16]))
        else:
            A("  0x%s  %dB/%d %s sha %s…  pre=%d post=%d prev3 %s  [首钉]" % (
                hk[2:], P["size"], P["insns_n"], P["form"], P["sha256"][:16], P["pre_cc"], P["post_cc"], P["prev_tail3"]))
    check(joins283 == 4, "JOIN283 count != 4")

    A("[S6] 同量纲族观察（sha 各异＝同量纲异构·域词不猜）")
    for sizes, keys in ((18, ["0x6f15d9a0", "0x6f15d9d0"]), (17, ["0x6f15ff00", "0x6f15ff30", "0x6f15ff60"]),
                        (9, ["0x6f15ff90", "0x6f15ffb0", "0x6f15ffd0"]), (13, ["0x6f165cb0", "0x6f165ce0", "0x6f165d10"])):
        shas = set(PIN["HOSTS_CEN"][k]["sha256"] for k in keys)
        ns = set(PIN["HOSTS_CEN"][k]["insns_n"] for k in keys)
        check(all(PIN["HOSTS_CEN"][k]["size"] == PIN["HOSTS_CEN"][keys[0]]["size"] for k in keys), "family %d size" % sizes)
        check(ns == {sizes}, "family %d insns" % sizes)
        check(len(shas) == len(keys), "family %d distinct-sha" % sizes)
        A("  %dB/%d 条族 %s  sha 各异＝同量纲异构" % (PIN["HOSTS_CEN"][keys[0]]["size"], sizes,
          " ".join(k[2:] for k in keys)))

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
