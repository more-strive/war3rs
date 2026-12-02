#!/usr/bin/env python3
"""E-0329 零桥静态探针：单人菜单收官五项尾项闭合（S7-EV 纯取证窗）。

覆盖：
- Q1: Campaigns.w3p 玩家战役档案读写（FUN_6f20db00 / FUN_6f211aa0 / FUN_6f189c80 / FUN_6f189740 /
      FUN_6f18c4e0 / FUN_6f18c280 / FUN_6f18c230 / FUN_6f18b0b0 / FUN_6f18b3c0）
- Q2: CustomCampaign .w3n 进屏 7（FUN_6f2d9fd0 / FUN_6f2e5d40 / FUN_6f20e230 / FUN_6f2eae90 /
      Campaign case 0x15 Cancel 分叉）
- Q3: LoadSaved (.w3z) / ViewReplay (.w3g) 选中行回调填入 MapInfoPane
      （FUN_6f2dc0a0 / FUN_6f2dbb90 / FUN_6f2e74c0 / FUN_6f2e4ff0）
- Q4: war3map.mmp 二进制解析与小地图图标光栅叠加（FUN_6f6ef6b0 / FUN_6f6ee3d0 / FUN_6f6f19a0 /
      FUN_6f709db0 / FUN_6f7082b0 / FUN_6f6f1720 / FUN_6f63e110）
- Q5: CPlayerSlot 5 组控件使能权限矩阵（FUN_6f282960 及跳表 0x6f282a98 与 6 个辅助 getter）

运行：
  PYTHONPATH=D:/code/GameCode/war3rs/.local/pylib python -I evidence/parsers/probe_e0329_menu_sp_closure_static.py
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
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0329-menu-sp-closure-static.txt")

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


def read_u32(va):
    return struct.unpack_from("<I", DATA, va_to_off(va))[0]


def read_f32(va):
    return struct.unpack_from("<f", DATA, va_to_off(va))[0]


def read_cstr(va, maxlen=160):
    off = va_to_off(va)
    end = DATA.find(b"\x00", off, off + maxlen)
    return DATA[off:end].decode("ascii", errors="replace")


def disasm_calls(va, max_bytes=0x300):
    off = va_to_off(va)
    calls = []
    for ins in MD.disasm(DATA[off : off + max_bytes], va):
        if ins.mnemonic == "int3":
            break
        if ins.mnemonic == "call" and ins.op_str.startswith("0x"):
            calls.append(int(ins.op_str, 16))
        elif ins.mnemonic == "jmp" and ins.op_str.startswith("0x") and len(calls) == 0:
            calls.append(int(ins.op_str, 16))
            break
    return calls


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

    # Q1: Campaigns.w3p strings & call chain
    s_prof_dir = read_cstr(0x6F970188)
    s_prof_name = read_cstr(0x6F97019C)
    s_w3p = read_cstr(0x6F9701A8)
    s_w3v = read_cstr(0x6F9670EC)
    s_disk = read_cstr(0x6F9701BC)
    s_sec_fmt = read_cstr(0x6F964A08)
    s_key_fmt = read_cstr(0x6F964A04)
    s_i64_fmt = read_cstr(0x6F964A1C)
    s_wt = read_cstr(0x6F9583E4)
    check("Q1-S1", s_prof_dir == "%sSave\\Profile%d" and s_prof_name == "Profile%d",
          f"dir={s_prof_dir!r}, name={s_prof_name!r}")
    check("Q1-S2", s_w3p == "%s\\Campaigns.w3p" and s_w3v == "Campaigns.w3v",
          f"w3p={s_w3p!r}, w3v={s_w3v!r} (distinct)")
    check("Q1-S3", s_disk == "PROFILE_NEEDDISKSPACE" and s_wt == "wt",
          f"disk_err={s_disk!r}, fopen_mode={s_wt!r}")
    check("Q1-S4", s_sec_fmt == "[%s]\n" and s_key_fmt == "%s=" and s_i64_fmt == "%I64d",
          f"sec={s_sec_fmt!r}, key={s_key_fmt!r}, i64={s_i64_fmt!r}")

    c_save = disasm_calls(0x6F211AA0, 0xB0)
    c_prof_save = disasm_calls(0x6F189C80, 0x90)
    c_i64_read = disasm_calls(0x6F18B0B0, 0x40)
    c_i64_write = disasm_calls(0x6F18B3C0, 0x70)
    check("Q1-C1", 0x6F18B4E0 in c_save and 0x6F18B460 in c_save,
          f"FUN_6f211aa0 calls={[hex(x) for x in c_save]}")
    check("Q1-C2", 0x6F189740 in c_prof_save and 0x6F18C230 in c_prof_save,
          f"FUN_6f189c80 calls={[hex(x) for x in c_prof_save]}")
    check("Q1-C3", 0x6F1897B0 in c_i64_read and 0x6F81913C in c_i64_read,
          f"FUN_6f18b0b0 calls={[hex(x) for x in c_i64_read]}")
    check("Q1-C4", 0x6F1205D4 in c_i64_write and 0x6F189B20 in c_i64_write,
          f"FUN_6f18b3c0 calls={[hex(x) for x in c_i64_write]}")

    # Q2: CustomCampaign OK -> screen 7
    s_nocamp = read_cstr(0x6F9861DC)
    s_key_join = read_cstr(0x6F9701E0)
    c_cc_ok = disasm_calls(0x6F2D9FD0, 0x140)
    c_enter7 = disasm_calls(0x6F2EAE90, 0x210)
    check("Q2-S1", s_nocamp == "NETERROR_NOCAMPAIGNSELECTED" and s_key_join == "%s_%s",
          f"err={s_nocamp!r}, key_fmt={s_key_join!r}")
    check("Q2-C1", all(x in c_cc_ok for x in (0x6F76DD60, 0x6F20E230, 0x6F229DA0, 0x6F22B4A0, 0x6F2E5D40, 0x6F2E41C0)),
          f"FUN_6f2d9fd0 calls={[hex(x) for x in c_cc_ok]}")
    check("Q2-C2", all(x in c_enter7 for x in (0x6F76DD60, 0x6F20E230, 0x6F214490, 0x6F28B160)),
          f"FUN_6f2eae90 calls={[hex(x) for x in c_enter7]}")

    # Q3: ViewReplay / LoadSaved case 2
    c_vr2 = disasm_calls(0x6F2DC0A0, 0x150)
    c_ls2 = disasm_calls(0x6F2DBB90, 0x140)
    s_pct_d = read_cstr(0x6F952FB0)
    check("Q3-C1", all(x in c_vr2 for x in (0x6F292200, 0x6F30EAB0, 0x6F30E360, 0x6F283400, 0x6F2E74C0, 0x6F0AA130)) and s_pct_d == "%d",
          f"ViewReplay case2 calls={[hex(x) for x in c_vr2]}, fmt={s_pct_d!r}")
    check("Q3-C2", all(x in c_ls2 for x in (0x6F292200, 0x6F1BB0F0, 0x6F22FB40, 0x6F1BFBA0, 0x6F2E4FF0, 0x6F1C62B0, 0x6F2E74C0)),
          f"LoadSaved case2 calls={[hex(x) for x in c_ls2]}")

    # Q4: war3map.mmp
    s_mmp = read_cstr(0x6FA56F28)
    s_we_art = read_cstr(0x6FA56D64)
    icon_keys = [
        read_cstr(0x6FA56CEC),
        read_cstr(0x6FA56CFC),
        read_cstr(0x6FA56D18),
        read_cstr(0x6FA56D2C),
        read_cstr(0x6FA56D48),
    ]
    c_white = read_u32(0x6FB6A508)
    f_one = read_f32(0x6F950D8C)
    f_255 = read_f32(0x6F956AB0)
    check("Q4-S1", s_mmp == ".mmp" and s_we_art == "WorldEditArt",
          f"ext={s_mmp!r}, section={s_we_art!r}")
    check("Q4-S2", icon_keys == [
        "MinimapIconGold",
        "MinimapIconNeutralBuilding",
        "MinimapIconStartLoc",
        "MinimapIconCreepCampSmall",
        "MinimapIconCreepCampLarge",
    ], f"icon_keys={icon_keys}")
    check("Q4-S3", c_white == 0xFFFFFFFF and f_one == 1.0 and f_255 == 255.0,
          f"white={c_white:#x}, one={f_one}, f255={f_255}")

    # Q5: FUN_6f282960 jumptable
    jt = [read_u32(0x6F282A98 + i * 4) for i in range(5)]
    check("Q5-JT", jt == [0x6F282A27, 0x6F282A4B, 0x6F282A63, 0x6F282A67, 0x6F282A74],
          f"jumptable={[hex(x) for x in jt]}")

    header = [
        f"E-0329 Static Probe Summary: {passed}/{total} PASS",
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
