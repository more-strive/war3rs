# probe_e0152_edge_closeout.py v1 -- E-0152 edge closeout of the asset-chain line
# (bridge raws e152a/b/c; small consolidation knife)
#
# Facts:
#   (1) queue-getter FUN_6f291d50 consumer set == 8 sites (0x6f291e00/0x6f2975d0/
#       0x6f297830/0x6f2c91f0/0x6f2cdf10/0x6f2cdf80/0x6f2d62a0/0x6f2dc060);
#       the request PRODUCER is most likely among the 0x6f2cxxx glue-band trio
#       (registered as candidates, not decompiled this knife).
#   (2) 15 sink-band +0x1f4 write sites resolve to 15 DISTINCT container
#       functions (shared offset across classes; no single queue-fill site);
#       FUN_6f2902c0 = 9089-ch init-style body (2048 B stack buffer),
#       FUN_6f292420 = 4415-ch init (0x2a4 B alloc) -- sink-band shortcut
#       does not converge; queue class identity needs the container-class route.
#   (3) ERATTA for E-0151: FUN_6f324bd0 is a RANDOM-PITCH helper
#       (gate (this+0x40)&0x1000 -> FUN_6f199400 PRNG -> pitch between
#       +0x30 base and +/-0x34 range), NOT a load-prepare call.
#   (4) callback table @0x6f989bf0 = [0x6f33dcd0 (1663 ch, flags 0xc0100),
#       0x6f33ddd0 (1219 ch, gate DAT_6fbe61dc&1, flags 0xc0101),
#       0x6f339500 (decompile ERROR -- no evidence), 0x6f33ddd0];
#       node+0x1c success-side backfill NOT found in these two -> still open.
#   (5) bit22 hosts: FUN_6f182c60 = pool create-use-release wrapper
#       (FUN_6f04f220 gate -> FUN_6f185250 alloc -> FUN_6f184e50 use ->
#       FUN_6f04f1a0 release); FUN_6f6bd110 = model-band body writing
#       +0x20/+0x24 = -1 (band 0x6f6bxxxx); bit22 SETTER still open.
#
# Usage: python -X utf8 probe_e0152_edge_closeout.py <Game.dll> <raw_dir> <summary.txt>
# Determinism: two consecutive runs same sha256.
import hashlib
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0147_s3_prep import GAME_SHA256

RAW_BASENAMES = [
    "out-20261111145925-e152a-sink-band-4ti3.json",
    "out-20261111145926-e152b-backfill-bit22-go1v.json",
    "out-20261111150009-e152c-class-anchor-3nv7.json",
]
SINK_SITES = ["0x6f290313", "0x6f29256b", "0x6f292ab5", "0x6f293345", "0x6f293d6c",
              "0x6f29414c", "0x6f29435c", "0x6f29470c", "0x6f29b7b5", "0x6f29b8a6",
              "0x6f29bbbf", "0x6f29bc3e", "0x6f29bcf8", "0x6f29bda1", "0x6f29cf3f"]
CHECKS = []


def check(name, ok, detail=""):
    CHECKS.append((name, bool(ok), detail))


