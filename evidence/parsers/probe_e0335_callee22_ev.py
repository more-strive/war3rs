# -*- coding: utf-8 -*-
"""BATTLE-CALLEE22-EV probe: battle ledger R629 = R628 leftover-1 = 22 fourth-
level newly-registered callees own-body expansion.

Zero bridge capstone + PE direct read. Zero REA job. Zero execution.
PIN below was machine-read from Game.dll by the builder
(.local/newhost9-ev-r624/gen_probe.py); runtime recomputes everything and compares.
Extent join base = R624 probe PIN (probe_e0335_newhost9_ev.py hosts /
out_callees, 51 entries machine-extracted). Doc joins: e0256 s8.2 / e0308 /
e0340 / e0250 / e0294 / e0330 / e0333 (segment-level prior records).
Usage: python -I probe_e0335_callee22_ev.py [--write|--check]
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
SUMMARY = ROOT + "/evidence/summaries/e0335-callee22-ev.txt"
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
"callees22": [
"0x6f1bfce0",
"0x6f1c0350",
"0x6f323f00",
"0x6f323fa0",
"0x6f324700",
"0x6f324780",
"0x6f326760",
"0x6f326bd0",
"0x6f326c30",
"0x6f326c70",
"0x6f326cd0",
"0x6f326d10",
"0x6f326d70",
"0x6f34dd80",
"0x6f3587b0",
"0x6f392650",
"0x6f392680",
"0x6f3b4680",
"0x6f3ef9c0",
"0x6f3efa80",
"0x6f5c61c0",
"0x6f5cd9f0"
],
"join_base": {
"0x6f1bfce0": {
"bytes": 45,
"insns": 17,
"boundary": "ret+cc(3)",
"sha": "4ce9d240ed296bce68076dda2a90db8300984ef54923fd92f19fb4c0da378327",
"head8": "558becb801000000"
},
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
"0x6f326760": {
"bytes": 37,
"insns": 14,
"boundary": "ret+cc(11)",
"sha": "9d5b02a9f1bff4ff9acb537a58faedc907e50dae54310486581e6713ac0e909b",
"head8": "558bec6a00ff7508"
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
"0x6f3587b0": {
"bytes": 55,
"insns": 25,
"boundary": "ret+cc(9)",
"sha": "c62290ea9b2560ccb83cdfeb19059b90815626cdd2dd6bea861438155e3026e2",
"head8": "558bec56578bf28b"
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
"0x6f5c61c0": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"sha": "4768c276879561071bb466c10ec5d96fde21c88339778bb50fc1029af09848b6",
"head8": "b863764e52c3cccc"
},
"0x6f5cd9f0": {
"bytes": 893,
"insns": 237,
"boundary": "ret+cc(3)",
"sha": "0625783b3adac2840bbc659f1929e3e72af1c48f4fbe1ea295e7e3fd9e463a8a",
"head8": "558bec6aff689ebe"
}
},
"bodies": {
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
}
},
"census": {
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
}
},
"out5": {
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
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
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
},
"0x6f326760": {
"bytes": 37,
"insns": 14,
"boundary": "ret+cc(11)",
"head8": "558bec6a00ff7508",
"sha": "9d5b02a9f1bff4ff9acb537a58faedc907e50dae54310486581e6713ac0e909b",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
],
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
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
"0x6f34dd80": {
"bytes": 108,
"insns": 38,
"boundary": "ret+cc(4)",
"head8": "558bec56ff750c8b",
"sha": "06de3687c94a42b03118abe9484be0698c41fef9d934cb2067ce37bdf78da420",
"term": "ret 0x20",
"docs_zero": true,
"docs_hits": [],
"prior_join": true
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
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
],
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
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
"prior_join": true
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
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"prior_join": true
},
"0x6f3efa80": {
"bytes": 124,
"insns": 48,
"boundary": "decode-fail",
"head8": "558bec568b750881",
"sha": "35c68fa147782dc5f545b4cc7a079bd27ac82c14d63e88831c74696071e1cde6",
"term": "outsd dx, dword ptr ds:[esi]",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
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
"prior_join": true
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
"prior_join": true
},
"0x6f5cd9f0": {
"bytes": 893,
"insns": 237,
"boundary": "ret+cc(3)",
"head8": "558bec6aff689ebe",
"sha": "0625783b3adac2840bbc659f1929e3e72af1c48f4fbe1ea295e7e3fd9e463a8a",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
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
"0x6f326760": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 4",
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
"0x6f3587b0": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 0x18",
"n_calls": 2,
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
"0x6f5c61c0": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret",
"n_calls": 0,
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
"r628_note",
"docs/evidence/e0335.md",
"## 增补（CALLEE33-EV"
]
]
}
''')


# ---------- S0 identity ----------
check("S0.dll_sha", dll_sha == PIN["dll_sha"])

C22 = PIN["callees22"]
JB = PIN["join_base"]
build_known()

# ---------- S1 extent re-pin join (22, R628 PIN out4 zero drift) ----------
ok1 = True
for t in C22:
    hv = int(t, 16)
    ins, ext, note = walk(hv)
    p = PIN["bodies"][t]
    j = JB[t]
    if not (len(ins) == p["insns"] == j["insns"] and note == p["boundary"] == j["boundary"]
            and ext[1] - hv == p["bytes"] == j["bytes"]
            and hashlib.sha256(data[v2o(hv): v2o(hv) + p["bytes"]]).hexdigest() == p["sha"] == j["sha"]
            and data[v2o(hv): v2o(hv) + 8].hex() == p["head8"] == j["head8"]):
        ok1 = False
check("S1.extents_22", ok1)

# ---------- S2 full SEQ equality ----------
ok2 = True
for t in C22:
    ins, _, _ = walk(int(t, 16))
    if [[a, s, x] for a, s, x in ins] != PIN["bodies"][t]["seq"]:
        ok2 = False
check("S2.seq_22", ok2)

# ---------- S3 census three channels ----------
ok3 = True
for t in C22:
    c = PIN["census"][t]
    if not (rel_callers(int(t, 16), 0xE8) == c["e8"] and rel_callers(int(t, 16), 0xE9) == c["e9"]
            and dword_hits(int(t, 16)) == c["dw"]):
        ok3 = False
check("S3.census_22", ok3)
check("S3.3587b0.e8_42", len(PIN["census"]["0x6f3587b0"]["e8"]) == 42)
check("S3.decode_fail_two", PIN["bodies"]["0x6f3ef9c0"]["boundary"] == "decode-fail"
      and PIN["bodies"]["0x6f3efa80"]["boundary"] == "decode-fail")

# ---------- S4 station windows ----------
build_known()
for k, v in PIN["anchor_bodies"].items():
    KNOWN.setdefault(int(k, 16), (v[0], v[1], v[2], v[3]))
ok4 = True
for t in C22:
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

# ---------- S5 fifth-level callees ----------
docs_files = sorted((Path(ROOT) / "docs").rglob("*.md"))
OUTS = PIN["out5"]
ok5 = True
for k, p in OUTS.items():
    hv = int(k, 16)
    ins, ext, note = walk(hv)
    if not (len(ins) == p["insns"] and note == p["boundary"] and ext[1] - hv == p["bytes"]
            and hashlib.sha256(data[v2o(hv): v2o(hv) + p["bytes"]]).hexdigest() == p["sha"]
            and data[v2o(hv): v2o(hv) + 8].hex() == p["head8"]):
        ok5 = False
check("S5.out5_extents", ok5)
zero = [k for k, p in OUTS.items() if not any(
    re.search(k[2:].encode(), f.read_bytes(), re.IGNORECASE) for f in docs_files)]
check("S5.docs_zero_set", sorted(zero) == sorted(k for k, p in OUTS.items() if p["docs_zero"]))
ok5b = True
for t in C22:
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


A("CALLEE22 G0 identity＝Game.dll sha256 " + P["dll_sha"][:16] + "…" + P["dll_sha"][-4:]
  + "＝battle 台账 R629＝R628 节沿留移交①兑现＝四级新登记 callee 22 枚 own-body 逐句展开＝零桥 capstone＋PE 直读 零新 REA job〔查库先行＝22 靶 extent 全 R628 PIN out4 既钉（probe_e0335_callee33_ev.py 机读提取零手抄）＝own-body SEQ 机读层全库零在档空洞成立（python os.walk 逐文件字节检索·六枚 e0335 命中＝R628 CALLEE33-EV 节自登记行〔面二亮点列举〕非 own-body）＝五级出站 callee 去重 77 枚归容〕")

A("")
A("== S1 主面 22 枚 own-body 逐句（extent R628 live join 零漂移·机械画像） ==")
for t in C22:
    A("·" + one(t))

A("")
A("== S2 亮点面 ==")
A("E8 大站面＝" + "；".join(f"{t} E8={len(CC[t]['e8'])}" for t in sorted(C22, key=lambda x: -len(CC[x]['e8']))[:5])
  + "＝高度共享 getter/predicate 域（0x6f3587b0 E8 恰 42＝R628 既钉零漂移）")
A("0x6f326 系清单域簇扩充＝" + "；".join(t for t in C22 if t.startswith("0x6f326"))
  + "＝R628 六件簇邻接扩充（e0256 可生产清单域既档引用系）")
A("孪生三对（R628 既钉成员零漂移）＝0x6f324700/0x6f324780（各 41B/18）＋0x6f326bd0/0x6f326c70（各 85B/33）＋0x6f326cd0/0x6f326d10（各 52B/20）＋0x6f326d10/0x6f326d70（各 82B/33）＋0x6f392650/0x6f392680（各 42B/13）＝相邻同形对面机读")
A("decode-fail 边界两件（R628 既钉零漂移）＝0x6f3ef9c0 164B/54＋0x6f3efa80 124B/48")
A("极小体＝" + "；".join(f"{t} {B[t]['bytes']}B/{B[t]['insns']} {B[t]['term']}" for t in C22 if B[t]["bytes"] <= 8))

A("")
A("== S3 五级出站 callee 归容（docs 全库 grep·python os.walk 通道） ==")
zc = sorted((k for k, p in P["out5"].items() if p["docs_zero"]), key=lambda x: int(x, 16))
A("22 体出站 callee 去重 77 枚＝docs 零命中恰 " + str(len(zc)) + " 枚＝**全部已在 R628 PIN out4 extent 钉（live join 承载·零新钉）**＝"
  + "；".join(f"{k} {p['bytes']}B/{p['insns']} {p['boundary']}" for k, p in sorted(P["out5"].items(), key=lambda x: int(x[0], 16)) if p["docs_zero"]))
A("其余 " + str(77 - len(zc)) + " 枚既档/R624–R628 PIN join 引用即闭零重证＝本刀零新登记地址面（收敛形机读如实）")

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("22 体身份汇总（机读形）＝共享 getter/predicate 域＋0x6f326 清单域簇扩充＋孪生对面＝域偏移语义/id 业务名 UNPROVEN 不猜＝沿留②域词面归域词窗")

A("")
A("== 沿留移交（R630 起·按需域窗） ==")
A("①五级 docs 零命中 16 枚 own-body 逐句（extent R628 PIN out4 已钉·本刀零新钉）＝②域词面＝域词窗沿留＝③R622③④⑤＋R623①–④＋R624③④＋R626③④＋R627③④＋R628③④承原样＝**R628 节沿留移交①「四级新登记 callee 22 枚 own-body 逐句」就此闭合（落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_callee22_ev.py（builder .local/callee22-ev-r629/ 不入仓·PIN 自 Game.dll 机械读数＋R628 PIN join 基准机读提取）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"CALLEE22" not in _old:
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
