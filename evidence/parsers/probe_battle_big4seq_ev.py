# -*- coding: utf-8 -*-
"""BATTLE-BIG4SEQ-EV probe: battle ledger R622 = R621 leftover 2 = four long bodies own-body
full SEQ transcription + caller census live join + callee registry face.

PIN values below were machine-read from Game.dll by the builder
(.local/battle-big4seq-ev-r622/gen_probe.py); runtime recomputes everything and compares.
Zero bridge, zero execution, read-only file access.
Usage: python -I probe_battle_big4seq_ev.py [--write|--check]
"""
import hashlib
import json
import re
import struct
import sys
from pathlib import Path

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/battle-big4seq-ev.txt"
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
nsec = int.from_bytes(data[e_lfanew + 6: e_lfanew + 8], "little")
optsz = int.from_bytes(data[e_lfanew + 20: e_lfanew + 22], "little")
base = int.from_bytes(data[e_lfanew + 24 + 28: e_lfanew + 24 + 32], "little")
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i: tbl + 40 * (i + 1)]
    nm = s[0:8].rstrip(b"\0").decode()
    vsize, va, rsize, raw = (int.from_bytes(s[k: k + 4], "little") for k in (8, 12, 16, 20))
    secs.append((nm, base + va, vsize, raw, rsize))


def v2o(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    return None


def sec_of(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + v:
            return nm
    return None


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9")


def walk(va, maxb=16384):
    off0 = v2o(va)
    ins = []
    cur = off0
    note = "maxb"
    while cur - off0 < maxb:
        a = va + (cur - off0)
        it = next(md.disasm(data[cur: cur + 16], a), None)
        if it is None:
            note = "decode-fail"
            break
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip()))
        cur += it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur: cur + 12]
            if nxt[:1] == b"\xcc":
                ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                note = f"ret+cc({ncc})" if it.mnemonic == "ret" else f"jmp+cc({ncc})"
                break
            j = cur
            seam = False
            for _ in range(24):
                if any(data[j: j + 3] == p for p in PROLOGUES):
                    seam = True
                    break
                if data[j] == 0xCC:
                    break
                j += 1
            if seam:
                note = "seamless"
                break
    return ins, note, cur


