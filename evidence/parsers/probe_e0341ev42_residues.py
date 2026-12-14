# -*- coding: utf-8 -*-
"""MENU-EV42（E-0341 增补 EV22）探针：EV21 新沿留全量清账＋UI→NetProviderBNET::slot3 静态贯通。

零桥 capstone + PE32 直读 + IAT 走链 + 全 .text E8/E9/dword/FF15 普查 + 在档 raw 消费
（ev62-a..d 本窗 4 job 69 调用零 isError；在库 join 零重证：E-0067 e67b-slots 161340、
E-0092 e92d-savequeue4 1642c0 & 166c80、E-0231 e0231b-engineloop 1648a0、E-0176/E-0216/
E-0226 05e110/05e410、E-0180 154680、E-0271 30e610/840080/83fa50、E-0273 2c8120、
E-0313 0e59f0）。
运行：python -I evidence/parsers/probe_e0341ev42_residues.py --write|--check
摘要：evidence/summaries/e0341ev42-residues.txt（--write/--check 双跑逐字节同哈希）。
"""
import hashlib
import importlib.util
import io
import json
import os
import struct
import sys

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", newline="\n")

_spec = importlib.util.spec_from_file_location(
    "cells", os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py")
)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)
import capstone

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev42-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

RAW_DIR = os.path.join("evidence", "raw")
RAW_JOBS = [
    "out-20261214110649-ev62-a-iopool-bodies-0fjw.json",
    "out-20261214110718-ev62-b-044-composite-xr3v.json",
    "out-20261214110719-ev62-c-dns-prims-kha2.json",
    "out-20261214110720-ev62-d-slot3-chain-7qtw.json",
    "out-20261214122704-ev62-e-ev22-followups-w57y.json",
]
JOIN_RAWS = [
    ("e67b-slots", "out-20261110134636-e67b-slots-06lm.json", "0x6f161340"),
    ("e92d-savequeue4", "out-20261111024732-e92d-savequeue4-511s.json", "0x6f1642c0"),
    ("e0231b-engineloop", "out-20261114051421-e0231b-engineloop-p2n0.json", "0x6f1648a0"),
]

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit("[{}] {}{}".format("PASS" if cond else "FAIL", name, ("  " + detail) if detail else ""))


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def rb(va, n):
    o = img.va2off(va)
    return img.data[o : o + n]


def dw(va):
    return struct.unpack_from("<I", img.data, img.va2off(va))[0]


def cstr(va):
    o = img.va2off(va)
    end = img.data.find(b"\x00", o)
    return img.data[o:end].decode("ascii", errors="replace")


def text_op_census(op_byte, target):
    data = img.data[img.traw : img.traw + img.tn]
    hits = []
    for k in range(len(data) - 4):
        if data[k] == op_byte:
            if img.tva + k + 5 + struct.unpack_from("<i", data, k + 1)[0] == target:
                hits.append(img.tva + k)
    return hits


def dword_census_text(value):
    pat = struct.pack("<I", value)
    data = img.data[img.traw : img.traw + img.tn]
    hits = []
    pos = 0
    while True:
        k = data.find(pat, pos)
        if k < 0:
            break
        hits.append(img.tva + k)
        pos = k + 1
    return hits


def e8_in_range(lo, hi):
    o0 = img.va2off(lo)
    hits = []
    for k in range(hi - lo - 4):
        if img.data[o0 + k] == 0xE8:
            site = lo + k
            tgt = site + 5 + struct.unpack_from("<i", img.data, o0 + k + 1)[0]
            if img.tva <= tgt < img.tva + img.tn:
                hits.append((site, tgt))
    return hits


def ff15_in_range(lo, hi):
    o0 = img.va2off(lo)
    hits = []
    for k in range(hi - lo - 5):
        if img.data[o0 + k : o0 + k + 2] == bytes.fromhex("ff15"):
            site = lo + k
            slot = struct.unpack_from("<I", img.data, o0 + k + 2)[0]
            hits.append((site, slot, img.iat.get(slot, "")))
    return hits


def load_raw_summary():
    total_calls = 0
    err_calls = 0
    subjects_ok = True
    decomp = {}
    infos = {}
    callers = {}
    resolves = {}
    raw_digests = []
    for fn in RAW_JOBS:
        p = os.path.join(RAW_DIR, fn)
        raw_bytes = open(p, "rb").read()
        raw_digests.append((fn, hashlib.sha256(raw_bytes).hexdigest()))
        d = json.loads(raw_bytes.decode("utf-8"))
        for r in d["results"]:
            total_calls += 1
            call = r.get("call") or {}
            tool = call.get("tool")
            args = call.get("args") or {}
            res = r.get("result") or {}
            if res.get("isError"):
                err_calls += 1
                continue
            c0 = json.loads(res["content"][0]["text"])
            subj = (c0.get("subject") or {}).get("digest", {}).get("sha256")
            if subj and subj != GAME_DLL_SHA256:
                subjects_ok = False
            nr = c0.get("normalized_result")
            if tool == "batch_decompile":
                for it in nr.get("items", []):
                    if it.get("status") == "ok":
                        decomp[it["address"].lower()] = it.get("pseudocode", "")
            elif tool == "procedure_info":
                infos[args["procedure"].lower()] = nr
            elif tool == "procedure_callers":
                callers[args["procedure"].lower()] = [
                    (x.get("address") if isinstance(x, dict) else x).lower() for x in nr
                ]
            elif tool == "resolve_containing_procedure":
                proc = nr.get("procedure") or {}
                resolves[args["address"].lower()] = (
                    bool(nr.get("found")),
                    (proc.get("address") or "").lower() or None,
                )
    return total_calls, err_calls, subjects_ok, decomp, infos, callers, resolves, raw_digests


