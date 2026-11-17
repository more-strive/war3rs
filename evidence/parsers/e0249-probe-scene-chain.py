# -*- coding: utf-8 -*-
# e0249-probe-scene-chain.py v1 — E-0249 场景纵向链语料走查探针（零桥，纯原版文件读）
#
# 依据（体级伪码见 evidence/raw/out-20261117*-ev-scene-chain-20261117_*.json）：
#   w3e 读：FUN_6f72ee70/FUN_6f733490/FUN_6f743820（E-0212 刀15 + E-0249 增补）
#     —— v>=11 头：magic 4B + ver u32 + letter 1B + flag u32 + tileset数 u32 +
#        tileset数×4B id + ref数 u32 + ref数×4B + 宽 u32 + 高 u32 +
#        原点x f32 + 原点y f32（FUN_6f733490 d520×2 float 读 = 世界原点双浮点）
#     —— 0x1c 角点记录（FUN_6f743820 展开定谳）：dword0 = X9<<23 | h14 | Y10<<14
#        （X9/Y10=FUN_6f7712e0 float→int；h14=short_a&0x3fff）、+4=idx<<18|short_b高位、
#        +8=纹理下标(flag低4位)/byte9@+9/byte10@+10、+0xc=旗标位
#   高度采样 FUN_6f71f0c0/FUN_6f7279d0/FUN_6f72c2f0：
#     origin = floatbits((dw>>9 & 0x7fc000)|0x47800000) − 98304.0 （x 同构 >>9、y 取 &0x7fc000）
#     cell = int((world − origin) × 0.0078125)   [1 tile = 128 世界单位]
#     h = h14×0.25 − 2048 + level加成（byte10&0xf ×128.0 + 0.0）+ 悬崖角型加成 + 附加层
#     插值 = min(c0..c3) + Σ(ci−min)·wi，wi=(1−fy)(1−fx)/(1−fy)fx/fy(1−fx)/fy·fx（四角序
#     {0,0},{1,0},{0,1},{1,1} 假设——由 doo rec0 f2 回算对拍检验）
#   doo 放置（E-0229 增补十三事实E-2）：读体 FUN_6f7567e0 循环 u32 4CC + u32 变体 +
#     7×f32 + 1B(v>5) + 行区(v>6: 1B life；v>7 追加条目表) + 尾 u32 记录序号；
#     f2 语义=放置 z；flags&4==0 时引擎装载期用 FUN_6f71f0c0(&f0,7) 重采样覆盖
#     —— rec0 f2=292.625 是引擎算出的地形高度 ⇒ 用本探针公式回算对拍=同空间验收
#   阴影贴印 FUN_6f713920：px = (x−ctx+0xc8)×(W×4)/(ctx+0xd0−ctx+0xc8)（4 px/cell=32 u/px）
#   common.j 相机常量（E-0213 未决2 语料侧）：CAMERA_FIELD_*/CAMERA_MARGIN_* 抽取对照
# 语料按名提取复用 probe_e0130_mpq_effective.Arch（资产不落盘，纯内存）。
# 输出确定性：固定样本集/固定算法；双跑同 sha256。
# 用法: python -I e0249-probe-scene-chain.py
import math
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

def f32(x):
    return struct.unpack("<f", struct.pack("<I", x & 0xFFFFFFFF))[0]

def u32f(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]

# ---- 语料开启（d15 同法：war3.mpq → (2)BootyBay.w3m 切 0x200 → 嵌套 Arch）----
war3 = Arch("war3.mpq", 0, os.path.join(CORPUS, "war3.mpq"))
blob, err = war3.read_file(b"(2)BootyBay.w3m")
assert err is None and blob[:4] == b"HM3W", ("container", err)
sliced = os.path.join(tempfile.gettempdir(), "e0249_bootybay.mpq")
with open(sliced, "wb") as f:
    f.write(blob[0x200:])
m = Arch("container-BootyBay", 0, sliced)

def read(name):
    if isinstance(name, str): name = name.encode("latin-1")
    b, e = m.read_file(name)
    assert e is None, (name, e)
    return b