PIN = json.loads(r"""{"dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a", "bodies": {"0x6f568130": {"start": 1867940144, "end": 1867940574, "nbytes": 430, "insns": 153, "boundary": "ret+cc(2)", "sha": "6afb74db3ef3f76fbbbb123e51911a617397a15b1601e3a97d77a38de5fe4d83", "head8": "558bec83ec305356", "seq": [[1867940144, 1, "push ebp"], [1867940145, 2, "mov ebp, esp"], [1867940147, 3, "sub esp, 0x30"], [1867940150, 1, "push ebx"], [1867940151, 1, "push esi"], [1867940152, 2, "mov esi, ecx"], [1867940154, 1, "push edi"], [1867940155, 3, "mov edi, dword ptr [esi + 0x30]"], [1867940158, 6, "mov ebx, dword ptr [esi + 0xa0]"], [1867940164, 3, "mov dword ptr [ebp - 0xc], ebx"], [1867940167, 2, "test edi, edi"], [1867940169, 2, "jne 0x6f568152"], [1867940171, 5, "call 0x6f038ae0"], [1867940176, 2, "mov edi, eax"], [1867940178, 2, "mov edx, dword ptr [edi]"], [1867940180, 3, "lea eax, [ebp - 0x30]"], [1867940183, 1, "push eax"], [1867940184, 2, "mov ecx, edi"], [1867940186, 6, "call dword ptr [edx + 0xb8]"], [1867940192, 2, "mov ecx, eax"], [1867940194, 5, "call 0x6f03b720"], [1867940199, 3, "mov eax, dword ptr [ebp - 0x30]"], [1867940202, 2, "push 1"], [1867940204, 2, "push 1"], [1867940206, 3, "mov dword ptr [ebp - 0x18], eax"], [1867940209, 3, "mov eax, dword ptr [ebp - 0x2c]"], [1867940212, 2, "push 0"], [1867940214, 3, "mov dword ptr [ebp - 0x14], eax"], [1867940217, 3, "mov eax, dword ptr [ebp - 0x28]"], [1867940220, 2, "push 0"], [1867940222, 3, "mov dword ptr [ebp - 0x10], eax"], [1867940225, 7, "mov dword ptr [ebp - 0x1c], 0"], [1867940232, 7, "mov dword ptr [ebp - 0x20], 0"], [1867940239, 7, "mov dword ptr [ebp - 0x24], 0"], [1867940246, 7, "mov dword ptr [ebp - 4], 0"], [1867940253, 5, "call 0x6f3f8250"], [1867940258, 1, "push eax"], [1867940259, 2, "mov ecx, edi"], [1867940261, 5, "call 0x6f46f440"], [1867940266, 3, "mov dword ptr [ebp - 8], eax"], [1867940269, 2, "test eax, eax"], [1867940271, 2, "je 0x6f5681cc"], [1867940273, 3, "lea ecx, [ebp - 0x24]"], [1867940276, 1, "push ecx"], [1867940277, 2, "mov ecx, eax"], [1867940279, 5, "call 0x6f3f9f00"], [1867940284, 2, "test eax, eax"], [1867940286, 3, "lea ecx, [ebp - 0x24]"], [1867940289, 5, "mov eax, 0"], [1867940294, 3, "cmove ecx, eax"], [1867940297, 3, "mov dword ptr [ebp - 4], ecx"], [1867940300, 2, "mov ecx, ebx"], [1867940302, 5, "call 0x6f65b3c0"], [1867940307, 2, "xor ecx, ecx"], [1867940309, 2, "mov edx, ebx"], [1867940311, 3, "cmp eax, 0x10"], [1867940314, 3, "mov eax, dword ptr [ebp - 4]"], [1867940317, 3, "sete cl"], [1867940320, 1, "push ecx"], [1867940321, 1, "push eax"], [1867940322, 3, "lea eax, [ebp - 0x18]"], [1867940325, 2, "mov ecx, edi"], [1867940327, 1, "push eax"], [1867940328, 5, "call 0x6f650cb0"], [1867940333, 2, "test eax, eax"], [1867940335, 2, "jne 0x6f568239"], [1867940337, 1, "push eax"], [1867940338, 2, "xor edx, edx"], [1867940340, 3, "lea ecx, [eax + 0x49]"], [1867940343, 5, "call 0x6f3589e0"], [1867940348, 2, "mov ecx, esi"], [1867940350, 5, "call 0x6f400650"], [1867940355, 2, "mov ecx, ebx"], [1867940357, 5, "call 0x6f64e680"], [1867940362, 2, "mov edx, eax"], [1867940364, 3, "lea ecx, [ebp - 4]"], [1867940367, 5, "call 0x6f053b90"], [1867940372, 3, "lea eax, [ebp - 4]"], [1867940375, 2, "mov ecx, esi"], [1867940377, 1, "push eax"], [1867940378, 5, "call 0x6f415410"], [1867940383, 3, "lea eax, [ebp - 0xc]"], [1867940386, 2, "mov ecx, edi"], [1867940388, 1, "push eax"], [1867940389, 5, "call 0x6f64e630"], [1867940394, 1, "push eax"], [1867940395, 2, "mov ecx, esi"], [1867940397, 5, "call 0x6f4193c0"], [1867940402, 1, "pop edi"], [1867940403, 1, "pop esi"], [1867940404, 1, "pop ebx"], [1867940405, 2, "mov esp, ebp"], [1867940407, 1, "pop ebp"], [1867940408, 1, "ret"], [1867940409, 2, "push -1"], [1867940411, 2, "push 0"], [1867940413, 5, "push 0x404"], [1867940418, 5, "push 0x6fbb81d4"], [1867940423, 3, "lea eax, [ebp - 0x14]"], [1867940426, 2, "mov ecx, edi"], [1867940428, 1, "push eax"], [1867940429, 3, "lea eax, [ebp - 0x18]"], [1867940432, 1, "push eax"], [1867940433, 2, "mov eax, dword ptr [edi]"], [1867940435, 6, "call dword ptr [eax + 0xec]"], [1867940441, 2, "mov edx, ebx"], [1867940443, 2, "mov ecx, eax"], [1867940445, 5, "call 0x6f65a140"], [1867940450, 2, "mov ebx, eax"], [1867940452, 2, "test ebx, ebx"], [1867940454, 2, "je 0x6f56829a"], [1867940456, 7, "or dword ptr [ebx + 0x64], 0x300"], [1867940463, 2, "mov ecx, ebx"], [1867940465, 5, "call 0x6f673710"], [1867940470, 2, "push 0"], [1867940472, 2, "push 1"], [1867940474, 2, "push 0"], [1867940476, 2, "xor edx, edx"], [1867940478, 2, "mov ecx, ebx"], [1867940480, 5, "call 0x6f35a010"], [1867940485, 1, "push ebx"], [1867940486, 2, "mov ecx, edi"], [1867940488, 5, "call 0x6f65fed0"], [1867940493, 3, "mov ecx, dword ptr [ebp - 8]"], [1867940496, 2, "test ecx, ecx"], [1867940498, 2, "je 0x6f56829a"], [1867940500, 1, "push ebx"], [1867940501, 5, "call 0x6f40bfe0"], [1867940506, 2, "mov ecx, esi"], [1867940508, 5, "call 0x6f400650"], [1867940513, 7, "cmp dword ptr [esi + 0x9c], 1"], [1867940520, 2, "jne 0x6f5682b3"], [1867940522, 2, "mov ecx, edi"], [1867940524, 5, "call 0x6f358c90"], [1867940529, 2, "jmp 0x6f5682c4"], [1867940531, 2, "mov eax, dword ptr [esi]"], [1867940533, 2, "mov ecx, esi"], [1867940535, 2, "push 1"], [1867940537, 2, "push 0"], [1867940539, 3, "push dword ptr [ebp - 0xc]"], [1867940542, 6, "call dword ptr [eax + 0x334]"], [1867940548, 2, "mov eax, dword ptr [esi]"], [1867940550, 2, "mov ecx, esi"], [1867940552, 2, "push 0"], [1867940554, 6, "call dword ptr [eax + 0x340]"], [1867940560, 2, "mov ecx, esi"], [1867940562, 5, "call 0x6f3e4860"], [1867940567, 1, "pop edi"], [1867940568, 1, "pop esi"], [1867940569, 1, "pop ebx"], [1867940570, 2, "mov esp, ebp"], [1867940572, 1, "pop ebp"], [1867940573, 1, "ret"]], "stop": 5666526}, "0x6f5871d0": {"start": 1868067280, "end": 1868067588, "nbytes": 308, "insns": 115, "boundary": "ret+cc(12)", "sha": "a4d7caa2f52ebb52d6f4fd4c6a135ddb9e2fc3986e363aa4728b9d5afaa92385", "head8": "558bec83ec0c538b", "seq": [[1868067280, 1, "push ebp"], [1868067281, 2, "mov ebp, esp"], [1868067283, 3, "sub esp, 0xc"], [1868067286, 1, "push ebx"], [1868067287, 2, "mov ebx, ecx"], [1868067289, 1, "push esi"], [1868067290, 1, "push edi"], [1868067291, 5, "mov edi, 1"], [1868067296, 6, "mov eax, dword ptr [ebx + 0x9c]"], [1868067302, 6, "mov esi, dword ptr [ebx + 0xbc]"], [1868067308, 3, "mov dword ptr [ebp - 0xc], eax"], [1868067311, 3, "lea ecx, [eax - 1]"], [1868067314, 3, "mov eax, dword ptr [ebp + 8]"], [1868067317, 3, "mov dword ptr [ebp - 4], ecx"], [1868067320, 2, "cmp eax, ecx"], [1868067322, 2, "jge 0x6f58723d"], [1868067324, 2, "mov edx, edi"], [1868067326, 2, "mov ecx, eax"], [1868067328, 3, "mov edi, dword ptr [ebp - 4]"], [1868067331, 2, "rol edx, cl"], [1868067333, 3, "lea ecx, [eax + 0x28]"], [1868067336, 3, "lea ecx, [ebx + ecx*4]"], [1868067339, 2, "sub edi, eax"], [1868067341, 3, "lea ecx, [ecx]"], [1868067344, 3, "lea eax, [ecx + 4]"], [1868067347, 3, "mov dword ptr [ebp - 8], eax"], [1868067350, 2, "mov eax, dword ptr [eax]"], [1868067352, 2, "mov dword ptr [ecx], eax"], [1868067354, 2, "mov eax, edx"], [1868067356, 2, "rol eax, 1"], [1868067358, 2, "test esi, eax"], [1868067360, 2, "je 0x6f587226"], [1868067362, 2, "or esi, edx"], [1868067364, 2, "jmp 0x6f58722a"], [1868067366, 2, "not edx"], [1868067368, 2, "and esi, edx"], [1868067370, 3, "mov ecx, dword ptr [ebp - 8]"], [1868067373, 2, "mov edx, eax"], [1868067375, 1, "dec edi"], [1868067376, 2, "jne 0x6f587210"], [1868067378, 3, "mov eax, dword ptr [ebp + 8]"], [1868067381, 5, "mov edi, 1"], [1868067386, 3, "mov ecx, dword ptr [ebp - 4]"], [1868067389, 3, "mov edx, dword ptr [ebp - 0xc]"], [1868067392, 2, "shl edi, cl"], [1868067394, 2, "not edi"], [1868067396, 2, "and edi, esi"], [1868067398, 11, "mov dword ptr [ebx + edx*4 + 0x9c], 0"], [1868067409, 6, "mov dword ptr [ebx + 0xbc], edi"], [1868067415, 2, "test eax, eax"], [1868067417, 6, "jne 0x6f5872fb"], [1868067423, 3, "mov edi, dword ptr [ebx + 0x30]"], [1868067426, 2, "test edi, edi"], [1868067428, 2, "jne 0x6f58726f"], [1868067430, 2, "mov ecx, ebx"], [1868067432, 5, "call 0x6f038ae0"], [1868067437, 2, "mov edi, eax"], [1868067439, 7, "cmp dword ptr [ebx + 0xa0], 0"], [1868067446, 2, "mov ecx, edi"], [1868067448, 2, "je 0x6f587293"], [1868067450, 2, "mov esi, dword ptr [ebx]"], [1868067452, 5, "call 0x6f66e6e0"], [1868067457, 1, "push eax"], [1868067458, 2, "mov ecx, ebx"], [1868067460, 6, "call dword ptr [esi + 0x348]"], [1868067466, 1, "pop edi"], [1868067467, 1, "pop esi"], [1868067468, 1, "pop ebx"], [1868067469, 2, "mov esp, ebp"], [1868067471, 1, "pop ebp"], [1868067472, 3, "ret 4"], [1868067475, 2, "push 0"], [1868067477, 2, "push 0"], [1868067479, 2, "push 0"], [1868067481, 2, "push 0"], [1868067483, 5, "call 0x6f46f180"], [1868067488, 2, "push 1"], [1868067490, 2, "push 0"], [1868067492, 2, "mov ecx, ebx"], [1868067494, 5, "call 0x6f3e9fa0"], [1868067499, 2, "push 0"], [1868067501, 2, "mov ecx, edi"], [1868067503, 5, "call 0x6f46f270"], [1868067508, 2, "push 1"], [1868067510, 2, "push 1"], [1868067512, 2, "push 0"], [1868067514, 2, "push 0"], [1868067516, 5, "push 0x416d6963"], [1868067521, 2, "mov ecx, edi"], [1868067523, 5, "call 0x6f46f440"], [1868067528, 2, "test eax, eax"], [1868067530, 2, "je 0x6f5872d7"], [1868067532, 2, "push 1"], [1868067534, 2, "push 0"], [1868067536, 2, "mov ecx, eax"], [1868067538, 5, "call 0x6f3e9fa0"], [1868067543, 2, "push 0x25"], [1868067545, 2, "mov ecx, edi"], [1868067547, 5, "call 0x6f6776c0"], [1868067552, 2, "mov eax, dword ptr [edi]"], [1868067554, 2, "mov ecx, edi"], [1868067556, 2, "push 1"], [1868067558, 2, "push 0"], [1868067560, 2, "push 4"], [1868067562, 6, "mov eax, dword ptr [eax + 0x8c]"], [1868067568, 2, "call eax"], [1868067570, 2, "mov ecx, ebx"], [1868067572, 2, "fstp st(0)"], [1868067574, 5, "call 0x6f3e4860"], [1868067579, 1, "pop edi"], [1868067580, 1, "pop esi"], [1868067581, 1, "pop ebx"], [1868067582, 2, "mov esp, ebp"], [1868067584, 1, "pop ebp"], [1868067585, 3, "ret 4"]], "stop": 5793540}, "0x6f3e0540": {"start": 1866335552, "end": 1866336123, "nbytes": 571, "insns": 182, "boundary": "ret+cc(5)", "sha": "5ee9564a8b13e45cfbaa73d2d6e1bb1e104f43589532122a4c56c64d599a6a6d", "head8": "558bec6aff68305b", "seq": [[1866335552, 1, "push ebp"], [1866335553, 2, "mov ebp, esp"], [1866335555, 2, "push -1"], [1866335557, 5, "push 0x6f8e5b30"], [1866335562, 6, "mov eax, dword ptr fs:[0]"], [1866335568, 1, "push eax"], [1866335569, 3, "sub esp, 0x14"], [1866335572, 1, "push ebx"], [1866335573, 1, "push esi"], [1866335574, 1, "push edi"], [1866335575, 5, "mov eax, dword ptr [0x6fb6a774]"], [1866335580, 2, "xor eax, ebp"], [1866335582, 1, "push eax"], [1866335583, 3, "lea eax, [ebp - 0xc]"], [1866335586, 6, "mov dword ptr fs:[0], eax"], [1866335592, 2, "mov ebx, ecx"], [1866335594, 5, "mov eax, dword ptr [0x6fbe4238]"], [1866335599, 3, "mov dword ptr [ebp - 0x18], eax"], [1866335602, 3, "mov eax, dword ptr [ebx + 0x30]"], [1866335605, 2, "test eax, eax"], [1866335607, 2, "jne 0x6f3e057e"], [1866335609, 5, "call 0x6f038ae0"], [1866335614, 2, "mov ecx, eax"], [1866335616, 5, "call 0x6f668890"], [1866335621, 2, "mov edx, dword ptr [ebx]"], [1866335623, 2, "mov edi, eax"], [1866335625, 2, "push 0"], [1866335627, 2, "mov ecx, ebx"], [1866335629, 3, "mov dword ptr [ebp - 0x10], edi"], [1866335632, 4, "movzx eax, byte ptr [edi + 0x30]"], [1866335636, 3, "mov dword ptr [ebp - 0x14], eax"], [1866335639, 6, "call dword ptr [edx + 0x32c]"], [1866335645, 2, "xor esi, esi"], [1866335647, 3, "mov dword ptr [ebp - 0x1c], eax"], [1866335650, 3, "mov dword ptr [ebp - 0x20], esi"], [1866335653, 3, "mov dword ptr [ebp - 4], esi"], [1866335656, 3, "cmp dword ptr [ebp + 0x10], esi"], [1866335659, 2, "je 0x6f3e05d9"], [1866335661, 5, "call 0x6f667470"], [1866335666, 2, "mov edi, eax"], [1866335668, 3, "mov eax, dword ptr [ebp + 0x10]"], [1866335671, 2, "mov ecx, eax"], [1866335673, 2, "mov edx, dword ptr [eax]"], [1866335675, 3, "call dword ptr [edx + 0x1c]"], [1866335678, 2, "mov edx, edi"], [1866335680, 2, "mov ecx, eax"], [1866335682, 5, "call 0x6f02fbf0"], [1866335687, 3, "mov edi, dword ptr [ebp - 0x10]"], [1866335690, 2, "test eax, eax"], [1866335692, 2, "je 0x6f3e05d9"], [1866335694, 3, "mov eax, dword ptr [ebp + 0x10]"], [1866335697, 2, "mov esi, eax"], [1866335699, 3, "mov dword ptr [ebp - 0x20], esi"], [1866335702, 3, "inc dword ptr [eax + 4]"], [1866335705, 7, "mov dword ptr [ebp - 4], 1"], [1866335712, 2, "test esi, esi"], [1866335714, 6, "je 0x6f3e074a"], [1866335720, 3, "mov edx, dword ptr [esi + 0x10]"], [1866335723, 3, "mov ecx, dword ptr [esi + 0xc]"], [1866335726, 5, "call 0x6f037350"], [1866335731, 2, "test eax, eax"], [1866335733, 6, "je 0x6f3e074a"], [1866335739, 2, "xor ecx, ecx"], [1866335741, 7, "cmp dword ptr [eax + 0xc], 0x2b61676c"], [1866335748, 3, "sete cl"], [1866335751, 2, "xor edx, edx"], [1866335753, 2, "test ecx, ecx"], [1866335755, 3, "cmovne edx, eax"], [1866335758, 2, "test edx, edx"], [1866335760, 6, "je 0x6f3e074a"], [1866335766, 4, "cmp dword ptr [edx + 0x20], 0"], [1866335770, 6, "jne 0x6f3e074a"], [1866335776, 3, "mov eax, dword ptr [ebp + 8]"], [1866335779, 5, "cmp eax, 0xd0009"], [1866335784, 2, "jne 0x6f3e064d"], [1866335786, 4, "cmp dword ptr [ebp - 0x1c], 0"], [1866335790, 2, "je 0x6f3e066a"], [1866335792, 3, "push dword ptr [ebp + 0xc]"], [1866335795, 3, "mov ecx, dword ptr [ebp - 0x18]"], [1866335798, 3, "push dword ptr [ebp - 0x14]"], [1866335801, 5, "call 0x6f1cce70"], [1866335806, 2, "test eax, eax"], [1866335808, 6, "je 0x6f3e074a"], [1866335814, 2, "xor edi, edi"], [1866335816, 5, "jmp 0x6f3e074f"], [1866335821, 5, "cmp eax, 0xd0047"], [1866335826, 2, "je 0x6f3e067f"], [1866335828, 5, "cmp eax, 0xd003b"], [1866335833, 2, "jb 0x6f3e066a"], [1866335835, 5, "cmp eax, 0xd0046"], [1866335840, 2, "ja 0x6f3e066a"], [1866335842, 6, "lea edi, [eax - 0xd003b]"], [1866335848, 2, "jmp 0x6f3e0689"], [1866335850, 3, "push dword ptr [ebp + 0x14]"], [1866335853, 2, "mov ecx, ebx"], [1866335855, 3, "push dword ptr [ebp + 0xc]"], [1866335858, 1, "push eax"], [1866335859, 5, "call 0x6f3df550"], [1866335864, 2, "mov edi, eax"], [1866335866, 5, "jmp 0x6f3e074f"], [1866335871, 1, "push esi"], [1866335872, 2, "mov ecx, edi"], [1866335874, 5, "call 0x6f247c70"], [1866335879, 2, "mov edi, eax"], [1866335881, 3, "cmp edi, -1"], [1866335884, 6, "je 0x6f3e074a"], [1866335890, 3, "push dword ptr [ebp + 0xc]"], [1866335893, 3, "mov ecx, dword ptr [ebp - 0x18]"], [1866335896, 3, "push dword ptr [ebp - 0x14]"], [1866335899, 5, "call 0x6f1cce70"], [1866335904, 2, "test eax, eax"], [1866335906, 6, "je 0x6f3e074a"], [1866335912, 3, "mov eax, dword ptr [ebp - 0x10]"], [1866335915, 6, "cmp edi, dword ptr [eax + 0x2b0]"], [1866335921, 6, "jae 0x6f3e074a"], [1866335927, 1, "push edi"], [1866335928, 2, "mov ecx, eax"], [1866335930, 5, "call 0x6f247c30"], [1866335935, 3, "mov dword ptr [ebp + 0xc], eax"], [1866335938, 2, "test eax, eax"], [1866335940, 6, "je 0x6f3e074a"], [1866335946, 3, "cmp eax, dword ptr [ebp + 0x10]"], [1866335949, 2, "jne 0x6f3e074a"], [1866335951, 3, "mov ecx, dword ptr [ebp - 0x10]"], [1866335954, 1, "push edi"], [1866335955, 5, "call 0x6f23e5e0"], [1866335960, 2, "test eax, eax"], [1866335962, 2, "jne 0x6f3e06e1"], [1866335964, 3, "lea edi, [eax + 0x15]"], [1866335967, 2, "jmp 0x6f3e074f"], [1866335969, 3, "push dword ptr [ebp + 0xc]"], [1866335972, 2, "mov ecx, ebx"], [1866335974, 5, "call 0x6f3dcbd0"], [1866335979, 2, "mov edi, eax"], [1866335981, 2, "test edi, edi"], [1866335983, 2, "jne 0x6f3e074f"], [1866335985, 3, "mov edi, dword ptr [ebp + 0xc]"], [1866335988, 3, "mov ecx, dword ptr [edi + 0x30]"], [1866335991, 5, "call 0x6f662960"], [1866335996, 3, "mov dword ptr [ebp + 0x10], eax"], [1866335999, 2, "test eax, eax"], [1866336001, 2, "je 0x6f3e0723"], [1866336003, 3, "mov ecx, dword ptr [ebp - 0x10]"], [1866336006, 5, "call 0x6f247d20"], [1866336011, 3, "mov edi, dword ptr [ebp + 0x10]"], [1866336014, 2, "add edi, eax"], [1866336016, 5, "call 0x6f029ec0"], [1866336021, 2, "cmp edi, eax"], [1866336023, 2, "jle 0x6f3e0720"], [1866336025, 5, "mov edi, 7"], [1866336030, 2, "jmp 0x6f3e074f"], [1866336032, 3, "mov edi, dword ptr [ebp + 0xc]"], [1866336035, 4, "cmp dword ptr [ebp - 0x1c], 0"], [1866336039, 6, "jne 0x6f3e0646"], [1866336045, 3, "push dword ptr [edi + 0x30]"], [1866336048, 2, "mov eax, dword ptr [ebx]"], [1866336050, 2, "mov ecx, ebx"], [1866336052, 3, "push dword ptr [ebp - 0x10]"], [1866336055, 6, "call dword ptr [eax + 0x310]"], [1866336061, 2, "test eax, eax"], [1866336063, 6, "jne 0x6f3e0646"], [1866336069, 3, "lea edi, [eax + 3]"], [1866336072, 2, "jmp 0x6f3e074f"], [1866336074, 5, "mov edi, 0xdd"], [1866336079, 7, "mov dword ptr [ebp - 4], 0xffffffff"], [1866336086, 2, "test esi, esi"], [1866336088, 2, "je 0x6f3e0765"], [1866336090, 3, "dec dword ptr [esi + 4]"], [1866336093, 2, "jne 0x6f3e0765"], [1866336095, 2, "mov edx, dword ptr [esi]"], [1866336097, 2, "mov ecx, esi"], [1866336099, 2, "call dword ptr [edx]"], [1866336101, 2, "mov eax, edi"], [1866336103, 3, "mov ecx, dword ptr [ebp - 0xc]"], [1866336106, 7, "mov dword ptr fs:[0], ecx"], [1866336113, 1, "pop ecx"], [1866336114, 1, "pop edi"], [1866336115, 1, "pop esi"], [1866336116, 1, "pop ebx"], [1866336117, 2, "mov esp, ebp"], [1866336119, 1, "pop ebp"], [1866336120, 3, "ret 0x10"]], "stop": 4062075}, "0x6f408360": {"start": 1866498912, "end": 1866499514, "nbytes": 602, "insns": 249, "boundary": "ret+cc(6)", "sha": "3739c68384a4d6f05e549dfb1eaa74c91aa9f7633dd7c7aaaf903944aafc9181", "head8": "558bec538b5d0856", "seq": [[1866498912, 1, "push ebp"], [1866498913, 2, "mov ebp, esp"], [1866498915, 1, "push ebx"], [1866498916, 3, "mov ebx, dword ptr [ebp + 8]"], [1866498919, 1, "push esi"], [1866498920, 1, "push edi"], [1866498921, 2, "mov edi, ecx"], [1866498923, 3, "mov esi, dword ptr [ebx + 8]"], [1866498926, 6, "lea eax, [esi - 0xd0144]"], [1866498932, 3, "cmp eax, 0x7a"], [1866498935, 6, "ja 0x6f408436"], [1866498941, 7, "movzx eax, byte ptr [eax + 0x6f4084f8]"], [1866498948, 7, "jmp dword ptr [eax*4 + 0x6f4084d0]"], [1866498955, 5, "call 0x6f3fc700"], [1866498960, 1, "pop edi"], [1866498961, 1, "pop esi"], [1866498962, 5, "mov eax, 1"], [1866498967, 1, "pop ebx"], [1866498968, 1, "pop ebp"], [1866498969, 3, "ret 4"], [1866498972, 5, "call 0x6f4053a0"], [1866498977, 1, "pop edi"], [1866498978, 1, "pop esi"], [1866498979, 5, "mov eax, 1"], [1866498984, 1, "pop ebx"], [1866498985, 1, "pop ebp"], [1866498986, 3, "ret 4"], [1866498989, 1, "push ebx"], [1866498990, 5, "call 0x6f41adf0"], [1866498995, 1, "pop edi"], [1866498996, 1, "pop esi"], [1866498997, 5, "mov eax, 1"], [1866499002, 1, "pop ebx"], [1866499003, 1, "pop ebp"], [1866499004, 3, "ret 4"], [1866499007, 1, "push ebx"], [1866499008, 5, "call 0x6f41a200"], [1866499013, 1, "pop edi"], [1866499014, 1, "pop esi"], [1866499015, 5, "mov eax, 1"], [1866499020, 1, "pop ebx"], [1866499021, 1, "pop ebp"], [1866499022, 3, "ret 4"], [1866499025, 2, "mov eax, dword ptr [edi]"], [1866499027, 1, "push ebx"], [1866499028, 6, "call dword ptr [eax + 0x3a0]"], [1866499034, 1, "pop edi"], [1866499035, 1, "pop esi"], [1866499036, 5, "mov eax, 1"], [1866499041, 1, "pop ebx"], [1866499042, 1, "pop ebp"], [1866499043, 3, "ret 4"], [1866499046, 2, "push 1"], [1866499048, 5, "call 0x6f3dde90"], [1866499053, 1, "pop edi"], [1866499054, 1, "pop esi"], [1866499055, 5, "mov eax, 1"], [1866499060, 1, "pop ebx"], [1866499061, 1, "pop ebp"], [1866499062, 3, "ret 4"], [1866499065, 2, "push 1"], [1866499067, 5, "call 0x6f3edc40"], [1866499072, 1, "pop edi"], [1866499073, 1, "pop esi"], [1866499074, 5, "mov eax, 1"], [1866499079, 1, "pop ebx"], [1866499080, 1, "pop ebp"], [1866499081, 3, "ret 4"], [1866499084, 2, "mov eax, dword ptr [edi]"], [1866499086, 2, "push 1"], [1866499088, 6, "call dword ptr [eax + 0x39c]"], [1866499094, 1, "pop edi"], [1866499095, 1, "pop esi"], [1866499096, 5, "mov eax, 1"], [1866499101, 1, "pop ebx"], [1866499102, 1, "pop ebp"], [1866499103, 3, "ret 4"], [1866499106, 2, "mov eax, dword ptr [edi]"], [1866499108, 6, "call dword ptr [eax + 0x3a8]"], [1866499114, 1, "pop edi"], [1866499115, 1, "pop esi"], [1866499116, 5, "mov eax, 1"], [1866499121, 1, "pop ebx"], [1866499122, 1, "pop ebp"], [1866499123, 3, "ret 4"], [1866499126, 2, "mov eax, dword ptr [edi]"], [1866499128, 6, "call dword ptr [eax + 0x314]"], [1866499134, 2, "test eax, eax"], [1866499136, 2, "je 0x6f408467"], [1866499138, 2, "mov eax, dword ptr [edi]"], [1866499140, 2, "mov ecx, edi"], [1866499142, 6, "call dword ptr [eax + 0x368]"], [1866499148, 2, "cmp esi, eax"], [1866499150, 2, "jne 0x6f408467"], [1866499152, 2, "mov eax, dword ptr [edi]"], [1866499154, 2, "mov ecx, edi"], [1866499156, 1, "push ebx"], [1866499157, 6, "call dword ptr [eax + 0x330]"], [1866499163, 1, "pop edi"], [1866499164, 1, "pop esi"], [1866499165, 5, "mov eax, 1"], [1866499170, 1, "pop ebx"], [1866499171, 1, "pop ebp"], [1866499172, 3, "ret 4"], [1866499175, 2, "mov eax, dword ptr [edi]"], [1866499177, 2, "mov ecx, edi"], [1866499179, 6, "call dword ptr [eax + 0x348]"], [1866499185, 2, "cmp esi, eax"], [1866499187, 2, "jne 0x6f4084bf"], [1866499189, 2, "mov eax, dword ptr [edi]"], [1866499191, 2, "mov ecx, edi"], [1866499193, 6, "call dword ptr [eax + 0x348]"], [1866499199, 2, "mov edx, dword ptr [edi]"], [1866499201, 2, "mov ecx, edi"], [1866499203, 2, "mov esi, eax"], [1866499205, 6, "call dword ptr [edx + 0x308]"], [1866499211, 2, "cmp esi, eax"], [1866499213, 2, "je 0x6f4084bf"], [1866499215, 2, "mov eax, dword ptr [edi]"], [1866499217, 2, "mov ecx, edi"], [1866499219, 6, "call dword ptr [eax + 0x348]"], [1866499225, 2, "mov edx, dword ptr [edi]"], [1866499227, 2, "mov ecx, edi"], [1866499229, 2, "mov esi, eax"], [1866499231, 6, "call dword ptr [edx + 0x318]"], [1866499237, 2, "cmp esi, eax"], [1866499239, 2, "je 0x6f4084bf"], [1866499241, 2, "mov eax, dword ptr [edi]"], [1866499243, 2, "mov ecx, edi"], [1866499245, 6, "call dword ptr [eax + 0x378]"], [1866499251, 1, "pop edi"], [1866499252, 1, "pop esi"], [1866499253, 5, "mov eax, 1"], [1866499258, 1, "pop ebx"], [1866499259, 1, "pop ebp"], [1866499260, 3, "ret 4"], [1866499263, 1, "push ebx"], [1866499264, 2, "mov ecx, edi"], [1866499266, 5, "call 0x6f4065e0"], [1866499271, 1, "pop edi"], [1866499272, 1, "pop esi"], [1866499273, 1, "pop ebx"], [1866499274, 1, "pop ebp"], [1866499275, 3, "ret 4"], [1866499278, 2, "mov edi, edi"], [1866499280, 6, "rol dword ptr [ebx - 0x7c5290c0], 1"], [1866499286, 1, "inc eax"], [1866499287, 1, "outsd dx, dword ptr [esi]"], [1866499288, 5, "mov edi, 0x8b6f4083"], [1866499293, 4, "add dword ptr [eax + 0x6f], -0x64"], [1866499297, 4, "add dword ptr [eax + 0x6f], -0x1a"], [1866499301, 4, "add dword ptr [eax + 0x6f], -7"], [1866499305, 4, "add dword ptr [eax + 0x6f], 0xc"], [1866499309, 3, "test byte ptr [eax + 0x6f], al"], [1866499312, 7, "and al, byte ptr [eax + eax*2 + 0x4084366f]"], [1866499319, 1, "outsd dx, dword ptr [esi]"], [1866499320, 2, "add byte ptr [ecx], cl"], [1866499322, 2, "or dword ptr [ecx], ecx"], [1866499324, 2, "or dword ptr [ecx], ecx"], [1866499326, 2, "or dword ptr [ecx], ecx"], [1866499328, 2, "or dword ptr [ecx], ecx"], [1866499330, 2, "or dword ptr [ecx], ecx"], [1866499332, 2, "or dword ptr [ecx], ecx"], [1866499334, 2, "or dword ptr [ecx], ecx"], [1866499336, 2, "or dword ptr [ecx], ecx"], [1866499338, 2, "or dword ptr [ecx], ecx"], [1866499340, 2, "or dword ptr [ecx], ecx"], [1866499342, 2, "or dword ptr [ecx], ecx"], [1866499344, 2, "or dword ptr [ecx], ecx"], [1866499346, 2, "or dword ptr [ecx], eax"], [1866499348, 2, "add cl, byte ptr [ecx]"], [1866499350, 2, "or dword ptr [ecx], ecx"], [1866499352, 2, "or dword ptr [ecx], ecx"], [1866499354, 2, "or dword ptr [ecx], ecx"], [1866499356, 2, "or dword ptr [ecx], ecx"], [1866499358, 2, "or dword ptr [ecx], ecx"], [1866499360, 2, "or dword ptr [ecx], ecx"], [1866499362, 2, "or dword ptr [ecx], ecx"], [1866499364, 2, "or dword ptr [ecx], ecx"], [1866499366, 2, "or dword ptr [ecx], ecx"], [1866499368, 2, "or dword ptr [ecx], ecx"], [1866499370, 2, "or dword ptr [ecx], ecx"], [1866499372, 2, "or dword ptr [ecx], ecx"], [1866499374, 2, "or dword ptr [ecx], ecx"], [1866499376, 2, "or dword ptr [ecx], ecx"], [1866499378, 2, "or dword ptr [ecx], ecx"], [1866499380, 2, "or dword ptr [ecx], ecx"], [1866499382, 2, "or dword ptr [ecx], ecx"], [1866499384, 2, "or dword ptr [ecx], ecx"], [1866499386, 2, "or dword ptr [ecx], ecx"], [1866499388, 2, "or dword ptr [ecx], ecx"], [1866499390, 2, "or dword ptr [ecx], ecx"], [1866499392, 2, "or dword ptr [ecx], ecx"], [1866499394, 2, "or dword ptr [ecx], ecx"], [1866499396, 2, "or dword ptr [ecx], ecx"], [1866499398, 2, "or dword ptr [ecx], ecx"], [1866499400, 2, "or dword ptr [ecx], ecx"], [1866499402, 2, "or dword ptr [ecx], ecx"], [1866499404, 2, "or dword ptr [ecx], ecx"], [1866499406, 2, "or dword ptr [ecx], ecx"], [1866499408, 2, "or dword ptr [ecx], ecx"], [1866499410, 2, "or dword ptr [ecx], ecx"], [1866499412, 2, "or dword ptr [ecx], ecx"], [1866499414, 2, "or dword ptr [ecx], ecx"], [1866499416, 2, "or dword ptr [ecx], ecx"], [1866499418, 2, "or dword ptr [ecx], ecx"], [1866499420, 2, "or dword ptr [ecx], ecx"], [1866499422, 2, "or dword ptr [ecx], ecx"], [1866499424, 2, "or dword ptr [ecx], ecx"], [1866499426, 2, "or dword ptr [ecx], ecx"], [1866499428, 2, "or dword ptr [ecx], ecx"], [1866499430, 2, "or dword ptr [ecx], ecx"], [1866499432, 2, "or dword ptr [ecx], ecx"], [1866499434, 3, "add eax, dword ptr [ecx + ecx]"], [1866499437, 2, "or dword ptr [ecx], ecx"], [1866499439, 5, "add eax, 0xcc080706"], [1866499444, 1, "int3"], [1866499445, 1, "int3"], [1866499446, 1, "int3"], [1866499447, 1, "int3"], [1866499448, 1, "int3"], [1866499449, 1, "int3"], [1866499450, 1, "int3"], [1866499451, 1, "int3"], [1866499452, 1, "int3"], [1866499453, 1, "int3"], [1866499454, 1, "int3"], [1866499455, 1, "int3"], [1866499456, 1, "push ebp"], [1866499457, 2, "mov ebp, esp"], [1866499459, 3, "mov edx, dword ptr [ebp + 8]"], [1866499462, 3, "mov eax, dword ptr [edx + 8]"], [1866499465, 5, "sub eax, 0xd01b4"], [1866499470, 2, "je 0x6f4085ab"], [1866499472, 1, "dec eax"], [1866499473, 2, "je 0x6f40859c"], [1866499475, 3, "mov dword ptr [ebp + 8], edx"], [1866499478, 1, "pop ebp"], [1866499479, 5, "jmp 0x6f6bb960"], [1866499484, 1, "push edx"], [1866499485, 5, "call 0x6f41d620"], [1866499490, 5, "mov eax, 1"], [1866499495, 1, "pop ebp"], [1866499496, 3, "ret 4"], [1866499499, 1, "push edx"], [1866499500, 5, "call 0x6f3e9a00"], [1866499505, 5, "mov eax, 1"], [1866499510, 1, "pop ebp"], [1866499511, 3, "ret 4"]], "stop": 4225466}}, "call_sites": {"0x6f568130": [[1867940171, 1862503136], [1867940194, 1862514464], [1867940253, 1866433104], [1867940261, 1866921024], [1867940279, 1866440448], [1867940302, 1868936128], [1867940328, 1868893360], [1867940343, 1865779680], [1867940350, 1866466896], [1867940357, 1868883584], [1867940367, 1862613904], [1867940378, 1866552336], [1867940389, 1868883504], [1867940397, 1866568640], [1867940445, 1868931392], [1867940465, 1869035280], [1867940480, 1865785360], [1867940488, 1868955344], [1867940501, 1866514400], [1867940508, 1866466896], [1867940524, 1865780368], [1867940562, 1866352736]], "0x6f5871d0": [[1868067432, 1862503136], [1868067452, 1869014752], [1868067483, 1866920320], [1868067494, 1866375072], [1868067503, 1866920560], [1868067523, 1866921024], [1868067538, 1866375072], [1868067547, 1869051584], [1868067574, 1866352736]], "0x6f3e0540": [[1866335609, 1862503136], [1866335616, 1868990608], [1866335661, 1868985456], [1866335682, 1862466544], [1866335726, 1862497104], [1866335801, 1864158832], [1866335859, 1866331472], [1866335874, 1864662128], [1866335899, 1864158832], [1866335930, 1864662064], [1866335955, 1864623584], [1866335974, 1866320848], [1866335991, 1868966240], [1866336006, 1864662304], [1866336016, 1862442688]], "0x6f408360": [[1866498955, 1866450688], [1866498972, 1866486688], [1866498990, 1866575344], [1866499008, 1866572288], [1866499048, 1866325648], [1866499067, 1866390592], [1866499266, 1866491360], [1866499485, 1866585632], [1866499500, 1866373632]]}, "vt_calls": {"0x6f568130": [[1867940186, "call dword ptr [edx + 0xb8]"], [1867940435, "call dword ptr [eax + 0xec]"], [1867940542, "call dword ptr [eax + 0x334]"], [1867940554, "call dword ptr [eax + 0x340]"]], "0x6f5871d0": [[1868067460, "call dword ptr [esi + 0x348]"], [1868067568, "call eax"]], "0x6f3e0540": [[1866335639, "call dword ptr [edx + 0x32c]"], [1866335675, "call dword ptr [edx + 0x1c]"], [1866336055, "call dword ptr [eax + 0x310]"], [1866336099, "call dword ptr [edx]"]], "0x6f408360": [[1866499028, "call dword ptr [eax + 0x3a0]"], [1866499088, "call dword ptr [eax + 0x39c]"], [1866499108, "call dword ptr [eax + 0x3a8]"], [1866499128, "call dword ptr [eax + 0x314]"], [1866499142, "call dword ptr [eax + 0x368]"], [1866499157, "call dword ptr [eax + 0x330]"], [1866499179, "call dword ptr [eax + 0x348]"], [1866499193, "call dword ptr [eax + 0x348]"], [1866499205, "call dword ptr [edx + 0x308]"], [1866499219, "call dword ptr [eax + 0x348]"], [1866499231, "call dword ptr [edx + 0x318]"], [1866499245, "call dword ptr [eax + 0x378]"]]}, "callers": {"0x6f568130": {"e8": [1867420404], "e9": []}, "0x6f5871d0": {"e8": [1867512133], "e9": []}, "0x6f3e0540": {"e8": [], "e9": []}, "0x6f408360": {"e8": [1866498891, 1867486511, 1867513634, 1867792896, 1868480979, 1868481283, 1868486438], "e9": [1867274433, 1868069145, 1868072236, 1868480931, 1868484339, 1868713249, 1868714883]}}, "dw": {"0x6f568130": {".rdata": [1872591368]}, "0x6f5871d0": {".rdata": [1872591364]}, "0x6f3e0540": {".rdata": [1872406408]}, "0x6f408360": {".rdata": [1872330184, 1872373804, 1872451788, 1872468224, 1872526340, 1872567536, 1872568560, 1872583676, 1872584692, 1872588376, 1872595212, 1872597128, 1872644104, 1872649876, 1872651788, 1872715992, 1872719940, 1872758072, 1872819960, 1872822760, 1872823784, 1872825696, 1872827608, 1872833484, 1872858516, 1872941036, 1872971832, 1873023436, 1873054720]}}, "jump_table": {"base": 1866499280, "idx_base": 1866499320, "targets": [17369353, 151587072, 151587074, 151587081, 1866498955, 1866498972, 1866498989, 1866499007, 1866499025, 1866499046, 1866499065, 1866499084, 1866499106, 1866499126], "n_targets": 14, "idx_min": 0, "idx_max": 9, "idx_unique": [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]}, "docs_hits": {"0x6f029ec0": [["e0255.md", 1], ["e0256.md", 5], ["e0308.md", 1], ["e0333.md", 7], ["TRACKS-archive-20261123.md", 1]], "0x6f02fbf0": [["e0169.md", 1], ["e0197.md", 1], ["e0211.md", 3], ["e0213.md", 11], ["e0215.md", 1], ["e0231.md", 3], ["e0239.md", 2], ["e0245.md", 1], ["e0250.md", 5], ["e0253.md", 2], ["e0257.md", 8], ["e0258.md", 1], ["e0264.md", 4], ["e0271.md", 3], ["e0278.md", 11], ["e0281.md", 1], ["e0284.md", 1], ["e0287.md", 1], ["e0292.md", 1], ["e0300.md", 2], ["e0310.md", 4], ["e0313.md", 12], ["e0319.md", 3], ["e0323.md", 2], ["e0328.md", 3], ["e0333.md", 5], ["e0335.md", 8], ["e0340.md", 8], ["TRACKS-archive-20261123.md", 1], ["TRACKS-archive-20261210.md", 1], ["tr-battle.md", 5], ["tr-glue.md", 3]], "0x6f037350": [["e0178.md", 4], ["e0192.md", 1], ["e0209.md", 2], ["e0211.md", 7], ["e0213.md", 11], ["e0223.md", 2], ["e0231.md", 18], ["e0240.md", 1], ["e0245.md", 3], ["e0247.md", 3], ["e0248.md", 2], ["e0250.md", 14], ["e0251.md", 1], ["e0253.md", 2], ["e0255.md", 8], ["e0256.md", 2], ["e0257.md", 5], ["e0259.md", 1], ["e0261.md", 1], ["e0264.md", 8], ["e0267.md", 3], ["e0269.md", 5], ["e0278.md", 25], ["e0279.md", 1], ["e0281.md", 2], ["e0284.md", 2], ["e0292.md", 2], ["e0294.md", 4], ["e0308.md", 3], ["e0309.md", 1], ["e0310.md", 5], ["e0313.md", 9], ["e0318.md", 7], ["e0319.md", 1], ["e0323.md", 3], ["e0328.md", 7], ["e0333.md", 14], ["e0335.md", 10], ["e0336.md", 13], ["e0340.md", 19], ["e0341.md", 1], ["0018-camera-wheel-perspective.md", 1], ["TRACKS-archive-20261123.md", 3], ["TRACKS-archive-20261210.md", 3], ["tr-battle.md", 11], ["tr-glue.md", 1]], "0x6f038ae0": [["e0169.md", 2], ["e0231.md", 2], ["e0250.md", 3], ["e0256.md", 2], ["e0257.md", 9], ["e0258.md", 4], ["e0261.md", 1], ["e0264.md", 8], ["e0271.md", 6], ["e0278.md", 19], ["e0294.md", 2], ["e0303.md", 1], ["e0308.md", 4], ["e0309.md", 3], ["e0310.md", 6], ["e0328.md", 7], ["e0333.md", 6], ["e0335.md", 11], ["e0340.md", 9], ["tr-battle.md", 4], ["tr-glue.md", 3]], "0x6f03b720": [["e0213.md", 6], ["e0231.md", 2], ["e0247.md", 1], ["e0250.md", 5], ["e0253.md", 4], ["e0254.md", 1], ["e0256.md", 2], ["e0257.md", 4], ["e0259.md", 1], ["e0261.md", 1], ["e0263.md", 1], ["e0264.md", 10], ["e0271.md", 7], ["e0278.md", 19], ["e0279.md", 1], ["e0281.md", 2], ["e0308.md", 2], ["e0309.md", 3], ["e0310.md", 9], ["e0313.md", 6], ["e0314.md", 4], ["e0318.md", 4], ["e0323.md", 4], ["e0333.md", 6], ["e0335.md", 4], ["e0336.md", 3], ["e0340.md", 4], ["TRACKS-archive-20261210.md", 1], ["tr-battle.md", 3], ["tr-glue.md", 4]], "0x6f053b90": [["e0134.md", 3], ["e0211.md", 7], ["e0213.md", 6], ["e0229.md", 2], ["e0231.md", 18], ["e0242.md", 1], ["e0245.md", 1], ["e0250.md", 6], ["e0253.md", 2], ["e0254.md", 2], ["e0256.md", 1], ["e0257.md", 1], ["e0258.md", 1], ["e0264.md", 2], ["e0269.md", 4], ["e0278.md", 16], ["e0298.md", 1], ["e0300.md", 9], ["e0308.md", 1], ["e0309.md", 1], ["e0310.md", 2], ["e0323.md", 1], ["e0328.md", 2], ["e0335.md", 1], ["e0340.md", 1], ["TRACKS-archive-20261123.md", 1], ["TRACKS-archive-20261210.md", 1], ["tr-battle.md", 4], ["tr-render.md", 3]], "0x6f1cce70": [["e0213.md", 1], ["e0256.md", 1], ["e0258.md", 1], ["e0278.md", 1], ["e0279.md", 1], ["tr-battle.md", 1]], "0x6f23e5e0": [["e0256.md", 1]], "0x6f247c30": [], "0x6f247c70": [["e0264.md", 1], ["e0308.md", 1]], "0x6f247d20": [["e0255.md", 5], ["e0256.md", 3], ["e0266.md", 1], ["e0333.md", 2]], "0x6f3589e0": [["e0256.md", 4], ["e0340.md", 3]], "0x6f358c90": [], "0x6f35a010": [["e0256.md", 2], ["e0258.md", 1], ["e0278.md", 1], ["e0279.md", 2], ["e0308.md", 2], ["e0333.md", 4], ["e0340.md", 1], ["tr-battle.md", 2]], "0x6f3dcbd0": [], "0x6f3dde90": [["e0310.md", 4]], "0x6f3df550": [["e0256.md", 3]], "0x6f3e4860": [["e0256.md", 3], ["e0258.md", 2], ["e0264.md", 3], ["e0278.md", 1], ["e0309.md", 1], ["e0335.md", 4], ["tr-battle.md", 1]], "0x6f3e9a00": [], "0x6f3e9fa0": [["e0278.md", 1], ["e0333.md", 1], ["e0335.md", 1], ["tr-battle.md", 1]], "0x6f3edc40": [["e0258.md", 1], ["e0310.md", 4], ["tr-battle.md", 2]], "0x6f3f8250": [["e0213.md", 2], ["e0256.md", 1], ["e0278.md", 1], ["e0308.md", 1], ["e0318.md", 3], ["e0324.md", 1], ["e0340.md", 1]], "0x6f3f9f00": [["e0256.md", 1], ["e0308.md", 2], ["e0318.md", 1]], "0x6f3fc700": [], "0x6f400650": [["e0256.md", 2]], "0x6f4053a0": [], "0x6f4065e0": [["e0310.md", 1], ["e0335.md", 1]], "0x6f40bfe0": [], "0x6f415410": [["e0256.md", 3], ["tr-battle.md", 1]], "0x6f4193c0": [["e0256.md", 4], ["tr-battle.md", 1]], "0x6f41a200": [["e0310.md", 2]], "0x6f41adf0": [["e0310.md", 2]], "0x6f41d620": [], "0x6f46f180": [["e0264.md", 5], ["e0278.md", 1], ["e0310.md", 1], ["e0335.md", 2]], "0x6f46f270": [], "0x6f46f440": [["e0169.md", 4], ["e0213.md", 5], ["e0250.md", 12], ["e0253.md", 9], ["e0256.md", 4], ["e0257.md", 11], ["e0258.md", 4], ["e0264.md", 21], ["e0271.md", 4], ["e0278.md", 24], ["e0284.md", 1], ["e0308.md", 5], ["e0309.md", 2], ["e0310.md", 10], ["e0313.md", 9], ["e0318.md", 4], ["e0324.md", 1], ["e0328.md", 4], ["e0330.md", 2], ["e0333.md", 13], ["e0335.md", 5], ["e0340.md", 18], ["TRACKS-archive-20261123.md", 1], ["TRACKS-archive-20261210.md", 1], ["tr-battle.md", 5], ["tr-glue.md", 3]], "0x6f64e630": [["e0256.md", 1]], "0x6f64e680": [["e0256.md", 1], ["e0330.md", 1]], "0x6f650cb0": [["e0256.md", 6], ["e0261.md", 1], ["e0335.md", 2], ["TRACKS-archive-20261210.md", 1], ["tr-battle.md", 1]], "0x6f65a140": [["DOTA_STATUS.md", 1], ["e0249.md", 1], ["e0250.md", 2], ["e0256.md", 6], ["e0257.md", 1], ["e0264.md", 1], ["e0278.md", 1], ["e0281.md", 9], ["e0310.md", 1], ["e0318.md", 1], ["e0328.md", 2], ["e0336.md", 24], ["e0340.md", 5], ["TRACKS-archive-20261123.md", 1], ["TRACKS-archive-20261210.md", 4], ["tr-battle.md", 6]], "0x6f65b3c0": [["e0256.md", 2], ["e0318.md", 1], ["e0328.md", 1], ["e0333.md", 1], ["e0336.md", 7], ["e0340.md", 1], ["tr-battle.md", 1]], "0x6f65fed0": [["e0256.md", 3], ["tr-battle.md", 1]], "0x6f662960": [["e0247.md", 3], ["e0256.md", 6], ["e0264.md", 1], ["e0269.md", 1], ["e0318.md", 2], ["e0327.md", 1], ["e0335.md", 2], ["e0340.md", 12], ["TRACKS-archive-20261123.md", 1], ["tr-battle.md", 3]], "0x6f667470": [["e0213.md", 6], ["e0250.md", 3], ["e0257.md", 4], ["e0258.md", 1], ["e0264.md", 1], ["e0278.md", 11], ["e0279.md", 1], ["e0313.md", 5], ["e0323.md", 1], ["e0335.md", 4], ["e0340.md", 2], ["tr-battle.md", 3]], "0x6f668890": [["e0213.md", 6], ["e0247.md", 1], ["e0250.md", 1], ["e0253.md", 3], ["e0256.md", 5], ["e0263.md", 4], ["e0264.md", 3], ["e0278.md", 2], ["e0308.md", 1], ["e0310.md", 2], ["e0335.md", 2], ["e0340.md", 2], ["TRACKS-archive-20261123.md", 1], ["tr-battle.md", 3]], "0x6f66e6e0": [["e0246.md", 3], ["e0281.md", 1]], "0x6f673710": [["e0213.md", 3], ["e0256.md", 2], ["e0308.md", 1], ["tr-battle.md", 2]], "0x6f6776c0": [["e0258.md", 2], ["e0264.md", 1], ["e0278.md", 4], ["e0310.md", 1], ["e0318.md", 1], ["e0332.md", 1], ["e0335.md", 1], ["e0336.md", 2], ["e0340.md", 2], ["tr-battle.md", 1]]}, "callee_heads": {"0x6f029ec0": "a10c93b56f83f8ff", "0x6f02fbf0": "81fa6167612b7413", "0x6f037350": "53568b35a840be6f", "0x6f038ae0": "8b51108b490ce865", "0x6f03b720": "558bec568b750856", "0x6f053b90": "578bf985d2750689", "0x6f1cce70": "558bec535657ff75", "0x6f23e5e0": "558bec8b81cc0200", "0x6f247c30": "558bec8b89b40200", "0x6f247c70": "558bec8b81b00200", "0x6f247d20": "81c190000000e935", "0x6f3589e0": "558bec56578bf28b", "0x6f358c90": "568bf133d233c9e8", "0x6f35a010": "558bec83ec105356", "0x6f3dcbd0": "558bec8b413085c0", "0x6f3dde90": "558bec83ec08837d", "0x6f3df550": "558bec8b4508568b", "0x6f3e4860": "568bf1e87842c5ff", "0x6f3e9a00": "558bec6aff688060", "0x6f3e9fa0": "558bec568bf18b06", "0x6f3edc40": "558bec83ec08837d", "0x6f3f8250": "b86c615241c3cccc", "0x6f3f9f00": "558bec6aff681186", "0x6f3fc700": "568bf1837e3c007f", "0x6f400650": "568bf1e8c8950100", "0x6f4053a0": "568bf1837e3c007f", "0x6f4065e0": "558bec53568bf157", "0x6f40bfe0": "558bec51538bd9f6", "0x6f415410": "558bec568b75088b", "0x6f4193c0": "558bec6aff684090", "0x6f41a200": "558bec8b4508568b", "0x6f41adf0": "558bec8b4508568b", "0x6f41d620": "558bec6aff680094", "0x6f46f180": "558bec8b551433c0", "0x6f46f270": "558bec8b89e80100", "0x6f46f440": "558bec568b750881", "0x6f64e630": "558beca1d881bb6f", "0x6f64e680": "558bec5156894dfc", "0x6f650cb0": "558bec83ec605356", "0x6f65a140": "558bec6aff68d17d", "0x6f65b3c0": "558bec5156894dfc", "0x6f65fed0": "558bec6aff68308b", "0x6f662960": "558bec5156894dfc", "0x6f667470": "b87533772bc3cccc", "0x6f668890": "568b353842be6f85", "0x6f66e6e0": "a13842be6f560fb7", "0x6f673710": "558bec83ec0c578b", "0x6f6776c0": "558bec56578bf9ba"}, "new_registry": ["0x6f247c30", "0x6f358c90", "0x6f3dcbd0", "0x6f3e9a00", "0x6f3fc700", "0x6f4053a0", "0x6f40bfe0", "0x6f41d620", "0x6f46f270"]}""")

