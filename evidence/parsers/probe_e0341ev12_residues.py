# -*- coding: utf-8 -*-
"""MENU-EV32（E-0341 增补 EV12）探针：EV11 新沿留 (a)-(f) 续取证。

零桥 capstone + PE 直读 + 在档 raw 消费（ev33-a..e 本窗新投 + ev29-a/ev25-a/ev31-a/ev31-b 引闭 join）。
运行：python -I evidence/parsers/probe_e0341ev12_residues.py --write|--check
摘要：evidence/summaries/e0341ev12-residues.txt（--write/--check 双跑逐字节同哈希）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev12-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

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


def rd32(va):
    return struct.unpack_from("<I", rb(va, 4), 0)[0]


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


def e8_stations(target):
    base, tn, tva = img.traw, img.tn, img.tva
    out = []
    for i in range(base, base + tn - 5):
        if img.data[i] == 0xE8:
            t = tva + (i - base) + 5 + struct.unpack_from("<i", img.data, i + 1)[0]
            if t == target:
                out.append(img.off2va(i))
    return out


def lin(va, n):
    """linear decode n bytes; return list of (addr, size, mnemonic, op_str, bytes)."""
    o = img.va2off(va)
    code = img.data[o:o + n]
    out = []
    i = 0
    while i < len(code):
        try:
            ins = next(md.disasm(code[i:], va + i))
        except StopIteration:
            i += 1
            continue
        out.append((ins.address, ins.size, ins.mnemonic, ins.op_str, ins.bytes))
        i += ins.size
    return out


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

check("target.sha256", img.sha256 == GAME_DLL_SHA256, img.sha256[:16] + "…")

emit("=" * 78)
emit("MENU-EV32 probe (E-0341 EV12): EV11 residual (a)-(f) static closure")
emit("target Game.dll sha256 = " + img.sha256)
emit("=" * 78)

# ---------------------------------------------------------------- S1: gate family (a-1)
emit("")
emit("-- S1  strict-consume gate family (6f852c50/6f853cd0/6f853ac0/6f853c20) --")

GATES = {
    0x6F852C50: ("u32", 0x6F8661E0, "6f8661e0->6f04d4f0 读u32"),
    0x6F853CD0: ("u8+u32", 0x6F8665B0, "6f8665b0->6f865b70->{6f04d3b0,6f04d4f0+1}"),
    0x6F853AC0: ("u8+u32", 0x6F8664E0, "6f8664e0 (EV10-④ join)"),
    0x6F853C20: ("u32+u32", 0x6F866550, "6f866550->{6f04d4f0,6f04d4f0+4}"),
}
masks = []
for g, (kind, reader, _desc) in sorted(GATES.items()):
    b = bytearray(rb(g, 0x60))
    b[6:10] = b"\x00" * 4          # SEH scope VA
    b[0x56:0x5A] = b"\x00" * 4     # reader call rel32 (E8 at g+0x55)
    masks.append((g, bytes(b)))
    t = e8_target(g + 0x55)
    check("S1.%x.reader" % g, rb(g + 0x55, 1) == b"\xe8" and t == reader,
          "call 0x%x @0x%x -> 0x%s (%s)" % (reader, g + 0x55, hex(t) if t else "?", kind))
    check("S1.%x.vft" % g, rb(g + 0x26, 7) == bytes.fromhex("c745dc1c21956f"),
          "mov [ebp-0x24],0x6f95211c (CDataStore vft) @0x%x" % (g + 0x26))
    check("S1.%x.cmp" % g, rb(g + 0x5f, 3) == bytes.fromhex("3b45ec")
          and rb(g + 0x69, 3) == bytes.fromhex("0f94c3"),
          "cmp eax,[ebp-0x14] @0x%x + sete bl @0x%x (consumed==expected EDX)" % (g + 0x5f, g + 0x69))
    check("S1.%x.destroy" % g, rb(g + 0x88, 6) == bytes.fromhex("ff152021956f"),
          "call [0x6f952120] = CDataStore slot1 InternalDestroy (e0319 G7 join) @0x%x" % (g + 0x88))
check("S1.family.template", all(m[1] == masks[0][1] for m in masks),
      "4 gates byte-identical 0x60B after masking {SEH scope, reader rel32} = same template")

def first_e8s(va, n):
    ins = lin(va, n)
    return [(a, e8_target(a)) for (a, _s, m, _o, _b) in ins if m == "call"]


for th, tgts in ((0x6F8661E0, [0x6F04D4F0]), (0x6F8665B0, [0x6F865B70]),
                 (0x6F866540, [0x6F04D3B0]), (0x6F866550, [0x6F04D4F0, 0x6F04D4F0]),
                 (0x6F865B70, [0x6F04D3B0, 0x6F04D4F0])):
    calls = first_e8s(th, 0x18)
    got = [t for (_a, t) in calls]
    check("S1.reader.%x" % th, got == tgts,
          "E8@0x%x -> %s (want %s)" % (calls[0][0] if calls else th,
                                        [hex(t) for t in got], [hex(t) for t in tgts]))


def station_valid(s):
    off = img.va2off(s)
    for back in range(1, 0x21):
        va0 = img.off2va(off - back)
        pos = va0
        okrun = True
        for (a, sz, _m, _o, _b) in lin(va0, back + 12):
            if a == s:
                return va0
            if a > s:
                okrun = False
                break
            pos = a + sz
        if okrun and pos == s:
            return va0
    return None


for g, want in ((0x6F852C50, [0x6F85F750, 0x6F8609F1, 0x6F8617C1]),
                (0x6F853CD0, [0x6F861850]), (0x6F853AC0, None), (0x6F853C20, None)):
    st = e8_stations(g)
    real = [x for x in st if station_valid(x)]
    if want is None:
        emit("gate 0x%x E8 stations (capstone-validated): %s" % (g, [hex(x) for x in real]))
        check("S1.%x.callers.nonempty" % g, len(real) >= 1, "")
    else:
        check("S1.%x.callers" % g, sorted(real) == sorted(want),
              "E8 stations %s (REA callers {6f85f730,6f8609e0,6f8617b0} ev33-f join)"
              % [hex(x) for x in real])

# ---------------------------------------------------------------- S2: GUID block (a-2)
emit("")
emit("-- S2  DAT_6fa66bc8 GUID block (watchdog gate) --")
gb = rb(0x6fa66bc8, 16)
check("S2.guid.zero16", gb == b"\x00" * 16,
      "DAT_6fa66bc8 16B = %s (all-zero NULL-GUID static face)" % hx(gb))
hits = imm32_hits(0x6fa66bc8)
check("S2.guid.imm32census", hits == [(".text", 0x6F840456)],
      "imm32 census: %s = watchdog GUID gate BA operand only" % [(n, hex(v)) for n, v in hits])
check("S2.guid.station", rb(0x6f840455, 5) == bytes.fromhex("bac86ba66f"),
      "mov edx,0x6fa66bc8 @0x6f840455 (FUN_6f840450 memcmp 谓词, E11-① join)")

# ---------------------------------------------------------------- S3: cb2 op map
emit("")
emit("-- S3  cb2 dispatcher map (op-1 indexed) --")
check("S3.disp.dec", rb(0x6f860ff9, 1) == b"\x48", "dec eax @0x6f860ff9 (index = op-1)")
check("S3.disp.bound", rb(0x6f861000, 3) == bytes.fromhex("83f850"),
      "cmp eax,0x50 @0x6f861000 (op 1..0x51)")
check("S3.disp.default", rb(0x6f861003, 6) == bytes.fromhex("0f875e030000")
      and 0x6f861009 + 0x35e == 0x6f861367,
      "ja 0x6f861367 (default stub) @0x6f861003 (rel 0x35e)")
check("S3.disp.bytemap", rb(0x6f861009, 7) == bytes.fromhex("0fb6800814866f"),
      "movzx eax,byte [eax+0x6f861408] @0x6f861009 (0x51-byte map)")
check("S3.disp.jmptbl", rb(0x6f861010, 7) == bytes.fromhex("ff24857013866f"),
      "jmp dword [eax*4+0x6f861370] @0x6f861010 (38-slot table)")
bmap = rb(0x6f861408, 0x51)
stub_target = {}
for s in range(38):
    stub = rd32(0x6f861370 + 4 * s)
    t = None
    for i in range(0, 0x11):
        if rb(stub + i, 1) == b"\xe8":
            t = e8_target(stub + i)
            break
    stub_target[s] = t
emit("cb2 slot->handler: " + ", ".join(
    "%d->%s" % (s, hex(t) if t else "default-ret") for s, t in sorted(stub_target.items())))
emit("cb2 op->handler (op-1 map, default=0x25):")
op_rows = []
for op in range(1, 0x52):
    s = bmap[op - 1]
    if s != 0x25 and stub_target[s] is not None:
        op_rows.append((op, stub_target[s]))
KNOWN = {0x0A: 0x6F85FF70, 0x0B: 0x6F860100, 0x0C: 0x6F861800, 0x0D: 0x6F861C30,
         0x10: 0x6F861920, 0x14: 0x6F8601C0, 0x16: 0x6F860450, 0x17: 0x6F85E250,
         0x48: 0x6F861820}
for op, want in sorted(KNOWN.items()):
    got = dict(op_rows).get(op)
    check("S3.known.op%02x" % op, got == want, "op 0x%02x -> 0x%s (want 0x%x, in-library join)" % (op, hex(got) if got else "?", want))
emit("non-default op rows: " + ", ".join("%02x->%x" % r for r in op_rows))
t861520 = [op for (op, h) in op_rows if h == 0x6F861520]
t861840 = [op for (op, h) in op_rows if h == 0x6F861840]
emit("FUN_6f861520 registered at cb2 ops: %s" % ["0x%02x" % o for o in t861520])
emit("FUN_6f861840 registered at cb2 ops: %s" % ["0x%02x" % o for o in t861840])

# ---------------------------------------------------------------- S4: 861520 host (b-1)
emit("")
emit("-- S4  FUN_6f861520 wire-op pre-dispatch host --")
check("S4.reader", e8_target(0x6f861582) == 0x6F866540 and rb(0x6f861582, 1) == b"\xe8",
      "call 0x6f866540 (读u8 thunk->6f04d3b0) @0x6f861582 (op byte)")
check("S4.idx.add", rb(0x6f8615a1, 3) == bytes.fromhex("83c0f9") and rb(0x6f8615a4, 3) == bytes.fromhex("83f849"),
      "add eax,-7; cmp eax,0x49 @0x6f8615a1/0x6f8615a4 (op 7..0x50)")
check("S4.bytetbl", rb(0x6f8615a9, 7) == bytes.fromhex("0fb6805c16866f"),
      "movzx eax,byte [eax+0x6f86165c] @0x6f8615a9")
check("S4.jmptbl", rb(0x6f8615b0, 7) == bytes.fromhex("ff24854c16866f"),
      "jmp dword [eax*4+0x6f86164c] @0x6f8615b0")
tbl = [rd32(0x6f86164c + 4 * k) for k in range(4)]
check("S4.dwords", tbl == [0x6F8615D6, 0x6F8615B7, 0x6F8615F2, 0x6F86160D],
      "dword table = %s {case7/case0c48/case50/default}" % [hex(x) for x in tbl])
bt = rb(0x6f86165c, 0x4A)
ok = bt[0] == 0 and bt[5] == 1 and bt[0x41] == 1 and bt[0x49] == 2 \
     and all(v == 3 for i, v in enumerate(bt) if i not in (0, 5, 0x41, 0x49))
check("S4.bytetbl.rows", ok,
      "byte table: op7->slot0(862730), op0c/0x48->slot1(8628a0), op0x50->slot2(8627c0), else slot3(default)")
check("S4.arm7", e8_target(0x6f8615e2) == 0x6F862730, "call FUN_6f862730 @0x6f8615e2 (case 7)")
check("S4.arm0c48", e8_target(0x6f8615c6) == 0x6F8628A0,
      "call FUN_6f8628a0 @0x6f8615c6 (case 0x0C/0x48 = EV11 第三 caller 站 join)")
check("S4.arm50", e8_target(0x6f8615fe) == 0x6F8627C0, "call FUN_6f8627c0 @0x6f8615fe (case 0x50)")
check("S4.ret", rb(0x6f861649, 3) == bytes.fromhex("c20c00"), "ret 0xc @0x6f861649")
check("S4.0x100000.gate50", rb(0x6f8627ca, 10) == bytes.fromhex("f7878000000000001000"),
      "test [edi+0x80],0x100000 @0x6f8627ca (FUN_6f8627c0 持图旗门, EV22 (b) join)")

# ---------------------------------------------------------------- S5: 861840 lag arm (b-2)
emit("")
emit("-- S5  FUN_6f861840 lag(state8) deadline-extension cb2 arm --")
check("S5.gate.args", rb(0x6f861843, 3) == bytes.fromhex("8b5510")
      and rb(0x6f861846, 3) == bytes.fromhex("8d45f8")
      and rb(0x6f861849, 3) == bytes.fromhex("8b4d0c"),
      "edx=[ebp+0x10]/out=lea eax,[ebp-8]/ecx=[ebp+0xc] @0x6f861843..0x6f861849")
check("S5.gate.call", e8_target(0x6f861850) == 0x6F853CD0,
      "call FUN_6f853cd0 (u8+u32 strict gate) @0x6f861850")
check("S5.lock", rb(0x6f861877, 2) == bytes.fromhex("6a01")
      and rb(0x6f861879, 5) == bytes.fromhex("b95814bf6f")
      and e8_target(0x6f86187e) == 0x6F157840,
      "push 1; mov ecx,0x6fbf1458; call FUN_6f157840 @0x6f861877..0x6f86187e (会话表互斥锁 EV3 slot13 join)")
check("S5.chainhead", rb(0x6f861883, 6) == bytes.fromhex("8b356c14bf6f"),
      "mov esi,[0x6fbf146c] @0x6f861883 (全局会话链头 EV3 L27 join)")
check("S5.state8", rb(0x6f86189e, 7) == bytes.fromhex("83be3001000008"),
      "cmp [esi+0x130],8 @0x6f86189e (state==8 lag 屏门, EV4 state 谱 join)")
check("S5.lagnode", rb(0x6f8618a7, 6) == bytes.fromhex("8b961c010000"),
      "mov edx,[esi+0x11c] @0x6f8618a7 (lag 域节点)")
check("S5.bytecmp", rb(0x6f8618b4, 6) == bytes.fromhex("388ab4000000"),
      "cmp byte [edx+0xb4],cl @0x6f8618b4 (op byte 匹配, cl=[ebp-8] 门读出 u8)")
check("S5.idxtbl", rb(0x6f8618bc, 6) == bytes.fromhex("8b8614010000")
      and rb(0x6f8618c2, 4) == bytes.fromhex("8b541004"),
      "mov eax,[esi+0x114]; mov edx,[eax+edx+4] @0x6f8618bc/0x6f8618c2 ([sess+0x114] 索引表逐节点)")
check("S5.min.max", rb(0x6f8618d2, 3) == bytes.fromhex("8b4df9") and rb(0x6f8618d7, 3) == bytes.fromhex("0f47c8"),
      "mov ecx,[ebp-7] (u32 新截止); cmova ecx,eax = max(old,new) @0x6f8618d2/0x6f8618d7")
check("S5.min.45s", rb(0x6f8618da, 5) == bytes.fromhex("b8c8af0000") and rb(0x6f8618e1, 3) == bytes.fromhex("0f42c1"),
      "mov eax,0xafc8 (45000ms); cmovb eax,ecx = min(45000,·) @0x6f8618da/0x6f8618e1 (EV7 (n) 45s 门 join)")
check("S5.deadline.wr", rb(0x6f8618e4, 6) == bytes.fromhex("898288000000"),
      "mov [edx+0x88],eax @0x6f8618e4 ([node+0x88] 截止域写)")
check("S5.bit1", rb(0x6f8618ea, 7) == bytes.fromhex("f68280000000 02".replace(" ", "")),
      "test byte [edx+0x80],2 @0x6f8618ea (bit1 门)")
check("S5.notify", rb(0x6f8618f3, 3) == bytes.fromhex("ff7658")
      and rb(0x6f8618f6, 2) == bytes.fromhex("8bce") and e8_target(0x6f8618f8) == 0x6F8654F0,
      "push [esi+0x58]; mov ecx,esi; call FUN_6f8654f0 @0x6f8618f3..0x6f8618f8 (ECX=会话)")
check("S5.unlock", rb(0x6f861902, 2) == bytes.fromhex("6a01")
      and rb(0x6f861904, 5) == bytes.fromhex("b95814bf6f")
      and e8_target(0x6f861909) == 0x6F158460,
      "push 1; mov ecx,0x6fbf1458; call FUN_6f158460 @0x6f861902..0x6f861909")
check("S5.ret", rb(0x6f861916, 3) == bytes.fromhex("c20c00"), "ret 0xc @0x6f861916")
ins65 = lin(0x6F8654F0, 0x40)
def find_ins(lst, mn, frag):
    return [a for (a, _s, m, o, _b) in lst if m == mn and frag in o]
chk = find_ins(ins65, "and", "0xfffffffd") == [0x6F8654FC]
chk &= find_ins(ins65, "dec", "0x23c") == [0x6F865503]
chk &= find_ins(ins65, "mov", "edx, 7") == [0x6F86550B]
calls65 = [(a, o) for (a, _s, m, o, _b) in ins65 if m == "call"]
tgt65 = [a + 5 + struct.unpack("<i", bytes.fromhex(o.split()[-1]), 0)[0] if False else None for (a, o) in calls65]
calls_ok = any(e8_target(a) == 0x6F85C620 for (a, _o) in calls65) and any(e8_target(a) == 0x6F864B80 for (a, _o) in calls65)
check("S5.6f8654f0.clear", chk and calls_ok,
      "and [edx+0x80],~2 @0x6f8654fc; dec [ecx+0x23c] @0x6f865503; ==0 -> mov edx,7 @0x6f86550b "
      "+ call FUN_6f85c620 (state setter=7, EV4 (j) join) + call FUN_6f864b80")

# ---------------------------------------------------------------- S6: pump-arm install primitives (c)
emit("")
emit("-- S6  FUN_6f164620/6f164670 pump-arm install primitives --")
for sh, impl in ((0x6F164620, 0x6F165A10), (0x6F164670, 0x6F165BF0)):
    check("S6.%x.guard" % sh, rb(sh, 2) == bytes.fromhex("85c9"),
          "test ecx,ecx @0x%x" % sh)
    check("S6.%x.assert" % sh, rb(sh + 4, 2) == bytes.fromhex("6a57")
          and e8_target(sh + 6) == 0x6F120622,
          "push 0x57; call 0x6f120622 (Ordinal_465 断言 thunk) @0x%x..0x%x" % (sh + 4, sh + 6))
    tj = e8_target(sh + 0xD)
    check("S6.%x.tail" % sh, rb(sh + 0xC, 1) == b"\x52" and rb(sh + 0xD, 1) == b"\xe8"
          and tj == impl,
          "push edx @0x%x + call FUN_0x%x @0x%x -> 0x%s"
          % (sh + 0xC, impl, sh + 0xD, hex(tj) if tj else "?"))
for impl, member in ((0x6F165A10, "3c"), (0x6F165BF0, "40")):
    check("S6.%x.iat" % impl, rb(impl + 5, 6) == bytes.fromhex("8b1da4e1946f"),
          "mov ebx,[0x6f94e1a4] (InterlockedCompareExchange IAT) @0x%x" % (impl + 5))
    check("S6.%x.lockfield" % impl, rb(impl + 0x12, 3) == bytes.fromhex("8d7838"),
          "lea edi,[eax+0x38] @0x%x (自旋位锁域 [host+0x38])" % (impl + 0x12))
    check("S6.%x.member" % impl, rb(impl + 0x32, 3) == bytes.fromhex("8941" + member),
          "mov [ecx+0x%s],eax @0x%x (装载域)" % (member, impl + 0x32))
    check("S6.%x.ret" % impl, rb(impl + 0x39, 3) == bytes.fromhex("c20400"), "ret 4 @0x%x" % (impl + 0x39))
check("S6.doord.join", rb(0x6f85c2d7, 6) == bytes.fromhex("8b8648010000")
      and rb(0x6f85c2dd, 4) == bytes.fromhex("83783c00"),
      "批量泵门 mov eax,[esi+0x148]; cmp dword [eax+0x3c],0 @0x6f85c2d7/0x6f85c2dd "
      "= [[client+0x148]+0x3c] 恰为 6f165a10 装载域 (写读对合)")
ins86 = lin(0x6F86F220, 0x2F7)
src_ok = any(m == "mov" and o == "edx, edi" and a == 0x6F86A75D for (a, _s, m, o, _b) in [])
a690calls = [a for (a, _s, m, o, _b) in ins86 if m == "call" and e8_target(a) == 0x6F86A690]
check("S6.routerhost.a690", len(a690calls) == 1,
      "FUN_6f86f220 内 call FUN_6f86a690 恰 1 站 @0x%s" % ([hex(a) for a in a690calls] or ["?"]))

# ---------------------------------------------------------------- S7: 86c6e0 clear body (d)
emit("")
emit("-- S7  FUN_6f86c6e0 NetRouter::Game in-place reset --")
check("S7.vft", rb(0x6f86c71f, 6) == bytes.fromhex("c707 047aa66f".replace(" ", "")),
      "mov dword [edi],0x6fa67a04 @0x6f86c71f (Net::NetRouter::Game vft, EV5 (q) RTTI join)")
check("S7.byteclear", rb(0x6f86c72b, 4) == bytes.fromhex("c6471400")
      and rb(0x6f86c72f, 4) == bytes.fromhex("c6473400")
      and rb(0x6f86c733, 4) == bytes.fromhex("c6474400"),
      "byte clears [edi+0x14/0x34/0x44]=0 @0x6f86c72b/0x6f86c72f/0x6f86c733")
check("S7.list0xcc", rb(0x6f86c74f, 10) == bytes.fromhex("c787cc00000014000000"),
      "mov [edi+0xcc],0x14 @0x6f86c74f")
check("S7.selflink1", rb(0x6f86c744, 2) == bytes.fromhex("8900") and rb(0x6f86c746, 2) == bytes.fromhex("f7d0")
      and rb(0x6f86c759, 6) == bytes.fromhex("8987d4000000"),
      "list1 [+0xd0]=self/[+0xd4]=~self @0x6f86c744..0x6f86c75f (自哨兵 {0,&自,~&自} MENU-EV17 join)")
check("S7.cookie", e8_target(0x6f86c772) == 0x6F157040,
      "call FUN_6f157040 (cookie check) @0x6f86c772")
check("S7.0x1b0.band", rb(0x6f86c78e, 10) == bytes.fromhex("c787b001000000000000"),
      "mov dword [edi+0x1b0],0 @0x6f86c78e (E11-① 第三清零站 join)")
check("S7.selflink2", rb(0x6f86c78a, 2) == bytes.fromhex("8900") and rb(0x6f86c78c, 2) == bytes.fromhex("f7d0")
      and rb(0x6f86c798, 6) == bytes.fromhex("8987b8010000"),
      "list2 [+0x1b4]=self/[+0x1b8]=~self @0x6f86c78a..0x6f86c79e")
check("S7.wordclear", rb(0x6f86c76b, 7) == bytes.fromhex("66898700010000"),
      "mov word [edi+0x100],ax @0x6f86c76b (u16 域清)")
st7 = e8_stations(0x6F86C6E0)
check("S7.callers", sorted(st7) == [0x6F871CB0, 0x6F874E70],
      "E8 callers %s (Router 域, E11-① join)" % [hex(x) for x in st7])
ins7 = lin(0x6F86C6E0, 0x120)
rec_vft = [o for (a, _s, m, o, _b) in ins7 if m == "mov" and "ecx + 0x1d0" in o]
rec_ok = len(rec_vft) == 1 and "vftable" not in rec_vft[0]
va_rec = None
for (a, _s, m, o, b) in ins7:
    if m == "mov" and o.startswith("dword ptr [ecx + 0x1d0], 0x"):
        va_rec = int(o.split(", 0x")[1].split("}")[0], 16)
        break
if va_rec is None:
    for (a, _s, m, o, b) in ins7:
        if b[:2] == b"\xc7\x87" and struct.unpack_from("<H", b, 2)[0] == 0x1D0:
            va_rec = struct.unpack_from("<I", b, 6)[0]
            break
check("S7.recycler.vft", va_rec is not None and va_rec != 0,
      "TExtraInstanceRecycler<Net::SyncEvent> vft 写站 @.1d0 = 0x%s" % (hex(va_rec) if va_rec else "?"))
calls7 = [e8_target(a) for (a, _s, m, o, _b) in ins7 if m == "call"]
check("S7.a330", 0x6F78A330 in calls7, "call FUN_6f78a330 (recycler 事件臂) 站在体: %s" % [hex(x) for x in calls7 if x == 0x6F78A330])

# ---------------------------------------------------------------- S8: CDataStoreCache<1460> vft + 6f866f00 (e)
emit("")
emit("-- S8  CDataStoreCache<1460> vft + FUN_6f866f00 triple-dword append --")
check("S8.col", rd32(0x6f97320c) == 0x6FA7AEBC,
      "[0x6f97320c] COL=0x6fa7aebc (e0319 事实⑦ G7 join)")
check("S8.slot0", rd32(0x6f973210) == 0x6F2522A0,
      "[0x6f973210] slot0=FUN_6f2522a0 InternalInitialize (e0319 join)")
check("S8.slot1", rd32(0x6f973214) == 0x6F2521A0,
      "[0x6f973214] slot1=FUN_6f2521a0 InternalDestroy (e0319 join)")
check("S8.a690.vft", rb(0x6f86a708, 10) == bytes.fromhex("c78524faffff 1032976f".replace(" ", ""))
      and rb(0x6f86a7b0, 10) == bytes.fromhex("c78524faffff 1032976f".replace(" ", "")),
      "mov dword [ebp-0x5dc],0x6f973210 @0x6f86a708/@0x6f86a7b0 (两站)")
check("S8.a690.slot0call", rb(0x6f86a720, 6) == bytes.fromhex("ff151032976f"),
      "call dword [0x6f973210] @0x6f86a720 (CDataStoreCache slot0 虚调用=InternalInitialize)")
check("S8.a690.dxpass", rb(0x6f86a6be, 2) == bytes.fromhex("8bfa") and rb(0x6f86a75d, 2) == bytes.fromhex("8bd7"),
      "mov edi,edx @0x6f86a6be + mov edx,edi @0x6f86a75d = EDX 入参直通 FUN_6f866f00")
insf = lin(0x6F866F00, 0x30)
callsf = [a for (a, _s, m, o, _b) in insf if m == "call"]
tf = [e8_target(a) for a in callsf]
check("S8.6f866f00.append", tf[:3] == [0x6F04E1D0] * 3,
      "FUN_6f04e1d0×3 (dword 追加写原语 WSIM-EV24 join) @%s" % [hex(a) for a in callsf[:3]])
grow_ok = any(a == 0x6F866F28 and e8_target(a) == 0x6F8659F0
              for (a, _s, m, _o, _b) in insf if m == "call")
lea_ok = any(a == 0x6F866F23 and o == "edx, [esi + 0xc]" for (a, _s, _m, o, _b) in insf)
check("S8.6f866f00.grow", grow_ok and lea_ok,
      "push 0x10 @0x6f866f21 + lea edx,[esi+0xc] @0x6f866f23 + call FUN_6f8659f0 @0x6f866f28 "
      "(+0x10 臂, EDX=GUID 第 4 dword)")
stf = [x for x in e8_stations(0x6F866F00) if station_valid(x)]
check("S8.6f866f00.callers", sorted(stf) == [0x6F86A765, 0x6F86BE5D],
      "E8 stations %s (REA callers {6f86a690,6f86be30} ev33-f join; 6f86be30 = wire 0x15 第二构造站)"
      % [hex(x) for x in stf])

# ---------------------------------------------------------------- S9: batch pump quotient domain (f)
emit("")
emit("-- S9  batch pump delay magic exact quotient domain --")
M = 0xD1B71759
check("S9.magic", M == 3518437209 == (2**42 + 1249) // 1250,
      "0xD1B71759 = %d = ceil(2^42/1250) (倒数除法 magic, 除数 d=1250)" % M)
E = M * 1250 - 2**42
check("S9.err", E == 146, "magic 误差 e = M*d - 2^42 = %d (0<=e<d)" % E)
seq = [(0x6f85c2f6, "b85917b7d1"), (0x6f85c2fb, "694f0ce8030000"), (0x6f85c309, "f7e1"),
       (0x6f85c30e, "8bc2"), (0x6f85c310, "bac8000000"), (0x6f85c315, "c1e80a"),
       (0x6f85c323, "0f47d0")]
okseq = all(rb(a, len(bytes.fromhex(h))) == bytes.fromhex(h) for a, h in seq)
check("S9.seq.bytes", okseq,
      "mov eax,0xd1b71759/imul ecx,[edi+0xc],0x3e8/mul ecx/mov eax,edx/mov edx,0xc8/shr eax,0xa/cmova "
      "@0x6f85c2f6..0x6f85c323 (T14 join + mov eax,edx @0x6f85c30e 新钉)")
bad = None
for v in range(0, 0x10000):
    x = v * 1000
    hi = (M * x) >> 32
    if (hi >> 10) != x // 1250:
        bad = v
        break
check("S9.exact.u16", bad is None,
      "双步形式 (hi32>>10) == floor(x/1250) = floor(0.8*v) 对全 v∈[0,0xffff] 精确成立")
x0 = None
for r in range(1, 1250):
    gap = 1250 - r
    thr = -(-(2**42 * gap) // E)
    cand = thr + ((r - thr) % 1250)
    if cand > 0 and ((M * cand) >> 42) != cand // 1250 and (x0 is None or cand < x0):
        x0 = cand
okdiv = x0 is not None and ((M * x0) >> 42) != x0 // 1250 and ((M * (x0 - 1)) >> 42) == (x0 - 1) // 1250
check("S9.first.divergence", okdiv,
      "首个分歧 x0=%s (v≈%s)：x<x0 域 floor(Mx/2^42)==floor(x/1250) 严格成立；x=x0 现首个 ±1 偏差"
      % (x0, ((x0 + 999) // 1000) if x0 else "?"))
d250 = (M * 250000) >> 42
check("S9.clamp", d250 == 200 == 0xC8,
      "v=250 -> floor(0.8*250)=200=0xc8 恰为下限钳值 → delay(v)=max(0xc8, floor(0.8*v))")

# ---------------------------------------------------------------- verdict
emit("")
emit("-- runtime-maintained (vii)(viii) --")
emit("(vii) kind 0x12/0x14 vft 槽宿主调用语境＋精确业务名：运行期维持（E11-② 四 .rdata 站已闭，宿主语境归他机）")
emit("(viii) EV7 (p)(q) 运行期维持（ctx 基 0x6fbf160c/访问器 6f86fb40 在档，运行期语境归他机）")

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
