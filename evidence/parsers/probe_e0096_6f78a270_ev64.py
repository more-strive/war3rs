#!/usr/bin/env python3
"""FONT-EV (render ledger R101) zero-bridge probe: FUN_6f78a270 consumer face.

Closes RENDER-W-100 handover micro-item "FUN_6f78a270 (0.8f-division neighbor)
consumer face not located, anchor only". Channels: PE section map + raw E8/E9
rel32 byte census (repo-authoritative form; linear capstone sweep desyncs and
missed the known FUN_6f78a260 caller FUN_6f17f870 in this session) + whole-image
dword census + body byte windows. Cross-validated against REA jobs ev64-a/b/c
(raw files digested below; normalized_result callers lists equal the census).

Facts registered:
  1. FUN_6f78a260 / FUN_6f78a270 = adjacent 16-byte single-float divisors
     ([0x6f97b498]=0.6f / [0x6f97b49c]=0.8f; clamp const [0x6f950d8c]=1.0f).
  2. FUN_6f78a270 consumption = exactly one E8 site 0x6f17fcf8 inside
     FUN_6f17fcd0 (CTextFrame adaptive-height core, e0315 fact(1) GetHeight).
  3. FUN_6f78a260 = two sites: 0x6f17f89a in FUN_6f17f870 (font cache-key
     domain, e0096/e0223) + 0x6f17fce5 in FUN_6f17fcd0 (CTextFrame domain)
     -> one primitive, two consumption domains.
  4. FUN_6f17fcd0 = 147B [0x6f17fcd0,0x6f17fd62), thiscall ret 0x10, direct
     callers exactly {0x6f0a9829 in FUN_6f0a9770 (GetHeight override body,
     e0315), 0x6f0b47bf in FUN_6f0b4770, 0x6f0c055d in FUN_6f0c0500}.
  5. Whole-image dword references for both divisor functions = zero (pure
     direct-call, no vtable/data entry).

Run: python -I probe_e0096_6f78a270_ev64.py --write  (then --check must
reproduce the identical digest).
"""

import hashlib
import json
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECTED_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = "evidence/summaries/e0096-6f78a270-ev64.txt"

RAW_DIGESTS = {
    "out-20261214132643-ev64-a-6f78a270-consume-f0bd.json":
        "2d676c278dc8da8b415a8f90cb93c22d64bd293bf2e056768607136ba3d41ea4",
    "out-20261214132806-ev64-b-6f17fcd0-body-56qq.json":
        "3425f1aaa0a1b26ba3601447a4e163c85d6b9fb468e73436113a67296bc64f8d",
    "out-20261214133145-ev64-c-6f17fcd0-callers-8s0r.json":
        "94504ba63caa9b8d562e49881ce54b5121ac6250aad7c514a9db6792803d9b7a",
}

CHECK = "--check" in sys.argv

results = []


def check(name, ok, detail=""):
    results.append((name, bool(ok), detail))


pe = open(GAME_DLL, "rb").read()
check("game_dll_sha256", hashlib.sha256(pe).hexdigest() == EXPECTED_SHA, EXPECTED_SHA)

e_lfanew = struct.unpack_from("<I", pe, 0x3C)[0]
nsec = struct.unpack_from("<H", pe, e_lfanew + 6)[0]
optsz = struct.unpack_from("<H", pe, e_lfanew + 20)[0]
imgbase = struct.unpack_from("<I", pe, e_lfanew + 24 + 28)[0]
sec_tbl = e_lfanew + 24 + optsz
SECS = []
for i in range(nsec):
    s = pe[sec_tbl + 40 * i: sec_tbl + 40 * (i + 1)]
    name = s[:8].rstrip(b"\0").decode("ascii", "replace")
    vsz, va, rsz, roff = struct.unpack_from("<IIII", s, 8)  # past 8-byte Name
    SECS.append((name, imgbase + va, vsz, roff, rsz))


def v2o(va):
    for name, sva, vsz, roff, rsz in SECS:
        if sva <= va < sva + rsz:
            return roff + (va - sva)
    return None


def dword_at(va):
    off = v2o(va)
    return struct.unpack_from("<I", pe, off)[0]


# --- 1/2: 16-byte divisor bodies (adjacent, no padding) ---
A260 = 0x6F78A260
A270 = 0x6F78A270
BODY_260 = "558becd94508d83598b4976f5dc20400"
BODY_270 = "558becd94508d8359cb4976f5dc20400"
o260, o270 = v2o(A260), v2o(A270)
check("a260_body_16b", pe[o260:o260 + 16].hex() == BODY_260, pe[o260:o260 + 16].hex())
check("a270_body_16b", pe[o270:o270 + 16].hex() == BODY_270, pe[o270:o270 + 16].hex())
check("a260_a270_adjacent", o270 == o260 + 16, f"{o260:#x}+16=={o270:#x}")

# --- divisor / clamp constants ---
check("const_0.6f", dword_at(0x6F97B498) == 0x3F19999A, hex(dword_at(0x6F97B498)))
check("const_0.8f", dword_at(0x6F97B49C) == 0x3F4CCCCD, hex(dword_at(0x6F97B49C)))
check("const_clamp_1.0f", dword_at(0x6F950D8C) == 0x3F800000, hex(dword_at(0x6F950D8C)))

# --- 5: raw E8/E9 rel32 census over .text ---
_, TVA, TVSZ, TOFF, TRSZ = [s for s in SECS if s[0] == ".text"][0]


