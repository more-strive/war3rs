# -*- coding: utf-8 -*-
"""
probe_e0330_ai_natives_static.py — E-0330 (AI1-EV) pure zero-bridge static probe
for War3 1.27 Game.dll AI script domain:
  - Q1: Mechanical alignment with crates/war3/tests/native_coverage_audit_e0211.rs::family()
        (6 AI entry/difficulty + 124 AI-only = 130 AI natives), effective MPQ Scripts\\common.ai,
        and Game.dll's true runtime AI registrar (0x6f892dc0) vs syntax-checker stub block
        (0x6f6f5d00 -> 0x6f70a0c0), closing E-0211 unresolved #6.
  - Q2-Q4: Structural disassembly checks across all 130 handlers + core CAiPlayer/CAiThread/
        CAiCaptain methods, flag bitmasks, 12-slot LIFO command stack, 6-slot thread scheduler,
        morph-alias table, race-aware TownWithMine, and Readiness formula.
Read-only on disk binaries/MPQ/source; zero REA jobs, zero War3.exe launch.
"""
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import capstone  # noqa: E402
from zero_disasm_cs import sections, va2off  # noqa: E402
import probe_e0130_mpq_effective as mpq_eff  # noqa: E402

WAR3_EXE = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")
GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
CORPUS_DIR = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
NATIVE_TABLE_RS = os.path.join(REPO, "crates", "war3", "src", "jass", "native_table.rs")

EXPECTED_WAR3_SHA256 = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_COMMON_AI_SHA256 = "29f51929ff3c09988a77748dbefea319b72b32bf4bb1a5f6997760a621454818"

JASS_REGISTER_NATIVE = 0x6F7E3710
STUB_HANDLER = 0x6F70A0C0
MAIN_REG_RANGE = (0x6F1E9A50, 0x6F1EF600)
SYNTAX_REG_RANGE = (0x6F6F5D00, 0x6F6FC280)
TRUE_AI_REG_RANGE = (0x6F892DC0, 0x6F893800)


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while True:
            chunk = f.read(1 << 20)
            if not chunk:
                break
            h.update(chunk)
    return h.hexdigest()


class PE:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        self.base, self.secs = sections(self.data)
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        tsec = [s for s in self.secs if s[0] == ".text"][0]
        self.tva, self.traw, self.tsz = tsec[1], tsec[3], tsec[4]
        self.tbytes = self.data[self.traw:self.traw + self.tsz]

    def off(self, va):
        return va2off(self.secs, va)

    def raw_bytes(self, va, n):
        o = self.off(va)
        return self.data[o:o + n]

    def cstr(self, va, n=256):
        o = self.off(va)
        return self.data[o:o + n].split(b"\0", 1)[0].decode("ascii", "replace")

    def dis(self, va, maxbytes=0x200):
        o = self.off(va)
        out = []
        for ins in self.md.disasm(self.data[o:o + maxbytes], va):
            if ins.mnemonic == "int3":
                break
            out.append((ins.address, f"{ins.mnemonic} {ins.op_str}".strip()))
        return out

    def find_callers(self, target):
        hits = []
        tb = self.tbytes
        for i in range(self.tsz - 5):
            b = tb[i]
            if b in (0xE8, 0xE9):
                va = self.tva + i
                rel = struct.unpack_from("<i", tb, i + 1)[0]
                if va + 5 + rel == target:
                    hits.append((va, "call" if b == 0xE8 else "jmp"))
        return hits


def parse_native_table_rs(path):
    txt = open(path, encoding="utf-8").read()
    pat = re.compile(
        r'n\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*(0x[0-9a-fA-F_]+)\s*,\s*(true|false)\s*,?\s*\)',
        re.S,
    )
    rows = []
    for m in pat.finditer(txt):
        rows.append((m.group(1), m.group(2), int(m.group(3).replace("_", ""), 16), m.group(4) == "true"))
    return rows


