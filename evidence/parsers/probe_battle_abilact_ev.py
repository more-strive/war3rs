# -*- coding: utf-8 -*-
"""BATTLE-ABILACT-EV 探针：R591 沿留①②＝常驻目标对象身份（9d8c 值域：setter 通知对 vt 槽定谳＋slot34/35 协议类族 RTTI＋wf 唯一覆写）＋FUN_6f099920 三非标站宿主归容（R592）。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-abilact-ev-r592/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_battle_abilact_ev.py [--write|--check]
"""
import hashlib
import os
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/battle-abilact-ev.txt"
SUMMARY_TAG = "ABILACT"
PASS = 0
FAIL = 0


def check(name, ok):
    global PASS, FAIL
    if ok:
        PASS += 1
        print(f"[PASS] {name}")
    else:
        FAIL += 1
        print(f"[FAIL] {name}")


data = open(DLL, "rb").read()
dll_sha = hashlib.sha256(data).hexdigest()
e_lfanew = int.from_bytes(data[0x3C:0x40], "little")
nsec = int.from_bytes(data[e_lfanew + 6 : e_lfanew + 8], "little")
optsz = int.from_bytes(data[e_lfanew + 20 : e_lfanew + 22], "little")
base = int.from_bytes(data[e_lfanew + 24 + 28 : e_lfanew + 24 + 32], "little")
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i : tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode()
    vsize, va, rsize, raw = (int.from_bytes(s[k : k + 4], "little") for k in (8, 12, 16, 20))
    secs.append((name, base + va, vsize, raw, rsize))
tsec = [x for x in secs if x[0] == ".text"][0]
tva, tvsize, toff, trsize = tsec[1], tsec[2], tsec[3], tsec[4]
traw = data[toff : toff + trsize]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9", b"\x56\x8b\xf2", b"\x8b\x4c\x24", b"\x6a\xff\x68")


def v2o(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} not mapped")


def rd(va, n):
    o = v2o(va)
    return data[o : o + n]


def starts_prologue(b):
    return any(b.startswith(p) for p in PROLOGUES)


def walk(va, maxb=8192):
    off0 = v2o(va)
    ins = []
    cur = off0
    note = "maxb"
    while cur - off0 < maxb:
        a = va + (cur - off0)
        it = next(md.disasm(data[cur : cur + 16], a), None)
        if it is None:
            note = "decode-fail"
            break
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip()))
        cur += it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur : cur + 12]
            if nxt[:1] == b"\xcc":
                ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                note = f"ret+cc({ncc})" if it.mnemonic == "ret" else f"jmp+cc({ncc})"
                break
            if starts_prologue(nxt):
                note = "prologue"
                break
            j = cur
            seam = False
            for _ in range(24):
                if starts_prologue(data[j : j + 12]):
                    seam = True
                    break
                if data[j] == 0xCC:
                    break
                j += 1
            if seam:
                note = "seamless"
                break
    return ins, (va, va + (cur - off0)), note


def seq_of(ins):
    return [(hex(a), t) for a, _s, t in ins]


SITES = []
_p = 0
while True:
    _j = traw.find(b"\xe8", _p)
    if _j < 0:
        break
    _site = tva + _j
    SITES.append((_site, "e8", _site + 5 + int.from_bytes(traw[_j + 1 : _j + 5], "little", signed=True)))
    _p = _j + 1
_p = 0
while True:
    _j = traw.find(b"\xe9", _p)
    if _j < 0:
        break
    _site = tva + _j
    SITES.append((_site, "e9", _site + 5 + int.from_bytes(traw[_j + 1 : _j + 5], "little", signed=True)))
    _p = _j + 1


def callers(target):
    return [(s, k) for s, k, t in SITES if t == target]


def td_of_vt(vtva):
    b = rd(vtva - 4, 4)
    col = int.from_bytes(b, "little")
    bo = rd(col, 20)
    td = int.from_bytes(bo[12:16], "little")
    return rd(td + 8, 64).split(b"\0")[0].decode("latin1")


