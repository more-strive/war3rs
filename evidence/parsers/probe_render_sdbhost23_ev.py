# -*- coding: utf-8 -*-
# R223 探针（RENDER-SDBHOST14-EV 续棒三·probe_render_sdbhost23_ev.py）：R222 沿留①②③闭合
# ＝①0x6f0a1f40 的 11 E8 站宿主面全表（11/11 host_of3 归容）＋②0x6f0cab80 的 7 E8 站宿主面全表（7/7）
# ＋③层三 own-body 三件（0x6f0cae40 54B/14 元素复位＋0x6f0cb360 198B/77 容量 resize 三支＋0x6f0bcc40 91B/37 拆除编排尾跳）。
# 零桥 capstone＋PE 直读；期望值＝builder bp22.py 自 recon_out22.json 机械注入（零手抄）；
# --write 出摘要 --check 复跑同哈希；零 War3.exe 启动/attach/运行期探针。
import hashlib
import os
import struct
import sys
from collections import Counter

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost23-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def u32(va):
    return struct.unpack("<I", rb(va, 4))[0]


def hx(v):
    return "0x%x" % v


JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")
PROLOGUES = (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("6aff68"),
             bytes.fromhex("8bff8b"), bytes.fromhex("568bf1"), bytes.fromhex("538bd9"),
             bytes.fromhex("568bf9"), bytes.fromhex("578bf9"))


def walk(start, cap=12000):
    seq = []
    va = start
    while True:
        b = rb(va, 16)
        if b is None or len(b) < 1:
            return seq, va, "oob"
        if b[0] == 0xCC:
            return seq, va, "hit_cc"
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode"
        seq.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        nxt = va + ins.size
        if ins.mnemonic == "ret" or (ins.mnemonic == "jmp" and ins.op_str.startswith("0x")):
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xEB:
                va = nxt
                continue
            nb = rb(nxt, 1)
            cc = 0
            while nb == bytes([0xCC]):
                cc += 1
                nb = rb(nxt + cc, 1)
            ok = True
            for (a, hx_, mn, ops) in seq:
                if mn in JCC and ops.startswith("0x"):
                    t = int(ops, 16)
                    if not (start <= t < nxt):
                        if not (mn == "jmp" and a + ins.size == nxt):
                            ok = False
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xE9:
                t = int(ins.op_str, 16)
                external = not (start <= t < nxt)
                if cc >= 1:
                    return seq, nxt, "jmp_tail_cc%d" % cc
                if external and ok:
                    return seq, nxt, "jmp_tail_seamless"
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc
            nb3 = rb(nxt, 3) or b""
            if ok and nb3[:3] in PROLOGUES:
                return seq, nxt, "ret_seamless_prologue"
            va = nxt
            continue
        va = nxt
        if len(seq) > cap:
            return seq, va, "too_long"


def body_facts(start):
    seq, iend, kind = walk(start)
    body = rb(start, iend - start)
    pre = 0
    while rb(start - pre - 1, 1) == bytes([0xCC]) and pre < 0x100:
        pre += 1
    return {"start": start, "iend": iend, "size": iend - start, "count": len(seq), "kind": kind,
            "seq": seq, "sha": hashlib.sha256(body).hexdigest(), "pre_cc": pre}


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


def rtti_name(vt_slot):
    for k in range(0, 96):
        b2 = vt_slot - 4 * k
        col = u32(b2 - 4)
        if va2off(secs, col) is None:
            continue
        sig = u32(col)
        if sig not in (0, 1):
            continue
        td = u32(col + 12)
        if va2off(secs, td) is None:
            continue
        nm = rb(td + 8, 200).split(b"\0")[0].decode("ascii", "replace")
        if not nm.startswith(".?A"):
            continue
        return {"slot": hx(vt_slot), "base": hx(b2), "idx": k, "name": nm}
    return {"slot": hx(vt_slot), "base": None, "idx": -1, "name": None}


ALO, AHI = 0x6F001000, 0x70000000

EMIT_LINES = []
CHECKS = []


def emit(s):
    EMIT_LINES.append(s)


z_hx = hx


def lin_cover(start, site, cap=40000):
    va = start
    for _ in range(cap):
        if va > site:
            return None
        b = rb(va, 16)
        if len(b) < 16 or b[0] == 0xCC:
            return None
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            return None
        if ins.address <= site < ins.address + ins.size:
            return (ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str)
        va += ins.size
    return None


def host_of3(site):
    p = site - 3
    while p > site - 0x4000:
        if rb(p, 3) == bytes([0xCC, 0xCC, 0xCC]) and rb(p + 3, 1) != bytes([0xCC]):
            st = p + 3
            r = lin_cover(st, site)
            if r is not None:
                f2 = body_facts(st)
                return (st, r, f2["iend"], f2["size"], f2["count"], f2["pre_cc"])
        p -= 1
    return None


def check(key, ok, msg):
    CHECKS.append((key, bool(ok)))
    emit("[%s] %s  %s" % ("PASS" if ok else "FAIL", key, msg))

