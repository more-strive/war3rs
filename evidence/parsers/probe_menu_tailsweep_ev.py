# -*- coding: utf-8 -*-
"""probe_menu_tailsweep_ev.py -- MENU-TAILSWEEP-EV (menu R439) zero-bridge byte pins.

Scope: menu ledger R438 residue-1 closure ("row-frame slot7 business name"):
  - The float-returning slot7 calls at 0x6f299d94/0x6f299ed9 in FUN_6f2998f0 load
    the EMBEDDED CLayoutFrame sub-table pointer ([row+0xb4], after `add esi,0xb4`
    at 0x6f299d4e/0x6f299e93), not the primary vftable: sub-table slot7 =
    GetHeight (base FUN_6f0bcdf0 = fld [ecx+0x60]*fmul [ecx+0x5c]; CTextFrame
    override FUN_6f0a9770). Errata candidate 14 vs R437 W3 four-station claim.
  - E-0059 residue-3 closure: primary slot6/7/8 entries (identical across
    CPlayerSlot 0x6f979b94 / CTextFrame 0x6f95b050 / CGlueMgr 0x6f97c3f8) are
    toggle-forwarders (arg==0 -> global-swap-in; ret 4) -> receiver-swap bodies
    FUN_6f09c9f0/cfd0/cee0 over globals 0x6fbb9d88/90/94 with neighbor slots
    {29/28, 37/36, 40/39}. Errata candidate 15 vs summary "thin forward" wording.
All pins are extracted from real file bytes (no hand assembly).
Usage:  python -I probe_menu_tailsweep_ev.py <Game.dll> --write|--check
"""
import hashlib
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def sections(data):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    out = []
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        out.append((base + va, vsize, raw, rsize))
    return base, out


def va2off(secs, va):
    for sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x not in any section" % va)


