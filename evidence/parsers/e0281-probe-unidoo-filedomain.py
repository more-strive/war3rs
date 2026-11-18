# -*- coding: utf-8 -*-
# e0281-probe-unidoo-filedomain.py v1（投递时点命名 e0278；两度让号 E-0278→w25/E-0279→音频窗后终登 E-0280；raw 名不改） — E-0278 单位/装饰/造物 file 域语料探针（零桥，纯原版文件读）
#
# 依据（体级伪码见 evidence/raw/out-20261118*-e0278*-*.json）：
#   单位 file 读出 FUN_6f6e6780：CUnitDB vt+0x14(objId, 0, buf, cap)（UnitUI e0="file"
#     @0x6f98091c）；fileVerFlags(e1) bit31 → "%s_V%d" 覆写支（DAT_6f950d90=""、
#     DAT_6fb592f0=0xffffffff 静态）。
#   装饰 file 读出 FUN_6f6dab00（活）/FUN_6f6cf930（死=数字 if vt+0x18(objId,9)>1，
#     格式 "%s%s" @0x6f952d1c）；CDoodadDB 字段表 35 项 0x6fa50eb0..0x6fa50f3c。
#   造物 file 读出 FUN_6f6daae0（活=裸）/FUN_6f6cf840（死=数字 if vt+0x18(objId,6)>1
#     + lightweight(e3)≠0 → 'S'（活 param_6=0）/'D'（死）后缀，非装载期门）；
#     运行期合成站 FUN_6f753820（CDoodads vt+0xbc）：variant=rec+0x8、
#     在库门 FUN_6f6d5790(id,1,0) 分流造物/装饰。
#   变体计数：造物=e6 'numVar'、装饰=e9（列名以本探词语料裁决）；
#   预载门=tilesetSpecific（造物 e38/装饰 e32/单位 e31 共享串 @0x6fa5171c）。
# 语料按名提取复用 probe_e0130_mpq_effective.Arch（资产不落盘，纯内存）。
# SLK 解析复用 e0249-probe-scene-chain.py parse_slk_rows（牛耕续格）。
# 输出确定性：固定样本集/固定算法；双跑同 sha256。
# 用法: python -I e0281-probe-unidoo-filedomain.py
import hashlib
import os
import struct
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch

CORPUS = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone"

OUT = []
def emit(s):
    OUT.append(s)

def parse_slk_rows(b):
    rows, cols = {}, {}
    prev_x, prev_y = 1, 0
    for ln in b.decode("latin-1").splitlines():
        if not ln.startswith("C;"):
            continue
        x, y, k = None, None, None
        for seg in ln[2:].split(";"):
            if seg.startswith("X"): x = int(seg[1:])
            elif seg.startswith("Y"): y = int(seg[1:])
            elif seg.startswith("K"):
                v = seg[2:] if len(seg) > 2 and seg[1] == '"' else seg[1:]
                k = v.rstrip('"')
        if y is None: y = prev_y
        if x is None: x = prev_x
        prev_x, prev_y = x, y
        if y == 1 and k is not None:
            cols[x] = k
        elif k is not None:
            rows.setdefault(y, {})[x] = k
    return cols, rows

war3 = Arch("war3.mpq", 0, os.path.join(CORPUS, "war3.mpq"))
patch = Arch("War3Patch.mpq", 0, os.path.join(CORPUS, "War3Patch.mpq"))

def read_effective(name):
    # 生效链：war3.mpq → War3Patch 胜出（E-0130）；返回 (bytes, source_tag)
    b, e = patch.read_file(name)
    if e is None:
        return b, "War3Patch"
    b, e = war3.read_file(name)
    if e is None:
        return b, "war3.mpq"
    return None, None

def mpq_has(path):
    if isinstance(path, str): path = path.encode("latin-1")
    b, e = war3.read_file(path)
    if e is None:
        return len(b)
    b, e = patch.read_file(path)
    if e is None:
        return len(b)
    return None

