# -*- coding: utf-8 -*-
"""e0300-w12-models.py — W12 世界渲染纯取证窗（E-0300 增补十一）独立参考模型。

纯 Python IEEE-754 f32 参考实现（不含读盘与反汇编），供 e0300-w12-zbounds-predicates.py
与 uc_emu32 运行 Game.dll 真实字节的读数逐位对拍：
  - Q1: FUN_6f71f370 块 z_min/z_max(+0x40/+0x44)/包围球半径(+0x48)/全局 z 界(+0xd4/+0xd8)
        与消费者 FUN_6f726430 (AABB) / FUN_6f726500 (球心+半径)
  - Q2: FUN_6f72d060 特殊格谓词及完整子链 (6f72e020/6f732f20/6f72cf30/6f726e80/6f72d1d0/6f727010/6f726e20/6f733040)
        并附旧版 1-角/格 模型 (terrain_normal.rs 既有实现) 用于对照展示对拍分歧
  - Q3: CGxDeviceOpenGl 上电初值 + FUN_6f0eaa60 差量施加 GL 序列
  - Q4: WaterLevelInfo 装载映射 (FUN_6f6c6130/6f743ec0/6f743420) 与 BindBlockB08 (0x6f0e44a0/6f704970)
  - Q5: BLEND_SRC/DST/ALPHAREF 6 档表界与相邻 FOG_MODE 表
"""
import math
import struct

CORNER_DX = (0, 1, 0, 1)
CORNER_DY = (0, 0, 1, 1)

# 0x6fa58408..0x6fa58588 (16 × 0x18 B) 的上/下四字符表
RAMP_UPPER_16 = (
    b"HRAA", b"RHAA", b"AARH", b"AAHR",
    b"AHRA", b"ARHA", b"HAAR", b"RAAH",
    b"HRAB", b"RHBA", b"BARH", b"ABHR",
    b"BHRA", b"ARHB", b"HBAR", b"RABH",
)
RAMP_LOWER_16 = (
    b"RLAA", b"LRAA", b"AALR", b"AARL",
    b"ARLA", b"ALRA", b"RAAL", b"LAAR",
    b"RLAA", b"LRAA", b"AALR", b"AARL",
    b"ARLA", b"ALRA", b"RAAL", b"LAAR",
)

