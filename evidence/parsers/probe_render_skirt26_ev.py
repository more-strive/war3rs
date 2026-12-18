# -*- coding: utf-8 -*-
"""RENDER-SKIRT26-EV 探针（render worldrender 线·R183 沿留③④＝R181 沿留④⑤）：CRegion vt slot0
FUN_6f6ee6d0 own-body 全形（双跳表 9+2 项＋byte 重映射 8B）＋应用体 FUN_6f6ffbf0 own-body 逐句＋
尾跳桩 FUN_6f6f2f60 三宿主归容与可达性（FUN_6f6ee000/FUN_6f6f2f80/FUN_6f6fd930）＋递归闭链两无序言
小体＝CRegion 全家族静态面死码闭链。

用法：
  python -I evidence/parsers/probe_render_skirt26_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt26_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt26_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝FUN_6f6ee6d0/FUN_6f6ffbf0/FUN_6f6f2f60/三宿主/两小体 own-body 全库零在档〔增补四十七
体头级/站级·增补四十九方法坑①预注〕＝空洞＝本刀补钉。零 REA job〔零桥 capstone PE 直读〕、零 crates/
行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读、零 unicorn/执行台；只读盘面 Game.dll。）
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt26-ev.txt")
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
        if s[0] == ".reloc":
            continue  # 重定位表＝结构化 RVA 列表非引用（0x6f6ee000 页 RVA 巧合假阳性实证）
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


# ---- machine-generated SEQ tables (do not hand-edit) ----
SEQ_SLOT0 = [
    (0x6F6EE6D0, ('push', 'ebp')),
    (0x6F6EE6D1, ('mov', 'ebp, esp')),
    (0x6F6EE6D3, ('mov', 'eax, dword ptr [ecx + 0x90]')),
    (0x6F6EE6D9, ('mov', 'edx, dword ptr [ecx + 0x8c]')),
    (0x6F6EE6DF, ('sub', 'eax, dword ptr [ecx + 0x88]')),
    (0x6F6EE6E5, ('sub', 'edx, dword ptr [ecx + 0x84]')),
    (0x6F6EE6EB, ('cmp', 'eax, 1')),
    (0x6F6EE6EE, ('jne', '0x6f6ee708')),
    (0x6F6EE6F0, ('cmp', 'edx, eax')),
    (0x6F6EE6F2, ('jne', '0x6f6ee77d')),
    (0x6F6EE6F8, ('xor', 'ecx, ecx')),
    (0x6F6EE6FA, ('cmp', 'dword ptr [ebp + 0xc], ecx')),
    (0x6F6EE6FD, ('setne', 'cl')),
    (0x6F6EE700, ('add', 'ecx, 0xc')),
    (0x6F6EE703, ('jmp', '0x6f6ee7ac')),
    (0x6F6EE708, ('cmp', 'edx, 1')),
    (0x6F6EE70B, ('je', '0x6f6ee77d')),
    (0x6F6EE70D, ('mov', 'eax, dword ptr [ebp + 8]')),
    (0x6F6EE710, ('cmp', 'eax, 8')),
    (0x6F6EE713, ('ja', '0x6f6ee7ba')),
    (0x6F6EE719, ('jmp', 'dword ptr [eax*4 + 0x6f6ee7c0]')),
    (0x6F6EE720, ('xor', 'ecx, ecx')),
    (0x6F6EE722, ('call', '0x6f6eebd0')),
    (0x6F6EE727, ('pop', 'ebp')),
    (0x6F6EE728, ('ret', '0xc')),
    (0x6F6EE72B, ('cmp', 'dword ptr [ebp + 0xc], 0')),
    (0x6F6EE72F, ('mov', 'ecx, 2')),
    (0x6F6EE734, ('mov', 'eax, 5')),
    (0x6F6EE739, ('cmovne', 'ecx, eax')),
    (0x6F6EE73C, ('jmp', '0x6f6ee7ac')),
    (0x6F6EE73E, ('cmp', 'dword ptr [ebp + 0xc], 0')),
    (0x6F6EE742, ('mov', 'ecx, 1')),
    (0x6F6EE747, ('mov', 'eax, 4')),
    (0x6F6EE74C, ('cmovne', 'ecx, eax')),
    (0x6F6EE74F, ('jmp', '0x6f6ee7ac')),
    (0x6F6EE751, ('cmp', 'dword ptr [ebp + 0x10], 0')),
    (0x6F6EE755, ('mov', 'eax, dword ptr [ebp + 0xc]')),
    (0x6F6EE758, ('je', '0x6f6ee76c')),
    (0x6F6EE75A, ('test', 'eax, eax')),
    (0x6F6EE75C, ('je', '0x6f6ee76c')),
    (0x6F6EE75E, ('mov', 'ecx, 7')),
    (0x6F6EE763, ('call', '0x6f6eebd0')),
    (0x6F6EE768, ('pop', 'ebp')),
    (0x6F6EE769, ('ret', '0xc')),
    (0x6F6EE76C, ('test', 'eax, eax')),
    (0x6F6EE76E, ('mov', 'ecx, 3')),
    (0x6F6EE773, ('mov', 'edx, 6')),
    (0x6F6EE778, ('cmovne', 'ecx, edx')),
    (0x6F6EE77B, ('jmp', '0x6f6ee7ac')),
    (0x6F6EE77D, ('mov', 'eax, dword ptr [ebp + 8]')),
    (0x6F6EE780, ('dec', 'eax')),
    (0x6F6EE781, ('cmp', 'eax, 7')),
    (0x6F6EE784, ('ja', '0x6f6ee7ba')),
    (0x6F6EE786, ('movzx', 'eax, byte ptr [eax + 0x6f6ee7ec]')),
    (0x6F6EE78D, ('jmp', 'dword ptr [eax*4 + 0x6f6ee7e4]')),
    (0x6F6EE794, ('xor', 'ecx, ecx')),
    (0x6F6EE796, ('cmp', 'dword ptr [ebp + 0xc], ecx')),
    (0x6F6EE799, ('setne', 'cl')),
    (0x6F6EE79C, ('add', 'ecx, 8')),
    (0x6F6EE79F, ('jmp', '0x6f6ee7ac')),
    (0x6F6EE7A1, ('xor', 'ecx, ecx')),
    (0x6F6EE7A3, ('cmp', 'dword ptr [ebp + 0xc], ecx')),
    (0x6F6EE7A6, ('setne', 'cl')),
    (0x6F6EE7A9, ('add', 'ecx, 0xa')),
    (0x6F6EE7AC, ('cmp', 'ecx, -1')),
    (0x6F6EE7AF, ('je', '0x6f6ee7ba')),
    (0x6F6EE7B1, ('call', '0x6f6eebd0')),
    (0x6F6EE7B6, ('pop', 'ebp')),
    (0x6F6EE7B7, ('ret', '0xc')),
    (0x6F6EE7BA, ('xor', 'eax, eax')),
    (0x6F6EE7BC, ('pop', 'ebp')),
    (0x6F6EE7BD, ('ret', '0xc')),
]
SEQ_APPLY = [
    (0x6F6FFBF0, ('push', 'ebp')),
    (0x6F6FFBF1, ('mov', 'ebp, esp')),
    (0x6F6FFBF3, ('sub', 'esp, 0x14')),
    (0x6F6FFBF6, ('push', 'esi')),
    (0x6F6FFBF7, ('mov', 'esi, ecx')),
    (0x6F6FFBF9, ('call', '0x6f6ecc30')),
    (0x6F6FFBFE, ('cmp', 'dword ptr [esi + 0xdc], 0')),
    (0x6F6FFC05, ('je', '0x6f6ffc70')),
    (0x6F6FFC07, ('cmp', 'dword ptr [esi + 0xe0], 0')),
    (0x6F6FFC0E, ('jne', '0x6f6ffc70')),
    (0x6F6FFC10, ('mov', 'ecx, dword ptr [esi + 0x94]')),
    (0x6F6FFC16, ('push', 'edi')),
    (0x6F6FFC17, ('push', '1')),
    (0x6F6FFC19, ('call', '0x6f727fd0')),
    (0x6F6FFC1E, ('mov', 'edi, eax')),
    (0x6F6FFC20, ('mov', 'ecx, esi')),
    (0x6F6FFC22, ('lea', 'eax, [ebp - 0x14]')),
    (0x6F6FFC25, ('push', 'eax')),
    (0x6F6FFC26, ('call', '0x6f6eee50')),
    (0x6F6FFC2B, ('mov', 'ecx, dword ptr [esi + 0xdc]')),
    (0x6F6FFC31, ('mov', 'dl, cl')),
    (0x6F6FFC33, ('mov', 'dword ptr [ebp - 4], ecx')),
    (0x6F6FFC36, ('movzx', 'ecx, byte ptr [ebp - 1]')),
    (0x6F6FFC3A, ('mov', 'al, byte ptr [ebp - 2]')),
    (0x6F6FFC3D, ('mov', 'byte ptr [ebp - 4], cl')),
    (0x6F6FFC40, ('mov', 'cl, byte ptr [ebp - 3]')),
    (0x6F6FFC43, ('mov', 'byte ptr [ebp - 3], al')),
    (0x6F6FFC46, ('lea', 'eax, [ebp - 0x14]')),
    (0x6F6FFC49, ('mov', 'byte ptr [ebp - 2], cl')),
    (0x6F6FFC4C, ('mov', 'ecx, edi')),
    (0x6F6FFC4E, ('mov', 'byte ptr [ebp - 1], dl')),
    (0x6F6FFC51, ('push', 'dword ptr [ebp - 4]')),
    (0x6F6FFC54, ('push', 'eax')),
    (0x6F6FFC55, ('call', '0x6f7453f0')),
    (0x6F6FFC5A, ('mov', 'dword ptr [esi + 0xe4], eax')),
    (0x6F6FFC60, ('cmp', 'eax, -1')),
    (0x6F6FFC63, ('je', '0x6f6ffc6f')),
    (0x6F6FFC65, ('push', '1')),
    (0x6F6FFC67, ('push', 'eax')),
    (0x6F6FFC68, ('mov', 'ecx, edi')),
    (0x6F6FFC6A, ('call', '0x6f746f30')),
    (0x6F6FFC6F, ('pop', 'edi')),
    (0x6F6FFC70, ('pop', 'esi')),
    (0x6F6FFC71, ('mov', 'esp, ebp')),
    (0x6F6FFC73, ('pop', 'ebp')),
    (0x6F6FFC74, ('ret', '')),
]
SEQ_STUB = [
    (0x6F6F2F60, ('push', 'esi')),
    (0x6F6F2F61, ('mov', 'esi, ecx')),
    (0x6F6F2F63, ('mov', 'eax, dword ptr [esi]')),
    (0x6F6F2F65, ('call', 'dword ptr [eax + 4]')),
    (0x6F6F2F68, ('mov', 'ecx, esi')),
    (0x6F6F2F6A, ('call', '0x6f6ff420')),
    (0x6F6F2F6F, ('mov', 'ecx, esi')),
    (0x6F6F2F71, ('pop', 'esi')),
    (0x6F6F2F72, ('jmp', '0x6f6ffbf0')),
]
SEQ_SETRECT = [
    (0x6F6EE000, ('push', 'ebp')),
    (0x6F6EE001, ('mov', 'ebp, esp')),
    (0x6F6EE003, ('sub', 'esp, 0x10')),
    (0x6F6EE006, ('push', 'esi')),
    (0x6F6EE007, ('push', '1')),
    (0x6F6EE009, ('lea', 'eax, [ebp - 0x10]')),
    (0x6F6EE00C, ('xorps', 'xmm0, xmm0')),
    (0x6F6EE00F, ('push', 'eax')),
    (0x6F6EE010, ('push', 'dword ptr [ebp + 8]')),
    (0x6F6EE013, ('mov', 'esi, ecx')),
    (0x6F6EE015, ('movdqu', 'xmmword ptr [ebp - 0x10], xmm0')),
    (0x6F6EE01A, ('call', '0x6f6ee830')),
    (0x6F6EE01F, ('mov', 'eax, dword ptr [ebp - 0x10]')),
    (0x6F6EE022, ('cmp', 'eax, dword ptr [esi + 0x84]')),
    (0x6F6EE028, ('jne', '0x6f6ee04b')),
    (0x6F6EE02A, ('mov', 'eax, dword ptr [ebp - 0xc]')),
    (0x6F6EE02D, ('cmp', 'eax, dword ptr [esi + 0x88]')),
    (0x6F6EE033, ('jne', '0x6f6ee04b')),
    (0x6F6EE035, ('mov', 'eax, dword ptr [ebp - 8]')),
    (0x6F6EE038, ('cmp', 'eax, dword ptr [esi + 0x8c]')),
    (0x6F6EE03E, ('jne', '0x6f6ee04b')),
    (0x6F6EE040, ('mov', 'eax, dword ptr [ebp - 4]')),
    (0x6F6EE043, ('cmp', 'eax, dword ptr [esi + 0x90]')),
    (0x6F6EE049, ('je', '0x6f6ee05f')),
    (0x6F6EE04B, ('movdqu', 'xmm0, xmmword ptr [ebp - 0x10]')),
    (0x6F6EE050, ('mov', 'ecx, esi')),
    (0x6F6EE052, ('movdqu', 'xmmword ptr [esi + 0x84], xmm0')),
    (0x6F6EE05A, ('call', '0x6f6f2f60')),
    (0x6F6EE05F, ('pop', 'esi')),
    (0x6F6EE060, ('mov', 'esp, ebp')),
    (0x6F6EE062, ('pop', 'ebp')),
    (0x6F6EE063, ('ret', '4')),
]
SEQ_UNION = [
    (0x6F6F2F80, ('push', 'ebp')),
    (0x6F6F2F81, ('mov', 'ebp, esp')),
    (0x6F6F2F83, ('sub', 'esp, 0x10')),
    (0x6F6F2F86, ('push', 'esi')),
    (0x6F6F2F87, ('push', 'edi')),
    (0x6F6F2F88, ('mov', 'esi, ecx')),
    (0x6F6F2F8A, ('mov', 'dword ptr [ebp - 0x10], 0')),
    (0x6F6F2F91, ('lea', 'eax, [ebp - 0x10]')),
    (0x6F6F2F94, ('mov', 'dword ptr [ebp - 0xc], 0')),
    (0x6F6F2F9B, ('push', 'eax')),
    (0x6F6F2F9C, ('push', 'dword ptr [ebp + 8]')),
    (0x6F6F2F9F, ('mov', 'ecx, dword ptr [esi + 0x94]')),
    (0x6F6F2FA5, ('mov', 'dword ptr [ebp - 8], 0')),
    (0x6F6F2FAC, ('mov', 'dword ptr [ebp - 4], 0')),
    (0x6F6F2FB3, ('call', '0x6f722d70')),
    (0x6F6F2FB8, ('mov', 'ecx, dword ptr [esi + 0x94]')),
    (0x6F6F2FBE, ('lea', 'eax, [ebp - 8]')),
    (0x6F6F2FC1, ('push', 'eax')),
    (0x6F6F2FC2, ('push', 'dword ptr [ebp + 0xc]')),
    (0x6F6F2FC5, ('call', '0x6f722d70')),
    (0x6F6F2FCA, ('mov', 'eax, dword ptr [ebp - 0x10]')),
    (0x6F6F2FCD, ('mov', 'ecx, dword ptr [ebp - 8]')),
    (0x6F6F2FD0, ('cmp', 'eax, ecx')),
    (0x6F6F2FD2, ('mov', 'edi, ecx')),
    (0x6F6F2FD4, ('cmovg', 'ecx, eax')),
    (0x6F6F2FD7, ('cmovl', 'edi, eax')),
    (0x6F6F2FDA, ('mov', 'eax, dword ptr [ebp - 0xc]')),
    (0x6F6F2FDD, ('mov', 'dword ptr [esi + 0x90], ecx')),
    (0x6F6F2FE3, ('mov', 'ecx, dword ptr [ebp - 4]')),
    (0x6F6F2FE6, ('mov', 'edx, ecx')),
    (0x6F6F2FE8, ('cmp', 'eax, ecx')),
    (0x6F6F2FEA, ('mov', 'dword ptr [esi + 0x88], edi')),
    (0x6F6F2FF0, ('cmovl', 'edx, eax')),
    (0x6F6F2FF3, ('cmovg', 'ecx, eax')),
    (0x6F6F2FF6, ('mov', 'dword ptr [esi + 0x84], edx')),
    (0x6F6F2FFC, ('mov', 'dword ptr [esi + 0x8c], ecx')),
    (0x6F6F3002, ('mov', 'eax, dword ptr [esi + 0x90]')),
    (0x6F6F3008, ('sub', 'eax, edi')),
    (0x6F6F300A, ('jne', '0x6f6f3015')),
    (0x6F6F300C, ('lea', 'eax, [edi + 1]')),
    (0x6F6F300F, ('mov', 'dword ptr [esi + 0x90], eax')),
    (0x6F6F3015, ('mov', 'eax, ecx')),
    (0x6F6F3017, ('sub', 'eax, edx')),
    (0x6F6F3019, ('jne', '0x6f6f3024')),
    (0x6F6F301B, ('lea', 'eax, [edx + 1]')),
    (0x6F6F301E, ('mov', 'dword ptr [esi + 0x8c], eax')),
    (0x6F6F3024, ('mov', 'ecx, esi')),
    (0x6F6F3026, ('call', '0x6f6f2f60')),
    (0x6F6F302B, ('pop', 'edi')),
    (0x6F6F302C, ('pop', 'esi')),
    (0x6F6F302D, ('mov', 'esp, ebp')),
    (0x6F6F302F, ('pop', 'ebp')),
    (0x6F6F3030, ('ret', '8')),
]
SEQ_RAW = [
    (0x6F6FD930, ('push', 'ebp')),
    (0x6F6FD931, ('mov', 'ebp, esp')),
    (0x6F6FD933, ('mov', 'eax, dword ptr [ebp + 8]')),
    (0x6F6FD936, ('movdqu', 'xmm0, xmmword ptr [eax]')),
    (0x6F6FD93A, ('movdqu', 'xmmword ptr [ecx + 0x84], xmm0')),
    (0x6F6FD942, ('call', '0x6f6f2f60')),
    (0x6F6FD947, ('pop', 'ebp')),
    (0x6F6FD948, ('ret', '4')),
]
SEQ_COLD1 = [
    (0x6F6FC96A, ('movss', 'dword ptr [ebp - 0x14], xmm0')),
    (0x6F6FC96F, ('movss', 'dword ptr [ebp - 8], xmm1')),
    (0x6F6FC974, ('call', '0x6f6f2f80')),
    (0x6F6FC979, ('pop', 'esi')),
    (0x6F6FC97A, ('mov', 'esp, ebp')),
    (0x6F6FC97C, ('pop', 'ebp')),
    (0x6F6FC97D, ('ret', '4')),
    (0x6F6FC980, ('push', 'ebp')),
    (0x6F6FC981, ('mov', 'ebp, esp')),
    (0x6F6FC983, ('mov', 'eax, dword ptr [ebp + 8]')),
    (0x6F6FC986, ('mov', 'eax, dword ptr [eax]')),
    (0x6F6FC988, ('mov', 'dword ptr [ecx + 0x14c], eax')),
    (0x6F6FC98E, ('pop', 'ebp')),
    (0x6F6FC98F, ('ret', '4')),
]
SEQ_COLD2 = [
    (0x6F6FDA46, ('cmovg', 'esi, edi')),
    (0x6F6FDA49, ('cmp', 'edx, ecx')),
    (0x6F6FDA4B, ('push', 'eax')),
    (0x6F6FDA4C, ('cmovg', 'ecx, edx')),
    (0x6F6FDA4F, ('mov', 'dword ptr [ebp - 0x28], esi')),
    (0x6F6FDA52, ('mov', 'dword ptr [ebp - 0x2c], ecx')),
    (0x6F6FDA55, ('mov', 'ecx, ebx')),
    (0x6F6FDA57, ('call', '0x6f6fd930')),
    (0x6F6FDA5C, ('pop', 'edi')),
    (0x6F6FDA5D, ('pop', 'esi')),
    (0x6F6FDA5E, ('pop', 'ebx')),
    (0x6F6FDA5F, ('mov', 'esp, ebp')),
    (0x6F6FDA61, ('pop', 'ebp')),
    (0x6F6FDA62, ('ret', '4')),
]


EXT = {
    "SLOT0": (0x6F6EE6D0, 0x6F6EE800),
    "BD0": (0x6F6EEBD0, 0x6F6EEC53),
    "APPLY": (0x6F6FFBF0, 0x6F6FFC75),
    "STUB": (0x6F6F2F60, 0x6F6F2F77),
    "FF420": (0x6F6FF420, 0x6F6FF994),
    "SETRECT": (0x6F6EE000, 0x6F6EE066),
    "UNION": (0x6F6F2F80, 0x6F6F3033),
    "RAW": (0x6F6FD930, 0x6F6FD94B),
    "COLD1": (0x6F6FC96A, 0x6F6FC992),
    "COLD2": (0x6F6FDA46, 0x6F6FDA65),
}

VT_CR = 0x6FA57F18
DEAD_SET = [0x6F6EE6D0, 0x6F6EEBD0, 0x6F6FFBF0, 0x6F6F2F60, 0x6F6FF420,
            0x6F6EE000, 0x6F6F2F80, 0x6F6FD930, 0x6F6FC96A, 0x6F6FDA46]

# ---------- D1 slot0 own-body＋双跳表 ----------
A_TBL = [u32(0x6F6EE7C0 + 4 * k) for k in range(9)]
B_TBL = [u32(0x6F6EE7E4 + 4 * k) for k in range(2)]
REMAP = list(rb(0x6F6EE7EC, 8))
ok1 = (seq_ok(SEQ_SLOT0) and len(SEQ_SLOT0) == 72 and SEQ_SLOT0[-1] == (0x6F6EE7BD, ("ret", "0xc"))
       and at(SEQ_SLOT0, 0x6F6EE6D3) == ("mov", "eax, dword ptr [ecx + 0x90]")
       and at(SEQ_SLOT0, 0x6F6EE6DF) == ("sub", "eax, dword ptr [ecx + 0x88]")
       and at(SEQ_SLOT0, 0x6F6EE6E5) == ("sub", "edx, dword ptr [ecx + 0x84]")
       and at(SEQ_SLOT0, 0x6F6EE719) == ("jmp", "dword ptr [eax*4 + 0x6f6ee7c0]")
       and at(SEQ_SLOT0, 0x6F6EE786) == ("movzx", "eax, byte ptr [eax + 0x6f6ee7ec]")
       and at(SEQ_SLOT0, 0x6F6EE78D) == ("jmp", "dword ptr [eax*4 + 0x6f6ee7e4]")
       and at(SEQ_SLOT0, 0x6F6EE7AC) == ("cmp", "ecx, -1")
       and at(SEQ_SLOT0, 0x6F6EE7B1) == ("call", "0x6f6eebd0")
       and at(SEQ_SLOT0, 0x6F6EE7BA) == ("xor", "eax, eax")
       and A_TBL == [0x6F6EE720, 0x6F6EE72B, 0x6F6EE72B, 0x6F6EE73E, 0x6F6EE73E,
                     0x6F6EE751, 0x6F6EE751, 0x6F6EE751, 0x6F6EE751]
       and B_TBL == [0x6F6EE794, 0x6F6EE7A1] and REMAP == [0, 0, 0, 0, 1, 1, 1, 1]
       and rb(0x6F6EE7F4, 12) == b"\xcc" * 12
       and rb(0x6F6EE6CE, 2) == b"\xcc\xcc"
       and u32(0x6F6EE6D0 - 4 + 4) == u32(0x6F6EE6D0))
check("D1.slot0_selector", ok1,
      "**FUN_6f6ee6d0 own-body 全形＝CRegion vt slot0 矩形失效选择器**＝代码段 [0x6f6ee6d0,0x6f6ee7c0) "
      + bc(SEQ_SLOT0) + "·`55 8b ec`·ret 0xc·前 2 int3＝thiscall (ecx=this, [ebp+8]=子码, [ebp+0xc]=旗1, "
      "[ebp+0x10]=旗2)＝前段宽高判定（eax=[+0x90]−[+0x88]·edx=[+0x8c]−[+0x84]＝矩形域组 [+0x84..+0x90] 16B·"
      "movdqu 形）＝**双跳表数据区 [0x6f6ee7c0,0x6f6ee800) 64B**＝A 表 9 项（eax=[ebp+8]≤8）[0x6f6ee720,0x72b×2,"
      "0x73e×2,0x751×4]＝B 表 dword 2 项 [0x6f6ee794,0x6f6ee7a1]＝**byte 重映射表 8B [0,0,0,0,1,1,1,1]**"
      "（case 0..3→臂 0x794／case 4..7→臂 0x7a1·movzx 重索引交叠打包形）＝尾 cc 垫 12B＝**臂语义**＝"
      "{宽==1∧高==1→码 12/13（[ebp+0xc]≠0）}／{高==1→A' 臂＝码 8/9·10/11（[ebp+0xc]≠0）}／{其余→A 表＝"
      "case0→码 0·case1/2→码 5/2·case3/4→码 4/1·case5..8→[ebp+0x10]/[ebp+0xc] 组合码 7/3/6}＝公共出口 "
      "0x6f6ee7ac（ecx==−1→返 0·否则 call FUN_6f6eebd0(ecx=码)→ret 0xc）＝增补四十七「体头读矩形宽高域」"
      "体头读数复验·「跳表 8 臂」勘正＝A+B 双表 9+2 项＋byte 重映射（字节表交叠打包）")

# ---------- D2 FUN_6f6eebd0 执行体（唯一 caller 闭链） ----------
cBD0 = chans(0x6F6EEBD0)
ok2 = (rb(0x6F6EEBD0, 3) == b"\x55\x8b\xec" and rb(0x6F6EEBD0 - 2, 2) == b"\xcc\xcc"
       and rb(0x6F6EEC53, 13) == b"\xcc" * 13
       and cBD0["e8"] == [0x6F6EE722, 0x6F6EE763, 0x6F6EE7B1]
       and cBD0["e9"] == [] and cBD0["push"] == [] and cBD0["lit"] == [] and cBD0["rva"] == []
       and all(0x6F6EE6D0 <= x < 0x6F6EE7C0 for x in cBD0["e8"]))
check("D2.op_executor", ok2,
      "**FUN_6f6eebd0 extent 站级＋唯一 caller 闭链**＝[0x6f6eebd0,0x6f6eec53) 131B/35 条·`55 8b ec`·尾 "
      "ret·前 2 int3·尾 13 int3→0x6f6eec60＝**操作码执行体**（slot0 各臂唯一 callee·码 0..13→行为映射）＝"
      "E8 恰 3 " + hl(cBD0["e8"]) + "（0x6f6ee722∈slot0 case0 臂／0x6f6ee763∈slot0 case5..8 臂／0x6f6ee7b1∈"
      "slot0 公共出口＝三站全落 FUN_6f6ee6d0 代码段 [0x6f6ee6d0,0x6f6ee7c0)）＝e9/push/lit/rva 全零＝"
      "**唯一 caller＝vt slot0 ⇒ 死码（静态面）**·own-body 逐句＝沿留按需")

# ---------- D3 应用体 own-body ----------
cAP = chans(0x6F6FFBF0)
ok3 = (seq_ok(SEQ_APPLY) and len(SEQ_APPLY) == 46 and SEQ_APPLY[-1] == (0x6F6FFC74, ("ret", ""))
       and at(SEQ_APPLY, 0x6F6FFBF9) == ("call", "0x6f6ecc30")
       and at(SEQ_APPLY, 0x6F6FFBFE) == ("cmp", "dword ptr [esi + 0xdc], 0")
       and at(SEQ_APPLY, 0x6F6FFC07) == ("cmp", "dword ptr [esi + 0xe0], 0")
       and at(SEQ_APPLY, 0x6F6FFC10) == ("mov", "ecx, dword ptr [esi + 0x94]")
       and at(SEQ_APPLY, 0x6F6FFC19) == ("call", "0x6f727fd0")
       and at(SEQ_APPLY, 0x6F6FFC26) == ("call", "0x6f6eee50")
       and at(SEQ_APPLY, 0x6F6FFC2B) == ("mov", "ecx, dword ptr [esi + 0xdc]")
       and at(SEQ_APPLY, 0x6F6FFC31) == ("mov", "dl, cl")
       and at(SEQ_APPLY, 0x6F6FFC36) == ("movzx", "ecx, byte ptr [ebp - 1]")
       and at(SEQ_APPLY, 0x6F6FFC4E) == ("mov", "byte ptr [ebp - 1], dl")
       and at(SEQ_APPLY, 0x6F6FFC55) == ("call", "0x6f7453f0")
       and at(SEQ_APPLY, 0x6F6FFC5A) == ("mov", "dword ptr [esi + 0xe4], eax")
       and at(SEQ_APPLY, 0x6F6FFC60) == ("cmp", "eax, -1")
       and at(SEQ_APPLY, 0x6F6FFC6A) == ("call", "0x6f746f30")
       and rb(0x6F6FFBEE, 2) == b"\x04\x00"
       and rb(0x6F6FFC75, 11) == b"\xcc" * 11 and rb(0x6F6FFC80, 3) == b"\x55\x8b\xec"
       and cAP["e8"] == [0x6F6FD96D] and cAP["e9"] == [0x6F6F2F72]
       and cAP["push"] == [] and cAP["lit"] == [] and cAP["rva"] == []
       and 0x6F6FD950 <= cAP["e8"][0] < 0x6F6FD976)
check("D3.apply_body", ok3,
      "**FUN_6f6ffbf0 own-body 逐句全形＝键值→记录查找/使能驱动**＝[0x6f6ffbf0,0x6f6ffc75) "
      + bc(SEQ_APPLY) + "·`55 8b ec sub esp,0x14`·尾 ret·裸 ret @0x6f6ffc74·尾 11 int3→0x6f6ffc80·"
      "**入口前零 int3（pre=04 00·体间无 cc 分隔＝增补四十九方法坑①既注·本刀 extent 用真体起线性解码"
      "定界）**＝语义链＝①call FUN_6f6ecc30（释放对体·增补四十九 D 既钉引用·[+0xe4] 旧句柄跟踪门）②门 "
      "[+0xdc]≠0∧[+0xe0]==0③ecx=[+0x94]→FUN_6f727fd0(·,1)（E-0300 既档站级·返管理器 edi）④FUN_6f6eee50"
      "(this,&[ebp-0x14]) 取 4 字节键→**键字节序翻转四交换站**（[ebp-4]=键→byte 翻转 dl/cl/al 三读三写"
      "→[ebp-4..-1] 逆序）⑤FUN_6f7453f0(edi,&buf,翻转键)（**E-0313 C1 join＝AddWeatherEffect 记录桩"
      "同名 callee 双参形对合 (mgr,&rect4,effectId)·effectId 字节翻转入记录既钉**）→[+0xe4]=句柄⑥句柄≠−1→"
      "FUN_6f746f30(edi,句柄,1)（**E-0313 C2 join＝EnableWeatherEffect 执行体 (mgr,句柄,使能旗)**）＝"
      "**CRegion [+0xdc] 键＝effectId 形 tag·[+0xe4]＝天气效果记录句柄**＝可达性＝E8 恰 1 " + hl(cAP["e8"])
      + "（∈FUN_6f6fd950 setter〔R181 死码邻体·增补四十七既钉〕）＋E9 恰 1 " + hl(cAP["e9"])
      + "（∈尾跳桩·本刀 D4）＝push/lit/rva 全零")

# ---------- D4 尾跳桩＋三宿主 ----------
cST = chans(0x6F6F2F60)
cSR = chans(0x6F6EE000)
cUN = chans(0x6F6F2F80)
cRW = chans(0x6F6FD930)
ok4 = (seq_ok(SEQ_STUB) and SEQ_STUB[-1] == (0x6F6F2F72, ("jmp", "0x6f6ffbf0"))
       and at(SEQ_STUB, 0x6F6F2F65) == ("call", "dword ptr [eax + 4]")
       and at(SEQ_STUB, 0x6F6F2F6A) == ("call", "0x6f6ff420")
       and rb(0x6F6F2F5E, 2) == b"\xcc\xcc" and rb(0x6F6F2F77, 9) == b"\xcc" * 9
       and cST["e8"] == [0x6F6EE05A, 0x6F6F3026, 0x6F6FD942]
       and cST["e9"] == [] and cST["push"] == [] and cST["lit"] == [] and cST["rva"] == []
       and seq_ok(SEQ_SETRECT) and SEQ_SETRECT[-1] == (0x6F6EE063, ("ret", "4"))
       and at(SEQ_SETRECT, 0x6F6EE01A) == ("call", "0x6f6ee830")
       and at(SEQ_SETRECT, 0x6F6EE052) == ("movdqu", "xmmword ptr [esi + 0x84], xmm0")
       and at(SEQ_SETRECT, 0x6F6EE05A) == ("call", "0x6f6f2f60")
       and rb(0x6F6EE066, 10) == b"\xcc" * 10
       and cSR["e8"] == [] and cSR["e9"] == [] and cSR["push"] == [] and cSR["lit"] == [] and cSR["rva"] == []
       and seq_ok(SEQ_UNION) and SEQ_UNION[-1] == (0x6F6F3030, ("ret", "8"))
       and at(SEQ_UNION, 0x6F6F2FB3) == ("call", "0x6f722d70")
       and at(SEQ_UNION, 0x6F6F3026) == ("call", "0x6f6f2f60")
       and rb(0x6F6F3033, 13) == b"\xcc" * 13
       and cUN["e8"] == [0x6F6FC974] and cUN["e9"] == [] and cUN["push"] == [] and cUN["lit"] == [] and cUN["rva"] == []
       and seq_ok(SEQ_RAW) and SEQ_RAW[-1] == (0x6F6FD948, ("ret", "4"))
       and at(SEQ_RAW, 0x6F6FD936) == ("movdqu", "xmm0, xmmword ptr [eax]")
       and at(SEQ_RAW, 0x6F6FD93A) == ("movdqu", "xmmword ptr [ecx + 0x84], xmm0")
       and at(SEQ_RAW, 0x6F6FD942) == ("call", "0x6f6f2f60")
       and rb(0x6F6FD94B, 5) == b"\xcc" * 5 and rb(0x6F6FD950, 3) == b"\x55\x8b\xec"
       and cRW["e8"] == [0x6F6FDA57] and cRW["e9"] == [] and cRW["push"] == [] and cRW["lit"] == [] and cRW["rva"] == [])
check("D4.stub_three_hosts", ok4,
      "**尾跳桩 FUN_6f6f2f60＋三宿主归容**＝桩 [0x6f6f2f60,0x6f6f2f77) " + bc(SEQ_STUB)
      + "·前 2 int3·尾 9 int3→0x6f6f2f80＝**变更通知桩**（[eax+4] slot1 虚调→call FUN_6f6ff420→尾跳 "
      "FUN_6f6ffbf0·尾跳形态＝应用体语义在此桩内完结）＝E8 恰 3 " + hl(cST["e8"]) + "＝**三宿主**＝"
      "①FUN_6f6ee000 [0x6f6ee000,0x6f6ee066) 102B/32 条＝**矩形 setter**（FUN_6f6ee830([ebp+8],1,&rect) "
      "解矩形→四 dword 比较 [+0x84..+0x90]→异则 movdqu 写新矩形→call 桩·ret 4）＝**十通道穷尽全零＝孤儿**"
      "②FUN_6f6f2f80 [0x6f6f2f80,0x6f6f3033) 179B/53 条＝**包围盒归并 setter**（FUN_6f722d70 解两入参各 "
      "(x,y)→cmovg/cmovl 合成包围盒写 [+0x84..+0x90]→宽==0 则 +1·高==0 则 +1→call 桩·ret 8）＝E8 恰 1＝"
      "0x6f6fc974③FUN_6f6fd930 [0x6f6fd930,0x6f6fd94b) 27B/8 条＝**SetRectRaw**（movdqu 读参矩形 16B 直写 "
      "[+0x84]→call 桩·ret 4·尾 5 int3→0x6f6fd950＝R181 setter 既钉邻体锚）＝E8 恰 1＝0x6f6fda57")

# ---------- D5 递归闭链两小体 ----------
cC1 = chans(0x6F6FC96A)
cC2 = chans(0x6F6FDA46)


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


ok5 = (seq_ok(SEQ_COLD1) and SEQ_COLD1[-1] == (0x6F6FC98F, ("ret", "4"))
       and SEQ_COLD1[6] == (0x6F6FC97D, ("ret", "4")) and SEQ_COLD1[7] == (0x6F6FC980, ("push", "ebp"))
       and seq_ok(SEQ_COLD2) and SEQ_COLD2[-1] == (0x6F6FDA62, ("ret", "4"))
       and rb(0x6F6FC968, 2) == b"\x58\xcc" and rb(0x6F6FC992, 14) == b"\xcc" * 14
       and rb(0x6F6FDA44, 2) == b"\x45\xcc" and rb(0x6F6FDA65, 11) == b"\xcc" * 11
       and lin_cover(0x6F6FC96A, 0x6F6FC974) and lin_cover(0x6F6FDA46, 0x6F6FDA57)
       and at(SEQ_COLD1, 0x6F6FC974) == ("call", "0x6f6f2f80")
       and at(SEQ_COLD2, 0x6F6FDA57) == ("call", "0x6f6fd930")
       and cC1["e8"] == [] and cC1["e9"] == [] and cC1["push"] == [] and cC1["lit"] == [] and cC1["rva"] == []
       and cC2["e8"] == [] and cC2["e9"] == [] and cC2["push"] == [] and cC2["lit"] == [] and cC2["rva"] == [])
check("D5.cold_closure", ok5,
      "**递归闭链两无序言小体（0x6f6fc96a 实为双体粘连＝三面）**＝体 A [0x6f6fc96a,0x6f6fc97d) 19B/7 条"
      "（movss 浮点尾段起步·**非标序言体**·前 1 int3 短垫 pre=58 cc）＝尾 call 0x6f6f2f80→ret 4＝"
      "FUN_6f6f2f80 唯一 caller·线性包含断言过（call 站 0x6f6fc974＝指令起点）＝体 B [0x6f6fc980,"
      "0x6f6fc992) 18B/7 条＝**体间零垫粘连**（ret 4 立即数后直贴 push ebp 序言＝并体形态·cc 回扫 extent "
      "含两体）＝getter 形（mov eax,[ebp+8]→mov eax,[eax]→写 [ecx+0x14c]→ret 4）＝0x6f6fda46 "
      "[0x6f6fda46,0x6f6fda65) 31B/14 条（cmovg 比较尾段起步·非标序言体·前 1 int3 短垫 pre=45 cc·单体无"
      "粘连）＝call 0x6f6fd930→ret 4＝FUN_6f6fd930 唯一 caller·线性包含断言过＝**三面十通道穷尽全零＝"
      "零引用孤儿×3＝闭链判定＝三宿主全静态死（①孤儿②③唯一 caller 零引用）⇒ 尾跳桩 FUN_6f6f2f60 死码 "
      "⇒ FUN_6f6ff420 唯一 caller 落死 ⇒ 应用体两到达（E8∈R181 setter 死码邻体＋E9∈死桩）全死＝R181"
      "「应用体非独占不入带」升级裁死**")

# ---------- D6 十通道逐体 ----------
cFF = chans(0x6F6FF420)
cS0 = chans(0x6F6EE6D0)
ok6 = (cFF["e8"] == [0x6F6F2F6A] and cFF["e9"] == [] and cFF["push"] == [] and cFF["lit"] == [] and cFF["rva"] == []
       and rb(0x6F6FF41E, 2) == b"\xcc\xcc" and rb(0x6F6FF994, 12) == b"\xcc" * 12
       and cS0["lit"] == [(".rdata", VT_CR)] and cS0["e8"] == [] and cS0["e9"] == []
       and cS0["push"] == [] and cS0["rva"] == []
       and cAP["push"] == [] and cAP["rva"] == []
       and all(x["e9"] == [] and x["push"] == [] and x["rva"] == [] for x in (cST, cSR, cUN, cRW, cBD0)))
check("D6.ten_channel_matrix", ok6,
      "**十通道逐体矩阵**＝FUN_6f6ff420 [0x6f6ff420,0x6f6ff994) 1396B/453 条·`55 8b ec`·前 2 int3·尾 12 "
      "int3→0x6f6ff9a0＝**大 callee（唯一 caller E8 恰 1 " + hl(cFF["e8"]) + "∈尾跳桩〔本刀死码〕＝调用图死码"
      "闭链·own-body 沿留不入本刀转录）**＝FUN_6f6ee6d0 可达性＝lit 恋 [('.rdata', " + hex(VT_CR) + ")]＝"
      "**仅虚表通道（vt slot0）**＝vt 指针全六节恰 2 站全落死码＋数据节零指针＝增补四十九 A 既钉引用 ⇒ "
      "虚可达闭链死＝FUN_6f6eebd0/FUN_6f6ffbf0/FUN_6f6f2f60/三宿主/两小体 e9/push/rva 全零逐体断言＝"
      "**十面静态死码逐体裁定成立**")

# ---------- D7 裁定 ----------
band_add = sum(EXT[k][1] - EXT[k][0] for k in ("SLOT0", "APPLY", "STUB", "FF420", "SETRECT", "UNION", "RAW", "COLD1", "COLD2")) \
    + (EXT["BD0"][1] - EXT["BD0"][0])
ok7 = band_add == 2366 and 3295 + 129 + band_add == 5790 and ok1 and ok2 and ok3 and ok4 and ok5 and ok6
check("D7.verdict", ok7,
      "**裁定＝R183 沿留③④闭合＝CRegion 全家族静态面死码闭链**＝本刀十一面死码＝{FUN_6f6ee6d0 304B〔含"
      "双跳表数据区 64B〕＋FUN_6f6eebd0 131B＋FUN_6f6ffbf0 133B＋FUN_6f6f2f60 23B＋FUN_6f6ff420 1396B＋"
      "FUN_6f6ee000 102B＋FUN_6f6f2f80 179B＋FUN_6f6fd930 27B＋0x6f6fc96a 双体粘连 40B＋0x6f6fda46 31B}＝"
      "**十一面 2366B**＝**死码带并账＝自 R181 二十体 3295B 基＋R183 两体 129B（FUN_6f6ea9f0 93B/FUN_6f6ecc00 "
      "36B·R183 未并账·本刀代并）＋本刀十一面 2366B＝三十三体 5790B**＝**语义正名＝CRegion＝天气效果区域对象**"
      "（[+0x84..+0x90] 矩形域组／[+0x94] 天气效果管理器＝E-0313 同域／[+0xdc] 键＝effectId 形 tag／[+0xe4] "
      "记录句柄·E-0313 C1/C2 同名 callee 双参形对合）＝**与增补四十九 A「CRegion 对象静态面无活构造路」"
      "全自洽**（构造体/名字拷贝/setter/拆卸体/清零体/释放对＝增补四十七/四十九既钉·本刀补矩形 setter 层"
      "三体＋应用体＋尾跳桩＋slot0＋执行体＝vt 通道全死）＝方法坑实录＝①FUN_6f6ffbf0 入口前零 int3（pre="
      "04 00）＝cc 回扫假宿主形态·extent 真体线性定界②小体非标序言体（movss/cmovg 尾段起步·前 1 int3 "
      "短垫）＝cc 回扫宿主经线性包含验证为真＋0x6f6fc96a 双体粘连（ret 4 零垫直贴次体序言＝并体形态再现）"
      "③slot0「跳表 8 臂」勘正＝A 表 9 项＋B 表 2 项＋byte 重映射 8B 交叠打包④.reloc 节 RVA 巧合假阳性"
      "（0x6f6ee000＝页 RVA·通道扫描排除 .reloc）＝声明性盲区同增补四十三 D3（运行期算术合成地址不在静态通道）")

# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  E-0313 C1/C2 join＝FUN_6f7453f0（AddWeatherEffect 记录桩·mgr,&rect4,effectId 双参形对合·effectId "
     "字节翻转入记录）/FUN_6f746f30（EnableWeatherEffect 执行体）＝应用体语义域同族")
emit("  FUN_6f6ecc30＝增补四十九 D 既钉引用（释放对体·[+0xe4] 门）；FUN_6f6fd950＝R181 增补四十七既钉（setter·"
     "死码邻体）；FUN_6f727fd0＝E-0300 既档站级；FUN_6f6ea9f0/FUN_6f6ecc00＝R183 既钉（本刀代并带账 129B）")
emit("  沿留＝FUN_6f6ff420 own-body（1396B/453 条·调用图死码·大体裁定不入本刀转录）；FUN_6f6eebd0 own-body "
     "（131B/35 条·操作码→行为映射）；FUN_6f6ee830/FUN_6f6eee50/FUN_6f722d70＝存活 callee 站级（带外 caller "
     "在档）＝按需；R183 沿留①②⑤⑥⑦⑧⑨原样")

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