lines = []
def A(s):
    lines.append(s)

# ---- S0 identity ----
check("S0.dll_sha", dll_sha == PIN["dll_sha"])

BODIES = [0x6F568130, 0x6F5871D0, 0x6F3E0540, 0x6F408360]

# ---- S1 extent re-pin join (census::LONG_BODIES) ----
for st in BODIES:
    ins, note, stop = walk(st)
    p = PIN["bodies"][hex(st)]
    check(f"S1.{st:X}.insns", len(ins) == p["insns"])
    check(f"S1.{st:X}.boundary", note == p["boundary"])
    body = data[v2o(st): v2o(st) + p["nbytes"]]
    check(f"S1.{st:X}.sha", hashlib.sha256(body).hexdigest() == p["sha"])
    check(f"S1.{st:X}.bytes", len(body) == p["nbytes"])
    check(f"S1.{st:X}.head8", body[:8].hex() == p["head8"])

# ---- S2 full SEQ recompute equality ----
for st in BODIES:
    ins, _, _ = walk(st)
    p = PIN["bodies"][hex(st)]
    seq = [[a, s, t] for a, s, t in ins]
    check(f"S2.{st:X}.seq", seq == p["seq"])

# ---- S3 caller census live join ----
_t = [t for t in secs if t[0] == ".text"][0]
tbase, tsize, traw, trs = _t[1], _t[2], _t[3], _t[4]
n = min(tsize, trs)
img = bytes(data[v2o(tbase): v2o(tbase) + n])
for tgt in BODIES:
    e8, e9 = [], []
    for i in range(0, n - 5):
        if img[i] == 0xE8 or img[i] == 0xE9:
            rel = struct.unpack_from("<i", img, i + 1)[0]
            site = tbase + i
            if site + 5 + rel == tgt:
                (e8 if img[i] == 0xE8 else e9).append(site)
    p = PIN["callers"][hex(tgt)]
    check(f"S3.{tgt:X}.e8", e8 == p["e8"])
    check(f"S3.{tgt:X}.e9", e9 == p["e9"])
