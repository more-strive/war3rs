# -*- coding: utf-8 -*-
"""E-0235 GNDX->MTGC/MATS matrix-group chain corpus census (v1).

Semantic source = in-repo raw pseudocode of FUN_6f749c10 (CliffGeoset prep
body, e235ac job): per-geoset group count at doc+0x44, group sizes read
from doc+0x58 (MTGC, x4 stride), flattened node-id table at doc+0x68
(MATS) consumed with a running offset, per-group runtime array allocated
at size*2 bytes and filled by u16 copies -- i.e. GNDX is a per-vertex
GROUP index and group members are node ids (u16 domain at runtime).

This probe pins the FILE-side invariants over three corpus models
extracted from the real archives:

  P1  sum(MTGC) == MATS entry count, per geoset;
  P2  max(GNDX) < group count, per geoset (group-index domain);
  P3  non-identity mapping census (groups whose member list != [index]);
  P4  multi-member group census and member-count domain;
  P5  MATS node-id max per file (u8 vs u16 domain evidence).

Input : testdata/WarcraftIIIFrozenThrone archives + target/debug/w3cli.exe
        (missing corpus or cli -> skip-with-reason, exit 0).
Output: evidence/summaries/e0235-gndx-groups.txt (deterministic; the probe
        prints its sha256 -- double run must print identical bytes).
ASCII console output only (GBK discipline).
"""
import hashlib
import os
import struct
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
CORPUS = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
W3CLI = os.path.join(ROOT, "target", "debug", "w3cli.exe")
OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0235-gndx-groups.txt"))

MODELS = [
    ("war3.mpq", r"UI\Glues\MainMenu\MainMenu3d\MainMenu3d.mdx", "MainMenu3d"),
    ("War3x.mpq", r"UI\Glues\MainMenu\MainMenu3D_exp\MainMenu3D_exp.mdx", "MainMenu3D_exp"),
    ("war3.mpq", r"Units\Human\HeroArchMage\HeroArchMage.mdx", "HeroArchMage"),
]

T_VRTX = int.from_bytes(b"VRTX", "little")
T_NRMS = int.from_bytes(b"NRMS", "little")
T_PTYP = int.from_bytes(b"PTYP", "little")
T_PCNT = int.from_bytes(b"PCNT", "little")
T_PVTX = int.from_bytes(b"PVTX", "little")
T_GNDX = int.from_bytes(b"GNDX", "little")
T_MTGC = int.from_bytes(b"MTGC", "little")
T_MATS = int.from_bytes(b"MATS", "little")
T_UVAS = int.from_bytes(b"UVAS", "little")
T_GEOS = int.from_bytes(b"GEOS", "little")


def extract(archive, inner):
    out = tempfile.mktemp(suffix=".mdx")
    r = subprocess.run(
        [W3CLI, "mpq", "extract", os.path.join(CORPUS, archive), inner, "-o", out],
        capture_output=True,
    )
    if r.returncode != 0 or not os.path.exists(out):
        return None
    with open(out, "rb") as f:
        data = f.read()
    os.unlink(out)
    return data


