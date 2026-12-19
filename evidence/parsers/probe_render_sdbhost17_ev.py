# -*- coding: utf-8 -*-
# R217 探针（RENDER-SDBHOST11-EV 续棒·第 217 轮＝R216 沿留①②④⑥⑦闭合·零桥 capstone＋PE 直读）：
# R1=两带虚表 slot0/slot1 own-body 四件（节点删除体／节点分配＋链挂体·extent 复钉＋SEQ 全转录）；
# R2=SEH 帧↔unwind stub 表项 join（a640 的 E9 四站宿主全归容）；R3=a640/a6d0 caller 宿主三件（节点类析构形族·三通道零）；
# R4=TSHashTable 构造体对（[+0x14] 全形闭合·布局初值全图）；R5=静态初始化登记桩／eh 向量构造登记桩／atexit 析构体四件；
# R6=非标序言族 56 6a nn 8b f1 全谱表（cc 前界 nn∈{01,00}·197 项·55B/13 同形 156 项）。
# 零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline=chr(10))

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost17-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []
NL = chr(10)
CC = bytes.fromhex("cc")


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    line = ("[PASS] " if cond else "[FAIL] ") + name
    if detail:
        line = line + "  " + detail
    emit(line)


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def u32(va):
    return struct.unpack("<I", rb(va, 4))[0]


def cstr(va, cap=96):
    b = rb(va, cap)
    z = b.find(bytes([0]))
    return b[:z] if z >= 0 else b


def decode_win(va, end):
    return [(x.address, x.bytes.hex(), x.mnemonic, x.op_str)
            for x in md.disasm(rb(va, end - va), va) if x.address + x.size <= end]


def hl(lst):
    return str([hex(x) for x in lst])


def dis_dump(va, end, tag, expect=None):
    seq = decode_win(va, end)
    emit("  " + tag + " SEQ〔" + str(len(seq)) + " 条·capstone 机器解码零手抄〕")
    for a, h, mn, op in seq:
        emit("  " + hex(a) + "  " + h.ljust(14) + " " + mn + " " + op)
    if expect is not None:
        check(tag + ".count", len(seq) == expect, str(len(seq)) + " 条（期望 " + str(expect) + "）")
    return seq


def census_all(target):
    e8, e9, dw = [], [], []
    tb = struct.pack("<I", target)
    for name, va0, vsize, roff, rsize in secs:
        blob = data[roff:roff + rsize]
        n = len(blob)
        for op, lst in ((0xE8, e8), (0xE9, e9)):
            i = blob.find(bytes([op]))
            while i >= 0:
                if i <= n - 6:
                    rel = struct.unpack_from("<i", blob, i + 1)[0]
                    if va0 + i + 5 + rel == target:
                        lst.append(va0 + i)
                i = blob.find(bytes([op]), i + 1)
        i = blob.find(tb)
        while i >= 0:
            if i <= n - 5:
                dw.append(va0 + i)
            i = blob.find(tb, i + 1)
    return e8, e9, dw


def census_multi(targets):
    res = dict((t, ([], [], [])) for t in targets)
    tset = set(targets)
    for name, va0, vsize, roff, rsize in secs:
        blob = data[roff:roff + rsize]
        n = len(blob)
        for op, k in ((0xE8, 0), (0xE9, 1)):
            i = blob.find(bytes([op]))
            while i >= 0:
                if i <= n - 6:
                    rel = struct.unpack_from("<i", blob, i + 1)[0]
                    t = va0 + i + 5 + rel
                    if t in tset:
                        res[t][k].append(va0 + i)
                i = blob.find(bytes([op]), i + 1)
        for t in targets:
            tb = struct.pack("<I", t)
            i = blob.find(tb)
            while i >= 0:
                if i <= n - 5:
                    res[t][2].append(va0 + i)
                i = blob.find(tb, i + 1)
    return res


JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")
PROLOGUES = (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("6aff68"),
             bytes.fromhex("8bff8b"), bytes.fromhex("568bf1"), bytes.fromhex("538bd9"),
             bytes.fromhex("568bf9"), bytes.fromhex("578bf9"))
CLEAN = ("ret_cc", "ret_seamless_prologue", "jmp_tail_cc", "jmp_tail_seamless")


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
    return {"start": start, "iend": iend, "size": iend - start, "count": len(seq), "kind": kind, "seq": seq,
            "body_sha": hashlib.sha256(body).hexdigest(), "pre_cc": pre}


def blocks(lo, hi):
    out = []
    i = lo
    while i < hi:
        if rb(i, 1) == bytes([0xCC]):
            i += 1
            continue
        j = i
        while j < hi and rb(j, 1) != bytes([0xCC]):
            j += 1
        va = i
        cnt = 0
        last = ""
        ok = True
        while va < j:
            try:
                ins = next(md.disasm(rb(va, min(16, j - va + 8)), va))
            except StopIteration:
                ok = False
                break
            if va + ins.size > j:
                ok = False
                break
            cnt += 1
            last = ins.mnemonic + (" " + ins.op_str if ins.op_str else "")
            va += ins.size
        out.append((i, j, cnt, last, bool(ok and va == j)))
        i = j
    return out


def norm55(va):
    b = bytearray(rb(va, 55))
    for k in (6, 7, 8, 9, 28, 29, 30, 31):
        b[k] = 0
    return bytes(b).hex()


