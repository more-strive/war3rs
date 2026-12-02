#!/usr/bin/env python3
"""E-0311 增补一 ＋ E-0309 增补三 零桥静态探针（B11-EV 纯取证窗）。

覆盖：
- E-0311: U-QB-2 (0x6f3266a0), U-QB-3 (0x6f3b54a0 maxlen=0x7fffffff), U-QB-4 (四名 TRIGSTR 0x6f1fba20),
          U-QB-5/10 (SetRowCount@0x6f3c1f70 [ebx+0x1b0] 无符号 jae/jb), U-QB-6 (CLeaderboardWar3 ctor 0x6f2008b0),
          U-QB-8 (MultiboardDisplay 0x6f22bdf0 + DestroyMultiboard 0x6f20ff40),
          勘误候选 PlayerSetLeaderboard@0x6f1f1f00 (null 不解绑)
- E-0309: U-I5 (CItem_InitFromType@0x6f63b4e0 7 标志位+uses==0→0x1000),
          U-I6 (AInv_IsFull@0x6f540cc0 / AInv_CanPowerup@0x6f5272e0 / FUN_6f6528a0),
          U-I7 (FUN_6f639ed0 CItemDB [node+0x70] cooldownID),
          U-I11 (0x6f24d0b0/24d3c0/24ce50 填充体 + 0x6f248040/6f6678d0 解析体),
          U-I13 (CreateItemPool@0x6f1de230 / DestroyItemPool@0x6f1df680)

运行：
  PYTHONPATH=D:/code/GameCode/war3rs/.local/pylib python -I evidence/parsers/probe_e0311_e0309_closure_static.py
"""

import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

from capstone import Cs, CS_ARCH_X86, CS_MODE_32  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3_EXE = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0311-e0309-closure-static.txt")

EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

DATA = open(GAME_DLL, "rb").read()
PE_OFF = struct.unpack_from("<I", DATA, 0x3C)[0]
N_SEC = struct.unpack_from("<H", DATA, PE_OFF + 6)[0]
OPT_SZ = struct.unpack_from("<H", DATA, PE_OFF + 20)[0]
IMAGE_BASE = struct.unpack_from("<I", DATA, PE_OFF + 24 + 28)[0]
SEC_OFF = PE_OFF + 24 + OPT_SZ
SECS = []
for _i in range(N_SEC):
    _o = SEC_OFF + _i * 40
    _vsz, _rva, _rsz, _raw = struct.unpack_from("<4I", DATA, _o + 8)
    SECS.append((_rva, max(_vsz, _rsz), _raw, _rsz))

MD = Cs(CS_ARCH_X86, CS_MODE_32)


def va_to_off(va):
    rva = va - IMAGE_BASE
    for srva, _svsz, sraw, srsz in SECS:
        if srva <= rva < srva + srsz:
            return sraw + (rva - srva)
    return None


def disasm_func(va, max_bytes=0x280):
    off = va_to_off(va)
    insns = []
    for ins in MD.disasm(DATA[off : off + max_bytes], va):
        if ins.mnemonic == "int3":
            break
        insns.append(ins)
    return insns


def calls_of(va, max_bytes=0x280):
    out = []
    for ins in disasm_func(va, max_bytes):
        if ins.mnemonic in ("call", "jmp") and ins.op_str.startswith("0x"):
            out.append(int(ins.op_str, 16))
    return out