check("S3.6F568130.e8_is_wrapper_site", PIN["callers"]["0x6f568130"]["e8"] == [0x6F4E92F4])
check("S3.6F5871D0.e8_is_wrapper_site", PIN["callers"]["0x6f5871d0"]["e8"] == [0x6F4FF945])
check("S3.6F3E0540.zero_code_refs",
      PIN["callers"]["0x6f3e0540"]["e8"] == [] and PIN["callers"]["0x6f3e0540"]["e9"] == [])
check("S3.6F408360.counts",
      len(PIN["callers"]["0x6f408360"]["e8"]) == 7 and len(PIN["callers"]["0x6f408360"]["e9"]) == 7)

# ---- S4 dword channels ----
for tgt in BODIES:
    pat = tgt.to_bytes(4, "little")
    hits = {}
    start = 0
    while True:
        j = data.find(pat, start)
        if j < 0:
            break
        va = None
        for nm, sva, v, raw, rs in secs:
            if raw <= j < raw + min(v, rs):
                va = sva + (j - raw)
                break
        sec = sec_of(va) if va is not None else "header"
        hits.setdefault(sec, []).append(va)
        start = j + 1
    check(f"S4.{tgt:X}.dw", hits == PIN["dw"][hex(tgt)])
check("S4.6F408360.dw_text_zero", ".text" not in PIN["dw"]["0x6f408360"])

