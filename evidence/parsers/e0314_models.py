# e0314_models.py — E-0314 参考模型（纯 Python 手写模型；不含读盘反汇编）。
#   每个函数对应一个被测引擎体，输入输出按 float32 位级语义写（struct 往返取 f32）。
#   模型来源=probe_e0314_terrain_widget_static.py 所钉的指令读数；与执行台读数不符即回 asm 裁定。
import math
import struct

F32_PI = 3.1415927410125732          # [0x6f95a588]
GATE = 0.4000000059604645           # DAT_6fb593e0
EPS = 0.0010000000474974513         # DAT_6fb59398
EDGE0 = 0.800000011920929           # DAT_6f97b49c
EDGE1 = 0.19999998807907104         # [0x6fa5a948]
END0 = 0.8999999761581421           # [0x6f9517a4]
END1 = 0.10000002384185791          # [0x6fa5a944]


def f32(x):
    try:
        return struct.unpack("<f", struct.pack("<f", x))[0]
    except OverflowError:
        return math.inf if x > 0 else -math.inf


def bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def bits_to_f(b):
    return struct.unpack("<f", struct.pack("<I", b & 0xFFFFFFFF))[0]


def u32(x):
    return x & 0xFFFFFFFF


def i32(x):
    x &= 0xFFFFFFFF
    return x - (1 << 32) if x & 0x80000000 else x


def bswap(v):
    return int.from_bytes(struct.pack("<I", v & 0xFFFFFFFF), "big")


# ----------------------------------------------------------------软浮点（截断式；E-0250 增补三算法的独立移植）
def soft_addsub(ab, bb, negate_b):
    bb ^= (0x80000000 if negate_b else 0)
    ea, eb = ab & 0x7F800000, bb & 0x7F80FFFF & 0x7F800000
    if ea == 0:
        return u32(bb)
    if eb == 0:
        return u32(ab)

    def sig(b):
        s = i32(((b & 0x7FFFFF) | 0x800000) << 1)
        return -s if b >> 31 else s

    sa, sb = sig(ab), sig(bb)
    d = eb - ea
    if d > 0:
        if d >= 23 << 23:
            return u32(bb)
        sa >>= d >> 23
        rexp = eb
    else:
        if d <= -(23 << 23):
            return u32(ab)
        sb >>= (-d) >> 23
        rexp = ea
    total = i32(sa + sb)
    if total == 0:
        return 0
    sign = total & 0x80000000
    mag = abs(total)
    nlz = 32 - mag.bit_length()
    shift = 8 - nlz
    norm = mag >> shift if shift >= 0 else u32(mag << (-shift))
    return u32((norm & 0x7FFFFF) | u32(rexp + (u32(shift - 1) << 23)) | sign)


def soft_sub(a, b):
    return bits_to_f(soft_addsub(bits(a), bits(b), True))


# ----------------------------------------------------------------整数/取整原语
def trunc_from_bits(v):              # FUN_6f052f30：向零截断；|v|<1 → 0
    e = (v >> 23) & 0xFF
    if e < 0x7F:
        return 0
    m = (v & 0x7FFFFF) | 0x800000
    c = 0x96 - e
    m = m >> c if c >= 0 else u32(m << (-c))
    s = -1 if v >> 31 else 0
    return i32((s ^ m) - s)


def floor_bits(v):                   # FUN_6f053a90：向 −∞ 取整（返回 f32 位型）
    e = ((v >> 23) & 0xFF) - 0x7F
    if e < 0:
        return bits(-1.0) if ((v >> 31) & 1) and ((v << 1) & 0xFFFFFFFF) else bits(0.0)
    if e >= 0x17:
        return v
    mask = i32(0x80000000) >> (e + 8)          # 符号扩展掩码：整数位以上的位全 1
    if not (v >> 31) & 1:
        return v & u32(mask)
    m = ((v & 0x7FFFFF) + u32(~mask)) & u32(mask)     # 尾数域运算（负数支 edx 仍是原位型）
    carry = m >> 23
    m &= 0x7FFFFF
    return u32((((v >> 23) & 0xFF) + carry) << 23) | m | 0x80000000


def div32_trick(v):                  # (v ≥ 0x3000000) ? v − 0x2800000 : 0（无符号比较；=浮点 ÷32）
    return u32(v - 0x2800000) if v >= 0x3000000 else 0


def magic_i16(fx):                   # FUN_6f7231a0 取整技巧：|v|+65536 → (bits>>7)&0x7fff → 还原符号 → i16
    sign = (bits(fx) >> 31) & 1              # `shr ecx,0x1f` → 0/1（逻辑移位：符号还原只翻最低位，不取负）
    r = f32(abs(fx) + 65536.0)
    k = (bits(r) >> 7) & 0x7FFF
    k = (k ^ sign) - sign
    k &= 0xFFFF
    return k - 0x10000 if k & 0x8000 else k


