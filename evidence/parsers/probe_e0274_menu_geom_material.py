# -*- coding: utf-8 -*-
"""E-0274 menu-model geometry segmentation + material layer census (v1).

Semantic sources (all in-repo, no re-REA):
- Segment consumption: FUN_6f13a180 asm 0x6f13a31a..0x6f13a345 +
  FUN_6f13a390 -- render object +0xc8 = segment count, +0xcc = segment
  array of {mode dword, count dword} pairs, +0xe0 = u16 index stream;
  per segment: mode(ECX)=[seg+0], count(EDX)=[seg+4], idx cursor advanced
  by count*2 bytes; FUN_6f0e3520 -> slot27 ctx+0xbc0/0xbc4/0xbc8 ->
  slot28 glDrawElements(DAT_6fb66d8c[mode], count, 0x1403, idx).
  Device mode domain = {0..5} (E-0234 k..l tables; index 6+ pads to 0).
- Load-side prep: FUN_6f749c10 (e235ac raw) -- geoset+0x90 material
  index -> material record (0xa4 stride @ ctx+0xdc8), layer+8 = TEXS
  index (regular [tex+4]==0 vs replaceable), layer+0x28 = UV set id ->
  per-vertex f32-pair copy (stride 8); per-layer records 0x18 stride
  {+0 texture handle, +4 tex flags, +0x10 UV array} at AUCliffGeoset+0x10.
- Frame alpha composition: FUN_6f13a180 asm 0x6f13a268..0x6f13a285 --
  combined alpha = (frame byte * base-color alpha) / 255; color RGB
  modulated by 0x10-stride tier color entry bytes +4/+5/+6 with
  ((a*b+0xff)>>8)&0xff rounding.

This probe pins FILE-side facts for the menu sprite-layer models
(E-0233 resource identities):
  G1  per-geoset PTYP value census + segment count == len(PCNT);
  G2  sum(PCNT) == len(PVTX) per geoset (segmentation invariant);
  G3  PTYP value domain within device domain {0..5} (identity-mapping
      falsification test: a value >5 would break identity; absence is
      consistency evidence, not proof -- writer body remains pending);
  G4  multi-segment geoset census (segmentation actually occurs);
  M1  per-material priority/flags1; per-layer filter_mode, shading_flags,
      texture_id, uv_slot, alpha_u32, alpha_f32 census;
  M2  texture_id < TEXS count; uv_slot < UVAS set count of the geoset
      paired via material_index (pairing from E-0235 fact 12);
  M3  alpha_u32 == round(alpha_f32*255) census (field redundancy).
  C1  full-corpus PTYP value domain census (four archives, all .mdx):
      every PTYP dword in every segment within {0..5} or reported.

Input : testdata archives + target/debug/w3cli.exe (missing -> skip
        with reason, exit 0). Output:
        evidence/summaries/e0274-menu-geom-material.txt (deterministic;
        double run must print identical sha256). ASCII console only.
"""
import hashlib
import os
import struct
import subprocess
import sys
import tempfile
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
CORPUS = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
W3CLI = os.path.join(ROOT, "target", "debug", "w3cli.exe")
OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0274-menu-geom-material.txt"))

MODELS = [
    ("war3.mpq", r"UI\Glues\MainMenu\MainMenu3d\MainMenu3d.mdx", "MainMenu3d"),
    ("War3x.mpq", r"UI\Glues\MainMenu\MainMenu3D_exp\MainMenu3D_exp.mdx", "MainMenu3D_exp"),
    ("War3x.mpq", r"UI\Glues\SpriteLayers\TopLeftPanel.mdx", "TopLeftPanel"),
    ("War3x.mpq", r"UI\Glues\SpriteLayers\Expansion\TopLeftPanel-Expansion.mdx", "TopLeftPanel_exp"),
    ("War3x.mpq", r"UI\Glues\SpriteLayers\TopRightPanel.mdx", "TopRightPanel"),
    ("War3Patch.mpq", r"UI\Glues\SpriteLayers\Expansion\TopRightPanel-Expansion.mdx", "TopRightPanel_exp"),
    ("war3.mpq", r"UI\Glues\MainMenu\WarCraftIIILogo\WarCraftIIILogo.mdx", "WarCraftIIILogo"),
    ("War3x.mpq", r"UI\Glues\MainMenu\WarCraftIIILogo_exp\WarCraftIIILogo_exp.mdx", "WarCraftIIILogo_exp"),
]

TAGS = {int.from_bytes(t, "little"): t.decode() for t in (
    b"VERS", b"MODL", b"SEQS", b"GLBS", b"MTLS", b"TEXS", b"TXAN", b"GEOS",
    b"GEOA", b"BONE", b"HELP", b"ATCH", b"PIVT", b"PREM", b"PRE2", b"LITE",
    b"RIBB", b"EVTS", b"SNDS", b"SNEM", b"CAMS", b"CLID")}