# ---- S5 direct callee station tables ----
for st in BODIES:
    rows = []
    for a, s, t in walk(st)[0]:
        if t.startswith("call 0x"):
            rows.append([a, int(t.split()[-1], 16)])
    check(f"S5.{st:X}.call_sites", rows == PIN["call_sites"][hex(st)])
ALL_CALLEES = sorted({tgt for lst in PIN["call_sites"].values() for _, tgt in lst})
check("S5.callee_total", len(ALL_CALLEES) == 48)

# ---- S6 virtual-call station tables ----
for st in BODIES:
    rows = []
    for a, s, t in walk(st)[0]:
        if t.startswith("call dword ptr [") or t == "call eax":
            rows.append([a, t])
    check(f"S6.{st:X}.vt_calls", rows == PIN["vt_calls"][hex(st)])

# ---- S7 body-4 jump table island ----
jt = [int.from_bytes(data[v2o(0x6F4084D0) + 4 * i: v2o(0x6F4084D0) + 4 * i + 4], "little") for i in range(32)]
idx = list(data[v2o(0x6F4084F8): v2o(0x6F4084F8) + 123])
p = PIN["jump_table"]
check("S7.jt_targets", sorted(set(jt)) == p["targets"] and len(set(jt)) == p["n_targets"])
check("S7.idx_range", min(idx) == p["idx_min"] and max(idx) == p["idx_max"])
check("S7.idx_unique", sorted(set(idx)) == p["idx_unique"])

