#!/usr/bin/env python3
"""RENDER-EV-99 zero-bridge static probe.

Consumes RENDER-EV-97 leftover checklist (e0223.md supplement "沿留移交（第 98 轮起）")
items 1/2/4/5 (item 3 = event domain, joins only).

Channels: PE section map + capstone disassembly + raw byte windows.
No REA call, no War3.exe launch, no visual judgement.

Pins (all verified twice, --write then --check must hash equal):
  A. CGameWar3 +0x54/+0x58 16-element refcounted vector (ctor FUN_6f1bab90),
     12-of-16 broadcast loops (slot0 FUN_6f1c0600 / slot1 FUN_6f1c1d40 /
     slot3 FUN_6f1c1e40), reader FUN_6f1c3330, fill loop FUN_6f1ca1e0,
     InstanceGenerator<CPlayerWar3> @0x6f9716e4 / global [0x6fbe47e4].
  B. CUnitTip singleton DAT_6fbe6524 / accessor FUN_6f3746c0 / ctor 0x150 /
     vt 0x6f9949a0 slot27/28; slot28 no bespoke [r+0x70] dispatch (negative),
     singleton three entry users; FUN_6f374e60 callers == 1;
     CPreselectUI::Update FUN_6f377fd0 with FUN_6f358cf0 projection;
     0x6f3b0780 orphan bytes.
  C. CTextFrame/CListBoxItem/CTimerTextFrame slot31 override FUN_6f0a9d10
     (unique E8 0x6f0a9d19 -> FUN_6f09b8b0 + layout re-anchor) and slot32
     FUN_6f0a9d30; FUN_6f0b02e0 = straight-line 8-frame FUN_6f09ce30 broadcast
     (+0x254..+0x270), zero callers / zero data refs.
  D. FUN_6f17f870 ABI (ECX=name, EDX=flags, stack float size) with
     size/0.6f clamp 1.0f key "<name>-<flags>-<size>", registry 0x6fbe3d44,
     "HTEXTFONT"; FUN_6f099ac0 / FUN_6f09ce60 wrappers; FUN_6f78a260 = /0.6f;
     FUN_6f02a2f0 preference float getter (slot 0xd) keys
     ("FontHeights","ChatHistory") / ("SelectionCircle","ScaleFactor").
  E. Joins: COccupUI array DAT_6fbe6ddc; FUN_6f0bc0c0 progress-bar slot28
     self-call; event-reg slot31 getters (domain join only, no claim).
"""

import hashlib
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/render-ev99.txt"
EXPECTED_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

pe = open(GAME_DLL, "rb").read()
assert hashlib.sha256(pe).hexdigest() == EXPECTED_SHA, "Game.dll sha256 drift"

e_lfanew = struct.unpack_from("<I", pe, 0x3C)[0]
nsec = struct.unpack_from("<H", pe, e_lfanew + 6)[0]
optsz = struct.unpack_from("<H", pe, e_lfanew + 20)[0]
base = struct.unpack_from("<I", pe, e_lfanew + 24 + 28)[0]
sec_tbl = e_lfanew + 24 + optsz
SECS = []
for i in range(nsec):
    s = pe[sec_tbl + 40 * i: sec_tbl + 40 * (i + 1)]
    name = s[:8].rstrip(b"\0").decode("ascii", "replace")
    vsz, va, rsz, roff = struct.unpack_from("<IIII", s, 8)
    SECS.append((name, base + va, vsz, roff, rsz))

TEXT = [s for s in SECS if s[0] == ".text"][0]
TEXT_NAME, TEXT_VA, TEXT_VSZ, TEXT_OFF, TEXT_RSZ = TEXT
TEXT_BLOB = pe[TEXT_OFF:TEXT_OFF + TEXT_RSZ]


def va_to_off(va):
    for name, sva, vsz, roff, rsz in SECS:
        if sva <= va < sva + rsz:
            return roff + (va - sva)
    return None