# ---- §A UnitUI.slk（单位域）----
uslk, src = read_effective(b"Units\\UnitUI.slk")
assert uslk is not None, "UnitUI.slk 缺档"
ucols, urows = parse_slk_rows(uslk)
ukey = next((x for x, v in ucols.items() if v == "unitUIID"), None)
emit("== §A UnitUI.slk（%s 生效）列数=%d" % (src, len(ucols)))
ordered = [ucols[x] for x in sorted(ucols)]
emit("  列序[0..6]=%s" % ordered[:7])
def u_row(rid):
    return next((r for r in urows.values() if r.get(ukey) == rid), None)
for rid in ("hfoo", "hpea", "ogru", "opeo", "Hamg"):
    r = u_row(rid)
    if not r:
        emit("  %s 行缺" % rid); continue
    vals = {c: r.get(x, "") for x, c in ucols.items()}
    emit("  %s: file=%r fileVerFlags=%r tilesetSpecific=%r" % (
        rid, vals.get("file"), vals.get("fileVerFlags"), vals.get("tilesetSpecific")))
    f = vals.get("file", "")
    if f:
        for cand in ("%s.mdx" % f, "%s.mdl" % f):
            n = mpq_has(cand)
            emit("    在档 %-46s %s" % (cand, ("%dB" % n) if n is not None else "MISS"))
# fileVerFlags 值域普查（_V%d 门分母）
flags_hist = {}
for r in urows.values():
    v = next((r.get(x) for x, c in ucols.items() if c == "fileVerFlags"), "")
    flags_hist[v] = flags_hist.get(v, 0) + 1
emit("  fileVerFlags 值域=%s" % dict(sorted(flags_hist.items(), key=lambda kv: (-kv[1], kv[0]))))
# file 列空/下划线统计
fcol = next((x for x, v in ucols.items() if v == "file"), None)
empty = sum(1 for r in urows.values() if not r.get(fcol) or r.get(fcol) == "_")
emit("  file 空/_ 行数=%d / 总行数=%d" % (empty, len(urows)))

# ---- §B Doodads\Doodads.slk（装饰域）----
dslk2, src2 = read_effective(b"Doodads\\Doodads.slk")
assert dslk2 is not None, "Doodads.slk 缺档"
dcols, drows = parse_slk_rows(dslk2)
dkey = next((x for x, v in dcols.items() if v == "doodID"), None)
emit("== §B Doodads\\Doodads.slk（%s 生效）列数=%d" % (src2, len(dcols)))
dordered = [dcols[x] for x in sorted(dcols)]
emit("  列序全表=%s" % dordered)
dfile = next((x for x, v in dcols.items() if v == "file"), None)
def d_row(rid):
    return next((r for r in drows.values() if r.get(dkey) == rid), None)
# BootyBay doo 装饰样本：先开地图容器取 doo 首装饰族 id
blob, err = war3.read_file(b"(2)BootyBay.w3m")
assert err is None and blob[:4] == b"HM3W", ("container", err)
sliced = os.path.join(tempfile.gettempdir(), "e0278_bootybay.mpq")
with open(sliced, "wb") as fh:
    fh.write(blob[0x200:])
m = Arch("container-BootyBay", 0, sliced)
doo, e = m.read_file(b"war3map.doo")
assert e is None and doo[:4] == b"W3do", ("doo", e)
ver, sub = struct.unpack_from("<II", doo, 4)
cnt = struct.unpack_from("<I", doo, 12)[0]
p = 16
recs = []
for _ in range(cnt):
    typ = doo[p:p+4].decode("latin-1"); var = struct.unpack_from("<I", doo, p+4)[0]
    p += 8 + 28
    flags = doo[p] if ver > 5 else 0; p += 1 if ver > 5 else 0
    life = doo[p] if ver > 6 else 100; p += 1 if ver > 6 else 0
    if ver > 7:
        ent = struct.unpack_from("<I", doo, p)[0]; p += 4 + 8 * ent
    tail = struct.unpack_from("<I", doo, p)[0] if ver > 3 else 0; p += 4 if ver > 3 else 0
    recs.append((typ, var, life))