# ==============================================================================
# S0: Binary identity + ev62-a..d raw + in-library raw join checks
# ==============================================================================
emit("# MENU-EV42 (E-0341 EV22) Static Verification Summary")
emit(f"target: Game.dll sha256={img.sha256}")
check("S0.game_dll_sha256", img.sha256 == GAME_DLL_SHA256, img.sha256)

total_calls, err_calls, subjects_ok, decomp, infos, callers, resolves, raw_digests = load_raw_summary()
for fn, dig in raw_digests:
    emit(f"raw: {fn} sha256={dig}")
check("S0.ev62_5jobs_86calls_zero_err", total_calls == 86 and err_calls == 0, f"calls={total_calls} err={err_calls}")
check("S0.ev62_subjects_match", subjects_ok, "all Game.dll sha256")
check("S0.ev62_decomp_46_ok", len(decomp) == 46, f"decomp={len(decomp)}")

for label, fn, expect_addr in JOIN_RAWS:
    p = os.path.join(RAW_DIR, fn)
    raw_txt = open(p, "r", encoding="utf-8").read()
    check(f"S0.join_raw_{label}", expect_addr in raw_txt.lower(), f"{fn} has {expect_addr}")

# ==============================================================================
# S1: UI -> NetProviderBNET::slot3 full chain + twin slot12/slot13 closure
# ==============================================================================
emit("\n## S1: UI -> NetProviderBNET::slot3 & NetProvider slot12/slot13 twins")
# FUN_6f83fa50 (27B): mov ecx, 0xe; call 6f04efb0; ... call [edx+0xc]
check(
    "S1.83fa50_bytes_27B",
    rb(0x6F83FA50, 27)
    == bytes.fromhex("568bf1b90e000000e853f580ff85c074088b108bc856ff520c5ec3"),
    "27B exact prologue..ret including FF 52 0C @0x6f83fa66",
)
c_fa50_e8 = text_op_census(0xE8, 0x6F83FA50)
check("S1.83fa50_unique_e8_30e7ea", c_fa50_e8 == [0x6F30E7EA], f"e8={[hex(x) for x in c_fa50_e8]}")
check(
    "S1.83fa50_rea_caller_30e610",
    callers.get("0x6f83fa50") == ["0x6f30e610"] and resolves.get("0x6f30e7ea") == (True, "0x6f30e610"),
    f"rea={callers.get('0x6f83fa50')} resolve={resolves.get('0x6f30e7ea')}",
)

# Exhaustive census of all 44 mov ecx,0xe; call 6f04efb0 sites -> only 83fa50 calls [+0xc] on provider*
data_t = img.data[img.traw : img.traw + img.tn]
pat_0e = bytes.fromhex("b90e000000")
sites_0e = []
slot3_0e = []
for k in range(20, len(data_t) - 5):
    if data_t[k] == 0xE8:
        va = img.tva + k
        if va + 5 + struct.unpack_from("<i", data_t, k + 1)[0] == 0x6F04EFB0:
            if pat_0e in data_t[k - 16 : k]:
                sites_0e.append(va)
                o = img.va2off(va)
                for ins in md.disasm(img.data[o : o + 0x20], va):
                    if ins.mnemonic in ("call", "jmp") and "+ 0xc]" in ins.op_str:
                        slot3_0e.append((va, ins.address))
                        break
check("S1.slot0e_getter_44_sites", len(sites_0e) == 44, f"count={len(sites_0e)}")
check(
    "S1.slot0e_unique_slot3_dispatch_83fa50",
    slot3_0e == [(0x6F83FA58, 0x6F83FA66)],
    f"slot3_0e={[(hex(a), hex(b)) for a, b in slot3_0e]}",
)

# FUN_6f840560 disambiguation: 52B -> call [edx+0x60] (slot24), unique caller 0x6f28399a in FUN_6f283860
check("S1.840560_slot24_ff5260", rb(0x6F840580, 3) == bytes.fromhex("ff5260"), "call [edx+0x60]")
check(
    "S1.840560_caller_283860",
    text_op_census(0xE8, 0x6F840560) == [0x6F28399A]
    and callers.get("0x6f840560") == ["0x6f283860"]
    and resolves.get("0x6f28399a") == (True, "0x6f283860"),
    "disambiguated from slot3",
)

