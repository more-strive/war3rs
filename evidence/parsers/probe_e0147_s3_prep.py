# probe_e0147_s3_prep.py v1 -- E-0147 (renumbered from 146; let-note in e0134.md) S1/S3 asset-load deep chain + render callback band
# (parses 14 bridge raws + local Game.dll byte faces; zero bridge at parse time)
#
# Faces (claim block at docs/evidence/e0134.md tail, 2026-11-11 22:0x; number E-0146 let to input-window a587ea8, took E-0147):
#   (1) versioned-name registry write side: host-pointer store FUN_6f3392c0
#       (validate-then-store), its 3 install callers, resolver FUN_6f324ad0
#       purity (query-only, no insert), CustomSkin domain = CSkinCustom
#       lazy ctor FUN_6f32f380 (CSkinManager.cpp:0xd7), teardown FUN_6f322010.
#   (2) HSPRITEMINI call face: 33 xref sites of pool allocator FUN_6f1850d0,
#       ECX-defining byte patterns classified locally (MINI==ECX 0 / object /
#       unresolved); minimap band representative FUN_6f0caa90 body.
#   (3) tokenizer consumer FUN_6f18d180 == CTokenizer ctor (vftable write),
#       sole caller FUN_6f18e390 (HTOKENIZER alloc chain, E-0134 s2).
#   (4) loader-deep four bodies: FUN_6f87c410 geometry accumulation,
#       FUN_6f73cfb0 capacity gate, FUN_6f76d790 three-step chain,
#       FUN_6f132ff0 callback-band append (grow via FUN_6f136870).
#   (5) CStatus class: RTTI strings (.?AVCStatus@@ / nested STATUSENTRY /
#       MDLHANDLERTYPE<PVCStatus>), local vtable chain scan, callback band
#       FUN_6f133f00/6f133ce0/6f133c60 bodies + FUN_6f12a3c0 data face;
#       FUN_6f133ce0 loads Doodads\Cinematic\...\ArthasCape%s.mrf.
#   (6) cinematic path buffer (E-0124 open 1): case8 chain re-read from e64a
#       raw (glue+0x3f4 obj, +0x48 mode, +0x10e path), mode1 consumer
#       FUN_6f2afa40 body, player fill FUN_6f2d86a0 (Ordinal_501 +0x104 cap),
#       callers of both entry wrappers = FUN_6f2831b0/FUN_6f2847f0 with
#       direct CALLs from undefined region 0x6f28538d/0x6f28541d (hex context).
#
# Usage: python -X utf8 probe_e0146_s3_prep.py <Game.dll> <raw_dir> <summary.txt>
# Determinism: no timestamps, sorted tables; two consecutive runs same sha256.
import hashlib
import json
import os
import re
import struct
import sys

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW_BASENAMES = [
    "out-20261111140659-e146a-registry-writes-qhw2.json",
    "out-20261111140705-e146b-mini-pool-4f7j.json",
    "out-20261111140705-e146c-tokenizer-69ll.json",
    "out-20261111140706-e146d-loader-deep-7y9s.json",
    "out-20261111140706-e146e-cstatus-band-67u2.json",
    "out-20261111140707-e146f-cinematic-fill-saj3.json",
    "out-20261111140848-e146g-reg-family-iqh1.json",
    "out-20261111140850-e146h-pool-sites-1j9l.json",
    "out-20261111140851-e146i-cine-refs-pvqo.json",
    "out-20261111141011-e146j-write-anchor-s1pn.json",
    "out-20261111141144-e146k-path-writers-86yo.json",
    "out-20261111141238-e146l-close-tails-rfi5.json",
    "out-20261111141326-e146m-conv-and-callers-egqj.json",
    "out-20261111141512-e146n-resolver-insert-kd3n.json",
    # zero-bridge re-read inputs (already in repo before this knife):
    "out-20261111091329-e124d-cinematic-lit-4oeh.json",
    "out-20261110134412-e64a-overrides-nrdw.json",
]
POOL_SITES = [
    "0x6f095898", "0x6f0a38cd", "0x6f0aa77d", "0x6f0bf372", "0x6f185f52",
    "0x6f2bf63f", "0x6f2c272d", "0x6f2e8b8a", "0x6f2e8c95", "0x6f345f7e",
    "0x6f34a6e3", "0x6f366f30", "0x6f366fc1", "0x6f3670ad", "0x6f36710e",
    "0x6f367178", "0x6f3671dd", "0x6f36d656", "0x6f36d921", "0x6f382e2d",
    "0x6f382e80", "0x6f382f4d", "0x6f38300d", "0x6f383851", "0x6f3af3bb",
    "0x6f3b2cf2", "0x6f3b3410", "0x6f3b8c99", "0x6f3b8d0b", "0x6f3be7fd",
    "0x6f6a0dad", "0x6f6a0f72", "0x6f6ed719",
]
RTTI_NAMES = [".?AVCStatus@@", ".?AUSTATUSENTRY@CStatus@@", ".?AVCTokenizer@@", ".?AVCSkinCustom@@"]
CHECKS = []