emit("  BootyBay doo ver=%d sub=%d count=%d" % (ver, sub, cnt))
# 族分流：Doodads 行命中=装饰、DestructableData 行命中=造物
destr_src, _ = read_effective(b"Units\\DestructableData.slk")
ecols, erows = parse_slk_rows(destr_src)
ekey = next((x for x, v in ecols.items() if v == "DestructableID"), None)
def e_row(rid):
    return next((r for r in erows.values() if r.get(ekey) == rid), None)
dood_ids, destr_ids = {}, {}
for typ, var, life in recs:
    if d_row(typ) is not None:
        dood_ids[typ] = dood_ids.get(typ, 0) + 1
    elif e_row(typ) is not None:
        destr_ids[typ] = destr_ids.get(typ, 0) + 1
emit("  装饰域 id×数=%s（合 %d）" % (dict(sorted(dood_ids.items())), sum(dood_ids.values())))
emit("  造物域 id×数=%s（合 %d）" % (dict(sorted(destr_ids.items())), sum(destr_ids.values())))
# 装饰域抽样：top3 id 行值+在档形态（numVar/shadow 列=引擎 e9/e12）
for rid in sorted(dood_ids, key=lambda k: -dood_ids[k])[:3]:
    r = d_row(rid)
    vals = {c: r.get(x, "") for x, c in dcols.items()}
    emit("  装饰 %s（×%d）: file=%r numVar=%r shadow=%r walkable=%r" % (
        rid, dood_ids[rid], vals.get("file"), vals.get("numVar"),
        vals.get("shadow"), vals.get("walkable")))
    f = vals.get("file", "")
    if f:
        for cand in ("%s.mdx" % f, "%s0.mdx" % f, "%s1.mdx" % f, "%s0D.mdx" % f, "%s0S.mdx" % f):
            n = mpq_has(cand)
            emit("    在档 %-52s %s" % (cand, ("%dB" % n) if n is not None else "MISS"))
# 装饰 numVar 值域
dnv = {}
for r in drows.values():
    v = next((r.get(x) for x, c in dcols.items() if c == "numVar"), "")
    dnv[v] = dnv.get(v, 0) + 1
emit("  装饰 numVar 值域=%s" % dict(sorted(dnv.items(), key=lambda kv: (-kv[1], kv[0]))[:12]))

# ---- §C DestructableData.slk（造物域·S/D 张力裁决）----
emit("== §C DestructableData.slk 列序[0..10]=%s" % ([ecols[x] for x in sorted(ecols)][:11]))
ltlt = e_row("LTlt")
evals = {c: ltlt.get(x, "") for x, c in ecols.items()} if ltlt else {}
emit("  LTlt 行: file=%r numVar=%r lightweight=%r category=%r tilesetSpecific=%r" % (
    evals.get("file"), evals.get("numVar"), evals.get("lightweight"),
    evals.get("category"), evals.get("tilesetSpecific")))
f = evals.get("file", "")
for cand in ("%s4.mdx" % f, "%s4S.mdx" % f, "%s4D.mdx" % f, "%s.mdx" % f):
    n = mpq_has(cand)
    emit("    在档 %-52s %s" % (cand, ("%dB sha256=%s" % (n, hashlib.sha256(
        (lambda pp: war3.read_file(pp)[0] if war3.read_file(pp)[1] is None else patch.read_file(pp)[0])(cand.encode("latin-1"))
    ).hexdigest())) if n is not None else "MISS"))
# numVar/lightweight 值域普查
nv_hist, lw_hist = {}, {}
for r in erows.values():
    nv = next((r.get(x) for x, c in ecols.items() if c == "numVar"), "")
    lw = next((r.get(x) for x, c in ecols.items() if c == "lightweight"), "")
    nv_hist[nv] = nv_hist.get(nv, 0) + 1
    lw_hist[lw] = lw_hist.get(lw, 0) + 1
