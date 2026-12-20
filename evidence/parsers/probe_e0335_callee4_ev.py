# -*- coding: utf-8 -*-
"""BATTLE-CALLEE4-EV probe: battle ledger R632 = R631 leftover-1 = 4 sixth-level
docs-zero callees own-body expansion.

Zero bridge capstone + PE direct read. Zero REA job. Zero execution.
PIN below was machine-read from Game.dll by the builder
(.local/newhost9-ev-r624/gen_probe.py); runtime recomputes everything and compares.
Extent join base = R624 probe PIN (probe_e0335_newhost9_ev.py hosts /
out_callees, 51 entries machine-extracted). Doc joins: e0256 s8.2 / e0308 /
e0340 / e0250 / e0294 / e0330 / e0333 (segment-level prior records).
Usage: python -I probe_e0335_callee4_ev.py [--write|--check]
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
SUMMARY = ROOT + "/evidence/summaries/e0335-callee4-ev.txt"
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
    for k in ("0x6F568130", "0x6F5871D0", "0x6F3E0540", "0x6F408360", "0x6F408580"):
        hv = int(k, 16)
        ins, ext, note = walk(hv)
        KNOWN[hv] = (ext[0], ext[1], len(ins), note)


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
"callees4": [
"0x6f12074e",
"0x6f323f00",
"0x6f3251f0",
"0x6f3b4630"
],
"join_base": {
"0x6f12074e": {
"bytes": 24,
"insns": 6,
"boundary": "ret+cc(10)",
"sha": "148c56ce171873f1899dbf30806ad03faf7de8a85792d87e4ad95669a96875fd",
"head8": "ff2544e7946fff25"
},
"0x6f323f00": {
"bytes": 93,
"insns": 39,
"boundary": "ret+cc(3)",
"sha": "6b7c13c84de8169e539219c629d1b8c6946712b4dcab2295767a808757b35c89",
"head8": "558bec56ff7510ff"
},
"0x6f3251f0": {
"bytes": 374,
"insns": 131,
"boundary": "ret+cc(10)",
"sha": "f548f1746120bf3b5391eb1918bd0b7ed4db424ec75b6c248cade261ff69928b",
"head8": "558bec81ec100100"
},
"0x6f3b4630": {
"bytes": 72,
"insns": 28,
"boundary": "ret+cc(8)",
"sha": "f7f59203f5ebc2c2779c084500cb57d45699d173d1c0669f8211005d5e8f1114",
"head8": "558bec8b4508568b"
}
},
"bodies": {
"0x6f12074e": {
"start": 1863452494,
"end": 1863452518,
"bytes": 24,
"insns": 6,
"boundary": "ret+cc(10)",
"sha": "148c56ce171873f1899dbf30806ad03faf7de8a85792d87e4ad95669a96875fd",
"head8": "ff2544e7946fff25",
"term": "ret",
"r627_join": true,
"seq": [
[
1863452494,
6,
"jmp dword ptr [0x6f94e744]"
],
[
1863452500,
6,
"jmp dword ptr [0x6f94e748]"
],
[
1863452506,
6,
"jmp dword ptr [0x6f94e74c]"
],
[
1863452512,
3,
"mov byte ptr [ecx], 0"
],
[
1863452515,
2,
"mov eax, ecx"
],
[
1863452517,
1,
"ret"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f323f00": {
"start": 1865563904,
"end": 1865563997,
"bytes": 93,
"insns": 39,
"boundary": "ret+cc(3)",
"sha": "6b7c13c84de8169e539219c629d1b8c6946712b4dcab2295767a808757b35c89",
"head8": "558bec56ff7510ff",
"term": "ret 0xc",
"r627_join": true,
"seq": [
[
1865563904,
1,
"push ebp"
],
[
1865563905,
2,
"mov ebp, esp"
],
[
1865563907,
1,
"push esi"
],
[
1865563908,
3,
"push dword ptr [ebp + 0x10]"
],
[
1865563911,
3,
"push dword ptr [ebp + 0xc]"
],
[
1865563914,
3,
"push dword ptr [ebp + 8]"
],
[
1865563917,
5,
"call 0x6f3251f0"
],
[
1865563922,
2,
"mov esi, eax"
],
[
1865563924,
2,
"test esi, esi"
],
[
1865563926,
2,
"je 0x6f323f55"
],
[
1865563928,
3,
"cmp byte ptr [esi], 0"
],
[
1865563931,
2,
"je 0x6f323f55"
],
[
1865563933,
1,
"push esi"
],
[
1865563934,
5,
"call 0x6f1206e2"
],
[
1865563939,
2,
"xor ecx, ecx"
],
[
1865563941,
2,
"test eax, eax"
],
[
1865563943,
2,
"jle 0x6f323f42"
],
[
1865563945,
7,
"lea esp, [esp]"
],
[
1865563952,
3,
"mov dl, byte ptr [ecx + esi]"
],
[
1865563955,
3,
"cmp dl, 0x30"
],
[
1865563958,
2,
"jl 0x6f323f4d"
],
[
1865563960,
3,
"cmp dl, 0x39"
],
[
1865563963,
2,
"jg 0x6f323f4d"
],
[
1865563965,
1,
"inc ecx"
],
[
1865563966,
2,
"cmp ecx, eax"
],
[
1865563968,
2,
"jl 0x6f323f30"
],
[
1865563970,
1,
"push esi"
],
[
1865563971,
5,
"call 0x6f12074e"
],
[
1865563976,
1,
"pop esi"
],
[
1865563977,
1,
"pop ebp"
],
[
1865563978,
3,
"ret 0xc"
],
[
1865563981,
3,
"movsx eax, byte ptr [esi]"
],
[
1865563984,
1,
"pop esi"
],
[
1865563985,
1,
"pop ebp"
],
[
1865563986,
3,
"ret 0xc"
],
[
1865563989,
3,
"or eax, 0xffffffff"
],
[
1865563992,
1,
"pop esi"
],
[
1865563993,
1,
"pop ebp"
],
[
1865563994,
3,
"ret 0xc"
]
],
"out_calls": [
[
1865563917,
"0x6f3251f0"
],
[
1865563934,
"0x6f1206e2"
],
[
1865563971,
"0x6f12074e"
]
],
"vt_calls": []
},
"0x6f3251f0": {
"start": 1865568752,
"end": 1865569126,
"bytes": 374,
"insns": 131,
"boundary": "ret+cc(10)",
"sha": "f548f1746120bf3b5391eb1918bd0b7ed4db424ec75b6c248cade261ff69928b",
"head8": "558bec81ec100100",
"term": "ret 0xc",
"r627_join": true,
"seq": [
[
1865568752,
1,
"push ebp"
],
[
1865568753,
2,
"mov ebp, esp"
],
[
1865568755,
6,
"sub esp, 0x110"
],
[
1865568761,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1865568766,
2,
"xor eax, ebp"
],
[
1865568768,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1865568771,
1,
"push ebx"
],
[
1865568772,
3,
"mov ebx, dword ptr [ebp + 0x10]"
],
[
1865568775,
1,
"push esi"
],
[
1865568776,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1865568779,
1,
"push edi"
],
[
1865568780,
3,
"mov edi, dword ptr [ebp + 0xc]"
],
[
1865568783,
6,
"mov dword ptr [ebp - 0x110], ecx"
],
[
1865568789,
5,
"call 0x6f323b90"
],
[
1865568794,
6,
"mov dword ptr [ebp - 0x10c], eax"
],
[
1865568800,
2,
"test eax, eax"
],
[
1865568802,
2,
"je 0x6f325252"
],
[
1865568804,
1,
"push edi"
],
[
1865568805,
1,
"push esi"
],
[
1865568806,
2,
"mov ecx, eax"
],
[
1865568808,
5,
"call 0x6f022250"
],
[
1865568813,
2,
"test eax, eax"
],
[
1865568815,
2,
"je 0x6f325252"
],
[
1865568817,
6,
"mov ecx, dword ptr [ebp - 0x10c]"
],
[
1865568823,
1,
"push ebx"
],
[
1865568824,
1,
"push edi"
],
[
1865568825,
1,
"push esi"
],
[
1865568826,
5,
"call 0x6f022160"
],
[
1865568831,
1,
"pop edi"
],
[
1865568832,
1,
"pop esi"
],
[
1865568833,
1,
"pop ebx"
],
[
1865568834,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1865568837,
2,
"xor ecx, ebp"
],
[
1865568839,
5,
"call 0x6f771125"
],
[
1865568844,
2,
"mov esp, ebp"
],
[
1865568846,
1,
"pop ebp"
],
[
1865568847,
3,
"ret 0xc"
],
[
1865568850,
5,
"call 0x6f021fb0"
],
[
1865568855,
1,
"push edi"
],
[
1865568856,
1,
"push esi"
],
[
1865568857,
2,
"mov ecx, eax"
],
[
1865568859,
6,
"mov dword ptr [ebp - 0x10c], eax"
],
[
1865568865,
5,
"call 0x6f022250"
],
[
1865568870,
2,
"test eax, eax"
],
[
1865568872,
2,
"jne 0x6f325231"
],
[
1865568874,
5,
"call 0x6f68ea50"
],
[
1865568879,
1,
"push ebx"
],
[
1865568880,
1,
"push edi"
],
[
1865568881,
1,
"push esi"
],
[
1865568882,
2,
"mov ecx, eax"
],
[
1865568884,
6,
"mov dword ptr [ebp - 0x10c], eax"
],
[
1865568890,
5,
"call 0x6f696500"
],
[
1865568895,
2,
"test eax, eax"
],
[
1865568897,
2,
"je 0x6f3252b8"
],
[
1865568899,
6,
"mov ecx, dword ptr [ebp - 0x110]"
],
[
1865568905,
3,
"push dword ptr [ecx + 4]"
],
[
1865568908,
6,
"mov ecx, dword ptr [ebp - 0x10c]"
],
[
1865568914,
5,
"call 0x6f697ea0"
],
[
1865568919,
6,
"mov ecx, dword ptr [ebp - 0x10c]"
],
[
1865568925,
1,
"push ebx"
],
[
1865568926,
1,
"push edi"
],
[
1865568927,
1,
"push esi"
],
[
1865568928,
5,
"call 0x6f690ac0"
],
[
1865568933,
1,
"pop edi"
],
[
1865568934,
1,
"pop esi"
],
[
1865568935,
1,
"pop ebx"
],
[
1865568936,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1865568939,
2,
"xor ecx, ebp"
],
[
1865568941,
5,
"call 0x6f771125"
],
[
1865568946,
2,
"mov esp, ebp"
],
[
1865568948,
1,
"pop ebp"
],
[
1865568949,
3,
"ret 0xc"
],
[
1865568952,
5,
"call 0x6f68eae0"
],
[
1865568957,
1,
"push ebx"
],
[
1865568958,
1,
"push edi"
],
[
1865568959,
1,
"push esi"
],
[
1865568960,
2,
"mov ecx, eax"
],
[
1865568962,
6,
"mov dword ptr [ebp - 0x10c], eax"
],
[
1865568968,
5,
"call 0x6f696500"
],
[
1865568973,
2,
"test eax, eax"
],
[
1865568975,
2,
"jne 0x6f325283"
],
[
1865568977,
5,
"call 0x6f68ec90"
],
[
1865568982,
1,
"push ebx"
],
[
1865568983,
1,
"push edi"
],
[
1865568984,
1,
"push esi"
],
[
1865568985,
2,
"mov ecx, eax"
],
[
1865568987,
6,
"mov dword ptr [ebp - 0x10c], eax"
],
[
1865568993,
5,
"call 0x6f696500"
],
[
1865568998,
2,
"test eax, eax"
],
[
1865569000,
2,
"jne 0x6f325283"
],
[
1865569002,
5,
"call 0x6f68ec00"
],
[
1865569007,
1,
"push ebx"
],
[
1865569008,
1,
"push edi"
],
[
1865569009,
1,
"push esi"
],
[
1865569010,
2,
"mov ecx, eax"
],
[
1865569012,
6,
"mov dword ptr [ebp - 0x10c], eax"
],
[
1865569018,
5,
"call 0x6f696500"
],
[
1865569023,
2,
"test eax, eax"
],
[
1865569025,
2,
"jne 0x6f325283"
],
[
1865569027,
5,
"call 0x6f68ed20"
],
[
1865569032,
1,
"push ebx"
],
[
1865569033,
1,
"push edi"
],
[
1865569034,
1,
"push esi"
],
[
1865569035,
2,
"mov ecx, eax"
],
[
1865569037,
6,
"mov dword ptr [ebp - 0x10c], eax"
],
[
1865569043,
5,
"call 0x6f696500"
],
[
1865569048,
6,
"mov ecx, dword ptr [ebp - 0x110]"
],
[
1865569054,
2,
"test eax, eax"
],
[
1865569056,
6,
"jne 0x6f325289"
],
[
1865569062,
5,
"push 0x104"
],
[
1865569067,
6,
"lea eax, [ebp - 0x108]"
],
[
1865569073,
1,
"push eax"
],
[
1865569074,
1,
"push esi"
],
[
1865569075,
5,
"call 0x6f321030"
],
[
1865569080,
2,
"test eax, eax"
],
[
1865569082,
6,
"lea edx, [ebp - 0x108]"
],
[
1865569088,
6,
"mov eax, dword ptr [ebp - 0x110]"
],
[
1865569094,
1,
"push ebx"
],
[
1865569095,
3,
"cmove edx, esi"
],
[
1865569098,
1,
"push edi"
],
[
1865569099,
3,
"mov ecx, dword ptr [eax + 4]"
],
[
1865569102,
5,
"call 0x6f18b190"
],
[
1865569107,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1865569110,
1,
"pop edi"
],
[
1865569111,
1,
"pop esi"
],
[
1865569112,
2,
"xor ecx, ebp"
],
[
1865569114,
1,
"pop ebx"
],
[
1865569115,
5,
"call 0x6f771125"
],
[
1865569120,
2,
"mov esp, ebp"
],
[
1865569122,
1,
"pop ebp"
],
[
1865569123,
3,
"ret 0xc"
]
],
"out_calls": [
[
1865568789,
"0x6f323b90"
],
[
1865568808,
"0x6f022250"
],
[
1865568826,
"0x6f022160"
],
[
1865568839,
"0x6f771125"
],
[
1865568850,
"0x6f021fb0"
],
[
1865568865,
"0x6f022250"
],
[
1865568874,
"0x6f68ea50"
],
[
1865568890,
"0x6f696500"
],
[
1865568914,
"0x6f697ea0"
],
[
1865568928,
"0x6f690ac0"
],
[
1865568941,
"0x6f771125"
],
[
1865568952,
"0x6f68eae0"
],
[
1865568968,
"0x6f696500"
],
[
1865568977,
"0x6f68ec90"
],
[
1865568993,
"0x6f696500"
],
[
1865569002,
"0x6f68ec00"
],
[
1865569018,
"0x6f696500"
],
[
1865569027,
"0x6f68ed20"
],
[
1865569043,
"0x6f696500"
],
[
1865569075,
"0x6f321030"
],
[
1865569102,
"0x6f18b190"
],
[
1865569115,
"0x6f771125"
]
],
"vt_calls": []
},
"0x6f3b4630": {
"start": 1866155568,
"end": 1866155640,
"bytes": 72,
"insns": 28,
"boundary": "ret+cc(8)",
"sha": "f7f59203f5ebc2c2779c084500cb57d45699d173d1c0669f8211005d5e8f1114",
"head8": "558bec8b4508568b",
"term": "ret 0x18",
"r627_join": true,
"seq": [
[
1866155568,
1,
"push ebp"
],
[
1866155569,
2,
"mov ebp, esp"
],
[
1866155571,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1866155574,
1,
"push esi"
],
[
1866155575,
2,
"mov esi, ecx"
],
[
1866155577,
2,
"test eax, eax"
],
[
1866155579,
2,
"je 0x6f3b4673"
],
[
1866155581,
3,
"push dword ptr [ebp + 0x1c]"
],
[
1866155584,
3,
"push dword ptr [ebp + 0x18]"
],
[
1866155587,
3,
"push dword ptr [ebp + 0x14]"
],
[
1866155590,
3,
"push dword ptr [ebp + 0xc]"
],
[
1866155593,
1,
"push eax"
],
[
1866155594,
5,
"call 0x6f3b4680"
],
[
1866155599,
3,
"mov eax, dword ptr [ebp + 0x10]"
],
[
1866155602,
2,
"test eax, eax"
],
[
1866155604,
2,
"jne 0x6f3b4661"
],
[
1866155606,
6,
"mov byte ptr [esi + 0x18c], al"
],
[
1866155612,
1,
"pop esi"
],
[
1866155613,
1,
"pop ebp"
],
[
1866155614,
3,
"ret 0x18"
],
[
1866155617,
5,
"push 0x400"
],
[
1866155622,
1,
"push eax"
],
[
1866155623,
6,
"lea eax, [esi + 0x18c]"
],
[
1866155629,
1,
"push eax"
],
[
1866155630,
5,
"call 0x6f120634"
],
[
1866155635,
1,
"pop esi"
],
[
1866155636,
1,
"pop ebp"
],
[
1866155637,
3,
"ret 0x18"
]
],
"out_calls": [
[
1866155594,
"0x6f3b4680"
],
[
1866155630,
"0x6f120634"
]
],
"vt_calls": []
}
},
"census": {
"0x6f12074e": {
"e8": [
"0x6f06d955",
"0x6f1644f9",
"0x6f29b345",
"0x6f2a47e3",
"0x6f2a4853",
"0x6f2a48c3",
"0x6f2b1f86",
"0x6f2c5213",
"0x6f2cf61a",
"0x6f323f43",
"0x6f32416d",
"0x6f324193",
"0x6f3241f9",
"0x6f32a8cb",
"0x6f69991e",
"0x6f6d0638",
"0x6f6d0fca",
"0x6f6d810c",
"0x6f81f2ab"
],
"e9": [],
"dw": {},
"windows": {
"0x6f06d955": {
"kind": "e8",
"after": "5f894324b8000100005e5b8b",
"prev": [
"0x6f06d952",
"push dword ptr [ebx + 0x28]"
],
"host": "0x6f06d6d0",
"how": "outermost"
},
"0x6f1644f9": {
"kind": "e8",
"after": "0fb7c0eb038b45d8b9020000",
"prev": [
"0x6f1644f6",
"lea edi, [ebp - 0x24]"
],
"host": "0x6f1644b0",
"how": "outermost"
},
"0x6f29b345": {
"kind": "e8",
"after": "8d8800fcffff81f9ffbb0000",
"prev": [
"0x6f29b344",
"push eax"
],
"host": "0x6f29b260",
"how": "outermost"
},
"0x6f2a47e3": {
"kind": "e8",
"after": "8b4f045f89018bc65e8b4dfc",
"prev": [
"0x6f2a47e2",
"push eax"
],
"host": "0x6f2a47b0",
"how": "outermost"
},
"0x6f2a4853": {
"kind": "e8",
"after": "8b4f045f89018bc65e8b4dfc",
"prev": [
"0x6f2a4852",
"push eax"
],
"host": "0x6f2a4820",
"how": "outermost"
},
"0x6f2a48c3": {
"kind": "e8",
"after": "8b4f045f89018bc65e8b4dfc",
"prev": [
"0x6f2a48c2",
"push eax"
],
"host": "0x6f2a4890",
"how": "outermost"
},
"0x6f2b1f86": {
"kind": "e8",
"after": "8987800000008b45d8803800",
"prev": [
"0x6f2b1f85",
"push eax"
],
"host": "0x6f2b1e80",
"how": "outermost"
},
"0x6f2c5213": {
"kind": "e8",
"after": "8ad88bce889dc4d9ffffffb5",
"prev": [
"0x6f2c5212",
"push eax"
],
"host": "0x6f2c4e40",
"how": "outermost"
},
"0x6f2cf61a": {
"kind": "e8",
"after": "8883080300008b4dfcb80100",
"prev": [
"0x6f2cf619",
"push eax"
],
"host": "0x6f2cf550",
"how": "outermost"
},
"0x6f323f43": {
"kind": "e8",
"after": "5e5dc20c000fbe065e5dc20c",
"prev": [
"0x6f323f42",
"push esi"
],
"host": "0x6f323f00",
"how": "outermost"
},
"0x6f32416d": {
"kind": "e8",
"after": "5f5ec3b9841c956fe8b12000",
"prev": [
"0x6f32416a",
"push dword ptr [eax + 0x1c]"
],
"host": "0x6f324120",
"how": "ccpad"
},
"0x6f324193": {
"kind": "e8",
"after": "8bf88bc75f5ec3cc558bec56",
"prev": [
"0x6f324190",
"push dword ptr [eax + 0x1c]"
],
"host": "0x6f324120",
"how": "ccpad"
},
"0x6f3241f9": {
"kind": "e8",
"after": "8b4d0c8901b8010000005dc2",
"prev": [
"0x6f3241f6",
"push dword ptr [eax + 0x1c]"
],
"host": "0x6f3241e0",
"how": "outermost"
},
"0x6f32a8cb": {
"kind": "e8",
"after": "8904bebf0100000080bdf8fe",
"prev": [
"0x6f32a8ca",
"push eax"
],
"host": "0x6f32a800",
"how": "outermost"
},
"0x6f69991e": {
"kind": "e8",
"after": "b9040000003bc10f4cc88b45",
"prev": [
"0x6f69991d",
"push eax"
],
"host": "0x6f6998d0",
"how": "outermost"
},
"0x6f6d0638": {
"kind": "e8",
"after": "8bf0eb0233f68b85d4fbffff",
"prev": [
"0x6f6d0637",
"push esi"
],
"host": "0x6f6d0510",
"how": "outermost"
},
"0x6f6d0fca": {
"kind": "e8",
"after": "5f5ec3cccccccccccccccccc",
"prev": [
"0x6f6d0fc9",
"push eax"
],
"host": "0x6f6d0fa0",
"how": "ccpad"
},
"0x6f6d810c": {
"kind": "e8",
"after": "8b8ddcfeffff8bf8e8524500",
"prev": [
"0x6f6d8106",
"mov dword ptr [ebp - 0x118], ebx"
],
"host": "0x6f6d7e70",
"how": "outermost"
},
"0x6f81f2ab": {
"kind": "e8",
"after": "5f894624b8000100005e5b8b",
"prev": [
"0x6f81f2a8",
"push dword ptr [esi + 0x28]"
],
"host": "0x6f81f010",
"how": "outermost"
}
}
},
"0x6f323f00": {
"e8": [
"0x6f323fc3"
],
"e9": [],
"dw": {},
"windows": {
"0x6f323fc3": {
"kind": "e8",
"after": "5f5e5dc20400cccc558becff",
"prev": [
"0x6f323fc2",
"push edi"
],
"host": "0x6f323fa0",
"how": "outermost"
}
}
},
"0x6f3251f0": {
"e8": [
"0x6f323f0d",
"0x6f3264c1"
],
"e9": [],
"dw": {},
"windows": {
"0x6f323f0d": {
"kind": "e8",
"after": "8bf085f6743d803e00743856",
"prev": [
"0x6f323f0a",
"push dword ptr [ebp + 8]"
],
"host": "0x6f323f00",
"how": "outermost"
},
"0x6f3264c1": {
"kind": "e8",
"after": "8b4dfc5f5e33cd5be852ac44",
"prev": [
"0x6f3264bf",
"mov ecx, ebx"
],
"host": "0x6f326450",
"how": "outermost"
}
}
},
"0x6f3b4630": {
"e8": [
"0x6f34dde2",
"0x6f3b45d7"
],
"e9": [],
"dw": {},
"windows": {
"0x6f34dde2": {
"kind": "e8",
"after": "5e5dc22000cccccccc558bec",
"prev": [
"0x6f34dddf",
"push dword ptr [ebp + 0x10]"
],
"host": "0x6f34dd80",
"how": "outermost"
},
"0x6f3b45d7": {
"kind": "e8",
"after": "8bcee8ad81ffff5e5dc21800",
"prev": [
"0x6f3b45d6",
"push eax"
],
"host": "0x6f3b45b0",
"how": "outermost"
}
}
}
},
"out7": {
"0x6f021fb0": {
"bytes": 90,
"insns": 33,
"boundary": "ret+cc(6)",
"head8": "b90d000000e8f6cf",
"sha": "e495286f5d946c1cb867159403d276db6ef9d8ce20dfd6df7f7181d2c15e36b4",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0223.md",
"docs\\evidence\\e0240.md",
"docs\\evidence\\e0254.md"
],
"prior_join": false
},
"0x6f022160": {
"bytes": 99,
"insns": 50,
"boundary": "ret+cc(12)",
"head8": "558bec538b5d0856",
"sha": "b2e4616b1660688b2be07d1becac09c08daaa9812f53320ef68fef8d23926c95",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0124.md",
"docs\\evidence\\e0134.md",
"docs\\evidence\\e0147.md"
],
"prior_join": false
},
"0x6f022250": {
"bytes": 67,
"insns": 28,
"boundary": "ret+cc(12)",
"head8": "558bec568bf18b4e",
"sha": "988c238ec25d00a5b112ae40b490761a10f5f76ffd2ffb2eb999a35b79b20b85",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0124.md",
"docs\\evidence\\e0125.md",
"docs\\evidence\\e0134.md"
],
"prior_join": false
},
"0x6f120634": {
"bytes": 306,
"insns": 53,
"boundary": "ret+cc(10)",
"head8": "ff2580e6946fff25",
"sha": "d844410dbb5e6a971a20715fab852215164bb0e8348a915afeb08d004e315f52",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0134.md",
"docs\\evidence\\e0168.md",
"docs\\evidence\\e0213.md"
],
"prior_join": false
},
"0x6f1206e2": {
"bytes": 132,
"insns": 24,
"boundary": "ret+cc(10)",
"head8": "ff2550e7946fff25",
"sha": "907d0948deed213e97144b0db8afc98d3af6af1ecf522f0244322a21d2ce1e40",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0217.md",
"docs\\evidence\\e0221.md",
"docs\\evidence\\e0246.md"
],
"prior_join": true
},
"0x6f12074e": {
"bytes": 24,
"insns": 6,
"boundary": "ret+cc(10)",
"head8": "ff2544e7946fff25",
"sha": "148c56ce171873f1899dbf30806ad03faf7de8a85792d87e4ad95669a96875fd",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f18b190": {
"bytes": 9,
"insns": 4,
"boundary": "jmp+cc(7)",
"head8": "558bec5de917e6ff",
"sha": "93fed6903353fcb887e36bb6799433c483b94ff3c22dc814372e9378af69e623",
"term": "jmp 0x6f1897b0",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0124.md",
"docs\\evidence\\e0134.md",
"docs\\evidence\\e0159.md"
],
"prior_join": false
},
"0x6f321030": {
"bytes": 178,
"insns": 72,
"boundary": "ret+cc(12)",
"head8": "558bec568b750856",
"sha": "b7581cbcb7ab4ccd7a668880e08e64adcc70b3000ea724bc4df5711e403af4bd",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0209.md"
],
"prior_join": false
},
"0x6f323b90": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "a16c5cbe6fc3cccc",
"sha": "7f940efc577865b21476e49edd75434049e90ff522fe04ec6526200eb71ab8ab",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0333.md",
"docs\\old\\TRACKS-archive-20261210.md",
"docs\\tracks\\tr-battle.md"
],
"prior_join": false
},
"0x6f3251f0": {
"bytes": 374,
"insns": 131,
"boundary": "ret+cc(10)",
"head8": "558bec81ec100100",
"sha": "f548f1746120bf3b5391eb1918bd0b7ed4db424ec75b6c248cade261ff69928b",
"term": "ret 0xc",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f3b4680": {
"bytes": 107,
"insns": 33,
"boundary": "ret+cc(5)",
"head8": "558bec8b4508568b",
"sha": "a3ec3349559c8421cb7ed7c259d8dfa7815745cf184409b183ae9004a42067d8",
"term": "ret 0x14",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"prior_join": true
},
"0x6f68ea50": {
"bytes": 142,
"insns": 48,
"boundary": "ret+cc(2)",
"head8": "558bec6aff68a1cd",
"sha": "1219bf7334d350c40250ba04407269f354e1ea60f47bc5baeba23cb28f6fbf27",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0229.md"
],
"prior_join": false
},
"0x6f68eae0": {
"bytes": 142,
"insns": 48,
"boundary": "ret+cc(2)",
"head8": "558bec6aff68d1cd",
"sha": "75603b2f71941bebe0e8955de9affb47e5490d952785a8e66fe4faab96e98d83",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0229.md"
],
"prior_join": false
},
"0x6f68ec00": {
"bytes": 142,
"insns": 48,
"boundary": "ret+cc(2)",
"head8": "558bec6aff6831ce",
"sha": "2864550b6ce33f1fea43148917b22c98eeb0a28dbd6b5a3c218b56758e9172f3",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0229.md"
],
"prior_join": false
},
"0x6f68ec90": {
"bytes": 142,
"insns": 48,
"boundary": "ret+cc(2)",
"head8": "558bec6aff6861ce",
"sha": "9ee3348e210855e3893fd9cba58682b73d21bdfccefeb374c488fde6d53b7be9",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0229.md",
"docs\\evidence\\e0340.md"
],
"prior_join": false
},
"0x6f68ed20": {
"bytes": 142,
"insns": 48,
"boundary": "ret+cc(2)",
"head8": "558bec6aff6891ce",
"sha": "945c22253a74d662eea78236e6824003028b9f4cc063aaa9076734b5a7047c25",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0229.md",
"docs\\evidence\\e0340.md",
"docs\\tracks\\tr-battle.md"
],
"prior_join": false
},
"0x6f690ac0": {
"bytes": 22,
"insns": 10,
"boundary": "jmp+cc(10)",
"head8": "558bec8b490885c9",
"sha": "40f233c85a8b482ac20880b25e794545f87232ad25bb8c0b559cac72d70dbe57",
"term": "jmp 0x6f6d0740",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f696500": {
"bytes": 22,
"insns": 10,
"boundary": "jmp+cc(10)",
"head8": "558bec8b490885c9",
"sha": "866b8f4e5b74910a8d5545424fccfbb1ff83e93e0d7cae9de48061a6fa969cb5",
"term": "jmp 0x6f6de490",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f697ea0": {
"bytes": 19,
"insns": 7,
"boundary": "ret+cc(12)",
"head8": "558bec8b490c8b45",
"sha": "6f27b86c8c82c63cfbbc9b5a316fd988ee362b6f91de77ffc537e593c926f365",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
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
"0x6f12074e": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret",
"n_calls": 0,
"n_vt": 0
},
"0x6f323f00": {
"thiscall": null,
"domains": [],
"gates": [
[
"0x6f323f33",
"cmp dl, 0x30"
],
[
"0x6f323f38",
"cmp dl, 0x39"
]
],
"term": "ret 0xc",
"n_calls": 3,
"n_vt": 0
},
"0x6f3251f0": {
"thiscall": null,
"domains": [
"0x10",
"0xc"
],
"gates": [],
"term": "ret 0xc",
"n_calls": 22,
"n_vt": 0
},
"0x6f3b4630": {
"thiscall": null,
"domains": [
"0x10"
],
"gates": [],
"term": "ret 0x18",
"n_calls": 2,
"n_vt": 0
}
},
"anchor_bodies": {
"0x6F568130": [
1867940144,
1867940574,
153,
"ret+cc(2)"
],
"0x6F5871D0": [
1868067280,
1868067588,
115,
"ret+cc(12)"
],
"0x6F3E0540": [
1866335552,
1866336123,
182,
"ret+cc(5)"
],
"0x6F408360": [
1866498912,
1866499514,
249,
"ret+cc(6)"
],
"0x6F408580": [
1866499456,
1866499514,
21,
"ret+cc(6)"
],
"0x6f247c30": [
1864662064,
1864662083,
7,
"ret+cc(12)"
],
"0x6f358c90": [
1865780368,
1865780394,
12,
"ret+cc(6)"
],
"0x6f3dcbd0": [
1866320848,
1866320981,
50,
"ret+cc(11)"
],
"0x6f3e9a00": [
1866373632,
1866373843,
73,
"ret+cc(12)"
],
"0x6f3fc700": [
1866450688,
1866450725,
13,
"ret+cc(11)"
],
"0x6f4053a0": [
1866486688,
1866486725,
13,
"ret+cc(11)"
],
"0x6f40bfe0": [
1866514400,
1866514507,
43,
"ret+cc(5)"
],
"0x6f41d620": [
1866585632,
1866585822,
67,
"ret+cc(2)"
],
"0x6f46f270": [
1866920560,
1866920587,
10,
"ret+cc(5)"
],
"0x6f408580": [
1866499456,
1866499514,
21,
"ret+cc(6)"
],
"0x6f6bb960": [
1869330784,
1869330858,
29,
"ret+cc(6)"
],
"0x6f045e90": [
1862557328,
1862557376,
20,
"seamless"
],
"0x6f0461f0": [
1862558192,
1862558291,
40,
"ret+cc(12)"
],
"0x6f046470": [
1862558832,
1862558929,
40,
"ret+cc(12)"
],
"0x6f34f1a0": [
1865740704,
1865740836,
49,
"ret+cc(12)"
],
"0x6f3dac10": [
1866312720,
1866313262,
191,
"ret+cc(2)"
],
"0x6f3df340": [
1866330944,
1866331468,
179,
"jmp+cc(4)"
],
"0x6f3e00c0": [
1866334400,
1866335004,
192,
"ret+cc(4)"
],
"0x6f3e4a20": [
1866353184,
1866353737,
188,
"ret+cc(7)"
],
"0x6f3e4c50": [
1866353744,
1866354380,
184,
"ret+cc(4)"
],
"0x6f3f0360": [
1866400608,
1866402026,
380,
"ret+cc(6)"
],
"0x6f3f90a0": [
1866436768,
1866436964,
73,
"ret+cc(12)"
],
"0x6f3f9170": [
1866436976,
1866437207,
87,
"ret+cc(9)"
],
"0x6f3f9260": [
1866437216,
1866437400,
70,
"ret+cc(8)"
],
"0x6f3fb230": [
1866445360,
1866445663,
92,
"ret+cc(1)"
],
"0x6f400710": [
1866467088,
1866467191,
40,
"ret+cc(9)"
],
"0x6f404910": [
1866483984,
1866484287,
92,
"ret+cc(1)"
],
"0x6f404b00": [
1866484480,
1866484618,
59,
"ret+cc(6)"
],
"0x6f404b90": [
1866484624,
1866484852,
94,
"ret+cc(12)"
],
"0x6f404cd0": [
1866484944,
1866485096,
62,
"ret+cc(8)"
],
"0x6f405270": [
1866486384,
1866486681,
105,
"ret+cc(7)"
],
"0x6f405770": [
1866487664,
1866487804,
51,
"ret+cc(4)"
],
"0x6f405800": [
1866487808,
1866487948,
51,
"ret+cc(4)"
],
"0x6f408d70": [
1866501488,
1866501919,
127,
"ret+cc(1)"
],
"0x6f40bc30": [
1866513456,
1866513894,
154,
"ret+cc(10)"
],
"0x6f40c050": [
1866514512,
1866514871,
128,
"ret+cc(9)"
],
"0x6f40f550": [
1866528080,
1866528239,
64,
"ret+cc(1)"
],
"0x6f412f90": [
1866542992,
1866543373,
130,
"ret+cc(3)"
],
"0x6f413760": [
1866544992,
1866545427,
145,
"ret+cc(12)"
],
"0x6f413af0": [
1866545904,
1866546207,
102,
"ret+cc(1)"
],
"0x6f413d30": [
1866546480,
1866546694,
78,
"ret+cc(10)"
],
"0x6f413e80": [
1866546816,
1866546998,
65,
"ret+cc(10)"
],
"0x6f413f40": [
1866547008,
1866547154,
51,
"ret+cc(12)"
],
"0x6f4156c0": [
1866553024,
1866553418,
124,
"ret+cc(6)"
],
"0x6f416400": [
1866556416,
1866557018,
195,
"ret+cc(6)"
],
"0x6f416860": [
1866557536,
1866557912,
123,
"ret+cc(8)"
],
"0x6f46e0b0": [
1866916016,
1866916110,
35,
"ret+cc(2)"
],
"0x6f52f3e0": [
1867707360,
1867707592,
87,
"ret+cc(8)"
],
"0x6f563d20": [
1867922720,
1867923158,
147,
"ret+cc(10)"
],
"0x6f570f20": [
1867976480,
1867976905,
152,
"ret+cc(7)"
],
"0x6f587750": [
1868068688,
1868069115,
154,
"ret+cc(5)"
],
"0x6f588800": [
1868072960,
1868073449,
166,
"ret+cc(7)"
],
"0x6f5bb9a0": [
1868282272,
1868282344,
28,
"ret+cc(8)"
],
"0x6f5caaf0": [
1868344048,
1868344339,
94,
"ret+cc(12)"
],
"0x6f5d2640": [
1868375616,
1868375939,
116,
"ret+cc(12)"
],
"0x6f606560": [
1868588384,
1868588555,
65,
"ret+cc(5)"
],
"0x6f62e960": [
1868753248,
1868754660,
474,
"ret+cc(12)"
],
"0x6f65aa20": [
1868933664,
1868933848,
65,
"ret+cc(8)"
],
"0x6f66b260": [
1869001312,
1869001767,
150,
"ret+cc(9)"
],
"0x6f6bb9e0": [
1869330912,
1869331149,
89,
"ret+cc(3)"
],
"0x6f89ba40": [
1871297088,
1871297460,
135,
"ret+cc(12)"
],
"0x6f89fef0": [
1871314672,
1871315245,
201,
"ret+cc(3)"
]
},
"doc_presence": [
[
"r631_note",
"docs/evidence/e0335.md",
"## 增补（CALLEE16-EV"
]
]
}
''')


# ---------- S0 identity ----------
check("S0.dll_sha", dll_sha == PIN["dll_sha"])

C4 = PIN["callees4"]
JB = PIN["join_base"]
build_known()

# ---------- S1 extent re-pin join (4, R631 PIN out6 zero drift) ----------
ok1 = True
for t in C4:
    hv = int(t, 16)
    ins, ext, note = walk(hv)
    p = PIN["bodies"][t]
    j = JB[t]
    if not (len(ins) == p["insns"] == j["insns"] and note == p["boundary"] == j["boundary"]
            and ext[1] - hv == p["bytes"] == j["bytes"]
            and hashlib.sha256(data[v2o(hv): v2o(hv) + p["bytes"]]).hexdigest() == p["sha"] == j["sha"]
            and data[v2o(hv): v2o(hv) + 8].hex() == p["head8"] == j["head8"]):
        ok1 = False
check("S1.extents_4", ok1)

# ---------- S2 full SEQ equality ----------
ok2 = True
for t in C4:
    ins, _, _ = walk(int(t, 16))
    if [[a, s, x] for a, s, x in ins] != PIN["bodies"][t]["seq"]:
        ok2 = False
check("S2.seq_4", ok2)

# ---------- S3 census three channels ----------
ok3 = True
for t in C4:
    c = PIN["census"][t]
    if not (rel_callers(int(t, 16), 0xE8) == c["e8"] and rel_callers(int(t, 16), 0xE9) == c["e9"]
            and dword_hits(int(t, 16)) == c["dw"]):
        ok3 = False
check("S3.census_4", ok3)
check("S3.12074e.e8_19", len(PIN["census"]["0x6f12074e"]["e8"]) == 19)

# ---------- S4 station windows ----------
build_known()
for k, v in PIN["anchor_bodies"].items():
    KNOWN.setdefault(int(k, 16), (v[0], v[1], v[2], v[3]))
ok4 = True
for t in C4:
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

# ---------- S5 seventh-level callees ----------
docs_files = sorted((Path(ROOT) / "docs").rglob("*.md"))
OUTS = PIN["out7"]
ok5 = True
for k, p in OUTS.items():
    hv = int(k, 16)
    ins, ext, note = walk(hv)
    if not (len(ins) == p["insns"] and note == p["boundary"] and ext[1] - hv == p["bytes"]
            and hashlib.sha256(data[v2o(hv): v2o(hv) + p["bytes"]]).hexdigest() == p["sha"]
            and data[v2o(hv): v2o(hv) + 8].hex() == p["head8"]):
        ok5 = False
check("S5.out7_extents", ok5)
zero = [k for k, p in OUTS.items() if not any(
    re.search(k[2:].encode(), f.read_bytes(), re.IGNORECASE) for f in docs_files)]
check("S5.docs_zero_set", sorted(zero) == sorted(k for k, p in OUTS.items() if p["docs_zero"]))
ok5b = True
for t in C4:
    seq = PIN["bodies"][t]["seq"]
    calls = [[a, x.split()[-1]] for a, s, x in seq if x.startswith("call 0x")]
    vt = [[a, x] for a, s, x in seq if x.startswith("call dword ptr [") or x == "call eax"]
    if calls != PIN["bodies"][t]["out_calls"] or vt != PIN["bodies"][t]["vt_calls"]:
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
    for a, s, x in seq:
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


A("CALLEE4 G0 identity＝Game.dll sha256 " + P["dll_sha"][:16] + "…" + P["dll_sha"][-4:]
  + "＝battle 台账 R632＝R631 节沿留移交①兑现＝六级 docs 零命中 callee 4 枚 own-body 逐句展开（extent R631 PIN out6 已钉·零新钉基准）＝零桥 capstone＋PE 直读 零新 REA job〔查库先行＝4 靶 extent 全 R631 PIN out6 既钉（probe_e0335_callee16_ev.py 机读提取零手抄）＝own-body SEQ 机读层全库零在档空洞成立（python os.walk 逐文件字节检索·四枚零命中复核）＝七级出站 callee 去重 20 枚归容〕")

A("")
A("== S1 主面 4 枚 own-body 逐句（extent R631 live join 零漂移·机械画像） ==")
for t in C4:
    A("·" + one(t))

A("")
A("== S2 亮点面 ==")
A("0x6f12074e＝24B/6 ret+cc(10)·E8 恰 19 站＝本域最大站面共享 thunk（24B 体 19 站直调＝高频转发形）")
A("0x6f3251f0＝374B/131 ret+cc(10)＝本级最大体；0x6f323f00＝93B/39（R628 0x6f323f00 清单域簇同址域）；0x6f3b4630＝72B/28")

A("")
A("== S3 七级出站 callee 归容（docs 全库 grep·python os.walk 通道） ==")
zc = sorted((k for k, p in P["out7"].items() if p["docs_zero"]), key=lambda x: int(x, 16))
A("4 体出站 callee 去重 20 枚＝docs 零命中恰 " + str(len(zc)) + " 枚 extent 本刀新钉（登记不展开 own-body 逐句＝域窗沿留）＝"
  + "；".join(f"{k} {p['bytes']}B/{p['insns']} {p['boundary']}" for k, p in sorted(P["out7"].items(), key=lambda x: int(x[0], 16)) if p["docs_zero"]))
A("前刀 join 3 枚（R624–R631 PIN live）＋既档命中 " + str(20 - len(zc) - 3) + " 枚引用即闭零重证")

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("4 体身份汇总（机读形）＝高频转发 thunk＋清单域簇成员＋中体处理形＝域偏移语义/id 业务名 UNPROVEN 不猜＝沿留②域词面归域词窗")

A("")
A("== 沿留移交（R633 起·按需域窗） ==")
A("①七级 docs 零命中 " + str(len(zc)) + " 枚 own-body 逐句（extent 本刀新钉）＝②域词面＝域词窗沿留＝③R622③④⑤＋R623①–④＋R624③④＋R626③④＋R627③④＋R628③④＋R629③④＋R631③④承原样＝**R631 节沿留移交①「六级 docs 零命中 4 枚 own-body 逐句」就此闭合（落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_callee4_ev.py（builder .local/callee4-ev-r632/ 不入仓·PIN 自 Game.dll 机械读数＋R631 PIN join 基准机读提取）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"CALLEE4" not in _old:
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
