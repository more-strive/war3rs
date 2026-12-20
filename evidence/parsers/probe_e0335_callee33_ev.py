# -*- coding: utf-8 -*-
"""BATTLE-CALLEE33-EV probe: battle ledger R628 = R627 leftover-1 = 33 third-
level newly-registered callees own-body expansion.

Zero bridge capstone + PE direct read. Zero REA job. Zero execution.
PIN below was machine-read from Game.dll by the builder
(.local/newhost9-ev-r624/gen_probe.py); runtime recomputes everything and compares.
Extent join base = R624 probe PIN (probe_e0335_newhost9_ev.py hosts /
out_callees, 51 entries machine-extracted). Doc joins: e0256 s8.2 / e0308 /
e0340 / e0250 / e0294 / e0330 / e0333 (segment-level prior records).
Usage: python -I probe_e0335_callee33_ev.py [--write|--check]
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
SUMMARY = ROOT + "/evidence/summaries/e0335-callee33-ev.txt"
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
"callees33": [
"0x6f03b9e0",
"0x6f1b3740",
"0x6f1bfce0",
"0x6f25e410",
"0x6f323090",
"0x6f323fa0",
"0x6f326000",
"0x6f326080",
"0x6f326760",
"0x6f326b60",
"0x6f326dd0",
"0x6f326fe0",
"0x6f34ddf0",
"0x6f34de60",
"0x6f34efc0",
"0x6f34f050",
"0x6f355be0",
"0x6f3587b0",
"0x6f3648f0",
"0x6f3ada70",
"0x6f3af8c0",
"0x6f3d8320",
"0x6f3ef9c0",
"0x6f3efa80",
"0x6f3fb060",
"0x6f404740",
"0x6f40f5f0",
"0x6f412600",
"0x6f57b800",
"0x6f5bb1f0",
"0x6f5cd9f0",
"0x6f652620",
"0x6f6854e0"
],
"join_base": {
"0x6f03b9e0": {
"bytes": 18,
"insns": 5,
"boundary": "jmp+cc(12)",
"sha": "9e81002b75804b77c88641b798562b4a9153ac6d2505bf2b7f846f20ba5f143d",
"head8": "8b510c8b4908e865"
},
"0x6f1b3740": {
"bytes": 9,
"insns": 4,
"boundary": "jmp+cc(7)",
"sha": "66629b46e55dab0946dcbd123cdb2b1a2fcb7cfab9212527a4b2452a719492e9",
"head8": "558bec5de9070000"
},
"0x6f1bfce0": {
"bytes": 45,
"insns": 17,
"boundary": "ret+cc(3)",
"sha": "4ce9d240ed296bce68076dda2a90db8300984ef54923fd92f19fb4c0da378327",
"head8": "558becb801000000"
},
"0x6f25e410": {
"bytes": 49,
"insns": 16,
"boundary": "ret+cc(12)",
"sha": "56490898f9acaf907872d1aba7ef896f01ac7f2251c93cb72bd2452714d37f9a",
"head8": "558bec51ff751c81"
},
"0x6f323090": {
"bytes": 118,
"insns": 45,
"boundary": "ret+cc(10)",
"sha": "534205db7dc7eb2110e92cf238c894901df6395043d148cd8c4ece83ddcc7ef1",
"head8": "568bf2ba20ab986f"
},
"0x6f323fa0": {
"bytes": 46,
"insns": 19,
"boundary": "ret+cc(2)",
"sha": "be69216b37086f57abb278809d995b4b7b0188876dde3bc383eba052ddd4c7c3",
"head8": "558bec56578bf98b"
},
"0x6f326000": {
"bytes": 54,
"insns": 20,
"boundary": "ret+cc(10)",
"sha": "723d3f561dfad850d90cbc1f13ac6f2029450c126ec6c4b06fd06d1a246f9cfa",
"head8": "568bf2baa0ac986f"
},
"0x6f326080": {
"bytes": 69,
"insns": 27,
"boundary": "ret+cc(11)",
"sha": "76afb07aaa5974809852f49a235136d88a48faf4caad09975f7f23a8b77227f2",
"head8": "568bf2ba2cab986f"
},
"0x6f326760": {
"bytes": 37,
"insns": 14,
"boundary": "ret+cc(11)",
"sha": "9d5b02a9f1bff4ff9acb537a58faedc907e50dae54310486581e6713ac0e909b",
"head8": "558bec6a00ff7508"
},
"0x6f326b60": {
"bytes": 49,
"insns": 19,
"boundary": "ret+cc(12)",
"sha": "f75557f4f2abe2da4d9d0b0263f149c18ec5175d405c5e3a9d1cd26895b74087",
"head8": "568bf2ba48ad986f"
},
"0x6f326dd0": {
"bytes": 324,
"insns": 104,
"boundary": "ret+cc(12)",
"sha": "ea6bdfd89fbb99fb3175fc42ccb71deefe0818ff3dba70a542000858788bc486",
"head8": "558bec81ec8c0000"
},
"0x6f326fe0": {
"bytes": 51,
"insns": 19,
"boundary": "ret+cc(12)",
"sha": "dfcf99da1ed7f66dfc767fad11fa91c700de80990cc049d0501282aafbd6cac8",
"head8": "568bf2ba34ad986f"
},
"0x6f34ddf0": {
"bytes": 102,
"insns": 36,
"boundary": "ret+cc(10)",
"sha": "8c0ccbe2395b0ab929c0f4e81b5327e1e640ee4632d12faada091a3598adb5bc",
"head8": "558bec56ff750c8b"
},
"0x6f34de60": {
"bytes": 100,
"insns": 36,
"boundary": "ret+cc(12)",
"sha": "3282bd97b3c5c7286b67e3ce4a65fbe52c674d093b117aab45b02c3263934b10",
"head8": "558bec56ff750c8b"
},
"0x6f34efc0": {
"bytes": 132,
"insns": 49,
"boundary": "ret+cc(12)",
"sha": "585e50f02f4bf007ef1063c776e8667d5fb63390a73678160a2556a05fbb8e21",
"head8": "558bec56578bf9e8"
},
"0x6f34f050": {
"bytes": 132,
"insns": 49,
"boundary": "ret+cc(12)",
"sha": "f2559bb0eb1447b6601693996ab0067cce97144685e5e6c846e6180dda188c3a",
"head8": "558bec56578bf9e8"
},
"0x6f355be0": {
"bytes": 97,
"insns": 35,
"boundary": "ret+cc(12)",
"sha": "185da7f50a5c6da2d686c3be7dfa613accc620a3f2dc67e1de9b4be998c46c15",
"head8": "558bec5357ff750c"
},
"0x6f3587b0": {
"bytes": 55,
"insns": 25,
"boundary": "ret+cc(9)",
"sha": "c62290ea9b2560ccb83cdfeb19059b90815626cdd2dd6bea861438155e3026e2",
"head8": "558bec56578bf28b"
},
"0x6f3648f0": {
"bytes": 101,
"insns": 30,
"boundary": "ret+cc(11)",
"sha": "6000483fa5826a86576c51385fff5d0d38b38f905e34608a2183b2f1d2d178d4",
"head8": "558bec83ec18568b"
},
"0x6f3ada70": {
"bytes": 45,
"insns": 11,
"boundary": "jmp+cc(3)",
"sha": "372fdd5ab75732b970dbf6bc9dc179b6698267464c11df43e3d73f55a68474c4",
"head8": "568bf18b8e340100"
},
"0x6f3af8c0": {
"bytes": 557,
"insns": 152,
"boundary": "ret+cc(3)",
"sha": "c57aaeedbd39bc9188243c309550d7583932dabf7226e4d189f5453e3ed90bfd",
"head8": "558bec83ec24a174"
},
"0x6f3d8320": {
"bytes": 91,
"insns": 36,
"boundary": "ret+cc(5)",
"sha": "558613c76072cc7370183ccb482655bb92e1822e4518940fd241ed992be6fce0",
"head8": "558bec535657ff75"
},
"0x6f3ef9c0": {
"bytes": 164,
"insns": 54,
"boundary": "decode-fail",
"sha": "a1685b3e172b4a19864eff181ef402236c2a23618f9cc3590053df3fa0fbc88f",
"head8": "558bec8b4d0833c0"
},
"0x6f3efa80": {
"bytes": 124,
"insns": 48,
"boundary": "decode-fail",
"sha": "35c68fa147782dc5f545b4cc7a079bd27ac82c14d63e88831c74696071e1cde6",
"head8": "558bec568b750881"
},
"0x6f3fb060": {
"bytes": 303,
"insns": 92,
"boundary": "ret+cc(1)",
"sha": "da6f0d0d31c167f55831c4d0f1ad8fad82d92011293ae720350b6d618104db15",
"head8": "558bec83ec18566a"
},
"0x6f404740": {
"bytes": 303,
"insns": 92,
"boundary": "ret+cc(1)",
"sha": "54b0ef7535a0d18554ed1d701ed64cd01b360711aaa427c52972f6865244b25e",
"head8": "558bec83ec18566a"
},
"0x6f40f5f0": {
"bytes": 291,
"insns": 89,
"boundary": "ret+cc(12)",
"sha": "be6627e1645b477100bee4ab03970f48c76b838ca9d17f968d61cea100713871",
"head8": "558bec83ec185657"
},
"0x6f412600": {
"bytes": 153,
"insns": 58,
"boundary": "ret+cc(7)",
"sha": "f72714b8e28b1cb232d7cebcb95d034537d7d74863b00d8a2574ea065eee0971",
"head8": "558bec83ec085356"
},
"0x6f57b800": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"sha": "c583dc2f81c1011068807bb22f814059d1a5b635af412e170ec866e37809484c",
"head8": "b867634e42c3cccc"
},
"0x6f5bb1f0": {
"bytes": 183,
"insns": 59,
"boundary": "ret+cc(9)",
"sha": "68220b6ec793c89cc76102faeec43513621aab2e11cf03c07882317be42028ab",
"head8": "558bec83ec105657"
},
"0x6f5cd9f0": {
"bytes": 893,
"insns": 237,
"boundary": "ret+cc(3)",
"sha": "0625783b3adac2840bbc659f1929e3e72af1c48f4fbe1ea295e7e3fd9e463a8a",
"head8": "558bec6aff689ebe"
},
"0x6f652620": {
"bytes": 114,
"insns": 44,
"boundary": "ret+cc(12)",
"sha": "10020826e29e6a6a99a7bfb2d66e665ffcd4dfaff0b6646bf2c64309561fc821",
"head8": "558bec568b353842"
},
"0x6f6854e0": {
"bytes": 48,
"insns": 19,
"boundary": "seamless",
"sha": "e9e939c65674654963b16098062a50476fd2728909d6d264412b5536be605765",
"head8": "558bec8b45088901"
}
},
"bodies": {
"0x6f03b9e0": {
"start": 1862515168,
"end": 1862515186,
"bytes": 18,
"insns": 5,
"boundary": "jmp+cc(12)",
"sha": "9e81002b75804b77c88641b798562b4a9153ac6d2505bf2b7f846f20ba5f143d",
"head8": "8b510c8b4908e865",
"term": "jmp 0x6f11af10",
"r627_join": true,
"seq": [
[
1862515168,
3,
"mov edx, dword ptr [ecx + 0xc]"
],
[
1862515171,
3,
"mov ecx, dword ptr [ecx + 8]"
],
[
1862515174,
5,
"call 0x6f037350"
],
[
1862515179,
2,
"mov ecx, eax"
],
[
1862515181,
5,
"jmp 0x6f11af10"
]
],
"out_calls": [
[
1862515174,
"0x6f037350"
]
],
"vt_calls": []
},
"0x6f1b3740": {
"start": 1864054592,
"end": 1864054601,
"bytes": 9,
"insns": 4,
"boundary": "jmp+cc(7)",
"sha": "66629b46e55dab0946dcbd123cdb2b1a2fcb7cfab9212527a4b2452a719492e9",
"head8": "558bec5de9070000",
"term": "jmp 0x6f1b3750",
"r627_join": true,
"seq": [
[
1864054592,
1,
"push ebp"
],
[
1864054593,
2,
"mov ebp, esp"
],
[
1864054595,
1,
"pop ebp"
],
[
1864054596,
5,
"jmp 0x6f1b3750"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f1bfce0": {
"start": 1864105184,
"end": 1864105229,
"bytes": 45,
"insns": 17,
"boundary": "ret+cc(3)",
"sha": "4ce9d240ed296bce68076dda2a90db8300984ef54923fd92f19fb4c0da378327",
"head8": "558becb801000000",
"term": "ret 0x14",
"r627_join": true,
"seq": [
[
1864105184,
1,
"push ebp"
],
[
1864105185,
2,
"mov ebp, esp"
],
[
1864105187,
5,
"mov eax, 1"
],
[
1864105192,
2,
"mov edx, ecx"
],
[
1864105194,
3,
"test byte ptr [ebp + 0x10], al"
],
[
1864105197,
2,
"jne 0x6f1bfd09"
],
[
1864105199,
3,
"push dword ptr [ebp + 0x18]"
],
[
1864105202,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1864105205,
3,
"push dword ptr [ebp + 0x14]"
],
[
1864105208,
3,
"shl ax, cl"
],
[
1864105211,
2,
"mov ecx, edx"
],
[
1864105213,
3,
"push dword ptr [ebp + 0xc]"
],
[
1864105216,
3,
"movzx eax, ax"
],
[
1864105219,
1,
"push eax"
],
[
1864105220,
5,
"call 0x6f1c0350"
],
[
1864105225,
1,
"pop ebp"
],
[
1864105226,
3,
"ret 0x14"
]
],
"out_calls": [
[
1864105220,
"0x6f1c0350"
]
],
"vt_calls": []
},
"0x6f25e410": {
"start": 1864754192,
"end": 1864754241,
"bytes": 49,
"insns": 16,
"boundary": "ret+cc(12)",
"sha": "56490898f9acaf907872d1aba7ef896f01ac7f2251c93cb72bd2452714d37f9a",
"head8": "558bec51ff751c81",
"term": "ret 0x18",
"r627_join": true,
"seq": [
[
1864754192,
1,
"push ebp"
],
[
1864754193,
2,
"mov ebp, esp"
],
[
1864754195,
1,
"push ecx"
],
[
1864754196,
3,
"push dword ptr [ebp + 0x1c]"
],
[
1864754199,
6,
"add ecx, 0xb8"
],
[
1864754205,
7,
"mov dword ptr [ebp - 4], 0"
],
[
1864754212,
3,
"push dword ptr [ebp + 0x18]"
],
[
1864754215,
3,
"push dword ptr [ebp + 0x14]"
],
[
1864754218,
3,
"push dword ptr [ebp + 0x10]"
],
[
1864754221,
3,
"push dword ptr [ebp + 0xc]"
],
[
1864754224,
3,
"push dword ptr [ebp + 8]"
],
[
1864754227,
5,
"call 0x6f03aeb0"
],
[
1864754232,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1864754235,
2,
"mov esp, ebp"
],
[
1864754237,
1,
"pop ebp"
],
[
1864754238,
3,
"ret 0x18"
]
],
"out_calls": [
[
1864754227,
"0x6f03aeb0"
]
],
"vt_calls": []
},
"0x6f323090": {
"start": 1865560208,
"end": 1865560326,
"bytes": 118,
"insns": 45,
"boundary": "ret+cc(10)",
"sha": "534205db7dc7eb2110e92cf238c894901df6395043d148cd8c4ece83ddcc7ef1",
"head8": "568bf2ba20ab986f",
"term": "ret",
"r627_join": true,
"seq": [
[
1865560208,
1,
"push esi"
],
[
1865560209,
2,
"mov esi, edx"
],
[
1865560211,
5,
"mov edx, 0x6f98ab20"
],
[
1865560216,
5,
"call 0x6f327020"
],
[
1865560221,
2,
"test eax, eax"
],
[
1865560223,
2,
"je 0x6f3230bc"
],
[
1865560225,
6,
"mov ecx, dword ptr [eax + 0xdc]"
],
[
1865560231,
2,
"test ecx, ecx"
],
[
1865560233,
2,
"je 0x6f3230bc"
],
[
1865560235,
6,
"mov eax, dword ptr [eax + 0xe0]"
],
[
1865560241,
1,
"dec ecx"
],
[
1865560242,
2,
"cmp ecx, esi"
],
[
1865560244,
3,
"cmovb esi, ecx"
],
[
1865560247,
3,
"mov eax, dword ptr [eax + esi*4]"
],
[
1865560250,
1,
"pop esi"
],
[
1865560251,
1,
"ret"
],
[
1865560252,
2,
"xor eax, eax"
],
[
1865560254,
1,
"pop esi"
],
[
1865560255,
1,
"ret"
],
[
1865560256,
1,
"push esi"
],
[
1865560257,
2,
"mov esi, edx"
],
[
1865560259,
5,
"mov edx, 0x6f98ab14"
],
[
1865560264,
5,
"call 0x6f327020"
],
[
1865560269,
2,
"test eax, eax"
],
[
1865560271,
2,
"je 0x6f3230ec"
],
[
1865560273,
6,
"mov ecx, dword ptr [eax + 0x124]"
],
[
1865560279,
2,
"test ecx, ecx"
],
[
1865560281,
2,
"je 0x6f3230ec"
],
[
1865560283,
6,
"mov eax, dword ptr [eax + 0x128]"
],
[
1865560289,
1,
"dec ecx"
],
[
1865560290,
2,
"cmp ecx, esi"
],
[
1865560292,
3,
"cmovb esi, ecx"
],
[
1865560295,
3,
"mov eax, dword ptr [eax + esi*4]"
],
[
1865560298,
1,
"pop esi"
],
[
1865560299,
1,
"ret"
],
[
1865560300,
2,
"xor eax, eax"
],
[
1865560302,
1,
"pop esi"
],
[
1865560303,
1,
"ret"
],
[
1865560304,
5,
"mov edx, 0x6f98aad0"
],
[
1865560309,
5,
"call 0x6f327020"
],
[
1865560314,
2,
"test eax, eax"
],
[
1865560316,
2,
"jne 0x6f3230ff"
],
[
1865560318,
1,
"ret"
],
[
1865560319,
6,
"mov eax, dword ptr [eax + 0x124]"
],
[
1865560325,
1,
"ret"
]
],
"out_calls": [
[
1865560216,
"0x6f327020"
],
[
1865560264,
"0x6f327020"
],
[
1865560309,
"0x6f327020"
]
],
"vt_calls": []
},
"0x6f323fa0": {
"start": 1865564064,
"end": 1865564110,
"bytes": 46,
"insns": 19,
"boundary": "ret+cc(2)",
"sha": "be69216b37086f57abb278809d995b4b7b0188876dde3bc383eba052ddd4c7c3",
"head8": "558bec56578bf98b",
"term": "ret 4",
"r627_join": true,
"seq": [
[
1865564064,
1,
"push ebp"
],
[
1865564065,
2,
"mov ebp, esp"
],
[
1865564067,
1,
"push esi"
],
[
1865564068,
1,
"push edi"
],
[
1865564069,
2,
"mov edi, ecx"
],
[
1865564071,
2,
"mov esi, edx"
],
[
1865564073,
6,
"mov ecx, dword ptr [0x6fbe5b64]"
],
[
1865564079,
2,
"test ecx, ecx"
],
[
1865564081,
2,
"jne 0x6f323fbe"
],
[
1865564083,
5,
"call 0x6f333660"
],
[
1865564088,
6,
"mov ecx, dword ptr [0x6fbe5b64]"
],
[
1865564094,
3,
"push dword ptr [ebp + 8]"
],
[
1865564097,
1,
"push esi"
],
[
1865564098,
1,
"push edi"
],
[
1865564099,
5,
"call 0x6f323f00"
],
[
1865564104,
1,
"pop edi"
],
[
1865564105,
1,
"pop esi"
],
[
1865564106,
1,
"pop ebp"
],
[
1865564107,
3,
"ret 4"
]
],
"out_calls": [
[
1865564083,
"0x6f333660"
],
[
1865564099,
"0x6f323f00"
]
],
"vt_calls": []
},
"0x6f326000": {
"start": 1865572352,
"end": 1865572406,
"bytes": 54,
"insns": 20,
"boundary": "ret+cc(10)",
"sha": "723d3f561dfad850d90cbc1f13ac6f2029450c126ec6c4b06fd06d1a246f9cfa",
"head8": "568bf2baa0ac986f",
"term": "ret",
"r627_join": true,
"seq": [
[
1865572352,
1,
"push esi"
],
[
1865572353,
2,
"mov esi, edx"
],
[
1865572355,
5,
"mov edx, 0x6f98aca0"
],
[
1865572360,
5,
"call 0x6f327020"
],
[
1865572365,
2,
"test eax, eax"
],
[
1865572367,
2,
"je 0x6f32602f"
],
[
1865572369,
6,
"mov ecx, dword ptr [eax + 0x224]"
],
[
1865572375,
2,
"test ecx, ecx"
],
[
1865572377,
2,
"je 0x6f32602f"
],
[
1865572379,
6,
"mov eax, dword ptr [eax + 0x228]"
],
[
1865572385,
1,
"dec ecx"
],
[
1865572386,
2,
"cmp ecx, esi"
],
[
1865572388,
3,
"cmovb esi, ecx"
],
[
1865572391,
3,
"lea ecx, [esi + esi*2]"
],
[
1865572394,
3,
"lea eax, [eax + ecx*4]"
],
[
1865572397,
1,
"pop esi"
],
[
1865572398,
1,
"ret"
],
[
1865572399,
5,
"mov eax, 0x6fbe6170"
],
[
1865572404,
1,
"pop esi"
],
[
1865572405,
1,
"ret"
]
],
"out_calls": [
[
1865572360,
"0x6f327020"
]
],
"vt_calls": []
},
"0x6f326080": {
"start": 1865572480,
"end": 1865572549,
"bytes": 69,
"insns": 27,
"boundary": "ret+cc(11)",
"sha": "76afb07aaa5974809852f49a235136d88a48faf4caad09975f7f23a8b77227f2",
"head8": "568bf2ba2cab986f",
"term": "ret",
"r627_join": true,
"seq": [
[
1865572480,
1,
"push esi"
],
[
1865572481,
2,
"mov esi, edx"
],
[
1865572483,
5,
"mov edx, 0x6f98ab2c"
],
[
1865572488,
5,
"call 0x6f327020"
],
[
1865572493,
2,
"test eax, eax"
],
[
1865572495,
2,
"je 0x6f3260ac"
],
[
1865572497,
6,
"mov ecx, dword ptr [eax + 0xe8]"
],
[
1865572503,
2,
"test ecx, ecx"
],
[
1865572505,
2,
"je 0x6f3260ac"
],
[
1865572507,
6,
"mov eax, dword ptr [eax + 0xec]"
],
[
1865572513,
1,
"dec ecx"
],
[
1865572514,
2,
"cmp ecx, esi"
],
[
1865572516,
3,
"cmovb esi, ecx"
],
[
1865572519,
3,
"mov eax, dword ptr [eax + esi*4]"
],
[
1865572522,
1,
"pop esi"
],
[
1865572523,
1,
"ret"
],
[
1865572524,
2,
"xor eax, eax"
],
[
1865572526,
1,
"pop esi"
],
[
1865572527,
1,
"ret"
],
[
1865572528,
5,
"mov edx, 0x6f98a970"
],
[
1865572533,
5,
"call 0x6f327020"
],
[
1865572538,
2,
"test eax, eax"
],
[
1865572540,
2,
"jne 0x6f3260c1"
],
[
1865572542,
2,
"fld1"
],
[
1865572544,
1,
"ret"
],
[
1865572545,
3,
"fld dword ptr [eax + 0x54]"
],
[
1865572548,
1,
"ret"
]
],
"out_calls": [
[
1865572488,
"0x6f327020"
],
[
1865572533,
"0x6f327020"
]
],
"vt_calls": []
},
"0x6f326760": {
"start": 1865574240,
"end": 1865574277,
"bytes": 37,
"insns": 14,
"boundary": "ret+cc(11)",
"sha": "9d5b02a9f1bff4ff9acb537a58faedc907e50dae54310486581e6713ac0e909b",
"head8": "558bec6a00ff7508",
"term": "ret 4",
"r627_join": true,
"seq": [
[
1865574240,
1,
"push ebp"
],
[
1865574241,
2,
"mov ebp, esp"
],
[
1865574243,
2,
"push 0"
],
[
1865574245,
3,
"push dword ptr [ebp + 8]"
],
[
1865574248,
1,
"push edx"
],
[
1865574249,
1,
"push ecx"
],
[
1865574250,
6,
"mov ecx, dword ptr [0x6fbe5b64]"
],
[
1865574256,
5,
"call 0x6f326450"
],
[
1865574261,
2,
"test eax, eax"
],
[
1865574263,
5,
"mov ecx, 0x6f9887c0"
],
[
1865574268,
3,
"cmovne ecx, eax"
],
[
1865574271,
2,
"mov eax, ecx"
],
[
1865574273,
1,
"pop ebp"
],
[
1865574274,
3,
"ret 4"
]
],
"out_calls": [
[
1865574256,
"0x6f326450"
]
],
"vt_calls": []
},
"0x6f326b60": {
"start": 1865575264,
"end": 1865575313,
"bytes": 49,
"insns": 19,
"boundary": "ret+cc(12)",
"sha": "f75557f4f2abe2da4d9d0b0263f149c18ec5175d405c5e3a9d1cd26895b74087",
"head8": "568bf2ba48ad986f",
"term": "ret",
"r627_join": true,
"seq": [
[
1865575264,
1,
"push esi"
],
[
1865575265,
2,
"mov esi, edx"
],
[
1865575267,
5,
"mov edx, 0x6f98ad48"
],
[
1865575272,
5,
"call 0x6f327020"
],
[
1865575277,
2,
"test eax, eax"
],
[
1865575279,
2,
"je 0x6f326b8c"
],
[
1865575281,
6,
"mov ecx, dword ptr [eax + 0x274]"
],
[
1865575287,
2,
"test ecx, ecx"
],
[
1865575289,
2,
"je 0x6f326b8c"
],
[
1865575291,
6,
"mov eax, dword ptr [eax + 0x278]"
],
[
1865575297,
1,
"dec ecx"
],
[
1865575298,
2,
"cmp ecx, esi"
],
[
1865575300,
3,
"cmovb esi, ecx"
],
[
1865575303,
3,
"mov eax, dword ptr [eax + esi*4]"
],
[
1865575306,
1,
"pop esi"
],
[
1865575307,
1,
"ret"
],
[
1865575308,
3,
"or eax, 0xffffffff"
],
[
1865575311,
1,
"pop esi"
],
[
1865575312,
1,
"ret"
]
],
"out_calls": [
[
1865575272,
"0x6f327020"
]
],
"vt_calls": []
},
"0x6f326dd0": {
"start": 1865575888,
"end": 1865576212,
"bytes": 324,
"insns": 104,
"boundary": "ret+cc(12)",
"sha": "ea6bdfd89fbb99fb3175fc42ccb71deefe0818ff3dba70a542000858788bc486",
"head8": "558bec81ec8c0000",
"term": "ret 8",
"r627_join": true,
"seq": [
[
1865575888,
1,
"push ebp"
],
[
1865575889,
2,
"mov ebp, esp"
],
[
1865575891,
6,
"sub esp, 0x8c"
],
[
1865575897,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1865575902,
2,
"xor eax, ebp"
],
[
1865575904,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1865575907,
1,
"push ebx"
],
[
1865575908,
2,
"mov ebx, ecx"
],
[
1865575910,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1865575913,
1,
"push esi"
],
[
1865575914,
2,
"mov esi, edx"
],
[
1865575916,
3,
"mov edx, dword ptr [ebp + 0xc]"
],
[
1865575919,
1,
"push edi"
],
[
1865575920,
6,
"mov dword ptr [ebp - 0x8c], esi"
],
[
1865575926,
3,
"mov byte ptr [ebx], 0"
],
[
1865575929,
5,
"call 0x6f326c30"
],
[
1865575934,
2,
"mov edi, eax"
],
[
1865575936,
6,
"mov dword ptr [ebp - 0x88], edi"
],
[
1865575942,
2,
"test edi, edi"
],
[
1865575944,
6,
"je 0x6f326f01"
],
[
1865575950,
1,
"push esi"
],
[
1865575951,
2,
"mov edx, ebx"
],
[
1865575953,
5,
"mov ecx, 0x6f98a5c4"
],
[
1865575958,
5,
"call 0x6f090b00"
],
[
1865575963,
2,
"xor esi, esi"
],
[
1865575965,
2,
"test edi, edi"
],
[
1865575967,
2,
"je 0x6f326e81"
],
[
1865575969,
3,
"push dword ptr [ebp + 0xc]"
],
[
1865575972,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1865575975,
2,
"mov edx, esi"
],
[
1865575977,
5,
"call 0x6f326d70"
],
[
1865575982,
3,
"push dword ptr [ebp + 0xc]"
],
[
1865575985,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1865575988,
2,
"mov edx, esi"
],
[
1865575990,
2,
"mov edi, eax"
],
[
1865575992,
5,
"call 0x6f326bd0"
],
[
1865575997,
2,
"mov ecx, edi"
],
[
1865575999,
3,
"lea edx, [eax - 1]"
],
[
1865576002,
5,
"call 0x6f326ba0"
],
[
1865576007,
2,
"test eax, eax"
],
[
1865576009,
2,
"je 0x6f326e78"
],
[
1865576011,
1,
"push eax"
],
[
1865576012,
5,
"push 0x6f98a5d4"
],
[
1865576017,
6,
"lea eax, [ebp - 0x84]"
],
[
1865576023,
5,
"push 0x80"
],
[
1865576028,
1,
"push eax"
],
[
1865576029,
5,
"call 0x6f1205d4"
],
[
1865576034,
3,
"add esp, 0x10"
],
[
1865576037,
6,
"lea eax, [ebp - 0x84]"
],
[
1865576043,
6,
"push dword ptr [ebp - 0x8c]"
],
[
1865576049,
1,
"push eax"
],
[
1865576050,
1,
"push ebx"
],
[
1865576051,
5,
"call 0x6f12063a"
],
[
1865576056,
1,
"inc esi"
],
[
1865576057,
6,
"cmp esi, dword ptr [ebp - 0x88]"
],
[
1865576063,
2,
"jb 0x6f326e21"
],
[
1865576065,
3,
"mov esi, dword ptr [ebp + 0xc]"
],
[
1865576068,
2,
"mov edx, esi"
],
[
1865576070,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1865576073,
5,
"call 0x6f326cd0"
],
[
1865576078,
2,
"xor edi, edi"
],
[
1865576080,
6,
"mov dword ptr [ebp - 0x88], eax"
],
[
1865576086,
2,
"test eax, eax"
],
[
1865576088,
2,
"je 0x6f326f01"
],
[
1865576090,
6,
"lea ebx, [ebx]"
],
[
1865576096,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1865576099,
2,
"mov edx, edi"
],
[
1865576101,
1,
"push esi"
],
[
1865576102,
5,
"call 0x6f326d10"
],
[
1865576107,
3,
"push dword ptr [ebp + 0xc]"
],
[
1865576110,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1865576113,
2,
"mov edx, edi"
],
[
1865576115,
2,
"mov esi, eax"
],
[
1865576117,
5,
"call 0x6f326c70"
],
[
1865576122,
2,
"mov ecx, esi"
],
[
1865576124,
3,
"lea edx, [eax - 1]"
],
[
1865576127,
5,
"call 0x6f326ba0"
],
[
1865576132,
2,
"test eax, eax"
],
[
1865576134,
2,
"je 0x6f326ef5"
],
[
1865576136,
1,
"push eax"
],
[
1865576137,
5,
"push 0x6f98a5d4"
],
[
1865576142,
6,
"lea eax, [ebp - 0x84]"
],
[
1865576148,
5,
"push 0x80"
],
[
1865576153,
1,
"push eax"
],
[
1865576154,
5,
"call 0x6f1205d4"
],
[
1865576159,
3,
"add esp, 0x10"
],
[
1865576162,
6,
"lea eax, [ebp - 0x84]"
],
[
1865576168,
6,
"push dword ptr [ebp - 0x8c]"
],
[
1865576174,
1,
"push eax"
],
[
1865576175,
1,
"push ebx"
],
[
1865576176,
5,
"call 0x6f12063a"
],
[
1865576181,
3,
"mov esi, dword ptr [ebp + 0xc]"
],
[
1865576184,
1,
"inc edi"
],
[
1865576185,
6,
"cmp edi, dword ptr [ebp - 0x88]"
],
[
1865576191,
2,
"jb 0x6f326ea0"
],
[
1865576193,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1865576196,
1,
"pop edi"
],
[
1865576197,
1,
"pop esi"
],
[
1865576198,
2,
"xor ecx, ebp"
],
[
1865576200,
1,
"pop ebx"
],
[
1865576201,
5,
"call 0x6f771125"
],
[
1865576206,
2,
"mov esp, ebp"
],
[
1865576208,
1,
"pop ebp"
],
[
1865576209,
3,
"ret 8"
]
],
"out_calls": [
[
1865575929,
"0x6f326c30"
],
[
1865575958,
"0x6f090b00"
],
[
1865575977,
"0x6f326d70"
],
[
1865575992,
"0x6f326bd0"
],
[
1865576002,
"0x6f326ba0"
],
[
1865576029,
"0x6f1205d4"
],
[
1865576051,
"0x6f12063a"
],
[
1865576073,
"0x6f326cd0"
],
[
1865576102,
"0x6f326d10"
],
[
1865576117,
"0x6f326c70"
],
[
1865576127,
"0x6f326ba0"
],
[
1865576154,
"0x6f1205d4"
],
[
1865576176,
"0x6f12063a"
],
[
1865576201,
"0x6f771125"
]
],
"vt_calls": []
},
"0x6f326fe0": {
"start": 1865576416,
"end": 1865576467,
"bytes": 51,
"insns": 19,
"boundary": "ret+cc(12)",
"sha": "dfcf99da1ed7f66dfc767fad11fa91c700de80990cc049d0501282aafbd6cac8",
"head8": "568bf2ba34ad986f",
"term": "ret",
"r627_join": true,
"seq": [
[
1865576416,
1,
"push esi"
],
[
1865576417,
2,
"mov esi, edx"
],
[
1865576419,
5,
"mov edx, 0x6f98ad34"
],
[
1865576424,
5,
"call 0x6f327020"
],
[
1865576429,
2,
"test eax, eax"
],
[
1865576431,
2,
"je 0x6f32700c"
],
[
1865576433,
6,
"mov ecx, dword ptr [eax + 0x25c]"
],
[
1865576439,
2,
"test ecx, ecx"
],
[
1865576441,
2,
"je 0x6f32700c"
],
[
1865576443,
6,
"mov eax, dword ptr [eax + 0x260]"
],
[
1865576449,
1,
"dec ecx"
],
[
1865576450,
2,
"cmp ecx, esi"
],
[
1865576452,
3,
"cmovb esi, ecx"
],
[
1865576455,
3,
"mov eax, dword ptr [eax + esi*4]"
],
[
1865576458,
1,
"pop esi"
],
[
1865576459,
1,
"ret"
],
[
1865576460,
5,
"mov eax, 0x6f9882ec"
],
[
1865576465,
1,
"pop esi"
],
[
1865576466,
1,
"ret"
]
],
"out_calls": [
[
1865576424,
"0x6f327020"
]
],
"vt_calls": []
},
"0x6f34ddf0": {
"start": 1865735664,
"end": 1865735766,
"bytes": 102,
"insns": 36,
"boundary": "ret+cc(10)",
"sha": "8c0ccbe2395b0ab929c0f4e81b5327e1e640ee4632d12faada091a3598adb5bc",
"head8": "558bec56ff750c8b",
"term": "ret 0x1c",
"r627_join": true,
"seq": [
[
1865735664,
1,
"push ebp"
],
[
1865735665,
2,
"mov ebp, esp"
],
[
1865735667,
1,
"push esi"
],
[
1865735668,
3,
"push dword ptr [ebp + 0xc]"
],
[
1865735671,
2,
"mov esi, ecx"
],
[
1865735673,
3,
"push dword ptr [ebp + 8]"
],
[
1865735676,
6,
"mov ecx, dword ptr [esi + 0x3c8]"
],
[
1865735682,
5,
"call 0x6f398780"
],
[
1865735687,
2,
"test eax, eax"
],
[
1865735689,
2,
"je 0x6f34de26"
],
[
1865735691,
3,
"push dword ptr [ebp + 0x20]"
],
[
1865735694,
2,
"mov ecx, eax"
],
[
1865735696,
3,
"push dword ptr [ebp + 0x1c]"
],
[
1865735699,
3,
"push dword ptr [ebp + 0x18]"
],
[
1865735702,
3,
"push dword ptr [ebp + 0x14]"
],
[
1865735705,
3,
"push dword ptr [ebp + 0x10]"
],
[
1865735708,
5,
"call 0x6f3b45f0"
],
[
1865735713,
1,
"pop esi"
],
[
1865735714,
1,
"pop ebp"
],
[
1865735715,
3,
"ret 0x1c"
],
[
1865735718,
3,
"push dword ptr [ebp + 0xc]"
],
[
1865735721,
6,
"mov ecx, dword ptr [esi + 0x3c8]"
],
[
1865735727,
3,
"push dword ptr [ebp + 8]"
],
[
1865735730,
5,
"call 0x6f398950"
],
[
1865735735,
2,
"test eax, eax"
],
[
1865735737,
2,
"je 0x6f34de51"
],
[
1865735739,
3,
"push dword ptr [ebp + 0x20]"
],
[
1865735742,
2,
"mov ecx, eax"
],
[
1865735744,
3,
"push dword ptr [ebp + 0x1c]"
],
[
1865735747,
3,
"push dword ptr [ebp + 0x18]"
],
[
1865735750,
3,
"push dword ptr [ebp + 0x14]"
],
[
1865735753,
3,
"push dword ptr [ebp + 0x10]"
],
[
1865735756,
5,
"call 0x6f3b4680"
],
[
1865735761,
1,
"pop esi"
],
[
1865735762,
1,
"pop ebp"
],
[
1865735763,
3,
"ret 0x1c"
]
],
"out_calls": [
[
1865735682,
"0x6f398780"
],
[
1865735708,
"0x6f3b45f0"
],
[
1865735730,
"0x6f398950"
],
[
1865735756,
"0x6f3b4680"
]
],
"vt_calls": []
},
"0x6f34de60": {
"start": 1865735776,
"end": 1865735876,
"bytes": 100,
"insns": 36,
"boundary": "ret+cc(12)",
"sha": "3282bd97b3c5c7286b67e3ce4a65fbe52c674d093b117aab45b02c3263934b10",
"head8": "558bec56ff750c8b",
"term": "ret 0x18",
"r627_join": true,
"seq": [
[
1865735776,
1,
"push ebp"
],
[
1865735777,
2,
"mov ebp, esp"
],
[
1865735779,
1,
"push esi"
],
[
1865735780,
3,
"push dword ptr [ebp + 0xc]"
],
[
1865735783,
2,
"mov esi, ecx"
],
[
1865735785,
3,
"push dword ptr [ebp + 8]"
],
[
1865735788,
6,
"mov ecx, dword ptr [esi + 0x3c8]"
],
[
1865735794,
5,
"call 0x6f398780"
],
[
1865735799,
2,
"test eax, eax"
],
[
1865735801,
2,
"je 0x6f34de95"
],
[
1865735803,
3,
"push dword ptr [ebp + 0x1c]"
],
[
1865735806,
2,
"mov ecx, eax"
],
[
1865735808,
3,
"push dword ptr [ebp + 0x18]"
],
[
1865735811,
3,
"push dword ptr [ebp + 0x14]"
],
[
1865735814,
2,
"push 0"
],
[
1865735816,
3,
"push dword ptr [ebp + 0x10]"
],
[
1865735819,
5,
"call 0x6f3b45f0"
],
[
1865735824,
1,
"pop esi"
],
[
1865735825,
1,
"pop ebp"
],
[
1865735826,
3,
"ret 0x18"
],
[
1865735829,
3,
"push dword ptr [ebp + 0xc]"
],
[
1865735832,
6,
"mov ecx, dword ptr [esi + 0x3c8]"
],
[
1865735838,
3,
"push dword ptr [ebp + 8]"
],
[
1865735841,
5,
"call 0x6f398950"
],
[
1865735846,
2,
"test eax, eax"
],
[
1865735848,
2,
"je 0x6f34debf"
],
[
1865735850,
3,
"push dword ptr [ebp + 0x1c]"
],
[
1865735853,
2,
"mov ecx, eax"
],
[
1865735855,
3,
"push dword ptr [ebp + 0x18]"
],
[
1865735858,
3,
"push dword ptr [ebp + 0x14]"
],
[
1865735861,
2,
"push 0"
],
[
1865735863,
3,
"push dword ptr [ebp + 0x10]"
],
[
1865735866,
5,
"call 0x6f3b4680"
],
[
1865735871,
1,
"pop esi"
],
[
1865735872,
1,
"pop ebp"
],
[
1865735873,
3,
"ret 0x18"
]
],
"out_calls": [
[
1865735794,
"0x6f398780"
],
[
1865735819,
"0x6f3b45f0"
],
[
1865735841,
"0x6f398950"
],
[
1865735866,
"0x6f3b4680"
]
],
"vt_calls": []
},
"0x6f34efc0": {
"start": 1865740224,
"end": 1865740356,
"bytes": 132,
"insns": 49,
"boundary": "ret+cc(12)",
"sha": "585e50f02f4bf007ef1063c776e8667d5fb63390a73678160a2556a05fbb8e21",
"head8": "558bec56578bf9e8",
"term": "ret 4",
"r627_join": true,
"seq": [
[
1865740224,
1,
"push ebp"
],
[
1865740225,
2,
"mov ebp, esp"
],
[
1865740227,
1,
"push esi"
],
[
1865740228,
1,
"push edi"
],
[
1865740229,
2,
"mov edi, ecx"
],
[
1865740231,
5,
"call 0x6f30e9a0"
],
[
1865740236,
2,
"test eax, eax"
],
[
1865740238,
2,
"jne 0x6f34f01b"
],
[
1865740240,
6,
"mov ecx, dword ptr [0x6fbe4238]"
],
[
1865740246,
4,
"movzx eax, word ptr [ecx + 0x28]"
],
[
1865740250,
1,
"push eax"
],
[
1865740251,
5,
"call 0x6f1c3330"
],
[
1865740256,
3,
"mov esi, dword ptr [eax + 0x34]"
],
[
1865740259,
2,
"mov ecx, esi"
],
[
1865740261,
5,
"call 0x6f272610"
],
[
1865740266,
3,
"cmp eax, 1"
],
[
1865740269,
2,
"jne 0x6f34f03e"
],
[
1865740271,
2,
"mov ecx, esi"
],
[
1865740273,
5,
"call 0x6f272380"
],
[
1865740278,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1865740281,
2,
"cmp esi, eax"
],
[
1865740283,
2,
"jne 0x6f34f03e"
],
[
1865740285,
2,
"mov ecx, esi"
],
[
1865740287,
5,
"call 0x6f66e710"
],
[
1865740292,
2,
"test eax, eax"
],
[
1865740294,
2,
"je 0x6f34f03e"
],
[
1865740296,
2,
"push 1"
],
[
1865740298,
2,
"mov ecx, esi"
],
[
1865740300,
5,
"call 0x6f66ea60"
],
[
1865740305,
2,
"test eax, eax"
],
[
1865740307,
2,
"jne 0x6f34f026"
],
[
1865740309,
1,
"pop edi"
],
[
1865740310,
1,
"pop esi"
],
[
1865740311,
1,
"pop ebp"
],
[
1865740312,
3,
"ret 4"
],
[
1865740315,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1865740318,
6,
"cmp eax, dword ptr [edi + 0x3b8]"
],
[
1865740324,
2,
"jne 0x6f34f03e"
],
[
1865740326,
6,
"mov ecx, dword ptr [edi + 0x3c4]"
],
[
1865740332,
2,
"push 2"
],
[
1865740334,
5,
"call 0x6f398dd0"
],
[
1865740339,
2,
"test eax, eax"
],
[
1865740341,
2,
"je 0x6f34f03e"
],
[
1865740343,
2,
"mov ecx, eax"
],
[
1865740345,
5,
"call 0x6f392650"
],
[
1865740350,
1,
"pop edi"
],
[
1865740351,
1,
"pop esi"
],
[
1865740352,
1,
"pop ebp"
],
[
1865740353,
3,
"ret 4"
]
],
"out_calls": [
[
1865740231,
"0x6f30e9a0"
],
[
1865740251,
"0x6f1c3330"
],
[
1865740261,
"0x6f272610"
],
[
1865740273,
"0x6f272380"
],
[
1865740287,
"0x6f66e710"
],
[
1865740300,
"0x6f66ea60"
],
[
1865740334,
"0x6f398dd0"
],
[
1865740345,
"0x6f392650"
]
],
"vt_calls": []
},
"0x6f34f050": {
"start": 1865740368,
"end": 1865740500,
"bytes": 132,
"insns": 49,
"boundary": "ret+cc(12)",
"sha": "f2559bb0eb1447b6601693996ab0067cce97144685e5e6c846e6180dda188c3a",
"head8": "558bec56578bf9e8",
"term": "ret 4",
"r627_join": true,
"seq": [
[
1865740368,
1,
"push ebp"
],
[
1865740369,
2,
"mov ebp, esp"
],
[
1865740371,
1,
"push esi"
],
[
1865740372,
1,
"push edi"
],
[
1865740373,
2,
"mov edi, ecx"
],
[
1865740375,
5,
"call 0x6f30e9a0"
],
[
1865740380,
2,
"test eax, eax"
],
[
1865740382,
2,
"jne 0x6f34f0ab"
],
[
1865740384,
6,
"mov ecx, dword ptr [0x6fbe4238]"
],
[
1865740390,
4,
"movzx eax, word ptr [ecx + 0x28]"
],
[
1865740394,
1,
"push eax"
],
[
1865740395,
5,
"call 0x6f1c3330"
],
[
1865740400,
3,
"mov esi, dword ptr [eax + 0x34]"
],
[
1865740403,
2,
"mov ecx, esi"
],
[
1865740405,
5,
"call 0x6f272610"
],
[
1865740410,
3,
"cmp eax, 1"
],
[
1865740413,
2,
"jne 0x6f34f0ce"
],
[
1865740415,
2,
"mov ecx, esi"
],
[
1865740417,
5,
"call 0x6f272380"
],
[
1865740422,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1865740425,
2,
"cmp esi, eax"
],
[
1865740427,
2,
"jne 0x6f34f0ce"
],
[
1865740429,
2,
"mov ecx, esi"
],
[
1865740431,
5,
"call 0x6f66e710"
],
[
1865740436,
2,
"test eax, eax"
],
[
1865740438,
2,
"je 0x6f34f0ce"
],
[
1865740440,
2,
"push 1"
],
[
1865740442,
2,
"mov ecx, esi"
],
[
1865740444,
5,
"call 0x6f66ea60"
],
[
1865740449,
2,
"test eax, eax"
],
[
1865740451,
2,
"jne 0x6f34f0b6"
],
[
1865740453,
1,
"pop edi"
],
[
1865740454,
1,
"pop esi"
],
[
1865740455,
1,
"pop ebp"
],
[
1865740456,
3,
"ret 4"
],
[
1865740459,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1865740462,
6,
"cmp eax, dword ptr [edi + 0x3b8]"
],
[
1865740468,
2,
"jne 0x6f34f0ce"
],
[
1865740470,
6,
"mov ecx, dword ptr [edi + 0x3c4]"
],
[
1865740476,
2,
"push 2"
],
[
1865740478,
5,
"call 0x6f398dd0"
],
[
1865740483,
2,
"test eax, eax"
],
[
1865740485,
2,
"je 0x6f34f0ce"
],
[
1865740487,
2,
"mov ecx, eax"
],
[
1865740489,
5,
"call 0x6f392680"
],
[
1865740494,
1,
"pop edi"
],
[
1865740495,
1,
"pop esi"
],
[
1865740496,
1,
"pop ebp"
],
[
1865740497,
3,
"ret 4"
]
],
"out_calls": [
[
1865740375,
"0x6f30e9a0"
],
[
1865740395,
"0x6f1c3330"
],
[
1865740405,
"0x6f272610"
],
[
1865740417,
"0x6f272380"
],
[
1865740431,
"0x6f66e710"
],
[
1865740444,
"0x6f66ea60"
],
[
1865740478,
"0x6f398dd0"
],
[
1865740489,
"0x6f392680"
]
],
"vt_calls": []
},
"0x6f355be0": {
"start": 1865767904,
"end": 1865768001,
"bytes": 97,
"insns": 35,
"boundary": "ret+cc(12)",
"sha": "185da7f50a5c6da2d686c3be7dfa613accc620a3f2dc67e1de9b4be998c46c15",
"head8": "558bec5357ff750c",
"term": "ret 0xc",
"r627_join": true,
"seq": [
[
1865767904,
1,
"push ebp"
],
[
1865767905,
2,
"mov ebp, esp"
],
[
1865767907,
1,
"push ebx"
],
[
1865767908,
1,
"push edi"
],
[
1865767909,
3,
"push dword ptr [ebp + 0xc]"
],
[
1865767912,
2,
"mov ebx, ecx"
],
[
1865767914,
3,
"push dword ptr [ebp + 8]"
],
[
1865767917,
6,
"mov ecx, dword ptr [ebx + 0x3c8]"
],
[
1865767923,
5,
"call 0x6f398950"
],
[
1865767928,
2,
"mov edi, eax"
],
[
1865767930,
2,
"test edi, edi"
],
[
1865767932,
2,
"je 0x6f355c3b"
],
[
1865767934,
7,
"cmp dword ptr [edi + 0x5c4], 0"
],
[
1865767941,
1,
"push esi"
],
[
1865767942,
2,
"jne 0x6f355c12"
],
[
1865767944,
4,
"cmp dword ptr [ebp + 0x10], 0"
],
[
1865767948,
2,
"jne 0x6f355c12"
],
[
1865767950,
2,
"xor esi, esi"
],
[
1865767952,
2,
"jmp 0x6f355c17"
],
[
1865767954,
5,
"mov esi, 1"
],
[
1865767959,
3,
"push dword ptr [ebp + 0xc]"
],
[
1865767962,
6,
"mov ecx, dword ptr [ebx + 0x3c8]"
],
[
1865767968,
3,
"push dword ptr [ebp + 8]"
],
[
1865767971,
5,
"call 0x6f398780"
],
[
1865767976,
2,
"test eax, eax"
],
[
1865767978,
2,
"je 0x6f355c34"
],
[
1865767980,
1,
"push esi"
],
[
1865767981,
2,
"mov ecx, eax"
],
[
1865767983,
5,
"call 0x6f3b1d20"
],
[
1865767988,
6,
"mov dword ptr [edi + 0x5c4], esi"
],
[
1865767994,
1,
"pop esi"
],
[
1865767995,
1,
"pop edi"
],
[
1865767996,
1,
"pop ebx"
],
[
1865767997,
1,
"pop ebp"
],
[
1865767998,
3,
"ret 0xc"
]
],
"out_calls": [
[
1865767923,
"0x6f398950"
],
[
1865767971,
"0x6f398780"
],
[
1865767983,
"0x6f3b1d20"
]
],
"vt_calls": []
},
"0x6f3587b0": {
"start": 1865779120,
"end": 1865779175,
"bytes": 55,
"insns": 25,
"boundary": "ret+cc(9)",
"sha": "c62290ea9b2560ccb83cdfeb19059b90815626cdd2dd6bea861438155e3026e2",
"head8": "558bec56578bf28b",
"term": "ret 0x18",
"r627_join": true,
"seq": [
[
1865779120,
1,
"push ebp"
],
[
1865779121,
2,
"mov ebp, esp"
],
[
1865779123,
1,
"push esi"
],
[
1865779124,
1,
"push edi"
],
[
1865779125,
2,
"mov esi, edx"
],
[
1865779127,
2,
"mov edi, ecx"
],
[
1865779129,
2,
"xor edx, edx"
],
[
1865779131,
2,
"xor ecx, ecx"
],
[
1865779133,
5,
"call 0x6f34f3a0"
],
[
1865779138,
2,
"test eax, eax"
],
[
1865779140,
2,
"je 0x6f3587e1"
],
[
1865779142,
3,
"push dword ptr [ebp + 0x1c]"
],
[
1865779145,
2,
"mov ecx, eax"
],
[
1865779147,
3,
"push dword ptr [ebp + 0x18]"
],
[
1865779150,
3,
"push dword ptr [ebp + 0x14]"
],
[
1865779153,
3,
"push dword ptr [ebp + 0x10]"
],
[
1865779156,
3,
"push dword ptr [ebp + 0xc]"
],
[
1865779159,
3,
"push dword ptr [ebp + 8]"
],
[
1865779162,
1,
"push esi"
],
[
1865779163,
1,
"push edi"
],
[
1865779164,
5,
"call 0x6f34dd80"
],
[
1865779169,
1,
"pop edi"
],
[
1865779170,
1,
"pop esi"
],
[
1865779171,
1,
"pop ebp"
],
[
1865779172,
3,
"ret 0x18"
]
],
"out_calls": [
[
1865779133,
"0x6f34f3a0"
],
[
1865779164,
"0x6f34dd80"
]
],
"vt_calls": []
},
"0x6f3648f0": {
"start": 1865828592,
"end": 1865828693,
"bytes": 101,
"insns": 30,
"boundary": "ret+cc(11)",
"sha": "6000483fa5826a86576c51385fff5d0d38b38f905e34608a2183b2f1d2d178d4",
"head8": "558bec83ec18568b",
"term": "ret 8",
"r627_join": true,
"seq": [
[
1865828592,
1,
"push ebp"
],
[
1865828593,
2,
"mov ebp, esp"
],
[
1865828595,
3,
"sub esp, 0x18"
],
[
1865828598,
1,
"push esi"
],
[
1865828599,
2,
"mov esi, ecx"
],
[
1865828601,
3,
"lea eax, [ebp - 0xc]"
],
[
1865828604,
1,
"push eax"
],
[
1865828605,
2,
"mov eax, dword ptr [esi]"
],
[
1865828607,
6,
"call dword ptr [eax + 0xb0]"
],
[
1865828613,
2,
"mov ecx, eax"
],
[
1865828615,
5,
"call 0x6f03b720"
],
[
1865828620,
3,
"mov eax, dword ptr [ebp - 0xc]"
],
[
1865828623,
3,
"mov dword ptr [ebp - 0x18], eax"
],
[
1865828626,
3,
"mov eax, dword ptr [ebp - 8]"
],
[
1865828629,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1865828632,
6,
"mov eax, dword ptr [esi + 0x9c]"
],
[
1865828638,
5,
"movq xmm0, qword ptr [ebp - 0x18]"
],
[
1865828643,
8,
"movq qword ptr [esi + 0x94], xmm0"
],
[
1865828651,
6,
"mov dword ptr [esi + 0x9c], eax"
],
[
1865828657,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1865828660,
6,
"mov ecx, dword ptr [esi + 0x94]"
],
[
1865828666,
2,
"mov dword ptr [eax], ecx"
],
[
1865828668,
6,
"mov ecx, dword ptr [esi + 0x98]"
],
[
1865828674,
3,
"mov dword ptr [eax + 4], ecx"
],
[
1865828677,
6,
"mov ecx, dword ptr [esi + 0x9c]"
],
[
1865828683,
3,
"mov dword ptr [eax + 8], ecx"
],
[
1865828686,
1,
"pop esi"
],
[
1865828687,
2,
"mov esp, ebp"
],
[
1865828689,
1,
"pop ebp"
],
[
1865828690,
3,
"ret 8"
]
],
"out_calls": [
[
1865828615,
"0x6f03b720"
]
],
"vt_calls": [
[
1865828607,
"call dword ptr [eax + 0xb0]"
]
]
},
"0x6f3ada70": {
"start": 1866127984,
"end": 1866128029,
"bytes": 45,
"insns": 11,
"boundary": "jmp+cc(3)",
"sha": "372fdd5ab75732b970dbf6bc9dc179b6698267464c11df43e3d73f55a68474c4",
"head8": "568bf18b8e340100",
"term": "jmp 0x6f3ad8a0",
"r627_join": true,
"seq": [
[
1866127984,
1,
"push esi"
],
[
1866127985,
2,
"mov esi, ecx"
],
[
1866127987,
6,
"mov ecx, dword ptr [esi + 0x134]"
],
[
1866127993,
7,
"cmp dword ptr [ecx + 0x94], 0"
],
[
1866128000,
2,
"je 0x6f3ada91"
],
[
1866128002,
2,
"mov eax, dword ptr [ecx]"
],
[
1866128004,
10,
"mov dword ptr [ecx + 0x90], 0"
],
[
1866128014,
3,
"call dword ptr [eax + 0x64]"
],
[
1866128017,
6,
"mov ecx, dword ptr [esi + 0x134]"
],
[
1866128023,
1,
"pop esi"
],
[
1866128024,
5,
"jmp 0x6f3ad8a0"
]
],
"out_calls": [],
"vt_calls": [
[
1866128014,
"call dword ptr [eax + 0x64]"
]
]
},
"0x6f3af8c0": {
"start": 1866135744,
"end": 1866136301,
"bytes": 557,
"insns": 152,
"boundary": "ret+cc(3)",
"sha": "c57aaeedbd39bc9188243c309550d7583932dabf7226e4d189f5453e3ed90bfd",
"head8": "558bec83ec24a174",
"term": "ret 0xc",
"r627_join": true,
"seq": [
[
1866135744,
1,
"push ebp"
],
[
1866135745,
2,
"mov ebp, esp"
],
[
1866135747,
3,
"sub esp, 0x24"
],
[
1866135750,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866135755,
2,
"xor eax, ebp"
],
[
1866135757,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866135760,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1866135763,
1,
"push esi"
],
[
1866135764,
2,
"mov esi, ecx"
],
[
1866135766,
3,
"cmp eax, 6"
],
[
1866135769,
6,
"ja 0x6f3afa5b"
],
[
1866135775,
7,
"jmp dword ptr [eax*4 + 0x6f3afa6c]"
],
[
1866135782,
6,
"mov ecx, dword ptr [esi + 0x12c]"
],
[
1866135788,
5,
"call 0x6f0bfa70"
],
[
1866135793,
6,
"mov ecx, dword ptr [esi + 0x138]"
],
[
1866135799,
5,
"call 0x6f0bf8d0"
],
[
1866135804,
6,
"mov ecx, dword ptr [esi + 0x130]"
],
[
1866135810,
5,
"call 0x6f0bf8d0"
],
[
1866135815,
6,
"mov ecx, dword ptr [esi + 0x144]"
],
[
1866135821,
10,
"mov dword ptr [ecx + 0x90], 0"
],
[
1866135831,
2,
"mov eax, dword ptr [ecx]"
],
[
1866135833,
3,
"call dword ptr [eax + 0x64]"
],
[
1866135836,
1,
"pop esi"
],
[
1866135837,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866135840,
2,
"xor ecx, ebp"
],
[
1866135842,
5,
"call 0x6f771125"
],
[
1866135847,
2,
"mov esp, ebp"
],
[
1866135849,
1,
"pop ebp"
],
[
1866135850,
3,
"ret 4"
],
[
1866135853,
6,
"mov ecx, dword ptr [esi + 0x12c]"
],
[
1866135859,
5,
"call 0x6f0bf8d0"
],
[
1866135864,
6,
"mov ecx, dword ptr [esi + 0x138]"
],
[
1866135870,
5,
"call 0x6f0bfa70"
],
[
1866135875,
2,
"jmp 0x6f3af907"
],
[
1866135877,
3,
"cmp eax, 2"
],
[
1866135880,
2,
"je 0x6f3af955"
],
[
1866135882,
6,
"mov ecx, dword ptr [esi + 0x138]"
],
[
1866135888,
5,
"call 0x6f0bfa70"
],
[
1866135893,
6,
"mov ecx, dword ptr [esi + 0x130]"
],
[
1866135899,
5,
"call 0x6f0bfa70"
],
[
1866135904,
2,
"push 0x20"
],
[
1866135906,
3,
"lea edx, [ebp - 0x24]"
],
[
1866135909,
5,
"mov ecx, 0x6f991a6c"
],
[
1866135914,
5,
"call 0x6f090b00"
],
[
1866135919,
6,
"mov ecx, dword ptr [esi + 0x130]"
],
[
1866135925,
3,
"lea eax, [ebp - 0x24]"
],
[
1866135928,
1,
"push eax"
],
[
1866135929,
5,
"call 0x6f0c1020"
],
[
1866135934,
6,
"mov ecx, dword ptr [esi + 0x12c]"
],
[
1866135940,
5,
"jmp 0x6f3af902"
],
[
1866135945,
6,
"mov ecx, dword ptr [esi + 0x138]"
],
[
1866135951,
5,
"call 0x6f0bf8d0"
],
[
1866135956,
6,
"mov ecx, dword ptr [esi + 0x130]"
],
[
1866135962,
5,
"call 0x6f0bfa70"
],
[
1866135967,
2,
"push 0x20"
],
[
1866135969,
3,
"lea edx, [ebp - 0x24]"
],
[
1866135972,
5,
"mov ecx, 0x6f991a78"
],
[
1866135977,
5,
"call 0x6f090b00"
],
[
1866135982,
6,
"mov ecx, dword ptr [esi + 0x130]"
],
[
1866135988,
3,
"lea eax, [ebp - 0x24]"
],
[
1866135991,
1,
"push eax"
],
[
1866135992,
5,
"call 0x6f0c1020"
],
[
1866135997,
6,
"mov ecx, dword ptr [esi + 0x12c]"
],
[
1866136003,
5,
"jmp 0x6f3af902"
],
[
1866136008,
6,
"mov ecx, dword ptr [esi + 0x138]"
],
[
1866136014,
5,
"call 0x6f0bfa70"
],
[
1866136019,
6,
"mov ecx, dword ptr [esi + 0x130]"
],
[
1866136025,
5,
"call 0x6f0bfa70"
],
[
1866136030,
2,
"push 0x20"
],
[
1866136032,
3,
"lea edx, [ebp - 0x24]"
],
[
1866136035,
5,
"mov ecx, 0x6f991a84"
],
[
1866136040,
5,
"call 0x6f090b00"
],
[
1866136045,
6,
"mov ecx, dword ptr [esi + 0x130]"
],
[
1866136051,
3,
"lea eax, [ebp - 0x24]"
],
[
1866136054,
1,
"push eax"
],
[
1866136055,
5,
"call 0x6f0c1020"
],
[
1866136060,
6,
"mov ecx, dword ptr [esi + 0x12c]"
],
[
1866136066,
5,
"jmp 0x6f3af902"
],
[
1866136071,
6,
"mov ecx, dword ptr [esi + 0x138]"
],
[
1866136077,
5,
"call 0x6f0bf8d0"
],
[
1866136082,
6,
"mov ecx, dword ptr [esi + 0x144]"
],
[
1866136088,
2,
"mov eax, dword ptr [ecx]"
],
[
1866136090,
10,
"mov dword ptr [ecx + 0x90], 1"
],
[
1866136100,
3,
"call dword ptr [eax + 0x68]"
],
[
1866136103,
6,
"mov ecx, dword ptr [esi + 0x130]"
],
[
1866136109,
5,
"call 0x6f0bfa70"
],
[
1866136114,
2,
"push 0x20"
],
[
1866136116,
3,
"lea edx, [ebp - 0x24]"
],
[
1866136119,
5,
"mov ecx, 0x6f991a90"
],
[
1866136124,
5,
"call 0x6f090b00"
],
[
1866136129,
6,
"mov ecx, dword ptr [esi + 0x130]"
],
[
1866136135,
3,
"lea eax, [ebp - 0x24]"
],
[
1866136138,
1,
"push eax"
],
[
1866136139,
5,
"call 0x6f0c1020"
],
[
1866136144,
6,
"mov ecx, dword ptr [esi + 0x12c]"
],
[
1866136150,
5,
"call 0x6f0bf8d0"
],
[
1866136155,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866136158,
2,
"xor ecx, ebp"
],
[
1866136160,
1,
"pop esi"
],
[
1866136161,
5,
"call 0x6f771125"
],
[
1866136166,
2,
"mov esp, ebp"
],
[
1866136168,
1,
"pop ebp"
],
[
1866136169,
3,
"ret 4"
],
[
1866136172,
2,
"out 0xf8, al"
],
[
1866136174,
3,
"cmp ch, byte ptr [edi + 0x45]"
],
[
1866136177,
1,
"stc"
],
[
1866136178,
3,
"cmp ch, byte ptr [edi + 0x45]"
],
[
1866136181,
1,
"stc"
],
[
1866136182,
3,
"cmp ch, byte ptr [edi + 7]"
],
[
1866136185,
1,
"cli"
],
[
1866136186,
3,
"cmp ch, byte ptr [edi - 0x77]"
],
[
1866136189,
1,
"stc"
],
[
1866136190,
3,
"cmp ch, byte ptr [edi - 0x38]"
],
[
1866136193,
1,
"stc"
],
[
1866136194,
3,
"cmp ch, byte ptr [edi + 0x2d]"
],
[
1866136197,
1,
"stc"
],
[
1866136198,
3,
"cmp ch, byte ptr [edi - 0x34]"
],
[
1866136201,
1,
"int3"
],
[
1866136202,
1,
"int3"
],
[
1866136203,
1,
"int3"
],
[
1866136204,
1,
"int3"
],
[
1866136205,
1,
"int3"
],
[
1866136206,
1,
"int3"
],
[
1866136207,
1,
"int3"
],
[
1866136208,
1,
"push ebp"
],
[
1866136209,
2,
"mov ebp, esp"
],
[
1866136211,
3,
"push dword ptr [ebp + 0xc]"
],
[
1866136214,
3,
"push dword ptr [ebp + 8]"
],
[
1866136217,
5,
"call 0x6f398950"
],
[
1866136222,
2,
"mov ecx, eax"
],
[
1866136224,
2,
"test ecx, ecx"
],
[
1866136226,
2,
"je 0x6f3afae9"
],
[
1866136228,
6,
"mov eax, dword ptr [ecx + 0x6d0]"
],
[
1866136234,
3,
"sub eax, 0"
],
[
1866136237,
2,
"je 0x6f3afad0"
],
[
1866136239,
1,
"dec eax"
],
[
1866136240,
2,
"jne 0x6f3afae9"
],
[
1866136242,
4,
"cmp dword ptr [ebp + 0x10], -1"
],
[
1866136246,
2,
"jne 0x6f3afae9"
],
[
1866136248,
10,
"mov dword ptr [ecx + 0x6cc], 0xffffffff"
],
[
1866136258,
10,
"mov dword ptr [ecx + 0x6d0], 2"
],
[
1866136268,
1,
"pop ebp"
],
[
1866136269,
3,
"ret 0xc"
],
[
1866136272,
3,
"mov eax, dword ptr [ebp + 0x10]"
],
[
1866136275,
6,
"mov dword ptr [ecx + 0x6cc], eax"
],
[
1866136281,
2,
"xor eax, eax"
],
[
1866136283,
4,
"cmp dword ptr [ebp + 0x10], -1"
],
[
1866136287,
3,
"sete al"
],
[
1866136290,
1,
"inc eax"
],
[
1866136291,
6,
"mov dword ptr [ecx + 0x6d0], eax"
],
[
1866136297,
1,
"pop ebp"
],
[
1866136298,
3,
"ret 0xc"
]
],
"out_calls": [
[
1866135788,
"0x6f0bfa70"
],
[
1866135799,
"0x6f0bf8d0"
],
[
1866135810,
"0x6f0bf8d0"
],
[
1866135842,
"0x6f771125"
],
[
1866135859,
"0x6f0bf8d0"
],
[
1866135870,
"0x6f0bfa70"
],
[
1866135888,
"0x6f0bfa70"
],
[
1866135899,
"0x6f0bfa70"
],
[
1866135914,
"0x6f090b00"
],
[
1866135929,
"0x6f0c1020"
],
[
1866135951,
"0x6f0bf8d0"
],
[
1866135962,
"0x6f0bfa70"
],
[
1866135977,
"0x6f090b00"
],
[
1866135992,
"0x6f0c1020"
],
[
1866136014,
"0x6f0bfa70"
],
[
1866136025,
"0x6f0bfa70"
],
[
1866136040,
"0x6f090b00"
],
[
1866136055,
"0x6f0c1020"
],
[
1866136077,
"0x6f0bf8d0"
],
[
1866136109,
"0x6f0bfa70"
],
[
1866136124,
"0x6f090b00"
],
[
1866136139,
"0x6f0c1020"
],
[
1866136150,
"0x6f0bf8d0"
],
[
1866136161,
"0x6f771125"
],
[
1866136217,
"0x6f398950"
]
],
"vt_calls": [
[
1866135833,
"call dword ptr [eax + 0x64]"
],
[
1866136100,
"call dword ptr [eax + 0x68]"
]
]
},
"0x6f3d8320": {
"start": 1866302240,
"end": 1866302331,
"bytes": 91,
"insns": 36,
"boundary": "ret+cc(5)",
"sha": "558613c76072cc7370183ccb482655bb92e1822e4518940fd241ed992be6fce0",
"head8": "558bec535657ff75",
"term": "ret 0x10",
"r627_join": true,
"seq": [
[
1866302240,
1,
"push ebp"
],
[
1866302241,
2,
"mov ebp, esp"
],
[
1866302243,
1,
"push ebx"
],
[
1866302244,
1,
"push esi"
],
[
1866302245,
1,
"push edi"
],
[
1866302246,
3,
"push dword ptr [ebp + 8]"
],
[
1866302249,
2,
"mov ebx, ecx"
],
[
1866302251,
5,
"call 0x6f3efa80"
],
[
1866302256,
2,
"mov esi, dword ptr [ebx]"
],
[
1866302258,
2,
"mov edi, eax"
],
[
1866302260,
5,
"mov eax, 3"
],
[
1866302265,
6,
"lea edx, [edi - 0xd0007]"
],
[
1866302271,
2,
"cmp eax, edx"
],
[
1866302273,
2,
"sbb ecx, ecx"
],
[
1866302275,
1,
"push ecx"
],
[
1866302276,
2,
"mov ecx, ebx"
],
[
1866302278,
6,
"call dword ptr [esi + 0xa0]"
],
[
1866302284,
1,
"push eax"
],
[
1866302285,
2,
"mov eax, dword ptr [ebx]"
],
[
1866302287,
2,
"mov ecx, ebx"
],
[
1866302289,
6,
"call dword ptr [eax + 0xa0]"
],
[
1866302295,
1,
"push eax"
],
[
1866302296,
2,
"push 0"
],
[
1866302298,
3,
"push dword ptr [ebp + 0x14]"
],
[
1866302301,
2,
"mov ecx, ebx"
],
[
1866302303,
3,
"push dword ptr [ebp + 0x10]"
],
[
1866302306,
2,
"push 0"
],
[
1866302308,
6,
"push dword ptr [0x6fa4a5d8]"
],
[
1866302314,
3,
"push dword ptr [ebp + 0xc]"
],
[
1866302317,
1,
"push edi"
],
[
1866302318,
6,
"call dword ptr [esi + 0x294]"
],
[
1866302324,
1,
"pop edi"
],
[
1866302325,
1,
"pop esi"
],
[
1866302326,
1,
"pop ebx"
],
[
1866302327,
1,
"pop ebp"
],
[
1866302328,
3,
"ret 0x10"
]
],
"out_calls": [
[
1866302251,
"0x6f3efa80"
]
],
"vt_calls": [
[
1866302278,
"call dword ptr [esi + 0xa0]"
],
[
1866302289,
"call dword ptr [eax + 0xa0]"
],
[
1866302318,
"call dword ptr [esi + 0x294]"
]
]
},
"0x6f3ef9c0": {
"start": 1866398144,
"end": 1866398308,
"bytes": 164,
"insns": 54,
"boundary": "decode-fail",
"sha": "a1685b3e172b4a19864eff181ef402236c2a23618f9cc3590053df3fa0fbc88f",
"head8": "558bec8b4d0833c0",
"term": "outsd dx, dword ptr ds:[esi]",
"r627_join": true,
"seq": [
[
1866398144,
1,
"push ebp"
],
[
1866398145,
2,
"mov ebp, esp"
],
[
1866398147,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866398150,
2,
"xor eax, eax"
],
[
1866398152,
6,
"cmp ecx, 0xd001a"
],
[
1866398158,
2,
"ja 0x6f3efa11"
],
[
1866398160,
2,
"je 0x6f3efa08"
],
[
1866398162,
6,
"add ecx, 0xfff2fff9"
],
[
1866398168,
3,
"cmp ecx, 3"
],
[
1866398171,
2,
"ja 0x6f3efa56"
],
[
1866398173,
7,
"jmp dword ptr [ecx*4 + 0x6f3efa5c]"
],
[
1866398180,
5,
"mov eax, 0x6f988108"
],
[
1866398185,
1,
"pop ebp"
],
[
1866398186,
3,
"ret 4"
],
[
1866398189,
5,
"mov eax, 0x6f988114"
],
[
1866398194,
1,
"pop ebp"
],
[
1866398195,
3,
"ret 4"
],
[
1866398198,
5,
"mov eax, 0x6f988124"
],
[
1866398203,
1,
"pop ebp"
],
[
1866398204,
3,
"ret 4"
],
[
1866398207,
5,
"mov eax, 0x6f988134"
],
[
1866398212,
1,
"pop ebp"
],
[
1866398213,
3,
"ret 4"
],
[
1866398216,
5,
"mov eax, 0x6f9880ac"
],
[
1866398221,
1,
"pop ebp"
],
[
1866398222,
3,
"ret 4"
],
[
1866398225,
6,
"cmp ecx, 0xd01f3"
],
[
1866398231,
2,
"ja 0x6f3efa56"
],
[
1866398233,
2,
"je 0x6f3efa51"
],
[
1866398235,
6,
"add ecx, 0xfff2ffe5"
],
[
1866398241,
3,
"cmp ecx, 3"
],
[
1866398244,
2,
"ja 0x6f3efa56"
],
[
1866398246,
7,
"jmp dword ptr [ecx*4 + 0x6f3efa6c]"
],
[
1866398253,
5,
"mov eax, 0x6f9880b8"
],
[
1866398258,
1,
"pop ebp"
],
[
1866398259,
3,
"ret 4"
],
[
1866398262,
5,
"mov eax, 0x6f9880c8"
],
[
1866398267,
1,
"pop ebp"
],
[
1866398268,
3,
"ret 4"
],
[
1866398271,
5,
"mov eax, 0x6f9880d4"
],
[
1866398276,
1,
"pop ebp"
],
[
1866398277,
3,
"ret 4"
],
[
1866398280,
5,
"mov eax, 0x6f9880e8"
],
[
1866398285,
1,
"pop ebp"
],
[
1866398286,
3,
"ret 4"
],
[
1866398289,
5,
"mov eax, 0x6f9880f8"
],
[
1866398294,
1,
"pop ebp"
],
[
1866398295,
3,
"ret 4"
],
[
1866398298,
2,
"mov edi, edi"
],
[
1866398300,
2,
"in al, 0xf9"
],
[
1866398302,
2,
"outsd dx, dword ptr ds:[esi]"
],
[
1866398304,
1,
"in eax, dx"
],
[
1866398305,
1,
"stc"
],
[
1866398306,
2,
"outsd dx, dword ptr ds:[esi]"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f3efa80": {
"start": 1866398336,
"end": 1866398460,
"bytes": 124,
"insns": 48,
"boundary": "decode-fail",
"sha": "35c68fa147782dc5f545b4cc7a079bd27ac82c14d63e88831c74696071e1cde6",
"head8": "558bec568b750881",
"term": "outsd dx, dword ptr ds:[esi]",
"r627_join": true,
"seq": [
[
1866398336,
1,
"push ebp"
],
[
1866398337,
2,
"mov ebp, esp"
],
[
1866398339,
1,
"push esi"
],
[
1866398340,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1866398343,
6,
"cmp esi, 0xd001a"
],
[
1866398349,
2,
"jne 0x6f3efaec"
],
[
1866398351,
3,
"mov eax, dword ptr [ecx + 0x30]"
],
[
1866398354,
2,
"test eax, eax"
],
[
1866398356,
2,
"jne 0x6f3efa9b"
],
[
1866398358,
5,
"call 0x6f038ae0"
],
[
1866398363,
3,
"mov ecx, dword ptr [eax + 0x30]"
],
[
1866398366,
5,
"call 0x6f668e40"
],
[
1866398371,
1,
"dec eax"
],
[
1866398372,
3,
"cmp eax, 0xa"
],
[
1866398375,
2,
"ja 0x6f3efaec"
],
[
1866398377,
7,
"movzx eax, byte ptr [eax + 0x6f3efb0c]"
],
[
1866398384,
7,
"jmp dword ptr [eax*4 + 0x6f3efaf4]"
],
[
1866398391,
5,
"mov esi, 0xd001b"
],
[
1866398396,
2,
"mov eax, esi"
],
[
1866398398,
1,
"pop esi"
],
[
1866398399,
1,
"pop ebp"
],
[
1866398400,
3,
"ret 4"
],
[
1866398403,
5,
"mov esi, 0xd001c"
],
[
1866398408,
2,
"mov eax, esi"
],
[
1866398410,
1,
"pop esi"
],
[
1866398411,
1,
"pop ebp"
],
[
1866398412,
3,
"ret 4"
],
[
1866398415,
5,
"mov esi, 0xd001d"
],
[
1866398420,
2,
"mov eax, esi"
],
[
1866398422,
1,
"pop esi"
],
[
1866398423,
1,
"pop ebp"
],
[
1866398424,
3,
"ret 4"
],
[
1866398427,
5,
"mov esi, 0xd001e"
],
[
1866398432,
2,
"mov eax, esi"
],
[
1866398434,
1,
"pop esi"
],
[
1866398435,
1,
"pop ebp"
],
[
1866398436,
3,
"ret 4"
],
[
1866398439,
5,
"mov esi, 0xd01f3"
],
[
1866398444,
2,
"mov eax, esi"
],
[
1866398446,
1,
"pop esi"
],
[
1866398447,
1,
"pop ebp"
],
[
1866398448,
3,
"ret 4"
],
[
1866398451,
1,
"nop"
],
[
1866398452,
2,
"mov bh, 0xfa"
],
[
1866398454,
2,
"outsd dx, dword ptr ds:[esi]"
],
[
1866398456,
1,
"ret"
],
[
1866398457,
1,
"cli"
],
[
1866398458,
2,
"outsd dx, dword ptr ds:[esi]"
]
],
"out_calls": [
[
1866398358,
"0x6f038ae0"
],
[
1866398366,
"0x6f668e40"
]
],
"vt_calls": []
},
"0x6f3fb060": {
"start": 1866444896,
"end": 1866445199,
"bytes": 303,
"insns": 92,
"boundary": "ret+cc(1)",
"sha": "da6f0d0d31c167f55831c4d0f1ad8fad82d92011293ae720350b6d618104db15",
"head8": "558bec83ec18566a",
"term": "ret",
"r627_join": true,
"seq": [
[
1866444896,
1,
"push ebp"
],
[
1866444897,
2,
"mov ebp, esp"
],
[
1866444899,
3,
"sub esp, 0x18"
],
[
1866444902,
1,
"push esi"
],
[
1866444903,
2,
"push 0"
],
[
1866444905,
2,
"mov esi, ecx"
],
[
1866444907,
5,
"mov edx, 0x6f951b14"
],
[
1866444912,
5,
"push 0x6f99cdc0"
],
[
1866444917,
3,
"lea ecx, [ebp - 4]"
],
[
1866444920,
5,
"call 0x6f02a4b0"
],
[
1866444925,
2,
"push 0"
],
[
1866444927,
5,
"push 0x6f99cdd4"
],
[
1866444932,
5,
"mov edx, 0x6f951b14"
],
[
1866444937,
3,
"lea ecx, [ebp - 0xc]"
],
[
1866444940,
5,
"call 0x6f02a4b0"
],
[
1866444945,
2,
"mov ecx, esi"
],
[
1866444947,
5,
"call 0x6f667a20"
],
[
1866444952,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866444955,
3,
"lea edx, [eax - 1]"
],
[
1866444958,
5,
"call 0x6f053b90"
],
[
1866444963,
1,
"push eax"
],
[
1866444964,
3,
"lea edx, [ebp - 0xc]"
],
[
1866444967,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866444970,
5,
"call 0x6f0527e0"
],
[
1866444975,
1,
"push eax"
],
[
1866444976,
3,
"lea edx, [ebp - 4]"
],
[
1866444979,
3,
"lea ecx, [ebp - 0x18]"
],
[
1866444982,
5,
"call 0x6f0529d0"
],
[
1866444987,
2,
"push 0"
],
[
1866444989,
5,
"push 0x6f99ce18"
],
[
1866444994,
5,
"mov edx, 0x6f951b14"
],
[
1866444999,
3,
"lea ecx, [ebp - 0xc]"
],
[
1866445002,
2,
"mov eax, dword ptr [eax]"
],
[
1866445004,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866445007,
5,
"call 0x6f02a4b0"
],
[
1866445012,
5,
"movss xmm0, dword ptr [ebp - 0xc]"
],
[
1866445017,
4,
"comiss xmm0, dword ptr [ebp - 4]"
],
[
1866445021,
2,
"jbe 0x6f3fb0ea"
],
[
1866445023,
3,
"mov eax, dword ptr [ebp - 4]"
],
[
1866445026,
3,
"mov dword ptr [ebp - 0xc], eax"
],
[
1866445029,
3,
"lea eax, [ebp - 0xc]"
],
[
1866445032,
2,
"jmp 0x6f3fb101"
],
[
1866445034,
2,
"push 0"
],
[
1866445036,
5,
"push 0x6f99ce18"
],
[
1866445041,
5,
"mov edx, 0x6f951b14"
],
[
1866445046,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866445049,
5,
"call 0x6f02a4b0"
],
[
1866445054,
3,
"lea eax, [ebp - 0x10]"
],
[
1866445057,
2,
"mov eax, dword ptr [eax]"
],
[
1866445059,
3,
"mov ecx, dword ptr [esi + 0x30]"
],
[
1866445062,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866445065,
3,
"lea eax, [ebp - 4]"
],
[
1866445068,
5,
"push 0x6fb593ec"
],
[
1866445073,
1,
"push eax"
],
[
1866445074,
5,
"call 0x6f669fc0"
],
[
1866445079,
2,
"mov edx, eax"
],
[
1866445081,
3,
"lea ecx, [ebp - 0x18]"
],
[
1866445084,
5,
"call 0x6f053b90"
],
[
1866445089,
2,
"mov edx, eax"
],
[
1866445091,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866445094,
5,
"call 0x6f0527e0"
],
[
1866445099,
2,
"mov edx, eax"
],
[
1866445101,
3,
"lea ecx, [ebp - 8]"
],
[
1866445104,
5,
"call 0x6f0529d0"
],
[
1866445109,
5,
"push 0x6fbb81e8"
],
[
1866445114,
5,
"push 0x6fbb81e8"
],
[
1866445119,
3,
"lea edx, [ebp - 8]"
],
[
1866445122,
3,
"lea ecx, [ebp - 0x18]"
],
[
1866445125,
5,
"call 0x6f052af0"
],
[
1866445130,
2,
"mov ecx, eax"
],
[
1866445132,
5,
"call 0x6f052f30"
],
[
1866445137,
2,
"mov edx, eax"
],
[
1866445139,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866445142,
5,
"call 0x6f053b90"
],
[
1866445147,
2,
"mov edx, eax"
],
[
1866445149,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866445152,
5,
"call 0x6f0527e0"
],
[
1866445157,
3,
"lea ecx, [ebp - 8]"
],
[
1866445160,
2,
"mov eax, dword ptr [eax]"
],
[
1866445162,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1866445165,
5,
"call 0x6f052f30"
],
[
1866445170,
2,
"push 0"
],
[
1866445172,
5,
"mov edx, 0x6f99cc78"
],
[
1866445177,
5,
"mov ecx, 0x6f951b14"
],
[
1866445182,
2,
"mov esi, eax"
],
[
1866445184,
5,
"call 0x6f02a380"
],
[
1866445189,
2,
"cmp esi, eax"
],
[
1866445191,
3,
"cmovb eax, esi"
],
[
1866445194,
1,
"pop esi"
],
[
1866445195,
2,
"mov esp, ebp"
],
[
1866445197,
1,
"pop ebp"
],
[
1866445198,
1,
"ret"
]
],
"out_calls": [
[
1866444920,
"0x6f02a4b0"
],
[
1866444940,
"0x6f02a4b0"
],
[
1866444947,
"0x6f667a20"
],
[
1866444958,
"0x6f053b90"
],
[
1866444970,
"0x6f0527e0"
],
[
1866444982,
"0x6f0529d0"
],
[
1866445007,
"0x6f02a4b0"
],
[
1866445049,
"0x6f02a4b0"
],
[
1866445074,
"0x6f669fc0"
],
[
1866445084,
"0x6f053b90"
],
[
1866445094,
"0x6f0527e0"
],
[
1866445104,
"0x6f0529d0"
],
[
1866445125,
"0x6f052af0"
],
[
1866445132,
"0x6f052f30"
],
[
1866445142,
"0x6f053b90"
],
[
1866445152,
"0x6f0527e0"
],
[
1866445165,
"0x6f052f30"
],
[
1866445184,
"0x6f02a380"
]
],
"vt_calls": []
},
"0x6f404740": {
"start": 1866483520,
"end": 1866483823,
"bytes": 303,
"insns": 92,
"boundary": "ret+cc(1)",
"sha": "54b0ef7535a0d18554ed1d701ed64cd01b360711aaa427c52972f6865244b25e",
"head8": "558bec83ec18566a",
"term": "ret",
"r627_join": true,
"seq": [
[
1866483520,
1,
"push ebp"
],
[
1866483521,
2,
"mov ebp, esp"
],
[
1866483523,
3,
"sub esp, 0x18"
],
[
1866483526,
1,
"push esi"
],
[
1866483527,
2,
"push 0"
],
[
1866483529,
2,
"mov esi, ecx"
],
[
1866483531,
5,
"mov edx, 0x6f951b14"
],
[
1866483536,
5,
"push 0x6f99cde8"
],
[
1866483541,
3,
"lea ecx, [ebp - 4]"
],
[
1866483544,
5,
"call 0x6f02a4b0"
],
[
1866483549,
2,
"push 0"
],
[
1866483551,
5,
"push 0x6f99ce00"
],
[
1866483556,
5,
"mov edx, 0x6f951b14"
],
[
1866483561,
3,
"lea ecx, [ebp - 0xc]"
],
[
1866483564,
5,
"call 0x6f02a4b0"
],
[
1866483569,
2,
"mov ecx, esi"
],
[
1866483571,
5,
"call 0x6f667a20"
],
[
1866483576,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866483579,
3,
"lea edx, [eax - 1]"
],
[
1866483582,
5,
"call 0x6f053b90"
],
[
1866483587,
1,
"push eax"
],
[
1866483588,
3,
"lea edx, [ebp - 0xc]"
],
[
1866483591,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866483594,
5,
"call 0x6f0527e0"
],
[
1866483599,
1,
"push eax"
],
[
1866483600,
3,
"lea edx, [ebp - 4]"
],
[
1866483603,
3,
"lea ecx, [ebp - 0x18]"
],
[
1866483606,
5,
"call 0x6f0529d0"
],
[
1866483611,
2,
"push 0"
],
[
1866483613,
5,
"push 0x6f99ce18"
],
[
1866483618,
5,
"mov edx, 0x6f951b14"
],
[
1866483623,
3,
"lea ecx, [ebp - 0xc]"
],
[
1866483626,
2,
"mov eax, dword ptr [eax]"
],
[
1866483628,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866483631,
5,
"call 0x6f02a4b0"
],
[
1866483636,
5,
"movss xmm0, dword ptr [ebp - 0xc]"
],
[
1866483641,
4,
"comiss xmm0, dword ptr [ebp - 4]"
],
[
1866483645,
2,
"jbe 0x6f4047ca"
],
[
1866483647,
3,
"mov eax, dword ptr [ebp - 4]"
],
[
1866483650,
3,
"mov dword ptr [ebp - 0xc], eax"
],
[
1866483653,
3,
"lea eax, [ebp - 0xc]"
],
[
1866483656,
2,
"jmp 0x6f4047e1"
],
[
1866483658,
2,
"push 0"
],
[
1866483660,
5,
"push 0x6f99ce18"
],
[
1866483665,
5,
"mov edx, 0x6f951b14"
],
[
1866483670,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866483673,
5,
"call 0x6f02a4b0"
],
[
1866483678,
3,
"lea eax, [ebp - 0x10]"
],
[
1866483681,
2,
"mov eax, dword ptr [eax]"
],
[
1866483683,
3,
"mov ecx, dword ptr [esi + 0x30]"
],
[
1866483686,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866483689,
3,
"lea eax, [ebp - 4]"
],
[
1866483692,
5,
"push 0x6fb593ec"
],
[
1866483697,
1,
"push eax"
],
[
1866483698,
5,
"call 0x6f671320"
],
[
1866483703,
2,
"mov edx, eax"
],
[
1866483705,
3,
"lea ecx, [ebp - 0x18]"
],
[
1866483708,
5,
"call 0x6f053b90"
],
[
1866483713,
2,
"mov edx, eax"
],
[
1866483715,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866483718,
5,
"call 0x6f0527e0"
],
[
1866483723,
2,
"mov edx, eax"
],
[
1866483725,
3,
"lea ecx, [ebp - 8]"
],
[
1866483728,
5,
"call 0x6f0529d0"
],
[
1866483733,
5,
"push 0x6fbb81e8"
],
[
1866483738,
5,
"push 0x6fbb81e8"
],
[
1866483743,
3,
"lea edx, [ebp - 8]"
],
[
1866483746,
3,
"lea ecx, [ebp - 0x18]"
],
[
1866483749,
5,
"call 0x6f052af0"
],
[
1866483754,
2,
"mov ecx, eax"
],
[
1866483756,
5,
"call 0x6f052f30"
],
[
1866483761,
2,
"mov edx, eax"
],
[
1866483763,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866483766,
5,
"call 0x6f053b90"
],
[
1866483771,
2,
"mov edx, eax"
],
[
1866483773,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866483776,
5,
"call 0x6f0527e0"
],
[
1866483781,
3,
"lea ecx, [ebp - 8]"
],
[
1866483784,
2,
"mov eax, dword ptr [eax]"
],
[
1866483786,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1866483789,
5,
"call 0x6f052f30"
],
[
1866483794,
2,
"push 0"
],
[
1866483796,
5,
"mov edx, 0x6f99cc90"
],
[
1866483801,
5,
"mov ecx, 0x6f951b14"
],
[
1866483806,
2,
"mov esi, eax"
],
[
1866483808,
5,
"call 0x6f02a380"
],
[
1866483813,
2,
"cmp esi, eax"
],
[
1866483815,
3,
"cmovb eax, esi"
],
[
1866483818,
1,
"pop esi"
],
[
1866483819,
2,
"mov esp, ebp"
],
[
1866483821,
1,
"pop ebp"
],
[
1866483822,
1,
"ret"
]
],
"out_calls": [
[
1866483544,
"0x6f02a4b0"
],
[
1866483564,
"0x6f02a4b0"
],
[
1866483571,
"0x6f667a20"
],
[
1866483582,
"0x6f053b90"
],
[
1866483594,
"0x6f0527e0"
],
[
1866483606,
"0x6f0529d0"
],
[
1866483631,
"0x6f02a4b0"
],
[
1866483673,
"0x6f02a4b0"
],
[
1866483698,
"0x6f671320"
],
[
1866483708,
"0x6f053b90"
],
[
1866483718,
"0x6f0527e0"
],
[
1866483728,
"0x6f0529d0"
],
[
1866483749,
"0x6f052af0"
],
[
1866483756,
"0x6f052f30"
],
[
1866483766,
"0x6f053b90"
],
[
1866483776,
"0x6f0527e0"
],
[
1866483789,
"0x6f052f30"
],
[
1866483808,
"0x6f02a380"
]
],
"vt_calls": []
},
"0x6f40f5f0": {
"start": 1866528240,
"end": 1866528531,
"bytes": 291,
"insns": 89,
"boundary": "ret+cc(12)",
"sha": "be6627e1645b477100bee4ab03970f48c76b838ca9d17f968d61cea100713871",
"head8": "558bec83ec185657",
"term": "ret",
"r627_join": true,
"seq": [
[
1866528240,
1,
"push ebp"
],
[
1866528241,
2,
"mov ebp, esp"
],
[
1866528243,
3,
"sub esp, 0x18"
],
[
1866528246,
1,
"push esi"
],
[
1866528247,
1,
"push edi"
],
[
1866528248,
2,
"push 0"
],
[
1866528250,
2,
"mov esi, edx"
],
[
1866528252,
2,
"mov edi, ecx"
],
[
1866528254,
5,
"push 0x6f99cd98"
],
[
1866528259,
5,
"mov edx, 0x6f951b14"
],
[
1866528264,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866528267,
5,
"call 0x6f02a4b0"
],
[
1866528272,
3,
"lea eax, [ebp - 0x10]"
],
[
1866528275,
2,
"mov ecx, esi"
],
[
1866528277,
1,
"push eax"
],
[
1866528278,
5,
"call 0x6f667a20"
],
[
1866528283,
2,
"mov edx, eax"
],
[
1866528285,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866528288,
5,
"call 0x6f053b90"
],
[
1866528293,
2,
"mov edx, eax"
],
[
1866528295,
3,
"lea ecx, [ebp - 8]"
],
[
1866528298,
5,
"call 0x6f0527e0"
],
[
1866528303,
2,
"push 0"
],
[
1866528305,
5,
"push 0x6f99cdac"
],
[
1866528310,
5,
"mov edx, 0x6f951b14"
],
[
1866528315,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866528318,
5,
"call 0x6f02a4b0"
],
[
1866528323,
5,
"movss xmm0, dword ptr [ebp - 0x10]"
],
[
1866528328,
4,
"comiss xmm0, dword ptr [ebp - 8]"
],
[
1866528332,
2,
"jbe 0x6f40f659"
],
[
1866528334,
3,
"mov eax, dword ptr [ebp - 8]"
],
[
1866528337,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1866528340,
3,
"lea eax, [ebp - 0x10]"
],
[
1866528343,
2,
"jmp 0x6f40f670"
],
[
1866528345,
2,
"push 0"
],
[
1866528347,
5,
"push 0x6f99cdac"
],
[
1866528352,
5,
"mov edx, 0x6f951b14"
],
[
1866528357,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866528360,
5,
"call 0x6f02a4b0"
],
[
1866528365,
3,
"lea eax, [ebp - 0x14]"
],
[
1866528368,
2,
"mov eax, dword ptr [eax]"
],
[
1866528370,
3,
"mov ecx, dword ptr [esi + 0x30]"
],
[
1866528373,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1866528376,
5,
"call 0x6f64e680"
],
[
1866528381,
2,
"mov edx, eax"
],
[
1866528383,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866528386,
5,
"call 0x6f053b90"
],
[
1866528391,
1,
"push eax"
],
[
1866528392,
3,
"lea edx, [ebp - 8]"
],
[
1866528395,
3,
"lea ecx, [ebp - 4]"
],
[
1866528398,
5,
"call 0x6f0527e0"
],
[
1866528403,
5,
"push 0x6fbb81e8"
],
[
1866528408,
5,
"push 0x6fbb81e8"
],
[
1866528413,
3,
"lea edx, [ebp - 4]"
],
[
1866528416,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866528419,
5,
"call 0x6f052af0"
],
[
1866528424,
2,
"mov ecx, eax"
],
[
1866528426,
5,
"call 0x6f052f30"
],
[
1866528431,
2,
"mov edx, eax"
],
[
1866528433,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866528436,
5,
"call 0x6f053b90"
],
[
1866528441,
2,
"mov edx, eax"
],
[
1866528443,
3,
"lea ecx, [ebp - 0x18]"
],
[
1866528446,
5,
"call 0x6f0527e0"
],
[
1866528451,
2,
"push 0"
],
[
1866528453,
5,
"push 0x6f99cc64"
],
[
1866528458,
5,
"mov edx, 0x6f951b14"
],
[
1866528463,
3,
"lea ecx, [ebp - 0xc]"
],
[
1866528466,
2,
"mov eax, dword ptr [eax]"
],
[
1866528468,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866528471,
5,
"call 0x6f02a4b0"
],
[
1866528476,
8,
"movss xmm0, dword ptr [0x6fbb81d8]"
],
[
1866528484,
3,
"lea ecx, [ebp - 0xc]"
],
[
1866528487,
4,
"comiss xmm0, dword ptr [ebp - 4]"
],
[
1866528491,
3,
"mov eax, dword ptr [ebp - 4]"
],
[
1866528494,
5,
"movss xmm0, dword ptr [ebp - 0xc]"
],
[
1866528499,
7,
"cmova eax, dword ptr [0x6fbb81d8]"
],
[
1866528506,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866528509,
3,
"lea eax, [ebp - 4]"
],
[
1866528512,
4,
"comiss xmm0, dword ptr [ebp - 4]"
],
[
1866528516,
3,
"cmovbe eax, ecx"
],
[
1866528519,
2,
"mov eax, dword ptr [eax]"
],
[
1866528521,
2,
"mov dword ptr [edi], eax"
],
[
1866528523,
2,
"mov eax, edi"
],
[
1866528525,
1,
"pop edi"
],
[
1866528526,
1,
"pop esi"
],
[
1866528527,
2,
"mov esp, ebp"
],
[
1866528529,
1,
"pop ebp"
],
[
1866528530,
1,
"ret"
]
],
"out_calls": [
[
1866528267,
"0x6f02a4b0"
],
[
1866528278,
"0x6f667a20"
],
[
1866528288,
"0x6f053b90"
],
[
1866528298,
"0x6f0527e0"
],
[
1866528318,
"0x6f02a4b0"
],
[
1866528360,
"0x6f02a4b0"
],
[
1866528376,
"0x6f64e680"
],
[
1866528386,
"0x6f053b90"
],
[
1866528398,
"0x6f0527e0"
],
[
1866528419,
"0x6f052af0"
],
[
1866528426,
"0x6f052f30"
],
[
1866528436,
"0x6f053b90"
],
[
1866528446,
"0x6f0527e0"
],
[
1866528471,
"0x6f02a4b0"
]
],
"vt_calls": []
},
"0x6f412600": {
"start": 1866540544,
"end": 1866540697,
"bytes": 153,
"insns": 58,
"boundary": "ret+cc(7)",
"sha": "f72714b8e28b1cb232d7cebcb95d034537d7d74863b00d8a2574ea065eee0971",
"head8": "558bec83ec085356",
"term": "ret 4",
"r627_join": true,
"seq": [
[
1866540544,
1,
"push ebp"
],
[
1866540545,
2,
"mov ebp, esp"
],
[
1866540547,
3,
"sub esp, 8"
],
[
1866540550,
1,
"push ebx"
],
[
1866540551,
1,
"push esi"
],
[
1866540552,
3,
"push dword ptr [ebp + 8]"
],
[
1866540555,
2,
"mov ebx, ecx"
],
[
1866540557,
3,
"mov dword ptr [ebp - 4], ebx"
],
[
1866540560,
5,
"call 0x6f3efa80"
],
[
1866540565,
2,
"mov esi, eax"
],
[
1866540567,
2,
"mov ecx, ebx"
],
[
1866540569,
1,
"push esi"
],
[
1866540570,
3,
"mov dword ptr [ebp - 8], esi"
],
[
1866540573,
5,
"call 0x6f3ef9c0"
],
[
1866540578,
2,
"mov ebx, eax"
],
[
1866540580,
2,
"test ebx, ebx"
],
[
1866540582,
2,
"je 0x6f412691"
],
[
1866540584,
1,
"push edi"
],
[
1866540585,
2,
"push 0"
],
[
1866540587,
5,
"mov edx, 0x6f9881cc"
],
[
1866540592,
2,
"mov ecx, ebx"
],
[
1866540594,
5,
"call 0x6f326760"
],
[
1866540599,
2,
"push 0"
],
[
1866540601,
5,
"mov edx, 0x6f9881d0"
],
[
1866540606,
3,
"mov dword ptr [ebp + 8], eax"
],
[
1866540609,
2,
"mov ecx, ebx"
],
[
1866540611,
5,
"call 0x6f326760"
],
[
1866540616,
2,
"push 0"
],
[
1866540618,
5,
"mov edx, 0x6f9881c4"
],
[
1866540623,
2,
"mov ecx, ebx"
],
[
1866540625,
2,
"mov edi, eax"
],
[
1866540627,
5,
"call 0x6f323fa0"
],
[
1866540632,
3,
"mov edx, dword ptr [ebp - 8]"
],
[
1866540635,
6,
"lea ecx, [esi - 0xd0007]"
],
[
1866540641,
2,
"push 0"
],
[
1866540643,
2,
"mov ebx, eax"
],
[
1866540645,
5,
"mov eax, 3"
],
[
1866540650,
2,
"push 0"
],
[
1866540652,
2,
"cmp eax, ecx"
],
[
1866540654,
3,
"mov eax, dword ptr [ebp - 4]"
],
[
1866540657,
2,
"push 0"
],
[
1866540659,
1,
"push edi"
],
[
1866540660,
2,
"sbb esi, esi"
],
[
1866540662,
3,
"and esi, dword ptr [eax + 0x34]"
],
[
1866540665,
2,
"push 0"
],
[
1866540667,
3,
"push dword ptr [ebp + 8]"
],
[
1866540670,
2,
"mov ecx, esi"
],
[
1866540672,
5,
"call 0x6f3587b0"
],
[
1866540677,
3,
"mov edx, dword ptr [ebp - 8]"
],
[
1866540680,
2,
"mov ecx, esi"
],
[
1866540682,
1,
"push ebx"
],
[
1866540683,
5,
"call 0x6f358750"
],
[
1866540688,
1,
"pop edi"
],
[
1866540689,
1,
"pop esi"
],
[
1866540690,
1,
"pop ebx"
],
[
1866540691,
2,
"mov esp, ebp"
],
[
1866540693,
1,
"pop ebp"
],
[
1866540694,
3,
"ret 4"
]
],
"out_calls": [
[
1866540560,
"0x6f3efa80"
],
[
1866540573,
"0x6f3ef9c0"
],
[
1866540594,
"0x6f326760"
],
[
1866540611,
"0x6f326760"
],
[
1866540627,
"0x6f323fa0"
],
[
1866540672,
"0x6f3587b0"
],
[
1866540683,
"0x6f358750"
]
],
"vt_calls": []
},
"0x6f57b800": {
"start": 1868019712,
"end": 1868019718,
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"sha": "c583dc2f81c1011068807bb22f814059d1a5b635af412e170ec866e37809484c",
"head8": "b867634e42c3cccc",
"term": "ret",
"r627_join": true,
"seq": [
[
1868019712,
5,
"mov eax, 0x424e6367"
],
[
1868019717,
1,
"ret"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f5bb1f0": {
"start": 1868280304,
"end": 1868280487,
"bytes": 183,
"insns": 59,
"boundary": "ret+cc(9)",
"sha": "68220b6ec793c89cc76102faeec43513621aab2e11cf03c07882317be42028ab",
"head8": "558bec83ec105657",
"term": "ret",
"r627_join": true,
"seq": [
[
1868280304,
1,
"push ebp"
],
[
1868280305,
2,
"mov ebp, esp"
],
[
1868280307,
3,
"sub esp, 0x10"
],
[
1868280310,
1,
"push esi"
],
[
1868280311,
1,
"push edi"
],
[
1868280312,
2,
"mov edi, ecx"
],
[
1868280314,
6,
"dec dword ptr [edi + 0x12c]"
],
[
1868280320,
6,
"mov esi, dword ptr [edi + 0x12c]"
],
[
1868280326,
7,
"mov edx, dword ptr [edi + esi*4 + 0x148]"
],
[
1868280333,
7,
"mov eax, dword ptr [edi + edx*8 + 0x2d4]"
],
[
1868280340,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1868280343,
7,
"mov eax, dword ptr [edi + edx*8 + 0x1d0]"
],
[
1868280350,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1868280353,
3,
"lea eax, [ebp - 4]"
],
[
1868280356,
1,
"push eax"
],
[
1868280357,
3,
"lea eax, [ebp - 8]"
],
[
1868280360,
1,
"push eax"
],
[
1868280361,
5,
"call 0x6f5cd9f0"
],
[
1868280366,
2,
"test esi, esi"
],
[
1868280368,
2,
"jle 0x6f5bb296"
],
[
1868280370,
5,
"mov edx, 0x32"
],
[
1868280375,
5,
"push 0x6fbb8248"
],
[
1868280380,
3,
"lea ecx, [edx - 8]"
],
[
1868280383,
5,
"call 0x6f675f30"
],
[
1868280388,
3,
"lea ecx, [ebp - 0x10]"
],
[
1868280391,
3,
"lea edx, [eax + 0x32]"
],
[
1868280394,
5,
"call 0x6f053b90"
],
[
1868280399,
2,
"mov edx, eax"
],
[
1868280401,
3,
"lea ecx, [ebp - 8]"
],
[
1868280404,
5,
"call 0x6f052af0"
],
[
1868280409,
3,
"mov eax, dword ptr [ebp - 8]"
],
[
1868280412,
3,
"lea edx, [ebp - 0xc]"
],
[
1868280415,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1868280418,
3,
"lea ecx, [ebp - 0x10]"
],
[
1868280421,
6,
"mov eax, dword ptr [edi + 0x134]"
],
[
1868280427,
3,
"mov dword ptr [ebp - 0xc], eax"
],
[
1868280430,
3,
"lea eax, [ebp - 4]"
],
[
1868280433,
1,
"push eax"
],
[
1868280434,
5,
"call 0x6f0527e0"
],
[
1868280439,
2,
"push 0"
],
[
1868280441,
2,
"push 0"
],
[
1868280443,
1,
"push edi"
],
[
1868280444,
5,
"push 0xd01b0"
],
[
1868280449,
3,
"lea eax, [ebp - 0x10]"
],
[
1868280452,
1,
"push eax"
],
[
1868280453,
6,
"lea ecx, [edi + 0x3f8]"
],
[
1868280459,
5,
"call 0x6f043700"
],
[
1868280464,
1,
"pop edi"
],
[
1868280465,
1,
"pop esi"
],
[
1868280466,
2,
"mov esp, ebp"
],
[
1868280468,
1,
"pop ebp"
],
[
1868280469,
1,
"ret"
],
[
1868280470,
6,
"lea ecx, [edi + 0x3f8]"
],
[
1868280476,
5,
"call 0x6f0434f0"
],
[
1868280481,
1,
"pop edi"
],
[
1868280482,
1,
"pop esi"
],
[
1868280483,
2,
"mov esp, ebp"
],
[
1868280485,
1,
"pop ebp"
],
[
1868280486,
1,
"ret"
]
],
"out_calls": [
[
1868280361,
"0x6f5cd9f0"
],
[
1868280383,
"0x6f675f30"
],
[
1868280394,
"0x6f053b90"
],
[
1868280404,
"0x6f052af0"
],
[
1868280434,
"0x6f0527e0"
],
[
1868280459,
"0x6f043700"
],
[
1868280476,
"0x6f0434f0"
]
],
"vt_calls": []
},
"0x6f5cd9f0": {
"start": 1868356080,
"end": 1868356973,
"bytes": 893,
"insns": 237,
"boundary": "ret+cc(3)",
"sha": "0625783b3adac2840bbc659f1929e3e72af1c48f4fbe1ea295e7e3fd9e463a8a",
"head8": "558bec6aff689ebe",
"term": "ret 8",
"r627_join": true,
"seq": [
[
1868356080,
1,
"push ebp"
],
[
1868356081,
2,
"mov ebp, esp"
],
[
1868356083,
2,
"push -1"
],
[
1868356085,
5,
"push 0x6f91be9e"
],
[
1868356090,
6,
"mov eax, dword ptr fs:[0]"
],
[
1868356096,
1,
"push eax"
],
[
1868356097,
6,
"sub esp, 0x110"
],
[
1868356103,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1868356108,
2,
"xor eax, ebp"
],
[
1868356110,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1868356113,
1,
"push ebx"
],
[
1868356114,
1,
"push esi"
],
[
1868356115,
1,
"push edi"
],
[
1868356116,
1,
"push eax"
],
[
1868356117,
3,
"lea eax, [ebp - 0xc]"
],
[
1868356120,
6,
"mov dword ptr fs:[0], eax"
],
[
1868356126,
2,
"mov edi, ecx"
],
[
1868356128,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1868356131,
6,
"lea ebx, [edi + 0xb8]"
],
[
1868356137,
3,
"mov dword ptr [ebp - 0x40], eax"
],
[
1868356140,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1868356143,
3,
"mov dword ptr [ebp - 0x44], eax"
],
[
1868356146,
3,
"mov eax, dword ptr [ebx + 4]"
],
[
1868356149,
2,
"and eax, dword ptr [ebx]"
],
[
1868356151,
3,
"cmp eax, -1"
],
[
1868356154,
2,
"jne 0x6f5cda40"
],
[
1868356156,
2,
"xor esi, esi"
],
[
1868356158,
2,
"jmp 0x6f5cda49"
],
[
1868356160,
2,
"mov ecx, ebx"
],
[
1868356162,
5,
"call 0x6f044150"
],
[
1868356167,
2,
"mov esi, eax"
],
[
1868356169,
2,
"push 0"
],
[
1868356171,
1,
"push esi"
],
[
1868356172,
6,
"lea ecx, [ebp - 0x88]"
],
[
1868356178,
5,
"call 0x6f3cdc00"
],
[
1868356183,
2,
"test esi, esi"
],
[
1868356185,
2,
"jne 0x6f5cda95"
],
[
1868356187,
6,
"mov eax, dword ptr [edi + 0x104]"
],
[
1868356193,
6,
"mov dword ptr [ebp - 0x88], eax"
],
[
1868356199,
6,
"mov eax, dword ptr [edi + 0x118]"
],
[
1868356205,
3,
"mov dword ptr [ebp - 0x70], eax"
],
[
1868356208,
6,
"mov eax, dword ptr [edi + 0x120]"
],
[
1868356214,
3,
"mov dword ptr [ebp - 0x6c], eax"
],
[
1868356217,
6,
"mov eax, dword ptr [edi + 0xb0]"
],
[
1868356223,
3,
"mov dword ptr [ebp - 0x80], esi"
],
[
1868356226,
3,
"mov dword ptr [ebp - 0x78], esi"
],
[
1868356229,
7,
"mov dword ptr [ebp - 0x74], 1"
],
[
1868356236,
3,
"mov dword ptr [ebp - 0x7c], esi"
],
[
1868356239,
6,
"mov dword ptr [ebp - 0x84], eax"
],
[
1868356245,
6,
"mov eax, dword ptr [edi + 0xa8]"
],
[
1868356251,
6,
"lea ecx, [edi + 0xa4]"
],
[
1868356257,
2,
"and eax, dword ptr [ecx]"
],
[
1868356259,
3,
"cmp eax, -1"
],
[
1868356262,
2,
"jne 0x6f5cdaac"
],
[
1868356264,
2,
"xor eax, eax"
],
[
1868356266,
2,
"jmp 0x6f5cdab1"
],
[
1868356268,
5,
"call 0x6f044150"
],
[
1868356273,
6,
"mov ecx, dword ptr [edi + 0xa0]"
],
[
1868356279,
2,
"xor edx, edx"
],
[
1868356281,
3,
"mov dword ptr [ebp - 0x50], eax"
],
[
1868356284,
5,
"call 0x6f324730"
],
[
1868356289,
6,
"mov edx, dword ptr [edi + 0xa0]"
],
[
1868356295,
3,
"lea ecx, [ebp - 0x5c]"
],
[
1868356298,
2,
"mov esi, eax"
],
[
1868356300,
5,
"call 0x6f324780"
],
[
1868356305,
6,
"mov edx, dword ptr [edi + 0xa0]"
],
[
1868356311,
3,
"lea ecx, [ebp - 0x58]"
],
[
1868356314,
5,
"call 0x6f324700"
],
[
1868356319,
8,
"movd xmm0, dword ptr [0x6fa4a5d4]"
],
[
1868356327,
6,
"lea eax, [ebp - 0xf0]"
],
[
1868356333,
3,
"cvtdq2ps xmm0, xmm0"
],
[
1868356336,
10,
"mov dword ptr [ebp - 0x108], 0"
],
[
1868356346,
10,
"mov dword ptr [ebp - 0xfc], 1"
],
[
1868356356,
10,
"mov dword ptr [ebp - 0xf8], 0"
],
[
1868356366,
10,
"mov dword ptr [ebp - 0xf4], 0"
],
[
1868356376,
3,
"mov dword ptr [ebp - 0x48], eax"
],
[
1868356379,
8,
"movss dword ptr [ebp - 0x100], xmm0"
],
[
1868356387,
10,
"mov dword ptr [ebp - 0xec], 0"
],
[
1868356397,
7,
"mov dword ptr [ebp - 4], 0"
],
[
1868356404,
10,
"mov dword ptr [ebp - 0xf0], 0x6f952f7c"
],
[
1868356414,
10,
"mov dword ptr [ebp - 0xe8], 0"
],
[
1868356424,
2,
"push 0"
],
[
1868356426,
2,
"mov ecx, eax"
],
[
1868356428,
4,
"mov byte ptr [ebp - 4], 1"
],
[
1868356432,
5,
"call 0x6f051310"
],
[
1868356437,
2,
"mov eax, dword ptr [edi]"
],
[
1868356439,
2,
"mov ecx, edi"
],
[
1868356441,
7,
"mov dword ptr [ebp - 4], 2"
],
[
1868356448,
6,
"call dword ptr [eax + 0xbc]"
],
[
1868356454,
1,
"push eax"
],
[
1868356455,
3,
"mov eax, dword ptr [ebp - 0x58]"
],
[
1868356458,
2,
"mov edx, esi"
],
[
1868356460,
2,
"push 0"
],
[
1868356462,
1,
"push ecx"
],
[
1868356463,
2,
"mov ecx, esp"
],
[
1868356465,
1,
"push ecx"
],
[
1868356466,
2,
"mov dword ptr [ecx], eax"
],
[
1868356468,
2,
"mov ecx, esp"
],
[
1868356470,
3,
"mov eax, dword ptr [ebp - 0x5c]"
],
[
1868356473,
2,
"mov dword ptr [ecx], eax"
],
[
1868356475,
6,
"lea ecx, [ebp - 0x11c]"
],
[
1868356481,
3,
"mov eax, dword ptr [ebp - 0x50]"
],
[
1868356484,
1,
"push eax"
],
[
1868356485,
1,
"push eax"
],
[
1868356486,
5,
"call 0x6f3ff2e0"
],
[
1868356491,
6,
"mov ecx, dword ptr [edi + 0x98]"
],
[
1868356497,
2,
"xor edx, edx"
],
[
1868356499,
6,
"mov eax, dword ptr [edi + 0x94]"
],
[
1868356505,
2,
"push 1"
],
[
1868356507,
3,
"sub esp, 8"
],
[
1868356510,
3,
"mov dword ptr [ebp - 0x48], ecx"
],
[
1868356513,
5,
"movss xmm0, dword ptr [ebp - 0x48]"
],
[
1868356518,
3,
"mov dword ptr [ebp - 0x4c], eax"
],
[
1868356521,
6,
"mov dword ptr [ebp - 0x118], ecx"
],
[
1868356527,
3,
"or ecx, 0xffffffff"
],
[
1868356530,
6,
"movss dword ptr [esp + 4], xmm0"
],
[
1868356536,
5,
"movss xmm0, dword ptr [ebp - 0x4c]"
],
[
1868356541,
6,
"mov dword ptr [ebp - 0x11c], eax"
],
[
1868356547,
5,
"movss dword ptr [esp], xmm0"
],
[
1868356552,
5,
"call 0x6f6320b0"
],
[
1868356557,
3,
"mov ecx, dword ptr [ebp - 0x40]"
],
[
1868356560,
6,
"mov eax, dword ptr [edi + 0xf0]"
],
[
1868356566,
6,
"mov dword ptr [ebp - 0xd8], eax"
],
[
1868356572,
5,
"mov eax, dword ptr [0x6fbb81d4]"
],
[
1868356577,
2,
"mov ecx, dword ptr [ecx]"
],
[
1868356579,
6,
"mov dword ptr [ebp - 0xac], ecx"
],
[
1868356585,
3,
"mov ecx, dword ptr [ebp - 0x44]"
],
[
1868356588,
6,
"fstp dword ptr [ebp - 0x114]"
],
[
1868356594,
6,
"mov dword ptr [ebp - 0xa4], eax"
],
[
1868356600,
10,
"mov dword ptr [ebp - 0xb0], 0"
],
[
1868356610,
2,
"mov ecx, dword ptr [ecx]"
],
[
1868356612,
6,
"mov dword ptr [ebp - 0xa8], ecx"
],
[
1868356618,
6,
"mov ecx, dword ptr [edi + 0xb0]"
],
[
1868356624,
6,
"mov dword ptr [ebp - 0xa0], ecx"
],
[
1868356630,
6,
"mov ecx, dword ptr [edi + 0xe8]"
],
[
1868356636,
6,
"mov dword ptr [ebp - 0x94], ecx"
],
[
1868356642,
2,
"xor esi, esi"
],
[
1868356644,
6,
"mov ecx, dword ptr [edi + 0xf8]"
],
[
1868356650,
6,
"mov dword ptr [ebp - 0x90], ecx"
],
[
1868356656,
6,
"mov ecx, dword ptr [edi + 0x100]"
],
[
1868356662,
6,
"mov dword ptr [ebp - 0x8c], eax"
],
[
1868356668,
6,
"mov dword ptr [ebp - 0x9c], ecx"
],
[
1868356674,
6,
"mov dword ptr [ebp - 0x98], eax"
],
[
1868356680,
3,
"mov dword ptr [ebp - 0x64], esi"
],
[
1868356683,
4,
"mov byte ptr [ebp - 4], 4"
],
[
1868356687,
5,
"call 0x6f5c61c0"
],
[
1868356692,
2,
"mov ecx, eax"
],
[
1868356694,
3,
"mov dword ptr [ebp - 0x40], eax"
],
[
1868356697,
5,
"call 0x6f0219f0"
],
[
1868356702,
3,
"mov edx, dword ptr [ebp - 0x40]"
],
[
1868356705,
3,
"lea ecx, [ebp - 0x3c]"
],
[
1868356708,
3,
"push dword ptr [eax + 0x70]"
],
[
1868356711,
5,
"call 0x6f038b20"
],
[
1868356716,
2,
"push 1"
],
[
1868356718,
3,
"lea edx, [esi + 1]"
],
[
1868356721,
7,
"mov dword ptr [ebp - 0x18], 0xffffffff"
],
[
1868356728,
3,
"lea ecx, [ebp - 0x3c]"
],
[
1868356731,
5,
"call 0x6f1012b0"
],
[
1868356736,
3,
"mov ecx, dword ptr [eax + 0x54]"
],
[
1868356739,
3,
"mov dword ptr [ebp - 0x44], ecx"
],
[
1868356742,
2,
"test ecx, ecx"
],
[
1868356744,
2,
"je 0x6f5cdca6"
],
[
1868356746,
2,
"mov eax, dword ptr [ecx]"
],
[
1868356748,
3,
"call dword ptr [eax + 0x1c]"
],
[
1868356751,
3,
"mov edx, dword ptr [ebp - 0x40]"
],
[
1868356754,
2,
"mov ecx, eax"
],
[
1868356756,
5,
"call 0x6f02fbf0"
],
[
1868356761,
2,
"test eax, eax"
],
[
1868356763,
2,
"je 0x6f5cdca6"
],
[
1868356765,
3,
"mov esi, dword ptr [ebp - 0x44]"
],
[
1868356768,
3,
"mov dword ptr [ebp - 0x64], esi"
],
[
1868356771,
3,
"inc dword ptr [esi + 4]"
],
[
1868356774,
6,
"mov eax, dword ptr [edi + 0xe0]"
],
[
1868356780,
3,
"mov dword ptr [ebp - 0x44], eax"
],
[
1868356783,
6,
"mov eax, dword ptr [edi + 0xd8]"
],
[
1868356789,
3,
"mov dword ptr [ebp - 0x40], eax"
],
[
1868356792,
6,
"mov eax, dword ptr [edi + 0x110]"
],
[
1868356798,
3,
"mov dword ptr [ebp - 0x60], eax"
],
[
1868356801,
6,
"mov eax, dword ptr [edi + 0x120]"
],
[
1868356807,
3,
"mov dword ptr [ebp - 0x68], eax"
],
[
1868356810,
6,
"mov eax, dword ptr [edi + 0x118]"
],
[
1868356816,
3,
"mov dword ptr [ebp - 0x48], eax"
],
[
1868356819,
6,
"mov eax, dword ptr [edi + 0x108]"
],
[
1868356825,
6,
"mov edi, dword ptr [edi + 0xb4]"
],
[
1868356831,
3,
"mov dword ptr [ebp - 0x54], eax"
],
[
1868356834,
2,
"mov eax, dword ptr [ebx]"
],
[
1868356836,
3,
"and eax, dword ptr [ebx + 4]"
],
[
1868356839,
3,
"cmp eax, -1"
],
[
1868356842,
2,
"jne 0x6f5cdcf0"
],
[
1868356844,
2,
"xor ecx, ecx"
],
[
1868356846,
2,
"jmp 0x6f5cdcf9"
],
[
1868356848,
2,
"mov ecx, ebx"
],
[
1868356850,
5,
"call 0x6f044150"
],
[
1868356855,
2,
"mov ecx, eax"
],
[
1868356857,
2,
"mov edx, dword ptr [esi]"
],
[
1868356859,
3,
"lea eax, [ebp - 0x44]"
],
[
1868356862,
1,
"push eax"
],
[
1868356863,
3,
"lea eax, [ebp - 0x40]"
],
[
1868356866,
1,
"push eax"
],
[
1868356867,
3,
"push dword ptr [ebp - 0x54]"
],
[
1868356870,
3,
"lea eax, [ebp - 0x60]"
],
[
1868356873,
1,
"push eax"
],
[
1868356874,
3,
"mov eax, dword ptr [ebp - 0x50]"
],
[
1868356877,
1,
"push eax"
],
[
1868356878,
1,
"push edi"
],
[
1868356879,
1,
"push ecx"
],
[
1868356880,
6,
"lea eax, [ebp - 0x88]"
],
[
1868356886,
2,
"mov ecx, esi"
],
[
1868356888,
1,
"push eax"
],
[
1868356889,
3,
"lea eax, [ebp - 0x68]"
],
[
1868356892,
1,
"push eax"
],
[
1868356893,
3,
"lea eax, [ebp - 0x48]"
],
[
1868356896,
1,
"push eax"
],
[
1868356897,
6,
"lea eax, [ebp - 0x11c]"
],
[
1868356903,
1,
"push eax"
],
[
1868356904,
6,
"call dword ptr [edx + 0xe4]"
],
[
1868356910,
3,
"dec dword ptr [esi + 4]"
],
[
1868356913,
4,
"mov byte ptr [ebp - 4], 2"
],
[
1868356917,
2,
"jne 0x6f5cdd3d"
],
[
1868356919,
2,
"mov eax, dword ptr [esi]"
],
[
1868356921,
2,
"mov ecx, esi"
],
[
1868356923,
2,
"call dword ptr [eax]"
],
[
1868356925,
6,
"lea ecx, [ebp - 0xf0]"
],
[
1868356931,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1868356938,
5,
"call 0x6f050a40"
],
[
1868356943,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1868356946,
7,
"mov dword ptr fs:[0], ecx"
],
[
1868356953,
1,
"pop ecx"
],
[
1868356954,
1,
"pop edi"
],
[
1868356955,
1,
"pop esi"
],
[
1868356956,
1,
"pop ebx"
],
[
1868356957,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1868356960,
2,
"xor ecx, ebp"
],
[
1868356962,
5,
"call 0x6f771125"
],
[
1868356967,
2,
"mov esp, ebp"
],
[
1868356969,
1,
"pop ebp"
],
[
1868356970,
3,
"ret 8"
]
],
"out_calls": [
[
1868356162,
"0x6f044150"
],
[
1868356178,
"0x6f3cdc00"
],
[
1868356268,
"0x6f044150"
],
[
1868356284,
"0x6f324730"
],
[
1868356300,
"0x6f324780"
],
[
1868356314,
"0x6f324700"
],
[
1868356432,
"0x6f051310"
],
[
1868356486,
"0x6f3ff2e0"
],
[
1868356552,
"0x6f6320b0"
],
[
1868356687,
"0x6f5c61c0"
],
[
1868356697,
"0x6f0219f0"
],
[
1868356711,
"0x6f038b20"
],
[
1868356731,
"0x6f1012b0"
],
[
1868356756,
"0x6f02fbf0"
],
[
1868356850,
"0x6f044150"
],
[
1868356938,
"0x6f050a40"
],
[
1868356962,
"0x6f771125"
]
],
"vt_calls": [
[
1868356448,
"call dword ptr [eax + 0xbc]"
],
[
1868356748,
"call dword ptr [eax + 0x1c]"
],
[
1868356904,
"call dword ptr [edx + 0xe4]"
],
[
1868356923,
"call dword ptr [eax]"
]
]
},
"0x6f652620": {
"start": 1868899872,
"end": 1868899986,
"bytes": 114,
"insns": 44,
"boundary": "ret+cc(12)",
"sha": "10020826e29e6a6a99a7bfb2d66e665ffcd4dfaff0b6646bf2c64309561fc821",
"head8": "558bec568b353842",
"term": "ret 0xc",
"r627_join": true,
"seq": [
[
1868899872,
1,
"push ebp"
],
[
1868899873,
2,
"mov ebp, esp"
],
[
1868899875,
1,
"push esi"
],
[
1868899876,
6,
"mov esi, dword ptr [0x6fbe4238]"
],
[
1868899882,
1,
"push edi"
],
[
1868899883,
2,
"mov edi, ecx"
],
[
1868899885,
2,
"test esi, esi"
],
[
1868899887,
2,
"je 0x6f65268a"
],
[
1868899889,
7,
"cmp dword ptr [esi + 0x3e0], 0"
],
[
1868899896,
2,
"je 0x6f65268a"
],
[
1868899898,
5,
"mov ecx, 0xd"
],
[
1868899903,
5,
"call 0x6f04efb0"
],
[
1868899908,
3,
"mov eax, dword ptr [eax + 0x10]"
],
[
1868899911,
2,
"mov eax, dword ptr [eax]"
],
[
1868899913,
2,
"test eax, eax"
],
[
1868899915,
2,
"je 0x6f65265d"
],
[
1868899917,
7,
"test dword ptr [eax + 4], 0x200"
],
[
1868899924,
2,
"je 0x6f65265d"
],
[
1868899926,
5,
"mov ecx, 1"
],
[
1868899931,
2,
"jmp 0x6f65265f"
],
[
1868899933,
2,
"xor ecx, ecx"
],
[
1868899935,
2,
"xor eax, eax"
],
[
1868899937,
2,
"test ecx, ecx"
],
[
1868899939,
2,
"push 0"
],
[
1868899941,
3,
"push dword ptr [ebp + 0x10]"
],
[
1868899944,
3,
"setne al"
],
[
1868899947,
2,
"mov ecx, edi"
],
[
1868899949,
3,
"or eax, dword ptr [ebp + 0xc]"
],
[
1868899952,
1,
"push eax"
],
[
1868899953,
2,
"mov eax, dword ptr [edi]"
],
[
1868899955,
3,
"push dword ptr [ebp + 8]"
],
[
1868899958,
6,
"call dword ptr [eax + 0xec]"
],
[
1868899964,
1,
"push eax"
],
[
1868899965,
2,
"mov ecx, esi"
],
[
1868899967,
5,
"call 0x6f1bfce0"
],
[
1868899972,
1,
"pop edi"
],
[
1868899973,
1,
"pop esi"
],
[
1868899974,
1,
"pop ebp"
],
[
1868899975,
3,
"ret 0xc"
],
[
1868899978,
1,
"pop edi"
],
[
1868899979,
2,
"xor eax, eax"
],
[
1868899981,
1,
"pop esi"
],
[
1868899982,
1,
"pop ebp"
],
[
1868899983,
3,
"ret 0xc"
]
],
"out_calls": [
[
1868899903,
"0x6f04efb0"
],
[
1868899967,
"0x6f1bfce0"
]
],
"vt_calls": [
[
1868899958,
"call dword ptr [eax + 0xec]"
]
]
},
"0x6f6854e0": {
"start": 1869108448,
"end": 1869108496,
"bytes": 48,
"insns": 19,
"boundary": "seamless",
"sha": "e9e939c65674654963b16098062a50476fd2728909d6d264412b5536be605765",
"head8": "558bec8b45088901",
"term": "ret 0x18",
"r627_join": true,
"seq": [
[
1869108448,
1,
"push ebp"
],
[
1869108449,
2,
"mov ebp, esp"
],
[
1869108451,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1869108454,
2,
"mov dword ptr [ecx], eax"
],
[
1869108456,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1869108459,
3,
"mov dword ptr [ecx + 4], eax"
],
[
1869108462,
3,
"mov eax, dword ptr [ebp + 0x10]"
],
[
1869108465,
3,
"mov dword ptr [ecx + 8], eax"
],
[
1869108468,
3,
"mov eax, dword ptr [ebp + 0x14]"
],
[
1869108471,
3,
"mov dword ptr [ecx + 0xc], eax"
],
[
1869108474,
3,
"mov eax, dword ptr [ebp + 0x18]"
],
[
1869108477,
2,
"mov eax, dword ptr [eax]"
],
[
1869108479,
3,
"mov dword ptr [ecx + 0x10], eax"
],
[
1869108482,
3,
"mov eax, dword ptr [ebp + 0x1c]"
],
[
1869108485,
2,
"mov eax, dword ptr [eax]"
],
[
1869108487,
3,
"mov dword ptr [ecx + 0x14], eax"
],
[
1869108490,
2,
"mov eax, ecx"
],
[
1869108492,
1,
"pop ebp"
],
[
1869108493,
3,
"ret 0x18"
]
],
"out_calls": [],
"vt_calls": []
}
},
"census": {
"0x6f03b9e0": {
"e8": [
"0x6f5dd062",
"0x6f5df64e"
],
"e9": [],
"dw": {},
"windows": {
"0x6f5dd062": {
"kind": "e8",
"after": "8bce5ee9415e00005ec3cccc",
"prev": [
"0x6f5dd05c",
"lea ecx, [eax + 0x164]"
],
"host": "0x6f5dd040",
"how": "outermost"
},
"0x6f5df64e": {
"kind": "e8",
"after": "ff86800000005ec3cccccccc",
"prev": [
"0x6f5df648",
"lea ecx, [eax + 0x164]"
],
"host": "0x6f5df630",
"how": "outermost"
}
}
},
"0x6f1b3740": {
"e8": [
"0x6f4d16da",
"0x6f5b321f"
],
"e9": [],
"dw": {},
"windows": {
"0x6f4d16da": {
"kind": "e8",
"after": "85db7e168dbecc0000008bcb",
"prev": [
"0x6f4d16d4",
"lea ecx, [ebp - 0x84]"
],
"host": "0x6f4d1630",
"how": "outermost"
},
"0x6f5b321f": {
"kind": "e8",
"after": "85db7e1681c7480100008db5",
"prev": [
"0x6f5b3219",
"lea ecx, [ebp - 0x84]"
],
"host": "0x6f5b3100",
"how": "outermost"
}
}
},
"0x6f1bfce0": {
"e8": [
"0x6f3f7d57",
"0x6f41c104",
"0x6f41c287",
"0x6f41c753",
"0x6f49efb8",
"0x6f54dedf",
"0x6f632fc6",
"0x6f65267f"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3f7d57": {
"kind": "e8",
"after": "85c0740b5f5e8bc35b8be55d",
"prev": [
"0x6f3f7d55",
"mov ecx, edi"
],
"host": "0x6f3f7c60",
"how": "outermost"
},
"0x6f41c104": {
"kind": "e8",
"after": "85c00f84ab0000008b450c8b",
"prev": [
"0x6f41c102",
"mov ecx, esi"
],
"host": "0x6f41c050",
"how": "outermost"
},
"0x6f41c287": {
"kind": "e8",
"after": "85c00f84ab0000008b450c8b",
"prev": [
"0x6f41c285",
"mov ecx, esi"
],
"host": "0x6f41c1d0",
"how": "outermost"
},
"0x6f41c753": {
"kind": "e8",
"after": "85c00f84d80000003b5f140f",
"prev": [
"0x6f41c751",
"mov ecx, esi"
],
"host": "0x6f41c6c0",
"how": "outermost"
},
"0x6f49efb8": {
"kind": "e8",
"after": "85c00f848a0000008b45dc8d",
"prev": [
"0x6f49efb1",
"mov dword ptr [ebp - 0x38], 0"
],
"host": "0x6f49eeb0",
"how": "outermost"
},
"0x6f54dedf": {
"kind": "e8",
"after": "85c0740789730c33ffeb05bf",
"prev": [
"0x6f54dedd",
"mov ecx, edi"
],
"host": "0x6f54ddb0",
"how": "outermost"
},
"0x6f632fc6": {
"kind": "e8",
"after": "5f5e5b8be55dc20c00cccccc",
"prev": [
"0x6f632fc3",
"push dword ptr [ebp + 8]"
],
"host": "0x6f632f50",
"how": "outermost"
},
"0x6f65267f": {
"kind": "e8",
"after": "5f5e5dc20c005f33c05e5dc2",
"prev": [
"0x6f65267d",
"mov ecx, esi"
],
"host": "0x6f652620",
"how": "outermost"
}
}
},
"0x6f25e410": {
"e8": [
"0x6f404e4e",
"0x6f512a1a",
"0x6f5484fa",
"0x6f5486b5",
"0x6f61f37f"
],
"e9": [],
"dw": {
".text": [
"0x6f25cfb4"
]
},
"windows": {
"0x6f404e4e": {
"kind": "e8",
"after": "5f8bc65e8be55dc20c00cccc",
"prev": [
"0x6f404e4d",
"push esi"
],
"host": "0x6f404da0",
"how": "outermost"
},
"0x6f512a1a": {
"kind": "e8",
"after": "8bf88b0fc745fc0000000085",
"prev": [
"0x6f512a19",
"push eax"
],
"host": "0x6f5129b0",
"how": "outermost"
},
"0x6f5484fa": {
"kind": "e8",
"after": "8bf08b0ec745fc0000000085",
"prev": [
"0x6f5484f9",
"push eax"
],
"host": "0x6f548490",
"how": "outermost"
},
"0x6f5486b5": {
"kind": "e8",
"after": "8bf08b0ec745fc0000000085",
"prev": [
"0x6f5486b4",
"push eax"
],
"host": "0x6f548630",
"how": "outermost"
},
"0x6f61f37f": {
"kind": "e8",
"after": "8bf88b0fc745fc0000000085",
"prev": [
"0x6f61f37e",
"push eax"
],
"host": "0x6f61f2f0",
"how": "outermost"
}
}
},
"0x6f323090": {
"e8": [
"0x6f3faacf"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3faacf": {
"kind": "e8",
"after": "8bf08bcf68000100008d85fc",
"prev": [
"0x6f3faacc",
"mov ecx, dword ptr [edi + 0x30]"
],
"host": "0x6f3faab0",
"how": "outermost"
}
}
},
"0x6f323fa0": {
"e8": [
"0x6f32443d",
"0x6f412653",
"0x6f41669c",
"0x6f47f314",
"0x6f507182",
"0x6f50d671",
"0x6f5e1ac4"
],
"e9": [],
"dw": {},
"windows": {
"0x6f32443d": {
"kind": "e8",
"after": "4389068b75083bdf72e45b8b",
"prev": [
"0x6f32443a",
"lea esi, [eax + ebx*4]"
],
"host": "0x6f3243c0",
"how": "outermost"
},
"0x6f412653": {
"kind": "e8",
"after": "8b55f88d8ef9fff2ff6a008b",
"prev": [
"0x6f412651",
"mov edi, eax"
],
"host": "0x6f412600",
"how": "outermost"
},
"0x6f41669c": {
"kind": "e8",
"after": "8b5b348bf88b55088bcb6a00",
"prev": [
"0x6f41669a",
"mov esi, eax"
],
"host": "0x6f416660",
"how": "outermost"
},
"0x6f47f314": {
"kind": "e8",
"after": "8b550833c96a006a006a0056",
"prev": [
"0x6f47f312",
"mov esi, eax"
],
"host": "0x6f47f2c0",
"how": "outermost"
},
"0x6f507182": {
"kind": "e8",
"after": "6a006a006a00566a0053ba07",
"prev": [
"0x6f507180",
"mov esi, eax"
],
"host": "0x6f507140",
"how": "outermost"
},
"0x6f50d671": {
"kind": "e8",
"after": "8b8d38fdffff33d281bd30fd",
"prev": [
"0x6f50d66f",
"mov esi, eax"
],
"host": "0x6f50d3f0",
"how": "outermost"
},
"0x6f5e1ac4": {
"kind": "e8",
"after": "8b550833c96a006a006a0056",
"prev": [
"0x6f5e1ac2",
"mov esi, eax"
],
"host": "0x6f5e1a60",
"how": "outermost"
}
}
},
"0x6f326000": {
"e8": [
"0x6f3dd048"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3dd048": {
"kind": "e8",
"after": "8b500485d275078d42015dc2",
"prev": [
"0x6f3dd046",
"xor edx, edx"
],
"host": "0x6f3dd040",
"how": "outermost"
}
}
},
"0x6f326080": {
"e8": [
"0x6f3fab3f",
"0x6f3fabb1"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3fab3f": {
"kind": "e8",
"after": "8bf08bcf68000100008d85fc",
"prev": [
"0x6f3fab3c",
"mov ecx, dword ptr [edi + 0x30]"
],
"host": "0x6f3fab20",
"how": "outermost"
},
"0x6f3fabb1": {
"kind": "e8",
"after": "8bf08bcf68000100008d85fc",
"prev": [
"0x6f3fabae",
"mov ecx, dword ptr [edi + 0x30]"
],
"host": "0x6f3fab90",
"how": "outermost"
}
}
},
"0x6f326760": {
"e8": [
"0x6f412632",
"0x6f412643",
"0x6f416675",
"0x6f416689",
"0x6f47f2f4",
"0x6f47f304",
"0x6f50715c",
"0x6f50716f",
"0x6f50d651",
"0x6f50d661",
"0x6f5e1aa4",
"0x6f5e1ab4",
"0x6f66d8a3",
"0x6f673f68"
],
"e9": [],
"dw": {},
"windows": {
"0x6f412632": {
"kind": "e8",
"after": "6a00bad081986f8945088bcb",
"prev": [
"0x6f412630",
"mov ecx, ebx"
],
"host": "0x6f412600",
"how": "outermost"
},
"0x6f412643": {
"kind": "e8",
"after": "6a00bac481986f8bcb8bf8e8",
"prev": [
"0x6f412641",
"mov ecx, ebx"
],
"host": "0x6f412600",
"how": "outermost"
},
"0x6f416675": {
"kind": "e8",
"after": "6a00bad081986f8945fcb970",
"prev": [
"0x6f416670",
"mov ecx, 0x6f988170"
],
"host": "0x6f416660",
"how": "outermost"
},
"0x6f416689": {
"kind": "e8",
"after": "6a00bac481986fb97081986f",
"prev": [
"0x6f416684",
"mov ecx, 0x6f988170"
],
"host": "0x6f416660",
"how": "outermost"
},
"0x6f47f2f4": {
"kind": "e8",
"after": "6a00bad081986f8bcf8bd8e8",
"prev": [
"0x6f47f2f2",
"mov ecx, edi"
],
"host": "0x6f47f2c0",
"how": "outermost"
},
"0x6f47f304": {
"kind": "e8",
"after": "6a00bac481986f8bcf8bf0e8",
"prev": [
"0x6f47f302",
"mov ebx, eax"
],
"host": "0x6f47f2c0",
"how": "outermost"
},
"0x6f50715c": {
"kind": "e8",
"after": "6a00bad081986fb90881986f",
"prev": [
"0x6f507157",
"mov ecx, 0x6f988108"
],
"host": "0x6f507140",
"how": "outermost"
},
"0x6f50716f": {
"kind": "e8",
"after": "6a00bac481986fb90881986f",
"prev": [
"0x6f50716d",
"mov ebx, eax"
],
"host": "0x6f507140",
"how": "outermost"
},
"0x6f50d651": {
"kind": "e8",
"after": "6a00bad081986f8bcf8bd8e8",
"prev": [
"0x6f50d64f",
"mov ecx, edi"
],
"host": "0x6f50d3f0",
"how": "outermost"
},
"0x6f50d661": {
"kind": "e8",
"after": "6a00bac481986f8bcf8bf0e8",
"prev": [
"0x6f50d65f",
"mov ebx, eax"
],
"host": "0x6f50d3f0",
"how": "outermost"
},
"0x6f5e1aa4": {
"kind": "e8",
"after": "6a00bad081986f8bcf8bd8e8",
"prev": [
"0x6f5e1aa2",
"mov ecx, edi"
],
"host": "0x6f5e1a60",
"how": "outermost"
},
"0x6f5e1ab4": {
"kind": "e8",
"after": "6a00bac481986f8bcf8bf0e8",
"prev": [
"0x6f5e1ab2",
"mov ebx, eax"
],
"host": "0x6f5e1a60",
"how": "outermost"
},
"0x6f66d8a3": {
"kind": "e8",
"after": "6a006a00bad081986fb90881",
"prev": [
"0x6f66d89e",
"mov ecx, 0x6f988108"
],
"host": "0x6f66c930",
"how": "outermost"
},
"0x6f673f68": {
"kind": "e8",
"after": "6a006a00bad081986fb90881",
"prev": [
"0x6f673f63",
"mov ecx, 0x6f988108"
],
"host": "0x6f673c30",
"how": "outermost"
}
}
},
"0x6f326b60": {
"e8": [
"0x6f415326",
"0x6f41576b",
"0x6f4158d5",
"0x6f41606d",
"0x6f416556",
"0x6f4167b5",
"0x6f41692c",
"0x6f416a5d",
"0x6f416d13",
"0x6f417813",
"0x6f54ba47",
"0x6f5905a5",
"0x6f59072f"
],
"e9": [],
"dw": {},
"windows": {
"0x6f415326": {
"kind": "e8",
"after": "8b8d74ffffff8bd650e81734",
"prev": [
"0x6f415320",
"mov dword ptr [ebp - 0x94], eax"
],
"host": "0x6f4152a0",
"how": "outermost"
},
"0x6f41576b": {
"kind": "e8",
"after": "508bd78bcbe8d62ff4ff8b8d",
"prev": [
"0x6f415769",
"xor edx, edx"
],
"host": "0x6f4156c0",
"how": "known"
},
"0x6f4158d5": {
"kind": "e8",
"after": "8b168bce538bf8ff92040300",
"prev": [
"0x6f4158d3",
"mov ecx, ebx"
],
"host": "0x6f415850",
"how": "outermost"
},
"0x6f41606d": {
"kind": "e8",
"after": "8bcb8bf0e8854d22008bcb89",
"prev": [
"0x6f41606b",
"mov ecx, ebx"
],
"host": "0x6f415ff0",
"how": "outermost"
},
"0x6f416556": {
"kind": "e8",
"after": "8b8dd8feffff8bd650e8e721",
"prev": [
"0x6f416554",
"xor edx, edx"
],
"host": "0x6f416400",
"how": "known"
},
"0x6f4167b5": {
"kind": "e8",
"after": "8bb570ffffff8bd3508bcee8",
"prev": [
"0x6f4167b3",
"mov ecx, ebx"
],
"host": "0x6f4166d0",
"how": "outermost"
},
"0x6f41692c": {
"kind": "e8",
"after": "8b8dd8feffff8bd350e8111e",
"prev": [
"0x6f41692a",
"mov ecx, esi"
],
"host": "0x6f416860",
"how": "known"
},
"0x6f416a5d": {
"kind": "e8",
"after": "8bcb8bf0e8954322008b8d70",
"prev": [
"0x6f416a5b",
"mov ecx, ebx"
],
"host": "0x6f4169e0",
"how": "outermost"
},
"0x6f416d13": {
"kind": "e8",
"after": "8b8d6cffffff8bf0e83bbc24",
"prev": [
"0x6f416d11",
"mov ecx, esi"
],
"host": "0x6f416c90",
"how": "outermost"
},
"0x6f417813": {
"kind": "e8",
"after": "8b8d78ffffff8bd350e82a0f",
"prev": [
"0x6f417811",
"mov ecx, ebx"
],
"host": "0x6f4177c0",
"how": "outermost"
},
"0x6f54ba47": {
"kind": "e8",
"after": "8bcf898578ffffffe8d7f1ea",
"prev": [
"0x6f54ba45",
"mov ecx, ebx"
],
"host": "0x6f54b9b0",
"how": "outermost"
},
"0x6f5905a5": {
"kind": "e8",
"after": "8b8d78ffffff8bd750e89881",
"prev": [
"0x6f5905a3",
"mov ecx, edi"
],
"host": "0x6f590530",
"how": "outermost"
},
"0x6f59072f": {
"kind": "e8",
"after": "8bcf898564ffffffe87f980d",
"prev": [
"0x6f59072d",
"mov ecx, edi"
],
"host": "0x6f5906b0",
"how": "outermost"
}
}
},
"0x6f326dd0": {
"e8": [
"0x6f3fa3ee",
"0x6f415385",
"0x6f415962",
"0x6f41682d",
"0x6f416e32",
"0x6f417086",
"0x6f417899",
"0x6f59064f",
"0x6f590811"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3fa3ee": {
"kind": "e8",
"after": "5dc20c00cccccccccccccccc",
"prev": [
"0x6f3fa3eb",
"push dword ptr [ebp + 0x10]"
],
"host": "0x6f3fa3e0",
"how": "outermost"
},
"0x6f415385": {
"kind": "e8",
"after": "6a006a006a00ffb56cffffff",
"prev": [
"0x6f415384",
"push esi"
],
"host": "0x6f4152a0",
"how": "outermost"
},
"0x6f415962": {
"kind": "e8",
"after": "8b8d74ffffff8d857cffffff",
"prev": [
"0x6f41595c",
"lea ecx, [ebp - 0x84]"
],
"host": "0x6f415850",
"how": "outermost"
},
"0x6f41682d": {
"kind": "e8",
"after": "6a006a006a00ffb578ffffff",
"prev": [
"0x6f416828",
"mov edx, 0x80"
],
"host": "0x6f4166d0",
"how": "outermost"
},
"0x6f416e32": {
"kind": "e8",
"after": "33c033c933d2e976ffffff8b",
"prev": [
"0x6f416e2c",
"lea ecx, [ebp - 0x84]"
],
"host": "0x6f416c90",
"how": "outermost"
},
"0x6f417086": {
"kind": "e8",
"after": "33c033c933d2e971ffffff8b",
"prev": [
"0x6f417080",
"lea ecx, [ebp - 0x84]"
],
"host": "0x6f416c90",
"how": "outermost"
},
"0x6f417899": {
"kind": "e8",
"after": "6a006a006a00ffb574ffffff",
"prev": [
"0x6f417893",
"lea ecx, [ebp - 0x84]"
],
"host": "0x6f4177c0",
"how": "outermost"
},
"0x6f59064f": {
"kind": "e8",
"after": "8b8d78ffffff8d857cffffff",
"prev": [
"0x6f590649",
"lea ecx, [ebp - 0x84]"
],
"host": "0x6f590530",
"how": "outermost"
},
"0x6f590811": {
"kind": "e8",
"after": "8b8d68ffffff8d857cffffff",
"prev": [
"0x6f59080b",
"lea ecx, [ebp - 0x84]"
],
"host": "0x6f5906b0",
"how": "outermost"
}
}
},
"0x6f326fe0": {
"e8": [
"0x6f4152fe",
"0x6f4158b5",
"0x6f416033",
"0x6f416795",
"0x6f416a23",
"0x6f416b73",
"0x6f416cd9",
"0x6f416f19",
"0x6f4177f3",
"0x6f54ba27",
"0x6f590585",
"0x6f59070f"
],
"e9": [],
"dw": {},
"windows": {
"0x6f4152fe": {
"kind": "e8",
"after": "8b9578ffffff8bce6a018985",
"prev": [
"0x6f4152fc",
"mov ecx, esi"
],
"host": "0x6f4152a0",
"how": "outermost"
},
"0x6f4158b5": {
"kind": "e8",
"after": "6a0133d2898578ffffff8bcb",
"prev": [
"0x6f4158b3",
"mov ecx, ebx"
],
"host": "0x6f415850",
"how": "outermost"
},
"0x6f416033": {
"kind": "e8",
"after": "6a7f89856cffffff8d857dff",
"prev": [
"0x6f416031",
"mov edi, eax"
],
"host": "0x6f415ff0",
"how": "outermost"
},
"0x6f416795": {
"kind": "e8",
"after": "6a018bd6898574ffffff8bcb",
"prev": [
"0x6f41678f",
"mov dword ptr [ebp - 0x94], esi"
],
"host": "0x6f4166d0",
"how": "outermost"
},
"0x6f416a23": {
"kind": "e8",
"after": "6a7f89856cffffff8d857dff",
"prev": [
"0x6f416a21",
"mov edi, eax"
],
"host": "0x6f4169e0",
"how": "outermost"
},
"0x6f416b73": {
"kind": "e8",
"after": "6a7f8bf0c6857cffffff008d",
"prev": [
"0x6f416b71",
"mov edi, eax"
],
"host": "0x6f416b30",
"how": "outermost"
},
"0x6f416cd9": {
"kind": "e8",
"after": "6a7f898564ffffff8d857dff",
"prev": [
"0x6f416cd7",
"mov edi, eax"
],
"host": "0x6f416c90",
"how": "outermost"
},
"0x6f416f19": {
"kind": "e8",
"after": "6a7f8bf8c6857cffffff008d",
"prev": [
"0x6f416f17",
"mov ebx, eax"
],
"host": "0x6f416c90",
"how": "outermost"
},
"0x6f4177f3": {
"kind": "e8",
"after": "6a0133d2898570ffffff8bcb",
"prev": [
"0x6f4177f1",
"mov esi, eax"
],
"host": "0x6f4177c0",
"how": "outermost"
},
"0x6f54ba27": {
"kind": "e8",
"after": "6a0133d2898568ffffff8bcb",
"prev": [
"0x6f54ba21",
"mov dword ptr [ebp - 0x8c], eax"
],
"host": "0x6f54b9b0",
"how": "outermost"
},
"0x6f590585": {
"kind": "e8",
"after": "6a0133d2898570ffffff8bcf",
"prev": [
"0x6f590583",
"mov esi, eax"
],
"host": "0x6f590530",
"how": "outermost"
},
"0x6f59070f": {
"kind": "e8",
"after": "6a0133d2898570ffffff8bcf",
"prev": [
"0x6f59070d",
"mov ecx, edi"
],
"host": "0x6f5906b0",
"how": "outermost"
}
}
},
"0x6f34ddf0": {
"e8": [
"0x6f358819"
],
"e9": [],
"dw": {},
"windows": {
"0x6f358819": {
"kind": "e8",
"after": "5f5e5dc21400cccccccccccc",
"prev": [
"0x6f358818",
"push edi"
],
"host": "0x6f3587f0",
"how": "outermost"
}
}
},
"0x6f34de60": {
"e8": [
"0x6f358856"
],
"e9": [],
"dw": {},
"windows": {
"0x6f358856": {
"kind": "e8",
"after": "5f5e5dc21000cccccccccccc",
"prev": [
"0x6f358855",
"push edi"
],
"host": "0x6f358830",
"how": "outermost"
}
}
},
"0x6f34efc0": {
"e8": [
"0x6f358bb3"
],
"e9": [],
"dw": {},
"windows": {
"0x6f358bb3": {
"kind": "e8",
"after": "5ec3cccccccccccc568bf133",
"prev": [
"0x6f358bb1",
"mov ecx, eax"
],
"host": "0x6f358ba0",
"how": "outermost"
}
}
},
"0x6f34f050": {
"e8": [
"0x6f358bd3"
],
"e9": [],
"dw": {},
"windows": {
"0x6f358bd3": {
"kind": "e8",
"after": "5ec3cccccccccccc56578bf2",
"prev": [
"0x6f358bd1",
"mov ecx, eax"
],
"host": "0x6f358bc0",
"how": "outermost"
}
}
},
"0x6f355be0": {
"e8": [
"0x6f359c4d"
],
"e9": [],
"dw": {},
"windows": {
"0x6f359c4d": {
"kind": "e8",
"after": "5f5e5dc20400cccccccccccc",
"prev": [
"0x6f359c4c",
"push edi"
],
"host": "0x6f359c30",
"how": "outermost"
}
}
},
"0x6f3587b0": {
"e8": [
"0x6f412680",
"0x6f4153ab",
"0x6f4154e4",
"0x6f41567a",
"0x6f41593d",
"0x6f415988",
"0x6f415bea",
"0x6f415e78",
"0x6f415eb2",
"0x6f415f4d",
"0x6f415fd1",
"0x6f416117",
"0x6f4161dc",
"0x6f4162ac",
"0x6f4163e7",
"0x6f4166b7",
"0x6f416802",
"0x6f416ae4",
"0x6f416c44",
"0x6f416ddd",
"0x6f417031",
"0x6f4173a4",
"0x6f4173de",
"0x6f4178bf",
"0x6f47f32a",
"0x6f4d0bae",
"0x6f50710f",
"0x6f50719a",
"0x6f50d544",
"0x6f50d617",
"0x6f50d69f",
"0x6f54b994",
"0x6f54bb3c",
"0x6f590608",
"0x6f590675",
"0x6f5907ec",
"0x6f590837",
"0x6f5e1ada",
"0x6f62cee5",
"0x6f62d120",
"0x6f66d909",
"0x6f673fce"
],
"e9": [],
"dw": {},
"windows": {
"0x6f412680": {
"kind": "e8",
"after": "8b55f88bce53e8c060f4ff5f",
"prev": [
"0x6f41267e",
"mov ecx, esi"
],
"host": "0x6f412600",
"how": "outermost"
},
"0x6f4153ab": {
"kind": "e8",
"after": "8b4dfc5e33cd5be869bd3500",
"prev": [
"0x6f4153a9",
"mov edx, esi"
],
"host": "0x6f4152a0",
"how": "outermost"
},
"0x6f4154e4": {
"kind": "e8",
"after": "8b55088bcb57e85c32f4ff5f",
"prev": [
"0x6f4154e2",
"mov ecx, ebx"
],
"host": "0x6f415470",
"how": "outermost"
},
"0x6f41567a": {
"kind": "e8",
"after": "5b5f8b4dfc33cd5ee899ba35",
"prev": [
"0x6f415679",
"push ebx"
],
"host": "0x6f415500",
"how": "outermost"
},
"0x6f41593d": {
"kind": "e8",
"after": "5e5b8b4dfc33cde8d7b73500",
"prev": [
"0x6f415937",
"push dword ptr [ebp - 0x88]"
],
"host": "0x6f415850",
"how": "outermost"
},
"0x6f415988": {
"kind": "e8",
"after": "8b4dfc5e33cd5be88cb73500",
"prev": [
"0x6f415982",
"push dword ptr [ebp - 0x88]"
],
"host": "0x6f415850",
"how": "outermost"
},
"0x6f415bea": {
"kind": "e8",
"after": "8b55088b8d68ffffff53e852",
"prev": [
"0x6f415be4",
"push dword ptr [ebp - 0x88]"
],
"host": "0x6f4159b0",
"how": "outermost"
},
"0x6f415e78": {
"kind": "e8",
"after": "5f5e5b8b4dfc33cde89bb235",
"prev": [
"0x6f415e72",
"push dword ptr [ebp - 0x88]"
],
"host": "0x6f415c20",
"how": "outermost"
},
"0x6f415eb2": {
"kind": "e8",
"after": "5f5e5b8b4dfc33cde861b235",
"prev": [
"0x6f415eac",
"push dword ptr [ebp - 0x88]"
],
"host": "0x6f415c20",
"how": "outermost"
},
"0x6f415f4d": {
"kind": "e8",
"after": "83be800000000075148b5508",
"prev": [
"0x6f415f4b",
"mov ecx, edi"
],
"host": "0x6f415ef0",
"how": "outermost"
},
"0x6f415fd1": {
"kind": "e8",
"after": "33d28bcee8310af1ff508bd7",
"prev": [
"0x6f415fcf",
"mov ecx, esi"
],
"host": "0x6f415f90",
"how": "outermost"
},
"0x6f416117": {
"kind": "e8",
"after": "8b4dfc5f5e33cd5be8fcaf35",
"prev": [
"0x6f416111",
"push dword ptr [ebp - 0x94]"
],
"host": "0x6f415ff0",
"how": "outermost"
},
"0x6f4161dc": {
"kind": "e8",
"after": "8b4dfc5f5e33cd5be837af35",
"prev": [
"0x6f4161db",
"push eax"
],
"host": "0x6f416130",
"how": "outermost"
},
"0x6f4162ac": {
"kind": "e8",
"after": "8b4dfc5f5e33cd5be867ae35",
"prev": [
"0x6f4162ab",
"push eax"
],
"host": "0x6f416200",
"how": "outermost"
},
"0x6f4163e7": {
"kind": "e8",
"after": "8b4dfc5f5e33cd5be82cad35",
"prev": [
"0x6f4163e6",
"push ebx"
],
"host": "0x6f4162d0",
"how": "outermost"
},
"0x6f4166b7": {
"kind": "e8",
"after": "8b55088bcb57e88920f4ff5f",
"prev": [
"0x6f4166b4",
"push dword ptr [ebp - 4]"
],
"host": "0x6f416660",
"how": "outermost"
},
"0x6f416802": {
"kind": "e8",
"after": "8b4dfc5e5f33cd5be811a935",
"prev": [
"0x6f4167fc",
"push dword ptr [ebp - 0x8c]"
],
"host": "0x6f4166d0",
"how": "outermost"
},
"0x6f416ae4": {
"kind": "e8",
"after": "8b4dfc5f5e33cd5be82fa635",
"prev": [
"0x6f416ade",
"push dword ptr [ebp - 0x94]"
],
"host": "0x6f4169e0",
"how": "outermost"
},
"0x6f416c44": {
"kind": "e8",
"after": "8b4dfc5f5e33cd5be8cfa435",
"prev": [
"0x6f416c43",
"push eax"
],
"host": "0x6f416b30",
"how": "outermost"
},
"0x6f416ddd": {
"kind": "e8",
"after": "8b4dfc5f5e33cd5be836a335",
"prev": [
"0x6f416dd7",
"push dword ptr [ebp - 0x9c]"
],
"host": "0x6f416c90",
"how": "outermost"
},
"0x6f417031": {
"kind": "e8",
"after": "8b4dfc5f5e33cd5be8e2a035",
"prev": [
"0x6f417030",
"push eax"
],
"host": "0x6f416c90",
"how": "outermost"
},
"0x6f4173a4": {
"kind": "e8",
"after": "5f5e5b8b4dfc33cde86f9d35",
"prev": [
"0x6f41739e",
"push dword ptr [ebp - 0x88]"
],
"host": "0x6f416c90",
"how": "outermost"
},
"0x6f4173de": {
"kind": "e8",
"after": "5f5e5b8b4dfc33cde8359d35",
"prev": [
"0x6f4173d8",
"push dword ptr [ebp - 0x88]"
],
"host": "0x6f416c90",
"how": "outermost"
},
"0x6f4178bf": {
"kind": "e8",
"after": "8b4dfc5f5e33cd5be8549835",
"prev": [
"0x6f4178bd",
"mov edx, ebx"
],
"host": "0x6f4177c0",
"how": "outermost"
},
"0x6f47f32a": {
"kind": "e8",
"after": "8b550833c957e81694edff5e",
"prev": [
"0x6f47f328",
"mov edi, eax"
],
"host": "0x6f47f2c0",
"how": "outermost"
},
"0x6f4d0bae": {
"kind": "e8",
"after": "8b55088b8d74ffffff57e88e",
"prev": [
"0x6f4d0bad",
"push esi"
],
"host": "0x6f4d0ae0",
"how": "outermost"
},
"0x6f50710f": {
"kind": "e8",
"after": "ffb570ffffffbaed000d008b",
"prev": [
"0x6f50710d",
"mov ecx, ebx"
],
"host": "0x6f506fc0",
"how": "outermost"
},
"0x6f50719a": {
"kind": "e8",
"after": "57ba07000d0033c9e8a415e5",
"prev": [
"0x6f507198",
"mov edi, eax"
],
"host": "0x6f507140",
"how": "outermost"
},
"0x6f50d544": {
"kind": "e8",
"after": "5f5e5b8b4dfc33cde8cf3b26",
"prev": [
"0x6f50d543",
"push eax"
],
"host": "0x6f50d3f0",
"how": "outermost"
},
"0x6f50d617": {
"kind": "e8",
"after": "5f5e5b8b4dfc33cde8fc3a26",
"prev": [
"0x6f50d616",
"push eax"
],
"host": "0x6f50d3f0",
"how": "outermost"
},
"0x6f50d69f": {
"kind": "e8",
"after": "8b9530fdffff8b8d38fdffff",
"prev": [
"0x6f50d699",
"mov dword ptr [ebp - 0x2c8], ecx"
],
"host": "0x6f50d3f0",
"how": "outermost"
},
"0x6f54b994": {
"kind": "e8",
"after": "8b55088bcb57e8accde0ff5f",
"prev": [
"0x6f54b992",
"mov ecx, ebx"
],
"host": "0x6f54b920",
"how": "outermost"
},
"0x6f54bb3c": {
"kind": "e8",
"after": "8b4dfc5e5f33cd5be8d75522",
"prev": [
"0x6f54bb36",
"push dword ptr [ebp - 0x98]"
],
"host": "0x6f54b9b0",
"how": "outermost"
},
"0x6f590608": {
"kind": "e8",
"after": "5f5b8b4dfc33cde80c0b1e00",
"prev": [
"0x6f590602",
"push dword ptr [ebp - 0x90]"
],
"host": "0x6f590530",
"how": "outermost"
},
"0x6f590675": {
"kind": "e8",
"after": "5f5b8b4dfc33cde89f0a1e00",
"prev": [
"0x6f59066f",
"push dword ptr [ebp - 0x90]"
],
"host": "0x6f590530",
"how": "outermost"
},
"0x6f5907ec": {
"kind": "e8",
"after": "5f5b8b4dfc33cde828091e00",
"prev": [
"0x6f5907e6",
"push dword ptr [ebp - 0x90]"
],
"host": "0x6f5906b0",
"how": "outermost"
},
"0x6f590837": {
"kind": "e8",
"after": "8b4dfc5f33cd5be8dd081e00",
"prev": [
"0x6f590831",
"push dword ptr [ebp - 0x90]"
],
"host": "0x6f5906b0",
"how": "outermost"
},
"0x6f5e1ada": {
"kind": "e8",
"after": "8b550833c957e8666cd7ff5e",
"prev": [
"0x6f5e1ad8",
"mov edi, eax"
],
"host": "0x6f5e1a60",
"how": "outermost"
},
"0x6f62cee5": {
"kind": "e8",
"after": "8b55088b8d6cffffff57e857",
"prev": [
"0x6f62cedf",
"push dword ptr [ebp - 0x88]"
],
"host": "0x6f62cd50",
"how": "outermost"
},
"0x6f62d120": {
"kind": "e8",
"after": "8b4dfc5f5e33cd5be8f33f14",
"prev": [
"0x6f62d11a",
"mov ecx, dword ptr [ebp - 0x288]"
],
"host": "0x6f62cf10",
"how": "outermost"
},
"0x6f66d909": {
"kind": "e8",
"after": "8b75bc8d459c508bce8b06ff",
"prev": [
"0x6f66d907",
"xor ecx, ecx"
],
"host": "0x6f66c930",
"how": "outermost"
},
"0x6f673fce": {
"kind": "e8",
"after": "8b7de88bcfe813a6ffff85c0",
"prev": [
"0x6f673fcc",
"xor ecx, ecx"
],
"host": "0x6f673c30",
"how": "outermost"
}
}
},
"0x6f3648f0": {
"e8": [
"0x6f3f7355",
"0x6f404606",
"0x6f5b3040"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3f7355": {
"kind": "e8",
"after": "8b45088b8e9400000089088b",
"prev": [
"0x6f3f7354",
"push eax"
],
"host": "0x6f3f7340",
"how": "outermost"
},
"0x6f404606": {
"kind": "e8",
"after": "8b75088b879400000089068b",
"prev": [
"0x6f404605",
"push eax"
],
"host": "0x6f4045a0",
"how": "outermost"
},
"0x6f5b3040": {
"kind": "e8",
"after": "f64320088db3180100008b83",
"prev": [
"0x6f5b303f",
"push eax"
],
"host": "0x6f5b3030",
"how": "outermost"
}
}
},
"0x6f3ada70": {
"e8": [
"0x6f38d9f6",
"0x6f39258a",
"0x6f39266a",
"0x6f39269a",
"0x6f3927aa",
"0x6f3acc59"
],
"e9": [],
"dw": {},
"windows": {
"0x6f38d9f6": {
"kind": "e8",
"after": "5e5dc20c008b8638010000f6",
"prev": [
"0x6f38d9f0",
"jne 0x6f38dad1"
],
"host": "0x6f38d9e0",
"how": "outermost"
},
"0x6f39258a": {
"kind": "e8",
"after": "6a008bcee828d301005ec3cc",
"prev": [
"0x6f392588",
"mov ecx, esi"
],
"host": "0x6f392570",
"how": "outermost"
},
"0x6f39266a": {
"kind": "e8",
"after": "6a008bcee848d201005ec3cc",
"prev": [
"0x6f392668",
"mov ecx, esi"
],
"host": "0x6f392650",
"how": "outermost"
},
"0x6f39269a": {
"kind": "e8",
"after": "6a008bcee818d201005ec3cc",
"prev": [
"0x6f392698",
"mov ecx, esi"
],
"host": "0x6f392680",
"how": "outermost"
},
"0x6f3927aa": {
"kind": "e8",
"after": "6a008bcee808d101005ec3cc",
"prev": [
"0x6f3927a8",
"mov ecx, esi"
],
"host": "0x6f392790",
"how": "outermost"
},
"0x6f3acc59": {
"kind": "e8",
"after": "5dc20400cccccccccccccccc",
"prev": [
"0x6f3acc57",
"jne 0x6f3acc5e"
],
"host": "0x6f3acc50",
"how": "outermost"
}
}
},
"0x6f3af8c0": {
"e8": [
"0x6f38d831",
"0x6f38da0e",
"0x6f392593",
"0x6f392673",
"0x6f3926a3",
"0x6f3927b3",
"0x6f3aa3c9",
"0x6f3b572d",
"0x6f3b5a6a",
"0x6f3b5b0e",
"0x6f3b5db9"
],
"e9": [],
"dw": {},
"windows": {
"0x6f38d831": {
"kind": "e8",
"after": "8b4dd085c90f85a80000008b",
"prev": [
"0x6f38d82f",
"mov ecx, esi"
],
"host": "0x6f38d800",
"how": "outermost"
},
"0x6f38da0e": {
"kind": "e8",
"after": "8b4d0c5785c975578bbe3c01",
"prev": [
"0x6f38da0c",
"push 1"
],
"host": "0x6f38d9e0",
"how": "outermost"
},
"0x6f392593": {
"kind": "e8",
"after": "5ec3cccccccccccc568bf18b",
"prev": [
"0x6f392591",
"mov ecx, esi"
],
"host": "0x6f392570",
"how": "outermost"
},
"0x6f392673": {
"kind": "e8",
"after": "5ec3cccccccccccc568bf18b",
"prev": [
"0x6f392671",
"mov ecx, esi"
],
"host": "0x6f392650",
"how": "outermost"
},
"0x6f3926a3": {
"kind": "e8",
"after": "5ec3cccccccccccc558bec8b",
"prev": [
"0x6f3926a1",
"mov ecx, esi"
],
"host": "0x6f392680",
"how": "outermost"
},
"0x6f3927b3": {
"kind": "e8",
"after": "5ec3cccccccccccc8b4160c1",
"prev": [
"0x6f3927b1",
"mov ecx, esi"
],
"host": "0x6f392790",
"how": "outermost"
},
"0x6f3aa3c9": {
"kind": "e8",
"after": "8b8e24010000e8076c2b005b",
"prev": [
"0x6f3aa3c7",
"mov ecx, esi"
],
"host": "0x6f3aa260",
"how": "outermost"
},
"0x6f3b572d": {
"kind": "e8",
"after": "8bbe3c0100008b8fa0060000",
"prev": [
"0x6f3b572b",
"mov ecx, esi"
],
"host": "0x6f3b56c0",
"how": "outermost"
},
"0x6f3b5a6a": {
"kind": "e8",
"after": "8b7d0c8b473085c075078bcf",
"prev": [
"0x6f3b5a68",
"mov esi, ecx"
],
"host": "0x6f3b5a60",
"how": "outermost"
},
"0x6f3b5b0e": {
"kind": "e8",
"after": "8b7d0c8b9b3c01000085ff74",
"prev": [
"0x6f3b5b0b",
"mov dword ptr [ebp - 4], ebx"
],
"host": "0x6f3b5b00",
"how": "outermost"
},
"0x6f3b5db9": {
"kind": "e8",
"after": "8bb73c0100008b8ea0060000",
"prev": [
"0x6f3b5db7",
"mov edi, ecx"
],
"host": "0x6f3b5db0",
"how": "outermost"
}
}
},
"0x6f3d8320": {
"e8": [
"0x6f41316f",
"0x6f54b482",
"0x6f54cbfa"
],
"e9": [],
"dw": {},
"windows": {
"0x6f41316f": {
"kind": "e8",
"after": "5e5dc20800cccccccccccccc",
"prev": [
"0x6f41316d",
"mov ecx, esi"
],
"host": "0x6f413110",
"how": "outermost"
},
"0x6f54b482": {
"kind": "e8",
"after": "5f5e5b5dc20800ccccc20800",
"prev": [
"0x6f54b480",
"mov ecx, esi"
],
"host": "0x6f54b400",
"how": "outermost"
},
"0x6f54cbfa": {
"kind": "e8",
"after": "5e5dc20400cccccccccccccc",
"prev": [
"0x6f54cbf5",
"push 0xd0007"
],
"host": "0x6f54cbb0",
"how": "outermost"
}
}
},
"0x6f3ef9c0": {
"e8": [
"0x6f41261d"
],
"e9": [],
"dw": {},
"windows": {
"0x6f41261d": {
"kind": "e8",
"after": "8bd885db7469576a00bacc81",
"prev": [
"0x6f41261a",
"mov dword ptr [ebp - 8], esi"
],
"host": "0x6f412600",
"how": "outermost"
}
}
},
"0x6f3efa80": {
"e8": [
"0x6f3d832b",
"0x6f412610"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3d832b": {
"kind": "e8",
"after": "8b338bf8b8030000008d97f9",
"prev": [
"0x6f3d8329",
"mov ebx, ecx"
],
"host": "0x6f3d8320",
"how": "outermost"
},
"0x6f412610": {
"kind": "e8",
"after": "8bf08bcb568975f8e89ed3fd",
"prev": [
"0x6f41260d",
"mov dword ptr [ebp - 4], ebx"
],
"host": "0x6f412600",
"how": "outermost"
}
}
},
"0x6f3fb060": {
"e8": [
"0x6f3dad11",
"0x6f3dc708",
"0x6f41581a"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3dad11": {
"kind": "e8",
"after": "8b7508f7d8508bcee8ed2de6",
"prev": [
"0x6f3dad0f",
"mov ecx, edi"
],
"host": "0x6f3dac10",
"how": "known"
},
"0x6f3dc708": {
"kind": "e8",
"after": "8b5d088bf08d4b50e846d1c5",
"prev": [
"0x6f3dc707",
"push esi"
],
"host": "0x6f3dc700",
"how": "outermost"
},
"0x6f41581a": {
"kind": "e8",
"after": "508d857cffffff8bd7508d85",
"prev": [
"0x6f415818",
"mov ecx, esi"
],
"host": "0x6f4156c0",
"how": "known"
}
}
},
"0x6f404740": {
"e8": [
"0x6f3dad2b",
"0x6f3dc73f",
"0x6f415812"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3dad2b": {
"kind": "e8",
"after": "f7d88bce50e8162ee6ff578b",
"prev": [
"0x6f3dad29",
"mov ecx, edi"
],
"host": "0x6f3dac10",
"how": "known"
},
"0x6f3dc73f": {
"kind": "e8",
"after": "8d4b608bf0e812d1c5ff8bc8",
"prev": [
"0x6f3dc73c",
"mov ecx, dword ptr [ebp + 0xc]"
],
"host": "0x6f3dc700",
"how": "outermost"
},
"0x6f415812": {
"kind": "e8",
"after": "508bcee84158feff508d857c",
"prev": [
"0x6f415810",
"mov ecx, esi"
],
"host": "0x6f4156c0",
"how": "known"
}
}
},
"0x6f40f5f0": {
"e8": [
"0x6f3db1f8",
"0x6f40f5ce",
"0x6f4186f7",
"0x6f89bb94"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3db1f8": {
"kind": "e8",
"after": "508bcfe80ba203008d45ec8b",
"prev": [
"0x6f3db1f6",
"mov edx, esi"
],
"host": "0x6f3db030",
"how": "outermost"
},
"0x6f40f5ce": {
"kind": "e8",
"after": "8bc8e85639c4ff5f5b5e8be5",
"prev": [
"0x6f40f5cb",
"lea ecx, [ebp + 8]"
],
"host": "0x6f40f550",
"how": "known"
},
"0x6f4186f7": {
"kind": "e8",
"after": "eb118bcfe87b5f23008d4de4",
"prev": [
"0x6f4186f4",
"lea ecx, [ebp + 8]"
],
"host": "0x6f4184a0",
"how": "outermost"
},
"0x6f89bb94": {
"kind": "e8",
"after": "8bc8e890737bff8b4df46489",
"prev": [
"0x6f89bb91",
"lea ecx, [ebp + 8]"
],
"host": "0x6f89ba40",
"how": "known"
}
}
},
"0x6f412600": {
"e8": [
"0x6f415891",
"0x6f416444",
"0x6f416714",
"0x6f5906eb"
],
"e9": [],
"dw": {},
"windows": {
"0x6f415891": {
"kind": "e8",
"after": "5e5b8b4dfc33cde883b83500",
"prev": [
"0x6f415890",
"push ebx"
],
"host": "0x6f415850",
"how": "outermost"
},
"0x6f416444": {
"kind": "e8",
"after": "5f5e8b4dfc33cde8d0ac3500",
"prev": [
"0x6f416443",
"push esi"
],
"host": "0x6f416400",
"how": "known"
},
"0x6f416714": {
"kind": "e8",
"after": "5f5b8b4dfc33cde800aa3500",
"prev": [
"0x6f416713",
"push ebx"
],
"host": "0x6f4166d0",
"how": "outermost"
},
"0x6f5906eb": {
"kind": "e8",
"after": "5f5b8b4dfc33cde8290a1e00",
"prev": [
"0x6f5906ea",
"push edi"
],
"host": "0x6f5906b0",
"how": "outermost"
}
}
},
"0x6f57b800": {
"e8": [
"0x6f54f0b7",
"0x6f5509ff",
"0x6f55c08f",
"0x6f568a75"
],
"e9": [],
"dw": {},
"windows": {
"0x6f54f0b7": {
"kind": "e8",
"after": "8bd88bc8e82b29adff8bd38d",
"prev": [
"0x6f54f0b0",
"mov dword ptr [ebp - 4], 1"
],
"host": "0x6f54f080",
"how": "outermost"
},
"0x6f5509ff": {
"kind": "e8",
"after": "8b138bcb8bf0ff521c8bd68b",
"prev": [
"0x6f5509fd",
"je 0x6f550a1e"
],
"host": "0x6f5509c0",
"how": "outermost"
},
"0x6f55c08f": {
"kind": "e8",
"after": "8b178bcf8bf0ff521c8bd68b",
"prev": [
"0x6f55c08d",
"je 0x6f55c0ae"
],
"host": "0x6f55c080",
"how": "outermost"
},
"0x6f568a75": {
"kind": "e8",
"after": "8bf88bc8e86d8fabff8bd78d",
"prev": [
"0x6f568a73",
"mov ebx, ecx"
],
"host": "0x6f568a60",
"how": "outermost"
}
}
},
"0x6f5bb1f0": {
"e8": [
"0x6f5b3739",
"0x6f5d2767"
],
"e9": [],
"dw": {},
"windows": {
"0x6f5b3739": {
"kind": "e8",
"after": "8b4dfc5f5e33cd5be8dad91b",
"prev": [
"0x6f5b3737",
"mov ecx, edi"
],
"host": "0x6f5b3100",
"how": "outermost"
},
"0x6f5d2767": {
"kind": "e8",
"after": "b8010000005e5dc20400518b",
"prev": [
"0x6f5d2765",
"mov ecx, esi"
],
"host": "0x6f5d2640",
"how": "known"
}
}
},
"0x6f5cd9f0": {
"e8": [
"0x6f5bb229"
],
"e9": [],
"dw": {},
"windows": {
"0x6f5bb229": {
"kind": "e8",
"after": "85f67e64ba32000000684882",
"prev": [
"0x6f5bb228",
"push eax"
],
"host": "0x6f5bb1f0",
"how": "outermost"
}
}
},
"0x6f652620": {
"e8": [
"0x6f3dd0c8",
"0x6f3dd138",
"0x6f3fa0f2",
"0x6f40c0f2",
"0x6f477b5d",
"0x6f477ce1",
"0x6f4a0d7e",
"0x6f5e2503",
"0x6f5e2e4c",
"0x6f6b0694",
"0x6f6b07a4",
"0x6f6b08b4"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3dd0c8": {
"kind": "e8",
"after": "8be55dc21000cccccccccccc",
"prev": [
"0x6f3dd0c7",
"push eax"
],
"host": "0x6f3dd0a0",
"how": "outermost"
},
"0x6f3dd138": {
"kind": "e8",
"after": "5f5e8be55dc35f33c05e8be5",
"prev": [
"0x6f3dd137",
"push eax"
],
"host": "0x6f3dd0e0",
"how": "outermost"
},
"0x6f3fa0f2": {
"kind": "e8",
"after": "85c074178b4d08f30f7e45e4",
"prev": [
"0x6f3fa0f1",
"push eax"
],
"host": "0x6f3fa010",
"how": "outermost"
},
"0x6f40c0f2": {
"kind": "e8",
"after": "8bce85c0740e57ff7508e85a",
"prev": [
"0x6f40c0f1",
"push eax"
],
"host": "0x6f40c050",
"how": "known"
},
"0x6f477b5d": {
"kind": "e8",
"after": "85c0751e6a00538bcee8a04f",
"prev": [
"0x6f477b5c",
"push eax"
],
"host": "0x6f476f80",
"how": "outermost"
},
"0x6f477ce1": {
"kind": "e8",
"after": "85c0751f6a006a008bcee85b",
"prev": [
"0x6f477ce0",
"push eax"
],
"host": "0x6f476f80",
"how": "outermost"
},
"0x6f4a0d7e": {
"kind": "e8",
"after": "85c0750e5f5eb8ba0000005b",
"prev": [
"0x6f4a0d7c",
"mov ecx, eax"
],
"host": "0x6f4a0d30",
"how": "outermost"
},
"0x6f5e2503": {
"kind": "e8",
"after": "85c00f84fe010000f7472000",
"prev": [
"0x6f5e2502",
"push eax"
],
"host": "0x6f5e2440",
"how": "outermost"
},
"0x6f5e2e4c": {
"kind": "e8",
"after": "85c074078bcbe824a2ffff5f",
"prev": [
"0x6f5e2e49",
"mov dword ptr [ebp - 8], esi"
],
"host": "0x6f5e2e10",
"how": "outermost"
},
"0x6f6b0694": {
"kind": "e8",
"after": "85c07491578d4d08e8ea8fb0",
"prev": [
"0x6f6b0693",
"push eax"
],
"host": "0x6f6b0600",
"how": "outermost"
},
"0x6f6b07a4": {
"kind": "e8",
"after": "85c07491578d4d08e8da8eb0",
"prev": [
"0x6f6b07a3",
"push eax"
],
"host": "0x6f6b0710",
"how": "outermost"
},
"0x6f6b08b4": {
"kind": "e8",
"after": "85c07491578d4d08e8ca8db0",
"prev": [
"0x6f6b08b3",
"push eax"
],
"host": "0x6f6b0820",
"how": "outermost"
}
}
},
"0x6f6854e0": {
"e8": [
"0x6f3f7acb",
"0x6f3f7b09",
"0x6f3f9ed6",
"0x6f41aee4",
"0x6f41afff",
"0x6f481494",
"0x6f54d6b9",
"0x6f54d8cc",
"0x6f5e2a0c",
"0x6f6672c9",
"0x6f69d4c6",
"0x6f69da6f"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3f7acb": {
"kind": "e8",
"after": "8b45088be55dc20400cccccc",
"prev": [
"0x6f3f7ac8",
"mov ecx, dword ptr [ebp + 8]"
],
"host": "0x6f3f7a90",
"how": "outermost"
},
"0x6f3f7b09": {
"kind": "e8",
"after": "8b4508f30f6f45e0f30f7f00",
"prev": [
"0x6f3f7b06",
"lea ecx, [ebp - 0x20]"
],
"host": "0x6f3f7ae0",
"how": "outermost"
},
"0x6f3f9ed6": {
"kind": "e8",
"after": "8b4508f30f6f45e0f30f7f00",
"prev": [
"0x6f3f9ed5",
"push edx"
],
"host": "0x6f3f9ea0",
"how": "outermost"
},
"0x6f41aee4": {
"kind": "e8",
"after": "f30f6f45bc8d4dd4f30f7f45",
"prev": [
"0x6f41aee1",
"push dword ptr [esi + 0x38]"
],
"host": "0x6f41ae40",
"how": "outermost"
},
"0x6f41afff": {
"kind": "e8",
"after": "8d4dd0c78304010000000000",
"prev": [
"0x6f41aff9",
"push dword ptr [ebx + 0x104]"
],
"host": "0x6f41af40",
"how": "outermost"
},
"0x6f481494": {
"kind": "e8",
"after": "f30f6f45b88d4dd0f30f7f45",
"prev": [
"0x6f481491",
"push dword ptr [esi + 0x38]"
],
"host": "0x6f4813d0",
"how": "outermost"
},
"0x6f54d6b9": {
"kind": "e8",
"after": "f30f6f45b08d4dc8f30f7f45",
"prev": [
"0x6f54d6b6",
"push dword ptr [esi + 0x38]"
],
"host": "0x6f54d610",
"how": "outermost"
},
"0x6f54d8cc": {
"kind": "e8",
"after": "f30f6f45a88d4dc0f30f7f45",
"prev": [
"0x6f54d8c9",
"push dword ptr [esi + 0x38]"
],
"host": "0x6f54d7c0",
"how": "outermost"
},
"0x6f5e2a0c": {
"kind": "e8",
"after": "f30f6f45b08d4dc8f30f7f45",
"prev": [
"0x6f5e2a09",
"push dword ptr [esi + 0x38]"
],
"host": "0x6f5e2960",
"how": "outermost"
},
"0x6f6672c9": {
"kind": "e8",
"after": "8b4508f30f6f45e0f30f7f00",
"prev": [
"0x6f6672c8",
"push edx"
],
"host": "0x6f667290",
"how": "outermost"
},
"0x6f69d4c6": {
"kind": "e8",
"after": "f30f6f85a8fdffff0fb74318",
"prev": [
"0x6f69d4c3",
"push dword ptr [ebx + 0x30]"
],
"host": "0x6f69d360",
"how": "outermost"
},
"0x6f69da6f": {
"kind": "e8",
"after": "f30f6f85acfdffff0fb74318",
"prev": [
"0x6f69da6c",
"push dword ptr [ebx + 0x30]"
],
"host": "0x6f69d910",
"how": "outermost"
}
}
}
},
"out4": {
"0x6f0219f0": {
"bytes": 97,
"insns": 43,
"boundary": "ret+cc(12)",
"head8": "558bec5156894dfc",
"sha": "9b683daf800aeb97c70837822c08ab293a6db6f03440f1b43670d805c6a2b1c6",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0169.md",
"docs\\evidence\\e0178.md",
"docs\\evidence\\e0211.md"
],
"prior_join": true
},
"0x6f02a380": {
"bytes": 142,
"insns": 60,
"boundary": "ret+cc(2)",
"head8": "558bec83ec085356",
"sha": "5975cc392833b742050a6bcba370cec0b846b45ec5678cbeb7a6747b67c5dee3",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0124.md",
"docs\\evidence\\e0125.md",
"docs\\evidence\\e0211.md"
],
"prior_join": true
},
"0x6f02a4b0": {
"bytes": 164,
"insns": 70,
"boundary": "ret+cc(12)",
"head8": "558bec83ec085356",
"sha": "016cdba8f969776945280500bcbf1761e8938d912aacd82e730a9b0cddff2bb8",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0240.md",
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0257.md"
],
"prior_join": true
},
"0x6f02fbf0": {
"bytes": 33,
"insns": 11,
"boundary": "ret+cc(12)",
"head8": "81fa6167612b7413",
"sha": "ce5f4193c9ac027ce94102cf9e82301ea6832feae1515258893fbe038027754d",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0169.md",
"docs\\evidence\\e0197.md",
"docs\\evidence\\e0211.md"
],
"prior_join": true
},
"0x6f037350": {
"bytes": 110,
"insns": 47,
"boundary": "ret+cc(2)",
"head8": "53568b35a840be6f",
"sha": "5c1839d5a77260ce08d058d5f901920b1c86ce0a045bc1a0c97e0f13039efcb4",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0178.md",
"docs\\evidence\\e0192.md",
"docs\\evidence\\e0209.md"
],
"prior_join": true
},
"0x6f038ae0": {
"bytes": 49,
"insns": 18,
"boundary": "ret+cc(12)",
"head8": "8b51108b490ce865",
"sha": "b26c7f2be5f850676a80574cb424ac288d4beca54f2298d713f9330887c07311",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0169.md",
"docs\\evidence\\e0231.md",
"docs\\evidence\\e0250.md"
],
"prior_join": true
},
"0x6f038b20": {
"bytes": 103,
"insns": 29,
"boundary": "ret+cc(9)",
"head8": "558bec568bf2ba01",
"sha": "0809513dbfbe05ba0930e0e78663269fc829a91e6c6f9d54a9d43910336b333b",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0169.md",
"docs\\evidence\\e0211.md",
"docs\\evidence\\e0213.md"
],
"prior_join": true
},
"0x6f03aeb0": {
"bytes": 121,
"insns": 45,
"boundary": "ret+cc(7)",
"head8": "558bec515356578b",
"sha": "24980fcc243a5410ca79e09d50954119bf661c9a044a49fec96ff9cd53a7f559",
"term": "ret 0x18",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0242.md",
"docs\\evidence\\e0247.md",
"docs\\evidence\\e0248.md"
],
"prior_join": false
},
"0x6f03b720": {
"bytes": 40,
"insns": 13,
"boundary": "ret+cc(8)",
"head8": "558bec568b750856",
"sha": "2e76a0c10327a244d7e5e89a5a570faed2d471b55ab65f56d3f0733e7b1a9222",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0231.md",
"docs\\evidence\\e0247.md"
],
"prior_join": true
},
"0x6f0434f0": {
"bytes": 59,
"insns": 20,
"boundary": "ret+cc(5)",
"head8": "568bf18b460c85c0",
"sha": "ef0017b5a364d55d9175e13b342d3c3be21c2c561784de74467adbaf17a542ef",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0209.md",
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0231.md"
],
"prior_join": true
},
"0x6f043700": {
"bytes": 217,
"insns": 76,
"boundary": "ret+cc(7)",
"head8": "558bec6aff68a204",
"sha": "4dc74488818f0c559eb08d3861032e498a8a8fd6d9dfc6259843a4d7a8093e0e",
"term": "ret 0x14",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0231.md",
"docs\\evidence\\e0247.md"
],
"prior_join": true
},
"0x6f044150": {
"bytes": 27,
"insns": 11,
"boundary": "ret+cc(5)",
"head8": "8b51048b09e8f631",
"sha": "8d8ddceb27044ae9fd7c8ffa88a7b0eb21c49ff8b6bdd46b2947edd6d11bae5d",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0169.md",
"docs\\evidence\\e0172.md",
"docs\\evidence\\e0213.md"
],
"prior_join": true
},
"0x6f04efb0": {
"bytes": 27,
"insns": 12,
"boundary": "ret+cc(5)",
"head8": "568bf18b0d2886bb",
"sha": "052efea68c933b58d7349ffa7492dd6f5d18b832fa46043439bfc261fb4dbb4a",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0102.md",
"docs\\evidence\\e0109.md",
"docs\\evidence\\e0121.md"
],
"prior_join": true
},
"0x6f050a40": {
"bytes": 97,
"insns": 32,
"boundary": "ret+cc(12)",
"head8": "558bec6aff68d30a",
"sha": "8f924b59255762bada241ae6132e292f0e3400d37bbe4146151933932ee37aeb",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0061.md",
"docs\\evidence\\e0211.md",
"docs\\evidence\\e0246.md"
],
"prior_join": false
},
"0x6f051310": {
"bytes": 88,
"insns": 37,
"boundary": "ret+cc(8)",
"head8": "558bec56578b7d08",
"sha": "3e853631b85e82c5e05f2025716f25442711cdac34fcdd966d5d23a0b2dc7569",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0060.md",
"docs\\evidence\\e0061.md",
"docs\\evidence\\e0085.md"
],
"prior_join": false
},
"0x6f0527e0": {
"bytes": 203,
"insns": 78,
"boundary": "ret+cc(5)",
"head8": "558bec8b4508538b",
"sha": "6a25acc3738ebef14776e129dc491710fb92843947fd30b4f7754ebf8db02cb5",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0134.md",
"docs\\evidence\\e0211.md",
"docs\\evidence\\e0213.md"
],
"prior_join": true
},
"0x6f0529d0": {
"bytes": 274,
"insns": 108,
"boundary": "ret+cc(12)",
"head8": "558bec83ec085356",
"sha": "f970aaef169f28d3d737ba0eb8b94ed25db2e6732a4aff55f6812cbb7f629158",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0134.md",
"docs\\evidence\\e0211.md",
"docs\\evidence\\e0213.md"
],
"prior_join": true
},
"0x6f052af0": {
"bytes": 58,
"insns": 27,
"boundary": "ret+cc(6)",
"head8": "558bec56578bfa8b",
"sha": "bb94f264e8527d01e8e7c087a30702ce79077a6f1b5f71a7fef0b3983e4b285b",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0211.md",
"docs\\evidence\\e0231.md",
"docs\\evidence\\e0240.md"
],
"prior_join": true
},
"0x6f052f30": {
"bytes": 73,
"insns": 31,
"boundary": "ret+cc(7)",
"head8": "568b318bc6c1e817",
"sha": "0c78593fb155516f6cc9f3c6d5ae697e3c6672f19d19536d6b5a5f19e67ccb5b",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0231.md",
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0254.md"
],
"prior_join": true
},
"0x6f053b90": {
"bytes": 85,
"insns": 39,
"boundary": "ret+cc(11)",
"head8": "578bf985d2750689",
"sha": "6d5717d61554660ebe8d1dded68ea432bb49378536fe459ff3431fe1638c2b09",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0134.md",
"docs\\evidence\\e0211.md",
"docs\\evidence\\e0213.md"
],
"prior_join": true
},
"0x6f090b00": {
"bytes": 103,
"insns": 44,
"boundary": "ret+cc(9)",
"head8": "558bec568bf1578b",
"sha": "3d3ad04c09aefa5319331eef9f9537e6aa25ff9b6fe67d4979809f09cd69ceca",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0003.md",
"docs\\evidence\\e0118.md",
"docs\\evidence\\e0121.md"
],
"prior_join": true
},
"0x6f0bf8d0": {
"bytes": 27,
"insns": 11,
"boundary": "ret+cc(5)",
"head8": "568bf1f6467c0174",
"sha": "ac84295fe79fdb12b80af39a42d9d5204894c9187a08a57fa242d01ae60cab8b",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0209.md",
"docs\\evidence\\e0223.md",
"docs\\evidence\\e0328.md"
],
"prior_join": false
},
"0x6f0bfa70": {
"bytes": 27,
"insns": 11,
"boundary": "ret+cc(5)",
"head8": "568bf1f6467c0175",
"sha": "8b4de48ab00273be48561c43e9660505d84d560238d92f431bf72d6f8bee0d63",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0209.md",
"docs\\evidence\\e0223.md",
"docs\\evidence\\e0333.md"
],
"prior_join": false
},
"0x6f0c1020": {
"bytes": 209,
"insns": 64,
"boundary": "ret+cc(12)",
"head8": "558bec568bf18b86",
"sha": "aa87cf2774360a45c76cc67c9f9111977f7e0a270c64c47d3ed5a7f63e5d7cfe",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0111.md",
"docs\\evidence\\e0168.md",
"docs\\evidence\\e0255.md"
],
"prior_join": false
},
"0x6f1012b0": {
"bytes": 59,
"insns": 30,
"boundary": "ret+cc(5)",
"head8": "558beca1b05fbc6f",
"sha": "10e5953b550207c459db1edff5011602a26c4b8e5804b3c830949f44049c2e12",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0169.md",
"docs\\evidence\\e0211.md",
"docs\\evidence\\e0213.md"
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
"0x6f12063a": {
"bytes": 300,
"insns": 52,
"boundary": "ret+cc(10)",
"head8": "ff2584e6946fff25",
"sha": "e3a6e9841f79024d5ea67e21bd3bff1e3120e2fbfc9a31831883ed12cf5bb8a0",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0168.md",
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0246.md"
],
"prior_join": true
},
"0x6f1bfce0": {
"bytes": 45,
"insns": 17,
"boundary": "ret+cc(3)",
"head8": "558becb801000000",
"sha": "4ce9d240ed296bce68076dda2a90db8300984ef54923fd92f19fb4c0da378327",
"term": "ret 0x14",
"docs_zero": true,
"docs_hits": [],
"prior_join": true
},
"0x6f1c0350": {
"bytes": 135,
"insns": 51,
"boundary": "ret+cc(9)",
"head8": "558bec83ec085657",
"sha": "1fcc787962b625d0defbc6ae5a3b09b229437d4eb4c1fd5066d72df64f423b20",
"term": "ret 0x10",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f1c3330": {
"bytes": 14,
"insns": 6,
"boundary": "ret+cc(2)",
"head8": "558bec8b45088b44",
"sha": "89021ca73042b6810528ad3eb4ededeedf2374f31ad3ef94d12c33d227b2337f",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0147.md",
"docs\\evidence\\e0165.md",
"docs\\evidence\\e0172.md"
],
"prior_join": true
},
"0x6f272380": {
"bytes": 7,
"insns": 2,
"boundary": "ret+cc(9)",
"head8": "8b81e0010000c3cc",
"sha": "a96e2a6f327709615258713761fa7d9ecd79de51aee20e3ddf8916b41b965dc0",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0262.md"
],
"prior_join": true
},
"0x6f272610": {
"bytes": 7,
"insns": 2,
"boundary": "ret+cc(9)",
"head8": "8b81f8010000c3cc",
"sha": "d75721ca38e61acb3fe0346d817120cf1805ba35adabe94b6615a2cd66f34750",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0262.md",
"docs\\evidence\\e0264.md"
],
"prior_join": true
},
"0x6f30e9a0": {
"bytes": 29,
"insns": 8,
"boundary": "ret+cc(3)",
"head8": "b90d000000e80606",
"sha": "1c01b1bab5e019abe9c4ccf37e3c3084ea046bc95acead10f907695c7271f7ed",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0177.md",
"docs\\evidence\\e0193.md",
"docs\\evidence\\e0213.md"
],
"prior_join": true
},
"0x6f323f00": {
"bytes": 93,
"insns": 39,
"boundary": "ret+cc(3)",
"head8": "558bec56ff7510ff",
"sha": "6b7c13c84de8169e539219c629d1b8c6946712b4dcab2295767a808757b35c89",
"term": "ret 0xc",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f323fa0": {
"bytes": 46,
"insns": 19,
"boundary": "ret+cc(2)",
"head8": "558bec56578bf98b",
"sha": "be69216b37086f57abb278809d995b4b7b0188876dde3bc383eba052ddd4c7c3",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"prior_join": true
},
"0x6f324700": {
"bytes": 41,
"insns": 18,
"boundary": "ret+cc(7)",
"head8": "8bc2ba14ae986f56",
"sha": "d836dfda0fa001b6f9ad4099cd9932b89f2be54bfe5ca47da717dd775270a281",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f324730": {
"bytes": 70,
"insns": 26,
"boundary": "ret+cc(10)",
"head8": "568bf2bad8ae986f",
"sha": "00fa6058dd88883f173be9fccb15615a8b9b51a3d9c2d3cdd7e1c55f6a51554b",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0313.md"
],
"prior_join": false
},
"0x6f324780": {
"bytes": 41,
"insns": 18,
"boundary": "ret+cc(7)",
"head8": "8bc2ba20ae986f56",
"sha": "685ef8102caf8fe93db3a85c6d8dff5bde2213bb290ce621a5a5d8a9cc80c390",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f326450": {
"bytes": 137,
"insns": 49,
"boundary": "ret+cc(7)",
"head8": "558bec81ec880000",
"sha": "e97e17f79a732004f7d9e8a02279829dc495ae7c0f68f19087482d498fa4b427",
"term": "ret 0x10",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0246.md"
],
"prior_join": false
},
"0x6f326760": {
"bytes": 37,
"insns": 14,
"boundary": "ret+cc(11)",
"head8": "558bec6a00ff7508",
"sha": "9d5b02a9f1bff4ff9acb537a58faedc907e50dae54310486581e6713ac0e909b",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"prior_join": true
},
"0x6f326ba0": {
"bytes": 45,
"insns": 19,
"boundary": "ret+cc(3)",
"head8": "568bf2baf8ac986f",
"sha": "62aa7c62d54ddfb132f649c54b7b76530975bc53ca61a437351a7ecc92215812",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0246.md",
"docs\\evidence\\e0250.md"
],
"prior_join": true
},
"0x6f326bd0": {
"bytes": 85,
"insns": 33,
"boundary": "ret+cc(11)",
"head8": "558bec568bf2bab8",
"sha": "aa1b2d3a1b50c4fb0c7557923aaff1231895e8477f2f3daf3f98268df4d3add6",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f326c30": {
"bytes": 52,
"insns": 20,
"boundary": "ret+cc(12)",
"head8": "568bf2ba7cad986f",
"sha": "1002462a81ae6cdd43b8ccbd427404e7d78758152ae523eb1f52f8bfe408214f",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f326c70": {
"bytes": 85,
"insns": 33,
"boundary": "ret+cc(11)",
"head8": "558bec568bf2bae0",
"sha": "1e1a6d0f01cdcad268e95b8249b3ea28a6daf218fed6cddb80439f2f64a9ac35",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f326cd0": {
"bytes": 52,
"insns": 20,
"boundary": "ret+cc(12)",
"head8": "568bf2ba90ad986f",
"sha": "41bede7352636096caddf146211030f64cac227794c381413353e0cc434db5f6",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f326d10": {
"bytes": 82,
"insns": 33,
"boundary": "ret+cc(12)",
"head8": "558bec568bf2bacc",
"sha": "0daa43a4826cd9fc3e89fd1673310e9bdc4fb2ae71e3e22c2adba801b21f4385",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f326d70": {
"bytes": 82,
"insns": 33,
"boundary": "ret+cc(12)",
"head8": "558bec568bf2baa8",
"sha": "3f2d83858f06dbe447468b092d169041f9a923bc177154531ccd790d68990872",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f327020": {
"bytes": 127,
"insns": 57,
"boundary": "ret+cc(1)",
"head8": "558bec5153568bd9",
"sha": "f2df081192e252abf81f28dc6a3ba8e2922f34d38b8f71cc68d1a56087c47853",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0124.md",
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0223.md"
],
"prior_join": true
},
"0x6f333660": {
"bytes": 225,
"insns": 63,
"boundary": "ret+cc(12)",
"head8": "558bec6aff68d182",
"sha": "c52758b07a3f942bd4f550b9196352d2a21e24060cca8a31547d89a9c67809f0",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0246.md"
],
"prior_join": false
},
"0x6f34dd80": {
"bytes": 108,
"insns": 38,
"boundary": "ret+cc(4)",
"head8": "558bec56ff750c8b",
"sha": "06de3687c94a42b03118abe9484be0698c41fef9d934cb2067ce37bdf78da420",
"term": "ret 0x20",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f34f3a0": {
"bytes": 134,
"insns": 44,
"boundary": "ret+cc(10)",
"head8": "558bec6aff6871a0",
"sha": "6f50ba845cf34472fe7809db0e126eaa831c5f82bfdd04ff20dbfe4f0e88324b",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0127.md",
"docs\\evidence\\e0134.md",
"docs\\evidence\\e0165.md"
],
"prior_join": true
},
"0x6f358750": {
"bytes": 40,
"insns": 20,
"boundary": "ret+cc(8)",
"head8": "558bec56578bf28b",
"sha": "923275af10d6b9d34379a3788bc3299abd1b718db7a807c03d7fe7713c9fb184",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
],
"prior_join": true
},
"0x6f3587b0": {
"bytes": 55,
"insns": 25,
"boundary": "ret+cc(9)",
"head8": "558bec56578bf28b",
"sha": "c62290ea9b2560ccb83cdfeb19059b90815626cdd2dd6bea861438155e3026e2",
"term": "ret 0x18",
"docs_zero": true,
"docs_hits": [],
"prior_join": true
},
"0x6f392650": {
"bytes": 42,
"insns": 13,
"boundary": "ret+cc(6)",
"head8": "568bf18b8e3c0100",
"sha": "9deddffb126eb9ff288d612653d7d3711ed14ea5c00337ea6de52450a715126f",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f392680": {
"bytes": 42,
"insns": 13,
"boundary": "ret+cc(6)",
"head8": "568bf18b8e3c0100",
"sha": "ba5e47b5badd408708b811837cd5dd5f0eee21301bb5b83ca314a557991e6b4e",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f398780": {
"bytes": 105,
"insns": 42,
"boundary": "ret+cc(7)",
"head8": "558bec518b815401",
"sha": "f3cab4d0ec259e8383a9b8c897b68b0fd13337072b766a184a6f8a73611621cb",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
],
"prior_join": false
},
"0x6f398950": {
"bytes": 94,
"insns": 35,
"boundary": "ret+cc(2)",
"head8": "558bec83ec0ca174",
"sha": "0291790949b8eb0753c10be2d79b72726dfca0f5dced89590920b57a6001fe31",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0310.md",
"docs\\evidence\\e0335.md"
],
"prior_join": false
},
"0x6f398dd0": {
"bytes": 117,
"insns": 40,
"boundary": "decode-fail",
"head8": "558bec8b550833c0",
"sha": "72febd0ef46ff7327c059f954db4f47d4f2501876e345075a411fa7634fd8c94",
"term": "cmp dword ptr [edi + 0x16], ebp",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0328.md",
"docs\\evidence\\e0333.md"
],
"prior_join": true
},
"0x6f3b1d20": {
"bytes": 94,
"insns": 31,
"boundary": "ret+cc(2)",
"head8": "558bec568bf18b86",
"sha": "aa4b5d9a4fef3397946b4bf0b8717afc1de647f6036ebc0fbe8f835cd52e415e",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"prior_join": false
},
"0x6f3b45f0": {
"bytes": 53,
"insns": 21,
"boundary": "ret+cc(11)",
"head8": "558bec568bf18b8e",
"sha": "3ca91b9c5f3369362d9474a51af29b288683277e978bdf5f24088f7e59eeff28",
"term": "ret 0x14",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"prior_join": false
},
"0x6f3b4680": {
"bytes": 107,
"insns": 33,
"boundary": "ret+cc(5)",
"head8": "558bec8b4508568b",
"sha": "a3ec3349559c8421cb7ed7c259d8dfa7815745cf184409b183ae9004a42067d8",
"term": "ret 0x14",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f3cdc00": {
"bytes": 309,
"insns": 107,
"boundary": "ret+cc(11)",
"head8": "558bec568b750857",
"sha": "44d6f17812d1472a6eacf06cf5094d5d9c9a2ced933c8361e9659c968e76c451",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0169.md",
"docs\\evidence\\e0310.md",
"docs\\tracks\\tr-battle.md"
],
"prior_join": true
},
"0x6f3ef9c0": {
"bytes": 164,
"insns": 54,
"boundary": "decode-fail",
"head8": "558bec8b4d0833c0",
"sha": "a1685b3e172b4a19864eff181ef402236c2a23618f9cc3590053df3fa0fbc88f",
"term": "outsd dx, dword ptr ds:[esi]",
"docs_zero": true,
"docs_hits": [],
"prior_join": true
},
"0x6f3efa80": {
"bytes": 124,
"insns": 48,
"boundary": "decode-fail",
"head8": "558bec568b750881",
"sha": "35c68fa147782dc5f545b4cc7a079bd27ac82c14d63e88831c74696071e1cde6",
"term": "outsd dx, dword ptr ds:[esi]",
"docs_zero": true,
"docs_hits": [],
"prior_join": true
},
"0x6f3ff2e0": {
"bytes": 316,
"insns": 96,
"boundary": "ret+cc(4)",
"head8": "558bec83ec0c568b",
"sha": "1135abb190acd0908743bb324836fd15b867e130cbd50bf856fc3c30f821e17d",
"term": "ret 0x18",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0257.md",
"docs\\old\\TRACKS-archive-20261123.md"
],
"prior_join": false
},
"0x6f5c61c0": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b863764e52c3cccc",
"sha": "4768c276879561071bb466c10ec5d96fde21c88339778bb50fc1029af09848b6",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f5cd9f0": {
"bytes": 893,
"insns": 237,
"boundary": "ret+cc(3)",
"head8": "558bec6aff689ebe",
"sha": "0625783b3adac2840bbc659f1929e3e72af1c48f4fbe1ea295e7e3fd9e463a8a",
"term": "ret 8",
"docs_zero": true,
"docs_hits": [],
"prior_join": true
},
"0x6f6320b0": {
"bytes": 138,
"insns": 40,
"boundary": "ret+cc(6)",
"head8": "558bec83ec10ff75",
"sha": "60f11f60e7802541b69b8511ec1e08603fba8f7c557976659eeb807604ee8b18",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0134.md",
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0310.md"
],
"prior_join": true
},
"0x6f64e680": {
"bytes": 89,
"insns": 40,
"boundary": "ret+cc(7)",
"head8": "558bec5156894dfc",
"sha": "c7acf8995f2281d1353672f5b841411cc47cf87f94e1a6505d33ba01357ad2bd",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0330.md",
"docs\\evidence\\e0335.md"
],
"prior_join": true
},
"0x6f667a20": {
"bytes": 25,
"insns": 8,
"boundary": "jmp+cc(7)",
"head8": "8b81f001000085c0",
"sha": "f01613589bb23bf09d263ba8ba5ff472ce1618f4d096126ad9305a818b96758e",
"term": "jmp 0x6f667100",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0246.md",
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0278.md"
],
"prior_join": true
},
"0x6f668e40": {
"bytes": 92,
"insns": 40,
"boundary": "ret+cc(4)",
"head8": "558bec5156894dfc",
"sha": "7ab70d93d7e395da0eb9eacdcdf4c09a8906ea191bd5a7565a6d5c6967313683",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0258.md"
],
"prior_join": true
},
"0x6f669fc0": {
"bytes": 89,
"insns": 40,
"boundary": "ret+cc(7)",
"head8": "558bec5156894dfc",
"sha": "b1a182983b17dbe0daafc1721b3a00e83160cb58cc7e2d88f72862a551aeed56",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0330.md"
],
"prior_join": true
},
"0x6f66e710": {
"bytes": 72,
"insns": 25,
"boundary": "ret+cc(8)",
"head8": "568b353842be6fe8",
"sha": "3db17903dd0d8a944c9ec8ab05624fc0139082a1314a42751fce7f3ad9f96794",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"prior_join": true
},
"0x6f66ea60": {
"bytes": 45,
"insns": 17,
"boundary": "ret+cc(3)",
"head8": "558bec8b415ca900",
"sha": "74e1425b2b27419e000c9a74837481f6d86b23c98b7ce4caee873f743118bc6b",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0134.md",
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0223.md"
],
"prior_join": true
},
"0x6f671320": {
"bytes": 89,
"insns": 40,
"boundary": "ret+cc(7)",
"head8": "558bec5156894dfc",
"sha": "543cf8af18d1639fa5783832083cb1b2728579a3400d0a5c6857905bef3864c5",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0330.md"
],
"prior_join": true
},
"0x6f675f30": {
"bytes": 43,
"insns": 16,
"boundary": "ret+cc(5)",
"head8": "568bf1b90d000000",
"sha": "00f35691d8af2114275a82da31c5df29f1ddae722bd378d1d0561e4bd607a1bc",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0253.md",
"docs\\evidence\\e0309.md",
"docs\\evidence\\e0328.md"
],
"prior_join": true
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
"0x6f03b9e0": {
"thiscall": null,
"domains": [
"0xc"
],
"gates": [],
"term": "jmp 0x6f11af10",
"n_calls": 1,
"n_vt": 0
},
"0x6f1b3740": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "jmp 0x6f1b3750",
"n_calls": 0,
"n_vt": 0
},
"0x6f1bfce0": {
"thiscall": "edx",
"domains": [],
"gates": [
[
"0x6f1bfcea",
"test byte ptr [ebp + 0x10], al"
]
],
"term": "ret 0x14",
"n_calls": 1,
"n_vt": 0
},
"0x6f25e410": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 0x18",
"n_calls": 1,
"n_vt": 0
},
"0x6f323090": {
"thiscall": null,
"domains": [
"0x124",
"0x128",
"0xdc",
"0xe0"
],
"gates": [],
"term": "ret",
"n_calls": 3,
"n_vt": 0
},
"0x6f323fa0": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 4",
"n_calls": 2,
"n_vt": 0
},
"0x6f326000": {
"thiscall": null,
"domains": [
"0x224",
"0x228"
],
"gates": [],
"term": "ret",
"n_calls": 1,
"n_vt": 0
},
"0x6f326080": {
"thiscall": null,
"domains": [
"0xe8",
"0xec"
],
"gates": [],
"term": "ret",
"n_calls": 2,
"n_vt": 0
},
"0x6f326760": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 4",
"n_calls": 1,
"n_vt": 0
},
"0x6f326b60": {
"thiscall": null,
"domains": [
"0x274",
"0x278"
],
"gates": [],
"term": "ret",
"n_calls": 1,
"n_vt": 0
},
"0x6f326dd0": {
"thiscall": null,
"domains": [
"0xc"
],
"gates": [
[
"0x6f326e79",
"cmp esi, dword ptr [ebp - 0x88]"
],
[
"0x6f326ef9",
"cmp edi, dword ptr [ebp - 0x88]"
]
],
"term": "ret 8",
"n_calls": 14,
"n_vt": 0
},
"0x6f326fe0": {
"thiscall": null,
"domains": [
"0x25c",
"0x260"
],
"gates": [],
"term": "ret",
"n_calls": 1,
"n_vt": 0
},
"0x6f34ddf0": {
"thiscall": null,
"domains": [
"0x3c8"
],
"gates": [],
"term": "ret 0x1c",
"n_calls": 4,
"n_vt": 0
},
"0x6f34de60": {
"thiscall": null,
"domains": [
"0x3c8"
],
"gates": [],
"term": "ret 0x18",
"n_calls": 4,
"n_vt": 0
},
"0x6f34efc0": {
"thiscall": null,
"domains": [
"0x34",
"0x3c4"
],
"gates": [
[
"0x6f34f01e",
"cmp eax, dword ptr [edi + 0x3b8]"
]
],
"term": "ret 4",
"n_calls": 8,
"n_vt": 0
},
"0x6f34f050": {
"thiscall": null,
"domains": [
"0x34",
"0x3c4"
],
"gates": [
[
"0x6f34f0ae",
"cmp eax, dword ptr [edi + 0x3b8]"
]
],
"term": "ret 4",
"n_calls": 8,
"n_vt": 0
},
"0x6f355be0": {
"thiscall": null,
"domains": [
"0x3c8"
],
"gates": [
[
"0x6f355bfe",
"cmp dword ptr [edi + 0x5c4], 0"
],
[
"0x6f355c08",
"cmp dword ptr [ebp + 0x10], 0"
]
],
"term": "ret 0xc",
"n_calls": 3,
"n_vt": 0
},
"0x6f3587b0": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 0x18",
"n_calls": 2,
"n_vt": 0
},
"0x6f3648f0": {
"thiscall": null,
"domains": [
"0x94",
"0x98",
"0x9c"
],
"gates": [],
"term": "ret 8",
"n_calls": 1,
"n_vt": 1
},
"0x6f3ada70": {
"thiscall": "esi",
"domains": [
"0x134"
],
"gates": [
[
"0x6f3ada79",
"cmp dword ptr [ecx + 0x94], 0"
]
],
"term": "jmp 0x6f3ad8a0",
"n_calls": 0,
"n_vt": 1
},
"0x6f3af8c0": {
"thiscall": null,
"domains": [
"0x10",
"0x12c",
"0x130",
"0x138",
"0x144",
"0x6d0"
],
"gates": [
[
"0x6f3afa6e",
"cmp ch, byte ptr [edi + 0x45]"
],
[
"0x6f3afa72",
"cmp ch, byte ptr [edi + 0x45]"
],
[
"0x6f3afa7a",
"cmp ch, byte ptr [edi - 0x77]"
],
[
"0x6f3afa7e",
"cmp ch, byte ptr [edi - 0x38]"
],
[
"0x6f3afa82",
"cmp ch, byte ptr [edi + 0x2d]"
],
[
"0x6f3afa86",
"cmp ch, byte ptr [edi - 0x34]"
],
[
"0x6f3afab2",
"cmp dword ptr [ebp + 0x10], -1"
],
[
"0x6f3afadb",
"cmp dword ptr [ebp + 0x10], -1"
]
],
"term": "ret 0xc",
"n_calls": 25,
"n_vt": 2
},
"0x6f3d8320": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 0x10",
"n_calls": 1,
"n_vt": 3
},
"0x6f3ef9c0": {
"thiscall": null,
"domains": [],
"gates": [
[
"0x6f3ef9c8",
"cmp ecx, 0xd001a"
],
[
"0x6f3efa11",
"cmp ecx, 0xd01f3"
]
],
"term": "outsd dx, dword ptr ds:[esi]",
"n_calls": 0,
"n_vt": 0
},
"0x6f3efa80": {
"thiscall": null,
"domains": [
"0x30"
],
"gates": [
[
"0x6f3efa87",
"cmp esi, 0xd001a"
],
[
"0x6f3efaa4",
"cmp eax, 0xa"
]
],
"term": "outsd dx, dword ptr ds:[esi]",
"n_calls": 2,
"n_vt": 0
},
"0x6f3fb060": {
"thiscall": null,
"domains": [
"0x30"
],
"gates": [],
"term": "ret",
"n_calls": 18,
"n_vt": 0
},
"0x6f404740": {
"thiscall": null,
"domains": [
"0x30"
],
"gates": [],
"term": "ret",
"n_calls": 18,
"n_vt": 0
},
"0x6f40f5f0": {
"thiscall": null,
"domains": [
"0x30"
],
"gates": [],
"term": "ret",
"n_calls": 14,
"n_vt": 0
},
"0x6f412600": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 4",
"n_calls": 7,
"n_vt": 0
},
"0x6f57b800": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret",
"n_calls": 0,
"n_vt": 0
},
"0x6f5bb1f0": {
"thiscall": null,
"domains": [
"0x12c",
"0x134"
],
"gates": [],
"term": "ret",
"n_calls": 7,
"n_vt": 0
},
"0x6f5cd9f0": {
"thiscall": null,
"domains": [
"0x100",
"0x104",
"0x108",
"0x110",
"0x118",
"0x120",
"0x54",
"0x94",
"0x98",
"0xa0"
],
"gates": [],
"term": "ret 8",
"n_calls": 17,
"n_vt": 4
},
"0x6f652620": {
"thiscall": null,
"domains": [
"0x10"
],
"gates": [
[
"0x6f652631",
"cmp dword ptr [esi + 0x3e0], 0"
],
[
"0x6f65264d",
"test dword ptr [eax + 4], 0x200"
]
],
"term": "ret 0xc",
"n_calls": 2,
"n_vt": 1
},
"0x6f6854e0": {
"thiscall": null,
"domains": [
"0x10",
"0x14",
"0x18",
"0x1c",
"0xc"
],
"gates": [],
"term": "ret 0x18",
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
"r627_note",
"docs/evidence/e0335.md",
"## 增补（CALLEE72-EV"
]
]
}
''')


# ---------- S0 identity ----------
check("S0.dll_sha", dll_sha == PIN["dll_sha"])

C33 = PIN["callees33"]
JB = PIN["join_base"]
build_known()

# ---------- S1 extent re-pin join (33, R627 PIN out3 zero drift) ----------
ok1 = True
for t in C33:
    hv = int(t, 16)
    ins, ext, note = walk(hv)
    p = PIN["bodies"][t]
    j = JB[t]
    if not (len(ins) == p["insns"] == j["insns"] and note == p["boundary"] == j["boundary"]
            and ext[1] - hv == p["bytes"] == j["bytes"]
            and hashlib.sha256(data[v2o(hv): v2o(hv) + p["bytes"]]).hexdigest() == p["sha"] == j["sha"]
            and data[v2o(hv): v2o(hv) + 8].hex() == p["head8"] == j["head8"]):
        ok1 = False
check("S1.extents_33", ok1)

# ---------- S2 full SEQ equality ----------
ok2 = True
for t in C33:
    ins, _, _ = walk(int(t, 16))
    if [[a, s, x] for a, s, x in ins] != PIN["bodies"][t]["seq"]:
        ok2 = False
check("S2.seq_33", ok2)

# ---------- S3 census three channels ----------
ok3 = True
for t in C33:
    c = PIN["census"][t]
    if not (rel_callers(int(t, 16), 0xE8) == c["e8"] and rel_callers(int(t, 16), 0xE9) == c["e9"]
            and dword_hits(int(t, 16)) == c["dw"]):
        ok3 = False
check("S3.census_33", ok3)
check("S3.3587b0.e8_42", len(PIN["census"]["0x6f3587b0"]["e8"]) == 42)
check("S3.25e410.dw_text", PIN["census"]["0x6f25e410"]["dw"] == {".text": [hex(0x6F25E410 + 0)] } or ".text" in PIN["census"]["0x6f25e410"]["dw"])
check("S3.decode_fail_two", PIN["bodies"]["0x6f3ef9c0"]["boundary"] == "decode-fail"
      and PIN["bodies"]["0x6f3efa80"]["boundary"] == "decode-fail")

# ---------- S4 station windows ----------
build_known()
for k, v in PIN["anchor_bodies"].items():
    KNOWN.setdefault(int(k, 16), (v[0], v[1], v[2], v[3]))
ok4 = True
for t in C33:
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

# ---------- S5 fourth-level callees ----------
docs_files = sorted((Path(ROOT) / "docs").rglob("*.md"))
OUTS = PIN["out4"]
ok5 = True
for k, p in OUTS.items():
    hv = int(k, 16)
    ins, ext, note = walk(hv)
    if not (len(ins) == p["insns"] and note == p["boundary"] and ext[1] - hv == p["bytes"]
            and hashlib.sha256(data[v2o(hv): v2o(hv) + p["bytes"]]).hexdigest() == p["sha"]
            and data[v2o(hv): v2o(hv) + 8].hex() == p["head8"]):
        ok5 = False
check("S5.out4_extents", ok5)
zero = [k for k, p in OUTS.items() if not any(
    re.search(k[2:].encode(), f.read_bytes(), re.IGNORECASE) for f in docs_files)]
check("S5.docs_zero_set", sorted(zero) == sorted(k for k, p in OUTS.items() if p["docs_zero"]))
ok5b = True
for t in C33:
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


A("CALLEE33 G0 identity＝Game.dll sha256 " + P["dll_sha"][:16] + "…" + P["dll_sha"][-4:]
  + "＝battle 台账 R628＝R627 节沿留移交①兑现＝三级新登记 callee 33 枚 own-body 逐句展开＝零桥 capstone＋PE 直读 零新 REA job〔查库先行＝33 靶 extent 全 R627 PIN out3 既钉（probe_e0335_callee72_ev.py 机读提取零手抄）＝own-body SEQ 机读层全库零在档空洞成立（python os.walk 逐文件字节检索·两枚 e0335 命中＝R627 自登记行非 own-body）＝四级出站 callee 去重 77 枚归容〕")

A("")
A("== S1 主面 33 枚 own-body 逐句（extent R627 live join 零漂移·机械画像） ==")
for t in C33:
    A("·" + one(t))

A("")
A("== S2 亮点面 ==")
A("E8 大站面＝" + "；".join(f"{t} E8={len(CC[t]['e8'])}" for t in sorted(C33, key=lambda x: -len(CC[x]['e8']))[:6])
  + "＝高度共享 getter/predicate 域（0x6f3587b0 E8 恰 42＝本域最大站面）")
A("jmp 尾跳形＝" + "；".join(f"{t} {B[t]['boundary']}" for t in C33 if B[t]["boundary"].startswith("jmp"))
  + "；decode-fail 边界两件＝0x6f3ef9c0 164B/54＋0x6f3efa80 124B/48（线性解码终止于不可解码字节＝数据混排体·extent/sha 机读承载·如实登记）")
A(".text dword 站＝0x6f25e410 dw {{'.text': 恰 1 站}}＝代码段内 dword 引用（指令内嵌 imm32 形候选·非 vtable 表·如实登记）")
A("大体积＝0x6f5cd9f0 893B/237/0x6f3af8c0 557B/152/0x6f326dd0 324B/104")
A("孪生三对＝0x6f34ddf0/0x6f34de60（102B/100 相邻对）＋0x6f34efc0/0x6f34f050（各 132B/49 相邻对）＋0x6f3fb060/0x6f404740（各 303B/92＝R624 fb230/4910 孪生族第三例）机读如实")

A("")
A("== S3 四级出站 callee 归容（docs 全库 grep·python os.walk 通道） ==")
zc = sorted((k for k, p in P["out4"].items() if p["docs_zero"]), key=lambda x: int(x, 16))
A("33 体出站 callee 去重 77 枚＝docs 零命中新登记面恰 " + str(len(zc)) + " 枚（extent 本刀新钉·登记不展开 own-body 逐句＝域窗沿留）＝"
  + "；".join(f"{k} {p['bytes']}B/{p['insns']} {p['boundary']}" for k, p in sorted(P["out4"].items(), key=lambda x: int(x[0], 16)) if p["docs_zero"]))
A("前刀已钉 join 48 枚（R624/R626/R627 PIN live）＋既档命中引用即闭零重证")

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("33 体身份汇总（机读形）＝0x6f326 系清单域簇（0x6f326000/6080/6760/6b60/6dd0/6fe0 六件相邻·E8 12–14 站面＝可生产清单域 e0256 既档引用系）＋0x6f34d/e/3587 命令栏键域簇（R589 INPUT-EV4 FindButton 命令栏域既档系）等＝域偏移语义/id 业务名 UNPROVEN 不猜")

A("")
A("== 沿留移交（R629 起·按需域窗） ==")
A("①四级新登记 callee " + str(len(zc)) + " 枚 own-body 逐句＝②域词面＝域词窗沿留＝③R622③④⑤＋R623①–④＋R624③④＋R626③④＋R627③④承原样＝**R627 节沿留移交①「三级新登记 callee 33 枚 own-body 逐句」就此闭合（落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_callee33_ev.py（builder .local/callee33-ev-r628/ 不入仓·PIN 自 Game.dll 机械读数＋R627 PIN join 基准机读提取）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"CALLEE33" not in _old:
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
