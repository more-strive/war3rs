#!/usr/bin/env python3
"""OBJDATA-EV reconciliation probe (zero-bridge static + in-repo REA raw re-parse).

Window: OBJDATA-EV, battle ledger, 2026-12-14.  Reconciliation window: the four task
faces (render ledger R100 leftover 1 / R102 leftover 2: the 'ylp+' key source and the
FUN_6f038b20 / FUN_6f1012b0 value chain) are already carried by library evidence
(E-0250 fact Z, E-0239 facts 1/2/5/6, E-0257 supp 7, E-0278 L3/L5, E-0319 supp 5,
E-0328, E-0223 RENDER-EV-99 fact 1, E-0340 supp 6/28).  This probe re-registers
nothing: it mechanically re-reads the pinned bytes so that the errata candidates
raised against the EV99 fact-1 prose rest on byte-level facts, and it pairs the
zero-bridge census with the Ghidra channel of three small REA jobs (ev65-a/b/c).

Channels: PE section map + capstone linear disassembly + raw byte windows + byte-level
dword census (channel 1); REA raw procedure_callers / procedure_info /
resolve_containing_procedure re-parsed from evidence/raw (channel 2).
No REA call from this script, no War3.exe launch, no attach, no emulation.

Sections:
  A. '+ply' tag (0x2b706c79): getter body, E8/E9 caller census vs Ghidra callers,
     imm32 census, CPlayerWar3 class self-tag getter (vt slot7), is-derived gate.
  B. Registration: stub FUN_6f24b8e0 (factory 0x6fbe47e4, parent '+w3a'), orchestrator
     FUN_6f1c9460, FUN_6f0308c0 table base (mgr+0xc) vs fill-body fields (mgr+0x28/+0x30).
  C. Factory: InstanceGenerator<CPlayerWar3> object/vtable/RTTI, create/destroy/prewarm.
  D. CGameWar3 fill body FUN_6f1ca1e0: segment-1 station forms (Agile lookup inlined,
     +agl context, borrow, gate, refcount swap), segment-2 channel census.
  E. Primitive bodies: FUN_6f17a710 (HASHKEY_4CC::Hash), FUN_6f038b20, FUN_6f1012b0;
     bit-level hash model re-checked against the six E-0257 vectors.
  F. Agile pointer slot 0x6fbb82bc: 239 occurrences (237 read / 2 write) re-count,
     ctor FUN_6f02fb10 / dtor FUN_6f02f1f0 stations.
  G. In-library raw re-parse: EV99 raw sha256 + pseudocode anchors of FUN_6f1ca1e0;
     FUN_6f1ca1e0 callers 5 E8 sites / 4 hosts (dual channel).

REA body ranges are inclusive of their end byte (procedure_info length == end-start+1).

Pins (all verified twice: --write then --check must hash equal):
  python -I evidence/parsers/probe_objdata_ev_reconcile.py --write
  python -I evidence/parsers/probe_objdata_ev_reconcile.py --check
"""

import hashlib
import json
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

import capstone

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/objdata-ev-reconcile-20261214.txt"
RAW_EV65A = "evidence/raw/out-20261214141856-ev65-a-objdata-ply-reconcile-lh6j.json"
RAW_EV65B = "evidence/raw/out-20261214142248-ev65-b-agile-slot-writers-0049.json"
RAW_EV65C = "evidence/raw/out-20261214143251-ev65-c-fill-callers-resolve-omny.json"
RAW_EV99A = "evidence/raw/out-20261214094058-ev99-a-ev97-leftover-chase-ogsr.json"
RAW_EV99B = "evidence/raw/out-20261214094711-ev99-b-bodies-asm-callers-vetz.json"
EXPECTED_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_RAW = {
    RAW_EV65A: ("516424e7eaf272f9da87168947db52a1c2da323274e08d8b4e957a63e56abe69", 26),
    RAW_EV65B: ("b3b2e023a26795238d1a0eeea4fbfc2af291b83cbaf3c70a8e6d0c747cc35231", 7),
    RAW_EV65C: ("ecdb79de81519c05284d940b0ff00f95cf69f1e379bb4685a65d7f9d7ceec6b3", 7),
    RAW_EV99A: ("47beda63fe2c00f5c718882d20ce6357ffeaf1b99ed6ed1942206216653c3aa6", 9),
    RAW_EV99B: ("4b60ff9b3c647818f856f52eb4a15bc49d313111317d2faaa5a097605e9de359", 17),
}

pe = open(GAME_DLL, "rb").read()
assert hashlib.sha256(pe).hexdigest() == EXPECTED_SHA, "Game.dll sha256 drift"

e_lfanew = struct.unpack_from("<I", pe, 0x3C)[0]
nsec = struct.unpack_from("<H", pe, e_lfanew + 6)[0]
optsz = struct.unpack_from("<H", pe, e_lfanew + 20)[0]
base = struct.unpack_from("<I", pe, e_lfanew + 24 + 28)[0]
sec_tbl = e_lfanew + 24 + optsz
SECS = []
for i in range(nsec):
    s = pe[sec_tbl + 40 * i: sec_tbl + 40 * (i + 1)]
    name = s[:8].rstrip(b"\0").decode("ascii", "replace")
    vsz, va, rsz, roff = struct.unpack_from("<IIII", s, 8)
    SECS.append((name, base + va, vsz, roff, rsz))

TEXT = [s for s in SECS if s[0] == ".text"][0]
TEXT_VA, TEXT_OFF, TEXT_RSZ = TEXT[1], TEXT[3], TEXT[4]
TEXT_BLOB = pe[TEXT_OFF:TEXT_OFF + TEXT_RSZ]


def va_to_off(va):
    for name, sva, vsz, roff, rsz in SECS:
        if sva <= va < sva + rsz:
            return roff + (va - sva)
    return None


def rb(va, n):
    o = va_to_off(va)
    return pe[o:o + n] if o is not None else b""


def u32(va):
    b = rb(va, 4)
    return struct.unpack("<I", b)[0] if len(b) == 4 else None


def cstr(va, n=200):
    o = va_to_off(va)
    if o is None:
        return None
    end = pe.find(b"\0", o, o + n)
    return pe[o:end].decode("latin-1") if end >= 0 else None


def find_dw(val, secs=(".text", ".rdata", ".data", "_RDATA")):
    pat = struct.pack("<I", val)
    out = []
    for name, sva, vsz, roff, rsz in SECS:
        if name not in secs:
            continue
        chunk = pe[roff:roff + rsz]
        pos = 0
        while True:
            idx = chunk.find(pat, pos)
            if idx < 0:
                break
            out.append((name, sva + idx))
            pos = idx + 1
    return out


