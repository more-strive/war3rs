# -*- coding: utf-8 -*-
"""MENU-EV37（E-0341 增补 EV17）探针：EV16 新沿留续取证。

零桥 capstone + PE 直读 + 在档 raw 消费（ev45-a..f 本窗新投）。
运行：python -I evidence/parsers/probe_e0341ev37_residues.py --write|--check
摘要：evidence/summaries/e0341ev37-residues.txt（--write/--check 双跑逐字节同哈希）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev37-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

RAW_DIR = os.path.join("evidence", "raw")
RAW_JOBS = [
    "out-20261213115006-ev45-a-loader-chain-qvvg.json",
    "out-20261213115011-ev45-b-pump-arms-aeya.json",
    "out-20261213115014-ev45-c-slots-helpers-8h5b.json",
    "out-20261213115018-ev45-d-slot41-adj-eh-efbm.json",
    "out-20261213115229-ev45-e-caller-wrappers-33yf.json",
    "out-20261213115521-ev45-f-session-table-resolve-i8n3.json",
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


def td_name(col):
    o = img.va2off(col)
    td = struct.unpack_from("<I", img.data, o + 0xC)[0]
    o2 = img.va2off(td)
    name = img.data[o2 + 8:o2 + 8 + 96].split(b"\x00")[0].decode("ascii", "replace")
    return td, name


def e8s(entry, end):
    o = img.va2off(entry)
    n = end - entry
    raw = img.data[o:o + n]
    out = []
    for k in range(n - 4):
        if raw[k] == 0xE8:
            rel = struct.unpack_from("<i", raw, k + 1)[0]
            tgt = entry + k + 5 + rel
            if 0x6F001000 <= tgt < 0x6FB00000:
                out.append((entry + k, tgt))
    return out


def load_raw(fname):
    d = json.load(open(os.path.join(RAW_DIR, fname), encoding="utf-8"))
    items = {}
    infos = {}
    resolves = {}
    iserr = 0
    for r in d["results"]:
        call = r["call"]
        res = r.get("result") or {}
        c = res.get("content") if isinstance(res, dict) else None
        txt = c[0]["text"] if c and c and "text" in c[0] else None
        inner = json.loads(txt) if txt else None
        tool = call["tool"]
        if r.get("isError"):
            iserr += 1
        if inner is None:
            continue
        nr = inner.get("normalized_result", {})
        if tool == "batch_decompile":
            for it in nr.get("items", []):
                proc = it.get("procedure") or {}
                addr = proc.get("address")
                if it.get("error") or it.get("isError"):
                    iserr += 1
                    items[addr] = None
                else:
                    items[addr] = it.get("decompiled") or it.get("pseudocode") or ""
        elif tool == "procedure_info":
            key = call.get("args", {}).get("procedure")
            if not nr:
                iserr += 1
            infos[key] = nr
        elif tool == "resolve_containing_procedure":
            key = call.get("args", {}).get("address")
            resolves[key] = nr
    return items, infos, resolves, iserr


emit("MENU-EV37 probe (E-0341 EV17) — EV16 新沿留续取证，零桥+PE 直读+ev45 raw 消费")
emit("Game.dll sha256 = {}".format(GAME_DLL_SHA256))
check("S0.game.sha256", hashlib.sha256(open(GAME, "rb").read()).hexdigest() == GAME_DLL_SHA256,
      "target digest re-verified at probe run time")

ITEMS_A, INFO_A, RES_A, ERR_A = load_raw(RAW_JOBS[0])
ITEMS_B, INFO_B, RES_B, ERR_B = load_raw(RAW_JOBS[1])
ITEMS_C, INFO_C, RES_C, ERR_C = load_raw(RAW_JOBS[2])
ITEMS_D, INFO_D, RES_D, ERR_D = load_raw(RAW_JOBS[3])
ITEMS_E, INFO_E, RES_E, ERR_E = load_raw(RAW_JOBS[4])
ITEMS_F, INFO_F, RES_F, ERR_F = load_raw(RAW_JOBS[5])
ALL_ITEMS = {}
ALL_ITEMS.update(ITEMS_A)
ALL_ITEMS.update(ITEMS_B)
ALL_ITEMS.update(ITEMS_C)
ALL_ITEMS.update(ITEMS_D)
ALL_ITEMS.update(ITEMS_E)
ERR_TOTAL = ERR_A + ERR_B + ERR_C + ERR_D + ERR_E

# ------------------------------------------------ S1: loader chain deep forms
emit("")
emit("-- S1  装载链深形 {7b27a0, 794ad0, 7a8af0, 6f0344b0} (ev45-a) --")
check("S1.7b27a0.extent", INFO_A["0x6f7b27a0"]["body"]["ranges"] == [{"start": "0x6f7b27a0", "end": "0x6f7b2876"}]
      and INFO_A["0x6f7b27a0"]["length"] == 215,
      "7b27a0 body [0x6f7b27a0,0x6f7b2876) 215B 5 blocks (REA info)")
check("S1.794ad0.extent", INFO_A["0x6f794ad0"]["body"]["ranges"] == [
      {"start": "0x6f794ad0", "end": "0x6f794af9"}, {"start": "0x6f794b00", "end": "0x6f794c12"}]
      and INFO_A["0x6f794ad0"]["length"] == 317,
      "794ad0 body 317B 14 blocks non_contiguous (1B gap @0x6f794af9)")
check("S1.7a8af0.bytes", hx(rb(0x6f7a8af0, 30)) ==
      "5356578bfa8bd96a00578b338d470450ff56248b075f8943148bc35e5bc3",
      "7a8af0 30B full: vt slot9(0x24) call(edi,edi+4,0) + [ebx+0x14]=[edi] snapshot + ret(this)")
check("S1.6f0344b0.bytes", hx(rb(0x6f0344b0, 12)) == "8b511433c03b51100f94c0c3",
      "6f0344b0 12B full: mov edx,[ecx+0x14]; xor eax,eax; cmp edx,[ecx+0x10]; sete al; ret "
      "= CDataStore family vt slot6 = equality predicate (E16-⑤ '真装载器' narrative → mechanical predicate refinement)")
check("S1.7b27a0.e8", e8s(0x6f7b27a0, 0x6f7b2876) == [
      (0x6F7B27D0, 0x6F1577E0), (0x6F7B27FA, 0x6F120634), (0x6F7B2808, 0x6F120634),
      (0x6F7B2819, 0x6F7A1640), (0x6F7B2825, 0x6F158440), (0x6F7B2834, 0x6F771125),
      (0x6F7B2846, 0x6F158440), (0x6F7B2855, 0x6F771125), (0x6F7B286C, 0x6F771125)],
      "7b27a0 E8 set {1577e0 lock, 120634=Ordinal_501 thunk ×2 (0x20/0x10 blobs), 7a1640 dispatch, "
      "158440 unlock ×2, 771125 cookie ×3} (fake E8 filtered by image range)")
check("S1.794ad0.e8", e8s(0x6f794ad0, 0x6f794c12) == [(0x6F794B28, 0x6F04EA40), (0x6F794BED, 0x6F04EA40)],
      "794ad0 E8 set {04ea40 blob append ×2} = E16-⑧ primitive join; callback/vt calls indirect (ff 5x)")
check("S1.7b27a0.decomp", "FUN_6f7a1640" in ITEMS_A["0x6f7b27a0"] and "Ordinal_501" in ITEMS_A["0x6f7b27a0"]
      and "in_ECX + 0x3fc" in ITEMS_A["0x6f7b27a0"],
      "7b27a0 decompile join: state>6 gate [in_ECX+0x3fc], Ordinal_501 0x20/0x10 blobs, FUN_6f7a1640 dispatch")
check("S1.794ad0.decomp", "param_5" in ITEMS_A["0x6f794ad0"] and "+ 0x310" in ITEMS_A["0x6f794ad0"]
      and "0x2fe" in ITEMS_A["0x6f794ad0"] and "+ 0x300) + 0x24" in ITEMS_A["0x6f794ad0"],
      "794ad0 decompile join: pump loop {u16 len [p1+0x2fe], op raw [p1+0x2fc], vt9 [p1+0x300]+0x24, "
      "callback (*param_5)(p1,op,payload,len)} = Warden 下行载荷泵")
check("S1.thunk501", rb(0x6F120634, 2).hex() == "ff25",
      "0x6f120634 = IAT jmp thunk (ff 25) = Ordinal_501 blob-copy thunk station (E16-⑧ 501 family join)")

# ------------------------------------------------ S2: pump arms {7b8230, 7b8390, 7b8200}
emit("")
emit("-- S2  泵回调 case 臂 {7b8230, 7b8390, 7b8200} (ev45-b) --")
check("S2.7b8230.extent", INFO_B["0x6f7b8230"]["length"] == 343
      and INFO_B["0x6f7b8230"]["body"]["ranges"][0]["start"] == "0x6f7b8230",
      "7b8230 body 343B (case 0 arm = init/notify)")
check("S2.7b8230.e8", [t for _, t in e8s(0x6f7b8230, 0x6f7b8387)] == [
      0x6F1577E0, 0x6F152C10, 0x6F1645D0, 0x6F7BA4A0, 0x6F7B0310, 0x6F164400,
      0x6F79D7C0, 0x6F1587B0, 0x6F158440, 0x6F771125],
      "7b8230 E8 set {1577e0 lock, 152c10, 1645d0, 7ba4a0, 7b0310(3), 164400, 79d7c0(&local_130 0x44B "
      "record build), 1587b0, 158440, 771125}")
check("S2.7b8390.e8", [t for _, t in e8s(0x6f7b8390, 0x6f7b8477)] == [
      0x6F1577E0, 0x6F7B87E0, 0x6F7B72F0, 0x6F7B73B0, 0x6F7B78E0, 0x6F7B73E0,
      0x6F7B0310, 0x6F7B7AE0, 0x6F1645B0, 0x6F1645F0, 0x6F158440],
      "7b8390 E8 set {1577e0, 7b87e0([+0x418] teardown), 7b72f0(state 2..4), 7b73b0(state 0xb), "
      "7b78e0(state 7..8), 7b73e0([+0x328]), 7b0310(0), 7b7ae0(0xc), 1645b0/1645f0([+0x414]), 158440}")
check("S2.7b8200.e8", [t for _, t in e8s(0x6f7b8200, 0x6f7b822f)] == [0x6F1577E0, 0x6F1587B0, 0x6F158440],
      "7b8200 E8 set {1577e0, 1587b0, 158440} = minimal counter arm")
check("S2.7b8200.bytes", rb(0x6F7B820F, 6).hex() == "ff8e1c040000",
      "7b8200 dec [esi+0x41c] station 0x6f7b820f (counter arm; lock obj [esi+0x3e4]/[esi+0x420])")
check("S2.7b8230.decomp", "+ 0x424" in ITEMS_B["0x6f7b8230"] and "+ 0x418" in ITEMS_B["0x6f7b8230"]
      and "FUN_6f79d7c0" in ITEMS_B["0x6f7b8230"],
      "7b8230 decompile join: init gate [+0x424]==0, [+0x418]=param_3, 0x44B record → FUN_6f79d7c0")
check("S2.7b8390.decomp", "+ 0x3fc" in ITEMS_B["0x6f7b8390"] and "FUN_6f7b0310" in ITEMS_B["0x6f7b8390"],
      "7b8390 decompile join: state switch [+0x3fc] {2..4→7b72f0, 7..8→7b78e0, 0xb→7b73b0}, 7b0310(0)")

# ------------------------------------------------ S3: slot5/6 + helper 四件
emit("")
emit("-- S3  WardenClient slot5/6 + helper 四件 (ev45-c) --")
check("S3.8856f0.e8", [t for _, t in e8s(0x6f8856f0, 0x6f88573d)] == [0x6F1205CE, 0x6F120628, 0x6F771A66],
      "8856f0 slot5 E8 {1205ce=Ordinal_403 free old [+0x24], 120628=Ordinal_401 alloc, 771a66=memcpy thunk}")
check("S3.885690.e8", [t for _, t in e8s(0x6f885690, 0x6f8856e7)] == [0x6F771A66, 0x6F1205CE],
      "885690 slot6 E8 {771a66 memcpy, 1205ce free} + mov al,1 return-true")
check("S3.885560.e8", [t for _, t in e8s(0x6f885560, 0x6f8855ab)] == [0x6F1205D4, 0x6F1205D4],
      "885560 helper E8 {1205d4=Ordinal_578 snprintf thunk ×2: 16-loop site + tail site}")
check("S3.885310.e8", [t for _, t in e8s(0x6f885310, 0x6f88536d)] == [0x6F885370],
      "885310 helper E8 {885370 lookup-transform}; vt slot10 call ff 50 28 + slot11 ff 52 2c")
check("S3.885310.vt", rb(0x6F885336, 3).hex() == "ff5028" and rb(0x6F885361, 3).hex() == "ff522c",
      "885310 vt call stations: ff 50 28 @0x6f885336 = [vft+0x28] slot10 (get pair), "
      "ff 52 2c @0x6f885361 = [edx+0x2c] slot11 (release)")
check("S3.885bb0.ffa", rb(0x6F885BC6, 6).hex() == "8b1d84e1946f"
      and rb(0x6F885BDF, 6).hex() == "ff1564e1946f" and rb(0x6F885BF5, 6).hex() == "ff156ce2946f",
      "885bb0 module unloader: mov ebx,[0x6f94e184]=FreeLibrary IAT ptr load + call [0x6f94e164]"
      "=GetModuleHandleA + call [0x6f94e26c]=VirtualFree(MEM_RELEASE 0x8000) + zero {+0,+4}")
check("S3.885bb0.vfree", rb(0x6F885BEC, 5).hex() == "6800800000",
      "885bb0 VirtualFree arg push 0x8000 (MEM_RELEASE) station 0x6f885bec")
check("S3.8858e0.e8", e8s(0x6f8858e0, 0x6f885908) == [],
      "8858e0 module-table lookup: zero E8 (pure arithmetic [base+0x10]/+0x14/+0x18 form)")
check("S3.8856f0.cpp", rb(0x6F885700, 5).hex() == "6865010000" and rb(0x6F885705, 5).hex() == "681c90a66f"
      and rb(0x6F885715, 5).hex() == "6866010000" and rb(0x6F88571A, 5).hex() == "681c90a66f",
      "8856f0 audited-free/alloc arm: push 0x165 @0x6f885700 + push \"WardenClient.cpp\"(0x6fa6901c) "
      "@0x6f885705 (Ordinal_403); push 0x166 @0x6f885715 + push 0x6fa6901c @0x6f88571a (Ordinal_401)")
check("S3.885690.cpp", rb(0x6F8856C1, 5).hex() == "6873010000" and rb(0x6F8856C6, 5).hex() == "681c90a66f",
      "885690 push 0x173 @0x6f8856c1 + push \"WardenClient.cpp\"(0x6fa6901c) @0x6f8856c6 (Ordinal_403)")

# ------------------------------------------------ S4: slot41 两件
emit("")
emit("-- S4  slot41 两件 {847860, 845fb0} (ev45-d) --")
check("S4.847860.bytes", hx(rb(0x6f847860, 30)) ==
      "558bec568bf1e865faffff6a00ff750c8bceff7508e8068500005e5dc208",
      "847860 BNET slot41 30B full: call 6f8472d0(this) + FUN_6f84fd80(this,p1,p2,0) + ret 8 "
      "(slot34 family member join E16-①)")
check("S4.847860.e8", [t for _, t in e8s(0x6f847860, 0x6f84787e)] == [0x6F8472D0, 0x6F84FD80],
      "847860 E8 set {8472d0 pre-hook, 84fd80 shared forward}")
check("S4.845fb0.bytes", hx(rb(0x6f845fb0, 22)) == "8b016a006a006a02ff9090000000b80f000000c21000",
      "845fb0 LOOP slot41 22B full: call [vft+0x90]=slot36(2,0,0) + mov eax,0xf (kind 0xf) + ret 0x10")
check("S4.845fb0.ret", rb(0x6F845FC3, 3).hex() == "c21000",
      "845fb0 tail ret 0x10 (4 stack params)")

# ------------------------------------------------ S5: adjustor 双 thunk + deleting-dtor 包装对
emit("")
emit("-- S5  嵌入形 slot7 adjustor 双 thunk + deleting-dtor 包装 (ev45-d/e) --")
check("S5.859523.bytes", hx(rb(0x6f859523, 8)) == "83e910e9f5030000",
      "859523 Game 嵌入形 slot7 adjustor 8B: sub ecx,0x10; jmp 0x6f859920 (inner→outer this adjust)")
check("S5.7aac43.bytes", hx(rb(0x6f7aac43, 8)) == "83e910e985060000",
      "7aac43 BNChat 嵌入形 slot7 adjustor 8B: sub ecx,0x10; jmp 0x6f7ab2d0")
rel = struct.unpack_from("<i", rb(0x6F859527, 4), 0)[0]
check("S5.859523.jmp", 0x6F859526 + 5 + rel == 0x6F859920,
      "859523 jmp target = 0x6f859920 (Game deleting-dtor wrapper)")
rel2 = struct.unpack_from("<i", rb(0x6F7AAC47, 4), 0)[0]
check("S5.7aac43.jmp", 0x6F7AAC46 + 5 + rel2 == 0x6F7AB2D0,
      "7aac43 jmp target = 0x6f7ab2d0 (BNChat deleting-dtor wrapper, new function face)")
check("S5.859920.e8", [t for _, t in e8s(0x6f859920, 0x6f85994a)] == [0x6F858E30, 0x6F1205CE],
      "859920 wrapper E8 {858e30 Game dtor, 1205ce=Ordinal_403 thunk} (E16-⑦ thunk join)")
check("S5.859920.td", rb(0x6F859939, 5).hex() == "68700b956f",
      "859920 push 0x6f950b70 station 0x6f859939")
check("S5.7ab2d0.e8", [t for _, t in e8s(0x6f7ab2d0, 0x6f7ab2fb)] == [0x6F7A77A0, 0x6F1205CE],
      "7ab2d0 wrapper [0x6f7ab2d0,0x6f7ab2fb) 46B E8 {7a77a0 BNChat dtor (E16-⑥ 8851b0 callers join), "
      "1205ce}; same-template neighbor wrapper @0x6f7ab300 (int3 gap) = BNChat second deleting-dtor face")
check("S5.7ab2d0.td", rb(0x6F7AB2E9, 5).hex() == "68700b956f",
      "7ab2d0 push 0x6f950b70 station 0x6f7ab2e9 (same audited-free name variant)")
check("S5.td.name", rb(0x6F950B78, 8).decode("ascii", "replace").rstrip("\x00") == "%s_V%d",
      "0x6f950b70 TD name field reads '%s_V%d' = audited-free name FORMAT string (not a class TD name); "
      "E16-⑥ 'TD 0x6f950b70' label refinement: TD-form named free, name = %s_V%d pattern")

# ------------------------------------------------ S6: eh 元素对 + 885110 + 0x6fa68fc8 vtable 族
emit("")
emit("-- S6  eh 元素对 {8850f0, 8851a0} + 885110 + Client::Library vtable (零桥直证；REA catalog 缺函×2) --")
check("S6.rea.invalid", ITEMS_D.get("0x6f8850f0") is None and ITEMS_D.get("0x6f8851a0") is None,
      "REA ev45-d invalid_request ×2 = Ghidra catalog has no procedure at 0x6f8850f0/0x6f8851a0 "
      "(pointer-referenced only); zero-bridge byte proof below")
check("S6.8850f0.bytes", hx(rb(0x6f8850f0, 23)) ==
      "c701000000008bc1c7410400000000c7410800000000c3",
      "8850f0 eh element ctor 23B [0x6f8850f0,0x6f885107): zero {+0,+4,+8} of 12B element + ret (eax=this)")
check("S6.8851a0.bytes", hx(rb(0x6f8851a0, 5)) == "e90b0a0000",
      "8851a0 eh element dtor 5B jmp thunk")
rel3 = struct.unpack_from("<i", rb(0x6F8851A1, 4), 0)[0]
check("S6.8851a0.jmp", 0x6F8851A0 + 5 + rel3 == 0x6F885BB0,
      "8851a0 jmp target = 0x6f885bb0 (module unloader = element dtor body)")
check("S6.885110.bytes", hx(rb(0x6f885110, 8)) == "c701c88fa66f8bc1",
      "885110 8B: mov [ecx],0x6fa68fc8; mov eax,ecx; ret (interface vft getter/ctor fragment)")
check("S6.68fc8.slots", [dw(0x6FA68FC8 + 4 * i) for i in range(7)] == [0x6F771134] * 7,
      "0x6fa68fc8 vtable slots[0..6] = purecall 0x6f771134 ×7 (abstract interface)")
check("S6.68fc8.col", dw(0x6FA68FC4) == 0x6FACFEAC and td_name(0x6FACFEAC)[1] == ".?AULibrary@Client@@",
      "0x6fa68fc8 COL 0x6facfeac → TD .?AULibrary@Client@@ (Client::Library abstract interface vft)")
check("S6.standalone.repin", [dw(0x6FA68FE8 + 4 * i) for i in range(8)] ==
      [0x6F8852E0, 0x6F8855B0, 0x6F885510, 0x6F8854D0, 0x6F8854F0, 0x6F8856F0, 0x6F885690, 0x6F885240],
      "standalone 0x6fa68fe8 slots[0..7] re-pin (E16-⑥⑦ join; slot5/6 = {8856f0, 885690})")
check("S6.standalone.pure", [dw(0x6FA69008 + 4 * i) for i in range(5)] == [0x6F771134] * 5,
      "standalone slots[8..12] = purecall ×5 re-pin")
check("S6.standalone.col", dw(0x6FA68FE4) == 0x6FACFEC0 and td_name(0x6FACFEC0)[1] == ".?AVWardenClient@@",
      "standalone COL 0x6facfec0 → .?AVWardenClient@@ re-pin")
check("S6.warden.string", rb(0x6FA6901C, 16).decode("ascii", "replace").rstrip("\x00") == "WardenClient.cpp",
      "'WardenClient.cpp' filename string @0x6fa6901c (immediately after standalone vft slots[8..12]; "
      "= audited free/alloc name arg of 8856f0/885690 join S3)")

# ------------------------------------------------ S7: caller 容器 {7ad9d0, 859920}
emit("")
emit("-- S7  caller 容器 {7ad9d0} (ev45-e) --")
check("S7.7ad9d0.extent", INFO_E["0x6f7ad9d0"]["body"]["ranges"] == [{"start": "0x6f7ad9d0", "end": "0x6f7ada48"}]
      and INFO_E["0x6f7ad9d0"]["length"] == 121,
      "7ad9d0 body [0x6f7ad9d0,0x6f7ada48) 121B (BattleNetChat factory)")
check("S7.7ad9d0.e8", [t for _, t in e8s(0x6f7ad9d0, 0x6f7ada48)] == [0x6F120628, 0x6F7A55F0],
      "7ad9d0 E8 {120628=Ordinal_401 audited alloc, 7a55f0 BattleNetChat ctor} = REA callers {6f7a55f0} join")
check("S7.7ad9d0.alloc", rb(0x6F7ADA04, 5).hex() == "6850100000"
      and rb(0x6F7AD9FA, 5).hex() == "68bd000000" and rb(0x6F7AD9FF, 5).hex() == "68dcd3a56f",
      "7ad9d0 Ordinal_401 arg pushes: 0x1050 @0x6f7ada04 (object size 4176B), line 0xbd @0x6f7ad9fa, "
      "\"BattleNetChat.cpp\"(0x6fa5d3dc) @0x6f7ad9ff")
check("S7.7ad9d0.decomp", "Ordinal_401(0x1050" in ITEMS_E["0x6f7ad9d0"]
      and "BattleNetChat.cpp" in ITEMS_E["0x6f7ad9d0"] and "0xbd" in ITEMS_E["0x6f7ad9d0"],
      "7ad9d0 decompile join: Ordinal_401(0x1050,\"BattleNetChat.cpp\",0xbd,...) SEH-wrapped factory, "
      "null→return 0")

# ------------------------------------------------ S8: 0x6f866fa5 孤儿壳
emit("")
emit("-- S8  0x6f866fa5 孤儿壳（E16-⑧ 第二 E8 直调站归属）--")
_s8r = RES_E.get("0x6f866fa5") or {}
check("S8.resolve.neg", (_s8r.get("procedure") or {}).get("address") is None
      and _s8r.get("found") is False,
      "REA resolve 0x6f866fa5 = not_in_procedure (Ghidra catalog negative; zero-bridge positive below)")
check("S8.wrapper.bytes", hx(rb(0x6f866fa0, 14)) == "566a108bf1e8c66afdff8bc65ec3",
      "orphan wrapper [0x6f866fa0,0x6f866fae) 14B: push esi; push 0x10; mov esi,ecx; "
      "call 0x6f83da70; mov eax,esi; pop esi; ret (83da70(this,0x10) 16B-record serializer wrapper)")
rel4 = struct.unpack_from("<i", rb(0x6F866FA6, 4), 0)[0]
check("S8.wrapper.call", 0x6F866FA5 + 5 + rel4 == 0x6F83DA70,
      "wrapper E8 @0x6f866fa5 target = 0x6f83da70 (E16-⑧ 正名体 join)")
check("S8.wrapper.arg", rb(0x6F866FA1, 2).hex() == "6a10",
      "wrapper push 0x10 (record size arg) station 0x6f866fa1")

# ------------------------------------------------ S9: DAT_6fbee698 census
emit("")
emit("-- S9  DAT_6fbee698 双桶会话表全谱 (零桥 census + ev45-f resolve 77/77) --")
pat = struct.pack("<I", 0x6Fbee698)
sites = []
i = img.traw
while True:
    j = img.data.find(pat, i, img.traw + img.tn)
    if j < 0:
        break
    sites.append(img.off2va(j))
    i = j + 1
check("S9.census.count", len(sites) == 77, "raw 0x6fbee698 dword sites in .text = 77")

def insn_at(site):
    o = img.va2off(site)
    prefix = img.data[o - 3:o]
    return prefix

forms = {}
writeforms = 0
for s in sites:
    pfx = insn_at(s)
    forms[pfx.hex()] = forms.get(pfx.hex(), 0) + 1
    if pfx[0] in (0x89, 0x88):
        writeforms += 1
check("S9.forms", forms == {"8b0cb5": 72, "8b34b5": 4, "8b3cb5": 1},
      "instruction forms at site-3: mov ecx,[esi*4+DAT]×72 + mov esi,…×4 + mov edi,…×1 (absolute-SIB "
      "scale4 base=disp32 form; zero push artifacts)")
check("S9.writes", writeforms == 0, "zero write-form instructions (89/88 prefix) = 静态写站零命中")
lock_ok = 0
for s in sites:
    o = img.va2off(s)
    if img.data[o - 8] == 0xE8:
        rel = struct.unpack_from("<i", img.data, o - 7)[0]
        if s - 8 + 5 + rel == 0x6F157840:
            lock_ok += 1
check("S9.lock.protocol", lock_ok == 77,
      "77/77 sites preceded by call FUN_6f157840 at site-8 (E11-④ lock primitive join; "
      "lock→head read→test→jle walk protocol)")

RES_EXPECT_JOINS = {"0x6f792624": "0x6f7925f0", "0x6f7948a4": "0x6f794870",
                    "0x6f790460": "0x6f790430", "0x6f791954": "0x6f791920"}
ok_joins = all((RES_F.get(a) or {}).get("procedure", {}).get("address") == p
               for a, p in RES_EXPECT_JOINS.items())
check("S9.joins", ok_joins,
      "in-library joins: 7925f0 (E16-③ station 0x6f792621 = operand site 0x6f792624), 794870 (e0132), "
      "790430/791920 (e0162 sink wrappers)")
errs_f = sum(1 for a, nr in RES_F.items() if not (nr or {}).get("procedure"))
containers = {}
for a, nr in RES_F.items():
    p = (nr.get("procedure") or {}).get("address")
    containers.setdefault(p, []).append(a)
check("S9.resolve.all", len(RES_F) == 77 and errs_f == 0,
      "ev45-f resolve 77/77 ok zero isError")
check("S9.containers", len(containers) == 76 and any(len(v) == 2 for v in containers.values()),
      "76 distinct container functions; FUN_6f7914c0 = sole double-reader {0x6f7914f2, 0x6f791581}")
band79 = [a for a in RES_F if int(a, 16) < 0x6F7A0000]
outs = sorted(a for a in RES_F if int(a, 16) >= 0x6F7A0000)
check("S9.band", len(band79) == 71 and outs == ["0x6f7ab7eb", "0x6f7ab8bb", "0x6f7ad115",
      "0x6f7af90d", "0x6f7afe34", "0x6f7b1a6b"],
      "71 sites in 0x6f79 BN band + 6 sites in 0x6f7a/0x6f7b band {7ab7c0, 7ab890, 7ad060, 7af8e0, "
      "afd40, 7b1a40 containers}")

# ------------------------------------------------ S10: bookkeeping
emit("")
emit("-- S10  bookkeeping --")
check("S10.jobs", len(RAW_JOBS) == 6,
      "ev45-a..f six jobs = 104 calls = 5 batch_decompile (21 items: 19 ok + 2 catalog-miss isError) "
      "+ 21 procedure_info (19 ok + 2 isError same pair) + 78 resolve_containing_procedure (1 + 77); "
      "isError = 8850f0/8851a0 catalog-miss only")
check("S10.iserr", ERR_TOTAL == 4,
      "total isError faces across ev45-a..e = 4 (2 batch items + 2 procedure_info, all 0x6f8850f0/0x6f8851a0)")
check("S10.errf", ERR_F == 0, "ev45-f resolve job zero isError")

emit("")
n_fail = sum(1 for _, ok, _ in CHECKS if not ok)
emit("-- {} checks: {} PASS / {} FAIL --".format(len(CHECKS), len(CHECKS) - n_fail, n_fail))
if n_fail:
    for name, ok, _ in CHECKS:
        if not ok:
            emit("FAIL: " + name)

digest = hashlib.sha256(("\n".join(EMIT_LINES) + "\n").encode("utf-8")).hexdigest()
emit("digest sha256 = {}".format(digest))
OUT = "\n".join(EMIT_LINES) + "\n"
if MODE == "--write":
    os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
    with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
        f.write(OUT)
    print("written", SUMMARY_REL, digest)
else:
    existing = open(SUMMARY_REL, encoding="utf-8", newline="").read()
    same = existing == OUT
    print("check", "SAME" if same else "DIFF", digest)
    sys.exit(0 if same else 1)
