#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44e-f32model.py v1 — 变换/吸附原语的位级模型（E-0300 增补八；逐指令转录自零桥 asm）。

每个函数两套独立实现：纯 Python（struct 往返做 f32 舍入）与 numpy.float32 标量运算；探针断言两者位级相同。
运算次序与结合严格照 asm（float 加法满足交换律，故只钉结合序；乘法两操作数次序无关）。

  rot_matrix(angle, axis, normalize)   = FUN_6f1ad5f0（轴角→4x4）
  mat_mul(a, b)                        = FUN_6f1ab770（out[4i+j] = ((a[j]·b[4i] + a[4+j]·b[4i+1]) + a[8+j]·b[4i+2]) + a[12+j]·b[4i+3]）
  translate(m, v)                      = FUN_6f1ade60（m[12+i] = ((m[i+4]·vy + m[i]·vx) + m[i+8]·vz) + m[12+i]，i=0..2）
  rotate_into(m, angle, axis, normalize) = FUN_6f1ad590（m := mat_mul(m, rot_matrix(...))）
  xform(m, v)                          = FUN_6f1ab630（out_i = ((v0·m[i] + v1·m[i+4]) + v2·m[i+8]) + m[i+12]，i=0..2）
  snap_gate / write_back               = FUN_6f714520
  bilinear(io, h, snap, corners)       = FUN_6f72c2f0（z 双线性；snap≠0 时四角法线双线性＋归一）
  rect_min_layer(...)                  = FUN_6f726380＋FUN_6f7262b0（纯整数：矩形内各格四角层 min/max）

依赖说明（如实）：
  sin/cos：引擎调 MSVCR120 `_libm_sse2_sin_precise`/`_libm_sse2_cos_precise`（双精度）后 cvtsd2ss。本模型用 Python
  math.sin/cos（双精度）再舍入到 f32。对 f32 舍入而言，只要 CRT 结果相对误差远小于 f32 半 ulp（约 6e-8），
  位型就相同——`_precise` 变体满足；探针里打印每个输入的双精度余量（到最近 f32 舍入边界的相对距离）供核对。
  sqrt：SSE2 `sqrtsd` 是 IEEE 正确舍入，Python math.sqrt 同为正确舍入 → 位型与 CRT 无关。