def round4(a):
    """FUN_6f7329d0：C 式截断除法 (a+2)/4（负数先 +3）。"""
    v = a + 2
    if v < 0:
        v += 3
    return v >> 2


def cvt_i32(x):                      # FUN_6f7712e0：向零截断取低 dword
    if x != x or x in (math.inf, -math.inf):
        return 0
    return i32(int(x))


# ----------------------------------------------------------------Q1 地形读
def corner_key(x, y, mgr):
    """FUN_6f7231a0：返回角点记录 +4 &0x3ffff（格键），域外 −1。"""
    fx = f32(f32(f32(x - mgr["ox"]) * 0.0078125) + 0.5)
    fy = f32(f32(f32(y - mgr["oy"]) * 0.0078125) + 0.5)
    col = magic_i16(fx)
    row = magic_i16(fy)
    if (col & 0xFFFFFFFF) > mgr["w"] or (row & 0xFFFFFFFF) > mgr["h"]:
        return -1
    return mgr["rec"]((mgr["w"] + 1) * row + col)[1] & 0x3FFFF


def _cell_of_key(key, mgr):
    row, col = key // (mgr["w"] + 1), key % (mgr["w"] + 1)
    if col > mgr["w"] or row > mgr["h"]:
        return None
    return mgr["rec"]((mgr["w"] + 1) * row + col)


def get_terrain_type(x, y, mgr):
    key = corner_key(x, y, mgr)
    rec = _cell_of_key(key & 0xFFFFFFFF, mgr) if key != -1 else None
    if rec is None:
        return 0
    t = rec[2] & 0xF
    return bswap(mgr["tile_id"](t)) if t < mgr["ntiles"] else 0


def get_terrain_variance(x, y, mgr):
    key = corner_key(x, y, mgr)
    rec = _cell_of_key(key & 0xFFFFFFFF, mgr) if key != -1 else None
    return (rec[2] >> 8 & 0x1F) if rec else 0


def clamp_xy(x, y, mgr):
    """FUN_6f02f150：钳到 [min, max − M]。"""
    hx = soft_sub(mgr["maxx"], mgr["margin"])
    hy = soft_sub(mgr["maxy"], mgr["margin"])
    vx = x if mgr["minx"] <= x else mgr["minx"]
    if vx > hx:
        vx = hx
    vy = y if mgr["miny"] <= y else mgr["miny"]
    if vy > hy:
        vy = hy
    return vx, vy


def get_terrain_cliff_level(x, y, mgr):
    vx, vy = clamp_xy(x, y, mgr)
    ix = trunc_from_bits(div32_trick(bits(soft_sub(vx, mgr["minx"]))))
    iy = trunc_from_bits(div32_trick(bits(soft_sub(vy, mgr["miny"]))))
    if (ix & 0xFFFFFFFF) >= mgr["w1"] or (iy & 0xFFFFFFFF) >= mgr["h1"]:
        return -1
    c = round4(ix)
    r = round4(iy)
    return mgr["rec"]((mgr["w"] + 1) * r + c)[2] >> 16 & 0xF


# ----------------------------------------------------------------Q1 地形写（刷涂）
def weighted_pick(table, rand):
    """FUN_6f7011a0(表=mgr+0xa0, flag=0)：表项 {value, weight}（计数=[mgr+0xa4]）。计数 ≤0 → 0（循环不进、r=1 无人命中）。
    total=Σweight（计数 ≥8 走 SIMD 八路段，1..7 走标量段，结果同）；r=FUN_6f704ee0(1,total)=1+rand()%(total−1)
    （total−1≤0 → 1）；返回首个累计权重 ≥ r 的 value，遍历尽 → 0。"""
    n = len(table)
    if n <= 0:
        return 0
    total = sum(wt for _, wt in table)
    span = i32(total - 1)
    r = 1 if span <= 0 else 1 + rand % span
    cum = 0
    for val, wt in table:
        cum = i32(cum + wt)
        if r <= cum:
            return val
    return 0