# ---- w3e 解析（v11 头域序=FUN_6f733230/6f733490 引擎读序）----
w3e = read("war3map.w3e")
assert w3e[:4] == b"W3E!"
ver = struct.unpack_from("<I", w3e, 4)[0]
assert ver == 11
letter = w3e[8]
flag = struct.unpack_from("<I", w3e, 9)[0]
ts_count = struct.unpack_from("<I", w3e, 13)[0]
ids = [w3e[17 + 4 * i:21 + 4 * i] for i in range(ts_count)]
p = 17 + 4 * ts_count
ref_count = struct.unpack_from("<I", w3e, p)[0]; p += 4
p += 4 * ref_count
width = struct.unpack_from("<I", w3e, p)[0]; p += 4
height = struct.unpack_from("<I", w3e, p)[0]; p += 4
origin_x = f32(struct.unpack_from("<I", w3e, p)[0]); p += 4
origin_y = f32(struct.unpack_from("<I", w3e, p)[0]); p += 4
tiles_off = p

emit("== Booty Bay war3map.w3e 头（引擎读序 FUN_6f733490）")
emit("sha256(w3e)=%s" % __import__("hashlib").sha256(w3e).hexdigest())
emit("ver=%d letter=%s flag=%d tileset_count=%d ids=%s" % (
    ver, chr(letter).encode("unicode_escape").decode(), flag, ts_count,
    [i.decode("latin-1") for i in ids]))
emit("ref_count=%d width=%d height=%d origin_x=%.4f origin_y=%.4f tiles_off=%d size=%d" % (
    ref_count, width, height, origin_x, origin_y, tiles_off, len(w3e)))
assert tiles_off + 7 * width * height == len(w3e), "尺寸等式"

# 角点 0x1c 记录展开（FUN_6f743820）：dword0 = X9<<23 | h14 | Y10<<14
corners = []
for idx in range(width * height):
    sa, sb = struct.unpack_from("<HH", w3e, tiles_off + idx * 7)
    fl_b, b9, b10 = w3e[tiles_off + idx * 7 + 4], w3e[tiles_off + idx * 7 + 5], w3e[tiles_off + idx * 7 + 6]
    h14 = sa & 0x3FFF
    tex = fl_b & 0xF
    corners.append({"h14": h14, "tex": tex, "b9": b9, "b10": b10, "sb": sb})

# 原点浮点回检：引擎同款提取式（FUN_6f71f0c0/6f7441f0/6f7178d0 三站一致）
#   dword0 = X9<<23 | h14 | Y10<<14（FUN_6f733490 v>=11 装载形）
#   x = f32((dw>>9 & 0x7fc000)|0x47800000) − 98304.0；y = f32((dw & 0x7fc000)|0x47800000) − 98304.0
X9 = int(origin_x / 128.0) + 256   # world = f32(bits) − 98304 = 128×(n−256) ⇔ n=(w+32768)/128
Y10 = int(origin_y / 128.0) + 256
dw0 = (X9 << 23) | (Y10 << 14)
bx = f32(((dw0 >> 9) & 0x7FC000) | 0x47800000) - 98304.0
by = f32((dw0 & 0x7FC000) | 0x47800000) - 98304.0
emit("origin 反解重构: X9=%d Y10=%d bx=%.4f by=%.4f" % (X9, Y10, bx, by))
assert abs(bx - origin_x) < 0.01 and abs(by - origin_y) < 0.01, "原点重构失配"

def corner_h14(cx, cy):
    return corners[cy * width + cx]["h14"]

def corner_h(cx, cy):
    # FUN_6f7279d0 param&1：h = h14×0.25 − 2048 + (byte10&0xf)×128.0 + DAT_6fbede6c
    # DAT_6fbede6c 静态 .data=0.0，运行期值由语料全量裁决=−256.0（写方 0x6f74 带未逐体，
    # 语料级推断：flat 域 1912/1994 命中，见 miss 特征化段）
    c = corners[cy * width + cx]
    return c["h14"] * 0.25 - 2048.0 + (c["b10"] & 0xF) * 128.0 - 256.0

def corner_tex(cx, cy):
    return corners[cy * width + cx]["tex"]

