# e0300_shev2_models.py -- SPLAT-HEIGHT-EV2（E-0300 增补十八，w44 第㊴轮，2026-12-09）纯 Python 参考模型
# 与执行台互为独立通道：这里只有「读 asm／读字节流后手写」的模型，不含反汇编与模拟器调用。
# 被对拍方（探针里跑真字节）：FUN_6f7231a0／FUN_6f725e80／FUN_6f725e50／FUN_6f72e140／FUN_6f727660／
#   FUN_6f733490 主循环／FUN_6f368e90 的 0x6f369044..0x6f36912d 段。
import struct


def f32(x):
    """单步 IEEE float32 就近偶舍入。"""
    return struct.unpack("<f", struct.pack("<f", x))[0]


def bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def f32bits(u):
    """位型→float32。"""
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def rint_half_even(v):
    """就近偶取整到整数（v 为非负 double）。"""
    n = int(v)
    r = v - n
    if r > 0.5 or (r == 0.5 and (n & 1)):
        n += 1
    return n


def corner_key(x, y, origin_x, origin_y, W, H, key_of_idx):
    """FUN_6f7231a0 模型：fx=f32(f32(f32(x−x0)·f32(1/128))+0.5)；m=rint_even(128·|fx|)；cx=±(m>>7)；
    无符号 cx>W ∨ cy>H ⇒ −1；否则返回 key_of_idx((W+1)·cy+cx)。"""
    out = []
    for v, o in ((x, origin_x), (y, origin_y)):
        fx = f32(f32(f32(v - o) * f32(0.0078125)) + 0.5)
        m = rint_half_even(abs(fx) * 128.0)
        k = m >> 7
        if bits(fx) >> 31:
            k = -k
        out.append(k & 0xFFFFFFFF)
    cx, cy = out
    if cx > W or cy > H:
        return 0xFFFFFFFF
    return key_of_idx((W + 1) * cy + cx) & 0x3FFFF


def fog_al(x, y, T):
    """FUN_6f725e80 模型（只建 AL 与出参；x,y 为已减 64.0f 的坐标）。
    T＝dict(origin_x, origin_y, W, H, flag, bit9, rec12(idx), grid(idx) , key_of_idx)。返回 (al, bnd|None)。"""
    key = corner_key(x, y, T["origin_x"], T["origin_y"], T["W"], T["H"], T["key_of_idx"])
    if key == 0xFFFFFFFF:
        return 0xFF, None
    row, col = divmod(key, T["W"] + 1)
    if col >= T["W"] or row >= T["H"]:
        return 0xFF, None
    bnd = 1 if (T["flag"] != 0 and (T["rec12"](key) & 0xC0) != 0) else 0
    if not T["bit9"] and not bnd:
        return 0, bnd
    return T["grid"](T["W"] * row + col) & 0xFF, bnd


def class_of(al):
    """FUN_6f725e50：al<0x40 ⇒ 4；否则 2 −(0xc0<al)。"""
    if al < 0x40:
        return 4
    return 2 - (1 if 0xC0 < al else 0)


def corner_world(rec0):
    """角记录 dword0 解世界坐标（FUN_6f72e140／FUN_6f71f570 的读法）。"""
    x = f32bits(((rec0 >> 9) & 0x7FC000) | 0x47800000) - 98304.0
    y = f32bits((rec0 & 0x7FC000) | 0x47800000) - 98304.0
    return x, y


def gate_model(col, row, T):
    """FUN_6f72e140 模型：界外 ⇒ 1；否则位置解自记录 dword0，经 FUN_6f725e50 得类，类≠4 ⇒ 1。"""
    if col > T["W"] or row > T["H"]:
        return 1
    rec0 = T["rec0"]((T["W"] + 1) * row + col)
    x, y = corner_world(rec0)
    al, _b = fog_al(f32(x - 64.0), f32(y - 64.0), T)
    return 0 if class_of(al) == 4 else 1


def model_record(idx, w, cx, cy, tile, n_ts, corrected):
    """FUN_6f733490 主循环＋FUN_6f743820＋FUN_6f72b110 的 28B 角记录模型。
    corrected=False ⇒ 在档旧式（增补十六 §D 表／增补十七 build_records：rec[8]=0xEF^(fb&0xF)、rec[0xc] 带 0xf0 基底）；
    corrected=True ⇒ 真字节式（rec[8]=0xE0|(fb&0xF) 再钳制、rec[0xc] 五位或）。"""
    sa, sb, fb, b9, b10 = tile
    row, col = divmod(idx, w)
    colf = int(f32(f32(f32(f32(f32(col * 128.0) + cx) + 32768.0)) * f32(0.0078125)))
    rowf = int(f32(f32(f32(f32(f32(row * 128.0) + cy) + 32768.0)) * f32(0.0078125)))
    r0 = ((colf << 23) | (rowf << 14) | (sa & 0x3FFF)) & 0xFFFFFFFF
    r1 = (((sb << 18) & 0xFFFFFFFF) | idx) & 0xFFFFFFFF
    if corrected:
        r2 = 0xE0 | (fb & 0x0F)
        if (r2 & 0x0F) >= n_ts:
            r2 &= 0xF0
        r3 = 0
    else:
        r2 = (0xEF ^ (fb & 0x0F)) & 0xFF
        r3 = 0xF0
    if sb & 0x4000:
        r3 |= 0x80
    if fb & 0x10:
        r3 |= 0x02
    if fb & 0x20:
        r3 |= 0x04
    if fb & 0x40:
        r3 |= 0x10
    if fb & 0x80:
        r3 |= 0x40
    rec = bytearray(28)
    struct.pack_into("<II", rec, 0, r0, r1)
    rec[8] = r2
    rec[9] = b9
    rec[10] = b10
    rec[12] = r3
    struct.pack_into("<fff", rec, 0x10, 0.0, 0.0, 1.0)
    return bytes(rec)


def frame_gate_clear(gate_value):
    """FUN_6f368e90 的 0x6f369044..0x6f36912d 段模型：[wf+0x38c]==0 ⇒ 不调枚举器；否则恰调一次后清 0。
    返回 (枚举器调用次数, 清零后的 [wf+0x38c])。"""
    if gate_value == 0:
        return 0, 0
    return 1, 0


def deform_sum(entries, col, row, gate_open):
    """FUN_6f727660 模型：门关 ⇒ 0.0；否则按条目序逐条 x87 f32 累加活跃条目的格值（界外 0.0）。
    entries＝[(active, sample_value)]。"""
    if not gate_open:
        return 0.0
    acc = 0.0
    for active, v in entries:
        if active:
            acc = f32(acc + v)
    return acc