def e8e9(target, lo=None, hi=None):
    """All E8/E9 rel32 sites in .text (optionally inside [lo,hi)) whose target == target."""
    out = []
    i0 = 0 if lo is None else lo - TEXT_VA
    i1 = len(TEXT_BLOB) - 5 if hi is None else hi - TEXT_VA
    for i in range(i0, i1):
        op = TEXT_BLOB[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", TEXT_BLOB, i + 1)[0]
            if ((TEXT_VA + i + 5 + rel) & 0xFFFFFFFF) == target:
                out.append((TEXT_VA + i, "E8" if op == 0xE8 else "E9"))
    return out


def sites(target, lo=None, hi=None):
    return [a for a, _ in e8e9(target, lo, hi)]


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False


def dis(entry, nbytes):
    return [(i.address, i.bytes.hex(), i.mnemonic, i.op_str)
            for i in MD.disasm(rb(entry, nbytes), entry)]


def dis_to_ret(entry, maxbytes=512):
    """Linear disassembly from entry up to and including the first ret / ret imm16."""
    out = []
    for a, hx, mn, ops in dis(entry, maxbytes):
        out.append((a, hx, mn, ops))
        if mn == "ret":
            return out
    return out


def body_of(entry, ins):
    end = ins[-1][0] + len(ins[-1][1]) // 2
    return end - entry, hashlib.sha256(rb(entry, end - entry)).hexdigest()


def decode_col(col_va):
    if col_va is None or u32(col_va) != 0:
        return None
    td = u32(col_va + 12)
    if td is None:
        return None
    nm = cstr(td + 8)
    if not nm or not nm.startswith(".?A"):
        return None
    return (nm, u32(col_va + 4), td)


def rtti_of_vft(vft):
    d = decode_col(u32(vft - 4))
    return d[0] if d else None


def has(addr, hexstr):
    return rb(addr, len(hexstr) // 2).hex() == hexstr


def be(v):
    return struct.pack(">I", v).decode("latin-1")


def le(v):
    return struct.pack("<I", v).decode("latin-1")


def load_raw(path):
    """Re-parse an in-repo REA raw: returns (sha256, n_results, n_isError, rows).

    rows = list of (tool, args, normalized_result); lookups below are address keyed."""
    b = open(path, "rb").read()
    d = json.loads(b.decode("utf-8"))
    rows = []
    nerr = 0
    for e in d.get("results") or []:
        call = e.get("call") or {}
        res = e.get("result") or {}
        content = res.get("content") or []
        if any(c.get("isError") for c in content):
            nerr += 1
        text = "".join(c.get("text", "") for c in content)
        try:
            nr = json.loads(text).get("normalized_result")
        except Exception:
            nr = None
        rows.append((call.get("tool"), call.get("args") or {}, nr))
    return hashlib.sha256(b).hexdigest(), len(d.get("results") or []), nerr, rows


def pick(rows, tool, key, value):
    for t, a, nr in rows:
        if t == tool and str(a.get(key, "")).lower() == value:
            return nr
    return None


def info_len(rows, va):
    nr = pick(rows, "procedure_info", "procedure", va)
    return nr.get("length") if isinstance(nr, dict) else None


def resolved(rows, va):
    nr = pick(rows, "resolve_containing_procedure", "address", va)
    return ((nr or {}).get("procedure") or {}).get("address") if isinstance(nr, dict) else None


RESULTS = []


def check(cid, desc, cond, detail=""):
    RESULTS.append((cid, bool(cond), desc, detail))


def conj(parts):
    """parts = [(name, bool), ...] -> (all ok, 'ok' or names of failed parts)."""
    bad = [n for n, ok in parts if not ok]
    return (not bad), "ok" if not bad else "x".join(bad)


TAG = 0x2B706C79
GETTER = 0x6F248010
PVT = 0x6F9716F4  # CPlayerWar3 primary vtable
GVT = 0x6F9716E4  # InstanceGenerator<CPlayerWar3> vtable (COL at 0x6f9716e0)
SLOT = 0x6FBB82BC  # Agile manager pointer slot (UAGILE_DATA)
FILL = 0x6F1CA1E0  # CGameWar3 fill body
FILL_R1 = (0x6F1CA1E0, 0x6F1CA264)  # inclusive, REA range 1
FILL_R2 = (0x6F1CA270, 0x6F1CA6DB)  # inclusive, REA range 2

RAW = {}
for p in (RAW_EV65A, RAW_EV65B, RAW_EV65C, RAW_EV99A, RAW_EV99B):
    RAW[p] = load_raw(p)
RAW_A, RAW_B, RAW_C, RAW_G, RAW_H = (RAW[p][3] for p in (RAW_EV65A, RAW_EV65B, RAW_EV65C, RAW_EV99A, RAW_EV99B))

# =====================================================================
# A. '+ply' tag
# =====================================================================
check("A1", "Game.dll sha256 pinned", True, EXPECTED_SHA)
check("A2", "tag getter FUN_6f248010 == mov eax,0x2b706c79; ret (BE '+ply' / LE 'ylp+')",
      has(GETTER, "b8796c702bc3") and be(TAG) == "+ply" and le(TAG) == "ylp+"
      and info_len(RAW_A, hex(GETTER)) == 6,
      "%s BE=%r LE=%r" % (rb(GETTER, 6).hex(), be(TAG), le(TAG)))
SITES = [0x6F1B954F, 0x6F1BDD51, 0x6F1BDDAF, 0x6F1BF654, 0x6F1C1445, 0x6F1C1454,
         0x6F1C148A, 0x6F1C9B44, 0x6F1CA3A0, 0x6F1CA40B, 0x6F1CA437, 0x6F210C2F,
         0x6F210CBF, 0x6F24D05F]
c_sites = e8e9(GETTER)
check("A3", "FUN_6f248010 E8/E9 caller census == 14 E8 / 0 E9 sites (exact list)",
      [a for a, _ in c_sites] == SITES and all(k == "E8" for _, k in c_sites),
      " ".join(hex(a) for a, _ in c_sites))
hosts_zb = sorted({resolved(RAW_A, hex(a)) for a in SITES})
hosts_gh = sorted(pick(RAW_A, "procedure_callers", "procedure", hex(GETTER)) or [])
check("A4", "hosts of the 14 sites (Ghidra resolve, address keyed) == Ghidra procedure_callers (10/10)",
      None not in hosts_zb and len(hosts_zb) == 10 and hosts_zb == hosts_gh,
      "zb=%s gh=%s" % (",".join(hosts_zb), ",".join(hosts_gh)))
imm = find_dw(TAG)
check("A5", "imm32 0x2b706c79 image census == 3 .text sites {getter, CPlayerWar3 slot7, stub}; zero data dwords",
      [(n, a) for n, a in imm] == [(".text", 0x6F248011), (".text", 0x6F249131), (".text", 0x6F24B8ED)],
      " ".join("%s:%s" % (n, hex(a)) for n, a in imm))
check("A6", "CPlayerWar3 vt 0x6f9716f4 RTTI .?AVCPlayerWar3@@; slot7 (+0x1c) == FUN_6f249130 == mov eax,0x2b706c79; ret",
      rtti_of_vft(PVT) == ".?AVCPlayerWar3@@" and u32(PVT + 0x1C) == 0x6F249130
      and has(0x6F249130, "b8796c702bc3") and info_len(RAW_A, "0x6f249130") == 6,
      "slot7=%s %s" % (hex(u32(PVT + 0x1C)), rb(0x6F249130, 6).hex()))
check("A7", "is-derived gate FUN_6f02fbf0: cmp edx,'+aga'; cmp ecx,edx; mgr slot; call FUN_6f02fc20 then ret (not a tail jmp)",
      has(0x6F02FBF0, "81fa6167612b") and has(0x6F02FBF8, "3bca") and has(0x6F02FBFF, "8b0dbc82bb6f")
      and e8e9(0x6F02FC20, 0x6F02FBF0, 0x6F02FC0B) == [(0x6F02FC05, "E8")] and has(0x6F02FC0A, "c3"),
      rb(0x6F02FBF0, 0x1B).hex())
check("A8", "parent tag getter FUN_6f0219a0 == mov eax,0x2b773361; ret ('+w3a')",
      has(0x6F0219A0, "b86133772bc3") and be(0x2B773361) == "+w3a", rb(0x6F0219A0, 6).hex())

# =====================================================================
# B. Registration
# =====================================================================
STUB = 0x6F24B8E0
stub_ins = dis_to_ret(STUB, 32)
stub_len, stub_sha = body_of(STUB, stub_ins)
check("B1", "registration stub FUN_6f24b8e0 == 23 B / 6 instr (REA procedure_info length 23)",
      stub_len == 23 and len(stub_ins) == 6 and info_len(RAW_A, hex(STUB)) == 23,
      "bytes=%s sha256=%s" % (rb(STUB, stub_len).hex(), stub_sha))
t_parent = STUB + 0xA + struct.unpack("<i", rb(STUB + 6, 4))[0]
t_reg = STUB + 0x16 + struct.unpack("<i", rb(STUB + 0x12, 4))[0]
check("B2", "stub form: push 0x6fbe47e4 (factory); call FUN_6f0219a0 (parent); mov edx,eax; mov ecx,'+ply'; call FUN_6f0308c0; ret",
      has(STUB, "68e447be6f") and has(STUB + 5, "e8b660ddff") and has(STUB + 0xA, "8bd0")
      and has(STUB + 0xC, "b9796c702b") and has(STUB + 0x11, "e8ca4fdeff") and has(STUB + 0x16, "c3")
      and t_parent == 0x6F0219A0 and t_reg == 0x6F0308C0,
      "rel@+5->%s rel@+0x11->%s" % (hex(t_parent), hex(t_reg)))
check("B3", "stub callers: E8 == {0x6f1c9492} / E9 0; Ghidra callers == {FUN_6f1c9460}; resolve(0x6f1c9492) == FUN_6f1c9460",
      e8e9(STUB) == [(0x6F1C9492, "E8")]
      and (pick(RAW_A, "procedure_callers", "procedure", hex(STUB)) or []) == ["0x6f1c9460"]
      and resolved(RAW_A, "0x6f1c9492") == "0x6f1c9460",
      " ".join(hex(a) + ":" + k for a, k in e8e9(STUB)))
ORCH = 0x6F1C9460
orch_ins = dis(ORCH, 580)
orch_calls = [a for a, hx, mn, ops in orch_ins if mn == "call"]
orch_tail = [ins for ins in orch_ins if ins[0] == ORCH + 575]
raw_e8 = [i for i in range(575) if TEXT_BLOB[ORCH - TEXT_VA + i] == 0xE8]
check("B4", "orchestrator FUN_6f1c9460: 115 stub calls at stride 5 from entry, then jmp FUN_6f2605c0 @+575 (REA length 580); raw 0xE8 byte census = 116 (+436 is a displacement byte, not a call)",
      info_len(RAW_B, hex(ORCH)) == 580 and len(orch_calls) == 115
      and orch_calls == [ORCH + 5 * k for k in range(115)] and 0x32 in [a - ORCH for a in orch_calls]
      and len(orch_tail) == 1 and orch_tail[0][2] == "jmp" and orch_tail[0][3] == "0x6f2605c0"
      and has(ORCH + 575, "e91c6f0900") and len(raw_e8) == 116 and 436 in raw_e8,
      "stub call #%d @%s; raw E8 bytes=%d" % (
          [a - ORCH for a in orch_calls].index(0x32) + 1, hex(ORCH + 0x32), len(raw_e8)))
orch_zb = e8e9(ORCH)
orch_gh = pick(RAW_B, "procedure_callers", "procedure", hex(ORCH)) or []
check("B5", "orchestrator callers: zero-bridge E8 sites == 2 / E9 0; Ghidra procedure_callers == 2 entries (host pairing of the two sites not pinned)",
      len(orch_zb) == 2 and all(k == "E8" for _, k in orch_zb)
      and orch_gh == ["0x6f1c1cb0", "0x6f1ce5d0"],
      " ".join(hex(a) + k for a, k in orch_zb))
check("B6", "FUN_6f0308c0 head: mgr=[0x6fbb82bc]; table object edx=[mgr+0xc]; mask=[edx+0x24] => mgr+0x30 (fill-body field), buckets +0x1c => mgr+0x28",
      has(0x6F0308C7, "8b1dbc82bb6f") and has(0x6F0308E5, "8d530c") and has(0x6F0308EA, "8b4224")
      and 0xC + 0x24 == 0x30 and 0xC + 0x1C == 0x28, rb(0x6F0308C7, 6).hex())
check("B7", "parent tag getter FUN_6f0219a0 E8/E9 sites == 56 / 0 (E-0278 L3 count re-derived)",
      len(e8e9(0x6F0219A0)) == 56 and all(k == "E8" for _, k in e8e9(0x6F0219A0)),
      str(len(e8e9(0x6F0219A0))))

# =====================================================================
# C. Factory: InstanceGenerator<CPlayerWar3>
# =====================================================================
check("C1", "CRT init 0x6f007846: mov [0x6fbe47e4],0x6f9716e4 (vft store)",
      has(0x6F007846, "c705e447be6fe416976f"), rb(0x6F007846, 10).hex())
check("C2", "generator object getter FUN_6f248680 == mov eax,0x6fbe47e4; ret",
      has(0x6F248680, "b8e447be6fc3"), rb(0x6F248680, 6).hex())
check("C3", "vtable 0x6f9716e4 = 3 slots {create FUN_6f246760, destroy FUN_6f241b90, prewarm FUN_6f23f6b0}; +0xc = CPlayerWar3 COL (table ends)",
      [u32(GVT + 4 * k) for k in range(4)] == [0x6F246760, 0x6F241B90, 0x6F23F6B0, 0x6FA780E0]
      and u32(PVT - 4) == 0x6FA780E0,
      " ".join(hex(u32(GVT + 4 * k)) for k in range(4)))
col = u32(GVT - 4)
dc = decode_col(col)
check("C4", "generator RTTI: COL 0x6fa7818c -> TD 0x6fb854f4 .?AV?$InstanceGenerator@VCPlayerWar3@@@@",
      col == 0x6FA7818C and dc is not None and dc[2] == 0x6FB854F4
      and dc[0] == ".?AV?$InstanceGenerator@VCPlayerWar3@@@@", "(%s, TD %#x)" % (dc[0], dc[2]))
check("C5", "create FUN_6f246760: generator getter -> pool alloc FUN_6f04d150(-2,'.?AVCPlayerWar3@@',0) -> ctor FUN_6f2387b0",
      sites(0x6F248680, 0x6F246760, 0x6F2467C8) == [0x6F246786]
      and sites(0x6F04D150, 0x6F246760, 0x6F2467C8) == [0x6F246797]
      and sites(0x6F2387B0, 0x6F246760, 0x6F2467C8) == [0x6F2467B1]
      and has(0x6F24678B, "6afe") and has(0x6F24678D, "68184db86f") and has(0x6F246792, "6a00")
      and has(0x6F246794, "8d4804") and cstr(0x6FB84D18) == ".?AVCPlayerWar3@@",
      "name@0x6fb84d18=%s" % cstr(0x6FB84D18))
check("C6", "destroy FUN_6f241b90: call [vt+4](0) -> generator getter -> pool free FUN_6f04d1f0; ret 4",
      has(0x6F241B9D, "ff5004") and sites(0x6F248680, 0x6F241B90, 0x6F241BB5) == [0x6F241BA5]
      and sites(0x6F04D1F0, 0x6F241B90, 0x6F241BB5) == [0x6F241BAD] and has(0x6F241BB4, "c20400"),
      "ok")
check("C7", "prewarm FUN_6f23f6b0: (1,-2,'.?AVCPlayerWar3@@') -> generator getter -> FUN_6f04d0f0",
      has(0x6F23F6B0, "6a01") and has(0x6F23F6B2, "6afe") and has(0x6F23F6B4, "68184db86f")
      and sites(0x6F248680, 0x6F23F6B0, 0x6F23F6C7) == [0x6F23F6B9]
      and sites(0x6F04D0F0, 0x6F23F6B0, 0x6F23F6C7) == [0x6F23F6C1], "ok")
ctor_head = rb(0x6F2387B0, 0x120)
w_agent = ctor_head.find(bytes.fromhex("c707d00b956f"))
w_player = ctor_head.find(bytes.fromhex("c707f416976f"))
check("C8", "CPlayerWar3 ctor FUN_6f2387b0 vft stores: CAgent vt 0x6f950bd0 then CPlayerWar3 vt 0x6f9716f4 (@0x6f238811); E-0340 supp-6 offsets 61/97 are decimal (imm / store)",
      0 <= w_agent < w_player and 0x6F2387B0 + w_player == 0x6F238811
      and w_agent + 2 == 61 and w_player == 97,
      "agent store @+%#x (imm @+%#x=%d) player store @+%#x=%d" % (w_agent, w_agent + 2, w_agent + 2, w_player, w_player))

# =====================================================================
# D. CGameWar3 fill body FUN_6f1ca1e0
# =====================================================================
rng_a = pick(RAW_A, "procedure_info", "procedure", hex(FILL))
rng_g = pick(RAW_H, "resolve_containing_procedure", "address", "0x6f1ca482")
ranges_a = [(r["start"], r["end"]) for r in rng_a["body"]["ranges"]]
ranges_g = [(r["start"], r["end"]) for r in rng_g["procedure"]["body"]["ranges"]]
check("D1", "fill body ranges (inclusive end): ev65-a procedure_info == ev99-b resolve == [0x6f1ca1e0..0x6f1ca264]+[0x6f1ca270..0x6f1ca6db], 1265 B",
      ranges_a == ranges_g == [("0x6f1ca1e0", "0x6f1ca264"), ("0x6f1ca270", "0x6f1ca6db")]
      and rng_a["length"] == 1265, str(ranges_a))


def body_sites(target):
    return sites(target, FILL_R1[0], FILL_R1[1] + 1) + sites(target, FILL_R2[0], FILL_R2[1] + 1)


SEG1 = (0x6F1CA3A0, 0x6F1CA4B4)
seg1 = rb(SEG1[0], SEG1[1] - SEG1[0])
check("D2", "segment-1 E8 sites [0x6f1ca3a0,0x6f1ca4b4): getter x3 {3a0,40b,437}; hash/ctx/borrow/gate x1 each; no Ordinal_465(0x57) call and no 'push 0x57' byte",
      sites(GETTER, *SEG1) == [0x6F1CA3A0, 0x6F1CA40B, 0x6F1CA437]
      and sites(0x6F17A710, *SEG1) == [0x6F1CA3B4] and sites(0x6F038B20, *SEG1) == [0x6F1CA415]
      and sites(0x6F1012B0, *SEG1) == [0x6F1CA42B] and sites(0x6F02FBF0, *SEG1) == [0x6F1CA449]
      and e8e9(0x6F120622, *SEG1) == [] and seg1.find(b"\x6a\x57") < 0, "ok")
PINS = [
    (0x6F1CA3A0, "e86bdc0700", "call FUN_6f248010            ; tag"),
    (0x6F1CA3A5, "8b0dbc82bb6f", "mov ecx,[0x6fbb82bc]        ; Agile mgr (table root)"),
    (0x6F1CA3AE, "8d4dbc", "lea ecx,[ebp-0x44]"),
    (0x6F1CA3B1, "8945bc", "mov [ebp-0x44],eax           ; key = tag"),
    (0x6F1CA3B4, "e85703fbff", "call FUN_6f17a710            ; hash"),
    (0x6F1CA3BE, "8b4230", "mov eax,[edx+0x30]           ; mask"),
    (0x6F1CA3C1, "83f8ff", "cmp eax,-1                   ; -1 = table not allocated"),
    (0x6F1CA3C6, "23c3", "and eax,ebx"),
    (0x6F1CA3C8, "8d0c40", "lea ecx,[eax+eax*2]          ; *12 bucket stride"),
    (0x6F1CA3CB, "8b4228", "mov eax,[edx+0x28]           ; bucket base"),
    (0x6F1CA3D1, "8b548808", "mov edx,[eax+ecx*4+8]        ; head"),
    (0x6F1CA3E0, "395a04", "cmp [edx+4],ebx              ; node hash"),
    (0x6F1CA3E5, "394218", "cmp [edx+0x18],eax           ; node tag"),
    (0x6F1CA406, "33d2", "xor edx,edx                   ; miss -> node 0"),
    (0x6F1CA408, "ff7270", "push [edx+0x70]              ; domain object ref"),
    (0x6F1CA412, "8d4dc4", "lea ecx,[ebp-0x3c]           ; +agl ctx"),
    (0x6F1CA41A, "6a01", "push 1                       ; borrow arg"),
    (0x6F1CA41C, "ba01000000", "mov edx,1                   ; borrow flag"),
    (0x6F1CA430, "8b5854", "mov ebx,[eax+0x54]           ; borrowed instance"),
    (0x6F1CA442, "ff521c", "call [edx+0x1c]              ; instance vt slot7 (tag)"),
    (0x6F1CA46B, "ff4904", "dec [ecx+4]                  ; release old"),
    (0x6F1CA47F, "ff4304", "inc [ebx+4]                  ; addref new"),
    (0x6F1CA482, "8906", "mov [esi],eax                 ; slot = new"),
    (0x6F1CA488, "ff5078", "call [eax+0x78]              ; instance vt slot30"),
    (0x6F1CA4A1, "8998ac010000", "mov [eax+0x1ac],ebx         ; [[player+0x34]+0x1ac] = i"),
    (0x6F1CA4AB, "3b5f54", "cmp ebx,[edi+0x54]           ; loop bound 16"),
    (0x6F1CA4AE, "0f82ecfeffff", "jb 0x6f1ca3a0               ; loop"),
]
bad = [(hex(a), hx) for a, hx, _ in PINS if not has(a, hx)]
check("D3", "segment-1 station forms: 27 byte pins (Agile lookup inlined + ctx ctor + borrow + gate + refcount swap)",
      not bad, "ok" if not bad else str(bad))
check("D4", "segment-1 touches 0x6fbb82bc exactly once, as a manager-pointer load (mov ecx,[0x6fbb82bc]); never pushed / loaded as key",
      seg1.count(bytes.fromhex("bc82bb6f")) == 1 and has(0x6F1CA3A5, "8b0dbc82bb6f")
      and seg1.find(bytes.fromhex("68bc82bb6f")) < 0 and seg1.find(bytes.fromhex("b9bc82bb6f")) < 0,
      "count=%d" % seg1.count(bytes.fromhex("bc82bb6f")))
CHAN = [(0x6F1CA4EE, "6a00"), (0x6F1CA4F8, "6a01"), (0x6F1CA502, "6a02"), (0x6F1CA50C, "6a03"),
        (0x6F1CA516, "6a04"), (0x6F1CA52B, "6a06"), (0x6F1CA535, "6a07"), (0x6F1CA53E, "6a0f"),
        (0x6F1CA540, "6a00"), (0x6F1CA555, "6a00")]
chan_calls = body_sites(0x6F209B80)
ok, why = conj([
    ("imm", all(has(a, hx) for a, hx in CHAN)),
    ("calls", chan_calls == [0x6F1CA4F2, 0x6F1CA4FC, 0x6F1CA506, 0x6F1CA510, 0x6F1CA51A,
                             0x6F1CA52F, 0x6F1CA539, 0x6F1CA544, 0x6F1CA559]),
    ("ch5", body_sites(0x6F23DD90) == [0x6F1CA525]),
    ("this+94", has(0x6F1CA549, "8b8f94000000")),
    ("bound", has(0x6F1CA5D4, "3b5f54")),
])
check("D5", "segment-2 per-slot census: FUN_6f209b80 x9 {0,1,2,3,4,6,7}(i) + (0,0xf) on [player+0x38] + (0,i) on [[this+0x94]+0x38]; slot 5 via FUN_6f23dd90(player,i)",
      ok, "%s calls=%d" % (why, len(chan_calls)))
LK = 0x6F0219F0
lk_ins = dis(LK, 97)
ok, why = conj([
    ("mgr", has(0x6F0219FC, "8b3dbc82bb6f")), ("mask", has(0x6F021A09, "8b4730")),
    ("cmp-1", has(0x6F021A0C, "83f8ff")), ("and", has(0x6F021A11, "23c6")),
    ("x3", has(0x6F021A13, "8d0c40")), ("base", has(0x6F021A16, "8b4728")),
    ("n+4", has(0x6F021A26, "397104")), ("n+18", has(0x6F021A2B, "394118")),
    ("push57", has(0x6F021A3A, "6a57")), ("call465", sites(0x6F120622, LK, LK + 97) == [0x6F021A3C]),
    ("43", len(lk_ins) == 43), ("lastret", lk_ins[-1][2] == "ret"), ("rea97", info_len(RAW_A, hex(LK)) == 97),
])
check("D6", "non-inlined lookup FUN_6f0219f0: same fields (mgr+0x30 mask / mgr+0x28 base / node +4,+0x18); miss => push 0x57 + call Ordinal_465 (0x6f120622)",
      ok, "%s instr=%d" % (why, len(lk_ins)))

# =====================================================================
# E. Primitive bodies
# =====================================================================
h_ins = dis_to_ret(0x6F17A710)
h_len, h_sha = body_of(0x6F17A710, h_ins)
ok, why = conj([
    ("31", len(h_ins) == 31), ("77", h_len == 77), ("ret0", h_ins[-1][2] == "ret" and h_ins[-1][1] == "c3"),
    ("seed1", has(0x6F17A714, "beed7fed7f")), ("seed2", has(0x6F17A71A, "bfeeeeeeee")),
    ("lut1", has(0x6F17A735, "8b0c8d2044966f")), ("lut2", has(0x6F17A73C, "2b0c852044966f")),
    ("rea77", info_len(RAW_A, "0x6f17a710") == 77),
])
check("E1", "FUN_6f17a710 (HASHKEY_4CC::Hash) == 31 instr / 77 B / RET 0; seeds 0x7fed7fed,0xeeeeeeee; LUT reads @0x6f17a735/0x6f17a73c (REA length 77)",
      ok, "%s sha256=%s" % (why, h_sha))
lut = rb(0x6F964420, 64)
lut_sha = hashlib.sha256(lut).hexdigest()
check("E2", "LUT 0x6f964420 (16 x u32) sha256 == 1d98b650...38a1f (E-0333 pin)",
      lut_sha == "1d98b6505dac9f4ff4d68980f1d923e2256493807a85164fecef88c0f2a38a1f", lut_sha)
LUT = list(struct.unpack("<16I", lut))


def hash4cc(k):
    esi = 0x7FED7FED
    edi = 0xEEEEEEEE
    while k:
        b = k & 0xFF
        esi = ((esi + edi) ^ (LUT[b >> 4] - LUT[b & 0xF])) & 0xFFFFFFFF
        edi = (esi + 3 + ((edi << 5) & 0xFFFFFFFF) + b + edi) & 0xFFFFFFFF
        k >>= 8
    return esi


VECS = [(0xA526B637, 0x68666F6F), (0xFB0C865B, 0x4870616C), (0xE9F5C761, 0x65777370),
        (0x48E5D3DF, 0x7561636F), (0x3D6B4DB1, 0x4162676D)]
vec_ok = all(hash4cc(k) == v for v, k in VECS) and hash4cc(0) == 0x7FED7FED
hply = hash4cc(TAG)
check("E3", "bit-level hash model == six E-0257 vectors (5 + zero key); derived hash4cc(0x2b706c79) = 0x81c23bfd (model-derived, not emulated)",
      vec_ok and hply == 0x81C23BFD, "vectors ok=%s ply=%#x" % (vec_ok, hply))
c_ins = dis_to_ret(0x6F038B20)
c_len, c_sha = body_of(0x6F038B20, c_ins)
ok, why = conj([
    ("26", len(c_ins) == 26), ("96", c_len == 96),
    ("+0", has(0x6F038B38, "c7076c67612b")), ("+8", has(0x6F038B3E, "c7470800000000")),
    ("+28", has(0x6F038B6C, "c74728ffffffff")), ("+24", has(0x6F038B73, "c74724ffffffff")),
    ("ret4", has(0x6F038B7D, "c20400")), ("a60", sites(0x6F038A60, 0x6F038B20, 0x6F038B80) == [0x6F038B30]),
    ("rea96", info_len(RAW_A, "0x6f038b20") == 96),
])
check("E4", "FUN_6f038b20 (+agl ctx ctor) == 26 instr / 96 B / ret 4; {+0='lga+',+4=tag,+8=0,+0xc=FUN_6f038a60,+0x10=param,+0x24/+0x28=-1} (REA length 96)",
      ok, "%s sha256=%s" % (why, c_sha))
b_ins = dis_to_ret(0x6F1012B0)
b_len, b_sha = body_of(0x6F1012B0, b_ins)
ok, why = conj([
    ("30", len(b_ins) == 30), ("59", b_len == 59), ("ipse", has(0x6F1012B3, "a1b05fbc6f")),
    ("+10", has(0x6F1012BE, "8b4010")), ("call", has(0x6F1012C4, "ffd0")),
    ("vt3", has(0x6F1012D1, "ff520c")), ("vt17", has(0x6F1012DF, "ff5044")),
    ("ret4", has(0x6F1012E8, "c20400")), ("rea59", info_len(RAW_A, "0x6f1012b0") == 59),
])
check("E5", "FUN_6f1012b0 (borrow) == 30 instr / 59 B / ret 4; [0x6fbc5fb0]+0x10 resolver; EDX!=0 -> vt+0xc; arg!=0 -> vt+0x44; returns q (REA length 59)",
      ok, "%s sha256=%s" % (why, b_sha))

# =====================================================================
# F. Agile pointer slot 0x6fbb82bc
# =====================================================================
pat = struct.pack("<I", SLOT)
occ = []
p = 0
while True:
    k = TEXT_BLOB.find(pat, p)
    if k < 0:
        break
    occ.append(k)
    p = k + 1
MODRM = (0x0D, 0x15, 0x1D, 0x25, 0x2D, 0x35, 0x3D)
n_a1 = sum(1 for k in occ if TEXT_BLOB[k - 1] == 0xA1)
n_8b = sum(1 for k in occ if TEXT_BLOB[k - 1] in MODRM and TEXT_BLOB[k - 2] == 0x8B)
n_a3 = [TEXT_VA + k - 1 for k in occ if TEXT_BLOB[k - 1] == 0xA3]
n_c7 = [TEXT_VA + k - 2 for k in occ if TEXT_BLOB[k - 1] == 0x05 and TEXT_BLOB[k - 2] == 0xC7]
check("F1", "slot 0x6fbb82bc .text dword occurrences == 239 = 237 reads (172 A1 + 65 8B/r) + 2 writes (1 A3 + 1 C7 05) (E-0250 fact Z re-derived)",
      len(occ) == 239 and n_a1 == 172 and n_8b == 65 and len(n_a3) == 1 and len(n_c7) == 1
      and n_a1 + n_8b + len(n_a3) + len(n_c7) == 239,
      "total=%d a1=%d 8b=%d a3=%d c705=%d" % (len(occ), n_a1, n_8b, len(n_a3), len(n_c7)))
w1 = n_a3[0] if n_a3 else 0
w2 = n_c7[0] if n_c7 else 0
check("F2", "write stations == 2: 0x6f02fb67 (mov [slot],eax) in ctor FUN_6f02fb10; 0x6f02f200 (mov [slot],0) in dtor FUN_6f02f1f0 (Ghidra resolve, ev65-b)",
      w1 == 0x6F02FB67 and w2 == 0x6F02F200
      and resolved(RAW_B, hex(w1)) == "0x6f02fb10" and resolved(RAW_B, hex(w2)) == "0x6f02f1f0"
      and has(w2, "c705bc82bb6f00000000"), "%s %s" % (hex(w1), hex(w2)))
ok, why = conj([
    ("0x8c", has(0x6F02FB41, "688c000000")), ("src", cstr(0x6F952328) == "Agile.cpp"),
    ("line", has(0x6F02FB3A, "6a5a")), ("ord401", sites(0x6F120628, 0x6F02FB10, 0x6F02FBDD) == [0x6F02FB46]),
    ("ctor", sites(0x6F02CF00, 0x6F02FB10, 0x6F02FBDD) == [0x6F02FB5E]),
    ("+4", has(0x6F02FB6C, "897004")), ("+8", has(0x6F02FB7B, "c7400801000000")),
    ("dtor", has(0x6F02F1F0, "8b0dbc82bb6f") and has(0x6F02F1FC, "6a01") and has(0x6F02F1FE, "ff10")
     and has(0x6F02F20A, "c3")),
    ("rea", info_len(RAW_B, "0x6f02fb10") == 205 and info_len(RAW_B, "0x6f02f1f0") == 27),
])
check("F3", "ctor FUN_6f02fb10: Ordinal_401(0x8c,'Agile.cpp',0x5a,0) -> FUN_6f02cf00 -> store; [mgr+4]=this; [mgr+8]=1; dtor FUN_6f02f1f0: call [vt](1) then clear",
      ok, "%s src=%s" % (why, cstr(0x6F952328)))

# =====================================================================
# G. In-library raw re-parse (EV99 fact-1 source) + fill-body callers
# =====================================================================
ok, why = conj([(p.split("-")[-2], RAW[p][0] == sha and RAW[p][2] == 0 and RAW[p][1] == n)
                for p, (sha, n) in EXPECTED_RAW.items()])
check("G1", "raw sha256 pins: ev65-a / ev65-b / ev65-c / ev99-a / ev99-b; zero isError; results 26 / 7 / 7 / 9 / 17",
      ok, why)
pc = ""
for t, a, nr in RAW_G:
    if t == "batch_decompile":
        for it in (nr or {}).get("items") or []:
            if it.get("address", "").lower() == "0x6f1ca1e0":
                pc = it.get("pseudocode", "")
ANCHORS = ["iVar8 = DAT_6fbb82bc;", "uVar10 = FUN_6f17a710();",
           "*(uint *)(iVar8 + 0x30) != 0xffffffff", "*(uint *)(iVar8 + 0x30) & uVar10",
           "*(int *)(iVar9 + 0x18) == iVar5", "*(undefined4 *)(iVar9 + 0x70);",
           "FUN_6f038b20(uVar4);", "FUN_6f1012b0(1);", "*(int **)(iVar8 + 0x54);",
           "FUN_6f02fbf0();", "(code **)(*(int *)*piVar12 + 0x78))();"]
miss = [s for s in ANCHORS if s not in pc]
check("G2", "EV99 raw pseudocode of FUN_6f1ca1e0 carries the 11 anchors (manager load / hash / mask / node tag / node+0x70 / ctx / borrow / +0x54 / gate / vt+0x78)",
      pc != "" and not miss, "ok" if not miss else str(miss))
FILL_SITES = [0x6F1C60BE, 0x6F1C623E, 0x6F2813EE, 0x6F2830B9, 0x6F2C3266]
fill_hosts = sorted({resolved(RAW_C, hex(a)) for a in FILL_SITES})
callers_g = sorted(pick(RAW_G, "procedure_callers", "procedure", hex(FILL)) or [])
ok, why = conj([
    ("zb5", e8e9(FILL) == [(a, "E8") for a in FILL_SITES]),
    ("hosts4", fill_hosts == ["0x6f1c60a0", "0x6f281330", "0x6f282fc0", "0x6f2c3160"]),
    ("pair", [resolved(RAW_C, hex(a)) for a in FILL_SITES] == ["0x6f1c60a0", "0x6f1c60a0", "0x6f281330", "0x6f282fc0", "0x6f2c3160"]),
    ("gh4", callers_g == fill_hosts),
])
check("G3", "FUN_6f1ca1e0 callers: zero-bridge E8 == 5 sites / 4 hosts == Ghidra procedure_callers (4); FUN_6f1c60a0 holds TWO sites {0x6f1c60be, 0x6f1c623e}",
      ok, "%s sites=%s" % (why, " ".join(hex(a) for a in FILL_SITES)))
ok, why = conj([
    ("je1", has(0x6F1C614B, "0f84eb000000")), ("je2", has(0x6F1C615E, "0f84d8000000")),
    ("je3", has(0x6F1C61C7, "7473")), ("ret", has(0x6F1C6239, "c21000")),
    ("mov", has(0x6F1C623C, "8bce")), ("call", has(0x6F1C623E, "e89d3f0000")),
    ("ret2", has(0x6F1C6254, "c21000")),
    ("body", [(r["start"], r["end"]) for r in pick(RAW_C, "procedure_info", "procedure", "0x6f1c60a0")["body"]["ranges"]]
     == [("0x6f1c60a0", "0x6f1c6256")]),
])
check("G4", "second site = shared tail block of FUN_6f1c60a0 @0x6f1c623c: after 'ret 0x10' epilogue; mov ecx,esi; call FUN_6f1ca1e0; reached by je x3 {0x6f1c614b,0x6f1c615e,0x6f1c61c7}",
      ok, why)

# ---------------------------------------------------------------------
lines = []
lines.append("OBJDATA-EV reconciliation probe summary (zero-bridge static + in-repo REA raw re-parse)")
lines.append("window: OBJDATA-EV, battle ledger, 2026-12-14; reconciliation window, nothing re-registered")
lines.append("target: Game.dll sha256 " + EXPECTED_SHA)
lines.append("channels: PE section map + capstone linear disassembly + raw byte windows + dword census;")
lines.append("          second channel = REA raw ev65-a (26 calls) / ev65-b (7 calls) / ev65-c (7 calls) / ev99-a (9) / ev99-b (17), zero isError")
lines.append("scope: render ledger R100 leftover 1 + R102 leftover 2 ('ylp+' key source / FUN_6f038b20 / FUN_6f1012b0)")
lines.append("library carriers: E-0250 fact Z / E-0239 facts 1,2,5,6 / E-0257 supp 7 / E-0278 L3,L5 / E-0319 supp 5 /")
lines.append("                  E-0328 / E-0223 RENDER-EV-99 fact 1 / E-0340 supp 6,28")
lines.append("")
npass = sum(1 for _, ok, _, _ in RESULTS if ok)
lines.append("checks: %d/%d PASS" % (npass, len(RESULTS)))
lines.append("")
sections = [
    ("A", "'+ply' tag 0x2b706c79 (BE reading; LE bytes 'ylp+'): getter, caller census dual channel, imm32 census, class self-tag"),
    ("B", "registration: stub FUN_6f24b8e0 (factory 0x6fbe47e4, parent '+w3a'), orchestrator FUN_6f1c9460, table base mgr+0xc"),
    ("C", "factory InstanceGenerator<CPlayerWar3>: object slot, vtable, RTTI, create/destroy/prewarm, ctor vft stores"),
    ("D", "CGameWar3 fill body FUN_6f1ca1e0: segment-1 station forms, segment-2 channel census, lookup vs inlined lookup"),
    ("E", "primitive bodies FUN_6f17a710 / FUN_6f038b20 / FUN_6f1012b0 + bit-level hash model vs E-0257 vectors"),
    ("F", "Agile pointer slot 0x6fbb82bc: 239 occurrences (237 read / 2 write), ctor FUN_6f02fb10 / dtor FUN_6f02f1f0"),
    ("G", "in-library raw re-parse: raw sha256 pins + FUN_6f1ca1e0 pseudocode anchors + callers 5 sites / 4 hosts"),
]
for sec, title in sections:
    lines.append("===== %s. %s =====" % (sec, title))
    for cid, ok, desc, detail in RESULTS:
        if cid.startswith(sec):
            lines.append("[%s] %s %s%s" % (cid, "PASS" if ok else "FAIL", desc,
                                          ("  [%s]" % detail) if detail else ""))
    lines.append("")
lines.append("===== H. station-form table: fill body segment 1 [0x6f1ca3a0,0x6f1ca4b4) =====")
for a, hx, note in PINS:
    lines.append("  0x%x: %-14s %s" % (a, hx, note.strip()))
lines.append("")
lines.append("===== I. segment-2 per-slot call census (immediates as pushed) =====")
lines.append("  FUN_6f209b80(sub=[player+0x38], ch, i): ch = 0 1 2 3 4 6 7   (ch 5 replaced by FUN_6f23dd90(player,i))")
lines.append("  FUN_6f209b80(sub=[player+0x38], 0, 0xf); FUN_6f209b80([this+0x94]+0x38 obj, 0, i)")
lines.append("  bound: cmp ebx,[edi+0x54] @0x6f1ca5d4 (jb)  == 16 (capacity set by ctor FUN_6f1bab90)")
lines.append("")
lines.append("===== J. reconciliation reading (errata candidates against EV99 fact-1 prose; originals not edited) =====")
lines.append("  J1 '[0x6fbb82bc] builds the lookup key' -> wrong: the global is the Agile manager pointer (table root);")
lines.append("     the key is the tag returned by FUN_6f248010 (A2/A6/D3/D4/G2; E-0250 fact Z, E-0278 L5).")
lines.append("  J2 'FUN_6f038b20/FUN_6f1012b0 take item 1' -> wrong: ctx ctor + borrow primitive; EDX=1 selects")
lines.append("     q->vt[3], the stack arg 1 selects q->vt[17]; the borrowed instance is [q+0x54] (E4/E5).")
lines.append("  J3 tag spelling 'ylp+' is the LE byte order; library convention (BE reading) spells it '+ply' = player")
lines.append("     type of the Agile registry, parent '+w3a' (E-0319 supp 5 / E-0278 L3 / E-0328).")
lines.append("  J4 domain attribution: not the object-data domain; it is the Agile type-registry domain (E-0239 / E-0278).")
lines.append("  J5 segment-2 prose 'FUN_6f209b80(sub,0,i) + (sub,1,i) dual channel' is a subset: 9 calls per slot (I.).")
lines.append("  J6 'callers == {0x6f1c60a0, ...} (REA 1:1)' is function level (4 hosts); site level is 5 E8 sites,")
lines.append("     FUN_6f1c60a0 holding two (0x6f1c60be and shared tail block 0x6f1c623e) (G3/G4).")
lines.append("  J7 (wording only) FUN_6f02fbf0 ends in 'call FUN_6f02fc20; ret', not a tail jmp (A7).")
lines.append("")
lines.append("===== K. derived values =====")
lines.append("  hash4cc(0x2b706c79) = %#x  (bit-level model; six E-0257 vectors reproduced; not emulated)" % hply)
lines.append("  sha256 stub[0x6f24b8e0,+23]  = %s" % stub_sha)
lines.append("  sha256 FUN_6f17a710[+77]    = %s" % h_sha)
lines.append("  sha256 FUN_6f038b20[+96]    = %s" % c_sha)
lines.append("  sha256 FUN_6f1012b0[+59]    = %s" % b_sha)
for p in (RAW_EV65A, RAW_EV65B, RAW_EV65C, RAW_EV99A, RAW_EV99B):
    parts = p.split("/")[-1].split("-")
    lines.append("  raw sha256 %s-%s = %s" % (parts[2], parts[3], RAW[p][0]))
lines.append("")
summary_text = "\n".join(lines) + "\n"

if "--write" in sys.argv:
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write(summary_text)
    print(f"wrote {SUMMARY}")
    print(f"sha256={hashlib.sha256(summary_text.encode('utf-8')).hexdigest()}")
    print(f"checks: {npass}/{len(RESULTS)} PASS")
    for cid, ok, desc, detail in RESULTS:
        if not ok:
            print(f"FAIL {cid} {desc} [{detail}]")
    sys.exit(0 if npass == len(RESULTS) else 1)
elif "--check" in sys.argv:
    cur = open(SUMMARY, "r", encoding="utf-8", newline="").read()
    if cur == summary_text:
        print(f"CHECK OK sha256={hashlib.sha256(summary_text.encode('utf-8')).hexdigest()}")
        sys.exit(0)
    print("CHECK MISMATCH")
    for a, b in zip(cur.splitlines(), summary_text.splitlines()):
        if a != b:
            print("  disk:", a)
            print("  calc:", b)
            break
    sys.exit(1)
else:
    print(summary_text)
    print(f"checks: {npass}/{len(RESULTS)} PASS")
    for cid, ok, desc, detail in RESULTS:
        if not ok:
            print(f"FAIL {cid} {desc} [{detail}]")
    sys.exit(0 if npass == len(RESULTS) else 1)