# ---- S8 station anchors (mechanical facts) ----
def seq_of(st):
    return {a: t for a, s, t in walk(st)[0]}

# body 0x6f568130 anchors
q = seq_of(0x6F568130)
check("S8.568130.default_fetch", q.get(0x6F56814B) == "call 0x6f038ae0")
check("S8.568130.vt_b8_slot46", q.get(0x6F56815A) == "call dword ptr [edx + 0xb8]")
check("S8.568130.vt_ec_slot59", q.get(0x6F568253) == "call dword ptr [eax + 0xec]")
check("S8.568130.vt_334_slot205", q.get(0x6F5682BE) == "call dword ptr [eax + 0x334]")
check("S8.568130.vt_340_slot208", q.get(0x6F5682CA) == "call dword ptr [eax + 0x340]")
check("S8.568130.flag300", q.get(0x6F568268) == "or dword ptr [ebx + 0x64], 0x300")
check("S8.568130.bss_zero_arg", "push 0x6fbb81d4" in q.values())
check("S8.568130.refresh_tail", q.get(0x6F5682D2) == "call 0x6f3e4860")
check("S8.568130.domain_gate", q.get(0x6F5682A1) == "cmp dword ptr [esi + 0x9c], 1")
check("S8.568130.tag_getter", q.get(0x6F5681A5) == "call 0x6f46f440")