emit("  numVar 值域=%s" % dict(sorted(nv_hist.items(), key=lambda kv: (-kv[1], kv[0]))[:12]))
emit("  lightweight 值域=%s" % dict(sorted(lw_hist.items(), key=lambda kv: (-kv[1], kv[0]))))
# lightweight=1 抽样一行看在档形态
def mdx_geos_vrtx(blob):
    # 轻量 MDX 走查：MDLX 容器逐 4CC+size 块；GEOS 内逐子块取 VRTX 计数
    if blob[:4] != b"MDLX":
        return None
    p, end, out = 4, len(blob), []
    while p + 8 <= end:
        tag = blob[p:p+4]; sz = struct.unpack_from("<I", blob, p+4)[0]
        body = p + 8
        if tag == b"GEOS" and body + sz <= end:
            q, qe = body, body + sz
            while q + 8 <= qe:
                st = blob[q:q+4]; ss = struct.unpack_from("<I", blob, q+4)[0]
                if st == b"VRTX":
                    out.append(struct.unpack_from("<I", blob, q+8)[0])
                q += 8 + ss
        p = body + sz
    return out

def read_mpq(path):
    if isinstance(path, str): path = path.encode("latin-1")
    b, e = war3.read_file(path)
    if e is None: return b
    b, e = patch.read_file(path)
    return b if e is None else None

lw1 = next((rid for rid, r in ((r.get(ekey), r) for r in erows.values())
            if next((r.get(x) for x, c in ecols.items() if c == "lightweight"), "") == "1"), None)
if lw1:
    r = e_row(lw1)
    fv = next((r.get(x) for x, c in ecols.items() if c == "file"), "")
    nv = next((r.get(x) for x, c in ecols.items() if c == "numVar"), "1")
    emit("  lightweight=1 样本 %s file=%r numVar=%r" % (lw1, fv, nv))
    if fv:
        hits = {}
        for suf in ("", "S", "D"):
            for n in range(0, 4):
                c2 = "%s%d%s.mdx" % (fv, n, suf)
                sz = mpq_has(c2)
                if sz is not None:
                    hits[c2] = sz
        emit("    变体在档=%s" % dict(sorted(hits.items())))
# LTlt4 三变体 VRTX 计数（S/D 语义裁决）
if ltlt:
    for cand in ("%s4.mdx" % f, "%s4S.mdx" % f, "%s4D.mdx" % f):
        b = read_mpq(cand)
        if b is not None:
            emit("    %s VRTX=%s" % (cand, mdx_geos_vrtx(b)))
# lightweight=0 且 numVar>1 对照行（无后缀族的存在性）
lw0 = next((rid for rid, r in ((r.get(ekey), r) for r in erows.values())
            if next((r.get(x) for x, c in ecols.items() if c == "lightweight"), "") == "0"
            and next((r.get(x) for x, c in ecols.items() if c == "numVar"), "1") not in ("", "1")), None)
if lw0:
    r = e_row(lw0)
    fv0 = next((r.get(x) for x, c in ecols.items() if c == "file"), "")
    nv0 = next((r.get(x) for x, c in ecols.items() if c == "numVar"), "1")
    emit("  lightweight=0×numVar>1 对照 %s file=%r numVar=%r" % (lw0, fv0, nv0))
    if fv0:
        hits0 = {}
        for suf in ("", "S", "D"):
            for n in range(0, min(3, int(nv0 or 1)) + 1):
                c2 = "%s%d%s.mdx" % (fv0, n, suf)
                sz = mpq_has(c2)
                if sz is not None:
                    hits0[c2] = sz
        emit("    在档=%s" % dict(sorted(hits0.items())))
# lightweight=1 全 18 行 id
lw_all = sorted(r.get(ekey) for r in erows.values()
                if next((r.get(x) for x, c in ecols.items() if c == "lightweight"), "") == "1")
emit("  lightweight=1 全 %d 行=%s" % (len(lw_all), lw_all))

print("\n".join(OUT))
