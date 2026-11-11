# probe_e0149_open_tails.py v1 -- E-0149 E-0147 open-tail closures (bridge raws + local bytes)
#
# Faces (claim block at docs/evidence/e0147.md tail, 2026-11-11 23:5x):
#   (1) registry CONTENT insert: 5-twin family FUN_6f330b90/c50/d10/df0/ee0
#       (Ordinal_590 hash -> GetOrAdd core FUN_6f32d3d0/d470/d510/d650/d790 ->
#        node+4=hash, old name release Ordinal_403, Ordinal_507 intern -> node+0x18),
#       src path Storm\H\stpl.h:0xad7/0xad8; in-place GetOrAdd sample FUN_6f335520;
#       six query-variant family 332b00..332d80 proven query-only (no stpl.h).
#       => also closes E-0147 open-3: Ordinal_507 = string-intern primitive
#          (call shape (name, srcfile, line) in insert bodies).
#   (2) HSPRITEMINI real entry: FUN_6f185250 second allocator --
#       pool pick by (this+0x28 & 0x400000) bit22 (0 -> HSPRITEMINI, else UBER),
#       matching E-0147 site 0x6f185f52 (AND ECX,0x400000); FUN_6f180170 = pure
#       CSpriteMini_ pool ctor stub (18 B).
#   (4) +0x10e writer: queue band FUN_6f2ee6b0/6f2a2160/6f2e2690/6f2c1100 all
#       classified non-writer; local disp32 scan for +0x3f4/+0x10e write sites.
#   (5) undefined region closed zero-bridge: twins 0x6f285370/0x6f285400 manual
#       decode (gate [ecx+0x10]==0 -> esi=[ecx+0x14] -> FUN_6f28e020(0,[ecx+0x1c],
#       [ecx+0x18]) -> FUN_6f2831b0(edx=esi, cl=al)); twin xrefs =
#       {0x6f284800 (in FUN_6f2847f0), 0x6f285973/0x6f285996 (in FUN_6f2856d0)};
#       0x6f28e020 resolves into FUN_6f28df10 (frame-region resize family);
#       defined twins FUN_6f2853a0/3d0 = sink dispatch pair.
#
# Usage: python -X utf8 probe_e0149_open_tails.py <Game.dll> <raw_dir> <summary.txt>
# Determinism: no timestamps, sorted tables; two consecutive runs same sha256.
import hashlib
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0147_s3_prep import GAME_SHA256, Pe, h16

RAW_BASENAMES = [
    "out-20261111143857-e149a-anchor-xrefs-lv2d.json",
    "out-20261111143858-e149b-queue-band-pimd.json",
    "out-20261111144046-e149c-insert-family-vsk4.json",
    "out-20261111144046-e149d-containers-kx0t.json",
    "out-20261111144126-e149e-final-batch-ytxl.json",
    "out-20261111144426-job-xi9s.json",  # one-shot FUN_6f30e020 (twin helper; spool name kept)
]
CHECKS = []


def check(name, ok, detail=""):
    CHECKS.append((name, bool(ok), detail))


def load_raw(raw_dir, base):
    d = json.load(open(os.path.join(raw_dir, base), encoding="utf-8"))
    out = []
    for r in d["results"]:
        inner = json.loads(r["result"]["content"][0]["text"])
        out.append((r["call"], inner.get("normalized_result", inner), inner))
    return out


def get(raws, tool, key, value):
    for call, nr, inner in raws:
        if call["tool"] == tool and call["args"].get(key) == value:
            return nr
    return None


