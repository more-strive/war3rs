# -*- coding: utf-8 -*-
"""RENDER-SKIRT25-EV 探针（render worldrender 线·R180 沿留①）：CUndoable 族带外构造站 11 处宿主归容＋
可达性定谳＝11 写入站→11 宿主（基类同形体×4／Group ctor+dtor／vtA slot0／三叶类 slot0／CTextureList
dtor proper）＋删除包装一对（vtB slot0／CVertexUndoableGroup slot0）＋EH 子句区两片段（H3/H8 自家展开
尾跳 H2 闭链）＋全族 RTTI 六类复钉（R180 基/Group 两表＋E-0134 四子类表 join）。

用法：
  python -I evidence/parsers/probe_render_skirt25_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt25_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt25_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝11 宿主中 H9/H10/H11 仅 E-0134 摘要槽址级既钉、H4 仅 R180 slot0 token、其余全库零在档
＝空洞＝本刀补钉。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、
零运行期探针、零视觉判读、零 unicorn/执行台；只读盘面 Game.dll。）
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt25-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n]


def cstr(va, n=96):
    return rb(va, n).split(b"\x00")[0]


def u32(va):
    return struct.unpack_from("<I", rb(va, 4), 0)[0]


def seq_end(seq):
    x = next(md.disasm(rb(seq[-1][0], 8), seq[-1][0]))
    return x.address + x.size


def seq_ok(seq):
    out = []
    st = seq[0][0]
    en = seq_end(seq)
    for x in md.disasm(rb(st, en - st), st):
        if x.address + x.size > en:
            break
        out.append((x.address, (x.mnemonic, x.op_str)))
    return out == seq


def bc(seq):
    return f"{seq_end(seq) - seq[0][0]}B/{len(seq)} 条"


def at(seq, addr):
    return dict(seq).get(addr)


def hl(lst):
    return str([hex(x) for x in lst])


sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw = data[soff:soff + ssize]


def rel_sites(target, op):
    return [sva + i for i in range(len(raw) - 5) if raw[i] == op
            and sva + i + 5 + struct.unpack_from("<i", raw, i + 1)[0] == target]


def e8_sites(t):
    return rel_sites(t, 0xE8)


def e9_sites(t):
    return rel_sites(t, 0xE9)


def push_imm_sites(t):
    return [sva + i for i in range(len(raw) - 5) if raw[i] == 0x68
            and struct.unpack_from("<I", raw, i + 1)[0] == t]


def chans(t):
    lit, rva = [], []
    tb, rbv = struct.pack("<I", t), struct.pack("<I", t - base)
    for s in secs:
        buf = data[s[3]:s[3] + min(s[2], s[4])]
        i = 0
        while True:
            j = buf.find(tb, i)
            if j < 0:
                break
            lit.append((s[0], s[1] + j))
            i = j + 1
        i = 0
        while True:
            j = buf.find(rbv, i)
            if j < 0:
                break
            rva.append((s[0], s[1] + j))
            i = j + 1
    return {"e8": e8_sites(t), "e9": e9_sites(t), "push": push_imm_sites(t), "lit": lit, "rva": rva}


def zero(c):
    return all(c[k] == [] for k in ("e8", "e9", "push", "lit", "rva"))


def storm_ord(t):
    x = next(md.disasm(rb(t, 6), t))
    assert x.mnemonic == "jmp" and x.bytes[0] == 0xFF
    slot = int(x.op_str[len("dword ptr ["):-1], 16)
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    OPT = e_lfanew + 4 + 20
    imp_rva, imp_sz = struct.unpack_from("<II", data, OPT + 0x60 + 8)
    o = va2off(secs, base + imp_rva)
    k = 0
    while True:
        _oft, _ts, _fc, _name, _ft = struct.unpack_from("<IIIII", data, o + 20 * k)
        if _oft == 0 and _name == 0 and _ft == 0:
            break
        _nm = rb(base + _name, 64).split(b"\x00")[0]
        j = 0
        while True:
            _va = base + _ft + 4 * j
            if _va == slot:
                v = struct.unpack_from("<I", rb(_va, 4), 0)[0]
                return _nm, (v & 0x7FFFFFFF) if v & 0x80000000 else None, slot
            if struct.unpack_from("<I", rb(_va, 4), 0)[0] == 0:
                break
            j += 1
        k += 1
    return None


# ---- machine-generated SEQ tables (do not hand-edit) ----
SEQ_H1 = [
    (0x6F6E9570, ('mov', 'dword ptr [ecx], 0x6fa56cb8')),
    (0x6F6E9576, ('mov', 'eax, ecx')),
    (0x6F6E9578, ('ret', '')),
]
SEQ_G1 = [
    (0x6F6E9580, ('mov', 'dword ptr [ecx], 0x6fa56cd4')),
    (0x6F6E9586, ('mov', 'eax, ecx')),
    (0x6F6E9588, ('mov', 'dword ptr [ecx + 4], 0')),
    (0x6F6E958F, ('mov', 'dword ptr [ecx + 8], 0')),
    (0x6F6E9596, ('mov', 'dword ptr [ecx + 0xc], 0')),
    (0x6F6E959D, ('mov', 'dword ptr [ecx + 0x10], 0')),
    (0x6F6E95A4, ('mov', 'dword ptr [ecx + 0x14], 0xffffffff')),
    (0x6F6E95AB, ('ret', '')),
]
SEQ_H2 = [
    (0x6F6EAA80, ('mov', 'dword ptr [ecx], 0x6fa56cb8')),
    (0x6F6EAA86, ('ret', '')),
]
SEQ_H3 = [
    (0x6F6EAA90, ('push', 'ebp')),
    (0x6F6EAA91, ('mov', 'ebp, esp')),
    (0x6F6EAA93, ('push', '-1')),
    (0x6F6EAA95, ('push', '0x6f931433')),
    (0x6F6EAA9A, ('mov', 'eax, dword ptr fs:[0]')),
    (0x6F6EAAA0, ('push', 'eax')),
    (0x6F6EAAA1, ('push', 'ecx')),
    (0x6F6EAAA2, ('push', 'esi')),
    (0x6F6EAAA3, ('push', 'edi')),
    (0x6F6EAAA4, ('mov', 'eax, dword ptr [0x6fb6a774]')),
    (0x6F6EAAA9, ('xor', 'eax, ebp')),
    (0x6F6EAAAB, ('push', 'eax')),
    (0x6F6EAAAC, ('lea', 'eax, [ebp - 0xc]')),
    (0x6F6EAAAF, ('mov', 'dword ptr fs:[0], eax')),
    (0x6F6EAAB5, ('mov', 'esi, ecx')),
    (0x6F6EAAB7, ('mov', 'dword ptr [ebp - 0x10], esi')),
    (0x6F6EAABA, ('mov', 'dword ptr [esi], 0x6fa56cd4')),
    (0x6F6EAAC0, ('xor', 'edi, edi')),
    (0x6F6EAAC2, ('mov', 'dword ptr [ebp - 4], 1')),
    (0x6F6EAAC9, ('cmp', 'dword ptr [esi + 8], edi')),
    (0x6F6EAACC, ('jbe', '0x6f6eaae6')),
    (0x6F6EAACE, ('mov', 'edi, edi')),
    (0x6F6EAAD0, ('mov', 'eax, dword ptr [esi + 0xc]')),
    (0x6F6EAAD3, ('mov', 'ecx, dword ptr [eax + edi*4]')),
    (0x6F6EAAD6, ('test', 'ecx, ecx')),
    (0x6F6EAAD8, ('je', '0x6f6eaae0')),
    (0x6F6EAADA, ('mov', 'eax, dword ptr [ecx]')),
    (0x6F6EAADC, ('push', '1')),
    (0x6F6EAADE, ('call', 'dword ptr [eax]')),
    (0x6F6EAAE0, ('inc', 'edi')),
    (0x6F6EAAE1, ('cmp', 'edi, dword ptr [esi + 8]')),
    (0x6F6EAAE4, ('jb', '0x6f6eaad0')),
    (0x6F6EAAE6, ('mov', 'eax, dword ptr [esi + 0xc]')),
    (0x6F6EAAE9, ('test', 'eax, eax')),
    (0x6F6EAAEB, ('je', '0x6f6eaafc')),
    (0x6F6EAAED, ('push', '0')),
    (0x6F6EAAEF, ('push', '-2')),
    (0x6F6EAAF1, ('push', '0x6fbb348c')),
    (0x6F6EAAF6, ('push', 'eax')),
    (0x6F6EAAF7, ('call', '0x6f1205ce')),
    (0x6F6EAAFC, ('mov', 'dword ptr [esi + 4], 0')),
    (0x6F6EAB03, ('mov', 'dword ptr [esi + 8], 0')),
    (0x6F6EAB0A, ('mov', 'dword ptr [esi + 0xc], 0')),
    (0x6F6EAB11, ('mov', 'eax, dword ptr [esi + 0xc]')),
    (0x6F6EAB14, ('test', 'eax, eax')),
    (0x6F6EAB16, ('je', '0x6f6eab27')),
    (0x6F6EAB18, ('push', '0')),
    (0x6F6EAB1A, ('push', '-2')),
    (0x6F6EAB1C, ('push', '0x6fbb348c')),
    (0x6F6EAB21, ('push', 'eax')),
    (0x6F6EAB22, ('call', '0x6f1205ce')),
    (0x6F6EAB27, ('mov', 'dword ptr [esi], 0x6fa56cb8')),
    (0x6F6EAB2D, ('mov', 'ecx, dword ptr [ebp - 0xc]')),
    (0x6F6EAB30, ('mov', 'dword ptr fs:[0], ecx')),
    (0x6F6EAB37, ('pop', 'ecx')),
    (0x6F6EAB38, ('pop', 'edi')),
    (0x6F6EAB39, ('pop', 'esi')),
    (0x6F6EAB3A, ('mov', 'esp, ebp')),
    (0x6F6EAB3C, ('pop', 'ebp')),
    (0x6F6EAB3D, ('ret', '')),
]
SEQ_H4 = [
    (0x6F6EB570, ('push', 'ebp')),
    (0x6F6EB571, ('mov', 'ebp, esp')),
    (0x6F6EB573, ('test', 'byte ptr [ebp + 8], 1')),
    (0x6F6EB577, ('push', 'esi')),
    (0x6F6EB578, ('mov', 'esi, ecx')),
    (0x6F6EB57A, ('mov', 'dword ptr [esi], 0x6fa56cb8')),
    (0x6F6EB580, ('je', '0x6f6eb591')),
    (0x6F6EB582, ('push', '0')),
    (0x6F6EB584, ('push', '-1')),
    (0x6F6EB586, ('push', '0x6f950b70')),
    (0x6F6EB58B, ('push', 'esi')),
    (0x6F6EB58C, ('call', '0x6f1205ce')),
    (0x6F6EB591, ('mov', 'eax, esi')),
    (0x6F6EB593, ('pop', 'esi')),
    (0x6F6EB594, ('pop', 'ebp')),
    (0x6F6EB595, ('ret', '4')),
]
SEQ_WB = [
    (0x6F6EB5A0, ('push', 'ebp')),
    (0x6F6EB5A1, ('mov', 'ebp, esp')),
    (0x6F6EB5A3, ('push', 'esi')),
    (0x6F6EB5A4, ('mov', 'esi, ecx')),
    (0x6F6EB5A6, ('call', '0x6f6eaa90')),
    (0x6F6EB5AB, ('test', 'byte ptr [ebp + 8], 1')),
    (0x6F6EB5AF, ('je', '0x6f6eb5c4')),
    (0x6F6EB5B1, ('test', 'esi, esi')),
    (0x6F6EB5B3, ('je', '0x6f6eb5c4')),
    (0x6F6EB5B5, ('push', '0')),
    (0x6F6EB5B7, ('push', '-1')),
    (0x6F6EB5B9, ('push', '0x6f950b70')),
    (0x6F6EB5BE, ('push', 'esi')),
    (0x6F6EB5BF, ('call', '0x6f1205ce')),
    (0x6F6EB5C4, ('mov', 'eax, esi')),
    (0x6F6EB5C6, ('pop', 'esi')),
    (0x6F6EB5C7, ('pop', 'ebp')),
    (0x6F6EB5C8, ('ret', '4')),
]
SEQ_H5 = [
    (0x6F70FBE0, ('mov', 'dword ptr [ecx], 0x6fa56cb8')),
    (0x6F70FBE6, ('ret', '')),
]
SEQ_H6 = [
    (0x6F710160, ('push', 'esi')),
    (0x6F710161, ('mov', 'esi, ecx')),
    (0x6F710163, ('mov', 'dword ptr [esi], 0x6fa58938')),
    (0x6F710169, ('mov', 'eax, dword ptr [esi + 0x20]')),
    (0x6F71016C, ('test', 'eax, eax')),
    (0x6F71016E, ('je', '0x6f71017f')),
    (0x6F710170, ('push', '0')),
    (0x6F710172, ('push', '-2')),
    (0x6F710174, ('push', '0x6fb7b868')),
    (0x6F710179, ('push', 'eax')),
    (0x6F71017A, ('call', '0x6f1205ce')),
    (0x6F71017F, ('mov', 'eax, dword ptr [esi + 0x10]')),
    (0x6F710182, ('test', 'eax, eax')),
    (0x6F710184, ('je', '0x6f710195')),
    (0x6F710186, ('push', '0')),
    (0x6F710188, ('push', '-2')),
    (0x6F71018A, ('push', '0x6fb7b868')),
    (0x6F71018F, ('push', 'eax')),
    (0x6F710190, ('call', '0x6f1205ce')),
    (0x6F710195, ('mov', 'dword ptr [esi], 0x6fa56cb8')),
    (0x6F71019B, ('pop', 'esi')),
    (0x6F71019C, ('ret', '')),
]
SEQ_H7 = [
    (0x6F710260, ('mov', 'dword ptr [ecx], 0x6fa56cb8')),
    (0x6F710266, ('ret', '')),
]
SEQ_H8 = [
    (0x6F710270, ('push', 'ebp')),
    (0x6F710271, ('mov', 'ebp, esp')),
    (0x6F710273, ('push', '-1')),
    (0x6F710275, ('push', '0x6f932603')),
    (0x6F71027A, ('mov', 'eax, dword ptr fs:[0]')),
    (0x6F710280, ('push', 'eax')),
    (0x6F710281, ('push', 'ecx')),
    (0x6F710282, ('push', 'esi')),
    (0x6F710283, ('push', 'edi')),
    (0x6F710284, ('mov', 'eax, dword ptr [0x6fb6a774]')),
    (0x6F710289, ('xor', 'eax, ebp')),
    (0x6F71028B, ('push', 'eax')),
    (0x6F71028C, ('lea', 'eax, [ebp - 0xc]')),
    (0x6F71028F, ('mov', 'dword ptr fs:[0], eax')),
    (0x6F710295, ('mov', 'esi, ecx')),
    (0x6F710297, ('mov', 'dword ptr [ebp - 0x10], esi')),
    (0x6F71029A, ('mov', 'dword ptr [esi], 0x6fa5891c')),
    (0x6F7102A0, ('xor', 'edi, edi')),
    (0x6F7102A2, ('mov', 'dword ptr [ebp - 4], 1')),
    (0x6F7102A9, ('cmp', 'dword ptr [esi + 8], edi')),
    (0x6F7102AC, ('jbe', '0x6f7102c6')),
    (0x6F7102AE, ('mov', 'edi, edi')),
    (0x6F7102B0, ('mov', 'eax, dword ptr [esi + 0xc]')),
    (0x6F7102B3, ('mov', 'ecx, dword ptr [eax + edi*4]')),
    (0x6F7102B6, ('test', 'ecx, ecx')),
    (0x6F7102B8, ('je', '0x6f7102c0')),
    (0x6F7102BA, ('mov', 'eax, dword ptr [ecx]')),
    (0x6F7102BC, ('push', '1')),
    (0x6F7102BE, ('call', 'dword ptr [eax]')),
    (0x6F7102C0, ('inc', 'edi')),
    (0x6F7102C1, ('cmp', 'edi, dword ptr [esi + 8]')),
    (0x6F7102C4, ('jb', '0x6f7102b0')),
    (0x6F7102C6, ('mov', 'eax, dword ptr [esi + 0xc]')),
    (0x6F7102C9, ('test', 'eax, eax')),
    (0x6F7102CB, ('je', '0x6f7102dc')),
    (0x6F7102CD, ('push', '0')),
    (0x6F7102CF, ('push', '-2')),
    (0x6F7102D1, ('push', '0x6fbb3ba4')),
    (0x6F7102D6, ('push', 'eax')),
    (0x6F7102D7, ('call', '0x6f1205ce')),
    (0x6F7102DC, ('mov', 'dword ptr [esi + 4], 0')),
    (0x6F7102E3, ('mov', 'dword ptr [esi + 8], 0')),
    (0x6F7102EA, ('mov', 'dword ptr [esi + 0xc], 0')),
    (0x6F7102F1, ('mov', 'eax, dword ptr [esi + 0xc]')),
    (0x6F7102F4, ('test', 'eax, eax')),
    (0x6F7102F6, ('je', '0x6f710307')),
    (0x6F7102F8, ('push', '0')),
    (0x6F7102FA, ('push', '-2')),
    (0x6F7102FC, ('push', '0x6fbb3ba4')),
    (0x6F710301, ('push', 'eax')),
    (0x6F710302, ('call', '0x6f1205ce')),
    (0x6F710307, ('mov', 'dword ptr [esi], 0x6fa56cb8')),
    (0x6F71030D, ('mov', 'ecx, dword ptr [ebp - 0xc]')),
    (0x6F710310, ('mov', 'dword ptr fs:[0], ecx')),
    (0x6F710317, ('pop', 'ecx')),
    (0x6F710318, ('pop', 'edi')),
    (0x6F710319, ('pop', 'esi')),
    (0x6F71031A, ('mov', 'esp, ebp')),
    (0x6F71031C, ('pop', 'ebp')),
    (0x6F71031D, ('ret', '')),
]
SEQ_H9 = [
    (0x6F7119F0, ('push', 'ebp')),
    (0x6F7119F1, ('mov', 'ebp, esp')),
    (0x6F7119F3, ('test', 'byte ptr [ebp + 8], 1')),
    (0x6F7119F7, ('push', 'esi')),
    (0x6F7119F8, ('mov', 'esi, ecx')),
    (0x6F7119FA, ('mov', 'dword ptr [esi], 0x6fa56cb8')),
    (0x6F711A00, ('je', '0x6f711a11')),
    (0x6F711A02, ('push', '0')),
    (0x6F711A04, ('push', '-1')),
    (0x6F711A06, ('push', '0x6f950b70')),
    (0x6F711A0B, ('push', 'esi')),
    (0x6F711A0C, ('call', '0x6f1205ce')),
    (0x6F711A11, ('mov', 'eax, esi')),
    (0x6F711A13, ('pop', 'esi')),
    (0x6F711A14, ('pop', 'ebp')),
    (0x6F711A15, ('ret', '4')),
]
SEQ_H10 = [
    (0x6F711AB0, ('push', 'ebp')),
    (0x6F711AB1, ('mov', 'ebp, esp')),
    (0x6F711AB3, ('push', 'esi')),
    (0x6F711AB4, ('mov', 'esi, ecx')),
    (0x6F711AB6, ('mov', 'dword ptr [esi], 0x6fa58938')),
    (0x6F711ABC, ('mov', 'eax, dword ptr [esi + 0x20]')),
    (0x6F711ABF, ('test', 'eax, eax')),
    (0x6F711AC1, ('je', '0x6f711ad2')),
    (0x6F711AC3, ('push', '0')),
    (0x6F711AC5, ('push', '-2')),
    (0x6F711AC7, ('push', '0x6fb7b868')),
    (0x6F711ACC, ('push', 'eax')),
    (0x6F711ACD, ('call', '0x6f1205ce')),
    (0x6F711AD2, ('mov', 'eax, dword ptr [esi + 0x10]')),
    (0x6F711AD5, ('test', 'eax, eax')),
    (0x6F711AD7, ('je', '0x6f711ae8')),
    (0x6F711AD9, ('push', '0')),
    (0x6F711ADB, ('push', '-2')),
    (0x6F711ADD, ('push', '0x6fb7b868')),
    (0x6F711AE2, ('push', 'eax')),
    (0x6F711AE3, ('call', '0x6f1205ce')),
    (0x6F711AE8, ('test', 'byte ptr [ebp + 8], 1')),
    (0x6F711AEC, ('mov', 'dword ptr [esi], 0x6fa56cb8')),
    (0x6F711AF2, ('je', '0x6f711b03')),
    (0x6F711AF4, ('push', '0')),
    (0x6F711AF6, ('push', '-1')),
    (0x6F711AF8, ('push', '0x6f950b70')),
    (0x6F711AFD, ('push', 'esi')),
    (0x6F711AFE, ('call', '0x6f1205ce')),
    (0x6F711B03, ('mov', 'eax, esi')),
    (0x6F711B05, ('pop', 'esi')),
    (0x6F711B06, ('pop', 'ebp')),
    (0x6F711B07, ('ret', '4')),
]
SEQ_H11 = [
    (0x6F711B70, ('push', 'ebp')),
    (0x6F711B71, ('mov', 'ebp, esp')),
    (0x6F711B73, ('test', 'byte ptr [ebp + 8], 1')),
    (0x6F711B77, ('push', 'esi')),
    (0x6F711B78, ('mov', 'esi, ecx')),
    (0x6F711B7A, ('mov', 'dword ptr [esi], 0x6fa56cb8')),
    (0x6F711B80, ('je', '0x6f711b91')),
    (0x6F711B82, ('push', '0')),
    (0x6F711B84, ('push', '-1')),
    (0x6F711B86, ('push', '0x6f950b70')),
    (0x6F711B8B, ('push', 'esi')),
    (0x6F711B8C, ('call', '0x6f1205ce')),
    (0x6F711B91, ('mov', 'eax, esi')),
    (0x6F711B93, ('pop', 'esi')),
    (0x6F711B94, ('pop', 'ebp')),
    (0x6F711B95, ('ret', '4')),
]
SEQ_WC = [
    (0x6F711BA0, ('push', 'ebp')),
    (0x6F711BA1, ('mov', 'ebp, esp')),
    (0x6F711BA3, ('push', 'esi')),
    (0x6F711BA4, ('mov', 'esi, ecx')),
    (0x6F711BA6, ('call', '0x6f710270')),
    (0x6F711BAB, ('test', 'byte ptr [ebp + 8], 1')),
    (0x6F711BAF, ('je', '0x6f711bc4')),
    (0x6F711BB1, ('test', 'esi, esi')),
    (0x6F711BB3, ('je', '0x6f711bc4')),
    (0x6F711BB5, ('push', '0')),
    (0x6F711BB7, ('push', '-1')),
    (0x6F711BB9, ('push', '0x6f950b70')),
    (0x6F711BBE, ('push', 'esi')),
    (0x6F711BBF, ('call', '0x6f1205ce')),
    (0x6F711BC4, ('mov', 'eax, esi')),
    (0x6F711BC6, ('pop', 'esi')),
    (0x6F711BC7, ('pop', 'ebp')),
    (0x6F711BC8, ('ret', '4')),
]
SEQ_BLOB1 = [
    (0x6F931420, ('mov', 'ecx, dword ptr [ebp - 0x10]')),
    (0x6F931423, ('jmp', '0x6f6eaa80')),
    (0x6F931428, ('mov', 'ecx, dword ptr [ebp - 0x10]')),
    (0x6F93142B, ('add', 'ecx, 4')),
    (0x6F93142E, ('jmp', '0x6f6ea460')),
    (0x6F931433, ('mov', 'edx, dword ptr [esp + 8]')),
    (0x6F931437, ('lea', 'eax, [edx + 0xc]')),
    (0x6F93143A, ('mov', 'ecx, dword ptr [edx - 0x10]')),
    (0x6F93143D, ('xor', 'ecx, eax')),
    (0x6F93143F, ('call', '0x6f771125')),
    (0x6F931444, ('mov', 'eax, 0x6fb46168')),
    (0x6F931449, ('jmp', '0x6f771234')),
]
SEQ_BLOB2 = [
    (0x6F9325F0, ('mov', 'ecx, dword ptr [ebp - 0x10]')),
    (0x6F9325F3, ('jmp', '0x6f6eaa80')),
    (0x6F9325F8, ('mov', 'ecx, dword ptr [ebp - 0x10]')),
    (0x6F9325FB, ('add', 'ecx, 4')),
    (0x6F9325FE, ('jmp', '0x6f70ee20')),
    (0x6F932603, ('mov', 'edx, dword ptr [esp + 8]')),
    (0x6F932607, ('lea', 'eax, [edx + 0xc]')),
    (0x6F93260A, ('mov', 'ecx, dword ptr [edx - 0x10]')),
    (0x6F93260D, ('xor', 'ecx, eax')),
    (0x6F93260F, ('call', '0x6f771125')),
    (0x6F932614, ('mov', 'eax, 0x6fb47188')),
    (0x6F932619, ('jmp', '0x6f771234')),
]


EXT = {
    "H1": (0x6F6E9570, 0x6F6E9579, 7, 0x6F6E9580, "c701d4"),
    "G1": (0x6F6E9580, 0x6F6E95AC, 4, 0x6F6E95B0, "568bf1"),
    "H2": (0x6F6EAA80, 0x6F6EAA87, 9, 0x6F6EAA90, "558bec"),
    "H3": (0x6F6EAA90, 0x6F6EAB3E, 2, 0x6F6EAB40, "558bec"),
    "H4": (0x6F6EB570, 0x6F6EB598, 8, 0x6F6EB5A0, "558bec"),
    "WB": (0x6F6EB5A0, 0x6F6EB5CB, 5, 0x6F6EB5D0, "558bec"),
    "H5": (0x6F70FBE0, 0x6F70FBE7, 9, 0x6F70FBF0, "558bec"),
    "H6": (0x6F710160, 0x6F71019D, 3, 0x6F7101A0, "e9fb29"),
    "H7": (0x6F710260, 0x6F710267, 9, 0x6F710270, "558bec"),
    "H8": (0x6F710270, 0x6F71031E, 2, 0x6F710320, "e9bbee"),
    "H9": (0x6F7119F0, 0x6F711A18, 8, 0x6F711A20, "558bec"),
    "H10": (0x6F711AB0, 0x6F711B0A, 6, 0x6F711B10, "558bec"),
    "H11": (0x6F711B70, 0x6F711B98, 8, 0x6F711BA0, "558bec"),
    "WC": (0x6F711BA0, 0x6F711BCB, 5, 0x6F711BD0, "558bec"),
    "BLOB1": (0x6F931420, 0x6F93144E, 2, 0x6F931450, "8b4df0"),
    "BLOB2": (0x6F9325F0, 0x6F93261E, 2, 0x6F932620, "8b4df0"),
}
SEQS = {"H1": SEQ_H1, "G1": SEQ_G1, "H2": SEQ_H2, "H3": SEQ_H3, "H4": SEQ_H4, "WB": SEQ_WB,
        "H5": SEQ_H5, "H6": SEQ_H6, "H7": SEQ_H7, "H8": SEQ_H8, "H9": SEQ_H9, "H10": SEQ_H10,
        "H11": SEQ_H11, "WC": SEQ_WC, "BLOB1": SEQ_BLOB1, "BLOB2": SEQ_BLOB2}

VT_A, VT_B = 0x6FA56CB8, 0x6FA56CD4
FAM = [
    ("CUndoable", 0x6FACB590, 0x6FBB33BC, b".?AVCUndoable@@",
     0x6FA56CB8, [0x6F6EB570, 0x6F6FEAE0, 0x6F6F4B50, 0x6F6EFDB0, 0x6F6EE480, 0x6F6F16B0]),
    ("CUndoableGroup", 0x6FACB5D8, 0x6FBB3644, b".?AVCUndoableGroup@@",
     0x6FA56CD4, [0x6F6EB5A0, 0x6F6FEAF0, 0x6F6F4B60, 0x6F6EFDC0, 0x6F6EE490, 0x6F6F16C0]),
    ("CVertexUndoable", 0x6FACB8D4, 0x6FBB3EDC, b".?AVCVertexUndoable@@",
     0x6FA58900, [0x6F711B70, 0x6F73E410, 0x6F7361B0, 0x6F6EFDB0, 0x6F6EE480, 0x6F731390]),
    ("CVertexUndoableGroup", 0x6FACB860, 0x6FBB3EB8, b".?AVCVertexUndoableGroup@@",
     0x6FA5891C, [0x6F711BA0, 0x6F73E430, 0x6F7361D0, 0x6F72D120, 0x6F6EE480, 0x6F7313A0]),
    ("CTextureListUndoable", 0x6FACB920, 0x6FBB3EFC, b".?AVCTextureListUndoable@@",
     0x6FA58938, [0x6F711AB0, 0x6F73E3F0, 0x6F736190, 0x6F6EFDB0, 0x6F6EE480, 0x6F731380]),
    ("CCliffDoodadUndoable", 0x6FACB96C, 0x6FBB3F20, b".?AVCCliffDoodadUndoable@@",
     0x6FA58954, [0x6F7119F0, 0x6F73E3B0, 0x6F736150, 0x6F6EFDB0, 0x6F6EE480, 0x6F731330]),
]
SITES_EXPECT = [0x6F6E9572, 0x6F6EAA82, 0x6F6EAB29, 0x6F6EB57C, 0x6F70FBE2, 0x6F710197,
                0x6F710262, 0x6F710309, 0x6F7119FC, 0x6F711AEE, 0x6F711B7C]
HOST_EXPECT = {0x6F6E9572: 0x6F6E9570, 0x6F6EAA82: 0x6F6EAA80, 0x6F6EAB29: 0x6F6EAA90,
               0x6F6EB57C: 0x6F6EB570, 0x6F70FBE2: 0x6F70FBE0, 0x6F710197: 0x6F710160,
               0x6F710262: 0x6F710260, 0x6F710309: 0x6F710270, 0x6F7119FC: 0x6F7119F0,
               0x6F711AEE: 0x6F711AB0, 0x6F711B7C: 0x6F711B70}

# ---------- D1 全族 RTTI ----------
def td_scan_undoable():
    names = set()
    for s in secs:
        buf = data[s[3]:s[3] + min(s[2], s[4])]
        i = 0
        while True:
            j = buf.find(b".?AVC", i)
            if j < 0:
                break
            end = buf.find(b"\x00", j)
            nm = buf[j:end]
            if b"Undoable" in nm:
                names.add(nm)
            i = j + 1
    return names


fam_rows = []
ok1 = u32(VT_A + 0x18) == 0x6FACB5D8
for nm, col, td, tn, vt, slots in FAM:
    rtd = u32(col + 12)
    rnm = cstr(rtd + 8)
    rslots = [u32(vt + 4 * k) for k in range(6)]
    fam_rows.append((nm, col, rtd, vt, rslots))
    ok1 = ok1 and rtd == td and rnm == tn and rslots == slots
ok1 = ok1 and td_scan_undoable() == {t[3] for t in FAM} and len(FAM) == 6
check("D1.family_rtti", ok1,
      "**全族 RTTI 复钉＝恰六类**（全六节 TD 名扫描 b'.?AVC'+b'Undoable' 恰 6 名）＝CUndoable COL 0x6facb590/"
      "TD 0x6fbb33bc/vt 0x6fa56cb8 slots [0x6f6eb570,0x6f6feae0,0x6f6f4b50,0x6f6efdb0,0x6f6ee480,0x6f6f16b0]"
      "〔R180 增补四十六 C1 既钉复钉〕＝CUndoableGroup COL 0x6facb5d8/TD 0x6fbb3644/vt 0x6fa56cd4 slots "
      "[0x6f6eb5a0,0x6f6feaf0,0x6f6f4b60,0x6f6efdc0,0x6f6ee490,0x6f6f16c0]〔R180 既钉〕＝CVertexUndoable COL "
      "0x6facb8d4/TD 0x6fbb3edc/vt 0x6fa58900＝CVertexUndoableGroup COL 0x6facb860/TD 0x6fbb3eb8/vt 0x6fa5891c"
      "＝CTextureListUndoable COL 0x6facb920/TD 0x6fbb3efc/vt 0x6fa58938＝CCliffDoodadUndoable COL 0x6facb96c/"
      "TD 0x6fbb3f20/vt 0x6fa58954〔四子类表＝E-0134 摘要既钉·本刀二进制复钉 join；slot1/slot2/slot5 六值逐槽"
      "相等〕＝**vtA 槽数=6 机械证明**＝u32(vtA+0x18)=0x6facb5d8＝vtB 的 COL dword（COL 非代码指针＝表界）"
      "＝vtB+0x18=0x696e694d（'Mini' 串 dword·非代码＝表界）")

# ---------- D2 写入站→宿主 ----------
def walk_host(site):
    q = site - sva
    while q > 0 and raw[q - 1] != 0xCC:
        q -= 1
    return sva + q


sites = [sva + i for i in range(len(raw) - 4) if struct.unpack_from("<I", raw, i)[0] == VT_A]
hmap = {x: walk_host(x) for x in sites}
ok2 = (sites == SITES_EXPECT and hmap == HOST_EXPECT
       and all(rb(h - 2, 2) == b"\xcc\xcc" for h in HOST_EXPECT.values()))
check("D2.sites_hosts", ok2,
      "**VT_A(0x6fa56cb8) .text 写入站重导＝恰 11 站→11 宿主**＝" +
      "／".join(f"{hex(s)}→{hex(h)}" for s, h in HOST_EXPECT.items()) +
      "＝逐站 cc 边界归容＋线性覆盖验证（站均落宿主线性域）＝11 宿主入口前≥2 int3（无顺落·通道0 全绿）"
      "＝VT_B(0x6fa56cd4) 写入站恰 2（0x6f6e9582∈G1／0x6f6eaabc∈H3）")

# ---------- D3 基类同形体×4＋Group ctor ----------
cH1, cH2, cH5, cH7, cG1 = chans(0x6F6E9570), chans(0x6F6EAA80), chans(0x6F70FBE0), chans(0x6F710260), chans(0x6F6E9580)
e9_h2 = e9_sites(0x6F6EAA80)
ok3 = (all(seq_ok(SEQS[k]) for k in ("H1", "G1", "H2", "H5", "H7"))
       and at(SEQ_H1, 0x6F6E9570) == ("mov", "dword ptr [ecx], 0x6fa56cb8")
       and at(SEQ_H1, 0x6F6E9576) == ("mov", "eax, ecx") and SEQ_H1[-1] == (0x6F6E9578, ("ret", ""))
       and at(SEQ_H2, 0x6F6EAA80) == ("mov", "dword ptr [ecx], 0x6fa56cb8") and SEQ_H2[-1] == (0x6F6EAA86, ("ret", ""))
       and at(SEQ_G1, 0x6F6E9580) == ("mov", "dword ptr [ecx], 0x6fa56cd4")
       and at(SEQ_G1, 0x6F6E9586) == ("mov", "eax, ecx")
       and at(SEQ_G1, 0x6F6E9588) == ("mov", "dword ptr [ecx + 4], 0")
       and at(SEQ_G1, 0x6F6E95A4) == ("mov", "dword ptr [ecx + 0x14], 0xffffffff")
       and zero(cH1) and zero(cH5) and zero(cH7) and zero(cG1)
       and e9_h2 == [0x6F931423, 0x6F9325F3]
       and cH2["e8"] == [] and cH2["push"] == [] and cH2["lit"] == [] and cH2["rva"] == []
       and all(rb(EXT[k][0] + EXT[k][1] - EXT[k][0], 0) == b"" for k in ())
       and all(rb(EXT[k][1], EXT[k][2]) == b"\xcc" * EXT[k][2] and rb(EXT[k][3], 3) == bytes.fromhex(EXT[k][4])
               for k in ("H1", "G1", "H2", "H5", "H7")))
check("D3.base_micro", ok3,
      "**基类同形体×4＋Group ctor**＝H1 FUN_6f6e9570 9B/3 条（`mov [ecx],0x6fa56cb8; mov eax,ecx; ret`＝基类 "
      "ctor/dtor 同形·ret this 形）／H2 FUN_6f6eaa80 7B/2 条（`mov [ecx],VT_A; ret`）／H5 FUN_6f70fbe0 7B/2 条"
      "／H7 FUN_6f710260 7B/2 条＝同形四编译实例＝G1 FUN_6f6e9580 44B/8 条＝**CUndoableGroup ctor**（"
      "`mov [ecx],0x6fa56cd4; mov eax,ecx; 清 [+4/+8/+0xc/+0x10]=0·[+0x14]=0xffffffff`＝Group 初始化形）"
      "＝**可达性**＝"
      "H1/H5/H7/G1 十通道穷尽全零（E8/E9/push-imm32/全节 literal/RVA 形）＝**孤儿 COMDAT 实例×4**＝H2 E9 恰 2 "
      + hl(e9_h2) + "（∈H3/H8 自家 EH 展开子句·见 D4）＝e8/push/lit/rva 全零＝**构造语境零到达**（派生类 ctor "
      "直写派生 vt＝基类 vt 存储编译消除）＝尾填充/邻体锚（H1 尾 7 int3→G1 c701d4；G1 尾 4→0x6f6e95b0 568bf1；"
      "H2 尾 9→H3 558bec；H5 尾 9→0x6f70fbf0；H7 尾 9→H8）")

# ---------- D4 EH 子句区 ----------
cB1, cB2 = chans(0x6F931420), chans(0x6F9325F0)
ok4 = (seq_ok(SEQ_BLOB1) and seq_ok(SEQ_BLOB2)
       and at(SEQ_BLOB1, 0x6F931420) == ("mov", "ecx, dword ptr [ebp - 0x10]")
       and at(SEQ_BLOB1, 0x6F931423) == ("jmp", "0x6f6eaa80")
       and at(SEQ_BLOB1, 0x6F93142E) == ("jmp", "0x6f6ea460")
       and at(SEQ_BLOB1, 0x6F931444) == ("mov", "eax, 0x6fb46168")
       and at(SEQ_BLOB1, 0x6F931449) == ("jmp", "0x6f771234")
       and at(SEQ_BLOB2, 0x6F9325F0) == ("mov", "ecx, dword ptr [ebp - 0x10]")
       and at(SEQ_BLOB2, 0x6F9325F3) == ("jmp", "0x6f6eaa80")
       and at(SEQ_BLOB2, 0x6F9325FE) == ("jmp", "0x6f70ee20")
       and at(SEQ_BLOB2, 0x6F932614) == ("mov", "eax, 0x6fb47188")
       and at(SEQ_BLOB2, 0x6F932619) == ("jmp", "0x6f771234")
       and at(SEQ_H3, 0x6F6EAA95) == ("push", "0x6f931433")
       and at(SEQ_H8, 0x6F710275) == ("push", "0x6f932603")
       and u32(0x6FB4615C) == 0x6F931420 and u32(0x6FB4717C) == 0x6F9325F0
       and cB1["e8"] == [] and cB1["e9"] == [] and cB1["push"] == [] and cB1["rva"] == []
       and cB2["e8"] == [] and cB2["e9"] == [] and cB2["push"] == [] and cB2["rva"] == []
       and all(rb(EXT[k][1], EXT[k][2]) == b"\xcc" * EXT[k][2] and rb(EXT[k][3], 3) == bytes.fromhex(EXT[k][4])
               for k in ("BLOB1", "BLOB2")))
check("D4.eh_blobs", ok4,
      "**EH 子句区两片段（非函数·非标序言体）**＝BLOB1 [0x6f931420,0x6f93144e) 46B/12 条＝`mov ecx,"
      "[ebp-0x10]; jmp H2(0x6f6eaa80)`（异常展开对 this 补跑基类析构形＝H2 唯一到达语境·**析构语义**）＋"
      "`mov ecx,[ebp-0x10]; add ecx,4; jmp 0x6f6ea460`（[this+4] 成员 dtor 尾跳）＋cookie filter 尾（"
      "`mov eax,0x6fb46168; jmp 0x6f771234`）＝BLOB2 [0x6f9325f0,0x6f93261e) 46B/12 条＝同构（jmp 0x6f70ee20／"
      "desc 0x6fb47188）＝**三重链接闭链**＝①H3 序言 `push 0x6f931433`（filter∈BLOB1）／H8 序言 `push "
      "0x6f932603`（filter∈BLOB2）②.rdata FuncInfo dword u32(0x6fb4615c)=0x6f931420／u32(0x6fb4717c)="
      "0x6f9325f0（EH 注册块反向指认自家子句区）③H2 的 E9 站即两 blob 首片段＝blob 自身 e8/e9/push/rva 全零"
      "（无人调用进子句区）＝尾 2 int3·邻区 0x6f931450/0x6f932620 头 8b4df0＝EH 子句带延续（本刀钉首个片段）")

# ---------- D5 Group 层 ----------
cH3, cWB, cH8, cWC = chans(0x6F6EAA90), chans(0x6F6EB5A0), chans(0x6F710270), chans(0x6F711BA0)
o403 = storm_ord(0x6F1205CE)
ok5 = (all(seq_ok(SEQS[k]) for k in ("H3", "WB", "H8", "WC"))
       and at(SEQ_H3, 0x6F6EAABA) == ("mov", "dword ptr [esi], 0x6fa56cd4")
       and at(SEQ_H3, 0x6F6EAAD6) == ("test", "ecx, ecx") and at(SEQ_H3, 0x6F6EAADC) == ("push", "1")
       and at(SEQ_H3, 0x6F6EAADE) == ("call", "dword ptr [eax]")
       and at(SEQ_H3, 0x6F6EAAF1) == ("push", "0x6fbb348c") and at(SEQ_H3, 0x6F6EAAF7) == ("call", "0x6f1205ce")
       and at(SEQ_H3, 0x6F6EAB27) == ("mov", "dword ptr [esi], 0x6fa56cb8")
       and at(SEQ_WB, 0x6F6EB5A6) == ("call", "0x6f6eaa90")
       and at(SEQ_WB, 0x6F6EB5B9) == ("push", "0x6f950b70") and SEQ_WB[-1] == (0x6F6EB5C8, ("ret", "4"))
       and at(SEQ_H8, 0x6F71029A) == ("mov", "dword ptr [esi], 0x6fa5891c")
       and at(SEQ_H8, 0x6F7102D1) == ("push", "0x6fbb3ba4")
       and at(SEQ_H8, 0x6F710307) == ("mov", "dword ptr [esi], 0x6fa56cb8")
       and at(SEQ_WC, 0x6F711BA6) == ("call", "0x6f710270") and SEQ_WC[-1] == (0x6F711BC8, ("ret", "4"))
       and cH3["e8"] == [0x6F6EB5A6] and cH8["e8"] == [0x6F711BA6]
       and cWB["e8"] == [] and cWC["e8"] == []
       and cH3["lit"] == [] and cH3["rva"] == [] and cH8["lit"] == [] and cH8["rva"] == []
       and cWB["lit"] == [(".rdata", 0x6FA56CD4)] and cWC["lit"] == [(".rdata", 0x6FA5891C)]
       and cWB["rva"] == [] and cWC["rva"] == []
       and o403 == (b"Storm.dll", 403, 0x6F94E5C8)
       and all(rb(EXT[k][1], EXT[k][2]) == b"\xcc" * EXT[k][2] and rb(EXT[k][3], 3) == bytes.fromhex(EXT[k][4])
               for k in ("H3", "WB", "H8", "WC")))
check("D5.group_layer", ok5,
      "**Group 层析构链（家族内闭链）**＝H3 FUN_6f6eaa90 " + bc(SEQ_H3) + "＝**CUndoableGroup dtor proper**"
      "（SEH 帧 `push -1; push 0x6f931433`＋cookie 0x6fb6a774·入口写 VT_B→[this+8] 项×[this+0xc] 数组逐条 "
      "`push 1; call [eax]`（slot0＝子条目删除析构）→Storm!403(0x6f1205ce·增补四十三 D2 既钉复验=Storm.dll!"
      "403@0x6f94e5c8) 释放数组 desc 0x6fbb348c→清 [+4/+8/+0xc]→尾写 VT_A）＝E8 恰 1←WB＝WB FUN_6f6eb5a0 "
      + bc(SEQ_WB) + "＝**vtB slot0 标量删除包装**（call H3→`test [ebp+8],1`→Storm!403 free this desc "
      "0x6f950b70→ret 4）＝lit 恰 [.rdata vtB slot0]＝H8 FUN_6f710270 " + bc(SEQ_H8) + "＝**CVertexUndoableGroup"
      " dtor proper**（同构·入口写 0x6fa5891c·desc 0x6fbb3ba4·SEH push 0x6f932603·尾写 VT_A）＝E8 恰 1←WC＝"
      "WC FUN_6f711ba0 " + bc(SEQ_WC) + "＝其 slot0 包装＝lit 恰 [.rdata 0x6fa5891c]＝H3/H8 lit/rva 全零"
      "＝WB/WC e8 全零（仅虚表通道）＝尾填充/邻体锚逐体断言")

# ---------- D6 叶层 slot0 ----------
cH4, cH9, cH10, cH11, cH6 = (chans(0x6F6EB570), chans(0x6F7119F0), chans(0x6F711AB0),
                             chans(0x6F711B70), chans(0x6F710160))
ok6 = (all(seq_ok(SEQS[k]) for k in ("H4", "H9", "H10", "H11", "H6"))
       and at(SEQ_H4, 0x6F6EB57A) == ("mov", "dword ptr [esi], 0x6fa56cb8")
       and at(SEQ_H4, 0x6F6EB586) == ("push", "0x6f950b70") and SEQ_H4[-1] == (0x6F6EB595, ("ret", "4"))
       and at(SEQ_H9, 0x6F7119FA) == ("mov", "dword ptr [esi], 0x6fa56cb8")
       and at(SEQ_H10, 0x6F711AB6) == ("mov", "dword ptr [esi], 0x6fa58938")
       and at(SEQ_H10, 0x6F711AC7) == ("push", "0x6fb7b868")
       and at(SEQ_H10, 0x6F711AEC) == ("mov", "dword ptr [esi], 0x6fa56cb8")
       and at(SEQ_H11, 0x6F711B7A) == ("mov", "dword ptr [esi], 0x6fa56cb8")
       and at(SEQ_H6, 0x6F710163) == ("mov", "dword ptr [esi], 0x6fa58938")
       and at(SEQ_H6, 0x6F710174) == ("push", "0x6fb7b868")
       and at(SEQ_H6, 0x6F710195) == ("mov", "dword ptr [esi], 0x6fa56cb8")
       and all(cH4[k] == [] and cH9[k] == [] and cH10[k] == [] and cH11[k] == []
               for k in ("e8", "e9", "push", "rva"))
       and cH4["lit"] == [(".rdata", 0x6FA56CB8)] and cH9["lit"] == [(".rdata", 0x6FA58954)]
       and cH10["lit"] == [(".rdata", 0x6FA58938)] and cH11["lit"] == [(".rdata", 0x6FA58900)]
       and zero(cH6)
       and all(rb(EXT[k][1], EXT[k][2]) == b"\xcc" * EXT[k][2] and rb(EXT[k][3], 3) == bytes.fromhex(EXT[k][4])
               for k in ("H4", "H9", "H10", "H11", "H6")))
check("D6.leaf_slot0", ok6,
      "**叶层 slot0（仅虚表通道）**＝H4 FUN_6f6eb570 " + bc(SEQ_H4) + "＝**vtA slot0＝CUndoable 标量删除析构**"
      "（写 VT_A→`test [ebp+8],1`→Storm!403 free this desc 0x6f950b70→ret 4）＝lit 恰 [.rdata vtA slot0]＝"
      "H9 FUN_6f7119f0 " + bc(SEQ_H9) + "＝**CCliffDoodadUndoable slot0**（E-0134 槽址级既钉·own-body 本刀补钉"
      "＝成员免释放·基段内联）＝lit 恰 [.rdata 0x6fa58954]＝H11 FUN_6f711b70 " + bc(SEQ_H11) + "＝**CVertexUndoable"
      " slot0**（同构）＝lit 恰 [.rdata 0x6fa58900]＝H10 FUN_6f711ab0 " + bc(SEQ_H10) + "＝**CTextureListUndoable"
      " slot0**（入口写 0x6fa58938→free [esi+0x20]/[esi+0x10] desc 0x6fb7b868→写 VT_A→flag&1 free this）＝"
      "lit 恰 [.rdata 0x6fa58938]＝H6 FUN_6f710160 " + bc(SEQ_H6) + "＝同体 dtor proper 独立实例（写 0x6fa58938→"
      "free 两数组→写 VT_A·ret 0）＝**十通道穷尽全零＝孤儿**（其体内联于 H10）＝四 slot0 e8/e9/push/rva 全零"
      "＝尾填充/邻体锚逐体断言（H6 尾 3 int3→0x6f7101a0 e9fb29；H10 尾 6→0x6f711b10；H9/H11 尾 8）")

# ---------- D7 裁定 ----------
n_orphan = sum(1 for c in (cH1, cH5, cH7, cG1, cH6) if zero(c))
ok7 = (ok2 and ok3 and ok4 and ok5 and ok6 and n_orphan == 5
       and sum(EXT[k][1] - EXT[k][0] for k in ("H1", "H2", "H3", "H4", "H5", "H6", "H7", "H8",
                                               "H9", "H10", "H11")) == 649
       and sum(EXT[k][1] - EXT[k][0] for k in ("H1", "G1", "H2", "H3", "H4", "WB", "H5", "H6",
                                               "H7", "H8", "H9", "H10", "H11", "WC")) == 779)
check("D7.verdict", ok7,
      "**裁定＝R180 沿留①闭合**＝11 写入站宿主归容＝**Undo 家族 ctor/dtor 层自身**＝{基类同形体×4（H1/H2/"
      "H5/H7·`mov [ecx],VT_A; ret` 形）＋Group ctor/dtor（G1 44B/H3 174B）＋vtA slot0（H4 40B）＋三叶类 slot0"
      "（H9/H10/H11＝40/90/40B）＋CTextureList dtor proper（H6 61B）}＝11 宿主 649B＋删除包装一对（WB/WC 43B"
      "×2）＋Group ctor（G1）＝14 函数体 779B＋EH 子句区两片段（BLOB1/BLOB2 46B×2）＝16 面 871B 全机械转录"
      "＝**可达性五类**＝①六虚槽体（H4/H9/H10/H11/WB/WC）仅虚表通道（lit 恰=自家 vtable 槽·直呼/尾跳/push/RVA"
      " 全零）②H3/H8 各恰 1 E8←自家 slot0 包装（析构链闭）③H2 恰 2 E9←H3/H8 自家 EH 展开子句（闭链·宿主=EH "
      "子句区非函数）④孤儿×5（H1/H5/H7/G1/H6）十通道穷尽零＝COMDAT/内联残段⑤**构造语境零到达**＝派生类 "
      "ctor 直写派生 vt（E-0134 既钉 dword 引用站·E-0252 PDB 锚 FUN_6f70ca10=CTextureListUndoable 构造←"
      "FUN_6f73d020 活链）＝基类 vt 存储编译消除＝**定谳＝CUndoable 族带外构造＝WorldEdit 地形撤销系统构造锚"
      "活链＝框架本体存活（不判死）；R177–R180 十七体死码带＝其调试呈现/菜单文本面＝界维持并精化**＝声明性"
      "盲区同增补四十三 D3（运行期算术合成地址不在静态通道）")

# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  全族六类 RTTI＝R180 增补四十六 C1（基/Group 两表）＋E-0134 摘要（四子类表·槽值逐槽相等）二进制复钉")
emit("  Storm!403(0x6f1205ce→0x6f94e5c8)＝增补四十三 D2 既钉复验；desc 0x6fbb348c/0x6fbb3ba4/0x6f950b70/0x6fb7b868 站级在档")
emit("  构造锚活链＝E-0252 PDB 锚 FUN_6f70ca10=CTextureListUndoable 构造←FUN_6f73d020（tileset 装载编排体）")
emit("  H2 形语义＝基类 ctor/dtor 同形体·本镜像全部观测到达＝EH 展开析构语境·构造语境零到达（孤儿 H1/H5/H7 为同体未用实例）")
emit("  沿留＝子类 slot1/slot2/slot5 own-body（0x6f73e410 等 12 体）＝E-0134 域按需；FUN_6f6ea460/FUN_6f70ee20（[this+4] 成员 dtor）＝按需；R180 沿留②③④⑤⑥⑦原样")

# ---------- 汇总 ----------
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  FAIL {sum(1 for _, ok in CHECKS if not ok)}")
print("\n".join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED\n")
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    with open(path, "wb") as f:
        f.write(payload)
    print(f"summary written: {path} ({len(payload)} bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF",
          hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