# BNET factory & ctor chain: 2c8120 (0x6f2c81e1) -> 30e610 -> 840080 ('BNET') -> 847440 -> 846f30 (vft 0x6fa67580)
check(
    "S1.bnet_vft_text_2_refs",
    dword_census_text(0x6FA67580) == [0x6F846F72, 0x6F8470CC],
    f"refs={[hex(x) for x in dword_census_text(0x6FA67580)]}",
)
check(
    "S1.bnet_ctor_factory_chain",
    text_op_census(0xE8, 0x6F846F30) == [0x6F847492]
    and callers.get("0x6f846f30") == ["0x6f847440"]
    and text_op_census(0xE8, 0x6F847440) == [0x6F8400DB]
    and callers.get("0x6f847440") == ["0x6f840080"]
    and resolves.get("0x6f2c81e1") == (True, "0x6f2c8120"),
    "2c8120->30e610->840080->847440->846f30",
)
check(
    "S1.bnet_slot3_8473d0_vft_and_pure_virtual",
    dw(0x6FA67580 + 12) == 0x6F8473D0
    and dw(0x6FA67760 + 12) == 0x6F771134
    and callers.get("0x6f8473d0") == []
    and text_op_census(0xE8, 0x6F8473D0) == [],
    "BNET slot3=0x6f8473d0, BASE slot3=0x6f771134 (_purecall), 0 direct callers",
)

# Twin slot12 closure (E-0338): 6f2dc570 (StartGame) -> 6f30d5c0 (je 0x6f83fa30) -> 6f84ed30 (jmp [eax+0x30])
check(
    "S1.30d5c0_je_83fa30_twin_slot12",
    text_op_census(0xE8, 0x6F30D5C0) == [0x6F2DC6D0]
    and rb(0x6F30D5DA, 6) == bytes.fromhex("0f8450245300")
    and rb(0x6F83FA30, 22) == bytes.fromhex("b90e000000e876f580ff85c074078bc8e9ebf20000c3")
    and rb(0x6F84ED30, 11) == bytes.fromhex("8b89b40200008b01ff6030"),
    "30d5c0 je 83fa30 -> jmp 84ed30 -> jmp [eax+0x30] (slot12 twin to 852150 slot13)",
)

# ==============================================================================
# S2: I/O Pool, IOCP Startup & Bootstrap Family
# ==============================================================================
emit("\n## S2: I/O Pool, IOCP Startup & Bootstrap Family")
check(
    "S2.166fe0_pool2_worker_829B_zero_direct",
    infos["0x6f166fe0"]["length"] == 829
    and infos["0x6f166fe0"]["basicblock_count"] == 41
    and text_op_census(0xE8, 0x6F166FE0) == []
    and text_op_census(0xE9, 0x6F166FE0) == []
    and callers.get("0x6f166fe0") == []
    and resolves.get("0x6f16695e") == (True, "0x6f1668d0"),
    "spawned via _beginthreadex @0x6f16695e in 1668d0",
)
check(
    "S2.161b70_iocp_host_119B_caller_161340",
    infos["0x6f161b70"]["length"] == 119
    and infos["0x6f161b70"]["basicblock_count"] == 10
    and text_op_census(0xE8, 0x6F161B70) == [0x6F16151E]
    and callers.get("0x6f161b70") == ["0x6f161340"]
    and rb(0x6F161B83, 6) == bytes.fromhex("f7c300000040"),
    "test ebx,0x40000000 -> call 161ab0 -> [esi+0x618]",
)
ff_ab0 = ff15_in_range(0x6F161AB0, 0x6F161B0B)
check(
    "S2.161ab0_iocp_create_and_getsysinfo",
    len(ff_ab0) == 2
    and ff_ab0[0][2] == "KERNEL32.dll!CreateIoCompletionPort"
    and ff_ab0[1][2] == "KERNEL32.dll!GetSystemInfo"
    and rb(0x6F161B01, 4) == bytes.fromhex("03c9890f"),
    f"iat={[(hex(a), n) for a, _, n in ff_ab0]} 2*nProcs",
)
check(
    "S2.161340_thunk_164890_5_callers",
    text_op_census(0xE8, 0x6F161340) == []
    and text_op_census(0xE9, 0x6F161340) == [0x6F164890]
    and resolves.get("0x6f164890") == (True, "0x6f164890")
    and text_op_census(0xE8, 0x6F164890) == [0x6F30E54C, 0x6F7B04F5, 0x6F845F52, 0x6F84AE93]
    and text_op_census(0xE9, 0x6F164890) == [0x6F878CB7],
    "E-0067/E-0231 join; E8x4 + E9 6f878cb7 (<- 6f2f19f4)",
)
check(
    "S2.1642c0_unique_caller_87925e_e0092_join",
    text_op_census(0xE8, 0x6F1642C0) == [0x6F87925E]
    and text_op_census(0xE9, 0x6F1642C0) == [],
    "AsyncFile ctx ctor FUN_6f8791d0 -> 1642c0 -> 1607a0",
)
check(
    "S2.164b00_38B_sleep_or_iocp_tailjmp",
    rb(0x6F164B00, 38)
    == bytes.fromhex(
        "558bec83790c0074075dff2588e1946f83b9180600000074065de9d1d0ffff5dff2588e1946f"
    )
    and img.iat.get(0x6F94E188) == "KERNEL32.dll!Sleep"
    and text_op_census(0xE8, 0x6F164B00) == [0x6F1648AC],
    "unique caller 0x6f1648ac in FUN_6f1648a0 (E-0231); tail-jmp Sleep vs 161bf0",
)

