# -*- coding: utf-8 -*-
"""probe_menu_tailsweep_ev2.py -- MENU-TAILSWEEP-EV continuation (menu R440) zero-bridge byte pins.

Scope: menu ledger R439 residue-2 closure (R425 residues 3/4, e0287 domain):
  - FUN_6f2822d0 band full-clear body: the "count compare" station 0x6f2822e5
    `cmp dword [esi+0x1c],eax` holds eax = predicate FUN_6f282b20 boolean return
    (=1 iff [this+0xc]==0); on this path eax==0 -> the compare is a count==0
    empty-band test. Predicate true (game-type arg==0) exits with NO clearing.
  - FUN_6f2872a0 slot-management flow body full form: extent [0x6f2872a0,0x6f28745f)
    447B; cap==1 & rows==2 dword0 fixup swap; bit0 first-record band-copy via
    FUN_6f281ea0 -> FUN_6f282ea0 (9B band record copy, base+idx*8+idx stride,
    src[+2]==2 state gate); teams 1..11 name-status reset; per-record apply
    family {6f2864c0 name-status / 6f286670 team / 6f286030 color / 6f286260 race
    / 6f286190 handicap} with bit1 records taking first-free-team / 0xc sentinel.
All pins are extracted from real file bytes (no hand assembly).
Usage:  python -I probe_menu_tailsweep_ev2.py <Game.dll> --write|--check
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
    def B(va, n):
        o = va2off(secs, va)
        return data[o:o + n]

    pins = {}
    # S1 FUN_6f2822d0 full body (85B) + stations
    pins["clr_body"] = B(0x6F2822D0, 85)
    pins["clr_arg_load"] = B(0x6F2822D3, 3)  # mov eax,[ebp+8]
    pins["clr_store_gt"] = B(0x6F2822D9, 3)  # mov [esi+0xc],eax (game-type store)
    pins["clr_call_pred"] = B(0x6F2822DC, 5)  # call 0x6f282b20
    pins["clr_test"] = B(0x6F2822E1, 2)  # test eax,eax
    pins["clr_jne"] = B(0x6F2822E3, 2)  # jne exit (predicate true -> no clear)
    pins["clr_count_cmp"] = B(0x6F2822E5, 3)  # cmp [esi+0x1c],eax (eax=pred return 0)
    pins["clr_je"] = B(0x6F2822E8, 2)  # je skip release+three-clear
    pins["clr_base_load"] = B(0x6F2822EA, 3)  # mov eax,[esi+0x20]
    pins["clr_tag_push"] = B(0x6F2822F5, 5)  # push 0x6fb8278c
    pins["clr_rel_call"] = B(0x6F2822FB, 5)  # call 0x6f1205ce (Ordinal_402)
    pins["clr_three0"] = B(0x6F282300, 21)  # [+0x18]/[+0x1c]/[+0x20] = 0
    pins["clr_24_29_0"] = B(0x6F282315, 12)  # [+0x24]=0; byte [+0x29]=0; pop esi
    pins["clr_tail_ret"] = B(0x6F282320, 5)  # pop esi; pop ebp; ret 4
    # S2 predicate chain
    pins["pred_gt_read"] = B(0x6F2820B0, 4)  # mov eax,[ecx+0xc]; ret
    pins["pred_wrap"] = B(0x6F282B20, 11)  # call 6f2820b0; neg; sbb; inc; ret
    # S3 FUN_6f2872a0 head/extent + cap==1 prologue
    pins["slot_body_head"] = B(0x6F2872A0, 16)
    pins["slot_call_getter"] = B(0x6F2872AE, 5)  # call 0x6f2821e0 (NGS getter)
    pins["slot_rows_load"] = B(0x6F2872B3, 6)  # mov esi,[edi+0x11c]
    pins["slot_rows_je"] = B(0x6F2872C0, 6)  # je epilogue (rows==0)
    pins["slot_call_bandbase"] = B(0x6F2872C8, 5)  # call 0x6f287280
    pins["slot_cap_cmp"] = B(0x6F2872CD, 4)  # cmp byte [eax+0x11],1
    pins["slot_cap_jne"] = B(0x6F2872D1, 2)  # jne skip
    pins["slot_rows2_cmp"] = B(0x6F2872D3, 3)  # cmp esi,2
    pins["slot_rows2_jne"] = B(0x6F2872D6, 2)  # jne skip
    pins["slot_recbase"] = B(0x6F2872D8, 6)  # mov edx,[edi+0x120]
    pins["slot_flag2_scan"] = B(0x6F2872E3, 3)  # test byte [ecx],2
    pins["slot_swap_cmp"] = B(0x6F2872FC, 4)  # cmp dword [eax+edx],0
    pins["slot_swap_rd1"] = B(0x6F287302, 6)  # mov eax,[edx+0x120]
    pins["slot_swap_rd2"] = B(0x6F287308, 2)  # mov ecx,[edx]
    pins["slot_swap_wr1"] = B(0x6F28730A, 3)  # mov [edx],eax
    pins["slot_swap_wr2"] = B(0x6F28730C, 6)  # mov eax,[edi+0x120]
    pins["slot_tail_jmp"] = B(0x6F28745A, 5)  # jmp 0x6f2873b0 (all-12-teams exit)
    pins["slot_int3"] = B(0x6F28745F, 1)  # int3 pad
    # S4 bit0 first-record extract + team reset loop + band copy
    pins["slot_bit0_scan"] = B(0x6F287330, 3)  # test byte [ecx],1
    pins["slot_bit0_take"] = B(0x6F287348, 3)  # mov eax,[eax+edx]
    pins["slot_reset_push"] = B(0x6F287353, 9)  # push 1,1,0,edi; mov ecx,ebx
    pins["slot_reset_call"] = B(0x6F28735C, 5)  # call 0x6f2864c0 (name-status)
    pins["slot_1ea0_pushes"] = B(0x6F28736E, 5)  # push eax; push 0; mov ecx,ebx
    pins["slot_1ea0_call"] = B(0x6F287373, 5)  # call 0x6f281ea0
    # S5 first-free-team scan
    pins["slot_freescan_cmp"] = B(0x6F287399, 4)  # cmp [eax+edi+0xc],edx
    pins["slot_freescan_je"] = B(0x6F28739D, 6)  # je found (0x6f287450)
    pins["slot_free_save"] = B(0x6F2873AD, 3)  # mov [ebp-8],edx
    pins["slot_inc12"] = B(0x6F287450, 4)  # inc edx; cmp edx,0xc
    # S6 per-record apply family
    pins["slot_rec_loop_head"] = B(0x6F2873C0, 6)  # mov edi,[ebx+0x120]
    pins["slot_rec_dword0"] = B(0x6F2873CB, 3)  # mov ebx,[edi+eax]
    pins["slot_rec_flag1"] = B(0x6F2873D5, 3)  # test [edi+0x14],al
    pins["slot_rec_18_push"] = B(0x6F2873D8, 3)  # push [edi+0x18]
    pins["slot_rec_cmovne"] = B(0x6F2873DB, 3)  # cmovne eax,ecx
    pins["slot_rec_call64c0"] = B(0x6F2873E5, 5)  # call 0x6f2864c0
    pins["slot_rec_flag2"] = B(0x6F2873EA, 4)  # test [edi+0x14],2
    pins["slot_rec_c_eax"] = B(0x6F2873EE, 3)  # mov ecx,[edi+0xc]
    pins["slot_rec_6670_call"] = B(0x6F287409, 5)  # call 0x6f286670
    pins["slot_rec_6030_call"] = B(0x6F287417, 5)  # call 0x6f286030
    pins["slot_rec_6260_call"] = B(0x6F287423, 5)  # call 0x6f286260
    pins["slot_rec_6190_call"] = B(0x6F28742F, 5)  # call 0x6f286190
    pins["slot_rec_next"] = B(0x6F28743A, 5)  # add eax,0x120
    pins["slot_epilogue"] = B(0x6F287449, 7)  # pop x3; mov esp,ebp; pop ebp; ret
    # S7 FUN_6f281ea0 wrapper + FUN_6f282ea0 copy primitive head
    pins["wrap1ea0_body"] = B(0x6F281EA0, 18)
    pins["cp_body_head"] = B(0x6F282EA0, 24)
    pins["cp_count_call"] = B(0x6F282EA7, 5)  # call 0x6f282df0 (count getter)
    pins["cp_bound1"] = B(0x6F282EAF, 2)  # cmp ebx,eax
    pins["cp_9b_src"] = B(0x6F282EE1, 3)  # lea esi,[eax+ebx*8]
    pins["cp_9b_dst"] = B(0x6F282EE6, 3)  # lea ebx,[eax+ecx*8]
    pins["cp_state_gate"] = B(0x6F282EEB, 4)  # cmp byte [esi+2],2
    return pins


def rel_target(data, secs, call_va):
    o = va2off(secs, call_va)
    rel = struct.unpack_from("<i", data, o + 1)[0]
    return call_va + 5 + rel


def main():
    path = sys.argv[1]
    mode = sys.argv[2] if len(sys.argv) > 2 else "--check"
    data = open(path, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    assert sha == GAME_SHA256, "Game.dll sha256 mismatch: %s" % sha
    base, secs = sections(data)
    pins = build_pins(data, secs)

    EXPECT = {
        "clr_body": "558bec8b4508568bf189460ce83f08000085c0753b39461c742b8b462085c0740f6a006afe688c27b86f50e8cee2e9ffc7461800000000c7461c00000000c7462000000000c7462400000000c64629005e5dc20400",
        "clr_arg_load": "8b4508",
        "clr_store_gt": "89460c",
        "clr_call_pred": "e83f080000",
        "clr_test": "85c0",
        "clr_jne": "753b",
        "clr_count_cmp": "39461c",
        "clr_je": "742b",
        "clr_base_load": "8b4620",
        "clr_tag_push": "688c27b86f",
        "clr_rel_call": "e8cee2e9ff",
        "clr_three0": "c7461800000000c7461c00000000c7462000000000",
        "clr_24_29_0": "c7462400000000c64629005e",
        "clr_tail_ret": "5e5dc20400",
        "pred_gt_read": "8b410cc3",
        "pred_wrap": "e88bf5fffff7d81bc040c3",
        "slot_body_head": "558bec83ec145356578bf9897dece82d",
        "slot_call_getter": "e82dafffff",
        "slot_rows_load": "8bb71c010000",
        "slot_rows_je": "0f8483010000",
        "slot_call_bandbase": "e8b3ffffff",
        "slot_cap_cmp": "80781101",
        "slot_cap_jne": "7545",
        "slot_rows2_cmp": "83fe02",
        "slot_rows2_jne": "7540",
        "slot_recbase": "8b9720010000",
        "slot_flag2_scan": "f60102",
        "slot_swap_cmp": "833c1000",
        "slot_swap_rd1": "8b8220010000",
        "slot_swap_rd2": "8b0a",
        "slot_swap_wr1": "89028b",
        "slot_swap_wr2": "8b8720010000",
        "slot_tail_jmp": "e951ffffff",
        "slot_int3": "cc",
        "slot_bit0_scan": "f60101",
        "slot_bit0_take": "8b0410",
        "slot_reset_push": "6a016a016a00578bcb",
        "slot_reset_call": "e85ff1ffff",
        "slot_1ea0_pushes": "506a008bcb",
        "slot_1ea0_call": "e828abffff",
        "slot_freescan_cmp": "3954380c",
        "slot_freescan_je": "0f84ad000000",
        "slot_free_save": "8955f8",
        "slot_inc12": "4283fa0c",
        "slot_rec_loop_head": "8bbb20010000",
        "slot_rec_dword0": "8b1c07",
        "slot_rec_flag1": "844714",
        "slot_rec_18_push": "ff7718",
        "slot_rec_cmovne": "0f45c1",
        "slot_rec_call64c0": "e8d6f0ffff",
        "slot_rec_flag2": "f6471402",
        "slot_rec_c_eax": "8b4f0c",
        "slot_rec_6670_call": "e862f2ffff",
        "slot_rec_6030_call": "e814ecffff",
        "slot_rec_6260_call": "e838eeffff",
        "slot_rec_6190_call": "e85cedffff",
        "slot_rec_next": "0520010000",
        "slot_epilogue": "5f5e5b8be55dc3",
        "wrap1ea0_body": "558bec6a00ff750cff7508e8f00f00005dc2",
        "cp_body_head": "558bec53578bf9e844ffffff8b5d083bd872085f33c05b5d",
        "cp_count_call": "e844ffffff",
        "cp_bound1": "3bd8",
        "cp_9b_src": "8d34d8",
        "cp_9b_dst": "8d1cc8",
        "cp_state_gate": "807e0202",
    }

    passed = 0
    failed = []

    def check(name, expect_hex):
        nonlocal passed
        got = pins[name].hex()
        if got == expect_hex:
            passed += 1
        else:
            failed.append((name, expect_hex, got))

    for k, v in EXPECT.items():
        check(k, v)

    # S8 rel32 target resolutions
    rels = {
        "clr_pred": (0x6F2822DC, 0x6F282B20),
        "clr_rel402": (0x6F2822FB, 0x6F1205CE),
        "slot_getter": (0x6F2872AE, 0x6F2821E0),
        "slot_bandbase": (0x6F2872C8, 0x6F287280),
        "slot_reset_64c0": (0x6F28735C, 0x6F2864C0),
        "slot_1ea0": (0x6F287373, 0x6F281EA0),
        "slot_rec_64c0": (0x6F2873E5, 0x6F2864C0),
        "slot_rec_6670": (0x6F287409, 0x6F286670),
        "slot_rec_6030": (0x6F287417, 0x6F286030),
        "slot_rec_6260": (0x6F287423, 0x6F286260),
        "slot_rec_6190": (0x6F28742F, 0x6F286190),
        "wrap_282ea0": (0x6F281EAB, 0x6F282EA0),
        "cp_count_df0": (0x6F282EA7, 0x6F282DF0),
    }
    for name, (va, want) in rels.items():
        got = rel_target(data, secs, va)
        if got == want:
            passed += 1
        else:
            failed.append(("rel_" + name, hex(want), hex(got)))

    total = len(EXPECT) + len(rels)
    summary_lines = [
        "menu-tailsweep-ev2 probe summary",
        "game_sha256=%s" % sha,
        "asserts=%d/%d PASS" % (passed, total),
    ]
    if failed:
        for name, want, got in failed:
            summary_lines.append("FAIL %s want=%s got=%s" % (name, want, got))
    summary_lines.append("fact=Z1 FUN_6f2822d0 count-compare eax = predicate boolean return (0 on this path) = count==0 empty-band test; game-type arg==0 -> body exits with no clearing")
    summary_lines.append("fact=Z2 FUN_6f2872a0 full form 447B: cap==1&rows==2 dword0 fixup swap; bit0 first-record band copy via 6f281ea0->6f282ea0 (9B stride, src[+2]==2 gate); per-record apply family 64c0/6670/6030/6260/6190")
    text = "\n".join(summary_lines) + "\n"

    if mode == "--write":
        out = "evidence/summaries/menu-tailsweep-ev2.txt"
        with open(out, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(text, end="")
        sys.exit(0 if not failed else 1)
    else:
        prev = open("evidence/summaries/menu-tailsweep-ev2.txt", "r", encoding="utf-8").read()
        same = prev == text
        print(text, end="")
        print("check_summary_match=%s" % same)
        sys.exit(0 if (not failed and same) else 1)


if __name__ == "__main__":
    main()
