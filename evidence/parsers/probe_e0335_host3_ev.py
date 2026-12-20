# -*- coding: utf-8 -*-
"""BATTLE-HOST3-EV probe: battle ledger R638 = R637 leftover-1 = census new
hosts (3) own-body expansion (extent pinned by DOMTAIL3, machine-joined here).

Extent join base = R637 PIN new_hosts (probe_e0335_domtail3_ev.py, machine-read).
Usage: python -I probe_e0335_host3_ev.py [--write|--check]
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
SUMMARY = ROOT + "/evidence/summaries/e0335-host3-ev.txt"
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
    return ins, (va, va + (cur - off0)), note


def rel_callers(target, opcode):
    hits = []
    for nm, sva, v, raw, rs in secs:
        if nm != ".text":
            continue
        blob = data[raw: raw + rs]
        end = rs - 5
        pos = 0
        while True:
            idx = blob.find(bytes([opcode]), pos)
            if idx < 0 or idx > end:
                break
            rel = int.from_bytes(blob[idx + 1: idx + 5], "little", signed=True)
            site = sva + idx
            if site + 5 + rel == target:
                hits.append(hex(site))
            pos = idx + 1
    return hits


def dword_hits(val):
    needle = struct.pack("<I", val)
    hits = {}
    for nm, sva, v, raw, rs in secs:
        blob = data[raw: raw + rs]
        pos = 0
        lst = []
        while True:
            idx = blob.find(needle, pos)
            if idx < 0:
                break
            lst.append(hex(sva + idx))
            pos = idx + 1
        if lst:
            hits[nm] = lst
    return hits


KNOWN = {}


def build_known():
    for k, v in PIN["anchor_bodies"].items():
        hv = int(k, 16)
        KNOWN.setdefault(hv, (v[0], v[1], v[2], v[3]))


def resolve_host(site, back=0x3000):
    for h, (st, en, n, note) in KNOWN.items():
        if st <= site < en:
            return h, "known"
    o0 = v2o(site)
    best = None
    for d in range(4, back):
        p = o0 - d
        if any(data[p: p + 3] == q for q in PROLOGUES):
            cand = site - d
            try:
                cnt, (st, en), _n = walk(cand)
            except Exception:
                continue
            if st <= site < en:
                best = cand
    if best is not None:
        return best, "outermost"
    best = None
    d = 1
    while d < back:
        p = o0 - d
        if data[p] == 0xCC and data[p + 1] != 0xCC:
            cand = site - d + 1
            try:
                cnt, (st, en), _n = walk(cand)
            except Exception:
                d += 1
                continue
            if st <= site < en:
                best = cand
        d += 1
    return (best, "ccpad") if best is not None else (None, "none")


def prev_via_host(host, site):
    ins, ext, note = walk(host)
    pa = None
    for a, s, t in ins:
        if a == site:
            break
        pa = (a, t)
    return [hex(pa[0]), pa[1]] if pa else None


PIN = json.loads(r'''
{
"dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
"hosts3": [
"0x6f6d1010",
"0x6f6dc9c0",
"0x6f6dca20"
],
"join_base": {
"0x6f6d1010": {
"bytes": 242,
"count": 76,
"boundary": "ret+cc(12)"
},
"0x6f6dc9c0": {
"bytes": 83,
"count": 32,
"boundary": "ret+cc(12)"
},
"0x6f6dca20": {
"bytes": 94,
"count": 38,
"boundary": "ret+cc(2)"
}
},
"bodies": {
"0x6f6d1010": {
"start": 1869418512,
"end": 1869418754,
"bytes": 242,
"insns": 76,
"boundary": "ret+cc(12)",
"sha": "59c679cf2d290230fe8848b4074c893a9989f2b680f13f7d371db7245dbb417e",
"head8": "558bec81ec140100",
"term": "ret 0x14",
"r637_join": true,
"seq": [
[
1869418512,
1,
"push ebp"
],
[
1869418513,
2,
"mov ebp, esp"
],
[
1869418515,
6,
"sub esp, 0x114"
],
[
1869418521,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1869418526,
2,
"xor eax, ebp"
],
[
1869418528,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1869418531,
7,
"cmp dword ptr [ecx + 0x1cc], 0"
],
[
1869418538,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1869418541,
3,
"mov edx, dword ptr [ebp + 0x10]"
],
[
1869418544,
1,
"push ebx"
],
[
1869418545,
3,
"mov ebx, dword ptr [ebp + 8]"
],
[
1869418548,
1,
"push esi"
],
[
1869418549,
1,
"push edi"
],
[
1869418550,
6,
"mov dword ptr [ebp - 0x110], ecx"
],
[
1869418556,
6,
"mov dword ptr [ebp - 0x10c], eax"
],
[
1869418562,
6,
"mov dword ptr [ebp - 0x114], edx"
],
[
1869418568,
2,
"je 0x6f6d1081"
],
[
1869418570,
2,
"xor edi, edi"
],
[
1869418572,
6,
"lea esi, [ecx + 0x1d4]"
],
[
1869418578,
4,
"cmp dword ptr [esi - 4], 0"
],
[
1869418582,
2,
"je 0x6f6d1072"
],
[
1869418584,
2,
"mov ecx, dword ptr [esi]"
],
[
1869418586,
2,
"test ecx, ecx"
],
[
1869418588,
2,
"je 0x6f6d1072"
],
[
1869418590,
3,
"push dword ptr [ebp + 0x18]"
],
[
1869418593,
1,
"push eax"
],
[
1869418594,
1,
"push ebx"
],
[
1869418595,
5,
"call 0x6f6de490"
],
[
1869418600,
2,
"test eax, eax"
],
[
1869418602,
2,
"jne 0x6f6d10c4"
],
[
1869418604,
6,
"mov eax, dword ptr [ebp - 0x10c]"
],
[
1869418610,
1,
"inc edi"
],
[
1869418611,
3,
"add esi, 8"
],
[
1869418614,
3,
"cmp edi, 2"
],
[
1869418617,
2,
"jl 0x6f6d1052"
],
[
1869418619,
6,
"mov ecx, dword ptr [ebp - 0x110]"
],
[
1869418625,
5,
"push 0x104"
],
[
1869418630,
6,
"lea eax, [ebp - 0x108]"
],
[
1869418636,
1,
"push eax"
],
[
1869418637,
1,
"push ebx"
],
[
1869418638,
5,
"call 0x6f6c8d40"
],
[
1869418643,
3,
"mov eax, dword ptr [ebp + 0x18]"
],
[
1869418646,
6,
"lea ecx, [ebp - 0x108]"
],
[
1869418652,
6,
"mov edx, dword ptr [ebp - 0x10c]"
],
[
1869418658,
1,
"push eax"
],
[
1869418659,
3,
"push dword ptr [ebp + 0x14]"
],
[
1869418662,
6,
"push dword ptr [ebp - 0x114]"
],
[
1869418668,
5,
"call 0x6f7020d0"
],
[
1869418673,
1,
"pop edi"
],
[
1869418674,
1,
"pop esi"
],
[
1869418675,
1,
"pop ebx"
],
[
1869418676,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1869418679,
2,
"xor ecx, ebp"
],
[
1869418681,
5,
"call 0x6f771125"
],
[
1869418686,
2,
"mov esp, ebp"
],
[
1869418688,
1,
"pop ebp"
],
[
1869418689,
3,
"ret 0x14"
],
[
1869418692,
3,
"mov eax, dword ptr [ebp + 0x18]"
],
[
1869418695,
6,
"mov ecx, dword ptr [ebp - 0x110]"
],
[
1869418701,
1,
"push eax"
],
[
1869418702,
3,
"push dword ptr [ebp + 0x14]"
],
[
1869418705,
6,
"push dword ptr [ebp - 0x114]"
],
[
1869418711,
7,
"mov ecx, dword ptr [ecx + edi*8 + 0x1d4]"
],
[
1869418718,
6,
"push dword ptr [ebp - 0x10c]"
],
[
1869418724,
1,
"push ebx"
],
[
1869418725,
5,
"call 0x6f6d0830"
],
[
1869418730,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1869418733,
5,
"mov eax, 1"
],
[
1869418738,
1,
"pop edi"
],
[
1869418739,
1,
"pop esi"
],
[
1869418740,
2,
"xor ecx, ebp"
],
[
1869418742,
1,
"pop ebx"
],
[
1869418743,
5,
"call 0x6f771125"
],
[
1869418748,
2,
"mov esp, ebp"
],
[
1869418750,
1,
"pop ebp"
],
[
1869418751,
3,
"ret 0x14"
]
],
"out_calls": [
[
1869418595,
"0x6f6de490"
],
[
1869418638,
"0x6f6c8d40"
],
[
1869418668,
"0x6f7020d0"
],
[
1869418681,
"0x6f771125"
],
[
1869418725,
"0x6f6d0830"
],
[
1869418743,
"0x6f771125"
]
],
"vt_calls": []
},
"0x6f6dc9c0": {
"start": 1869466048,
"end": 1869466131,
"bytes": 83,
"insns": 32,
"boundary": "ret+cc(12)",
"sha": "5c18d42a61f0d4468b49a69653179aceb252354507d8583ddb6477602166bb45",
"head8": "558bec568b750857",
"term": "ret 0x10",
"r637_join": true,
"seq": [
[
1869466048,
1,
"push ebp"
],
[
1869466049,
2,
"mov ebp, esp"
],
[
1869466051,
1,
"push esi"
],
[
1869466052,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1869466055,
1,
"push edi"
],
[
1869466056,
3,
"push dword ptr [ebp + 0x14]"
],
[
1869466059,
3,
"push dword ptr [ebp + 0x10]"
],
[
1869466062,
1,
"push esi"
],
[
1869466063,
5,
"call 0x6f6d4e60"
],
[
1869466068,
2,
"mov edi, eax"
],
[
1869466070,
2,
"mov dword ptr [edi], esi"
],
[
1869466072,
3,
"mov eax, dword ptr [edi + 0x14]"
],
[
1869466075,
3,
"mov esi, dword ptr [ebp + 0xc]"
],
[
1869466078,
2,
"cmp eax, esi"
],
[
1869466080,
2,
"je 0x6f6dca0b"
],
[
1869466082,
2,
"test eax, eax"
],
[
1869466084,
2,
"je 0x6f6dc9f8"
],
[
1869466086,
2,
"push 0"
],
[
1869466088,
5,
"push 0xad7"
],
[
1869466093,
5,
"push 0x6f9518fc"
],
[
1869466098,
1,
"push eax"
],
[
1869466099,
5,
"call 0x6f1205ce"
],
[
1869466104,
5,
"push 0xad8"
],
[
1869466109,
5,
"push 0x6f9518fc"
],
[
1869466114,
1,
"push esi"
],
[
1869466115,
5,
"call 0x6f120688"
],
[
1869466120,
3,
"mov dword ptr [edi + 0x14], eax"
],
[
1869466123,
2,
"mov eax, edi"
],
[
1869466125,
1,
"pop edi"
],
[
1869466126,
1,
"pop esi"
],
[
1869466127,
1,
"pop ebp"
],
[
1869466128,
3,
"ret 0x10"
]
],
"out_calls": [
[
1869466063,
"0x6f6d4e60"
],
[
1869466099,
"0x6f1205ce"
],
[
1869466115,
"0x6f120688"
]
],
"vt_calls": []
},
"0x6f6dca20": {
"start": 1869466144,
"end": 1869466238,
"bytes": 94,
"insns": 38,
"boundary": "ret+cc(2)",
"sha": "bbfc317fd7e643f0dd6aab1b194b66aab5afcc0fe27d283dedebddd5337ab23b",
"head8": "558bec538b5d0856",
"term": "ret 0xc",
"r637_join": true,
"seq": [
[
1869466144,
1,
"push ebp"
],
[
1869466145,
2,
"mov ebp, esp"
],
[
1869466147,
1,
"push ebx"
],
[
1869466148,
3,
"mov ebx, dword ptr [ebp + 8]"
],
[
1869466151,
1,
"push esi"
],
[
1869466152,
1,
"push edi"
],
[
1869466153,
1,
"push ebx"
],
[
1869466154,
2,
"mov edi, ecx"
],
[
1869466156,
5,
"call 0x6f120694"
],
[
1869466161,
3,
"push dword ptr [ebp + 0x10]"
],
[
1869466164,
2,
"mov esi, eax"
],
[
1869466166,
2,
"mov ecx, edi"
],
[
1869466168,
3,
"push dword ptr [ebp + 0xc]"
],
[
1869466171,
1,
"push esi"
],
[
1869466172,
5,
"call 0x6f6d4e60"
],
[
1869466177,
2,
"mov edi, eax"
],
[
1869466179,
2,
"mov dword ptr [edi], esi"
],
[
1869466181,
3,
"mov eax, dword ptr [edi + 0x14]"
],
[
1869466184,
2,
"cmp eax, ebx"
],
[
1869466186,
2,
"je 0x6f6dca75"
],
[
1869466188,
2,
"test eax, eax"
],
[
1869466190,
2,
"je 0x6f6dca62"
],
[
1869466192,
2,
"push 0"
],
[
1869466194,
5,
"push 0xad7"
],
[
1869466199,
5,
"push 0x6f9518fc"
],
[
1869466204,
1,
"push eax"
],
[
1869466205,
5,
"call 0x6f1205ce"
],
[
1869466210,
5,
"push 0xad8"
],
[
1869466215,
5,
"push 0x6f9518fc"
],
[
1869466220,
1,
"push ebx"
],
[
1869466221,
5,
"call 0x6f120688"
],
[
1869466226,
3,
"mov dword ptr [edi + 0x14], eax"
],
[
1869466229,
2,
"mov eax, edi"
],
[
1869466231,
1,
"pop edi"
],
[
1869466232,
1,
"pop esi"
],
[
1869466233,
1,
"pop ebx"
],
[
1869466234,
1,
"pop ebp"
],
[
1869466235,
3,
"ret 0xc"
]
],
"out_calls": [
[
1869466156,
"0x6f120694"
],
[
1869466172,
"0x6f6d4e60"
],
[
1869466205,
"0x6f1205ce"
],
[
1869466221,
"0x6f120688"
]
],
"vt_calls": []
}
},
"census": {
"0x6f6d1010": {
"e8": [
"0x6f6c51fa",
"0x6f6c5281",
"0x6f6c52b2",
"0x6f6c5317",
"0x6f6c555a",
"0x6f6c61c4",
"0x6f6c6367",
"0x6f6c63d9",
"0x6f6ca41f",
"0x6f6d3963",
"0x6f6d39b4",
"0x6f6d5b53",
"0x6f6d5bb3",
"0x6f6d5cc3",
"0x6f6d5d3e",
"0x6f6db6d4",
"0x6f6dbc8b",
"0x6f6dbca4",
"0x6f6dbcf8",
"0x6f6dbdf9",
"0x6f6dbe4e",
"0x6f6de704",
"0x6f6e19d5",
"0x6f6e5129",
"0x6f6e51d9",
"0x6f6e664e",
"0x6f6e666f",
"0x6f6e66d2",
"0x6f6e6743",
"0x6f6e68cd",
"0x6f6e68eb"
],
"e9": [],
"dw": {},
"windows": {
"0x6f6c51fa": {
"kind": "e8",
"after": "5f5e5b8b4dfc33cde819bf0a",
"prev": [
"0x6f6c51f9",
"push eax"
],
"host": "0x6f6c5190",
"how": "outermost"
},
"0x6f6c5281": {
"kind": "e8",
"after": "5f5e5b8b4dfc33cde892be0a",
"prev": [
"0x6f6c5280",
"push eax"
],
"host": "0x6f6c5230",
"how": "outermost"
},
"0x6f6c52b2": {
"kind": "e8",
"after": "5f5e5b8b4dfc33cde861be0a",
"prev": [
"0x6f6c52b1",
"push eax"
],
"host": "0x6f6c5230",
"how": "outermost"
},
"0x6f6c5317": {
"kind": "e8",
"after": "5f5e5b8b4dfc33cde8fcbd0a",
"prev": [
"0x6f6c5316",
"push eax"
],
"host": "0x6f6c5230",
"how": "outermost"
},
"0x6f6c555a": {
"kind": "e8",
"after": "5e8b4dfc5f33cd5be8b9bb0a",
"prev": [
"0x6f6c5559",
"push eax"
],
"host": "0x6f6c54e0",
"how": "outermost"
},
"0x6f6c61c4": {
"kind": "e8",
"after": "8b4dfc5f33cd5ee850af0a00",
"prev": [
"0x6f6c61c3",
"push eax"
],
"host": "0x6f6c6190",
"how": "outermost"
},
"0x6f6c6367": {
"kind": "e8",
"after": "8b4dfc5f33cd5ee8adad0a00",
"prev": [
"0x6f6c6365",
"mov ecx, edi"
],
"host": "0x6f6c6330",
"how": "outermost"
},
"0x6f6c63d9": {
"kind": "e8",
"after": "5e8b4dfc5f33cd5be83aad0a",
"prev": [
"0x6f6c63d8",
"push eax"
],
"host": "0x6f6c6380",
"how": "outermost"
},
"0x6f6ca41f": {
"kind": "e8",
"after": "ff75148bd78d8df4fbffffe8",
"prev": [
"0x6f6ca41e",
"push eax"
],
"host": "0x6f6ca3e0",
"how": "outermost"
},
"0x6f6d3963": {
"kind": "e8",
"after": "8b4dfc5f33cd5ee8b1d70900",
"prev": [
"0x6f6d3962",
"push eax"
],
"host": "0x6f6d3930",
"how": "outermost"
},
"0x6f6d39b4": {
"kind": "e8",
"after": "8b4dfc5f33cd5ee860d70900",
"prev": [
"0x6f6d39b3",
"push eax"
],
"host": "0x6f6d3980",
"how": "outermost"
},
"0x6f6d5b53": {
"kind": "e8",
"after": "8b4dfc5f33cd5ee8c1b50900",
"prev": [
"0x6f6d5b52",
"push eax"
],
"host": "0x6f6d5b20",
"how": "outermost"
},
"0x6f6d5bb3": {
"kind": "e8",
"after": "8b4dfc5f33cd5ee861b50900",
"prev": [
"0x6f6d5bb2",
"push eax"
],
"host": "0x6f6d5b80",
"how": "outermost"
},
"0x6f6d5cc3": {
"kind": "e8",
"after": "8b4dfc5f33cd5ee851b40900",
"prev": [
"0x6f6d5cc2",
"push eax"
],
"host": "0x6f6d5c90",
"how": "outermost"
},
"0x6f6d5d3e": {
"kind": "e8",
"after": "ff75108bd78d8df4fbffffe8",
"prev": [
"0x6f6d5d3d",
"push eax"
],
"host": "0x6f6d5d00",
"how": "outermost"
},
"0x6f6db6d4": {
"kind": "e8",
"after": "8b4dfc5f33cd5ee8405a0900",
"prev": [
"0x6f6db6d3",
"push eax"
],
"host": "0x6f6db6a0",
"how": "outermost"
},
"0x6f6dbc8b": {
"kind": "e8",
"after": "803e00754a6a00575668bc8d",
"prev": [
"0x6f6dbc88",
"mov byte ptr [esi], 0"
],
"host": "0x6f6dbc50",
"how": "outermost"
},
"0x6f6dbca4": {
"kind": "e8",
"after": "803e0075316a006804010000",
"prev": [
"0x6f6dbca3",
"push eax"
],
"host": "0x6f6dbc50",
"how": "outermost"
},
"0x6f6dbcf8": {
"kind": "e8",
"after": "85c0742380bdf0feffff2074",
"prev": [
"0x6f6dbcf7",
"push eax"
],
"host": "0x6f6dbc50",
"how": "outermost"
},
"0x6f6dbdf9": {
"kind": "e8",
"after": "803e0075316a006804010000",
"prev": [
"0x6f6dbdf7",
"mov ecx, ebx"
],
"host": "0x6f6dbdc0",
"how": "outermost"
},
"0x6f6dbe4e": {
"kind": "e8",
"after": "85c0742380bdf0feffff2074",
"prev": [
"0x6f6dbe4d",
"push eax"
],
"host": "0x6f6dbdc0",
"how": "outermost"
},
"0x6f6de704": {
"kind": "e8",
"after": "8b4dfc5f33cd5ee8102a0900",
"prev": [
"0x6f6de703",
"push eax"
],
"host": "0x6f6de580",
"how": "outermost"
},
"0x6f6e19d5": {
"kind": "e8",
"after": "5b85c075108b4dfc33cde83c",
"prev": [
"0x6f6e19d4",
"push eax"
],
"host": "0x6f6e1980",
"how": "outermost"
},
"0x6f6e5129": {
"kind": "e8",
"after": "8b4dfc5f33cd5ee8ebbf0800",
"prev": [
"0x6f6e5128",
"push eax"
],
"host": "0x6f6e5020",
"how": "outermost"
},
"0x6f6e51d9": {
"kind": "e8",
"after": "8b4dfc5f33cd5ee83bbf0800",
"prev": [
"0x6f6e51d8",
"push eax"
],
"host": "0x6f6e5190",
"how": "outermost"
},
"0x6f6e664e": {
"kind": "e8",
"after": "85c0751d5068000400008d85",
"prev": [
"0x6f6e664d",
"push eax"
],
"host": "0x6f6e6610",
"how": "outermost"
},
"0x6f6e666f": {
"kind": "e8",
"after": "ff75108bd78d8df4fbffffe8",
"prev": [
"0x6f6e666e",
"push eax"
],
"host": "0x6f6e6610",
"how": "outermost"
},
"0x6f6e66d2": {
"kind": "e8",
"after": "8d4dece84126feff8b4dfc5f",
"prev": [
"0x6f6e66d1",
"push eax"
],
"host": "0x6f6e66a0",
"how": "outermost"
},
"0x6f6e6743": {
"kind": "e8",
"after": "8b4dfc5f33cd5ee8d1a90800",
"prev": [
"0x6f6e6742",
"push eax"
],
"host": "0x6f6e6710",
"how": "outermost"
},
"0x6f6e68cd": {
"kind": "e8",
"after": "6a0068040100008d85f0feff",
"prev": [
"0x6f6e68cc",
"push eax"
],
"host": "0x6f6e6830",
"how": "outermost"
},
"0x6f6e68eb": {
"kind": "e8",
"after": "85c074288a85f0feffff84c0",
"prev": [
"0x6f6e68ea",
"push eax"
],
"host": "0x6f6e6830",
"how": "outermost"
}
}
},
"0x6f6dc9c0": {
"e8": [],
"e9": [],
"dw": {},
"windows": {}
},
"0x6f6dca20": {
"e8": [],
"e9": [],
"dw": {},
"windows": {}
}
},
"out_h3": {
"0x6f1205ce": {
"bytes": 408,
"insns": 70,
"boundary": "ret+cc(10)",
"head8": "ff25c8e5946fff25",
"sha": "3f3ffcd44c9bfceab9ba83616531838562425f243bf107d3a841ab5dc338be0f",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0053.md",
"docs\\evidence\\e0054.md",
"docs\\evidence\\e0061.md"
],
"prior_join": false
},
"0x6f120688": {
"bytes": 222,
"insns": 39,
"boundary": "ret+cc(10)",
"head8": "ff25b8e6946fff25",
"sha": "b313f4cc2ff147693f22abbdf8a579bb8a19c6b1861f79112f56c409028893ef",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0053.md",
"docs\\evidence\\e0054.md",
"docs\\evidence\\e0213.md"
],
"prior_join": false
},
"0x6f120694": {
"bytes": 210,
"insns": 37,
"boundary": "ret+cc(10)",
"head8": "ff25c0e6946fff25",
"sha": "c00f6421efa87d3830974e98eef79e001ac7decdefb843d56308cc5e2253dcf6",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0096.md",
"docs\\evidence\\e0147.md",
"docs\\evidence\\e0149.md"
],
"prior_join": false
},
"0x6f6c8d40": {
"bytes": 148,
"insns": 58,
"boundary": "ret+cc(12)",
"head8": "558bec568b750857",
"sha": "cee1545b781b18e03118de839aba3f5470944c09ae026ff363013858062571f7",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0281.md",
"docs\\evidence\\e0300.md"
],
"prior_join": false
},
"0x6f6d0830": {
"bytes": 359,
"insns": 94,
"boundary": "ret+cc(9)",
"head8": "558bec6aff68fb0f",
"sha": "5160c7608a135ac71ce13621d702d4a24de5f084a1b2054785167f49f35bc32c",
"term": "ret 0x14",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0281.md",
"docs\\evidence\\e0335.md",
"docs\\evidence\\e0340.md"
],
"prior_join": false
},
"0x6f6d4e60": {
"bytes": 156,
"insns": 64,
"boundary": "ret+cc(4)",
"head8": "558bec53568bf157",
"sha": "c8c56a4bd5f69b0a795129de1a0bd3976e9a209bddabf6de1b950bd45ddbcfe8",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
],
"prior_join": false
},
"0x6f6de490": {
"bytes": 23,
"insns": 9,
"boundary": "ret+cc(9)",
"head8": "558bec6a00ff7510",
"sha": "73317d65ecde39f99718b8f7abead9c119cbd431a4024ba56721c4f41d32e4fb",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0281.md",
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
],
"prior_join": false
},
"0x6f7020d0": {
"bytes": 56,
"insns": 23,
"boundary": "ret+cc(8)",
"head8": "558bec53ff7510ff",
"sha": "d6a26b1755380948c47b073d0e9512ae9b10c11f272e1ae01a033ba2a2494cd6",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0281.md",
"docs\\evidence\\e0300.md"
],
"prior_join": false
},
"0x6f771125": {
"bytes": 238,
"insns": 77,
"boundary": "seamless",
"head8": "3b0d74a7b66f7502",
"sha": "47c2d50240a7f407bb2800ee0849320f853394bcb21de8e7bae64bea372bd819",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0020.md",
"docs\\evidence\\e0099.md",
"docs\\evidence\\e0127.md"
],
"prior_join": true
}
},
"profiles": {
"0x6f6d1010": {
"thiscall": null,
"domains": [
"0x10",
"0x18",
"0xc"
],
"gates": [
[
"0x6f6d1023",
"cmp dword ptr [ecx + 0x1cc], 0"
]
],
"term": "ret 0x14",
"n_calls": 6,
"n_vt": 0
},
"0x6f6dc9c0": {
"thiscall": null,
"domains": [
"0x14",
"0xc"
],
"gates": [],
"term": "ret 0x10",
"n_calls": 3,
"n_vt": 0
},
"0x6f6dca20": {
"thiscall": null,
"domains": [
"0x14"
],
"gates": [],
"term": "ret 0xc",
"n_calls": 4,
"n_vt": 0
}
},
"anchor_bodies": {
"0x6f6d1010": [
1869418512,
1869418754,
76,
"ret+cc(12)"
],
"0x6f6dc9c0": [
1869466048,
1869466131,
32,
"ret+cc(12)"
],
"0x6f6dca20": [
1869466144,
1869466238,
38,
"ret+cc(2)"
]
},
"doc_presence": [
[
"r637_note",
"docs/evidence/e0335.md",
"## 增补（DOMTAIL3-EV"
]
]
}
''')


# ---------- S0 identity ----------
check("S0.dll_sha", dll_sha == PIN["dll_sha"])

H3 = PIN["hosts3"]
JB = PIN["join_base"]
build_known()

# ---------- S1 extent re-pin join (3, R637 PIN new_hosts zero drift) ----------
ok1 = True
for t in H3:
    hv = int(t, 16)
    ins, ext, note = walk(hv)
    p = PIN["bodies"][t]
    j = JB[t]
    if not (len(ins) == p["insns"] == j["count"] and note == p["boundary"] == j["boundary"]
            and ext[1] - hv == p["bytes"] == j["bytes"]
            and hashlib.sha256(data[v2o(hv): v2o(hv) + p["bytes"]]).hexdigest() == p["sha"]):
        ok1 = False
check("S1.extents_3", ok1)

# ---------- S2 full SEQ equality ----------
ok2 = True
for t in H3:
    ins, _, _ = walk(int(t, 16))
    if [[a, s, x] for a, s, x in ins] != PIN["bodies"][t]["seq"]:
        ok2 = False
check("S2.seq_3", ok2)

# ---------- S3 census three channels ----------
ok3 = True
for t in H3:
    c = PIN["census"][t]
    if not (rel_callers(int(t, 16), 0xE8) == c["e8"] and rel_callers(int(t, 16), 0xE9) == c["e9"]
            and dword_hits(int(t, 16)) == c["dw"]):
        ok3 = False
check("S3.census_3", ok3)
check("S3.slot_hosts", len(PIN["census"]["0x6f6dc9c0"]["e8"]) == 0
      and len(PIN["census"]["0x6f6dc9c0"]["e9"]) == 0
      and len(PIN["census"]["0x6f6dca20"]["e8"]) == 0
      and len(PIN["census"]["0x6f6dca20"]["e9"]) == 0)
check("S3.1010.e8_31", len(PIN["census"]["0x6f6d1010"]["e8"]) == 31)

# ---------- S4 station windows ----------
build_known()
ok4 = True
for t in H3:
    c = PIN["census"][t]
    for site_s, w in c["windows"].items():
        site = int(site_s, 16)
        h, how = resolve_host(site)
        prev = prev_via_host(h, site) if h else None
        got = {"kind": w["kind"], "after": w["after"], "prev": prev,
               "host": hex(h) if h else None, "how": how}
        if got != w:
            ok4 = False
check("S4.windows", ok4)

# ---------- S5 out-callees (all prior-pinned = converged) ----------
docs_files = sorted((Path(ROOT) / "docs").rglob("*.md"))
OUTS = PIN["out_h3"]
ok5 = True
for k, pp in OUTS.items():
    hv = int(k, 16)
    i5, e5, n5 = walk(hv)
    if not (len(i5) == pp["insns"] and n5 == pp["boundary"] and e5[1] - hv == pp["bytes"]
            and hashlib.sha256(data[v2o(hv): v2o(hv) + pp["bytes"]]).hexdigest() == pp["sha"]
            and data[v2o(hv): v2o(hv) + 8].hex() == pp["head8"]):
        ok5 = False
check("S5.out_extents", ok5)
zero = [k for k, pp in OUTS.items() if not any(
    re.search(k[2:].encode(), f.read_bytes(), re.IGNORECASE) for f in docs_files)]
check("S5.docs_zero_set", sorted(zero) == sorted(k for k, pp in OUTS.items() if pp["docs_zero"]))
ok5b = True
for t in H3:
    p = PIN["bodies"][t]
    calls = [[a, x.split()[-1]] for a, s, x in p["seq"] if x.startswith("call 0x")]
    vt = [[a, x] for a, s, x in p["seq"] if x.startswith("call dword ptr [") or x == "call eax"]
    if calls != p["out_calls"] or vt != p["vt_calls"]:
        ok5b = False
check("S5.call_tables", ok5b)

# ---------- S6 mechanical profiles ----------
ok6 = True
for t, prof in PIN["profiles"].items():
    seq = PIN["bodies"][t]["seq"]
    thiscall = None
    for a, s, x in seq[:4]:
        m = re.match(r"mov (\w+), ecx$", x)
        if m:
            thiscall = m.group(1)
            break
    doms = set()
    for _a, _s, x in seq:
        m = re.match(r"mov \w+, dword ptr \[(?:ecx|e[a-d]x|e[sd]i|e[bx]p) \+ (0x[0-9a-f]+)\]$", x)
        if m:
            doms.add(m.group(1))
    gates = [[hex(a), x] for a, s, x in seq if re.match(r"(cmp|test) ", x) and ("0x" in x)][:8]
    if not (prof["thiscall"] == thiscall and prof["domains"] == sorted(doms)[:10]
            and prof["gates"] == gates and prof["term"] == seq[-1][2]):
        ok6 = False
check("S6.profiles", ok6)

# ---------- S7 doc presence ----------
for name, path, needle in PIN["doc_presence"]:
    b = (Path(ROOT) / path).read_bytes()
    check(f"S7.{name}", needle.encode("utf-8") in b)

# ---------- summary ----------
lines = []
A = lines.append
P = PIN
B = P["bodies"]
CC = P["census"]
PROF = P["profiles"]


def one(t):
    b = B[t]
    c = CC[t]
    pr = PROF[t]
    dw = {s: len(v) for s, v in c["dw"].items()} or "零"
    return (f"{t} {b['bytes']}B/{b['insns']} {b['boundary']} thiscall {pr['thiscall'] or '非标'}·term {pr['term']}"
            f"·callee {pr['n_calls']}·vt {pr['n_vt']}·E8 {len(c['e8'])}/E9 {len(c['e9'])}/dw {dw}")


A("HOST3 G0 identity＝Game.dll sha256 " + P["dll_sha"][:16] + "…" + P["dll_sha"][-4:]
  + "＝battle 台账 R638＝R637 节沿留移交①兑现＝census 新宿主 3 件 own-body 逐句展开（extent R637 PIN new_hosts 已钉·join 补 sha/head8 机读）＝零桥 capstone＋PE 直读 零新 REA job〔查库先行＝3 靶 extent 全 R637 PIN new_hosts 既钉（probe_e0335_domtail3_ev.py 机读提取零手抄）＝own-body SEQ 机读层全库零在档空洞成立（python os.walk 逐文件字节检索）＝出站 callee 去重 9 枚归容＝**收敛形（docs 零命中 0 枚·全既档/前刀 join）**〕")

A("")
A("== S1 主面 3 宿主 own-body 逐句（extent R637 live join 零漂移·机械画像） ==")
for t in H3:
    b = B[t]
    c = CC[t]
    pr = PROF[t]
    dw = {s: len(v) for s, v in c["dw"].items()} or "零"
    A(f"·{t} [{t},0x{b['start'] + b['bytes']:x}) {b['bytes']}B/{b['insns']} {b['boundary']} sha {b['sha'][:16]}… head8 {b['head8']}＝R637 PIN new_hosts live join 零漂移（bytes/count/boundary 恒等·sha/head8 本刀补钉）＝thiscall {pr['thiscall'] or '非标'}·term {pr['term']}·出站 callee {pr['n_calls']}·虚调 {pr['n_vt']}＝E8 恰 {len(c['e8'])}/E9 恰 {len(c['e9'])}/dw {dw}＝域读 {' '.join(pr['domains']) if pr['domains'] else '无'}")

A("")
A("== S2 亮点面 ==")
A("0x6f6d1010＝242B/76·E8 恰 31 站＝高频共享宿主（31 站直调＝转发/查读集散形）")
A("0x6f6dc9c0/0x6f6dca20＝E8/E9 全零＝**纯 slot 表驱动形宿主**（进入通道 vtable slot·vtable 全表归属＝域窗沿留）")

A("")
A("== S3 出站 callee 归容（docs 全库 grep·python os.walk 通道） ==")
A("3 体出站 callee 去重 9 枚＝docs 零命中 0 枚＝**收敛形（递归展开到既钉集合闭合·本刀零新钉）**＝全部既档/R624–R637 PIN join 引用即闭零重证")

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("3 宿主身份汇总（机读形）＝高频共享查读集散宿主＋纯 slot 表驱动宿主两件＝域偏移语义/id 业务名 UNPROVEN 不猜＝沿留②域词面归域词窗")

A("")
A("== 沿留移交（R639 起·按需域窗） ==")
A("①纯 slot 表驱动宿主（0x6f6dc9c0/0x6f6dca20）vtable slot 归属＝域窗沿留＝②域词面＝域词窗沿留＝③R622③④⑤＋R623①–④＋R624③④＋R626③④＋R627③④＋R628③④＋R629③④＋R631③④＋R632③④＋R633③④＋R635③④＋R636③④＋R637②承原样＝**R637 节沿留移交①「census 新宿主 3 件 own-body 逐句」就此闭合（落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_host3_ev.py（builder .local/host3-ev-r638/ 不入仓·PIN 自 Game.dll 机械读数＋R637 PIN join 基准机读提取）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"HOST3" not in _old:
            print(f"[REFUSE] {SUMMARY} 已存在且非本探针产出（摘要守卫）")
            sys.exit(2)
    with open(SUMMARY, "wb") as f:
        f.write(want.encode("utf-8"))
    print(f"[WRITE] {SUMMARY} 落盘 sha256 {want_sha}")
elif "--check" in sys.argv:
    got = open(SUMMARY, "rb").read()
    got_sha = hashlib.sha256(got).hexdigest()
    check(f"摘要哈希对拍（盘面 {got_sha[:16]}… vs 现算 {want_sha[:16]}…）", got_sha == want_sha)

print(f"SELF-CHECK {PASS}/{PASS + FAIL} PASS {FAIL} FAIL")
if FAIL:
    sys.exit(1)
