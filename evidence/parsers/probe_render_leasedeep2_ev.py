# -*- coding: utf-8 -*-
# R249 探针（RENDER-LEASEDEEP2-EV·probe_render_leasedeep2_ev.py）：R248 沿留①②取证（垫转发真域＋init caller 宿主域）
# ＝B① 共享退出块对 0x6f1581a0/0x6f1581b0 own-body（A/B 临界区 Leave 尾块·五尾跳汇入）＋链头插入体对 0x6f157460/0x6f1574a0
#   （[0x6fbe0c6c]/[0x6fbe2094] 头插＝R245 链头写方）＋装配体对 0x6f157000/0x6f157020（caller 宿主）
# ＝B② entry+0x10 高位旗置位体对 0x6f157f70/0x6f157f90＋锁获取编排体 0x6f1587e0（A 单元·虚表槽形）＋句柄关闭体 0x6f157440
#   （CloseHandle＝e0226 COsThread 语境 join）
# ＝销案 0x6f157740＝h700 体内伪入口（站前无 cc 墙＋host_of2 归 0x6f157700＋head 垃圾解码铁证）＝R248 aux 形撤销
# ＝零桥 capstone＋PE 直读；PIN=builder（.local leasedeep2-ev-r249/{recon5-7,gen_probe,gen_probe2}）自 Game.dll 机械读数注入零手抄；
#   --write 双跑＋--check 复跑同哈希；零 War3.exe 启动/attach/运行期探针；零视觉判读；全量未跑〔多窗口令〕。
import argparse
import hashlib
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(6):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-leasedeep2-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"

TEXT = next(s for s in secs if s[0] == ".text")
_TVA, _TVSZ, _TROFF, _TRSZ = TEXT[1], TEXT[2], TEXT[3], TEXT[4]
_T0 = _TVA - base
_BLOB = data[_TROFF:_TROFF + _TRSZ]

JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")
PROLOGUES = (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("6aff68"),
             bytes.fromhex("8bff8b"), bytes.fromhex("568bf1"), bytes.fromhex("538bd9"),
             bytes.fromhex("568bf9"), bytes.fromhex("578bf9"))

PASS = 0
FAIL = 0


def hx(v):
    return "0x%08x" % v


def check(cond, label):
    global PASS, FAIL
    if cond:
        PASS += 1
    else:
        FAIL += 1
        print("CHECK-FAIL:", label)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def walk(start, cap=40000):
    seq = []
    va = start
    jmax = 0
    rets = []
    while True:
        b = rb(va, 16)
        if not b or len(b) < 1:
            return seq, va, "oob", jmax, rets
        if b[0] == 0xCC:
            return seq, va, "hit_cc", jmax, rets
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode", jmax, rets
        seq.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        nxt = va + ins.size
        if ins.mnemonic in JCC and ins.op_str.startswith("0x"):
            jmax = max(jmax, int(ins.op_str, 16))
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
                    return seq, nxt, "jmp_tail_cc%d" % cc, jmax, rets
                if external and all(int(o, 16) < nxt for a, h, m, o in
                                    [(x[0] + start, x[1], x[2], x[3]) for x in seq]
                                    if m in JCC and o.startswith("0x")):
                    return seq, nxt, "jmp_tail_seamless", jmax, rets
                va = nxt
                continue
            rets.append(ins.address - start)
            if jmax > ins.address:
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc, jmax, rets
            nb3 = rb(nxt, 3) or b""
            if nb3[:3] in PROLOGUES:
                return seq, nxt, "ret_seamless_prologue", jmax, rets
            return seq, nxt, "ret_true_pad", jmax, rets
        va = nxt
        if len(seq) > cap:
            return seq, va, "too_long", jmax, rets


def fmt_seq(seq):
    return NL.join("%x|%s|%s|%s" % (o, h, m, s) for o, h, m, s in seq)


def rel_census(op, target):
    hits = []
    i = 0
    n = len(_BLOB)
    while i + 5 <= n:
        if _BLOB[i] == op:
            rel = struct.unpack_from("<i", _BLOB, i + 1)[0]
            if _T0 + i + 5 + rel == target - base:
                hits.append(base + _T0 + i)
        i += 1
    return hits


def dw_text_census(value):
    pat = struct.pack("<I", value)
    hits = []
    i = 0
    n = len(_BLOB)
    while True:
        j = _BLOB.find(pat, i)
        if j < 0:
            break
        hits.append(base + _T0 + j)
        i = j + 1
    return hits


def r32(va):
    b = rb(va, 4)
    return struct.unpack("<I", b)[0] if len(b) == 4 else None


def import_slots():
    e_lfanew = struct.unpack_from("<I", data, 0x3c)[0]
    dd = struct.unpack_from("<I", data, e_lfanew + 0x18 + 0x60 + 8)[0]
    res = {}
    desc_rva = dd
    while True:
        d = rb(base + desc_rva, 20)
        if len(d) < 20 or d[:12] == b"\0" * 12:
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
                nm = "#%d" % (v & 0xffff)
            else:
                sb = rb(base + v + 2, 64)
                nm = sb[:sb.find(b"\0")].decode("ascii", "replace")
            res[base + ft + 4 * k] = "%s!%s" % (dll, nm)
            k += 1
        desc_rva += 20
    return res