# ---- 期望值＝侦察读数直拷（builder bp23.py 机械注入·零手抄）----
EXP = {'sha': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a', 'l1_hosts': {'0x6f0ca344': {'host': '0x6f0ca340', 'hsize': 126, 'hcount': 42, 'entry8': '56578bf1e8f77bfd'}, '0x6f297543': {'host': '0x6f297540', 'hsize': 26, 'hcount': 8, 'entry8': '568bf1e8f8a9e0ff'}, '0x6f2975a3': {'host': '0x6f2975a0', 'hsize': 16, 'hcount': 6, 'entry8': '568bf1e898a9e0ff'}, '0x6f2d7063': {'host': '0x6f2d7060', 'hsize': 65, 'hcount': 16, 'entry8': '568bf1e8d8aedcff'}, '0x6f2d7143': {'host': '0x6f2d7140', 'hsize': 23, 'hcount': 8, 'entry8': '568bf1e8f8addcff'}, '0x6f2d7163': {'host': '0x6f2d7160', 'hsize': 16, 'hcount': 6, 'entry8': '568bf1e8d8addcff'}, '0x6f2d717d': {'host': '0x6f2d7160', 'hsize': 16, 'hcount': 6, 'entry8': '568bf1e8d8addcff'}, '0x6f367b6c': {'host': '0x6f367b40', 'hsize': 293, 'hcount': 79, 'entry8': '558bec5156578bf1'}, '0x6f3a2ad3': {'host': '0x6f3a2ad0', 'hsize': 16, 'hcount': 6, 'entry8': '568bf1e868f4cfff'}, '0x6f3a2ae0': {'host': '0x6f3a2ad0', 'hsize': 16, 'hcount': 6, 'entry8': '568bf1e868f4cfff'}, '0x6f3c42b3': {'host': '0x6f3c42b0', 'hsize': 52, 'hcount': 16, 'entry8': '568bf1e888dccdff'}}, 'th_hosts': {'0x6f0a354b': {'host': '0x6f0a3540', 'hsize': 67, 'hcount': 24, 'entry8': '538bd956578d8b80'}, '0x6f0a36fa': {'host': '0x6f0a3680', 'hsize': 194, 'hcount': 65, 'entry8': '558becf30f104d08'}, '0x6f368ea9': {'host': '0x6f368e90', 'hsize': 1240, 'hcount': 298, 'entry8': '558bec83ec70a174'}, '0x6f368eb4': {'host': '0x6f368e90', 'hsize': 1240, 'hcount': 298, 'entry8': '558bec83ec70a174'}, '0x6f368ebf': {'host': '0x6f368e90', 'hsize': 1240, 'hcount': 298, 'entry8': '558bec83ec70a174'}, '0x6f3a466a': {'host': '0x6f3a45a0', 'hsize': 659, 'hcount': 176, 'entry8': '558bec6aff686008'}, '0x6f3a4675': {'host': '0x6f3a45a0', 'hsize': 659, 'hcount': 176, 'entry8': '558bec6aff686008'}}, 'hosts_entry8': {'0x6f0ca340': '56578bf1e8f77bfd', '0x6f297540': '568bf1e8f8a9e0ff', '0x6f2975a0': '568bf1e898a9e0ff', '0x6f2d7060': '568bf1e8d8aedcff', '0x6f2d7140': '568bf1e8f8addcff', '0x6f2d7160': '568bf1e8d8addcff', '0x6f367b40': '558bec5156578bf1', '0x6f3a2ad0': '568bf1e868f4cfff', '0x6f3c42b0': '568bf1e888dccdff', '0x6f0a3540': '538bd956578d8b80', '0x6f0a3680': '558becf30f104d08', '0x6f368e90': '558bec83ec70a174', '0x6f3a45a0': '558bec6aff686008'}, 'l1_stations': ['0x6f0ca344', '0x6f297543', '0x6f2975a3', '0x6f2d7063', '0x6f2d7143', '0x6f2d7163', '0x6f2d717d', '0x6f367b6c', '0x6f3a2ad3', '0x6f3a2ae0', '0x6f3c42b3'], 'th_stations': ['0x6f0a354b', '0x6f0a36fa', '0x6f368ea9', '0x6f368eb4', '0x6f368ebf', '0x6f3a466a', '0x6f3a4675'], 'a3540_sha': 'bc7e7eda09dbb471908bfb253a1c6c3b4317cbf1cd345b2c312bbc6deecb921d', '0x6f0cae40': {'size': 54, 'count': 14, 'kind': 'ret_cc10', 'pre_cc': 0, 'sha': 'aee26a29758b3c44badd53e369dec32124bf0073eecb25eacf02e88ad143197f', 'seq': [['0x6f0cae40', '56', 'push', 'esi'], ['0x6f0cae41', '8bf1', 'mov', 'esi, ecx'], ['0x6f0cae43', '8b0e', 'mov', 'ecx, dword ptr [esi]'], ['0x6f0cae45', '85c9', 'test', 'ecx, ecx'], ['0x6f0cae47', '7405', 'je', '0x6f0cae4e'], ['0x6f0cae49', 'e85243f8ff', 'call', '0x6f04f1a0'], ['0x6f0cae4e', 'f30f10053465b66f', 'movss', 'xmm0, dword ptr [0x6fb66534]'], ['0x6f0cae56', 'c70600000000', 'mov', 'dword ptr [esi], 0'], ['0x6f0cae5c', 'f30f114604', 'movss', 'dword ptr [esi + 4], xmm0'], ['0x6f0cae61', 'f30f11460c', 'movss', 'dword ptr [esi + 0xc], xmm0'], ['0x6f0cae66', 'c7461001000000', 'mov', 'dword ptr [esi + 0x10], 1'], ['0x6f0cae6d', 'c7461400000000', 'mov', 'dword ptr [esi + 0x14], 0'], ['0x6f0cae74', '5e', 'pop', 'esi'], ['0x6f0cae75', 'c3', 'ret', '']], 'e8': ['0x6f0a2d45', '0x6f0a2da5', '0x6f0a2e36', '0x6f0a2f46', '0x6f0a3026', '0x6f0a3135', '0x6f0caba5', '0x6f0cae25', '0x6f0cb1c5', '0x6f0cb287', '0x6f0cb409'], 'e9': ['0x6f0a2ef0'], 'dw': [], 'jcc': [], 'abs': [['0x6f0cae4e', 4, '0x6fb66534']], 'calls': [['0x6f0cae49', '0x6f04f1a0']]}, '0x6f0cb360': {'size': 198, 'count': 77, 'kind': 'ret_cc10', 'pre_cc': 3, 'sha': 'ecffb8aa5c750f326e0f21d698d6c3677a557723abd06d49d9a65defa030cff1', 'seq': [['0x6f0cb360', '55', 'push', 'ebp'], ['0x6f0cb361', '8bec', 'mov', 'ebp, esp'], ['0x6f0cb363', '51', 'push', 'ecx'], ['0x6f0cb364', '53', 'push', 'ebx'], ['0x6f0cb365', '56', 'push', 'esi'], ['0x6f0cb366', '8bf1', 'mov', 'esi, ecx'], ['0x6f0cb368', '57', 'push', 'edi'], ['0x6f0cb369', '8b7d08', 'mov', 'edi, dword ptr [ebp + 8]'], ['0x6f0cb36c', '8b4604', 'mov', 'eax, dword ptr [esi + 4]'], ['0x6f0cb36f', '3bf8', 'cmp', 'edi, eax'], ['0x6f0cb371', '0f8685000000', 'jbe', '0x6f0cb3fc'], ['0x6f0cb377', '3b3e', 'cmp', 'edi, dword ptr [esi]'], ['0x6f0cb379', '7629', 'jbe', '0x6f0cb3a4'], ['0x6f0cb37b', '8b5e0c', 'mov', 'ebx, dword ptr [esi + 0xc]'], ['0x6f0cb37e', '85db', 'test', 'ebx, ebx'], ['0x6f0cb380', '7508', 'jne', '0x6f0cb38a'], ['0x6f0cb382', '57', 'push', 'edi'], ['0x6f0cb383', 'e8b8f7ffff', 'call', '0x6f0cab40'], ['0x6f0cb388', '8bd8', 'mov', 'ebx, eax'], ['0x6f0cb38a', '33d2', 'xor', 'edx, edx'], ['0x6f0cb38c', '8bc7', 'mov', 'eax, edi'], ['0x6f0cb38e', 'f7f3', 'div', 'ebx'], ['0x6f0cb390', '8bcf', 'mov', 'ecx, edi'], ['0x6f0cb392', '85d2', 'test', 'edx, edx'], ['0x6f0cb394', '7406', 'je', '0x6f0cb39c'], ['0x6f0cb396', '8bcb', 'mov', 'ecx, ebx'], ['0x6f0cb398', '2bca', 'sub', 'ecx, edx'], ['0x6f0cb39a', '03cf', 'add', 'ecx, edi'], ['0x6f0cb39c', '51', 'push', 'ecx'], ['0x6f0cb39d', '8bce', 'mov', 'ecx, esi'], ['0x6f0cb39f', 'e8dcfdffff', 'call', '0x6f0cb180'], ['0x6f0cb3a4', '8b4604', 'mov', 'eax, dword ptr [esi + 4]'], ['0x6f0cb3a7', '3bc7', 'cmp', 'eax, edi'], ['0x6f0cb3a9', '736f', 'jae', '0x6f0cb41a'], ['0x6f0cb3ab', 'f30f10053465b66f', 'movss', 'xmm0, dword ptr [0x6fb66534]'], ['0x6f0cb3b3', '8d0c40', 'lea', 'ecx, [eax + eax*2]'], ['0x6f0cb3b6', '8bd7', 'mov', 'edx, edi'], ['0x6f0cb3b8', 'c1e103', 'shl', 'ecx, 3'], ['0x6f0cb3bb', '2bd0', 'sub', 'edx, eax'], ['0x6f0cb3bd', '8d4900', 'lea', 'ecx, [ecx]'], ['0x6f0cb3c0', '8b4608', 'mov', 'eax, dword ptr [esi + 8]'], ['0x6f0cb3c3', '03c1', 'add', 'eax, ecx'], ['0x6f0cb3c5', '7423', 'je', '0x6f0cb3ea'], ['0x6f0cb3c7', 'c70000000000', 'mov', 'dword ptr [eax], 0'], ['0x6f0cb3cd', 'f30f114004', 'movss', 'dword ptr [eax + 4], xmm0'], ['0x6f0cb3d2', 'f30f114008', 'movss', 'dword ptr [eax + 8], xmm0'], ['0x6f0cb3d7', 'f30f11400c', 'movss', 'dword ptr [eax + 0xc], xmm0'], ['0x6f0cb3dc', 'c7401001000000', 'mov', 'dword ptr [eax + 0x10], 1'], ['0x6f0cb3e3', 'c7401400000000', 'mov', 'dword ptr [eax + 0x14], 0'], ['0x6f0cb3ea', '83c118', 'add', 'ecx, 0x18'], ['0x6f0cb3ed', '4a', 'dec', 'edx'], ['0x6f0cb3ee', '75d0', 'jne', '0x6f0cb3c0'], ['0x6f0cb3f0', '897e04', 'mov', 'dword ptr [esi + 4], edi'], ['0x6f0cb3f3', '5f', 'pop', 'edi'], ['0x6f0cb3f4', '5e', 'pop', 'esi'], ['0x6f0cb3f5', '5b', 'pop', 'ebx'], ['0x6f0cb3f6', '8be5', 'mov', 'esp, ebp'], ['0x6f0cb3f8', '5d', 'pop', 'ebp'], ['0x6f0cb3f9', 'c20400', 'ret', '4'], ['0x6f0cb3fc', '731c', 'jae', '0x6f0cb41a'], ['0x6f0cb3fe', '8d1c7f', 'lea', 'ebx, [edi + edi*2]'], ['0x6f0cb401', 'c1e303', 'shl', 'ebx, 3'], ['0x6f0cb404', '8b4e08', 'mov', 'ecx, dword ptr [esi + 8]'], ['0x6f0cb407', '03cb', 'add', 'ecx, ebx'], ['0x6f0cb409', 'e832faffff', 'call', '0x6f0cae40'], ['0x6f0cb40e', '47', 'inc', 'edi'], ['0x6f0cb40f', '83c318', 'add', 'ebx, 0x18'], ['0x6f0cb412', '3b7e04', 'cmp', 'edi, dword ptr [esi + 4]'], ['0x6f0cb415', '72ed', 'jb', '0x6f0cb404'], ['0x6f0cb417', '8b7d08', 'mov', 'edi, dword ptr [ebp + 8]'], ['0x6f0cb41a', '897e04', 'mov', 'dword ptr [esi + 4], edi'], ['0x6f0cb41d', '5f', 'pop', 'edi'], ['0x6f0cb41e', '5e', 'pop', 'esi'], ['0x6f0cb41f', '5b', 'pop', 'ebx'], ['0x6f0cb420', '8be5', 'mov', 'esp, ebp'], ['0x6f0cb422', '5d', 'pop', 'ebp'], ['0x6f0cb423', 'c20400', 'ret', '4']], 'e8': ['0x6f0cabd8'], 'e9': [], 'dw': [], 'jcc': [], 'abs': [['0x6f0cb3ab', 4, '0x6fb66534']], 'calls': [['0x6f0cb383', '0x6f0cab40'], ['0x6f0cb39f', '0x6f0cb180'], ['0x6f0cb409', '0x6f0cae40']]}, '0x6f0bcc40': {'size': 91, 'count': 37, 'kind': 'jmp_tail_cc5', 'pre_cc': 6, 'sha': '4e11f9bf45485b27116e4bd4e30c95d36dab0facb6fca6b6c7f783b9546f52d9', 'seq': [['0x6f0bcc40', '56', 'push', 'esi'], ['0x6f0bcc41', '57', 'push', 'edi'], ['0x6f0bcc42', '8bf9', 'mov', 'edi, ecx'], ['0x6f0bcc44', '837f6400', 'cmp', 'dword ptr [edi + 0x64], 0'], ['0x6f0bcc48', '7407', 'je', '0x6f0bcc51'], ['0x6f0bcc4a', '6a00', 'push', '0'], ['0x6f0bcc4c', 'e87ffcffff', 'call', '0x6f0bc8d0'], ['0x6f0bcc51', '8bcf', 'mov', 'ecx, edi'], ['0x6f0bcc53', 'e848000000', 'call', '0x6f0bcca0'], ['0x6f0bcc58', '8b7740', 'mov', 'esi, dword ptr [edi + 0x40]'], ['0x6f0bcc5b', '85f6', 'test', 'esi, esi'], ['0x6f0bcc5d', '7e13', 'jle', '0x6f0bcc72'], ['0x6f0bcc5f', '90', 'nop', ''], ['0x6f0bcc60', '8b4e0c', 'mov', 'ecx, dword ptr [esi + 0xc]'], ['0x6f0bcc63', '6a01', 'push', '1'], ['0x6f0bcc65', '57', 'push', 'edi'], ['0x6f0bcc66', 'e895feffff', 'call', '0x6f0bcb00'], ['0x6f0bcc6b', '8b7608', 'mov', 'esi, dword ptr [esi + 8]'], ['0x6f0bcc6e', '85f6', 'test', 'esi, esi'], ['0x6f0bcc70', '7fee', 'jg', '0x6f0bcc60'], ['0x6f0bcc72', '8b7740', 'mov', 'esi, dword ptr [edi + 0x40]'], ['0x6f0bcc75', '85f6', 'test', 'esi, esi'], ['0x6f0bcc77', '7e19', 'jle', '0x6f0bcc92'], ['0x6f0bcc79', '8b06', 'mov', 'eax, dword ptr [esi]'], ['0x6f0bcc7b', '8bce', 'mov', 'ecx, esi'], ['0x6f0bcc7d', '6a00', 'push', '0'], ['0x6f0bcc7f', 'ff10', 'call', 'dword ptr [eax]'], ['0x6f0bcc81', '6a00', 'push', '0'], ['0x6f0bcc83', '6a00', 'push', '0'], ['0x6f0bcc85', '56', 'push', 'esi'], ['0x6f0bcc86', 'b9d4a0bb6f', 'mov', 'ecx, 0x6fbba0d4'], ['0x6f0bcc8b', 'e86005f9ff', 'call', '0x6f04d1f0'], ['0x6f0bcc90', 'ebe0', 'jmp', '0x6f0bcc72'], ['0x6f0bcc92', '8bcf', 'mov', 'ecx, edi'], ['0x6f0bcc94', '5f', 'pop', 'edi'], ['0x6f0bcc95', '5e', 'pop', 'esi'], ['0x6f0bcc96', 'e945090000', 'jmp', '0x6f0bd5e0']], 'e8': ['0x6f0a1f66', '0x6f0bc6b7'], 'e9': [], 'dw': [], 'jcc': [], 'abs': [['0x6f0bcc86', 1, '0x6fbba0d4']], 'calls': [['0x6f0bcc4c', '0x6f0bc8d0'], ['0x6f0bcc53', '0x6f0bcca0'], ['0x6f0bcc66', '0x6f0bcb00'], ['0x6f0bcc8b', '0x6f04d1f0']]}, 'archive': ['宿主面在档 join＝0x6f297540/0x6f2975a0/0x6f2d7140/0x6f2d7160＝e0064-screen-vtables（菜单屏 vtable 域既档）＋0x6f2d7060＝menuslot218-ev-writesites＋0x6f367b40＝e0333/e0313 HUD 域＋0x6f3a2ad0＝e0328-cinegate/e0209-hud 域＋0x6f0a3680（92 命中）＝e0070 系 render frame 域＋0x6f368e90（64 命中）＝e0246/e0213 menu 域＋0x6f3a45a0＝e0333/e0223 域＝宿主身份既档引用即闭（本刀宿主表新登记＝站级归容面）', '宿主零在档＝0x6f3c42b0 52B/16（0x6f0a1f40 之 E8 宿主·唯一零命中宿主）＝census 级登记', '层三 own-body 零在档＝0x6f0bcc40/0x6f0cae40/0x6f0cb360 三件（在档命中仅 R222 本世系 census/沿留行）＝本刀 own-body 全新登记；层四既档＝0x6f0bd5e0＝e0111-render-modifiers／0x6f0bc8d0＝e0209 未决⑧「simple 槽3 尾调」既录（体未投＝沿留维持）／0x6f0bcca0＝e0055/e0061/e0070/e0140／0x6f0bcb00＝e0139/e0140／0x6f04f1a0・0x6f04d1f0＝既档原语（207/89 命中）；层四零在档＝0x6f0cab40（分配）／0x6f0cb180（重配）＝census 级登记', '阳性对照＝0x6fbede70 146 命中／0x6f6ed970 28 命中（corpus 2898 文件）＝grep 通道有效'], 'narrative': ['R222 沿留①闭合＝0x6f0a1f40 的 E8 11 站宿主面全表＝**11/11 host_of3 归容（零 UNRES）→10 函数**＝{0x6f0ca344→0x6f0ca340 126B/42·0x6f297543→0x6f297540 26B/8〔e0064 既档〕·0x6f2975a3→0x6f2975a0 16B/6〔e0064〕·0x6f2d7063→0x6f2d7060 65B/16〔menuslot218 既档〕·0x6f2d7143→0x6f2d7140 23B/8〔e0064〕·0x6f2d7163→0x6f2d7160 16B/6〔e0064/e0341〕·0x6f2d717d→0x6f2d7160（双站同宿主）·0x6f367b6c→0x6f367b40 293B/79〔e0333/e0313 HUD 域〕·0x6f3a2ad3→0x6f3a2ad0 16B/6〔e0328 cinegate〕·0x6f3a2ae0→0x6f3a2ad0（双站同宿主）·0x6f3c42b3→0x6f3c42b0 52B/16〔零在档新登记〕}＝三个 16B/6 同形小宿主（0x6f2975a0/0x6f2d7160/0x6f3a2ad0·跨域同形＝本刀新观察·业务名归各域窗）＋0x6f2d7 域三站（CModelCinematic 族邻域·R219 N7270 同域）', 'R222 沿留②闭合＝0x6f0cab80 的 E8 7 站宿主面全表＝**7/7 归容→5 函数**＝{0x6f0a354b→0x6f0a3540 67B/24〔R221 既钉·sha 复钉〕·0x6f0a36fa→0x6f0a3680 194B/65〔e0070 系既档〕·0x6f368ea9/b4/bf→0x6f368e90 1240B/298〔三站同宿主·e0246/e0213 menu 域〕·0x6f3a466a/75→0x6f3a45a0 659B/176〔双站同宿主·e0333/e0223 域〕}', 'R222 沿留③闭合＝层三 own-body 三件全转录＝**0x6f0cae40** [0x6f0cae40,0x6f0cae76) 54B/14 ret_cc10＝[[esi]] 非零→0x6f04f1a0（元素释放·R221 0x6f0a3540 环同款 callee）→[esi]=0→movss xmm0,[0x6fb66534]→[esi+4]/[esi+0xc]=xmm0→[esi+0x10]=1→[esi+0x14]=0＝元素复位 dtor·**哨兵＝0x6fb66534＝+Inf（0x7f800000 机读）**·census E8 11 站（0x6f0a2xxx 渲染域×6＋0x6f0cab/cb 域×4＋0x6f0cae25）／E9 恰 1 {0x6f0a2ef0}＝**0x6f0cb360** [0x6f0cb360,0x6f0cb426) 198B/77 ret_cc10＝容量 resize 三支＝扩容支（n>[esi+4] 才作·新槽逐 0x18 步长初始化 {0,+Inf,+Inf,1,0}）／重分配支（n>[esi] 容量→0x6f0cab40(n) 分配〔返粒度〕→对齐补足→0x6f0cb180(this, aligned)）／收缩支（[esi+8]>>1 门→自 n 起逐元素 0x6f0cae40 析构）→[esi+4]=arg 提交·census E8 恰 1＝0x6f0cab90 内调（R222 既钉）／E9 0／dw 0＝**0x6f0bcc40** [0x6f0bcc40,0x6f0bcc9b) 91B/37 jmp_tail_cc5＝拆除编排＝[edi+0x64] 门→0x6f0bc8d0(0)〔e0209 未决⑧既录〕→0x6f0bcca0(this)→[edi+0x40] 链环（esi=[esi+8] next·[esi+0xc] 子对象）→0x6f0bcb00(this,1)→链尾 [esi] 非零→call [[esi]] slot0＋0x6f04d1f0(ecx=0x6fbba0d4 全局管理器, esi, 0, 0)→尾跳 0x6f0bd5e0〔e0111 既档〕＝census E8 恰 2（R222 既录零漂移）', '方法注记＝宿主面全表归容＝host_of3（3 连 cc 回扫＋线性可达）逐站单法＋entry8/size/count 逐宿主机读复钉；站表恒等断言＝探针重推 IDX8 与 R222 既录 census 恒等；+Inf 哨兵＝movss 源 [0x6fb66534] dword 机读 0x7f800000＝float32 +Inf（零语义推断·复位数哨兵形）', '沿留移交（第 224 轮起·按需域窗）＝①0x6f3c42b0 52B/16 own-body（零在档宿主·按需）②三个 16B/6 同形小宿主（0x6f2975a0/0x6f2d7160/0x6f3a2ad0）业务名归各域窗③层四 own-body 按需（0x6f0cab40 分配／0x6f0cb180 重配·零在档；0x6f0bc8d0 e0209 未决⑧维持）④0x6f0bd5e0 尾跳靶 own-body（e0111 既档域·按需）⑤0x6f0a1f40 E9 14 站宿主面全表（本刀未取·census 在档）＝承原样＝R222 沿留④⑤＋R221②④⑤⑥＋R220②④⑤＋R219①②③⑤〔台账序〕＋R219 新增⑥余项＋R218②③④⑦＋R217②④＋R215③④⑤＋R214②③＋R213③⑥＋R212②③④＋R211④＋R209⑤＋R208④⑤⑥＋R202②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 +0xb7＋R200 新增按需①④＝**R222 沿留①②③就此闭合**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R223 节「R222 沿留①②③就此闭合」句核落库＝提交后收班']}
# ================= R1 沿留①＝0x6f0a1f40 的 11 E8 站宿主面全表 =================
emit("")
emit("[S0] 目标＝Game.dll sha256 " + GAME_DLL_SHA256 + "＝动前实跑一致；零桥 capstone＋PE 直读；期望值＝bp23 自 recon_out23_hosts.json／recon_out22.json 机械注入；本窗＝R223 续棒三（R222 沿留①②③闭合）")
ok_all = True
L1R = EXP["l1_hosts"]
for st, h in sorted(L1R.items()):
    sa = int(st, 16)
    hh = EXP["hosts_entry8"][h["host"]]
    fh = body_facts(int(h["host"], 16))
    fh.pop("seq")
    hh3 = host_of3(sa)
    contain = hh3 is not None and z_hx(hh3[0]) == h["host"]
    good = (rb(int(h["host"], 16), 8).hex() == hh and fh["size"] == h["hsize"] and fh["count"] == h["hcount"] and contain)
    ok_all = ok_all and good
cens1 = [z_hx(x) for x in sorted(IDX8.get(0x6f0a1f40, []))]
check("R1.l1_census", cens1 == EXP["l1_stations"],
      "0x6f0a1f40 E8 census 11 站表与 R222 既录恒等（探针重推＝station list 机读复钉）")
check("R1.l1_hosts", ok_all and len(L1R) == 11,
      "0x6f0a1f40 E8 11 站宿主全表＝11/11 host_of3 探针内重推归容（零 UNRES）·宿主 entry8/size/count 逐件机读全符")
emit("  宿主表（11 站→10 函数）：" + "；".join(st + "→" + (h["host"] + " " + str(h["hsize"]) + "B/" + str(h["hcount"])) for st, h in sorted(L1R.items())))

# ================= R2 沿留②＝0x6f0cab80 的 7 E8 站宿主面全表 =================
emit("")
emit("  [R2] 0x6f0cab80 E8 7 站宿主全表＝7/7 归容（0x6f0a354b＝0x6f0a3540〔R221 既钉·sha 复钉〕）")
ok_all = True
THR = EXP["th_hosts"]
for st, h in sorted(THR.items()):
    sa = int(st, 16)
    hh = EXP["hosts_entry8"][h["host"]]
    fh = body_facts(int(h["host"], 16))
    fh.pop("seq")
    good = (rb(int(h["host"], 16), 8).hex() == hh and fh["size"] == h["hsize"] and fh["count"] == h["hcount"])
    if st == "0x6f0a354b":
        good = good and h["host"] == "0x6f0a3540" and fh["sha"] == EXP["a3540_sha"]
    ok_all = ok_all and good
cens2 = [z_hx(x) for x in sorted(IDX8.get(0x6f0cab80, []))]
check("R2.th_census", cens2 == EXP["th_stations"],
      "0x6f0cab80 E8 census 7 站表与 R222 既录恒等")
ok_all2 = True
for st, h in sorted(THR.items()):
    hh3 = host_of3(int(st, 16))
    if hh3 is None or z_hx(hh3[0]) != h["host"]:
        ok_all2 = False
check("R2.th_hosts", ok_all and ok_all2 and len(THR) == 7,
      "7 站→5 函数＝0x6f0a3540〔R221〕／0x6f0a3680 194B/65／0x6f368e90 1240B/298（三站同宿主）／0x6f3a45a0 659B/176（双站同宿主）·entry8/size/count 全符")
emit("  宿主表：" + "；".join(st + "→" + (h["host"] + " " + str(h["hsize"]) + "B/" + str(h["hcount"])) for st, h in sorted(THR.items())))

# ================= R3 沿留③＝层三 own-body 三件 =================
emit("")
emit("  [R3] 0x6f0cae40 own-body＝元素复位 dtor（[[esi]] 非零→0x6f04f1a0 释放→+Inf 哨兵复位·census E8 11＋E9 1）")
A = EXP["0x6f0cae40"]
f = body_facts(int("0x6f0cae40", 16))
sq = [(z_hx(a), h, m, o) for a, h, m, o in f["seq"]]
c = {
    "e8": [z_hx(x) for x in sorted(IDX8.get(0x6f0cae40, []))],
    "e9": [z_hx(x) for x in sorted(IDX9.get(0x6f0cae40, []))],
    "dw": [z_hx(x) for x in dws(0x6f0cae40)],
    "jcc": [z_hx(x) for x in sorted(IDXJ.get(0x6f0cae40, []))],
}
check("R3.cae40", f["size"] == A["size"] and f["count"] == A["count"] and f["kind"] == A["kind"] and f["pre_cc"] == A["pre_cc"]
      and f["sha"] == A["sha"] and sq == [tuple(x) for x in A["seq"]]
      and c["e8"] == A["e8"] and c["e9"] == A["e9"] and c["dw"] == A["dw"] and c["jcc"] == A["jcc"]
      and A["abs"] == [["0x6f0cae4e", 4, "0x6fb66534"]] and rb(0x6fb66534, 4) == bytes.fromhex("0000807f"),
      "extent [0x6f0cae40,0x6f0cae76) 54B/14 ret_cc10·SEQ 逐元组全符·census E8 11／E9 恰 1 {0x6f0a2ef0}／abs 恰 1＝0x6fb66534＝**+Inf（0x7f800000 机读）哨兵**")
emit("  0x6f0cae40 SEQ〔" + str(A["count"]) + " 条·capstone 机器解码零手抄〕")
for a, h, m, o in sq:
    emit("   " + a + "  " + h.ljust(20) + " " + m + (" " + o if o else ""))
emit("")
emit("  [R3b] 0x6f0cb360 own-body＝容量 resize 三支（扩容初始化／收缩析构／重分配·E8 恰 1＝0x6f0cab90 内调·R222 既钉）")
B = EXP["0x6f0cb360"]
f = body_facts(int("0x6f0cb360", 16))
sq = [(z_hx(a), h, m, o) for a, h, m, o in f["seq"]]
c = {
    "e8": [z_hx(x) for x in sorted(IDX8.get(0x6f0cb360, []))],
    "e9": [z_hx(x) for x in sorted(IDX9.get(0x6f0cb360, []))],
    "dw": [z_hx(x) for x in dws(0x6f0cb360)],
    "jcc": [z_hx(x) for x in sorted(IDXJ.get(0x6f0cb360, []))],
}
check("R3b.cb360", f["size"] == B["size"] and f["count"] == B["count"] and f["kind"] == B["kind"] and f["pre_cc"] == B["pre_cc"]
      and f["sha"] == B["sha"] and sq == [tuple(x) for x in B["seq"]]
      and c["e8"] == B["e8"] and c["e9"] == B["e9"] and c["dw"] == B["dw"] and c["jcc"] == B["jcc"]
      and B["calls"] == [["0x6f0cb383", "0x6f0cab40"], ["0x6f0cb39f", "0x6f0cb180"], ["0x6f0cb409", "0x6f0cae40"]]
      and B["abs"] == [["0x6f0cb3ab", 4, "0x6fb66534"]],
      "extent [0x6f0cb360,0x6f0cb426) 198B/77 ret_cc10·SEQ 逐元组全符·calls 三 callee {0x6f0cab40 分配〔零在档〕,0x6f0cb180 重配〔零在档〕,0x6f0cae40 收缩析构}·abs＝+Inf 哨兵同址 0x6fb66534")
pins = dict((z_hx(a), (m, o)) for a, h, m, o in f["seq"])
pins_ok = (pins.get("0x6f0cb383") == ("call", "0x6f0cab40") and pins.get("0x6f0cb39f") == ("call", "0x6f0cb180")
           and pins.get("0x6f0cb409") == ("call", "0x6f0cae40"))
cnt_reset = any(m == "mov" and o == "dword ptr [esi + 4], edi" for a, (m, o) in pins.items())
check("R3b.cb360_pins2", pins_ok and cnt_reset,
      "结构钉＝0x6f0cb383 call 0x6f0cab40（分配）／0x6f0cb39f call 0x6f0cb180（重配·对齐补足）／0x6f0cb409 call 0x6f0cae40（收缩支逐元素析构）／尾 [esi+4]=arg（容量提交）")
emit("")
emit("  [R3c] 0x6f0bcc40 own-body＝拆除编排（[+0x64] 门→0x6f0bc8d0/0x6f0bcca0→[+0x40] 链环 0x6f0bcb00→链尾虚调＋0x6f04d1f0 全局管理器回收→尾跳 0x6f0bd5e0〔e0111 既档〕）")
C = EXP["0x6f0bcc40"]
f = body_facts(int("0x6f0bcc40", 16))
sq = [(z_hx(a), h, m, o) for a, h, m, o in f["seq"]]
c = {
    "e8": [z_hx(x) for x in sorted(IDX8.get(0x6f0bcc40, []))],
    "e9": [z_hx(x) for x in sorted(IDX9.get(0x6f0bcc40, []))],
    "dw": [z_hx(x) for x in dws(0x6f0bcc40)],
    "jcc": [z_hx(x) for x in sorted(IDXJ.get(0x6f0bcc40, []))],
}
check("R3c.bcc40", f["size"] == C["size"] and f["count"] == C["count"] and f["kind"] == C["kind"] and f["pre_cc"] == C["pre_cc"]
      and f["sha"] == C["sha"] and sq == [tuple(x) for x in C["seq"]]
      and c["e8"] == C["e8"] and c["e9"] == C["e9"] and c["dw"] == C["dw"] and c["jcc"] == C["jcc"]
      and C["calls"] == [["0x6f0bcc4c", "0x6f0bc8d0"], ["0x6f0bcc53", "0x6f0bcca0"], ["0x6f0bcc66", "0x6f0bcb00"], ["0x6f0bcc8b", "0x6f04d1f0"]]
      and C["abs"] == [["0x6f0bcc86", 1, "0x6fbba0d4"]],
      "extent [0x6f0bcc40,0x6f0bcc9b) 91B/37 jmp_tail_cc5·SEQ 逐元组全符·calls 四 callee {0x6f0bc8d0〔e0209 未决⑧既录〕,0x6f0bcca0〔e0055/e0061/e0070/e0140〕,0x6f0bcb00〔e0139/e0140〕,0x6f04d1f0 既档原语}·abs＝全局 0x6fbba0d4·尾跳 0x6f0bd5e0〔e0111 既档〕")
emit("  0x6f0bcc40 SEQ〔" + str(C["count"]) + " 条·capstone 机器解码零手抄〕")
for a, h, m, o in sq:
    emit("   " + a + "  " + h.ljust(20) + " " + m + (" " + o if o else ""))

# ================= R4 档案分类登记 =================
emit("")
emit("  [R4] 查库登记（2898 文件·阳性对照 0x6fbede70 146／0x6f6ed970 28 全符）")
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
    with open(path, "wb") as f:
        f.write(payload)
    print("summary written: " + path + " (" + str(len(payload)) + " bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = (NL.join(EMIT_LINES) + NL).encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF", hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