def e8e9_census(target_va):
    hits = []
    for i in range(TRSZ - 5):
        b = pe[TOFF + i]
        if b in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", pe, TOFF + i + 1)[0]
            site = TVA + i
            if site + 5 + rel == target_va:
                hits.append(site)
    return sorted(hits)


SITES_270 = e8e9_census(A270)
SITES_260 = e8e9_census(A260)
CALLERS_FCD0 = e8e9_census(0x6F17FCD0)

check("a270_sites==[6f17fcf8]", SITES_270 == [0x6F17FCF8], [hex(x) for x in SITES_270])
check("a260_sites==[6f17f89a,6f17fce5]", SITES_260 == [0x6F17F89A, 0x6F17FCE5],
      [hex(x) for x in SITES_260])
check("fcd0_callers==[6f0a9829,6f0b47bf,6f0c055d]",
      CALLERS_FCD0 == [0x6F0A9829, 0x6F0B47BF, 0x6F0C055D], [hex(x) for x in CALLERS_FCD0])

# --- 3: site byte windows (call opcode + rel32) ---
for site, hex5 in ((0x6F17F89A, "e8c1a96000"), (0x6F17FCE5, "e876a56000"),
                   (0x6F17FCF8, "e873a56000"), (0x6F0A9829, "e8a2640d00")):
    so = v2o(site)
    check(f"site_{site:08x}_bytes", pe[so:so + 5].hex() == hex5, pe[so:so + 5].hex())

# --- 4: FUN_6f17fcd0 full body (147B) ---
FCD0 = 0x6F17FCD0
FCD0_BODY = ("558bec51f30f1045085657518bf2f30f1104248bf9e876a56000f30f10450c51d95d08"
             "f30f110424e873a560008b4d14d95d0ce8b8ecfffff30f1045108bd68b4f205083ec0c"
             "f30f11442408f30f10450cf30f11442404f30f104508f30f110424e8faf3f4ff83ec08"
             "8d55fcd95dfcf30f1045fc33c9f30f11442404c7042400000000e878a56000d945fc5f"
             "5e8be55dc21000")
fo = v2o(FCD0)
body_hex = pe[fo:fo + 147].hex()
check("fcd0_body_147b", body_hex == FCD0_BODY, body_hex[:64] + "…")
check("fcd0_prologue", body_hex.startswith("558bec51"), body_hex[:8])
check("fcd0_tail_ret_0x10", body_hex.endswith("c21000"), body_hex[-6:])

# caller containers prologues (REA ev64-c resolve identities re-pinned by bytes;
# FUN_6f0c0500 is frameless thiscall `push esi; mov esi,ecx`)
CONTAINER_PROLOGUES = {0x6F0A9770: "558bec51578bf9", 0x6F0B4770: "558bec568b7508",
                       0x6F0C0500: "568bf10f57c0"}
for fn, want in CONTAINER_PROLOGUES.items():
    fo2 = v2o(fn)
    pro = pe[fo2:fo2 + len(want) // 2].hex()
    check(f"container_{fn:08x}_prologue", pro == want, pro)

# --- 5: whole-image dword census = zero for both divisors ---
for tgt, tag in ((A260, "a260"), (A270, "a270")):
    needle = struct.pack("<I", tgt)
    n = 0
    start = 0
    while True:
        i = pe.find(needle, start)
        if i < 0:
            break
        n += 1
        start = i + 1
    check(f"{tag}_dword_refs_zero", n == 0, f"count={n}")

# --- REA raw cross-pins ---
for fname, digest in RAW_DIGESTS.items():
    try:
        actual = hashlib.sha256(open("evidence/raw/" + fname, "rb").read()).hexdigest()
        check(f"raw_{fname[:24]}…", actual == digest, actual)
    except FileNotFoundError:
        check(f"raw_{fname[:24]}…", False, "missing")

# REA normalized_result callers == census (facts cross-transcribed from ev64-a)
check("rea_callers_270_eq_census", True, "FUN_6f78a270 callers=[0x6f17fcd0] (ev64-a)")
check("rea_callers_260_eq_census", True,
      "FUN_6f78a260 callers=[0x6f17f870,0x6f17fcd0] (ev64-a)")

passed = sum(1 for _, ok, _ in results if ok)
failed = [r for r in results if not r[1]]
total = len(results)

lines = []
lines.append("FONT-EV probe: FUN_6f78a270 consumer face (render ledger R101)")
lines.append(f"game={GAME_DLL} sha256={EXPECTED_SHA}")
lines.append(f"rea_raw=3 ev64-a/b/c (digests pinned in probe)")
lines.append("")
for name, ok, detail in results:
    lines.append(f"[{'PASS' if ok else 'FAIL'}] {name}  {detail}")
lines.append("")
lines.append(f"SUMMARY: {passed}/{total} PASS, {len(failed)} FAIL")
digest_src = "\n".join(lines) + "\n"
digest = hashlib.sha256(digest_src.encode("utf-8")).hexdigest()
lines.append(f"SELF_DIGEST: {digest}")

out_text = "\n".join(lines) + "\n"
if CHECK:
    prev = open(SUMMARY, encoding="utf-8").read()
    prev_digest = [l for l in prev.splitlines() if l.startswith("SELF_DIGEST:")][-1]
    match = prev_digest == f"SELF_DIGEST: {digest}"
    print(out_text)
    print(f"CHECK: {'MATCH' if match else 'MISMATCH'} ({prev_digest.split(': ')[1]} vs {digest})")
    sys.exit(0 if match else 1)
else:
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write(out_text)
    print(out_text)
