# -*- coding: utf-8 -*-
"""BATTLE-CALLEE72-EV probe: battle ledger R627 = R626 leftover-1 = 72 newly-
registered out-callees own-body expansion (+ leftover-2 = 21 pure-slot hosts
vtable slot attribution, e0247 COL back-scan recipe).

Zero bridge capstone + PE direct read. Zero REA job. Zero execution.
PIN below was machine-read from Game.dll by the builder
(.local/newhost9-ev-r624/gen_probe.py); runtime recomputes everything and compares.
Extent join base = R624 probe PIN (probe_e0335_newhost9_ev.py hosts /
out_callees, 51 entries machine-extracted). Doc joins: e0256 s8.2 / e0308 /
e0340 / e0250 / e0294 / e0330 / e0333 (segment-level prior records).
Usage: python -I probe_e0335_callee72_ev.py [--write|--check]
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
SUMMARY = ROOT + "/evidence/summaries/e0335-callee72-ev.txt"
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
"callees72": [
"0x6f039070",
"0x6f10bd40",
"0x6f10c9f0",
"0x6f10cf30",
"0x6f184d50",
"0x6f235360",
"0x6f247c50",
"0x6f323260",
"0x6f326b60",
"0x6f3587f0",
"0x6f358830",
"0x6f3588a0",
"0x6f358ba0",
"0x6f358bc0",
"0x6f359c00",
"0x6f359c30",
"0x6f392790",
"0x6f3daed0",
"0x6f3db030",
"0x6f3dc700",
"0x6f3dd040",
"0x6f3dd0e0",
"0x6f3ede30",
"0x6f3ee470",
"0x6f3f8600",
"0x6f3f8660",
"0x6f3f9420",
"0x6f3f9ea0",
"0x6f3fa2f0",
"0x6f3faab0",
"0x6f3fab20",
"0x6f3fab90",
"0x6f3fb060",
"0x6f3fc4e0",
"0x6f400020",
"0x6f404740",
"0x6f404da0",
"0x6f40c1c0",
"0x6f40c220",
"0x6f40c260",
"0x6f40f5f0",
"0x6f412600",
"0x6f413110",
"0x6f4152a0",
"0x6f415850",
"0x6f4177c0",
"0x6f46f290",
"0x6f46f2d0",
"0x6f471600",
"0x6f4f7ac0",
"0x6f4f7b70",
"0x6f512980",
"0x6f52eef0",
"0x6f53b860",
"0x6f54f080",
"0x6f5903c0",
"0x6f5b3030",
"0x6f5b3100",
"0x6f5bb1f0",
"0x6f5bb8f0",
"0x6f5d7740",
"0x6f5dac40",
"0x6f5dd040",
"0x6f633730",
"0x6f652620",
"0x6f65c9d0",
"0x6f66b210",
"0x6f67c430",
"0x6f6a10d0",
"0x6f6bab20",
"0x6f6bb810",
"0x6f6bc6c0"
],
"join_base": {
"0x6f039070": {
"bytes": 12,
"insns": 6,
"boundary": "jmp+cc(4)",
"sha": "2ddc98f4cdcb9fd148c74a2bb69ecd7fd5f1511fbcbead4992e1e534cd05658d",
"head8": "558bec83c1148b01"
},
"0x6f10bd40": {
"bytes": 4,
"insns": 2,
"boundary": "ret+cc(12)",
"sha": "68b70ba1e6ad2356c69cac8e846649e599945994fa7690a0bf4af28fa25c24a5",
"head8": "8b4140c3cccccccc"
},
"0x6f10c9f0": {
"bytes": 221,
"insns": 88,
"boundary": "ret+cc(3)",
"sha": "f6403ca38560e6b7372519e791f1fec8492fb388dfa801ad4448cca01f0fe862",
"head8": "558bec83ec088bc1"
},
"0x6f10cf30": {
"bytes": 199,
"insns": 78,
"boundary": "ret+cc(9)",
"sha": "39e62f6c7c372ad1fa60f50c8397bac3dcffc264818569e3c174f8441c322171",
"head8": "558bec83ec088bc1"
},
"0x6f184d50": {
"bytes": 255,
"insns": 76,
"boundary": "jmp+cc(1)",
"sha": "403d4a6113c13c214b4f306c4093cee3a41963081dceb576e743712b95160291",
"head8": "558bec6aff688bb7"
},
"0x6f235360": {
"bytes": 37,
"insns": 17,
"boundary": "ret+cc(11)",
"sha": "95b2515a0a3550b1bbfa725391f8ffb35c3842105f99006b2d98e7b81b95edde",
"head8": "568bf18b0e85c974"
},
"0x6f247c50": {
"bytes": 19,
"insns": 7,
"boundary": "ret+cc(12)",
"sha": "971594d9ee86c3b6dcec411595dcd9813ff77cd1a04b5fd5c098d72f98ccfda3",
"head8": "558bec8b89c40200"
},
"0x6f323260": {
"bytes": 51,
"insns": 19,
"boundary": "ret+cc(12)",
"sha": "bb26d1989d1e8ec4b91acf4b6b715b5d768f8b742679d70038c87456ecf44ec4",
"head8": "568bf2ba28ad986f"
},
"0x6f326b60": {
"bytes": 49,
"insns": 19,
"boundary": "ret+cc(12)",
"sha": "f75557f4f2abe2da4d9d0b0263f149c18ec5175d405c5e3a9d1cd26895b74087",
"head8": "568bf2ba48ad986f"
},
"0x6f3587f0": {
"bytes": 52,
"insns": 24,
"boundary": "ret+cc(12)",
"sha": "914f21479007ceed0f726c46a759296ed213f996944fbcfd4a7d340d4b69a0a0",
"head8": "558bec56578bf28b"
},
"0x6f358830": {
"bytes": 49,
"insns": 23,
"boundary": "ret+cc(12)",
"sha": "07f4aa360b764fed76d9525c684e83de58c4622ae8f67b3235b42fec29a20f4c",
"head8": "558bec56578bf28b"
},
"0x6f3588a0": {
"bytes": 40,
"insns": 20,
"boundary": "ret+cc(8)",
"sha": "9f5203f666bd98aedee9d54135528ea5b460664c3986329e574a133734a576d8",
"head8": "558bec56578bf28b"
},
"0x6f358ba0": {
"bytes": 26,
"insns": 12,
"boundary": "ret+cc(6)",
"sha": "9e9d8d797c0f9dc396ac109e07cfc023e922fdaa4ff5500d9cb3ce2a46759f2b",
"head8": "568bf133d233c9e8"
},
"0x6f358bc0": {
"bytes": 26,
"insns": 12,
"boundary": "ret+cc(6)",
"sha": "db855f4cfd6c64c14f13fbf64400c09b61c46620cebad224791fa379ba739cfd",
"head8": "568bf133d233c9e8"
},
"0x6f359c00": {
"bytes": 40,
"insns": 20,
"boundary": "ret+cc(8)",
"sha": "e5351065eb45018bdf64bd3cb76b250edab66c17488deb025750979a9867eb69",
"head8": "558bec56578bf28b"
},
"0x6f359c30": {
"bytes": 40,
"insns": 20,
"boundary": "ret+cc(8)",
"sha": "f8f4a954f2ddb0a3a8705dec4dfb90fa90e181411fc18e394db39ed6db71df1e",
"head8": "558bec56578bf28b"
},
"0x6f392790": {
"bytes": 42,
"insns": 13,
"boundary": "ret+cc(6)",
"sha": "af883c0feaa6fd8f2a0c372eea79ef6b244e69ca29e992761a9826bb520438c9",
"head8": "568bf18b8e3c0100"
},
"0x6f3daed0": {
"bytes": 33,
"insns": 10,
"boundary": "ret+cc(12)",
"sha": "beb56fb94346fae654e7efd97eeae40d3decd27e2a3767ffe5c9e32c875cfc23",
"head8": "81f9f2010d007413"
},
"0x6f3db030": {
"bytes": 551,
"insns": 186,
"boundary": "ret+cc(9)",
"sha": "38f375d1cda9f43d9522d7d2db8fab6a88bb3fe7528b9ff30ca9f76f465f8d30",
"head8": "558bec6aff68b059"
},
"0x6f3dc700": {
"bytes": 115,
"insns": 44,
"boundary": "ret+cc(12)",
"sha": "a8e25b2319ef77fa2fd9c0b4fa1992478c18b3cbf29f2fa78295220956ee72d7",
"head8": "558bec8b4d0c5356"
},
"0x6f3dd040": {
"bytes": 69,
"insns": 31,
"boundary": "ret+cc(11)",
"sha": "d3f46422b07706f39e0d4ad1ee6f3259ab792c1289b30b60fc90dd108dc9ec59",
"head8": "558bec8b4d0833d2"
},
"0x6f3dd0e0": {
"bytes": 107,
"insns": 45,
"boundary": "ret+cc(5)",
"sha": "a4257aca6971867d80da29bc3427ebf8efa3f8d2a2816210f935876709f101f1",
"head8": "558bec83ec0c5657"
},
"0x6f3ede30": {
"bytes": 39,
"insns": 15,
"boundary": "ret+cc(9)",
"sha": "3ff4bc5c5ea4988b0bd7447e76cc09430693510394f62500477848eb3cee6de4",
"head8": "558bec8b01ff7514"
},
"0x6f3ee470": {
"bytes": 109,
"insns": 44,
"boundary": "ret+cc(3)",
"sha": "a0006e0c6e4bb6b615f6e3b24654e2d7647f52314f64141473dc41de5c6a0710",
"head8": "558bec5356578bf9"
},
"0x6f3f8600": {
"bytes": 84,
"insns": 32,
"boundary": "ret+cc(12)",
"sha": "94a45b8cad9425c772abd1a30e19f69a2fb66f890f20a635da98cca8b2d2b775",
"head8": "558bec83ec24a174"
},
"0x6f3f8660": {
"bytes": 84,
"insns": 32,
"boundary": "ret+cc(12)",
"sha": "74a3fc74d0d69cd3fbbbd19aa5ca70c6b38f9d3bf89a6d9325f7eb5172bcd9de",
"head8": "558bec83ec24a174"
},
"0x6f3f9420": {
"bytes": 89,
"insns": 35,
"boundary": "ret+cc(7)",
"sha": "086654579d6ccca57b0fbc37db5230fb6d23e27a435a10701d6cd07ff8fa466f",
"head8": "558bec83ec44a174"
},
"0x6f3f9ea0": {
"bytes": 92,
"insns": 33,
"boundary": "ret+cc(4)",
"sha": "79905d1b7426f381cec0bc18865f47e7deb542f6974abdc25133e2311d9f9404",
"head8": "558bec8b513883ec"
},
"0x6f3fa2f0": {
"bytes": 53,
"insns": 22,
"boundary": "ret+cc(11)",
"sha": "caf33b00d9013b697b98ac5450cdf9e2ff2f3e56c6323dccbdb55d84efe03a48",
"head8": "568b712485f67429"
},
"0x6f3faab0": {
"bytes": 101,
"insns": 37,
"boundary": "ret+cc(11)",
"sha": "cdc53d4e961824c774fcfcc3ed6902f161193f5a1c036d3dd17ded83ea6ceb57",
"head8": "558bec81ec040100"
},
"0x6f3fab20": {
"bytes": 101,
"insns": 37,
"boundary": "ret+cc(11)",
"sha": "7a806b9d321673a7558d531e4ea8d4aaa7284613fa306a21839546bf24968de9",
"head8": "558bec81ec040100"
},
"0x6f3fab90": {
"bytes": 103,
"insns": 37,
"boundary": "ret+cc(9)",
"sha": "fe5cf77a9de6768fe07f126e1c7c1c320bf3e1968ab492a12a482346f9179ca7",
"head8": "558bec81ec040100"
},
"0x6f3fb060": {
"bytes": 303,
"insns": 92,
"boundary": "ret+cc(1)",
"sha": "da6f0d0d31c167f55831c4d0f1ad8fad82d92011293ae720350b6d618104db15",
"head8": "558bec83ec18566a"
},
"0x6f3fc4e0": {
"bytes": 41,
"insns": 16,
"boundary": "ret+cc(7)",
"sha": "200a5568f1ab3de2f1f4fb20bf064f838506636b40d189fe4b49d163324327fe",
"head8": "558bec8b4d0ce875"
},
"0x6f400020": {
"bytes": 303,
"insns": 104,
"boundary": "ret+cc(1)",
"sha": "70f49ab6b1f06e859385bac0049d45f8cd4a36a84520698214a67b1895363eb0",
"head8": "558bec6aff68c087"
},
"0x6f404740": {
"bytes": 303,
"insns": 92,
"boundary": "ret+cc(1)",
"sha": "54b0ef7535a0d18554ed1d701ed64cd01b360711aaa427c52972f6865244b25e",
"head8": "558bec83ec18566a"
},
"0x6f404da0": {
"bytes": 189,
"insns": 64,
"boundary": "ret+cc(3)",
"sha": "8c66bb73278ad64c7e53463d60e65ec7d27e2c71f01276a7f4ad03e09c40866a",
"head8": "558bec83ec14568b"
},
"0x6f40c1c0": {
"bytes": 82,
"insns": 32,
"boundary": "ret+cc(12)",
"sha": "e8c8c850f47b883522ada116c0d6a6f3c4ef0ba5b893efbc48efc916e218b2cc",
"head8": "558bec83ec0856e8"
},
"0x6f40c220": {
"bytes": 57,
"insns": 20,
"boundary": "ret+cc(7)",
"sha": "d868780a676ce4a8c1707318102d5c656192514c824fc8563d99f0842e79f2fc",
"head8": "558bece8b8c8c2ff"
},
"0x6f40c260": {
"bytes": 113,
"insns": 44,
"boundary": "ret+cc(12)",
"sha": "cc1cd5f46274403407a480f13aadd4125e896aa745a8047cf98d22d2917371cb",
"head8": "558bec83ec185657"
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
"0x6f413110": {
"bytes": 105,
"insns": 40,
"boundary": "ret+cc(7)",
"sha": "a2328da5c01976367e428ee70652fa783fc94efc178f3855226769be23530b86",
"head8": "558bec837d080056"
},
"0x6f4152a0": {
"bytes": 290,
"insns": 87,
"boundary": "ret+cc(12)",
"sha": "4442b5d309eb654cbc0aa42e91ec3b98ec0a4e77452ed806206f1ce8db7a7ed5",
"head8": "558bec81ec9c0000"
},
"0x6f415850": {
"bytes": 335,
"insns": 108,
"boundary": "ret+cc(1)",
"sha": "a271be20fcfdf969e6dbcafa21eb476560040d575fb93f0def378ab842d7cafb",
"head8": "558bec81ec940000"
},
"0x6f4177c0": {
"bytes": 279,
"insns": 89,
"boundary": "ret+cc(9)",
"sha": "56710bed212abb3649418eca538938cacbc08ee56afabb0cb8645ffd1a3fd0da",
"head8": "558bec81ec9c0000"
},
"0x6f46f290": {
"bytes": 27,
"insns": 10,
"boundary": "ret+cc(5)",
"sha": "318bada6b5020af400ce1c63b9bdd788d2bd25f0b79f8e1ac72bab07c1e48aec",
"head8": "558bec8b89ec0100"
},
"0x6f46f2d0": {
"bytes": 27,
"insns": 10,
"boundary": "ret+cc(5)",
"sha": "4db851a68a1c97e232fab6d84c7ada272c5fa773f7f2179d3800beb3fa052a22",
"head8": "558bec8b89e80100"
},
"0x6f471600": {
"bytes": 53,
"insns": 16,
"boundary": "ret+cc(11)",
"sha": "9bff08dd662283ae88819e005482f212b3252c98c446ced751ea4c7eded88b76",
"head8": "558becff895c0100"
},
"0x6f4f7ac0": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"sha": "a277e41176a37dd12e2575c5d66689549029f32f65d4c4d9a0e4afb8cba0bdb0",
"head8": "b873647341c3cccc"
},
"0x6f4f7b70": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"sha": "6c79cd90d0331e0c2d8766dc9e9a62a93ba573ee813a4cdd853e97b60b3415f9",
"head8": "b862707341c3cccc"
},
"0x6f512980": {
"bytes": 41,
"insns": 15,
"boundary": "ret+cc(7)",
"sha": "68fd58232d4bd207d26ea9b661962bed83558848a1bb004ad7628719a0fe6c21",
"head8": "558bec56ff75148b"
},
"0x6f52eef0": {
"bytes": 82,
"insns": 36,
"boundary": "ret+cc(12)",
"sha": "4ea1814b01c22577bddde8961fc41c995a2361ec06e3cc7ada0dc48355f525f9",
"head8": "558bec538b5d0c29"
},
"0x6f53b860": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"sha": "af2c93485dc63fd7508099092a6ca3d22a3153fec2c18a8b23bfa03eb03e59c0",
"head8": "b8726f6d41c3cccc"
},
"0x6f54f080": {
"bytes": 186,
"insns": 66,
"boundary": "ret+cc(6)",
"sha": "164c54b611407e69b73103f97898d34667a08208917ebdf993be035d60bc1678",
"head8": "558bec6aff6800cb"
},
"0x6f5903c0": {
"bytes": 92,
"insns": 29,
"boundary": "ret+cc(4)",
"sha": "f9f23def391f7f8f39cd5d1556bb2113f120ba8fd674f4461466810b49402f5a",
"head8": "558bec568bf18b4d"
},
"0x6f5b3030": {
"bytes": 195,
"insns": 65,
"boundary": "ret+cc(12)",
"sha": "d344821630c2c27f37e38a1864ee9c723df53f41b61e17dec06173c3bc92c5ed",
"head8": "558bec83ec245356"
},
"0x6f5b3100": {
"bytes": 1615,
"insns": 393,
"boundary": "ret+cc(1)",
"sha": "fe1c469df673e80a0810ff43f540074be02f0d33a3e18114f5b0f0aa43862925",
"head8": "558bec81ec1c0100"
},
"0x6f5bb1f0": {
"bytes": 183,
"insns": 59,
"boundary": "ret+cc(9)",
"sha": "68220b6ec793c89cc76102faeec43513621aab2e11cf03c07882317be42028ab",
"head8": "558bec83ec105657"
},
"0x6f5bb8f0": {
"bytes": 12,
"insns": 4,
"boundary": "ret+cc(4)",
"sha": "c9022407ceec45b20f6b674d8def82851ce0deffe5dca604a191fe232c570dc7",
"head8": "5268a0c45b6fe835"
},
"0x6f5d7740": {
"bytes": 46,
"insns": 15,
"boundary": "ret+cc(2)",
"sha": "a8acf8f3f43ee0b0a14b62af07f95bd056fde589ac38aaa8ba5764e3179c4db5",
"head8": "568bf18b86400100"
},
"0x6f5dac40": {
"bytes": 719,
"insns": 221,
"boundary": "ret+cc(1)",
"sha": "ec8bf2054af94c32f4993047bb997609f445a5a131956bb756ce9b363740b811",
"head8": "558bec83ec7833d2"
},
"0x6f5dd040": {
"bytes": 49,
"insns": 18,
"boundary": "ret+cc(12)",
"sha": "43ec6eda0364928da39de322ab2175587a3753a3bb454a38b53ae06160cc957b",
"head8": "568bf18b567c8d42"
},
"0x6f633730": {
"bytes": 107,
"insns": 32,
"boundary": "ret+cc(5)",
"sha": "11e4b1660680fa81dd635145b4b3f55493e816be565072bbe93c0491f5421676",
"head8": "558bec6aff680842"
},
"0x6f652620": {
"bytes": 114,
"insns": 44,
"boundary": "ret+cc(12)",
"sha": "10020826e29e6a6a99a7bfb2d66e665ffcd4dfaff0b6646bf2c64309561fc821",
"head8": "558bec568b353842"
},
"0x6f65c9d0": {
"bytes": 100,
"insns": 29,
"boundary": "ret+cc(12)",
"sha": "bab08be8c68c3324fc0c8a1729bd5467915c34409b765b54be5d5c4a3f7e2012",
"head8": "558bec6aff68687f"
},
"0x6f66b210": {
"bytes": 70,
"insns": 27,
"boundary": "ret+cc(10)",
"sha": "53ff28373b2e071641fa90e23d1d03b7ce1011d62df751d377ca5b7dc35ffc25",
"head8": "558bec33c08bd1f6"
},
"0x6f67c430": {
"bytes": 24,
"insns": 8,
"boundary": "ret+cc(8)",
"sha": "4e17d1af4762baf6786abf5234b4cd50b2e94d6864f0e9558d4433c39b3869b4",
"head8": "558becff7508ff71"
},
"0x6f6a10d0": {
"bytes": 23,
"insns": 11,
"boundary": "ret+cc(9)",
"sha": "72f2f7ade9256a67da4f0fea2865af9e80e3288f53db83d52e35c98290f9c6f8",
"head8": "568bf10fb6462450"
},
"0x6f6bab20": {
"bytes": 220,
"insns": 79,
"boundary": "ret+cc(4)",
"sha": "ce8ec29af3cfe4d61c9584dc8fe387ae9e77c45c2c7e0b48cb398c6bd454ef46",
"head8": "558bec6aff684000"
},
"0x6f6bb810": {
"bytes": 182,
"insns": 67,
"boundary": "ret+cc(10)",
"sha": "378fdce332bf42055bcf701b2b884d8d60b7d0ae6df87f02e6498d5385ef7b13",
"head8": "558bec6aff68f002"
},
"0x6f6bc6c0": {
"bytes": 275,
"insns": 90,
"boundary": "ret+cc(12)",
"sha": "e7456f0aaa34d7df2cb3f9a9361ccdd790c864510717bbb00b68ea7f7b51ba59",
"head8": "558bec6aff68c803"
}
},
"bodies": {
"0x6f039070": {
"start": 1862504560,
"end": 1862504572,
"bytes": 12,
"insns": 6,
"boundary": "jmp+cc(4)",
"sha": "2ddc98f4cdcb9fd148c74a2bb69ecd7fd5f1511fbcbead4992e1e534cd05658d",
"head8": "558bec83c1148b01",
"term": "jmp dword ptr [eax + 8]",
"r626_join": true,
"seq": [
[
1862504560,
1,
"push ebp"
],
[
1862504561,
2,
"mov ebp, esp"
],
[
1862504563,
3,
"add ecx, 0x14"
],
[
1862504566,
2,
"mov eax, dword ptr [ecx]"
],
[
1862504568,
1,
"pop ebp"
],
[
1862504569,
3,
"jmp dword ptr [eax + 8]"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f10bd40": {
"start": 1863368000,
"end": 1863368004,
"bytes": 4,
"insns": 2,
"boundary": "ret+cc(12)",
"sha": "68b70ba1e6ad2356c69cac8e846649e599945994fa7690a0bf4af28fa25c24a5",
"head8": "8b4140c3cccccccc",
"term": "ret",
"r626_join": true,
"seq": [
[
1863368000,
3,
"mov eax, dword ptr [ecx + 0x40]"
],
[
1863368003,
1,
"ret"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f10c9f0": {
"start": 1863371248,
"end": 1863371469,
"bytes": 221,
"insns": 88,
"boundary": "ret+cc(3)",
"sha": "f6403ca38560e6b7372519e791f1fec8492fb388dfa801ad4448cca01f0fe862",
"head8": "558bec83ec088bc1",
"term": "ret 8",
"r626_join": true,
"seq": [
[
1863371248,
1,
"push ebp"
],
[
1863371249,
2,
"mov ebp, esp"
],
[
1863371251,
3,
"sub esp, 8"
],
[
1863371254,
2,
"mov eax, ecx"
],
[
1863371256,
1,
"push ebx"
],
[
1863371257,
2,
"xor ebx, ebx"
],
[
1863371259,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1863371262,
3,
"cmp dword ptr [eax + 0x74], ebx"
],
[
1863371265,
6,
"jbe 0x6f10cac6"
],
[
1863371271,
1,
"push esi"
],
[
1863371272,
6,
"mov esi, dword ptr [0x6fbe40a8]"
],
[
1863371278,
1,
"push edi"
],
[
1863371279,
3,
"mov edi, dword ptr [eax + 0x64]"
],
[
1863371282,
3,
"mov dword ptr [ebp - 4], edi"
],
[
1863371285,
2,
"mov ecx, dword ptr [edi]"
],
[
1863371287,
2,
"mov edx, ecx"
],
[
1863371289,
3,
"shr edx, 0x1f"
],
[
1863371292,
2,
"test edx, edx"
],
[
1863371294,
2,
"jne 0x6f10ca30"
],
[
1863371296,
3,
"cmp ecx, dword ptr [esi + 0x1c]"
],
[
1863371299,
2,
"jae 0x6f10ca7e"
],
[
1863371301,
3,
"mov eax, dword ptr [esi + 0xc]"
],
[
1863371304,
4,
"cmp dword ptr [eax + ecx*8], -2"
],
[
1863371308,
2,
"je 0x6f10ca49"
],
[
1863371310,
2,
"jmp 0x6f10ca7e"
],
[
1863371312,
2,
"mov edi, ecx"
],
[
1863371314,
6,
"and edi, 0x7fffffff"
],
[
1863371320,
3,
"cmp edi, dword ptr [esi + 0x3c]"
],
[
1863371323,
2,
"jae 0x6f10ca7b"
],
[
1863371325,
3,
"mov eax, dword ptr [esi + 0x2c]"
],
[
1863371328,
4,
"cmp dword ptr [eax + edi*8], -2"
],
[
1863371332,
3,
"mov edi, dword ptr [ebp - 4]"
],
[
1863371335,
2,
"jne 0x6f10ca7e"
],
[
1863371337,
2,
"test edx, edx"
],
[
1863371339,
2,
"je 0x6f10ca67"
],
[
1863371341,
3,
"mov eax, dword ptr [esi + 0x2c]"
],
[
1863371344,
6,
"and ecx, 0x7fffffff"
],
[
1863371350,
4,
"mov edx, dword ptr [eax + ecx*8 + 4]"
],
[
1863371354,
2,
"xor ecx, ecx"
],
[
1863371356,
3,
"mov eax, dword ptr [edx + 0x18]"
],
[
1863371359,
3,
"cmp eax, dword ptr [edi + 4]"
],
[
1863371362,
3,
"cmove ecx, edx"
],
[
1863371365,
2,
"jmp 0x6f10ca80"
],
[
1863371367,
3,
"mov eax, dword ptr [esi + 0xc]"
],
[
1863371370,
4,
"mov edx, dword ptr [eax + ecx*8 + 4]"
],
[
1863371374,
2,
"xor ecx, ecx"
],
[
1863371376,
3,
"mov eax, dword ptr [edx + 0x18]"
],
[
1863371379,
3,
"cmp eax, dword ptr [edi + 4]"
],
[
1863371382,
3,
"cmove ecx, edx"
],
[
1863371385,
2,
"jmp 0x6f10ca80"
],
[
1863371387,
3,
"mov edi, dword ptr [ebp - 4]"
],
[
1863371390,
2,
"xor ecx, ecx"
],
[
1863371392,
3,
"mov eax, dword ptr [ebp - 8]"
],
[
1863371395,
3,
"cmp dword ptr [ebp + 8], ecx"
],
[
1863371398,
2,
"je 0x6f10ca9d"
],
[
1863371400,
1,
"inc ebx"
],
[
1863371401,
3,
"add edi, 0xc"
],
[
1863371404,
3,
"mov dword ptr [ebp - 4], edi"
],
[
1863371407,
3,
"cmp ebx, dword ptr [eax + 0x74]"
],
[
1863371410,
2,
"jb 0x6f10ca15"
],
[
1863371412,
1,
"pop edi"
],
[
1863371413,
1,
"pop esi"
],
[
1863371414,
1,
"pop ebx"
],
[
1863371415,
2,
"mov esp, ebp"
],
[
1863371417,
1,
"pop ebp"
],
[
1863371418,
3,
"ret 8"
],
[
1863371421,
4,
"cmp dword ptr [ebp + 0xc], 0"
],
[
1863371425,
3,
"lea ecx, [ebx + ebx*2]"
],
[
1863371428,
3,
"mov eax, dword ptr [eax + 0x64]"
],
[
1863371431,
3,
"lea ecx, [eax + ecx*4]"
],
[
1863371434,
3,
"mov eax, dword ptr [ecx + 8]"
],
[
1863371437,
2,
"je 0x6f10cabe"
],
[
1863371439,
1,
"pop edi"
],
[
1863371440,
3,
"or eax, 2"
],
[
1863371443,
1,
"pop esi"
],
[
1863371444,
3,
"mov dword ptr [ecx + 8], eax"
],
[
1863371447,
1,
"pop ebx"
],
[
1863371448,
2,
"mov esp, ebp"
],
[
1863371450,
1,
"pop ebp"
],
[
1863371451,
3,
"ret 8"
],
[
1863371454,
3,
"and eax, 0xfffffffd"
],
[
1863371457,
1,
"pop edi"
],
[
1863371458,
3,
"mov dword ptr [ecx + 8], eax"
],
[
1863371461,
1,
"pop esi"
],
[
1863371462,
1,
"pop ebx"
],
[
1863371463,
2,
"mov esp, ebp"
],
[
1863371465,
1,
"pop ebp"
],
[
1863371466,
3,
"ret 8"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f10cf30": {
"start": 1863372592,
"end": 1863372791,
"bytes": 199,
"insns": 78,
"boundary": "ret+cc(9)",
"sha": "39e62f6c7c372ad1fa60f50c8397bac3dcffc264818569e3c174f8441c322171",
"head8": "558bec83ec088bc1",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1863372592,
1,
"push ebp"
],
[
1863372593,
2,
"mov ebp, esp"
],
[
1863372595,
3,
"sub esp, 8"
],
[
1863372598,
2,
"mov eax, ecx"
],
[
1863372600,
1,
"push ebx"
],
[
1863372601,
2,
"xor ebx, ebx"
],
[
1863372603,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1863372606,
1,
"push esi"
],
[
1863372607,
1,
"push edi"
],
[
1863372608,
3,
"cmp dword ptr [eax + 0x74], ebx"
],
[
1863372611,
6,
"jbe 0x6f10cfd4"
],
[
1863372617,
3,
"mov edi, dword ptr [eax + 0x64]"
],
[
1863372620,
6,
"mov esi, dword ptr [0x6fbe40a8]"
],
[
1863372626,
3,
"mov dword ptr [ebp - 4], edi"
],
[
1863372629,
2,
"mov ecx, dword ptr [edi]"
],
[
1863372631,
2,
"mov edx, ecx"
],
[
1863372633,
3,
"shr edx, 0x1f"
],
[
1863372636,
2,
"test edx, edx"
],
[
1863372638,
2,
"jne 0x6f10cf70"
],
[
1863372640,
3,
"cmp ecx, dword ptr [esi + 0x1c]"
],
[
1863372643,
2,
"jae 0x6f10cfbe"
],
[
1863372645,
3,
"mov eax, dword ptr [esi + 0xc]"
],
[
1863372648,
4,
"cmp dword ptr [eax + ecx*8], -2"
],
[
1863372652,
2,
"je 0x6f10cf89"
],
[
1863372654,
2,
"jmp 0x6f10cfbe"
],
[
1863372656,
2,
"mov edi, ecx"
],
[
1863372658,
6,
"and edi, 0x7fffffff"
],
[
1863372664,
3,
"cmp edi, dword ptr [esi + 0x3c]"
],
[
1863372667,
2,
"jae 0x6f10cfbb"
],
[
1863372669,
3,
"mov eax, dword ptr [esi + 0x2c]"
],
[
1863372672,
4,
"cmp dword ptr [eax + edi*8], -2"
],
[
1863372676,
3,
"mov edi, dword ptr [ebp - 4]"
],
[
1863372679,
2,
"jne 0x6f10cfbe"
],
[
1863372681,
2,
"test edx, edx"
],
[
1863372683,
2,
"je 0x6f10cfa7"
],
[
1863372685,
3,
"mov eax, dword ptr [esi + 0x2c]"
],
[
1863372688,
6,
"and ecx, 0x7fffffff"
],
[
1863372694,
4,
"mov edx, dword ptr [eax + ecx*8 + 4]"
],
[
1863372698,
2,
"xor ecx, ecx"
],
[
1863372700,
3,
"mov eax, dword ptr [edx + 0x18]"
],
[
1863372703,
3,
"cmp eax, dword ptr [edi + 4]"
],
[
1863372706,
3,
"cmove ecx, edx"
],
[
1863372709,
2,
"jmp 0x6f10cfc0"
],
[
1863372711,
3,
"mov eax, dword ptr [esi + 0xc]"
],
[
1863372714,
4,
"mov edx, dword ptr [eax + ecx*8 + 4]"
],
[
1863372718,
2,
"xor ecx, ecx"
],
[
1863372720,
3,
"mov eax, dword ptr [edx + 0x18]"
],
[
1863372723,
3,
"cmp eax, dword ptr [edi + 4]"
],
[
1863372726,
3,
"cmove ecx, edx"
],
[
1863372729,
2,
"jmp 0x6f10cfc0"
],
[
1863372731,
3,
"mov edi, dword ptr [ebp - 4]"
],
[
1863372734,
2,
"xor ecx, ecx"
],
[
1863372736,
3,
"mov eax, dword ptr [ebp - 8]"
],
[
1863372739,
3,
"cmp dword ptr [ebp + 8], ecx"
],
[
1863372742,
2,
"je 0x6f10cfdf"
],
[
1863372744,
1,
"inc ebx"
],
[
1863372745,
3,
"add edi, 0xc"
],
[
1863372748,
3,
"mov dword ptr [ebp - 4], edi"
],
[
1863372751,
3,
"cmp ebx, dword ptr [eax + 0x74]"
],
[
1863372754,
2,
"jb 0x6f10cf55"
],
[
1863372756,
1,
"pop edi"
],
[
1863372757,
1,
"pop esi"
],
[
1863372758,
2,
"xor eax, eax"
],
[
1863372760,
1,
"pop ebx"
],
[
1863372761,
2,
"mov esp, ebp"
],
[
1863372763,
1,
"pop ebp"
],
[
1863372764,
3,
"ret 4"
],
[
1863372767,
3,
"mov eax, dword ptr [eax + 0x64]"
],
[
1863372770,
3,
"lea ecx, [ebx + ebx*2]"
],
[
1863372773,
1,
"pop edi"
],
[
1863372774,
1,
"pop esi"
],
[
1863372775,
1,
"pop ebx"
],
[
1863372776,
4,
"mov eax, dword ptr [eax + ecx*4 + 8]"
],
[
1863372780,
2,
"shr eax, 1"
],
[
1863372782,
3,
"and eax, 1"
],
[
1863372785,
2,
"mov esp, ebp"
],
[
1863372787,
1,
"pop ebp"
],
[
1863372788,
3,
"ret 4"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f184d50": {
"start": 1863863632,
"end": 1863863887,
"bytes": 255,
"insns": 76,
"boundary": "jmp+cc(1)",
"sha": "403d4a6113c13c214b4f306c4093cee3a41963081dceb576e743712b95160291",
"head8": "558bec6aff688bb7",
"term": "jmp 0x6f184e0a",
"r626_join": true,
"seq": [
[
1863863632,
1,
"push ebp"
],
[
1863863633,
2,
"mov ebp, esp"
],
[
1863863635,
2,
"push -1"
],
[
1863863637,
5,
"push 0x6f8bb78b"
],
[
1863863642,
6,
"mov eax, dword ptr fs:[0]"
],
[
1863863648,
1,
"push eax"
],
[
1863863649,
6,
"sub esp, 0x118"
],
[
1863863655,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1863863660,
2,
"xor eax, ebp"
],
[
1863863662,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1863863665,
1,
"push ebx"
],
[
1863863666,
1,
"push esi"
],
[
1863863667,
1,
"push edi"
],
[
1863863668,
1,
"push eax"
],
[
1863863669,
3,
"lea eax, [ebp - 0xc]"
],
[
1863863672,
6,
"mov dword ptr fs:[0], eax"
],
[
1863863678,
2,
"mov ebx, edx"
],
[
1863863680,
6,
"mov dword ptr [ebp - 0x120], ecx"
],
[
1863863686,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1863863689,
6,
"mov dword ptr [ebp - 0x124], eax"
],
[
1863863695,
10,
"mov dword ptr [ebp - 0x11c], 0"
],
[
1863863705,
10,
"mov dword ptr [ebp - 0x118], 0"
],
[
1863863715,
10,
"mov dword ptr [ebp - 0x114], 0"
],
[
1863863725,
2,
"mov eax, dword ptr [ecx]"
],
[
1863863727,
2,
"xor edi, edi"
],
[
1863863729,
7,
"mov dword ptr [ebp - 4], 0"
],
[
1863863736,
3,
"call dword ptr [eax + 0x54]"
],
[
1863863739,
2,
"test eax, eax"
],
[
1863863741,
2,
"je 0x6f184df2"
],
[
1863863743,
2,
"test ebx, ebx"
],
[
1863863745,
2,
"je 0x6f184df2"
],
[
1863863747,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1863863750,
2,
"test ecx, ecx"
],
[
1863863752,
2,
"je 0x6f184df2"
],
[
1863863754,
3,
"mov esi, dword ptr [ebp + 0x10]"
],
[
1863863757,
6,
"lea edx, [ebp - 0x11c]"
],
[
1863863763,
1,
"push edx"
],
[
1863863764,
3,
"and esi, 1"
],
[
1863863767,
1,
"push esi"
],
[
1863863768,
1,
"push ebx"
],
[
1863863769,
1,
"push ecx"
],
[
1863863770,
3,
"lea ecx, [eax + 0x18]"
],
[
1863863773,
5,
"call 0x6f1830d0"
],
[
1863863778,
6,
"cmp dword ptr [ebp - 0x118], edi"
],
[
1863863784,
2,
"je 0x6f184e47"
],
[
1863863786,
6,
"mov eax, dword ptr [ebp - 0x114]"
],
[
1863863792,
2,
"mov edi, dword ptr [eax]"
],
[
1863863794,
6,
"push dword ptr [ebp - 0x124]"
],
[
1863863800,
6,
"mov ecx, dword ptr [ebp - 0x120]"
],
[
1863863806,
2,
"mov edx, edi"
],
[
1863863808,
5,
"call 0x6f184e50"
],
[
1863863813,
5,
"mov esi, 1"
],
[
1863863818,
7,
"cmp dword ptr [ebp - 0x11c], 0x40"
],
[
1863863825,
2,
"jbe 0x6f184e27"
],
[
1863863827,
2,
"push 0"
],
[
1863863829,
2,
"push -2"
],
[
1863863831,
5,
"push 0x6fb7a270"
],
[
1863863836,
6,
"push dword ptr [ebp - 0x114]"
],
[
1863863842,
5,
"call 0x6f1205ce"
],
[
1863863847,
2,
"mov eax, esi"
],
[
1863863849,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1863863852,
7,
"mov dword ptr fs:[0], ecx"
],
[
1863863859,
1,
"pop ecx"
],
[
1863863860,
1,
"pop edi"
],
[
1863863861,
1,
"pop esi"
],
[
1863863862,
1,
"pop ebx"
],
[
1863863863,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1863863866,
2,
"xor ecx, ebp"
],
[
1863863868,
5,
"call 0x6f771125"
],
[
1863863873,
2,
"mov esp, ebp"
],
[
1863863875,
1,
"pop ebp"
],
[
1863863876,
3,
"ret 0xc"
],
[
1863863879,
2,
"test esi, esi"
],
[
1863863881,
2,
"je 0x6f184df2"
],
[
1863863883,
2,
"xor esi, esi"
],
[
1863863885,
2,
"jmp 0x6f184e0a"
]
],
"out_calls": [
[
1863863773,
"0x6f1830d0"
],
[
1863863808,
"0x6f184e50"
],
[
1863863842,
"0x6f1205ce"
],
[
1863863868,
"0x6f771125"
]
],
"vt_calls": [
[
1863863736,
"call dword ptr [eax + 0x54]"
]
]
},
"0x6f235360": {
"start": 1864586080,
"end": 1864586117,
"bytes": 37,
"insns": 17,
"boundary": "ret+cc(11)",
"sha": "95b2515a0a3550b1bbfa725391f8ffb35c3842105f99006b2d98e7b81b95edde",
"head8": "568bf18b0e85c974",
"term": "ret",
"r626_join": true,
"seq": [
[
1864586080,
1,
"push esi"
],
[
1864586081,
2,
"mov esi, ecx"
],
[
1864586083,
2,
"mov ecx, dword ptr [esi]"
],
[
1864586085,
2,
"test ecx, ecx"
],
[
1864586087,
2,
"je 0x6f235383"
],
[
1864586089,
2,
"mov eax, dword ptr [ecx]"
],
[
1864586091,
3,
"call dword ptr [eax + 8]"
],
[
1864586094,
2,
"mov ecx, dword ptr [esi]"
],
[
1864586096,
2,
"test ecx, ecx"
],
[
1864586098,
2,
"je 0x6f23537d"
],
[
1864586100,
3,
"dec dword ptr [ecx + 4]"
],
[
1864586103,
2,
"jne 0x6f23537d"
],
[
1864586105,
2,
"mov eax, dword ptr [ecx]"
],
[
1864586107,
2,
"call dword ptr [eax]"
],
[
1864586109,
6,
"mov dword ptr [esi], 0"
],
[
1864586115,
1,
"pop esi"
],
[
1864586116,
1,
"ret"
]
],
"out_calls": [],
"vt_calls": [
[
1864586091,
"call dword ptr [eax + 8]"
],
[
1864586107,
"call dword ptr [eax]"
]
]
},
"0x6f247c50": {
"start": 1864662096,
"end": 1864662115,
"bytes": 19,
"insns": 7,
"boundary": "ret+cc(12)",
"sha": "971594d9ee86c3b6dcec411595dcd9813ff77cd1a04b5fd5c098d72f98ccfda3",
"head8": "558bec8b89c40200",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1864662096,
1,
"push ebp"
],
[
1864662097,
2,
"mov ebp, esp"
],
[
1864662099,
6,
"mov ecx, dword ptr [ecx + 0x2c4]"
],
[
1864662105,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1864662108,
3,
"mov eax, dword ptr [ecx + eax*4]"
],
[
1864662111,
1,
"pop ebp"
],
[
1864662112,
3,
"ret 4"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f323260": {
"start": 1865560672,
"end": 1865560723,
"bytes": 51,
"insns": 19,
"boundary": "ret+cc(12)",
"sha": "bb26d1989d1e8ec4b91acf4b6b715b5d768f8b742679d70038c87456ecf44ec4",
"head8": "568bf2ba28ad986f",
"term": "ret",
"r626_join": true,
"seq": [
[
1865560672,
1,
"push esi"
],
[
1865560673,
2,
"mov esi, edx"
],
[
1865560675,
5,
"mov edx, 0x6f98ad28"
],
[
1865560680,
5,
"call 0x6f322c30"
],
[
1865560685,
2,
"test eax, eax"
],
[
1865560687,
2,
"je 0x6f32328c"
],
[
1865560689,
6,
"mov ecx, dword ptr [eax + 0xb0]"
],
[
1865560695,
2,
"test ecx, ecx"
],
[
1865560697,
2,
"je 0x6f32328c"
],
[
1865560699,
6,
"mov eax, dword ptr [eax + 0xb4]"
],
[
1865560705,
1,
"dec ecx"
],
[
1865560706,
2,
"cmp ecx, esi"
],
[
1865560708,
3,
"cmovb esi, ecx"
],
[
1865560711,
3,
"mov eax, dword ptr [eax + esi*4]"
],
[
1865560714,
1,
"pop esi"
],
[
1865560715,
1,
"ret"
],
[
1865560716,
5,
"mov eax, 0x6f988260"
],
[
1865560721,
1,
"pop esi"
],
[
1865560722,
1,
"ret"
]
],
"out_calls": [
[
1865560680,
"0x6f322c30"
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
"r626_join": true,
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
"0x6f3587f0": {
"start": 1865779184,
"end": 1865779236,
"bytes": 52,
"insns": 24,
"boundary": "ret+cc(12)",
"sha": "914f21479007ceed0f726c46a759296ed213f996944fbcfd4a7d340d4b69a0a0",
"head8": "558bec56578bf28b",
"term": "ret 0x14",
"r626_join": true,
"seq": [
[
1865779184,
1,
"push ebp"
],
[
1865779185,
2,
"mov ebp, esp"
],
[
1865779187,
1,
"push esi"
],
[
1865779188,
1,
"push edi"
],
[
1865779189,
2,
"mov esi, edx"
],
[
1865779191,
2,
"mov edi, ecx"
],
[
1865779193,
2,
"xor edx, edx"
],
[
1865779195,
2,
"xor ecx, ecx"
],
[
1865779197,
5,
"call 0x6f34f3a0"
],
[
1865779202,
2,
"test eax, eax"
],
[
1865779204,
2,
"je 0x6f35881e"
],
[
1865779206,
3,
"push dword ptr [ebp + 0x18]"
],
[
1865779209,
2,
"mov ecx, eax"
],
[
1865779211,
3,
"push dword ptr [ebp + 0x14]"
],
[
1865779214,
3,
"push dword ptr [ebp + 0x10]"
],
[
1865779217,
3,
"push dword ptr [ebp + 0xc]"
],
[
1865779220,
3,
"push dword ptr [ebp + 8]"
],
[
1865779223,
1,
"push esi"
],
[
1865779224,
1,
"push edi"
],
[
1865779225,
5,
"call 0x6f34ddf0"
],
[
1865779230,
1,
"pop edi"
],
[
1865779231,
1,
"pop esi"
],
[
1865779232,
1,
"pop ebp"
],
[
1865779233,
3,
"ret 0x14"
]
],
"out_calls": [
[
1865779197,
"0x6f34f3a0"
],
[
1865779225,
"0x6f34ddf0"
]
],
"vt_calls": []
},
"0x6f358830": {
"start": 1865779248,
"end": 1865779297,
"bytes": 49,
"insns": 23,
"boundary": "ret+cc(12)",
"sha": "07f4aa360b764fed76d9525c684e83de58c4622ae8f67b3235b42fec29a20f4c",
"head8": "558bec56578bf28b",
"term": "ret 0x10",
"r626_join": true,
"seq": [
[
1865779248,
1,
"push ebp"
],
[
1865779249,
2,
"mov ebp, esp"
],
[
1865779251,
1,
"push esi"
],
[
1865779252,
1,
"push edi"
],
[
1865779253,
2,
"mov esi, edx"
],
[
1865779255,
2,
"mov edi, ecx"
],
[
1865779257,
2,
"xor edx, edx"
],
[
1865779259,
2,
"xor ecx, ecx"
],
[
1865779261,
5,
"call 0x6f34f3a0"
],
[
1865779266,
2,
"test eax, eax"
],
[
1865779268,
2,
"je 0x6f35885b"
],
[
1865779270,
3,
"push dword ptr [ebp + 0x14]"
],
[
1865779273,
2,
"mov ecx, eax"
],
[
1865779275,
3,
"push dword ptr [ebp + 0x10]"
],
[
1865779278,
3,
"push dword ptr [ebp + 0xc]"
],
[
1865779281,
3,
"push dword ptr [ebp + 8]"
],
[
1865779284,
1,
"push esi"
],
[
1865779285,
1,
"push edi"
],
[
1865779286,
5,
"call 0x6f34de60"
],
[
1865779291,
1,
"pop edi"
],
[
1865779292,
1,
"pop esi"
],
[
1865779293,
1,
"pop ebp"
],
[
1865779294,
3,
"ret 0x10"
]
],
"out_calls": [
[
1865779261,
"0x6f34f3a0"
],
[
1865779286,
"0x6f34de60"
]
],
"vt_calls": []
},
"0x6f3588a0": {
"start": 1865779360,
"end": 1865779400,
"bytes": 40,
"insns": 20,
"boundary": "ret+cc(8)",
"sha": "9f5203f666bd98aedee9d54135528ea5b460664c3986329e574a133734a576d8",
"head8": "558bec56578bf28b",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1865779360,
1,
"push ebp"
],
[
1865779361,
2,
"mov ebp, esp"
],
[
1865779363,
1,
"push esi"
],
[
1865779364,
1,
"push edi"
],
[
1865779365,
2,
"mov esi, edx"
],
[
1865779367,
2,
"mov edi, ecx"
],
[
1865779369,
2,
"xor edx, edx"
],
[
1865779371,
2,
"xor ecx, ecx"
],
[
1865779373,
5,
"call 0x6f34f3a0"
],
[
1865779378,
2,
"test eax, eax"
],
[
1865779380,
2,
"je 0x6f3588c2"
],
[
1865779382,
3,
"push dword ptr [ebp + 8]"
],
[
1865779385,
2,
"mov ecx, eax"
],
[
1865779387,
1,
"push esi"
],
[
1865779388,
1,
"push edi"
],
[
1865779389,
5,
"call 0x6f34df50"
],
[
1865779394,
1,
"pop edi"
],
[
1865779395,
1,
"pop esi"
],
[
1865779396,
1,
"pop ebp"
],
[
1865779397,
3,
"ret 4"
]
],
"out_calls": [
[
1865779373,
"0x6f34f3a0"
],
[
1865779389,
"0x6f34df50"
]
],
"vt_calls": []
},
"0x6f358ba0": {
"start": 1865780128,
"end": 1865780154,
"bytes": 26,
"insns": 12,
"boundary": "ret+cc(6)",
"sha": "9e9d8d797c0f9dc396ac109e07cfc023e922fdaa4ff5500d9cb3ce2a46759f2b",
"head8": "568bf133d233c9e8",
"term": "ret",
"r626_join": true,
"seq": [
[
1865780128,
1,
"push esi"
],
[
1865780129,
2,
"mov esi, ecx"
],
[
1865780131,
2,
"xor edx, edx"
],
[
1865780133,
2,
"xor ecx, ecx"
],
[
1865780135,
5,
"call 0x6f34f3a0"
],
[
1865780140,
2,
"test eax, eax"
],
[
1865780142,
2,
"je 0x6f358bb8"
],
[
1865780144,
1,
"push esi"
],
[
1865780145,
2,
"mov ecx, eax"
],
[
1865780147,
5,
"call 0x6f34efc0"
],
[
1865780152,
1,
"pop esi"
],
[
1865780153,
1,
"ret"
]
],
"out_calls": [
[
1865780135,
"0x6f34f3a0"
],
[
1865780147,
"0x6f34efc0"
]
],
"vt_calls": []
},
"0x6f358bc0": {
"start": 1865780160,
"end": 1865780186,
"bytes": 26,
"insns": 12,
"boundary": "ret+cc(6)",
"sha": "db855f4cfd6c64c14f13fbf64400c09b61c46620cebad224791fa379ba739cfd",
"head8": "568bf133d233c9e8",
"term": "ret",
"r626_join": true,
"seq": [
[
1865780160,
1,
"push esi"
],
[
1865780161,
2,
"mov esi, ecx"
],
[
1865780163,
2,
"xor edx, edx"
],
[
1865780165,
2,
"xor ecx, ecx"
],
[
1865780167,
5,
"call 0x6f34f3a0"
],
[
1865780172,
2,
"test eax, eax"
],
[
1865780174,
2,
"je 0x6f358bd8"
],
[
1865780176,
1,
"push esi"
],
[
1865780177,
2,
"mov ecx, eax"
],
[
1865780179,
5,
"call 0x6f34f050"
],
[
1865780184,
1,
"pop esi"
],
[
1865780185,
1,
"ret"
]
],
"out_calls": [
[
1865780167,
"0x6f34f3a0"
],
[
1865780179,
"0x6f34f050"
]
],
"vt_calls": []
},
"0x6f359c00": {
"start": 1865784320,
"end": 1865784360,
"bytes": 40,
"insns": 20,
"boundary": "ret+cc(8)",
"sha": "e5351065eb45018bdf64bd3cb76b250edab66c17488deb025750979a9867eb69",
"head8": "558bec56578bf28b",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1865784320,
1,
"push ebp"
],
[
1865784321,
2,
"mov ebp, esp"
],
[
1865784323,
1,
"push esi"
],
[
1865784324,
1,
"push edi"
],
[
1865784325,
2,
"mov esi, edx"
],
[
1865784327,
2,
"mov edi, ecx"
],
[
1865784329,
2,
"xor edx, edx"
],
[
1865784331,
2,
"xor ecx, ecx"
],
[
1865784333,
5,
"call 0x6f34f3a0"
],
[
1865784338,
2,
"test eax, eax"
],
[
1865784340,
2,
"je 0x6f359c22"
],
[
1865784342,
3,
"push dword ptr [ebp + 8]"
],
[
1865784345,
2,
"mov ecx, eax"
],
[
1865784347,
1,
"push esi"
],
[
1865784348,
1,
"push edi"
],
[
1865784349,
5,
"call 0x6f355b80"
],
[
1865784354,
1,
"pop edi"
],
[
1865784355,
1,
"pop esi"
],
[
1865784356,
1,
"pop ebp"
],
[
1865784357,
3,
"ret 4"
]
],
"out_calls": [
[
1865784333,
"0x6f34f3a0"
],
[
1865784349,
"0x6f355b80"
]
],
"vt_calls": []
},
"0x6f359c30": {
"start": 1865784368,
"end": 1865784408,
"bytes": 40,
"insns": 20,
"boundary": "ret+cc(8)",
"sha": "f8f4a954f2ddb0a3a8705dec4dfb90fa90e181411fc18e394db39ed6db71df1e",
"head8": "558bec56578bf28b",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1865784368,
1,
"push ebp"
],
[
1865784369,
2,
"mov ebp, esp"
],
[
1865784371,
1,
"push esi"
],
[
1865784372,
1,
"push edi"
],
[
1865784373,
2,
"mov esi, edx"
],
[
1865784375,
2,
"mov edi, ecx"
],
[
1865784377,
2,
"xor edx, edx"
],
[
1865784379,
2,
"xor ecx, ecx"
],
[
1865784381,
5,
"call 0x6f34f3a0"
],
[
1865784386,
2,
"test eax, eax"
],
[
1865784388,
2,
"je 0x6f359c52"
],
[
1865784390,
3,
"push dword ptr [ebp + 8]"
],
[
1865784393,
2,
"mov ecx, eax"
],
[
1865784395,
1,
"push esi"
],
[
1865784396,
1,
"push edi"
],
[
1865784397,
5,
"call 0x6f355be0"
],
[
1865784402,
1,
"pop edi"
],
[
1865784403,
1,
"pop esi"
],
[
1865784404,
1,
"pop ebp"
],
[
1865784405,
3,
"ret 4"
]
],
"out_calls": [
[
1865784381,
"0x6f34f3a0"
],
[
1865784397,
"0x6f355be0"
]
],
"vt_calls": []
},
"0x6f392790": {
"start": 1866016656,
"end": 1866016698,
"bytes": 42,
"insns": 13,
"boundary": "ret+cc(6)",
"sha": "af883c0feaa6fd8f2a0c372eea79ef6b244e69ca29e992761a9826bb520438c9",
"head8": "568bf18b8e3c0100",
"term": "ret",
"r626_join": true,
"seq": [
[
1866016656,
1,
"push esi"
],
[
1866016657,
2,
"mov esi, ecx"
],
[
1866016659,
6,
"mov ecx, dword ptr [esi + 0x13c]"
],
[
1866016665,
2,
"mov eax, dword ptr [ecx]"
],
[
1866016667,
10,
"mov dword ptr [ecx + 0x90], 0"
],
[
1866016677,
3,
"call dword ptr [eax + 0x64]"
],
[
1866016680,
2,
"mov ecx, esi"
],
[
1866016682,
5,
"call 0x6f3ada70"
],
[
1866016687,
2,
"push 0"
],
[
1866016689,
2,
"mov ecx, esi"
],
[
1866016691,
5,
"call 0x6f3af8c0"
],
[
1866016696,
1,
"pop esi"
],
[
1866016697,
1,
"ret"
]
],
"out_calls": [
[
1866016682,
"0x6f3ada70"
],
[
1866016691,
"0x6f3af8c0"
]
],
"vt_calls": [
[
1866016677,
"call dword ptr [eax + 0x64]"
]
]
},
"0x6f3daed0": {
"start": 1866313424,
"end": 1866313457,
"bytes": 33,
"insns": 10,
"boundary": "ret+cc(12)",
"sha": "beb56fb94346fae654e7efd97eeae40d3decd27e2a3767ffe5c9e32c875cfc23",
"head8": "81f9f2010d007413",
"term": "ret",
"r626_join": true,
"seq": [
[
1866313424,
6,
"cmp ecx, 0xd01f2"
],
[
1866313430,
2,
"je 0x6f3daeeb"
],
[
1866313432,
6,
"cmp ecx, 0xd01ee"
],
[
1866313438,
2,
"jb 0x6f3daee8"
],
[
1866313440,
6,
"cmp ecx, 0xd01f1"
],
[
1866313446,
2,
"jbe 0x6f3daeeb"
],
[
1866313448,
2,
"xor eax, eax"
],
[
1866313450,
1,
"ret"
],
[
1866313451,
5,
"mov eax, 1"
],
[
1866313456,
1,
"ret"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f3db030": {
"start": 1866313776,
"end": 1866314327,
"bytes": 551,
"insns": 186,
"boundary": "ret+cc(9)",
"sha": "38f375d1cda9f43d9522d7d2db8fab6a88bb3fe7528b9ff30ca9f76f465f8d30",
"head8": "558bec6aff68b059",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1866313776,
1,
"push ebp"
],
[
1866313777,
2,
"mov ebp, esp"
],
[
1866313779,
2,
"push -1"
],
[
1866313781,
5,
"push 0x6f8e59b0"
],
[
1866313786,
6,
"mov eax, dword ptr fs:[0]"
],
[
1866313792,
1,
"push eax"
],
[
1866313793,
3,
"sub esp, 0xc"
],
[
1866313796,
1,
"push ebx"
],
[
1866313797,
1,
"push esi"
],
[
1866313798,
1,
"push edi"
],
[
1866313799,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866313804,
2,
"xor eax, ebp"
],
[
1866313806,
1,
"push eax"
],
[
1866313807,
3,
"lea eax, [ebp - 0xc]"
],
[
1866313810,
6,
"mov dword ptr fs:[0], eax"
],
[
1866313816,
2,
"mov edi, ecx"
],
[
1866313818,
6,
"mov eax, dword ptr [edi + 0xa4]"
],
[
1866313824,
6,
"lea ecx, [edi + 0xa0]"
],
[
1866313830,
2,
"and eax, dword ptr [ecx]"
],
[
1866313832,
3,
"cmp eax, -1"
],
[
1866313835,
2,
"jne 0x6f3db071"
],
[
1866313837,
2,
"xor eax, eax"
],
[
1866313839,
2,
"jmp 0x6f3db076"
],
[
1866313841,
5,
"call 0x6f044150"
],
[
1866313846,
3,
"mov ebx, dword ptr [edi + 0x30]"
],
[
1866313849,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1866313852,
3,
"mov eax, dword ptr [eax + 0x30]"
],
[
1866313855,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1866313858,
2,
"test ebx, ebx"
],
[
1866313860,
2,
"jne 0x6f3db08f"
],
[
1866313862,
2,
"mov ecx, edi"
],
[
1866313864,
5,
"call 0x6f038ae0"
],
[
1866313869,
2,
"mov ebx, eax"
],
[
1866313871,
2,
"mov ecx, ebx"
],
[
1866313873,
5,
"call 0x6f668890"
],
[
1866313878,
3,
"push dword ptr [ebp - 0x10]"
],
[
1866313881,
2,
"mov edx, dword ptr [edi]"
],
[
1866313883,
2,
"mov esi, eax"
],
[
1866313885,
1,
"push esi"
],
[
1866313886,
2,
"mov ecx, edi"
],
[
1866313888,
3,
"mov dword ptr [ebp - 0x18], esi"
],
[
1866313891,
6,
"call dword ptr [edx + 0x310]"
],
[
1866313897,
2,
"test eax, eax"
],
[
1866313899,
6,
"jne 0x6f3db1d4"
],
[
1866313905,
3,
"cmp dword ptr [ebp + 8], eax"
],
[
1866313908,
2,
"je 0x6f3db10a"
],
[
1866313910,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1866313913,
7,
"mov dword ptr [ebp + 8], 7"
],
[
1866313920,
5,
"call 0x6f662960"
],
[
1866313925,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1866313928,
2,
"test eax, eax"
],
[
1866313930,
2,
"je 0x6f3db0f2"
],
[
1866313932,
2,
"mov ecx, esi"
],
[
1866313934,
5,
"call 0x6f247d20"
],
[
1866313939,
3,
"mov esi, dword ptr [ebp - 0x14]"
],
[
1866313942,
2,
"add esi, eax"
],
[
1866313944,
5,
"call 0x6f029ec0"
],
[
1866313949,
2,
"cmp esi, eax"
],
[
1866313951,
5,
"mov ecx, 7"
],
[
1866313956,
3,
"mov esi, dword ptr [ebp - 0x18]"
],
[
1866313959,
5,
"mov edx, 3"
],
[
1866313964,
3,
"cmovle ecx, edx"
],
[
1866313967,
3,
"mov dword ptr [ebp + 8], ecx"
],
[
1866313970,
6,
"push dword ptr [esi + 0x260]"
],
[
1866313976,
3,
"mov ecx, dword ptr [ebx + 0x30]"
],
[
1866313979,
5,
"call 0x6f668e40"
],
[
1866313984,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866313987,
2,
"mov edx, eax"
],
[
1866313989,
5,
"call 0x6f3589e0"
],
[
1866313994,
2,
"push 0"
],
[
1866313996,
1,
"push edi"
],
[
1866313997,
5,
"push 0xd01c1"
],
[
1866314002,
3,
"lea eax, [ebp + 8]"
],
[
1866314005,
2,
"mov ecx, esi"
],
[
1866314007,
1,
"push eax"
],
[
1866314008,
5,
"call 0x6f24b900"
],
[
1866314013,
2,
"mov ebx, eax"
],
[
1866314015,
2,
"mov ecx, dword ptr [ebx]"
],
[
1866314017,
7,
"mov dword ptr [ebp - 4], 0"
],
[
1866314024,
2,
"test ecx, ecx"
],
[
1866314026,
2,
"je 0x6f3db12f"
],
[
1866314028,
3,
"inc dword ptr [ecx + 4]"
],
[
1866314031,
6,
"mov ecx, dword ptr [edi + 0x94]"
],
[
1866314037,
2,
"test ecx, ecx"
],
[
1866314039,
2,
"je 0x6f3db142"
],
[
1866314041,
3,
"dec dword ptr [ecx + 4]"
],
[
1866314044,
2,
"jne 0x6f3db142"
],
[
1866314046,
2,
"mov eax, dword ptr [ecx]"
],
[
1866314048,
2,
"call dword ptr [eax]"
],
[
1866314050,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866314053,
2,
"mov eax, dword ptr [ebx]"
],
[
1866314055,
6,
"mov dword ptr [edi + 0x94], eax"
],
[
1866314061,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1866314068,
2,
"test ecx, ecx"
],
[
1866314070,
2,
"je 0x6f3db161"
],
[
1866314072,
3,
"dec dword ptr [ecx + 4]"
],
[
1866314075,
2,
"jne 0x6f3db161"
],
[
1866314077,
2,
"mov eax, dword ptr [ecx]"
],
[
1866314079,
2,
"call dword ptr [eax]"
],
[
1866314081,
2,
"push 0"
],
[
1866314083,
1,
"push edi"
],
[
1866314084,
5,
"push 0xd01c1"
],
[
1866314089,
3,
"lea eax, [ebp + 8]"
],
[
1866314092,
2,
"mov ecx, esi"
],
[
1866314094,
1,
"push eax"
],
[
1866314095,
5,
"call 0x6f24b9e0"
],
[
1866314100,
2,
"mov esi, eax"
],
[
1866314102,
2,
"mov ecx, dword ptr [esi]"
],
[
1866314104,
7,
"mov dword ptr [ebp - 4], 1"
],
[
1866314111,
2,
"test ecx, ecx"
],
[
1866314113,
2,
"je 0x6f3db186"
],
[
1866314115,
3,
"inc dword ptr [ecx + 4]"
],
[
1866314118,
6,
"mov ecx, dword ptr [edi + 0x98]"
],
[
1866314124,
2,
"test ecx, ecx"
],
[
1866314126,
2,
"je 0x6f3db199"
],
[
1866314128,
3,
"dec dword ptr [ecx + 4]"
],
[
1866314131,
2,
"jne 0x6f3db199"
],
[
1866314133,
2,
"mov eax, dword ptr [ecx]"
],
[
1866314135,
2,
"call dword ptr [eax]"
],
[
1866314137,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866314140,
2,
"mov eax, dword ptr [esi]"
],
[
1866314142,
6,
"mov dword ptr [edi + 0x98], eax"
],
[
1866314148,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1866314155,
2,
"test ecx, ecx"
],
[
1866314157,
6,
"je 0x6f3db243"
],
[
1866314163,
3,
"dec dword ptr [ecx + 4]"
],
[
1866314166,
6,
"jne 0x6f3db243"
],
[
1866314172,
2,
"mov eax, dword ptr [ecx]"
],
[
1866314174,
2,
"call dword ptr [eax]"
],
[
1866314176,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1866314179,
7,
"mov dword ptr fs:[0], ecx"
],
[
1866314186,
1,
"pop ecx"
],
[
1866314187,
1,
"pop edi"
],
[
1866314188,
1,
"pop esi"
],
[
1866314189,
1,
"pop ebx"
],
[
1866314190,
2,
"mov esp, ebp"
],
[
1866314192,
1,
"pop ebp"
],
[
1866314193,
3,
"ret 4"
],
[
1866314196,
2,
"push 1"
],
[
1866314198,
3,
"push dword ptr [ebp - 0x10]"
],
[
1866314201,
2,
"mov ecx, esi"
],
[
1866314203,
5,
"call 0x6f24d520"
],
[
1866314208,
2,
"mov eax, dword ptr [edi]"
],
[
1866314210,
2,
"mov ecx, edi"
],
[
1866314212,
2,
"push 1"
],
[
1866314214,
3,
"push dword ptr [ebp - 0x10]"
],
[
1866314217,
1,
"push esi"
],
[
1866314218,
6,
"call dword ptr [eax + 0x314]"
],
[
1866314224,
3,
"mov esi, dword ptr [ebp - 0x14]"
],
[
1866314227,
3,
"lea ecx, [ebp + 8]"
],
[
1866314230,
2,
"mov edx, esi"
],
[
1866314232,
5,
"call 0x6f40f5f0"
],
[
1866314237,
1,
"push eax"
],
[
1866314238,
2,
"mov ecx, edi"
],
[
1866314240,
5,
"call 0x6f415410"
],
[
1866314245,
3,
"lea eax, [ebp - 0x14]"
],
[
1866314248,
2,
"mov ecx, ebx"
],
[
1866314250,
1,
"push eax"
],
[
1866314251,
5,
"call 0x6f64e630"
],
[
1866314256,
1,
"push eax"
],
[
1866314257,
2,
"mov ecx, edi"
],
[
1866314259,
5,
"call 0x6f4193c0"
],
[
1866314264,
2,
"xor ecx, ecx"
],
[
1866314266,
5,
"call 0x6f3599f0"
],
[
1866314271,
2,
"mov ecx, esi"
],
[
1866314273,
5,
"call 0x6f65cf30"
],
[
1866314278,
2,
"push 0x25"
],
[
1866314280,
2,
"mov ecx, ebx"
],
[
1866314282,
5,
"call 0x6f64c440"
],
[
1866314287,
2,
"mov eax, dword ptr [ebx]"
],
[
1866314289,
2,
"mov ecx, ebx"
],
[
1866314291,
2,
"push 1"
],
[
1866314293,
2,
"push 0"
],
[
1866314295,
2,
"push 4"
],
[
1866314297,
6,
"mov eax, dword ptr [eax + 0x8c]"
],
[
1866314303,
2,
"call eax"
],
[
1866314305,
2,
"fstp st(0)"
],
[
1866314307,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1866314310,
7,
"mov dword ptr fs:[0], ecx"
],
[
1866314317,
1,
"pop ecx"
],
[
1866314318,
1,
"pop edi"
],
[
1866314319,
1,
"pop esi"
],
[
1866314320,
1,
"pop ebx"
],
[
1866314321,
2,
"mov esp, ebp"
],
[
1866314323,
1,
"pop ebp"
],
[
1866314324,
3,
"ret 4"
]
],
"out_calls": [
[
1866313841,
"0x6f044150"
],
[
1866313864,
"0x6f038ae0"
],
[
1866313873,
"0x6f668890"
],
[
1866313920,
"0x6f662960"
],
[
1866313934,
"0x6f247d20"
],
[
1866313944,
"0x6f029ec0"
],
[
1866313979,
"0x6f668e40"
],
[
1866313989,
"0x6f3589e0"
],
[
1866314008,
"0x6f24b900"
],
[
1866314095,
"0x6f24b9e0"
],
[
1866314203,
"0x6f24d520"
],
[
1866314232,
"0x6f40f5f0"
],
[
1866314240,
"0x6f415410"
],
[
1866314251,
"0x6f64e630"
],
[
1866314259,
"0x6f4193c0"
],
[
1866314266,
"0x6f3599f0"
],
[
1866314273,
"0x6f65cf30"
],
[
1866314282,
"0x6f64c440"
]
],
"vt_calls": [
[
1866313891,
"call dword ptr [edx + 0x310]"
],
[
1866314048,
"call dword ptr [eax]"
],
[
1866314079,
"call dword ptr [eax]"
],
[
1866314135,
"call dword ptr [eax]"
],
[
1866314174,
"call dword ptr [eax]"
],
[
1866314218,
"call dword ptr [eax + 0x314]"
],
[
1866314303,
"call eax"
]
]
},
"0x6f3dc700": {
"start": 1866319616,
"end": 1866319731,
"bytes": 115,
"insns": 44,
"boundary": "ret+cc(12)",
"sha": "a8e25b2319ef77fa2fd9c0b4fa1992478c18b3cbf29f2fa78295220956ee72d7",
"head8": "558bec8b4d0c5356",
"term": "ret 8",
"r626_join": true,
"seq": [
[
1866319616,
1,
"push ebp"
],
[
1866319617,
2,
"mov ebp, esp"
],
[
1866319619,
3,
"mov ecx, dword ptr [ebp + 0xc]"
],
[
1866319622,
1,
"push ebx"
],
[
1866319623,
1,
"push esi"
],
[
1866319624,
5,
"call 0x6f3fb060"
],
[
1866319629,
3,
"mov ebx, dword ptr [ebp + 8]"
],
[
1866319632,
2,
"mov esi, eax"
],
[
1866319634,
3,
"lea ecx, [ebx + 0x50]"
],
[
1866319637,
5,
"call 0x6f039860"
],
[
1866319642,
2,
"mov ecx, eax"
],
[
1866319644,
5,
"mov eax, 0x66666667"
],
[
1866319649,
2,
"imul ecx"
],
[
1866319651,
3,
"sar edx, 2"
],
[
1866319654,
2,
"mov eax, edx"
],
[
1866319656,
3,
"shr eax, 0x1f"
],
[
1866319659,
2,
"add eax, edx"
],
[
1866319661,
2,
"cmp eax, esi"
],
[
1866319663,
2,
"jge 0x6f3dc73c"
],
[
1866319665,
1,
"pop esi"
],
[
1866319666,
5,
"mov eax, 8"
],
[
1866319671,
1,
"pop ebx"
],
[
1866319672,
1,
"pop ebp"
],
[
1866319673,
3,
"ret 8"
],
[
1866319676,
3,
"mov ecx, dword ptr [ebp + 0xc]"
],
[
1866319679,
5,
"call 0x6f404740"
],
[
1866319684,
3,
"lea ecx, [ebx + 0x60]"
],
[
1866319687,
2,
"mov esi, eax"
],
[
1866319689,
5,
"call 0x6f039860"
],
[
1866319694,
2,
"mov ecx, eax"
],
[
1866319696,
5,
"mov eax, 0x66666667"
],
[
1866319701,
2,
"imul ecx"
],
[
1866319703,
2,
"xor eax, eax"
],
[
1866319705,
3,
"sar edx, 2"
],
[
1866319708,
2,
"mov ecx, edx"
],
[
1866319710,
3,
"shr ecx, 0x1f"
],
[
1866319713,
2,
"add ecx, edx"
],
[
1866319715,
5,
"mov edx, 9"
],
[
1866319720,
2,
"cmp ecx, esi"
],
[
1866319722,
1,
"pop esi"
],
[
1866319723,
3,
"cmovl eax, edx"
],
[
1866319726,
1,
"pop ebx"
],
[
1866319727,
1,
"pop ebp"
],
[
1866319728,
3,
"ret 8"
]
],
"out_calls": [
[
1866319624,
"0x6f3fb060"
],
[
1866319637,
"0x6f039860"
],
[
1866319679,
"0x6f404740"
],
[
1866319689,
"0x6f039860"
]
],
"vt_calls": []
},
"0x6f3dd040": {
"start": 1866321984,
"end": 1866322053,
"bytes": 69,
"insns": 31,
"boundary": "ret+cc(11)",
"sha": "d3f46422b07706f39e0d4ad1ee6f3259ab792c1289b30b60fc90dd108dc9ec59",
"head8": "558bec8b4d0833d2",
"term": "ret 8",
"r626_join": true,
"seq": [
[
1866321984,
1,
"push ebp"
],
[
1866321985,
2,
"mov ebp, esp"
],
[
1866321987,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866321990,
2,
"xor edx, edx"
],
[
1866321992,
5,
"call 0x6f326000"
],
[
1866321997,
3,
"mov edx, dword ptr [eax + 4]"
],
[
1866322000,
2,
"test edx, edx"
],
[
1866322002,
2,
"jne 0x6f3dd05b"
],
[
1866322004,
3,
"lea eax, [edx + 1]"
],
[
1866322007,
1,
"pop ebp"
],
[
1866322008,
3,
"ret 8"
],
[
1866322011,
2,
"xor ecx, ecx"
],
[
1866322013,
1,
"push esi"
],
[
1866322014,
2,
"test edx, edx"
],
[
1866322016,
2,
"je 0x6f3dd074"
],
[
1866322018,
3,
"mov eax, dword ptr [eax + 8]"
],
[
1866322021,
3,
"mov esi, dword ptr [ebp + 0xc]"
],
[
1866322024,
2,
"cmp dword ptr [eax], esi"
],
[
1866322026,
2,
"je 0x6f3dd07b"
],
[
1866322028,
1,
"inc ecx"
],
[
1866322029,
3,
"add eax, 4"
],
[
1866322032,
2,
"cmp ecx, edx"
],
[
1866322034,
2,
"jb 0x6f3dd068"
],
[
1866322036,
2,
"xor eax, eax"
],
[
1866322038,
1,
"pop esi"
],
[
1866322039,
1,
"pop ebp"
],
[
1866322040,
3,
"ret 8"
],
[
1866322043,
5,
"mov eax, 1"
],
[
1866322048,
1,
"pop esi"
],
[
1866322049,
1,
"pop ebp"
],
[
1866322050,
3,
"ret 8"
]
],
"out_calls": [
[
1866321992,
"0x6f326000"
]
],
"vt_calls": []
},
"0x6f3dd0e0": {
"start": 1866322144,
"end": 1866322251,
"bytes": 107,
"insns": 45,
"boundary": "ret+cc(5)",
"sha": "a4257aca6971867d80da29bc3427ebf8efa3f8d2a2816210f935876709f101f1",
"head8": "558bec83ec0c5657",
"term": "ret",
"r626_join": true,
"seq": [
[
1866322144,
1,
"push ebp"
],
[
1866322145,
2,
"mov ebp, esp"
],
[
1866322147,
3,
"sub esp, 0xc"
],
[
1866322150,
1,
"push esi"
],
[
1866322151,
1,
"push edi"
],
[
1866322152,
2,
"mov edi, ecx"
],
[
1866322154,
5,
"call 0x6f038ae0"
],
[
1866322159,
2,
"mov esi, eax"
],
[
1866322161,
2,
"test esi, esi"
],
[
1866322163,
2,
"je 0x6f3dd143"
],
[
1866322165,
3,
"mov edx, dword ptr [esi + 0x10]"
],
[
1866322168,
3,
"mov ecx, dword ptr [esi + 0xc]"
],
[
1866322171,
5,
"call 0x6f037350"
],
[
1866322176,
2,
"test eax, eax"
],
[
1866322178,
2,
"je 0x6f3dd143"
],
[
1866322180,
2,
"xor ecx, ecx"
],
[
1866322182,
7,
"cmp dword ptr [eax + 0xc], 0x2b61676c"
],
[
1866322189,
3,
"cmove ecx, eax"
],
[
1866322192,
2,
"test ecx, ecx"
],
[
1866322194,
2,
"je 0x6f3dd143"
],
[
1866322196,
4,
"cmp dword ptr [ecx + 0x20], 0"
],
[
1866322200,
2,
"jne 0x6f3dd143"
],
[
1866322202,
3,
"mov eax, dword ptr [edi + 0x2c]"
],
[
1866322205,
2,
"mov ecx, esi"
],
[
1866322207,
3,
"mov dword ptr [ebp - 0xc], eax"
],
[
1866322210,
3,
"mov eax, dword ptr [edi + 0x34]"
],
[
1866322213,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1866322216,
5,
"mov eax, dword ptr [0x6fbb81d4]"
],
[
1866322221,
2,
"push 4"
],
[
1866322223,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866322226,
3,
"lea eax, [ebp - 0xc]"
],
[
1866322229,
2,
"push 0"
],
[
1866322231,
1,
"push eax"
],
[
1866322232,
5,
"call 0x6f652620"
],
[
1866322237,
1,
"pop edi"
],
[
1866322238,
1,
"pop esi"
],
[
1866322239,
2,
"mov esp, ebp"
],
[
1866322241,
1,
"pop ebp"
],
[
1866322242,
1,
"ret"
],
[
1866322243,
1,
"pop edi"
],
[
1866322244,
2,
"xor eax, eax"
],
[
1866322246,
1,
"pop esi"
],
[
1866322247,
2,
"mov esp, ebp"
],
[
1866322249,
1,
"pop ebp"
],
[
1866322250,
1,
"ret"
]
],
"out_calls": [
[
1866322154,
"0x6f038ae0"
],
[
1866322171,
"0x6f037350"
],
[
1866322232,
"0x6f652620"
]
],
"vt_calls": []
},
"0x6f3ede30": {
"start": 1866391088,
"end": 1866391127,
"bytes": 39,
"insns": 15,
"boundary": "ret+cc(9)",
"sha": "3ff4bc5c5ea4988b0bd7447e76cc09430693510394f62500477848eb3cee6de4",
"head8": "558bec8b01ff7514",
"term": "ret 0x10",
"r626_join": true,
"seq": [
[
1866391088,
1,
"push ebp"
],
[
1866391089,
2,
"mov ebp, esp"
],
[
1866391091,
2,
"mov eax, dword ptr [ecx]"
],
[
1866391093,
3,
"push dword ptr [ebp + 0x14]"
],
[
1866391096,
6,
"call dword ptr [eax + 0x29c]"
],
[
1866391102,
2,
"test eax, eax"
],
[
1866391104,
2,
"je 0x6f3ede53"
],
[
1866391106,
3,
"mov edx, dword ptr [ebp + 0xc]"
],
[
1866391109,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866391112,
2,
"push 0"
],
[
1866391114,
1,
"push eax"
],
[
1866391115,
3,
"push dword ptr [ebp + 0x10]"
],
[
1866391118,
5,
"call 0x6f6ba710"
],
[
1866391123,
1,
"pop ebp"
],
[
1866391124,
3,
"ret 0x10"
]
],
"out_calls": [
[
1866391118,
"0x6f6ba710"
]
],
"vt_calls": [
[
1866391096,
"call dword ptr [eax + 0x29c]"
]
]
},
"0x6f3ee470": {
"start": 1866392688,
"end": 1866392797,
"bytes": 109,
"insns": 44,
"boundary": "ret+cc(3)",
"sha": "a0006e0c6e4bb6b615f6e3b24654e2d7647f52314f64141473dc41de5c6a0710",
"head8": "558bec5356578bf9",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1866392688,
1,
"push ebp"
],
[
1866392689,
2,
"mov ebp, esp"
],
[
1866392691,
1,
"push ebx"
],
[
1866392692,
1,
"push esi"
],
[
1866392693,
1,
"push edi"
],
[
1866392694,
2,
"mov edi, ecx"
],
[
1866392696,
3,
"mov ebx, dword ptr [edi + 0x30]"
],
[
1866392699,
2,
"test ebx, ebx"
],
[
1866392701,
2,
"jne 0x6f3ee486"
],
[
1866392703,
5,
"call 0x6f038ae0"
],
[
1866392708,
2,
"mov ebx, eax"
],
[
1866392710,
5,
"mov esi, 0x6fbe78e4"
],
[
1866392715,
2,
"jmp 0x6f3ee490"
],
[
1866392717,
3,
"lea ecx, [ecx]"
],
[
1866392720,
3,
"mov ecx, dword ptr [esi - 0xc]"
],
[
1866392723,
3,
"sub esi, 0xc"
],
[
1866392726,
2,
"test ecx, ecx"
],
[
1866392728,
2,
"je 0x6f3ee49f"
],
[
1866392730,
3,
"test dword ptr [edi + 0x20], ecx"
],
[
1866392733,
2,
"je 0x6f3ee4ce"
],
[
1866392735,
2,
"push 1"
],
[
1866392737,
2,
"push 1"
],
[
1866392739,
2,
"push 0"
],
[
1866392741,
3,
"push dword ptr [esi - 4]"
],
[
1866392744,
2,
"mov ecx, ebx"
],
[
1866392746,
3,
"push dword ptr [esi - 8]"
],
[
1866392749,
5,
"call 0x6f46f440"
],
[
1866392754,
2,
"test eax, eax"
],
[
1866392756,
2,
"je 0x6f3ee4ce"
],
[
1866392758,
4,
"cmp dword ptr [ebp + 8], 0"
],
[
1866392762,
2,
"mov ecx, eax"
],
[
1866392764,
2,
"push 1"
],
[
1866392766,
2,
"push 0"
],
[
1866392768,
2,
"je 0x6f3ee4c9"
],
[
1866392770,
5,
"call 0x6f3ee3c0"
],
[
1866392775,
2,
"jmp 0x6f3ee4ce"
],
[
1866392777,
5,
"call 0x6f3e9fa0"
],
[
1866392782,
6,
"cmp esi, 0x6fbe7800"
],
[
1866392788,
2,
"jne 0x6f3ee490"
],
[
1866392790,
1,
"pop edi"
],
[
1866392791,
1,
"pop esi"
],
[
1866392792,
1,
"pop ebx"
],
[
1866392793,
1,
"pop ebp"
],
[
1866392794,
3,
"ret 4"
]
],
"out_calls": [
[
1866392703,
"0x6f038ae0"
],
[
1866392749,
"0x6f46f440"
],
[
1866392770,
"0x6f3ee3c0"
],
[
1866392777,
"0x6f3e9fa0"
]
],
"vt_calls": []
},
"0x6f3f8600": {
"start": 1866434048,
"end": 1866434132,
"bytes": 84,
"insns": 32,
"boundary": "ret+cc(12)",
"sha": "94a45b8cad9425c772abd1a30e19f69a2fb66f890f20a635da98cca8b2d2b775",
"head8": "558bec83ec24a174",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1866434048,
1,
"push ebp"
],
[
1866434049,
2,
"mov ebp, esp"
],
[
1866434051,
3,
"sub esp, 0x24"
],
[
1866434054,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866434059,
2,
"xor eax, ebp"
],
[
1866434061,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866434064,
1,
"push esi"
],
[
1866434065,
1,
"push edi"
],
[
1866434066,
2,
"mov edi, edx"
],
[
1866434068,
2,
"mov esi, ecx"
],
[
1866434070,
2,
"push 0x20"
],
[
1866434072,
3,
"lea edx, [ebp - 0x24]"
],
[
1866434075,
5,
"mov ecx, 0x6f982980"
],
[
1866434080,
5,
"call 0x6f090b00"
],
[
1866434085,
2,
"mov ecx, esi"
],
[
1866434087,
5,
"call 0x6f667a20"
],
[
1866434092,
1,
"push eax"
],
[
1866434093,
3,
"lea eax, [ebp - 0x24]"
],
[
1866434096,
1,
"push eax"
],
[
1866434097,
5,
"push 0x6f982988"
],
[
1866434102,
3,
"push dword ptr [ebp + 8]"
],
[
1866434105,
1,
"push edi"
],
[
1866434106,
5,
"call 0x6f1205d4"
],
[
1866434111,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866434114,
3,
"add esp, 0x14"
],
[
1866434117,
2,
"xor ecx, ebp"
],
[
1866434119,
1,
"pop edi"
],
[
1866434120,
1,
"pop esi"
],
[
1866434121,
5,
"call 0x6f771125"
],
[
1866434126,
2,
"mov esp, ebp"
],
[
1866434128,
1,
"pop ebp"
],
[
1866434129,
3,
"ret 4"
]
],
"out_calls": [
[
1866434080,
"0x6f090b00"
],
[
1866434087,
"0x6f667a20"
],
[
1866434106,
"0x6f1205d4"
],
[
1866434121,
"0x6f771125"
]
],
"vt_calls": []
},
"0x6f3f8660": {
"start": 1866434144,
"end": 1866434228,
"bytes": 84,
"insns": 32,
"boundary": "ret+cc(12)",
"sha": "74a3fc74d0d69cd3fbbbd19aa5ca70c6b38f9d3bf89a6d9325f7eb5172bcd9de",
"head8": "558bec83ec24a174",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1866434144,
1,
"push ebp"
],
[
1866434145,
2,
"mov ebp, esp"
],
[
1866434147,
3,
"sub esp, 0x24"
],
[
1866434150,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866434155,
2,
"xor eax, ebp"
],
[
1866434157,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866434160,
1,
"push esi"
],
[
1866434161,
1,
"push edi"
],
[
1866434162,
2,
"mov edi, edx"
],
[
1866434164,
2,
"mov esi, ecx"
],
[
1866434166,
2,
"push 0x20"
],
[
1866434168,
3,
"lea edx, [ebp - 0x24]"
],
[
1866434171,
5,
"mov ecx, 0x6f982980"
],
[
1866434176,
5,
"call 0x6f090b00"
],
[
1866434181,
2,
"mov ecx, esi"
],
[
1866434183,
5,
"call 0x6f667a20"
],
[
1866434188,
1,
"push eax"
],
[
1866434189,
3,
"lea eax, [ebp - 0x24]"
],
[
1866434192,
1,
"push eax"
],
[
1866434193,
5,
"push 0x6f982988"
],
[
1866434198,
3,
"push dword ptr [ebp + 8]"
],
[
1866434201,
1,
"push edi"
],
[
1866434202,
5,
"call 0x6f1205d4"
],
[
1866434207,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866434210,
3,
"add esp, 0x14"
],
[
1866434213,
2,
"xor ecx, ebp"
],
[
1866434215,
1,
"pop edi"
],
[
1866434216,
1,
"pop esi"
],
[
1866434217,
5,
"call 0x6f771125"
],
[
1866434222,
2,
"mov esp, ebp"
],
[
1866434224,
1,
"pop ebp"
],
[
1866434225,
3,
"ret 4"
]
],
"out_calls": [
[
1866434176,
"0x6f090b00"
],
[
1866434183,
"0x6f667a20"
],
[
1866434202,
"0x6f1205d4"
],
[
1866434217,
"0x6f771125"
]
],
"vt_calls": []
},
"0x6f3f9420": {
"start": 1866437664,
"end": 1866437753,
"bytes": 89,
"insns": 35,
"boundary": "ret+cc(7)",
"sha": "086654579d6ccca57b0fbc37db5230fb6d23e27a435a10701d6cd07ff8fa466f",
"head8": "558bec83ec44a174",
"term": "ret",
"r626_join": true,
"seq": [
[
1866437664,
1,
"push ebp"
],
[
1866437665,
2,
"mov ebp, esp"
],
[
1866437667,
3,
"sub esp, 0x44"
],
[
1866437670,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866437675,
2,
"xor eax, ebp"
],
[
1866437677,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866437680,
1,
"push esi"
],
[
1866437681,
1,
"push edi"
],
[
1866437682,
2,
"mov esi, edx"
],
[
1866437684,
2,
"mov edi, ecx"
],
[
1866437686,
1,
"push esi"
],
[
1866437687,
2,
"mov edx, edi"
],
[
1866437689,
5,
"mov ecx, 0x6f98a5c4"
],
[
1866437694,
5,
"call 0x6f090b00"
],
[
1866437699,
2,
"push 0x40"
],
[
1866437701,
3,
"lea edx, [ebp - 0x44]"
],
[
1866437704,
5,
"mov ecx, 0x6f9a5b14"
],
[
1866437709,
5,
"call 0x6f090b00"
],
[
1866437714,
1,
"push esi"
],
[
1866437715,
5,
"push 0x6f9a5b28"
],
[
1866437720,
1,
"push edi"
],
[
1866437721,
5,
"call 0x6f12063a"
],
[
1866437726,
1,
"push esi"
],
[
1866437727,
3,
"lea eax, [ebp - 0x44]"
],
[
1866437730,
1,
"push eax"
],
[
1866437731,
1,
"push edi"
],
[
1866437732,
5,
"call 0x6f12063a"
],
[
1866437737,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866437740,
1,
"pop edi"
],
[
1866437741,
2,
"xor ecx, ebp"
],
[
1866437743,
1,
"pop esi"
],
[
1866437744,
5,
"call 0x6f771125"
],
[
1866437749,
2,
"mov esp, ebp"
],
[
1866437751,
1,
"pop ebp"
],
[
1866437752,
1,
"ret"
]
],
"out_calls": [
[
1866437694,
"0x6f090b00"
],
[
1866437709,
"0x6f090b00"
],
[
1866437721,
"0x6f12063a"
],
[
1866437732,
"0x6f12063a"
],
[
1866437744,
"0x6f771125"
]
],
"vt_calls": []
},
"0x6f3f9ea0": {
"start": 1866440352,
"end": 1866440444,
"bytes": 92,
"insns": 33,
"boundary": "ret+cc(4)",
"sha": "79905d1b7426f381cec0bc18865f47e7deb542f6974abdc25133e2311d9f9404",
"head8": "558bec8b513883ec",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1866440352,
1,
"push ebp"
],
[
1866440353,
2,
"mov ebp, esp"
],
[
1866440355,
3,
"mov edx, dword ptr [ecx + 0x38]"
],
[
1866440358,
3,
"sub esp, 0x20"
],
[
1866440361,
2,
"test edx, edx"
],
[
1866440363,
2,
"jne 0x6f3f9eb5"
],
[
1866440365,
2,
"xor eax, eax"
],
[
1866440367,
2,
"mov esp, ebp"
],
[
1866440369,
1,
"pop ebp"
],
[
1866440370,
3,
"ret 4"
],
[
1866440373,
3,
"mov eax, dword ptr [ecx + 0x34]"
],
[
1866440376,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866440379,
3,
"mov eax, dword ptr [ecx + 0x2c]"
],
[
1866440382,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1866440385,
3,
"lea eax, [ebp - 4]"
],
[
1866440388,
1,
"push eax"
],
[
1866440389,
3,
"lea eax, [ebp - 8]"
],
[
1866440392,
1,
"push eax"
],
[
1866440393,
3,
"push dword ptr [ecx + 0x44]"
],
[
1866440396,
3,
"push dword ptr [ecx + 0x40]"
],
[
1866440399,
3,
"push dword ptr [ecx + 0x3c]"
],
[
1866440402,
3,
"lea ecx, [ebp - 0x20]"
],
[
1866440405,
1,
"push edx"
],
[
1866440406,
5,
"call 0x6f6854e0"
],
[
1866440411,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1866440414,
5,
"movdqu xmm0, xmmword ptr [ebp - 0x20]"
],
[
1866440419,
4,
"movdqu xmmword ptr [eax], xmm0"
],
[
1866440423,
5,
"movq xmm0, qword ptr [ebp - 0x10]"
],
[
1866440428,
5,
"movq qword ptr [eax + 0x10], xmm0"
],
[
1866440433,
5,
"mov eax, 1"
],
[
1866440438,
2,
"mov esp, ebp"
],
[
1866440440,
1,
"pop ebp"
],
[
1866440441,
3,
"ret 4"
]
],
"out_calls": [
[
1866440406,
"0x6f6854e0"
]
],
"vt_calls": []
},
"0x6f3fa2f0": {
"start": 1866441456,
"end": 1866441509,
"bytes": 53,
"insns": 22,
"boundary": "ret+cc(11)",
"sha": "caf33b00d9013b697b98ac5450cdf9e2ff2f3e56c6323dccbdb55d84efe03a48",
"head8": "568b712485f67429",
"term": "ret",
"r626_join": true,
"seq": [
[
1866441456,
1,
"push esi"
],
[
1866441457,
3,
"mov esi, dword ptr [ecx + 0x24]"
],
[
1866441460,
2,
"test esi, esi"
],
[
1866441462,
2,
"je 0x6f3fa321"
],
[
1866441464,
3,
"mov edx, dword ptr [esi + 0x10]"
],
[
1866441467,
3,
"mov ecx, dword ptr [esi + 0xc]"
],
[
1866441470,
5,
"call 0x6f037350"
],
[
1866441475,
2,
"test eax, eax"
],
[
1866441477,
2,
"je 0x6f3fa321"
],
[
1866441479,
2,
"xor ecx, ecx"
],
[
1866441481,
7,
"cmp dword ptr [eax + 0xc], 0x2b61676c"
],
[
1866441488,
3,
"cmove ecx, eax"
],
[
1866441491,
2,
"test ecx, ecx"
],
[
1866441493,
2,
"je 0x6f3fa321"
],
[
1866441495,
4,
"cmp dword ptr [ecx + 0x20], 0"
],
[
1866441499,
2,
"jne 0x6f3fa321"
],
[
1866441501,
2,
"mov eax, esi"
],
[
1866441503,
1,
"pop esi"
],
[
1866441504,
1,
"ret"
],
[
1866441505,
2,
"xor eax, eax"
],
[
1866441507,
1,
"pop esi"
],
[
1866441508,
1,
"ret"
]
],
"out_calls": [
[
1866441470,
"0x6f037350"
]
],
"vt_calls": []
},
"0x6f3faab0": {
"start": 1866443440,
"end": 1866443541,
"bytes": 101,
"insns": 37,
"boundary": "ret+cc(11)",
"sha": "cdc53d4e961824c774fcfcc3ed6902f161193f5a1c036d3dd17ded83ea6ceb57",
"head8": "558bec81ec040100",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1866443440,
1,
"push ebp"
],
[
1866443441,
2,
"mov ebp, esp"
],
[
1866443443,
6,
"sub esp, 0x104"
],
[
1866443449,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866443454,
2,
"xor eax, ebp"
],
[
1866443456,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866443459,
1,
"push ebx"
],
[
1866443460,
1,
"push esi"
],
[
1866443461,
1,
"push edi"
],
[
1866443462,
2,
"mov edi, ecx"
],
[
1866443464,
2,
"mov ebx, edx"
],
[
1866443466,
2,
"xor edx, edx"
],
[
1866443468,
3,
"mov ecx, dword ptr [edi + 0x30]"
],
[
1866443471,
5,
"call 0x6f323090"
],
[
1866443476,
2,
"mov esi, eax"
],
[
1866443478,
2,
"mov ecx, edi"
],
[
1866443480,
5,
"push 0x100"
],
[
1866443485,
6,
"lea eax, [ebp - 0x104]"
],
[
1866443491,
1,
"push eax"
],
[
1866443492,
5,
"call 0x6f668dd0"
],
[
1866443497,
6,
"lea eax, [ebp - 0x104]"
],
[
1866443503,
1,
"push eax"
],
[
1866443504,
1,
"push esi"
],
[
1866443505,
5,
"push 0x6f9a9ce0"
],
[
1866443510,
3,
"push dword ptr [ebp + 8]"
],
[
1866443513,
1,
"push ebx"
],
[
1866443514,
5,
"call 0x6f1205d4"
],
[
1866443519,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866443522,
3,
"add esp, 0x14"
],
[
1866443525,
2,
"xor ecx, ebp"
],
[
1866443527,
1,
"pop edi"
],
[
1866443528,
1,
"pop esi"
],
[
1866443529,
1,
"pop ebx"
],
[
1866443530,
5,
"call 0x6f771125"
],
[
1866443535,
2,
"mov esp, ebp"
],
[
1866443537,
1,
"pop ebp"
],
[
1866443538,
3,
"ret 4"
]
],
"out_calls": [
[
1866443471,
"0x6f323090"
],
[
1866443492,
"0x6f668dd0"
],
[
1866443514,
"0x6f1205d4"
],
[
1866443530,
"0x6f771125"
]
],
"vt_calls": []
},
"0x6f3fab20": {
"start": 1866443552,
"end": 1866443653,
"bytes": 101,
"insns": 37,
"boundary": "ret+cc(11)",
"sha": "7a806b9d321673a7558d531e4ea8d4aaa7284613fa306a21839546bf24968de9",
"head8": "558bec81ec040100",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1866443552,
1,
"push ebp"
],
[
1866443553,
2,
"mov ebp, esp"
],
[
1866443555,
6,
"sub esp, 0x104"
],
[
1866443561,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866443566,
2,
"xor eax, ebp"
],
[
1866443568,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866443571,
1,
"push ebx"
],
[
1866443572,
1,
"push esi"
],
[
1866443573,
1,
"push edi"
],
[
1866443574,
2,
"mov edi, ecx"
],
[
1866443576,
2,
"mov ebx, edx"
],
[
1866443578,
2,
"xor edx, edx"
],
[
1866443580,
3,
"mov ecx, dword ptr [edi + 0x30]"
],
[
1866443583,
5,
"call 0x6f326080"
],
[
1866443588,
2,
"mov esi, eax"
],
[
1866443590,
2,
"mov ecx, edi"
],
[
1866443592,
5,
"push 0x100"
],
[
1866443597,
6,
"lea eax, [ebp - 0x104]"
],
[
1866443603,
1,
"push eax"
],
[
1866443604,
5,
"call 0x6f668dd0"
],
[
1866443609,
6,
"lea eax, [ebp - 0x104]"
],
[
1866443615,
1,
"push eax"
],
[
1866443616,
1,
"push esi"
],
[
1866443617,
5,
"push 0x6f9a9ce0"
],
[
1866443622,
3,
"push dword ptr [ebp + 8]"
],
[
1866443625,
1,
"push ebx"
],
[
1866443626,
5,
"call 0x6f1205d4"
],
[
1866443631,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866443634,
3,
"add esp, 0x14"
],
[
1866443637,
2,
"xor ecx, ebp"
],
[
1866443639,
1,
"pop edi"
],
[
1866443640,
1,
"pop esi"
],
[
1866443641,
1,
"pop ebx"
],
[
1866443642,
5,
"call 0x6f771125"
],
[
1866443647,
2,
"mov esp, ebp"
],
[
1866443649,
1,
"pop ebp"
],
[
1866443650,
3,
"ret 4"
]
],
"out_calls": [
[
1866443583,
"0x6f326080"
],
[
1866443604,
"0x6f668dd0"
],
[
1866443626,
"0x6f1205d4"
],
[
1866443642,
"0x6f771125"
]
],
"vt_calls": []
},
"0x6f3fab90": {
"start": 1866443664,
"end": 1866443767,
"bytes": 103,
"insns": 37,
"boundary": "ret+cc(9)",
"sha": "fe5cf77a9de6768fe07f126e1c7c1c320bf3e1968ab492a12a482346f9179ca7",
"head8": "558bec81ec040100",
"term": "ret 0xc",
"r626_join": true,
"seq": [
[
1866443664,
1,
"push ebp"
],
[
1866443665,
2,
"mov ebp, esp"
],
[
1866443667,
6,
"sub esp, 0x104"
],
[
1866443673,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866443678,
2,
"xor eax, ebp"
],
[
1866443680,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866443683,
1,
"push ebx"
],
[
1866443684,
3,
"mov ebx, dword ptr [ebp + 0xc]"
],
[
1866443687,
2,
"xor edx, edx"
],
[
1866443689,
1,
"push esi"
],
[
1866443690,
1,
"push edi"
],
[
1866443691,
3,
"mov edi, dword ptr [ebp + 8]"
],
[
1866443694,
3,
"mov ecx, dword ptr [edi + 0x30]"
],
[
1866443697,
5,
"call 0x6f326080"
],
[
1866443702,
2,
"mov esi, eax"
],
[
1866443704,
2,
"mov ecx, edi"
],
[
1866443706,
5,
"push 0x100"
],
[
1866443711,
6,
"lea eax, [ebp - 0x104]"
],
[
1866443717,
1,
"push eax"
],
[
1866443718,
5,
"call 0x6f668dd0"
],
[
1866443723,
6,
"lea eax, [ebp - 0x104]"
],
[
1866443729,
1,
"push eax"
],
[
1866443730,
1,
"push esi"
],
[
1866443731,
5,
"push 0x6f9a9ce0"
],
[
1866443736,
3,
"push dword ptr [ebp + 0x10]"
],
[
1866443739,
1,
"push ebx"
],
[
1866443740,
5,
"call 0x6f1205d4"
],
[
1866443745,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866443748,
3,
"add esp, 0x14"
],
[
1866443751,
2,
"xor ecx, ebp"
],
[
1866443753,
1,
"pop edi"
],
[
1866443754,
1,
"pop esi"
],
[
1866443755,
1,
"pop ebx"
],
[
1866443756,
5,
"call 0x6f771125"
],
[
1866443761,
2,
"mov esp, ebp"
],
[
1866443763,
1,
"pop ebp"
],
[
1866443764,
3,
"ret 0xc"
]
],
"out_calls": [
[
1866443697,
"0x6f326080"
],
[
1866443718,
"0x6f668dd0"
],
[
1866443740,
"0x6f1205d4"
],
[
1866443756,
"0x6f771125"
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
"r626_join": true,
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
"0x6f3fc4e0": {
"start": 1866450144,
"end": 1866450185,
"bytes": 41,
"insns": 16,
"boundary": "ret+cc(7)",
"sha": "200a5568f1ab3de2f1f4fb20bf064f838506636b40d189fe4b49d163324327fe",
"head8": "558bec8b4d0ce875",
"term": "ret 8",
"r626_join": true,
"seq": [
[
1866450144,
1,
"push ebp"
],
[
1866450145,
2,
"mov ebp, esp"
],
[
1866450147,
3,
"mov ecx, dword ptr [ebp + 0xc]"
],
[
1866450150,
5,
"call 0x6f662960"
],
[
1866450155,
2,
"test eax, eax"
],
[
1866450157,
2,
"je 0x6f3fc500"
],
[
1866450159,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866450162,
1,
"push eax"
],
[
1866450163,
5,
"call 0x6f248a60"
],
[
1866450168,
2,
"test eax, eax"
],
[
1866450170,
2,
"jne 0x6f3fc500"
],
[
1866450172,
1,
"pop ebp"
],
[
1866450173,
3,
"ret 8"
],
[
1866450176,
5,
"mov eax, 1"
],
[
1866450181,
1,
"pop ebp"
],
[
1866450182,
3,
"ret 8"
]
],
"out_calls": [
[
1866450150,
"0x6f662960"
],
[
1866450163,
"0x6f248a60"
]
],
"vt_calls": []
},
"0x6f400020": {
"start": 1866465312,
"end": 1866465615,
"bytes": 303,
"insns": 104,
"boundary": "ret+cc(1)",
"sha": "70f49ab6b1f06e859385bac0049d45f8cd4a36a84520698214a67b1895363eb0",
"head8": "558bec6aff68c087",
"term": "ret",
"r626_join": true,
"seq": [
[
1866465312,
1,
"push ebp"
],
[
1866465313,
2,
"mov ebp, esp"
],
[
1866465315,
2,
"push -1"
],
[
1866465317,
5,
"push 0x6f8e87c0"
],
[
1866465322,
6,
"mov eax, dword ptr fs:[0]"
],
[
1866465328,
1,
"push eax"
],
[
1866465329,
3,
"sub esp, 0x14"
],
[
1866465332,
1,
"push ebx"
],
[
1866465333,
1,
"push esi"
],
[
1866465334,
1,
"push edi"
],
[
1866465335,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866465340,
2,
"xor eax, ebp"
],
[
1866465342,
1,
"push eax"
],
[
1866465343,
3,
"lea eax, [ebp - 0xc]"
],
[
1866465346,
6,
"mov dword ptr fs:[0], eax"
],
[
1866465352,
3,
"mov dword ptr [ebp - 0x20], ecx"
],
[
1866465355,
7,
"cmp dword ptr [ecx + 0xc0], 0"
],
[
1866465362,
7,
"mov dword ptr [ebp - 0x18], 0"
],
[
1866465369,
6,
"jbe 0x6f400112"
],
[
1866465375,
6,
"lea eax, [ecx + 0xa4]"
],
[
1866465381,
6,
"lea ebx, [ecx + 0xc4]"
],
[
1866465387,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1866465390,
3,
"mov dword ptr [ebp - 0x14], ebx"
],
[
1866465393,
3,
"mov eax, dword ptr [ebx + 4]"
],
[
1866465396,
2,
"and eax, dword ptr [ebx]"
],
[
1866465398,
3,
"cmp eax, -1"
],
[
1866465401,
2,
"jne 0x6f40007f"
],
[
1866465403,
2,
"xor edi, edi"
],
[
1866465405,
2,
"jmp 0x6f400088"
],
[
1866465407,
2,
"mov ecx, ebx"
],
[
1866465409,
5,
"call 0x6f044150"
],
[
1866465414,
2,
"mov edi, eax"
],
[
1866465416,
2,
"xor esi, esi"
],
[
1866465418,
3,
"mov dword ptr [ebp - 0x1c], esi"
],
[
1866465421,
3,
"mov dword ptr [ebp - 4], esi"
],
[
1866465424,
2,
"test edi, edi"
],
[
1866465426,
2,
"je 0x6f4000ba"
],
[
1866465428,
5,
"call 0x6f667470"
],
[
1866465433,
2,
"mov edx, dword ptr [edi]"
],
[
1866465435,
2,
"mov ecx, edi"
],
[
1866465437,
2,
"mov ebx, eax"
],
[
1866465439,
3,
"call dword ptr [edx + 0x1c]"
],
[
1866465442,
2,
"mov edx, ebx"
],
[
1866465444,
2,
"mov ecx, eax"
],
[
1866465446,
5,
"call 0x6f02fbf0"
],
[
1866465451,
3,
"mov ebx, dword ptr [ebp - 0x14]"
],
[
1866465454,
2,
"test eax, eax"
],
[
1866465456,
2,
"je 0x6f4000ba"
],
[
1866465458,
3,
"inc dword ptr [edi + 4]"
],
[
1866465461,
2,
"mov esi, edi"
],
[
1866465463,
3,
"mov dword ptr [ebp - 0x1c], esi"
],
[
1866465466,
7,
"mov dword ptr [ebp - 4], 1"
],
[
1866465473,
2,
"test esi, esi"
],
[
1866465475,
2,
"jne 0x6f4000ce"
],
[
1866465477,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1866465484,
2,
"jmp 0x6f4000f2"
],
[
1866465486,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1866465489,
2,
"mov ecx, dword ptr [ecx]"
],
[
1866465491,
2,
"test ecx, ecx"
],
[
1866465493,
2,
"je 0x6f4000e0"
],
[
1866465495,
5,
"call 0x6f66ec30"
],
[
1866465500,
2,
"test eax, eax"
],
[
1866465502,
2,
"jne 0x6f400126"
],
[
1866465504,
3,
"dec dword ptr [esi + 4]"
],
[
1866465507,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1866465514,
2,
"jne 0x6f4000f2"
],
[
1866465516,
2,
"mov eax, dword ptr [esi]"
],
[
1866465518,
2,
"mov ecx, esi"
],
[
1866465520,
2,
"call dword ptr [eax]"
],
[
1866465522,
3,
"mov ecx, dword ptr [ebp - 0x18]"
],
[
1866465525,
3,
"add ebx, 0xc"
],
[
1866465528,
3,
"mov eax, dword ptr [ebp - 0x20]"
],
[
1866465531,
1,
"inc ecx"
],
[
1866465532,
4,
"add dword ptr [ebp - 0x10], 4"
],
[
1866465536,
3,
"mov dword ptr [ebp - 0x18], ecx"
],
[
1866465539,
3,
"mov dword ptr [ebp - 0x14], ebx"
],
[
1866465542,
6,
"cmp ecx, dword ptr [eax + 0xc0]"
],
[
1866465548,
6,
"jb 0x6f400071"
],
[
1866465554,
2,
"xor eax, eax"
],
[
1866465556,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1866465559,
7,
"mov dword ptr fs:[0], ecx"
],
[
1866465566,
1,
"pop ecx"
],
[
1866465567,
1,
"pop edi"
],
[
1866465568,
1,
"pop esi"
],
[
1866465569,
1,
"pop ebx"
],
[
1866465570,
2,
"mov esp, ebp"
],
[
1866465572,
1,
"pop ebp"
],
[
1866465573,
1,
"ret"
],
[
1866465574,
3,
"dec dword ptr [esi + 4]"
],
[
1866465577,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1866465584,
2,
"jne 0x6f400138"
],
[
1866465586,
2,
"mov eax, dword ptr [esi]"
],
[
1866465588,
2,
"mov ecx, esi"
],
[
1866465590,
2,
"call dword ptr [eax]"
],
[
1866465592,
5,
"mov eax, 1"
],
[
1866465597,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1866465600,
7,
"mov dword ptr fs:[0], ecx"
],
[
1866465607,
1,
"pop ecx"
],
[
1866465608,
1,
"pop edi"
],
[
1866465609,
1,
"pop esi"
],
[
1866465610,
1,
"pop ebx"
],
[
1866465611,
2,
"mov esp, ebp"
],
[
1866465613,
1,
"pop ebp"
],
[
1866465614,
1,
"ret"
]
],
"out_calls": [
[
1866465409,
"0x6f044150"
],
[
1866465428,
"0x6f667470"
],
[
1866465446,
"0x6f02fbf0"
],
[
1866465495,
"0x6f66ec30"
]
],
"vt_calls": [
[
1866465439,
"call dword ptr [edx + 0x1c]"
],
[
1866465520,
"call dword ptr [eax]"
],
[
1866465590,
"call dword ptr [eax]"
]
]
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
"r626_join": true,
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
"0x6f404da0": {
"start": 1866485152,
"end": 1866485341,
"bytes": 189,
"insns": 64,
"boundary": "ret+cc(3)",
"sha": "8c66bb73278ad64c7e53463d60e65ec7d27e2c71f01276a7f4ad03e09c40866a",
"head8": "558bec83ec14568b",
"term": "ret 0xc",
"r626_join": true,
"seq": [
[
1866485152,
1,
"push ebp"
],
[
1866485153,
2,
"mov ebp, esp"
],
[
1866485155,
3,
"sub esp, 0x14"
],
[
1866485158,
1,
"push esi"
],
[
1866485159,
2,
"mov esi, ecx"
],
[
1866485161,
7,
"mov dword ptr [ebp - 0x10], 0"
],
[
1866485168,
1,
"push edi"
],
[
1866485169,
3,
"mov edi, dword ptr [esi + 0x30]"
],
[
1866485172,
2,
"test edi, edi"
],
[
1866485174,
2,
"jne 0x6f404dbf"
],
[
1866485176,
5,
"call 0x6f038ae0"
],
[
1866485181,
2,
"mov edi, eax"
],
[
1866485183,
2,
"mov edx, dword ptr [esi]"
],
[
1866485185,
3,
"lea eax, [ebp - 4]"
],
[
1866485188,
1,
"push eax"
],
[
1866485189,
2,
"mov ecx, esi"
],
[
1866485191,
6,
"call dword ptr [edx + 0x374]"
],
[
1866485197,
4,
"cmp dword ptr [ebp + 0xc], 1"
],
[
1866485201,
2,
"jne 0x6f404e26"
],
[
1866485203,
3,
"lea eax, [ebp - 0xc]"
],
[
1866485206,
1,
"push eax"
],
[
1866485207,
6,
"lea ecx, [edi + 0xb8]"
],
[
1866485213,
5,
"call 0x6f03ae60"
],
[
1866485218,
5,
"movss xmm0, dword ptr [ebp - 0xc]"
],
[
1866485223,
4,
"comiss xmm0, dword ptr [ebp - 4]"
],
[
1866485227,
2,
"jbe 0x6f404e3b"
],
[
1866485229,
3,
"lea eax, [ebp - 4]"
],
[
1866485232,
1,
"push eax"
],
[
1866485233,
3,
"lea edx, [ebp - 0xc]"
],
[
1866485236,
3,
"lea ecx, [ebp - 8]"
],
[
1866485239,
5,
"call 0x6f0528b0"
],
[
1866485244,
5,
"movss xmm0, dword ptr [ebp - 8]"
],
[
1866485249,
3,
"lea edx, [ebp - 4]"
],
[
1866485252,
7,
"comiss xmm0, dword ptr [0x6fb593bc]"
],
[
1866485259,
3,
"mov eax, dword ptr [ebp - 8]"
],
[
1866485262,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866485265,
7,
"cmova eax, dword ptr [0x6fb593bc]"
],
[
1866485272,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1866485275,
3,
"lea eax, [ebp - 8]"
],
[
1866485278,
1,
"push eax"
],
[
1866485279,
5,
"call 0x6f0529d0"
],
[
1866485284,
2,
"jmp 0x6f404e36"
],
[
1866485286,
5,
"push 0x6fb593bc"
],
[
1866485291,
3,
"lea edx, [ebp - 4]"
],
[
1866485294,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866485297,
5,
"call 0x6f0528b0"
],
[
1866485302,
2,
"mov eax, dword ptr [eax]"
],
[
1866485304,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866485307,
2,
"push 0"
],
[
1866485309,
1,
"push esi"
],
[
1866485310,
3,
"push dword ptr [ebp + 0x10]"
],
[
1866485313,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1866485316,
3,
"lea eax, [ebp - 4]"
],
[
1866485319,
1,
"push eax"
],
[
1866485320,
3,
"push dword ptr [ebp + 0xc]"
],
[
1866485323,
2,
"mov ecx, edi"
],
[
1866485325,
1,
"push esi"
],
[
1866485326,
5,
"call 0x6f25e410"
],
[
1866485331,
1,
"pop edi"
],
[
1866485332,
2,
"mov eax, esi"
],
[
1866485334,
1,
"pop esi"
],
[
1866485335,
2,
"mov esp, ebp"
],
[
1866485337,
1,
"pop ebp"
],
[
1866485338,
3,
"ret 0xc"
]
],
"out_calls": [
[
1866485176,
"0x6f038ae0"
],
[
1866485213,
"0x6f03ae60"
],
[
1866485239,
"0x6f0528b0"
],
[
1866485279,
"0x6f0529d0"
],
[
1866485297,
"0x6f0528b0"
],
[
1866485326,
"0x6f25e410"
]
],
"vt_calls": [
[
1866485191,
"call dword ptr [edx + 0x374]"
]
]
},
"0x6f40c1c0": {
"start": 1866514880,
"end": 1866514962,
"bytes": 82,
"insns": 32,
"boundary": "ret+cc(12)",
"sha": "e8c8c850f47b883522ada116c0d6a6f3c4ef0ba5b893efbc48efc916e218b2cc",
"head8": "558bec83ec0856e8",
"term": "ret 8",
"r626_join": true,
"seq": [
[
1866514880,
1,
"push ebp"
],
[
1866514881,
2,
"mov ebp, esp"
],
[
1866514883,
3,
"sub esp, 8"
],
[
1866514886,
1,
"push esi"
],
[
1866514887,
5,
"call 0x6f038ae0"
],
[
1866514892,
3,
"mov edx, dword ptr [ebp + 0xc]"
],
[
1866514895,
2,
"mov esi, eax"
],
[
1866514897,
2,
"push 0"
],
[
1866514899,
2,
"push 0"
],
[
1866514901,
3,
"lea eax, [ebp - 4]"
],
[
1866514904,
3,
"mov ecx, dword ptr [edx + 0x14]"
],
[
1866514907,
1,
"push eax"
],
[
1866514908,
3,
"mov dword ptr [ebp - 4], ecx"
],
[
1866514911,
3,
"lea eax, [ebp - 8]"
],
[
1866514914,
3,
"mov ecx, dword ptr [edx + 0x10]"
],
[
1866514917,
1,
"push eax"
],
[
1866514918,
3,
"mov dword ptr [ebp - 8], ecx"
],
[
1866514921,
2,
"mov ecx, esi"
],
[
1866514923,
2,
"mov eax, dword ptr [esi]"
],
[
1866514925,
1,
"push edx"
],
[
1866514926,
2,
"push 0"
],
[
1866514928,
6,
"call dword ptr [eax + 0xec]"
],
[
1866514934,
2,
"mov edx, eax"
],
[
1866514936,
5,
"mov ecx, 0xd0002"
],
[
1866514941,
5,
"call 0x6f67e3a0"
],
[
1866514946,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866514949,
1,
"push eax"
],
[
1866514950,
5,
"call 0x6f675d60"
],
[
1866514955,
1,
"pop esi"
],
[
1866514956,
2,
"mov esp, ebp"
],
[
1866514958,
1,
"pop ebp"
],
[
1866514959,
3,
"ret 8"
]
],
"out_calls": [
[
1866514887,
"0x6f038ae0"
],
[
1866514941,
"0x6f67e3a0"
],
[
1866514950,
"0x6f675d60"
]
],
"vt_calls": [
[
1866514928,
"call dword ptr [eax + 0xec]"
]
]
},
"0x6f40c220": {
"start": 1866514976,
"end": 1866515033,
"bytes": 57,
"insns": 20,
"boundary": "ret+cc(7)",
"sha": "d868780a676ce4a8c1707318102d5c656192514c824fc8563d99f0842e79f2fc",
"head8": "558bece8b8c8c2ff",
"term": "ret 0xc",
"r626_join": true,
"seq": [
[
1866514976,
1,
"push ebp"
],
[
1866514977,
2,
"mov ebp, esp"
],
[
1866514979,
5,
"call 0x6f038ae0"
],
[
1866514984,
2,
"push 0"
],
[
1866514986,
2,
"push 0"
],
[
1866514988,
3,
"push dword ptr [ebp + 0x10]"
],
[
1866514991,
2,
"mov edx, dword ptr [eax]"
],
[
1866514993,
2,
"mov ecx, eax"
],
[
1866514995,
3,
"push dword ptr [ebp + 0xc]"
],
[
1866514998,
2,
"push 0"
],
[
1866515000,
2,
"push 0"
],
[
1866515002,
6,
"call dword ptr [edx + 0xec]"
],
[
1866515008,
2,
"mov edx, eax"
],
[
1866515010,
5,
"mov ecx, 0xd0002"
],
[
1866515015,
5,
"call 0x6f67e640"
],
[
1866515020,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866515023,
1,
"push eax"
],
[
1866515024,
5,
"call 0x6f675d60"
],
[
1866515029,
1,
"pop ebp"
],
[
1866515030,
3,
"ret 0xc"
]
],
"out_calls": [
[
1866514979,
"0x6f038ae0"
],
[
1866515015,
"0x6f67e640"
],
[
1866515024,
"0x6f675d60"
]
],
"vt_calls": [
[
1866515002,
"call dword ptr [edx + 0xec]"
]
]
},
"0x6f40c260": {
"start": 1866515040,
"end": 1866515153,
"bytes": 113,
"insns": 44,
"boundary": "ret+cc(12)",
"sha": "cc1cd5f46274403407a480f13aadd4125e896aa745a8047cf98d22d2917371cb",
"head8": "558bec83ec185657",
"term": "ret 8",
"r626_join": true,
"seq": [
[
1866515040,
1,
"push ebp"
],
[
1866515041,
2,
"mov ebp, esp"
],
[
1866515043,
3,
"sub esp, 0x18"
],
[
1866515046,
1,
"push esi"
],
[
1866515047,
1,
"push edi"
],
[
1866515048,
3,
"mov edi, dword ptr [ebp + 0xc]"
],
[
1866515051,
3,
"lea eax, [ebp - 0x18]"
],
[
1866515054,
1,
"push eax"
],
[
1866515055,
2,
"mov esi, ecx"
],
[
1866515057,
2,
"mov ecx, edi"
],
[
1866515059,
2,
"mov eax, dword ptr [edi]"
],
[
1866515061,
6,
"call dword ptr [eax + 0xb8]"
],
[
1866515067,
2,
"mov ecx, eax"
],
[
1866515069,
5,
"call 0x6f03b720"
],
[
1866515074,
3,
"mov eax, dword ptr [ebp - 0x18]"
],
[
1866515077,
2,
"mov ecx, esi"
],
[
1866515079,
3,
"mov dword ptr [ebp - 0xc], eax"
],
[
1866515082,
3,
"mov eax, dword ptr [ebp - 0x14]"
],
[
1866515085,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1866515088,
3,
"mov eax, dword ptr [ebp - 0x10]"
],
[
1866515091,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866515094,
5,
"call 0x6f038ae0"
],
[
1866515099,
2,
"push 0"
],
[
1866515101,
2,
"push 0"
],
[
1866515103,
3,
"lea ecx, [ebp - 8]"
],
[
1866515106,
2,
"mov edx, dword ptr [eax]"
],
[
1866515108,
1,
"push ecx"
],
[
1866515109,
3,
"lea ecx, [ebp - 0xc]"
],
[
1866515112,
1,
"push ecx"
],
[
1866515113,
1,
"push edi"
],
[
1866515114,
2,
"push 0"
],
[
1866515116,
2,
"mov ecx, eax"
],
[
1866515118,
6,
"call dword ptr [edx + 0xec]"
],
[
1866515124,
2,
"mov edx, eax"
],
[
1866515126,
5,
"mov ecx, 0xd0002"
],
[
1866515131,
5,
"call 0x6f67e640"
],
[
1866515136,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866515139,
1,
"push eax"
],
[
1866515140,
5,
"call 0x6f675d60"
],
[
1866515145,
1,
"pop edi"
],
[
1866515146,
1,
"pop esi"
],
[
1866515147,
2,
"mov esp, ebp"
],
[
1866515149,
1,
"pop ebp"
],
[
1866515150,
3,
"ret 8"
]
],
"out_calls": [
[
1866515069,
"0x6f03b720"
],
[
1866515094,
"0x6f038ae0"
],
[
1866515131,
"0x6f67e640"
],
[
1866515140,
"0x6f675d60"
]
],
"vt_calls": [
[
1866515061,
"call dword ptr [eax + 0xb8]"
],
[
1866515118,
"call dword ptr [edx + 0xec]"
]
]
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
"r626_join": true,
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
"r626_join": true,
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
"0x6f413110": {
"start": 1866543376,
"end": 1866543481,
"bytes": 105,
"insns": 40,
"boundary": "ret+cc(7)",
"sha": "a2328da5c01976367e428ee70652fa783fc94efc178f3855226769be23530b86",
"head8": "558bec837d080056",
"term": "ret 8",
"r626_join": true,
"seq": [
[
1866543376,
1,
"push ebp"
],
[
1866543377,
2,
"mov ebp, esp"
],
[
1866543379,
4,
"cmp dword ptr [ebp + 8], 0"
],
[
1866543383,
1,
"push esi"
],
[
1866543384,
2,
"mov esi, ecx"
],
[
1866543386,
2,
"jne 0x6f413174"
],
[
1866543388,
2,
"mov eax, dword ptr [esi]"
],
[
1866543390,
6,
"call dword ptr [eax + 0x324]"
],
[
1866543396,
2,
"test eax, eax"
],
[
1866543398,
2,
"je 0x6f413174"
],
[
1866543400,
3,
"mov eax, dword ptr [esi + 0x30]"
],
[
1866543403,
1,
"push edi"
],
[
1866543404,
6,
"mov edi, dword ptr [0x6fbe4238]"
],
[
1866543410,
2,
"test eax, eax"
],
[
1866543412,
2,
"jne 0x6f41313d"
],
[
1866543414,
2,
"mov ecx, esi"
],
[
1866543416,
5,
"call 0x6f038ae0"
],
[
1866543421,
4,
"movzx edx, word ptr [edi + 0x28]"
],
[
1866543425,
2,
"mov ecx, eax"
],
[
1866543427,
1,
"push edx"
],
[
1866543428,
2,
"mov edx, dword ptr [eax]"
],
[
1866543430,
3,
"call dword ptr [edx + 0x64]"
],
[
1866543433,
1,
"push eax"
],
[
1866543434,
2,
"mov ecx, edi"
],
[
1866543436,
5,
"call 0x6f1cce70"
],
[
1866543441,
1,
"pop edi"
],
[
1866543442,
2,
"test eax, eax"
],
[
1866543444,
2,
"je 0x6f413174"
],
[
1866543446,
2,
"mov eax, dword ptr [esi]"
],
[
1866543448,
2,
"mov ecx, esi"
],
[
1866543450,
2,
"push 0"
],
[
1866543452,
6,
"call dword ptr [eax + 0x290]"
],
[
1866543458,
1,
"push eax"
],
[
1866543459,
5,
"push 0x4000001"
],
[
1866543464,
5,
"push 0xd0008"
],
[
1866543469,
2,
"mov ecx, esi"
],
[
1866543471,
5,
"call 0x6f3d8320"
],
[
1866543476,
1,
"pop esi"
],
[
1866543477,
1,
"pop ebp"
],
[
1866543478,
3,
"ret 8"
]
],
"out_calls": [
[
1866543416,
"0x6f038ae0"
],
[
1866543436,
"0x6f1cce70"
],
[
1866543471,
"0x6f3d8320"
]
],
"vt_calls": [
[
1866543390,
"call dword ptr [eax + 0x324]"
],
[
1866543430,
"call dword ptr [edx + 0x64]"
],
[
1866543452,
"call dword ptr [eax + 0x290]"
]
]
},
"0x6f4152a0": {
"start": 1866551968,
"end": 1866552258,
"bytes": 290,
"insns": 87,
"boundary": "ret+cc(12)",
"sha": "4442b5d309eb654cbc0aa42e91ec3b98ec0a4e77452ed806206f1ce8db7a7ed5",
"head8": "558bec81ec9c0000",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1866551968,
1,
"push ebp"
],
[
1866551969,
2,
"mov ebp, esp"
],
[
1866551971,
6,
"sub esp, 0x9c"
],
[
1866551977,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866551982,
2,
"xor eax, ebp"
],
[
1866551984,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866551987,
1,
"push ebx"
],
[
1866551988,
2,
"mov ebx, ecx"
],
[
1866551990,
1,
"push esi"
],
[
1866551991,
3,
"mov eax, dword ptr [ebx + 0x34]"
],
[
1866551994,
6,
"mov dword ptr [ebp - 0x8c], eax"
],
[
1866552000,
3,
"mov eax, dword ptr [ebx + 0x30]"
],
[
1866552003,
2,
"test eax, eax"
],
[
1866552005,
2,
"jne 0x6f4152cc"
],
[
1866552007,
5,
"call 0x6f038ae0"
],
[
1866552012,
2,
"mov edx, dword ptr [eax]"
],
[
1866552014,
2,
"mov ecx, eax"
],
[
1866552016,
1,
"push edi"
],
[
1866552017,
6,
"call dword ptr [edx + 0xec]"
],
[
1866552023,
2,
"mov edx, dword ptr [ebx]"
],
[
1866552025,
2,
"mov ecx, ebx"
],
[
1866552027,
3,
"push dword ptr [ebp + 8]"
],
[
1866552030,
2,
"mov esi, eax"
],
[
1866552032,
6,
"call dword ptr [edx + 0x304]"
],
[
1866552038,
2,
"mov edx, esi"
],
[
1866552040,
2,
"mov edi, eax"
],
[
1866552042,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1866552045,
2,
"mov ecx, esi"
],
[
1866552047,
5,
"call 0x6f6ac3c0"
],
[
1866552052,
2,
"mov edx, eax"
],
[
1866552054,
6,
"mov dword ptr [ebp - 0x88], eax"
],
[
1866552060,
2,
"mov ecx, esi"
],
[
1866552062,
5,
"call 0x6f326fe0"
],
[
1866552067,
6,
"mov edx, dword ptr [ebp - 0x88]"
],
[
1866552073,
2,
"mov ecx, esi"
],
[
1866552075,
2,
"push 1"
],
[
1866552077,
6,
"mov dword ptr [ebp - 0x90], eax"
],
[
1866552083,
5,
"call 0x6f3270a0"
],
[
1866552088,
6,
"mov edx, dword ptr [ebp - 0x88]"
],
[
1866552094,
2,
"mov ecx, esi"
],
[
1866552096,
6,
"mov dword ptr [ebp - 0x94], eax"
],
[
1866552102,
5,
"call 0x6f326b60"
],
[
1866552107,
6,
"mov ecx, dword ptr [ebp - 0x8c]"
],
[
1866552113,
2,
"mov edx, esi"
],
[
1866552115,
1,
"push eax"
],
[
1866552116,
5,
"call 0x6f358750"
],
[
1866552121,
2,
"test edi, edi"
],
[
1866552123,
1,
"pop edi"
],
[
1866552124,
2,
"je 0x6f415373"
],
[
1866552126,
6,
"lea eax, [ebp - 0x9c]"
],
[
1866552132,
2,
"mov ecx, ebx"
],
[
1866552134,
1,
"push eax"
],
[
1866552135,
6,
"lea eax, [ebp - 0x88]"
],
[
1866552141,
1,
"push eax"
],
[
1866552142,
6,
"lea eax, [ebp - 0x98]"
],
[
1866552148,
1,
"push eax"
],
[
1866552149,
1,
"push esi"
],
[
1866552150,
5,
"call 0x6f3dc150"
],
[
1866552155,
2,
"push 0"
],
[
1866552157,
6,
"push dword ptr [ebp - 0x88]"
],
[
1866552163,
6,
"push dword ptr [ebp - 0x98]"
],
[
1866552169,
6,
"push dword ptr [ebp - 0x94]"
],
[
1866552175,
2,
"push 0"
],
[
1866552177,
2,
"jmp 0x6f41539d"
],
[
1866552179,
6,
"push dword ptr [ebp - 0x88]"
],
[
1866552185,
5,
"mov edx, 0x80"
],
[
1866552190,
6,
"lea ecx, [ebp - 0x84]"
],
[
1866552196,
1,
"push esi"
],
[
1866552197,
5,
"call 0x6f326dd0"
],
[
1866552202,
2,
"push 0"
],
[
1866552204,
2,
"push 0"
],
[
1866552206,
2,
"push 0"
],
[
1866552208,
6,
"push dword ptr [ebp - 0x94]"
],
[
1866552214,
6,
"lea eax, [ebp - 0x84]"
],
[
1866552220,
1,
"push eax"
],
[
1866552221,
6,
"push dword ptr [ebp - 0x90]"
],
[
1866552227,
6,
"mov ecx, dword ptr [ebp - 0x8c]"
],
[
1866552233,
2,
"mov edx, esi"
],
[
1866552235,
5,
"call 0x6f3587b0"
],
[
1866552240,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866552243,
1,
"pop esi"
],
[
1866552244,
2,
"xor ecx, ebp"
],
[
1866552246,
1,
"pop ebx"
],
[
1866552247,
5,
"call 0x6f771125"
],
[
1866552252,
2,
"mov esp, ebp"
],
[
1866552254,
1,
"pop ebp"
],
[
1866552255,
3,
"ret 4"
]
],
"out_calls": [
[
1866552007,
"0x6f038ae0"
],
[
1866552047,
"0x6f6ac3c0"
],
[
1866552062,
"0x6f326fe0"
],
[
1866552083,
"0x6f3270a0"
],
[
1866552102,
"0x6f326b60"
],
[
1866552116,
"0x6f358750"
],
[
1866552150,
"0x6f3dc150"
],
[
1866552197,
"0x6f326dd0"
],
[
1866552235,
"0x6f3587b0"
],
[
1866552247,
"0x6f771125"
]
],
"vt_calls": [
[
1866552017,
"call dword ptr [edx + 0xec]"
],
[
1866552032,
"call dword ptr [edx + 0x304]"
]
]
},
"0x6f415850": {
"start": 1866553424,
"end": 1866553759,
"bytes": 335,
"insns": 108,
"boundary": "ret+cc(1)",
"sha": "a271be20fcfdf969e6dbcafa21eb476560040d575fb93f0def378ab842d7cafb",
"head8": "558bec81ec940000",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1866553424,
1,
"push ebp"
],
[
1866553425,
2,
"mov ebp, esp"
],
[
1866553427,
6,
"sub esp, 0x94"
],
[
1866553433,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866553438,
2,
"xor eax, ebp"
],
[
1866553440,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866553443,
1,
"push ebx"
],
[
1866553444,
3,
"mov ebx, dword ptr [ebp + 8]"
],
[
1866553447,
1,
"push esi"
],
[
1866553448,
2,
"mov esi, ecx"
],
[
1866553450,
6,
"mov dword ptr [ebp - 0x90], esi"
],
[
1866553456,
6,
"cmp ebx, 0xd001e"
],
[
1866553462,
2,
"ja 0x6f4158a8"
],
[
1866553464,
6,
"cmp ebx, 0xd001a"
],
[
1866553470,
2,
"jae 0x6f415890"
],
[
1866553472,
6,
"cmp ebx, 0xd0007"
],
[
1866553478,
2,
"jb 0x6f4158b0"
],
[
1866553480,
6,
"cmp ebx, 0xd000a"
],
[
1866553486,
2,
"ja 0x6f4158b0"
],
[
1866553488,
1,
"push ebx"
],
[
1866553489,
5,
"call 0x6f412600"
],
[
1866553494,
1,
"pop esi"
],
[
1866553495,
1,
"pop ebx"
],
[
1866553496,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866553499,
2,
"xor ecx, ebp"
],
[
1866553501,
5,
"call 0x6f771125"
],
[
1866553506,
2,
"mov esp, ebp"
],
[
1866553508,
1,
"pop ebp"
],
[
1866553509,
3,
"ret 4"
],
[
1866553512,
6,
"cmp ebx, 0xd01f3"
],
[
1866553518,
2,
"je 0x6f415890"
],
[
1866553520,
1,
"push edi"
],
[
1866553521,
2,
"xor edx, edx"
],
[
1866553523,
2,
"mov ecx, ebx"
],
[
1866553525,
5,
"call 0x6f326fe0"
],
[
1866553530,
2,
"push 1"
],
[
1866553532,
2,
"xor edx, edx"
],
[
1866553534,
6,
"mov dword ptr [ebp - 0x88], eax"
],
[
1866553540,
2,
"mov ecx, ebx"
],
[
1866553542,
5,
"call 0x6f3270a0"
],
[
1866553547,
2,
"xor edx, edx"
],
[
1866553549,
6,
"mov dword ptr [ebp - 0x94], eax"
],
[
1866553555,
2,
"mov ecx, ebx"
],
[
1866553557,
5,
"call 0x6f326b60"
],
[
1866553562,
2,
"mov edx, dword ptr [esi]"
],
[
1866553564,
2,
"mov ecx, esi"
],
[
1866553566,
1,
"push ebx"
],
[
1866553567,
2,
"mov edi, eax"
],
[
1866553569,
6,
"call dword ptr [edx + 0x304]"
],
[
1866553575,
2,
"mov esi, eax"
],
[
1866553577,
2,
"mov edx, ebx"
],
[
1866553579,
6,
"mov eax, dword ptr [ebp - 0x90]"
],
[
1866553585,
1,
"push edi"
],
[
1866553586,
3,
"mov eax, dword ptr [eax + 0x34]"
],
[
1866553589,
2,
"mov ecx, eax"
],
[
1866553591,
6,
"mov dword ptr [ebp - 0x8c], eax"
],
[
1866553597,
5,
"call 0x6f358750"
],
[
1866553602,
1,
"pop edi"
],
[
1866553603,
2,
"test esi, esi"
],
[
1866553605,
2,
"je 0x6f415954"
],
[
1866553607,
6,
"mov ecx, dword ptr [ebp - 0x90]"
],
[
1866553613,
1,
"push ebx"
],
[
1866553614,
2,
"mov eax, dword ptr [ecx]"
],
[
1866553616,
6,
"call dword ptr [eax + 0x30c]"
],
[
1866553622,
1,
"push eax"
],
[
1866553623,
2,
"mov ecx, ebx"
],
[
1866553625,
5,
"call 0x6f671320"
],
[
1866553630,
1,
"push eax"
],
[
1866553631,
2,
"mov ecx, ebx"
],
[
1866553633,
5,
"call 0x6f669fc0"
],
[
1866553638,
6,
"mov ecx, dword ptr [ebp - 0x8c]"
],
[
1866553644,
2,
"mov edx, ebx"
],
[
1866553646,
1,
"push eax"
],
[
1866553647,
6,
"push dword ptr [ebp - 0x94]"
],
[
1866553653,
2,
"push 0"
],
[
1866553655,
6,
"push dword ptr [ebp - 0x88]"
],
[
1866553661,
5,
"call 0x6f3587b0"
],
[
1866553666,
1,
"pop esi"
],
[
1866553667,
1,
"pop ebx"
],
[
1866553668,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866553671,
2,
"xor ecx, ebp"
],
[
1866553673,
5,
"call 0x6f771125"
],
[
1866553678,
2,
"mov esp, ebp"
],
[
1866553680,
1,
"pop ebp"
],
[
1866553681,
3,
"ret 4"
],
[
1866553684,
2,
"push 0"
],
[
1866553686,
1,
"push ebx"
],
[
1866553687,
5,
"mov edx, 0x80"
],
[
1866553692,
6,
"lea ecx, [ebp - 0x84]"
],
[
1866553698,
5,
"call 0x6f326dd0"
],
[
1866553703,
6,
"mov ecx, dword ptr [ebp - 0x8c]"
],
[
1866553709,
6,
"lea eax, [ebp - 0x84]"
],
[
1866553715,
2,
"push 0"
],
[
1866553717,
2,
"push 0"
],
[
1866553719,
2,
"push 0"
],
[
1866553721,
6,
"push dword ptr [ebp - 0x94]"
],
[
1866553727,
2,
"mov edx, ebx"
],
[
1866553729,
1,
"push eax"
],
[
1866553730,
6,
"push dword ptr [ebp - 0x88]"
],
[
1866553736,
5,
"call 0x6f3587b0"
],
[
1866553741,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866553744,
1,
"pop esi"
],
[
1866553745,
2,
"xor ecx, ebp"
],
[
1866553747,
1,
"pop ebx"
],
[
1866553748,
5,
"call 0x6f771125"
],
[
1866553753,
2,
"mov esp, ebp"
],
[
1866553755,
1,
"pop ebp"
],
[
1866553756,
3,
"ret 4"
]
],
"out_calls": [
[
1866553489,
"0x6f412600"
],
[
1866553501,
"0x6f771125"
],
[
1866553525,
"0x6f326fe0"
],
[
1866553542,
"0x6f3270a0"
],
[
1866553557,
"0x6f326b60"
],
[
1866553597,
"0x6f358750"
],
[
1866553625,
"0x6f671320"
],
[
1866553633,
"0x6f669fc0"
],
[
1866553661,
"0x6f3587b0"
],
[
1866553673,
"0x6f771125"
],
[
1866553698,
"0x6f326dd0"
],
[
1866553736,
"0x6f3587b0"
],
[
1866553748,
"0x6f771125"
]
],
"vt_calls": [
[
1866553569,
"call dword ptr [edx + 0x304]"
],
[
1866553616,
"call dword ptr [eax + 0x30c]"
]
]
},
"0x6f4177c0": {
"start": 1866561472,
"end": 1866561751,
"bytes": 279,
"insns": 89,
"boundary": "ret+cc(9)",
"sha": "56710bed212abb3649418eca538938cacbc08ee56afabb0cb8645ffd1a3fd0da",
"head8": "558bec81ec9c0000",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1866561472,
1,
"push ebp"
],
[
1866561473,
2,
"mov ebp, esp"
],
[
1866561475,
6,
"sub esp, 0x9c"
],
[
1866561481,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866561486,
2,
"xor eax, ebp"
],
[
1866561488,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866561491,
1,
"push ebx"
],
[
1866561492,
3,
"mov ebx, dword ptr [ebp + 8]"
],
[
1866561495,
1,
"push esi"
],
[
1866561496,
1,
"push edi"
],
[
1866561497,
2,
"mov edi, ecx"
],
[
1866561499,
1,
"push ebx"
],
[
1866561500,
3,
"mov eax, dword ptr [edi + 0x34]"
],
[
1866561503,
6,
"mov dword ptr [ebp - 0x88], eax"
],
[
1866561509,
2,
"mov eax, dword ptr [edi]"
],
[
1866561511,
6,
"call dword ptr [eax + 0x304]"
],
[
1866561517,
2,
"xor edx, edx"
],
[
1866561519,
2,
"mov ecx, ebx"
],
[
1866561521,
2,
"mov esi, eax"
],
[
1866561523,
5,
"call 0x6f326fe0"
],
[
1866561528,
2,
"push 1"
],
[
1866561530,
2,
"xor edx, edx"
],
[
1866561532,
6,
"mov dword ptr [ebp - 0x90], eax"
],
[
1866561538,
2,
"mov ecx, ebx"
],
[
1866561540,
5,
"call 0x6f3270a0"
],
[
1866561545,
2,
"xor edx, edx"
],
[
1866561547,
6,
"mov dword ptr [ebp - 0x8c], eax"
],
[
1866561553,
2,
"mov ecx, ebx"
],
[
1866561555,
5,
"call 0x6f326b60"
],
[
1866561560,
6,
"mov ecx, dword ptr [ebp - 0x88]"
],
[
1866561566,
2,
"mov edx, ebx"
],
[
1866561568,
1,
"push eax"
],
[
1866561569,
5,
"call 0x6f358750"
],
[
1866561574,
2,
"test esi, esi"
],
[
1866561576,
2,
"je 0x6f417869"
],
[
1866561578,
6,
"lea eax, [ebp - 0x9c]"
],
[
1866561584,
2,
"mov ecx, edi"
],
[
1866561586,
1,
"push eax"
],
[
1866561587,
6,
"lea eax, [ebp - 0x94]"
],
[
1866561593,
1,
"push eax"
],
[
1866561594,
6,
"lea eax, [ebp - 0x98]"
],
[
1866561600,
1,
"push eax"
],
[
1866561601,
1,
"push ebx"
],
[
1866561602,
5,
"call 0x6f3dc150"
],
[
1866561607,
2,
"mov eax, dword ptr [edi]"
],
[
1866561609,
2,
"mov ecx, edi"
],
[
1866561611,
1,
"push ebx"
],
[
1866561612,
6,
"call dword ptr [eax + 0x30c]"
],
[
1866561618,
1,
"push eax"
],
[
1866561619,
6,
"push dword ptr [ebp - 0x94]"
],
[
1866561625,
6,
"push dword ptr [ebp - 0x98]"
],
[
1866561631,
6,
"push dword ptr [ebp - 0x8c]"
],
[
1866561637,
2,
"push 0"
],
[
1866561639,
2,
"jmp 0x6f4178b1"
],
[
1866561641,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1866561644,
2,
"test eax, eax"
],
[
1866561646,
2,
"jne 0x6f417877"
],
[
1866561648,
2,
"mov ecx, edi"
],
[
1866561650,
5,
"call 0x6f038ae0"
],
[
1866561655,
2,
"mov ecx, eax"
],
[
1866561657,
5,
"call 0x6f668890"
],
[
1866561662,
2,
"push 0xb"
],
[
1866561664,
5,
"push 0x4845524f"
],
[
1866561669,
2,
"mov ecx, eax"
],
[
1866561671,
5,
"call 0x6f2486d0"
],
[
1866561676,
1,
"push eax"
],
[
1866561677,
1,
"push ebx"
],
[
1866561678,
5,
"mov edx, 0x80"
],
[
1866561683,
6,
"lea ecx, [ebp - 0x84]"
],
[
1866561689,
5,
"call 0x6f326dd0"
],
[
1866561694,
2,
"push 0"
],
[
1866561696,
2,
"push 0"
],
[
1866561698,
2,
"push 0"
],
[
1866561700,
6,
"push dword ptr [ebp - 0x8c]"
],
[
1866561706,
6,
"lea eax, [ebp - 0x84]"
],
[
1866561712,
1,
"push eax"
],
[
1866561713,
6,
"push dword ptr [ebp - 0x90]"
],
[
1866561719,
6,
"mov ecx, dword ptr [ebp - 0x88]"
],
[
1866561725,
2,
"mov edx, ebx"
],
[
1866561727,
5,
"call 0x6f3587b0"
],
[
1866561732,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866561735,
1,
"pop edi"
],
[
1866561736,
1,
"pop esi"
],
[
1866561737,
2,
"xor ecx, ebp"
],
[
1866561739,
1,
"pop ebx"
],
[
1866561740,
5,
"call 0x6f771125"
],
[
1866561745,
2,
"mov esp, ebp"
],
[
1866561747,
1,
"pop ebp"
],
[
1866561748,
3,
"ret 4"
]
],
"out_calls": [
[
1866561523,
"0x6f326fe0"
],
[
1866561540,
"0x6f3270a0"
],
[
1866561555,
"0x6f326b60"
],
[
1866561569,
"0x6f358750"
],
[
1866561602,
"0x6f3dc150"
],
[
1866561650,
"0x6f038ae0"
],
[
1866561657,
"0x6f668890"
],
[
1866561671,
"0x6f2486d0"
],
[
1866561689,
"0x6f326dd0"
],
[
1866561727,
"0x6f3587b0"
],
[
1866561740,
"0x6f771125"
]
],
"vt_calls": [
[
1866561511,
"call dword ptr [eax + 0x304]"
],
[
1866561612,
"call dword ptr [eax + 0x30c]"
]
]
},
"0x6f46f290": {
"start": 1866920592,
"end": 1866920619,
"bytes": 27,
"insns": 10,
"boundary": "ret+cc(5)",
"sha": "318bada6b5020af400ce1c63b9bdd788d2bd25f0b79f8e1ac72bab07c1e48aec",
"head8": "558bec8b89ec0100",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1866920592,
1,
"push ebp"
],
[
1866920593,
2,
"mov ebp, esp"
],
[
1866920595,
6,
"mov ecx, dword ptr [ecx + 0x1ec]"
],
[
1866920601,
2,
"test ecx, ecx"
],
[
1866920603,
2,
"je 0x6f46f2a7"
],
[
1866920605,
2,
"push 1"
],
[
1866920607,
3,
"push dword ptr [ebp + 8]"
],
[
1866920610,
5,
"call 0x6f3e9fa0"
],
[
1866920615,
1,
"pop ebp"
],
[
1866920616,
3,
"ret 4"
]
],
"out_calls": [
[
1866920610,
"0x6f3e9fa0"
]
],
"vt_calls": []
},
"0x6f46f2d0": {
"start": 1866920656,
"end": 1866920683,
"bytes": 27,
"insns": 10,
"boundary": "ret+cc(5)",
"sha": "4db851a68a1c97e232fab6d84c7ada272c5fa773f7f2179d3800beb3fa052a22",
"head8": "558bec8b89e80100",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1866920656,
1,
"push ebp"
],
[
1866920657,
2,
"mov ebp, esp"
],
[
1866920659,
6,
"mov ecx, dword ptr [ecx + 0x1e8]"
],
[
1866920665,
2,
"test ecx, ecx"
],
[
1866920667,
2,
"je 0x6f46f2e7"
],
[
1866920669,
2,
"push 1"
],
[
1866920671,
3,
"push dword ptr [ebp + 8]"
],
[
1866920674,
5,
"call 0x6f3ee3c0"
],
[
1866920679,
1,
"pop ebp"
],
[
1866920680,
3,
"ret 4"
]
],
"out_calls": [
[
1866920674,
"0x6f3ee3c0"
]
],
"vt_calls": []
},
"0x6f471600": {
"start": 1866929664,
"end": 1866929717,
"bytes": 53,
"insns": 16,
"boundary": "ret+cc(11)",
"sha": "9bff08dd662283ae88819e005482f212b3252c98c446ced751ea4c7eded88b76",
"head8": "558becff895c0100",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1866929664,
1,
"push ebp"
],
[
1866929665,
2,
"mov ebp, esp"
],
[
1866929667,
6,
"dec dword ptr [ecx + 0x15c]"
],
[
1866929673,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1866929676,
2,
"test eax, eax"
],
[
1866929678,
2,
"je 0x6f471616"
],
[
1866929680,
6,
"dec dword ptr [ecx + 0x160]"
],
[
1866929686,
7,
"cmp dword ptr [ecx + 0x15c], 0"
],
[
1866929693,
2,
"je 0x6f47162c"
],
[
1866929695,
2,
"test eax, eax"
],
[
1866929697,
2,
"je 0x6f47162c"
],
[
1866929699,
7,
"cmp dword ptr [ecx + 0x160], 0"
],
[
1866929706,
2,
"jne 0x6f471631"
],
[
1866929708,
5,
"call 0x6f633980"
],
[
1866929713,
1,
"pop ebp"
],
[
1866929714,
3,
"ret 4"
]
],
"out_calls": [
[
1866929708,
"0x6f633980"
]
],
"vt_calls": []
},
"0x6f4f7ac0": {
"start": 1867479744,
"end": 1867479750,
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"sha": "a277e41176a37dd12e2575c5d66689549029f32f65d4c4d9a0e4afb8cba0bdb0",
"head8": "b873647341c3cccc",
"term": "ret",
"r626_join": true,
"seq": [
[
1867479744,
5,
"mov eax, 0x41736473"
],
[
1867479749,
1,
"ret"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f4f7b70": {
"start": 1867479920,
"end": 1867479926,
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"sha": "6c79cd90d0331e0c2d8766dc9e9a62a93ba573ee813a4cdd853e97b60b3415f9",
"head8": "b862707341c3cccc",
"term": "ret",
"r626_join": true,
"seq": [
[
1867479920,
5,
"mov eax, 0x41737062"
],
[
1867479925,
1,
"ret"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f512980": {
"start": 1867590016,
"end": 1867590057,
"bytes": 41,
"insns": 15,
"boundary": "ret+cc(7)",
"sha": "68fd58232d4bd207d26ea9b661962bed83558848a1bb004ad7628719a0fe6c21",
"head8": "558bec56ff75148b",
"term": "ret 0x14",
"r626_join": true,
"seq": [
[
1867590016,
1,
"push ebp"
],
[
1867590017,
2,
"mov ebp, esp"
],
[
1867590019,
1,
"push esi"
],
[
1867590020,
3,
"push dword ptr [ebp + 0x14]"
],
[
1867590023,
2,
"mov esi, ecx"
],
[
1867590025,
3,
"push dword ptr [ebp + 0x10]"
],
[
1867590028,
3,
"push dword ptr [ebp + 0xc]"
],
[
1867590031,
3,
"push dword ptr [ebp + 8]"
],
[
1867590034,
5,
"call 0x6f5128d0"
],
[
1867590039,
4,
"cmp dword ptr [ebp + 0x18], 0"
],
[
1867590043,
2,
"je 0x6f5129a4"
],
[
1867590045,
7,
"or dword ptr [esi + 0x20], 0x100"
],
[
1867590052,
1,
"pop esi"
],
[
1867590053,
1,
"pop ebp"
],
[
1867590054,
3,
"ret 0x14"
]
],
"out_calls": [
[
1867590034,
"0x6f5128d0"
]
],
"vt_calls": []
},
"0x6f52eef0": {
"start": 1867706096,
"end": 1867706178,
"bytes": 82,
"insns": 36,
"boundary": "ret+cc(12)",
"sha": "4ea1814b01c22577bddde8961fc41c995a2361ec06e3cc7ada0dc48355f525f9",
"head8": "558bec538b5d0c29",
"term": "ret 8",
"r626_join": true,
"seq": [
[
1867706096,
1,
"push ebp"
],
[
1867706097,
2,
"mov ebp, esp"
],
[
1867706099,
1,
"push ebx"
],
[
1867706100,
3,
"mov ebx, dword ptr [ebp + 0xc]"
],
[
1867706103,
6,
"sub dword ptr [ecx + 0xb8], ebx"
],
[
1867706109,
1,
"push edi"
],
[
1867706110,
3,
"mov edi, dword ptr [ecx + 0x6c]"
],
[
1867706113,
2,
"test edi, edi"
],
[
1867706115,
2,
"je 0x6f52ef3c"
],
[
1867706117,
1,
"push esi"
],
[
1867706118,
3,
"lea esi, [edi + 0xe]"
],
[
1867706121,
3,
"lea esi, [edi + esi*2]"
],
[
1867706124,
3,
"lea esi, [ecx + esi*4]"
],
[
1867706127,
1,
"nop"
],
[
1867706128,
3,
"mov eax, dword ptr [esi - 8]"
],
[
1867706131,
3,
"sub esi, 0xc"
],
[
1867706134,
1,
"dec edi"
],
[
1867706135,
2,
"and eax, dword ptr [esi]"
],
[
1867706137,
3,
"cmp eax, -1"
],
[
1867706140,
2,
"je 0x6f52ef37"
],
[
1867706142,
2,
"mov ecx, esi"
],
[
1867706144,
5,
"call 0x6f044150"
],
[
1867706149,
2,
"test eax, eax"
],
[
1867706151,
2,
"je 0x6f52ef37"
],
[
1867706153,
2,
"mov edx, dword ptr [eax]"
],
[
1867706155,
2,
"mov ecx, eax"
],
[
1867706157,
1,
"push ebx"
],
[
1867706158,
3,
"push dword ptr [ebp + 8]"
],
[
1867706161,
6,
"call dword ptr [edx + 0x1b0]"
],
[
1867706167,
2,
"test edi, edi"
],
[
1867706169,
2,
"jne 0x6f52ef10"
],
[
1867706171,
1,
"pop esi"
],
[
1867706172,
1,
"pop edi"
],
[
1867706173,
1,
"pop ebx"
],
[
1867706174,
1,
"pop ebp"
],
[
1867706175,
3,
"ret 8"
]
],
"out_calls": [
[
1867706144,
"0x6f044150"
]
],
"vt_calls": [
[
1867706161,
"call dword ptr [edx + 0x1b0]"
]
]
},
"0x6f53b860": {
"start": 1867757664,
"end": 1867757670,
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"sha": "af2c93485dc63fd7508099092a6ca3d22a3153fec2c18a8b23bfa03eb03e59c0",
"head8": "b8726f6d41c3cccc",
"term": "ret",
"r626_join": true,
"seq": [
[
1867757664,
5,
"mov eax, 0x416d6f72"
],
[
1867757669,
1,
"ret"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f54f080": {
"start": 1867837568,
"end": 1867837754,
"bytes": 186,
"insns": 66,
"boundary": "ret+cc(6)",
"sha": "164c54b611407e69b73103f97898d34667a08208917ebdf993be035d60bc1678",
"head8": "558bec6aff6800cb",
"term": "ret",
"r626_join": true,
"seq": [
[
1867837568,
1,
"push ebp"
],
[
1867837569,
2,
"mov ebp, esp"
],
[
1867837571,
2,
"push -1"
],
[
1867837573,
5,
"push 0x6f90cb00"
],
[
1867837578,
6,
"mov eax, dword ptr fs:[0]"
],
[
1867837584,
1,
"push eax"
],
[
1867837585,
3,
"sub esp, 0x34"
],
[
1867837588,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1867837593,
2,
"xor eax, ebp"
],
[
1867837595,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1867837598,
1,
"push ebx"
],
[
1867837599,
1,
"push esi"
],
[
1867837600,
1,
"push edi"
],
[
1867837601,
1,
"push eax"
],
[
1867837602,
3,
"lea eax, [ebp - 0xc]"
],
[
1867837605,
6,
"mov dword ptr fs:[0], eax"
],
[
1867837611,
2,
"xor esi, esi"
],
[
1867837613,
3,
"mov dword ptr [ebp - 0x40], esi"
],
[
1867837616,
7,
"mov dword ptr [ebp - 4], 1"
],
[
1867837623,
5,
"call 0x6f57b800"
],
[
1867837628,
2,
"mov ebx, eax"
],
[
1867837630,
2,
"mov ecx, eax"
],
[
1867837632,
5,
"call 0x6f0219f0"
],
[
1867837637,
2,
"mov edx, ebx"
],
[
1867837639,
3,
"lea ecx, [ebp - 0x3c]"
],
[
1867837642,
3,
"push dword ptr [eax + 0x70]"
],
[
1867837645,
5,
"call 0x6f038b20"
],
[
1867837650,
2,
"push 1"
],
[
1867837652,
3,
"lea edx, [esi + 1]"
],
[
1867837655,
7,
"mov dword ptr [ebp - 0x18], 0xffffffff"
],
[
1867837662,
3,
"lea ecx, [ebp - 0x3c]"
],
[
1867837665,
5,
"call 0x6f1012b0"
],
[
1867837670,
3,
"mov edi, dword ptr [eax + 0x54]"
],
[
1867837673,
2,
"test edi, edi"
],
[
1867837675,
2,
"je 0x6f54f106"
],
[
1867837677,
2,
"mov eax, dword ptr [edi]"
],
[
1867837679,
2,
"mov ecx, edi"
],
[
1867837681,
3,
"call dword ptr [eax + 0x1c]"
],
[
1867837684,
2,
"mov edx, ebx"
],
[
1867837686,
2,
"mov ecx, eax"
],
[
1867837688,
5,
"call 0x6f02fbf0"
],
[
1867837693,
2,
"test eax, eax"
],
[
1867837695,
2,
"je 0x6f54f106"
],
[
1867837697,
3,
"inc dword ptr [edi + 4]"
],
[
1867837700,
2,
"mov esi, edi"
],
[
1867837702,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1867837709,
2,
"test esi, esi"
],
[
1867837711,
2,
"je 0x6f54f11c"
],
[
1867837713,
3,
"dec dword ptr [esi + 4]"
],
[
1867837716,
2,
"jne 0x6f54f11c"
],
[
1867837718,
2,
"mov edx, dword ptr [esi]"
],
[
1867837720,
2,
"mov ecx, esi"
],
[
1867837722,
2,
"call dword ptr [edx]"
],
[
1867837724,
2,
"mov eax, esi"
],
[
1867837726,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1867837729,
7,
"mov dword ptr fs:[0], ecx"
],
[
1867837736,
1,
"pop ecx"
],
[
1867837737,
1,
"pop edi"
],
[
1867837738,
1,
"pop esi"
],
[
1867837739,
1,
"pop ebx"
],
[
1867837740,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1867837743,
2,
"xor ecx, ebp"
],
[
1867837745,
5,
"call 0x6f771125"
],
[
1867837750,
2,
"mov esp, ebp"
],
[
1867837752,
1,
"pop ebp"
],
[
1867837753,
1,
"ret"
]
],
"out_calls": [
[
1867837623,
"0x6f57b800"
],
[
1867837632,
"0x6f0219f0"
],
[
1867837645,
"0x6f038b20"
],
[
1867837665,
"0x6f1012b0"
],
[
1867837688,
"0x6f02fbf0"
],
[
1867837745,
"0x6f771125"
]
],
"vt_calls": [
[
1867837681,
"call dword ptr [eax + 0x1c]"
],
[
1867837722,
"call dword ptr [edx]"
]
]
},
"0x6f5903c0": {
"start": 1868104640,
"end": 1868104732,
"bytes": 92,
"insns": 29,
"boundary": "ret+cc(4)",
"sha": "f9f23def391f7f8f39cd5d1556bb2113f120ba8fd674f4461466810b49402f5a",
"head8": "558bec568bf18b4d",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1868104640,
1,
"push ebp"
],
[
1868104641,
2,
"mov ebp, esp"
],
[
1868104643,
1,
"push esi"
],
[
1868104644,
2,
"mov esi, ecx"
],
[
1868104646,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1868104649,
2,
"test ecx, ecx"
],
[
1868104651,
2,
"je 0x6f590403"
],
[
1868104653,
3,
"mov edx, dword ptr [ecx + 0x10]"
],
[
1868104656,
3,
"mov ecx, dword ptr [ecx + 0xc]"
],
[
1868104659,
5,
"call 0x6f037350"
],
[
1868104664,
2,
"test eax, eax"
],
[
1868104666,
2,
"je 0x6f590403"
],
[
1868104668,
2,
"xor ecx, ecx"
],
[
1868104670,
7,
"cmp dword ptr [eax + 0xc], 0x2b61676c"
],
[
1868104677,
3,
"cmove ecx, eax"
],
[
1868104680,
2,
"test ecx, ecx"
],
[
1868104682,
2,
"je 0x6f590403"
],
[
1868104684,
3,
"mov eax, dword ptr [ecx + 0x14]"
],
[
1868104687,
6,
"mov dword ptr [esi + 0x138], eax"
],
[
1868104693,
3,
"mov eax, dword ptr [ecx + 0x18]"
],
[
1868104696,
6,
"mov dword ptr [esi + 0x13c], eax"
],
[
1868104702,
1,
"pop esi"
],
[
1868104703,
1,
"pop ebp"
],
[
1868104704,
3,
"ret 4"
],
[
1868104707,
10,
"mov dword ptr [esi + 0x13c], 0xffffffff"
],
[
1868104717,
10,
"mov dword ptr [esi + 0x138], 0xffffffff"
],
[
1868104727,
1,
"pop esi"
],
[
1868104728,
1,
"pop ebp"
],
[
1868104729,
3,
"ret 4"
]
],
"out_calls": [
[
1868104659,
"0x6f037350"
]
],
"vt_calls": []
},
"0x6f5b3030": {
"start": 1868247088,
"end": 1868247283,
"bytes": 195,
"insns": 65,
"boundary": "ret+cc(12)",
"sha": "d344821630c2c27f37e38a1864ee9c723df53f41b61e17dec06173c3bc92c5ed",
"head8": "558bec83ec245356",
"term": "ret",
"r626_join": true,
"seq": [
[
1868247088,
1,
"push ebp"
],
[
1868247089,
2,
"mov ebp, esp"
],
[
1868247091,
3,
"sub esp, 0x24"
],
[
1868247094,
1,
"push ebx"
],
[
1868247095,
1,
"push esi"
],
[
1868247096,
2,
"push 1"
],
[
1868247098,
3,
"lea eax, [ebp - 0x18]"
],
[
1868247101,
2,
"mov ebx, ecx"
],
[
1868247103,
1,
"push eax"
],
[
1868247104,
5,
"call 0x6f3648f0"
],
[
1868247109,
4,
"test byte ptr [ebx + 0x20], 8"
],
[
1868247113,
6,
"lea esi, [ebx + 0x118]"
],
[
1868247119,
6,
"mov eax, dword ptr [ebx + 0x94]"
],
[
1868247125,
3,
"mov dword ptr [ebp - 0x24], eax"
],
[
1868247128,
6,
"mov eax, dword ptr [ebx + 0x98]"
],
[
1868247134,
3,
"mov dword ptr [ebp - 0x20], eax"
],
[
1868247137,
6,
"mov eax, dword ptr [ebx + 0x9c]"
],
[
1868247143,
3,
"mov dword ptr [ebp - 0x1c], eax"
],
[
1868247146,
6,
"mov eax, dword ptr [ebx + 0x138]"
],
[
1868247152,
3,
"mov dword ptr [ebp - 0xc], eax"
],
[
1868247155,
2,
"jne 0x6f5b307b"
],
[
1868247157,
6,
"lea esi, [ebx + 0x110]"
],
[
1868247163,
2,
"test eax, eax"
],
[
1868247165,
2,
"je 0x6f5b30ed"
],
[
1868247167,
6,
"mov eax, dword ptr [ebx + 0x148]"
],
[
1868247173,
6,
"lea ecx, [ebx + 0x13c]"
],
[
1868247179,
3,
"mov esi, dword ptr [esi + 4]"
],
[
1868247182,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1868247185,
3,
"mov eax, dword ptr [ecx + 4]"
],
[
1868247188,
2,
"and eax, dword ptr [ecx]"
],
[
1868247190,
1,
"push edi"
],
[
1868247191,
6,
"mov edi, dword ptr [ebx + 0x10c]"
],
[
1868247197,
3,
"cmp eax, -1"
],
[
1868247200,
2,
"jne 0x6f5b30ab"
],
[
1868247202,
7,
"mov dword ptr [ebp - 4], 0"
],
[
1868247209,
2,
"jmp 0x6f5b30b3"
],
[
1868247211,
5,
"call 0x6f044150"
],
[
1868247216,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1868247219,
2,
"mov edx, dword ptr [ebx]"
],
[
1868247221,
2,
"mov ecx, ebx"
],
[
1868247223,
6,
"call dword ptr [edx + 0xbc]"
],
[
1868247229,
2,
"push 0"
],
[
1868247231,
2,
"push 1"
],
[
1868247233,
1,
"push ebx"
],
[
1868247234,
5,
"push 0x6f5b2f90"
],
[
1868247239,
3,
"push dword ptr [ebp - 8]"
],
[
1868247242,
3,
"lea edx, [ebp - 0x20]"
],
[
1868247245,
3,
"mov dword ptr [ebp - 0x14], edi"
],
[
1868247248,
3,
"push dword ptr [ebp - 4]"
],
[
1868247251,
3,
"lea ecx, [ebp - 0x24]"
],
[
1868247254,
3,
"mov dword ptr [ebp - 0x10], esi"
],
[
1868247257,
3,
"push dword ptr [ebp - 0xc]"
],
[
1868247260,
2,
"push 0"
],
[
1868247262,
2,
"push 0"
],
[
1868247264,
1,
"push eax"
],
[
1868247265,
2,
"push 1"
],
[
1868247267,
3,
"lea eax, [ebp - 0x14]"
],
[
1868247270,
1,
"push eax"
],
[
1868247271,
5,
"call 0x6f6b19e0"
],
[
1868247276,
1,
"pop edi"
],
[
1868247277,
1,
"pop esi"
],
[
1868247278,
1,
"pop ebx"
],
[
1868247279,
2,
"mov esp, ebp"
],
[
1868247281,
1,
"pop ebp"
],
[
1868247282,
1,
"ret"
]
],
"out_calls": [
[
1868247104,
"0x6f3648f0"
],
[
1868247211,
"0x6f044150"
],
[
1868247271,
"0x6f6b19e0"
]
],
"vt_calls": [
[
1868247223,
"call dword ptr [edx + 0xbc]"
]
]
},
"0x6f5b3100": {
"start": 1868247296,
"end": 1868248911,
"bytes": 1615,
"insns": 393,
"boundary": "ret+cc(1)",
"sha": "fe1c469df673e80a0810ff43f540074be02f0d33a3e18114f5b0f0aa43862925",
"head8": "558bec81ec1c0100",
"term": "ret",
"r626_join": true,
"seq": [
[
1868247296,
1,
"push ebp"
],
[
1868247297,
2,
"mov ebp, esp"
],
[
1868247299,
6,
"sub esp, 0x11c"
],
[
1868247305,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1868247310,
2,
"xor eax, ebp"
],
[
1868247312,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1868247315,
1,
"push ebx"
],
[
1868247316,
1,
"push esi"
],
[
1868247317,
1,
"push edi"
],
[
1868247318,
2,
"mov edi, ecx"
],
[
1868247320,
2,
"push 1"
],
[
1868247322,
2,
"push 0"
],
[
1868247324,
2,
"push 9"
],
[
1868247326,
2,
"mov eax, dword ptr [edi]"
],
[
1868247328,
6,
"mov dword ptr [ebp - 0xac], edi"
],
[
1868247334,
6,
"mov eax, dword ptr [eax + 0x8c]"
],
[
1868247340,
2,
"call eax"
],
[
1868247342,
2,
"mov eax, dword ptr [edi]"
],
[
1868247344,
2,
"fstp st(0)"
],
[
1868247346,
2,
"push 1"
],
[
1868247348,
2,
"push 0"
],
[
1868247350,
2,
"push 4"
],
[
1868247352,
6,
"mov eax, dword ptr [eax + 0x90]"
],
[
1868247358,
2,
"mov ecx, edi"
],
[
1868247360,
2,
"call eax"
],
[
1868247362,
5,
"mov eax, dword ptr [0x6fb593d8]"
],
[
1868247367,
6,
"lea edx, [ebp - 0xa0]"
],
[
1868247373,
6,
"mov dword ptr [ebp - 0x9c], eax"
],
[
1868247379,
6,
"lea ecx, [ebp - 0xa8]"
],
[
1868247385,
6,
"mov eax, dword ptr [edi + 0xe8]"
],
[
1868247391,
2,
"fstp st(0)"
],
[
1868247393,
6,
"mov dword ptr [ebp - 0xa0], eax"
],
[
1868247399,
6,
"lea eax, [ebp - 0x9c]"
],
[
1868247405,
1,
"push eax"
],
[
1868247406,
5,
"call 0x6f0527e0"
],
[
1868247411,
6,
"mov ecx, dword ptr [edi + 0xcc]"
],
[
1868247417,
2,
"xor eax, eax"
],
[
1868247419,
5,
"mov ebx, 1"
],
[
1868247424,
2,
"test ecx, ecx"
],
[
1868247426,
2,
"jle 0x6f5b3199"
],
[
1868247428,
3,
"lea ebx, [ebx + eax*2]"
],
[
1868247431,
1,
"inc eax"
],
[
1868247432,
3,
"add ebx, 5"
],
[
1868247435,
2,
"cmp eax, ecx"
],
[
1868247437,
2,
"jl 0x6f5b3184"
],
[
1868247439,
5,
"mov eax, 0x20"
],
[
1868247444,
2,
"cmp ebx, eax"
],
[
1868247446,
3,
"cmovg ebx, eax"
],
[
1868247449,
2,
"xor ecx, ecx"
],
[
1868247451,
6,
"mov dword ptr [edi + 0x12c], ebx"
],
[
1868247457,
2,
"test ebx, ebx"
],
[
1868247459,
2,
"jle 0x6f5b3211"
],
[
1868247461,
3,
"cmp ebx, 8"
],
[
1868247464,
2,
"jb 0x6f5b3201"
],
[
1868247466,
8,
"movdqa xmm1, xmmword ptr [0x6f9641d0]"
],
[
1868247474,
2,
"mov eax, ebx"
],
[
1868247476,
5,
"and eax, 0x80000007"
],
[
1868247481,
2,
"jns 0x6f5b31c0"
],
[
1868247483,
1,
"dec eax"
],
[
1868247484,
3,
"or eax, 0xfffffff8"
],
[
1868247487,
1,
"inc eax"
],
[
1868247488,
2,
"mov esi, ebx"
],
[
1868247490,
3,
"lea edx, [ebp - 0x74]"
],
[
1868247493,
2,
"sub esi, eax"
],
[
1868247495,
2,
"jmp 0x6f5b31d0"
],
[
1868247497,
7,
"lea esp, [esp]"
],
[
1868247504,
4,
"movd xmm0, ecx"
],
[
1868247508,
3,
"lea eax, [ecx + 4]"
],
[
1868247511,
5,
"pshufd xmm0, xmm0, 0"
],
[
1868247516,
3,
"lea edx, [edx + 0x20]"
],
[
1868247519,
4,
"paddd xmm0, xmm1"
],
[
1868247523,
3,
"add ecx, 8"
],
[
1868247526,
5,
"movdqu xmmword ptr [edx - 0x30], xmm0"
],
[
1868247531,
4,
"movd xmm0, eax"
],
[
1868247535,
5,
"pshufd xmm0, xmm0, 0"
],
[
1868247540,
4,
"paddd xmm0, xmm1"
],
[
1868247544,
5,
"movdqu xmmword ptr [edx - 0x20], xmm0"
],
[
1868247549,
2,
"cmp ecx, esi"
],
[
1868247551,
2,
"jl 0x6f5b31d0"
],
[
1868247553,
2,
"cmp ecx, ebx"
],
[
1868247555,
2,
"jge 0x6f5b3211"
],
[
1868247557,
7,
"mov dword ptr [ebp + ecx*4 - 0x84], ecx"
],
[
1868247564,
1,
"inc ecx"
],
[
1868247565,
2,
"cmp ecx, ebx"
],
[
1868247567,
2,
"jl 0x6f5b3205"
],
[
1868247569,
6,
"push dword ptr [0x6fbc5fb0]"
],
[
1868247575,
2,
"mov edx, ebx"
],
[
1868247577,
6,
"lea ecx, [ebp - 0x84]"
],
[
1868247583,
5,
"call 0x6f1b3740"
],
[
1868247588,
2,
"test ebx, ebx"
],
[
1868247590,
2,
"jle 0x6f5b323e"
],
[
1868247592,
6,
"add edi, 0x148"
],
[
1868247598,
6,
"lea esi, [ebp - 0x84]"
],
[
1868247604,
2,
"mov ecx, ebx"
],
[
1868247606,
2,
"rep movsd dword ptr es:[edi], dword ptr [esi]"
],
[
1868247608,
6,
"mov edi, dword ptr [ebp - 0xac]"
],
[
1868247614,
6,
"mov eax, dword ptr [edi + 0x94]"
],
[
1868247620,
6,
"mov ecx, dword ptr [edi + 0x98]"
],
[
1868247626,
6,
"mov dword ptr [ebp - 0xbc], eax"
],
[
1868247632,
6,
"mov dword ptr [ebp - 0xb8], ecx"
],
[
1868247638,
2,
"test ebx, ebx"
],
[
1868247640,
6,
"je 0x6f5b330d"
],
[
1868247646,
6,
"lea eax, [ebp - 0xbc]"
],
[
1868247652,
5,
"mov edx, 0x2a"
],
[
1868247657,
1,
"push eax"
],
[
1868247658,
5,
"push 0x6fb593ec"
],
[
1868247663,
6,
"lea ecx, [ebp - 0x88]"
],
[
1868247669,
1,
"dec ebx"
],
[
1868247670,
5,
"call 0x6f675f70"
],
[
1868247675,
2,
"mov edx, eax"
],
[
1868247677,
6,
"lea ecx, [ebp - 0x8c]"
],
[
1868247683,
5,
"call 0x6f0528b0"
],
[
1868247688,
1,
"push eax"
],
[
1868247689,
6,
"lea edx, [ebp - 0xa8]"
],
[
1868247695,
6,
"lea ecx, [ebp - 0x94]"
],
[
1868247701,
5,
"call 0x6f0527e0"
],
[
1868247706,
2,
"mov edx, eax"
],
[
1868247708,
6,
"lea ecx, [ebp - 0xb0]"
],
[
1868247714,
5,
"call 0x6f0529d0"
],
[
1868247719,
7,
"lea ecx, [ebx*8 + 0x1cc]"
],
[
1868247726,
2,
"add ecx, edi"
],
[
1868247728,
2,
"push 1"
],
[
1868247730,
1,
"push eax"
],
[
1868247731,
2,
"mov edx, dword ptr [ecx]"
],
[
1868247733,
2,
"call dword ptr [edx]"
],
[
1868247735,
6,
"lea eax, [ebp - 0xb8]"
],
[
1868247741,
5,
"mov edx, 0x2a"
],
[
1868247746,
1,
"push eax"
],
[
1868247747,
5,
"push 0x6fb593ec"
],
[
1868247752,
6,
"lea ecx, [ebp - 0x88]"
],
[
1868247758,
5,
"call 0x6f675f70"
],
[
1868247763,
2,
"mov edx, eax"
],
[
1868247765,
6,
"lea ecx, [ebp - 0x8c]"
],
[
1868247771,
5,
"call 0x6f0528b0"
],
[
1868247776,
1,
"push eax"
],
[
1868247777,
6,
"lea edx, [ebp - 0xa8]"
],
[
1868247783,
6,
"lea ecx, [ebp - 0x94]"
],
[
1868247789,
5,
"call 0x6f0527e0"
],
[
1868247794,
2,
"mov edx, eax"
],
[
1868247796,
6,
"lea ecx, [ebp - 0xb0]"
],
[
1868247802,
5,
"call 0x6f0529d0"
],
[
1868247807,
3,
"lea ecx, [ebx + 0x5a]"
],
[
1868247810,
3,
"mov edx, dword ptr [edi + ecx*8]"
],
[
1868247813,
3,
"lea ecx, [edi + ecx*8]"
],
[
1868247816,
2,
"push 1"
],
[
1868247818,
1,
"push eax"
],
[
1868247819,
2,
"call dword ptr [edx]"
],
[
1868247821,
5,
"mov edx, 0x64"
],
[
1868247826,
5,
"push 0x6fbb8248"
],
[
1868247831,
3,
"lea ecx, [edx - 0x3a]"
],
[
1868247834,
5,
"call 0x6f675f30"
],
[
1868247839,
2,
"mov edx, eax"
],
[
1868247841,
6,
"lea ecx, [ebp - 0x88]"
],
[
1868247847,
5,
"call 0x6f053b90"
],
[
1868247852,
1,
"push eax"
],
[
1868247853,
5,
"mov edx, 0x6fb5945c"
],
[
1868247858,
6,
"lea ecx, [ebp - 0x8c]"
],
[
1868247864,
5,
"call 0x6f0527e0"
],
[
1868247869,
2,
"mov edx, eax"
],
[
1868247871,
6,
"lea ecx, [ebp - 0xc4]"
],
[
1868247877,
5,
"call 0x6f052af0"
],
[
1868247882,
2,
"xor esi, esi"
],
[
1868247884,
6,
"mov dword ptr [ebp - 0x9c], esi"
],
[
1868247890,
6,
"cmp dword ptr [edi + 0xcc], esi"
],
[
1868247896,
6,
"jle 0x6f5b368b"
],
[
1868247902,
10,
"mov dword ptr [ebp - 0xa4], 5"
],
[
1868247912,
5,
"mov ecx, 0x6fbb81d4"
],
[
1868247917,
3,
"lea ecx, [ecx]"
],
[
1868247920,
2,
"test ebx, ebx"
],
[
1868247922,
6,
"je 0x6f5b368b"
],
[
1868247928,
2,
"mov eax, esi"
],
[
1868247930,
5,
"and eax, 0x80000001"
],
[
1868247935,
2,
"jns 0x6f5b3386"
],
[
1868247937,
1,
"dec eax"
],
[
1868247938,
3,
"or eax, 0xfffffffe"
],
[
1868247941,
1,
"inc eax"
],
[
1868247942,
5,
"mov eax, 0x6fb59454"
],
[
1868247947,
6,
"lea edx, [ebp - 0xc4]"
],
[
1868247953,
3,
"cmovne eax, ecx"
],
[
1868247956,
6,
"lea ecx, [ebp - 0xec]"
],
[
1868247962,
1,
"push eax"
],
[
1868247963,
5,
"call 0x6f0529d0"
],
[
1868247968,
6,
"mov edx, dword ptr [ebp - 0xa4]"
],
[
1868247974,
6,
"lea ecx, [ebp - 0x10c]"
],
[
1868247980,
5,
"call 0x6f053b90"
],
[
1868247985,
1,
"push eax"
],
[
1868247986,
5,
"mov edx, 0x6fb5945c"
],
[
1868247991,
6,
"lea ecx, [ebp - 0xe4]"
],
[
1868247997,
5,
"call 0x6f052af0"
],
[
1868248002,
2,
"mov edx, esi"
],
[
1868248004,
6,
"lea ecx, [ebp - 0xf0]"
],
[
1868248010,
5,
"call 0x6f053b90"
],
[
1868248015,
6,
"lea edx, [ebp - 0x90]"
],
[
1868248021,
6,
"lea ecx, [ebp - 0xdc]"
],
[
1868248027,
2,
"mov eax, dword ptr [eax]"
],
[
1868248029,
6,
"mov dword ptr [ebp - 0x98], eax"
],
[
1868248035,
6,
"mov eax, dword ptr [edi + 0xf8]"
],
[
1868248041,
6,
"mov dword ptr [ebp - 0x90], eax"
],
[
1868248047,
6,
"lea eax, [ebp - 0x98]"
],
[
1868248053,
1,
"push eax"
],
[
1868248054,
5,
"call 0x6f0527e0"
],
[
1868248059,
6,
"mov eax, dword ptr [ebp - 0xa4]"
],
[
1868248065,
10,
"mov dword ptr [ebp - 0x98], 0"
],
[
1868248075,
2,
"test eax, eax"
],
[
1868248077,
6,
"jle 0x6f5b366a"
],
[
1868248083,
3,
"lea esi, [ebx + 0x5a]"
],
[
1868248086,
3,
"lea esi, [edi + esi*8]"
],
[
1868248089,
7,
"lea esp, [esp]"
],
[
1868248096,
2,
"test ebx, ebx"
],
[
1868248098,
6,
"je 0x6f5b3664"
],
[
1868248104,
5,
"mov edx, 0xa"
],
[
1868248109,
5,
"push 0x6fbb8248"
],
[
1868248114,
3,
"lea ecx, [edx + 0x20]"
],
[
1868248117,
5,
"call 0x6f675f30"
],
[
1868248122,
6,
"lea ecx, [ebp - 0x114]"
],
[
1868248128,
3,
"lea edx, [eax + 0x14]"
],
[
1868248131,
5,
"call 0x6f053b90"
],
[
1868248136,
2,
"mov edx, eax"
],
[
1868248138,
6,
"lea ecx, [ebp - 0x11c]"
],
[
1868248144,
5,
"call 0x6f052af0"
],
[
1868248149,
1,
"push eax"
],
[
1868248150,
5,
"mov edx, 0x6fb59404"
],
[
1868248155,
6,
"lea ecx, [ebp - 0xc8]"
],
[
1868248161,
5,
"call 0x6f0529d0"
],
[
1868248166,
5,
"mov eax, dword ptr [0x6fb593ec]"
],
[
1868248171,
6,
"lea edx, [ebp - 0xb4]"
],
[
1868248177,
6,
"mov dword ptr [ebp - 0x90], eax"
],
[
1868248183,
6,
"lea ecx, [ebp - 0xd8]"
],
[
1868248189,
6,
"mov eax, dword ptr [edi + 0xf8]"
],
[
1868248195,
6,
"mov dword ptr [ebp - 0xb4], eax"
],
[
1868248201,
6,
"lea eax, [ebp - 0x90]"
],
[
1868248207,
1,
"push eax"
],
[
1868248208,
5,
"call 0x6f0527e0"
],
[
1868248213,
5,
"mov eax, dword ptr [0x6fb593ec]"
],
[
1868248218,
6,
"lea edx, [ebp - 0x90]"
],
[
1868248224,
6,
"mov dword ptr [ebp - 0xb4], eax"
],
[
1868248230,
6,
"lea ecx, [ebp - 0xcc]"
],
[
1868248236,
6,
"mov eax, dword ptr [edi + 0xf8]"
],
[
1868248242,
6,
"mov dword ptr [ebp - 0x90], eax"
],
[
1868248248,
6,
"lea eax, [ebp - 0xb4]"
],
[
1868248254,
1,
"push eax"
],
[
1868248255,
5,
"call 0x6f0527e0"
],
[
1868248260,
6,
"lea eax, [ebp - 0xc8]"
],
[
1868248266,
1,
"push eax"
],
[
1868248267,
6,
"lea edx, [ebp - 0xcc]"
],
[
1868248273,
6,
"lea ecx, [ebp - 0xe0]"
],
[
1868248279,
5,
"call 0x6f0527e0"
],
[
1868248284,
6,
"lea eax, [ebp - 0xe0]"
],
[
1868248290,
1,
"push eax"
],
[
1868248291,
6,
"lea eax, [ebp - 0xdc]"
],
[
1868248297,
1,
"push eax"
],
[
1868248298,
6,
"lea edx, [ebp - 0xd8]"
],
[
1868248304,
6,
"lea ecx, [ebp - 0xf8]"
],
[
1868248310,
5,
"call 0x6f0529d0"
],
[
1868248315,
2,
"mov edx, eax"
],
[
1868248317,
6,
"lea ecx, [ebp - 0xa0]"
],
[
1868248323,
5,
"call 0x6f0529d0"
],
[
1868248328,
6,
"mov edx, dword ptr [ebp - 0x98]"
],
[
1868248334,
6,
"lea ecx, [ebp - 0x118]"
],
[
1868248340,
5,
"call 0x6f053b90"
],
[
1868248345,
1,
"push eax"
],
[
1868248346,
6,
"lea edx, [ebp - 0xe4]"
],
[
1868248352,
6,
"lea ecx, [ebp - 0x100]"
],
[
1868248358,
5,
"call 0x6f0527e0"
],
[
1868248363,
1,
"push eax"
],
[
1868248364,
6,
"lea edx, [ebp - 0xec]"
],
[
1868248370,
6,
"lea ecx, [ebp - 0xac]"
],
[
1868248376,
5,
"call 0x6f0529d0"
],
[
1868248381,
6,
"lea edx, [ebp - 0xac]"
],
[
1868248387,
6,
"lea ecx, [ebp - 0xe8]"
],
[
1868248393,
5,
"call 0x6f0535a0"
],
[
1868248398,
6,
"lea eax, [ebp - 0xe8]"
],
[
1868248404,
1,
"push eax"
],
[
1868248405,
6,
"lea edx, [ebp - 0xa0]"
],
[
1868248411,
6,
"lea ecx, [ebp - 0x94]"
],
[
1868248417,
5,
"call 0x6f0527e0"
],
[
1868248422,
6,
"lea edx, [ebp - 0xac]"
],
[
1868248428,
6,
"lea ecx, [ebp - 0xd0]"
],
[
1868248434,
5,
"call 0x6f054090"
],
[
1868248439,
6,
"lea eax, [ebp - 0xd0]"
],
[
1868248445,
1,
"push eax"
],
[
1868248446,
6,
"lea edx, [ebp - 0xa0]"
],
[
1868248452,
6,
"lea ecx, [ebp - 0x88]"
],
[
1868248458,
5,
"call 0x6f0527e0"
],
[
1868248463,
5,
"mov edx, 0x2a"
],
[
1868248468,
6,
"lea ecx, [ebp - 0x110]"
],
[
1868248474,
5,
"call 0x6f675f70"
],
[
1868248479,
1,
"push eax"
],
[
1868248480,
6,
"lea edx, [ebp - 0xa8]"
],
[
1868248486,
6,
"lea ecx, [ebp - 0xb0]"
],
[
1868248492,
5,
"call 0x6f0527e0"
],
[
1868248497,
5,
"mov edx, 0x2a"
],
[
1868248502,
6,
"lea ecx, [ebp - 0x108]"
],
[
1868248508,
5,
"call 0x6f675f70"
],
[
1868248513,
1,
"push eax"
],
[
1868248514,
6,
"lea edx, [ebp - 0xa8]"
],
[
1868248520,
6,
"lea ecx, [ebp - 0x8c]"
],
[
1868248526,
5,
"call 0x6f0527e0"
],
[
1868248531,
6,
"lea eax, [ebp - 0xbc]"
],
[
1868248537,
1,
"dec ebx"
],
[
1868248538,
1,
"push eax"
],
[
1868248539,
6,
"lea eax, [ebp - 0xb0]"
],
[
1868248545,
3,
"sub esi, 8"
],
[
1868248548,
1,
"push eax"
],
[
1868248549,
6,
"lea edx, [ebp - 0x94]"
],
[
1868248555,
6,
"lea ecx, [ebp - 0xf4]"
],
[
1868248561,
5,
"call 0x6f0529d0"
],
[
1868248566,
2,
"mov edx, eax"
],
[
1868248568,
6,
"lea ecx, [ebp - 0xfc]"
],
[
1868248574,
5,
"call 0x6f0529d0"
],
[
1868248579,
6,
"mov edx, dword ptr [esi - 0x104]"
],
[
1868248585,
6,
"lea ecx, [esi - 0x104]"
],
[
1868248591,
2,
"push 1"
],
[
1868248593,
1,
"push eax"
],
[
1868248594,
2,
"call dword ptr [edx]"
],
[
1868248596,
6,
"lea eax, [ebp - 0xb8]"
],
[
1868248602,
1,
"push eax"
],
[
1868248603,
6,
"lea eax, [ebp - 0x8c]"
],
[
1868248609,
1,
"push eax"
],
[
1868248610,
6,
"lea edx, [ebp - 0x88]"
],
[
1868248616,
6,
"lea ecx, [ebp - 0x104]"
],
[
1868248622,
5,
"call 0x6f0529d0"
],
[
1868248627,
2,
"mov edx, eax"
],
[
1868248629,
6,
"lea ecx, [ebp - 0xc0]"
],
[
1868248635,
5,
"call 0x6f0529d0"
],
[
1868248640,
2,
"mov edx, dword ptr [esi]"
],
[
1868248642,
2,
"mov ecx, esi"
],
[
1868248644,
2,
"push 1"
],
[
1868248646,
1,
"push eax"
],
[
1868248647,
2,
"call dword ptr [edx]"
],
[
1868248649,
6,
"mov ecx, dword ptr [ebp - 0x98]"
],
[
1868248655,
6,
"mov eax, dword ptr [ebp - 0xa4]"
],
[
1868248661,
1,
"inc ecx"
],
[
1868248662,
6,
"mov dword ptr [ebp - 0x98], ecx"
],
[
1868248668,
2,
"cmp ecx, eax"
],
[
1868248670,
6,
"jl 0x6f5b3420"
],
[
1868248676,
6,
"mov esi, dword ptr [ebp - 0x9c]"
],
[
1868248682,
1,
"inc esi"
],
[
1868248683,
3,
"add eax, 2"
],
[
1868248686,
5,
"mov ecx, 0x6fbb81d4"
],
[
1868248691,
6,
"mov dword ptr [ebp - 0x9c], esi"
],
[
1868248697,
6,
"mov dword ptr [ebp - 0xa4], eax"
],
[
1868248703,
6,
"cmp esi, dword ptr [edi + 0xcc]"
],
[
1868248709,
6,
"jl 0x6f5b3370"
],
[
1868248715,
7,
"test byte ptr [edi + 0x3f4], 2"
],
[
1868248722,
2,
"jne 0x6f5b36bc"
],
[
1868248724,
6,
"mov eax, dword ptr [edi + 0xd8]"
],
[
1868248730,
6,
"lea ecx, [edi + 0x3e4]"
],
[
1868248736,
2,
"push 0"
],
[
1868248738,
2,
"push 1"
],
[
1868248740,
1,
"push edi"
],
[
1868248741,
6,
"mov dword ptr [ebp - 0x88], eax"
],
[
1868248747,
6,
"lea eax, [ebp - 0x88]"
],
[
1868248753,
5,
"push 0xd01c3"
],
[
1868248758,
1,
"push eax"
],
[
1868248759,
5,
"call 0x6f043700"
],
[
1868248764,
5,
"mov eax, dword ptr [0x6fb593ec]"
],
[
1868248769,
6,
"lea edx, [ebp - 0x8c]"
],
[
1868248775,
6,
"mov esi, dword ptr [edi + 0x12c]"
],
[
1868248781,
6,
"lea ecx, [ebp - 0x94]"
],
[
1868248787,
6,
"mov dword ptr [ebp - 0x88], eax"
],
[
1868248793,
6,
"mov eax, dword ptr [edi + 0xd8]"
],
[
1868248799,
6,
"mov dword ptr [ebp - 0x8c], eax"
],
[
1868248805,
6,
"lea eax, [ebp - 0x88]"
],
[
1868248811,
1,
"push eax"
],
[
1868248812,
5,
"call 0x6f0527e0"
],
[
1868248817,
2,
"mov edx, esi"
],
[
1868248819,
6,
"lea ecx, [ebp - 0xc0]"
],
[
1868248825,
5,
"call 0x6f053b90"
],
[
1868248830,
1,
"push eax"
],
[
1868248831,
6,
"lea edx, [ebp - 0x94]"
],
[
1868248837,
6,
"lea ecx, [ebp - 0xd4]"
],
[
1868248843,
5,
"call 0x6f052af0"
],
[
1868248848,
5,
"push 0x6fb5939c"
],
[
1868248853,
6,
"lea edx, [ebp - 0xd4]"
],
[
1868248859,
6,
"lea ecx, [ebp - 0xc0]"
],
[
1868248865,
5,
"call 0x6f0528b0"
],
[
1868248870,
6,
"mov edx, dword ptr [edi + 0x130]"
],
[
1868248876,
6,
"lea ecx, [edi + 0x130]"
],
[
1868248882,
2,
"push 1"
],
[
1868248884,
1,
"push eax"
],
[
1868248885,
2,
"call dword ptr [edx]"
],
[
1868248887,
2,
"mov ecx, edi"
],
[
1868248889,
5,
"call 0x6f5bb1f0"
],
[
1868248894,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1868248897,
1,
"pop edi"
],
[
1868248898,
1,
"pop esi"
],
[
1868248899,
2,
"xor ecx, ebp"
],
[
1868248901,
1,
"pop ebx"
],
[
1868248902,
5,
"call 0x6f771125"
],
[
1868248907,
2,
"mov esp, ebp"
],
[
1868248909,
1,
"pop ebp"
],
[
1868248910,
1,
"ret"
]
],
"out_calls": [
[
1868247406,
"0x6f0527e0"
],
[
1868247583,
"0x6f1b3740"
],
[
1868247670,
"0x6f675f70"
],
[
1868247683,
"0x6f0528b0"
],
[
1868247701,
"0x6f0527e0"
],
[
1868247714,
"0x6f0529d0"
],
[
1868247758,
"0x6f675f70"
],
[
1868247771,
"0x6f0528b0"
],
[
1868247789,
"0x6f0527e0"
],
[
1868247802,
"0x6f0529d0"
],
[
1868247834,
"0x6f675f30"
],
[
1868247847,
"0x6f053b90"
],
[
1868247864,
"0x6f0527e0"
],
[
1868247877,
"0x6f052af0"
],
[
1868247963,
"0x6f0529d0"
],
[
1868247980,
"0x6f053b90"
],
[
1868247997,
"0x6f052af0"
],
[
1868248010,
"0x6f053b90"
],
[
1868248054,
"0x6f0527e0"
],
[
1868248117,
"0x6f675f30"
],
[
1868248131,
"0x6f053b90"
],
[
1868248144,
"0x6f052af0"
],
[
1868248161,
"0x6f0529d0"
],
[
1868248208,
"0x6f0527e0"
],
[
1868248255,
"0x6f0527e0"
],
[
1868248279,
"0x6f0527e0"
],
[
1868248310,
"0x6f0529d0"
],
[
1868248323,
"0x6f0529d0"
],
[
1868248340,
"0x6f053b90"
],
[
1868248358,
"0x6f0527e0"
],
[
1868248376,
"0x6f0529d0"
],
[
1868248393,
"0x6f0535a0"
],
[
1868248417,
"0x6f0527e0"
],
[
1868248434,
"0x6f054090"
],
[
1868248458,
"0x6f0527e0"
],
[
1868248474,
"0x6f675f70"
],
[
1868248492,
"0x6f0527e0"
],
[
1868248508,
"0x6f675f70"
],
[
1868248526,
"0x6f0527e0"
],
[
1868248561,
"0x6f0529d0"
],
[
1868248574,
"0x6f0529d0"
],
[
1868248622,
"0x6f0529d0"
],
[
1868248635,
"0x6f0529d0"
],
[
1868248759,
"0x6f043700"
],
[
1868248812,
"0x6f0527e0"
],
[
1868248825,
"0x6f053b90"
],
[
1868248843,
"0x6f052af0"
],
[
1868248865,
"0x6f0528b0"
],
[
1868248889,
"0x6f5bb1f0"
],
[
1868248902,
"0x6f771125"
]
],
"vt_calls": [
[
1868247340,
"call eax"
],
[
1868247360,
"call eax"
],
[
1868247733,
"call dword ptr [edx]"
],
[
1868247819,
"call dword ptr [edx]"
],
[
1868248594,
"call dword ptr [edx]"
],
[
1868248647,
"call dword ptr [edx]"
],
[
1868248885,
"call dword ptr [edx]"
]
]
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
"r626_join": true,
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
"0x6f5bb8f0": {
"start": 1868282096,
"end": 1868282108,
"bytes": 12,
"insns": 4,
"boundary": "ret+cc(4)",
"sha": "c9022407ceec45b20f6b674d8def82851ce0deffe5dca604a191fe232c570dc7",
"head8": "5268a0c45b6fe835",
"term": "ret",
"r626_join": true,
"seq": [
[
1868282096,
1,
"push edx"
],
[
1868282097,
5,
"push 0x6f5bc4a0"
],
[
1868282102,
5,
"call 0x6f46f330"
],
[
1868282107,
1,
"ret"
]
],
"out_calls": [
[
1868282102,
"0x6f46f330"
]
],
"vt_calls": []
},
"0x6f5d7740": {
"start": 1868396352,
"end": 1868396398,
"bytes": 46,
"insns": 15,
"boundary": "ret+cc(2)",
"sha": "a8acf8f3f43ee0b0a14b62af07f95bd056fde589ac38aaa8ba5764e3179c4db5",
"head8": "568bf18b86400100",
"term": "ret",
"r626_join": true,
"seq": [
[
1868396352,
1,
"push esi"
],
[
1868396353,
2,
"mov esi, ecx"
],
[
1868396355,
6,
"mov eax, dword ptr [esi + 0x140]"
],
[
1868396361,
6,
"lea ecx, [esi + 0x13c]"
],
[
1868396367,
2,
"and eax, dword ptr [ecx]"
],
[
1868396369,
3,
"cmp eax, -1"
],
[
1868396372,
2,
"je 0x6f5d776c"
],
[
1868396374,
5,
"call 0x6f044150"
],
[
1868396379,
2,
"test eax, eax"
],
[
1868396381,
2,
"je 0x6f5d776c"
],
[
1868396383,
6,
"push dword ptr [esi + 0x14c]"
],
[
1868396389,
2,
"mov ecx, eax"
],
[
1868396391,
5,
"call 0x6f673ae0"
],
[
1868396396,
1,
"pop esi"
],
[
1868396397,
1,
"ret"
]
],
"out_calls": [
[
1868396374,
"0x6f044150"
],
[
1868396391,
"0x6f673ae0"
]
],
"vt_calls": []
},
"0x6f5dac40": {
"start": 1868409920,
"end": 1868410639,
"bytes": 719,
"insns": 221,
"boundary": "ret+cc(1)",
"sha": "ec8bf2054af94c32f4993047bb997609f445a5a131956bb756ce9b363740b811",
"head8": "558bec83ec7833d2",
"term": "ret",
"r626_join": true,
"seq": [
[
1868409920,
1,
"push ebp"
],
[
1868409921,
2,
"mov ebp, esp"
],
[
1868409923,
3,
"sub esp, 0x78"
],
[
1868409926,
2,
"xor edx, edx"
],
[
1868409928,
1,
"push ebx"
],
[
1868409929,
1,
"push esi"
],
[
1868409930,
2,
"mov esi, ecx"
],
[
1868409932,
6,
"mov ecx, dword ptr [esi + 0x104]"
],
[
1868409938,
5,
"call 0x6f323c60"
],
[
1868409943,
2,
"mov ebx, eax"
],
[
1868409945,
2,
"test ebx, ebx"
],
[
1868409947,
6,
"je 0x6f5daf09"
],
[
1868409953,
2,
"mov edx, dword ptr [esi]"
],
[
1868409955,
3,
"lea eax, [ebp - 0x78]"
],
[
1868409958,
1,
"push edi"
],
[
1868409959,
1,
"push eax"
],
[
1868409960,
2,
"mov ecx, esi"
],
[
1868409962,
6,
"call dword ptr [edx + 0xb0]"
],
[
1868409968,
2,
"mov ecx, eax"
],
[
1868409970,
5,
"call 0x6f03b720"
],
[
1868409975,
3,
"mov eax, dword ptr [ebp - 0x78]"
],
[
1868409978,
3,
"lea edx, [ebp - 8]"
],
[
1868409981,
3,
"mov dword ptr [ebp - 0x6c], eax"
],
[
1868409984,
3,
"lea ecx, [ebp - 0x14]"
],
[
1868409987,
3,
"mov eax, dword ptr [ebp - 0x74]"
],
[
1868409990,
3,
"mov dword ptr [ebp - 0x68], eax"
],
[
1868409993,
3,
"mov eax, dword ptr [ebp - 0x70]"
],
[
1868409996,
3,
"mov dword ptr [ebp - 0x64], eax"
],
[
1868409999,
6,
"mov eax, dword ptr [esi + 0x10c]"
],
[
1868410005,
5,
"push 0x6fb593ec"
],
[
1868410010,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1868410013,
5,
"call 0x6f0527e0"
],
[
1868410018,
5,
"push 0x6fb593e0"
],
[
1868410023,
3,
"lea edx, [ebp - 8]"
],
[
1868410026,
3,
"lea ecx, [ebp - 4]"
],
[
1868410029,
5,
"call 0x6f0527e0"
],
[
1868410034,
5,
"push 0x6fbb81d8"
],
[
1868410039,
2,
"push 0"
],
[
1868410041,
2,
"push 0xa"
],
[
1868410043,
2,
"push 2"
],
[
1868410045,
5,
"mov edx, 0x17"
],
[
1868410050,
3,
"lea ecx, [ebp - 0x3c]"
],
[
1868410053,
5,
"call 0x6f678540"
],
[
1868410058,
2,
"mov ecx, eax"
],
[
1868410060,
5,
"call 0x6f052f30"
],
[
1868410065,
2,
"mov edi, eax"
],
[
1868410067,
3,
"cmp edi, 5"
],
[
1868410070,
6,
"jle 0x6f5dad82"
],
[
1868410076,
3,
"lea eax, [ebp - 0x6c]"
],
[
1868410079,
5,
"mov edx, 0x17"
],
[
1868410084,
1,
"push eax"
],
[
1868410085,
5,
"push 0x6fb593ec"
],
[
1868410090,
3,
"lea ecx, [ebp - 0x3c]"
],
[
1868410093,
1,
"dec edi"
],
[
1868410094,
5,
"call 0x6f675f70"
],
[
1868410099,
2,
"mov edx, eax"
],
[
1868410101,
3,
"lea ecx, [ebp - 0x38]"
],
[
1868410104,
5,
"call 0x6f0528b0"
],
[
1868410109,
1,
"push eax"
],
[
1868410110,
3,
"lea edx, [ebp - 4]"
],
[
1868410113,
3,
"lea ecx, [ebp - 0x34]"
],
[
1868410116,
5,
"call 0x6f0527e0"
],
[
1868410121,
2,
"mov edx, eax"
],
[
1868410123,
3,
"lea ecx, [ebp - 0x10]"
],
[
1868410126,
5,
"call 0x6f0529d0"
],
[
1868410131,
3,
"lea eax, [ebp - 0x68]"
],
[
1868410134,
5,
"mov edx, 0x17"
],
[
1868410139,
1,
"push eax"
],
[
1868410140,
5,
"push 0x6fb593ec"
],
[
1868410145,
3,
"lea ecx, [ebp - 0x3c]"
],
[
1868410148,
5,
"call 0x6f675f70"
],
[
1868410153,
2,
"mov edx, eax"
],
[
1868410155,
3,
"lea ecx, [ebp - 0x38]"
],
[
1868410158,
5,
"call 0x6f0528b0"
],
[
1868410163,
1,
"push eax"
],
[
1868410164,
3,
"lea edx, [ebp - 4]"
],
[
1868410167,
3,
"lea ecx, [ebp - 0x34]"
],
[
1868410170,
5,
"call 0x6f0527e0"
],
[
1868410175,
2,
"mov edx, eax"
],
[
1868410177,
3,
"lea ecx, [ebp - 0xc]"
],
[
1868410180,
5,
"call 0x6f0529d0"
],
[
1868410185,
5,
"movss xmm0, dword ptr [ebp - 0xc]"
],
[
1868410190,
2,
"xor edx, edx"
],
[
1868410192,
2,
"push 1"
],
[
1868410194,
3,
"sub esp, 8"
],
[
1868410197,
3,
"or ecx, 0xffffffff"
],
[
1868410200,
6,
"movss dword ptr [esp + 4], xmm0"
],
[
1868410206,
5,
"movss xmm0, dword ptr [ebp - 0x10]"
],
[
1868410211,
5,
"movss dword ptr [esp], xmm0"
],
[
1868410216,
5,
"call 0x6f6320b0"
],
[
1868410221,
2,
"push 0"
],
[
1868410223,
1,
"push ebx"
],
[
1868410224,
3,
"lea eax, [ebp - 0x18]"
],
[
1868410227,
1,
"push eax"
],
[
1868410228,
3,
"lea edx, [ebp - 0xc]"
],
[
1868410231,
3,
"lea ecx, [ebp - 0x10]"
],
[
1868410234,
3,
"fstp dword ptr [ebp - 0x18]"
],
[
1868410237,
5,
"call 0x6f6ba710"
],
[
1868410242,
2,
"mov edx, edi"
],
[
1868410244,
3,
"lea ecx, [ebp - 0x3c]"
],
[
1868410247,
5,
"call 0x6f053b90"
],
[
1868410252,
1,
"push eax"
],
[
1868410253,
5,
"mov edx, 0x6fb5945c"
],
[
1868410258,
3,
"lea ecx, [ebp - 0x1c]"
],
[
1868410261,
5,
"call 0x6f052af0"
],
[
1868410266,
5,
"mov edx, 0x17"
],
[
1868410271,
3,
"lea ecx, [ebp - 0x3c]"
],
[
1868410274,
5,
"call 0x6f675f70"
],
[
1868410279,
1,
"push eax"
],
[
1868410280,
5,
"mov edx, 0x6fb5945c"
],
[
1868410285,
3,
"lea ecx, [ebp - 0x20]"
],
[
1868410288,
5,
"call 0x6f0527e0"
],
[
1868410293,
2,
"test edi, edi"
],
[
1868410295,
6,
"je 0x6f5daee2"
],
[
1868410301,
3,
"lea ecx, [ecx]"
],
[
1868410304,
1,
"dec edi"
],
[
1868410305,
3,
"lea ecx, [ebp - 0x44]"
],
[
1868410308,
2,
"mov edx, edi"
],
[
1868410310,
5,
"call 0x6f053b90"
],
[
1868410315,
1,
"push eax"
],
[
1868410316,
3,
"lea edx, [ebp - 0x1c]"
],
[
1868410319,
3,
"lea ecx, [ebp - 0x48]"
],
[
1868410322,
5,
"call 0x6f0527e0"
],
[
1868410327,
1,
"push eax"
],
[
1868410328,
3,
"lea edx, [ebp - 0x20]"
],
[
1868410331,
3,
"lea ecx, [ebp - 0x10]"
],
[
1868410334,
5,
"call 0x6f0529d0"
],
[
1868410339,
3,
"lea edx, [ebp - 0x10]"
],
[
1868410342,
3,
"lea ecx, [ebp - 0x24]"
],
[
1868410345,
5,
"call 0x6f0535a0"
],
[
1868410350,
3,
"lea eax, [ebp - 0x24]"
],
[
1868410353,
1,
"push eax"
],
[
1868410354,
3,
"lea edx, [ebp - 0x14]"
],
[
1868410357,
3,
"lea ecx, [ebp - 0x30]"
],
[
1868410360,
5,
"call 0x6f0527e0"
],
[
1868410365,
3,
"lea edx, [ebp - 0x10]"
],
[
1868410368,
3,
"lea ecx, [ebp - 0x28]"
],
[
1868410371,
5,
"call 0x6f054090"
],
[
1868410376,
3,
"lea eax, [ebp - 0x28]"
],
[
1868410379,
1,
"push eax"
],
[
1868410380,
3,
"lea edx, [ebp - 0x14]"
],
[
1868410383,
3,
"lea ecx, [ebp - 0x38]"
],
[
1868410386,
5,
"call 0x6f0527e0"
],
[
1868410391,
5,
"push 0x6fb593ec"
],
[
1868410396,
5,
"mov edx, 0x17"
],
[
1868410401,
3,
"lea ecx, [ebp - 0x4c]"
],
[
1868410404,
5,
"call 0x6f675f70"
],
[
1868410409,
2,
"mov edx, eax"
],
[
1868410411,
3,
"lea ecx, [ebp - 0x50]"
],
[
1868410414,
5,
"call 0x6f0528b0"
],
[
1868410419,
1,
"push eax"
],
[
1868410420,
3,
"lea edx, [ebp - 4]"
],
[
1868410423,
3,
"lea ecx, [ebp - 0x2c]"
],
[
1868410426,
5,
"call 0x6f0527e0"
],
[
1868410431,
5,
"push 0x6fb593ec"
],
[
1868410436,
5,
"mov edx, 0x17"
],
[
1868410441,
3,
"lea ecx, [ebp - 0x54]"
],
[
1868410444,
5,
"call 0x6f675f70"
],
[
1868410449,
2,
"mov edx, eax"
],
[
1868410451,
3,
"lea ecx, [ebp - 0x58]"
],
[
1868410454,
5,
"call 0x6f0528b0"
],
[
1868410459,
1,
"push eax"
],
[
1868410460,
3,
"lea edx, [ebp - 4]"
],
[
1868410463,
3,
"lea ecx, [ebp - 0x34]"
],
[
1868410466,
5,
"call 0x6f0527e0"
],
[
1868410471,
3,
"lea eax, [ebp - 0x6c]"
],
[
1868410474,
1,
"push eax"
],
[
1868410475,
3,
"lea eax, [ebp - 0x2c]"
],
[
1868410478,
1,
"push eax"
],
[
1868410479,
3,
"lea edx, [ebp - 0x30]"
],
[
1868410482,
3,
"lea ecx, [ebp - 0x5c]"
],
[
1868410485,
5,
"call 0x6f0529d0"
],
[
1868410490,
2,
"mov edx, eax"
],
[
1868410492,
3,
"lea ecx, [ebp - 0x18]"
],
[
1868410495,
5,
"call 0x6f0529d0"
],
[
1868410500,
3,
"lea eax, [ebp - 0x68]"
],
[
1868410503,
1,
"push eax"
],
[
1868410504,
3,
"lea eax, [ebp - 0x34]"
],
[
1868410507,
1,
"push eax"
],
[
1868410508,
3,
"lea edx, [ebp - 0x38]"
],
[
1868410511,
3,
"lea ecx, [ebp - 0x60]"
],
[
1868410514,
5,
"call 0x6f0529d0"
],
[
1868410519,
2,
"mov edx, eax"
],
[
1868410521,
3,
"lea ecx, [ebp - 0xc]"
],
[
1868410524,
5,
"call 0x6f0529d0"
],
[
1868410529,
5,
"movss xmm0, dword ptr [ebp - 0xc]"
],
[
1868410534,
2,
"xor edx, edx"
],
[
1868410536,
2,
"push 1"
],
[
1868410538,
3,
"sub esp, 8"
],
[
1868410541,
3,
"or ecx, 0xffffffff"
],
[
1868410544,
6,
"movss dword ptr [esp + 4], xmm0"
],
[
1868410550,
5,
"movss xmm0, dword ptr [ebp - 0x18]"
],
[
1868410555,
5,
"movss dword ptr [esp], xmm0"
],
[
1868410560,
5,
"call 0x6f6320b0"
],
[
1868410565,
3,
"fstp dword ptr [ebp - 0x3c]"
],
[
1868410568,
2,
"push 0"
],
[
1868410570,
1,
"push ebx"
],
[
1868410571,
3,
"lea eax, [ebp - 0x3c]"
],
[
1868410574,
1,
"push eax"
],
[
1868410575,
3,
"lea edx, [ebp - 0xc]"
],
[
1868410578,
3,
"lea ecx, [ebp - 0x18]"
],
[
1868410581,
5,
"call 0x6f6ba710"
],
[
1868410586,
2,
"test edi, edi"
],
[
1868410588,
6,
"jne 0x6f5dadc0"
],
[
1868410594,
5,
"mov edx, 0x17"
],
[
1868410599,
3,
"lea ecx, [ebp - 0x40]"
],
[
1868410602,
5,
"call 0x6f675f70"
],
[
1868410607,
2,
"push 0"
],
[
1868410609,
2,
"push 0"
],
[
1868410611,
1,
"push esi"
],
[
1868410612,
5,
"push 0xd01c1"
],
[
1868410617,
3,
"lea eax, [ebp - 0x40]"
],
[
1868410620,
1,
"push eax"
],
[
1868410621,
6,
"lea ecx, [esi + 0xf0]"
],
[
1868410627,
5,
"call 0x6f043700"
],
[
1868410632,
1,
"pop edi"
],
[
1868410633,
1,
"pop esi"
],
[
1868410634,
1,
"pop ebx"
],
[
1868410635,
2,
"mov esp, ebp"
],
[
1868410637,
1,
"pop ebp"
],
[
1868410638,
1,
"ret"
]
],
"out_calls": [
[
1868409938,
"0x6f323c60"
],
[
1868409970,
"0x6f03b720"
],
[
1868410013,
"0x6f0527e0"
],
[
1868410029,
"0x6f0527e0"
],
[
1868410053,
"0x6f678540"
],
[
1868410060,
"0x6f052f30"
],
[
1868410094,
"0x6f675f70"
],
[
1868410104,
"0x6f0528b0"
],
[
1868410116,
"0x6f0527e0"
],
[
1868410126,
"0x6f0529d0"
],
[
1868410148,
"0x6f675f70"
],
[
1868410158,
"0x6f0528b0"
],
[
1868410170,
"0x6f0527e0"
],
[
1868410180,
"0x6f0529d0"
],
[
1868410216,
"0x6f6320b0"
],
[
1868410237,
"0x6f6ba710"
],
[
1868410247,
"0x6f053b90"
],
[
1868410261,
"0x6f052af0"
],
[
1868410274,
"0x6f675f70"
],
[
1868410288,
"0x6f0527e0"
],
[
1868410310,
"0x6f053b90"
],
[
1868410322,
"0x6f0527e0"
],
[
1868410334,
"0x6f0529d0"
],
[
1868410345,
"0x6f0535a0"
],
[
1868410360,
"0x6f0527e0"
],
[
1868410371,
"0x6f054090"
],
[
1868410386,
"0x6f0527e0"
],
[
1868410404,
"0x6f675f70"
],
[
1868410414,
"0x6f0528b0"
],
[
1868410426,
"0x6f0527e0"
],
[
1868410444,
"0x6f675f70"
],
[
1868410454,
"0x6f0528b0"
],
[
1868410466,
"0x6f0527e0"
],
[
1868410485,
"0x6f0529d0"
],
[
1868410495,
"0x6f0529d0"
],
[
1868410514,
"0x6f0529d0"
],
[
1868410524,
"0x6f0529d0"
],
[
1868410560,
"0x6f6320b0"
],
[
1868410581,
"0x6f6ba710"
],
[
1868410602,
"0x6f675f70"
],
[
1868410627,
"0x6f043700"
]
],
"vt_calls": [
[
1868409962,
"call dword ptr [edx + 0xb0]"
]
]
},
"0x6f5dd040": {
"start": 1868419136,
"end": 1868419185,
"bytes": 49,
"insns": 18,
"boundary": "ret+cc(12)",
"sha": "43ec6eda0364928da39de322ab2175587a3753a3bb454a38b53ae06160cc957b",
"head8": "568bf18b567c8d42",
"term": "ret",
"r626_join": true,
"seq": [
[
1868419136,
1,
"push esi"
],
[
1868419137,
2,
"mov esi, ecx"
],
[
1868419139,
3,
"mov edx, dword ptr [esi + 0x7c]"
],
[
1868419142,
3,
"lea eax, [edx + 1]"
],
[
1868419145,
3,
"mov dword ptr [esi + 0x7c], eax"
],
[
1868419148,
2,
"test edx, edx"
],
[
1868419150,
2,
"jne 0x6f5dd06f"
],
[
1868419152,
3,
"mov eax, dword ptr [esi + 0x30]"
],
[
1868419155,
2,
"test eax, eax"
],
[
1868419157,
2,
"jne 0x6f5dd05c"
],
[
1868419159,
5,
"call 0x6f038ae0"
],
[
1868419164,
6,
"lea ecx, [eax + 0x164]"
],
[
1868419170,
5,
"call 0x6f03b9e0"
],
[
1868419175,
2,
"mov ecx, esi"
],
[
1868419177,
1,
"pop esi"
],
[
1868419178,
5,
"jmp 0x6f5e2eb0"
],
[
1868419183,
1,
"pop esi"
],
[
1868419184,
1,
"ret"
]
],
"out_calls": [
[
1868419159,
"0x6f038ae0"
],
[
1868419170,
"0x6f03b9e0"
]
],
"vt_calls": []
},
"0x6f633730": {
"start": 1868773168,
"end": 1868773275,
"bytes": 107,
"insns": 32,
"boundary": "ret+cc(5)",
"sha": "11e4b1660680fa81dd635145b4b3f55493e816be565072bbe93c0491f5421676",
"head8": "558bec6aff680842",
"term": "ret 8",
"r626_join": true,
"seq": [
[
1868773168,
1,
"push ebp"
],
[
1868773169,
2,
"mov ebp, esp"
],
[
1868773171,
2,
"push -1"
],
[
1868773173,
5,
"push 0x6f924208"
],
[
1868773178,
6,
"mov eax, dword ptr fs:[0]"
],
[
1868773184,
1,
"push eax"
],
[
1868773185,
3,
"sub esp, 0x18"
],
[
1868773188,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1868773193,
2,
"xor eax, ebp"
],
[
1868773195,
1,
"push eax"
],
[
1868773196,
3,
"lea eax, [ebp - 0xc]"
],
[
1868773199,
6,
"mov dword ptr fs:[0], eax"
],
[
1868773205,
5,
"mov eax, dword ptr [0x6fa4a5f0]"
],
[
1868773210,
3,
"mov dword ptr [ebp - 0x1c], eax"
],
[
1868773213,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1868773216,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1868773219,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1868773222,
7,
"mov dword ptr [ebp - 0x20], 0"
],
[
1868773229,
3,
"mov dword ptr [ebp - 0x18], ecx"
],
[
1868773232,
7,
"mov dword ptr [ebp - 0x24], 0x6fa4a0d0"
],
[
1868773239,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1868773242,
2,
"mov eax, dword ptr [ecx]"
],
[
1868773244,
3,
"lea edx, [ebp - 0x24]"
],
[
1868773247,
1,
"push edx"
],
[
1868773248,
7,
"mov dword ptr [ebp - 4], 0"
],
[
1868773255,
3,
"call dword ptr [eax + 0x10]"
],
[
1868773258,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1868773261,
7,
"mov dword ptr fs:[0], ecx"
],
[
1868773268,
1,
"pop ecx"
],
[
1868773269,
2,
"mov esp, ebp"
],
[
1868773271,
1,
"pop ebp"
],
[
1868773272,
3,
"ret 8"
]
],
"out_calls": [],
"vt_calls": [
[
1868773255,
"call dword ptr [eax + 0x10]"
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
"r626_join": true,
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
"0x6f65c9d0": {
"start": 1868941776,
"end": 1868941876,
"bytes": 100,
"insns": 29,
"boundary": "ret+cc(12)",
"sha": "bab08be8c68c3324fc0c8a1729bd5467915c34409b765b54be5d5c4a3f7e2012",
"head8": "558bec6aff68687f",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1868941776,
1,
"push ebp"
],
[
1868941777,
2,
"mov ebp, esp"
],
[
1868941779,
2,
"push -1"
],
[
1868941781,
5,
"push 0x6f927f68"
],
[
1868941786,
6,
"mov eax, dword ptr fs:[0]"
],
[
1868941792,
1,
"push eax"
],
[
1868941793,
3,
"sub esp, 0x14"
],
[
1868941796,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1868941801,
2,
"xor eax, ebp"
],
[
1868941803,
1,
"push eax"
],
[
1868941804,
3,
"lea eax, [ebp - 0xc]"
],
[
1868941807,
6,
"mov dword ptr fs:[0], eax"
],
[
1868941813,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1868941816,
7,
"mov dword ptr [ebp - 0x1c], 0"
],
[
1868941823,
7,
"mov dword ptr [ebp - 0x18], 0xd02a8"
],
[
1868941830,
3,
"mov dword ptr [ebp - 0x14], ecx"
],
[
1868941833,
7,
"mov dword ptr [ebp - 0x20], 0x6fa4bb08"
],
[
1868941840,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1868941843,
2,
"mov eax, dword ptr [ecx]"
],
[
1868941845,
3,
"lea edx, [ebp - 0x20]"
],
[
1868941848,
1,
"push edx"
],
[
1868941849,
7,
"mov dword ptr [ebp - 4], 0"
],
[
1868941856,
3,
"call dword ptr [eax + 0x10]"
],
[
1868941859,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1868941862,
7,
"mov dword ptr fs:[0], ecx"
],
[
1868941869,
1,
"pop ecx"
],
[
1868941870,
2,
"mov esp, ebp"
],
[
1868941872,
1,
"pop ebp"
],
[
1868941873,
3,
"ret 4"
]
],
"out_calls": [],
"vt_calls": [
[
1868941856,
"call dword ptr [eax + 0x10]"
]
]
},
"0x6f66b210": {
"start": 1869001232,
"end": 1869001302,
"bytes": 70,
"insns": 27,
"boundary": "ret+cc(10)",
"sha": "53ff28373b2e071641fa90e23d1d03b7ce1011d62df751d377ca5b7dc35ffc25",
"head8": "558bec33c08bd1f6",
"term": "ret 8",
"r626_join": true,
"seq": [
[
1869001232,
1,
"push ebp"
],
[
1869001233,
2,
"mov ebp, esp"
],
[
1869001235,
2,
"xor eax, eax"
],
[
1869001237,
2,
"mov edx, ecx"
],
[
1869001239,
4,
"test byte ptr [ebp + 0xc], 1"
],
[
1869001243,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1869001246,
1,
"push esi"
],
[
1869001247,
3,
"lea esi, [eax + 1]"
],
[
1869001250,
2,
"je 0x6f66b237"
],
[
1869001252,
4,
"inc dword ptr [edx + ecx*4 + 0x2c]"
],
[
1869001256,
4,
"cmp dword ptr [edx + ecx*4 + 0x2c], esi"
],
[
1869001260,
2,
"jne 0x6f66b237"
],
[
1869001262,
2,
"mov eax, esi"
],
[
1869001264,
2,
"shl eax, cl"
],
[
1869001266,
3,
"or dword ptr [edx + 0x24], eax"
],
[
1869001269,
2,
"mov eax, esi"
],
[
1869001271,
4,
"test byte ptr [ebp + 0xc], 2"
],
[
1869001275,
2,
"je 0x6f66b251"
],
[
1869001277,
4,
"inc dword ptr [edx + ecx*4 + 0x74]"
],
[
1869001281,
4,
"cmp dword ptr [edx + ecx*4 + 0x74], esi"
],
[
1869001285,
2,
"jne 0x6f66b251"
],
[
1869001287,
2,
"shl esi, cl"
],
[
1869001289,
5,
"mov eax, 1"
],
[
1869001294,
3,
"or dword ptr [edx + 0x6c], esi"
],
[
1869001297,
1,
"pop esi"
],
[
1869001298,
1,
"pop ebp"
],
[
1869001299,
3,
"ret 8"
]
],
"out_calls": [],
"vt_calls": []
},
"0x6f67c430": {
"start": 1869071408,
"end": 1869071432,
"bytes": 24,
"insns": 8,
"boundary": "ret+cc(8)",
"sha": "4e17d1af4762baf6786abf5234b4cd50b2e94d6864f0e9558d4433c39b3869b4",
"head8": "558becff7508ff71",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1869071408,
1,
"push ebp"
],
[
1869071409,
2,
"mov ebp, esp"
],
[
1869071411,
3,
"push dword ptr [ebp + 8]"
],
[
1869071414,
3,
"push dword ptr [ecx + 0x58]"
],
[
1869071417,
6,
"mov ecx, dword ptr [0x6fbe4238]"
],
[
1869071423,
5,
"call 0x6f1ccfd0"
],
[
1869071428,
1,
"pop ebp"
],
[
1869071429,
3,
"ret 4"
]
],
"out_calls": [
[
1869071423,
"0x6f1ccfd0"
]
],
"vt_calls": []
},
"0x6f6a10d0": {
"start": 1869222096,
"end": 1869222119,
"bytes": 23,
"insns": 11,
"boundary": "ret+cc(9)",
"sha": "72f2f7ade9256a67da4f0fea2865af9e80e3288f53db83d52e35c98290f9c6f8",
"head8": "568bf10fb6462450",
"term": "ret",
"r626_join": true,
"seq": [
[
1869222096,
1,
"push esi"
],
[
1869222097,
2,
"mov esi, ecx"
],
[
1869222099,
4,
"movzx eax, byte ptr [esi + 0x24]"
],
[
1869222103,
1,
"push eax"
],
[
1869222104,
2,
"mov eax, dword ptr [esi]"
],
[
1869222106,
3,
"call dword ptr [eax + 0x64]"
],
[
1869222109,
1,
"push eax"
],
[
1869222110,
2,
"mov ecx, esi"
],
[
1869222112,
5,
"call 0x6f6a1200"
],
[
1869222117,
1,
"pop esi"
],
[
1869222118,
1,
"ret"
]
],
"out_calls": [
[
1869222112,
"0x6f6a1200"
]
],
"vt_calls": [
[
1869222106,
"call dword ptr [eax + 0x64]"
]
]
},
"0x6f6bab20": {
"start": 1869327136,
"end": 1869327356,
"bytes": 220,
"insns": 79,
"boundary": "ret+cc(4)",
"sha": "ce8ec29af3cfe4d61c9584dc8fe387ae9e77c45c2c7e0b48cb398c6bd454ef46",
"head8": "558bec6aff684000",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1869327136,
1,
"push ebp"
],
[
1869327137,
2,
"mov ebp, esp"
],
[
1869327139,
2,
"push -1"
],
[
1869327141,
5,
"push 0x6f930040"
],
[
1869327146,
6,
"mov eax, dword ptr fs:[0]"
],
[
1869327152,
1,
"push eax"
],
[
1869327153,
1,
"push ecx"
],
[
1869327154,
1,
"push ebx"
],
[
1869327155,
1,
"push esi"
],
[
1869327156,
1,
"push edi"
],
[
1869327157,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1869327162,
2,
"xor eax, ebp"
],
[
1869327164,
1,
"push eax"
],
[
1869327165,
3,
"lea eax, [ebp - 0xc]"
],
[
1869327168,
6,
"mov dword ptr fs:[0], eax"
],
[
1869327174,
2,
"mov edi, ecx"
],
[
1869327176,
3,
"mov dword ptr [ebp - 0x10], edi"
],
[
1869327179,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1869327182,
2,
"xor esi, esi"
],
[
1869327184,
3,
"mov dword ptr [ebp + 8], esi"
],
[
1869327187,
3,
"mov ebx, dword ptr [eax + 0x10]"
],
[
1869327190,
3,
"mov dword ptr [ebp - 4], esi"
],
[
1869327193,
2,
"test ebx, ebx"
],
[
1869327195,
2,
"je 0x6f6bab83"
],
[
1869327197,
5,
"call 0x6f667470"
],
[
1869327202,
2,
"mov edx, dword ptr [ebx]"
],
[
1869327204,
2,
"mov ecx, ebx"
],
[
1869327206,
2,
"mov edi, eax"
],
[
1869327208,
3,
"call dword ptr [edx + 0x1c]"
],
[
1869327211,
2,
"mov edx, edi"
],
[
1869327213,
2,
"mov ecx, eax"
],
[
1869327215,
5,
"call 0x6f02fbf0"
],
[
1869327220,
3,
"mov edi, dword ptr [ebp - 0x10]"
],
[
1869327223,
2,
"test eax, eax"
],
[
1869327225,
2,
"je 0x6f6bab83"
],
[
1869327227,
3,
"inc dword ptr [ebx + 4]"
],
[
1869327230,
2,
"mov esi, ebx"
],
[
1869327232,
3,
"mov dword ptr [ebp + 8], esi"
],
[
1869327235,
7,
"mov dword ptr [ebp - 4], 1"
],
[
1869327242,
2,
"test esi, esi"
],
[
1869327244,
2,
"je 0x6f6babd2"
],
[
1869327246,
6,
"mov ecx, dword ptr [edi + 0xcc]"
],
[
1869327252,
6,
"lea ebx, [esi + 0x164]"
],
[
1869327258,
1,
"push ebx"
],
[
1869327259,
5,
"call 0x6f045e90"
],
[
1869327264,
2,
"test eax, eax"
],
[
1869327266,
2,
"jne 0x6f6babd2"
],
[
1869327268,
6,
"mov ecx, dword ptr [edi + 0xcc]"
],
[
1869327274,
1,
"push edi"
],
[
1869327275,
5,
"push 0xd01cb"
],
[
1869327280,
1,
"push ebx"
],
[
1869327281,
5,
"call 0x6f0461f0"
],
[
1869327286,
2,
"mov eax, dword ptr [edi]"
],
[
1869327288,
2,
"mov ecx, edi"
],
[
1869327290,
1,
"push esi"
],
[
1869327291,
6,
"call dword ptr [eax + 0xbc]"
],
[
1869327297,
2,
"test eax, eax"
],
[
1869327299,
2,
"jne 0x6f6babd2"
],
[
1869327301,
6,
"mov ecx, dword ptr [edi + 0xcc]"
],
[
1869327307,
1,
"push edi"
],
[
1869327308,
1,
"push ebx"
],
[
1869327309,
5,
"call 0x6f046470"
],
[
1869327314,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1869327321,
2,
"test esi, esi"
],
[
1869327323,
2,
"je 0x6f6babe8"
],
[
1869327325,
3,
"dec dword ptr [esi + 4]"
],
[
1869327328,
2,
"jne 0x6f6babe8"
],
[
1869327330,
2,
"mov eax, dword ptr [esi]"
],
[
1869327332,
2,
"mov ecx, esi"
],
[
1869327334,
2,
"call dword ptr [eax]"
],
[
1869327336,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1869327339,
7,
"mov dword ptr fs:[0], ecx"
],
[
1869327346,
1,
"pop ecx"
],
[
1869327347,
1,
"pop edi"
],
[
1869327348,
1,
"pop esi"
],
[
1869327349,
1,
"pop ebx"
],
[
1869327350,
2,
"mov esp, ebp"
],
[
1869327352,
1,
"pop ebp"
],
[
1869327353,
3,
"ret 4"
]
],
"out_calls": [
[
1869327197,
"0x6f667470"
],
[
1869327215,
"0x6f02fbf0"
],
[
1869327259,
"0x6f045e90"
],
[
1869327281,
"0x6f0461f0"
],
[
1869327309,
"0x6f046470"
]
],
"vt_calls": [
[
1869327208,
"call dword ptr [edx + 0x1c]"
],
[
1869327291,
"call dword ptr [eax + 0xbc]"
],
[
1869327334,
"call dword ptr [eax]"
]
]
},
"0x6f6bb810": {
"start": 1869330448,
"end": 1869330630,
"bytes": 182,
"insns": 67,
"boundary": "ret+cc(10)",
"sha": "378fdce332bf42055bcf701b2b884d8d60b7d0ae6df87f02e6498d5385ef7b13",
"head8": "558bec6aff68f002",
"term": "ret 4",
"r626_join": true,
"seq": [
[
1869330448,
1,
"push ebp"
],
[
1869330449,
2,
"mov ebp, esp"
],
[
1869330451,
2,
"push -1"
],
[
1869330453,
5,
"push 0x6f9302f0"
],
[
1869330458,
6,
"mov eax, dword ptr fs:[0]"
],
[
1869330464,
1,
"push eax"
],
[
1869330465,
1,
"push ecx"
],
[
1869330466,
1,
"push ebx"
],
[
1869330467,
1,
"push esi"
],
[
1869330468,
1,
"push edi"
],
[
1869330469,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1869330474,
2,
"xor eax, ebp"
],
[
1869330476,
1,
"push eax"
],
[
1869330477,
3,
"lea eax, [ebp - 0xc]"
],
[
1869330480,
6,
"mov dword ptr fs:[0], eax"
],
[
1869330486,
2,
"mov edi, ecx"
],
[
1869330488,
3,
"mov dword ptr [ebp - 0x10], edi"
],
[
1869330491,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1869330494,
2,
"xor esi, esi"
],
[
1869330496,
3,
"mov dword ptr [ebp + 8], esi"
],
[
1869330499,
3,
"mov ebx, dword ptr [eax + 0x10]"
],
[
1869330502,
3,
"mov dword ptr [ebp - 4], esi"
],
[
1869330505,
2,
"test ebx, ebx"
],
[
1869330507,
2,
"je 0x6f6bb873"
],
[
1869330509,
5,
"call 0x6f667470"
],
[
1869330514,
2,
"mov edx, dword ptr [ebx]"
],
[
1869330516,
2,
"mov ecx, ebx"
],
[
1869330518,
2,
"mov edi, eax"
],
[
1869330520,
3,
"call dword ptr [edx + 0x1c]"
],
[
1869330523,
2,
"mov edx, edi"
],
[
1869330525,
2,
"mov ecx, eax"
],
[
1869330527,
5,
"call 0x6f02fbf0"
],
[
1869330532,
3,
"mov edi, dword ptr [ebp - 0x10]"
],
[
1869330535,
2,
"test eax, eax"
],
[
1869330537,
2,
"je 0x6f6bb873"
],
[
1869330539,
3,
"inc dword ptr [ebx + 4]"
],
[
1869330542,
2,
"mov esi, ebx"
],
[
1869330544,
3,
"mov dword ptr [ebp + 8], esi"
],
[
1869330547,
7,
"mov dword ptr [ebp - 4], 1"
],
[
1869330554,
2,
"test esi, esi"
],
[
1869330556,
2,
"je 0x6f6bb89c"
],
[
1869330558,
6,
"mov ecx, dword ptr [edi + 0xcc]"
],
[
1869330564,
6,
"lea eax, [esi + 0x164]"
],
[
1869330570,
1,
"push edi"
],
[
1869330571,
1,
"push eax"
],
[
1869330572,
5,
"call 0x6f046470"
],
[
1869330577,
2,
"mov eax, dword ptr [edi]"
],
[
1869330579,
2,
"mov ecx, edi"
],
[
1869330581,
1,
"push esi"
],
[
1869330582,
6,
"call dword ptr [eax + 0xc0]"
],
[
1869330588,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1869330595,
2,
"test esi, esi"
],
[
1869330597,
2,
"je 0x6f6bb8b2"
],
[
1869330599,
3,
"dec dword ptr [esi + 4]"
],
[
1869330602,
2,
"jne 0x6f6bb8b2"
],
[
1869330604,
2,
"mov eax, dword ptr [esi]"
],
[
1869330606,
2,
"mov ecx, esi"
],
[
1869330608,
2,
"call dword ptr [eax]"
],
[
1869330610,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1869330613,
7,
"mov dword ptr fs:[0], ecx"
],
[
1869330620,
1,
"pop ecx"
],
[
1869330621,
1,
"pop edi"
],
[
1869330622,
1,
"pop esi"
],
[
1869330623,
1,
"pop ebx"
],
[
1869330624,
2,
"mov esp, ebp"
],
[
1869330626,
1,
"pop ebp"
],
[
1869330627,
3,
"ret 4"
]
],
"out_calls": [
[
1869330509,
"0x6f667470"
],
[
1869330527,
"0x6f02fbf0"
],
[
1869330572,
"0x6f046470"
]
],
"vt_calls": [
[
1869330520,
"call dword ptr [edx + 0x1c]"
],
[
1869330582,
"call dword ptr [eax + 0xc0]"
],
[
1869330608,
"call dword ptr [eax]"
]
]
},
"0x6f6bc6c0": {
"start": 1869334208,
"end": 1869334483,
"bytes": 275,
"insns": 90,
"boundary": "ret+cc(12)",
"sha": "e7456f0aaa34d7df2cb3f9a9361ccdd790c864510717bbb00b68ea7f7b51ba59",
"head8": "558bec6aff68c803",
"term": "ret",
"r626_join": true,
"seq": [
[
1869334208,
1,
"push ebp"
],
[
1869334209,
2,
"mov ebp, esp"
],
[
1869334211,
2,
"push -1"
],
[
1869334213,
5,
"push 0x6f9303c8"
],
[
1869334218,
6,
"mov eax, dword ptr fs:[0]"
],
[
1869334224,
1,
"push eax"
],
[
1869334225,
3,
"sub esp, 0x18"
],
[
1869334228,
1,
"push esi"
],
[
1869334229,
1,
"push edi"
],
[
1869334230,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1869334235,
2,
"xor eax, ebp"
],
[
1869334237,
1,
"push eax"
],
[
1869334238,
3,
"lea eax, [ebp - 0xc]"
],
[
1869334241,
6,
"mov dword ptr fs:[0], eax"
],
[
1869334247,
2,
"mov esi, ecx"
],
[
1869334249,
6,
"mov eax, dword ptr [esi + 0xbc]"
],
[
1869334255,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1869334258,
6,
"mov eax, dword ptr [esi + 0xb4]"
],
[
1869334264,
2,
"push 0"
],
[
1869334266,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1869334269,
3,
"lea eax, [ebp - 0x10]"
],
[
1869334272,
1,
"push esi"
],
[
1869334273,
1,
"push eax"
],
[
1869334274,
5,
"push 0xd01c8"
],
[
1869334279,
3,
"lea eax, [ebp - 0x14]"
],
[
1869334282,
1,
"push eax"
],
[
1869334283,
3,
"lea eax, [ebp - 0x18]"
],
[
1869334286,
1,
"push eax"
],
[
1869334287,
2,
"mov eax, dword ptr [esi]"
],
[
1869334289,
6,
"call dword ptr [eax + 0xb0]"
],
[
1869334295,
2,
"mov ecx, eax"
],
[
1869334297,
5,
"call 0x6f03ee40"
],
[
1869334302,
2,
"mov edi, eax"
],
[
1869334304,
2,
"mov ecx, dword ptr [edi]"
],
[
1869334306,
7,
"mov dword ptr [ebp - 4], 0"
],
[
1869334313,
2,
"test ecx, ecx"
],
[
1869334315,
2,
"je 0x6f6bc730"
],
[
1869334317,
3,
"inc dword ptr [ecx + 4]"
],
[
1869334320,
6,
"mov ecx, dword ptr [esi + 0xcc]"
],
[
1869334326,
2,
"test ecx, ecx"
],
[
1869334328,
2,
"je 0x6f6bc743"
],
[
1869334330,
3,
"dec dword ptr [ecx + 4]"
],
[
1869334333,
2,
"jne 0x6f6bc743"
],
[
1869334335,
2,
"mov eax, dword ptr [ecx]"
],
[
1869334337,
2,
"call dword ptr [eax]"
],
[
1869334339,
3,
"mov ecx, dword ptr [ebp - 0x18]"
],
[
1869334342,
2,
"mov eax, dword ptr [edi]"
],
[
1869334344,
6,
"mov dword ptr [esi + 0xcc], eax"
],
[
1869334350,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1869334357,
2,
"test ecx, ecx"
],
[
1869334359,
2,
"je 0x6f6bc762"
],
[
1869334361,
3,
"dec dword ptr [ecx + 4]"
],
[
1869334364,
2,
"jne 0x6f6bc762"
],
[
1869334366,
2,
"mov eax, dword ptr [ecx]"
],
[
1869334368,
2,
"call dword ptr [eax]"
],
[
1869334370,
6,
"mov ecx, dword ptr [esi + 0xc4]"
],
[
1869334376,
5,
"mov eax, dword ptr [0x6fbb81d4]"
],
[
1869334381,
3,
"mov dword ptr [ebp - 0x18], ecx"
],
[
1869334384,
5,
"movss xmm0, dword ptr [ebp - 0x18]"
],
[
1869334389,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1869334392,
4,
"comiss xmm0, dword ptr [ebp - 0x14]"
],
[
1869334396,
2,
"jbe 0x6f6bc7c2"
],
[
1869334398,
3,
"mov dword ptr [ebp - 0x1c], eax"
],
[
1869334401,
3,
"lea edx, [ebp - 0x20]"
],
[
1869334404,
3,
"lea eax, [ebp - 0x1c]"
],
[
1869334407,
3,
"mov dword ptr [ebp - 0x20], ecx"
],
[
1869334410,
1,
"push eax"
],
[
1869334411,
3,
"lea ecx, [ebp - 0x24]"
],
[
1869334414,
5,
"call 0x6f0528b0"
],
[
1869334419,
8,
"movss xmm0, dword ptr [0x6fb59398]"
],
[
1869334427,
2,
"mov eax, dword ptr [eax]"
],
[
1869334429,
5,
"and eax, 0x7fffffff"
],
[
1869334434,
3,
"mov dword ptr [ebp - 0x18], eax"
],
[
1869334437,
4,
"comiss xmm0, dword ptr [ebp - 0x18]"
],
[
1869334441,
2,
"ja 0x6f6bc7c2"
],
[
1869334443,
2,
"push 0"
],
[
1869334445,
2,
"push 0"
],
[
1869334447,
1,
"push esi"
],
[
1869334448,
5,
"push 0xd01c2"
],
[
1869334453,
5,
"push 0x6fb5939c"
],
[
1869334458,
3,
"lea ecx, [esi + 0x2c]"
],
[
1869334461,
5,
"call 0x6f043700"
],
[
1869334466,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1869334469,
7,
"mov dword ptr fs:[0], ecx"
],
[
1869334476,
1,
"pop ecx"
],
[
1869334477,
1,
"pop edi"
],
[
1869334478,
1,
"pop esi"
],
[
1869334479,
2,
"mov esp, ebp"
],
[
1869334481,
1,
"pop ebp"
],
[
1869334482,
1,
"ret"
]
],
"out_calls": [
[
1869334297,
"0x6f03ee40"
],
[
1869334414,
"0x6f0528b0"
],
[
1869334461,
"0x6f043700"
]
],
"vt_calls": [
[
1869334289,
"call dword ptr [eax + 0xb0]"
],
[
1869334337,
"call dword ptr [eax]"
],
[
1869334368,
"call dword ptr [eax]"
]
]
}
},
"census": {
"0x6f039070": {
"e8": [
"0x6f038cf8",
"0x6f04458f",
"0x6f0447d3",
"0x6f045010",
"0x6f045b79",
"0x6f04623d",
"0x6f047463"
],
"e9": [],
"dw": {},
"windows": {
"0x6f038cf8": {
"kind": "e8",
"after": "473b7d0872cf8b45ec408945",
"prev": [
"0x6f038cf5",
"push dword ptr [ebp - 0x24]"
],
"host": "0x6f038c60",
"how": "outermost"
},
"0x6f04458f": {
"kind": "e8",
"after": "5e5dc20800cccccccccccccc",
"prev": [
"0x6f04458c",
"push dword ptr [esi + 8]"
],
"host": "0x6f044570",
"how": "outermost"
},
"0x6f0447d3": {
"kind": "e8",
"after": "8b4dfc8bc789774833cd5f5e",
"prev": [
"0x6f0447d0",
"push dword ptr [ebx + 8]"
],
"host": "0x6f044720",
"how": "outermost"
},
"0x6f045010": {
"kind": "e8",
"after": "5e8be55dc21c00cccccccc55",
"prev": [
"0x6f04500d",
"push dword ptr [esi + 8]"
],
"host": "0x6f044fb0",
"how": "outermost"
},
"0x6f045b79": {
"kind": "e8",
"after": "ff75c88bcf897748e8256a0c",
"prev": [
"0x6f045b76",
"push dword ptr [ebx + 8]"
],
"host": "0x6f045ab0",
"how": "outermost"
},
"0x6f04623d": {
"kind": "e8",
"after": "6a01568bcbe8a4670c005f5e",
"prev": [
"0x6f04623a",
"push dword ptr [ebx + 0x14]"
],
"host": "0x6f0461f0",
"how": "known"
},
"0x6f047463": {
"kind": "e8",
"after": "8b4dfc8bc789774833cd5f5e",
"prev": [
"0x6f047460",
"push dword ptr [ebx + 8]"
],
"host": "0x6f0473b0",
"how": "outermost"
}
}
},
"0x6f10bd40": {
"e8": [
"0x6f04621f",
"0x6f10b97f"
],
"e9": [],
"dw": {},
"windows": {
"0x6f04621f": {
"kind": "e8",
"after": "8b75083bc674218b078bcfff",
"prev": [
"0x6f04621d",
"mov ecx, ebx"
],
"host": "0x6f0461f0",
"how": "known"
},
"0x6f10b97f": {
"kind": "e8",
"after": "8945fc85c07450814b540000",
"prev": [
"0x6f10b97d",
"jne 0x6f10b9db"
],
"host": "0x6f10b960",
"how": "outermost"
}
}
},
"0x6f10c9f0": {
"e8": [
"0x6f046247",
"0x6f0464c5"
],
"e9": [],
"dw": {},
"windows": {
"0x6f046247": {
"kind": "e8",
"after": "5f5e5b5dc20c00cccccccccc",
"prev": [
"0x6f046245",
"mov ecx, ebx"
],
"host": "0x6f0461f0",
"how": "known"
},
"0x6f0464c5": {
"kind": "e8",
"after": "5f5e5b5dc20800cccccccccc",
"prev": [
"0x6f0464c3",
"mov ecx, ebx"
],
"host": "0x6f046470",
"how": "known"
}
}
},
"0x6f10cf30": {
"e8": [
"0x6f045eb5",
"0x6f0464b7"
],
"e9": [],
"dw": {},
"windows": {
"0x6f045eb5": {
"kind": "e8",
"after": "5f5e5dc20400558bec568bf1",
"prev": [
"0x6f045eb3",
"mov ecx, eax"
],
"host": "0x6f045e90",
"how": "known"
},
"0x6f0464b7": {
"kind": "e8",
"after": "85c0740a6a00568bcbe82665",
"prev": [
"0x6f0464b6",
"push esi"
],
"host": "0x6f046470",
"how": "known"
}
}
},
"0x6f184d50": {
"e8": [
"0x6f362de4",
"0x6f362e3b",
"0x6f362e71",
"0x6f36e23c",
"0x6f36e739",
"0x6f6bbac5",
"0x6f6bc626"
],
"e9": [],
"dw": {},
"windows": {
"0x6f362de4": {
"kind": "e8",
"after": "e9370100008b4d0cf6814802",
"prev": [
"0x6f362de2",
"mov ecx, eax"
],
"host": "0x6f362cc0",
"how": "outermost"
},
"0x6f362e3b": {
"kind": "e8",
"after": "e9e0000000ff7608e883dc33",
"prev": [
"0x6f362e39",
"mov ecx, eax"
],
"host": "0x6f362cc0",
"how": "outermost"
},
"0x6f362e71": {
"kind": "e8",
"after": "e9aa0000008b038d4de46aff",
"prev": [
"0x6f362e6f",
"mov ecx, eax"
],
"host": "0x6f362cc0",
"how": "outermost"
},
"0x6f36e23c": {
"kind": "e8",
"after": "518b4b08ba01000000c70424",
"prev": [
"0x6f36e23a",
"push 1"
],
"host": "0x6f36e010",
"how": "outermost"
},
"0x6f36e739": {
"kind": "e8",
"after": "518b4b08ba01000000c70424",
"prev": [
"0x6f36e736",
"mov ecx, dword ptr [ebp - 0x10]"
],
"host": "0x6f36e480",
"how": "outermost"
},
"0x6f6bbac5": {
"kind": "e8",
"after": "5f5ec3cccccc558bec83ec18",
"prev": [
"0x6f6bbac3",
"mov ecx, eax"
],
"host": "0x6f6bb9e0",
"how": "known"
},
"0x6f6bc626": {
"kind": "e8",
"after": "8b7508c745fcffffffff85f6",
"prev": [
"0x6f6bc623",
"push dword ptr [ebx + 0x4c]"
],
"host": "0x6f6bc540",
"how": "outermost"
}
}
},
"0x6f235360": {
"e8": [
"0x6f241c69",
"0x6f241c74",
"0x6f241c7f",
"0x6f241c8a",
"0x6f3ddaa3",
"0x6f3ddab7",
"0x6f3ddc42",
"0x6f3ddc4d",
"0x6f4079fd",
"0x6f407a08",
"0x6f408f29",
"0x6f408f34",
"0x6f548cc5",
"0x6f548cd0",
"0x6f560b5e",
"0x6f560b69",
"0x6f563e5d",
"0x6f563e71",
"0x6f588184",
"0x6f58818f"
],
"e9": [
"0x6f241c96"
],
"dw": {},
"windows": {
"0x6f241c69": {
"kind": "e8",
"after": "8d8e80020000e8e736ffff8d",
"prev": [
"0x6f241c63",
"lea ecx, [esi + 0x27c]"
],
"host": "0x6f241c60",
"how": "outermost"
},
"0x6f241c74": {
"kind": "e8",
"after": "8d8e84020000e8dc36ffff8d",
"prev": [
"0x6f241c6e",
"lea ecx, [esi + 0x280]"
],
"host": "0x6f241c60",
"how": "outermost"
},
"0x6f241c7f": {
"kind": "e8",
"after": "8d8e90020000e8d136ffff8d",
"prev": [
"0x6f241c79",
"lea ecx, [esi + 0x284]"
],
"host": "0x6f241c60",
"how": "outermost"
},
"0x6f241c8a": {
"kind": "e8",
"after": "8d8e940200005ee9c536ffff",
"prev": [
"0x6f241c84",
"lea ecx, [esi + 0x290]"
],
"host": "0x6f241c60",
"how": "outermost"
},
"0x6f3ddaa3": {
"kind": "e8",
"after": "83bf98000000008d8f980000",
"prev": [
"0x6f3ddaa1",
"je 0x6f3ddaa8"
],
"host": "0x6f3dd7e0",
"how": "outermost"
},
"0x6f3ddab7": {
"kind": "e8",
"after": "8bcfe88d2b0200eb178b4730",
"prev": [
"0x6f3ddab5",
"je 0x6f3ddabc"
],
"host": "0x6f3dd7e0",
"how": "outermost"
},
"0x6f3ddc42": {
"kind": "e8",
"after": "8d8e98000000e80e77e5ff8b",
"prev": [
"0x6f3ddc40",
"jmp 0x6f3ddc52"
],
"host": "0x6f3ddb10",
"how": "outermost"
},
"0x6f3ddc4d": {
"kind": "e8",
"after": "8bcee8f7290200837d0c0074",
"prev": [
"0x6f3ddc47",
"lea ecx, [esi + 0x98]"
],
"host": "0x6f3ddb10",
"how": "outermost"
},
"0x6f4079fd": {
"kind": "e8",
"after": "8d8f94000000e853d9e2ff8b",
"prev": [
"0x6f4079f7",
"lea ecx, [edi + 0x98]"
],
"host": "0x6f407960",
"how": "outermost"
},
"0x6f407a08": {
"kind": "e8",
"after": "8b87a40000008d8fa0000000",
"prev": [
"0x6f407a02",
"lea ecx, [edi + 0x94]"
],
"host": "0x6f407960",
"how": "outermost"
},
"0x6f408f29": {
"kind": "e8",
"after": "8d8e98000000e827c4e2ff6a",
"prev": [
"0x6f408f23",
"lea ecx, [esi + 0x94]"
],
"host": "0x6f408f20",
"how": "outermost"
},
"0x6f408f34": {
"kind": "e8",
"after": "6a008bcee85ef500005ec3cc",
"prev": [
"0x6f408f2e",
"lea ecx, [esi + 0x98]"
],
"host": "0x6f408f20",
"how": "outermost"
},
"0x6f548cc5": {
"kind": "e8",
"after": "8d8e98000000e88bc6ceff8b",
"prev": [
"0x6f548cbf",
"lea ecx, [esi + 0x94]"
],
"host": "0x6f548cb0",
"how": "outermost"
},
"0x6f548cd0": {
"kind": "e8",
"after": "8b463085c075078bcee8fdfd",
"prev": [
"0x6f548cca",
"lea ecx, [esi + 0x98]"
],
"host": "0x6f548cb0",
"how": "outermost"
},
"0x6f560b5e": {
"kind": "e8",
"after": "8d8e98000000e8f247cdff8b",
"prev": [
"0x6f560b58",
"lea ecx, [esi + 0x94]"
],
"host": "0x6f560b30",
"how": "ccpad"
},
"0x6f560b69": {
"kind": "e8",
"after": "8bcee8dbfae9ffbf07000000",
"prev": [
"0x6f560b63",
"lea ecx, [esi + 0x98]"
],
"host": "0x6f560b30",
"how": "ccpad"
},
"0x6f563e5d": {
"kind": "e8",
"after": "83bf98000000008d8f980000",
"prev": [
"0x6f563e5b",
"je 0x6f563e62"
],
"host": "0x6f563d20",
"how": "known"
},
"0x6f563e71": {
"kind": "e8",
"after": "8bcfe8d3c7e9ff837d100175",
"prev": [
"0x6f563e6f",
"je 0x6f563e76"
],
"host": "0x6f563d20",
"how": "known"
},
"0x6f588184": {
"kind": "e8",
"after": "8d8f94000000e8ccd1caff8b",
"prev": [
"0x6f58817e",
"lea ecx, [edi + 0x98]"
],
"host": "0x6f588090",
"how": "outermost"
},
"0x6f58818f": {
"kind": "e8",
"after": "8b078bcf6a00ff9048030000",
"prev": [
"0x6f588189",
"lea ecx, [edi + 0x94]"
],
"host": "0x6f588090",
"how": "outermost"
},
"0x6f241c96": {
"kind": "e9",
"after": "cccccccccc558bec538bd956",
"prev": [
"0x6f241c95",
"pop esi"
],
"host": "0x6f241c60",
"how": "outermost"
}
}
},
"0x6f247c50": {
"e8": [
"0x6f3eeffa",
"0x6f40bd65",
"0x6f40bdd1"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3eeffa": {
"kind": "e8",
"after": "568bcf8945fce8b6cee5ff8b",
"prev": [
"0x6f3eeff8",
"mov ecx, edi"
],
"host": "0x6f3eeec0",
"how": "outermost"
},
"0x6f40bd65": {
"kind": "e8",
"after": "8bcf8983f8000000e8692926",
"prev": [
"0x6f40bd62",
"mov ecx, dword ptr [ebp + 8]"
],
"host": "0x6f40bc30",
"how": "known"
},
"0x6f40bdd1": {
"kind": "e8",
"after": "8984bbf80000005f5e5b8be5",
"prev": [
"0x6f40bdce",
"mov ecx, dword ptr [ebp + 8]"
],
"host": "0x6f40bc30",
"how": "known"
}
}
},
"0x6f323260": {
"e8": [
"0x6f41309f",
"0x6f413895",
"0x6f413baf",
"0x6f502de1",
"0x6f502f01"
],
"e9": [],
"dw": {},
"windows": {
"0x6f41309f": {
"kind": "e8",
"after": "8b4df48d96ee010d0050e8ed",
"prev": [
"0x6f41309d",
"mov ecx, eax"
],
"host": "0x6f412f90",
"how": "known"
},
"0x6f413895": {
"kind": "e8",
"after": "8b4df88d973b000d0050e8f7",
"prev": [
"0x6f413893",
"xor edx, edx"
],
"host": "0x6f413760",
"how": "known"
},
"0x6f413baf": {
"kind": "e8",
"after": "8b4d088d963b000d0050e8dd",
"prev": [
"0x6f413bad",
"mov ecx, eax"
],
"host": "0x6f413af0",
"how": "known"
},
"0x6f502de1": {
"kind": "e8",
"after": "8b4dfc6a0150ff75f88b0751",
"prev": [
"0x6f502ddf",
"mov ecx, ebx"
],
"host": "0x6f502d90",
"how": "outermost"
},
"0x6f502f01": {
"kind": "e8",
"after": "8b4dfc6a0150ff75f88b0751",
"prev": [
"0x6f502eff",
"mov ecx, ebx"
],
"host": "0x6f502eb0",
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
"0x6f3587f0": {
"e8": [
"0x6f415832",
"0x6f4165db",
"0x6f416980"
],
"e9": [],
"dw": {},
"windows": {
"0x6f415832": {
"kind": "e8",
"after": "8b4dfc5f5e33cd5be8e1b835",
"prev": [
"0x6f415831",
"push eax"
],
"host": "0x6f4156c0",
"how": "known"
},
"0x6f4165db": {
"kind": "e8",
"after": "5b5f5e8b4dfc33cde838ab35",
"prev": [
"0x6f4165da",
"push eax"
],
"host": "0x6f416400",
"how": "known"
},
"0x6f416980": {
"kind": "e8",
"after": "5f5e5b8b4dfc33cde893a735",
"prev": [
"0x6f41697f",
"push eax"
],
"host": "0x6f416860",
"how": "known"
}
}
},
"0x6f358830": {
"e8": [
"0x6f4157b4",
"0x6f4169c0"
],
"e9": [],
"dw": {},
"windows": {
"0x6f4157b4": {
"kind": "e8",
"after": "5f5e5b8b4dfc33cde85fb935",
"prev": [
"0x6f4157b2",
"mov ecx, ebx"
],
"host": "0x6f4156c0",
"how": "known"
},
"0x6f4169c0": {
"kind": "e8",
"after": "8b4dfc5f5e33cd5be853a735",
"prev": [
"0x6f4169be",
"mov edx, ebx"
],
"host": "0x6f416860",
"how": "known"
}
}
},
"0x6f3588a0": {
"e8": [
"0x6f4130ae",
"0x6f4138a4",
"0x6f413bbe"
],
"e9": [],
"dw": {},
"windows": {
"0x6f4130ae": {
"kind": "e8",
"after": "8b4dfc56e824b5e2ff837d08",
"prev": [
"0x6f4130ad",
"push eax"
],
"host": "0x6f412f90",
"how": "known"
},
"0x6f4138a4": {
"kind": "e8",
"after": "8b4d0857e82eade2ff837df4",
"prev": [
"0x6f4138a3",
"push eax"
],
"host": "0x6f413760",
"how": "known"
},
"0x6f413bbe": {
"kind": "e8",
"after": "568bcbe815aae2ff837dfc00",
"prev": [
"0x6f413bbd",
"push eax"
],
"host": "0x6f413af0",
"how": "known"
}
}
},
"0x6f358ba0": {
"e8": [
"0x6f3e4e13",
"0x6f408e7e"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3e4e13": {
"kind": "e8",
"after": "6a006a006a00c78794000000",
"prev": [
"0x6f3e4e11",
"mov ecx, esi"
],
"host": "0x6f3e4c50",
"how": "known"
},
"0x6f408e7e": {
"kind": "e8",
"after": "6a006a006a006a008bcbe8ee",
"prev": [
"0x6f408e7c",
"mov ecx, ebx"
],
"host": "0x6f408d70",
"how": "known"
}
}
},
"0x6f358bc0": {
"e8": [
"0x6f405385"
],
"e9": [],
"dw": {},
"windows": {
"0x6f405385": {
"kind": "e8",
"after": "8bcfe8cff4fdff5f5e8be55d",
"prev": [
"0x6f405383",
"fstp st(0)"
],
"host": "0x6f405270",
"how": "known"
}
}
},
"0x6f359c00": {
"e8": [
"0x6f413de0",
"0x6f413f0f",
"0x6f413fad",
"0x6f41512e",
"0x6f415196",
"0x6f506b4f",
"0x6f50ce2d",
"0x6f50ce82",
"0x6f5da54f"
],
"e9": [],
"dw": {},
"windows": {
"0x6f413de0": {
"kind": "e8",
"after": "8b4d088d96ee010d006a01e8",
"prev": [
"0x6f413ddf",
"push eax"
],
"host": "0x6f413d30",
"how": "known"
},
"0x6f413f0f": {
"kind": "e8",
"after": "8b4d088d963b000d006a01e8",
"prev": [
"0x6f413f0e",
"push eax"
],
"host": "0x6f413e80",
"how": "known"
},
"0x6f413fad": {
"kind": "e8",
"after": "8b4d088d963b000d006a01e8",
"prev": [
"0x6f413fac",
"push eax"
],
"host": "0x6f413f40",
"how": "known"
},
"0x6f41512e": {
"kind": "e8",
"after": "6a018bd68bcfe8f24af4ff53",
"prev": [
"0x6f41512c",
"mov ecx, edi"
],
"host": "0x6f415100",
"how": "outermost"
},
"0x6f415196": {
"kind": "e8",
"after": "578bd38bcee88b4af4ffff75",
"prev": [
"0x6f415194",
"mov ecx, esi"
],
"host": "0x6f415150",
"how": "outermost"
},
"0x6f506b4f": {
"kind": "e8",
"after": "6a018bd68bcfe8d130e5ff5f",
"prev": [
"0x6f506b4d",
"mov edx, esi"
],
"host": "0x6f506b10",
"how": "outermost"
},
"0x6f50ce2d": {
"kind": "e8",
"after": "8b4dfc8bd66a01e8f2cde4ff",
"prev": [
"0x6f50ce2c",
"push eax"
],
"host": "0x6f50cdc0",
"how": "outermost"
},
"0x6f50ce82": {
"kind": "e8",
"after": "ffb690000000ba20000d008b",
"prev": [
"0x6f50ce80",
"mov ecx, ebx"
],
"host": "0x6f50cdc0",
"how": "outermost"
},
"0x6f5da54f": {
"kind": "e8",
"after": "6a018bd68bcfe8d1f6d7ff5f",
"prev": [
"0x6f5da54d",
"mov edx, esi"
],
"host": "0x6f5da510",
"how": "outermost"
}
}
},
"0x6f359c30": {
"e8": [
"0x6f413df0",
"0x6f413f1f",
"0x6f413fbd",
"0x6f415139",
"0x6f4151a0",
"0x6f506b5a",
"0x6f50ce39",
"0x6f50ce94",
"0x6f5da55a"
],
"e9": [],
"dw": {},
"windows": {
"0x6f413df0": {
"kind": "e8",
"after": "8b4dfc463bf372c85b5e5f8b",
"prev": [
"0x6f413dee",
"push 1"
],
"host": "0x6f413d30",
"how": "known"
},
"0x6f413f1f": {
"kind": "e8",
"after": "463bb3b002000072c55e5b5f",
"prev": [
"0x6f413f1d",
"push 1"
],
"host": "0x6f413e80",
"how": "known"
},
"0x6f413fbd": {
"kind": "e8",
"after": "463bb3b002000072c55e5b5f",
"prev": [
"0x6f413fbb",
"push 1"
],
"host": "0x6f413f40",
"how": "known"
},
"0x6f415139": {
"kind": "e8",
"after": "538bd68bcfe8184cf4ff5f5e",
"prev": [
"0x6f415137",
"mov ecx, edi"
],
"host": "0x6f415100",
"how": "outermost"
},
"0x6f4151a0": {
"kind": "e8",
"after": "ff75fc8bd38bcee8af4bf4ff",
"prev": [
"0x6f41519e",
"mov ecx, esi"
],
"host": "0x6f415150",
"how": "outermost"
},
"0x6f506b5a": {
"kind": "e8",
"after": "5f5e5b5dc20800cccccccccc",
"prev": [
"0x6f506b58",
"mov ecx, edi"
],
"host": "0x6f506b10",
"how": "outermost"
},
"0x6f50ce39": {
"kind": "e8",
"after": "8b450883c7044b75b95f5e5b",
"prev": [
"0x6f50ce37",
"push 1"
],
"host": "0x6f50cdc0",
"how": "outermost"
},
"0x6f50ce94": {
"kind": "e8",
"after": "5e5b8be55dc20800cccccccc",
"prev": [
"0x6f50ce92",
"mov ecx, ebx"
],
"host": "0x6f50cdc0",
"how": "outermost"
},
"0x6f5da55a": {
"kind": "e8",
"after": "5f5e5b5dc20800cccccccccc",
"prev": [
"0x6f5da558",
"mov ecx, edi"
],
"host": "0x6f5da510",
"how": "outermost"
}
}
},
"0x6f392790": {
"e8": [
"0x6f34f219"
],
"e9": [],
"dw": {},
"windows": {
"0x6f34f219": {
"kind": "e8",
"after": "5f5e5dc20400cccccccccccc",
"prev": [
"0x6f34f217",
"mov ecx, eax"
],
"host": "0x6f34f1a0",
"how": "known"
}
}
},
"0x6f3daed0": {
"e8": [
"0x6f3df3e7",
"0x6f40633c"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3df3e7": {
"kind": "e8",
"after": "85c00f849e000000ff750c8b",
"prev": [
"0x6f3df3e4",
"mov ecx, dword ptr [ebp + 8]"
],
"host": "0x6f3df340",
"how": "known"
},
"0x6f40633c": {
"kind": "e8",
"after": "85c075138b4df464890d0000",
"prev": [
"0x6f406339",
"mov ecx, dword ptr [esi + 8]"
],
"host": "0x6f406310",
"how": "outermost"
}
}
},
"0x6f3db030": {
"e8": [
"0x6f405313",
"0x6f407a2d",
"0x6f40bd7a"
],
"e9": [],
"dw": {},
"windows": {
"0x6f405313": {
"kind": "e8",
"after": "5f5e8be55dc204006a006a00",
"prev": [
"0x6f405311",
"mov ecx, edi"
],
"host": "0x6f405270",
"how": "known"
},
"0x6f407a2d": {
"kind": "e8",
"after": "e9e40000006a008bcfe830d8",
"prev": [
"0x6f407a2b",
"mov ecx, edi"
],
"host": "0x6f407960",
"how": "outermost"
},
"0x6f40bd7a": {
"kind": "e8",
"after": "5f5e5b8be55dc20c00bf0100",
"prev": [
"0x6f40bd78",
"mov ecx, ebx"
],
"host": "0x6f40bc30",
"how": "known"
}
}
},
"0x6f3dc700": {
"e8": [
"0x6f3dac2e",
"0x6f3df4f2"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3dac2e": {
"kind": "e8",
"after": "85c00f85ea010000ff77308b",
"prev": [
"0x6f3dac2b",
"mov dword ptr [ebp + 8], esi"
],
"host": "0x6f3dac10",
"how": "known"
},
"0x6f3df4f2": {
"kind": "e8",
"after": "8bf885ff759a8b4b30e85b34",
"prev": [
"0x6f3df4f1",
"push edi"
],
"host": "0x6f3df340",
"how": "known"
}
}
},
"0x6f3dd040": {
"e8": [
"0x6f3e01fe",
"0x6f3f918d",
"0x6f404c10",
"0x6f413887",
"0x6f4164c3"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3e01fe": {
"kind": "e8",
"after": "85c00f84ce00000081ff4700",
"prev": [
"0x6f3e01fd",
"push edi"
],
"host": "0x6f3e00c0",
"how": "known"
},
"0x6f3f918d": {
"kind": "e8",
"after": "85c075075e8be55dc20c008b",
"prev": [
"0x6f3f918a",
"push dword ptr [ebp + 8]"
],
"host": "0x6f3f9170",
"how": "known"
},
"0x6f404c10": {
"kind": "e8",
"after": "85c074508b463085c075078b",
"prev": [
"0x6f404c0e",
"mov ecx, esi"
],
"host": "0x6f404b90",
"how": "known"
},
"0x6f413887": {
"kind": "e8",
"after": "85c0746a8b4d0c33d2e8c6f9",
"prev": [
"0x6f413886",
"push eax"
],
"host": "0x6f413760",
"how": "known"
},
"0x6f4164c3": {
"kind": "e8",
"after": "85c00f846f0100008b473085",
"prev": [
"0x6f4164c1",
"mov ecx, edi"
],
"host": "0x6f416400",
"how": "known"
}
}
},
"0x6f3dd0e0": {
"e8": [
"0x6f3ef534",
"0x6f3ef557",
"0x6f3ef62c",
"0x6f3fa147",
"0x6f40c139"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3ef534": {
"kind": "e8",
"after": "85c00f84860000008bcbe808",
"prev": [
"0x6f3ef532",
"mov ecx, ebx"
],
"host": "0x6f3ef470",
"how": "outermost"
},
"0x6f3ef557": {
"kind": "e8",
"after": "85c0741d8b43348bcb8945ec",
"prev": [
"0x6f3ef555",
"mov ecx, ebx"
],
"host": "0x6f3ef470",
"how": "outermost"
},
"0x6f3ef62c": {
"kind": "e8",
"after": "85c074088bce57e873560200",
"prev": [
"0x6f3ef62a",
"je 0x6f3ef637"
],
"host": "0x6f3ef5f0",
"how": "ccpad"
},
"0x6f3fa147": {
"kind": "e8",
"after": "85c074d18d4dc0e818d72900",
"prev": [
"0x6f3fa145",
"mov ecx, esi"
],
"host": "0x6f3fa010",
"how": "outermost"
},
"0x6f40c139": {
"kind": "e8",
"after": "85c074d68d4db8e826b72800",
"prev": [
"0x6f40c137",
"je 0x6f40c170"
],
"host": "0x6f40c050",
"how": "known"
}
}
},
"0x6f3ede30": {
"e8": [
"0x6f514e96",
"0x6f61407d",
"0x6f61fb54",
"0x6f62eadc"
],
"e9": [],
"dw": {},
"windows": {
"0x6f514e96": {
"kind": "e8",
"after": "8b078bcfff90840000005f5e",
"prev": [
"0x6f514e95",
"push eax"
],
"host": "0x6f514df0",
"how": "outermost"
},
"0x6f61407d": {
"kind": "e8",
"after": "8b86d80000008d8ed4000000",
"prev": [
"0x6f61407c",
"push eax"
],
"host": "0x6f614030",
"how": "outermost"
},
"0x6f61fb54": {
"kind": "e8",
"after": "8b5d1085db74338b53108b4b",
"prev": [
"0x6f61fb53",
"push eax"
],
"host": "0x6f61fb10",
"how": "outermost"
},
"0x6f62eadc": {
"kind": "e8",
"after": "f74720008000008b73308975",
"prev": [
"0x6f62eadb",
"push eax"
],
"host": "0x6f62e960",
"how": "known"
}
}
},
"0x6f3ee470": {
"e8": [
"0x6f3ef12d",
"0x6f400752"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3ef12d": {
"kind": "e8",
"after": "f68748020000807409814e20",
"prev": [
"0x6f3ef12b",
"push 1"
],
"host": "0x6f3ef110",
"how": "outermost"
},
"0x6f400752": {
"kind": "e8",
"after": "6a258bcee8606f27008b068b",
"prev": [
"0x6f400750",
"mov ecx, edi"
],
"host": "0x6f400710",
"how": "known"
}
}
},
"0x6f3f8600": {
"e8": [
"0x6f416549"
],
"e9": [],
"dw": {},
"windows": {
"0x6f416549": {
"kind": "e8",
"after": "8b8dd4feffff33d2e80506f1",
"prev": [
"0x6f416547",
"mov ecx, ebx"
],
"host": "0x6f416400",
"how": "known"
}
}
},
"0x6f3f8660": {
"e8": [
"0x6f41575e",
"0x6f41691d"
],
"e9": [],
"dw": {},
"windows": {
"0x6f41575e": {
"kind": "e8",
"after": "8b8d78feffff33d2e8f013f1",
"prev": [
"0x6f41575c",
"mov ecx, esi"
],
"host": "0x6f4156c0",
"how": "known"
},
"0x6f41691d": {
"kind": "e8",
"after": "8bb5d4feffff33d28bcee82f",
"prev": [
"0x6f41691b",
"mov ecx, edi"
],
"host": "0x6f416860",
"how": "known"
}
}
},
"0x6f3f9420": {
"e8": [
"0x6f4157f7",
"0x6f4163a7",
"0x6f416b19",
"0x6f416c79",
"0x6f416d84",
"0x6f416fd3"
],
"e9": [],
"dw": {},
"windows": {
"0x6f4157f7": {
"kind": "e8",
"after": "6a006a006a00eb1c8b8d78fe",
"prev": [
"0x6f4157f1",
"lea ecx, [ebp - 0x84]"
],
"host": "0x6f4156c0",
"how": "known"
},
"0x6f4163a7": {
"kind": "e8",
"after": "6a006a006a00ffb578ffffff",
"prev": [
"0x6f4163a1",
"lea ecx, [ebp - 0x84]"
],
"host": "0x6f4162d0",
"how": "outermost"
},
"0x6f416b19": {
"kind": "e8",
"after": "33db33c0eb96cccccccccccc",
"prev": [
"0x6f416b13",
"lea ecx, [ebp - 0x84]"
],
"host": "0x6f4169e0",
"how": "outermost"
},
"0x6f416c79": {
"kind": "e8",
"after": "33db33c0eb91cccccccccccc",
"prev": [
"0x6f416c73",
"lea ecx, [ebp - 0x84]"
],
"host": "0x6f416b30",
"how": "outermost"
},
"0x6f416d84": {
"kind": "e8",
"after": "33c033c933d2eb2768800000",
"prev": [
"0x6f416d7e",
"lea ecx, [ebp - 0x84]"
],
"host": "0x6f416c90",
"how": "outermost"
},
"0x6f416fd3": {
"kind": "e8",
"after": "33c033c933d2eb2768800000",
"prev": [
"0x6f416fcd",
"lea ecx, [ebp - 0x84]"
],
"host": "0x6f416c90",
"how": "outermost"
}
}
},
"0x6f3f9ea0": {
"e8": [
"0x6f3ef58b",
"0x6f3fa118",
"0x6f3fa13c",
"0x6f40c10f",
"0x6f40c12e"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3ef58b": {
"kind": "e8",
"after": "8d45d08bcb50e835580200eb",
"prev": [
"0x6f3ef58a",
"push eax"
],
"host": "0x6f3ef470",
"how": "outermost"
},
"0x6f3fa118": {
"kind": "e8",
"after": "85c0740b8b45d08945d88b45",
"prev": [
"0x6f3fa117",
"push eax"
],
"host": "0x6f3fa010",
"how": "outermost"
},
"0x6f3fa13c": {
"kind": "e8",
"after": "85c0744c8bcee8942ffeff85",
"prev": [
"0x6f3fa13b",
"push eax"
],
"host": "0x6f3fa010",
"how": "outermost"
},
"0x6f40c10f": {
"kind": "e8",
"after": "85c074748d45b88bce50ff75",
"prev": [
"0x6f40c10e",
"push eax"
],
"host": "0x6f40c050",
"how": "known"
},
"0x6f40c12e": {
"kind": "e8",
"after": "8bce85c07437e8a20ffdff85",
"prev": [
"0x6f40c12d",
"push eax"
],
"host": "0x6f40c050",
"how": "known"
}
}
},
"0x6f3fa2f0": {
"e8": [
"0x6f3ef4a6",
"0x6f3fa2c3",
"0x6f40c08d"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3ef4a6": {
"kind": "e8",
"after": "33f68945f08975e88975fc85",
"prev": [
"0x6f3ef4a3",
"mov dword ptr [ebp - 0x14], edi"
],
"host": "0x6f3ef470",
"how": "outermost"
},
"0x6f3fa2c3": {
"kind": "e8",
"after": "8b4df464890d00000000595f",
"prev": [
"0x6f3fa2c1",
"mov ecx, edi"
],
"host": "0x6f3fa1f0",
"how": "outermost"
},
"0x6f40c08d": {
"kind": "e8",
"after": "8bf83bfb0f8407010000578d",
"prev": [
"0x6f40c08b",
"mov ebx, eax"
],
"host": "0x6f40c050",
"how": "known"
}
}
},
"0x6f3faab0": {
"e8": [
"0x6f41574c"
],
"e9": [],
"dw": {},
"windows": {
"0x6f41574c": {
"kind": "e8",
"after": "68800000008d957cffffff8b",
"prev": [
"0x6f41574a",
"mov ecx, esi"
],
"host": "0x6f4156c0",
"how": "known"
}
}
},
"0x6f3fab20": {
"e8": [
"0x6f41653d"
],
"e9": [],
"dw": {},
"windows": {
"0x6f41653d": {
"kind": "e8",
"after": "6a208d55dc8bcbe8b220feff",
"prev": [
"0x6f41653b",
"mov ecx, ebx"
],
"host": "0x6f416400",
"how": "known"
}
}
},
"0x6f3fab90": {
"e8": [
"0x6f416911"
],
"e9": [],
"dw": {},
"windows": {
"0x6f416911": {
"kind": "e8",
"after": "6a208d55dc8bcfe83e1dfeff",
"prev": [
"0x6f416910",
"push edi"
],
"host": "0x6f416860",
"how": "known"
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
"0x6f3fc4e0": {
"e8": [
"0x6f3dac41",
"0x6f3df534"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3dac41": {
"kind": "e8",
"after": "85c00f84d70100008b733085",
"prev": [
"0x6f3dac40",
"push esi"
],
"host": "0x6f3dac10",
"how": "known"
},
"0x6f3df534": {
"kind": "e8",
"after": "85c075088d7803e952ffffff",
"prev": [
"0x6f3df533",
"push ebx"
],
"host": "0x6f3df340",
"how": "known"
}
}
},
"0x6f400020": {
"e8": [
"0x6f3e0111",
"0x6f8a0021"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3e0111": {
"kind": "e8",
"after": "33f68945e48975e08975fc39",
"prev": [
"0x6f3e010e",
"mov dword ptr [ebp - 0x14], eax"
],
"host": "0x6f3e00c0",
"how": "known"
},
"0x6f8a0021": {
"kind": "e8",
"after": "85c00f849900000085f6742a",
"prev": [
"0x6f8a001f",
"mov ecx, ebx"
],
"host": "0x6f89fef0",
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
"0x6f404da0": {
"e8": [
"0x6f4057a2",
"0x6f405832"
],
"e9": [],
"dw": {},
"windows": {
"0x6f4057a2": {
"kind": "e8",
"after": "8bf88b0fc745fc0000000085",
"prev": [
"0x6f4057a1",
"push eax"
],
"host": "0x6f405770",
"how": "known"
},
"0x6f405832": {
"kind": "e8",
"after": "8bf88b0fc745fc0000000085",
"prev": [
"0x6f405831",
"push eax"
],
"host": "0x6f405800",
"how": "known"
}
}
},
"0x6f40c1c0": {
"e8": [
"0x6f40c121"
],
"e9": [],
"dw": {},
"windows": {
"0x6f40c121": {
"kind": "e8",
"after": "eb648d45b88bce50e86dddfe",
"prev": [
"0x6f40c11e",
"push dword ptr [ebp + 8]"
],
"host": "0x6f40c050",
"how": "known"
}
}
},
"0x6f40c220": {
"e8": [
"0x6f40c187"
],
"e9": [],
"dw": {},
"windows": {
"0x6f40c187": {
"kind": "e8",
"after": "8b4df0c745fcffffffff85c9",
"prev": [
"0x6f40c184",
"push dword ptr [ebp + 8]"
],
"host": "0x6f40c050",
"how": "known"
}
}
},
"0x6f40c260": {
"e8": [
"0x6f40c101",
"0x6f40c154"
],
"e9": [],
"dw": {},
"windows": {
"0x6f40c101": {
"kind": "e8",
"after": "e9810000008d45b850e88cdd",
"prev": [
"0x6f40c0fe",
"push dword ptr [ebp + 8]"
],
"host": "0x6f40c050",
"how": "known"
},
"0x6f40c154": {
"kind": "e8",
"after": "eb318b46348945ec8b462c89",
"prev": [
"0x6f40c151",
"push dword ptr [ebp + 8]"
],
"host": "0x6f40c050",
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
"0x6f413110": {
"e8": [
"0x6f413771",
"0x6f413aac",
"0x6f413b04",
"0x6f5069ae",
"0x6f59022c",
"0x6f5902e7"
],
"e9": [],
"dw": {
".rdata": [
"0x6f99cac8",
"0x6f99d024",
"0x6f99d388",
"0x6f9a9f28",
"0x6f9d839c",
"0x6fa177b4"
]
},
"windows": {
"0x6f413771": {
"kind": "e8",
"after": "85ff0f858d0100008b463053",
"prev": [
"0x6f413770",
"push edi"
],
"host": "0x6f413760",
"how": "known"
},
"0x6f413aac": {
"kind": "e8",
"after": "8b463085c075078bcee82150",
"prev": [
"0x6f413aa9",
"push dword ptr [ebp + 8]"
],
"host": "0x6f413aa0",
"how": "outermost"
},
"0x6f413b04": {
"kind": "e8",
"after": "85f60f85060100008b038bcb",
"prev": [
"0x6f413b01",
"mov dword ptr [ebp - 8], ebx"
],
"host": "0x6f413af0",
"how": "known"
},
"0x6f5069ae": {
"kind": "e8",
"after": "85f60f85b90000008b353842",
"prev": [
"0x6f5069ad",
"push esi"
],
"host": "0x6f5069a0",
"how": "outermost"
},
"0x6f59022c": {
"kind": "e8",
"after": "8b463085c075078bcee8a188",
"prev": [
"0x6f590229",
"push dword ptr [ebp + 8]"
],
"host": "0x6f590220",
"how": "outermost"
},
"0x6f5902e7": {
"kind": "e8",
"after": "837d0800750f8b078bcf6a01",
"prev": [
"0x6f5902e4",
"push dword ptr [ebp + 8]"
],
"host": "0x6f5902c0",
"how": "outermost"
}
}
},
"0x6f4152a0": {
"e8": [
"0x6f416601"
],
"e9": [],
"dw": {},
"windows": {
"0x6f416601": {
"kind": "e8",
"after": "5b5f5e8b4dfc33cde812ab35",
"prev": [
"0x6f4165ff",
"mov ecx, edi"
],
"host": "0x6f416400",
"how": "known"
}
}
},
"0x6f415850": {
"e8": [
"0x6f416642",
"0x6f416741",
"0x6f41688c",
"0x6f59068f"
],
"e9": [],
"dw": {
".rdata": [
"0x6f99cba0",
"0x6f99d0fc",
"0x6f99d460",
"0x6f9aa000",
"0x6f9ab418",
"0x6f9d8474",
"0x6f9ea3f8",
"0x6f9ea75c",
"0x6f9eaac0",
"0x6f9eae24",
"0x6f9eb188",
"0x6f9eb4ec",
"0x6f9eb850",
"0x6fa1788c"
]
},
"windows": {
"0x6f416642": {
"kind": "e8",
"after": "8b4dfc5b5f33cd5ee8d1aa35",
"prev": [
"0x6f416640",
"mov ecx, edi"
],
"host": "0x6f416400",
"how": "known"
},
"0x6f416741": {
"kind": "e8",
"after": "5f5b8b4dfc33cde8d3a93500",
"prev": [
"0x6f41673f",
"mov ecx, edi"
],
"host": "0x6f4166d0",
"how": "outermost"
},
"0x6f41688c": {
"kind": "e8",
"after": "5e5b8b4dfc33cde888a83500",
"prev": [
"0x6f41688b",
"push ebx"
],
"host": "0x6f416860",
"how": "known"
},
"0x6f59068f": {
"kind": "e8",
"after": "8b4dfc5f33cd5be8850a1e00",
"prev": [
"0x6f59068d",
"mov ecx, ebx"
],
"host": "0x6f590530",
"how": "outermost"
}
}
},
"0x6f4177c0": {
"e8": [
"0x6f416627"
],
"e9": [],
"dw": {},
"windows": {
"0x6f416627": {
"kind": "e8",
"after": "5b5f5e8b4dfc33cde8ecaa35",
"prev": [
"0x6f416625",
"mov ecx, edi"
],
"host": "0x6f416400",
"how": "known"
}
}
},
"0x6f46f290": {
"e8": [
"0x6f52f4b2",
"0x6f571020",
"0x6f5bb9cc",
"0x6f6065a4",
"0x6f62ed83"
],
"e9": [],
"dw": {},
"windows": {
"0x6f52f4b2": {
"kind": "e8",
"after": "6a016a018bcee8deaaebff5f",
"prev": [
"0x6f52f4b0",
"mov ecx, edi"
],
"host": "0x6f52f3e0",
"how": "known"
},
"0x6f571020": {
"kind": "e8",
"after": "6a008bcfe842e2efff6a016a",
"prev": [
"0x6f57101e",
"mov ecx, edi"
],
"host": "0x6f570f20",
"how": "known"
},
"0x6f5bb9cc": {
"kind": "e8",
"after": "6a008bcfe89638ebff6a016a",
"prev": [
"0x6f5bb9ca",
"mov ecx, edi"
],
"host": "0x6f5bb9a0",
"how": "known"
},
"0x6f6065a4": {
"kind": "e8",
"after": "8b4dfc6a01e8bd8ce6ff6a01",
"prev": [
"0x6f6065a2",
"push 1"
],
"host": "0x6f606560",
"how": "known"
},
"0x6f62ed83": {
"kind": "e8",
"after": "0fb747228bcff7d06a0183e0",
"prev": [
"0x6f62ed82",
"push eax"
],
"host": "0x6f62e960",
"how": "known"
}
}
},
"0x6f46f2d0": {
"e8": [
"0x6f3ef148",
"0x6f40bd34",
"0x6f419166",
"0x6f47155b",
"0x6f4e2c96",
"0x6f4e2cd2",
"0x6f531453",
"0x6f56f633",
"0x6f58b94a",
"0x6f5bbca3",
"0x6f5ca5a1",
"0x6f624502",
"0x6f624a5f"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3ef148": {
"kind": "e8",
"after": "6a016a008bcee868f2ffff6a",
"prev": [
"0x6f3ef146",
"mov ecx, edi"
],
"host": "0x6f3ef110",
"how": "outermost"
},
"0x6f40bd34": {
"kind": "e8",
"after": "6a016a008bcbe87c26feff6a",
"prev": [
"0x6f40bd32",
"mov ecx, edi"
],
"host": "0x6f40bc30",
"how": "known"
},
"0x6f419166": {
"kind": "e8",
"after": "6a016a008bcee84a52fdff6a",
"prev": [
"0x6f419164",
"mov ecx, edi"
],
"host": "0x6f4190a0",
"how": "outermost"
},
"0x6f47155b": {
"kind": "e8",
"after": "6a016a006a006a008bcee811",
"prev": [
"0x6f471559",
"mov ecx, esi"
],
"host": "0x6f471540",
"how": "outermost"
},
"0x6f4e2c96": {
"kind": "e8",
"after": "6a006a006a016a018bcfe8d6",
"prev": [
"0x6f4e2c94",
"mov ecx, edi"
],
"host": "0x6f4e2c00",
"how": "outermost"
},
"0x6f4e2cd2": {
"kind": "e8",
"after": "8b4dfc57e8a0ac17008bcfe8",
"prev": [
"0x6f4e2cd0",
"mov ecx, edi"
],
"host": "0x6f4e2c00",
"how": "outermost"
},
"0x6f531453": {
"kind": "e8",
"after": "8b87f00100008b9ff8010000",
"prev": [
"0x6f531451",
"mov ecx, edi"
],
"host": "0x6f531410",
"how": "outermost"
},
"0x6f56f633": {
"kind": "e8",
"after": "6a008bcee8affceffff64722",
"prev": [
"0x6f56f631",
"mov ecx, esi"
],
"host": "0x6f56f570",
"how": "outermost"
},
"0x6f58b94a": {
"kind": "e8",
"after": "6a016a008bcbe8662ae6ff6a",
"prev": [
"0x6f58b948",
"mov ecx, edi"
],
"host": "0x6f58b840",
"how": "outermost"
},
"0x6f5bbca3": {
"kind": "e8",
"after": "6affffb6040100008bcfe869",
"prev": [
"0x6f5bbca1",
"push 0"
],
"host": "0x6f5bbbf0",
"how": "outermost"
},
"0x6f5ca5a1": {
"kind": "e8",
"after": "6a008bcfe8414deaff6a006a",
"prev": [
"0x6f5ca59f",
"mov ecx, edi"
],
"host": "0x6f5ca570",
"how": "outermost"
},
"0x6f624502": {
"kind": "e8",
"after": "0fb747228bcb6a006a00f7d0",
"prev": [
"0x6f624501",
"push eax"
],
"host": "0x6f624090",
"how": "outermost"
},
"0x6f624a5f": {
"kind": "e8",
"after": "8b4dfc6a01e882a8e4ff8b4d",
"prev": [
"0x6f624a5d",
"push 1"
],
"host": "0x6f624a20",
"how": "outermost"
}
}
},
"0x6f471600": {
"e8": [
"0x6f3ee7ff",
"0x6f49ade6",
"0x6f4aea54",
"0x6f4aeddf",
"0x6f4ecf12",
"0x6f5708cc",
"0x6f570922",
"0x6f57098a",
"0x6f570f7f",
"0x6f5bb62c",
"0x6f5bb98c",
"0x6f5ccefe",
"0x6f5d6c19",
"0x6f603c2f",
"0x6f603c94",
"0x6f603d4a",
"0x6f610898",
"0x6f610a3d",
"0x6f613d00",
"0x6f6144d0",
"0x6f624f40"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3ee7ff": {
"kind": "e8",
"after": "8bcbe855fd07008bcfe84efc",
"prev": [
"0x6f3ee7fd",
"mov ecx, ebx"
],
"host": "0x6f3ee6f0",
"how": "outermost"
},
"0x6f49ade6": {
"kind": "e8",
"after": "8b87d00000008d8fcc000000",
"prev": [
"0x6f49ade4",
"mov ecx, esi"
],
"host": "0x6f49adc0",
"how": "ccpad"
},
"0x6f4aea54": {
"kind": "e8",
"after": "6aff8bcfe89eb61c008b078b",
"prev": [
"0x6f4aea52",
"mov ecx, edi"
],
"host": "0x6f4ae9f0",
"how": "outermost"
},
"0x6f4aeddf": {
"kind": "e8",
"after": "f74720000400008bce6a0174",
"prev": [
"0x6f4aeddd",
"mov ecx, esi"
],
"host": "0x6f4aedc0",
"how": "ccpad"
},
"0x6f4ecf12": {
"kind": "e8",
"after": "816620ffffff7f8bcee83b79",
"prev": [
"0x6f4ecf10",
"push 1"
],
"host": "0x6f4ece60",
"how": "outermost"
},
"0x6f5708cc": {
"kind": "e8",
"after": "5f8bce5ee986fff9ffcccccc",
"prev": [
"0x6f5708ca",
"mov ecx, edi"
],
"host": "0x6f570890",
"how": "outermost"
},
"0x6f570922": {
"kind": "e8",
"after": "f7465c0001000075296a016a",
"prev": [
"0x6f570920",
"mov ecx, esi"
],
"host": "0x6f5708f0",
"how": "ccpad"
},
"0x6f57098a": {
"kind": "e8",
"after": "5ec3cccccccccccccccccccc",
"prev": [
"0x6f570988",
"mov ecx, eax"
],
"host": "0x6f570960",
"how": "outermost"
},
"0x6f570f7f": {
"kind": "e8",
"after": "6a006a006a006a008bcfe8ed",
"prev": [
"0x6f570f7d",
"mov ecx, edi"
],
"host": "0x6f570f20",
"how": "known"
},
"0x6f5bb62c": {
"kind": "e8",
"after": "6a018bcbe8565febff6a006a",
"prev": [
"0x6f5bb62a",
"mov ecx, ebx"
],
"host": "0x6f5bb560",
"how": "outermost"
},
"0x6f5bb98c": {
"kind": "e8",
"after": "5ec3cccccccccccccccccccc",
"prev": [
"0x6f5bb98a",
"mov ecx, esi"
],
"host": "0x6f5bb970",
"how": "ccpad"
},
"0x6f5ccefe": {
"kind": "e8",
"after": "6a018bcbe88446eaff6a006a",
"prev": [
"0x6f5ccefc",
"mov ecx, ebx"
],
"host": "0x6f5cce70",
"how": "outermost"
},
"0x6f5d6c19": {
"kind": "e8",
"after": "5f5e8be55dc3cccccccccccc",
"prev": [
"0x6f5d6c17",
"mov ecx, edi"
],
"host": "0x6f5d6b70",
"how": "outermost"
},
"0x6f603c2f": {
"kind": "e8",
"after": "6a018bcfe853d9e6ff8d4e78",
"prev": [
"0x6f603c2d",
"push 1"
],
"host": "0x6f603bf0",
"how": "outermost"
},
"0x6f603c94": {
"kind": "e8",
"after": "6a018bcfe8eed8e6ff8b4630",
"prev": [
"0x6f603c92",
"mov ecx, edi"
],
"host": "0x6f603c60",
"how": "outermost"
},
"0x6f603d4a": {
"kind": "e8",
"after": "5ec3cccccccccccccccccccc",
"prev": [
"0x6f603d48",
"mov ecx, eax"
],
"host": "0x6f603d30",
"how": "outermost"
},
"0x6f610898": {
"kind": "e8",
"after": "8b378d45fc508bcfff963001",
"prev": [
"0x6f610896",
"mov ecx, edi"
],
"host": "0x6f610880",
"how": "outermost"
},
"0x6f610a3d": {
"kind": "e8",
"after": "8b338d45f8508bcbff963001",
"prev": [
"0x6f610a3b",
"mov ecx, ebx"
],
"host": "0x6f610a10",
"how": "outermost"
},
"0x6f613d00": {
"kind": "e8",
"after": "c3ccccccccccccccccccccc3",
"prev": [
"0x6f613cfe",
"mov ecx, eax"
],
"host": "0x6f613cf0",
"how": "ccpad"
},
"0x6f6144d0": {
"kind": "e8",
"after": "8bcfe8846904005f8d8ee400",
"prev": [
"0x6f6144ce",
"mov ecx, edi"
],
"host": "0x6f614490",
"how": "outermost"
},
"0x6f624f40": {
"kind": "e8",
"after": "6a018bcbe842c6e4ff8b038b",
"prev": [
"0x6f624f3e",
"push 1"
],
"host": "0x6f624d60",
"how": "outermost"
}
}
},
"0x6f4f7ac0": {
"e8": [
"0x6f42f2d7",
"0x6f42f2e6",
"0x6f42f310",
"0x6f44024f",
"0x6f45169f",
"0x6f4658b5",
"0x6f4658c4",
"0x6f4658fa",
"0x6f5878c7",
"0x6f5889b5"
],
"e9": [],
"dw": {},
"windows": {
"0x6f42f2d7": {
"kind": "e8",
"after": "8bc8e80d27bfffff7070e8d5",
"prev": [
"0x6f42f2d0",
"mov dword ptr [ebp - 4], 1"
],
"host": "0x6f42f2a0",
"how": "outermost"
},
"0x6f42f2e6": {
"kind": "e8",
"after": "8bd08d4dc4e82b98c0ff6a01",
"prev": [
"0x6f42f2e3",
"push dword ptr [eax + 0x70]"
],
"host": "0x6f42f2a0",
"how": "outermost"
},
"0x6f42f310": {
"kind": "e8",
"after": "8b138bcb8bf8ff521c8bd78b",
"prev": [
"0x6f42f30e",
"je 0x6f42f330"
],
"host": "0x6f42f2a0",
"how": "outermost"
},
"0x6f44024f": {
"kind": "e8",
"after": "8b138bcb8bf0ff521c8bd68b",
"prev": [
"0x6f44024d",
"je 0x6f44026e"
],
"host": "0x6f440210",
"how": "outermost"
},
"0x6f45169f": {
"kind": "e8",
"after": "8b178bcf8bf0ff521c8bd68b",
"prev": [
"0x6f45169d",
"je 0x6f4516be"
],
"host": "0x6f451690",
"how": "outermost"
},
"0x6f4658b5": {
"kind": "e8",
"after": "8bc8e82fc1bbffff7070e8f7",
"prev": [
"0x6f4658b3",
"mov ebx, ecx"
],
"host": "0x6f4658a0",
"how": "outermost"
},
"0x6f4658c4": {
"kind": "e8",
"after": "8bd08d4dd0e84d32bdff33c9",
"prev": [
"0x6f4658c1",
"push dword ptr [eax + 0x70]"
],
"host": "0x6f4658a0",
"how": "outermost"
},
"0x6f4658fa": {
"kind": "e8",
"after": "8b178bcf8bf0ff521c8bd68b",
"prev": [
"0x6f4658f8",
"je 0x6f465919"
],
"host": "0x6f4658a0",
"how": "outermost"
},
"0x6f5878c7": {
"kind": "e8",
"after": "508bcee86c7beeff85c07408",
"prev": [
"0x6f5878c5",
"push 0"
],
"host": "0x6f587750",
"how": "known"
},
"0x6f5889b5": {
"kind": "e8",
"after": "508bcbe87e6aeeff85c07408",
"prev": [
"0x6f5889b3",
"push 0"
],
"host": "0x6f588800",
"how": "known"
}
}
},
"0x6f4f7b70": {
"e8": [
"0x6f4300a7",
"0x6f4300b6",
"0x6f4300e0",
"0x6f440cef",
"0x6f451cff",
"0x6f466465",
"0x6f466474",
"0x6f4664aa",
"0x6f524df0",
"0x6f52f445",
"0x6f53146f"
],
"e9": [],
"dw": {},
"windows": {
"0x6f4300a7": {
"kind": "e8",
"after": "8bc8e83d19bfffff7070e8b5",
"prev": [
"0x6f4300a0",
"mov dword ptr [ebp - 4], 1"
],
"host": "0x6f430070",
"how": "outermost"
},
"0x6f4300b6": {
"kind": "e8",
"after": "8bd08d4dc4e85b8ac0ff6a01",
"prev": [
"0x6f4300b3",
"push dword ptr [eax + 0x70]"
],
"host": "0x6f430070",
"how": "outermost"
},
"0x6f4300e0": {
"kind": "e8",
"after": "8b138bcb8bf8ff521c8bd78b",
"prev": [
"0x6f4300de",
"je 0x6f430100"
],
"host": "0x6f430070",
"how": "outermost"
},
"0x6f440cef": {
"kind": "e8",
"after": "8b138bcb8bf0ff521c8bd68b",
"prev": [
"0x6f440ced",
"je 0x6f440d0e"
],
"host": "0x6f440cb0",
"how": "outermost"
},
"0x6f451cff": {
"kind": "e8",
"after": "8b178bcf8bf0ff521c8bd68b",
"prev": [
"0x6f451cfd",
"je 0x6f451d1e"
],
"host": "0x6f451cf0",
"how": "outermost"
},
"0x6f466465": {
"kind": "e8",
"after": "8bc8e87fb5bbffff7070e8f7",
"prev": [
"0x6f466463",
"mov ebx, ecx"
],
"host": "0x6f466450",
"how": "outermost"
},
"0x6f466474": {
"kind": "e8",
"after": "8bd08d4dd0e89d26bdff33c9",
"prev": [
"0x6f466471",
"push dword ptr [eax + 0x70]"
],
"host": "0x6f466450",
"how": "outermost"
},
"0x6f4664aa": {
"kind": "e8",
"after": "8b178bcf8bf0ff521c8bd68b",
"prev": [
"0x6f4664a8",
"je 0x6f4664c9"
],
"host": "0x6f466450",
"how": "outermost"
},
"0x6f524df0": {
"kind": "e8",
"after": "3bf87511f6462020750b6a01",
"prev": [
"0x6f524dee",
"je 0x6f524dff"
],
"host": "0x6f524da0",
"how": "outermost"
},
"0x6f52f445": {
"kind": "e8",
"after": "508bcfe8eefff3ff8945f88b",
"prev": [
"0x6f52f442",
"mov dword ptr [ebp - 4], eax"
],
"host": "0x6f52f3e0",
"how": "known"
},
"0x6f53146f": {
"kind": "e8",
"after": "508bcfe8c4dff3ff8945f88b",
"prev": [
"0x6f53146c",
"mov dword ptr [ebp - 4], eax"
],
"host": "0x6f531410",
"how": "outermost"
}
}
},
"0x6f512980": {
"e8": [
"0x6f49c843",
"0x6f49c93b",
"0x6f49cb43",
"0x6f49cbf3",
"0x6f49d64c",
"0x6f580238",
"0x6f5802cf",
"0x6f5ca46d",
"0x6f5ca586",
"0x6f5cab08",
"0x6f5cada5",
"0x6f604d25",
"0x6f61f864",
"0x6f61fdf8"
],
"e9": [],
"dw": {},
"windows": {
"0x6f49c843": {
"kind": "e8",
"after": "568bcbe84018fdff5e5f5b8b",
"prev": [
"0x6f49c842",
"push ebx"
],
"host": "0x6f49c780",
"how": "outermost"
},
"0x6f49c93b": {
"kind": "e8",
"after": "568bcbe84817fdff5f5e5b8b",
"prev": [
"0x6f49c93a",
"push ebx"
],
"host": "0x6f49c890",
"how": "outermost"
},
"0x6f49cb43": {
"kind": "e8",
"after": "568bcfe84015fdff5f5e5b8b",
"prev": [
"0x6f49cb42",
"push edi"
],
"host": "0x6f49cab0",
"how": "outermost"
},
"0x6f49cbf3": {
"kind": "e8",
"after": "568bcfe89014fdff5f5e5b8b",
"prev": [
"0x6f49cbf2",
"push edi"
],
"host": "0x6f49cb60",
"how": "outermost"
},
"0x6f49d64c": {
"kind": "e8",
"after": "538bcee8370afdff5f5e8bc3",
"prev": [
"0x6f49d64b",
"push esi"
],
"host": "0x6f49d5e0",
"how": "outermost"
},
"0x6f580238": {
"kind": "e8",
"after": "8b87fc0000008d8ffc000000",
"prev": [
"0x6f580235",
"push dword ptr [ebp + 8]"
],
"host": "0x6f580210",
"how": "outermost"
},
"0x6f5802cf": {
"kind": "e8",
"after": "6a018bcee873deeeff6a006a",
"prev": [
"0x6f5802ce",
"push esi"
],
"host": "0x6f580260",
"how": "outermost"
},
"0x6f5ca46d": {
"kind": "e8",
"after": "e80991fcff8b168bd86aff68",
"prev": [
"0x6f5ca46c",
"push esi"
],
"host": "0x6f5ca450",
"how": "outermost"
},
"0x6f5ca586": {
"kind": "e8",
"after": "814e20000200008bce6a016a",
"prev": [
"0x6f5ca585",
"push edi"
],
"host": "0x6f5ca570",
"how": "outermost"
},
"0x6f5cab08": {
"kind": "e8",
"after": "8b068bceff90ec0000008983",
"prev": [
"0x6f5cab07",
"push edi"
],
"host": "0x6f5caaf0",
"how": "known"
},
"0x6f5cada5": {
"kind": "e8",
"after": "5e5dc21c00cc558bec56ff75",
"prev": [
"0x6f5cada2",
"push dword ptr [ebp + 8]"
],
"host": "0x6f5cad30",
"how": "outermost"
},
"0x6f604d25": {
"kind": "e8",
"after": "568bcbe85e93e6ff5f5e5b8b",
"prev": [
"0x6f604d24",
"push ebx"
],
"host": "0x6f604c60",
"how": "outermost"
},
"0x6f61f864": {
"kind": "e8",
"after": "8b4d086a00e88dbd04005dc2",
"prev": [
"0x6f61f861",
"push dword ptr [ebp + 8]"
],
"host": "0x6f61f850",
"how": "outermost"
},
"0x6f61fdf8": {
"kind": "e8",
"after": "8b068d4d20518bceff908403",
"prev": [
"0x6f61fdf7",
"push ebx"
],
"host": "0x6f61fde0",
"how": "outermost"
}
}
},
"0x6f52eef0": {
"e8": [
"0x6f4c74d8",
"0x6f52f48a",
"0x6f570fc7",
"0x6f5922e7"
],
"e9": [],
"dw": {},
"windows": {
"0x6f4c74d8": {
"kind": "e8",
"after": "5f5e5b5dc20800cccccccccc",
"prev": [
"0x6f4c74d6",
"mov ecx, esi"
],
"host": "0x6f4c7430",
"how": "outermost"
},
"0x6f52f48a": {
"kind": "e8",
"after": "8b4df85b85c9740e8b016a01",
"prev": [
"0x6f52f488",
"mov ecx, ebx"
],
"host": "0x6f52f3e0",
"how": "known"
},
"0x6f570fc7": {
"kind": "e8",
"after": "eb4e6a016a016a006a01686d",
"prev": [
"0x6f570fc5",
"mov ecx, ebx"
],
"host": "0x6f570f20",
"how": "known"
},
"0x6f5922e7": {
"kind": "e8",
"after": "5e5dc20800cccccccccccccc",
"prev": [
"0x6f5922e5",
"mov ecx, esi"
],
"host": "0x6f592280",
"how": "outermost"
}
}
},
"0x6f53b860": {
"e8": [
"0x6f3f91f7",
"0x6f3f92b8",
"0x6f404d28",
"0x6f417532",
"0x6f4ca4e5",
"0x6f4ca645",
"0x6f4ca745",
"0x6f502fd5",
"0x6f5031f5",
"0x6f5036f5",
"0x6f547d55",
"0x6f58c095",
"0x6f5952bf",
"0x6f5a2b6f",
"0x6f5d59e5",
"0x6f5d5ce5",
"0x6f608d2f",
"0x6f60d8ed",
"0x6f60d99a",
"0x6f629175",
"0x6f629315",
"0x6f88fe06"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3f91f7": {
"kind": "e8",
"after": "508bcfe83c62070085c07406",
"prev": [
"0x6f3f91f5",
"push 1"
],
"host": "0x6f3f9170",
"how": "known"
},
"0x6f3f92b8": {
"kind": "e8",
"after": "508bcfe87b61070085c07406",
"prev": [
"0x6f3f92b6",
"push 1"
],
"host": "0x6f3f9260",
"how": "known"
},
"0x6f404d28": {
"kind": "e8",
"after": "508bcfe80ba7060085c07406",
"prev": [
"0x6f404d26",
"push 1"
],
"host": "0x6f404cd0",
"how": "known"
},
"0x6f417532": {
"kind": "e8",
"after": "8b4df850e8007f05008bf885",
"prev": [
"0x6f417530",
"push 1"
],
"host": "0x6f4174b0",
"how": "outermost"
},
"0x6f4ca4e5": {
"kind": "e8",
"after": "8bd0b966726241e8ca63b6ff",
"prev": [
"0x6f4ca4e0",
"push 0x6fbe7f24"
],
"host": "0x6f4ca4e0",
"how": "ccpad"
},
"0x6f4ca645": {
"kind": "e8",
"after": "8bd0b972756241e86a62b6ff",
"prev": [
"0x6f4ca640",
"push 0x6fbe8284"
],
"host": "0x6f4ca640",
"how": "ccpad"
},
"0x6f4ca745": {
"kind": "e8",
"after": "8bd0b972634e41e86a61b6ff",
"prev": [
"0x6f4ca740",
"push 0x6fbe7aa4"
],
"host": "0x6f4ca740",
"how": "ccpad"
},
"0x6f502fd5": {
"kind": "e8",
"after": "8bd0b965766141e8dad8b2ff",
"prev": [
"0x6f502fd0",
"push 0x6fbe87c0"
],
"host": "0x6f502fd0",
"how": "ccpad"
},
"0x6f5031f5": {
"kind": "e8",
"after": "8bd0b976617241e8bad6b2ff",
"prev": [
"0x6f5031f0",
"push 0x6fbe8790"
],
"host": "0x6f5031f0",
"how": "ccpad"
},
"0x6f5036f5": {
"kind": "e8",
"after": "8bd0b96e747341e8bad1b2ff",
"prev": [
"0x6f5036f0",
"push 0x6fbe87a8"
],
"host": "0x6f5036f0",
"how": "ccpad"
},
"0x6f547d55": {
"kind": "e8",
"after": "8bd0b9756f6d41e85a8baeff",
"prev": [
"0x6f547d50",
"push 0x6fbe9664"
],
"host": "0x6f547d50",
"how": "ccpad"
},
"0x6f58c095": {
"kind": "e8",
"after": "8bd0b967724e41e81a48aaff",
"prev": [
"0x6f58c090",
"push 0x6fbea048"
],
"host": "0x6f58c090",
"how": "ccpad"
},
"0x6f5952bf": {
"kind": "e8",
"after": "8b138bcb8bf0ff521c8bd68b",
"prev": [
"0x6f5952bd",
"je 0x6f5952de"
],
"host": "0x6f595280",
"how": "outermost"
},
"0x6f5a2b6f": {
"kind": "e8",
"after": "8b178bcf8bf0ff521c8bd68b",
"prev": [
"0x6f5a2b6d",
"je 0x6f5a2b8e"
],
"host": "0x6f5a2b60",
"how": "outermost"
},
"0x6f5d59e5": {
"kind": "e8",
"after": "8bd0b966706341e8caaea5ff",
"prev": [
"0x6f5d59e0",
"push 0x6fbeaf04"
],
"host": "0x6f5d59e0",
"how": "ccpad"
},
"0x6f5d5ce5": {
"kind": "e8",
"after": "8bd0b966746541e8caaba5ff",
"prev": [
"0x6f5d5ce0",
"push 0x6fbeaeec"
],
"host": "0x6f5d5ce0",
"how": "ccpad"
},
"0x6f608d2f": {
"kind": "e8",
"after": "8b4d0850e80367e6ff85c074",
"prev": [
"0x6f608d2d",
"push 1"
],
"host": "0x6f608cf0",
"how": "outermost"
},
"0x6f60d8ed": {
"kind": "e8",
"after": "508bcbe8461be6ff85c07418",
"prev": [
"0x6f60d8eb",
"push 1"
],
"host": "0x6f60d860",
"how": "outermost"
},
"0x6f60d99a": {
"kind": "e8",
"after": "508bcfe8991ae6ff85c07407",
"prev": [
"0x6f60d998",
"push 1"
],
"host": "0x6f60d860",
"how": "outermost"
},
"0x6f629175": {
"kind": "e8",
"after": "8bd0b9656d4541e83a77a0ff",
"prev": [
"0x6f629170",
"push 0x6fbebce0"
],
"host": "0x6f629170",
"how": "ccpad"
},
"0x6f629315": {
"kind": "e8",
"after": "8bd0b978687041e89a75a0ff",
"prev": [
"0x6f629310",
"push 0x6fbebf50"
],
"host": "0x6f629310",
"how": "ccpad"
},
"0x6f88fe06": {
"kind": "e8",
"after": "508bcfe82df6bdff8bf085f6",
"prev": [
"0x6f88fe04",
"push 1"
],
"host": "0x6f88fdd0",
"how": "ccpad"
}
}
},
"0x6f54f080": {
"e8": [
"0x6f561ae4",
"0x6f588968"
],
"e9": [],
"dw": {},
"windows": {
"0x6f561ae4": {
"kind": "e8",
"after": "8bf88d45cc508bcf8b17ff92",
"prev": [
"0x6f561adf",
"call 0x6f3cdc00"
],
"host": "0x6f561aa0",
"how": "outermost"
},
"0x6f588968": {
"kind": "e8",
"after": "8bf08d45ac508bce8b16ff92",
"prev": [
"0x6f588965",
"mov dword ptr [ebp - 0x54], eax"
],
"host": "0x6f588800",
"how": "known"
}
}
},
"0x6f5903c0": {
"e8": [
"0x6f5878db",
"0x6f5889c9"
],
"e9": [],
"dw": {},
"windows": {
"0x6f5878db": {
"kind": "e8",
"after": "8b4df085c9740656e8f346e8",
"prev": [
"0x6f5878d9",
"mov ecx, eax"
],
"host": "0x6f587750",
"how": "known"
},
"0x6f5889c9": {
"kind": "e8",
"after": "8b4df485c9740653e80536e8",
"prev": [
"0x6f5889c7",
"mov ecx, eax"
],
"host": "0x6f588800",
"how": "known"
}
}
},
"0x6f5b3030": {
"e8": [
"0x6f5cb644",
"0x6f5d267d"
],
"e9": [],
"dw": {},
"windows": {
"0x6f5cb644": {
"kind": "e8",
"after": "5e5dc24400cccc558bec83ec",
"prev": [
"0x6f5cb642",
"mov ecx, esi"
],
"host": "0x6f5cb480",
"how": "outermost"
},
"0x6f5d267d": {
"kind": "e8",
"after": "b8010000005dc20400834920",
"prev": [
"0x6f5d267a",
"ret 4"
],
"host": "0x6f5d2640",
"how": "known"
}
}
},
"0x6f5b3100": {
"e8": [
"0x6f5d274f"
],
"e9": [],
"dw": {},
"windows": {
"0x6f5d274f": {
"kind": "e8",
"after": "b8010000005e5dc204003db0",
"prev": [
"0x6f5d274d",
"mov ecx, esi"
],
"host": "0x6f5d2640",
"how": "known"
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
"0x6f5bb8f0": {
"e8": [
"0x6f5bbb9b",
"0x6f5bbc60",
"0x6f5ca8e5",
"0x6f5cab77"
],
"e9": [],
"dw": {},
"windows": {
"0x6f5bbb9b": {
"kind": "e8",
"after": "8b038bcbff90440300008bcb",
"prev": [
"0x6f5bbb96",
"mov edx, 1"
],
"host": "0x6f5bbab0",
"how": "outermost"
},
"0x6f5bbc60": {
"kind": "e8",
"after": "8b8fec01000085c97420f746",
"prev": [
"0x6f5bbc5e",
"mov ecx, edi"
],
"host": "0x6f5bbbf0",
"how": "outermost"
},
"0x6f5ca8e5": {
"kind": "e8",
"after": "8b8bec01000085c97405e847",
"prev": [
"0x6f5ca8e2",
"mov dword ptr [ebp - 4], edi"
],
"host": "0x6f5ca8d0",
"how": "outermost"
},
"0x6f5cab77": {
"kind": "e8",
"after": "6affffb3040100008bcfe8d5",
"prev": [
"0x6f5cab75",
"mov ecx, edi"
],
"host": "0x6f5caaf0",
"how": "known"
}
}
},
"0x6f5d7740": {
"e8": [
"0x6f5d2661"
],
"e9": [],
"dw": {},
"windows": {
"0x6f5d2661": {
"kind": "e8",
"after": "b8010000005dc20400e8cc85",
"prev": [
"0x6f5d265a",
"jmp dword ptr [eax*4 + 0x6f5d26c4]"
],
"host": "0x6f5d2640",
"how": "known"
}
}
},
"0x6f5dac40": {
"e8": [
"0x6f5cb63d",
"0x6f5d266f"
],
"e9": [],
"dw": {},
"windows": {
"0x6f5cb63d": {
"kind": "e8",
"after": "8bcee8e779feff5e5dc24400",
"prev": [
"0x6f5cb63b",
"mov ecx, esi"
],
"host": "0x6f5cb480",
"how": "outermost"
},
"0x6f5d266f": {
"kind": "e8",
"after": "b8010000005dc20400e8ae09",
"prev": [
"0x6f5d266c",
"ret 4"
],
"host": "0x6f5d2640",
"how": "known"
}
}
},
"0x6f5dd040": {
"e8": [
"0x6f3ea056",
"0x6f524f82",
"0x6f540310",
"0x6f5ca8f4",
"0x6f5cab6e"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3ea056": {
"kind": "e8",
"after": "ff46408bcee8fba7ffffeb09",
"prev": [
"0x6f3ea054",
"je 0x6f3ea067"
],
"host": "0x6f3ea020",
"how": "ccpad"
},
"0x6f524f82": {
"kind": "e8",
"after": "eb096a016a00e80e50ecff8b",
"prev": [
"0x6f524f80",
"je 0x6f524f89"
],
"host": "0x6f524eb0",
"how": "outermost"
},
"0x6f540310": {
"kind": "e8",
"after": "eb096a016a00e8809ceaff6a",
"prev": [
"0x6f54030e",
"je 0x6f540317"
],
"host": "0x6f5400e0",
"how": "outermost"
},
"0x6f5ca8f4": {
"kind": "e8",
"after": "6affff75148bcfff751053e8",
"prev": [
"0x6f5ca8f2",
"je 0x6f5ca8f9"
],
"host": "0x6f5ca8d0",
"how": "outermost"
},
"0x6f5cab6e": {
"kind": "e8",
"after": "33d28bcfe8740dffff6affff",
"prev": [
"0x6f5cab6c",
"je 0x6f5cab73"
],
"host": "0x6f5caaf0",
"how": "known"
}
}
},
"0x6f633730": {
"e8": [
"0x6f624440",
"0x6f62edb6",
"0x6f63648a"
],
"e9": [],
"dw": {},
"windows": {
"0x6f624440": {
"kind": "e8",
"after": "eb398b078bcf6a006a006a00",
"prev": [
"0x6f62443e",
"mov ecx, ebx"
],
"host": "0x6f624090",
"how": "outermost"
},
"0x6f62edb6": {
"kind": "e8",
"after": "eb648b078bcf8bb7e0000000",
"prev": [
"0x6f62edb4",
"mov ecx, ebx"
],
"host": "0x6f62e960",
"how": "known"
},
"0x6f63648a": {
"kind": "e8",
"after": "8b4df464890d00000000595f",
"prev": [
"0x6f636488",
"mov ecx, edi"
],
"host": "0x6f6360d0",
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
"0x6f65c9d0": {
"e8": [
"0x6f46e107",
"0x6f47157a"
],
"e9": [],
"dw": {},
"windows": {
"0x6f46e107": {
"kind": "e8",
"after": "5ec3cccc558bec568bf1ff86",
"prev": [
"0x6f46e105",
"mov ecx, esi"
],
"host": "0x6f46e0b0",
"how": "known"
},
"0x6f47157a": {
"kind": "e8",
"after": "5ec3cccccccccccccccccccc",
"prev": [
"0x6f471578",
"mov ecx, esi"
],
"host": "0x6f471540",
"how": "outermost"
}
}
},
"0x6f66b210": {
"e8": [
"0x6f66b3a4"
],
"e9": [],
"dw": {},
"windows": {
"0x6f66b3a4": {
"kind": "e8",
"after": "85c07438f7435c0000000174",
"prev": [
"0x6f66b3a3",
"push edi"
],
"host": "0x6f66b260",
"how": "known"
}
}
},
"0x6f67c430": {
"e8": [
"0x6f3df489",
"0x6f413004",
"0x6f413d98",
"0x6f507986",
"0x6f51237a",
"0x6f5d1e60",
"0x6f5d1e6c"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3df489": {
"kind": "e8",
"after": "85c07545bfdd000000c745fc",
"prev": [
"0x6f3df487",
"mov ecx, ebx"
],
"host": "0x6f3df340",
"how": "known"
},
"0x6f413004": {
"kind": "e8",
"after": "85c00f84f30000008b038bcb",
"prev": [
"0x6f413002",
"mov ecx, eax"
],
"host": "0x6f412f90",
"how": "known"
},
"0x6f413d98": {
"kind": "e8",
"after": "eb08568bc8e88990fcff85c0",
"prev": [
"0x6f413d96",
"mov ecx, eax"
],
"host": "0x6f413d30",
"how": "known"
},
"0x6f507986": {
"kind": "e8",
"after": "85c07413f6462008750d8d4b",
"prev": [
"0x6f507984",
"mov ecx, esi"
],
"host": "0x6f507950",
"how": "outermost"
},
"0x6f51237a": {
"kind": "e8",
"after": "85c0753b8b777485f674348d",
"prev": [
"0x6f512378",
"mov ecx, eax"
],
"host": "0x6f512340",
"how": "ccpad"
},
"0x6f5d1e60": {
"kind": "e8",
"after": "ff75088bcb8bf0e8bfa50a00",
"prev": [
"0x6f5d1e5e",
"mov ecx, eax"
],
"host": "0x6f5d1d80",
"how": "outermost"
},
"0x6f5d1e6c": {
"kind": "e8",
"after": "3bc6e9820000003da0010d00",
"prev": [
"0x6f5d1e6a",
"mov esi, eax"
],
"host": "0x6f5d1d80",
"how": "outermost"
}
}
},
"0x6f6a10d0": {
"e8": [
"0x6f4c7383",
"0x6f5011d3",
"0x6f589aa3",
"0x6f589ae3",
"0x6f589b73",
"0x6f589b93",
"0x6f626b03",
"0x6f626bb3",
"0x6f6358b3",
"0x6f6bba74"
],
"e9": [],
"dw": {
".rdata": [
"0x6f9706d4",
"0x6f9a2c48",
"0x6f9a2d0c",
"0x6f9a3b78",
"0x6f9b0810",
"0x6f9b08dc",
"0x6f9b09b0",
"0x6f9b0a84",
"0x6f9b16d8",
"0x6f9b17b0",
"0x6f9b2ee4",
"0x6f9b3f7c",
"0x6f9c04d8",
"0x6f9c05c0",
"0x6f9c92c4",
"0x6f9ca444",
"0x6f9cd1ec",
"0x6f9cd2d4",
"0x6f9cd3c8",
"0x6f9cd4b0",
"0x6f9ce050",
"0x6f9ce138",
"0x6f9d94c8",
"0x6f9d9594",
"0x6f9d9f38",
"0x6f9da7c8",
"0x6f9db3dc",
"0x6f9dbcac",
"0x6f9e1d0c",
"0x6f9e24c8",
"0x6f9e6a88",
"0x6f9ebe8c",
"0x6f9ee464",
"0x6f9fc89c",
"0x6f9fd330",
"0x6f9fd418",
"0x6f9fdffc",
"0x6f9fe0e4",
"0x6f9ff330",
"0x6f9ff418",
"0x6f9ff84c",
"0x6f9ff934",
"0x6fa02a50",
"0x6fa02b2c",
"0x6fa05528",
"0x6fa05a50",
"0x6fa065a8",
"0x6fa0d008",
"0x6fa0d0e4",
"0x6fa0d8a4",
"0x6fa0d988",
"0x6fa0e174",
"0x6fa0e25c",
"0x6fa15550",
"0x6fa16044",
"0x6fa1a314",
"0x6fa1d134",
"0x6fa1dd44",
"0x6fa1f6c4",
"0x6fa22b88",
"0x6fa25464",
"0x6fa25574",
"0x6fa2cbb8",
"0x6fa2d420",
"0x6fa2e56c",
"0x6fa342f0",
"0x6fa443c0",
"0x6fa45b60",
"0x6fa48038",
"0x6fa505bc",
"0x6fa506fc"
]
},
"windows": {
"0x6f4c7383": {
"kind": "e8",
"after": "83bef800000000750be8ea19",
"prev": [
"0x6f4c7381",
"mov esi, ecx"
],
"host": "0x6f4c7380",
"how": "ccpad"
},
"0x6f5011d3": {
"kind": "e8",
"after": "83be080100000075108b068b",
"prev": [
"0x6f5011d1",
"mov esi, ecx"
],
"host": "0x6f5011d0",
"how": "ccpad"
},
"0x6f589aa3": {
"kind": "e8",
"after": "83be1001000000750be81a1f",
"prev": [
"0x6f589aa1",
"mov esi, ecx"
],
"host": "0x6f589aa0",
"how": "ccpad"
},
"0x6f589ae3": {
"kind": "e8",
"after": "83bef000000000751ee8baf2",
"prev": [
"0x6f589ae1",
"mov esi, ecx"
],
"host": "0x6f589ae0",
"how": "ccpad"
},
"0x6f589b73": {
"kind": "e8",
"after": "83be2401000000750be86a1c",
"prev": [
"0x6f589b71",
"mov esi, ecx"
],
"host": "0x6f589b70",
"how": "ccpad"
},
"0x6f589b93": {
"kind": "e8",
"after": "83be0001000000751ee80af2",
"prev": [
"0x6f589b91",
"mov esi, ecx"
],
"host": "0x6f589b90",
"how": "ccpad"
},
"0x6f626b03": {
"kind": "e8",
"after": "83bed800000000750ac786d8",
"prev": [
"0x6f626b01",
"mov esi, ecx"
],
"host": "0x6f626b00",
"how": "ccpad"
},
"0x6f626bb3": {
"kind": "e8",
"after": "83be1c01000000750be8da51",
"prev": [
"0x6f626bb1",
"mov esi, ecx"
],
"host": "0x6f626bb0",
"how": "ccpad"
},
"0x6f6358b3": {
"kind": "e8",
"after": "8b068bce5effa004010000cc",
"prev": null,
"host": null,
"how": "none"
},
"0x6f6bba74": {
"kind": "e8",
"after": "8b467c8d4e78230183f8ff75",
"prev": [
"0x6f6bba72",
"mov esi, ecx"
],
"host": "0x6f6bb9e0",
"how": "known"
}
}
},
"0x6f6bab20": {
"e8": [
"0x6f6bba1e"
],
"e9": [],
"dw": {},
"windows": {
"0x6f6bba1e": {
"kind": "e8",
"after": "b8010000005dc2040052e8de",
"prev": [
"0x6f6bba1d",
"push edx"
],
"host": "0x6f6bb9e0",
"how": "known"
}
}
},
"0x6f6bb810": {
"e8": [
"0x6f6bba2d"
],
"e9": [],
"dw": {},
"windows": {
"0x6f6bba2d": {
"kind": "e8",
"after": "b8010000005dc20400895508",
"prev": [
"0x6f6bba2c",
"push edx"
],
"host": "0x6f6bb9e0",
"how": "known"
}
}
},
"0x6f6bc6c0": {
"e8": [
"0x6f590ee9",
"0x6f6bb61d",
"0x6f6bba01",
"0x6f6bbb9a"
],
"e9": [],
"dw": {},
"windows": {
"0x6f590ee9": {
"kind": "e8",
"after": "6a006a005668c3010d00689c",
"prev": [
"0x6f590ee7",
"mov ecx, esi"
],
"host": "0x6f590e40",
"how": "outermost"
},
"0x6f6bb61d": {
"kind": "e8",
"after": "5e5dc22000cccccccccccccc",
"prev": [
"0x6f6bb61b",
"mov ecx, esi"
],
"host": "0x6f6bb570",
"how": "outermost"
},
"0x6f6bba01": {
"kind": "e8",
"after": "b8010000005dc20400e86c05",
"prev": [
"0x6f6bb9fa",
"jmp dword ptr [eax*4 + 0x6f6bba44]"
],
"host": "0x6f6bb9e0",
"how": "known"
},
"0x6f6bbb9a": {
"kind": "e8",
"after": "83bec800000000750d8b068b",
"prev": [
"0x6f6bbb98",
"mov ecx, esi"
],
"host": "0x6f6bbb70",
"how": "outermost"
}
}
}
},
"out3": {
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
"0x6f029ec0": {
"bytes": 155,
"insns": 41,
"boundary": "ret+cc(5)",
"head8": "a10c93b56f83f8ff",
"sha": "d6a1e649cf1713cf1b898f7ddf8808bfe1d514b847bbf4064c2e1e7d8ee8450b",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0255.md",
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0308.md"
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
"0x6f039860": {
"bytes": 15,
"insns": 5,
"boundary": "ret+cc(1)",
"head8": "8b510c8b4908e8e5",
"sha": "471085d981fa57807bd1e27fc125d90cc14895e9070df472822583d7de1fc37a",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0165.md",
"docs\\evidence\\e0177.md",
"docs\\evidence\\e0196.md"
],
"prior_join": true
},
"0x6f03ae60": {
"bytes": 29,
"insns": 10,
"boundary": "ret+cc(3)",
"head8": "558bec8b510c8b49",
"sha": "e0eb5d5f1b9fcadd6f6a983b9e54ae62849c938fdd1a033d9a9015aca4cfb48c",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0333.md",
"docs\\evidence\\e0340.md"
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
"0x6f03b9e0": {
"bytes": 18,
"insns": 5,
"boundary": "jmp+cc(12)",
"head8": "8b510c8b4908e865",
"sha": "9e81002b75804b77c88641b798562b4a9153ac6d2505bf2b7f846f20ba5f143d",
"term": "jmp 0x6f11af10",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f03ee40": {
"bytes": 124,
"insns": 45,
"boundary": "ret+cc(4)",
"head8": "558bec515356578b",
"sha": "4cbda963446db2f83b89af47129b1a6597d70f4455a00772907a19167fde3c88",
"term": "ret 0x18",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0263.md",
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0340.md"
],
"prior_join": false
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
"0x6f045e90": {
"bytes": 48,
"insns": 20,
"boundary": "seamless",
"head8": "558bec56578bf98b",
"sha": "e0a685e9c935eb054922e440449be26ee888dc4a3d8865811fa816087916a657",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"prior_join": true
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
"docs\\evidence\\e0309.md",
"docs\\evidence\\e0335.md"
],
"prior_join": true
},
"0x6f046470": {
"bytes": 97,
"insns": 40,
"boundary": "ret+cc(12)",
"head8": "558bec5356578bf9",
"sha": "711095b85a900d4113e109759be731de9ff469cb8707617e055bb44870e1877e",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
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
"0x6f0528b0": {
"bytes": 260,
"insns": 101,
"boundary": "ret+cc(12)",
"head8": "558bec518b45088b",
"sha": "543f212109ee4c866652f7f27ead489a7da691b7a70d8abd625cb00b0340b432",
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
"0x6f0535a0": {
"bytes": 179,
"insns": 68,
"boundary": "ret+cc(12)",
"head8": "558bec83ec085356",
"sha": "7a8a24a5f36b3ced61108643f9b99604268835741811a2aa089c730afa684561",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0253.md",
"docs\\evidence\\e0269.md"
],
"prior_join": false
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
"0x6f054090": {
"bytes": 178,
"insns": 67,
"boundary": "ret+cc(12)",
"head8": "558bec83ec085356",
"sha": "deda8cc4a11947ac7ed083ab831ae1e6c136418c08f1e4c79f183b1a65b1f0b2",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0253.md",
"docs\\evidence\\e0269.md"
],
"prior_join": false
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
"prior_join": false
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
"0x6f1830d0": {
"bytes": 440,
"insns": 166,
"boundary": "ret+cc(8)",
"head8": "558bec83ec145356",
"sha": "5fa21b24d676238614f513d736d7cd2cb6775778aa4dac8ee4a3c2284c379c98",
"term": "ret 0x10",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0328.md",
"docs\\tracks\\tr-battle.md"
],
"prior_join": false
},
"0x6f184e50": {
"bytes": 138,
"insns": 48,
"boundary": "ret+cc(6)",
"head8": "558bec53568bf18b",
"sha": "f64f6733351c214bba507bd1080753042f3f12f2be959096a1e42d383e517235",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0152.md"
],
"prior_join": false
},
"0x6f1b3740": {
"bytes": 9,
"insns": 4,
"boundary": "jmp+cc(7)",
"head8": "558bec5de9070000",
"sha": "66629b46e55dab0946dcbd123cdb2b1a2fcb7cfab9212527a4b2452a719492e9",
"term": "jmp 0x6f1b3750",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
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
"prior_join": false
},
"0x6f1cce70": {
"bytes": 105,
"insns": 39,
"boundary": "ret+cc(7)",
"head8": "558bec535657ff75",
"sha": "84117e58c0a8198fadc414695eedab0e91753b92c7949596015ff9958a509146",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0258.md"
],
"prior_join": true
},
"0x6f1ccfd0": {
"bytes": 48,
"insns": 17,
"boundary": "seamless",
"head8": "558becff7508e855",
"sha": "1d3e2f8f30abce7a106c44c08c6b621e4bc6c84f2186772733dc3a8c56c2c884",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0257.md",
"docs\\tracks\\tr-battle.md"
],
"prior_join": false
},
"0x6f247d20": {
"bytes": 11,
"insns": 2,
"boundary": "jmp+cc(5)",
"head8": "81c190000000e935",
"sha": "7776b9b62600cc5d3217593de8bb6198e4d6bce2dbd963b1c20fcd168c0df416",
"term": "jmp 0x6f039860",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0255.md",
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0266.md"
],
"prior_join": true
},
"0x6f2486d0": {
"bytes": 15,
"insns": 5,
"boundary": "jmp+cc(1)",
"head8": "558bec8b89d00200",
"sha": "fb5e262f7950a8c76033de2be7738ab787e8e359886a8dbd9f795729de1b97c2",
"term": "jmp 0x6f215f40",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0308.md",
"docs\\evidence\\e0328.md"
],
"prior_join": true
},
"0x6f248a60": {
"bytes": 73,
"insns": 30,
"boundary": "ret+cc(7)",
"head8": "558bec578bf9b90d",
"sha": "5e5ea8b57d6946dbd463aa047e90bd0c9c1613a7dd64c3eefb6254f05418387b",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md"
],
"prior_join": false
},
"0x6f24b900": {
"bytes": 39,
"insns": 14,
"boundary": "ret+cc(9)",
"head8": "558bec51ff7514c7",
"sha": "88aa0dffa6d450a280f8fa094faac185d6ba34c44eaa2de48099f23d75d05a93",
"term": "ret 0x10",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md"
],
"prior_join": false
},
"0x6f24b9e0": {
"bytes": 39,
"insns": 14,
"boundary": "ret+cc(9)",
"head8": "558bec51ff7514c7",
"sha": "2a46b31d827355c9098889f5a548a38a062df9699f4eadd0a8760ff935fae544",
"term": "ret 0x10",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md"
],
"prior_join": false
},
"0x6f24d520": {
"bytes": 57,
"insns": 21,
"boundary": "ret+cc(7)",
"head8": "558bec56ff750c8b",
"sha": "8aac93a85130fe000cdffd6e4777d3769b2130118b84a7a14ecdd36a5ec57f88",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0269.md",
"docs\\evidence\\e0340.md"
],
"prior_join": false
},
"0x6f25e410": {
"bytes": 49,
"insns": 16,
"boundary": "ret+cc(12)",
"head8": "558bec51ff751c81",
"sha": "56490898f9acaf907872d1aba7ef896f01ac7f2251c93cb72bd2452714d37f9a",
"term": "ret 0x18",
"docs_zero": true,
"docs_hits": [],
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
"0x6f323090": {
"bytes": 118,
"insns": 45,
"boundary": "ret+cc(10)",
"head8": "568bf2ba20ab986f",
"sha": "534205db7dc7eb2110e92cf238c894901df6395043d148cd8c4ece83ddcc7ef1",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f323c60": {
"bytes": 70,
"insns": 26,
"boundary": "ret+cc(10)",
"head8": "568bf2baccae986f",
"sha": "4639cd8654a6f7a005c0cff8c4af90f56193c3d5c7f424873d76175a825b4124",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0313.md"
],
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
"prior_join": false
},
"0x6f326000": {
"bytes": 54,
"insns": 20,
"boundary": "ret+cc(10)",
"head8": "568bf2baa0ac986f",
"sha": "723d3f561dfad850d90cbc1f13ac6f2029450c126ec6c4b06fd06d1a246f9cfa",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f326080": {
"bytes": 69,
"insns": 27,
"boundary": "ret+cc(11)",
"head8": "568bf2ba2cab986f",
"sha": "76afb07aaa5974809852f49a235136d88a48faf4caad09975f7f23a8b77227f2",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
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
"prior_join": false
},
"0x6f326b60": {
"bytes": 49,
"insns": 19,
"boundary": "ret+cc(12)",
"head8": "568bf2ba48ad986f",
"sha": "f75557f4f2abe2da4d9d0b0263f149c18ec5175d405c5e3a9d1cd26895b74087",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"prior_join": true
},
"0x6f326dd0": {
"bytes": 324,
"insns": 104,
"boundary": "ret+cc(12)",
"head8": "558bec81ec8c0000",
"sha": "ea6bdfd89fbb99fb3175fc42ccb71deefe0818ff3dba70a542000858788bc486",
"term": "ret 8",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f326fe0": {
"bytes": 51,
"insns": 19,
"boundary": "ret+cc(12)",
"head8": "568bf2ba34ad986f",
"sha": "dfcf99da1ed7f66dfc767fad11fa91c700de80990cc049d0501282aafbd6cac8",
"term": "ret",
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
"prior_join": false
},
"0x6f3270a0": {
"bytes": 68,
"insns": 26,
"boundary": "ret+cc(12)",
"head8": "558bec568bf2ba3c",
"sha": "d9149735c08b249c1f561654e36d6a7260c0eddee45a17355f46eda33806b7c0",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"prior_join": false
},
"0x6f34ddf0": {
"bytes": 102,
"insns": 36,
"boundary": "ret+cc(10)",
"head8": "558bec56ff750c8b",
"sha": "8c0ccbe2395b0ab929c0f4e81b5327e1e640ee4632d12faada091a3598adb5bc",
"term": "ret 0x1c",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f34de60": {
"bytes": 100,
"insns": 36,
"boundary": "ret+cc(12)",
"head8": "558bec56ff750c8b",
"sha": "3282bd97b3c5c7286b67e3ce4a65fbe52c674d093b117aab45b02c3263934b10",
"term": "ret 0x18",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f34df50": {
"bytes": 67,
"insns": 22,
"boundary": "ret+cc(12)",
"head8": "558bec53ff750c8b",
"sha": "040fcd1b575740d3b904406deb080d1ec75287e06a8e637e4b989dda0f1ff4f6",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0310.md"
],
"prior_join": false
},
"0x6f34efc0": {
"bytes": 132,
"insns": 49,
"boundary": "ret+cc(12)",
"head8": "558bec56578bf9e8",
"sha": "585e50f02f4bf007ef1063c776e8667d5fb63390a73678160a2556a05fbb8e21",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f34f050": {
"bytes": 132,
"insns": 49,
"boundary": "ret+cc(12)",
"head8": "558bec56578bf9e8",
"sha": "f2559bb0eb1447b6601693996ab0067cce97144685e5e6c846e6180dda188c3a",
"term": "ret 4",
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
"0x6f355b80": {
"bytes": 87,
"insns": 32,
"boundary": "ret+cc(9)",
"head8": "558bec5357ff750c",
"sha": "8d979a9d2236fcf91600939ff07dfb665b2dadf1ed1d7a0d73b69f11c5d9468a",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"prior_join": false
},
"0x6f355be0": {
"bytes": 97,
"insns": 35,
"boundary": "ret+cc(12)",
"head8": "558bec5357ff750c",
"sha": "185da7f50a5c6da2d686c3be7dfa613accc620a3f2dc67e1de9b4be998c46c15",
"term": "ret 0xc",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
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
"prior_join": false
},
"0x6f3589e0": {
"bytes": 40,
"insns": 20,
"boundary": "ret+cc(8)",
"head8": "558bec56578bf28b",
"sha": "5fe5e7b8acc7b5f2698443eb1dceaeca6901bdb86e76d064b76b88cb2011c757",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0335.md",
"docs\\evidence\\e0340.md"
],
"prior_join": true
},
"0x6f3599f0": {
"bytes": 26,
"insns": 12,
"boundary": "ret+cc(6)",
"head8": "568bf133d233c9e8",
"sha": "eda9cbd15d6743587941a38934e1ae0f622d976462e182ac8826c594e06d3988",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0231.md",
"docs\\evidence\\e0245.md"
],
"prior_join": false
},
"0x6f3648f0": {
"bytes": 101,
"insns": 30,
"boundary": "ret+cc(11)",
"head8": "558bec83ec18568b",
"sha": "6000483fa5826a86576c51385fff5d0d38b38f905e34608a2183b2f1d2d178d4",
"term": "ret 8",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f3ada70": {
"bytes": 45,
"insns": 11,
"boundary": "jmp+cc(3)",
"head8": "568bf18b8e340100",
"sha": "372fdd5ab75732b970dbf6bc9dc179b6698267464c11df43e3d73f55a68474c4",
"term": "jmp 0x6f3ad8a0",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f3af8c0": {
"bytes": 557,
"insns": 152,
"boundary": "ret+cc(3)",
"head8": "558bec83ec24a174",
"sha": "c57aaeedbd39bc9188243c309550d7583932dabf7226e4d189f5453e3ed90bfd",
"term": "ret 0xc",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f3d8320": {
"bytes": 91,
"insns": 36,
"boundary": "ret+cc(5)",
"head8": "558bec535657ff75",
"sha": "558613c76072cc7370183ccb482655bb92e1822e4518940fd241ed992be6fce0",
"term": "ret 0x10",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f3dc150": {
"bytes": 285,
"insns": 99,
"boundary": "ret+cc(3)",
"head8": "558bec83ec085356",
"sha": "ae565dd0be75d6fe478ff19d46595945cf97f69fc5d5dcf993853864b6982684",
"term": "ret 0x10",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md"
],
"prior_join": false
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
"docs\\evidence\\e0335.md"
],
"prior_join": true
},
"0x6f3ee3c0": {
"bytes": 102,
"insns": 37,
"boundary": "ret+cc(10)",
"head8": "558bec568bf18b06",
"sha": "fa0d8204d71a8af67d1bc4f20feee63df4a6675e0a94c772a21d3ae614fdc0bf",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0278.md",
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
"prior_join": false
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
"prior_join": false
},
"0x6f3fb060": {
"bytes": 303,
"insns": 92,
"boundary": "ret+cc(1)",
"head8": "558bec83ec18566a",
"sha": "da6f0d0d31c167f55831c4d0f1ad8fad82d92011293ae720350b6d618104db15",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"prior_join": true
},
"0x6f404740": {
"bytes": 303,
"insns": 92,
"boundary": "ret+cc(1)",
"head8": "558bec83ec18566a",
"sha": "54b0ef7535a0d18554ed1d701ed64cd01b360711aaa427c52972f6865244b25e",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"prior_join": true
},
"0x6f40f5f0": {
"bytes": 291,
"insns": 89,
"boundary": "ret+cc(12)",
"head8": "558bec83ec185657",
"sha": "be6627e1645b477100bee4ab03970f48c76b838ca9d17f968d61cea100713871",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"prior_join": true
},
"0x6f412600": {
"bytes": 153,
"insns": 58,
"boundary": "ret+cc(7)",
"head8": "558bec83ec085356",
"sha": "f72714b8e28b1cb232d7cebcb95d034537d7d74863b00d8a2574ea065eee0971",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"prior_join": true
},
"0x6f415410": {
"bytes": 75,
"insns": 28,
"boundary": "ret+cc(5)",
"head8": "558bec568b75088b",
"sha": "95a890dd8fbdeeef6d283b2e5b36ddea89073aa3df55b25d1420743c726b62c7",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
],
"prior_join": true
},
"0x6f4193c0": {
"bytes": 346,
"insns": 116,
"boundary": "ret+cc(6)",
"head8": "558bec6aff684090",
"sha": "1fd5a5476dc8d1bc7f44104a4eb500ab971c4598cce7ca039eec89432e8053a2",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
],
"prior_join": true
},
"0x6f46f330": {
"bytes": 101,
"insns": 44,
"boundary": "ret+cc(11)",
"head8": "558bec8b81e00100",
"sha": "3df2f4a22eebe41af05dfa66ec92879f63b5513d59fbf5ccaa86b60a805a145e",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0264.md"
],
"prior_join": false
},
"0x6f46f440": {
"bytes": 300,
"insns": 108,
"boundary": "ret+cc(4)",
"head8": "558bec568b750881",
"sha": "fd6b2fca5a9564dc04c3f59a0fd52abd4cde61895c1a947826ec641a1fee3202",
"term": "ret 0x14",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0169.md",
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0250.md"
],
"prior_join": true
},
"0x6f5128d0": {
"bytes": 169,
"insns": 51,
"boundary": "ret+cc(7)",
"head8": "558bec568bf18b86",
"sha": "1d08edc972a395bfcd9b3db559b2929c7863198979b6ce4baecca2d409f915fd",
"term": "ret 0x10",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0231.md"
],
"prior_join": false
},
"0x6f57b800": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b867634e42c3cccc",
"sha": "c583dc2f81c1011068807bb22f814059d1a5b635af412e170ec866e37809484c",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f5bb1f0": {
"bytes": 183,
"insns": 59,
"boundary": "ret+cc(9)",
"head8": "558bec83ec105657",
"sha": "68220b6ec793c89cc76102faeec43513621aab2e11cf03c07882317be42028ab",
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
"docs_zero": true,
"docs_hits": [],
"prior_join": false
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
"prior_join": false
},
"0x6f633980": {
"bytes": 156,
"insns": 46,
"boundary": "ret+cc(4)",
"head8": "558bec6aff68f842",
"sha": "6f19f5c8de59c3584d95a0dfa404a6cc8b685bfd4dd6fac8ec3d0447c77b4210",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0310.md"
],
"prior_join": true
},
"0x6f64c440": {
"bytes": 84,
"insns": 32,
"boundary": "ret+cc(12)",
"head8": "558bec568bb1d802",
"sha": "c4435413b6d87034f6af435df07583b2cf9cbda2fd3021430ec0bd9d76f6e015",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0258.md",
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0310.md"
],
"prior_join": false
},
"0x6f64e630": {
"bytes": 65,
"insns": 24,
"boundary": "ret+cc(12)",
"head8": "558beca1d881bb6f",
"sha": "96831318bf4d04c2a4db5410f933aa64898d09a20bc775876d957dea1c49db64",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0335.md"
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
"0x6f652620": {
"bytes": 114,
"insns": 44,
"boundary": "ret+cc(12)",
"head8": "558bec568b353842",
"sha": "10020826e29e6a6a99a7bfb2d66e665ffcd4dfaff0b6646bf2c64309561fc821",
"term": "ret 0xc",
"docs_zero": true,
"docs_hits": [],
"prior_join": true
},
"0x6f65cf30": {
"bytes": 264,
"insns": 92,
"boundary": "ret+cc(8)",
"head8": "558bec6aff680081",
"sha": "592481fffead05ae28e169d677c7eea16d0768135342cabeb62d6c0376bb8eb1",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0308.md"
],
"prior_join": false
},
"0x6f662960": {
"bytes": 89,
"insns": 40,
"boundary": "ret+cc(7)",
"head8": "558bec5156894dfc",
"sha": "d7987fb8b4cc53c960c707f50f4d2792b18387f7d206ee9dbb1464246c1c3620",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0247.md",
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0264.md"
],
"prior_join": true
},
"0x6f667470": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b87533772bc3cccc",
"sha": "376fdd4b70b46d399bbdfc40187998856ddd95f9d6ff5333cd576f62753d6141",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0257.md"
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
"0x6f668890": {
"bytes": 33,
"insns": 14,
"boundary": "ret+cc(12)",
"head8": "568b353842be6f85",
"sha": "8220829e1fe5a6d1eac1edb74559a6ff641bd9067cb7a0b1f5e50236745a29d3",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0247.md",
"docs\\evidence\\e0250.md"
],
"prior_join": true
},
"0x6f668dd0": {
"bytes": 15,
"insns": 5,
"boundary": "jmp+cc(1)",
"head8": "558bec8b89f00100",
"sha": "86c5e435f701fca1af34d372fa61678dde631b8c03db5e680b762bf4e302a9dd",
"term": "jmp 0x6f50b550",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0246.md",
"docs\\evidence\\e0294.md",
"docs\\evidence\\e0308.md"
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
"0x6f66ec30": {
"bytes": 100,
"insns": 45,
"boundary": "ret+cc(12)",
"head8": "558bec51894dfc8d",
"sha": "9a28c8b43b4a5871e8e0620d9b6a59a97029b131b54174f5b6c5b541ff131436",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0309.md"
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
"0x6f673ae0": {
"bytes": 79,
"insns": 31,
"boundary": "ret+cc(1)",
"head8": "558bec8b81e00100",
"sha": "0cb1e47ce0d0866938950a601ada6c9722989361333e91f9b98395283f9c0999",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0258.md",
"docs\\evidence\\e0309.md",
"docs\\old\\TRACKS-archive-20261210.md"
],
"prior_join": true
},
"0x6f675d60": {
"bytes": 293,
"insns": 87,
"boundary": "ret+cc(11)",
"head8": "558bec6aff6818ad",
"sha": "d224ff97f7b021bcdc74fc52714a33c4322ea8e96f76fde94f02cd049d06deba",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0278.md",
"docs\\old\\adr\\0017-shift-command-queue.md"
],
"prior_join": false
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
"prior_join": false
},
"0x6f675f70": {
"bytes": 103,
"insns": 40,
"boundary": "ret+cc(9)",
"head8": "558bec83ec105356",
"sha": "c01dc535a83951b3e8af4a67817ff38c85d6bf0a892dd9f63d10a6b66d4b0d82",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0257.md",
"docs\\evidence\\e0264.md"
],
"prior_join": false
},
"0x6f678540": {
"bytes": 115,
"insns": 46,
"boundary": "ret+cc(12)",
"head8": "558bec53568bf18b",
"sha": "bf9fa13890d17d79f8fe22f92999346d77045bd3ae9a2ac2522ee6a3a8f4c680",
"term": "ret 0x10",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0257.md",
"docs\\old\\TRACKS-archive-20261123.md"
],
"prior_join": false
},
"0x6f67e3a0": {
"bytes": 258,
"insns": 89,
"boundary": "ret+cc(12)",
"head8": "558bec6aff68a0ae",
"sha": "024a4a45513a069f0c908692f1d27f44ba59f23f3fb3f8d7641a0e9d220550bb",
"term": "ret 0x18",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0261.md"
],
"prior_join": false
},
"0x6f67e640": {
"bytes": 252,
"insns": 87,
"boundary": "ret+cc(4)",
"head8": "558bec6aff6820af",
"sha": "44289fd202c5c5bd38883b55a0c950d8255c7563ddd2070da737140b36a016e5",
"term": "ret 0x18",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0134.md",
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0261.md"
],
"prior_join": true
},
"0x6f6854e0": {
"bytes": 48,
"insns": 19,
"boundary": "seamless",
"head8": "558bec8b45088901",
"sha": "e9e939c65674654963b16098062a50476fd2728909d6d264412b5536be605765",
"term": "ret 0x18",
"docs_zero": true,
"docs_hits": [],
"prior_join": false
},
"0x6f6a1200": {
"bytes": 36,
"insns": 14,
"boundary": "ret+cc(12)",
"head8": "558bec8b550cc641",
"sha": "06212648360621c64e3089f1b29f547ff444f3b8785c57b0966f3558775e7cd5",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0231.md",
"docs\\evidence\\e0265.md",
"docs\\evidence\\e0279.md"
],
"prior_join": true
},
"0x6f6ac3c0": {
"bytes": 22,
"insns": 9,
"boundary": "ret+cc(10)",
"head8": "e83b00000085c074",
"sha": "283495f4083e254faba01b9991707f96459aa76805b3250de600f64724aba71c",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0330.md"
],
"prior_join": false
},
"0x6f6b19e0": {
"bytes": 1118,
"insns": 307,
"boundary": "ret+cc(2)",
"head8": "558bec6aff6857f5",
"sha": "eb6e804065eff4fc6f1ed19e3ebe73d82d4d065aa6de3e87ae04c8dfae1b64f0",
"term": "ret 0x30",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0169.md",
"docs\\evidence\\e0240.md",
"docs\\evidence\\e0310.md"
],
"prior_join": false
},
"0x6f6ba710": {
"bytes": 30,
"insns": 11,
"boundary": "ret+cc(2)",
"head8": "558becff75106a01",
"sha": "5749b2b80766ba823057480ee85159f547a3553b50021a1b711f22a4bd67e49b",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0264.md"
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
"0x6f039070": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "jmp dword ptr [eax + 8]",
"n_calls": 0,
"n_vt": 0
},
"0x6f10bd40": {
"thiscall": null,
"domains": [
"0x40"
],
"gates": [],
"term": "ret",
"n_calls": 0,
"n_vt": 0
},
"0x6f10c9f0": {
"thiscall": "eax",
"domains": [
"0x18",
"0x2c",
"0x64",
"0xc"
],
"gates": [
[
"0x6f10c9fe",
"cmp dword ptr [eax + 0x74], ebx"
],
[
"0x6f10ca20",
"cmp ecx, dword ptr [esi + 0x1c]"
],
[
"0x6f10ca38",
"cmp edi, dword ptr [esi + 0x3c]"
],
[
"0x6f10ca8f",
"cmp ebx, dword ptr [eax + 0x74]"
],
[
"0x6f10ca9d",
"cmp dword ptr [ebp + 0xc], 0"
]
],
"term": "ret 8",
"n_calls": 0,
"n_vt": 0
},
"0x6f10cf30": {
"thiscall": "eax",
"domains": [
"0x18",
"0x2c",
"0x64",
"0xc"
],
"gates": [
[
"0x6f10cf40",
"cmp dword ptr [eax + 0x74], ebx"
],
[
"0x6f10cf60",
"cmp ecx, dword ptr [esi + 0x1c]"
],
[
"0x6f10cf78",
"cmp edi, dword ptr [esi + 0x3c]"
],
[
"0x6f10cfcf",
"cmp ebx, dword ptr [eax + 0x74]"
]
],
"term": "ret 4",
"n_calls": 0,
"n_vt": 0
},
"0x6f184d50": {
"thiscall": null,
"domains": [
"0x10",
"0xc"
],
"gates": [
[
"0x6f184de2",
"cmp dword ptr [ebp - 0x118], edi"
],
[
"0x6f184e0a",
"cmp dword ptr [ebp - 0x11c], 0x40"
]
],
"term": "jmp 0x6f184e0a",
"n_calls": 4,
"n_vt": 1
},
"0x6f235360": {
"thiscall": "esi",
"domains": [],
"gates": [],
"term": "ret",
"n_calls": 0,
"n_vt": 2
},
"0x6f247c50": {
"thiscall": null,
"domains": [
"0x2c4"
],
"gates": [],
"term": "ret 4",
"n_calls": 0,
"n_vt": 0
},
"0x6f323260": {
"thiscall": null,
"domains": [
"0xb0",
"0xb4"
],
"gates": [],
"term": "ret",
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
"0x6f3587f0": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 0x14",
"n_calls": 2,
"n_vt": 0
},
"0x6f358830": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 0x10",
"n_calls": 2,
"n_vt": 0
},
"0x6f3588a0": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 4",
"n_calls": 2,
"n_vt": 0
},
"0x6f358ba0": {
"thiscall": "esi",
"domains": [],
"gates": [],
"term": "ret",
"n_calls": 2,
"n_vt": 0
},
"0x6f358bc0": {
"thiscall": "esi",
"domains": [],
"gates": [],
"term": "ret",
"n_calls": 2,
"n_vt": 0
},
"0x6f359c00": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 4",
"n_calls": 2,
"n_vt": 0
},
"0x6f359c30": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 4",
"n_calls": 2,
"n_vt": 0
},
"0x6f392790": {
"thiscall": "esi",
"domains": [
"0x13c"
],
"gates": [],
"term": "ret",
"n_calls": 2,
"n_vt": 1
},
"0x6f3daed0": {
"thiscall": null,
"domains": [],
"gates": [
[
"0x6f3daed0",
"cmp ecx, 0xd01f2"
],
[
"0x6f3daed8",
"cmp ecx, 0xd01ee"
],
[
"0x6f3daee0",
"cmp ecx, 0xd01f1"
]
],
"term": "ret",
"n_calls": 0,
"n_vt": 0
},
"0x6f3db030": {
"thiscall": null,
"domains": [
"0x30",
"0x8c",
"0x94",
"0x98",
"0xa4"
],
"gates": [],
"term": "ret 4",
"n_calls": 18,
"n_vt": 7
},
"0x6f3dc700": {
"thiscall": null,
"domains": [
"0xc"
],
"gates": [],
"term": "ret 8",
"n_calls": 4,
"n_vt": 0
},
"0x6f3dd040": {
"thiscall": null,
"domains": [
"0xc"
],
"gates": [],
"term": "ret 8",
"n_calls": 1,
"n_vt": 0
},
"0x6f3dd0e0": {
"thiscall": null,
"domains": [
"0x10",
"0x2c",
"0x34",
"0xc"
],
"gates": [
[
"0x6f3dd106",
"cmp dword ptr [eax + 0xc], 0x2b61676c"
],
[
"0x6f3dd114",
"cmp dword ptr [ecx + 0x20], 0"
]
],
"term": "ret",
"n_calls": 3,
"n_vt": 0
},
"0x6f3ede30": {
"thiscall": null,
"domains": [
"0xc"
],
"gates": [],
"term": "ret 0x10",
"n_calls": 1,
"n_vt": 1
},
"0x6f3ee470": {
"thiscall": null,
"domains": [
"0x30"
],
"gates": [
[
"0x6f3ee49a",
"test dword ptr [edi + 0x20], ecx"
],
[
"0x6f3ee4ce",
"cmp esi, 0x6fbe7800"
]
],
"term": "ret 4",
"n_calls": 4,
"n_vt": 0
},
"0x6f3f8600": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 4",
"n_calls": 4,
"n_vt": 0
},
"0x6f3f8660": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 4",
"n_calls": 4,
"n_vt": 0
},
"0x6f3f9420": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret",
"n_calls": 5,
"n_vt": 0
},
"0x6f3f9ea0": {
"thiscall": null,
"domains": [
"0x2c",
"0x34",
"0x38"
],
"gates": [],
"term": "ret 4",
"n_calls": 1,
"n_vt": 0
},
"0x6f3fa2f0": {
"thiscall": null,
"domains": [
"0x10",
"0x24",
"0xc"
],
"gates": [
[
"0x6f3fa309",
"cmp dword ptr [eax + 0xc], 0x2b61676c"
],
[
"0x6f3fa317",
"cmp dword ptr [ecx + 0x20], 0"
]
],
"term": "ret",
"n_calls": 1,
"n_vt": 0
},
"0x6f3faab0": {
"thiscall": null,
"domains": [
"0x30"
],
"gates": [],
"term": "ret 4",
"n_calls": 4,
"n_vt": 0
},
"0x6f3fab20": {
"thiscall": null,
"domains": [
"0x30"
],
"gates": [],
"term": "ret 4",
"n_calls": 4,
"n_vt": 0
},
"0x6f3fab90": {
"thiscall": null,
"domains": [
"0x30",
"0xc"
],
"gates": [],
"term": "ret 0xc",
"n_calls": 4,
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
"0x6f3fc4e0": {
"thiscall": null,
"domains": [
"0xc"
],
"gates": [],
"term": "ret 8",
"n_calls": 2,
"n_vt": 0
},
"0x6f400020": {
"thiscall": null,
"domains": [],
"gates": [
[
"0x6f40004b",
"cmp dword ptr [ecx + 0xc0], 0"
],
[
"0x6f400106",
"cmp ecx, dword ptr [eax + 0xc0]"
]
],
"term": "ret",
"n_calls": 4,
"n_vt": 3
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
"0x6f404da0": {
"thiscall": null,
"domains": [
"0x30"
],
"gates": [
[
"0x6f404dcd",
"cmp dword ptr [ebp + 0xc], 1"
]
],
"term": "ret 0xc",
"n_calls": 6,
"n_vt": 1
},
"0x6f40c1c0": {
"thiscall": null,
"domains": [
"0x10",
"0x14",
"0xc"
],
"gates": [],
"term": "ret 8",
"n_calls": 3,
"n_vt": 1
},
"0x6f40c220": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 0xc",
"n_calls": 3,
"n_vt": 1
},
"0x6f40c260": {
"thiscall": null,
"domains": [
"0xc"
],
"gates": [],
"term": "ret 8",
"n_calls": 4,
"n_vt": 2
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
"0x6f413110": {
"thiscall": null,
"domains": [
"0x30"
],
"gates": [],
"term": "ret 8",
"n_calls": 3,
"n_vt": 3
},
"0x6f4152a0": {
"thiscall": null,
"domains": [
"0x30",
"0x34"
],
"gates": [],
"term": "ret 4",
"n_calls": 10,
"n_vt": 2
},
"0x6f415850": {
"thiscall": null,
"domains": [
"0x34"
],
"gates": [
[
"0x6f415870",
"cmp ebx, 0xd001e"
],
[
"0x6f415878",
"cmp ebx, 0xd001a"
],
[
"0x6f415880",
"cmp ebx, 0xd0007"
],
[
"0x6f415888",
"cmp ebx, 0xd000a"
],
[
"0x6f4158a8",
"cmp ebx, 0xd01f3"
]
],
"term": "ret 4",
"n_calls": 13,
"n_vt": 2
},
"0x6f4177c0": {
"thiscall": null,
"domains": [
"0x30",
"0x34"
],
"gates": [],
"term": "ret 4",
"n_calls": 11,
"n_vt": 2
},
"0x6f46f290": {
"thiscall": null,
"domains": [
"0x1ec"
],
"gates": [],
"term": "ret 4",
"n_calls": 1,
"n_vt": 0
},
"0x6f46f2d0": {
"thiscall": null,
"domains": [
"0x1e8"
],
"gates": [],
"term": "ret 4",
"n_calls": 1,
"n_vt": 0
},
"0x6f471600": {
"thiscall": null,
"domains": [],
"gates": [
[
"0x6f471616",
"cmp dword ptr [ecx + 0x15c], 0"
],
[
"0x6f471623",
"cmp dword ptr [ecx + 0x160], 0"
]
],
"term": "ret 4",
"n_calls": 1,
"n_vt": 0
},
"0x6f4f7ac0": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret",
"n_calls": 0,
"n_vt": 0
},
"0x6f4f7b70": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret",
"n_calls": 0,
"n_vt": 0
},
"0x6f512980": {
"thiscall": null,
"domains": [],
"gates": [
[
"0x6f512997",
"cmp dword ptr [ebp + 0x18], 0"
]
],
"term": "ret 0x14",
"n_calls": 1,
"n_vt": 0
},
"0x6f52eef0": {
"thiscall": null,
"domains": [
"0x6c",
"0xc"
],
"gates": [],
"term": "ret 8",
"n_calls": 1,
"n_vt": 1
},
"0x6f53b860": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret",
"n_calls": 0,
"n_vt": 0
},
"0x6f54f080": {
"thiscall": null,
"domains": [
"0x54"
],
"gates": [],
"term": "ret",
"n_calls": 6,
"n_vt": 2
},
"0x6f5903c0": {
"thiscall": "esi",
"domains": [
"0x10",
"0x14",
"0x18",
"0xc"
],
"gates": [
[
"0x6f5903de",
"cmp dword ptr [eax + 0xc], 0x2b61676c"
]
],
"term": "ret 4",
"n_calls": 1,
"n_vt": 0
},
"0x6f5b3030": {
"thiscall": null,
"domains": [
"0x10c",
"0x138",
"0x148",
"0x94",
"0x98",
"0x9c"
],
"gates": [
[
"0x6f5b3045",
"test byte ptr [ebx + 0x20], 8"
]
],
"term": "ret",
"n_calls": 3,
"n_vt": 1
},
"0x6f5b3100": {
"thiscall": null,
"domains": [
"0x12c",
"0x130",
"0x8c",
"0x90",
"0x94",
"0x98",
"0xcc",
"0xd8",
"0xe8",
"0xf8"
],
"gates": [
[
"0x6f5b3352",
"cmp dword ptr [edi + 0xcc], esi"
],
[
"0x6f5b367f",
"cmp esi, dword ptr [edi + 0xcc]"
],
[
"0x6f5b368b",
"test byte ptr [edi + 0x3f4], 2"
]
],
"term": "ret",
"n_calls": 50,
"n_vt": 7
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
"0x6f5bb8f0": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret",
"n_calls": 1,
"n_vt": 0
},
"0x6f5d7740": {
"thiscall": "esi",
"domains": [
"0x140"
],
"gates": [],
"term": "ret",
"n_calls": 2,
"n_vt": 0
},
"0x6f5dac40": {
"thiscall": null,
"domains": [
"0x104",
"0x10c"
],
"gates": [],
"term": "ret",
"n_calls": 41,
"n_vt": 1
},
"0x6f5dd040": {
"thiscall": "esi",
"domains": [
"0x30",
"0x7c"
],
"gates": [],
"term": "ret",
"n_calls": 2,
"n_vt": 0
},
"0x6f633730": {
"thiscall": null,
"domains": [
"0xc"
],
"gates": [],
"term": "ret 8",
"n_calls": 0,
"n_vt": 1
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
"0x6f65c9d0": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 4",
"n_calls": 0,
"n_vt": 1
},
"0x6f66b210": {
"thiscall": "edx",
"domains": [],
"gates": [
[
"0x6f66b217",
"test byte ptr [ebp + 0xc], 1"
],
[
"0x6f66b228",
"cmp dword ptr [edx + ecx*4 + 0x2c], esi"
],
[
"0x6f66b237",
"test byte ptr [ebp + 0xc], 2"
],
[
"0x6f66b241",
"cmp dword ptr [edx + ecx*4 + 0x74], esi"
]
],
"term": "ret 8",
"n_calls": 0,
"n_vt": 0
},
"0x6f67c430": {
"thiscall": null,
"domains": [],
"gates": [],
"term": "ret 4",
"n_calls": 1,
"n_vt": 0
},
"0x6f6a10d0": {
"thiscall": "esi",
"domains": [],
"gates": [],
"term": "ret",
"n_calls": 1,
"n_vt": 1
},
"0x6f6bab20": {
"thiscall": null,
"domains": [
"0x10",
"0xcc"
],
"gates": [],
"term": "ret 4",
"n_calls": 5,
"n_vt": 3
},
"0x6f6bb810": {
"thiscall": null,
"domains": [
"0x10",
"0xcc"
],
"gates": [],
"term": "ret 4",
"n_calls": 3,
"n_vt": 3
},
"0x6f6bc6c0": {
"thiscall": null,
"domains": [
"0xb4",
"0xbc",
"0xc4",
"0xcc"
],
"gates": [],
"term": "ret",
"n_calls": 3,
"n_vt": 3
}
},
"vtables": {
"0x6f3df340": {
"dw_sites": {
".rdata": [
"0x6f9aaa98"
]
},
"rows": {
"0x6f9aaa98": {
"vtbase": "0x6f9aa7a0",
"slot": 190,
"col": "0x6fa8fbbc",
"sig": 0,
"td": "0x6fb8fb44",
"td_name": ".?AVCAbilityAwaken@@"
}
}
},
"0x6f3e00c0": {
"dw_sites": {
".rdata": [
"0x6f9a9930"
]
},
"rows": {
"0x6f9a9930": {
"vtbase": "0x6f9a95e4",
"slot": 211,
"col": "0x6fa8f618",
"sig": 0,
"td": "0x6fb8fa8c",
"td_name": ".?AVCAbilityQueue@@"
}
}
},
"0x6f3f9170": {
"dw_sites": {
".rdata": [
"0x6f9a991c"
]
},
"rows": {
"0x6f9a991c": {
"vtbase": "0x6f9a95e4",
"slot": 206,
"col": "0x6fa8f618",
"sig": 0,
"td": "0x6fb8fa8c",
"td_name": ".?AVCAbilityQueue@@"
}
}
},
"0x6f404b00": {
"dw_sites": {
".rdata": [
"0x6f9aaa10"
]
},
"rows": {
"0x6f9aaa10": {
"vtbase": "0x6f9aa7a0",
"slot": 156,
"col": "0x6fa8fbbc",
"sig": 0,
"td": "0x6fb8fb44",
"td_name": ".?AVCAbilityAwaken@@"
}
}
},
"0x6f404b90": {
"dw_sites": {
".rdata": [
"0x6f9a9920"
]
},
"rows": {
"0x6f9a9920": {
"vtbase": "0x6f9a95e4",
"slot": 207,
"col": "0x6fa8f618",
"sig": 0,
"td": "0x6fb8fa8c",
"td_name": ".?AVCAbilityQueue@@"
}
}
},
"0x6f404cd0": {
"dw_sites": {
".rdata": [
"0x6f9aa6b8"
]
},
"rows": {
"0x6f9aa6b8": {
"vtbase": "0x6f9aa448",
"slot": 156,
"col": "0x6fa8faa8",
"sig": 0,
"td": "0x6fb8fb24",
"td_name": ".?AVCAbilityRevive@@"
}
}
},
"0x6f412f90": {
"dw_sites": {
".rdata": [
"0x6f9aa960"
]
},
"rows": {
"0x6f9aa960": {
"vtbase": "0x6f9aa7a0",
"slot": 112,
"col": "0x6fa8fbbc",
"sig": 0,
"td": "0x6fb8fb44",
"td_name": ".?AVCAbilityAwaken@@"
}
}
},
"0x6f413760": {
"dw_sites": {
".rdata": [
"0x6f9a97a4"
]
},
"rows": {
"0x6f9a97a4": {
"vtbase": "0x6f9a95e4",
"slot": 112,
"col": "0x6fa8f618",
"sig": 0,
"td": "0x6fb8fa8c",
"td_name": ".?AVCAbilityQueue@@"
}
}
},
"0x6f413af0": {
"dw_sites": {
".rdata": [
"0x6f9aa608"
]
},
"rows": {
"0x6f9aa608": {
"vtbase": "0x6f9aa448",
"slot": 112,
"col": "0x6fa8faa8",
"sig": 0,
"td": "0x6fb8fb24",
"td_name": ".?AVCAbilityRevive@@"
}
}
},
"0x6f413d30": {
"dw_sites": {
".rdata": [
"0x6f9aa964"
]
},
"rows": {
"0x6f9aa964": {
"vtbase": "0x6f9aa7a0",
"slot": 113,
"col": "0x6fa8fbbc",
"sig": 0,
"td": "0x6fb8fb44",
"td_name": ".?AVCAbilityAwaken@@"
}
}
},
"0x6f413e80": {
"dw_sites": {
".rdata": [
"0x6f9a97a8"
]
},
"rows": {
"0x6f9a97a8": {
"vtbase": "0x6f9a95e4",
"slot": 113,
"col": "0x6fa8f618",
"sig": 0,
"td": "0x6fb8fa8c",
"td_name": ".?AVCAbilityQueue@@"
}
}
},
"0x6f413f40": {
"dw_sites": {
".rdata": [
"0x6f9aa60c"
]
},
"rows": {
"0x6f9aa60c": {
"vtbase": "0x6f9aa448",
"slot": 113,
"col": "0x6fa8faa8",
"sig": 0,
"td": "0x6fb8fb24",
"td_name": ".?AVCAbilityRevive@@"
}
}
},
"0x6f4156c0": {
"dw_sites": {
".rdata": [
"0x6f9aaa38"
]
},
"rows": {
"0x6f9aaa38": {
"vtbase": "0x6f9aa7a0",
"slot": 166,
"col": "0x6fa8fbbc",
"sig": 0,
"td": "0x6fb8fb44",
"td_name": ".?AVCAbilityAwaken@@"
}
}
},
"0x6f416400": {
"dw_sites": {
".rdata": [
"0x6f9a987c"
]
},
"rows": {
"0x6f9a987c": {
"vtbase": "0x6f9a95e4",
"slot": 166,
"col": "0x6fa8f618",
"sig": 0,
"td": "0x6fb8fa8c",
"td_name": ".?AVCAbilityQueue@@"
}
}
},
"0x6f416860": {
"dw_sites": {
".rdata": [
"0x6f9aa6e0"
]
},
"rows": {
"0x6f9aa6e0": {
"vtbase": "0x6f9aa448",
"slot": 166,
"col": "0x6fa8faa8",
"sig": 0,
"td": "0x6fb8fb24",
"td_name": ".?AVCAbilityRevive@@"
}
}
},
"0x6f52f3e0": {
"dw_sites": {
".rdata": [
"0x6f9ae594",
"0x6f9b3740",
"0x6f9c1148",
"0x6f9c8430",
"0x6f9c8880",
"0x6f9d1324",
"0x6f9d1774",
"0x6f9d1bc4",
"0x6f9fb2f8",
"0x6fa07104",
"0x6fa26644",
"0x6fa26a94",
"0x6fa42668",
"0x6fa48ba8"
]
},
"rows": {
"0x6f9ae594": {
"vtbase": "0x6f9ae190",
"slot": 257,
"col": "0x6fa909e4",
"sig": 0,
"td": "0x6fb928f8",
"td_name": ".?AVCAbilityMorph@@"
},
"0x6f9b3740": {
"vtbase": "0x6f9b333c",
"slot": 257,
"col": "0x6fa91a24",
"sig": 0,
"td": "0x6fb92cbc",
"td_name": ".?AVCAbilityChemicalRage@@"
},
"0x6f9c1148": {
"vtbase": "0x6f9c0d44",
"slot": 257,
"col": "0x6fa95a24",
"sig": 0,
"td": "0x6fb93510",
"td_name": ".?AVCAbilityBearForm@@"
},
"0x6f9c8430": {
"vtbase": "0x6f9c802c",
"slot": 257,
"col": "0x6fa97c3c",
"sig": 0,
"td": "0x6fb939e4",
"td_name": ".?AVCAbilityBurrow@@"
},
"0x6f9c8880": {
"vtbase": "0x6f9c847c",
"slot": 257,
"col": "0x6fa97d58",
"sig": 0,
"td": "0x6fb93a04",
"td_name": ".?AVCAbilitySubmerge@@"
},
"0x6f9d1324": {
"vtbase": "0x6f9d0f20",
"slot": 257,
"col": "0x6fa9ace4",
"sig": 0,
"td": "0x6fb97d24",
"td_name": ".?AVCAbilityRavenForm@@"
},
"0x6f9d1774": {
"vtbase": "0x6f9d1370",
"slot": 257,
"col": "0x6fa9ae00",
"sig": 0,
"td": "0x6fb97d44",
"td_name": ".?AVCAbilityStoneForm@@"
},
"0x6f9d1bc4": {
"vtbase": "0x6f9d17c0",
"slot": 257,
"col": "0x6fa9af1c",
"sig": 0,
"td": "0x6fb97d64",
"td_name": ".?AVCAbilityAvengerForm@@"
},
"0x6f9fb2f8": {
"vtbase": "0x6f9faef4",
"slot": 257,
"col": "0x6faa7fd0",
"sig": 0,
"td": "0x6fb9cc4c",
"td_name": ".?AVCAbilityMount@@"
},
"0x6fa07104": {
"vtbase": "0x6fa06d00",
"slot": 257,
"col": "0x6faac408",
"sig": 0,
"td": "0x6fba07c4",
"td_name": ".?AVCAbilityRoboGoblin@@"
},
"0x6fa26644": {
"vtbase": "0x6fa26240",
"slot": 257,
"col": "0x6fab6abc",
"sig": 0,
"td": "0x6fba5368",
"td_name": ".?AVCAbilityEtherealForm@@"
},
"0x6fa26a94": {
"vtbase": "0x6fa26690",
"slot": 257,
"col": "0x6fab6bd8",
"sig": 0,
"td": "0x6fba538c",
"td_name": ".?AVCAbilityCorporealForm@@"
},
"0x6fa42668": {
"vtbase": "0x6fa42264",
"slot": 257,
"col": "0x6fabf770",
"sig": 0,
"td": "0x6fbaa1c8",
"td_name": ".?AVCAbilityMetamorphosis@@"
},
"0x6fa48ba8": {
"vtbase": "0x6fa487a4",
"slot": 257,
"col": "0x6fac1fe8",
"sig": 0,
"td": "0x6fbaa5d0",
"td_name": ".?AVCAbilityPhoenix@@"
}
}
},
"0x6f587750": {
"dw_sites": {
".rdata": [
"0x6fa05e88"
]
},
"rows": {
"0x6fa05e88": {
"vtbase": "0x6fa05e7c",
"slot": 3,
"col": "0x6faabcac",
"sig": 0,
"td": "0x6fba0704",
"td_name": ".?AVCAbilityFactory@@"
}
}
},
"0x6f588800": {
"dw_sites": {
".rdata": [
"0x6fa05b08"
]
},
"rows": {
"0x6fa05b08": {
"vtbase": "0x6fa05afc",
"slot": 3,
"col": "0x6faabb94",
"sig": 0,
"td": "0x6fba06e8",
"td_name": ".?AVCBuffFactory@@"
}
}
},
"0x6f5bb9a0": {
"dw_sites": {
".rdata": [
"0x6fa202ac"
]
},
"rows": {
"0x6fa202ac": {
"vtbase": "0x6fa1ff70",
"slot": 207,
"col": "0x6fab4c38",
"sig": 0,
"td": "0x6fba4f8c",
"td_name": ".?AVCBuffDoom@@"
}
}
},
"0x6f5caaf0": {
"dw_sites": {
".rdata": [
"0x6fa1ed70"
]
},
"rows": {
"0x6fa1ed70": {
"vtbase": "0x6fa1ea1c",
"slot": 213,
"col": "0x6fab45a4",
"sig": 0,
"td": "0x6fba4ebc",
"td_name": ".?AVCBuffEntanglingRoots@@"
}
}
},
"0x6f5d2640": {
"dw_sites": {
".rdata": [
"0x6fa2ee44"
]
},
"rows": {
"0x6fa2ee44": {
"vtbase": "0x6fa2ee38",
"slot": 3,
"col": "0x6fab9670",
"sig": 0,
"td": "0x6fba588c",
"td_name": ".?AVCEffectFlameStrikeTwo@@"
}
}
}
},
"slot_hosts": [
"0x6f3df340",
"0x6f3e00c0",
"0x6f3f9170",
"0x6f404b00",
"0x6f404b90",
"0x6f404cd0",
"0x6f412f90",
"0x6f413760",
"0x6f413af0",
"0x6f413d30",
"0x6f413e80",
"0x6f413f40",
"0x6f4156c0",
"0x6f416400",
"0x6f416860",
"0x6f52f3e0",
"0x6f587750",
"0x6f588800",
"0x6f5bb9a0",
"0x6f5caaf0",
"0x6f5d2640"
],
"doc_presence": [
[
"e0247_rtti",
"docs/evidence/e0247.md",
"RTTI 名=**CEffectImage/CEffectImagePos/CEffectImageFogged**"
],
[
"r622_slot_family",
"docs/evidence/e0335.md",
"slot208/209 槽值 9 类既钉承载"
]
],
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
}
}
''')


# ---------- S0 identity ----------
check("S0.dll_sha", dll_sha == PIN["dll_sha"])

C72 = PIN["callees72"]
JB = PIN["join_base"]
build_known()

# ---------- S1 extent re-pin join (72, R626 PIN out2 zero drift) ----------
ok1 = True
for t in C72:
    hv = int(t, 16)
    ins, ext, note = walk(hv)
    p = PIN["bodies"][t]
    j = JB[t]
    if not (len(ins) == p["insns"] == j["insns"] and note == p["boundary"] == j["boundary"]
            and ext[1] - hv == p["bytes"] == j["bytes"]
            and hashlib.sha256(data[v2o(hv): v2o(hv) + p["bytes"]]).hexdigest() == p["sha"] == j["sha"]
            and data[v2o(hv): v2o(hv) + 8].hex() == p["head8"] == j["head8"]):
        ok1 = False
check("S1.extents_72", ok1)

# ---------- S2 full SEQ equality ----------
ok2 = True
for t in C72:
    ins, _, _ = walk(int(t, 16))
    if [[a, s, x] for a, s, x in ins] != PIN["bodies"][t]["seq"]:
        ok2 = False
check("S2.seq_72", ok2)

# ---------- S3 census three channels ----------
ok3 = True
for t in C72:
    c = PIN["census"][t]
    if not (rel_callers(int(t, 16), 0xE8) == c["e8"] and rel_callers(int(t, 16), 0xE9) == c["e9"]
            and dword_hits(int(t, 16)) == c["dw"]):
        ok3 = False
check("S3.census_72", ok3)

# ---------- S4 station windows ----------
build_known()
for k, v in PIN["anchor_bodies"].items():
    KNOWN.setdefault(int(k, 16), (v[0], v[1], v[2], v[3]))
ok4 = True
for t in C72:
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

# ---------- S5 third-level callees ----------
docs_files = sorted((Path(ROOT) / "docs").rglob("*.md"))
OUTS = PIN["out3"]
ok5 = True
for k, p in OUTS.items():
    hv = int(k, 16)
    ins, ext, note = walk(hv)
    if not (len(ins) == p["insns"] and note == p["boundary"] and ext[1] - hv == p["bytes"]
            and hashlib.sha256(data[v2o(hv): v2o(hv) + p["bytes"]]).hexdigest() == p["sha"]
            and data[v2o(hv): v2o(hv) + 8].hex() == p["head8"]):
        ok5 = False
check("S5.out3_extents", ok5)
zero = [k for k, p in OUTS.items() if not any(
    re.search(k[2:].encode(), f.read_bytes(), re.IGNORECASE) for f in docs_files)]
check("S5.docs_zero_set", sorted(zero) == sorted(k for k, p in OUTS.items() if p["docs_zero"]))
ok5b = True
for t in C72:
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


def col_td_name(col_va):
    o = v2o(col_va)
    if o is None:
        return None
    sig = int.from_bytes(data[o: o + 4], "little", signed=True)
    td = int.from_bytes(data[o + 12: o + 16], "little")
    if sig != 0 or td == 0:
        return None
    oo = v2o(td + 8)
    if oo is None:
        return None
    end = data.find(b"\x00", oo, oo + 96)
    if end < 0:
        return None
    nm = data[oo:end].decode("utf-8", "replace")
    if not nm.startswith(".?A"):
        return None
    return nm


# ---------- S7 vtable slot attribution (21 pure-slot hosts) ----------
ok7 = True
for h, rec in PIN["vtables"].items():
    sites = []
    for nm, lst in rec["dw_sites"].items():
        sites.extend(lst)
    for site_s in sites:
        site = int(site_s, 16)
        found = None
        for j in range(1, 520):
            vtbase = site - 4 * j
            col_ptr_o = v2o(vtbase - 4)
            if col_ptr_o is None:
                continue
            col_ptr = int.from_bytes(data[col_ptr_o: col_ptr_o + 4], "little")
            if col_ptr == 0:
                continue
            nm = col_td_name(col_ptr)
            if nm is None:
                continue
            found = {"vtbase": hex(vtbase), "slot": j, "col": hex(col_ptr),
                     "sig": 0, "td": None, "td_name": nm}
            break
        exp = rec["rows"][site_s]
        got_cmp = None if found is None else {k: found[k] for k in ("vtbase", "slot", "col", "td_name")}
        exp_cmp = None if exp is None else {k: exp[k] for k in ("vtbase", "slot", "col", "td_name")}
        if got_cmp != exp_cmp:
            ok7 = False
check("S7.vtables", ok7)
check("S7.slot_hosts_count", len(PIN["slot_hosts"]) == 21 and sorted(PIN["vtables"]) == sorted(PIN["slot_hosts"]))

# ---------- S8 doc presence ----------
for name, path, needle in PIN["doc_presence"]:
    b = (Path(ROOT) / path).read_bytes()
    check(f"S8.{name}", needle.encode("utf-8") in b)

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


A("CALLEE72 G0 identity＝Game.dll sha256 " + P["dll_sha"][:16] + "…" + P["dll_sha"][-4:]
  + "＝battle 台账 R627＝R626 节沿留移交①兑现＝新登记出站 callee 72 枚 own-body 逐句展开＋余力②兑现＝纯 slot 表驱动宿主 21 件 vtable slot 归属全表（e0247 COL@[-4] 回扫配方·TD 类名机读）＝零桥 capstone＋PE 直读 零新 REA job〔查库先行＝72 靶 extent 全 R626 PIN out2 既钉（probe_e0335_host40_ev.py 机读提取零手抄）＝own-body SEQ 机读层全库零在档空洞成立（python os.walk 逐文件字节检索·R626 后零消费命中）＝三级出站 callee 去重 120 枚归容〕")

A("")
A("== S1 主面① 72 枚 callee own-body 逐句（extent R626 live join 零漂移·机械画像） ==")
for t in C72:
    A("·" + one(t))

A("")
A("== S2 主面② 站窗 caller 谱亮点 ==")
big = sorted(C72, key=lambda t: -len(CC[t]["e8"]))[:8]
A("E8 大站面 callee＝" + "；".join(f"{t} E8={len(CC[t]['e8'])}" for t in big) + "＝高度共享小函数域（getter/predicate 形）")
A("极小体＝" + "；".join(f"{t} {B[t]['bytes']}B/{B[t]['insns']} {B[t]['term']}" for t in C72 if B[t]["bytes"] <= 8)
  + "＝纯转发形")
A("dw 多站面＝" + "；".join(f"{t} dw {({s: len(v) for s, v in CC[t]['dw'].items()})}" for t in C72 if len(CC[t]["dw"]) == 1 and sum(len(v) for v in CC[t]["dw"].values()) >= 6)
  + "＝vtable 多 slot 表成员（0x6f6a10d0 .rdata 恰 71 站＝大表共享体）")

A("")
A("== S3 主面③ 余力② 21 宿主 vtable slot 归属全表（COL@[-4] sig=0 回扫·TD+8 类名机读·e0247 配方） ==")
for h in P["slot_hosts"]:
    rec = P["vtables"][h]
    rows = rec["rows"]
    items = [f"{s}→{r['vtbase']} slot{r['slot']} {r['td_name']}" for s, r in sorted(rows.items(), key=lambda kv: kv[1]["slot"] if kv[1] else 0)]
    A(f"·{h}＝" + "；".join(items))
A("归属谱机读判读＝CAbilityQueue/CAbilityAwaken/CAbilityRevive 三族同 slot 镜像（s112/s113/s156/s166/s190/s206/s207/s211 等）＝派生类同槽覆写布局；0x6f52f3e0 十四站全 slot257 跨 "
  + str(len({r["td_name"] for r in P["vtables"]["0x6f52f3e0"]["rows"].values()}))
  + " 类（CAbilityMorph/CAbilityChemicalRage/CAbilityBearForm/CAbilityBurrow 等＝多态共享体跨类 vtable 同槽）＝R622 face五 slot208/209 多类共享同谱形；Factory 双件（CAbilityFactory/CABuffFactory）与 CEffectFlameStrikeTwo slot3＝工厂/特效创建域（类名＝RTTI 名串机读·语义不猜）")

A("")
A("== S4 主面④ 三级出站 callee 归容（docs 全库 grep·python os.walk 通道） ==")
zc = sorted((k for k, p in P["out3"].items() if p["docs_zero"]), key=lambda x: int(x, 16))
A("72 体出站 callee 去重 120 枚＝docs 零命中新登记面恰 " + str(len(zc)) + " 枚（extent 本刀新钉·登记不展开 own-body 逐句＝域窗沿留）＝"
  + "；".join(f"{k} {p['bytes']}B/{p['insns']} {p['boundary']}" for k, p in sorted(P["out3"].items(), key=lambda x: int(x[0], 16)) if p["docs_zero"]))
A("前刀已钉 join 60 枚（R624/R626 PIN live join）＋既档命中（0x6f038ae0/0x6f668890/0x6f037350/0x6f02fbf0/0x6f667470/0x6f46f440/0x6f3e4860 等）＝引用即闭零重证")

A("")
A("== S5 勘正登记（R626 归属窗＝本窗世系自勘） ==")
A("e0335 HOST40-EV 面二行「纯 slot 表驱动形…恰 21 件 {硬编码 22 地址清单}」自相矛盾＝机读公式名单恰 21 件、硬编码清单多列 0x6f563d20（其 census E8=1＝E8 直调形非 slot 表驱动）＝清单笔误实锤＝本节勘正：21 件机读名单以本探针 S7 slot_hosts 为准（0x6f563d20 除名）；e0335 HOST40-EV 原文不回改（勘正指针随本节）＝R626 收班简报会话外手写「22/16/2」同源手抄错一并勘正（机读真值 21/28/5·分类含交叉计数非互斥）")

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("72 体身份汇总（机读形）＝小函数共享域（E8 大站面 getter/predicate 形）＋纯转发形（≤8B 体）＋vtable 多 slot 表成员（0x6f6a10d0 .rdata 恰 71 站）等＝域偏移语义/id 业务名 UNPROVEN 不猜；vtable 归属＝RTTI 名串机读事实（.?AV…@@ 解码）非域词发明＝slot 槽业务语义归域词窗沿留")

A("")
A("== 沿留移交（R628 起·按需域窗） ==")
A("①三级新登记 callee " + str(len(zc)) + " 枚 own-body 逐句＝②vtable slot 槽业务语义＝域词窗沿留＝③R622③④⑤＋R623①–④＋R624③④＋R626③④承原样＝**R626 节沿留移交①「新登记出站 callee 72 枚 own-body 逐句」就此闭合＋沿留②「纯 slot 表驱动宿主 vtable slot 归属全表」就此闭合（落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_callee72_ev.py（builder .local/callee72-ev-r627/ 不入仓·PIN 自 Game.dll 机械读数＋R626 PIN join 基准机读提取）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"CALLEE72" not in _old:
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