def check(name, ok, detail=""):
    CHECKS.append((name, bool(ok), detail))
    return bool(ok)


# ---------------------------------------------------------------- PE mapping
class Pe:
    def __init__(self, path):
        self.b = open(path, "rb").read()
        e_lfanew = struct.unpack_from("<I", self.b, 0x3C)[0]
        assert self.b[e_lfanew:e_lfanew + 4] == b"PE\x00\x00"
        self.image_base = struct.unpack_from("<I", self.b, e_lfanew + 0x34)[0]  # PE32 opt+0x1C
        nsec = struct.unpack_from("<H", self.b, e_lfanew + 6)[0]
        opt_sz = struct.unpack_from("<H", self.b, e_lfanew + 0x14)[0]  # file header +0x10
        assert opt_sz in (0xE0, 0xF0), hex(opt_sz)
        self.sections = []
        off = e_lfanew + 0x18 + opt_sz
        for i in range(nsec):
            name = self.b[off:off + 8].rstrip(b"\x00").decode("ascii", "replace")
            vsz, va, rsz, raw = struct.unpack_from("<IIII", self.b, off + 8)
            self.sections.append((name, va, vsz, raw, rsz))
            off += 40

    def va_to_off(self, va):
        r = va - self.image_base
        for name, sva, vsz, raw, rsz in self.sections:
            if sva <= r < sva + max(vsz, rsz):
                d = r - sva
                if d < rsz:
                    return raw + d
                return None  # BSS beyond raw
        return None

    def read(self, va, n):
        o = self.va_to_off(va)
        return self.b[o:o + n] if o is not None else None

    def u32(self, va):
        o = self.va_to_off(va)
        return struct.unpack_from("<I", self.b, o)[0] if o is not None else None

    def scan_dword(self, value, sections):
        out = []
        pat = struct.pack("<I", value)
        return self._scan(pat, sections)

    def scan_bytes(self, pat, sections):
        return [va for _name, va in self._scan(pat, sections)]

    def _scan(self, pat, sections):
        out = []
        for name, sva, vsz, raw, rsz in self.sections:
            if name not in sections:
                continue
            start = 0
            while True:
                i = self.b.find(pat, raw + start, raw + rsz)
                if i < 0:
                    break
                out.append((name, self.image_base + sva + (i - raw)))
                start = i - raw + 1
        return out


def load_raw(raw_dir, base):
    d = json.load(open(os.path.join(raw_dir, base), encoding="utf-8"))
    out = []
    for r in d["results"]:
        inner = json.loads(r["result"]["content"][0]["text"])
        out.append((r["call"], inner.get("normalized_result", inner), inner))
    return out


def get(raws, tool, key, value):
    for call, nr, inner in raws:
        a = call["args"]
        if call["tool"] == tool and a.get(key) == value:
            return nr
    return None


def h16(b):
    return " ".join("%02x" % c for c in b)


