#!/usr/bin/env python3
"""WSIM-EV32 (R324) static zero-bridge + REA raw cross-verification probe.

Covers WSIM-W28 (R323) handoff items (1)-(2) for docs/evidence/e0340.md (Suppl 22)
and docs/evidence/e0250.md (Suppl 28), plus FUN_6f218eb0 full caller closure and
e0245.md:37/101 + e0340.md:640 refinements.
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
SUMMARY_PATH = "evidence/summaries/ev32-20261214.txt"

RAW_FILES = {
    "a": ("evidence/jobs/ev32b-a-upginherit.json", "evidence/raw/out-20261214010807-ev32b-a-upginherit-k6wd.json"),
    "b": ("evidence/jobs/ev32b-b-vision-cont1.json", "evidence/raw/out-20261214010810-ev32b-b-vision-cont1-1plf.json"),
    "c": ("evidence/jobs/ev32b-c-vision-cont2.json", "evidence/raw/out-20261214010813-ev32b-c-vision-cont2-inv6.json"),
    "d": ("evidence/jobs/ev32b-d-follow.json", "evidence/raw/out-20261214011326-ev32b-d-follow-mb26.json"),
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


def bswap32_model(x):
    return (
        ((x & 0xFF) << 24)
        | (((x >> 8) & 0xFF) << 16)
        | (((x >> 16) & 0xFF) << 8)
        | ((x >> 24) & 0xFF)
    )


def run_probe():
    pe = PE(DLL_PATH)
    lines = []
    checks = []

    def check(label, cond, detail=""):
        status = "PASS" if cond else "FAIL"
        checks.append((label, cond, detail))
        lines.append(f"[{status}] {label}" + (f" :: {detail}" if detail else ""))

    lines.append("# WSIM-EV32 (R324) static zero-bridge + REA raw verification summary")
    lines.append(f"target=Game.dll sha256={pe.sha256}")
    check("GAME_DLL_SHA256", pe.sha256 == EXPECTED_DLL_SHA256, pe.sha256)

    maps = {}
    total_calls = 0
    for k, (jp, rp) in RAW_FILES.items():
        m = load_raw_map(jp, rp)
        maps[k] = m
        total_calls += len(m)
        rsha = hashlib.sha256(open(rp, "rb").read()).hexdigest()
        check(f"RAW_{k}_ZERO_ERR", len(m) > 0, f"calls={len(m)} sha256={rsha[:16]}")
    check("RAW_TOTAL_58_CALLS", total_calls == 58, f"total={total_calls}")

    # =========================================================================
    # A. FUN_6f68f130 upgrade parent inheritance resolver + 4 typed callers
    # =========================================================================
    lines.append("")
    lines.append("## A. FUN_6f68f130 parent inheritance chain + 4 typed query cores")
    info_f130 = maps["a"][("procedure_info", "FUN_6f68f130")]
    check(
        "A1_6f68f130_info",
        info_f130["length"] == 136 and info_f130["basicblock_count"] == 4,
        f"len={info_f130['length']} bb={info_f130['basicblock_count']}",
    )
    ins_f130 = pe.disasm(0x6F68F130, 136)
    calls_f130 = [
        (hex(i.address), i.op_str)
        for i in ins_f130
        if i.mnemonic == "call"
    ]
    check(
        "A2_6f68f130_call_seq",
        [t for _, t in calls_f130]
        == ["0x6f68ed20", "0x6f696110", "0x6f04f110", "0x6f17bd00", "0x6f771125", "0x6f771125"],
        f"calls={calls_f130}",
    )
    check(
        "A3_6f68f130_param1_zero_gate",
        any(i.address == 0x6F68F140 and i.mnemonic == "cmp" and "[ebp + 8], 0" in i.op_str for i in ins_f130)
        and any(i.address == 0x6F68F167 and i.mnemonic == "cmp" and "edi, dword ptr [ebp + 0xc]" in i.op_str for i in ins_f130),
        "param1==0 gate & parent!=id gate",
    )
    callers_f130 = sorted(maps["a"][("procedure_callers", "FUN_6f68f130")])
    e8_f130, e9_f130 = pe.scan_e8_e9(0x6F68F130)
    dw_f130 = pe.scan_dword_le(0x6F68F130)
    check(
        "A4_6f68f130_callers_4_exact",
        callers_f130 == ["0x6f68f400", "0x6f68f690", "0x6f68f920", "0x6f68fbf0"]
        and [hex(x) for x in e8_f130] == ["0x6f68f450", "0x6f68f6e0", "0x6f68f970", "0x6f68fc46"]
        and len(e9_f130) == 0
        and len(dw_f130) == 0,
        f"callers={callers_f130} e8={[hex(x) for x in e8_f130]}",
    )

    # Four typed query cores
    core_specs = [
        ("a", "FUN_6f68f690", 146, 5, "FUN_6f690420", "FUN_6f17bff0"),
        ("a", "FUN_6f68f920", 146, 5, "FUN_6f690d20", "FUN_6f17c1a0"),
        ("d", "FUN_6f68f400", 148, 5, "FUN_6f68ffd0", "FUN_6f17bf30"),
        ("d", "FUN_6f68fbf0", 166, 5, "FUN_6f6910c0", "FUN_6f17c1f0"),
    ]
    for mk, fn, exp_len, exp_bb, custom_fn, slk_fn in core_specs:
        inf = maps[mk][("procedure_info", fn)]
        pc = maps[mk][("procedure_pseudo_code", fn)]
        ok = (
            inf["length"] == exp_len
            and inf["basicblock_count"] == exp_bb
            and "FUN_6f68ed20()" in pc
            and "FUN_6f6995b0(" in pc
            and custom_fn in pc
            and "FUN_6f68f130(" in pc
            and slk_fn in pc
        )
        check(f"A5_core_{fn}", ok, f"len={inf['length']} custom={custom_fn} slk={slk_fn}")

    # =========================================================================
    # B. FUN_6f696110 + FUN_6f68b600 (bswap32) + FUN_6f6cd480 parent lookup
    # =========================================================================
    lines.append("")
    lines.append("## B. FUN_6f696110 parent lookup + FUN_6f68b600 bswap32 + FUN_6f6cd480")
    info_6110 = maps["d"][("procedure_info", "FUN_6f696110")]
    check(
        "B1_6f696110_info",
        info_6110["length"] == 49 and info_6110["basicblock_count"] == 3,
        f"len={info_6110['length']} bb={info_6110['basicblock_count']}",
    )
    ins_6110 = pe.disasm(0x6F696110, 49)
    calls_6110 = [i.op_str for i in ins_6110 if i.mnemonic == "call"]
    check(
        "B2_6f696110_seq",
        calls_6110 == ["0x6f68b600", "0x6f6cd480", "0x6f68b600"]
        and any(i.address == 0x6F696116 and "[esi + 8], 0" in i.op_str for i in ins_6110),
        f"calls={calls_6110}",
    )
    info_b600 = maps["d"][("procedure_info", "FUN_6f68b600")]
    ins_b600 = pe.disasm(0x6F68B600, 42)
    check(
        "B3_6f68b600_bswap32",
        info_b600["length"] == 42
        and info_b600["basicblock_count"] == 1
        and bswap32_model(0x52686D65) == 0x656D6852
        and any(i.address == 0x6F68B60C and "[ebp - 5]" in i.op_str for i in ins_b600)
        and any(i.address == 0x6F68B617 and "[ebp - 1], cl" in i.op_str for i in ins_b600)
        and ins_b600[-1].mnemonic == "ret"
        and ins_b600[-1].op_str == "",
        "42B bswap32(ECX) no-stack-arg ret",
    )
    ins_cd480 = pe.disasm(0x6F6CD480, 58)
    calls_cd480 = [i.op_str for i in ins_cd480 if i.mnemonic == "call"]
    check(
        "B4_6f6cd480_parent_table",
        calls_cd480 == ["0x6f6cb5e0", "0x6f6d57e0"]
        and any(i.address == 0x6F6CD497 and "eax + eax*2" in i.op_str for i in ins_cd480)
        and any(i.address == 0x6F6CD49F and "eax + ecx*8" in i.op_str for i in ins_cd480)
        and pe.read(0x6F6CD4BA, 6) == b"\xcc" * 6,
        "58B 24B-stride [esi+0x1c][idx*24] + fallback 6f6d57e0",
    )

    # =========================================================================
    # C. FUN_6f690420 (int) & FUN_6f690d20 (str) custom readers + FUN_6f6d0260
    # =========================================================================
    lines.append("")
    lines.append("## C. FUN_6f690420 (int) / FUN_6f690d20 (str) custom table readers + FUN_6f6d0260")
    info_0420 = maps["a"][("procedure_info", "FUN_6f690420")]
    info_0d20 = maps["a"][("procedure_info", "FUN_6f690d20")]
    check(
        "C1_0420_0d20_92B_twins",
        info_0420["length"] == 92
        and info_0420["basicblock_count"] == 1
        and info_0d20["length"] == 92
        and info_0d20["basicblock_count"] == 1,
        "both 92B 1bb",
    )
    ins_0420 = pe.disasm(0x6F690420, 92)
    ins_0d20 = pe.disasm(0x6F690D20, 92)
    check(
        "C2_0420_0d20_calls_and_key_layout",
        [i.op_str for i in ins_0420 if i.mnemonic == "call"] == ["0x6f68b600", "0x6f6d0260"]
        and [i.op_str for i in ins_0d20 if i.mnemonic == "call"] == ["0x6f68b600", "0x6f6d02c0"]
        and any(i.address == 0x6F690463 and "[ebp - 8], eax" in i.op_str for i in ins_0420)
        and any(i.address == 0x6F690469 and "[ebp - 0xc], eax" in i.op_str for i in ins_0420)
        and ins_0420[-1].op_str == "0x10"
        and ins_0d20[-1].op_str == "0x10",
        "key={bswap(p1),p2,p4,p3,0} -> 6f6d0260(int)/6f6d02c0(str), ret 0x10",
    )
    c_0420 = sorted(maps["a"][("procedure_callers", "FUN_6f690420")])
    c_0d20 = sorted(maps["a"][("procedure_callers", "FUN_6f690d20")])
    e8_0420, e9_0420 = pe.scan_e8_e9(0x6F690420)
    e8_0d20, e9_0d20 = pe.scan_e8_e9(0x6F690D20)
    check(
        "C3_0420_callers_7_exact",
        c_0420 == ["0x6f68f4a0", "0x6f68f540", "0x6f68f5e0", "0x6f68f690", "0x6f690290", "0x6f690480", "0x6f6904a0"]
        and len(e8_0420) == 7
        and len(e9_0420) == 0,
        f"callers={c_0420}",
    )
    check(
        "C4_0d20_callers_7_exact",
        c_0d20 == ["0x6f68f730", "0x6f68f7d0", "0x6f68f870", "0x6f68f920", "0x6f690b90", "0x6f690d80", "0x6f690da0"]
        and len(e8_0d20) == 7
        and len(e9_0d20) == 0,
        f"callers={c_0d20}",
    )
    info_0260 = maps["d"][("procedure_info", "FUN_6f6d0260")]
    ins_0260 = pe.disasm(0x6F6D0260, 93)
    check(
        "C5_6f6d0260_maxl_special_gate",
        info_0260["length"] == 93
        and info_0260["basicblock_count"] == 7
        and any(i.address == 0x6F6D0276 and "0x6d61786c" in i.op_str for i in ins_0260)
        and any(i.address == 0x6F6D0286 and "eax, 4" in i.op_str for i in ins_0260)
        and any(i.address == 0x6F6D0292 and "eax, 6" in i.op_str for i in ins_0260)
        and any(i.address == 0x6F6D029D and "[eax + 4]" in i.op_str for i in ins_0260)
        and any(i.address == 0x6F6D02A9 and "0x6f6cdf50" in i.op_str for i in ins_0260),
        "93B 7bb: 'maxl'(0x6d61786c) + vt+0x18 in {4,6} -> vt+0x4(*key), else 6f6cdf50",
    )

    # =========================================================================
    # D. FUN_6f24d7b0 / FUN_6f24d8a0 six containers deep bodies
    # =========================================================================
    lines.append("")
    lines.append("## D. FUN_6f24d7b0 / FUN_6f24d8a0 six containers deep bodies")

    # D1: FUN_6f23dd90 & FUN_6f24c020 (56B opposite twins)
    info_dd90 = maps["b"][("procedure_info", "FUN_6f23dd90")]
    info_c020 = maps["b"][("procedure_info", "FUN_6f24c020")]
    ins_dd90 = pe.disasm(0x6F23DD90, 56)
    ins_c020 = pe.disasm(0x6F24C020, 56)
    check(
        "D1_6f23dd90_set_type5_pair",
        info_dd90["length"] == 56
        and info_dd90["basicblock_count"] == 1
        and [i.op_str for i in ins_dd90 if i.mnemonic == "call"]
        == ["0x6f209b80", "0x6f24d8a0", "0x6f1c3330", "0x6f24d7b0"]
        and any(i.address == 0x6F23DDA0 and i.op_str == "5" for i in ins_dd90),
        "56B: set type5(6f209b80) -> d8a0(this) -> d7b0(player(slot))",
    )
    e8_dd90, e9_dd90 = pe.scan_e8_e9(0x6F23DD90)
    dw_dd90 = pe.scan_dword_le(0x6F23DD90)
    check(
        "D2_6f23dd90_callers_2_funcs_3_sites",
        sorted(maps["b"][("procedure_callers", "FUN_6f23dd90")]) == ["0x6f1ca1e0", "0x6f280690"]
        and [hex(x) for x in e8_dd90] == ["0x6f1ca525", "0x6f280e36", "0x6f280e43"]
        and len(e9_dd90) == 0
        and len(dw_dd90) == 0,
        f"e8={[hex(x) for x in e8_dd90]}",
    )

    check(
        "D3_6f24c020_clear_type5_twin",
        info_c020["length"] == 56
        and info_c020["basicblock_count"] == 1
        and [i.op_str for i in ins_c020 if i.mnemonic == "call"]
        == ["0x6f226de0", "0x6f24d8a0", "0x6f1c3330", "0x6f24d7b0"]
        and any(i.address == 0x6F24C030 and i.op_str == "5" for i in ins_c020),
        "56B: clear type5(6f226de0) -> d8a0(this) -> d7b0(player(slot))",
    )
    e8_c020, e9_c020 = pe.scan_e8_e9(0x6F24C020)
    dw_c020 = pe.scan_dword_le(0x6F24C020)
    check(
        "D4_6f24c020_3chan_zero_ref",
        maps["b"][("procedure_callers", "FUN_6f24c020")] == []
        and maps["d"][("xrefs", "0x6f24c020")] == []
        and len(e8_c020) == 0
        and len(e9_c020) == 0
        and len(dw_c020) == 0,
        "3-channel closed negative: REA callers/xrefs=[] + E8/E9=0 + PE dword=0",
    )

    # D5-D6: FUN_6f1c1020 (21B setter + 3-channel zero-ref)
    info_1020 = maps["b"][("procedure_info", "FUN_6f1c1020")]
    ins_1020 = pe.disasm(0x6F1C1020, 21)
    e8_1020, e9_1020 = pe.scan_e8_e9(0x6F1C1020)
    dw_1020 = pe.scan_dword_le(0x6F1C1020)
    check(
        "D5_6f1c1020_setter_21B",
        info_1020["length"] == 21
        and info_1020["basicblock_count"] == 1
        and any(i.address == 0x6F1C1026 and "[ecx + 0x268], eax" in i.op_str for i in ins_1020)
        and [i.op_str for i in ins_1020 if i.mnemonic == "call"] == ["0x6f24d8a0"],
        "21B: [this+0x268]=param1 -> call 6f24d8a0, ret 4",
    )
    check(
        "D6_6f1c1020_3chan_zero_ref",
        maps["b"][("procedure_callers", "FUN_6f1c1020")] == []
        and maps["d"][("xrefs", "0x6f1c1020")] == []
        and len(e8_1020) == 0
        and len(e9_1020) == 0
        and len(dw_1020) == 0,
        "3-channel closed negative: inlined at 6f280340 & 6f1ca1e0",
    )

    # D7-D8: FUN_6f251000 action 0x50 SetAlliance handler
    e8_51000, e9_51000 = pe.scan_e8_e9(0x6F251000)
    dw_51000 = pe.scan_dword_le(0x6F251000)
    xrefs_51000 = sorted(maps["c"][("xrefs", "0x6f251000")])
    r_reg = maps["d"][("resolve_containing_procedure", "0x6f253652")]["procedure"]
    r_unreg = maps["d"][("resolve_containing_procedure", "0x6f2537d4")]["procedure"]
    ins_reg = pe.disasm(0x6F253650, 16)
    ins_unreg = pe.disasm(0x6F2537D0, 18)
    check(
        "D7_6f251000_action_0x50_reg_unreg",
        maps["c"][("procedure_callers", "FUN_6f251000")] == []
        and xrefs_51000 == ["0x6f253652", "0x6f2537d4"]
        and len(e8_51000) == 0
        and len(e9_51000) == 0
        and [(n, hex(v)) for n, v in dw_51000] == [(".text", "0x6f253653"), (".text", "0x6f2537d5")]
        and r_reg["address"] == "0x6f253650"
        and r_unreg["address"] == "0x6f2537d0",
        "reg=6f253650(0x6f253652) unreg=6f2537d0(0x6f2537d4)",
    )
    check(
        "D8_6f251000_opcode_0x50_bytes",
        any(i.address == 0x6F253657 and i.op_str == "cl, 0x50" for i in ins_reg)
        and any(i.address == 0x6F253659 and i.op_str == "0x6f30f9e0" for i in ins_reg)
        and any(i.address == 0x6F2537D9 and i.op_str == "cl, 0x50" for i in ins_unreg)
        and any(i.address == 0x6F2537DB and i.op_str == "0x6f30ed60" for i in ins_unreg),
        "cl=0x50 SetAlliance -> 6f30f9e0(reg)/6f30ed60(unreg)",
    )

    # D9: FUN_6f280340 (823B, caller 6f2848d0, +0xF0 observer -> [+0x268]=5 -> d8a0)
    info_80340 = maps["c"][("procedure_info", "FUN_6f280340")]
    e8_80340, e9_80340 = pe.scan_e8_e9(0x6F280340)
    dw_80340 = pe.scan_dword_le(0x6F280340)
    ins_80423 = pe.disasm(0x6F280423, 0x2D)
    check(
        "D9_6f280340_info_and_caller",
        info_80340["length"] == 823
        and info_80340["basicblock_count"] == 28
        and len(info_80340["body"]["ranges"]) == 4
        and maps["c"][("procedure_callers", "FUN_6f280340")] == ["0x6f2848d0"]
        and [hex(x) for x in e8_80340] == ["0x6f284a74"]
        and len(e9_80340) == 0
        and len(dw_80340) == 0,
        "823B 28bb 4-range, sole caller 0x6f284a74 in FUN_6f2848d0",
    )
    check(
        "D10_6f280340_obs_f0_to_268_5_d8a0",
        any(i.address == 0x6F28042A and "[edi + 0xf0]" in i.op_str for i in ins_80423)
        and any(i.address == 0x6F28043B and "[edi + 0x268], 5" in i.op_str for i in ins_80423)
        and any(i.address == 0x6F280445 and i.op_str == "0x6f24d8a0" for i in ins_80423),
        "player+0xF0(OBSERVER) != 0 -> [player+0x268]=5 -> call 6f24d8a0",
    )

    # D11-D12: FUN_6f1ca1e0 (1265B, 63bb, CGameWar3 init, neutral[12..15] +0x268=4 -> d8a0)
    info_ca1e0 = maps["b"][("procedure_info", "FUN_6f1ca1e0")]
    ins_ca5f0 = pe.disasm(0x6F1CA5F0, 0x68)
    check(
        "D11_6f1ca1e0_info_and_callers",
        info_ca1e0["length"] == 1265
        and info_ca1e0["basicblock_count"] == 63
        and len(info_ca1e0["body"]["ranges"]) == 2
        and sorted(maps["b"][("procedure_callers", "FUN_6f1ca1e0")])
        == ["0x6f1c60a0", "0x6f281330", "0x6f282fc0", "0x6f2c3160"],
        "1265B 63bb 2-range, callers={6f1c60a0,6f281330,6f282fc0,6f2c3160}",
    )
    check(
        "D12_6f1ca1e0_neutral4_268_4_d8a0",
        any(i.address == 0x6F1CA5F6 and "[edi + 0x88]" in i.op_str for i in ins_ca5f0)
        and any(i.address == 0x6F1CA62F and "ebx, 4" in i.op_str for i in ins_ca5f0)
        and any(i.address == 0x6F1CA636 and "[ecx + 0x268], 4" in i.op_str for i in ins_ca5f0)
        and any(i.address == 0x6F1CA640 and i.op_str == "0x6f24d8a0" for i in ins_ca5f0)
        and any(i.address == 0x6F1CA64A and "[eax + 0x270], 1" in i.op_str for i in ins_ca5f0),
        "neutral[12..15](@+0x88,count=4): [+0x268]=4 -> call 6f24d8a0 -> [+0x270]=1",
    )

    # =========================================================================
    # E. FUN_6f218eb0 full caller closure + e0245.md:37/101 erratum verification
    # =========================================================================
    lines.append("")
    lines.append("## E. FUN_6f218eb0 full caller closure + e0245.md:37/101 erratum & d8a0 semantics")
    info_8eb0 = maps["c"][("procedure_info", "FUN_6f218eb0")]
    callers_8eb0 = sorted(maps["c"][("procedure_callers", "FUN_6f218eb0")])
    xrefs_8eb0 = sorted(maps["c"][("xrefs", "0x6f218eb0")])
    e8_8eb0, e9_8eb0 = pe.scan_e8_e9(0x6F218EB0)
    dw_8eb0 = pe.scan_dword_le(0x6F218EB0)
    ins_8eb0 = pe.disasm(0x6F218EB0, 36)
    check(
        "E1_6f218eb0_info_and_c8_slot",
        info_8eb0["length"] == 36
        and info_8eb0["basicblock_count"] == 1
        and any(i.address == 0x6F218EB3 and i.op_str == "ecx, 0xc8" for i in ins_8eb0)
        and [i.op_str for i in ins_8eb0 if i.mnemonic == "call"] == ["0x6f039860"],
        "36B 1bb: ADD ECX,0xC8 (type9 SHARED_VISION_FORCED) -> bit test",
    )
    check(
        "E2_6f218eb0_callers_4_closed",
        callers_8eb0 == ["0x6f24d7b0", "0x6f64c5a0", "0x6f6527b0", "0x6f65aa20"]
        and xrefs_8eb0 == ["0x6f24d827", "0x6f64c5ce", "0x6f652803", "0x6f65aa7b"]
        and [hex(x) for x in e8_8eb0] == xrefs_8eb0
        and len(e9_8eb0) == 0
        and len(dw_8eb0) == 0,
        f"exact 4 callers/sites={xrefs_8eb0}",
    )
    ins_d7b0 = pe.disasm(0x6F24D7B0, 0x90)
    check(
        "E3_6f24d7b0_real_observer_at_f0",
        any(i.address == 0x6F24D7C1 and "[ebx + 0xf0]" in i.op_str for i in ins_d7b0)
        and any(i.address == 0x6F24D7DD and "[ebx + 0x2e0], 0xfff" in i.op_str for i in ins_d7b0)
        and any(i.address == 0x6F24D807 and "[eax + 0x88]" in i.op_str for i in ins_d7b0)
        and any(i.address == 0x6F24D827 and i.op_str == "0x6f218eb0" for i in ins_d7b0),
        "observer gate=[+0xF0]->0xfff; loop=+0x88(type5) OR 6f218eb0(+0xC8 type9)",
    )
    ins_d8a0 = pe.disasm(0x6F24D8A0, 0x85)
    check(
        "E4_6f24d8a0_shared_vision_all_268_nonzero",
        any(i.address == 0x6F24D8BE and "[ecx + 0x88]" in i.op_str for i in ins_d8a0)
        and any(i.address == 0x6F24D8CF and i.op_str == "0x6f215590" for i in ins_d8a0)
        and any(i.address == 0x6F24D8F6 and "[eax + 0x268], ebx" in i.op_str for i in ins_d8a0)
        and any(i.address == 0x6F24D911 and "[eax + 0x20], 2" in i.op_str for i in ins_d8a0)
        and any(i.address == 0x6F24D91F and "[eax + 0x20], 0xfffffffd" in i.op_str for i in ins_d8a0),
        "all 0..11 in (type5|type9) have [+0x268]!=0 -> [+0x20]|=2 else &=~2",
    )

    passed = sum(1 for _, c, _ in checks if c)
    total = len(checks)
    lines.append("")
    lines.append(f"SUMMARY: {passed}/{total} PASS")
    return "\n".join(lines) + "\n", passed == total, passed, total


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    text, ok, passed, total = run_probe()
    data = text.encode("utf-8")
    digest = hashlib.sha256(data).hexdigest()
    print(f"PROBE: {passed}/{total} PASS sha256={digest}")
    if not ok:
        for line in text.splitlines():
            if line.startswith("[FAIL]"):
                print(line)
        sys.exit(1)
    if args.write:
        with open(SUMMARY_PATH, "wb") as f:
            f.write(data)
        print(f"WROTE {SUMMARY_PATH} ({len(data)} bytes)")
    if args.check:
        disk = open(SUMMARY_PATH, "rb").read()
        disk_sha = hashlib.sha256(disk).hexdigest()
        if disk != data:
            print(f"CHECK MISMATCH: disk={disk_sha} vs live={digest}")
            sys.exit(2)
        print(f"CHECK OK: {SUMMARY_PATH} sha256={disk_sha}")


if __name__ == "__main__":
    main()