def build_pins(data, secs):
    """Extract real bytes at pinned stations."""
    def B(va, n):
        o = va2off(secs, va)
        return data[o:o + n]

    def DW(va):
        return struct.unpack_from("<I", B(va, 4))[0]

    pins = {}
    # S1 primary vtable slot6/7/8 entries, three classes, identical trio
    for name, vt in (("ps_primary", 0x6F979B94), ("tf_primary", 0x6F95B050), ("gm_primary", 0x6F97C3F8)):
        pins[name + "_slots678"] = B(vt + 0x18, 12)
    # S2 CPlayerSlot ctor dual-vtable write stations (FUN_6f288f00)
    pins["ps_ctor_vt_primary"] = B(0x6F288F14, 6)  # mov [esi],0x6f979b94
    pins["ps_ctor_vt_sub"] = B(0x6F288F1C, 10)  # mov [esi+0xb4],0x6f979c7c
    # S3 sub-table slot7 entries + 9-slot boundary (slot9 dword = string data)
    pins["ps_sub_slot7"] = B(0x6F979C98, 4)  # 0x6f0bcdf0 GetHeight base
    pins["tf_sub_slot7"] = B(0x6F95B180, 4)  # 0x6f0a9770 CTextFrame GetHeight override
    pins["ps_sub_slot9"] = B(0x6F979CA0, 4)  # 0x45464552 'REFE' string data
    # S4 GetHeight base body [0x6f0bcdf0,0x6f0bcdf7)
    pins["getheight_base"] = B(0x6F0BCDF0, 7)  # fld [ecx+0x60]; fmul [ecx+0x5c]; ret
    # S5 toggle-forwarder wrappers (full bodies, ret 4)
    pins["wrap6"] = B(0x6F09CA30, 30)
    pins["wrap7"] = B(0x6F09D000, 30)
    pins["wrap8"] = B(0x6F09CF10, 30)
    # S6 receiver-swap bodies (full)
    pins["body6"] = B(0x6F09C9F0, 51)  # global 0x6fbb9d88, slots 29/28, side-clear 0x6fbb9e18
    pins["body7"] = B(0x6F09CFD0, 48)  # global 0x6fbb9d90, slots 37/36 (tail jmp)
    pins["body8"] = B(0x6F09CEE0, 48)  # global 0x6fbb9d94, slots 40/39 (tail jmp)
    # S7 FUN_6f2998f0 station bytes (re-attribution chain)
    pins["row_arr_load"] = B(0x6F299AA4, 6)  # mov eax,[edi+0x170]
    pins["row_load"] = B(0x6F299AAA, 3)  # mov esi,[eax+ebx*4]
    pins["row_save"] = B(0x6F299AAD, 6)  # mov [ebp-0x114],esi
    pins["je_hide_arm"] = B(0x6F299AB3, 6)  # je 0x6f299db4 (hide arm entered with esi=row)
    pins["std_prim_read"] = B(0x6F299E75, 2)  # mov eax,[ecx] primary vftable
    pins["grp_restore"] = B(0x6F299D2B, 6)  # mov esi,[ebp-0x114]
    pins["grp_prim_read"] = B(0x6F299D3C, 2)  # mov eax,[esi] primary (show)
    pins["grp_add_esi_b4"] = B(0x6F299D4E, 6)  # add esi,0xb4
    pins["sub_geth_lea"] = B(0x6F299CF5, 6)  # lea ecx,[esi+0xb4]
    pins["sub_slot7_load"] = B(0x6F299CFB, 3)  # mov eax,[eax+0x1c]
    pins["grp_sub_read"] = B(0x6F299D8D, 2)  # mov eax,[esi] = [row+0xb4] SUB-TABLE
    pins["grp_this"] = B(0x6F299D8F, 2)  # mov ecx,esi
    pins["grp_slot7_load"] = B(0x6F299D91, 3)  # mov eax,[eax+0x1c]
    pins["grp_call"] = B(0x6F299D94, 2)  # call eax -> GetHeight
    pins["grp_fsubr"] = B(0x6F299D96, 6)  # fsubr [ebp-0x100]
    pins["hide_arm_read"] = B(0x6F299DB4, 2)  # mov eax,[esi] primary (hide)
    pins["hide_arm_disp"] = B(0x6F299DB8, 6)  # call [eax+0xd0] slot52
    pins["std_restore"] = B(0x6F299E85, 6)  # mov esi,[ebp-0x114]
    pins["std_add_esi_b4"] = B(0x6F299E93, 6)  # add esi,0xb4
    pins["std_sub_read"] = B(0x6F299ED2, 2)  # mov eax,[esi] = [row+0xb4] SUB-TABLE
    pins["std_slot7_load"] = B(0x6F299ED6, 3)  # mov eax,[eax+0x1c]
    pins["std_call"] = B(0x6F299ED9, 2)  # call eax -> GetHeight
    pins["std_fsubr"] = B(0x6F299EDB, 6)  # fsubr [ebp-0xfc]
    # S9 sub-table +0xd0 dword = string bytes (non-code) -> hide arm cannot use sub-table
    pins["ps_sub_plus_d0"] = B(0x6F979D4C, 4)  # 0x64616f6c 'load'
    return pins


def e8_census(data, secs):
    """E8 census over .text for the three bodies and three wrappers."""
    tva, tvsize, traw, trsize = secs[0]
    targets = {
        0x6F09C9F0: "body6",
        0x6F09CFD0: "body7",
        0x6F09CEE0: "body8",
        0x6F09CA30: "wrap6",
        0x6F09D000: "wrap7",
        0x6F09CF10: "wrap8",
    }
    hits = {v: [] for v in targets.values()}
    n = min(tvsize, trsize)
    for i in range(n - 5):
        if data[traw + i] == 0xE8:
            rel = struct.unpack_from("<i", data, traw + i + 1)[0]
            tgt = tva + i + 5 + rel
            if tgt in targets:
                hits[targets[tgt]].append(tva + i)
    return hits


def norm(hexs):
    return hexs.replace(" ", "").lower()