# body 0x6f5871d0 anchors
q = seq_of(0x6F5871D0)
check("S8.5871D0.rol_shift", q.get(0x6F587203) == "rol edx, cl")
check("S8.5871D0.move_loop_head", q.get(0x6F587210) == "lea eax, [ecx + 4]")
check("S8.5871D0.clear_tail", q.get(0x6F587246) == "mov dword ptr [ebx + edx*4 + 0x9c], 0")
check("S8.5871D0.mask_write", q.get(0x6F587251) == "mov dword ptr [ebx + 0xbc], edi")
check("S8.5871D0.tag_amic", q.get(0x6F5872BC) == "push 0x416d6963")
check("S8.5871D0.tag_getter", q.get(0x6F5872C3) == "call 0x6f46f440")
check("S8.5871D0.vt_348_slot210", q.get(0x6F587284) == "call dword ptr [esi + 0x348]")
check("S8.5871D0.call_eax_slot35", q.get(0x6F5872F0) == "call eax")
check("S8.5871D0.fstp_drop", q.get(0x6F5872F4) == "fstp st(0)")
check("S8.5871D0.refresh_tail", q.get(0x6F5872F6) == "call 0x6f3e4860")
check("S8.5871D0.default_fetch", q.get(0x6F587268) == "call 0x6f038ae0")
check("S8.5871D0.const25", q.get(0x6F5872D7) == "push 0x25")

# body 0x6f3e0540 anchors
q = seq_of(0x6F3E0540)
check("S8.3E0540.seh_cookie", q.get(0x6F3E0557) == "mov eax, dword ptr [0x6fb6a774]")
check("S8.3E0540.seh_scope", q.get(0x6F3E0545) == "push 0x6f8e5b30")
check("S8.3E0540.global_read", q.get(0x6F3E056A) == "mov eax, dword ptr [0x6fbe4238]")
check("S8.3E0540.default_fetch", q.get(0x6F3E0579) == "call 0x6f038ae0")
check("S8.3E0540.singleton", q.get(0x6F3E0580) == "call 0x6f668890")
check("S8.3E0540.vt_32c_slot203", q.get(0x6F3E0597) == "call dword ptr [edx + 0x32c]")
check("S8.3E0540.refcount_inc", q.get(0x6F3E05D6) == "inc dword ptr [eax + 4]")
check("S8.3E0540.handle_parse", q.get(0x6F3E05EE) == "call 0x6f037350")
check("S8.3E0540.lga_gate", q.get(0x6F3E05FD) == "cmp dword ptr [eax + 0xc], 0x2b61676c")
check("S8.3E0540.id_d0009", q.get(0x6F3E0623) == "cmp eax, 0xd0009")
check("S8.3E0540.id_d0047", q.get(0x6F3E064D) == "cmp eax, 0xd0047")
check("S8.3E0540.id_d003b", q.get(0x6F3E0654) == "cmp eax, 0xd003b")
check("S8.3E0540.id_d0046", q.get(0x6F3E065B) == "cmp eax, 0xd0046")
check("S8.3E0540.range_index", q.get(0x6F3E0662) == "lea edi, [eax - 0xd003b]")
check("S8.3E0540.bound_gate", q.get(0x6F3E06AB) == "cmp edi, dword ptr [eax + 0x2b0]")
check("S8.3E0540.fail_dd", q.get(0x6F3E074A) == "mov edi, 0xdd")
check("S8.3E0540.fail_7", q.get(0x6F3E0719) == "mov edi, 7")
check("S8.3E0540.fail_15", q.get(0x6F3E06DC) == "lea edi, [eax + 0x15]")
check("S8.3E0540.fail_3", q.get(0x6F3E0745) == "lea edi, [eax + 3]")
check("S8.3E0540.zero_ok", q.get(0x6F3E0646) == "xor edi, edi")
check("S8.3E0540.refcount_dec", q.get(0x6F3E075A) == "dec dword ptr [esi + 4]")
check("S8.3E0540.release_vt0", q.get(0x6F3E0763) == "call dword ptr [edx]")
check("S8.3E0540.ret10", "ret 0x10" in q.values())

# body 0x6f408360 anchors
q = seq_of(0x6F408360)
check("S8.408360.id_gate_sub", q.get(0x6F40836E) == "lea eax, [esi - 0xd0144]")
check("S8.408360.id_gate_cmp", q.get(0x6F408374) == "cmp eax, 0x7a")
check("S8.408360.jmp_table", q.get(0x6F408384) == "jmp dword ptr [eax*4 + 0x6f4084d0]")
check("S8.408360.idx_table", q.get(0x6F40837D) == "movzx eax, byte ptr [eax + 0x6f4084f8]")
check("S8.408360.default_vt314", q.get(0x6F408438) == "call dword ptr [eax + 0x314]")
check("S8.408360.tail_helper", q.get(0x6F4084C2) == "call 0x6f4065e0")
check("S8.408360.sibling_start", 0x6F408580 in q and q[0x6F408580] == "push ebp")
check("S8.408360.sib_id_d01b4", q.get(0x6F408589) == "sub eax, 0xd01b4")
check("S8.408360.sib_tailjmp", q.get(0x6F408597) == "jmp 0x6f6bb960")
check("S8.408360.sib_call_5ab", q.get(0x6F4085AC) == "call 0x6f3e9a00")
check("S8.408360.sib_call_59d", q.get(0x6F40859D) == "call 0x6f41d620")

# ---- S9 new-registry face (docs zero-hit callees) ----
docs_files = sorted((Path(ROOT) / "docs").rglob("*.md"))
zero = [t for t in ALL_CALLEES if not any(
    re.search(("%x" % t).encode(), open(f, "rb").read(), re.IGNORECASE) for f in docs_files)]
check("S9.zero_hit_set", sorted(hex(t) for t in zero) == sorted(PIN["new_registry"]))
check("S9.zero_count", len(zero) == 9)

# ---- S10 callee head twins ----
heads = {}
for t in ALL_CALLEES:
    o = v2o(t)
    heads[hex(t)] = data[o: o + 8].hex() if o is not None else ""
check("S10.heads", heads == PIN["callee_heads"])

print(f"TOTAL {PASS + FAIL}")
print("SELF-CHECK " + ("ALL PASS" if FAIL == 0 else f"FAILED ({FAIL})"))

# ---------- summary (machine-composed) ----------
A("BATTLE-BIG4SEQ-EV 摘要＝battle 台账 R622＝R621 节沿留移交②兑现＝四大体 own-body 逐句（0x6f568130/0x6f5871d0/0x6f3e0540/0x6f408360＝R607③→R620②→R621② 承原样链兑现·R620② 承原样面就地闭合）＝零桥 capstone＋PE 直读，零 REA job；Game.dll sha256 " + dll_sha[:16] + "…")
A("")
A("== S1 extent 复钉 join（census::LONG_BODIES 三方恒等·R607 committed PIN live） ==")
for st in BODIES:
    p = PIN["bodies"][hex(st)]
    owner = {0x6F568130: "CAbilityTrain s344（Sacrifice→Train 链收端·slot209）",
             0x6F5871D0: "CAbilityTrain s340（Sacrifice→Train 链·slot208）",
             0x6F3E0540: "CAbilityRevive s340（slot208）",
             0x6F408360: "CAbilityVampireBonus s340＋CAbilityItemSpellReduction s344（双槽共享体）"}[st]
    A(f"0x{st:X} [0x{st:X},0x{p['end']:X}) {p['nbytes']}B/{p['insns']} 条 boundary={p['boundary']} sha {p['sha'][:16]}… head8 {p['head8']} owner={owner}")
