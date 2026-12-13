# -*- coding: utf-8 -*-
"""MENU-EV34（E-0341 增补 EV14）探针：EV13 新残沿（低优）续取证。

零桥 capstone + PE 直读 + 在档 raw 消费（ev38-a..e 本窗新投 + ev25-d 在库 join）。
运行：python -I evidence/parsers/probe_e0341ev14_residues.py --write|--check
摘要：evidence/summaries/e0341ev14-residues.txt（--write/--check 双跑逐字节同哈希）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev14-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

RAW_DIR = os.path.join("evidence", "raw")
RAW_JOBS = [
    "out-20261213063146-ev38-a-cb2-h4-be3d.json",
    "out-20261213063150-ev38-b-cb2-h4b-ya4p.json",
    "out-20261213063152-ev38-c-cb2-h4c-uop6.json",
    "out-20261213063155-ev38-d-chatasm-lpq0.json",
    "out-20261213063156-ev38-e-kindshells-cvx4.json",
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
    d = json.load(open(os.path.join(RAW_DIR, name), encoding="utf-8"))
    return d


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

# ---------------------------------------------------------------- S0: identity
emit("MENU-EV34 probe (E-0341 EV14): EV13 new residues closure, 2026-12-13")
check("S0.dll-hash", img.sha256 == GAME_DLL_SHA256,
      "Game.dll %s" % img.sha256[:16])
for nm in RAW_JOBS:
    d0 = load_raw(nm)
    t0 = "".join(x.get("text", "") for x in d0["results"][0]["result"].get("content", [])
                 if isinstance(x, dict) and x.get("type") == "text")
    dig = json.loads(t0).get("subject", {}).get("digest", {}).get("sha256", "")
    check("S0.subject %s" % nm[4:26], dig == GAME_DLL_SHA256, dig[:16])

# ---------------------------------------------------------------- S1: ev38 raw join (19 bodies)
emit("")
emit("-- S1  ev38-a..e raw join (19 decompiled bodies returned) --")
raw_bodies = {}
for nm in RAW_JOBS:
    d = load_raw(nm)
    for r in d["results"]:
        c = r["call"]
        if c["tool"] == "batch_decompile":
            t = "".join(x.get("text", "") for x in r["result"].get("content", []) if isinstance(x, dict) and x.get("type") == "text")
            ev = json.loads(t)
            for it in ev["normalized_result"]["items"]:
                raw_bodies[str(it.get("address"))] = it.get("pseudocode") or ""
WANT19 = sorted(["0x6f8601c0", "0x6f85fd70", "0x6f85fc50", "0x6f85fb50", "0x6f85e700",
                 "0x6f85ea30", "0x6f85eaf0", "0x6f860840", "0x6f8616b0", "0x6f862060",
                 "0x6f861800", "0x6f861820", "0x6f862570", "0x6f8507a0", "0x6f850a70",
                 "0x6f84cfc0", "0x6f84d260", "0x6f84d0a0", "0x6f84d340"])
check("S1.bodies-19", sorted(raw_bodies) == WANT19 and all(raw_bodies[a].strip() for a in WANT19),
      "19/19 resolved non-empty")

# ---------------------------------------------------------------- S2: op 0x14 (6f8601c0)
emit("")
emit("-- S2  op 0x14 FUN_6f8601c0 = lag-chain +0x44 {1->7} write arm --")
check("S2.reader", e8_target(0x6F8601D3) == 0x6F853490,
      "reader E8 @0x6f8601d3 -> FUN_6f853490")
check("S2.lock", rb(0x6F860203, 5) == bytes.fromhex("b95814bf6f") and e8_target(0x6F860208) == 0x6F157840,
      "mov ecx,0x6fbf1458 @0x6f860203 + call FUN_6f157840")
check("S2.keptflag-test", rb(0x6F86024F, 10) == bytes.fromhex("f7808000000000001000"),
      "test dword [eax+0x80],0x100000 @0x6f86024f (EV22 kept-map flag join)")
check("S2.44-cmp", rb(0x6F860295, 6) == bytes.fromhex("837f44017507"),
      "cmp dword [edi+0x44],1; jne @0x6f860295")
check("S2.44-store7", rb(0x6F86029B, 7) == bytes.fromhex("c7474407000000"),
      "mov dword [edi+0x44],7 @0x6f86029b = +0x44 domain 4th write road {1->7}")
ts = e8_set(0x6F8601C0, 0x120)
check("S2.tail-callees", 0x6F862510 in ts and 0x6F8560F0 in ts,
      "tail callees FUN_6f862510 + FUN_6f8560f0 in E8 census (bodies deferred)")

# ---------------------------------------------------------------- S3: op 0x3e (6f85fd70) / op 0x3f (6f85fc50)
emit("")
emit("-- S3  op 0x3e STARTUPLOAD-ack arm + op 0x3f STARTDOWNLOAD-ack arm --")
check("S3e.reader", e8_target(0x6F85FD80) == 0x6F853070,
      "reader E8 @0x6f85fd80 -> FUN_6f853070")
check("S3e.240=2", rb(0x6F85FE66, 10) == bytes.fromhex("c7834002000002000000"),
      "mov dword [ebx+0x240],2 @0x6f85fe66 (E10 kind-dword 11-station join re-pin)")
check("S3e.244-store", rb(0x6F85FE73, 6) == bytes.fromhex("888344020000"),
      "mov byte [ebx+0x244],al @0x6f85fe73 = supplier slot byte store")
check("S3e.248-store", rb(0x6F85FE7C, 6) == bytes.fromhex("898348020000"),
      "mov dword [ebx+0x248],eax @0x6f85fe7c = resume-offset u32 store (new pin)")
check("S3e.first8", rb(0x6F85FE82, 7) == bytes.fromhex("c7450808000000") and e8_target(0x6F85FE95) == 0x6F85BDB0,
      "mov dword [ebp+8],8 @0x6f85fe82 + call FUN_6f85bdb0 @0x6f85fe95 (e0325 L142 first-wave join)")
check("S3e.fallback", e8_target(0x6F85FEA8) == 0x6F85BEC0,
      "call FUN_6f85bec0 @0x6f85fea8 = 0x42 re-request fallback")
ts = e8_set(0x6F85FD70, 0x150)
check("S3e.e8set", {0x6F853070, 0x6F157840, 0x6F85C2B0, 0x6F863120, 0x6F158460, 0x6F840450} <= ts,
      "body E8 set contains reader/lock/rec-getter/chain-walk/unlock/presence")
check("S3f.reader", e8_target(0x6F85FC60) == 0x6F852FC0,
      "reader E8 @0x6f85fc60 -> FUN_6f852fc0")
ts = e8_set(0x6F85FC50, 0x120)
check("S3f.e8set", {0x6F852FC0, 0x6F157840, 0x6F85C2B0, 0x6F863120, 0x6F158460, 0x6F840450, 0x6F85BEC0} <= ts,
      "body E8 set 7 calls (e0325 L143 join)")
check("S3f.240=4", rb(0x6F85FD43, 10) == bytes.fromhex("c7834002000004000000"),
      "mov dword [ebx+0x240],4 @0x6f85fd43 = download-state 4 store (E10 kind-dword join re-pin)")

# ---------------------------------------------------------------- S4: op 0x40 (6f85fb50) DistFileProgress
emit("")
emit("-- S4  op 0x40 = DistFileProgress kind-0x2c relay arm --")
check("S4.reader", e8_target(0x6F85FB9E) == 0x6F852F10,
      "reader E8 @0x6f85fb9e -> FUN_6f852f10")
check("S4.state6", rb(0x6F85FBDE, 7) == bytes.fromhex("83be3001000006"),
      "cmp dword [esi+0x130],6 @0x6f85fbde (state<6 gate)")
check("S4.k2c", e8_target(0x6F85FBFF) == 0x6F850320,
      "call FUN_6f850320 @0x6f85fbff = kind 0x2c wrapper (E10-7 kind-table join)")
check("S4.tdname", rb(0x6FB8A958, 27) == b".?AUDISTFILEPROGRESS@Net@@\x00",
      "TD name @0x6fb8a958 = '.?AUDISTFILEPROGRESS@Net@@' (payload type name, new pin)")
o = img.va2off(0x6F85FB50)
idx = img.data.find(struct.pack("<I", 0x6FB8A958), o, o + 0x100)
check("S4.tdname-push", idx > 0,
      "TD-name imm32 push site @0x%x in body" % img.off2va(idx))
ts = e8_set(0x6F85FB50, 0x100)
check("S4.e8set", {0x6F852F10, 0x6F157840, 0x6F85C2B0, 0x6F850320, 0x6F158460, 0x6F1205CE} <= ts,
      "body E8 set incl. typed-free FUN_6f1205ce")

# ---------------------------------------------------------------- S5: op 0x43 (6f85e700) map-chunk receive
emit("")
emit("-- S5  op 0x43 receive-chunk arm body closure (e0325 L144 refine) --")
check("S5.lengate", rb(0x6F85E734, 6) == bytes.fromhex("81fba2050000") and rb(0x6F85E73A, 2) == b"\x77\x68",
      "cmp ebx,0x5a2; ja @0x6f85e734 = payload len gate (L144 len-14<=0x5a2 byte landing)")
check("S5.240=3", rb(0x6F85E8B0, 10) == bytes.fromhex("c7864002000003000000"),
      "mov dword [esi+0x240],3 @0x6f85e8b0 (E10 join re-pin)")
check("S5.240=1", rb(0x6F85E92C, 10) == bytes.fromhex("c7864002000001000000"),
      "mov dword [esi+0x240],1 @0x6f85e92c = completion path resets to 1 (E10 join re-pin)")
check("S5.240=5", rb(0x6F85E9B6, 10) == bytes.fromhex("c7864002000005000000"),
      "mov dword [esi+0x240],5 @0x6f85e9b6 = post-persist gate write (L144 refine: gated on persist code != 1)")
ts = e8_set(0x6F85E700, 0x330)
check("S5.e8set", {0x6F865B90, 0x6F157840, 0x6F85C2B0, 0x6F841200, 0x6F85CB40, 0x6F854170,
                   0x6F84F7A0, 0x6F850280, 0x6F85BEC0, 0x6F158460} <= ts,
      "body E8 set 10 calls = reader/lock/rec/crc/supplier/ACK/persist/persist-notify/re-request/unlock (E10-3 esi-source join)")

# ---------------------------------------------------------------- S6: op 0x44 (6f85ea30) / op 0x45 (6f85eaf0)
emit("")
emit("-- S6  op 0x44 ACK-continue arm + op 0x45 NOT-OK fallback arm --")
ts = e8_set(0x6F85EA30, 0xC0)
check("S6a.e8set", {0x6F852780, 0x6F157840, 0x6F85C2B0, 0x6F85CB40, 0x6F85BDB0, 0x6F158460} <= ts,
      "body E8 set 6 calls; FUN_6f85bdb0 = next-chunk continue (single)")
check("S6a.unlock1", rb(0x6F85EAD3, 7) == bytes.fromhex("6a01b95814bf6f") and e8_target(0x6F85EADA) == 0x6F158460,
      "push 1 lock-level form @0x6f85ead3 + unlock call")
check("S6a.retc", rb(0x6F85EAE7, 3) == b"\xc2\x0c\x00",
      "ret 0xc @0x6f85eae7 = stdcall 3-arg cb2 stub convention")
ts = e8_set(0x6F85EAF0, 0xD4)
check("S6b.e8set", {0x6F852830, 0x6F157840, 0x6F85C2B0, 0x6F85CB40, 0x6F85BEC0, 0x6F158460} <= ts,
      "body E8 set 6 calls; FUN_6f85bec0 = 0x42 re-request (e0325 L145 join)")
check("S6b.248=0", rb(0x6F85EB9A, 10) == bytes.fromhex("c7874802000000000000"),
      "mov dword [edi+0x248],0 @0x6f85eb9a = resume-offset clear (new pin)")
check("S6b.retc", rb(0x6F85EBC1, 3) == b"\xc2\x0c\x00",
      "ret 0xc @0x6f85ebc1")

# ---------------------------------------------------------------- S7: op 0x47 (6f860840) OfficialPlayer roster arm
emit("")
emit("-- S7  op 0x47 = OfficialPlayer roster-load arm --")
check("S7.entry", rb(0x6F860840, 10) == bytes.fromhex("558bec6aff68d8e9936f"),
      "SEH prologue push 0x6f93e9d8 (decompile puStack_c join)")
check("S7.keptflag", rb(0x6F86086B, 10) == bytes.fromhex("f7878000000000001000"),
      "test dword [edi+0x80],0x100000 @0x6f86086b; jne +0x19 -> kept-map flag mandatory gate")
check("S7.countgate", rb(0x6F860907, 3) == bytes.fromhex("8b7dec") and rb(0x6F86090A, 6) == bytes.fromhex("3bbe2c010000"),
      "mov edi,[ebp-0x14] @0x6f860907 + cmp edi,[esi+0x12c] @0x6f86090a = count==[node+0x12c] equality gate")
check("S7.stride", rb(0x6F860922, 3) == bytes.fromhex("8d0cff") and rb(0x6F860925, 2) == b"\x03\xc9" and rb(0x6F860933, 3) == bytes.fromhex("83e912"),
      "lea ecx,[edi+edi*8]; add ecx,ecx @0x6f860922 = count*9*2; sub ecx,0x12 @0x6f860933 = record stride 0x12")
check("S7.slotmatch", rb(0x6F860946, 8) == bytes.fromhex("8a133890b4000000"),
      "mov dl,[ebx] + cmp byte [eax+0xb4],dl @0x6f860948 = record slot vs player +0xb4")
check("S7.lenname", rb(0x6F86099C, 6) == bytes.fromhex("8a4b0180f910"),
      "mov cl,[ebx+1]; cmp cl,0x10 @0x6f86099f = name length <= 0x10 gate")
check("S7.namestore", rb(0x6F8609A4, 6) == bytes.fromhex("8888ce000000") and rb(0x6F8609AA, 5) == bytes.fromhex("05cf000000"),
      "mov byte [eax+0xce],cl @0x6f8609a4 + add eax,0xcf = player-node name field write (new pin)")
check("S7.namecpy", e8_target(0x6F8609B8) == 0x6F771A66,
      "call memcpy FUN_6f771a66 @0x6f8609b8 (name bytes copy)")
check("S7.k2e", rb(0x6F8609CF, 3) == bytes.fromhex("8b4e58") and e8_target(0x6F8609D6) == 0x6F8508A0,
      "mov ecx,[esi+0x58] @0x6f8609cf + call FUN_6f8508a0 @0x6f8609d6 = kind 0x2e relay (thiscall node+0x58; E10-7 join)")
check("S7.tdname", rb(0x6FB8A97C, 25) == b".?AUOFFICIALPLAYER@Net@@\x00",
      "TD name @0x6fb8a97c = '.?AUOFFICIALPLAYER@Net@@' (payload type name, new pin)")
check("S7.tdfree", rb(0x6F860977, 4) == bytes.fromhex("6a006afe") and rb(0x6F86097B, 5) == bytes.fromhex("687ca9b86f") and e8_target(0x6F860981) == 0x6F1205CE,
      "push 0; push -2; push TD-name @0x6f86097b; call FUN_6f1205ce = name-tagged free")

# ---------------------------------------------------------------- S8: op 0x50 (6f8616b0) / op 0x51 (6f862060) / thunk pair
emit("")
emit("-- S8  op 0x50/0x51 + op 0x0c/0x48 thunk pair --")
check("S8.op50", rb(0x6F8616B0, 23) == bytes.fromhex("558bec6a00ff7510ff750cff7508e8fd1000005dc20c00")
      and e8_target(0x6F8616BE) == 0x6F8627C0,
      "op 0x50 body = push 0 + 3-arg relay call FUN_6f8627c0 + ret 0xc (27B full form; E12-2 arm-family join)")
check("S8.op51-gate", rb(0x6F862067, 10) == bytes.fromhex("f7878000000000001000"),
      "test dword [edi+0x80],0x100000 @0x6f862067 = kept-map flag mandatory gate")
check("S8.op51-lock0", rb(0x6F862081, 2) == b"\x33\xdb" and rb(0x6F862088, 6) == bytes.fromhex("53b95814bf6f")
      and e8_target(0x6F86208E) == 0x6F157840,
      "xor ebx,ebx; push ebx @0x6f862088 = lock level 0 (variant pin)")
check("S8.op51-relay", rb(0x6F8620B1, 3) == bytes.fromhex("8d4e10") and e8_target(0x6F8620B7) == 0x6F8857F0,
      "lea ecx,[esi+0x10] @0x6f8620b1 + call FUN_6f8857f0 @0x6f8620b7 (thiscall node+0x10)")
check("S8.op51-n14", rb(0x6F8620BC, 3) == bytes.fromhex("395e14"),
      "cmp dword [esi+0x14],ebx @0x6f8620bc = [node+0x14] gate")
check("S8.op0c", rb(0x6F861800, 25) == bytes.fromhex("558bec6a0c6a00ff7510ff750cff7508e88b1000005dc20c00")
      and e8_target(0x6F861810) == 0x6F8628A0,
      "op 0x0c body = push 0xc + push 0 relay call FUN_6f8628a0 + ret 0xc (25B full form; E12-2 thunk-pair join)")
check("S8.op48", rb(0x6F861820, 25) == bytes.fromhex("558bec6a486a00ff7510ff750cff7508e86b1000005dc20c00")
      and e8_target(0x6F861830) == 0x6F8628A0,
      "op 0x48 body = push 0x48 variant, same template (E10-6 8628a0 dual-kind join)")

# ---------------------------------------------------------------- S9: FUN_6f862570 chat parse body closure
emit("")
emit("-- S9  FUN_6f862570 = chat parse body (EV7 join closure) --")
check("S9.reader", e8_target(0x6F8625E5) == 0x6F865B10,
      "reader-constructor E8 @0x6f8625e5 -> FUN_6f865b10")
check("S9.lengate", rb(0x6F862642, 6) == bytes.fromhex("81ff00010000") and rb(0x6F862648, 2) == b"\x77\xd1",
      "cmp edi,0x100; ja @0x6f862642 = payload len <= 0x100 gate")
check("S9.p4gate", rb(0x6F86264A, 4) == bytes.fromhex("837d1400") and rb(0x6F86264E, 2) == b"\x74\x30",
      "cmp dword [ebp+0x14],0; je @0x6f86264a = param_4 rate-limit branch gate")
check("S9.interval", rb(0x6F862650, 6) == bytes.fromhex("69c7e8030000") and rb(0x6F86266B, 3) == bytes.fromhex("c1e805")
      and rb(0x6F86266E, 2) == bytes.fromhex("3bc2") and rb(0x6F862670, 3) == bytes.fromhex("0f47d0"),
      "imul eax,edi,0x3e8 @0x6f862650; shr eax,5 @0x6f86266b; cmp/cmov @0x6f86266e = interval max(1000, len*1000/32)")
check("S9.ratelimit", rb(0x6F862668, 3) == bytes.fromhex("8d4b50") and e8_target(0x6F862673) == 0x6F845120,
      "lea ecx,[ebx+0x50] @0x6f862668 + call FUN_6f845120 @0x6f862673 = deadline-window primitive on slot+0x50 (EV6 fact-35 join)")
check("S9.dc30", rb(0x6F862694, 5) == bytes.fromhex("b93814bf6f") and e8_target(0x6F862699) == 0x6F85DC30,
      "mov ecx,0x6fbf1438 @0x6f862694 (EV31 dc30-host join) + call FUN_6f85dc30")
check("S9.slotcmp", rb(0x6F8626B0, 3) == bytes.fromhex("8a45e9") and rb(0x6F8626B3, 6) == bytes.fromhex("3881b4000000"),
      "mov al,[ebp-0x17] + cmp byte [ecx+0xb4],al @0x6f8626b3 = frame dst-slot match walk")
check("S9.selfgate", rb(0x6F8626CB, 6) == bytes.fromhex("3b9a48010000") and rb(0x6F8626D3, 2) == b"\x3b\xd9",
      "cmp ebx,[edx+0x148] @0x6f8626cb / cmp ebx,ecx @0x6f8626d3 = self-or-elem gate")
check("S9.k20", rb(0x6F8626D7, 3) == bytes.fromhex("8b4a58") and e8_target(0x6F8626E4) == 0x6F850830,
      "mov ecx,[edx+0x58] @0x6f8626d7 + call FUN_6f850830 @0x6f8626e4 = kind 0x20 chat event (thiscall node+0x58; L781 join)")
check("S9.dtor", rb(0x6F86263C, 6) == bytes.fromhex("ff152021956f"),
      "call dword ptr [0x6f952120] @0x6f86263c = DataStore dtor (EV12-1 e0319 G7 join)")

# ---------------------------------------------------------------- S10: FUN_6f8507a0 kind-0x19 payload assembly
emit("")
emit("-- S10  FUN_6f8507a0 kind-0x19 payload assembly full form --")
check("S10.frame", rb(0x6F8507A0, 9) == bytes.fromhex("558bec81ec88000000"),
      "sub esp,0x88 frame @0x6f8507a0")
check("S10.gate", rb(0x6F8507BB, 5) == bytes.fromhex("ba80000000") and rb(0x6F8507C7, 3) == bytes.fromhex("0fb701") and rb(0x6F8507CA, 3) == b"\x66\x3b\xc2",
      "mov edx,0x80 @0x6f8507bb; movzx eax,word [ecx]; cmp ax,dx @0x6f8507ca = u16 len <= 0x80 gate")
check("S10.cpy", e8_target(0x6F8507E2) == 0x6F771A66,
      "call memcpy FUN_6f771a66 @0x6f8507e2 = {u16 len, bytes[len]} local build (130B face)")
check("S10.shell", rb(0x6F8507F3, 2) == b"\x6a\x19" and e8_target(0x6F8507F5) == 0x6F84CA80 and rb(0x6F850808, 3) == b"\xc2\x04\x00",
      "push 0x19 @0x6f8507f3 + call FUN_6f84ca80 (E9 shell-table join) + ret 4")

# ---------------------------------------------------------------- S11: FUN_6f8504b0 tri-branch refinement (ev25-d join)
emit("")
emit("-- S11  FUN_6f8504b0 tri-branch shell host (ev25-d refine) --")
check("S11.k10", rb(0x6F850533, 2) == b"\x6a\x10" and e8_target(0x6F850535) == 0x6F84C1C0,
      "push 0x10 @0x6f850533 + call FUN_6f84c1c0 (ev25-d raw join re-pin)")
check("S11.k14", rb(0x6F850590, 2) == b"\x6a\x14" and e8_target(0x6F850594) == 0x6F84C2A0,
      "push 0x14 @0x6f850590 + call FUN_6f84c2a0 = kind 0x14 branch (new: beyond ev25-d pseudo tail)")
check("S11.k15", rb(0x6F850633, 2) == b"\x6a\x15" and e8_target(0x6F850635) == 0x6F84C380,
      "push 0x15 @0x6f850633 + call FUN_6f84c380 = kind 0x15 branch (new)")
ts = e8_set(0x6F8504B0, 0x1A0)
check("S11.memcpy", 0x6F771A66 in ts and 0x6F771125 in ts,
      "memcpy x2 + cleanup x2 in E8 census (tri-branch bodies)")

# ---------------------------------------------------------------- S12: kind {0x18,0x27,0x28,0x2a} broadcast family wire semantics
emit("")
emit("-- S12  broadcast family: wrapper forms + shell template + writer primitives --")
check("S12.w09f0", rb(0x6F8509F0, 15) == bytes.fromhex("558bec8b450888450b8d450b506a18"),
      "8509f0 = mov eax,[ebp+8]; mov [ebp+0xb],al; lea eax,[ebp+0xb]; push eax; push 0x18 = 1-byte pid frame payload (EV13 form join)")
ts = e8_set(0x6F8509F0, 0x20)
check("S12.w09f0-shell", 0x6F84CFC0 in ts, "shell FUN_6f84cfc0 (kind 0x18)")
check("S12.w0a70", rb(0x6F850A70, 10) == bytes.fromhex("558bec518d45ff506a27") and e8_target(0x6F850A7A) == 0x6F84D260,
      "850a70 = push ecx; lea eax,[ebp-1]; push eax; push 0x27; call FUN_6f84d260 (placeholder-payload form)")
check("S12.w0a10", rb(0x6F850A10, 10) == bytes.fromhex("558bec518d45ff506a2a") and e8_target(0x6F850A1A) == 0x6F84D340,
      "850a10 = same form, kind 0x2a -> FUN_6f84d340 (ev25-d raw join)")
check("S12.w0a30", rb(0x6F850A30, 10) == bytes.fromhex("558bec518d45ff506a28") and e8_target(0x6F850A3A) == 0x6F84D0A0,
      "850a30 = same form, kind 0x28 -> FUN_6f84d0a0 (ev25-d raw join)")
for nm, entry, seh in (("84cfc0", 0x6F84CFC0, 0x6F93CEB8), ("84d0a0", 0x6F84D0A0, 0x6F93CEE8),
                       ("84d260", 0x6F84D260, 0x6F93CF48), ("84d340", 0x6F84D340, 0x6F93CF78)):
    check("S12.%s.seh" % nm, rb(entry, 5) == bytes.fromhex("558bec6aff") and struct.unpack_from("<I", rb(entry + 6, 4))[0] == seh,
          "SEH scope 0x%x" % seh)
check("S12.writer-sites", e8_target(0x6F84D04E) == 0x6F83F0D0 and e8_target(0x6F84D12E) == 0x6F83F100
      and e8_target(0x6F84D2EE) == 0x6F83F120 and e8_target(0x6F84D3CE) == 0x6F83F130,
      "shell writer call sites {0x18->83f0d0, 0x28->83f100, 0x27->83f120, 0x2a->83f130}")
check("S12.writer-stubs", rb(0x6F83F100, 3) == b"\x8b\xc1\xc3" and rb(0x6F83F120, 3) == b"\x8b\xc1\xc3" and rb(0x6F83F130, 3) == b"\x8b\xc1\xc3",
      "83f100/83f120/83f130 = mov eax,ecx; ret 3-byte no-op stubs => kinds 0x27/0x28/0x2a wire payload EMPTY")
check("S12.writer-0x18", rb(0x6F83F0D0, 7) == bytes.fromhex("0fb60256508bf1") and e8_target(0x6F83F0D7) == 0x6F04DFA0,
      "83f0d0 = movzx eax,[edx]; call FUN_6f04dfa0 (E13-3 push-byte join) => kind 0x18 wire payload [u8 pid]")
check("S12.writer-var", rb(0x6F83F0E0, 1) == b"\x56" and e8_target(0x6F83F0EA) == 0x6F04DFA0 and e8_target(0x6F83F0F4) == 0x6F04E1D0,
      "83f0e0 adjacent variant = push byte + dword append {u8,u32} (registered for on-demand host)")
check("S12.auditstr", rb(0x6FA6770C, 30) == b"EngineNet#Recycled#Event#Data\x00",
      "audit string @0x6fa6770c 'EngineNet#Recycled#Event#Data' (new pin)")
sites = []
for _nm, entry in (("a", 0x6F84CFC0), ("b", 0x6F84D0A0), ("c", 0x6F84D260), ("d", 0x6F84D340)):
    idx = img.data.find(struct.pack("<I", 0x6FA6770C), img.va2off(entry), img.va2off(entry) + 0xE0)
    if idx >= 0:
        sites.append(img.off2va(idx))
check("S12.audit-push", len(sites) == 4,
      "string push in all 4 shells @ %s" % " ".join(hex(s) for s in sites))
check("S12.dispatch", e8_target(0x6F84D05C) == 0x6F850AB0 and e8_target(0x6F84D13C) == 0x6F850AB0
      and e8_target(0x6F84D2FC) == 0x6F850AB0 and e8_target(0x6F84D3DC) == 0x6F850AB0,
      "FUN_6f850ab0 dispatcher call in all 4 shells (e0325 L444 join)")
check("S12.dstore-vft", rb(0x6F84CFFE, 7) == bytes.fromhex("c745d41c21956f"),
      "mov dword [ebp-0x2c],0x6f95211c @0x6f84cffe = CDataStore vftable store (template face)")

# ---------------------------------------------------------------- S13: 0x80000 bit-domain closure census
emit("")
emit("-- S13  [node+0x80] 0x80000 bit: exact 2 stations census --")
base, tn, tva = img.traw, img.tn, img.tva
needle = struct.pack("<I", 0x00080000)
form_hits = []
i = base
while i < base + tn:
    j = img.data.find(needle, i, base + tn)
    if j < 0:
        break
    if j >= 6 and img.data[j - 4:j] == struct.pack("<I", 0x80):
        op, modrm = img.data[j - 6], img.data[j - 5]
        if op in (0x81, 0xF7) and 0x80 <= modrm <= 0xBF:
            form_hits.append((img.off2va(j - 6), op, modrm))
    i = j + 1
check("S13.census-2", len(form_hits) == 2 and dict((v, (o, m)) for v, o, m in form_hits).get(0x6F8743BE) == (0xF7, 0x87)
      and dict((v, (o, m)) for v, o, m in form_hits).get(0x6F8756A5) == (0x81, 0x89),
      "exact 2 stations: 0x6f8743be test [edi+0x80],0x80000 + 0x6f8756a5 or [ecx+0x80],0x80000 (E13-4 write join)")
check("S13.readhost", rb(0x6F8742B0, 10) == bytes.fromhex("558bec83ec0c53568bf2"),
      "read-station host FUN_6f8742b0 prologue (cc-run containment; E10-1 Router case2 teardown join)")

# ---------------------------------------------------------------- S14: raw join summary
emit("")
emit("-- S14  raw join bookkeeping --")
check("S14.jobs", len(RAW_JOBS) == 5, "ev38-a..e five jobs, 19 bodies + 19 procedure_info")
emit("")
passed = sum(1 for _n, ok, _d in CHECKS if ok)
failed = sum(1 for _n, ok, _d in CHECKS if not ok)
emit("== summary: %d/%d PASS ==" % (passed, len(CHECKS)))
if failed:
    for n, ok, dd in CHECKS:
        if not ok:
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