def set_terrain_type(x, y, terrain_type, variation, area, shape, mgr, rand_value, ctrl_down=False):
    """返回 (改写角点列表 [(row, col, tileNibble, varNibble, flagsWord)], tileIdx)。
    tileIdx=-1 表示 fourCC 不在 tile 表（低 nibble 写 0xF）；'NOTH' 特例只翻旗位 0x40。"""
    tid = bswap(u32(terrain_type))
    if tid == 0:
        return [], None
    vx, vy = x, y
    if tid == 0x48544F4E:                       # 'NOTH'
        vx, vy = f32(vx - 64.0), f32(vy - 64.0)
    w = mgr["w"]
    key = corner_key(vx, vy, mgr)
    idx = key & 0xFFFFFFFF
    row_c, col_c = idx // (w + 1), idx % (w + 1)
    c0 = col_c - area + 1
    c0 = c0 if c0 > 0 else 0
    c1 = col_c + area - 1
    c1 = c1 if c1 < w else w
    r0 = row_c - area + 1
    r0 = r0 if r0 > 0 else 0
    r1 = row_c + area - 1
    r1 = r1 if r1 < mgr["h"] else mgr["h"]
    is_circle = shape == 0                    # 引擎：shape==0 → 距离判据（圆）；shape≠0 → 无判据（方）
    flag19 = not ctrl_down                      # (pB==0) XOR CtrlDown；native 路径 pB=0
    tidx = -1 if tid == 0x48544F4E else mgr["tile_index"](tid)
    changed = []
    for r in range(r0, r1 + 1):
        for c in range(c0, c1 + 1):
            rec = list(mgr["rec"]((w + 1) * r + c))
            if rec[3] & 1:                      # 边界/锁定角点不动
                continue
            dx, dy = c - col_c, r - row_c
            d = f32(math.sqrt(f32(fsq(f32(float(dy))) + fsq(f32(float(dx))))))
            t = f32(d / f32(float(area - 1))) if area > 1 else d
            if is_circle and t > 1.0:
                continue
            if tid == 0x48544F4E:
                word = (rec[3] | 0x40) if flag19 else (rec[3] & ~0x40)
                new = rec[:3] + [(rec[3] & 0xFFFF0000) | (word & 0xFFFF)] + rec[4:]
                tix_use, var_use = None, None
            else:
                b8 = (rec[2] & 0xFFFFFFF0) | (tidx & 0xF)
                var = variation if variation != -1 else weighted_pick(mgr["var_table"], rand_value)
                b9 = (b8 & 0xFFFFE0FF) | ((var & 0x1F) << 8)
                word = rec[3] & ~0x04
                new = rec[:2] + [b9, (rec[3] & 0xFFFF0000) | (word & 0xFFFF)] + rec[4:]
                tix_use, var_use = tidx & 0xF, var & 0x1F
            if (new[2] & 0xF) == (rec[2] & 0xF) and (new[2] >> 8 & 0x1F) == (rec[2] >> 8 & 0x1F) \
                    and (new[3] & 0xFFFF) == (rec[3] & 0xFFFF):
                continue                        # FUN_6f742d40：等价 → 不写不通知
            mgr["write_rec"]((w + 1) * r + c, new)
            changed.append((r, c, tix_use, var_use, new[3] & 0xFFFF))
    return changed, tidx


# ----------------------------------------------------------------Q2 通行格网
PATHING_MASK = [0xFF, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80]   # 类型 0..7；>7 → 0


def pathing_mask(t):
    return PATHING_MASK[t] if 0 <= t <= 7 else 0


def cell_of(x, y, dom):
    """Set 侧 FUN_6f030690：floor((坐标 − 地图最小值)/32) → (col, row)。"""
    fx = div32_trick(bits(soft_sub(x, dom["minx"])))
    fy = div32_trick(bits(soft_sub(y, dom["miny"])))
    return trunc_from_bits(floor_bits(fx)), trunc_from_bits(floor_bits(fy))


def set_terrain_pathable(x, y, t, flag, dom, pf):
    """flag=true → 清位（可通行）；false → 置位（阻挡）。返回 (是否命中, col, row, mask)。"""
    mask = pathing_mask(t)
    block = 1 if flag == 0 else 0
    col, row = cell_of(x, y, dom)
    if (col & 0xFFFFFFFF) >= pf["w"] or (row & 0xFFFFFFFF) >= pf["h"]:
        return False, col, row, mask
    i = pf["w"] * row + col
    old = pf["cells"](i)
    if block:
        new = (old & 0xFF000000) | u32(mask << 24)
    else:
        new = (old & ~u32(mask << 24)) & 0xFF000000
    pf["set_cell"](i, (old & 0xFFFFFF) | (new & 0xFF000000))
    return True, col, row, mask


def is_terrain_pathable(x, y, t, dom, pf):
    """native 返回值（反转语义）：TRUE ⇔ 被阻挡。返回 (native 返回值, 越界?)。
    格高字节=阻挡位；低 24 位连通域链在本模型里恒为 0xffffff（无链）。"""
    mask = pathing_mask(t)
    col, row = cell_of(x, y, dom)
    if (col & 0xFFFFFFFF) >= pf["w"] or (row & 0xFFFFFFFF) >= pf["h"]:
        return True, True
    cell = pf["cells"](pf["w"] * row + col)
    return bool(cell & u32(mask << 24) & 0xFF000000), False