# ---- 高度采样（FUN_6f71f0c0 param=7 + FUN_6f72c2f0 双线性）----
def sample_z(x, y):
    fx_cell = int((x - origin_x) * 0.0078125)
    fy_cell = int((y - origin_y) * 0.0078125)
    if fx_cell >= width - 1:
        fx_cell = width - 2
    if fy_cell >= height - 1:
        fy_cell = height - 2
    c = [corner_h(fx_cell, fy_cell), corner_h(fx_cell + 1, fy_cell),
         corner_h(fx_cell, fy_cell + 1), corner_h(fx_cell + 1, fy_cell + 1)]
    lo = min(c)
    fx = (x - (origin_x + fx_cell * 128.0)) / 128.0
    fy = (y - (origin_y + fy_cell * 128.0)) / 128.0
    z = lo
    z += (c[0] - lo) * (1 - fy) * (1 - fx)
    z += (c[1] - lo) * (1 - fy) * fx
    z += (c[2] - lo) * fy * (1 - fx)
    z += (c[3] - lo) * fy * fx
    return z, (fx_cell, fy_cell), c

# ---- doo 解析（v7 记录=42B：4CC+variant+7f32+flag+row1B+tail u32）----
doo = read("war3map.doo")
assert doo[:4] == b"W3do"
dver = struct.unpack_from("<I", doo, 4)[0]
dsub = struct.unpack_from("<I", doo, 8)[0]
dcount = struct.unpack_from("<I", doo, 12)[0]
emit("== Booty Bay war3map.doo 头 ver=%d sub=%d count=%d size=%d" % (dver, dsub, dcount, len(doo)))
assert (dver, dsub) == (7, 9)
stride = 4 + 4 + 28 + 1 + 1 + 4
assert 16 + dcount * stride + 8 == len(doo), "doo 尺寸等式"

recs = []
for i in range(dcount):
    off = 16 + i * stride
    t = doo[off:off + 4]
    variant = struct.unpack_from("<I", doo, off + 4)[0]
    f = struct.unpack_from("<7f", doo, off + 8)
    fl_b = doo[off + 36]
    row = doo[off + 37]
    tail = struct.unpack_from("<I", doo, off + 38)[0]
    recs.append((t, variant, f, fl_b, row, tail))

emit("rec0: type=%s variant=%d f=[%.6g %.6g %.6g %.6g %.6g %.6g %.6g] flags=%d row=%d tail=%d" % (
    recs[0][0].decode("latin-1"), recs[0][1],
    recs[0][2][0], recs[0][2][1], recs[0][2][2], recs[0][2][3],
    recs[0][2][4], recs[0][2][5], recs[0][2][6], recs[0][3], recs[0][4], recs[0][5]))
assert recs[0][0] == b"LTlt", "rec0 fourCC 钉值"

# ---- ★同空间验收：rec0 f2（引擎装载期 FUN_6f71f0c0 重采样值）回算对拍 ----
hits = 0
miss = []
for i in range(dcount):
    t, variant, f, fl_b, row, tail = recs[i]
    if fl_b & 4:
        continue  # flags&4 → 引擎跳过重采样（保留文件值）
    z, cell, cc = sample_z(f[0], f[1])
    if abs(z - f[2]) <= 0.13:
        hits += 1
    else:
        miss.append((i, t.decode("latin-1"), f[2], round(z, 4), cell))
emit("同空间对拍：flags&4==0 记录 %d 条，双线性回算命中(≤0.13)=%d 未中=%d" % (
    dcount, hits, len(miss)))
for row_ in miss[:6]:
    emit("  miss rec%d %s f2=%.4f calc=%.4f cell=%s" % row_)
# miss 特征化：四角任一 sb bit14（=rec3 0x80 悬崖形/角型域）或 flag 高位
cliffy = 0
for (i, t, f2, calc, cell) in miss:
    cx, cy = cell
    corners4 = [(cx, cy), (cx + 1, cy), (cx, cy + 1), (cx + 1, cy + 1)]
    if any(corners[(yy * width + xx)]["sb"] & 0x4000 or
           w3e[tiles_off + (yy * width + xx) * 7 + 4] & 0xF0 for (xx, yy) in corners4):
        cliffy += 1
emit("miss 特征化：四角含 sb bit14 或 flag 高位（悬崖/坡道域）=%d/%d" % (cliffy, len(miss)))

# rec0 精确向量
z0, cell0, cc0 = sample_z(recs[0][2][0], recs[0][2][1])
emit("rec0 cell=%s corners_h=%s bilinear=%.6f doo_f2=%.6f diff=%.6f" % (
    cell0, [round(v, 3) for v in cc0], z0, recs[0][2][2], z0 - recs[0][2][2]))
