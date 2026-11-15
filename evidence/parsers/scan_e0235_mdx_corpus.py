# E-0235 write-window corpus histogram: walk MDLX section envelopes over all
# .mdx files in the four real archives (w3cli mpq list/extract driver).
# ASCII-only output (GBK console). Writes JSON summary next to this script.
import json
import os
import struct
import subprocess
import sys

BASE = r"E:\MigratedData\WorkCode\CodeGame\war3rs\testdata\WarcraftIIIFrozenThrone"
W3CLI = r"E:\MigratedData\WorkCode\CodeGame\war3rs\target\debug\w3cli.exe"
ARCHIVES = ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"]
OUTDIR = r"D:\Temp\e235-extract\mdx-corpus"
TMP = os.path.join(OUTDIR, "tmp-one.mdx")

# Dispatch-table tags from Game.dll FUN_6f81b330 (E-0235 fact 3), LE u32.
KNOWN = {
    0x53524556: "VERS", 0x4c444f4d: "MODL", 0x53514553: "SEQS", 0x53424c47: "GLBS",
    0x534c544d: "MTLS", 0x53584554: "TEXS", 0x4e415854: "TXAN", 0x534f4547: "GEOS",
    0x414f4547: "GEOA", 0x454e4f42: "BONE", 0x504c4548: "HELP", 0x48435441: "ATCH",
    0x54564950: "PIVT", 0x4d455250: "PREM", 0x32455250: "PRE2", 0x4554494c: "LITE",
    0x42424952: "RIBB", 0x53545645: "EVTS", 0x53444e53: "SNDS", 0x4d454e53: "SNEM",
    0x534d4143: "CAMS", 0x44494c43: "CLID",
}

def tag_name(v):
    if v in KNOWN:
        return KNOWN[v]
    b = struct.pack("<I", v)
    if all(32 <= c < 127 for c in b):
        return "UNK:" + b.decode("ascii")
    return "UNK:%08x" % v

def walk(buf):
    """Section-envelope walk per FUN_6f819a80 (skip semantics, no inner parse)."""
    n = len(buf)
    tags = []
    if n < 4 or buf[:4] != b"MDLX":
        return None  # not MDLX
    pos = 4
    while pos < n:
        if n - pos < 8:
            return {"exact": False, "why": "trunc-hdr", "tags": tags}
        tag, sec_len = struct.unpack_from("<II", buf, pos)
        pos += 8
        if sec_len > n - pos:
            return {"exact": False, "why": "sec-overrun", "tags": tags,
                    "bad": tag_name(tag)}
        tags.append((tag_name(tag), sec_len))
        pos += sec_len
    return {"exact": True, "tags": tags}

def main():
    os.makedirs(OUTDIR, exist_ok=True)
    hist = {}
    files_ok = 0
    files_bad = {}
    non_mdlx = 0
    per_archive = {}
    divis = {"SEQS": [0, 0], "TEXS": [0, 0], "SNDS": [0, 0], "GLBS": [0, 0],
             "VERS": [0, 0], "MODL": [0, 0], "PIVT": [0, 0]}
    sample_bad = []
    first_seen = {}
    for arc in ARCHIVES:
        listing = subprocess.run(
            [W3CLI, "mpq", "list", os.path.join(BASE, arc)],
            capture_output=True, text=True, encoding="utf-8", errors="replace")
        names = []
        for line in listing.stdout.splitlines():
            parts = line.split()
            if parts and parts[-1].lower().endswith(".mdx"):
                names.append(parts[-1])
        arc_ok = 0
        for name in names:
            r = subprocess.run(
                [W3CLI, "mpq", "extract", os.path.join(BASE, arc), name, "-o", TMP],
                capture_output=True, text=True)
            if r.returncode != 0 or not os.path.exists(TMP):
                files_bad.setdefault(arc + ":extract", []).append(name)
                continue
            with open(TMP, "rb") as f:
                buf = f.read()
            w = walk(buf)
            if w is None:
                non_mdlx += 1
                continue
            for t, _ in w["tags"]:
                hist[t] = hist.get(t, 0) + 1
                if t not in first_seen:
                    first_seen[t] = arc + "!" + name
            if w["exact"]:
                files_ok += 1
                arc_ok += 1
                for t, ln in w["tags"]:
                    base = t.split(":")[0]
                    if base in divis:
                        divis[base][0] += 1
                        ok = ((base == "SEQS" and ln % 0x84 == 0)
                              or (base == "TEXS" and ln % 0x10C == 0)
                              or (base == "SNDS" and ln % 0x110 == 0)
                              or (base == "GLBS" and ln % 4 == 0)
                              or (base == "VERS" and ln == 4)
                              or (base == "MODL" and ln == 0x174)
                              or (base == "PIVT" and ln % 0xC == 0))
                        if ok:
                            divis[base][1] += 1
            else:
                key = w["why"] + (":" + w.get("bad", "") if w.get("bad") else "")
                files_bad.setdefault(key, []).append(arc + "!" + name)
                if len(sample_bad) < 20:
                    sample_bad.append({"file": arc + "!" + name, "why": w["why"],
                                       "bad": w.get("bad"), "walked": len(w["tags"])})
        per_archive[arc] = {"listed": len(names), "exact": arc_ok}
        print("done", arc, "listed", len(names), "exact", arc_ok, flush=True)
    for k in files_bad:
        files_bad[k] = files_bad[k][:10]
        print("bad", k, "count>=", len(files_bad[k]), flush=True)
    out = {"hist": hist, "files_ok": files_ok, "non_mdlx": non_mdlx,
           "per_archive": per_archive, "divis_ok": divis, "bad": files_bad,
           "sample_bad": sample_bad, "first_seen": first_seen}
    with open(os.path.join(OUTDIR, "histogram.json"), "w") as f:
        json.dump(out, f, indent=1, sort_keys=True)
    print("HISTOGRAM COMPLETE files_ok=%d non_mdlx=%d" % (files_ok, non_mdlx))

if __name__ == "__main__":
    main()
