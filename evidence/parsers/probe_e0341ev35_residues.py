# -*- coding: utf-8 -*-
"""MENU-EV35（E-0341 增补 EV15）探针：EV14 新沿留续取证。

零桥 capstone + PE 直读 + 在档 raw 消费（ev42-a..e 本窗新投 + ev42 过程目录负面面）。
运行：python -I evidence/parsers/probe_e0341ev35_residues.py --write|--check
摘要：evidence/summaries/e0341ev35-residues.txt（--write/--check 双跑逐字节同哈希）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev35-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

RAW_DIR = os.path.join("evidence", "raw")
RAW_JOBS = [
    "out-20261213082315-ev42-a-tail51-dispatch-hpfy.json",
    "out-20261213082318-ev42-b-wr15-writer-9f85.json",
    "out-20261213082319-ev42-c-callers-0q4t.json",
    "out-20261213082703-ev42-d-followups-dx6l.json",
    "out-20261213083408-ev42-e-dispatch-callsites-khy9.json",
    "out-20261213084453-ev42-f-warden-ctor-callsites-u26o.json",
]

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit("[{}] {}{}".format("PASS" if cond else "FAIL", name, ("  " + detail) if detail else ""))


def rb(va, n):
    o = img.va2off(va)
    return img.data[o:o + n]


def hx(b):
    return b.hex()


def e8_sites(entry, span):
    o = img.va2off(entry)
    out = []
    for k in range(span):
        if img.data[o + k] == 0xE8:
            rel = struct.unpack_from("<i", img.data, o + k + 1)[0]
            out.append((img.off2va(o + k), entry + k + 5 + rel))
    return out


def e8_set(entry, span):
    return set(t for _a, t in e8_sites(entry, span))


def e8_target(site):
    b = rb(site, 5)
    if b[0] not in (0xE8, 0xE9):
        return None
    return site + 5 + struct.unpack_from("<i", b, 1)[0]


def load_raw(name):
    return json.load(open(os.path.join(RAW_DIR, name), encoding="utf-8"))


def raw_text(r):
    return "".join(x.get("text", "") for x in r["result"].get("content", [])
                   if isinstance(x, dict) and x.get("type") == "text")


def text_callers(target):
    """全 .text E8 直调普查（E8 rel32 = 相对偏移，逐站回算目标）。"""
    base, tn = img.traw, img.tn
    hits = []
    i = base
    while True:
        j = img.data.find(b"\xe8", i, base + tn)
        if j < 0:
            break
        rel = struct.unpack_from("<i", img.data, j + 1)[0]
        site = img.off2va(j)
        if site + 5 + rel == target:
            hits.append(site)
        i = j + 1
    return hits


def text_callers_e9(target):
    """全 .text E9 尾跳普查（jmp rel32 thunk 通道；E8 漏 E9 教训的伴生复核）。"""
    base, tn = img.traw, img.tn
    hits = []
    i = base
    while True:
        j = img.data.find(b"\xe9", i, base + tn)
        if j < 0:
            break
        rel = struct.unpack_from("<i", img.data, j + 1)[0]
        site = img.off2va(j)
        if site + 5 + rel == target:
            hits.append(site)
        i = j + 1
    return hits


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

# ---------------------------------------------------------------- S0: identity
emit("MENU-EV35 probe (E-0341 EV15): EV14 new-residue follow-up, 2026-12-13")
check("S0.dll-hash", img.sha256 == GAME_DLL_SHA256, "Game.dll %s" % img.sha256[:16])
for nm in RAW_JOBS:
    d0 = load_raw(nm)
    dig = ""
    for r0 in d0["results"]:
        t0 = raw_text(r0)
        if '"subject"' in t0:
            dig = json.loads(t0).get("subject", {}).get("digest", {}).get("sha256", "")
            break
    check("S0.subject %s" % nm[4:26], dig == GAME_DLL_SHA256, dig[:16])

# ---------------------------------------------------------------- S1: ev42 raw join
emit("")
emit("-- S1  ev42-a..f raw join --")
raw_bodies = {}
for r in load_raw(RAW_JOBS[0])["results"][:1] + load_raw(RAW_JOBS[1])["results"][:1] + load_raw(RAW_JOBS[3])["results"][:1] + load_raw(RAW_JOBS[4])["results"][:1]:
    ev = json.loads(raw_text(r))
    for it in ev["normalized_result"]["items"]:
        if it.get("status") == "ok":
            raw_bodies[str(it.get("address"))] = (it.get("pseudocode") or "", it.get("status"))
WANT = ["0x6f84c2a0", "0x6f84c380", "0x6f850830", "0x6f8508a0", "0x6f850ab0",
        "0x6f8560f0", "0x6f7b6600", "0x6f885270", "0x6f8857f0", "0x6f885890"]
check("S1.bodies", sorted(raw_bodies) == sorted(WANT) and all(raw_bodies[a][0].strip() and raw_bodies[a][1] == "ok" for a in WANT),
      "10/10 bodies resolved ok non-empty")
evb = load_raw(RAW_JOBS[1])
it83 = [it for it in json.loads(raw_text(evb["results"][0]))["normalized_result"]["items"] if it["address"] == "0x6f83f0e0"][0]
check("S1.83f0e0-no-proc", it83.get("status") == "error" and "No procedure exists" in json.dumps(it83.get("procedure", {}), ensure_ascii=False),
      "Ghidra catalog has no procedure at 0x6f83f0e0 (ev42-b batch item error face)")
pi = {}
for f in (RAW_JOBS[0], RAW_JOBS[1], RAW_JOBS[3], RAW_JOBS[4]):
    for r in load_raw(f)["results"]:
        if r["call"]["tool"] != "procedure_info":
            continue
        t = raw_text(r)
        if '"normalized_result"' in t and json.loads(t).get("normalized_result", {}).get("name"):
            pi[json.loads(t)["normalized_result"]["name"]] = json.loads(t)["normalized_result"]
EXPECT_PI = {
    "FUN_6f8560f0": ("0x6f8560f0", "0x6f8562a7", 440),
    "FUN_6f8857f0": ("0x6f8857f0", "0x6f885881", 146),
    "FUN_6f850830": ("0x6f850830", "0x6f850891", 98),
    "FUN_6f8508a0": ("0x6f8508a0", "0x6f85092d", 142),
    "FUN_6f84c2a0": ("0x6f84c2a0", "0x6f84c37b", 220),
    "FUN_6f84c380": ("0x6f84c380", "0x6f84c45b", 220),
    "FUN_6f8504b0": ("0x6f8504b0", "0x6f85054c", 157),
    "FUN_6f850550": ("0x6f850550", "0x6f8505aa", 91),
    "FUN_6f8505b0": ("0x6f8505b0", "0x6f85064c", 157),
    "FUN_6f850ab0": ("0x6f850ab0", "0x6f850b17", 104),
    "FUN_6f7b6600": ("0x6f7b6600", "0x6f7b663f", 64),
    "FUN_6f885270": ("0x6f885270", "0x6f885298", 41),
    "FUN_6f885890": ("0x6f885890", "0x6f8858db", 76),
}
ok = True
for nm, (s, e, n) in sorted(EXPECT_PI.items()):
    p = pi.get(nm)
    rng = (p or {}).get("body", {}).get("ranges", [{}])[0]
    good = p and rng.get("start") == s and rng.get("end") == e and p["body"].get("total_bytes") == n
    if not good:
        ok = False
        emit("   pi-mismatch %s: %s" % (nm, json.dumps(rng)))
check("S1.procinfo-ranges", ok, "13/13 authoritative body ranges [start,end inclusive] + totals (REA)")

evc = load_raw(RAW_JOBS[2])
callers = {}
for r in evc["results"]:
    if r["call"]["tool"] == "procedure_callers":
        callers[r["call"]["args"]["procedure"]] = json.loads(raw_text(r)).get("normalized_result", {})
check("S1.rea-callers", callers.get("0x6f8560f0") == ["0x6f8601c0"] and sorted(callers.get("0x6f8857f0")) == ["0x6f7b6600", "0x6f862060"]
      and callers.get("0x6f850830") == ["0x6f862570"] and callers.get("0x6f8508a0") == ["0x6f860840"]
      and callers.get("0x6f83f0e0") == {},
      "REA callers {8560f0:[1c0], 8857f0:[7b6600,862060], 850830:[862570], 8508a0:[860840], 83f0e0:{}(no procedure)}")
eve = load_raw(RAW_JOBS[4])
contain = {}
for r in eve["results"]:
    if r["call"]["tool"] == "resolve_containing_procedure":
        nr = json.loads(raw_text(r)).get("normalized_result", {})
        contain[r["call"]["args"]["address"]] = (nr.get("found"), (nr.get("procedure") or {}).get("name"))
check("S1.containment", contain.get("0x6f7b2937") == (True, "FUN_6f7b28f0") and contain.get("0x6f848ccc") == (True, "FUN_6f848c90"),
      "0x6f7b2937 in FUN_6f7b28f0 / 0x6f848ccc in FUN_6f848c90 (REA authoritative)")

# ---------------------------------------------------------------- S2: three-body separation (correction)
emit("")
emit("-- S2  8504b0/850550/8505b0 = three separate wrappers (E14-2 tri-branch containment corrected) --")
check("S2.4b0-ret14", rb(0x6F85054A, 3) == bytes.fromhex("c21400"), "FUN_6f8504b0 tail ret 0x14 @0x6f85054a-4c (5 stack args)")
check("S2.pad-4d", rb(0x6F85054D, 3) == b"\xcc\xcc\xcc", "int3 padding @0x6f85054d-4f separates bodies")
check("S2.550-prologue", rb(0x6F850550, 9) == bytes.fromhex("558bec81ecc4000000"),
      "FUN_6f850550 prologue sub esp,0xc4 @0x6f850550 (own function)")
check("S2.550-retc", rb(0x6F8505A8, 3) == bytes.fromhex("c20c00") and rb(0x6F8505AB, 5) == b"\xcc" * 5,
      "FUN_6f850550 ret 0xc @0x6f8505a8-aa + int3 @0x6f8505ab-af")
check("S2.5b0-prologue", rb(0x6F8505B0, 9) == bytes.fromhex("558bec81ece0000000"),
      "FUN_6f8505b0 prologue sub esp,0xe0 @0x6f8505b0 (same frame template as 8504b0, 157B twin)")
check("S2.k10-in-4b0", rb(0x6F850533, 2) == b"\x6a\x10" and e8_target(0x6F850535) == 0x6F84C1C0 and 0x6F850535 <= 0x6F85054C,
      "kind 0x10 branch call site 0x6f850535 -> 84c1c0 inside [8504b0,85054c]")
check("S2.k14-in-550", rb(0x6F850590, 2) == b"\x6a\x14" and e8_target(0x6F850594) == 0x6F84C2A0 and 0x6F850550 <= 0x6F850594 <= 0x6F8505AA,
      "kind 0x14 branch call site 0x6f850594 -> 84c2a0 inside FUN_6f850550 [550,5aa] (EV9/L646 wrapper attribution maintained)")
check("S2.k15-in-5b0", rb(0x6F850633, 2) == b"\x6a\x15" and e8_target(0x6F850635) == 0x6F84C380 and 0x6F8505B0 <= 0x6F850635 <= 0x6F85064C,
      "kind 0x15 branch call site 0x6f850635 -> 84c380 inside FUN_6f8505b0 [5b0,64c]")
check("S2.550-thiscall", rb(0x6F850566, 2) == b"\x8b\xd1" and rb(0x6F850592, 2) == b"\x8b\xca",
      "850550 mov edx,ecx @prologue + mov ecx,edx @0x6f850592 = shell this passthrough via edx form")
check("S2.rep movsd", rb(0x6F850520, 7) == bytes.fromhex("b92e000000f3a5") and rb(0x6F850620, 7) == bytes.fromhex("b92e000000f3a5"),
      "8504b0/8505b0 both: mov ecx,0x2e; rep movsd = 184B block copy before shell push")
check("S2.550-zerocaller", text_callers(0x6F850550) == [], "FUN_6f850550 (kind 0x14 wrapper) zero E8 callers in all .text")
check("S2.5b0-caller", text_callers(0x6F8505B0) == [0x6F848CCC],
      "FUN_6f8505b0 single E8 caller 0x6f848ccc (in FUN_6f848c90, REA resolve join)")
check("S2.shell-callers", text_callers(0x6F84C2A0) == [0x6F850594] and text_callers(0x6F84C380) == [0x6F850635],
      "shells 84c2a0/84c380 single E8 caller each (from 850550/8505b0 bodies)")

# ---------------------------------------------------------------- S3: FUN_6f8560f0 (op 0x14 success-path sender)
emit("")
emit("-- S3  FUN_6f8560f0 body closure: emit [0xf7][0x2a] frame via caller-ecx session --")
check("S3.entry", rb(0x6F8560F0, 10) == bytes.fromhex("558bec6aff68d1e1936f"), "SEH prologue push 0x6f93e1d1")
check("S3.regargs", rb(0x6F85611E, 2) == b"\x8b\xfa" and rb(0x6F856120, 2) == b"\x8b\xd9",
      "mov edi,edx / mov ebx,ecx = register-arg pair (ecx=send host, edx=payload ptr)")
check("S3.dscache-ctor", rb(0x6F856168, 10) == bytes.fromhex("c78524faffff1032976f") and rb(0x6F856180, 6) == bytes.fromhex("ff151032976f"),
      "CDataStoreCache<1460> vft 0x6f973210 store + call [0x6f973210] (EV12-5 vft re-pin join)")
check("S3.f7", rb(0x6F856186, 5) == bytes.fromhex("68f7000000") and e8_target(0x6F856198) == 0x6F04DFA0,
      "push 0xf7 (68 imm32 form) + call FUN_6f04dfa0 = frame sync byte")
check("S3.op2a", rb(0x6F85619D, 2) == b"\x6a\x2a" and e8_target(0x6F8561A5) == 0x6F04DFA0,
      "push 0x2a (6a imm8 form) + call FUN_6f04dfa0 = wire op 0x2a")
check("S3.u16-0", rb(0x6F8561B6, 2) == b"\x6a\x00" and e8_target(0x6F8561B8) == 0x6F04E050,
      "push 0 + call FUN_6f04e050 = u16(0) append (E5(a) u16 serializer join)")
check("S3.866b50", rb(0x6F8561BD, 2) == b"\x8b\xd7" and e8_target(0x6F8561C5) == 0x6F866B50,
      "mov edx,edi + call FUN_6f866b50 = caller-edx payload bytes append")
check("S3.send", rb(0x6F856203, 2) == b"\x8b\xcb" and e8_target(0x6F856205) == 0x6F1648E0,
      "mov ecx,ebx + call FUN_6f1648e0 = dispatch through caller-ecx (op 0x14 arm [ebp-8] host)")
check("S3.cleanup", rb(0x6F85625A, 10) == bytes.fromhex("c78524faffff1c21956f") and rb(0x6F856284, 6) == bytes.fromhex("ff152021956f")
      and e8_target(0x6F85629F) == 0x6F771125 and rb(0x6F8562A7, 1) == b"\xc3",
      "CDataStore vft re-store + dtor call [0x6f952120] (EV12-1 e0319 G7 join) + cookie + bare ret")
check("S3.arm-gate", rb(0x6F8602B6, 2) == b"\x83\xf8" and rb(0x6F8602B9, 2) == b"\x74\x0b",
      "op 0x14 arm: cmp eax,2; je @0x6f8602b6 = !=2 gate before 8560f0")
check("S3.arm-call", rb(0x6F8602BB, 3) == bytes.fromhex("8b4df8") and rb(0x6F8602BE, 3) == bytes.fromhex("8d5513")
      and e8_target(0x6F8602C1) == 0x6F8560F0,
      "arm: mov ecx,[ebp-8] @0x6f8602bb + lea edx,[ebp+0x13] @0x6f8602be + call FUN_6f8560f0 @0x6f8602c1")
check("S3.862510-join", e8_target(0x6F8602AE) == 0x6F862510,
      "op 0x14 tail call FUN_6f862510 @0x6f8602ae (body chain = EV5 fact-22 in-library join: 85c360/864ae0 state9/863c70/85bfc0; zero new evidence)")
check("S3.8560f0-caller", text_callers(0x6F8560F0) == [0x6F8602C1],
      "FUN_6f8560f0 single E8 caller = op 0x14 arm site (dual channel with REA callers [0x6f8601c0])")

# ---------------------------------------------------------------- S4: FUN_6f8857f0 (op 0x51 forward = Warden feed)
emit("")
emit("-- S4  FUN_6f8857f0 body closure + WardenClient identity + caller map --")
check("S4.entry", rb(0x6F8857F0, 7) == bytes.fromhex("558bec51578bf9"), "prologue mov edi,ecx (this)")
check("S4.gate", rb(0x6F8857F7, 4) == bytes.fromhex("837f0400") and rb(0x6F8857FB, 2) == b"\x74\x7e",
      "cmp dword [edi+4],0; je @0x6f8857f7 = [this+4] module-object gate")
check("S4.blob", rb(0x6F885801, 3) == bytes.fromhex("8d4f2c") and e8_target(0x6F885807) == 0x6F04EA40,
      "lea ecx,[edi+0x2c] + call FUN_6f04ea40 @0x6f885807 = blob append into [this+0x2c] buffer (E5(a) blob join)")
check("S4.vt24", rb(0x6F88581C, 3) == bytes.fromhex("ff5024"),
      "call dword [eax+0x24] @0x6f88581c = vt slot-9 dispatch on [this+0x2c] (e0313 SS8 station join re-pin)")
check("S4.vt8", rb(0x6F885830, 2) == b"\x8b\x01" and rb(0x6F885835, 2) == b"\x8b\x40\x08"[:2] and rb(0x6F885838, 2) == b"\xff\xd0",
      "mov eax,[ecx] (ecx=[this+4]); mov eax,[eax+8]; call eax @0x6f885838 = vt slot-2 dispatch on [this+4]")
check("S4.memmove", rb(0x6F885854, 6) == bytes.fromhex("ff156ce4946f"),
      "call dword [0x6f94e46c] @0x6f885854 = MSVCR120!memmove IAT (buffer trim)")
check("S4.3c-store", rb(0x6F885865, 3) == bytes.fromhex("89473c") and e8_target(0x6F885868) == 0x6F885270,
      "mov dword [edi+0x3c],eax @0x6f885865 (remaining length) + call FUN_6f885270 success continuation")
check("S4.885890", e8_target(0x6F885876) == 0x6F885890 and rb(0x6F885871, 3) == bytes.fromhex("c20800"),
      "failure path call FUN_6f885890 @0x6f885876; stdcall ret 8 (2 stack args)")
check("S4.885270-body", rb(0x6F885273, 4) == bytes.fromhex("837e4400") and rb(0x6F885279, 7) == bytes.fromhex("c7464400000000")
      and {0x6F8852F0, 0x6F885750, 0x6F8852A0} <= e8_set(0x6F885270, 0x28),
      "885270: cmp/mov [esi+0x44] reset + calls {8852f0,885750,8852a0(0,0)} (success flush chain)")
check("S4.warden-free", rb(0x6F8858B1, 5) == bytes.fromhex("681c90a66f") and rb(0x6F8858AF, 2) == b"\x6a\x79"
      and e8_target(0x6F8858B7) == 0x6F1205CE,
      "885890: push 0x79 (line) + push 'WardenClient.cpp' @0x6fa6901c + call FUN_6f1205ce = typed free w/ file-line audit")
check("S4.warden-vt1c", rb(0x6F8858C2, 7) == bytes.fromhex("c7462400000000") and rb(0x6F8858C9, 7) == bytes.fromhex("c7462800000000")
      and rb(0x6F8858D0, 3) == bytes.fromhex("ff501c") and rb(0x6F8858D3, 7) == bytes.fromhex("c7464400000000"),
      "885890: [+0x24]/[+0x28] clear + call [eax+0x1c] (vt slot-7 on [this+0x2c]) + [+0x44] clear")
check("S4.tdname", rb(0x6FBB5944, 19) == b".?AVWardenClient@@\x00",
      "TD name '.?AVWardenClient@@' @0x6fbb5944 (TD base 0x6fbb593c; name census new pin)")
col = struct.unpack_from("<I", rb(0x6FACFECC, 4))[0]
check("S4.col", col == 0x6FBB593C and struct.unpack_from("<I", rb(0x6FACFEC0, 4))[0] == 0,
      "COL 0x6facfec0 sig=0 -> TD 0x6fbb593c (RTTI chain in-archive)")
check("S4.vtable", struct.unpack_from("<I", rb(0x6FA68FE4, 4))[0] == 0x6FACFEC0
      and struct.unpack_from("<5I", rb(0x6FA68FE8, 20)) == (0x6F8852E0, 0x6F8855B0, 0x6F885510, 0x6F8854D0, 0x6F8854F0),
      "WardenClient static vtable 0x6fa68fe8 (vtable-4 = COL 0x6facfec0); slots[0..4] all in 0x6f885xxx Warden band")
ctor_sites = []
for rm in range(8):
    pat = bytes([0xC7, rm]) + struct.pack("<I", 0x6FA68FE8)
    i = img.traw
    while True:
        j = img.data.find(pat, i, img.traw + img.tn)
        if j < 0:
            break
        ctor_sites.append(img.off2va(j))
        i = j + 1
check("S4.ctor-sites", sorted(ctor_sites) == [0x6F885134, 0x6F8851D9],
      "vft-store ctor sites {0x6f885134 in FUN_6f885120, 0x6f8851d9 in FUN_6f8851b0} = WardenClient ctors (mov dword [esi],0x6fa68fe8)")
check("S4.library-base", rb(0x6FBB5960, 21) == b".?AULibrary@Client@@\x00"
      and rb(0x6F885110, 6) == bytes.fromhex("c701c88fa66f")
      and struct.unpack_from("<6I", rb(0x6FA68FC8, 24)) == (0x6F771134,) * 6,
      "neighbor base = Client::Library pure-virtual (TD base 0x6fbb5958, name @0x6fbb5960; vft 0x6fa68fc8 all slots __purecall 0x6f771134; FUN_6f885110 zero-caller base form)")
check("S4.ctor-callers", text_callers(0x6F885120) == [0x6F7A563F, 0x6F857FAF] and sorted(text_callers(0x6F8851B0)) == [0x6F7A7A5E, 0x6F8590D9, 0x6F885246],
      "ctor caller edges: 885120 <- {0x6f7a563f, 0x6f857faf}, 8851b0 <- {0x6f7a7a5e, 0x6f8590d9, 0x6f885246}")
evf = load_raw(RAW_JOBS[5])
contain2 = {}
for r in evf["results"]:
    if r["call"]["tool"] == "resolve_containing_procedure":
        nr = json.loads(raw_text(r)).get("normalized_result", {})
        contain2[r["call"]["args"]["address"]] = (nr.get("found"), (nr.get("procedure") or {}).get("name"))
check("S4.ctor-containment", contain2.get("0x6f857faf") == (True, "FUN_6f857f60") and contain2.get("0x6f8590d9") == (True, "FUN_6f858e30"),
      "EngineNet-band ctor call sites: 0x6f857faf in FUN_6f857f60 / 0x6f8590d9 in FUN_6f858e30 (REA resolve; session-side construction face)")
check("S4.8857f0-callers", sorted(text_callers(0x6F8857F0)) == [0x6F7B662C, 0x6F8620B7],
      "E8 census {0x6f7b662c in FUN_6f7b6600, 0x6f8620b7 in op 0x51 arm} == REA callers {6f7b6600, 6f862060} dual channel")
check("S4.7b6600-body", rb(0x6F7B6613, 5)[-4:] == struct.pack("<I", (0x6F795510 - 0x6F7B6618) & 0xFFFFFFFF)
      and rb(0x6F7B6626, 3) == bytes.fromhex("8d4e10") and e8_target(0x6F7B662C) == 0x6F8857F0
      and rb(0x6F7B6633, 3) == bytes.fromhex("394614") and rb(0x6F7B663D, 3) == bytes.fromhex("c21000"),
      "FUN_6f7b6600: call FUN_6f795510 (chunk source) + lea ecx,[esi+0x10] + call FUN_6f8857f0 @0x6f7b662c + [esi+0x14] setne + ret 0x10")
check("S4.7b6600-caller", text_callers(0x6F7B6600) == [0x6F7B2937],
      "FUN_6f7b6600 single E8 caller 0x6f7b2937 (in FUN_6f7b28f0, REA resolve join)")

# ---------------------------------------------------------------- S5: 850830/8508a0 dispatch inners + 850ab0 ECX chain
emit("")
emit("-- S5  dispatch inner bodies + [node+0x58] ECX consumption chain (pseudocode-vs-bytes divergence) --")
check("S5.850830-record", rb(0x6F850849, 6) == bytes.fromhex("8885f8feffff") and rb(0x6F850854, 7) == bytes.fromhex("668985f9feffff"),
      "850830 record {u8@+0, u16@+1} stack stores @0x6f850849/0x6f850854 (e0325 record-shape join)")
check("S5.850830-passthru", rb(0x6F85085B, 2) == b"\x8b\xf1" and rb(0x6F850877, 2) == b"\x8b\xce",
      "850830 mov esi,ecx @0x6f85085b + mov ecx,esi @0x6f850877 = caller ECX passthrough into shell 84cc40")
check("S5.850830-shell", rb(0x6F85087A, 2) == b"\x6a\x20" and e8_target(0x6F85087C) == 0x6F84CC40 and rb(0x6F85088F, 3) == bytes.fromhex("c20c00"),
      "push 0x20 + call FUN_6f84cc40 (kind 0x20 shell) + ret 0xc")
check("S5.8508a0-seh", rb(0x6F8508A0, 10) == bytes.fromhex("558bec6aff68d8d3936f"), "SEH prologue push 0x6f93d3d8")
check("S5.8508a0-free", rb(0x6F8508EE, 6) == bytes.fromhex("ff7008ff7004") and e8_target(0x6F8508F4) == 0x6F851E90,
      "8508a0: push [eax+8]; push [eax+4]; call FUN_6f851e90 @0x6f8508f4 = incoming-roster release (param != local gate @0x6f8508ea)")
check("S5.8508a0-shell", rb(0x6F8508FF, 2) == b"\x6a\x2e" and e8_target(0x6F850901) == 0x6F84CD20,
      "push 0x2e + call FUN_6f84cd20 (kind 0x2e shell) with ECX passthrough")
check("S5.8508a0-tdfree", rb(0x6F85090D, 10) == bytes.fromhex("6a006afe687ca9b86f50") and e8_target(0x6F850917) == 0x6F1205CE
      and rb(0x6F85092B, 3) == bytes.fromhex("c20400"),
      "push {0,-2,TD 0x6fb8a97c} + call FUN_6f1205ce = OFFICIALPLAYER-tagged free + ret 4")
check("S5.850ab0-ecx", rb(0x6F850AB7, 2) == b"\x8b\xf1" and rb(0x6F850AED, 3) == bytes.fromhex("8b4e14"),
      "850ab0 mov esi,ecx @0x6f850ab7 + mov ecx,[esi+0x14] @0x6f850aed = [node+0x58] IS consumed (Ghidra pseudocode hid this)")
check("S5.850ab0-vt28", rb(0x6F850AEA, 3) == bytes.fromhex("ff5028"),
      "call dword [eax+0x28] @0x6f850aea = DataStore vt slot-10 read into {out1,out2,out3}")
check("S5.850ab0-sched", rb(0x6F850AF3, 2) == b"\x6a\x14" and rb(0x6F850AF6, 5) == bytes.fromhex("ba18000000")
      and e8_target(0x6F850AFB) == 0x6F0578D0,
      "push 0x14 + mov edx,0x18 + call FUN_6f0578d0 = EvtSched enqueue(ecx=[this+0x14]) (e0325 scheduler join)")
check("S5.850ab0-immediate", rb(0x6F850B07, 2) == b"\x8b\xce" and e8_target(0x6F850B0C) == 0x6F851150,
      "enqueue-fail path: mov ecx,esi + call FUN_6f851150 @0x6f850b0c = immediate dispatch on [node+0x58] object (observer set +0x664 e0325 join)")
check("S5.850ab0-tick", e8_target(0x6F850AB9) == 0x6F154D30,
      "call FUN_6f154d30 @0x6f850ab9 = GetTickCount thunk (EV6(h) time-source join)")
check("S5.850830-caller", text_callers(0x6F850830) == [0x6F8626E4] and text_callers(0x6F8508A0) == [0x6F8609D6],
      "single E8 callers {850830<-862570 chat parse, 8508a0<-860840 op 0x47} == REA callers dual channel")
check("S5.w20-83f020", rb(0x6F83F026, 4) == bytes.fromhex("0fb60650") and e8_target(0x6F83F02A) == 0x6F04DFA0
      and e8_target(0x6F83F036) == 0x6F04E050 and e8_target(0x6F83F046) == 0x6F04EA40,
      "kind 0x20 writer FUN_6f83f020 = {u8@[esi] -> dfa0, u16@[esi+1] -> e050, bytes@[esi+3] -> ea40} wire {u8,u16,bytes}")
check("S5.w2e-83f050", rb(0x6F83F051, 2) == b"\x6a\x10" and e8_target(0x6F83F055) == 0x6F83DA70,
      "kind 0x2e writer FUN_6f83f050 = push 0x10 cap + call FUN_6f83da70 list append {u8 count, records via 6f83f4e0}")
hits58 = []
for rm in (0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47):
    pat = bytes([0xC7, rm, 0x58])
    i = img.traw
    while True:
        j = img.data.find(pat, i, img.traw + img.tn)
        if j < 0:
            break
        imm = struct.unpack_from("<I", img.data, j + 3)[0]
        if 0x6F900000 <= imm < 0x6FA00000:
            hits58.append((img.off2va(j), rm, imm))
        i = j + 1
check("S5.58-vtable-census", sorted(hits58) == [(0x6F3CAD10, 0x46, 0x6F95254C), (0x6F642FF9, 0x46, 0x6F96FD80),
                                                (0x6F64339E, 0x46, 0x6F96FD80), (0x6F896AA4, 0x47, 0x6F95254C)],
      "[x+0x58] vtable-imm32 store census (disp8 forms): 4 hits = CAgentTimer x2 + FloatMini x2, none EngineNet-band")

# ---------------------------------------------------------------- S6: writer host census + 83f0e0 orphan (3 channels)
emit("")
emit("-- S6  44-shell writer table + FUN_6f83f0e0 orphan determination --")
SHELLS = {
    0x1: 0x6F84BBA0, 0x2: 0x6F84BC80, 0x3: 0x6F84C700, 0x4: 0x6F84C7E0, 0x5: 0x6F84C620, 0x6: 0x6F84C460,
    0x7: 0x6F84C8C0, 0x8: 0x6F84C540, 0x9: 0x6F84D880, 0xA: 0x6F84D960, 0xB: 0x6F84D6C0, 0xC: 0x6F84DA40,
    0xD: 0x6F84D7A0, 0xE: 0x6F84B9E0, 0xF: 0x6F84BAC0, 0x10: 0x6F84C1C0, 0x11: 0x6F84C000, 0x12: 0x6F84D5E0,
    0x13: 0x6F84DB20, 0x14: 0x6F84C2A0, 0x15: 0x6F84C380, 0x16: 0x6F84CE00, 0x17: 0x6F84CEE0, 0x18: 0x6F84CFC0,
    0x19: 0x6F84CA80, 0x1A: 0x6F84C0E0, 0x1B: 0x6F84CB60, 0x1C: 0x6F84C9A0, 0x20: 0x6F84CC40, 0x21: 0x6F84D500,
    0x22: 0x6F84DEA0, 0x23: 0x6F84DF80, 0x24: 0x6F84DDC0, 0x25: 0x6F84DCE0, 0x26: 0x6F84D180, 0x27: 0x6F84D260,
    0x28: 0x6F84D0A0, 0x29: 0x6F84D420, 0x2A: 0x6F84D340, 0x2B: 0x6F84BF20, 0x2C: 0x6F84BE40, 0x2D: 0x6F84BD60,
    0x2E: 0x6F84CD20, 0x2F: 0x6F84DC00,
}
writer_map = {}
ok = True
for kind, e in sorted(SHELLS.items()):
    hits = [t for _s, t in e8_sites(e, 0xE0) if 0x6F83E000 <= t < 0x6F840000]
    if len(hits) != 1:
        ok = False
    writer_map[kind] = hits[0] if hits else None
check("S6.writer-1-per-shell", ok, "44 shells (L646 table) each exactly one writer-band E8")
check("S6.writer-sample", writer_map[0x14] == 0x6F83EEB0 and writer_map[0x15] == 0x6F83EEE0 and writer_map[0x18] == 0x6F83F0D0
      and writer_map[0x27] == 0x6F83F120 and writer_map[0x28] == 0x6F83F100 and writer_map[0x2A] == 0x6F83F130,
      "kinds 0x14/0x15 writers {83eeb0, 83eee0} new pins; 0x18/0x27/0x28/0x2a re-pin (E14-3 join)")
check("S6.83f0e0-nohost", 0x6F83F0E0 not in writer_map.values(),
      "83f0e0 absent from 44-shell writer table (host shell does not exist in L646 kinds)")
check("S6.83f0e0-nocaller", text_callers(0x6F83F0E0) == [], "83f0e0 zero E8 callers in all .text (channel 2)")
check("S6.83f0e0-bytes", rb(0x6F83F0E0, 6) == bytes.fromhex("568bf2578bf9") and rb(0x6F83F0E6, 4) == bytes.fromhex("0fb60650")
      and e8_target(0x6F83F0EA) == 0x6F04DFA0 and rb(0x6F83F0EF, 3) == bytes.fromhex("ff7604")
      and e8_target(0x6F83F0F4) == 0x6F04E1D0 and rb(0x6F83F0F9, 5) == bytes.fromhex("8bc75f5ec3"),
      "83f0e0 body = {u8@[edx] -> dfa0, u32@[edx+4] -> e1d0, ret} {u8,u32} variant (E14-3 byte face maintained; channel 3 = Ghidra no-procedure)")
check("S6.w14-83eeb0", rb(0x6F83EEB6, 2) == b"\xff\x36" and e8_target(0x6F83EEB8) == 0x6F04E1D0
      and e8_target(0x6F83EEC2) == 0x6F04E1D0 and e8_target(0x6F83EECC) == 0x6F83F3E0,
      "kind 0x14 writer FUN_6f83eeb0 = {u32@[esi], u32@[esi+4], blob via f3e0@[esi+8]} (new wire face)")
check("S6.w15-83eee0", e8_target(0x6F83EEE8) == 0x6F04E1D0 and e8_target(0x6F83EEF4) == 0x6F04DFA0
      and e8_target(0x6F83EEFE) == 0x6F83F530 and e8_target(0x6F83EF08) == 0x6F83F3E0
      and e8_target(0x6F83EF15) == 0x6F04E1D0,
      "kind 0x15 writer FUN_6f83eee0 = {u32@[esi], u8@[esi+4], blob f530@[esi+5], blob f3e0@[esi+0x20], u32@[esi+0xd8]} (new wire face)")
check("S6.f3e0-face", e8_target(0x6F83F3E7) == 0x6F04EA50 and rb(0x6F83F3EC, 3) == bytes.fromhex("8d4620"),
      "FUN_6f83f3e0 = fixed-blob serializer via FUN_6f04ea50 x3 {+0,+0x20,+0x30} + u32@[+0xb0]/[+0xb4] (helper face, deep-read on demand)")

# ---------------------------------------------------------------- S7: bookkeeping
emit("")
emit("-- S7  bookkeeping --")
check("S7.jobs", len(RAW_JOBS) == 6, "ev42-a..f six jobs: 10 bodies + 14 procedure_info + 5 callers + 4 resolves; isError only at 83f0e0 (no-procedure)")
NEG = [0x6F850550, 0x6F83F0E0]
POS = [0x6F8560F0, 0x6F8857F0, 0x6F850830, 0x6F8508A0, 0x6F84C2A0, 0x6F84C380, 0x6F8505B0, 0x6F7B6600, 0x6F862510]
check("S7.e9-companion", all(text_callers_e9(t) == [] for t in NEG + POS),
      "E9 jmp-thunk companion census: zero E9 callers for all 11 targets (negatives 850550/83f0e0 hold under both codes)")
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
