# -*- coding: utf-8 -*-
"""RENDER-DTOR-EV 探针（render worldrender 线·R185 沿留③＋④）：FUN_6f6eab40 own-body 全形
（H3 邻体姊妹 dtor·EH 新片三重链接复验·十通道全零孤儿死码）＋FUN_6f7020d0/FUN_6f6fe6d0 own-body
站级全形（配置键查值原语／纹理路径解析装载原语·广域活 callee·caller 谱 34＋61 站宿主归容）。

用法：
  python -I evidence/parsers/probe_render_dtor_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_dtor_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_dtor_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝三体 own-body 全库零在档〔e0300 增补四十六..五十一 extent/站级 token·E-0252 L59/L72
语义既档·e0321 配置单例·e0147 CStatus·e0340 FUN_6f6d82c0·e0017 FUN_6f18afb0＝空洞＝本刀补钉。
语义面不重证：FUN_6f6fe6d0 旗公式/后缀表/显存记账＝E-0252 既档引用；FUN_6f7020d0 键值族＝E-0281
定谳F/ E-0026 链 join。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或
attach、零运行期探针、零视觉判读、零 unicorn/执行台；只读盘面 Game.dll。DLGHOST 窗 R186 已落库面
（FUN_6f6da700 own-body）只录站级归属互证零转录。）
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-dtor-ev.txt")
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


def u32(va):
    return struct.unpack_from("<I", rb(va, 4), 0)[0]


def cstr(va, n=64):
    return rb(va, n).split(b"\x00")[0]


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
    return sorted(sva + i for i in range(len(raw) - 5) if raw[i] == op
                  and sva + i + 5 + struct.unpack_from("<i", raw, i + 1)[0] == target)


def chans(t):
    e8 = rel_sites(t, 0xE8)
    e9 = rel_sites(t, 0xE9)
    push = [sva + i for i in range(len(raw) - 5) if raw[i] == 0x68
            and struct.unpack_from("<I", raw, i + 1)[0] == t]
    lit, rva = [], []
    tb, rbv = struct.pack("<I", t), struct.pack("<I", t - base)
    for s in secs:
        if s[0] == ".reloc":
            continue  # 重定位表＝结构化 RVA 列表非引用（增补五十方法坑④）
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
    return {"e8": e8, "e9": e9, "push": push, "lit": lit, "rva": rva}


def lin_cover(st, site):
    va = st
    while va - sva < len(raw) and raw[va - sva] != 0xCC:
        x = next(md.disasm(rb(va, 16), va, 1), None)
        if x is None:
            return False
        if x.address <= site < x.address + x.size:
            return True
        va += x.size
    return False


def cc_host(site):
    q = site - sva
    while q > 0 and raw[q - 1] != 0xCC:
        q -= 1
    st = sva + q
    return st if lin_cover(st, site) else None


def anchor_host(site):
    q = site - sva
    while q > 3:
        if raw[q] == 0xEC and raw[q - 1] == 0x8B and raw[q - 2] == 0x55 and raw[q - 3] == 0xCC:
            st = sva + q - 2
            if lin_cover(st, site):
                return st
        q -= 1
    return None


def host_of(site):
    return cc_host(site) if cc_host(site) is not None else anchor_host(site)


# ---- machine-generated SEQ tables (do not hand-edit) ----
SEQ_AB40 = [
    (0x6f6eab40, ('push', 'ebp')),
    (0x6f6eab41, ('mov', 'ebp, esp')),
    (0x6f6eab43, ('push', '-1')),
    (0x6f6eab45, ('push', '0x6f93145b')),
    (0x6f6eab4a, ('mov', 'eax, dword ptr fs:[0]')),
    (0x6f6eab50, ('push', 'eax')),
    (0x6f6eab51, ('push', 'ecx')),
    (0x6f6eab52, ('push', 'esi')),
    (0x6f6eab53, ('mov', 'eax, dword ptr [0x6fb6a774]')),
    (0x6f6eab58, ('xor', 'eax, ebp')),
    (0x6f6eab5a, ('push', 'eax')),
    (0x6f6eab5b, ('lea', 'eax, [ebp - 0xc]')),
    (0x6f6eab5e, ('mov', 'dword ptr fs:[0], eax')),
    (0x6f6eab64, ('mov', 'esi, ecx')),
    (0x6f6eab66, ('mov', 'dword ptr [ebp - 0x10], esi')),
    (0x6f6eab69, ('mov', 'dword ptr [ebp - 4], 0')),
    (0x6f6eab70, ('call', '0x6f6ecba0')),
    (0x6f6eab75, ('mov', 'eax, dword ptr [esi + 0x14]')),
    (0x6f6eab78, ('test', 'eax, eax')),
    (0x6f6eab7a, ('je', '0x6f6eab8b')),
    (0x6f6eab7c, ('push', '0')),
    (0x6f6eab7e, ('push', '-2')),
    (0x6f6eab80, ('push', '0x6fbb348c')),
    (0x6f6eab85, ('push', 'eax')),
    (0x6f6eab86, ('call', '0x6f1205ce')),
    (0x6f6eab8b, ('mov', 'dword ptr [esi + 0xc], 0')),
    (0x6f6eab92, ('mov', 'dword ptr [esi + 0x10], 0')),
    (0x6f6eab99, ('mov', 'dword ptr [esi + 0x14], 0')),
    (0x6f6eaba0, ('mov', 'eax, dword ptr [esi + 0x14]')),
    (0x6f6eaba3, ('test', 'eax, eax')),
    (0x6f6eaba5, ('je', '0x6f6eabb6')),
    (0x6f6eaba7, ('push', '0')),
    (0x6f6eaba9, ('push', '-2')),
    (0x6f6eabab, ('push', '0x6fbb348c')),
    (0x6f6eabb0, ('push', 'eax')),
    (0x6f6eabb1, ('call', '0x6f1205ce')),
    (0x6f6eabb6, ('mov', 'ecx, dword ptr [ebp - 0xc]')),
    (0x6f6eabb9, ('mov', 'dword ptr fs:[0], ecx')),
    (0x6f6eabc0, ('pop', 'ecx')),
    (0x6f6eabc1, ('pop', 'esi')),
    (0x6f6eabc2, ('mov', 'esp, ebp')),
    (0x6f6eabc4, ('pop', 'ebp')),
    (0x6f6eabc5, ('ret', '')),
]

SEQ_CBA0 = [
    (0x6f6ecba0, ('push', 'esi')),
    (0x6f6ecba1, ('push', 'edi')),
    (0x6f6ecba2, ('mov', 'edi, ecx')),
    (0x6f6ecba4, ('xor', 'esi, esi')),
    (0x6f6ecba6, ('cmp', 'dword ptr [edi + 4], esi')),
    (0x6f6ecba9, ('jbe', '0x6f6ecbe1')),
    (0x6f6ecbab, ('jmp', '0x6f6ecbb0')),
    (0x6f6ecbad, ('lea', 'ecx, [ecx]')),
    (0x6f6ecbb0, ('mov', 'eax, dword ptr [edi + 0x14]')),
    (0x6f6ecbb3, ('mov', 'ecx, dword ptr [eax + esi*4]')),
    (0x6f6ecbb6, ('test', 'ecx, ecx')),
    (0x6f6ecbb8, ('je', '0x6f6ecbca')),
    (0x6f6ecbba, ('mov', 'eax, dword ptr [ecx]')),
    (0x6f6ecbbc, ('push', '1')),
    (0x6f6ecbbe, ('call', 'dword ptr [eax]')),
    (0x6f6ecbc0, ('mov', 'eax, dword ptr [edi + 0x14]')),
    (0x6f6ecbc3, ('mov', 'dword ptr [eax + esi*4], 0')),
    (0x6f6ecbca, ('inc', 'esi')),
    (0x6f6ecbcb, ('cmp', 'esi, dword ptr [edi + 4]')),
    (0x6f6ecbce, ('jb', '0x6f6ecbb0')),
    (0x6f6ecbd0, ('mov', 'dword ptr [edi + 4], 0')),
    (0x6f6ecbd7, ('mov', 'dword ptr [edi + 8], 0xffffffff')),
    (0x6f6ecbde, ('pop', 'edi')),
    (0x6f6ecbdf, ('pop', 'esi')),
    (0x6f6ecbe0, ('ret', '')),
    (0x6f6ecbe1, ('mov', 'dword ptr [edi + 4], esi')),
    (0x6f6ecbe4, ('mov', 'dword ptr [edi + 8], 0xffffffff')),
    (0x6f6ecbeb, ('pop', 'edi')),
    (0x6f6ecbec, ('pop', 'esi')),
    (0x6f6ecbed, ('ret', '')),
]

SEQ_D20 = [
    (0x6f7020d0, ('push', 'ebp')),
    (0x6f7020d1, ('mov', 'ebp, esp')),
    (0x6f7020d3, ('push', 'ebx')),
    (0x6f7020d4, ('push', 'dword ptr [ebp + 0x10]')),
    (0x6f7020d7, ('push', 'dword ptr [ebp + 0xc]')),
    (0x6f7020da, ('push', 'dword ptr [ebp + 8]')),
    (0x6f7020dd, ('push', 'edx')),
    (0x6f7020de, ('mov', 'edx, ecx')),
    (0x6f7020e0, ('mov', 'ecx, dword ptr [0x6fbed44c]')),
    (0x6f7020e6, ('call', '0x6f18afb0')),
    (0x6f7020eb, ('mov', 'ebx, eax')),
    (0x6f7020ed, ('test', 'ebx, ebx')),
    (0x6f7020ef, ('jne', '0x6f7020f6')),
    (0x6f7020f1, ('pop', 'ebx')),
    (0x6f7020f2, ('pop', 'ebp')),
    (0x6f7020f3, ('ret', '0xc')),
    (0x6f7020f6, ('mov', 'edx, dword ptr [ebp + 0xc]')),
    (0x6f7020f9, ('mov', 'ecx, dword ptr [ebp + 8]')),
    (0x6f7020fc, ('call', '0x6f7002c0')),
    (0x6f702101, ('mov', 'eax, ebx')),
    (0x6f702103, ('pop', 'ebx')),
    (0x6f702104, ('pop', 'ebp')),
    (0x6f702105, ('ret', '0xc')),
]

SEQ_E6D0 = [
    (0x6f6fe6d0, ('push', 'ebp')),
    (0x6f6fe6d1, ('mov', 'ebp, esp')),
    (0x6f6fe6d3, ('push', '-1')),
    (0x6f6fe6d5, ('push', '0x6f9318bb')),
    (0x6f6fe6da, ('mov', 'eax, dword ptr fs:[0]')),
    (0x6f6fe6e0, ('push', 'eax')),
    (0x6f6fe6e1, ('sub', 'esp, 0x128')),
    (0x6f6fe6e7, ('mov', 'eax, dword ptr [0x6fb6a774]')),
    (0x6f6fe6ec, ('xor', 'eax, ebp')),
    (0x6f6fe6ee, ('mov', 'dword ptr [ebp - 0x10], eax')),
    (0x6f6fe6f1, ('push', 'ebx')),
    (0x6f6fe6f2, ('push', 'esi')),
    (0x6f6fe6f3, ('push', 'edi')),
    (0x6f6fe6f4, ('push', 'eax')),
    (0x6f6fe6f5, ('lea', 'eax, [ebp - 0xc]')),
    (0x6f6fe6f8, ('mov', 'dword ptr fs:[0], eax')),
    (0x6f6fe6fe, ('mov', 'edi, edx')),
    (0x6f6fe700, ('mov', 'esi, ecx')),
    (0x6f6fe702, ('mov', 'eax, dword ptr [ebp + 0xc]')),
    (0x6f6fe705, ('mov', 'ebx, dword ptr [ebp + 8]')),
    (0x6f6fe708, ('mov', 'dword ptr [ebp - 0x11c], ebx')),
    (0x6f6fe70e, ('mov', 'dword ptr [ebp - 0x134], eax')),
    (0x6f6fe714, ('call', '0x6f7039a0')),
    (0x6f6fe719, ('mov', 'dword ptr [ebp - 0x118], eax')),
    (0x6f6fe71f, ('lea', 'eax, [ebp - 0x124]')),
    (0x6f6fe725, ('mov', 'ecx, eax')),
    (0x6f6fe727, ('mov', 'dword ptr [ebp - 0x12c], 0x6f951944')),
    (0x6f6fe731, ('not', 'ecx')),
    (0x6f6fe733, ('mov', 'dword ptr [ebp - 0x128], 0')),
    (0x6f6fe73d, ('mov', 'dword ptr [ebp - 0x124], eax')),
    (0x6f6fe743, ('mov', 'dword ptr [ebp - 0x120], ecx')),
    (0x6f6fe749, ('push', '0x7fffffff')),
    (0x6f6fe74e, ('push', 'esi')),
    (0x6f6fe74f, ('lea', 'eax, [ebp - 0x114]')),
    (0x6f6fe755, ('mov', 'dword ptr [ebp - 4], 0')),
    (0x6f6fe75c, ('push', 'eax')),
    (0x6f6fe75d, ('call', '0x6f120634')),
    (0x6f6fe762, ('lea', 'eax, [ebp - 0x114]')),
    (0x6f6fe768, ('push', 'eax')),
    (0x6f6fe769, ('call', '0x6f1206e2')),
    (0x6f6fe76e, ('dec', 'eax')),
    (0x6f6fe76f, ('js', '0x6f6fe78f')),
    (0x6f6fe771, ('mov', 'cl, byte ptr [ebp + eax - 0x114]')),
    (0x6f6fe778, ('cmp', 'cl, 0x2e')),
    (0x6f6fe77b, ('je', '0x6f6fe787')),
    (0x6f6fe77d, ('cmp', 'cl, 0x5c')),
    (0x6f6fe780, ('je', '0x6f6fe78f')),
    (0x6f6fe782, ('dec', 'eax')),
    (0x6f6fe783, ('jns', '0x6f6fe771')),
    (0x6f6fe785, ('jmp', '0x6f6fe78f')),
    (0x6f6fe787, ('mov', 'byte ptr [ebp + eax - 0x114], 0')),
    (0x6f6fe78f, ('lea', 'eax, [ebp - 0x114]')),
    (0x6f6fe795, ('push', 'eax')),
    (0x6f6fe796, ('call', '0x6f1206e2')),
    (0x6f6fe79b, ('mov', 'esi, dword ptr [ebp - 0x118]')),
    (0x6f6fe7a1, ('and', 'esi, 0xffffffce')),
    (0x6f6fe7a4, ('or', 'esi, 0xe')),
    (0x6f6fe7a7, ('test', 'edi, edi')),
    (0x6f6fe7a9, ('je', '0x6f6fe7ad')),
    (0x6f6fe7ab, ('mov', 'esi, dword ptr [edi]')),
    (0x6f6fe7ad, ('lea', 'edi, [ebp - 0x114]')),
    (0x6f6fe7b3, ('add', 'eax, edi')),
    (0x6f6fe7b5, ('mov', 'edi, 0x6fa53854')),
    (0x6f6fe7ba, ('mov', 'dword ptr [ebp - 0x130], eax')),
    (0x6f6fe7c0, ('push', '0x7fffffff')),
    (0x6f6fe7c5, ('push', 'edi')),
    (0x6f6fe7c6, ('push', 'eax')),
    (0x6f6fe7c7, ('call', '0x6f120634')),
    (0x6f6fe7cc, ('push', 'dword ptr [ebp - 0x134]')),
    (0x6f6fe7d2, ('lea', 'edx, [ebp - 0x12c]')),
    (0x6f6fe7d8, ('push', 'ebx')),
    (0x6f6fe7d9, ('push', 'esi')),
    (0x6f6fe7da, ('lea', 'ecx, [ebp - 0x114]')),
    (0x6f6fe7e0, ('call', '0x6f197450')),
    (0x6f6fe7e5, ('mov', 'ebx, eax')),
    (0x6f6fe7e7, ('test', 'ebx, ebx')),
    (0x6f6fe7e9, ('jne', '0x6f6fe806')),
    (0x6f6fe7eb, ('mov', 'eax, dword ptr [ebp - 0x130]')),
    (0x6f6fe7f1, ('add', 'edi, 5')),
    (0x6f6fe7f4, ('mov', 'ebx, dword ptr [ebp - 0x11c]')),
    (0x6f6fe7fa, ('cmp', 'edi, 0x6fa5385e')),
    (0x6f6fe800, ('jl', '0x6f6fe7c0')),
    (0x6f6fe802, ('xor', 'ebx, ebx')),
    (0x6f6fe804, ('jmp', '0x6f6fe817')),
    (0x6f6fe806, ('call', '0x6f7039a0')),
    (0x6f6fe80b, ('sub', 'eax, dword ptr [ebp - 0x118]')),
    (0x6f6fe811, ('add', 'dword ptr [0x6fbed9ec], eax')),
    (0x6f6fe817, ('lea', 'ecx, [ebp - 0x12c]')),
    (0x6f6fe81d, ('mov', 'dword ptr [ebp - 4], 0xffffffff')),
    (0x6f6fe824, ('call', '0x6f04f2b0')),
    (0x6f6fe829, ('mov', 'eax, ebx')),
    (0x6f6fe82b, ('mov', 'ecx, dword ptr [ebp - 0xc]')),
    (0x6f6fe82e, ('mov', 'dword ptr fs:[0], ecx')),
    (0x6f6fe835, ('pop', 'ecx')),
    (0x6f6fe836, ('pop', 'edi')),
    (0x6f6fe837, ('pop', 'esi')),
    (0x6f6fe838, ('pop', 'ebx')),
    (0x6f6fe839, ('mov', 'ecx, dword ptr [ebp - 0x10]')),
    (0x6f6fe83c, ('xor', 'ecx, ebp')),
    (0x6f6fe83e, ('call', '0x6f771125')),
    (0x6f6fe843, ('mov', 'esp, ebp')),
    (0x6f6fe845, ('pop', 'ebp')),
    (0x6f6fe846, ('ret', '8')),
]

CALLERS_E6D0 = {
    0x6f29c77d: 0x6f29c760,
    0x6f335f6d: 0x6f335e90,
    0x6f33601c: 0x6f335e90,
    0x6f336e02: 0x6f336dd0,
    0x6f336e20: 0x6f336dd0,
    0x6f336e97: 0x6f336dd0,
    0x6f336eb5: 0x6f336dd0,
    0x6f36d3e7: 0x6f36d230,
    0x6f39186b: 0x6f391840,
    0x6f39af41: 0x6f39a680,
    0x6f6a2740: 0x6f6a2380,
    0x6f6a2781: 0x6f6a2380,
    0x6f6d17ae: 0x6f6d1720,
    0x6f6e91c3: 0x6f6e90d0,
    0x6f6e924d: 0x6f6e90d0,
    0x6f6ebc60: 0x6f6ebc20,
    0x6f6eccca: 0x6f6ecc70,
    0x6f6ecd3d: 0x6f6ecc70,
    0x6f6ed6dd: 0x6f6ed6d0,
    0x6f6eec31: 0x6f6eebd0,
    0x6f6fdad0: 0x6f6fda80,
    0x6f703bd2: 0x6f703b90,
    0x6f703d58: 0x6f703d00,
    0x6f713eb6: 0x6f713e90,
    0x6f725c09: 0x6f725bc0,
    0x6f73b01b: 0x6f73aff0,
    0x6f73cb6b: 0x6f73cb29,
    0x6f74359a: 0x6f743420,
    0x6f744835: 0x6f744680,
    0x6f749ebd: 0x6f749c10,
    0x6f758e29: 0x6f758ce0,
    0x6f762979: 0x6f762750,
    0x6f76c549: 0x6f76c480,
    0x6f76dcfe: 0x6f76dc81,
}

CALLERS_D20 = {
    0x6f6c582e: 0x6f6c57d0,
    0x6f6c5849: 0x6f6c57d0,
    0x6f6ca0d1: 0x6f6ca0a0,
    0x6f6ca7ba: 0x6f6ca6b0,
    0x6f6cd4fc: 0x6f6cd4c0,
    0x6f6ce5cb: 0x6f6ce5a0,
    0x6f6d10ac: 0x6f6d1026,
    0x6f6d75a7: 0x6f6d7540,
    0x6f6d75c1: 0x6f6d7540,
    0x6f6d8386: 0x6f6d82c0,
    0x6f6d83c6: 0x6f6d82c0,
    0x6f6d848d: 0x6f6d82c0,
    0x6f6d84f1: 0x6f6d82c0,
    0x6f6d8541: 0x6f6d82c0,
    0x6f6d85db: 0x6f6d82c0,
    0x6f6d86b3: 0x6f6d82c0,
    0x6f6d8711: 0x6f6d82c0,
    0x6f6d878f: 0x6f6d82c0,
    0x6f6d87d5: 0x6f6d82c0,
    0x6f6d8878: 0x6f6d82c0,
    0x6f6da7dc: 0x6f6da700,
    0x6f6da804: 0x6f6da700,
    0x6f6da832: 0x6f6da700,
    0x6f6da891: 0x6f6da700,
    0x6f6da8b9: 0x6f6da700,
    0x6f6da958: 0x6f6da700,
    0x6f6daa5f: 0x6f6da700,
    0x6f6daa76: 0x6f6da700,
    0x6f6e624c: 0x6f6e6200,
    0x6f6e6332: 0x6f6e62a0,
    0x6f6e63e8: 0x6f6e6350,
    0x6f6e7c46: 0x6f6e7be0,
    0x6f6e7e5d: 0x6f6e7e00,
    0x6f6e7e74: 0x6f6e7e00,
    0x6f6e7eed: 0x6f6e7e90,
    0x6f6e7f04: 0x6f6e7e90,
    0x6f6e829c: 0x6f6e8240,
    0x6f6eec0a: 0x6f6eebd0,
    0x6f6f197d: 0x6f6f1940,
    0x6f6fde28: 0x6f6fde10,
    0x6f700347: 0x6f700320,
    0x6f701d29: 0x6f701d10,
    0x6f701e95: 0x6f701e00,
    0x6f701eb9: 0x6f701e00,
    0x6f701f84: 0x6f701f30,
    0x6f701f99: 0x6f701f30,
    0x6f702093: 0x6f701fe0,
    0x6f70216a: 0x6f702110,
    0x6f7021e7: 0x6f702190,
    0x6f702268: 0x6f702230,
    0x6f703b5c: 0x6f703a60,
    0x6f708334: 0x6f7082b0,
    0x6f70851b: 0x6f7084d0,
    0x6f74cfca: 0x6f74cea0,
    0x6f74d31b: 0x6f74d2e0,
    0x6f753815: 0x6f753800,
    0x6f753b17: 0x6f753af0,
    0x6f756eae: 0x6f756e00,
    0x6f756f7d: 0x6f756e00,
    0x6f75d202: 0x6f75d1a0,
    0x6f76d562: 0x6f76d4f0,
}



# ---------- D1 FUN_6f6eab40 own-body＝H3 邻体姊妹 dtor ----------
cAB = chans(0x6F6EAB40)
cCBA = chans(0x6F6ECBA0)
ok1 = (seq_ok(SEQ_AB40) and len(SEQ_AB40) == 43 and SEQ_AB40[-1] == (0x6F6EABC5, ("ret", ""))
       and at(SEQ_AB40, 0x6F6EAB43) == ("push", "-1")
       and at(SEQ_AB40, 0x6F6EAB45) == ("push", "0x6f93145b")
       and at(SEQ_AB40, 0x6F6EAB53) == ("mov", "eax, dword ptr [0x6fb6a774]")
       and at(SEQ_AB40, 0x6F6EAB70) == ("call", "0x6f6ecba0")
       and at(SEQ_AB40, 0x6F6EAB80) == ("push", "0x6fbb348c")
       and at(SEQ_AB40, 0x6F6EAB86) == ("call", "0x6f1205ce")
       and at(SEQ_AB40, 0x6F6EAB8B) == ("mov", "dword ptr [esi + 0xc], 0")
       and at(SEQ_AB40, 0x6F6EAB92) == ("mov", "dword ptr [esi + 0x10], 0")
       and at(SEQ_AB40, 0x6F6EAB99) == ("mov", "dword ptr [esi + 0x14], 0")
       and at(SEQ_AB40, 0x6F6EABA0) == ("mov", "eax, dword ptr [esi + 0x14]")
       and at(SEQ_AB40, 0x6F6EABB1) == ("call", "0x6f1205ce")
       and at(SEQ_AB40, 0x6F6EABB6) == ("mov", "ecx, dword ptr [ebp - 0xc]")
       and rb(0x6F6EAB3E, 2) == b"\xcc\xcc" and rb(0x6F6EABC6, 10) == b"\xcc" * 10
       and rb(0x6F6EABD0, 5) == b"\x33\xc9\xe9\x69\x30"
       and u32(0x6FB46130) == 0x6F931450 and u32(0x6FB46134) == 0x19930522
       and rb(0x6F931450, 3) == b"\x8b\x4d\xf0" and rb(0x6F931453, 3) == b"\x83\xc1\x0c"
       and at(SEQ_AB40, 0x6F6EAB66) == ("mov", "dword ptr [ebp - 0x10], esi")
       and u32(0x6F6EAB46) == 0x6F93145B
       and cAB["e8"] == [] and cAB["e9"] == [] and cAB["push"] == []
       and cAB["lit"] == [] and cAB["rva"] == []
       and seq_ok(SEQ_CBA0) and len(SEQ_CBA0) == 30 and SEQ_CBA0[-1] == (0x6F6ECBED, ("ret", ""))
       and at(SEQ_CBA0, 0x6F6ECBA6) == ("cmp", "dword ptr [edi + 4], esi")
       and seq_end(SEQ_CBA0) - SEQ_CBA0[0][0] == 78
       and at(SEQ_CBA0, 0x6F6ECBA9) == ("jbe", "0x6f6ecbe1")
       and at(SEQ_CBA0, 0x6F6ECBB8) == ("je", "0x6f6ecbca")
       and at(SEQ_CBA0, 0x6F6ECBBC) == ("push", "1")
       and at(SEQ_CBA0, 0x6F6ECBBE) == ("call", "dword ptr [eax]")
       and at(SEQ_CBA0, 0x6F6ECBC3) == ("mov", "dword ptr [eax + esi*4], 0")
       and at(SEQ_CBA0, 0x6F6ECBD0) == ("mov", "dword ptr [edi + 4], 0")
       and at(SEQ_CBA0, 0x6F6ECBD7) == ("mov", "dword ptr [edi + 8], 0xffffffff")
       and at(SEQ_CBA0, 0x6F6ECBE0) == ("ret", "")
       and at(SEQ_CBA0, 0x6F6ECBE1) == ("mov", "dword ptr [edi + 4], esi")
       and at(SEQ_CBA0, 0x6F6ECBE4) == ("mov", "dword ptr [edi + 8], 0xffffffff")
       and rb(0x6F6ECBEE, 2) == b"\xcc\xcc"
       and cCBA["e8"] == [0x6F6EAB70] and cCBA["e9"] == [] and cCBA["push"] == []
       and cCBA["lit"] == [] and cCBA["rva"] == [])
check("D1.ab40_sister_dtor", ok1,
      "**FUN_6f6eab40 own-body 全形＝H3 邻体姊妹 dtor proper（容器拆卸体）＝十通道全零孤儿死码**＝"
      "[0x6f6eab40,0x6f6eabc6) " + bc(SEQ_AB40) + "·`55 8b ec`＋SEH 帧（`push -1; push 0x6f93145b`@"
      "0x6f6eab43/45·cookie 0x6fb6a774→[ebp-4]·fs:[0] 装/卸 [ebp-0xc]·裸 ret @0x6f6eabc5）·前 2 int3"
      "（FUN_6f6eaa90 尾 c3 后·增补四十九 B1 邻体锚）·尾 10 int3→0x6f6eabd0（33 c9 e9 邻片锚）＝语义链"
      "＝①esi=ecx（this）＋[ebp-0x10]=esi（EH 展开用 this 槽）②**call FUN_6f6ecba0(this)**（站 "
      "0x6f6eab70＝子项 slot0 析构环·见下）③**[esi+0x14] 数组缓冲 Storm!403 释放**（站 0x6f6eab86·"
      "`push 0; push -2; push 0x6fbb348c`＝**Group 同 descriptor**（R185 FUN_6f6ea460 既钉 desc join））"
      "④清 [+0xc/+0x10/+0x14]（站 0x6f6eab8b/92/99）⑤**第二释放块静态不可达余形**＝[esi+0x14] 前站 "
      "0x6f6eab99 清零后站 0x6f6eaba0 同域复读＝test 恒零＝必然 je（两站相邻线性无写方·机器断言站对）"
      "＝编译器两成员释放内联余形⑥SEH 拆帧裸 ret＝**EH 新片三重链接复验（R185 既钉全符）**＝①序言 "
      "push 0x6f93145b（imm32 @0x6f6eab46 全 .text 恰 1）②.rdata FuncInfo dword u32(0x6fb46130)="
      "0x6f931450（自家子句反向指认）③展开子句 `mov ecx,[ebp-0x10]; add ecx,0xc; jmp FUN_6f6ea460`"
      "（E9 站 0x6f931456∈片＝**[this+0xc] 视图借 FUN_6f6ea460 释放 [this+0x14]**＝代码共享复用形）＋"
      "filter 函数式 @0x6f93145b（cookie 校验·mov eax,0x6fb46134·jmp 0x6f771234 __except_handler4·"
      "FuncInfo magic 0x19930522 @0x6fb46134）＝**EH 片 [0x6f931450,0x6f931476) 38B/10 条**＝"
      "**FUN_6f6ecba0 顺带首录＝子项 slot0 析构环（真界双尾板勘正）**＝[0x6f6ecba0,0x6f6ecbee) "
      + bc(SEQ_CBA0) + "（**首 ret @0x6f6ecbe0 假界**——jbe 早退站 0x6f6ecba9 落第二份尾板 "
      "0x6f6ecbe1＝真尾 ret @0x6f6ecbed·25 条截读→30 条机器勘正）＝遍历 count=[edi+4]×数组=[edi+0x14]"
      "·非空项 `push 1; call [eax]`（slot0 虚析构·删旗 1）→项槽零化→count=0/[edi+8]=0xffffffff＝"
      "**十通道＝FUN_6f6eab40 全零（e8/e9/push/lit/rva 穷尽）＝零引用孤儿死码；FUN_6f6ecba0 E8 恰 1 "
      + hl(cCBA["e8"]) + " ←FUN_6f6eab70∈FUN_6f6eab40＝调用图死码闭链成员**")

# ---------- D2 FUN_6f7020d0 own-body＝配置节键查值原语 ----------
cD20 = chans(0x6F7020D0)
ok2 = (seq_ok(SEQ_D20) and len(SEQ_D20) == 23 and SEQ_D20[-1] == (0x6F702105, ("ret", "0xc"))
       and at(SEQ_D20, 0x6F7020D4) == ("push", "dword ptr [ebp + 0x10]")
       and at(SEQ_D20, 0x6F7020DD) == ("push", "edx")
       and at(SEQ_D20, 0x6F7020DE) == ("mov", "edx, ecx")
       and at(SEQ_D20, 0x6F7020E0) == ("mov", "ecx, dword ptr [0x6fbed44c]")
       and at(SEQ_D20, 0x6F7020E6) == ("call", "0x6f18afb0")
       and at(SEQ_D20, 0x6F7020F3) == ("ret", "0xc")
       and at(SEQ_D20, 0x6F7020F6) == ("mov", "edx, dword ptr [ebp + 0xc]")
       and at(SEQ_D20, 0x6F7020F9) == ("mov", "ecx, dword ptr [ebp + 8]")
       and at(SEQ_D20, 0x6F7020FC) == ("call", "0x6f7002c0")
       and rb(0x6F7020C0, 6) == b"\xa1\x4c\xd4\xbe\x6f\xc3"
       and rb(0x6F7020C6, 10) == b"\xcc" * 10
       and rb(0x6F702108, 8) == b"\xcc" * 8 and rb(0x6F702110, 3) == b"\x55\x8b\xec"
       and rb(0x6F18AFBD, 3) == b"\xc6\x06\x00"      # mov byte [esi],0（6f18afb0 首录锚）
       and rb(0x6F18AFE2, 7) == b"\xcc" * 7
       and rb(0x6F7002D5, 2) == b"\x6a\x09"
       and u32(0x6F7002DC) == 0x6FA57268
       and cstr(0x6FA57268, 16) == b"WESTRING_"
       and cstr(0x6FA57200, 16) == b"WorldEditStrings"
       and cstr(0x6FA56D64, 16) == b"WorldEditArt"
       and cstr(0x6FA57214, 32) == b"WESTRING_WARNING_MISSINGSTRING"
       and rb(0x6FA57234, 20) == b"The 'missing string'"
       and cD20["e9"] == [] and cD20["push"] == [] and cD20["lit"] == [] and cD20["rva"] == [])
check("D2.d20_key_lookup", ok2,
      "**FUN_6f7020d0 own-body 全形＝配置节键查值原语（键值族枢纽·广域活 callee）**＝"
      "[0x6f7020d0,0x6f702108) " + bc(SEQ_D20) + "·`55 8b ec; push ebx`·前 10 int3（前邻体 0x6f7020c0"
      " `mov eax,[0x6fbed44c]; ret`＝配置单例读取器锚）·尾 8 int3→0x6f702110（55 8b ec 邻体锚＝census "
      "宿主 FUN_6f702110）＝**调用约定＝(ecx=节基串, edx=键名, s1=out_buf, s2=cap, s3=参3)·ret 0xc**＝①"
      "三栈参倒序压栈＋push edx（键名）→`mov edx,ecx`（节基）→`mov ecx,[0x6fbed44c]`（**运行时配置单例"
      " BSS 槽**＝e0321 既档 0x6f709f30 初始化表 56 项 join·盘面无字节）②`call FUN_6f18afb0(ecx=单例,"
      " edx=节基, key, buf, cap, 参3)`（站 0x6f7020e6）③**未中出口**＝pop ebx/ebp·`ret 0xc` 返 0（站 "
      "0x6f7020f1..f3·buf 保持空）④**命中出口**＝FUN_6f7002c0(ecx=out_buf, edx=cap)（站 0x6f7020fc＝"
      "WESTRING_ 转键展开·见下）→`mov eax,ebx`（ebx=查得值指针）ret 0xc＝**FUN_6f18afb0 真界首录（首 "
      "ret 假界形态第二例）**＝[0x6f18afb0,0x6f18afe2) 50B/20 条双 `ret 0x10`（jne 站 0x6f18afc7→"
      "0x6f18afce 越首 ret @0x6f18afcb 直落命中路＝真尾 ret @0x6f18afdf·13 条截读→20 条机器勘正）＝头站 "
      "`mov esi,[ebp+0xc]`（buf）→`mov byte [esi],0`（buf 清空·字节锚 c6 06 00 @0x6f18afbd）→call "
      "FUN_6f1897b0(ecx=单例, edx=节基, s1=key, s2=0)（站 0x6f18afc0＝**E-0026 键链表查值 join**）→命中"
      "路 Storm!501(0x6f120634)(buf, 值指针, cap)＋`mov eax,1`＝**FUN_6f7002c0 站级复钉（e0321 既档引用"
      "·92B/34 [0x6f7002c0,0x6f70031c)）**＝`push 9; push 0x6fa57268('WESTRING_'); push buf; call "
      "Storm!508 0x6f12070c` 前缀比较（站 0x6f7002d5/db/e1）→匹配路 Storm!501 拷 buf→[ebp-0x108]→"
      "**FUN_6f700320(ecx=local, edx=buf, s1=cap, s2=0)**（站 0x6f700307＝WESTRING_ 值转键二次解析）＝"
      "**FUN_6f700320 站级复钉（E-0281 定谳F 既档·65 条 [0x6f700320,0x6f7003ee)）**＝头 `push 0; push "
      "[ebp+8]; push ebx; mov edx,esi; mov ecx,0x6fa57200('WorldEditStrings'); call FUN_6f7020d0`（站 "
      "0x6f700347＝**双基域互证**：WorldEditStrings/WorldEditArt 同一原语双基）→未中回退链（0x6f700356 "
      "s2 开关门→0x6f700366 键 vs 'WESTRING_WARNING_MISSINGSTRING' 0x6fa57214 比较→递归解析缺串键→"
      "'%s: %s' 0x6f956938 经 Storm!578 0x6f1205d4 组警告→FUN_6f7029f0 站 0x6f7003ca→Storm!501 拷键名"
      "返 0）＝e9/push/lit/rva 全零＝**活 callee（61 站谱见 D4）**＝旗 dword 写方沿留＝FUN_6f6eebd0 的 "
      "[buf-4] 旗 dword 全 Game.dll 装载链（FUN_6f7020d0/FUN_6f18afb0/FUN_6f7002c0/FUN_6f700320）无写"
      "站＝候选写方 Storm.dll!501 落值内业（盘外）或未初始化读·R185『返回字』记法按此精化（原文不回改）")

# ---------- D3 FUN_6f6fe6d0 own-body＝纹理路径解析装载原语 ----------
cE6D0 = chans(0x6F6FE6D0)
VT_CST = [u32(0x6F951944 + 4 * i) for i in range(6)]
ok3 = (seq_ok(SEQ_E6D0) and len(SEQ_E6D0) == 103 and SEQ_E6D0[-1] == (0x6F6FE846, ("ret", "8"))
       and at(SEQ_E6D0, 0x6F6FE6D3) == ("push", "-1")
       and at(SEQ_E6D0, 0x6F6FE6D5) == ("push", "0x6f9318bb")
       and at(SEQ_E6D0, 0x6F6FE6EE) == ("mov", "dword ptr [ebp - 0x10], eax")
       and at(SEQ_E6D0, 0x6F6FE714) == ("call", "0x6f7039a0")
       and at(SEQ_E6D0, 0x6F6FE727) == ("mov", "dword ptr [ebp - 0x12c], 0x6f951944")
       and at(SEQ_E6D0, 0x6F6FE75D) == ("call", "0x6f120634")
       and at(SEQ_E6D0, 0x6F6FE769) == ("call", "0x6f1206e2")
       and at(SEQ_E6D0, 0x6F6FE778) == ("cmp", "cl, 0x2e")
       and at(SEQ_E6D0, 0x6F6FE77D) == ("cmp", "cl, 0x5c")
       and at(SEQ_E6D0, 0x6F6FE7A1) == ("and", "esi, 0xffffffce")
       and at(SEQ_E6D0, 0x6F6FE7A4) == ("or", "esi, 0xe")
       and at(SEQ_E6D0, 0x6F6FE7AB) == ("mov", "esi, dword ptr [edi]")
       and at(SEQ_E6D0, 0x6F6FE7B5) == ("mov", "edi, 0x6fa53854")
       and at(SEQ_E6D0, 0x6F6FE7C7) == ("call", "0x6f120634")
       and at(SEQ_E6D0, 0x6F6FE7DA) == ("lea", "ecx, [ebp - 0x114]")
       and at(SEQ_E6D0, 0x6F6FE7E0) == ("call", "0x6f197450")
       and at(SEQ_E6D0, 0x6F6FE7F1) == ("add", "edi, 5")
       and at(SEQ_E6D0, 0x6F6FE7FA) == ("cmp", "edi, 0x6fa5385e")
       and at(SEQ_E6D0, 0x6F6FE806) == ("call", "0x6f7039a0")
       and at(SEQ_E6D0, 0x6F6FE80B) == ("sub", "eax, dword ptr [ebp - 0x118]")
       and at(SEQ_E6D0, 0x6F6FE811) == ("add", "dword ptr [0x6fbed9ec], eax")
       and at(SEQ_E6D0, 0x6F6FE824) == ("call", "0x6f04f2b0")
       and at(SEQ_E6D0, 0x6F6FE83E) == ("call", "0x6f771125")
       and rb(0x6F6FE6CB, 5) == b"\xcc" * 5 and rb(0x6F6FE6C8, 3) == b"\xc2\x1c\x00"
       and rb(0x6F6FE849, 7) == b"\xcc" * 7 and rb(0x6F6FE850, 6) == b"\xa1\xec\xd9\xbe\x6f\xc3"
       and u32(0x6FB45A74) == 0x6F9318B0 and u32(0x6FB45AA0) == 0x6F931880
       and u32(0x6FB45AA4) == 0x19930522
       and rb(0x6F9318B0, 6) == b"\x8d\x8d\xd4\xfe\xff\xff"
       and u32(0x6F6FE6D6) == 0x6F9318BB
       and cstr(0x6FA53854, 8) == b".tga" and cstr(0x6FA53859, 8) == b".blp"
       and VT_CST == [0x6F026CE0, 0x6F0277B0, 0x6F04F4C0, 0x6F04F400, 0x6F04FA30, 0x6F04F920]
       and rb(0x6F7039A0, 6) == b"\x6a\x00\x6a\x00\x6a\x00"
       and rb(0x6F81918A, 6) == b"\xff\x25\xa8\xe5\x94\x6f"
       and u32(0x6F94E5A8) == 0x80000196
       and cE6D0["e8"] == sorted(CALLERS_E6D0) and cE6D0["e9"] == []
       and cE6D0["push"] == [] and cE6D0["lit"] == [] and cE6D0["rva"] == [])
check("D3.e6d0_texture_resolve", ok3,
      "**FUN_6f6fe6d0 own-body 全形＝纹理路径解析装载原语（图像装载＋显存记账·广域活 callee）**＝"
      "[0x6f6fe6d0,0x6f6fe849) " + bc(SEQ_E6D0) + "·`55 8b ec`＋SEH（`push -1; push 0x6f9318bb`·cookie "
      "→[ebp-0x10]·sub esp,0x128）·前 5 int3（前邻体尾 `ret 0x1c` 后）·尾 7 int3→0x6f6fe850（"
      "`mov eax,[0x6fbed9ec]; ret` 记账读取器邻体锚）＝**调用约定＝(ecx=名, edx=旗指针, s1=cache旗, "
      "s2=undo旗)·ret 8**＝语义链（**E-0252 L59/L72 既档语义引用·不重证·本刀补站级**）＝①`call "
      "FUN_6f7039a0()` 计时起（站 0x6f6fe714→[ebp-0x118]）＝**Storm!406(0,0,0) 包装 12B/5 条**（thunk "
      "0x6f81918a `jmp [0x6f94e5a8]`·绑定 dword 0x80000196＝序数 406·E-0252 既档 join）②栈上 **CStatus "
      "回调对象** [ebp-0x12c] 构造（vtbl=0x6f951944 站 0x6f6fe727·零旗·自指/反自指对 [ebp-0x124]/"
      "[ebp-0x120]＝**e0147 CStatus vtable 既钉复钉** slots=" + str([hex(x) for x in VT_CST]) + "）③"
      "Storm!501(0x6f120634) 拷名→[ebp-0x114]（站 0x6f6fe75d）④Storm!506(0x6f1206e2) 取长＋**扩展名倒"
      "扫截断**（`cmp '.',0x2e` 站 0x6f6fe778 截断·`cmp '\\\\',0x5c` 站 0x6f6fe77d 停·截断站 0x6f6fe787）"
      "⑤**默认旗公式** esi=([ebp-0x118]&0xffffffce)|0xe（站 0x6f6fe7a1/a4）·**旗指针覆盖** edi≠0→"
      "esi=*edi（站 0x6f6fe7a7/ab＝E-0252「EDX≠0→flags=*EDX」既档引用）⑥**后缀双支试载环**（基表 "
      "0x6fa53854='**.tga**'·步 5·上界 0x6fa5385e='**.blp**'·恰 2 支＝E-0252 L72 既钉复钉·追加站 "
      "0x6f6fe7c7 Storm!501·复位站 [ebp-0x130]）→**FUN_6f197450(ecx=路径, edx=&CStatus, s1=flags, "
      "s2=cache旗[ebp+8], s3=undo旗[ebp+0xc])**（站 0x6f6fe7e0＝E-0252 L35 既档「名字→纹理装载器 "
      "(名 ECX,回调对象 EDX,flags,cache旗,undo旗)·callers 8 含 FUN_6f6fe6d0」join）⑦命中＝ebx=纹理句柄"
      "＋计时差累加 `[0x6fbed9ec]+=FUN_6f7039a0()-起`（站 0x6f6fe806/80b/811·**BSS 记账槽**＝E-0252 "
      "「显存记账」既档引用·盘面无字节）⑧全败＝xor ebx,ebx 返 0（站 0x6f6fe802）⑨收尾 CStatus 析构 "
      "FUN_6f04f2b0(ecx=&obj)（站 0x6f6fe824·e0281/e0223 既档引用）＋cookie 校验 0x6f771125＋`ret 8`＝"
      "**EH 三重链接第二形（R185 形同构·本刀新钉）**＝①序言 push 0x6f9318bb（imm32 @0x6f6fe6d6 全 "
      ".text 恰 1）②.rdata UnwindMap dword u32(0x6fb45a74)=0x6f9318b0（自家展开子句反向指认）③展开"
      "子句 `lea ecx,[ebp-0x12c]; jmp FUN_6f04f2b0`（E9 站 0x6f9318b6＝**CStatus 栈对象异常展开析构**）"
      "＋filter @0x6f9318bb（mov eax,0x6fb45aa4·jmp 0x6f771234·magic 0x19930522 @0x6fb45aa4）＋**共域"
      "形态注记**＝pre-magic dword u32(0x6fb45aa0)=0x6f931880（指共享片域首·非自家子句——R185 形在此"
      "变体·机器读数为准）＝e9/push/lit/rva 全零＝**活 callee（34 站谱见 D4）**")

# ---------- D4 caller 谱＝宿主归容 ----------
def census(tbl):
    got = {}
    for s in tbl:
        h = host_of(s)
        assert h is not None and lin_cover(h, s), (hex(s), hex(h) if h else None)
        got[s] = h
    return got

got_e6 = census(CALLERS_E6D0)
got_d20 = census(CALLERS_D20)
uniq_e6 = sorted(set(CALLERS_E6D0.values()))
uniq_d20 = sorted(set(CALLERS_D20.values()))
ok4 = (rel_sites(0x6F6FE6D0, 0xE8) == sorted(CALLERS_E6D0)
       and rel_sites(0x6F7020D0, 0xE8) == sorted(CALLERS_D20)
       and got_e6 == CALLERS_E6D0 and got_d20 == CALLERS_D20
       and len(uniq_e6) == 27 and len(uniq_d20) == 37
       and CALLERS_E6D0[0x6F725C09] == 0x6F725BC0
       and CALLERS_E6D0[0x6F6EEC31] == 0x6F6EEBD0
       and CALLERS_D20[0x6F6EEC0A] == 0x6F6EEBD0
       and CALLERS_D20[0x6F700347] == 0x6F700320
       and sum(1 for s, h in CALLERS_D20.items() if h == 0x6F6DA700) == 8
       and CALLERS_D20[0x6F74D31B] == 0x6F74D2E0
       and CALLERS_D20[0x6F6D8386] == 0x6F6D82C0
       and CALLERS_D20[0x6F6D8878] == 0x6F6D82C0)
check("D4.caller_census", ok4,
      "**caller 谱＝95 站全宿主归容（cc 回扫＋序言锚回溯双通道·解码可达验证）**＝**FUN_6f6fe6d0＝"
      "E8 恰 34 站→27 宿主**（R185 站级既钉 34 复钉＋宿主级本刀新钉）＝{0x6f29c760·0x6f335e90×2·"
      "0x6f336dd0×4·0x6f36d230·0x6f391840·0x6f39a680·0x6f6a2380×2·0x6f6d1720·0x6f6e90d0×2·0x6f6ebc20"
      "·0x6f6ecc70×2·0x6f6ed6d0·**0x6f6eebd0（R185 死码既钉 join·站 0x6f6eec31）**·0x6f6fda80·"
      "0x6f703b90·0x6f703d00·0x6f713e90·**0x6f725bc0（e0300 既档类型纹理体 join·站 0x6f725c09＝"
      "「行+0x24→FUN_6f6fe6d0(path,&flags,1,1)」同站）**·0x6f73aff0·0x6f73cb29·0x6f743420·0x6f744680"
      "·0x6f749c10·0x6f758ce0·0x6f762750·0x6f76c480·0x6f76dc81}＝**FUN_6f7020d0＝E8 恰 61 站→37 宿主**"
      "＝{0x6f6c57d0×2·0x6f6ca0a0·0x6f6ca6b0·0x6f6cd4c0·0x6f6ce5a0·0x6f6d1026·0x6f6d7540×2·"
      "**0x6f6d82c0×11（e0340 既档 1603B resolver 带体 join·站域 0x6f6d8386..8878）**·**0x6f6da700×8"
      "（DLGHOST 窗 R186 已落库面互证·站级归属零转录·站域 0x6f6da7dc..aa76）**·0x6f6e6200·0x6f6e62a0·0x6f6e6350·"
      "0x6f6e7be0·0x6f6e7e00×2·0x6f6e7e90×2·0x6f6e8240·**0x6f6eebd0（站 0x6f6eec0a＝R185 SEQ 站 join）"
      "**·0x6f6f1940·0x6f6fde10·**0x6f700320（E-0281 定谳F join·站 0x6f700347）**·0x6f701d10·0x6f701e00"
      "×2·0x6f701f30×2·0x6f701fe0·0x6f702110·0x6f702190·0x6f702230·0x6f703a60·0x6f7082b0·0x6f7084d0·"
      "0x6f74cea0·**0x6f74d2e0（e0281 定谳A 宿主谱 join·站 0x6f74d31b）**·0x6f753800·0x6f753af0·"
      "0x6f756e00×2·0x6f75d1a0·0x6f76d4f0}＝**17 站 cc 回扫假宿主族（序言锚精化）**＝{0x6f336e97/eb5"
      "→FUN_6f336dd0（cc 起点同体·跳表数据区截读）·0x6f39af41→FUN_6f39a680·0x6f762979→FUN_6f762750·"
      "0x6f6d8386..8878 十一站→**FUN_6f6d82c0**（cc 起点 0x6f6d8338＝体内假宿主·站落中间形态·增补五十"
      "方法坑②族）·0x6f756eae/f7d→FUN_6f756e00}＝e9/push 通道双原语全零＝**两原语广域活 callee 不裁死"
      "（R185 裁定维持·宿主谱归容登记）**")

# ---------- D5 裁定带账 ----------
band_add = 134 + 78 + 38
ok5 = (band_add == 250 and 6126 + band_add == 6376)
check("D5.verdict", ok5 and ok1 and ok3,
      "**裁定＝R185 沿留③＋④闭合**＝本刀 own-body 三面补钉＝死码带并入三面 {FUN_6f6eab40 134B＋"
      "FUN_6f6ecba0 78B＋EH 新片 38B}＝**三面 250B**＝**死码带并账＝自 R185 三十七面 6126B 基＋本刀三面 "
      "250B＝四十面 6376B**＝FUN_6f6eab40＝十通道穷尽全零孤儿（EH 元数据注册除外·姊妹 dtor 形＝R183 "
      "FUN_6f6eaa90 同族）＋FUN_6f6ecba0＝E8 恰 1←孤儿宿主＝闭链成员（R184 FUN_6f6f2f60 递归闭链同形）"
      "＝**活 callee 面（不裁死）**＝FUN_6f7020d0 61 站/37 宿主＋FUN_6f6fe6d0 34 站/27 宿主（广域配置/"
      "纹理原语）＝**语义增量**＝①FUN_6f7020d0 调用约定定谳（ecx=节基/edx=键名/{buf,cap,参3}·ret 0xc"
      "·双出口）②FUN_6f6eab40 容器拆卸语义＋[+0x14] 数组/desc 0x6fbb348c/双尾板真界③EH 三重链接第二形"
      "（UnwindMap 反向指认 0x6fb45a74 形）④旗 dword 写方＝Game.dll 链外（Storm.dll!501 候选）沿留"
      "＝声明性盲区同增补四十三 D3")

# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  E-0252 L35/L59/L72＝FUN_6f6fe6d0/FUN_6f197450/FUN_6f7039a0(Storm!406)/后缀表/显存记账语义既档"
     "引用（本刀零重证·补站级/宿主谱/EH 三重链接第二形）")
emit("  E-0281 定谳F＝FUN_6f700320 键值读族既档（本刀 FUN_6f7020d0 own-body 闭合其 e0281 沿留②「键值"
     "原语」面）；E-0026＝FUN_6f1897b0 键链表查值；e0321＝[0x6fbed44c] 配置单例既档；e0147＝0x6f951944 "
     "CStatus vtable 既钉复钉；e0017＝FUN_6f18afb0 串读既档（真界 50B/20 本刀首录）；e0340＝FUN_6f6d82c0 "
     "1603B 既档 join")
emit("  R185 既钉复验＝FUN_6f6eab40 extent/EH 新片三重链接（0x6f6eab46 push·0x6fb46130→0x6f931450·"
     "E9 0x6f931456）全符＝FUN_6f6eebd0 34/61 站既钉复钉")
emit("  沿留移交（第 188 轮起）＝①R186 沿留①–⑤原样（FUN_6f7023a0／FUN_6f6e7db0·FUN_6f6e7d60·"
     "FUN_6f6c5b90／FUN_6f6eb3a0·FUN_6f6ecaf0 孤儿对／七写壳活性通道／FUN_6f6ff420＝各按需）"
     "②FUN_6f6fe6d0 余宿主体级（27 宿主逐体语义＝各域窗按需）③FUN_6f7020d0 余宿主（37 宿主·"
     "0x6f6da700＝R186 已落库互证·0x6f6d82c0 既档 e0340）④旗 dword 写方＝Storm.dll!501 落值内业"
     "（Storm 域窗·盘外）⑤FUN_6f6ecba0 own-body 已本刀顺带首录＝slot0 虚析构环语义沿留"
     "⑥[0x6fbed9ec]/[0x6fbed44c] BSS 槽运行期语义＝运行期窗⑦Storm!264＝Storm 域窗⑧FUN_6f0e3830＝"
     "增补九 I1 待桥维持⑨增补九 I 其余项原样＝R185 沿留③④就此闭合·本刀落库即收班不自任接续"
     "〔落库即补位制＋深夜拆小批〕")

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