# ---- 期望值＝侦察读数直拷（recon17f.py → recon_out17.json·builder bp17.py 机械注入·零手抄）----
EXP = {
    "S0A": {"start": 0x6f6ef870, "iend": 0x6f6ef8d1, "size": 97, "count": 32, "kind": "ret_cc15", "pre_cc": 1, "body_sha": "be520cfdaec55b52a106adc84ef9adcae4da74525c341936a10e3cf628441cd7", "e8": [], "e9": [], "dw": ["0x6fa56f98"]},
    "S1A": {"start": 0x6f6ef900, "iend": 0x6f6ef9da, "size": 218, "count": 79, "kind": "ret_cc6", "pre_cc": 0, "body_sha": "524a6ccee070f62e4e9048cd8103fc73f40a567034bdc0b3da692ac38bb5c089", "e8": [], "e9": [], "dw": ["0x6fa56f9c"]},
    "S0B": {"start": 0x6f6ef8e0, "iend": 0x6f6ef900, "size": 32, "count": 11, "kind": "ret_seamless_prologue", "pre_cc": 15, "body_sha": "437b7d4001b60b6a7ef6f818cfc9fb5805486044e506c242a0af9df1453e45bb", "e8": [], "e9": [], "dw": ["0x6fa575ac"]},
    "S1B": {"start": 0x6f6ef9e0, "iend": 0x6f6efaa5, "size": 197, "count": 76, "kind": "ret_cc11", "pre_cc": 6, "body_sha": "c15caf2d6cf522d593e15f6388adaed6ab04ebe1e2a82cac1b0cf58fe5e2427a", "e8": [], "e9": [], "dw": ["0x6fa575b0"]},
    "HADC0": {"start": 0x6f6eadc0, "iend": 0x6f6eae13, "size": 83, "count": 29, "kind": "ret_cc13", "pre_cc": 7, "body_sha": "f9d7a91c4a511e8eacbc450007186ead900d33a322e9a5893b86953b3aa868c8", "e8": [], "e9": [], "dw": []},
    "HB6D0": {"start": 0x6f6eb6d0, "iend": 0x6f6eb73c, "size": 108, "count": 37, "kind": "ret_cc4", "pre_cc": 6, "body_sha": "49874d72da904e4d481d46266945446d1bfbb054c4e4d94976a799656ef9c281", "e8": [], "e9": [], "dw": []},
    "HB7B0": {"start": 0x6f6eb7b0, "iend": 0x6f6eb7db, "size": 43, "count": 18, "kind": "ret_cc5", "pre_cc": 1, "body_sha": "298d220b1cd7b48f8e40dc84176708dba6c1c4252252dece5641629383fcb744", "e8": [], "e9": [], "dw": []},
    "CTA": {"start": 0x6f6e8f00, "iend": 0x6f6e8f76, "size": 118, "count": 30, "kind": "ret_cc10", "pre_cc": 10, "body_sha": "69e062039be5e0fd4730d58b8ffc6929077185f268477fcee3792c1d7da33517", "e8": ["0x6f017ae5"], "e9": [], "dw": []},
    "CTB": {"start": 0x6f6e8f80, "iend": 0x6f6e8ff6, "size": 118, "count": 30, "kind": "ret_cc10", "pre_cc": 10, "body_sha": "2bc48c83b0a31584805b326e7c26120ff39878a4d9615f313ca242291313c8d6", "e8": ["0x6f017b15"], "e9": [], "dw": []},
    "SIA": {"start": 0x6f017ae0, "iend": 0x6f017af6, "size": 22, "count": 6, "kind": "ret_cc10", "pre_cc": 12, "body_sha": "9807b858628af04db4d2f3496356df9b00c3be7f339cb2304f78c4da1ae6b5e1", "e8": [], "e9": [], "dw": ["0x6f950824"]},
    "SIB": {"start": 0x6f017b10, "iend": 0x6f017b26, "size": 22, "count": 6, "kind": "ret_cc10", "pre_cc": 4, "body_sha": "7e0b3a916f11470c51ff68dd6c7589e374a64e601e9a162fdba2484e928840e5", "e8": [], "e9": [], "dw": ["0x6f950834"]},
    "RGAB0": {"start": 0x6f017ab0, "iend": 0x6f017ad4, "size": 36, "count": 10, "kind": "ret_cc12", "pre_cc": 4, "body_sha": "9daebd2acf6998a1089c127d27a5bbe27ac72659233cb24cef813fd0c08445d2", "e8": [], "e9": [], "dw": ["0x6f950828"]},
    "RGC610": {"start": 0x6f94c610, "iend": 0x6f94c624, "size": 20, "count": 6, "kind": "ret_cc12", "pre_cc": 7, "body_sha": "5e922fd93684c8c926ec88181997f3466f880f115b9f79e80a33a556f468db73", "e8": [], "e9": [], "dw": ["0x6f017ac9"]},
}
CALLPIN = {
    "S0A": [(0x6f6ef8a4, 0x6f197ab0), (0x6f6ef8ab, 0x6f6ea640), (0x6f6ef8ba, 0x6f1205ce)],
    "S1A": [(0x6f6ef91b, 0x6f120628)],
    "S0B": [(0x6f6ef8e6, 0x6f6ea6d0), (0x6f6ef8f7, 0x6f1205ce)],
    "S1B": [(0x6f6ef9fb, 0x6f120628)],
    "HADC0": [(0x6f6eadf7, 0x6f197ab0), (0x6f6eadfe, 0x6f6ea640)],
    "HB6D0": [(0x6f6eb707, 0x6f197ab0), (0x6f6eb70e, 0x6f6ea640), (0x6f6eb723, 0x6f1205ce)],
    "HB7B0": [(0x6f6eb7b6, 0x6f6ea6d0), (0x6f6eb7cf, 0x6f1205ce)],
    "CTA": [(0x6f6e8f54, 0x6f6ff140)],
    "CTB": [(0x6f6e8fd4, 0x6f6ff190)],
    "SIA": [(0x6f017ae5, 0x6f6e8f00), (0x6f017aef, 0x6f77121f)],
    "SIB": [(0x6f017b15, 0x6f6e8f80), (0x6f017b1f, 0x6f77121f)],
    "RGAB0": [(0x6f017ac3, 0x6f771ab4), (0x6f017acd, 0x6f77121f)],
    "RGC610": [(0x6f94c61e, 0x6f771b16)],
}
PUSHPIN = {
    "S0A": [(0x6f6ef875, "0x6f931728"), (0x6f6ef8b4, "0x6fbb33dc")],
    "S1A": [(0x6f6ef912, "0x6fbb33dc")],
    "S0B": [(0x6f6ef8ef, "0x6fbb33f8")],
    "S1B": [(0x6f6ef9f2, "0x6fbb33f8")],
    "HADC0": [(0x6f6eadc5, "0x6f931488")],
    "HB6D0": [(0x6f6eb6d5, "0x6f9314b8"), (0x6f6eb71d, "0x6f950b70")],
    "HB7B0": [(0x6f6eb7c9, "0x6f950b70")],
    "CTA": [],
    "CTB": [],
    "SIA": [(0x6f017aea, "0x6f94c630")],
    "SIB": [(0x6f017b1a, "0x6f94c700")],
    "RGAB0": [(0x6f017ab0, "0x6f0d4ee0"), (0x6f017ab5, "0x6f0d3de0"), (0x6f017abc, "0x10"), (0x6f017abe, "0x6fbedaa8"), (0x6f017ac8, "0x6f94c610")],
    "RGC610": [(0x6f94c610, "0x6f0d4ee0"), (0x6f94c617, "0x10"), (0x6f94c619, "0x6fbedaa8")],
}
VT = {"A": [0x6f6ef870, 0x6f6ef900, 0x6f6eb4b0, 0x6f6ed970], "B": [0x6f6ef8e0, 0x6f6ef9e0, 0x6f6eb4e0, 0x6f6ed9b0]}
SCOPE = {
    "S0A": {"push": 0x6f6ef875, "sc": 0x6f931728, "stub": 0x6f931720, "stub_hex": "8b4d08e9188fdbff", "stub_target": 0x6f6ea640, "stub_scope_dw": ["0x6fb4638c"]},
    "HADC0": {"push": 0x6f6eadc5, "sc": 0x6f931488, "stub": 0x6f931480, "stub_hex": "8b4df0e9b891dbff", "stub_target": 0x6f6ea640, "stub_scope_dw": ["0x6fb46308"]},
    "HB6D0": {"push": 0x6f6eb6d5, "sc": 0x6f9314b8, "stub": 0x6f9314b0, "stub_hex": "8b4df0e98891dbff", "stub_target": 0x6f6ea640, "stub_scope_dw": ["0x6fb46334"]},
}
TWIN = {"CT": ("CTA", "CTB", [0x9, 0xa, 0x55]), "SI": ("SIA", "SIB", [0x1, 0x2, 0x6, 0xb, 0xc, 0x10, 0x11])}
IAT = {"alloc_thunk": 0x6f120628, "alloc_thunk_hex": "ff2578e6946f", "alloc_slot": 0x6f94e678, "alloc_slot_val": 0x80000191, "free_thunk_hex": "ff25c8e5946f"}
CRT = {"atexit": 0x6f77121f, "atexit_head": "558becff7508e8", "ehvec_ctor": 0x6f771ab4, "ehvec_ctor_head": "6a1068e089b4", "ehvec_dtor": 0x6f771b16, "ehvec_dtor_head": "6a0c68008ab4"}
STR_HEX = {
    "0x6f950b70": "64656c65746500",
    "0x6fbb33dc": "2e3f4155546578496d61676548617368404000",
    "0x6fbb33f8": "2e3f41555745555761726e696e6748617368404000",
}
STUB_BAND = [
    (0x6f017a80, 0x6f017a84, 3, "ret", True),
    (0x6f017a90, 0x6f017a9c, 4, "ret", True),
    (0x6f017aa0, 0x6f017aac, 4, "ret", True),
    (0x6f017ab0, 0x6f017ad4, 10, "ret", True),
    (0x6f017ae0, 0x6f017af6, 6, "ret", True),
    (0x6f017b00, 0x6f017b0c, 4, "ret", True),
    (0x6f017b10, 0x6f017b26, 6, "ret", True),
    (0x6f017b30, 0x6f017b4d, 8, "ret", True),
    (0x6f017b50, 0x6f017b6d, 8, "ret", True),
    (0x6f017b70, 0x6f017b8d, 8, "ret", True),
    (0x6f017b90, 0x6f017b9f, 3, "jmp 0x6f053b90", True),
]
INITDW = [0x6f017830, 0x6f017860, 0x6f017a60, 0x6f017aa0, 0x6f017a30, 0x6f017ae0, 0x6f017ab0, 0x6f017a50, 0x6f017b00, 0x6f017b10, 0x6f017a90, 0x6f017a40]
FAMROWS = [
    (0x6f023be0, 0x6f023c17, 13, "ret_cc9", 0, 0, 1), (0x6f023c20, 0x6f023c57, 13, "ret_cc9", 0, 0, 1), (0x6f027610, 0x6f027647, 13, "ret_cc9", 0, 0, 1), (0x6f032400, 0x6f032437, 13, "ret_cc9", 0, 0, 2),
    (0x6f032440, 0x6f032477, 13, "ret_cc9", 0, 0, 2), (0x6f032480, 0x6f0324b7, 13, "ret_cc9", 0, 0, 2), (0x6f049e50, 0x6f049e87, 13, "ret_cc9", 0, 0, 2), (0x6f049e90, 0x6f049ec7, 13, "ret_cc9", 0, 0, 2),
    (0x6f049ed0, 0x6f049f07, 13, "ret_cc9", 0, 0, 2), (0x6f051470, 0x6f0514a7, 13, "ret_cc9", 0, 0, 3), (0x6f0661c0, 0x6f0661f7, 13, "ret_cc9", 0, 0, 1), (0x6f066200, 0x6f066237, 13, "ret_cc9", 0, 0, 1),
    (0x6f066240, 0x6f066277, 13, "ret_cc9", 0, 0, 1), (0x6f066280, 0x6f0662b7, 13, "ret_cc9", 0, 0, 1), (0x6f0662c0, 0x6f0662f7, 13, "ret_cc9", 0, 0, 2), (0x6f066300, 0x6f066337, 13, "ret_cc9", 0, 0, 2),
    (0x6f066340, 0x6f066377, 13, "ret_cc9", 0, 0, 1), (0x6f066380, 0x6f0663b7, 13, "ret_cc9", 0, 0, 2), (0x6f0663c0, 0x6f0663f7, 13, "ret_cc9", 0, 0, 1), (0x6f066400, 0x6f066437, 13, "ret_cc9", 0, 0, 1),
    (0x6f072780, 0x6f0727b7, 13, "ret_cc9", 0, 0, 1), (0x6f078bc0, 0x6f078bf7, 13, "ret_cc9", 0, 0, 1), (0x6f087050, 0x6f087087, 13, "ret_cc9", 0, 0, 1), (0x6f088bb0, 0x6f088be7, 13, "ret_cc9", 0, 0, 1),
    (0x6f090940, 0x6f090977, 13, "ret_cc9", 0, 0, 1), (0x6f090980, 0x6f0909b7, 13, "ret_cc9", 0, 0, 1), (0x6f098ed0, 0x6f098f07, 13, "ret_cc9", 0, 0, 1), (0x6f098f10, 0x6f098f47, 13, "ret_cc9", 0, 0, 1),
    (0x6f09b860, 0x6f09b887, 16, "ret_cc9", 4, 1, 90), (0x6f09edf0, 0x6f09ee27, 13, "ret_cc9", 0, 0, 1), (0x6f09ee30, 0x6f09ee67, 13, "ret_cc9", 0, 0, 2), (0x6f0c5d10, 0x6f0c5d47, 13, "ret_cc9", 0, 0, 1),
    (0x6f0c5d50, 0x6f0c5d87, 13, "ret_cc9", 0, 0, 1), (0x6f0c5d90, 0x6f0c5dc7, 13, "ret_cc9", 0, 0, 1), (0x6f0c5dd0, 0x6f0c5e07, 13, "ret_cc9", 0, 0, 1), (0x6f0cc080, 0x6f0cc0b7, 13, "ret_cc9", 0, 0, 1),
    (0x6f0ce970, 0x6f0ce9a7, 13, "ret_cc9", 0, 0, 2), (0x6f0d85c0, 0x6f0d85f7, 13, "ret_cc9", 0, 0, 1), (0x6f0d8600, 0x6f0d8637, 13, "ret_cc9", 0, 0, 1), (0x6f0d8640, 0x6f0d8677, 13, "ret_cc9", 0, 0, 2),
    (0x6f0d8680, 0x6f0d86b7, 13, "ret_cc9", 0, 0, 1), (0x6f0e1b50, 0x6f0e1b87, 13, "ret_cc9", 0, 0, 1), (0x6f127870, 0x6f1278a7, 13, "ret_cc9", 0, 0, 1), (0x6f1278b0, 0x6f1278e7, 13, "ret_cc9", 0, 0, 1),
    (0x6f1278f0, 0x6f127927, 13, "ret_cc9", 0, 0, 1), (0x6f127930, 0x6f127953, 11, "ret_cc13", 0, 0, 1), (0x6f141210, 0x6f141283, 34, "ret_cc13", 1, 0, 0), (0x6f1418f0, 0x6f141927, 13, "ret_cc9", 0, 0, 1),
    (0x6f141930, 0x6f141967, 13, "ret_cc9", 0, 0, 1), (0x6f141970, 0x6f1419a7, 13, "ret_cc9", 0, 0, 2), (0x6f160320, 0x6f160357, 13, "ret_cc9", 0, 0, 1), (0x6f160360, 0x6f160383, 11, "ret_cc13", 0, 0, 1),
    (0x6f169190, 0x6f1691c7, 13, "ret_cc9", 0, 0, 1), (0x6f16d9d0, 0x6f16da07, 13, "ret_cc9", 0, 0, 1), (0x6f16da10, 0x6f16da47, 13, "ret_cc9", 0, 0, 2), (0x6f16da50, 0x6f16da87, 13, "ret_cc9", 0, 0, 1),
    (0x6f177870, 0x6f1778a7, 13, "ret_cc9", 0, 0, 1), (0x6f1778b0, 0x6f1778e7, 13, "ret_cc9", 0, 0, 1), (0x6f1778f0, 0x6f177927, 13, "ret_cc9", 0, 0, 1), (0x6f17c2c0, 0x6f17c2f7, 13, "ret_cc9", 0, 0, 2),
    (0x6f17e980, 0x6f17e9b7, 13, "ret_cc9", 0, 0, 1), (0x6f180710, 0x6f18076d, 19, "ret_cc3", 1, 0, 0), (0x6f188fb0, 0x6f188fe7, 13, "ret_cc9", 0, 0, 3), (0x6f188ff0, 0x6f189027, 13, "ret_cc9", 0, 0, 2),
    (0x6f18d790, 0x6f18d7c7, 13, "ret_cc9", 0, 0, 1), (0x6f193ff0, 0x6f194027, 13, "ret_cc9", 0, 0, 1), (0x6f194030, 0x6f194067, 13, "ret_cc9", 0, 0, 1), (0x6f194070, 0x6f194093, 11, "ret_cc13", 0, 0, 1),
    (0x6f1940a0, 0x6f1940c3, 11, "ret_cc13", 0, 0, 1), (0x6f1a0190, 0x6f1a01c7, 13, "ret_cc9", 0, 0, 1), (0x6f1a21b0, 0x6f1a21e7, 13, "ret_cc9", 0, 0, 1), (0x6f1a4bd0, 0x6f1a4c07, 13, "ret_cc9", 0, 0, 1),
    (0x6f1a4c10, 0x6f1a4c47, 13, "ret_cc9", 0, 0, 1), (0x6f1c1a40, 0x6f1c1a77, 13, "ret_cc9", 0, 0, 1), (0x6f1c1a80, 0x6f1c1ab7, 13, "ret_cc9", 0, 0, 1), (0x6f1c1ac0, 0x6f1c1af7, 13, "ret_cc9", 0, 0, 1),
    (0x6f1c1b00, 0x6f1c1b37, 13, "ret_cc9", 0, 0, 1), (0x6f1c1b40, 0x6f1c1b77, 13, "ret_cc9", 0, 0, 1), (0x6f1c1b80, 0x6f1c1bb7, 13, "ret_cc9", 0, 0, 1), (0x6f1c1bc0, 0x6f1c1bf7, 13, "ret_cc9", 0, 0, 2),
    (0x6f1c1c00, 0x6f1c1c37, 13, "ret_cc9", 0, 0, 2), (0x6f1c1c40, 0x6f1c1c77, 13, "ret_cc9", 0, 0, 1), (0x6f20fc50, 0x6f20fc87, 13, "ret_cc9", 0, 0, 1), (0x6f20fc90, 0x6f20fcc7, 13, "ret_cc9", 0, 0, 1),
    (0x6f20fcd0, 0x6f20fd07, 13, "ret_cc9", 0, 0, 1), (0x6f20fd10, 0x6f20fd47, 13, "ret_cc9", 0, 0, 1), (0x6f20fd50, 0x6f20fd87, 13, "ret_cc9", 0, 0, 1), (0x6f20fd90, 0x6f20fdc7, 13, "ret_cc9", 0, 0, 1),
    (0x6f20fdd0, 0x6f20fe07, 13, "ret_cc9", 0, 0, 1), (0x6f20fe10, 0x6f20fe47, 13, "ret_cc9", 0, 0, 1), (0x6f20fe50, 0x6f20fe87, 13, "ret_cc9", 0, 0, 1), (0x6f20fe90, 0x6f20fec7, 13, "ret_cc9", 0, 0, 1),
    (0x6f20fed0, 0x6f20ff07, 13, "ret_cc9", 0, 0, 2), (0x6f266860, 0x6f266897, 13, "ret_cc9", 0, 0, 2), (0x6f2668a0, 0x6f2668d7, 13, "ret_cc9", 0, 0, 1), (0x6f2668e0, 0x6f266917, 13, "ret_cc9", 0, 0, 1),
    (0x6f266920, 0x6f266957, 13, "ret_cc9", 0, 0, 1), (0x6f266960, 0x6f266997, 13, "ret_cc9", 0, 0, 1), (0x6f27cbf0, 0x6f27cc27, 13, "ret_cc9", 0, 0, 1), (0x6f2b2c40, 0x6f2b2c77, 13, "ret_cc9", 0, 0, 1),
    (0x6f2b9870, 0x6f2b9985, 73, "ret_cc11", 0, 0, 1), (0x6f2c2cd0, 0x6f2c2d05, 16, "ret_cc11", 1, 0, 0), (0x6f2d6c70, 0x6f2d6cb5, 21, "ret_cc11", 0, 0, 1), (0x6f2d7270, 0x6f2d7282, 7, "jmp_tail_cc14", 0, 0, 1),
    (0x6f2dacb0, 0x6f2dacca, 10, "ret_cc6", 1, 0, 0), (0x6f307340, 0x6f30737e, 18, "ret_cc2", 0, 0, 0), (0x6f3079b0, 0x6f3079e7, 13, "ret_cc9", 0, 0, 1), (0x6f310f20, 0x6f310f4f, 21, "ret_cc1", 1, 0, 0),
    (0x6f321c10, 0x6f321c47, 13, "ret_cc9", 0, 0, 2), (0x6f321c50, 0x6f321c87, 13, "ret_cc9", 0, 0, 2), (0x6f321c90, 0x6f321cc7, 13, "ret_cc9", 0, 0, 1), (0x6f321cd0, 0x6f321d07, 13, "ret_cc9", 0, 0, 1),
    (0x6f321d10, 0x6f321d47, 13, "ret_cc9", 0, 0, 1), (0x6f321d50, 0x6f321d87, 13, "ret_cc9", 0, 0, 1), (0x6f321d90, 0x6f321dc7, 13, "ret_cc9", 0, 0, 3), (0x6f321dd0, 0x6f321e07, 13, "ret_cc9", 0, 0, 1),
    (0x6f321e10, 0x6f321e47, 13, "ret_cc9", 0, 0, 1), (0x6f321e50, 0x6f321e87, 13, "ret_cc9", 0, 0, 2), (0x6f321e90, 0x6f321ec7, 13, "ret_cc9", 0, 0, 1), (0x6f321ed0, 0x6f321f07, 13, "ret_cc9", 0, 0, 1),
    (0x6f321f10, 0x6f321f47, 13, "ret_cc9", 0, 0, 1), (0x6f321f50, 0x6f321f87, 13, "ret_cc9", 0, 0, 1), (0x6f321f90, 0x6f321fc7, 13, "ret_cc9", 0, 0, 1), (0x6f321fd0, 0x6f322007, 13, "ret_cc9", 0, 0, 2),
    (0x6f342db0, 0x6f342eeb, 91, "ret_cc5", 0, 0, 1), (0x6f34e600, 0x6f34e637, 13, "ret_cc9", 0, 0, 1), (0x6f37a150, 0x6f37a180, 18, "ret_seamless_prologue", 2, 0, 0), (0x6f38c6b0, 0x6f38c6d8, 13, "ret_cc8", 0, 0, 1),
    (0x6f391190, 0x6f3911c7, 13, "ret_cc9", 0, 0, 1), (0x6f3911d0, 0x6f391207, 13, "ret_cc9", 0, 0, 1), (0x6f391210, 0x6f391247, 13, "ret_cc9", 0, 0, 1), (0x6f391e60, 0x6f391e7f, 14, "ret_cc1", 0, 0, 0),
    (0x6f391eb0, 0x6f391ed3, 11, "ret_cc13", 1, 0, 0), (0x6f391f00, 0x6f391f23, 11, "ret_cc13", 0, 1, 0), (0x6f409ea0, 0x6f409ec8, 16, "ret_cc8", 0, 1, 2), (0x6f40a6d0, 0x6f40a6f2, 14, "ret_cc14", 2, 0, 1),
    (0x6f40a950, 0x6f40a972, 14, "ret_cc14", 2, 0, 1), (0x6f41d970, 0x6f41d998, 16, "ret_cc8", 1, 0, 2), (0x6f63a4f0, 0x6f63a527, 13, "ret_cc9", 0, 0, 2), (0x6f63d390, 0x6f63d3a5, 9, "ret_cc11", 0, 0, 0),
    (0x6f6529e0, 0x6f652a35, 35, "jmp_tail_cc11", 0, 0, 0), (0x6f65c230, 0x6f65c267, 13, "ret_cc9", 0, 0, 2), (0x6f66e310, 0x6f66e332, 14, "ret_cc14", 4, 0, 0), (0x6f66eb80, 0x6f66ebda, 38, "ret_cc6", 0, 0, 0),
    (0x6f66ecd0, 0x6f66ecf2, 14, "ret_cc14", 5, 0, 0), (0x6f672c20, 0x6f672c4a, 16, "ret_cc6", 0, 0, 1), (0x6f67a070, 0x6f67a08b, 12, "ret_cc5", 1, 1, 0), (0x6f6825f0, 0x6f682604, 8, "ret_cc12", 2, 0, 0),
    (0x6f682ae0, 0x6f682af4, 8, "ret_cc12", 2, 0, 0), (0x6f68c460, 0x6f68c497, 13, "ret_cc9", 0, 0, 2), (0x6f6a3f20, 0x6f6a3f57, 13, "ret_cc9", 0, 0, 2), (0x6f6c2d60, 0x6f6c2d7f, 10, "jmp_tail_cc1", 0, 0, 0),
    (0x6f6c2da0, 0x6f6c2dbc, 10, "jmp_tail_cc4", 0, 0, 0), (0x6f6ca450, 0x6f6ca487, 13, "ret_cc9", 0, 0, 1), (0x6f6ca490, 0x6f6ca4c7, 13, "ret_cc9", 0, 0, 1), (0x6f6ca4d0, 0x6f6ca507, 13, "ret_cc9", 0, 0, 1),
    (0x6f6ca510, 0x6f6ca547, 13, "ret_cc9", 0, 0, 1), (0x6f6ca550, 0x6f6ca587, 13, "ret_cc9", 0, 0, 1), (0x6f6ca590, 0x6f6ca5c7, 13, "ret_cc9", 0, 0, 1), (0x6f6ca5d0, 0x6f6ca607, 13, "ret_cc9", 0, 0, 1),
    (0x6f6ca610, 0x6f6ca647, 13, "ret_cc9", 0, 0, 1), (0x6f6ed970, 0x6f6ed9a7, 13, "ret_cc9", 0, 0, 1), (0x6f6ed9b0, 0x6f6ed9e7, 13, "ret_cc9", 0, 0, 1), (0x6f720ee0, 0x6f720f17, 13, "ret_cc9", 0, 0, 1),
    (0x6f720f20, 0x6f720f57, 13, "ret_cc9", 0, 0, 1), (0x6f720f60, 0x6f720f97, 13, "ret_cc9", 0, 0, 1), (0x6f720fa0, 0x6f720fd7, 13, "ret_cc9", 0, 0, 1), (0x6f720fe0, 0x6f721017, 13, "ret_cc9", 0, 0, 1),
    (0x6f7328c0, 0x6f7328dc, 11, "ret_cc4", 0, 0, 0), (0x6f748800, 0x6f748837, 13, "ret_cc9", 0, 0, 1), (0x6f7516b0, 0x6f7516e7, 13, "ret_cc9", 0, 0, 1), (0x6f7516f0, 0x6f751727, 13, "ret_cc9", 0, 0, 1),
    (0x6f751730, 0x6f751767, 13, "ret_cc9", 0, 0, 1), (0x6f764e50, 0x6f764e87, 13, "ret_cc9", 0, 0, 1), (0x6f764e90, 0x6f764ec7, 13, "ret_cc9", 0, 0, 1), (0x6f764ed0, 0x6f764f07, 13, "ret_cc9", 0, 0, 1),
    (0x6f764f10, 0x6f764f47, 13, "ret_cc9", 0, 0, 1), (0x6f764f50, 0x6f764f87, 13, "ret_cc9", 0, 0, 1), (0x6f764f90, 0x6f764fc7, 13, "ret_cc9", 0, 0, 1), (0x6f764fd0, 0x6f765007, 13, "ret_cc9", 0, 0, 1),
    (0x6f76f040, 0x6f76f05b, 11, "ret_cc5", 0, 1, 0), (0x6f76f1d0, 0x6f76f238, 40, "ret_cc8", 1, 0, 0), (0x6f775b20, 0x6f775b57, 13, "ret_cc9", 0, 0, 1), (0x6f778a70, 0x6f778aa7, 13, "ret_cc9", 0, 0, 1),
    (0x6f781c00, 0x6f781db8, 50, "ret_cc8", 0, 0, 1), (0x6f7dfe70, 0x6f7dfea7, 13, "ret_cc9", 0, 0, 2), (0x6f7dfeb0, 0x6f7dfee7, 13, "ret_cc9", 0, 0, 2), (0x6f7dfef0, 0x6f7dff27, 13, "ret_cc9", 0, 0, 2),
    (0x6f7dff30, 0x6f7dff67, 13, "ret_cc9", 0, 0, 2), (0x6f7dff70, 0x6f7dffa7, 13, "ret_cc9", 0, 0, 2), (0x6f7dffb0, 0x6f7dffe7, 13, "ret_cc9", 0, 0, 2), (0x6f7dfff0, 0x6f7e0027, 13, "ret_cc9", 0, 0, 1),
    (0x6f7e0030, 0x6f7e0067, 13, "ret_cc9", 0, 0, 2), (0x6f7e0070, 0x6f7e00a7, 13, "ret_cc9", 0, 0, 2), (0x6f7ea4e0, 0x6f7ea517, 13, "ret_cc9", 0, 0, 2), (0x6f7f6880, 0x6f7f68b4, 15, "ret_cc12", 1, 1, 0),
    (0x6f83cc40, 0x6f83cc8a, 13, "ret_cc6", 0, 0, 0),
]
FAMSTAT = (197, 156, 156, 188, 9, 11328, 197)
REF_NORM = "566a018bf1e8000000008d4e14c7461000000000c74624ffffffffe800000000c7461400000000c7461800000000c7461c000000005ec3"