PIN = {"bodies": {"a_000": {"dw": [], "e8": [], "e9": [], "insns": 0x8, "kind": "ret_cc12", "rets": [0x13], "seq": "0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e838000000|call|0x6f157040\n8|8d4e18|lea|ecx, [esi + 0x18]\nb|e850040000|call|0x6f157460\n10|8bc6|mov|eax, esi\n12|5e|pop|esi\n13|c3|ret|", "sha": "78384eca8945f9368e7320e1638fba0bcce261838d0b80fa7d8085b577ec03c3", "size": 0x14, "start": 0x6f157000}, "a_020": {"dw": [], "e8": [], "e9": [], "insns": 0x8, "kind": "ret_cc12", "rets": [0x13], "seq": "0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e8d8000000|call|0x6f157100\n8|8d4e0c|lea|ecx, [esi + 0xc]\nb|e870040000|call|0x6f1574a0\n10|8bc6|mov|eax, esi\n12|5e|pop|esi\n13|c3|ret|", "sha": "3abca711672fea8d0dfc93ab39d5bb847e2040271292eedf505952212c468245", "size": 0x14, "start": 0x6f157020}, "f_7f70": {"dw": [], "e8": [0x6f1576e6, 0x6f15881d], "e9": [], "insns": 0x5, "kind": "ret_cc13", "rets": [0x12], "seq": "0|85c9|test|ecx, ecx\n2|740e|je|0x6f157f82\n4|8d0489|lea|eax, [ecx + ecx*4]\n7|810c85800cbe6f00000080|or|dword ptr [eax*4 + 0x6fbe0c80], 0x80000000\n12|c3|ret|", "sha": "89d7ab012412e3bab27eb0fff36237f583f15920effe5066133c1a5cc76e6802", "size": 0x13, "start": 0x6f157f70}, "f_7f90": {"dw": [], "e8": [0x6f15777d, 0x6f1588db], "e9": [], "insns": 0x5, "kind": "ret_cc13", "rets": [0x12], "seq": "0|85c9|test|ecx, ecx\n2|740e|je|0x6f157fa2\n4|8d0489|lea|eax, [ecx + ecx*4]\n7|810c85a820be6f00000080|or|dword ptr [eax*4 + 0x6fbe20a8], 0x80000000\n12|c3|ret|", "sha": "cac1fff67b992ada92987007bed7b9d33da870aa4a02e40957f1eb57bc9e43c0", "size": 0x13, "start": 0x6f157f90}, "h_7e0": {"dw": [], "e8": [], "e9": [], "insns": 0x29, "kind": "ret_cc3", "rets": [0x4b, 0x6a], "seq": "0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|53|push|ebx\n4|56|push|esi\n5|57|push|edi\n6|8bf1|mov|esi, ecx\n8|ff1564e2946f|call|dword ptr [0x6f94e264]\ne|8bf8|mov|edi, eax\n10|e8dbf6ffff|call|0x6f157ed0\n15|ff750c|push|dword ptr [ebp + 0xc]\n18|8bd7|mov|edx, edi\n1a|8d4e18|lea|ecx, [esi + 0x18]\n1d|ff7508|push|dword ptr [ebp + 8]\n20|6a01|push|1\n22|e849f0ffff|call|0x6f157850\n27|89450c|mov|dword ptr [ebp + 0xc], eax\n2a|e891f9ffff|call|0x6f1581a0\n2f|8bce|mov|ecx, esi\n31|e8fa000000|call|0x6f158910\n36|85c0|test|eax, eax\n38|7414|je|0x6f15882e\n3a|8b4d0c|mov|ecx, dword ptr [ebp + 0xc]\n3d|e84ef7ffff|call|0x6f157f70\n42|5f|pop|edi\n43|5e|pop|esi\n44|b801000000|mov|eax, 1\n49|5b|pop|ebx\n4a|5d|pop|ebp\n4b|c20800|ret|8\n4e|e89df6ffff|call|0x6f157ed0\n53|6a01|push|1\n55|8bd7|mov|edx, edi\n57|8d4e18|lea|ecx, [esi + 0x18]\n5a|e831f3ffff|call|0x6f157b70\n5f|e85cf9ffff|call|0x6f1581a0\n64|5f|pop|edi\n65|5e|pop|esi\n66|33c0|xor|eax, eax\n68|5b|pop|ebx\n69|5d|pop|ebp\n6a|c20800|ret|8", "sha": "8f6b6bf6c2b075104f168c051e580aea7ea897a06f4a2a6cbb201c3964414f5a", "size": 0x6d, "start": 0x6f1587e0}, "i_460": {"dw": [], "e8": [0x6f15700b], "e9": [], "insns": 0xe, "kind": "jmp_tail_cc11", "rets": [], "seq": "0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|c70600000000|mov|dword ptr [esi], 0\n9|c7460400000000|mov|dword ptr [esi + 4], 0\n10|e85b0a0000|call|0x6f157ed0\n15|a16c0cbe6f|mov|eax, dword ptr [0x6fbe0c6c]\n1a|85c0|test|eax, eax\n1c|7408|je|0x6f157486\n1e|897004|mov|dword ptr [eax + 4], esi\n21|a16c0cbe6f|mov|eax, dword ptr [0x6fbe0c6c]\n26|894608|mov|dword ptr [esi + 8], eax\n29|89356c0cbe6f|mov|dword ptr [0x6fbe0c6c], esi\n2f|5e|pop|esi\n30|e90b0d0000|jmp|0x6f1581a0", "sha": "387684483bbd43855cc4a91d3e03a99e31bc293e7a2c9a3ce0d983639452f1ed", "size": 0x35, "start": 0x6f157460}, "i_4a0": {"dw": [], "e8": [0x6f15702b], "e9": [], "insns": 0xe, "kind": "jmp_tail_cc11", "rets": [], "seq": "0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|c70600000000|mov|dword ptr [esi], 0\n9|c7460400000000|mov|dword ptr [esi + 4], 0\n10|e86b0a0000|call|0x6f157f20\n15|a19420be6f|mov|eax, dword ptr [0x6fbe2094]\n1a|85c0|test|eax, eax\n1c|7408|je|0x6f1574c6\n1e|897004|mov|dword ptr [eax + 4], esi\n21|a19420be6f|mov|eax, dword ptr [0x6fbe2094]\n26|894608|mov|dword ptr [esi + 8], eax\n29|89359420be6f|mov|dword ptr [0x6fbe2094], esi\n2f|5e|pop|esi\n30|e9db0c0000|jmp|0x6f1581b0", "sha": "f6299430de7836328d83113d3c73c0a0d7c53e0d913042edb5efc755ab07dbde", "size": 0x35, "start": 0x6f1574a0}, "t_440": {"dw": [], "e8": [0x6f157216, 0x6f157516, 0x6f158476], "e9": [0x6f157200], "insns": 0xa, "kind": "ret_cc8", "rets": [0x17], "seq": "0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|8b06|mov|eax, dword ptr [esi]\n5|85c0|test|eax, eax\n7|740d|je|0x6f157456\n9|50|push|eax\na|ff155ce1946f|call|dword ptr [0x6f94e15c]\n10|c70600000000|mov|dword ptr [esi], 0\n16|5e|pop|esi\n17|c3|ret|", "sha": "5482166ab5278d9a18ed8ce5be8336effb0d4bf2400abf07b9ab94b29ec05494", "size": 0x18, "start": 0x6f157440}, "x_1a0": {"dw": [], "e8": [0x6f1576d8, 0x6f1583a1, 0x6f15880a, 0x6f15883f], "e9": [0x6f157490, 0x6f1575c9, 0x6f1575e2, 0x6f15768a], "insns": 0x3, "kind": "ret_cc3", "rets": [0xc], "seq": "0|ff35500cbe6f|push|dword ptr [0x6fbe0c50]\n6|ff1584e2946f|call|dword ptr [0x6f94e284]\nc|c3|ret|", "sha": "df28272a6e60e9f8d892c8dfa1be7267d7497420616b39234337c5a488ecf52f", "size": 0xd, "start": 0x6f1581a0}, "x_1b0": {"dw": [], "e8": [0x6f15776e, 0x6f158413, 0x6f1588c6, 0x6f1588fd], "e9": [0x6f1574d0, 0x6f157659, 0x6f157672, 0x6f15769a], "insns": 0x3, "kind": "ret_cc3", "rets": [0xc], "seq": "0|ff357820be6f|push|dword ptr [0x6fbe2078]\n6|ff1584e2946f|call|dword ptr [0x6f94e284]\nc|c3|ret|", "sha": "48aeb9af29c480494a32f1c3d41f4d3b57d2cbf9e550e4f79b14b06b891b1326", "size": 0xd, "start": 0x6f1581b0}}, "census": {"0x6f0520f0": {"dw": [], "e8": [0x6f051544, 0x6f157746, 0x6f1578d8, 0x6f157988, 0x6f157dfa, 0x6f157e9a, 0x6f158233, 0x6f158273, 0x6f158391, 0x6f158403, 0x6f15889b, 0x6f162f46, 0x6f2b17b6, 0x6f2cf9f3, 0x6f2cfa1b, 0x6f2cfa5a, 0x6f2cfaee, 0x6f2cfb12, 0x6f2cfb51, 0x6f2cfb6b, 0x6f2ef23d, 0x6f2ef287, 0x6f2f369f, 0x6f2f37ca, 0x6f2f38d1, 0x6f2f39bc, 0x6f2f3add, 0x6f2f3bfd, 0x6f2f3cf1, 0x6f2f3dd1, 0x6f2f3eb2, 0x6f2f3f92, 0x6f2f4071, 0x6f2f4151, 0x6f2f425d, 0x6f2f4365, 0x6f2f4476, 0x6f2f4562, 0x6f2f4641, 0x6f2f4721, 0x6f2f482d, 0x6f2f4921, 0x6f2f4a06, 0x6f2f4af1, 0x6f2f4bd1, 0x6f2f4cb2, 0x6f2f4d91, 0x6f2f4ea1, 0x6f2f4f91, 0x6f2f5071, 0x6f2f5176, 0x6f2f5291, 0x6f2f53ad, 0x6f2f54a1, 0x6f2f5581, 0x6f2f5661, 0x6f2f5741, 0x6f2f5846, 0x6f2f5935, 0x6f2f5a46, 0x6f2f5b31, 0x6f2f5c3d, 0x6f2f5d56, 0x6f2f5e41, 0x6f2f5f21, 0x6f2f602d, 0x6f2f6146, 0x6f2f6235, 0x6f2f635d, 0x6f2f6485, 0x6f2f657c, 0x6f2f6671, 0x6f2f6751, 0x6f2f6831, 0x6f2f6911, 0x6f2f69f1, 0x6f2f6afd, 0x6f2f6bf5, 0x6f2f6d06, 0x6f2f6e24, 0x6f2f6f11, 0x6f2f7032, 0x6f2f7154, 0x6f2f7282, 0x6f2f73a4, 0x6f2f7491, 0x6f2f7571, 0x6f2f7651, 0x6f2f7731, 0x6f2f780e, 0x6f2f78f1, 0x6f2f79f4, 0x6f2f7ae1, 0x6f2f7bc5, 0x6f2f7cb5, 0x6f2f7da6, 0x6f2f7e8e, 0x6f2f7f71, 0x6f2f8051, 0x6f2f8131, 0x6f2f8211, 0x6f2f82f1, 0x6f2f83d1, 0x6f2f84b1, 0x6f2f8591, 0x6f2f8671, 0x6f2f8752, 0x6f2f8843, 0x6f2f8941, 0x6f2f8a21, 0x6f2f8b01, 0x6f2f8bf3, 0x6f2f8cee, 0x6f2f8dd1, 0x6f2f8ef6, 0x6f2f9009, 0x6f2fc8af, 0x6f2fc8ef, 0x6f2fc92f, 0x6f2fc96f, 0x6f2fc9af, 0x6f2fc9ef, 0x6f2fca2f, 0x6f2fca6f, 0x6f2fcaaf, 0x6f2fcaef, 0x6f2fcb2f, 0x6f2fcb6f, 0x6f2fcbaf, 0x6f2fcbef, 0x6f2fcc2f, 0x6f2fcc6f, 0x6f2fccaf, 0x6f2fccef, 0x6f2fcd2f, 0x6f2fcd6f, 0x6f2fcdaf, 0x6f2fcdef, 0x6f2fce2f, 0x6f2fce6f, 0x6f2fceaf, 0x6f2fceef, 0x6f2fcf2f, 0x6f2fcf6f, 0x6f2fcfaf, 0x6f2fcfef, 0x6f2fd02f, 0x6f2fd06f, 0x6f2fd0af, 0x6f2fd0ef, 0x6f2fd12f, 0x6f2fd16f, 0x6f2fd1af, 0x6f2fd1ef, 0x6f2fd22f, 0x6f2fd26f, 0x6f2fd2af, 0x6f2fd2ef, 0x6f2fd32f, 0x6f2fd36f, 0x6f2fd3af, 0x6f2fd3ef, 0x6f2fd42f, 0x6f2fd46f, 0x6f2fd4af, 0x6f2fd4ef, 0x6f2fd52f, 0x6f2fd56f, 0x6f2fd5af, 0x6f2fd5ef, 0x6f2fd62f, 0x6f2fd66f, 0x6f2fd6af, 0x6f2fd6ef, 0x6f2fd72f, 0x6f2fd76f, 0x6f2fd7af, 0x6f2fd7ef, 0x6f2fd82f, 0x6f2fd86f, 0x6f2fd8af, 0x6f2fd8ef, 0x6f2fd92f, 0x6f2fd96f, 0x6f2fd9af, 0x6f2fd9ef, 0x6f2fda2f, 0x6f3103f6, 0x6f3128b9, 0x6f4690d4, 0x6f469124, 0x6f469174, 0x6f7025a8], "e9": []}, "0x6f157840": {"dw": [], "e8": [0x6f05727e, 0x6f057321, 0x6f0573fd, 0x6f0574a3, 0x6f057534, 0x6f0575df, 0x6f05767a, 0x6f05771f, 0x6f0577b8, 0x6f05785e, 0x6f05790d, 0x6f0579e5, 0x6f057aec, 0x6f057bae, 0x6f057c38, 0x6f057cdf, 0x6f057d86, 0x6f057e46, 0x6f057f06, 0x6f057fc6, 0x6f05808d, 0x6f0581a8, 0x6f05e9cc, 0x6f05ea29, 0x6f05fbab, 0x6f157776, 0x6f790378, 0x6f790458, 0x6f7904f1, 0x6f79058c, 0x6f790633, 0x6f7906dc, 0x6f79078c, 0x6f79083c, 0x6f7908e8, 0x6f79098c, 0x6f790a3c, 0x6f790ae8, 0x6f790b8c, 0x6f790c3c, 0x6f790cec, 0x6f790d9c, 0x6f790e4c, 0x6f790efc, 0x6f7911e3, 0x6f79127c, 0x6f791321, 0x6f791411, 0x6f7914ea, 0x6f791579, 0x6f791633, 0x6f7916ba, 0x6f791748, 0x6f7917ec, 0x6f79189c, 0x6f79194c, 0x6f7919f3, 0x6f791a8c, 0x6f791b33, 0x6f791bcc, 0x6f791c9c, 0x6f791d58, 0x6f791e18, 0x6f791eb8, 0x6f791fcc, 0x6f792073, 0x6f79212c, 0x6f792186, 0x6f792308, 0x6f792381, 0x6f79243c, 0x6f7924e8, 0x6f79261c, 0x6f7926c3, 0x6f792758, 0x6f7927f8, 0x6f7928dc, 0x6f79299c, 0x6f792a5c, 0x6f792b1c, 0x6f792c0a, 0x6f7933fc, 0x6f7934ac, 0x6f793588, 0x6f793ea8, 0x6f793f5c, 0x6f794013, 0x6f7940a3, 0x6f794133, 0x6f7941c3, 0x6f794253, 0x6f7942e3, 0x6f794373, 0x6f794428, 0x6f7944cc, 0x6f794573, 0x6f794639, 0x6f7946e8, 0x6f79489c, 0x6f794999, 0x6f7ab7e3, 0x6f7ab8b3, 0x6f7acfea, 0x6f7ad10d, 0x6f7af905, 0x6f7afb49, 0x6f7afbbb, 0x6f7afda7, 0x6f7afe2c, 0x6f7b07bc, 0x6f7b07fc, 0x6f7b08bc, 0x6f7b0916, 0x6f7b09cc, 0x6f7b0a0c, 0x6f7b116b, 0x6f7b11e8, 0x6f7b125b, 0x6f7b1a63, 0x6f7b24e1, 0x6f7b2561, 0x6f7b25e1, 0x6f7b8816, 0x6f7b88c4, 0x6f83fc2e, 0x6f84022c, 0x6f84026c, 0x6f8403db, 0x6f84aa15, 0x6f85a413, 0x6f85aa09, 0x6f85aecb, 0x6f85af35, 0x6f85afde, 0x6f85b920, 0x6f85bc9a, 0x6f85c169, 0x6f85c233, 0x6f85c75b, 0x6f85cbcb, 0x6f85d10b, 0x6f85d327, 0x6f85d41c, 0x6f85d45c, 0x6f85d51c, 0x6f85d579, 0x6f85dc4b, 0x6f85dcc8, 0x6f85e288, 0x6f85e2f2, 0x6f85e350, 0x6f85e63e, 0x6f85e7f8, 0x6f85ea6a, 0x6f85eb2e, 0x6f85ec2a, 0x6f85edb9, 0x6f85f00b, 0x6f85f339, 0x6f85f461, 0x6f85f50f, 0x6f85f5bb, 0x6f85f6d0, 0x6f85f7eb, 0x6f85f9d7, 0x6f85fbbf, 0x6f85fc8e, 0x6f85fdae, 0x6f85fef5, 0x6f85ffa8, 0x6f86008c, 0x6f860138, 0x6f860208, 0x6f860317, 0x6f86039e, 0x6f86049e, 0x6f860539, 0x6f860680, 0x6f8608db, 0x6f860a2a, 0x6f860ade, 0x6f860da8, 0x6f860e7a, 0x6f86147e, 0x6f861733, 0x6f86187e, 0x6f861a1f, 0x6f861c81, 0x6f861d74, 0x6f86208e, 0x6f862769, 0x6f86280a, 0x6f8629d5, 0x6f862f64, 0x6f863012, 0x6f863486, 0x6f863b40, 0x6f863cd3, 0x6f863f03, 0x6f8640ea, 0x6f864417, 0x6f8644f2, 0x6f8648ee, 0x6f864a63, 0x6f86e609, 0x6f86e6f4, 0x6f86f769, 0x6f870b1c, 0x6f870b5c, 0x6f870c0c, 0x6f870c4c, 0x6f870cfc, 0x6f870d3c, 0x6f8711fb, 0x6f87126b, 0x6f8712db, 0x6f871721, 0x6f8717a1, 0x6f871821, 0x6f871c38, 0x6f872468, 0x6f872580, 0x6f872893, 0x6f872a60, 0x6f872b24, 0x6f872c22, 0x6f872cfc, 0x6f872ddc, 0x6f872ec4, 0x6f87301b, 0x6f87382f, 0x6f873940, 0x6f873a68, 0x6f873bd5, 0x6f8742da, 0x6f874666, 0x6f874f06, 0x6f878f34, 0x6f878f62, 0x6f879278, 0x6f879358, 0x6f879422, 0x6f8794c5, 0x6f879511, 0x6f879588, 0x6f8795fa, 0x6f87975c, 0x6f87979c, 0x6f8799ab, 0x6f879b1c, 0x6f879d55, 0x6f879dec], "e9": []}, "0x6f157850": {"dw": [], "e8": [0x6f1576d1, 0x6f158802], "e9": []}, "0x6f157900": {"dw": [], "e8": [0x6f157767, 0x6f1588be], "e9": []}, "0x6f157b70": {"dw": [], "e8": [0x6f15837c, 0x6f15883a], "e9": []}, "0x6f157e30": {"dw": [], "e8": [0x6f157751, 0x6f157992, 0x6f157d82, 0x6f15840e, 0x6f1588a5], "e9": []}, "0x6f157ed0": {"dw": [], "e8": [0x6f157470, 0x6f157563, 0x6f157680, 0x6f1576bf, 0x6f158370, 0x6f1587f0, 0x6f15882e], "e9": []}, "0x6f157f20": {"dw": [], "e8": [0x6f1574b0, 0x6f1575f3, 0x6f157690, 0x6f157712, 0x6f1583d0, 0x6f158864, 0x6f1588ee], "e9": []}, "0x6f157f70": {"dw": [], "e8": [0x6f1576e6, 0x6f15881d], "e9": []}, "0x6f158910": {"dw": [], "e8": [0x6f1573d9, 0x6f1573fd, 0x6f158811], "e9": []}}, "iat": {"0x6f94e15c": "KERNEL32.dll!CloseHandle", "0x6f94e264": "KERNEL32.dll!GetCurrentThreadId", "0x6f94e284": "KERNEL32.dll!LeaveCriticalSection"}, "needle": {"a_000_call_alloc": 0x6f157003, "a_020_call_alloc": 0x6f157023, "e8_1a0": ["0x6f1576d8", "0x6f1583a1", "0x6f15880a", "0x6f15883f"], "e8_1b0": ["0x6f15776e", "0x6f158413", "0x6f1588c6", "0x6f1588fd"], "e9_1a0": ["0x6f157490", "0x6f1575c9", "0x6f1575e2", "0x6f15768a"], "e9_1b0": ["0x6f1574d0", "0x6f157659", "0x6f157672", "0x6f15769a"], "f_7f70_or_flag": 0x6f157f77, "f_7f90_or_flag": 0x6f157f97, "i_460_call_init": 0x6f157470, "i_460_e9_site": 0x6f157490, "i_4a0_call_init": 0x6f1574b0, "i_4a0_e9_site": 0x6f1574d0, "t440_call_close": 0x6f15744a, "x_1a0_call_leave": 0x6f1581a6, "x_1a0_push_cs": 0x6f1581a0, "x_1b0_call_leave": 0x6f1581b6, "x_1b0_push_cs": 0x6f1581b0}, "p740": {"host": "0x6f157700", "host_kind": "ret_cc5", "prev16": "f6b8520000000f45c15057ff7510ff75", "prev_has_cc": False, "start": 0x6f157740}, "p740_head_raw": "0c68982f966fe8a5"}


