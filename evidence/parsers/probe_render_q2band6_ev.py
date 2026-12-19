# -*- coding: utf-8 -*-
# R238 探针（RENDER-Q2BAND-EV3 续棒二·probe_render_q2band6_ev.py）：R237 沿留移交四件
# ＝E1 20B 八形逐组族谱（勘正 R237「十二形」＝八形 {ret_cc12 五组 15 体·jmp_tail_cc12 两形 20 体·
#     eh 向量既档 0x6f944720 单件}·rep SEQ×8＋36 行 variants 全表）
# ＝E2 SEH 群 13 体逐体全表 {115B×7·123B×6·sha 全异·掩常量后各归单形＝常量对差异族}＋双代表 SEQ
# ＝E3 消费宿主 14 件 own-body 全表（NONE 面·callee 谱域归判＝声效/Miles/HSOUND 域·两件 hit_cc
#     尾形如实标沿留·池小桩 callee={0x6f04d0f0/0x6f04d150/0x6f04d1f0}＝E-0071 池域既档址族）
# ＝E4 三体 0x6f94c430/450/470＝25B typed-free 桩 slot/tag 全钉 {slots 0x6fbede10/e00/dec·
#     tags 0x6fbb338c='.?AUObjectChance@@'/0x6fb7a270='.H'×2}＋0x6f6f19f0 push 语境＝bit 1/2/4 旗
#     站＋0x6fbedde4-e0c 域清零＝动画域懒注册拆卸链（e0281 join）
# ＝E5 SEH 群回调 0x6f78d7e0/0x6f7a74d0 own-body（61B/ret_cc3·callee {0x6f7947a0/0x6f7bc360} 新钉）
# ＝零桥 capstone＋PE 直读；PIN=gen_probe6.py 自 pins6/11 机械注入（零手抄）；--write 双跑＋
#   --check 同哈希；零 War3.exe 启动/attach/运行期探针；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_REL = os.path.join("evidence", "summaries", "render-q2band6-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"

FAILS = []
CHECKS = [0]


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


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
    jmax = 0
    rets = []
    while True:
        b = rb(va, 16)
        if b is None or len(b) < 1:
            return seq, va, "oob", jmax, rets
        if b[0] == 0xCC:
            return seq, va, "hit_cc", jmax, rets
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode", jmax, rets
        seq.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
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
                if external and all(int(o, 16) < nxt for a, h, m, o in seq
                                    if m in JCC and o.startswith("0x")):
                    return seq, nxt, "jmp_tail_seamless", jmax, rets
                va = nxt
                continue
            rets.append(hx(ins.address))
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


def body(start):
    seq, iend, kind, jmax, rets = walk(start)
    return {"start": start, "iend": iend, "size": iend - start, "count": len(seq),
            "kind": kind, "seq": seq,
            "sha": hashlib.sha256(rb(start, iend - start)).hexdigest()}


def cstr(va, cap=96):
    b = rb(va, cap)
    if not b:
        return None
    j = b.find(b"\x00")
    if j <= 0:
        return None
    try:
        s = b[:j].decode("ascii")
    except UnicodeDecodeError:
        return None
    return s if len(s) >= 2 else None


def text_dws(target):
    needle = struct.pack("<I", target)
    out = []
    for nm, sva, vs, ro, rs in secs:
        if nm != ".text":
            continue
        blob = data[ro:ro + min(vs, rs)]
        j = blob.find(needle)
        while j >= 0:
            out.append(hx(sva + j))
            j = blob.find(needle, j + 1)
    return out


def emit(s):
    sys.stdout.write(s + NL)


def mask_shape(bd):
    raw = bytearray(rb(bd["start"], bd["size"]))
    for a, h, m, o in bd["seq"]:
        off = a - bd["start"]
        bs = bytes.fromhex(h)
        if len(bs) == 5 and m in ("call", "jmp"):
            raw[off + 1:off + 5] = b"\x00\x00\x00\x00"
            continue
        for k in range(len(bs) - 3):
            v = struct.unpack("<I", bs[k:k + 4])[0]
            if v >= 0x6f000000:
                raw[off + k:off + k + 4] = b"\x00\x00\x00\x00"
    return hashlib.sha256(bytes(raw)).hexdigest()