# ================= PIN（builder 机械注入） =================
# ---- PIN generated from recon json (zero hand-copy) ----
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SETTER_SEQ = [
    ('0x6f09cf40', 'push esi'),
    ('0x6f09cf41', 'mov esi, ecx'),
    ('0x6f09cf43', 'mov ecx, dword ptr [0x6fbb9d8c]'),
    ('0x6f09cf49', 'cmp esi, ecx'),
    ('0x6f09cf4b', 'je 0x6f09cf6e'),
    ('0x6f09cf4d', 'test ecx, ecx'),
    ('0x6f09cf4f', 'je 0x6f09cf59'),
    ('0x6f09cf51', 'mov eax, dword ptr [ecx]'),
    ('0x6f09cf53', 'call dword ptr [eax + 0x8c]'),
    ('0x6f09cf59', 'mov dword ptr [0x6fbb9d8c], esi'),
    ('0x6f09cf5f', 'test esi, esi'),
    ('0x6f09cf61', 'je 0x6f09cf6e'),
    ('0x6f09cf63', 'mov eax, dword ptr [esi]'),
    ('0x6f09cf65', 'mov ecx, esi'),
    ('0x6f09cf67', 'pop esi'),
    ('0x6f09cf68', 'jmp dword ptr [eax + 0x88]'),
]
SETTER_EXT = ["0x6f09cf40", "0x6f09cf6e"]
SETTER_NOTE = "seamless"
SLOT33_SEQ = [
    ('0x6f09b7f0', 'push ebp'),
    ('0x6f09b7f1', 'mov ebp, esp'),
    ('0x6f09b7f3', 'push esi'),
    ('0x6f09b7f4', 'mov esi, ecx'),
    ('0x6f09b7f6', 'cmp dword ptr [esi + 0x2c], 0'),
    ('0x6f09b7fa', 'jne 0x6f09b829'),
    ('0x6f09b7fc', 'push edi'),
    ('0x6f09b7fd', 'mov edi, dword ptr [ebp + 8]'),
    ('0x6f09b800', 'cmp dword ptr [0x6fbb9d8c], esi'),
    ('0x6f09b806', 'jne 0x6f09b80e'),
    ('0x6f09b808', 'push edi'),
    ('0x6f09b809', 'call 0x6f09cd50'),
    ('0x6f09b80e', 'mov esi, dword ptr [esi + 0x1c]'),
    ('0x6f09b811', 'test esi, esi'),
    ('0x6f09b813', 'jle 0x6f09b828'),
    ('0x6f09b815', 'mov ecx, dword ptr [esi + 0xc]'),
    ('0x6f09b818', 'push edi'),
    ('0x6f09b819', 'mov eax, dword ptr [ecx]'),
    ('0x6f09b81b', 'call dword ptr [eax + 0x84]'),
    ('0x6f09b821', 'mov esi, dword ptr [esi + 8]'),
    ('0x6f09b824', 'test esi, esi'),
    ('0x6f09b826', 'jg 0x6f09b815'),
    ('0x6f09b828', 'pop edi'),
    ('0x6f09b829', 'pop esi'),
    ('0x6f09b82a', 'pop ebp'),
    ('0x6f09b82b', 'ret 4'),
]
SLOT33_EXT = ["0x6f09b7f0", "0x6f09b82e"]
CD50_SEQ = [
    ('0x6f09cd50', 'push ebp'),
    ('0x6f09cd51', 'mov ebp, esp'),
    ('0x6f09cd53', 'call 0x6f0ca010'),
    ('0x6f09cd58', 'test eax, eax'),
    ('0x6f09cd5a', 'je 0x6f09cd6d'),
    ('0x6f09cd5c', 'push 1'),
    ('0x6f09cd5e', 'mov ecx, eax'),
    ('0x6f09cd60', 'call 0x6f0ca020'),
    ('0x6f09cd65', 'mov ecx, eax'),
    ('0x6f09cd67', 'pop ebp'),
    ('0x6f09cd68', 'jmp 0x6f0c9830'),
    ('0x6f09cd6d', 'pop ebp'),
    ('0x6f09cd6e', 'ret 4'),
]
CD50_EXT = ["0x6f09cd50", "0x6f09cd71"]
CD50_CALLERS = ['0x6f09b809', '0x6f09b83b', '0x6f09b865', '0x6f0c1904']
BASE34_SEQ = [
    ('0x6f0beac0', 'push esi'),
    ('0x6f0beac1', 'mov esi, ecx'),
    ('0x6f0beac3', 'call 0x6f09b830'),
    ('0x6f0beac8', 'push 0x10'),
    ('0x6f0beaca', 'mov ecx, esi'),
    ('0x6f0beacc', 'call 0x6f0be2d0'),
    ('0x6f0bead1', 'push 0x40090066'),
    ('0x6f0bead6', 'mov ecx, esi'),
    ('0x6f0bead8', 'call 0x6f0566d0'),
    ('0x6f0beadd', 'test eax, eax'),
    ('0x6f0beadf', 'je 0x6f0beb01'),
    ('0x6f0beae1', 'mov dword ptr [0x6fb664f4], 0x40090066'),
    ('0x6f0beaeb', 'mov ecx, esi'),
    ('0x6f0beaed', 'mov dword ptr [0x6fb664fc], 1'),
    ('0x6f0beaf7', 'mov eax, dword ptr [esi]'),
    ('0x6f0beaf9', 'push 0x6fb664ec'),
    ('0x6f0beafe', 'call dword ptr [eax + 0x10]'),
    ('0x6f0beb01', 'pop esi'),
    ('0x6f0beb02', 'ret'),
]
BASE34_EXT = ["0x6f0beac0", "0x6f0beb03"]
BASE35_SEQ = [
    ('0x6f0beb10', 'push esi'),
    ('0x6f0beb11', 'mov esi, ecx'),
    ('0x6f0beb13', 'call 0x6f09b860'),
    ('0x6f0beb18', 'push 0x10'),
    ('0x6f0beb1a', 'mov ecx, esi'),
    ('0x6f0beb1c', 'call 0x6f0bf2f0'),
    ('0x6f0beb21', 'push 0x40090066'),
    ('0x6f0beb26', 'mov ecx, esi'),
    ('0x6f0beb28', 'call 0x6f0566d0'),
    ('0x6f0beb2d', 'test eax, eax'),
    ('0x6f0beb2f', 'je 0x6f0beb51'),
    ('0x6f0beb31', 'mov dword ptr [0x6fb664f4], 0x40090066'),
    ('0x6f0beb3b', 'mov ecx, esi'),
    ('0x6f0beb3d', 'mov dword ptr [0x6fb664fc], 0'),
    ('0x6f0beb47', 'mov eax, dword ptr [esi]'),
    ('0x6f0beb49', 'push 0x6fb664ec'),
    ('0x6f0beb4e', 'call dword ptr [eax + 0x10]'),
    ('0x6f0beb51', 'pop esi'),
    ('0x6f0beb52', 'ret'),
]
BASE35_EXT = ["0x6f0beb10", "0x6f0beb53"]
WF34_SEQ = [
    ('0x6f3679a0', 'push ebp'),
    ('0x6f3679a1', 'mov ebp, esp'),
    ('0x6f3679a3', 'sub esp, 8'),
    ('0x6f3679a6', 'push ebx'),
    ('0x6f3679a7', 'mov ebx, ecx'),
    ('0x6f3679a9', 'xor edx, edx'),
    ('0x6f3679ab', 'xor ecx, ecx'),
    ('0x6f3679ad', 'call 0x6f34f3a0'),
    ('0x6f3679b2', 'mov dword ptr [ebp - 4], eax'),
    ('0x6f3679b5', 'test eax, eax'),
    ('0x6f3679b7', 'je 0x6f367a77'),
    ('0x6f3679bd', 'cmp dword ptr [eax + 0x1ac], 0'),
    ('0x6f3679c4', 'je 0x6f367a77'),
    ('0x6f3679ca', 'mov ecx, dword ptr [eax + 0x220]'),
    ('0x6f3679d0', 'push esi'),
    ('0x6f3679d1', 'mov esi, dword ptr [eax + 0x210]'),
    ('0x6f3679d7', 'push edi'),
    ('0x6f3679d8', 'mov dword ptr [ebp - 8], ecx'),
    ('0x6f3679db', 'push ecx'),
    ('0x6f3679dc', 'mov ecx, eax'),
    ('0x6f3679de', 'call 0x6f350bb0'),
    ('0x6f3679e3', 'push esi'),
    ('0x6f3679e4', 'mov esi, dword ptr [ebp - 4]'),
    ('0x6f3679e7', 'mov edi, eax'),
    ('0x6f3679e9', 'mov ecx, esi'),
    ('0x6f3679eb', 'call 0x6f350bb0'),
    ('0x6f3679f0', 'test edi, edi'),
    ('0x6f3679f2', 'je 0x6f367a11'),
    ('0x6f3679f4', 'mov ecx, dword ptr [ebp - 8]'),
    ('0x6f3679f7', 'push 1'),
    ('0x6f3679f9', 'call 0x6f3c3370'),
    ('0x6f3679fe', 'mov ecx, dword ptr [ebx + 0x250]'),
    ('0x6f367a04', 'test ecx, ecx'),
    ('0x6f367a06', 'je 0x6f367a45'),
    ('0x6f367a08', 'push 0'),
    ('0x6f367a0a', 'call 0x6f3c36b0'),
    ('0x6f367a0f', 'jmp 0x6f367a45'),
    ('0x6f367a11', 'test eax, eax'),
    ('0x6f367a13', 'je 0x6f367a58'),
    ('0x6f367a15', 'mov ecx, ebx'),
    ('0x6f367a17', 'call 0x6f368d60'),
    ('0x6f367a1c', 'cmp dword ptr [ebx + 0x2f8], 0'),
    ('0x6f367a23', 'jne 0x6f367a32'),
    ('0x6f367a25', 'cmp dword ptr [ebx + 0x300], -1'),
    ('0x6f367a2c', 'jne 0x6f367a32'),
    ('0x6f367a2e', 'xor eax, eax'),
    ('0x6f367a30', 'jmp 0x6f367a37'),
    ('0x6f367a32', 'mov eax, 1'),
    ('0x6f367a37', 'test eax, eax'),
    ('0x6f367a39', 'je 0x6f367a58'),
    ('0x6f367a3b', 'mov dword ptr [ebx + 0x2fc], 1'),
    ('0x6f367a45', 'push 0'),
    ('0x6f367a47', 'mov ecx, esi'),
    ('0x6f367a49', 'call 0x6f0ca020'),
    ('0x6f367a4e', 'mov ecx, eax'),
    ('0x6f367a50', 'mov edx, dword ptr [eax]'),
    ('0x6f367a52', 'call dword ptr [edx + 0xd0]'),
    ('0x6f367a58', 'mov ecx, ebx'),
    ('0x6f367a5a', 'mov dword ptr [ebx + 0x1c4], 1'),
    ('0x6f367a64', 'call 0x6f09b830'),
    ('0x6f367a69', 'mov ecx, ebx'),
    ('0x6f367a6b', 'call 0x6f3697c0'),
    ('0x6f367a70', 'pop edi'),
    ('0x6f367a71', 'pop esi'),
    ('0x6f367a72', 'pop ebx'),
    ('0x6f367a73', 'mov esp, ebp'),
    ('0x6f367a75', 'pop ebp'),
    ('0x6f367a76', 'ret'),
    ('0x6f367a77', 'mov ecx, ebx'),
    ('0x6f367a79', 'call 0x6f09b830'),
    ('0x6f367a7e', 'pop ebx'),
    ('0x6f367a7f', 'mov esp, ebp'),
    ('0x6f367a81', 'pop ebp'),
    ('0x6f367a82', 'ret'),
]
WF34_EXT = ["0x6f3679a0", "0x6f367a83"]
WF35_SEQ = [
    ('0x6f367a90', 'push esi'),
    ('0x6f367a91', 'mov esi, ecx'),
    ('0x6f367a93', 'xor edx, edx'),
    ('0x6f367a95', 'push edi'),
    ('0x6f367a96', 'xor ecx, ecx'),
    ('0x6f367a98', 'call 0x6f34f3a0'),
    ('0x6f367a9d', 'mov edi, eax'),
    ('0x6f367a9f', 'test edi, edi'),
    ('0x6f367aa1', 'je 0x6f367b2e'),
    ('0x6f367aa7', 'cmp dword ptr [edi + 0x1ac], 0'),
    ('0x6f367aae', 'je 0x6f367b2e'),
    ('0x6f367ab0', 'push 0'),
    ('0x6f367ab2', 'mov ecx, edi'),
    ('0x6f367ab4', 'call 0x6f0ca020'),
    ('0x6f367ab9', 'test eax, eax'),
    ('0x6f367abb', 'je 0x6f367ace'),
    ('0x6f367abd', 'mov edx, dword ptr [eax]'),
    ('0x6f367abf', 'mov ecx, eax'),
    ('0x6f367ac1', 'call dword ptr [edx + 0xd4]'),
    ('0x6f367ac7', 'mov ecx, esi'),
    ('0x6f367ac9', 'call 0x6f36d1a0'),
    ('0x6f367ace', 'cmp dword ptr [esi + 0x2f8], 0'),
    ('0x6f367ad5', 'jne 0x6f367ae0'),
    ('0x6f367ad7', 'cmp dword ptr [esi + 0x300], -1'),
    ('0x6f367ade', 'je 0x6f367aea'),
    ('0x6f367ae0', 'mov dword ptr [esi + 0x2fc], 0'),
    ('0x6f367aea', 'push ebx'),
    ('0x6f367aeb', 'mov ebx, dword ptr [edi + 0x220]'),
    ('0x6f367af1', 'mov ecx, edi'),
    ('0x6f367af3', 'push ebx'),
    ('0x6f367af4', 'call 0x6f350bb0'),
    ('0x6f367af9', 'test eax, eax'),
    ('0x6f367afb', 'je 0x6f367b10'),
    ('0x6f367afd', 'push 0'),
    ('0x6f367aff', 'mov ecx, ebx'),
    ('0x6f367b01', 'mov dword ptr [esi + 0x248], 0'),
    ('0x6f367b0b', 'call 0x6f3c3370'),
    ('0x6f367b10', 'mov ecx, esi'),
    ('0x6f367b12', 'call 0x6f36c240'),
    ('0x6f367b17', 'push 0'),
    ('0x6f367b19', 'push 0'),
    ('0x6f367b1b', 'push 0'),
    ('0x6f367b1d', 'mov ecx, esi'),
    ('0x6f367b1f', 'call 0x6f369810'),
    ('0x6f367b24', 'pop ebx'),
    ('0x6f367b25', 'pop edi'),
    ('0x6f367b26', 'mov ecx, esi'),
    ('0x6f367b28', 'pop esi'),
    ('0x6f367b29', 'jmp 0x6f09b860'),
    ('0x6f367b2e', 'pop edi'),
    ('0x6f367b2f', 'pop esi'),
    ('0x6f367b30', 'ret'),
]
WF35_EXT = ["0x6f367a90", "0x6f367b31"]
N9920_SEQ = [
    ('0x6f099920', 'push ebp'),
    ('0x6f099921', 'mov ebp, esp'),
    ('0x6f099923', 'movss xmm0, dword ptr [ebp + 8]'),
    ('0x6f099928', 'xor edx, edx'),
    ('0x6f09992a', 'push ecx'),
    ('0x6f09992b', 'movss dword ptr [esp], xmm0'),
    ('0x6f099930', 'xor ecx, ecx'),
    ('0x6f099932', 'push 0'),
    ('0x6f099934', 'call 0x6f09be30'),
    ('0x6f099939', 'pop ebp'),
    ('0x6f09993a', 'ret 4'),
]
N9920_EXT = ["0x6f099920", "0x6f09993d"]
N9920_CALLERS = ['0x6f1c2ce1', '0x6f2b5041', '0x6f359ec4', '0x6f7033f3']
HOSTB_SEQ = [
    ('0x6f1c2c70', 'call 0x6f2c1100'),
    ('0x6f1c2c75', 'cmp eax, 0xc'),
    ('0x6f1c2c78', 'jne 0x6f1c2cf9'),
    ('0x6f1c2c7a', 'push edi'),
    ('0x6f1c2c7b', 'call 0x6f2c10f0'),
    ('0x6f1c2c80', 'mov edi, eax'),
    ('0x6f1c2c82', 'test edi, edi'),
    ('0x6f1c2c84', 'je 0x6f1c2cf8'),
    ('0x6f1c2c86', 'mov ecx, dword ptr [0x6fbe4230]'),
    ('0x6f1c2c8c', 'push esi'),
    ('0x6f1c2c8d', 'lea esi, [ecx + 0x3e]'),
    ('0x6f1c2c90', 'call 0x6f154d30'),
    ('0x6f1c2c95', 'cmp esi, eax'),
    ('0x6f1c2c97', 'jb 0x6f1c2cf7'),
    ('0x6f1c2c99', 'mov cl, byte ptr [0x6fb68a70]'),
    ('0x6f1c2c9f', 'mov dword ptr [0x6fbe4230], esi'),
    ('0x6f1c2ca5', 'cmp cl, 0x10'),
    ('0x6f1c2ca8', 'jae 0x6f1c2cae'),
    ('0x6f1c2caa', 'xor al, al'),
    ('0x6f1c2cac', 'jmp 0x6f1c2cb1'),
    ('0x6f1c2cae', 'lea eax, [ecx - 0x10]'),
    ('0x6f1c2cb1', 'cmp al, cl'),
    ('0x6f1c2cb3', 'je 0x6f1c2cf7'),
    ('0x6f1c2cb5', 'mov byte ptr [0x6fb68a70], al'),
    ('0x6f1c2cba', 'movzx eax, al'),
    ('0x6f1c2cbd', 'push ecx'),
    ('0x6f1c2cbe', 'mov ecx, edi'),
    ('0x6f1c2cc0', 'movd xmm0, eax'),
    ('0x6f1c2cc4', 'cvtdq2ps xmm0, xmm0'),
    ('0x6f1c2cc7', 'mulss xmm0, dword ptr [0x6f95be14]'),
    ('0x6f1c2ccf', 'movss dword ptr [esp], xmm0'),
    ('0x6f1c2cd4', 'call 0x6f2b4d50'),
    ('0x6f1c2cd9', 'push ecx'),
    ('0x6f1c2cda', 'mov dword ptr [esp], 0'),
    ('0x6f1c2ce1', 'call 0x6f099920'),
    ('0x6f1c2ce6', 'call 0x6f139800'),
    ('0x6f1c2ceb', 'pop esi'),
    ('0x6f1c2cec', 'mov ecx, 1'),
    ('0x6f1c2cf1', 'pop edi'),
    ('0x6f1c2cf2', 'jmp 0x6f0e3770'),
    ('0x6f1c2cf7', 'pop esi'),
    ('0x6f1c2cf8', 'pop edi'),
    ('0x6f1c2cf9', 'ret'),
]
HOSTB_EXT = ["0x6f1c2c70", "0x6f1c2cfa"]
HOSTB_NOTE = "ret+cc(6)"
HOSTB_CALLERS = ['0x6f1c214f', '0x6f1c2183']
HOSTC_SEQ = [
    ('0x6f359e83', 'xor ecx, ecx'),
    ('0x6f359e85', 'call 0x6f34f3a0'),
    ('0x6f359e8a', 'mov esi, eax'),
    ('0x6f359e8c', 'test esi, esi'),
    ('0x6f359e8e', 'je 0x6f359eda'),
    ('0x6f359e90', 'mov ecx, esi'),
    ('0x6f359e92', 'call 0x6f350a70'),
    ('0x6f359e97', 'test eax, eax'),
    ('0x6f359e99', 'je 0x6f359eda'),
    ('0x6f359e9b', 'cmp dword ptr [esi + 0x1ac], 0'),
    ('0x6f359ea2', 'je 0x6f359eda'),
    ('0x6f359ea4', 'mov ecx, dword ptr [esi + 0x228]'),
    ('0x6f359eaa', 'test ecx, ecx'),
    ('0x6f359eac', 'je 0x6f359eb3'),
    ('0x6f359eae', 'call 0x6f3b5bc0'),
    ('0x6f359eb3', 'call 0x6f0e2df0'),
    ('0x6f359eb8', 'test eax, eax'),
    ('0x6f359eba', 'je 0x6f359ed3'),
    ('0x6f359ebc', 'push ecx'),
    ('0x6f359ebd', 'mov dword ptr [esp], 0'),
    ('0x6f359ec4', 'call 0x6f099920'),
    ('0x6f359ec9', 'mov ecx, 1'),
    ('0x6f359ece', 'call 0x6f0e3770'),
    ('0x6f359ed3', 'mov eax, 1'),
    ('0x6f359ed8', 'pop esi'),
    ('0x6f359ed9', 'ret'),
    ('0x6f359eda', 'xor eax, eax'),
    ('0x6f359edc', 'pop esi'),
    ('0x6f359edd', 'ret'),
]
HOSTC_EXT = ["0x6f359e83", "0x6f359ede"]
HOSTF_SEQ = [
    ('0x6f7033a0', 'push ebx'),
    ('0x6f7033a1', 'push esi'),
    ('0x6f7033a2', 'push edi'),
    ('0x6f7033a3', 'mov esi, ecx'),
    ('0x6f7033a5', 'call 0x6f154d30'),
    ('0x6f7033aa', 'mov ecx, eax'),
    ('0x6f7033ac', 'call 0x6f154940'),
    ('0x6f7033b1', 'call 0x6f154930'),
    ('0x6f7033b6', 'mov ebx, eax'),
    ('0x6f7033b8', 'mov edi, ebx'),
    ('0x6f7033ba', 'sub edi, dword ptr [0x6fbed460]'),
    ('0x6f7033c0', 'cmp edi, esi'),
    ('0x6f7033c2', 'jbe 0x6f703408'),
    ('0x6f7033c4', 'call 0x6f0e2df0'),
    ('0x6f7033c9', 'test eax, eax'),
    ('0x6f7033cb', 'je 0x6f703408'),
    ('0x6f7033cd', 'movd xmm0, edi'),
    ('0x6f7033d1', 'cvtdq2pd xmm0, xmm0'),
    ('0x6f7033d5', 'shr edi, 0x1f'),
    ('0x6f7033d8', 'push ecx'),
    ('0x6f7033d9', 'addsd xmm0, qword ptr [edi*8 + 0x6f9517c0]'),
    ('0x6f7033e2', 'cvtpd2ps xmm0, xmm0'),
    ('0x6f7033e6', 'divss xmm0, dword ptr [0x6f95668c]'),
    ('0x6f7033ee', 'movss dword ptr [esp], xmm0'),
    ('0x6f7033f3', 'call 0x6f099920'),
    ('0x6f7033f8', 'mov ecx, 1'),
    ('0x6f7033fd', 'call 0x6f0e3770'),
    ('0x6f703402', 'mov dword ptr [0x6fbed460], ebx'),
    ('0x6f703408', 'pop edi'),
    ('0x6f703409', 'pop esi'),
    ('0x6f70340a', 'pop ebx'),
    ('0x6f70340b', 'ret'),
]
HOSTF_EXT = ["0x6f7033a0", "0x6f70340c"]
FN139800_EXT = ["0x6f139800", "0x6f139833"]
WF34_VTS = [('0x6f98dcd0', '.?AVCWorldFrameWar3@@')]
WF35_VTS = [('0x6f98dcd0', '.?AVCWorldFrameWar3@@')]
BASE35_VT_NAMES = ['.?AVCBattleNetChatActionMenu@@', '.?AVCBattleNetChatEditBox@@', '.?AVCBattleNetClanMateListBox@@', '.?AVCBattleNetClanPane@@', '.?AVCBattleNetFriendsListBox@@', '.?AVCBattleNetFriendsPane@@', '.?AVCBattleNetIconSelectBox@@', '.?AVCBattleNetNewsBox@@', '.?AVCBattleNetProfileListBox@@', '.?AVCBattleNetStatusBox@@', '.?AVCBattleNetUserListBox@@', '.?AVCButtonFrame@@', '.?AVCCampaignListBox@@', '.?AVCChatDisplay@@', '.?AVCChatEditBox@@', '.?AVCCheckBox@@', '.?AVCCheckListBox@@', '.?AVCControl@@', '.?AVCEditBox@@', '.?AVCLeaderboardList@@', '.?AVCListBox@@', '.?AVCListBoxItem@@', '.?AVCListBoxWar3@@', '.?AVCListButton@@', '.?AVCMapList@@', '.?AVCMapPreferenceBox@@', '.?AVCMenu@@', '.?AVCMultiboardList@@', '.?AVCPopupMenu@@', '.?AVCPortraitButton@@', '.?AVCQuestItemList@@', '.?AVCQuestList@@', '.?AVCRadioGroup@@', '.?AVCScrollBar@@', '.?AVCSlashChatBox@@', '.?AVCSlider@@', '.?AVCTeamColorMenu@@', '.?AVCTextArea@@', '.?AVCTextButtonFrame@@', '.?AVCTextFrame@@', '.?AVCTimerTextFrame@@']
WRITE_C7 = ['0x6f099077', '0x6f09bf6b']
WRITE_89 = ['0x6f09cf59']
SETTER_CALLERS = ['0x6f09bf4e']


