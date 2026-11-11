# probe_e0156_final_micro.py v1 -- E-0156 final micro-chase of the asset-chain line
# (bridge raws e154a-trio-cores [mine] + e156a; local bit22 scans)
#
# Closures this knife:
#   (1) node+0x1c WRITER FOUND: FUN_6f322220 (src path
#       "...War3/Source/UI/CSkinManager.cpp" line 0x51) --
#       hash=Ordinal_590(name) -> core FUN_6f32d3d0 -> node+4=hash ->
#       name intern (stpl.h pair) -> **node+0x1c = Ordinal_507(in_EDX value,
#       CSkinManager.cpp:0x51)**. Registry semantics finalized:
#       name -> interned VALUE STRING (0 value = negative entry, matching
#       E-0149/E-0151 negative-cache evidence).
#   (2) registry CONTENT PRODUCER: FUN_6f32a2b0 = [Skins] section enumeration
#       fill (FUN_6f18b1d0(0) file-system global + FUN_6f18afa0("Skins") +
#       FUN_6f18afb0("Skins",buf,0x100,i) key loop -> Ordinal_590 + core insert).
#   (3) insert family three layers: wrapper band 0x6f330b30/bf0/cb0/d90/e80
#       (hash-precomputed variants, e.g. FUN_6f330b30(param_1=hash,param_2=name))
#       -> twins 0x6f330b90-band (statically dead per E-0151) -> cores.
#       Core caller sets enumerated exactly.
#   (4) queue trio 0x6f2c91f0/0x6f2cdf10/0x6f2cdf80 = CONSUMERS of the pending
#       object payload at req+8 (string field family: char gate + 6f0b0450;
#       campaign progress trio + 6f20d830; Ordinal_578(...,req+8) + popup).
#   (5) FUN_6f339500: BOTH pseudo and assembly forms return invalid_request
#       -> treated as non-function entry (callback-table slot), zero evidence.
#   (6) queue candidates 0x6f292970/0x6f294050 = homogeneous init family
#       (+0x1e4=1 + Ordinal_401 0x2a4) -- not converging to a producer; open.
#   (7) bit22 local scan (disp8/disp32 OR-imm forms) -- recorded.
#
# Usage: python -X utf8 probe_e0156_final_micro.py <Game.dll> <raw_dir> <summary.txt>
# Determinism: two consecutive runs same sha256.
import hashlib
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0147_s3_prep import GAME_SHA256, Pe

RAW_BASENAMES = [
    "out-20261111150439-e154a-trio-cores-pbz5.json",  # mine (NOT the V-window e154a-admanager)
    "out-20261111150621-e156a-real-users-ob5n.json",
    "out-20261111150832-job-3123.json",  # one-shot bit22 site resolve (spool name kept)
]
CHECKS = []


def check(name, ok, detail=""):
    CHECKS.append((name, bool(ok), detail))