BLEND_SRC_6 = (1, 0x302, 0x302, 0x302, 0x306, 0x306)
BLEND_DST_6 = (0, 0x303, 0x303, 1, 0, 0x300)
FOG_MODE_3 = (0x2601, 0x0800, 0x0801)
ALPHAREF_6 = (0xFF, 0xC0, 0x04, 0x04, 0x04, 0x04)
D3D_BLEND_SRC_6 = (2, 5, 5, 5, 9, 9)
D3D_BLEND_DST_6 = (1, 6, 6, 2, 1, 3)


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def fbits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def ffrom(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


# ── Q1: 块 z_min / z_max (+0x40/+0x44) 与包围球 (+0x48) ──

def ref_decode_raw_z(rec0):
    bits = (((rec0 & 0x3FFF) | 0x22C000) << 9) & 0xFFFFFFFF
    return f32(ffrom(bits) - 6144.0)


def ref_decode_water_raw(rec1):
    bits = (((rec1 >> 9) & 0x7FFE00) | 0x45800000) & 0xFFFFFFFF
    return f32(ffrom(bits) - 6144.0)


def ref_corner_ground_z_simple(rec, flags=7):
    """无 cliff ramp(bit1=0) 且无附加形变层(host+0x790=0) 时的 FUN_6f727a80(rec, 7)。"""
    raw = ref_decode_raw_z(rec["rec0"])
    if flags & 1:
        layer = rec["byte10"] & 0xF
        acc = f32(f32(float(layer)) * 128.0)
        acc = f32(acc + (-256.0))
        return f32(acc + raw)
    return raw


def ref_block_zbounds(grid, w, h, col, row, water_count, layer0_height, host_zmin, host_zmax):
    """独立转录 FUN_6f71f370(block)：返回 (z_min, z_max, radius, new_host_zmin, new_host_zmax)。"""
    a = col << 2
    b = min(a + 4, w)
    c = row << 2
    d = min(c + 4, h)
    z_min = ffrom(0x7F800000)  # +inf
    z_max = ffrom(0xFF800000)  # -inf
    stride = w + 1
    for x in range(a, b + 1):
        for y in range(c, d + 1):
            rec = grid[y * stride + x]
            gz = ref_corner_ground_z_simple(rec, 7)
            if not (gz > z_min):
                z_min = gz
            if not (z_max > gz):
                z_max = gz
            if water_count != 0 and (rec["flags12"] & 0x10) != 0:
                wz = f32(ref_decode_water_raw(rec["rec1"]) + f32(layer0_height))
                if f32(wz - gz) > 0.0:
                    if not (wz > z_min):
                        z_min = wz
                    if not (z_max > wz):
                        z_max = wz
    half_z = f32(f32(z_max - z_min) * 0.5)
    hx = f32(256.0)
    hy = f32(256.0)
    sum_sq = f32(f32(f32(hy * hy) + f32(hx * hx)) + f32(half_z * half_z))
    radius = f32(math.sqrt(float(sum_sq)))
    new_hmin = z_min if not (z_min > host_zmin) else host_zmin
    new_hmax = host_zmax if (host_zmax > z_max) else z_max
    return z_min, z_max, radius, new_hmin, new_hmax


def ref_block_aabb(ox, oy, z_min, z_max):
    """FUN_6f726430：([+38]-128, [+3c]-128, [+40]) .. ([+38]+512+128, [+3c]+512+128, [+44])。"""
    return (
        (f32(ox - 128.0), f32(oy - 128.0), z_min),
        (f32(f32(512.0 + ox) + 128.0), f32(f32(512.0 + oy) + 128.0), z_max),
    )


def ref_block_sphere(ox, oy, z_min, z_max, radius):
    """FUN_6f726500：center=([+38]+256, [+3c]+256, ([+44]+[+40])*0.5), radius=[+48]。"""
    return ((f32(ox + 256.0), f32(oy + 256.0), f32(f32(z_max + z_min) * 0.5)), radius)


# ── Q2: 特殊格三谓词体及完整子链 ──

def ref_corner_is_high(grid, w, h, c, r, layer_cap):
    """FUN_6f72d1d0 精确计算路径：对四个邻格 (c-dx,r-dy)（unsigned <W,<H）检查该格全部 4 角。"""
    stride = w + 1
    mn = layer_cap
    mx = 0
    for dx, dy in zip(CORNER_DX, CORNER_DY):
        x = c - dx
        y = r - dy
        if not (0 <= x < w and 0 <= y < h):
            continue
        for ox, oy in ((0, 0), (1, 0), (0, 1), (1, 1)):
            rec = grid[(y + oy) * stride + (x + ox)]
            if rec["flags12"] & 2:
                lv = rec["byte10"] & 0xF
                if lv < mn:
                    mn = lv
                if lv > mx:
                    mx = lv
    if mn == mx:
        return 0
    return 1 if (grid[r * stride + c]["byte10"] & 0xF) == mx else 0


def old_1corner_is_high(grid, w, h, c, r, layer_cap):
    """terrain_normal.rs:258 既有 1-角/格 读法（仅用于证明与真字节 FUN_6f72d1d0 分歧）。"""
    stride = w + 1
    mn = layer_cap
    mx = 0
    for dx, dy in zip(CORNER_DX, CORNER_DY):
        x = c - dx
        y = r - dy
        if not (0 <= x < w and 0 <= y < h):
            continue
        rec = grid[y * stride + x]
        if rec["flags12"] & 2:
            lv = rec["byte10"] & 0xF
            if lv < mn:
                mn = lv
            if lv > mx:
                mx = lv
    if mn == mx:
        return 0
    return 1 if (grid[r * stride + c]["byte10"] & 0xF) == mx else 0


def ref_neighborhood9(grid, w, h, c, r):
    """FUN_6f727b70：列主序 3×3 邻域指针（越界=None；上界 <=W, <=H）。"""
    stride = w + 1
    out = []
    for dx in (-1, 0, 1):
        nx = c + dx
        for dy in (-1, 0, 1):
            ny = r + dy
            if 0 <= nx <= w and 0 <= ny <= h:
                out.append(grid[ny * stride + nx])
            else:
                out.append(None)
    return out


def ref_corner_kind(grid, w, h, c, r, layer_cap):
    """FUN_6f727010：返回 {-1, 0, 1, 2}。"""
    stride = w + 1
    self_rec = grid[r * stride + c]
    if (self_rec["flags12"] & 2) == 0:
        return -1
    if ref_corner_is_high(grid, w, h, c, r, layer_cap):
        return 0
    n = ref_neighborhood9(grid, w, h, c, r)
    self_lv = self_rec["byte10"] & 0xF
    all_cliff = 1
    mn = mx = self_lv
    mnc = mxc = self_lv
    for p in n:
        if p is None:
            all_cliff = 0
            continue
        lv = p["byte10"] & 0xF
        if lv < mn:
            mn = lv
        if lv > mx:
            mx = lv
        if p["flags12"] & 2:
            if lv < mnc:
                mnc = lv
            if lv > mxc:
                mxc = lv
        else:
            all_cliff = 0
    ra = mx - mn
    rc = mxc - mnc
    if all_cliff and ra == 0:
        return -1
    if rc > 1:
        return -1
    # n[1]=(c-1,r), n[7]=(c+1,r) ; n[3]=(c,r-1), n[5]=(c,r+1)
    p1 = int(
        n[1] is not None and n[7] is not None
        and (n[1]["flags12"] & 2) != 0 and (n[7]["flags12"] & 2) != 0
        and ((n[1]["byte10"] ^ n[7]["byte10"]) & 0xF) != 0
    )
    p3 = int(
        n[3] is not None and n[5] is not None
        and (n[3]["flags12"] & 2) != 0 and (n[5]["flags12"] & 2) != 0
        and ((n[3]["byte10"] ^ n[5]["byte10"]) & 0xF) != 0
    )
    if all_cliff:
        if not p1 and not p3:
            return 2
        if p1 and p3:
            return 2 if ra <= 1 else -1
        return 1 if ra <= 1 else -1
    else:
        if p1 and p3:
            return 2 if ra <= 1 else -1
        if p1 or p3:
            return 1 if ra <= 1 else -1
        return 0


def ref_corner_char(grid, w, h, c, r, layer_cap):
    """FUN_6f726e80：返回 ASCII 字节码。"""
    stride = w + 1
    rec = grid[r * stride + c]
    hi = ref_corner_is_high(grid, w, h, c, r, layer_cap)
    if (rec["flags12"] & 2) == 0:
        return ord("B") if hi else ord("A")
    if hi:
        return ord("H")
    k = ref_corner_kind(grid, w, h, c, r, layer_cap)
    if k == 0:
        return ord("L")
    if k == 1:
        return ord("R")
    if k == 2:
        return ord("S")
    return ord("!")


def ref_cell_chars4(grid, w, h, col, row, layer_cap):
    """FUN_6f726e20：[(col,row+1), (col+1,row+1), (col+1,row), (col,row)]。"""
    return bytes([
        ref_corner_char(grid, w, h, col, row + 1, layer_cap),
        ref_corner_char(grid, w, h, col + 1, row + 1, layer_cap),
        ref_corner_char(grid, w, h, col + 1, row, layer_cap),
        ref_corner_char(grid, w, h, col, row, layer_cap),
    ])


def ref_e020(grid, w, h, col, row, layer_cap):
    for dx, dy in zip(CORNER_DX, CORNER_DY):
        ch = ref_corner_char(grid, w, h, col + dx, row + dy, layer_cap)
        if ch in (ord("R"), ord("S")):
            return 1
    return 0


def ref_3040(grid, w, h, col, row, layer_cap):
    if not ref_e020(grid, w, h, col, row, layer_cap):
        return 0, -1
    c4 = ref_cell_chars4(grid, w, h, col, row, layer_cap)
    for idx, pat in enumerate(RAMP_UPPER_16):
        if c4 == pat:
            return 1, idx
    return 0, -1


def ref_2f20(grid, w, h, col, row, layer_cap):
    if not ref_e020(grid, w, h, col, row, layer_cap):
        return 0
    hit, _ = ref_3040(grid, w, h, col, row, layer_cap)
    if hit:
        return 1
    c4 = ref_cell_chars4(grid, w, h, col, row, layer_cap)
    return 1 if c4 in RAMP_LOWER_16 else 0


def ref_cf30(grid, w, h, col, row):
    stride = w + 1
    base = grid[row * stride + col]["byte10"] & 0xF
    for dx, dy in ((1, 0), (0, 1), (1, 1)):
        if (grid[(row + dy) * stride + (col + dx)]["byte10"] & 0xF) != base:
            return 1
    return 0


def ref_d060(grid, w, h, col, row, layer_cap):
    stride = w + 1
    if (grid[row * stride + col]["flags12"] & 8) != 0:
        return 1, "bit3"
    if ref_e020(grid, w, h, col, row, layer_cap):
        v = ref_2f20(grid, w, h, col, row, layer_cap)
        return v, ("e020->2f20=1" if v else "e020->2f20=0")
    v = ref_cf30(grid, w, h, col, row)
    return v, ("!e020->cf30=1" if v else "!e020->cf30=0")


# ── Q3 / Q4: 设备态差量施加 & WaterLevelInfo 映射 ──

def ref_eaa60_calls(base, rec, sh_base, sh_rec, depth_mask_574):
    """FUN_6f0eaa60（NoFog=0）：返回 (gl_calls, new_sh_base, new_sh_rec, new_depth_mask_574)。"""
    if base == sh_base and rec == sh_rec:
        return [], sh_base, sh_rec, depth_mask_574
    calls = []
    dm = depth_mask_574
    for bit in range(6):
        now = 1 if (base & ~rec & (1 << bit)) else 0
        prev = 1 if (sh_base & ~sh_rec & (1 << bit)) else 0
        if bit == 5:
            # 核查 asm 0x6f0eabbb..0x6f0eabf0：bit5 比较的是 base/sh_base 且 record/sh_rec 传 0!
            now = 1 if (base & (1 << 5)) else 0
            prev = 1 if (sh_base & (1 << 5)) else 0
        if now == prev:
            continue
        if bit == 0:
            calls.append(("glEnable" if now else "glDisable", 0x0B50))
        elif bit == 1:
            calls.append(("glEnable" if now else "glDisable", 0x0B60))
        elif bit == 2:
            calls.append(("glDepthFunc", 0x0203 if now else 0x0207))
        elif bit == 3:
            if now != dm:
                calls.append(("glDepthMask", now))
                dm = now
        elif bit == 4:
            calls.append(("glEnable" if now else "glDisable", 0x0B44))
        elif bit == 5:
            calls.append(("glDrawBuffer", 0x0405 if now else 0x0404))
    return calls, base, rec, dm


def ref_water_blend(alpha_mode):
    """FUN_6f6c6130：TerrainArt\\Water.slk alphaMode(col 5) -> blend mode。"""
    return {0: 2, 1: 3, 2: 4, 3: 5, 4: 1}.get(alpha_mode, 0)


def ref_water_state(lighting):
    """FUN_6f743420@0x6f743505..14：lighting(col 6) -> record_mask (8=开灯禁深写, 9=关灯禁深写)。"""
    return 8 if lighting != 0 else 9


def ref_water_id(tileset_char, mode):
    """FUN_6f743ec0→FUN_6f6c8d20：little-endian 4CC（[+3]<<24|[+2]<<16|[+1]<<8|[+0]），mode==2 -> '%cDee'，否则 '%cSha'。"""
    s = (tileset_char + ("Dee" if mode == 2 else "Sha")).encode("ascii")
    return (s[3] << 24) | (s[2] << 16) | (s[1] << 8) | s[0]