# ================= 运行时重算对拍 =================
check("dll sha256", dll_sha == DLL_SHA)

ins, ext, note = walk(0x6F09CF40)
check("setter 6f09cf40 extent", [hex(ext[0]), hex(ext[1])] == SETTER_EXT)
check("setter note", note == SETTER_NOTE)
check("setter seq", seq_of(ins) == SETTER_SEQ)

ins, ext, note = walk(0x6F09B7F0)
check("slot33 6f09b7f0 extent", [hex(ext[0]), hex(ext[1])] == SLOT33_EXT)
check("slot33 seq", seq_of(ins) == SLOT33_SEQ)

ins, ext, note = walk(0x6F09CD50)
check("cd50 extent", [hex(ext[0]), hex(ext[1])] == CD50_EXT)
check("cd50 seq", seq_of(ins) == CD50_SEQ)
check("cd50 callers 4", sorted(hex(s) for s, _k in callers(0x6F09CD50)) == sorted(CD50_CALLERS))

ins, ext, note = walk(0x6F0BEAC0)
check("slot34 base extent", [hex(ext[0]), hex(ext[1])] == BASE34_EXT)
check("slot34 base seq", seq_of(ins) == BASE34_SEQ)
ins, ext, note = walk(0x6F0BEB10)
check("slot35 base extent", [hex(ext[0]), hex(ext[1])] == BASE35_EXT)
check("slot35 base seq", seq_of(ins) == BASE35_SEQ)