# ----------------------------------------------------------------Q3 四高度函数（ctx = {px, py, t, s, keys}）
def sdiv(a, b):
    """SSE divss 语义：正确舍入到 f32；÷0 → ±inf（0/0 → −NaN 0xffc00000）。"""
    if b == 0:
        if a == 0:
            return bits_to_f(0xFFC00000)        # SSE 缺省 NaN（负静默 NaN）
        return math.inf if a > 0 else -math.inf
    return f32(a / b)


def clamp01(v):
    if not v < 1.0:
        return 1.0
    if not v > 0.0:
        return 0.0
    return v


def fsq(a):
    return f32(a * a)


def dist2(px, py, kx, ky):
    return sqrtf(f32(fsq(f32(py - ky)) + fsq(f32(px - kx))))


def sqrtf(v):
    """cvtps2pd→_libm_sse2_sqrt_precise→cvtsd2ss：负数 → NaN。"""
    return f32(math.sqrt(v)) if v >= 0 else math.nan


def cosf(v):
    return f32(math.cos(v))


def sinf(v):
    return f32(math.sin(v))


def eval_crater(px, py, t, k, s=0.0):
    tt = clamp01(sdiv(dist2(px, py, k[0], k[1]), k[2]))
    if k[4] > t:                                     # 上升段 t/t1（t == t1 不走此支）
        amp = sdiv(t, k[4])
    elif t > k[5]:                                   # 下落段 1 − (t − t2)/(1 − t2)；t2 == 1 时除 0 → ∓inf
        amp = f32(1.0 - sdiv(f32(t - k[5]), f32(1.0 - k[5])))
    else:
        amp = 1.0
    return -f32(cosf(f32(f32(tt * 0.5) * F32_PI)) * f32(f32(amp * k[3]) + k[6]))


def eval_random(px, py, t, k, s=0.0, raw=0):
    d = dist2(px, py, k[0], k[1])
    if d > k[2]:
        return 0.0
    u = clamp01(sdiv(d, k[2]))
    # FUN_6f770c20：rand() 低 23 位拼成 [1,2) 的 f32，系数 = 2.0 − 该值 ∈ (0,1]（raw=0 → 1.0）
    v = bits_to_f((raw & 0x7FFFFF) | 0x3F800000)
    delta = f32(f32(f32(k[4] - k[3]) * f32(2.0 - v)) + k[3])
    if u > EDGE0:
        delta = f32(delta * f32(1.0 - f32(f32(u - EDGE0) / EDGE1)))
    if t > END0:
        delta = f32(delta * f32(1.0 - f32(f32(t - END0) / END1)))
    return delta


def eval_ripple(px, py, t, k, s=0.0):
    d = dist2(px, py, k[0], k[1])
    inner = f32(k[6] * k[2])
    outer = f32(f32(f32(k[2] - inner) * s) + inner)
    if d > outer:
        return 0.0
    u = clamp01(sdiv(d, k[2]))
    h = -f32(sinf(f32(f32(t * k[5]) + f32(u * k[4]))) * k[3])
    h = f32(h * f32(1.0 - s))
    if k[7] != 0 and not (0.0 > h):
        h = 0.0
    return h


def eval_wave(px, py, t, k, s=0.0):
    """FUN_6f770920（'mvwv'）：点在线段所在直线上的垂足 rx，钳到 [头,尾] 之间的活动段，再按垂距取 (cos+1)·depth/2。
    钳制分支按方向（ex>sx 与否）各写一套，对调后等价于「垂足钳入 [min,max](头x,尾x)」；下面的转录保持 asm 的比较与跳转方向。"""
    sx, sy, ex, ey, radius, depth, frac0, frac1, k8, k9 = k
    dx0, dy0 = f32(px - sx), f32(py - sy)
    along = f32(f32(f32(dy0 * k9) + f32(dx0 * k8)) + 0.0)
    rx = f32(f32(dx0 - f32(along * k8)) + sx)
    ry = f32(f32(dy0 - f32(along * k9)) + sy)
    span = f32(ex - sx)
    slope = sdiv(f32(ey - sy), span)
    head = ex if t > frac1 else f32(f32(sdiv(t, frac1) * span) + sx)
    if frac0 > t:
        tail = sx
    else:
        tail = f32(f32(sdiv(f32(t - frac0), f32(1.0 - frac0)) * span) + sx)

    def on_line(x):
        return x, f32(f32(f32(x - sx) * slope) + sy)

    def block2():
        if tail > rx:
            if ex > sx:
                return on_line(tail)
            return rx, ry
        if not (rx <= tail) and not (sx <= ex):
            return on_line(tail)
        return rx, ry

    if rx > head:
        if ex > sx:
            qx, qy = on_line(head)
        elif not (head <= rx) and not (sx <= ex):   # 两次 jbe 顺次落空才钳头（rx>head 时首个必中 → 必进 block2）
            qx, qy = on_line(head)
        else:
            qx, qy = block2()
    elif head > rx and not (sx <= ex):
        qx, qy = on_line(head)
    else:
        qx, qy = block2()
    d = dist2(px, py, qx, qy)
    if d > radius:
        return 0.0
    u = clamp01(sdiv(d, radius))
    h = f32(f32(cosf(f32(u * F32_PI)) + 1.0) * f32(depth * 0.5))
    if t > END0:
        h = f32(h * f32(1.0 - f32(f32(t - END0) / END1)))
    return -h