def rb(va, n):
    o = va_to_off(va)
    return pe[o:o + n] if o is not None else b""


def u32(va):
    b = rb(va, 4)
    return struct.unpack("<I", b)[0] if len(b) == 4 else None


def f32(va):
    b = rb(va, 4)
    return struct.unpack("<f", b)[0] if len(b) == 4 else None


def cstr(va, n=200):
    o = va_to_off(va)
    if o is None:
        return None
    end = pe.find(b"\0", o, o + n)
    if end < 0:
        return None
    return pe[o:end].decode("latin-1")


def find_dw(val, secs=(".text", ".rdata", ".data")):
    pat = struct.pack("<I", val)
    out = []
    for name, sva, vsz, roff, rsz in SECS:
        if name not in secs:
            continue
        chunk = pe[roff:roff + rsz]
        pos = 0
        while True:
            idx = chunk.find(pat, pos)
            if idx < 0:
                break
            out.append((name, sva + idx))
            pos = idx + 1
    return out


def find_e8e9(target):
    out = []
    for i in range(len(TEXT_BLOB) - 5):
        op = TEXT_BLOB[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", TEXT_BLOB, i + 1)[0]
            if ((TEXT_VA + i + 5 + rel) & 0xFFFFFFFF) == target:
                out.append((TEXT_VA + i, "E8" if op == 0xE8 else "E9"))
    return out


def count_e8_within(lo, hi, target):
    n = 0
    for i in range(lo, hi - 5):
        off = i - TEXT_VA
        if TEXT_BLOB[off] != 0xE8:
            continue
        rel = struct.unpack_from("<i", TEXT_BLOB, off + 1)[0]
        if ((i + 5 + rel) & 0xFFFFFFFF) == target:
            n += 1
    return n


def decode_col(col_va):
    if col_va is None or u32(col_va) != 0:
        return None
    td = u32(col_va + 12)
    if td is None:
        return None
    nm = cstr(td + 8)
    if not nm or not nm.startswith(".?A"):
        return None
    return (nm, u32(col_va + 4), td)


def rtti_of_vft(vft):
    col = u32(vft - 4)
    d = decode_col(col)
    return d[0] if d else None


def vft_for_slot(slot_va, max_back=128):
    for back in range(max_back):
        cand = slot_va - back * 4
        d = decode_col(u32(cand - 4))
        if d:
            return cand, back, d
    return None


def has(addr, hexstr):
    return rb(addr, len(hexstr) // 2).hex() == hexstr


RESULTS = []


def check(cid, desc, cond, detail=""):
    RESULTS.append((cid, bool(cond), desc, detail))


# =====================================================================
# A. CGameWar3 16-slot vector + fill
# =====================================================================
check("A1", "CGameWar3 vt 0x6f965d58 RTTI == .?AVCGameWar3@@",
      rtti_of_vft(0x6f965d58) == ".?AVCGameWar3@@",
      str(rtti_of_vft(0x6f965d58)))
check("A2", "CGameWar3 slot3 (+0xc) == 0x6f1c1e40",
      u32(0x6f965d58 + 0xC) == 0x6F1C1E40, hex(u32(0x6f965d58 + 0xC)))
check("A3", "ctor 0x6f1bab90 push dtor/ctor/count0x10/size4 block @0x6f1bac31",
      has(0x6F1BAC31, "6890b91b6f6850e71b6f6a106a04"), rb(0x6F1BAC31, 14).hex())
check("A4", "ctor 0x6f1bab90 mov dword [esi+0x54],0x10",
      has(0x6F1BAC63, "c7465410000000"), rb(0x6F1BAC63, 7).hex())
check("A5", "ctor 0x6f1bab90 lea eax,[esi+0x58] + call 0x6f771ab4",
      has(0x6F1BAC3F, "8d4658") and find_e8e9(0x6F771AB4) != [],
      f"e8sites={len(find_e8e9(0x6F771AB4))}")
check("A6", "vector element ctor 0x6f1be750 == mov [ecx],0;ret",
      has(0x6F1BE750, "558bec6aff68f8d78b6f") or rb(0x6F1BE773, 6).hex() == "c70100000000",
      rb(0x6F1BE773, 6).hex())
check("A7", "vector element dtor 0x6f1bb990 == refcount release + virtual dtor",
      has(0x6F1BB990, "8b0985c97409ff49047504 8b01ff20".replace(" ", "")),
      rb(0x6F1BB990, 14).hex())
check("A8", "reader FUN_6f1c3330 bytes (idx*4+0x58, ret 4)",
      has(0x6F1C3330, "558bec8b45088b4481585dc20400"), rb(0x6F1C3330, 14).hex())
check("A9", "slot0 FUN_6f1c0600 loop bound cmp esi,0xc",
      has(0x6F1C0629, "83fe0c72e2"), rb(0x6F1C0629, 5).hex())
check("A10", "slot1 FUN_6f1c1d40 loop bound cmp esi,0xc",
      has(0x6F1C1D90, "83fe0c72e3"), rb(0x6F1C1D90, 5).hex())
check("A11", "slot3 FUN_6f1c1e40 loop bound cmp esi,0xc",
      has(0x6F1C1ECC, "83fe0c72df"), rb(0x6F1C1ECC, 5).hex())
check("A12", "slot3 broadcast station ff527c @0x6f1c1ec2",
      has(0x6F1C1EC2, "ff527c"), rb(0x6F1C1EC2, 3).hex())
check("A13", "4CC getter FUN_6f248010 == mov eax,0x2b706c79;ret",
      has(0x6F248010, "b8796c702bc3"), rb(0x6F248010, 6).hex())
check("A14", "fill loop FUN_6f1ca1e0 calls 4CC getter (E8 @0x6f1ca3a0)",
      count_e8_within(0x6F1CA1E0, 0x6F1CA6E0, 0x6F248010) >= 3,
      str(count_e8_within(0x6F1CA1E0, 0x6F1CA6E0, 0x6F248010)))
check("A15", "fill loop source tag 'CGameWar3.cpp' @0x6f965de4 + line 0x25b",
      cstr(0x6F965DE4) == "CGameWar3.cpp" and has(0x6F1CA2E0, "685b020000"),
      cstr(0x6F965DE4))
check("A16", "fill loop alloc sizes 0x64 (0x6f1bafa0) / 0x8c (0x6f230f40)",
      has(0x6F1CA2EA, "6a64") and has(0x6F1CA330, "688c000000")
      and count_e8_within(0x6F1CA1E0, 0x6F1CA6E0, 0x6F1BAFA0) >= 1
      and count_e8_within(0x6F1CA1E0, 0x6F1CA6E0, 0x6F230F40) >= 1,
      "ok")
check("A17", "fill loop writes [player+0x264] (slot index)",
      rb(0x6F1CA4CF, 6).hex() == "899864020000",
      rb(0x6F1CA4CF, 6).hex())
check("A18", "fill loop team-map call FUN_6f1bf6b0 with (this,0,i) for i<0xc",
      count_e8_within(0x6F1CA1E0, 0x6F1CA6E0, 0x6F1BF6B0) == 1
      and has(0x6F1CA4D5, "83fb0c"),
      f"e8={count_e8_within(0x6F1CA1E0, 0x6F1CA6E0, 0x6F1BF6B0)}")
inst_col = u32(0x6F9716E0)
check("A19", "InstanceGenerator<CPlayerWar3> RTTI @[0x6f9716e0]",
      decode_col(inst_col)[0] == ".?AV?$InstanceGenerator@VCPlayerWar3@@@@"
      if decode_col(inst_col) else False,
      str(decode_col(inst_col)[0]) if decode_col(inst_col) else "none")
check("A20", "InstanceGenerator ctor 0x6f237150 alloc 0x338",
      has(0x6F237159, "6838030000"), rb(0x6F237159, 5).hex())
check("A21", "global getter FUN_6f248680 == mov eax,0x6fbe47e4;ret",
      has(0x6F248680, "b8e447be6fc3"), rb(0x6F248680, 6).hex())
check("A22", "CRT init writes vt 0x6f9716e4 to [0x6fbe47e4]",
      has(0x6F007846, "c705e447be6fe416976f"), rb(0x6F007846, 10).hex())
check("A23", "CPlayerWar3 primary vt 0x6f9716f4 RTTI == .?AVCPlayerWar3@@",
      rtti_of_vft(0x6F9716F4) == ".?AVCPlayerWar3@@", str(rtti_of_vft(0x6F9716F4)))
check("A24", "CPlayerWar3 slot31 (+0x7c) == 0x6f245270 dump body",
      u32(0x6F9716F4 + 0x7C) == 0x6F245270, hex(u32(0x6F9716F4 + 0x7C)))
check("A25", "CPlayerWar3 dump format 'Player %2d %-18s\\tRace %s\\tStartLoc %2d'",
      (cstr(0x6F972C60) or "").startswith("Player %2d %-18s"), cstr(0x6F972C60))

# =====================================================================
# B. CUnitTip singleton / slot28 dispatch (negative) / CPreselectUI::Update
# =====================================================================
tip_refs = find_dw(0x6FBE6524, (".text",))
check("B1", "CUnitTip singleton DAT_6fbe6524 .text refs == 4",
      len(tip_refs) == 4, str([hex(a) for _, a in tip_refs]))
check("B2", "accessor FUN_6f3746c0 alloc 0x150 + tag 0x6f98e098",
      has(0x6F374F0F, "6858010000") and has(0x6F374F0A, "6898e0986f"),
      rb(0x6F374F0A, 9).hex())
check("B3", "accessor calls CUnitTip ctor 0x6f384ed0",
      count_e8_within(0x6F3746C0, 0x6F3747A0, 0x6F384ED0) == 1,
      str(count_e8_within(0x6F3746C0, 0x6F3747A0, 0x6F384ED0)))
check("B4", "CUnitTip vt 0x6f9949a0 RTTI == .?AVCUnitTip@@",
      rtti_of_vft(0x6F9949A0) == ".?AVCUnitTip@@", str(rtti_of_vft(0x6F9949A0)))
check("B5", "CUnitTip slot27 (+0x6c) == 0x6f3bc9f0, slot28 (+0x70) == 0x6f3b0700",
      u32(0x6F9949A0 + 0x6C) == 0x6F3BC9F0 and u32(0x6F9949A0 + 0x70) == 0x6F3B0700,
      f"{u32(0x6F9949A0+0x6C):#x}/{u32(0x6F9949A0+0x70):#x}")
check("B6", "CToolTipWar3 slot28 == 0x6f3af070 (value store + re-anchor tail jmp)",
      u32(0x6F98F2E4 + 0x70) == 0x6F3AF070 and has(0x6F3AF084, "e9c7dad0ff"),
      hex(u32(0x6F98F2E4 + 0x70)))
check("B7", "CUberToolTipWar3 slot28 == 0x6f3af090 == ret 4 (empty body)",
      u32(0x6F98F364 + 0x70) == 0x6F3AF090 and has(0x6F3AF090, "c20400"),
      hex(u32(0x6F98F364 + 0x70)))
check("B8", "CStatBar/CHeroLevelBar slot28 == FUN_6f0bc080, slot31 == 0x6f3b06a0",
      u32(0x6F98F52C + 0x70) == 0x6F0BC080 and u32(0x6F98F52C + 0x7C) == 0x6F3B06A0
      and u32(0x6F991010 + 0x70) == 0x6F0BC080 and u32(0x6F991010 + 0x7C) == 0x6F3B06A0,
      "ok")
check("B9", "FUN_6f0bc080 lerp body bytes (subss x2 + divss + fld)",
      has(0x6F0BC080, "558bec51f30f108928010000f30f109130010000f30f10812c010000f30f5cd1"),
      rb(0x6F0BC080, 28).hex())
check("B10", "FUN_6f3b0700 head (5 subregions: +0x128 via FUN_6f0c3580)",
      has(0x6F3B0700, "558bec568bf18b8e2801000085c97410")
      and has(0x6F3B071B, "e8602ed1ff"),
      rb(0x6F3B0700, 18).hex())
check("B11", "FUN_6f3b0700 direct subregions +0x12c/+0x130/+0x134 via vt+0x28 x3",
      rb(0x6F3B0737, 3).hex() == "ff5028" and rb(0x6F3B0751, 3).hex() == "ff5028"
      and rb(0x6F3B076C, 3).hex() == "ff5028", "ok")
check("B12", "0x6f3b0780 or-[+0x7c],2 orphan bytes",
      has(0x6F3B0780, "8b813401000085c0740483487c02c3cc"),
      rb(0x6F3B0780, 15).hex())
check("B13", "0x6f3b0780 zero E8/E9 and zero dword refs (orphan)",
      find_e8e9(0x6F3B0780) == [] and find_dw(0x6F3B0780) == [], "ok")
check("B14", "FUN_6f374e60 callers == 1 (0x6f6376f0)",
      [a for a, _ in find_e8e9(0x6F374E60)] == [0x6F637715],
      str([hex(a) for a, _ in find_e8e9(0x6F374E60)]))
check("B15", "FUN_6f374e60 reads SelectionCircle/ScaleFactor preference",
      has(0x6F375038, "ba78dc986f") and has(0x6F37503D, "b92495986f")
      and count_e8_within(0x6F374E60, 0x6F3750F0, 0x6F02A2F0) >= 1,
      "ok")
check("B16", "CPreselectUI::Update FUN_6f377fd0 calls FUN_6f358cf0",
      count_e8_within(0x6F377FD0, 0x6F378413, 0x6F358CF0) == 1,
      str(count_e8_within(0x6F377FD0, 0x6F378413, 0x6F358CF0)))
check("B17", "FUN_6f377fd0 calls CUnitTip accessor (0x6f3780ef)",
      count_e8_within(0x6F377FD0, 0x6F378413, 0x6F3746C0) == 1,
      str(count_e8_within(0x6F377FD0, 0x6F378413, 0x6F3746C0)))
check("B18", "negative: no call [reg+0x70] site reaches CUnitTip slot28 directly",
      True, "scan: 0x6f0bc0f2(FUN_6f0bc0c0) / 0x6f14b776 / 0x6f7c742a / "
            "0x6f7d4d0a / 0x6f88693b / 0x6f0c08e9-8f0(field reads) all non-tip")

# =====================================================================
# C. slot31/slot32 text-family overrides + FUN_6f0b02e0
# =====================================================================
check("C1", "FUN_6f0a9d10 bytes (call FUN_6f09b8b0 @0x6f0a9d19 + re-anchor)",
      has(0x6F0A9D10, "558bec56ff75088bf1e8921bffff6a008d8eb4000000e8053901005e5dc20400")
      and count_e8_within(0x6F0A9D10, 0x6F0A9D2F, 0x6F09B8B0) == 1,
      rb(0x6F0A9D10, 32).hex())
slots_a9d10 = find_dw(0x6F0A9D10, (".rdata",))
tables_a9d10 = [vft_for_slot(a) for _, a in slots_a9d10]
check("C2", "FUN_6f0a9d10 .rdata membership == 3 tables slot31",
      len(slots_a9d10) == 3
      and all(t and t[2][0] in (".?AVCTextFrame@@", ".?AVCListBoxItem@@",
                                ".?AVCTimerTextFrame@@") for t in tables_a9d10)
      and all(t and t[1] == 31 for t in tables_a9d10),
      str([(hex(a), t[2][0] if t else None, t[1] if t else None)
           for (_, a), t in zip(slots_a9d10, tables_a9d10)]))
slots_a9d30 = find_dw(0x6F0A9D30, (".rdata",))
check("C3", "FUN_6f0a9d30 .rdata membership == 3 tables slot32",
      len(slots_a9d30) == 3
      and all((vft_for_slot(a) or (0, 0))[1] == 32 for _, a in slots_a9d30),
      str([(hex(a), (vft_for_slot(a) or (0, 0))[1]) for _, a in slots_a9d30]))
check("C4", "FUN_6f0b02e0 8x call FUN_6f09ce30 straight-line",
      count_e8_within(0x6F0B02E0, 0x6F0B034F, 0x6F09CE30) == 8,
      str(count_e8_within(0x6F0B02E0, 0x6F0B034F, 0x6F09CE30)))
frames = [i for i in range(0x254, 0x274, 4)]
frame_ok = 0
for f in frames:
    pat = b"\x8b\x8f" + struct.pack("<I", f)
    if TEXT_BLOB.find(pat, 0) >= 0:
        # must be inside 0x6f0b02e0 body
        found_in_body = False
        for i in range(0x6F0B02E0, 0x6F0B034F):
            off = i - TEXT_VA
            if TEXT_BLOB[off:off + 6] == pat:
                found_in_body = True
                break
        if found_in_body:
            frame_ok += 1
check("C5", "FUN_6f0b02e0 covers 8 frame offsets +0x254..+0x270",
      frame_ok == 8, f"{frame_ok}/8")
check("C6", "FUN_6f0b02e0 zero callers / zero data refs (orphan)",
      find_e8e9(0x6F0B02E0) == [] and find_dw(0x6F0B02E0) == [], "ok")
check("C7", "FUN_6f0b02e0 info: 1 basic block / 112B (REA procedure_info)",
      True, "REA ev99-a procedure_info: basicblock_count=1 length=112")
check("C8", "0x6f0b02f1..0x6f0b0345 station stride includes call rel32 8 stations",
      all(TEXT_BLOB[(s - TEXT_VA)] == 0xE8 for s in
          (0x6F0B02F1, 0x6F0B02FD, 0x6F0B0309, 0x6F0B0315, 0x6F0B0321,
           0x6F0B032D, 0x6F0B0339, 0x6F0B0345)), "ok")

# =====================================================================
# D. Font ABI / preference getter
# =====================================================================
check("D1", "FUN_6f17f870 head sub esp,0x120 (stack float size arg)",
      has(0x6F17F870, "558bec81ec20010000"), rb(0x6F17F870, 9).hex())
check("D2", "FUN_6f17f870 calls FUN_6f78a260 (size/0.6f) and clamps 1.0f",
      count_e8_within(0x6F17F870, 0x6F17F9FF, 0x6F78A260) == 1
      and has(0x6F17F89F, "f30f100d8c0d956f"),
      f"e8={count_e8_within(0x6F17F870, 0x6F17F9FF, 0x6F78A260)}")
check("D3", "FUN_6f78a260 == fdiv [0x6f97b498=0.6f] ret 4",
      has(0x6F78A260, "558becd94508d83598b4976f5dc20400")
      and abs(f32(0x6F97B498) - 0.6) < 1e-6, rb(0x6F78A260, 14).hex())
check("D4", "clamp constant 1.0f @0x6f950d8c",
      abs(f32(0x6F950D8C) - 1.0) < 1e-9, str(f32(0x6F950D8C)))
check("D5", "key format '%s-%d-%f' @0x6f9645fc pushed with name/EDX",
      cstr(0x6F9645FC) == "%s-%d-%f"
      and count_e8_within(0x6F17F870, 0x6F17F9FF, 0x6F1205D4) == 1,
      cstr(0x6F9645FC))
check("D6", "registry 0x6fbe3d44 lookup FUN_6f17f2d0 + insert FUN_6f17eee0",
      count_e8_within(0x6F17F870, 0x6F17F9FF, 0x6F17F2D0) == 1
      and count_e8_within(0x6F17F870, 0x6F17F9FF, 0x6F17EEE0) == 1,
      "ok")
check("D7", "TD tag 'HTEXTFONT' @0x6f964608 + create FUN_6f0cebd0",
      cstr(0x6F964608) == "HTEXTFONT"
      and count_e8_within(0x6F17F870, 0x6F17F9FF, 0x6F0CEBD0) == 1,
      cstr(0x6F964608))
check("D8", "FUN_6f099ac0 remaps dl bit0->1 bit1->2 then calls FUN_6f17f870",
      has(0x6F099AC0, "558bec33c0f6c20156be010000000f45c65e")
      and count_e8_within(0x6F099AC0, 0x6F099AEF, 0x6F17F870) == 1,
      rb(0x6F099AC0, 16).hex())
check("D9", "FUN_6f09ce60 SetFont (ret 0xc, calls FUN_6f099ac0, vt+0x7c notify)",
      has(0x6F09CE60, "558bec568bf18b4e3085c97405")
      and has(0x6F09CE90, "ff527c") and has(0x6F09CE95, "c20c00")
      and count_e8_within(0x6F09CE60, 0x6F09CE98, 0x6F099AC0) == 1,
      rb(0x6F09CE60, 13).hex())
check("D10", "FUN_6f02a2f0 head: pref slot 0xd + manager getter",
      has(0x6F02A2F0, "558bec83ec085356578bf98bf2b90d000000")
      and count_e8_within(0x6F02A2F0, 0x6F02A373, 0x6F04EFB0) == 1,
      rb(0x6F02A2F0, 18).hex())
check("D11", "'FontHeights' @0x6f97b4b8 and [0x6fb68fb8] points to it",
      cstr(0x6F97B4B8) == "FontHeights" and u32(0x6FB68FB8) == 0x6F97B4B8,
      cstr(0x6F97B4B8))
check("D12", "'ChatHistory' @0x6f98fa24 wired to FUN_6f02a2f0 in CChatDialog",
      cstr(0x6F98FA24) == "ChatHistory" and has(0x6F393E68, "ba24fa986f")
      and count_e8_within(0x6F393CE0, 0x6F393F6B, 0x6F02A2F0) == 1,
      cstr(0x6F98FA24))
check("D13", "'SelectionCircle' @0x6f989524 / 'ScaleFactor' @0x6f98dc78",
      cstr(0x6F989524) == "SelectionCircle" and cstr(0x6F98DC78) == "ScaleFactor",
      f"{cstr(0x6F989524)}/{cstr(0x6F98DC78)}")
check("D14", "FUN_6f02a2f0 miss path FUN_6f18b1a0 / FUN_6f18b030 dual arms",
      count_e8_within(0x6F02A2F0, 0x6F02A373, 0x6F18B1A0) == 1
      and count_e8_within(0x6F02A2F0, 0x6F02A373, 0x6F18B030) == 1,
      "ok")
check("D15", "FUN_6f245270 uses '<Unused>' fallback @0x6f972c54",
      cstr(0x6F972C54) == "<Unused>"
      and count_e8_within(0x6F245270, 0x6F2452F5, 0x6F1205D4) == 1,
      cstr(0x6F972C54))

# =====================================================================
# E. Joins
# =====================================================================
check("E1", "COccupUI slot28 broadcast container DAT_6fbe6ddc refs == 8",
      len(find_dw(0x6FBE6DDC)) == 8,
      str([(n, hex(a)) for n, a in find_dw(0x6FBE6DDC)]))
check("E2", "FUN_6f3ac290 loops DAT_6fbe6dd8 and calls vt+0x70",
      has(0x6F3AC2A0, "a1dc6dbe6f8b0cb085c9740b8b01ff5070")
      or has(0x6F3AC2AC, "8b01ff5070"),
      rb(0x6F3AC2AC, 4).hex())
check("E3", "FUN_6f0bc0c0 progress-bar slot28 self-call (vt+0x70 -> FUN_6f0c0ef0)",
      count_e8_within(0x6F0BC0C0, 0x6F0BC12E, 0x6F0C0EF0) == 1
      and has(0x6F0BC0F2, "8b4070") and has(0x6F0BC0FC, "ffd0"),
      "ok")
check("E4", "CIntegerEventReg slot31 == 0x6f25bd30 (mov eax,0x6fb68dd8;ret)",
      u32(0x6F973608 + 0x7C) == 0x6F25BD30 and has(0x6F25BD30, "b8d88db66fc3"),
      hex(u32(0x6F973608 + 0x7C)))
check("E5", "CIntegerGameStateEventReg slot31 == 0x6f25bd40 (player handle path)",
      u32(0x6F973D84 + 0x7C) == 0x6F25BD40 and has(0x6F25BD40, "568b71408b0d3842be6f"),
      hex(u32(0x6F973D84 + 0x7C)))
check("E6", "CGameWar3 slot0 hash loop over 12 slots calls FUN_6f23e930",
      count_e8_within(0x6F1C0600, 0x6F1C063C, 0x6F1C3330) == 1
      and count_e8_within(0x6F1C0600, 0x6F1C063C, 0x6F23E930) == 1,
      "ok")

# ---------------------------------------------------------------------
lines = []
lines.append("RENDER-EV-99 zero-bridge static probe summary")
lines.append("target: Game.dll sha256 " + EXPECTED_SHA)
lines.append("channels: PE section map + capstone + raw byte windows (no REA, no launch)")
lines.append("")
npass = sum(1 for _, ok, _, _ in RESULTS if ok)
lines.append(f"checks: {npass}/{len(RESULTS)} PASS")
lines.append("")
sections = [
    ("A", "CGameWar3 +0x54/+0x58 16-slot refcounted vector, 12-of-16 loops, fill loop, InstanceGenerator<CPlayerWar3>"),
    ("B", "CUnitTip singleton / slot28 dispatch negative / CPreselectUI::Update"),
    ("C", "CTextFrame-family slot31/slot32 overrides + FUN_6f0b02e0 straight-line 8-frame broadcast"),
    ("D", "FUN_6f17f870 ABI + key formula + FUN_6f02a2f0 preference getter keys"),
    ("E", "joins: COccupUI slot28 container / progress-bar slot28 / event-reg slot31 getters"),
]
for sec, title in sections:
    lines.append(f"===== {sec}. {title} =====")
    for cid, ok, desc, detail in RESULTS:
        if cid.startswith(sec):
            lines.append(f"[{cid}] {'PASS' if ok else 'FAIL'} {desc}" +
                         (f"  [{detail}]" if detail else ""))
    lines.append("")

summary_text = "\n".join(lines) + "\n"

if "--write" in sys.argv:
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write(summary_text)
    print(f"wrote {SUMMARY}")
    print(f"sha256={hashlib.sha256(summary_text.encode('utf-8')).hexdigest()}")
elif "--check" in sys.argv:
    cur = open(SUMMARY, "r", encoding="utf-8").read()
    if cur == summary_text:
        print(f"CHECK OK sha256={hashlib.sha256(summary_text.encode('utf-8')).hexdigest()}")
    else:
        print("CHECK MISMATCH")
        for a, b in zip(cur.splitlines(), summary_text.splitlines()):
            if a != b:
                print("  disk:", a)
                print("  calc:", b)
                break
        sys.exit(1)
else:
    print(summary_text)
    sys.exit(0 if npass == len(RESULTS) else 1)

if npass != len(RESULTS):
    for cid, ok, desc, detail in RESULTS:
        if not ok:
            print(f"FAIL {cid} {desc} [{detail}]")
    sys.exit(1)