ins, ext, note = walk(0x6F3679A0)
check("wf slot34 extent", [hex(ext[0]), hex(ext[1])] == WF34_EXT)
check("wf slot34 seq", seq_of(ins) == WF34_SEQ)
ins, ext, note = walk(0x6F367A90)
check("wf slot35 extent", [hex(ext[0]), hex(ext[1])] == WF35_EXT)
check("wf slot35 seq", seq_of(ins) == WF35_SEQ)

ins, ext, note = walk(0x6F099920)
check("n9920 extent", [hex(ext[0]), hex(ext[1])] == N9920_EXT)
check("n9920 seq", seq_of(ins) == N9920_SEQ)
check("n9920 callers 4", sorted(hex(s) for s, _k in callers(0x6F099920)) == sorted(N9920_CALLERS))

ins, ext, note = walk(0x6F1C2C70)
check("hostB extent", [hex(ext[0]), hex(ext[1])] == HOSTB_EXT)
check("hostB note", note == HOSTB_NOTE)
check("hostB seq", seq_of(ins) == HOSTB_SEQ)
check("hostB callers 2", sorted(hex(s) for s, _k in callers(0x6F1C2C70)) == sorted(HOSTB_CALLERS))

ins, ext, note = walk(0x6F359E83)
check("hostC extent", [hex(ext[0]), hex(ext[1])] == HOSTC_EXT)
check("hostC seq", seq_of(ins) == HOSTC_SEQ)

