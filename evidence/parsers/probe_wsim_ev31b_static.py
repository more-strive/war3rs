#!/usr/bin/env python3
"""WSIM-EV31' (R320) static zero-bridge + REA raw cross-verification probe.

Covers WSIM-W27 (R316) handoff items (1)-(4) for docs/evidence/e0340.md (Suppl 21)
and docs/evidence/e0250.md (Suppl 27).
Read-only against testdata/WarcraftIIIFrozenThrone/Game.dll and evidence/raw/*.json.
"""
import argparse
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
sys.path.insert(0, os.path.abspath(".local/pylib"))
import capstone

DLL_PATH = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECTED_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/ev31b-20261213.txt"

RAW_FILES = {
    "a": ("evidence/jobs/ev31b-a-cb-create.json", "evidence/raw/out-20261213232808-ev31b-a-cb-create-ffri.json"),
    "b": ("evidence/jobs/ev31b-b-accessor.json", "evidence/raw/out-20261213232810-ev31b-b-accessor-d1w1.json"),
    "c": ("evidence/jobs/ev31b-c-vision-cont.json", "evidence/raw/out-20261213232813-ev31b-c-vision-cont-kfu3.json"),
    "d": ("evidence/jobs/ev31b-d-resolve-callers.json", "evidence/raw/out-20261213232816-ev31b-d-resolve-callers-us36.json"),
    "e": ("evidence/jobs/ev31b-e-scorecallers.json", "evidence/raw/out-20261213232929-ev31b-e-scorecallers-ji03.json"),
}


class PE:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        self.sha256 = hashlib.sha256(self.data).hexdigest()
        pe_off = struct.unpack_from("<I", self.data, 0x3C)[0]
        num_sec = struct.unpack_from("<H", self.data, pe_off + 6)[0]
        opt_sz = struct.unpack_from("<H", self.data, pe_off + 20)[0]
        self.image_base = struct.unpack_from("<I", self.data, pe_off + 24 + 28)[0]
        sec_off = pe_off + 24 + opt_sz
        self.secs = []
        for i in range(num_sec):
            o = sec_off + i * 40
            name = self.data[o : o + 8].rstrip(b"\x00").decode("ascii", "replace")
            vsize, vaddr, rsize, rptr = struct.unpack_from("<IIII", self.data, o + 8)
            self.secs.append((name, self.image_base + vaddr, vsize, rptr, rsize))
        self.text = [s for s in self.secs if s[0] == ".text"][0]
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def va_to_off(self, va):
        for _, sv, vs, rp, rs in self.secs:
            if sv <= va < sv + max(vs, rs):
                off = rp + (va - sv)
                if off < rp + rs:
                    return off
        return None

    def read(self, va, n):
        off = self.va_to_off(va)
        assert off is not None, f"unmapped VA {hex(va)}"
        return self.data[off : off + n]

    def read_cstr(self, va):
        off = self.va_to_off(va)
        assert off is not None, f"unmapped cstr VA {hex(va)}"
        end = self.data.index(b"\x00", off)
        return self.data[off:end].decode("ascii", "replace")

    def disasm(self, va, n):
        return list(self.md.disasm(self.read(va, n), va))

    def scan_e8_e9(self, target_va):
        _, tv, _, trp, trs = self.text
        tb = self.data[trp : trp + trs]
        e8, e9 = [], []
        for pos in range(len(tb) - 5):
            op = tb[pos]
            if op in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", tb, pos + 1)[0]
                va = tv + pos
                if ((va + 5 + rel) & 0xFFFFFFFF) == target_va:
                    if op == 0xE8:
                        e8.append(va)
                    else:
                        e9.append(va)
        return e8, e9

    def scan_dword_le(self, val):
        needle = struct.pack("<I", val)
        hits = []
        for name, sv, _, rp, rs in self.secs:
            sb = self.data[rp : rp + rs]
            idx = 0
            while True:
                pos = sb.find(needle, idx)
                if pos == -1:
                    break
                hits.append((name, sv + pos))
                idx = pos + 1
        return hits


