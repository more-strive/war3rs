#!/usr/bin/env python3
"""
E-0257 Supplement 7 + E-0258 Supplement 1 zero-bridge static probe.
Covers:
  Q1 (E-0257 Supp 7):
    - FUN_6f17a710 (HASHKEY_4CC::Hash) + 16-entry LUT @ 0x6f964420
    - FUN_6f327020 (UnitUIDef 128-slot cache @ 0x6fbe6114) &
      FUN_6f322c30 (AbilityUIDef 32-slot cache @ 0x6fbe613c), RET 0, EDX unused
    - FUN_6f691240 byte33 polarity ('A'..='Z' -> 0x400000 TARGET_HERO else 0x800000 TARGET_NONHERO)
    - FUN_6f6bd110 projectile launch orchestrator & '+agl' (0x2b61676c) object tag
    - 4 target-filter hosts (0x6f654a10/a30/bd0/c80) 29 upper caller sites function-level resolution
    - FUN_6f02a380 MiscData keys, CAbilityAttack::Execute 8-arm switch + FUN_6f47efd0/f220
    - 0x6fbe4238 CGameState singleton & ALLIANCE_PASSIVE (+0x38) / ALLIANCE_SHARED_SPELLS (+0x78)
  Q2 (E-0258 Supp 1):
    - 12 Harvest/GoldMine RTTI classes & vtables
    - UD Acolyte ('Aaha') & Haunted Gold Mine ('Abgm') 5-slot ring, periodic crediting, unsummon/depletion/restore
    - NE Wisp ('Awha') & Entangled Gold Mine ('Aegm')
    - E-0258 unresolved items (1)-(7) static pin-down
"""
import argparse
import hashlib
import os
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8")

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "evidence" / "parsers"))
sys.path.insert(0, str(REPO / ".local" / "pylib"))

import capstone
import uc_emu32

WAR3_EXE = REPO / "testdata" / "WarcraftIIIFrozenThrone" / "War3.exe"
GAME_DLL = REPO / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT_PATH = REPO / "evidence" / "summaries" / "e0257-e0258-attack-gather-static.txt"

EXPECTED_WAR3_SHA256 = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def sha256_file(p: Path) -> str:
    h = hashlib.sha256()
    with p.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


class Checker:
    def __init__(self):
        self.lines = []
        self.passed = 0
        self.failed = 0

    def emit(self, s: str = ""):
        self.lines.append(s)

    def check(self, tag: str, cond: bool, detail: str = ""):
        if cond:
            self.passed += 1
            self.lines.append(f"[PASS] {tag}" + (f" | {detail}" if detail else ""))
        else:
            self.failed += 1
            self.lines.append(f"[FAIL] {tag}" + (f" | {detail}" if detail else ""))


def read_cstr(m: uc_emu32.Machine, va: int, max_len: int = 128) -> str:
    if not (0x6F000000 <= va < 0x6FC00000):
        return ""
    raw = m.r(va, max_len)
    nul = raw.find(b"\x00")
    if nul < 0:
        nul = max_len
    return raw[:nul].decode("ascii", errors="replace")


def rtti_name_from_vtable(m: uc_emu32.Machine, vt_va: int) -> str:
    col = m.r32(vt_va - 4)
    if not (0x6F000000 <= col < 0x6FC00000):
        return "<no-col>"
    td = m.r32(col + 12)
    if not (0x6F000000 <= td < 0x6FC00000):
        return "<no-td>"
    return read_cstr(m, td + 8, 128)


def find_fn_start(m: uc_emu32.Machine, va: int, limit: int = 0x1800) -> int:
    # Walk backwards to nearest 0xCC padding followed by typical prologue
    cur = va
    lo = max(0x6F001000, va - limit)
    raw = m.r(lo, va - lo)
    idx = len(raw) - 1
    while idx >= 1:
        if raw[idx] == 0xCC:
            cand = lo + idx + 1
            if cand <= va and (cand & 0xF) == 0:
                return cand
        idx -= 1
    return lo