# ==============================================================================
# S3: LOOP Pump Upstream/Downstream & Queue Drain Family
# ==============================================================================
emit("\n## S3: LOOP Pump Upstream/Downstream & Queue Drain Family")
check(
    "S3.163220_loop_init_95B",
    infos["0x6f163220"]["length"] == 95
    and infos["0x6f163220"]["basicblock_count"] == 5
    and text_op_census(0xE8, 0x6F163220) == [0x6F1614BC]
    and callers.get("0x6f163220") == ["0x6f161340"],
    "bit 0x01 in 161340; CreateEventA->[+0x24] + _beginthreadex(163420)->[+0x20]",
)
check(
    "S3.163180_mss_recycler_160B",
    infos["0x6f163180"]["length"] == 160
    and text_op_census(0xE8, 0x6F163180) == [0x6F163624]
    and resolves.get("0x6f163624") == (True, "0x6f163420")
    and "0x5b4" in decomp["0x6f163180"],
    "0x5b4 (1460B) free-list recycler; unique caller 163420",
)
e8_f450 = [t for _, t in e8_in_range(0x6F15F450, 0x6F15F450 + 326)]
check(
    "S3.15f450_stream_reassembler_326B",
    infos["0x6f15f450"]["length"] == 326
    and text_op_census(0xE8, 0x6F15F450) == [0x6F1635F4]
    and resolves.get("0x6f1635f4") == (True, "0x6f163420")
    and e8_f450.count(0x6F164180) == 2,
    "0x5b4 residual buf [+0x84], FUN_6f164180 x2, error vt+0x24",
)
check(
    "S3.1604a0_47B_disconnect_helper_11_callers",
    infos["0x6f1604a0"]["length"] == 47
    and len(text_op_census(0xE8, 0x6F1604A0)) == 11
    and rb(0x6F1604A8, 3) == bytes.fromhex("ff5024"),
    "vt+0x24 + 162280(this,4) + cond 1641d0 + 160090",
)
check(
    "S3.15f400_iocp_file_65B_caller_161bf0",
    rb(0x6F15F400, 6) == bytes.fromhex("558bec83ec20")
    and rb(0x6F15F43E, 3) == bytes.fromhex("c20800")
    and text_op_census(0xE8, 0x6F15F400) == [0x6F161CF5]
    and resolves.get("0x6f161cf5") == (True, "0x6f161bf0")
    and [t for _, t in e8_in_range(0x6F15F400, 0x6F15F441)] == [0x6F15F2E0, 0x6F166BA0],
    "ret 8; 15f2e0 != -1 -> 166ba0",
)
c_7b10 = text_op_census(0xE8, 0x6F167B10)
check(
    "S3.167b10_drain_142B_6_callers",
    infos["0x6f167b10"]["length"] == 142
    and c_7b10 == [0x6F15E042, 0x6F15E054, 0x6F15E557, 0x6F15E569, 0x6F163784, 0x6F163876],
    f"4 in 15df40 + 2 in 163420; InterlockedDecrement [+0x2c]",
)

# ==============================================================================
# S4: 0x44 Five Inner Walkers + Six Elem Readers + Three Composite Hosts + W30 ③④
# ==============================================================================
emit("\n## S4: 0x44 Walkers, Element Readers, Composite Hosts & W30 Obs ③④ Closure")
WALKER_MAP = [
    ("DESC_idx3", 0x6F794EC0, 0x6F794C80, [0x6F794F34], "FUN_6f793b70", "FUN_6f78eab0"),
    ("LADR_idx4", 0x6F794FB0, 0x6F794D10, [0x6F795024], "FUN_6f793c00", "FUN_6f78eb10"),
    ("MAP_idx1", 0x6F7950A0, 0x6F794DA0, [0x6F795114], "FUN_6f793c90", "FUN_6f78eb60"),
    ("TYPE_idx2", 0x6F795190, 0x6F794E30, [0x6F795204], "FUN_6f793d90", "FUN_6f78ebe0"),
]
for tag, parent, walker, expect_e8, grow_fn, elem_fn in WALKER_MAP:
    e8 = text_op_census(0xE8, walker)
    pc = decomp[hex(walker)]
    check(
        f"S4.walker_{tag}",
        e8 == expect_e8 and grow_fn in pc and elem_fn in pc,
        f"{hex(parent)}->{hex(walker)} e8={[hex(x) for x in e8]} grow={grow_fn} elem={elem_fn}",
    )