# ----------------------------------------------------------------Q3 条目创建 / 逐帧更新 / 求值 / 烘焙
def fdiv(a, b):
    return sdiv(a, b)


def nan_bits():
    try:
        return struct.unpack("<I", struct.pack("<f", math.nan))[0]
    except OverflowError:
        return 0xFFC00000


def cvt_ss(x):
    """有符号 int → float32（cvtdq2ps）。"""
    return f32(i32(x))


def cvtu_ss(x):
    """无符号 int32 → float32（cvtdq2pd + 按符号位加 2^32 的双精度表 + cvtpd2ps；FUN_6f73fa20/FUN_6f73f7a0 的时钟换算）。"""
    return f32(x & 0xFFFFFFFF)


def trunc_div_neg(v):               # cvttss2si（向零截断；NaN → 0x80000000）
    if v != v or v in (math.inf, -math.inf):
        return -2147483648
    return i32(int(v))


def entry_bounds(rect, ox, oy, W, H):
    """rect=(ymin,xmin,ymax,xmax) → (rowA=+0x10,colA=+0x14,rowB=+0x18,colB=+0x1c)。"""
    ymin, xmin, ymax, xmax = rect
    colA = i32(1 - trunc_div_neg(f32(f32(xmin - ox) * -0.0078125)))       # lea edi,[edx+1] 类回绕；NaN → INT_MIN
    colB = trunc_div_neg(f32(f32(xmax - ox) * 0.0078125))
    rowA = i32(1 - trunc_div_neg(f32(f32(ymin - oy) * -0.0078125)))
    rowB = trunc_div_neg(f32(f32(ymax - oy) * 0.0078125))

    def clamp(v, hi):
        return v if (v & 0xFFFFFFFF) <= hi else (hi if v >= 0 else 0)

    return clamp(rowA, H), clamp(colA, W), clamp(rowB, H), clamp(colB, W)


def make_keys(kind, args):
    """native 实参 → (keys 浮点表, desc 字段 dict)。args 按 common.j 参数名顺序。"""
    if kind == "crater":
        x, y, radius, depth, duration, permanent = args
        a5, a6 = 0, 0
        edi = duration + a5
        esi = a6 + edi
        total = esi
        keys = [x, y, radius, depth, fdiv(cvt_ss(duration), cvt_ss(total)), fdiv(cvt_ss(edi), cvt_ss(total)),
                cvt_ss(a6)]
        desc = {"tag": "crat", "n": 7, "total": total, "f10": 0, "f14": 1, "permanent": permanent}
        rect = (f32(y - radius), f32(x - radius), f32(y + radius), f32(x + radius))
        flag = 1
    elif kind == "random":
        x, y, radius, minDelta, maxDelta, duration, updateInterval = args
        keys = [x, y, radius, minDelta, maxDelta]
        desc = {"tag": "rand", "n": 5, "total": duration, "f10": updateInterval, "f14": 1, "permanent": 0}
        rect = (f32(y - radius), f32(x - radius), f32(y + radius), f32(x + radius))
        flag = 1
    elif kind == "ripple":
        x, y, radius, depth, duration, count, spaceWaves, timeWaves, radiusStartPct, limitNeg = args
        keys = [x, y, radius, depth, f32(spaceWaves * F32_PI), f32(timeWaves * F32_PI), radiusStartPct,
                bits_to_f(1 if limitNeg else 0)]       # [edi+0x1c] 直接写实参 dword（非浮点转换）
        desc = {"tag": "ripp", "n": 8, "total": duration, "f10": 0, "f14": count, "permanent": 0}
        rect = (f32(y - radius), f32(x - radius), f32(y + radius), f32(x + radius))
        flag = 1
    elif kind == "wave":
        x, y, dirX, dirY, distance, speed, radius, depth, trailTime, count = args
        ln = sqrtf(f32(fsq(dirX) + fsq(dirY)))
        inv = fdiv(1.0, ln)
        ey = f32(f32(f32(inv * dirY) * distance) + y)
        ex = f32(f32(f32(inv * dirX) * distance) + x)
        neg_dy = bits_to_f(bits(f32(ey - y)) ^ 0x80000000)        # xorps −0.0：仅翻符号位（+0.0 → −0.0）
        dx = f32(ex - x)
        len2 = sqrtf(f32(f32(fsq(dx) + fsq(neg_dy)) + 0.0))
        inv2 = fdiv(1.0, len2)
        ux = f32(inv2 * dx)
        uy = f32(inv2 * neg_dy)
        travel = fdiv(distance, speed)
        travel_ms = trunc_div_neg(f32(travel * 1000.0))           # cvttss2si（inf/NaN → INT_MIN）
        total = i32(travel_ms + trailTime)                         # lea edx,[ecx+eax]
        frac_trail = fdiv(cvt_ss(trailTime), cvt_ss(total))
        frac_move = fdiv(cvt_ss(travel_ms), cvt_ss(total))
        keys = [x, y, ex, ey, radius, depth, frac_trail, frac_move, uy, ux]
        desc = {"tag": "mvwv", "n": 10, "total": total, "f10": 0, "f14": count, "permanent": 0}
        minx, maxx = (x if ex > x else ex), (x if x > ex else ex)   # comiss/ja、comiss/jbe 的取小取大（NaN → 取 ex）
        miny, maxy = (y if ey > y else ey), (y if y > ey else ey)
        rect = (f32(miny - radius), f32(minx - radius), f32(maxy + radius), f32(maxx + radius))
        flag = 0
    else:
        raise ValueError(kind)
    return keys, desc, rect, flag