def decode_reg_block(pe, start_va, end_va):
    """Linearly decode `push sig; mov edx, name; mov ecx, fn; call 0x6f7e3710` triples."""
    o = pe.off(start_va)
    out = []
    fn = name_va = sig_va = None
    for ins in pe.md.disasm(pe.data[o:o + (end_va - start_va)], start_va):
        s = f"{ins.mnemonic} {ins.op_str}".strip()
        m_ecx = re.match(r"mov ecx, (0x[0-9a-f]+)", s)
        m_edx = re.match(r"mov edx, (0x[0-9a-f]+)", s)
        m_push = re.match(r"push (0x[0-9a-f]+)", s)
        if m_ecx:
            fn = int(m_ecx.group(1), 16)
        elif m_edx:
            name_va = int(m_edx.group(1), 16)
        elif m_push:
            sig_va = int(m_push.group(1), 16)
        elif s == f"call 0x{JASS_REGISTER_NATIVE:08x}":
            assert fn and name_va and sig_va, f"Failed decode at 0x{ins.address:08x}"
            out.append((ins.address, fn, pe.cstr(name_va), pe.cstr(sig_va)))
            fn = name_va = sig_va = None
    return out


def main():
    passed = 0
    failed = 0

    def chk(cond, msg):
        nonlocal passed, failed
        if cond:
            passed += 1
            print(f"[PASS] {msg}")
        else:
            failed += 1
            print(f"[FAIL] {msg}")

    print("# E-0330 (AI1-EV) AI Script Domain Static Evidence Probe")
    w_sha = sha256_file(WAR3_EXE)
    g_sha = sha256_file(GAME_DLL)
    print(f"War3.exe sha256 = {w_sha}")
    print(f"Game.dll sha256 = {g_sha}")
    chk(w_sha == EXPECTED_WAR3_SHA256, "War3.exe SHA-256 matches corpus baseline")
    chk(g_sha == EXPECTED_GAME_SHA256, "Game.dll SHA-256 matches corpus baseline")

    pe = PE(GAME_DLL)

    # ---- Q1: Native table alignment + 3 registrar blocks + MPQ common.ai ----
    print("\n## Q1: Native Table Alignment, True AI Registrar (0x6f892dc0) & MPQ Scripts\\common.ai")
    nt_rows = parse_native_table_rs(NATIVE_TABLE_RS)
    chk(len(nt_rows) == 1291, f"native_table.rs parsed count == 1291 (got {len(nt_rows)})")

    # Exact reproduction of native_coverage_audit_e0211.rs::family(name, ai_only)
    ai_only_nt = [(n, s, va) for n, s, va, ai in nt_rows if ai]
    ai_entry_nt = [(n, s, va) for n, s, va, ai in nt_rows if (not ai) and ("AI" in n)]
    chk(len(ai_entry_nt) == 6, f"family() AI entry/difficulty count == 6 (got {len(ai_entry_nt)})")
    chk(len(ai_only_nt) == 124, f"family() AI-only count == 124 (got {len(ai_only_nt)})")
    expected_entry_names = [
        "CommandAI", "ConvertAIDifficulty", "GetAIDifficulty",
        "PauseCompAI", "StartCampaignAI", "StartMeleeAI",
    ]
    chk(sorted(x[0] for x in ai_entry_nt) == expected_entry_names,
        f"AI entry 6 exact names == {expected_entry_names}")

    # All direct callers of JassRegisterNative (0x6f7e3710)
    callers = [va for va, k in pe.find_callers(JASS_REGISTER_NATIVE) if k == "call"]
    main_sites = [va for va in callers if MAIN_REG_RANGE[0] <= va < MAIN_REG_RANGE[1]]
    syn_sites = [va for va in callers if SYNTAX_REG_RANGE[0] <= va < SYNTAX_REG_RANGE[1]]
    ai_sites = [va for va in callers if TRUE_AI_REG_RANGE[0] <= va < TRUE_AI_REG_RANGE[1]]
    other_sites = [va for va in callers if va not in set(main_sites) | set(syn_sites) | set(ai_sites)]
    chk(len(callers) == 2582 and len(other_sites) == 0,
        f"JassRegisterNative (0x6f7e3710) total callers == 2582 across exactly 3 blocks "
        f"(main={len(main_sites)}, syntax={len(syn_sites)}, true_ai={len(ai_sites)}, other={len(other_sites)})")
    chk(len(main_sites) == 1167, "Main registrar 0x6f1e9a50 has 1167 natives")
    chk(len(syn_sites) == 1291, "Syntax-checker registrar 0x6f6f5d00 has 1291 natives")
    chk(len(ai_sites) == 124, "True runtime AI registrar 0x6f892dc0 has 124 natives")

    # Verify syntax-checker block is 100% bound to stub 0x6f70a0c0 (xor eax,eax; ret)
    stub_bytes = pe.raw_bytes(STUB_HANDLER, 3)
    chk(stub_bytes == b"\x33\xc0\xc3", f"Stub 0x6f70a0c0 bytes == 33 c0 c3 (xor eax,eax; ret), got {stub_bytes.hex()}")
    syn_decoded = decode_reg_block(pe, SYNTAX_REG_RANGE[0], SYNTAX_REG_RANGE[1])
    syn_stubs = sum(1 for _, fn, _, _ in syn_decoded if fn == STUB_HANDLER)
    chk(syn_stubs == 1291, f"Syntax-checker 0x6f6f5d00 binds 1291/1291 to stub 0x6f70a0c0 (got {syn_stubs})")

    # Decode true runtime AI registrar 0x6f892dc0
    ai_decoded = decode_reg_block(pe, TRUE_AI_REG_RANGE[0], TRUE_AI_REG_RANGE[1])
    ai_stubs = sum(1 for _, fn, _, _ in ai_decoded if fn == STUB_HANDLER)
    chk(ai_stubs == 0, f"True runtime AI registrar 0x6f892dc0 has 0 stubs (got {ai_stubs})")

    # Verify startup call chain: 0x6f1c9465 -> 0x6f892d80 -> 0x6f892d90 (7 RTTI 4CCs) + jmp 0x6f892dc0
    c_2d80 = pe.find_callers(0x6F892D80)
    d_2d80 = [t for _, t in pe.dis(0x6F892D80, 0x20)]
    d_2d90 = [t for _, t in pe.dis(0x6F892D90, 0x40)]
    chk(c_2d80 == [(0x6F1C9465, "call")], f"0x6f892d80 sole caller == 0x6f1c9465 (got {c_2d80})")
    chk("call 0x6f892d90" in d_2d80 and "jmp 0x6f892dc0" in d_2d80,
        f"0x6f892d80 calls 0x6f892d90 (RTTI) then tail-jmps 0x6f892dc0")

    rtti_expected = [
        (0x6F89E900, 0x41492D31, "AI-1"),
        (0x6F8A33F0, 0x41492D55, "AI-U"),
        (0x6F89E940, 0x41497473, "AIts"),
        (0x6F89E920, 0x41496373, "AIcs"),
        (0x6F892D40, 0x41496770, "AIgp"),
        (0x6F8AA500, 0x41492D43, "AI-C"),
        (0x6F892D60, 0x41497472, "AItr"),
    ]
    rtti_ok = True
    for fva, fourcc, tag in rtti_expected:
        ins_txt = " | ".join(t for _, t in pe.dis(fva, 0x20))
        invoked = (f"call 0x{fva:08x}" in d_2d90) or (f"jmp 0x{fva:08x}" in d_2d90)
        if not invoked or f"mov ecx, 0x{fourcc:08x}" not in ins_txt:
            rtti_ok = False
    chk(rtti_ok, "0x6f892d90 registers all 7 AI agent RTTI 4CCs (AI-1/AI-U/AIts/AIcs/AIgp/AI-C/AItr)")

    # Cross-check 124 names & signatures against native_table.rs
    nt_ai_map = {n: s for n, s, _ in ai_only_nt}
    dll_ai_map = {n: (fn, s, reg) for reg, fn, n, s in ai_decoded}
    chk(set(nt_ai_map) == set(dll_ai_map), "124 AI-only names match 100% between native_table.rs and 0x6f892dc0")
    sig_mismatch = [n for n in nt_ai_map if nt_ai_map[n] != dll_ai_map[n][1]]
    chk(len(sig_mismatch) == 0, f"124 AI-only signatures match 100% (mismatches={sig_mismatch})")

    # Extract effective Scripts\common.ai from MPQ chain
    eff_mpq = eff_bytes = eff_sha = None
    mpq_chain_hits = []
    for mpq_name, prio in mpq_eff.CHAIN:
        p = os.path.join(CORPUS_DIR, mpq_name)
        if not os.path.exists(p):
            continue
        arch = mpq_eff.Arch(mpq_name, prio, p)
        res = arch.read_file(b"Scripts\\common.ai")
        arch.close()
        if res is not None and res[0] is not None:
            b = res[0]
            h = hashlib.sha256(b).hexdigest()
            mpq_chain_hits.append((mpq_name, prio, len(b), h))
            if eff_bytes is None:
                eff_mpq, eff_bytes, eff_sha = mpq_name, b, h
    chk(eff_mpq == "War3Patch.mpq" and len(eff_bytes) == 98429 and eff_sha == EXPECTED_COMMON_AI_SHA256,
        f"Effective Scripts\\common.ai == War3Patch.mpq (98429 B, sha256={eff_sha})")
    text_ai = eff_bytes.decode("utf-8", errors="replace")
    ca_natives = re.findall(r"^\s*native\s+(\w+)\s+takes\s+(.*?)\s+returns\s+(\S+)", text_ai, re.M)
    ca_funcs = re.findall(r"^\s*function\s+(\w+)\s+takes\s+(.*?)\s+returns\s+(\S+)", text_ai, re.M)
    ca_names = {x[0] for x in ca_natives}
    chk(len(ca_natives) == 123 and len(ca_funcs) == 120,
        f"Scripts\\common.ai declares 123 natives and 120 JASS helper functions (got {len(ca_natives)}/{len(ca_funcs)})")
    chk(ca_names.issubset(set(dll_ai_map)) and (set(dll_ai_map) - ca_names) == {"DebugBreak"},
        "common.ai natives subset 0x6f892dc0; sole unregistered-in-common.ai native == DebugBreak")
    chk("SetBuildAll" in {x[0] for x in ca_funcs},
        "SetBuildAll confirmed as common.ai JASS helper function (not a C++ native)")

    # Deterministic SHA-1 fingerprints
    entry_canon = "\n".join(f"{n}|0x{va:08x}|{s}" for n, s, va in sorted(ai_entry_nt))
    ai124_canon = "\n".join(
        f"{n}|0x{dll_ai_map[n][0]:08x}|0x{dll_ai_map[n][2]:08x}|{dll_ai_map[n][1]}"
        for n in sorted(dll_ai_map)
    )
    all130_canon = entry_canon + "\n" + ai124_canon
    sha1_entry6 = hashlib.sha1(entry_canon.encode("utf-8")).hexdigest()
    sha1_ai124 = hashlib.sha1(ai124_canon.encode("utf-8")).hexdigest()
    sha1_all130 = hashlib.sha1(all130_canon.encode("utf-8")).hexdigest()
    print(f"SHA1(AI_ENTRY_6)  = {sha1_entry6}")
    print(f"SHA1(AI_ONLY_124) = {sha1_ai124}")
    print(f"SHA1(AI_ALL_130)  = {sha1_all130}")

    # ---- Q2-Q4: Structural binary invariants ----
    print("\n## Q2-Q4: Structural Invariants Across All 130 AI Natives & Core Internals")

    # 8 single-byte ret debug/display stubs + 2 xor eax,eax; ret stubs
    ret_stubs = [
        ("DebugBreak", 0x6F88E5B0), ("DebugFI", 0x6F88E5C0), ("DebugS", 0x6F88E5D0),
        ("DebugUnitID", 0x6F88E5E0), ("DisplayText", 0x6F88E780), ("DisplayTextI", 0x6F88E790),
        ("DisplayTextII", 0x6F88E7A0), ("DisplayTextIII", 0x6F88E7B0),
    ]
    chk(all(pe.raw_bytes(va, 1) == b"\xc3" for _, va in ret_stubs),
        "All 8 Debug*/DisplayText* natives are single-byte 0xC3 (ret) no-ops")
    chk(pe.raw_bytes(0x6F88E7C0, 3) == b"\x33\xc0\xc3" and pe.raw_bytes(0x6F88FB90, 3) == b"\x33\xc0\xc3",
        "DoAiScriptDebug (0x6f88e7c0) & GetEnemyPower (0x6f88fb90) are hardcoded xor eax,eax; ret (0)")

    # StartMeleeAI vs StartCampaignAI C++ equivalence
    d_5040 = [t for _, t in pe.dis(0x6F895040, 0x40)]
    chk("call 0x6f8a0b00" in d_5040 and d_5040[-1] == "ret 4" and not any("ebp" in t or "esp" in t for t in d_5040),
        "AI_StartScript (0x6f895040) ignores stack is_melee flag and ret 4 (StartMeleeAI == StartCampaignAI in C++)")

    # 3-file compile unit in CAiPlayer_StartScript (0x6f8a0b00)
    d_0b00 = " | ".join(t for _, t in pe.dis(0x6F8A0B00, 0x100))
    chk("push 0x6f966490" in d_0b00 and "push 0x6fa55bb4" in d_0b00 and "call 0x6f7eacd0" in d_0b00
        and "call 0x6f7e3100" in d_0b00 and "call 0x6f89dc10" in d_0b00,
        "CAiPlayer_StartScript (0x6f8a0b00) compiles {common.j, common.ai, script}, creates VM (+0x24c), starts main thread")

    # 6-slot AI thread pool + 300,000 op-limit + pause gate + 12-slot LIFO command stack
    d_dc10 = " | ".join(t for _, t in pe.dis(0x6F89DC10, 0x70))
    d_0960 = " | ".join(t for _, t in pe.dis(0x6F890960, 0x110))
    d_24a0 = " | ".join(t for _, t in pe.dis(0x6F8924A0, 0x70))
    d_c990 = " | ".join(t for _, t in pe.dis(0x6F89C990, 0x40))
    chk("lea esi, [eax + 0x254]" in d_dc10 and "cmp ebx, 6" in d_dc10,
        "CAiPlayer_StartThread (0x6f89dc10) enforces max 6 thread slots at +0x254 (stride 0x0c)")
    chk("push 0x493e0" in d_0960 and "mov edx, 0x6f96fbe0" in d_0960 and "call 0x6f892360" in d_0960,
        "CAiThread_Run (0x6f890960) runs 'main'/code with op_limit=300000 (0x493e0), reschedules timer on yield/sleep")
    chk("cmp dword ptr [eax + 8], 0xd01bf" in d_24a0 and "cmp dword ptr [eax + 0x1d8], 0" in d_24a0,
        "CAiThread_OnTimer (0x6f8924a0) handles 0xd01bf and checks pause_count ([+0x1d8] != 0 -> retry 1.0s)")
    chk("cmp edx, 0xc" in d_c990 and "+ 0x1e4]" in d_c990 and "+ 0x218]" in d_c990 and "inc dword ptr [ecx + 0x1dc]" in d_c990,
        "CAiPlayer_PushCommand (0x6f89c990) is 12-slot (0x0c) LIFO stack (+0x1dc count, +0x1e4 cmds, +0x218 datas)")

    # SetUpgrade always returns 0
    d_4cd0 = [t for _, t in pe.dis(0x6F894CD0, 0x40)]
    chk(d_4cd0.count("xor eax, eax") == 3 and "call 0x6f8a10b0" in d_4cd0
        and d_4cd0[-3:] == ["xor eax, eax", "pop ebp", "ret"],
        "SetUpgrade (0x6f894cd0) calls CAiPlayer_AddUpgrade (0x6f8a10b0) then unconditionally returns 0 (false)")

    # 5 morph-alias pairs in CAiPlayer_AddWaveUnits (0x6f898450)
    d_8450 = " | ".join(t for _, t in pe.dis(0x6F898450, 0x70))
    morph_imms = ["0x6f68756e", "0x6f74626b", "0x65646f63", "0x6564636d", "0x6564746d",
                  "0x6f737077", "0x6f73706d", "0x75676172", "0x7567726d"]
    chk(all(x in d_8450 for x in morph_imms),
        "CAiPlayer_AddWaveUnits (0x6f898450) encodes 5 morph-alias pairs (edoc/edcm, edot/edtm, ohun/otbk, ospw/ospm, ugar/ugrm)")

    # CaptainReadiness ignores arg2 ([ebp+0xc])
    d_a1d0 = " | ".join(t for _, t in pe.dis(0x6F8AA1D0, 0x330))
    chk("cmp dword ptr [ebp + 8], 0" in d_a1d0 and "[ebp + 0xc]" not in d_a1d0 and "imul edx, eax, 0x190" in d_a1d0,
        "CAiCaptain_Readiness (0x6f8aa1d0) uses 400.0 missing-unit penalty and checks only [ebp+8] (ignores arg2 mana flag)")

    # IsTowered radius=1200.0 (0x4b0) and threshold >= 2
    d_12e0 = " | ".join(t for _, t in pe.dis(0x6F8912E0, 0xF0))
    d_1a90 = " | ".join(t for _, t in pe.dis(0x6F001A90, 0x10))
    chk("cmp dword ptr [0x6fbf185c], 2" in d_12e0 and "mov edx, 0x4b0" in d_1a90,
        "IsTowered (0x6f8912e0) checks attack-capable buildings within 1200.0 (0x4b0) with threshold >= 2")

    # Complete AI flag bitmask table (+0x2d0)
    flag_specs = [
        ("SetNewHeroes", 0x6F894880, "0x4"),
        ("SetHeroesFlee", 0x6F894710, "0x8"),
        ("SetUnitsFlee", 0x6F894C70, "0x10"),
        ("SetGroupsFlee", 0x6F894510, "0x20"),
        ("SetSlowChopping", 0x6F894A70, "0x40"),
        ("SetCaptainChanges", 0x6F8942A0, "0x80"),
        ("GroupTimedLife", 0x6F890A90, "0x100"),
        ("SetTargetHeroes_inner", 0x6F8A0CD0, "0x200"),
        ("SetHeroesTakeItems", 0x6F8947A0, "0x400"),
        ("SetPeonsRepair", 0x6F8948E0, "0x800"),
        ("SetIgnoreInjured", 0x6F8947E0, "0x1000"),
        ("SetWatchMegaTargets", 0x6F894D10, "0x2000"),
        ("SetCampaignMode_inner", 0x6F89FBD0, "0x4000"),
        ("SetRandomPaths", 0x6F8949B0, "0x80000"),
        ("SetDefendPlayer", 0x6F894360, "0x200000"),
        ("SetHeroesBuyItems", 0x6F8946D0, "0x400000"),
    ]
    flags_ok = True
    for fname, fva, bit_hex in flag_specs:
        txt = " | ".join(t for _, t in pe.dis(fva, 0x80))
        bit_short = hex(int(bit_hex, 16))
        bit_dec = str(int(bit_hex, 16))
        if f"+ 0x2d0], {bit_short}" not in txt and f"+ 0x2d0], {bit_dec}" not in txt:
            flags_ok = False
            print(f"  [DEBUG] flag mismatch {fname} @ 0x{fva:08x}: expected {bit_short}")
    chk(flags_ok, f"All 16 CAiPlayer +0x2d0 flag setters verified against exact bitmasks")

    # Emit canonical tables for archival reproducibility
    print("\n## Canonical AI Entry / Difficulty Table (6 natives)")
    for idx, (n, s, va) in enumerate(sorted(ai_entry_nt), 1):
        print(f"  E{idx:02d} 0x{va:08x} {n:24s} {s}")

    print("\n## Canonical AI-Only Runtime Table (124 natives from 0x6f892dc0)")
    for idx, (reg, fn, n, s) in enumerate(ai_decoded, 1):
        decl = "common.ai" if n in ca_names else "ENGINE_ONLY"
        print(f"  A{idx:03d} reg=0x{reg:08x} fn=0x{fn:08x} {n:24s} {s:18s} [{decl}]")

    print(f"\nSUMMARY: PASS={passed} FAIL={failed}")
    sys.exit(0 if failed == 0 else 1)


if __name__ == "__main__":
    main()