ins, ext, note = walk(0x6F7033A0)
check("hostF extent", [hex(ext[0]), hex(ext[1])] == HOSTF_EXT)
check("hostF seq", seq_of(ins) == HOSTF_SEQ)
check("hostF zero direct callers", callers(0x6F7033A0) == [])
check("hostC zero direct callers", callers(0x6F359E83) == [])

_ins, ext, note = walk(0x6F139800)
check("fn139800 extent", [hex(ext[0]), hex(ext[1])] == FN139800_EXT)


def vt_scan(fnv, off):
    tgt = fnv.to_bytes(4, "little")
    res = []
    for nm, sva, v, raw, rs in secs:
        if nm != ".rdata":
            continue
        blob = data[raw : raw + min(rs, v)]
        p = 0
        while True:
            j = blob.find(tgt, p)
            if j < 0:
                break
            addr = sva + j
            if addr >= sva + off:
                res.append(addr - off)
            p = j + 1
    return res


wf34_found = vt_scan(0x6F3679A0, 0x88)
wf35_found = vt_scan(0x6F367A90, 0x8C)
check("wf slot34 unique vt", sorted(hex(v) for v in wf34_found) == sorted(v for v, _n in WF34_VTS))
check("wf slot35 unique vt", sorted(hex(v) for v in wf35_found) == sorted(v for v, _n in WF35_VTS))
check("wf vts name CWorldFrameWar3", td_of_vt(wf34_found[0]) == ".?AVCWorldFrameWar3@@")
check("wf34/35 same vt", wf34_found == wf35_found)