def main():
    path = sys.argv[1]
    mode = sys.argv[2] if len(sys.argv) > 2 else "--check"
    data = open(path, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    assert sha == GAME_SHA256, "Game.dll sha256 mismatch: %s" % sha
    base, secs = sections(data)
    pins = build_pins(data, secs)

    EXPECT = {
        "ps_primary_slots678": "30ca096f00d0096f10cf096f",
        "tf_primary_slots678": "30ca096f00d0096f10cf096f",
        "gm_primary_slots678": "30ca096f00d0096f10cf096f",
        "ps_ctor_vt_primary": "c706949b976f",
        "ps_ctor_vt_sub": "c786b40000007c9c976f",
        "ps_sub_slot7": "f0cd0b6f",
        "tf_sub_slot7": "70970a6f",
        "ps_sub_slot9": "52454645",
        "getheight_base": "d94160d8495cc3",
        "wrap6": "558bec837d0800750ea1889dbb6f33d23bc10f44c28bc8e8a4ffffff5dc2",
        "wrap7": "558bec837d0800750ea1909dbb6f33d23bc10f44c28bc8e8b4ffffff5dc2",
        "wrap8": "558bec837d0800750ea1949dbb6f33d23bc10f44c28bc8e8b4ffffff5dc2",
        "body6": "568bf18b0d889dbb6f3bce742485c974058b01ff50748935889dbb6f85f674078b068bceff5070c705189ebb6f000000005ec3",
        "body7": "568bf18b0d909dbb6f3bf1742185c974088b01ff90940000008935909dbb6f85f6740b8b068bce5effa0900000005ec3",
        "body8": "568bf18b0d949dbb6f3bf1742185c974088b01ff90a00000008935949dbb6f85f6740b8b068bce5effa09c0000005ec3",
        "row_arr_load": "8b8770010000",
        "row_load": "8b3498",
        "row_save": "89b5ecfeffff",
        "je_hide_arm": "0f84fb020000",
        "std_prim_read": "8b01",
        "grp_restore": "8bb5ecfeffff",
        "grp_prim_read": "8b06",
        "grp_add_esi_b4": "81c6b4000000",
        "sub_geth_lea": "8d8eb4000000",
        "sub_slot7_load": "8b401c",
        "grp_sub_read": "8b06",
        "grp_this": "8bce",
        "grp_slot7_load": "8b401c",
        "grp_call": "ffd0",
        "grp_fsubr": "d8ad00ffffff",
        "hide_arm_read": "8b06",
        "hide_arm_disp": "ff90d0000000",
        "std_restore": "8bb5ecfeffff",
        "std_add_esi_b4": "81c6b4000000",
        "std_sub_read": "8b06",
        "std_slot7_load": "8b401c",
        "std_call": "ffd0",
        "std_fsubr": "d8ad04ffffff",
        "ps_sub_plus_d0": "6c6f6164",
    }

    passed = 0
    failed = []

    def check(name, expect_hex):
        nonlocal passed
        got = norm(pins[name].hex())
        want = norm(expect_hex)
        if got == want:
            passed += 1
        else:
            failed.append((name, want, got))

    for k, v in EXPECT.items():
        check(k, v)

    # S8 E8 census: bodies each exactly 1 site (inside their wrapper); wrappers 0 direct sites
    hits = e8_census(data, secs)
    census_expect = {
        "body6": [0x6F09CA47],
        "body7": [0x6F09D017],
        "body8": [0x6F09CF27],
        "wrap6": [],
        "wrap7": [],
        "wrap8": [],
    }
    for k, want in census_expect.items():
        if hits[k] == want:
            passed += 1
        else:
            failed.append(("e8_" + k, [hex(x) for x in want], [hex(x) for x in hits[k]]))

    total = len(EXPECT) + len(census_expect)
    summary_lines = [
        "menu-tailsweep-ev probe summary",
        "game_sha256=%s" % sha,
        "asserts=%d/%d PASS" % (passed, total),
    ]
    if failed:
        for name, want, got in failed:
            summary_lines.append("FAIL %s want=%s got=%s" % (name, want, got))
    summary_lines.append("fact=Y1 float slot7 = [row+0xb4] embedded CLayoutFrame sub-table slot7 = GetHeight")
    summary_lines.append("fact=Y2 primary slot6/7/8 = toggle-forwarders -> receiver-swap bodies (globals 0x6fbb9d88/90/94)")
    summary_lines.append("fact=Y3 hide arm (je 0x6f299ab3 -> 0x6f299db4) entered with esi=row: primary slot52 stands")
    text = "\n".join(summary_lines) + "\n"

    if mode == "--write":
        out = "evidence/summaries/menu-tailsweep-ev.txt"
        with open(out, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(text, end="")
        sys.exit(0 if not failed else 1)
    else:
        prev = open("evidence/summaries/menu-tailsweep-ev.txt", "r", encoding="utf-8").read()
        same = prev == text
        print(text, end="")
        print("check_summary_match=%s" % same)
        sys.exit(0 if (not failed and same) else 1)


if __name__ == "__main__":
    main()