# URL idx0: 795410 -> 78ec00 (W30 obs ④ formal adjudication!)
e8_ec00 = text_op_census(0xE8, 0x6F78EC00)
pc_ec00 = decomp["0x6f78ec00"]
check(
    "S4.walker_URL_idx0_78ec00_w30_obs4_adjudicated",
    e8_ec00 == [0x6F78EA56, 0x6F795481] and pc_ec00.count("FUN_6f04dcb0") == 4 and "0x104" in pc_ec00,
    f"795410(URL idx0)->78ec00(4x cstr 0x104); e8={[hex(x) for x in e8_ec00]}",
)

# Six element readers
ELEM_MAP = [
    ("78d860_CLANLADDER", 0x6F78D860, [0x6F78CA1C], ["FUN_6f04d4f0", "FUN_6f83e020"]),
    ("78d880_CLANRACE", 0x6F78D880, [0x6F78CACE], ["FUN_6f04d4f0"]),
    ("78d8a0_LADDER", 0x6F78D8A0, [0x6F78CB7C], ["FUN_6f04d4f0", "FUN_6f83e070"]),
    ("78d8c0_RACE", 0x6F78D8C0, [0x6F78CC2E], ["FUN_6f04d420"]),
    ("78ea10_ICONDATA", 0x6F78EA10, [0x6F78CD5C], ["FUN_6f04d4f0", "FUN_6f04d3b0", "FUN_6f04d420"]),
    ("78d8e0_CASE4_3RD", 0x6F78D8E0, [0x6F78CCA7], ["FUN_6f04d4f0", "FUN_6f83e070", "FUN_6f83dee0", "FUN_6f78c7e0"]),
]
for tag, fn, expect_e8, tokens in ELEM_MAP:
    e8 = text_op_census(0xE8, fn)
    pc = decomp[hex(fn)]
    check(
        f"S4.elem_{tag}",
        e8 == expect_e8 and all(t in pc for t in tokens),
        f"e8={[hex(x) for x in e8]}",
    )

# Three composite hosts -> 0x6f2f UI Glue band
COMP_MAP = [
    ("78da30_case4", 0x6F78DA30, 0x6F2F3666, "0x6f2f35d0", ["FUN_6f78caf0", "FUN_6f78cba0", "FUN_6f78cc50"]),
    ("78da80_case8", 0x6F78DA80, 0x6F2F3791, "0x6f2f3710", ["FUN_6f78c990", "FUN_6f78ca40"]),
    ("78e410_case9", 0x6F78E410, 0x6F2F58FC, "0x6f2f5890", ["FUN_6f78ccd0"]),
]
for tag, fn, site, host, sub_fns in COMP_MAP:
    e8 = text_op_census(0xE8, fn)
    pc = decomp[hex(fn)]
    check(
        f"S4.comp_{tag}",
        e8 == [site] and resolves.get(hex(site)) == (True, host) and all(s in pc for s in sub_fns),
        f"caller {hex(site)} in {host}",
    )

# W30 obs ③ closure: Ghidra reports 2 callers; other 2 E8 sites are real unanalyzed mirror functions!
UNANALYZED_MIRRORS = [
    ("795730", 0x6F795730, 0x6F795743, "cc"),
    ("797cf0", 0x6F797CF0, 0x6F797D1C, "cc"),
    ("7a8cc0", 0x6F7A8CC0, 0x6F7A8CD3, "c3"),
    ("7a9690", 0x6F7A9690, 0x6F7A96BC, "cc"),
]
for tag, entry, site, pad in UNANALYZED_MIRRORS:
    check(
        f"S4.w30_obs3_mirror_{tag}",
        rb(entry - 1, 1) == bytes.fromhex(pad)
        and rb(entry, 6) == bytes.fromhex("56578bf28bf9")
        and resolves.get(hex(site)) == (False, None),
        f"real {pad}+56578bf28bf9 mirror fn; Ghidra unanalyzed (resolve=False)",
    )
check(
    "S4.w30_obs3_six_readers_all_4_e8_vs_2_rea",
    all(
        len(text_op_census(0xE8, a)) == 4 and len(callers.get(hex(a), [])) == 2
        for a in [0x6F78C990, 0x6F78CA40, 0x6F78CAF0, 0x6F78CBA0, 0x6F78CCD0, 0x6F78CC50]
    ),
    "all 6 readers: 4 real .text E8 sites vs 2 Ghidra procedure_callers",
)

