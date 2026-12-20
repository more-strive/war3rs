# -*- coding: utf-8 -*-
"""BATTLE-CALLEE16-EV probe: battle ledger R631 = R629 leftover-1 = 16 fifth-
level docs-zero callees own-body expansion.

Zero bridge capstone + PE direct read. Zero REA job. Zero execution.
PIN below was machine-read from Game.dll by the builder
(.local/newhost9-ev-r624/gen_probe.py); runtime recomputes everything and compares.
Extent join base = R624 probe PIN (probe_e0335_newhost9_ev.py hosts /
out_callees, 51 entries machine-extracted). Doc joins: e0256 s8.2 / e0308 /
e0340 / e0250 / e0294 / e0330 / e0333 (segment-level prior records).
Usage: python -I probe_e0335_callee16_ev.py [--write|--check]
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
SUMMARY = ROOT + "/evidence/summaries/e0335-callee16-ev.txt"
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
"callees16": [
"0x6f1c0350",
"0x6f323f00",
"0x6f323fa0",
"0x6f324700",
"0x6f324780",
"0x6f326bd0",
"0x6f326c30",
"0x6f326c70",
"0x6f326cd0",
"0x6f326d10",
"0x6f326d70",
"0x6f34dd80",
"0x6f392650",
"0x6f392680",
"0x6f3b4680",
"0x6f5c61c0"
],
"join_base": {
"0x6f1c0350": {
"bytes": 135,
"insns": 51,
"boundary": "ret+cc(9)",
"sha": "1fcc787962b625d0defbc6ae5a3b09b229437d4eb4c1fd5066d72df64f423b20",
"head8": "558bec83ec085657"
},
"0x6f323f00": {
"bytes": 93,
"insns": 39,
"boundary": "ret+cc(3)",
"sha": "6b7c13c84de8169e539219c629d1b8c6946712b4dcab2295767a808757b35c89",
"head8": "558bec56ff7510ff"
},
"0x6f323fa0": {
"bytes": 46,
"insns": 19,
"boundary": "ret+cc(2)",
"sha": "be69216b37086f57abb278809d995b4b7b0188876dde3bc383eba052ddd4c7c3",
"head8": "558bec56578bf98b"
},
"0x6f324700": {
"bytes": 41,
"insns": 18,
"boundary": "ret+cc(7)",
"sha": "d836dfda0fa001b6f9ad4099cd9932b89f2be54bfe5ca47da717dd775270a281",
"head8": "8bc2ba14ae986f56"
},
"0x6f324780": {
"bytes": 41,
"insns": 18,
"boundary": "ret+cc(7)",
"sha": "685ef8102caf8fe93db3a85c6d8dff5bde2213bb290ce621a5a5d8a9cc80c390",
"head8": "8bc2ba20ae986f56"
},
"0x6f326bd0": {
"bytes": 85,
"insns": 33,
"boundary": "ret+cc(11)",
"sha": "aa1b2d3a1b50c4fb0c7557923aaff1231895e8477f2f3daf3f98268df4d3add6",
"head8": "558bec568bf2bab8"
},
"0x6f326c30": {
"bytes": 52,
"insns": 20,
"boundary": "ret+cc(12)",
"sha": "1002462a81ae6cdd43b8ccbd427404e7d78758152ae523eb1f52f8bfe408214f",
"head8": "568bf2ba7cad986f"
},
"0x6f326c70": {
"bytes": 85,
"insns": 33,
"boundary": "ret+cc(11)",
"sha": "1e1a6d0f01cdcad268e95b8249b3ea28a6daf218fed6cddb80439f2f64a9ac35",
"head8": "558bec568bf2bae0"
},
"0x6f326cd0": {
"bytes": 52,
"insns": 20,
"boundary": "ret+cc(12)",
"sha": "41bede7352636096caddf146211030f64cac227794c381413353e0cc434db5f6",
"head8": "568bf2ba90ad986f"
},
"0x6f326d10": {
"bytes": 82,
"insns": 33,
"boundary": "ret+cc(12)",
"sha": "0daa43a4826cd9fc3e89fd1673310e9bdc4fb2ae71e3e22c2adba801b21f4385",
"head8": "558bec568bf2bacc"
},
"0x6f326d70": {
"bytes": 82,
"insns": 33,
"boundary": "ret+cc(12)",
"sha": "3f2d83858f06dbe447468b092d169041f9a923bc177154531ccd790d68990872",
"head8": "558bec568bf2baa8"
},
"0x6f34dd80": {
"bytes": 108,
"insns": 38,
"boundary": "ret+cc(4)",
"sha": "06de3687c94a42b03118abe9484be0698c41fef9d934cb2067ce37bdf78da420",
"head8": "558bec56ff750c8b"
},
"0x6f392650": {
"bytes": 42,
"insns": 13,
"boundary": "ret+cc(6)",
"sha": "9deddffb126eb9ff288d612653d7d3711ed14ea5c00337ea6de52450a715126f",
"head8": "568bf18b8e3c0100"
},
"0x6f392680": {
"bytes": 42,
"insns": 13,
"boundary": "ret+cc(6)",
"sha": "ba5e47b5badd408708b811837cd5dd5f0eee21301bb5b83ca314a557991e6b4e",
"head8": "568bf18b8e3c0100"
},
"0x6f3b4680": {
"bytes": 107,
"insns": 33,
"boundary": "ret+cc(5)",
"sha": "a3ec3349559c8421cb7ed7c259d8dfa7815745cf184409b183ae9004a42067d8",
"head8": "558bec8b4508568b"
},
"0x6f5c61c0": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"sha": "4768c276879561071bb466c10ec5d96fde21c88339778bb50fc1029af09848b6",
"head8": "b863764e52c3cccc"
}
},
"bodies": {
"0x6f1c0350": {
"start": 1864106832,
"end": 1864106967,
"bytes": 135,
"insns": 51,
"boundary": "ret+cc(9)",
"sha": "1fcc787962b625d0defbc6ae5a3b09b229437d4eb4c1fd5066d72df64f423b20",
"head8": "558bec83ec085657",
"term": "ret 0x10",
"r627_join": true,
"seq": [
[
1864106832,
1,
"push ebp"
],
[
1864106833,
2,
"mov ebp, esp"
],
[
1864106835,
3,
"sub esp, 8"
],
[
1864106838,
1,
"push esi"
],
[
1864106839,
1,
"push edi"
],
[
1864106840,
3,
"mov edi, dword ptr [ecx + 0x34]"
],
[
1864106843,
3,
"lea eax, [ebp - 4]"
],
[
1864106846,
3,
"mov ecx, dword ptr [ebp + 0xc]"
],
[
1864106849,
1,
"push eax"
],
[
1864106850,
3,
"lea eax, [ebp - 8]"
],
[
1864106853,
7,
"mov dword ptr [ebp - 8], 0"
],
[
1864106860,
1,
"push eax"
],
[
1864106861,
3,
"lea eax, [ecx + 4]"
],
[
1864106864,
7,
"mov dword ptr [ebp - 4], 0"
],
[
1864106871,
1,
"push eax"
],
[
1864106872,
1,
"push ecx"
],
[
1864106873,
2,
"mov ecx, edi"
],
[
1864106875,
5,
"call 0x6f1ce680"
],
[
1864106880,
3,
"mov eax, dword ptr [ebp - 4]"
],
[
1864106883,
5,
"mov edx, 0xf000"
],
[
1864106888,
3,
"mov ecx, dword ptr [edi + 0x68]"
],
[
1864106891,
3,
"push dword ptr [ebp + 8]"
],
[
1864106894,
2,
"shl eax, cl"
],
[
1864106896,
5,
"mov ecx, 0xfff"
],
[
1864106901,
3,
"add eax, dword ptr [ebp - 8]"
],
[
1864106904,
3,
"lea esi, [eax + eax]"
],
[
1864106907,
3,
"mov eax, dword ptr [edi + 0x2c]"
],
[
1864106910,
4,
"mov ax, word ptr [esi + eax]"
],
[
1864106914,
3,
"and ax, cx"
],
[
1864106917,
2,
"mov ecx, edi"
],
[
1864106919,
3,
"movzx eax, ax"
],
[
1864106922,
1,
"push eax"
],
[
1864106923,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1864106926,
4,
"or dx, word ptr [eax + esi]"
],
[
1864106930,
3,
"movzx eax, dx"
],
[
1864106933,
1,
"push eax"
],
[
1864106934,
5,
"call 0x6f1c3010"
],
[
1864106939,
3,
"mov ecx, dword ptr [ebp + 0x14]"
],
[
1864106942,
1,
"pop edi"
],
[
1864106943,
1,
"pop esi"
],
[
1864106944,
2,
"test ecx, ecx"
],
[
1864106946,
2,
"je 0x6f1c03c6"
],
[
1864106948,
2,
"mov dword ptr [ecx], eax"
],
[
1864106950,
3,
"and eax, dword ptr [ebp + 0x10]"
],
[
1864106953,
2,
"xor ecx, ecx"
],
[
1864106955,
2,
"cmp ecx, eax"
],
[
1864106957,
2,
"sbb eax, eax"
],
[
1864106959,
2,
"neg eax"
],
[
1864106961,
2,
"mov esp, ebp"
],
[
1864106963,
1,
"pop ebp"
],
[
1864106964,
3,
"ret 0x10"
]
],
"out_calls": [
[
1864106875,
"0x6f1ce680"
],
[
1864106934,
"0x6f1c3010"
]
],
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
"0x6f324700": {
"start": 1865565952,
"end": 1865565993,
"bytes": 41,
"insns": 18,
"boundary": "ret+cc(7)",
"sha": "d836dfda0fa001b6f9ad4099cd9932b89f2be54bfe5ca47da717dd775270a281",
"head8": "8bc2ba14ae986f56",
"term": "ret",
"r627_join": true,
"seq": [
[
1865565952,
2,
"mov eax, edx"
],
[
1865565954,
5,
"mov edx, 0x6f98ae14"
],
[
1865565959,
1,
"push esi"
],
[
1865565960,
2,
"mov esi, ecx"
],
[
1865565962,
2,
"mov ecx, eax"
],
[
1865565964,
5,
"call 0x6f322c30"
],
[
1865565969,
2,
"test eax, eax"
],
[
1865565971,
2,
"jne 0x6f324720"
],
[
1865565973,
5,
"mov eax, dword ptr [0x6fbb81d4]"
],
[
1865565978,
2,
"mov dword ptr [esi], eax"
],
[
1865565980,
2,
"mov eax, esi"
],
[
1865565982,
1,
"pop esi"
],
[
1865565983,
1,
"ret"
],
[
1865565984,
3,
"mov eax, dword ptr [eax + 0x6c]"
],
[
1865565987,
2,
"mov dword ptr [esi], eax"
],
[
1865565989,
2,
"mov eax, esi"
],
[
1865565991,
1,
"pop esi"
],
[
1865565992,
1,
"ret"
]
],
"out_calls": [
[
1865565964,
"0x6f322c30"
]
],
"vt_calls": []
},
"0x6f324780": {
"start": 1865566080,
"end": 1865566121,
"bytes": 41,
"insns": 18,
"boundary": "ret+cc(7)",
"sha": "685ef8102caf8fe93db3a85c6d8dff5bde2213bb290ce621a5a5d8a9cc80c390",
"head8": "8bc2ba20ae986f56",
"term": "ret",
"r627_join": true,
"seq": [
[
1865566080,
2,
"mov eax, edx"
],
[
1865566082,
5,
"mov edx, 0x6f98ae20"
],
[
1865566087,
1,
"push esi"
],
[
1865566088,
2,
"mov esi, ecx"
],
[
1865566090,
2,
"mov ecx, eax"
],
[
1865566092,
5,
"call 0x6f322c30"
],
[
1865566097,
2,
"test eax, eax"
],
[
1865566099,
2,
"jne 0x6f3247a0"
],
[
1865566101,
5,
"mov eax, dword ptr [0x6fbe617c]"
],
[
1865566106,
2,
"mov dword ptr [esi], eax"
],
[
1865566108,
2,
"mov eax, esi"
],
[
1865566110,
1,
"pop esi"
],
[
1865566111,
1,
"ret"
],
[
1865566112,
3,
"mov eax, dword ptr [eax + 0x68]"
],
[
1865566115,
2,
"mov dword ptr [esi], eax"
],
[
1865566117,
2,
"mov eax, esi"
],
[
1865566119,
1,
"pop esi"
],
[
1865566120,
1,
"ret"
]
],
"out_calls": [
[
1865566092,
"0x6f322c30"
]
],
"vt_calls": []
},
"0x6f326bd0": {
"start": 1865575376,
"end": 1865575461,
"bytes": 85,
"insns": 33,
"boundary": "ret+cc(11)",
"sha": "aa1b2d3a1b50c4fb0c7557923aaff1231895e8477f2f3daf3f98268df4d3add6",
"head8": "558bec568bf2bab8",
"term": "ret 4",
"r627_join": true,
"seq": [
[
1865575376,
1,
"push ebp"
],
[
1865575377,
2,
"mov ebp, esp"
],
[
1865575379,
1,
"push esi"
],
[
1865575380,
2,
"mov esi, edx"
],
[
1865575382,
5,
"mov edx, 0x6f98adb8"
],
[
1865575387,
5,
"call 0x6f327020"
],
[
1865575392,
2,
"test eax, eax"
],
[
1865575394,
2,
"je 0x6f326c1b"
],
[
1865575396,
6,
"mov ecx, dword ptr [eax + 0x2b0]"
],
[
1865575402,
2,
"test ecx, ecx"
],
[
1865575404,
2,
"je 0x6f326c1b"
],
[
1865575406,
3,
"mov edx, dword ptr [ebp + 8]"
],
[
1865575409,
1,
"dec ecx"
],
[
1865575410,
6,
"mov eax, dword ptr [eax + 0x2b4]"
],
[
1865575416,
2,
"cmp ecx, edx"
],
[
1865575418,
3,
"cmovb edx, ecx"
],
[
1865575421,
3,
"lea ecx, [edx + edx*2]"
],
[
1865575424,
3,
"lea eax, [eax + ecx*4]"
],
[
1865575427,
3,
"mov ecx, dword ptr [eax + 4]"
],
[
1865575430,
2,
"test ecx, ecx"
],
[
1865575432,
2,
"je 0x6f326c1b"
],
[
1865575434,
3,
"mov eax, dword ptr [eax + 8]"
],
[
1865575437,
1,
"dec ecx"
],
[
1865575438,
2,
"cmp ecx, esi"
],
[
1865575440,
3,
"cmovb esi, ecx"
],
[
1865575443,
3,
"mov eax, dword ptr [eax + esi*4]"
],
[
1865575446,
1,
"pop esi"
],
[
1865575447,
1,
"pop ebp"
],
[
1865575448,
3,
"ret 4"
],
[
1865575451,
5,
"mov eax, 1"
],
[
1865575456,
1,
"pop esi"
],
[
1865575457,
1,
"pop ebp"
],
[
1865575458,
3,
"ret 4"
]
],
"out_calls": [
[
1865575387,
"0x6f327020"
]
],
"vt_calls": []
},
"0x6f326c30": {
"start": 1865575472,
"end": 1865575524,
"bytes": 52,
"insns": 20,
"boundary": "ret+cc(12)",
"sha": "1002462a81ae6cdd43b8ccbd427404e7d78758152ae523eb1f52f8bfe408214f",
"head8": "568bf2ba7cad986f",
"term": "ret",
"r627_join": true,
"seq": [
[
1865575472,
1,
"push esi"
],
[
1865575473,
2,
"mov esi, edx"
],
[
1865575475,
5,
"mov edx, 0x6f98ad7c"
],
[
1865575480,
5,
"call 0x6f327020"
],
[
1865575485,
2,
"test eax, eax"
],
[
1865575487,
2,
"je 0x6f326c60"
],
[
1865575489,
6,
"mov ecx, dword ptr [eax + 0x298]"
],
[
1865575495,
2,
"test ecx, ecx"
],
[
1865575497,
2,
"je 0x6f326c60"
],
[
1865575499,
6,
"mov eax, dword ptr [eax + 0x29c]"
],
[
1865575505,
1,
"dec ecx"
],
[
1865575506,
2,
"cmp ecx, esi"
],
[
1865575508,
3,
"cmovb esi, ecx"
],
[
1865575511,
3,
"lea ecx, [esi + esi*2]"
],
[
1865575514,
4,
"mov eax, dword ptr [eax + ecx*4 + 4]"
],
[
1865575518,
1,
"pop esi"
],
[
1865575519,
1,
"ret"
],
[
1865575520,
2,
"xor eax, eax"
],
[
1865575522,
1,
"pop esi"
],
[
1865575523,
1,
"ret"
]
],
"out_calls": [
[
1865575480,
"0x6f327020"
]
],
"vt_calls": []
},
"0x6f326c70": {
"start": 1865575536,
"end": 1865575621,
"bytes": 85,
"insns": 33,
"boundary": "ret+cc(11)",
"sha": "1e1a6d0f01cdcad268e95b8249b3ea28a6daf218fed6cddb80439f2f64a9ac35",
"head8": "558bec568bf2bae0",
"term": "ret 4",
"r627_join": true,
"seq": [
[
1865575536,
1,
"push ebp"
],
[
1865575537,
2,
"mov ebp, esp"
],
[
1865575539,
1,
"push esi"
],
[
1865575540,
2,
"mov esi, edx"
],
[
1865575542,
5,
"mov edx, 0x6f98ade0"
],
[
1865575547,
5,
"call 0x6f327020"
],
[
1865575552,
2,
"test eax, eax"
],
[
1865575554,
2,
"je 0x6f326cbb"
],
[
1865575556,
6,
"mov ecx, dword ptr [eax + 0x2e0]"
],
[
1865575562,
2,
"test ecx, ecx"
],
[
1865575564,
2,
"je 0x6f326cbb"
],
[
1865575566,
3,
"mov edx, dword ptr [ebp + 8]"
],
[
1865575569,
1,
"dec ecx"
],
[
1865575570,
6,
"mov eax, dword ptr [eax + 0x2e4]"
],
[
1865575576,
2,
"cmp ecx, edx"
],
[
1865575578,
3,
"cmovb edx, ecx"
],
[
1865575581,
3,
"lea ecx, [edx + edx*2]"
],
[
1865575584,
3,
"lea eax, [eax + ecx*4]"
],
[
1865575587,
3,
"mov ecx, dword ptr [eax + 4]"
],
[
1865575590,
2,
"test ecx, ecx"
],
[
1865575592,
2,
"je 0x6f326cbb"
],
[
1865575594,
3,
"mov eax, dword ptr [eax + 8]"
],
[
1865575597,
1,
"dec ecx"
],
[
1865575598,
2,
"cmp ecx, esi"
],
[
1865575600,
3,
"cmovb esi, ecx"
],
[
1865575603,
3,
"mov eax, dword ptr [eax + esi*4]"
],
[
1865575606,
1,
"pop esi"
],
[
1865575607,
1,
"pop ebp"
],
[
1865575608,
3,
"ret 4"
],
[
1865575611,
5,
"mov eax, 1"
],
[
1865575616,
1,
"pop esi"
],
[
1865575617,
1,
"pop ebp"
],
[
1865575618,
3,
"ret 4"
]
],
"out_calls": [
[
1865575547,
"0x6f327020"
]
],
"vt_calls": []
},
"0x6f326cd0": {
"start": 1865575632,
"end": 1865575684,
"bytes": 52,
"insns": 20,
"boundary": "ret+cc(12)",
"sha": "41bede7352636096caddf146211030f64cac227794c381413353e0cc434db5f6",
"head8": "568bf2ba90ad986f",
"term": "ret",
"r627_join": true,
"seq": [
[
1865575632,
1,
"push esi"
],
[
1865575633,
2,
"mov esi, edx"
],
[
1865575635,
5,
"mov edx, 0x6f98ad90"
],
[
1865575640,
5,
"call 0x6f327020"
],
[
1865575645,
2,
"test eax, eax"
],
[
1865575647,
2,
"je 0x6f326d00"
],
[
1865575649,
6,
"mov ecx, dword ptr [eax + 0x2c8]"
],
[
1865575655,
2,
"test ecx, ecx"
],
[
1865575657,
2,
"je 0x6f326d00"
],
[
1865575659,
6,
"mov eax, dword ptr [eax + 0x2cc]"
],
[
1865575665,
1,
"dec ecx"
],
[
1865575666,
2,
"cmp ecx, esi"
],
[
1865575668,
3,
"cmovb esi, ecx"
],
[
1865575671,
3,
"lea ecx, [esi + esi*2]"
],
[
1865575674,
4,
"mov eax, dword ptr [eax + ecx*4 + 4]"
],
[
1865575678,
1,
"pop esi"
],
[
1865575679,
1,
"ret"
],
[
1865575680,
2,
"xor eax, eax"
],
[
1865575682,
1,
"pop esi"
],
[
1865575683,
1,
"ret"
]
],
"out_calls": [
[
1865575640,
"0x6f327020"
]
],
"vt_calls": []
},
"0x6f326d10": {
"start": 1865575696,
"end": 1865575778,
"bytes": 82,
"insns": 33,
"boundary": "ret+cc(12)",
"sha": "0daa43a4826cd9fc3e89fd1673310e9bdc4fb2ae71e3e22c2adba801b21f4385",
"head8": "558bec568bf2bacc",
"term": "ret 4",
"r627_join": true,
"seq": [
[
1865575696,
1,
"push ebp"
],
[
1865575697,
2,
"mov ebp, esp"
],
[
1865575699,
1,
"push esi"
],
[
1865575700,
2,
"mov esi, edx"
],
[
1865575702,
5,
"mov edx, 0x6f98adcc"
],
[
1865575707,
5,
"call 0x6f327020"
],
[
1865575712,
2,
"test eax, eax"
],
[
1865575714,
2,
"je 0x6f326d5b"
],
[
1865575716,
6,
"mov ecx, dword ptr [eax + 0x2c8]"
],
[
1865575722,
2,
"test ecx, ecx"
],
[
1865575724,
2,
"je 0x6f326d5b"
],
[
1865575726,
3,
"mov edx, dword ptr [ebp + 8]"
],
[
1865575729,
1,
"dec ecx"
],
[
1865575730,
6,
"mov eax, dword ptr [eax + 0x2cc]"
],
[
1865575736,
2,
"cmp ecx, edx"
],
[
1865575738,
3,
"cmovb edx, ecx"
],
[
1865575741,
3,
"lea ecx, [edx + edx*2]"
],
[
1865575744,
3,
"lea eax, [eax + ecx*4]"
],
[
1865575747,
3,
"mov ecx, dword ptr [eax + 4]"
],
[
1865575750,
2,
"test ecx, ecx"
],
[
1865575752,
2,
"je 0x6f326d5b"
],
[
1865575754,
3,
"mov eax, dword ptr [eax + 8]"
],
[
1865575757,
1,
"dec ecx"
],
[
1865575758,
2,
"cmp ecx, esi"
],
[
1865575760,
3,
"cmovb esi, ecx"
],
[
1865575763,
3,
"mov eax, dword ptr [eax + esi*4]"
],
[
1865575766,
1,
"pop esi"
],
[
1865575767,
1,
"pop ebp"
],
[
1865575768,
3,
"ret 4"
],
[
1865575771,
2,
"xor eax, eax"
],
[
1865575773,
1,
"pop esi"
],
[
1865575774,
1,
"pop ebp"
],
[
1865575775,
3,
"ret 4"
]
],
"out_calls": [
[
1865575707,
"0x6f327020"
]
],
"vt_calls": []
},
"0x6f326d70": {
"start": 1865575792,
"end": 1865575874,
"bytes": 82,
"insns": 33,
"boundary": "ret+cc(12)",
"sha": "3f2d83858f06dbe447468b092d169041f9a923bc177154531ccd790d68990872",
"head8": "558bec568bf2baa8",
"term": "ret 4",
"r627_join": true,
"seq": [
[
1865575792,
1,
"push ebp"
],
[
1865575793,
2,
"mov ebp, esp"
],
[
1865575795,
1,
"push esi"
],
[
1865575796,
2,
"mov esi, edx"
],
[
1865575798,
5,
"mov edx, 0x6f98ada8"
],
[
1865575803,
5,
"call 0x6f327020"
],
[
1865575808,
2,
"test eax, eax"
],
[
1865575810,
2,
"je 0x6f326dbb"
],
[
1865575812,
6,
"mov ecx, dword ptr [eax + 0x298]"
],
[
1865575818,
2,
"test ecx, ecx"
],
[
1865575820,
2,
"je 0x6f326dbb"
],
[
1865575822,
3,
"mov edx, dword ptr [ebp + 8]"
],
[
1865575825,
1,
"dec ecx"
],
[
1865575826,
6,
"mov eax, dword ptr [eax + 0x29c]"
],
[
1865575832,
2,
"cmp ecx, edx"
],
[
1865575834,
3,
"cmovb edx, ecx"
],
[
1865575837,
3,
"lea ecx, [edx + edx*2]"
],
[
1865575840,
3,
"lea eax, [eax + ecx*4]"
],
[
1865575843,
3,
"mov ecx, dword ptr [eax + 4]"
],
[
1865575846,
2,
"test ecx, ecx"
],
[
1865575848,
2,
"je 0x6f326dbb"
],
[
1865575850,
3,
"mov eax, dword ptr [eax + 8]"
],
[
1865575853,
1,
"dec ecx"
],
[
1865575854,
2,
"cmp ecx, esi"
],
[
1865575856,
3,
"cmovb esi, ecx"
],
[
1865575859,
3,
"mov eax, dword ptr [eax + esi*4]"
],
[
1865575862,
1,
"pop esi"
],
[
1865575863,
1,
"pop ebp"
],
[
1865575864,
3,
"ret 4"
],
[
1865575867,
2,
"xor eax, eax"
],
[
1865575869,
1,
"pop esi"
],
[
1865575870,
1,
"pop ebp"
],
[
1865575871,
3,
"ret 4"
]
],
"out_calls": [
[
1865575803,
"0x6f327020"
]
],
"vt_calls": []
},
"0x6f34dd80": {
"start": 1865735552,
"end": 1865735660,
"bytes": 108,
"insns": 38,
"boundary": "ret+cc(4)",
"sha": "06de3687c94a42b03118abe9484be0698c41fef9d934cb2067ce37bdf78da420",
"head8": "558bec56ff750c8b",
"term": "ret 0x20",
"r627_join": true,
"seq": [
[
1865735552,
1,
"push ebp"
],
[
1865735553,
2,
"mov ebp, esp"
],
[
1865735555,
1,
"push esi"
],
[
1865735556,
3,
"push dword ptr [ebp + 0xc]"
],
[
1865735559,
2,
"mov esi, ecx"
],
[
1865735561,
3,
"push dword ptr [ebp + 8]"
],
[
1865735564,
6,
"mov ecx, dword ptr [esi + 0x3c8]"
],
[
1865735570,
5,
"call 0x6f398780"
],
[
1865735575,
2,
"test eax, eax"
],
[
1865735577,
2,
"je 0x6f34ddb9"
],
[
1865735579,
3,
"push dword ptr [ebp + 0x24]"
],
[
1865735582,
2,
"mov ecx, eax"
],
[
1865735584,
3,
"push dword ptr [ebp + 0x20]"
],
[
1865735587,
3,
"push dword ptr [ebp + 0x1c]"
],
[
1865735590,
3,
"push dword ptr [ebp + 0x18]"
],
[
1865735593,
3,
"push dword ptr [ebp + 0x14]"
],
[
1865735596,
3,
"push dword ptr [ebp + 0x10]"
],
[
1865735599,
5,
"call 0x6f3b45b0"
],
[
1865735604,
1,
"pop esi"
],
[
1865735605,
1,
"pop ebp"
],
[
1865735606,
3,
"ret 0x20"
],
[
1865735609,
3,
"push dword ptr [ebp + 0xc]"
],
[
1865735612,
6,
"mov ecx, dword ptr [esi + 0x3c8]"
],
[
1865735618,
3,
"push dword ptr [ebp + 8]"
],
[
1865735621,
5,
"call 0x6f398950"
],
[
1865735626,
2,
"test eax, eax"
],
[
1865735628,
2,
"je 0x6f34dde7"
],
[
1865735630,
3,
"push dword ptr [ebp + 0x24]"
],
[
1865735633,
2,
"mov ecx, eax"
],
[
1865735635,
3,
"push dword ptr [ebp + 0x20]"
],
[
1865735638,
3,
"push dword ptr [ebp + 0x1c]"
],
[
1865735641,
3,
"push dword ptr [ebp + 0x18]"
],
[
1865735644,
3,
"push dword ptr [ebp + 0x14]"
],
[
1865735647,
3,
"push dword ptr [ebp + 0x10]"
],
[
1865735650,
5,
"call 0x6f3b4630"
],
[
1865735655,
1,
"pop esi"
],
[
1865735656,
1,
"pop ebp"
],
[
1865735657,
3,
"ret 0x20"
]
],
"out_calls": [
[
1865735570,
"0x6f398780"
],
[
1865735599,
"0x6f3b45b0"
],
[
1865735621,
"0x6f398950"
],
[
1865735650,
"0x6f3b4630"
]
],
"vt_calls": []
},
"0x6f392650": {
"start": 1866016336,
"end": 1866016378,
"bytes": 42,
"insns": 13,
"boundary": "ret+cc(6)",
"sha": "9deddffb126eb9ff288d612653d7d3711ed14ea5c00337ea6de52450a715126f",
"head8": "568bf18b8e3c0100",
"term": "ret",
"r627_join": true,
"seq": [
[
1866016336,
1,
"push esi"
],
[
1866016337,
2,
"mov esi, ecx"
],
[
1866016339,
6,
"mov ecx, dword ptr [esi + 0x13c]"
],
[
1866016345,
2,
"mov eax, dword ptr [ecx]"
],
[
1866016347,
10,
"mov dword ptr [ecx + 0x90], 0"
],
[
1866016357,
3,
"call dword ptr [eax + 0x64]"
],
[
1866016360,
2,
"mov ecx, esi"
],
[
1866016362,
5,
"call 0x6f3ada70"
],
[
1866016367,
2,
"push 0"
],
[
1866016369,
2,
"mov ecx, esi"
],
[
1866016371,
5,
"call 0x6f3af8c0"
],
[
1866016376,
1,
"pop esi"
],
[
1866016377,
1,
"ret"
]
],
"out_calls": [
[
1866016362,
"0x6f3ada70"
],
[
1866016371,
"0x6f3af8c0"
]
],
"vt_calls": [
[
1866016357,
"call dword ptr [eax + 0x64]"
]
]
},
"0x6f392680": {
"start": 1866016384,
"end": 1866016426,
"bytes": 42,
"insns": 13,
"boundary": "ret+cc(6)",
"sha": "ba5e47b5badd408708b811837cd5dd5f0eee21301bb5b83ca314a557991e6b4e",
"head8": "568bf18b8e3c0100",
"term": "ret",
"r627_join": true,
"seq": [
[
1866016384,
1,
"push esi"
],
[
1866016385,
2,
"mov esi, ecx"
],
[
1866016387,
6,
"mov ecx, dword ptr [esi + 0x13c]"
],
[
1866016393,
2,
"mov eax, dword ptr [ecx]"
],
[
1866016395,
10,
"mov dword ptr [ecx + 0x90], 0"
],
[
1866016405,
3,
"call dword ptr [eax + 0x64]"
],
[
1866016408,
2,
"mov ecx, esi"
],
[
1866016410,
5,
"call 0x6f3ada70"
],
[
1866016415,
2,
"push 0"
],
[
1866016417,
2,
"mov ecx, esi"
],
[
1866016419,
5,
"call 0x6f3af8c0"
],
[
1866016424,
1,
"pop esi"
],
[
1866016425,
1,
"ret"
]
],
"out_calls": [
[
1866016410,
"0x6f3ada70"
],
[
1866016419,
"0x6f3af8c0"
]
],
"vt_calls": [
[
1866016405,
"call dword ptr [eax + 0x64]"
]
]
},
"0x6f3b4680": {
"start": 1866155648,
"end": 1866155755,
"bytes": 107,
"insns": 33,
"boundary": "ret+cc(5)",
"sha": "a3ec3349559c8421cb7ed7c259d8dfa7815745cf184409b183ae9004a42067d8",
"head8": "558bec8b4508568b",
"term": "ret 0x14",
"r627_join": true,
"seq": [
[
1866155648,
1,
"push ebp"
],
[
1866155649,
2,
"mov ebp, esp"
],
[
1866155651,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1866155654,
1,
"push esi"
],
[
1866155655,
2,
"mov esi, ecx"
],
[
1866155657,
2,
"test eax, eax"
],
[
1866155659,
2,
"je 0x6f3b46e6"
],
[
1866155661,
2,
"push 0x60"
],
[
1866155663,
1,
"push eax"
],
[
1866155664,
3,
"lea eax, [esi + 0x2c]"
],
[
1866155667,
7,
"mov dword ptr [esi + 0x28], 0"
],
[
1866155674,
1,
"push eax"
],
[
1866155675,
5,
"call 0x6f120634"
],
[
1866155680,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1866155683,
2,
"test eax, eax"
],
[
1866155685,
2,
"jne 0x6f3b46af"
],
[
1866155687,
6,
"mov byte ptr [esi + 0x8c], al"
],
[
1866155693,
2,
"jmp 0x6f3b46c1"
],
[
1866155695,
5,
"push 0x100"
],
[
1866155700,
1,
"push eax"
],
[
1866155701,
6,
"lea eax, [esi + 0x8c]"
],
[
1866155707,
1,
"push eax"
],
[
1866155708,
5,
"call 0x6f120634"
],
[
1866155713,
3,
"mov eax, dword ptr [ebp + 0x10]"
],
[
1866155716,
6,
"mov dword ptr [esi + 0x58c], eax"
],
[
1866155722,
3,
"mov eax, dword ptr [ebp + 0x14]"
],
[
1866155725,
6,
"mov dword ptr [esi + 0x590], eax"
],
[
1866155731,
3,
"mov eax, dword ptr [ebp + 0x18]"
],
[
1866155734,
6,
"mov dword ptr [esi + 0x598], eax"
],
[
1866155740,
10,
"mov dword ptr [esi + 0x594], 0"
],
[
1866155750,
1,
"pop esi"
],
[
1866155751,
1,
"pop ebp"
],
[
1866155752,
3,
"ret 0x14"
]
],
"out_calls": [
[
1866155675,
"0x6f120634"
],
[
1866155708,
"0x6f120634"
]
],
"vt_calls": []
},
"0x6f5c61c0": {
"start": 1868325312,
"end": 1868325318,
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"sha": "4768c276879561071bb466c10ec5d96fde21c88339778bb50fc1029af09848b6",
"head8": "b863764e52c3cccc",
"term": "ret",
"r627_join": true,
"seq": [
[
1868325312,
5,
"mov eax, 0x524e7663"
],
[
1868325317,
1,
"ret"
]
],
"out_calls": [],
"vt_calls": []
}
},
"census": {
"0x6f1c0350": {
"e8": [
"0x6f1bfd04",
"0x6f1c0154",
"0x6f36f669"
],
"e9": [],
"dw": {},
"windows": {
"0x6f1bfd04": {
"kind": "e8",
"after": "5dc21400cccccc558bec83ec",
"prev": [
"0x6f1bfd03",
"push eax"
],
"host": "0x6f1bfce0",
"how": "outermost"
},
"0x6f1c0154": {
"kind": "e8",
"after": "5dc21000b8010000005dc210",
"prev": [
"0x6f1c0153",
"push eax"
],
"host": "0x6f1c0130",
"how": "outermost"
},
"0x6f36f669": {
"kind": "e8",
"after": "85c07423f30f108638020000",
"prev": [
"0x6f36f668",
"push eax"
],
"host": "0x6f36f5e0",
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
"0x6f324700": {
"e8": [
"0x6f5cdada",
"0x6f6b68a8"
],
"e9": [],
"dw": {},
"windows": {
"0x6f5cdada": {
"kind": "e8",
"after": "660f6e05d4a5a46f8d8510ff",
"prev": [
"0x6f5cdad7",
"lea ecx, [ebp - 0x58]"
],
"host": "0x6f5cd9f0",
"how": "outermost"
},
"0x6f6b68a8": {
"kind": "e8",
"after": "8b45b88bd3518bcc89018d8d",
"prev": [
"0x6f6b68a1",
"mov dword ptr [ebp - 4], 2"
],
"host": "0x6f6b6770",
"how": "outermost"
}
}
},
"0x6f324780": {
"e8": [
"0x6f5cdacc",
"0x6f6b67da"
],
"e9": [],
"dw": {},
"windows": {
"0x6f5cdacc": {
"kind": "e8",
"after": "8b97a00000008d4da8e8216c",
"prev": [
"0x6f5cdaca",
"mov esi, eax"
],
"host": "0x6f5cd9f0",
"how": "outermost"
},
"0x6f6b67da": {
"kind": "e8",
"after": "f30f1046288d4e280f2e05d4",
"prev": [
"0x6f6b67d8",
"mov ebx, eax"
],
"host": "0x6f6b6770",
"how": "outermost"
}
}
},
"0x6f326bd0": {
"e8": [
"0x6f2489a8",
"0x6f326e38"
],
"e9": [],
"dw": {},
"windows": {
"0x6f2489a8": {
"kind": "e8",
"after": "506a18ff75f88bcb8945f4e8",
"prev": [
"0x6f2489a5",
"mov dword ptr [ebp - 8], eax"
],
"host": "0x6f248960",
"how": "outermost"
},
"0x6f326e38": {
"kind": "e8",
"after": "8bcf8d50ffe859fdffff85c0",
"prev": [
"0x6f326e36",
"mov edi, eax"
],
"host": "0x6f326dd0",
"how": "outermost"
}
}
},
"0x6f326c30": {
"e8": [
"0x6f24897d",
"0x6f326df9"
],
"e9": [],
"dw": {},
"windows": {
"0x6f24897d": {
"kind": "e8",
"after": "33ff8945f085c07451eb038d",
"prev": [
"0x6f24897c",
"push edi"
],
"host": "0x6f248960",
"how": "outermost"
},
"0x6f326df9": {
"kind": "e8",
"after": "8bf889bd78ffffff85ff0f84",
"prev": [
"0x6f326df6",
"mov byte ptr [ebx], 0"
],
"host": "0x6f326dd0",
"how": "outermost"
}
}
},
"0x6f326c70": {
"e8": [
"0x6f248a08",
"0x6f326eb5"
],
"e9": [],
"dw": {},
"windows": {
"0x6f248a08": {
"kind": "e8",
"after": "506a09ff75f88bcb8945f0e8",
"prev": [
"0x6f248a05",
"mov dword ptr [ebp - 8], eax"
],
"host": "0x6f248960",
"how": "outermost"
},
"0x6f326eb5": {
"kind": "e8",
"after": "8bce8d50ffe8dcfcffff85c0",
"prev": [
"0x6f326eb3",
"mov esi, eax"
],
"host": "0x6f326dd0",
"how": "outermost"
}
}
},
"0x6f326cd0": {
"e8": [
"0x6f2489e2",
"0x6f326e89"
],
"e9": [],
"dw": {},
"windows": {
"0x6f2489e2": {
"kind": "e8",
"after": "33ff8945f485c0744cff750c",
"prev": [
"0x6f2489df",
"mov ecx, dword ptr [ebp + 8]"
],
"host": "0x6f248960",
"how": "outermost"
},
"0x6f326e89": {
"kind": "e8",
"after": "33ff898578ffffff85c07467",
"prev": [
"0x6f326e86",
"mov ecx, dword ptr [ebp + 8]"
],
"host": "0x6f326dd0",
"how": "outermost"
}
}
},
"0x6f326d10": {
"e8": [
"0x6f2489f8",
"0x6f326ea6"
],
"e9": [],
"dw": {},
"windows": {
"0x6f2489f8": {
"kind": "e8",
"after": "ff750c8b4d088bd78945f8e8",
"prev": [
"0x6f2489f6",
"mov edx, edi"
],
"host": "0x6f248960",
"how": "outermost"
},
"0x6f326ea6": {
"kind": "e8",
"after": "ff750c8b4d088bd78bf0e8b6",
"prev": [
"0x6f326ea5",
"push esi"
],
"host": "0x6f326dd0",
"how": "outermost"
}
}
},
"0x6f326d70": {
"e8": [
"0x6f248998",
"0x6f326e29"
],
"e9": [],
"dw": {},
"windows": {
"0x6f248998": {
"kind": "e8",
"after": "ff750c8b4d088bd78945f8e8",
"prev": [
"0x6f248996",
"mov edx, edi"
],
"host": "0x6f248960",
"how": "outermost"
},
"0x6f326e29": {
"kind": "e8",
"after": "ff750c8b4d088bd68bf8e893",
"prev": [
"0x6f326e27",
"mov edx, esi"
],
"host": "0x6f326dd0",
"how": "outermost"
}
}
},
"0x6f34dd80": {
"e8": [
"0x6f3587dc"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3587dc": {
"kind": "e8",
"after": "5f5e5dc21800cccccccccccc",
"prev": [
"0x6f3587db",
"push edi"
],
"host": "0x6f3587b0",
"how": "outermost"
}
}
},
"0x6f392650": {
"e8": [
"0x6f34f039"
],
"e9": [],
"dw": {},
"windows": {
"0x6f34f039": {
"kind": "e8",
"after": "5f5e5dc20400cccccccccccc",
"prev": [
"0x6f34f037",
"mov ecx, eax"
],
"host": "0x6f34efc0",
"how": "outermost"
}
}
},
"0x6f392680": {
"e8": [
"0x6f34f0c9"
],
"e9": [],
"dw": {},
"windows": {
"0x6f34f0c9": {
"kind": "e8",
"after": "5f5e5dc20400cccccccccccc",
"prev": [
"0x6f34f0c7",
"mov ecx, eax"
],
"host": "0x6f34f050",
"how": "outermost"
}
}
},
"0x6f3b4680": {
"e8": [
"0x6f34de4c",
"0x6f34deba",
"0x6f3574a1",
"0x6f3b4614",
"0x6f3b464a"
],
"e9": [],
"dw": {},
"windows": {
"0x6f34de4c": {
"kind": "e8",
"after": "5e5dc21c00cccccccccccccc",
"prev": [
"0x6f34de49",
"push dword ptr [ebp + 0x10]"
],
"host": "0x6f34ddf0",
"how": "outermost"
},
"0x6f34deba": {
"kind": "e8",
"after": "5e5dc21800cccccccccccccc",
"prev": [
"0x6f34deb7",
"push dword ptr [ebp + 0x10]"
],
"host": "0x6f34de60",
"how": "outermost"
},
"0x6f3574a1": {
"kind": "e8",
"after": "5dc21000cccccccccccc558b",
"prev": [
"0x6f35749e",
"push dword ptr [ebp + 8]"
],
"host": "0x6f357490",
"how": "outermost"
},
"0x6f3b4614": {
"kind": "e8",
"after": "8bcee87081ffff5e5dc21400",
"prev": [
"0x6f3b4613",
"push eax"
],
"host": "0x6f3b45f0",
"how": "outermost"
},
"0x6f3b464a": {
"kind": "e8",
"after": "8b451085c0750b88868c0100",
"prev": [
"0x6f3b4649",
"push eax"
],
"host": "0x6f3b4630",
"how": "outermost"
}
}
},
"0x6f5c61c0": {
"e8": [
"0x6f59535f",
"0x6f5a2bcf",
"0x6f5aff75",
"0x6f5cdc4f"
],
"e9": [],
"dw": {},
"windows": {
"0x6f59535f": {
"kind": "e8",
"after": "8b138bcb8bf0ff521c8bd68b",
"prev": [
"0x6f59535d",
"je 0x6f59537e"
],
"host": "0x6f595320",
"how": "outermost"
},
"0x6f5a2bcf": {
"kind": "e8",
"after": "8b178bcf8bf0ff521c8bd68b",
"prev": [
"0x6f5a2bcd",
"je 0x6f5a2bee"
],
"host": "0x6f5a2bc0",
"how": "outermost"
},
"0x6f5aff75": {
"kind": "e8",
"after": "8bf88bc8e86d1aa7ff8bd78d",
"prev": [
"0x6f5aff73",
"mov ebx, ecx"
],
"host": "0x6f5aff60",
"how": "outermost"
},
"0x6f5cdc4f": {
"kind": "e8",
"after": "8bc88945c0e8923da5ff8b55",
"prev": [
"0x6f5cdc4b",
"mov byte ptr [ebp - 4], 4"
],
"host": "0x6f5cd9f0",
"how": "outermost"
}
}
}
},
"out6": {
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
"0x6f1c3010": {
"bytes": 163,
"insns": 55,
"boundary": "ret+cc(12)",
"head8": "558bec83ec34a174",
"sha": "b46ea24438ef8ef46caebd50dda3858046813dd7574f2d7f0d52df9e29d78021",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0259.md",
"docs\\evidence\\e0318.md"
],
"prior_join": false
},
"0x6f1ce680": {
"bytes": 152,
"insns": 61,
"boundary": "ret+cc(8)",
"head8": "558bec83ec088b55",
"sha": "05f399223a8fef3d7f05069c60c40318b28184e8a06012dae6915385cefb76bb",
"term": "ret 0x10",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0259.md",
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0318.md"
],
"prior_join": false
},
"0x6f322c30": {
"bytes": 127,
"insns": 57,
"boundary": "ret+cc(1)",
"head8": "558bec5153568bd9",
"sha": "4da6ab1846c7e7590a27d01f2190a6192064a1e49c176b8bd2678e27a128dba4",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0124.md",
"docs\\evidence\\e0257.md",
"docs\\evidence\\e0264.md"
],
"prior_join": false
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
},
"0x6f3ada70": {
"bytes": 45,
"insns": 11,
"boundary": "jmp+cc(3)",
"head8": "568bf18b8e340100",
"sha": "372fdd5ab75732b970dbf6bc9dc179b6698267464c11df43e3d73f55a68474c4",
"term": "jmp 0x6f3ad8a0",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"prior_join": true
},
"0x6f3af8c0": {
"bytes": 557,
"insns": 152,
"boundary": "ret+cc(3)",
"head8": "558bec83ec24a174",
"sha": "c57aaeedbd39bc9188243c309550d7583932dabf7226e4d189f5453e3ed90bfd",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"prior_join": true
},
"0x6f3b45b0": {
"bytes": 56,
"insns": 22,
"boundary": "ret+cc(8)",
"head8": "558bec568bf18b8e",
"sha": "e1f2d1993a0cf2c2b7aad834963c2543761f442694f60df0dc5729bd6d2eb6e3",
"term": "ret 0x18",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"prior_join": false
},
"0x6f3b4630": {
"bytes": 72,
"insns": 28,
"boundary": "ret+cc(8)",
"head8": "558bec8b4508568b",
"sha": "f7f59203f5ebc2c2779c084500cb57d45699d173d1c0669f8211005d5e8f1114",
"term": "ret 0x18",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
}
},
"profiles": {
"0x6f1c0350": {
"thiscall": null,
"domains": [
"0x14",
"0x2c",
"0x30",
"0x34",
"0x68",
"0xc"
],
"gates": [],
"term": "ret 0x10",
"n_calls": 2,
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
"0x6f323fa0": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 4",
"n_calls": 2,
"n_vt": 0
},
"0x6f324700": {
"thiscall": "esi",
"domains": [
"0x6c"
],
"gates": [],
"term": "ret",
"n_calls": 1,
"n_vt": 0
},
"0x6f324780": {
"thiscall": "esi",
"domains": [
"0x68"
],
"gates": [],
"term": "ret",
"n_calls": 1,
"n_vt": 0
},
"0x6f326bd0": {
"thiscall": null,
"domains": [
"0x2b0",
"0x2b4"
],
"gates": [],
"term": "ret 4",
"n_calls": 1,
"n_vt": 0
},
"0x6f326c30": {
"thiscall": null,
"domains": [
"0x298",
"0x29c"
],
"gates": [],
"term": "ret",
"n_calls": 1,
"n_vt": 0
},
"0x6f326c70": {
"thiscall": null,
"domains": [
"0x2e0",
"0x2e4"
],
"gates": [],
"term": "ret 4",
"n_calls": 1,
"n_vt": 0
},
"0x6f326cd0": {
"thiscall": null,
"domains": [
"0x2c8",
"0x2cc"
],
"gates": [],
"term": "ret",
"n_calls": 1,
"n_vt": 0
},
"0x6f326d10": {
"thiscall": null,
"domains": [
"0x2c8",
"0x2cc"
],
"gates": [],
"term": "ret 4",
"n_calls": 1,
"n_vt": 0
},
"0x6f326d70": {
"thiscall": null,
"domains": [
"0x298",
"0x29c"
],
"gates": [],
"term": "ret 4",
"n_calls": 1,
"n_vt": 0
},
"0x6f34dd80": {
"thiscall": null,
"domains": [
"0x3c8"
],
"gates": [],
"term": "ret 0x20",
"n_calls": 4,
"n_vt": 0
},
"0x6f392650": {
"thiscall": "esi",
"domains": [
"0x13c"
],
"gates": [],
"term": "ret",
"n_calls": 2,
"n_vt": 1
},
"0x6f392680": {
"thiscall": "esi",
"domains": [
"0x13c"
],
"gates": [],
"term": "ret",
"n_calls": 2,
"n_vt": 1
},
"0x6f3b4680": {
"thiscall": null,
"domains": [
"0x10",
"0x14",
"0x18",
"0xc"
],
"gates": [],
"term": "ret 0x14",
"n_calls": 2,
"n_vt": 0
},
"0x6f5c61c0": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret",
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
"r629_note",
"docs/evidence/e0335.md",
"## 增补（CALLEE22-EV"
]
]
}
''')


# ---------- S0 identity ----------
check("S0.dll_sha", dll_sha == PIN["dll_sha"])

C16 = PIN["callees16"]
JB = PIN["join_base"]
build_known()

# ---------- S1 extent re-pin join (16, R629 PIN out5 zero drift) ----------
ok1 = True
for t in C16:
    hv = int(t, 16)
    ins, ext, note = walk(hv)
    p = PIN["bodies"][t]
    j = JB[t]
    if not (len(ins) == p["insns"] == j["insns"] and note == p["boundary"] == j["boundary"]
            and ext[1] - hv == p["bytes"] == j["bytes"]
            and hashlib.sha256(data[v2o(hv): v2o(hv) + p["bytes"]]).hexdigest() == p["sha"] == j["sha"]
            and data[v2o(hv): v2o(hv) + 8].hex() == p["head8"] == j["head8"]):
        ok1 = False
check("S1.extents_16", ok1)

# ---------- S2 full SEQ equality ----------
ok2 = True
for t in C16:
    ins, _, _ = walk(int(t, 16))
    if [[a, s, x] for a, s, x in ins] != PIN["bodies"][t]["seq"]:
        ok2 = False
check("S2.seq_16", ok2)

# ---------- S3 census three channels ----------
ok3 = True
for t in C16:
    c = PIN["census"][t]
    if not (rel_callers(int(t, 16), 0xE8) == c["e8"] and rel_callers(int(t, 16), 0xE9) == c["e9"]
            and dword_hits(int(t, 16)) == c["dw"]):
        ok3 = False
check("S3.census_16", ok3)

# ---------- S4 station windows ----------
build_known()
for k, v in PIN["anchor_bodies"].items():
    KNOWN.setdefault(int(k, 16), (v[0], v[1], v[2], v[3]))
ok4 = True
for t in C16:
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

# ---------- S5 sixth-level callees ----------
docs_files = sorted((Path(ROOT) / "docs").rglob("*.md"))
OUTS = PIN["out6"]
ok5 = True
for k, p in OUTS.items():
    hv = int(k, 16)
    ins, ext, note = walk(hv)
    if not (len(ins) == p["insns"] and note == p["boundary"] and ext[1] - hv == p["bytes"]
            and hashlib.sha256(data[v2o(hv): v2o(hv) + p["bytes"]]).hexdigest() == p["sha"]
            and data[v2o(hv): v2o(hv) + 8].hex() == p["head8"]):
        ok5 = False
check("S5.out6_extents", ok5)
zero = [k for k, p in OUTS.items() if not any(
    re.search(k[2:].encode(), f.read_bytes(), re.IGNORECASE) for f in docs_files)]
check("S5.docs_zero_set", sorted(zero) == sorted(k for k, p in OUTS.items() if p["docs_zero"]))
ok5b = True
for t in C16:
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


A("CALLEE16 G0 identity＝Game.dll sha256 " + P["dll_sha"][:16] + "…" + P["dll_sha"][-4:]
  + "＝battle 台账 R631＝R629 节沿留移交①兑现＝五级 docs 零命中 callee 16 枚 own-body 逐句展开（extent R629 PIN out5 已钉·零新钉基准）＝零桥 capstone＋PE 直读 零新 REA job〔查库先行＝16 靶 extent 全 R629 PIN out5 既钉（probe_e0335_callee22_ev.py 机读提取零手抄）＝own-body SEQ 机读层全库零在档空洞成立（python os.walk 逐文件字节检索·12 枚 e0335 命中＝R628 CALLEE33-EV 节自登记行〔孪生对面五组＋极小体列举〕非 own-body）＝六级出站 callee 去重 16 枚归容〕")

A("")
A("== S1 主面 16 枚 own-body 逐句（extent R629 live join 零漂移·机械画像） ==")
for t in C16:
    A("·" + one(t))

A("")
A("== S2 亮点面 ==")
A("孪生对面延续＝0x6f324700/0x6f324780（各 41B/18）＋0x6f326bd0/0x6f326c70（各 85B/33）＋0x6f326cd0/0x6f326d10（各 52B/20）＋0x6f326d10/0x6f326d70（各 82B/33）＋0x6f392650/0x6f392680（各 42B/13）＝R628/R629 既钉零漂移")
A("0x6f326 系清单域簇成员＝" + "；".join(t for t in C16 if t.startswith("0x6f326")) + "＝e0256 可生产清单域既档引用系")
A("极小体＝0x6f5c61c0 6B/2 ret 0xc（R628 既钉）")
A("E8 站面＝" + "；".join(f"{t} E8={len(CC[t]['e8'])}" for t in sorted(C16, key=lambda x: -len(CC[x]['e8']))[:4]))

A("")
A("== S3 六级出站 callee 归容（docs 全库 grep·python os.walk 通道） ==")
zc = sorted((k for k, p in P["out6"].items() if p["docs_zero"]), key=lambda x: int(x, 16))
A("16 体出站 callee 去重恰 16 枚＝docs 零命中恰 " + str(len(zc)) + " 枚 {"
  + "；".join(f"{k} {p['bytes']}B/{p['insns']} {p['boundary']}" for k, p in sorted(P["out6"].items(), key=lambda x: int(x[0], 16)) if p["docs_zero"])
  + "}＝extent 本刀新钉（登记不展开 own-body 逐句＝域窗沿留）＋前刀 join 8 枚（R624–R629 PIN live）＋既档命中引用即闭＝**六级强收敛（16 体出站恰回到 16 枚小集合·其中 8 枚已钉）**")

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("16 体身份汇总（机读形）＝0x6f326 清单域簇＋孪生对面＋极小转发形＝域偏移语义/id 业务名 UNPROVEN 不猜＝沿留②域词面归域词窗")

A("")
A("== 沿留移交（R632 起·按需域窗） ==")
A("①六级 docs 零命中 " + str(len(zc)) + " 枚 own-body 逐句（extent 本刀新钉）＝②域词面＝域词窗沿留＝③R622③④⑤＋R623①–④＋R624③④＋R626③④＋R627③④＋R628③④＋R629③④承原样＝**R629 节沿留移交①「五级 docs 零命中 16 枚 own-body 逐句」就此闭合（落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_callee16_ev.py（builder .local/callee16-ev-r631/ 不入仓·PIN 自 Game.dll 机械读数＋R629 PIN join 基准机读提取）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"CALLEE16" not in _old:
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