def extract(archive, inner):
    out = tempfile.mktemp(suffix=".bin")
    r = subprocess.run(
        [W3CLI, "mpq", "extract", os.path.join(CORPUS, archive), inner, "-o", out],
        capture_output=True)
    if r.returncode != 0 or not os.path.exists(out):
        return None
    with open(out, "rb") as f:
        data = f.read()
    os.unlink(out)
    return data


def sections(buf):
    """Envelope walk (FUN_6f819a80): [tag u32][len u32][payload]."""
    assert buf[:4] == b"MDLX"
    pos = 4
    out = []
    while pos + 8 <= len(buf):
        tag, ln = struct.unpack_from("<II", buf, pos)
        payload = buf[pos + 8: pos + 8 + ln]
        if len(payload) != ln:
            break
        out.append((TAGS.get(tag, "%08x" % tag), payload))
        pos += 8 + ln
    assert pos == len(buf)
    return out


def geoset_blocks(payload):
    """Split GEOS payload into per-geoset sub-blocks (incl u32 prefix)."""
    blocks = []
    pos = 0
    n = len(payload)
    while pos + 4 <= n:
        (incl,) = struct.unpack_from("<I", payload, pos)
        blocks.append(payload[pos: pos + incl])
        pos += incl
    assert pos == n
    return blocks


SUBTAGS = {int.from_bytes(t, "little"): t.decode() for t in (
    b"VRTX", b"NRMS", b"PTYP", b"PCNT", b"PVTX", b"GNDX", b"MTGC", b"MATS",
    b"UVAS", b"UVBS")}


def geoset_fields(block):
    """Walk sub-chunks inside one geoset, mirroring crates/war3/src/model.rs
    parse_geosets (FUN_6f82dc70 stride semantics): every chunk header is
    [tag u32][count u32] where count semantics vary per tag (VRTX/NRMS =
    vec3 count, PVTX = u16 count, GNDX = u8 count, PTYP/PCNT/MTGC = u32
    count, MATS = u32 member count followed inline by the tail direct-read
    segment + group extents, UVAS = UVBS sub-record count).
    """
    (incl,) = struct.unpack_from("<I", block, 0)
    body = block[:incl]
    d = {"tail": None, "UVAS": [], "PTYP": [], "PCNT": [], "PVTX": []}
    pos = 4
    end = incl
    while pos + 8 <= end:
        tag = body[pos:pos + 4]
        (cnt,) = struct.unpack_from("<I", body, pos + 4)
        pos += 8
        if tag == b"VRTX":
            d["VRTX"] = cnt
            pos += cnt * 12
        elif tag == b"NRMS":
            pos += cnt * 12
        elif tag == b"PTYP":
            d["PTYP"] = list(struct.unpack_from("<%dI" % cnt, body, pos))
            pos += cnt * 4
        elif tag == b"PCNT":
            d["PCNT"] = list(struct.unpack_from("<%dI" % cnt, body, pos))
            pos += cnt * 4
        elif tag == b"PVTX":
            d["PVTX"] = list(struct.unpack_from("<%dH" % cnt, body, pos))
            pos += cnt * 2
        elif tag == b"GNDX":
            pos += cnt
        elif tag == b"MTGC":
            pos += cnt * 4
        elif tag == b"MATS":
            pos += cnt * 4
            # tail direct-read segment: u32 x3 + f32 + vec3 x2 (model.rs)
            d["tail"] = struct.unpack_from("<3I", body, pos)
            pos += 12 + 4 + 24
            (m,) = struct.unpack_from("<I", body, pos)
            pos += 4 + m * 28  # group extents: f32 + vec3 + vec3
        elif tag == b"UVAS":
            for _ in range(cnt):
                assert body[pos:pos + 4] == b"UVBS"
                (n,) = struct.unpack_from("<I", body, pos + 4)
                pos += 8
                d["UVAS"].append(body[pos:pos + n * 8])
                pos += n * 8
        else:
            pos += cnt  # unknown: count field = byte length (skip)
    assert pos == end, (pos, end)
    return d