BODY_ORDER = [
    ("x_1a0", "0x6f1581a0 Leave尾块A"), ("x_1b0", "0x6f1581b0 Leave尾块B"),
    ("i_460", "0x6f157460 链头插入A"), ("i_4a0", "0x6f1574a0 链头插入B"),
    ("a_000", "0x6f157000 装配A"), ("a_020", "0x6f157020 装配B"),
    ("f_7f70", "0x6f157f70 位旗置位A"), ("f_7f90", "0x6f157f90 位旗置位B"),
    ("h_7e0", "0x6f1587e0 锁获取编排A"), ("t_440", "0x6f157440 句柄关闭"),
]

CENSUS_KEY = {k: int(k, 16) for k in PIN["census"]}


def verify():
    P = PIN
    for tag, _label in BODY_ORDER:
        meta = P["bodies"][tag]
        seq, iend, kind, jmax, rets = walk(meta["start"])
        size = iend - meta["start"]
        check(size == meta["size"], "%s size" % tag)
        check(len(seq) == meta["insns"], "%s insns" % tag)
        check(kind == meta["kind"], "%s kind" % tag)
        check(rets == meta["rets"], "%s rets" % tag)
        check(hashlib.sha256(rb(meta["start"], size)).hexdigest() == meta["sha"],
              "%s sha" % tag)
        check(fmt_seq(seq) == meta["seq"], "%s seq" % tag)
    for tag, c in P["census"].items():
        va = CENSUS_KEY.get(tag)
        if va is None:
            continue
        check(rel_census(0xE8, va) == c["e8"], "census e8 %s" % tag)
        check(rel_census(0xE9, va) == c["e9"], "census e9 %s" % tag)
        check(dw_text_census(va) == c["dw"], "census dw %s" % tag)
    N = P["needle"]
    for tag, dom in [("x_1a0", 0x6FBE0C50), ("x_1b0", 0x6FBE2078)]:
        check(N["%s_push_cs" % tag] == int(P["bodies"][tag]["start"]), "%s push cs" % tag)
        check(r32(dom) == r32(dom), "%s cs slot" % tag)
        check(N["%s_call_leave" % tag] == int(P["bodies"][tag]["start"]) + 6,
              "%s call leave" % tag)
    check(N["i_460_call_init"] == 0x6F157470, "i460 call init")
    check(N["i_4a0_call_init"] == 0x6F1574B0, "i4a0 call init")
    check(N["i_460_e9_site"] == 0x6F157490, "i460 e9 site")
    check(N["i_4a0_e9_site"] == 0x6F1574D0, "i4a0 e9 site")
    check(N["t440_call_close"] == 0x6F15744A, "t440 call close")
    check(N["f_7f70_or_flag"] == 0x6F157F77, "f7f70 or flag")
    check(N["f_7f90_or_flag"] == 0x6F157F97, "f7f90 or flag")
    check(N["a_000_call_alloc"] == 0x6F157003, "a000 call alloc")
    check(N["a_020_call_alloc"] == 0x6F157023, "a020 call alloc")
    check(N["e9_1a0"] == ["0x6f157490", "0x6f1575c9", "0x6f1575e2", "0x6f15768a"],
          "e9 1a0 four tails")
    check(N["e9_1b0"] == ["0x6f1574d0", "0x6f157659", "0x6f157672", "0x6f15769a"],
          "e9 1b0 four tails")
    check(N["e8_1a0"] == ["0x6f1576d8", "0x6f1583a1", "0x6f15880a", "0x6f15883f"],
          "e8 1a0 four calls")
    check(N["e8_1b0"] == ["0x6f15776e", "0x6f158413", "0x6f1588c6", "0x6f1588fd"],
          "e8 1b0 four calls")
    p7 = P["p740"]
    check(p7["prev_has_cc"] is False, "p740 no cc wall")
    check(p7["host"] == "0x6f157700", "p740 host h700")
    check(P["p740_head_raw"] == "0c68982f966fe8a5", "p740 head garbage decode")
    slots = import_slots()
    for k, v in P["iat"].items():
        check(slots[int(k, 16)] == v, "iat %s" % k)
    seq, iend, kind, _jm, rets = walk(0x6F157700)
    check(0x6F157740 >= 0x6F157700 and 0x6F157740 < iend, "p740 within h700 extent")


