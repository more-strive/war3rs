# -*- coding: utf-8 -*-
"""MENU-EV31（E-0341 增补 EV11）探针：EV10 剩余沿留 (i)-(vii) 续取证。

零桥 capstone + PE 直读 + 在档 raw 消费（ev31-a/ev31-b 本窗新投 + ev26-b/ev22e 引闭 join）。
运行：python -I evidence/parsers/probe_e0341ev11_residues.py --write|--check
摘要：evidence/summaries/e0341ev11-residues.txt（--write/--check 双跑逐字节同哈希）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev11-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

RAWS = {
    "ev31a": "out-20261213021455-ev31-a-bodies-sr1t.json",
    "ev31b": "out-20261213022302-ev31-b-callees-zj94.json",
    "ev26b": "out-20261212134222-ev26-b-followups-xfy3.json",
    "ev22e": "out-20261212035328-ev22e-close-ftlg.json",
}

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


def raw_sc(key):
    d = json.load(open(os.path.join("evidence", "raw", RAWS[key]), encoding="utf-8"))
    return [(r.get("call", {}), r.get("result", {}).get("structuredContent", {}))
            for r in d["results"]]


def body_of(sc_list, proc):
    for call, sc in sc_list:
        if call.get("tool") == "batch_decompile":
            for it in sc.get("normalized_result", {}).get("items", []):
                if str(it.get("address", "")).lower() == proc.lower():
                    return it.get("pseudocode") or ""
    return None


def e8_stations(target, lo=0, hi=0):
    base, tn, tva = img.traw, img.tn, img.tva
    lo = lo or base
    hi = hi or (base + tn)
    out = []
    for i in range(lo, hi - 5):
        if img.data[i] in (0xE8, 0xE9):
            t = tva + (i - base) + 5 + struct.unpack_from("<i", img.data, i + 1)[0]
            if t == target:
                out.append(img.off2va(i))
    return out


def imm32_hits(target):
    pat = struct.pack("<I", target)
    out = []
    idx = 0
    while True:
        i = img.data.find(pat, idx)
        if i < 0:
            break
        hva = None
        for nm, va, vs, raw, rs, ch in img.secs:
            if raw <= i < raw + rs:
                hva = (nm, va + (i - raw))
        out.append(hva if hva else ("overlay", None))
        idx = i + 1
    return out


def e8_call_bytes(site):
    """5 bytes at E8 station; return rel32 target."""
    b = rb(site, 5)
    if b[0] != 0xE8:
        return None
    return site + 5 + struct.unpack_from("<i", b, 1)[0]


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

check("target.sha256", img.sha256 == GAME_DLL_SHA256, img.sha256[:16] + "…")

emit("=" * 78)
emit("MENU-EV31 probe (E-0341 EV11): EV10 residual (i)-(vii) static closure")
emit("target Game.dll sha256 = " + img.sha256)
emit("=" * 78)

# ---------------------------------------------------------------- S1: 0x1b0 lifecycle
emit("")
emit("-- S1  [client+0x1b0] lifecycle (setter/clear/gates) --")

check("S1.write1.gate", rb(0x6f85ab5e, 7) == bytes.fromhex("83beb001000000")
      and rb(0x6f85ab67, 2) == bytes.fromhex("8bcb"),
      "cmp [esi+0x1b0],0 @0x6f85ab5e + mov ecx,ebx @0x6f85ab67")
check("S1.write1.station", rb(0x6f85ab69, 10) == bytes.fromhex("c786b001000001000000"),
      "mov dword [esi+0x1b0],1 @0x6f85ab69 (FUN_6f85a9b0 watchdog)")
t = e8_call_bytes(0x6f85ab73)
check("S1.write1.raise29", rb(0x6f85ab73, 1) == b"\xe8" and t == 0x6f8510d0,
      "call 0x6f8510d0 (kind 0x29 wrapper) @0x6f85ab73 -> %s" % (hex(t) if t else "?"))

check("S1.gate4000.a", rb(0x6f85ab34, 6) == bytes.fromhex("2b86ac010000")
      and rb(0x6f85ab3a, 5) == bytes.fromhex("3da00f0000"),
      "sub eax,[esi+0x1ac]; cmp eax,0xfa0 @0x6f85ab34/0x6f85ab3a (4000ms)")
check("S1.gate4000.b", rb(0x6f85ab51, 6) == bytes.fromhex("2b86ac010000")
      and rb(0x6f85ab57, 5) == bytes.fromhex("3da00f0000"),
      "second 4000ms check @0x6f85ab51/0x6f85ab57 (post-lock)")
check("S1.gate60000", rb(0x6f85ab7a, 5) == bytes.fromhex("3d60ea0000"),
      "cmp eax,0xea60 @0x6f85ab7a (60000ms else-branch teardown gate)")
check("S1.gate.state7.a", rb(0x6f85ab08, 7) == bytes.fromhex("83be3001000007"),
      "cmp [esi+0x130],7 @0x6f85ab08 (state==7 pre-gate)")
check("S1.gate.guid", rb(0x6f85ab15, 6) == bytes.fromhex("8b8e48010000")
      and rb(0x6f85ab23, 6) == bytes.fromhex("81c190000000")
      and e8_call_bytes(0x6f85ab29) == 0x6f840450,
      "mov ecx,[esi+0x148]; add ecx,0x90; call 0x6f840450 @0x6f85ab15..0x6f85ab29 (GUID gate on node+0x90)")
check("S1.load58", rb(0x6f85ab41, 3) == bytes.fromhex("8b5e58"),
      "mov ebx,[esi+0x58] @0x6f85ab41 ([client+0x58] load, E10-05 EMA node+0x58 join)")

check("S1.pump.gates", rb(0x6f85aba5, 7) == bytes.fromhex("83be3001000007")
      and rb(0x6f85abae, 7) == bytes.fromhex("83beb001000000")
      and rb(0x6f85abb7, 7) == bytes.fromhex("83be1002000000"),
      "state==7 / [+0x1b0]==0 / [+0x210]!=0 triple gate @0x6f85aba5/0x6f85abae/0x6f85abb7")
check("S1.pump.arm", rb(0x6f85abc0, 6) == bytes.fromhex("8d8e84010000")
      and e8_call_bytes(0x6f85abcd) == 0x6f85c2d0
      and rb(0x6f85abd2, 6) == bytes.fromhex("8d8e84010000"),
      "lock [esi+0x184] -> call 0x6f85c2d0 -> unlock @0x6f85abc0..0x6f85abd8")
t1 = e8_call_bytes(0x6f85abc6)
t2 = e8_call_bytes(0x6f85abd8)
check("S1.pump.lockpair", t1 == 0x6f1577e0 and t2 == 0x6f158440,
      "lock/unlock primitives @0x6f85abc6/0x6f85abd8 -> %s/%s" % (hex(t1), hex(t2)))

check("S1.b740.clear", rb(0x6f85b7af, 7) == bytes.fromhex("83beb001000000")
      and rb(0x6f85b7ba, 10) == bytes.fromhex("c786b001000000000000"),
      "cmp [esi+0x1b0],0; mov [esi+0x1b0],0 @0x6f85b7af/0x6f85b7ba (FUN_6f85b740 teardown body)")
t = e8_call_bytes(0x6f85b7c4)
check("S1.b740.raise2a", rb(0x6f85b7c4, 1) == b"\xe8" and t == 0x6f850a10,
      "call 0x6f850a10 (kind 0x2a wrapper) @0x6f85b7c4 -> %s" % (hex(t) if t else "?"))

check("S1.8628a0.gate", rb(0x6f862c4b, 7) == bytes.fromhex("83bfb001000000"),
      "cmp [edi+0x1b0],0 @0x6f862c4b (FUN_6f8628a0)")
check("S1.8628a0.clear", rb(0x6f862c66, 10) == bytes.fromhex("c787b001000000000000"),
      "mov dword [edi+0x1b0],0 @0x6f862c66")
t = e8_call_bytes(0x6f862c70)
check("S1.8628a0.raise2a", rb(0x6f862c70, 1) == b"\xe8" and t == 0x6f850a10,
      "call 0x6f850a10 @0x6f862c70 (E10-06 station join) -> %s" % (hex(t) if t else "?"))
check("S1.8628a0.pumpbase", rb(0x6f862c58, 6) == bytes.fromhex("8987ac010000"),
      "mov [edi+0x1ac],eax @0x6f862c58 ([client+0x1ac] pump-baseline reset from [-0x418] GetTickCount slot)")
t = e8_call_bytes(0x6f862c46)
check("S1.8628a0.journal", rb(0x6f862c46, 1) == b"\xe8" and t == 0x6f85dba0,
      "call 0x6f85dba0 journal @0x6f862c46 (E10-07 0x2f journal join) -> %s" % (hex(t) if t else "?"))

check("S1.6f86c6e0.clear", rb(0x6f86c78e, 10) == bytes.fromhex("c787b001000000000000"),
      "mov dword [edi+0x1b0],0 @0x6f86c78e (third clear site, FUN_6f86c6e0 Router-side)")
st = e8_stations(0x6f86c6e0)
check("S1.6f86c6e0.callers", sorted(st) == [0x6f871cb0, 0x6f874e70],
      "E8 callers of FUN_6f86c6e0: %s (Router domain, no 0x2a raise)" % [hex(x) for x in st])

check("S1.router.falsepos", rb(0x6f870125, 6) == bytes.fromhex("8b93b0010000"),
      "mov edx,[ebx+0x1b0] @0x6f870125 = Router-object own list field (different object, excluded)")

# census: writers in client band
band_lo, band_hi = 0x6f83f000, 0x6f880000
base, tn, tva = img.traw, img.tn, img.tva
writers = []
readers = []
for i in range(img.va2off(band_lo), img.va2off(band_hi) - 4):
    if img.data[i:i + 4] == b"\xb0\x01\x00\x00":
        m = img.data[i - 1]
        if (m & 0xC0) != 0x80 or (m & 0x07) == 4:
            continue
        opb = img.data[i - 2]
        hva = band_lo + (i - img.va2off(band_lo)) - 1
        if opb == 0xC7:
            writers.append(hva)
        elif opb in (0x89, 0x88):
            writers.append(hva)
        elif opb in (0x83, 0x8B, 0x39, 0x3B):
            readers.append(hva)
check("S1.census.writers", sorted(writers) == sorted([0x6f85ab6a, 0x6f85b7bb, 0x6f862c67, 0x6f86c78f]),
      "writer census [0x6f83f000,0x6f880000) (ModRM-byte addr): %s" % [hex(x) for x in sorted(writers)])
check("S1.census.readers", sorted(readers) == sorted([0x6f85ab5f, 0x6f85abaf, 0x6f85b7b0, 0x6f862c4c, 0x6f870126]),
      "reader census (client 4 + Router different-object): %s" % [hex(x) for x in sorted(readers)])

# ---------------------------------------------------------------- S2: kind 0x12/0x14/0x21 channel census
emit("")
emit("-- S2  kind 0x12/0x14/0x21 wrapper static channels --")

for tgt, nm in [(0x6f850b20, "0x12"), (0x6f850550, "0x14"), (0x6f850a90, "0x21")]:
    st = e8_stations(tgt)
    check("S2.e8.%s" % nm, st == [], "E8/E9 stations to wrapper 0x%x: %d" % (tgt, len(st)))

h12 = imm32_hits(0x6f850b20)
h14 = imm32_hits(0x6f850550)
h21 = imm32_hits(0x6f850a90)
h29 = imm32_hits(0x6f8510d0)
t12_vas = sorted(v for (nm, v) in h12 if nm == ".rdata" and v)
t14_vas = sorted(v for (nm, v) in h14 if nm == ".rdata" and v)
check("S2.imm32.0x12", len(h12) == 4 and t12_vas == [0x6fa6751c, 0x6fa67618, 0x6fa676ec, 0x6fa677f8],
      "imm32 0x6f850b20: 4 .rdata hits %s" % [hex(v) for v in t12_vas])
check("S2.imm32.0x14", len(h14) == 4 and t14_vas == [v + 4 for v in t12_vas],
      "imm32 0x6f850550: 4 .rdata hits adjacent (+4) %s" % [hex(v) for v in t14_vas])
check("S2.imm32.0x21", h21 == [], "imm32 0x6f850a90: 0 hits (triple-negative closure)")
check("S2.imm32.0x29", h29 == [], "imm32 0x6f8510d0: 0 hits (E8 1 station = watchdog only)")

for va, nm in [(0x6fa6752c, "T1"), (0x6fa67628, "T2"), (0x6fa676f8, "T3"), (0x6fa67804, "T4")]:
    s = rb(va, 24).split(b"\0")[0]
    check("S2.table.%s" % nm, s.startswith(b"NetProvider"), "@0x%08x: %r" % (va, s))
expect_names = [b"NetProviderLOOP.cpp", b"NetProviderBNET.cpp", b"NetProviderLTCP.cpp", b"NetProvider.cpp"]
for va, nm, en in [(0x6fa6752c, "T1", expect_names[0]), (0x6fa67628, "T2", expect_names[1]),
                   (0x6fa676f8, "T3", expect_names[2]), (0x6fa67804, "T4", expect_names[3])]:
    check("S2.table.name.%s" % nm, rb(va, len(en)) == en, "@0x%08x == %r" % (va, en))
for v in t12_vas:
    d = struct.unpack_from("<I", img.data, img.va2off(v + 4))[0]
    check("S2.pair.adj.%08x" % v, d == 0x6f850550, "dword @0x%08x == 0x6f850550 (adjacent pair)" % (v + 4))

# ---------------------------------------------------------------- S3: dc30 host identity + manager globals
emit("")
emit("-- S3  FUN_6f85dc30 host = global manager 0x6fbf1438 (EV3 join) --")

st = e8_stations(0x6f85dc30)
check("S3.dc30.callers", sorted(st) == sorted([0x6f85a30b, 0x6f85ac15, 0x6f862699, 0x6f8637af]),
      "E8 stations: %s (E10-02 census join)" % [hex(x) for x in sorted(st)])
for site in st:
    win = rb(site - 16, 16)
    check("S3.ecx.%08x" % site, win.find(bytes.fromhex("b93814bf6f")) >= 0,
          "mov ecx,0x6fbf1438 in [0x%08x,0x%08x)" % (site - 16, site))
check("S3.manager.chain", 0x6fbf1438 + 0x34 == 0x6fbf146c,
      "manager+0x34 == 0x6fbf146c == DAT_6fbf146c head (EV3 L27 join: table object 0x6fbf1438)")
check("S3.lock.station.cb1", rb(0x6f85a303, 3) == bytes.fromhex("ff7140"),
      "push [ecx+0x40] @0x6f85a303 (cb1 host arg1 = session id)")
check("S3.lock.station.cb2", rb(0x6f8637a7, 3) == bytes.fromhex("ff7140"),
      "push [ecx+0x40] @0x6f8637a7 (cb2 host)")
check("S3.lock.station.chat", rb(0x6f862691, 3) == bytes.fromhex("ff7340"),
      "push [ebx+0x40] @0x6f862691 (chat parse host)")
check("S3.wd.args", rb(0x6f85abf9, 2) == bytes.fromhex("6a00") and rb(0x6f85ac05, 2) == bytes.fromhex("6a01")
      and rb(0x6f85ac09, 3) == bytes.fromhex("8d459c") and rb(0x6f85ac14, 1) == b"\x53",
      "watchdog args: push 0; push 1; lea eax,[ebp-0x64]; push ebx @0x6f85abf9..0x6f85ac14")
check("S3.lock0x1458.a", rb(0x6f860499, 5) == bytes.fromhex("b95814bf6f")
      and e8_call_bytes(0x6f86049e) == 0x6f157840,
      "mov ecx,0x6fbf1458; call lock @0x6f860499/0x6f86049e (FUN_6f860450; EV3 slot13 mutex join)")
check("S3.lock0x1458.b", rb(0x6f861479, 5) == bytes.fromhex("b95814bf6f")
      and e8_call_bytes(0x6f86147e) == 0x6f157840
      and rb(0x6f8614fe, 5) == bytes.fromhex("b95814bf6f")
      and e8_call_bytes(0x6f861503) == 0x6f158460,
      "lock/unlock 0x6fbf1458 pair @0x6f861479/0x6f8614fe (FUN_6f861460)")

# ---------------------------------------------------------------- S4: FUN_6f84f7a0 return code table
emit("")
emit("-- S4  FUN_6f84f7a0 fall-to-disk body: return code table {1, 0x2C, 0x35} --")

check("S4.code.open", rb(0x6f84f8c8, 5) == bytes.fromhex("be2c000000"),
      "mov esi,0x2c @0x6f84f8c8 (CreateFile fail code 0x2C=44)")
check("S4.code.ok", rb(0x6f84f903, 5) == bytes.fromhex("be01000000"),
      "mov esi,1 @0x6f84f903 (success code)")
check("S4.code.short", rb(0x6f84f922, 5) == bytes.fromhex("be35000000"),
      "mov esi,0x35 @0x6f84f922 (write fail/short-write code 0x35=53)")
check("S4.delete.branch", rb(0x6f84f92e, 3) == bytes.fromhex("83fe35")
      and e8_call_bytes(0x6f84f939) == 0x6f156530,
      "cmp esi,0x35 -> call 0x6f156530 delete @0x6f84f92e/0x6f84f939")
check("S4.ret", rb(0x6f84f941, 2) == bytes.fromhex("8bc6") and rb(0x6f84f950, 3) == bytes.fromhex("c21400"),
      "mov eax,esi @0x6f84f941 + ret 0x14 @0x6f84f950 (5 stack args + ECX this)")
check("S4.createfile", rb(0x6f84f8a3, 5) == bytes.fromhex("683f3f3f3f")
      and rb(0x6f84f8a8, 5) == bytes.fromhex("6800000008")
      and rb(0x6f84f8ad, 2) == bytes.fromhex("6a02")
      and rb(0x6f84f8b1, 5) == bytes.fromhex("ba00000040")
      and e8_call_bytes(0x6f84f8bc) == 0x6f1564f0,
      "push '????'; push 0x8000000; push 2 (CREATE_ALWAYS); push 0; mov edx,0x40000000 (GENERIC_WRITE); call @0x6f84f8a3..0x6f84f8bc")
check("S4.path.src", rb(0x6f84f7c2, 2) == bytes.fromhex("8bd9")
      and rb(0x6f84f7ef, 6) == bytes.fromhex("8dbbc2020000")
      and rb(0x6f84f80e, 6) == bytes.fromhex("8d93e2040000"),
      "mov ebx,ecx (this); lea edi,[ebx+0x2c2] (lock); lea edx,[ebx+0x4e2] (root path field) @0x6f84f7c2/0x6f84f7ef/0x6f84f80e")
check("S4.write", rb(0x6f84f8cf, 3) == bytes.fromhex("8b7510")
      and rb(0x6f84f8d8, 6) == bytes.fromhex("8b95e8feffff")
      and e8_call_bytes(0x6f84f8ec) == 0x6f156f00,
      "WriteFile(handle, param_2=[-0x118], param_3=[ebp+0x10], &written) @0x6f84f8cf..0x6f84f8ec")
check("S4.caller.census", e8_stations(0x6f84f7a0) == [0x6f85e986],
      "E8 census == 1 station @0x6f85e986 (E10-03 esi-source join)")

# ---------------------------------------------------------------- S5: FUN_6f85cde0 registration segment (ii)
emit("")
emit("-- S5  FUN_6f85cde0 (CNetClient vt slot12, EV2 L27 join) pump registration segment --")

check("S5.threechan.host", rb(0x6f85c438, 5) == bytes.fromhex("bae04b866f"),
      "mov edx,0x6f864be0 @0x6f85c438 (three-channel host; T13 (f) pin join)")
t = e8_call_bytes(0x6f85c440)
check("S5.pump.prim", rb(0x6f85c440, 1) == b"\xe8" and t == 0x6f164620,
      "call 0x6f164620 pump primitive @0x6f85c440 -> %s" % (hex(t) if t else "?"))
check("S5.dispatcher.write", rb(0x6f85c445, 3) == bytes.fromhex("8b4508")
      and rb(0x6f85c44a, 6) == bytes.fromhex("c700d016866f"),
      "mov eax,[ebp+8]; mov dword [eax],0x6f8616d0 @0x6f85c445/0x6f85c44a (dispatcher fn-ptr write into param_1)")
check("S5.pre.station", rb(0x6f85c436, 2) == bytes.fromhex("8b0b")
      and rb(0x6f85c42b, 3) == bytes.fromhex("8b510c")
      and e8_call_bytes(0x6f85c431) == 0x6f164670,
      "mov ecx,[ebx]; mov edx,[ecx+0xc]; call 0x6f164670 @0x6f85c436/0x6f85c42b/0x6f85c431")
p = rb(0x6f85d070, 0x20).find(bytes.fromhex("684036866f"))
check("S5.push.cb2", p >= 0,
      "push 0x6f863640 raw in [0x6f85d070,0x6f85d090) @0x%08x (cb2 host; E10-01 imm32 census join)"
      % (0x6f85d070 + p if p >= 0 else 0))
check("S5.vt38.call", rb(0x6f85d07e, 4) == bytes.fromhex("57ff5238"),
      "push edi; call dword ptr [edx+0x38] @0x6f85d07e/0x6f85d07f (vt+0x38 pump-arm virtual dispatch anchor)")
st = e8_stations(0x6f8616d0)
check("S5.disp.e8.zero", st == [], "E8/E9 stations to FUN_6f8616d0: %d (fn-pointer-only registration)" % len(st))
h = imm32_hits(0x6f8616d0)
tva_hits = [v for (nm, v) in h if nm == ".text" and v]
check("S5.disp.imm32", 0x6f85c44c in [v for (nm, v) in h if nm == ".text"],
      "imm32 0x6f8616d0 .text hits include 0x6f85c44c (S5 dispatcher write site); all=%s"
      % [hex(v) for (nm, v) in h if nm == ".text"])

# ---------------------------------------------------------------- S6: FUN_6f8628a0 stream facts (iv)
emit("")
emit("-- S6  FUN_6f8628a0 frame-stream: layout [u16 A][u16 B=crc][payload] --")

check("S6.vtable", rb(0x6f862904, 10) == bytes.fromhex("c785ccfbffff1c21956f"),
      "mov [ebp-0x434],0x6f95211c @0x6f862904 (same stream vtable as cb1 parser E10-04 join)")
check("S6.cursor.zero", rb(0x6f862914, 10) == bytes.fromhex("c785d4fbffff00000000"),
      "mov [ebp-0x42c],0 @0x6f862914 (stream cursor init 0)")
check("S6.lenm2", rb(0x6f8628dd, 3) == bytes.fromhex("8d77fe")
      and rb(0x6f8628ec, 6) == bytes.fromhex("89b5c8fbffff"),
      "lea esi,[edi-2] @0x6f8628dd + mov [ebp-0x438],esi @0x6f8628ec (crc payload len = len-2)")
check("S6.cap.gate", rb(0x6f8628f2, 6) == bytes.fromhex("81feae050000")
      and rb(0x6f8628fa, 5) == bytes.fromhex("b801000000"),
      "cmp esi,0x5ae @0x6f8628f2 (len-2 <= 1454 cap) + fail return 1 @0x6f8628fa")
check("S6.params", rb(0x6f8628ce, 3) == bytes.fromhex("8b7d10")
      and rb(0x6f8628d1, 3) == bytes.fromhex("8b5d08")
      and rb(0x6f8628d4, 3) == bytes.fromhex("8b450c")
      and rb(0x6f8628d7, 6) == bytes.fromhex("899dc0fbffff"),
      "edi=param_3(len)/ebx=param_1/eax=param_2(data) @0x6f8628ce..0x6f8628d7")

# ---------------------------------------------------------------- S7: ten bodies + callee arms key stations
emit("")
emit("-- S7  body-level key stations (ev31-a/ev31-b + in-library joins) --")

# FUN_6f861460 disconnect arm
check("S7.61460.id", rb(0x6f86146b, 3) == bytes.fromhex("8b7b40"),
      "mov edi,[ebx+0x40] @0x6f86146b (session id)")
check("S7.61460.codegate", rb(0x6f8614a1, 3) == bytes.fromhex("39433c"),
      "cmp [ebx+0x3c],eax @0x6f8614a1 (event-code gate [this+0x3c]==EDX)")
check("S7.61460.flag", rb(0x6f8614a6, 2) == bytes.fromhex("6a00")
      and rb(0x6f8614a8, 2) == bytes.fromhex("33d2")
      and e8_call_bytes(0x6f8614ac) == 0x6f85c360,
      "push 0; xor edx,edx; mov ecx,esi; call 0x6f85c360 @0x6f8614a6..0x6f8614ac (0x100000-flag station arg 0)")
check("S7.61460.trigate", rb(0x6f8614b1, 7) == bytes.fromhex("83be3001000007")
      and rb(0x6f8614ba, 7) == bytes.fromhex("83be4c02000000")
      and rb(0x6f8614c3, 7) == bytes.fromhex("83be4401000000"),
      "state<7 / [+0x24c]!=0 / [+0x144]==0 gates @0x6f8614b1/0x6f8614ba/0x6f8614c3")
check("S7.61460.teardown", rb(0x6f8614f2, 3) == bytes.fromhex("8b5508")
      and e8_call_bytes(0x6f8614f7) == 0x6f85b740,
      "mov edx,[ebp+8]; call 0x6f85b740 @0x6f8614f2/0x6f8614f7 (teardown arm)")
check("S7.61460.else", rb(0x6f8614d3, 3) == bytes.fromhex("8b5658")
      and e8_call_bytes(0x6f8614d8) == 0x6f864ae0
      and rb(0x6f8614e4, 5) == bytes.fromhex("bab80b0000")
      and e8_call_bytes(0x6f8614eb) == 0x6f864980,
      "lag arm: edx=[esi+0x58]->0x6f864ae0; mov edx,0xbb8 (3000ms)->0x6f864980 @0x6f8614d3..0x6f8614eb")
check("S7.61460.lagwalk", e8_call_bytes(0x6f8614ce) == 0x6f8638e0,
      "call 0x6f8638e0 lag walk @0x6f8614ce")

# FUN_6f8616d0 third-channel dispatcher
check("S7.616d0.dispatch", rb(0x6f8616d6, 3) == bytes.fromhex("0fb6c0")
      and rb(0x6f8616d9, 1) == b"\x48"
      and rb(0x6f8616dc, 3) == bytes.fromhex("83e81a"),
      "movzx eax,al; dec eax (byte==1); sub eax,0x1a (byte==0x1b) @0x6f8616d6..0x6f8616dc")
check("S7.616d0.default", rb(0x6f8616e1, 5) == bytes.fromhex("b802000000")
      and rb(0x6f8616e7, 3) == bytes.fromhex("c21400"),
      "mov eax,2 @0x6f8616e1 + ret 0x14 @0x6f8616e7")
check("S7.616d0.arms", e8_call_bytes(0x6f8616f5) == 0x6f860810
      and e8_call_bytes(0x6f861709) == 0x6f8617b0
      and rb(0x6f8616f3, 2) == bytes.fromhex("ff30"),
      "push [eax] deref arg; call 0x6f860810/0x6f8617b0 @0x6f8616f5/0x6f861709")
check("S7.60810.stub", rb(0x6f860810, 2) == bytes.fromhex("33c0")
      and rb(0x6f860812, 3) == bytes.fromhex("c20c00"),
      "xor eax,eax; ret 0xc @0x6f860810 (constant-0 stub)")
check("S7.617b0.gate", e8_call_bytes(0x6f8617c1) == 0x6f852c50
      and rb(0x6f8617ca, 5) == bytes.fromhex("b801000000")
      and e8_call_bytes(0x6f8617e1) == 0x6f856d30
      and rb(0x6f8617e6, 5) == bytes.fromhex("b802000000"),
      "gate 0x6f852c50 -> fail ret 1; call 0x6f856d30 (EV8 0x01 H->C 0x46 relay join) -> ret 2 @0x6f8617b0 body")

# 8628a0 caller census + input-arm thunks
st = e8_stations(0x6f8628a0)
check("S7.8628a0.callers", sorted(st) == sorted([0x6f8615c6, 0x6f861810, 0x6f861830]),
      "E8 stations: %s" % [hex(x) for x in sorted(st)])
check("S7.thunk.0x0c", rb(0x6f861803, 2) == bytes.fromhex("6a0c")
      and rb(0x6f861805, 2) == bytes.fromhex("6a00"),
      "thunk FUN_6f861800: push 0xc (wire op 0x0C) @0x6f861803 -> call 0x6f8628a0 @0x6f861810")
check("S7.thunk.0x48", rb(0x6f861823, 2) == bytes.fromhex("6a48"),
      "thunk FUN_6f861820: push 0x48 (wire op 0x48) @0x6f861823 -> call 0x6f8628a0 @0x6f861830")

# FUN_6f874630 router session virtual dispatch
check("S7.74630.walk", rb(0x6f874652, 3) == bytes.fromhex("83c604")
      and rb(0x6f87465c, 3) == bytes.fromhex("8d4620")
      and rb(0x6f87466b, 3) == bytes.fromhex("8b7634"),
      "add esi,4 (this+4); lea eax,[esi+0x20] (lock this+0x24); mov esi,[esi+0x34]=[this+0x38] @0x6f874652..0x6f87466b")
check("S7.74630.gate", rb(0x6f874693, 3) == bytes.fromhex("397e10"),
      "cmp [esi+0x10],edi(0) @0x6f874693 ([node+0x10]==0 gate)")
check("S7.74630.unlink", e8_call_bytes(0x6f87469c) == 0x6f875910,
      "call 0x6f875910 @0x6f87469c (node unlink)")
check("S7.74630.vcall", rb(0x6f8746bc, 2) == bytes.fromhex("ff12"),
      "call dword ptr [edx] @0x6f8746bc (vtable slot0 virtual dispatch with node)")
check("S7.74630.ret1", rb(0x6f8746a1, 5) == bytes.fromhex("bf01000000"),
      "mov edi,1 @0x6f8746a1 (hit return path)")
st = e8_stations(0x6f874630)
check("S7.74630.callers", len(st) == 4, "E8 stations: %d (Router host arms)" % len(st))

# FUN_6f870bd0 router id alloc + insert
check("S7.870bd0.epoch", rb(0x6f870bf0, 3) == bytes.fromhex("ff4618")
      and rb(0x6f870bf8, 7) == bytes.fromhex("c7461c01000000"),
      "inc [esi+0x18] @0x6f870bf0 + mov [esi+0x1c],1 on wrap @0x6f870bf8 (epoch counter)")
check("S7.870bd0.census", rb(0x6f870c11, 3) == bytes.fromhex("8b4634")
      and rb(0x6f870c20, 3) == bytes.fromhex("39780c")
      and rb(0x6f870c07, 3) == bytes.fromhex("8d4e20"),
      "mov eax,[esi+0x34] id-census chain @0x6f870c11; cmp [eax+0xc],edi @0x6f870c20; lock [esi+0x20] @0x6f870c07")
check("S7.870bd0.assign", rb(0x6f870c49, 3) == bytes.fromhex("897b0c"),
      "mov [ebx+0xc],edi @0x6f870c49 (assign allocated id)")
check("S7.870bd0.insert", rb(0x6f870c84, 3) == bytes.fromhex("8b5630")
      and rb(0x6f870c9a, 3) == bytes.fromhex("895e30"),
      "mov edx,[esi+0x30] head @0x6f870c84 + mov [esi+0x30],ebx @0x6f870c9a (head insert)")
st = e8_stations(0x6f870bd0)
check("S7.870bd0.callers", len(st) == 2, "E8 stations: %d" % len(st))

# FUN_6f867540 + FUN_6f8673b0 HandoffReady_PLAYER slot
check("S7.867540.free", rb(0x6f86755d, 5) == bytes.fromhex("687473bb6f")
      and e8_call_bytes(0x6f867563) == 0x6f1205ce,
      "push 0x6fbb7374 (RTTI .?AUHandoffReady_PLAYER@Net@@); call 0x6f1205ce (Ordinal_403 typed-free) @0x6f86755d/0x6f867563")
check("S7.867540.grow", e8_call_bytes(0x6f867583) == 0x6f8673b0
      and rb(0x6f867588, 3) == bytes.fromhex("897e04"),
      "call 0x6f8673b0 grow @0x6f867583 + mov [esi+4],edi @0x6f867588")
check("S7.8673b0.stride", rb(0x6f8673c1, 3) == bytes.fromhex("c1e604")
      and rb(0x6f8673cc, 2) == bytes.fromhex("03f0")
      and e8_call_bytes(0x6f8673d2) == 0x6f12062e,
      "shl esi,4; add esi,eax (param*17=0x11B/entry) @0x6f8673c1/0x6f8673cc; call Ordinal_405 thunk 0x6f12062e @0x6f8673d2")

# FUN_6f86a690 H->C 0x15 broadcast frame
check("S7.86a690.f7", rb(0x6f86a726, 5) == bytes.fromhex("68f7000000"),
      "push 0xf7 @0x6f86a726 (imm32 form)")
check("S7.86a690.15", rb(0x6f86a73d, 2) == bytes.fromhex("6a15"),
      "push 0x15 @0x6f86a73d (wire op 0x15)")
check("S7.86a690.calls", e8_call_bytes(0x6f86a738) == 0x6f04dfa0
      and e8_call_bytes(0x6f86a745) == 0x6f04dfa0
      and e8_call_bytes(0x6f86a758) == 0x6f04e050
      and e8_call_bytes(0x6f86a765) == 0x6f866f00
      and e8_call_bytes(0x6f86a7a5) == 0x6f1648e0,
      "calls 0x6f04dfa0 x2 / 0x6f04e050(u32 0) / 0x6f866f00 / send 0x6f1648e0 @0x6f86a738..0x6f86a7a5")
st = e8_stations(0x6f86a690)
check("S7.86a690.callers", len(st) == 2, "E8 stations: %d" % len(st))

# FUN_6f85c2d0 batch pump + FUN_6f863da0 turn-frame arm
check("S7.85c2d0.gates", rb(0x6f85c2d7, 6) == bytes.fromhex("8b8648010000")
      and rb(0x6f85c2dd, 4) == bytes.fromhex("83783c00")
      and rb(0x6f85c2e3, 7) == bytes.fromhex("83be1002000000"),
      "mov eax,[esi+0x148]; cmp [eax+0x3c],0; cmp [esi+0x210],0 @0x6f85c2d7..0x6f85c2e3")
check("S7.85c2d0.delay", rb(0x6f85c2f6, 5) == bytes.fromhex("b85917b7d1")
      and rb(0x6f85c2fb, 7) == bytes.fromhex("694f0ce8030000")
      and rb(0x6f85c310, 5) == bytes.fromhex("bac8000000")
      and rb(0x6f85c315, 3) == bytes.fromhex("c1e80a"),
      "delay = max(0xc8, ([node+0xc]*0x3e8 * 0xd1b71759)>>42..>>10) @0x6f85c2f6..0x6f85c315")
check("S7.85c2d0.calls", e8_call_bytes(0x6f85c326) == 0x6f845120
      and e8_call_bytes(0x6f85c333) == 0x6f863da0,
      "call 0x6f845120 deadline @0x6f85c326 + call 0x6f863da0 per-node @0x6f85c333")
check("S7.85c2d0.clear", rb(0x6f85c34e, 10) == bytes.fromhex("c7861002000000000000"),
      "mov [esi+0x210],0 @0x6f85c34e (journal exhausted)")
st = e8_stations(0x6f85c2d0)
check("S7.85c2d0.callers", len(st) == 4, "E8 stations: %d (e0325 fact07 census join)" % len(st))
check("S7.863da0.frame", rb(0x6f863e38, 5) == bytes.fromhex("68f7000000")
      and rb(0x6f863e4c, 2) == bytes.fromhex("6a26")
      and e8_call_bytes(0x6f863e65) == 0x6f867170
      and e8_call_bytes(0x6f863ed1) == 0x6f1648e0,
      "push 0xf7 @0x6f863e38 + push 0x26 @0x6f863e4c (wire op 0x26) + tick-u32 writer 0x6f867170 + send 0x6f1648e0")

# FUN_6f862ec0 ClientTurnsSync unlink + recycler release (E10-06 mislabel candidate)
check("S7.862ec0.release", rb(0x6f862efb, 2) == bytes.fromhex("6afe")
      and rb(0x6f862efd, 5) == bytes.fromhex("68d872bb6f")
      and rb(0x6f862f02, 2) == bytes.fromhex("6a74")
      and e8_call_bytes(0x6f862f07) == 0x6f78a5c0,
      "push -2; push 0x6fbb72d8 (RTTI .?AUClientTurnsSync@Net@@); push 0x74; call 0x6f78a5c0 recycler release @0x6f862efb..0x6f862f07")
check("S7.862ec0.unlink", rb(0x6f862eca, 2) == bytes.fromhex("8b3a")
      and rb(0x6f862eee, 6) == bytes.fromhex("c70200000000"),
      "unlink head @0x6f862eca + zero node @0x6f862eee")
check("S7.rtti.strings", rb(0x6fbb7374, 30).startswith(b".?AUHANDOFFREADY_PLAYER@Net@@")
      and rb(0x6fbb72d8, 26).startswith(b".?AUClientTurnsSync@Net@@"),
      "RTTI strings @0x6fbb7374/@0x6fbb72d8 (PE direct read; e0002 join)")

# FUN_6f860450 cb2 op 0x16 handler (vi)
check("S7.860450.parser", rb(0x6f860460, 3) == bytes.fromhex("8b4d0c")
      and rb(0x6f860466, 3) == bytes.fromhex("8b5510")
      and rb(0x6f86046a, 3) == bytes.fromhex("8b7508")
      and e8_call_bytes(0x6f86046e) == 0x6f8536a0,
      "mov ecx,[ebp+0xc] (stream) / mov edx,[ebp+0x10] (len) / mov esi,[ebp+8] (rec); call parser @0x6f860460..0x6f86046e")
check("S7.860450.fail", rb(0x6f860477, 5) == bytes.fromhex("b801000000")
      and rb(0x6f86048a, 3) == bytes.fromhex("c20c00"),
      "mov eax,1 fail @0x6f860477 + ret 0xc @0x6f86048a")
check("S7.860450.state9", rb(0x6f86048d, 3) == bytes.fromhex("8b7640")
      and rb(0x6f8604be, 7) == bytes.fromhex("83b93001000009"),
      "mov esi,[esi+0x40] @0x6f86048d + cmp [ecx+0x130],9 @0x6f8604be (state 9 gate)")
check("S7.860450.fill", rb(0x6f8604c7, 6) == bytes.fromhex("8b8974020000")
      and rb(0x6f8604cd, 3) == bytes.fromhex("8d55e0")
      and e8_call_bytes(0x6f8604d0) == 0x6f862490,
      "mov ecx,[ecx+0x274] (HandoffReady entry) + lea edx,[ebp-0x20] (25B parse struct) + call 0x6f862490 @0x6f8604c7..0x6f8604d0 (EV8 0x16 semantic join)")
check("S7.860450.result", rb(0x6f8604d7, 5) == bytes.fromhex("ba02000000")
      and rb(0x6f8604dc, 3) == bytes.fromhex("0f45fa"),
      "mov edx,2 + cmovne edi,edx @0x6f8604d7/0x6f8604dc (success return 2)")
st = e8_stations(0x6f860450)
check("S7.860450.callers", len(st) == 1, "E8 stations: %d (cb2 dispatcher arm)" % len(st))

# ---------------------------------------------------------------- S8: in-library raw joins
emit("")
emit("-- S8  in-library raw joins (body-level, zero re-fetch) --")

a = raw_sc("ev31a")
b = raw_sc("ev31b")
ok = 0
for p in ["0x6f860450", "0x6f861460", "0x6f8616d0", "0x6f874630", "0x6f870bd0",
          "0x6f867540", "0x6f86a690", "0x6f85c2d0", "0x6f862ec0", "0x6f84f7a0"]:
    if body_of(a, p):
        ok += 1
check("S8.ev31a.bodies", ok == 10, "ev31-a batch bodies resolved: 10/10")
ok = 0
for p in ["0x6f8617b0", "0x6f860810", "0x6f840450", "0x6f863da0", "0x6f8638e0",
          "0x6f875910", "0x6f8673b0", "0x6f866f00"]:
    if body_of(b, p):
        ok += 1
check("S8.ev31b.bodies", ok == 8, "ev31-b callee bodies resolved: 8/8")
check("S8.ev26b.join", body_of(raw_sc("ev26b"), "0x6f8711e0") is not None
      and body_of(raw_sc("ev26b"), "0x6f871f70") is not None,
      "6f8711e0/6f871f70 bodies in ev26-b raw (in-library closure, zero re-fetch)")
check("S8.ev22e.join", body_of(raw_sc("ev22e"), "0x6f85cde0") is not None,
      "6f85cde0 body in ev22e raw (in-library closure)")

gd = body_of(raw_sc("ev31b"), "0x6f840450")
check("S8.6f840450.guid", gd is not None and "6fa66bc8" in gd,
      "watchdog gate helper FUN_6f840450 = 16B memcmp vs DAT_6fa66bc8 (GUID block, ev31-b body)")

# ---------------------------------------------------------------- summary
emit("")
emit("-- verdict --")
fails = [n for (n, okc, d) in CHECKS if not okc]
emit("checks: %d  pass: %d  fail: %d" % (len(CHECKS), len(CHECKS) - len(fails), len(fails)))
if fails:
    emit("FAILURES: " + ", ".join(fails))
else:
    emit("ALL PASS")

text = "\n".join(EMIT_LINES) + "\n"
digest = hashlib.sha256(text.encode("utf-8")).hexdigest()

if MODE == "--write":
    full = os.path.join(os.getcwd(), SUMMARY_REL)
    os.makedirs(os.path.dirname(full), exist_ok=True)
    with open(full, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("written %s  sha256=%s" % (SUMMARY_REL, digest))
else:
    full = os.path.join(os.getcwd(), SUMMARY_REL)
    if os.path.exists(full):
        old = open(full, encoding="utf-8", newline="").read()
        old_digest = hashlib.sha256(old.encode("utf-8")).hexdigest()
        same = old_digest == digest
        print("check %s  sha256=%s (file %s)" % ("SAME" if same else "DIFF", digest, old_digest[:16]))
        sys.exit(0 if same else 1)
    else:
        print("check: summary file missing (%s)" % SUMMARY_REL)
        sys.exit(2)