def census(buf):
    """Per-geoset envelope walk (FUN_6f82dc70 stride semantics).

    Returns rows of (geoset_index, mtgc, mats, gndx) or (i, None,..) when
    the geoset carries no group table (corpus: never).
    """
    n = len(buf)
    assert buf[:4] == b"MDLX"
    pos = 4
    rows = []
    while pos < n:
        tag, sec = struct.unpack_from("<II", buf, pos)
        pos += 8
        if tag == T_GEOS:
            e = pos + sec
            p = pos
            gi = 0
            while p < e - 4:
                incl = struct.unpack_from("<I", buf, p)[0]
                gs_end = p + incl
                p += 4
                gs = {}
                while p + 8 <= gs_end:
                    t, c = struct.unpack_from("<II", buf, p)
                    p += 8
                    gs[t] = (c, p)
                    if t in (T_VRTX, T_NRMS):
                        p += c * 12
                    elif t in (T_PTYP, T_PCNT, T_MTGC, T_MATS):
                        p += c * 4
                    elif t == T_GNDX:
                        p += c
                    elif t == T_PVTX:
                        p += c * 2
                    elif t == T_UVAS:
                        p += c * 8
                    if t == T_MATS:
                        break
                mc, mp = gs.get(T_MTGC, (0, None))
                ac, ap = gs.get(T_MATS, (0, None))
                gc, gp = gs.get(T_GNDX, (0, None))
                if mp is None or ap is None:
                    rows.append((gi, None, None, None))
                else:
                    mtgc = [struct.unpack_from("<I", buf, mp + 4 * i)[0] for i in range(mc)]
                    mats = [struct.unpack_from("<I", buf, ap + 4 * i)[0] for i in range(ac)]
                    gndx = list(buf[gp : gp + gc]) if gp else []
                    rows.append((gi, mtgc, mats, gndx))
                p = gs_end
                gi += 1
            break
        pos += sec
    return rows


def main():
    if not os.path.isdir(CORPUS):
        print("skip-with-reason: corpus missing %s" % CORPUS)
        return 0
    if not os.path.exists(W3CLI):
        print("skip-with-reason: w3cli missing %s" % W3CLI)
        return 0
    lines = []
    fail = []
    lines.append("E-0235 GNDX->MTGC/MATS matrix-group chain census (probe v1)")
    lines.append("semantic source: FUN_6f749c10 (e235ac raw, in repo)")
    lines.append("models=%d" % len(MODELS))
    tot_gs = tot_gr = tot_multi = tot_nonid = 0
    for archive, inner, label in MODELS:
        data = extract(archive, inner)
        if data is None:
            lines.append("%s: EXTRACT-FAIL %s!%s" % (label, archive, inner))
            fail.append(label)
            continue
        rows = census(data)
        geosets = 0
        groups = 0
        multi = 0
        nonid = 0
        mats_max = 0
        first_nonid = []
        for gi, mtgc, mats, gndx in rows:
            if mtgc is None:
                fail.append("%s g%d no-group-table" % (label, gi))
                continue
            geosets += 1
            groups += len(mtgc)
            # P1: sum(MTGC) == MATS count.
            if sum(mtgc) != len(mats):
                fail.append("%s g%d sum(MTGC)=%d != MATS=%d" % (label, gi, sum(mtgc), len(mats)))
            # running-offset member slices (FUN_6f749c10 walk).
            off = 0
            for k, sz in enumerate(mtgc):
                members = mats[off : off + sz]
                off += sz
                if len(members) > 1:
                    multi += 1
                if members:
                    mats_max = max(mats_max, max(members))
                if members != [k]:
                    nonid += 1
                    if len(first_nonid) < 4:
                        first_nonid.append((gi, k, members))
            # P2: GNDX domain.
            if gndx and mtgc and max(gndx) >= len(mtgc):
                fail.append("%s g%d GNDX %d >= groups %d" % (label, gi, max(gndx), len(mtgc)))
        lines.append(
            "%s: geosets=%d groups=%d multi_groups=%d non_identity=%d mats_max=%d"
            % (label, geosets, groups, multi, nonid, mats_max)
        )
        for gi, k, members in first_nonid:
            lines.append(
                "  %s non-identity: geoset=%d group=%d members=%s" % (label, gi, k, members)
            )
        tot_gs += geosets
        tot_gr += groups
        tot_multi += multi
        tot_nonid += nonid
    lines.append(
        "TOTAL geosets=%d groups=%d multi=%d non_identity=%d" % (tot_gs, tot_gr, tot_multi, tot_nonid)
    )
    lines.append("VERDICT " + ("FAIL" if fail else "PASS"))
    if fail:
        lines.append("FAILURES " + "; ".join(fail[:16]))
    text = "\n".join(lines) + "\n"
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("wrote %s" % OUT)
    print("sha256 %s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    print(text)
    return 1 if fail else 0


if __name__ == "__main__":
    sys.exit(main())