EVAL = {"crat": eval_crater, "rand": eval_random, "ripp": eval_ripple, "mvwv": eval_wave}


class Entry:
    def __init__(self, handle, keys, desc, rect, flag, now, bounds):
        self.handle = handle
        self.active = 1
        self.permanent = desc["permanent"]
        self.negTotal = 1 if i32(desc["total"]) < 0 else 0        # +0xc：sets（符号位）＝时长为负 → 永不到期
        self.rowA, self.colA, self.rowB, self.colB = bounds
        self.flag = flag
        self.cy = f32(f32(rect[0] + rect[2]) * 0.5)
        self.cx = f32(f32(rect[1] + rect[3]) * 0.5)
        self.half = f32(max(f32(rect[3] - rect[1]), f32(rect[2] - rect[0])) * 0.5)
        self.tag = desc["tag"]
        self.maxLoops = desc["f14"] if desc["f14"] >= 1 else 1
        self.loops = 0
        self.total = i32(abs(i32(desc["total"])))                 # +0x3c：|时长|（INT_MIN 取负仍为 INT_MIN）
        self.start = now
        self.interval = desc["f10"]
        self.lastUpdate = now
        self.keys = keys
        self.stopping = 0
        self.fadeDur = 0
        self.fadeStart = 0
        self.cols = self.colB - self.colA + 1
        self.grid = [0.0] * ((self.rowB - self.rowA + 1) * self.cols)
        self.baked = 0


def corner_xy(rec0):
    px = f32(bits_to_f(((rec0 >> 9) & 0x7FC000) | 0x47800000) - 98304.0)
    py = f32(bits_to_f((rec0 & 0x7FC000) | 0x47800000) - 98304.0)
    return px, py


def deform_eval(e, phase, recs, W, raw_seq):
    """FUN_6f73f7a0：fade 门 → 逐格求值写网格。返回 'deactivated' 或 None。"""
    fade = 1.0
    if e.stopping:
        if e.fadeDur != 0:
            f = fdiv(cvtu_ss(e.now - e.fadeStart), cvtu_ss(e.fadeDur))
            if not f < 1.0:
                f = 1.0
        else:
            f = 1.0
        fade = f32(1.0 - f)
        if f == 1.0:
            e.active = 0
            return "deactivated"
    s = fdiv(f32(cvt_ss(e.loops) + phase), cvt_ss(e.maxLoops))      # addss 的和先落 f32（可为两 f32 的正中点 → 偶数舍入）
    for r in range(e.rowA, e.rowB + 1):
        for c in range(e.colA, e.colB + 1):
            rec0 = recs[(W + 1) * r + c][0]
            if e.flag != 0:
                px, py = corner_xy(rec0)
                d2 = f32(fsq(f32(py - e.cy)) + fsq(f32(px - e.cx)))
                if d2 > f32(e.half * e.half):
                    continue
            else:
                px, py = corner_xy(rec0)
            if e.tag == "rand":
                h = eval_random(px, py, phase, e.keys, s, raw_seq.pop(0) if raw_seq else 0)
            else:
                h = EVAL[e.tag](px, py, phase, e.keys, s)
            if e.stopping:
                h = f32(h * fade)
            e.grid[(r - e.rowA) * e.cols + (c - e.colA)] = h
    return None


