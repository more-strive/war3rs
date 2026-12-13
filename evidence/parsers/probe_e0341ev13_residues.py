# -*- coding: utf-8 -*-
"""MENU-EV33（E-0341 增补 EV13）探针：EV12 新沿留（低优）续取证。

零桥 capstone + PE 直读 + 在档 raw 消费（ev36-a..e 本窗新投）。
运行：python -I evidence/parsers/probe_e0341ev13_residues.py --write|--check
摘要：evidence/summaries/e0341ev13-residues.txt（--write/--check 双跑逐字节同哈希）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev13-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

RAW_DIR = os.path.join("evidence", "raw")
RAW_CALLERS = "out-20261213052312-ev36-d-arms-v6p7.json"
RAW_READERS = "out-20261213052641-ev36-e-readers-dfm5.json"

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


def e8_target(site):
    b = rb(site, 5)
    if b[0] not in (0xE8, 0xE9):
        return None
    return site + 5 + struct.unpack_from("<i", b, 1)[0]


def e8_stations(target):
    base, tn, tva = img.traw, img.tn, img.tva
    out = []
    for i in range(base, base + tn - 5):
        if img.data[i] == 0xE8:
            t = tva + (i - base) + 5 + struct.unpack_from("<i", img.data, i + 1)[0]
            if t == target:
                out.append(img.off2va(i))
    return out


def e9_stations(target):
    base, tn, tva = img.traw, img.tn, img.tva
    out = []
    for i in range(base, base + tn - 5):
        if img.data[i] == 0xE9:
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


def lin(va, n):
    o = img.va2off(va)
    code = img.data[o:o + n]
    out, i = [], 0
    while i < len(code):
        try:
            ins = next(md.disasm(code[i:], va + i))
        except StopIteration:
            i += 1
            continue
        out.append(ins)
        i += ins.size
    return out


def first_call(va, n=0x40):
    for x in lin(va, n):
        if x.mnemonic == "call":
            try:
                return x.address, int(x.op_str, 16)
            except ValueError:
                return x.address, None
    return None, None


def call_sites(va, n):
    out = []
    for x in lin(va, n):
        if x.mnemonic == "call":
            try:
                out.append((x.address, int(x.op_str, 16)))
            except ValueError:
                out.append((x.address, None))
    return out


def call_sites_ret(va, n):
    """calls until first ret (tiny readers bleed into next function otherwise)"""
    out = []
    for x in lin(va, n):
        if x.mnemonic == "call":
            try:
                out.append((x.address, int(x.op_str, 16)))
            except ValueError:
                out.append((x.address, None))
        if x.mnemonic == "ret":
            break
    return out


def load_raw(path):
    return json.load(open(os.path.join(RAW_DIR, path), encoding="utf-8"))


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

check("target.sha256", img.sha256 == GAME_DLL_SHA256, img.sha256[:16] + "…")

emit("=" * 78)
emit("MENU-EV33 probe (E-0341 EV13): EV12 residual (low-pri) static closure")
emit("target Game.dll sha256 = " + img.sha256)
emit("=" * 78)

# ---------------------------------------------------------------- S0: raw subject pins
emit("")
emit("-- S0  raw subject hash pins (5 files) --")
RAWS = [
    "out-20261213052304-ev36-a-h1-pscy.json",
    "out-20261213052308-ev36-b-h2-fngx.json",
    "out-20261213052309-ev36-c-h3-moui.json",
    "out-20261213052312-ev36-d-arms-v6p7.json",
    "out-20261213052641-ev36-e-readers-dfm5.json",
]
for f in RAWS:
    d = load_raw(f)
    r0 = d["results"][0]
    texts = "".join(c.get("text", "") for c in r0["result"].get("content", []) if c.get("type") == "text")
    subj = json.loads(texts).get("subject", {})
    dig = (subj.get("digest") or {}).get("sha256", "?")
    check("S0.subject %s" % f[4:26], dig == GAME_DLL_SHA256, dig[:16] + "…")

# ---------------------------------------------------------------- S1: ModRM 勘误候选两件裁定
emit("")
emit("-- S1  ModRM errata adjudication (lag close 8654f0 body) --")
check("S1.and.bytes", rb(0x6F8654FC, 7) == bytes.fromhex("83a780000000fd"),
      "@0x6f8654fc = 83 a7 80 00 00 00 fd")
_ins_and = lin(0x6F8654FC, 7)[0]
check("S1.and.operand", _ins_and.mnemonic == "and" and "edi" in _ins_and.op_str and "0x80" in _ins_and.op_str,
      "and dword ptr [%s]" % _ins_and.op_str)
check("S1.dec.bytes", rb(0x6F865503, 6) == bytes.fromhex("ff8e3c020000"),
      "@0x6f865503 = ff 8e 3c 02 00 00")
_ins_dec = lin(0x6F865503, 6)[0]
check("S1.dec.operand", _ins_dec.mnemonic == "dec" and "esi" in _ins_dec.op_str and "0x23c" in _ins_dec.op_str,
      "dec dword ptr [%s]" % _ins_dec.op_str)
check("S1.ctx.mov-edi", rb(0x6F8654F8, 2) == b"\x8b\xfa", "mov edi,edx @0x6f8654f8")
check("S1.ctx.mov-esi", rb(0x6F8654FA, 2) == b"\x8b\xf1", "mov esi,ecx @0x6f8654fa")

# ---------------------------------------------------------------- S2: 86be30 三通道零 caller
emit("")
emit("-- S2  FUN_6f86be30 upstream caller: three-channel negative --")
e8b = e8_stations(0x6F86BE30)
e9b = e9_stations(0x6F86BE30)
immb = imm32_hits(0x6F86BE30)
check("S2.census-e8", len(e8b) == 0, "E8 -> %s" % [hex(x) for x in e8b])
check("S2.census-e9", len(e9b) == 0, "E9 -> %s" % [hex(x) for x in e9b])
check("S2.census-imm32", len(immb) == 0, "imm32 -> %s" % [str(h) for h in immb])
d = load_raw(RAW_CALLERS)
rcallers = None
for r in d["results"]:
    if r["call"].get("tool") == "procedure_callers" and r["call"]["args"].get("procedure") == "0x6f86be30":
        texts = "".join(c.get("text", "") for c in r["result"].get("content", []) if c.get("type") == "text")
        rcallers = json.loads(texts).get("normalized_result", {})
rcallers_list = rcallers.get("callers", rcallers) if isinstance(rcallers, dict) else rcallers
check("S2.rea-callers-empty", rcallers_list == [], "REA procedure_callers -> %s" % json.dumps(rcallers_list))
emit("  three channels (REA / E8+E9 / imm32) all empty = true negative (E-0303 vtable-family precedent)")

# ---------------------------------------------------------------- S3: 严格消费门族 12 员同模板
emit("")
emit("-- S3  strict-consume gate family 12 members (4 known + 8 new) masked-0x60 template --")
GATES12 = [
    (0x6F852C50, 0x6F8661E0, "E12-① u32 (op 0x01)"),
    (0x6F853CD0, 0x6F8665B0, "E12-① u8+u32 (op 0x11)"),
    (0x6F853AC0, 0x6F8664E0, "E12-① u8+u32 (85f570/862730/875610)"),
    (0x6F853C20, 0x6F866550, "E12-① u32+u32 (8627c0)"),
    (0x6F852DB0, 0x6F866220, "new (op 0x02)"),
    (0x6F8538B0, 0x6F866450, "new (op 0x04)"),
    (0x6F853800, 0x6F866440, "new (op 0x05)"),
    (0x6F853B70, 0x6F866500, "new (op 0x08)"),
    (0x6F853330, 0x6F866370, "new (op 0x09)"),
    (0x6F8531D0, 0x6F866350, "new (op 0x13)"),
    (0x6F853540, 0x6F8663A0, "new (op 0x19)"),
    (0x6F853120, 0x6F866340, "new (op 0x1c)"),
]
masks = {}
for g, reader, kind in GATES12:
    b = bytearray(rb(g, 0x60))
    b[6:10] = b"\x00" * 4          # SEH scope VA
    b[0x56:0x5A] = b"\x00" * 4     # inner reader E8 rel32
    masks[g] = bytes(b)
    t = e8_target(g + 0x55)
    check("S3.%x.reader" % g, rb(g + 0x55, 1) == b"\xe8" and t == reader,
          "inner reader 0x%x @+0x55 (%s)" % (reader, kind))
ref = masks[0x6F852C50]
same = [g for g, _r, _k in GATES12 if masks[g] == ref]
check("S3.template-12", len(same) == 12, "masked-0x60 == 852c50 template for %d/12 members" % len(same))

# ---------------------------------------------------------------- S4: 8 内嵌 reader 载荷形
emit("")
emit("-- S4  8 new inner readers: payload primitive sequences --")
PRIM = {0x6F04D3B0: "u8(6f04d3b0)", 0x6F04D4F0: "u32(6f04d4f0)", 0x6F83DED0: "block16-read(6f83ded0)",
        0x6F22F880: "string(6f22f880)"}
EXPECT = {
    0x6F866220: [0x6F04D4F0, 0x6F04D4F0, 0x6F04D3B0, 0x6F83DED0],   # op02 {u32,u32,u8,16B}
    0x6F866450: [0x6F22F880, 0x6F04D3B0, 0x6F83DED0],               # op04 {string,u8,16B}
    0x6F866440: [0x6F04D4F0],                                       # op05 u32
    0x6F866500: [0x6F04D3B0],                                       # op08 u8
    0x6F866370: [0x6F22F880],                                       # op09 string
    0x6F866350: [0x6F04D4F0],                                       # op13 u32
    0x6F8663A0: [],                                                 # op19 empty payload
    0x6F866340: [0x6F04D4F0],                                       # op1c u32
}
for va, seq in sorted(EXPECT.items()):
    sites = call_sites_ret(va, 0x40)
    got = [t for _a, t in sites if t in PRIM]
    check("S4.%x.seq" % va, got == seq,
          "got %s want %s" % ("+".join(PRIM[t] for t in got) if got else "(empty)",
                              "+".join(PRIM[t] for t in seq) if seq else "(empty)"))
    emit("        0x%x: %s" % (va, " | ".join(hex(t) for _a, t in sites)))

emit("  primitive bodies:")
check("S4.83ded0.body", rb(0x6F83DED0, 7) == bytes.fromhex("566a10528bf1e8"),
      "push esi; push 0x10; push edx; mov esi,ecx; call ... @0x6f83ded0")
check("S4.83ded0.prim", e8_target(0x6F83DED6) == 0x6F04DC60,
      "read-block primitive = 0x6f04dc60 (16B via stack {dest,0x10})")
check("S4.83eb10.body", rb(0x6F83EB10, 6) == bytes.fromhex("566a10528bf1"),
      "push esi; push 0x10; push edx; mov esi,ecx @0x6f83eb10")
check("S4.83eb10.prim", e8_target(0x6F83EB16) == 0x6F04EA40,
      "write-block primitive = 0x6f04ea40 (EV26 三载荷体原语 join)")
_ins_len = lin(0x6F22F880, 0x50)
_len_call = [x for x in _ins_len if x.mnemonic == "call" and x.op_str == "0x6f04d420"]
_len_mov = [x for x in _ins_len if x.mnemonic == "mov" and x.op_str == "ecx, 0x80"]
_len_cmp = [x for x in _ins_len if x.mnemonic == "cmp" and x.op_str == "ax, cx"]
check("S4.22f880.lenprim", len(_len_call) == 1, "u16 length read = 6f04d420 @0x6f22f895")
check("S4.22f880.clamp", len(_len_mov) == 1 and len(_len_cmp) == 1,
      "mov ecx,0x80 @0x6f22f89d + cmp ax,cx @0x6f22f8a2 (u16 len clamp 0x80)")
check("S4.22f880.copy", any(x.mnemonic == "call" and x.op_str == "0x6f04dc60" for x in _ins_len),
      "string body copy via 6f04dc60 (dest=[edi+2], len word at [edi])")

# ---------------------------------------------------------------- S5: 8659f0 字节裁决（E12-⑤「0x10 臂」读法推翻）
emit("")
emit("-- S5  FUN_6f8659f0 byte adjudication: record-list tail, not 16B GUID --")
check("S5.count-byte", rb(0x6F8659FB, 4) == bytes.fromhex("0fb64304"),
      "movzx eax, byte [ebx+4] @0x6f8659fb (count = byte at [src+0x10], NOT stack 0x10)")
check("S5.push-count", rb(0x6F8659FF, 1) == b"\x50" and e8_target(0x6F865A03) == 0x6F04DFA0,
      "push count byte -> 6f04dfa0 (frame byte push) @0x6f865a03")
check("S5.stride", rb(0x6F865A1F, 3) == bytes.fromhex("83c611"),
      "add esi,0x11 @0x6f865a1f (17B record stride)")
check("S5.loop-call", e8_target(0x6F865A19) == 0x6F866670,
      "per-record primitive = FUN_6f866670 @0x6f865a19")
check("S5.ret4", rb(0x6F865A30, 3) == bytes.fromhex("c20400"),
      "ret 4 @0x6f865a30 (caller's push 0x10 = dead stack arg, popped)")
check("S5.866670.body", rb(0x6F866676, 4) == bytes.fromhex("0fb606") or rb(0x6F866676, 3) == bytes.fromhex("0fb606"),
      "movzx eax, byte [esi] @0x6f866676 (record len byte)")
check("S5.866670.len-push", e8_target(0x6F86667A) == 0x6F04DFA0,
      "push len byte -> 6f04dfa0 @0x6f86667a")
check("S5.866670.body16", e8_target(0x6F866684) == 0x6F83EB10,
      "16B record body via 6f83eb10(edx=rec+1) @0x6f866684")
emit("  record = {u8 len, 16B body}, list head count byte at [src+0x10], records at [src+0x14] stride 0x11")
emit("  => E12-⑤ \"push 0x10 = 16B GUID tail\" reading overturned: 0x10 is a dead stack arg (ret 4)")

# ---------------------------------------------------------------- S6: 12 handler + 3 未名臂 + 2 容器体级钉
emit("")
emit("-- S6  body-level pins (12 cb2 handlers + 3 unnamed arms + 2 containers + 86be30) --")
HEADS = {
    0x6F8609E0: "op01", 0x6F85F790: "op02", 0x6F85F780: "op03", 0x6F860610: "op04",
    0x6F860500: "op05", 0x6F860D50: "op07", 0x6F860D70: "op08", 0x6F860030: "op09",
    0x6F860820: "op0f", 0x6F85FF30: "op13", 0x6F8602E0: "op19", 0x6F85FEC0: "op1c",
    0x6F850DC0: "850dc0", 0x6F850EF0: "850ef0", 0x6F8659F0: "8659f0", 0x6F86BE30: "86be30",
}
for va, tag in sorted(HEADS.items()):
    check("S6.%s.head" % tag, rb(va, 8) == {
        0x6F8609E0: bytes.fromhex("558bec518b55108d"),
        0x6F85F790: bytes.fromhex("558bec83ec28a174"),
        0x6F85F780: bytes.fromhex("33c0c20c00cccccc"),
        0x6F860610: bytes.fromhex("558bec81eca00000"),
        0x6F860500: bytes.fromhex("558bec518b55108d"),
        0x6F860D50: bytes.fromhex("558bec6a00ff7510"),
        0x6F860D70: bytes.fromhex("558bec518b55108d"),
        0x6F860030: bytes.fromhex("558bec81ec880000"),
        0x6F860820: bytes.fromhex("558bec6a00ff7510"),
        0x6F85FF30: bytes.fromhex("558bec518b55108d"),
        0x6F8602E0: bytes.fromhex("558bec518b55108d"),
        0x6F85FEC0: bytes.fromhex("558bec518b55108d"),
        0x6F850DC0: bytes.fromhex("558bec83ec088b45"),
        0x6F850EF0: bytes.fromhex("558bec83ec088b55"),
        0x6F8659F0: bytes.fromhex("558bec51538bda56"),
        0x6F86BE30: bytes.fromhex("558bec53565768f7"),
    }.get(va), hx(rb(va, 8)))

# op01 心跳戳臂
check("S6.op01.gate", e8_target(0x6F8609F1) == 0x6F852C50, "gate 852c50 @0x6f8609f1 (E12-① join)")
check("S6.op01.gettick", e8_target(0x6F860A4E) == 0x6F154D30,
      "GetTickCount thunk 6f154d30 @0x6f860a4e (EV26 勘误二 join)")
check("S6.op01.store", rb(0x6F860A53, 6) == bytes.fromhex("898678010000"),
      "mov [esi+0x178],eax @0x6f860a53 (+0x178 心跳戳域新钉)")
check("S6.op01.lock", rb(0x6F860A25, 5) == bytes.fromhex("b95814bf6f"),
      "mov ecx,0x6fbf1458 @0x6f860a25 (会话表锁 EV3 join)")
check("S6.op01.ret", rb(0x6F860A72, 3) == bytes.fromhex("c20c00"), "ret 0xc @0x6f860a72")

# op02/op04 入座装载双臂
check("S6.op02.gate", e8_target(0x6F85F7B8) == 0x6F852DB0, "gate 852db0 @0x6f85f7b8")
_o2 = lin(0x6F85F790, 0x1D2)
_o2_w90 = [x for x in _o2 if x.mnemonic == "movdqu" and "[ebx + 0x90]" in x.op_str]
_o2_w140 = [x for x in _o2 if x.mnemonic == "mov" and "[esi + 0x140]" in x.op_str]
_o2_wb4 = [x for x in _o2 if x.mnemonic == "mov" and x.op_str.endswith("[ebx + 0xb4], al")]
check("S6.op02.w90", len(_o2_w90) == 1 and _o2_w90[0].address == 0x6F85F85F,
      "movdqu xmmword [ebx+0x90],xmm0 @0x6f85f85f (GUID 16B SSE 店)")
check("S6.op02.w140", len(_o2_w140) == 1 and _o2_w140[0].address == 0x6F85F851,
      "mov [esi+0x140],eax @0x6f85f851 (会话节点 +0x140 域)")
check("S6.op02.wb4", len(_o2_wb4) >= 1, "slot byte write [ebx+0xb4] @%s" %
      hex(_o2_wb4[0].address) if _o2_wb4 else "-")
_o2_calls = call_sites(0x6F85F790, 0x1D2)
check("S6.op02.bc", (0x6F85F92E, 0x6F8504B0) in _o2_calls,
      "broadcaster FUN_6f8504b0 (kind 0x10 wrapper join) site 0x6f85f92e")
check("S6.op04.reserve", rb(0x6F860610 + 3, 6) == bytes.fromhex("81eca0000000"),
      "sub esp,0xa0 @0x6f860613 (130B u16-len string buffer)")
_g4a, _g4t = first_call(0x6F860610, 0x60)
check("S6.op04.gate", _g4t == 0x6F8538B0 and _g4a == 0x6F86064D, "gate 8538b0 @0x6f86064d")
_o4_calls = call_sites(0x6F860610, 0x1F2)
check("S6.op04.bc", (0x6F8607C8, 0x6F8507A0) in _o4_calls,
      "name broadcast FUN_6f8507a0 (kind 0x19 wrapper join) site 0x6f8607c8")
_o4_vt = [x for x in lin(0x6F860610, 0x1F2) if x.mnemonic == "call" and "0xa0]" in x.op_str]
check("S6.op04.vt", len(_o4_vt) == 1 and _o4_vt[0].address == 0x6F8607B5,
      "call [edx+0xa0] slot40 @0x6f8607b5")

# op03 恒 0 桩
check("S6.op03.stub", rb(0x6F85F780, 5) == bytes.fromhex("33c0c20c00"),
      "xor eax,eax; ret 0xc @0x6f85f780 (op 0x1b 6f860810 恒 0 桩族 join)")

# op05 退出通知臂
check("S6.op05.gate", e8_target(0x6F86050E) == 0x6F853800, "gate 853800 @0x6f86050e")
_o5 = lin(0x6F860500, 0xC0)
_o5_vt = [x for x in _o5 if x.mnemonic == "call" and "0xa0]" in x.op_str]
check("S6.op05.vt", len(_o5_vt) == 1 and _o5_vt[0].address == 0x6F8605B7,
      "call [edx+0xa0] slot40 @0x6f8605b7")
_o5_c620 = [t for _a, t in call_sites(0x6F860500, 0xC0) if t == 0x6F85C620]
check("S6.op05.state", len(_o5_c620) >= 1, "state setter FUN_6f85c620 site(s)=%d (EV4 (j) join)" % len(_o5_c620))

# op07/op0f 4 参委托 thunk
check("S6.op07.thunk", e8_target(0x6F860D5E) == 0x6F862730, "tail call 862730 @0x6f860d5e (E12-② case7 臂 join)")
check("S6.op07.push0", rb(0x6F860D50 + 3, 8) == bytes.fromhex("6a00ff7510ff750c"),
      "push 0; push [ebp+0x10]; push [ebp+0xc] (param_4=0 四参转发形)")
check("S6.op0f.thunk", e8_target(0x6F86082E) == 0x6F862570,
      "tail call 862570 @0x6f86082e (聊天解析体 EV7 join；自身体级沿留维持)")

# op08 就绪投票臂
check("S6.op08.gate", e8_target(0x6F860D7E) == 0x6F853B70, "gate 853b70 @0x6f860d7e")
check("S6.op08.bit", rb(0x6F860E12, 6) == bytes.fromhex("8b8280000000")
      and rb(0x6F860E2B, 3) == bytes.fromhex("83c801")
      and rb(0x6F860E30, 6) == bytes.fromhex("898280000000"),
      "[edx+0x80] read @0x6f860e12 / or 1 @0x6f860e2b / store @0x6f860e30")
_o8_calls = call_sites(0x6F860D70, 0x140)
check("S6.op08.bc", any(t == 0x6F8509F0 for _a, t in _o8_calls) and any(t == 0x6F859E60 for _a, t in _o8_calls),
      "8509f0(就绪广播 wrapper) + 859e60(全员检查 e0325 join) sites present")

# op09 文本载荷臂
_g9a, _g9t = first_call(0x6F860030, 0x40)
check("S6.op09.gate", _g9t == 0x6F853330, "gate 853330 @%s (132B buffer)" % hex(_g9a) if _g9a else "-")
_o9_calls = call_sites(0x6F860030, 0xD8)
check("S6.op09.bc", (0x6F8600C1, 0x6F8507A0) in _o9_calls,
      "FUN_6f8507a0(缓冲) @0x6f8600c1 (state<6 门)")

# op13/op1c +0x44 写臂
check("S6.op13.gate", e8_target(0x6F85FF3E) == 0x6F8531D0, "gate 8531d0 @0x6f85ff3e (u32 载荷被弃)")
check("S6.op13.const", rb(0x6F85FF55, 7) == bytes.fromhex("c740440e000000"),
      "mov dword [eax+0x44],0xe @0x6f85ff55")
check("S6.op1c.gate", e8_target(0x6F85FECE) == 0x6F853120, "gate 853120 @0x6f85fece (u32 载荷)")
check("S6.op1c.store", rb(0x6F85FF15, 3) == bytes.fromhex("894744"),
      "mov dword [edi+0x44],eax @0x6f85ff15 (E12-② 委托 [+0x44] 域三写路同域)")

# op19 空载荷臂
check("S6.op19.gate", e8_target(0x6F8602EE) == 0x6F853540, "gate 853540 @0x6f8602ee (empty reader)")
_o19_calls = call_sites(0x6F8602E0, 0xA0)
check("S6.op19.delegate", any(t == 0x6F859BB0 for _a, t in _o19_calls),
      "FUN_6f859bb0 (移交记录处理 EV10-⑩ join) site %s" %
      next((hex(a) for a, t in _o19_calls if t == 0x6F859BB0), "-"))

# 三未名臂
check("S6.850dc0.kind", b"\x6a\x2f" in rb(0x6F850DC0, 0x20)
      and 0x6F84DC00 in [t for _a, t in call_sites(0x6F850DC0, 0x20)],
      "push 0x2f -> FUN_6f84dc00 (kind 0x2f shell, ev8/ev9 壳表 join)")
check("S6.850ef0.kind", b"\x6a\x25" in rb(0x6F850EF0, 0x20)
      and 0x6F84DCE0 in [t for _a, t in call_sites(0x6F850EF0, 0x20)],
      "push 0x25 -> FUN_6f84dce0 (kind 0x25 shell, ev8/ev9 壳表 join)")

# 两容器 + 86be30
check("S6.85f570.bit2", rb(0x6F85F5EB, 4) == bytes.fromhex("f6435c02"),
      "test byte [ebx+0x5c],2 @0x6f85f5eb (cb1 族 bit2 分支)")
check("S6.85f570.cmp3c", rb(0x6F85F644, 3) == bytes.fromhex("39483c"),
      "cmp dword [eax+0x3c],ecx @0x6f85f644 (门 u32 vs 会话 +0x3c 域)")
_570_calls = call_sites(0x6F85F570, 0x110)
for want, nm in ((0x6F157840, "lock(1)"), (0x6F862340, "pid 摘除 EV8 join"), (0x6F85B610, "节点释放 EV8 join"),
                 (0x6F862D90, "委托 E12-② join")):
    check("S6.85f570.%x" % want, any(t == want for _a, t in _570_calls),
          "%s site %s" % (nm, next((hex(a) for a, t in _570_calls if t == want), "-")))
_g75a, _g75t = first_call(0x6F875610, 0x40)
check("S6.875610.gate", _g75t == 0x6F853AC0, "gate 853ac0 @%s" % hex(_g75a) if _g75a else "-")
check("S6.875610.flag", rb(0x6F8756A5, 10) == bytes.fromhex("818980000000" "00000800"),
      "or dword [ecx+0x80],0x80000 @0x6f8756a5")
check("S6.86be30.f7", rb(0x6F86BE36, 5) == bytes.fromhex("68f7000000"), "push 0xf7 @0x6f86be36")
check("S6.86be30.op15", rb(0x6F86BE44, 2) == bytes.fromhex("6a15"), "push 0x15 (6a imm8) @0x6f86be44")
check("S6.86be30.zero", e8_target(0x6F86BE54) == 0x6F04E050, "push 0 -> 6f04e050 @0x6f86be54")
check("S6.86be30.866f00", e8_target(0x6F86BE5D) == 0x6F866F00, "call FUN_6f866f00 @0x6f86be5d (E12-⑤ join)")
check("S6.86be30.bf2", rb(0x6F86BE62, 3) == bytes.fromhex("668b43"),
      "mov ax,[ebx+0x10] @0x6f86be62")
check("S6.86be30.bfadd", rb(0x6F86BE68, 4) == bytes.fromhex("6603450c"),
      "add ax,[ebp+0xc] @0x6f86be68")
check("S6.86be30.bfcall", e8_target(0x6F86BE71) == 0x6F04ECB0,
      "backfill 6f04ecb0 @0x6f86be71 (u16 [frame+0x10] += 栈参)")
check("S6.86be30.ret8", rb(0x6F86BE7A, 3) == bytes.fromhex("c20800"), "ret 8 @0x6f86be7a")

# ---------------------------------------------------------------- S7: 广播 wrapper 壳表 join 机械复钉
emit("")
emit("-- S7  broadcast wrapper -> shell + kind mechanical re-pins --")
# 薄 wrapper（两指令转发形）：kind imm8 + 直呼 shell
check("S7.8509f0.shell", rb(0x6F8509FD, 2) == b"\x6a\x18" and e8_target(0x6F8509FF) == 0x6F84CFC0,
      "push 0x18 -> FUN_6f84cfc0 @0x6f8509fd (kind 0x18 shell, ev8/ev9 壳表 join)")
check("S7.8504b0.shell", 0x6F84C1C0 in [t for _a, t in call_sites_ret(0x6F8504B0, 0x1A0)],
      "shell FUN_6f84c1c0 (kind 0x10) in body (ev9 壳表 join；wrapper 带载荷装配)")
check("S7.8507a0.shell", 0x6F84CA80 in [t for _a, t in call_sites_ret(0x6F8507A0, 0x180)],
      "shell FUN_6f84ca80 (kind 0x19) in body (ev9 壳表 join；wrapper 带载荷装配)")

# ---------------------------------------------------------------- S8: ev36-e readers raw join
emit("")
emit("-- S8  ev36-e readers raw join (8 decompiled bodies returned) --")
d = load_raw(RAW_READERS)
r0 = d["results"][0]
texts = "".join(c.get("text", "") for c in r0["result"].get("content", []) if c.get("type") == "text")
nr = json.loads(texts).get("normalized_result", {})
items = nr.get("items") or []
addrs = sorted(str(it.get("address")) for it in items)
want = sorted("0x%x" % _g for _g, _r, _k in GATES12[4:])
pc_all = all((it.get("pseudocode") or "").strip() for it in items)
tmpl = [it.get("pseudocode", "") for it in items]
import re as _re


def _mask_pc(pc):
    pc = _re.sub(r"LAB_[0-9a-f]+", "LAB_", pc)
    pc = _re.sub(r"FUN_[0-9a-f]{8}", "FUN_X", pc)
    return pc


uniq = set(_mask_pc(p) for p in tmpl)
check("S8.readers-8", len(items) == 8 and addrs == want, "addresses %s" % addrs)
check("S8.readers-pc", pc_all, "8/8 bodies non-empty")
check("S8.readers-template", len(uniq) == 1, "pseudocode masked-template unique forms = %d (SEH scope + reader name)" % len(uniq))

# ---------------------------------------------------------------- summary emit/check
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
