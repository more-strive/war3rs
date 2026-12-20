# -*- coding: utf-8 -*-
"""BATTLE-HOST40-EV probe: battle ledger R626 = R624 leftover-1 = 40 new hosts
own-body expansion (+ leftover-2 = 11 newly-registered out-callees own-body).

Zero bridge capstone + PE direct read. Zero REA job. Zero execution.
PIN below was machine-read from Game.dll by the builder
(.local/newhost9-ev-r624/gen_probe.py); runtime recomputes everything and compares.
Extent join base = R624 probe PIN (probe_e0335_newhost9_ev.py hosts /
out_callees, 51 entries machine-extracted). Doc joins: e0256 s8.2 / e0308 /
e0340 / e0250 / e0294 / e0330 / e0333 (segment-level prior records).
Usage: python -I probe_e0335_host40_ev.py [--write|--check]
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
SUMMARY = ROOT + "/evidence/summaries/e0335-host40-ev.txt"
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
"targets": [
"0x6f045e90",
"0x6f0461f0",
"0x6f046470",
"0x6f34f1a0",
"0x6f3dac10",
"0x6f3df340",
"0x6f3e00c0",
"0x6f3e4a20",
"0x6f3e4c50",
"0x6f3f0360",
"0x6f3f90a0",
"0x6f3f9170",
"0x6f3f9260",
"0x6f3fb230",
"0x6f400710",
"0x6f404910",
"0x6f404b00",
"0x6f404b90",
"0x6f404cd0",
"0x6f405270",
"0x6f405770",
"0x6f405800",
"0x6f408d70",
"0x6f40bc30",
"0x6f40c050",
"0x6f40f550",
"0x6f412f90",
"0x6f413760",
"0x6f413af0",
"0x6f413d30",
"0x6f413e80",
"0x6f413f40",
"0x6f4156c0",
"0x6f416400",
"0x6f416860",
"0x6f46e0b0",
"0x6f52f3e0",
"0x6f563d20",
"0x6f570f20",
"0x6f587750",
"0x6f588800",
"0x6f5bb9a0",
"0x6f5caaf0",
"0x6f5d2640",
"0x6f606560",
"0x6f62e960",
"0x6f65aa20",
"0x6f66b260",
"0x6f6bb9e0",
"0x6f89ba40",
"0x6f89fef0"
],
"callees11": [
"0x6f045e90",
"0x6f0461f0",
"0x6f046470",
"0x6f34f1a0",
"0x6f3fb230",
"0x6f404910",
"0x6f40c050",
"0x6f66b260",
"0x6f65aa20",
"0x6f405800",
"0x6f405770"
],
"join_base": {
"0x6f045e90": {
"bytes": 48,
"insns": 20,
"boundary": "seamless",
"sha": "e0a685e9c935eb054922e440449be26ee888dc4a3d8865811fa816087916a657",
"head8": "558bec56578bf98b"
},
"0x6f0461f0": {
"bytes": 99,
"insns": 40,
"boundary": "ret+cc(12)",
"sha": "437c185b8a426c27ef2334b42177fab204473eb684364cd0f91157f728653bc1",
"head8": "558bec53568bf157"
},
"0x6f046470": {
"bytes": 97,
"insns": 40,
"boundary": "ret+cc(12)",
"sha": "711095b85a900d4113e109759be731de9ff469cb8707617e055bb44870e1877e",
"head8": "558bec5356578bf9"
},
"0x6f34f1a0": {
"bytes": 132,
"insns": 49,
"boundary": "ret+cc(12)",
"sha": "e1aa69ef617d89c094e32c9ea197ff83aa0c8a037bf7bf64a994208003644a96",
"head8": "558bec56578bf9e8"
},
"0x6f3dac10": {
"bytes": 542,
"insns": 191,
"boundary": "ret+cc(2)",
"sha": "45afaa84a06f077b4f19d5b4ec134db588edc143e63980a732860cfada5d6772",
"head8": "558bec83ec445356"
},
"0x6f3df340": {
"bytes": 524,
"insns": 179,
"boundary": "jmp+cc(4)",
"sha": "8e2ff94d0beaf4955526bed91d87587bd1de11e519c59961d72df0c05bcf54a6",
"head8": "558bec6aff68405a"
},
"0x6f3e00c0": {
"bytes": 604,
"insns": 192,
"boundary": "ret+cc(4)",
"sha": "0fef7f2e670f668fb93aca7f6a9a923e4c0b9c6bd539fcc6d04ea5e587c571fd",
"head8": "558bec6aff68005b"
},
"0x6f3e4a20": {
"bytes": 553,
"insns": 188,
"boundary": "ret+cc(7)",
"sha": "9c9322ede107a51eaa4b218f08f2239d1c3938116b234aed250ac14eadca6c14",
"head8": "558bec83ec4c538b"
},
"0x6f3e4c50": {
"bytes": 636,
"insns": 184,
"boundary": "ret+cc(4)",
"sha": "d15cdf5d7c73b5f6b1c4dd95fc4123fb30ce6d35f37b9f5395ec60192c8ee654",
"head8": "558bec81ec940000"
},
"0x6f3f0360": {
"bytes": 1418,
"insns": 380,
"boundary": "ret+cc(6)",
"sha": "20625a393dbdc89eb7a9b46fc6909c4fd45fbd297c3079a2e489abf4dd8429c2",
"head8": "558bec6aff68fb64"
},
"0x6f3f90a0": {
"bytes": 196,
"insns": 73,
"boundary": "ret+cc(12)",
"sha": "ffc097112e4201ff3acfd13373d058b821042dcecf4f528b98a2f53d16ff51d7",
"head8": "558bec518b413085"
},
"0x6f3f9170": {
"bytes": 231,
"insns": 87,
"boundary": "ret+cc(9)",
"sha": "7b9d4e8a692d15879e9fcd32f5ec8d337bcd88a2dcb734834bf06e04ae32c794",
"head8": "558bec83ec08568b"
},
"0x6f3f9260": {
"bytes": 184,
"insns": 70,
"boundary": "ret+cc(8)",
"sha": "1e71694b71593d83447fdd9f8a5a41ebdc0eb89e396258ac787f843f42564b9e",
"head8": "558bec8b413083ec"
},
"0x6f3fb230": {
"bytes": 303,
"insns": 92,
"boundary": "ret+cc(1)",
"sha": "34be7d63a62e917229ad13114a82d0552655615f955bb014b9b059c6fab84e1c",
"head8": "558bec83ec18566a"
},
"0x6f400710": {
"bytes": 103,
"insns": 40,
"boundary": "ret+cc(9)",
"sha": "74c3f460e6c1d4de583ff1d48c61c3e02425f3e7fd2480954af8f04131f8c302",
"head8": "56578bf98b773085"
},
"0x6f404910": {
"bytes": 303,
"insns": 92,
"boundary": "ret+cc(1)",
"sha": "75aa0c58e0989086a8e4d65e22333e46e60f696f53d2af2273f3d76b9d58758e",
"head8": "558bec83ec18566a"
},
"0x6f404b00": {
"bytes": 138,
"insns": 59,
"boundary": "ret+cc(6)",
"sha": "3aa68cfab3b7d181c103b15a89348e52e2ab975c32d35e5d29e238572536d9b1",
"head8": "558bec518b413085"
},
"0x6f404b90": {
"bytes": 228,
"insns": 94,
"boundary": "ret+cc(12)",
"sha": "0418fd4dcd92ec7601bfcc772cff9b349213ee9228fce811b2c882f93df882b8",
"head8": "558bec5153568bf1"
},
"0x6f404cd0": {
"bytes": 152,
"insns": 62,
"boundary": "ret+cc(8)",
"sha": "11d5c08a0b381bdc45df0c0b009dda8650b0b8b8665901cecd9d9caba517e8d4",
"head8": "558bec8b413083ec"
},
"0x6f405270": {
"bytes": 297,
"insns": 105,
"boundary": "ret+cc(7)",
"sha": "7b6516ae28446adb48d525b715ebdd76dc6423bd6b3ccbaf82516120614aa14c",
"head8": "558bec51568b7508"
},
"0x6f405770": {
"bytes": 140,
"insns": 51,
"boundary": "ret+cc(4)",
"sha": "d92518308350b032371d50246cc6656f1239cc03e89e2176332f3534932d6126",
"head8": "558bec6aff685889"
},
"0x6f405800": {
"bytes": 140,
"insns": 51,
"boundary": "ret+cc(4)",
"sha": "8e32af23822d919c0452f858e568e82357ba22f8fb97efe388f4d03f45cdb6e7",
"head8": "558bec6aff688889"
},
"0x6f408d70": {
"bytes": 431,
"insns": 127,
"boundary": "ret+cc(1)",
"sha": "1e353de5aa7f5d528051fadcaa47d697e31f6c86c248b7763ab3eee4998b55d3",
"head8": "558bec81ec880100"
},
"0x6f40bc30": {
"bytes": 438,
"insns": 154,
"boundary": "ret+cc(10)",
"sha": "4bb3e2118ae4db866b837bca2754278d614a7a16825578f184871ef5fcbdbb1b",
"head8": "558bec51535657ff"
},
"0x6f40c050": {
"bytes": 359,
"insns": 128,
"boundary": "ret+cc(9)",
"sha": "db5ce924612e2702c0d421ac55ba9610ce34964aa2592e84bb56bf280d8b0e13",
"head8": "558bec6aff68988d"
},
"0x6f40f550": {
"bytes": 159,
"insns": 64,
"boundary": "ret+cc(1)",
"sha": "ac8c7dc85cc4222296a562b605d095ea98df62af8c6ed819f393abd22b09619c",
"head8": "558bec518b413085"
},
"0x6f412f90": {
"bytes": 381,
"insns": 130,
"boundary": "ret+cc(3)",
"sha": "48384de73bd80dd5d9b730d2bfee16f6a5b0f28fe71727c066b1c52fd0face6d",
"head8": "558bec83ec10837d"
},
"0x6f413760": {
"bytes": 435,
"insns": 145,
"boundary": "ret+cc(12)",
"sha": "29e5de40346b65a3346ee4c93a0c649867bea67e1a9bb02e27428391515688f8",
"head8": "558bec83ec0c5657"
},
"0x6f413af0": {
"bytes": 303,
"insns": 102,
"boundary": "ret+cc(1)",
"sha": "28bf16cf96b3f25da6ee1a48d7777068ae0652a71df489ffec2cc829c713cfac",
"head8": "558bec83ec085356"
},
"0x6f413d30": {
"bytes": 214,
"insns": 78,
"boundary": "ret+cc(10)",
"sha": "20242bf529b7e873783e6f3d34d2d903e7b3b051c32ada4898ef0992cb787a16",
"head8": "558bec51837d0800"
},
"0x6f413e80": {
"bytes": 182,
"insns": 65,
"boundary": "ret+cc(10)",
"sha": "1f0d5d7ca325ca5b3e375306b023c9b34affa1c3ce3c64eeb7ffb259c8f9a43f",
"head8": "558bec51837d0800"
},
"0x6f413f40": {
"bytes": 146,
"insns": 51,
"boundary": "ret+cc(12)",
"sha": "e9acccbd2dafacfb81e84d4026a0bcaec0309cb83b66c3253b41d89837eed030",
"head8": "558bec837d08000f"
},
"0x6f4156c0": {
"bytes": 394,
"insns": 124,
"boundary": "ret+cc(6)",
"sha": "275e223bee11f505d1afd44bbf4780b1954e567c60197e15f082fd5ce44b2bde",
"head8": "558bec81ec900100"
},
"0x6f416400": {
"bytes": 602,
"insns": 195,
"boundary": "ret+cc(6)",
"sha": "d87eca7709f8b0afb7fde59f3a83f78d37be1b1f7535253203e7bdfcbdef1b1c",
"head8": "558bec81ec380100"
},
"0x6f416860": {
"bytes": 376,
"insns": 123,
"boundary": "ret+cc(8)",
"sha": "ee3ef20b6f369bcca7c692cd25f374fa33e00db2bd3aedbb65fc634f3647fac9",
"head8": "558bec81ec300100"
},
"0x6f46e0b0": {
"bytes": 94,
"insns": 35,
"boundary": "ret+cc(2)",
"sha": "0137de2cf9614fa1e0be6e595324434f54440afba750e38ba34eede0462fc88d",
"head8": "568bf1ff86580100"
},
"0x6f52f3e0": {
"bytes": 232,
"insns": 87,
"boundary": "ret+cc(8)",
"sha": "b268fa4fea55263e4d819ec9c31f3160b4a705c5b40913595151d5036cd9cfa2",
"head8": "558bec83ec08568b"
},
"0x6f563d20": {
"bytes": 438,
"insns": 147,
"boundary": "ret+cc(10)",
"sha": "c4c967d536b04bef14fb16d4b5f3c159f0c059c6a14386df4a51b270afa72622",
"head8": "558bec51538b5d08"
},
"0x6f570f20": {
"bytes": 425,
"insns": 152,
"boundary": "ret+cc(7)",
"sha": "308a8a3bdf5ef0a63f6b4d47359bc43e1ca7b7199a2534e3aaaa1ff43d507b28",
"head8": "558bec5153568bf1"
},
"0x6f587750": {
"bytes": 427,
"insns": 154,
"boundary": "ret+cc(5)",
"sha": "3ceb6fa5b273f60107199750d1bd4ed50599f1af2330fb90a49947420963475d",
"head8": "558bec8b450883ec"
},
"0x6f588800": {
"bytes": 489,
"insns": 166,
"boundary": "ret+cc(7)",
"sha": "4438f44da95e43ed437c989de9280357d54fce6a5d3ac2b30718bfca14a63be9",
"head8": "558bec8b450883ec"
},
"0x6f5bb9a0": {
"bytes": 72,
"insns": 28,
"boundary": "ret+cc(8)",
"sha": "a120b4d6cce0f230d4d33840e060bf3aeb4b26b75a81d538b7931bf611753f6c",
"head8": "568bf1578b7e3085"
},
"0x6f5caaf0": {
"bytes": 291,
"insns": 94,
"boundary": "ret+cc(12)",
"sha": "e94044340f3d674fcc2ad8ba7ec7c0cac5cfcd0e0a1d14df6ad005f04e9d729b",
"head8": "558bec53568b750c"
},
"0x6f5d2640": {
"bytes": 323,
"insns": 116,
"boundary": "ret+cc(12)",
"sha": "edb5715cfd31b2ec44ccb8878e65bc7fa005839cbfd33aede8fcdaeb69481231",
"head8": "558bec8b55088b42"
},
"0x6f606560": {
"bytes": 171,
"insns": 65,
"boundary": "ret+cc(5)",
"sha": "606765b9a39eda02f9f3b9fa85794e01a4bc2905f3af1f22291dd68b792726e4",
"head8": "558bec51538bd98b"
},
"0x6f62e960": {
"bytes": 1412,
"insns": 474,
"boundary": "ret+cc(12)",
"sha": "049c94c88f03839b1acdf0f375275eb61e428ac85e3577d266e2e099ab708345",
"head8": "558bec83ec445356"
},
"0x6f65aa20": {
"bytes": 184,
"insns": 65,
"boundary": "ret+cc(8)",
"sha": "f0d6a42ea9832adfcffda471c9f19232f0d22e3e5785ea72926aa1f7833a6c02",
"head8": "558bec53568bf18b"
},
"0x6f66b260": {
"bytes": 455,
"insns": 150,
"boundary": "ret+cc(9)",
"sha": "d1841f7c9a6d591fdd22fa3765f55cd044f374462da1edc3b49e93de112084d6",
"head8": "558bec6aff6820a7"
},
"0x6f6bb9e0": {
"bytes": 237,
"insns": 89,
"boundary": "ret+cc(3)",
"sha": "718b2b6cd23412a535b6960dc7f7a16933b83cb9ea49186e8aa3c33cd631a062",
"head8": "558bec8b55088b42"
},
"0x6f89ba40": {
"bytes": 372,
"insns": 135,
"boundary": "ret+cc(12)",
"sha": "99d278f20f1be3ee97ec207215c586a670e6e72aa577259dc13085da64518509",
"head8": "558bec6aff683017"
},
"0x6f89fef0": {
"bytes": 573,
"insns": 201,
"boundary": "ret+cc(3)",
"sha": "4a0eb6c9c17be964622f28e3077c96290a7a098d11efee70d467332fac46f063",
"head8": "558bec6aff684019"
}
},
"bodies": {
"0x6f045e90": {
"start": 1862557328,
"end": 1862557376,
"bytes": 48,
"insns": 20,
"boundary": "seamless",
"sha": "e0a685e9c935eb054922e440449be26ee888dc4a3d8865811fa816087916a657",
"head8": "558bec56578bf98b",
"seq": [
[
1862557328,
1,
"push ebp"
],
[
1862557329,
2,
"mov ebp, esp"
],
[
1862557331,
1,
"push esi"
],
[
1862557332,
1,
"push edi"
],
[
1862557333,
2,
"mov edi, ecx"
],
[
1862557335,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1862557338,
3,
"mov edx, dword ptr [ecx + 0xc]"
],
[
1862557341,
3,
"mov ecx, dword ptr [ecx + 8]"
],
[
1862557344,
5,
"call 0x6f037350"
],
[
1862557349,
3,
"mov edx, dword ptr [edi + 0xc]"
],
[
1862557352,
2,
"mov esi, eax"
],
[
1862557354,
3,
"mov ecx, dword ptr [edi + 8]"
],
[
1862557357,
5,
"call 0x6f037350"
],
[
1862557362,
1,
"push esi"
],
[
1862557363,
2,
"mov ecx, eax"
],
[
1862557365,
5,
"call 0x6f10cf30"
],
[
1862557370,
1,
"pop edi"
],
[
1862557371,
1,
"pop esi"
],
[
1862557372,
1,
"pop ebp"
],
[
1862557373,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1862557344,
"0x6f037350"
],
[
1862557357,
"0x6f037350"
],
[
1862557365,
"0x6f10cf30"
]
],
"vt_calls": []
},
"0x6f0461f0": {
"start": 1862558192,
"end": 1862558291,
"bytes": 99,
"insns": 40,
"boundary": "ret+cc(12)",
"sha": "437c185b8a426c27ef2334b42177fab204473eb684364cd0f91157f728653bc1",
"head8": "558bec53568bf157",
"seq": [
[
1862558192,
1,
"push ebp"
],
[
1862558193,
2,
"mov ebp, esp"
],
[
1862558195,
1,
"push ebx"
],
[
1862558196,
1,
"push esi"
],
[
1862558197,
2,
"mov esi, ecx"
],
[
1862558199,
1,
"push edi"
],
[
1862558200,
3,
"mov edx, dword ptr [esi + 0xc]"
],
[
1862558203,
3,
"mov ecx, dword ptr [esi + 8]"
],
[
1862558206,
5,
"call 0x6f037350"
],
[
1862558211,
3,
"mov edi, dword ptr [ebp + 8]"
],
[
1862558214,
2,
"mov ebx, eax"
],
[
1862558216,
3,
"mov edx, dword ptr [edi + 0xc]"
],
[
1862558219,
3,
"mov ecx, dword ptr [edi + 8]"
],
[
1862558222,
5,
"call 0x6f037350"
],
[
1862558227,
2,
"mov edx, dword ptr [esi]"
],
[
1862558229,
2,
"mov ecx, esi"
],
[
1862558231,
3,
"mov dword ptr [ebp + 8], eax"
],
[
1862558234,
3,
"call dword ptr [edx + 0x14]"
],
[
1862558237,
2,
"mov ecx, ebx"
],
[
1862558239,
5,
"call 0x6f10bd40"
],
[
1862558244,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1862558247,
2,
"cmp eax, esi"
],
[
1862558249,
2,
"je 0x6f04624c"
],
[
1862558251,
2,
"mov eax, dword ptr [edi]"
],
[
1862558253,
2,
"mov ecx, edi"
],
[
1862558255,
3,
"call dword ptr [eax + 0x14]"
],
[
1862558258,
3,
"push dword ptr [ebp + 0x10]"
],
[
1862558261,
2,
"mov ecx, eax"
],
[
1862558263,
3,
"push dword ptr [ebp + 0xc]"
],
[
1862558266,
3,
"push dword ptr [ebx + 0x14]"
],
[
1862558269,
5,
"call 0x6f039070"
],
[
1862558274,
2,
"push 1"
],
[
1862558276,
1,
"push esi"
],
[
1862558277,
2,
"mov ecx, ebx"
],
[
1862558279,
5,
"call 0x6f10c9f0"
],
[
1862558284,
1,
"pop edi"
],
[
1862558285,
1,
"pop esi"
],
[
1862558286,
1,
"pop ebx"
],
[
1862558287,
1,
"pop ebp"
],
[
1862558288,
3,
"ret 0xc"
]
],
"term": "ret 0xc",
"r624_join": true,
"out_calls": [
[
1862558206,
"0x6f037350"
],
[
1862558222,
"0x6f037350"
],
[
1862558239,
"0x6f10bd40"
],
[
1862558269,
"0x6f039070"
],
[
1862558279,
"0x6f10c9f0"
]
],
"vt_calls": [
[
1862558234,
"call dword ptr [edx + 0x14]"
],
[
1862558255,
"call dword ptr [eax + 0x14]"
]
]
},
"0x6f046470": {
"start": 1862558832,
"end": 1862558929,
"bytes": 97,
"insns": 40,
"boundary": "ret+cc(12)",
"sha": "711095b85a900d4113e109759be731de9ff469cb8707617e055bb44870e1877e",
"head8": "558bec5356578bf9",
"seq": [
[
1862558832,
1,
"push ebp"
],
[
1862558833,
2,
"mov ebp, esp"
],
[
1862558835,
1,
"push ebx"
],
[
1862558836,
1,
"push esi"
],
[
1862558837,
1,
"push edi"
],
[
1862558838,
2,
"mov edi, ecx"
],
[
1862558840,
3,
"mov edx, dword ptr [edi + 0xc]"
],
[
1862558843,
3,
"mov ecx, dword ptr [edi + 8]"
],
[
1862558846,
5,
"call 0x6f037350"
],
[
1862558851,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1862558854,
2,
"mov ebx, eax"
],
[
1862558856,
3,
"mov edx, dword ptr [esi + 0xc]"
],
[
1862558859,
3,
"mov ecx, dword ptr [esi + 8]"
],
[
1862558862,
5,
"call 0x6f037350"
],
[
1862558867,
2,
"mov edx, dword ptr [edi]"
],
[
1862558869,
2,
"mov ecx, edi"
],
[
1862558871,
3,
"mov dword ptr [ebp + 8], eax"
],
[
1862558874,
3,
"call dword ptr [edx + 0x14]"
],
[
1862558877,
2,
"mov edx, dword ptr [esi]"
],
[
1862558879,
2,
"mov ecx, esi"
],
[
1862558881,
3,
"call dword ptr [edx + 0x14]"
],
[
1862558884,
3,
"push dword ptr [ebp + 0xc]"
],
[
1862558887,
2,
"mov ecx, eax"
],
[
1862558889,
3,
"push dword ptr [ebx + 0x14]"
],
[
1862558892,
5,
"call 0x6f039540"
],
[
1862558897,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1862558900,
2,
"mov ecx, ebx"
],
[
1862558902,
1,
"push esi"
],
[
1862558903,
5,
"call 0x6f10cf30"
],
[
1862558908,
2,
"test eax, eax"
],
[
1862558910,
2,
"je 0x6f0464ca"
],
[
1862558912,
2,
"push 0"
],
[
1862558914,
1,
"push esi"
],
[
1862558915,
2,
"mov ecx, ebx"
],
[
1862558917,
5,
"call 0x6f10c9f0"
],
[
1862558922,
1,
"pop edi"
],
[
1862558923,
1,
"pop esi"
],
[
1862558924,
1,
"pop ebx"
],
[
1862558925,
1,
"pop ebp"
],
[
1862558926,
3,
"ret 8"
]
],
"term": "ret 8",
"r624_join": true,
"out_calls": [
[
1862558846,
"0x6f037350"
],
[
1862558862,
"0x6f037350"
],
[
1862558892,
"0x6f039540"
],
[
1862558903,
"0x6f10cf30"
],
[
1862558917,
"0x6f10c9f0"
]
],
"vt_calls": [
[
1862558874,
"call dword ptr [edx + 0x14]"
],
[
1862558881,
"call dword ptr [edx + 0x14]"
]
]
},
"0x6f34f1a0": {
"start": 1865740704,
"end": 1865740836,
"bytes": 132,
"insns": 49,
"boundary": "ret+cc(12)",
"sha": "e1aa69ef617d89c094e32c9ea197ff83aa0c8a037bf7bf64a994208003644a96",
"head8": "558bec56578bf9e8",
"seq": [
[
1865740704,
1,
"push ebp"
],
[
1865740705,
2,
"mov ebp, esp"
],
[
1865740707,
1,
"push esi"
],
[
1865740708,
1,
"push edi"
],
[
1865740709,
2,
"mov edi, ecx"
],
[
1865740711,
5,
"call 0x6f30e9a0"
],
[
1865740716,
2,
"test eax, eax"
],
[
1865740718,
2,
"jne 0x6f34f1fb"
],
[
1865740720,
6,
"mov ecx, dword ptr [0x6fbe4238]"
],
[
1865740726,
4,
"movzx eax, word ptr [ecx + 0x28]"
],
[
1865740730,
1,
"push eax"
],
[
1865740731,
5,
"call 0x6f1c3330"
],
[
1865740736,
3,
"mov esi, dword ptr [eax + 0x34]"
],
[
1865740739,
2,
"mov ecx, esi"
],
[
1865740741,
5,
"call 0x6f272610"
],
[
1865740746,
3,
"cmp eax, 1"
],
[
1865740749,
2,
"jne 0x6f34f21e"
],
[
1865740751,
2,
"mov ecx, esi"
],
[
1865740753,
5,
"call 0x6f272380"
],
[
1865740758,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1865740761,
2,
"cmp esi, eax"
],
[
1865740763,
2,
"jne 0x6f34f21e"
],
[
1865740765,
2,
"mov ecx, esi"
],
[
1865740767,
5,
"call 0x6f66e710"
],
[
1865740772,
2,
"test eax, eax"
],
[
1865740774,
2,
"je 0x6f34f21e"
],
[
1865740776,
2,
"push 1"
],
[
1865740778,
2,
"mov ecx, esi"
],
[
1865740780,
5,
"call 0x6f66ea60"
],
[
1865740785,
2,
"test eax, eax"
],
[
1865740787,
2,
"jne 0x6f34f206"
],
[
1865740789,
1,
"pop edi"
],
[
1865740790,
1,
"pop esi"
],
[
1865740791,
1,
"pop ebp"
],
[
1865740792,
3,
"ret 4"
],
[
1865740795,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1865740798,
6,
"cmp eax, dword ptr [edi + 0x3b8]"
],
[
1865740804,
2,
"jne 0x6f34f21e"
],
[
1865740806,
6,
"mov ecx, dword ptr [edi + 0x3c4]"
],
[
1865740812,
2,
"push 2"
],
[
1865740814,
5,
"call 0x6f398dd0"
],
[
1865740819,
2,
"test eax, eax"
],
[
1865740821,
2,
"je 0x6f34f21e"
],
[
1865740823,
2,
"mov ecx, eax"
],
[
1865740825,
5,
"call 0x6f392790"
],
[
1865740830,
1,
"pop edi"
],
[
1865740831,
1,
"pop esi"
],
[
1865740832,
1,
"pop ebp"
],
[
1865740833,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1865740711,
"0x6f30e9a0"
],
[
1865740731,
"0x6f1c3330"
],
[
1865740741,
"0x6f272610"
],
[
1865740753,
"0x6f272380"
],
[
1865740767,
"0x6f66e710"
],
[
1865740780,
"0x6f66ea60"
],
[
1865740814,
"0x6f398dd0"
],
[
1865740825,
"0x6f392790"
]
],
"vt_calls": []
},
"0x6f3dac10": {
"start": 1866312720,
"end": 1866313262,
"bytes": 542,
"insns": 191,
"boundary": "ret+cc(2)",
"sha": "45afaa84a06f077b4f19d5b4ec134db588edc143e63980a732860cfada5d6772",
"head8": "558bec83ec445356",
"seq": [
[
1866312720,
1,
"push ebp"
],
[
1866312721,
2,
"mov ebp, esp"
],
[
1866312723,
3,
"sub esp, 0x44"
],
[
1866312726,
1,
"push ebx"
],
[
1866312727,
1,
"push esi"
],
[
1866312728,
1,
"push edi"
],
[
1866312729,
3,
"mov edi, dword ptr [ebp + 8]"
],
[
1866312732,
2,
"mov ebx, ecx"
],
[
1866312734,
2,
"mov ecx, edi"
],
[
1866312736,
5,
"call 0x6f668890"
],
[
1866312741,
2,
"mov esi, eax"
],
[
1866312743,
2,
"mov ecx, ebx"
],
[
1866312745,
1,
"push edi"
],
[
1866312746,
1,
"push esi"
],
[
1866312747,
3,
"mov dword ptr [ebp + 8], esi"
],
[
1866312750,
5,
"call 0x6f3dc700"
],
[
1866312755,
2,
"test eax, eax"
],
[
1866312757,
6,
"jne 0x6f3dae25"
],
[
1866312763,
3,
"push dword ptr [edi + 0x30]"
],
[
1866312766,
2,
"mov ecx, ebx"
],
[
1866312768,
1,
"push esi"
],
[
1866312769,
5,
"call 0x6f3fc4e0"
],
[
1866312774,
2,
"test eax, eax"
],
[
1866312776,
6,
"je 0x6f3dae25"
],
[
1866312782,
3,
"mov esi, dword ptr [ebx + 0x30]"
],
[
1866312785,
2,
"test esi, esi"
],
[
1866312787,
2,
"jne 0x6f3dac5e"
],
[
1866312789,
2,
"mov ecx, ebx"
],
[
1866312791,
5,
"call 0x6f038ae0"
],
[
1866312796,
2,
"mov esi, eax"
],
[
1866312798,
2,
"mov edx, dword ptr [esi]"
],
[
1866312800,
3,
"lea eax, [ebp - 0x44]"
],
[
1866312803,
1,
"push eax"
],
[
1866312804,
2,
"mov ecx, esi"
],
[
1866312806,
6,
"call dword ptr [edx + 0xb8]"
],
[
1866312812,
2,
"mov ecx, eax"
],
[
1866312814,
5,
"call 0x6f03b720"
],
[
1866312819,
3,
"mov eax, dword ptr [ebp - 0x44]"
],
[
1866312822,
2,
"push 1"
],
[
1866312824,
2,
"push 1"
],
[
1866312826,
3,
"mov dword ptr [ebp - 0x2c], eax"
],
[
1866312829,
3,
"mov eax, dword ptr [ebp - 0x40]"
],
[
1866312832,
2,
"push 0"
],
[
1866312834,
3,
"mov dword ptr [ebp - 0x28], eax"
],
[
1866312837,
3,
"mov eax, dword ptr [ebp - 0x3c]"
],
[
1866312840,
2,
"push 0"
],
[
1866312842,
3,
"mov dword ptr [ebp - 0x24], eax"
],
[
1866312845,
5,
"call 0x6f3f8250"
],
[
1866312850,
1,
"push eax"
],
[
1866312851,
2,
"mov ecx, esi"
],
[
1866312853,
5,
"call 0x6f46f440"
],
[
1866312858,
2,
"xor ecx, ecx"
],
[
1866312860,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1866312863,
7,
"mov dword ptr [ebp - 0x30], 0"
],
[
1866312870,
7,
"mov dword ptr [ebp - 0x34], 0"
],
[
1866312877,
7,
"mov dword ptr [ebp - 0x38], 0"
],
[
1866312884,
2,
"test eax, eax"
],
[
1866312886,
2,
"je 0x6f3dacd0"
],
[
1866312888,
3,
"lea ecx, [ebp - 0x38]"
],
[
1866312891,
1,
"push ecx"
],
[
1866312892,
2,
"mov ecx, eax"
],
[
1866312894,
5,
"call 0x6f3f9f00"
],
[
1866312899,
2,
"test eax, eax"
],
[
1866312901,
3,
"lea ecx, [ebp - 0x38]"
],
[
1866312904,
5,
"mov eax, 0"
],
[
1866312909,
3,
"cmove ecx, eax"
],
[
1866312912,
3,
"mov edx, dword ptr [edi + 0x30]"
],
[
1866312915,
3,
"lea eax, [ebp - 0x2c]"
],
[
1866312918,
2,
"push 0"
],
[
1866312920,
1,
"push ecx"
],
[
1866312921,
1,
"push eax"
],
[
1866312922,
2,
"mov ecx, esi"
],
[
1866312924,
5,
"call 0x6f650cb0"
],
[
1866312929,
2,
"mov edx, dword ptr [edi]"
],
[
1866312931,
2,
"xor ecx, ecx"
],
[
1866312933,
2,
"push 0"
],
[
1866312935,
2,
"push -1"
],
[
1866312937,
2,
"push 0"
],
[
1866312939,
2,
"push 0"
],
[
1866312941,
2,
"push 0"
],
[
1866312943,
2,
"push -1"
],
[
1866312945,
2,
"test eax, eax"
],
[
1866312947,
3,
"lea eax, [ebp - 0x28]"
],
[
1866312950,
2,
"push 1"
],
[
1866312952,
3,
"sete cl"
],
[
1866312955,
1,
"push ecx"
],
[
1866312956,
1,
"push eax"
],
[
1866312957,
3,
"lea eax, [ebp - 0x2c]"
],
[
1866312960,
2,
"mov ecx, edi"
],
[
1866312962,
1,
"push eax"
],
[
1866312963,
6,
"call dword ptr [edx + 0x180]"
],
[
1866312969,
2,
"push 0"
],
[
1866312971,
2,
"push 0"
],
[
1866312973,
2,
"push 0"
],
[
1866312975,
2,
"mov ecx, edi"
],
[
1866312977,
5,
"call 0x6f3fb060"
],
[
1866312982,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1866312985,
2,
"neg eax"
],
[
1866312987,
1,
"push eax"
],
[
1866312988,
2,
"mov ecx, esi"
],
[
1866312990,
5,
"call 0x6f23db10"
],
[
1866312995,
2,
"push 0"
],
[
1866312997,
2,
"push 0"
],
[
1866312999,
2,
"push 0"
],
[
1866313001,
2,
"mov ecx, edi"
],
[
1866313003,
5,
"call 0x6f404740"
],
[
1866313008,
2,
"neg eax"
],
[
1866313010,
2,
"mov ecx, esi"
],
[
1866313012,
1,
"push eax"
],
[
1866313013,
5,
"call 0x6f23db50"
],
[
1866313018,
1,
"push edi"
],
[
1866313019,
2,
"mov ecx, esi"
],
[
1866313021,
5,
"call 0x6f24bec0"
],
[
1866313026,
2,
"push 0"
],
[
1866313028,
5,
"mov edx, 0x6f99ccec"
],
[
1866313033,
5,
"mov ecx, 0x6f951b14"
],
[
1866313038,
5,
"call 0x6f02a380"
],
[
1866313043,
2,
"test eax, eax"
],
[
1866313045,
2,
"je 0x6f3dad67"
],
[
1866313047,
3,
"mov edx, dword ptr [edi + 0x30]"
],
[
1866313050,
3,
"lea ecx, [ebp - 4]"
],
[
1866313053,
5,
"call 0x6f67cec0"
],
[
1866313058,
3,
"lea eax, [ebp - 4]"
],
[
1866313061,
2,
"jmp 0x6f3dad99"
],
[
1866313063,
2,
"push 0"
],
[
1866313065,
5,
"push 0x6f99cd00"
],
[
1866313070,
5,
"mov edx, 0x6f951b14"
],
[
1866313075,
3,
"lea ecx, [ebp - 8]"
],
[
1866313078,
5,
"call 0x6f02a4b0"
],
[
1866313083,
3,
"lea eax, [ebp - 0xc]"
],
[
1866313086,
1,
"push eax"
],
[
1866313087,
6,
"lea ecx, [edi + 0xb8]"
],
[
1866313093,
5,
"call 0x6f03ae60"
],
[
1866313098,
3,
"lea eax, [ebp - 8]"
],
[
1866313101,
1,
"push eax"
],
[
1866313102,
3,
"lea edx, [ebp - 0xc]"
],
[
1866313105,
3,
"lea ecx, [ebp - 0x18]"
],
[
1866313108,
5,
"call 0x6f0527e0"
],
[
1866313113,
2,
"push 0"
],
[
1866313115,
5,
"push 0x6f99cd18"
],
[
1866313120,
5,
"mov edx, 0x6f951b14"
],
[
1866313125,
3,
"mov dword ptr [ebp + 8], eax"
],
[
1866313128,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866313131,
5,
"call 0x6f02a4b0"
],
[
1866313136,
4,
"movzx esi, byte ptr [esi + 0x30]"
],
[
1866313140,
3,
"lea eax, [ebp - 0x10]"
],
[
1866313143,
2,
"push 1"
],
[
1866313145,
5,
"push 0x502"
],
[
1866313150,
3,
"push dword ptr [ebp + 8]"
],
[
1866313153,
3,
"lea ecx, [ebp - 0x1c]"
],
[
1866313156,
1,
"push eax"
],
[
1866313157,
2,
"mov eax, dword ptr [edi]"
],
[
1866313159,
1,
"push ecx"
],
[
1866313160,
2,
"mov ecx, edi"
],
[
1866313162,
6,
"call dword ptr [eax + 0x130]"
],
[
1866313168,
2,
"mov edx, eax"
],
[
1866313170,
3,
"lea ecx, [ebp - 0x20]"
],
[
1866313173,
5,
"call 0x6f0527e0"
],
[
1866313178,
1,
"push eax"
],
[
1866313179,
1,
"push esi"
],
[
1866313180,
2,
"mov ecx, edi"
],
[
1866313182,
5,
"call 0x6f677ef0"
],
[
1866313187,
1,
"push edi"
],
[
1866313188,
2,
"mov ecx, ebx"
],
[
1866313190,
5,
"call 0x6f419c90"
],
[
1866313195,
2,
"push 0"
],
[
1866313197,
2,
"push 1"
],
[
1866313199,
2,
"push 0"
],
[
1866313201,
2,
"xor edx, edx"
],
[
1866313203,
2,
"mov ecx, edi"
],
[
1866313205,
5,
"call 0x6f35a010"
],
[
1866313210,
2,
"push 0"
],
[
1866313212,
2,
"mov ecx, edi"
],
[
1866313214,
5,
"call 0x6f67fa80"
],
[
1866313219,
2,
"mov ecx, edi"
],
[
1866313221,
5,
"call 0x6f673710"
],
[
1866313226,
3,
"mov ecx, dword ptr [ebp - 0x14]"
],
[
1866313229,
2,
"test ecx, ecx"
],
[
1866313231,
2,
"je 0x6f3dae17"
],
[
1866313233,
1,
"push edi"
],
[
1866313234,
5,
"call 0x6f40bfe0"
],
[
1866313239,
2,
"mov ecx, edi"
],
[
1866313241,
5,
"call 0x6f65ce20"
],
[
1866313246,
2,
"mov ecx, ebx"
],
[
1866313248,
5,
"call 0x6f3e4860"
],
[
1866313253,
1,
"pop edi"
],
[
1866313254,
1,
"pop esi"
],
[
1866313255,
1,
"pop ebx"
],
[
1866313256,
2,
"mov esp, ebp"
],
[
1866313258,
1,
"pop ebp"
],
[
1866313259,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1866312736,
"0x6f668890"
],
[
1866312750,
"0x6f3dc700"
],
[
1866312769,
"0x6f3fc4e0"
],
[
1866312791,
"0x6f038ae0"
],
[
1866312814,
"0x6f03b720"
],
[
1866312845,
"0x6f3f8250"
],
[
1866312853,
"0x6f46f440"
],
[
1866312894,
"0x6f3f9f00"
],
[
1866312924,
"0x6f650cb0"
],
[
1866312977,
"0x6f3fb060"
],
[
1866312990,
"0x6f23db10"
],
[
1866313003,
"0x6f404740"
],
[
1866313013,
"0x6f23db50"
],
[
1866313021,
"0x6f24bec0"
],
[
1866313038,
"0x6f02a380"
],
[
1866313053,
"0x6f67cec0"
],
[
1866313078,
"0x6f02a4b0"
],
[
1866313093,
"0x6f03ae60"
],
[
1866313108,
"0x6f0527e0"
],
[
1866313131,
"0x6f02a4b0"
],
[
1866313173,
"0x6f0527e0"
],
[
1866313182,
"0x6f677ef0"
],
[
1866313190,
"0x6f419c90"
],
[
1866313205,
"0x6f35a010"
],
[
1866313214,
"0x6f67fa80"
],
[
1866313221,
"0x6f673710"
],
[
1866313234,
"0x6f40bfe0"
],
[
1866313241,
"0x6f65ce20"
],
[
1866313248,
"0x6f3e4860"
]
],
"vt_calls": [
[
1866312806,
"call dword ptr [edx + 0xb8]"
],
[
1866312963,
"call dword ptr [edx + 0x180]"
],
[
1866313162,
"call dword ptr [eax + 0x130]"
]
]
},
"0x6f3df340": {
"start": 1866330944,
"end": 1866331468,
"bytes": 524,
"insns": 179,
"boundary": "jmp+cc(4)",
"sha": "8e2ff94d0beaf4955526bed91d87587bd1de11e519c59961d72df0c05bcf54a6",
"head8": "558bec6aff68405a",
"seq": [
[
1866330944,
1,
"push ebp"
],
[
1866330945,
2,
"mov ebp, esp"
],
[
1866330947,
2,
"push -1"
],
[
1866330949,
5,
"push 0x6f8e5a40"
],
[
1866330954,
6,
"mov eax, dword ptr fs:[0]"
],
[
1866330960,
1,
"push eax"
],
[
1866330961,
3,
"sub esp, 0x10"
],
[
1866330964,
1,
"push ebx"
],
[
1866330965,
1,
"push esi"
],
[
1866330966,
1,
"push edi"
],
[
1866330967,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866330972,
2,
"xor eax, ebp"
],
[
1866330974,
1,
"push eax"
],
[
1866330975,
3,
"lea eax, [ebp - 0xc]"
],
[
1866330978,
6,
"mov dword ptr fs:[0], eax"
],
[
1866330984,
3,
"mov dword ptr [ebp - 0x10], ecx"
],
[
1866330987,
2,
"xor esi, esi"
],
[
1866330989,
3,
"mov dword ptr [ebp - 0x1c], esi"
],
[
1866330992,
3,
"mov ebx, dword ptr [ebp + 0x10]"
],
[
1866330995,
3,
"mov dword ptr [ebp - 4], esi"
],
[
1866330998,
2,
"test ebx, ebx"
],
[
1866331000,
2,
"je 0x6f3df39d"
],
[
1866331002,
5,
"call 0x6f667470"
],
[
1866331007,
2,
"mov edx, dword ptr [ebx]"
],
[
1866331009,
2,
"mov ecx, ebx"
],
[
1866331011,
2,
"mov edi, eax"
],
[
1866331013,
3,
"call dword ptr [edx + 0x1c]"
],
[
1866331016,
2,
"mov edx, edi"
],
[
1866331018,
2,
"mov ecx, eax"
],
[
1866331020,
5,
"call 0x6f02fbf0"
],
[
1866331025,
2,
"test eax, eax"
],
[
1866331027,
2,
"je 0x6f3df39d"
],
[
1866331029,
3,
"inc dword ptr [ebx + 4]"
],
[
1866331032,
2,
"mov esi, ebx"
],
[
1866331034,
3,
"mov dword ptr [ebp - 0x1c], esi"
],
[
1866331037,
7,
"mov dword ptr [ebp - 4], 1"
],
[
1866331044,
2,
"test esi, esi"
],
[
1866331046,
6,
"je 0x6f3df492"
],
[
1866331052,
3,
"mov edx, dword ptr [esi + 0x10]"
],
[
1866331055,
3,
"mov ecx, dword ptr [esi + 0xc]"
],
[
1866331058,
5,
"call 0x6f037350"
],
[
1866331063,
2,
"test eax, eax"
],
[
1866331065,
6,
"je 0x6f3df492"
],
[
1866331071,
2,
"xor ecx, ecx"
],
[
1866331073,
7,
"cmp dword ptr [eax + 0xc], 0x2b61676c"
],
[
1866331080,
3,
"sete cl"
],
[
1866331083,
2,
"xor edx, edx"
],
[
1866331085,
2,
"test ecx, ecx"
],
[
1866331087,
3,
"cmovne edx, eax"
],
[
1866331090,
2,
"test edx, edx"
],
[
1866331092,
6,
"je 0x6f3df492"
],
[
1866331098,
4,
"cmp dword ptr [edx + 0x20], 0"
],
[
1866331102,
6,
"jne 0x6f3df492"
],
[
1866331108,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866331111,
5,
"call 0x6f3daed0"
],
[
1866331116,
2,
"test eax, eax"
],
[
1866331118,
6,
"je 0x6f3df492"
],
[
1866331124,
3,
"push dword ptr [ebp + 0xc]"
],
[
1866331127,
6,
"mov ecx, dword ptr [0x6fbe4238]"
],
[
1866331133,
5,
"call 0x6f1c3330"
],
[
1866331138,
2,
"mov edi, eax"
],
[
1866331140,
3,
"mov eax, dword ptr [ebp - 0x10]"
],
[
1866331143,
3,
"mov dword ptr [ebp - 0x14], edi"
],
[
1866331146,
3,
"mov ecx, dword ptr [eax + 0x30]"
],
[
1866331149,
3,
"mov dword ptr [ebp + 0x10], ecx"
],
[
1866331152,
2,
"test ecx, ecx"
],
[
1866331154,
2,
"jne 0x6f3df41e"
],
[
1866331156,
2,
"mov ecx, eax"
],
[
1866331158,
5,
"call 0x6f038ae0"
],
[
1866331163,
3,
"mov dword ptr [ebp + 0x10], eax"
],
[
1866331166,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1866331169,
5,
"cmp eax, 0xd01f2"
],
[
1866331174,
2,
"je 0x6f3df42f"
],
[
1866331176,
5,
"add eax, 0xfff2fe12"
],
[
1866331181,
2,
"jmp 0x6f3df437"
],
[
1866331183,
1,
"push esi"
],
[
1866331184,
2,
"mov ecx, edi"
],
[
1866331186,
5,
"call 0x6f247c70"
],
[
1866331191,
3,
"mov dword ptr [ebp + 8], eax"
],
[
1866331194,
3,
"cmp eax, -1"
],
[
1866331197,
2,
"je 0x6f3df492"
],
[
1866331199,
6,
"mov ecx, dword ptr [edi + 0x2b0]"
],
[
1866331205,
5,
"mov edx, 4"
],
[
1866331210,
2,
"cmp ecx, edx"
],
[
1866331212,
3,
"cmovb edx, ecx"
],
[
1866331215,
2,
"cmp eax, edx"
],
[
1866331217,
2,
"jae 0x6f3df492"
],
[
1866331219,
1,
"push eax"
],
[
1866331220,
2,
"mov ecx, edi"
],
[
1866331222,
5,
"call 0x6f247c30"
],
[
1866331227,
3,
"mov dword ptr [ebp - 0x18], eax"
],
[
1866331230,
2,
"test eax, eax"
],
[
1866331232,
2,
"je 0x6f3df492"
],
[
1866331234,
2,
"cmp eax, ebx"
],
[
1866331236,
2,
"jne 0x6f3df492"
],
[
1866331238,
3,
"mov ebx, dword ptr [ebp + 0x10]"
],
[
1866331241,
2,
"mov ecx, ebx"
],
[
1866331243,
2,
"push 1"
],
[
1866331245,
2,
"push 1"
],
[
1866331247,
2,
"push 0"
],
[
1866331249,
2,
"push 0"
],
[
1866331251,
5,
"push 0x416e6575"
],
[
1866331256,
5,
"call 0x6f46f440"
],
[
1866331261,
2,
"mov ecx, eax"
],
[
1866331263,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1866331266,
2,
"test ecx, ecx"
],
[
1866331268,
2,
"jne 0x6f3df4c3"
],
[
1866331270,
1,
"push eax"
],
[
1866331271,
2,
"mov ecx, ebx"
],
[
1866331273,
5,
"call 0x6f67c430"
],
[
1866331278,
2,
"test eax, eax"
],
[
1866331280,
2,
"jne 0x6f3df4d7"
],
[
1866331282,
5,
"mov edi, 0xdd"
],
[
1866331287,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1866331294,
2,
"test esi, esi"
],
[
1866331296,
2,
"je 0x6f3df4ad"
],
[
1866331298,
3,
"dec dword ptr [esi + 4]"
],
[
1866331301,
2,
"jne 0x6f3df4ad"
],
[
1866331303,
2,
"mov edx, dword ptr [esi]"
],
[
1866331305,
2,
"mov ecx, esi"
],
[
1866331307,
2,
"call dword ptr [edx]"
],
[
1866331309,
2,
"mov eax, edi"
],
[
1866331311,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1866331314,
7,
"mov dword ptr fs:[0], ecx"
],
[
1866331321,
1,
"pop ecx"
],
[
1866331322,
1,
"pop edi"
],
[
1866331323,
1,
"pop esi"
],
[
1866331324,
1,
"pop ebx"
],
[
1866331325,
2,
"mov esp, ebp"
],
[
1866331327,
1,
"pop ebp"
],
[
1866331328,
3,
"ret 0x10"
],
[
1866331331,
3,
"cmp eax, 0xc"
],
[
1866331334,
2,
"jae 0x6f3df4d7"
],
[
1866331336,
1,
"push eax"
],
[
1866331337,
5,
"call 0x6f3dce30"
],
[
1866331342,
2,
"test eax, eax"
],
[
1866331344,
2,
"jne 0x6f3df4d7"
],
[
1866331346,
3,
"lea edi, [eax + 0x40]"
],
[
1866331349,
2,
"jmp 0x6f3df497"
],
[
1866331351,
3,
"push dword ptr [ebp + 8]"
],
[
1866331354,
2,
"mov ecx, edi"
],
[
1866331356,
5,
"call 0x6f23e5e0"
],
[
1866331361,
2,
"test eax, eax"
],
[
1866331363,
2,
"jne 0x6f3df4ea"
],
[
1866331365,
3,
"lea edi, [eax + 0x15]"
],
[
1866331368,
2,
"jmp 0x6f3df497"
],
[
1866331370,
3,
"mov ebx, dword ptr [ebp - 0x18]"
],
[
1866331373,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1866331376,
1,
"push ebx"
],
[
1866331377,
1,
"push edi"
],
[
1866331378,
5,
"call 0x6f3dc700"
],
[
1866331383,
2,
"mov edi, eax"
],
[
1866331385,
2,
"test edi, edi"
],
[
1866331387,
2,
"jne 0x6f3df497"
],
[
1866331389,
3,
"mov ecx, dword ptr [ebx + 0x30]"
],
[
1866331392,
5,
"call 0x6f662960"
],
[
1866331397,
3,
"mov ebx, dword ptr [ebp - 0x14]"
],
[
1866331400,
2,
"mov edi, eax"
],
[
1866331402,
2,
"test edi, edi"
],
[
1866331404,
2,
"je 0x6f3df52a"
],
[
1866331406,
2,
"mov ecx, ebx"
],
[
1866331408,
5,
"call 0x6f247d20"
],
[
1866331413,
2,
"add edi, eax"
],
[
1866331415,
5,
"call 0x6f029ec0"
],
[
1866331420,
2,
"cmp edi, eax"
],
[
1866331422,
2,
"jle 0x6f3df52a"
],
[
1866331424,
5,
"mov edi, 7"
],
[
1866331429,
5,
"jmp 0x6f3df497"
],
[
1866331434,
3,
"mov eax, dword ptr [ebp - 0x18]"
],
[
1866331437,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1866331440,
3,
"push dword ptr [eax + 0x30]"
],
[
1866331443,
1,
"push ebx"
],
[
1866331444,
5,
"call 0x6f3fc4e0"
],
[
1866331449,
2,
"test eax, eax"
],
[
1866331451,
2,
"jne 0x6f3df545"
],
[
1866331453,
3,
"lea edi, [eax + 3]"
],
[
1866331456,
5,
"jmp 0x6f3df497"
],
[
1866331461,
2,
"xor edi, edi"
],
[
1866331463,
5,
"jmp 0x6f3df497"
]
],
"term": "jmp 0x6f3df497",
"r624_join": true,
"out_calls": [
[
1866331002,
"0x6f667470"
],
[
1866331020,
"0x6f02fbf0"
],
[
1866331058,
"0x6f037350"
],
[
1866331111,
"0x6f3daed0"
],
[
1866331133,
"0x6f1c3330"
],
[
1866331158,
"0x6f038ae0"
],
[
1866331186,
"0x6f247c70"
],
[
1866331222,
"0x6f247c30"
],
[
1866331256,
"0x6f46f440"
],
[
1866331273,
"0x6f67c430"
],
[
1866331337,
"0x6f3dce30"
],
[
1866331356,
"0x6f23e5e0"
],
[
1866331378,
"0x6f3dc700"
],
[
1866331392,
"0x6f662960"
],
[
1866331408,
"0x6f247d20"
],
[
1866331415,
"0x6f029ec0"
],
[
1866331444,
"0x6f3fc4e0"
]
],
"vt_calls": [
[
1866331013,
"call dword ptr [edx + 0x1c]"
],
[
1866331307,
"call dword ptr [edx]"
]
]
},
"0x6f3e00c0": {
"start": 1866334400,
"end": 1866335004,
"bytes": 604,
"insns": 192,
"boundary": "ret+cc(4)",
"sha": "0fef7f2e670f668fb93aca7f6a9a923e4c0b9c6bd539fcc6d04ea5e587c571fd",
"head8": "558bec6aff68005b",
"seq": [
[
1866334400,
1,
"push ebp"
],
[
1866334401,
2,
"mov ebp, esp"
],
[
1866334403,
2,
"push -1"
],
[
1866334405,
5,
"push 0x6f8e5b00"
],
[
1866334410,
6,
"mov eax, dword ptr fs:[0]"
],
[
1866334416,
1,
"push eax"
],
[
1866334417,
3,
"sub esp, 0x14"
],
[
1866334420,
1,
"push ebx"
],
[
1866334421,
1,
"push esi"
],
[
1866334422,
1,
"push edi"
],
[
1866334423,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866334428,
2,
"xor eax, ebp"
],
[
1866334430,
1,
"push eax"
],
[
1866334431,
3,
"lea eax, [ebp - 0xc]"
],
[
1866334434,
6,
"mov dword ptr fs:[0], eax"
],
[
1866334440,
2,
"mov ebx, ecx"
],
[
1866334442,
5,
"mov eax, dword ptr [0x6fbe4238]"
],
[
1866334447,
3,
"mov dword ptr [ebp - 0x18], eax"
],
[
1866334450,
3,
"mov eax, dword ptr [ebx + 0x30]"
],
[
1866334453,
2,
"test eax, eax"
],
[
1866334455,
2,
"jne 0x6f3e00fe"
],
[
1866334457,
5,
"call 0x6f038ae0"
],
[
1866334462,
2,
"mov ecx, eax"
],
[
1866334464,
5,
"call 0x6f668890"
],
[
1866334469,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1866334472,
2,
"mov ecx, ebx"
],
[
1866334474,
4,
"movzx eax, byte ptr [eax + 0x30]"
],
[
1866334478,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1866334481,
5,
"call 0x6f400020"
],
[
1866334486,
2,
"xor esi, esi"
],
[
1866334488,
3,
"mov dword ptr [ebp - 0x1c], eax"
],
[
1866334491,
3,
"mov dword ptr [ebp - 0x20], esi"
],
[
1866334494,
3,
"mov dword ptr [ebp - 4], esi"
],
[
1866334497,
3,
"cmp dword ptr [ebp + 0x10], esi"
],
[
1866334500,
2,
"je 0x6f3e014f"
],
[
1866334502,
5,
"call 0x6f667470"
],
[
1866334507,
2,
"mov edi, eax"
],
[
1866334509,
3,
"mov eax, dword ptr [ebp + 0x10]"
],
[
1866334512,
2,
"mov ecx, eax"
],
[
1866334514,
2,
"mov edx, dword ptr [eax]"
],
[
1866334516,
3,
"call dword ptr [edx + 0x1c]"
],
[
1866334519,
2,
"mov edx, edi"
],
[
1866334521,
2,
"mov ecx, eax"
],
[
1866334523,
5,
"call 0x6f02fbf0"
],
[
1866334528,
2,
"test eax, eax"
],
[
1866334530,
2,
"je 0x6f3e014f"
],
[
1866334532,
3,
"mov eax, dword ptr [ebp + 0x10]"
],
[
1866334535,
2,
"mov esi, eax"
],
[
1866334537,
3,
"mov dword ptr [ebp - 0x20], esi"
],
[
1866334540,
3,
"inc dword ptr [eax + 4]"
],
[
1866334543,
7,
"mov dword ptr [ebp - 4], 1"
],
[
1866334550,
2,
"test esi, esi"
],
[
1866334552,
6,
"je 0x6f3e02eb"
],
[
1866334558,
3,
"mov edx, dword ptr [esi + 0x10]"
],
[
1866334561,
3,
"mov ecx, dword ptr [esi + 0xc]"
],
[
1866334564,
5,
"call 0x6f037350"
],
[
1866334569,
2,
"test eax, eax"
],
[
1866334571,
6,
"je 0x6f3e02eb"
],
[
1866334577,
2,
"xor ecx, ecx"
],
[
1866334579,
7,
"cmp dword ptr [eax + 0xc], 0x2b61676c"
],
[
1866334586,
3,
"sete cl"
],
[
1866334589,
2,
"xor edx, edx"
],
[
1866334591,
2,
"test ecx, ecx"
],
[
1866334593,
3,
"cmovne edx, eax"
],
[
1866334596,
2,
"test edx, edx"
],
[
1866334598,
6,
"je 0x6f3e02eb"
],
[
1866334604,
4,
"cmp dword ptr [edx + 0x20], 0"
],
[
1866334608,
6,
"jne 0x6f3e02eb"
],
[
1866334614,
3,
"mov edi, dword ptr [ebp + 8]"
],
[
1866334617,
6,
"cmp edi, 0xd0009"
],
[
1866334623,
2,
"jne 0x6f3e01c4"
],
[
1866334625,
4,
"cmp dword ptr [ebp - 0x1c], 0"
],
[
1866334629,
2,
"je 0x6f3e01c4"
],
[
1866334631,
3,
"push dword ptr [ebp + 0xc]"
],
[
1866334634,
3,
"mov ecx, dword ptr [ebp - 0x18]"
],
[
1866334637,
3,
"push dword ptr [ebp - 0x14]"
],
[
1866334640,
5,
"call 0x6f1cce70"
],
[
1866334645,
2,
"test eax, eax"
],
[
1866334647,
6,
"je 0x6f3e02eb"
],
[
1866334653,
2,
"xor edi, edi"
],
[
1866334655,
5,
"jmp 0x6f3e02f0"
],
[
1866334660,
3,
"mov eax, dword ptr [ebx + 0x30]"
],
[
1866334663,
2,
"test eax, eax"
],
[
1866334665,
2,
"jne 0x6f3e01d2"
],
[
1866334667,
2,
"mov ecx, ebx"
],
[
1866334669,
5,
"call 0x6f038ae0"
],
[
1866334674,
3,
"mov eax, dword ptr [eax + 0x30]"
],
[
1866334677,
2,
"mov ecx, ebx"
],
[
1866334679,
1,
"push edi"
],
[
1866334680,
3,
"mov dword ptr [ebp + 0x10], eax"
],
[
1866334683,
5,
"call 0x6f3ffff0"
],
[
1866334688,
2,
"test eax, eax"
],
[
1866334690,
6,
"je 0x6f3e02d9"
],
[
1866334696,
3,
"mov ecx, dword ptr [ebp + 0x10]"
],
[
1866334699,
5,
"call 0x6f3dd030"
],
[
1866334704,
2,
"test eax, eax"
],
[
1866334706,
6,
"je 0x6f3e02d9"
],
[
1866334712,
3,
"push dword ptr [ebp + 0x10]"
],
[
1866334715,
2,
"mov ecx, ebx"
],
[
1866334717,
1,
"push edi"
],
[
1866334718,
5,
"call 0x6f3dd040"
],
[
1866334723,
2,
"test eax, eax"
],
[
1866334725,
6,
"je 0x6f3e02d9"
],
[
1866334731,
6,
"cmp edi, 0xd0047"
],
[
1866334737,
2,
"je 0x6f3e021b"
],
[
1866334739,
6,
"add edi, 0xfff2ffc5"
],
[
1866334745,
2,
"jmp 0x6f3e0226"
],
[
1866334747,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1866334750,
1,
"push esi"
],
[
1866334751,
5,
"call 0x6f247c70"
],
[
1866334756,
2,
"mov edi, eax"
],
[
1866334758,
3,
"cmp edi, -1"
],
[
1866334761,
6,
"je 0x6f3e02eb"
],
[
1866334767,
3,
"push dword ptr [ebp + 0xc]"
],
[
1866334770,
3,
"mov ecx, dword ptr [ebp - 0x18]"
],
[
1866334773,
3,
"push dword ptr [ebp - 0x14]"
],
[
1866334776,
5,
"call 0x6f1cce70"
],
[
1866334781,
2,
"test eax, eax"
],
[
1866334783,
6,
"je 0x6f3e02eb"
],
[
1866334789,
3,
"mov eax, dword ptr [ebp - 0x10]"
],
[
1866334792,
6,
"cmp edi, dword ptr [eax + 0x2b0]"
],
[
1866334798,
6,
"jae 0x6f3e02eb"
],
[
1866334804,
1,
"push edi"
],
[
1866334805,
2,
"mov ecx, eax"
],
[
1866334807,
5,
"call 0x6f247c30"
],
[
1866334812,
2,
"cmp esi, eax"
],
[
1866334814,
6,
"jne 0x6f3e02eb"
],
[
1866334820,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1866334823,
1,
"push edi"
],
[
1866334824,
5,
"call 0x6f23e5e0"
],
[
1866334829,
2,
"test eax, eax"
],
[
1866334831,
2,
"jne 0x6f3e0276"
],
[
1866334833,
3,
"lea edi, [eax + 0x15]"
],
[
1866334836,
2,
"jmp 0x6f3e02f0"
],
[
1866334838,
2,
"mov eax, dword ptr [ebx]"
],
[
1866334840,
2,
"mov ecx, ebx"
],
[
1866334842,
1,
"push esi"
],
[
1866334843,
3,
"push dword ptr [ebp - 0x14]"
],
[
1866334846,
6,
"call dword ptr [eax + 0x348]"
],
[
1866334852,
2,
"mov edi, eax"
],
[
1866334854,
2,
"test edi, edi"
],
[
1866334856,
2,
"jne 0x6f3e02f0"
],
[
1866334858,
3,
"mov ecx, dword ptr [esi + 0x30]"
],
[
1866334861,
5,
"call 0x6f662960"
],
[
1866334866,
2,
"mov edi, eax"
],
[
1866334868,
2,
"test edi, edi"
],
[
1866334870,
2,
"je 0x6f3e02b2"
],
[
1866334872,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1866334875,
5,
"call 0x6f247d20"
],
[
1866334880,
2,
"add edi, eax"
],
[
1866334882,
5,
"call 0x6f029ec0"
],
[
1866334887,
2,
"cmp edi, eax"
],
[
1866334889,
2,
"jle 0x6f3e02b2"
],
[
1866334891,
5,
"mov edi, 7"
],
[
1866334896,
2,
"jmp 0x6f3e02f0"
],
[
1866334898,
4,
"cmp dword ptr [ebp - 0x1c], 0"
],
[
1866334902,
6,
"jne 0x6f3e01bd"
],
[
1866334908,
3,
"push dword ptr [esi + 0x30]"
],
[
1866334911,
2,
"mov eax, dword ptr [ebx]"
],
[
1866334913,
2,
"mov ecx, ebx"
],
[
1866334915,
3,
"push dword ptr [ebp - 0x10]"
],
[
1866334918,
6,
"call dword ptr [eax + 0x310]"
],
[
1866334924,
2,
"test eax, eax"
],
[
1866334926,
6,
"jne 0x6f3e01bd"
],
[
1866334932,
3,
"lea edi, [eax + 3]"
],
[
1866334935,
2,
"jmp 0x6f3e02f0"
],
[
1866334937,
3,
"push dword ptr [ebp + 0x14]"
],
[
1866334940,
2,
"mov ecx, ebx"
],
[
1866334942,
3,
"push dword ptr [ebp + 0xc]"
],
[
1866334945,
1,
"push edi"
],
[
1866334946,
5,
"call 0x6f3df550"
],
[
1866334951,
2,
"mov edi, eax"
],
[
1866334953,
2,
"jmp 0x6f3e02f0"
],
[
1866334955,
5,
"mov edi, 0xdd"
],
[
1866334960,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1866334967,
2,
"test esi, esi"
],
[
1866334969,
2,
"je 0x6f3e0306"
],
[
1866334971,
3,
"dec dword ptr [esi + 4]"
],
[
1866334974,
2,
"jne 0x6f3e0306"
],
[
1866334976,
2,
"mov edx, dword ptr [esi]"
],
[
1866334978,
2,
"mov ecx, esi"
],
[
1866334980,
2,
"call dword ptr [edx]"
],
[
1866334982,
2,
"mov eax, edi"
],
[
1866334984,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1866334987,
7,
"mov dword ptr fs:[0], ecx"
],
[
1866334994,
1,
"pop ecx"
],
[
1866334995,
1,
"pop edi"
],
[
1866334996,
1,
"pop esi"
],
[
1866334997,
1,
"pop ebx"
],
[
1866334998,
2,
"mov esp, ebp"
],
[
1866335000,
1,
"pop ebp"
],
[
1866335001,
3,
"ret 0x10"
]
],
"term": "ret 0x10",
"r624_join": true,
"out_calls": [
[
1866334457,
"0x6f038ae0"
],
[
1866334464,
"0x6f668890"
],
[
1866334481,
"0x6f400020"
],
[
1866334502,
"0x6f667470"
],
[
1866334523,
"0x6f02fbf0"
],
[
1866334564,
"0x6f037350"
],
[
1866334640,
"0x6f1cce70"
],
[
1866334669,
"0x6f038ae0"
],
[
1866334683,
"0x6f3ffff0"
],
[
1866334699,
"0x6f3dd030"
],
[
1866334718,
"0x6f3dd040"
],
[
1866334751,
"0x6f247c70"
],
[
1866334776,
"0x6f1cce70"
],
[
1866334807,
"0x6f247c30"
],
[
1866334824,
"0x6f23e5e0"
],
[
1866334861,
"0x6f662960"
],
[
1866334875,
"0x6f247d20"
],
[
1866334882,
"0x6f029ec0"
],
[
1866334946,
"0x6f3df550"
]
],
"vt_calls": [
[
1866334516,
"call dword ptr [edx + 0x1c]"
],
[
1866334846,
"call dword ptr [eax + 0x348]"
],
[
1866334918,
"call dword ptr [eax + 0x310]"
],
[
1866334980,
"call dword ptr [edx]"
]
]
},
"0x6f3e4a20": {
"start": 1866353184,
"end": 1866353737,
"bytes": 553,
"insns": 188,
"boundary": "ret+cc(7)",
"sha": "9c9322ede107a51eaa4b218f08f2239d1c3938116b234aed250ac14eadca6c14",
"head8": "558bec83ec4c538b",
"seq": [
[
1866353184,
1,
"push ebp"
],
[
1866353185,
2,
"mov ebp, esp"
],
[
1866353187,
3,
"sub esp, 0x4c"
],
[
1866353190,
1,
"push ebx"
],
[
1866353191,
2,
"mov ebx, ecx"
],
[
1866353193,
6,
"mov eax, dword ptr [ebx + 0xa4]"
],
[
1866353199,
6,
"lea ecx, [ebx + 0xa0]"
],
[
1866353205,
2,
"and eax, dword ptr [ecx]"
],
[
1866353207,
3,
"cmp eax, -1"
],
[
1866353210,
6,
"je 0x6f3e4c2d"
],
[
1866353216,
1,
"push edi"
],
[
1866353217,
5,
"call 0x6f044150"
],
[
1866353222,
2,
"mov edi, eax"
],
[
1866353224,
2,
"test edi, edi"
],
[
1866353226,
6,
"je 0x6f3e4c2c"
],
[
1866353232,
1,
"push esi"
],
[
1866353233,
2,
"push 0"
],
[
1866353235,
1,
"push ebx"
],
[
1866353236,
2,
"mov ecx, edi"
],
[
1866353238,
5,
"call 0x6f672a90"
],
[
1866353243,
3,
"mov esi, dword ptr [ebx + 0x30]"
],
[
1866353246,
3,
"mov dword ptr [ebp - 8], esi"
],
[
1866353249,
2,
"test esi, esi"
],
[
1866353251,
2,
"jne 0x6f3e4a71"
],
[
1866353253,
2,
"mov ecx, ebx"
],
[
1866353255,
5,
"call 0x6f038ae0"
],
[
1866353260,
2,
"mov esi, eax"
],
[
1866353262,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1866353265,
2,
"mov edx, dword ptr [esi]"
],
[
1866353267,
3,
"lea eax, [ebp - 0x4c]"
],
[
1866353270,
1,
"push eax"
],
[
1866353271,
2,
"mov ecx, esi"
],
[
1866353273,
6,
"call dword ptr [edx + 0xb8]"
],
[
1866353279,
2,
"mov ecx, eax"
],
[
1866353281,
5,
"call 0x6f03b720"
],
[
1866353286,
3,
"mov eax, dword ptr [ebp - 0x4c]"
],
[
1866353289,
2,
"push 1"
],
[
1866353291,
2,
"push 1"
],
[
1866353293,
3,
"mov dword ptr [ebp - 0x34], eax"
],
[
1866353296,
3,
"mov eax, dword ptr [ebp - 0x48]"
],
[
1866353299,
2,
"push 0"
],
[
1866353301,
3,
"mov dword ptr [ebp - 0x30], eax"
],
[
1866353304,
3,
"mov eax, dword ptr [ebp - 0x44]"
],
[
1866353307,
2,
"push 0"
],
[
1866353309,
3,
"mov dword ptr [ebp - 0x2c], eax"
],
[
1866353312,
5,
"call 0x6f3f8250"
],
[
1866353317,
1,
"push eax"
],
[
1866353318,
2,
"mov ecx, esi"
],
[
1866353320,
5,
"call 0x6f46f440"
],
[
1866353325,
2,
"xor ecx, ecx"
],
[
1866353327,
3,
"mov dword ptr [ebp - 0x1c], eax"
],
[
1866353330,
7,
"mov dword ptr [ebp - 0x38], 0"
],
[
1866353337,
7,
"mov dword ptr [ebp - 0x3c], 0"
],
[
1866353344,
7,
"mov dword ptr [ebp - 0x40], 0"
],
[
1866353351,
2,
"test eax, eax"
],
[
1866353353,
2,
"je 0x6f3e4ae3"
],
[
1866353355,
3,
"lea ecx, [ebp - 0x40]"
],
[
1866353358,
1,
"push ecx"
],
[
1866353359,
2,
"mov ecx, eax"
],
[
1866353361,
5,
"call 0x6f3f9f00"
],
[
1866353366,
2,
"test eax, eax"
],
[
1866353368,
3,
"lea ecx, [ebp - 0x40]"
],
[
1866353371,
5,
"mov eax, 0"
],
[
1866353376,
3,
"cmove ecx, eax"
],
[
1866353379,
3,
"mov edx, dword ptr [edi + 0x30]"
],
[
1866353382,
3,
"lea eax, [ebp - 0x34]"
],
[
1866353385,
2,
"push 0"
],
[
1866353387,
1,
"push ecx"
],
[
1866353388,
1,
"push eax"
],
[
1866353389,
2,
"mov ecx, esi"
],
[
1866353391,
5,
"call 0x6f650cb0"
],
[
1866353396,
2,
"mov edx, dword ptr [edi]"
],
[
1866353398,
2,
"xor ecx, ecx"
],
[
1866353400,
2,
"push 0"
],
[
1866353402,
2,
"push -1"
],
[
1866353404,
2,
"push 0"
],
[
1866353406,
2,
"push 0"
],
[
1866353408,
2,
"push 0"
],
[
1866353410,
2,
"push -1"
],
[
1866353412,
2,
"test eax, eax"
],
[
1866353414,
3,
"lea eax, [ebp - 0x30]"
],
[
1866353417,
2,
"push 1"
],
[
1866353419,
3,
"sete cl"
],
[
1866353422,
1,
"push ecx"
],
[
1866353423,
1,
"push eax"
],
[
1866353424,
3,
"lea eax, [ebp - 0x34]"
],
[
1866353427,
2,
"mov ecx, edi"
],
[
1866353429,
1,
"push eax"
],
[
1866353430,
6,
"call dword ptr [edx + 0x180]"
],
[
1866353436,
5,
"mov edx, 1"
],
[
1866353441,
2,
"mov ecx, edx"
],
[
1866353443,
5,
"call 0x6f358980"
],
[
1866353448,
2,
"push 0"
],
[
1866353450,
5,
"mov edx, 0x6f99cca8"
],
[
1866353455,
5,
"mov ecx, 0x6f951b14"
],
[
1866353460,
5,
"call 0x6f02a380"
],
[
1866353465,
2,
"test eax, eax"
],
[
1866353467,
2,
"je 0x6f3e4b4d"
],
[
1866353469,
3,
"mov edx, dword ptr [edi + 0x30]"
],
[
1866353472,
3,
"lea ecx, [ebp - 0xc]"
],
[
1866353475,
5,
"call 0x6f67cec0"
],
[
1866353480,
3,
"lea eax, [ebp - 0xc]"
],
[
1866353483,
2,
"jmp 0x6f3e4b7f"
],
[
1866353485,
2,
"push 0"
],
[
1866353487,
5,
"push 0x6f99ccbc"
],
[
1866353492,
5,
"mov edx, 0x6f951b14"
],
[
1866353497,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866353500,
5,
"call 0x6f02a4b0"
],
[
1866353505,
3,
"lea eax, [ebp - 0x14]"
],
[
1866353508,
1,
"push eax"
],
[
1866353509,
6,
"lea ecx, [edi + 0xb8]"
],
[
1866353515,
5,
"call 0x6f03ae60"
],
[
1866353520,
3,
"lea eax, [ebp - 0x10]"
],
[
1866353523,
1,
"push eax"
],
[
1866353524,
3,
"lea edx, [ebp - 0x14]"
],
[
1866353527,
3,
"lea ecx, [ebp - 0x20]"
],
[
1866353530,
5,
"call 0x6f0527e0"
],
[
1866353535,
2,
"push 0"
],
[
1866353537,
5,
"push 0x6f99ccd4"
],
[
1866353542,
5,
"mov edx, 0x6f951b14"
],
[
1866353547,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866353550,
3,
"lea ecx, [ebp - 0x18]"
],
[
1866353553,
5,
"call 0x6f02a4b0"
],
[
1866353558,
2,
"push 1"
],
[
1866353560,
5,
"push 0x504"
],
[
1866353565,
3,
"push dword ptr [ebp - 4]"
],
[
1866353568,
3,
"lea eax, [ebp - 0x18]"
],
[
1866353571,
1,
"push eax"
],
[
1866353572,
2,
"mov eax, dword ptr [edi]"
],
[
1866353574,
3,
"lea ecx, [ebp - 0x24]"
],
[
1866353577,
1,
"push ecx"
],
[
1866353578,
2,
"mov ecx, edi"
],
[
1866353580,
6,
"call dword ptr [eax + 0x130]"
],
[
1866353586,
2,
"mov edx, eax"
],
[
1866353588,
3,
"lea ecx, [ebp - 0x28]"
],
[
1866353591,
5,
"call 0x6f0527e0"
],
[
1866353596,
1,
"push eax"
],
[
1866353597,
2,
"mov eax, dword ptr [esi]"
],
[
1866353599,
2,
"mov ecx, esi"
],
[
1866353601,
6,
"call dword ptr [eax + 0xec]"
],
[
1866353607,
1,
"push eax"
],
[
1866353608,
2,
"mov ecx, edi"
],
[
1866353610,
5,
"call 0x6f677ef0"
],
[
1866353615,
3,
"mov ecx, dword ptr [ebp - 8]"
],
[
1866353618,
2,
"mov esi, dword ptr [ebx]"
],
[
1866353620,
2,
"push 0"
],
[
1866353622,
3,
"push dword ptr [edi + 0x30]"
],
[
1866353625,
5,
"call 0x6f668890"
],
[
1866353630,
1,
"push eax"
],
[
1866353631,
2,
"mov ecx, ebx"
],
[
1866353633,
6,
"call dword ptr [esi + 0x314]"
],
[
1866353639,
2,
"xor edx, edx"
],
[
1866353641,
2,
"xor ecx, ecx"
],
[
1866353643,
5,
"call 0x6f358980"
],
[
1866353648,
1,
"push edi"
],
[
1866353649,
2,
"mov ecx, ebx"
],
[
1866353651,
5,
"call 0x6f419c90"
],
[
1866353656,
2,
"push 0"
],
[
1866353658,
2,
"push 1"
],
[
1866353660,
2,
"push 0"
],
[
1866353662,
2,
"xor edx, edx"
],
[
1866353664,
2,
"mov ecx, edi"
],
[
1866353666,
5,
"call 0x6f35a010"
],
[
1866353671,
2,
"push 0"
],
[
1866353673,
2,
"mov ecx, edi"
],
[
1866353675,
5,
"call 0x6f67fa80"
],
[
1866353680,
2,
"mov ecx, edi"
],
[
1866353682,
5,
"call 0x6f673710"
],
[
1866353687,
3,
"mov ecx, dword ptr [ebp - 0x1c]"
],
[
1866353690,
1,
"pop esi"
],
[
1866353691,
2,
"test ecx, ecx"
],
[
1866353693,
2,
"je 0x6f3e4c25"
],
[
1866353695,
1,
"push edi"
],
[
1866353696,
5,
"call 0x6f40bfe0"
],
[
1866353701,
2,
"mov ecx, edi"
],
[
1866353703,
5,
"call 0x6f65ce20"
],
[
1866353708,
1,
"pop edi"
],
[
1866353709,
2,
"mov ecx, ebx"
],
[
1866353711,
5,
"call 0x6f400650"
],
[
1866353716,
2,
"push 0"
],
[
1866353718,
2,
"mov ecx, ebx"
],
[
1866353720,
5,
"call 0x6f405270"
],
[
1866353725,
2,
"mov ecx, ebx"
],
[
1866353727,
5,
"call 0x6f3e4860"
],
[
1866353732,
1,
"pop ebx"
],
[
1866353733,
2,
"mov esp, ebp"
],
[
1866353735,
1,
"pop ebp"
],
[
1866353736,
1,
"ret"
]
],
"term": "ret",
"r624_join": true,
"out_calls": [
[
1866353217,
"0x6f044150"
],
[
1866353238,
"0x6f672a90"
],
[
1866353255,
"0x6f038ae0"
],
[
1866353281,
"0x6f03b720"
],
[
1866353312,
"0x6f3f8250"
],
[
1866353320,
"0x6f46f440"
],
[
1866353361,
"0x6f3f9f00"
],
[
1866353391,
"0x6f650cb0"
],
[
1866353443,
"0x6f358980"
],
[
1866353460,
"0x6f02a380"
],
[
1866353475,
"0x6f67cec0"
],
[
1866353500,
"0x6f02a4b0"
],
[
1866353515,
"0x6f03ae60"
],
[
1866353530,
"0x6f0527e0"
],
[
1866353553,
"0x6f02a4b0"
],
[
1866353591,
"0x6f0527e0"
],
[
1866353610,
"0x6f677ef0"
],
[
1866353625,
"0x6f668890"
],
[
1866353643,
"0x6f358980"
],
[
1866353651,
"0x6f419c90"
],
[
1866353666,
"0x6f35a010"
],
[
1866353675,
"0x6f67fa80"
],
[
1866353682,
"0x6f673710"
],
[
1866353696,
"0x6f40bfe0"
],
[
1866353703,
"0x6f65ce20"
],
[
1866353711,
"0x6f400650"
],
[
1866353720,
"0x6f405270"
],
[
1866353727,
"0x6f3e4860"
]
],
"vt_calls": [
[
1866353273,
"call dword ptr [edx + 0xb8]"
],
[
1866353430,
"call dword ptr [edx + 0x180]"
],
[
1866353580,
"call dword ptr [eax + 0x130]"
],
[
1866353601,
"call dword ptr [eax + 0xec]"
],
[
1866353633,
"call dword ptr [esi + 0x314]"
]
]
},
"0x6f3e4c50": {
"start": 1866353744,
"end": 1866354380,
"bytes": 636,
"insns": 184,
"boundary": "ret+cc(4)",
"sha": "d15cdf5d7c73b5f6b1c4dd95fc4123fb30ce6d35f37b9f5395ec60192c8ee654",
"head8": "558bec81ec940000",
"seq": [
[
1866353744,
1,
"push ebp"
],
[
1866353745,
2,
"mov ebp, esp"
],
[
1866353747,
6,
"sub esp, 0x94"
],
[
1866353753,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866353758,
2,
"xor eax, ebp"
],
[
1866353760,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866353763,
1,
"push ebx"
],
[
1866353764,
3,
"mov ebx, dword ptr [ebp + 0xc]"
],
[
1866353767,
1,
"push esi"
],
[
1866353768,
1,
"push edi"
],
[
1866353769,
2,
"mov edi, ecx"
],
[
1866353771,
5,
"call 0x6f400650"
],
[
1866353776,
3,
"mov esi, dword ptr [edi + 0x30]"
],
[
1866353779,
2,
"test esi, esi"
],
[
1866353781,
2,
"jne 0x6f3e4c80"
],
[
1866353783,
2,
"mov ecx, edi"
],
[
1866353785,
5,
"call 0x6f038ae0"
],
[
1866353790,
2,
"mov esi, eax"
],
[
1866353792,
2,
"test ebx, ebx"
],
[
1866353794,
2,
"jne 0x6f3e4c8d"
],
[
1866353796,
2,
"mov ecx, esi"
],
[
1866353798,
5,
"call 0x6f668890"
],
[
1866353803,
2,
"mov ebx, eax"
],
[
1866353805,
4,
"movzx eax, byte ptr [ebx + 0x30]"
],
[
1866353809,
2,
"mov ecx, ebx"
],
[
1866353811,
1,
"push edi"
],
[
1866353812,
5,
"push 0x80261"
],
[
1866353817,
6,
"mov dword ptr [ebp - 0x8c], eax"
],
[
1866353823,
5,
"call 0x6f056e00"
],
[
1866353828,
4,
"cmp dword ptr [ebp + 8], 0"
],
[
1866353832,
6,
"mov eax, dword ptr [edi + 0x94]"
],
[
1866353838,
10,
"mov dword ptr [ebp - 0x88], 0"
],
[
1866353848,
6,
"mov dword ptr [ebp - 0x90], eax"
],
[
1866353854,
6,
"jne 0x6f3e4d56"
],
[
1866353860,
6,
"mov edx, dword ptr [ebp - 0x8c]"
],
[
1866353866,
2,
"mov ecx, eax"
],
[
1866353868,
5,
"call 0x6f6ad030"
],
[
1866353873,
2,
"mov ecx, ebx"
],
[
1866353875,
2,
"push 0"
],
[
1866353877,
6,
"push dword ptr [edi + 0x94]"
],
[
1866353883,
2,
"test eax, eax"
],
[
1866353885,
2,
"je 0x6f3e4ce6"
],
[
1866353887,
5,
"call 0x6f245300"
],
[
1866353892,
2,
"jmp 0x6f3e4ceb"
],
[
1866353894,
5,
"call 0x6f23e630"
],
[
1866353899,
5,
"push 0x80"
],
[
1866353904,
6,
"lea edx, [ebp - 0x84]"
],
[
1866353910,
5,
"mov ecx, 0x6f9a2f78"
],
[
1866353915,
5,
"call 0x6f090b00"
],
[
1866353920,
6,
"mov edx, dword ptr [edi + 0x98]"
],
[
1866353926,
6,
"mov ecx, dword ptr [edi + 0x94]"
],
[
1866353932,
1,
"dec edx"
],
[
1866353933,
5,
"push 0x80"
],
[
1866353938,
5,
"call 0x6f326ba0"
],
[
1866353943,
1,
"push eax"
],
[
1866353944,
6,
"lea eax, [ebp - 0x84]"
],
[
1866353950,
1,
"push eax"
],
[
1866353951,
5,
"call 0x6f12063a"
],
[
1866353956,
3,
"mov ecx, dword ptr [esi + 0x30]"
],
[
1866353959,
5,
"call 0x6f668e40"
],
[
1866353964,
6,
"lea ecx, [ebp - 0x84]"
],
[
1866353970,
2,
"mov edx, eax"
],
[
1866353972,
1,
"push ecx"
],
[
1866353973,
2,
"push 1"
],
[
1866353975,
2,
"push 0"
],
[
1866353977,
5,
"mov ecx, 0x6f9a9ce8"
],
[
1866353982,
5,
"call 0x6f3255d0"
],
[
1866353987,
2,
"mov edx, eax"
],
[
1866353989,
2,
"mov ecx, esi"
],
[
1866353991,
5,
"call 0x6f35a010"
],
[
1866353996,
5,
"mov ebx, 1"
],
[
1866354001,
5,
"jmp 0x6f3e4e11"
],
[
1866354006,
2,
"push 0"
],
[
1866354008,
1,
"push eax"
],
[
1866354009,
2,
"mov ecx, ebx"
],
[
1866354011,
5,
"call 0x6f23e630"
],
[
1866354016,
2,
"push 0"
],
[
1866354018,
5,
"push 0x6f99e2f4"
],
[
1866354023,
5,
"mov edx, 0x6f951b14"
],
[
1866354028,
6,
"lea ecx, [ebp - 0x88]"
],
[
1866354034,
5,
"call 0x6f02a4b0"
],
[
1866354039,
6,
"mov edx, dword ptr [edi + 0x98]"
],
[
1866354045,
6,
"lea eax, [ebp - 0x88]"
],
[
1866354051,
6,
"mov ecx, dword ptr [edi + 0x94]"
],
[
1866354057,
2,
"push 0"
],
[
1866354059,
2,
"push 0"
],
[
1866354061,
2,
"push 0"
],
[
1866354063,
1,
"push eax"
],
[
1866354064,
5,
"call 0x6f6ac570"
],
[
1866354069,
2,
"mov edx, eax"
],
[
1866354071,
6,
"lea ecx, [ebp - 0x8c]"
],
[
1866354077,
5,
"call 0x6f053b90"
],
[
1866354082,
2,
"mov edx, eax"
],
[
1866354084,
6,
"lea ecx, [ebp - 0x94]"
],
[
1866354090,
5,
"call 0x6f0527e0"
],
[
1866354095,
2,
"mov ecx, eax"
],
[
1866354097,
5,
"call 0x6f052f30"
],
[
1866354102,
1,
"push eax"
],
[
1866354103,
2,
"mov ecx, ebx"
],
[
1866354105,
5,
"call 0x6f23db10"
],
[
1866354110,
6,
"mov edx, dword ptr [edi + 0x98]"
],
[
1866354116,
6,
"lea eax, [ebp - 0x88]"
],
[
1866354122,
6,
"mov ecx, dword ptr [edi + 0x94]"
],
[
1866354128,
2,
"push 0"
],
[
1866354130,
2,
"push 0"
],
[
1866354132,
2,
"push 0"
],
[
1866354134,
1,
"push eax"
],
[
1866354135,
5,
"call 0x6f6ad240"
],
[
1866354140,
2,
"mov edx, eax"
],
[
1866354142,
6,
"lea ecx, [ebp - 0x94]"
],
[
1866354148,
5,
"call 0x6f053b90"
],
[
1866354153,
2,
"mov edx, eax"
],
[
1866354155,
6,
"lea ecx, [ebp - 0x8c]"
],
[
1866354161,
5,
"call 0x6f0527e0"
],
[
1866354166,
2,
"mov ecx, eax"
],
[
1866354168,
5,
"call 0x6f052f30"
],
[
1866354173,
1,
"push eax"
],
[
1866354174,
2,
"mov ecx, ebx"
],
[
1866354176,
5,
"call 0x6f23db50"
],
[
1866354181,
10,
"mov dword ptr [ebp - 0x88], 1"
],
[
1866354191,
2,
"xor ebx, ebx"
],
[
1866354193,
2,
"mov ecx, esi"
],
[
1866354195,
5,
"call 0x6f358ba0"
],
[
1866354200,
2,
"push 0"
],
[
1866354202,
2,
"push 0"
],
[
1866354204,
2,
"push 0"
],
[
1866354206,
10,
"mov dword ptr [edi + 0x94], 0"
],
[
1866354216,
2,
"mov ecx, esi"
],
[
1866354218,
2,
"push 0"
],
[
1866354220,
10,
"mov dword ptr [edi + 0x98], 0"
],
[
1866354230,
5,
"call 0x6f46f180"
],
[
1866354235,
2,
"push 1"
],
[
1866354237,
2,
"push 0"
],
[
1866354239,
2,
"mov ecx, edi"
],
[
1866354241,
5,
"call 0x6f3e9fa0"
],
[
1866354246,
2,
"push 0"
],
[
1866354248,
2,
"mov ecx, esi"
],
[
1866354250,
5,
"call 0x6f46f270"
],
[
1866354255,
2,
"push 1"
],
[
1866354257,
2,
"push 1"
],
[
1866354259,
2,
"push 0"
],
[
1866354261,
2,
"push 0"
],
[
1866354263,
5,
"push 0x416d6963"
],
[
1866354268,
2,
"mov ecx, esi"
],
[
1866354270,
5,
"call 0x6f46f440"
],
[
1866354275,
2,
"test eax, eax"
],
[
1866354277,
2,
"je 0x6f3e4e72"
],
[
1866354279,
2,
"push 1"
],
[
1866354281,
2,
"push 0"
],
[
1866354283,
2,
"mov ecx, eax"
],
[
1866354285,
5,
"call 0x6f3e9fa0"
],
[
1866354290,
2,
"push 0x25"
],
[
1866354292,
2,
"mov ecx, esi"
],
[
1866354294,
5,
"call 0x6f6776c0"
],
[
1866354299,
2,
"mov eax, dword ptr [esi]"
],
[
1866354301,
2,
"mov ecx, esi"
],
[
1866354303,
2,
"push 1"
],
[
1866354305,
2,
"push 0"
],
[
1866354307,
2,
"push 4"
],
[
1866354309,
6,
"mov eax, dword ptr [eax + 0x8c]"
],
[
1866354315,
2,
"call eax"
],
[
1866354317,
2,
"mov ecx, edi"
],
[
1866354319,
2,
"fstp st(0)"
],
[
1866354321,
5,
"call 0x6f3e4860"
],
[
1866354326,
6,
"mov edi, dword ptr [ebp - 0x90]"
],
[
1866354332,
2,
"test ebx, ebx"
],
[
1866354334,
2,
"je 0x6f3e4ea8"
],
[
1866354336,
1,
"push edi"
],
[
1866354337,
2,
"mov ecx, esi"
],
[
1866354339,
5,
"call 0x6f65ef60"
],
[
1866354344,
7,
"cmp dword ptr [ebp - 0x88], 0"
],
[
1866354351,
2,
"je 0x6f3e4eb9"
],
[
1866354353,
1,
"push edi"
],
[
1866354354,
2,
"mov ecx, esi"
],
[
1866354356,
5,
"call 0x6f65ee40"
],
[
1866354361,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866354364,
1,
"pop edi"
],
[
1866354365,
1,
"pop esi"
],
[
1866354366,
2,
"xor ecx, ebp"
],
[
1866354368,
1,
"pop ebx"
],
[
1866354369,
5,
"call 0x6f771125"
],
[
1866354374,
2,
"mov esp, ebp"
],
[
1866354376,
1,
"pop ebp"
],
[
1866354377,
3,
"ret 8"
]
],
"term": "ret 8",
"r624_join": true,
"out_calls": [
[
1866353771,
"0x6f400650"
],
[
1866353785,
"0x6f038ae0"
],
[
1866353798,
"0x6f668890"
],
[
1866353823,
"0x6f056e00"
],
[
1866353868,
"0x6f6ad030"
],
[
1866353887,
"0x6f245300"
],
[
1866353894,
"0x6f23e630"
],
[
1866353915,
"0x6f090b00"
],
[
1866353938,
"0x6f326ba0"
],
[
1866353951,
"0x6f12063a"
],
[
1866353959,
"0x6f668e40"
],
[
1866353982,
"0x6f3255d0"
],
[
1866353991,
"0x6f35a010"
],
[
1866354011,
"0x6f23e630"
],
[
1866354034,
"0x6f02a4b0"
],
[
1866354064,
"0x6f6ac570"
],
[
1866354077,
"0x6f053b90"
],
[
1866354090,
"0x6f0527e0"
],
[
1866354097,
"0x6f052f30"
],
[
1866354105,
"0x6f23db10"
],
[
1866354135,
"0x6f6ad240"
],
[
1866354148,
"0x6f053b90"
],
[
1866354161,
"0x6f0527e0"
],
[
1866354168,
"0x6f052f30"
],
[
1866354176,
"0x6f23db50"
],
[
1866354195,
"0x6f358ba0"
],
[
1866354230,
"0x6f46f180"
],
[
1866354241,
"0x6f3e9fa0"
],
[
1866354250,
"0x6f46f270"
],
[
1866354270,
"0x6f46f440"
],
[
1866354285,
"0x6f3e9fa0"
],
[
1866354294,
"0x6f6776c0"
],
[
1866354321,
"0x6f3e4860"
],
[
1866354339,
"0x6f65ef60"
],
[
1866354356,
"0x6f65ee40"
],
[
1866354369,
"0x6f771125"
]
],
"vt_calls": [
[
1866354315,
"call eax"
]
]
},
"0x6f3f0360": {
"start": 1866400608,
"end": 1866402026,
"bytes": 1418,
"insns": 380,
"boundary": "ret+cc(6)",
"sha": "20625a393dbdc89eb7a9b46fc6909c4fd45fbd297c3079a2e489abf4dd8429c2",
"head8": "558bec6aff68fb64",
"seq": [
[
1866400608,
1,
"push ebp"
],
[
1866400609,
2,
"mov ebp, esp"
],
[
1866400611,
2,
"push -1"
],
[
1866400613,
5,
"push 0x6f8e64fb"
],
[
1866400618,
6,
"mov eax, dword ptr fs:[0]"
],
[
1866400624,
1,
"push eax"
],
[
1866400625,
6,
"sub esp, 0x1d8"
],
[
1866400631,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866400636,
2,
"xor eax, ebp"
],
[
1866400638,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1866400641,
1,
"push ebx"
],
[
1866400642,
1,
"push esi"
],
[
1866400643,
1,
"push edi"
],
[
1866400644,
1,
"push eax"
],
[
1866400645,
3,
"lea eax, [ebp - 0xc]"
],
[
1866400648,
6,
"mov dword ptr fs:[0], eax"
],
[
1866400654,
2,
"mov ebx, ecx"
],
[
1866400656,
6,
"mov eax, dword ptr [ebx + 0xa4]"
],
[
1866400662,
6,
"lea ecx, [ebx + 0xc4]"
],
[
1866400668,
6,
"mov dword ptr [ebp - 0x194], eax"
],
[
1866400674,
3,
"mov eax, dword ptr [ecx + 4]"
],
[
1866400677,
2,
"and eax, dword ptr [ecx]"
],
[
1866400679,
3,
"cmp eax, -1"
],
[
1866400682,
2,
"jne 0x6f3f03b0"
],
[
1866400684,
2,
"xor eax, eax"
],
[
1866400686,
2,
"jmp 0x6f3f03b5"
],
[
1866400688,
5,
"call 0x6f044150"
],
[
1866400693,
2,
"xor esi, esi"
],
[
1866400695,
6,
"mov dword ptr [ebp - 0x198], eax"
],
[
1866400701,
6,
"mov dword ptr [ebp - 0x1a8], esi"
],
[
1866400707,
3,
"mov dword ptr [ebp - 4], esi"
],
[
1866400710,
2,
"test eax, eax"
],
[
1866400712,
2,
"je 0x6f3f03f4"
],
[
1866400714,
5,
"call 0x6f667470"
],
[
1866400719,
6,
"mov ecx, dword ptr [ebp - 0x198]"
],
[
1866400725,
2,
"mov edi, eax"
],
[
1866400727,
2,
"mov edx, dword ptr [ecx]"
],
[
1866400729,
3,
"call dword ptr [edx + 0x1c]"
],
[
1866400732,
2,
"mov edx, edi"
],
[
1866400734,
2,
"mov ecx, eax"
],
[
1866400736,
5,
"call 0x6f02fbf0"
],
[
1866400741,
2,
"test eax, eax"
],
[
1866400743,
2,
"je 0x6f3f03f4"
],
[
1866400745,
6,
"mov eax, dword ptr [ebp - 0x198]"
],
[
1866400751,
2,
"mov esi, eax"
],
[
1866400753,
3,
"inc dword ptr [eax + 4]"
],
[
1866400756,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1866400763,
2,
"test esi, esi"
],
[
1866400765,
2,
"je 0x6f3f040a"
],
[
1866400767,
3,
"dec dword ptr [esi + 4]"
],
[
1866400770,
2,
"jne 0x6f3f040a"
],
[
1866400772,
2,
"mov eax, dword ptr [esi]"
],
[
1866400774,
2,
"mov ecx, esi"
],
[
1866400776,
2,
"call dword ptr [eax]"
],
[
1866400778,
3,
"mov edi, dword ptr [ebx + 0x30]"
],
[
1866400781,
6,
"mov eax, dword ptr [ebx + 0x11c]"
],
[
1866400787,
6,
"mov dword ptr [ebp - 0x19c], eax"
],
[
1866400793,
6,
"mov dword ptr [ebp - 0x198], edi"
],
[
1866400799,
2,
"test edi, edi"
],
[
1866400801,
2,
"jne 0x6f3f0432"
],
[
1866400803,
2,
"mov ecx, ebx"
],
[
1866400805,
5,
"call 0x6f038ae0"
],
[
1866400810,
2,
"mov edi, eax"
],
[
1866400812,
6,
"mov dword ptr [ebp - 0x198], eax"
],
[
1866400818,
2,
"mov ecx, edi"
],
[
1866400820,
5,
"call 0x6f668890"
],
[
1866400825,
2,
"mov edx, dword ptr [edi]"
],
[
1866400827,
2,
"mov ecx, edi"
],
[
1866400829,
6,
"mov dword ptr [ebp - 0x1a0], eax"
],
[
1866400835,
6,
"call dword ptr [edx + 0xec]"
],
[
1866400841,
2,
"mov ecx, ebx"
],
[
1866400843,
6,
"mov dword ptr [ebp - 0x1a4], eax"
],
[
1866400849,
5,
"call 0x6f400650"
],
[
1866400854,
6,
"mov ecx, dword ptr [0x6fbe4238]"
],
[
1866400860,
2,
"test ecx, ecx"
],
[
1866400862,
2,
"je 0x6f3f046d"
],
[
1866400864,
7,
"cmp dword ptr [ecx + 0x3e0], 0"
],
[
1866400871,
6,
"je 0x6f3f08ce"
],
[
1866400877,
6,
"mov ecx, dword ptr [ebp - 0x194]"
],
[
1866400883,
5,
"call 0x6f6ace60"
],
[
1866400888,
2,
"test eax, eax"
],
[
1866400890,
6,
"je 0x6f3f0569"
],
[
1866400896,
6,
"mov edi, dword ptr [ebp - 0x194]"
],
[
1866400902,
2,
"mov ecx, edi"
],
[
1866400904,
6,
"mov edx, dword ptr [ebp - 0x1a4]"
],
[
1866400910,
10,
"mov dword ptr [ebx + 0xa4], 0"
],
[
1866400920,
10,
"mov dword ptr [ebx + 0xc8], 0xffffffff"
],
[
1866400930,
10,
"mov dword ptr [ebx + 0xc4], 0xffffffff"
],
[
1866400940,
10,
"mov dword ptr [ebx + 0x11c], 0"
],
[
1866400950,
5,
"call 0x6f6ad030"
],
[
1866400955,
6,
"mov ecx, dword ptr [ebp - 0x1a0]"
],
[
1866400961,
2,
"push 0"
],
[
1866400963,
1,
"push edi"
],
[
1866400964,
2,
"test eax, eax"
],
[
1866400966,
2,
"je 0x6f3f04cf"
],
[
1866400968,
5,
"call 0x6f245300"
],
[
1866400973,
2,
"jmp 0x6f3f04d4"
],
[
1866400975,
5,
"call 0x6f23e630"
],
[
1866400980,
5,
"push 0x80"
],
[
1866400985,
6,
"lea edx, [ebp - 0x90]"
],
[
1866400991,
5,
"mov ecx, 0x6f9a2f78"
],
[
1866400996,
5,
"call 0x6f090b00"
],
[
1866401001,
6,
"mov edx, dword ptr [ebp - 0x19c]"
],
[
1866401007,
2,
"mov ecx, edi"
],
[
1866401009,
3,
"lea edx, [edx - 1]"
],
[
1866401012,
5,
"call 0x6f326ba0"
],
[
1866401017,
2,
"mov edi, eax"
],
[
1866401019,
6,
"lea eax, [ebp - 0x190]"
],
[
1866401025,
5,
"push 0x100"
],
[
1866401030,
1,
"push eax"
],
[
1866401031,
1,
"push edi"
],
[
1866401032,
5,
"call 0x6f1206e2"
],
[
1866401037,
2,
"mov edx, eax"
],
[
1866401039,
2,
"mov ecx, edi"
],
[
1866401041,
5,
"call 0x6f2a2300"
],
[
1866401046,
5,
"push 0x80"
],
[
1866401051,
6,
"lea eax, [ebp - 0x190]"
],
[
1866401057,
1,
"push eax"
],
[
1866401058,
6,
"lea eax, [ebp - 0x90]"
],
[
1866401064,
1,
"push eax"
],
[
1866401065,
5,
"call 0x6f12063a"
],
[
1866401070,
6,
"mov edi, dword ptr [ebp - 0x198]"
],
[
1866401076,
3,
"mov ecx, dword ptr [edi + 0x30]"
],
[
1866401079,
5,
"call 0x6f668e40"
],
[
1866401084,
6,
"lea ecx, [ebp - 0x90]"
],
[
1866401090,
2,
"mov edx, eax"
],
[
1866401092,
1,
"push ecx"
],
[
1866401093,
2,
"push 1"
],
[
1866401095,
2,
"push 0"
],
[
1866401097,
5,
"mov ecx, 0x6f9a9ce8"
],
[
1866401102,
5,
"call 0x6f3255d0"
],
[
1866401107,
2,
"mov edx, eax"
],
[
1866401109,
2,
"mov ecx, edi"
],
[
1866401111,
5,
"call 0x6f35a010"
],
[
1866401116,
6,
"push dword ptr [ebp - 0x194]"
],
[
1866401122,
2,
"mov ecx, edi"
],
[
1866401124,
5,
"call 0x6f65ef60"
],
[
1866401129,
6,
"mov ecx, dword ptr [ebp - 0x194]"
],
[
1866401135,
5,
"call 0x6f66ec30"
],
[
1866401140,
2,
"test eax, eax"
],
[
1866401142,
6,
"je 0x6f3f08a4"
],
[
1866401148,
10,
"mov dword ptr [ebx + 0xa4], 0"
],
[
1866401158,
6,
"lea eax, [ebp - 0x1d8]"
],
[
1866401164,
10,
"mov dword ptr [ebx + 0xc8], 0xffffffff"
],
[
1866401174,
2,
"mov ecx, edi"
],
[
1866401176,
10,
"mov dword ptr [ebx + 0xc4], 0xffffffff"
],
[
1866401186,
10,
"mov dword ptr [ebx + 0x11c], 0"
],
[
1866401196,
1,
"push eax"
],
[
1866401197,
2,
"mov eax, dword ptr [edi]"
],
[
1866401199,
6,
"call dword ptr [eax + 0xb8]"
],
[
1866401205,
2,
"mov ecx, eax"
],
[
1866401207,
5,
"call 0x6f03b720"
],
[
1866401212,
6,
"mov eax, dword ptr [ebp - 0x1d8]"
],
[
1866401218,
2,
"push 1"
],
[
1866401220,
2,
"push 1"
],
[
1866401222,
6,
"mov dword ptr [ebp - 0x1b4], eax"
],
[
1866401228,
6,
"mov eax, dword ptr [ebp - 0x1d4]"
],
[
1866401234,
2,
"push 0"
],
[
1866401236,
6,
"mov dword ptr [ebp - 0x1b0], eax"
],
[
1866401242,
6,
"mov eax, dword ptr [ebp - 0x1d0]"
],
[
1866401248,
2,
"push 0"
],
[
1866401250,
6,
"mov dword ptr [ebp - 0x1ac], eax"
],
[
1866401256,
10,
"mov dword ptr [ebp - 0x1c4], 0"
],
[
1866401266,
10,
"mov dword ptr [ebp - 0x1c8], 0"
],
[
1866401276,
10,
"mov dword ptr [ebp - 0x1cc], 0"
],
[
1866401286,
5,
"call 0x6f3f8250"
],
[
1866401291,
1,
"push eax"
],
[
1866401292,
2,
"mov ecx, edi"
],
[
1866401294,
5,
"call 0x6f46f440"
],
[
1866401299,
6,
"mov dword ptr [ebp - 0x1a0], eax"
],
[
1866401305,
2,
"test eax, eax"
],
[
1866401307,
2,
"je 0x6f3f063f"
],
[
1866401309,
6,
"lea ecx, [ebp - 0x1cc]"
],
[
1866401315,
1,
"push ecx"
],
[
1866401316,
2,
"mov ecx, eax"
],
[
1866401318,
5,
"call 0x6f3f9f00"
],
[
1866401323,
2,
"test eax, eax"
],
[
1866401325,
6,
"lea ecx, [ebp - 0x1cc]"
],
[
1866401331,
5,
"mov eax, 0"
],
[
1866401336,
3,
"cmove ecx, eax"
],
[
1866401339,
2,
"mov eax, ecx"
],
[
1866401341,
2,
"jmp 0x6f3f0641"
],
[
1866401343,
2,
"xor eax, eax"
],
[
1866401345,
6,
"mov edx, dword ptr [ebp - 0x194]"
],
[
1866401351,
2,
"mov ecx, edi"
],
[
1866401353,
2,
"push 0"
],
[
1866401355,
1,
"push eax"
],
[
1866401356,
6,
"lea eax, [ebp - 0x1b4]"
],
[
1866401362,
1,
"push eax"
],
[
1866401363,
5,
"call 0x6f650cb0"
],
[
1866401368,
2,
"test eax, eax"
],
[
1866401370,
2,
"jne 0x6f3f06d3"
],
[
1866401372,
1,
"push eax"
],
[
1866401373,
2,
"xor edx, edx"
],
[
1866401375,
3,
"lea ecx, [eax + 0x49]"
],
[
1866401378,
5,
"call 0x6f3589e0"
],
[
1866401383,
2,
"mov ecx, ebx"
],
[
1866401385,
5,
"call 0x6f400650"
],
[
1866401390,
6,
"mov eax, dword ptr [ebp - 0x194]"
],
[
1866401396,
6,
"lea ecx, [ebx + 0xc4]"
],
[
1866401402,
1,
"push esi"
],
[
1866401403,
6,
"mov dword ptr [ebx + 0xa4], eax"
],
[
1866401409,
5,
"call 0x6f206680"
],
[
1866401414,
6,
"mov eax, dword ptr [ebp - 0x19c]"
],
[
1866401420,
6,
"mov ecx, dword ptr [ebp - 0x194]"
],
[
1866401426,
6,
"mov dword ptr [ebx + 0x11c], eax"
],
[
1866401432,
5,
"call 0x6f64e680"
],
[
1866401437,
2,
"mov edx, eax"
],
[
1866401439,
6,
"lea ecx, [ebp - 0x1a4]"
],
[
1866401445,
5,
"call 0x6f053b90"
],
[
1866401450,
6,
"lea eax, [ebp - 0x1a4]"
],
[
1866401456,
2,
"mov ecx, ebx"
],
[
1866401458,
1,
"push eax"
],
[
1866401459,
5,
"call 0x6f415410"
],
[
1866401464,
6,
"lea eax, [ebp - 0x19c]"
],
[
1866401470,
2,
"mov ecx, edi"
],
[
1866401472,
1,
"push eax"
],
[
1866401473,
5,
"call 0x6f64e630"
],
[
1866401478,
1,
"push eax"
],
[
1866401479,
2,
"mov ecx, ebx"
],
[
1866401481,
5,
"call 0x6f4193c0"
],
[
1866401486,
5,
"jmp 0x6f3f08ce"
],
[
1866401491,
2,
"test esi, esi"
],
[
1866401493,
2,
"jne 0x6f3f073d"
],
[
1866401495,
2,
"push -1"
],
[
1866401497,
1,
"push esi"
],
[
1866401498,
5,
"push 0x404"
],
[
1866401503,
5,
"push 0x6fbb81d4"
],
[
1866401508,
6,
"lea eax, [ebp - 0x1b0]"
],
[
1866401514,
2,
"mov ecx, edi"
],
[
1866401516,
1,
"push eax"
],
[
1866401517,
6,
"lea eax, [ebp - 0x1b4]"
],
[
1866401523,
1,
"push eax"
],
[
1866401524,
2,
"mov eax, dword ptr [edi]"
],
[
1866401526,
6,
"call dword ptr [eax + 0xec]"
],
[
1866401532,
6,
"mov edx, dword ptr [ebp - 0x194]"
],
[
1866401538,
2,
"mov ecx, eax"
],
[
1866401540,
5,
"call 0x6f65a140"
],
[
1866401545,
2,
"mov esi, eax"
],
[
1866401547,
2,
"test esi, esi"
],
[
1866401549,
6,
"je 0x6f3f08a4"
],
[
1866401555,
7,
"or dword ptr [esi + 0x64], 0x300"
],
[
1866401562,
2,
"mov ecx, esi"
],
[
1866401564,
5,
"call 0x6f673710"
],
[
1866401569,
2,
"push 0"
],
[
1866401571,
2,
"push 1"
],
[
1866401573,
2,
"push 0"
],
[
1866401575,
2,
"xor edx, edx"
],
[
1866401577,
2,
"mov ecx, esi"
],
[
1866401579,
5,
"call 0x6f35a010"
],
[
1866401584,
1,
"push esi"
],
[
1866401585,
2,
"mov ecx, edi"
],
[
1866401587,
5,
"call 0x6f65fed0"
],
[
1866401592,
5,
"jmp 0x6f3f0894"
],
[
1866401597,
2,
"mov eax, dword ptr [esi]"
],
[
1866401599,
6,
"lea ecx, [ebp - 0x1b0]"
],
[
1866401605,
2,
"push 0"
],
[
1866401607,
2,
"push -1"
],
[
1866401609,
2,
"push 0"
],
[
1866401611,
2,
"push 0"
],
[
1866401613,
2,
"push 0"
],
[
1866401615,
2,
"push -1"
],
[
1866401617,
2,
"push 1"
],
[
1866401619,
2,
"push 0"
],
[
1866401621,
1,
"push ecx"
],
[
1866401622,
6,
"lea ecx, [ebp - 0x1b4]"
],
[
1866401628,
1,
"push ecx"
],
[
1866401629,
2,
"mov ecx, esi"
],
[
1866401631,
6,
"call dword ptr [eax + 0x180]"
],
[
1866401637,
5,
"mov edx, 1"
],
[
1866401642,
2,
"mov ecx, edx"
],
[
1866401644,
5,
"call 0x6f358980"
],
[
1866401649,
2,
"push 0"
],
[
1866401651,
5,
"mov edx, 0x6f99cca8"
],
[
1866401656,
5,
"mov ecx, 0x6f951b14"
],
[
1866401661,
5,
"call 0x6f02a380"
],
[
1866401666,
2,
"test eax, eax"
],
[
1866401668,
2,
"je 0x6f3f079c"
],
[
1866401670,
3,
"mov edx, dword ptr [esi + 0x30]"
],
[
1866401673,
6,
"lea ecx, [ebp - 0x1b8]"
],
[
1866401679,
5,
"call 0x6f67cec0"
],
[
1866401684,
6,
"lea eax, [ebp - 0x1b8]"
],
[
1866401690,
2,
"jmp 0x6f3f07dd"
],
[
1866401692,
2,
"push 0"
],
[
1866401694,
5,
"push 0x6f99ccbc"
],
[
1866401699,
5,
"mov edx, 0x6f951b14"
],
[
1866401704,
6,
"lea ecx, [ebp - 0x1c0]"
],
[
1866401710,
5,
"call 0x6f02a4b0"
],
[
1866401715,
6,
"lea eax, [ebp - 0x1bc]"
],
[
1866401721,
1,
"push eax"
],
[
1866401722,
6,
"lea ecx, [esi + 0xb8]"
],
[
1866401728,
5,
"call 0x6f03ae60"
],
[
1866401733,
6,
"lea eax, [ebp - 0x1c0]"
],
[
1866401739,
1,
"push eax"
],
[
1866401740,
6,
"lea edx, [ebp - 0x1bc]"
],
[
1866401746,
6,
"lea ecx, [ebp - 0x1e4]"
],
[
1866401752,
5,
"call 0x6f0527e0"
],
[
1866401757,
2,
"push 0"
],
[
1866401759,
5,
"push 0x6f99ccd4"
],
[
1866401764,
5,
"mov edx, 0x6f951b14"
],
[
1866401769,
6,
"mov dword ptr [ebp - 0x19c], eax"
],
[
1866401775,
6,
"lea ecx, [ebp - 0x1a8]"
],
[
1866401781,
5,
"call 0x6f02a4b0"
],
[
1866401786,
2,
"push 1"
],
[
1866401788,
5,
"push 0x504"
],
[
1866401793,
6,
"push dword ptr [ebp - 0x19c]"
],
[
1866401799,
6,
"lea eax, [ebp - 0x1a8]"
],
[
1866401805,
1,
"push eax"
],
[
1866401806,
2,
"mov eax, dword ptr [esi]"
],
[
1866401808,
6,
"lea ecx, [ebp - 0x1e0]"
],
[
1866401814,
1,
"push ecx"
],
[
1866401815,
2,
"mov ecx, esi"
],
[
1866401817,
6,
"call dword ptr [eax + 0x130]"
],
[
1866401823,
2,
"mov edx, eax"
],
[
1866401825,
6,
"lea ecx, [ebp - 0x1dc]"
],
[
1866401831,
5,
"call 0x6f0527e0"
],
[
1866401836,
1,
"push eax"
],
[
1866401837,
2,
"mov eax, dword ptr [edi]"
],
[
1866401839,
2,
"mov ecx, edi"
],
[
1866401841,
6,
"call dword ptr [eax + 0xec]"
],
[
1866401847,
1,
"push eax"
],
[
1866401848,
2,
"mov ecx, esi"
],
[
1866401850,
5,
"call 0x6f677ef0"
],
[
1866401855,
1,
"push esi"
],
[
1866401856,
2,
"mov ecx, ebx"
],
[
1866401858,
5,
"call 0x6f419c90"
],
[
1866401863,
6,
"mov ecx, dword ptr [ebp - 0x198]"
],
[
1866401869,
2,
"mov edi, dword ptr [ebx]"
],
[
1866401871,
2,
"push 0"
],
[
1866401873,
6,
"push dword ptr [ebp - 0x194]"
],
[
1866401879,
5,
"call 0x6f668890"
],
[
1866401884,
1,
"push eax"
],
[
1866401885,
2,
"mov ecx, ebx"
],
[
1866401887,
6,
"call dword ptr [edi + 0x314]"
],
[
1866401893,
2,
"xor edx, edx"
],
[
1866401895,
2,
"xor ecx, ecx"
],
[
1866401897,
5,
"call 0x6f358980"
],
[
1866401902,
2,
"push 0"
],
[
1866401904,
2,
"mov ecx, esi"
],
[
1866401906,
5,
"call 0x6f67fa80"
],
[
1866401911,
2,
"mov ecx, esi"
],
[
1866401913,
5,
"call 0x6f673710"
],
[
1866401918,
2,
"push 0"
],
[
1866401920,
2,
"push 1"
],
[
1866401922,
2,
"push 0"
],
[
1866401924,
2,
"xor edx, edx"
],
[
1866401926,
2,
"mov ecx, esi"
],
[
1866401928,
5,
"call 0x6f35a010"
],
[
1866401933,
2,
"mov ecx, esi"
],
[
1866401935,
5,
"call 0x6f65ce20"
],
[
1866401940,
6,
"mov ecx, dword ptr [ebp - 0x1a0]"
],
[
1866401946,
2,
"test ecx, ecx"
],
[
1866401948,
2,
"je 0x6f3f08a4"
],
[
1866401950,
1,
"push esi"
],
[
1866401951,
5,
"call 0x6f40bfe0"
],
[
1866401956,
6,
"mov ecx, dword ptr [ebp - 0x198]"
],
[
1866401962,
2,
"xor edx, edx"
],
[
1866401964,
5,
"call 0x6f359b00"
],
[
1866401969,
2,
"mov eax, dword ptr [ebx]"
],
[
1866401971,
2,
"mov ecx, ebx"
],
[
1866401973,
6,
"call dword ptr [eax + 0x324]"
],
[
1866401979,
2,
"test eax, eax"
],
[
1866401981,
2,
"jne 0x6f3f08c7"
],
[
1866401983,
1,
"push eax"
],
[
1866401984,
2,
"mov ecx, ebx"
],
[
1866401986,
5,
"call 0x6f3e9500"
],
[
1866401991,
2,
"mov ecx, ebx"
],
[
1866401993,
5,
"call 0x6f3e4860"
],
[
1866401998,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1866402001,
7,
"mov dword ptr fs:[0], ecx"
],
[
1866402008,
1,
"pop ecx"
],
[
1866402009,
1,
"pop edi"
],
[
1866402010,
1,
"pop esi"
],
[
1866402011,
1,
"pop ebx"
],
[
1866402012,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1866402015,
2,
"xor ecx, ebp"
],
[
1866402017,
5,
"call 0x6f771125"
],
[
1866402022,
2,
"mov esp, ebp"
],
[
1866402024,
1,
"pop ebp"
],
[
1866402025,
1,
"ret"
]
],
"term": "ret",
"r624_join": true,
"out_calls": [
[
1866400688,
"0x6f044150"
],
[
1866400714,
"0x6f667470"
],
[
1866400736,
"0x6f02fbf0"
],
[
1866400805,
"0x6f038ae0"
],
[
1866400820,
"0x6f668890"
],
[
1866400849,
"0x6f400650"
],
[
1866400883,
"0x6f6ace60"
],
[
1866400950,
"0x6f6ad030"
],
[
1866400968,
"0x6f245300"
],
[
1866400975,
"0x6f23e630"
],
[
1866400996,
"0x6f090b00"
],
[
1866401012,
"0x6f326ba0"
],
[
1866401032,
"0x6f1206e2"
],
[
1866401041,
"0x6f2a2300"
],
[
1866401065,
"0x6f12063a"
],
[
1866401079,
"0x6f668e40"
],
[
1866401102,
"0x6f3255d0"
],
[
1866401111,
"0x6f35a010"
],
[
1866401124,
"0x6f65ef60"
],
[
1866401135,
"0x6f66ec30"
],
[
1866401207,
"0x6f03b720"
],
[
1866401286,
"0x6f3f8250"
],
[
1866401294,
"0x6f46f440"
],
[
1866401318,
"0x6f3f9f00"
],
[
1866401363,
"0x6f650cb0"
],
[
1866401378,
"0x6f3589e0"
],
[
1866401385,
"0x6f400650"
],
[
1866401409,
"0x6f206680"
],
[
1866401432,
"0x6f64e680"
],
[
1866401445,
"0x6f053b90"
],
[
1866401459,
"0x6f415410"
],
[
1866401473,
"0x6f64e630"
],
[
1866401481,
"0x6f4193c0"
],
[
1866401540,
"0x6f65a140"
],
[
1866401564,
"0x6f673710"
],
[
1866401579,
"0x6f35a010"
],
[
1866401587,
"0x6f65fed0"
],
[
1866401644,
"0x6f358980"
],
[
1866401661,
"0x6f02a380"
],
[
1866401679,
"0x6f67cec0"
],
[
1866401710,
"0x6f02a4b0"
],
[
1866401728,
"0x6f03ae60"
],
[
1866401752,
"0x6f0527e0"
],
[
1866401781,
"0x6f02a4b0"
],
[
1866401831,
"0x6f0527e0"
],
[
1866401850,
"0x6f677ef0"
],
[
1866401858,
"0x6f419c90"
],
[
1866401879,
"0x6f668890"
],
[
1866401897,
"0x6f358980"
],
[
1866401906,
"0x6f67fa80"
],
[
1866401913,
"0x6f673710"
],
[
1866401928,
"0x6f35a010"
],
[
1866401935,
"0x6f65ce20"
],
[
1866401951,
"0x6f40bfe0"
],
[
1866401964,
"0x6f359b00"
],
[
1866401986,
"0x6f3e9500"
],
[
1866401993,
"0x6f3e4860"
],
[
1866402017,
"0x6f771125"
]
],
"vt_calls": [
[
1866400729,
"call dword ptr [edx + 0x1c]"
],
[
1866400776,
"call dword ptr [eax]"
],
[
1866400835,
"call dword ptr [edx + 0xec]"
],
[
1866401199,
"call dword ptr [eax + 0xb8]"
],
[
1866401526,
"call dword ptr [eax + 0xec]"
],
[
1866401631,
"call dword ptr [eax + 0x180]"
],
[
1866401817,
"call dword ptr [eax + 0x130]"
],
[
1866401841,
"call dword ptr [eax + 0xec]"
],
[
1866401887,
"call dword ptr [edi + 0x314]"
],
[
1866401973,
"call dword ptr [eax + 0x324]"
]
]
},
"0x6f3f90a0": {
"start": 1866436768,
"end": 1866436964,
"bytes": 196,
"insns": 73,
"boundary": "ret+cc(12)",
"sha": "ffc097112e4201ff3acfd13373d058b821042dcecf4f528b98a2f53d16ff51d7",
"head8": "558bec518b413085",
"seq": [
[
1866436768,
1,
"push ebp"
],
[
1866436769,
2,
"mov ebp, esp"
],
[
1866436771,
1,
"push ecx"
],
[
1866436772,
3,
"mov eax, dword ptr [ecx + 0x30]"
],
[
1866436775,
2,
"test eax, eax"
],
[
1866436777,
2,
"jne 0x6f3f90b0"
],
[
1866436779,
5,
"call 0x6f038ae0"
],
[
1866436784,
2,
"mov edx, dword ptr [eax]"
],
[
1866436786,
2,
"mov ecx, eax"
],
[
1866436788,
1,
"push esi"
],
[
1866436789,
6,
"mov esi, dword ptr [0x6fbe4238]"
],
[
1866436795,
6,
"call dword ptr [edx + 0xec]"
],
[
1866436801,
1,
"push eax"
],
[
1866436802,
2,
"mov ecx, esi"
],
[
1866436804,
5,
"call 0x6f1c3330"
],
[
1866436809,
2,
"mov ecx, eax"
],
[
1866436811,
3,
"mov dword ptr [ebp - 4], ecx"
],
[
1866436814,
4,
"cmp byte ptr [ecx + 0x30], 0xc"
],
[
1866436818,
2,
"jb 0x6f3f90ef"
],
[
1866436820,
3,
"mov eax, dword ptr [ebp + 0x10]"
],
[
1866436823,
1,
"pop esi"
],
[
1866436824,
6,
"mov dword ptr [eax], 0"
],
[
1866436830,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1866436833,
6,
"mov dword ptr [eax], 0"
],
[
1866436839,
2,
"xor eax, eax"
],
[
1866436841,
2,
"mov esp, ebp"
],
[
1866436843,
1,
"pop ebp"
],
[
1866436844,
3,
"ret 0xc"
],
[
1866436847,
6,
"mov eax, dword ptr [ecx + 0x2b0]"
],
[
1866436853,
1,
"push ebx"
],
[
1866436854,
1,
"push edi"
],
[
1866436855,
5,
"mov edi, 4"
],
[
1866436860,
2,
"cmp eax, edi"
],
[
1866436862,
3,
"cmovb edi, eax"
],
[
1866436865,
2,
"xor esi, esi"
],
[
1866436867,
2,
"test edi, edi"
],
[
1866436869,
2,
"je 0x6f3f9147"
],
[
1866436871,
3,
"mov ebx, dword ptr [ebp + 8]"
],
[
1866436874,
6,
"lea ebx, [ebx]"
],
[
1866436880,
1,
"push esi"
],
[
1866436881,
5,
"call 0x6f247c30"
],
[
1866436886,
2,
"mov ecx, eax"
],
[
1866436888,
2,
"test ecx, ecx"
],
[
1866436890,
2,
"je 0x6f3f9121"
],
[
1866436892,
3,
"cmp dword ptr [ecx + 0x30], ebx"
],
[
1866436895,
2,
"je 0x6f3f912b"
],
[
1866436897,
1,
"inc esi"
],
[
1866436898,
2,
"cmp esi, edi"
],
[
1866436900,
2,
"jae 0x6f3f9147"
],
[
1866436902,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866436905,
2,
"jmp 0x6f3f9110"
],
[
1866436907,
3,
"mov eax, dword ptr [ebp + 0x10]"
],
[
1866436910,
1,
"pop edi"
],
[
1866436911,
1,
"pop ebx"
],
[
1866436912,
1,
"pop esi"
],
[
1866436913,
2,
"mov dword ptr [eax], ecx"
],
[
1866436915,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1866436918,
6,
"mov dword ptr [eax], 0xd01f2"
],
[
1866436924,
5,
"mov eax, 1"
],
[
1866436929,
2,
"mov esp, ebp"
],
[
1866436931,
1,
"pop ebp"
],
[
1866436932,
3,
"ret 0xc"
],
[
1866436935,
3,
"mov eax, dword ptr [ebp + 0x10]"
],
[
1866436938,
1,
"pop edi"
],
[
1866436939,
1,
"pop ebx"
],
[
1866436940,
1,
"pop esi"
],
[
1866436941,
6,
"mov dword ptr [eax], 0"
],
[
1866436947,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1866436950,
6,
"mov dword ptr [eax], 0"
],
[
1866436956,
2,
"xor eax, eax"
],
[
1866436958,
2,
"mov esp, ebp"
],
[
1866436960,
1,
"pop ebp"
],
[
1866436961,
3,
"ret 0xc"
]
],
"term": "ret 0xc",
"r624_join": true,
"out_calls": [
[
1866436779,
"0x6f038ae0"
],
[
1866436804,
"0x6f1c3330"
],
[
1866436881,
"0x6f247c30"
]
],
"vt_calls": [
[
1866436795,
"call dword ptr [edx + 0xec]"
]
]
},
"0x6f3f9170": {
"start": 1866436976,
"end": 1866437207,
"bytes": 231,
"insns": 87,
"boundary": "ret+cc(9)",
"sha": "7b9d4e8a692d15879e9fcd32f5ec8d337bcd88a2dcb734834bf06e04ae32c794",
"head8": "558bec83ec08568b",
"seq": [
[
1866436976,
1,
"push ebp"
],
[
1866436977,
2,
"mov ebp, esp"
],
[
1866436979,
3,
"sub esp, 8"
],
[
1866436982,
1,
"push esi"
],
[
1866436983,
2,
"mov esi, ecx"
],
[
1866436985,
3,
"mov eax, dword ptr [esi + 0x30]"
],
[
1866436988,
2,
"test eax, eax"
],
[
1866436990,
2,
"jne 0x6f3f9185"
],
[
1866436992,
5,
"call 0x6f038ae0"
],
[
1866436997,
3,
"push dword ptr [eax + 0x30]"
],
[
1866437000,
2,
"mov ecx, esi"
],
[
1866437002,
3,
"push dword ptr [ebp + 8]"
],
[
1866437005,
5,
"call 0x6f3dd040"
],
[
1866437010,
2,
"test eax, eax"
],
[
1866437012,
2,
"jne 0x6f3f919d"
],
[
1866437014,
1,
"pop esi"
],
[
1866437015,
2,
"mov esp, ebp"
],
[
1866437017,
1,
"pop ebp"
],
[
1866437018,
3,
"ret 0xc"
],
[
1866437021,
3,
"mov eax, dword ptr [esi + 0x30]"
],
[
1866437024,
2,
"test eax, eax"
],
[
1866437026,
2,
"jne 0x6f3f91ab"
],
[
1866437028,
2,
"mov ecx, esi"
],
[
1866437030,
5,
"call 0x6f038ae0"
],
[
1866437035,
2,
"mov edx, dword ptr [eax]"
],
[
1866437037,
2,
"mov ecx, eax"
],
[
1866437039,
6,
"mov esi, dword ptr [0x6fbe4238]"
],
[
1866437045,
1,
"push ebx"
],
[
1866437046,
1,
"push edi"
],
[
1866437047,
6,
"call dword ptr [edx + 0xec]"
],
[
1866437053,
1,
"push eax"
],
[
1866437054,
2,
"mov ecx, esi"
],
[
1866437056,
5,
"call 0x6f1c3330"
],
[
1866437061,
2,
"mov ecx, eax"
],
[
1866437063,
2,
"xor esi, esi"
],
[
1866437065,
3,
"mov dword ptr [ebp - 8], ecx"
],
[
1866437068,
6,
"mov eax, dword ptr [ecx + 0x2b0]"
],
[
1866437074,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866437077,
2,
"test eax, eax"
],
[
1866437079,
2,
"jle 0x6f3f923a"
],
[
1866437081,
7,
"lea esp, [esp]"
],
[
1866437088,
1,
"push esi"
],
[
1866437089,
5,
"call 0x6f247c30"
],
[
1866437094,
2,
"mov edi, eax"
],
[
1866437096,
2,
"test edi, edi"
],
[
1866437098,
2,
"je 0x6f3f9213"
],
[
1866437100,
3,
"mov ebx, dword ptr [edi + 0x30]"
],
[
1866437103,
2,
"push 1"
],
[
1866437105,
2,
"push 1"
],
[
1866437107,
2,
"push 0"
],
[
1866437109,
2,
"push 1"
],
[
1866437111,
5,
"call 0x6f53b860"
],
[
1866437116,
1,
"push eax"
],
[
1866437117,
2,
"mov ecx, edi"
],
[
1866437119,
5,
"call 0x6f46f440"
],
[
1866437124,
2,
"test eax, eax"
],
[
1866437126,
2,
"je 0x6f3f920e"
],
[
1866437128,
6,
"mov ebx, dword ptr [eax + 0x18c]"
],
[
1866437134,
3,
"cmp ebx, dword ptr [ebp + 8]"
],
[
1866437137,
2,
"je 0x6f3f921e"
],
[
1866437139,
1,
"inc esi"
],
[
1866437140,
3,
"cmp esi, dword ptr [ebp - 4]"
],
[
1866437143,
2,
"jge 0x6f3f923a"
],
[
1866437145,
3,
"mov ecx, dword ptr [ebp - 8]"
],
[
1866437148,
2,
"jmp 0x6f3f91e0"
],
[
1866437150,
3,
"mov eax, dword ptr [ebp + 0x10]"
],
[
1866437153,
2,
"mov dword ptr [eax], edi"
],
[
1866437155,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1866437158,
1,
"pop edi"
],
[
1866437159,
1,
"pop ebx"
],
[
1866437160,
1,
"pop esi"
],
[
1866437161,
6,
"mov dword ptr [eax], 0xd0047"
],
[
1866437167,
5,
"mov eax, 1"
],
[
1866437172,
2,
"mov esp, ebp"
],
[
1866437174,
1,
"pop ebp"
],
[
1866437175,
3,
"ret 0xc"
],
[
1866437178,
3,
"mov eax, dword ptr [ebp + 0x10]"
],
[
1866437181,
1,
"pop edi"
],
[
1866437182,
1,
"pop ebx"
],
[
1866437183,
1,
"pop esi"
],
[
1866437184,
6,
"mov dword ptr [eax], 0"
],
[
1866437190,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1866437193,
6,
"mov dword ptr [eax], 0"
],
[
1866437199,
2,
"xor eax, eax"
],
[
1866437201,
2,
"mov esp, ebp"
],
[
1866437203,
1,
"pop ebp"
],
[
1866437204,
3,
"ret 0xc"
]
],
"term": "ret 0xc",
"r624_join": true,
"out_calls": [
[
1866436992,
"0x6f038ae0"
],
[
1866437005,
"0x6f3dd040"
],
[
1866437030,
"0x6f038ae0"
],
[
1866437056,
"0x6f1c3330"
],
[
1866437089,
"0x6f247c30"
],
[
1866437111,
"0x6f53b860"
],
[
1866437119,
"0x6f46f440"
]
],
"vt_calls": [
[
1866437047,
"call dword ptr [edx + 0xec]"
]
]
},
"0x6f3f9260": {
"start": 1866437216,
"end": 1866437400,
"bytes": 184,
"insns": 70,
"boundary": "ret+cc(8)",
"sha": "1e71694b71593d83447fdd9f8a5a41ebdc0eb89e396258ac787f843f42564b9e",
"head8": "558bec8b413083ec",
"seq": [
[
1866437216,
1,
"push ebp"
],
[
1866437217,
2,
"mov ebp, esp"
],
[
1866437219,
3,
"mov eax, dword ptr [ecx + 0x30]"
],
[
1866437222,
3,
"sub esp, 8"
],
[
1866437225,
2,
"test eax, eax"
],
[
1866437227,
2,
"jne 0x6f3f9272"
],
[
1866437229,
5,
"call 0x6f038ae0"
],
[
1866437234,
2,
"mov edx, dword ptr [eax]"
],
[
1866437236,
2,
"mov ecx, eax"
],
[
1866437238,
1,
"push ebx"
],
[
1866437239,
1,
"push esi"
],
[
1866437240,
6,
"mov esi, dword ptr [0x6fbe4238]"
],
[
1866437246,
1,
"push edi"
],
[
1866437247,
6,
"call dword ptr [edx + 0xec]"
],
[
1866437253,
1,
"push eax"
],
[
1866437254,
2,
"mov ecx, esi"
],
[
1866437256,
5,
"call 0x6f1c3330"
],
[
1866437261,
2,
"mov ecx, eax"
],
[
1866437263,
2,
"xor esi, esi"
],
[
1866437265,
3,
"mov dword ptr [ebp - 8], ecx"
],
[
1866437268,
6,
"mov eax, dword ptr [ecx + 0x2b0]"
],
[
1866437274,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866437277,
2,
"test eax, eax"
],
[
1866437279,
2,
"jle 0x6f3f92fb"
],
[
1866437281,
1,
"push esi"
],
[
1866437282,
5,
"call 0x6f247c30"
],
[
1866437287,
2,
"mov edi, eax"
],
[
1866437289,
2,
"test edi, edi"
],
[
1866437291,
2,
"je 0x6f3f92d4"
],
[
1866437293,
3,
"mov ebx, dword ptr [edi + 0x30]"
],
[
1866437296,
2,
"push 1"
],
[
1866437298,
2,
"push 1"
],
[
1866437300,
2,
"push 0"
],
[
1866437302,
2,
"push 1"
],
[
1866437304,
5,
"call 0x6f53b860"
],
[
1866437309,
1,
"push eax"
],
[
1866437310,
2,
"mov ecx, edi"
],
[
1866437312,
5,
"call 0x6f46f440"
],
[
1866437317,
2,
"test eax, eax"
],
[
1866437319,
2,
"je 0x6f3f92cf"
],
[
1866437321,
6,
"mov ebx, dword ptr [eax + 0x18c]"
],
[
1866437327,
3,
"cmp ebx, dword ptr [ebp + 8]"
],
[
1866437330,
2,
"je 0x6f3f92df"
],
[
1866437332,
1,
"inc esi"
],
[
1866437333,
3,
"cmp esi, dword ptr [ebp - 4]"
],
[
1866437336,
2,
"jge 0x6f3f92fb"
],
[
1866437338,
3,
"mov ecx, dword ptr [ebp - 8]"
],
[
1866437341,
2,
"jmp 0x6f3f92a1"
],
[
1866437343,
3,
"mov eax, dword ptr [ebp + 0x10]"
],
[
1866437346,
2,
"mov dword ptr [eax], edi"
],
[
1866437348,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1866437351,
1,
"pop edi"
],
[
1866437352,
1,
"pop esi"
],
[
1866437353,
1,
"pop ebx"
],
[
1866437354,
6,
"mov dword ptr [eax], 0xd0047"
],
[
1866437360,
5,
"mov eax, 1"
],
[
1866437365,
2,
"mov esp, ebp"
],
[
1866437367,
1,
"pop ebp"
],
[
1866437368,
3,
"ret 0xc"
],
[
1866437371,
3,
"mov eax, dword ptr [ebp + 0x10]"
],
[
1866437374,
1,
"pop edi"
],
[
1866437375,
1,
"pop esi"
],
[
1866437376,
1,
"pop ebx"
],
[
1866437377,
6,
"mov dword ptr [eax], 0"
],
[
1866437383,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1866437386,
6,
"mov dword ptr [eax], 0"
],
[
1866437392,
2,
"xor eax, eax"
],
[
1866437394,
2,
"mov esp, ebp"
],
[
1866437396,
1,
"pop ebp"
],
[
1866437397,
3,
"ret 0xc"
]
],
"term": "ret 0xc",
"r624_join": true,
"out_calls": [
[
1866437229,
"0x6f038ae0"
],
[
1866437256,
"0x6f1c3330"
],
[
1866437282,
"0x6f247c30"
],
[
1866437304,
"0x6f53b860"
],
[
1866437312,
"0x6f46f440"
]
],
"vt_calls": [
[
1866437247,
"call dword ptr [edx + 0xec]"
]
]
},
"0x6f3fb230": {
"start": 1866445360,
"end": 1866445663,
"bytes": 303,
"insns": 92,
"boundary": "ret+cc(1)",
"sha": "34be7d63a62e917229ad13114a82d0552655615f955bb014b9b059c6fab84e1c",
"head8": "558bec83ec18566a",
"seq": [
[
1866445360,
1,
"push ebp"
],
[
1866445361,
2,
"mov ebp, esp"
],
[
1866445363,
3,
"sub esp, 0x18"
],
[
1866445366,
1,
"push esi"
],
[
1866445367,
2,
"push 0"
],
[
1866445369,
2,
"mov esi, ecx"
],
[
1866445371,
5,
"mov edx, 0x6f951b14"
],
[
1866445376,
5,
"push 0x6f99cd30"
],
[
1866445381,
3,
"lea ecx, [ebp - 4]"
],
[
1866445384,
5,
"call 0x6f02a4b0"
],
[
1866445389,
2,
"push 0"
],
[
1866445391,
5,
"push 0x6f99cd44"
],
[
1866445396,
5,
"mov edx, 0x6f951b14"
],
[
1866445401,
3,
"lea ecx, [ebp - 0xc]"
],
[
1866445404,
5,
"call 0x6f02a4b0"
],
[
1866445409,
2,
"mov ecx, esi"
],
[
1866445411,
5,
"call 0x6f667a20"
],
[
1866445416,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866445419,
3,
"lea edx, [eax - 1]"
],
[
1866445422,
5,
"call 0x6f053b90"
],
[
1866445427,
1,
"push eax"
],
[
1866445428,
3,
"lea edx, [ebp - 0xc]"
],
[
1866445431,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866445434,
5,
"call 0x6f0527e0"
],
[
1866445439,
1,
"push eax"
],
[
1866445440,
3,
"lea edx, [ebp - 4]"
],
[
1866445443,
3,
"lea ecx, [ebp - 0x18]"
],
[
1866445446,
5,
"call 0x6f0529d0"
],
[
1866445451,
2,
"push 0"
],
[
1866445453,
5,
"push 0x6f99cd88"
],
[
1866445458,
5,
"mov edx, 0x6f951b14"
],
[
1866445463,
3,
"lea ecx, [ebp - 0xc]"
],
[
1866445466,
2,
"mov eax, dword ptr [eax]"
],
[
1866445468,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866445471,
5,
"call 0x6f02a4b0"
],
[
1866445476,
5,
"movss xmm0, dword ptr [ebp - 0xc]"
],
[
1866445481,
4,
"comiss xmm0, dword ptr [ebp - 4]"
],
[
1866445485,
2,
"jbe 0x6f3fb2ba"
],
[
1866445487,
3,
"mov eax, dword ptr [ebp - 4]"
],
[
1866445490,
3,
"mov dword ptr [ebp - 0xc], eax"
],
[
1866445493,
3,
"lea eax, [ebp - 0xc]"
],
[
1866445496,
2,
"jmp 0x6f3fb2d1"
],
[
1866445498,
2,
"push 0"
],
[
1866445500,
5,
"push 0x6f99cd88"
],
[
1866445505,
5,
"mov edx, 0x6f951b14"
],
[
1866445510,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866445513,
5,
"call 0x6f02a4b0"
],
[
1866445518,
3,
"lea eax, [ebp - 0x10]"
],
[
1866445521,
2,
"mov eax, dword ptr [eax]"
],
[
1866445523,
3,
"mov ecx, dword ptr [esi + 0x30]"
],
[
1866445526,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866445529,
3,
"lea eax, [ebp - 4]"
],
[
1866445532,
5,
"push 0x6fb593ec"
],
[
1866445537,
1,
"push eax"
],
[
1866445538,
5,
"call 0x6f669fc0"
],
[
1866445543,
2,
"mov edx, eax"
],
[
1866445545,
3,
"lea ecx, [ebp - 0x18]"
],
[
1866445548,
5,
"call 0x6f053b90"
],
[
1866445553,
2,
"mov edx, eax"
],
[
1866445555,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866445558,
5,
"call 0x6f0527e0"
],
[
1866445563,
2,
"mov edx, eax"
],
[
1866445565,
3,
"lea ecx, [ebp - 8]"
],
[
1866445568,
5,
"call 0x6f0529d0"
],
[
1866445573,
5,
"push 0x6fbb81e8"
],
[
1866445578,
5,
"push 0x6fbb81e8"
],
[
1866445583,
3,
"lea edx, [ebp - 8]"
],
[
1866445586,
3,
"lea ecx, [ebp - 0x18]"
],
[
1866445589,
5,
"call 0x6f052af0"
],
[
1866445594,
2,
"mov ecx, eax"
],
[
1866445596,
5,
"call 0x6f052f30"
],
[
1866445601,
2,
"mov edx, eax"
],
[
1866445603,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866445606,
5,
"call 0x6f053b90"
],
[
1866445611,
2,
"mov edx, eax"
],
[
1866445613,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866445616,
5,
"call 0x6f0527e0"
],
[
1866445621,
3,
"lea ecx, [ebp - 8]"
],
[
1866445624,
2,
"mov eax, dword ptr [eax]"
],
[
1866445626,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1866445629,
5,
"call 0x6f052f30"
],
[
1866445634,
2,
"push 0"
],
[
1866445636,
5,
"mov edx, 0x6f99cc34"
],
[
1866445641,
5,
"mov ecx, 0x6f951b14"
],
[
1866445646,
2,
"mov esi, eax"
],
[
1866445648,
5,
"call 0x6f02a380"
],
[
1866445653,
2,
"cmp esi, eax"
],
[
1866445655,
3,
"cmovb eax, esi"
],
[
1866445658,
1,
"pop esi"
],
[
1866445659,
2,
"mov esp, ebp"
],
[
1866445661,
1,
"pop ebp"
],
[
1866445662,
1,
"ret"
]
],
"term": "ret",
"r624_join": true,
"out_calls": [
[
1866445384,
"0x6f02a4b0"
],
[
1866445404,
"0x6f02a4b0"
],
[
1866445411,
"0x6f667a20"
],
[
1866445422,
"0x6f053b90"
],
[
1866445434,
"0x6f0527e0"
],
[
1866445446,
"0x6f0529d0"
],
[
1866445471,
"0x6f02a4b0"
],
[
1866445513,
"0x6f02a4b0"
],
[
1866445538,
"0x6f669fc0"
],
[
1866445548,
"0x6f053b90"
],
[
1866445558,
"0x6f0527e0"
],
[
1866445568,
"0x6f0529d0"
],
[
1866445589,
"0x6f052af0"
],
[
1866445596,
"0x6f052f30"
],
[
1866445606,
"0x6f053b90"
],
[
1866445616,
"0x6f0527e0"
],
[
1866445629,
"0x6f052f30"
],
[
1866445648,
"0x6f02a380"
]
],
"vt_calls": []
},
"0x6f400710": {
"start": 1866467088,
"end": 1866467191,
"bytes": 103,
"insns": 40,
"boundary": "ret+cc(9)",
"sha": "74c3f460e6c1d4de583ff1d48c61c3e02425f3e7fd2480954af8f04131f8c302",
"head8": "56578bf98b773085",
"seq": [
[
1866467088,
1,
"push esi"
],
[
1866467089,
1,
"push edi"
],
[
1866467090,
2,
"mov edi, ecx"
],
[
1866467092,
3,
"mov esi, dword ptr [edi + 0x30]"
],
[
1866467095,
2,
"test esi, esi"
],
[
1866467097,
2,
"jne 0x6f400722"
],
[
1866467099,
5,
"call 0x6f038ae0"
],
[
1866467104,
2,
"mov esi, eax"
],
[
1866467106,
2,
"push 0"
],
[
1866467108,
2,
"push 0"
],
[
1866467110,
2,
"push 0"
],
[
1866467112,
2,
"push 0"
],
[
1866467114,
2,
"mov ecx, esi"
],
[
1866467116,
5,
"call 0x6f46f180"
],
[
1866467121,
2,
"push 1"
],
[
1866467123,
2,
"push 0"
],
[
1866467125,
2,
"mov ecx, edi"
],
[
1866467127,
5,
"call 0x6f3e9fa0"
],
[
1866467132,
7,
"test dword ptr [edi + 0x20], 0x100"
],
[
1866467139,
2,
"jne 0x6f40074e"
],
[
1866467141,
2,
"push 0"
],
[
1866467143,
2,
"mov ecx, esi"
],
[
1866467145,
5,
"call 0x6f46f270"
],
[
1866467150,
2,
"push 0"
],
[
1866467152,
2,
"mov ecx, edi"
],
[
1866467154,
5,
"call 0x6f3ee470"
],
[
1866467159,
2,
"push 0x25"
],
[
1866467161,
2,
"mov ecx, esi"
],
[
1866467163,
5,
"call 0x6f6776c0"
],
[
1866467168,
2,
"mov eax, dword ptr [esi]"
],
[
1866467170,
2,
"mov ecx, esi"
],
[
1866467172,
2,
"push 1"
],
[
1866467174,
2,
"push 0"
],
[
1866467176,
2,
"push 4"
],
[
1866467178,
6,
"mov eax, dword ptr [eax + 0x8c]"
],
[
1866467184,
2,
"call eax"
],
[
1866467186,
1,
"pop edi"
],
[
1866467187,
2,
"fstp st(0)"
],
[
1866467189,
1,
"pop esi"
],
[
1866467190,
1,
"ret"
]
],
"term": "ret",
"r624_join": true,
"out_calls": [
[
1866467099,
"0x6f038ae0"
],
[
1866467116,
"0x6f46f180"
],
[
1866467127,
"0x6f3e9fa0"
],
[
1866467145,
"0x6f46f270"
],
[
1866467154,
"0x6f3ee470"
],
[
1866467163,
"0x6f6776c0"
]
],
"vt_calls": [
[
1866467184,
"call eax"
]
]
},
"0x6f404910": {
"start": 1866483984,
"end": 1866484287,
"bytes": 303,
"insns": 92,
"boundary": "ret+cc(1)",
"sha": "75aa0c58e0989086a8e4d65e22333e46e60f696f53d2af2273f3d76b9d58758e",
"head8": "558bec83ec18566a",
"seq": [
[
1866483984,
1,
"push ebp"
],
[
1866483985,
2,
"mov ebp, esp"
],
[
1866483987,
3,
"sub esp, 0x18"
],
[
1866483990,
1,
"push esi"
],
[
1866483991,
2,
"push 0"
],
[
1866483993,
2,
"mov esi, ecx"
],
[
1866483995,
5,
"mov edx, 0x6f951b14"
],
[
1866484000,
5,
"push 0x6f99cd58"
],
[
1866484005,
3,
"lea ecx, [ebp - 4]"
],
[
1866484008,
5,
"call 0x6f02a4b0"
],
[
1866484013,
2,
"push 0"
],
[
1866484015,
5,
"push 0x6f99cd70"
],
[
1866484020,
5,
"mov edx, 0x6f951b14"
],
[
1866484025,
3,
"lea ecx, [ebp - 0xc]"
],
[
1866484028,
5,
"call 0x6f02a4b0"
],
[
1866484033,
2,
"mov ecx, esi"
],
[
1866484035,
5,
"call 0x6f667a20"
],
[
1866484040,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866484043,
3,
"lea edx, [eax - 1]"
],
[
1866484046,
5,
"call 0x6f053b90"
],
[
1866484051,
1,
"push eax"
],
[
1866484052,
3,
"lea edx, [ebp - 0xc]"
],
[
1866484055,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866484058,
5,
"call 0x6f0527e0"
],
[
1866484063,
1,
"push eax"
],
[
1866484064,
3,
"lea edx, [ebp - 4]"
],
[
1866484067,
3,
"lea ecx, [ebp - 0x18]"
],
[
1866484070,
5,
"call 0x6f0529d0"
],
[
1866484075,
2,
"push 0"
],
[
1866484077,
5,
"push 0x6f99cd88"
],
[
1866484082,
5,
"mov edx, 0x6f951b14"
],
[
1866484087,
3,
"lea ecx, [ebp - 0xc]"
],
[
1866484090,
2,
"mov eax, dword ptr [eax]"
],
[
1866484092,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866484095,
5,
"call 0x6f02a4b0"
],
[
1866484100,
5,
"movss xmm0, dword ptr [ebp - 0xc]"
],
[
1866484105,
4,
"comiss xmm0, dword ptr [ebp - 4]"
],
[
1866484109,
2,
"jbe 0x6f40499a"
],
[
1866484111,
3,
"mov eax, dword ptr [ebp - 4]"
],
[
1866484114,
3,
"mov dword ptr [ebp - 0xc], eax"
],
[
1866484117,
3,
"lea eax, [ebp - 0xc]"
],
[
1866484120,
2,
"jmp 0x6f4049b1"
],
[
1866484122,
2,
"push 0"
],
[
1866484124,
5,
"push 0x6f99cd88"
],
[
1866484129,
5,
"mov edx, 0x6f951b14"
],
[
1866484134,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866484137,
5,
"call 0x6f02a4b0"
],
[
1866484142,
3,
"lea eax, [ebp - 0x10]"
],
[
1866484145,
2,
"mov eax, dword ptr [eax]"
],
[
1866484147,
3,
"mov ecx, dword ptr [esi + 0x30]"
],
[
1866484150,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866484153,
3,
"lea eax, [ebp - 4]"
],
[
1866484156,
5,
"push 0x6fb593ec"
],
[
1866484161,
1,
"push eax"
],
[
1866484162,
5,
"call 0x6f671320"
],
[
1866484167,
2,
"mov edx, eax"
],
[
1866484169,
3,
"lea ecx, [ebp - 0x18]"
],
[
1866484172,
5,
"call 0x6f053b90"
],
[
1866484177,
2,
"mov edx, eax"
],
[
1866484179,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866484182,
5,
"call 0x6f0527e0"
],
[
1866484187,
2,
"mov edx, eax"
],
[
1866484189,
3,
"lea ecx, [ebp - 8]"
],
[
1866484192,
5,
"call 0x6f0529d0"
],
[
1866484197,
5,
"push 0x6fbb81e8"
],
[
1866484202,
5,
"push 0x6fbb81e8"
],
[
1866484207,
3,
"lea edx, [ebp - 8]"
],
[
1866484210,
3,
"lea ecx, [ebp - 0x18]"
],
[
1866484213,
5,
"call 0x6f052af0"
],
[
1866484218,
2,
"mov ecx, eax"
],
[
1866484220,
5,
"call 0x6f052f30"
],
[
1866484225,
2,
"mov edx, eax"
],
[
1866484227,
3,
"lea ecx, [ebp - 0x14]"
],
[
1866484230,
5,
"call 0x6f053b90"
],
[
1866484235,
2,
"mov edx, eax"
],
[
1866484237,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866484240,
5,
"call 0x6f0527e0"
],
[
1866484245,
3,
"lea ecx, [ebp - 8]"
],
[
1866484248,
2,
"mov eax, dword ptr [eax]"
],
[
1866484250,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1866484253,
5,
"call 0x6f052f30"
],
[
1866484258,
2,
"push 0"
],
[
1866484260,
5,
"mov edx, 0x6f99cc4c"
],
[
1866484265,
5,
"mov ecx, 0x6f951b14"
],
[
1866484270,
2,
"mov esi, eax"
],
[
1866484272,
5,
"call 0x6f02a380"
],
[
1866484277,
2,
"cmp esi, eax"
],
[
1866484279,
3,
"cmovb eax, esi"
],
[
1866484282,
1,
"pop esi"
],
[
1866484283,
2,
"mov esp, ebp"
],
[
1866484285,
1,
"pop ebp"
],
[
1866484286,
1,
"ret"
]
],
"term": "ret",
"r624_join": true,
"out_calls": [
[
1866484008,
"0x6f02a4b0"
],
[
1866484028,
"0x6f02a4b0"
],
[
1866484035,
"0x6f667a20"
],
[
1866484046,
"0x6f053b90"
],
[
1866484058,
"0x6f0527e0"
],
[
1866484070,
"0x6f0529d0"
],
[
1866484095,
"0x6f02a4b0"
],
[
1866484137,
"0x6f02a4b0"
],
[
1866484162,
"0x6f671320"
],
[
1866484172,
"0x6f053b90"
],
[
1866484182,
"0x6f0527e0"
],
[
1866484192,
"0x6f0529d0"
],
[
1866484213,
"0x6f052af0"
],
[
1866484220,
"0x6f052f30"
],
[
1866484230,
"0x6f053b90"
],
[
1866484240,
"0x6f0527e0"
],
[
1866484253,
"0x6f052f30"
],
[
1866484272,
"0x6f02a380"
]
],
"vt_calls": []
},
"0x6f404b00": {
"start": 1866484480,
"end": 1866484618,
"bytes": 138,
"insns": 59,
"boundary": "ret+cc(6)",
"sha": "3aa68cfab3b7d181c103b15a89348e52e2ab975c32d35e5d29e238572536d9b1",
"head8": "558bec518b413085",
"seq": [
[
1866484480,
1,
"push ebp"
],
[
1866484481,
2,
"mov ebp, esp"
],
[
1866484483,
1,
"push ecx"
],
[
1866484484,
3,
"mov eax, dword ptr [ecx + 0x30]"
],
[
1866484487,
2,
"test eax, eax"
],
[
1866484489,
2,
"jne 0x6f404b10"
],
[
1866484491,
5,
"call 0x6f038ae0"
],
[
1866484496,
2,
"mov edx, dword ptr [eax]"
],
[
1866484498,
2,
"mov ecx, eax"
],
[
1866484500,
1,
"push esi"
],
[
1866484501,
6,
"mov esi, dword ptr [0x6fbe4238]"
],
[
1866484507,
6,
"call dword ptr [edx + 0xec]"
],
[
1866484513,
1,
"push eax"
],
[
1866484514,
2,
"mov ecx, esi"
],
[
1866484516,
5,
"call 0x6f1c3330"
],
[
1866484521,
2,
"mov ecx, eax"
],
[
1866484523,
3,
"mov dword ptr [ebp - 4], ecx"
],
[
1866484526,
4,
"cmp byte ptr [ecx + 0x30], 0xc"
],
[
1866484530,
2,
"jb 0x6f404b3d"
],
[
1866484532,
2,
"xor eax, eax"
],
[
1866484534,
1,
"pop esi"
],
[
1866484535,
2,
"mov esp, ebp"
],
[
1866484537,
1,
"pop ebp"
],
[
1866484538,
3,
"ret 4"
],
[
1866484541,
6,
"mov eax, dword ptr [ecx + 0x2b0]"
],
[
1866484547,
1,
"push ebx"
],
[
1866484548,
1,
"push edi"
],
[
1866484549,
5,
"mov edi, 4"
],
[
1866484554,
2,
"cmp eax, edi"
],
[
1866484556,
3,
"cmovb edi, eax"
],
[
1866484559,
2,
"xor esi, esi"
],
[
1866484561,
2,
"test edi, edi"
],
[
1866484563,
2,
"je 0x6f404b7f"
],
[
1866484565,
3,
"mov ebx, dword ptr [ebp + 8]"
],
[
1866484568,
1,
"push esi"
],
[
1866484569,
5,
"call 0x6f247c30"
],
[
1866484574,
2,
"test eax, eax"
],
[
1866484576,
2,
"je 0x6f404b67"
],
[
1866484578,
3,
"cmp dword ptr [eax + 0x30], ebx"
],
[
1866484581,
2,
"je 0x6f404b71"
],
[
1866484583,
1,
"inc esi"
],
[
1866484584,
2,
"cmp esi, edi"
],
[
1866484586,
2,
"jae 0x6f404b7f"
],
[
1866484588,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866484591,
2,
"jmp 0x6f404b58"
],
[
1866484593,
1,
"pop edi"
],
[
1866484594,
1,
"pop ebx"
],
[
1866484595,
5,
"mov eax, 1"
],
[
1866484600,
1,
"pop esi"
],
[
1866484601,
2,
"mov esp, ebp"
],
[
1866484603,
1,
"pop ebp"
],
[
1866484604,
3,
"ret 4"
],
[
1866484607,
1,
"pop edi"
],
[
1866484608,
1,
"pop ebx"
],
[
1866484609,
2,
"xor eax, eax"
],
[
1866484611,
1,
"pop esi"
],
[
1866484612,
2,
"mov esp, ebp"
],
[
1866484614,
1,
"pop ebp"
],
[
1866484615,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1866484491,
"0x6f038ae0"
],
[
1866484516,
"0x6f1c3330"
],
[
1866484569,
"0x6f247c30"
]
],
"vt_calls": [
[
1866484507,
"call dword ptr [edx + 0xec]"
]
]
},
"0x6f404b90": {
"start": 1866484624,
"end": 1866484852,
"bytes": 228,
"insns": 94,
"boundary": "ret+cc(12)",
"sha": "0418fd4dcd92ec7601bfcc772cff9b349213ee9228fce811b2c882f93df882b8",
"head8": "558bec5153568bf1",
"seq": [
[
1866484624,
1,
"push ebp"
],
[
1866484625,
2,
"mov ebp, esp"
],
[
1866484627,
1,
"push ecx"
],
[
1866484628,
1,
"push ebx"
],
[
1866484629,
1,
"push esi"
],
[
1866484630,
2,
"mov esi, ecx"
],
[
1866484632,
1,
"push edi"
],
[
1866484633,
3,
"mov eax, dword ptr [esi + 0x30]"
],
[
1866484636,
2,
"test eax, eax"
],
[
1866484638,
2,
"jne 0x6f404ba5"
],
[
1866484640,
5,
"call 0x6f038ae0"
],
[
1866484645,
3,
"mov eax, dword ptr [eax + 0x30]"
],
[
1866484648,
2,
"xor ebx, ebx"
],
[
1866484650,
3,
"mov edi, dword ptr [ebp + 8]"
],
[
1866484653,
2,
"mov ecx, edi"
],
[
1866484655,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866484658,
5,
"call 0x6f6ace60"
],
[
1866484663,
2,
"test eax, eax"
],
[
1866484665,
2,
"je 0x6f404bc7"
],
[
1866484667,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866484670,
2,
"xor edx, edx"
],
[
1866484672,
5,
"call 0x6f325fc0"
],
[
1866484677,
2,
"mov ebx, eax"
],
[
1866484679,
2,
"mov ecx, edi"
],
[
1866484681,
5,
"call 0x6f66ec30"
],
[
1866484686,
2,
"test eax, eax"
],
[
1866484688,
2,
"je 0x6f404bde"
],
[
1866484690,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866484693,
2,
"xor edx, edx"
],
[
1866484695,
5,
"call 0x6f3267d0"
],
[
1866484700,
2,
"mov ebx, eax"
],
[
1866484702,
2,
"test ebx, ebx"
],
[
1866484704,
6,
"je 0x6f404c69"
],
[
1866484710,
3,
"mov edx, dword ptr [ebx + 4]"
],
[
1866484713,
2,
"xor ecx, ecx"
],
[
1866484715,
2,
"test edx, edx"
],
[
1866484717,
2,
"jle 0x6f404bfe"
],
[
1866484719,
3,
"mov eax, dword ptr [ebx + 8]"
],
[
1866484722,
2,
"cmp edi, dword ptr [eax]"
],
[
1866484724,
2,
"je 0x6f404c5b"
],
[
1866484726,
1,
"inc ecx"
],
[
1866484727,
3,
"add eax, 4"
],
[
1866484730,
2,
"cmp ecx, edx"
],
[
1866484732,
2,
"jl 0x6f404bf2"
],
[
1866484734,
3,
"mov ebx, dword ptr [ebp - 4]"
],
[
1866484737,
2,
"mov ecx, ebx"
],
[
1866484739,
5,
"call 0x6f3dd030"
],
[
1866484744,
2,
"test eax, eax"
],
[
1866484746,
2,
"je 0x6f404c69"
],
[
1866484748,
1,
"push ebx"
],
[
1866484749,
1,
"push edi"
],
[
1866484750,
2,
"mov ecx, esi"
],
[
1866484752,
5,
"call 0x6f3dd040"
],
[
1866484757,
2,
"test eax, eax"
],
[
1866484759,
2,
"je 0x6f404c69"
],
[
1866484761,
3,
"mov eax, dword ptr [esi + 0x30]"
],
[
1866484764,
2,
"test eax, eax"
],
[
1866484766,
2,
"jne 0x6f404c27"
],
[
1866484768,
2,
"mov ecx, esi"
],
[
1866484770,
5,
"call 0x6f038ae0"
],
[
1866484775,
2,
"mov ecx, eax"
],
[
1866484777,
5,
"call 0x6f668890"
],
[
1866484782,
2,
"xor esi, esi"
],
[
1866484784,
3,
"mov dword ptr [ebp + 8], eax"
],
[
1866484787,
6,
"mov ebx, dword ptr [eax + 0x2b0]"
],
[
1866484793,
2,
"test ebx, ebx"
],
[
1866484795,
2,
"jle 0x6f404c69"
],
[
1866484797,
3,
"lea ecx, [ecx]"
],
[
1866484800,
1,
"push esi"
],
[
1866484801,
2,
"mov ecx, eax"
],
[
1866484803,
5,
"call 0x6f247c30"
],
[
1866484808,
2,
"test eax, eax"
],
[
1866484810,
2,
"je 0x6f404c51"
],
[
1866484812,
3,
"cmp dword ptr [eax + 0x30], edi"
],
[
1866484815,
2,
"je 0x6f404c5b"
],
[
1866484817,
1,
"inc esi"
],
[
1866484818,
2,
"cmp esi, ebx"
],
[
1866484820,
2,
"jge 0x6f404c69"
],
[
1866484822,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1866484825,
2,
"jmp 0x6f404c40"
],
[
1866484827,
1,
"pop edi"
],
[
1866484828,
1,
"pop esi"
],
[
1866484829,
5,
"mov eax, 1"
],
[
1866484834,
1,
"pop ebx"
],
[
1866484835,
2,
"mov esp, ebp"
],
[
1866484837,
1,
"pop ebp"
],
[
1866484838,
3,
"ret 4"
],
[
1866484841,
1,
"pop edi"
],
[
1866484842,
1,
"pop esi"
],
[
1866484843,
2,
"xor eax, eax"
],
[
1866484845,
1,
"pop ebx"
],
[
1866484846,
2,
"mov esp, ebp"
],
[
1866484848,
1,
"pop ebp"
],
[
1866484849,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1866484640,
"0x6f038ae0"
],
[
1866484658,
"0x6f6ace60"
],
[
1866484672,
"0x6f325fc0"
],
[
1866484681,
"0x6f66ec30"
],
[
1866484695,
"0x6f3267d0"
],
[
1866484739,
"0x6f3dd030"
],
[
1866484752,
"0x6f3dd040"
],
[
1866484770,
"0x6f038ae0"
],
[
1866484777,
"0x6f668890"
],
[
1866484803,
"0x6f247c30"
]
],
"vt_calls": []
},
"0x6f404cd0": {
"start": 1866484944,
"end": 1866485096,
"bytes": 152,
"insns": 62,
"boundary": "ret+cc(8)",
"sha": "11d5c08a0b381bdc45df0c0b009dda8650b0b8b8665901cecd9d9caba517e8d4",
"head8": "558bec8b413083ec",
"seq": [
[
1866484944,
1,
"push ebp"
],
[
1866484945,
2,
"mov ebp, esp"
],
[
1866484947,
3,
"mov eax, dword ptr [ecx + 0x30]"
],
[
1866484950,
3,
"sub esp, 8"
],
[
1866484953,
2,
"test eax, eax"
],
[
1866484955,
2,
"jne 0x6f404ce2"
],
[
1866484957,
5,
"call 0x6f038ae0"
],
[
1866484962,
2,
"mov edx, dword ptr [eax]"
],
[
1866484964,
2,
"mov ecx, eax"
],
[
1866484966,
1,
"push ebx"
],
[
1866484967,
1,
"push esi"
],
[
1866484968,
6,
"mov esi, dword ptr [0x6fbe4238]"
],
[
1866484974,
1,
"push edi"
],
[
1866484975,
6,
"call dword ptr [edx + 0xec]"
],
[
1866484981,
1,
"push eax"
],
[
1866484982,
2,
"mov ecx, esi"
],
[
1866484984,
5,
"call 0x6f1c3330"
],
[
1866484989,
2,
"mov ecx, eax"
],
[
1866484991,
2,
"xor esi, esi"
],
[
1866484993,
3,
"mov dword ptr [ebp - 8], ecx"
],
[
1866484996,
6,
"mov eax, dword ptr [ecx + 0x2b0]"
],
[
1866485002,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866485005,
2,
"test eax, eax"
],
[
1866485007,
2,
"jle 0x6f404d5d"
],
[
1866485009,
1,
"push esi"
],
[
1866485010,
5,
"call 0x6f247c30"
],
[
1866485015,
2,
"mov edi, eax"
],
[
1866485017,
2,
"test edi, edi"
],
[
1866485019,
2,
"je 0x6f404d44"
],
[
1866485021,
3,
"mov ebx, dword ptr [edi + 0x30]"
],
[
1866485024,
2,
"push 1"
],
[
1866485026,
2,
"push 1"
],
[
1866485028,
2,
"push 0"
],
[
1866485030,
2,
"push 1"
],
[
1866485032,
5,
"call 0x6f53b860"
],
[
1866485037,
1,
"push eax"
],
[
1866485038,
2,
"mov ecx, edi"
],
[
1866485040,
5,
"call 0x6f46f440"
],
[
1866485045,
2,
"test eax, eax"
],
[
1866485047,
2,
"je 0x6f404d3f"
],
[
1866485049,
6,
"mov ebx, dword ptr [eax + 0x18c]"
],
[
1866485055,
3,
"cmp ebx, dword ptr [ebp + 8]"
],
[
1866485058,
2,
"je 0x6f404d4f"
],
[
1866485060,
1,
"inc esi"
],
[
1866485061,
3,
"cmp esi, dword ptr [ebp - 4]"
],
[
1866485064,
2,
"jge 0x6f404d5d"
],
[
1866485066,
3,
"mov ecx, dword ptr [ebp - 8]"
],
[
1866485069,
2,
"jmp 0x6f404d11"
],
[
1866485071,
1,
"pop edi"
],
[
1866485072,
1,
"pop esi"
],
[
1866485073,
5,
"mov eax, 1"
],
[
1866485078,
1,
"pop ebx"
],
[
1866485079,
2,
"mov esp, ebp"
],
[
1866485081,
1,
"pop ebp"
],
[
1866485082,
3,
"ret 4"
],
[
1866485085,
1,
"pop edi"
],
[
1866485086,
1,
"pop esi"
],
[
1866485087,
2,
"xor eax, eax"
],
[
1866485089,
1,
"pop ebx"
],
[
1866485090,
2,
"mov esp, ebp"
],
[
1866485092,
1,
"pop ebp"
],
[
1866485093,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1866484957,
"0x6f038ae0"
],
[
1866484984,
"0x6f1c3330"
],
[
1866485010,
"0x6f247c30"
],
[
1866485032,
"0x6f53b860"
],
[
1866485040,
"0x6f46f440"
]
],
"vt_calls": [
[
1866484975,
"call dword ptr [edx + 0xec]"
]
]
},
"0x6f405270": {
"start": 1866486384,
"end": 1866486681,
"bytes": 297,
"insns": 105,
"boundary": "ret+cc(7)",
"sha": "7b6516ae28446adb48d525b715ebdd76dc6423bd6b3ccbaf82516120614aa14c",
"head8": "558bec51568b7508",
"seq": [
[
1866486384,
1,
"push ebp"
],
[
1866486385,
2,
"mov ebp, esp"
],
[
1866486387,
1,
"push ecx"
],
[
1866486388,
1,
"push esi"
],
[
1866486389,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1866486392,
1,
"push edi"
],
[
1866486393,
2,
"mov edi, ecx"
],
[
1866486395,
3,
"cmp esi, 6"
],
[
1866486398,
2,
"jae 0x6f4052c1"
],
[
1866486400,
3,
"lea eax, [esi + 0x14]"
],
[
1866486403,
3,
"lea eax, [esi + eax*2]"
],
[
1866486406,
3,
"lea ecx, [edi + eax*4]"
],
[
1866486409,
5,
"mov eax, 6"
],
[
1866486414,
1,
"push ebx"
],
[
1866486415,
3,
"lea ebx, [esi + 0x3e]"
],
[
1866486418,
2,
"sub eax, esi"
],
[
1866486420,
3,
"lea ebx, [edi + ebx*4]"
],
[
1866486423,
2,
"mov esi, eax"
],
[
1866486425,
7,
"lea esp, [esp]"
],
[
1866486432,
5,
"movq xmm0, qword ptr [ecx + 0xc]"
],
[
1866486437,
3,
"lea ebx, [ebx + 4]"
],
[
1866486440,
4,
"movq qword ptr [ecx], xmm0"
],
[
1866486444,
3,
"lea ecx, [ecx + 0xc]"
],
[
1866486447,
3,
"mov eax, dword ptr [ecx + 8]"
],
[
1866486450,
3,
"mov dword ptr [ecx - 4], eax"
],
[
1866486453,
2,
"mov eax, dword ptr [ebx]"
],
[
1866486455,
3,
"mov dword ptr [ebx - 4], eax"
],
[
1866486458,
1,
"dec esi"
],
[
1866486459,
2,
"jne 0x6f4052a0"
],
[
1866486461,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1866486464,
1,
"pop ebx"
],
[
1866486465,
10,
"mov dword ptr [edi + 0xec], 0xffffffff"
],
[
1866486475,
10,
"mov dword ptr [edi + 0xe8], 0xffffffff"
],
[
1866486485,
2,
"test esi, esi"
],
[
1866486487,
6,
"jne 0x6f405391"
],
[
1866486493,
3,
"mov esi, dword ptr [edi + 0x30]"
],
[
1866486496,
2,
"test esi, esi"
],
[
1866486498,
2,
"jne 0x6f4052ed"
],
[
1866486500,
2,
"mov ecx, edi"
],
[
1866486502,
5,
"call 0x6f038ae0"
],
[
1866486507,
2,
"mov esi, eax"
],
[
1866486509,
6,
"mov edx, dword ptr [edi + 0xa4]"
],
[
1866486515,
6,
"lea ecx, [edi + 0xa0]"
],
[
1866486521,
2,
"and edx, dword ptr [ecx]"
],
[
1866486523,
3,
"cmp edx, -1"
],
[
1866486526,
2,
"je 0x6f405320"
],
[
1866486528,
5,
"call 0x6f044150"
],
[
1866486533,
2,
"test eax, eax"
],
[
1866486535,
2,
"je 0x6f405320"
],
[
1866486537,
2,
"mov ecx, esi"
],
[
1866486539,
5,
"call 0x6f66e6e0"
],
[
1866486544,
1,
"push eax"
],
[
1866486545,
2,
"mov ecx, edi"
],
[
1866486547,
5,
"call 0x6f3db030"
],
[
1866486552,
1,
"pop edi"
],
[
1866486553,
1,
"pop esi"
],
[
1866486554,
2,
"mov esp, ebp"
],
[
1866486556,
1,
"pop ebp"
],
[
1866486557,
3,
"ret 4"
],
[
1866486560,
2,
"push 0"
],
[
1866486562,
2,
"push 0"
],
[
1866486564,
2,
"push 0"
],
[
1866486566,
2,
"push 0"
],
[
1866486568,
2,
"mov ecx, esi"
],
[
1866486570,
5,
"call 0x6f46f180"
],
[
1866486575,
2,
"push 1"
],
[
1866486577,
2,
"push 0"
],
[
1866486579,
2,
"mov ecx, edi"
],
[
1866486581,
5,
"call 0x6f3e9fa0"
],
[
1866486586,
2,
"push 1"
],
[
1866486588,
2,
"mov ecx, esi"
],
[
1866486590,
5,
"call 0x6f46f270"
],
[
1866486595,
2,
"push 1"
],
[
1866486597,
2,
"push 1"
],
[
1866486599,
2,
"push 0"
],
[
1866486601,
2,
"push 0"
],
[
1866486603,
5,
"push 0x416d6963"
],
[
1866486608,
2,
"mov ecx, esi"
],
[
1866486610,
5,
"call 0x6f46f440"
],
[
1866486615,
2,
"test eax, eax"
],
[
1866486617,
2,
"je 0x6f405366"
],
[
1866486619,
2,
"push 1"
],
[
1866486621,
2,
"push 1"
],
[
1866486623,
2,
"mov ecx, eax"
],
[
1866486625,
5,
"call 0x6f3e9fa0"
],
[
1866486630,
2,
"push 0x25"
],
[
1866486632,
2,
"mov ecx, esi"
],
[
1866486634,
5,
"call 0x6f6776c0"
],
[
1866486639,
2,
"mov eax, dword ptr [esi]"
],
[
1866486641,
2,
"mov ecx, esi"
],
[
1866486643,
2,
"push 1"
],
[
1866486645,
2,
"push 0"
],
[
1866486647,
2,
"push 4"
],
[
1866486649,
6,
"mov eax, dword ptr [eax + 0x8c]"
],
[
1866486655,
2,
"call eax"
],
[
1866486657,
2,
"mov ecx, esi"
],
[
1866486659,
2,
"fstp st(0)"
],
[
1866486661,
5,
"call 0x6f358bc0"
],
[
1866486666,
2,
"mov ecx, edi"
],
[
1866486668,
5,
"call 0x6f3e4860"
],
[
1866486673,
1,
"pop edi"
],
[
1866486674,
1,
"pop esi"
],
[
1866486675,
2,
"mov esp, ebp"
],
[
1866486677,
1,
"pop ebp"
],
[
1866486678,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1866486502,
"0x6f038ae0"
],
[
1866486528,
"0x6f044150"
],
[
1866486539,
"0x6f66e6e0"
],
[
1866486547,
"0x6f3db030"
],
[
1866486570,
"0x6f46f180"
],
[
1866486581,
"0x6f3e9fa0"
],
[
1866486590,
"0x6f46f270"
],
[
1866486610,
"0x6f46f440"
],
[
1866486625,
"0x6f3e9fa0"
],
[
1866486634,
"0x6f6776c0"
],
[
1866486661,
"0x6f358bc0"
],
[
1866486668,
"0x6f3e4860"
]
],
"vt_calls": [
[
1866486655,
"call eax"
]
]
},
"0x6f405770": {
"start": 1866487664,
"end": 1866487804,
"bytes": 140,
"insns": 51,
"boundary": "ret+cc(4)",
"sha": "d92518308350b032371d50246cc6656f1239cc03e89e2176332f3534932d6126",
"head8": "558bec6aff685889",
"seq": [
[
1866487664,
1,
"push ebp"
],
[
1866487665,
2,
"mov ebp, esp"
],
[
1866487667,
2,
"push -1"
],
[
1866487669,
5,
"push 0x6f8e8958"
],
[
1866487674,
6,
"mov eax, dword ptr fs:[0]"
],
[
1866487680,
1,
"push eax"
],
[
1866487681,
1,
"push ecx"
],
[
1866487682,
1,
"push esi"
],
[
1866487683,
1,
"push edi"
],
[
1866487684,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866487689,
2,
"xor eax, ebp"
],
[
1866487691,
1,
"push eax"
],
[
1866487692,
3,
"lea eax, [ebp - 0xc]"
],
[
1866487695,
6,
"mov dword ptr fs:[0], eax"
],
[
1866487701,
2,
"mov esi, ecx"
],
[
1866487703,
5,
"push 0xd01b6"
],
[
1866487708,
2,
"push 1"
],
[
1866487710,
3,
"lea eax, [ebp - 0x10]"
],
[
1866487713,
1,
"push eax"
],
[
1866487714,
5,
"call 0x6f404da0"
],
[
1866487719,
2,
"mov edi, eax"
],
[
1866487721,
2,
"mov ecx, dword ptr [edi]"
],
[
1866487723,
7,
"mov dword ptr [ebp - 4], 0"
],
[
1866487730,
2,
"test ecx, ecx"
],
[
1866487732,
2,
"je 0x6f4057b9"
],
[
1866487734,
3,
"inc dword ptr [ecx + 4]"
],
[
1866487737,
6,
"mov ecx, dword ptr [esi + 0xb8]"
],
[
1866487743,
2,
"test ecx, ecx"
],
[
1866487745,
2,
"je 0x6f4057cc"
],
[
1866487747,
3,
"dec dword ptr [ecx + 4]"
],
[
1866487750,
2,
"jne 0x6f4057cc"
],
[
1866487752,
2,
"mov eax, dword ptr [ecx]"
],
[
1866487754,
2,
"call dword ptr [eax]"
],
[
1866487756,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1866487759,
2,
"mov eax, dword ptr [edi]"
],
[
1866487761,
6,
"mov dword ptr [esi + 0xb8], eax"
],
[
1866487767,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1866487774,
2,
"test ecx, ecx"
],
[
1866487776,
2,
"je 0x6f4057eb"
],
[
1866487778,
3,
"dec dword ptr [ecx + 4]"
],
[
1866487781,
2,
"jne 0x6f4057eb"
],
[
1866487783,
2,
"mov eax, dword ptr [ecx]"
],
[
1866487785,
2,
"call dword ptr [eax]"
],
[
1866487787,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1866487790,
7,
"mov dword ptr fs:[0], ecx"
],
[
1866487797,
1,
"pop ecx"
],
[
1866487798,
1,
"pop edi"
],
[
1866487799,
1,
"pop esi"
],
[
1866487800,
2,
"mov esp, ebp"
],
[
1866487802,
1,
"pop ebp"
],
[
1866487803,
1,
"ret"
]
],
"term": "ret",
"r624_join": true,
"out_calls": [
[
1866487714,
"0x6f404da0"
]
],
"vt_calls": [
[
1866487754,
"call dword ptr [eax]"
],
[
1866487785,
"call dword ptr [eax]"
]
]
},
"0x6f405800": {
"start": 1866487808,
"end": 1866487948,
"bytes": 140,
"insns": 51,
"boundary": "ret+cc(4)",
"sha": "8e32af23822d919c0452f858e568e82357ba22f8fb97efe388f4d03f45cdb6e7",
"head8": "558bec6aff688889",
"seq": [
[
1866487808,
1,
"push ebp"
],
[
1866487809,
2,
"mov ebp, esp"
],
[
1866487811,
2,
"push -1"
],
[
1866487813,
5,
"push 0x6f8e8988"
],
[
1866487818,
6,
"mov eax, dword ptr fs:[0]"
],
[
1866487824,
1,
"push eax"
],
[
1866487825,
1,
"push ecx"
],
[
1866487826,
1,
"push esi"
],
[
1866487827,
1,
"push edi"
],
[
1866487828,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866487833,
2,
"xor eax, ebp"
],
[
1866487835,
1,
"push eax"
],
[
1866487836,
3,
"lea eax, [ebp - 0xc]"
],
[
1866487839,
6,
"mov dword ptr fs:[0], eax"
],
[
1866487845,
2,
"mov esi, ecx"
],
[
1866487847,
5,
"push 0xd01b7"
],
[
1866487852,
2,
"push 0"
],
[
1866487854,
3,
"lea eax, [ebp - 0x10]"
],
[
1866487857,
1,
"push eax"
],
[
1866487858,
5,
"call 0x6f404da0"
],
[
1866487863,
2,
"mov edi, eax"
],
[
1866487865,
2,
"mov ecx, dword ptr [edi]"
],
[
1866487867,
7,
"mov dword ptr [ebp - 4], 0"
],
[
1866487874,
2,
"test ecx, ecx"
],
[
1866487876,
2,
"je 0x6f405849"
],
[
1866487878,
3,
"inc dword ptr [ecx + 4]"
],
[
1866487881,
6,
"mov ecx, dword ptr [esi + 0xb8]"
],
[
1866487887,
2,
"test ecx, ecx"
],
[
1866487889,
2,
"je 0x6f40585c"
],
[
1866487891,
3,
"dec dword ptr [ecx + 4]"
],
[
1866487894,
2,
"jne 0x6f40585c"
],
[
1866487896,
2,
"mov eax, dword ptr [ecx]"
],
[
1866487898,
2,
"call dword ptr [eax]"
],
[
1866487900,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1866487903,
2,
"mov eax, dword ptr [edi]"
],
[
1866487905,
6,
"mov dword ptr [esi + 0xb8], eax"
],
[
1866487911,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1866487918,
2,
"test ecx, ecx"
],
[
1866487920,
2,
"je 0x6f40587b"
],
[
1866487922,
3,
"dec dword ptr [ecx + 4]"
],
[
1866487925,
2,
"jne 0x6f40587b"
],
[
1866487927,
2,
"mov eax, dword ptr [ecx]"
],
[
1866487929,
2,
"call dword ptr [eax]"
],
[
1866487931,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1866487934,
7,
"mov dword ptr fs:[0], ecx"
],
[
1866487941,
1,
"pop ecx"
],
[
1866487942,
1,
"pop edi"
],
[
1866487943,
1,
"pop esi"
],
[
1866487944,
2,
"mov esp, ebp"
],
[
1866487946,
1,
"pop ebp"
],
[
1866487947,
1,
"ret"
]
],
"term": "ret",
"r624_join": true,
"out_calls": [
[
1866487858,
"0x6f404da0"
]
],
"vt_calls": [
[
1866487898,
"call dword ptr [eax]"
],
[
1866487929,
"call dword ptr [eax]"
]
]
},
"0x6f408d70": {
"start": 1866501488,
"end": 1866501919,
"bytes": 431,
"insns": 127,
"boundary": "ret+cc(1)",
"sha": "1e353de5aa7f5d528051fadcaa47d697e31f6c86c248b7763ab3eee4998b55d3",
"head8": "558bec81ec880100",
"seq": [
[
1866501488,
1,
"push ebp"
],
[
1866501489,
2,
"mov ebp, esp"
],
[
1866501491,
6,
"sub esp, 0x188"
],
[
1866501497,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866501502,
2,
"xor eax, ebp"
],
[
1866501504,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866501507,
1,
"push edi"
],
[
1866501508,
2,
"mov edi, ecx"
],
[
1866501510,
7,
"cmp dword ptr [edi + 0x94], 0"
],
[
1866501517,
6,
"je 0x6f408f10"
],
[
1866501523,
1,
"push ebx"
],
[
1866501524,
3,
"mov ebx, dword ptr [edi + 0x30]"
],
[
1866501527,
2,
"test ebx, ebx"
],
[
1866501529,
2,
"jne 0x6f408da2"
],
[
1866501531,
5,
"call 0x6f038ae0"
],
[
1866501536,
2,
"mov ebx, eax"
],
[
1866501538,
1,
"push esi"
],
[
1866501539,
2,
"mov ecx, ebx"
],
[
1866501541,
5,
"call 0x6f668890"
],
[
1866501546,
6,
"mov esi, dword ptr [edi + 0x98]"
],
[
1866501552,
2,
"mov ecx, eax"
],
[
1866501554,
2,
"push 1"
],
[
1866501556,
6,
"push dword ptr [edi + 0x94]"
],
[
1866501562,
6,
"mov dword ptr [ebp - 0x188], eax"
],
[
1866501568,
5,
"call 0x6f2486d0"
],
[
1866501573,
2,
"cmp eax, esi"
],
[
1866501575,
6,
"jl 0x6f408f0e"
],
[
1866501581,
6,
"mov ecx, dword ptr [ebp - 0x188]"
],
[
1866501587,
1,
"push edi"
],
[
1866501588,
5,
"push 0x80261"
],
[
1866501593,
5,
"call 0x6f056e00"
],
[
1866501598,
2,
"mov ecx, edi"
],
[
1866501600,
5,
"call 0x6f400650"
],
[
1866501605,
6,
"mov ecx, dword ptr [ebp - 0x188]"
],
[
1866501611,
2,
"push 0"
],
[
1866501613,
6,
"push dword ptr [edi + 0x94]"
],
[
1866501619,
5,
"call 0x6f23e630"
],
[
1866501624,
5,
"push 0x80"
],
[
1866501629,
6,
"lea edx, [ebp - 0x84]"
],
[
1866501635,
5,
"mov ecx, 0x6f9a2f78"
],
[
1866501640,
5,
"call 0x6f090b00"
],
[
1866501645,
6,
"mov edx, dword ptr [edi + 0x98]"
],
[
1866501651,
6,
"mov ecx, dword ptr [edi + 0x94]"
],
[
1866501657,
1,
"dec edx"
],
[
1866501658,
5,
"call 0x6f326ba0"
],
[
1866501663,
2,
"mov esi, eax"
],
[
1866501665,
6,
"lea eax, [ebp - 0x184]"
],
[
1866501671,
5,
"push 0x100"
],
[
1866501676,
1,
"push eax"
],
[
1866501677,
1,
"push esi"
],
[
1866501678,
5,
"call 0x6f1206e2"
],
[
1866501683,
2,
"mov edx, eax"
],
[
1866501685,
2,
"mov ecx, esi"
],
[
1866501687,
5,
"call 0x6f2a2300"
],
[
1866501692,
5,
"push 0x80"
],
[
1866501697,
6,
"lea eax, [ebp - 0x184]"
],
[
1866501703,
1,
"push eax"
],
[
1866501704,
6,
"lea eax, [ebp - 0x84]"
],
[
1866501710,
1,
"push eax"
],
[
1866501711,
5,
"call 0x6f12063a"
],
[
1866501716,
3,
"mov ecx, dword ptr [ebx + 0x30]"
],
[
1866501719,
5,
"call 0x6f668e40"
],
[
1866501724,
6,
"lea ecx, [ebp - 0x84]"
],
[
1866501730,
2,
"mov edx, eax"
],
[
1866501732,
1,
"push ecx"
],
[
1866501733,
2,
"push 1"
],
[
1866501735,
2,
"push 0"
],
[
1866501737,
5,
"mov ecx, 0x6f9a9ce8"
],
[
1866501742,
5,
"call 0x6f3255d0"
],
[
1866501747,
2,
"mov edx, eax"
],
[
1866501749,
2,
"mov ecx, ebx"
],
[
1866501751,
5,
"call 0x6f35a010"
],
[
1866501756,
2,
"mov ecx, ebx"
],
[
1866501758,
5,
"call 0x6f358ba0"
],
[
1866501763,
2,
"push 0"
],
[
1866501765,
2,
"push 0"
],
[
1866501767,
2,
"push 0"
],
[
1866501769,
2,
"push 0"
],
[
1866501771,
2,
"mov ecx, ebx"
],
[
1866501773,
5,
"call 0x6f46f180"
],
[
1866501778,
2,
"push 1"
],
[
1866501780,
2,
"push 0"
],
[
1866501782,
2,
"mov ecx, edi"
],
[
1866501784,
5,
"call 0x6f3e9fa0"
],
[
1866501789,
2,
"push 0"
],
[
1866501791,
2,
"mov ecx, ebx"
],
[
1866501793,
5,
"call 0x6f46f270"
],
[
1866501798,
2,
"push 1"
],
[
1866501800,
2,
"push 1"
],
[
1866501802,
2,
"push 0"
],
[
1866501804,
2,
"push 0"
],
[
1866501806,
5,
"push 0x416d6963"
],
[
1866501811,
2,
"mov ecx, ebx"
],
[
1866501813,
5,
"call 0x6f46f440"
],
[
1866501818,
2,
"test eax, eax"
],
[
1866501820,
2,
"je 0x6f408ec9"
],
[
1866501822,
2,
"push 1"
],
[
1866501824,
2,
"push 0"
],
[
1866501826,
2,
"mov ecx, eax"
],
[
1866501828,
5,
"call 0x6f3e9fa0"
],
[
1866501833,
2,
"push 0x25"
],
[
1866501835,
2,
"mov ecx, ebx"
],
[
1866501837,
5,
"call 0x6f6776c0"
],
[
1866501842,
2,
"mov eax, dword ptr [ebx]"
],
[
1866501844,
2,
"mov ecx, ebx"
],
[
1866501846,
2,
"push 1"
],
[
1866501848,
2,
"push 0"
],
[
1866501850,
2,
"push 4"
],
[
1866501852,
6,
"mov eax, dword ptr [eax + 0x8c]"
],
[
1866501858,
2,
"call eax"
],
[
1866501860,
2,
"mov ecx, edi"
],
[
1866501862,
2,
"fstp st(0)"
],
[
1866501864,
5,
"call 0x6f3e4860"
],
[
1866501869,
6,
"push dword ptr [edi + 0x94]"
],
[
1866501875,
2,
"mov ecx, ebx"
],
[
1866501877,
5,
"call 0x6f65ef60"
],
[
1866501882,
10,
"mov dword ptr [edi + 0x94], 0"
],
[
1866501892,
10,
"mov dword ptr [edi + 0x98], 0"
],
[
1866501902,
1,
"pop esi"
],
[
1866501903,
1,
"pop ebx"
],
[
1866501904,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866501907,
2,
"xor ecx, ebp"
],
[
1866501909,
1,
"pop edi"
],
[
1866501910,
5,
"call 0x6f771125"
],
[
1866501915,
2,
"mov esp, ebp"
],
[
1866501917,
1,
"pop ebp"
],
[
1866501918,
1,
"ret"
]
],
"term": "ret",
"r624_join": true,
"out_calls": [
[
1866501531,
"0x6f038ae0"
],
[
1866501541,
"0x6f668890"
],
[
1866501568,
"0x6f2486d0"
],
[
1866501593,
"0x6f056e00"
],
[
1866501600,
"0x6f400650"
],
[
1866501619,
"0x6f23e630"
],
[
1866501640,
"0x6f090b00"
],
[
1866501658,
"0x6f326ba0"
],
[
1866501678,
"0x6f1206e2"
],
[
1866501687,
"0x6f2a2300"
],
[
1866501711,
"0x6f12063a"
],
[
1866501719,
"0x6f668e40"
],
[
1866501742,
"0x6f3255d0"
],
[
1866501751,
"0x6f35a010"
],
[
1866501758,
"0x6f358ba0"
],
[
1866501773,
"0x6f46f180"
],
[
1866501784,
"0x6f3e9fa0"
],
[
1866501793,
"0x6f46f270"
],
[
1866501813,
"0x6f46f440"
],
[
1866501828,
"0x6f3e9fa0"
],
[
1866501837,
"0x6f6776c0"
],
[
1866501864,
"0x6f3e4860"
],
[
1866501877,
"0x6f65ef60"
],
[
1866501910,
"0x6f771125"
]
],
"vt_calls": [
[
1866501858,
"call eax"
]
]
},
"0x6f40bc30": {
"start": 1866513456,
"end": 1866513894,
"bytes": 438,
"insns": 154,
"boundary": "ret+cc(10)",
"sha": "4bb3e2118ae4db866b837bca2754278d614a7a16825578f184871ef5fcbdbb1b",
"head8": "558bec51535657ff",
"seq": [
[
1866513456,
1,
"push ebp"
],
[
1866513457,
2,
"mov ebp, esp"
],
[
1866513459,
1,
"push ecx"
],
[
1866513460,
1,
"push ebx"
],
[
1866513461,
1,
"push esi"
],
[
1866513462,
1,
"push edi"
],
[
1866513463,
3,
"push dword ptr [ebp + 0x10]"
],
[
1866513466,
3,
"mov edi, dword ptr [ebp + 8]"
],
[
1866513469,
2,
"mov ebx, ecx"
],
[
1866513471,
2,
"mov ecx, edi"
],
[
1866513473,
5,
"call 0x6f247c30"
],
[
1866513478,
2,
"mov esi, eax"
],
[
1866513480,
3,
"mov dword ptr [ebp - 4], esi"
],
[
1866513483,
2,
"test esi, esi"
],
[
1866513485,
6,
"je 0x6f40bddd"
],
[
1866513491,
3,
"cmp esi, dword ptr [ebp + 0xc]"
],
[
1866513494,
6,
"jne 0x6f40bddd"
],
[
1866513500,
1,
"push esi"
],
[
1866513501,
2,
"mov ecx, ebx"
],
[
1866513503,
5,
"call 0x6f3dcbd0"
],
[
1866513508,
2,
"test eax, eax"
],
[
1866513510,
6,
"jne 0x6f40bddd"
],
[
1866513516,
6,
"mov eax, dword ptr [ebx + 0xa4]"
],
[
1866513522,
6,
"lea ecx, [ebx + 0xa0]"
],
[
1866513528,
2,
"and eax, dword ptr [ecx]"
],
[
1866513530,
3,
"cmp eax, -1"
],
[
1866513533,
2,
"jne 0x6f40bc88"
],
[
1866513535,
7,
"mov dword ptr [ebp + 0xc], 0"
],
[
1866513542,
2,
"jmp 0x6f40bc94"
],
[
1866513544,
5,
"call 0x6f044150"
],
[
1866513549,
3,
"mov dword ptr [ebp + 0xc], eax"
],
[
1866513552,
2,
"test eax, eax"
],
[
1866513554,
2,
"jne 0x6f40bcaa"
],
[
1866513556,
3,
"push dword ptr [esi + 0x30]"
],
[
1866513559,
2,
"mov edx, dword ptr [ebx]"
],
[
1866513561,
2,
"mov ecx, ebx"
],
[
1866513563,
1,
"push edi"
],
[
1866513564,
6,
"call dword ptr [edx + 0x310]"
],
[
1866513570,
2,
"test eax, eax"
],
[
1866513572,
6,
"je 0x6f40bddd"
],
[
1866513578,
2,
"push 0"
],
[
1866513580,
2,
"push 0"
],
[
1866513582,
2,
"push 0"
],
[
1866513584,
2,
"mov ecx, esi"
],
[
1866513586,
5,
"call 0x6f3fb230"
],
[
1866513591,
2,
"neg eax"
],
[
1866513593,
2,
"mov ecx, edi"
],
[
1866513595,
1,
"push eax"
],
[
1866513596,
5,
"call 0x6f23db10"
],
[
1866513601,
2,
"push 0"
],
[
1866513603,
2,
"push 0"
],
[
1866513605,
2,
"push 0"
],
[
1866513607,
2,
"mov ecx, esi"
],
[
1866513609,
5,
"call 0x6f404910"
],
[
1866513614,
2,
"neg eax"
],
[
1866513616,
2,
"mov ecx, edi"
],
[
1866513618,
1,
"push eax"
],
[
1866513619,
5,
"call 0x6f23db50"
],
[
1866513624,
3,
"push dword ptr [ebp + 0x10]"
],
[
1866513627,
2,
"mov ecx, edi"
],
[
1866513629,
5,
"call 0x6f24be80"
],
[
1866513634,
2,
"push 1"
],
[
1866513636,
1,
"push ebx"
],
[
1866513637,
2,
"mov ecx, esi"
],
[
1866513639,
5,
"call 0x6f672a90"
],
[
1866513644,
2,
"mov ecx, ebx"
],
[
1866513646,
5,
"call 0x6f3e4860"
],
[
1866513651,
4,
"cmp dword ptr [ebp + 0xc], 0"
],
[
1866513655,
6,
"jne 0x6f40bd88"
],
[
1866513661,
3,
"mov edi, dword ptr [ebx + 0x30]"
],
[
1866513664,
2,
"test edi, edi"
],
[
1866513666,
2,
"jne 0x6f40bd0d"
],
[
1866513668,
2,
"mov ecx, ebx"
],
[
1866513670,
5,
"call 0x6f038ae0"
],
[
1866513675,
2,
"mov edi, eax"
],
[
1866513677,
2,
"push 1"
],
[
1866513679,
2,
"push 1"
],
[
1866513681,
2,
"push 0"
],
[
1866513683,
2,
"push 0"
],
[
1866513685,
5,
"push 0x416d6963"
],
[
1866513690,
2,
"mov ecx, edi"
],
[
1866513692,
5,
"call 0x6f46f440"
],
[
1866513697,
2,
"test eax, eax"
],
[
1866513699,
2,
"je 0x6f40bd30"
],
[
1866513701,
2,
"push 1"
],
[
1866513703,
2,
"push 1"
],
[
1866513705,
2,
"mov ecx, eax"
],
[
1866513707,
5,
"call 0x6f3ee3c0"
],
[
1866513712,
2,
"push 1"
],
[
1866513714,
2,
"mov ecx, edi"
],
[
1866513716,
5,
"call 0x6f46f2d0"
],
[
1866513721,
2,
"push 1"
],
[
1866513723,
2,
"push 0"
],
[
1866513725,
2,
"mov ecx, ebx"
],
[
1866513727,
5,
"call 0x6f3ee3c0"
],
[
1866513732,
2,
"push 0"
],
[
1866513734,
2,
"push 0"
],
[
1866513736,
2,
"push 1"
],
[
1866513738,
2,
"push 0"
],
[
1866513740,
2,
"mov ecx, edi"
],
[
1866513742,
5,
"call 0x6f46f180"
],
[
1866513747,
1,
"push esi"
],
[
1866513748,
6,
"lea ecx, [ebx + 0xa0]"
],
[
1866513754,
5,
"call 0x6f206680"
],
[
1866513759,
3,
"push dword ptr [ebp + 0x10]"
],
[
1866513762,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866513765,
5,
"call 0x6f247c50"
],
[
1866513770,
2,
"mov ecx, edi"
],
[
1866513772,
6,
"mov dword ptr [ebx + 0xf8], eax"
],
[
1866513778,
5,
"call 0x6f66e6e0"
],
[
1866513783,
1,
"push eax"
],
[
1866513784,
2,
"mov ecx, ebx"
],
[
1866513786,
5,
"call 0x6f3db030"
],
[
1866513791,
1,
"pop edi"
],
[
1866513792,
1,
"pop esi"
],
[
1866513793,
1,
"pop ebx"
],
[
1866513794,
2,
"mov esp, ebp"
],
[
1866513796,
1,
"pop ebp"
],
[
1866513797,
3,
"ret 0xc"
],
[
1866513800,
5,
"mov edi, 1"
],
[
1866513805,
6,
"lea esi, [ebx + 0xac]"
],
[
1866513811,
3,
"mov eax, dword ptr [esi + 4]"
],
[
1866513814,
2,
"and eax, dword ptr [esi]"
],
[
1866513816,
3,
"cmp eax, -1"
],
[
1866513819,
2,
"je 0x6f40bdba"
],
[
1866513821,
2,
"mov ecx, esi"
],
[
1866513823,
5,
"call 0x6f044150"
],
[
1866513828,
2,
"test eax, eax"
],
[
1866513830,
2,
"je 0x6f40bdba"
],
[
1866513832,
1,
"inc edi"
],
[
1866513833,
3,
"add esi, 0xc"
],
[
1866513836,
3,
"cmp edi, 7"
],
[
1866513839,
2,
"jb 0x6f40bd93"
],
[
1866513841,
1,
"pop edi"
],
[
1866513842,
1,
"pop esi"
],
[
1866513843,
1,
"pop ebx"
],
[
1866513844,
2,
"mov esp, ebp"
],
[
1866513846,
1,
"pop ebp"
],
[
1866513847,
3,
"ret 0xc"
],
[
1866513850,
3,
"push dword ptr [ebp - 4]"
],
[
1866513853,
3,
"lea eax, [edi + 0x14]"
],
[
1866513856,
3,
"lea eax, [edi + eax*2]"
],
[
1866513859,
3,
"lea ecx, [ebx + eax*4]"
],
[
1866513862,
5,
"call 0x6f206680"
],
[
1866513867,
3,
"push dword ptr [ebp + 0x10]"
],
[
1866513870,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866513873,
5,
"call 0x6f247c50"
],
[
1866513878,
7,
"mov dword ptr [ebx + edi*4 + 0xf8], eax"
],
[
1866513885,
1,
"pop edi"
],
[
1866513886,
1,
"pop esi"
],
[
1866513887,
1,
"pop ebx"
],
[
1866513888,
2,
"mov esp, ebp"
],
[
1866513890,
1,
"pop ebp"
],
[
1866513891,
3,
"ret 0xc"
]
],
"term": "ret 0xc",
"r624_join": true,
"out_calls": [
[
1866513473,
"0x6f247c30"
],
[
1866513503,
"0x6f3dcbd0"
],
[
1866513544,
"0x6f044150"
],
[
1866513586,
"0x6f3fb230"
],
[
1866513596,
"0x6f23db10"
],
[
1866513609,
"0x6f404910"
],
[
1866513619,
"0x6f23db50"
],
[
1866513629,
"0x6f24be80"
],
[
1866513639,
"0x6f672a90"
],
[
1866513646,
"0x6f3e4860"
],
[
1866513670,
"0x6f038ae0"
],
[
1866513692,
"0x6f46f440"
],
[
1866513707,
"0x6f3ee3c0"
],
[
1866513716,
"0x6f46f2d0"
],
[
1866513727,
"0x6f3ee3c0"
],
[
1866513742,
"0x6f46f180"
],
[
1866513754,
"0x6f206680"
],
[
1866513765,
"0x6f247c50"
],
[
1866513778,
"0x6f66e6e0"
],
[
1866513786,
"0x6f3db030"
],
[
1866513823,
"0x6f044150"
],
[
1866513862,
"0x6f206680"
],
[
1866513873,
"0x6f247c50"
]
],
"vt_calls": [
[
1866513564,
"call dword ptr [edx + 0x310]"
]
]
},
"0x6f40c050": {
"start": 1866514512,
"end": 1866514871,
"bytes": 359,
"insns": 128,
"boundary": "ret+cc(9)",
"sha": "db5ce924612e2702c0d421ac55ba9610ce34964aa2592e84bb56bf280d8b0e13",
"head8": "558bec6aff68988d",
"seq": [
[
1866514512,
1,
"push ebp"
],
[
1866514513,
2,
"mov ebp, esp"
],
[
1866514515,
2,
"push -1"
],
[
1866514517,
5,
"push 0x6f8e8d98"
],
[
1866514522,
6,
"mov eax, dword ptr fs:[0]"
],
[
1866514528,
1,
"push eax"
],
[
1866514529,
3,
"sub esp, 0x3c"
],
[
1866514532,
1,
"push ebx"
],
[
1866514533,
1,
"push esi"
],
[
1866514534,
1,
"push edi"
],
[
1866514535,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866514540,
2,
"xor eax, ebp"
],
[
1866514542,
1,
"push eax"
],
[
1866514543,
3,
"lea eax, [ebp - 0xc]"
],
[
1866514546,
6,
"mov dword ptr fs:[0], eax"
],
[
1866514552,
2,
"mov esi, ecx"
],
[
1866514554,
3,
"lea ecx, [ebp - 0x48]"
],
[
1866514557,
5,
"call 0x6f685640"
],
[
1866514562,
2,
"mov ecx, esi"
],
[
1866514564,
5,
"call 0x6f038ae0"
],
[
1866514569,
2,
"mov ecx, esi"
],
[
1866514571,
2,
"mov ebx, eax"
],
[
1866514573,
5,
"call 0x6f3fa2f0"
],
[
1866514578,
2,
"mov edi, eax"
],
[
1866514580,
2,
"cmp edi, ebx"
],
[
1866514582,
6,
"je 0x6f40c1a3"
],
[
1866514588,
1,
"push edi"
],
[
1866514589,
3,
"lea ecx, [ebp - 0x10]"
],
[
1866514592,
5,
"call 0x6f1b9690"
],
[
1866514597,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1866514600,
7,
"mov dword ptr [ebp - 4], 0"
],
[
1866514607,
2,
"test ecx, ecx"
],
[
1866514609,
2,
"je 0x6f40c0bd"
],
[
1866514611,
4,
"test byte ptr [ecx + 0x5c], 0x10"
],
[
1866514615,
6,
"jne 0x6f40c18c"
],
[
1866514621,
2,
"test edi, edi"
],
[
1866514623,
2,
"je 0x6f40c128"
],
[
1866514625,
3,
"lea eax, [ebp - 0x24]"
],
[
1866514628,
2,
"mov ecx, edi"
],
[
1866514630,
1,
"push eax"
],
[
1866514631,
2,
"mov eax, dword ptr [edi]"
],
[
1866514633,
6,
"call dword ptr [eax + 0xb8]"
],
[
1866514639,
2,
"mov ecx, eax"
],
[
1866514641,
5,
"call 0x6f03b720"
],
[
1866514646,
3,
"mov eax, dword ptr [ebp - 0x24]"
],
[
1866514649,
2,
"mov ecx, ebx"
],
[
1866514651,
3,
"mov dword ptr [ebp - 0x30], eax"
],
[
1866514654,
3,
"mov eax, dword ptr [ebp - 0x20]"
],
[
1866514657,
3,
"mov dword ptr [ebp - 0x2c], eax"
],
[
1866514660,
3,
"mov eax, dword ptr [ebp - 0x1c]"
],
[
1866514663,
2,
"push 4"
],
[
1866514665,
3,
"mov dword ptr [ebp - 0x28], eax"
],
[
1866514668,
3,
"lea eax, [ebp - 0x30]"
],
[
1866514671,
2,
"push 0"
],
[
1866514673,
1,
"push eax"
],
[
1866514674,
5,
"call 0x6f652620"
],
[
1866514679,
2,
"mov ecx, esi"
],
[
1866514681,
2,
"test eax, eax"
],
[
1866514683,
2,
"je 0x6f40c10b"
],
[
1866514685,
1,
"push edi"
],
[
1866514686,
3,
"push dword ptr [ebp + 8]"
],
[
1866514689,
5,
"call 0x6f40c260"
],
[
1866514694,
5,
"jmp 0x6f40c18c"
],
[
1866514699,
3,
"lea eax, [ebp - 0x48]"
],
[
1866514702,
1,
"push eax"
],
[
1866514703,
5,
"call 0x6f3f9ea0"
],
[
1866514708,
2,
"test eax, eax"
],
[
1866514710,
2,
"je 0x6f40c18c"
],
[
1866514712,
3,
"lea eax, [ebp - 0x48]"
],
[
1866514715,
2,
"mov ecx, esi"
],
[
1866514717,
1,
"push eax"
],
[
1866514718,
3,
"push dword ptr [ebp + 8]"
],
[
1866514721,
5,
"call 0x6f40c1c0"
],
[
1866514726,
2,
"jmp 0x6f40c18c"
],
[
1866514728,
3,
"lea eax, [ebp - 0x48]"
],
[
1866514731,
2,
"mov ecx, esi"
],
[
1866514733,
1,
"push eax"
],
[
1866514734,
5,
"call 0x6f3f9ea0"
],
[
1866514739,
2,
"mov ecx, esi"
],
[
1866514741,
2,
"test eax, eax"
],
[
1866514743,
2,
"je 0x6f40c170"
],
[
1866514745,
5,
"call 0x6f3dd0e0"
],
[
1866514750,
2,
"test eax, eax"
],
[
1866514752,
2,
"je 0x6f40c118"
],
[
1866514754,
3,
"lea ecx, [ebp - 0x48]"
],
[
1866514757,
5,
"call 0x6f697870"
],
[
1866514762,
2,
"mov ecx, esi"
],
[
1866514764,
2,
"test eax, eax"
],
[
1866514766,
2,
"je 0x6f40c15b"
],
[
1866514768,
1,
"push eax"
],
[
1866514769,
3,
"push dword ptr [ebp + 8]"
],
[
1866514772,
5,
"call 0x6f40c260"
],
[
1866514777,
2,
"jmp 0x6f40c18c"
],
[
1866514779,
3,
"mov eax, dword ptr [esi + 0x34]"
],
[
1866514782,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1866514785,
3,
"mov eax, dword ptr [esi + 0x2c]"
],
[
1866514788,
3,
"mov dword ptr [ebp - 0x18], eax"
],
[
1866514791,
3,
"lea eax, [ebp - 0x14]"
],
[
1866514794,
1,
"push eax"
],
[
1866514795,
3,
"lea eax, [ebp - 0x18]"
],
[
1866514798,
2,
"jmp 0x6f40c183"
],
[
1866514800,
3,
"mov eax, dword ptr [esi + 0x34]"
],
[
1866514803,
3,
"mov dword ptr [ebp - 0x18], eax"
],
[
1866514806,
3,
"mov eax, dword ptr [esi + 0x2c]"
],
[
1866514809,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1866514812,
3,
"lea eax, [ebp - 0x18]"
],
[
1866514815,
1,
"push eax"
],
[
1866514816,
3,
"lea eax, [ebp - 0x14]"
],
[
1866514819,
1,
"push eax"
],
[
1866514820,
3,
"push dword ptr [ebp + 8]"
],
[
1866514823,
5,
"call 0x6f40c220"
],
[
1866514828,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1866514831,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1866514838,
2,
"test ecx, ecx"
],
[
1866514840,
2,
"je 0x6f40c1a3"
],
[
1866514842,
3,
"dec dword ptr [ecx + 4]"
],
[
1866514845,
2,
"jne 0x6f40c1a3"
],
[
1866514847,
2,
"mov eax, dword ptr [ecx]"
],
[
1866514849,
2,
"call dword ptr [eax]"
],
[
1866514851,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1866514854,
7,
"mov dword ptr fs:[0], ecx"
],
[
1866514861,
1,
"pop ecx"
],
[
1866514862,
1,
"pop edi"
],
[
1866514863,
1,
"pop esi"
],
[
1866514864,
1,
"pop ebx"
],
[
1866514865,
2,
"mov esp, ebp"
],
[
1866514867,
1,
"pop ebp"
],
[
1866514868,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1866514557,
"0x6f685640"
],
[
1866514564,
"0x6f038ae0"
],
[
1866514573,
"0x6f3fa2f0"
],
[
1866514592,
"0x6f1b9690"
],
[
1866514641,
"0x6f03b720"
],
[
1866514674,
"0x6f652620"
],
[
1866514689,
"0x6f40c260"
],
[
1866514703,
"0x6f3f9ea0"
],
[
1866514721,
"0x6f40c1c0"
],
[
1866514734,
"0x6f3f9ea0"
],
[
1866514745,
"0x6f3dd0e0"
],
[
1866514757,
"0x6f697870"
],
[
1866514772,
"0x6f40c260"
],
[
1866514823,
"0x6f40c220"
]
],
"vt_calls": [
[
1866514633,
"call dword ptr [eax + 0xb8]"
],
[
1866514849,
"call dword ptr [eax]"
]
]
},
"0x6f40f550": {
"start": 1866528080,
"end": 1866528239,
"bytes": 159,
"insns": 64,
"boundary": "ret+cc(1)",
"sha": "ac8c7dc85cc4222296a562b605d095ea98df62af8c6ed819f393abd22b09619c",
"head8": "558bec518b413085",
"seq": [
[
1866528080,
1,
"push ebp"
],
[
1866528081,
2,
"mov ebp, esp"
],
[
1866528083,
1,
"push ecx"
],
[
1866528084,
3,
"mov eax, dword ptr [ecx + 0x30]"
],
[
1866528087,
2,
"test eax, eax"
],
[
1866528089,
2,
"jne 0x6f40f560"
],
[
1866528091,
5,
"call 0x6f038ae0"
],
[
1866528096,
2,
"mov edx, dword ptr [eax]"
],
[
1866528098,
2,
"mov ecx, eax"
],
[
1866528100,
1,
"push esi"
],
[
1866528101,
6,
"mov esi, dword ptr [0x6fbe4238]"
],
[
1866528107,
6,
"call dword ptr [edx + 0xec]"
],
[
1866528113,
1,
"push eax"
],
[
1866528114,
2,
"mov ecx, esi"
],
[
1866528116,
5,
"call 0x6f1c3330"
],
[
1866528121,
2,
"mov ecx, eax"
],
[
1866528123,
3,
"mov dword ptr [ebp - 4], ecx"
],
[
1866528126,
4,
"cmp byte ptr [ecx + 0x30], 0xc"
],
[
1866528130,
2,
"jb 0x6f40f58e"
],
[
1866528132,
3,
"or eax, 0xffffffff"
],
[
1866528135,
1,
"pop esi"
],
[
1866528136,
2,
"mov esp, ebp"
],
[
1866528138,
1,
"pop ebp"
],
[
1866528139,
3,
"ret 4"
],
[
1866528142,
6,
"mov eax, dword ptr [ecx + 0x2b0]"
],
[
1866528148,
1,
"push ebx"
],
[
1866528149,
1,
"push edi"
],
[
1866528150,
5,
"mov edi, 4"
],
[
1866528155,
2,
"cmp eax, edi"
],
[
1866528157,
3,
"cmovb edi, eax"
],
[
1866528160,
2,
"xor esi, esi"
],
[
1866528162,
2,
"test edi, edi"
],
[
1866528164,
2,
"je 0x6f40f5e3"
],
[
1866528166,
3,
"mov ebx, dword ptr [ebp + 8]"
],
[
1866528169,
7,
"lea esp, [esp]"
],
[
1866528176,
1,
"push esi"
],
[
1866528177,
5,
"call 0x6f247c30"
],
[
1866528182,
2,
"test eax, eax"
],
[
1866528184,
2,
"je 0x6f40f5bf"
],
[
1866528186,
3,
"cmp dword ptr [eax + 0x30], ebx"
],
[
1866528189,
2,
"je 0x6f40f5c9"
],
[
1866528191,
1,
"inc esi"
],
[
1866528192,
2,
"cmp esi, edi"
],
[
1866528194,
2,
"jae 0x6f40f5e3"
],
[
1866528196,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866528199,
2,
"jmp 0x6f40f5b0"
],
[
1866528201,
2,
"mov edx, eax"
],
[
1866528203,
3,
"lea ecx, [ebp + 8]"
],
[
1866528206,
5,
"call 0x6f40f5f0"
],
[
1866528211,
2,
"mov ecx, eax"
],
[
1866528213,
5,
"call 0x6f052f30"
],
[
1866528218,
1,
"pop edi"
],
[
1866528219,
1,
"pop ebx"
],
[
1866528220,
1,
"pop esi"
],
[
1866528221,
2,
"mov esp, ebp"
],
[
1866528223,
1,
"pop ebp"
],
[
1866528224,
3,
"ret 4"
],
[
1866528227,
1,
"pop edi"
],
[
1866528228,
1,
"pop ebx"
],
[
1866528229,
3,
"or eax, 0xffffffff"
],
[
1866528232,
1,
"pop esi"
],
[
1866528233,
2,
"mov esp, ebp"
],
[
1866528235,
1,
"pop ebp"
],
[
1866528236,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1866528091,
"0x6f038ae0"
],
[
1866528116,
"0x6f1c3330"
],
[
1866528177,
"0x6f247c30"
],
[
1866528206,
"0x6f40f5f0"
],
[
1866528213,
"0x6f052f30"
]
],
"vt_calls": [
[
1866528107,
"call dword ptr [edx + 0xec]"
]
]
},
"0x6f412f90": {
"start": 1866542992,
"end": 1866543373,
"bytes": 381,
"insns": 130,
"boundary": "ret+cc(3)",
"sha": "48384de73bd80dd5d9b730d2bfee16f6a5b0f28fe71727c066b1c52fd0face6d",
"head8": "558bec83ec10837d",
"seq": [
[
1866542992,
1,
"push ebp"
],
[
1866542993,
2,
"mov ebp, esp"
],
[
1866542995,
3,
"sub esp, 0x10"
],
[
1866542998,
4,
"cmp dword ptr [ebp + 8], 0"
],
[
1866543002,
1,
"push ebx"
],
[
1866543003,
2,
"mov ebx, ecx"
],
[
1866543005,
6,
"jne 0x6f413106"
],
[
1866543011,
3,
"mov eax, dword ptr [ebx + 0x34]"
],
[
1866543014,
1,
"push esi"
],
[
1866543015,
6,
"mov esi, dword ptr [0x6fbe4238]"
],
[
1866543021,
2,
"mov ecx, esi"
],
[
1866543023,
3,
"mov dword ptr [ebp - 0xc], eax"
],
[
1866543026,
1,
"push edi"
],
[
1866543027,
4,
"movzx eax, word ptr [esi + 0x28]"
],
[
1866543031,
1,
"push eax"
],
[
1866543032,
5,
"call 0x6f1c3330"
],
[
1866543037,
2,
"mov edi, eax"
],
[
1866543039,
4,
"movzx eax, word ptr [esi + 0x28]"
],
[
1866543043,
3,
"mov dword ptr [ebp + 8], eax"
],
[
1866543046,
3,
"mov eax, dword ptr [ebx + 0x30]"
],
[
1866543049,
3,
"mov dword ptr [ebp - 4], edi"
],
[
1866543052,
2,
"test eax, eax"
],
[
1866543054,
2,
"jne 0x6f412fd7"
],
[
1866543056,
2,
"mov ecx, ebx"
],
[
1866543058,
5,
"call 0x6f038ae0"
],
[
1866543063,
2,
"push 1"
],
[
1866543065,
2,
"push 1"
],
[
1866543067,
2,
"push 0"
],
[
1866543069,
2,
"push 0"
],
[
1866543071,
5,
"push 0x416e6575"
],
[
1866543076,
2,
"mov ecx, eax"
],
[
1866543078,
5,
"call 0x6f46f440"
],
[
1866543083,
2,
"mov esi, eax"
],
[
1866543085,
2,
"test esi, esi"
],
[
1866543087,
2,
"jne 0x6f413011"
],
[
1866543089,
3,
"mov eax, dword ptr [ebx + 0x30]"
],
[
1866543092,
2,
"test eax, eax"
],
[
1866543094,
2,
"jne 0x6f412fff"
],
[
1866543096,
2,
"mov ecx, ebx"
],
[
1866543098,
5,
"call 0x6f038ae0"
],
[
1866543103,
3,
"push dword ptr [ebp + 8]"
],
[
1866543106,
2,
"mov ecx, eax"
],
[
1866543108,
5,
"call 0x6f67c430"
],
[
1866543113,
2,
"test eax, eax"
],
[
1866543115,
6,
"je 0x6f413104"
],
[
1866543121,
2,
"mov eax, dword ptr [ebx]"
],
[
1866543123,
2,
"mov ecx, ebx"
],
[
1866543125,
6,
"call dword ptr [eax + 0x290]"
],
[
1866543131,
2,
"test eax, eax"
],
[
1866543133,
2,
"je 0x6f41303a"
],
[
1866543135,
2,
"test esi, esi"
],
[
1866543137,
2,
"je 0x6f413031"
],
[
1866543139,
3,
"push dword ptr [ebp + 8]"
],
[
1866543142,
2,
"mov ecx, esi"
],
[
1866543144,
5,
"call 0x6f3dce30"
],
[
1866543149,
2,
"test eax, eax"
],
[
1866543151,
2,
"je 0x6f41303a"
],
[
1866543153,
7,
"mov dword ptr [ebp + 8], 1"
],
[
1866543160,
2,
"jmp 0x6f413041"
],
[
1866543162,
7,
"mov dword ptr [ebp + 8], 0"
],
[
1866543169,
6,
"mov eax, dword ptr [edi + 0x2b0]"
],
[
1866543175,
5,
"mov ecx, 4"
],
[
1866543180,
2,
"cmp eax, ecx"
],
[
1866543182,
3,
"cmovb ecx, eax"
],
[
1866543185,
2,
"xor esi, esi"
],
[
1866543187,
3,
"mov dword ptr [ebp - 0x10], ecx"
],
[
1866543190,
2,
"test ecx, ecx"
],
[
1866543192,
6,
"je 0x6f413104"
],
[
1866543198,
2,
"mov edi, edi"
],
[
1866543200,
1,
"push esi"
],
[
1866543201,
2,
"mov ecx, edi"
],
[
1866543203,
5,
"call 0x6f247c30"
],
[
1866543208,
2,
"mov edi, eax"
],
[
1866543210,
2,
"test edi, edi"
],
[
1866543212,
6,
"je 0x6f4130f7"
],
[
1866543218,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1866543221,
2,
"mov ecx, edi"
],
[
1866543223,
2,
"push 1"
],
[
1866543225,
2,
"push 1"
],
[
1866543227,
2,
"push 0"
],
[
1866543229,
2,
"push 1"
],
[
1866543231,
5,
"push 0x416d6f72"
],
[
1866543236,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1866543239,
5,
"call 0x6f46f440"
],
[
1866543244,
2,
"test eax, eax"
],
[
1866543246,
2,
"je 0x6f413098"
],
[
1866543248,
6,
"mov eax, dword ptr [eax + 0x18c]"
],
[
1866543254,
2,
"jmp 0x6f41309b"
],
[
1866543256,
3,
"mov eax, dword ptr [ebp - 8]"
],
[
1866543259,
2,
"xor edx, edx"
],
[
1866543261,
2,
"mov ecx, eax"
],
[
1866543263,
5,
"call 0x6f323260"
],
[
1866543268,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1866543271,
6,
"lea edx, [esi + 0xd01ee]"
],
[
1866543277,
1,
"push eax"
],
[
1866543278,
5,
"call 0x6f3588a0"
],
[
1866543283,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866543286,
1,
"push esi"
],
[
1866543287,
5,
"call 0x6f23e5e0"
],
[
1866543292,
4,
"cmp dword ptr [ebp + 8], 0"
],
[
1866543296,
2,
"je 0x6f4130cd"
],
[
1866543298,
2,
"test eax, eax"
],
[
1866543300,
2,
"je 0x6f4130cd"
],
[
1866543302,
5,
"mov ecx, 1"
],
[
1866543307,
2,
"jmp 0x6f4130cf"
],
[
1866543309,
2,
"xor ecx, ecx"
],
[
1866543311,
2,
"mov eax, dword ptr [ebx]"
],
[
1866543313,
2,
"push -1"
],
[
1866543315,
2,
"push 0"
],
[
1866543317,
1,
"push edi"
],
[
1866543318,
2,
"push 0"
],
[
1866543320,
2,
"push 0"
],
[
1866543322,
1,
"push ecx"
],
[
1866543323,
2,
"push 0"
],
[
1866543325,
6,
"push dword ptr [0x6fa4a5d8]"
],
[
1866543331,
6,
"lea ecx, [esi + 0xd01ee]"
],
[
1866543337,
5,
"push 0x100200"
],
[
1866543342,
1,
"push ecx"
],
[
1866543343,
2,
"mov ecx, ebx"
],
[
1866543345,
6,
"call dword ptr [eax + 0x294]"
],
[
1866543351,
3,
"mov edi, dword ptr [ebp - 4]"
],
[
1866543354,
1,
"inc esi"
],
[
1866543355,
3,
"cmp esi, dword ptr [ebp - 0x10]"
],
[
1866543358,
6,
"jb 0x6f413060"
],
[
1866543364,
1,
"pop edi"
],
[
1866543365,
1,
"pop esi"
],
[
1866543366,
1,
"pop ebx"
],
[
1866543367,
2,
"mov esp, ebp"
],
[
1866543369,
1,
"pop ebp"
],
[
1866543370,
3,
"ret 8"
]
],
"term": "ret 8",
"r624_join": true,
"out_calls": [
[
1866543032,
"0x6f1c3330"
],
[
1866543058,
"0x6f038ae0"
],
[
1866543078,
"0x6f46f440"
],
[
1866543098,
"0x6f038ae0"
],
[
1866543108,
"0x6f67c430"
],
[
1866543144,
"0x6f3dce30"
],
[
1866543203,
"0x6f247c30"
],
[
1866543239,
"0x6f46f440"
],
[
1866543263,
"0x6f323260"
],
[
1866543278,
"0x6f3588a0"
],
[
1866543287,
"0x6f23e5e0"
]
],
"vt_calls": [
[
1866543125,
"call dword ptr [eax + 0x290]"
],
[
1866543345,
"call dword ptr [eax + 0x294]"
]
]
},
"0x6f413760": {
"start": 1866544992,
"end": 1866545427,
"bytes": 435,
"insns": 145,
"boundary": "ret+cc(12)",
"sha": "29e5de40346b65a3346ee4c93a0c649867bea67e1a9bb02e27428391515688f8",
"head8": "558bec83ec0c5657",
"seq": [
[
1866544992,
1,
"push ebp"
],
[
1866544993,
2,
"mov ebp, esp"
],
[
1866544995,
3,
"sub esp, 0xc"
],
[
1866544998,
1,
"push esi"
],
[
1866544999,
1,
"push edi"
],
[
1866545000,
3,
"push dword ptr [ebp + 0xc]"
],
[
1866545003,
3,
"mov edi, dword ptr [ebp + 8]"
],
[
1866545006,
2,
"mov esi, ecx"
],
[
1866545008,
1,
"push edi"
],
[
1866545009,
5,
"call 0x6f413110"
],
[
1866545014,
2,
"test edi, edi"
],
[
1866545016,
6,
"jne 0x6f41390b"
],
[
1866545022,
3,
"mov eax, dword ptr [esi + 0x30]"
],
[
1866545025,
1,
"push ebx"
],
[
1866545026,
6,
"mov ebx, dword ptr [0x6fbe4238]"
],
[
1866545032,
2,
"test eax, eax"
],
[
1866545034,
2,
"jne 0x6f413793"
],
[
1866545036,
2,
"mov ecx, esi"
],
[
1866545038,
5,
"call 0x6f038ae0"
],
[
1866545043,
2,
"mov ecx, eax"
],
[
1866545045,
5,
"call 0x6f668890"
],
[
1866545050,
4,
"movzx edx, word ptr [ebx + 0x28]"
],
[
1866545054,
2,
"mov ecx, ebx"
],
[
1866545056,
1,
"push edx"
],
[
1866545057,
3,
"mov dword ptr [ebp + 8], eax"
],
[
1866545060,
4,
"movzx edi, byte ptr [eax + 0x30]"
],
[
1866545064,
1,
"push edi"
],
[
1866545065,
5,
"call 0x6f1cce70"
],
[
1866545070,
2,
"test eax, eax"
],
[
1866545072,
6,
"je 0x6f41390a"
],
[
1866545078,
3,
"mov eax, dword ptr [esi + 0x34]"
],
[
1866545081,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1866545084,
3,
"mov eax, dword ptr [esi + 0x30]"
],
[
1866545087,
2,
"test eax, eax"
],
[
1866545089,
2,
"jne 0x6f4137ca"
],
[
1866545091,
2,
"mov ecx, esi"
],
[
1866545093,
5,
"call 0x6f038ae0"
],
[
1866545098,
3,
"mov edi, dword ptr [eax + 0x30]"
],
[
1866545101,
2,
"xor edx, edx"
],
[
1866545103,
2,
"mov ecx, edi"
],
[
1866545105,
3,
"mov dword ptr [ebp - 4], edi"
],
[
1866545108,
5,
"call 0x6f325fc0"
],
[
1866545113,
2,
"xor edx, edx"
],
[
1866545115,
2,
"mov ecx, edi"
],
[
1866545117,
2,
"mov ebx, eax"
],
[
1866545119,
5,
"call 0x6f3267d0"
],
[
1866545124,
2,
"mov edi, dword ptr [esi]"
],
[
1866545126,
2,
"mov ecx, esi"
],
[
1866545128,
2,
"push 1"
],
[
1866545130,
3,
"mov dword ptr [ebp + 0xc], eax"
],
[
1866545133,
6,
"call dword ptr [edi + 0x32c]"
],
[
1866545139,
1,
"push eax"
],
[
1866545140,
1,
"push ebx"
],
[
1866545141,
2,
"mov ecx, esi"
],
[
1866545143,
6,
"call dword ptr [edi + 0x340]"
],
[
1866545149,
2,
"mov edi, dword ptr [esi]"
],
[
1866545151,
2,
"mov ecx, esi"
],
[
1866545153,
2,
"push 1"
],
[
1866545155,
6,
"call dword ptr [edi + 0x330]"
],
[
1866545161,
1,
"push eax"
],
[
1866545162,
3,
"push dword ptr [ebp + 0xc]"
],
[
1866545165,
2,
"mov ecx, esi"
],
[
1866545167,
6,
"call dword ptr [edi + 0x344]"
],
[
1866545173,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866545176,
5,
"call 0x6f3dd030"
],
[
1866545181,
2,
"test eax, eax"
],
[
1866545183,
6,
"je 0x6f41390a"
],
[
1866545189,
2,
"mov eax, dword ptr [esi]"
],
[
1866545191,
2,
"mov ecx, esi"
],
[
1866545193,
6,
"call dword ptr [eax + 0x290]"
],
[
1866545199,
3,
"mov dword ptr [ebp - 0xc], eax"
],
[
1866545202,
2,
"xor edi, edi"
],
[
1866545204,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1866545207,
6,
"cmp dword ptr [eax + 0x2b0], edi"
],
[
1866545213,
6,
"jbe 0x6f41390a"
],
[
1866545219,
1,
"push edi"
],
[
1866545220,
2,
"mov ecx, eax"
],
[
1866545222,
5,
"call 0x6f247c30"
],
[
1866545227,
2,
"mov ebx, eax"
],
[
1866545229,
2,
"test ebx, ebx"
],
[
1866545231,
6,
"je 0x6f4138fa"
],
[
1866545237,
3,
"mov ecx, dword ptr [ebx + 0x30]"
],
[
1866545240,
2,
"push 1"
],
[
1866545242,
2,
"push 1"
],
[
1866545244,
2,
"push 0"
],
[
1866545246,
2,
"push 1"
],
[
1866545248,
3,
"mov dword ptr [ebp + 0xc], ecx"
],
[
1866545251,
2,
"mov ecx, ebx"
],
[
1866545253,
5,
"push 0x416d6f72"
],
[
1866545258,
5,
"call 0x6f46f440"
],
[
1866545263,
2,
"test eax, eax"
],
[
1866545265,
2,
"je 0x6f41387e"
],
[
1866545267,
6,
"mov eax, dword ptr [eax + 0x18c]"
],
[
1866545273,
3,
"mov dword ptr [ebp + 0xc], eax"
],
[
1866545276,
2,
"jmp 0x6f413881"
],
[
1866545278,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1866545281,
3,
"push dword ptr [ebp - 4]"
],
[
1866545284,
2,
"mov ecx, esi"
],
[
1866545286,
1,
"push eax"
],
[
1866545287,
5,
"call 0x6f3dd040"
],
[
1866545292,
2,
"test eax, eax"
],
[
1866545294,
2,
"je 0x6f4138fa"
],
[
1866545296,
3,
"mov ecx, dword ptr [ebp + 0xc]"
],
[
1866545299,
2,
"xor edx, edx"
],
[
1866545301,
5,
"call 0x6f323260"
],
[
1866545306,
3,
"mov ecx, dword ptr [ebp - 8]"
],
[
1866545309,
6,
"lea edx, [edi + 0xd003b]"
],
[
1866545315,
1,
"push eax"
],
[
1866545316,
5,
"call 0x6f3588a0"
],
[
1866545321,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866545324,
1,
"push edi"
],
[
1866545325,
5,
"call 0x6f23e5e0"
],
[
1866545330,
4,
"cmp dword ptr [ebp - 0xc], 0"
],
[
1866545334,
2,
"je 0x6f4138c3"
],
[
1866545336,
7,
"mov dword ptr [ebp + 0xc], 1"
],
[
1866545343,
2,
"test eax, eax"
],
[
1866545345,
2,
"jne 0x6f4138ca"
],
[
1866545347,
7,
"mov dword ptr [ebp + 0xc], 0"
],
[
1866545354,
2,
"mov eax, dword ptr [esi]"
],
[
1866545356,
2,
"mov ecx, esi"
],
[
1866545358,
6,
"call dword ptr [eax + 0x334]"
],
[
1866545364,
2,
"mov edx, dword ptr [esi]"
],
[
1866545366,
2,
"mov ecx, esi"
],
[
1866545368,
2,
"push -1"
],
[
1866545370,
2,
"push 0"
],
[
1866545372,
1,
"push ebx"
],
[
1866545373,
2,
"push 0"
],
[
1866545375,
2,
"push 0"
],
[
1866545377,
3,
"push dword ptr [ebp + 0xc]"
],
[
1866545380,
2,
"push 0"
],
[
1866545382,
6,
"push dword ptr [0x6fa4a5d8]"
],
[
1866545388,
1,
"push eax"
],
[
1866545389,
6,
"lea eax, [edi + 0xd003b]"
],
[
1866545395,
1,
"push eax"
],
[
1866545396,
6,
"call dword ptr [edx + 0x294]"
],
[
1866545402,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1866545405,
1,
"inc edi"
],
[
1866545406,
6,
"cmp edi, dword ptr [eax + 0x2b0]"
],
[
1866545412,
6,
"jb 0x6f413843"
],
[
1866545418,
1,
"pop ebx"
],
[
1866545419,
1,
"pop edi"
],
[
1866545420,
1,
"pop esi"
],
[
1866545421,
2,
"mov esp, ebp"
],
[
1866545423,
1,
"pop ebp"
],
[
1866545424,
3,
"ret 8"
]
],
"term": "ret 8",
"r624_join": true,
"out_calls": [
[
1866545009,
"0x6f413110"
],
[
1866545038,
"0x6f038ae0"
],
[
1866545045,
"0x6f668890"
],
[
1866545065,
"0x6f1cce70"
],
[
1866545093,
"0x6f038ae0"
],
[
1866545108,
"0x6f325fc0"
],
[
1866545119,
"0x6f3267d0"
],
[
1866545176,
"0x6f3dd030"
],
[
1866545222,
"0x6f247c30"
],
[
1866545258,
"0x6f46f440"
],
[
1866545287,
"0x6f3dd040"
],
[
1866545301,
"0x6f323260"
],
[
1866545316,
"0x6f3588a0"
],
[
1866545325,
"0x6f23e5e0"
]
],
"vt_calls": [
[
1866545133,
"call dword ptr [edi + 0x32c]"
],
[
1866545143,
"call dword ptr [edi + 0x340]"
],
[
1866545155,
"call dword ptr [edi + 0x330]"
],
[
1866545167,
"call dword ptr [edi + 0x344]"
],
[
1866545193,
"call dword ptr [eax + 0x290]"
],
[
1866545358,
"call dword ptr [eax + 0x334]"
],
[
1866545396,
"call dword ptr [edx + 0x294]"
]
]
},
"0x6f413af0": {
"start": 1866545904,
"end": 1866546207,
"bytes": 303,
"insns": 102,
"boundary": "ret+cc(1)",
"sha": "28bf16cf96b3f25da6ee1a48d7777068ae0652a71df489ffec2cc829c713cfac",
"head8": "558bec83ec085356",
"seq": [
[
1866545904,
1,
"push ebp"
],
[
1866545905,
2,
"mov ebp, esp"
],
[
1866545907,
3,
"sub esp, 8"
],
[
1866545910,
1,
"push ebx"
],
[
1866545911,
1,
"push esi"
],
[
1866545912,
3,
"push dword ptr [ebp + 0xc]"
],
[
1866545915,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1866545918,
2,
"mov ebx, ecx"
],
[
1866545920,
1,
"push esi"
],
[
1866545921,
3,
"mov dword ptr [ebp - 8], ebx"
],
[
1866545924,
5,
"call 0x6f413110"
],
[
1866545929,
2,
"test esi, esi"
],
[
1866545931,
6,
"jne 0x6f413c17"
],
[
1866545937,
2,
"mov eax, dword ptr [ebx]"
],
[
1866545939,
2,
"mov ecx, ebx"
],
[
1866545941,
1,
"push edi"
],
[
1866545942,
6,
"call dword ptr [eax + 0x290]"
],
[
1866545948,
6,
"mov edi, dword ptr [0x6fbe4238]"
],
[
1866545954,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866545957,
3,
"mov eax, dword ptr [ebx + 0x34]"
],
[
1866545960,
3,
"mov dword ptr [ebp + 8], eax"
],
[
1866545963,
3,
"mov eax, dword ptr [ebx + 0x30]"
],
[
1866545966,
2,
"test eax, eax"
],
[
1866545968,
2,
"jne 0x6f413b39"
],
[
1866545970,
2,
"mov ecx, ebx"
],
[
1866545972,
5,
"call 0x6f038ae0"
],
[
1866545977,
2,
"mov ecx, eax"
],
[
1866545979,
5,
"call 0x6f668890"
],
[
1866545984,
4,
"movzx edx, word ptr [edi + 0x28]"
],
[
1866545988,
2,
"mov ebx, eax"
],
[
1866545990,
1,
"push edx"
],
[
1866545991,
2,
"mov ecx, edi"
],
[
1866545993,
4,
"movzx esi, byte ptr [ebx + 0x30]"
],
[
1866545997,
1,
"push esi"
],
[
1866545998,
5,
"call 0x6f1cce70"
],
[
1866546003,
2,
"test eax, eax"
],
[
1866546005,
6,
"je 0x6f413c16"
],
[
1866546011,
2,
"xor esi, esi"
],
[
1866546013,
6,
"cmp dword ptr [ebx + 0x2b0], esi"
],
[
1866546019,
6,
"jbe 0x6f413c16"
],
[
1866546025,
7,
"lea esp, [esp]"
],
[
1866546032,
1,
"push esi"
],
[
1866546033,
2,
"mov ecx, ebx"
],
[
1866546035,
5,
"call 0x6f247c30"
],
[
1866546040,
2,
"mov edi, eax"
],
[
1866546042,
2,
"test edi, edi"
],
[
1866546044,
6,
"je 0x6f413c09"
],
[
1866546050,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1866546053,
2,
"mov ecx, edi"
],
[
1866546055,
2,
"push 1"
],
[
1866546057,
2,
"push 1"
],
[
1866546059,
2,
"push 0"
],
[
1866546061,
2,
"push 1"
],
[
1866546063,
5,
"push 0x416d6f72"
],
[
1866546068,
3,
"mov dword ptr [ebp + 0xc], eax"
],
[
1866546071,
5,
"call 0x6f46f440"
],
[
1866546076,
2,
"test eax, eax"
],
[
1866546078,
2,
"je 0x6f413ba8"
],
[
1866546080,
6,
"mov eax, dword ptr [eax + 0x18c]"
],
[
1866546086,
2,
"jmp 0x6f413bab"
],
[
1866546088,
3,
"mov eax, dword ptr [ebp + 0xc]"
],
[
1866546091,
2,
"xor edx, edx"
],
[
1866546093,
2,
"mov ecx, eax"
],
[
1866546095,
5,
"call 0x6f323260"
],
[
1866546100,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866546103,
6,
"lea edx, [esi + 0xd003b]"
],
[
1866546109,
1,
"push eax"
],
[
1866546110,
5,
"call 0x6f3588a0"
],
[
1866546115,
1,
"push esi"
],
[
1866546116,
2,
"mov ecx, ebx"
],
[
1866546118,
5,
"call 0x6f23e5e0"
],
[
1866546123,
4,
"cmp dword ptr [ebp - 4], 0"
],
[
1866546127,
2,
"je 0x6f413bdc"
],
[
1866546129,
2,
"test eax, eax"
],
[
1866546131,
2,
"je 0x6f413bdc"
],
[
1866546133,
5,
"mov ecx, 1"
],
[
1866546138,
2,
"jmp 0x6f413bde"
],
[
1866546140,
2,
"xor ecx, ecx"
],
[
1866546142,
3,
"mov edx, dword ptr [ebp - 8]"
],
[
1866546145,
2,
"push -1"
],
[
1866546147,
2,
"push 0"
],
[
1866546149,
1,
"push edi"
],
[
1866546150,
2,
"mov eax, dword ptr [edx]"
],
[
1866546152,
2,
"push 0"
],
[
1866546154,
2,
"push 0"
],
[
1866546156,
1,
"push ecx"
],
[
1866546157,
2,
"push 0"
],
[
1866546159,
6,
"push dword ptr [0x6fa4a5d8]"
],
[
1866546165,
6,
"lea ecx, [esi + 0xd003b]"
],
[
1866546171,
5,
"push 0x100200"
],
[
1866546176,
1,
"push ecx"
],
[
1866546177,
2,
"mov ecx, edx"
],
[
1866546179,
6,
"call dword ptr [eax + 0x294]"
],
[
1866546185,
1,
"inc esi"
],
[
1866546186,
6,
"cmp esi, dword ptr [ebx + 0x2b0]"
],
[
1866546192,
6,
"jb 0x6f413b70"
],
[
1866546198,
1,
"pop edi"
],
[
1866546199,
1,
"pop esi"
],
[
1866546200,
1,
"pop ebx"
],
[
1866546201,
2,
"mov esp, ebp"
],
[
1866546203,
1,
"pop ebp"
],
[
1866546204,
3,
"ret 8"
]
],
"term": "ret 8",
"r624_join": true,
"out_calls": [
[
1866545924,
"0x6f413110"
],
[
1866545972,
"0x6f038ae0"
],
[
1866545979,
"0x6f668890"
],
[
1866545998,
"0x6f1cce70"
],
[
1866546035,
"0x6f247c30"
],
[
1866546071,
"0x6f46f440"
],
[
1866546095,
"0x6f323260"
],
[
1866546110,
"0x6f3588a0"
],
[
1866546118,
"0x6f23e5e0"
]
],
"vt_calls": [
[
1866545942,
"call dword ptr [eax + 0x290]"
],
[
1866546179,
"call dword ptr [eax + 0x294]"
]
]
},
"0x6f413d30": {
"start": 1866546480,
"end": 1866546694,
"bytes": 214,
"insns": 78,
"boundary": "ret+cc(10)",
"sha": "20242bf529b7e873783e6f3d34d2d903e7b3b051c32ada4898ef0992cb787a16",
"head8": "558bec51837d0800",
"seq": [
[
1866546480,
1,
"push ebp"
],
[
1866546481,
2,
"mov ebp, esp"
],
[
1866546483,
1,
"push ecx"
],
[
1866546484,
4,
"cmp dword ptr [ebp + 8], 0"
],
[
1866546488,
1,
"push edi"
],
[
1866546489,
2,
"mov edi, ecx"
],
[
1866546491,
6,
"jne 0x6f413dff"
],
[
1866546497,
3,
"mov eax, dword ptr [edi + 0x34]"
],
[
1866546500,
1,
"push esi"
],
[
1866546501,
6,
"mov esi, dword ptr [0x6fbe4238]"
],
[
1866546507,
2,
"mov ecx, esi"
],
[
1866546509,
3,
"mov dword ptr [ebp + 8], eax"
],
[
1866546512,
4,
"movzx eax, word ptr [esi + 0x28]"
],
[
1866546516,
1,
"push eax"
],
[
1866546517,
5,
"call 0x6f1c3330"
],
[
1866546522,
4,
"movzx esi, word ptr [esi + 0x28]"
],
[
1866546526,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866546529,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1866546532,
2,
"test eax, eax"
],
[
1866546534,
2,
"jne 0x6f413d6f"
],
[
1866546536,
2,
"mov ecx, edi"
],
[
1866546538,
5,
"call 0x6f038ae0"
],
[
1866546543,
2,
"push 1"
],
[
1866546545,
2,
"push 1"
],
[
1866546547,
2,
"push 0"
],
[
1866546549,
2,
"push 0"
],
[
1866546551,
5,
"push 0x416e6575"
],
[
1866546556,
2,
"mov ecx, eax"
],
[
1866546558,
5,
"call 0x6f46f440"
],
[
1866546563,
2,
"test eax, eax"
],
[
1866546565,
2,
"jne 0x6f413d9f"
],
[
1866546567,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1866546570,
2,
"test eax, eax"
],
[
1866546572,
2,
"jne 0x6f413d95"
],
[
1866546574,
2,
"mov ecx, edi"
],
[
1866546576,
5,
"call 0x6f038ae0"
],
[
1866546581,
1,
"push esi"
],
[
1866546582,
2,
"mov ecx, eax"
],
[
1866546584,
5,
"call 0x6f67c430"
],
[
1866546589,
2,
"jmp 0x6f413da7"
],
[
1866546591,
1,
"push esi"
],
[
1866546592,
2,
"mov ecx, eax"
],
[
1866546594,
5,
"call 0x6f3dce30"
],
[
1866546599,
2,
"test eax, eax"
],
[
1866546601,
2,
"je 0x6f413dfe"
],
[
1866546603,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866546606,
1,
"push ebx"
],
[
1866546607,
5,
"mov ebx, 4"
],
[
1866546612,
6,
"mov eax, dword ptr [ecx + 0x2b0]"
],
[
1866546618,
2,
"cmp eax, ebx"
],
[
1866546620,
3,
"cmovb ebx, eax"
],
[
1866546623,
2,
"xor esi, esi"
],
[
1866546625,
2,
"test ebx, ebx"
],
[
1866546627,
2,
"je 0x6f413dfd"
],
[
1866546629,
1,
"push esi"
],
[
1866546630,
5,
"call 0x6f247c30"
],
[
1866546635,
2,
"test eax, eax"
],
[
1866546637,
2,
"je 0x6f413df5"
],
[
1866546639,
2,
"mov ecx, eax"
],
[
1866546641,
5,
"call 0x6f667a20"
],
[
1866546646,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866546649,
6,
"lea edx, [esi + 0xd01ee]"
],
[
1866546655,
1,
"push eax"
],
[
1866546656,
5,
"call 0x6f359c00"
],
[
1866546661,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866546664,
6,
"lea edx, [esi + 0xd01ee]"
],
[
1866546670,
2,
"push 1"
],
[
1866546672,
5,
"call 0x6f359c30"
],
[
1866546677,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866546680,
1,
"inc esi"
],
[
1866546681,
2,
"cmp esi, ebx"
],
[
1866546683,
2,
"jb 0x6f413dc5"
],
[
1866546685,
1,
"pop ebx"
],
[
1866546686,
1,
"pop esi"
],
[
1866546687,
1,
"pop edi"
],
[
1866546688,
2,
"mov esp, ebp"
],
[
1866546690,
1,
"pop ebp"
],
[
1866546691,
3,
"ret 8"
]
],
"term": "ret 8",
"r624_join": true,
"out_calls": [
[
1866546517,
"0x6f1c3330"
],
[
1866546538,
"0x6f038ae0"
],
[
1866546558,
"0x6f46f440"
],
[
1866546576,
"0x6f038ae0"
],
[
1866546584,
"0x6f67c430"
],
[
1866546594,
"0x6f3dce30"
],
[
1866546630,
"0x6f247c30"
],
[
1866546641,
"0x6f667a20"
],
[
1866546656,
"0x6f359c00"
],
[
1866546672,
"0x6f359c30"
]
],
"vt_calls": []
},
"0x6f413e80": {
"start": 1866546816,
"end": 1866546998,
"bytes": 182,
"insns": 65,
"boundary": "ret+cc(10)",
"sha": "1f0d5d7ca325ca5b3e375306b023c9b34affa1c3ce3c64eeb7ffb259c8f9a43f",
"head8": "558bec51837d0800",
"seq": [
[
1866546816,
1,
"push ebp"
],
[
1866546817,
2,
"mov ebp, esp"
],
[
1866546819,
1,
"push ecx"
],
[
1866546820,
4,
"cmp dword ptr [ebp + 8], 0"
],
[
1866546824,
1,
"push edi"
],
[
1866546825,
2,
"mov edi, ecx"
],
[
1866546827,
6,
"jne 0x6f413f2f"
],
[
1866546833,
3,
"mov eax, dword ptr [edi + 0x34]"
],
[
1866546836,
3,
"mov dword ptr [ebp + 8], eax"
],
[
1866546839,
5,
"mov eax, dword ptr [0x6fbe4238]"
],
[
1866546844,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866546847,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1866546850,
2,
"test eax, eax"
],
[
1866546852,
2,
"jne 0x6f413eab"
],
[
1866546854,
5,
"call 0x6f038ae0"
],
[
1866546859,
1,
"push ebx"
],
[
1866546860,
1,
"push esi"
],
[
1866546861,
2,
"mov ecx, eax"
],
[
1866546863,
5,
"call 0x6f668890"
],
[
1866546868,
2,
"mov ebx, eax"
],
[
1866546870,
3,
"mov eax, dword ptr [ebp - 4]"
],
[
1866546873,
2,
"mov ecx, eax"
],
[
1866546875,
4,
"movzx edx, word ptr [eax + 0x28]"
],
[
1866546879,
4,
"movzx esi, byte ptr [ebx + 0x30]"
],
[
1866546883,
1,
"push edx"
],
[
1866546884,
1,
"push esi"
],
[
1866546885,
5,
"call 0x6f1cce70"
],
[
1866546890,
2,
"test eax, eax"
],
[
1866546892,
2,
"je 0x6f413f2d"
],
[
1866546894,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1866546897,
2,
"test eax, eax"
],
[
1866546899,
2,
"jne 0x6f413edc"
],
[
1866546901,
2,
"mov ecx, edi"
],
[
1866546903,
5,
"call 0x6f038ae0"
],
[
1866546908,
3,
"mov ecx, dword ptr [eax + 0x30]"
],
[
1866546911,
5,
"call 0x6f3dd030"
],
[
1866546916,
2,
"test eax, eax"
],
[
1866546918,
2,
"je 0x6f413f2d"
],
[
1866546920,
2,
"xor esi, esi"
],
[
1866546922,
6,
"cmp dword ptr [ebx + 0x2b0], esi"
],
[
1866546928,
2,
"jbe 0x6f413f2d"
],
[
1866546930,
1,
"push esi"
],
[
1866546931,
2,
"mov ecx, ebx"
],
[
1866546933,
5,
"call 0x6f247c30"
],
[
1866546938,
2,
"test eax, eax"
],
[
1866546940,
2,
"je 0x6f413f24"
],
[
1866546942,
2,
"mov ecx, eax"
],
[
1866546944,
5,
"call 0x6f667a20"
],
[
1866546949,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866546952,
6,
"lea edx, [esi + 0xd003b]"
],
[
1866546958,
1,
"push eax"
],
[
1866546959,
5,
"call 0x6f359c00"
],
[
1866546964,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866546967,
6,
"lea edx, [esi + 0xd003b]"
],
[
1866546973,
2,
"push 1"
],
[
1866546975,
5,
"call 0x6f359c30"
],
[
1866546980,
1,
"inc esi"
],
[
1866546981,
6,
"cmp esi, dword ptr [ebx + 0x2b0]"
],
[
1866546987,
2,
"jb 0x6f413ef2"
],
[
1866546989,
1,
"pop esi"
],
[
1866546990,
1,
"pop ebx"
],
[
1866546991,
1,
"pop edi"
],
[
1866546992,
2,
"mov esp, ebp"
],
[
1866546994,
1,
"pop ebp"
],
[
1866546995,
3,
"ret 8"
]
],
"term": "ret 8",
"r624_join": true,
"out_calls": [
[
1866546854,
"0x6f038ae0"
],
[
1866546863,
"0x6f668890"
],
[
1866546885,
"0x6f1cce70"
],
[
1866546903,
"0x6f038ae0"
],
[
1866546911,
"0x6f3dd030"
],
[
1866546933,
"0x6f247c30"
],
[
1866546944,
"0x6f667a20"
],
[
1866546959,
"0x6f359c00"
],
[
1866546975,
"0x6f359c30"
]
],
"vt_calls": []
},
"0x6f413f40": {
"start": 1866547008,
"end": 1866547154,
"bytes": 146,
"insns": 51,
"boundary": "ret+cc(12)",
"sha": "e9acccbd2dafacfb81e84d4026a0bcaec0309cb83b66c3253b41d89837eed030",
"head8": "558bec837d08000f",
"seq": [
[
1866547008,
1,
"push ebp"
],
[
1866547009,
2,
"mov ebp, esp"
],
[
1866547011,
4,
"cmp dword ptr [ebp + 8], 0"
],
[
1866547015,
6,
"jne 0x6f413fce"
],
[
1866547021,
3,
"mov eax, dword ptr [ecx + 0x34]"
],
[
1866547024,
3,
"mov dword ptr [ebp + 8], eax"
],
[
1866547027,
3,
"mov eax, dword ptr [ecx + 0x30]"
],
[
1866547030,
1,
"push edi"
],
[
1866547031,
6,
"mov edi, dword ptr [0x6fbe4238]"
],
[
1866547037,
2,
"test eax, eax"
],
[
1866547039,
2,
"jne 0x6f413f66"
],
[
1866547041,
5,
"call 0x6f038ae0"
],
[
1866547046,
1,
"push ebx"
],
[
1866547047,
1,
"push esi"
],
[
1866547048,
2,
"mov ecx, eax"
],
[
1866547050,
5,
"call 0x6f668890"
],
[
1866547055,
4,
"movzx edx, word ptr [edi + 0x28]"
],
[
1866547059,
2,
"mov ebx, eax"
],
[
1866547061,
1,
"push edx"
],
[
1866547062,
2,
"mov ecx, edi"
],
[
1866547064,
4,
"movzx esi, byte ptr [ebx + 0x30]"
],
[
1866547068,
1,
"push esi"
],
[
1866547069,
5,
"call 0x6f1cce70"
],
[
1866547074,
2,
"test eax, eax"
],
[
1866547076,
2,
"je 0x6f413fcb"
],
[
1866547078,
2,
"xor esi, esi"
],
[
1866547080,
6,
"cmp dword ptr [ebx + 0x2b0], esi"
],
[
1866547086,
2,
"jbe 0x6f413fcb"
],
[
1866547088,
1,
"push esi"
],
[
1866547089,
2,
"mov ecx, ebx"
],
[
1866547091,
5,
"call 0x6f247c30"
],
[
1866547096,
2,
"test eax, eax"
],
[
1866547098,
2,
"je 0x6f413fc2"
],
[
1866547100,
2,
"mov ecx, eax"
],
[
1866547102,
5,
"call 0x6f667a20"
],
[
1866547107,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866547110,
6,
"lea edx, [esi + 0xd003b]"
],
[
1866547116,
1,
"push eax"
],
[
1866547117,
5,
"call 0x6f359c00"
],
[
1866547122,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1866547125,
6,
"lea edx, [esi + 0xd003b]"
],
[
1866547131,
2,
"push 1"
],
[
1866547133,
5,
"call 0x6f359c30"
],
[
1866547138,
1,
"inc esi"
],
[
1866547139,
6,
"cmp esi, dword ptr [ebx + 0x2b0]"
],
[
1866547145,
2,
"jb 0x6f413f90"
],
[
1866547147,
1,
"pop esi"
],
[
1866547148,
1,
"pop ebx"
],
[
1866547149,
1,
"pop edi"
],
[
1866547150,
1,
"pop ebp"
],
[
1866547151,
3,
"ret 8"
]
],
"term": "ret 8",
"r624_join": true,
"out_calls": [
[
1866547041,
"0x6f038ae0"
],
[
1866547050,
"0x6f668890"
],
[
1866547069,
"0x6f1cce70"
],
[
1866547091,
"0x6f247c30"
],
[
1866547102,
"0x6f667a20"
],
[
1866547117,
"0x6f359c00"
],
[
1866547133,
"0x6f359c30"
]
],
"vt_calls": []
},
"0x6f4156c0": {
"start": 1866553024,
"end": 1866553418,
"bytes": 394,
"insns": 124,
"boundary": "ret+cc(6)",
"sha": "275e223bee11f505d1afd44bbf4780b1954e567c60197e15f082fd5ce44b2bde",
"head8": "558bec81ec900100",
"seq": [
[
1866553024,
1,
"push ebp"
],
[
1866553025,
2,
"mov ebp, esp"
],
[
1866553027,
6,
"sub esp, 0x190"
],
[
1866553033,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866553038,
2,
"xor eax, ebp"
],
[
1866553040,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866553043,
2,
"mov eax, ecx"
],
[
1866553045,
6,
"mov ecx, dword ptr [0x6fbe4238]"
],
[
1866553051,
1,
"push ebx"
],
[
1866553052,
1,
"push esi"
],
[
1866553053,
6,
"mov dword ptr [ebp - 0x190], eax"
],
[
1866553059,
3,
"mov ebx, dword ptr [eax + 0x34]"
],
[
1866553062,
4,
"movzx eax, word ptr [ecx + 0x28]"
],
[
1866553066,
1,
"push edi"
],
[
1866553067,
1,
"push eax"
],
[
1866553068,
5,
"call 0x6f1c3330"
],
[
1866553073,
3,
"mov edi, dword ptr [ebp + 8]"
],
[
1866553076,
6,
"mov dword ptr [ebp - 0x18c], eax"
],
[
1866553082,
6,
"lea ecx, [edi - 0xd01ee]"
],
[
1866553088,
1,
"push ecx"
],
[
1866553089,
2,
"mov ecx, eax"
],
[
1866553091,
5,
"call 0x6f247c30"
],
[
1866553096,
2,
"mov esi, eax"
],
[
1866553098,
2,
"test esi, esi"
],
[
1866553100,
6,
"je 0x6f415837"
],
[
1866553106,
3,
"mov eax, dword ptr [esi + 0x30]"
],
[
1866553109,
2,
"mov ecx, esi"
],
[
1866553111,
2,
"push 1"
],
[
1866553113,
2,
"push 1"
],
[
1866553115,
2,
"push 0"
],
[
1866553117,
2,
"push 1"
],
[
1866553119,
5,
"push 0x416d6f72"
],
[
1866553124,
6,
"mov dword ptr [ebp - 0x188], eax"
],
[
1866553130,
5,
"call 0x6f46f440"
],
[
1866553135,
2,
"test eax, eax"
],
[
1866553137,
2,
"je 0x6f41573f"
],
[
1866553139,
6,
"mov eax, dword ptr [eax + 0x18c]"
],
[
1866553145,
6,
"mov dword ptr [ebp - 0x188], eax"
],
[
1866553151,
5,
"push 0x100"
],
[
1866553156,
6,
"lea edx, [ebp - 0x184]"
],
[
1866553162,
2,
"mov ecx, esi"
],
[
1866553164,
5,
"call 0x6f3faab0"
],
[
1866553169,
5,
"push 0x80"
],
[
1866553174,
6,
"lea edx, [ebp - 0x84]"
],
[
1866553180,
2,
"mov ecx, esi"
],
[
1866553182,
5,
"call 0x6f3f8660"
],
[
1866553187,
6,
"mov ecx, dword ptr [ebp - 0x188]"
],
[
1866553193,
2,
"xor edx, edx"
],
[
1866553195,
5,
"call 0x6f326b60"
],
[
1866553200,
1,
"push eax"
],
[
1866553201,
2,
"mov edx, edi"
],
[
1866553203,
2,
"mov ecx, ebx"
],
[
1866553205,
5,
"call 0x6f358750"
],
[
1866553210,
6,
"mov ecx, dword ptr [ebp - 0x18c]"
],
[
1866553216,
6,
"lea eax, [edi - 0xd01ee]"
],
[
1866553222,
1,
"push eax"
],
[
1866553223,
5,
"call 0x6f23e5e0"
],
[
1866553228,
2,
"test eax, eax"
],
[
1866553230,
2,
"jne 0x6f4157cc"
],
[
1866553232,
5,
"push 0x100"
],
[
1866553237,
6,
"lea eax, [ebp - 0x184]"
],
[
1866553243,
2,
"mov ecx, esi"
],
[
1866553245,
1,
"push eax"
],
[
1866553246,
5,
"call 0x6f668dd0"
],
[
1866553251,
2,
"push 0"
],
[
1866553253,
2,
"push 0"
],
[
1866553255,
2,
"push 0"
],
[
1866553257,
6,
"lea eax, [ebp - 0x184]"
],
[
1866553263,
2,
"mov edx, edi"
],
[
1866553265,
1,
"push eax"
],
[
1866553266,
2,
"mov ecx, ebx"
],
[
1866553268,
5,
"call 0x6f358830"
],
[
1866553273,
1,
"pop edi"
],
[
1866553274,
1,
"pop esi"
],
[
1866553275,
1,
"pop ebx"
],
[
1866553276,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866553279,
2,
"xor ecx, ebp"
],
[
1866553281,
5,
"call 0x6f771125"
],
[
1866553286,
2,
"mov esp, ebp"
],
[
1866553288,
1,
"pop ebp"
],
[
1866553289,
3,
"ret 4"
],
[
1866553292,
6,
"mov eax, dword ptr [ebp - 0x18c]"
],
[
1866553298,
6,
"mov ecx, dword ptr [ebp - 0x190]"
],
[
1866553304,
2,
"push 0"
],
[
1866553306,
1,
"push esi"
],
[
1866553307,
4,
"movzx eax, byte ptr [eax + 0x30]"
],
[
1866553311,
2,
"mov edx, dword ptr [ecx]"
],
[
1866553313,
1,
"push eax"
],
[
1866553314,
1,
"push edi"
],
[
1866553315,
6,
"call dword ptr [edx + 0x2f8]"
],
[
1866553321,
3,
"cmp eax, 0x40"
],
[
1866553324,
2,
"jne 0x6f415804"
],
[
1866553326,
3,
"lea edx, [eax + 0x40]"
],
[
1866553329,
6,
"lea ecx, [ebp - 0x84]"
],
[
1866553335,
5,
"call 0x6f3f9420"
],
[
1866553340,
2,
"push 0"
],
[
1866553342,
2,
"push 0"
],
[
1866553344,
2,
"push 0"
],
[
1866553346,
2,
"jmp 0x6f415820"
],
[
1866553348,
6,
"mov ecx, dword ptr [ebp - 0x188]"
],
[
1866553354,
5,
"call 0x6f662960"
],
[
1866553359,
1,
"push eax"
],
[
1866553360,
2,
"mov ecx, esi"
],
[
1866553362,
5,
"call 0x6f404740"
],
[
1866553367,
1,
"push eax"
],
[
1866553368,
2,
"mov ecx, esi"
],
[
1866553370,
5,
"call 0x6f3fb060"
],
[
1866553375,
1,
"push eax"
],
[
1866553376,
6,
"lea eax, [ebp - 0x84]"
],
[
1866553382,
2,
"mov edx, edi"
],
[
1866553384,
1,
"push eax"
],
[
1866553385,
6,
"lea eax, [ebp - 0x184]"
],
[
1866553391,
2,
"mov ecx, ebx"
],
[
1866553393,
1,
"push eax"
],
[
1866553394,
5,
"call 0x6f3587f0"
],
[
1866553399,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866553402,
1,
"pop edi"
],
[
1866553403,
1,
"pop esi"
],
[
1866553404,
2,
"xor ecx, ebp"
],
[
1866553406,
1,
"pop ebx"
],
[
1866553407,
5,
"call 0x6f771125"
],
[
1866553412,
2,
"mov esp, ebp"
],
[
1866553414,
1,
"pop ebp"
],
[
1866553415,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1866553068,
"0x6f1c3330"
],
[
1866553091,
"0x6f247c30"
],
[
1866553130,
"0x6f46f440"
],
[
1866553164,
"0x6f3faab0"
],
[
1866553182,
"0x6f3f8660"
],
[
1866553195,
"0x6f326b60"
],
[
1866553205,
"0x6f358750"
],
[
1866553223,
"0x6f23e5e0"
],
[
1866553246,
"0x6f668dd0"
],
[
1866553268,
"0x6f358830"
],
[
1866553281,
"0x6f771125"
],
[
1866553335,
"0x6f3f9420"
],
[
1866553354,
"0x6f662960"
],
[
1866553362,
"0x6f404740"
],
[
1866553370,
"0x6f3fb060"
],
[
1866553394,
"0x6f3587f0"
],
[
1866553407,
"0x6f771125"
]
],
"vt_calls": [
[
1866553315,
"call dword ptr [edx + 0x2f8]"
]
]
},
"0x6f416400": {
"start": 1866556416,
"end": 1866557018,
"bytes": 602,
"insns": 195,
"boundary": "ret+cc(6)",
"sha": "d87eca7709f8b0afb7fde59f3a83f78d37be1b1f7535253203e7bdfcbdef1b1c",
"head8": "558bec81ec380100",
"seq": [
[
1866556416,
1,
"push ebp"
],
[
1866556417,
2,
"mov ebp, esp"
],
[
1866556419,
6,
"sub esp, 0x138"
],
[
1866556425,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866556430,
2,
"xor eax, ebp"
],
[
1866556432,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866556435,
1,
"push esi"
],
[
1866556436,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1866556439,
1,
"push edi"
],
[
1866556440,
2,
"mov edi, ecx"
],
[
1866556442,
3,
"mov eax, dword ptr [edi + 0x34]"
],
[
1866556445,
6,
"mov dword ptr [ebp - 0x128], eax"
],
[
1866556451,
6,
"cmp esi, 0xd001e"
],
[
1866556457,
2,
"ja 0x6f41645b"
],
[
1866556459,
6,
"cmp esi, 0xd001a"
],
[
1866556465,
2,
"jae 0x6f416443"
],
[
1866556467,
6,
"cmp esi, 0xd0007"
],
[
1866556473,
2,
"jb 0x6f416463"
],
[
1866556475,
6,
"cmp esi, 0xd000a"
],
[
1866556481,
2,
"ja 0x6f416463"
],
[
1866556483,
1,
"push esi"
],
[
1866556484,
5,
"call 0x6f412600"
],
[
1866556489,
1,
"pop edi"
],
[
1866556490,
1,
"pop esi"
],
[
1866556491,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866556494,
2,
"xor ecx, ebp"
],
[
1866556496,
5,
"call 0x6f771125"
],
[
1866556501,
2,
"mov esp, ebp"
],
[
1866556503,
1,
"pop ebp"
],
[
1866556504,
3,
"ret 4"
],
[
1866556507,
6,
"cmp esi, 0xd01f3"
],
[
1866556513,
2,
"je 0x6f416443"
],
[
1866556515,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1866556518,
2,
"test eax, eax"
],
[
1866556520,
2,
"jne 0x6f41646f"
],
[
1866556522,
5,
"call 0x6f038ae0"
],
[
1866556527,
1,
"push ebx"
],
[
1866556528,
3,
"mov ebx, dword ptr [eax + 0x30]"
],
[
1866556531,
2,
"mov ecx, esi"
],
[
1866556533,
5,
"call 0x6f6ace60"
],
[
1866556538,
2,
"test eax, eax"
],
[
1866556540,
6,
"jne 0x6f4165f3"
],
[
1866556546,
2,
"mov ecx, esi"
],
[
1866556548,
5,
"call 0x6f63bb40"
],
[
1866556553,
2,
"test eax, eax"
],
[
1866556555,
6,
"jne 0x6f4165f3"
],
[
1866556561,
2,
"mov ecx, esi"
],
[
1866556563,
5,
"call 0x6f66ec30"
],
[
1866556568,
2,
"test eax, eax"
],
[
1866556570,
6,
"jne 0x6f4165f3"
],
[
1866556576,
1,
"push esi"
],
[
1866556577,
2,
"mov ecx, edi"
],
[
1866556579,
5,
"call 0x6f3ffff0"
],
[
1866556584,
2,
"test eax, eax"
],
[
1866556586,
6,
"je 0x6f41663f"
],
[
1866556592,
2,
"mov ecx, ebx"
],
[
1866556594,
5,
"call 0x6f3dd030"
],
[
1866556599,
2,
"test eax, eax"
],
[
1866556601,
6,
"je 0x6f41663f"
],
[
1866556607,
1,
"push ebx"
],
[
1866556608,
1,
"push esi"
],
[
1866556609,
2,
"mov ecx, edi"
],
[
1866556611,
5,
"call 0x6f3dd040"
],
[
1866556616,
2,
"test eax, eax"
],
[
1866556618,
6,
"je 0x6f41663f"
],
[
1866556624,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1866556627,
2,
"test eax, eax"
],
[
1866556629,
2,
"jne 0x6f4164de"
],
[
1866556631,
2,
"mov ecx, edi"
],
[
1866556633,
5,
"call 0x6f038ae0"
],
[
1866556638,
2,
"mov ecx, eax"
],
[
1866556640,
5,
"call 0x6f668890"
],
[
1866556645,
6,
"lea ecx, [esi - 0xd003b]"
],
[
1866556651,
6,
"mov dword ptr [ebp - 0x134], eax"
],
[
1866556657,
1,
"push ecx"
],
[
1866556658,
2,
"mov ecx, eax"
],
[
1866556660,
5,
"call 0x6f247c30"
],
[
1866556665,
2,
"mov ebx, eax"
],
[
1866556667,
2,
"test ebx, ebx"
],
[
1866556669,
6,
"je 0x6f4165e0"
],
[
1866556675,
3,
"mov eax, dword ptr [ebx + 0x30]"
],
[
1866556678,
2,
"mov ecx, ebx"
],
[
1866556680,
2,
"push 1"
],
[
1866556682,
2,
"push 1"
],
[
1866556684,
2,
"push 0"
],
[
1866556686,
2,
"push 1"
],
[
1866556688,
5,
"push 0x416d6f72"
],
[
1866556693,
6,
"mov dword ptr [ebp - 0x12c], eax"
],
[
1866556699,
5,
"call 0x6f46f440"
],
[
1866556704,
2,
"test eax, eax"
],
[
1866556706,
2,
"je 0x6f416530"
],
[
1866556708,
6,
"mov eax, dword ptr [eax + 0x18c]"
],
[
1866556714,
6,
"mov dword ptr [ebp - 0x12c], eax"
],
[
1866556720,
5,
"push 0x100"
],
[
1866556725,
6,
"lea edx, [ebp - 0x124]"
],
[
1866556731,
2,
"mov ecx, ebx"
],
[
1866556733,
5,
"call 0x6f3fab20"
],
[
1866556738,
2,
"push 0x20"
],
[
1866556740,
3,
"lea edx, [ebp - 0x24]"
],
[
1866556743,
2,
"mov ecx, ebx"
],
[
1866556745,
5,
"call 0x6f3f8600"
],
[
1866556750,
6,
"mov ecx, dword ptr [ebp - 0x12c]"
],
[
1866556756,
2,
"xor edx, edx"
],
[
1866556758,
5,
"call 0x6f326b60"
],
[
1866556763,
6,
"mov ecx, dword ptr [ebp - 0x128]"
],
[
1866556769,
2,
"mov edx, esi"
],
[
1866556771,
1,
"push eax"
],
[
1866556772,
5,
"call 0x6f358750"
],
[
1866556777,
6,
"lea eax, [ebp - 0x130]"
],
[
1866556783,
2,
"mov ecx, edi"
],
[
1866556785,
1,
"push eax"
],
[
1866556786,
6,
"lea eax, [ebp - 0x138]"
],
[
1866556792,
1,
"push eax"
],
[
1866556793,
1,
"push ebx"
],
[
1866556794,
5,
"call 0x6f3dc270"
],
[
1866556799,
6,
"mov ecx, dword ptr [ebp - 0x134]"
],
[
1866556805,
6,
"lea eax, [esi - 0xd003b]"
],
[
1866556811,
1,
"push eax"
],
[
1866556812,
5,
"call 0x6f23e5e0"
],
[
1866556817,
2,
"test eax, eax"
],
[
1866556819,
2,
"je 0x6f4165af"
],
[
1866556821,
6,
"mov ecx, dword ptr [ebp - 0x12c]"
],
[
1866556827,
5,
"call 0x6f662960"
],
[
1866556832,
1,
"push eax"
],
[
1866556833,
6,
"push dword ptr [ebp - 0x130]"
],
[
1866556839,
6,
"push dword ptr [ebp - 0x138]"
],
[
1866556845,
2,
"jmp 0x6f4165c8"
],
[
1866556847,
5,
"push 0x100"
],
[
1866556852,
6,
"lea eax, [ebp - 0x124]"
],
[
1866556858,
2,
"mov ecx, ebx"
],
[
1866556860,
1,
"push eax"
],
[
1866556861,
5,
"call 0x6f668dd0"
],
[
1866556866,
2,
"push 0"
],
[
1866556868,
2,
"push 0"
],
[
1866556870,
2,
"push 0"
],
[
1866556872,
6,
"mov ecx, dword ptr [ebp - 0x128]"
],
[
1866556878,
3,
"lea eax, [ebp - 0x24]"
],
[
1866556881,
1,
"push eax"
],
[
1866556882,
6,
"lea eax, [ebp - 0x124]"
],
[
1866556888,
2,
"mov edx, esi"
],
[
1866556890,
1,
"push eax"
],
[
1866556891,
5,
"call 0x6f3587f0"
],
[
1866556896,
1,
"pop ebx"
],
[
1866556897,
1,
"pop edi"
],
[
1866556898,
1,
"pop esi"
],
[
1866556899,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866556902,
2,
"xor ecx, ebp"
],
[
1866556904,
5,
"call 0x6f771125"
],
[
1866556909,
2,
"mov esp, ebp"
],
[
1866556911,
1,
"pop ebp"
],
[
1866556912,
3,
"ret 4"
],
[
1866556915,
2,
"mov ecx, esi"
],
[
1866556917,
5,
"call 0x6f6ace60"
],
[
1866556922,
2,
"test eax, eax"
],
[
1866556924,
2,
"je 0x6f416619"
],
[
1866556926,
1,
"push esi"
],
[
1866556927,
2,
"mov ecx, edi"
],
[
1866556929,
5,
"call 0x6f4152a0"
],
[
1866556934,
1,
"pop ebx"
],
[
1866556935,
1,
"pop edi"
],
[
1866556936,
1,
"pop esi"
],
[
1866556937,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866556940,
2,
"xor ecx, ebp"
],
[
1866556942,
5,
"call 0x6f771125"
],
[
1866556947,
2,
"mov esp, ebp"
],
[
1866556949,
1,
"pop ebp"
],
[
1866556950,
3,
"ret 4"
],
[
1866556953,
2,
"mov ecx, esi"
],
[
1866556955,
5,
"call 0x6f66ec30"
],
[
1866556960,
2,
"test eax, eax"
],
[
1866556962,
2,
"je 0x6f41663f"
],
[
1866556964,
1,
"push esi"
],
[
1866556965,
2,
"mov ecx, edi"
],
[
1866556967,
5,
"call 0x6f4177c0"
],
[
1866556972,
1,
"pop ebx"
],
[
1866556973,
1,
"pop edi"
],
[
1866556974,
1,
"pop esi"
],
[
1866556975,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866556978,
2,
"xor ecx, ebp"
],
[
1866556980,
5,
"call 0x6f771125"
],
[
1866556985,
2,
"mov esp, ebp"
],
[
1866556987,
1,
"pop ebp"
],
[
1866556988,
3,
"ret 4"
],
[
1866556991,
1,
"push esi"
],
[
1866556992,
2,
"mov ecx, edi"
],
[
1866556994,
5,
"call 0x6f415850"
],
[
1866556999,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866557002,
1,
"pop ebx"
],
[
1866557003,
1,
"pop edi"
],
[
1866557004,
2,
"xor ecx, ebp"
],
[
1866557006,
1,
"pop esi"
],
[
1866557007,
5,
"call 0x6f771125"
],
[
1866557012,
2,
"mov esp, ebp"
],
[
1866557014,
1,
"pop ebp"
],
[
1866557015,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1866556484,
"0x6f412600"
],
[
1866556496,
"0x6f771125"
],
[
1866556522,
"0x6f038ae0"
],
[
1866556533,
"0x6f6ace60"
],
[
1866556548,
"0x6f63bb40"
],
[
1866556563,
"0x6f66ec30"
],
[
1866556579,
"0x6f3ffff0"
],
[
1866556594,
"0x6f3dd030"
],
[
1866556611,
"0x6f3dd040"
],
[
1866556633,
"0x6f038ae0"
],
[
1866556640,
"0x6f668890"
],
[
1866556660,
"0x6f247c30"
],
[
1866556699,
"0x6f46f440"
],
[
1866556733,
"0x6f3fab20"
],
[
1866556745,
"0x6f3f8600"
],
[
1866556758,
"0x6f326b60"
],
[
1866556772,
"0x6f358750"
],
[
1866556794,
"0x6f3dc270"
],
[
1866556812,
"0x6f23e5e0"
],
[
1866556827,
"0x6f662960"
],
[
1866556861,
"0x6f668dd0"
],
[
1866556891,
"0x6f3587f0"
],
[
1866556904,
"0x6f771125"
],
[
1866556917,
"0x6f6ace60"
],
[
1866556929,
"0x6f4152a0"
],
[
1866556942,
"0x6f771125"
],
[
1866556955,
"0x6f66ec30"
],
[
1866556967,
"0x6f4177c0"
],
[
1866556980,
"0x6f771125"
],
[
1866556994,
"0x6f415850"
],
[
1866557007,
"0x6f771125"
]
],
"vt_calls": []
},
"0x6f416860": {
"start": 1866557536,
"end": 1866557912,
"bytes": 376,
"insns": 123,
"boundary": "ret+cc(8)",
"sha": "ee3ef20b6f369bcca7c692cd25f374fa33e00db2bd3aedbb65fc634f3647fac9",
"head8": "558bec81ec300100",
"seq": [
[
1866557536,
1,
"push ebp"
],
[
1866557537,
2,
"mov ebp, esp"
],
[
1866557539,
6,
"sub esp, 0x130"
],
[
1866557545,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1866557550,
2,
"xor eax, ebp"
],
[
1866557552,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1866557555,
1,
"push ebx"
],
[
1866557556,
3,
"mov ebx, dword ptr [ebp + 8]"
],
[
1866557559,
1,
"push esi"
],
[
1866557560,
2,
"mov esi, ecx"
],
[
1866557562,
3,
"mov eax, dword ptr [esi + 0x34]"
],
[
1866557565,
6,
"mov dword ptr [ebp - 0x128], eax"
],
[
1866557571,
6,
"cmp ebx, 0xd0008"
],
[
1866557577,
2,
"jne 0x6f4168a3"
],
[
1866557579,
1,
"push ebx"
],
[
1866557580,
5,
"call 0x6f415850"
],
[
1866557585,
1,
"pop esi"
],
[
1866557586,
1,
"pop ebx"
],
[
1866557587,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866557590,
2,
"xor ecx, ebp"
],
[
1866557592,
5,
"call 0x6f771125"
],
[
1866557597,
2,
"mov esp, ebp"
],
[
1866557599,
1,
"pop ebp"
],
[
1866557600,
3,
"ret 4"
],
[
1866557603,
3,
"mov eax, dword ptr [esi + 0x30]"
],
[
1866557606,
2,
"test eax, eax"
],
[
1866557608,
2,
"jne 0x6f4168af"
],
[
1866557610,
5,
"call 0x6f038ae0"
],
[
1866557615,
1,
"push edi"
],
[
1866557616,
2,
"mov ecx, eax"
],
[
1866557618,
5,
"call 0x6f668890"
],
[
1866557623,
6,
"lea ecx, [ebx - 0xd003b]"
],
[
1866557629,
6,
"mov dword ptr [ebp - 0x130], eax"
],
[
1866557635,
1,
"push ecx"
],
[
1866557636,
2,
"mov ecx, eax"
],
[
1866557638,
5,
"call 0x6f247c30"
],
[
1866557643,
2,
"mov edi, eax"
],
[
1866557645,
2,
"test edi, edi"
],
[
1866557647,
6,
"je 0x6f4169c5"
],
[
1866557653,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1866557656,
2,
"mov ecx, edi"
],
[
1866557658,
2,
"push 1"
],
[
1866557660,
2,
"push 1"
],
[
1866557662,
2,
"push 0"
],
[
1866557664,
2,
"push 1"
],
[
1866557666,
5,
"push 0x416d6f72"
],
[
1866557671,
6,
"mov dword ptr [ebp - 0x12c], eax"
],
[
1866557677,
5,
"call 0x6f46f440"
],
[
1866557682,
2,
"test eax, eax"
],
[
1866557684,
2,
"je 0x6f416902"
],
[
1866557686,
6,
"mov eax, dword ptr [eax + 0x18c]"
],
[
1866557692,
6,
"mov dword ptr [ebp - 0x12c], eax"
],
[
1866557698,
5,
"push 0x100"
],
[
1866557703,
6,
"lea eax, [ebp - 0x124]"
],
[
1866557709,
2,
"mov ecx, esi"
],
[
1866557711,
1,
"push eax"
],
[
1866557712,
1,
"push edi"
],
[
1866557713,
5,
"call 0x6f3fab90"
],
[
1866557718,
2,
"push 0x20"
],
[
1866557720,
3,
"lea edx, [ebp - 0x24]"
],
[
1866557723,
2,
"mov ecx, edi"
],
[
1866557725,
5,
"call 0x6f3f8660"
],
[
1866557730,
6,
"mov esi, dword ptr [ebp - 0x12c]"
],
[
1866557736,
2,
"xor edx, edx"
],
[
1866557738,
2,
"mov ecx, esi"
],
[
1866557740,
5,
"call 0x6f326b60"
],
[
1866557745,
6,
"mov ecx, dword ptr [ebp - 0x128]"
],
[
1866557751,
2,
"mov edx, ebx"
],
[
1866557753,
1,
"push eax"
],
[
1866557754,
5,
"call 0x6f358750"
],
[
1866557759,
6,
"mov ecx, dword ptr [ebp - 0x130]"
],
[
1866557765,
6,
"lea eax, [ebx - 0xd003b]"
],
[
1866557771,
1,
"push eax"
],
[
1866557772,
5,
"call 0x6f23e5e0"
],
[
1866557777,
2,
"test eax, eax"
],
[
1866557779,
2,
"je 0x6f416998"
],
[
1866557781,
2,
"mov ecx, esi"
],
[
1866557783,
5,
"call 0x6f662960"
],
[
1866557788,
1,
"push eax"
],
[
1866557789,
2,
"mov ecx, edi"
],
[
1866557791,
5,
"call 0x6f404910"
],
[
1866557796,
1,
"push eax"
],
[
1866557797,
2,
"mov ecx, edi"
],
[
1866557799,
5,
"call 0x6f3fb230"
],
[
1866557804,
6,
"mov ecx, dword ptr [ebp - 0x128]"
],
[
1866557810,
2,
"mov edx, ebx"
],
[
1866557812,
1,
"push eax"
],
[
1866557813,
3,
"lea eax, [ebp - 0x24]"
],
[
1866557816,
1,
"push eax"
],
[
1866557817,
6,
"lea eax, [ebp - 0x124]"
],
[
1866557823,
1,
"push eax"
],
[
1866557824,
5,
"call 0x6f3587f0"
],
[
1866557829,
1,
"pop edi"
],
[
1866557830,
1,
"pop esi"
],
[
1866557831,
1,
"pop ebx"
],
[
1866557832,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866557835,
2,
"xor ecx, ebp"
],
[
1866557837,
5,
"call 0x6f771125"
],
[
1866557842,
2,
"mov esp, ebp"
],
[
1866557844,
1,
"pop ebp"
],
[
1866557845,
3,
"ret 4"
],
[
1866557848,
5,
"push 0x100"
],
[
1866557853,
6,
"lea eax, [ebp - 0x124]"
],
[
1866557859,
2,
"mov ecx, edi"
],
[
1866557861,
1,
"push eax"
],
[
1866557862,
5,
"call 0x6f668dd0"
],
[
1866557867,
6,
"mov ecx, dword ptr [ebp - 0x128]"
],
[
1866557873,
6,
"lea eax, [ebp - 0x124]"
],
[
1866557879,
2,
"push 0"
],
[
1866557881,
2,
"push 0"
],
[
1866557883,
2,
"push 0"
],
[
1866557885,
1,
"push eax"
],
[
1866557886,
2,
"mov edx, ebx"
],
[
1866557888,
5,
"call 0x6f358830"
],
[
1866557893,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1866557896,
1,
"pop edi"
],
[
1866557897,
1,
"pop esi"
],
[
1866557898,
2,
"xor ecx, ebp"
],
[
1866557900,
1,
"pop ebx"
],
[
1866557901,
5,
"call 0x6f771125"
],
[
1866557906,
2,
"mov esp, ebp"
],
[
1866557908,
1,
"pop ebp"
],
[
1866557909,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1866557580,
"0x6f415850"
],
[
1866557592,
"0x6f771125"
],
[
1866557610,
"0x6f038ae0"
],
[
1866557618,
"0x6f668890"
],
[
1866557638,
"0x6f247c30"
],
[
1866557677,
"0x6f46f440"
],
[
1866557713,
"0x6f3fab90"
],
[
1866557725,
"0x6f3f8660"
],
[
1866557740,
"0x6f326b60"
],
[
1866557754,
"0x6f358750"
],
[
1866557772,
"0x6f23e5e0"
],
[
1866557783,
"0x6f662960"
],
[
1866557791,
"0x6f404910"
],
[
1866557799,
"0x6f3fb230"
],
[
1866557824,
"0x6f3587f0"
],
[
1866557837,
"0x6f771125"
],
[
1866557862,
"0x6f668dd0"
],
[
1866557888,
"0x6f358830"
],
[
1866557901,
"0x6f771125"
]
],
"vt_calls": []
},
"0x6f46e0b0": {
"start": 1866916016,
"end": 1866916110,
"bytes": 94,
"insns": 35,
"boundary": "ret+cc(2)",
"sha": "0137de2cf9614fa1e0be6e595324434f54440afba750e38ba34eede0462fc88d",
"head8": "568bf1ff86580100",
"seq": [
[
1866916016,
1,
"push esi"
],
[
1866916017,
2,
"mov esi, ecx"
],
[
1866916019,
6,
"inc dword ptr [esi + 0x158]"
],
[
1866916025,
7,
"cmp dword ptr [esi + 0x158], 1"
],
[
1866916032,
2,
"jne 0x6f46e10c"
],
[
1866916034,
5,
"call 0x6f67fb00"
],
[
1866916039,
2,
"push 1"
],
[
1866916041,
2,
"push 0"
],
[
1866916043,
2,
"push 1"
],
[
1866916045,
2,
"push 1"
],
[
1866916047,
2,
"push 0"
],
[
1866916049,
2,
"push 0"
],
[
1866916051,
2,
"push 0"
],
[
1866916053,
2,
"push 0"
],
[
1866916055,
2,
"push 1"
],
[
1866916057,
2,
"mov ecx, esi"
],
[
1866916059,
5,
"call 0x6f4713d0"
],
[
1866916064,
2,
"push 0"
],
[
1866916066,
2,
"mov ecx, esi"
],
[
1866916068,
5,
"call 0x6f46f270"
],
[
1866916073,
2,
"push 1"
],
[
1866916075,
2,
"push 0"
],
[
1866916077,
2,
"push 1"
],
[
1866916079,
2,
"push 0"
],
[
1866916081,
2,
"mov ecx, esi"
],
[
1866916083,
5,
"call 0x6f46f180"
],
[
1866916088,
2,
"push -1"
],
[
1866916090,
2,
"push -1"
],
[
1866916092,
2,
"mov ecx, esi"
],
[
1866916094,
5,
"call 0x6f6338e0"
],
[
1866916099,
2,
"push 1"
],
[
1866916101,
2,
"mov ecx, esi"
],
[
1866916103,
5,
"call 0x6f65c9d0"
],
[
1866916108,
1,
"pop esi"
],
[
1866916109,
1,
"ret"
]
],
"term": "ret",
"r624_join": true,
"out_calls": [
[
1866916034,
"0x6f67fb00"
],
[
1866916059,
"0x6f4713d0"
],
[
1866916068,
"0x6f46f270"
],
[
1866916083,
"0x6f46f180"
],
[
1866916094,
"0x6f6338e0"
],
[
1866916103,
"0x6f65c9d0"
]
],
"vt_calls": []
},
"0x6f52f3e0": {
"start": 1867707360,
"end": 1867707592,
"bytes": 232,
"insns": 87,
"boundary": "ret+cc(8)",
"sha": "b268fa4fea55263e4d819ec9c31f3160b4a705c5b40913595151d5036cd9cfa2",
"head8": "558bec83ec08568b",
"seq": [
[
1867707360,
1,
"push ebp"
],
[
1867707361,
2,
"mov ebp, esp"
],
[
1867707363,
3,
"sub esp, 8"
],
[
1867707366,
1,
"push esi"
],
[
1867707367,
2,
"mov esi, ecx"
],
[
1867707369,
2,
"mov eax, dword ptr [esi]"
],
[
1867707371,
6,
"call dword ptr [eax + 0x41c]"
],
[
1867707377,
2,
"test eax, eax"
],
[
1867707379,
6,
"je 0x6f52f4c3"
],
[
1867707385,
1,
"push edi"
],
[
1867707386,
3,
"mov edi, dword ptr [esi + 0x30]"
],
[
1867707389,
2,
"test edi, edi"
],
[
1867707391,
2,
"jne 0x6f52f40a"
],
[
1867707393,
2,
"mov ecx, esi"
],
[
1867707395,
5,
"call 0x6f038ae0"
],
[
1867707400,
2,
"mov edi, eax"
],
[
1867707402,
7,
"and dword ptr [esi + 0x20], 0xffefffff"
],
[
1867707409,
2,
"mov ecx, edi"
],
[
1867707411,
1,
"push ebx"
],
[
1867707412,
2,
"push 0"
],
[
1867707414,
2,
"push 0"
],
[
1867707416,
2,
"push 0"
],
[
1867707418,
2,
"push 1"
],
[
1867707420,
5,
"call 0x6f46f180"
],
[
1867707425,
2,
"mov eax, dword ptr [esi]"
],
[
1867707427,
2,
"mov ecx, esi"
],
[
1867707429,
2,
"push 0"
],
[
1867707431,
1,
"push edi"
],
[
1867707432,
6,
"call dword ptr [eax + 0x418]"
],
[
1867707438,
6,
"mov eax, dword ptr [edi + 0x1f0]"
],
[
1867707444,
6,
"mov ebx, dword ptr [edi + 0x1f8]"
],
[
1867707450,
2,
"push 0"
],
[
1867707452,
2,
"push 1"
],
[
1867707454,
2,
"push 0"
],
[
1867707456,
2,
"push 0"
],
[
1867707458,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1867707461,
5,
"call 0x6f4f7b70"
],
[
1867707466,
1,
"push eax"
],
[
1867707467,
2,
"mov ecx, edi"
],
[
1867707469,
5,
"call 0x6f46f440"
],
[
1867707474,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1867707477,
3,
"mov eax, dword ptr [ebp - 4]"
],
[
1867707480,
2,
"test eax, eax"
],
[
1867707482,
2,
"je 0x6f52f467"
],
[
1867707484,
2,
"push 1"
],
[
1867707486,
2,
"push 1"
],
[
1867707488,
2,
"mov ecx, eax"
],
[
1867707490,
5,
"call 0x6f3e9fa0"
],
[
1867707495,
2,
"test ebx, ebx"
],
[
1867707497,
2,
"je 0x6f52f48f"
],
[
1867707499,
2,
"mov eax, dword ptr [esi]"
],
[
1867707501,
2,
"mov ecx, esi"
],
[
1867707503,
6,
"call dword ptr [eax + 0x420]"
],
[
1867707509,
2,
"test eax, eax"
],
[
1867707511,
2,
"je 0x6f52f48f"
],
[
1867707513,
2,
"push 1"
],
[
1867707515,
2,
"push 1"
],
[
1867707517,
2,
"mov ecx, ebx"
],
[
1867707519,
5,
"call 0x6f3e9fa0"
],
[
1867707524,
2,
"push 1"
],
[
1867707526,
2,
"push 1"
],
[
1867707528,
2,
"mov ecx, ebx"
],
[
1867707530,
5,
"call 0x6f52eef0"
],
[
1867707535,
3,
"mov ecx, dword ptr [ebp - 8]"
],
[
1867707538,
1,
"pop ebx"
],
[
1867707539,
2,
"test ecx, ecx"
],
[
1867707541,
2,
"je 0x6f52f4a5"
],
[
1867707543,
2,
"mov eax, dword ptr [ecx]"
],
[
1867707545,
2,
"push 1"
],
[
1867707547,
2,
"push 1"
],
[
1867707549,
2,
"push 0"
],
[
1867707551,
6,
"call dword ptr [eax + 0xac]"
],
[
1867707557,
2,
"push 1"
],
[
1867707559,
2,
"mov ecx, edi"
],
[
1867707561,
5,
"call 0x6f46f270"
],
[
1867707566,
2,
"push 1"
],
[
1867707568,
2,
"mov ecx, edi"
],
[
1867707570,
5,
"call 0x6f46f290"
],
[
1867707575,
2,
"push 1"
],
[
1867707577,
2,
"push 1"
],
[
1867707579,
2,
"mov ecx, esi"
],
[
1867707581,
5,
"call 0x6f3e9fa0"
],
[
1867707586,
1,
"pop edi"
],
[
1867707587,
1,
"pop esi"
],
[
1867707588,
2,
"mov esp, ebp"
],
[
1867707590,
1,
"pop ebp"
],
[
1867707591,
1,
"ret"
]
],
"term": "ret",
"r624_join": true,
"out_calls": [
[
1867707395,
"0x6f038ae0"
],
[
1867707420,
"0x6f46f180"
],
[
1867707461,
"0x6f4f7b70"
],
[
1867707469,
"0x6f46f440"
],
[
1867707490,
"0x6f3e9fa0"
],
[
1867707519,
"0x6f3e9fa0"
],
[
1867707530,
"0x6f52eef0"
],
[
1867707561,
"0x6f46f270"
],
[
1867707570,
"0x6f46f290"
],
[
1867707581,
"0x6f3e9fa0"
]
],
"vt_calls": [
[
1867707371,
"call dword ptr [eax + 0x41c]"
],
[
1867707432,
"call dword ptr [eax + 0x418]"
],
[
1867707503,
"call dword ptr [eax + 0x420]"
],
[
1867707551,
"call dword ptr [eax + 0xac]"
]
]
},
"0x6f563d20": {
"start": 1867922720,
"end": 1867923158,
"bytes": 438,
"insns": 147,
"boundary": "ret+cc(10)",
"sha": "c4c967d536b04bef14fb16d4b5f3c159f0c059c6a14386df4a51b270afa72622",
"head8": "558bec51538b5d08",
"seq": [
[
1867922720,
1,
"push ebp"
],
[
1867922721,
2,
"mov ebp, esp"
],
[
1867922723,
1,
"push ecx"
],
[
1867922724,
1,
"push ebx"
],
[
1867922725,
3,
"mov ebx, dword ptr [ebp + 8]"
],
[
1867922728,
1,
"push edi"
],
[
1867922729,
2,
"mov edi, ecx"
],
[
1867922731,
6,
"cmp ebx, dword ptr [edi + 0x9c]"
],
[
1867922737,
6,
"jge 0x6f563ece"
],
[
1867922743,
4,
"cmp dword ptr [ebp + 0xc], 0"
],
[
1867922747,
1,
"push esi"
],
[
1867922748,
7,
"mov esi, dword ptr [edi + ebx*4 + 0xa0]"
],
[
1867922755,
3,
"mov dword ptr [ebp + 8], esi"
],
[
1867922758,
2,
"je 0x6f563d5c"
],
[
1867922760,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1867922763,
2,
"test eax, eax"
],
[
1867922765,
2,
"jne 0x6f563d54"
],
[
1867922767,
5,
"call 0x6f038ae0"
],
[
1867922772,
1,
"push esi"
],
[
1867922773,
2,
"mov ecx, eax"
],
[
1867922775,
5,
"call 0x6f65fdb0"
],
[
1867922780,
3,
"mov esi, dword ptr [ebp + 0x10]"
],
[
1867922783,
2,
"test esi, esi"
],
[
1867922785,
2,
"jne 0x6f563d7d"
],
[
1867922787,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1867922790,
2,
"test eax, eax"
],
[
1867922792,
2,
"jne 0x6f563d71"
],
[
1867922794,
2,
"mov ecx, edi"
],
[
1867922796,
5,
"call 0x6f038ae0"
],
[
1867922801,
2,
"mov ecx, eax"
],
[
1867922803,
5,
"call 0x6f668890"
],
[
1867922808,
2,
"mov esi, eax"
],
[
1867922810,
3,
"mov dword ptr [ebp + 0x10], esi"
],
[
1867922813,
5,
"mov edx, 1"
],
[
1867922818,
2,
"mov ecx, ebx"
],
[
1867922820,
2,
"shl edx, cl"
],
[
1867922822,
6,
"test dword ptr [edi + 0xbc], edx"
],
[
1867922828,
2,
"je 0x6f563da5"
],
[
1867922830,
3,
"lea ecx, [esi + 0x70]"
],
[
1867922833,
5,
"call 0x6f039860"
],
[
1867922838,
1,
"inc eax"
],
[
1867922839,
3,
"lea ecx, [esi + 0x70]"
],
[
1867922842,
1,
"push eax"
],
[
1867922843,
5,
"call 0x6f039900"
],
[
1867922848,
3,
"mov esi, dword ptr [ebp + 0x10]"
],
[
1867922851,
2,
"jmp 0x6f563e23"
],
[
1867922853,
2,
"push 0"
],
[
1867922855,
5,
"push 0x6f99e308"
],
[
1867922860,
5,
"mov edx, 0x6f951b14"
],
[
1867922865,
3,
"lea ecx, [ebp + 0x10]"
],
[
1867922868,
5,
"call 0x6f02a4b0"
],
[
1867922873,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1867922876,
3,
"lea eax, [ebp + 0x10]"
],
[
1867922879,
2,
"push 0"
],
[
1867922881,
2,
"push 0"
],
[
1867922883,
2,
"push 0"
],
[
1867922885,
1,
"push eax"
],
[
1867922886,
5,
"call 0x6f669fc0"
],
[
1867922891,
2,
"mov edx, eax"
],
[
1867922893,
3,
"lea ecx, [ebp + 0xc]"
],
[
1867922896,
5,
"call 0x6f053b90"
],
[
1867922901,
2,
"mov edx, eax"
],
[
1867922903,
3,
"lea ecx, [ebp - 4]"
],
[
1867922906,
5,
"call 0x6f0527e0"
],
[
1867922911,
2,
"mov ecx, eax"
],
[
1867922913,
5,
"call 0x6f052f30"
],
[
1867922918,
1,
"push eax"
],
[
1867922919,
2,
"mov ecx, esi"
],
[
1867922921,
5,
"call 0x6f23db10"
],
[
1867922926,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1867922929,
3,
"lea eax, [ebp + 0x10]"
],
[
1867922932,
2,
"push 0"
],
[
1867922934,
2,
"push 0"
],
[
1867922936,
2,
"push 0"
],
[
1867922938,
1,
"push eax"
],
[
1867922939,
5,
"call 0x6f671320"
],
[
1867922944,
2,
"mov edx, eax"
],
[
1867922946,
3,
"lea ecx, [ebp + 0xc]"
],
[
1867922949,
5,
"call 0x6f053b90"
],
[
1867922954,
2,
"mov edx, eax"
],
[
1867922956,
3,
"lea ecx, [ebp - 4]"
],
[
1867922959,
5,
"call 0x6f0527e0"
],
[
1867922964,
2,
"mov ecx, eax"
],
[
1867922966,
5,
"call 0x6f052f30"
],
[
1867922971,
1,
"push eax"
],
[
1867922972,
2,
"mov ecx, esi"
],
[
1867922974,
5,
"call 0x6f23db50"
],
[
1867922979,
6,
"mov eax, dword ptr [edi + 0x9c]"
],
[
1867922985,
3,
"mov dword ptr [ebp + 0x10], eax"
],
[
1867922988,
2,
"test ebx, ebx"
],
[
1867922990,
2,
"jne 0x6f563e9a"
],
[
1867922992,
6,
"mov eax, dword ptr [edi + 0x94]"
],
[
1867922998,
6,
"lea ecx, [edi + 0x94]"
],
[
1867923004,
2,
"test eax, eax"
],
[
1867923006,
2,
"jne 0x6f563e5d"
],
[
1867923008,
6,
"cmp dword ptr [edi + 0x98], eax"
],
[
1867923014,
2,
"jne 0x6f563e59"
],
[
1867923016,
2,
"mov eax, dword ptr [edi]"
],
[
1867923018,
2,
"mov ecx, edi"
],
[
1867923020,
1,
"push ebx"
],
[
1867923021,
3,
"push dword ptr [ebp + 8]"
],
[
1867923024,
1,
"push esi"
],
[
1867923025,
6,
"call dword ptr [eax + 0x314]"
],
[
1867923031,
2,
"jmp 0x6f563e76"
],
[
1867923033,
2,
"test eax, eax"
],
[
1867923035,
2,
"je 0x6f563e62"
],
[
1867923037,
5,
"call 0x6f235360"
],
[
1867923042,
7,
"cmp dword ptr [edi + 0x98], 0"
],
[
1867923049,
6,
"lea ecx, [edi + 0x98]"
],
[
1867923055,
2,
"je 0x6f563e76"
],
[
1867923057,
5,
"call 0x6f235360"
],
[
1867923062,
2,
"mov ecx, edi"
],
[
1867923064,
5,
"call 0x6f400650"
],
[
1867923069,
4,
"cmp dword ptr [ebp + 0x10], 1"
],
[
1867923073,
2,
"jne 0x6f563eaf"
],
[
1867923075,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1867923078,
2,
"test eax, eax"
],
[
1867923080,
2,
"jne 0x6f563e91"
],
[
1867923082,
2,
"mov ecx, edi"
],
[
1867923084,
5,
"call 0x6f038ae0"
],
[
1867923089,
2,
"mov ecx, eax"
],
[
1867923091,
5,
"call 0x6f358c90"
],
[
1867923096,
2,
"jmp 0x6f563eaf"
],
[
1867923098,
3,
"cmp eax, 1"
],
[
1867923101,
2,
"je 0x6f563eaf"
],
[
1867923103,
2,
"mov eax, dword ptr [edi]"
],
[
1867923105,
2,
"mov ecx, edi"
],
[
1867923107,
2,
"push 1"
],
[
1867923109,
1,
"push ebx"
],
[
1867923110,
3,
"push dword ptr [ebp + 8]"
],
[
1867923113,
6,
"call dword ptr [eax + 0x334]"
],
[
1867923119,
2,
"push 0"
],
[
1867923121,
3,
"push dword ptr [ebp + 8]"
],
[
1867923124,
2,
"mov ecx, esi"
],
[
1867923126,
5,
"call 0x6f23e630"
],
[
1867923131,
2,
"mov eax, dword ptr [edi]"
],
[
1867923133,
2,
"mov ecx, edi"
],
[
1867923135,
1,
"push ebx"
],
[
1867923136,
6,
"call dword ptr [eax + 0x340]"
],
[
1867923142,
2,
"mov ecx, edi"
],
[
1867923144,
5,
"call 0x6f3e4860"
],
[
1867923149,
1,
"pop esi"
],
[
1867923150,
1,
"pop edi"
],
[
1867923151,
1,
"pop ebx"
],
[
1867923152,
2,
"mov esp, ebp"
],
[
1867923154,
1,
"pop ebp"
],
[
1867923155,
3,
"ret 0xc"
]
],
"term": "ret 0xc",
"r624_join": true,
"out_calls": [
[
1867922767,
"0x6f038ae0"
],
[
1867922775,
"0x6f65fdb0"
],
[
1867922796,
"0x6f038ae0"
],
[
1867922803,
"0x6f668890"
],
[
1867922833,
"0x6f039860"
],
[
1867922843,
"0x6f039900"
],
[
1867922868,
"0x6f02a4b0"
],
[
1867922886,
"0x6f669fc0"
],
[
1867922896,
"0x6f053b90"
],
[
1867922906,
"0x6f0527e0"
],
[
1867922913,
"0x6f052f30"
],
[
1867922921,
"0x6f23db10"
],
[
1867922939,
"0x6f671320"
],
[
1867922949,
"0x6f053b90"
],
[
1867922959,
"0x6f0527e0"
],
[
1867922966,
"0x6f052f30"
],
[
1867922974,
"0x6f23db50"
],
[
1867923037,
"0x6f235360"
],
[
1867923057,
"0x6f235360"
],
[
1867923064,
"0x6f400650"
],
[
1867923084,
"0x6f038ae0"
],
[
1867923091,
"0x6f358c90"
],
[
1867923126,
"0x6f23e630"
],
[
1867923144,
"0x6f3e4860"
]
],
"vt_calls": [
[
1867923025,
"call dword ptr [eax + 0x314]"
],
[
1867923113,
"call dword ptr [eax + 0x334]"
],
[
1867923136,
"call dword ptr [eax + 0x340]"
]
]
},
"0x6f570f20": {
"start": 1867976480,
"end": 1867976905,
"bytes": 425,
"insns": 152,
"boundary": "ret+cc(7)",
"sha": "308a8a3bdf5ef0a63f6b4d47359bc43e1ca7b7199a2534e3aaaa1ff43d507b28",
"head8": "558bec5153568bf1",
"seq": [
[
1867976480,
1,
"push ebp"
],
[
1867976481,
2,
"mov ebp, esp"
],
[
1867976483,
1,
"push ecx"
],
[
1867976484,
1,
"push ebx"
],
[
1867976485,
1,
"push esi"
],
[
1867976486,
2,
"mov esi, ecx"
],
[
1867976488,
1,
"push edi"
],
[
1867976489,
7,
"and dword ptr [esi + 0x20], 0xffff7fff"
],
[
1867976496,
6,
"lea ecx, [esi + 0xe4]"
],
[
1867976502,
5,
"call 0x6f0434f0"
],
[
1867976507,
10,
"mov dword ptr [esi + 0xfc], 0"
],
[
1867976517,
3,
"mov edi, dword ptr [esi + 0x30]"
],
[
1867976520,
2,
"test edi, edi"
],
[
1867976522,
2,
"jne 0x6f570f55"
],
[
1867976524,
2,
"mov ecx, esi"
],
[
1867976526,
5,
"call 0x6f038ae0"
],
[
1867976531,
2,
"mov edi, eax"
],
[
1867976533,
2,
"push 0x12"
],
[
1867976535,
2,
"mov ecx, edi"
],
[
1867976537,
5,
"call 0x6f6776c0"
],
[
1867976542,
7,
"test dword ptr [edi + 0x5c], 0x100"
],
[
1867976549,
2,
"jne 0x6f570f7b"
],
[
1867976551,
2,
"mov eax, dword ptr [edi]"
],
[
1867976553,
2,
"mov ecx, edi"
],
[
1867976555,
2,
"push 1"
],
[
1867976557,
2,
"push 0"
],
[
1867976559,
2,
"push 4"
],
[
1867976561,
6,
"mov eax, dword ptr [eax + 0x8c]"
],
[
1867976567,
2,
"call eax"
],
[
1867976569,
2,
"fstp st(0)"
],
[
1867976571,
2,
"push 1"
],
[
1867976573,
2,
"mov ecx, edi"
],
[
1867976575,
5,
"call 0x6f471600"
],
[
1867976580,
2,
"push 0"
],
[
1867976582,
2,
"push 0"
],
[
1867976584,
2,
"push 0"
],
[
1867976586,
2,
"push 0"
],
[
1867976588,
2,
"mov ecx, edi"
],
[
1867976590,
5,
"call 0x6f46f180"
],
[
1867976595,
4,
"test byte ptr [esi + 0x22], 1"
],
[
1867976599,
2,
"je 0x6f570fce"
],
[
1867976601,
6,
"mov ecx, dword ptr [edi + 0x1f0]"
],
[
1867976607,
6,
"mov ebx, dword ptr [edi + 0x1f8]"
],
[
1867976613,
2,
"test ecx, ecx"
],
[
1867976615,
2,
"je 0x6f570fb2"
],
[
1867976617,
2,
"push 1"
],
[
1867976619,
2,
"push 0"
],
[
1867976621,
5,
"call 0x6f3e9fa0"
],
[
1867976626,
2,
"test ebx, ebx"
],
[
1867976628,
2,
"je 0x6f57101c"
],
[
1867976630,
2,
"push 1"
],
[
1867976632,
2,
"push 0"
],
[
1867976634,
2,
"mov ecx, ebx"
],
[
1867976636,
5,
"call 0x6f3e9fa0"
],
[
1867976641,
2,
"push 1"
],
[
1867976643,
2,
"push 0"
],
[
1867976645,
2,
"mov ecx, ebx"
],
[
1867976647,
5,
"call 0x6f52eef0"
],
[
1867976652,
2,
"jmp 0x6f57101c"
],
[
1867976654,
2,
"push 1"
],
[
1867976656,
2,
"push 1"
],
[
1867976658,
2,
"push 0"
],
[
1867976660,
2,
"push 1"
],
[
1867976662,
5,
"push 0x416d696d"
],
[
1867976667,
2,
"mov ecx, edi"
],
[
1867976669,
5,
"call 0x6f46f440"
],
[
1867976674,
2,
"push 1"
],
[
1867976676,
2,
"push 1"
],
[
1867976678,
2,
"push 0"
],
[
1867976680,
2,
"push 0"
],
[
1867976682,
5,
"push 0x41646574"
],
[
1867976687,
2,
"mov ecx, edi"
],
[
1867976689,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1867976692,
5,
"call 0x6f46f440"
],
[
1867976697,
2,
"mov ebx, eax"
],
[
1867976699,
3,
"mov eax, dword ptr [ebp - 4]"
],
[
1867976702,
2,
"test eax, eax"
],
[
1867976704,
2,
"je 0x6f57100d"
],
[
1867976706,
2,
"push 1"
],
[
1867976708,
2,
"push 0"
],
[
1867976710,
2,
"mov ecx, eax"
],
[
1867976712,
5,
"call 0x6f3e9fa0"
],
[
1867976717,
2,
"test ebx, ebx"
],
[
1867976719,
2,
"je 0x6f57101c"
],
[
1867976721,
2,
"push 1"
],
[
1867976723,
2,
"push 0"
],
[
1867976725,
2,
"mov ecx, ebx"
],
[
1867976727,
5,
"call 0x6f3e9fa0"
],
[
1867976732,
2,
"push 0"
],
[
1867976734,
2,
"mov ecx, edi"
],
[
1867976736,
5,
"call 0x6f46f290"
],
[
1867976741,
2,
"push 0"
],
[
1867976743,
2,
"mov ecx, edi"
],
[
1867976745,
5,
"call 0x6f46f270"
],
[
1867976750,
2,
"push 1"
],
[
1867976752,
2,
"push 0"
],
[
1867976754,
2,
"mov ecx, esi"
],
[
1867976756,
5,
"call 0x6f3e9fa0"
],
[
1867976761,
3,
"dec dword ptr [esi + 0x40]"
],
[
1867976764,
2,
"mov ecx, esi"
],
[
1867976766,
5,
"call 0x6f3e4860"
],
[
1867976771,
2,
"mov eax, dword ptr [esi]"
],
[
1867976773,
2,
"mov ecx, esi"
],
[
1867976775,
6,
"call dword ptr [eax + 0x318]"
],
[
1867976781,
1,
"push eax"
],
[
1867976782,
2,
"mov ecx, edi"
],
[
1867976784,
5,
"call 0x6f673ae0"
],
[
1867976789,
4,
"test byte ptr [esi + 0x20], 2"
],
[
1867976793,
2,
"je 0x6f5710c2"
],
[
1867976795,
2,
"push 1"
],
[
1867976797,
2,
"push 1"
],
[
1867976799,
2,
"push 0"
],
[
1867976801,
2,
"push 0"
],
[
1867976803,
5,
"push 0x414f6d69"
],
[
1867976808,
2,
"mov ecx, edi"
],
[
1867976810,
5,
"call 0x6f46f440"
],
[
1867976815,
2,
"mov ebx, eax"
],
[
1867976817,
2,
"test ebx, ebx"
],
[
1867976819,
2,
"je 0x6f5710c2"
],
[
1867976821,
2,
"mov edx, dword ptr [ebx]"
],
[
1867976823,
2,
"mov ecx, ebx"
],
[
1867976825,
2,
"push 1"
],
[
1867976827,
6,
"call dword ptr [edx + 0x3d8]"
],
[
1867976833,
2,
"test eax, eax"
],
[
1867976835,
2,
"je 0x6f5710c2"
],
[
1867976837,
2,
"mov eax, dword ptr [edi]"
],
[
1867976839,
2,
"mov ecx, edi"
],
[
1867976841,
6,
"call dword ptr [eax + 0xec]"
],
[
1867976847,
2,
"mov edx, dword ptr [ebx]"
],
[
1867976849,
2,
"mov ecx, ebx"
],
[
1867976851,
2,
"push 1"
],
[
1867976853,
2,
"push 1"
],
[
1867976855,
2,
"mov esi, eax"
],
[
1867976857,
6,
"call dword ptr [edx + 0xa0]"
],
[
1867976863,
2,
"mov edx, dword ptr [ebx]"
],
[
1867976865,
2,
"mov ecx, ebx"
],
[
1867976867,
1,
"push eax"
],
[
1867976868,
6,
"call dword ptr [edx + 0x310]"
],
[
1867976874,
2,
"mov edx, esi"
],
[
1867976876,
2,
"mov ecx, eax"
],
[
1867976878,
5,
"call 0x6f673200"
],
[
1867976883,
1,
"push eax"
],
[
1867976884,
2,
"mov ecx, edi"
],
[
1867976886,
5,
"call 0x6f662bf0"
],
[
1867976891,
2,
"mov ecx, edi"
],
[
1867976893,
5,
"call 0x6f675d20"
],
[
1867976898,
1,
"pop edi"
],
[
1867976899,
1,
"pop esi"
],
[
1867976900,
1,
"pop ebx"
],
[
1867976901,
2,
"mov esp, ebp"
],
[
1867976903,
1,
"pop ebp"
],
[
1867976904,
1,
"ret"
]
],
"term": "ret",
"r624_join": true,
"out_calls": [
[
1867976502,
"0x6f0434f0"
],
[
1867976526,
"0x6f038ae0"
],
[
1867976537,
"0x6f6776c0"
],
[
1867976575,
"0x6f471600"
],
[
1867976590,
"0x6f46f180"
],
[
1867976621,
"0x6f3e9fa0"
],
[
1867976636,
"0x6f3e9fa0"
],
[
1867976647,
"0x6f52eef0"
],
[
1867976669,
"0x6f46f440"
],
[
1867976692,
"0x6f46f440"
],
[
1867976712,
"0x6f3e9fa0"
],
[
1867976727,
"0x6f3e9fa0"
],
[
1867976736,
"0x6f46f290"
],
[
1867976745,
"0x6f46f270"
],
[
1867976756,
"0x6f3e9fa0"
],
[
1867976766,
"0x6f3e4860"
],
[
1867976784,
"0x6f673ae0"
],
[
1867976810,
"0x6f46f440"
],
[
1867976878,
"0x6f673200"
],
[
1867976886,
"0x6f662bf0"
],
[
1867976893,
"0x6f675d20"
]
],
"vt_calls": [
[
1867976567,
"call eax"
],
[
1867976775,
"call dword ptr [eax + 0x318]"
],
[
1867976827,
"call dword ptr [edx + 0x3d8]"
],
[
1867976841,
"call dword ptr [eax + 0xec]"
],
[
1867976857,
"call dword ptr [edx + 0xa0]"
],
[
1867976868,
"call dword ptr [edx + 0x310]"
]
]
},
"0x6f587750": {
"start": 1868068688,
"end": 1868069115,
"bytes": 427,
"insns": 154,
"boundary": "ret+cc(5)",
"sha": "3ceb6fa5b273f60107199750d1bd4ed50599f1af2330fb90a49947420963475d",
"head8": "558bec8b450883ec",
"seq": [
[
1868068688,
1,
"push ebp"
],
[
1868068689,
2,
"mov ebp, esp"
],
[
1868068691,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1868068694,
3,
"sub esp, 0x38"
],
[
1868068697,
7,
"cmp dword ptr [eax + 8], 0xd01c3"
],
[
1868068704,
1,
"push edi"
],
[
1868068705,
2,
"mov edi, ecx"
],
[
1868068707,
2,
"je 0x6f587772"
],
[
1868068709,
1,
"push eax"
],
[
1868068710,
5,
"call 0x6f4065e0"
],
[
1868068715,
1,
"pop edi"
],
[
1868068716,
2,
"mov esp, ebp"
],
[
1868068718,
1,
"pop ebp"
],
[
1868068719,
3,
"ret 4"
],
[
1868068722,
1,
"push ebx"
],
[
1868068723,
3,
"mov ebx, dword ptr [edi + 0x30]"
],
[
1868068726,
2,
"test ebx, ebx"
],
[
1868068728,
2,
"jne 0x6f587781"
],
[
1868068730,
5,
"call 0x6f038ae0"
],
[
1868068735,
2,
"mov ebx, eax"
],
[
1868068737,
1,
"push esi"
],
[
1868068738,
3,
"mov esi, dword ptr [edi + 0x50]"
],
[
1868068741,
3,
"lea eax, [ebp - 4]"
],
[
1868068744,
1,
"push esi"
],
[
1868068745,
1,
"push eax"
],
[
1868068746,
2,
"mov ecx, edi"
],
[
1868068748,
3,
"mov dword ptr [ebp + 8], esi"
],
[
1868068751,
5,
"call 0x6f3f78b0"
],
[
1868068756,
1,
"push esi"
],
[
1868068757,
3,
"lea eax, [ebp - 0xc]"
],
[
1868068760,
2,
"mov ecx, edi"
],
[
1868068762,
1,
"push eax"
],
[
1868068763,
5,
"call 0x6f3f7470"
],
[
1868068768,
3,
"lea eax, [ebp - 0x38]"
],
[
1868068771,
2,
"mov ecx, ebx"
],
[
1868068773,
1,
"push eax"
],
[
1868068774,
2,
"mov eax, dword ptr [ebx]"
],
[
1868068776,
6,
"call dword ptr [eax + 0xb8]"
],
[
1868068782,
2,
"mov ecx, eax"
],
[
1868068784,
5,
"call 0x6f03b720"
],
[
1868068789,
3,
"mov eax, dword ptr [ebp - 0x38]"
],
[
1868068792,
2,
"xor esi, esi"
],
[
1868068794,
2,
"push 1"
],
[
1868068796,
2,
"push 1"
],
[
1868068798,
3,
"mov dword ptr [ebp - 0x20], eax"
],
[
1868068801,
3,
"mov eax, dword ptr [ebp - 0x34]"
],
[
1868068804,
1,
"push esi"
],
[
1868068805,
3,
"mov dword ptr [ebp - 0x1c], eax"
],
[
1868068808,
3,
"mov eax, dword ptr [ebp - 0x30]"
],
[
1868068811,
1,
"push esi"
],
[
1868068812,
3,
"mov dword ptr [ebp - 0x18], eax"
],
[
1868068815,
7,
"mov dword ptr [ebp - 0x24], 0"
],
[
1868068822,
7,
"mov dword ptr [ebp - 0x28], 0"
],
[
1868068829,
7,
"mov dword ptr [ebp - 0x2c], 0"
],
[
1868068836,
5,
"call 0x6f3f8250"
],
[
1868068841,
1,
"push eax"
],
[
1868068842,
2,
"mov ecx, ebx"
],
[
1868068844,
5,
"call 0x6f46f440"
],
[
1868068849,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1868068852,
2,
"test eax, eax"
],
[
1868068854,
2,
"je 0x6f58780d"
],
[
1868068856,
3,
"lea ecx, [ebp - 0x2c]"
],
[
1868068859,
1,
"push ecx"
],
[
1868068860,
2,
"mov ecx, eax"
],
[
1868068862,
5,
"call 0x6f3f9f00"
],
[
1868068867,
2,
"test eax, eax"
],
[
1868068869,
3,
"lea ecx, [ebp - 0x2c]"
],
[
1868068872,
3,
"cmove ecx, esi"
],
[
1868068875,
2,
"mov esi, ecx"
],
[
1868068877,
2,
"push 0"
],
[
1868068879,
1,
"push esi"
],
[
1868068880,
3,
"mov esi, dword ptr [ebp + 8]"
],
[
1868068883,
3,
"lea eax, [ebp - 0x20]"
],
[
1868068886,
1,
"push eax"
],
[
1868068887,
1,
"push esi"
],
[
1868068888,
2,
"mov ecx, edi"
],
[
1868068890,
5,
"call 0x6f3fad70"
],
[
1868068895,
2,
"mov edx, eax"
],
[
1868068897,
2,
"mov ecx, ebx"
],
[
1868068899,
5,
"call 0x6f650cb0"
],
[
1868068904,
2,
"test eax, eax"
],
[
1868068906,
6,
"je 0x6f5878ed"
],
[
1868068912,
5,
"movss xmm0, dword ptr [ebp - 4]"
],
[
1868068917,
7,
"ucomiss xmm0, dword ptr [0x6fbb81d4]"
],
[
1868068924,
7,
"mov dword ptr [ebp + 8], 1"
],
[
1868068931,
1,
"lahf"
],
[
1868068932,
3,
"test ah, 0x44"
],
[
1868068935,
2,
"jp 0x6f587850"
],
[
1868068937,
7,
"mov dword ptr [ebp + 8], 0"
],
[
1868068944,
3,
"lea ecx, [ebp - 0x14]"
],
[
1868068947,
5,
"call 0x6f20a720"
],
[
1868068952,
5,
"push 0x6fb5943c"
],
[
1868068957,
2,
"mov edx, eax"
],
[
1868068959,
3,
"lea ecx, [ebp - 8]"
],
[
1868068962,
5,
"call 0x6f0527e0"
],
[
1868068967,
4,
"cmp byte ptr [ebp + 8], 0"
],
[
1868068971,
5,
"mov ecx, 2"
],
[
1868068976,
2,
"push -1"
],
[
1868068978,
2,
"push 1"
],
[
1868068980,
5,
"mov eax, 0x502"
],
[
1868068985,
3,
"cmovne eax, ecx"
],
[
1868068988,
2,
"mov ecx, edi"
],
[
1868068990,
1,
"push eax"
],
[
1868068991,
3,
"lea eax, [ebp - 8]"
],
[
1868068994,
1,
"push eax"
],
[
1868068995,
3,
"lea eax, [ebp - 0x1c]"
],
[
1868068998,
1,
"push eax"
],
[
1868068999,
3,
"lea eax, [ebp - 0x20]"
],
[
1868069002,
1,
"push eax"
],
[
1868069003,
1,
"push esi"
],
[
1868069004,
5,
"call 0x6f3fad70"
],
[
1868069009,
2,
"mov edx, dword ptr [ebx]"
],
[
1868069011,
2,
"mov ecx, ebx"
],
[
1868069013,
2,
"mov esi, eax"
],
[
1868069015,
6,
"call dword ptr [edx + 0xec]"
],
[
1868069021,
2,
"mov edx, esi"
],
[
1868069023,
2,
"mov ecx, eax"
],
[
1868069025,
5,
"call 0x6f65a140"
],
[
1868069030,
2,
"mov esi, eax"
],
[
1868069032,
2,
"test esi, esi"
],
[
1868069034,
2,
"je 0x6f5878ed"
],
[
1868069036,
2,
"mov eax, dword ptr [edi]"
],
[
1868069038,
3,
"lea ecx, [ebp - 0xc]"
],
[
1868069041,
1,
"push ecx"
],
[
1868069042,
3,
"lea ecx, [ebp - 4]"
],
[
1868069045,
1,
"push ecx"
],
[
1868069046,
1,
"push esi"
],
[
1868069047,
2,
"mov ecx, edi"
],
[
1868069049,
6,
"call dword ptr [eax + 0x348]"
],
[
1868069055,
2,
"push 1"
],
[
1868069057,
2,
"push 1"
],
[
1868069059,
2,
"push 0"
],
[
1868069061,
2,
"push 0"
],
[
1868069063,
5,
"call 0x6f4f7ac0"
],
[
1868069068,
1,
"push eax"
],
[
1868069069,
2,
"mov ecx, esi"
],
[
1868069071,
5,
"call 0x6f46f440"
],
[
1868069076,
2,
"test eax, eax"
],
[
1868069078,
2,
"je 0x6f5878e0"
],
[
1868069080,
1,
"push ebx"
],
[
1868069081,
2,
"mov ecx, eax"
],
[
1868069083,
5,
"call 0x6f5903c0"
],
[
1868069088,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1868069091,
2,
"test ecx, ecx"
],
[
1868069093,
2,
"je 0x6f5878ed"
],
[
1868069095,
1,
"push esi"
],
[
1868069096,
5,
"call 0x6f40bfe0"
],
[
1868069101,
1,
"pop esi"
],
[
1868069102,
1,
"pop ebx"
],
[
1868069103,
5,
"mov eax, 1"
],
[
1868069108,
1,
"pop edi"
],
[
1868069109,
2,
"mov esp, ebp"
],
[
1868069111,
1,
"pop ebp"
],
[
1868069112,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1868068710,
"0x6f4065e0"
],
[
1868068730,
"0x6f038ae0"
],
[
1868068751,
"0x6f3f78b0"
],
[
1868068763,
"0x6f3f7470"
],
[
1868068784,
"0x6f03b720"
],
[
1868068836,
"0x6f3f8250"
],
[
1868068844,
"0x6f46f440"
],
[
1868068862,
"0x6f3f9f00"
],
[
1868068890,
"0x6f3fad70"
],
[
1868068899,
"0x6f650cb0"
],
[
1868068947,
"0x6f20a720"
],
[
1868068962,
"0x6f0527e0"
],
[
1868069004,
"0x6f3fad70"
],
[
1868069025,
"0x6f65a140"
],
[
1868069063,
"0x6f4f7ac0"
],
[
1868069071,
"0x6f46f440"
],
[
1868069083,
"0x6f5903c0"
],
[
1868069096,
"0x6f40bfe0"
]
],
"vt_calls": [
[
1868068776,
"call dword ptr [eax + 0xb8]"
],
[
1868069015,
"call dword ptr [edx + 0xec]"
],
[
1868069049,
"call dword ptr [eax + 0x348]"
]
]
},
"0x6f588800": {
"start": 1868072960,
"end": 1868073449,
"bytes": 489,
"insns": 166,
"boundary": "ret+cc(7)",
"sha": "4438f44da95e43ed437c989de9280357d54fce6a5d3ac2b30718bfca14a63be9",
"head8": "558bec8b450883ec",
"seq": [
[
1868072960,
1,
"push ebp"
],
[
1868072961,
2,
"mov ebp, esp"
],
[
1868072963,
3,
"mov eax, dword ptr [ebp + 8]"
],
[
1868072966,
3,
"sub esp, 0x54"
],
[
1868072969,
7,
"cmp dword ptr [eax + 8], 0xd01c3"
],
[
1868072976,
1,
"push ebx"
],
[
1868072977,
2,
"mov ebx, ecx"
],
[
1868072979,
2,
"je 0x6f588822"
],
[
1868072981,
1,
"push eax"
],
[
1868072982,
5,
"call 0x6f513c00"
],
[
1868072987,
1,
"pop ebx"
],
[
1868072988,
2,
"mov esp, ebp"
],
[
1868072990,
1,
"pop ebp"
],
[
1868072991,
3,
"ret 4"
],
[
1868072994,
1,
"push edi"
],
[
1868072995,
3,
"mov edi, dword ptr [ebx + 0x30]"
],
[
1868072998,
2,
"test edi, edi"
],
[
1868073000,
2,
"jne 0x6f588831"
],
[
1868073002,
5,
"call 0x6f038ae0"
],
[
1868073007,
2,
"mov edi, eax"
],
[
1868073009,
6,
"mov ecx, dword ptr [ebx + 0xdc]"
],
[
1868073015,
3,
"lea eax, [ebp - 0x34]"
],
[
1868073018,
2,
"mov edx, dword ptr [edi]"
],
[
1868073020,
1,
"push esi"
],
[
1868073021,
3,
"mov dword ptr [ebp + 8], ecx"
],
[
1868073024,
2,
"mov ecx, edi"
],
[
1868073026,
1,
"push eax"
],
[
1868073027,
6,
"call dword ptr [edx + 0xb8]"
],
[
1868073033,
2,
"mov ecx, eax"
],
[
1868073035,
5,
"call 0x6f03b720"
],
[
1868073040,
3,
"mov eax, dword ptr [ebp - 0x34]"
],
[
1868073043,
2,
"xor esi, esi"
],
[
1868073045,
2,
"push 1"
],
[
1868073047,
2,
"push 1"
],
[
1868073049,
3,
"mov dword ptr [ebp - 0x1c], eax"
],
[
1868073052,
3,
"mov eax, dword ptr [ebp - 0x30]"
],
[
1868073055,
1,
"push esi"
],
[
1868073056,
3,
"mov dword ptr [ebp - 0x18], eax"
],
[
1868073059,
3,
"mov eax, dword ptr [ebp - 0x2c]"
],
[
1868073062,
1,
"push esi"
],
[
1868073063,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1868073066,
7,
"mov dword ptr [ebp - 0x20], 0"
],
[
1868073073,
7,
"mov dword ptr [ebp - 0x24], 0"
],
[
1868073080,
7,
"mov dword ptr [ebp - 0x28], 0"
],
[
1868073087,
5,
"call 0x6f3f8250"
],
[
1868073092,
1,
"push eax"
],
[
1868073093,
2,
"mov ecx, edi"
],
[
1868073095,
5,
"call 0x6f46f440"
],
[
1868073100,
3,
"mov dword ptr [ebp - 0xc], eax"
],
[
1868073103,
2,
"test eax, eax"
],
[
1868073105,
2,
"je 0x6f5888a8"
],
[
1868073107,
3,
"lea ecx, [ebp - 0x28]"
],
[
1868073110,
1,
"push ecx"
],
[
1868073111,
2,
"mov ecx, eax"
],
[
1868073113,
5,
"call 0x6f3f9f00"
],
[
1868073118,
2,
"test eax, eax"
],
[
1868073120,
3,
"lea ecx, [ebp - 0x28]"
],
[
1868073123,
3,
"cmove ecx, esi"
],
[
1868073126,
2,
"mov esi, ecx"
],
[
1868073128,
6,
"mov edx, dword ptr [ebx + 0xd4]"
],
[
1868073134,
3,
"lea eax, [ebp - 0x1c]"
],
[
1868073137,
2,
"push 0"
],
[
1868073139,
1,
"push esi"
],
[
1868073140,
1,
"push eax"
],
[
1868073141,
2,
"mov ecx, edi"
],
[
1868073143,
5,
"call 0x6f650cb0"
],
[
1868073148,
2,
"test eax, eax"
],
[
1868073150,
6,
"je 0x6f5889db"
],
[
1868073156,
5,
"movss xmm0, dword ptr [ebp + 8]"
],
[
1868073161,
7,
"ucomiss xmm0, dword ptr [0x6fbb81d4]"
],
[
1868073168,
7,
"mov dword ptr [ebp + 8], 1"
],
[
1868073175,
1,
"lahf"
],
[
1868073176,
3,
"test ah, 0x44"
],
[
1868073179,
2,
"jp 0x6f5888e4"
],
[
1868073181,
7,
"mov dword ptr [ebp + 8], 0"
],
[
1868073188,
3,
"lea ecx, [ebp - 0x10]"
],
[
1868073191,
5,
"call 0x6f20a720"
],
[
1868073196,
5,
"push 0x6fb5943c"
],
[
1868073201,
2,
"mov edx, eax"
],
[
1868073203,
3,
"lea ecx, [ebp - 4]"
],
[
1868073206,
5,
"call 0x6f0527e0"
],
[
1868073211,
4,
"cmp byte ptr [ebp + 8], 0"
],
[
1868073215,
5,
"mov ecx, 2"
],
[
1868073220,
6,
"mov esi, dword ptr [ebx + 0xd4]"
],
[
1868073226,
5,
"mov eax, 0x502"
],
[
1868073231,
2,
"push -1"
],
[
1868073233,
3,
"cmovne eax, ecx"
],
[
1868073236,
2,
"mov ecx, edi"
],
[
1868073238,
2,
"push 1"
],
[
1868073240,
1,
"push eax"
],
[
1868073241,
3,
"lea eax, [ebp - 4]"
],
[
1868073244,
1,
"push eax"
],
[
1868073245,
3,
"lea eax, [ebp - 0x18]"
],
[
1868073248,
1,
"push eax"
],
[
1868073249,
3,
"lea eax, [ebp - 0x1c]"
],
[
1868073252,
1,
"push eax"
],
[
1868073253,
2,
"mov eax, dword ptr [edi]"
],
[
1868073255,
6,
"call dword ptr [eax + 0xec]"
],
[
1868073261,
2,
"mov edx, esi"
],
[
1868073263,
2,
"mov ecx, eax"
],
[
1868073265,
5,
"call 0x6f65a140"
],
[
1868073270,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1868073273,
2,
"test eax, eax"
],
[
1868073275,
6,
"je 0x6f5889db"
],
[
1868073281,
2,
"mov ecx, eax"
],
[
1868073283,
5,
"call 0x6f673710"
],
[
1868073288,
2,
"push 0"
],
[
1868073290,
1,
"push ebx"
],
[
1868073291,
3,
"lea ecx, [ebp - 0x54]"
],
[
1868073294,
5,
"call 0x6f3cdc00"
],
[
1868073299,
6,
"mov eax, dword ptr [ebx + 0xdc]"
],
[
1868073305,
3,
"mov dword ptr [ebp - 0x3c], eax"
],
[
1868073308,
3,
"mov dword ptr [ebp - 0x38], eax"
],
[
1868073311,
6,
"mov eax, dword ptr [ebx + 0xe0]"
],
[
1868073317,
3,
"mov dword ptr [ebp - 0x54], eax"
],
[
1868073320,
5,
"call 0x6f54f080"
],
[
1868073325,
2,
"mov esi, eax"
],
[
1868073327,
3,
"lea eax, [ebp - 0x54]"
],
[
1868073330,
1,
"push eax"
],
[
1868073331,
2,
"mov ecx, esi"
],
[
1868073333,
2,
"mov edx, dword ptr [esi]"
],
[
1868073335,
6,
"call dword ptr [edx + 0x324]"
],
[
1868073341,
6,
"mov ecx, dword ptr [ebx + 0xf0]"
],
[
1868073347,
3,
"lea eax, [ebp + 8]"
],
[
1868073350,
2,
"mov edx, dword ptr [esi]"
],
[
1868073352,
3,
"mov ebx, dword ptr [ebp - 8]"
],
[
1868073355,
1,
"push eax"
],
[
1868073356,
3,
"lea eax, [ebp - 0x18]"
],
[
1868073359,
3,
"mov dword ptr [ebp + 8], ecx"
],
[
1868073362,
1,
"push eax"
],
[
1868073363,
3,
"lea eax, [ebp - 0x1c]"
],
[
1868073366,
2,
"mov ecx, esi"
],
[
1868073368,
1,
"push eax"
],
[
1868073369,
1,
"push edi"
],
[
1868073370,
3,
"lea eax, [ebp - 0x3c]"
],
[
1868073373,
1,
"push eax"
],
[
1868073374,
1,
"push ebx"
],
[
1868073375,
6,
"call dword ptr [edx + 0x364]"
],
[
1868073381,
1,
"push esi"
],
[
1868073382,
2,
"mov ecx, ebx"
],
[
1868073384,
5,
"call 0x6f46e090"
],
[
1868073389,
2,
"push 1"
],
[
1868073391,
2,
"push 1"
],
[
1868073393,
2,
"push 0"
],
[
1868073395,
2,
"push 0"
],
[
1868073397,
5,
"call 0x6f4f7ac0"
],
[
1868073402,
1,
"push eax"
],
[
1868073403,
2,
"mov ecx, ebx"
],
[
1868073405,
5,
"call 0x6f46f440"
],
[
1868073410,
2,
"test eax, eax"
],
[
1868073412,
2,
"je 0x6f5889ce"
],
[
1868073414,
1,
"push edi"
],
[
1868073415,
2,
"mov ecx, eax"
],
[
1868073417,
5,
"call 0x6f5903c0"
],
[
1868073422,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1868073425,
2,
"test ecx, ecx"
],
[
1868073427,
2,
"je 0x6f5889db"
],
[
1868073429,
1,
"push ebx"
],
[
1868073430,
5,
"call 0x6f40bfe0"
],
[
1868073435,
1,
"pop esi"
],
[
1868073436,
1,
"pop edi"
],
[
1868073437,
5,
"mov eax, 1"
],
[
1868073442,
1,
"pop ebx"
],
[
1868073443,
2,
"mov esp, ebp"
],
[
1868073445,
1,
"pop ebp"
],
[
1868073446,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1868072982,
"0x6f513c00"
],
[
1868073002,
"0x6f038ae0"
],
[
1868073035,
"0x6f03b720"
],
[
1868073087,
"0x6f3f8250"
],
[
1868073095,
"0x6f46f440"
],
[
1868073113,
"0x6f3f9f00"
],
[
1868073143,
"0x6f650cb0"
],
[
1868073191,
"0x6f20a720"
],
[
1868073206,
"0x6f0527e0"
],
[
1868073265,
"0x6f65a140"
],
[
1868073283,
"0x6f673710"
],
[
1868073294,
"0x6f3cdc00"
],
[
1868073320,
"0x6f54f080"
],
[
1868073384,
"0x6f46e090"
],
[
1868073397,
"0x6f4f7ac0"
],
[
1868073405,
"0x6f46f440"
],
[
1868073417,
"0x6f5903c0"
],
[
1868073430,
"0x6f40bfe0"
]
],
"vt_calls": [
[
1868073027,
"call dword ptr [edx + 0xb8]"
],
[
1868073255,
"call dword ptr [eax + 0xec]"
],
[
1868073335,
"call dword ptr [edx + 0x324]"
],
[
1868073375,
"call dword ptr [edx + 0x364]"
]
]
},
"0x6f5bb9a0": {
"start": 1868282272,
"end": 1868282344,
"bytes": 72,
"insns": 28,
"boundary": "ret+cc(8)",
"sha": "a120b4d6cce0f230d4d33840e060bf3aeb4b26b75a81d538b7931bf611753f6c",
"head8": "568bf1578b7e3085",
"seq": [
[
1868282272,
1,
"push esi"
],
[
1868282273,
2,
"mov esi, ecx"
],
[
1868282275,
1,
"push edi"
],
[
1868282276,
3,
"mov edi, dword ptr [esi + 0x30]"
],
[
1868282279,
2,
"test edi, edi"
],
[
1868282281,
2,
"jne 0x6f5bb9b2"
],
[
1868282283,
5,
"call 0x6f038ae0"
],
[
1868282288,
2,
"mov edi, eax"
],
[
1868282290,
7,
"and dword ptr [esi + 0x20], 0xfffffdff"
],
[
1868282297,
2,
"mov ecx, edi"
],
[
1868282299,
2,
"push 0"
],
[
1868282301,
2,
"push 0"
],
[
1868282303,
2,
"push 0"
],
[
1868282305,
2,
"push 0"
],
[
1868282307,
5,
"call 0x6f46f180"
],
[
1868282312,
2,
"push 0"
],
[
1868282314,
2,
"mov ecx, edi"
],
[
1868282316,
5,
"call 0x6f46f290"
],
[
1868282321,
2,
"push 0"
],
[
1868282323,
2,
"mov ecx, edi"
],
[
1868282325,
5,
"call 0x6f46f270"
],
[
1868282330,
2,
"push 1"
],
[
1868282332,
2,
"push 0"
],
[
1868282334,
2,
"mov ecx, esi"
],
[
1868282336,
5,
"call 0x6f3e9fa0"
],
[
1868282341,
1,
"pop edi"
],
[
1868282342,
1,
"pop esi"
],
[
1868282343,
1,
"ret"
]
],
"term": "ret",
"r624_join": true,
"out_calls": [
[
1868282283,
"0x6f038ae0"
],
[
1868282307,
"0x6f46f180"
],
[
1868282316,
"0x6f46f290"
],
[
1868282325,
"0x6f46f270"
],
[
1868282336,
"0x6f3e9fa0"
]
],
"vt_calls": []
},
"0x6f5caaf0": {
"start": 1868344048,
"end": 1868344339,
"bytes": 291,
"insns": 94,
"boundary": "ret+cc(12)",
"sha": "e94044340f3d674fcc2ad8ba7ec7c0cac5cfcd0e0a1d14df6ad005f04e9d729b",
"head8": "558bec53568b750c",
"seq": [
[
1868344048,
1,
"push ebp"
],
[
1868344049,
2,
"mov ebp, esp"
],
[
1868344051,
1,
"push ebx"
],
[
1868344052,
1,
"push esi"
],
[
1868344053,
3,
"mov esi, dword ptr [ebp + 0xc]"
],
[
1868344056,
2,
"mov ebx, ecx"
],
[
1868344058,
1,
"push edi"
],
[
1868344059,
3,
"mov edi, dword ptr [ebp + 8]"
],
[
1868344062,
2,
"push 1"
],
[
1868344064,
3,
"push dword ptr [ebp + 0x14]"
],
[
1868344067,
3,
"push dword ptr [ebp + 0x10]"
],
[
1868344070,
1,
"push esi"
],
[
1868344071,
1,
"push edi"
],
[
1868344072,
5,
"call 0x6f512980"
],
[
1868344077,
2,
"mov eax, dword ptr [esi]"
],
[
1868344079,
2,
"mov ecx, esi"
],
[
1868344081,
6,
"call dword ptr [eax + 0xec]"
],
[
1868344087,
6,
"mov dword ptr [ebx + 0x104], eax"
],
[
1868344093,
7,
"test dword ptr [edi + 0x20], 0x40000000"
],
[
1868344100,
2,
"je 0x6f5cab2f"
],
[
1868344102,
2,
"push 0"
],
[
1868344104,
2,
"mov ecx, edi"
],
[
1868344106,
5,
"call 0x6f662cc0"
],
[
1868344111,
2,
"push 0"
],
[
1868344113,
2,
"push 0"
],
[
1868344115,
2,
"push 1"
],
[
1868344117,
2,
"push 0"
],
[
1868344119,
2,
"mov ecx, edi"
],
[
1868344121,
5,
"call 0x6f46f180"
],
[
1868344126,
2,
"push 0"
],
[
1868344128,
2,
"push 0"
],
[
1868344130,
2,
"push 0"
],
[
1868344132,
2,
"push 0"
],
[
1868344134,
2,
"mov ecx, edi"
],
[
1868344136,
5,
"call 0x6f46f180"
],
[
1868344141,
7,
"or dword ptr [ebx + 0x20], 0x200"
],
[
1868344148,
2,
"mov ecx, edi"
],
[
1868344150,
2,
"push 0"
],
[
1868344152,
5,
"call 0x6f46f270"
],
[
1868344157,
7,
"or dword ptr [ebx + 0x20], 0x400"
],
[
1868344164,
6,
"mov ecx, dword ptr [edi + 0x1ec]"
],
[
1868344170,
2,
"test ecx, ecx"
],
[
1868344172,
2,
"je 0x6f5cab73"
],
[
1868344174,
5,
"call 0x6f5dd040"
],
[
1868344179,
2,
"xor edx, edx"
],
[
1868344181,
2,
"mov ecx, edi"
],
[
1868344183,
5,
"call 0x6f5bb8f0"
],
[
1868344188,
2,
"push -1"
],
[
1868344190,
6,
"push dword ptr [ebx + 0x104]"
],
[
1868344196,
2,
"mov ecx, edi"
],
[
1868344198,
5,
"call 0x6f66b260"
],
[
1868344203,
6,
"mov eax, dword ptr [edi + 0x210]"
],
[
1868344209,
8,
"movss xmm1, dword ptr [0x6fbb81d4]"
],
[
1868344217,
3,
"mov dword ptr [ebp + 0x14], eax"
],
[
1868344220,
5,
"movss xmm0, dword ptr [ebp + 0x14]"
],
[
1868344225,
3,
"ucomiss xmm0, xmm1"
],
[
1868344228,
1,
"lahf"
],
[
1868344229,
3,
"test ah, 0x44"
],
[
1868344232,
2,
"jnp 0x6f5cac0c"
],
[
1868344234,
3,
"comiss xmm0, xmm1"
],
[
1868344237,
2,
"jbe 0x6f5cabd9"
],
[
1868344239,
7,
"comiss xmm0, dword ptr [0x6fbb8248]"
],
[
1868344246,
2,
"jbe 0x6f5cabd9"
],
[
1868344248,
5,
"push 0x6fbb81dc"
],
[
1868344253,
5,
"push 0x6fbb8248"
],
[
1868344258,
3,
"lea edx, [ebp + 0x14]"
],
[
1868344261,
3,
"lea ecx, [ebp + 0xc]"
],
[
1868344264,
5,
"call 0x6f0528b0"
],
[
1868344269,
2,
"mov edx, eax"
],
[
1868344271,
3,
"lea ecx, [ebp + 8]"
],
[
1868344274,
5,
"call 0x6f052af0"
],
[
1868344279,
2,
"jmp 0x6f5cabe4"
],
[
1868344281,
5,
"mov eax, dword ptr [0x6fbb81d4]"
],
[
1868344286,
3,
"mov dword ptr [ebp + 0x10], eax"
],
[
1868344289,
3,
"lea eax, [ebp + 0x10]"
],
[
1868344292,
2,
"mov eax, dword ptr [eax]"
],
[
1868344294,
2,
"mov ecx, edi"
],
[
1868344296,
3,
"mov dword ptr [ebp + 0x10], eax"
],
[
1868344299,
3,
"lea eax, [ebp + 0x10]"
],
[
1868344302,
1,
"push eax"
],
[
1868344303,
3,
"lea eax, [ebp + 0xc]"
],
[
1868344306,
1,
"push eax"
],
[
1868344307,
5,
"call 0x6f66a080"
],
[
1868344312,
6,
"mov eax, dword ptr [ebx + 0xfc]"
],
[
1868344318,
6,
"lea ecx, [ebx + 0xfc]"
],
[
1868344324,
2,
"push 1"
],
[
1868344326,
3,
"lea edx, [ebp + 0x10]"
],
[
1868344329,
1,
"push edx"
],
[
1868344330,
2,
"call dword ptr [eax]"
],
[
1868344332,
1,
"pop edi"
],
[
1868344333,
1,
"pop esi"
],
[
1868344334,
1,
"pop ebx"
],
[
1868344335,
1,
"pop ebp"
],
[
1868344336,
3,
"ret 0x10"
]
],
"term": "ret 0x10",
"r624_join": true,
"out_calls": [
[
1868344072,
"0x6f512980"
],
[
1868344106,
"0x6f662cc0"
],
[
1868344121,
"0x6f46f180"
],
[
1868344136,
"0x6f46f180"
],
[
1868344152,
"0x6f46f270"
],
[
1868344174,
"0x6f5dd040"
],
[
1868344183,
"0x6f5bb8f0"
],
[
1868344198,
"0x6f66b260"
],
[
1868344264,
"0x6f0528b0"
],
[
1868344274,
"0x6f052af0"
],
[
1868344307,
"0x6f66a080"
]
],
"vt_calls": [
[
1868344081,
"call dword ptr [eax + 0xec]"
],
[
1868344330,
"call dword ptr [eax]"
]
]
},
"0x6f5d2640": {
"start": 1868375616,
"end": 1868375939,
"bytes": 323,
"insns": 116,
"boundary": "ret+cc(12)",
"sha": "edb5715cfd31b2ec44ccb8878e65bc7fa005839cbfd33aede8fcdaeb69481231",
"head8": "558bec8b55088b42",
"seq": [
[
1868375616,
1,
"push ebp"
],
[
1868375617,
2,
"mov ebp, esp"
],
[
1868375619,
3,
"mov edx, dword ptr [ebp + 8]"
],
[
1868375622,
3,
"mov eax, dword ptr [edx + 8]"
],
[
1868375625,
5,
"add eax, 0xfff2fe64"
],
[
1868375630,
3,
"cmp eax, 0x27"
],
[
1868375633,
2,
"ja 0x6f5d26ba"
],
[
1868375635,
7,
"movzx eax, byte ptr [eax + 0x6f5d26d8]"
],
[
1868375642,
7,
"jmp dword ptr [eax*4 + 0x6f5d26c4]"
],
[
1868375649,
5,
"call 0x6f5d7740"
],
[
1868375654,
5,
"mov eax, 1"
],
[
1868375659,
1,
"pop ebp"
],
[
1868375660,
3,
"ret 4"
],
[
1868375663,
5,
"call 0x6f5dac40"
],
[
1868375668,
5,
"mov eax, 1"
],
[
1868375673,
1,
"pop ebp"
],
[
1868375674,
3,
"ret 4"
],
[
1868375677,
5,
"call 0x6f5b3030"
],
[
1868375682,
5,
"mov eax, 1"
],
[
1868375687,
1,
"pop ebp"
],
[
1868375688,
3,
"ret 4"
],
[
1868375691,
4,
"or dword ptr [ecx + 0x20], 8"
],
[
1868375695,
6,
"mov eax, dword ptr [ecx + 0x124]"
],
[
1868375701,
2,
"push 0"
],
[
1868375703,
2,
"push 1"
],
[
1868375705,
1,
"push ecx"
],
[
1868375706,
3,
"mov dword ptr [ebp + 8], eax"
],
[
1868375709,
6,
"add ecx, 0xdc"
],
[
1868375715,
5,
"push 0xd01c3"
],
[
1868375720,
3,
"lea eax, [ebp + 8]"
],
[
1868375723,
1,
"push eax"
],
[
1868375724,
5,
"call 0x6f043700"
],
[
1868375729,
5,
"mov eax, 1"
],
[
1868375734,
1,
"pop ebp"
],
[
1868375735,
3,
"ret 4"
],
[
1868375738,
3,
"mov dword ptr [ebp + 8], edx"
],
[
1868375741,
1,
"pop ebp"
],
[
1868375742,
5,
"jmp 0x6f6bb960"
],
[
1868375747,
1,
"nop"
],
[
1868375748,
2,
"mov esp, dword ptr [esi]"
],
[
1868375750,
1,
"pop ebp"
],
[
1868375751,
1,
"outsd dx, dword ptr [esi]"
],
[
1868375752,
1,
"popal"
],
[
1868375753,
2,
"pop ebp"
],
[
1868375755,
1,
"outsd dx, dword ptr [esi]"
],
[
1868375756,
1,
"outsd dx, dword ptr [esi]"
],
[
1868375757,
2,
"pop ebp"
],
[
1868375759,
1,
"outsd dx, dword ptr [esi]"
],
[
1868375760,
2,
"jge 0x6f5d26f8"
],
[
1868375762,
1,
"pop ebp"
],
[
1868375763,
1,
"outsd dx, dword ptr [esi]"
],
[
1868375764,
5,
"mov edx, 0x6f5d26"
],
[
1868375769,
2,
"add al, 4"
],
[
1868375771,
2,
"add al, 4"
],
[
1868375773,
2,
"add al, 4"
],
[
1868375775,
2,
"add al, 4"
],
[
1868375777,
2,
"add al, 4"
],
[
1868375779,
2,
"add al, 4"
],
[
1868375781,
2,
"add al, 4"
],
[
1868375783,
2,
"add al, 4"
],
[
1868375785,
2,
"add al, 4"
],
[
1868375787,
2,
"add al, 4"
],
[
1868375789,
2,
"add al, 4"
],
[
1868375791,
2,
"add al, 1"
],
[
1868375793,
2,
"add al, 4"
],
[
1868375795,
2,
"add al, 4"
],
[
1868375797,
2,
"add al, 4"
],
[
1868375799,
2,
"add al, 4"
],
[
1868375801,
2,
"add al, 4"
],
[
1868375803,
2,
"add al, 4"
],
[
1868375805,
3,
"add al, byte ptr [ebx + eax]"
],
[
1868375808,
1,
"push ebp"
],
[
1868375809,
2,
"mov ebp, esp"
],
[
1868375811,
1,
"push esi"
],
[
1868375812,
2,
"mov esi, ecx"
],
[
1868375814,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1868375817,
3,
"mov eax, dword ptr [ecx + 8]"
],
[
1868375820,
5,
"cmp eax, 0xd01c1"
],
[
1868375825,
2,
"jne 0x6f5d2746"
],
[
1868375827,
6,
"mov eax, dword ptr [esi + 0xa8]"
],
[
1868375833,
6,
"lea ecx, [esi + 0xa4]"
],
[
1868375839,
2,
"and eax, dword ptr [ecx]"
],
[
1868375841,
3,
"cmp eax, -1"
],
[
1868375844,
2,
"je 0x6f5d273c"
],
[
1868375846,
5,
"call 0x6f044150"
],
[
1868375851,
2,
"test eax, eax"
],
[
1868375853,
2,
"je 0x6f5d273c"
],
[
1868375855,
6,
"push dword ptr [esi + 0xb4]"
],
[
1868375861,
2,
"mov ecx, eax"
],
[
1868375863,
5,
"call 0x6f673ae0"
],
[
1868375868,
5,
"mov eax, 1"
],
[
1868375873,
1,
"pop esi"
],
[
1868375874,
1,
"pop ebp"
],
[
1868375875,
3,
"ret 4"
],
[
1868375878,
5,
"cmp eax, 0xd01c3"
],
[
1868375883,
2,
"jne 0x6f5d275e"
],
[
1868375885,
2,
"mov ecx, esi"
],
[
1868375887,
5,
"call 0x6f5b3100"
],
[
1868375892,
5,
"mov eax, 1"
],
[
1868375897,
1,
"pop esi"
],
[
1868375898,
1,
"pop ebp"
],
[
1868375899,
3,
"ret 4"
],
[
1868375902,
5,
"cmp eax, 0xd01b0"
],
[
1868375907,
2,
"jne 0x6f5d2776"
],
[
1868375909,
2,
"mov ecx, esi"
],
[
1868375911,
5,
"call 0x6f5bb1f0"
],
[
1868375916,
5,
"mov eax, 1"
],
[
1868375921,
1,
"pop esi"
],
[
1868375922,
1,
"pop ebp"
],
[
1868375923,
3,
"ret 4"
],
[
1868375926,
1,
"push ecx"
],
[
1868375927,
2,
"mov ecx, esi"
],
[
1868375929,
5,
"call 0x6f6bb960"
],
[
1868375934,
1,
"pop esi"
],
[
1868375935,
1,
"pop ebp"
],
[
1868375936,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1868375649,
"0x6f5d7740"
],
[
1868375663,
"0x6f5dac40"
],
[
1868375677,
"0x6f5b3030"
],
[
1868375724,
"0x6f043700"
],
[
1868375846,
"0x6f044150"
],
[
1868375863,
"0x6f673ae0"
],
[
1868375887,
"0x6f5b3100"
],
[
1868375911,
"0x6f5bb1f0"
],
[
1868375929,
"0x6f6bb960"
]
],
"vt_calls": []
},
"0x6f606560": {
"start": 1868588384,
"end": 1868588555,
"bytes": 171,
"insns": 65,
"boundary": "ret+cc(5)",
"sha": "606765b9a39eda02f9f3b9fa85794e01a4bc2905f3af1f22291dd68b792726e4",
"head8": "558bec51538bd98b",
"seq": [
[
1868588384,
1,
"push ebp"
],
[
1868588385,
2,
"mov ebp, esp"
],
[
1868588387,
1,
"push ecx"
],
[
1868588388,
1,
"push ebx"
],
[
1868588389,
2,
"mov ebx, ecx"
],
[
1868588391,
3,
"mov eax, dword ptr [ebx + 0x30]"
],
[
1868588394,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1868588397,
2,
"test eax, eax"
],
[
1868588399,
2,
"jne 0x6f606579"
],
[
1868588401,
5,
"call 0x6f038ae0"
],
[
1868588406,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1868588409,
3,
"mov eax, dword ptr [ebx + 0x30]"
],
[
1868588412,
2,
"test eax, eax"
],
[
1868588414,
2,
"jne 0x6f606587"
],
[
1868588416,
2,
"mov ecx, ebx"
],
[
1868588418,
5,
"call 0x6f038ae0"
],
[
1868588423,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1868588426,
1,
"push esi"
],
[
1868588427,
3,
"mov esi, dword ptr [ebx + 0x70]"
],
[
1868588430,
1,
"push edi"
],
[
1868588431,
3,
"mov edi, dword ptr [eax + 0x30]"
],
[
1868588434,
2,
"push 0"
],
[
1868588436,
2,
"push 0"
],
[
1868588438,
2,
"push 0"
],
[
1868588440,
2,
"push 1"
],
[
1868588442,
5,
"call 0x6f46f180"
],
[
1868588447,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1868588450,
2,
"push 1"
],
[
1868588452,
5,
"call 0x6f46f290"
],
[
1868588457,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1868588460,
2,
"push 1"
],
[
1868588462,
5,
"call 0x6f46f270"
],
[
1868588467,
2,
"push 1"
],
[
1868588469,
2,
"push 1"
],
[
1868588471,
2,
"mov ecx, ebx"
],
[
1868588473,
5,
"call 0x6f3e9fa0"
],
[
1868588478,
5,
"mov edx, 1"
],
[
1868588483,
2,
"mov ecx, edx"
],
[
1868588485,
5,
"call 0x6f358980"
],
[
1868588490,
2,
"cmp edi, esi"
],
[
1868588492,
1,
"pop edi"
],
[
1868588493,
1,
"pop esi"
],
[
1868588494,
2,
"jne 0x6f6065fa"
],
[
1868588496,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1868588499,
2,
"push 0"
],
[
1868588501,
2,
"push 0"
],
[
1868588503,
2,
"push 1"
],
[
1868588505,
2,
"push 1"
],
[
1868588507,
2,
"push 2"
],
[
1868588509,
2,
"push 2"
],
[
1868588511,
2,
"push 1"
],
[
1868588513,
2,
"push 1"
],
[
1868588515,
5,
"push 0x522"
],
[
1868588520,
3,
"push dword ptr [ebx + 0x6c]"
],
[
1868588523,
5,
"call 0x6f653220"
],
[
1868588528,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1868588531,
2,
"push 1"
],
[
1868588533,
5,
"call 0x6f676610"
],
[
1868588538,
5,
"mov edx, 1"
],
[
1868588543,
2,
"xor ecx, ecx"
],
[
1868588545,
5,
"call 0x6f358980"
],
[
1868588550,
1,
"pop ebx"
],
[
1868588551,
2,
"mov esp, ebp"
],
[
1868588553,
1,
"pop ebp"
],
[
1868588554,
1,
"ret"
]
],
"term": "ret",
"r624_join": true,
"out_calls": [
[
1868588401,
"0x6f038ae0"
],
[
1868588418,
"0x6f038ae0"
],
[
1868588442,
"0x6f46f180"
],
[
1868588452,
"0x6f46f290"
],
[
1868588462,
"0x6f46f270"
],
[
1868588473,
"0x6f3e9fa0"
],
[
1868588485,
"0x6f358980"
],
[
1868588523,
"0x6f653220"
],
[
1868588533,
"0x6f676610"
],
[
1868588545,
"0x6f358980"
]
],
"vt_calls": []
},
"0x6f62e960": {
"start": 1868753248,
"end": 1868754660,
"bytes": 1412,
"insns": 474,
"boundary": "ret+cc(12)",
"sha": "049c94c88f03839b1acdf0f375275eb61e428ac85e3577d266e2e099ab708345",
"head8": "558bec83ec445356",
"seq": [
[
1868753248,
1,
"push ebp"
],
[
1868753249,
2,
"mov ebp, esp"
],
[
1868753251,
3,
"sub esp, 0x44"
],
[
1868753254,
1,
"push ebx"
],
[
1868753255,
1,
"push esi"
],
[
1868753256,
1,
"push edi"
],
[
1868753257,
2,
"mov edi, ecx"
],
[
1868753259,
3,
"mov ebx, dword ptr [edi + 0x30]"
],
[
1868753262,
2,
"test ebx, ebx"
],
[
1868753264,
2,
"jne 0x6f62e979"
],
[
1868753266,
5,
"call 0x6f038ae0"
],
[
1868753271,
2,
"mov ebx, eax"
],
[
1868753273,
2,
"push 0"
],
[
1868753275,
1,
"push edi"
],
[
1868753276,
2,
"mov ecx, ebx"
],
[
1868753278,
5,
"call 0x6f635580"
],
[
1868753283,
3,
"mov eax, dword ptr [edi + 0x20]"
],
[
1868753286,
5,
"test eax, 0x100"
],
[
1868753291,
6,
"je 0x6f62eedd"
],
[
1868753297,
5,
"test eax, 0x200"
],
[
1868753302,
6,
"jne 0x6f62eedd"
],
[
1868753308,
5,
"test eax, 0x800000"
],
[
1868753313,
6,
"je 0x6f62ea9d"
],
[
1868753319,
2,
"push 1"
],
[
1868753321,
2,
"push 1"
],
[
1868753323,
2,
"push 0"
],
[
1868753325,
2,
"push 0"
],
[
1868753327,
5,
"call 0x6f4b8810"
],
[
1868753332,
1,
"push eax"
],
[
1868753333,
2,
"mov ecx, ebx"
],
[
1868753335,
5,
"call 0x6f46f440"
],
[
1868753340,
2,
"push 1"
],
[
1868753342,
2,
"push 1"
],
[
1868753344,
2,
"push 0"
],
[
1868753346,
2,
"push 0"
],
[
1868753348,
3,
"mov dword ptr [ebp - 4], eax"
],
[
1868753351,
5,
"call 0x6f4b8c50"
],
[
1868753356,
1,
"push eax"
],
[
1868753357,
2,
"mov ecx, ebx"
],
[
1868753359,
5,
"call 0x6f46f440"
],
[
1868753364,
2,
"push 1"
],
[
1868753366,
2,
"push 1"
],
[
1868753368,
2,
"push 0"
],
[
1868753370,
2,
"push 0"
],
[
1868753372,
3,
"mov dword ptr [ebp - 8], eax"
],
[
1868753375,
5,
"call 0x6f61ba80"
],
[
1868753380,
1,
"push eax"
],
[
1868753381,
2,
"mov ecx, ebx"
],
[
1868753383,
5,
"call 0x6f46f440"
],
[
1868753388,
2,
"push 1"
],
[
1868753390,
2,
"push 1"
],
[
1868753392,
2,
"push 0"
],
[
1868753394,
2,
"push 0"
],
[
1868753396,
3,
"mov dword ptr [ebp - 0xc], eax"
],
[
1868753399,
5,
"call 0x6f61bd40"
],
[
1868753404,
1,
"push eax"
],
[
1868753405,
2,
"mov ecx, ebx"
],
[
1868753407,
5,
"call 0x6f46f440"
],
[
1868753412,
2,
"push 1"
],
[
1868753414,
2,
"push 1"
],
[
1868753416,
2,
"push 0"
],
[
1868753418,
2,
"push 0"
],
[
1868753420,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1868753423,
5,
"call 0x6f4b8990"
],
[
1868753428,
1,
"push eax"
],
[
1868753429,
2,
"mov ecx, ebx"
],
[
1868753431,
5,
"call 0x6f46f440"
],
[
1868753436,
2,
"push 1"
],
[
1868753438,
2,
"push 1"
],
[
1868753440,
2,
"push 0"
],
[
1868753442,
2,
"push 0"
],
[
1868753444,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1868753447,
5,
"call 0x6f4b8cf0"
],
[
1868753452,
1,
"push eax"
],
[
1868753453,
2,
"mov ecx, ebx"
],
[
1868753455,
5,
"call 0x6f46f440"
],
[
1868753460,
2,
"mov esi, eax"
],
[
1868753462,
3,
"mov eax, dword ptr [ebp - 4]"
],
[
1868753465,
2,
"test eax, eax"
],
[
1868753467,
2,
"je 0x6f62ea49"
],
[
1868753469,
2,
"mov edx, dword ptr [eax]"
],
[
1868753471,
2,
"mov ecx, eax"
],
[
1868753473,
2,
"push 1"
],
[
1868753475,
6,
"call dword ptr [edx + 0xc0]"
],
[
1868753481,
3,
"mov ecx, dword ptr [ebp - 8]"
],
[
1868753484,
2,
"test ecx, ecx"
],
[
1868753486,
2,
"je 0x6f62ea5a"
],
[
1868753488,
2,
"mov eax, dword ptr [ecx]"
],
[
1868753490,
2,
"push 1"
],
[
1868753492,
6,
"call dword ptr [eax + 0xc0]"
],
[
1868753498,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1868753501,
2,
"test ecx, ecx"
],
[
1868753503,
2,
"je 0x6f62ea6b"
],
[
1868753505,
2,
"mov eax, dword ptr [ecx]"
],
[
1868753507,
2,
"push 1"
],
[
1868753509,
6,
"call dword ptr [eax + 0xc0]"
],
[
1868753515,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1868753518,
2,
"test ecx, ecx"
],
[
1868753520,
2,
"je 0x6f62ea7c"
],
[
1868753522,
2,
"mov eax, dword ptr [ecx]"
],
[
1868753524,
2,
"push 1"
],
[
1868753526,
6,
"call dword ptr [eax + 0xc0]"
],
[
1868753532,
3,
"mov ecx, dword ptr [ebp - 0x14]"
],
[
1868753535,
2,
"test ecx, ecx"
],
[
1868753537,
2,
"je 0x6f62ea8d"
],
[
1868753539,
2,
"mov eax, dword ptr [ecx]"
],
[
1868753541,
2,
"push 1"
],
[
1868753543,
6,
"call dword ptr [eax + 0xc0]"
],
[
1868753549,
2,
"test esi, esi"
],
[
1868753551,
2,
"je 0x6f62ea9d"
],
[
1868753553,
2,
"mov eax, dword ptr [esi]"
],
[
1868753555,
2,
"mov ecx, esi"
],
[
1868753557,
2,
"push 1"
],
[
1868753559,
6,
"call dword ptr [eax + 0xc0]"
],
[
1868753565,
7,
"or dword ptr [edi + 0x20], 0x200"
],
[
1868753572,
6,
"lea ecx, [edi + 0x118]"
],
[
1868753578,
5,
"call 0x6f0434f0"
],
[
1868753583,
4,
"test byte ptr [ebx + 0x20], 1"
],
[
1868753587,
2,
"jne 0x6f62eae1"
],
[
1868753589,
4,
"test byte ptr [ebx + 0x5c], 0x10"
],
[
1868753593,
2,
"jne 0x6f62eae1"
],
[
1868753595,
2,
"push 0"
],
[
1868753597,
2,
"push -1"
],
[
1868753599,
2,
"push 1"
],
[
1868753601,
3,
"lea eax, [ebp - 0x20]"
],
[
1868753604,
2,
"mov ecx, ebx"
],
[
1868753606,
1,
"push eax"
],
[
1868753607,
5,
"call 0x6f669be0"
],
[
1868753612,
2,
"push 0"
],
[
1868753614,
3,
"lea eax, [ebp - 0x18]"
],
[
1868753617,
2,
"mov ecx, edi"
],
[
1868753619,
1,
"push eax"
],
[
1868753620,
3,
"lea eax, [ebp - 0x1c]"
],
[
1868753623,
1,
"push eax"
],
[
1868753624,
3,
"lea eax, [ebp - 0x20]"
],
[
1868753627,
1,
"push eax"
],
[
1868753628,
5,
"call 0x6f3ede30"
],
[
1868753633,
7,
"test dword ptr [edi + 0x20], 0x8000"
],
[
1868753640,
3,
"mov esi, dword ptr [ebx + 0x30]"
],
[
1868753643,
3,
"mov dword ptr [ebp - 4], esi"
],
[
1868753646,
6,
"je 0x6f62ec64"
],
[
1868753652,
2,
"mov ecx, esi"
],
[
1868753654,
5,
"call 0x6f3247b0"
],
[
1868753659,
2,
"mov edx, dword ptr [ebx]"
],
[
1868753661,
2,
"mov ecx, ebx"
],
[
1868753663,
2,
"push 1"
],
[
1868753665,
1,
"push eax"
],
[
1868753666,
6,
"call dword ptr [edx + 0x88]"
],
[
1868753672,
4,
"movzx eax, byte ptr [ebx + 0x24]"
],
[
1868753676,
2,
"mov ecx, ebx"
],
[
1868753678,
1,
"push eax"
],
[
1868753679,
2,
"mov eax, dword ptr [ebx]"
],
[
1868753681,
3,
"call dword ptr [eax + 0x64]"
],
[
1868753684,
1,
"push eax"
],
[
1868753685,
2,
"mov ecx, ebx"
],
[
1868753687,
5,
"call 0x6f6a1200"
],
[
1868753692,
2,
"mov ecx, esi"
],
[
1868753694,
5,
"call 0x6f32ffc0"
],
[
1868753699,
1,
"push ecx"
],
[
1868753700,
2,
"mov ecx, ebx"
],
[
1868753702,
3,
"fstp dword ptr [esp]"
],
[
1868753705,
5,
"call 0x6f6a0ad0"
],
[
1868753710,
2,
"mov ecx, eax"
],
[
1868753712,
5,
"call 0x6f186f20"
],
[
1868753717,
2,
"mov ecx, esi"
],
[
1868753719,
5,
"call 0x6f64c5f0"
],
[
1868753724,
8,
"movd xmm0, dword ptr [0x6fa4a5d4]"
],
[
1868753732,
3,
"cvtdq2ps xmm0, xmm0"
],
[
1868753735,
3,
"fstp dword ptr [ebp - 0x14]"
],
[
1868753738,
5,
"movss xmm1, dword ptr [ebp - 0x14]"
],
[
1868753743,
3,
"ucomiss xmm1, xmm0"
],
[
1868753746,
1,
"lahf"
],
[
1868753747,
3,
"test ah, 0x44"
],
[
1868753750,
2,
"jnp 0x6f62eb6c"
],
[
1868753752,
1,
"push ecx"
],
[
1868753753,
2,
"mov ecx, ebx"
],
[
1868753755,
5,
"movss dword ptr [esp], xmm1"
],
[
1868753760,
5,
"call 0x6f6a0ad0"
],
[
1868753765,
2,
"mov ecx, eax"
],
[
1868753767,
5,
"call 0x6f186d00"
],
[
1868753772,
2,
"mov edx, esi"
],
[
1868753774,
3,
"lea ecx, [ebp - 0x10]"
],
[
1868753777,
5,
"call 0x6f32ff90"
],
[
1868753782,
3,
"mov eax, dword ptr [ebp - 0x10]"
],
[
1868753785,
3,
"cmp eax, -1"
],
[
1868753788,
2,
"je 0x6f62eb93"
],
[
1868753790,
1,
"push ecx"
],
[
1868753791,
2,
"mov ecx, esp"
],
[
1868753793,
2,
"mov dword ptr [ecx], eax"
],
[
1868753795,
2,
"mov ecx, ebx"
],
[
1868753797,
5,
"call 0x6f6a0ad0"
],
[
1868753802,
2,
"xor edx, edx"
],
[
1868753804,
2,
"mov ecx, eax"
],
[
1868753806,
5,
"call 0x6f186fc0"
],
[
1868753811,
3,
"mov edx, dword ptr [ebp - 4]"
],
[
1868753814,
3,
"lea ecx, [ebp - 0x14]"
],
[
1868753817,
2,
"mov esi, dword ptr [ebx]"
],
[
1868753819,
5,
"call 0x6f67cf50"
],
[
1868753824,
1,
"push eax"
],
[
1868753825,
2,
"mov ecx, ebx"
],
[
1868753827,
6,
"call dword ptr [esi + 0xc0]"
],
[
1868753833,
3,
"mov edx, dword ptr [ebp - 4]"
],
[
1868753836,
3,
"lea ecx, [ebp - 0x10]"
],
[
1868753839,
5,
"call 0x6f674370"
],
[
1868753844,
5,
"push 0x6fb5943c"
],
[
1868753849,
2,
"mov edx, eax"
],
[
1868753851,
3,
"lea ecx, [ebp - 0x14]"
],
[
1868753854,
5,
"call 0x6f0527e0"
],
[
1868753859,
2,
"mov eax, dword ptr [ebx]"
],
[
1868753861,
3,
"lea ecx, [ebp - 0x14]"
],
[
1868753864,
1,
"push ecx"
],
[
1868753865,
2,
"mov ecx, ebx"
],
[
1868753867,
6,
"call dword ptr [eax + 0xc4]"
],
[
1868753873,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1868753876,
2,
"mov esi, dword ptr [ebx]"
],
[
1868753878,
5,
"call 0x6f673490"
],
[
1868753883,
1,
"push eax"
],
[
1868753884,
2,
"mov ecx, ebx"
],
[
1868753886,
6,
"call dword ptr [esi + 0xc8]"
],
[
1868753892,
3,
"mov ecx, dword ptr [ebp - 4]"
],
[
1868753895,
2,
"mov esi, dword ptr [ebx]"
],
[
1868753897,
5,
"call 0x6f662d00"
],
[
1868753902,
1,
"push eax"
],
[
1868753903,
2,
"mov ecx, ebx"
],
[
1868753905,
6,
"call dword ptr [esi + 0xcc]"
],
[
1868753911,
2,
"push 0"
],
[
1868753913,
2,
"push 0"
],
[
1868753915,
2,
"mov ecx, ebx"
],
[
1868753917,
5,
"call 0x6f64c1e0"
],
[
1868753922,
3,
"mov esi, dword ptr [ebp - 4]"
],
[
1868753925,
2,
"mov ecx, ebx"
],
[
1868753927,
1,
"push esi"
],
[
1868753928,
2,
"push 1"
],
[
1868753930,
5,
"call 0x6f64c1e0"
],
[
1868753935,
1,
"push esi"
],
[
1868753936,
2,
"mov ecx, ebx"
],
[
1868753938,
5,
"call 0x6f67a100"
],
[
1868753943,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1868753946,
2,
"test eax, eax"
],
[
1868753948,
2,
"jne 0x6f62ec25"
],
[
1868753950,
2,
"mov ecx, edi"
],
[
1868753952,
5,
"call 0x6f038ae0"
],
[
1868753957,
6,
"mov eax, dword ptr [eax + 0x1ec]"
],
[
1868753963,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1868753966,
2,
"test eax, eax"
],
[
1868753968,
6,
"je 0x6f62ecb6"
],
[
1868753974,
6,
"mov edx, dword ptr [edi + 0xe0]"
],
[
1868753980,
3,
"lea ecx, [ebp - 0x10]"
],
[
1868753983,
5,
"call 0x6f64d5f0"
],
[
1868753988,
1,
"push eax"
],
[
1868753989,
2,
"mov edx, esi"
],
[
1868753991,
3,
"lea ecx, [ebp - 0xc]"
],
[
1868753994,
5,
"call 0x6f64d5f0"
],
[
1868753999,
2,
"mov edx, eax"
],
[
1868754001,
3,
"lea ecx, [ebp - 8]"
],
[
1868754004,
5,
"call 0x6f0528b0"
],
[
1868754009,
3,
"mov ecx, dword ptr [ebp - 0x14]"
],
[
1868754012,
1,
"push eax"
],
[
1868754013,
5,
"call 0x6f5de020"
],
[
1868754018,
2,
"jmp 0x6f62ecb6"
],
[
1868754020,
2,
"mov eax, dword ptr [edi]"
],
[
1868754022,
2,
"mov ecx, edi"
],
[
1868754024,
6,
"call dword ptr [eax + 0x35c]"
],
[
1868754030,
2,
"test eax, eax"
],
[
1868754032,
2,
"je 0x6f62ec8d"
],
[
1868754034,
6,
"mov eax, dword ptr [edi + 0x108]"
],
[
1868754040,
2,
"mov ecx, ebx"
],
[
1868754042,
5,
"xor eax, 0x80000000"
],
[
1868754047,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1868754050,
3,
"lea eax, [ebp - 0x14]"
],
[
1868754053,
2,
"push 1"
],
[
1868754055,
1,
"push eax"
],
[
1868754056,
5,
"call 0x6f633000"
],
[
1868754061,
2,
"mov eax, dword ptr [edi]"
],
[
1868754063,
2,
"mov ecx, edi"
],
[
1868754065,
6,
"call dword ptr [eax + 0x360]"
],
[
1868754071,
2,
"test eax, eax"
],
[
1868754073,
2,
"je 0x6f62ecb6"
],
[
1868754075,
6,
"mov eax, dword ptr [edi + 0x110]"
],
[
1868754081,
2,
"mov ecx, ebx"
],
[
1868754083,
5,
"xor eax, 0x80000000"
],
[
1868754088,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1868754091,
3,
"lea eax, [ebp - 0x14]"
],
[
1868754094,
2,
"push 1"
],
[
1868754096,
1,
"push eax"
],
[
1868754097,
5,
"call 0x6f652fa0"
],
[
1868754102,
2,
"mov eax, dword ptr [edi]"
],
[
1868754104,
2,
"mov ecx, edi"
],
[
1868754106,
6,
"call dword ptr [eax + 0x1e0]"
],
[
1868754112,
2,
"test eax, eax"
],
[
1868754114,
2,
"je 0x6f62ece1"
],
[
1868754116,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1868754119,
2,
"test eax, eax"
],
[
1868754121,
2,
"jne 0x6f62ecd2"
],
[
1868754123,
2,
"mov ecx, edi"
],
[
1868754125,
5,
"call 0x6f038ae0"
],
[
1868754130,
6,
"mov ecx, dword ptr [eax + 0x1ec]"
],
[
1868754136,
2,
"test ecx, ecx"
],
[
1868754138,
2,
"je 0x6f62ece1"
],
[
1868754140,
5,
"call 0x6f5de9c0"
],
[
1868754145,
4,
"movzx eax, word ptr [edi + 0x22]"
],
[
1868754149,
2,
"mov ecx, ebx"
],
[
1868754151,
2,
"push 0"
],
[
1868754153,
2,
"push 0"
],
[
1868754155,
2,
"not eax"
],
[
1868754157,
2,
"push 0"
],
[
1868754159,
3,
"and eax, 1"
],
[
1868754162,
1,
"push eax"
],
[
1868754163,
5,
"call 0x6f46f180"
],
[
1868754168,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1868754171,
2,
"test eax, eax"
],
[
1868754173,
2,
"jne 0x6f62ed06"
],
[
1868754175,
2,
"mov ecx, edi"
],
[
1868754177,
5,
"call 0x6f038ae0"
],
[
1868754182,
6,
"mov ecx, dword ptr [eax + 0x1f0]"
],
[
1868754188,
2,
"test ecx, ecx"
],
[
1868754190,
2,
"je 0x6f62ed21"
],
[
1868754192,
4,
"movzx eax, word ptr [edi + 0x22]"
],
[
1868754196,
2,
"not eax"
],
[
1868754198,
2,
"push 1"
],
[
1868754200,
3,
"and eax, 1"
],
[
1868754203,
1,
"push eax"
],
[
1868754204,
5,
"call 0x6f3e9fa0"
],
[
1868754209,
3,
"mov eax, dword ptr [edi + 0x30]"
],
[
1868754212,
2,
"test eax, eax"
],
[
1868754214,
2,
"jne 0x6f62ed2f"
],
[
1868754216,
2,
"mov ecx, edi"
],
[
1868754218,
5,
"call 0x6f038ae0"
],
[
1868754223,
6,
"mov ecx, dword ptr [eax + 0x1f8]"
],
[
1868754229,
2,
"test ecx, ecx"
],
[
1868754231,
2,
"je 0x6f62ed4a"
],
[
1868754233,
4,
"movzx eax, word ptr [edi + 0x22]"
],
[
1868754237,
2,
"not eax"
],
[
1868754239,
2,
"push 1"
],
[
1868754241,
3,
"and eax, 1"
],
[
1868754244,
1,
"push eax"
],
[
1868754245,
5,
"call 0x6f3e9fa0"
],
[
1868754250,
2,
"mov eax, dword ptr [edi]"
],
[
1868754252,
2,
"mov ecx, edi"
],
[
1868754254,
6,
"call dword ptr [eax + 0x378]"
],
[
1868754260,
2,
"test eax, eax"
],
[
1868754262,
2,
"je 0x6f62ed69"
],
[
1868754264,
4,
"movzx eax, word ptr [edi + 0x22]"
],
[
1868754268,
2,
"mov ecx, ebx"
],
[
1868754270,
2,
"not eax"
],
[
1868754272,
3,
"and eax, 1"
],
[
1868754275,
1,
"push eax"
],
[
1868754276,
5,
"call 0x6f46f270"
],
[
1868754281,
2,
"mov eax, dword ptr [edi]"
],
[
1868754283,
2,
"mov ecx, edi"
],
[
1868754285,
6,
"call dword ptr [eax + 0x374]"
],
[
1868754291,
2,
"test eax, eax"
],
[
1868754293,
2,
"je 0x6f62ed88"
],
[
1868754295,
4,
"movzx eax, word ptr [edi + 0x22]"
],
[
1868754299,
2,
"mov ecx, ebx"
],
[
1868754301,
2,
"not eax"
],
[
1868754303,
3,
"and eax, 1"
],
[
1868754306,
1,
"push eax"
],
[
1868754307,
5,
"call 0x6f46f290"
],
[
1868754312,
4,
"movzx eax, word ptr [edi + 0x22]"
],
[
1868754316,
2,
"mov ecx, edi"
],
[
1868754318,
2,
"not eax"
],
[
1868754320,
2,
"push 1"
],
[
1868754322,
3,
"and eax, 1"
],
[
1868754325,
1,
"push eax"
],
[
1868754326,
5,
"call 0x6f3e9fa0"
],
[
1868754331,
7,
"test dword ptr [edi + 0x20], 0x8000"
],
[
1868754338,
2,
"push 0"
],
[
1868754340,
2,
"je 0x6f62edbd"
],
[
1868754342,
2,
"mov ecx, ebx"
],
[
1868754344,
5,
"call 0x6f67dc20"
],
[
1868754349,
1,
"push esi"
],
[
1868754350,
6,
"push dword ptr [edi + 0xe0]"
],
[
1868754356,
2,
"mov ecx, ebx"
],
[
1868754358,
5,
"call 0x6f633730"
],
[
1868754363,
2,
"jmp 0x6f62ee21"
],
[
1868754365,
2,
"mov eax, dword ptr [edi]"
],
[
1868754367,
2,
"mov ecx, edi"
],
[
1868754369,
6,
"mov esi, dword ptr [edi + 0xe0]"
],
[
1868754375,
2,
"push 0"
],
[
1868754377,
2,
"push 0"
],
[
1868754379,
2,
"push 1"
],
[
1868754381,
2,
"push 1"
],
[
1868754383,
2,
"push 1"
],
[
1868754385,
6,
"call dword ptr [eax + 0x360]"
],
[
1868754391,
2,
"neg eax"
],
[
1868754393,
2,
"mov ecx, edi"
],
[
1868754395,
2,
"sbb eax, eax"
],
[
1868754397,
1,
"inc eax"
],
[
1868754398,
1,
"push eax"
],
[
1868754399,
2,
"mov eax, dword ptr [edi]"
],
[
1868754401,
6,
"call dword ptr [eax + 0x35c]"
],
[
1868754407,
2,
"neg eax"
],
[
1868754409,
2,
"mov ecx, ebx"
],
[
1868754411,
2,
"sbb eax, eax"
],
[
1868754413,
1,
"inc eax"
],
[
1868754414,
1,
"push eax"
],
[
1868754415,
5,
"push 0x1022"
],
[
1868754420,
1,
"push esi"
],
[
1868754421,
5,
"call 0x6f653220"
],
[
1868754426,
2,
"mov eax, dword ptr [edi]"
],
[
1868754428,
2,
"mov ecx, edi"
],
[
1868754430,
6,
"call dword ptr [eax + 0x364]"
],
[
1868754436,
2,
"test eax, eax"
],
[
1868754438,
2,
"je 0x6f62ee21"
],
[
1868754440,
6,
"mov eax, dword ptr [edi + 0xf0]"
],
[
1868754446,
2,
"mov ecx, ebx"
],
[
1868754448,
5,
"xor eax, 0x80000000"
],
[
1868754453,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1868754456,
3,
"lea eax, [ebp - 0x14]"
],
[
1868754459,
1,
"push eax"
],
[
1868754460,
5,
"call 0x6f652c40"
],
[
1868754465,
5,
"push 0xd006a"
],
[
1868754470,
2,
"mov ecx, ebx"
],
[
1868754472,
5,
"call 0x6f673ae0"
],
[
1868754477,
7,
"test dword ptr [ebx + 0x5c], 0x100"
],
[
1868754484,
6,
"jne 0x6f62eedd"
],
[
1868754490,
2,
"mov ecx, ebx"
],
[
1868754492,
5,
"call 0x6f676600"
],
[
1868754497,
2,
"push 1"
],
[
1868754499,
2,
"mov ecx, ebx"
],
[
1868754501,
5,
"call 0x6f676610"
],
[
1868754506,
2,
"mov eax, dword ptr [ebx]"
],
[
1868754508,
2,
"mov ecx, ebx"
],
[
1868754510,
6,
"call dword ptr [eax + 0xec]"
],
[
1868754516,
3,
"cmp eax, 0xc"
],
[
1868754519,
2,
"jne 0x6f62ee86"
],
[
1868754521,
6,
"mov ecx, dword ptr [ebx + 0x1e8]"
],
[
1868754527,
2,
"test ecx, ecx"
],
[
1868754529,
2,
"je 0x6f62ee86"
],
[
1868754531,
6,
"mov eax, dword ptr [edi + 0xf8]"
],
[
1868754537,
3,
"mov dword ptr [ebp - 0x20], eax"
],
[
1868754540,
6,
"mov eax, dword ptr [edi + 0x100]"
],
[
1868754546,
3,
"mov dword ptr [ebp - 0x1c], eax"
],
[
1868754549,
5,
"mov eax, dword ptr [0x6fbb81d4]"
],
[
1868754554,
3,
"mov dword ptr [ebp - 0x18], eax"
],
[
1868754557,
3,
"lea eax, [ebp - 0x20]"
],
[
1868754560,
1,
"push eax"
],
[
1868754561,
5,
"call 0x6f62cac0"
],
[
1868754566,
2,
"mov eax, dword ptr [edi]"
],
[
1868754568,
2,
"mov ecx, edi"
],
[
1868754570,
6,
"call dword ptr [eax + 0x1e0]"
],
[
1868754576,
2,
"test eax, eax"
],
[
1868754578,
2,
"je 0x6f62eedd"
],
[
1868754580,
6,
"mov eax, dword ptr [edi + 0xd8]"
],
[
1868754586,
6,
"lea ecx, [edi + 0xd4]"
],
[
1868754592,
2,
"and eax, dword ptr [ecx]"
],
[
1868754594,
3,
"cmp eax, -1"
],
[
1868754597,
2,
"jne 0x6f62eeab"
],
[
1868754599,
2,
"xor eax, eax"
],
[
1868754601,
2,
"jmp 0x6f62eeb0"
],
[
1868754603,
5,
"call 0x6f044150"
],
[
1868754608,
2,
"push 0"
],
[
1868754610,
5,
"push 0x210"
],
[
1868754615,
1,
"push eax"
],
[
1868754616,
2,
"push 0"
],
[
1868754618,
5,
"push 0x6fbb81d4"
],
[
1868754623,
3,
"lea ecx, [ebp - 0x44]"
],
[
1868754626,
5,
"call 0x6f685690"
],
[
1868754631,
2,
"mov eax, dword ptr [ebx]"
],
[
1868754633,
3,
"lea ecx, [ebp - 0x44]"
],
[
1868754636,
2,
"push 0"
],
[
1868754638,
2,
"push 0"
],
[
1868754640,
1,
"push ecx"
],
[
1868754641,
3,
"lea ecx, [ebp - 0x14]"
],
[
1868754644,
1,
"push ecx"
],
[
1868754645,
2,
"mov ecx, ebx"
],
[
1868754647,
6,
"call dword ptr [eax + 0x120]"
],
[
1868754653,
1,
"pop edi"
],
[
1868754654,
1,
"pop esi"
],
[
1868754655,
1,
"pop ebx"
],
[
1868754656,
2,
"mov esp, ebp"
],
[
1868754658,
1,
"pop ebp"
],
[
1868754659,
1,
"ret"
]
],
"term": "ret",
"r624_join": true,
"out_calls": [
[
1868753266,
"0x6f038ae0"
],
[
1868753278,
"0x6f635580"
],
[
1868753327,
"0x6f4b8810"
],
[
1868753335,
"0x6f46f440"
],
[
1868753351,
"0x6f4b8c50"
],
[
1868753359,
"0x6f46f440"
],
[
1868753375,
"0x6f61ba80"
],
[
1868753383,
"0x6f46f440"
],
[
1868753399,
"0x6f61bd40"
],
[
1868753407,
"0x6f46f440"
],
[
1868753423,
"0x6f4b8990"
],
[
1868753431,
"0x6f46f440"
],
[
1868753447,
"0x6f4b8cf0"
],
[
1868753455,
"0x6f46f440"
],
[
1868753578,
"0x6f0434f0"
],
[
1868753607,
"0x6f669be0"
],
[
1868753628,
"0x6f3ede30"
],
[
1868753654,
"0x6f3247b0"
],
[
1868753687,
"0x6f6a1200"
],
[
1868753694,
"0x6f32ffc0"
],
[
1868753705,
"0x6f6a0ad0"
],
[
1868753712,
"0x6f186f20"
],
[
1868753719,
"0x6f64c5f0"
],
[
1868753760,
"0x6f6a0ad0"
],
[
1868753767,
"0x6f186d00"
],
[
1868753777,
"0x6f32ff90"
],
[
1868753797,
"0x6f6a0ad0"
],
[
1868753806,
"0x6f186fc0"
],
[
1868753819,
"0x6f67cf50"
],
[
1868753839,
"0x6f674370"
],
[
1868753854,
"0x6f0527e0"
],
[
1868753878,
"0x6f673490"
],
[
1868753897,
"0x6f662d00"
],
[
1868753917,
"0x6f64c1e0"
],
[
1868753930,
"0x6f64c1e0"
],
[
1868753938,
"0x6f67a100"
],
[
1868753952,
"0x6f038ae0"
],
[
1868753983,
"0x6f64d5f0"
],
[
1868753994,
"0x6f64d5f0"
],
[
1868754004,
"0x6f0528b0"
],
[
1868754013,
"0x6f5de020"
],
[
1868754056,
"0x6f633000"
],
[
1868754097,
"0x6f652fa0"
],
[
1868754125,
"0x6f038ae0"
],
[
1868754140,
"0x6f5de9c0"
],
[
1868754163,
"0x6f46f180"
],
[
1868754177,
"0x6f038ae0"
],
[
1868754204,
"0x6f3e9fa0"
],
[
1868754218,
"0x6f038ae0"
],
[
1868754245,
"0x6f3e9fa0"
],
[
1868754276,
"0x6f46f270"
],
[
1868754307,
"0x6f46f290"
],
[
1868754326,
"0x6f3e9fa0"
],
[
1868754344,
"0x6f67dc20"
],
[
1868754358,
"0x6f633730"
],
[
1868754421,
"0x6f653220"
],
[
1868754460,
"0x6f652c40"
],
[
1868754472,
"0x6f673ae0"
],
[
1868754492,
"0x6f676600"
],
[
1868754501,
"0x6f676610"
],
[
1868754561,
"0x6f62cac0"
],
[
1868754603,
"0x6f044150"
],
[
1868754626,
"0x6f685690"
]
],
"vt_calls": [
[
1868753475,
"call dword ptr [edx + 0xc0]"
],
[
1868753492,
"call dword ptr [eax + 0xc0]"
],
[
1868753509,
"call dword ptr [eax + 0xc0]"
],
[
1868753526,
"call dword ptr [eax + 0xc0]"
],
[
1868753543,
"call dword ptr [eax + 0xc0]"
],
[
1868753559,
"call dword ptr [eax + 0xc0]"
],
[
1868753666,
"call dword ptr [edx + 0x88]"
],
[
1868753681,
"call dword ptr [eax + 0x64]"
],
[
1868753827,
"call dword ptr [esi + 0xc0]"
],
[
1868753867,
"call dword ptr [eax + 0xc4]"
],
[
1868753886,
"call dword ptr [esi + 0xc8]"
],
[
1868753905,
"call dword ptr [esi + 0xcc]"
],
[
1868754024,
"call dword ptr [eax + 0x35c]"
],
[
1868754065,
"call dword ptr [eax + 0x360]"
],
[
1868754106,
"call dword ptr [eax + 0x1e0]"
],
[
1868754254,
"call dword ptr [eax + 0x378]"
],
[
1868754285,
"call dword ptr [eax + 0x374]"
],
[
1868754385,
"call dword ptr [eax + 0x360]"
],
[
1868754401,
"call dword ptr [eax + 0x35c]"
],
[
1868754430,
"call dword ptr [eax + 0x364]"
],
[
1868754510,
"call dword ptr [eax + 0xec]"
],
[
1868754570,
"call dword ptr [eax + 0x1e0]"
],
[
1868754647,
"call dword ptr [eax + 0x120]"
]
]
},
"0x6f65aa20": {
"start": 1868933664,
"end": 1868933848,
"bytes": 184,
"insns": 65,
"boundary": "ret+cc(8)",
"sha": "f0d6a42ea9832adfcffda471c9f19232f0d22e3e5785ea72926aa1f7833a6c02",
"head8": "558bec53568bf18b",
"seq": [
[
1868933664,
1,
"push ebp"
],
[
1868933665,
2,
"mov ebp, esp"
],
[
1868933667,
1,
"push ebx"
],
[
1868933668,
1,
"push esi"
],
[
1868933669,
2,
"mov esi, ecx"
],
[
1868933671,
6,
"mov eax, dword ptr [esi + 0x134]"
],
[
1868933677,
6,
"lea ecx, [esi + 0x130]"
],
[
1868933683,
2,
"and eax, dword ptr [ecx]"
],
[
1868933685,
1,
"push edi"
],
[
1868933686,
3,
"cmp eax, -1"
],
[
1868933689,
2,
"jne 0x6f65aa3f"
],
[
1868933691,
2,
"xor ebx, ebx"
],
[
1868933693,
2,
"jmp 0x6f65aa46"
],
[
1868933695,
5,
"call 0x6f044150"
],
[
1868933700,
2,
"mov ebx, eax"
],
[
1868933702,
6,
"mov ecx, dword ptr [0x6fbe4238]"
],
[
1868933708,
4,
"movzx edx, word ptr [ecx + 0x28]"
],
[
1868933712,
1,
"push edx"
],
[
1868933713,
5,
"call 0x6f1c3330"
],
[
1868933718,
2,
"mov ecx, eax"
],
[
1868933720,
5,
"call 0x6f23de10"
],
[
1868933725,
2,
"mov edi, eax"
],
[
1868933727,
6,
"lea ecx, [edi + 0x88]"
],
[
1868933733,
5,
"call 0x6f039860"
],
[
1868933738,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1868933741,
5,
"mov edx, 1"
],
[
1868933746,
2,
"shl edx, cl"
],
[
1868933748,
2,
"test edx, eax"
],
[
1868933750,
2,
"jne 0x6f65aa88"
],
[
1868933752,
1,
"push ecx"
],
[
1868933753,
2,
"mov ecx, edi"
],
[
1868933755,
5,
"call 0x6f218eb0"
],
[
1868933760,
2,
"test eax, eax"
],
[
1868933762,
2,
"jne 0x6f65aa88"
],
[
1868933764,
2,
"xor edi, edi"
],
[
1868933766,
2,
"jmp 0x6f65aa8d"
],
[
1868933768,
5,
"mov edi, 1"
],
[
1868933773,
3,
"push dword ptr [ebp + 0xc]"
],
[
1868933776,
2,
"mov ecx, ebx"
],
[
1868933778,
3,
"push dword ptr [ebp + 8]"
],
[
1868933781,
5,
"call 0x6f65a9c0"
],
[
1868933786,
2,
"test eax, eax"
],
[
1868933788,
2,
"je 0x6f65aad1"
],
[
1868933790,
4,
"test byte ptr [esi + 0x5f], 1"
],
[
1868933794,
2,
"je 0x6f65aaba"
],
[
1868933796,
2,
"push -1"
],
[
1868933798,
2,
"push -1"
],
[
1868933800,
2,
"mov ecx, esi"
],
[
1868933802,
5,
"call 0x6f6338e0"
],
[
1868933807,
2,
"test edi, edi"
],
[
1868933809,
2,
"je 0x6f65aaba"
],
[
1868933811,
2,
"mov ecx, esi"
],
[
1868933813,
5,
"call 0x6f67fb00"
],
[
1868933818,
7,
"test dword ptr [esi + 0x5c], 0x40000000"
],
[
1868933825,
2,
"je 0x6f65aad1"
],
[
1868933827,
2,
"test edi, edi"
],
[
1868933829,
2,
"je 0x6f65aad1"
],
[
1868933831,
2,
"mov eax, dword ptr [esi]"
],
[
1868933833,
2,
"mov ecx, esi"
],
[
1868933835,
6,
"call dword ptr [eax + 0xb4]"
],
[
1868933841,
1,
"pop edi"
],
[
1868933842,
1,
"pop esi"
],
[
1868933843,
1,
"pop ebx"
],
[
1868933844,
1,
"pop ebp"
],
[
1868933845,
3,
"ret 8"
]
],
"term": "ret 8",
"r624_join": true,
"out_calls": [
[
1868933695,
"0x6f044150"
],
[
1868933713,
"0x6f1c3330"
],
[
1868933720,
"0x6f23de10"
],
[
1868933733,
"0x6f039860"
],
[
1868933755,
"0x6f218eb0"
],
[
1868933781,
"0x6f65a9c0"
],
[
1868933802,
"0x6f6338e0"
],
[
1868933813,
"0x6f67fb00"
]
],
"vt_calls": [
[
1868933835,
"call dword ptr [eax + 0xb4]"
]
]
},
"0x6f66b260": {
"start": 1869001312,
"end": 1869001767,
"bytes": 455,
"insns": 150,
"boundary": "ret+cc(9)",
"sha": "d1841f7c9a6d591fdd22fa3765f55cd044f374462da1edc3b49e93de112084d6",
"head8": "558bec6aff6820a7",
"seq": [
[
1869001312,
1,
"push ebp"
],
[
1869001313,
2,
"mov ebp, esp"
],
[
1869001315,
2,
"push -1"
],
[
1869001317,
5,
"push 0x6f92a720"
],
[
1869001322,
6,
"mov eax, dword ptr fs:[0]"
],
[
1869001328,
1,
"push eax"
],
[
1869001329,
3,
"sub esp, 0x3c"
],
[
1869001332,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1869001337,
2,
"xor eax, ebp"
],
[
1869001339,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1869001342,
1,
"push ebx"
],
[
1869001343,
1,
"push esi"
],
[
1869001344,
1,
"push edi"
],
[
1869001345,
1,
"push eax"
],
[
1869001346,
3,
"lea eax, [ebp - 0xc]"
],
[
1869001349,
6,
"mov dword ptr fs:[0], eax"
],
[
1869001355,
2,
"mov ebx, ecx"
],
[
1869001357,
6,
"mov eax, dword ptr [ebx + 0x134]"
],
[
1869001363,
6,
"lea edi, [ebx + 0x130]"
],
[
1869001369,
2,
"and eax, dword ptr [edi]"
],
[
1869001371,
3,
"cmp eax, -1"
],
[
1869001374,
2,
"jne 0x6f66b2a4"
],
[
1869001376,
2,
"xor eax, eax"
],
[
1869001378,
2,
"jmp 0x6f66b2ab"
],
[
1869001380,
2,
"mov ecx, edi"
],
[
1869001382,
5,
"call 0x6f044150"
],
[
1869001387,
2,
"xor esi, esi"
],
[
1869001389,
3,
"mov dword ptr [ebp - 0x40], eax"
],
[
1869001392,
3,
"mov dword ptr [ebp - 0x44], esi"
],
[
1869001395,
3,
"mov dword ptr [ebp - 4], esi"
],
[
1869001398,
2,
"test eax, eax"
],
[
1869001400,
2,
"je 0x6f66b2e7"
],
[
1869001402,
5,
"call 0x6f667330"
],
[
1869001407,
3,
"mov ecx, dword ptr [ebp - 0x40]"
],
[
1869001410,
2,
"mov edi, eax"
],
[
1869001412,
2,
"mov edx, dword ptr [ecx]"
],
[
1869001414,
3,
"call dword ptr [edx + 0x1c]"
],
[
1869001417,
2,
"mov edx, edi"
],
[
1869001419,
2,
"mov ecx, eax"
],
[
1869001421,
5,
"call 0x6f02fbf0"
],
[
1869001426,
6,
"lea edi, [ebx + 0x130]"
],
[
1869001432,
2,
"test eax, eax"
],
[
1869001434,
2,
"je 0x6f66b2e7"
],
[
1869001436,
3,
"mov eax, dword ptr [ebp - 0x40]"
],
[
1869001439,
2,
"mov esi, eax"
],
[
1869001441,
3,
"mov dword ptr [ebp - 0x44], esi"
],
[
1869001444,
3,
"inc dword ptr [eax + 4]"
],
[
1869001447,
7,
"mov dword ptr [ebp - 4], 1"
],
[
1869001454,
2,
"test esi, esi"
],
[
1869001456,
6,
"jne 0x6f66b391"
],
[
1869001462,
5,
"call 0x6f667330"
],
[
1869001467,
2,
"mov ecx, eax"
],
[
1869001469,
3,
"mov dword ptr [ebp - 0x40], eax"
],
[
1869001472,
5,
"call 0x6f0219f0"
],
[
1869001477,
3,
"mov edx, dword ptr [ebp - 0x40]"
],
[
1869001480,
3,
"lea ecx, [ebp - 0x3c]"
],
[
1869001483,
3,
"push dword ptr [eax + 0x70]"
],
[
1869001486,
5,
"call 0x6f038b20"
],
[
1869001491,
2,
"push 1"
],
[
1869001493,
3,
"lea edx, [esi + 1]"
],
[
1869001496,
7,
"mov dword ptr [ebp - 0x18], 0xffffffff"
],
[
1869001503,
3,
"lea ecx, [ebp - 0x3c]"
],
[
1869001506,
5,
"call 0x6f1012b0"
],
[
1869001511,
3,
"mov ecx, dword ptr [eax + 0x54]"
],
[
1869001514,
3,
"mov dword ptr [ebp - 0x48], ecx"
],
[
1869001517,
2,
"test ecx, ecx"
],
[
1869001519,
2,
"je 0x6f66b34d"
],
[
1869001521,
2,
"mov eax, dword ptr [ecx]"
],
[
1869001523,
3,
"call dword ptr [eax + 0x1c]"
],
[
1869001526,
3,
"mov edx, dword ptr [ebp - 0x40]"
],
[
1869001529,
2,
"mov ecx, eax"
],
[
1869001531,
5,
"call 0x6f02fbf0"
],
[
1869001536,
2,
"test eax, eax"
],
[
1869001538,
2,
"je 0x6f66b34d"
],
[
1869001540,
3,
"mov esi, dword ptr [ebp - 0x48]"
],
[
1869001543,
3,
"mov dword ptr [ebp - 0x44], esi"
],
[
1869001546,
3,
"inc dword ptr [esi + 4]"
],
[
1869001549,
2,
"test esi, esi"
],
[
1869001551,
2,
"je 0x6f66b384"
],
[
1869001553,
3,
"mov edx, dword ptr [esi + 0x10]"
],
[
1869001556,
3,
"mov ecx, dword ptr [esi + 0xc]"
],
[
1869001559,
5,
"call 0x6f037350"
],
[
1869001564,
2,
"test eax, eax"
],
[
1869001566,
2,
"je 0x6f66b384"
],
[
1869001568,
2,
"xor ecx, ecx"
],
[
1869001570,
7,
"cmp dword ptr [eax + 0xc], 0x2b61676c"
],
[
1869001577,
3,
"sete cl"
],
[
1869001580,
2,
"xor edx, edx"
],
[
1869001582,
2,
"test ecx, ecx"
],
[
1869001584,
3,
"cmovne edx, eax"
],
[
1869001587,
2,
"test edx, edx"
],
[
1869001589,
2,
"je 0x6f66b384"
],
[
1869001591,
3,
"mov eax, dword ptr [edx + 0x14]"
],
[
1869001594,
2,
"mov dword ptr [edi], eax"
],
[
1869001596,
3,
"mov eax, dword ptr [edx + 0x18]"
],
[
1869001599,
3,
"mov dword ptr [edi + 4], eax"
],
[
1869001602,
2,
"jmp 0x6f66b391"
],
[
1869001604,
7,
"mov dword ptr [edi + 4], 0xffffffff"
],
[
1869001611,
6,
"mov dword ptr [edi], 0xffffffff"
],
[
1869001617,
3,
"mov edi, dword ptr [ebp + 8]"
],
[
1869001620,
2,
"mov ecx, edi"
],
[
1869001622,
5,
"call 0x6f6527b0"
],
[
1869001627,
3,
"push dword ptr [ebp + 0xc]"
],
[
1869001630,
2,
"mov ecx, esi"
],
[
1869001632,
3,
"mov dword ptr [ebp - 0x40], eax"
],
[
1869001635,
1,
"push edi"
],
[
1869001636,
5,
"call 0x6f66b210"
],
[
1869001641,
2,
"test eax, eax"
],
[
1869001643,
2,
"je 0x6f66b3e5"
],
[
1869001645,
7,
"test dword ptr [ebx + 0x5c], 0x1000000"
],
[
1869001652,
2,
"je 0x6f66b3cb"
],
[
1869001654,
2,
"mov ecx, ebx"
],
[
1869001656,
5,
"call 0x6f633980"
],
[
1869001661,
3,
"mov eax, dword ptr [ebp - 0x40]"
],
[
1869001664,
2,
"test eax, eax"
],
[
1869001666,
2,
"je 0x6f66b3ce"
],
[
1869001668,
2,
"mov ecx, ebx"
],
[
1869001670,
5,
"call 0x6f67fb00"
],
[
1869001675,
3,
"mov eax, dword ptr [ebp - 0x40]"
],
[
1869001678,
7,
"test dword ptr [ebx + 0x5c], 0x40000000"
],
[
1869001685,
2,
"je 0x6f66b3e5"
],
[
1869001687,
2,
"test eax, eax"
],
[
1869001689,
2,
"je 0x6f66b3e5"
],
[
1869001691,
2,
"mov eax, dword ptr [ebx]"
],
[
1869001693,
2,
"mov ecx, ebx"
],
[
1869001695,
6,
"call dword ptr [eax + 0xb4]"
],
[
1869001701,
2,
"mov ecx, edi"
],
[
1869001703,
7,
"mov dword ptr [ebp - 4], 0xffffffff"
],
[
1869001710,
5,
"mov eax, 1"
],
[
1869001715,
3,
"shl ax, cl"
],
[
1869001718,
4,
"or word ptr [ebx + 0x2c], ax"
],
[
1869001722,
2,
"test esi, esi"
],
[
1869001724,
2,
"je 0x6f66b409"
],
[
1869001726,
3,
"dec dword ptr [esi + 4]"
],
[
1869001729,
2,
"jne 0x6f66b409"
],
[
1869001731,
2,
"mov eax, dword ptr [esi]"
],
[
1869001733,
2,
"mov ecx, esi"
],
[
1869001735,
2,
"call dword ptr [eax]"
],
[
1869001737,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1869001740,
7,
"mov dword ptr fs:[0], ecx"
],
[
1869001747,
1,
"pop ecx"
],
[
1869001748,
1,
"pop edi"
],
[
1869001749,
1,
"pop esi"
],
[
1869001750,
1,
"pop ebx"
],
[
1869001751,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1869001754,
2,
"xor ecx, ebp"
],
[
1869001756,
5,
"call 0x6f771125"
],
[
1869001761,
2,
"mov esp, ebp"
],
[
1869001763,
1,
"pop ebp"
],
[
1869001764,
3,
"ret 8"
]
],
"term": "ret 8",
"r624_join": true,
"out_calls": [
[
1869001382,
"0x6f044150"
],
[
1869001402,
"0x6f667330"
],
[
1869001421,
"0x6f02fbf0"
],
[
1869001462,
"0x6f667330"
],
[
1869001472,
"0x6f0219f0"
],
[
1869001486,
"0x6f038b20"
],
[
1869001506,
"0x6f1012b0"
],
[
1869001531,
"0x6f02fbf0"
],
[
1869001559,
"0x6f037350"
],
[
1869001622,
"0x6f6527b0"
],
[
1869001636,
"0x6f66b210"
],
[
1869001656,
"0x6f633980"
],
[
1869001670,
"0x6f67fb00"
],
[
1869001756,
"0x6f771125"
]
],
"vt_calls": [
[
1869001414,
"call dword ptr [edx + 0x1c]"
],
[
1869001523,
"call dword ptr [eax + 0x1c]"
],
[
1869001695,
"call dword ptr [eax + 0xb4]"
],
[
1869001735,
"call dword ptr [eax]"
]
]
},
"0x6f6bb9e0": {
"start": 1869330912,
"end": 1869331149,
"bytes": 237,
"insns": 89,
"boundary": "ret+cc(3)",
"sha": "718b2b6cd23412a535b6960dc7f7a16933b83cb9ea49186e8aa3c33cd631a062",
"head8": "558bec8b55088b42",
"seq": [
[
1869330912,
1,
"push ebp"
],
[
1869330913,
2,
"mov ebp, esp"
],
[
1869330915,
3,
"mov edx, dword ptr [ebp + 8]"
],
[
1869330918,
3,
"mov eax, dword ptr [edx + 8]"
],
[
1869330921,
5,
"add eax, 0xfff2fe3f"
],
[
1869330926,
3,
"cmp eax, 0xa"
],
[
1869330929,
2,
"ja 0x6f6bba3b"
],
[
1869330931,
7,
"movzx eax, byte ptr [eax + 0x6f6bba58]"
],
[
1869330938,
7,
"jmp dword ptr [eax*4 + 0x6f6bba44]"
],
[
1869330945,
5,
"call 0x6f6bc6c0"
],
[
1869330950,
5,
"mov eax, 1"
],
[
1869330955,
1,
"pop ebp"
],
[
1869330956,
3,
"ret 4"
],
[
1869330959,
5,
"call 0x6f6bbf80"
],
[
1869330964,
5,
"mov eax, 1"
],
[
1869330969,
1,
"pop ebp"
],
[
1869330970,
3,
"ret 4"
],
[
1869330973,
1,
"push edx"
],
[
1869330974,
5,
"call 0x6f6bab20"
],
[
1869330979,
5,
"mov eax, 1"
],
[
1869330984,
1,
"pop ebp"
],
[
1869330985,
3,
"ret 4"
],
[
1869330988,
1,
"push edx"
],
[
1869330989,
5,
"call 0x6f6bb810"
],
[
1869330994,
5,
"mov eax, 1"
],
[
1869330999,
1,
"pop ebp"
],
[
1869331000,
3,
"ret 4"
],
[
1869331003,
3,
"mov dword ptr [ebp + 8], edx"
],
[
1869331006,
1,
"pop ebp"
],
[
1869331007,
5,
"jmp 0x6f6bb960"
],
[
1869331012,
6,
"add dword ptr [edx - 0x45f09095], edi"
],
[
1869331018,
4,
"imul ebp, dword ptr [edi + 0x1d], -0x46"
],
[
1869331022,
4,
"imul ebp, dword ptr [edi + 0x2c], -0x46"
],
[
1869331026,
4,
"imul ebp, dword ptr [edi + 0x3b], -0x46"
],
[
1869331030,
4,
"imul ebp, dword ptr [edi], 1"
],
[
1869331034,
2,
"add al, 4"
],
[
1869331036,
2,
"add al, 4"
],
[
1869331038,
2,
"add al, 2"
],
[
1869331040,
2,
"add al, 4"
],
[
1869331042,
2,
"add ecx, esp"
],
[
1869331044,
1,
"int3"
],
[
1869331045,
1,
"int3"
],
[
1869331046,
1,
"int3"
],
[
1869331047,
1,
"int3"
],
[
1869331048,
1,
"int3"
],
[
1869331049,
1,
"int3"
],
[
1869331050,
1,
"int3"
],
[
1869331051,
1,
"int3"
],
[
1869331052,
1,
"int3"
],
[
1869331053,
1,
"int3"
],
[
1869331054,
1,
"int3"
],
[
1869331055,
1,
"int3"
],
[
1869331056,
1,
"push esi"
],
[
1869331057,
1,
"push edi"
],
[
1869331058,
2,
"mov esi, ecx"
],
[
1869331060,
5,
"call 0x6f6a10d0"
],
[
1869331065,
3,
"mov eax, dword ptr [esi + 0x7c]"
],
[
1869331068,
3,
"lea ecx, [esi + 0x78]"
],
[
1869331071,
2,
"and eax, dword ptr [ecx]"
],
[
1869331073,
3,
"cmp eax, -1"
],
[
1869331076,
2,
"jne 0x6f6bba8a"
],
[
1869331078,
2,
"xor edi, edi"
],
[
1869331080,
2,
"jmp 0x6f6bba91"
],
[
1869331082,
5,
"call 0x6f044150"
],
[
1869331087,
2,
"mov edi, eax"
],
[
1869331089,
4,
"test byte ptr [esi + 0x20], 2"
],
[
1869331093,
2,
"je 0x6f6bbaca"
],
[
1869331095,
4,
"cmp dword ptr [esi + 0x28], 0"
],
[
1869331099,
2,
"je 0x6f6bbaca"
],
[
1869331101,
2,
"test edi, edi"
],
[
1869331103,
2,
"je 0x6f6bbaca"
],
[
1869331105,
2,
"mov ecx, edi"
],
[
1869331107,
5,
"call 0x6f037810"
],
[
1869331112,
2,
"test eax, eax"
],
[
1869331114,
2,
"je 0x6f6bbaca"
],
[
1869331116,
3,
"mov eax, dword ptr [esi + 0x4c]"
],
[
1869331119,
2,
"test eax, eax"
],
[
1869331121,
2,
"je 0x6f6bbaca"
],
[
1869331123,
2,
"push 0"
],
[
1869331125,
3,
"push dword ptr [esi + 0x28]"
],
[
1869331128,
2,
"mov ecx, edi"
],
[
1869331130,
1,
"push eax"
],
[
1869331131,
5,
"call 0x6f6a0ad0"
],
[
1869331136,
3,
"lea edx, [esi + 0x50]"
],
[
1869331139,
2,
"mov ecx, eax"
],
[
1869331141,
5,
"call 0x6f184d50"
],
[
1869331146,
1,
"pop edi"
],
[
1869331147,
1,
"pop esi"
],
[
1869331148,
1,
"ret"
]
],
"term": "ret",
"r624_join": true,
"out_calls": [
[
1869330945,
"0x6f6bc6c0"
],
[
1869330959,
"0x6f6bbf80"
],
[
1869330974,
"0x6f6bab20"
],
[
1869330989,
"0x6f6bb810"
],
[
1869331060,
"0x6f6a10d0"
],
[
1869331082,
"0x6f044150"
],
[
1869331107,
"0x6f037810"
],
[
1869331131,
"0x6f6a0ad0"
],
[
1869331141,
"0x6f184d50"
]
],
"vt_calls": []
},
"0x6f89ba40": {
"start": 1871297088,
"end": 1871297460,
"bytes": 372,
"insns": 135,
"boundary": "ret+cc(12)",
"sha": "99d278f20f1be3ee97ec207215c586a670e6e72aa577259dc13085da64518509",
"head8": "558bec6aff683017",
"seq": [
[
1871297088,
1,
"push ebp"
],
[
1871297089,
2,
"mov ebp, esp"
],
[
1871297091,
2,
"push -1"
],
[
1871297093,
5,
"push 0x6f941730"
],
[
1871297098,
6,
"mov eax, dword ptr fs:[0]"
],
[
1871297104,
1,
"push eax"
],
[
1871297105,
1,
"push ecx"
],
[
1871297106,
1,
"push ebx"
],
[
1871297107,
1,
"push esi"
],
[
1871297108,
1,
"push edi"
],
[
1871297109,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1871297114,
2,
"xor eax, ebp"
],
[
1871297116,
1,
"push eax"
],
[
1871297117,
3,
"lea eax, [ebp - 0xc]"
],
[
1871297120,
6,
"mov dword ptr fs:[0], eax"
],
[
1871297126,
2,
"mov eax, ecx"
],
[
1871297128,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1871297131,
3,
"lea ecx, [eax + 0x28]"
],
[
1871297134,
3,
"mov eax, dword ptr [ecx + 4]"
],
[
1871297137,
2,
"and eax, dword ptr [ecx]"
],
[
1871297139,
3,
"cmp eax, -1"
],
[
1871297142,
2,
"jne 0x6f89baf3"
],
[
1871297144,
2,
"xor esi, esi"
],
[
1871297146,
2,
"xor edi, edi"
],
[
1871297148,
2,
"xor ebx, ebx"
],
[
1871297150,
2,
"test edi, edi"
],
[
1871297152,
6,
"je 0x6f89bb3b"
],
[
1871297158,
2,
"push 1"
],
[
1871297160,
2,
"push 1"
],
[
1871297162,
2,
"push 0"
],
[
1871297164,
2,
"push 0"
],
[
1871297166,
5,
"call 0x6f3f82a0"
],
[
1871297171,
1,
"push eax"
],
[
1871297172,
2,
"mov ecx, edi"
],
[
1871297174,
5,
"call 0x6f46f440"
],
[
1871297179,
2,
"test eax, eax"
],
[
1871297181,
2,
"je 0x6f89bab2"
],
[
1871297183,
3,
"push dword ptr [ebp + 8]"
],
[
1871297186,
2,
"mov ecx, eax"
],
[
1871297188,
5,
"call 0x6f40f550"
],
[
1871297193,
3,
"cmp eax, -1"
],
[
1871297196,
6,
"jne 0x6f89bb7b"
],
[
1871297202,
2,
"push 1"
],
[
1871297204,
2,
"push 1"
],
[
1871297206,
2,
"push 0"
],
[
1871297208,
2,
"push 0"
],
[
1871297210,
5,
"call 0x6f3f8240"
],
[
1871297215,
1,
"push eax"
],
[
1871297216,
2,
"mov ecx, edi"
],
[
1871297218,
5,
"call 0x6f46f440"
],
[
1871297223,
2,
"test eax, eax"
],
[
1871297225,
2,
"je 0x6f89bade"
],
[
1871297227,
3,
"push dword ptr [ebp + 8]"
],
[
1871297230,
2,
"mov ecx, eax"
],
[
1871297232,
5,
"call 0x6f40f550"
],
[
1871297237,
3,
"cmp eax, -1"
],
[
1871297240,
6,
"jne 0x6f89bb7b"
],
[
1871297246,
2,
"test esi, esi"
],
[
1871297248,
2,
"je 0x6f89bb26"
],
[
1871297250,
3,
"mov eax, dword ptr [esi + 0x28]"
],
[
1871297253,
3,
"lea ecx, [esi + 0x24]"
],
[
1871297256,
2,
"and eax, dword ptr [ecx]"
],
[
1871297258,
3,
"cmp eax, -1"
],
[
1871297261,
2,
"jne 0x6f89bb10"
],
[
1871297263,
2,
"xor esi, esi"
],
[
1871297265,
2,
"jmp 0x6f89bb17"
],
[
1871297267,
5,
"call 0x6f044150"
],
[
1871297272,
2,
"mov esi, eax"
],
[
1871297274,
2,
"test esi, esi"
],
[
1871297276,
6,
"je 0x6f89ba7a"
],
[
1871297282,
2,
"mov ecx, esi"
],
[
1871297284,
5,
"call 0x6f038ae0"
],
[
1871297289,
2,
"mov edi, eax"
],
[
1871297291,
5,
"jmp 0x6f89ba7c"
],
[
1871297296,
5,
"call 0x6f044150"
],
[
1871297301,
2,
"mov esi, eax"
],
[
1871297303,
2,
"test esi, esi"
],
[
1871297305,
2,
"je 0x6f89bb28"
],
[
1871297307,
2,
"mov ecx, esi"
],
[
1871297309,
5,
"call 0x6f038ae0"
],
[
1871297314,
2,
"mov edi, eax"
],
[
1871297316,
2,
"jmp 0x6f89bb2a"
],
[
1871297318,
2,
"xor esi, esi"
],
[
1871297320,
2,
"mov edi, ebx"
],
[
1871297322,
2,
"xor eax, eax"
],
[
1871297324,
2,
"test esi, esi"
],
[
1871297326,
3,
"cmovne eax, ebx"
],
[
1871297329,
2,
"mov ebx, eax"
],
[
1871297331,
2,
"test edi, edi"
],
[
1871297333,
6,
"jne 0x6f89ba86"
],
[
1871297339,
3,
"mov eax, dword ptr [ebp - 0x10]"
],
[
1871297342,
6,
"mov ecx, dword ptr [0x6fbe4238]"
],
[
1871297348,
3,
"push dword ptr [eax + 0x24]"
],
[
1871297351,
5,
"call 0x6f1c3330"
],
[
1871297356,
2,
"mov ebx, eax"
],
[
1871297358,
2,
"xor esi, esi"
],
[
1871297360,
6,
"mov edi, dword ptr [ebx + 0x2b0]"
],
[
1871297366,
2,
"test edi, edi"
],
[
1871297368,
2,
"jle 0x6f89bb79"
],
[
1871297370,
6,
"lea ebx, [ebx]"
],
[
1871297376,
1,
"push esi"
],
[
1871297377,
2,
"mov ecx, ebx"
],
[
1871297379,
5,
"call 0x6f247c30"
],
[
1871297384,
2,
"test eax, eax"
],
[
1871297386,
2,
"je 0x6f89bb74"
],
[
1871297388,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1871297391,
3,
"cmp dword ptr [eax + 0x30], ecx"
],
[
1871297394,
2,
"je 0x6f89bb8f"
],
[
1871297396,
1,
"inc esi"
],
[
1871297397,
2,
"cmp esi, edi"
],
[
1871297399,
2,
"jl 0x6f89bb60"
],
[
1871297401,
2,
"xor eax, eax"
],
[
1871297403,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1871297406,
7,
"mov dword ptr fs:[0], ecx"
],
[
1871297413,
1,
"pop ecx"
],
[
1871297414,
1,
"pop edi"
],
[
1871297415,
1,
"pop esi"
],
[
1871297416,
1,
"pop ebx"
],
[
1871297417,
2,
"mov esp, ebp"
],
[
1871297419,
1,
"pop ebp"
],
[
1871297420,
3,
"ret 4"
],
[
1871297423,
2,
"mov edx, eax"
],
[
1871297425,
3,
"lea ecx, [ebp + 8]"
],
[
1871297428,
5,
"call 0x6f40f5f0"
],
[
1871297433,
2,
"mov ecx, eax"
],
[
1871297435,
5,
"call 0x6f052f30"
],
[
1871297440,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1871297443,
7,
"mov dword ptr fs:[0], ecx"
],
[
1871297450,
1,
"pop ecx"
],
[
1871297451,
1,
"pop edi"
],
[
1871297452,
1,
"pop esi"
],
[
1871297453,
1,
"pop ebx"
],
[
1871297454,
2,
"mov esp, ebp"
],
[
1871297456,
1,
"pop ebp"
],
[
1871297457,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1871297166,
"0x6f3f82a0"
],
[
1871297174,
"0x6f46f440"
],
[
1871297188,
"0x6f40f550"
],
[
1871297210,
"0x6f3f8240"
],
[
1871297218,
"0x6f46f440"
],
[
1871297232,
"0x6f40f550"
],
[
1871297267,
"0x6f044150"
],
[
1871297284,
"0x6f038ae0"
],
[
1871297296,
"0x6f044150"
],
[
1871297309,
"0x6f038ae0"
],
[
1871297351,
"0x6f1c3330"
],
[
1871297379,
"0x6f247c30"
],
[
1871297428,
"0x6f40f5f0"
],
[
1871297435,
"0x6f052f30"
]
],
"vt_calls": []
},
"0x6f89fef0": {
"start": 1871314672,
"end": 1871315245,
"bytes": 573,
"insns": 201,
"boundary": "ret+cc(3)",
"sha": "4a0eb6c9c17be964622f28e3077c96290a7a098d11efee70d467332fac46f063",
"head8": "558bec6aff684019",
"seq": [
[
1871314672,
1,
"push ebp"
],
[
1871314673,
2,
"mov ebp, esp"
],
[
1871314675,
2,
"push -1"
],
[
1871314677,
5,
"push 0x6f941940"
],
[
1871314682,
6,
"mov eax, dword ptr fs:[0]"
],
[
1871314688,
1,
"push eax"
],
[
1871314689,
3,
"sub esp, 0x18"
],
[
1871314692,
1,
"push ebx"
],
[
1871314693,
1,
"push esi"
],
[
1871314694,
1,
"push edi"
],
[
1871314695,
5,
"mov eax, dword ptr [0x6fb6a774]"
],
[
1871314700,
2,
"xor eax, ebp"
],
[
1871314702,
1,
"push eax"
],
[
1871314703,
3,
"lea eax, [ebp - 0xc]"
],
[
1871314706,
6,
"mov dword ptr fs:[0], eax"
],
[
1871314712,
2,
"mov eax, ecx"
],
[
1871314714,
3,
"mov dword ptr [ebp - 0x14], eax"
],
[
1871314717,
3,
"lea ecx, [eax + 0x28]"
],
[
1871314720,
3,
"mov eax, dword ptr [ecx + 4]"
],
[
1871314723,
2,
"and eax, dword ptr [ecx]"
],
[
1871314725,
3,
"cmp eax, -1"
],
[
1871314728,
6,
"jne 0x6f89ffdb"
],
[
1871314734,
2,
"xor esi, esi"
],
[
1871314736,
2,
"xor edi, edi"
],
[
1871314738,
7,
"mov dword ptr [ebp - 0x10], 0"
],
[
1871314745,
2,
"test edi, edi"
],
[
1871314747,
6,
"je 0x6f8a0075"
],
[
1871314753,
2,
"push 1"
],
[
1871314755,
2,
"push 1"
],
[
1871314757,
2,
"push 0"
],
[
1871314759,
2,
"push 0"
],
[
1871314761,
5,
"call 0x6f3f82a0"
],
[
1871314766,
1,
"push eax"
],
[
1871314767,
2,
"mov ecx, edi"
],
[
1871314769,
5,
"call 0x6f46f440"
],
[
1871314774,
2,
"mov ebx, eax"
],
[
1871314776,
2,
"test ebx, ebx"
],
[
1871314778,
6,
"je 0x6f89fff8"
],
[
1871314784,
2,
"mov edx, dword ptr [ebx]"
],
[
1871314786,
2,
"mov ecx, ebx"
],
[
1871314788,
2,
"push 0"
],
[
1871314790,
6,
"call dword ptr [edx + 0x32c]"
],
[
1871314796,
2,
"test eax, eax"
],
[
1871314798,
6,
"jne 0x6f8a002e"
],
[
1871314804,
3,
"lea eax, [ebp - 0x18]"
],
[
1871314807,
2,
"mov ecx, ebx"
],
[
1871314809,
1,
"push eax"
],
[
1871314810,
3,
"lea eax, [ebp - 0x1c]"
],
[
1871314813,
1,
"push eax"
],
[
1871314814,
3,
"push dword ptr [ebp + 8]"
],
[
1871314817,
5,
"call 0x6f3f9260"
],
[
1871314822,
2,
"test eax, eax"
],
[
1871314824,
6,
"je 0x6f8a0075"
],
[
1871314830,
3,
"mov eax, dword ptr [ebp - 0x14]"
],
[
1871314833,
3,
"mov ecx, dword ptr [ebp - 0x1c]"
],
[
1871314836,
2,
"push 1"
],
[
1871314838,
2,
"push 1"
],
[
1871314840,
3,
"mov edx, dword ptr [eax + 0x24]"
],
[
1871314843,
2,
"push 0"
],
[
1871314845,
2,
"push 0"
],
[
1871314847,
5,
"push 0x6fbb81d4"
],
[
1871314852,
5,
"push 0x6fbb81d4"
],
[
1871314857,
3,
"push dword ptr [ebp - 0x18]"
],
[
1871314860,
2,
"push 0"
],
[
1871314862,
5,
"call 0x6f67e640"
],
[
1871314867,
1,
"push eax"
],
[
1871314868,
2,
"mov ecx, edi"
],
[
1871314870,
5,
"call 0x6f662bf0"
],
[
1871314875,
2,
"mov ecx, edi"
],
[
1871314877,
5,
"call 0x6f675d20"
],
[
1871314882,
5,
"mov eax, 1"
],
[
1871314887,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1871314890,
7,
"mov dword ptr fs:[0], ecx"
],
[
1871314897,
1,
"pop ecx"
],
[
1871314898,
1,
"pop edi"
],
[
1871314899,
1,
"pop esi"
],
[
1871314900,
1,
"pop ebx"
],
[
1871314901,
2,
"mov esp, ebp"
],
[
1871314903,
1,
"pop ebp"
],
[
1871314904,
3,
"ret 4"
],
[
1871314907,
5,
"call 0x6f044150"
],
[
1871314912,
2,
"mov esi, eax"
],
[
1871314914,
2,
"test esi, esi"
],
[
1871314916,
6,
"je 0x6f89ff30"
],
[
1871314922,
2,
"mov ecx, esi"
],
[
1871314924,
5,
"call 0x6f038ae0"
],
[
1871314929,
2,
"mov edi, eax"
],
[
1871314931,
5,
"jmp 0x6f89ff32"
],
[
1871314936,
2,
"push 1"
],
[
1871314938,
2,
"push 1"
],
[
1871314940,
2,
"push 0"
],
[
1871314942,
2,
"push 0"
],
[
1871314944,
5,
"call 0x6f3f8240"
],
[
1871314949,
1,
"push eax"
],
[
1871314950,
2,
"mov ecx, edi"
],
[
1871314952,
5,
"call 0x6f46f440"
],
[
1871314957,
2,
"mov ebx, eax"
],
[
1871314959,
2,
"test ebx, ebx"
],
[
1871314961,
2,
"je 0x6f8a002e"
],
[
1871314963,
3,
"mov ecx, dword ptr [edi + 0x30]"
],
[
1871314966,
5,
"call 0x6f3dd030"
],
[
1871314971,
2,
"test eax, eax"
],
[
1871314973,
2,
"je 0x6f8a002e"
],
[
1871314975,
2,
"mov ecx, ebx"
],
[
1871314977,
5,
"call 0x6f400020"
],
[
1871314982,
2,
"test eax, eax"
],
[
1871314984,
6,
"je 0x6f8a00c7"
],
[
1871314990,
2,
"test esi, esi"
],
[
1871314992,
2,
"je 0x6f8a005c"
],
[
1871314994,
3,
"mov eax, dword ptr [esi + 0x28]"
],
[
1871314997,
3,
"lea ecx, [esi + 0x24]"
],
[
1871315000,
2,
"and eax, dword ptr [ecx]"
],
[
1871315002,
3,
"cmp eax, -1"
],
[
1871315005,
2,
"jne 0x6f8a0043"
],
[
1871315007,
2,
"xor esi, esi"
],
[
1871315009,
2,
"jmp 0x6f8a004a"
],
[
1871315011,
5,
"call 0x6f044150"
],
[
1871315016,
2,
"mov esi, eax"
],
[
1871315018,
2,
"test esi, esi"
],
[
1871315020,
2,
"je 0x6f8a005e"
],
[
1871315022,
2,
"mov ecx, esi"
],
[
1871315024,
5,
"call 0x6f038ae0"
],
[
1871315029,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1871315032,
2,
"mov edi, eax"
],
[
1871315034,
2,
"jmp 0x6f8a0063"
],
[
1871315036,
2,
"xor esi, esi"
],
[
1871315038,
3,
"mov ecx, dword ptr [ebp - 0x10]"
],
[
1871315041,
2,
"mov edi, ecx"
],
[
1871315043,
2,
"xor eax, eax"
],
[
1871315045,
2,
"test esi, esi"
],
[
1871315047,
3,
"cmovne eax, ecx"
],
[
1871315050,
3,
"mov dword ptr [ebp - 0x10], eax"
],
[
1871315053,
2,
"test edi, edi"
],
[
1871315055,
6,
"jne 0x6f89ff41"
],
[
1871315061,
3,
"mov eax, dword ptr [ebp - 0x14]"
],
[
1871315064,
6,
"mov ecx, dword ptr [0x6fbe4238]"
],
[
1871315070,
3,
"push dword ptr [eax + 0x24]"
],
[
1871315073,
5,
"call 0x6f1c3330"
],
[
1871315078,
2,
"mov ebx, eax"
],
[
1871315080,
2,
"xor esi, esi"
],
[
1871315082,
6,
"mov edi, dword ptr [ebx + 0x2b0]"
],
[
1871315088,
2,
"test edi, edi"
],
[
1871315090,
2,
"jle 0x6f8a00b1"
],
[
1871315092,
1,
"push esi"
],
[
1871315093,
2,
"mov ecx, ebx"
],
[
1871315095,
5,
"call 0x6f247c30"
],
[
1871315100,
2,
"test eax, eax"
],
[
1871315102,
2,
"je 0x6f8a00ac"
],
[
1871315104,
3,
"mov ecx, dword ptr [ebp + 8]"
],
[
1871315107,
3,
"cmp dword ptr [eax + 0x30], ecx"
],
[
1871315110,
6,
"je 0x6f89ffc2"
],
[
1871315116,
1,
"inc esi"
],
[
1871315117,
2,
"cmp esi, edi"
],
[
1871315119,
2,
"jl 0x6f8a0094"
],
[
1871315121,
2,
"xor eax, eax"
],
[
1871315123,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1871315126,
7,
"mov dword ptr fs:[0], ecx"
],
[
1871315133,
1,
"pop ecx"
],
[
1871315134,
1,
"pop edi"
],
[
1871315135,
1,
"pop esi"
],
[
1871315136,
1,
"pop ebx"
],
[
1871315137,
2,
"mov esp, ebp"
],
[
1871315139,
1,
"pop ebp"
],
[
1871315140,
3,
"ret 4"
],
[
1871315143,
2,
"mov eax, dword ptr [ebx]"
],
[
1871315145,
3,
"lea ecx, [ebp - 0x20]"
],
[
1871315148,
1,
"push ecx"
],
[
1871315149,
3,
"lea ecx, [ebp - 0x24]"
],
[
1871315152,
1,
"push ecx"
],
[
1871315153,
3,
"push dword ptr [ebp + 8]"
],
[
1871315156,
2,
"mov ecx, ebx"
],
[
1871315158,
6,
"call dword ptr [eax + 0x338]"
],
[
1871315164,
2,
"test eax, eax"
],
[
1871315166,
2,
"je 0x6f8a0075"
],
[
1871315168,
3,
"mov eax, dword ptr [ebp - 0x14]"
],
[
1871315171,
3,
"mov ecx, dword ptr [ebp - 0x24]"
],
[
1871315174,
2,
"push 1"
],
[
1871315176,
2,
"push 1"
],
[
1871315178,
3,
"mov edx, dword ptr [eax + 0x24]"
],
[
1871315181,
2,
"push 0"
],
[
1871315183,
2,
"push 0"
],
[
1871315185,
5,
"push 0x6fbb81d4"
],
[
1871315190,
5,
"push 0x6fbb81d4"
],
[
1871315195,
3,
"push dword ptr [ebp - 0x20]"
],
[
1871315198,
2,
"push 0"
],
[
1871315200,
5,
"call 0x6f67e640"
],
[
1871315205,
1,
"push eax"
],
[
1871315206,
2,
"mov ecx, edi"
],
[
1871315208,
5,
"call 0x6f662bf0"
],
[
1871315213,
2,
"mov ecx, edi"
],
[
1871315215,
5,
"call 0x6f675d20"
],
[
1871315220,
5,
"mov eax, 1"
],
[
1871315225,
3,
"mov ecx, dword ptr [ebp - 0xc]"
],
[
1871315228,
7,
"mov dword ptr fs:[0], ecx"
],
[
1871315235,
1,
"pop ecx"
],
[
1871315236,
1,
"pop edi"
],
[
1871315237,
1,
"pop esi"
],
[
1871315238,
1,
"pop ebx"
],
[
1871315239,
2,
"mov esp, ebp"
],
[
1871315241,
1,
"pop ebp"
],
[
1871315242,
3,
"ret 4"
]
],
"term": "ret 4",
"r624_join": true,
"out_calls": [
[
1871314761,
"0x6f3f82a0"
],
[
1871314769,
"0x6f46f440"
],
[
1871314817,
"0x6f3f9260"
],
[
1871314862,
"0x6f67e640"
],
[
1871314870,
"0x6f662bf0"
],
[
1871314877,
"0x6f675d20"
],
[
1871314907,
"0x6f044150"
],
[
1871314924,
"0x6f038ae0"
],
[
1871314944,
"0x6f3f8240"
],
[
1871314952,
"0x6f46f440"
],
[
1871314966,
"0x6f3dd030"
],
[
1871314977,
"0x6f400020"
],
[
1871315011,
"0x6f044150"
],
[
1871315024,
"0x6f038ae0"
],
[
1871315073,
"0x6f1c3330"
],
[
1871315095,
"0x6f247c30"
],
[
1871315200,
"0x6f67e640"
],
[
1871315208,
"0x6f662bf0"
],
[
1871315215,
"0x6f675d20"
]
],
"vt_calls": [
[
1871314790,
"call dword ptr [edx + 0x32c]"
],
[
1871315158,
"call dword ptr [eax + 0x338]"
]
]
}
},
"census": {
"0x6f045e90": {
"e8": [
"0x6f3da57e",
"0x6f3e9999",
"0x6f3e9a7b",
"0x6f3e9b58",
"0x6f51099b",
"0x6f6bab9b"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3da57e": {
"kind": "e8",
"after": "85c00f85de0000008b77508d",
"prev": [
"0x6f3da57d",
"push eax"
],
"host": "0x6f3da540",
"how": "outermost"
},
"0x6f3e9999": {
"kind": "e8",
"after": "85c0752e8bbb900000008bcb",
"prev": [
"0x6f3e9993",
"mov ecx, dword ptr [ebx + 0x84]"
],
"host": "0x6f3e9920",
"how": "outermost"
},
"0x6f3e9a7b": {
"kind": "e8",
"after": "85c07525ffb7b40000008bce",
"prev": [
"0x6f3e9a7a",
"push ebx"
],
"host": "0x6f3e9a00",
"how": "r624body"
},
"0x6f3e9b58": {
"kind": "e8",
"after": "85c0751cff77488bceff7744",
"prev": [
"0x6f3e9b57",
"push ebx"
],
"host": "0x6f3e9ae0",
"how": "outermost"
},
"0x6f51099b": {
"kind": "e8",
"after": "85c0752e8b8fcc0000005768",
"prev": [
"0x6f51099a",
"push ebx"
],
"host": "0x6f510920",
"how": "outermost"
},
"0x6f6bab9b": {
"kind": "e8",
"after": "85c0752e8b8fcc0000005768",
"prev": [
"0x6f6bab9a",
"push ebx"
],
"host": "0x6f6bab20",
"how": "outermost"
}
}
},
"0x6f0461f0": {
"e8": [
"0x6f3da664",
"0x6f3da98e",
"0x6f3e99cb",
"0x6f3e9aa4",
"0x6f3e9b78",
"0x6f407562",
"0x6f5109b1",
"0x6f6babb1",
"0x6f8add8c",
"0x6f8adfe5"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3da664": {
"kind": "e8",
"after": "5e5f5b8be55dc20400cccccc",
"prev": [
"0x6f3da663",
"push eax"
],
"host": "0x6f3da540",
"how": "outermost"
},
"0x6f3da98e": {
"kind": "e8",
"after": "ff75088bcbe8d30a29008bcf",
"prev": [
"0x6f3da98d",
"push eax"
],
"host": "0x6f3da8d0",
"how": "outermost"
},
"0x6f3e99cb": {
"kind": "e8",
"after": "c745fcffffffff85f6740bff",
"prev": [
"0x6f3e99ca",
"push eax"
],
"host": "0x6f3e9920",
"how": "outermost"
},
"0x6f3e9aa4": {
"kind": "e8",
"after": "c745fcffffffff85f6740bff",
"prev": [
"0x6f3e9aa3",
"push ebx"
],
"host": "0x6f3e9a00",
"how": "r624body"
},
"0x6f3e9b78": {
"kind": "e8",
"after": "c745fcffffffff85f6740bff",
"prev": [
"0x6f3e9b77",
"push ebx"
],
"host": "0x6f3e9ae0",
"how": "outermost"
},
"0x6f407562": {
"kind": "e8",
"after": "8b4d08f6415c04740b518bce",
"prev": [
"0x6f407561",
"push eax"
],
"host": "0x6f4074b0",
"how": "outermost"
},
"0x6f5109b1": {
"kind": "e8",
"after": "8b078bcf56ff905803000085",
"prev": [
"0x6f5109b0",
"push ebx"
],
"host": "0x6f510920",
"how": "outermost"
},
"0x6f6babb1": {
"kind": "e8",
"after": "8b078bcf56ff90bc00000085",
"prev": [
"0x6f6babb0",
"push ebx"
],
"host": "0x6f6bab20",
"how": "outermost"
},
"0x6f8add8c": {
"kind": "e8",
"after": "c745fcffffffff85f6740bff",
"prev": [
"0x6f8add8b",
"push edi"
],
"host": "0x6f8adc60",
"how": "outermost"
},
"0x6f8adfe5": {
"kind": "e8",
"after": "f6436c02752e8b8318010000",
"prev": [
"0x6f8adfe4",
"push edi"
],
"host": "0x6f8adf30",
"how": "outermost"
}
}
},
"0x6f046470": {
"e8": [
"0x6f3e9724",
"0x6f40751c",
"0x6f41d3ed",
"0x6f41d4ad",
"0x6f41d5f1",
"0x6f41d69c",
"0x6f41d767",
"0x6f41d851",
"0x6f5109cd",
"0x6f510b08",
"0x6f51312c",
"0x6f6babcd",
"0x6f6bad08",
"0x6f6bb88c",
"0x6f8aa673",
"0x6f8aa69d"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3e9724": {
"kind": "e8",
"after": "c645fc0085f6740bff4e0475",
"prev": [
"0x6f3e9723",
"push eax"
],
"host": "0x6f3e9680",
"how": "outermost"
},
"0x6f40751c": {
"kind": "e8",
"after": "8b4df0e83722f5ff8b4df0eb",
"prev": [
"0x6f407515",
"mov dword ptr [ebp - 4], 1"
],
"host": "0x6f4074b0",
"how": "outermost"
},
"0x6f41d3ed": {
"kind": "e8",
"after": "5e5f5b8be55dc20400cccccc",
"prev": [
"0x6f41d3ec",
"push eax"
],
"host": "0x6f41d310",
"how": "outermost"
},
"0x6f41d4ad": {
"kind": "e8",
"after": "6a00578bcee8b4fffdff837d",
"prev": [
"0x6f41d4ac",
"push eax"
],
"host": "0x6f41d400",
"how": "outermost"
},
"0x6f41d5f1": {
"kind": "e8",
"after": "c745fcffffffff85f6740bff",
"prev": [
"0x6f41d5eb",
"mov ecx, dword ptr [ecx + 0x84]"
],
"host": "0x6f41d560",
"how": "outermost"
},
"0x6f41d69c": {
"kind": "e8",
"after": "ffb7b40000008bceffb7b000",
"prev": [
"0x6f41d69b",
"push eax"
],
"host": "0x6f41d620",
"how": "r624body"
},
"0x6f41d767": {
"kind": "e8",
"after": "c745fcffffffff85f6740bff",
"prev": [
"0x6f41d764",
"mov ecx, dword ptr [ecx + 0x34]"
],
"host": "0x6f41d6e0",
"how": "outermost"
},
"0x6f41d851": {
"kind": "e8",
"after": "c645fc0085f6740bff4e0475",
"prev": [
"0x6f41d84b",
"mov ecx, dword ptr [edi + 0x84]"
],
"host": "0x6f41d7a0",
"how": "outermost"
},
"0x6f5109cd": {
"kind": "e8",
"after": "c745fcffffffff85f6740bff",
"prev": [
"0x6f5109cc",
"push ebx"
],
"host": "0x6f510920",
"how": "outermost"
},
"0x6f510b08": {
"kind": "e8",
"after": "8b078bcf56ff905c0300005f",
"prev": [
"0x6f510b02",
"mov ecx, dword ptr [edi + 0xcc]"
],
"host": "0x6f510af0",
"how": "outermost"
},
"0x6f51312c": {
"kind": "e8",
"after": "8b078bcf56ff905c030000c7",
"prev": [
"0x6f51312b",
"push eax"
],
"host": "0x6f5130b0",
"how": "outermost"
},
"0x6f6babcd": {
"kind": "e8",
"after": "c745fcffffffff85f6740bff",
"prev": [
"0x6f6babcc",
"push ebx"
],
"host": "0x6f6bab20",
"how": "outermost"
},
"0x6f6bad08": {
"kind": "e8",
"after": "8b078bcf56ff90c00000005f",
"prev": [
"0x6f6bad02",
"mov ecx, dword ptr [edi + 0xcc]"
],
"host": "0x6f6bacf0",
"how": "outermost"
},
"0x6f6bb88c": {
"kind": "e8",
"after": "8b078bcf56ff90c0000000c7",
"prev": [
"0x6f6bb88b",
"push eax"
],
"host": "0x6f6bb810",
"how": "outermost"
},
"0x6f8aa673": {
"kind": "e8",
"after": "6aff536a018bcfe85caeffff",
"prev": [
"0x6f8aa672",
"push esi"
],
"host": "0x6f8aa520",
"how": "outermost"
},
"0x6f8aa69d": {
"kind": "e8",
"after": "6aff536a008bcfe832aeffff",
"prev": [
"0x6f8aa69c",
"push esi"
],
"host": "0x6f8aa520",
"how": "outermost"
}
}
},
"0x6f34f1a0": {
"e8": [
"0x6f358ca3"
],
"e9": [],
"dw": {},
"windows": {
"0x6f358ca3": {
"kind": "e8",
"after": "5ec3cccccccccccc558bec56",
"prev": [
"0x6f358ca1",
"mov ecx, eax"
],
"host": "0x6f358c90",
"how": "r624body"
}
}
},
"0x6f3dac10": {
"e8": [
"0x6f40637d"
],
"e9": [],
"dw": {},
"windows": {
"0x6f40637d": {
"kind": "e8",
"after": "8b4d08be01000000c745fcff",
"prev": [
"0x6f40637b",
"mov ecx, edi"
],
"host": "0x6f406310",
"how": "outermost"
}
}
},
"0x6f3df340": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6f9aaa98"
]
},
"windows": {}
},
"0x6f3e00c0": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6f9a9930"
]
},
"windows": {}
},
"0x6f3e4a20": {
"e8": [
"0x6f407b16"
],
"e9": [],
"dw": {},
"windows": {
"0x6f407b16": {
"kind": "e8",
"after": "b8010000008b4df464890d00",
"prev": [
"0x6f407b13",
"ret 4"
],
"host": "0x6f407960",
"how": "outermost"
}
}
},
"0x6f3e4c50": {
"e8": [
"0x6f405ebd",
"0x6f407930",
"0x6f408a95",
"0x6f4091b4"
],
"e9": [],
"dw": {},
"windows": {
"0x6f405ebd": {
"kind": "e8",
"after": "c3cccccccccccccccccccccc",
"prev": [
"0x6f405ebb",
"push 1"
],
"host": "0x6f405eb0",
"how": "ccpad"
},
"0x6f407930": {
"kind": "e8",
"after": "b8010000005f8be55dc20400",
"prev": [
"0x6f40792e",
"mov ecx, edi"
],
"host": "0x6f407830",
"how": "outermost"
},
"0x6f408a95": {
"kind": "e8",
"after": "5e5dc20400cc558bec518b45",
"prev": [
"0x6f408a93",
"mov ecx, esi"
],
"host": "0x6f408a70",
"how": "outermost"
},
"0x6f4091b4": {
"kind": "e8",
"after": "c3cccccccccccc558bec6aff",
"prev": [
"0x6f4091b2",
"push 1"
],
"host": "0x6f4091b0",
"how": "ccpad"
}
}
},
"0x6f3f0360": {
"e8": [
"0x6f407706"
],
"e9": [],
"dw": {},
"windows": {
"0x6f407706": {
"kind": "e8",
"after": "eb138b06ff9060030000eb09",
"prev": [
"0x6f407703",
"ret 4"
],
"host": "0x6f4075b0",
"how": "outermost"
}
}
},
"0x6f3f90a0": {
"e8": [],
"e9": [],
"dw": {},
"windows": {}
},
"0x6f3f9170": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6f9a991c"
]
},
"windows": {}
},
"0x6f3f9260": {
"e8": [
"0x6f89ff81"
],
"e9": [],
"dw": {},
"windows": {
"0x6f89ff81": {
"kind": "e8",
"after": "85c00f84e70000008b45ec8b",
"prev": [
"0x6f89ff7e",
"push dword ptr [ebp + 8]"
],
"host": "0x6f89fef0",
"how": "outermost"
}
}
},
"0x6f3fb230": {
"e8": [
"0x6f3dcbed",
"0x6f3ddb92",
"0x6f40bcb2",
"0x6f416967"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3dcbed": {
"kind": "e8",
"after": "8d4f508bf0e864ccc5ff8bc8",
"prev": [
"0x6f3dcbeb",
"mov edi, eax"
],
"host": "0x6f3dcbd0",
"how": "r624body"
},
"0x6f3ddb92": {
"kind": "e8",
"after": "8bd08d4d10e8ef5fc7ff8bd0",
"prev": [
"0x6f3ddb91",
"push eax"
],
"host": "0x6f3ddb10",
"how": "outermost"
},
"0x6f40bcb2": {
"kind": "e8",
"after": "f7d88bcf50e84f1ee3ff6a00",
"prev": [
"0x6f40bcb0",
"mov ecx, esi"
],
"host": "0x6f40bc30",
"how": "outermost"
},
"0x6f416967": {
"kind": "e8",
"after": "8b8dd8feffff8bd3508d45dc",
"prev": [
"0x6f416965",
"mov ecx, edi"
],
"host": "0x6f416860",
"how": "outermost"
}
}
},
"0x6f400710": {
"e8": [
"0x6f3e9648"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3e9648": {
"kind": "e8",
"after": "8b4df464890d00000000595f",
"prev": [
"0x6f3e9646",
"mov ecx, ebx"
],
"host": "0x6f3e9500",
"how": "outermost"
}
}
},
"0x6f404910": {
"e8": [
"0x6f3dcc21",
"0x6f3ddbc6",
"0x6f40bcc9",
"0x6f41695f"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3dcc21": {
"kind": "e8",
"after": "8d4f608bf0e830ccc5ff8bc8",
"prev": [
"0x6f3dcc1e",
"mov ecx, dword ptr [ebp + 8]"
],
"host": "0x6f3dcbd0",
"how": "r624body"
},
"0x6f3ddbc6": {
"kind": "e8",
"after": "8bd08d4d10e8bb5fc7ff8bd0",
"prev": [
"0x6f3ddbc5",
"push eax"
],
"host": "0x6f3ddb10",
"how": "outermost"
},
"0x6f40bcc9": {
"kind": "e8",
"after": "f7d88bcf50e8781ee3ffff75",
"prev": [
"0x6f40bcc7",
"mov ecx, esi"
],
"host": "0x6f40bc30",
"how": "outermost"
},
"0x6f41695f": {
"kind": "e8",
"after": "508bcfe8c448feff8b8dd8fe",
"prev": [
"0x6f41695d",
"mov ecx, edi"
],
"host": "0x6f416860",
"how": "outermost"
}
}
},
"0x6f404b00": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6f9aaa10"
]
},
"windows": {}
},
"0x6f404b90": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6f9a9920"
]
},
"windows": {}
},
"0x6f404cd0": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6f9aa6b8"
]
},
"windows": {}
},
"0x6f405270": {
"e8": [
"0x6f3ddc6b",
"0x6f3e4c38",
"0x6f407a3b"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3ddc6b": {
"kind": "e8",
"after": "8bcee8e96b00005f5b5e8be5",
"prev": [
"0x6f3ddc69",
"mov ecx, esi"
],
"host": "0x6f3ddb10",
"how": "outermost"
},
"0x6f3e4c38": {
"kind": "e8",
"after": "8bcbe81cfcffff5b8be55dc3",
"prev": [
"0x6f3e4c36",
"mov ecx, ebx"
],
"host": "0x6f3e4a20",
"how": "outermost"
},
"0x6f407a3b": {
"kind": "e8",
"after": "e9d60000003dc4010d000f84",
"prev": [
"0x6f407a39",
"mov ecx, edi"
],
"host": "0x6f407960",
"how": "outermost"
}
}
},
"0x6f405770": {
"e8": [
"0x6f40f10b"
],
"e9": [
"0x6f4053be"
],
"dw": {},
"windows": {
"0x6f40f10b": {
"kind": "e8",
"after": "5e8be55dc3cccccccccccccc",
"prev": [
"0x6f40f10a",
"ret"
],
"host": "0x6f40f0b0",
"how": "outermost"
},
"0x6f4053be": {
"kind": "e9",
"after": "5ec3cccccccccccccccccccc",
"prev": [
"0x6f4053bd",
"pop esi"
],
"host": "0x6f4053a0",
"how": "r624body"
}
}
},
"0x6f405800": {
"e8": [
"0x6f40f101"
],
"e9": [
"0x6f3fc71e"
],
"dw": {},
"windows": {
"0x6f40f101": {
"kind": "e8",
"after": "5e8be55dc3e86066ffff5e8b",
"prev": [
"0x6f40f0ff",
"jb 0x6f40f10b"
],
"host": "0x6f40f0b0",
"how": "outermost"
},
"0x6f3fc71e": {
"kind": "e9",
"after": "5ec3cccccccccccccccccccc",
"prev": [
"0x6f3fc71d",
"pop esi"
],
"host": "0x6f3fc700",
"how": "r624body"
}
}
},
"0x6f408d70": {
"e8": [
"0x6f40786b"
],
"e9": [],
"dw": {},
"windows": {
"0x6f40786b": {
"kind": "e8",
"after": "b8010000005f8be55dc20400",
"prev": [
"0x6f407869",
"mov ecx, edi"
],
"host": "0x6f407830",
"how": "outermost"
}
}
},
"0x6f40bc30": {
"e8": [
"0x6f407adf"
],
"e9": [],
"dw": {},
"windows": {
"0x6f407adf": {
"kind": "e8",
"after": "8b4d08be01000000c745fcff",
"prev": [
"0x6f407add",
"mov ecx, edi"
],
"host": "0x6f407960",
"how": "outermost"
}
}
},
"0x6f40c050": {
"e8": [
"0x6f40c037"
],
"e9": [],
"dw": {},
"windows": {
"0x6f40c037": {
"kind": "e8",
"after": "463b75fc72be5f5e5b8be55d",
"prev": [
"0x6f40c035",
"mov ecx, edi"
],
"host": "0x6f40bfe0",
"how": "r624body"
}
}
},
"0x6f40f550": {
"e8": [
"0x6f89baa4",
"0x6f89bad0"
],
"e9": [],
"dw": {},
"windows": {
"0x6f89baa4": {
"kind": "e8",
"after": "83f8ff0f85c90000006a016a",
"prev": [
"0x6f89baa2",
"mov ecx, eax"
],
"host": "0x6f89ba40",
"how": "outermost"
},
"0x6f89bad0": {
"kind": "e8",
"after": "83f8ff0f859d00000085f674",
"prev": [
"0x6f89bace",
"mov ecx, eax"
],
"host": "0x6f89ba40",
"how": "outermost"
}
}
},
"0x6f412f90": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6f9aa960"
]
},
"windows": {}
},
"0x6f413760": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6f9a97a4"
]
},
"windows": {}
},
"0x6f413af0": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6f9aa608"
]
},
"windows": {}
},
"0x6f413d30": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6f9aa964"
]
},
"windows": {}
},
"0x6f413e80": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6f9a97a8"
]
},
"windows": {}
},
"0x6f413f40": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6f9aa60c"
]
},
"windows": {}
},
"0x6f4156c0": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6f9aaa38"
]
},
"windows": {}
},
"0x6f416400": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6f9a987c"
]
},
"windows": {}
},
"0x6f416860": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6f9aa6e0"
]
},
"windows": {}
},
"0x6f46e0b0": {
"e8": [
"0x6f5b6401",
"0x6f5c9a19",
"0x6f5c9b71",
"0x6f5cacc2"
],
"e9": [
"0x6f5b638e"
],
"dw": {},
"windows": {
"0x6f5b6401": {
"kind": "e8",
"after": "816620ffffff7f8bce5ee94b",
"prev": [
"0x6f5b63ff",
"mov ecx, eax"
],
"host": "0x6f5b63f0",
"how": "outermost"
},
"0x6f5c9a19": {
"kind": "e8",
"after": "ff750c8bcfff7508e8e561f7",
"prev": [
"0x6f5c9a16",
"mov ecx, dword ptr [ebp + 8]"
],
"host": "0x6f5c9a10",
"how": "outermost"
},
"0x6f5c9b71": {
"kind": "e8",
"after": "5dc20800cccccccccccc558b",
"prev": [
"0x6f5c9b6e",
"mov ecx, dword ptr [ebp + 8]"
],
"host": "0x6f5c9b60",
"how": "outermost"
},
"0x6f5cacc2": {
"kind": "e8",
"after": "5f5e5b5dc21400cccc558bec",
"prev": [
"0x6f5cacc0",
"mov ecx, esi"
],
"host": "0x6f5cac20",
"how": "outermost"
},
"0x6f5b638e": {
"kind": "e9",
"after": "cccccccccccccccccccccccc",
"prev": [
"0x6f5b638c",
"mov ecx, eax"
],
"host": "0x6f5b6380",
"how": "ccpad"
}
}
},
"0x6f52f3e0": {
"e8": [],
"e9": [],
"dw": {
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
"windows": {}
},
"0x6f563d20": {
"e8": [
"0x6f4e53fa"
],
"e9": [],
"dw": {
".rdata": [
"0x6f9d79f4"
]
},
"windows": {
"0x6f4e53fa": {
"kind": "e8",
"after": "6a006a006a006a018bcfe872",
"prev": [
"0x6f4e53f9",
"push ebx"
],
"host": "0x6f4e53c0",
"how": "outermost"
}
}
},
"0x6f570f20": {
"e8": [
"0x6f560f13",
"0x6f5891b8"
],
"e9": [],
"dw": {},
"windows": {
"0x6f560f13": {
"kind": "e8",
"after": "8d8ee40000005ee9cc25aeff",
"prev": [
"0x6f560f11",
"mov ecx, esi"
],
"host": "0x6f560f00",
"how": "outermost"
},
"0x6f5891b8": {
"kind": "e8",
"after": "837e3c007f72578b7e3085ff",
"prev": [
"0x6f5891b6",
"jne 0x6f5891bd"
],
"host": "0x6f5891a0",
"how": "outermost"
}
}
},
"0x6f587750": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6fa05e88"
]
},
"windows": {}
},
"0x6f588800": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6fa05b08"
]
},
"windows": {}
},
"0x6f5bb9a0": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6fa202ac"
]
},
"windows": {}
},
"0x6f5caaf0": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6fa1ed70"
]
},
"windows": {}
},
"0x6f5d2640": {
"e8": [],
"e9": [],
"dw": {
".rdata": [
"0x6fa2ee44"
]
},
"windows": {}
},
"0x6f606560": {
"e8": [
"0x6f6140b4"
],
"e9": [],
"dw": {},
"windows": {
"0x6f6140b4": {
"kind": "e8",
"after": "f74620000100000f85900000",
"prev": [
"0x6f6140b2",
"mov ecx, ebx"
],
"host": "0x6f614030",
"how": "outermost"
}
}
},
"0x6f62e960": {
"e8": [
"0x6f625921"
],
"e9": [
"0x6f61447f"
],
"dw": {},
"windows": {
"0x6f625921": {
"kind": "e8",
"after": "8b463085c075078bcee8ac31",
"prev": [
"0x6f62591f",
"mov ecx, esi"
],
"host": "0x6f625730",
"how": "outermost"
},
"0x6f61447f": {
"kind": "e9",
"after": "cccccccccccccccccccccccc",
"prev": [
"0x6f61447e",
"pop esi"
],
"host": "0x6f614430",
"how": "outermost"
}
}
},
"0x6f65aa20": {
"e8": [
"0x6f3e30ea",
"0x6f3e9711",
"0x6f41d5e1",
"0x6f41d6af",
"0x6f41d75a",
"0x6f41d83b",
"0x6f4e297a",
"0x6f51084e",
"0x6f51455c",
"0x6f5bbcb2",
"0x6f5d537b"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3e30ea": {
"kind": "e8",
"after": "c645fc0085f6740bff4e0475",
"prev": [
"0x6f3e30e7",
"push dword ptr [ebx + 0x44]"
],
"host": "0x6f3e3040",
"how": "outermost"
},
"0x6f3e9711": {
"kind": "e8",
"after": "8b8ba00000008d8664010000",
"prev": [
"0x6f3e970b",
"push dword ptr [ebx + 0xb0]"
],
"host": "0x6f3e9680",
"how": "outermost"
},
"0x6f41d5e1": {
"kind": "e8",
"after": "8b4df051538b8984000000e8",
"prev": [
"0x6f41d5df",
"mov ecx, esi"
],
"host": "0x6f41d560",
"how": "outermost"
},
"0x6f41d6af": {
"kind": "e8",
"after": "c745fcffffffff85f6740bff",
"prev": [
"0x6f41d6a9",
"push dword ptr [edi + 0xb0]"
],
"host": "0x6f41d620",
"how": "r624body"
},
"0x6f41d75a": {
"kind": "e8",
"after": "8b4df051578b4934e8048dc2",
"prev": [
"0x6f41d758",
"mov ecx, esi"
],
"host": "0x6f41d6e0",
"how": "outermost"
},
"0x6f41d83b": {
"kind": "e8",
"after": "8b7dec8d866401000057508b",
"prev": [
"0x6f41d839",
"mov ecx, esi"
],
"host": "0x6f41d7a0",
"how": "outermost"
},
"0x6f4e297a": {
"kind": "e8",
"after": "90f6465c10740d8bcee833d6",
"prev": [
"0x6f4e2978",
"mov ecx, esi"
],
"host": "0x6f4e2900",
"how": "outermost"
},
"0x6f51084e": {
"kind": "e8",
"after": "5f5ec3cccccccccccccccccc",
"prev": [
"0x6f51084c",
"mov ecx, eax"
],
"host": "0x6f510830",
"how": "ccpad"
},
"0x6f51455c": {
"kind": "e8",
"after": "ffb6d00000008bcf53e8f16c",
"prev": [
"0x6f514556",
"push dword ptr [esi + 0xcc]"
],
"host": "0x6f514520",
"how": "outermost"
},
"0x6f5bbcb2": {
"kind": "e8",
"after": "8b86f40000008d8ef0000000",
"prev": [
"0x6f5bbcb0",
"mov ecx, edi"
],
"host": "0x6f5bbbf0",
"how": "outermost"
},
"0x6f5d537b": {
"kind": "e8",
"after": "6aff538bcfe8d65e0900899e",
"prev": [
"0x6f5d5379",
"mov ecx, edi"
],
"host": "0x6f5d5330",
"how": "outermost"
}
}
},
"0x6f66b260": {
"e8": [
"0x6f3e99b3",
"0x6f3e9a92",
"0x6f3e9b69",
"0x6f4fa609",
"0x6f5128bd",
"0x6f51456a",
"0x6f5cab86",
"0x6f5d5385"
],
"e9": [],
"dw": {},
"windows": {
"0x6f3e99b3": {
"kind": "e8",
"after": "8b8b840000008d8664010000",
"prev": [
"0x6f3e99b1",
"mov ecx, esi"
],
"host": "0x6f3e9920",
"how": "outermost"
},
"0x6f3e9a92": {
"kind": "e8",
"after": "8b8fa00000005768b5010d00",
"prev": [
"0x6f3e9a8c",
"push dword ptr [edi + 0xb0]"
],
"host": "0x6f3e9a00",
"how": "r624body"
},
"0x6f3e9b69": {
"kind": "e8",
"after": "8b4f345768b5010d0053e873",
"prev": [
"0x6f3e9b66",
"push dword ptr [edi + 0x44]"
],
"host": "0x6f3e9ae0",
"how": "outermost"
},
"0x6f4fa609": {
"kind": "e8",
"after": "89b784000000e8f794fdff8b",
"prev": [
"0x6f4fa607",
"mov ecx, ebx"
],
"host": "0x6f4fa550",
"how": "outermost"
},
"0x6f5128bd": {
"kind": "e8",
"after": "5f5dc21000cccccccccccccc",
"prev": [
"0x6f5128b7",
"mov dword ptr [edi + 0xcc], eax"
],
"host": "0x6f512890",
"how": "outermost"
},
"0x6f51456a": {
"kind": "e8",
"after": "899ecc0000005f5e5b5dc20c",
"prev": [
"0x6f514569",
"push ebx"
],
"host": "0x6f514520",
"how": "outermost"
},
"0x6f5cab86": {
"kind": "e8",
"after": "8b8710020000f30f100dd481",
"prev": [
"0x6f5cab84",
"mov ecx, edi"
],
"host": "0x6f5caaf0",
"how": "outermost"
},
"0x6f5d5385": {
"kind": "e8",
"after": "899e040100005b5f5e5dc210",
"prev": [
"0x6f5d5383",
"mov ecx, edi"
],
"host": "0x6f5d5330",
"how": "outermost"
}
}
},
"0x6f6bb9e0": {
"e8": [],
"e9": [
"0x6f4c62cf",
"0x6f588b3f",
"0x6f588bdf"
],
"dw": {
".rdata": [
"0x6f9b1860"
]
},
"windows": {
"0x6f4c62cf": {
"kind": "e9",
"after": "91624c6fbc624c6fa0624c6f",
"prev": [
"0x6f4c62ce",
"pop ebp"
],
"host": "0x6f4c6270",
"how": "outermost"
},
"0x6f588b3f": {
"kind": "e9",
"after": "018b586f2c8b586f108b586f",
"prev": [
"0x6f588b3e",
"pop ebp"
],
"host": "0x6f588ae0",
"how": "outermost"
},
"0x6f588bdf": {
"kind": "e9",
"after": "a18b586fcc8b586fb08b586f",
"prev": [
"0x6f588bde",
"pop ebp"
],
"host": "0x6f588ae0",
"how": "outermost"
}
}
},
"0x6f89ba40": {
"e8": [
"0x6f890735",
"0x6f890745"
],
"e9": [],
"dw": {},
"windows": {
"0x6f890735": {
"kind": "e8",
"after": "5e5dc3e80e3a7bff568bc8e8",
"prev": [
"0x6f890733",
"mov ecx, eax"
],
"host": "0x6f890700",
"how": "outermost"
},
"0x6f890745": {
"kind": "e8",
"after": "5e5dc3cccccc558bec8b0d54",
"prev": [
"0x6f890743",
"mov ecx, eax"
],
"host": "0x6f890700",
"how": "outermost"
}
}
},
"0x6f89fef0": {
"e8": [
"0x6f8a0470"
],
"e9": [],
"dw": {},
"windows": {
"0x6f8a0470": {
"kind": "e8",
"after": "85c00f85230200008b432c8d",
"prev": [
"0x6f8a046e",
"mov ecx, ebx"
],
"host": "0x6f8a0430",
"how": "outermost"
}
}
}
},
"out2": {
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
"docs\\evidence\\e0211.md",
"docs\\evidence\\e0213.md"
],
"r624_join": false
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
"docs\\evidence\\e0308.md",
"docs\\evidence\\e0333.md"
],
"r624_join": false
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
"docs\\evidence\\e0211.md",
"docs\\evidence\\e0233.md"
],
"r624_join": false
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
"docs\\evidence\\e0257.md",
"docs\\evidence\\e0264.md"
],
"r624_join": false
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
"docs\\evidence\\e0211.md",
"docs\\evidence\\e0213.md"
],
"r624_join": false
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
"docs\\evidence\\e0209.md",
"docs\\evidence\\e0211.md"
],
"r624_join": false
},
"0x6f037810": {
"bytes": 46,
"insns": 16,
"boundary": "ret+cc(2)",
"head8": "8b51108b490ce835",
"sha": "612d2483f48de825e870005ba461a9d07445763ba6a606704dcca3ffdab66a81",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0223.md",
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0309.md"
],
"r624_join": false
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
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0256.md"
],
"r624_join": false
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
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0223.md"
],
"r624_join": false
},
"0x6f039070": {
"bytes": 12,
"insns": 6,
"boundary": "jmp+cc(4)",
"head8": "558bec83c1148b01",
"sha": "2ddc98f4cdcb9fd148c74a2bb69ecd7fd5f1511fbcbead4992e1e534cd05658d",
"term": "jmp dword ptr [eax + 8]",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f039540": {
"bytes": 12,
"insns": 5,
"boundary": "jmp+cc(4)",
"head8": "558bec83c1145de9",
"sha": "715b8591ccdb4a485ca189b49d954bbbed099c7478a8f8ccaa287094a365618e",
"term": "jmp 0x6f056e00",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0231.md",
"docs\\old\\TRACKS-archive-20261210.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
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
"docs\\evidence\\e0196.md",
"docs\\evidence\\e0209.md"
],
"r624_join": false
},
"0x6f039900": {
"bytes": 37,
"insns": 14,
"boundary": "ret+cc(11)",
"head8": "558bec8b510c8b49",
"sha": "18404dfe1eb0b821b26cd05fbadc681d6f8a70d86cfb268b6756bf6daafd6ba8",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0211.md",
"docs\\evidence\\e0231.md",
"docs\\evidence\\e0245.md",
"docs\\evidence\\e0247.md"
],
"r624_join": false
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
"docs\\evidence\\e0340.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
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
"docs\\evidence\\e0247.md",
"docs\\evidence\\e0250.md"
],
"r624_join": false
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
"docs\\evidence\\e0231.md",
"docs\\evidence\\e0246.md"
],
"r624_join": false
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
"docs\\evidence\\e0247.md",
"docs\\evidence\\e0250.md"
],
"r624_join": false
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
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0247.md"
],
"r624_join": false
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
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0231.md"
],
"r624_join": false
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
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0231.md"
],
"r624_join": false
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
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0231.md"
],
"r624_join": false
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
"docs\\evidence\\e0240.md",
"docs\\evidence\\e0250.md"
],
"r624_join": false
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
"docs\\evidence\\e0254.md",
"docs\\evidence\\e0255.md"
],
"r624_join": false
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
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0229.md"
],
"r624_join": false
},
"0x6f056e00": {
"bytes": 20,
"insns": 9,
"boundary": "ret+cc(12)",
"head8": "558bec8b490885c9",
"sha": "e9b92e3d00eb8bf85cbe4fd6f4567648c78ba7775e1f2a3a990694ab4d089189",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0101.md",
"docs\\evidence\\e0102.md",
"docs\\evidence\\e0115.md",
"docs\\evidence\\e0126.md"
],
"r624_join": false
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
"docs\\evidence\\e0121.md",
"docs\\evidence\\e0122.md"
],
"r624_join": false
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
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0223.md"
],
"r624_join": false
},
"0x6f10bd40": {
"bytes": 4,
"insns": 2,
"boundary": "ret+cc(12)",
"head8": "8b4140c3cccccccc",
"sha": "68b70ba1e6ad2356c69cac8e846649e599945994fa7690a0bf4af28fa25c24a5",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f10c9f0": {
"bytes": 221,
"insns": 88,
"boundary": "ret+cc(3)",
"head8": "558bec83ec088bc1",
"sha": "f6403ca38560e6b7372519e791f1fec8492fb388dfa801ad4448cca01f0fe862",
"term": "ret 8",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f10cf30": {
"bytes": 199,
"insns": 78,
"boundary": "ret+cc(9)",
"head8": "558bec83ec088bc1",
"sha": "39e62f6c7c372ad1fa60f50c8397bac3dcffc264818569e3c174f8441c322171",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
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
"docs\\evidence\\e0246.md",
"docs\\evidence\\e0256.md"
],
"r624_join": false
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
"docs\\evidence\\e0246.md",
"docs\\evidence\\e0250.md"
],
"r624_join": false
},
"0x6f184d50": {
"bytes": 255,
"insns": 76,
"boundary": "jmp+cc(1)",
"head8": "558bec6aff688bb7",
"sha": "403d4a6113c13c214b4f306c4093cee3a41963081dceb576e743712b95160291",
"term": "jmp 0x6f184e0a",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f186d00": {
"bytes": 43,
"insns": 15,
"boundary": "ret+cc(5)",
"head8": "558bec568b712085",
"sha": "fc77ce95f0759a93991dedc524dca17ec3c37e34a856a1375889e42371c4dd89",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0231.md",
"docs\\evidence\\e0281.md",
"docs\\evidence\\e0297.md",
"docs\\evidence\\e0327.md"
],
"r624_join": false
},
"0x6f186f20": {
"bytes": 23,
"insns": 9,
"boundary": "ret+cc(9)",
"head8": "558bec8b01f30f10",
"sha": "736295c73747d8dfd289cd2619922c02725b6e95adc5d8a9c52595a9b51f59cc",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0281.md",
"docs\\evidence\\e0328.md",
"docs\\evidence\\e0333.md",
"docs\\evidence\\e0335.md"
],
"r624_join": false
},
"0x6f186fc0": {
"bytes": 37,
"insns": 20,
"boundary": "ret+cc(11)",
"head8": "558bec56578bf98b",
"sha": "91e70e24d2d61f59cd984bbd73b4d42b2450f62a7f23f719861d0cfca9d14a13",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0246.md",
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0281.md",
"docs\\evidence\\e0313.md"
],
"r624_join": false
},
"0x6f1b9690": {
"bytes": 150,
"insns": 60,
"boundary": "ret+cc(10)",
"head8": "558bec6aff6808cf",
"sha": "e16bcdfe559e33bb45fd268eb2796bac5bddea47d319bcb74d249845e453c3aa",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0211.md",
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0223.md",
"docs\\evidence\\e0250.md"
],
"r624_join": false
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
"docs\\evidence\\e0172.md",
"docs\\evidence\\e0177.md"
],
"r624_join": false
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
"docs\\evidence\\e0258.md",
"docs\\evidence\\e0278.md"
],
"r624_join": false
},
"0x6f206680": {
"bytes": 82,
"insns": 31,
"boundary": "ret+cc(12)",
"head8": "558bec568bf18b4d",
"sha": "af58fc7e3f39439b1ac7c957054ac4ace6d692f01a9cff67a5a8c1327160fc91",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0211.md",
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0263.md"
],
"r624_join": false
},
"0x6f20a720": {
"bytes": 107,
"insns": 42,
"boundary": "ret+cc(5)",
"head8": "558bec51566a008b",
"sha": "99dd8c7ae11eb7831929f230904c25615e677e73436342e9fcd858e15b1b658c",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0284.md"
],
"r624_join": false
},
"0x6f218eb0": {
"bytes": 36,
"insns": 13,
"boundary": "ret+cc(12)",
"head8": "558bec81c1c80000",
"sha": "ee0ea21d8f0d8f9cce60bedae62d3ebdc6a8c702a11cfd4eaf1249d8c7e46e99",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0245.md",
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f235360": {
"bytes": 37,
"insns": 17,
"boundary": "ret+cc(11)",
"head8": "568bf18b0e85c974",
"sha": "95b2515a0a3550b1bbfa725391f8ffb35c3842105f99006b2d98e7b81b95edde",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f23db10": {
"bytes": 51,
"insns": 20,
"boundary": "ret+cc(12)",
"head8": "558becff75148b45",
"sha": "e868d8bb93ba785be7455ac29b44c61417e0b53b86bfe46d8f7d4138068bbfa6",
"term": "ret 0x10",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0246.md",
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0258.md",
"docs\\evidence\\e0309.md"
],
"r624_join": false
},
"0x6f23db50": {
"bytes": 51,
"insns": 20,
"boundary": "ret+cc(12)",
"head8": "558becff75148b45",
"sha": "ac3017889c880dff81c926a6cc22f617bdf07b8ebdb68421b37b5f3d85bd32da",
"term": "ret 0x10",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0246.md",
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0258.md",
"docs\\evidence\\e0309.md"
],
"r624_join": false
},
"0x6f23de10": {
"bytes": 27,
"insns": 12,
"boundary": "ret+cc(5)",
"head8": "83793800568d7138",
"sha": "88a457ed3e045acfc7a96438c7e884f80b08944d62f5f941383c059e8599c36b",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0223.md",
"docs\\evidence\\e0245.md",
"docs\\evidence\\e0246.md",
"docs\\evidence\\e0250.md"
],
"r624_join": false
},
"0x6f23e5e0": {
"bytes": 25,
"insns": 9,
"boundary": "ret+cc(7)",
"head8": "558bec8b81cc0200",
"sha": "aeb71ffb92d0d5c394adffae3b4c1d3c9c23152e7da2a01dd407c500610bf45f",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0335.md"
],
"r624_join": false
},
"0x6f23e630": {
"bytes": 57,
"insns": 21,
"boundary": "ret+cc(7)",
"head8": "558bec56ff750c8b",
"sha": "4307a6de440d4eaa998790991b7fcb0222480a663b50b2396e3f14a1ef49ef1c",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0269.md",
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f245300": {
"bytes": 57,
"insns": 21,
"boundary": "ret+cc(7)",
"head8": "558bec56ff750c8b",
"sha": "00e47b4f6f5611d5944ad8f7a478eb6b5741eb840cc1fde34a113f81466634d2",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md"
],
"r624_join": false
},
"0x6f247c30": {
"bytes": 19,
"insns": 7,
"boundary": "ret+cc(12)",
"head8": "558bec8b89b40200",
"sha": "697ddf245f5e2f61e2b04f77e29d2d294813824fbce2c5b15593ce54e0253a07",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
},
"0x6f247c50": {
"bytes": 19,
"insns": 7,
"boundary": "ret+cc(12)",
"head8": "558bec8b89c40200",
"sha": "971594d9ee86c3b6dcec411595dcd9813ff77cd1a04b5fd5c098d72f98ccfda3",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f247c70": {
"bytes": 51,
"insns": 18,
"boundary": "ret+cc(12)",
"head8": "558bec8b81b00200",
"sha": "3e2b0589953c9433783efb8c57ebb5483dd19186061585a552baa8e67b2a7ffc",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0308.md",
"docs\\evidence\\e0335.md"
],
"r624_join": false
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
"docs\\evidence\\e0266.md",
"docs\\evidence\\e0333.md"
],
"r624_join": false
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
"docs\\evidence\\e0328.md",
"docs\\evidence\\e0330.md"
],
"r624_join": false
},
"0x6f24be80": {
"bytes": 51,
"insns": 19,
"boundary": "ret+cc(12)",
"head8": "558bec8b55083b91",
"sha": "6c7cd000ce6b593d31baef04509e4e06d92c94b02f607bd616fa06829edb31ea",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0308.md"
],
"r624_join": false
},
"0x6f24bec0": {
"bytes": 27,
"insns": 12,
"boundary": "ret+cc(5)",
"head8": "558bec56ff75088b",
"sha": "ea1cbc4a0af3237d499cdbf806a203ecc1f84d15411d9aba801195982fae2118",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0247.md",
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0308.md",
"docs\\old\\TRACKS-archive-20261123.md"
],
"r624_join": false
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
"docs\\evidence\\e0262.md",
"docs\\evidence\\e0279.md"
],
"r624_join": false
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
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0328.md"
],
"r624_join": false
},
"0x6f2a2300": {
"bytes": 199,
"insns": 69,
"boundary": "ret+cc(9)",
"head8": "558bec81ec080400",
"sha": "2c8bc21331dd04cd72d5bd1fd9d79743412b57d2387bf4962be6fc31d8f189b8",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0246.md",
"docs\\evidence\\e0273.md",
"docs\\evidence\\e0294.md",
"docs\\evidence\\e0325.md"
],
"r624_join": false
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
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0231.md"
],
"r624_join": false
},
"0x6f323260": {
"bytes": 51,
"insns": 19,
"boundary": "ret+cc(12)",
"head8": "568bf2ba28ad986f",
"sha": "bb26d1989d1e8ec4b91acf4b6b715b5d768f8b742679d70038c87456ecf44ec4",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3247b0": {
"bytes": 19,
"insns": 7,
"boundary": "ret+cc(12)",
"head8": "ba2ca9986fe86628",
"sha": "5b4ea4c2e2e05990834873779d4de75b1f4b7f1b07c30fe843fe1695428530ca",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0281.md",
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f3255d0": {
"bytes": 150,
"insns": 52,
"boundary": "ret+cc(10)",
"head8": "4a568bf183fa0477",
"sha": "cd686e9673ed848c511ff33407b9242395a65a4f8a667efd818211dbb3029e56",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0134.md",
"docs\\evidence\\e0183.md",
"docs\\evidence\\e0209.md",
"docs\\evidence\\e0213.md"
],
"r624_join": false
},
"0x6f325fc0": {
"bytes": 54,
"insns": 20,
"boundary": "ret+cc(10)",
"head8": "568bf2ba40ac986f",
"sha": "974f8a3e6eb4a6c3e4243505a1f4e8624fa19186c897a1813343367892902d47",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f3267d0": {
"bytes": 54,
"insns": 20,
"boundary": "ret+cc(10)",
"head8": "568bf2ba80ac986f",
"sha": "8946d7a6f906d3f44b50befaa66c155918d073290206e9bc1f9845a8976ae6db",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0340.md"
],
"r624_join": false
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
"r624_join": false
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
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0309.md"
],
"r624_join": false
},
"0x6f32ff90": {
"bytes": 43,
"insns": 17,
"boundary": "ret+cc(5)",
"head8": "8bc2ba8caa986f56",
"sha": "697af84f75d33a5baa584ed0690711da5abc484426ae07d37490bfd36c56ff1b",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0246.md",
"docs\\evidence\\e0328.md",
"docs\\evidence\\e0333.md",
"docs\\evidence\\e0336.md"
],
"r624_join": false
},
"0x6f32ffc0": {
"bytes": 24,
"insns": 8,
"boundary": "ret+cc(8)",
"head8": "ba98aa986fe85670",
"sha": "055b8fbccab1dfbbe31548b525327a572c49c76a57ed2a39207fa820ad0552f2",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0328.md",
"docs\\evidence\\e0340.md"
],
"r624_join": false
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
"r624_join": false
},
"0x6f3587f0": {
"bytes": 52,
"insns": 24,
"boundary": "ret+cc(12)",
"head8": "558bec56578bf28b",
"sha": "914f21479007ceed0f726c46a759296ed213f996944fbcfd4a7d340d4b69a0a0",
"term": "ret 0x14",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f358830": {
"bytes": 49,
"insns": 23,
"boundary": "ret+cc(12)",
"head8": "558bec56578bf28b",
"sha": "07f4aa360b764fed76d9525c684e83de58c4622ae8f67b3235b42fec29a20f4c",
"term": "ret 0x10",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3588a0": {
"bytes": 40,
"insns": 20,
"boundary": "ret+cc(8)",
"head8": "558bec56578bf28b",
"sha": "9f5203f666bd98aedee9d54135528ea5b460664c3986329e574a133734a576d8",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f358980": {
"bytes": 31,
"insns": 16,
"boundary": "ret+cc(1)",
"head8": "56578bf28bf933d2",
"sha": "ca4f779e7d809898163f37850d041c30339aee516e434ae59041ed14d684626a",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0340.md"
],
"r624_join": false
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
"r624_join": false
},
"0x6f358ba0": {
"bytes": 26,
"insns": 12,
"boundary": "ret+cc(6)",
"head8": "568bf133d233c9e8",
"sha": "9e9d8d797c0f9dc396ac109e07cfc023e922fdaa4ff5500d9cb3ce2a46759f2b",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f358bc0": {
"bytes": 26,
"insns": 12,
"boundary": "ret+cc(6)",
"head8": "568bf133d233c9e8",
"sha": "db855f4cfd6c64c14f13fbf64400c09b61c46620cebad224791fa379ba739cfd",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f358c90": {
"bytes": 26,
"insns": 12,
"boundary": "ret+cc(6)",
"head8": "568bf133d233c9e8",
"sha": "32c884b098f55a766457e92fbaa36d6f75cf7fc0b0dbc652a64f47a9889af90c",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
},
"0x6f359b00": {
"bytes": 31,
"insns": 16,
"boundary": "ret+cc(1)",
"head8": "56578bf28bf933d2",
"sha": "1825e9eaab918fae284f0946f3698d7823d814cae600492f80c2b1ba10705637",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md"
],
"r624_join": false
},
"0x6f359c00": {
"bytes": 40,
"insns": 20,
"boundary": "ret+cc(8)",
"head8": "558bec56578bf28b",
"sha": "e5351065eb45018bdf64bd3cb76b250edab66c17488deb025750979a9867eb69",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f359c30": {
"bytes": 40,
"insns": 20,
"boundary": "ret+cc(8)",
"head8": "558bec56578bf28b",
"sha": "f8f4a954f2ddb0a3a8705dec4dfb90fa90e181411fc18e394db39ed6db71df1e",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f35a010": {
"bytes": 247,
"insns": 83,
"boundary": "ret+cc(9)",
"head8": "558bec83ec105356",
"sha": "7f77ac427c7623b9b98a1f050ac7cd53f650a50ad4c5dfb72931ddcf686ab1a8",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0258.md",
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0279.md"
],
"r624_join": false
},
"0x6f392790": {
"bytes": 42,
"insns": 13,
"boundary": "ret+cc(6)",
"head8": "568bf18b8e3c0100",
"sha": "af883c0feaa6fd8f2a0c372eea79ef6b244e69ca29e992761a9826bb520438c9",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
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
"r624_join": false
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
"docs\\tracks\\tr-battle.md",
"docs\\tracks\\tr-glue.md"
],
"r624_join": false
},
"0x6f3daed0": {
"bytes": 33,
"insns": 10,
"boundary": "ret+cc(12)",
"head8": "81f9f2010d007413",
"sha": "beb56fb94346fae654e7efd97eeae40d3decd27e2a3767ffe5c9e32c875cfc23",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3db030": {
"bytes": 551,
"insns": 186,
"boundary": "ret+cc(9)",
"head8": "558bec6aff68b059",
"sha": "38f375d1cda9f43d9522d7d2db8fab6a88bb3fe7528b9ff30ca9f76f465f8d30",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3dc270": {
"bytes": 607,
"insns": 181,
"boundary": "ret+cc(1)",
"head8": "558bec83ec145657",
"sha": "427dd6c40e847fb7d929dc2f25a7dda002ede3c28c7dd8697a7f1a572491a2e9",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md"
],
"r624_join": false
},
"0x6f3dc700": {
"bytes": 115,
"insns": 44,
"boundary": "ret+cc(12)",
"head8": "558bec8b4d0c5356",
"sha": "a8e25b2319ef77fa2fd9c0b4fa1992478c18b3cbf29f2fa78295220956ee72d7",
"term": "ret 8",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3dcbd0": {
"bytes": 133,
"insns": 50,
"boundary": "ret+cc(11)",
"head8": "558bec8b413085c0",
"sha": "f3af6203073c069bbb8998611405470c2f322f921aee0cbd4f3e603d4f4ff397",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
},
"0x6f3dce30": {
"bytes": 74,
"insns": 36,
"boundary": "ret+cc(6)",
"head8": "558bec538b1d3842",
"sha": "b6fa520de34296301d32f381d21476c0a6c059ba85df7a6ae1964075c567ef5b",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0309.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
},
"0x6f3dd030": {
"bytes": 5,
"insns": 1,
"boundary": "jmp+cc(11)",
"head8": "e9cb27f4ffcccccc",
"sha": "1275af7e3e9e3a600eaff9b40212144d6ddb57d2b79e41f5cbeb82b2a86e39e1",
"term": "jmp 0x6f31f800",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0310.md"
],
"r624_join": false
},
"0x6f3dd040": {
"bytes": 69,
"insns": 31,
"boundary": "ret+cc(11)",
"head8": "558bec8b4d0833d2",
"sha": "d3f46422b07706f39e0d4ad1ee6f3259ab792c1289b30b60fc90dd108dc9ec59",
"term": "ret 8",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3dd0e0": {
"bytes": 107,
"insns": 45,
"boundary": "ret+cc(5)",
"head8": "558bec83ec0c5657",
"sha": "a4257aca6971867d80da29bc3427ebf8efa3f8d2a2816210f935876709f101f1",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3df550": {
"bytes": 113,
"insns": 43,
"boundary": "ret+cc(12)",
"head8": "558bec8b4508568b",
"sha": "647966a39add8c1ddedca2ae83a326bbe19007f750854b6f67248249e340d2b1",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0335.md"
],
"r624_join": false
},
"0x6f3e4860": {
"bytes": 36,
"insns": 15,
"boundary": "ret+cc(12)",
"head8": "568bf1e87842c5ff",
"sha": "c986cb5c6cdf9adc5549dc82af16447d98a01b96672e966152b94a4de04a49c6",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0258.md",
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0278.md"
],
"r624_join": false
},
"0x6f3e9500": {
"bytes": 353,
"insns": 116,
"boundary": "ret+cc(12)",
"head8": "558bec6aff68c05f",
"sha": "88d21a1194d9da5f82885316bc50882faf3d2e6fe067417b9dce710e19ad590c",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\old\\TRACKS-archive-20261123.md"
],
"r624_join": false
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
"r624_join": true
},
"0x6f3ede30": {
"bytes": 39,
"insns": 15,
"boundary": "ret+cc(9)",
"head8": "558bec8b01ff7514",
"sha": "3ff4bc5c5ea4988b0bd7447e76cc09430693510394f62500477848eb3cee6de4",
"term": "ret 0x10",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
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
"r624_join": false
},
"0x6f3ee470": {
"bytes": 109,
"insns": 44,
"boundary": "ret+cc(3)",
"head8": "558bec5356578bf9",
"sha": "a0006e0c6e4bb6b615f6e3b24654e2d7647f52314f64141473dc41de5c6a0710",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3f7470": {
"bytes": 89,
"insns": 37,
"boundary": "ret+cc(7)",
"head8": "558bec56578b7d0c",
"sha": "c46baf911a058afdaff995da0a768d744877e36fbc68488e7efe308cf3183404",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0169.md",
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0309.md",
"docs\\evidence\\e0310.md"
],
"r624_join": false
},
"0x6f3f78b0": {
"bytes": 89,
"insns": 37,
"boundary": "ret+cc(7)",
"head8": "558bec56578b7d0c",
"sha": "189bb748ae56f0cd01f90185b5d879f907b4804800f6e721d193626483a5ebd7",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0310.md"
],
"r624_join": false
},
"0x6f3f8240": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b865757141c3cccc",
"sha": "813a39a865c35997f138bd805af01fccbee848e75589b6084d59bdb6fdc508ee",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0281.md"
],
"r624_join": false
},
"0x6f3f8250": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b86c615241c3cccc",
"sha": "20dc6516e4e263412044145956204f97f85845d8364cfbb7ed9b2f35bb087606",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0308.md"
],
"r624_join": false
},
"0x6f3f82a0": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b876657241c3cccc",
"sha": "f25ba33a305f73c35f56852c9b4169d4e0ef36748dd19394403927d2ce4c193e",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0278.md"
],
"r624_join": false
},
"0x6f3f8600": {
"bytes": 84,
"insns": 32,
"boundary": "ret+cc(12)",
"head8": "558bec83ec24a174",
"sha": "94a45b8cad9425c772abd1a30e19f69a2fb66f890f20a635da98cca8b2d2b775",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3f8660": {
"bytes": 84,
"insns": 32,
"boundary": "ret+cc(12)",
"head8": "558bec83ec24a174",
"sha": "74a3fc74d0d69cd3fbbbd19aa5ca70c6b38f9d3bf89a6d9325f7eb5172bcd9de",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3f9260": {
"bytes": 184,
"insns": 70,
"boundary": "ret+cc(8)",
"head8": "558bec8b413083ec",
"sha": "1e71694b71593d83447fdd9f8a5a41ebdc0eb89e396258ac787f843f42564b9e",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"r624_join": true
},
"0x6f3f9420": {
"bytes": 89,
"insns": 35,
"boundary": "ret+cc(7)",
"head8": "558bec83ec44a174",
"sha": "086654579d6ccca57b0fbc37db5230fb6d23e27a435a10701d6cd07ff8fa466f",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3f9ea0": {
"bytes": 92,
"insns": 33,
"boundary": "ret+cc(4)",
"head8": "558bec8b513883ec",
"sha": "79905d1b7426f381cec0bc18865f47e7deb542f6974abdc25133e2311d9f9404",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3f9f00": {
"bytes": 261,
"insns": 92,
"boundary": "ret+cc(11)",
"head8": "558bec6aff681186",
"sha": "856d854963a123546546bb31b665aa98778c6a7cd0634b1d6726620d1e2ffcd8",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0308.md",
"docs\\evidence\\e0318.md",
"docs\\evidence\\e0335.md"
],
"r624_join": false
},
"0x6f3fa2f0": {
"bytes": 53,
"insns": 22,
"boundary": "ret+cc(11)",
"head8": "568b712485f67429",
"sha": "caf33b00d9013b697b98ac5450cdf9e2ff2f3e56c6323dccbdb55d84efe03a48",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3faab0": {
"bytes": 101,
"insns": 37,
"boundary": "ret+cc(11)",
"head8": "558bec81ec040100",
"sha": "cdc53d4e961824c774fcfcc3ed6902f161193f5a1c036d3dd17ded83ea6ceb57",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3fab20": {
"bytes": 101,
"insns": 37,
"boundary": "ret+cc(11)",
"head8": "558bec81ec040100",
"sha": "7a806b9d321673a7558d531e4ea8d4aaa7284613fa306a21839546bf24968de9",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3fab90": {
"bytes": 103,
"insns": 37,
"boundary": "ret+cc(9)",
"head8": "558bec81ec040100",
"sha": "fe5cf77a9de6768fe07f126e1c7c1c320bf3e1968ab492a12a482346f9179ca7",
"term": "ret 0xc",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3fad70": {
"bytes": 75,
"insns": 33,
"boundary": "ret+cc(5)",
"head8": "558bec56578b7d08",
"sha": "7c91f62c45e8a1cfbc6c0d6593a8fc048de9f8fc83cb7b0acffcb613fe772c0f",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0310.md"
],
"r624_join": false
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
"r624_join": false
},
"0x6f3fb230": {
"bytes": 303,
"insns": 92,
"boundary": "ret+cc(1)",
"head8": "558bec83ec18566a",
"sha": "34be7d63a62e917229ad13114a82d0552655615f955bb014b9b059c6fab84e1c",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"r624_join": true
},
"0x6f3fc4e0": {
"bytes": 41,
"insns": 16,
"boundary": "ret+cc(7)",
"head8": "558bec8b4d0ce875",
"sha": "200a5568f1ab3de2f1f4fb20bf064f838506636b40d189fe4b49d163324327fe",
"term": "ret 8",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f3ffff0": {
"bytes": 42,
"insns": 15,
"boundary": "ret+cc(6)",
"head8": "558bec8b45083d47",
"sha": "476e63bd32c2048fc6c5248e0b030573306263be1dd9518ef4a59202b2c3da59",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md"
],
"r624_join": false
},
"0x6f400020": {
"bytes": 303,
"insns": 104,
"boundary": "ret+cc(1)",
"head8": "558bec6aff68c087",
"sha": "70f49ab6b1f06e859385bac0049d45f8cd4a36a84520698214a67b1895363eb0",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f400650": {
"bytes": 38,
"insns": 13,
"boundary": "ret+cc(10)",
"head8": "568bf1e8c8950100",
"sha": "d1f44cbdd1bd9740fdad0356023712792a4072348fe4724aa9c5aa0b3d834e33",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0335.md"
],
"r624_join": false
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
"r624_join": false
},
"0x6f404910": {
"bytes": 303,
"insns": 92,
"boundary": "ret+cc(1)",
"head8": "558bec83ec18566a",
"sha": "75aa0c58e0989086a8e4d65e22333e46e60f696f53d2af2273f3d76b9d58758e",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"r624_join": true
},
"0x6f404da0": {
"bytes": 189,
"insns": 64,
"boundary": "ret+cc(3)",
"head8": "558bec83ec14568b",
"sha": "8c66bb73278ad64c7e53463d60e65ec7d27e2c71f01276a7f4ad03e09c40866a",
"term": "ret 0xc",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f405270": {
"bytes": 297,
"insns": 105,
"boundary": "ret+cc(7)",
"head8": "558bec51568b7508",
"sha": "7b6516ae28446adb48d525b715ebdd76dc6423bd6b3ccbaf82516120614aa14c",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"r624_join": true
},
"0x6f4065e0": {
"bytes": 109,
"insns": 46,
"boundary": "ret+cc(3)",
"head8": "558bec53568bf157",
"sha": "0ddb3c811c649fa69b747ab908a0fe6ab4b89a105f4097025f732927c0e36213",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0310.md",
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
},
"0x6f40bfe0": {
"bytes": 107,
"insns": 43,
"boundary": "ret+cc(5)",
"head8": "558bec51538bd9f6",
"sha": "b80a5b2646c8e3537158b11ed5d695fb7078ea52b1bf49c8316ec38fb0f0198d",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
},
"0x6f40c1c0": {
"bytes": 82,
"insns": 32,
"boundary": "ret+cc(12)",
"head8": "558bec83ec0856e8",
"sha": "e8c8c850f47b883522ada116c0d6a6f3c4ef0ba5b893efbc48efc916e218b2cc",
"term": "ret 8",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f40c220": {
"bytes": 57,
"insns": 20,
"boundary": "ret+cc(7)",
"head8": "558bece8b8c8c2ff",
"sha": "d868780a676ce4a8c1707318102d5c656192514c824fc8563d99f0842e79f2fc",
"term": "ret 0xc",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f40c260": {
"bytes": 113,
"insns": 44,
"boundary": "ret+cc(12)",
"head8": "558bec83ec185657",
"sha": "cc1cd5f46274403407a480f13aadd4125e896aa745a8047cf98d22d2917371cb",
"term": "ret 8",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f40f550": {
"bytes": 159,
"insns": 64,
"boundary": "ret+cc(1)",
"head8": "558bec518b413085",
"sha": "ac8c7dc85cc4222296a562b605d095ea98df62af8c6ed819f393abd22b09619c",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"r624_join": true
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
"r624_join": false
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
"r624_join": false
},
"0x6f413110": {
"bytes": 105,
"insns": 40,
"boundary": "ret+cc(7)",
"head8": "558bec837d080056",
"sha": "a2328da5c01976367e428ee70652fa783fc94efc178f3855226769be23530b86",
"term": "ret 8",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f4152a0": {
"bytes": 290,
"insns": 87,
"boundary": "ret+cc(12)",
"head8": "558bec81ec9c0000",
"sha": "4442b5d309eb654cbc0aa42e91ec3b98ec0a4e77452ed806206f1ce8db7a7ed5",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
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
"r624_join": false
},
"0x6f415850": {
"bytes": 335,
"insns": 108,
"boundary": "ret+cc(1)",
"head8": "558bec81ec940000",
"sha": "a271be20fcfdf969e6dbcafa21eb476560040d575fb93f0def378ab842d7cafb",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f4177c0": {
"bytes": 279,
"insns": 89,
"boundary": "ret+cc(9)",
"head8": "558bec81ec9c0000",
"sha": "56710bed212abb3649418eca538938cacbc08ee56afabb0cb8645ffd1a3fd0da",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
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
"r624_join": false
},
"0x6f419c90": {
"bytes": 252,
"insns": 89,
"boundary": "ret+cc(4)",
"head8": "558bec6aff68b090",
"sha": "d9493dee9c14c0a91b0905e6a44359601e4b5c680871e0971e0017fdb96814cc",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0310.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
},
"0x6f46e090": {
"bytes": 23,
"insns": 8,
"boundary": "ret+cc(9)",
"head8": "558becff7508e8e5",
"sha": "36ce97a06ff995939f8c7d58bbb519f2f690a50e786fd2634d8af916c96c01a1",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0169.md",
"docs\\evidence\\e0310.md",
"docs\\evidence\\e0313.md",
"docs\\tracks\\tr-glue.md"
],
"r624_join": false
},
"0x6f46f180": {
"bytes": 228,
"insns": 81,
"boundary": "ret+cc(12)",
"head8": "558bec8b551433c0",
"sha": "590f8e75481362615480566af513d71df9298129a36a4958f7d7865bf7663af7",
"term": "ret 0x10",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0310.md",
"docs\\evidence\\e0335.md"
],
"r624_join": false
},
"0x6f46f270": {
"bytes": 27,
"insns": 10,
"boundary": "ret+cc(5)",
"head8": "558bec8b89e80100",
"sha": "10401f7ea0a914a25cf26bea0440fd1915887ef7eb426275aa28b50dfd97a88a",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
},
"0x6f46f290": {
"bytes": 27,
"insns": 10,
"boundary": "ret+cc(5)",
"head8": "558bec8b89ec0100",
"sha": "318bada6b5020af400ce1c63b9bdd788d2bd25f0b79f8e1ac72bab07c1e48aec",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f46f2d0": {
"bytes": 27,
"insns": 10,
"boundary": "ret+cc(5)",
"head8": "558bec8b89e80100",
"sha": "4db851a68a1c97e232fab6d84c7ada272c5fa773f7f2179d3800beb3fa052a22",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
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
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0253.md"
],
"r624_join": false
},
"0x6f4713d0": {
"bytes": 366,
"insns": 125,
"boundary": "ret+cc(2)",
"head8": "558bec518b81e001",
"sha": "1750aa46fdf42ef5c763bcd671b4532cbc3c9f9ae35269779f8c270982df8b30",
"term": "ret 0x24",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0318.md"
],
"r624_join": false
},
"0x6f471600": {
"bytes": 53,
"insns": 16,
"boundary": "ret+cc(11)",
"head8": "558becff895c0100",
"sha": "9bff08dd662283ae88819e005482f212b3252c98c446ced751ea4c7eded88b76",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f4b8810": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b876614841c3cccc",
"sha": "c60f3c7060295d9f4234ac44e370c7173a25966287c76f91e75f3cedd3aa5a5d",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f4b8990": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b872634e41c3cccc",
"sha": "c5a4372445568e9e7c565b4053efff62daa2debea899a0e39e898b6348367529",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f4b8c50": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b876614842c3cccc",
"sha": "b2d231c9a101e02f5d98f30143d458bdd448e3964d4fb95705bb3663806a1c96",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f4b8cf0": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b872634e42c3cccc",
"sha": "2f619120bcda66d2b5043b9f21fbe7c5d79db32e864f5fd6299276da04d76c91",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f4f7ac0": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b873647341c3cccc",
"sha": "a277e41176a37dd12e2575c5d66689549029f32f65d4c4d9a0e4afb8cba0bdb0",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f4f7b70": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b862707341c3cccc",
"sha": "6c79cd90d0331e0c2d8766dc9e9a62a93ba573ee813a4cdd853e97b60b3415f9",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f512980": {
"bytes": 41,
"insns": 15,
"boundary": "ret+cc(7)",
"head8": "558bec56ff75148b",
"sha": "68fd58232d4bd207d26ea9b661962bed83558848a1bb004ad7628719a0fe6c21",
"term": "ret 0x14",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f513c00": {
"bytes": 52,
"insns": 20,
"boundary": "ret+cc(12)",
"head8": "558bec56578b7d08",
"sha": "5c874210a9eb55a2f1047196168b62d18da68550527a726a080bdbc04ddfca7c",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0327.md"
],
"r624_join": false
},
"0x6f52eef0": {
"bytes": 82,
"insns": 36,
"boundary": "ret+cc(12)",
"head8": "558bec538b5d0c29",
"sha": "4ea1814b01c22577bddde8961fc41c995a2361ec06e3cc7ada0dc48355f525f9",
"term": "ret 8",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f53b860": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b8726f6d41c3cccc",
"sha": "af2c93485dc63fd7508099092a6ca3d22a3153fec2c18a8b23bfa03eb03e59c0",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f54f080": {
"bytes": 186,
"insns": 66,
"boundary": "ret+cc(6)",
"head8": "558bec6aff6800cb",
"sha": "164c54b611407e69b73103f97898d34667a08208917ebdf993be035d60bc1678",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f5903c0": {
"bytes": 92,
"insns": 29,
"boundary": "ret+cc(4)",
"head8": "558bec568bf18b4d",
"sha": "f9f23def391f7f8f39cd5d1556bb2113f120ba8fd674f4461466810b49402f5a",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f5b3030": {
"bytes": 195,
"insns": 65,
"boundary": "ret+cc(12)",
"head8": "558bec83ec245356",
"sha": "d344821630c2c27f37e38a1864ee9c723df53f41b61e17dec06173c3bc92c5ed",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f5b3100": {
"bytes": 1615,
"insns": 393,
"boundary": "ret+cc(1)",
"head8": "558bec81ec1c0100",
"sha": "fe1c469df673e80a0810ff43f540074be02f0d33a3e18114f5b0f0aa43862925",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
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
"r624_join": false
},
"0x6f5bb8f0": {
"bytes": 12,
"insns": 4,
"boundary": "ret+cc(4)",
"head8": "5268a0c45b6fe835",
"sha": "c9022407ceec45b20f6b674d8def82851ce0deffe5dca604a191fe232c570dc7",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f5d7740": {
"bytes": 46,
"insns": 15,
"boundary": "ret+cc(2)",
"head8": "568bf18b86400100",
"sha": "a8acf8f3f43ee0b0a14b62af07f95bd056fde589ac38aaa8ba5764e3179c4db5",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f5dac40": {
"bytes": 719,
"insns": 221,
"boundary": "ret+cc(1)",
"head8": "558bec83ec7833d2",
"sha": "ec8bf2054af94c32f4993047bb997609f445a5a131956bb756ce9b363740b811",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f5dd040": {
"bytes": 49,
"insns": 18,
"boundary": "ret+cc(12)",
"head8": "568bf18b567c8d42",
"sha": "43ec6eda0364928da39de322ab2175587a3753a3bb454a38b53ae06160cc957b",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f5de020": {
"bytes": 126,
"insns": 46,
"boundary": "ret+cc(2)",
"head8": "558bec83ec085356",
"sha": "2125fef028de0601761e74e4bdcf5a3729dbca4fdc2bb2d46a6eca2e322803a5",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0257.md",
"docs\\evidence\\e0308.md"
],
"r624_join": false
},
"0x6f5de9c0": {
"bytes": 7,
"insns": 2,
"boundary": "ret+cc(9)",
"head8": "ff8980000000c3cc",
"sha": "36762c670418afa488e5398e8f6cdf9b6d4e29c8ae8d1f43f2c7ab9f0e205298",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f61ba80": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b8656d4541c3cccc",
"sha": "203d461039c01907bf5ad331242ff134e61b424f55802b542b106ffb5f02cc79",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f61bd40": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b8656d4542c3cccc",
"sha": "72901a029b94dce6c45ac950f47ce408bb2d7d7bfa131a9bc48c73e19b907691",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f62cac0": {
"bytes": 62,
"insns": 24,
"boundary": "ret+cc(2)",
"head8": "558bec568b750857",
"sha": "6902a93bc5cd65a33c5940784518770b8386ed1f9ed05c27c50084ec7fa35bc4",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f633000": {
"bytes": 587,
"insns": 203,
"boundary": "ret+cc(5)",
"head8": "558bec8b550883ec",
"sha": "a41c09b5e76afb415a9625f13ecfe7fb422961da3b002066af8a115d79b13aa0",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0231.md",
"docs\\evidence\\e0308.md",
"docs\\evidence\\e0324.md"
],
"r624_join": false
},
"0x6f633730": {
"bytes": 107,
"insns": 32,
"boundary": "ret+cc(5)",
"head8": "558bec6aff680842",
"sha": "11e4b1660680fa81dd635145b4b3f55493e816be565072bbe93c0491f5421676",
"term": "ret 8",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f6338e0": {
"bytes": 146,
"insns": 48,
"boundary": "ret+cc(12)",
"head8": "558bec6aff68c842",
"sha": "27e861529300420ba5bfa03fe8284d8b95ecb4b5ca3040b4204a06a9d0ce0f5c",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0247.md",
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0264.md"
],
"r624_join": false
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
"docs\\evidence\\e0310.md",
"docs\\evidence\\e0335.md"
],
"r624_join": false
},
"0x6f635580": {
"bytes": 40,
"insns": 14,
"boundary": "ret+cc(8)",
"head8": "558bec837d0c00ff",
"sha": "1500ceac8eb3bed7bd302a4e3bb63672ab2e313a51e9eb3569d46d71f452667d",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0247.md",
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0309.md"
],
"r624_join": false
},
"0x6f63bb40": {
"bytes": 100,
"insns": 45,
"boundary": "ret+cc(12)",
"head8": "558bec51894dfc8d",
"sha": "02688a3ef7b6439d53014c029ea49f746a84827ce647f824592bb24adb8502ae",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0309.md"
],
"r624_join": false
},
"0x6f64c1e0": {
"bytes": 568,
"insns": 167,
"boundary": "ret+cc(8)",
"head8": "558bec83ec3c538b",
"sha": "80a6112ce708261e006577fb624c00e5a6f5de2b4c69279e8a10a0fa3b7cf4eb",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0318.md",
"docs\\evidence\\e0340.md",
"docs\\old\\TRACKS-archive-20261123.md"
],
"r624_join": false
},
"0x6f64c5f0": {
"bytes": 94,
"insns": 42,
"boundary": "ret+cc(2)",
"head8": "558bec515356894d",
"sha": "a62f113602ea87f1749daa5a76a956ce2ecb09449c0034fc73f5c3c93d7bd018",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0281.md",
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f64d5f0": {
"bytes": 108,
"insns": 48,
"boundary": "ret+cc(4)",
"head8": "558bec515356578b",
"sha": "2b55fa79929a06316d792c805329813f2340169cc6d0b81a169606ac6de57f46",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0318.md",
"docs\\evidence\\e0336.md"
],
"r624_join": false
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
"r624_join": false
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
"r624_join": false
},
"0x6f650cb0": {
"bytes": 798,
"insns": 264,
"boundary": "ret+cc(2)",
"head8": "558bec83ec605356",
"sha": "b379fc0fe66bbe1ab1c2954eee6c0365887f11f6ba6fae0bcabd07046be9dd25",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0261.md",
"docs\\evidence\\e0335.md",
"docs\\old\\TRACKS-archive-20261210.md"
],
"r624_join": false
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
"r624_join": false
},
"0x6f6527b0": {
"bytes": 137,
"insns": 54,
"boundary": "ret+cc(7)",
"head8": "558bec51538b1d38",
"sha": "d418b4886efd2109dee429d8183d6ceaa615058efd68554d56904bdd838824a1",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0250.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
},
"0x6f652c40": {
"bytes": 56,
"insns": 22,
"boundary": "ret+cc(8)",
"head8": "558bec53568bd98d",
"sha": "216d150b1e0a7eafe59721d98c1214020d8fd2c8f73612f65119b24c140269e3",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0257.md",
"docs\\evidence\\e0308.md",
"docs\\evidence\\e0328.md",
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f652fa0": {
"bytes": 420,
"insns": 136,
"boundary": "ret+cc(12)",
"head8": "558bec8b550883ec",
"sha": "95ac7ff95db090787c0a00a67d52386175a598853a43b9d2d75a9e88daf792c6",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0257.md",
"docs\\evidence\\e0308.md",
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f653220": {
"bytes": 4388,
"insns": 1247,
"boundary": "decode-fail",
"head8": "558bec6aff68377c",
"sha": "43931bafdd367e9a3ae69cae12cb70dad2660f55f33ed38e042384dca8c9bf45",
"term": "outsd dx, dword ptr gs:[esi]",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0281.md"
],
"r624_join": false
},
"0x6f65a140": {
"bytes": 1022,
"insns": 275,
"boundary": "ret+cc(2)",
"head8": "558bec6aff68d17d",
"sha": "b520a5c303326271ebf8c606e52d4280fc93b357fe074dc7f754d1e8e7094476",
"term": "ret 0x18",
"docs_zero": false,
"docs_hits": [
"docs\\DOTA_STATUS.md",
"docs\\evidence\\e0249.md",
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0256.md"
],
"r624_join": false
},
"0x6f65a9c0": {
"bytes": 95,
"insns": 37,
"boundary": "ret+cc(1)",
"head8": "558bec33c08bd1f6",
"sha": "bd960b2c9eb0ce7c26476c66a6d07d53fbc8f61be2c842a205cc31f1f52ee396",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0250.md"
],
"r624_join": false
},
"0x6f65c9d0": {
"bytes": 100,
"insns": 29,
"boundary": "ret+cc(12)",
"head8": "558bec6aff68687f",
"sha": "bab08be8c68c3324fc0c8a1729bd5467915c34409b765b54be5d5c4a3f7e2012",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f65ce20": {
"bytes": 264,
"insns": 92,
"boundary": "ret+cc(8)",
"head8": "558bec6aff68c080",
"sha": "ac1064e8dcd5b093d88a6999cecbe08a003612534faf45592b82749287ee80cc",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0308.md"
],
"r624_join": false
},
"0x6f65ee40": {
"bytes": 275,
"insns": 95,
"boundary": "ret+cc(12)",
"head8": "558bec6aff682088",
"sha": "28944a805b1f9478c7e5bb684523e95d8a4cb17b37aab3660d8f340bada17e9f",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md"
],
"r624_join": false
},
"0x6f65ef60": {
"bytes": 275,
"insns": 95,
"boundary": "ret+cc(12)",
"head8": "558bec6aff686088",
"sha": "c13efa894dd0b60d7d42b7ec66445bbc6ec6354d341c3912af9440c5aad5ccb6",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
},
"0x6f65fdb0": {
"bytes": 284,
"insns": 98,
"boundary": "ret+cc(4)",
"head8": "558bec6aff68f08a",
"sha": "c30bc66aa5ce2fb29c8055e2fbc2482a4052f58a1d02ddd07f4743ae39dd3f47",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md"
],
"r624_join": false
},
"0x6f65fed0": {
"bytes": 283,
"insns": 98,
"boundary": "ret+cc(5)",
"head8": "558bec6aff68308b",
"sha": "9b62d518a0bcf39d23e658f37fdb04995001cb16bcfc42789f41cec64f304231",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0335.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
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
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0269.md"
],
"r624_join": false
},
"0x6f662bf0": {
"bytes": 197,
"insns": 71,
"boundary": "ret+cc(11)",
"head8": "558bec568bf1f746",
"sha": "c047711927928aeec1ada622eb2cb7db63955e2a79802494b85fb893f63937a6",
"term": "ret 0xc",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0261.md",
"docs\\evidence\\e0264.md"
],
"r624_join": false
},
"0x6f662cc0": {
"bytes": 46,
"insns": 18,
"boundary": "ret+cc(2)",
"head8": "558bec568bf16a01",
"sha": "fbd2c0864d1b9aadd9b5b19431da1b3d3b2bf96937a354e742eedc48315ec685",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0258.md",
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0318.md"
],
"r624_join": false
},
"0x6f662d00": {
"bytes": 92,
"insns": 40,
"boundary": "ret+cc(4)",
"head8": "558bec5156894dfc",
"sha": "9601308896ea00cba5c24a7fd6861f2962b0cf9ae624ad462cdef706cd0045e8",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f667330": {
"bytes": 6,
"insns": 2,
"boundary": "ret+cc(10)",
"head8": "b874656443c3cccc",
"sha": "f8e4934e131056b564e2246c873d6b15f7abfa862e0ee3499917749edd637225",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0278.md"
],
"r624_join": false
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
"docs\\evidence\\e0257.md",
"docs\\evidence\\e0258.md"
],
"r624_join": false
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
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0308.md"
],
"r624_join": false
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
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0253.md"
],
"r624_join": false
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
"docs\\evidence\\e0308.md",
"docs\\tracks\\tr-glue.md"
],
"r624_join": false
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
"docs\\evidence\\e0258.md",
"docs\\evidence\\e0269.md"
],
"r624_join": false
},
"0x6f669be0": {
"bytes": 190,
"insns": 64,
"boundary": "ret+cc(2)",
"head8": "558bec83ec0c5356",
"sha": "f0b419babb449cae3aba318e0f91d5f8031357d9baf61d15fc907252ff2d474d",
"term": "ret 0x10",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0257.md",
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0310.md",
"docs\\evidence\\e0313.md"
],
"r624_join": false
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
"r624_join": false
},
"0x6f66a080": {
"bytes": 124,
"insns": 46,
"boundary": "ret+cc(4)",
"head8": "558bec578bf98b97",
"sha": "0b7cc448fa2f275fa9997b07b80b274cdde17e89c57bf3c4371aff52bc6ab067",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0313.md",
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f66b210": {
"bytes": 70,
"insns": 27,
"boundary": "ret+cc(10)",
"head8": "558bec33c08bd1f6",
"sha": "53ff28373b2e071641fa90e23d1d03b7ce1011d62df751d377ca5b7dc35ffc25",
"term": "ret 8",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f66b260": {
"bytes": 455,
"insns": 150,
"boundary": "ret+cc(9)",
"head8": "558bec6aff6820a7",
"sha": "d1841f7c9a6d591fdd22fa3765f55cd044f374462da1edc3b49e93de112084d6",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"r624_join": true
},
"0x6f66e6e0": {
"bytes": 29,
"insns": 11,
"boundary": "ret+cc(3)",
"head8": "a13842be6f560fb7",
"sha": "6a65d99b1943950996957c9c4c87751cc283bd7d0e27ef68bf6bd708c1a4ecf7",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0246.md",
"docs\\evidence\\e0281.md",
"docs\\evidence\\e0335.md"
],
"r624_join": false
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
"r624_join": false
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
"docs\\evidence\\e0223.md",
"docs\\evidence\\e0240.md"
],
"r624_join": false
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
"docs\\evidence\\e0309.md",
"docs\\evidence\\e0310.md"
],
"r624_join": false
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
"r624_join": false
},
"0x6f672a90": {
"bytes": 40,
"insns": 14,
"boundary": "ret+cc(8)",
"head8": "558bec837d0c00ff",
"sha": "d060189d643d76ec423a46b6e657cf09d514be96e5a33ad59b5b7600f3dbbfcb",
"term": "ret 8",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0308.md",
"docs\\evidence\\e0309.md"
],
"r624_join": false
},
"0x6f673200": {
"bytes": 281,
"insns": 96,
"boundary": "ret+cc(7)",
"head8": "558bec6aff6890a9",
"sha": "64fd57c952a801a4a7ff46693e0936a736124015be0a18900a4faef3b10e749b",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0269.md",
"docs\\evidence\\e0278.md"
],
"r624_join": false
},
"0x6f673490": {
"bytes": 92,
"insns": 40,
"boundary": "ret+cc(4)",
"head8": "558bec5156894dfc",
"sha": "0cb90675611e07036e6d086853d3d3fdfda4332086a3f2aa1a2e031609a6f73d",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f673710": {
"bytes": 91,
"insns": 39,
"boundary": "ret+cc(5)",
"head8": "558bec83ec0c578b",
"sha": "7e359904bdf2e734e580abbd359c7e7eb6844a6b30672dc6a81f1a0d6aa4caa6",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0308.md",
"docs\\evidence\\e0335.md"
],
"r624_join": false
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
"docs\\old\\TRACKS-archive-20261210.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
},
"0x6f674370": {
"bytes": 108,
"insns": 48,
"boundary": "ret+cc(4)",
"head8": "558bec515356578b",
"sha": "e345efa7f6352a108e03e5d7e45f61ee33569a8e9979bacc65403c5a5df99772",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0318.md"
],
"r624_join": false
},
"0x6f675d20": {
"bytes": 35,
"insns": 13,
"boundary": "ret+cc(12)",
"head8": "568bf16a008b06ff",
"sha": "e5007b1ed028b0a0ab8351f2e9aa797bd76d65bbd7f0304e7cfd53c277c74d18",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0330.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
},
"0x6f676600": {
"bytes": 5,
"insns": 1,
"boundary": "jmp+cc(11)",
"head8": "e91b33ceffcccccc",
"sha": "9a89b6cd070e501d438e85d0c1ef8951bf7a138bb57f6ec79db6fd091ecc983e",
"term": "jmp 0x6f359920",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0328.md",
"docs\\evidence\\e0335.md"
],
"r624_join": false
},
"0x6f676610": {
"bytes": 15,
"insns": 6,
"boundary": "ret+cc(1)",
"head8": "558bec8b5508e895",
"sha": "74c276227d23609cf4a225564cf1c8750ed864e51f172b48585d05d1b1e511ac",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0335.md"
],
"r624_join": false
},
"0x6f6776c0": {
"bytes": 86,
"insns": 32,
"boundary": "ret+cc(10)",
"head8": "558bec56578bf9ba",
"sha": "a4170293a657ec2d652cdcfe6242bc360100272950ebb2a00823ab18d8c3cc94",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0258.md",
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0310.md"
],
"r624_join": false
},
"0x6f677ef0": {
"bytes": 598,
"insns": 191,
"boundary": "ret+cc(10)",
"head8": "558bec51538bd956",
"sha": "8ca2b91bb9cf395c4f399a0e19ee43cd646baf3d6a2a290c4c3e8bc5726ef870",
"term": "ret 0x14",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0257.md",
"docs\\evidence\\e0278.md",
"docs\\evidence\\e0308.md"
],
"r624_join": false
},
"0x6f67a100": {
"bytes": 196,
"insns": 56,
"boundary": "ret+cc(12)",
"head8": "558bec83ec1056ff",
"sha": "452f74c6c4d29afe79f70c22b06f863e6ffa3732ada18fabd9e34159bba7d692",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0265.md",
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f67c430": {
"bytes": 24,
"insns": 8,
"boundary": "ret+cc(8)",
"head8": "558becff7508ff71",
"sha": "4e17d1af4762baf6786abf5234b4cd50b2e94d6864f0e9558d4433c39b3869b4",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f67cec0": {
"bytes": 108,
"insns": 48,
"boundary": "ret+cc(4)",
"head8": "558bec515356578b",
"sha": "acd11f1a963ad3cb474bd372a99087e22a34e83a17100b5b559df706ed86036e",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0308.md"
],
"r624_join": false
},
"0x6f67cf50": {
"bytes": 108,
"insns": 48,
"boundary": "ret+cc(4)",
"head8": "558bec515356578b",
"sha": "9801dac9c1eedb07a6946d08b39f4046d677b845223c26906fbd5090f7b143d1",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0318.md",
"docs\\evidence\\e0340.md"
],
"r624_join": false
},
"0x6f67dc20": {
"bytes": 26,
"insns": 9,
"boundary": "ret+cc(6)",
"head8": "558bec8b89f00100",
"sha": "c522c4c8837dda6e52e91bf0c286b464e8c6312920736431ab7ad77a7ce5b1e7",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0308.md"
],
"r624_join": false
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
"docs\\evidence\\e0261.md",
"docs\\evidence\\e0264.md"
],
"r624_join": false
},
"0x6f67fa80": {
"bytes": 15,
"insns": 6,
"boundary": "ret+cc(1)",
"head8": "558bec8b5508e895",
"sha": "33d09d4296791ec8a24442284ed5ee2cc08f205c8be1c94352edb1572c2a3fef",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0269.md"
],
"r624_join": false
},
"0x6f67fb00": {
"bytes": 281,
"insns": 81,
"boundary": "ret+cc(7)",
"head8": "558bec5153568bf1",
"sha": "fc34dae02c46db188d1db3ca9b48e9766b20c53f4f6f08a22b5c12c8e3dca24c",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0213.md",
"docs\\evidence\\e0250.md",
"docs\\evidence\\e0328.md"
],
"r624_join": false
},
"0x6f685640": {
"bytes": 46,
"insns": 10,
"boundary": "ret+cc(2)",
"head8": "c70100000000c741",
"sha": "943f5036f641486059dcaf1dc48a7377933ec490c3e3e92aa5a5c5d12bc63a69",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0279.md"
],
"r624_join": false
},
"0x6f685690": {
"bytes": 62,
"insns": 20,
"boundary": "ret+cc(2)",
"head8": "558bec8b45088b00",
"sha": "a1d2086cb611da47e2d1357226ed409359d231d24d89a639d4649428772e13be",
"term": "ret 0x14",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0169.md",
"docs\\evidence\\e0240.md",
"docs\\evidence\\e0257.md",
"docs\\evidence\\e0258.md"
],
"r624_join": false
},
"0x6f697870": {
"bytes": 140,
"insns": 61,
"boundary": "ret+cc(4)",
"head8": "558bec83ec0c5356",
"sha": "c6a8b157bf74b88ac59410c922c1c06c3ed9c1170f92553a6a6a92580ab7b258",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0279.md"
],
"r624_join": false
},
"0x6f6a0ad0": {
"bytes": 4,
"insns": 2,
"boundary": "ret+cc(12)",
"head8": "8b4128c3cccccccc",
"sha": "f9ab56c764100f6de974a6afa5ca5ea00146ab6bd602328393ec5e4228c34b90",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0257.md",
"docs\\evidence\\e0264.md",
"docs\\evidence\\e0279.md",
"docs\\evidence\\e0313.md"
],
"r624_join": false
},
"0x6f6a10d0": {
"bytes": 23,
"insns": 11,
"boundary": "ret+cc(9)",
"head8": "568bf10fb6462450",
"sha": "72f2f7ade9256a67da4f0fea2865af9e80e3288f53db83d52e35c98290f9c6f8",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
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
"docs\\evidence\\e0279.md",
"docs\\evidence\\e0318.md"
],
"r624_join": false
},
"0x6f6ac570": {
"bytes": 31,
"insns": 14,
"boundary": "ret+cc(1)",
"head8": "56578bf28bf9e815",
"sha": "ac418888896eb83012f078343ff0113d44b4f47fe24deee1230115057f285c58",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md"
],
"r624_join": false
},
"0x6f6ace60": {
"bytes": 175,
"insns": 76,
"boundary": "ret+cc(1)",
"head8": "558bec83ec0ca174",
"sha": "ca7c557d763dd759f152da53715af6ca0e3026a4c8b3ecd456773f2c4a0c1807",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0245.md",
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0309.md",
"docs\\evidence\\e0310.md"
],
"r624_join": false
},
"0x6f6ad030": {
"bytes": 229,
"insns": 79,
"boundary": "ret+cc(11)",
"head8": "558bec6aff68b0ed",
"sha": "5f2b85958699e3304a6724517b457f554c45ab907d4b6f6f403508b8fca3c21e",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md",
"docs\\evidence\\e0328.md"
],
"r624_join": false
},
"0x6f6ad240": {
"bytes": 31,
"insns": 14,
"boundary": "ret+cc(1)",
"head8": "56578bf28bf9e815",
"sha": "ac418888896eb83012f078343ff0113d44b4f47fe24deee1230115057f285c58",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0256.md"
],
"r624_join": false
},
"0x6f6bab20": {
"bytes": 220,
"insns": 79,
"boundary": "ret+cc(4)",
"head8": "558bec6aff684000",
"sha": "ce8ec29af3cfe4d61c9584dc8fe387ae9e77c45c2c7e0b48cb398c6bd454ef46",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f6bb810": {
"bytes": 182,
"insns": 67,
"boundary": "ret+cc(10)",
"head8": "558bec6aff68f002",
"sha": "378fdce332bf42055bcf701b2b884d8d60b7d0ae6df87f02e6498d5385ef7b13",
"term": "ret 4",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
},
"0x6f6bb960": {
"bytes": 74,
"insns": 29,
"boundary": "ret+cc(6)",
"head8": "558bec8b4508568b",
"sha": "64e39d472d90157500f383d0a4606b2e8e6c93edfdf7350a91bc11ea525c3169",
"term": "ret 4",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0247.md",
"docs\\evidence\\e0248.md",
"docs\\evidence\\e0335.md",
"docs\\evidence\\e0336.md"
],
"r624_join": false
},
"0x6f6bbf80": {
"bytes": 154,
"insns": 49,
"boundary": "ret+cc(6)",
"head8": "558bec83ec0c568b",
"sha": "10aed6670b3f5f588a7fd54fe790f40a9252ef671761e5468ae1aafb1a48ec8d",
"term": "ret",
"docs_zero": false,
"docs_hits": [
"docs\\evidence\\e0247.md",
"docs\\evidence\\e0336.md",
"docs\\old\\TRACKS-archive-20261210.md",
"docs\\tracks\\tr-battle.md"
],
"r624_join": false
},
"0x6f6bc6c0": {
"bytes": 275,
"insns": 90,
"boundary": "ret+cc(12)",
"head8": "558bec6aff68c803",
"sha": "e7456f0aaa34d7df2cb3f9a9361ccdd790c864510717bbb00b68ea7f7b51ba59",
"term": "ret",
"docs_zero": true,
"docs_hits": [],
"r624_join": false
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
"docs\\evidence\\e0127.md",
"docs\\evidence\\e0134.md"
],
"r624_join": false
}
},
"profiles": {
"0x6f045e90": {
"thiscall": null,
"domains": [
"0xc"
],
"gates": [],
"term": "ret 4",
"n_calls": 3,
"n_vt": 0
},
"0x6f0461f0": {
"thiscall": null,
"domains": [
"0xc"
],
"gates": [],
"term": "ret 0xc",
"n_calls": 5,
"n_vt": 2
},
"0x6f046470": {
"thiscall": null,
"domains": [
"0xc"
],
"gates": [],
"term": "ret 8",
"n_calls": 5,
"n_vt": 2
},
"0x6f34f1a0": {
"thiscall": null,
"domains": [
"0x34",
"0x3c4"
],
"gates": [
[
"0x6f34f1fe",
"cmp eax, dword ptr [edi + 0x3b8]"
]
],
"term": "ret 4",
"n_calls": 8,
"n_vt": 0
},
"0x6f3dac10": {
"thiscall": null,
"domains": [
"0x30"
],
"gates": [],
"term": "ret 4",
"n_calls": 29,
"n_vt": 3
},
"0x6f3df340": {
"thiscall": null,
"domains": [
"0x10",
"0x2b0",
"0x30",
"0xc"
],
"gates": [
[
"0x6f3df3c1",
"cmp dword ptr [eax + 0xc], 0x2b61676c"
],
[
"0x6f3df3da",
"cmp dword ptr [edx + 0x20], 0"
],
[
"0x6f3df421",
"cmp eax, 0xd01f2"
],
[
"0x6f3df4c3",
"cmp eax, 0xc"
]
],
"term": "jmp 0x6f3df497",
"n_calls": 17,
"n_vt": 2
},
"0x6f3e00c0": {
"thiscall": null,
"domains": [
"0x10",
"0x30",
"0xc"
],
"gates": [
[
"0x6f3e0121",
"cmp dword ptr [ebp + 0x10], esi"
],
[
"0x6f3e0173",
"cmp dword ptr [eax + 0xc], 0x2b61676c"
],
[
"0x6f3e018c",
"cmp dword ptr [edx + 0x20], 0"
],
[
"0x6f3e0199",
"cmp edi, 0xd0009"
],
[
"0x6f3e01a1",
"cmp dword ptr [ebp - 0x1c], 0"
],
[
"0x6f3e020b",
"cmp edi, 0xd0047"
],
[
"0x6f3e0248",
"cmp edi, dword ptr [eax + 0x2b0]"
],
[
"0x6f3e02b2",
"cmp dword ptr [ebp - 0x1c], 0"
]
],
"term": "ret 0x10",
"n_calls": 19,
"n_vt": 4
},
"0x6f3e4a20": {
"thiscall": null,
"domains": [
"0x30",
"0xa4"
],
"gates": [],
"term": "ret",
"n_calls": 28,
"n_vt": 5
},
"0x6f3e4c50": {
"thiscall": null,
"domains": [
"0x30",
"0x8c",
"0x94",
"0x98",
"0xc"
],
"gates": [
[
"0x6f3e4ea8",
"cmp dword ptr [ebp - 0x88], 0"
]
],
"term": "ret 8",
"n_calls": 36,
"n_vt": 1
},
"0x6f3f0360": {
"thiscall": null,
"domains": [
"0x11c",
"0x30",
"0xa4"
],
"gates": [
[
"0x6f3f0460",
"cmp dword ptr [ecx + 0x3e0], 0"
]
],
"term": "ret",
"n_calls": 58,
"n_vt": 10
},
"0x6f3f90a0": {
"thiscall": null,
"domains": [
"0x10",
"0x2b0",
"0x30",
"0xc"
],
"gates": [
[
"0x6f3f90ce",
"cmp byte ptr [ecx + 0x30], 0xc"
],
[
"0x6f3f911c",
"cmp dword ptr [ecx + 0x30], ebx"
]
],
"term": "ret 0xc",
"n_calls": 3,
"n_vt": 1
},
"0x6f3f9170": {
"thiscall": null,
"domains": [
"0x10",
"0x18c",
"0x2b0",
"0x30",
"0xc"
],
"gates": [],
"term": "ret 0xc",
"n_calls": 7,
"n_vt": 1
},
"0x6f3f9260": {
"thiscall": null,
"domains": [
"0x10",
"0x18c",
"0x2b0",
"0x30",
"0xc"
],
"gates": [],
"term": "ret 0xc",
"n_calls": 5,
"n_vt": 1
},
"0x6f3fb230": {
"thiscall": null,
"domains": [
"0x30"
],
"gates": [],
"term": "ret",
"n_calls": 18,
"n_vt": 0
},
"0x6f400710": {
"thiscall": "edi",
"domains": [
"0x30",
"0x8c"
],
"gates": [
[
"0x6f40073c",
"test dword ptr [edi + 0x20], 0x100"
]
],
"term": "ret",
"n_calls": 6,
"n_vt": 1
},
"0x6f404910": {
"thiscall": null,
"domains": [
"0x30"
],
"gates": [],
"term": "ret",
"n_calls": 18,
"n_vt": 0
},
"0x6f404b00": {
"thiscall": null,
"domains": [
"0x2b0",
"0x30"
],
"gates": [
[
"0x6f404b2e",
"cmp byte ptr [ecx + 0x30], 0xc"
],
[
"0x6f404b62",
"cmp dword ptr [eax + 0x30], ebx"
]
],
"term": "ret 4",
"n_calls": 3,
"n_vt": 1
},
"0x6f404b90": {
"thiscall": null,
"domains": [
"0x2b0",
"0x30"
],
"gates": [
[
"0x6f404c4c",
"cmp dword ptr [eax + 0x30], edi"
]
],
"term": "ret 4",
"n_calls": 10,
"n_vt": 0
},
"0x6f404cd0": {
"thiscall": null,
"domains": [
"0x18c",
"0x2b0",
"0x30"
],
"gates": [],
"term": "ret 4",
"n_calls": 5,
"n_vt": 1
},
"0x6f405270": {
"thiscall": null,
"domains": [
"0x30",
"0x8c",
"0xa4"
],
"gates": [],
"term": "ret 4",
"n_calls": 12,
"n_vt": 1
},
"0x6f405770": {
"thiscall": null,
"domains": [
"0xb8"
],
"gates": [],
"term": "ret",
"n_calls": 1,
"n_vt": 2
},
"0x6f405800": {
"thiscall": null,
"domains": [
"0xb8"
],
"gates": [],
"term": "ret",
"n_calls": 1,
"n_vt": 2
},
"0x6f408d70": {
"thiscall": null,
"domains": [
"0x30",
"0x8c",
"0x94",
"0x98"
],
"gates": [
[
"0x6f408d86",
"cmp dword ptr [edi + 0x94], 0"
]
],
"term": "ret",
"n_calls": 24,
"n_vt": 1
},
"0x6f40bc30": {
"thiscall": null,
"domains": [
"0x30",
"0xa4"
],
"gates": [
[
"0x6f40bc53",
"cmp esi, dword ptr [ebp + 0xc]"
],
[
"0x6f40bcf3",
"cmp dword ptr [ebp + 0xc], 0"
]
],
"term": "ret 0xc",
"n_calls": 23,
"n_vt": 1
},
"0x6f40c050": {
"thiscall": null,
"domains": [
"0x2c",
"0x34"
],
"gates": [
[
"0x6f40c0b3",
"test byte ptr [ecx + 0x5c], 0x10"
]
],
"term": "ret 4",
"n_calls": 14,
"n_vt": 2
},
"0x6f40f550": {
"thiscall": null,
"domains": [
"0x2b0",
"0x30"
],
"gates": [
[
"0x6f40f57e",
"cmp byte ptr [ecx + 0x30], 0xc"
],
[
"0x6f40f5ba",
"cmp dword ptr [eax + 0x30], ebx"
]
],
"term": "ret 4",
"n_calls": 5,
"n_vt": 1
},
"0x6f412f90": {
"thiscall": null,
"domains": [
"0x18c",
"0x2b0",
"0x30",
"0x34"
],
"gates": [
[
"0x6f4130fb",
"cmp esi, dword ptr [ebp - 0x10]"
]
],
"term": "ret 8",
"n_calls": 11,
"n_vt": 2
},
"0x6f413760": {
"thiscall": null,
"domains": [
"0x18c",
"0x30",
"0x34",
"0xc"
],
"gates": [
[
"0x6f413837",
"cmp dword ptr [eax + 0x2b0], edi"
],
[
"0x6f4138b2",
"cmp dword ptr [ebp - 0xc], 0"
],
[
"0x6f4138fe",
"cmp edi, dword ptr [eax + 0x2b0]"
]
],
"term": "ret 8",
"n_calls": 14,
"n_vt": 7
},
"0x6f413af0": {
"thiscall": null,
"domains": [
"0x18c",
"0x30",
"0x34",
"0xc"
],
"gates": [
[
"0x6f413b5d",
"cmp dword ptr [ebx + 0x2b0], esi"
],
[
"0x6f413c0a",
"cmp esi, dword ptr [ebx + 0x2b0]"
]
],
"term": "ret 8",
"n_calls": 9,
"n_vt": 2
},
"0x6f413d30": {
"thiscall": null,
"domains": [
"0x2b0",
"0x30",
"0x34"
],
"gates": [],
"term": "ret 8",
"n_calls": 10,
"n_vt": 0
},
"0x6f413e80": {
"thiscall": null,
"domains": [
"0x30",
"0x34"
],
"gates": [
[
"0x6f413eea",
"cmp dword ptr [ebx + 0x2b0], esi"
],
[
"0x6f413f25",
"cmp esi, dword ptr [ebx + 0x2b0]"
]
],
"term": "ret 8",
"n_calls": 9,
"n_vt": 0
},
"0x6f413f40": {
"thiscall": null,
"domains": [
"0x30",
"0x34"
],
"gates": [
[
"0x6f413f88",
"cmp dword ptr [ebx + 0x2b0], esi"
],
[
"0x6f413fc3",
"cmp esi, dword ptr [ebx + 0x2b0]"
]
],
"term": "ret 8",
"n_calls": 7,
"n_vt": 0
},
"0x6f4156c0": {
"thiscall": null,
"domains": [
"0x18c",
"0x30",
"0x34"
],
"gates": [
[
"0x6f4157e9",
"cmp eax, 0x40"
]
],
"term": "ret 4",
"n_calls": 17,
"n_vt": 1
},
"0x6f416400": {
"thiscall": null,
"domains": [
"0x18c",
"0x30",
"0x34"
],
"gates": [
[
"0x6f416423",
"cmp esi, 0xd001e"
],
[
"0x6f41642b",
"cmp esi, 0xd001a"
],
[
"0x6f416433",
"cmp esi, 0xd0007"
],
[
"0x6f41643b",
"cmp esi, 0xd000a"
],
[
"0x6f41645b",
"cmp esi, 0xd01f3"
]
],
"term": "ret 4",
"n_calls": 31,
"n_vt": 0
},
"0x6f416860": {
"thiscall": null,
"domains": [
"0x18c",
"0x30",
"0x34"
],
"gates": [
[
"0x6f416883",
"cmp ebx, 0xd0008"
]
],
"term": "ret 4",
"n_calls": 19,
"n_vt": 0
},
"0x6f46e0b0": {
"thiscall": "esi",
"domains": [],
"gates": [
[
"0x6f46e0b9",
"cmp dword ptr [esi + 0x158], 1"
]
],
"term": "ret",
"n_calls": 6,
"n_vt": 0
},
"0x6f52f3e0": {
"thiscall": null,
"domains": [
"0x1f0",
"0x1f8",
"0x30"
],
"gates": [],
"term": "ret",
"n_calls": 10,
"n_vt": 4
},
"0x6f563d20": {
"thiscall": null,
"domains": [
"0x10",
"0x30",
"0x94",
"0x9c"
],
"gates": [
[
"0x6f563d2b",
"cmp ebx, dword ptr [edi + 0x9c]"
],
[
"0x6f563d37",
"cmp dword ptr [ebp + 0xc], 0"
],
[
"0x6f563d86",
"test dword ptr [edi + 0xbc], edx"
],
[
"0x6f563e40",
"cmp dword ptr [edi + 0x98], eax"
],
[
"0x6f563e62",
"cmp dword ptr [edi + 0x98], 0"
],
[
"0x6f563e7d",
"cmp dword ptr [ebp + 0x10], 1"
]
],
"term": "ret 0xc",
"n_calls": 24,
"n_vt": 3
},
"0x6f570f20": {
"thiscall": null,
"domains": [
"0x1f0",
"0x1f8",
"0x30",
"0x8c"
],
"gates": [
[
"0x6f570f5e",
"test dword ptr [edi + 0x5c], 0x100"
],
[
"0x6f570f93",
"test byte ptr [esi + 0x22], 1"
],
[
"0x6f571055",
"test byte ptr [esi + 0x20], 2"
]
],
"term": "ret",
"n_calls": 21,
"n_vt": 6
},
"0x6f587750": {
"thiscall": null,
"domains": [
"0x30",
"0x50"
],
"gates": [
[
"0x6f587759",
"cmp dword ptr [eax + 8], 0xd01c3"
],
[
"0x6f587844",
"test ah, 0x44"
]
],
"term": "ret 4",
"n_calls": 18,
"n_vt": 3
},
"0x6f588800": {
"thiscall": null,
"domains": [
"0x30",
"0xd4",
"0xdc",
"0xe0",
"0xf0"
],
"gates": [
[
"0x6f588809",
"cmp dword ptr [eax + 8], 0xd01c3"
],
[
"0x6f5888d8",
"test ah, 0x44"
]
],
"term": "ret 4",
"n_calls": 18,
"n_vt": 4
},
"0x6f5bb9a0": {
"thiscall": "esi",
"domains": [
"0x30"
],
"gates": [],
"term": "ret",
"n_calls": 5,
"n_vt": 0
},
"0x6f5caaf0": {
"thiscall": null,
"domains": [
"0x1ec",
"0x210",
"0xc",
"0xfc"
],
"gates": [
[
"0x6f5cab1d",
"test dword ptr [edi + 0x20], 0x40000000"
],
[
"0x6f5caba5",
"test ah, 0x44"
]
],
"term": "ret 0x10",
"n_calls": 11,
"n_vt": 2
},
"0x6f5d2640": {
"thiscall": null,
"domains": [
"0x124",
"0xa8"
],
"gates": [
[
"0x6f5d264e",
"cmp eax, 0x27"
],
[
"0x6f5d270c",
"cmp eax, 0xd01c1"
],
[
"0x6f5d2746",
"cmp eax, 0xd01c3"
],
[
"0x6f5d275e",
"cmp eax, 0xd01b0"
]
],
"term": "ret 4",
"n_calls": 9,
"n_vt": 0
},
"0x6f606560": {
"thiscall": null,
"domains": [
"0x30",
"0x70"
],
"gates": [],
"term": "ret",
"n_calls": 10,
"n_vt": 0
},
"0x6f62e960": {
"thiscall": null,
"domains": [
"0x100",
"0x108",
"0x110",
"0x1e8",
"0x1ec",
"0x1f0",
"0x1f8",
"0x20",
"0x30",
"0xd8"
],
"gates": [
[
"0x6f62e986",
"test eax, 0x100"
],
[
"0x6f62e991",
"test eax, 0x200"
],
[
"0x6f62e99c",
"test eax, 0x800000"
],
[
"0x6f62eaaf",
"test byte ptr [ebx + 0x20], 1"
],
[
"0x6f62eab5",
"test byte ptr [ebx + 0x5c], 0x10"
],
[
"0x6f62eae1",
"test dword ptr [edi + 0x20], 0x8000"
],
[
"0x6f62eb53",
"test ah, 0x44"
],
[
"0x6f62ed9b",
"test dword ptr [edi + 0x20], 0x8000"
]
],
"term": "ret",
"n_calls": 63,
"n_vt": 23
},
"0x6f65aa20": {
"thiscall": null,
"domains": [
"0x134"
],
"gates": [
[
"0x6f65aa9e",
"test byte ptr [esi + 0x5f], 1"
],
[
"0x6f65aaba",
"test dword ptr [esi + 0x5c], 0x40000000"
]
],
"term": "ret 8",
"n_calls": 8,
"n_vt": 1
},
"0x6f66b260": {
"thiscall": null,
"domains": [
"0x10",
"0x134",
"0x14",
"0x18",
"0x54",
"0xc"
],
"gates": [
[
"0x6f66b362",
"cmp dword ptr [eax + 0xc], 0x2b61676c"
],
[
"0x6f66b3ad",
"test dword ptr [ebx + 0x5c], 0x1000000"
],
[
"0x6f66b3ce",
"test dword ptr [ebx + 0x5c], 0x40000000"
]
],
"term": "ret 8",
"n_calls": 14,
"n_vt": 4
},
"0x6f6bb9e0": {
"thiscall": null,
"domains": [
"0x4c",
"0x7c"
],
"gates": [
[
"0x6f6bb9ee",
"cmp eax, 0xa"
],
[
"0x6f6bba91",
"test byte ptr [esi + 0x20], 2"
],
[
"0x6f6bba97",
"cmp dword ptr [esi + 0x28], 0"
]
],
"term": "ret",
"n_calls": 9,
"n_vt": 0
},
"0x6f89ba40": {
"thiscall": null,
"domains": [
"0x28",
"0x2b0"
],
"gates": [
[
"0x6f89bb6f",
"cmp dword ptr [eax + 0x30], ecx"
]
],
"term": "ret 4",
"n_calls": 14,
"n_vt": 0
},
"0x6f89fef0": {
"thiscall": null,
"domains": [
"0x24",
"0x28",
"0x2b0",
"0x30"
],
"gates": [
[
"0x6f8a00a3",
"cmp dword ptr [eax + 0x30], ecx"
]
],
"term": "ret 4",
"n_calls": 19,
"n_vt": 2
}
},
"doc_joins": {
"0x6f3f0360": "e0256 8.2 完成站五类落点定谳（段级既档 join）",
"0x6f3e00c0": "e0256 target_order_gate 门条件 {7/3/0x15/0xdd}（段级既档 join）",
"0x6f3e4a20": "e0308 复活执行体段级叙事（sub esp,0x4c·唯一调用站 0x6f407b16·既档 join）",
"0x6f62e960": "e0340 morph 两大体伪码 7116B 在库（FUN_6f46f440 ×6·段级 join·SEQ 机读层本刀）",
"0x6f65aa20": "e0250 增补二十七 单位可见性联动更新段级（184B 15 块·既档 join）",
"0x6f89ba40": "e0330 CAiPlayer::GetHeroBuildTime 业务名引用（既档 join）",
"0x6f3dac10": "e0308 U-H4 酒馆 Awaken 链引用＋e0333 FUN_6f35a010 caller 清单（引用级 join）",
"0x6f3e4c50": "e0294 分发器宿主清单＋e0333 caller 清单（引用级 join）",
"0x6f408d70": "e0294 清单＋e0333 caller 清单（引用级 join）",
"0x6f606560": "e0340 12 caller 清单＋伪码 raw 在库（引用级 join）",
"0x6f404b90": "e0256 vt+0x33c 槽值/可生产清单判据（引用级 join）",
"0x6f0461f0": "e0309 提交体 caller 链 call 行（引用级 join）"
},
"presence": [
[
"e0256_82",
"docs/evidence/e0256.md",
"8.2 完成站"
],
[
"e0308_revive",
"docs/evidence/e0308.md",
"复活执行体"
],
[
"e0340_morph",
"docs/evidence/e0340.md",
"FUN_6f62e960"
],
[
"e0250_vis",
"docs/evidence/e0250.md",
"单位可见性联动更新"
],
[
"e0330_buildtime",
"docs/evidence/e0330.md",
"GetHeroBuildTime"
],
[
"e0294_disp",
"docs/evidence/e0294.md",
"0x6f3e4c50"
]
],
"r624_probe": "evidence/parsers/probe_e0335_newhost9_ev.py",
"r624_summary_sha": "1651419ac33ba4355a8eb6634802cae09b5cfbd4eaaa79575faa4819fa8a8cab",
"r624_bodies": {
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
]
}
}
''')


# ---------- S0 identity ----------
check("S0.dll_sha", dll_sha == PIN["dll_sha"])

T = PIN["targets"]
C11 = PIN["callees11"]
ALLT = T + C11
JB = PIN["join_base"]
build_known()

# ---------- S1 extent re-pin join (51 targets, R624 PIN zero drift) ----------
for t in ALLT:
    hv = int(t, 16)
    ins, ext, note = walk(hv)
    p = PIN["bodies"][t]
    j = JB[t]
    check(f"S1.{hv:X}.extent", len(ins) == p["insns"] == j["insns"]
          and note == p["boundary"] == j["boundary"]
          and ext[1] - hv == p["bytes"] == j["bytes"]
          and hashlib.sha256(data[v2o(hv): v2o(hv) + p["bytes"]]).hexdigest() == p["sha"] == j["sha"]
          and data[v2o(hv): v2o(hv) + 8].hex() == p["head8"] == j["head8"])

# ---------- S2 full SEQ equality ----------
for t in ALLT:
    ins, _, _ = walk(int(t, 16))
    check(f"S2.{t}.seq", [[a, s, x] for a, s, x in ins] == PIN["bodies"][t]["seq"])

# ---------- S3 census three channels ----------
for t in ALLT:
    c = PIN["census"][t]
    check(f"S3.{t}.e8", rel_callers(int(t, 16), 0xE8) == c["e8"])
    check(f"S3.{t}.e9", rel_callers(int(t, 16), 0xE9) == c["e9"])
    check(f"S3.{t}.dw", dword_hits(int(t, 16)) == c["dw"])

# ---------- S4 station windows ----------
build_known()
R624B = {}
for k, v in PIN["r624_bodies"].items():
    hv = int(k, 16)
    if hv not in KNOWN:
        R624B[hv] = (v[0], v[1], v[2], v[3])


def resolve_host2(site, back=0x3000):
    for h, (st, en, n, note) in KNOWN.items():
        if st <= site < en:
            return h, "known"
    for h, (st, en, n, note) in R624B.items():
        if st <= site < en:
            return h, "r624body"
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


ok_all = True
kinds = {}
for t in ALLT:
    c = PIN["census"][t]
    ok = True
    for site_s, w in c["windows"].items():
        site = int(site_s, 16)
        h, how = resolve_host2(site)
        prev = prev_via_host(h, site) if h else None
        got = {"kind": w["kind"], "after": w["after"], "prev": prev,
               "host": hex(h) if h else None, "how": how}
        if got != w:
            ok = False
        kinds[how] = kinds.get(how, 0) + 1
    ok_all = ok_all and ok
check("S4.windows", ok_all)

# ---------- S5 outgoing callees ----------
docs_files = sorted((Path(ROOT) / "docs").rglob("*.md"))
OUTS = PIN["out2"]
ok_ext = True
for k, p in OUTS.items():
    hv = int(k, 16)
    ins, ext, note = walk(hv)
    if not (len(ins) == p["insns"] and note == p["boundary"]
            and ext[1] - hv == p["bytes"]
            and hashlib.sha256(data[v2o(hv): v2o(hv) + p["bytes"]]).hexdigest() == p["sha"]
            and data[v2o(hv): v2o(hv) + 8].hex() == p["head8"]):
        ok_ext = False
check("S5.out_extents", ok_ext)
zero = [k for k, p in OUTS.items() if not any(
    re.search(k[2:].encode(), f.read_bytes(), re.IGNORECASE) for f in docs_files)]
check("S5.docs_zero_set", sorted(zero) == sorted(k for k, p in OUTS.items() if p["docs_zero"]))
# per-body out_calls/vt_calls station tables
ok_calls = True
for t in ALLT:
    seq = PIN["bodies"][t]["seq"]
    calls = [[a, x.split()[-1]] for a, s, x in seq if x.startswith("call 0x")]
    vt = [[a, x] for a, s, x in seq if x.startswith("call dword ptr [") or x == "call eax"]
    if calls != PIN["bodies"][t]["out_calls"] or vt != PIN["bodies"][t]["vt_calls"]:
        ok_calls = False
check("S5.call_tables", ok_calls)

# ---------- S6 mechanical profiles ----------
ok_prof = True
for t, prof in PIN["profiles"].items():
    seq = PIN["bodies"][t]["seq"]
    texts = [x[2] for x in seq]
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
        ok_prof = False
check("S6.profiles", ok_prof)

# ---------- S7 doc joins (presence checks) ----------
for name, path, needle in PIN["presence"]:
    b = (Path(ROOT) / path).read_bytes()
    check(f"S7.{name}", needle.encode("utf-8") in b)

# ---------- summary ----------
lines = []
A = lines.append
P = PIN
B = P["bodies"]
CC = P["census"]
PROF = P["profiles"]
JB = P["join_base"]
DJ = P["doc_joins"]


def g(t):
    b = B[t]
    c = CC[t]
    pr = PROF[t]
    dj = DJ.get(t)
    hosts_of = sorted({w["host"] for w in c["windows"].values() if w["host"]})
    hw = ("宿主 " + "；".join(f"{h}({CC[w2]['e8'].count(s) if False else ''})" for h in hosts_of)) if hosts_of else ""
    dwtxt = {s: len(v) for s, v in c["dw"].items()} or "零"
    jt = "R624 extent live join 零漂移"
    line = (f"{t}＝[{t},0x{b['start'] + b['bytes']:x}) {b['bytes']}B/{b['insns']} {b['boundary']} sha {b['sha'][:12]}…＝{jt}"
            f"＝thiscall {pr['thiscall'] or '非标准头'}·term {pr['term']}·出站 callee {pr['n_calls']}·虚调 {pr['n_vt']}"
            f"＝E8 {len(c['e8'])}/E9 {len(c['e9'])}/dw {dwtxt}"
            f"＝域读 {(' '.join(pr['domains']) if pr['domains'] else '无')}")
    if dj:
        line += "＝" + dj
    return line


A("HOST40 G0 identity＝Game.dll sha256 " + P["dll_sha"][:16] + "…" + P["dll_sha"][-4:]
  + "＝battle 台账 R626＝R624 节沿留移交①兑现＝40 新宿主 own-body 逐句展开＋余力②兑现＝新登记出站 callee 11 枚 own-body 逐句＝零桥 capstone＋PE 直读 零新 REA job〔查库先行＝51 靶 extent 全 R624 PIN 既钉（probe_e0335_newhost9_ev.py hosts/out_callees 机读提取）＝own-body SEQ 机读层全库零在档空洞成立（多档命中宿主逐个核上下文＝引用级/段级既档 12 件＝join 面不重证·SEQ 层本刀）＝出站 callee 去重 254 枚 docs grep 归容＝72 枚零命中新面 extent 本刀新钉登记不展开〕")

A("")
A("== S1 主面① 40 宿主 own-body 逐句（机械画像·extent R624 live join 零漂移） ==")
for t in T:
    A("·" + g(t))
A("宿主组统计＝纯 slot 表驱动形（E8=0/E9=0/dw=1）恰 "
  + str(sum(1 for t in T if not CC[t]["e8"] and not CC[t]["e9"] and len(CC[t]["dw"]) == 1))
  + " 件＝E8 直调形宿主 "
  + str(sum(1 for t in T if CC[t]["e8"]))
  + " 件＝dw 多站 vtable 挂载 0x6f52f3e0（.rdata 恰 14 站＝多 vtable 表成员）机读如实")

A("")
A("== S2 主面② 余力② 11 枚新登记 callee own-body 逐句 ==")
for t in C11:
    A("·" + g(t))
A("出站 callee caller 谱补全＝0x6f045e90 E8 恰 6／0x6f0461f0 E8 恰 10／0x6f046470 E8 恰 16／0x6f34f1a0 E8 恰 1＝0x6f358ca3（R624 ② 体专属）／0x6f3fb230 E8 恰 4／0x6f404910 E8 恰 4／0x6f40c050 E8 恰 1＝0x6f40c037（R624 ⑦ 体专属）／0x6f66b260 E8 恰 8／0x6f65aa20 E8 恰 11／0x6f405800/0x6f405770 各 E8 恰 1＋E9 恰 1（尾跳靶双向）")

A("")
A("== S3 主面③ census 三通道＋站窗 ==")
n_w = sum(len(CC[t]["windows"]) for t in ALLT)
A("51 靶 caller census 全量机读＝站窗合计 " + str(n_w) + " 站（宿主线性 SEQ 前驱·after 12B 窗）＝宿主解析沿用最外覆盖 PROLOGUE walk＋known/R624 体包含优先＋cc-pad 回退＝纯 slot 表驱动（E8/E9 全零＋dw=1）宿主 "
  + str(sum(1 for t in ALLT if not CC[t]["e8"] and not CC[t]["e9"] and len(CC[t]["dw"]) == 1))
  + " 件＝其进入通道为 vtable slot（宿主 vtable 全表归属＝R622③ 同域承原样不展开）＝E9 形三件 {0x6f46e0b0/0x6f62e960/0x6f6bb9e0/0x6f405800/0x6f405770} 机读如实")

A("")
A("== S4 主面④ 出站 callee 归容（254 枚去重·docs 全库 grep 机读） ==")
zc = sorted((k for k, p in P["out2"].items() if p["docs_zero"]), key=lambda x: int(x, 16))
A("docs 零命中新登记面恰 " + str(len(zc)) + " 枚（extent 本刀新钉·head8/term 机读）＝登记不展开（own-body 逐句＝域窗沿留）＝"
  + "；".join(f"{k} {p['bytes']}B/{p['insns']} {p['boundary']}" for k, p in
             sorted(P["out2"].items(), key=lambda x: int(x[0], 16)) if p["docs_zero"]))
A("既档/R624 已钉 join 面＝7 枚 R624 extent live join（"
  + "；".join(k for k, p in sorted(P["out2"].items(), key=lambda x: int(x[0], 16)) if p["r624_join"])
  + "）＋docs 命中 callee（0x6f038ae0/0x6f668890/0x6f037350/0x6f02fbf0/0x6f667470/0x6f3e9fa0/0x6f34f3a0/0x6f3e4860/0x6f1c3330/0x6f6f 系 getter 等）引用即闭零重证")

A("")
A("== S5 既档 join（骨架引用零重证·12 件多档命中宿主逐个核上下文） ==")
for k in sorted(DJ, key=lambda x: int(x, 16)):
    A(f"{k}＝{DJ[k]}")
A("段级/raw 级既档 vs SEQ 机读层裁定＝e0256 §8.2（0x6f3f0360 五类落点）／e0308（0x6f3e4a20 复活执行体）／e0340（0x6f62e960 morph 伪码 7116B 在库）／e0250 增补二十七（0x6f65aa20 可见性联动）＝段级/伪码既档命中·SEQ 机读层空洞成立本刀补齐（STARTORCH-EV 同谱先例）＝其余 8 件引用级（清单/call 行/槽值行）＝零 own-body SEQ 在档全库核（python os.walk 逐文件字节检索·Git Bash grep 假阴坑规避·AUDIO-NEIGHBAND3 同谱）")

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("51 体身份汇总（机读形）＝索引取取器 caller 宿主族 22 件（0x6f3d-e/0x6f40-41/0x6f89 域＝[ecx+0x2b4] 表消费域）／0x6f408580-0x6f6bb960 系宿主（id 门族 0xd01b4/0xd01b5/缺省→notify 门 0xd019f/0xd01c4）／孪生清理对宿主 0x6f587750/0x6f588800／'lga+' 分发宿主 0x6f3dac10/0x6f3e4a20/0x6f3f0360（e0333 共享重算触发器域 caller 清单既档）等＝全部域偏移语义/id 业务名/vtable 类归属 UNPROVEN 不猜＝既档业务名 join 恰 1＝0x6f89ba40＝CAiPlayer::GetHeroBuildTime（e0330）")

A("")
A("== 沿留移交（R627 起·按需域窗） ==")
A("①新登记出站 callee 72 枚（本刀 extent 钉）own-body 逐句＝②纯 slot 表驱动宿主 "
  + str(sum(1 for t in ALLT if not CC[t]["e8"] and not CC[t]["e9"] and len(CC[t]["dw"]) == 1))
  + " 件的 vtable slot 归属全表＝R622③ 同域承原样＝③域词面（各体域偏移语义/id 业务名）＝域词窗沿留＝④R622③④⑤＋R623①–④＋R624③④承原样＝**R624 节沿留移交①「40 新宿主 own-body 逐句」就此闭合＋沿留②「新登记出站 callee 11 枚 own-body 逐句」就此闭合（落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_host40_ev.py（builder .local/host40-ev-r626/ 不入仓·PIN 自 Game.dll 机械读数注入＋R624 PIN join 基准机读提取）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"HOST40" not in _old:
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