def deform_bake(e, recs, W):
    """FUN_6f7232a0：永久形变烘焙——角点 z9 += trunc(4·(基面+偏移+2048))，按 `or` 写回低 14 位（不掩码 new）。"""
    for r in range(e.rowA, e.rowB + 1):
        for c in range(e.colA, e.colB + 1):
            i = (W + 1) * r + c
            rec0 = recs[i][0]
            base = f32(bits_to_f(((rec0 & 0x3FFF) | 0x22C000) << 9) - 6144.0)
            d = e.grid[(r - e.rowA) * e.cols + (c - e.colA)]
            new = cvt_i32(f32(f32(f32(d + base) + 2048.0) * 4.0))
            recs[i] = ((rec0 & 0xFFFFC000) | (new & 0xFFFFFFFF),) + tuple(recs[i][1:])
            e.baked += 1


def deform_step(entries, recs, W, dt, raw_seq, now_holder):
    """FUN_6f73fa20(dm, dt)：时钟按 trunc(dt×1000) 推进；逐活条目：间隔门 → 求相位（越 1 回卷计次）→ 求值 → 到期即收尾。
    到期条件 = 时长非负 ∧ loops ≥ maxLoops（时长为 0：相位恒 1 且 loops 不增 → 不到期；时长为负：回卷计次但不到期）。
    到期收尾 FUN_6f7232a0 无条件调用（不论本帧求值是否因淡出归零已自行失活）：永久 → 按本条目网格烘焙角点；随后失活。
    now_holder=[time]（dm+0x10）。返回事件表 [(entry, kind)]，kind ∈ 'eval'|'deactivated'|'bake'|'end'。"""
    ev = []
    now_holder[0] = i32(now_holder[0] + cvt_i32(f32(dt * 1000.0)))
    now = now_holder[0]
    for e in entries:
        if not e.active:
            continue
        if e.interval != 0 and e.lastUpdate > e.start                 and (now - e.lastUpdate) & 0xFFFFFFFF < e.interval & 0xFFFFFFFF:
            continue
        e.now = now
        phase = 1.0
        if e.total != 0:
            tf = fdiv(cvtu_ss(now - e.start), cvtu_ss(e.total))
            if not tf <= 1.0:
                while True:
                    tf = f32(tf - 1.0)
                    e.loops = i32(e.loops + 1)
                    if not tf > 1.0:
                        break
                e.start = i32(now - cvt_i32(f32(cvt_ss(e.total) * tf)))
            phase = tf
        finished = (e.negTotal == 0) and e.loops >= e.maxLoops
        if finished:
            phase = 1.0
        res = deform_eval(e, phase, recs, W, raw_seq)
        e.lastUpdate = now
        ev.append((e, res or "eval"))
        if finished:
            if e.permanent:
                deform_bake(e, recs, W)
                ev.append((e, "bake"))
            e.active = 0
            ev.append((e, "end"))
    return ev


def deform_stop(entries, handle, duration, now):
    """FUN_6f73df20(dm, handle, duration)：按句柄找活条目（FUN_6f722a60：active≠0 且 handle 相等）；
    找到 → stopping=1、fadeDur=duration、fadeStart=now；已在淡出的条目再次 Stop = 重起淡出。找不到 → 无操作。"""
    for e in entries:
        if e.active and e.handle == (handle & 0xFFFFFFFF):
            e.stopping = 1
            e.fadeDur = i32(duration)
            e.fadeStart = now
            return True
    return False


def deform_stop_all(entries):
    """TerrainDeformStopAll → FUN_6f71d390：对每个活条目直接调 FUN_6f71d360（active=0＋矩形通知），不淡出、不烘焙。"""
    for e in entries:
        if e.active:
            e.active = 0
    return None


def deform_place(entries, e):
    """FUN_6f712b30(dm, &entry)：放入第一个失活槽位，否则追加。"""
    for i, old in enumerate(entries):
        if not old.active:
            entries[i] = e
            return i
    entries.append(e)
    return len(entries) - 1


# ----------------------------------------------------------------Q4 Widget 生命与坐标
def exp_nonzero_mask(v):
    """指数域 ≥1 掩码门（LEA EAX,[v+0xff800000]; SAR 31; NOT）。"""
    return u32(~(i32(u32(v + 0xFF800000)) >> 31))


def sadd(a, b):
    """FUN_6f0529d0 软浮点加（位型入、f32 出）。"""
    return bits_to_f(soft_addsub(bits(a), bits(b), False))