# ==============================================================================
# S5: DNS Primitives Family (6 funcs)
# ==============================================================================
emit("\n## S5: DNS Primitives Family")
check(
    "S5.162e70_dns_list_find_34B",
    infos["0x6f162e70"]["length"] == 34
    and text_op_census(0xE8, 0x6F162E70) == [0x6F160C52, 0x6F160CF3, 0x6F160D9B, 0x6F160E6F]
    and "0x630" in decomp["0x6f162e70"],
    "4 E8 all inside 160bf0; walks [ctx+0x630] matching [node+0x10]",
)
check(
    "S5.163ad0_sockaddr16_grow_new",
    text_op_census(0xE8, 0x6F163AD0) == [0x6F160D01, 0x6F160E06]
    and "0x10" in decomp["0x6f163ad0"]
    and "FUN_6f164ec0" in decomp["0x6f163ad0"],
    "2 E8 in 160bf0; TSGrowableArray<sockaddr16>::NewElement stride 0x10",
)
check(
    "S5.1644b0_ip_port_str_sockaddr",
    text_op_census(0xE8, 0x6F1644B0) == [0x6F160CD6]
    and "inet_addr" in decomp["0x6f1644b0"]
    and "htons" in decomp["0x6f1644b0"]
    and "Ordinal_571" in decomp["0x6f1644b0"],
    "unique E8 0x6f160cd6 in 160bf0; AF_INET(2)+htons+inet_addr",
)
check(
    "S5.164450_u32_port_sockaddr_46B_8_callers",
    infos["0x6f164450"]["length"] == 46
    and len(text_op_census(0xE8, 0x6F164450)) == 8
    and "htons" in decomp["0x6f164450"],
    "8 E8 callers; 0x6f7ad869 inside unanalyzed 15B stub 0x6f7ad860",
)
check(
    "S5.15da60_semicolon_host_append",
    text_op_census(0xE8, 0x6F15DA60) == [0x6F160D25, 0x6F160DAE]
    and "0x3b" in decomp["0x6f15da60"]
    and "0x3fb" in decomp["0x6f15da60"],
    "2 E8 in 160bf0; W32\\OsTcp.cpp:0x3fb/0x402 ';' join at [req+0x24]",
)
check(
    "S5.0e59f0_growable_ptr_67B_e0313_join",
    infos["0x6f0e59f0"]["length"] == 67
    and text_op_census(0xE8, 0x6F0E59F0) == [0x6F160D15, 0x6F160E19, 0x6F26C772, 0x6F7ECA12]
    and resolves.get("0x6f26c772") == (True, "0x6f26c6a0")
    and resolves.get("0x6f7eca12") == (True, "0x6f7ec9b0"),
    "E-0313 join; TSGrowableArray<u32/ptr>::NewElement stride 4",
)

# ==============================================================================
# S6: _beginthreadex 8/8 & FUN_6f157530 5/5 COMPLETE CLOSURE
# ==============================================================================
emit("\n## S6: _beginthreadex 8/8 & FUN_6f157530 5/5 Complete Closure")
check(
    "S6.169b10_sndloader_196B",
    infos["0x6f169b10"]["length"] == 196
    and text_op_census(0xE8, 0x6F169B10) == []
    and text_op_census(0xE9, 0x6F169B10) == [0x6F169815]
    and callers.get("0x6f169b10") == ["0x6f169810"]
    and cstr(0x6F963B34) == "SndLoader"
    and cstr(0x6F963AFC) == "W32\\OsISndCache.cpp",
    "5th/final FUN_6f157530 caller = W32\\OsISndCache.cpp:0x229 SndLoader",
)
check(
    "S6.15df40_core_dispatch_worker_2357B",
    infos["0x6f15df40"]["length"] == 2357
    and infos["0x6f15df40"]["basicblock_count"] == 133
    and text_op_census(0xE8, 0x6F15DF40) == []
    and text_op_census(0xE9, 0x6F15DF40) == []
    and resolves.get("0x6f15df0e") == (True, "0x6f15dec0")
    and "0x54c" in decomp["0x6f15df40"]
    and "0x620" in decomp["0x6f15df40"]
    and "FUN_6f167b10" in decomp["0x6f15df40"]
    and "TerminateThread" in decomp["0x6f15df40"],
    "spawned @0x6f15df0e in FUN_6f15dec0; OsTcp core completion + DNS reaper",
)
check(
    "S6.beginthreadex_15af12_in_15aea0_asyncfile",
    resolves.get("0x6f15af12") == (True, "0x6f15aea0"),
    "spawns FUN_6f166c80 (AsyncFile worker, E-0080/E-0082/E-0092 join)",
)

# Verify exact 8 _beginthreadex FF15 sites across .text
bt_sites = []
pat_bt = bytes.fromhex("ff15") + struct.pack("<I", 0x6F94E3EC)
pos = 0
while True:
    k = data_t.find(pat_bt, pos)
    if k < 0:
        break
    bt_sites.append(img.tva + k)
    pos = k + 1