"""
import math
import struct

try:
    import numpy as np
except Exception:  # pragma: no cover
    np = None


def bits(v):
    return struct.unpack("<I", struct.pack("<f", v))[0]


def f_of(b):
    return struct.unpack("<f", struct.pack("<I", b))[0]


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


class Py:
    """纯 Python：双精度算一次再舍入到 f32（p2≥2·p1+2，单次运算无二次舍入误差）。"""
    name = "python-struct"
    zero = 0.0
    one = 1.0

    @staticmethod
    def mul(a, b):
        return f32(a * b)

    @staticmethod
    def add(a, b):
        return f32(a + b)

    @staticmethod
    def sub(a, b):
        return f32(a - b)

    @staticmethod
    def div(a, b):
        return f32(a / b)

    @staticmethod
    def sqrt(x):
        return f32(math.sqrt(float(x)))

    @staticmethod
    def sincos(a):
        return f32(math.sin(float(a))), f32(math.cos(float(a)))


class Np:
    """numpy.float32 标量：逐运算 f32 舍入（独立实现）。"""
    name = "numpy-float32"

    def __init__(self):
        self.zero = np.float32(0.0)
        self.one = np.float32(1.0)

    @staticmethod
    def mul(a, b):
        return float(np.float32(a) * np.float32(b))

    @staticmethod
    def add(a, b):
        return float(np.float32(a) + np.float32(b))

    @staticmethod
    def sub(a, b):
        return float(np.float32(a) - np.float32(b))

    @staticmethod
    def div(a, b):
        return float(np.float32(a) / np.float32(b))

    @staticmethod
    def sqrt(x):
        return float(np.sqrt(np.float32(x)))

    @staticmethod
    def sincos(a):
        return (float(np.float32(math.sin(float(a)))), float(np.float32(math.cos(float(a)))))


# ---------------- 矩阵原语 ----------------

def identity():
    return [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]


def rot_matrix(M, angle, axis, normalize):
    """FUN_6f1ad5f0：ECX=出参阵，EDX=轴，栈=(角, normalize)。normalize==0 → 轴按 1/sqrt((double)(x²+y²+z²)) 归一。"""
    x, y, z = axis
    if normalize == 0:
        len2 = M.add(M.add(M.mul(y, y), M.mul(x, x)), M.mul(z, z))
        inv = M.div(1.0, M.sqrt(len2))
        x, y, z = M.mul(inv, x), M.mul(inv, y), M.mul(inv, z)
    s, c = M.sincos(angle)
    t = M.sub(1.0, c)
    yx, zx, zy = M.mul(y, x), M.mul(z, x), M.mul(z, y)
    xs, ys, zs = M.mul(x, s), M.mul(y, s), M.mul(z, s)
    z0, o1 = M.zero, M.one
    return [
        M.add(M.mul(M.mul(x, x), t), c), M.add(M.mul(t, yx), zs), M.sub(M.mul(t, zx), ys), z0,
        M.sub(M.mul(t, yx), zs), M.add(M.mul(M.mul(y, y), t), c), M.add(M.mul(t, zy), xs), z0,
        M.add(M.mul(t, zx), ys), M.sub(M.mul(t, zy), xs), M.add(M.mul(M.mul(z, z), t), c), z0,
        z0, z0, z0, o1,
    ]


def mat_mul(M, a, b):
    """FUN_6f1ab770：ECX=出参，EDX=b，栈=a。out[4i+j] = ((a[j]·b[4i] + a[4+j]·b[4i+1]) + a[8+j]·b[4i+2]) + a[12+j]·b[4i+3]
    （行主读法：out = b·a）。"""
    out = [M.zero] * 16
    for i in range(4):
        for j in range(4):
            out[4 * i + j] = M.add(M.add(M.add(M.mul(a[j], b[4 * i]), M.mul(a[4 + j], b[4 * i + 1])),
                                    M.mul(a[8 + j], b[4 * i + 2])), M.mul(a[12 + j], b[4 * i + 3]))
    return out


def translate(M, m, v):
    """FUN_6f1ade60：ECX=阵（就地），栈=v{x,y,z}。m[12+i] = ((m[i+4]·vy + m[i]·vx) + m[i+8]·vz) + m[12+i]，i=0..2
    （行主读法：第 4 行 += vᵀ·左上 3x3，即 this := T(v)·this）。"""
    m = list(m)
    vx, vy, vz = v
    for i in range(3):
        m[12 + i] = M.add(M.add(M.add(M.mul(m[i + 4], vy), M.mul(m[i], vx)), M.mul(m[i + 8], vz)), m[12 + i])
    return m


def rotate_into(M, m, angle, axis, normalize):
    """FUN_6f1ad590：ECX=this（就地），栈=(角, 轴指针, normalize)：this := mat_mul(this, R) = R·this，再整阵拷回。"""
    r = rot_matrix(M, angle, axis, normalize)
    return list(mat_mul(M, m, r))


def xform(M, m, v):
    """FUN_6f1ab630：ECX=出参 vec3（返回 EAX=出参），EDX=入参 vec3，栈=阵指针。含平移（第 4 列）。"""
    x, y, z = v
    return [M.add(M.add(M.add(M.mul(x, m[0]), M.mul(y, m[4])), M.mul(z, m[8])), m[12]),
            M.add(M.add(M.add(M.mul(x, m[1]), M.mul(y, m[5])), M.mul(z, m[9])), m[13]),
            M.add(M.add(M.add(M.mul(x, m[2]), M.mul(y, m[6])), M.mul(z, m[10])), m[14])]


def transform_node(M, node, m, with_normals):
    """FUN_6f73e130 数据面：node = dict(pos=[vec3...], nrm=[vec3...])；位置逐顶点就地以阵变换，
    with_normals 时法线以「同角轴纯旋转阵」（内联恒等→FUN_6f1ad590）就地变换。返回新 dict（不改入参）。"""
    pos = [xform(M, m, v) for v in node["pos"]]
    if with_normals:
        # 法线阵 Mn：内联恒等 → FUN_6f1ad590（= mat_mul(恒等, R)）；全程无平移写入
        mn = rotate_into(M, identity(), node["angle"], node["axis"], node["normalize"])
        nrm = [xform(M, mn, v) for v in node["nrm"]]
    else:
        nrm = [list(v) for v in node["nrm"]]
    return {"pos": pos, "nrm": nrm}


def build_matrices(M, pos, angle, axis, normalize):
    """FUN_6f73e130 的两阵：Mv = rotate_into(translate(恒等, pos))（FUN_6f0d0af0＋FUN_6f729040 两次恒等后平移再旋转）；
    Mn = rotate_into(恒等)（仅 param_4≠0 时存在）。返回 (Mv, Mn)。"""
    mv = rotate_into(M, translate(M, identity(), pos), angle, axis, normalize)
    mn = rotate_into(M, identity(), angle, axis, normalize)
    return mv, mn


# ---------------- 吸附 ----------------

def snap_gate(M, dx, dy, flag, k128, k4):
    """FUN_6f714520 前段：返回 (snap, a, c)。a=min(|dx|,|dx−128|)，c=min(|dy|,|dy−128|)；|·| 经双精度再回 f32（=fabsf）。
    flag==0 → snap=0；否则 4.0≤a 或 4.0≤c（或无序）→ snap=0，否则 1。"""
    if flag == 0:
        return 0, None, None
    a = min(abs(dx), abs(M.sub(dx, k128)))
    c = min(abs(dy), abs(M.sub(dy, k128)))
    snap = 0 if (k4 <= a or k4 <= c or a != a or c != c) else 1
    return snap, a, c


def write_back(M, old_z, new_z, eps):
    """FUN_6f714520 尾段：|new_z − old_z| < eps（且有序）→ 不回写；否则回写并返 1。返回 (written, diff)。"""
    diff = abs(M.sub(new_z, old_z))
    if eps > diff:
        return 0, diff
    return 1, diff


def bilinear(M, io, h, snap, corners, k_lo, k_hi, r128):
    """FUN_6f72c2f0：io={x=dx, y=dy, z}（就地改 z），h=四角基面高度（TL,TR,BL,BR），corners=四角法线 4×vec3。
    返回 (z, normal|None, gate_pass)。u=dx/128，v=dy/128；K1≤u≤K2 且 K1≤v≤K2 才生效（NaN 比较不触发退出）。"""
    u, v = M.mul(io[0], r128), M.mul(io[1], r128)
    if k_lo > u or u > k_hi or k_lo > v or v > k_hi:
        return io[2], None, False
    hmin = h[0]
    if hmin > h[1]:
        hmin = h[1]
    if hmin > h[2]:
        hmin = h[2]
    if hmin > h[3]:
        hmin = h[3]
    w1, w0 = M.sub(1.0, v), M.sub(1.0, u)
    t0 = M.mul(M.mul(M.sub(h[0], hmin), w1), w0)
    t1 = M.mul(M.mul(M.sub(h[1], hmin), w1), u)
    t2 = M.mul(M.mul(M.sub(h[2], hmin), v), w0)
    t3 = M.mul(M.mul(M.sub(h[3], hmin), v), u)
    z = M.add(M.add(M.add(M.add(M.add(t0, hmin), t1), t2), t3), io[2])
    if snap == 0:
        return z, None, True
    n = corners
    comp = []
    for k in range(3):
        c0 = M.add(M.mul(M.mul(n[0][k], w1), w0), M.zero)
        acc = M.add(M.mul(M.mul(n[1][k], w1), u), c0)
        acc = M.add(M.mul(M.mul(n[2][k], v), w0), acc)
        comp.append(M.add(M.mul(M.mul(n[3][k], v), u), acc))
    x, y, zz = comp
    len2 = M.add(M.add(M.mul(y, y), M.mul(x, x)), M.mul(zz, zz))
    inv = M.div(1.0, M.sqrt(len2))
    return z, [M.mul(x, inv), M.mul(y, inv), M.mul(zz, inv)], True


# ---------------- 纯整数：矩形层号扫描 ----------------

def cell_min_max(layer, cx, cy):
    """FUN_6f7262b0：格 (cx,cy) 四角（角坐标 (cx,cy),(cx,cy+1),(cx+1,cy),(cx+1,cy+1)）层号 min/max。
    layer(cx, cy) → 层号（byte10 低 nibble）；越界由调用方钳制后再查。"""
    a = [layer(cx, cy), layer(cx, cy + 1), layer(cx + 1, cy), layer(cx + 1, cy + 1)]
    return min(a), max(a)


def rect_min_layer(layer, rect, cap, w, h):
    """FUN_6f726380：rect={r0,c0,r1,c1}；行 ∈ [min(r0,r1), max(r0,r1)]、列 ∈ [min(c0,c1), max(c0,c1)]（闭区间）；
    每格四角坐标钳到 ≤w、≤h；返回 (min 层, max 层)：min 初值=cap 且逐格取 min(cap, 格 min)，max 初值 0。"""
    r_lo, r_hi = min(rect[0], rect[2]), max(rect[0], rect[2])
    c_lo, c_hi = min(rect[1], rect[3]), max(rect[1], rect[3])
    lo, hi = cap, 0
    for c in range(c_lo, c_hi + 1):
        for r in range(r_lo, r_hi + 1):
            cc, rr = min(c, w), min(r, h)
            a, b = cell_min_max(layer, cc, rr)
            lo = min(lo, a)
            hi = max(hi, b)
    return lo, hi