emit("rec0 世界→cell: cx=%.4g cy=%.4g [1 cell=128u]" % (
    (recs[0][2][0] - origin_x) / 128.0, (recs[0][2][1] - origin_y) / 128.0))

# 地形网格顶点域（FUN_6f7178d0）：4×4 细分、z=sample+2.0、DAT_6fb6a67c=32.0
emit("mesh: sub=4x4 spacing=32.0u z_offset=+2.0 顶点域=(W*4+1)x(H*4+1)=%dx%d" % (
    width * 4 + 1, height * 4 + 1))
# 阴影贴印域（FUN_6f713920）：4px/cell
emit("shadow: %dx%d px（4px/cell，32u/px）rec0→px=%.3g,%.3g" % (
    width * 4, height * 4,
    (recs[0][2][0] - origin_x) / 32.0, (recs[0][2][1] - origin_y) / 32.0))

# 纹理下标分布（flag 低 4 位，钳 tileset_count）
from collections import Counter
texs = Counter(c["tex"] for c in corners)
emit("纹理下标分布（角点 flag 低 4 位）: %s" % dict(sorted(texs.items())))
assert max(texs) < 16

# level（byte10 低 4 位）分布
levs = Counter((c["b10"] & 0xF) for c in corners)
emit("level 分布（byte10 低 4 位）: %s" % dict(sorted(levs.items())))

# ---- common.j 相机常量（E-0213 未决2 语料侧闭合）----
cj, e = war3.read_file(b"scripts\\common.j")
assert e is None and b"camerafield" in cj.lower(), "common.j"
txt = cj.decode("utf-8", "replace")
emit("== common.j 相机常量（E-0213 未决2 语料侧）")
for ln in txt.splitlines():
    s = ln.strip()
    if s.startswith("constant") and ("CAMERA_FIELD" in s or "CAMERA_MARGIN" in s):
        emit("  " + s)

# ---- 语料侧：LTlt 行 file 列（对象数据→模型资源链，War3Patch 胜出档 E-0130）----
patch = Arch("War3Patch.mpq", 0, os.path.join(CORPUS, "War3Patch.mpq"))
dslk, e = patch.read_file(b"Units\\DestructableData.slk")
assert e is None, ("DestructableData", e)
def parse_slk_rows(b):
    # 牛耕续格：C; 记录省略 X/Y→携带上一游标值（E-0229 面1 C 记录体「X/Y 省略携带」同构；war3 SLK 行主序）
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
        if y is None:
            y = prev_y
        if x is None:
            x = prev_x
        prev_x, prev_y = x, y
        if y == 1 and k is not None:
            cols[x] = k
        elif k is not None:
            rows.setdefault(y, {})[x] = k
    return cols, rows
cols, rows = parse_slk_rows(dslk)
key_col = next((x for x, v in cols.items() if v == "DestructableID"), None)
file_col = next((x for x, v in cols.items() if v == "file"), None)
ltlt = next((r for r in rows.values() if r.get(key_col) == "LTlt"), None)
emit("== DestructableData.slk（War3Patch 胜出）列 key=%s file=%s" % (key_col, file_col))
emit("  LTlt 行: file=%r" % (ltlt.get(file_col) if ltlt else None,))
assert ltlt and ltlt.get(file_col), "LTlt file 列"

# 扩展名/变体补全语料面：file 列无扩展名；war3.mpq listfile 在档形态 =
# <file><变体数字>[D|S]?.mdx（变体→模型路径映射的语料机制，E-0229 未决16 语料侧）
import hashlib as _h
lf, e3 = war3.read_file(b"(listfile)")
assert e3 is None
names = [n for n in lf.decode("latin-1").split("\r\n")
         if n.startswith(ltlt.get(file_col))]
names.sort()
emit("  listfile 同前缀在档名 %d 个: %s" % (len(names), names))
rec0_variant = recs[0][1]
cand = "%s%d.mdx" % (ltlt.get(file_col), rec0_variant)
data, e4 = war3.read_file(cand.encode("latin-1"))
if e4 is None:
    emit("  rec0(variant=%d,life=%d) 补全命中 %s size=%d sha256=%s" % (
        rec0_variant, recs[0][4], cand, len(data), _h.sha256(data).hexdigest()))
else:
    emit("  rec0 候选 %s 未命中（%s）" % (cand, e4))

print("\n".join(OUT))