base35_found = vt_scan(0x6F0BEB10, 0x8C)
names = sorted(td_of_vt(v) for v in base35_found)
check("base35 vt family 41", len(base35_found) == 41 and names == BASE35_VT_NAMES)

c7, c89 = [], []
tgt = (0x6FBB9D8C).to_bytes(4, "little")
p = 0
while True:
    j = traw.find(b"\xc7\x05" + tgt, p)
    if j < 0:
        break
    c7.append(hex(tva + j))
    p = j + 1
p = 0
while True:
    j = traw.find(b"\x89", p)
    if j < 0:
        break
    if traw[j + 1] in (0x0D, 0x15, 0x25, 0x35, 0x3D) and traw[j + 2 : j + 6] == tgt:
        c89.append(hex(tva + j))
    p = j + 1
check("writes 9d8c c7 2 stations", c7 == sorted(WRITE_C7))
check("writes 9d8c 89reg 1 station", c89 == sorted(WRITE_89))
check("setter caller unique 0x6f09bf4e", [hex(s) for s, _k in callers(0x6F09CF40)] == sorted(SETTER_CALLERS))

vtf = 0x6F95B9DC
check("vt slot34=base34 fn", int.from_bytes(rd(vtf + 0x88, 4), "little") == 0x6F0BEAC0)
check("vt slot35=base35 fn", int.from_bytes(rd(vtf + 0x8C, 4), "little") == 0x6F0BEB10)
check("vt slot33=0x6f09b7f0", int.from_bytes(rd(vtf + 0x84, 4), "little") == 0x6F09B7F0)
wvf = 0x6F98DCD0
check("wf vt slot34 override", int.from_bytes(rd(wvf + 0x88, 4), "little") == 0x6F3679A0)
check("wf vt slot35 override", int.from_bytes(rd(wvf + 0x8C, 4), "little") == 0x6F367A90)
check("wf vt slot33 inherit", int.from_bytes(rd(wvf + 0x84, 4), "little") == 0x6F09B7F0)

