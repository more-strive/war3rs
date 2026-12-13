# -*- coding: utf-8 -*-
"""MENU-EV36（E-0341 增补 EV16）探针：EV15 新沿留续取证。

零桥 capstone + PE 直读 + 在档 raw 消费（ev44-a..f 本窗新投）。
运行：python -I evidence/parsers/probe_e0341ev36_residues.py --write|--check
摘要：evidence/summaries/e0341ev36-residues.txt（--write/--check 双跑逐字节同哈希）。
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
    "cells", os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py"))
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)
import capstone

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev36-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

RAW_DIR = os.path.join("evidence", "raw")
RAW_JOBS = [
    "out-20261213100524-ev44-a-warden-load-9fl8.json",
    "out-20261213100529-ev44-b-vtable-slots-ky5z.json",
    "out-20261213100538-ev44-c-serial-prims-sip0.json",
    "out-20261213100934-ev44-d-ctor-dtor-da70-757f.json",
    "out-20261213101544-ev44-e-ema-ctor-resolve-oa9q.json",
    "out-20261213101624-ev44-f-ema-ctor-bodies-sm94.json",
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
    return img.data[o:o + n]


def hx(b):
    return b.hex()


def dw(va):
    return struct.unpack_from("<I", img.data, img.va2off(va))[0]


def e8s(entry, span):
    o = img.va2off(entry)
    out = []
    for k in range(span):
        if img.data[o + k] == 0xE8:
            site = entry + k
            rel = struct.unpack_from("<i", img.data, o + k + 1)[0]
            out.append((site, site + 5 + rel))
    return out


def e8_map(entry, span):
    return dict(e8s(entry, span))


def imm32_sites(target):
    pat = struct.pack("<I", target)
    hits = []
    i = 0
    while True:
        j = img.data.find(pat, i)
        if j < 0:
            break
        hits.append(img.off2va(j))
        i = j + 1
    return hits


def td_name(col):
    td = dw(col + 0xC)
    return td, rb(td + 8, 72).split(b"\0")[0].decode("ascii", "replace")


def load_raw(name):
    return json.load(open(os.path.join(RAW_DIR, name), encoding="utf-8"))


def raw_text(r):
    return "".join(x.get("text", "") for x in r["result"].get("content", [])
                   if isinstance(x, dict) and x.get("type") == "text")


RAW = {nm: load_raw(nm) for nm in RAW_JOBS}
RAW_A, RAW_B, RAW_C, RAW_D, RAW_E, RAW_F = (RAW_JOBS[0], RAW_JOBS[1], RAW_JOBS[2],
                                            RAW_JOBS[3], RAW_JOBS[4], RAW_JOBS[5])


def batch_items(name):
    """{addr_lower: pseudocode} from the single batch_decompile call of a job."""
    out = {}
    for r in RAW[name]["results"]:
        if r["call"]["tool"] != "batch_decompile":
            continue
        for it in r["result"]["structuredContent"]["normalized_result"]["items"]:
            out[it["address"].lower()] = it.get("pseudocode") or ""
    return out


def norm_of(name, tool, argkey):
    out = {}
    for r in RAW[name]["results"]:
        c = r["call"]
        if c["tool"] == tool and argkey in c["args"]:
            rr = r["result"]
            if rr.get("isError"):
                out[c["args"][argkey].lower()] = None
            else:
                out[c["args"][argkey].lower()] = rr["structuredContent"]["normalized_result"]
    return out


ITEMS = {}
for nm in (RAW_A, RAW_B, RAW_C, RAW_D, RAW_F):
    ITEMS[nm] = batch_items(nm)
INFO_A = norm_of(RAW_A, "procedure_info", "procedure")
CALL_A = norm_of(RAW_A, "procedure_callers", "procedure")
INFO_B = norm_of(RAW_B, "procedure_info", "procedure")
INFO_C = norm_of(RAW_C, "procedure_info", "procedure")
INFO_D = norm_of(RAW_D, "procedure_info", "procedure")
CALL_D = norm_of(RAW_D, "procedure_callers", "procedure")
RES_E = norm_of(RAW_E, "resolve_containing_procedure", "address")
INFO_F = norm_of(RAW_F, "procedure_info", "procedure")
CALL_F = norm_of(RAW_F, "procedure_callers", "procedure")

# ---------------------------------------------------------------- S0: identity
emit("MENU-EV36 probe (E-0341 EV16): EV15 new-residue follow-up, 2026-12-13")
check("S0.dll-hash", img.sha256 == GAME_DLL_SHA256, "Game.dll %s" % img.sha256[:16])
for nm in RAW_JOBS:
    dig = ""
    for r0 in RAW[nm]["results"]:
        t0 = raw_text(r0)
        if '"subject"' in t0:
            dig = json.loads(t0).get("subject", {}).get("digest", {}).get("sha256", "")
            break
    check("S0.subject %s" % nm[4:30], dig == GAME_DLL_SHA256, dig[:16])

# ---------------------------------------------- S1: 850550 trigger face (vft family)
PAIRS = [(0x6FA6751C, 0x6FA67484, "NetProviderLOOP"), (0x6FA67618, 0x6FA67580, "NetProviderBNET"),
         (0x6FA676EC, 0x6FA67654, "NetProviderLTCP"), (0x6FA677F8, 0x6FA67760, "NetProvider")]
TAILS = {"NetProviderLOOP": "NetProviderLOOP.cpp", "NetProviderBNET": "NetProviderBNET.cpp",
         "NetProviderLTCP": "NetProviderLTCP.cpp", "NetProvider": "NetProvider.cpp"}
SHARED_TAIL = [0x6F851170, 0x6F84FCB0, 0x6F84FD80, 0x6F84FA10]
for pair, base, nm in PAIRS:
    check("S1.pair %s" % nm, dw(pair) == 0x6F850B20 and dw(pair + 4) == 0x6F850550,
          "%s=(0x12@%x,0x14@%x)" % (nm, dw(pair), dw(pair + 4)))
    col = dw(base - 4)
    td, nmn = td_name(col)
    kind = "U" if nm == "NetProvider" else "V"
    check("S1.col %s" % nm, nmn == ".?A%s%s@Net@@" % (kind, nm), "COL %x TD %s" % (col, nmn))
    end = base
    k = 0
    while k < 80:
        v = dw(base + 4 * k)
        if not (0x6F040000 <= v < 0x6F950000):
            break
        k += 1
    tail = rb(base + 4 * k, 40).split(b"\0")[0].decode("ascii", "replace")
    check("S1.tail %s" % nm, tail == TAILS[nm], "slots=%d tail=%s" % (k, tail))
    check("S1.shared34-37 %s" % nm, [dw(base + 4 * i) for i in range(34, 38)] == SHARED_TAIL,
          "slots34-37=%s" % [hex(x) for x in SHARED_TAIL])
    s38, s39, s40 = dw(base + 4 * 38), dw(base + 4 * 39), dw(base + 4 * 40)
    expect40 = 0x6F848C90 if nm == "NetProviderBNET" else 0x6F8505B0
    check("S1.slots38-40 %s" % nm, s38 == 0x6F850B20 and s39 == 0x6F850550 and s40 == expect40,
          "38=%x 39=%x 40=%x" % (s38, s39, s40))
check("S1.loop.slot41", dw(0x6FA67484 + 4 * 41) == 0x6F845FB0, "LOOP slot41=0x6f845fb0")
check("S1.bnet.slot41", dw(0x6FA67580 + 4 * 41) == 0x6F847860, "BNET slot41=0x6f847860")
check("S1.ltcp.slot41.tail", dw(0x6FA67654 + 4 * 41) == 0x5074654E, "LTCP slot41=tail string 'NetP'")
check("S1.base.slot41.tail", dw(0x6FA67760 + 4 * 41) == 0x5074654E, "BASE slot41=tail string 'NetP'")
check("S1.imm32.8504b0", imm32_sites(0x6F8504B0) == [], "kind 0x10 wrapper zero imm32 (no vft registration)")
check("S1.imm32.8505b0", imm32_sites(0x6F8505B0) == [0x6FA67524, 0x6FA676F4, 0x6FA67800],
      "kind 0x15 wrapper imm32 = 3 vft slot-40 sites (LOOP/LTCP/BASE)")
check("S1.imm32.848c90", imm32_sites(0x6F848C90) == [0x6FA67620],
      "848c90 imm32 = BNET slot-40 site only")
check("S1.imm32.850550", imm32_sites(0x6F850550) == [0x6FA67520, 0x6FA6761C, 0x6FA676F0, 0x6FA677FC],
      "EV11 join re-pin: 4 .rdata sites")
check("S1.imm32.850b20", imm32_sites(0x6F850B20) == [0x6FA6751C, 0x6FA67618, 0x6FA676EC, 0x6FA677F8],
      "EV11 join re-pin: 4 .rdata sites")

# ------------------------------------------------ S2: FUN_6f848c90 body (BNET slot-40 override)
check("S2.info.848c90", INFO_A["0x6f848c90"]["body"]["ranges"] == [{"start": "0x6f848c90", "end": "0x6f848cd6"}],
      "body [6f848c90,6f848cd6] 71B")
check("S2.bytes.848c90.head", rb(0x6F848C90, 12).hex() == "558bec837d080153568b7514",
      "prologue + cmp [ebp+8],1 gate + push ebx/esi + mov esi,[ebp+0x14]")
check("S2.bytes.848c90.bitgate", rb(0x6F848CA0, 10).hex() == "f786b400000000100000",
      "test [esi+0xb4],0x1000 @0x6f848ca0 (esi=[ebp+0x14]=node)")
check("S2.bytes.848c90.id", rb(0x6F848CAC, 6).hex() == "8b8ba0060000",
      "mov ecx,[ebx+0x6a0] @0x6f848cac (provider id field)")
m = e8_map(0x6F848C90, 71)
check("S2.calls.848c90", m.get(0x6F848CB8) == 0x6F7925F0 and m.get(0x6F848CCC) == 0x6F8505B0,
      "E8 {0x6f848cb8->7925f0 pre-hook, 0x6f848ccc->8505b0 tail} (E15-① join)")
check("S2.ret.848c90", rb(0x6F848CD4, 3).hex() == "c21400", "ret 0x14 @0x6f848cd4 (5 stack params)")
check("S2.pushseq.848c90", rb(0x6F848CBD, 15).hex() == "ff75188bcb56ff7510ff750cff7508",
      "push p5; mov ecx,ebx; push node; push p3; push p2; push p1")

# ------------------------------------------------ S3: FUN_6f7b28f0 registration + dispatcher face
s28 = imm32_sites(0x6F7B28F0)
check("S3.imm32.7b28f0", s28 == [0x6F7ABE18], "unique imm32 site 0x6f7abe18 (push imm32)")
check("S3.push.7b28f0", rb(0x6F7ABE17, 5).hex() == "68f0287b6f", "push 0x6f7b28f0 @0x6f7abe17")
r = RES_E.get("0x6f7abe18") or {}
check("S3.resolve.7abe18", r.get("procedure", {}).get("address") == "0x6f7abce0",
      "0x6f7abe18 in FUN_6f7abce0 (REA ev44-e)")
txt = ITEMS[RAW_F]["0x6f7abce0"]
check("S3.7abce0.case1", "FUN_6f794ad0(iVar1,param_5,param_6,param_7,FUN_6f7b28f0)" in txt,
      "case 1 arm passes 7b28f0 as pump callback to FUN_6f794ad0 (decompile join)")
check("S3.7abce0.case0", "FUN_6f7b8230(param_1,param_2,iVar2)" in txt, "case 0 arm = FUN_6f7b8230")
check("S3.7abce0.callers", CALL_F["0x6f7abce0"] == [], "REA callers [] (global dispatch entry, indirect)")
check("S3.info.7b28f0", INFO_A["0x6f7b28f0"]["body"]["ranges"] == [{"start": "0x6f7b28f0", "end": "0x6f7b2e35"}],
      "body [6f7b28f0,6f7b2e35] 1350B 61 blocks")
txt = ITEMS[RAW_A]["0x6f7b28f0"]
check("S3.7b28f0.case5e", "case 0x5e:" in txt and "FUN_6f7b6600(in_ECX,in_EDX,param_3,param_4)" in txt,
      "dispatcher case 0x5e -> FUN_6f7b6600 (E15-③ 第二装载路 join)")
check("S3.7b28f0.casecount", txt.count("case ") >= 50, "giant op switch >=50 cases (0..0x82)")
check("S3.7b28f0.callers", CALL_A["0x6f7b28f0"] == [], "REA callers [] (callback-registered, indirect)")

# ------------------------------------------ S4: WardenClient interface vtable family (swap idiom)
std_slots = [dw(0x6FA68FE8 + 4 * k) for k in range(13)]
check("S4.std.col", dw(0x6FA68FE4) == 0x6FACFEC0 and td_name(0x6FACFEC0)[1] == ".?AVWardenClient@@",
      "standalone vft 0x6fa68fe8 COL TD .?AVWardenClient@@ (E15-③ join)")
check("S4.std.slots0-4", std_slots[0:5] == [0x6F8852E0, 0x6F8855B0, 0x6F885510, 0x6F8854D0, 0x6F8854F0],
      "E15-③ slots[0..4] re-pin")
check("S4.std.slots5-7", std_slots[5:8] == [0x6F8856F0, 0x6F885690, 0x6F885240],
      "slots 5/6 new + slot7=0x6f885240 (scalar deleting dtor)")
check("S4.std.slots8-12", std_slots[8:13] == [0x6F771134] * 5,
      "slots 8..12 = __purecall x5 (0x6f771134)")
game_col = dw(0x6FA67894)
check("S4.game.col", game_col == 0x6FACF6FC and td_name(game_col)[1] == ".?AUGame@NetClient@Net@@",
      "Game-embedded vft 0x6fa67898 COL TD .?AUGame@NetClient@Net@@")
game_slots = [dw(0x6FA67898 + 4 * k) for k in range(8)]
check("S4.game.slots", game_slots[0:7] == std_slots[0:7] and game_slots[7] == 0x6F859523,
      "Game-embedded slots[0..6]=standalone same fns; slot7=0x6f859523 (adjustor thunk)")
bn_col = dw(0x6FA5D3A4)
check("S4.bn.col", bn_col == 0x6FACCFEC and td_name(bn_col)[1] == ".?AUBattleNetChat@BattleNet@@",
      "BattleNetChat-embedded vft 0x6fa5d3a8 COL TD .?AUBattleNetChat@BattleNet@@")
bn_slots = [dw(0x6FA5D3A8 + 4 * k) for k in range(8)]
check("S4.bn.slots", bn_slots[0:7] == std_slots[0:7] and bn_slots[7] == 0x6F7AAC43,
      "BN-embedded slots[0..6]=standalone same fns; slot7=0x6f7aac43 (adjustor thunk)")
check("S4.store.857f60", rb(0x6F857F9F, 6).hex() == "c7075878a66f"
      and rb(0x6F857FB4, 6).hex() == "c7079078a66f" and rb(0x6F857FC0, 7).hex() == "c747109878a66f",
      "857f60 stores {+0=0x6fa67858 TSingletonInstanceId, +0=0x6fa67890 Game, +0x10=0x6fa67898}")
check("S4.warden@10.857f60", rb(0x6F857FA5, 3).hex() == "8d4f10"
      and e8_map(0x6F857F60, 0x270).get(0x6F857FAF) == 0x6F885120,
      "lea ecx,[edi+0x10] + call 885120 = WardenClient embedded at [session+0x10] (E15-③ byte-direct)")
check("S4.store.7a55f0", rb(0x6F7A562F, 6).hex() == "c707ecd2a56f"
      and rb(0x6F7A5647, 6).hex() == "c707a0d3a56f" and rb(0x6F7A564D, 7).hex() == "c74710a8d3a56f",
      "7a55f0 stores {+0=0x6fa5d2ec TSingletonInstanceId<BNChat,2>, +0=0x6fa5d3a0 BNChat, +0x10=0x6fa5d3a8}")
check("S4.warden@10.7a55f0", CALL_D["0x6f885120"] == ["0x6f7a55f0", "0x6f857f60"]
      and e8_map(0x6F7A55F0, 90).get(0x6F7A563F) == 0x6F885120,
      "885120 callers {7a55f0, 857f60}; E8 0x6f7a563f->885120 (E15-③ join)")
check("S4.info.857f60", INFO_A["0x6f857f60"]["body"]["ranges"] == [{"start": "0x6f857f60", "end": "0x6f8581d0"}],
      "857f60 body 625B")
check("S4.857f60.decomp", "TSingletonInstanceId<Net::NetClient::Game,1>::vftable" in ITEMS[RAW_A]["0x6f857f60"]
      and "FUN_6f885120" in ITEMS[RAW_A]["0x6f857f60"]
      and "TExtraInstanceRecycler<Net::SyncEvent>::vftable" in ITEMS[RAW_A]["0x6f857f60"],
      "Game ctor: TSingletonInstanceId vft + WardenClient ctor + SyncEvent/ClientTurn/ClientTurnsSync recyclers")
check("S4.857f60.callers", CALL_A["0x6f857f60"] == ["0x6f85b2e0", "0x6f85cde0", "0x6f864630"],
      "REA callers = 3 session builders (EV4 sidemap join)")

# ------------------------------------------------ S5: ctor/dtor adjudication (885120 / 8851b0)
check("S5.info.885120", INFO_D["0x6f885120"]["body"]["ranges"] == [{"start": "0x6f885120", "end": "0x6f885190"}],
      "885120 body 113B")
check("S5.store.885120", rb(0x6F885134, 6).hex() == "c706e88fa66f",
      "mov [esi],0x6fa68fe8 @0x6f885134 (ctor vft store; false-E8 0x6f885136 = imm byte artifact)")
check("S5.ehctor.885120", e8_map(0x6F885120, 113).get(0x6F885142) == 0x6F771AB4,
      "E8 0x6f885142->0x6f771ab4 eh_vector_constructor_iterator (elem 0xc x2, dtor 0x6f8851a0)")
check("S5.cdatastore.885120", rb(0x6F885120, 113).find(bytes.fromhex("c7462c1c21956f")) >= 0,
      "mov [esi+0x2c],0x6f95211c = embedded CDataStore at +0x2c (vft 0x6f95211c; E10-④ stack-stream join)")
check("S5.info.8851b0", INFO_D["0x6f8851b0"]["body"]["ranges"] == [{"start": "0x6f8851b0", "end": "0x6f885238"}],
      "8851b0 body 137B")
check("S5.store.8851b0", rb(0x6F8851D9, 6).hex() == "c706e88fa66f",
      "mov [esi],0x6fa68fe8 @0x6f8851d9 = dtor re-store (swap-restore; false-E8 0x6f8851db artifact)")
m5 = e8_map(0x6F8851B0, 137)
check("S5.calls.8851b0", m5.get(0x6F8851E6) == 0x6F885890 and m5.get(0x6F885224) == 0x6F771B16,
      "E8 {0x6f8851e6->885890 cleanup, 0x6f885224->0x6f771b16 eh_vector_destructor_iterator_}")
txt = ITEMS[RAW_D]["0x6f8851b0"]
check("S5.dtor.8851b0", "_eh_vector_destructor_iterator_" in txt and "Ordinal_403" not in txt
      and "FUN_6f885890" in txt,
      "8851b0 = SEH scalar dtor (no Ordinal_403(this) free) = E15-③ 'SEH ctor' label corrected")
check("S5.8851b0.callers", len(CALL_D["0x6f8851b0"]) == 7,
      "REA callers x7 {6f7a77a0, 6f858e30, 6f885240, 0x6f93 deleting-dtor wrappers x4}")
check("S5.885240.dtorwrap", rb(0x6F885246, 5)[0] == 0xE8
      and e8_map(0x6F885240, 32).get(0x6F885246) == 0x6F8851B0
      and rb(0x6F88524B, 4).hex() == "f6450801" and rb(0x6F885259, 5).hex() == "68700b956f",
      "885240 = scalar-deleting-dtor wrapper (call 8851b0 @0x6f885246; test [ebp+8],1; push 0x6f950b70 TD)")
check("S5.858e30.entry", rb(0x6F858E5B, 6).hex() == "c7079078a66f",
      "858e30 dtor entry restores [edi]=0x6fa67890 (Game primary vft) @0x6f858e5b")
m8 = e8_map(0x6F858E30, 761)
check("S5.858e30.dtorcall", m8.get(0x6F8590D9) == 0x6F8851B0,
      "E8 0x6f8590d9->8851b0 (E15-③ join byte-direct)")
check("S5.858e30.callers", CALL_A["0x6f858e30"] == ["0x6f859920"], "REA callers {6f859920}")
txt = ITEMS[RAW_A]["0x6f858e30"]
check("S5.858e30.tdfrees", "s___AUNetPlayer_Net___6fbb710c" in txt
      and "s__PAUClientTurnsSync_Net___6fbb7428" in txt and "s__PAUSyncEvent_Net___6fbb70b8" in txt,
      "typed-free TD names {NetPlayer, ClientTurnsSync, SyncEvent} (decompile join)")
check("S5.858e30.tid", "TInstanceId<Net::NetClient::Game>::vftable" in txt,
      "dtor tail restores TInstanceId<Game> vft (base-most)")

# ------------------------------------------------ S6: vtable slot bodies (byte faces)
check("S6.8852e0.thunk", rb(0x6F8852E0, 9).hex() == "558bec8b015dff6020",
      "slot0 = mov eax,[ecx]; jmp [eax+0x20] (slot8-forward thunk; standalone slot8=purecall tension registered)")
m55 = e8_map(0x6F8855B0, 99)
check("S6.8855b0.face", rb(0x6F8855B0, 99).find(bytes.fromhex("c7474401000000")) >= 0
      and m55.get(0x6F8855CF) == 0x6F885560 and m55.get(0x6F8855DB) == 0x6F885310,
      "slot1 8855b0 99B: build local_30 via 885560 @0x6f8855cf + find via 885310 @0x6f8855db + [this+0x44]=1 on hit")
check("S6.885510.face", rb(0x6F885510, 69).find(bytes.fromhex("ff5024")) >= 0
      and rb(0x6F885510, 69).hex().endswith("c20c00"),
      "slot2 885510 69B: build local_30 via 885560 + call [vft+0x24]=slot9 {rec,p2,p3}; ret 0xC")
check("S6.8854d0.face", rb(0x6F8854D0, 27).hex().startswith("558bec6a006859010000681c90a66f"),
      "slot3 = push 0; push 0x159; push 0x6fa6901c 'WardenClient.cpp'; push p1; call Ordinal_401 (alloc audited)")
check("S6.8854f0.face", rb(0x6F8854F0, 27).hex().startswith("558bec6a00685f010000681c90a66f"),
      "slot4 = push 0; push 0x15f; push 'WardenClient.cpp'; push p1; call Ordinal_403 (free audited)")
check("S6.8852f0.face", rb(0x6F8852F0, 24).hex() == "568bf18b4e0485c9740c8b01ff5004c74604000000005ec3",
      "flush: [this+4]!=0 -> call [[module]+4] slot1 -> [this+4]=0")
check("S6.885750.face", rb(0x6F885750, 26).hex() == "568bf18b46208d48018d0c488d0c8ee84c040000837620015ec3"
      and e8_map(0x6F885750, 26).get(0x6F88575F) == 0x6F885BB0,
      "flush: lea idx ([esi+0x20] family) + call 885bb0 + xor [esi+0x20],1")
check("S6.8852a0.face", rb(0x6F8852A0, 61).hex() == "558bec568bf16a018b46208d04408d40028d0c86e82706000085c074078bceffd08946048b4e0485c974068b015e5dff208bcee8b80500005e5dc20800"
      and e8_map(0x6F8852A0, 61).get(0x6F8852B4) == 0x6F8858E0
      and e8_map(0x6F8852A0, 61).get(0x6F8852D3) == 0x6F885890,
      "flush: idx=[esi+0x20]*3+2 -> lea ecx,[esi+eax*4] -> 8858e0(1) -> call fn ecx=esi -> [+4]=fn -> tail jmp [eax] | else 885890; ret 8")
check("S6.helpers.heads", rb(0x6F885560, 8).hex().startswith("558bec53")
      and rb(0x6F885310, 8).hex().startswith("558bec83ec08")
      and rb(0x6F8858E0, 8).hex().startswith("558bec8b09"),
      "helpers 885560/885310/8858e0 heads (bodies = new on-demand residue)")

# ------------------------------------------------ S7: serialization primitives
check("S7.866b50.stub", rb(0x6F866B50, 3).hex() == "8bc1c3"
      and INFO_C["0x6f866b50"]["body"]["total_bytes"] == 3,
      "FUN_6f866b50 = mov eax,ecx; ret (3B; E15-② 'payload attach' corrected = EDX zero-consumed)")
check("S7.04ecb0.face", INFO_C["0x6f04ecb0"]["body"]["ranges"] == [{"start": "0x6f04ecb0", "end": "0x6f04ecfb"}]
      and rb(0x6F04ECB0, 76).find(bytes.fromhex("ff520c")) >= 0
      and rb(0x6F04ECB0, 76).find(bytes.fromhex("66890439")) >= 0
      and rb(0x6F04ECB0, 76).hex().endswith("c20800"),
      "04ecb0(pos,u16) 76B: bounds->grow via vt+0x0C call [edx+0xc] -> positioned u16 store mov [ecx+pos],ax; ret 8")
mea = e8_map(0x6F04EA50, 53)
check("S7.04ea50.face", mea.get(0x6F04EA60) == 0x6F120622 and mea.get(0x6F04EA6E) == 0x6F1206E2
      and mea.get(0x6F04EA78) == 0x6F04E350,
      "04ea50 53B: null->Ordinal_465(0x57) via 0x6f120622; else Ordinal_506 via 0x6f1206e2 + FUN_6f04e350(count+1) = blob refcount incr")
check("S7.f3e0.stations", [t for a, t in e8s(0x6F83F3E0, 65)] ==
      [0x6F04EA50, 0x6F04EA50, 0x6F04EA50, 0x6F04E1D0, 0x6F04E1D0],
      "f3e0 65B: 04ea50 x3 {+0,+0x20,+0x30} + 04e1d0 x2 {[+0xb0],[+0xb4]} (E15-⑤/T18(e) join)")
tf5 = [t for a, t in e8s(0x6F83F530, 45)]
check("S7.f530.stations", tf5[:3] == [0x6F04EA50, 0x6F04DFA0, 0x6F04EA40] and len(tf5) == 4 and tf5[3] < 0,
      "f530 45B: 04ea50 blob@+0 + u8@[+0x10] dfa0 + ea40 bytes@[+0x11] len=[+0x10] (e0325 Q4 join); 4th raw E8 @0x6f83f554 = rel-byte artifact")
check("S7.f4e0.stations", [t for a, t in e8s(0x6F83F4E0, 48)] == [0x6F04DFA0, 0x6F04DFA0, 0x6F04EA40],
      "f4e0 48B: {u8@0 dfa0, u8@1 dfa0, ea40 bytes@+2 len=[+1]} per-record serializer")
mda = e8_map(0x6F83DA70, 78)
check("S7.da70.face", mda.get(0x6F83DA83) == 0x6F04DFA0 and mda.get(0x6F83DA99) == 0x6F83F4E0
      and rb(0x6F83DA70, 78).find(bytes.fromhex("83c612")) >= 0
      and rb(0x6F83DA70, 78).find(bytes.fromhex("3b7b0472ea")) >= 0,
      "da70 78B: dfa0([edx+4]) u8 count @0x6f83da83 + loop f4e0 @0x6f83da99 stride 0x12 while count (list append; stride 18B new face)")
txt = ITEMS[RAW_D]["0x6f83da70"]
check("S7.da70.decomp", "FUN_6f04dfa0" in txt and "FUN_6f83f4e0" in txt,
      "da70 decompile join = {u8 count, count x f4e0 records} (E15-④ reading confirmed)")
check("S7.83fda70.phantom", INFO_C.get("0x6f83fda70", "?") is None,
      "0x6f83fda70 phantom (invalid_request; true address = FUN_6f83da70 per E15-④)")

# ------------------------------------------------ S8: [node+0x58] EMA ctor hunt (+0x664 census)
pat = struct.pack("<I", 0x664)
sites = []
i = img.traw
while True:
    j = img.data.find(pat, i, img.traw + img.tn)
    if j < 0:
        break
    sites.append(img.off2va(j))
    i = j + 1
check("S8.census.count", len(sites) == 20, "raw 0x664 dword sites in .text = 20")
RES_EXPECT = {"0x6f7a5a48": "0x6f7a55f0", "0x6f84e3db": "0x6f84e250", "0x6f84e41c": "0x6f84e250",
              "0x6f84e883": "0x6f84e820", "0x6f84e889": "0x6f84e820", "0x6f84e892": "0x6f84e820",
              "0x6f84f9fc": "0x6f84f9f0", "0x6f2a9505": "0x6f2a9390", "0x6f683a9b": "0x6f682b00",
              "0x6f7abe18": "0x6f7abce0"}
ok = all((RES_E.get(a) or {}).get("procedure", {}).get("address") == p for a, p in RES_EXPECT.items())
check("S8.resolves", ok, "10 disp32-form candidates resolved (REA ev44-e)")
check("S8.np.store", rb(0x6F84E41A, 10).hex() == "c787640600003077a66f"
      and dw(0x6F84E420) == 0x6FA67730,
      "NetProvider ctor 84e250: mov [edi+0x664],0x6fa67730 = CDataStoreRecycler member vft store")
check("S8.np.rtti", td_name(dw(0x6FA6772C))[1] == ".?AVCDataStoreRecycler@Net@@",
      "0x6fa67730 COL TD .?AVCDataStoreRecycler@Net@@ (RTTI direct)")
check("S8.bn.const", rb(0x6F7A5A46, 10).hex() == "c7876406000002000000",
      "BattleNetChat ctor 7a55f0: mov [edi+0x664],2 = constant (heterogeneous; not a vft store)")
check("S8.consumer.851150", rb(0x6F85115A, 6).hex() == "81c164060000",
      "FUN_6f851150 consumer station add ecx,0x664 (disp32 @0x6f85115c) (e0325 join re-pin)")
check("S8.npdtor.face", rb(0x6F84E881, 6).hex() == "8b8764060000"
      and rb(0x6F84E887, 6).hex() == "8d8f64060000" and rb(0x6F84E88D, 3).hex() == "ff5004",
      "NetProvider dtor 84e820: mov eax,[edi+0x664] @0x6f84e881 + lea ecx @0x6f84e887 + call [eax+4] @0x6f84e88d = CDataStoreRecycler slot1 release")
txt = ITEMS[RAW_F]["0x6f84e250"]
check("S8.np.decomp", "Net::NetProvider::vftable" in txt and "Net::CDataStoreRecycler::vftable" in txt,
      "84e250 = NetProvider ctor (decompile join: NetProvider vft + CDataStoreRecycler vft at +0x664)")
txt = ITEMS[RAW_F]["0x6f7a55f0"]
check("S8.bn.decomp", "TSingletonInstanceId<BattleNet::BattleNetChat,2>::vftable" in txt
      and "BattleNet::BattleNetChat::vftable" in txt and "FUN_6f885120" in txt,
      "7a55f0 = BattleNetChat ctor embedding WardenClient@+0x10 (second 885120 context)")
check("S8.7a55f0.callers", CALL_F["0x6f7a55f0"] == ["0x6f7ad9d0"], "REA callers {6f7ad9d0}")
band_hits = [s for s in sites if 0x6F850000 <= s < 0x6F860000]
check("S8.ema.neg", band_hits == [0x6F85115C],
      "EMA ctor not hit by +0x664 disp32 channel: [0x6f850000,0x6f860000) band holds only the 851150 consumer station; class-name RTTI residue maintained")

# ------------------------------------------------ S9: bookkeeping
emit("")
emit("-- S9  bookkeeping --")
check("S9.jobs", len(RAW_JOBS) == 6, "ev44-a..f six jobs: 76 calls = 28 batch items (27 ok + 1 phantom isError) + 28 procedure_info (1 isError same) + 10 callers + 10 resolves; isError = 0x6f83fda70 only")
check("S9.bodies", sum(len(v) for v in ITEMS.values()) == 28,
      "batch items total 28 (27 ok + 1 phantom 0x6f83fda70)")
emit("")
passed = sum(1 for _n, okk, _d in CHECKS if okk)
failed = sum(1 for _n, okk, _d in CHECKS if not okk)
emit("== summary: %d/%d PASS ==" % (passed, len(CHECKS)))
if failed:
    for n, okk, dd in CHECKS:
        if not okk:
            emit("  FAIL: %s  %s" % (n, dd))

body = "\n".join(EMIT_LINES) + "\n"
digest = hashlib.sha256(body.encode("utf-8")).hexdigest()
path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", SUMMARY_REL)
path = os.path.normpath(path)
if MODE == "--write":
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(body)
    print("written %s (%d checks, %d PASS / %d FAIL) sha256=%s" % (path, len(CHECKS), passed, failed, digest))
else:
    old = open(path, "rb").read().decode("utf-8")
    same = old == body
    print("%s: %d checks, %d PASS / %d FAIL, hash-match=%s" % (MODE, len(CHECKS), passed, failed, same))
    print("sha256=%s" % digest)
    sys.exit(0 if (same and failed == 0) else 1)