def main():
    _dll, raw_dir, out_path = sys.argv[1], sys.argv[2], sys.argv[3]
    pe = Pe(_dll)
    raws = {}
    total, subj_bad, err = 0, 0, 0
    for base in RAW_BASENAMES:
        tag = base.split("-")[2][:5]
        d = json.load(open(os.path.join(raw_dir, base), encoding="utf-8"))
        lst = []
        for r in d["results"]:
            inner = json.loads(r["result"]["content"][0]["text"])
            total += 1
            if "error" in inner:
                err += 1
                lst.append((r["call"], {"__error__": inner["error"].get("code")}, inner))
                continue
            if inner.get("subject", {}).get("digest", {}).get("sha256") != GAME_SHA256:
                subj_bad += 1
            lst.append((r["call"], inner.get("normalized_result", inner), inner))
        raws[tag] = lst
    check("18 bridge calls: 17 subject-pinned + 1 declared isError (asm 0x6f339500)",
          total == 18 and err == 1 and subj_bad == 0,
          "total=%d err=%d subj_bad=%d" % (total, err, subj_bad))

    def get(tag, tool, key, value):
        for call, nr, _i in raws[tag]:
            if call["tool"] == tool and call["args"].get(key) == value:
                return nr
        return None

    L = []
    w = L.append
    w("=" * 78)
    w("E-0156 final micro-chase (probe v1)")
    w("=" * 78)

    w("")
    w("## (1) node+0x1c writer == FUN_6f322220 (CSkinManager.cpp:0x51)")
    wr = get("e156a", "procedure_pseudo_code", "procedure", "0x6f322220")
    check("FUN_6f322220: hash 590 -> core 6f32d3d0 -> node+4; name intern stpl.h pair;"
          " node+0x1c = Ordinal_507(in_EDX, CSkinManager.cpp:0x51)",
          "Ordinal_507" in wr and "CSkinManager.cpp" in wr and "0x51" in wr and
          "(iVar3 + 0x1c) = uVar2" in wr and "FUN_6f32d3d0" in wr, "")
    w("registry semantics FINAL: name -> interned value string; +0x1c==0 = negative entry")
    w("(E-0149 failure-path intern + E-0151 resolver validity check corroborated).")

    w("")
    w("## (2) content producer == FUN_6f32a2b0 ([Skins] enumeration fill)")
    pr = get("e156a", "procedure_pseudo_code", "procedure", "0x6f32a2b0")
    check("FUN_6f32a2b0: file-system global FUN_6f18b1d0(0) + section FUN_6f18afa0(\"Skins\")"
          " + key loop FUN_6f18afb0(\"Skins\",buf,0x100,i) -> Ordinal_590 -> core insert",
          "FUN_6f18b1d0(0)" in pr and 'FUN_6f18afa0("Skins")' in pr and
          'FUN_6f18afb0("Skins",local_108,0x100' in pr and "Ordinal_590(local_108)" in pr, "")
    w("war3skins [Skins] section keys are enumerated and inserted (E-0095 profile layer"
      " primitives FUN_6f18afa0/afb0 = section/key enumeration, corroborated).")

    w("")
    w("## (3) insert family layers + core caller sets")
    expect = {
        "0x6f32d3d0": ["0x6f322220", "0x6f330b30", "0x6f330b90"],
        "0x6f32d470": ["0x6f330bf0", "0x6f330c50", "0x6f335520"],
        "0x6f32d510": ["0x6f330cb0", "0x6f330d10"],
        "0x6f32d650": ["0x6f330d90", "0x6f330df0"],
        "0x6f32d790": ["0x6f32a2b0", "0x6f330e80", "0x6f330ee0"],
    }
    for core, cs in expect.items():
        got = get("e154a", "procedure_callers", "procedure", core)
        check("core %s callers == %s" % (core, cs), sorted(got) == sorted(cs), str(got))
        w("core %s <- %s" % (core, " ".join(sorted(got))))
    wbp = get("e156a", "procedure_pseudo_code", "procedure", "0x6f330b30")
    check("wrapper FUN_6f330b30: hash-precomputed variant (param_1=hash -> core; param_2=name intern)",
          "FUN_6f32d3d0(param_1" in wbp and "Ordinal_507(param_2" in wbp, "")
    w("wrapper band 0x6f330b30/bf0/cb0/d90/e80 = hash-precomputed insert variants (live callers"
      " of cores; twins 0x6f330b90-band statically dead per E-0151).")

    w("")
    w("## (4) queue trio = consumers (payload field req+8)")
    t1 = get("e154a", "procedure_pseudo_code", "procedure", "0x6f2c91f0")
    check("FUN_6f2c91f0: peek + char gate (req+8) -> FUN_6f0b0450(req+8, 0)",
          "FUN_6f291d50" in t1 and "(iVar1 + 8)" in t1 and "FUN_6f0b0450" in t1, "")
    t2 = get("e154a", "procedure_pseudo_code", "procedure", "0x6f2cdf10")
    check("FUN_6f2cdf10: gate (param_1+0x10)==1 + peek -> req+8 -> 6f214220/6f20fc20/6f20d830 campaign trio",
          "FUN_6f291d50" in t2 and "6f214220" in t2 and "FUN_6f20fc20" in t2 and "FUN_6f20d830" in t2, "")
    t3 = get("e154a", "procedure_pseudo_code", "procedure", "0x6f2cdf80")
    check("FUN_6f2cdf80: peek -> Ordinal_578(buf,0x200,fmt,req+8) + popup 0x200 + 6f29e8f0(0xe,..)",
          "Ordinal_578(local_408,0x200,local_208,iVar1 + 8)" in t3 and "FUN_6f090b00(0x200)" in t3, "")
    w("pending-object fields: +8 string payload (display/mission name), +0x48 mode, +0x10e path"
      " -- one multi-purpose pending-event object (E-0151 case2 + this trio).")

    w("")
    w("## (5) FUN_6f339500 both forms failed")
    a95 = get("e154a", "procedure_assembly", "procedure", "0x6f339500")
    check("asm form also invalid_request -> non-function entry conclusion, zero evidence",
          isinstance(a95, dict) and a95.get("__error__") is not None, "")
    c8k = get("e154a", "procedure_callers", "procedure", "0x6f182c60")
    check("FUN_6f182c60 callers == [] (pool wrapper invoked indirectly)", c8k == [], str(c8k))

    w("")
    w("## (6) queue candidates = homogeneous init family")
    for va in ("0x6f292970", "0x6f294050"):
        b = get("e156a", "procedure_pseudo_code", "procedure", va)
        check("FUN_%s: init family shape (+0x1e4=1 + Ordinal_401 0x2a4)" % va[2:],
              "(in_ECX + 0x1e4) = 1" in b and "0x2a4" in b, "")
    w("+0x1f4 write sites inside these init bodies do not isolate a queue producer -> open.")

    w("")
    w("## (7) bit22 local scan (OR [reg+0x28], 0x400000)")
    hits = []
    for sname, sva, _vsz, raw, rsz in pe.sections:
        if sname != ".text":
            continue
        # disp8 form: 81 4x 28 00 00 40 00  (mod=01, reg=001, disp8=0x28, imm32=0x400000)
        for k in range(raw, raw + rsz - 6):
            if pe.b[k + 1] == 0x28 and pe.b[k + 2:k + 6] == b"\x00\x00\x40\x00":
                if pe.b[k - 1] == 0x81 and 0x48 <= pe.b[k] <= 0x4F:
                    hits.append(hex(pe.image_base + sva + (k - 1) - raw))
            # disp32 form: 81 8x 28 00 00 00 00 00 40 00
            if pe.b[k + 1:k + 5] == b"\x28\x00\x00\x00" and pe.b[k + 5:k + 9] == b"\x00\x00\x40\x00":
                if pe.b[k - 1] == 0x81 and 0x88 <= pe.b[k] <= 0x8F:
                    hits.append(hex(pe.image_base + sva + (k - 1) - raw))
    w("scan hits: " + (" ".join(sorted(set(hits))) if hits else "NONE in both forms"))
    check("bit22 OR-imm scan: exactly one disp8-form hit 0x6f180b33", sorted(set(hits)) == ["0x6f180b33"], str(hits))
    b22 = json.load(open(os.path.join(raw_dir, "out-20261111150832-job-3123.json"), encoding="utf-8"))
    res22 = json.loads(b22["results"][0]["result"]["content"][0]["text"])["normalized_result"]
    check("bit22 site 0x6f180b33 inside FUN_6f180800 (CDataMgr ctor = HSPRITEUBER pool ctor, E-0134 s3)",
          res22["found"] and res22["procedure"]["address"] == "0x6f180800" and
          res22["procedure"]["body"]["total_bytes"] == 989, json.dumps(res22.get("procedure", {})))
    body22 = json.loads(b22["results"][1]["result"]["content"][0]["text"])["normalized_result"]
    check("FUN_6f180800 body: CDataMgr::vftable write + in_ECX[10] (+0x28) init family",
          "CDataMgr::vftable" in body22 and "in_ECX[10] = 0" in body22, "")
    w("bit22 SETTER CLOSED: set at construction inside FUN_6f180800 (CDataMgr ctor, the same"
      " body E-0134 s3 names HSPRITEUBER pool ctor) -- matches FUN_6f185250 pick predicate.")

    w("")
    w("=" * 78)
    passed = sum(1 for _, ok, _ in CHECKS if ok)
    w("checks: %d/%d passed" % (passed, len(CHECKS)))
    for name, ok, detail in CHECKS:
        w("  [%s] %s %s" % ("PASS" if ok else "FAIL", name, ("(" + detail + ")") if detail and not ok else ""))
    w("")
    w("open items (final, line-level):")
    w("  - +0x10e producer (queue filler): pending-object class constructor not pinned;")
    w("    consumers documented, container init family homogeneous.")
    w("  - bit22 setter: no OR-imm hit in either form -> composed-mask/register form;")
    w("    needs field +0x28 write-site xrefs on the sprite host class.")
    w("  - FUN_6f339500 identity (callback slot, non-function).")
    txt = "\n".join(L) + "\n"
    open(out_path, "w", encoding="utf-8", newline="\n").write(txt)
    print("checks %d/%d" % (passed, len(CHECKS)))
    print("sha256 " + hashlib.sha256(txt.encode()).hexdigest())


if __name__ == "__main__":
    main()