def soft_mul(a, b):
    """FUN_6f0527e0 软浮点乘（截断式；E-0250 增补三算法的独立移植，与 crates softfloat.rs 同式）。"""
    ab, bb = bits(a), bits(b)
    sign = (ab ^ bb) & 0x80000000
    ea, eb = ab & 0x7F800000, bb & 0x7F800000
    ma, mb = ab & 0x007FFFFF, bb & 0x007FFFFF
    if ma == 0 or mb == 0:
        if ea == 0 or eb == 0:
            return 0.0
        exp = u32(ea + eb + 0xC0800000)
        return bits_to_f(u32(exp | ma | mb | sign) & exp_nonzero_mask(exp))
    sa, sb = 0x80000000 | (ma << 8), 0x80000000 | (mb << 8)
    prod = sa * sb
    exp_sum = u32(ea + eb + 0xC0800000)
    high = prod >> 32
    carry = high >> 31
    high >>= carry
    high >>= 7
    mant = high & 0x007FFFFF
    exp = u32(exp_sum + (carry << 23))
    return bits_to_f(u32(mant | exp | sign) & exp_nonzero_mask(exp_sum))


def grow32(v):
    """FUN_6f03d790 的 ×32 技巧：指数域非零 → 位型加 0x02800000，否则原样（零/非正规不放大）。返回位型。"""
    v = bits(v) if isinstance(v, float) else v
    return u32(v + 0x02800000) if (v & 0x7F800000) else v


def clamp3(v, lo, hi):
    """comiss 链夹取（lo>v→lo；v>hi→hi；NaN 原样）。"""
    if lo > v:
        return lo
    if v > hi:
        return hi
    return v


class Widget:
    """四类 Widget 的合成模型。kind ∈ 'unit'/'dstr'/'item'/'base'。
    unit：stat{base,bonus,lo,hi}（生命经修正链 scale=1.0）；dstr/item：life/lo/hi（FloatMiniB 夹取）；
    agent：位置 provider 现位 {bx,by,vx,vy}（E-0250 位置模型 pos(v)=base+vel·v，v=修正链 1.0）。"""
    def __init__(self, kind, life=100.0, lo=0.0, hi=1000.0, bonus=0.0, pos=(0.0, 0.0), vel=(0.0, 0.0), scale=1.0):
        self.kind, self.scale = kind, scale
        self.stat = {"base": f32(life), "bonus": f32(bonus), "lo": f32(lo), "hi": f32(hi)}
        self.life, self.lo, self.hi = f32(life), f32(lo), f32(hi)
        self.agent = {"bx": f32(pos[0]), "by": f32(pos[1]), "vx": f32(vel[0]), "vy": f32(vel[1])}
        self.ev = []

    def _eff(self):
        return sadd(self.stat["base"], soft_mul(self.stat["bonus"], self.scale))

    def get_life(self):
        if self.kind == "unit":
            return clamp3(self._eff(), self.stat["lo"], self.stat["hi"])
        if self.kind in ("dstr", "item"):
            return self.life                                   # 原值直读，不夹取
        return 0.0                                             # CWidget 基槽：写 0.0f 槽

    def set_life(self, v):
        v = f32(v)
        self.ev = []
        if self.kind == "unit":
            v2 = v if v > 0.0 else 0.0                          # comiss new,0；cmova（NaN → 0）
            cur = clamp3(self._eff(), self.stat["lo"], self.stat["hi"])
            delta = soft_sub(v2, cur)
            baked = clamp3(sadd(self.stat["base"], soft_mul(self.stat["bonus"], self.scale)), self.stat["lo"], self.stat["hi"])
            self.stat["base"] = clamp3(sadd(baked, delta), self.stat["lo"], self.stat["hi"])
            self.ev += ["scale", "scale", "reset", "diff", "event"]   # 读现值、烘焙各取一次修正链 → FUN_6f10d7e0（修正链复位）→FUN_6f10e820 差报→FUN_6f6337a0
        elif self.kind in ("dstr", "item"):
            v2 = v if self.kind == "dstr" else (v if not 0.0 > v else 0.0)   # item：comiss 0,new；cmovbe（NaN 保留）
            old = self.life
            self.life = clamp3(v2, self.lo, self.hi)            # FloatMiniB vt[0]
            d = bits(soft_sub(self.life, GATE)) & 0x7FFFFFFF
            if (not self.life > GATE or not EPS <= bits_to_f(d)) and not GATE >= old:
                self.ev.append("death")                         # FUN_6f6a3bb0（dstr）/ FUN_6f63a1f0（item）
            if self.kind == "dstr":
                self.ev.append("event")                         # FUN_6f6337a0；item 不发
        return self.ev

    def pos(self, minx, miny):
        v = self.scale
        xr = sadd(self.agent["bx"], soft_mul(self.agent["vx"], v))
        yr = sadd(self.agent["by"], soft_mul(self.agent["vy"], v))
        x = sadd(bits_to_f(grow32(xr)), minx)
        y = sadd(bits_to_f(grow32(yr)), miny)
        return x, y, 0.0