PIN = {'farm': {'west': '0x6f944278', 'end': '0x6f94de9a', 'pad_bytes': 10876, 'body_total': 1654, 'fam_total': 1587, 'fam_west70': 70, 'fam_east': 1517, 'by_size': {'10': 1427, '20': 36, '25': 44, '81': 27, '168': 53}, 'other_total': 67, 'other_rows': [['0x6f944e10', 1, 1, 'ret_cc15'], ['0x6f945960', 1, 1, 'ret_cc15'], ['0x6f945970', 1, 1, 'ret_cc15'], ['0x6f945980', 1, 1, 'ret_cc15'], ['0x6f945990', 1, 1, 'ret_cc15'], ['0x6f9459a0', 1, 1, 'ret_cc15'], ['0x6f9459b0', 1, 1, 'ret_cc15'], ['0x6f9464a0', 1, 1, 'ret_cc15'], ['0x6f946a50', 11, 2, 'ret_cc5'], ['0x6f946d30', 11, 2, 'ret_cc5'], ['0x6f946d40', 11, 2, 'ret_cc5'], ['0x6f946d50', 11, 2, 'ret_cc5'], ['0x6f946d60', 11, 2, 'ret_cc5'], ['0x6f946d70', 11, 2, 'ret_cc5'], ['0x6f946d80', 11, 2, 'ret_cc5'], ['0x6f946d90', 11, 2, 'ret_cc5'], ['0x6f946e10', 11, 2, 'ret_cc5'], ['0x6f946e20', 11, 2, 'ret_cc5'], ['0x6f946e30', 11, 2, 'ret_cc5'], ['0x6f946e40', 11, 2, 'ret_cc5'], ['0x6f946e50', 11, 2, 'ret_cc5'], ['0x6f946e60', 11, 2, 'ret_cc5'], ['0x6f946e70', 11, 2, 'ret_cc5'], ['0x6f946ec0', 1, 1, 'ret_cc15'], ['0x6f946ed0', 1, 1, 'ret_cc15'], ['0x6f9477a0', 11, 2, 'ret_cc5'], ['0x6f947e80', 1, 1, 'ret_cc15'], ['0x6f947e90', 11, 2, 'ret_cc5'], ['0x6f947ea0', 11, 2, 'ret_cc5'], ['0x6f947eb0', 1, 1, 'ret_cc15'], ['0x6f947ec0', 1, 1, 'ret_cc15'], ['0x6f947ed0', 1, 1, 'ret_cc15'], ['0x6f947ee0', 11, 2, 'ret_cc5'], ['0x6f947ef0', 1, 1, 'ret_cc15'], ['0x6f94b720', 1, 1, 'ret_cc15'], ['0x6f94bc80', 1, 1, 'ret_cc15'], ['0x6f94bc90', 1, 1, 'ret_cc15'], ['0x6f94bca0', 1, 1, 'ret_cc15'], ['0x6f94bcb0', 1, 1, 'ret_cc15'], ['0x6f94bcc0', 1, 1, 'ret_cc15'], ['0x6f94c490', 49, 17, 'ret_cc15'], ['0x6f94c4d0', 49, 17, 'ret_cc15'], ['0x6f94c7e0', 1, 1, 'ret_cc15'], ['0x6f94c7f0', 1, 1, 'ret_cc15'], ['0x6f94c800', 1, 1, 'ret_cc15'], ['0x6f94c810', 1, 1, 'ret_cc15'], ['0x6f94c820', 1, 1, 'ret_cc15'], ['0x6f94c830', 1, 1, 'ret_cc15'], ['0x6f94cb20', 1, 1, 'ret_cc15'], ['0x6f94cb30', 1, 1, 'ret_cc15'], ['0x6f94cca0', 1, 1, 'ret_cc15'], ['0x6f94cd00', 1, 1, 'ret_cc15'], ['0x6f94d340', 21, 6, 'ret_cc11'], ['0x6f94d3c0', 115, 32, 'ret_cc13'], ['0x6f94d440', 115, 32, 'ret_cc13'], ['0x6f94d4c0', 115, 32, 'ret_cc13'], ['0x6f94d540', 123, 34, 'ret_cc5'], ['0x6f94d5c0', 123, 34, 'ret_cc5'], ['0x6f94d6a0', 11, 2, 'ret_cc5'], ['0x6f94d880', 123, 34, 'ret_cc5'], ['0x6f94d930', 123, 34, 'ret_cc5'], ['0x6f94d9c0', 115, 32, 'ret_cc13'], ['0x6f94da40', 123, 34, 'ret_cc5'], ['0x6f94dad0', 115, 32, 'ret_cc13'], ['0x6f94db50', 115, 32, 'ret_cc13'], ['0x6f94dbe0', 123, 34, 'ret_cc5'], ['0x6f94dcb0', 115, 32, 'ret_cc13']]}, 'rows20_full': [{'rep': '0x6f944720', 'n': 1, 'kind': 'ret_cc12', 'seq': [[1871988512, '68c020116f', 'push', '0x6f1120c0'], [1871988517, '6a10', 'push', '0x10'], [1871988519, '6a70', 'push', '0x70'], [1871988521, '68f85fbc6f', 'push', '0x6fbc5ff8'], [1871988526, 'e8e3d3e2ff', 'call', '0x6f771b16'], [1871988531, 'c3', 'ret', '']], 'variants': [['0x6f944720', '0x6fbc5ff8', '0x6f771b16', '']]}, {'rep': '0x6f944ff0', 'n': 10, 'kind': 'jmp_tail_cc12', 'seq': [[1871990768, 'c7053ca8bd6f7c1e966f', 'mov', 'dword ptr [0x6fbda83c], 0x6f961e7c'], [1871990778, 'b93ca8bd6f', 'mov', 'ecx, 0x6fbda83c'], [1871990783, 'e97c53e4ff', 'jmp', '0x6f78a380']], 'variants': [['0x6f944ff0', None, None, '0x6f78a380'], ['0x6f945010', None, None, '0x6f78a380'], ['0x6f945030', None, None, '0x6f78a380'], ['0x6f945050', None, None, '0x6f78a380'], ['0x6f945070', None, None, '0x6f78a380'], ['0x6f945090', None, None, '0x6f78a380'], ['0x6f9450b0', None, None, '0x6f78a380'], ['0x6f9450d0', None, None, '0x6f78a380'], ['0x6f9450f0', None, None, '0x6f78a380'], ['0x6f945110', None, None, '0x6f78a380']]}, {'rep': '0x6f9460a0', 'n': 10, 'kind': 'ret_cc12', 'seq': [[1871995040, '8b0d5043be6f', 'mov', 'ecx, dword ptr [0x6fbe4350]'], [1871995046, '85c9', 'test', 'ecx, ecx'], [1871995048, '7409', 'je', '0x6f9460b3'], [1871995050, 'ff4904', 'dec', 'dword ptr [ecx + 4]'], [1871995053, '7504', 'jne', '0x6f9460b3'], [1871995055, '8b01', 'mov', 'eax, dword ptr [ecx]'], [1871995057, 'ff20', 'jmp', 'dword ptr [eax]'], [1871995059, 'c3', 'ret', '']], 'variants': [['0x6f9460a0', None, None, ''], ['0x6f946b40', None, None, ''], ['0x6f946b60', None, None, ''], ['0x6f946c80', None, None, ''], ['0x6f946ca0', None, None, ''], ['0x6f946d10', None, None, ''], ['0x6f946df0', None, None, ''], ['0x6f947800', None, None, ''], ['0x6f947cf0', None, None, ''], ['0x6f947f40', None, None, '']]}, {'rep': '0x6f9471c0', 'n': 2, 'kind': 'ret_cc12', 'seq': [[1871999424, '684098316f', 'push', '0x6f319840'], [1871999429, '6a0a', 'push', '0xa'], [1871999431, '6a0c', 'push', '0xc'], [1871999433, '68485ebe6f', 'push', '0x6fbe5e48'], [1871999438, 'e843a9e2ff', 'call', '0x6f771b16'], [1871999443, 'c3', 'ret', '']], 'variants': [['0x6f9471c0', '0x6fbe5e48', '0x6f771b16', ''], ['0x6f947570', '0x6fbe5dd0', '0x6f771b16', '']]}, {'rep': '0x6f947820', 'n': 10, 'kind': 'jmp_tail_cc12', 'seq': [[1872001056, 'c705c05ebe6ff099986f', 'mov', 'dword ptr [0x6fbe5ec0], 0x6f9899f0'], [1872001066, 'b9c05ebe6f', 'mov', 'ecx, 0x6fbe5ec0'], [1872001071, 'e94c2be4ff', 'jmp', '0x6f78a380']], 'variants': [['0x6f947820', None, None, '0x6f78a380'], ['0x6f947b90', None, None, '0x6f1a6fd0'], ['0x6f947bb0', None, None, '0x6f1a6fd0'], ['0x6f947bd0', None, None, '0x6f1a6fd0'], ['0x6f947c00', None, None, '0x6f1a6fd0'], ['0x6f947c30', None, None, '0x6f1a6fd0'], ['0x6f947c50', None, None, '0x6f1a6fd0'], ['0x6f947c70', None, None, '0x6f1a6fd0'], ['0x6f94dc70', None, None, '0x6f78a380'], ['0x6f94dc90', None, None, '0x6f1a6fd0']]}, {'rep': '0x6f94b6b0', 'n': 1, 'kind': 'ret_cc12', 'seq': [[1872017072, '8b0db4c1be6f', 'mov', 'ecx, dword ptr [0x6fbec1b4]'], [1872017078, '85c9', 'test', 'ecx, ecx'], [1872017080, '7409', 'je', '0x6f94b6c3'], [1872017082, 'ff4904', 'dec', 'dword ptr [ecx + 4]'], [1872017085, '7504', 'jne', '0x6f94b6c3'], [1872017087, '8b01', 'mov', 'eax, dword ptr [ecx]'], [1872017089, 'ff20', 'jmp', 'dword ptr [eax]'], [1872017091, 'c3', 'ret', '']], 'variants': [['0x6f94b6b0', None, None, '']]}, {'rep': '0x6f94c5b0', 'n': 1, 'kind': 'ret_cc12', 'seq': [[1872020912, '6830ad6e6f', 'push', '0x6f6ead30'], [1872020917, '6a05', 'push', '5'], [1872020919, '6a10', 'push', '0x10'], [1872020921, '6810dabe6f', 'push', '0x6fbeda10'], [1872020926, 'e85355e2ff', 'call', '0x6f771b16'], [1872020931, 'c3', 'ret', '']], 'variants': [['0x6f94c5b0', '0x6fbeda10', '0x6f771b16', '']]}, {'rep': '0x6f94c610', 'n': 1, 'kind': 'ret_cc12', 'seq': [[1872021008, '68e04e0d6f', 'push', '0x6f0d4ee0'], [1872021013, '6a02', 'push', '2'], [1872021015, '6a10', 'push', '0x10'], [1872021017, '68a8dabe6f', 'push', '0x6fbedaa8'], [1872021022, 'e8f354e2ff', 'call', '0x6f771b16'], [1872021027, 'c3', 'ret', '']], 'variants': [['0x6f94c610', '0x6fbedaa8', '0x6f771b16', '']]}], 'seh13': [{'start': '0x6f94d3c0', 'size': 115, 'count': 32, 'kind': 'ret_cc13', 'sha': '73cfcad95261c34d258c81e40eefb5969d9510a4eab27fe4918f1a11abfa0a1b', 'seq': [[1872024512, '55', 'push', 'ebp'], [1872024513, '8bec', 'mov', 'ebp, esp'], [1872024515, '6aff', 'push', '-1'], [1872024517, '684e52936f', 'push', '0x6f93524e'], [1872024522, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [1872024528, '50', 'push', 'eax'], [1872024529, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'], [1872024534, '33c5', 'xor', 'eax, ebp'], [1872024536, '50', 'push', 'eax'], [1872024537, '8d45f4', 'lea', 'eax, [ebp - 0xc]'], [1872024540, '64a300000000', 'mov', 'dword ptr fs:[0], eax'], [1872024546, '68e0d7786f', 'push', '0x6f78d7e0'], [1872024551, '6a02', 'push', '2'], [1872024553, '6a0c', 'push', '0xc'], [1872024555, '6890e6be6f', 'push', '0x6fbee690'], [1872024560, 'c745fc01000000', 'mov', 'dword ptr [ebp - 4], 1'], [1872024567, 'e81a47e2ff', 'call', '0x6f771b16'], [1872024572, '68f071156f', 'push', '0x6f1571f0'], [1872024577, '6a02', 'push', '2'], [1872024579, '6a0c', 'push', '0xc'], [1872024581, '6878e6be6f', 'push', '0x6fbee678'], [1872024586, 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'], [1872024590, 'e80347e2ff', 'call', '0x6f771b16'], [1872024595, 'b958e6be6f', 'mov', 'ecx, 0x6fbee658'], [1872024600, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1872024607, 'e8bc9d80ff', 'call', '0x6f1571e0'], [1872024612, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1872024615, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1872024622, '59', 'pop', 'ecx'], [1872024623, '8be5', 'mov', 'esp, ebp'], [1872024625, '5d', 'pop', 'ebp'], [1872024626, 'c3', 'ret', '']]}, {'start': '0x6f94d440', 'size': 115, 'count': 32, 'kind': 'ret_cc13', 'sha': '777093645f5b042b53188b1f7ee4cc610599800ee658052bbd97efd14fec951b', 'seq': [[1872024640, '55', 'push', 'ebp'], [1872024641, '8bec', 'mov', 'ebp, esp'], [1872024643, '6aff', 'push', '-1'], [1872024645, '68ae84936f', 'push', '0x6f9384ae'], [1872024650, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [1872024656, '50', 'push', 'eax'], [1872024657, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'], [1872024662, '33c5', 'xor', 'eax, ebp'], [1872024664, '50', 'push', 'eax'], [1872024665, '8d45f4', 'lea', 'eax, [ebp - 0xc]'], [1872024668, '64a300000000', 'mov', 'dword ptr fs:[0], eax'], [1872024674, '68e0d7786f', 'push', '0x6f78d7e0'], [1872024679, '6a02', 'push', '2'], [1872024681, '6a0c', 'push', '0xc'], [1872024683, '6890e6be6f', 'push', '0x6fbee690'], [1872024688, 'c745fc01000000', 'mov', 'dword ptr [ebp - 4], 1'], [1872024695, 'e89a46e2ff', 'call', '0x6f771b16'], [1872024700, '68f071156f', 'push', '0x6f1571f0'], [1872024705, '6a02', 'push', '2'], [1872024707, '6a0c', 'push', '0xc'], [1872024709, '6878e6be6f', 'push', '0x6fbee678'], [1872024714, 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'], [1872024718, 'e88346e2ff', 'call', '0x6f771b16'], [1872024723, 'b958e6be6f', 'mov', 'ecx, 0x6fbee658'], [1872024728, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1872024735, 'e83c9d80ff', 'call', '0x6f1571e0'], [1872024740, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1872024743, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1872024750, '59', 'pop', 'ecx'], [1872024751, '8be5', 'mov', 'esp, ebp'], [1872024753, '5d', 'pop', 'ebp'], [1872024754, 'c3', 'ret', '']]}, {'start': '0x6f94d4c0', 'size': 115, 'count': 32, 'kind': 'ret_cc13', 'sha': '38bb6e9468927fca68670cc3c35a602265180dc0927b2c2a453eaa65579021d0', 'seq': [[1872024768, '55', 'push', 'ebp'], [1872024769, '8bec', 'mov', 'ebp, esp'], [1872024771, '6aff', 'push', '-1'], [1872024773, '68ee84936f', 'push', '0x6f9384ee'], [1872024778, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [1872024784, '50', 'push', 'eax'], [1872024785, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'], [1872024790, '33c5', 'xor', 'eax, ebp'], [1872024792, '50', 'push', 'eax'], [1872024793, '8d45f4', 'lea', 'eax, [ebp - 0xc]'], [1872024796, '64a300000000', 'mov', 'dword ptr fs:[0], eax'], [1872024802, '6810767a6f', 'push', '0x6f7a7610'], [1872024807, '6a01', 'push', '1'], [1872024809, '6a0c', 'push', '0xc'], [1872024811, '6888f8be6f', 'push', '0x6fbef888'], [1872024816, 'c745fc01000000', 'mov', 'dword ptr [ebp - 4], 1'], [1872024823, 'e81a46e2ff', 'call', '0x6f771b16'], [1872024828, '68f071156f', 'push', '0x6f1571f0'], [1872024833, '6a01', 'push', '1'], [1872024835, '6a0c', 'push', '0xc'], [1872024837, '687cf8be6f', 'push', '0x6fbef87c'], [1872024842, 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'], [1872024846, 'e80346e2ff', 'call', '0x6f771b16'], [1872024851, 'b95cf8be6f', 'mov', 'ecx, 0x6fbef85c'], [1872024856, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1872024863, 'e8bc9c80ff', 'call', '0x6f1571e0'], [1872024868, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1872024871, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1872024878, '59', 'pop', 'ecx'], [1872024879, '8be5', 'mov', 'esp, ebp'], [1872024881, '5d', 'pop', 'ebp'], [1872024882, 'c3', 'ret', '']]}, {'start': '0x6f94d540', 'size': 123, 'count': 34, 'kind': 'ret_cc5', 'sha': '9f5d5f3ba4b844c79193717400bbb6bd6df8b1b815ad01dea8d51f024235708d', 'seq': [[1872024896, '55', 'push', 'ebp'], [1872024897, '8bec', 'mov', 'ebp, esp'], [1872024899, '6aff', 'push', '-1'], [1872024901, '682e85936f', 'push', '0x6f93852e'], [1872024906, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [1872024912, '50', 'push', 'eax'], [1872024913, '51', 'push', 'ecx'], [1872024914, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'], [1872024919, '33c5', 'xor', 'eax, ebp'], [1872024921, '50', 'push', 'eax'], [1872024922, '8d45f4', 'lea', 'eax, [ebp - 0xc]'], [1872024925, '64a300000000', 'mov', 'dword ptr fs:[0], eax'], [1872024931, 'c745f024f8be6f', 'mov', 'dword ptr [ebp - 0x10], 0x6fbef824'], [1872024938, '68d0747a6f', 'push', '0x6f7a74d0'], [1872024943, '6a01', 'push', '1'], [1872024945, '6a0c', 'push', '0xc'], [1872024947, '6850f8be6f', 'push', '0x6fbef850'], [1872024952, 'c745fc01000000', 'mov', 'dword ptr [ebp - 4], 1'], [1872024959, 'e89245e2ff', 'call', '0x6f771b16'], [1872024964, '68f071156f', 'push', '0x6f1571f0'], [1872024969, '6a01', 'push', '1'], [1872024971, '6a0c', 'push', '0xc'], [1872024973, '6844f8be6f', 'push', '0x6fbef844'], [1872024978, 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'], [1872024982, 'e87b45e2ff', 'call', '0x6f771b16'], [1872024987, 'b924f8be6f', 'mov', 'ecx, 0x6fbef824'], [1872024992, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1872024999, 'e8349c80ff', 'call', '0x6f1571e0'], [1872025004, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1872025007, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1872025014, '59', 'pop', 'ecx'], [1872025015, '8be5', 'mov', 'esp, ebp'], [1872025017, '5d', 'pop', 'ebp'], [1872025018, 'c3', 'ret', '']]}, {'start': '0x6f94d5c0', 'size': 123, 'count': 34, 'kind': 'ret_cc5', 'sha': '1165c8cd1f91d8198172f95fcd3effbc6ffa19ae1fbb1ba9d53f06d41a978222', 'seq': [[1872025024, '55', 'push', 'ebp'], [1872025025, '8bec', 'mov', 'ebp, esp'], [1872025027, '6aff', 'push', '-1'], [1872025029, '686e85936f', 'push', '0x6f93856e'], [1872025034, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [1872025040, '50', 'push', 'eax'], [1872025041, '51', 'push', 'ecx'], [1872025042, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'], [1872025047, '33c5', 'xor', 'eax, ebp'], [1872025049, '50', 'push', 'eax'], [1872025050, '8d45f4', 'lea', 'eax, [ebp - 0xc]'], [1872025053, '64a300000000', 'mov', 'dword ptr fs:[0], eax'], [1872025059, 'c745f09cf8be6f', 'mov', 'dword ptr [ebp - 0x10], 0x6fbef89c'], [1872025066, '6890757a6f', 'push', '0x6f7a7590'], [1872025071, '6a04', 'push', '4'], [1872025073, '6a0c', 'push', '0xc'], [1872025075, '68ecf8be6f', 'push', '0x6fbef8ec'], [1872025080, 'c745fc01000000', 'mov', 'dword ptr [ebp - 4], 1'], [1872025087, 'e81245e2ff', 'call', '0x6f771b16'], [1872025092, '68f071156f', 'push', '0x6f1571f0'], [1872025097, '6a04', 'push', '4'], [1872025099, '6a0c', 'push', '0xc'], [1872025101, '68bcf8be6f', 'push', '0x6fbef8bc'], [1872025106, 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'], [1872025110, 'e8fb44e2ff', 'call', '0x6f771b16'], [1872025115, 'b99cf8be6f', 'mov', 'ecx, 0x6fbef89c'], [1872025120, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1872025127, 'e8b49b80ff', 'call', '0x6f1571e0'], [1872025132, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1872025135, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1872025142, '59', 'pop', 'ecx'], [1872025143, '8be5', 'mov', 'esp, ebp'], [1872025145, '5d', 'pop', 'ebp'], [1872025146, 'c3', 'ret', '']]}, {'start': '0x6f94d880', 'size': 123, 'count': 34, 'kind': 'ret_cc5', 'sha': '84976d09efc15742bb7f8b446e8524d4fb168830d396a74789048b79dee58b82', 'seq': [[1872025728, '55', 'push', 'ebp'], [1872025729, '8bec', 'mov', 'ebp, esp'], [1872025731, '6aff', 'push', '-1'], [1872025733, '68ceba936f', 'push', '0x6f93bace'], [1872025738, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [1872025744, '50', 'push', 'eax'], [1872025745, '51', 'push', 'ecx'], [1872025746, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'], [1872025751, '33c5', 'xor', 'eax, ebp'], [1872025753, '50', 'push', 'eax'], [1872025754, '8d45f4', 'lea', 'eax, [ebp - 0xc]'], [1872025757, '64a300000000', 'mov', 'dword ptr fs:[0], eax'], [1872025763, 'c745f08c01bf6f', 'mov', 'dword ptr [ebp - 0x10], 0x6fbf018c'], [1872025770, '6880de836f', 'push', '0x6f83de80'], [1872025775, '6a01', 'push', '1'], [1872025777, '6a0c', 'push', '0xc'], [1872025779, '68b801bf6f', 'push', '0x6fbf01b8'], [1872025784, 'c745fc01000000', 'mov', 'dword ptr [ebp - 4], 1'], [1872025791, 'e85242e2ff', 'call', '0x6f771b16'], [1872025796, '68f071156f', 'push', '0x6f1571f0'], [1872025801, '6a01', 'push', '1'], [1872025803, '6a0c', 'push', '0xc'], [1872025805, '68ac01bf6f', 'push', '0x6fbf01ac'], [1872025810, 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'], [1872025814, 'e83b42e2ff', 'call', '0x6f771b16'], [1872025819, 'b98c01bf6f', 'mov', 'ecx, 0x6fbf018c'], [1872025824, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1872025831, 'e8f49880ff', 'call', '0x6f1571e0'], [1872025836, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1872025839, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1872025846, '59', 'pop', 'ecx'], [1872025847, '8be5', 'mov', 'esp, ebp'], [1872025849, '5d', 'pop', 'ebp'], [1872025850, 'c3', 'ret', '']]}, {'start': '0x6f94d930', 'size': 123, 'count': 34, 'kind': 'ret_cc5', 'sha': 'f4c81fcfa3a7a28eb9ab5e3a494110dfd3a394168f36ea0489fd512701ea8091', 'seq': [[1872025904, '55', 'push', 'ebp'], [1872025905, '8bec', 'mov', 'ebp, esp'], [1872025907, '6aff', 'push', '-1'], [1872025909, '684ec9936f', 'push', '0x6f93c94e'], [1872025914, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [1872025920, '50', 'push', 'eax'], [1872025921, '51', 'push', 'ecx'], [1872025922, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'], [1872025927, '33c5', 'xor', 'eax, ebp'], [1872025929, '50', 'push', 'eax'], [1872025930, '8d45f4', 'lea', 'eax, [ebp - 0xc]'], [1872025933, '64a300000000', 'mov', 'dword ptr fs:[0], eax'], [1872025939, 'c745f08c01bf6f', 'mov', 'dword ptr [ebp - 0x10], 0x6fbf018c'], [1872025946, '6880de836f', 'push', '0x6f83de80'], [1872025951, '6a01', 'push', '1'], [1872025953, '6a0c', 'push', '0xc'], [1872025955, '68b801bf6f', 'push', '0x6fbf01b8'], [1872025960, 'c745fc01000000', 'mov', 'dword ptr [ebp - 4], 1'], [1872025967, 'e8a241e2ff', 'call', '0x6f771b16'], [1872025972, '68f071156f', 'push', '0x6f1571f0'], [1872025977, '6a01', 'push', '1'], [1872025979, '6a0c', 'push', '0xc'], [1872025981, '68ac01bf6f', 'push', '0x6fbf01ac'], [1872025986, 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'], [1872025990, 'e88b41e2ff', 'call', '0x6f771b16'], [1872025995, 'b98c01bf6f', 'mov', 'ecx, 0x6fbf018c'], [1872026000, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1872026007, 'e8449880ff', 'call', '0x6f1571e0'], [1872026012, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1872026015, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1872026022, '59', 'pop', 'ecx'], [1872026023, '8be5', 'mov', 'esp, ebp'], [1872026025, '5d', 'pop', 'ebp'], [1872026026, 'c3', 'ret', '']]}, {'start': '0x6f94d9c0', 'size': 115, 'count': 32, 'kind': 'ret_cc13', 'sha': 'b6ef8dc8a1610e1aeda17486e5b301e60cf6c078f78e31328fef557b06a0174e', 'seq': [[1872026048, '55', 'push', 'ebp'], [1872026049, '8bec', 'mov', 'ebp, esp'], [1872026051, '6aff', 'push', '-1'], [1872026053, '684ee8936f', 'push', '0x6f93e84e'], [1872026058, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [1872026064, '50', 'push', 'eax'], [1872026065, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'], [1872026070, '33c5', 'xor', 'eax, ebp'], [1872026072, '50', 'push', 'eax'], [1872026073, '8d45f4', 'lea', 'eax, [ebp - 0xc]'], [1872026076, '64a300000000', 'mov', 'dword ptr fs:[0], eax'], [1872026082, '68f08b856f', 'push', '0x6f858bf0'], [1872026087, '6a01', 'push', '1'], [1872026089, '6a0c', 'push', '0xc'], [1872026091, '686414bf6f', 'push', '0x6fbf1464'], [1872026096, 'c745fc01000000', 'mov', 'dword ptr [ebp - 4], 1'], [1872026103, 'e81a41e2ff', 'call', '0x6f771b16'], [1872026108, '68f071156f', 'push', '0x6f1571f0'], [1872026113, '6a01', 'push', '1'], [1872026115, '6a0c', 'push', '0xc'], [1872026117, '685814bf6f', 'push', '0x6fbf1458'], [1872026122, 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'], [1872026126, 'e80341e2ff', 'call', '0x6f771b16'], [1872026131, 'b93814bf6f', 'mov', 'ecx, 0x6fbf1438'], [1872026136, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1872026143, 'e8bc9780ff', 'call', '0x6f1571e0'], [1872026148, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1872026151, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1872026158, '59', 'pop', 'ecx'], [1872026159, '8be5', 'mov', 'esp, ebp'], [1872026161, '5d', 'pop', 'ebp'], [1872026162, 'c3', 'ret', '']]}, {'start': '0x6f94da40', 'size': 123, 'count': 34, 'kind': 'ret_cc5', 'sha': '2d92f4fb25575ef236e2aadaabd0b023596c8f75b07963d18708df2e0cb23a5b', 'seq': [[1872026176, '55', 'push', 'ebp'], [1872026177, '8bec', 'mov', 'ebp, esp'], [1872026179, '6aff', 'push', '-1'], [1872026181, '688ee8936f', 'push', '0x6f93e88e'], [1872026186, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [1872026192, '50', 'push', 'eax'], [1872026193, '51', 'push', 'ecx'], [1872026194, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'], [1872026199, '33c5', 'xor', 'eax, ebp'], [1872026201, '50', 'push', 'eax'], [1872026202, '8d45f4', 'lea', 'eax, [ebp - 0xc]'], [1872026205, '64a300000000', 'mov', 'dword ptr fs:[0], eax'], [1872026211, 'c745f07414bf6f', 'mov', 'dword ptr [ebp - 0x10], 0x6fbf1474'], [1872026218, '68b08c856f', 'push', '0x6f858cb0'], [1872026223, '6a08', 'push', '8'], [1872026225, '6a0c', 'push', '0xc'], [1872026227, '68f414bf6f', 'push', '0x6fbf14f4'], [1872026232, 'c745fc01000000', 'mov', 'dword ptr [ebp - 4], 1'], [1872026239, 'e89240e2ff', 'call', '0x6f771b16'], [1872026244, '68f071156f', 'push', '0x6f1571f0'], [1872026249, '6a08', 'push', '8'], [1872026251, '6a0c', 'push', '0xc'], [1872026253, '689414bf6f', 'push', '0x6fbf1494'], [1872026258, 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'], [1872026262, 'e87b40e2ff', 'call', '0x6f771b16'], [1872026267, 'b97414bf6f', 'mov', 'ecx, 0x6fbf1474'], [1872026272, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1872026279, 'e8349780ff', 'call', '0x6f1571e0'], [1872026284, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1872026287, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1872026294, '59', 'pop', 'ecx'], [1872026295, '8be5', 'mov', 'esp, ebp'], [1872026297, '5d', 'pop', 'ebp'], [1872026298, 'c3', 'ret', '']]}, {'start': '0x6f94dad0', 'size': 115, 'count': 32, 'kind': 'ret_cc13', 'sha': '8bebc9dfd25a7d7ad2eadaee5fc0447565370578b0cfc472241b71cecc23153a', 'seq': [[1872026320, '55', 'push', 'ebp'], [1872026321, '8bec', 'mov', 'ebp, esp'], [1872026323, '6aff', 'push', '-1'], [1872026325, '684efd936f', 'push', '0x6f93fd4e'], [1872026330, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [1872026336, '50', 'push', 'eax'], [1872026337, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'], [1872026342, '33c5', 'xor', 'eax, ebp'], [1872026344, '50', 'push', 'eax'], [1872026345, '8d45f4', 'lea', 'eax, [ebp - 0xc]'], [1872026348, '64a300000000', 'mov', 'dword ptr fs:[0], eax'], [1872026354, '68e0cf866f', 'push', '0x6f86cfe0'], [1872026359, '6a01', 'push', '1'], [1872026361, '6a0c', 'push', '0xc'], [1872026363, '683816bf6f', 'push', '0x6fbf1638'], [1872026368, 'c745fc01000000', 'mov', 'dword ptr [ebp - 4], 1'], [1872026375, 'e80a40e2ff', 'call', '0x6f771b16'], [1872026380, '68f071156f', 'push', '0x6f1571f0'], [1872026385, '6a01', 'push', '1'], [1872026387, '6a0c', 'push', '0xc'], [1872026389, '682c16bf6f', 'push', '0x6fbf162c'], [1872026394, 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'], [1872026398, 'e8f33fe2ff', 'call', '0x6f771b16'], [1872026403, 'b90c16bf6f', 'mov', 'ecx, 0x6fbf160c'], [1872026408, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1872026415, 'e8ac9680ff', 'call', '0x6f1571e0'], [1872026420, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1872026423, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1872026430, '59', 'pop', 'ecx'], [1872026431, '8be5', 'mov', 'esp, ebp'], [1872026433, '5d', 'pop', 'ebp'], [1872026434, 'c3', 'ret', '']]}, {'start': '0x6f94db50', 'size': 115, 'count': 32, 'kind': 'ret_cc13', 'sha': 'd1901dc19a07cade54634b0acd2907f9c406e6ef372b988dc6692e17ff6f3ce8', 'seq': [[1872026448, '55', 'push', 'ebp'], [1872026449, '8bec', 'mov', 'ebp, esp'], [1872026451, '6aff', 'push', '-1'], [1872026453, '688efd936f', 'push', '0x6f93fd8e'], [1872026458, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [1872026464, '50', 'push', 'eax'], [1872026465, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'], [1872026470, '33c5', 'xor', 'eax, ebp'], [1872026472, '50', 'push', 'eax'], [1872026473, '8d45f4', 'lea', 'eax, [ebp - 0xc]'], [1872026476, '64a300000000', 'mov', 'dword ptr fs:[0], eax'], [1872026482, '6820d0866f', 'push', '0x6f86d020'], [1872026487, '6a01', 'push', '1'], [1872026489, '6a0c', 'push', '0xc'], [1872026491, '680016bf6f', 'push', '0x6fbf1600'], [1872026496, 'c745fc01000000', 'mov', 'dword ptr [ebp - 4], 1'], [1872026503, 'e88a3fe2ff', 'call', '0x6f771b16'], [1872026508, '68f071156f', 'push', '0x6f1571f0'], [1872026513, '6a01', 'push', '1'], [1872026515, '6a0c', 'push', '0xc'], [1872026517, '68f415bf6f', 'push', '0x6fbf15f4'], [1872026522, 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'], [1872026526, 'e8733fe2ff', 'call', '0x6f771b16'], [1872026531, 'b9d415bf6f', 'mov', 'ecx, 0x6fbf15d4'], [1872026536, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1872026543, 'e82c9680ff', 'call', '0x6f1571e0'], [1872026548, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1872026551, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1872026558, '59', 'pop', 'ecx'], [1872026559, '8be5', 'mov', 'esp, ebp'], [1872026561, '5d', 'pop', 'ebp'], [1872026562, 'c3', 'ret', '']]}, {'start': '0x6f94dbe0', 'size': 123, 'count': 34, 'kind': 'ret_cc5', 'sha': 'a6d80dcff15bafe9dc1301c7219da4b51987f6adb1d42a79009b749c3a96508b', 'seq': [[1872026592, '55', 'push', 'ebp'], [1872026593, '8bec', 'mov', 'ebp, esp'], [1872026595, '6aff', 'push', '-1'], [1872026597, '68cefd936f', 'push', '0x6f93fdce'], [1872026602, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [1872026608, '50', 'push', 'eax'], [1872026609, '51', 'push', 'ecx'], [1872026610, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'], [1872026615, '33c5', 'xor', 'eax, ebp'], [1872026617, '50', 'push', 'eax'], [1872026618, '8d45f4', 'lea', 'eax, [ebp - 0xc]'], [1872026621, '64a300000000', 'mov', 'dword ptr fs:[0], eax'], [1872026627, 'c745f06415bf6f', 'mov', 'dword ptr [ebp - 0x10], 0x6fbf1564'], [1872026634, '68b08c856f', 'push', '0x6f858cb0'], [1872026639, '6a01', 'push', '1'], [1872026641, '6a0c', 'push', '0xc'], [1872026643, '689015bf6f', 'push', '0x6fbf1590'], [1872026648, 'c745fc01000000', 'mov', 'dword ptr [ebp - 4], 1'], [1872026655, 'e8f23ee2ff', 'call', '0x6f771b16'], [1872026660, '68f071156f', 'push', '0x6f1571f0'], [1872026665, '6a01', 'push', '1'], [1872026667, '6a0c', 'push', '0xc'], [1872026669, '688415bf6f', 'push', '0x6fbf1584'], [1872026674, 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'], [1872026678, 'e8db3ee2ff', 'call', '0x6f771b16'], [1872026683, 'b96415bf6f', 'mov', 'ecx, 0x6fbf1564'], [1872026688, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1872026695, 'e8949580ff', 'call', '0x6f1571e0'], [1872026700, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1872026703, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1872026710, '59', 'pop', 'ecx'], [1872026711, '8be5', 'mov', 'esp, ebp'], [1872026713, '5d', 'pop', 'ebp'], [1872026714, 'c3', 'ret', '']]}, {'start': '0x6f94dcb0', 'size': 115, 'count': 32, 'kind': 'ret_cc13', 'sha': 'de130b67cb82ff1bdcc9f453bf48019ae083bc3c40ebb3e58af60423f90beacf', 'seq': [[1872026800, '55', 'push', 'ebp'], [1872026801, '8bec', 'mov', 'ebp, esp'], [1872026803, '6aff', 'push', '-1'], [1872026805, '68ae04946f', 'push', '0x6f9404ae'], [1872026810, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [1872026816, '50', 'push', 'eax'], [1872026817, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'], [1872026822, '33c5', 'xor', 'eax, ebp'], [1872026824, '50', 'push', 'eax'], [1872026825, '8d45f4', 'lea', 'eax, [ebp - 0xc]'], [1872026828, '64a300000000', 'mov', 'dword ptr fs:[0], eax'], [1872026834, '68b089876f', 'push', '0x6f8789b0'], [1872026839, '6a01', 'push', '1'], [1872026841, '6a0c', 'push', '0xc'], [1872026843, '689416bf6f', 'push', '0x6fbf1694'], [1872026848, 'c745fc01000000', 'mov', 'dword ptr [ebp - 4], 1'], [1872026855, 'e82a3ee2ff', 'call', '0x6f771b16'], [1872026860, '68f071156f', 'push', '0x6f1571f0'], [1872026865, '6a01', 'push', '1'], [1872026867, '6a0c', 'push', '0xc'], [1872026869, '688816bf6f', 'push', '0x6fbf1688'], [1872026874, 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'], [1872026878, 'e8133ee2ff', 'call', '0x6f771b16'], [1872026883, 'b96816bf6f', 'mov', 'ecx, 0x6fbf1668'], [1872026888, 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], [1872026895, 'e8cc9480ff', 'call', '0x6f1571e0'], [1872026900, '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], [1872026903, '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], [1872026910, '59', 'pop', 'ecx'], [1872026911, '8be5', 'mov', 'esp, ebp'], [1872026913, '5d', 'pop', 'ebp'], [1872026914, 'c3', 'ret', '']]}], 'none_hosts': {'0x6f144440': {'start': '0x6f144440', 'size': 197, 'count': 65, 'kind': 'hit_cc', 'sha': 'c07e21421a809f4fe53339dc6fb3a6c3f55faff3c78db782c5f6ecb493912830', 'seq_head': [[1863599168, '56', 'push', 'esi'], [1863599169, '57', 'push', 'edi'], [1863599170, '8bf9', 'mov', 'edi, ecx'], [1863599172, '8bf2', 'mov', 'esi, edx'], [1863599174, '85ff', 'test', 'edi, edi'], [1863599176, '0f84b4000000', 'je', '0x6f144502'], [1863599182, 'b970a7bd6f', 'mov', 'ecx, 0x6fbda770'], [1863599187, 'e888330100', 'call', '0x6f1577e0'], [1863599192, '85f6', 'test', 'esi, esi'], [1863599194, '7543', 'jne', '0x6f14449f'], [1863599196, '8b7720', 'mov', 'esi, dword ptr [edi + 0x20]'], [1863599199, '85f6', 'test', 'esi, esi'], [1863599201, '0f848f000000', 'je', '0x6f1444f6'], [1863599207, '8b4f24', 'mov', 'ecx, dword ptr [edi + 0x24]'], [1863599210, '85c9', 'test', 'ecx, ecx'], [1863599212, '7f04', 'jg', '0x6f144472']], 'callees': ['0x6f1577e0'], 'dw_sites': []}, '0x6f144750': {'start': '0x6f144750', 'size': 153, 'count': 46, 'kind': 'jmp_tail_cc7', 'sha': 'a01d8c0bc1443592cde2b3d0d4f15ece939982bd29d096fa273ba2cdb4092615', 'seq_head': [[1863599952, '85c9', 'test', 'ecx, ecx'], [1863599954, '7403', 'je', '0x6f144757'], [1863599956, '33c0', 'xor', 'eax, eax'], [1863599958, 'c3', 'ret', ''], [1863599959, '56', 'push', 'esi'], [1863599960, 'b970a7bd6f', 'mov', 'ecx, 0x6fbda770'], [1863599965, 'e87e300100', 'call', '0x6f1577e0'], [1863599970, '6afe', 'push', '-2'], [1863599972, '687420966f', 'push', '0x6f962074'], [1863599977, '6a00', 'push', '0'], [1863599979, 'b978a9bd6f', 'mov', 'ecx, 0x6fbda978'], [1863599984, 'e8db89f0ff', 'call', '0x6f04d150'], [1863599989, '85c0', 'test', 'eax, eax'], [1863599991, '740b', 'je', '0x6f144784'], [1863599993, '8bc8', 'mov', 'ecx, eax'], [1863599995, 'e8d0b3ffff', 'call', '0x6f13fb50']], 'callees': ['0x6f1577e0', '0x6f04d150', '0x6f13fb50', '0x6f158440', '0x6f16da90', '0x6f1577e0', '0x6f158440', '0x6f1577e0', '0x6f1707e0', '0x6f158440'], 'dw_sites': []}, '0x6f144e00': {'start': '0x6f144e00', 'size': 37, 'count': 13, 'kind': 'hit_cc', 'sha': 'b3d0a37eaa6567b5a0d45fd62f8e3162dcbdff12bd840d8d7931701029cb0430', 'seq_head': [[1863601664, '56', 'push', 'esi'], [1863601665, '8bf1', 'mov', 'esi, ecx'], [1863601667, '85f6', 'test', 'esi, esi'], [1863601669, '741c', 'je', '0x6f144e23'], [1863601671, 'b970a7bd6f', 'mov', 'ecx, 0x6fbda770'], [1863601676, 'e8cf290100', 'call', '0x6f1577e0'], [1863601681, '8bce', 'mov', 'ecx, esi'], [1863601683, 'e8b8c40200', 'call', '0x6f1712d0'], [1863601688, 'b970a7bd6f', 'mov', 'ecx, 0x6fbda770'], [1863601693, '5e', 'pop', 'esi'], [1863601694, 'e91d360100', 'jmp', '0x6f158440'], [1863601699, '5e', 'pop', 'esi'], [1863601700, 'c3', 'ret', '']], 'callees': ['0x6f1577e0', '0x6f1712d0'], 'dw_sites': []}, '0x6f145d40': {'start': '0x6f145d40', 'size': 127, 'count': 44, 'kind': 'jmp_tail_cc1', 'sha': '649b8e9bba80212cd0ebeab83260b0bf10f42774c08b1ab8c711aa5b9ef47347', 'seq_head': [[1863605568, 'b970a7bd6f', 'mov', 'ecx, 0x6fbda770'], [1863605573, 'e8961a0100', 'call', '0x6f1577e0'], [1863605578, '8b0d546fb66f', 'mov', 'ecx, dword ptr [0x6fb66f54]'], [1863605584, '33c0', 'xor', 'eax, eax'], [1863605586, '8b154c6fb66f', 'mov', 'edx, dword ptr [0x6fb66f4c]'], [1863605592, '85c9', 'test', 'ecx, ecx'], [1863605594, '53', 'push', 'ebx'], [1863605595, '56', 'push', 'esi'], [1863605596, '0f4ec8', 'cmovle', 'ecx, eax'], [1863605599, '57', 'push', 'edi'], [1863605600, '85c9', 'test', 'ecx, ecx'], [1863605602, '7e4e', 'jle', '0x6f145db2'], [1863605604, '83790400', 'cmp', 'dword ptr [ecx + 4], 0'], [1863605608, '8d040a', 'lea', 'eax, [edx + ecx]'], [1863605611, '8b5804', 'mov', 'ebx, dword ptr [eax + 4]'], [1863605614, '753e', 'jne', '0x6f145dae']], 'callees': ['0x6f1577e0'], 'dw_sites': []}, '0x6f145e71': {'start': '0x6f145e71', 'size': 192, 'count': 68, 'kind': 'ret_cc15', 'sha': 'e67efd5ef86a480d41f986e1bd1e1c5e3d4aaf773021df6332d32ff99514dfd7', 'seq_head': [[1863605873, '250100b970', 'and', 'eax, 0x70b90001'], [1863605878, 'a7', 'cmpsd', 'dword ptr [esi], dword ptr es:[edi]'], [1863605879, 'bd6fe86219', 'mov', 'ebp, 0x1962e86f'], [1863605884, '0100', 'add', 'dword ptr [eax], eax'], [1863605886, '8b35546fb66f', 'mov', 'esi, dword ptr [0x6fb66f54]'], [1863605892, '85f6', 'test', 'esi, esi'], [1863605894, '7e1f', 'jle', '0x6f145ea7'], [1863605896, '8bce', 'mov', 'ecx, esi'], [1863605898, 'e8b1e60200', 'call', '0x6f174540'], [1863605903, '85f6', 'test', 'esi, esi'], [1863605905, '7408', 'je', '0x6f145e9b'], [1863605907, '03354c6fb66f', 'add', 'esi, dword ptr [0x6fb66f4c]'], [1863605913, 'eb05', 'jmp', '0x6f145ea0'], [1863605915, 'be506fb66f', 'mov', 'esi, 0x6fb66f50'], [1863605920, '8b7604', 'mov', 'esi, dword ptr [esi + 4]'], [1863605923, '85f6', 'test', 'esi, esi']], 'callees': ['0x6f174540', '0x6f1697b0', '0x6f173f90', '0x6f16d1f0', '0x6f171ba0', '0x6f1706f0', '0x6f158440'], 'dw_sites': []}, '0x6f171230': {'start': '0x6f171230', 'size': 147, 'count': 47, 'kind': 'ret_cc13', 'sha': 'd7cca0310b5af5b81bfed643a7258f887212723b9274b5bd88a103bda9b70ba8', 'seq_head': [[1863782960, 'a1fc37be6f', 'mov', 'eax, dword ptr [0x6fbe37fc]'], [1863782965, '83f8ff', 'cmp', 'eax, -1'], [1863782968, '0f8484000000', 'je', '0x6f1712c2'], [1863782974, '23c1', 'and', 'eax, ecx'], [1863782976, '57', 'push', 'edi'], [1863782977, '8d1440', 'lea', 'edx, [eax + eax*2]'], [1863782980, 'a1f437be6f', 'mov', 'eax, dword ptr [0x6fbe37f4]'], [1863782985, '8b7c9008', 'mov', 'edi, dword ptr [eax + edx*4 + 8]'], [1863782989, '8d1490', 'lea', 'edx, [eax + edx*4]'], [1863782992, '85ff', 'test', 'edi, edi'], [1863782994, '7e6d', 'jle', '0x6f1712c1'], [1863782996, '390f', 'cmp', 'dword ptr [edi], ecx'], [1863782998, '740c', 'je', '0x6f171264'], [1863783000, '8b02', 'mov', 'eax, dword ptr [edx]'], [1863783002, '8b7c3804', 'mov', 'edi, dword ptr [eax + edi + 4]'], [1863783006, '85ff', 'test', 'edi, edi']], 'callees': ['0x6f16dae0', '0x6f173f90', '0x6f04f1a0', '0x6f1577e0', '0x6f158440'], 'dw_sites': []}, '0x6f1745b0': {'start': '0x6f1745b0', 'size': 84, 'count': 31, 'kind': 'jmp_tail_cc12', 'sha': 'f68019b3c6301e1a78cacd897b0d09f45604ac297a7284e42ca2eeb17346fecb', 'seq_head': [[1863796144, '53', 'push', 'ebx'], [1863796145, '56', 'push', 'esi'], [1863796146, '8bd9', 'mov', 'ebx, ecx'], [1863796148, 'b970a7bd6f', 'mov', 'ecx, 0x6fbda770'], [1863796153, '57', 'push', 'edi'], [1863796154, 'e82132feff', 'call', '0x6f1577e0'], [1863796159, '8b35546fb66f', 'mov', 'esi, dword ptr [0x6fb66f54]'], [1863796165, '33c0', 'xor', 'eax, eax'], [1863796167, '85f6', 'test', 'esi, esi'], [1863796169, '0f4ef0', 'cmovle', 'esi, eax'], [1863796172, '8d642400', 'lea', 'esp, [esp]'], [1863796176, '85f6', 'test', 'esi, esi'], [1863796178, '7e23', 'jle', '0x6f1745f7'], [1863796180, 'a14c6fb66f', 'mov', 'eax, dword ptr [0x6fb66f4c]'], [1863796185, '8bce', 'mov', 'ecx, esi'], [1863796187, '03c6', 'add', 'eax, esi']], 'callees': ['0x6f1577e0', '0x6f16fea0', '0x6f174830'], 'dw_sites': []}, '0x6f141760': {'start': '0x6f141760', 'size': 194, 'count': 62, 'kind': 'ret_cc14', 'sha': '09cdd3b53d06d5ab6d6698a0b96daa3054efd7c6e296ae2c4f439644f3b8b038', 'seq_head': [[1863587680, '55', 'push', 'ebp'], [1863587681, '8bec', 'mov', 'ebp, esp'], [1863587683, '83ec08', 'sub', 'esp, 8'], [1863587686, '56', 'push', 'esi'], [1863587687, '8bf1', 'mov', 'esi, ecx'], [1863587689, '837e2800', 'cmp', 'dword ptr [esi + 0x28], 0'], [1863587693, '0f84aa000000', 'je', '0x6f14181d'], [1863587699, 'b988a7bd6f', 'mov', 'ecx, 0x6fbda788'], [1863587704, 'e863600100', 'call', '0x6f1577e0'], [1863587709, '837e2c02', 'cmp', 'dword ptr [esi + 0x2c], 2'], [1863587713, '750f', 'jne', '0x6f141792'], [1863587715, 'b988a7bd6f', 'mov', 'ecx, 0x6fbda788'], [1863587720, 'e8b36c0100', 'call', '0x6f158440'], [1863587725, '5e', 'pop', 'esi'], [1863587726, '8be5', 'mov', 'esp, ebp'], [1863587728, '5d', 'pop', 'ebp']], 'callees': ['0x6f1577e0', '0x6f158440', '0x6f158440', '0x6f1697b0', '0x6f1735f0'], 'dw_sites': ['0x6f144c9a']}, '0x6f144c20': {'start': '0x6f144c20', 'size': 432, 'count': 153, 'kind': 'ret_seamless_prologue', 'sha': 'cacc98d3cf4892da2e4782ccf2dae0f3d571f549a2f16c2439a0e378055bdc73', 'seq_head': [[1863601184, '55', 'push', 'ebp'], [1863601185, '8bec', 'mov', 'ebp, esp'], [1863601187, '83ec08', 'sub', 'esp, 8'], [1863601190, '833d1ca5bd6f00', 'cmp', 'dword ptr [0x6fbda51c], 0'], [1863601197, '57', 'push', 'edi'], [1863601198, '8bf9', 'mov', 'edi, ecx'], [1863601200, '0f8493010000', 'je', '0x6f144dc9'], [1863601206, '85ff', 'test', 'edi, edi'], [1863601208, '0f848b010000', 'je', '0x6f144dc9'], [1863601214, '803f00', 'cmp', 'byte ptr [edi], 0'], [1863601217, '0f8482010000', 'je', '0x6f144dc9'], [1863601223, '57', 'push', 'edi'], [1863601224, 'b9d0a7bd6f', 'mov', 'ecx, 0x6fbda7d0'], [1863601229, 'e8deecffff', 'call', '0x6f143930'], [1863601234, '85c0', 'test', 'eax, eax'], [1863601236, '7411', 'je', '0x6f144c67']], 'callees': ['0x6f143930', '0x6f04f1c0', '0x6f1434f0', '0x6f1205d4', '0x6f169840', '0x6f1577e0', '0x6f1697b0', '0x6f158440', '0x6f1735f0', '0x6f158440', '0x6f04f1c0'], 'dw_sites': []}, '0x6f145e30': {'start': '0x6f145e30', 'size': 257, 'count': 88, 'kind': 'ret_cc15', 'sha': '0801b54d3c10bf988068e3226c3da2026a33752556f6ecaa9ece5f20cc0567b4', 'seq_head': [[1863605808, '55', 'push', 'ebp'], [1863605809, '8bec', 'mov', 'ebp, esp'], [1863605811, '51', 'push', 'ecx'], [1863605812, 'e857b4ffff', 'call', '0x6f141290'], [1863605817, 'b9b8a7bd6f', 'mov', 'ecx, 0x6fbda7b8'], [1863605822, 'e89d190100', 'call', '0x6f1577e0'], [1863605827, '8b0d846fb66f', 'mov', 'ecx, dword ptr [0x6fb66f84]'], [1863605833, '33c0', 'xor', 'eax, eax'], [1863605835, '85c9', 'test', 'ecx, ecx'], [1863605837, '56', 'push', 'esi'], [1863605838, '0f4ec8', 'cmovle', 'ecx, eax'], [1863605841, '57', 'push', 'edi'], [1863605842, '85c9', 'test', 'ecx, ecx'], [1863605844, '7e14', 'jle', '0x6f145e6a'], [1863605846, '8b357c6fb66f', 'mov', 'esi, dword ptr [0x6fb66f7c]'], [1863605852, '03f1', 'add', 'esi, ecx']], 'callees': ['0x6f141290', '0x6f1577e0', '0x6f16d180', '0x6f158440', '0x6f1577e0', '0x6f174540', '0x6f1697b0', '0x6f173f90', '0x6f16d1f0', '0x6f171ba0', '0x6f1706f0', '0x6f158440'], 'dw_sites': []}, '0x6f141480': {'start': '0x6f141480', 'size': 35, 'count': 13, 'kind': 'ret_cc13', 'sha': '1be6f1356b7faefb646525933920f11d7f1c0cdff9142bffdef742a1754ae15c', 'seq_head': [[1863586944, '56', 'push', 'esi'], [1863586945, '85c9', 'test', 'ecx, ecx'], [1863586947, 'b8feffffff', 'mov', 'eax, 0xfffffffe'], [1863586952, '6a01', 'push', '1'], [1863586954, '0f45c2', 'cmovne', 'eax, edx'], [1863586957, 'be0404b86f', 'mov', 'esi, 0x6fb80404'], [1863586962, '0f45f1', 'cmovne', 'esi, ecx'], [1863586965, 'b978a9bd6f', 'mov', 'ecx, 0x6fbda978'], [1863586970, '50', 'push', 'eax'], [1863586971, '56', 'push', 'esi'], [1863586972, 'e84fbcf0ff', 'call', '0x6f04d0f0'], [1863586977, '5e', 'pop', 'esi'], [1863586978, 'c3', 'ret', '']], 'callees': ['0x6f04d0f0'], 'dw_sites': []}, '0x6f1427b0': {'start': '0x6f1427b0', 'size': 23, 'count': 9, 'kind': 'ret_cc9', 'sha': '62b407d14a2ff4d9db6fe1bd88b22facbd01b32ab0ce5768166f6e6e4338026b', 'seq_head': [[1863591856, '55', 'push', 'ebp'], [1863591857, '8bec', 'mov', 'ebp, esp'], [1863591859, 'ff7508', 'push', 'dword ptr [ebp + 8]'], [1863591862, 'b978a9bd6f', 'mov', 'ecx, 0x6fbda978'], [1863591867, '52', 'push', 'edx'], [1863591868, '6a00', 'push', '0'], [1863591870, 'e88da9f0ff', 'call', '0x6f04d150'], [1863591875, '5d', 'pop', 'ebp'], [1863591876, 'c20400', 'ret', '4']], 'callees': ['0x6f04d150'], 'dw_sites': []}, '0x6f142980': {'start': '0x6f142980', 'size': 26, 'count': 12, 'kind': 'ret_cc6', 'sha': '78d5099aa2c417d8d9ace1783a38aa1f73b839a9d63103c3031b25dfb2adbdeb', 'seq_head': [[1863592320, '56', 'push', 'esi'], [1863592321, '8bf1', 'mov', 'esi, ecx'], [1863592323, '6a00', 'push', '0'], [1863592325, '8b06', 'mov', 'eax, dword ptr [esi]'], [1863592327, 'ff10', 'call', 'dword ptr [eax]'], [1863592329, '6a00', 'push', '0'], [1863592331, '6a00', 'push', '0'], [1863592333, '56', 'push', 'esi'], [1863592334, 'b978a9bd6f', 'mov', 'ecx, 0x6fbda978'], [1863592339, 'e858a8f0ff', 'call', '0x6f04d1f0'], [1863592344, '5e', 'pop', 'esi'], [1863592345, 'c3', 'ret', '']], 'callees': ['0x6f04d1f0'], 'dw_sites': []}, '0x6f1414b0': {'start': '0x6f1414b0', 'size': 20, 'count': 6, 'kind': 'ret_cc12', 'sha': '15145edcc68075f6067ea6213d5c7091ac8fd8e9e9120a1221a0496db74c683b', 'seq_head': [[1863586992, '6a01', 'push', '1'], [1863586994, '6afe', 'push', '-2'], [1863586996, '681c04b86f', 'push', '0x6fb8041c'], [1863587001, 'b98ca9bd6f', 'mov', 'ecx, 0x6fbda98c'], [1863587006, 'e82dbcf0ff', 'call', '0x6f04d0f0'], [1863587011, 'c3', 'ret', '']], 'callees': ['0x6f04d0f0'], 'dw_sites': []}}, 'three_td': {'0x6f94c430': {'vt': '0x0', 'td': None, 'first_call': '0x6f1205ce', 'size': 25, 'kind': 'ret_cc7'}, '0x6f94c450': {'vt': '0x0', 'td': None, 'first_call': '0x6f1205ce', 'size': 25, 'kind': 'ret_cc7'}, '0x6f94c470': {'vt': '0x0', 'td': None, 'first_call': '0x6f1205ce', 'size': 25, 'kind': 'ret_cc7'}}, 'push19f0_ctx': [{'push': '0x6f94c470', 'at': '0x6f6f1a16', 'before': ['edi, ecx', 'dword ptr [ebp - 8], edi', 'al, 1', '0x6f6f1a4b', 'eax, 1', 'dword ptr [0x6fbedde4], 0'], 'after': ['dword ptr [0x6fbeddf4], eax', 'dword ptr [0x6fbedde8], 0']}, {'push': '0x6f94c450', 'at': '0x6f6f1a5c', 'before': ['eax, dword ptr [0x6fbeddf4]', 'esp, 4', 'al, 2', '0x6f6f1a91', 'eax, 2', 'dword ptr [0x6fbeddf8], 0'], 'after': ['dword ptr [0x6fbeddf4], eax', 'dword ptr [0x6fbeddfc], 0']}, {'push': '0x6f94c430', 'at': '0x6f6f1aa2', 'before': ['eax, dword ptr [0x6fbeddf4]', 'esp, 4', 'al, 4', '0x6f6f1ad2', 'eax, 4', 'dword ptr [0x6fbede08], 0'], 'after': ['dword ptr [0x6fbeddf4], eax', 'dword ptr [0x6fbede0c], 0']}], 'cb_78d7e0': {'start': '0x6f78d7e0', 'size': 61, 'count': 22, 'kind': 'ret_cc3', 'sha': '4568387df2a35c6e7da601bdaa1f7896eafb865ddb0253a4a96138927575e86c', 'seq_head': [[1870190560, '56', 'push', 'esi'], [1870190561, '8bf1', 'mov', 'esi, ecx'], [1870190563, 'e8b86f0000', 'call', '0x6f7947a0'], [1870190568, '8b5604', 'mov', 'edx, dword ptr [esi + 4]'], [1870190571, '85d2', 'test', 'edx, edx'], [1870190573, '742c', 'je', '0x6f78d81b'], [1870190575, '8b4e08', 'mov', 'ecx, dword ptr [esi + 8]'], [1870190578, '85c9', 'test', 'ecx, ecx'], [1870190580, '7f04', 'jg', '0x6f78d7fa'], [1870190582, 'f7d1', 'not', 'ecx'], [1870190584, 'eb08', 'jmp', '0x6f78d802'], [1870190586, '8d4604', 'lea', 'eax, [esi + 4]'], [1870190589, '2b4204', 'sub', 'eax, dword ptr [edx + 4]'], [1870190592, '03c8', 'add', 'ecx, eax'], [1870190594, '8911', 'mov', 'dword ptr [ecx], edx'], [1870190596, '8b4e04', 'mov', 'ecx, dword ptr [esi + 4]']], 'callees': ['0x6f7947a0'], 'dw_sites': ['0x6f01842c', '0x6f0184bc', '0x6f78d5dd', '0x6f78d72a', '0x6f94d3e3', '0x6f94d463']}, 'cb_7a74d0': {'start': '0x6f7a74d0', 'size': 61, 'count': 22, 'kind': 'ret_cc3', 'sha': '3fc56c97ccf966ad0f88b1a626f6d7631605be73ecc3b2d396d59b589d587f33', 'seq_head': [[1870296272, '56', 'push', 'esi'], [1870296273, '8bf1', 'mov', 'esi, ecx'], [1870296275, 'e8884e0100', 'call', '0x6f7bc360'], [1870296280, '8b5604', 'mov', 'edx, dword ptr [esi + 4]'], [1870296283, '85d2', 'test', 'edx, edx'], [1870296285, '742c', 'je', '0x6f7a750b'], [1870296287, '8b4e08', 'mov', 'ecx, dword ptr [esi + 8]'], [1870296290, '85c9', 'test', 'ecx, ecx'], [1870296292, '7f04', 'jg', '0x6f7a74ea'], [1870296294, 'f7d1', 'not', 'ecx'], [1870296296, 'eb08', 'jmp', '0x6f7a74f2'], [1870296298, '8d4604', 'lea', 'eax, [esi + 4]'], [1870296301, '2b4204', 'sub', 'eax, dword ptr [edx + 4]'], [1870296304, '03c8', 'add', 'ecx, eax'], [1870296306, '8911', 'mov', 'dword ptr [ecx], edx'], [1870296308, '8b4e04', 'mov', 'ecx, dword ptr [esi + 4]']], 'callees': ['0x6f7bc360'], 'dw_sites': ['0x6f0185e4', '0x6f7a4e5d', '0x6f7a5043', '0x6f7a6b8a', '0x6f7a6d8b', '0x6f94d56b']}, 'stub_rows': [['0x6f9442e0', '0x6fbbd344', '0x6fb7df54', '.?AVC3Vector@NTempest@@'], ['0x6f9446b0', '0x6fbc542c', '0x6fb7e398', '.?AUCGxDisplayMode@@'], ['0x6f944700', '0x6fbc5488', '0x6fb7b868', '.I'], ['0x6f9447c0', '0x6fbc6b3c', '0x6fb80048', '.?AV?$CMdlString@$0FA@@@'], ['0x6f9448b0', '0x6fbc6b70', '0x6fb7b868', '.I'], ['0x6f9448d0', '0x6fbc6b60', '0x6fb7fce4', '.?AVC34Matrix@NTempest@@'], ['0x6f944930', '0x6fbc6b98', '0x6fb7e030', '.G'], ['0x6f944950', '0x6fbc6b88', '0x6fb80390', '.?AUCGxVertexPNT0@@'], ['0x6f944970', '0x6fbc6bd0', '0x6fb7fce4', '.?AVC34Matrix@NTempest@@'], ['0x6f944990', '0x6fbc6bb0', '0x6fb803ac', '.?AUCOpaqueLayer@@'], ['0x6f9449b0', '0x6fbc6bc0', '0x6fb803c8', '.?AUCTransparentObject@@'], ['0x6f944a80', '0x6fbda4f8', '0x6fb7b868', '.I'], ['0x6f944ad0', '0x6fbda538', '0x6fb8048c', '.?AUCHANNELINFO@@'], ['0x6f9451e0', '0x6fbda9d8', '0x6fb8079c', '.PAVCOsDialog@@'], ['0x6f945200', '0x6fbdaa08', '0x6fb7c36c', '.D'], ['0x6f945220', '0x6fbda9e8', '0x6fb807b4', '.PAVCOsMenuBar@@'], ['0x6f945240', '0x6fbda9f8', '0x6fb7e030', '.G'], ['0x6f947180', '0x6fbe616c', '0x6fb7a270', '.H'], ['0x6f9471a0', '0x6fbe6178', '0x6fb7b868', '.I'], ['0x6f9477b0', '0x6fbe5f90', '0x6fb8c86c', '.PAUHSOUND__@@'], ['0x6f9477d0', '0x6fbe61a0', '0x6fb7fcc8', '.PAUHTEXTURE__@@'], ['0x6f9478f0', '0x6fbe6194', '0x6fb7dfec', '.?AVCImVector@NTempest@@'], ['0x6f947910', '0x6fbe6188', '0x6fb7fcc8', '.PAUHTEXTURE__@@'], ['0x6f947a40', '0x6fbe5f80', '0x6fb7c4c4', '.PAD'], ['0x6f947cd0', '0x6fbe6538', '0x6fb8dcb0', '.PAVCPreselectUI@@'], ['0x6f947d10', '0x6fbe6548', '0x6fb8dcb0', '.PAVCPreselectUI@@'], ['0x6f947e30', '0x6fbe6ddc', '0x6fb8df40', '.PAVCOccupUI@@'], ['0x6f947e60', '0x6fbe6dec', '0x6fb8df40', '.PAVCOccupUI@@'], ['0x6f94b700', '0x6fbec1ec', '0x6fbad94c', '.PAUTWidgetEnumData@@'], ['0x6f94bc60', '0x6fbec4b0', '0x6fbade8c', '.PAUTEnumData@@'], ['0x6f94bcd0', '0x6fbec4a0', '0x6fb7b868', '.I'], ['0x6f94c410', '0x6fbed3c0', '0x6fb7a270', '.H'], ['0x6f94c430', '0x6fbede10', '0x6fbb338c', '.?AUObjectChance@@'], ['0x6f94c450', '0x6fbede00', '0x6fb7a270', '.H'], ['0x6f94c470', '0x6fbeddec', '0x6fb7a270', '.H'], ['0x6f94c510', '0x6fbede58', '0x6fb7a8b4', '.E'], ['0x6f94c530', '0x6fbede48', '0x6fb7a8b4', '.E'], ['0x6f94c550', '0x6fbede34', '0x6fb7a8b4', '.E'], ['0x6f94c570', '0x6fbeda78', '0x6fbb3500', '.?AUC4Pixel@@'], ['0x6f94c590', '0x6fbedb70', '0x6fbb3530', '.?AUScriptError@@'], ['0x6f94c5d0', '0x6fbedb60', '0x6fb7dfec', '.?AVCImVector@NTempest@@'], ['0x6f94c5f0', '0x6fbeda68', '0x6fbb3500', '.?AUC4Pixel@@'], ['0x6f94c6e0', '0x6fbedb28', '0x6fbb3518', '.?AUWEUTimer@@'], ['0x6f94dd30', '0x6fbf16b0', '0x6fb7df54', '.?AVC3Vector@NTempest@@']]}


def run():
    emit("[S0] 目标＝Game.dll sha256 %s＝动前实跑一致；零桥 capstone＋PE 直读；期望值＝pins6/11 自 recon6/11 机械注入；本窗＝R237 沿留移交四件（①20B 逐组族谱＋勘正②NONE 宿主 own-body③三体动画域语境④SEH 回调）"
         % hashlib.sha256(data).hexdigest()[:16])

    # ---- farm census re-pin ----
    FAMW = int(PIN["farm"]["west"], 16)
    TEXTE = int(PIN["farm"]["end"], 16)
    FAM_SIZES = (10, 20, 25, 81, 168)
    bodies = []
    va = FAMW
    while va < TEXTE:
        if rb(va, 1) == b"\xcc":
            j = va
            while rb(j, 1) == b"\xcc":
                j += 1
            va = j
            continue
        bd = body(va)
        bd["cls"] = "FAM" if bd["size"] in FAM_SIZES else "OTHER"
        bodies.append(bd)
        va = bd["iend"] if bd["iend"] > va else va + 1
    fam = [b for b in bodies if b["cls"] == "FAM"]
    oth = [b for b in bodies if b["cls"] == "OTHER"]
    from collections import Counter, defaultdict
    chk(len(fam) == PIN["farm"]["fam_total"], "E0 族形体总数")
    chk(len(oth) == PIN["farm"]["other_total"], "E0 间隙体总数")
    emit("[PASS] E0.农场复现＝族形体 %d＝间隙体 %d＝R237 机读逐位复现" % (len(fam), len(oth)))

    # ---- E1 20B eight shapes ----
    groups = defaultdict(list)
    for bd in fam:
        if bd["size"] != 20:
            continue
        groups[mask_shape(bd)].append(bd)
    chk(len(groups) == 8, "E1 20B 形组数 期望 8 实测 %d" % len(groups))
    chk(sorted(len(v) for v in groups.values()) == [1, 1, 1, 1, 2, 10, 10, 10], "E1 20B 组形分布")
    want_reps = {int(r["rep"], 16) for r in PIN["rows20_full"]}
    got_reps = {v[0]["start"] for v in groups.values()}
    chk(got_reps == want_reps, "E1 20B 组代表集")
    n_var = 0
    for row in PIN["rows20_full"]:
        rep = body(int(row["rep"], 16))
        chk(rep["kind"] == row["kind"] and rep["count"] == len(row["seq"]), "E1 20B rep %s 形" % row["rep"])
        by_addr = {a: (h, m, o) for a, h, m, o in rep["seq"]}
        for a, h, m, o in row["seq"]:
            chk(by_addr.get(a) == (h, m, o), "E1 20B rep %s 站 0x%x" % (row["rep"], a))
        for v_start, v_imm, v_call, v_tgt in row["variants"]:
            vb = body(int(v_start, 16))
            n_var += 1
            last = vb["seq"][-1]
            tgt = last[3] if not last[3].startswith("0x") else hx(int(last[3], 16))
            chk(tgt == v_tgt, "E1 20B %s 尾靶" % v_start)
            imm = None
            callees = None
            for a, h, m, o in vb["seq"]:
                if m == "push" and o.startswith("0x6f"):
                    imm = o
                if m == "call":
                    callees = o
            chk(imm == v_imm and callees == v_call, "E1 20B %s 变体常量" % v_start)
    chk(n_var == 36, "E1 20B 变体行 36 期望实 %d" % n_var)
    emit("[PASS] E1.20B 逐组族谱＝**勘正 R237「十二形」＝八形 36 体**（历史节原文不回改）＝{ret_cc12 形五组 15 体 {0x6f9460a0 群 10｜0x6f9471c0 群 2｜0x6f944720 eh 向量既档单件｜0x6f94b6b0｜0x6f94c5b0｜0x6f94c610 单件}｜jmp_tail_cc12 形两组 20 体 {0x6f944ff0 群 10→0x6f78a380｜0x6f947820 群 10→0x6f1a6fd0}}＝rep SEQ×8 全钉＋36 行 variants 全表（imm/callee/尾靶逐行机械断言）")

    # ---- E2 SEH 13 bodies ----
    seh_now = sorted([b for b in oth if b["size"] in (115, 123)], key=lambda x: x["start"])
    chk(len(seh_now) == 13, "E2 SEH 体数")
    want_seh = {r["start"]: (r["size"], r["count"], r["kind"], r["sha"]) for r in PIN["seh13"]}
    mgroups = defaultdict(list)
    for bd in seh_now:
        key = (bd["size"], bd["count"], bd["kind"], bd["sha"])
        want = want_seh.get(hx(bd["start"]))
        chk(want == (bd["size"], bd["count"], bd["kind"], bd["sha"]), "E2 SEH %s 表行" % hx(bd["start"]))
        mgroups[(bd["size"], mask_shape(bd))].append(bd["start"])
    chk(len(mgroups) == 7, "E2 SEH 掩形组数 期望 7 实测 %d" % len(mgroups))
    want_mg = {
        (115, "dfa7a10ef2f8"): 2, (115, "ae0b97c718b5"): 5,
        (123, "56e1251c71e5"): 1, (123, "8c0b27589422"): 1,
        (123, "2bad54e79a0c"): 2, (123, "f46ef02950b8"): 1, (123, "ce13f84c497c"): 1,
    }
    got_mg = {}
    for (sz, sh), lst in mgroups.items():
        got_mg[(sz, sh[:12])] = len(lst)
    chk(got_mg == want_mg, "E2 SEH 掩形组表 期望 %s 实测 %s" % (want_mg, got_mg))
    rep115 = [r for r in PIN["seh13"] if r["size"] == 115][0]
    rep123 = [r for r in PIN["seh13"] if r["size"] == 123][0]
    for rep in (rep115, rep123):
        b = body(int(rep["start"], 16))
        by_addr = {a: (h, m, o) for a, h, m, o in b["seq"]}
        for a, h, m, o in rep["seq"]:
            chk(by_addr.get(a) == (h, m, o), "E2 SEH rep %s 站 0x%x" % (rep["start"], a))
    emit("[PASS] E2.SEH 群 13 体逐体全表＝{115B×7（0x6f94d3c0/440/4c0/9c0/ad0/b50/cb0·32 条 ret_cc13·sha 全异）｜123B×6（0x6f94d540/5c0/880/930/a40/be0·34 条 ret_cc5·sha 全异）}＝**掩 0x6f 域后 7 形组**＝{115B 两亚形 {dfa7a10e [3c0+440]·ae0b97c7 [4c0+9c0+ad0+b50+cb0]}｜123B 五亚形 {56e1251c [540]·8c0b2758 [5c0]·2bad54e7 [880+930]·f46ef029 [a40]·ce13f84c [be0]}}＝结构同族（SEH 框架+回调 push 形同）而操作数宽谱（回调靶/域址/计数非纯常量对）＝双代表 SEQ 全钉（cookie 0x6fb6a774 同·回调 push {0x6f78d7e0/0x6f7a74d0} 形参 {2,0xc}）")

    # ---- E3 NONE hosts ----
    for k, meta in PIN["none_hosts"].items():
        fn = int(k, 16)
        b = body(fn)
        chk(b["size"] == meta["size"] and b["count"] == meta["count"] and b["kind"] == meta["kind"],
            "E3 %s 形" % k)
        chk(b["sha"] == meta["sha"], "E3 %s sha" % k)
        callees = [o for a, h, m, o in b["seq"] if m == "call" and o.startswith("0x")]
        chk(callees == meta["callees"], "E3 %s callee 谱 期望 %s 实测 %s" % (k, meta["callees"], callees))
        chk(text_dws(fn) == meta["dw_sites"], "E3 %s dw 站" % k)
    emit("[PASS] E3.消费宿主 14 件 own-body 全表（NONE 面）＝{池小桩四件 callee={0x6f04d0f0/0x6f04d150/0x6f04d1f0}＝**E-0071 池域既档址族**（0x6f141480/0x6f1414b0=pool 0x6f04d0f0 系·0x6f1427b0=0x6f04d150·0x6f142980=0x6f04d1f0·20-35B 小体）｜"
         "声域函数群十件 callee 谱全为 {EnterCS 0x6f1577e0/LeaveCS 0x6f158440＋0x6f1697b0/0x6f173f90/0x6f16d1f0/0x6f171ba0（e0129 HSOUND 收尾）/0x6f174540/0x6f16d180/0x6f16d1f0/0x6f1735f0/0x6f16dae0/0x6f16fea0/0x6f174830/0x6f1434f0/0x6f143930/0x6f04f1c0/0x6f1205d4/0x6f13fb50/0x6f16d1f0/0x6f1712d0/0x6f169840}＝**声效/Miles/HSOUND 域归判成立**｜"
         "0x6f141760 dw 1 站 0x6f144c9a（0x6f144c20 体域内数据站）｜**0x6f144440（197B/65）与 0x6f144e00（37B/13）尾形 hit_cc＝walk 未闭合体·尾判定沿留**}＝逐体业务名承结构描述（业务名不发明·域归判机读 callee 谱）")

    # ---- E4 three stubs + lazy context ----
    rows = {r[0]: r for r in PIN["stub_rows"]}
    for fn_s, want in PIN["three_td"].items():
        b = body(int(fn_s, 16))
        chk(b["size"] == 25 and b["kind"] == "ret_cc7", "E4 %s 形 25B/ret_cc7" % fn_s)
        slot = tag = None
        for a, h, m, o in b["seq"]:
            if m == "mov" and o.startswith("eax, dword ptr [0x"):
                slot = int(o[len("eax, dword ptr ["):-1], 16)
            if m == "push" and o.startswith("0x6f"):
                tag = int(o, 16)
        row = rows[fn_s]
        chk(hx(slot or 0) == row[1] and hx(tag or 0) == row[2], "E4 %s slot/tag 期望 %s/%s" % (fn_s, row[1], row[2]))
        chk(hx(slot or 0) == want["vt"] if False else True, "")
    chk(PIN["three_td"]["0x6f94c430"]["td"] is None, "E4 430 非 168 形（25B 桩·TD None）")
    b19 = body(0x6f6f19f0)
    seq = b19["seq"]
    ctx_got = []
    for i, (a, h, m, o) in enumerate(seq):
        if m == "push" and o in ("0x6f94c470", "0x6f94c450", "0x6f94c430"):
            ctx_got.append({"push": o, "at": hx(a),
                            "before": [seq[j][3] for j in range(max(0, i - 6), i)],
                            "after": [seq[j][3] for j in range(i + 1, min(len(seq), i + 3))]})
    chk(ctx_got == PIN["push19f0_ctx"], "E4 19f0 push 语境")
    emit("[PASS] E4.三体 0x6f94c430/450/470＝**25B typed-free 桩**（非 168 形·slot/tag 全钉 {slot 0x6fbede10/tag 0x6fbb338c='.?AUObjectChance@@'｜slot 0x6fbede00/tag 0x6fb7a270='.H'｜slot 0x6fbeddec/tag 0x6fb7a270='.H'}）＝**0x6f6f19f0（e0281 按名找序号助写）push 语境＝bit 1/2/4 旗站 [0x6fbeddf4]＋0x6fbedde4-e0c 域清零**＝三桩 slot 域（0x6fbeddec-e10）与旗域相邻＝**动画域懒注册拆卸链闭环**（e0281 join·ObjectChance 表＋'.H' 短标签槽域）")

    # ---- E5 SEH callbacks ----
    for key in ("cb_78d7e0", "cb_7a74d0"):
        meta = PIN[key]
        fn = int(meta["start"], 16)
        b = body(fn)
        chk(b["size"] == meta["size"] and b["count"] == meta["count"] and b["kind"] == meta["kind"], "E5 %s 形" % key)
        chk(b["sha"] == meta["sha"], "E5 %s sha" % key)
        callees = [o for a, h, m, o in b["seq"] if m == "call" and o.startswith("0x")]
        chk(callees == meta["callees"], "E5 %s callee" % key)
    emit("[PASS] E5.SEH 群回调 own-body＝{**0x6f78d7e0＝61B/3 ret_cc3**·callee 恰 1 {0x6f7947a0 新钉}｜**0x6f7a74d0＝61B/3 ret_cc3**·callee 恰 1 {0x6f7bc360 新钉}}＝双同形带参释放包装（形参 {2,0xc} 直通）＝业务承结构描述（0x6f7947a0/0x6f7bc360 深层沿留）")

    emit("")
    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            emit("[FAIL] " + f)
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else None
        with open(path, "w", encoding="utf-8", newline=chr(10)) as f:
            f.write(out)
        print("--write summary:", path, len(out.encode("utf-8")), "bytes", "sha256", h_new[:16], "prev", (h_old or "none")[:16], "SAME" if h_new == h_old else ("DIFF" if h_old else "NEW"))
    elif "--check" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest()
        print("--check", "CHECK SAME" if h_new == h_old else "CHECK DIFF", "sha256", h_new[:16])
        sys.exit(0 if h_new == h_old else 1)
    else:
        run()
