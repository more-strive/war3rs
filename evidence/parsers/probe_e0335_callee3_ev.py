# -*- coding: utf-8 -*-
"""BATTLE-CALLEE3-EV probe: battle ledger R635 = R633 leftover-1 = 3 eighth-
level docs-zero callees own-body expansion (thunk pair + setter; chain terminal).

Zero bridge capstone + PE direct read. Zero REA job. Zero execution.
PIN below was machine-read from Game.dll by the builder
(.local/newhost9-ev-r624/gen_probe.py); runtime recomputes everything and compares.
Extent join base = R624 probe PIN (probe_e0335_newhost9_ev.py hosts /
out_callees, 51 entries machine-extracted). Doc joins: e0256 s8.2 / e0308 /
e0340 / e0250 / e0294 / e0330 / e0333 (segment-level prior records).
Usage: python -I probe_e0335_callee3_ev.py [--write|--check]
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
SUMMARY = ROOT + "/evidence/summaries/e0335-callee3-ev.txt"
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
"callees3": [
"0x6f690ac0",
"0x6f696500",
"0x6f697ea0"
],
"join_base": {
"0x6f690ac0": {
"bytes": 22,
"insns": 10,
"boundary": "jmp+cc(10)",
"sha": "40f233c85a8b482ac20880b25e794545f87232ad25bb8c0b559cac72d70dbe57",
"head8": "558bec8b490885c9"
},
"0x6f696500": {
"bytes": 22,
"insns": 10,
"boundary": "jmp+cc(10)",
"sha": "866b8f4e5b74910a8d5545424fccfbb1ff83e93e0d7cae9de48061a6fa969cb5",
"head8": "558bec8b490885c9"
},
"0x6f697ea0": {
"bytes": 19,
"insns": 7,
"boundary": "ret+cc(12)",
"sha": "6f27b86c8c82c63cfbbc9b5a316fd988ee362b6f91de77ffc537e593c926f365",
"head8": "558bec8b490c8b45"
}
},
"bodies": {
"0x6f690ac0": {
"start": 1869155008,
"end": 1869155030,
"bytes": 22,
"insns": 10,
"boundary": "jmp+cc(10)",
"sha": "40f233c85a8b482ac20880b25e794545f87232ad25bb8c0b559cac72d70dbe57",
"head8": "558bec8b490885c9",
"term": "jmp 0x6f6d0740",
"r627_join": true,
"seq": [
[
1869155008,
1,
"push ebp"
],
[
1869155009,
2,
"mov ebp, esp"
],
[
1869155011,
3,
"mov ecx, dword ptr [ecx + 8]"
],
[
1869155014,
2,
"test ecx, ecx"
],
[
1869155016,
2,
"jne 0x6f690ad0"
],
[
1869155018,
2,
"xor eax, eax"
],
[
1869155020,
1,
"pop ebp"
],
[
1869155021,
3,
"ret 0xc"
],
[
1869155024,
1,
"pop ebp"
],
[
1869155025,
5,
"jmp 0x6f6d0740"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f696500": {
"start": 1869178112,
"end": 1869178134,
"bytes": 22,
"insns": 10,
"boundary": "jmp+cc(10)",
"sha": "866b8f4e5b74910a8d5545424fccfbb1ff83e93e0d7cae9de48061a6fa969cb5",
"head8": "558bec8b490885c9",
"term": "jmp 0x6f6de490",
"r627_join": true,
"seq": [
[
1869178112,
1,
"push ebp"
],
[
1869178113,
2,
"mov ebp, esp"
],
[
1869178115,
3,
"mov ecx, dword ptr [ecx + 8]"
],
[
1869178118,
2,
"test ecx, ecx"
],
[
1869178120,
2,
"jne 0x6f696510"
],
[
1869178122,
2,
"xor eax, eax"
],
[
1869178124,
1,
"pop ebp"
],
[
1869178125,
3,
"ret 0xc"
],
[
1869178128,
1,
"pop ebp"
],
[
1869178129,
5,
"jmp 0x6f6de490"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f697ea0": {
"start": 1869184672,
"end": 1869184691,
"bytes": 19,
"insns": 7,
"boundary": "ret+cc(12)",
"sha": "6f27b86c8c82c63cfbbc9b5a316fd988ee362b6f91de77ffc537e593c926f365",
"head8": "558bec8b490c8b45",
"term": "ret 4",
"r627_join": true,
"seq": [
[
1869184672,
1,
"push ebp"
],
[
1869184673,
2,
"mov ebp, esp"
],
[
1869184675,
3,
"mov ecx, dword ptr [ecx + 0xc]"
],
[
1869184678,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1869184681,
6,
"mov dword ptr [ecx + 0x21c], eax"
],
[
1869184687,
1,
"pop ebp"
],
[
1869184688,
3,
"ret 4"
]
],
"out_calls": [],
"vt_calls": []
}
},
"census": {
"0x6f690ac0": {
"e8": [
"0x6f3252a0"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3252a0": {
"kind": "e8",
"after": "5f5e5b8b4dfc33cde873be44",
"prev": [
"0x6f32529f",
"push esi"
],
"host": "0x6f3251f0",
"how": "outermost"
}
}
},
"0x6f696500": {
"e8": [
"0x6f324de8",
"0x6f324e36",
"0x6f324e4f",
"0x6f324e68",
"0x6f324e81",
"0x6f324f88",
"0x6f324fd6",
"0x6f324fef",
"0x6f325008",
"0x6f325021",
"0x6f32527a",
"0x6f3252c8",
"0x6f3252e1",
"0x6f3252fa",
"0x6f325313",
"0x6f3253d5",
"0x6f32541c",
"0x6f325461",
"0x6f32547c",
"0x6f325497"
],
"e9": [],
"dw": {},
"windows": {
"0x6f324de8": {
"kind": "e8",
"after": "85c074358b8df0feffffff71",
"prev": [
"0x6f324de2",
"mov dword ptr [ebp - 0x10c], eax"
],
"host": "0x6f324d80",
"how": "outermost"
},
"0x6f324e36": {
"kind": "e8",
"after": "85c075b2e84c9e3600535756",
"prev": [
"0x6f324e30",
"mov dword ptr [ebp - 0x10c], eax"
],
"host": "0x6f324d80",
"how": "outermost"
},
"0x6f324e4f": {
"kind": "e8",
"after": "85c07599e8a39d3600535756",
"prev": [
"0x6f324e49",
"mov dword ptr [ebp - 0x10c], eax"
],
"host": "0x6f324d80",
"how": "outermost"
},
"0x6f324e68": {
"kind": "e8",
"after": "85c07580e8aa9e3600535756",
"prev": [
"0x6f324e62",
"mov dword ptr [ebp - 0x10c], eax"
],
"host": "0x6f324d80",
"how": "outermost"
},
"0x6f324e81": {
"kind": "e8",
"after": "8b8df0feffff85c00f8563ff",
"prev": [
"0x6f324e7b",
"mov dword ptr [ebp - 0x10c], eax"
],
"host": "0x6f324d80",
"how": "outermost"
},
"0x6f324f88": {
"kind": "e8",
"after": "85c074358b8df0feffffff71",
"prev": [
"0x6f324f82",
"mov dword ptr [ebp - 0x10c], eax"
],
"host": "0x6f324f20",
"how": "outermost"
},
"0x6f324fd6": {
"kind": "e8",
"after": "85c075b2e8ac9c3600535756",
"prev": [
"0x6f324fd0",
"mov dword ptr [ebp - 0x10c], eax"
],
"host": "0x6f324f20",
"how": "outermost"
},
"0x6f324fef": {
"kind": "e8",
"after": "85c07599e8039c3600535756",
"prev": [
"0x6f324fe9",
"mov dword ptr [ebp - 0x10c], eax"
],
"host": "0x6f324f20",
"how": "outermost"
},
"0x6f325008": {
"kind": "e8",
"after": "85c07580e80a9d3600535756",
"prev": [
"0x6f325002",
"mov dword ptr [ebp - 0x10c], eax"
],
"host": "0x6f324f20",
"how": "outermost"
},
"0x6f325021": {
"kind": "e8",
"after": "8b8df0feffff85c00f8563ff",
"prev": [
"0x6f32501b",
"mov dword ptr [ebp - 0x10c], eax"
],
"host": "0x6f324f20",
"how": "outermost"
},
"0x6f32527a": {
"kind": "e8",
"after": "85c074358b8df0feffffff71",
"prev": [
"0x6f325274",
"mov dword ptr [ebp - 0x10c], eax"
],
"host": "0x6f3251f0",
"how": "outermost"
},
"0x6f3252c8": {
"kind": "e8",
"after": "85c075b2e8ba993600535756",
"prev": [
"0x6f3252c2",
"mov dword ptr [ebp - 0x10c], eax"
],
"host": "0x6f3251f0",
"how": "outermost"
},
"0x6f3252e1": {
"kind": "e8",
"after": "85c07599e811993600535756",
"prev": [
"0x6f3252db",
"mov dword ptr [ebp - 0x10c], eax"
],
"host": "0x6f3251f0",
"how": "outermost"
},
"0x6f3252fa": {
"kind": "e8",
"after": "85c07580e8189a3600535756",
"prev": [
"0x6f3252f4",
"mov dword ptr [ebp - 0x10c], eax"
],
"host": "0x6f3251f0",
"how": "outermost"
},
"0x6f325313": {
"kind": "e8",
"after": "8b8df0feffff85c00f8563ff",
"prev": [
"0x6f32530d",
"mov dword ptr [ebp - 0x10c], eax"
],
"host": "0x6f3251f0",
"how": "outermost"
},
"0x6f3253d5": {
"kind": "e8",
"after": "85c0742b8b8df0feffffff71",
"prev": [
"0x6f3253d4",
"push esi"
],
"host": "0x6f325370",
"how": "outermost"
},
"0x6f32541c": {
"kind": "e8",
"after": "85c0742a8b8df0feffffff71",
"prev": [
"0x6f325416",
"mov dword ptr [ebp - 0x10c], ecx"
],
"host": "0x6f325370",
"how": "outermost"
},
"0x6f325461": {
"kind": "e8",
"after": "85c075bbe891973600ff7514",
"prev": [
"0x6f325460",
"push esi"
],
"host": "0x6f325370",
"how": "outermost"
},
"0x6f32547c": {
"kind": "e8",
"after": "85c075a0e896983600ff7514",
"prev": [
"0x6f32547b",
"push esi"
],
"host": "0x6f325370",
"how": "outermost"
},
"0x6f325497": {
"kind": "e8",
"after": "8b8df0feffff85c075856804",
"prev": [
"0x6f325496",
"push esi"
],
"host": "0x6f325370",
"how": "outermost"
}
}
},
"0x6f697ea0": {
"e8": [
"0x6f324e00",
"0x6f324fa0",
"0x6f3250f4",
"0x6f32511d",
"0x6f325146",
"0x6f32516b",
"0x6f325190",
"0x6f325292",
"0x6f3253ed",
"0x6f325434"
],
"e9": [],
"dw": {},
"windows": {
"0x6f324e00": {
"kind": "e8",
"after": "8b8df4feffff535756e86dbc",
"prev": [
"0x6f324dfa",
"mov ecx, dword ptr [ebp - 0x10c]"
],
"host": "0x6f324d80",
"how": "outermost"
},
"0x6f324fa0": {
"kind": "e8",
"after": "8b8df4feffff535756e8edba",
"prev": [
"0x6f324f9a",
"mov ecx, dword ptr [ebp - 0x10c]"
],
"host": "0x6f324f20",
"how": "outermost"
},
"0x6f3250f4": {
"kind": "e8",
"after": "53578bcee83eb7360083f8ff",
"prev": [
"0x6f3250f1",
"push dword ptr [eax + 4]"
],
"host": "0x6f325090",
"how": "outermost"
},
"0x6f32511d": {
"kind": "e8",
"after": "53578bcee815b7360083f8ff",
"prev": [
"0x6f32511a",
"push dword ptr [eax + 4]"
],
"host": "0x6f325090",
"how": "outermost"
},
"0x6f325146": {
"kind": "e8",
"after": "53578bcee8ecb6360083f8ff",
"prev": [
"0x6f325143",
"push dword ptr [eax + 4]"
],
"host": "0x6f325090",
"how": "outermost"
},
"0x6f32516b": {
"kind": "e8",
"after": "53578bcee8c7b6360083f8ff",
"prev": [
"0x6f325168",
"push dword ptr [eax + 4]"
],
"host": "0x6f325090",
"how": "outermost"
},
"0x6f325190": {
"kind": "e8",
"after": "53578bcee8a2b6360083f8ff",
"prev": [
"0x6f32518d",
"push dword ptr [eax + 4]"
],
"host": "0x6f325090",
"how": "outermost"
},
"0x6f325292": {
"kind": "e8",
"after": "8b8df4feffff535756e81bb8",
"prev": [
"0x6f32528c",
"mov ecx, dword ptr [ebp - 0x10c]"
],
"host": "0x6f3251f0",
"how": "outermost"
},
"0x6f3253ed": {
"kind": "e8",
"after": "8b45148b8df4feffff505756",
"prev": [
"0x6f3253e7",
"mov ecx, dword ptr [ebp - 0x10c]"
],
"host": "0x6f325370",
"how": "outermost"
},
"0x6f325434": {
"kind": "e8",
"after": "ff75148b8df4feffff575653",
"prev": [
"0x6f32542e",
"mov ecx, dword ptr [ebp - 0x10c]"
],
"host": "0x6f325370",
"how": "outermost"
}
}
}
},
"tail_jumps": {
"0x6f6d0740": {
"bytes": 234,
"insns": 75,
"boundary": "ret+cc(6)",
"head8": "558bec81ec100100",
"sha": "879d2fd0171b9a90a5c33446a3e91a33d5f794cf0d569765491db44d3e364782",
"term": "ret 0xc",
"docs_hits_count": 0
},
"0x6f6de490": {
"bytes": 23,
"insns": 9,
"boundary": "ret+cc(9)",
"head8": "558bec6a00ff7510",
"sha": "73317d65ecde39f99718b8f7abead9c119cbd431a4024ba56721c4f41d32e4fb",
"term": "ret 0xc",
"docs_hits_count": 23
}
},
"profiles": {
"0x6f690ac0": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "jmp 0x6f6d0740",
"n_calls": 0,
"n_vt": 0
},
"0x6f696500": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "jmp 0x6f6de490",
"n_calls": 0,
"n_vt": 0
},
"0x6f697ea0": {
"thiscall": null,
"domains": [
"0xc"
],
"gates": [],
"term": "ret 4",
"n_calls": 0,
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
"r633_note",
"docs/evidence/e0335.md",
"## 增补（CALLEE5-EV"
],
[
"d120ba00",
"docs/evidence/e0291.md",
"RENDER-D120BA00-EV"
],
[
"domhost2_r630",
"docs/evidence/e0335.md",
"## 增补（DOMHOST2-EV"
]
]
}
''')


# ---------- S0 identity ----------
check("S0.dll_sha", dll_sha == PIN["dll_sha"])

C3 = PIN["callees3"]
JB = PIN["join_base"]
build_known()

# ---------- S1 extent re-pin join (3, R633 PIN out8 zero drift) ----------
ok1 = True
for t in C3:
    hv = int(t, 16)
    ins, ext, note = walk(hv)
    p = PIN["bodies"][t]
    j = JB[t]
    if not (len(ins) == p["insns"] == j["insns"] and note == p["boundary"] == j["boundary"]
            and ext[1] - hv == p["bytes"] == j["bytes"]
            and hashlib.sha256(data[v2o(hv): v2o(hv) + p["bytes"]]).hexdigest() == p["sha"] == j["sha"]
            and data[v2o(hv): v2o(hv) + 8].hex() == p["head8"] == j["head8"]):
        ok1 = False
check("S1.extents_3", ok1)

# ---------- S2 full SEQ equality ----------
ok2 = True
for t in C3:
    ins, _, _ = walk(int(t, 16))
    if [[a, s, x] for a, s, x in ins] != PIN["bodies"][t]["seq"]:
        ok2 = False
check("S2.seq_3", ok2)

# ---------- S3 census three channels ----------
ok3 = True
for t in C3:
    c = PIN["census"][t]
    if not (rel_callers(int(t, 16), 0xE8) == c["e8"] and rel_callers(int(t, 16), 0xE9) == c["e9"]
            and dword_hits(int(t, 16)) == c["dw"]):
        ok3 = False
check("S3.census_3", ok3)
check("S3.696500.e8_20", len(PIN["census"]["0x6f696500"]["e8"]) == 20)
check("S3.zero_direct_calls", all(len(PIN["bodies"][t]["out_calls"]) == 0 for t in C3))

# ---------- S4 station windows ----------
build_known()
for k, v in PIN["anchor_bodies"].items():
    KNOWN.setdefault(int(k, 16), (v[0], v[1], v[2], v[3]))
ok4 = True
for t in C3:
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

# ---------- S5 tail-jump targets ----------
ok5 = True
for k, p in PIN["tail_jumps"].items():
    hv = int(k, 16)
    ins, ext, note = walk(hv)
    if not (len(ins) == p["insns"] and note == p["boundary"] and ext[1] - hv == p["bytes"]
            and hashlib.sha256(data[v2o(hv): v2o(hv) + p["bytes"]]).hexdigest() == p["sha"]
            and data[v2o(hv): v2o(hv) + 8].hex() == p["head8"] and ins[-1][2] == p["term"]):
        ok5 = False
check("S5.tail_jumps", ok5)
check("S5.tail_targets_in_seq", "jmp 0x6f6d0740" in [x for _, _, x in PIN["bodies"]["0x6f690ac0"]["seq"]]
      and "jmp 0x6f6de490" in [x for _, _, x in PIN["bodies"]["0x6f696500"]["seq"]])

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


A("CALLEE3 G0 identity＝Game.dll sha256 " + P["dll_sha"][:16] + "…" + P["dll_sha"][-4:]
  + "＝battle 台账 R635＝R633 节沿留移交①兑现＝八级 docs 零命中 callee 3 枚 own-body 逐句展开＝零桥 capstone＋PE 直读 零新 REA job〔查库先行＝3 靶 extent 全 R633 PIN out8 既钉（probe_e0335_callee5_ev.py 机读提取零手抄）＝own-body SEQ 机读层全库零在档空洞成立（python os.walk 逐文件字节检索·三枚 e0335 命中＝R633 CALLEE5-EV 节自登记行〔面二亮点〕非 own-body）＝九级归容＝**链自然终结**〕")

A("")
A("== S1 主面 3 枚 own-body 逐句（extent R633 live join 零漂移） ==")
for t in C3:
    A("·" + one(t))

A("")
A("== S2 主面 逐句机械解 ==")
A("①0x6f690ac0＝null 守卫转发 thunk：push ebp/mov ebp,esp→mov ecx,[this+0x8]（域 +0x8 句柄）→test/jne→空 {xor eax,eax/pop ebp/ret 0xc 三栈参}→非空 {pop ebp/**jmp 0x6f6d0740 尾跳**}＝**尾跳靶 0x6f6d0740 234B/75 ret 0xc 本刀新钉（docs 零命中·登记不展开 own-body 逐句＝域窗沿留）**")
A("②0x6f696500＝同模板 null 守卫转发 thunk：[this+0x8] null 门→jmp **0x6f6de490** 尾跳＝**尾跳靶 0x6f6de490 23B/9 ret 0xc 既档 23 档命中（高频共享体）＝引用即闭零重证**＝①②同 22B/10 jmp 形·靶异（0x6f6d0740/0x6f6de490）机读")
A("③0x6f697ea0＝单域写 setter：push ebp/mov ebp,esp→mov ecx,[this+0xc]（域 +0xc 句柄）→mov eax,[ebp+8]（栈参）→**mov [ecx+0x21c],eax 域写站（+0x21c 域）**→pop ebp/ret 4＝零 callee＝setter 形机读")
A("**九级归容＝链自然终结＝3 体零直接 call**（转发靠 jmp 尾跳·setter 零调用）＝递归展开链到头机读如实")

A("")
A("== S3 站窗 caller 谱 ==")
for t in C3:
    c = CC[t]
    A(f"{t}＝E8 恰 {len(c['e8'])} 站 {(' '.join(c['e8']) if c['e8'] else '全零')}＋E9 {len(c['e9'])}＋dw {({s: len(v) for s, v in c['dw'].items()} or '零')}＝站窗合计 {len(c['windows'])}（宿主线性 SEQ 前驱）")

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("3 体身份汇总（机读形）＝null 守卫转发 thunk 对（同模板异靶）＋单域写 setter（+0x21c 域）＝域偏移语义/id 业务名 UNPROVEN 不猜＝沿留②域词面归域词窗＝九级链终结＝无新归容面沿留")

A("")
A("== 沿留移交（R636 起·按需域窗） ==")
A("①尾跳靶 0x6f6d0740 234B/75 own-body 逐句（extent 本刀新钉·docs 零命中）＝②域词面＝域词窗沿留＝③R622③④⑤＋R623①–④＋R624③④＋R626③④＋R627③④＋R628③④＋R629③④＋R631③④＋R632③④＋R633③④承原样＝**R633 节沿留移交①「八级 docs 零命中 3 枚 own-body 逐句」就此闭合（落档不落码）**＝**递归 callee 展开链九级自然终结（3 体零直接 call）＝链收口**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_callee3_ev.py（builder .local/callee3-ev-r635/ 不入仓·PIN 自 Game.dll 机械读数＋R633 PIN join 基准机读提取）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"CALLEE3" not in _old:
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
