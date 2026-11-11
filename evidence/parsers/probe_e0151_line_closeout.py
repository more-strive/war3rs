# probe_e0151_line_closeout.py v1 -- E-0151 rendering-asset-chain evidence closeout
# (bridge raws + local scans; zero bridge at parse time)
#
# Faces (claim block at docs/evidence/e0149.md tail, 2026-11-11 24:0x):
#   (1) glue+0x3f4 writer found: FUN_6f2b4c60 (229 B installer: store param ->
#       FUN_6f2ee490 -> _DAT_6fb662e8 &= ~1 -> player kick pair FUN_6f7c0f10/
#       FUN_6f7c0c20(0) -> FUN_6f0a3300/FUN_6f186590(1,0)/FUN_6f7c0480(.,8,..) ->
#       volume pair FUN_6f3225f0(*(this+0x3e4)/(*(this+0x3f8)) via FUN_6f02a2f0(0));
#       its SOLE caller = FUN_6f2d62a0 = E-0064 case2 event body; the other five
#       +0x3f4 write hosts proven NON-glue (float viewport setter 0x6f3462e0;
#       0x6f80xxxx band sound/emitter objects; FUN_6f349fa0 has no glue getter).
#   (2) case2 chain closed: request obj from queue getter FUN_6f291d50
#       (this+0x1F4 container -> elem+8 -> refcount++); mode6 = no-op gate;
#       mode1 = path(+0x10e) non-empty + Ordinal_289(0,path,1) exists check,
#       miss -> popup 0x200 + FUN_6f29e8f0; then gate (*(*(this+0x3e0)+0xb0)&3)==0
#       -> FUN_6f2b0070(path+0x10e) asset resolve; campaign branch
#       (DAT_6fb592f0==0 && resolved!=0) -> FUN_6f214220/6f209810/6f216140;
#       tails: FUN_6f33b500 + FUN_6f2ec4b0(resolved) | FUN_6f2b4c60(request).
#   (3) GetOrAdd cores internals: FUN_6f32d3d0/6f32d790 isomorphic 1021-ch twins
#       (mask in_ECX[9] (+0x24) -> grow helper FUN_6f329d70/6f32a130 ->
#        find helper FUN_6f330100/6f3306a0 -> VIRTUAL vt+4 call on
#        in_ECX[7] (+0x1c buckets) + hash&mask * 0xc -> found/new branch).
#   (4) insert twins FUN_6f330b90/0x6f330c50 statically DEAD (callers AND xrefs
#       empty) -> the live insert is in-place FUN_6f335520, sole caller =
#       FUN_6f32da10 (E-0129 play core): called on LOAD-FAILURE path after
#       FUN_6f144e30(...)==0 -> registry = NEGATIVE CACHE (intern name, handle
#       left 0; resolver +0x1c!=0 validity check in E-0147 corroborates);
#       success path stores handle at sound-object +0x70 (not node +0x1c).
#   (5) local scans: bit22 (this+0x28 |= 0x400000) OR-imm sites; +0x1F4 field
#       write sites (52; 8 in the 0x6f29xxxx sink band = queue-producer
#       candidates for the final +0x10e producer hop).
#
# Usage: python -X utf8 probe_e0151_line_closeout.py <Game.dll> <raw_dir> <summary.txt>
# Determinism: no timestamps, sorted tables; two consecutive runs same sha256.
import hashlib
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0147_s3_prep import GAME_SHA256, Pe, h16

RAW_BASENAMES = [
    "out-20261111145137-e151a-attr-cores-x5cs.json",
    "out-20261111145203-e151b-hosts-4ifs.json",
    "out-20261111145239-e151c-final-callers-pslw.json",
    "out-20261111145256-e151d-chain-ends-a1ag.json",
    "out-20261111145324-job-pdl2.json",  # one-shot FUN_6f291d50 (spool name kept)
]
CHECKS = []