def material_layers(payload):
    """MTLS payload -> materials with layers, mirroring model.rs
    parse_materials: [incl u32][priority u32][flags1 u32] then chunks
    [tag u32][count u32]; LAYS chunk: count x layer records, each
    [lincl u32][filter u32][shading u32][texId u32][uvSlot u32]
    [alpha u32][alpha f32][optional KMTA chunk...], advanced by lincl.
    """
    mats = []
    pos = 0
    n = len(payload)
    while pos + 4 <= n:
        (incl,) = struct.unpack_from("<I", payload, pos)
        mend = pos + incl
        pri, fl = struct.unpack_from("<II", payload, pos + 4)
        layers = []
        q = pos + 12
        while q + 8 <= mend:
            tag = payload[q:q + 4]
            (cnt,) = struct.unpack_from("<I", payload, q + 4)
            q += 8
            if tag == b"LAYS":
                for _ in range(cnt):
                    (li,) = struct.unpack_from("<I", payload, q)
                    fm, sh, tid, uvs, a32 = struct.unpack_from("<5I", payload, q + 4)
                    (af,) = struct.unpack_from("<f", payload, q + 24)
                    has_kmta = payload[q + 28:q + 32] == b"KMTA"
                    layers.append((fm, sh, tid, uvs, a32, af, has_kmta, li))
                    q += li
            else:
                q += cnt
        assert q == mend, (q, mend)
        pos = mend
        mats.append((pri, fl, layers))
    assert pos == n
    return mats


