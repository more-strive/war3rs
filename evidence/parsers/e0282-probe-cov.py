# -*- coding: utf-8 -*-
# e0282-probe-cov.py — 三图拼名在档率（loadfail 预测；复用 threemaps 探针装载面）
import os
import struct
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch

CORPUS = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone"
war3 = Arch("war3.mpq", 0, os.path.join(CORPUS, "war3.mpq"))
patch = Arch("War3Patch.mpq", 0, os.path.join(CORPUS, "War3Patch.mpq"))
MAPS = ["(2)BootyBay.w3m", "(12)IceCrown.w3m", "(3)Forestwalk.w3m"]


def read_eff(name):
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


ecols, erows = parse_slk(read_eff(b"Units\\DestructableData.slk"))
dcols, drows = parse_slk(read_eff(b"Doodads\\Doodads.slk"))
efile = next(x for x, v in ecols.items() if v == "file")
enumv = next(x for x, v in ecols.items() if v == "numVar")
elw = next(x for x, v in ecols.items() if v == "lightweight")
dfile = next(x for x, v in dcols.items() if v == "file")
dnumv = next(x for x, v in dcols.items() if v == "numVar")
ekey = next(x for x, v in ecols.items() if v == "DestructableID")
dkey = next(x for x, v in dcols.items() if v == "doodID")


def get_row(rows, kx, rid):
    return next((r for r in rows.values() if r.get(kx) == rid), None)


def mpq_has(path):
    b, e = war3.read_file(path.encode("latin-1"))
    if e is None:
        return True
    b, e = patch.read_file(path.encode("latin-1"))
    return e is None


for m in MAPS:
    blob = war3.read_file(m.encode("latin-1"))[0]
    tmp = os.path.join(tempfile.gettempdir(), "e0282_m.w3m")
    open(tmp, "wb").write(blob[0x200:])
    a = Arch("m", 0, tmp)
    doo = a.read_file(b"war3map.doo")[0]
    cnt = struct.unpack_from("<I", doo, 12)[0]
    p = 16
    seen = {}
    for _ in range(cnt):
        typ = doo[p:p + 4].decode("latin-1")
        var = struct.unpack_from("<I", doo, p + 4)[0]
        p += 8 + 28 + 1 + 1 + 4
        seen.setdefault(typ, set()).add(var)
    ok = miss = 0
    samples = []
    for typ, vs in sorted(seen.items()):
        er = get_row(erows, ekey, typ)
        if er is not None:
            f, nv, lw = er.get(efile, ""), int(er.get(enumv, "1")), er.get(elw, "0") == "1"
            for v in vs:
                path = f + (str(v) if nv > 1 else "") + ("S" if lw else "") + ".mdx"
                if mpq_has(path):
                    ok += 1
                else:
                    miss += 1
                    samples.append((typ, v, path))
        else:
            dr = get_row(drows, dkey, typ)
            if dr is None:
                miss += len(vs)
                samples.append((typ, "?", "NO-ROW"))
                continue
            f, nv = dr.get(dfile, ""), int(dr.get(dnumv, "1"))
            for v in vs:
                path = f + (str(v) if nv > 1 else "") + ".mdx"
                if mpq_has(path):
                    ok += 1
                else:
                    miss += 1
                    samples.append((typ, v, path))
    print(m, "ok=%d miss=%d" % (ok, miss), "samples:", samples[:5])