def main():
    _dll, raw_dir, out_path = sys.argv[1], sys.argv[2], sys.argv[3]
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
    check("25 bridge calls: 24 subject-pinned + 1 declared isError (0x6f339500)",
          total == 25 and err == 1 and subj_bad == 0,
          "total=%d err=%d subj_bad=%d" % (total, err, subj_bad))

    def get(tag, tool, key, value):
        for call, nr, _inner in raws[tag]:
            if call["tool"] == tool and call["args"].get(key) == value:
                return nr
        return None

    L = []
    w = L.append
    w("=" * 78)
    w("E-0152 edge closeout (probe v1)")
    w("=" * 78)

    w("")
    w("## (1) queue getter consumers (FUN_6f291d50, from e151 one-shot pdl2)")
    # re-derive from the e151 one-shot raw kept in repo
    pd = json.load(open(os.path.join(raw_dir, "out-20261111145324-job-pdl2.json"), encoding="utf-8"))
    qcallers = None
    for r in pd["results"]:
        if r["call"]["tool"] == "procedure_callers":
            qcallers = json.loads(r["result"]["content"][0]["text"])["normalized_result"]
    expect = ["0x6f291e00", "0x6f2975d0", "0x6f297830", "0x6f2c91f0", "0x6f2cdf10",
              "0x6f2cdf80", "0x6f2d62a0", "0x6f2dc060"]
    check("FUN_6f291d50 callers == 8 consumers (incl. case2 body 0x6f2d62a0)",
          sorted(qcallers) == sorted(expect), str(qcallers))
    w("consumers: " + " ".join(sorted(qcallers)))
    w("producer candidates (glue band, NOT decompiled this knife): 0x6f2c91f0/0x6f2cdf10/0x6f2cdf80")

    w("")
    w("## (2) sink-band +0x1f4 sites -> 15 distinct containers")
    pairs = []
    for site in SINK_SITES:
        nr = get("e152a", "resolve_containing_procedure", "address", site)
        pairs.append((site, nr["procedure"]["address"] if nr and nr.get("found") else "NONE"))
    check("all 15 sites resolve, 15 DISTINCT containers (shared offset, no single fill site)",
          len({c for _s, c in pairs}) == 15 and all(c != "NONE" for _s, c in pairs), "")
    for s, c in pairs:
        w("  %s -> %s" % (s, c))
    big1 = get("e152c", "procedure_pseudo_code", "procedure", "0x6f2902c0")
    big2 = get("e152c", "procedure_pseudo_code", "procedure", "0x6f292420")
    check("FUN_6f2902c0 = 9089-ch init-style body (2048 B stack buffer, this+0x10 |= 2)",
          len(big1) > 8000 and "local_808" in big1 and "| 2" in big1, str(len(big1)))
    check("FUN_6f292420 = 4415-ch init (this+0x1e4=1, Ordinal_401 0x2a4 alloc)",
          len(big2) > 4000 and "0x1e4" in big2 and "0x2a4" in big2, str(len(big2)))

    w("")
    w("## (3) ERATTA for E-0151: FUN_6f324bd0 = random-pitch helper")
    ph = get("e152b", "procedure_pseudo_code", "procedure", "0x6f324bd0")
    check("FUN_6f324bd0: gate (this+0x40)&0x1000 -> FUN_6f199400 PRNG -> pitch in [+0x30, +/-0x34]",
          "0x1000" in ph and "FUN_6f199400" in ph and "0x34" in ph and "0x30" in ph, "")
    w("E-0151 (2) note called FUN_6f324bd0 a 'load-prepare' by inference -- WRONG;")
    w("it computes a random pitch variant for the sound object. Load attempt remains FUN_6f144e30.")

    w("")
    w("## (4) callback table @0x6f989bf0")
    rb = get("e152b", "read_bytes", "address", "0x6f989bf0")
    bx = rb["bytes_hex"]
    # little-endian dwords: d0dc336f->0x6f33dcd0, d0dd336f->0x6f33ddd0, 0095336f->0x6f339500
    check("table bytes -> [0x6f33dcd0, 0x6f33ddd0, 0x6f339500, 0x6f33ddd0]",
          bx == "d0dc336fd0dd336f0095336fd0dd336f", bx)
    d0 = get("e152c", "procedure_pseudo_code", "procedure", "0x6f33dcd0")
    d1 = get("e152c", "procedure_pseudo_code", "procedure", "0x6f33ddd0")
    check("FUN_6f33dcd0 = sound helper (this null gate, flags 0xc0100)",
          "0xc0100" in d0, "")
    check("FUN_6f33ddd0 = sound helper (gate DAT_6fbe61dc&1, flags 0xc0101)",
          "DAT_6fbe61dc & 1" in d1 and "0xc0101" in d1, "")
    e9500 = get("e152c", "procedure_pseudo_code", "procedure", "0x6f339500")
    check("FUN_6f339500 decompile FAILED (isError recorded, no evidence claimed)",
          isinstance(e9500, dict) and e9500.get("__error__") is not None, "")
    w("node+0x1c success-side backfill NOT in these helpers -> open.")

    w("")
    w("## (5) bit22 hosts")
    h1 = get("e152c", "procedure_pseudo_code", "procedure", "0x6f182c60")
    check("FUN_6f182c60 = pool create-use-release wrapper (6f04f220 gate -> 6f185250 alloc ->"
          " 6f184e50 use -> 6f04f1a0 release)",
          "FUN_6f04f220" in h1 and "FUN_6f185250" in h1 and "FUN_6f184e50" in h1, "")
    h2 = get("e152c", "procedure_pseudo_code", "procedure", "0x6f6bd110")
    check("FUN_6f6bd110 = model-band body (0x6f6bxxxx; writes +0x20/+0x24 = -1 init)",
          "in_ECX[9] = -1" in h2 and "in_ECX[8] = -1" in h2, "")
    w("bit22 SETTER still open (register/composed-mask form).")

    w("")
    w("=" * 78)
    passed = sum(1 for _, ok, _ in CHECKS if ok)
    w("checks: %d/%d passed" % (passed, len(CHECKS)))
    for name, ok, detail in CHECKS:
        w("  [%s] %s %s" % ("PASS" if ok else "FAIL", name, ("(" + detail + ")") if detail and not ok else ""))
    w("")
    w("open items (line-level, all registered in e0151/e0152):")
    w("  - +0x10e producer: decompile glue-band trio 0x6f2c91f0/0x6f2cdf10/0x6f2cdf80;")
    w("    container-class identity for the this+0x1F4 queue.")
    w("  - node+0x1c success-side backfill (audio load-success band).")
    w("  - bit22 setter (field +0x28 write sites on the sprite host class).")
    txt = "\n".join(L) + "\n"
    open(out_path, "w", encoding="utf-8", newline="\n").write(txt)
    print("checks %d/%d" % (passed, len(CHECKS)))
    print("sha256 " + hashlib.sha256(txt.encode()).hexdigest())


if __name__ == "__main__":
    main()