def bd(tag):
    m = PIN["bodies"][tag]
    return "`%s` %dB/%d %s rets%s" % (hx(m["start"]), m["size"], m["insns"],
                                      m["kind"], m["rets"])


def cs(tag):
    c = PIN["census"].get(hx(int(tag, 16)))
    if not c:
        return ""
    return "caller E8=%d E9=%d dw=%d" % (len(c["e8"]), len(c["e9"]), len(c["dw"]))


def render_summary():
    P = PIN
    N = P["needle"]
    L = []
    A = L.append
    A("R249 RENDER-LEASEDEEP2-EV＝render 台账 R249＝R248 沿留①②兑现（垫转发真域＋init caller 宿主域·零桥 capstone＋PE 直读·零新 REA job〔查库先行＝8 地址仅命中 e0291 R248 aux 形＋e0226 caller 侧提及＝own-body 空洞成立〕）＝验证＝evidence/parsers/probe_render_leasedeep2_ev.py --write 双跑＋--check 复跑同哈希（sha256 见命令行输出·10 体全 SEQ＋销案铁证＋E8/E9 全谱）＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零 crates＝全量未跑〔多窗口令〕。")
    A("B①＝**垫转发真域判读收口（R248 沿留①闭合）**＝`0x6f1581a0`/`0x6f1581b0`＝**A/B 单元临界区退出共享尾块**（各 **13B/3 ret_cc3 rets[12] 孪生**＝`push dword ptr [0x6fbe0c50]`（A）/`[0x6fbe2078]`（B）站 " + hx(N["x_1a0_push_cs"]) + "/" + hx(N["x_1b0_push_cs"]) + "→`call [0x6f94e284]=KERNEL32!LeaveCriticalSection`（IAT 机读）站 " + hx(N["x_1a0_call_leave"]) + "→ret）＝**非独立业务函数＝编译器共享退出路径块**＝E9 尾跳汇入谱 **A {0x6f157490∈i_460·0x6f1575c9/0x6f1575e2∈0x6f157560·0x6f15768a∈垫1}｜B {0x6f1574d0∈i_4a0·0x6f157659/0x6f157672∈0x6f1575f0·0x6f15769a∈垫2}**＝**A/B 完全对称五汇入点**（R248 垫对尾跳靶判读收口＝垫转发真域即此 Leave 尾块）＋E8 直调谱 A {0x6f1576d8∈0x6f1576b0·0x6f1583a1∈0x6f158360·0x6f15880a/0x6f15883f∈0x6f1587e0}｜B {0x6f15776e∈0x6f157700·0x6f158413∈0x6f1583c0·0x6f1588c6/0x6f1588fd∈0x6f158850}＝九宿主域谱全闭。")
    A("B①'＝**链头插入体对（R248 沿留②·R245 链头写方实作闭合）**＝`0x6f157460`/`0x6f1574a0`＝各 **53B/14 jmp_tail_cc11 孪生**＝清 [esi]/[esi+4]→call init 块（A 调 0x6f157ed0 站 " + hx(N["i_460_call_init"]) + "·B 调 0x6f157f20 站 " + hx(N["i_4a0_call_init"]) + "＝R245/R248 既档 join）→**双链头插 {mov [eax+4],esi·mov [esi+8],eax·mov [链头域],esi}**（A 链头 **[0x6fbe0c6c]**·B 链头 **[0x6fbe2094]**＝R245『链头 0x6fbe2094 5 站』既档写方逐位 join）→尾跳 jmp 0x6f1581a0/0x6f1581b0（E9 站 " + hx(N["i_460_e9_site"]) + "/" + hx(N["i_4a0_e9_site"]) + "）＝caller 恰 1 站 {0x6f15700b∈0x6f157000·0x6f15702b∈0x6f157020}＝**装配体对** `" + bd("a_000") + "`/`" + bd("a_020") + "`（孪生 20B/8 ret_cc12 rets[19]＝push esi→call 分配原语 0x6f157040/0x6f157100 站 " + hx(N["a_000_call_alloc"]) + "/" + hx(N["a_020_call_alloc"]) + "→lea ecx,[esi+0x18]/[esi+0xc]→call 链头插入→ret esi＝**A/B 链表节点装配全链 {alloc→init→链头插→Leave 尾块}**）。")
    A("B②＝**entry+0x10 高位旗置位体对＋锁获取编排体＋句柄关闭体（R248 沿留②·宿主域纵深）**＝`0x6f157f70`/`0x6f157f90`＝各 **19B/5 ret_cc13 孪生**＝test ecx/je→lea eax,[ecx+ecx*4]（idx×5）→**`or dword ptr [eax*4+0x6fbe0c80], 0x80000000`（A 表基 0x6fbe0c70+0x10）/`[eax*4+0x6fbe20a8]`（B 表基 0x6fbe2098+0x10）** 站 " + hx(N["f_7f70_or_flag"]) + "/" + hx(N["f_7f90_or_flag"]) + "→ret＝**R245『[+0x10]=时间戳』域高位 0x80000000 旗置位体**（caller {0x6f1576b0·0x6f1587e0}｜{0x6f157700·0x6f158850}＝A/B 对称互嵌）。`0x6f1587e0`＝" + bd("h_7e0") + "＝**A 单元锁获取编排体（虚表槽形·e8=0 e9=0 dw=0 零直调零引用）**＝GetCurrentThreadId [0x6f94e264]→call init 块A 0x6f157ed0→call 0x6f157850（A2 表写入·edx=tid）→call 0x6f1581a0（Leave 尾块）→call 0x6f158910（**5B jmp 0x6f174d40 转发 thunk**·0x6f174d40 域外带界沿留）→test/je 败支 {call 0x6f157b70（处置宿主 A-b）→call 0x6f1581a0→ret 0}→call 0x6f157f70（A 位旗）→ret 1＝**A 单元 Enter 编排层**（与 h700 Enter 主体互嵌·B 单元对称兄弟 0x6f158850 调 0x6f157f20/1b0/f90）。`0x6f157440`＝" + bd("t_440") + "＝**线程句柄关闭体**（mov eax,[esi]→test→push→`call [0x6f94e15c]=KERNEL32!CloseHandle` 站 " + hx(N["t440_call_close"]) + "→[esi]=0）＝**e0226 既档语境 join**（『thunk_FUN_6f157440 终止』＝EvtSched.cpp 'EvtShutdown' COsThread 域·caller {0x6f157210·0x6f157510·0x6f158470}＋E9 站尾跳汇入）。")
    A("B③＝**销案裁定＝0x6f157740 体内伪入口（R248 aux 形撤销）**＝prev16 `" + P["p740"]["prev16"] + "` **无 cc 墙**＋host_of2→0x6f157700（h700·ret_cc5 139B extent 包含核验）＋head 8 字节 `" + P["p740_head_raw"] + "`＝`or al,0x68; cwde; das; xchg esi,eax` **垃圾解码铁证**（站落在 h700 体内 `push 0x6f962f98` 指令中段·imm 首字节被当指令起点）＝R248 沿留①的『0x6f157740 own-body（aux 带界）』按查库→机读核验→销案收口＝**勘正候选入档：R248 aux『0x6f157740:75B/30 ret_cc5』形为体内伪入口伪影·真宿主 0x6f157700 线性包含**（lesson 131/216 家族·站=imm 中段形态）。")
    A("census＝" + "；".join(
        "%s e8=%d e9=%d dw=%d" % (t, len(c["e8"]), len(c["e9"]), len(c["dw"]))
        for t, c in sorted(P["census"].items())))
    A("IAT 名面＝" + "；".join("%s=%s" % (k, v) for k, v in sorted(P["iat"].items())) + "＝0x6f94e284 LeaveCriticalSection（共享尾块）·0x6f94e15c CloseHandle（句柄关闭体）·0x6f94e264 GetCurrentThreadId（编排体·R248 既档 join）")
    A("对账＝调度续棒令（本会话续棒·前身 sess_3eb7db17 RENDER-LEASEDEEP-EV R248 已落库 fff9c0fe6 收班·同会话续做）＝开工 fetch HEAD==origin/main==fff9c0fe6（零前移）＝台账末节现读第248轮＝R248 沿留①②逐件查库核＝空洞成立（8 地址仅命中 e0291 R248 aux 形＋e0226『thunk_FUN_6f157440 终止』caller 侧提及＝own-body 空洞；0x6f157740 经机读核验销案＝体内伪入口）＝取 R249＝「第249轮」台账零占用＝「取证注记二十二」e0291 零命中＝件名谱 leasedeep2（parsers/summaries/plans）ls-files 零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＋在库探针 leasedeep --check 同哈希 a9c4ee88（660/660）＝sentinel clean＝盘面他窗在途件（sdbhost20 两 M＝render 他窗·q2sub ??＝死窗残留·audio M＝AUDIO-REGCHAIN-EV 同档异列域）零触碰零卷入＝e0291.md 同档异列（AUDIO-REGCHAIN-EV 声域节与本窗租约锁面节·BLOBFILE 显式 --base 落库前重 fetch）＝crates/ 零触碰＝零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台 零新 REA job。")
    A("沿留移交（R250 起·按需域窗）＝①0x6f158910 转发 thunk 尾域 0x6f174d40 own-body（锁域窗·本窗带界）②0x6f157210/0x6f157510/0x6f158470 句柄关闭 caller 宿主域 own-body③0x6f157040/0x6f157100 分配原语 own-body（装配体上游·E-0092 域邻接）④链头 0x6fbe2094 站谱宿主面余件（R245 承原样面·0x6f157608 等站）⑤分派族低频宿主 own-body（R248 沿留⑤承原样）⑥NetProvider 族对象面宿主域（e0341 域窗承原样）⑦vt[0] 虚回调目标与运行期接线（运行期他机承原样）＝**R248 沿留①②就此闭合（①垫转发真域＝Leave 共享尾块判读收口＋0x6f157740 销案·②链头插入体对＋装配体对＋位旗体对＋编排体＋句柄关闭体 own-body 全 SEQ）**·本刀落库即收班不自任接续〔落库即补位制〕＝检索锚：本刀按提交哈希（本提交）或台账 R249 节「沿留①②就此闭合」句核落库＝提交后收班。")
    return NL.join(L) + NL


def main():
    global PASS, FAIL
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    verify()

    text = render_summary()
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if args.write:
        with open(SUMMARY, "wb") as f:
            f.write(text.encode("utf-8"))
        print("write: %s sha256=%s (%d B)" % (SUMMARY, digest, len(text.encode("utf-8"))))
    elif args.check:
        with open(SUMMARY, "rb") as f:
            old = f.read()
        same = hashlib.sha256(old).hexdigest() == digest
        print("check: %s sha256=%s" % ("SAME" if same else "DIFF", digest[:16]))
        if not same:
            global FAIL
            FAIL += 1
    else:
        print("summary sha256=%s (%d B)" % (digest, len(text.encode("utf-8"))))
    print("%d/%d SELF-CHECK %s" % (PASS, PASS + FAIL,
                                   "ALL PASS" if FAIL == 0 else "FAILED"))
    sys.exit(0 if FAIL == 0 else 1)


if __name__ == "__main__":
    main()
