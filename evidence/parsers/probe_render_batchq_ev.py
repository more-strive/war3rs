# -*- coding: utf-8 -*-
# R225 探针（RENDER-BATCHQ-EV·probe_render_batchq_ev.py）：e0291 未决2 闭合
# ＝q2 walker FUN_6f138210 分派面真界复钉（189B ret_true_pad＋跳表数据面勘正＋qsort IAT 名定谳）
# ＋case1..4 四体 own-body 全 SEQ 逐句机读（0x6f198c00 63B/0x6f19dff0 469B/0x6f19bc20 316B/0x6f13a0b0 40B）
# ＋case5 U2 间接深度定谳（记录+0xC 直字段函数指针直呼·FFD0·非虚表槽形）＋case0 对合级复钉。
# 零桥 capstone＋PE 直读；期望值＝builder bp.py 自 recon_out2.json 机械注入（零手抄）；
# --write 出摘要 --check 复跑同哈希；零 War3.exe 启动/attach/运行期探针；全量未跑〔多窗口令〕。
import hashlib
import json
import os
import struct
import sys
from collections import OrderedDict

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_REL = os.path.join("evidence", "summaries", "render-batchq-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def hx(v):
    return "0x%x" % v


JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")
PROLOGUES = (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("6aff68"),
             bytes.fromhex("8bff8b"), bytes.fromhex("568bf1"), bytes.fromhex("538bd9"),
             bytes.fromhex("568bf9"), bytes.fromhex("578bf9"))


def walk(start, cap=40000):
    seq = []
    va = start
    rets = []
    jcc_max = 0
    while True:
        b = rb(va, 16)
        if b is None or len(b) < 1:
            return seq, va, "oob", jcc_max, rets
        if b[0] == 0xCC:
            return seq, va, "hit_cc", jcc_max, rets
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode", jcc_max, rets
        seq.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        nxt = va + ins.size
        if ins.mnemonic in JCC and ins.op_str.startswith("0x"):
            jcc_max = max(jcc_max, int(ins.op_str, 16))
        if ins.mnemonic == "ret" or (ins.mnemonic == "jmp" and ins.op_str.startswith("0x")):
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xEB:
                va = nxt
                continue
            nb = rb(nxt, 1)
            cc = 0
            while nb == bytes([0xCC]):
                cc += 1
                nb = rb(nxt + cc, 1)
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xE9:
                t = int(ins.op_str, 16)
                external = not (start <= t < nxt)
                if cc >= 1:
                    return seq, nxt, "jmp_tail_cc%d" % cc, jcc_max, rets
                if external and all(int(o, 16) < nxt for a, h, m, o in seq
                                    if m in JCC and o.startswith("0x")):
                    return seq, nxt, "jmp_tail_seamless", jcc_max, rets
                va = nxt
                continue
            rets.append(hx(ins.address))
            if jcc_max > ins.address:
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc, jcc_max, rets
            nb3 = rb(nxt, 3) or b""
            if nb3[:3] in PROLOGUES:
                return seq, nxt, "ret_seamless_prologue", jcc_max, rets
            return seq, nxt, "ret_true_pad", jcc_max, rets
        va = nxt
        if len(seq) > cap:
            return seq, va, "too_long", jcc_max, rets


def body_facts(start):
    seq, iend, kind, jmax, rets = walk(start)
    body = rb(start, iend - start)
    pre = 0
    while rb(start - pre - 1, 1) == bytes([0xCC]) and pre < 0x100:
        pre += 1
    return {"start": start, "iend": iend, "size": iend - start, "count": len(seq), "kind": kind,
            "seq": seq, "sha": hashlib.sha256(body).hexdigest(), "pre_cc": pre,
            "tail8": rb(iend, 8).hex(), "jcc_max": hx(jmax), "rets": rets}


IDX8, IDX9, IDXJ = {}, {}, {}
for _nm, _va0, _vs, _ro, _rs in secs:
    blob = data[_ro:_ro + _rs]
    n = len(blob)
    for op, idx in ((0xE8, IDX8), (0xE9, IDX9)):
        i = blob.find(bytes([op]))
        while i >= 0:
            if i <= n - 5:
                idx.setdefault(_va0 + i + 5 + struct.unpack_from("<i", blob, i + 1)[0], []).append(_va0 + i)
            i = blob.find(bytes([op]), i + 1)
    i = blob.find(b"\x0f")
    while i >= 0:
        if i <= n - 6 and 0x80 <= blob[i + 1] <= 0x8F:
            IDXJ.setdefault(_va0 + i + 6 + struct.unpack_from("<i", blob, i + 2)[0], []).append(_va0 + i)
        i = blob.find(b"\x0f", i + 1)


def dws(target):
    tb = struct.pack("<I", target)
    out = []
    for _nm, va0, _vs, ro, rs in secs:
        blob = data[ro:ro + rs]
        i = blob.find(tb)
        while i >= 0:
            if i <= len(blob) - 5:
                out.append(va0 + i)
            i = blob.find(tb, i + 1)
    return sorted(out)


def census(va):
    return OrderedDict([
        ("e8", [hx(x) for x in sorted(IDX8.get(va, []))]),
        ("e9", [hx(x) for x in sorted(IDX9.get(va, []))]),
        ("dw", [hx(x) for x in dws(va)]),
        ("jcc", [hx(x) for x in sorted(IDXJ.get(va, []))]),
    ])


def calls_of(seq):
    return [[hx(a), o] for a, h, m, o in seq if m == "call" and o.startswith("0x")]


def abs_consts(seq):
    import re
    out = []
    for a, h, m, o in seq:
        for mm in re.finditer(r"\[0x[0-9a-f]+\]", o):
            out.append([hx(a), mm.group(0)[1:-1]])
    return out


EMIT_LINES = []
CHECKS = []


def emit(s):
    EMIT_LINES.append(s)


def check(key, ok, msg):
    CHECKS.append((key, bool(ok)))
    emit("[%s] %s  %s" % ("PASS" if ok else "FAIL", key, msg))


# ---- 期望值＝builder bp.py 自 recon_out2.json 机械注入（零手抄）----
EXP = {"sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a", "disp": {"start": "0x6f138210", "iend": "0x6f1382cd", "size": 189, "count": 56, "kind": "ret_true_pad", "sha": "385a0736a2401f26361d2323a7d461db34b7362d742da0577146b8b7439a2745", "pre_cc": 7, "tail8": "8d49007982136f88", "jcc_max": "0x6f1382cb", "rets": ["0x6f1382cc"], "census": {"e8": ["0x6f13980f"], "e9": [], "dw": [], "jcc": []}, "calls": [["0x6f138281", "0x6f13a0e0"], ["0x6f13828b", "0x6f198c00"], ["0x6f138295", "0x6f19dff0"], ["0x6f13829f", "0x6f19bc20"], ["0x6f1382a9", "0x6f13a0b0"], ["0x6f1382bd", "0x6f13a9b0"]], "abs": [["0x6f138210", "0x6fbc6bc0"], ["0x6f13821b", "0x6fbc6bbc"], ["0x6f138221", "0x6fbc6bbc"], ["0x6f13822a", "0x6fbc6ba4"], ["0x6f138251", "0x6f94e42c"], ["0x6f13825c", "0x6fbc6ba4"], ["0x6f1382c3", "0x6fbc6ba4"]], "seq": [["0x6f138210", "8b0dc06bbc6f", "mov", "ecx, dword ptr [0x6fbc6bc0]"], ["0x6f138216", "ba10270000", "mov", "edx, 0x2710"], ["0x6f13821b", "3915bc6bbc6f", "cmp", "dword ptr [0x6fbc6bbc], edx"], ["0x6f138221", "0f4215bc6bbc6f", "cmovb", "edx, dword ptr [0x6fbc6bbc]"], ["0x6f138228", "33c0", "xor", "eax, eax"], ["0x6f13822a", "8915a46bbc6f", "mov", "dword ptr [0x6fbc6ba4], edx"], ["0x6f138230", "85d2", "test", "edx, edx"], ["0x6f138232", "740f", "je", "0x6f138243"], ["0x6f138234", "890c852808bd6f", "mov", "dword ptr [eax*4 + 0x6fbd0828], ecx"], ["0x6f13823b", "40", "inc", "eax"], ["0x6f13823c", "83c118", "add", "ecx, 0x18"], ["0x6f13823f", "3bc2", "cmp", "eax, edx"], ["0x6f138241", "72f1", "jb", "0x6f138234"], ["0x6f138243", "56", "push", "esi"], ["0x6f138244", "68d078136f", "push", "0x6f1378d0"], ["0x6f138249", "6a04", "push", "4"], ["0x6f13824b", "52", "push", "edx"], ["0x6f13824c", "682808bd6f", "push", "0x6fbd0828"], ["0x6f138251", "ff152ce4946f", "call", "dword ptr [0x6f94e42c]"], ["0x6f138257", "33f6", "xor", "esi, esi"], ["0x6f138259", "83c410", "add", "esp, 0x10"], ["0x6f13825c", "3935a46bbc6f", "cmp", "dword ptr [0x6fbc6ba4], esi"], ["0x6f138262", "7667", "jbe", "0x6f1382cb"], ["0x6f138264", "8b04b52808bd6f", "mov", "eax, dword ptr [esi*4 + 0x6fbd0828]"], ["0x6f13826b", "8b08", "mov", "ecx, dword ptr [eax]"], ["0x6f13826d", "83f905", "cmp", "ecx, 5"], ["0x6f138270", "7749", "ja", "0x6f1382bb"], ["0x6f138272", "ff248dd082136f", "jmp", "dword ptr [ecx*4 + 0x6f1382d0]"], ["0x6f138279", "8b480c", "mov", "ecx, dword ptr [eax + 0xc]"], ["0x6f13827c", "8bd1", "mov", "edx, ecx"], ["0x6f13827e", "8b4914", "mov", "ecx, dword ptr [ecx + 0x14]"], ["0x6f138281", "e85a1e0000", "call", "0x6f13a0e0"], ["0x6f138286", "eb33", "jmp", "0x6f1382bb"], ["0x6f138288", "8b480c", "mov", "ecx, dword ptr [eax + 0xc]"], ["0x6f13828b", "e870090600", "call", "0x6f198c00"], ["0x6f138290", "eb29", "jmp", "0x6f1382bb"], ["0x6f138292", "8b480c", "mov", "ecx, dword ptr [eax + 0xc]"], ["0x6f138295", "e8565d0600", "call", "0x6f19dff0"], ["0x6f13829a", "eb1f", "jmp", "0x6f1382bb"], ["0x6f13829c", "8b480c", "mov", "ecx, dword ptr [eax + 0xc]"], ["0x6f13829f", "e87c390600", "call", "0x6f19bc20"], ["0x6f1382a4", "eb15", "jmp", "0x6f1382bb"], ["0x6f1382a6", "8b480c", "mov", "ecx, dword ptr [eax + 0xc]"], ["0x6f1382a9", "e8021e0000", "call", "0x6f13a0b0"], ["0x6f1382ae", "eb0b", "jmp", "0x6f1382bb"], ["0x6f1382b0", "8b5014", "mov", "edx, dword ptr [eax + 0x14]"], ["0x6f1382b3", "8b4810", "mov", "ecx, dword ptr [eax + 0x10]"], ["0x6f1382b6", "8b400c", "mov", "eax, dword ptr [eax + 0xc]"], ["0x6f1382b9", "ffd0", "call", "eax"], ["0x6f1382bb", "33c9", "xor", "ecx, ecx"], ["0x6f1382bd", "e8ee260000", "call", "0x6f13a9b0"], ["0x6f1382c2", "46", "inc", "esi"], ["0x6f1382c3", "3b35a46bbc6f", "cmp", "esi, dword ptr [0x6fbc6ba4]"], ["0x6f1382c9", "7299", "jb", "0x6f138264"], ["0x6f1382cb", "5e", "pop", "esi"], ["0x6f1382cc", "c3", "ret", ""]]}, "disp_tail": {"ret_end": "0x6f1382cd", "bytes40": "8d49007982136f8882136f9282136f9c82136fa682136fb082136fcccccccccccccccc558bec83ec", "jmp_site": "0x6f138272", "jmp_op": "dword ptr [ecx*4 + 0x6f1382d0]", "table_base": "0x6f1382d0", "entries": ["0x6f138279", "0x6f138288", "0x6f138292", "0x6f13829c", "0x6f1382a6", "0x6f1382b0"]}, "iat": {"slot": "0x6f94e42c", "file_dword": "0xb5592c"}, "case0": {"start": "0x6f13a0e0", "iend": "0x6f13a139", "size": 89, "count": 34, "kind": "ret_cc7", "sha": "e99e8ebf97f45fa7e88077a0147f1236f71e8dc634cbf12b23c8882f645e2455", "pre_cc": 8, "tail8": "cccccccccccccc55", "jcc_max": "0x6f13a134", "rets": ["0x6f13a138"], "census": {"e8": ["0x6f138281", "0x6f139664"], "e9": [], "dw": [], "jcc": []}, "calls": [["0x6f13a10a", "0x6f13a510"], ["0x6f13a115", "0x6f13a140"], ["0x6f13a126", "0x6f0a3d80"], ["0x6f13a12d", "0x6f0e39e0"]], "abs": []}, "case1": {"start": "0x6f198c00", "iend": "0x6f198c3f", "size": 63, "count": 26, "kind": "ret_cc1", "sha": "1340a60bb65152e1194ba08840f46a73c5cf3b03dea665d1fb173eeff36e8e11", "pre_cc": 4, "tail8": "cc558bec568b7508", "jcc_max": "0x6f198c3c", "rets": ["0x6f198c3e"], "census": {"e8": ["0x6f13828b", "0x6f139692"], "e9": [], "dw": [], "jcc": []}, "calls": [["0x6f198c2e", "0x6f139620"]], "abs": [], "seq": [["0x6f198c00", "56", "push", "esi"], ["0x6f198c01", "57", "push", "edi"], ["0x6f198c02", "8bf9", "mov", "edi, ecx"], ["0x6f198c04", "33f6", "xor", "esi, esi"], ["0x6f198c06", "397750", "cmp", "dword ptr [edi + 0x50], esi"], ["0x6f198c09", "7631", "jbe", "0x6f198c3c"], ["0x6f198c0b", "0f57c9", "xorps", "xmm1, xmm1"], ["0x6f198c0e", "8bff", "mov", "edi, edi"], ["0x6f198c10", "8b4748", "mov", "eax, dword ptr [edi + 0x48]"], ["0x6f198c13", "8b5738", "mov", "edx, dword ptr [edi + 0x38]"], ["0x6f198c16", "8b04b0", "mov", "eax, dword ptr [eax + esi*4]"], ["0x6f198c19", "8d0c80", "lea", "ecx, [eax + eax*4]"], ["0x6f198c1c", "f30f1004ca", "movss", "xmm0, dword ptr [edx + ecx*8]"], ["0x6f198c21", "0f2ec1", "ucomiss", "xmm0, xmm1"], ["0x6f198c24", "9f", "lahf", ""], ["0x6f198c25", "f6c444", "test", "ah, 0x44"], ["0x6f198c28", "7b0c", "jnp", "0x6f198c36"], ["0x6f198c2a", "8b4cca24", "mov", "ecx, dword ptr [edx + ecx*8 + 0x24]"], ["0x6f198c2e", "e8ed09faff", "call", "0x6f139620"], ["0x6f198c33", "0f57c9", "xorps", "xmm1, xmm1"], ["0x6f198c36", "46", "inc", "esi"], ["0x6f198c37", "3b7750", "cmp", "esi, dword ptr [edi + 0x50]"], ["0x6f198c3a", "72d4", "jb", "0x6f198c10"], ["0x6f198c3c", "5f", "pop", "edi"], ["0x6f198c3d", "5e", "pop", "esi"], ["0x6f198c3e", "c3", "ret", ""]]}, "case2": {"start": "0x6f19dff0", "iend": "0x6f19e1c5", "size": 469, "count": 109, "kind": "ret_cc11", "sha": "bb857782010928d26945c60a4884b9b468d024a923d9f8fd1fee2dcaf729ddb4", "pre_cc": 46, "tail8": "cccccccccccccccc", "jcc_max": "0x6f19e1c0", "rets": ["0x6f19e1c4"], "census": {"e8": ["0x6f138295", "0x6f1396b2", "0x6f7469f2"], "e9": [], "dw": [], "jcc": []}, "calls": [["0x6f19e08b", "0x6f0a3d80"], ["0x6f19e096", "0x6f0e3ad0"], ["0x6f19e09e", "0x6f0e3a00"], ["0x6f19e0a6", "0x6f0e39e0"], ["0x6f19e0ae", "0x6f0e3970"], ["0x6f19e0b5", "0x6f0e38e0"], ["0x6f19e0bf", "0x6f0e38d0"], ["0x6f19e0ca", "0x6f0e34b0"], ["0x6f19e0eb", "0x6f1aa2b0"], ["0x6f19e180", "0x6f0e3580"], ["0x6f19e191", "0x6f19ebf0"], ["0x6f19e196", "0x6f0e3660"], ["0x6f19e1b1", "0x6f0e39e0"], ["0x6f19e1b9", "0x6f0e3970"]], "abs": [["0x6f19e00c", "0x6f95ac20"], ["0x6f19e013", "0x6fbe3fe8"], ["0x6f19e01c", "0x6f95ac20"], ["0x6f19e027", "0x6f95ac20"], ["0x6f19e032", "0x6f95ac20"], ["0x6f19e040", "0x6f95ac20"], ["0x6f19e04e", "0x6f95ac20"], ["0x6f19e059", "0x6f95ac20"], ["0x6f19e064", "0x6f95ac20"], ["0x6f19e06f", "0x6f95ac20"], ["0x6f19e086", "0x6fbe3fe8"], ["0x6f19e0f4", "0x6fbe3fb8"], ["0x6f19e101", "0x6fbe3fc8"], ["0x6f19e115", "0x6fbe3fb8"], ["0x6f19e122", "0x6fbe3fc8"], ["0x6f19e12f", "0x6fbe3fd8"]], "seq": [["0x6f19dff0", "55", "push", "ebp"], ["0x6f19dff1", "8bec", "mov", "ebp, esp"], ["0x6f19dff3", "81ecc4000000", "sub", "esp, 0xc4"], ["0x6f19dff9", "57", "push", "edi"], ["0x6f19dffa", "8bf9", "mov", "edi, ecx"], ["0x6f19dffc", "897dfc", "mov", "dword ptr [ebp - 4], edi"], ["0x6f19dfff", "83bf8800000000", "cmp", "dword ptr [edi + 0x88], 0"], ["0x6f19e006", "0f84b4010000", "je", "0x6f19e1c0"], ["0x6f19e00c", "0f280520ac956f", "movaps", "xmm0, xmmword ptr [0x6f95ac20]"], ["0x6f19e013", "a1e83fbe6f", "mov", "eax, dword ptr [0x6fbe3fe8]"], ["0x6f19e018", "0f11459c", "movups", "xmmword ptr [ebp - 0x64], xmm0"], ["0x6f19e01c", "0f280520ac956f", "movaps", "xmm0, xmmword ptr [0x6f95ac20]"], ["0x6f19e023", "0f1145ac", "movups", "xmmword ptr [ebp - 0x54], xmm0"], ["0x6f19e027", "0f280520ac956f", "movaps", "xmm0, xmmword ptr [0x6f95ac20]"], ["0x6f19e02e", "0f1145bc", "movups", "xmmword ptr [ebp - 0x44], xmm0"], ["0x6f19e032", "0f280520ac956f", "movaps", "xmm0, xmmword ptr [0x6f95ac20]"], ["0x6f19e039", "0f11856cffffff", "movups", "xmmword ptr [ebp - 0x94], xmm0"], ["0x6f19e040", "0f280520ac956f", "movaps", "xmm0, xmmword ptr [0x6f95ac20]"], ["0x6f19e047", "0f11857cffffff", "movups", "xmmword ptr [ebp - 0x84], xmm0"], ["0x6f19e04e", "0f280520ac956f", "movaps", "xmm0, xmmword ptr [0x6f95ac20]"], ["0x6f19e055", "0f11458c", "movups", "xmmword ptr [ebp - 0x74], xmm0"], ["0x6f19e059", "0f280520ac956f", "movaps", "xmm0, xmmword ptr [0x6f95ac20]"], ["0x6f19e060", "0f1145cc", "movups", "xmmword ptr [ebp - 0x34], xmm0"], ["0x6f19e064", "0f280520ac956f", "movaps", "xmm0, xmmword ptr [0x6f95ac20]"], ["0x6f19e06b", "0f1145dc", "movups", "xmmword ptr [ebp - 0x24], xmm0"], ["0x6f19e06f", "0f280520ac956f", "movaps", "xmm0, xmmword ptr [0x6f95ac20]"], ["0x6f19e076", "0f1145ec", "movups", "xmmword ptr [ebp - 0x14], xmm0"], ["0x6f19e07a", "a801", "test", "al, 1"], ["0x6f19e07c", "7512", "jne", "0x6f19e090"], ["0x6f19e07e", "83c801", "or", "eax, 1"], ["0x6f19e081", "b9b83fbe6f", "mov", "ecx, 0x6fbe3fb8"], ["0x6f19e086", "a3e83fbe6f", "mov", "dword ptr [0x6fbe3fe8], eax"], ["0x6f19e08b", "e8f05cf0ff", "call", "0x6f0a3d80"], ["0x6f19e090", "8d8d6cffffff", "lea", "ecx, [ebp - 0x94]"], ["0x6f19e096", "e8355af4ff", "call", "0x6f0e3ad0"], ["0x6f19e09b", "8d4dcc", "lea", "ecx, [ebp - 0x34]"], ["0x6f19e09e", "e85d59f4ff", "call", "0x6f0e3a00"], ["0x6f19e0a3", "8d4d9c", "lea", "ecx, [ebp - 0x64]"], ["0x6f19e0a6", "e83559f4ff", "call", "0x6f0e39e0"], ["0x6f19e0ab", "8d4d9c", "lea", "ecx, [ebp - 0x64]"], ["0x6f19e0ae", "e8bd58f4ff", "call", "0x6f0e3970"], ["0x6f19e0b3", "33c9", "xor", "ecx, ecx"], ["0x6f19e0b5", "e82658f4ff", "call", "0x6f0e38e0"], ["0x6f19e0ba", "b903000000", "mov", "ecx, 3"], ["0x6f19e0bf", "e80c58f4ff", "call", "0x6f0e38d0"], ["0x6f19e0c4", "8d8f6c010000", "lea", "ecx, [edi + 0x16c]"], ["0x6f19e0ca", "e8e153f4ff", "call", "0x6f0e34b0"], ["0x6f19e0cf", "f7879401000000020000", "test", "dword ptr [edi + 0x194], 0x200"], ["0x6f19e0d9", "7435", "je", "0x6f19e110"], ["0x6f19e0db", "8d45cc", "lea", "eax, [ebp - 0x34]"], ["0x6f19e0de", "50", "push", "eax"], ["0x6f19e0df", "8d9798010000", "lea", "edx, [edi + 0x198]"], ["0x6f19e0e5", "8d8d3cffffff", "lea", "ecx, [ebp - 0xc4]"], ["0x6f19e0eb", "e8c0c10000", "call", "0x6f1aa2b0"], ["0x6f19e0f0", "f30f6f00", "movdqu", "xmm0, xmmword ptr [eax]"], ["0x6f19e0f4", "f30f7f05b83fbe6f", "movdqu", "xmmword ptr [0x6fbe3fb8], xmm0"], ["0x6f19e0fc", "f30f6f4010", "movdqu", "xmm0, xmmword ptr [eax + 0x10]"], ["0x6f19e101", "f30f7f05c83fbe6f", "movdqu", "xmmword ptr [0x6fbe3fc8], xmm0"], ["0x6f19e109", "f30f6f4020", "movdqu", "xmm0, xmmword ptr [eax + 0x20]"], ["0x6f19e10e", "eb1f", "jmp", "0x6f19e12f"], ["0x6f19e110", "f30f6f45cc", "movdqu", "xmm0, xmmword ptr [ebp - 0x34]"], ["0x6f19e115", "f30f7f05b83fbe6f", "movdqu", "xmmword ptr [0x6fbe3fb8], xmm0"], ["0x6f19e11d", "f30f6f45dc", "movdqu", "xmm0, xmmword ptr [ebp - 0x24]"], ["0x6f19e122", "f30f7f05c83fbe6f", "movdqu", "xmmword ptr [0x6fbe3fc8], xmm0"], ["0x6f19e12a", "f30f6f45ec", "movdqu", "xmm0, xmmword ptr [ebp - 0x14]"], ["0x6f19e12f", "f30f7f05d83fbe6f", "movdqu", "xmmword ptr [0x6fbe3fd8], xmm0"], ["0x6f19e137", "8b8794010000", "mov", "eax, dword ptr [edi + 0x194]"], ["0x6f19e13d", "ba03000000", "mov", "edx, 3"], ["0x6f19e142", "8bc8", "mov", "ecx, eax"], ["0x6f19e144", "c1e802", "shr", "eax, 2"], ["0x6f19e147", "c1e903", "shr", "ecx, 3"], ["0x6f19e14a", "83e001", "and", "eax, 1"], ["0x6f19e14d", "83e101", "and", "ecx, 1"], ["0x6f19e150", "03c8", "add", "ecx, eax"], ["0x6f19e152", "8d87a4000000", "lea", "eax, [edi + 0xa4]"], ["0x6f19e158", "53", "push", "ebx"], ["0x6f19e159", "56", "push", "esi"], ["0x6f19e15a", "50", "push", "eax"], ["0x6f19e15b", "8d3449", "lea", "esi, [ecx + ecx*2]"], ["0x6f19e15e", "81c7a0000000", "add", "edi, 0xa0"], ["0x6f19e164", "8d1c8d00000000", "lea", "ebx, [ecx*4]"], ["0x6f19e16b", "03f6", "add", "esi, esi"], ["0x6f19e16d", "8b4dfc", "mov", "ecx, dword ptr [ebp - 4]"], ["0x6f19e170", "57", "push", "edi"], ["0x6f19e171", "8b8988000000", "mov", "ecx, dword ptr [ecx + 0x88]"], ["0x6f19e177", "8bc1", "mov", "eax, ecx"], ["0x6f19e179", "0fafc6", "imul", "eax, esi"], ["0x6f19e17c", "0fafcb", "imul", "ecx, ebx"], ["0x6f19e17f", "50", "push", "eax"], ["0x6f19e180", "e8fb53f4ff", "call", "0x6f0e3580"], ["0x6f19e185", "56", "push", "esi"], ["0x6f19e186", "53", "push", "ebx"], ["0x6f19e187", "8b5dfc", "mov", "ebx, dword ptr [ebp - 4]"], ["0x6f19e18a", "8bcb", "mov", "ecx, ebx"], ["0x6f19e18c", "68b83fbe6f", "push", "0x6fbe3fb8"], ["0x6f19e191", "e85a0a0000", "call", "0x6f19ebf0"], ["0x6f19e196", "e8c554f4ff", "call", "0x6f0e3660"], ["0x6f19e19b", "8d8d6cffffff", "lea", "ecx, [ebp - 0x94]"], ["0x6f19e1a1", "c70700000000", "mov", "dword ptr [edi], 0"], ["0x6f19e1a7", "c783a400000000000000", "mov", "dword ptr [ebx + 0xa4], 0"], ["0x6f19e1b1", "e82a58f4ff", "call", "0x6f0e39e0"], ["0x6f19e1b6", "8d4dcc", "lea", "ecx, [ebp - 0x34]"], ["0x6f19e1b9", "e8b257f4ff", "call", "0x6f0e3970"], ["0x6f19e1be", "5e", "pop", "esi"], ["0x6f19e1bf", "5b", "pop", "ebx"], ["0x6f19e1c0", "5f", "pop", "edi"], ["0x6f19e1c1", "8be5", "mov", "esp, ebp"], ["0x6f19e1c3", "5d", "pop", "ebp"], ["0x6f19e1c4", "c3", "ret", ""]]}, "case3": {"start": "0x6f19bc20", "iend": "0x6f19bd5c", "size": 316, "count": 100, "kind": "ret_cc4", "sha": "a165f60ddd9ec58498c4c744e9aac575be3fd8d464cd2297f539e37c340929e3", "pre_cc": 11, "tail8": "cccccccc558bec8b", "jcc_max": "0x6f19bd56", "rets": ["0x6f19bd55", "0x6f19bd5b"], "census": {"e8": ["0x6f13829f", "0x6f1396d2"], "e9": [], "dw": [], "jcc": []}, "calls": [["0x6f19bc33", "0x6f0e38e0"], ["0x6f19bc3d", "0x6f0e38d0"], ["0x6f19bc65", "0x6f0e35b0"], ["0x6f19bc9b", "0x6f0e3550"], ["0x6f19bcbf", "0x6f0e36d0"], ["0x6f19bcd4", "0x6f0e3710"], ["0x6f19bce9", "0x6f0e36d0"], ["0x6f19bcfe", "0x6f0e3710"], ["0x6f19bd17", "0x6f0e3710"], ["0x6f19bd24", "0x6f0e34b0"], ["0x6f19bd29", "0x6f0e3540"], ["0x6f19bd2e", "0x6f0e36c0"], ["0x6f19bd43", "0x6f0e3640"], ["0x6f19bd48", "0x6f0e3670"]], "abs": [], "seq": [["0x6f19bc20", "53", "push", "ebx"], ["0x6f19bc21", "56", "push", "esi"], ["0x6f19bc22", "8bf1", "mov", "esi, ecx"], ["0x6f19bc24", "57", "push", "edi"], ["0x6f19bc25", "8b4614", "mov", "eax, dword ptr [esi + 0x14]"], ["0x6f19bc28", "3b4610", "cmp", "eax, dword ptr [esi + 0x10]"], ["0x6f19bc2b", "0f8425010000", "je", "0x6f19bd56"], ["0x6f19bc31", "33c9", "xor", "ecx, ecx"], ["0x6f19bc33", "e8a87cf4ff", "call", "0x6f0e38e0"], ["0x6f19bc38", "b903000000", "mov", "ecx, 3"], ["0x6f19bc3d", "e88e7cf4ff", "call", "0x6f0e38d0"], ["0x6f19bc42", "8b5638", "mov", "edx, dword ptr [esi + 0x38]"], ["0x6f19bc45", "8d8e28010000", "lea", "ecx, [esi + 0x128]"], ["0x6f19bc4b", "6a00", "push", "0"], ["0x6f19bc4d", "6a00", "push", "0"], ["0x6f19bc4f", "6a14", "push", "0x14"], ["0x6f19bc51", "8d420c", "lea", "eax, [edx + 0xc]"], ["0x6f19bc54", "50", "push", "eax"], ["0x6f19bc55", "6a00", "push", "0"], ["0x6f19bc57", "6a00", "push", "0"], ["0x6f19bc59", "6a00", "push", "0"], ["0x6f19bc5b", "51", "push", "ecx"], ["0x6f19bc5c", "8b4e34", "mov", "ecx, dword ptr [esi + 0x34]"], ["0x6f19bc5f", "6a00", "push", "0"], ["0x6f19bc61", "6a00", "push", "0"], ["0x6f19bc63", "6a14", "push", "0x14"], ["0x6f19bc65", "e84679f4ff", "call", "0x6f0e35b0"], ["0x6f19bc6a", "8b5614", "mov", "edx, dword ptr [esi + 0x14]"], ["0x6f19bc6d", "8b4e10", "mov", "ecx, dword ptr [esi + 0x10]"], ["0x6f19bc70", "3bd1", "cmp", "edx, ecx"], ["0x6f19bc72", "730b", "jae", "0x6f19bc7f"], ["0x6f19bc74", "2bca", "sub", "ecx, edx"], ["0x6f19bc76", "8d0c4d02000000", "lea", "ecx, [ecx*2 + 2]"], ["0x6f19bc7d", "eb0e", "jmp", "0x6f19bc8d"], ["0x6f19bc7f", "8b4604", "mov", "eax, dword ptr [esi + 4]"], ["0x6f19bc82", "2bc2", "sub", "eax, edx"], ["0x6f19bc84", "03c1", "add", "eax, ecx"], ["0x6f19bc86", "8d0c4502000000", "lea", "ecx, [eax*2 + 2]"], ["0x6f19bc8d", "8b4648", "mov", "eax, dword ptr [esi + 0x48]"], ["0x6f19bc90", "8d0490", "lea", "eax, [eax + edx*4]"], ["0x6f19bc93", "8bd1", "mov", "edx, ecx"], ["0x6f19bc95", "50", "push", "eax"], ["0x6f19bc96", "b904000000", "mov", "ecx, 4"], ["0x6f19bc9b", "e8b078f4ff", "call", "0x6f0e3550"], ["0x6f19bca0", "33ff", "xor", "edi, edi"], ["0x6f19bca2", "39befc000000", "cmp", "dword ptr [esi + 0xfc], edi"], ["0x6f19bca8", "0f8695000000", "jbe", "0x6f19bd43"], ["0x6f19bcae", "33db", "xor", "ebx, ebx"], ["0x6f19bcb0", "8b8620010000", "mov", "eax, dword ptr [esi + 0x120]"], ["0x6f19bcb6", "8b04b8", "mov", "eax, dword ptr [eax + edi*4]"], ["0x6f19bcb9", "f7d0", "not", "eax"], ["0x6f19bcbb", "a801", "test", "al, 1"], ["0x6f19bcbd", "742a", "je", "0x6f19bce9"], ["0x6f19bcbf", "e80c7af4ff", "call", "0x6f0e36d0"], ["0x6f19bcc4", "8b8628010000", "mov", "eax, dword ptr [esi + 0x128]"], ["0x6f19bcca", "51", "push", "ecx"], ["0x6f19bccb", "8bcc", "mov", "ecx, esp"], ["0x6f19bccd", "8901", "mov", "dword ptr [ecx], eax"], ["0x6f19bccf", "b901000000", "mov", "ecx, 1"], ["0x6f19bcd4", "e8377af4ff", "call", "0x6f0e3710"], ["0x6f19bcd9", "51", "push", "ecx"], ["0x6f19bcda", "8bc4", "mov", "eax, esp"], ["0x6f19bcdc", "b902000000", "mov", "ecx, 2"], ["0x6f19bce1", "c70000000000", "mov", "dword ptr [eax], 0"], ["0x6f19bce7", "eb2e", "jmp", "0x6f19bd17"], ["0x6f19bce9", "e8e279f4ff", "call", "0x6f0e36d0"], ["0x6f19bcee", "8b8628010000", "mov", "eax, dword ptr [esi + 0x128]"], ["0x6f19bcf4", "51", "push", "ecx"], ["0x6f19bcf5", "8bcc", "mov", "ecx, esp"], ["0x6f19bcf7", "8901", "mov", "dword ptr [ecx], eax"], ["0x6f19bcf9", "b902000000", "mov", "ecx, 2"], ["0x6f19bcfe", "e80d7af4ff", "call", "0x6f0e3710"], ["0x6f19bd03", "0fb6862b010000", "movzx", "eax, byte ptr [esi + 0x12b]"], ["0x6f19bd0a", "51", "push", "ecx"], ["0x6f19bd0b", "8bcc", "mov", "ecx, esp"], ["0x6f19bd0d", "c1e018", "shl", "eax, 0x18"], ["0x6f19bd10", "8901", "mov", "dword ptr [ecx], eax"], ["0x6f19bd12", "b901000000", "mov", "ecx, 1"], ["0x6f19bd17", "e8f479f4ff", "call", "0x6f0e3710"], ["0x6f19bd1c", "8b8e00010000", "mov", "ecx, dword ptr [esi + 0x100]"], ["0x6f19bd22", "03cb", "add", "ecx, ebx"], ["0x6f19bd24", "e88777f4ff", "call", "0x6f0e34b0"], ["0x6f19bd29", "e81278f4ff", "call", "0x6f0e3540"], ["0x6f19bd2e", "e88d79f4ff", "call", "0x6f0e36c0"], ["0x6f19bd33", "47", "inc", "edi"], ["0x6f19bd34", "83c318", "add", "ebx, 0x18"], ["0x6f19bd37", "3bbefc000000", "cmp", "edi, dword ptr [esi + 0xfc]"], ["0x6f19bd3d", "0f826dffffff", "jb", "0x6f19bcb0"], ["0x6f19bd43", "e8f878f4ff", "call", "0x6f0e3640"], ["0x6f19bd48", "e82379f4ff", "call", "0x6f0e3670"], ["0x6f19bd4d", "b801000000", "mov", "eax, 1"], ["0x6f19bd52", "5f", "pop", "edi"], ["0x6f19bd53", "5e", "pop", "esi"], ["0x6f19bd54", "5b", "pop", "ebx"], ["0x6f19bd55", "c3", "ret", ""], ["0x6f19bd56", "5f", "pop", "edi"], ["0x6f19bd57", "5e", "pop", "esi"], ["0x6f19bd58", "33c0", "xor", "eax, eax"], ["0x6f19bd5a", "5b", "pop", "ebx"], ["0x6f19bd5b", "c3", "ret", ""]]}, "case4": {"start": "0x6f13a0b0", "iend": "0x6f13a0d8", "size": 40, "count": 18, "kind": "jmp_tail_cc8", "sha": "a22129627f7a112722644fff59941ea2e6cac84aa352a5fe113ea0bf8aa627c6", "pre_cc": 4, "tail8": "cccccccccccccccc", "jcc_max": "0x6f04f1a0", "rets": [], "census": {"e8": ["0x6f1382a9", "0x6f1396f9"], "e9": [], "dw": [], "jcc": []}, "calls": [["0x6f13a0ba", "0x6f04f200"]], "abs": [], "seq": [["0x6f13a0b0", "53", "push", "ebx"], ["0x6f13a0b1", "8bd9", "mov", "ebx, ecx"], ["0x6f13a0b3", "56", "push", "esi"], ["0x6f13a0b4", "57", "push", "edi"], ["0x6f13a0b5", "8b731c", "mov", "esi, dword ptr [ebx + 0x1c]"], ["0x6f13a0b8", "8bce", "mov", "ecx, esi"], ["0x6f13a0ba", "e84151f1ff", "call", "0x6f04f200"], ["0x6f13a0bf", "ff7318", "push", "dword ptr [ebx + 0x18]"], ["0x6f13a0c2", "8bf8", "mov", "edi, eax"], ["0x6f13a0c4", "8d5664", "lea", "edx, [esi + 0x64]"], ["0x6f13a0c7", "8b730c", "mov", "esi, dword ptr [ebx + 0xc]"], ["0x6f13a0ca", "8bcf", "mov", "ecx, edi"], ["0x6f13a0cc", "ffd6", "call", "esi"], ["0x6f13a0ce", "8bcf", "mov", "ecx, edi"], ["0x6f13a0d0", "5f", "pop", "edi"], ["0x6f13a0d1", "5e", "pop", "esi"], ["0x6f13a0d2", "5b", "pop", "ebx"], ["0x6f13a0d3", "e9c850f1ff", "jmp", "0x6f04f1a0"]]}, "archive": ["查库先行＝四地址族＋分派体批量 grep（docs/evidence/＋evidence/summaries/）：6f198c00 9 命中／6f19dff0 29／6f19bc20 14／6f13a0b0 8／6f138210 16＝own-body 全 SEQ 零在档（命中均为他域引用/伪码定性/ census 行）＝本刀四体 own-body 全新登记", "e0282 A 节＝场景图走查器拓扑（FUN_6f139620 全尸）：+0xdc→6f198c00／+0xe8→6f19dff0／+0xf4→6f19bc20／可见清单→6f13a0b0＝本刀 caller 站机读 {0x6f139692/0x6f1396b2/0x6f1396d2/0x6f1396f9} 与其档文附加列表对合（容纳性沿其「全尸」既档·own-body 不重落）", "e0282「FUN_6f19dff0（实例装配，2437B）与 FUN_6f198c00（382B）全尸入档」量纲勘正（读法精化·历史节原文不回改）＝e0282a raw batch_decompile 伪码字符数机读 0x6f19dff0=2437／0x6f198c00=382 逐位同值＝「B」＝伪码字符数口径（R224「1014B/1169B」同约定）；本刀 63B/469B＝体内字节数机读＝两量纲零冲突", "e0235 勘正（bo）＝6f198c00 非「PREM 可见度门」＝发射器遍历门（[ECX+0x50] 计数×[+0x48] 索引带→[+0x38]+id·0x28 记录 float!=0 门→FUN_6f139620）＝本刀 SEQ 逐站机械对合全符（ucomiss+lahf+test ah,0x44 奇偶门形＝float!=0 的机读实现）", "e0235 定性（bo）＝6f19dff0 模型绘制前态准备（12 float 恒等 3×4+6f0a3d80 一次门 DAT_6fbe3fe8 bit0+设备状态族+全局矩阵带 DAT_6fbe3fb8..fe4）＝本刀 calls 14 站+abs 16 全对合；e0254 事实B（6f1aa2b0 B=&edi+0x198→拷 DAT_6fbe3fb8→6f19ebf0(&DAT_6fbe3fb8,…)）＝本刀 calls {0x6f19e0eb→0x6f1aa2b0, 0x6f19e191→0x6f19ebf0} 对合；e0326（0x6f19dff0→0x6f19ebf0 渲染与排序）对合", "e0235 绘制体＝6f19bc20（[+0x14]==[+0x10] 无段直接返回 0；6f0e38e0(0) 顶点格式/6f0e38d0(3) 拓扑 strip/6f0e35b0 开批）＝本刀双 ret 臂+calls 14 站机械对合；E-0268 槽族既档引用（FUN_6f0e3550=槽27/FUN_6f0e3540=槽28/FUN_6f0e3640=槽29·e0268.md L57 在档）＝本刀 case3 calls 含三站＝核引用即闭（既档引用面④）", "e0265 档文「q2 型分派 0=FUN_6f13a0e0 模型/4=FUN_6f13a0b0/1,2,3=0x6f19 带体/5=函数指针直呼」＝case5 直呼读法与档文对合；e0291 事实②「记录自身 vt+0xc 虚调」＝本刀机读精化（详见 narrative）", "E-0274 事实④ 比较器 FUN_6f1378d0 既证＝本刀 qsort 栈参站 0x6f138244 push 0x6f1378d0 对合（引用即闭·不重落）；事实① flush 链 caller 站 0x6f13980f∈FUN_6f139800 对合", "既档引用面⑤（设备三提交 GL 调用形=计划步承载·E-0268 既档）＝核引用即闭：e0268.md 槽 18..32 提交族在档（槽27/28/29 token 机读 grep 命中）＝本刀零重开取证"], "narrative": ["未决2 闭合＝q2 类型码 1..4 四体 own-body 全 SEQ 逐句机读复钉＋case5 虚调间接深度定谳（零桥 capstone＋PE 直读·零 REA job·零 War3.exe 启动/attach/运行期探针·零视觉判读）", "R1 分派体 FUN_6f138210 真界 [0x6f138210,0x6f1382cd) 189B/56 ret_true_pad（唯一 ret@0x6f1382cc·jcc_max=0x6f1382cb<ret＝真尾机械判据·无越体 jcc）＝recon 首跑 hit_cc@217B 伪界勘正＝ret 后 3B 垫 8d4900＋跳表数据 24B［0x6f1382d0,0x6f1382e8)＋8×cc＋次函序言 558bec@0x6f1382f0（lesson 144「ret 后随跳转表吞表过尾」形·真尾勘正刀形）", "R1 分派体域锚全机读＝[0x6fbc6bc0] 记录基（mov ecx 载入）／0x2710 预算常量（mov edx,0x2710@0x6f138216）／cmp+cmovb [0x6fbc6bbc]（min 截断形）／mov [0x6fbc6ba4] 快照提交（三 abs 站 0x6f13822a/0x6f13825c/0x6f1382c3）／表带写 [eax*4+0x6fbd0828] 0x18 步（add ecx,0x18@0x6f13823c）＝R224 消费注记域锚逐项对合", "R1 qsort 站＝0x6f13824c push 0x6fbd0828／0x6f13824b push 4（元素 4B）／0x6f138244 push 0x6f1378d0（比较器 E-0274 既证）＋0x6f138251 call dword ptr [0x6f94e42c]＝IAT 槽名定谳＝**qsort**（未绑定 file_dword=0xb5592c→Hint/Name hint=0x0704 name=qsort·机读零推断）", "R1 分派形状＝表槽读 [esi*4+0x6fbd0828]→记录指针 eax→mov ecx,[eax] 类型码→cmp ecx,5@0x6f13826d→ja 0x6f1382bb（>5 直落共享尾＝越界不分发）→jmp dword ptr [ecx*4+0x6f1382d0]@0x6f138272 跳表派发＝六臂 {0x6f138279,0x6f138288,0x6f138292,0x6f13829c,0x6f1382a6,0x6f1382b0} 全落体内区间机读验证；臂序＝call＋jmp 0x6f1382bb（回共享尾）＝与 batch.rs q2_dispatch 六 case {0..5}＋q2_walk_plan 越界 case=None 留步语义逐项对合", "R1 case5 U2 定谳＝臂 0x6f1382b0 四站机读 {mov edx,[eax+0x14]／mov ecx,[eax+0x10]／mov eax,[eax+0xc]／call eax(FFD0)}：eax=记录指针（表槽一 deref@0x6f138264）→call 靶=[记录+0xC] 字段直载＝**间接深度＝2 级内存 deref（表槽→记录；记录+0xC→函数指针）＋call 经寄存器 FFD0＝非虚表槽形**（虚表形应有 mov ,[eax] vt 载入＋call [vt+0xc] 二级 deref——机读无此形）；e0291 事实②「记录自身 vt+0xc 虚调」读法精化＝**记录 +0xC 直字段函数指针直呼**（历史节原文不回改；e0265「5=函数指针直呼」档文对合✓）＝类型 5 记录布局机读形 {+0xC=函数指针,+0x10=ecx 参,+0x14=edx 参·寄存器传参无栈参}；类型 1..4 记录布局 {+0xC=this 对象}＝同偏移异布局按类型码分域（纯机读·业务名沿留）", "R2 case1 0x6f198c00 真界 [0x6f198c00,0x6f198c3f) 63B/26 ret_cc1＝发射器遍历门机读全形：[edi+0x50] 计数门（cmp@0x6f198c06 jbe）→[edi+0x48] 索引带 [eax+esi*4]→[edi+0x38] 基×0x28 步（lea ecx,[eax+eax*4]→[edx+ecx*8]=×40）→ucomiss xmm0,xmm1+lahf+test ah,0x44（jnp 跳过＝float!=0 奇偶门）→记录+0x24→call 0x6f139620@0x6f198c2e（走查器递归·e0282 callers 对合）＝与 e0235 勘正文逐项对合", "R3 case2 0x6f19dff0 真界 [0x6f19dff0,0x6f19e1c5) 469B/109 ret_cc11＝calls 14 站 {0x6f0a3d80 一次门,0x6f0e3ad0,0x6f0e3a00,0x6f0e39e0×2,0x6f0e3970×2,0x6f0e38e0,0x6f0e38d0,0x6f0e34b0,0x6f1aa2b0@0x6f19e0eb,0x6f0e3580,0x6f19ebf0@0x6f19e191,0x6f0e3660}＝e0235 设备状态族+e0254 事实B+e0326 全对合；abs 16 站＝[0x6f95ac20]×9（.rdata 常量池机读 dword=0x3f800000=1.0f）+[0x6fbe3fe8]×2（一次门旗 bit0）+全局带 {0x6fbe3fb8,0x6fbe3fc8,0x6fbe3fd8}（DAT_6fbe3fb8..fe4 12 浮点带写面）＝e0254「恒等 4×4 局部→拷全局 12 浮点」机读形", "R4 case3 0x6f19bc20 真界 [0x6f19bc20,0x6f19bd5c) 316B/100 ret_cc4＝双 ret 臂（主臂 mov eax,1@0x6f19bd4d→ret@0x6f19bd55；早退臂 je 0x6f19bd56→xor eax,eax→ret@0x6f19bd5b＝[+0x14]==[+0x10] 无段返回 0·e0235 档文对合）＝calls 14 站 {0x6f0e38e0(ecx=0) 顶点格式,0x6f0e38d0(ecx=3) 拓扑 strip,0x6f0e35b0 开批,0x6f0e3550(ecx=4)=**槽27**,0x6f0e3540=**槽28**,0x6f0e3640=**槽29**,0x6f0e36d0×2,0x6f0e3710×3,0x6f0e34b0,0x6f0e36c0,0x6f0e3670 尾}＝E-0268 槽族既档引用面核引用即闭（e0268.md L57 槽27/28/29 token 在档）", "R5 case4 0x6f13a0b0 真界 [0x6f13a0b0,0x6f13a0d8) 40B/18 jmp_tail_cc8＝包装臂形：[ebx+0x1c]→call 0x6f04f200@0x6f13a0ba（取）→push [ebx+0x18]→call esi（esi=[ebx+0xc]＝对象字段函数指针直呼·与 case5 同族字段直呼形）→尾跳 0x6f04f1a0@0x6f13a0d3（元素释放原语·R223/R221 既档引用即闭）＝caller 双站 {0x6f1382a9 分派臂,0x6f1396f9∈走查器可见清单} 对合 e0282", "R6 case0 0x6f13a0e0 对合级复钉（E-0274 域·own-body 细节不重落）＝真界 [0x6f13a0e0,0x6f13a139) 89B/34 ret_cc7·caller 双站 {0x6f138281 分派臂,0x6f139664∈走查器}；分派臂 0 前奏机读 {mov ecx,[eax+0xc]→mov edx,ecx→mov ecx,[ecx+0x14]→call}＝this=[对象+0x14] edx=对象（E-0274 消费形对合候选·归属其域）", "caller 站总表（IDX8 机读）＝6f13a0e0←{0x6f138281,0x6f139664}／6f198c00←{0x6f13828b,0x6f139692}／6f19dff0←{0x6f138295,0x6f1396b2,0x6f7469f2}／6f19bc20←{0x6f13829f,0x6f1396d2}／6f13a0b0←{0x6f1382a9,0x6f1396f9}／6f138210←{0x6f13980f∈FUN_6f139800 事实① 链}＝四站 0x6f1396xx∈走查器体（容纳性沿 e0282 全尸既档）＝分派臂站址逐位对合 batch.rs Q2_DISPATCH 表（case0..4 五 E8 站＋case5 FFD0）", "沿留移交（第 226 轮起·按需域窗）＝①case2 第三 caller 0x6f7469f2 业务名（0x6f746xxx 域）②q2 记录类型分域布局业务名（类型 5 {+0xC fn,+0x10,+0x14}／类型 1..4 {+0xC=this}·记录域窗）③case0 own-body 细节＝E-0274 域（本刀 extent/census 对合）④1.0f 常量池 0x6f95ac20 槽位族与 case2 九站消费语义（按需）⑤qsort CRT 绑定面（0x6f94e42c=msvcrt qsort·hint 0x0704·绑定运行期零取证）⑥R224 沿留③ qsort 等键序承原样（产品稳定排序=确定性选择非钉值）＝承原样＝R224 沿留④⑤既档引用面本刀核引用闭合、⑥承原样；**e0291 未决2 就此闭合**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R225 节「e0291 未决2 就此闭合」句核落库＝提交后收班"]}

VA = {"disp": 0x6F138210, "case0": 0x6F13A0E0, "case1": 0x6F198C00,
      "case2": 0x6F19DFF0, "case3": 0x6F19BC20, "case4": 0x6F13A0B0}
NAMES = {"disp": "FUN_6f138210 q2 walker", "case0": "FUN_6f13a0e0 case0(E-0274 域)",
         "case1": "FUN_6f198c00 case1 发射器遍历门", "case2": "FUN_6f19dff0 case2 实例装配/前态准备",
         "case3": "FUN_6f19bc20 case3 可见性缓存/粒子带", "case4": "FUN_6f13a0b0 case4 包装臂"}


def facts_equal(f, A, with_seq=True):
    sq = [(hx(a), h, m, o) for a, h, m, o in f["seq"]]
    good = (f["size"] == A["size"] and f["count"] == A["count"] and f["kind"] == A["kind"]
            and f["pre_cc"] == A["pre_cc"] and f["sha"] == A["sha"] and f["tail8"] == A["tail8"]
            and f["jcc_max"] == A["jcc_max"] and f["rets"] == A["rets"]
            and int(f["jcc_max"], 16) < f["iend"])
    if with_seq:
        good = good and sq == [tuple(x) for x in A["seq"]]
    return good, sq


def cens_equal(f, A):
    c = census(int(A["start"], 16))
    return dict(c) == dict(A["census"]), c


def calls_equal(f, A):
    return calls_of(f["seq"]) == [list(x) for x in A["calls"]]


def abs_equal(f, A):
    return abs_consts(f["seq"]) == [list(x) for x in A["abs"]]


def pin(sq, site, mn, op):
    return any(t[0] == site and t[2] == mn and t[3] == op for t in sq)


emit("[S0] 目标＝Game.dll sha256 " + GAME_DLL_SHA256 + "＝动前实跑一致；零桥 capstone＋PE 直读；期望值＝bp.py 自 recon_out2.json 机械注入；本窗＝R225 取证窗（e0291 未决2 闭合）")

# ================= R1 分派体 FUN_6f138210 =================
emit("")
emit("[R1] 分派体 " + NAMES["disp"] + "＝真界 189B/56 ret_true_pad（recon hit_cc@217B 伪界勘正＝ret 后 3B 垫＋跳表 24B＋cc16＋次函序言）")
A = EXP["disp"]
f = body_facts(VA["disp"])
ok, sq = facts_equal(f, A)
check("R1.disp_extent", ok,
      "extent [%s,%s) %dB/%d %s·pre_cc=%d·sha 复钉·jcc_max=%s<ret 0x6f1382cc＝真尾机械判据（无越体 jcc）·SEQ 逐元组全符" % (
          A["start"], A["iend"], A["size"], A["count"], A["kind"], A["pre_cc"], A["jcc_max"]))
ok2, c = cens_equal(f, A)
check("R1.disp_census", ok2 and calls_equal(f, A) and abs_equal(f, A),
      "census e8 恰 1 {0x6f13980f∈FUN_6f139800 事实① 链}／e9·dw·jcc 全零＝非虚体非数据引用；calls 6 站 {case0..4 五 E8＋0x6f13a9b0 共享尾}；abs 7 站 {0x6fbc6bc0 记录基,0x6fbc6bbc 计数×2,0x6fbc6ba4 快照×3,0x6f94e42c qsort IAT}")
pins = [("0x6f138216", "mov", "edx, 0x2710"),
        ("0x6f138221", "cmovb", "edx, dword ptr [0x6fbc6bbc]"),
        ("0x6f138234", "mov", "dword ptr [eax*4 + 0x6fbd0828], ecx"),
        ("0x6f13823c", "add", "ecx, 0x18"),
        ("0x6f138244", "push", "0x6f1378d0"),
        ("0x6f138251", "call", "dword ptr [0x6f94e42c]"),
        ("0x6f13826d", "cmp", "ecx, 5"),
        ("0x6f138270", "ja", "0x6f1382bb"),
        ("0x6f138272", "jmp", "dword ptr [ecx*4 + 0x6f1382d0]"),
        ("0x6f138281", "call", "0x6f13a0e0"),
        ("0x6f13828b", "call", "0x6f198c00"),
        ("0x6f138295", "call", "0x6f19dff0"),
        ("0x6f13829f", "call", "0x6f19bc20"),
        ("0x6f1382a9", "call", "0x6f13a0b0"),
        ("0x6f1382b0", "mov", "edx, dword ptr [eax + 0x14]"),
        ("0x6f1382b3", "mov", "ecx, dword ptr [eax + 0x10]"),
        ("0x6f1382b6", "mov", "eax, dword ptr [eax + 0xc]"),
        ("0x6f1382b9", "call", "eax"),
        ("0x6f1382bb", "xor", "ecx, ecx"),
        ("0x6f1382bd", "call", "0x6f13a9b0"),
        ("0x6f1382c9", "jb", "0x6f138264"),
        ("0x6f1382cc", "ret", "")]
missing = [p[0] for p in pins if not pin(sq, *p)]
check("R1.disp_struct", not missing,
      "结构钉 22 站全符＝域锚 {0x2710 预算,cmovb min,表带 0x18 步,快照三 abs}＋qsort 四栈参＋cmp ecx,5/ja 越界落共享尾/跳表派发＋五 case 臂 call＋case5 臂四站＋共享尾 xor ecx,ecx+call 0x6f13a9b0＋环尾 jb/ret%s" % ("" if not missing else "  MISSING=" + repr(missing)))
emit("  case5 U2 定谳＝臂 {0x6f1382b0 mov edx,[eax+0x14]／0x6f1382b3 mov ecx,[eax+0x10]／0x6f1382b6 mov eax,[eax+0xc]／0x6f1382b9 call eax(FFD0)}＝间接深度 2 级 deref（表槽→记录；记录+0xC→函数指针）＝非虚表槽形（无 vt 载入二级 deref）＝记录+0xC 直字段函数指针直呼·类型 5 布局 {+0xC fn,+0x10 ecx 参,+0x14 edx 参}")

emit("")
T = EXP["disp_tail"]
pad3 = rb(int(T["ret_end"], 16), 3)
tbl = T["table_base"]
ents = [struct.unpack_from("<I", rb(int(tbl, 16) + i * 4, 4))[0] for i in range(6)]
body_lo, body_hi = int(A["start"], 16), int(A["iend"], 16)
after = rb(int(tbl, 16) + 24, 20)
check("R1.disp_table", pad3 == bytes.fromhex("8d4900") and [hx(e) for e in ents] == T["entries"]
      and all(body_lo <= e < body_hi for e in ents)
      and rb(int(T["jmp_site"], 16), 7).hex() == "ff248dd082136f"
      and after[:8] == bytes([0xCC]) * 8 and after[8:11] == bytes.fromhex("558bec"),
      "跳表数据面机读＝ret 后垫 8d4900（3B）＋表 6 dword@[0x6f1382d0,0x6f1382e8) 全落体内区间 {0x6f138279,0x6f138288,0x6f138292,0x6f13829c,0x6f1382a6,0x6f1382b0}＋表后 8×cc＋次函序言 558bec@0x6f1382f0＝数据带勘正（lesson 144 形）")
iat = EXP["iat"]
hn_rva = int(iat["file_dword"], 16)
ho = va2off(secs, base + hn_rva)
hint = struct.unpack_from("<H", data, ho)[0]
name = data[ho + 2:ho + 40].split(b"\0")[0].decode("ascii", "replace")
check("R1.iat", name == "qsort" and hint == 0x0704,
      "qsort IAT 槽名定谳＝0x6f94e42c 未绑定 file_dword=0x%s→Hint/Name（hint=%#x name=%s）＝qsort 导入机读（CRT 绑定面零取证）" % (iat["file_dword"][2:], hint, name))

# ================= R2..R5 四体 own-body =================
for key, header, extra in (
    ("case1", "[R2] case1 " + NAMES["case1"] + "＝[0x6f198c00,0x6f198c3f) 63B/26 ret_cc1（计数门→索引带→0x28 步→奇偶门→+0x24→call 0x6f139620）",
     [("0x6f198c06", "cmp", "dword ptr [edi + 0x50], esi"),
      ("0x6f198c16", "mov", "eax, dword ptr [eax + esi*4]"),
      ("0x6f198c19", "lea", "ecx, [eax + eax*4]"),
      ("0x6f198c1c", "movss", "xmm0, dword ptr [edx + ecx*8]"),
      ("0x6f198c25", "test", "ah, 0x44"),
      ("0x6f198c2a", "mov", "ecx, dword ptr [edx + ecx*8 + 0x24]"),
      ("0x6f198c2e", "call", "0x6f139620")]),
    ("case2", "[R3] case2 " + NAMES["case2"] + "＝[0x6f19dff0,0x6f19e1c5) 469B/109 ret_cc11（calls 14 站＋abs 16 站）",
     [("0x6f19e08b", "call", "0x6f0a3d80"),
      ("0x6f19e0eb", "call", "0x6f1aa2b0"),
      ("0x6f19e191", "call", "0x6f19ebf0")]),
    ("case3", "[R4] case3 " + NAMES["case3"] + "＝[0x6f19bc20,0x6f19bd5c) 316B/100 ret_cc4 双 ret 臂（无段早退 0／主臂 1）",
     [("0x6f19bc2b", "je", "0x6f19bd56"),
      ("0x6f19bc33", "call", "0x6f0e38e0"),
      ("0x6f19bc3d", "call", "0x6f0e38d0"),
      ("0x6f19bc65", "call", "0x6f0e35b0"),
      ("0x6f19bc9b", "call", "0x6f0e3550"),
      ("0x6f19bd29", "call", "0x6f0e3540"),
      ("0x6f19bd43", "call", "0x6f0e3640"),
      ("0x6f19bd48", "call", "0x6f0e3670"),
      ("0x6f19bd58", "xor", "eax, eax")]),
    ("case4", "[R5] case4 " + NAMES["case4"] + "＝[0x6f13a0b0,0x6f13a0d8) 40B/18 jmp_tail_cc8（取→字段指针直呼→尾跳释放原语）",
     [("0x6f13a0ba", "call", "0x6f04f200"),
      ("0x6f13a0cc", "call", "esi"),
      ("0x6f13a0d3", "jmp", "0x6f04f1a0")]),
):
    emit("")
    emit(header)
    A = EXP[key]
    f = body_facts(int(A["start"], 16))
    ok, sq = facts_equal(f, A)
    ok2, c = cens_equal(f, A)
    msg = "extent [%s,%s) %dB/%d %s·pre_cc=%d·sha 复钉·jcc_max=%s<iend＝真尾机械判据·SEQ 逐元组全符·census e8 %s／e9·dw·jcc %s" % (
        A["start"], A["iend"], A["size"], A["count"], A["kind"], A["pre_cc"], A["jcc_max"],
        json.dumps(A["census"]["e8"]), "全零" if all(not A["census"][k] for k in ("e9", "dw", "jcc")) else "非零")
    if key == "case2":
        ok = ok and abs_equal(f, A)
        msg += "·abs 16 站全符 {[0x6f95ac20]×9 常量池＝1.0f(0x3f800000 机读),[0x6fbe3fe8]×2 一次门旗,{0x6fbe3fb8/fc8/fd8} 全局带}"
    missing = []
    for site, mn, op in extra:
        if not pin(sq, site, mn, op):
            missing.append(site)
    CKNAME = {"case1": "R2.case1", "case2": "R3.case2", "case3": "R4.case3", "case4": "R5.case4"}
    check(CKNAME[key], ok and not missing and calls_equal(f, A),
          msg + "%s" % ("" if not missing else "  MISSING=" + repr(missing)))
    if key == "case1":
        emit("  SEQ〔%d 条·capstone 机器解码零手抄〕" % A["count"])
        for a, h, m, o in sq:
            emit("   " + a + "  " + h.ljust(18) + " " + m + (" " + o if o else ""))

emit("")
emit("  case1 calls 恰 1 {0x6f198c2e→0x6f139620}·case2 calls 14 站全符（e0235 设备族+e0254 事实B+e0326 join）·case3 calls 14 站全符（E-0268 槽 27/28/29 既档引用面核引用即闭）·case4 calls 恰 1 {0x6f13a0ba→0x6f04f200}＋call esi（esi=[ebx+0xc] 字段直呼）＋尾跳 0x6f04f1a0（R223/R221 既档原语）")
pool = rb(0x6F95AC20, 4)
check("R3.pool", pool == bytes.fromhex("0000803f") and va2off(secs, 0x6F95AC20) is not None,
      "常量池机读＝[0x6f95ac20] dword=0x3f800000＝1.0f（.rdata 段·case2 九站消费形）")

# ================= R6 case0 对合级 =================
emit("")
emit("[R6] case0 " + NAMES["case0"] + "＝对合级复钉（E-0274 域·own-body 细节不重落）")
A = EXP["case0"]
f = body_facts(VA["case0"])
ok, sq = facts_equal(f, A, with_seq=False)
ok2, c = cens_equal(f, A)
check("R6.case0", ok and ok2,
      "extent [%s,%s) %dB/%d %s·pre_cc=%d·sha 复钉·census e8 %s＝caller 双站 {0x6f138281 分派臂,0x6f139664∈走查器}" % (
          A["start"], A["iend"], A["size"], A["count"], A["kind"], A["pre_cc"], json.dumps(A["census"]["e8"])))
emit("  分派臂 0 前奏机读＝0x6f138279 mov ecx,[eax+0xc]→mov edx,ecx→mov ecx,[ecx+0x14]→call＝this=[对象+0x14] edx=对象（E-0274 消费形对合候选·归属其域）")

# ================= R7 档案分类登记 =================
emit("")
emit("[R7] 查库登记（docs/evidence/＋evidence/summaries/ 全文 grep·四地址族＋分派体）")
for line in EXP["archive"]:
    emit("  " + line)

# ================= 叙事与收尾 =================
emit("")
for line in EXP["narrative"]:
    emit("  " + line)
emit("")
emit("")
emit("TOTAL " + str(len(CHECKS)) + "  PASS " + str(sum(1 for _, ok in CHECKS if ok)) + "  FAIL "
     + str(sum(1 for _, ok in CHECKS if not ok)))
print(NL.join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED" + NL)
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = (NL.join(EMIT_LINES) + NL).encode("utf-8")
    with open(path, "wb") as f2:
        f2.write(payload)
    print("summary written: " + path + " (" + str(len(payload)) + " bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = (NL.join(EMIT_LINES) + NL).encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF", hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
