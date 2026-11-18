# -*- coding: utf-8 -*-
"""E-0276 menu model animation/palette/camera corpus anchors (v1).

Zero-bridge corpus probe for the menu animation-evaluation evidence
window. Pins FILE-side mechanical facts over the two real menu
background models so downstream numeric acceptance (interpolation,
node matrices, palette entries, camera transform) has reproducible
inputs that trace to original file bytes, not to our own re-implementation:

  A  SEQS intervals (non-zero starts, loop/non-loop flags) + GLBS durations
  B  per-node key-track census in BONE/HELP: lineType, count, frame-time
     span, non-zero tangent presence, KGRT quaternion asymmetry
  C  PIVT census: count, non-zero entries with node ids
  D  CAMS full fields + KCTR/KTTR/KCRL/KCVS track shapes
  E  multi-bone group samples (geoset group member node ids) for the
     palette acceptance inputs

Section/record semantics source (in-repo, E-0235 fact 7/刀4/刀5):
GEN core [len u32 incl][name 0x50][objectId][parentId][flags]; key track
template [count][lineType][globalSeqId] + frames {time u32, dim f32[,
inTan dim][outTan dim] when lineType>1}; KGTR dim3, KGRT dim4, KGSC dim3.

Input : testdata/WarcraftIIIFrozenThrone archives + w3cli.exe
        (W3CLI env overrides; missing corpus/cli -> skip-with-reason, exit 0).
Output: evidence/summaries/e0276-menu-anim-anchors.txt (deterministic;
        probe prints its sha256 -- double run must print identical bytes).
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
W3CLI = os.environ.get("W3CLI", os.path.join(ROOT, "target", "debug", "w3cli.exe"))
OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0276-menu-anim-anchors.txt"))

MODELS = [
    ("war3.mpq", r"UI\Glues\MainMenu\MainMenu3d\MainMenu3d.mdx", "MainMenu3d"),
    ("War3x.mpq", r"UI\Glues\MainMenu\MainMenu3D_exp\MainMenu3D_exp.mdx", "MainMenu3D_exp"),
]

T = lambda s: int.from_bytes(s.encode("ascii"), "little")
SECS = {
    "VERS": T("VERS"), "SEQS": T("SEQS"), "GLBS": T("GLBS"), "PIVT": T("PIVT"),
    "BONE": T("BONE"), "HELP": T("HELP"), "CAMS": T("CAMS"),
    "GEOS": T("GEOS"), "MTGC": T("MTGC"), "MATS": T("MATS"),
}
GEOS_STRIDE = {
    T("VRTX"): 12, T("NRMS"): 12, T("PTYP"): 4, T("PCNT"): 4,
    T("PVTX"): 2, T("GNDX"): 1, T("MTGC"): 4, T("MATS"): 4,
}
SUB = {"KGTR": T("KGTR"), "KGSC": T("KGSC"), "KGRT": T("KGRT")}
DIM = {SUB["KGTR"]: 3, SUB["KGSC"]: 3, SUB["KGRT"]: 4}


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


def sections(buf):
    """Top-level MDLX walk -> {tag: (count_of_payload_bytes, payload_offset)}."""
    assert buf[:4] == b"MDLX"
    pos = 4
    out = {}
    n = len(buf)
    while pos < n:
        tag, sec = struct.unpack_from("<II", buf, pos)
        pos += 8
        out.setdefault(tag, []).append((sec, pos))
        pos += sec
    return out


def fixed_str(buf, off, size):
    raw = buf[off:off + size]
    z = raw.find(b"\0")
    return raw[:z if z >= 0 else size].decode("ascii", "backslashreplace")


def track_rows(buf, hdr_off, dim):
    """Frames of the key-track template at hdr_off.

    Layout (E-0235 fact 7): [count u32][lineType u32][globalSeqId u32]
    + frames {time u32, dim f32[, inTan dim][outTan dim] when lineType>1}.
    Returns (count, line_type, gseq, rows).
    """
    count, line_type, gseq = struct.unpack_from("<III", buf, hdr_off)
    p = hdr_off + 12
    rows = []
    for _ in range(count):
        t = struct.unpack_from("<I", buf, p)[0]
        p += 4
        vals = struct.unpack_from("<%df" % dim, buf, p)
        p += 4 * dim
        in_t = out_t = None
        if line_type > 1:
            in_t = struct.unpack_from("<%df" % dim, buf, p)
            p += 4 * dim
            out_t = struct.unpack_from("<%df" % dim, buf, p)
            p += 4 * dim
        rows.append((t, vals, in_t, out_t))
    return count, line_type, gseq, rows


def gen_nodes(buf, start, end, tail_dwords=0):
    """Yield (name, objectId, parentId, flags, subtrack_map).

    Sub-block walk: known track tag -> [count][lineType][gseq]+frames
    (no length field); anything else stops the walk for this record.
    """
    tag_of = {v: k for k, v in SUB.items()}
    p = start
    while p < end:
        incl = struct.unpack_from("<I", buf, p)[0]
        rec_end = p + incl
        name = fixed_str(buf, p + 4, 0x50)
        oid, pid, flags = struct.unpack_from("<III", buf, p + 0x54)
        q = p + 0x60
        subs = {}
        while q + 0x10 <= rec_end - tail_dwords * 4:
            t = struct.unpack_from("<I", buf, q)[0]
            if t not in tag_of:
                break
            dim = DIM[t]
            count = struct.unpack_from("<I", buf, q + 4)[0]
            lt = struct.unpack_from("<I", buf, q + 8)[0]
            stride = 4 + dim * 4 * (3 if lt > 1 else 1)
            subs[tag_of[t]] = (count, lt, q + 4, stride, dim)
            q += 0x10 + count * stride
        yield name, oid, pid, flags, subs
        p = rec_end + tail_dwords * 4


def main():
    if not os.path.isdir(CORPUS):
        print("skip-with-reason: corpus missing %s" % CORPUS)
        return 0
    if not os.path.exists(W3CLI):
        print("skip-with-reason: w3cli missing %s" % W3CLI)
        return 0
    L = []
    L.append("E-0276 menu model animation/palette/camera corpus anchors (probe v1)")
    L.append("w3cli=%s" % W3CLI)
    for archive, inner, label in MODELS:
        data = extract(archive, inner)
        if data is None:
            L.append("%s: EXTRACT-FAIL %s!%s" % (label, archive, inner))
            continue
        sha = hashlib.sha256(data).hexdigest()
        L.append("")
        L.append("== %s (%s!%s) %d bytes sha256=%s" % (label, archive, inner, len(data), sha))
        secs = sections(data)

        # A: sequences + global sequences
        for sec, off in secs.get(SECS["SEQS"], []):
            L.append("[A] SEQS %d records" % (sec // 0x84))
            for i in range(sec // 0x84):
                b = off + i * 0x84
                name = fixed_str(data, b, 0x50)
                a, e2 = struct.unpack_from("<II", data, b + 0x50)
                ms, nl = struct.unpack_from("<fI", data, b + 0x58)
                rar = struct.unpack_from("<f", data, b + 0x60)[0]
                L.append("  seq[%d] %-24s interval=[%d,%d) ms=%.6g nonLoop=%u rarity=%.6g"
                         % (i, name, a, e2, ms, nl, rar))
        for sec, off in secs.get(SECS["GLBS"], []):
            vals = struct.unpack_from("<%dI" % (sec // 4), data, off)
            L.append("[A] GLBS %d: %s" % (len(vals), list(vals)))

        # B: BONE/HELP track census
        bone_index = {}
        for secname in ("BONE", "HELP"):
            tag = SECS[secname]
            for sec, off in secs.get(tag, []):
                end = off + sec
                L.append("[B] %s section %dB" % (secname, sec))
                n_lt = {0: 0, 1: 0, 2: 0, 3: 0}
                tan_nz = 0
                quat_asym = 0
                first_kgtr = None
                first_kgrt = None
                cnt = 0
                for name, oid, pid, flags, subs in gen_nodes(
                        data, off, end, tail_dwords=2 if secname == "BONE" else 0):
                    cnt += 1
                    bone_index[oid] = (name, pid, flags, subs)
                    for kind, (c, lt, hdr, stride, dim) in subs.items():
                        if lt in n_lt:
                            n_lt[lt] += 1
                        _, _, _, rows = track_rows(data, hdr, dim)
                        for (t, v, it, ot) in rows:
                            if it and any(x != 0.0 for x in it) and any(x != 0.0 for x in ot):
                                tan_nz += 1
                                break
                        if kind == "KGRT":
                            if any(max(v) != min(v) for (_, v, _, _) in rows):
                                quat_asym += 1
                            if first_kgrt is None and rows:
                                t0, v0, i0, o0 = rows[0]
                                first_kgrt = (name, oid, lt, c, t0, tuple(round(x, 6) for x in v0))
                        if kind == "KGTR":
                            if first_kgtr is None and rows:
                                t0, v0, i0, o0 = rows[0]
                                first_kgtr = (name, oid, lt, c, t0, tuple(round(x, 4) for x in v0))
                L.append("  nodes=%d lineTypeHist={0:%d,1:%d,2:%d,3:%d} tracksWithNonZeroTangent=%d quatTracksAsymmetric=%d"
                         % (cnt, n_lt[0], n_lt[1], n_lt[2], n_lt[3], tan_nz, quat_asym))
                if first_kgtr:
                    L.append("  firstKGTR node=%s id=%d lt=%d n=%d t0=%d v0=%s"
                             % (first_kgtr[0], first_kgtr[1], first_kgtr[2],
                                first_kgtr[3], first_kgtr[4], str(first_kgtr[5])))
                if first_kgrt:
                    L.append("  firstKGRT node=%s id=%d lt=%d n=%d t0=%d q0=%s"
                             % (first_kgrt[0], first_kgrt[1], first_kgrt[2], first_kgrt[3], first_kgrt[4], str(first_kgrt[5])))

        # C: PIVT census
        for sec, off in secs.get(SECS["PIVT"], []):
            n = sec // 12
            nz = []
            for i in range(n):
                v = struct.unpack_from("<3f", data, off + i * 12)
                if any(x != 0.0 for x in v):
                    nz.append((i, tuple(round(x, 4) for x in v)))
            L.append("[C] PIVT count=%d nonZero=%d first3=%s" % (n, len(nz), nz[:3]))

        # D: CAMS
        for sec, off in secs.get(SECS["CAMS"], []):
            end = off + sec
            p = off
            i = 0
            while p < end:
                incl = struct.unpack_from("<I", data, p)[0]
                rec_end = p + incl
                name = fixed_str(data, p + 4, 0x50)
                pos = struct.unpack_from("<3f", data, p + 0x54)
                f3 = struct.unpack_from("<3f", data, p + 0x60)
                tgt = struct.unpack_from("<3f", data, p + 0x6c)
                L.append("[D] cam[%d] %s incl=%d pos=(%.4f,%.4f,%.4f) f32x3=(%.6g,%.6g,%.6g) tgt=(%.4f,%.4f,%.4f)"
                         % (i, name, incl, pos[0], pos[1], pos[2], f3[0], f3[1], f3[2],
                            tgt[0], tgt[1], tgt[2]))
                q = p + 0x78
                while q + 8 <= rec_end:
                    t = struct.unpack_from("<I", data, q)[0]
                    tag_s = bytes.fromhex("%08x" % t)[::-1].decode("ascii", "backslashreplace")
                    if t in (T("KCTR"), T("KTTR")):
                        dim = 3
                        count, lt, _, rows = track_rows(data, q + 4, dim)
                        mid = rows[len(rows) // 2]
                        vmax = max(rows, key=lambda r: max(abs(x) for x in r[1]))
                        L.append("    %s count=%d lt=%d first=(t=%d v=%s) last=(t=%d v=%s)"
                                 % (tag_s, count, lt, rows[0][0],
                                    tuple(round(x, 4) for x in rows[0][1]),
                                    rows[-1][0], tuple(round(x, 4) for x in rows[-1][1])))
                        L.append("      mid=(t=%d v=%s) maxAbs=(t=%d v=%s)"
                                 % (mid[0], tuple(round(x, 4) for x in mid[1]),
                                    vmax[0], tuple(round(x, 4) for x in vmax[1])))
                        if lt > 1:
                            tan = max(rows, key=lambda r: max(abs(x) for x in (r[2] or (0,)) + (r[3] or (0,))))
                            L.append("      tangentMax=(t=%d in=%s out=%s)"
                                     % (tan[0], tuple(round(x, 4) for x in tan[2]),
                                        tuple(round(x, 4) for x in tan[3])))
                        q += 0x10 + count * (4 + dim * 4 * (3 if lt > 1 else 1))
                    elif t in (T("KCRL"), T("KCVS")):
                        count, lt, _, rows = track_rows(data, q + 4, 1)
                        L.append("    %s count=%d lt=%d first=(t=%d v=%.6g) last=(t=%d v=%.6g)"
                                 % (tag_s, count, lt, rows[0][0], rows[0][1][0],
                                    rows[-1][0], rows[-1][1][0]))
                        q += 0x10 + count * (4 + 4 * (3 if lt > 1 else 1))
                    else:
                        unk = struct.unpack_from("<I", data, q + 4)[0]
                        L.append("    sub tag=%s skip=%d" % (tag_s, unk))
                        q += 4 + unk
                p = rec_end
                i += 1

        # F: parent-child pair with non-identity rotations on both sides
        #    (parent x local != local x parent acceptance input)
        def nonident_q(subs):
            st = subs.get("KGRT")
            if not st:
                return None
            c, lt, hdr, stride, dim = st
            _, _, _, rows = track_rows(data, hdr, dim)
            best = None
            for (t, v, _, _) in rows:
                is_ident = all(abs(x) < 1e-6 for x in v[:3]) and abs(v[3] - 1.0) < 1e-6
                if is_ident:
                    continue
                d = max(abs(x) for x in v)
                if best is None or d > best[2]:
                    best = (t, v, d)
            return best

        def main_axis(q):
            v = q[1]
            ax = [abs(v[0]), abs(v[1]), abs(v[2])]
            m = max(ax)
            return ax.index(m) if m > 1e-6 else None

        pair = None
        for oid, (name, pid, flags, subs) in sorted(bone_index.items()):
            if pid not in bone_index:
                continue
            cq = nonident_q(subs)
            if cq is None:
                continue
            pq = nonident_q(bone_index[pid][3])
            if pq is None:
                continue
            ca, pa = main_axis(cq), main_axis(pq)
            if ca is not None and pa is not None and ca != pa:
                pair = (name, oid, pid, bone_index[pid][0], cq, pq)
                break
        if pair:
            L.append("[F] nonCommutePair child=%s(id=%d) parent=%s(id=%d) childQ@t=%d %s parentQ@t=%d %s"
                     % (pair[0], pair[1], pair[3], pair[2], pair[4][0],
                        tuple(round(x, 6) for x in pair[4][1]), pair[5][0],
                        tuple(round(x, 6) for x in pair[5][1])))

        # E: multi-bone group samples (groups with >=2 members)
        for sec, off in secs.get(SECS["GEOS"], []):
            e = off + sec
            p = off
            gi = 0
            shown = 0
            while p < e - 4 and shown < 4:
                incl = struct.unpack_from("<I", data, p)[0]
                gs_end = p + incl
                q = p + 4
                mtgc = mats = None
                gndx = []
                while q + 8 <= gs_end:
                    t, c = struct.unpack_from("<II", data, q)
                    st = GEOS_STRIDE.get(t)
                    if st is None:
                        break
                    if t == SECS["MTGC"]:
                        mtgc = [struct.unpack_from("<I", data, q + 8 + 4 * k)[0] for k in range(c)]
                    elif t == SECS["MATS"]:
                        mats = [struct.unpack_from("<I", data, q + 8 + 4 * k)[0] for k in range(c)]
                    elif t == T("GNDX"):
                        gndx = list(data[q + 8:q + 8 + c])
                    q += 8 + c * st
                if mtgc and mats and any(m >= 2 for m in mtgc) and shown < 4:
                    off_i = 0
                    multi = []
                    for g, m in enumerate(mtgc):
                        if m >= 2:
                            members = mats[off_i:off_i + m]
                            piv = []
                            for sec2, off2 in secs.get(SECS["PIVT"], []):
                                if all(0 <= mid * 12 + 12 <= sec2 for mid in members):
                                    piv = [tuple(round(x, 4) for x in
                                                 struct.unpack_from("<3f", data, off2 + mid * 12))
                                           for mid in members]
                            multi.append((g, members, piv))
                        off_i += m
                    L.append("[E] geoset[%d] groups=%d mats=%d multiSamples=%s gndxMax=%s"
                             % (gi, len(mtgc), len(mats), multi[:2],
                                max(gndx) if gndx else None))
                    shown += 1
                p = gs_end
                gi += 1

    text = "\n".join(L) + "\n"
    with open(OUT, "w", encoding="ascii", newline="\n") as f:
        f.write(text)
    print("sha256 %s" % hashlib.sha256(text.encode("ascii")).hexdigest())
    print("written %s (%d lines)" % (OUT, len(L)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