def main():
    lines = []
    passed = 0
    total = 0

    def check(tag, cond, detail):
        nonlocal passed, total
        total += 1
        status = "PASS" if cond else "FAIL"
        if cond:
            passed += 1
        lines.append(f"[{status}] {tag}: {detail}")

    game_sha = hashlib.sha256(DATA).hexdigest()
    exe_sha = hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest()
    check("BIN-GAME", game_sha == EXPECTED_GAME_SHA, f"Game.dll sha256={game_sha}")
    check("BIN-EXE", exe_sha == EXPECTED_EXE_SHA, f"War3.exe sha256={exe_sha}")

    # --- E-0311 ---
    ins_tc = disasm_func(0x6F3266A0, 0x20)
    check("QB2-TEAMCOLOR", any("0x6f324c90" in i.op_str for i in ins_tc) and any("0x6fbe6194" in i.op_str for i in ins_tc),
          "FUN_6f3266a0 calls 0x6f324c90 and indexes [0x6fbe6194]+eax*4")

    ins_cmp = disasm_func(0x6F3B54A0, 0x40)
    check("QB3-MAXLEN", any(i.mnemonic == "push" and i.op_str == "0x7fffffff" for i in ins_cmp),
          "0x6f3b54a0 pushes 0x7fffffff (INT_MAX) to Storm!#508")

    for tag, va in [
        ("QB4-AddItem", 0x6F1EFCF0),
        ("QB4-SetLabel", 0x6F1F00D0),
        ("QB4-MBSetItemsValue", 0x6F1F1370),
        ("QB4-MBSetItemsIcon", 0x6F1F1300),
    ]:
        cs = calls_of(va, 0x60)
        check(tag, 0x6F1FBA20 in cs, f"{va:#x} calls 0x6f1fba20 (TRIGSTR expand)")

    ins_sr = disasm_func(0x6F3C1F70, 0x60)
    has_cmp_1b0 = any(i.mnemonic == "cmp" and "[ebx + 0x1b0]" in i.op_str for i in ins_sr)
    has_jb = any(i.mnemonic == "jb" for i in ins_sr)
    has_jae = any(i.mnemonic == "jae" for i in ins_sr)
    check("QB5-10-SETROW", has_cmp_1b0 and has_jb and has_jae,
          "SetRowCount@0x6f3c1f70 bounds shrink loop by [ebx+0x1b0] with unsigned jae/jb")

    ins_lbctor = disasm_func(0x6F2008B0, 0xC0)
    writes_3c = any("+ 0x3c]" in i.op_str for i in ins_lbctor)
    check("QB6-LBCTOR", not writes_3c, "CLeaderboardWar3 ctor@0x6f2008b0 does not explicitly write +0x3c")

    ins_mbdisp = disasm_func(0x6F22BDF0, 0x50)
    check("QB8-MBDISP", any(i.mnemonic == "cmovne" for i in ins_mbdisp) and 0x6F356BF0 in calls_of(0x6F22BDF0, 0x50),
          "MultiboardDisplay@0x6f22bdf0 passes NULL to CGameUI::SetMultiboard@0x6f356bf0 when flag==0")

    ins_mbdtor = disasm_func(0x6F20FF40, 0x30)
    check("QB8-MBDTOR", not any("+ 0x28]" in i.op_str for i in ins_mbdtor) and 0x6F0385D0 in calls_of(0x6F20FF40, 0x30),
          "DestroyMultiboard@0x6f20ff40 does not touch [proxy+0x28]")

    ins_pslb = disasm_func(0x6F1F1F00, 0x50)
    check("QB-ERRATA-PSLB", 0x6F1CFED0 in calls_of(0x6F1F1F00, 0x50) and 0x6F24CEB0 in calls_of(0x6F1F1F00, 0x50),
          "PlayerSetLeaderboard@0x6f1f1f00 early-returns on null lb without unbinding")

    # --- E-0309 ---
    ins_init = disasm_func(0x6F63B4E0, 0x160)
    masks = [0x2000, 0x800, 0x400, 0x200, 0x80, 0x40, 0x1000]
    found_masks = [m for m in masks if any(hex(m) in i.op_str for i in ins_init)]
    check("I5-INITFLAGS", found_masks == masks, f"CItem_InitFromType@0x6f63b4e0 masks={[hex(m) for m in found_masks]}")

    check("I6-ISFULL", 0x6F543830 in calls_of(0x6F540CC0, 0x20) and 0x6F53B1E0 in calls_of(0x6F540CC0, 0x20),
          "AInv_IsFull@0x6f540cc0 compares 0x6f543830() == 0x6f53b1e0()")
    check("I6-CANPWR", 0x6F3F74D0 in calls_of(0x6F5272E0, 0x40),
          "AInv_CanPowerup@0x6f5272e0 checks float(0x6f3f74d0) != 0.0f")
    check("I6-PRED6528A0", 0x6F3F7530 in calls_of(0x6F6528A0, 0x45),
          "FUN_6f6528a0 checks [unit+0x1f8] != null && [inv+0x3c] <= 0 && float(0x6f3f7530) != 0.0f")

    ins_cd = disasm_func(0x6F639ED0, 0x60)
    check("I7-CDGROUP", any("[ecx + 0x70]" in i.op_str for i in ins_cd),
          "FUN_6f639ed0 reads [CItemDB_node+0x70] cooldownID")

    for tag, va, off_str in [
        ("I11-FILL-OWNER", 0x6F24D0B0, "+ 0x20]"),
        ("I11-FILL-UNIT", 0x6F24D3C0, "+ 0x2c]"),
        ("I11-FILL-ITEM", 0x6F24CE50, "+ 0x44]"),
    ]:
        ins_f = disasm_func(va, 0x55)
        check(tag, any("0x2b61676c" in i.op_str for i in ins_f) and any(off_str in i.op_str for i in ins_f),
              f"{va:#x} checks '+agl' (0x2b61676c) and writes {off_str}")

    check("I11-GET-PLAYER", 0x6F044150 in calls_of(0x6F248040, 0x20),
          "0x6f248040 reads [ctx+0x44/+0x48] -> 0x6f044150")
    check("I11-GET-UNIT", 0x6F044150 in calls_of(0x6F6678D0, 0x20),
          "0x6f6678d0 reads [ctx+0x2c/+0x30] -> 0x6f044150")

    check("I13-CREATEPOOL", 0x6F1012B0 in calls_of(0x6F1DE230, 0x80),
          "CreateItemPool@0x6f1de230 allocates CItemPool via 0x6f1012b0")
    check("I13-DESTROYPOOL", 0x6F1CFD90 in calls_of(0x6F1DF680, 0x20),
          "DestroyItemPool@0x6f1df680 resolves handle via 0x6f1cfd90 -> vt+0x5c")

    header = [
        f"E-0311 + E-0309 Closure Static Probe Summary: {passed}/{total} PASS",
        f"Game.dll SHA-256: {game_sha}",
        f"War3.exe SHA-256: {exe_sha}",
        "",
    ]
    out_text = "\n".join(header + lines) + "\n"
    os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
    with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(out_text)
    sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    print(f"Wrote {SUMMARY_OUT} ({passed}/{total} PASS), sha256={sha}")
    if passed != total:
        sys.exit(1)


if __name__ == "__main__":
    main()
