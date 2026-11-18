# -*- coding: utf-8 -*-
# e0282-probe-threemaps.py v1 — C7 三图选图探针（零桥，纯原版文件读）
# 目的：候选图 doo 族分布（destructable/doodad id×数+lightweight 命中）+
#   拼名在档率（E-0281 机制跨 tileset 覆盖预测）。
# 语料按名提取复用 probe_e0130_mpq_effective.Arch（资产不落盘）。
# 用法: python -I e0282-probe-threemaps.py
import os
import struct
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch

CORPUS = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone"
war3 = Arch("war3.mpq", 0, os.path.join(CORPUS, "war3.mpq"))
patch = Arch("War3Patch.mpq", 0, os.path.join(CORPUS, "War3Patch.mpq"))

lf_all = war3.read_file(b"(listfile)")[0]
MAPS = sorted(n for n in lf_all.decode("latin-1").replace("\r\n", "\n").split("\n")
              if n.lower().endswith((".w3m", ".w3x")))

def read_eff(name):
    if isinstance(name, str):
        name = name.encode("latin-1")
    b, e = patch.read_file(name)
    if e is None:
        return b
    return war3.read_file(name)[0]

def parse_slk(b):
    rows, cols = {}, {}
    px, py = 1, 0
    for ln in b.decode("latin-1").splitlines():
        if not ln.startswith("C;"):
            continue
        x = y = k = None
        for seg in ln[2:].split(";"):
            if seg.startswith("X"):
                x = int(seg[1:])
            elif seg.startswith("Y"):
                y = int(seg[1:])
            elif seg.startswith("K"):
                v = seg[2:] if len(seg) > 2 and seg[1] == '"' else seg[1:]
                k = v.rstrip('"')
        if y is None:
            y = py
        if x is None:
            x = px
        px, py = x, y
        if y == 1 and k is not None:
            cols[x] = k
        elif k is not None:
            rows.setdefault(y, {})[x] = k
    return cols, rows

def col_of(cols, name):
    return next((x for x, v in cols.items() if v == name), None)

ecols, erows = parse_slk(read_eff("Units\\DestructableData.slk"))
dcols, drows = parse_slk(read_eff("Doodads\\Doodads.slk"))
dkey = col_of(dcols, "doodID")
efile = col_of(ecols, "file")
enumv = col_of(ecols, "numVar")
elw = col_of(ecols, "lightweight")
dfile = col_of(dcols, "file")
dnumv = col_of(dcols, "numVar")

def row(rows, cols, key, rid):
    kx = col_of(cols, key)
    return next((r for r in rows.values() if r.get(kx) == rid), None)

for m in MAPS:
    blob, e = war3.read_file(m.encode("latin-1"))
    if e is not None:
        print(m, "MISS")
        continue
    tmp = os.path.join(tempfile.gettempdir(), "e0282_map.w3m")
    open(tmp, "wb").write(blob[0x200:])
    a = Arch("m", 0, tmp)
    doo, e = a.read_file(b"war3map.doo")
    w3e, e2 = a.read_file(b"war3map.w3e")
    if e is not None or doo[:4] != b"W3do":
        print(m, "no doo")
        continue
    ver = struct.unpack_from("<I", doo, 4)[0]
    cnt = struct.unpack_from("<I", doo, 12)[0]
    p = 16
    fam = {}
    lw_ids = set()
    for _ in range(cnt):
        typ = doo[p:p+4].decode("latin-1"); var = struct.unpack_from("<I", doo, p+4)[0]
        p += 8 + 28
        if ver > 5: p += 1
        if ver > 6: p += 1
        if ver > 7:
            ent = struct.unpack_from("<I", doo, p)[0]; p += 4 + 8 * ent
        if ver > 3: p += 4
        if row(drows, dcols, "doodID", typ) is not None:
            fam["doodad"] = fam.get("doodad", 0) + 1
        else:
            er = row(erows, ecols, "DestructableID", typ)
            fam[typ] = fam.get(typ, 0) + 1
            if er is not None and er.get(elw, "0") == "1":
                lw_ids.add(typ)
    tileset = chr(w3e[8]) if e2 is None else "?"
    lw_str = " ".join(f"{t}×{fam[t]}(numVar={row(erows,ecols,'DestructableID',t).get(enumv,'?')})"
                      for t in sorted(lw_ids))
    dd = {k: v for k, v in fam.items() if k != "doodad"}
    print(f"{m}: v{ver} tileset={tileset} count={cnt} doodad={fam.get('doodad',0)} "
          f"destr_ids={len(dd)} lw={lw_str or '-'} top={sorted(dd.items(), key=lambda kv: -kv[1])[:3]}")
