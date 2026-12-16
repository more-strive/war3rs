# -*- coding: utf-8 -*-
"""probe_prefs_rowframe_ev.py -- PREFS-ROWFRAME-EV (menu R437) zero-bridge byte pins.

Scope: FUN_6f2998f0 (CTeamSetup row-frame visibility refresh) body re-decode:
  - R426 residue-3 resolution: CSaveGame vtable +0xd0/+0xd4/+0x1c question dissolves
    (the four `mov eax,[esi]` stations load the ROW FRAME vtable, not the data-core's);
  - errata candidate 13: R425 T3 "four stations = [data-core+0] read (esi=getter chain)"
    is a source-chain misread -- esi is rewritten at 0x6f299aaa from [CTeamSetup+0x170]
    row-frame array; std-branch re-loads data core from [ebp-0x110] at 0x6f299ee1.
All pins are extracted from real file bytes (no hand assembly).
Usage:  python -I probe_prefs_rowframe_ev.py <Game.dll> --write|--check
"""
import hashlib
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

FUN_ENTRY = 0x6F2998F0
FUN_END = 0x6F299F3D  # exclusive; tail `ret` at 0x6f299f3c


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

    pins = {}
    # S1 body boundary
    pins["body_entry_bytes"] = B(FUN_ENTRY, 3)  # expected prologue of FUN_6f2998f0
    pins["body_tail_ret"] = B(0x6F299F3C, 1)  # c3
    # S2 esi source chain (group branch)
    pins["gettersi"] = B(0x6F299981, 2)  # mov esi,eax
    pins["save_core_esi"] = B(0x6F299985, 6)  # mov [ebp-0x110],esi
    pins["row_arr_base"] = B(0x6F299AA4, 6)  # mov eax,[edi+0x170]
    pins["row_load"] = B(0x6F299AAA, 3)  # mov esi,[eax+ebx*4]
    pins["save_row_esi"] = B(0x6F299AAD, 6)  # mov [ebp-0x114],esi
    pins["reload_row_esi"] = B(0x6F299D2B, 6)  # mov esi,[ebp-0x114]
    # S3 group-branch four [esi] stations + three virtual-call forms
    pins["g1_read"] = B(0x6F299D3C, 2)  # mov eax,[esi]
    pins["g1_show"] = B(0x6F299D40, 6)  # call [eax+0xd4]  slot53 show (disp32)
    pins["g2_read"] = B(0x6F299DB4, 2)  # mov eax,[esi]
    pins["g2_hide"] = B(0x6F299DB8, 6)  # call [eax+0xd0]  slot52 hide (disp32)
    pins["g3_read"] = B(0x6F299D8D, 2)  # mov eax,[esi]
    pins["g3_slot7"] = B(0x6F299D91, 3)  # mov eax,[eax+0x1c]
    pins["g3_call"] = B(0x6F299D94, 2)  # call eax
    pins["g3_fsubr"] = B(0x6F299D96, 6)  # fsubr [ebp-0x100] (disp32)
    pins["g4_read"] = B(0x6F299ED2, 2)  # mov eax,[esi]
    pins["g4_slot7"] = B(0x6F299ED6, 3)  # mov eax,[eax+0x1c]
    pins["g4_call"] = B(0x6F299ED9, 2)  # call eax
    pins["g4_fsubr"] = B(0x6F299EDB, 6)  # fsubr [ebp-0xfc] (disp32)
    # S4 row-frame +0xb4 anchor sub-object chain
    pins["sub_read"] = B(0x6F299CEF, 6)  # mov eax,[esi+0xb4]
    pins["sub_lea"] = B(0x6F299CF5, 6)  # lea ecx,[esi+0xb4]
    pins["sub_slot7"] = B(0x6F299CFB, 3)  # mov eax,[eax+0x1c]
    pins["sub_call"] = B(0x6F299CFE, 2)  # call eax
    pins["adv_sub"] = B(0x6F299D4E, 6)  # add esi,0xb4
    pins["call_bd960"] = B(0x6F299D5C, 5)  # e8 rel32 -> 0x6f0bd960
    # S5 std-branch: core re-load + row-station (R420 O3 / R425 T3 unchanged face)
    pins["std_reload_core"] = B(0x6F299EE1, 6)  # mov esi,[ebp-0x110]
    pins["std_row_read"] = B(0x6F299E75, 2)  # mov eax,[ecx]
    pins["std_row_show"] = B(0x6F299E7F, 6)  # call [eax+0xd4] (disp32)
    # S6 data-core guard cluster (R420 O3 re-pin)
    pins["cnt_cmp"] = B(0x6F299A7F, 6)  # cmp ebx,[esi+0x3f0]
    pins["rec_base"] = B(0x6F299A87, 6)  # mov eax,[esi+0x3f4]
    pins["std_cnt_cmp"] = B(0x6F299E4F, 6)  # cmp ebx,[esi+0x3f0]
    pins["std_rec_base"] = B(0x6F299E57, 6)  # mov eax,[esi+0x3f4]
    return pins