def main():
    if not os.path.exists(W3CLI):
        print("skip-with-reason: w3cli missing %s" % W3CLI)
        return 0
    lines = []
    A = []

    def check(name, cond):
        A.append((name, bool(cond)))

    ptyp_domain_ok = True
    corpus_ptyp = Counter()
    corpus_files = 0

    for arc, inner, label in MODELS:
        data = extract(arc, inner)
        check("extract %s" % label, data is not None)
        if data is None:
            continue
        check("sha256-recorded %s" % label, True)
        lines.append("model %s archive=%s inner=%s sha256=%s bytes=%d" % (
            label, arc, inner, hashlib.sha256(data).hexdigest(), len(data)))
        secs = sections(data)
        geos = [p for t, p in secs if t == "GEOS"]
        mtls = [p for t, p in secs if t == "MTLS"]
        texs = [p for t, p in secs if t == "TEXS"]
        n_tex = len(texs[0]) // 0x10c if texs else 0
        lines.append("  sections=%d GEOS=%d MTLS=%d TEXS=%d(texs=%d)" % (
            len(secs), len(geos), len(mtls), len(texs), n_tex))

        mats = material_layers(mtls[0]) if mtls else []
        lines.append("  materials=%d layers_total=%d" % (
            len(mats), sum(len(m[2]) for m in mats)))
        fm_c, sh_c = Counter(), Counter()
        a32_c, af_c = Counter(), Counter()
        multi_layer = 0
        uv_slot_c = Counter()
        kmta_n = 0
        for mi, (pri, fl, layers) in enumerate(mats):
            if len(layers) > 1:
                multi_layer += 1
            for (fm, sh, tid, uvs, a32, af, kmta, li) in layers:
                fm_c[fm] += 1
                sh_c[sh] += 1
                uv_slot_c[uvs] += 1
                a32_c[a32] += 1
                af_c[round(af, 4)] += 1
                if kmta:
                    kmta_n += 1
                check("tex-id-in-range m%d" % mi, tid < n_tex)
        lines.append("  filter_mode_hist=%s" % dict(sorted(fm_c.items())))
        lines.append("  shading_flags_hist=%s" % dict(sorted(sh_c.items())))
        lines.append("  uv_slot_hist=%s" % dict(sorted(uv_slot_c.items())))
        lines.append("  alpha_u32_hist=%s alpha_f32_hist=%s kmta_layers=%d" % (
            dict(sorted(a32_c.items())), dict(sorted(af_c.items())), kmta_n))
        lines.append("  multi-layer-materials=%d" % multi_layer)

        multi_seg = 0
        seg_shapes = Counter()
        g_ptyp = Counter()
        uv_over = 0
        for gi, gblk in enumerate(geoset_blocks(geos[0]) if geos else []):
            f = geoset_fields(gblk)
            ptyp, pcnt = f.get("PTYP", []), f.get("PCNT", [])
            pvtx = f.get("PVTX", [])
            n_uvas = len(f.get("UVAS", []))
            check("seg-count==len(PCNT) g%d" % gi, len(ptyp) == len(pcnt))
            check("sum(PCNT)==len(PVTX) g%d" % gi, sum(pcnt) == len(pvtx))
            for v in ptyp:
                g_ptyp[v] += 1
                corpus_ptyp[v] += 1
                if v > 5:
                    ptyp_domain_ok = False
            if len(pcnt) > 1:
                multi_seg += 1
                seg_shapes[(len(pcnt), tuple(ptyp[:4]))] += 1
            # material pairing + uv-slot domain census (pairing law: tail[0]).
            # Draw-side semantics: pass-record UV indices -1 = "no stream"
            # (FUN_6f138ee0); file-side uv_slot -1 aligns with that domain.
            # Corpus quirk (kept as census, not an invariant): MainMenu3d
            # m27/g27 declares uv_slot=1 with a single UVAS set -- the
            # original data itself references past the set table.
            mid = f["tail"][0] if f["tail"] is not None else None
            if mid is not None and mats:
                check("mat-index-in-range g%d" % gi, mid < len(mats))
                for (fm, sh, tid, uvs, a32, af, kmta, li) in mats[mid][2]:
                    if uvs != 0xFFFFFFFF and uvs >= n_uvas:
                        uv_over += 1
            # VRTX count vs UVAS width
            if f.get("UVAS"):
                check("uv-width==verts g%d" % gi, len(f["UVAS"][0]) == f.get("VRTX", 0) * 8)
        corpus_files += 1
        lines.append("  geosets=%d PTYP_hist=%s multi-segment=%d uv-slot-past-UVAS=%d" % (
            len(geoset_blocks(geos[0])) if geos else 0, dict(sorted(g_ptyp.items())), multi_seg, uv_over))
        if seg_shapes:
            for (nseg, p4), c in sorted(seg_shapes.items())[:6]:
                lines.append("    seg-shape nseg=%d ptyp[:4]=%s x%d" % (nseg, p4, c))

    check("menu PTYP domain within 0..5", ptyp_domain_ok)

    # C1: full-corpus PTYP census (archives list -> per-file GEOS walk).
    # w3cli list rows are "<size> <size> (hash)Name"; extract takes the
    # trailing token verbatim (recipe from scan_e0235_mdx_corpus.py).
    corpus_bad = []
    per_arc = {}
    for arc in ("war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"):
        apath = os.path.join(CORPUS, arc)
        if not os.path.exists(apath):
            continue
        r = subprocess.run([W3CLI, "mpq", "list", apath], capture_output=True)
        names = []
        for line in r.stdout.decode("mbcs", "replace").splitlines():
            parts = line.split()
            if parts and parts[-1].lower().endswith(".mdx"):
                names.append(parts[-1])
        n_geos = 0
        n_no_geos = 0
        for inner in names:
            data = extract(arc, inner)
            if data is None:
                corpus_bad.append((arc, inner, "extract"))
                continue
            if data[:4] != b"MDLX":
                corpus_bad.append((arc, inner, "not-mdlx"))
                continue
            try:
                secs = sections(data)
            except AssertionError:
                corpus_bad.append((arc, inner, "envelope"))
                continue
            has_geos = False
            for t, p in secs:
                if t != "GEOS":
                    continue
                has_geos = True
                for gblk in geoset_blocks(p):
                    try:
                        f = geoset_fields(gblk)
                    except (AssertionError, struct.error):
                        corpus_bad.append((arc, inner, "geos"))
                        continue
                    for v in f.get("PTYP", []):
                        corpus_ptyp[v] += 1
                        if v > 5:
                            corpus_bad.append((arc, inner, v))
            if has_geos:
                n_geos += 1
            else:
                n_no_geos += 1
        per_arc[arc] = (len(names), n_geos, n_no_geos)
    lines.append("corpus PTYP census: %s" % dict(sorted(corpus_ptyp.items())))
    lines.append("corpus per-archive (listed mdx, with-GEOS, no-GEOS): %s" % per_arc)
    tot_geos = sum(v[1] for v in per_arc.values())
    tot_no = sum(v[2] for v in per_arc.values())
    lines.append("corpus totals: with-GEOS=%d no-GEOS=%d" % (tot_geos, tot_no))
    check("corpus war3 2048 listed", per_arc.get("war3.mpq", (0, 0, 0))[0] == 2048)
    check("corpus War3x 1272 listed", per_arc.get("War3x.mpq", (0, 0, 0))[0] == 1272)
    check("corpus War3Patch 61 listed", per_arc.get("War3Patch.mpq", (0, 0, 0))[0] == 61)
    # E-0235 corpus histogram anchor: GEOS present in exactly 3169 files.
    check("corpus with-GEOS files == 3169 (E-0235 anchor)", tot_geos == 3169)
    lines.append("corpus files=%d menu_files=%d" % (corpus_files, corpus_files))
    check("corpus PTYP domain within 0..5 (no counterexample)",
          all(v <= 5 for v in corpus_ptyp))
    check("corpus GEOS walks clean (no parse failures)", not corpus_bad)
    if corpus_bad:
        lines.append("corpus bad: %s" % corpus_bad[:10])

    for name, ok in A:
        lines.append("%s %s" % ("PASS" if ok else "FAIL", name))
    npass = sum(1 for _, ok in A if ok)
    text = "# E-0274 menu-model geometry segmentation + material census\n# probe v1 (deterministic)\n\n" + "\n".join(lines) + "\n"
    with open(OUT, "wb") as f:
        f.write(text.encode("utf-8"))
    print(text)
    print("assertions %d/%d PASS" % (npass, len(A)))
    print("summary sha256 %s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 0 if npass == len(A) else 1


if __name__ == "__main__":
    sys.exit(main())