check(
    "S6.beginthreadex_8_of_8_closed",
    bt_sites == [
        0x6F157540,
        0x6F15AF12,
        0x6F15DF0E,
        0x6F160B01,
        0x6F163253,
        0x6F164BB8,
        0x6F166906,
        0x6F16695E,
    ],
    f"8/8 closed: {[hex(x) for x in bt_sites]}",
)

# ==============================================================================
# S7: EV22 Continuation Batch (ev62-e) — Component RTTI, Dtor Chain, Event Post
# ==============================================================================
emit("\n## S7: EV22 Continuation — NetClient Component, Dtor Chain, CDataStore Event Post")
# 8B component ctor writes NetClient primary vtable; RTTI walk (COL offset=0 => primary)
col_comp = dw(0x6FA678D8 - 4)
td_comp = dw(col_comp + 0xC)
check(
    "S7.component_ctor_vft_rtti_netclient",
    rb(0x6F858290, 15) == bytes.fromhex("c701d878a66f8bc1c7410400000000")
    and col_comp == 0x6FACF61C
    and dw(col_comp + 4) == 0
    and td_comp == 0x6FBB7444
    and cstr(td_comp + 8) == ".?AUNetClient@Net@@",
    "[provider+0x2b4] 8B component = Net::NetClient (primary vtable 0x6fa678d8)",
)
check(
    "S7.component_ctor_3_provider_ctors",
    callers.get("0x6f858290") == ["0x6f845970", "0x6f846f30", "0x6f84a360"],
    "LOOP/BNET/LTCP ctors all build the NetClient component",
)
check(
    "S7.component_vtable_true_base_18_slots",
    dw(0x6FA678D8 + 0xC) == 0x6F85CDE0
    and dw(0x6FA678D8 + 0x30) == 0x6F85A400
    and dw(0x6FA678D8 + 0x34) == 0x6F864A50
    and cstr(0x6FA67920) == "NetClient.cpp",
    "true slot3=85cde0(E-0341 fact2 join), slot12=85a400, slot13=864a50; tail tag @0x6fa67920",
)
# 84ed30 tail target = true slot12 (zero direct callers => pure vtable); e0341 fact7 base-shift candidate
check(
    "S7.slot12_85a400_pure_vtable",
    text_op_census(0xE8, 0x6F85A400) == []
    and text_op_census(0xE9, 0x6F85A400) == []
    and dw(0x6FA67908) == 0x6F85A400
    and callers.get("0x6f85a400") == []
    and "0x130" in decomp["0x6f85a400"]
    and "0x244" in decomp["0x6f85a400"]
    and "FUN_6f855bb0" in decomp["0x6f85a400"],
    "state==4 arm -> 855bb0; sole .text ref = vtable slot @0x6fa67908",
)
check(
    "S7.slot13_864a50_w13_join",
    "FUN_6f855f30" in decomp["0x6f864a50"]
    and "3 < *(int *)(iVar2 + 0x130)" in decomp["0x6f864a50"]
    and "6" in decomp["0x6f864a50"],
    "state 4..5 arm -> 855f30 (W13 slot13 join)",
)
# Event post: 850240 -> 84bba0 builds CDataStore with recycled tag, posts via 850ab0
ev_tag_off = img.data.find(b"EngineNet#Recycled#Event#Data")
ev_tag_va = None
for name, va0, vsz, raw, rsz, _x in img.secs:
    if raw <= ev_tag_off < raw + rsz:
        ev_tag_va = va0 + (ev_tag_off - raw)
        break
check(
    "S7.84bba0_cdatastore_event_post",
    ev_tag_va == 0x6FA6770C
    and "CDataStore::vftable" in decomp["0x6f84bba0"]
    and "FUN_6f850ab0" in decomp["0x6f84bba0"]
    and rb(0x6F85024F, 5) == bytes.fromhex("e84cb9ffff")
    and rb(0x6F84BBDE, 7) == bytes.fromhex("c745d41c21956f"),
    "850240(code)->84bba0: CDataStore + tag 'EngineNet#Recycled#Event#Data' @0x6fa6770c -> 850ab0",
)
check(
    "S7.event_tag_0x6f95211c_rtti_cdatastore",
    cstr(dw(dw(0x6F95211C - 4) + 0xC) + 8) == ".?AVCDataStore@@",
    "84bba0 record head tag = CDataStore RTTI",
)
# BNET dtor chain: vft slot0 (scalar) 847190 -> vector 8470a0 (vft reset + component teardown)
check(
    "S7.bnet_dtor_chain",
    dw(0x6FA67580) == 0x6F847190
    and text_op_census(0xE8, 0x6F8470A0) == [0x6F847196]
    and resolves.get("0x6f847196") == (True, "0x6f847190")
    and rb(0x6F8470CA, 6) == bytes.fromhex("c7068075a66f")
    and "FUN_6f859190" in decomp["0x6f8470a0"]
    and "FUN_6f84e820" in decomp["0x6f8470a0"],
    "slot0 scalar(847190) -> vector(8470a0, 180B): vft reset + 859190 component dtor + 84e820 base",
)
# Mirror composites + sockaddr stub: three-channel zero-reference => dead variants
def _dead(va):
    return (
        text_op_census(0xE8, va) == []
        and text_op_census(0xE9, va) == []
        and dword_census_text(va) == []
    )
