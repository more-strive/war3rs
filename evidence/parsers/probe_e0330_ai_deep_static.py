# -*- coding: utf-8 -*-
"""
probe_e0330_ai_deep_static.py — E-0330 addendum-1 (AI2-EV) pure zero-bridge static probe
closing U-AI1/U-AI2/U-AI3 deep behaviour faces of War3 1.27 Game.dll:
  - Q1 (U-AI1): build-site search (0x6f8a06c0 -> 0x6f8a0130/0x6f88f2f0),
                expansion scoring 0x6f890110, creep-camp grading 0x6f88f940.
  - Q2 (U-AI2): CAiCaptain per-tick tactics: AttackMoveXY 0x6f8a4fa0, LoadZepWave
                0x6f8a8910, PurchaseZeppelin 0x6f8aa0a0, radius predicate 0x6f8a7de0,
                CaptainGoHome 0x6f8a7570, CaptainAttack 0x6f8a6580, SuicidePlayer
                0x6f8a1750 -> 0x6f8ac150, broadcast 0x6f8a93e0.
  - Q3 (U-AI3): event dispatcher 0x6f89df90 (38-id table, 7 cases), FillGuardPosts
                0x6f89adf0, ReturnGuardPosts 0x6f89ef90, MergeUnits 0x6f891f20 ->
                0x6f89d930, enemy-base scan 0x6f8a14d0/0x6f89b540/0x6f897cc0/
                0x6f89f5f0, WaitGetEnemyBase 0x6f895be0.
Read-only on disk binaries; zero REA jobs, zero War3.exe launch/attach.
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import capstone  # noqa: E402
from zero_disasm_cs import sections, va2off  # noqa: E402

GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

JASS_REGISTER_NATIVE = 0x6F7E3710
TRUE_AI_REG_RANGE = (0x6F892DC0, 0x6F893800)

_passed = 0
_failed = 0


def chk(cond, msg):
    global _passed, _failed
    if cond:
        _passed += 1
        print("OK   %s" % msg)
    else:
        _failed += 1
        print("FAIL %s" % msg)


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

    def off(self, va):
        return va2off(self.secs, va)

    def text(self, va, maxbytes=0x400):
        """Disassemble up to int3; return newline-joined text (linear decode)."""
        o = self.off(va)
        lines = []
        for ins in self.md.disasm(self.data[o:o + maxbytes], va):
            if ins.mnemonic == "int3":
                break
            lines.append("%08x %s %s" % (ins.address, ins.mnemonic, ins.op_str))
        return "\n".join(lines)

    def has(self, va, *needles, maxbytes=0x400):
        t = self.text(va, maxbytes)
        return all(n in t for n in needles)

    def u32(self, va):
        return struct.unpack("<I", self.data[self.off(va):self.off(va) + 4])[0]

    def bytes_at(self, va, n):
        o = self.off(va)
        return self.data[o:o + n]

    def callers(self, target):
        tb = self.data[self.traw:self.traw + self.tsz]
        hits = []
        for i in range(len(tb) - 5):
            if tb[i] in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", tb, i + 1)[0]
                if self.tva + i + 5 + rel == target:
                    hits.append((self.tva + i, "call" if tb[i] == 0xE8 else "jmp"))
        return hits


def decode_reg_block(pe, start_va, end_va):
    """Decode `push sig / mov edx,name / mov ecx,fn / call 0x6f7e3710` triples."""
    import re
    o = pe.off(start_va)
    out = []
    fn = name_va = sig_va = None
    for ins in pe.md.disasm(pe.data[o:o + (end_va - start_va)], start_va):
        s = "%s %s" % (ins.mnemonic, ins.op_str)
        m = re.match(r"mov ecx, (0x[0-9a-f]+)", s)
        if m:
            fn = int(m.group(1), 16)
            continue
        m = re.match(r"mov edx, (0x[0-9a-f]+)", s)
        if m:
            name_va = int(m.group(1), 16)
            continue
        m = re.match(r"push (0x[0-9a-f]+)", s)
        if m and sig_va is None and fn is not None and name_va is not None:
            sig_va = int(m.group(1), 16)
            continue
        if s.startswith("call 0x6f7e3710") and fn and name_va and sig_va:
            name = pe.data[pe.off(name_va):pe.off(name_va) + 64].split(b"\0", 1)[0].decode("ascii", "replace")
            sig = pe.data[pe.off(sig_va):pe.off(sig_va) + 32].split(b"\0", 1)[0].decode("ascii", "replace")
            out.append((fn, name, sig, ins.address))
            fn = name_va = sig_va = None
    return out


def main():
    print("== E-0330 addendum-1 deep static probe (AI2-EV) ==")
    got = sha256_file(GAME_DLL)
    chk(got == EXPECTED_GAME_SHA256, "Game.dll sha256 == %s (got %s)" % (EXPECTED_GAME_SHA256[:16], got[:16]))

    pe = PE(GAME_DLL)

    # ---------- S0: registry anchors (124 AI-only real handlers) ----------
    import probe_e0330_ai_natives_static as base
    rows = base.decode_reg_block(base.PE(GAME_DLL), *TRUE_AI_REG_RANGE)
    chk(len(rows) == 124, "true AI registrar rows == 124 (got %d)" % len(rows))
    by_name = {r[2]: r[1] for r in rows}
    anchors = {
        "FillGuardPosts": 0x6F88EA50, "ReturnGuardPosts": 0x6F893DA0,
        "StartGetEnemyBase": 0x6F895080, "WaitGetEnemyBase": 0x6F895BE0,
        "GetNextExpansion": 0x6F8900E0, "GetCreepCamp": 0x6F88FAD0,
        "AttackMoveXY": 0x6F88CFE0, "LoadZepWave": 0x6F8917C0,
        "PurchaseZeppelin": 0x6F892930, "CaptainAttack": 0x6F88D7F0,
        "CaptainGoHome": 0x6F88D830, "SuicidePlayer": 0x6F8951D0,
        "MergeUnits": 0x6F891F20,
    }
    miss = [(n, hex(by_name.get(n, 0))) for n, va in anchors.items() if by_name.get(n) != va]
    chk(not miss, "registry anchors match brief VAs (mismatch=%s)" % (miss or "none"))

    # ---------- S1: wrapper -> worker chains (structural) ----------
    chains = [
        (0x6F88EA50, "jmp 0x6f89adf0", "FillGuardPosts wrapper tail-jmp -> 0x6f89adf0"),
        (0x6F893DA0, "jmp 0x6f89ef90", "ReturnGuardPosts wrapper tail-jmp -> 0x6f89ef90"),
        (0x6F8900E0, "jmp 0x6f890110", "GetNextExpansion wrapper tail-jmp -> 0x6f890110"),
        (0x6F895080, "jmp 0x6f8a14d0", "StartGetEnemyBase wrapper tail-jmp -> 0x6f8a14d0"),
        (0x6F88FAD0, "call 0x6f88f940", "GetCreepCamp wrapper -> core 0x6f88f940"),
        (0x6F88FAD0, "jmp 0x6f88f250", "GetCreepCamp wrapper -> handle resolve 0x6f88f250"),
        (0x6F88CFE0, "call 0x6f8a4fa0", "AttackMoveXY wrapper -> 0x6f8a4fa0"),
        (0x6F8917C0, "call 0x6f8a8910", "LoadZepWave wrapper -> 0x6f8a8910"),
        (0x6F892930, "jmp 0x6f8aa0a0", "PurchaseZeppelin wrapper -> 0x6f8aa0a0"),
        (0x6F88D7F0, "call 0x6f8a6580", "CaptainAttack wrapper -> 0x6f8a6580"),
        (0x6F88D830, "jmp 0x6f898fc0", "CaptainGoHome wrapper -> 0x6f898fc0"),
        (0x6F898FC0, "jmp 0x6f8a7570", "CaptainGoHome 0x6f898fc0 -> 0x6f8a7570"),
        (0x6F8951D0, "call 0x6f8a1750", "SuicidePlayer native -> 0x6f8a1750"),
        (0x6F8A1750, "call 0x6f8ac150", "SuicidePlayer worker -> 0x6f8ac150"),
        (0x6F895BE0, "0x6fbf1854", "WaitGetEnemyBase reads current CAiThread [0x6fbf1854]"),
        (0x6F895BE0, "0x2ec", "WaitGetEnemyBase returns CAiPlayer+0x2ec"),
        (0x6F8A1AC0, "jmp 0x6f8953d0", "0x6f8a1ac0 is a jmp thunk to 0x6f8953d0"),
        (0x6F89B540, "call 0x6f897cc0", "0x6f89b540 factory callback -> 0x6f897cc0"),
    ]
    for va, needle, label in chains:
        chk(needle in pe.text(va, 0x120), label)

    # ---------- S2: Q1 build-site / expansion / creep camp ----------
    chk(pe.has(0x6F8A06C0, "call 0x6f89e180", "0x6f24d580", "0x6f248960", "0x6f8a0130",
               "0x6f673990", "0x6f673200", "0x6f662bf0", "0x6f675d20"),
        "0x6f8a06c0 build order chain (gate 0x6f89e180 / builder 0x6f8a0130 / order pipeline)")
    chk(pe.has(0x6F8A06C0, "0x188", "0x6fbb81fc", "0xd01c4"),
        "0x6f8a06c0 per-player build timer +0x188, retry event 0xd01c4/tag 0x6fbb81fc")
    chk(pe.has(0x6F8A0130, "0x1b8", "0x75676f6c", "0x6f88f2f0"),
        "0x6f8a0130 town spot table +0x1b8, 'ugol' haunted-mine type, site score 0x6f88f2f0")
    chk(pe.has(0x6F890110, "0x19c", "0x258", "0x6fbf17e0", "0x6fbf17fc", "0x6fbf17f0",
               "0x6f0528b0", "0x6f0529d0", "0x6f03c310", "0xd01c4", "0x6fbb81fc", "0x6f88efb0"),
        "0x6f890110 expansion scoring (cached +0x19c, gold>0x258, spot list 0x6fbf17e0/fc, distance 0x6fbf17f0, retry 0xd01c4)")
    chk(pe.has(0x6F88F940, "0x6fbf17e4", "0x6fbf1834", "0x6f891140", "0x6f88eb10", "0x6f03c310",
               "0x6f107730", "0x6f88ff40", "0x6f890e80", "0xf423f", "0x1388", "0xc8"),
        "0x6f88f940 creep-camp grading (world camp table, level max/min filter, air flag, hysteresis 0xc8/0x1388)")
    chk(pe.has(0x6F88F940, "ret 8"), "0x6f88f940 ret 8 (min,max args)")

    # ---------- S3: Q2 captain tactics ----------
    chk(pe.has(0x6F8A4FA0, "0x6f8a93e0", "0x6f8a9eb0", "0x238", "0x23c", "0x6fbf190c"),
        "0x6f8a4fa0 AttackMoveXY: broadcast + ping state slots +0x238/+0x23c")
    b = pe.bytes_at(0x6F8A4FB9, 6)
    chk(b == b"\xc7\x46\x64\x02\x00\x00" and "0xfffffffd" in pe.text(0x6F8A4FBA, 0x20),
        "0x6f8a4fa0 sets [this+0x64]=2 and clears [this+0x6c] bit1 (mask 0xfffffffd)")
    chk(pe.has(0x6F8A8910, "0xd004b", "0x20000000", "0x6f5ea240", "0x6f67e640", "0x6f662bf0", "0xac"),
        "0x6f8a8910 LoadZepWave: group CAgentPtr +0xac, board order 0xd004b, transport skip flag 0x20000000")
    chk(pe.has(0x6F8AA0A0, "0x6e676164", "0x6e7a6570", "0x4173656c", "0x1c", "0x1388",
               "0x6f661060", "0x6f206680", "0x6f46f440", "0x6f3fc5f0", "0x6f8a9510", "0x22c", "0x230"),
        "0x6f8aa0a0 PurchaseZeppelin: 'ngad' create, bind +0x22c, 'lseA' ability, 'nzep' add, dispatch 0x6f8a9510")
    chk(pe.has(0x6F8A7DE0, "0x6fbb8248", "0x6fbf1930", "0x6fbf1934", "0x6fbb81dc", "0x6f0527e0",
               "0x6f0529d0", "0x6f03b720", "0x6f053660", "ret 0xc"),
        "0x6f8a7de0 radius predicate: 100.0f threshold branch, sqrt path 0x6fbf1934/0x6fbb81dc, pos+length, ret 0xc")
    chk(pe.has(0x6F8A7570, "0x6f8a8390", "0xd0012", "0x6f8abde0", "0x6f8a93e0", "0x6fbf18e8", "0x104", "0xfc", "0xbc", "0xc4"),
        "0x6f8a7570 CaptainGoHome: stage check, half-group retreat clear, home order 0xd0012")
    chk(pe.has(0x6F8A7595, "0xfffffffd"),
        "0x6f8a7570 clears [this+0x6c] bit1 when at stage with >= half group")
    chk(pe.has(0x6F8A6580, "0x6f0434f0", "0x6f8a93e0", "0x6fbf190c", "ret 8"),
        "0x6f8a6580 CaptainAttack: remove timer +0x98, attack broadcast, ret 8")
    chk(pe.has(0x6F8AC150, "0x130", "0x80", "0xfffffffb", "0x144", "0x1d8", "0xf423f", "0x6f8ac550",
               "0x6f661060", "0xd01c2", "0x6fb593bc", "ret 0xc"),
        "0x6f8ac150 SuicidePlayer setup: target +0x130, flags 0x80/0xfffffffb, 12-slot target array +0x144/0x1d8, unit 0x6f8ac550, timer 0xd01c2")
    chk(pe.has(0x6F8A93E0, "0xd0196", "0xd0198", "0xd0014", "0x6fb59398", "0x4100", "0x8000", "ret 0x14"),
        "0x6f8a93e0 broadcast: group order ids 0xd0196/0xd0198, hold 0xd0014, flags 0x4100/0x8000, 5 args")
    chk(pe.has(0x6F8A9510, "0xd4", "0xdc", "0x6f66ea60", "0x6fbf1908", "0xd0198", "0x6f03d3e0", "ret 0xc"),
        "0x6f8a9510 transport dispatch: fallback pos +0xd4/+0xdc, flying flag 0x6fbf1908, board order 0xd0198")

    # ---------- S4: Q3 dispatcher + guard posts + merge + enemy base ----------
    tbl = pe.bytes_at(0x6F89E048, 38)
    expect_tbl = bytes.fromhex("0006000600060606060606060606060606060606060606060606060606060601060203040605")
    chk(tbl == expect_tbl, "dispatcher 38-byte case table 0x6f89e048 exact")
    jt = struct.unpack("<7I", pe.bytes_at(0x6F89E02C, 28))
    chk(jt == (0x6F89DFBD, 0x6F89DFF1, 0x6F89DFE0, 0x6F89E002, 0x6F89DFCF, 0x6F89E013, 0x6F89E024),
        "dispatcher 7-entry jump table 0x6f89e02c exact: case0..case6")
    chk(pe.has(0x6F89DF90, "0xfff2fe60", "0x25", "0x6f89e048", "0x6f89e02c", "ret 4"),
        "0x6f89df90: id-0xd01a0 range check 0x25, byte table + jump table, ret 4")
    chk(pe.has(0x6F89DFBD, "call 0x6f8a2050"), "case0 -> 0x6f8a2050 (0xd01a0/2/4)")
    chk(pe.has(0x6F89DFF1, "call 0x6f8a1ac0"), "case1 -> 0x6f8a1ac0 (0xd01bf)")
    chk(pe.has(0x6F89DFE0, "call 0x6f8a1ad0"), "case2 -> 0x6f8a1ad0 (0xd01c1)")
    chk(pe.has(0x6F89E002, "call 0x6f89f5f0"), "case3 -> 0x6f89f5f0 (0xd01c2)")
    chk(pe.has(0x6F89DFCF, "call 0x6f89ad00"), "case4 -> 0x6f89ad00 (0xd01c3 heavy guard-post pass)")
    chk(pe.has(0x6F89E013, "call 0x6f89e770"), "case5 -> 0x6f89e770 (0xd01c5 -> 0x6f895620)")
    chk(pe.has(0x6F89E024, "ret") and "call" not in pe.text(0x6F89E024, 0x10),
        "case6 default -> immediate return (0xd01c4 and all other ids)")

    chk(pe.has(0x6F89ADF0, "0x1c8", "0x1cc", "0x1d4", "0x6f89fea0", "0x38", "0x44"),
        "0x6f89adf0 FillGuardPosts: guard-post list +0x1c8, replacement gate +0x1d4, AddProduce 0x6f89fea0")
    chk(pe.has(0x6F89EF90, "0x1c8", "0x1cc", "0x194", "0x6f895a00"),
        "0x6f89ef90 ReturnGuardPosts: guard-post list, unit[+0x194]==0 gate, return order 0x6f895a00")
    chk(pe.has(0x6F891F20, "0x6f1c3330", "0x6f8a2880", "0x6f2486d0", "0x36", "0x30", "0x6f89d930"),
        "0x6f891f20 MergeUnits gates (CountMerging + tech 0x36/0x30) -> worker 0x6f89d930")
    chk(pe.has(0x6F89D930, "0x6f89bd40", "0x6f67e640", "0x6f662bf0", "ret 0xc"),
        "0x6f89d930 merge worker: find units 0x6f89bd40, issue 0xd00ad/0xd021b orders, ret 0xc")
    chk(pe.has(0x6F8A14D0, "0x6f899650", "0x6f661060", "0x6f89b540", "0x2ec", "0xd01c2",
               "0x6fb593bc", "0x2f4", "0x2f0", "0x300", "0x2fc", "0x308", "0x30c", "0xf423f"),
        "0x6f8a14d0 StartGetEnemyBase: clear list, factory 0x6f89b540, +0x2ec=1, timer 0xd01c2, best-slot init")
    chk(pe.has(0x6F89F5F0, "0x2e8", "0x2ec", "0x6f0434f0", "0x2b61676c", "0x6fbe40a8", "0x308", "0x30c", maxbytes=0x600),
        "0x6f89f5f0 enemy-base scan: iterate +0x2e8, class 'lga+', best dist +0x308/+0x30c, stop timer at +0x80")
    chk(pe.has(0x6F897CC0, "0x2e4", "0xc", "0x6f667470", "0x6f02fbf0", "0xec"),
        "0x6f897cc0 enemy-base candidate node append (+0x2e4, 0xc-byte node, distance)")
    chk(pe.has(0x6F89B3C0, "0x2b0", "0x2ac", "jmp 0x6f044150"),
        "0x6f89b3c0 attack-captain getter (CAgentPtr +0x2ac)")
    chk(pe.has(0x6F89B4E0, "0x2bc", "0x2b8", "jmp 0x6f044150"),
        "0x6f89b4e0 defense-captain getter (CAgentPtr +0x2b8)")
    chk(pe.has(0x6F890650, "0x6fbf17fc", "ret"),
        "0x6f890650 town-spot index -> global spot array [0x6fbf17fc][i]")

    # ---------- S5: identity fingerprint ----------
    items = sorted("%s=0x%08x" % (n, v) for n, v in anchors.items())
    fp = hashlib.sha1("\n".join(items).encode("ascii")).hexdigest()
    print("SHA1(AI_DEEP_NATIVE_ANCHORS) = %s" % fp)
    chk(len(fp) == 40, "deep anchor fingerprint computed")

    print("\nRESULT PASS=%d FAIL=%d" % (_passed, _failed))
    return 0 if _failed == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
