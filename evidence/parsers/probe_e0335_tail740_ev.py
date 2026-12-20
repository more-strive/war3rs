# -*- coding: utf-8 -*-
"""BATTLE-TAIL740-EV probe: battle ledger R636 = R635 leftover-1 = tail-jump
target 0x6f6d0740 own-body expansion (single-entry E9-only body; Storm string
lookup + node cache + neighbor dispatch; GS-check tail).

Extent join base = R635 PIN tail_jumps (probe_e0335_callee3_ev.py, machine-read).
Joins: crates hotkey_clear.rs FN_GS_CHECK (0x6f771125), Storm string API family
(0x6f1205xx docs hits), assertion-constant shape (R622 body3 same谱).
Usage: python -I probe_e0335_tail740_ev.py [--write|--check]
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
SUMMARY = ROOT + "/evidence/summaries/e0335-tail740-ev.txt"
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
        if hv not in KNOWN:
            KNOWN[hv] = (v[0], v[1], v[2], v[3])
    p = PIN["body"]
    hv = int(PIN["target"], 16)
    KNOWN.setdefault(hv, (p["start"], p["end"], p["insns"], p["boundary"]))
    for k, b in PIN["thunk_bodies"].items():
        hv = int(k, 16)
        KNOWN.setdefault(hv, (hv, hv + b["bytes"], b["insns"], b["boundary"]))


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
"target": "0x6f6d0740",
"join_base": {
"bytes": 234,
"insns": 75,
"boundary": "ret+cc(6)",
"sha": "879d2fd0171b9a90a5c33446a3e91a33d5f794cf0d569765491db44d3e364782",
"head8": "558bec81ec100100"
},
"body": {
"start": 1869416256,
"end": 1869416490,
"bytes": 234,
"insns": 75,
"boundary": "ret+cc(6)",
"sha": "879d2fd0171b9a90a5c33446a3e91a33d5f794cf0d569765491db44d3e364782",
"head8": "558bec81ec100100",
"term": "ret 0xc",
"r635_join": true,
"seq": [
[
1869416256,
1,
"push ebp"
],
[
1869416257,
2,
"mov ebp, esp"
],
[
1869416259,
6,
"sub esp, 0x110"
],
[
1869416265,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1869416270,
2,
"xor eax, ebp"
],
[
1869416272,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1869416275,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1869416278,
1,
"push ebx"
],
[
1869416279,
1,
"push edi"
],
[
1869416280,
3,
"push dword ptr [ebp + 0x10]"
],
[
1869416283,
2,
"mov ebx, ecx"
],
[
1869416285,
6,
"mov dword ptr [ebp - 0x10c], eax"
],
[
1869416291,
3,
"mov ecx, dword ptr [ebp + 0xc]"
],
[
1869416294,
1,
"push ecx"
],
[
1869416295,
1,
"push eax"
],
[
1869416296,
5,
"push 0x6fa53174"
],
[
1869416301,
6,
"lea eax, [ebp - 0x108]"
],
[
1869416307,
6,
"mov dword ptr [ebp - 0x110], ecx"
],
[
1869416313,
5,
"push 0x104"
],
[
1869416318,
1,
"push eax"
],
[
1869416319,
5,
"call 0x6f1205d4"
],
[
1869416324,
3,
"add esp, 0x18"
],
[
1869416327,
6,
"lea ecx, [ebp - 0x108]"
],
[
1869416333,
1,
"push ecx"
],
[
1869416334,
3,
"lea ecx, [ebx + 0x3c]"
],
[
1869416337,
5,
"call 0x6f6de950"
],
[
1869416342,
2,
"mov edi, eax"
],
[
1869416344,
2,
"test edi, edi"
],
[
1869416346,
2,
"jne 0x6f6d07f7"
],
[
1869416348,
1,
"push esi"
],
[
1869416349,
6,
"lea eax, [ebp - 0x108]"
],
[
1869416355,
1,
"push eax"
],
[
1869416356,
5,
"call 0x6f120694"
],
[
1869416361,
1,
"push edi"
],
[
1869416362,
2,
"mov esi, eax"
],
[
1869416364,
3,
"lea ecx, [ebx + 0x3c]"
],
[
1869416367,
1,
"push edi"
],
[
1869416368,
1,
"push esi"
],
[
1869416369,
5,
"call 0x6f6d4e60"
],
[
1869416374,
2,
"mov edi, eax"
],
[
1869416376,
6,
"lea ecx, [ebp - 0x108]"
],
[
1869416382,
2,
"mov dword ptr [edi], esi"
],
[
1869416384,
3,
"mov eax, dword ptr [edi + 0x14]"
],
[
1869416387,
1,
"pop esi"
],
[
1869416388,
2,
"cmp eax, ecx"
],
[
1869416390,
2,
"je 0x6f6d07f7"
],
[
1869416392,
2,
"test eax, eax"
],
[
1869416394,
2,
"je 0x6f6d07de"
],
[
1869416396,
2,
"push 0"
],
[
1869416398,
5,
"push 0xad7"
],
[
1869416403,
5,
"push 0x6f9518fc"
],
[
1869416408,
1,
"push eax"
],
[
1869416409,
5,
"call 0x6f1205ce"
],
[
1869416414,
5,
"push 0xad8"
],
[
1869416419,
5,
"push 0x6f9518fc"
],
[
1869416424,
6,
"lea eax, [ebp - 0x108]"
],
[
1869416430,
1,
"push eax"
],
[
1869416431,
5,
"call 0x6f120688"
],
[
1869416436,
3,
"mov dword ptr [edi + 0x14], eax"
],
[
1869416439,
3,
"push dword ptr [ebp + 0x10]"
],
[
1869416442,
2,
"mov ecx, ebx"
],
[
1869416444,
5,
"push 0x400"
],
[
1869416449,
3,
"push dword ptr [edi + 0x18]"
],
[
1869416452,
6,
"push dword ptr [ebp - 0x110]"
],
[
1869416458,
6,
"push dword ptr [ebp - 0x10c]"
],
[
1869416464,
5,
"call 0x6f6d0830"
],
[
1869416469,
3,
"mov eax, dword ptr [edi + 0x18]"
],
[
1869416472,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1869416475,
1,
"pop edi"
],
[
1869416476,
2,
"xor ecx, ebp"
],
[
1869416478,
1,
"pop ebx"
],
[
1869416479,
5,
"call 0x6f771125"
],
[
1869416484,
2,
"mov esp, ebp"
],
[
1869416486,
1,
"pop ebp"
],
[
1869416487,
3,
"ret 0xc"
]
],
"out_calls": [
[
1869416319,
"0x6f1205d4"
],
[
1869416337,
"0x6f6de950"
],
[
1869416356,
"0x6f120694"
],
[
1869416369,
"0x6f6d4e60"
],
[
1869416409,
"0x6f1205ce"
],
[
1869416431,
"0x6f120688"
],
[
1869416464,
"0x6f6d0830"
],
[
1869416479,
"0x6f771125"
]
],
"vt_calls": []
},
"census": {
"e8": [],
"e9": [
"0x6f690ad1"
],
"dw": {},
"windows": {
"0x6f690ad1": {
"kind": "e9",
"after": "cccccccccccccccccccc558b",
"prev": [
"0x6f690ad0",
"pop ebp"
],
"host": "0x6f690ac0",
"how": "known"
}
}
},
"out_t740": {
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
"prior_join": true
},
"0x6f1205d4": {
"bytes": 402,
"insns": 69,
"boundary": "ret+cc(10)",
"head8": "ff25c4e5946fff25",
"sha": "d4dd782cdf9753b38d0b5d851ea72c18338ca1a384da9af6839b0e8af4bbc557",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0134.md",
"docs\\evidence\\e0223.md",
"docs\\evidence\\e0236.md"
],
"prior_join": true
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
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f6de950": {
"bytes": 114,
"insns": 50,
"boundary": "ret+cc(12)",
"head8": "558bec538bd9837b",
"sha": "71634dc42a409965c7fb200e87ed6e95b801fad85d788a521971786358f7cb2e",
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
"profile": {
"thiscall": null,
"domains": [
"0x14",
"0x18",
"0xc"
],
"gates": [],
"term": "ret 0xc",
"n_calls": 8,
"n_vt": 0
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
"r635_summary_sha": "76236c79077cdf2f9090489a354c72e83ad19c8b28982b225ada1a4e8a9ac356",
"doc_presence": [
[
"r635_note",
"docs/evidence/e0335.md",
"## 增补（CALLEE3-EV"
],
[
"gs_check_crates",
"crates/war3/src/game_input/hotkey_clear.rs",
"0x6f771125"
],
[
"storm_1205",
"docs/evidence/e0264.md",
"6f1205"
]
],
"thunk_bodies": {
"0x6f690ac0": {
"bytes": 22,
"insns": 10,
"boundary": "jmp+cc(10)"
},
"0x6f696500": {
"bytes": 22,
"insns": 10,
"boundary": "jmp+cc(10)"
},
"0x6f697ea0": {
"bytes": 19,
"insns": 7,
"boundary": "ret+cc(12)"
}
}
}
''')


# ---------- S0 identity ----------
check("S0.dll_sha", dll_sha == PIN["dll_sha"])

T = int(PIN["target"], 16)
JB = PIN["join_base"]
build_known()

# ---------- S1 extent re-pin join (R635 tail_jumps PIN zero drift) ----------
ins, ext, note = walk(T)
p = PIN["body"]
j = JB
check("S1.extent", len(ins) == p["insns"] == j["insns"]
      and note == p["boundary"] == j["boundary"]
      and ext[1] - T == p["bytes"] == j["bytes"]
      and hashlib.sha256(data[v2o(T): v2o(T) + p["bytes"]]).hexdigest() == p["sha"] == j["sha"]
      and data[v2o(T): v2o(T) + 8].hex() == p["head8"] == j["head8"])

# ---------- S2 full SEQ equality ----------
seq = [[a, s, x] for a, s, x in ins]
check("S2.seq", seq == p["seq"])
check("S2.term", seq[-1][2] == p["term"])

# ---------- S3 census three channels ----------
check("S3.e8", rel_callers(T, 0xE8) == PIN["census"]["e8"])
check("S3.e9", rel_callers(T, 0xE9) == PIN["census"]["e9"])
check("S3.dw", dword_hits(T) == PIN["census"]["dw"])
check("S3.single_entry_e9", len(PIN["census"]["e8"]) == 0 and len(PIN["census"]["e9"]) == 1
      and PIN["census"]["dw"] == {})
check("S3.entry_site", PIN["census"]["e9"] == ["0x6f690ad1"])

# ---------- S4 station window ----------
build_known()
c = PIN["census"]
ok4 = True
for site_s, w in c["windows"].items():
    site = int(site_s, 16)
    h, how = resolve_host(site)
    prev = prev_via_host(h, site) if h else None
    got = {"kind": w["kind"], "after": w["after"], "prev": prev,
           "host": hex(h) if h else None, "how": how}
    if got != w:
        ok4 = False
check("S4.window", ok4)

# ---------- S5 out-callees ----------
docs_files = sorted((Path(ROOT) / "docs").rglob("*.md"))
OUTS = PIN["out_t740"]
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
texts = [x for _, _, x in p["seq"]]
calls = [[a, x.split()[-1]] for a, s, x in p["seq"] if x.startswith("call 0x")]
vt = [[a, x] for a, s, x in p["seq"] if x.startswith("call dword ptr [") or x == "call eax"]
check("S5.call_tables", calls == p["out_calls"] and vt == p["vt_calls"])
seq3 = p["seq"]

# ---------- S6 mechanical profile ----------
prof = PIN["profile"]
seq = p["seq"]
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
gates = [[hex(a), x] for a, s, x in p["seq"] if re.match(r"(cmp|test) ", x) and ("0x" in x)][:8]
check("S6.profile", prof["thiscall"] == thiscall and prof["domains"] == sorted(doms)[:10]
      and prof["gates"] == gates and prof["term"] == seq[-1][2])
# mechanical anchors
seqmap = {a: x for a, s, x in p["seq"]}
check("S6.cookie", seqmap.get(0x6F6D0749) == "mov eax, dword ptr [0x6fb6a774]")
check("S6.6arg_storm", seqmap.get(0x6F6D077F) == "call 0x6f1205d4")
check("S6.gs_check", seqmap.get(0x6F6D081F) == "call 0x6f771125")
check("S6.neighbor_0830", seqmap.get(0x6F6D0810) == "call 0x6f6d0830")
check("S6.const_400", "push 0x400" in texts)
check("S6.assert_consts", "push 0xad7" in texts and "push 0xad8" in texts and "push 0x6f9518fc" in texts)
check("S6.ret_0xc", seq[-1][2] == "ret 0xc")

# ---------- S7 doc presence ----------
for name, path, needle in PIN["doc_presence"]:
    b = (Path(ROOT) / path).read_bytes()
    check(f"S7.{name}", needle.encode("utf-8") in b)

# ---------- summary ----------
lines = []
A = lines.append
P = PIN
p = P["body"]
c = P["census"]
prof = P["profile"]


A("TAIL740 G0 identity＝Game.dll sha256 " + P["dll_sha"][:16] + "…" + P["dll_sha"][-4:]
  + "＝battle 台账 R636＝R635 节沿留移交①兑现＝尾跳靶 0x6f6d0740 own-body 逐句展开＝零桥 capstone＋PE 直读 零新 REA job〔查库先行＝extent R635 PIN tail_jumps 既钉（probe_e0335_callee3_ev.py 机读提取零手抄）＝own-body SEQ 机读层全库零在档空洞成立（python os.walk 逐文件字节检索·唯二命中＝R635 CALLEE3-EV 自登记行非 own-body）＝出站 callee 去重 8 枚归容〕")

A("")
A("== S1 主面 extent 复钉 join 零漂移＋逐句机械解 ==")
A(f"0x6f6d0740＝[0x6f6d0740,0x{p['start'] + p['bytes']:x}) {p['bytes']}B/{p['insns']} {p['boundary']} sha {p['sha'][:16]}… head8 {p['head8']}＝R635 PIN tail_jumps live join 零漂移＝thiscall（ebx=ecx）＋栈参 3（term ret 0xc）＋无帧 cookie 形（cookie [0x6fb6a774] xor ebp→[ebp-4]·无 fs:[0] 挂链简化 cookie 形·尾 GS check）＝帧 0x110")
A("逐句段谱＝参数载入（[ebp+8]→eax＝arg1·[ebp+0xc]→ecx＝arg2 缓存 [ebp-0x110]·[ebp+0x10]＝arg3）→**六参 Storm 串调用**（push arg3/arg2/arg1/push 0x6fa53174 .rdata 串指针/lea eax,[ebp-0x108] 本地 0x104 缓冲/push 0x104/push eax→call 0x6f1205d4〔402B/69 既档 docs 27 档 Storm 串 API 域〕→add esp,0x18 六参清栈）→**查读**（lea ecx,[ebp-0x108]→push→lea ecx,[ebx+0x3c] this 容器域→call 0x6f6de950〔114B/50 新面〕→edi=返值/test/jne 汇合）＝**空支建节点**（call 0x6f120694〔210B/37〕→esi→lea ecx,[ebx+0x3c]→push edi(0)/push esi→call 0x6f6d4e60〔156B/64 新面〕→edi→[edi]=esi→eax=[edi+0x14] 节点域→cmp eax,ecx je 汇合→test→非零 {push 0/push 0xad7/push 0x6f9518fc/push eax→call 0x6f1205ce〔408B/70 既档〕＝断言参数 {0xad7/0xad8/0x6f9518fc .rdata 串指针}＝R622 body③ 同谱形}）→push 0xad8/push 0x6f9518fc/push [ebp-0x108]→call 0x6f120688〔222B/39〕→**[edi+0x14]=eax 节点域写回**＝**汇合派发**（push arg3/mov ecx,ebx thiscall/push 0x400/push [edi+0x18] 节点域/push arg2/push arg1→call 0x6f6d0830〔359B/94 邻体新面〕→eax=[edi+0x18]）→GS check call 0x6f771125（crates hotkey_clear.rs FN_GS_CHECK 单源 join·R606 既档）→ret 0xc")
A("census＝**单入口尾跳体实锤**＝E8 恰 0/E9 恰 1（站 0x6f690ad1∈0x6f690ac0 thunk＝R635 面二①体 E9 尾跳）＋dw 全映像零＝零直调零 vtable 挂载＝纯 thunk 专属靶机读如实")

A("")
A("== S2 出站 callee 归容（docs 全库 grep·python os.walk 通道） ==")
zc = sorted((k for k, pp in P["out_t740"].items() if pp["docs_zero"]), key=lambda x: int(x, 16))
A("8 体出站 callee 去重＝docs 零命中新登记面恰 " + str(len(zc)) + " 枚 extent 本刀新钉（登记不展开 own-body 逐句＝域窗沿留）＝"
  + "；".join(f"{k} {pp['bytes']}B/{pp['insns']} {pp['boundary']}" for k, pp in sorted(P["out_t740"].items(), key=lambda x: int(x[0], 16)) if pp["docs_zero"]))
A("前刀/既档 join＝0x6f1205ce（docs 40 档）/0x6f1205d4（docs 27 档）/0x6f771125（FN_GS_CHECK crates hotkey_clear.rs 单源 join·R606 既档）/0x6f120688（docs 19 档 extent 未钉＝沿留）/0x6f120694（docs 22 档 extent 未钉＝沿留）＝引用即闭零重证")

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("身份机读形＝串键缓存查读建节点＋节点域写回＋四参派发邻体＝域偏移语义（+0x3c 容器/+0x14 节点缓存/+0x18 节点域/0x400 常量/0x6fa53174·0x6f9518fc 串指针内容）UNPROVEN 不猜＝沿留②域词面归域词窗＝断言参数 {0xad7/0xad8} 与 R622 body③ 断言形同谱（机读形 join·语义不猜）")

A("")
A("== 沿留移交（R637 起·按需域窗） ==")
A("①出站新面 3 枚（0x6f6d4e60 156B/64/0x6f6de950 114B/50/0x6f6d0830 359B/94 邻体）own-body 逐句＝②0x6f120688/0x6f120694 extent 钉（docs 命中 extent 未钉面）＝③域词面＝域词窗沿留＝④R622③④⑤＋R623①–④＋R624③④＋R626③④＋R627③④＋R628③④＋R629③④＋R631③④＋R632③④＋R633③④＋R635③④承原样＝**R635 节沿留移交①「尾跳靶 0x6f6d0740 own-body 逐句」就此闭合（落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_tail740_ev.py（builder .local/tail740-ev-r636/ 不入仓·PIN 自 Game.dll 机械读数＋R635 PIN join 基准机读提取）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"TAIL740" not in _old:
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