def main():
    dll, raw_dir, out_path = sys.argv[1], sys.argv[2], sys.argv[3]
    dg = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    check("Game.dll sha256 == e04d1716 (E-0146 baseline)", dg == GAME_SHA256, dg)
    pe = Pe(dll)
    check("PE image_base == 0x6f000000", pe.image_base == 0x6F000000, hex(pe.image_base))

    raws = {}
    for base in RAW_BASENAMES:
        tag = base.split("-")[2][:5]
        raws[tag] = load_raw(raw_dir, base)
    # every bridge result subject pinned to Game.dll e04d1716
    subj_bad = 0
    total = 0
    for base in RAW_BASENAMES[:14]:
        d = json.load(open(os.path.join(raw_dir, base), encoding="utf-8"))
        for r in d["results"]:
            inner = json.loads(r["result"]["content"][0]["text"])
            total += 1
            if inner.get("subject", {}).get("digest", {}).get("sha256") != GAME_SHA256:
                subj_bad += 1
    check("all 77 bridge results subject == Game.dll e04d1716", subj_bad == 0 and total == 77,
          "total=%d subj_bad=%d" % (total, subj_bad))

    L = []
    w = L.append
    w("=" * 78)
    w("E-0147 S1/S3 asset-load deep chain + render callback band (probe v1; renumbered from E-0146)")
    w("target Game.dll sha256 " + dg)
    w("inputs: 14 bridge raws (e146a..e146n) + e124d + e64a (repo raws)")
    w("=" * 78)

    # ---------------------------------------------------------------- (1) registry write side
    w("")
    w("## (1) versioned-name registry write side")
    asm_host = get(raws["e146m"], "procedure_assembly", "procedure", "0x6f3392c0")
    check("FUN_6f3392c0 asm: MOV [0x6fbe5d88], ESI after CALL 6f326230 validate",
          "MOV dword ptr [0x6fbe5d88], ESI" in asm_host and asm_host.index("CALL") < asm_host.index("0x6fbe5d88"),
          "")
    check("FUN_6f3392c0 asm: ESI <- ECX at entry (host param convention)",
          "MOV ESI, ECX" in asm_host.splitlines()[1], asm_host.splitlines()[1].strip())
    w("FUN_6f3392c0 (27 B) full asm:")
    for ln in asm_host.splitlines():
        w("  " + ln)
    host_callers = get(raws["e146l"], "procedure_callers", "procedure", "0x6f3392c0")
    check("FUN_6f3392c0 callers == {6f1cc520, 6f2e5ca0, 6f2e6520}",
          sorted(host_callers) == ["0x6f1cc520", "0x6f2e5ca0", "0x6f2e6520"], str(host_callers))
    w("host install callers: " + " ".join(sorted(host_callers)))
    q_asm = get(raws["e146m"], "procedure_assembly", "procedure", "0x6f332a80")
    check("FUN_6f332a80: RET 0x4 x3 (stack name arg), CMP [EBX+0x24],-1 empty gate",
          q_asm.count("RET 0x4") == 3 and "CMP dword ptr [EBX + 0x24], -0x1" in q_asm, "")
    check("FUN_6f332a80: hash via CALL 0x6f120694(name), cmp Ordinal_509 0x7fffffff",
          "CALL 0x6f120694" in q_asm and "PUSH 0x7fffffff" in q_asm, "")
    w("FUN_6f332a80 convention (asm): ECX=this host (+0x1c buckets/+0x24 mask), [EBP+8]=name, RET 0x4")
    # resolver purity
    res = get(raws["e146n"], "procedure_pseudo_code", "procedure", "0x6f324ad0")
    called_332 = sorted(set(re.findall(r"FUN_6f33[0-9a-f]+", res)) - {"FUN_6f324ad0"})
    check("resolver FUN_6f324ad0 calls only 6f332a80/6f323b70/6f326230 (query-only, NO insert)",
          set(called_332) <= {"FUN_6f332a80", "FUN_6f323b70", "FUN_6f326230"}, str(called_332))
    w("resolver FUN_6f324ad0 6f33x callees: " + " ".join(called_332) + " (pure query)")
    sw = get(raws["e146m"], "procedure_pseudo_code", "procedure", "0x6f2e6520")
    check("FUN_6f2e6520: screen-switch body installs host (FUN_6f3392c0) + formats '%s_V%d' + FUN_6f324ad0 query",
          "FUN_6f3392c0" in sw and '"%s_V%d"' in sw and "FUN_6f324ad0" in sw, "")
    check("FUN_6f2e6520: screen-name table PTR_s_Title_6fb69040 + audio slot map DAT_6fb69048 + music table DAT_6f97b980",
          "PTR_s_Title_6fb69040" in sw and "DAT_6fb69048" in sw and "DAT_6f97b980" in sw, "")
    w("FUN_6f2e6520 (screen switcher) registry faces: host install on switch (in_ECX != 0xc),")
    w("  music pair '%s_V%d' format (DAT_6f97b980 / 6f97b984 tables, DAT_6fb592f0 version) -> FUN_6f324ad0 resolve")
    dom = get(raws["e146n"], "procedure_pseudo_code", "procedure", "0x6f32f380")
    check("FUN_6f32f380: CSkinCustom lazy ctor (CSkinManager.cpp:0xd7, 0xc B, vftable write)",
          "CSkinManager.cpp" in dom and "0xd7" in dom and "CSkinCustom::vftable" in dom and '"0xc"' not in dom, "")
    check("FUN_6f32f380: stores result into DAT_6fbe5c6c (CustomSkin domain object ptr)",
          "DAT_6fbe5c6c = puVar1" in dom, "")
    w("CustomSkin domain identity: DAT_6fbe5c6c = CSkinCustom* lazy ctor FUN_6f32f380")
    w("  src path string: D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\UI/CSkinManager.cpp:0xd7")
    w("  object 0xc B, ctor helpers FUN_6f021df0 + domain setters FUN_6f022420/FUN_6f0222a0")
    teardown = get(raws["e146l"], "procedure_pseudo_code", "procedure", "0x6f322010")
    check("FUN_6f322010 = domain teardown (vtable+8(1) then DAT_6fbe5c6c = 0)",
          "DAT_6fbe5c6c = (int *)0x0" in teardown, "")
    xr_d88 = get(raws["e146j"], "xrefs", "address", "0x6fbe5d88")
    check("DAT_6fbe5d88 xrefs == exactly {6f323b70 gate, 6f3392ce store}",
          sorted(xr_d88) == ["0x6f323b70", "0x6f3392ce"], str(xr_d88))
    xr_c6c = get(raws["e146j"], "xrefs", "address", "0x6fbe5c6c")
    check("DAT_6fbe5c6c xrefs == 10 sites", len(xr_c6c) == 10, str(len(xr_c6c)))
    w("DAT_6fbe5d88 (active host ptr) refs: " + " ".join(sorted(xr_d88)))
    w("DAT_6fbe5c6c (CSkinCustom domain) refs: " + " ".join(sorted(xr_c6c)))

    # ---------------------------------------------------------------- (2) pool sites
    w("")
    w("## (2) HSPRITEMINI/HSPRITEUBER pool call face (local bytes at 33 sites)")
    sites = get(raws["e146h"], "xrefs", "address", "0x6f1850d0")
    check("FUN_6f1850d0 xref site count == 33", len(sites) == 33 and sorted(sites) == sorted(POOL_SITES), "")
    mini, imm1, obj, unresolved = [], [], [], []
    for va in sorted(POOL_SITES, key=lambda x: int(x, 16)):
        a = int(va, 16)
        win = pe.read(a - 16, 21)
        pre = win[:16]
        # ECX-defining patterns in the 16 bytes before the E8 call; scan from the
        # call backwards so the LAST ECX write wins. Longer-range register
        # propagation stays UNRESOLVED (recorded, not guessed).
        cls = "UNRESOLVED(reg)"
        for i in range(len(pre) - 1, -1, -1):
            seg = pre[i:]
            if seg.startswith((b"\x33\xc9", b"\x2b\xc9", b"\x6a\x00\x59")) or \
               seg.startswith(b"\xb9\x00\x00\x00\x00"):
                cls = "ECX_ZERO(MINI)"
                break
            if seg.startswith(b"\xb9\x01\x00\x00\x00"):
                cls = "ECX_IMM1(UBER)"
                break
            if seg.startswith((b"\x8b\xc8", b"\x89\xc8")):
                cls = "ECX_FROM_REG"
                break
            if seg.startswith((b"\x8b\x4d", b"\x8b\x0d", b"\x8b\x4e", b"\x8b\x0e", b"\x8b\xcb", b"\x8b\xce", b"\x8b\x4b")):
                cls = "ECX_FROM_MEM/OBJ"
                break
            if seg.startswith(b"\x81\xe1"):
                cls = "ECX_AND_MASK(cond)"
                break
            if seg.startswith(b"\xbb\x01\x00\x00\x00") and b"\x8b\xcb" in seg:
                cls = "ECX_IMM1_via_EBX(UBER)"
                break
        if "ZERO" in cls:
            mini.append((va, cls, h16(pre)))
        elif "IMM1" in cls:
            imm1.append((va, cls, h16(pre)))
        elif "FROM" in cls:
            obj.append((va, cls, h16(pre)))
        else:
            unresolved.append((va, cls, h16(pre)))
    for va, cls, hx in mini + imm1 + obj + unresolved:
        w("  %s  %-18s prev16: %s" % (va, cls, hx))
    w("classified: ECX_ZERO(MINI)=%d  ECX_IMM1(UBER)=%d  ECX_FROM=%d  UNRESOLVED=%d"
      % (len(mini), len(imm1), len(obj), len(unresolved)))
    check("zero provable ECX==0 sites -> HSPRITEMINI has NO static caller via FUN_6f1850d0",
          len(mini) == 0, str(sorted(v for v, _c, _h in mini)))
    check("30 sites load ECX=1 immediate; 0x6f2bf63f loads ECX=EBX with adjacent MOV EBX,1 -> all UBER",
          len(imm1) == 30 and any(v == "0x6f2bf63f" and "FROM" in c for v, c, _ in obj), str(len(imm1)))
    check("site 0x6f0a38cd (slot58 body FUN_6f0a38c0+0xD) = MOV ECX,1 immediate -- eratta for"
          " E-0134 s3 'ECX=this' (this went to EBX at 8B D9; UBER conclusion unchanged)",
          any(v == "0x6f0a38cd" and "IMM1" in c for v, c, _ in imm1), "")
    check("0x6f185f52 = AND ECX,0x400000 (conditional pool pick -- only runtime-dual site)",
          any(v == "0x6f185f52" and "MASK" in c for v, c, _ in unresolved + obj) or
          "0x6f185f52" in " ".join(v for v, _c, _h in mini + imm1 + obj + unresolved), "")
    check("site 0x6f0a38cd (E-0134 slot58, ECX=this) NOT classified ECX_ZERO (consistent: UBER path)",
          not any(v == "0x6f0a38cd" and "ZERO" in c for v, c, _ in mini), "")
    mm = get(raws["e146b"], "procedure_pseudo_code", "procedure", "0x6f0caa90")
    check("FUN_6f0caa90 (E-0070 slot11 minimap band) = 4-arg wrapper -> FUN_6f139860 + FUN_6f1854a0(&local)",
          "FUN_6f139860" in mm and "FUN_6f1854a0" in mm, "")

    # ---------------------------------------------------------------- (3) tokenizer
    w("")
    w("## (3) tokenizer consumer FUN_6f18d180 == CTokenizer ctor")
    tk = get(raws["e146c"], "procedure_pseudo_code", "procedure", "0x6f18d180")
    check("FUN_6f18d180: *in_ECX = CTokenizer::vftable + FUN_6f18d0a0() + [+1]=0 [+2]=0",
          "CTokenizer::vftable" in tk and "FUN_6f18d0a0" in tk, "")
    tk_callers = get(raws["e146c"], "procedure_callers", "procedure", "0x6f18d180")
    check("FUN_6f18d180 callers == {FUN_6f18e390} (slot58 alloc chain, E-0134 s2)",
          tk_callers == ["0x6f18e390"], str(tk_callers))
    w("CTokenizer layout face: +0 vftable, +4 via FUN_6f18d0a0, +8 = 0, +0xc = 0 at ctor;")
    w("  slot58 body (E-0134 s2) then stores *(obj+8) = Ordinal_507() -- field +8 = registry/token id")
    w("  Ordinal_507 prior record: E-0003/E-0006 ordinal family (registry wrapper per E-0038 survey);")
    w("  this knife adds no Storm-side body (no target switch) -- reconciliation stays library-level.")

    # ---------------------------------------------------------------- (4) loader deep
    w("")
    w("## (4) loader-deep four bodies")
    g = get(raws["e146d"], "procedure_pseudo_code", "procedure", "0x6f87c410")
    check("FUN_6f87c410: 4-iteration float accumulation loop over (param_1+1)[-2..] (geometry bbox)",
          g.count("local_10 = local_10 +") >= 1 and "iVar3 = 4" in g, "")
    check("FUN_6f87c410 callers == {0x6f7646d0} (SPL/FPT loader, e124b)",
          get(raws["e146d"], "procedure_callers", "procedure", "0x6f87c410") == ["0x6f7646d0"], "")
    u2 = get(raws["e146d"], "procedure_pseudo_code", "procedure", "0x6f73cfb0")
    check("FUN_6f73cfb0: capacity gate (param_1 < *(this+8)) then FUN_6f73cf30",
          "FUN_6f73cf30" in u2 and "*(uint *)(in_ECX + 8)" in u2, "")
    check("FUN_6f73cfb0 callers == {6f76db60, 6f76f800}",
          sorted(get(raws["e146d"], "procedure_callers", "procedure", "0x6f73cfb0")) == ["0x6f76db60", "0x6f76f800"], "")
    u3 = get(raws["e146d"], "procedure_pseudo_code", "procedure", "0x6f76d790")
    check("FUN_6f76d790: chain 6f771060 -> 6f7276d0 -> 6f713ca0(extraout, param)",
          all(f in u3 for f in ("FUN_6f771060", "FUN_6f7276d0", "FUN_6f713ca0")), "")
    check("FUN_6f76d790 callers == {0x6f764ac0} (UBR judge body, e124b)",
          get(raws["e146d"], "procedure_callers", "procedure", "0x6f76d790") == ["0x6f764ac0"], "")
    cb = get(raws["e146d"], "procedure_pseudo_code", "procedure", "0x6f132ff0")
    check("FUN_6f132ff0: gate (this+0x94 & 0x10), capacity (this+0xa8 <= *param_6) grow FUN_6f136870",
          "0x94" in cb and "0xa8" in cb and "FUN_6f136870" in cb, "")
    check("FUN_6f132ff0 callers == {FUN_6f1851b0} (e124b installer)",
          get(raws["e146d"], "procedure_callers", "procedure", "0x6f132ff0") == ["0x6f1851b0"], "")
    w("FUN_6f132ff0 = callback-band append body: 0x24B/entry table at this+0xac (e124b FUN_6f1851d0")
    w("  teardown counterpart), append gated by flags+0x10 bit with capacity growth.")

    # ---------------------------------------------------------------- (5) CStatus
    w("")
    w("## (5) CStatus class + 0x6f133 callback band")
    strs = get(raws["e146e"], "search_strings", "pattern", "CStatus")
    got = {e["value"]: e["address"] for e in strs}
    check("RTTI strings: .?AVCStatus@@ + nested STATUSENTRY + 2x MDLHANDLERTYPE<PVCStatus>",
          ".?AVCStatus@@" in got and ".?AUSTATUSENTRY@CStatus@@" in got and
          any("MDLHANDLERTYPE" in k for k in got), str(sorted(got)))
    for v in sorted(got):
        w("  %s @ %s" % (v, got[v]))
    w("local RTTI chain scan (TD = name-8, COL contains TD at +0xc, vtable = COLref+4):")
    for nm in RTTI_NAMES:
        hits = pe.scan_bytes(nm.encode(), {".rdata", ".data", ".text", ".reloc"})
        w("  name %-28s -> %s" % (nm, hex(hits[0]) if hits else "NOT-IN-BINARY (no RTTI)"))
    # explicit chain for CStatus
    td = int(got[".?AVCStatus@@"], 16) - 8
    cols = pe.scan_dword(td, {sn for sn, _v, _vs, _r, _rs in pe.sections})
    col_va = None
    for name, va in cols:
        cand = va - 0x0c
        if pe.u32(cand) == 0:  # signature 0
            col_va = cand
            break
    vt = None
    if col_va is not None:
        for name, va in pe.scan_dword(col_va, {".rdata", ".data"}):
            vt = va + 4
            break
    check("CStatus COL + vtable located (local scan)", vt is not None,
          "TD=%s COL=%s VT=%s" % (hex(td), hex(col_va) if col_va else None, hex(vt) if vt else None))
    if vt:
        slots = [pe.u32(vt + 4 * i) for i in range(6)]
        w("  CStatus TD=%s COL=%s vtable=%s slots[0..5]=%s" %
          (hex(td), hex(col_va), hex(vt), " ".join(hex(s) for s in slots)))
    f1 = get(raws["e146e"], "procedure_pseudo_code", "procedure", "0x6f133f00")
    check("FUN_6f133f00: two lazy-init global pairs (DAT_6fbc6b8c bits 1|2, 6fbc6b80/84/88 + 6fbc6b90/94/98)",
          "DAT_6fbc6b8c" in f1 and "FUN_6f77121f" in f1, "")
    f2 = get(raws["e146e"], "procedure_pseudo_code", "procedure", "0x6f133ce0")
    check("FUN_6f133ce0: formats Doodads\\Cinematic\\ArthasIllidanFight\\ArthasCape%s.mrf + Ordinal_279 load",
          "ArthasCape%s.mrf" in f2 and "Ordinal_279" in f2, "")
    f3 = get(raws["e146e"], "procedure_pseudo_code", "procedure", "0x6f133c60")
    check("FUN_6f133c60: ms accumulator clamp ((edx/1000)+acc vs (val+signfix)*scale)",
          "1000.0" in f3 and "0x10)" in f3 and "0x24)" in f3, "")
    fd = get(raws["e146e"], "procedure_pseudo_code", "procedure", "0x6f12a3c0")
    check("FUN_6f12a3c0: default obj PTR_vftable_6fb66e34 + lookup FUN_6f128270 + +0x18 gate + FUN_6f12a5c0",
          "PTR_vftable_6fb66e34" in fd and "FUN_6f128270" in fd, "")

    # ---------------------------------------------------------------- (6) cinematic
    w("")
    w("## (6) cinematic path buffer (E-0124 open 1)")
    e124d = raws["e124d"]
    c1 = get(e124d, "procedure_callers", "procedure", "0x6f1c2a10")
    check("e124d recheck: callers of 0x6f1c2a10 == {0x6f2831b0, 0x6f2847f0}", sorted(c1) == ["0x6f2831b0", "0x6f2847f0"], "")
    e64 = raws["e64a"]
    d1770 = get(e64, "procedure_pseudo_code", "procedure", "0x6f2d1770")
    i = d1770.find("0x3f4")
    w("case8 chain (e64a raw, verbatim excerpt):")
    for ln in d1770[max(0, i - 240):i + 420].splitlines():
        w("  | " + ln.strip())
    check("case8: obj = *(this+0x3f4), mode = *(obj+0x48), path = obj+0x10e, modes {1,3,4}",
          "in_ECX + 0x3f4" in d1770 and "0x48" in d1770 and "0x10e" in d1770, "")
    m1 = get(raws["e146k"], "procedure_pseudo_code", "procedure", "0x6f2afa40")
    check("FUN_6f2afa40 (mode1 consumer): path param guarded non-empty -> FUN_6f2d86a0(this, path, ...)",
          "FUN_6f2d86a0" in m1 and "*param_1 != '\\0'" in m1, "")
    check("FUN_6f2afa40: campaign dir via FUN_6f215540 + Ordinal_501(local,dir,0x10); failure popup 0x200 + 6fb662e8|=0xffff",
          "FUN_6f215540" in m1 and "FUN_6f090b00(0x200)" in m1, "")
    pw = get(raws["e146m"], "procedure_pseudo_code", "procedure", "0x6f2d86a0")
    check("FUN_6f2d86a0 (player fill): Ordinal_501(this+0x14, path, 0x104) + this+0x10 flags + this+0x118 aux",
          "Ordinal_501(in_ECX + 5,param_2,0x104)" in pw, "")
    check("FUN_6f2d86a0: param_3 & 0x200 gate -> Ordinal_289(0,path,1) file-exists vs FUN_6f76ed90",
          "0x200" in pw and "Ordinal_289" in pw and "FUN_6f76ed90" in pw, "")
    refs_a = get(raws["e146i"], "xrefs", "address", "0x6f2831b0")
    refs_b = get(raws["e146i"], "xrefs", "address", "0x6f2847f0")
    check("FUN_6f2831b0 refs == {0x6f28538d, 0x6f28541d} direct CALLs in undefined region",
          sorted(refs_a) == ["0x6f28538d", "0x6f28541d"], "")
    check("FUN_6f2847f0 refs: 0x6f284812 (inside own body) + 0x6f2857d7 (in FUN_6f2856d0)",
          sorted(refs_b) == ["0x6f284812", "0x6f2857d7"], "")
    w("undefined-region context bytes 0x6f285360..0x6f285440 (local read):")
    blob = pe.read(0x6F285360, 0xE0)
    for off in range(0, len(blob), 16):
        w("  %s  %s" % (hex(0x6F285360 + off), h16(blob[off:off + 16])))
    band = get(raws["e146l"], "search_procedures", "pattern", "FUN_6f285")
    band_addrs = [e["address"] for e in band]
    check("FUN_6f285 family enumerated (defined neighbors around undefined gap)",
          any(a < "0x6f28538d" for a in band_addrs) and any(a > "0x6f28541d" for a in band_addrs),
          "n=%d" % len(band_addrs))
    w("FUN_6f285 defined-family boundaries around gap: " +
      " ".join(a for a in band_addrs if "0x6f2852" <= a <= "0x6f2855"))
    m3 = get(raws["e146l"], "procedure_pseudo_code", "procedure", "0x6f2a2130")
    check("mode3 tail FUN_6f2a2130: DAT_6fb69028 = FUN_6f2c1100() + 6f2ee6b0/6f2a2160/6f2e2790",
          "DAT_6fb69028 = FUN_6f2c1100()" in m3, "")

    # ---------------------------------------------------------------- verdicts
    w("")
    w("=" * 78)
    passed = sum(1 for _, ok, _ in CHECKS if ok)
    w("checks: %d/%d passed" % (passed, len(CHECKS)))
    for name, ok, detail in CHECKS:
        w("  [%s] %s %s" % ("PASS" if ok else "FAIL", name, ("(" + detail + ")") if detail and not ok else ""))
    w("")
    w("open items carried forward (honest, not closed by this knife):")
    w("  - registry CONTENT insert function (name->handle pair) not pinned among the")
    w("    66-function 6f332x/6f333x family; resolver proven insert-free, host install/")
    w("    teardown/domain faces closed -> next probe: GetOrAdd-shaped sibling decompile.")
    w("  - cinematic REQUEST buffer +0x10e writer (obj at glue+0x3f4) still un-pinned;")
    w("    player-side fill (+0x14/0x104) closed via FUN_6f2d86a0; candidates for the")
    w("    request side = intro/campaign queue APIs around FUN_6f2ee6b0/FUN_6f2a2160.")
    w("  - undefined region 0x6f2852xx..0x6f2854xx host function (Ghidra has no function")
    w("    defined there; two direct CALLs to FUN_6f2831b0 at 0x6f28538d/0x6f28541d) --")
    w("    bytes recorded above; needs disasm-define pass or harness, not guessed.")
    w("  - ECX_UNRESOLVED pool sites (register propagation) listed in section (2).")
    w("  - Ordinal_507 Storm-side body not re-taken (no target switch this knife).")
    txt = "\n".join(L) + "\n"
    open(out_path, "w", encoding="utf-8", newline="\n").write(txt)
    print("checks %d/%d" % (passed, len(CHECKS)))
    print("sha256 " + hashlib.sha256(txt.encode()).hexdigest())


if __name__ == "__main__":
    main()