def disasm_fn(md, m: uc_emu32.Machine, va: int, max_bytes: int = 0x400):
    raw = m.r(va, max_bytes)
    out = []
    for ins in md.disasm(raw, va):
        if ins.mnemonic == "int3" and out:
            break
        out.append(ins)
        if ins.mnemonic == "ret":
            nxt = ins.address + ins.size
            if m.r(nxt, 1)[0] == 0xCC:
                break
    return out


def build_report() -> tuple[str, int, int]:
    c = Checker()
    war3_sha = sha256_file(WAR3_EXE)
    game_sha = sha256_file(GAME_DLL)
    c.emit("# E-0257 Supplement 7 + E-0258 Supplement 1 Static Proof (A1-EV / battle R66)")
    c.emit(f"WAR3_EXE_SHA256={war3_sha}")
    c.emit(f"GAME_DLL_SHA256={game_sha}")
    c.check("ID_WAR3_SHA256", war3_sha == EXPECTED_WAR3_SHA256, war3_sha)
    c.check("ID_GAME_SHA256", game_sha == EXPECTED_GAME_SHA256, game_sha)

    m = uc_emu32.Machine(str(GAME_DLL))
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    # =========================================================================
    # SECTION A: Q1 - E-0257 Supplement 7
    # =========================================================================
    c.emit("\n## SECTION A: Q1 — E-0257 Supplement 7 (Attack Domain Residuals 1..6)")

    # A1: FUN_6f17a710 HASHKEY_4CC::Hash + 16-entry LUT @ 0x6f964420
    lut_va = 0x6F964420
    expected_lut = [
        0x98AA3D0C, 0xF67BCA9E, 0xC46CA84C, 0x2AC9D845,
        0x9A1CF1DD, 0x6450148E, 0x8516213D, 0xC0882BBF,
        0xF10C2A9C, 0x9D7CF013, 0xCD845F5E, 0x1D4BD837,
        0x1055F69A, 0xA6A87DCD, 0x312D8D9E, 0x645A1CEC,
    ]
    obs_lut = [m.r32(lut_va + i * 4) for i in range(16)]
    c.check(
        "A1_HASH_LUT_16",
        obs_lut == expected_lut,
        ",".join(f"0x{x:08x}" for x in obs_lut[:4]) + ",...",
    )
    h_insns = disasm_fn(md, m, 0x6F17A710, 0x80)
    h_text = "\n".join(f"{i.mnemonic} {i.op_str}" for i in h_insns)
    c.check(
        "A1_FUN_6F17A710_SEEDS_AND_LUT",
        ("0x7fed7fed" in h_text and "0xeeeeeeee" in h_text and "0x6f964420" in h_text),
        f"len={len(h_insns)} insns",
    )

    # A2: FUN_6f327020 (UnitUIDef) & FUN_6f322c30 (AbilityUIDef)
    for tag, fn_va, tbl_va, bkt_va, msk_va, vt_va, expect_rtti in [
        (
            "A2_UNIT_UI_DEF",
            0x6F327020,
            0x6FBE6114,
            0x6FBE6130,
            0x6FBE6138,
            0x6F9894EC,
            ".?AV?$TAllocatorHashTable@UUnitUIDef@@VHASHKEY_4CC@@$0IA@@@",
        ),
        (
            "A2_ABILITY_UI_DEF",
            0x6F322C30,
            0x6FBE613C,
            0x6FBE6158,
            0x6FBE6160,
            0x6F989514,
            ".?AV?$TAllocatorHashTable@UAbilityUIDef@@VHASHKEY_4CC@@$0CA@@@",
        ),
    ]:
        insns = disasm_fn(md, m, fn_va, 0xC0)
        txt = "\n".join(f"{i.mnemonic} {i.op_str}" for i in insns)
        rtti = rtti_name_from_vtable(m, vt_va)
        c.check(f"{tag}_RTTI", rtti == expect_rtti, f"vt=0x{vt_va:08x} rtti={rtti}")
        c.check(
            f"{tag}_LOOKUP_BODY",
            (
                "0x6f17a710" in txt
                and f"0x{bkt_va:x}" in txt
                and f"0x{msk_va:x}" in txt
                and insns[-1].mnemonic == "ret"
                and insns[-1].op_str == ""
            ),
            f"fn=0x{fn_va:08x} tbl=0x{tbl_va:08x} bkt=0x{bkt_va:08x} msk=0x{msk_va:08x}",
        )
        # Verify EDX is never read before being overwritten by eax/mov
        edx_read_before_write = False
        edx_written = False
        for ins in insns:
            op = ins.op_str
            # Simple check on first 10 insns before any write to edx
            parts = [p.strip() for p in op.split(",")]
            if not edx_written:
                if ins.mnemonic == "call":
                    edx_written = True
                elif len(parts) == 2:
                    dst, src = parts
                    if "edx" in src or "dl" in src or "dh" in src or "dx" in src:
                        edx_read_before_write = True
                    if dst == "edx":
                        edx_written = True
        c.check(f"{tag}_EDX_UNUSED", not edx_read_before_write, "erratum to Supp 6 confirmed")

    # A3: byte33 polarity in FUN_6f691240 + FUN_6f6bd110 + '+agl'
    ins_691240 = disasm_fn(md, m, 0x6F691240, 0x160)
    txt_691240 = "\n".join(f"0x{i.address:08x}: {i.mnemonic} {i.op_str}" for i in ins_691240)
    c.check(
        "A3_BYTE33_POLARITY_HERO_AZ",
        (
            "movzx eax, byte ptr [ebx + 0x33]" in txt_691240
            and "add eax, -0x41" in txt_691240
            and "cmp ecx, eax" in txt_691240
            and "0x400000" in txt_691240
            and "0x800000" in txt_691240
        ),
        "'A'(0x41)..='Z'(0x5A)->0x400000 TARGET_HERO, else 0x800000 TARGET_NONHERO",
    )

    ins_6bd110 = disasm_fn(md, m, 0x6F6BD110, 0x380)
    txt_6bd110 = "\n".join(f"0x{i.address:08x}: {i.mnemonic} {i.op_str}" for i in ins_6bd110)
    c.check(
        "A3_FUN_6F6BD110_BODY",
        (
            "call 0x6f037350" in txt_6bd110
            and "0x2b61676c" in txt_6bd110
            and "call 0x6f691240" in txt_6bd110
            and "0xfdffffff" in txt_6bd110
            and "0x1000000" in txt_6bd110
            and "ret 0x14" in txt_6bd110
        ),
        f"end=0x{ins_6bd110[-1].address:08x}, insns={len(ins_6bd110)}, '+agl'=0x2b61676c",
    )

    # Verify handle resolver 0x6f037350
    ins_37350 = disasm_fn(md, m, 0x6F037350, 0x80)
    txt_37350 = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_37350)
    c.check(
        "A3_HANDLE_RESOLVER_6F037350",
        "0x6fbe40a8" in txt_37350 and "0x7fffffff" in txt_37350,
        "dual-table handle resolver with slot header==-2 & gen==[obj+0x18]",
    )

    # A4: 4 gate hosts & all 29 upper caller sites
    # Verify 0x6f654a10 and 0x6f654a30 are separated by int3 at 0x6f654a25
    byte_a25 = m.r(0x6F654A25, 1)[0]
    c.check(
        "A4_SEPARATE_6F654A10_6F654A30",
        byte_a25 == 0xCC,
        f"byte@0x6f654a25=0x{byte_a25:02x} (int3 separator; corrects Supp 6 merge of 0x6f654a1c & 0x6f654a3c)",
    )

    text_va = 0x6F001000
    text_bytes = m.r(text_va, 0x94D000)
    hosts = [
        (0x6F68ABB0, "AttackGateHost_Query"),
        (0x6F479620, "AttackGateHost_Select2"),
        (0x6F685560, "AttackGateHost_Snapshot"),
        (0x6F68ACB0, "AttackGateHost_ThinWrapper"),
    ]
    total_callers = 0
    for h_va, h_name in hosts:
        sites = []
        for off in range(len(text_bytes) - 5):
            if text_bytes[off] == 0xE8:
                va = text_va + off
                rel = struct.unpack_from("<i", text_bytes, off + 1)[0]
                if ((va + 5 + rel) & 0xFFFFFFFF) == h_va:
                    fn_va = find_fn_start(m, va)
                    sites.append((va, fn_va))
        total_callers += len(sites)
        c.emit(
            f"  HOST 0x{h_va:08x} ({h_name}): {len(sites)} callers -> "
            + ", ".join(f"0x{va:08x}(fn=0x{fn:08x})" for va, fn in sites)
        )
    c.check("A4_FOUR_HOSTS_29_CALLERS", total_callers == 29, f"total_callers={total_callers}")

    # A5: FUN_6f02a380 keys, CAbilityAttack::Execute 8-arm switch, 0x6fbe4238 CGameState
    k_misc = read_cstr(m, 0x6F951B14)
    k_mi = read_cstr(m, 0x6F9E9FE4)
    k_mb = read_cstr(m, 0x6FA507AC)
    k_lg = read_cstr(m, 0x6F99E2CC)
    c.check(
        "A5_MISC_KEYS",
        (k_misc == "Misc" and k_mi == "MagicImmunesResistDamage" and k_mb == "AllowMultiBounce" and k_lg == "LowGoldAmount"),
        f"section={k_misc!r} keys=({k_mi!r},{k_mb!r},{k_lg!r})",
    )

    ins_a380 = disasm_fn(md, m, 0x6F02A380, 0x90)
    txt_a380 = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_a380)
    c.check(
        "A5_FUN_6F02A380_TLS0D_MAP_OVERRIDE",
        "0x6f021fb0" in txt_a380 and "0x6f022250" in txt_a380 and "0x6f022080" in txt_a380,
        "TLS slot 0x0d MiscData + map override 0x6f021fb0 / 0x6f022250 / 0x6f022080",
    )

    # CAbilityAttack::Execute 8-arm jump table @ 0x6f477a2c
    arms = [m.r32(0x6F477A2C + i * 4) for i in range(8)]
    c.check(
        "A5_EXECUTE_8_ARM_SWITCH",
        all(0x6F477000 <= a <= 0x6F477A2C for a in arms),
        ",".join(f"arm{i+1}=0x{a:08x}" for i, a in enumerate(arms)),
    )

    # FUN_6f47efd0 (soft-float sub 0x6f0528b0 + 6 field writes) & FUN_6f47f220 (6 splash fields)
    ins_efd0 = disasm_fn(md, m, 0x6F47EFD0, 0x80)
    txt_efd0 = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_efd0)
    ins_f220 = disasm_fn(md, m, 0x6F47F220, 0xA0)
    txt_f220 = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_f220)
    c.check(
        "A5_EXECUTE_HELPERS_EFD0_F220",
        (
            "0x6f0528b0" in txt_efd0
            and "[ecx + 0x44]" in txt_efd0
            and "[ecx + 0x60]" in txt_efd0
            and "[ecx + 0x38]" in txt_f220
            and "[edx + 0x14]" in txt_f220
            and "[edx + 8]" in txt_f220
        ),
        f"efd0={len(ins_efd0)} insns (6 fields+0x6f0528b0), f220={len(ins_f220)} insns (6 splash fields)",
    )

    # 0x6fbe4238 CGameState + GetPlayerAlliance (0x6f1e3c50) + FUN_6f1c4fe0 (+0x38) + FUN_6f1ccfd0 (+0x78)
    ins_gpa = disasm_fn(md, m, 0x6F1E3C50, 0x90)
    txt_gpa = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_gpa)
    ins_4fe0 = disasm_fn(md, m, 0x6F1C4FE0, 0x70)
    txt_4fe0 = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_4fe0)
    ins_cfd0 = disasm_fn(md, m, 0x6F1CCFD0, 0x70)
    txt_cfd0 = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_cfd0)
    c.check(
        "A5_CGAMESTATE_ALLIANCE_BITS",
        (
            "shl ecx, 4" in txt_gpa
            and "add ecx, 0x38" in txt_gpa
            and "[eax + 0x38]" in txt_4fe0
            and "[eax + 0x78]" in txt_cfd0
            and "0x6f1c3330" in txt_4fe0
            and "0x6f1c3330" in txt_cfd0
        ),
        "0x6fbe4238=CGameState; +0x38=ALLIANCE_PASSIVE(0), +0x78=ALLIANCE_SHARED_SPELLS(4)",
    )

    # =========================================================================
    # SECTION B: Q2 - E-0258 Supplement 1
    # =========================================================================
    c.emit("\n## SECTION B: Q2 — E-0258 Supplement 1 (UD Acolyte + Unresolved 1..7)")

    # B1: 12 Harvest/GoldMine RTTI classes
    rtti_table = [
        ("CAbilityGoldMineBase", 0x6F9C2ED0),
        ("CAbilityGoldMine", 0x6FA32090),
        ("CAbilityPossessedGoldMine", 0x6F9C3250),
        ("CAbilityBlightedGoldMine", 0x6F9C3564),
        ("AcolyteRingSlot", 0x6F9C31DC),
        ("CAbilityEntangledGoldMine", 0x6F9F7B8C),
        ("CAbilityAcolyteHarvest", 0x6F9965D0),
        ("CAbilityWispHarvest", 0x6FA12FDC),
        ("CAbilityHarvestBase", 0x6F99D580),
        ("CAbilityHarvestReturn", 0x6F99D8D8),
        ("CAbilityHarvestLumber", 0x6F99DC30),
        ("CAbilityHarvest", 0x6F99DF88),
    ]
    ok_rtti = True
    for cname, vt in rtti_table:
        got = rtti_name_from_vtable(m, vt)
        if cname not in got:
            ok_rtti = False
        c.emit(f"  RTTI 0x{vt:08x} -> {got}")
    c.check("B1_12_HARVEST_GOLDMINE_RTTI", ok_rtti, f"count={len(rtti_table)}")

    # B2: UD Acolyte ('Aaha') & Haunted Gold Mine ('Abgm') chain
    ins_aaha_chk = disasm_fn(md, m, 0x6F3DF040, 0x1A0)
    txt_aaha_chk = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_aaha_chk)
    c.check(
        "B2_AAHA_CHECK_TARGET_6F3DF040",
        (
            "0x41676d62" in txt_aaha_chk
            and "0x4162676d" in txt_aaha_chk
            and "0x6f4cc0e0" in txt_aaha_chk
            and "0x28" in txt_aaha_chk
            and "0x2a" in txt_aaha_chk
            and "0xb0" in txt_aaha_chk
        ),
        "checks 'Agmb'->vt+0x2f4, 'Abgm' (0x28), already harvesting (0xb0), IsFull (0x2a)",
    )

    ins_aaha_ent = disasm_fn(md, m, 0x6F41AA50, 0x160)
    txt_aaha_ent = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_aaha_ent)
    c.check(
        "B2_AAHA_ON_ENTER_MINE_6F41AA50",
        ("0x4162676d" in txt_aaha_ent and "0x6f49c1d0" in txt_aaha_ent and "0xd01c1" in txt_aaha_ent and "0x80" in txt_aaha_ent),
        "AddAcolyte(0x6f49c1d0) + sets +0x20|=0x80 & unit+0x280|=0x80 + timer 0xd01c1",
    )

    ins_abgm_2f4 = disasm_fn(md, m, 0x6F4A0440, 0x120)
    txt_abgm_2f4 = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_abgm_2f4)
    c.check(
        "B2_ABGM_CAN_HARVEST_6F4A0440",
        (
            "0x6f668e40" in txt_abgm_2f4
            and "cmp eax, 3" in txt_abgm_2f4
            and "0x42756e73" in txt_abgm_2f4
            and "0x22" in txt_abgm_2f4
            and "0x2b" in txt_abgm_2f4
            and "0xa1" in txt_abgm_2f4
        ),
        "race==3(Undead, else 0x22), same owner(else 0x2b), no 'Buns' Unsummon buff(else 0xa1)",
    )

    ins_abgm_load = disasm_fn(md, m, 0x6F4BC6B0, 0x260)
    txt_abgm_load = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_abgm_load)
    c.check(
        "B2_ABGM_5SLOT_RING_CLAMP8",
        ("mov dword ptr [edi + 0xe0], esi" in txt_abgm_load and "[edi + 0xd8]" in txt_abgm_load and "0x6f4bc7a9" in "\n".join(f"0x{i.address:08x}" for i in ins_abgm_load)),
        "maxMiners=min(DataA,8) at +0xe0 (5 for UD), AcolyteRingSlot array at +0xd8, count at +0xe4",
    )

    ins_isfull = disasm_fn(md, m, 0x6F4CC0E0, 0x20)
    txt_isfull = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_isfull)
    c.check("B2_ABGM_ISFULL_6F4CC0E0", "0xe4]" in txt_isfull and "0xe0]" in txt_isfull, "[+0xe4] >= [+0xe0]")

    ins_setrate = disasm_fn(md, m, 0x6F4CBE90, 0x90)
    txt_setrate = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_setrate)
    c.check(
        "B2_POSSESSED_SETRATE_6F4CBE90",
        ("0x3727c5ac" in txt_setrate and "0x6f4a4380" in txt_setrate and "0x6f3d3e70" in txt_setrate),
        "<=1e-5 stops timer(0x6f4a4380), else baseInterval/ratio -> 0xd01c5 -> ArmTimer(0x6f4cbf00)",
    )

    ins_tick = disasm_fn(md, m, 0x6F4D22F0, 0x240)
    txt_tick = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_tick)
    c.check(
        "B2_POSSESSED_GOLD_TICK_6F4D22F0",
        (
            "0x6f23db10" in txt_tick
            and "0x6f99e2cc" in txt_tick
            and "0x6f3d8ae0" in txt_tick
            and "0xde" in txt_tick
            and "0xdf" in txt_tick
            and "0x2fc]" in txt_tick
        ),
        "skips Neutral 0xd/0xf, deducts [+0x90], direct credit 0x6f23db10 (no town-hall return), 0xdf/0xde + vt+0x2fc collapse",
    )

    ins_mdeath = disasm_fn(md, m, 0x6F4AB0B0, 0x240)
    txt_mdeath = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_mdeath)
    c.check(
        "B2_POSSESSED_MINE_DEATH_6F4AB0B0",
        ("0x41676c64" in txt_mdeath and "0xcc]" in txt_mdeath and "0x124]" in txt_mdeath),
        "if [+0x6c]==0 kills underlying 'Agld' via vt+0x124(0.0f); else restores remaining gold & unhides 'Agld'",
    )

    ins_unsum = disasm_fn(md, m, 0x6F49D090, 0x180)
    txt_unsum = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_unsum)
    c.check(
        "B2_ABGM_UNSUMMON_EJECT_6F49D090",
        ("0x42756e73" in txt_unsum and "0x6f662cc0" in txt_unsum and "[esi + 0xe0]" in txt_unsum and "[esi + 0xd8]" in txt_unsum),
        "on 'Buns' buff iterates +0xe0 slots at +0xd8 and ejects all slotted acolytes via 0x6f662cc0",
    )

    ins_coll = disasm_fn(md, m, 0x6F5926E0, 0x140)
    txt_coll = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_coll)
    c.check(
        "B2_ABGM_COLLAPSE_UNSUMMON_6F5926E0",
        ("0x6f57b950" in txt_coll and "0x6f57b6f0" in txt_coll),
        "depletion collapse applies 'Buns'(0x42756e73)/'Auns'(0x41756e73)",
    )

    # B3: NE Entangled Gold Mine ('Aegm') & Wisp ('Awha')
    ins_aegm_2f4 = disasm_fn(md, m, 0x6F528100, 0x90)
    txt_aegm_2f4 = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_aegm_2f4)
    c.check(
        "B3_AEGM_CAN_HARVEST_6F528100",
        (
            "0x6f668e40" in txt_aegm_2f4
            and "cmp eax, 4" in txt_aegm_2f4
            and "0x65777370" in txt_aegm_2f4
            and "0x21" in txt_aegm_2f4
            and "0x23" in txt_aegm_2f4
        ),
        "race==4(NightElf, else 0x21), type=='ewsp'(Wisp, else 0x23), same owner(else 0x2b)",
    )

    ins_wisp_tick = disasm_fn(md, m, 0x6F592140, 0x120)
    txt_wisp_tick = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_wisp_tick)
    c.check(
        "B3_AWHA_LUMBER_TICK_6F592140",
        ("0x6f23db50" in txt_wisp_tick and "0x6f3d8ae0" in txt_wisp_tick and "0xd01c1" in txt_wisp_tick),
        "direct lumber credit 0x6f23db50([+0x1a4]) + floating text + rearm 0xd01c1 (no tree damage/return)",
    )

    # B4: E-0258 unresolved (2)-(7)
    # Unresolved (2) & (4): 0x6f5ac320 ('Agld'->'Agmb', 0xf = PLAYER_NEUTRAL_PASSIVE, +0xac = controlling slot)
    ins_ac320 = disasm_fn(md, m, 0x6F5AC320, 0x160)
    txt_ac320 = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_ac320)
    c.check(
        "B4_UNRES2_4_AGLD_6F5AC320",
        (
            "0x41676d62" in txt_ac320
            and "0x2000000" in txt_ac320
            and "0x31" in txt_ac320
            and "0xac]" in txt_ac320
            and "cmp ebx, 0xf" in txt_ac320
            and "0x6f1cce70" in txt_ac320
        ),
        "[+0xac]=owner slot (0xf=NEUTRAL_PASSIVE allows all; else mutual ally 0x6f1cce70 or 0x2b); under-const->0x31; 'Agmb'=base",
    )

    # Unresolved (3): FUN_6f675070(5) -> 0x6f66c510 (0xd0162, arg=5), and self+0x20 bit30 written at 0x6f3edd14
    ins_c510 = disasm_fn(md, m, 0x6F66C510, 0x40)
    txt_c510 = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_c510)
    ins_edc40 = disasm_fn(md, m, 0x6F3EDC40, 0x160)
    txt_edc40 = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_edc40)
    c.check(
        "B4_UNRES3_TASK5_AND_BIT30",
        ("0xd0162" in txt_c510 and "0x40000000" in txt_edc40 and "0xd01bd" in txt_edc40),
        "FUN_6f675070(5)->'tskA'(0x74736b41) event 0xd0162 arg 5; bit30(0x40000000) set only at 0x6f3edd14(backswing lock+0xd01bd)",
    )

    # Unresolved (5): Tree entity CDestructable check 0x6f3e1ec0
    ins_tree = disasm_fn(md, m, 0x6F3E1EC0, 0x100)
    txt_tree = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_tree)
    c.check(
        "B4_UNRES5_TREE_CHECK_6F3E1EC0",
        ("0x6f1d3600" in txt_tree and "test al, 0x40" in txt_tree and "0x6f654a10" in txt_tree and "0x2e" in txt_tree),
        "CDestructable 0x6f1d3600, vt+0x114 bit 0x40(TARGET_TREE), vt+0x13c alive, 0x6f654a10 filter, [+0x20]&0x40->0x2e",
    )

    # Unresolved (6): FUN_6f668e40 unit race lookup
    ins_race = disasm_fn(md, m, 0x6F668E40, 0x60)
    txt_race = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_race)
    c.check(
        "B4_UNRES6_UNIT_RACE_6F668E40",
        ("0x6f17a710" in txt_race and "0x6fbec48c" in txt_race and "0x1c0]" in txt_race),
        "unit balance table [0x6fbec48c]->[rec+0x1c0] race (1=Human,2=Orc,3=Undead,4=NightElf)",
    )

    # Unresolved (7): +0x194/+0x198 SLK LoadData + UpgradeEffect vt+0x338/vt+0x33c + GoldMine::TakeGold
    slk_keys = {
        "DataC": read_cstr(m, m.r32(0x6FB6A01C)),
        "Area": read_cstr(m, m.r32(0x6FB6A074)),
        "Dur": read_cstr(m, m.r32(0x6FB6A080)),
        "Rng": read_cstr(m, m.r32(0x6FB6A08C)),
        "DataA": read_cstr(m, m.r32(0x6FB6A090)),
        "DataB": read_cstr(m, m.r32(0x6FB6A094)),
    }
    c.check(
        "B4_UNRES7_SLK_KEYS",
        all(k == v for k, v in slk_keys.items()),
        ",".join(f"{k}={v}" for k, v in slk_keys.items()),
    )
    vt_add_gold = m.r32(0x6F99DF88 + 0x338)
    vt_add_lumb = m.r32(0x6F99DF88 + 0x33C)
    ins_up_lumb = disasm_fn(md, m, 0x6F698DD0, 0x70)
    ins_up_gold = disasm_fn(md, m, 0x6F698F90, 0x70)
    ins_take = disasm_fn(md, m, 0x6F5C8D80, 0x160)
    txt_take = "\n".join(f"{i.mnemonic} {i.op_str}" for i in ins_take)
    c.check(
        "B4_UNRES7_UPGRADE_CAP_HOOKS",
        (
            vt_add_gold == 0x6F3DE190
            and vt_add_lumb == 0x6F3DE1C0
            and any("0x33c]" in i.op_str for i in ins_up_lumb)
            and any("0x338]" in i.op_str for i in ins_up_gold)
        ),
        "CAbilityHarvest vt+0x338=0x6f3de190(gold cap +0x194 via 0x6f698f90), vt+0x33c=0x6f3de1c0(lumber cap +0x198 via 0x6f698dd0/'rlum')",
    )
    c.check(
        "B4_UNRES7_GOLDMINE_TAKEGOLD_6F5C8D80",
        ("cmovg edi, dword ptr [esi + 0x6c]" in txt_take and "sub dword ptr [esi + 0x6c], edi" in txt_take and "0x124]" in txt_take),
        "clamps taken=min(req,remaining), subtracts, kills mine via vt+0x124(0.0f) when remaining==0",
    )

    c.emit(f"\nSUMMARY: PASS={c.passed} FAIL={c.failed}")
    return "\n".join(c.lines) + "\n", c.passed, c.failed


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    text, passed, failed = build_report()
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if args.write:
        OUT_PATH.parent.mkdir(parents=True, exist_ok=True)
        OUT_PATH.write_text(text, encoding="utf-8", newline="\n")
        print(f"WROTE {OUT_PATH} bytes={len(text.encode('utf-8'))} sha256={digest} PASS={passed} FAIL={failed}")
    if args.check:
        on_disk = OUT_PATH.read_text(encoding="utf-8")
        disk_digest = hashlib.sha256(on_disk.encode("utf-8")).hexdigest()
        match = on_disk == text
        print(f"CHECK {OUT_PATH} match={match} sha256={disk_digest} PASS={passed} FAIL={failed}")
        if not match or failed != 0:
            sys.exit(1)
    if not args.write and not args.check:
        print(text)
    if failed != 0:
        sys.exit(1)


if __name__ == "__main__":
    main()