def load_raw_map(job_path, raw_path):
    job = json.load(open(job_path, "r", encoding="utf-8"))
    raw = json.load(open(raw_path, "r", encoding="utf-8"))
    assert len(job["calls"]) == len(raw["results"]), f"length mismatch {job_path}"
    out = {}
    for c, r in zip(job["calls"], raw["results"]):
        assert not r.get("isError"), f"isError in {raw_path} for {c}"
        txt = r["result"]["content"][0]["text"]
        nr = json.loads(txt)["normalized_result"]
        key = (c["tool"], c["args"].get("procedure") or c["args"].get("address"))
        out[key] = nr
    return out


def run_probe():
    pe = PE(DLL_PATH)
    lines = []
    checks = []

    def check(label, cond, detail=""):
        status = "PASS" if cond else "FAIL"
        checks.append((label, cond, detail))
        lines.append(f"[{status}] {label}" + (f" :: {detail}" if detail else ""))

    lines.append("# WSIM-EV31' (R320) static zero-bridge + REA raw verification summary")
    lines.append(f"target=Game.dll sha256={pe.sha256}")
    check("GAME_DLL_SHA256", pe.sha256 == EXPECTED_DLL_SHA256, pe.sha256)

    raw_maps = {}
    for tag, (jp, rp) in sorted(RAW_FILES.items()):
        rsha = hashlib.sha256(open(rp, "rb").read()).hexdigest()
        lines.append(f"raw[{tag}]={rp} sha256={rsha}")
        raw_maps[tag] = load_raw_map(jp, rp)
    check("REA_FIVE_JOBS_ZERO_ERROR", len(raw_maps) == 5, "74 calls across ev31b-a..e")

    # =========================================================================
    # SECTION A: FUN_6f50b1d0 ('AHer' 4CC getter) + 16 E8 sites + 0x6f00d140
    # =========================================================================
    lines.append("\n## A. FUN_6f50b1d0 ('AHer' 4CC constant getter) & 16-site census")
    b_50b1d0 = pe.read(0x6F50B1D0, 6)
    check("A1_6f50b1d0_bytes", b_50b1d0.hex() == "b872654841c3", b_50b1d0.hex())
    info_50b1d0 = raw_maps["a"][("procedure_info", "FUN_6f50b1d0")]
    check("A2_6f50b1d0_len_bb", info_50b1d0["length"] == 6 and info_50b1d0["basicblock_count"] == 1, f"len={info_50b1d0['length']} bb={info_50b1d0['basicblock_count']}")
    check("A3_6f50b1d0_callees_empty", raw_maps["a"][("procedure_callees", "FUN_6f50b1d0")] == [], "0 callees")

    e8_50b1d0, e9_50b1d0 = pe.scan_e8_e9(0x6F50B1D0)
    expected_50b1d0_e8 = [
        0x6F00D140, 0x6F248E49, 0x6F3B95E5, 0x6F47BD0F, 0x6F50E33F, 0x6F50F37F,
        0x6F63E3F7, 0x6F63E406, 0x6F63E430, 0x6F642EC8, 0x6F653C3E, 0x6F653C61,
        0x6F653CBE, 0x6F657245, 0x6F657254, 0x6F65728A,
    ]
    check("A4_6f50b1d0_e8_16_e9_0", e8_50b1d0 == expected_50b1d0_e8 and e9_50b1d0 == [], f"E8={len(e8_50b1d0)} E9={len(e9_50b1d0)}")

    expected_50b1d0_owners = {
        "0x6f00d140": None,
        "0x6f248e49": "0x6f248de0",
        "0x6f3b95e5": "0x6f3b9520",
        "0x6f47bd0f": "0x6f47bc80",
        "0x6f50e33f": "0x6f50e300",
        "0x6f50f37f": "0x6f50f370",
        "0x6f63e3f7": "0x6f63e3c0",
        "0x6f63e406": "0x6f63e3c0",
        "0x6f63e430": "0x6f63e3c0",
        "0x6f642ec8": "0x6f642dd0",
        "0x6f653c3e": "0x6f653220",
        "0x6f653c61": "0x6f653220",
        "0x6f653cbe": "0x6f653220",
        "0x6f657245": "0x6f657230",
        "0x6f657254": "0x6f657230",
        "0x6f65728a": "0x6f657230",
    }
    resolved_owners = set()
    for site, exp_owner in expected_50b1d0_owners.items():
        nr = raw_maps["d"][("resolve_containing_procedure", site)]
        if exp_owner is None:
            check(f"A5_resolve_{site}", nr["found"] is False and nr["reason"] == "not_in_procedure", nr["reason"])
        else:
            got = nr["procedure"]["address"] if nr["found"] else None
            resolved_owners.add(got)
            check(f"A5_resolve_{site}", got == exp_owner, f"{site}->{got}")

    callers_50b1d0 = sorted(raw_maps["a"][("procedure_callers", "FUN_6f50b1d0")])
    check("A6_6f50b1d0_callers_match_resolve", callers_50b1d0 == sorted(resolved_owners) and len(callers_50b1d0) == 9, f"9 callers={callers_50b1d0}")

    # 0x6f00d140 startup init write to 0x6fbe8758
    ins_d140 = pe.disasm(0x6F00D140, 20)
    check("A7_6f00d140_init_call", ins_d140[0].mnemonic == "call" and ins_d140[0].op_str == "0x6f50b1d0", f"{ins_d140[0].mnemonic} {ins_d140[0].op_str}")
    check("A8_6f00d145_store_6fbe8758", ins_d140[1].address == 0x6F00D145 and ins_d140[1].bytes.hex() == "a35887be6f", ins_d140[1].op_str)
    check("A9_6f00d14a_zero_6fbe875c", ins_d140[2].address == 0x6F00D14A and ins_d140[2].bytes.hex() == "c7055c87be6f00000000", ins_d140[2].op_str)

    # =========================================================================
    # SECTION B: 0x6f248b20 callback body (118B) + callees + dword census
    # =========================================================================
    lines.append("\n## B. 0x6f248b20 callback body (118B) & FUN_6f24a530 / FUN_6f1bde60")
    ins_cb = pe.disasm(0x6F248B20, 118)
    cb_map = {i.address: (i.mnemonic, i.op_str, i.bytes.hex()) for i in ins_cb}
    check("B1_cb_size_end", ins_cb[-1].address == 0x6F248B95 and ins_cb[-1].mnemonic == "ret", f"last={hex(ins_cb[-1].address)} {ins_cb[-1].mnemonic}")
    check("B2_cb_cc_padding_10B", pe.read(0x6F248B96, 10) == b"\xcc" * 10, pe.read(0x6F248B96, 10).hex())
    check("B3_cb_host_load", cb_map[0x6F248B21] == ("mov", "esi, dword ptr [ecx + 0x30]", "8b7130"), str(cb_map[0x6F248B21]))
    check("B4_cb_fallback_6f038ae0", cb_map[0x6F248B2B][:2] == ("call", "0x6f038ae0"), str(cb_map[0x6F248B2B]))
    check("B5_cb_handle_6f037350", cb_map[0x6F248B3C][:2] == ("call", "0x6f037350"), str(cb_map[0x6F248B3C]))
    check("B6_cb_agile_tag", cb_map[0x6F248B47][:2] == ("cmp", "dword ptr [eax + 0xc], 0x2b61676c"), str(cb_map[0x6F248B47]))
    check("B7_cb_agile_alive", cb_map[0x6F248B55][:2] == ("cmp", "dword ptr [ecx + 0x20], 0"), str(cb_map[0x6F248B55]))
    check("B8_cb_hero_byte33_gate", cb_map[0x6F248B5B][:2] == ("movzx", "eax, byte ptr [esi + 0x33]") and cb_map[0x6F248B5F][:2] == ("add", "eax, -0x41") and cb_map[0x6F248B62][:2] == ("cmp", "eax, 0x19"), "byte33 'A'..'Z'")
    check("B9_cb_non_illusion_gate", cb_map[0x6F248B67][:2] == ("test", "dword ptr [esi + 0x5c], 0x40000000"), str(cb_map[0x6F248B67]))
    check("B10_cb_owner_vt_ec", cb_map[0x6F248B74][:2] == ("call", "dword ptr [eax + 0xec]") and cb_map[0x6F248B7A][:2] == ("cmp", "eax, dword ptr [edi]"), "vt+0xec == [ctx+0]")
    check("B11_cb_push_vec_6f24a530", cb_map[0x6F248B7E][:2] == ("mov", "ecx, dword ptr [edi + 4]") and cb_map[0x6F248B82][:2] == ("call", "0x6f24a530"), "grow slot")
    check("B12_cb_assign_6f1bde60", cb_map[0x6F248B89][:2] == ("call", "0x6f1bde60"), "refcounted assign")
    check("B13_cb_ret_1", cb_map[0x6F248B8F][:2] == ("mov", "eax, 1"), "always return 1")

    dw_cb = pe.scan_dword_le(0x6F248B20)
    e8_cb, e9_cb = pe.scan_e8_e9(0x6F248B20)
    check("B14_cb_single_ptr_ref", dw_cb == [(".text", 0x6F248E4F)] and e8_cb == [] and e9_cb == [], f"dw={[(n, hex(v)) for n,v in dw_cb]} e8/e9=0")
    info_a530 = raw_maps["a"][("procedure_info", "FUN_6f24a530")]
    info_de60 = raw_maps["a"][("procedure_info", "FUN_6f1bde60")]
    check("B15_6f24a530_info", info_a530["length"] == 147 and info_a530["basicblock_count"] == 9, f"len={info_a530['length']} bb={info_a530['basicblock_count']}")
    check("B16_6f1bde60_info", info_de60["length"] == 89 and info_de60["basicblock_count"] == 13, f"len={info_de60['length']} bb={info_de60['basicblock_count']}")

    # =========================================================================
    # SECTION C: FUN_6f24d5e0 new callers + FUN_6f24bee0 (282B) asm pins
    # =========================================================================
    lines.append("\n## C. FUN_6f24d5e0 callers (FUN_6f3a56d0 / GetTournamentScore 0x6f1e5b40) & FUN_6f24bee0")
    r_3a5747 = raw_maps["a"][("resolve_containing_procedure", "0x6f3a5747")]
    r_1e5b54 = raw_maps["a"][("resolve_containing_procedure", "0x6f1e5b54")]
    check("C1_resolve_6f3a5747", r_3a5747["found"] and r_3a5747["procedure"]["address"] == "0x6f3a56d0", r_3a5747["procedure"]["address"])
    check("C2_resolve_6f1e5b54", r_1e5b54["found"] and r_1e5b54["procedure"]["address"] == "0x6f1e5b40", r_1e5b54["procedure"]["address"])

    info_56d0 = raw_maps["e"][("procedure_info", "FUN_6f3a56d0")]
    info_5b40 = raw_maps["e"][("procedure_info", "FUN_6f1e5b40")]
    check("C3_6f3a56d0_info", info_56d0["length"] == 165 and info_56d0["basicblock_count"] == 12, f"len={info_56d0['length']} bb={info_56d0['basicblock_count']}")
    check("C4_6f3a56d0_callers", sorted(raw_maps["e"][("procedure_callers", "FUN_6f3a56d0")]) == ["0x6f39f4e0", "0x6f39fd80"], str(raw_maps["e"][("procedure_callers", "FUN_6f3a56d0")]))
    check("C5_6f1e5b40_info", info_5b40["length"] == 25 and info_5b40["basicblock_count"] == 3, f"len={info_5b40['length']} bb={info_5b40['basicblock_count']}")

    # Native registration at 0x6f1eaa1d..2c
    dw_5b40 = pe.scan_dword_le(0x6F1E5B40)
    check("C6_6f1e5b40_native_reg_ptr", dw_5b40 == [(".text", 0x6F1EAA28)], f"dw={[(n, hex(v)) for n,v in dw_5b40]}")
    check("C7_6f1e5b40_native_name_sig", pe.read_cstr(0x6F968998) == "GetTournamentScore" and pe.read_cstr(0x6F967DF8) == "(Hplayer;)I", "GetTournamentScore (Hplayer;)I")
    ins_5b40 = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F1E5B40, 25)}
    check("C8_6f1e5b40_tail_jmp", ins_5b40[0x6F1E5B46] == ("call", "0x6f1d03d0") and ins_5b40[0x6F1E5B54] == ("jmp", "0x6f24d5e0"), "resolve player -> tail jmp 6f24d5e0")

    # FUN_6f3a56d0 pre-push 0 + EDX=3 + call 6f30f7f0
    ins_56d0 = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F3A56D0, 165)}
    check("C9_6f3a56d0_score_send", ins_56d0[0x6F3A5745] == ("push", "0") and ins_56d0[0x6F3A5747] == ("call", "0x6f24d5e0") and ins_56d0[0x6F3A5750] == ("mov", "edx, 3") and ins_56d0[0x6F3A5758] == ("call", "0x6f30f7f0"), "PUSH 0 pre-stack + EDX=3 DEFEAT")

    # FUN_6f24bee0 full 282B pins
    ins_bee0 = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F24BEE0, 282)}
    check("C10_6f24bee0_end", 0x6F24BFF7 in ins_bee0 and ins_bee0[0x6F24BFF7] == ("ret", "4"), "282B ends ret 4")
    check("C11_6f24bee0_result_map", ins_bee0[0x6F24BF7D] == ("mov", "dword ptr [ebp + 8], 5") and ins_bee0[0x6F24BF86] == ("mov", "dword ptr [ebp + 8], 3") and ins_bee0[0x6F24BF8F] == ("mov", "dword ptr [ebp + 8], 4"), "0->4(VIC) 1->3(DEF) 2->5(TIE)")
    check("C12_6f24bee0_prepush_6f23e570", ins_bee0[0x6F24BFA2] == ("push", "0") and ins_bee0[0x6F24BFA4] == ("call", "0x6f23e570") and ins_bee0[0x6F24BFB1] == ("mov", "cl, bl") and ins_bee0[0x6F24BFB3] == ("call", "0x6f30f7f0"), "PUSH 0 pre-stack for 6f30f7f0; CL=slot EDX={4,3,5}")
    check("C13_6f24bee0_events", ins_bee0[0x6F24BFE0] == ("call", "0x6f242050") and ins_bee0[0x6F24BFEE] == ("call", "0x6f244f90"), "DEFEAT=6f242050 VICTORY=6f244f90")

    # =========================================================================
    # SECTION D: FUN_6f689700 value accessor family + race table + CUpgradeDatabase slots
    # =========================================================================
    lines.append("\n## D. FUN_6f689700 accessor family (race/used/maxlevel) & race table 0x6fb69fb8")
    for fn_name, addr, off_a, off_b, callee in [
        ("FUN_6f6994c0", 0x6F6994C0, "0x18", "0x1c", "0x6f68f920"),
        ("FUN_6f695b00", 0x6F695B00, "0x30", "0x34", "0x6f68f690"),
        ("FUN_6f699520", 0x6F699520, "0x38", "0x3c", "0x6f68f690"),
    ]:
        info = raw_maps["b"][("procedure_info", fn_name)]
        ins = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(addr, 24)}
        ok = (
            info["length"] == 24
            and ins[addr + 3] == ("push", f"dword ptr [ecx + {off_b}]")
            and ins[addr + 9] == ("push", f"dword ptr [ecx + {off_a}]")
            and ins[addr + 0xF] == ("call", callee)
            and ins[addr + 0x15] == ("ret", "8")
        )
        check(f"D1_{fn_name}_wrapper", ok, f"[{off_a},{off_b}] -> {callee}")

    # FUN_6f6944f0 exact bindings for race/maxlevel/used
    ins_44f0 = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F6944F0, 0x2B0)}
    check("D2_upgdb_race_slot", pe.read_cstr(0x6FA4D4F0) == "race" and ins_44f0[0x6F694591] == ("mov", "dword ptr [esi + 0x18], eax") and ins_44f0[0x6F6945EB] == ("mov", "dword ptr [esi + 0x1c], eax"), "+0x18/+0x1c = race")
    check("D3_upgdb_maxlevel_slot", pe.read_cstr(0x6FA4DA80) == "maxlevel" and ins_44f0[0x6F6946BD] == ("mov", "dword ptr [esi + 0x30], eax") and ins_44f0[0x6F694717] == ("mov", "dword ptr [esi + 0x34], eax"), "+0x30/+0x34 = maxlevel")
    check("D4_upgdb_used_slot", pe.read_cstr(0x6FA4DA8C) == "used" and ins_44f0[0x6F694721] == ("mov", "dword ptr [esi + 0x38], eax") and ins_44f0[0x6F69477B] == ("mov", "dword ptr [esi + 0x3c], eax"), "+0x38/+0x3c = used")

    # FUN_6f668de0 + race table 0x6fb69fb8
    info_8de0 = raw_maps["b"][("procedure_info", "FUN_6f668de0")]
    check("D5_6f668de0_info", info_8de0["length"] == 82 and info_8de0["basicblock_count"] == 8, f"len={info_8de0['length']} bb={info_8de0['basicblock_count']}")
    ins_8de0 = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F668DE0, 82)}
    check("D6_6f668de0_null_ret_7", ins_8de0[0x6F668DE7] == ("lea", "eax, [ecx + 7]"), "null -> 7 (other)")
    check("D7_6f668de0_ord508_thunk", ins_8de0[0x6F668E08] == ("call", "0x6f12070c"), "SStrCmpI thunk 0x6f12070c")

    expected_races = [
        ("nightelf", 4), ("demon", 5), ("human", 1), ("orc", 2), ("undead", 3),
        ("creeps", 8), ("other", 7), ("critters", 10), ("commoner", 9), ("naga", 11), ("unknown", 0),
    ]
    got_races = []
    for i in range(12):
        ptr, val = struct.unpack_from("<II", pe.read(0x6FB69FB8 + i * 8, 8))
        if ptr == 0:
            check("D8_race_table_sentinel", i == 11 and val == 0, f"sentinel at [{i}] val={val}")
            break
        got_races.append((pe.read_cstr(ptr), val))
    check("D9_race_table_11_entries", got_races == expected_races, str(got_races))

    # FUN_6f689700 exact loop body: race -> 6f668de0 -> cmp [ebp+8] -> used != 0 -> sum maxlevel
    ins_9700 = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F689700, 271)}
    check("D10_6f689700_race_used_maxlevel_seq",
          ins_9700[0x6F68979A] == ("call", "0x6f6994c0")
          and ins_9700[0x6F6897A1] == ("call", "0x6f668de0")
          and ins_9700[0x6F6897A6] == ("cmp", "dword ptr [ebp + 8], eax")
          and ins_9700[0x6F6897B0] == ("call", "0x6f699520")
          and ins_9700[0x6F6897B5] == ("test", "eax, eax")
          and ins_9700[0x6F6897BE] == ("call", "0x6f695b00")
          and ins_9700[0x6F6897C3] == ("add", "dword ptr [ebp - 0x14], eax"),
          "sum(maxlevel where race==arg and used!=0)")

    # Shared cores FUN_6f68f690 (int) & FUN_6f68f920 (str)
    ins_f690 = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F68F690, 0x92)}
    ins_f920 = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F68F920, 0x92)}
    check("D11_6f68f690_int_core",
          ins_f690[0x6F68F69A] == ("call", "0x6f68ed20")
          and ins_f690[0x6F68F6AF] == ("call", "0x6f6995b0")
          and ins_f690[0x6F68F6C0] == ("call", "0x6f690420")
          and ins_f690[0x6F68F6E0] == ("call", "0x6f68f130")
          and ins_f690[0x6F68F6F6] == ("call", "0x6f68f690")
          and ins_f690[0x6F68F714] == ("call", "0x6f17bff0"),
          "custom(6f690420) -> parent recurse -> SLK int(6f17bff0)")
    check("D12_6f68f920_str_core",
          ins_f920[0x6F68F92A] == ("call", "0x6f68ed20")
          and ins_f920[0x6F68F93F] == ("call", "0x6f6995b0")
          and ins_f920[0x6F68F950] == ("call", "0x6f690d20")
          and ins_f920[0x6F68F970] == ("call", "0x6f68f130")
          and ins_f920[0x6F68F986] == ("call", "0x6f68f920")
          and ins_f920[0x6F68F9A4] == ("call", "0x6f17c1a0"),
          "custom(6f690d20) -> parent recurse -> SLK str(6f17c1a0)")

    # =========================================================================
    # SECTION E: Vision containers (3 paired-215590 + 3 paired-218eb0 + 3 UI-only)
    # =========================================================================
    lines.append("\n## E. Type5/Type9 vision containers & FUN_6f218eb0 (+0xC8 predicate)")
    ins_8eb0 = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F218EB0, 36)}
    check("E1_6f218eb0_type9_predicate",
          ins_8eb0[0x6F218EB3] == ("add", "ecx, 0xc8")
          and ins_8eb0[0x6F218EB9] == ("call", "0x6f039860")
          and ins_8eb0[0x6F218ECA] == ("neg", "eax")
          and ins_8eb0[0x6F218ED1] == ("ret", "4"),
          "36B sibling of 6f248af0 for slot +0xC8 (type9)")

    for fn_name, exp_len, exp_bb in [
        ("FUN_6f234620", 233, 11),
        ("FUN_6f64e750", 134, 5),
        ("FUN_6f3aa8e0", 2203, 99),
        ("FUN_6f38dbf0", 685, 26),
        ("FUN_6f64c5a0", 70, 4),
        ("FUN_6f6527b0", 137, 6),
        ("FUN_6f65aa20", 184, 15),
    ]:
        info = raw_maps["c"][("procedure_info", fn_name)]
        check(f"E2_{fn_name}_info", info["length"] == exp_len and info["basicblock_count"] == exp_bb, f"len={info['length']} bb={info['basicblock_count']}")

    # Verify FUN_6f3b2950 three alliance checkbox slots (+0x38, +0x88, +0x98)
    ins_2950 = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F3B2950, 615)}
    check("E3_6f3b2950_three_checkbox_slots",
          ins_2950[0x6F3B2AA9] == ("lea", "ecx, [eax + 0x38]")
          and ins_2950[0x6F3B2AF8] == ("add", "ecx, 0x88")
          and ins_2950[0x6F3B2B4A] == ("lea", "ecx, [ecx + 0x98]")
          and ins_2950[0x6F3B2AB1] == ("mov", "edi, dword ptr [esi + 0x18c]")
          and ins_2950[0x6F3B2B03] == ("mov", "edi, dword ptr [esi + 0x190]")
          and ins_2950[0x6F3B2B55] == ("mov", "edi, dword ptr [esi + 0x194]"),
          "+0x18c<-+0x38(ALLY), +0x190<-+0x88(VISION), +0x194<-+0x98(CONTROL)")

    # Verify FUN_6f38dbf0 four slots ({domain+0x38,+0x88,+0x98} + player+0xC0)
    ins_dbf0 = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F38DBF0, 685)}
    check("E4_6f38dbf0_four_slots",
          ins_dbf0[0x6F38DCE5] == ("add", "ecx, 0x38")
          and ins_dbf0[0x6F38DCFB] == ("lea", "ecx, [ecx + 0x88]")
          and ins_dbf0[0x6F38DD14] == ("lea", "ecx, [ecx + 0x98]")
          and ins_dbf0[0x6F38DD22] == ("mov", "ecx, dword ptr [ebp - 0x20]")
          and ins_dbf0[0x6F38DD2D] == ("lea", "ecx, [ecx + 0xc0]"),
          "domain{+0x38,+0x88,+0x98} + player+0xC0")

    # Verify FUN_6f3aa8e0 & FUN_6f6527b0 secondary +0xF0 check + 6f218eb0 calls
    ins_a8e0 = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F3AA8E0, 2203)}
    check("E5_6f3aa8e0_vision_and_f0",
          ins_a8e0[0x6F3AA9E0] == ("lea", "ecx, [eax + 0x88]")
          and ins_a8e0[0x6F3AAA0A] == ("add", "ecx, 0xf0"),
          "owner+0x88 then local+0xF0")
    ins_27b0 = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F6527B0, 137)}
    check("E6_6f6527b0_t5_t9_f0",
          ins_27b0[0x6F6527E3] == ("lea", "ecx, [eax + 0x88]")
          and ins_27b0[0x6F652803] == ("call", "0x6f218eb0")
          and ins_27b0[0x6F65280C] == ("lea", "ecx, [edi + 0xf0]"),
          "+0x88 -> 6f218eb0(+0xC8) -> local+0xF0")

    # Verify 6f64c5a0 & 6f65aa20 also call 6f218eb0
    ins_c5a0 = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F64C5A0, 70)}
    ins_aa20 = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F65AA20, 184)}
    check("E7_6f64c5a0_calls_6f218eb0", any(v == ("call", "0x6f218eb0") for v in ins_c5a0.values()), "type5 + type9 predicate")
    check("E8_6f65aa20_calls_6f218eb0", any(v == ("call", "0x6f218eb0") for v in ins_aa20.values()), "type5 + type9 predicate")

    # =========================================================================
    # SECTION F: FUN_6f248af0 three-channel negative conclusion
    # =========================================================================
    lines.append("\n## F. FUN_6f248af0 three-channel zero-reference negative conclusion")
    check("F1_6f248af0_rea_xrefs_empty", raw_maps["c"][("xrefs", "0x6f248af0")] == [], "REA xrefs=[]")
    check("F2_6f248af0_rea_callers_empty", raw_maps["c"][("procedure_callers", "FUN_6f248af0")] == [], "REA callers=[]")
    dw_af0 = pe.scan_dword_le(0x6F248AF0)
    e8_af0, e9_af0 = pe.scan_e8_e9(0x6F248AF0)
    check("F3_6f248af0_pe_dword_zero", dw_af0 == [], f"PE LE dword hits={len(dw_af0)}")
    check("F4_6f248af0_text_e8e9_zero", e8_af0 == [] and e9_af0 == [], f"E8={len(e8_af0)} E9={len(e9_af0)}")

    # =========================================================================
    # SECTION G: FUN_6f24d7b0 / FUN_6f24d8a0 11 new caller sites resolve
    # =========================================================================
    lines.append("\n## G. FUN_6f24d7b0 / FUN_6f24d8a0 11 new caller sites container attribution")
    expected_11 = {
        "0x6f23ddac": ("0x6f23dd90", 56, "d8a0"),
        "0x6f23ddbd": ("0x6f23dd90", 56, "d7b0"),
        "0x6f24c03c": ("0x6f24c020", 56, "d8a0"),
        "0x6f24c04d": ("0x6f24c020", 56, "d7b0"),
        "0x6f24cf61": ("0x6f24cf30", 59, "d7b0"),
        "0x6f2510e2": ("0x6f251000", 459, "d7b0"),
        "0x6f25116d": ("0x6f251000", 459, "d8a0"),
        "0x6f280445": ("0x6f280340", 823, "d8a0"),
        "0x6f2826bd": ("0x6f282510", 1086, "d8a0"),
        "0x6f1c102c": ("0x6f1c1020", 21, "d8a0"),
        "0x6f1ca640": ("0x6f1ca1e0", 1265, "d8a0"),
    }
    for site, (exp_fn, exp_sz, which) in expected_11.items():
        nr = raw_maps["d"][("resolve_containing_procedure", site)]
        got_fn = nr["procedure"]["address"] if nr["found"] else None
        got_sz = nr["procedure"]["body"]["total_bytes"] if nr["found"] else None
        # Also verify the call instruction at site actually targets d7b0/d8a0
        site_va = int(site, 16)
        ins = pe.disasm(site_va, 5)[0]
        exp_tgt = "0x6f24d7b0" if which == "d7b0" else "0x6f24d8a0"
        ok = got_fn == exp_fn and got_sz == exp_sz and ins.mnemonic == "call" and ins.op_str == exp_tgt
        check(f"G_{site}_{which}", ok, f"{site}({ins.mnemonic} {ins.op_str}) in {got_fn} ({got_sz}B)")

    passed = sum(1 for _, c, _ in checks if c)
    total = len(checks)
    lines.append(f"\nSUMMARY: {passed}/{total} PASS")
    return "\n".join(lines) + "\n", passed, total


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    out, passed, total = run_probe()
    sha = hashlib.sha256(out.encode("utf-8")).hexdigest()
    print(f"RESULT: {passed}/{total} PASS | sha256={sha}")
    if passed != total:
        for l in out.splitlines():
            if l.startswith("[FAIL]"):
                print(" ", l)
        sys.exit(1)

    if args.write:
        with open(SUMMARY_PATH, "wb") as f:
            f.write(out.encode("utf-8"))
        print(f"WROTE {SUMMARY_PATH} ({len(out.encode('utf-8'))} bytes)")
    if args.check:
        disk = open(SUMMARY_PATH, "rb").read()
        dsha = hashlib.sha256(disk).hexdigest()
        if dsha != sha:
            print(f"CHECK MISMATCH: disk={dsha} vs computed={sha}")
            sys.exit(2)
        print(f"CHECK OK: {SUMMARY_PATH} sha256={dsha}")


if __name__ == "__main__":
    main()