print(f"\n{PASS} passed, {FAIL} failed")
if FAIL:
    sys.exit(1)

if "--write" in sys.argv:
    out = []
    out.append("== BATTLE-ABILACT-EV 摘要（R591 沿留①②·R592） ==")
    out.append("")
    out.append("== G1 ①常驻目标对象身份（9d8c 值域） ==")
    out.append("setter FUN_6f09cf40 own-body [%s,%s) 46B/16 %s：notify 对 vt 槽定谳（旧!=0 call [旧vt+0x8c]=slot35 停用 -> mov [9d8c],新 -> 新!=0 尾跳 [新vt+0x88]=slot34 激活；esi=fastcall arg0）" % (SETTER_EXT[0], SETTER_EXT[1], SETTER_NOTE))
    out.append("setter caller E8 恰 1 站 0x6f09bf4e（R591 既档复验）；9d8c 写方普查恰 3 站 {c7:0x6f099077 拆除体清 0/0x6f09bf6b 复位驱动清 0 + 89:0x6f09cf59 setter}（e0335 EV3 既档 join）")
    out.append("slot33 单例比较体 0x6f09b7f0 [%s,%s) 62B/26 ret+cc(2)：[this+0x2c] 门 + 9d8c==this -> FUN_6f09cd50 + [this+0x1c] 子链递归 [子件vt+0x84]（slot33 递归广播）" % tuple(SLOT33_EXT))
    out.append("FUN_6f09cd50 [%s,%s) 33B/13 ret+cc(12) 接管者释放原语（0x6f0ca010 查询 -> 0x6f0ca020(1) -> 尾跳 0x6f0c9830）caller 4 站（slot33 广播 0x6f09b809/slot34 基类 0x6f09b83b/slot35 基类 0x6f09b865/0x6f0c1904 e0094 域）" % tuple(CD50_EXT))
    out.append("slot34/35 基类默认双件 0x6f0beac0/0x6f0beb10（67B/19 各）：0x40090066 事件发射（0x6fb664f4=0x40090066 + 0x6fb664fc=1/0 + push 0x6fb664ec -> [vt+0x10] slot4 fire 入口）＝e0325 既档 join")
    out.append("slot34/35 协议类族：基类默认承载 41 vt＝CControl 族（CControl/CTextFrame/CButtonFrame/CSlider/CScrollBar/CCheckBox/CListBoxItem/CListBox/CEditBox/CRadioGroup/CTextButtonFrame/CListButton/CMenu/CPopupMenu/CChatDisplay/CTextArea＋War3 域 CListBoxWar3/CBattleNet* 系/CChatEditBox/CPortraitButton/CLeaderboardList/CQuestList/CQuestItemList/CMultiboardList/CTeamColorMenu/CCampaignListBox/CTimerTextFrame/CSlashChatBox/CCheckListBox/CMapList/CMapPreferenceBox 等·RTTI 名单全表在 PIN）；CWorldFrameWar3 vt 0x6f98dcd0 唯一覆写 slot34/35（全镜像 vt 扫描恰 1）")
    out.append("wf slot34 激活 0x6f3679a0 227B/74：CGameUI getter 0x6f34f3a0 -> [+0x1ac] 门 -> [+0x210]/[+0x220] -> 0x6f350bb0 x2 -> 0x6f3c3370(1)/0x6f3c36b0(0) -> [ebx+0x250] 门 -> 0x6f368d60 -> [ebx+0x2f8]/[ebx+0x300] 门 -> [ebx+0x2fc]=1")
    out.append("wf slot35 停用 0x6f367a90 161B/52：CGameUI getter -> [+0x1ac] 门 -> 0x6f0ca020(0) -> [edx+0xd4] -> 0x6f36d1a0 -> [ebx+0x2fc]=0")
    out.append("拆除体 FUN_6f098f50 通知槽形全钉：9d88->[vt+0x74](slot29·e0325 join)/9d8c->[vt+0x8c](slot35)/9d90->[vt+0x94](slot37)/9d94->[vt+0xa0](slot40)")
    out.append("身份定谳：9d8c 值域＝帧树 CControl 系帧对象（slot33/34/35 接管者协议类族 42 vt）·每帧驱动链（FUN_6f09be30 -> FUN_6f0996e0 slot10 点测试命中帧 -> setter）写入·CWorldFrameWar3 唯一覆写变体")
    out.append("")
    out.append("== G2 ②FUN_6f099920 三非标站宿主归容 ==")
    out.append("FUN_6f099920 own-body [%s,%s) 29B/11 ret+cc(3)：float 包装（movss arg0 -> FUN_6f09be30(0,0,{0,arg0})）；caller E8 恰 4 复验（0x6f2b5041/0x6f1c2ce1/0x6f359ec4/0x6f7033f3）" % tuple(N9920_EXT))
    out.append("宿主 B FUN_6f1c2c70 [%s,%s) 138B/43 ret+cc(6) E8=6 E9=2：q2 walker 域驱动体（0x6f2c1100==0xc 门 -> 0x6f2c10f0 -> 0x6fbe4230/0x6fb68a70 节流对（e0213-camera/e0231 既档 join） -> 0x10 环递减 x [0x6f95be14] -> 0x6f2b4d50（e0340 TeamSetup alpha 广播 join） -> FUN_6f099920(0) -> 0x6f139800（e0291 事实①链逐位 join：0x6f13a9b0 门 x2/0x6f1380a0/0x6f138210 q2 walker/计数复位 0x6fbc6bac/0x6fbc6bbc） -> FUN_6f0e3770(1) 尾调）caller 2 站（0x6f1c214f/0x6f1c2183）同宿主 0x6f1c1f23＝e0213-camera/e0231 既档相机主泵" % tuple(HOSTB_EXT))
    out.append("宿主 C FUN_6f359e83 [%s,%s) 91B/29 ret+cc(2) E8=6 E9=0：UI 域门控重置体（CGameUI getter 0x6f34f3a0 -> 0x6f350a70 -> [esi+0x1ac] 门 -> [esi+0x228] 门 -> 0x6f3b5bc0 thunk -> 0x6f0e2df0（e0238 帧泵 join） -> FUN_6f099920(0) -> FUN_6f0e3770(1) -> 返 1）零直调＝表项驱动沿留声明" % tuple(HOSTC_EXT))
    out.append("宿主 F FUN_6f7033a0 [%s,%s) 108B/32 ret+cc(4) E8=6 E9=0：时间差泵（0x6f154930/0x6f154940/0x6f154d30 时钟三元组（e0302/e0326 seqclock join） -> [0x6fbed460] 差值门（新钉全局） -> 0x6f0e2df0 -> float(差/[0x6f95668c]) -> FUN_6f099920(arg) -> FUN_6f0e3770(1) -> 存时间戳）零直调＝表项驱动沿留声明" % tuple(HOSTF_EXT))
    out.append("caller 谱 4/4 全归容＝R591 沿留②闭（0x6f2b5041 ∈ 0x6f2b4fd0 net 域 167B＝R591 既档归容 join）")
    out.append("")
    out.append("== 语义归判（业务名不发明·承既档域词） ==")
    out.append("9d8c 接管者＝e0244 事实③勘误既档语义（capture->takeover->active 生效序）·slot34/35 通知对＝e0335 EV3 既档 slot34/35 称谓 join·0x40090066 事件发射双件＝e0325 既档 join·q2 walker 域＝e0291 既档·相机主泵＝e0213-camera/e0231 既档·TeamSetup alpha＝e0340 既档")
    out.append("")
    out.append("== 沿留移交（R593 起·按需域窗） ==")
    out.append("①0x6f1c1f23 相机主泵 own-body（大体·域窗按需）②0x6f359e83/0x6f7033a0 零直调通道的表项驱动源（沿留声明）③slot33 广播 arg0 语义（0x40090066 载荷域）④0x6fbed460 初始化写方（新钉全局·沿留）⑤wf slot34 0x6f3c3370/0x6f3c36b0 支域 own-body（e0333/e0262 既档 callee·按需）⑥运行期件＝R585 UNPROVEN 承原样（他机）")
    out.append("")
    out.append("== provenance ==")
    out.append("探针 evidence/parsers/probe_battle_abilact_ev.py（builder .local/battle-abilact-ev-r592/ gen_probe.py <- recon1/recon1b/recon2/recon2c json 机械注入·零手抄）；DLL sha256 " + dll_sha)
    summary = "\n".join(out) + "\n"
    existed = os.path.exists(SUMMARY)
    if existed:
        old = open(SUMMARY, "rb").read()
        if old != summary.encode("utf-8"):
            print("[WARN] summary bytes differ from disk — --write regenerating")
    open(SUMMARY, "wb").write(summary.encode("utf-8"))
    import hashlib as _h

    print("SUMMARY sha256", _h.sha256(summary.encode("utf-8")).hexdigest(), "bytes", len(summary.encode("utf-8")))