# expected byte forms (asserted against extracted pins)
EXPECT = {
    "body_entry_bytes": "558bec",
    "body_tail_ret": "c3",
    "gettersi": "8bf0",
    "save_core_esi": "89b5f0feffff",
    "row_arr_base": "8b87 70010000",
    "row_load": "8b3498",
    "save_row_esi": "89b5ecfeffff",
    "reload_row_esi": "8bb5ecfeffff",
    "g1_read": "8b06",
    "g1_show": "ff90d4000000",
    "g2_read": "8b06",
    "g2_hide": "ff90d0000000",
    "g3_read": "8b06",
    "g3_slot7": "8b401c",
    "g3_call": "ffd0",
    "g3_fsubr": "d8ad00ffffff",
    "g4_read": "8b06",
    "g4_slot7": "8b401c",
    "g4_call": "ffd0",
    "g4_fsubr": "d8ad04ffffff",
    "sub_read": "8b86b4000000",
    "sub_lea": "8d8eb4000000",
    "sub_slot7": "8b401c",
    "sub_call": "ffd0",
    "adv_sub": "81c6b4000000",
    "call_bd960": "e8ff3be2ff",
    "std_reload_core": "8bb5f0feffff",
    "std_row_read": "8b01",
    "std_row_show": "ff90d4000000",
    "cnt_cmp": "3b9ef0030000",
    "rec_base": "8b86f4030000",
    "std_cnt_cmp": "3b9ef0030000",
    "std_rec_base": "8b86f4030000",
}


def norm(hexs):
    return bytes.fromhex(hexs.replace(" ", ""))


def main():
    dll_path = sys.argv[1]
    mode = sys.argv[2]
    data = open(dll_path, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    assert sha == GAME_SHA256, "Game.dll sha256 mismatch: %s" % sha
    base, secs = sections(data)

    # S7 byte-pattern census: 8b 06 (mov eax,[esi]) occurrences inside body --
    # exactly 5: the four real stations + one FALSE hit at 0x6f299bf1 where the
    # two bytes fall inside a call rel32 displacement (pattern-heuristic false
    # positive; real-station list needs instruction-stream validation).
    o_start = va2off(secs, FUN_ENTRY)
    body = data[o_start:va2off(secs, FUN_END)]
    hits = [(FUN_ENTRY + i) for i in range(len(body) - 1) if body[i:i + 2] == b"\x8b\x06"]

    pins = build_pins(data, secs)

    results = []

    def check(name, expect_hex):
        got = pins[name]
        exp = norm(expect_hex)
        ok = got == exp
        results.append((name, ok, got.hex(), expect_hex.replace(" ", "")))
        return ok

    fails = 0
    for name, exp in EXPECT.items():
        if not check(name, exp):
            fails += 1

    # derived structural assertions
    body_len = FUN_END - FUN_ENTRY
    results.append(("body_len", body_len == 0x64D, hex(body_len), "0x64d"))
    four = [0x6F299D3C, 0x6F299D8D, 0x6F299DB4, 0x6F299ED2]
    results.append(("esi_hits_total_5", len(hits) == 5, str(hits), "4 real + 1 false"))
    results.append(("esi_real_four", [h for h in hits if h in four] == four, "sorted-ok", "4 stations"))
    results.append(("esi_false_hit_bf1", 0x6F299BF1 in hits, "yes", "call-rel32 embedded bytes"))
    results.append(("row_load_precedes_all", all(0x6F299AAA < f for f in four), "yes", "yes"))
    results.append(("std_reload_after_g4", 0x6F299EE1 > 0x6F299ED2, "yes", "yes"))
    rel = struct.unpack_from("<i", pins["call_bd960"], 1)[0]
    target = 0x6F299D5C + 5 + rel
    results.append(("call_target_bd960", target == 0x6F0BD960, hex(target), "0x6f0bd960"))

    fails += sum(1 for _, ok, _, _ in results if not ok)
    total = len(results)

    summary_lines = [
        "PREFS-ROWFRAME-EV probe (menu ledger R437) -- FUN_6f2998f0 row-frame decode",
        "game_sha256=%s" % sha,
        "body=[0x6f2998f0,0x6f299f3d) len=0x%x" % body_len,
        "",
    ]
    for name, ok, got, exp in results:
        summary_lines.append("%-28s %s got=%s exp=%s" % (name, "PASS" if ok else "FAIL", got, exp))
    summary_lines.append("")
    summary_lines.append("RESULT %d/%d PASS %d FAIL" % (total - fails, total, fails))
    summary = "\n".join(summary_lines) + "\n"
    print(summary)

    import os
    sum_path = os.path.join(os.path.dirname(__file__), "..", "summaries", "prefs-rowframe-ev.txt")
    if mode == "--write":
        with open(sum_path, "wb") as f:
            f.write(summary.encode("utf-8"))
        print("summary written:", os.path.normpath(sum_path))
    elif mode == "--check":
        with open(sum_path, "rb") as f:
            old = f.read().decode("utf-8")
        print("summary_check_same:", old == summary)
        sys.exit(0 if old == summary else 1)


if __name__ == "__main__":
    main()