check(
    "S7.mirror_composites_dead_5",
    all(_dead(v) for v in [0x6F795730, 0x6F797CF0, 0x6F7A8CC0, 0x6F7A9690, 0x6F7AD860]),
    "E8/E9/dword all zero -> unwired compiler duplicates (parallel to 83fa30)",
)
# 847560 shared arm: slot8+slot5 queries then tail-jmp 7916a0 bucket dispatch
check(
    "S7.847560_shared_arm_7916a0",
    rb(0x6F847565, 3) == bytes.fromhex("ff5020")
    and rb(0x6F84756C, 3) == bytes.fromhex("ff5014")
    and rb(0x6F847576, 5) == bytes.fromhex("e925a1f4ff")
    and "DAT_6fbee698" in decomp["0x6f7916a0"]
    and "FUN_6f7adef0" in decomp["0x6f7916a0"],
    "vt+0x20 + vt+0x14 + jmp 7916a0 (DAT_6fbee698 bucket walk -> 7adef0)",
)
# CBattleNetEvent* containers: Ghidra-named vftables + event ids + composite fills
check(
    "S7.bnet_event_containers_named",
    "CBattleNetEventAnonProfile::vftable" in decomp["0x6f2f35d0"]
    and "0x400900e0" in decomp["0x6f2f35d0"]
    and "FUN_6f78da30" in decomp["0x6f2f35d0"]
    and "CBattleNetEventAnonProfileClan::vftable" in decomp["0x6f2f3710"]
    and "0x400900fa" in decomp["0x6f2f3710"]
    and "FUN_6f78da80" in decomp["0x6f2f3710"]
    and "CBattleNetEventIconList::vftable" in decomp["0x6f2f5890"]
    and "0x400900f7" in decomp["0x6f2f5890"]
    and "FUN_6f78e410" in decomp["0x6f2f5890"]
    and "FUN_6f30ada0" in decomp["0x6f2f35d0"],
    "ANONPROFILE(e0)/IconList(f7)/AnonProfileClan(fa) <- composites 78da30/78e410/78da80",
)
# 169810 tiny wrapper + upstream container
check(
    "S7.169810_wrapper_upstream_pinned",
    rb(0x6F169810, 5) == bytes.fromhex("e85bf5ffff")
    and rb(0x6F169815, 5) == bytes.fromhex("e9f6020000")
    and resolves.get("0x6f144b94") == (True, "0x6f144b50"),
    "call 168d70 + jmp 169b10(SndLoader); caller container = FUN_6f144b50",
)
# thunk callers of OsTcp bootstrap containerized
check(
    "S7.161340_thunk_containers_pinned",
    resolves.get("0x6f2f19f4") == (True, "0x6f2f1980")
    and resolves.get("0x6f7b04f5") == (True, "0x6f7b04a0")
    and resolves.get("0x6f845f52") == (True, "0x6f845f00")
    and resolves.get("0x6f84ae93") == (True, "0x6f84ae40"),
    "NetGameStore zone / 7b04a0 / 845f00 (LOOP) / 84ae40 (LTCP)",
)

# Final summary footer
passed = sum(1 for _, ok, _ in CHECKS if ok)
failed = len(CHECKS) - passed
emit(f"\n# TOTAL: {passed}/{len(CHECKS)} PASS, {failed} FAIL")
body = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
digest = hashlib.sha256(body).hexdigest()
emit_final = body + f"# SHA256_BODY: {digest}\n".encode("utf-8")
file_digest = hashlib.sha256(emit_final).hexdigest()

if MODE == "--write":
    if failed:
        print(f"REFUSE --write: {failed} checks failed!")
        for n, ok, d in CHECKS:
            if not ok:
                print(f"  FAIL {n}: {d}")
        sys.exit(1)
    with open(SUMMARY_REL, "wb") as f:
        f.write(emit_final)
    print(f"WROTE {SUMMARY_REL}: {passed}/{len(CHECKS)} PASS, bytes={len(emit_final)}, sha256={file_digest}")
elif MODE == "--check":
    if failed:
        print(f"FAIL --check: {failed} checks failed!")
        for n, ok, d in CHECKS:
            if not ok:
                print(f"  FAIL {n}: {d}")
        sys.exit(1)
    existing = open(SUMMARY_REL, "rb").read()
    ex_digest = hashlib.sha256(existing).hexdigest()
    if existing != emit_final:
        print(f"MISMATCH {SUMMARY_REL}: got={file_digest} existing={ex_digest}")
        sys.exit(1)
    print(f"CHECK OK {SUMMARY_REL}: {passed}/{len(CHECKS)} PASS, bytes={len(emit_final)}, sha256={file_digest}")
else:
    print(f"Unknown mode: {MODE}")
    sys.exit(2)