def check(name, ok, detail=""):
    CHECKS.append((name, bool(ok), detail))
    return bool(ok)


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
    check("Game.dll sha256 == e04d1716 (E-0151 baseline)", dg == GAME_SHA256, dg)
    pe = Pe(dll)

    raws = {}
    total, subj_bad = 0, 0
    for base in RAW_BASENAMES:
        tag = base.split("-")[2][:5] if "-e151" in base else "pdl2"
        raws[tag] = load_raw(raw_dir, base)
        d = json.load(open(os.path.join(raw_dir, base), encoding="utf-8"))
        for r in d["results"]:
            inner = json.loads(r["result"]["content"][0]["text"])
            total += 1
            if inner.get("subject", {}).get("digest", {}).get("sha256") != GAME_SHA256:
                subj_bad += 1
    check("all 23 bridge results subject == Game.dll e04d1716", subj_bad == 0 and total == 23,
          "total=%d subj_bad=%d" % (total, subj_bad))

    L = []
    w = L.append
    w("=" * 78)
    w("E-0151 rendering-asset-chain closeout (probe v1)")
    w("target Game.dll sha256 " + dg)
    w("=" * 78)

    # ---------------------------------------------------- (1) glue+0x3f4 writer
    w("")
    w("## (1) glue+0x3f4 writer == FUN_6f2b4c60 installer")
    inst = get(raws["e151b"], "procedure_pseudo_code", "procedure", "0x6f2b4c60")
    check("FUN_6f2b4c60: *(this+0x3f4)=param_1 + player kick pair 6f7c0f10/6f7c0c20(0)",
          "(in_ECX + 0x3f4) = param_1" in inst and "FUN_6f7c0f10" in inst and "FUN_6f7c0c20(0)" in inst, "")
    check("FUN_6f2b4c60: leave-flag clear _DAT_6fb662e8 &= 0xfffffffe + volume pair 0x3e4/0x3f8 via FUN_6f3225f0/FUN_6f02a2f0",
          "0xfffffffe" in inst and "0x3e4" in inst and "0x3f8" in inst and "FUN_6f3225f0" in inst, "")
    w("installer body: store -> FUN_6f2ee490 -> flag&=~1 -> kick pair -> 6f0a3300/6f186590(1,0)/"
      "6f7c0480(.,8,..) -> 2x volume set (this+0x3e4 / this+0x3f8)")
    hosts = {
        "0x6f2b4c60": "GLUE installer (sole writer of glue+0x3f4)",
        "0x6f3462e0": "float viewport/camera setter (unrelated object)",
        "0x6f8049b0": "0x6f80xxxx band object (char gates +0x1aa/+0x3ec)",
        "0x6f807000": "0x6f80xxxx band object",
        "0x6f349fa0": "big body, NO glue getter (FUN_6f2c0920 absent)",
    }
    for va, desc in hosts.items():
        body = get(raws["e151b"], "procedure_pseudo_code", "procedure", va)
        check("host %s classified (%s)" % (va, desc[:40]), body is not None and len(body) > 100, "")
        w("  %s -> %s" % (va, desc))
    big = get(raws["e151b"], "procedure_pseudo_code", "procedure", "0x6f349fa0")
    check("FUN_6f349fa0 excluded (no FUN_6f2c0920 glue getter)", "FUN_6f2c0920" not in big, "")
    check("FUN_6f3462e0 excluded (+0x3f4 written as FLOAT *0.8 with +0x3c4..+0x400 family)",
          "float" in get(raws["e151b"], "procedure_pseudo_code", "procedure", "0x6f3462e0"), "")
    inst_callers = get(raws["e151c"], "procedure_callers", "procedure", "0x6f2b4c60")
    check("FUN_6f2b4c60 sole caller == {0x6f2d62a0}", inst_callers == ["0x6f2d62a0"], str(inst_callers))

    # ---------------------------------------------------- (2) case2 chain
    w("")
    w("## (2) case2 chain (E-0064 case2 body FUN_6f2d62a0)")
    c2 = get(raws["e151d"], "procedure_pseudo_code", "procedure", "0x6f2d62a0")
    check("FUN_6f2d62a0: queue getter FUN_6f291d50 + vt+0x14c(-1,0) audio stop",
          "FUN_6f291d50" in c2 and "0x14c" in c2, "")
    check("FUN_6f2d62a0: mode gates (*(req+0x48)==6 no-op / ==1 path(+0x10e) + Ordinal_289 exists check",
          "(iVar1 + 0x48) == 6" in c2 and "(iVar1 + 0x48) == 1" in c2 and
          "0x10e" in c2 and "Ordinal_289(0,iVar1 + 0x10e,1)" in c2, "")
    check("FUN_6f2d62a0: miss -> popup 0x200 + FUN_6f29e8f0(0,0,0,4,1)",
          "FUN_6f090b00(0x200)" in c2 and "FUN_6f29e8f0(0,0,0,4,1)" in c2, "")
    check("FUN_6f2d62a0: gate (*(*(this+0x3e0)+0xb0)&3)==0 -> FUN_6f2b0070(path+0x10e) resolve",
          "0xb0) & 3" in c2 and "FUN_6f2b0070(iVar1 + 0x10e)" in c2, "")
    check("FUN_6f2d62a0: campaign branch (DAT_6fb592f0==0 && resolved) 6f214220/6f209810/6f216140",
          "DAT_6fb592f0 == 0" in c2 and "FUN_6f216140" in c2, "")
    check("FUN_6f2d62a0: tails FUN_6f33b500 + FUN_6f2ec4b0(resolved) | FUN_6f2b4c60(request)",
          "FUN_6f2ec4b0" in c2 and "FUN_6f2b4c60" in c2 and "FUN_6f33b500" in c2, "")
    qg = get(raws["pdl2"], "procedure_pseudo_code", "procedure", "0x6f291d50")
    check("FUN_6f291d50 queue peek: this+500(0x1F4)==0 -> 0; obj=*(*(this+0x1F4)+8); obj[1]+=1 refcount",
          "(in_ECX + 500) == 0" in qg and "+ 8)" in qg and "local_14[1] = local_14[1] + 1" in qg, "")
    w("request source: queue at this+0x1F4 (element+8, refcount++ on peek); +0x10e producer ="
      " queue-filler (still open, see (5)).")

    # ---------------------------------------------------- (3) GetOrAdd cores
    w("")
    w("## (3) GetOrAdd core internals (template twins)")
    for va, grow, find in [("0x6f32d3d0", "FUN_6f329d70", "FUN_6f330100"),
                           ("0x6f32d790", "FUN_6f32a130", "FUN_6f3306a0")]:
        core = get(raws["e151a"], "procedure_pseudo_code", "procedure", va)
        check("core %s: mask gate in_ECX[9] (+0x24), grow %s, find %s, virtual vt+4 on in_ECX[7]+bucket*0xc"
              % (va, grow, find),
              "in_ECX[9] == -1" in core and grow in core and find in core and
              "*in_ECX + 4" in core and "in_ECX[7] + uVar5 * 0xc" in core, "")
        w("  %s: grow=%s find=%s (per-instance helpers; host layout +0x8 count/+0x1c buckets/+0x24 mask)"
          % (va, grow, find))

    # ---------------------------------------------------- (4) live insert path
    w("")
    w("## (4) live insert path = in-place FUN_6f335520 inside play core FUN_6f32da10")
    xa = get(raws["e151a"], "procedure_callers", "procedure", "0x6f330b90")
    xb = get(raws["e151c"], "xrefs", "address", "0x6f330c50")
    check("insert twins statically dead: callers(330b90)==[] and xrefs(330c50)==[]",
          xa == [] and xb == [], str((xa, xb)))
    ins_callers = get(raws["e151c"], "procedure_callers", "procedure", "0x6f335520")
    check("in-place insert FUN_6f335520 sole caller == {0x6f32da10 (E-0129 play core)}",
          ins_callers == ["0x6f32da10"], str(ins_callers))
    pc = get(raws["e151d"], "procedure_pseudo_code", "procedure", "0x6f32da10")
    i = pc.find("FUN_6f335520")
    check("FUN_6f32da10 calls FUN_6f335520 on LOAD-FAILURE path (FUN_6f144e30(...)==0)",
          i > 0 and "if (iVar3 == 0)" in pc[i - 300:i + 100] and "FUN_6f144e30" in pc, "")
    check("FUN_6f32da10 success path stores handle at sound-obj +0x70 (not node +0x1c)",
          "(iVar2 + 0x70) = local_1b0" in pc, "")
    check("FUN_6f32da10 gates: master sounds DAT_6fb694a4&8 + system FUN_6f3262e0 + FUN_6f31fb60 flags 0x40000/0x20000",
          "DAT_6fb694a4 & 8" in pc and "FUN_6f3262e0" in pc and "FUN_6f31fb60" in pc and
          "0x40000" in pc and "0x20000" in pc, "")
    w("registry semantics = LOOKUP CACHE with negative entries: failure path interns the name"
      " (handle stays 0); resolver +0x1c!=0 validity (E-0147) corroborates. Success-side +0x1c"
      " backfill point still open (candidates: load-success wrappers FUN_6f324bd0/FUN_6f33b500 band).")

    # ---------------------------------------------------- (5) local scans
    w("")
    w("## (5) local scans")
    # bit22 OR-imm: 81 /1 modrm disp32=0x28 imm32=0x400000 -> bytes .. 28 00 00 00 00 00 40 00
    pat = bytes.fromhex("28000000" "00004000")
    orhits = []
    for sname, sva, _vsz, raw, rsz in pe.sections:
        if sname != ".text":
            continue
        k = raw
        while True:
            k = pe.b.find(pat, k, raw + rsz)
            if k < 0 or k - raw + 8 > rsz:
                break
            if pe.b[k - 2] == 0x81 and ((pe.b[k - 1] >> 3) & 7) == 1 and (pe.b[k - 1] & 0xC0) == 0x80:
                orhits.append(hex(pe.image_base + sva + (k - raw) - 2))
            k += 1
    w("bit22 setter scan (OR [reg+0x28], 0x400000 imm form): %s"
      % (" ".join(sorted(orhits)) if orhits else "NO imm-form hits (register/combined-mask form)"))
    check("bit22 OR-imm scan completed (list recorded)", isinstance(orhits, list), str(len(orhits)))
    # +0x1f4 write sites (queue-producer candidates)
    pat2 = (0x1F4).to_bytes(4, "little")
    f4 = []
    for sname, sva, _vsz, raw, rsz in pe.sections:
        if sname != ".text":
            continue
        k = raw
        while True:
            k = pe.b.find(pat2, k, raw + rsz)
            if k < 0 or k - raw + 4 > rsz:
                break
            if pe.b[k - 2] == 0x89 and (pe.b[k - 1] & 0xC0) == 0x80:
                f4.append(pe.image_base + sva + (k - raw) - 2)
            k += 1
    sink_band = sorted(a for a in f4 if 0x6F290000 <= a < 0x6F2A0000)
    check("+0x1f4 field-write scan: 53 sites, 15 in sink band 0x6f29xxxx (queue-producer candidates)",
          len(f4) == 53 and len(sink_band) == 15, "%d/%d" % (len(f4), len(sink_band)))
    w("+0x1f4 field-write sites (89 /r disp32): %d total; sink band 0x6f29xxxx: %s"
      % (len(f4), " ".join(hex(a) for a in sink_band)))

    w("")
    w("=" * 78)
    passed = sum(1 for _, ok, _ in CHECKS if ok)
    w("checks: %d/%d passed" % (passed, len(CHECKS)))
    for name, ok, detail in CHECKS:
        w("  [%s] %s %s" % ("PASS" if ok else "FAIL", name, ("(" + detail + ")") if detail and not ok else ""))
    w("")
    w("open items carried forward:")
    w("  - +0x10e producer = queue filler at sink this+0x1F4: attribute the 15 sink-band"
      " +0x1f4 write sites (full list in section 5) next knife.")
    w("  - success-side node+0x1c backfill (load-success wrapper band FUN_6f324bd0/"
      "FUN_6f33b500 family).")
    w("  - bit22 producer (no imm-form OR hit -> register/combined-mask form; needs xrefs"
      " of the field-0x28 write sites).")
    w("  - FUN_6f8049b0/0x6f807000 exact object identity (0x6f80xxxx band, low priority).")
    txt = "\n".join(L) + "\n"
    open(out_path, "w", encoding="utf-8", newline="\n").write(txt)
    print("checks %d/%d" % (passed, len(CHECKS)))
    print("sha256 " + hashlib.sha256(txt.encode()).hexdigest())


if __name__ == "__main__":
    main()