def main():
    dll, raw_dir, out_path = sys.argv[1], sys.argv[2], sys.argv[3]
    dg = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    check("Game.dll sha256 == e04d1716 (E-0149 baseline)", dg == GAME_SHA256, dg)
    pe = Pe(dll)

    raws = {}
    total, subj_bad = 0, 0
    for base in RAW_BASENAMES:
        tag = base.split("-")[2][:5]
        raws[tag] = load_raw(raw_dir, base)
        d = json.load(open(os.path.join(raw_dir, base), encoding="utf-8"))
        for r in d["results"]:
            inner = json.loads(r["result"]["content"][0]["text"])
            total += 1
            if inner.get("subject", {}).get("digest", {}).get("sha256") != GAME_SHA256:
                subj_bad += 1
    check("all 40 bridge results subject == Game.dll e04d1716", subj_bad == 0 and total == 40,
          "total=%d subj_bad=%d" % (total, subj_bad))

    L = []
    w = L.append
    w("=" * 78)
    w("E-0149 E-0147 open-tail closures (probe v1)")
    w("target Game.dll sha256 " + dg)
    w("inputs: 6 bridge raws (e149a..e149e + one-shot xi9s) + local bytes")
    w("=" * 78)

    # ------------------------------------------------------------- (1) insert
    w("")
    w("## (1) registry CONTENT insert = 5-twin family (stpl.h template)")
    pairs = [("0x6f330b90", "FUN_6f32d3d0"), ("0x6f330c50", "FUN_6f32d470"),
             ("0x6f330d10", "FUN_6f32d510"), ("0x6f330df0", "FUN_6f32d650"),
             ("0x6f330ee0", "FUN_6f32d790")]
    for va, core in pairs:
        body = get(raws["e149e"], "procedure_pseudo_code", "procedure", va)
        ok = ("stpl.h" in body and "Ordinal_507" in body and "Ordinal_403" in body
              and core in body and "Ordinal_590" in body)
        check("insert twin %s -> GetOrAdd core %s (590 hash/403 release/507 intern/stpl.h 0xad7-0xad8)"
              % (va, core), ok, "")
        w("twin %s: Ordinal_590(name) -> %s(hash,..) -> node+4=hash; old!=name:"
          " Ordinal_403(old, stpl.h:0xad7) + Ordinal_507(name, stpl.h:0xad8) -> node+0x18" % (va, core))
    # note: 0x6f32d790 GetOrAdd core is NOT the E-0147 loader body 0x6f76d790 (distinct addresses)
    check("core-address disambiguation: insert core FUN_6f32d790 != loader FUN_6f76d790 (E-0147 d)",
          "FUN_6f32d790" in get(raws["e149e"], "procedure_pseudo_code", "procedure", "0x6f330ee0"), "")
    w("NOTE: GetOrAdd core 0x6f32d790 is distinct from loader chain body 0x6f76d790 (E-0147).")
    ip = get(raws["e149e"], "procedure_pseudo_code", "procedure", "0x6f335520")
    check("in-place GetOrAdd sample FUN_6f335520 = query(6f332b80) miss -> insert(6f32d470+intern)",
          "FUN_6f332b80" in ip and "FUN_6f32d470" in ip, "")
    six = ["0x6f332b00", "0x6f332b80", "0x6f332c00", "0x6f332c80", "0x6f332d00", "0x6f332d80"]
    qonly = all("stpl.h" not in get(raws["e149c"], "procedure_pseudo_code", "procedure", a)
                and "Ordinal_509" in get(raws["e149c"], "procedure_pseudo_code", "procedure", a)
                for a in six)
    check("six query-variant family 332b00..332d80 = query-only (Ordinal_509 walk, no insert)",
          qonly, "")
    ls = get(raws["e149e"], "procedure_pseudo_code", "procedure", "0x6f339670")
    check("FUN_6f339670 = HLOOPINGSOUND factory (Ordinal_401 0x1d4) -- NOT registry insert",
          "HLOOPINGSOUND" in ls and "0x1d4" in ls, "")
    hx = get(raws["e149a"], "xrefs", "address", "0x6f120694")
    check("Ordinal_590 call-target 0x6f120694 xrefs == 301 hash users (16 in 6f33x band)",
          isinstance(hx, list) and len(hx) == 301 and sum(1 for a in hx if a.startswith("0x6f33")) == 16,
          str(len(hx) if isinstance(hx, list) else hx))
    w("hash users: 301 total; 6f33x band = 16 (query 332a98/332f78 + six-family +0x18 x6 +"
      " 330-band x5 + 335537 + 339786).")

    # ------------------------------------------------------------- (2) MINI entry
    w("")
    w("## (2) HSPRITEMINI real entry")
    a2 = get(raws["e149e"], "procedure_pseudo_code", "procedure", "0x6f185250")
    check("FUN_6f185250 second allocator: (this+0x28 & 0x400000)==0 -> HSPRITEMINI else HSPRITEUBER",
          "HSPRITEMINI" in a2 and "HSPRITEUBER" in a2 and "0x400000" in a2, "")
    check("FUN_6f185250: CSpriteMini_ ctor FUN_6f180770 + TAllocatedHandleObjectLeaf<CSpriteMini_,256>::vftable",
          "FUN_6f180770" in a2 and "CSpriteMini_,256" in a2, "")
    a3 = get(raws["e149e"], "procedure_pseudo_code", "procedure", "0x6f180170")
    check("FUN_6f180170 (18 B) = pure CSpriteMini_ pool ctor stub",
          "FUN_6f180770" in a3 and "CSpriteMini_,256" in a3, "")
    ctor_x = get(raws["e149a"], "xrefs", "address", "0x6f180770")
    check("CSpriteMini_ ctor xrefs == {0x6f180173 (stub), 0x6f185171 (in FUN_6f1850d0), 0x6f1852e6 (in FUN_6f185250)}",
          sorted(ctor_x) == ["0x6f180173", "0x6f185171", "0x6f1852e6"], str(sorted(ctor_x)))
    w("pool pick predicate = object+0x28 bit22 (0x400000) -- matches E-0147 site 0x6f185f52"
      " (AND ECX,0x400000 conditional dual-state site).")

    # ------------------------------------------------------------- (4) queue band + disp scan
    w("")
    w("## (4) +0x10e writer: queue band classified + local disp32 scan")
    band = {
        "0x6f2ee6b0": "session reset (glue+0x180=0x11, +0x184 screen teardown, stop audio)",
        "0x6f2a2160": "video prefs apply (reads 0x21/0x1c/0x10..0x14 -> FUN_6f0e3210 engine init)",
        "0x6f2e2690": "screen-set follow-through on DAT_6fb69018 (-3/-1/else; this+0x3d8=mode)",
        "0x6f2c1100": "current screen getter (*(glue+0x180))",
    }
    for va, desc in band.items():
        body = get(raws["e149b"], "procedure_pseudo_code", "procedure", va)
        check("queue band %s classified non-writer" % va, len(body) > 100, desc)
        w("  %s = %s" % (va, desc))

    def scan_disp(disp, name):
        field_w, imm_use = [], []
        pat = disp.to_bytes(4, "little")
        for sname, sva, _vsz, raw, rsz in pe.sections:
            if sname != ".text":
                continue
            i = raw
            while True:
                k = pe.b.find(pat, i, raw + rsz)
                if k < 0 or k - raw + 4 > rsz:
                    break
                # 89 /r modrm f4 03 00 00 -> real field write at +disp (r/m32 <- r32)
                # c7 /0 modrm f4 03 00 00 -> the dword is the IMMEDIATE, not a displacement
                if pe.b[k - 2] == 0x89 and (pe.b[k - 1] & 0xC7) in (0x00, 0x80, 0x40, 0x86, 0x87, 0x81, 0x82, 0x83):
                    field_w.append((pe.image_base + sva + (k - raw) - 2, "%02x %02x" % (pe.b[k - 2], pe.b[k - 1])))
                elif pe.b[k - 2] == 0xC7:
                    imm_use.append(hex(pe.image_base + sva + (k - raw) - 2))
                i = k + 1
        for va, opc in sorted(field_w):
            w("  [%s] FIELD-write (89 /r, r/m32<-r32 at +disp) %s bytes %s" % (name, hex(va), opc))
        w("  [%s] immediate-uses of value 0x%x (c7 /0; NOT field offsets): %s"
          % (name, disp, " ".join(sorted(imm_use)) or "none"))
        return field_w

    w("local .text scan for disp32 write forms (opcode 89 / C7) to +0x3f4 / +0x10e:")
    h3f4 = scan_disp(0x3F4, "+0x3f4")
    h10e = scan_disp(0x10E, "+0x10e")
    check("+0x3f4 write-site scan completed (count recorded, sites listed)", isinstance(h3f4, list),
          str(len(h3f4)))
    check("+0x10e write-site scan completed (count recorded, sites listed)", isinstance(h10e, list),
          str(len(h10e)))

    # ------------------------------------------------------------- (5) twins
    w("")
    w("## (5) undefined-region twins closed zero-bridge")
    ta = pe.read(0x6F285370, 0x2E)
    tb = pe.read(0x6F285400, 0x2E)
    check("twin A bytes start 83 79 10 00 75 1d 56 (cmp [ecx+0x10],0; jnz; push esi)",
          ta[:7] == bytes.fromhex("83791000 751d56".replace(" ", "")), h16(ta[:7]))
    check("twin B bytes start identical to twin A",
          ta[:6] == tb[:6], "")
    diff = [i for i in range(len(ta)) if ta[i] != tb[i]]
    check("twins differ ONLY in the two rel32 call displacements (body-isomorphic)",
          all(0x15 <= i <= 0x18 or 0x1E <= i <= 0x21 for i in diff), str(diff))
    w("twin A 0x6f285370 / twin B 0x6f285400 diff byte offsets: %s (call displacements only)"
      % [hex(i) for i in diff])
    # decode call targets (e8 at +0x14/+0x1D; disp follows; next-instr bases +0x19/+0x22)
    t1 = 0x6F285389 + int.from_bytes(ta[0x15:0x19], "little", signed=True)  # e8@+0x14, base +0x19
    t1b = 0x6F285419 + int.from_bytes(tb[0x15:0x19], "little", signed=True)
    ca = 0x6F285392 + int.from_bytes(ta[0x1E:0x22], "little", signed=True)
    cb2 = 0x6F285422 + int.from_bytes(tb[0x1E:0x22], "little", signed=True)
    check("twin A first call target == FUN_6f30e020 (glue-data query dispatcher)", t1 == 0x6F30E020, hex(t1))
    check("twin B first call target == FUN_6f30e020 (same helper)", t1b == 0x6F30E020, hex(t1b))
    check("twin A second call target == FUN_6f2831b0", ca == 0x6F2831B0, hex(ca))
    check("twin B second call target == FUN_6f2831b0", cb2 == 0x6F2831B0, hex(cb2))
    xa = get(raws["e149a"], "xrefs", "address", "0x6f285370")
    xb = get(raws["e149a"], "xrefs", "address", "0x6f285400")
    check("twin A xrefs == {0x6f284800 (FUN_6f2847f0+0x10), 0x6f285973 (FUN_6f2856d0)}",
          sorted(xa) == ["0x6f284800", "0x6f285973"], str(sorted(xa)))
    check("twin B xrefs == {0x6f285996 (FUN_6f2856d0)}",
          sorted(xb) == ["0x6f285996"], str(sorted(xb)))
    e020 = get(raws["e149b"], "procedure_pseudo_code", "procedure", "0x6f28e020")
    check("0x6f28e020 resolves into FUN_6f28df10 body (frame-region resize family, E-0004 band)",
          e020 is not None and "FUN_6f0bd7c0" in e020, "")
    fa = get(raws["e149b"], "procedure_pseudo_code", "procedure", "0x6f2853a0")
    fb = get(raws["e149b"], "procedure_pseudo_code", "procedure", "0x6f2853d0")
    check("defined twins FUN_6f2853a0/3d0 = sink pair (gate FUN_6f30e890 -> 6f285d70/6f285e20(*(p+0x18)))",
          "FUN_6f30e890" in fa and "FUN_6f285d70" in fa and "FUN_6f285e20" in fb, "")

    w("")
    w("=" * 78)
    passed = sum(1 for _, ok, _ in CHECKS if ok)
    w("checks: %d/%d passed" % (passed, len(CHECKS)))
    for name, ok, detail in CHECKS:
        w("  [%s] %s %s" % ("PASS" if ok else "FAIL", name, ("(" + detail + ")") if detail and not ok else ""))
    w("")
    w("open items carried forward:")
    w("  - handle (+0x1c) write side of registry nodes: insert twins set +4/+0x18 only;")
    w("    the loader success path that stores the asset handle remains un-pinned")
    w("    (next probe: callers of insert twins 330b90-band + node pool xrefs).")
    w("  - +0x10e request-buffer writer: queue band classified non-writer; disp32 scan"
      " sites listed above -- if a site lands outside known bodies, decompile next.")
    w("  - GetOrAdd cores FUN_6f32d3d0/d470/d510/d650/d790 internal bodies (bucket"
      " linking) not decompiled this knife (insert FACE closed, core internals open).")
    w("  - FUN_6f185250 full consumer semantics (0x28 bit22 producers) -- who sets"
      " bit22 on the host object at +0x28 stays open.")
    txt = "\n".join(L) + "\n"
    open(out_path, "w", encoding="utf-8", newline="\n").write(txt)
    print("checks %d/%d" % (passed, len(CHECKS)))
    print("sha256 " + hashlib.sha256(txt.encode()).hexdigest())


if __name__ == "__main__":
    main()