emit("")
emit("[R1] ①两带虚表 slot0/slot1 own-body 四件＝R216 沿留①闭合（extent 复钉零漂移＋SEQ 全元组转录）")
emit("  slot0＝节点删除体（栈参 node·ret 4）＝VT_A slot0 FUN_6f6ef870 97B/32（SEH 形 scope 0x6f931728＝[node+0x18] 非零→call 0x6f197ab0〔R208 像素缓冲释放器〕→call 0x6f6ea640〔TexImageHash 节点析构形·R216〕→Storm!free(node·tag .?AUTexImageHash@@·−2·0)）／VT_B slot0 FUN_6f6ef8e0 32B/11（无 SEH 镜像＝call 0x6f6ea6d0→free(tag .?AUWEUWarningHash@@)）＝语义由 R211 D1/D2 核 arg==0 支调用形坐实（call [vt+0](node)＝逐桶逐节点虚调 slot0）")
emit("  slot1＝节点分配＋链挂体（三栈参·ret 0xc）＝VT_A slot1 FUN_6f6ef900 218B/79（Storm!#401 alloc(arg2+0x28·tag·−2·arg3|8)@0x6f6ef91b→节点域 [+4..+0x20] 八 dword 清零→相对偏移链摘挂/挂接核〔节点 +4 派生址形·R212 S1/S2 同族内联〕）／VT_B slot1 FUN_6f6ef9e0 197B/76（镜像＝尺寸加数 0x18·清零域 [+4..+0x14] 五 dword）；S0B/S1A 无缝邻接（ret 4 后直落 55 8b ec＝ret_seamless_prologue）")
emit("  R208 R19 caller 表 UNRES(0x6f6ef8a4) 销案＝宿主即 FUN_6f6ef870（前界 int3×1 单垫形·当年未归容成因推断＝多垫门槛未达）；虚表语义链闭＝slot0 删节点／slot1 建节点／slot2 表析构 deleting-dtor〔R214〕／slot3 实例清理〔R216〕")
for tag in ("S0A", "S1A", "S0B", "S1B",):
    e = EXP[tag]
    f = body_facts(e["start"])
    dis_dump(e["start"], e["iend"], tag, expect=e["count"])
    check(tag + ".extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"], f["body_sha"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"], e["body_sha"]), "真界 [" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]) + "·sha " + f["body_sha"][:16])
    c = census_all(e["start"])
    check(tag + ".census", ([hex(x) for x in c[0]], [hex(x) for x in c[1]], [hex(x) for x in c[2]]) == (e["e8"], e["e9"], e["dw"]), "E8 " + str(len(c[0])) + " " + hl(c[0]) + "｜E9 " + str(len(c[1])) + " " + hl(c[1]) + "｜dw " + str(len(c[2])) + " " + hl(c[2]))
    dd = dict((x, (m, o)) for x, h, m, o in f["seq"])
    badc = [(a, t) for a, t in CALLPIN[tag] if dd.get(a) != ("call", hex(t))]
    check(tag + ".calls", not badc, "call 站钉值全符（" + str(len(CALLPIN[tag])) + " 站）＝" + "／".join(hex(a) + "→" + hex(t) for a, t in CALLPIN[tag]))
    badp = [(a, v) for a, v in PUSHPIN[tag] if dd.get(a) != ("push", v)]
    check(tag + ".push", not badp, "push imm 站钉值全符（" + str(len(PUSHPIN[tag])) + " 站）" + ("＝" + "／".join(hex(a) + " push " + v for a, v in PUSHPIN[tag]) if PUSHPIN[tag] else ""))
va, vb = 0x6fa56f98, 0x6fa575ac
check("R1.vtjoin", [u32(va + 4 * i) for i in range(4)] == VT["A"] and [u32(vb + 4 * i) for i in range(4)] == VT["B"] and EXP["S0A"]["dw"] == [hex(va)] and EXP["S1A"]["dw"] == [hex(va + 4)] and EXP["S0B"]["dw"] == [hex(vb)] and EXP["S1B"]["dw"] == [hex(vb + 4)] and va == 0x6fa56f98 and vb == 0x6fa575ac, "四体唯一 dword 引用＝自家虚表槽位（slot0/slot1·A 0x6fa56f98／B 0x6fa575ac）＝R216 四槽表零漂移＝纯虚槽成员（vt 活域）")
check("R1.alloc", rb(IAT["alloc_thunk"], 6).hex() == IAT["alloc_thunk_hex"] and u32(IAT["alloc_slot"]) == IAT["alloc_slot_val"] and IAT["alloc_slot_val"] == 0x80000191 and rb(0x6f1205ce, 6).hex() == IAT["free_thunk_hex"], "分配器桩 " + hex(IAT["alloc_thunk"]) + " ff25→IAT 槽 " + hex(IAT["alloc_slot"]) + " 绑定值 " + hex(IAT["alloc_slot_val"]) + "＝0x80000000|0x191＝Storm!#401 alloc〔e0053 事实⑧ join〕；free 桩 0x6f1205ce＝Storm!#403")
d1a = dict((x, (m, o)) for x, h, m, o in body_facts(0x6f6ef900)["seq"])
d1b = dict((x, (m, o)) for x, h, m, o in body_facts(0x6f6ef9e0)["seq"])
check("R1.slot1args", d1a.get(0x6f6ef917) == ("add", "eax, 0x28") and d1b.get(0x6f6ef9f7) == ("add", "eax, 0x18") and d1a.get(0x6f6ef909) == ("or", "eax, 8") and d1b.get(0x6f6ef9e9) == ("or", "eax, 8") and d1a.get(0x6f6ef91b) == ("call", hex(IAT["alloc_thunk"])) and d1b.get(0x6f6ef9fb) == ("call", hex(IAT["alloc_thunk"])), "slot1 实参形机器钉＝尺寸加数 0x28（A）／0x18（B）·旗标 arg3|8·call Storm!#401")
z1a = [x for x, (m, o) in d1a.items() if m == "mov" and o.startswith("dword ptr [esi + ") and o.endswith(", 0")]
z1b = [x for x, (m, o) in d1b.items() if m == "mov" and o.startswith("dword ptr [esi + ") and o.endswith(", 0")]
check("R1.slot1zero", len(z1a) == 8 and len(z1b) == 5 and min(z1a) == 0x6f6ef929 and max(z1a) == 0x6f6ef95a and min(z1b) == 0x6f6efa09 and max(z1b) == 0x6f6efa25, "新节点清零站 A 恰 8（[+4..+0x20]）／B 恰 5（[+4..+0x14]）")
sok = all((cstr(int(k, 16), 120) + bytes([0])).hex() == want for k, want in STR_HEX.items())
check("R1.strings", sok and len(STR_HEX) == 3, "tag/名串机读（.?AUTexImageHash@@／.?AUWEUWarningHash@@／delete）逐址 hex 钉＝3 串")

emit("")
emit("[R2] SEH 帧↔unwind stub 表项 join＝a640 的 E9 四站宿主全归容（R216 stub 表第五项形归属闭合）")
emit("  FUN_6f6eadc0 scope 0x6f931488→stub 0x6f931480（frame_noadd＝mov ecx,[ebp-0x10]; jmp 0x6f6ea640·scope dw 0x6fb46308）／FUN_6f6eb6d0 scope 0x6f9314b8→stub 0x6f9314b0（frame_noadd·0x6fb46334）／FUN_6f6ef870 scope 0x6f931728→stub 0x6f931720（frame_arg8＝mov ecx,[ebp+8]; jmp 0x6f6ea640·0x6fb4638c）＝三体异常展开路对 this/节点补跑节点析构＝handler 头 8b 54 24 08 复钉；第四站 0x6f9315a3∈R216 FUN_6f6ed8b0（scope 0x6f9315a8）")
ok_scope = True
det = []
for tag, v in SCOPE.items():
    sb = rb(v["stub"], 8)
    tgt = v["stub"] + 8 + struct.unpack("<i", sb[4:8])[0]
    c = census_all(v["sc"])[2]
    cs = census_all(v["stub"])[2]
    e = EXP[tag]
    inside = e["start"] <= v["push"] < e["iend"]
    if not (sb.hex() == v["stub_hex"] and tgt == v["stub_target"] and [hex(x) for x in c] == [hex(v["push"] + 1)] and [hex(x) for x in cs] == v["stub_scope_dw"] and inside and rb(v["sc"], 3).hex() == "8b5424"):
        ok_scope = False
    det.append(tag + " push " + hex(v["push"]) + "→scope " + hex(v["sc"]) + "→stub " + hex(v["stub"]) + " " + sb.hex() + "→" + hex(tgt))
check("R2.scopejoin", ok_scope and len(SCOPE) == 3, "；".join(det))
ca = census_all(0x6f6ea640)
check("R2.a640e9", [hex(x) for x in ca[1]] == ['0x6f931483', '0x6f9314b3', '0x6f9315a3', '0x6f931723'] and [hex(x) for x in ca[0]] == ['0x6f6eadfe', '0x6f6eb70e', '0x6f6ed8ff', '0x6f6ef8ab'], "a640 census 零漂移〔R216〕＝E9 四站 {0x6f931483∈HADC0 帧·0x6f9314b3∈HB6D0 帧·0x6f9315a3∈R216 FUN_6f6ed8b0 帧·0x6f931723∈S0A 帧}全归容＝E8 四站宿主三件本刀转录")
dd2 = dict((x, (m, o)) for x, h, m, o in body_facts(0x6f6ef750)["seq"])
check("R2.d2slot0call", dd2.get(0x6f6ef7c4) == ("mov", "eax, dword ptr [esi]") and dd2.get(0x6f6ef7c9) == ("call", "dword ptr [eax]") and dd2.get(0x6f6ef7c7) == ("mov", "ecx, esi") and dd2.get(0x6f6ef7c6) == ("push", "ecx"), "R211 D2 核 arg==0 支＝push ecx(节点)→mov ecx,esi→call [vt+0]＝slot0 删节点语义的调用形坐实（0x6f6ef7c4..c9）")

emit("")
emit("[R3] ②a640/a6d0 caller 宿主 own-body 三件＝R216 沿留②闭合（extent 复钉零漂移）＝TexImageHash 节点类析构形族")
emit("  FUN_6f6eadc0 83B/29 ret_cc13＝节点类 scalar 析构体（SEH·[this+0x18] 非零→call 0x6f197ab0→call 0x6f6ea640·裸 ret·thiscall）／FUN_6f6eb6d0 108B/37 ret_cc4＝节点类 deleting 析构体（同上＋arg1&1 门 Storm!free(this·tag delete@0x6f950b70·−1·0)·返 this·ret 4）／FUN_6f6eb7b0 43B/18 ret_cc5＝WEUWarningHash 节点类 deleting 析构体（call 0x6f6ea6d0→同门 free·ret 4·R214 410/440 同形）＝三体 census 三通道全零＝死码候选〔lesson 135/171 族·运行期判别归他机〕")
emit("  a640 活路唯一化＝E8 四站 {0x6f6ef8ab∈VT_A slot0〔vt 活〕／0x6f6eadfe∈FUN_6f6eadc0／0x6f6eb70e∈FUN_6f6eb6d0／0x6f6ed8ff∈FUN_6f6ed8b0〔R216〕}＝后三站宿主全零引用＝TexImageHash 节点析构形的静态可达路＝VT_A slot0＋四 SEH 展开 stub；a6d0 E8 三站 {0x6f6ef8e6∈VT_B slot0〔vt 活〕／0x6f6eb7b6∈FUN_6f6eb7b0／0x6f6ed951∈FUN_6f6ed930〔R216〕}")
for tag in ("HADC0", "HB6D0", "HB7B0",):
    e = EXP[tag]
    f = body_facts(e["start"])
    dis_dump(e["start"], e["iend"], tag, expect=e["count"])
    check(tag + ".extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"], f["body_sha"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"], e["body_sha"]), "真界 [" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]) + "·sha " + f["body_sha"][:16])
    c = census_all(e["start"])
    check(tag + ".census", ([hex(x) for x in c[0]], [hex(x) for x in c[1]], [hex(x) for x in c[2]]) == (e["e8"], e["e9"], e["dw"]), "E8 " + str(len(c[0])) + " " + hl(c[0]) + "｜E9 " + str(len(c[1])) + " " + hl(c[1]) + "｜dw " + str(len(c[2])) + " " + hl(c[2]))
    dd = dict((x, (m, o)) for x, h, m, o in f["seq"])
    badc = [(a, t) for a, t in CALLPIN[tag] if dd.get(a) != ("call", hex(t))]
    check(tag + ".calls", not badc, "call 站钉值全符（" + str(len(CALLPIN[tag])) + " 站）＝" + "／".join(hex(a) + "→" + hex(t) for a, t in CALLPIN[tag]))
    badp = [(a, v) for a, v in PUSHPIN[tag] if dd.get(a) != ("push", v)]
    check(tag + ".push", not badp, "push imm 站钉值全符（" + str(len(PUSHPIN[tag])) + " 站）" + ("＝" + "／".join(hex(a) + " push " + v for a, v in PUSHPIN[tag]) if PUSHPIN[tag] else ""))
contain = [(0x6f6eadfe, EXP["HADC0"]), (0x6f6eb70e, EXP["HB6D0"]), (0x6f6ef8ab, EXP["S0A"]), (0x6f6eb7b6, EXP["HB7B0"]), (0x6f6ef8e6, EXP["S0B"])]
check("R3.contain", all(e["start"] <= s < e["iend"] for s, e in contain) and 0x6f6ed8b0 <= 0x6f6ed8ff < 0x6f6ed928 and 0x6f6ed930 <= 0x6f6ed951 < 0x6f6ed96d, "a640/a6d0 七 E8 站宿主 extent 区间包含核验全符（五站本刀体＋两站 R216 体）")
cz = [census_all(x) for x in (0x6f6ed8b0, 0x6f6ed930)]
livehosts = [census_all(x) for x in (0x6f6ef870, 0x6f6ef8e0)]
check("R3.liveness", all(c == ([], [], []) for c in cz) and all(c[0] == [] and c[1] == [] and len(c[2]) == 1 for c in livehosts), "节点析构形的可达宿主＝仅两带 slot0（dw 各恰 1＝虚表槽）；其余五宿主（HADC0／HB6D0／HB7B0／R216 8b0／930）三通道全零")

emit("")
emit("[R4] ⑦TSHashTable 构造体对＝[+0x14] 全形闭合＝带对象布局初值全图（own-body 零在档新钉）")
emit("  FUN_6f6e8f00／FUN_6f6e8f80 各 118B/30 ret_cc10＝孪生逐字节 diff 恰 [9, 10, 85]（vtable 立即数两字节＋call S2/S1 rel32 一字节）＝写 [this]=VT→链头 {+8/+0xc} 自指初始化（[eax]=eax·not eax）→[+4]=0xdddddddd→{+0x14/+0x18/+0x1c/+0x20/+0x10}=0→[+4]≠0xc 支＝call S2/S1(&[this+4])〔R211/R212 节点摘挂核·构造复位调用形新登记〕→[+4]=0xc·链头再自指→返 this·[+0x24]=−1·裸 ret")
emit("  布局初值表（机器读数）＝{+0 VT／+4 0xc／+8 自指 8／+0xc ~8／+0x10 0／+0x14 0／+0x18 0／+0x1c 0／+0x20 0／+0x24 −1}＝与 R216 slot3 清理体复位域 {[+0x10]=0·[+0x24]=−1·T 核清 [+0x14/0x18/0x1c]} 逐域对合＝[+0x14] 域＝桶阵记录 {+0x14 头域·+0x18 桶数·+0x1c 桶阵基}（R213 T2 核以 &[this+0x14] 为记录基＝[rec+4] 桶数门·[rec+8] 释放基；R211 D 核直读 [+0x18] 环界／[+0x1c] 桶阵基·0xc 步长）")
for tag in ("CTA", "CTB",):
    e = EXP[tag]
    f = body_facts(e["start"])
    dis_dump(e["start"], e["iend"], tag, expect=e["count"])
    check(tag + ".extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"], f["body_sha"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"], e["body_sha"]), "真界 [" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]) + "·sha " + f["body_sha"][:16])
    c = census_all(e["start"])
    check(tag + ".census", ([hex(x) for x in c[0]], [hex(x) for x in c[1]], [hex(x) for x in c[2]]) == (e["e8"], e["e9"], e["dw"]), "E8 " + str(len(c[0])) + " " + hl(c[0]) + "｜E9 " + str(len(c[1])) + " " + hl(c[1]) + "｜dw " + str(len(c[2])) + " " + hl(c[2]))
    dd = dict((x, (m, o)) for x, h, m, o in f["seq"])
    badc = [(a, t) for a, t in CALLPIN[tag] if dd.get(a) != ("call", hex(t))]
    check(tag + ".calls", not badc, "call 站钉值全符（" + str(len(CALLPIN[tag])) + " 站）＝" + "／".join(hex(a) + "→" + hex(t) for a, t in CALLPIN[tag]))
    badp = [(a, v) for a, v in PUSHPIN[tag] if dd.get(a) != ("push", v)]
    check(tag + ".push", not badp, "push imm 站钉值全符（" + str(len(PUSHPIN[tag])) + " 站）" + ("＝" + "／".join(hex(a) + " push " + v for a, v in PUSHPIN[tag]) if PUSHPIN[tag] else ""))
nct = min(EXP["CTA"]["size"], EXP["CTB"]["size"])
xct, yct = rb(0x6f6e8f00, nct), rb(0x6f6e8f80, nct)
dct = [i for i in range(nct) if xct[i] != yct[i]]
check("R4.twinCT", EXP["CTA"]["size"] == EXP["CTB"]["size"] and dct == TWIN["CT"][2], "构造体孪生＝逐字节 diff 恰 " + str(dct) + "（vtable 立即数两字节＋call S2/S1 rel32）")
dctA = dict((x, (m, o)) for x, h, m, o in body_facts(0x6f6e8f00)["seq"])
dctB = dict((x, (m, o)) for x, h, m, o in body_facts(0x6f6e8f80)["seq"])
check("R4.vtstore", dctA.get(0x6f6e8f07) == ("mov", "dword ptr [esi], 0x6fa56f98") and dctB.get(0x6f6e8f87) == ("mov", "dword ptr [esi], 0x6fa575ac") and dctA.get(0x6f6e8f1e) == ("mov", "dword ptr [esi + 4], 0xdddddddd") and dctA.get(0x6f6e8f5c) == ("mov", "dword ptr [esi + 4], 0xc") and dctA.get(0x6f6e8f6d) == ("mov", "dword ptr [esi + 0x24], 0xffffffff"), "构造体域写钉＝[this]=VT（A/B）·[+4] 0xdddddddd→0xc·[+0x24]=−1")
emit("  ctor 域写站表（CTA·机器读数）＝" + "；".join(hex(x) + " " + m + " " + o for x, (m, o) in sorted(dctA.items()) if m == "mov" and "[esi" in o))
ctzero = [x for x, (m, o) in sorted(dctA.items()) if m == "mov" and o.startswith("dword ptr [esi + ") and o.endswith(", 0")]
check("R4.zerofields", len(ctzero) == 5 and ctzero == [0x6f6e8f28, 0x6f6e8f2f, 0x6f6e8f36, 0x6f6e8f3d, 0x6f6e8f44], "桶阵/辅助域清零站恰 5＝{+0x14,+0x18,+0x1c,+0x20,+0x10}")
ctzero2 = [x for x, (m, o) in sorted(dctA.items()) if m == "mov" and o.startswith("dword ptr [eax") and o.endswith(", 0")]
check("R4.headzero", len(ctzero2) == 2 and ctzero2 == [0x6f6e8f0d, 0x6f6e8f13], "链头 {+8/+0xc} 自指前清零两站 [eax]/[eax+4]")

emit("")
emit("[R5] ⑥静态初始化登记桩／eh 向量构造登记桩／atexit 析构体四件 own-body＝R216 沿留⑥闭合（0x6f01 域 orch push 站宿主＋0x6f0d4ee0 注册站宿主）")
emit("  FUN_6f017ae0 22B/6 ret_cc10＝A 带静态初始化登记桩（mov ecx,0x6fbeda80→call ctor 0x6f6e8f00→push 0x6f94c630〔＝R213 orch push 站 0x6f017aea·ORCHA〕→call atexit 0x6f77121f→pop ecx; ret）／FUN_6f017b10 22B/6＝B 带镜像（0x6fbedb30·ctor 0x6f6e8f80·push 0x6f94c700〔orch push 站 0x6f017b1a·ORCHB〕）＝孪生 diff 恰 [1, 2, 6, 11, 12, 16, 17]（带基两字节·ctor rel32 一字节·ORCH 立即数两字节·atexit rel32 两字节）＝非标序言 b9 imm32 形（cc 前界 12／4）")
emit("  FUN_6f017ab0 36B/10 ret_cc12＝静态数组带初始化登记桩（eh 向量构造 0x6f771ab4(带 0x6fbedaa8·元素尺寸 0x10·数 2·元素 ctor 0x6f0d3de0·元素 dtor 0x6f0d4ee0)@0x6f017ac3→push 0x6f94c610→atexit）／FUN_6f94c610 20B/6 ret_cc12＝其 atexit 析构体（eh 向量析构 0x6f771b16(带 0x6fbedaa8·0x10·2·元素 dtor 0x6f0d4ee0)）＝0x6f0d4ee0〔R216 [+8] 数组释放体·tag CImVector〕的 push imm32 注册站宿主两件（dw 站 0x6f017ab1／0x6f94c611）")
emit("  census＝三登记桩 dw 各恰 1＝.rdata 代码指针表项 {0x6f950824／0x6f950828／0x6f950834·邻项同为 0x6f0178xx–0x6f017bxx 登记桩指针}·atexit 析构体 dw 恰 1＝0x6f017ac9（登记桩 push 站）＝登记桩带 [0x6f017a80,0x6f017ba0) cc 界分块×11 全线性解码成立（本刀取三件 ab0／ae0／b10·余八件沿留）")
for tag in ("SIA", "SIB", "RGAB0", "RGC610",):
    e = EXP[tag]
    f = body_facts(e["start"])
    dis_dump(e["start"], e["iend"], tag, expect=e["count"])
    check(tag + ".extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"], f["body_sha"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"], e["body_sha"]), "真界 [" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]) + "·sha " + f["body_sha"][:16])
    c = census_all(e["start"])
    check(tag + ".census", ([hex(x) for x in c[0]], [hex(x) for x in c[1]], [hex(x) for x in c[2]]) == (e["e8"], e["e9"], e["dw"]), "E8 " + str(len(c[0])) + " " + hl(c[0]) + "｜E9 " + str(len(c[1])) + " " + hl(c[1]) + "｜dw " + str(len(c[2])) + " " + hl(c[2]))
    dd = dict((x, (m, o)) for x, h, m, o in f["seq"])
    badc = [(a, t) for a, t in CALLPIN[tag] if dd.get(a) != ("call", hex(t))]
    check(tag + ".calls", not badc, "call 站钉值全符（" + str(len(CALLPIN[tag])) + " 站）＝" + "／".join(hex(a) + "→" + hex(t) for a, t in CALLPIN[tag]))
    badp = [(a, v) for a, v in PUSHPIN[tag] if dd.get(a) != ("push", v)]
    check(tag + ".push", not badp, "push imm 站钉值全符（" + str(len(PUSHPIN[tag])) + " 站）" + ("＝" + "／".join(hex(a) + " push " + v for a, v in PUSHPIN[tag]) if PUSHPIN[tag] else ""))
ns = min(EXP["SIA"]["size"], EXP["SIB"]["size"])
xs, ys = rb(0x6f017ae0, ns), rb(0x6f017b10, ns)
dsi = [i for i in range(ns) if xs[i] != ys[i]]
check("R5.twinSI", EXP["SIA"]["size"] == EXP["SIB"]["size"] and dsi == TWIN["SI"][2], "登记桩孪生＝逐字节 diff 恰 " + str(dsi))
mc = dict((x, (m, o)) for x, h, m, o in body_facts(0x6f017ae0)["seq"])
mc2 = dict((x, (m, o)) for x, h, m, o in body_facts(0x6f017b10)["seq"])
check("R5.bandctor", mc.get(0x6f017ae0) == ("mov", "ecx, 0x6fbeda80") and mc2.get(0x6f017b10) == ("mov", "ecx, 0x6fbedb30") and mc.get(0x6f017ae5) == ("call", "0x6f6e8f00") and mc2.get(0x6f017b15) == ("call", "0x6f6e8f80"), "带基/构造体调用钉＝0x6fbeda80→ctor 0x6f6e8f00／0x6fbedb30→ctor 0x6f6e8f80（＝R212/R213 编排体带 ORCHA/ORCHB 同带）")
check("R5.crt", rb(CRT["atexit"], 7).hex() == CRT["atexit_head"] and rb(CRT["ehvec_ctor"], 6).hex() == CRT["ehvec_ctor_head"] and rb(CRT["ehvec_dtor"], 6).hex() == CRT["ehvec_dtor_head"] and CRT["atexit"] == 0x6f77121f, "CRT 体头字节钉＝atexit 0x6f77121f〔E-0279/E-0333 既档称谓〕·eh 向量构造 0x6f771ab4／析构 0x6f771b16〔e0231 §6／e0333 称谓 join〕")
dwv = [u32(0x6f950810 + 4 * i) for i in range(12)]
check("R5.initdw", dwv == INITDW and EXP["SIA"]["dw"] == ['0x6f950824'] and EXP["SIB"]["dw"] == ['0x6f950834'] and EXP["RGAB0"]["dw"] == ['0x6f950828'] and EXP["RGC610"]["dw"] == ['0x6f017ac9'], "静态初始化指针表项读数＝" + hl(dwv))
sb = blocks(0x6f017a80, 0x6f017ba0)
check("R5.stubband", sb == STUB_BAND, "登记桩带 cc 界分块×" + str(len(sb)) + " 全线性解码成立＝" + "｜".join(hex(a) + " " + str(b - a) + "B/" + str(c) for a, b, c, l, d in sb))

emit("")
emit("[R6] ④非标序言族 56 6a nn 8b f1 全谱表（cc 前界·nn∈{01,00}·197 项＝R216 沿留④闭合）")
emit("  全 197 项 extent 走查全净界（ret_cc 192／jmp_tail_cc 4／ret_seamless_prologue 1）＝合计 11328B；**55B/13 同形恰 156 项＝call rel32 掩码归一逐字节恒等＝R216 slot3 清理形（TSHashTable 实例清理）的模板实例族**；census＝188 项至少一通道（dw-only 167＝虚槽成员形／E8-only 12／其余 9）·9 项三通道全零（死码候选）")
emit("  imm8 分布（cc 前界全谱 223 项）＝00:22／01:175／02:4／03:2／04:3／05:2／06:3／07:1／08:1／10:6／20:2／40:1／ff:1")
ents = []
dist = {}
for name, va0, vsize, roff, rsize in secs:
    if name != ".text":
        continue
    blob = data[roff:roff + rsize]
    i = blob.find(bytes.fromhex("566a"))
    while i >= 0:
        if i + 5 <= len(blob) and blob[i + 3:i + 5] == bytes.fromhex("8bf1") and i > 0 and blob[i - 1] == 0xCC:
            x = blob[i + 2]
            dist[x] = dist.get(x, 0) + 1
            if x in (1, 0):
                ents.append(va0 + i)
        i = blob.find(bytes.fromhex("566a"), i + 1)
cm = census_multi(ents)
rows = []
for va in ents:
    sq, iend, kind = walk(va)
    e8, e9, dw = cm[va]
    rows.append((va, iend, len(sq), kind, len(e8), len(e9), len(dw)))
    emit("  " + hex(va) + " " + str(iend - va) + "B/" + str(len(sq)) + " " + kind + " E8 " + str(len(e8)) + " E9 " + str(len(e9)) + " dw " + str(len(dw)))
check("R6.rows", rows == FAMROWS, "全谱 " + str(len(rows)) + " 项 extent＋census 逐行机器对拍全符（净界 " + str(sum(1 for r in rows if r[3].startswith(CLEAN))) + "·55B/13 " + str(sum(1 for r in rows if r[1] - r[0] == 55 and r[2] == 13)) + "·归一恒等 " + str(sum(1 for r in rows if r[1] - r[0] == 55 and r[2] == 13 and norm55(r[0]) == REF_NORM)) + "）")
kinds = {}
for r in rows:
    k = r[3].rstrip("0123456789")
    kinds[k] = kinds.get(k, 0) + 1
check("R6.stats", dist == {0: 22, 1: 175, 2: 4, 3: 2, 4: 3, 5: 2, 6: 3, 7: 1, 8: 1, 16: 6, 32: 2, 64: 1, 255: 1} and (sum(1 for r in rows if r[3].startswith(CLEAN)), sum(1 for r in rows if r[1] - r[0] == 55 and r[2] == 13), sum(1 for r in rows if r[1] - r[0] == 55 and r[2] == 13 and norm55(r[0]) == REF_NORM), sum(1 for r in rows if r[4] + r[5] + r[6] > 0), sum(1 for r in rows if r[4] + r[5] + r[6] == 0), sum(r[1] - r[0] for r in rows), len(rows)) == FAMSTAT, "imm8 分布全谱 223＋族统计（净界/55B 同形/归一恒等/活跃/零引用/总字节/项数）＝" + str(FAMSTAT) + "·kinds " + str(kinds))
check("R6.multixcheck", [list(x) for x in cm[0x6f6ed970]] == [list(x) for x in census_all(0x6f6ed970)], "多目标 census 与单目标 census 对 A 体读数恒等（双实现互证）＝" + hl(cm[0x6f6ed970][2]))
check("R6.inAinB", 0x6f6ed970 in ents and 0x6f6ed9b0 in ents, "R216 A/B 入口在列（slot3 清理形 156 项之二）")

emit("")
emit("[I] 查库定谳汇总（机器读数为准）")
emit("  ① 虚表四槽语义链闭＝slot0 删节点〔call [vt+0](node) 调用形坐实〕／slot1 建节点（Storm!#401 alloc＋链挂）／slot2 表析构〔R214〕／slot3 实例清理〔R216〕＝两带虚表全表 own-body 在档")
emit("  ② 节点类析构形族＝FUN_6f6eadc0（scalar）／FUN_6f6eb6d0（deleting·SEH）／FUN_6f6eb7b0（deleting·WEUWarningHash）＝三通道全零死码候选；a640/a6d0 的可达路唯一化＝两带 slot0＋SEH 展开 stub")
emit("  ③ TSHashTable 布局初值全图闭合＝构造体对与 R216 清理体复位域逐域对合；[+0x14] 桶阵记录 {头域/桶数/桶阵基}")
emit("  ④ orch push 两站宿主＝A/B 带静态初始化登记桩（构造＋atexit(编排体)）；0x6f0d4ee0 注册站宿主＝eh 向量构造登记桩及其 atexit 析构体＝R216 沿留⑥闭合")
emit("  ⑤ R208 R19 caller 表 UNRES(0x6f6ef8a4) 销案＝宿主 FUN_6f6ef870〔本刀 R1〕")

emit("")
emit("[J] join 与沿留")
emit("  既档 join＝R216 增补八十二（A/B 清理体·vt 四槽表·a640/a6d0·caller containment 7 站·stub 第五项形）＋R214 增补八十（deleting-dtor 4b0/4e0·实例析构体 760/7f0）＋R213 增补七十九（T2/T3 桶阵拆除核·编排体 ORCHA/B·orch push 站）＋R211 增补七十七（D1/D2 摘挂核 arg==0 虚调支）＋R212 增补七十八（S1/S2 节点摘挂核）＋R208 增补七十四 §C（0x6f197ab0·caller 表）＋e0053 事实⑧（Storm!#401 alloc／#403 free 桩）＋E-0279/E-0333（atexit 称谓）＋e0231 §6／e0333（eh 向量构造/析构称谓）＋e0300 旧节登记桩称谓（0x6f017b00）＝零重证")
emit("  沿留移交（第 218 轮起·按需域窗）＝①登记桩带余八件 own-body（0x6f017a80／a90／aa0／b00／b30／b50／b70／b90〔extent 本刀块表已钉·SEQ 零在档〕）②两带 slot0/slot1 的运行期调用面（归他机·承原样）③A/B 业务名定谳（运行期面归他机·承原样）④死码候选族运行期判别（FUN_6f6eadc0／6f6eb6d0／6f6eb7b0 新增三件＋R216 四件＋FUN_6f6ea880/6f6eb410/440/ecb80/90＋ecb40/60·归他机）⑤非标序言族 55B/13 同形 156 项逐项域归容（虚表 slot3 join 全谱·按需域窗）⑥族内零引用 9 项与 E8-only 12 项 own-body（按需）＝承原样＝R215 沿留③④⑤＋R214 沿留②③＋R213 沿留③⑥＋R212 沿留②③④＋R211 沿留④＋R209 沿留⑤＋R208 沿留④⑤⑥＋R202 沿留②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 +0xb7＋R200 新增按需①④")
emit("  ＝**R216 沿留①②④⑥⑦就此闭合（③⑤承原样）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R217 节「R216 沿留①②④⑥⑦就此闭合」句核落库＝提交后收班")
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