A("")
A("== S2/S8 全 SEQ 逐句机械解（域词不发明·站锚机读） ==")
A("体①0x6f568130（Train s344·153 条·21 直接 callee＋4 虚调站）＝thiscall（esi=ecx·帧 0x30）＝edi=[esi+0x30] 记录域惰取门（空→0x6f038ae0 FN_DEFAULT_UNIT_FETCH·三体同形）→vt slot46 [edx+0xb8] 栈返回结构（站 0x6f56815a）→0x6f03b720→局部七域拆装（[-0x18]/[-0x14]/[-0x10] 源＋[-0x1c/-0x20/-0x24/-4] 零）→0x6f3f8250(1,1,0)→0x6f46f440 tag getter（站 0x6f5681a5·[ebp-8] 缓存）→tag 空门→0x6f3f9f00 条件指针域（cmove 零化站 0x6f5681c6）→0x6f65b3c0→cmp eax,0x10 sete cl（==0x10 旗）→0x6f650cb0（4 参·成功/失败双臂）＝失败臂 {0x6f3589e0(edx=0,ecx=0x49)→0x6f400650→0x6f64e680→0x6f053b90 弱引用写→0x6f415410→0x6f64e630→0x6f4193c0→裸 ret}＝成功臂 {六参 vt slot59 [eax+0xec]（站 0x6f568253·含 push 0x6fbb81d4 BSS 零槽参＝R608 0.0f 槽同址）→0x6f65a140→or [ebx+0x64],0x300 位站（0x6f568268）→0x6f673710→0x6f35a010(0,1,0,edx=0)→0x6f65fed0→tag 关联 0x6f40bfe0}＝汇合 {0x6f400650→[esi+0x9c]==1 门（站 0x6f5682a1）：==1 臂 0x6f358c90／!=1 臂 vt slot205 [eax+0x334](1,0,[ebp-0xc])（站 0x6f5682be）}→vt slot208 [eax+0x340](0) 覆写站（0x6f5682ca＝+0x340 覆写族入口虚调）→0x6f3e4860 FN_REFRESH_TAIL 尾调（站 0x6f5682d2·crates ability_button.rs:18 单源 join）")
A("体②0x6f5871d0（Train s340·115 条·8 直接 callee＋2 虚调站）＝thiscall（ebx=ecx·[ebp+8]=idx）＝[ebx+0x9c] 位数组 0＋[ebx+0xbc] 位域 1 载入→idx≥count-1 边界门（站 0x6f5871fa）→**相邻 dword 左移搬移循环**（头 0x6f587210：rol edx,cl 位形站 0x6f587203＋[ecx]=[ecx+4] 逐 dword 搬移站 0x6f587218＋位域 1 随搬移 or/and 同步 0x6f587222/0x6f587228·dec edi 循环计数）→汇合 {shl edi,cl→not→and edi,esi 最高位清除形→[ebx+edx*4+0x9c]=0 尾 dword 清零站（0x6f587246）→[ebx+0xbc]=edi 位域写回站（0x6f587251）}→idx!=0 早退门（ret 4）→idx==0 臂 {edi=[ebx+0x30] 惰取门（0x6f038ae0 同形）→[ebx+0xa0]!=0 臂 {0x6f66e6e0→vt slot210 [esi+0x348](eax) 站 0x6f587284→ret 4}／==0 臂 {0x6f46f180(0,0,0,0)（R621 沿留①清单成员）→0x6f3e9fa0(1,0)→0x6f46f270(0)→tag 'Amic' push 0x416d6963 BE 站 0x6f5872bc→0x6f46f440 getter→非空 0x6f3e9fa0(1,0)→0x6f6776c0(0x25)（R621 沿留①清单成员）→vt slot35 间接 call eax（0x6f5872f0·[eax+0x8c]·3 参(4,0,1)）→fstp st(0) 浮点丢弃站 0x6f5872f4}→0x6f3e4860 FN_REFRESH_TAIL 尾调（站 0x6f5872f6）}")
A("体③0x6f3e0540（Revive s340·182 条·14 直接 callee＋4 虚调站·ret 0x10）＝SEH 帧＋/GS cookie 序言（scope 0x6f8e5b30 站 0x6f3e0545＋cookie [0x6fb6a774] xor ebp 站 0x6f3e0557·SEH state 0/1/-1 三态 [ebp-4]）＝[0x6fbe4238] 全局读取站 0x6f3e056a→[ebx+0x30] 惰取门（0x6f038ae0 三体同形）→0x6f668890 单例守卫（R621 面三层既档 join）→[ebp-0x10]=记录→movzx [edi+0x30] byte 域→vt slot203 [edx+0x32c](0) 站 0x6f3e0597（[ebp-0x1c] 缓存）→arg2==0 门→非零 {0x6f667470→vt slot7 [edx+0x1c]→0x6f02fbf0 恒等→inc [esi+4] 引用计数站 0x6f3e05d6}→esi==0 失败门→0x6f037350 句柄解析（R621 既档）→**'lga+' LE 门 cmp [eax+0xc],0x2b61676c（站 0x6f3e05fd·R621 面三模板同谱）**→[edx+0x20]!=0 门→**id 三档**：0xd0009（cmp 站 0x6f3e0623）／0xd0047 特档（站 0x6f3e064d→0x6f247c70）／0xd003b..0xd0046 段档（cmp 下界站 0x6f3e0654＋cmp 上界站 0x6f3e065b→lea edi,[eax-0xd003b] 索引站 0x6f3e0662·12 档）／缺省→0x6f3df550(this,3 参)＝0xd0009 与段档路径 {0x6f1cce70 全局容器 2 参（[ebp-0x18]＋byte 域）→[eax+0x2b0] 界门站 0x6f3e06ab→0x6f247c30 索引取（[ebp+0xc] 复用槽）→arg2 恒等门→0x6f23e5e0→0x6f3dcbd0→0x6f662960（R621 孪生对成员既档）→0x6f247d20→0x6f029ec0 上限→**返回码域 {0 成功（xor edi,edi 站 0x6f3e0646）／3（lea edi,[eax+3] 站 0x6f3e0745）／7 超界（mov edi,7 站 0x6f3e0719）／0x15（lea edi,[eax+0x15] 站 0x6f3e06dc）／0xdd 总失败（mov edi,0xdd 站 0x6f3e074a）}＋vt slot196 [eax+0x310](记录,byte) 站 0x6f3e0737**}→尾 {dec [esi+4] 引用递减站 0x6f3e075a→零时 vt slot0 [edx] 释放虚调站 0x6f3e0763→SEH 恢复→ret 0x10}")
A("体④0x6f408360（VampireBonus s340＋ItemSpellReduction s344 双槽共享·249 条·9 直接 callee＋10 虚调站·岛缝体）＝thiscall（edi=ecx·[ebp+8]=ebx 命令对象·esi=[ebx+8] id 域）＝**id 段门 eax=esi-0xd0144（站 0x6f40836e）／cmp eax,0x7a（站 0x6f408374）＝[0xd0144,0xd01be] 123 档**→段内 {movzx byte [eax+0x6f4084f8] 索引表站（0x6f40837d）→jmp [eax*4+0x6f4084d0] 跳转表站（0x6f408384·32 项去重 " + str(PIN['jump_table']['n_targets']) + " 靶·机读 PIN）}＝**11 stub 臂全 ret 4 返 1**＝{0x6f3fc700／0x6f4053a0（两体 head 568bf1837e3c007f 孪生形）／0x6f41adf0／0x6f41a200（两体 head 558bec8b4508568b 孪生形）／vt slot232 [eax+0x3a0](ebx)／0x6f3dde90(1)／0x6f3edc40(1)／vt slot231 [eax+0x39c](1)／vt slot234 [eax+0x3a8]}＝缺省臂 {vt slot197 [eax+0x314] 站 0x6f408438→[eax+0x368](slot218) id 恒等→[eax+0x330](slot204·ebx)→ret 1／次门 [eax+0x348](slot210) 恒等链 {[eax+0x308](slot194)→[eax+0x318](slot198)→[eax+0x378](slot222)}→尾调 0x6f4065e0(this,ebx) 站 0x6f4084c2（eax 直返）}＝**岛缝** {数据岛 0x6f4084d0 跳转表 32 项＋0x6f4084f8 索引表 123 byte（值域机读 [" + str(PIN['jump_table']['idx_min']) + "," + str(PIN['jump_table']['idx_max']) + "]）＋int3 带 0x6f408574..57f}＝**岛后邻接小体 0x6f408580**（head 558bec·[edx+8] id 域）＝{sub eax,0xd01b4 站 0x6f408589（0xd01b4 臂→0x6f3e9a00 站 0x6f4085ac）／dec je（0xd01b5 臂→0x6f41d620 站 0x6f40859d）／缺省 [ebp+8]=edx→jmp 0x6f6bb960 尾跳站 0x6f408597→ret 4}＝extent 尾 0x6f4085ba＝小体 ret 后 cc(6) 带（census boundary=ret+cc(6) 承 R607 PIN 缝合界·真身双函数＋岛三段如实登记）")
A("")
A("== S3 caller census live join（R607 面四既钉零漂移） ==")
for tgt in BODIES:
    p = PIN["callers"][hex(tgt)]
    A(f"0x{tgt:X} E8={len(p['e8'])} {[hex(x) for x in p['e8']]} E9={len(p['e9'])} {[hex(x) for x in p['e9']]}")
A("join＝0x6f4e92f4∈0x6f4e92d0 wrapper 尾段（R621 面一「尾段 0x6f568130」既档）/0x6f4ff945∈0x6f4ff8e0 wrapper（「直调恰 1」既档）/0x6f3e0540 全零代码引用（R607 61 零引用目标成员＝纯 slot208 表驱动）/0x6f408360 E8×7＋E9×7 计数恒等")
A("")
A("== S4 全文件 dword 通道 ==")
for tgt in BODIES:
    p = PIN["dw"][hex(tgt)]
    parts = [f"{sec}x{len(v)}" for sec, v in sorted(p.items())]
    A(f"0x{tgt:X} dw 站＝{', '.join(parts) if parts else '全零'}（.text 零命中＝纯 vtable 数据节驱动属预期·R607 面四同判）")
A("")
A("== S5/S9 出站 callee 归容（docs 全库 grep 机读） ==")
A(f"直接 callee 去重 {len(ALL_CALLEES)} 枚＝既档 {len(ALL_CALLEES) - len(PIN['new_registry'])} 枚（docs 命中在档·含 0x6f038ae0 FN_DEFAULT_UNIT_FETCH／0x6f46f440 tag getter／0x6f3e4860 FN_REFRESH_TAIL／0x6f037350 句柄解析／0x6f668890 单例守卫／0x6f662960 峰值值取 R621 孪生对／0x6f650cb0+0x6f46f180+0x6f6776c0 R621 沿留①清单成员）＋**新登记面 9 枚**（全库零命中机读）＝" + "、".join(PIN["new_registry"]))
A("新登记面 9 枚 head8 机读＝" + "、".join(f"{h[2:]}:{PIN['callee_heads'][h][:8]}" for h in PIN["new_registry"]) + "＝登记不展开（own-body 逐句＝域窗沿留）")
A("")
A("== 沿留移交（R623 起·按需域窗） ==")
A("①新登记面 9 枚 own-body 逐句（0x6f247c30/0x6f358c90/0x6f3dcbd0/0x6f3e9a00/0x6f3fc700/0x6f4053a0/0x6f40bfe0/0x6f41d620/0x6f46f270·域窗）②体④岛后小体 0x6f408580 own-body 定谳与缺省尾跳靶 0x6f6bb960 own-body（域窗·e0247 既档 3 命中 join 承）③四大体虚调槽 22 站（46/59/205/208·210/35·203/7/196/0·232/231/234/197/218/204/210/194/198/222）宿主 vtable 全表＝域窗④体②'Amic' tag 业务名＋体③ 0x2b0 界域语义＝域词窗沿留⑤R607④⑤＋R601/R621 沿留清单余项承原样＝**R621②「四大体逐句＝R620② 承原样」就此闭合（落档不落码）**")
A("")
A("== provenance ==")
A(f"探针 evidence/parsers/probe_battle_big4seq_ev.py（builder gen_probe.py 自 Game.dll 机械读数注入·工作件 .local/battle-big4seq-ev-r622/ 不入仓）＝{PASS}/{PASS + FAIL} SELF-CHECK·PIN 全量自机读（extent/SEQ/caller/dw/跳转表/站锚/head8·零手抄）")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"BIG4SEQ" not in _old:
            print(f"[REFUSE] {SUMMARY} 已存在且非本探针产出（摘要守卫）")
            sys.exit(2)
    with open(SUMMARY, "wb") as f:
        f.write(want.encode("utf-8"))
    print(f"[WRITE] {SUMMARY} 落盘 sha256 {want_sha}")
elif "--check" in sys.argv:
    got = open(SUMMARY, "rb").read()
    got_sha = hashlib.sha256(got).hexdigest()
    check(f"摘要哈希对拍（盘面 {got_sha[:16]}… vs 现算 {want_sha[:16]}…）", got_sha == want_sha)

print(f"\nTOTAL: {PASS} PASS / {FAIL} FAIL")
probe_self = open(__file__, "rb").read()
print(f"probe sha256 {hashlib.sha256(probe_self).hexdigest()} {len(probe_self)}B")
if FAIL:
    sys.exit(1)
