# -*- coding: utf-8 -*-
"""BATTLE-NEWHOST9-EV probe: battle ledger R624 = R622 leftover-1 = nine
newly-registered callees own-body transcription (+ leftover-2 = island sibling
0x6f408580 own-body + tail-jump target 0x6f6bb960 own-body).

Zero bridge capstone + PE direct read. Zero REA job. Zero execution.
PIN below was machine-read from Game.dll by the builder
(.local/newhost9-ev-r624/gen_probe.py); runtime recomputes everything and compares.
Joins: R622 BIG4SEQ probe PIN (callee_heads / known bodies / sibling SEQ / stub
sites / body3 slot7+RAII stations), R623 DOMAINW probe PIN (0x6f34f3a0 /
0x6f34e190 / 0x6f3e4860), e0256-d pseudocode (0x6f247c30), e0247 notify-gate
face (0x6f6bb960).
Usage: python -I probe_e0335_newhost9_ev.py [--write|--check]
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
SUMMARY = ROOT + "/evidence/summaries/e0335-newhost9-ev.txt"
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
 "r622_join": {
  "callee_heads": {
   "0x6f247c30": "558bec8b89b40200",
   "0x6f358c90": "568bf133d233c9e8",
   "0x6f3dcbd0": "558bec8b413085c0",
   "0x6f3e9a00": "558bec6aff688060",
   "0x6f3fc700": "568bf1837e3c007f",
   "0x6f4053a0": "568bf1837e3c007f",
   "0x6f40bfe0": "558bec51538bd9f6",
   "0x6f41d620": "558bec6aff680094",
   "0x6f46f270": "558bec8b89e80100"
  },
  "known_bodies": {
   "0x6f568130": {
    "bytes": 430,
    "insns": 153,
    "boundary": "ret+cc(2)",
    "sha": "6afb74db3ef3f76fbbbb123e51911a617397a15b1601e3a97d77a38de5fe4d83",
    "head8": "558bec83ec305356"
   },
   "0x6f5871d0": {
    "bytes": 308,
    "insns": 115,
    "boundary": "ret+cc(12)",
    "sha": "a4d7caa2f52ebb52d6f4fd4c6a135ddb9e2fc3986e363aa4728b9d5afaa92385",
    "head8": "558bec83ec0c538b"
   },
   "0x6f3e0540": {
    "bytes": 571,
    "insns": 182,
    "boundary": "ret+cc(5)",
    "sha": "5ee9564a8b13e45cfbaa73d2d6e1bb1e104f43589532122a4c56c64d599a6a6d",
    "head8": "558bec6aff68305b"
   },
   "0x6f408360": {
    "bytes": 602,
    "insns": 249,
    "boundary": "ret+cc(6)",
    "sha": "3739c68384a4d6f05e549dfb1eaa74c91aa9f7633dd7c7aaaf903944aafc9181",
    "head8": "558bec538b5d0856"
   }
  },
  "sibling_seq": [
   [
    1866499456,
    1,
    "push ebp"
   ],
   [
    1866499457,
    2,
    "mov ebp, esp"
   ],
   [
    1866499459,
    3,
    "mov edx, dword ptr [ebp + 8]"
   ],
   [
    1866499462,
    3,
    "mov eax, dword ptr [edx + 8]"
   ],
   [
    1866499465,
    5,
    "sub eax, 0xd01b4"
   ],
   [
    1866499470,
    2,
    "je 0x6f4085ab"
   ],
   [
    1866499472,
    1,
    "dec eax"
   ],
   [
    1866499473,
    2,
    "je 0x6f40859c"
   ],
   [
    1866499475,
    3,
    "mov dword ptr [ebp + 8], edx"
   ],
   [
    1866499478,
    1,
    "pop ebp"
   ],
   [
    1866499479,
    5,
    "jmp 0x6f6bb960"
   ],
   [
    1866499484,
    1,
    "push edx"
   ],
   [
    1866499485,
    5,
    "call 0x6f41d620"
   ],
   [
    1866499490,
    5,
    "mov eax, 1"
   ],
   [
    1866499495,
    1,
    "pop ebp"
   ],
   [
    1866499496,
    3,
    "ret 4"
   ],
   [
    1866499499,
    1,
    "push edx"
   ],
   [
    1866499500,
    5,
    "call 0x6f3e9a00"
   ],
   [
    1866499505,
    5,
    "mov eax, 1"
   ],
   [
    1866499510,
    1,
    "pop ebp"
   ],
   [
    1866499511,
    3,
    "ret 4"
   ]
  ],
  "stub_sites": {
   "0x6f40838b": "call 0x6f3fc700",
   "0x6f40839c": "call 0x6f4053a0"
  },
  "body3_join": {
   "vt_slot7": "call dword ptr [edx + 0x1c]",
   "release": "call dword ptr [edx]",
   "inc": "inc dword ptr [eax + 4]",
   "dec": "dec dword ptr [esi + 4]",
   "inc_site": "0x6f3e05d6",
   "dec_site": "0x6f3e075a",
   "release_site": "0x6f3e0763",
   "slot7_site": "0x6f3e05bb"
  }
 },
 "r621_join": {
  "e4860": {
   "bytes": 36,
   "count": 15,
   "boundary": "ret+cc(12)",
   "sha": "c986cb5c6cdf9adc5549dc82af16447d98a01b96672e966152b94a4de04a49c6"
  }
 },
 "domainw_join": {
  "f3a0": {
   "bytes": 134,
   "count": 44,
   "boundary": "ret+cc(10)",
   "head8": "558bec6aff6871a0",
   "e8_count": 479
  },
  "e190": {
   "bytes": 111,
   "count": 39,
   "boundary": "ret+cc(1)",
   "sha": "137f1d86d5fe5c58470deb70098d129ba9c800474dd6b838e2c61ad07617b1f8"
  }
 },
 "e256d_form": [
  "push ebp",
  "mov ebp, esp",
  "mov ecx, dword ptr [ecx + 0x2b4]",
  "mov eax, dword ptr [ebp + 8]",
  "mov eax, dword ptr [ecx + eax*4]",
  "pop ebp",
  "ret 4"
 ],
 "e256d_pseudo": "undefined4 FUN_6f247c30(int param_1){int in_ECX;return *(undefined4 *)(*(int *)(in_ECX + 0x2b4) + param_1 * 4);}",
 "e247_join": {
  "vt_bases": [
   "0x6f996c58",
   "0x6f99e904",
   "0x6fa50b40"
  ],
  "dw_sites": [
   "0x6f996c64",
   "0x6f99e910",
   "0x6fa50b4c"
  ],
  "rtti": [
   "CEffectImage",
   "CEffectImagePos",
   "CEffectImageFogged"
  ],
  "ids": [
   "0xd019f",
   "0xd01c4"
  ]
 },
 "bodies": {
  "0x6f247c30": {
   "start": 1864662064,
   "end": 1864662083,
   "bytes": 19,
   "insns": 7,
   "boundary": "ret+cc(12)",
   "sha": "697ddf245f5e2f61e2b04f77e29d2d294813824fbce2c5b15593ce54e0253a07",
   "head8": "558bec8b89b40200",
   "seq": [
    [
     1864662064,
     1,
     "push ebp"
    ],
    [
     1864662065,
     2,
     "mov ebp, esp"
    ],
    [
     1864662067,
     6,
     "mov ecx, dword ptr [ecx + 0x2b4]"
    ],
    [
     1864662073,
     3,
     "mov eax, dword ptr [ebp + 8]"
    ],
    [
     1864662076,
     3,
     "mov eax, dword ptr [ecx + eax*4]"
    ],
    [
     1864662079,
     1,
     "pop ebp"
    ],
    [
     1864662080,
     3,
     "ret 4"
    ]
   ],
   "out_calls": [],
   "vt_calls": [],
   "term": "ret 4"
  },
  "0x6f358c90": {
   "start": 1865780368,
   "end": 1865780394,
   "bytes": 26,
   "insns": 12,
   "boundary": "ret+cc(6)",
   "sha": "32c884b098f55a766457e92fbaa36d6f75cf7fc0b0dbc652a64f47a9889af90c",
   "head8": "568bf133d233c9e8",
   "seq": [
    [
     1865780368,
     1,
     "push esi"
    ],
    [
     1865780369,
     2,
     "mov esi, ecx"
    ],
    [
     1865780371,
     2,
     "xor edx, edx"
    ],
    [
     1865780373,
     2,
     "xor ecx, ecx"
    ],
    [
     1865780375,
     5,
     "call 0x6f34f3a0"
    ],
    [
     1865780380,
     2,
     "test eax, eax"
    ],
    [
     1865780382,
     2,
     "je 0x6f358ca8"
    ],
    [
     1865780384,
     1,
     "push esi"
    ],
    [
     1865780385,
     2,
     "mov ecx, eax"
    ],
    [
     1865780387,
     5,
     "call 0x6f34f1a0"
    ],
    [
     1865780392,
     1,
     "pop esi"
    ],
    [
     1865780393,
     1,
     "ret"
    ]
   ],
   "out_calls": [
    [
     1865780375,
     "0x6f34f3a0"
    ],
    [
     1865780387,
     "0x6f34f1a0"
    ]
   ],
   "vt_calls": [],
   "term": "ret"
  },
  "0x6f3dcbd0": {
   "start": 1866320848,
   "end": 1866320981,
   "bytes": 133,
   "insns": 50,
   "boundary": "ret+cc(11)",
   "sha": "f3af6203073c069bbb8998611405470c2f322f921aee0cbd4f3e603d4f4ff397",
   "head8": "558bec8b413085c0",
   "seq": [
    [
     1866320848,
     1,
     "push ebp"
    ],
    [
     1866320849,
     2,
     "mov ebp, esp"
    ],
    [
     1866320851,
     3,
     "mov eax, dword ptr [ecx + 0x30]"
    ],
    [
     1866320854,
     2,
     "test eax, eax"
    ],
    [
     1866320856,
     2,
     "jne 0x6f3dcbdf"
    ],
    [
     1866320858,
     5,
     "call 0x6f038ae0"
    ],
    [
     1866320863,
     1,
     "push esi"
    ],
    [
     1866320864,
     1,
     "push edi"
    ],
    [
     1866320865,
     2,
     "mov ecx, eax"
    ],
    [
     1866320867,
     5,
     "call 0x6f668890"
    ],
    [
     1866320872,
     3,
     "mov ecx, dword ptr [ebp + 8]"
    ],
    [
     1866320875,
     2,
     "mov edi, eax"
    ],
    [
     1866320877,
     5,
     "call 0x6f3fb230"
    ],
    [
     1866320882,
     3,
     "lea ecx, [edi + 0x50]"
    ],
    [
     1866320885,
     2,
     "mov esi, eax"
    ],
    [
     1866320887,
     5,
     "call 0x6f039860"
    ],
    [
     1866320892,
     2,
     "mov ecx, eax"
    ],
    [
     1866320894,
     5,
     "mov eax, 0x66666667"
    ],
    [
     1866320899,
     2,
     "imul ecx"
    ],
    [
     1866320901,
     3,
     "sar edx, 2"
    ],
    [
     1866320904,
     2,
     "mov eax, edx"
    ],
    [
     1866320906,
     3,
     "shr eax, 0x1f"
    ],
    [
     1866320909,
     2,
     "add eax, edx"
    ],
    [
     1866320911,
     2,
     "cmp eax, esi"
    ],
    [
     1866320913,
     2,
     "jge 0x6f3dcc1e"
    ],
    [
     1866320915,
     1,
     "pop edi"
    ],
    [
     1866320916,
     5,
     "mov eax, 8"
    ],
    [
     1866320921,
     1,
     "pop esi"
    ],
    [
     1866320922,
     1,
     "pop ebp"
    ],
    [
     1866320923,
     3,
     "ret 4"
    ],
    [
     1866320926,
     3,
     "mov ecx, dword ptr [ebp + 8]"
    ],
    [
     1866320929,
     5,
     "call 0x6f404910"
    ],
    [
     1866320934,
     3,
     "lea ecx, [edi + 0x60]"
    ],
    [
     1866320937,
     2,
     "mov esi, eax"
    ],
    [
     1866320939,
     5,
     "call 0x6f039860"
    ],
    [
     1866320944,
     2,
     "mov ecx, eax"
    ],
    [
     1866320946,
     5,
     "mov eax, 0x66666667"
    ],
    [
     1866320951,
     2,
     "imul ecx"
    ],
    [
     1866320953,
     2,
     "xor eax, eax"
    ],
    [
     1866320955,
     3,
     "sar edx, 2"
    ],
    [
     1866320958,
     2,
     "mov ecx, edx"
    ],
    [
     1866320960,
     3,
     "shr ecx, 0x1f"
    ],
    [
     1866320963,
     2,
     "add ecx, edx"
    ],
    [
     1866320965,
     5,
     "mov edx, 9"
    ],
    [
     1866320970,
     2,
     "cmp ecx, esi"
    ],
    [
     1866320972,
     1,
     "pop edi"
    ],
    [
     1866320973,
     3,
     "cmovl eax, edx"
    ],
    [
     1866320976,
     1,
     "pop esi"
    ],
    [
     1866320977,
     1,
     "pop ebp"
    ],
    [
     1866320978,
     3,
     "ret 4"
    ]
   ],
   "out_calls": [
    [
     1866320858,
     "0x6f038ae0"
    ],
    [
     1866320867,
     "0x6f668890"
    ],
    [
     1866320877,
     "0x6f3fb230"
    ],
    [
     1866320887,
     "0x6f039860"
    ],
    [
     1866320929,
     "0x6f404910"
    ],
    [
     1866320939,
     "0x6f039860"
    ]
   ],
   "vt_calls": [],
   "term": "ret 4"
  },
  "0x6f3e9a00": {
   "start": 1866373632,
   "end": 1866373843,
   "bytes": 211,
   "insns": 73,
   "boundary": "ret+cc(12)",
   "sha": "dd34f7c635b01a2937d6405a2de4c326be937ad96b077b9af0d33ffef30f3ffe",
   "head8": "558bec6aff688060",
   "seq": [
    [
     1866373632,
     1,
     "push ebp"
    ],
    [
     1866373633,
     2,
     "mov ebp, esp"
    ],
    [
     1866373635,
     2,
     "push -1"
    ],
    [
     1866373637,
     5,
     "push 0x6f8e6080"
    ],
    [
     1866373642,
     6,
     "mov eax, dword ptr fs:[0]"
    ],
    [
     1866373648,
     1,
     "push eax"
    ],
    [
     1866373649,
     1,
     "push ecx"
    ],
    [
     1866373650,
     1,
     "push ebx"
    ],
    [
     1866373651,
     1,
     "push esi"
    ],
    [
     1866373652,
     1,
     "push edi"
    ],
    [
     1866373653,
     5,
     "mov eax, dword ptr [0x6fb6a774]"
    ],
    [
     1866373658,
     2,
     "xor eax, ebp"
    ],
    [
     1866373660,
     1,
     "push eax"
    ],
    [
     1866373661,
     3,
     "lea eax, [ebp - 0xc]"
    ],
    [
     1866373664,
     6,
     "mov dword ptr fs:[0], eax"
    ],
    [
     1866373670,
     2,
     "mov edi, ecx"
    ],
    [
     1866373672,
     3,
     "mov dword ptr [ebp - 0x10], edi"
    ],
    [
     1866373675,
     3,
     "mov eax, dword ptr [ebp + 8]"
    ],
    [
     1866373678,
     2,
     "xor esi, esi"
    ],
    [
     1866373680,
     3,
     "mov dword ptr [ebp + 8], esi"
    ],
    [
     1866373683,
     3,
     "mov ebx, dword ptr [eax + 0x10]"
    ],
    [
     1866373686,
     3,
     "mov dword ptr [ebp - 4], esi"
    ],
    [
     1866373689,
     2,
     "test ebx, ebx"
    ],
    [
     1866373691,
     2,
     "je 0x6f3e9a63"
    ],
    [
     1866373693,
     5,
     "call 0x6f667470"
    ],
    [
     1866373698,
     2,
     "mov edx, dword ptr [ebx]"
    ],
    [
     1866373700,
     2,
     "mov ecx, ebx"
    ],
    [
     1866373702,
     2,
     "mov edi, eax"
    ],
    [
     1866373704,
     3,
     "call dword ptr [edx + 0x1c]"
    ],
    [
     1866373707,
     2,
     "mov edx, edi"
    ],
    [
     1866373709,
     2,
     "mov ecx, eax"
    ],
    [
     1866373711,
     5,
     "call 0x6f02fbf0"
    ],
    [
     1866373716,
     3,
     "mov edi, dword ptr [ebp - 0x10]"
    ],
    [
     1866373719,
     2,
     "test eax, eax"
    ],
    [
     1866373721,
     2,
     "je 0x6f3e9a63"
    ],
    [
     1866373723,
     3,
     "inc dword ptr [ebx + 4]"
    ],
    [
     1866373726,
     2,
     "mov esi, ebx"
    ],
    [
     1866373728,
     3,
     "mov dword ptr [ebp + 8], esi"
    ],
    [
     1866373731,
     7,
     "mov dword ptr [ebp - 4], 1"
    ],
    [
     1866373738,
     2,
     "test esi, esi"
    ],
    [
     1866373740,
     2,
     "je 0x6f3e9aa9"
    ],
    [
     1866373742,
     6,
     "mov ecx, dword ptr [edi + 0xa0]"
    ],
    [
     1866373748,
     6,
     "lea ebx, [esi + 0x164]"
    ],
    [
     1866373754,
     1,
     "push ebx"
    ],
    [
     1866373755,
     5,
     "call 0x6f045e90"
    ],
    [
     1866373760,
     2,
     "test eax, eax"
    ],
    [
     1866373762,
     2,
     "jne 0x6f3e9aa9"
    ],
    [
     1866373764,
     6,
     "push dword ptr [edi + 0xb4]"
    ],
    [
     1866373770,
     2,
     "mov ecx, esi"
    ],
    [
     1866373772,
     6,
     "push dword ptr [edi + 0xb0]"
    ],
    [
     1866373778,
     5,
     "call 0x6f66b260"
    ],
    [
     1866373783,
     6,
     "mov ecx, dword ptr [edi + 0xa0]"
    ],
    [
     1866373789,
     1,
     "push edi"
    ],
    [
     1866373790,
     5,
     "push 0xd01b5"
    ],
    [
     1866373795,
     1,
     "push ebx"
    ],
    [
     1866373796,
     5,
     "call 0x6f0461f0"
    ],
    [
     1866373801,
     7,
     "mov dword ptr [ebp - 4], 0xffffffff"
    ],
    [
     1866373808,
     2,
     "test esi, esi"
    ],
    [
     1866373810,
     2,
     "je 0x6f3e9abf"
    ],
    [
     1866373812,
     3,
     "dec dword ptr [esi + 4]"
    ],
    [
     1866373815,
     2,
     "jne 0x6f3e9abf"
    ],
    [
     1866373817,
     2,
     "mov eax, dword ptr [esi]"
    ],
    [
     1866373819,
     2,
     "mov ecx, esi"
    ],
    [
     1866373821,
     2,
     "call dword ptr [eax]"
    ],
    [
     1866373823,
     3,
     "mov ecx, dword ptr [ebp - 0xc]"
    ],
    [
     1866373826,
     7,
     "mov dword ptr fs:[0], ecx"
    ],
    [
     1866373833,
     1,
     "pop ecx"
    ],
    [
     1866373834,
     1,
     "pop edi"
    ],
    [
     1866373835,
     1,
     "pop esi"
    ],
    [
     1866373836,
     1,
     "pop ebx"
    ],
    [
     1866373837,
     2,
     "mov esp, ebp"
    ],
    [
     1866373839,
     1,
     "pop ebp"
    ],
    [
     1866373840,
     3,
     "ret 4"
    ]
   ],
   "out_calls": [
    [
     1866373693,
     "0x6f667470"
    ],
    [
     1866373711,
     "0x6f02fbf0"
    ],
    [
     1866373755,
     "0x6f045e90"
    ],
    [
     1866373778,
     "0x6f66b260"
    ],
    [
     1866373796,
     "0x6f0461f0"
    ]
   ],
   "vt_calls": [
    [
     1866373704,
     "call dword ptr [edx + 0x1c]"
    ],
    [
     1866373821,
     "call dword ptr [eax]"
    ]
   ],
   "term": "ret 4"
  },
  "0x6f3fc700": {
   "start": 1866450688,
   "end": 1866450725,
   "bytes": 37,
   "insns": 13,
   "boundary": "ret+cc(11)",
   "sha": "e81f891fa39f6f6df3fd20cb0ff74d973ef94a02fc8929f36ed95de895daadf7",
   "head8": "568bf1837e3c007f",
   "seq": [
    [
     1866450688,
     1,
     "push esi"
    ],
    [
     1866450689,
     2,
     "mov esi, ecx"
    ],
    [
     1866450691,
     4,
     "cmp dword ptr [esi + 0x3c], 0"
    ],
    [
     1866450695,
     2,
     "jg 0x6f3fc723"
    ],
    [
     1866450697,
     6,
     "lea ecx, [esi + 0xb8]"
    ],
    [
     1866450703,
     5,
     "call 0x6f3c64c0"
    ],
    [
     1866450708,
     2,
     "mov ecx, esi"
    ],
    [
     1866450710,
     5,
     "call 0x6f3e4860"
    ],
    [
     1866450715,
     2,
     "mov ecx, esi"
    ],
    [
     1866450717,
     1,
     "pop esi"
    ],
    [
     1866450718,
     5,
     "jmp 0x6f405800"
    ],
    [
     1866450723,
     1,
     "pop esi"
    ],
    [
     1866450724,
     1,
     "ret"
    ]
   ],
   "out_calls": [
    [
     1866450703,
     "0x6f3c64c0"
    ],
    [
     1866450710,
     "0x6f3e4860"
    ]
   ],
   "vt_calls": [],
   "term": "ret"
  },
  "0x6f4053a0": {
   "start": 1866486688,
   "end": 1866486725,
   "bytes": 37,
   "insns": 13,
   "boundary": "ret+cc(11)",
   "sha": "28c222e2e7815e3f297db6d77425787f6655d84c98234e71e21592acf35f5cdb",
   "head8": "568bf1837e3c007f",
   "seq": [
    [
     1866486688,
     1,
     "push esi"
    ],
    [
     1866486689,
     2,
     "mov esi, ecx"
    ],
    [
     1866486691,
     4,
     "cmp dword ptr [esi + 0x3c], 0"
    ],
    [
     1866486695,
     2,
     "jg 0x6f4053c3"
    ],
    [
     1866486697,
     6,
     "lea ecx, [esi + 0xb8]"
    ],
    [
     1866486703,
     5,
     "call 0x6f3c64c0"
    ],
    [
     1866486708,
     2,
     "mov ecx, esi"
    ],
    [
     1866486710,
     5,
     "call 0x6f3e4860"
    ],
    [
     1866486715,
     2,
     "mov ecx, esi"
    ],
    [
     1866486717,
     1,
     "pop esi"
    ],
    [
     1866486718,
     5,
     "jmp 0x6f405770"
    ],
    [
     1866486723,
     1,
     "pop esi"
    ],
    [
     1866486724,
     1,
     "ret"
    ]
   ],
   "out_calls": [
    [
     1866486703,
     "0x6f3c64c0"
    ],
    [
     1866486710,
     "0x6f3e4860"
    ]
   ],
   "vt_calls": [],
   "term": "ret"
  },
  "0x6f40bfe0": {
   "start": 1866514400,
   "end": 1866514507,
   "bytes": 107,
   "insns": 43,
   "boundary": "ret+cc(5)",
   "sha": "b80a5b2646c8e3537158b11ed5d695fb7078ea52b1bf49c8316ec38fb0f0198d",
   "head8": "558bec51538bd9f6",
   "seq": [
    [
     1866514400,
     1,
     "push ebp"
    ],
    [
     1866514401,
     2,
     "mov ebp, esp"
    ],
    [
     1866514403,
     1,
     "push ecx"
    ],
    [
     1866514404,
     1,
     "push ebx"
    ],
    [
     1866514405,
     2,
     "mov ebx, ecx"
    ],
    [
     1866514407,
     4,
     "test byte ptr [ebx + 0x20], 0x80"
    ],
    [
     1866514411,
     2,
     "je 0x6f40c044"
    ],
    [
     1866514413,
     6,
     "mov eax, dword ptr [ebx + 0x9c]"
    ],
    [
     1866514419,
     1,
     "push esi"
    ],
    [
     1866514420,
     2,
     "xor esi, esi"
    ],
    [
     1866514422,
     3,
     "mov dword ptr [ebp - 4], eax"
    ],
    [
     1866514425,
     2,
     "test eax, eax"
    ],
    [
     1866514427,
     2,
     "je 0x6f40c043"
    ],
    [
     1866514429,
     1,
     "push edi"
    ],
    [
     1866514430,
     2,
     "mov edi, edi"
    ],
    [
     1866514432,
     6,
     "mov eax, dword ptr [ebx + 0xa0]"
    ],
    [
     1866514438,
     3,
     "mov edi, dword ptr [eax + esi*4]"
    ],
    [
     1866514441,
     2,
     "test edi, edi"
    ],
    [
     1866514443,
     2,
     "je 0x6f40c03c"
    ],
    [
     1866514445,
     3,
     "mov edx, dword ptr [edi + 0x10]"
    ],
    [
     1866514448,
     3,
     "mov ecx, dword ptr [edi + 0xc]"
    ],
    [
     1866514451,
     5,
     "call 0x6f037350"
    ],
    [
     1866514456,
     2,
     "test eax, eax"
    ],
    [
     1866514458,
     2,
     "je 0x6f40c03c"
    ],
    [
     1866514460,
     2,
     "xor ecx, ecx"
    ],
    [
     1866514462,
     7,
     "cmp dword ptr [eax + 0xc], 0x2b61676c"
    ],
    [
     1866514469,
     3,
     "cmove ecx, eax"
    ],
    [
     1866514472,
     2,
     "test ecx, ecx"
    ],
    [
     1866514474,
     2,
     "je 0x6f40c03c"
    ],
    [
     1866514476,
     4,
     "cmp dword ptr [ecx + 0x20], 0"
    ],
    [
     1866514480,
     2,
     "jne 0x6f40c03c"
    ],
    [
     1866514482,
     3,
     "push dword ptr [ebp + 8]"
    ],
    [
     1866514485,
     2,
     "mov ecx, edi"
    ],
    [
     1866514487,
     5,
     "call 0x6f40c050"
    ],
    [
     1866514492,
     1,
     "inc esi"
    ],
    [
     1866514493,
     3,
     "cmp esi, dword ptr [ebp - 4]"
    ],
    [
     1866514496,
     2,
     "jb 0x6f40c000"
    ],
    [
     1866514498,
     1,
     "pop edi"
    ],
    [
     1866514499,
     1,
     "pop esi"
    ],
    [
     1866514500,
     1,
     "pop ebx"
    ],
    [
     1866514501,
     2,
     "mov esp, ebp"
    ],
    [
     1866514503,
     1,
     "pop ebp"
    ],
    [
     1866514504,
     3,
     "ret 4"
    ]
   ],
   "out_calls": [
    [
     1866514451,
     "0x6f037350"
    ],
    [
     1866514487,
     "0x6f40c050"
    ]
   ],
   "vt_calls": [],
   "term": "ret 4"
  },
  "0x6f41d620": {
   "start": 1866585632,
   "end": 1866585822,
   "bytes": 190,
   "insns": 67,
   "boundary": "ret+cc(2)",
   "sha": "ad3e0ee277c314a25dfb67160f60ddb239742d9b53995b0723258ce98c98d829",
   "head8": "558bec6aff680094",
   "seq": [
    [
     1866585632,
     1,
     "push ebp"
    ],
    [
     1866585633,
     2,
     "mov ebp, esp"
    ],
    [
     1866585635,
     2,
     "push -1"
    ],
    [
     1866585637,
     5,
     "push 0x6f8e9400"
    ],
    [
     1866585642,
     6,
     "mov eax, dword ptr fs:[0]"
    ],
    [
     1866585648,
     1,
     "push eax"
    ],
    [
     1866585649,
     1,
     "push ecx"
    ],
    [
     1866585650,
     1,
     "push ebx"
    ],
    [
     1866585651,
     1,
     "push esi"
    ],
    [
     1866585652,
     1,
     "push edi"
    ],
    [
     1866585653,
     5,
     "mov eax, dword ptr [0x6fb6a774]"
    ],
    [
     1866585658,
     2,
     "xor eax, ebp"
    ],
    [
     1866585660,
     1,
     "push eax"
    ],
    [
     1866585661,
     3,
     "lea eax, [ebp - 0xc]"
    ],
    [
     1866585664,
     6,
     "mov dword ptr fs:[0], eax"
    ],
    [
     1866585670,
     2,
     "mov edi, ecx"
    ],
    [
     1866585672,
     3,
     "mov dword ptr [ebp - 0x10], edi"
    ],
    [
     1866585675,
     3,
     "mov eax, dword ptr [ebp + 8]"
    ],
    [
     1866585678,
     2,
     "xor esi, esi"
    ],
    [
     1866585680,
     3,
     "mov dword ptr [ebp + 8], esi"
    ],
    [
     1866585683,
     3,
     "mov ebx, dword ptr [eax + 0x10]"
    ],
    [
     1866585686,
     3,
     "mov dword ptr [ebp - 4], esi"
    ],
    [
     1866585689,
     2,
     "test ebx, ebx"
    ],
    [
     1866585691,
     2,
     "je 0x6f41d683"
    ],
    [
     1866585693,
     5,
     "call 0x6f667470"
    ],
    [
     1866585698,
     2,
     "mov edx, dword ptr [ebx]"
    ],
    [
     1866585700,
     2,
     "mov ecx, ebx"
    ],
    [
     1866585702,
     2,
     "mov edi, eax"
    ],
    [
     1866585704,
     3,
     "call dword ptr [edx + 0x1c]"
    ],
    [
     1866585707,
     2,
     "mov edx, edi"
    ],
    [
     1866585709,
     2,
     "mov ecx, eax"
    ],
    [
     1866585711,
     5,
     "call 0x6f02fbf0"
    ],
    [
     1866585716,
     3,
     "mov edi, dword ptr [ebp - 0x10]"
    ],
    [
     1866585719,
     2,
     "test eax, eax"
    ],
    [
     1866585721,
     2,
     "je 0x6f41d683"
    ],
    [
     1866585723,
     3,
     "inc dword ptr [ebx + 4]"
    ],
    [
     1866585726,
     2,
     "mov esi, ebx"
    ],
    [
     1866585728,
     3,
     "mov dword ptr [ebp + 8], esi"
    ],
    [
     1866585731,
     7,
     "mov dword ptr [ebp - 4], 1"
    ],
    [
     1866585738,
     2,
     "test esi, esi"
    ],
    [
     1866585740,
     2,
     "je 0x6f41d6b4"
    ],
    [
     1866585742,
     6,
     "mov ecx, dword ptr [edi + 0xa0]"
    ],
    [
     1866585748,
     6,
     "lea eax, [esi + 0x164]"
    ],
    [
     1866585754,
     1,
     "push edi"
    ],
    [
     1866585755,
     1,
     "push eax"
    ],
    [
     1866585756,
     5,
     "call 0x6f046470"
    ],
    [
     1866585761,
     6,
     "push dword ptr [edi + 0xb4]"
    ],
    [
     1866585767,
     2,
     "mov ecx, esi"
    ],
    [
     1866585769,
     6,
     "push dword ptr [edi + 0xb0]"
    ],
    [
     1866585775,
     5,
     "call 0x6f65aa20"
    ],
    [
     1866585780,
     7,
     "mov dword ptr [ebp - 4], 0xffffffff"
    ],
    [
     1866585787,
     2,
     "test esi, esi"
    ],
    [
     1866585789,
     2,
     "je 0x6f41d6ca"
    ],
    [
     1866585791,
     3,
     "dec dword ptr [esi + 4]"
    ],
    [
     1866585794,
     2,
     "jne 0x6f41d6ca"
    ],
    [
     1866585796,
     2,
     "mov eax, dword ptr [esi]"
    ],
    [
     1866585798,
     2,
     "mov ecx, esi"
    ],
    [
     1866585800,
     2,
     "call dword ptr [eax]"
    ],
    [
     1866585802,
     3,
     "mov ecx, dword ptr [ebp - 0xc]"
    ],
    [
     1866585805,
     7,
     "mov dword ptr fs:[0], ecx"
    ],
    [
     1866585812,
     1,
     "pop ecx"
    ],
    [
     1866585813,
     1,
     "pop edi"
    ],
    [
     1866585814,
     1,
     "pop esi"
    ],
    [
     1866585815,
     1,
     "pop ebx"
    ],
    [
     1866585816,
     2,
     "mov esp, ebp"
    ],
    [
     1866585818,
     1,
     "pop ebp"
    ],
    [
     1866585819,
     3,
     "ret 4"
    ]
   ],
   "out_calls": [
    [
     1866585693,
     "0x6f667470"
    ],
    [
     1866585711,
     "0x6f02fbf0"
    ],
    [
     1866585756,
     "0x6f046470"
    ],
    [
     1866585775,
     "0x6f65aa20"
    ]
   ],
   "vt_calls": [
    [
     1866585704,
     "call dword ptr [edx + 0x1c]"
    ],
    [
     1866585800,
     "call dword ptr [eax]"
    ]
   ],
   "term": "ret 4"
  },
  "0x6f46f270": {
   "start": 1866920560,
   "end": 1866920587,
   "bytes": 27,
   "insns": 10,
   "boundary": "ret+cc(5)",
   "sha": "10401f7ea0a914a25cf26bea0440fd1915887ef7eb426275aa28b50dfd97a88a",
   "head8": "558bec8b89e80100",
   "seq": [
    [
     1866920560,
     1,
     "push ebp"
    ],
    [
     1866920561,
     2,
     "mov ebp, esp"
    ],
    [
     1866920563,
     6,
     "mov ecx, dword ptr [ecx + 0x1e8]"
    ],
    [
     1866920569,
     2,
     "test ecx, ecx"
    ],
    [
     1866920571,
     2,
     "je 0x6f46f287"
    ],
    [
     1866920573,
     2,
     "push 1"
    ],
    [
     1866920575,
     3,
     "push dword ptr [ebp + 8]"
    ],
    [
     1866920578,
     5,
     "call 0x6f3e9fa0"
    ],
    [
     1866920583,
     1,
     "pop ebp"
    ],
    [
     1866920584,
     3,
     "ret 4"
    ]
   ],
   "out_calls": [
    [
     1866920578,
     "0x6f3e9fa0"
    ]
   ],
   "vt_calls": [],
   "term": "ret 4"
  },
  "0x6f408580": {
   "start": 1866499456,
   "end": 1866499514,
   "bytes": 58,
   "insns": 21,
   "boundary": "ret+cc(6)",
   "sha": "89cc29e9f66a6914f49d037761fad5b425c0f88263b2d7881f276db45f2130c1",
   "head8": "558bec8b55088b42",
   "seq": [
    [
     1866499456,
     1,
     "push ebp"
    ],
    [
     1866499457,
     2,
     "mov ebp, esp"
    ],
    [
     1866499459,
     3,
     "mov edx, dword ptr [ebp + 8]"
    ],
    [
     1866499462,
     3,
     "mov eax, dword ptr [edx + 8]"
    ],
    [
     1866499465,
     5,
     "sub eax, 0xd01b4"
    ],
    [
     1866499470,
     2,
     "je 0x6f4085ab"
    ],
    [
     1866499472,
     1,
     "dec eax"
    ],
    [
     1866499473,
     2,
     "je 0x6f40859c"
    ],
    [
     1866499475,
     3,
     "mov dword ptr [ebp + 8], edx"
    ],
    [
     1866499478,
     1,
     "pop ebp"
    ],
    [
     1866499479,
     5,
     "jmp 0x6f6bb960"
    ],
    [
     1866499484,
     1,
     "push edx"
    ],
    [
     1866499485,
     5,
     "call 0x6f41d620"
    ],
    [
     1866499490,
     5,
     "mov eax, 1"
    ],
    [
     1866499495,
     1,
     "pop ebp"
    ],
    [
     1866499496,
     3,
     "ret 4"
    ],
    [
     1866499499,
     1,
     "push edx"
    ],
    [
     1866499500,
     5,
     "call 0x6f3e9a00"
    ],
    [
     1866499505,
     5,
     "mov eax, 1"
    ],
    [
     1866499510,
     1,
     "pop ebp"
    ],
    [
     1866499511,
     3,
     "ret 4"
    ]
   ],
   "out_calls": [
    [
     1866499485,
     "0x6f41d620"
    ],
    [
     1866499500,
     "0x6f3e9a00"
    ]
   ],
   "vt_calls": [],
   "term": "ret 4"
  },
  "0x6f6bb960": {
   "start": 1869330784,
   "end": 1869330858,
   "bytes": 74,
   "insns": 29,
   "boundary": "ret+cc(6)",
   "sha": "64e39d472d90157500f383d0a4606b2e8e6c93edfdf7350a91bc11ea525c3169",
   "head8": "558bec8b4508568b",
   "seq": [
    [
     1869330784,
     1,
     "push ebp"
    ],
    [
     1869330785,
     2,
     "mov ebp, esp"
    ],
    [
     1869330787,
     3,
     "mov eax, dword ptr [ebp + 8]"
    ],
    [
     1869330790,
     1,
     "push esi"
    ],
    [
     1869330791,
     2,
     "mov esi, ecx"
    ],
    [
     1869330793,
     3,
     "mov eax, dword ptr [eax + 8]"
    ],
    [
     1869330796,
     5,
     "sub eax, 0xd019f"
    ],
    [
     1869330801,
     2,
     "je 0x6f6bb998"
    ],
    [
     1869330803,
     3,
     "sub eax, 0x25"
    ],
    [
     1869330806,
     2,
     "je 0x6f6bb97f"
    ],
    [
     1869330808,
     2,
     "xor eax, eax"
    ],
    [
     1869330810,
     1,
     "pop esi"
    ],
    [
     1869330811,
     1,
     "pop ebp"
    ],
    [
     1869330812,
     3,
     "ret 4"
    ],
    [
     1869330815,
     3,
     "lea ecx, [esi + 0x2c]"
    ],
    [
     1869330818,
     5,
     "call 0x6f0434f0"
    ],
    [
     1869330823,
     2,
     "mov eax, dword ptr [esi]"
    ],
    [
     1869330825,
     2,
     "mov ecx, esi"
    ],
    [
     1869330827,
     3,
     "call dword ptr [eax + 0x5c]"
    ],
    [
     1869330830,
     5,
     "mov eax, 1"
    ],
    [
     1869330835,
     1,
     "pop esi"
    ],
    [
     1869330836,
     1,
     "pop ebp"
    ],
    [
     1869330837,
     3,
     "ret 4"
    ],
    [
     1869330840,
     2,
     "mov eax, dword ptr [esi]"
    ],
    [
     1869330842,
     6,
     "call dword ptr [eax + 0x9c]"
    ],
    [
     1869330848,
     5,
     "mov eax, 1"
    ],
    [
     1869330853,
     1,
     "pop esi"
    ],
    [
     1869330854,
     1,
     "pop ebp"
    ],
    [
     1869330855,
     3,
     "ret 4"
    ]
   ],
   "out_calls": [
    [
     1869330818,
     "0x6f0434f0"
    ]
   ],
   "vt_calls": [
    [
     1869330827,
     "call dword ptr [eax + 0x5c]"
    ],
    [
     1869330842,
     "call dword ptr [eax + 0x9c]"
    ]
   ],
   "term": "ret 4"
  }
 },
 "census": {
  "0x6f247c30": {
   "e8": [
    "0x6f3df456",
    "0x6f3e0257",
    "0x6f3e06ba",
    "0x6f3f9111",
    "0x6f3f91e1",
    "0x6f3f92a2",
    "0x6f404b59",
    "0x6f404c43",
    "0x6f404d12",
    "0x6f40bc41",
    "0x6f40f5b1",
    "0x6f413063",
    "0x6f413846",
    "0x6f413b73",
    "0x6f413dc6",
    "0x6f413ef5",
    "0x6f413f93",
    "0x6f415703",
    "0x6f4164f4",
    "0x6f4168c6",
    "0x6f89bb63",
    "0x6f8a0097"
   ],
   "e9": [],
   "dw": {},
   "windows": {
    "0x6f3df456": {
     "kind": "e8",
     "after": "8945e885c074303bc3752c8b",
     "prev": [
      "0x6f3df454",
      "mov ecx, edi"
     ],
     "host": "0x6f3df340",
     "how": "outermost"
    },
    "0x6f3e0257": {
     "kind": "e8",
     "after": "3bf00f85870000008b4df057",
     "prev": [
      "0x6f3e0255",
      "mov ecx, eax"
     ],
     "host": "0x6f3e00c0",
     "how": "outermost"
    },
    "0x6f3e06ba": {
     "kind": "e8",
     "after": "89450c85c00f84800000003b",
     "prev": [
      "0x6f3e06b8",
      "mov ecx, eax"
     ],
     "host": "0x6f3e0540",
     "how": "known"
    },
    "0x6f3f9111": {
     "kind": "e8",
     "after": "8bc885c97405395930740a46",
     "prev": [
      "0x6f3f9110",
      "push esi"
     ],
     "host": "0x6f3f90a0",
     "how": "outermost"
    },
    "0x6f3f91e1": {
     "kind": "e8",
     "after": "8bf885ff74278b5f306a016a",
     "prev": [
      "0x6f3f91e0",
      "push esi"
     ],
     "host": "0x6f3f9170",
     "how": "outermost"
    },
    "0x6f3f92a2": {
     "kind": "e8",
     "after": "8bf885ff74278b5f306a016a",
     "prev": [
      "0x6f3f92a1",
      "push esi"
     ],
     "host": "0x6f3f9260",
     "how": "outermost"
    },
    "0x6f404b59": {
     "kind": "e8",
     "after": "85c07405395830740a463bf7",
     "prev": [
      "0x6f404b58",
      "push esi"
     ],
     "host": "0x6f404b00",
     "how": "outermost"
    },
    "0x6f404c43": {
     "kind": "e8",
     "after": "85c07405397830740a463bf3",
     "prev": [
      "0x6f404c41",
      "mov ecx, eax"
     ],
     "host": "0x6f404b90",
     "how": "outermost"
    },
    "0x6f404d12": {
     "kind": "e8",
     "after": "8bf885ff74278b5f306a016a",
     "prev": [
      "0x6f404d11",
      "push esi"
     ],
     "host": "0x6f404cd0",
     "how": "outermost"
    },
    "0x6f40bc41": {
     "kind": "e8",
     "after": "8bf08975fc85f60f848a0100",
     "prev": [
      "0x6f40bc3f",
      "mov ecx, edi"
     ],
     "host": "0x6f40bc30",
     "how": "outermost"
    },
    "0x6f40f5b1": {
     "kind": "e8",
     "after": "85c07405395830740a463bf7",
     "prev": [
      "0x6f40f5b0",
      "push esi"
     ],
     "host": "0x6f40f550",
     "how": "outermost"
    },
    "0x6f413063": {
     "kind": "e8",
     "after": "8bf885ff0f84850000008b47",
     "prev": [
      "0x6f413061",
      "mov ecx, edi"
     ],
     "host": "0x6f412f90",
     "how": "outermost"
    },
    "0x6f413846": {
     "kind": "e8",
     "after": "8bd885db0f84a50000008b4b",
     "prev": [
      "0x6f413844",
      "mov ecx, eax"
     ],
     "host": "0x6f413760",
     "how": "outermost"
    },
    "0x6f413b73": {
     "kind": "e8",
     "after": "8bf885ff0f84870000008b47",
     "prev": [
      "0x6f413b71",
      "mov ecx, ebx"
     ],
     "host": "0x6f413af0",
     "how": "outermost"
    },
    "0x6f413dc6": {
     "kind": "e8",
     "after": "85c074268bc8e84a3c25008b",
     "prev": [
      "0x6f413dc5",
      "push esi"
     ],
     "host": "0x6f413d30",
     "how": "outermost"
    },
    "0x6f413ef5": {
     "kind": "e8",
     "after": "85c074268bc8e81b3b25008b",
     "prev": [
      "0x6f413ef3",
      "mov ecx, ebx"
     ],
     "host": "0x6f413e80",
     "how": "outermost"
    },
    "0x6f413f93": {
     "kind": "e8",
     "after": "85c074268bc8e87d3a25008b",
     "prev": [
      "0x6f413f91",
      "mov ecx, ebx"
     ],
     "host": "0x6f413f40",
     "how": "outermost"
    },
    "0x6f415703": {
     "kind": "e8",
     "after": "8bf085f60f84250100008b46",
     "prev": [
      "0x6f415701",
      "mov ecx, eax"
     ],
     "host": "0x6f4156c0",
     "how": "outermost"
    },
    "0x6f4164f4": {
     "kind": "e8",
     "after": "8bd885db0f84dd0000008b43",
     "prev": [
      "0x6f4164f2",
      "mov ecx, eax"
     ],
     "host": "0x6f416400",
     "how": "outermost"
    },
    "0x6f4168c6": {
     "kind": "e8",
     "after": "8bf885ff0f84f00000008b47",
     "prev": [
      "0x6f4168c4",
      "mov ecx, eax"
     ],
     "host": "0x6f416860",
     "how": "outermost"
    },
    "0x6f89bb63": {
     "kind": "e8",
     "after": "85c074088b4d08394830741b",
     "prev": [
      "0x6f89bb61",
      "mov ecx, ebx"
     ],
     "host": "0x6f89ba40",
     "how": "outermost"
    },
    "0x6f8a0097": {
     "kind": "e8",
     "after": "85c0740c8b4d083948300f84",
     "prev": [
      "0x6f8a0095",
      "mov ecx, ebx"
     ],
     "host": "0x6f89fef0",
     "how": "outermost"
    }
   }
  },
  "0x6f358c90": {
   "e8": [
    "0x6f563e93",
    "0x6f5682ac"
   ],
   "e9": [],
   "dw": {},
   "windows": {
    "0x6f563e93": {
     "kind": "e8",
     "after": "eb1583f80174108b078bcf6a",
     "prev": [
      "0x6f563e91",
      "mov ecx, eax"
     ],
     "host": "0x6f563d20",
     "how": "outermost"
    },
    "0x6f5682ac": {
     "kind": "e8",
     "after": "eb118b068bce6a016a00ff75",
     "prev": [
      "0x6f5682aa",
      "mov ecx, edi"
     ],
     "host": "0x6f568130",
     "how": "known"
    }
   }
  },
  "0x6f3dcbd0": {
   "e8": [
    "0x6f3e06e6",
    "0x6f40bc5f"
   ],
   "e9": [],
   "dw": {},
   "windows": {
    "0x6f3e06e6": {
     "kind": "e8",
     "after": "8bf885ff755e8b7d0c8b4f30",
     "prev": [
      "0x6f3e06e4",
      "mov ecx, ebx"
     ],
     "host": "0x6f3e0540",
     "how": "known"
    },
    "0x6f40bc5f": {
     "kind": "e8",
     "after": "85c00f85710100008b83a400",
     "prev": [
      "0x6f40bc5d",
      "mov ecx, ebx"
     ],
     "host": "0x6f40bc30",
     "how": "outermost"
    }
   }
  },
  "0x6f3e9a00": {
   "e8": [
    "0x6f4085ac"
   ],
   "e9": [],
   "dw": {},
   "windows": {
    "0x6f4085ac": {
     "kind": "e8",
     "after": "b8010000005dc20400cccccc",
     "prev": [
      "0x6f4085ab",
      "push edx"
     ],
     "host": "0x6f408360",
     "how": "known"
    }
   }
  },
  "0x6f3fc700": {
   "e8": [
    "0x6f40838b"
   ],
   "e9": [],
   "dw": {},
   "windows": {
    "0x6f40838b": {
     "kind": "e8",
     "after": "5f5eb8010000005b5dc20400",
     "prev": [
      "0x6f408384",
      "jmp dword ptr [eax*4 + 0x6f4084d0]"
     ],
     "host": "0x6f408360",
     "how": "known"
    }
   }
  },
  "0x6f4053a0": {
   "e8": [
    "0x6f40839c"
   ],
   "e9": [],
   "dw": {},
   "windows": {
    "0x6f40839c": {
     "kind": "e8",
     "after": "5f5eb8010000005b5dc20400",
     "prev": [
      "0x6f408399",
      "ret 4"
     ],
     "host": "0x6f408360",
     "how": "known"
    }
   }
  },
  "0x6f40bfe0": {
   "e8": [
    "0x6f3dae12",
    "0x6f3e4c20",
    "0x6f3f089f",
    "0x6f568295",
    "0x6f5878e8",
    "0x6f5889d6"
   ],
   "e9": [],
   "dw": {},
   "windows": {
    "0x6f3dae12": {
     "kind": "e8",
     "after": "8bcfe8022028008bcbe83b9a",
     "prev": [
      "0x6f3dae11",
      "push edi"
     ],
     "host": "0x6f3dac10",
     "how": "outermost"
    },
    "0x6f3e4c20": {
     "kind": "e8",
     "after": "8bcfe8f48127005f8bcbe81c",
     "prev": [
      "0x6f3e4c1f",
      "push edi"
     ],
     "host": "0x6f3e4a20",
     "how": "outermost"
    },
    "0x6f3f089f": {
     "kind": "e8",
     "after": "8b8d68feffff33d2e84f92f6",
     "prev": [
      "0x6f3f089e",
      "push esi"
     ],
     "host": "0x6f3f0360",
     "how": "outermost"
    },
    "0x6f568295": {
     "kind": "e8",
     "after": "8bcee8af83e9ff83be9c0000",
     "prev": [
      "0x6f568294",
      "push ebx"
     ],
     "host": "0x6f568130",
     "how": "known"
    },
    "0x6f5878e8": {
     "kind": "e8",
     "after": "5e5bb8010000005f8be55dc2",
     "prev": [
      "0x6f5878e7",
      "push esi"
     ],
     "host": "0x6f587750",
     "how": "outermost"
    },
    "0x6f5889d6": {
     "kind": "e8",
     "after": "5e5fb8010000005b8be55dc2",
     "prev": [
      "0x6f5889d5",
      "push ebx"
     ],
     "host": "0x6f588800",
     "how": "outermost"
    }
   }
  },
  "0x6f41d620": {
   "e8": [
    "0x6f40859d"
   ],
   "e9": [],
   "dw": {},
   "windows": {
    "0x6f40859d": {
     "kind": "e8",
     "after": "b8010000005dc2040052e84f",
     "prev": [
      "0x6f40859c",
      "push edx"
     ],
     "host": "0x6f408360",
     "how": "known"
    }
   }
  },
  "0x6f46f270": {
   "e8": [
    "0x6f3e4e4a",
    "0x6f400749",
    "0x6f40533e",
    "0x6f408ea1",
    "0x6f46e0e4",
    "0x6f52f4a9",
    "0x6f571029",
    "0x6f5872af",
    "0x6f5bb9d5",
    "0x6f5cab58",
    "0x6f6065ae",
    "0x6f62ed64"
   ],
   "e9": [],
   "dw": {},
   "windows": {
    "0x6f3e4e4a": {
     "kind": "e8",
     "after": "6a016a016a006a006863696d",
     "prev": [
      "0x6f3e4e48",
      "mov ecx, esi"
     ],
     "host": "0x6f3e4c50",
     "how": "outermost"
    },
    "0x6f400749": {
     "kind": "e8",
     "after": "6a008bcfe819ddfeff6a258b",
     "prev": [
      "0x6f400747",
      "mov ecx, esi"
     ],
     "host": "0x6f400710",
     "how": "ccpad"
    },
    "0x6f40533e": {
     "kind": "e8",
     "after": "6a016a016a006a006863696d",
     "prev": [
      "0x6f40533c",
      "mov ecx, esi"
     ],
     "host": "0x6f405270",
     "how": "outermost"
    },
    "0x6f408ea1": {
     "kind": "e8",
     "after": "6a016a016a006a006863696d",
     "prev": [
      "0x6f408e9f",
      "mov ecx, ebx"
     ],
     "host": "0x6f408d70",
     "how": "outermost"
    },
    "0x6f46e0e4": {
     "kind": "e8",
     "after": "6a016a006a016a008bcee888",
     "prev": [
      "0x6f46e0e2",
      "mov ecx, esi"
     ],
     "host": "0x6f46e0b0",
     "how": "outermost"
    },
    "0x6f52f4a9": {
     "kind": "e8",
     "after": "6a018bcfe8d9fdf3ff6a016a",
     "prev": [
      "0x6f52f4a7",
      "mov ecx, edi"
     ],
     "host": "0x6f52f3e0",
     "how": "outermost"
    },
    "0x6f571029": {
     "kind": "e8",
     "after": "6a016a008bcee8678fe7ffff",
     "prev": [
      "0x6f571027",
      "mov ecx, edi"
     ],
     "host": "0x6f570f20",
     "how": "outermost"
    },
    "0x6f5872af": {
     "kind": "e8",
     "after": "6a016a016a006a006863696d",
     "prev": [
      "0x6f5872ad",
      "mov ecx, edi"
     ],
     "host": "0x6f5871d0",
     "how": "known"
    },
    "0x6f5bb9d5": {
     "kind": "e8",
     "after": "6a016a008bcee8bbe5e2ff5f",
     "prev": [
      "0x6f5bb9d3",
      "mov ecx, edi"
     ],
     "host": "0x6f5bb9a0",
     "how": "outermost"
    },
    "0x6f5cab58": {
     "kind": "e8",
     "after": "814b20000400008b8fec0100",
     "prev": [
      "0x6f5cab56",
      "push 0"
     ],
     "host": "0x6f5caaf0",
     "how": "outermost"
    },
    "0x6f6065ae": {
     "kind": "e8",
     "after": "6a016a018bcbe8e239deffba",
     "prev": [
      "0x6f6065ac",
      "push 1"
     ],
     "host": "0x6f606560",
     "how": "outermost"
    },
    "0x6f62ed64": {
     "kind": "e8",
     "after": "8b078bcfff907403000085c0",
     "prev": [
      "0x6f62ed63",
      "push eax"
     ],
     "host": "0x6f62e960",
     "how": "outermost"
    }
   }
  },
  "0x6f408580": {
   "e8": [],
   "e9": [],
   "dw": {
    ".rdata": [
     "0x6f99fe88",
     "0x6fa2f8c0"
    ]
   },
   "windows": {}
  },
  "0x6f6bb960": {
   "e8": [
    "0x6f5d2779"
   ],
   "e9": [
    "0x6f408597",
    "0x6f5d26be",
    "0x6f6bba3f"
   ],
   "dw": {
    ".rdata": [
     "0x6f996c64",
     "0x6f99e910",
     "0x6fa50b4c"
    ]
   },
   "windows": {
    "0x6f5d2779": {
     "kind": "e8",
     "after": "5e5dc20400cccccccccccccc",
     "prev": [
      "0x6f5d2777",
      "mov ecx, esi"
     ],
     "host": "0x6f5d2640",
     "how": "outermost"
    },
    "0x6f408597": {
     "kind": "e9",
     "after": "52e87e500100b8010000005d",
     "prev": [
      "0x6f408596",
      "pop ebp"
     ],
     "host": "0x6f408360",
     "how": "known"
    },
    "0x6f5d26be": {
     "kind": "e9",
     "after": "908b265d6f61265d6f6f265d",
     "prev": [
      "0x6f5d26bd",
      "pop ebp"
     ],
     "host": "0x6f5d2640",
     "how": "outermost"
    },
    "0x6f6bba3f": {
     "kind": "e9",
     "after": "01ba6b6f0fba6b6f1dba6b6f",
     "prev": [
      "0x6f6bba3e",
      "pop ebp"
     ],
     "host": "0x6f6bb9e0",
     "how": "outermost"
    }
   }
  }
 },
 "hosts": {
  "0x6f3dac10": {
   "bytes": 542,
   "insns": 191,
   "boundary": "ret+cc(2)",
   "head8": "558bec83ec445356",
   "sha": "45afaa84a06f077b4f19d5b4ec134db588edc143e63980a732860cfada5d6772"
  },
  "0x6f3df340": {
   "bytes": 524,
   "insns": 179,
   "boundary": "jmp+cc(4)",
   "head8": "558bec6aff68405a",
   "sha": "8e2ff94d0beaf4955526bed91d87587bd1de11e519c59961d72df0c05bcf54a6"
  },
  "0x6f3e00c0": {
   "bytes": 604,
   "insns": 192,
   "boundary": "ret+cc(4)",
   "head8": "558bec6aff68005b",
   "sha": "0fef7f2e670f668fb93aca7f6a9a923e4c0b9c6bd539fcc6d04ea5e587c571fd"
  },
  "0x6f3e4a20": {
   "bytes": 553,
   "insns": 188,
   "boundary": "ret+cc(7)",
   "head8": "558bec83ec4c538b",
   "sha": "9c9322ede107a51eaa4b218f08f2239d1c3938116b234aed250ac14eadca6c14"
  },
  "0x6f3e4c50": {
   "bytes": 636,
   "insns": 184,
   "boundary": "ret+cc(4)",
   "head8": "558bec81ec940000",
   "sha": "d15cdf5d7c73b5f6b1c4dd95fc4123fb30ce6d35f37b9f5395ec60192c8ee654"
  },
  "0x6f3f0360": {
   "bytes": 1418,
   "insns": 380,
   "boundary": "ret+cc(6)",
   "head8": "558bec6aff68fb64",
   "sha": "20625a393dbdc89eb7a9b46fc6909c4fd45fbd297c3079a2e489abf4dd8429c2"
  },
  "0x6f3f90a0": {
   "bytes": 196,
   "insns": 73,
   "boundary": "ret+cc(12)",
   "head8": "558bec518b413085",
   "sha": "ffc097112e4201ff3acfd13373d058b821042dcecf4f528b98a2f53d16ff51d7"
  },
  "0x6f3f9170": {
   "bytes": 231,
   "insns": 87,
   "boundary": "ret+cc(9)",
   "head8": "558bec83ec08568b",
   "sha": "7b9d4e8a692d15879e9fcd32f5ec8d337bcd88a2dcb734834bf06e04ae32c794"
  },
  "0x6f3f9260": {
   "bytes": 184,
   "insns": 70,
   "boundary": "ret+cc(8)",
   "head8": "558bec8b413083ec",
   "sha": "1e71694b71593d83447fdd9f8a5a41ebdc0eb89e396258ac787f843f42564b9e"
  },
  "0x6f400710": {
   "bytes": 103,
   "insns": 40,
   "boundary": "ret+cc(9)",
   "head8": "56578bf98b773085",
   "sha": "74c3f460e6c1d4de583ff1d48c61c3e02425f3e7fd2480954af8f04131f8c302"
  },
  "0x6f404b00": {
   "bytes": 138,
   "insns": 59,
   "boundary": "ret+cc(6)",
   "head8": "558bec518b413085",
   "sha": "3aa68cfab3b7d181c103b15a89348e52e2ab975c32d35e5d29e238572536d9b1"
  },
  "0x6f404b90": {
   "bytes": 228,
   "insns": 94,
   "boundary": "ret+cc(12)",
   "head8": "558bec5153568bf1",
   "sha": "0418fd4dcd92ec7601bfcc772cff9b349213ee9228fce811b2c882f93df882b8"
  },
  "0x6f404cd0": {
   "bytes": 152,
   "insns": 62,
   "boundary": "ret+cc(8)",
   "head8": "558bec8b413083ec",
   "sha": "11d5c08a0b381bdc45df0c0b009dda8650b0b8b8665901cecd9d9caba517e8d4"
  },
  "0x6f405270": {
   "bytes": 297,
   "insns": 105,
   "boundary": "ret+cc(7)",
   "head8": "558bec51568b7508",
   "sha": "7b6516ae28446adb48d525b715ebdd76dc6423bd6b3ccbaf82516120614aa14c"
  },
  "0x6f408d70": {
   "bytes": 431,
   "insns": 127,
   "boundary": "ret+cc(1)",
   "head8": "558bec81ec880100",
   "sha": "1e353de5aa7f5d528051fadcaa47d697e31f6c86c248b7763ab3eee4998b55d3"
  },
  "0x6f40bc30": {
   "bytes": 438,
   "insns": 154,
   "boundary": "ret+cc(10)",
   "head8": "558bec51535657ff",
   "sha": "4bb3e2118ae4db866b837bca2754278d614a7a16825578f184871ef5fcbdbb1b"
  },
  "0x6f40f550": {
   "bytes": 159,
   "insns": 64,
   "boundary": "ret+cc(1)",
   "head8": "558bec518b413085",
   "sha": "ac8c7dc85cc4222296a562b605d095ea98df62af8c6ed819f393abd22b09619c"
  },
  "0x6f412f90": {
   "bytes": 381,
   "insns": 130,
   "boundary": "ret+cc(3)",
   "head8": "558bec83ec10837d",
   "sha": "48384de73bd80dd5d9b730d2bfee16f6a5b0f28fe71727c066b1c52fd0face6d"
  },
  "0x6f413760": {
   "bytes": 435,
   "insns": 145,
   "boundary": "ret+cc(12)",
   "head8": "558bec83ec0c5657",
   "sha": "29e5de40346b65a3346ee4c93a0c649867bea67e1a9bb02e27428391515688f8"
  },
  "0x6f413af0": {
   "bytes": 303,
   "insns": 102,
   "boundary": "ret+cc(1)",
   "head8": "558bec83ec085356",
   "sha": "28bf16cf96b3f25da6ee1a48d7777068ae0652a71df489ffec2cc829c713cfac"
  },
  "0x6f413d30": {
   "bytes": 214,
   "insns": 78,
   "boundary": "ret+cc(10)",
   "head8": "558bec51837d0800",
   "sha": "20242bf529b7e873783e6f3d34d2d903e7b3b051c32ada4898ef0992cb787a16"
  },
  "0x6f413e80": {
   "bytes": 182,
   "insns": 65,
   "boundary": "ret+cc(10)",
   "head8": "558bec51837d0800",
   "sha": "1f0d5d7ca325ca5b3e375306b023c9b34affa1c3ce3c64eeb7ffb259c8f9a43f"
  },
  "0x6f413f40": {
   "bytes": 146,
   "insns": 51,
   "boundary": "ret+cc(12)",
   "head8": "558bec837d08000f",
   "sha": "e9acccbd2dafacfb81e84d4026a0bcaec0309cb83b66c3253b41d89837eed030"
  },
  "0x6f4156c0": {
   "bytes": 394,
   "insns": 124,
   "boundary": "ret+cc(6)",
   "head8": "558bec81ec900100",
   "sha": "275e223bee11f505d1afd44bbf4780b1954e567c60197e15f082fd5ce44b2bde"
  },
  "0x6f416400": {
   "bytes": 602,
   "insns": 195,
   "boundary": "ret+cc(6)",
   "head8": "558bec81ec380100",
   "sha": "d87eca7709f8b0afb7fde59f3a83f78d37be1b1f7535253203e7bdfcbdef1b1c"
  },
  "0x6f416860": {
   "bytes": 376,
   "insns": 123,
   "boundary": "ret+cc(8)",
   "head8": "558bec81ec300100",
   "sha": "ee3ef20b6f369bcca7c692cd25f374fa33e00db2bd3aedbb65fc634f3647fac9"
  },
  "0x6f46e0b0": {
   "bytes": 94,
   "insns": 35,
   "boundary": "ret+cc(2)",
   "head8": "568bf1ff86580100",
   "sha": "0137de2cf9614fa1e0be6e595324434f54440afba750e38ba34eede0462fc88d"
  },
  "0x6f52f3e0": {
   "bytes": 232,
   "insns": 87,
   "boundary": "ret+cc(8)",
   "head8": "558bec83ec08568b",
   "sha": "b268fa4fea55263e4d819ec9c31f3160b4a705c5b40913595151d5036cd9cfa2"
  },
  "0x6f563d20": {
   "bytes": 438,
   "insns": 147,
   "boundary": "ret+cc(10)",
   "head8": "558bec51538b5d08",
   "sha": "c4c967d536b04bef14fb16d4b5f3c159f0c059c6a14386df4a51b270afa72622"
  },
  "0x6f570f20": {
   "bytes": 425,
   "insns": 152,
   "boundary": "ret+cc(7)",
   "head8": "558bec5153568bf1",
   "sha": "308a8a3bdf5ef0a63f6b4d47359bc43e1ca7b7199a2534e3aaaa1ff43d507b28"
  },
  "0x6f587750": {
   "bytes": 427,
   "insns": 154,
   "boundary": "ret+cc(5)",
   "head8": "558bec8b450883ec",
   "sha": "3ceb6fa5b273f60107199750d1bd4ed50599f1af2330fb90a49947420963475d"
  },
  "0x6f588800": {
   "bytes": 489,
   "insns": 166,
   "boundary": "ret+cc(7)",
   "head8": "558bec8b450883ec",
   "sha": "4438f44da95e43ed437c989de9280357d54fce6a5d3ac2b30718bfca14a63be9"
  },
  "0x6f5bb9a0": {
   "bytes": 72,
   "insns": 28,
   "boundary": "ret+cc(8)",
   "head8": "568bf1578b7e3085",
   "sha": "a120b4d6cce0f230d4d33840e060bf3aeb4b26b75a81d538b7931bf611753f6c"
  },
  "0x6f5caaf0": {
   "bytes": 291,
   "insns": 94,
   "boundary": "ret+cc(12)",
   "head8": "558bec53568b750c",
   "sha": "e94044340f3d674fcc2ad8ba7ec7c0cac5cfcd0e0a1d14df6ad005f04e9d729b"
  },
  "0x6f5d2640": {
   "bytes": 323,
   "insns": 116,
   "boundary": "ret+cc(12)",
   "head8": "558bec8b55088b42",
   "sha": "edb5715cfd31b2ec44ccb8878e65bc7fa005839cbfd33aede8fcdaeb69481231"
  },
  "0x6f606560": {
   "bytes": 171,
   "insns": 65,
   "boundary": "ret+cc(5)",
   "head8": "558bec51538bd98b",
   "sha": "606765b9a39eda02f9f3b9fa85794e01a4bc2905f3af1f22291dd68b792726e4"
  },
  "0x6f62e960": {
   "bytes": 1412,
   "insns": 474,
   "boundary": "ret+cc(12)",
   "head8": "558bec83ec445356",
   "sha": "049c94c88f03839b1acdf0f375275eb61e428ac85e3577d266e2e099ab708345"
  },
  "0x6f6bb9e0": {
   "bytes": 237,
   "insns": 89,
   "boundary": "ret+cc(3)",
   "head8": "558bec8b55088b42",
   "sha": "718b2b6cd23412a535b6960dc7f7a16933b83cb9ea49186e8aa3c33cd631a062"
  },
  "0x6f89ba40": {
   "bytes": 372,
   "insns": 135,
   "boundary": "ret+cc(12)",
   "head8": "558bec6aff683017",
   "sha": "99d278f20f1be3ee97ec207215c586a670e6e72aa577259dc13085da64518509"
  },
  "0x6f89fef0": {
   "bytes": 573,
   "insns": 201,
   "boundary": "ret+cc(3)",
   "head8": "558bec6aff684019",
   "sha": "4a0eb6c9c17be964622f28e3077c96290a7a098d11efee70d467332fac46f063"
  }
 },
 "host_sites": {
  "0x6f3df340": [
   "0x6f3df456"
  ],
  "0x6f3e00c0": [
   "0x6f3e0257"
  ],
  "0x6f3e0540": [
   "0x6f3e06ba",
   "0x6f3e06e6"
  ],
  "0x6f3f90a0": [
   "0x6f3f9111"
  ],
  "0x6f3f9170": [
   "0x6f3f91e1"
  ],
  "0x6f3f9260": [
   "0x6f3f92a2"
  ],
  "0x6f404b00": [
   "0x6f404b59"
  ],
  "0x6f404b90": [
   "0x6f404c43"
  ],
  "0x6f404cd0": [
   "0x6f404d12"
  ],
  "0x6f40bc30": [
   "0x6f40bc41",
   "0x6f40bc5f"
  ],
  "0x6f40f550": [
   "0x6f40f5b1"
  ],
  "0x6f412f90": [
   "0x6f413063"
  ],
  "0x6f413760": [
   "0x6f413846"
  ],
  "0x6f413af0": [
   "0x6f413b73"
  ],
  "0x6f413d30": [
   "0x6f413dc6"
  ],
  "0x6f413e80": [
   "0x6f413ef5"
  ],
  "0x6f413f40": [
   "0x6f413f93"
  ],
  "0x6f4156c0": [
   "0x6f415703"
  ],
  "0x6f416400": [
   "0x6f4164f4"
  ],
  "0x6f416860": [
   "0x6f4168c6"
  ],
  "0x6f89ba40": [
   "0x6f89bb63"
  ],
  "0x6f89fef0": [
   "0x6f8a0097"
  ],
  "0x6f563d20": [
   "0x6f563e93"
  ],
  "0x6f568130": [
   "0x6f568295",
   "0x6f5682ac"
  ],
  "0x6f408360": [
   "0x6f40838b",
   "0x6f40839c",
   "0x6f408597",
   "0x6f40859d",
   "0x6f4085ac"
  ],
  "0x6f3dac10": [
   "0x6f3dae12"
  ],
  "0x6f3e4a20": [
   "0x6f3e4c20"
  ],
  "0x6f3f0360": [
   "0x6f3f089f"
  ],
  "0x6f587750": [
   "0x6f5878e8"
  ],
  "0x6f588800": [
   "0x6f5889d6"
  ],
  "0x6f3e4c50": [
   "0x6f3e4e4a"
  ],
  "0x6f400710": [
   "0x6f400749"
  ],
  "0x6f405270": [
   "0x6f40533e"
  ],
  "0x6f408d70": [
   "0x6f408ea1"
  ],
  "0x6f46e0b0": [
   "0x6f46e0e4"
  ],
  "0x6f52f3e0": [
   "0x6f52f4a9"
  ],
  "0x6f570f20": [
   "0x6f571029"
  ],
  "0x6f5871d0": [
   "0x6f5872af"
  ],
  "0x6f5bb9a0": [
   "0x6f5bb9d5"
  ],
  "0x6f5caaf0": [
   "0x6f5cab58"
  ],
  "0x6f606560": [
   "0x6f6065ae"
  ],
  "0x6f62e960": [
   "0x6f62ed64"
  ],
  "0x6f5d2640": [
   "0x6f5d26be",
   "0x6f5d2779"
  ],
  "0x6f6bb9e0": [
   "0x6f6bba3f"
  ]
 },
 "out_callees": {
  "0x6f3fb230": {
   "bytes": 303,
   "insns": 92,
   "boundary": "ret+cc(1)",
   "head8": "558bec83ec18566a",
   "sha": "34be7d63a62e917229ad13114a82d0552655615f955bb014b9b059c6fab84e1c",
   "term": "ret",
   "docs_zero": true,
   "docs_hits": [],
   "summ_count": 1
  },
  "0x6f404910": {
   "bytes": 303,
   "insns": 92,
   "boundary": "ret+cc(1)",
   "head8": "558bec83ec18566a",
   "sha": "75aa0c58e0989086a8e4d65e22333e46e60f696f53d2af2273f3d76b9d58758e",
   "term": "ret",
   "docs_zero": true,
   "docs_hits": [],
   "summ_count": 1
  },
  "0x6f40c050": {
   "bytes": 359,
   "insns": 128,
   "boundary": "ret+cc(9)",
   "head8": "558bec6aff68988d",
   "sha": "db5ce924612e2702c0d421ac55ba9610ce34964aa2592e84bb56bf280d8b0e13",
   "term": "ret 4",
   "docs_zero": true,
   "docs_hits": [],
   "summ_count": 1
  },
  "0x6f34f1a0": {
   "bytes": 132,
   "insns": 49,
   "boundary": "ret+cc(12)",
   "head8": "558bec56578bf9e8",
   "sha": "e1aa69ef617d89c094e32c9ea197ff83aa0c8a037bf7bf64a994208003644a96",
   "term": "ret 4",
   "docs_zero": true,
   "docs_hits": [],
   "summ_count": 1
  },
  "0x6f045e90": {
   "bytes": 48,
   "insns": 20,
   "boundary": "seamless",
   "head8": "558bec56578bf98b",
   "sha": "e0a685e9c935eb054922e440449be26ee888dc4a3d8865811fa816087916a657",
   "term": "ret 4",
   "docs_zero": true,
   "docs_hits": [],
   "summ_count": 2
  },
  "0x6f66b260": {
   "bytes": 455,
   "insns": 150,
   "boundary": "ret+cc(9)",
   "head8": "558bec6aff6820a7",
   "sha": "d1841f7c9a6d591fdd22fa3765f55cd044f374462da1edc3b49e93de112084d6",
   "term": "ret 8",
   "docs_zero": true,
   "docs_hits": [],
   "summ_count": 2
  },
  "0x6f0461f0": {
   "bytes": 99,
   "insns": 40,
   "boundary": "ret+cc(12)",
   "head8": "558bec53568bf157",
   "sha": "437c185b8a426c27ef2334b42177fab204473eb684364cd0f91157f728653bc1",
   "term": "ret 0xc",
   "docs_zero": false,
   "docs_hits": [
    "docs\\evidence\\e0309.md"
   ],
   "summ_count": 2
  },
  "0x6f046470": {
   "bytes": 97,
   "insns": 40,
   "boundary": "ret+cc(12)",
   "head8": "558bec5356578bf9",
   "sha": "711095b85a900d4113e109759be731de9ff469cb8707617e055bb44870e1877e",
   "term": "ret 8",
   "docs_zero": true,
   "docs_hits": [],
   "summ_count": 2
  },
  "0x6f65aa20": {
   "bytes": 184,
   "insns": 65,
   "boundary": "ret+cc(8)",
   "head8": "558bec53568bf18b",
   "sha": "f0d6a42ea9832adfcffda471c9f19232f0d22e3e5785ea72926aa1f7833a6c02",
   "term": "ret 8",
   "docs_zero": false,
   "docs_hits": [
    "docs\\evidence\\e0250.md",
    "docs\\tracks\\tr-battle.md"
   ],
   "summ_count": 5
  },
  "0x6f3e9fa0": {
   "bytes": 84,
   "insns": 32,
   "boundary": "ret+cc(12)",
   "head8": "558bec568bf18b06",
   "sha": "95eabe32ed80c07f73201454db14c264a14edf659393825fc0af91733b76cff3",
   "term": "ret 8",
   "docs_zero": false,
   "docs_hits": [
    "docs\\evidence\\e0278.md",
    "docs\\evidence\\e0333.md",
    "docs\\evidence\\e0335.md",
    "docs\\tracks\\tr-battle.md"
   ],
   "summ_count": 5
  },
  "0x6f3c64c0": {
   "bytes": 37,
   "insns": 17,
   "boundary": "ret+cc(11)",
   "head8": "568bf18b0e85c974",
   "sha": "95b2515a0a3550b1bbfa725391f8ffb35c3842105f99006b2d98e7b81b95edde",
   "term": "ret",
   "docs_zero": false,
   "docs_hits": [
    "docs/evidence/e0264.md",
    "docs/evidence/e0335.md",
    "docs/tracks/tr-battle.md"
   ],
   "summ_count": 2,
   "crates_hits": [
    "crates/war3/src/world_runtime/attack_chain/death_guard.rs"
   ]
  },
  "0x6f405800": {
   "bytes": 140,
   "insns": 51,
   "boundary": "ret+cc(4)",
   "head8": "558bec6aff688889",
   "sha": "8e32af23822d919c0452f858e568e82357ba22f8fb97efe388f4d03f45cdb6e7",
   "term": "ret",
   "docs_zero": true,
   "docs_hits": [],
   "summ_count": 0
  },
  "0x6f405770": {
   "bytes": 140,
   "insns": 51,
   "boundary": "ret+cc(4)",
   "head8": "558bec6aff685889",
   "sha": "d92518308350b032371d50246cc6656f1239cc03e89e2176332f3534932d6126",
   "term": "ret",
   "docs_zero": true,
   "docs_hits": [],
   "summ_count": 0
  },
  "0x6f400710": {
   "bytes": 103,
   "insns": 40,
   "boundary": "ret+cc(9)",
   "head8": "56578bf98b773085",
   "sha": "74c3f460e6c1d4de583ff1d48c61c3e02425f3e7fd2480954af8f04131f8c302",
   "term": "ret",
   "docs_zero": true,
   "docs_hits": [],
   "summ_count": 0
  },
  "0x6f34f3a0": {
   "bytes": 134,
   "insns": 44,
   "boundary": "ret+cc(10)",
   "head8": "558bec6aff6871a0",
   "sha": "6f50ba845cf34472fe7809db0e126eaa831c5f82bfdd04ff20dbfe4f0e88324b",
   "term": null,
   "docs_zero": false,
   "docs_hits": [
    "docs/evidence/e0328.md",
    "docs/evidence/e0335.md"
   ],
   "summ_count": 0,
   "domainw_join": {
    "bytes": 134,
    "count": 44,
    "boundary": "ret+cc(10)",
    "e8_count": 479
   }
  }
 },
 "twins": {
  "fc700_53a0": {
   "shape_identical": true,
   "sha_equal": false,
   "diff_pairs": [
    [
     "jg 0x6f3fc723",
     "jg 0x6f4053c3"
    ],
    [
     "jmp 0x6f405800",
     "jmp 0x6f405770"
    ]
   ],
   "tail_targets": {
    "0x6f405800": {
     "bytes": 140,
     "insns": 51,
     "boundary": "ret+cc(4)",
     "head8": "558bec6aff688889",
     "sha": "8e32af23822d919c0452f858e568e82357ba22f8fb97efe388f4d03f45cdb6e7"
    },
    "0x6f405770": {
     "bytes": 140,
     "insns": 51,
     "boundary": "ret+cc(4)",
     "head8": "558bec6aff685889",
     "sha": "d92518308350b032371d50246cc6656f1239cc03e89e2176332f3534932d6126"
    }
   }
  },
  "fb230_4910": {
   "shape_identical": true,
   "sha_equal": false,
   "sha_a": "34be7d63a62e917229ad13114a82d0552655615f955bb014b9b059c6fab84e1c",
   "sha_b": "75aa0c58e0989086a8e4d65e22333e46e60f696f53d2af2273f3d76b9d58758e"
  }
 },
 "template_pair": {
  "shared_callees": [
   "0x6f02fbf0",
   "0x6f667470"
  ],
  "shared_vt": [
   "call dword ptr [eax]",
   "call dword ptr [edx + 0x1c]"
  ],
  "seh_scopes": {
   "0x6f3e9a00": "0x6f8e6080",
   "0x6f41d620": "0x6f8e9400"
  },
  "cookie": "0x6fb6a774"
 },
 "anchors": {
  "0x6f247c30": {
   "0x6f247c33": "mov ecx, dword ptr [ecx + 0x2b4]",
   "0x6f247c39": "mov eax, dword ptr [ebp + 8]",
   "0x6f247c3c": "mov eax, dword ptr [ecx + eax*4]",
   "0x6f247c40": "ret 4"
  },
  "0x6f358c90": {
   "0x6f358c97": "call 0x6f34f3a0",
   "0x6f358c9e": "je 0x6f358ca8",
   "0x6f358ca3": "call 0x6f34f1a0",
   "0x6f358ca9": "ret"
  },
  "0x6f3dcbd0": {
   "0x6f3dcbd3": "mov eax, dword ptr [ecx + 0x30]",
   "0x6f3dcbda": "call 0x6f038ae0",
   "0x6f3dcbe3": "call 0x6f668890",
   "0x6f3dcbed": "call 0x6f3fb230",
   "0x6f3dcbf2": "lea ecx, [edi + 0x50]",
   "0x6f3dcbf7": "call 0x6f039860",
   "0x6f3dcbfe": "mov eax, 0x66666667",
   "0x6f3dcc05": "sar edx, 2",
   "0x6f3dcc14": "mov eax, 8",
   "0x6f3dcc21": "call 0x6f404910",
   "0x6f3dcc26": "lea ecx, [edi + 0x60]",
   "0x6f3dcc45": "mov edx, 9",
   "0x6f3dcc4d": "cmovl eax, edx",
   "0x6f3dcc1b": "ret 4"
  },
  "0x6f3e9a00": {
   "0x6f3e9a05": "push 0x6f8e6080",
   "0x6f3e9a15": "mov eax, dword ptr [0x6fb6a774]",
   "0x6f3e9a3d": "call 0x6f667470",
   "0x6f3e9a48": "call dword ptr [edx + 0x1c]",
   "0x6f3e9a4f": "call 0x6f02fbf0",
   "0x6f3e9a5b": "inc dword ptr [ebx + 4]",
   "0x6f3e9a6e": "mov ecx, dword ptr [edi + 0xa0]",
   "0x6f3e9a74": "lea ebx, [esi + 0x164]",
   "0x6f3e9a7b": "call 0x6f045e90",
   "0x6f3e9a92": "call 0x6f66b260",
   "0x6f3e9a9e": "push 0xd01b5",
   "0x6f3e9aa4": "call 0x6f0461f0",
   "0x6f3e9ab4": "dec dword ptr [esi + 4]",
   "0x6f3e9abd": "call dword ptr [eax]",
   "0x6f3e9ad0": "ret 4"
  },
  "0x6f3fc700": {
   "0x6f3fc703": "cmp dword ptr [esi + 0x3c], 0",
   "0x6f3fc709": "lea ecx, [esi + 0xb8]",
   "0x6f3fc70f": "call 0x6f3c64c0",
   "0x6f3fc716": "call 0x6f3e4860",
   "0x6f3fc71e": "jmp 0x6f405800",
   "0x6f3fc724": "ret"
  },
  "0x6f4053a0": {
   "0x6f4053a3": "cmp dword ptr [esi + 0x3c], 0",
   "0x6f4053a9": "lea ecx, [esi + 0xb8]",
   "0x6f4053af": "call 0x6f3c64c0",
   "0x6f4053b6": "call 0x6f3e4860",
   "0x6f4053be": "jmp 0x6f405770",
   "0x6f4053c4": "ret"
  },
  "0x6f40bfe0": {
   "0x6f40bfe7": "test byte ptr [ebx + 0x20], 0x80",
   "0x6f40bfed": "mov eax, dword ptr [ebx + 0x9c]",
   "0x6f40c000": "mov eax, dword ptr [ebx + 0xa0]",
   "0x6f40c006": "mov edi, dword ptr [eax + esi*4]",
   "0x6f40c013": "call 0x6f037350",
   "0x6f40c01e": "cmp dword ptr [eax + 0xc], 0x2b61676c",
   "0x6f40c025": "cmove ecx, eax",
   "0x6f40c02c": "cmp dword ptr [ecx + 0x20], 0",
   "0x6f40c037": "call 0x6f40c050",
   "0x6f40c048": "ret 4"
  },
  "0x6f41d620": {
   "0x6f41d625": "push 0x6f8e9400",
   "0x6f41d635": "mov eax, dword ptr [0x6fb6a774]",
   "0x6f41d65d": "call 0x6f667470",
   "0x6f41d668": "call dword ptr [edx + 0x1c]",
   "0x6f41d66f": "call 0x6f02fbf0",
   "0x6f41d67b": "inc dword ptr [ebx + 4]",
   "0x6f41d694": "lea eax, [esi + 0x164]",
   "0x6f41d69c": "call 0x6f046470",
   "0x6f41d6af": "call 0x6f65aa20",
   "0x6f41d6bf": "dec dword ptr [esi + 4]",
   "0x6f41d6c8": "call dword ptr [eax]",
   "0x6f41d6db": "ret 4"
  },
  "0x6f46f270": {
   "0x6f46f273": "mov ecx, dword ptr [ecx + 0x1e8]",
   "0x6f46f27b": "je 0x6f46f287",
   "0x6f46f27d": "push 1",
   "0x6f46f282": "call 0x6f3e9fa0",
   "0x6f46f288": "ret 4"
  },
  "0x6f408580": {
   "0x6f408589": "sub eax, 0xd01b4",
   "0x6f408597": "jmp 0x6f6bb960",
   "0x6f40859d": "call 0x6f41d620",
   "0x6f4085ac": "call 0x6f3e9a00",
   "0x6f4085a8": "ret 4"
  },
  "0x6f6bb960": {
   "0x6f6bb96c": "sub eax, 0xd019f",
   "0x6f6bb973": "sub eax, 0x25",
   "0x6f6bb978": "xor eax, eax",
   "0x6f6bb97f": "lea ecx, [esi + 0x2c]",
   "0x6f6bb982": "call 0x6f0434f0",
   "0x6f6bb98b": "call dword ptr [eax + 0x5c]",
   "0x6f6bb99a": "call dword ptr [eax + 0x9c]",
   "0x6f6bb97c": "ret 4"
  }
 },
 "r622_summary_head8_45_note": "558bec8b45"
}
''')


# ---------- S0 identity ----------
check("S0.dll_sha", dll_sha == PIN["dll_sha"])

BODIES = [int(k, 16) for k in sorted(PIN["bodies"], key=lambda x: int(x, 16))]
R622 = PIN["r622_join"]
build_known()

# ---------- S1 extent re-pin (11 bodies) + R622 callee_heads join ----------
for st in BODIES:
    ins, ext, note = walk(st)
    p = PIN["bodies"][hex(st)]
    check(f"S1.{st:X}.insns", len(ins) == p["insns"])
    check(f"S1.{st:X}.boundary", note == p["boundary"])
    body = data[v2o(st): v2o(st) + p["bytes"]]
    check(f"S1.{st:X}.bytes", len(body) == p["bytes"])
    check(f"S1.{st:X}.sha", hashlib.sha256(body).hexdigest() == p["sha"])
    check(f"S1.{st:X}.head8", body[:8].hex() == p["head8"])
    if hex(st) in R622["callee_heads"]:
        check(f"S1.{st:X}.head8_r622_join", body[:8].hex() == R622["callee_heads"][hex(st)])

# known bodies containment basis re-pin (R622 PIN zero drift)
for k, p in R622["known_bodies"].items():
    hv = int(k, 16)
    ins, ext, note = walk(hv)
    b = data[v2o(hv): v2o(hv) + p["bytes"]]
    check(f"S1.known.{k}", len(ins) == p["insns"] and note == p["boundary"]
          and hashlib.sha256(b).hexdigest() == p["sha"] and b[:8].hex() == p["head8"])

# ---------- S2 full SEQ equality ----------
for st in BODIES:
    ins, _, _ = walk(st)
    p = PIN["bodies"][hex(st)]
    seq = [[a, s, t] for a, s, t in ins]
    check(f"S2.{st:X}.seq", seq == p["seq"])
    check(f"S2.{st:X}.term", seq[-1][2] == p["term"])

# ---------- S3 census E8/E9 ----------
for st in BODIES:
    check(f"S3.{st:X}.e8", rel_callers(st, 0xE8) == PIN["census"][hex(st)]["e8"])
    check(f"S3.{st:X}.e9", rel_callers(st, 0xE9) == PIN["census"][hex(st)]["e9"])
check("S3.8597.zero_rel", PIN["census"]["0x6f408580"]["e8"] == [] and PIN["census"]["0x6f408580"]["e9"] == [])

# ---------- S4 dword channels ----------
for st in BODIES:
    check(f"S4.{st:X}.dw", dword_hits(st) == PIN["census"][hex(st)]["dw"])
check("S4.6BB960.rdata3_e247_join", PIN["census"]["0x6f6bb960"]["dw"][".rdata"] == PIN["e247_join"]["dw_sites"])

# ---------- S5 station windows ----------
build_known()
allkinds = {}
for tb in sorted(PIN["census"], key=lambda x: int(x, 16)):
    c = PIN["census"][tb]
    ok = True
    for site_s, w in c["windows"].items():
        site = int(site_s, 16)
        h, how = resolve_host(site)
        prev = prev_via_host(h, site) if h else None
        got = {"kind": w["kind"], "after": w["after"], "prev": prev,
               "host": hex(h) if h else None, "how": how}
        if got != w:
            ok = False
        allkinds[how] = allkinds.get(how, 0) + 1
    check(f"S5.{int(tb, 16):X}.windows", ok)
check("S5.kinds", allkinds == {"outermost": 41, "known": 10, "ccpad": 1})

# ---------- S6 host extents + containment ----------
for h, p in sorted(PIN["hosts"].items(), key=lambda x: int(x[0], 16)):
    hv = int(h, 16)
    ins, ext, note = walk(hv)
    b = data[v2o(hv): v2o(hv) + p["bytes"]]
    check(f"S6.host.{h}", len(ins) == p["insns"] and note == p["boundary"]
          and ext[1] - hv == p["bytes"] and hashlib.sha256(b).hexdigest() == p["sha"]
          and b[:8].hex() == p["head8"])
ok = True
for tb in sorted(PIN["census"], key=lambda x: int(x, 16)):
    for site_s, w in PIN["census"][tb]["windows"].items():
        if w["host"] is None:
            ok = False
            continue
        hv = int(w["host"], 16)
        ins, ext, note = walk(hv)
        ok = ok and (hv <= int(site_s, 16) < ext[1])
check("S6.host_sites.coverage", ok)

# ---------- S7 outgoing callees ----------
docs_files = sorted((Path(ROOT) / "docs").rglob("*.md"))
OUTS = PIN["out_callees"]
for k, p in sorted(OUTS.items(), key=lambda x: int(x[0], 16)):
    hv = int(k, 16)
    ins, ext, note = walk(hv)
    b = data[v2o(hv): v2o(hv) + p["bytes"]]
    check(f"S7.{k}", len(ins) == p["insns"] and note == p["boundary"]
          and ext[1] - hv == p["bytes"] and hashlib.sha256(b).hexdigest() == p["sha"]
          and b[:8].hex() == p["head8"])
# docs-zero set (registration criterion, R622 face-7 recipe)
zero = [k for k, p in OUTS.items() if not any(
    re.search(k[2:].encode(), f.read_bytes(), re.IGNORECASE) for f in docs_files)]
check("S7.docs_zero_set", sorted(zero) == sorted(k for k, p in OUTS.items() if p["docs_zero"]))
# twin pair 1: fc700/53a0
t1 = PIN["twins"]["fc700_53a0"]
sa = [t for _, _, t in PIN["bodies"]["0x6f3fc700"]["seq"]]
sb = [t for _, _, t in PIN["bodies"]["0x6f4053a0"]["seq"]]


def norm(lst):
    return [re.sub(r"0x[0-9a-f]+", "REL", t) for t in lst]


check("S7.twin1.shape", norm(sa) == norm(sb))
check("S7.twin1.sha_differ", PIN["bodies"]["0x6f3fc700"]["sha"] != PIN["bodies"]["0x6f4053a0"]["sha"]
      and not t1["sha_equal"])
check("S7.twin1.diff_pairs", [[x, y] for x, y in zip(sa, sb) if x != y] == t1["diff_pairs"])
for k, p in t1["tail_targets"].items():
    hv = int(k, 16)
    ins, ext, note = walk(hv)
    b = data[v2o(hv): v2o(hv) + p["bytes"]]
    check(f"S7.twin1.tail.{k}", len(ins) == p["insns"] and note == p["boundary"]
          and b[:8].hex() == p["head8"] and hashlib.sha256(b).hexdigest() == p["sha"])
# twin pair 2: fb230/4910
ia, ea, na = walk(0x6F3FB230)
ib, eb, nb = walk(0x6F404910)
check("S7.twin2.shape", norm([t for _, _, t in ia]) == norm([t for _, _, t in ib])
      and ea[1] - 0x6F3FB230 == eb[1] - 0x6F404910 == 303 and na == nb == "ret+cc(1)")
check("S7.twin2.sha_differ", hashlib.sha256(data[v2o(0x6F3FB230): v2o(ea[1])]).hexdigest()
      != hashlib.sha256(data[v2o(0x6F404910): v2o(eb[1])]).hexdigest())
# 9a00/d620 shared template
tp = PIN["template_pair"]
ca = sorted(t for _, t in PIN["bodies"]["0x6f3e9a00"]["out_calls"])
cb = sorted(t for _, t in PIN["bodies"]["0x6f41d620"]["out_calls"])
check("S7.template.shared_callees", sorted(tp["shared_callees"]) == sorted(set(ca) & set(cb)))
va_ = [t for _, t in PIN["bodies"]["0x6f3e9a00"]["vt_calls"]]
vb_ = [t for _, t in PIN["bodies"]["0x6f41d620"]["vt_calls"]]
check("S7.template.shared_vt", sorted(tp["shared_vt"]) == sorted(set(va_) & set(vb_)))
# 3c64c0 join (e0264 + crates death_guard.rs)
dg = (Path(ROOT) / "crates/war3/src/world_runtime/attack_chain/death_guard.rs").read_bytes()
check("S7.3c64c0.docs_join", any(re.search(b"6f3c64c0", f.read_bytes(), re.IGNORECASE) for f in docs_files))
check("S7.3c64c0.crates_join", b"6f3c64c0" in dg)
# domainw join f3a0 / r621 join e4860
ins, ext, note = walk(0x6F34F3A0)
dj = PIN["domainw_join"]["f3a0"]
check("S7.f3a0_domainw_join", ext[1] - 0x6F34F3A0 == dj["bytes"] and len(ins) == dj["count"]
      and note == dj["boundary"] and data[v2o(0x6F34F3A0): v2o(0x6F34F3A0) + 8].hex() == dj["head8"])
ins, ext, note = walk(0x6F3E4860)
rj = PIN["r621_join"]["e4860"]
check("S7.e4860_r621_join", ext[1] - 0x6F3E4860 == rj["bytes"] and len(ins) == rj["count"]
      and note == rj["boundary"])

# ---------- S8 anchors ----------
for tb, A8 in PIN["anchors"].items():
    seqmap = {a: t for a, s, t in PIN["bodies"][tb]["seq"]}
    check(f"S8.{int(tb, 16):X}.anchors", all(seqmap.get(int(k, 16)) == v for k, v in A8.items()))
check("S8.stub_sites_join", R622["stub_sites"] == {"0x6f40838b": "call 0x6f3fc700",
                                                   "0x6f40839c": "call 0x6f4053a0"})
# sibling body seq identity (BIG4SEQ PIN stitched tail == own walk)
ins, ext, note = walk(0x6F408580)
check("S8.sibling_seq_identity", [[a, s, t] for a, s, t in ins] == R622["sibling_seq"])

# ---------- S9 joins ----------
# e256d: pseudocode provenance + mechanical form
check("S9.e256d_form", [t for _, _, t in PIN["bodies"]["0x6f247c30"]["seq"]] == PIN["e256d_form"])
check("S9.e256d_pseudo_stations",
      PIN["e256d_pseudo"].find("in_ECX + 0x2b4") >= 0 and PIN["e256d_pseudo"].find("param_1 * 4") >= 0)
# e247: vt bases slot3 alignment + ids in 6bb960 seq
ej = PIN["e247_join"]
seq960 = [t for _, _, t in PIN["bodies"]["0x6f6bb960"]["seq"]]
check("S9.e247_slot3_alignment", all(int(s, 16) - 0xC == int(b, 16) for s, b in zip(ej["dw_sites"], ej["vt_bases"])))
check("S9.e247_ids", "sub eax, 0xd019f" in seq960 and "sub eax, 0x25" in seq960
      and int(ej["ids"][0], 16) + 0x25 == int(ej["ids"][1], 16))
check("S9.e247_calls", "call 0x6f0434f0" in seq960 and "call dword ptr [eax + 0x5c]" in seq960
      and "call dword ptr [eax + 0x9c]" in seq960)
# body3 slot7/RAII station join (R622 PIN)
bj = R622["body3_join"]
seq9a00 = {t for _, _, t in PIN["bodies"]["0x6f3e9a00"]["seq"]}
seqd620 = {t for _, _, t in PIN["bodies"]["0x6f41d620"]["seq"]}
check("S9.body3_join.slot7", bj["vt_slot7"] == "call dword ptr [edx + 0x1c]"
      and bj["vt_slot7"] in seq9a00 and bj["vt_slot7"] in seqd620)
check("S9.body3_join.raii", bj["release"] == "call dword ptr [edx]"
      and "call dword ptr [eax]" in seq9a00 and "call dword ptr [eax]" in seqd620
      and "inc dword ptr [ebx + 4]" in seq9a00 and "inc dword ptr [ebx + 4]" in seqd620
      and bj["inc"] == "inc dword ptr [eax + 4]"
      and bj["dec"] == "dec dword ptr [esi + 4]"
      and bj["dec"] in seq9a00 and bj["dec"] in seqd620)
check("S9.body3_join.sites", all(int(bj[k], 16) > 0 for k in ("inc_site", "dec_site", "release_site", "slot7_site")))
# r622 sibling head8 machine truth (summary typo-note provenance)
check("S9.r622_sib_head8_truth", PIN["bodies"]["0x6f408580"]["head8"] == "558bec8b55088b42")

# ---------- summary ----------
lines = []
A = lines.append
P = PIN
B = P["bodies"]
C = P["census"]
JOINS = {"0x6f568130": "体①", "0x6f5871d0": "体②", "0x6f3e0540": "体③",
         "0x6f408360": "体④", "0x6f408580": "岛后小体"}


def extline(k):
    b = B[k]
    return f"{k}＝[0x{k[2:]},0x{b['start'] + b['bytes']:x}) {b['bytes']}B/{b['insns']} {b['boundary']} sha {b['sha'][:16]}… head8 {b['head8']}"


A("NEWHOST9 G0 identity＝Game.dll sha256 " + P["dll_sha"][:16] + "…" + P["dll_sha"][-4:]
  + "＝battle 台账 R624＝R622 节沿留移交①兑现＝新登记面 9 枚 own-body 逐句＋余力②兑现＝0x6f408580 own-body 定谳＋尾跳靶 0x6f6bb960 own-body＝零桥 capstone＋PE 直读 零新 REA job〔查库先行＝9 枚 R622 face七 登记级既钉（callee_heads/census PIN 953ae16dd）＋docs 命中恰 e0335.md（R622 自登记行）＝own-body 逐句全库零在档空洞成立·0x6f408580/0x6f6bb960 extent/SEQ 零在档空洞成立·join 基准＝R622 BIG4SEQ 探针 PIN＋R623 DOMAINW PIN（f3a0/e190/e4860）＋e0247 notify 门面＋e0256-d 伪码既档〕")

A("")
A("== S1 主面① 11 靶 extent 复钉（9 枚 R622 callee_heads live join 零漂移＋沿留②两件新钉） ==")
for k in sorted(B, key=lambda x: int(x, 16)):
    if k in P["r622_join"]["callee_heads"]:
        tag = "R622 head8 live join"
    elif k == "0x6f408580":
        tag = "体④岛后小体新钉（BIG4SEQ 缝合 SEQ 21 条逐位恒等·own-body extent/sha 本刀钉）"
    else:
        tag = "尾跳靶新钉（e0247 引用级→extent/SEQ 本刀新钉）"
    A(extline(k) + "＝" + tag)

A("")
A("== S2 主面② 逐枚 SEQ 机械解（域词不猜·只登记机读形） ==")
A("①0x6f247c30＝7 条＝纯索引取取器：push ebp/mov ebp,esp→mov ecx,[ecx+0x2b4]（域 +0x2b4 表基）→mov eax,[ebp+8]（栈参 idx）→mov eax,[ecx+eax*4]（idx×4 表内取）→pop ebp/ret 4＝e0256-d 伪码既档 join（return *(in_ECX+0x2b4)[param_1]）＝SEQ 七条与伪码逐位机械合")
A("②0x6f358c90＝12 条＝单例门转发体：push esi/mov esi,ecx（thiscall esi=this）→xor edx/xor ecx→call 0x6f34f3a0（CGameUI 单例 getter·DOMAINW PIN join "
  + str(P["domainw_join"]["f3a0"]["bytes"]) + "B/" + str(P["domainw_join"]["f3a0"]["count"]) + " " + P["domainw_join"]["f3a0"]["boundary"] + " head8 同值·E8 " + str(P["domainw_join"]["f3a0"]["e8_count"]) + " 站公共 getter）→test eax/je 出口→非零 {push esi（arg=this）/mov ecx,eax（gs 结果 thiscall）/call 0x6f34f1a0（新登记 callee "
  + str(P["out_callees"]["0x6f34f1a0"]["bytes"]) + "B/" + str(P["out_callees"]["0x6f34f1a0"]["insns"]) + " ret 4 单栈参·[0x6fbe4238] 单例→movzx word [ecx+0x28]→0x6f1c3330 归属取器→[eax+0x34] 玩家域链＝DOMAINW 0x6f34e190 "
  + str(P["domainw_join"]["e190"]["bytes"]) + "B 同族相邻体）}→pop esi/ret＝裸 ret（thiscall ecx 消费零栈参）")
A("③0x6f3dcbd0＝50 条＝记录惰取＋单例守卫＋双塔 ÷10 校验：mov eax,[ecx+0x30] 记录域惰取门（空→call 0x6f038ae0 FN_DEFAULT_UNIT_FETCH＝四体同形 join）→call 0x6f668890 单例守卫（R621 既档 join）→edi=守卫返值→call 0x6f3fb230（[ebp+8] 参·303B/92 孪生）→lea ecx,[edi+0x50]→call 0x6f039860（域 +0x50 读）→mov eax,0x66666667/imul/sar edx,2＝÷10 magic 形→cmp eax,esi/jge 门：败 mov eax,8（站 "
  + str([k for k, v in P["anchors"]["0x6f3dcbd0"].items() if v == "mov eax, 8"][0])
  + "）ret 4＝返回码 8→call 0x6f404910（[ebp+8] 参·303B/92 孪生）→lea ecx,[edi+0x60]→call 0x6f039860（域 +0x60 读）→同 ÷10 形→cmp ecx,esi：mov edx,9＋cmovl eax,edx（败返 9）＝返回码 {8,9} 双塔校验＝fb230/4910 孪生对（同 head8 558bec83ec18566a 同形·sha 异＝平行模板形机读）")
A("④0x6f3e9a00＝73 条＝SEH 帧＋引用计数 RAII＋0xd01b5 注册：SEH 序言（scope push 0x6f8e6080＋cookie mov eax,[0x6fb6a774] xor ebp＋fs:[0] 链挂＝体③同 cookie join）→edi=ecx→[ebp+8] 命令对象→ebx=[eax+0x10] 域→test/jne skip→call 0x6f667470→mov edx,[ebx]→call dword ptr [edx+0x1c]（slot7）→call 0x6f02fbf0＝体③同链逐位 join（R622 PIN body3 站文本机读恒等）→test eax→inc [ebx+4] 引用计数递增站（体③ "
  + P["r622_join"]["body3_join"]["inc_site"] + " 同文本）→esi=ebx RAII 承载→[edi+0xa0] 容器域→lea ebx,[esi+0x164]（节点域 +0x164）→push ebx→call 0x6f045e90（节点占用检查 ret 4 单参）→jne skip→push [edi+0xb4]/push [edi+0xb0]→call 0x6f66b260（ret 8 双参）→push edi/push 0xd01b5/push ebx→call 0x6f0461f0（ret 0xc 三参·0xd01b5 id 注册形）＝尾 dec [esi+4]→零时 call dword ptr [eax]（slot0 释放＝体③ "
  + P["r622_join"]["body3_join"]["release_site"] + " RAII 对偶同文本）→SEH 恢复→ret 4")
A("⑤⑥0x6f3fc700/0x6f4053a0＝孪生清理转发对（各 37B/13 ret+cc(11)·head8 同 568bf1837e3c007f·sha 异）：push esi/mov esi,ecx→cmp dword ptr [esi+0x3c],0 计数域门→jg 早退（pop esi/ret）→lea ecx,[esi+0xb8]（子对象域 +0xb8）→call 0x6f3c64c0（37B/17 既档 callee·e0264 join＋crates death_guard.rs 消费注释既档 join）→mov ecx,esi→call 0x6f3e4860 FN_REFRESH_TAIL（R621 PIN "
  + str(P["r621_join"]["e4860"]["bytes"]) + "B/" + str(P["r621_join"]["e4860"]["count"]) + " " + P["r621_join"]["e4860"]["boundary"] + " live join）→mov ecx,esi→pop esi→jmp 尾跳（fc700→0x6f405800／53a0→0x6f405770＝两靶各 140B/51 ret+cc(4) 邻接孪生对 head8 558bec6aff688889/558bec6aff685889）＝归一化形状逐位恒等（jg/jmp 站差恰二）＝体④ stub 双臂站 join（"
  + "、".join(f"{k}={v}" for k, v in sorted(P["r622_join"]["stub_sites"].items())) + "＝R622 face五 既钉）")
A("⑦0x6f40bfe0＝43 条＝位门＋数组遍历＋'lga+' 门分发：test byte [ebx+0x20],0x80 位门→je 出口→eax=[ebx+0x9c] 计数＋[ebx+0xa0] 数组基→循环 {edi=[eax+esi*4] 逐元素→edx=[edi+0x10]/ecx=[edi+0xc] 双域→call 0x6f037350 句柄解析（R621 既档 join）→cmp dword ptr [eax+0xc],0x2b61676c＋cmove ecx,eax＝'lga+' LE 门（R621 面三模板同谱站级机读）→cmp [ecx+0x20],0 空域门→push [ebp+8]（arg）/call 0x6f40c050（新登记 callee "
  + str(P["out_callees"]["0x6f40c050"]["bytes"]) + "B/" + str(P["out_callees"]["0x6f40c050"]["insns"]) + " ret 4 单栈参）→inc esi/cmp [ebp-4] jb 回环}＝ret 4")
A("⑧0x6f41d620＝67 条＝与④同模板族（SEH scope 0x6f8e9400 变体＋同 cookie 0x6fb6a774＋同 0x667470→slot7→0x02fbf0 链＋同 inc/dec/slot0 RAII 对偶逐位同文本）＝尾段差异：无 0x045e90 占用门；push edi/push eax（节点）→call 0x6f046470（ret 8 双参）→push [edi+0xb4]/push [edi+0xb0]→call 0x6f65aa20（ret 8 双参）＝无 0xd01b5 id push＝无 id 注册变体（④⑧共享 callee 集 {0x6f667470/0x6f02fbf0}＋共享虚调 {slot7/slot0} 机读）")
A("⑨0x6f46f270＝10 条＝域空门转发：mov ecx,[ecx+0x1e8]（域 +0x1e8）→test/je 出口（pop ebp/ret 4）→push 1/push [ebp+8]→call 0x6f3e9fa0（84B/32 ret 8 双参 callee 清栈＝栈平衡机读·R622 body② 0x6f5872af 站(0) 同 callee join）")
A("⑩0x6f408580＝58B/21 ret+cc(6)＝体④岛后小体 own-body 定谳（R622 缝合界承）：[ebp+8]=edx 参（命令对象）→eax=[edx+8] id 域→sub eax,0xd01b4/je 臂（push edx→call 0x6f3e9a00＝④ 站 0x6f4085ac→mov eax,1/ret 4 返 1）→dec eax/je 臂（0xd01b5：push edx→call 0x6f41d620＝⑧ 站 0x6f40859d→ret 4 返 1）→缺省 {mov [ebp+8],edx→pop ebp→jmp 0x6f6bb960 尾跳站 0x6f408597}＝BIG4SEQ PIN 缝合 SEQ 内小体 21 条逐位恒等（R622 face五 join·本刀 own-body extent/sha 89cc29e9… 新钉）＝census E8/E9 全零＋dw .rdata 恰 2 站 {0x6f99fe88/0x6fa2f8c0}（vtable 全表归属＝沿留③域窗承原样不展开）")
A("⑪0x6f6bb960＝74B/29 ret+cc(6)＝尾跳靶 own-body 新钉（e0247 引用级→extent/SEQ/census 本刀）：[ebp+8]=参→eax=[参+8] id 域→sub eax,0xd019f/je 臂→vt slot39 [eax+0x9c]（站 0x6f6bb99a）→ret 4 返 1／sub eax,0x25（0xd019f+0x25=0xd01c4 id 算术机读）/je 臂→lea ecx,[esi+0x2c]→call 0x6f0434f0（59B/20 既档·docs 21 档）→vt slot23 [eax+0x5c]（站 0x6f6bb98b）→ret 4 返 1／缺省 xor eax,eax 返 0＝e0247 notify 门既档 join（0xd019f→vt+0x9c∪0xd01c4→FUN_6f0434f0+vt+0x5c）逐位合＋三 .rdata 位 {0x6f996c64/0x6f99e910/0x6fa50b4c}＝e0247 vtable+0xc {0x6f996c58/0x6f99e904/0x6fa50b40} slot3 全=本靶·RTTI CEffectImage/CEffectImagePos/CEffectImageFogged 既档承（类名归属零重证）")

A("")
A("== S3 主面③ census 三通道＋宿主归容谱 ==")
for k in sorted(B, key=lambda x: int(x, 16)):
    c = C[k]
    hosts_of = sorted({w["host"] for w in c["windows"].values() if w["host"]})
    known_hosts = [h for h in hosts_of if h in JOINS]
    new_hosts = [h for h in hosts_of if h not in JOINS]
    kh = "＋".join(f"{h}({JOINS[h]})" for h in known_hosts) if known_hosts else "无"
    e8s = " ".join(c["e8"]) if c["e8"] else "全零"
    e9s = " ".join(c["e9"]) if c["e9"] else "零"
    dws = {s: len(v) for s, v in c["dw"].items()} or "全映像零"
    A(f"{k}＝E8 恰 {len(c['e8'])} 站 {e8s}＋E9 恰 {len(c['e9'])} 站 {e9s}＋dw {dws}＝宿主归容 {len(hosts_of)} 宿主（既档体 {kh}｜新宿主 {len(new_hosts)}）")
A("宿主解析机读＝站回溯最外覆盖 PROLOGUE walk（interior 假头剔除）＋known 体包含优先＋cc-pad 回退通道（0x6f400749→0x6f400710 103B/40 ret+cc(9) head8 56578bf98b773085＝非三形头实锤）＝52 站窗 {outermost 41/known 10/ccpad 1}＝prev_insn 全由宿主线性 SEQ 取前驱（站址反扫伪形 iretd/retf/into 系错位解码伪影·已由线性前驱法根除）")
A("新宿主 extent 谱（" + str(len(P["hosts"])) + " 宿主 extent 级登记·逐句归域窗沿留）＝"
  + "；".join(f"{h} {p['bytes']}B/{p['insns']} {p['boundary']}" for h, p in sorted(P["hosts"].items(), key=lambda x: int(x[0], 16))))

A("")
A("== S4 主面④ 出站 callee 归容（docs 全库 grep 机读·R622 face七 配方） ==")
A("docs 零命中新登记面恰 " + str(len([k for k, p in P["out_callees"].items() if p["docs_zero"]])) + " 枚 {"
  + "；".join(f"{k} {p['bytes']}B/{p['insns']} {p['boundary']} head8 {p['head8']}" + (f" term {p['term']}" if p["term"] else "")
              for k, p in sorted(P["out_callees"].items(), key=lambda x: int(x[0], 16)) if p["docs_zero"])
  + "}＝登记不展开（own-body 逐句＝域窗沿留）")
A("既档命中 callee＝0x6f3c64c0（e0264＋crates death_guard.rs 消费注释既档）/0x6f34f3a0（e0328:1094＋DOMAINW PIN join）/0x6f3e4860（R621 PIN join）/0x6f038ae0（FN_DEFAULT_UNIT_FETCH 四体同形）/0x6f668890（R621 单例守卫）/0x6f037350（R621 句柄解析）/0x6f02fbf0（docs 32 档）/0x6f3e9fa0（R622 body② join）/0x6f0434f0（docs 21 档）/0x6f039860（docs 38 档）/0x6f667470（R621/R622 join）/0x6f668890（R621）＝引用即闭零重证")
A("summ 级引用如实＝0x6f34f1a0/0x6f3fb230/0x6f404910 仅 e0256-prodline.txt raw 摘要列名（docs 零）／0x6f045e90/0x6f046470/0x6f66b260 e0256-prodline＋ev-p2-huddyn raw 摘要／0x6f40c050 blight-ev4-static raw 摘要＝raw 血缘引用非 own-body 在档")
A("调用面栈形机读＝" + "；".join(f"{k} term {B[k]['term']}" for k in sorted(B, key=lambda x: int(x, 16)))
  + "＝出站 callee ret N 与实参 push 数逐对平衡（0x6f3e9fa0 ret 8=双参/0x6f0461f0 ret 0xc=三参/0x6f66b260·0x6f046470·0x6f65aa20 ret 8=双参/0x6f40c050·0x6f34f1a0·0x6f045e90 ret 4=单参）")

A("")
A("== S5 既档 join（骨架引用零重证） ==")
A("R622 BIG4SEQ PIN join＝9 枚 callee_heads live join 零漂移＋四体 known extent 复钉（containment 基准）＋体④缝合 SEQ 内小体 21 条逐位恒等（0x6f408580 own-body 定谳基）＋stub 双臂站 {0x6f40838b/0x6f40839c}＋body③ slot7/RAII 站四形机读 join（slot7 " + P["r622_join"]["body3_join"]["vt_slot7"] + "＝④⑧同链同文本/dec " + P["r622_join"]["body3_join"]["dec"] + " 同文本/inc＋slot0 release 同形异寄存器（inc 体③ [eax+4]→④⑧ [ebx+4]·release 体③ [edx]→④⑧ [eax]·承载寄存器差机读如实））")
A("R623 DOMAINW PIN join＝0x6f34f3a0（" + str(P["domainw_join"]["f3a0"]["bytes"]) + "B/" + str(P["domainw_join"]["f3a0"]["count"]) + " " + P["domainw_join"]["f3a0"]["boundary"] + "·E8 " + str(P["domainw_join"]["f3a0"]["e8_count"]) + "）/0x6f34e190（" + str(P["domainw_join"]["e190"]["bytes"]) + "B " + P["domainw_join"]["e190"]["boundary"] + "）/0x6f3e4860（R621 " + str(P["r621_join"]["e4860"]["bytes"]) + "B " + str(P["r621_join"]["e4860"]["count"]) + " " + P["r621_join"]["e4860"]["boundary"] + "）＝体②转发链既档闭合")
A("e0247 join＝0x6f6bb960 notify 门既档（0xd019f→vt+0x9c∪0xd01c4→FUN_6f0434f0+vt+0x5c）＋三 .rdata 位 slot3 全=本靶（vtable {0x6f996c58/0x6f99e904/0x6fa50b40}·RTTI CEffectImage/CEffectImagePos/CEffectImageFogged 既档承）＋e0336:191 接收端 cmp 站 0x6f6bb96d 既档")
A("e0256-d join＝0x6f247c30 伪码既档（" + P["e256d_pseudo"][:58] + "…）＝SEQ 七条逐位机械合")
A("R622 摘要笔误候选如实＝face五「邻接小体 head8 558bec8b45…」与机器读数 558bec8b55088b42 前缀差一格（45 vs 55）＝其 PIN SEQ（8b 55 08＝mov edx,[ebp+8]）与叙事 [ebp+8]=edx 机器读数自洽＝摘要文本笔误候选登记不回改（归 R622 摘要归属窗裁定）")

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("九枚身份汇总（机读形·语义不猜）＝0x6f247c30 纯索引取取器（e0256-d 伪码既档）/0x6f358c90 CGameUI 单例门转发（0x6f34f1a0 新 callee）/0x6f3dcbd0 记录惰取＋单例守卫＋双塔 ÷10 校验返回码 {8,9}/0x6f3e9a00 SEH＋RAII＋0xd01b5 注册（体③同链同对偶）/0x6f3fc700·0x6f4053a0 孪生清理转发对（0x6f3c64c0＋FN_REFRESH_TAIL＋尾跳双靶）/0x6f40bfe0 位门＋'lga+' 门数组分发/0x6f41d620 同模板族无 id 注册变体/0x6f46f270 [+0x1e8] 空门双参转发／余力②＝0x6f408580 岛后小体三态 id 门 {0xd01b4/0xd01b5/缺省}＋0x6f6bb960 尾跳靶 notify 门 {0xd019f/0xd01c4}（e0247 既档 join）＝全部域词（域偏移语义/id 业务名/vtable 类归属）UNPROVEN 不猜·沿留承原样")

A("")
A("== 沿留移交（R625 起·按需域窗） ==")
A("①40 宿主 own-body 逐句（extent 级已登记·按需域窗）＝②新登记出站 callee 11 枚 extent 级（0x6f045e90/0x6f0461f0/0x6f046470/0x6f34f1a0/0x6f3fb230/0x6f404910/0x6f40c050/0x6f66b260/0x6f65aa20/0x6f405800/0x6f405770）own-body 逐句＝③0x6f408580/0x6f6bb960 五 .rdata 位 vtable 全表归属＝R622 沿留③同域承原样＝④域词面（+0x2b4/+0x1e8/+0x164/0xd01b4/0xd01b5/0xd019f/0xd01c4 等 id 与域语义）＝域词窗沿留＝⑤R622 沿留③④⑤＋R623 沿留①–④承原样＝**R622 节沿留移交①「新登记面 9 枚 own-body 逐句」就此闭合＋沿留②「0x6f408580 own-body 定谳＋0x6f6bb960 own-body」就此闭合（落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_newhost9_ev.py（builder gen_probe.py 自 Game.dll 机械读数注入·工作件 .local/newhost9-ev-r624/ 不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"NEWHOST9" not in _old:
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
