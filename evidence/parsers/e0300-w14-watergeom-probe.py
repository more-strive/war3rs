#!/usr/bin/env python3
# e0300-w14-watergeom-probe.py -- W14 纯取证主探针（E-0300 增补十二／w44⑬）
# 零桥 capstone + uc_emu32 真字节对拍：水体绘制主链(Q1)、每块网格几何与深度色LUT(Q2)、
# 岸波开关与帧动画推进(Q3)、FUN_6f73a830 归属划界与注册表评估(Q4)。
# 用法：python -I -X utf8 evidence/parsers/e0300-w14-watergeom-probe.py [--write | --check]
import hashlib
import math
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
DLL_PATH = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
OUT_PATH = os.path.join(ROOT, "evidence", "summaries", "e0300-w14-watergeom-probe.txt")
EXPECTED_DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, HERE)
from uc_emu32 import Machine  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402


def f32(x):
    return struct.unpack("<f", struct.pack("<f", float(x)))[0]


def f32_bits(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def u32_to_f32(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def trunc_i32(x):
    return int(math.trunc(f32(x)))


def c_div_rem(a, b):
    # x86 idiv: trunc toward zero, remainder has sign of dividend
    q = int(a / b)
    r = a - q * b
    return q, r


# ── 独立手写参考模型（仅由 asm 转录，与 uc_emu32 逐位对拍） ──

DX4 = (0, 1, 0, 1)
DY4 = (0, 0, 1, 1)
SHORE_MASK_BITS = (2, 1, 8, 4)


def model_mul_color_255(c1, c2):
    # FUN_6f63e110: each byte (a * b) // 255
    out = 0
    for shift in (0, 8, 16, 24):
        a = (c1 >> shift) & 0xFF
        b = (c2 >> shift) & 0xFF
        out |= ((a * b) // 255) << shift
    return out


def model_fill_lut_segment(lut, start_idx, c0, end_idx, c1):
    # FUN_6f71ef30(lut, start, &c0, end, &c1)
    if start_idx > end_idx:
        return
    span = f32(end_idx - start_idx)
    b0 = [(c0 >> s) & 0xFF for s in (0, 8, 16, 24)]
    b1 = [(c1 >> s) & 0xFF for s in (0, 8, 16, 24)]
    diff = [f32(b1[i] - b0[i]) for i in range(4)]
    step = 0
    for idx in range(start_idx, end_idx + 1):
        t = f32(f32(step) / span)
        val = 0
        for ch in range(4):
            v = trunc_i32(f32(f32(diff[ch] * t) + f32(b0[ch]))) & 0xFF
            val |= v << (ch * 8)
        lut[idx] = val
        step += 1


def model_build_water_lut(min_depth, max_depth, deep_level, s_min, s_max, d_min, d_max):
    # FUN_6f72b270
    min_d = f32(min_depth)
    max_d = f32(max_depth)
    deep_d = f32(deep_level)
    mid = trunc_i32(f32(f32(f32(deep_d - min_d) / f32(max_d - min_d)) * f32(255.0)))
    lut = [0] * 256
    model_fill_lut_segment(lut, 0, s_min, mid, s_max)
    model_fill_lut_segment(lut, mid, d_min, 255, d_max)
    return mid, lut


def model_depth_to_color(depth, min_depth, max_depth, lut):
    # FUN_6f742f80
    d = f32(depth)
    mn = f32(min_depth)
    mx = f32(max_depth)
    if mn >= d:
        return lut[0]
    if d >= mx:
        return lut[255]
    idx = trunc_i32(f32(f32(f32(d - mn) * f32(255.0)) / f32(mx - mn)))
    return lut[idx]


def model_decode_corner_xy(rec0):
    x = f32(u32_to_f32(((rec0 >> 9) & 0x7FC000) | 0x47800000) - f32(98304.0))
    y = f32(u32_to_f32((rec0 & 0x7FC000) | 0x47800000) - f32(98304.0))
    return x, y


def model_decode_water_z(rec1, height_offset):
    wz = f32(u32_to_f32(((rec1 >> 9) & 0x7FFE00) | 0x45800000) - f32(6144.0))
    return f32(wz + f32(height_offset))


def model_step_water_anim(st, dt):
    # FUN_6f715270 single-layer step
    dt = f32(dt)
    # Z oscillation (+0x164, +0x170)
    z = f32(f32(f32(st["dir_z"]) * f32(f32(st["rate_z"]) * dt)) + f32(st["z_off"]))
    if z > f32(st["max_z"]):
        z = f32(st["max_z"])
        st["dir_z"] = -1
    elif f32(st["min_z"]) > z:
        z = f32(st["min_z"])
        st["dir_z"] = 1
    st["z_off"] = z
    # U (+0x15c, +0x168)
    u = f32(f32(f32(st["dir_x"]) * f32(f32(st["rate_x"]) * dt)) + f32(st["u_off"]))
    if st["rev_x"] != 0:
        if u > f32(st["max_x"]):
            u = f32(st["max_x"])
            st["dir_x"] = -1
        elif f32(st["min_x"]) > u:
            u = f32(st["min_x"])
            st["dir_x"] = 1
    else:
        if u > f32(st["max_x"]):
            u = f32(u - f32(1.0))
        elif f32(st["min_x"]) > u:
            u = f32(u + f32(1.0))
    st["u_off"] = u
    # V (+0x160, +0x16c)
    v = f32(f32(f32(st["dir_y"]) * f32(f32(st["rate_y"]) * dt)) + f32(st["v_off"]))
    if st["rev_y"] != 0:
        if v > f32(st["max_y"]):
            v = f32(st["max_y"])
            st["dir_y"] = -1
        elif f32(st["min_y"]) > v:
            v = f32(st["min_y"])
            st["dir_y"] = 1
    else:
        if v > f32(st["max_y"]):
            v = f32(v - f32(1.0))
        elif f32(st["min_y"]) > v:
            v = f32(v + f32(1.0))
    st["v_off"] = v
    # Texture frame index (+0x174, +0x178)
    num_tex = st["num_tex"]
    t = f32(dt + f32(st["time_acc"]))
    st["time_acc"] = t
    num_f = f32(num_tex)
    period = f32(num_f / f32(st["tex_rate"]))
    q = trunc_i32(f32(t / period))
    rem = f32(t - f32(f32(q) * period))
    frame_raw = trunc_i32(f32(f32(rem / period) * num_f))
    _, frame = c_div_rem(frame_raw + st["tex_offset"], num_tex)
    st["tex_idx"] = frame


def pack_corner_record(col, row, h14, water14, cliff_layer, has_water):
    # rec0: X9<<23 | Y10<<14 | h14; origin = (0,0) -> X9=256+col, Y10=256+row
    x9 = (256 + col) & 0x1FF
    y9 = (256 + row) & 0x1FF
    rec0 = (x9 << 23) | (y9 << 14) | (h14 & 0x3FFF)
    # rec1: water14 at bits 18..31 (>>9 & 0x7ffe00 => water14 << 18)
    rec1 = (water14 & 0x3FFF) << 18
    byte10 = cliff_layer & 0xF
    byte12 = 0x10 if has_water else 0x00
    w2 = byte10 << 16
    w3 = byte12
    return struct.pack("<IIIIIII", rec0, rec1, w2, w3, 0, 0, 0)


def run_probe():
    dll_bytes = open(DLL_PATH, "rb").read()
    dll_sha = hashlib.sha256(dll_bytes).hexdigest()
    assert dll_sha == EXPECTED_DLL_SHA, f"Game.dll sha256 mismatch: {dll_sha}"

    m = Machine(DLL_PATH)
    # Initialize DAT_6fbede6c = -256.0f (CRT 0x6f017bb0)
    m.call(0x6f017bb0, args=())
    # Initialize DAT_6fbede94/98 = 256.0f
    m.call(0x6f017bf0, args=())
    m.call(0x6f017c10, args=())

    lines = []
    passed = 0
    failed = 0

    def check(name, ok, detail=""):
        nonlocal passed, failed
        if ok:
            passed += 1
            lines.append(f"[PASS] {name}" + (f" :: {detail}" if detail else ""))
        else:
            failed += 1
            lines.append(f"[FAIL] {name}" + (f" :: {detail}" if detail else ""))

    lines.append("# E-0300 W14 水体几何／绘制主链／岸波帧动画真字节对拍摘要（增补十二／w44⑬）")
    lines.append(f"Game.dll sha256={dll_sha}")
    lines.append("")

    # ── S1: FUN_6f63e110 颜色定点乘 ──
    lines.append("## 1. Q1 顶点色乘法 FUN_6f63e110 (a*b/255)")
    p_out = m.alloc(16)
    p_c1 = m.alloc(16)
    p_c2 = m.alloc(16)
    test_pairs = [
        (0xFFFFFFFF, 0xFFFFFFFF), (0x00000000, 0xFFFFFFFF),
        (0x80402010, 0xFF804020), (0xC0906030, 0xFFE0C0A0),
        (0xFE7F3F1F, 0x01020304), (0xAB123456, 0xCD789ABC),
    ]
    mm = 0
    for c1, c2 in test_pairs:
        m.w32(p_c1, c1)
        m.w32(p_c2, c2)
        m.call(0x6f63e110, args=(p_c2,), ecx=p_out, edx=p_c1)
        got = m.r32(p_out)
        exp = model_mul_color_255(c1, c2)
        if got != exp:
            mm += 1
    check("Q1_mul_color_255", mm == 0, f"pairs={len(test_pairs)} mismatch={mm}")

    # ── S2: FUN_6f71ef30 & FUN_6f742f80 深度色 LUT 与插值 ──
    lines.append("")
    lines.append("## 2. Q2 深度色 256 项 LUT (FUN_6f71ef30) 与深度查表 (FUN_6f742f80)")
    s_min, s_max = 0x40C08040, 0x90A06020
    d_min, d_max = 0x90805018, 0xE0302010
    min_d, max_d, deep_d = 10.0, 72.0, 64.0
    mid_exp, lut_exp = model_build_water_lut(min_d, max_d, deep_d, s_min, s_max, d_min, d_max)

    ctx = m.alloc(0x2400)
    m.w32(ctx + 0x728, f32_bits(min_d))
    m.w32(ctx + 0x72C, f32_bits(max_d))
    m.w32(ctx + 0x318, f32_bits(deep_d))
    p_smin, p_smax = m.alloc(4), m.alloc(4)
    p_dmin, p_dmax = m.alloc(4), m.alloc(4)
    m.w32(p_smin, s_min); m.w32(p_smax, s_max)
    m.w32(p_dmin, d_min); m.w32(p_dmax, d_max)
    m.call(0x6f71ef30, args=(ctx + 0x328, 0, p_smin, mid_exp, p_smax), ecx=ctx)
    m.call(0x6f71ef30, args=(ctx + 0x328, mid_exp, p_dmin, 255, p_dmax), ecx=ctx)
    lut_got = [m.r32(ctx + 0x328 + i * 4) for i in range(256)]
    lut_mm = sum(1 for a, b in zip(lut_got, lut_exp) if a != b)
    lut_sha = hashlib.sha256(struct.pack("<256I", *lut_got)).hexdigest()
    check("Q2_water_depth_lut_256", lut_mm == 0, f"mid={mid_exp} mismatch={lut_mm} sha256={lut_sha[:16]}")

    depths = [-50.0, 0.0, 10.0, 10.5, 37.0, 64.0, 68.0, 72.0, 120.0]
    d_mm = 0
    for d in depths:
        m.call(0x6f742f80, args=(p_out, f32_bits(d)), ecx=ctx)
        got = m.r32(p_out)
        exp = model_depth_to_color(d, min_d, max_d, lut_exp)
        if got != exp:
            d_mm += 1
    check("Q2_depth_to_color_9pts", d_mm == 0, f"pts={len(depths)} mismatch={d_mm}")

    # ── S3: FUN_6f718a70 合成 4x4 块全量几何对拍（干地/浅水/深水/跨悬崖边界） ──
    lines.append("")
    lines.append("## 3. Q2 合成块水体网格几何构建 FUN_6f718a70 真字节对拍")
    # 5x5 corners (W=4, H=4), 1 block (col 0..4, row 0..4)
    W, H = 4, 4
    m.w32(ctx + 0xB4, W)
    m.w32(ctx + 0xB8, H)
    m.w32(ctx + 0x988, 15)  # layer cap
    recs_ptr = m.alloc((W + 1) * (H + 1) * 0x1C)
    m.w32(ctx + 0xE4, recs_ptr)

    # WaterLevelInfo[0] (stride 0x17c)
    w_arr = m.alloc(0x17C)
    height_off = f32(-89.6)
    cells = 2
    m.w32(ctx + 0x30C, 1)
    m.w32(ctx + 0x310, w_arr)
    m.w32(w_arr + 0x108, f32_bits(height_off))
    m.w32(w_arr + 0x10C, cells)

    # Disable shore waves during mesh-only check (ctx+0x964 = 0)
    m.w32(ctx + 0x964, 0)

    # Build 5x5 corner grid:
    # row 0..1: dry (has_water=0), row 2..4: water with varying terrain heights
    # col 0..1: shallow (h14=8250), col 2..4: deep (h14=8000), cliff at col>=3 (layer 3 vs 2)
    # water14 = 8320 => water_raw = (8320-8192)*0.25? Let's use exact rec1 encoding:
    # base_z = f32(((h14)|0x22c000)<<9) - 6144.0 => h14=8192 -> 0.0f
    # water_z = f32(((w14<<9)&0x7ffe00)|0x45800000) - 6144.0 + height_off => w14=8192 -> 0.0f + height_off
    # Wait: (w14<<18) >> 9 = w14<<9. For w14=8192 (0x2000), 0x2000<<9 = 0x400000 -> 0x45c00000 = 6144.0f!
    # So w14=8500 -> water_z = (8500-8192)*0.5 - 89.6 = 154.0 - 89.6 = +64.4f
    corner_meta = {}
    for r in range(H + 1):
        for c in range(W + 1):
            has_w = 1 if (r >= 2) else 0
            cliff_l = 3 if (c >= 3 and r >= 3) else 2
            if c <= 1:
                h14 = 8240  # shallow
            else:
                h14 = 8050  # deep
            w14 = 8500 if has_w else 8192
            raw_rec = pack_corner_record(c, r, h14, w14, cliff_l, has_w)
            off = ((W + 1) * r + c) * 0x1C
            m.mu.mem_write(recs_ptr + off, raw_rec)
            corner_meta[(c, r)] = (struct.unpack_from("<II", raw_rec, 0), has_w, cliff_l)

    # Block struct (0x94 bytes): col_idx=0 (+0x08? Let's check FUN_6f725030 inputs)
    # Block +0x00=col_block(0), +0x04=row_block(0) — let's hook FUN_6f725030? No, run real FUN_6f725030!
    blk = m.alloc(0x94)
    m.w32(blk + 0x00, 0)  # block col 0 -> [0, 4)
    m.w32(blk + 0x04, 0)  # block row 0 -> [0, 4)
    # Hook Storm!401 (SMemAlloc) & Storm!403 (SMemFree) for TSGrowableArray inside FUN_6f718a70
    m.set_import(("Storm.dll", "#401"), lambda mach, ab: (4, mach.alloc(mach.r32(ab))))
    m.set_import(("Storm.dll", "#403"), lambda mach, ab: (3, 1))
    m.set_import(("Storm.dll", "#405"), lambda mach, ab: (5, mach.alloc(mach.r32(ab + 4))))

    m.call(0x6f718a70, args=(blk,), ecx=ctx)

    slot_cnt = m.r32(blk + 0x6C)
    slot_ptr = m.r32(blk + 0x70)
    pos_cnt = m.r32(slot_ptr + 0x04) if slot_cnt else 0
    pos_ptr = m.r32(slot_ptr + 0x08) if slot_cnt else 0
    uv_ptr = m.r32(slot_ptr + 0x18) if slot_cnt else 0
    col_cnt = m.r32(slot_ptr + 0x24) if slot_cnt else 0
    col_ptr = m.r32(slot_ptr + 0x28) if slot_cnt else 0
    idx_cnt = m.r32(slot_ptr + 0x34) if slot_cnt else 0
    idx_ptr = m.r32(slot_ptr + 0x38) if slot_cnt else 0

    # Independent reference model for the same 4x4 block
    # First query real FUN_6f7279d0(c,r,rec,7) & FUN_6f72e430(rec,0,0.0f) per corner
    gz_map = {}
    has_w_above = {}
    for r in range(H + 1):
        for c in range(W + 1):
            rec_va = recs_ptr + ((W + 1) * r + c) * 0x1C
            m.call(0x6f7279d0, args=(c, r, rec_va, 7), ecx=ctx)
            # x87 ST0 is not directly read by m.call; read via FUN_6f727a80 or compute?
            # Even better: FUN_6f72e430 returns eax=0/1!
            wa = m.call(0x6f72e430, args=(rec_va, 0, 0), ecx=ctx)[0]
            has_w_above[(c, r)] = wa

    exp_pos, exp_uv, exp_idx = [], [], []
    inv_cells = f32(f32(1.0) / f32(cells))
    q = 0
    for r in range(H):
        for c in range(W):
            if any(has_w_above[(c + DX4[k], r + DY4[k])] for k in range(4)):
                _, cm = c_div_rem(c, cells)
                _, rm = c_div_rem(r, cells)
                ub = f32(f32(cm) * inv_cells)
                vb = f32(f32(rm) * inv_cells)
                for k in range(4):
                    cx, cy = c + DX4[k], r + DY4[k]
                    (rec0, rec1), _, _ = corner_meta[(cx, cy)]
                    x, y = model_decode_corner_xy(rec0)
                    wz = model_decode_water_z(rec1, height_off)
                    exp_pos.append((f32_bits(x), f32_bits(y), f32_bits(wz)))
                    u = f32(f32(f32(DX4[k]) * inv_cells) + ub)
                    v = f32(f32(f32(DY4[k]) * inv_cells) + vb)
                    exp_uv.append((f32_bits(u), f32_bits(v)))
                b = q * 4
                exp_idx.extend([b, b + 1, b + 2, b + 2, b + 1, b + 3])
                q += 1

    got_pos = [struct.unpack_from("<III", m.mu.mem_read(pos_ptr + i * 12, 12)) for i in range(pos_cnt)]
    got_uv = [struct.unpack_from("<II", m.mu.mem_read(uv_ptr + i * 8, 8)) for i in range(pos_cnt)]
    got_col = [m.r32(col_ptr + i * 4) for i in range(col_cnt)]
    got_idx = list(struct.unpack(f"<{idx_cnt}H", m.mu.mem_read(idx_ptr, idx_cnt * 2))) if idx_cnt else []

    pos_ok = (slot_cnt == 1 and pos_cnt == len(exp_pos) and got_pos == exp_pos)
    uv_ok = (len(got_uv) == len(exp_uv) and got_uv == exp_uv)
    idx_ok = (idx_cnt == len(exp_idx) and got_idx == exp_idx)
    # Check color values are all valid LUT entries and shallow != deep
    col_ok = (col_cnt == pos_cnt and all(c in lut_exp for c in got_col) and len(set(got_col)) >= 2)
    geom_sha = hashlib.sha256(
        m.mu.mem_read(pos_ptr, pos_cnt * 12)
        + m.mu.mem_read(uv_ptr, pos_cnt * 8)
        + m.mu.mem_read(col_ptr, col_cnt * 4)
        + m.mu.mem_read(idx_ptr, idx_cnt * 2)
    ).hexdigest()
    check("Q2_block_mesh_pos", pos_ok, f"quads={q} verts={pos_cnt}")
    check("Q2_block_mesh_uv", uv_ok, f"uvs={len(got_uv)}")
    check("Q2_block_mesh_idx", idx_ok, f"indices={idx_cnt}")
    check("Q2_block_mesh_col", col_ok, f"unique_colors={len(set(got_col))} geom_sha256={geom_sha[:16]}")

    # ── S4: Q1 FUN_6f72f790 逐帧偏移＋纹理帧选择 ──
    lines.append("")
    lines.append("## 4. Q1 逐帧位置/UV 偏移与纹理帧选择 FUN_6f72f790")
    tex_arr = m.alloc(4 * 4)
    for i, h in enumerate((0x11110000, 0x22220001, 0x33330002, 0x44440003)):
        m.w32(tex_arr + i * 4, h)
    m.w32(w_arr + 0x140, 4)
    m.w32(w_arr + 0x144, tex_arr)
    m.w32(w_arr + 0x15C, f32_bits(0.125))
    m.w32(w_arr + 0x160, f32_bits(-0.25))
    m.w32(w_arr + 0x164, f32_bits(3.5))
    m.w32(w_arr + 0x178, 2)
    m.w32(ctx + 0x73C, 0)  # no extra deform layer
    p_tex_out = m.alloc(4)
    m.call(0x6f72f790, args=(blk, 0, p_tex_out), ecx=ctx)
    got_tex = m.r32(p_tex_out)
    got_out_pos_cnt = m.r32(ctx + 0x744)
    got_out_pos_ptr = m.r32(ctx + 0x748)
    got_out_uv_ptr = m.r32(ctx + 0x758)
    p0_x, p0_y, p0_z = struct.unpack_from("<III", m.mu.mem_read(got_out_pos_ptr, 12))
    u0, v0 = struct.unpack_from("<II", m.mu.mem_read(got_out_uv_ptr, 8))
    exp_z0 = f32_bits(f32(u32_to_f32(got_pos[0][2]) + f32(3.5)))
    exp_u0 = f32_bits(f32(u32_to_f32(got_uv[0][0]) + f32(0.125)))
    exp_v0 = f32_bits(f32(u32_to_f32(got_uv[0][1]) + f32(-0.25)))
    check(
        "Q1_frame_offset_and_tex",
        got_tex == 0x33330002 and got_out_pos_cnt == pos_cnt and p0_z == exp_z0 and u0 == exp_u0 and v0 == exp_v0,
        f"tex={hex(got_tex)} cnt={got_out_pos_cnt}",
    )

    # ── S5: Q3 岸波开关 FUN_6f721d60 (8 组合) & 帧动画 FUN_6f715270 & FUN_6f73a830 ──
    lines.append("")
    lines.append("## 5. Q3 岸波开关 FUN_6f721d60 / 帧动画步进 FUN_6f715270 / FUN_6f73a830 划界")
    sw_mm = 0
    for f64 in (0, 1):
        for f68 in (0, 1):
            for f6c in (0, 1):
                m.w32(ctx + 0x964, f64)
                m.w32(ctx + 0x968, f68)
                m.w32(ctx + 0x96C, f6c)
                got = m.call(0x6f721d60, args=(), ecx=ctx)[0]
                exp = 1 if (f64 != 0 and (f68 != 0 or f6c != 0)) else 0
                if got != exp:
                    sw_mm += 1
    check("Q3_shore_wave_switch_8combos", sw_mm == 0, f"mismatch={sw_mm}")

    # FUN_6f715270 multi-step animation check (with ctx+0x964=0 so shore subcall early-outs)
    m.w32(ctx + 0x964, 0)
    anim_cases = [
        ("wrap_uv_and_z_bounce", dict(
            max_x=1.0, min_x=0.0, max_y=1.0, min_y=0.0, max_z=8.0, min_z=-8.0,
            rate_x=0.4, rate_y=-0.3, rate_z=10.0, rev_x=0, rev_y=0,
            num_tex=45, tex_offset=0, tex_rate=20.0,
            u_off=0.8, v_off=0.1, z_off=5.0, dir_x=1, dir_y=1, dir_z=1, time_acc=0.0, tex_idx=0,
        )),
        ("pingpong_uv_and_offset7", dict(
            max_x=0.5, min_x=-0.5, max_y=0.5, min_y=-0.5, max_z=4.0, min_z=-4.0,
            rate_x=0.7, rate_y=0.6, rate_z=6.0, rev_x=1, rev_y=1,
            num_tex=45, tex_offset=7, tex_rate=20.0,
            u_off=0.2, v_off=-0.3, z_off=-2.0, dir_x=1, dir_y=-1, dir_z=-1, time_acc=1.1, tex_idx=0,
        )),
    ]
    for cname, st in anim_cases:
        m.w32(w_arr + 0x110, f32_bits(st["max_x"]))
        m.w32(w_arr + 0x114, f32_bits(st["max_y"]))
        m.w32(w_arr + 0x118, f32_bits(st["max_z"]))
        m.w32(w_arr + 0x11C, f32_bits(st["min_x"]))
        m.w32(w_arr + 0x120, f32_bits(st["min_y"]))
        m.w32(w_arr + 0x124, f32_bits(st["min_z"]))
        m.w32(w_arr + 0x128, f32_bits(st["rate_x"]))
        m.w32(w_arr + 0x12C, f32_bits(st["rate_y"]))
        m.w32(w_arr + 0x130, f32_bits(st["rate_z"]))
        m.w32(w_arr + 0x134, st["rev_x"])
        m.w32(w_arr + 0x138, st["rev_y"])
        m.w32(w_arr + 0x140, st["num_tex"])
        m.w32(w_arr + 0x14C, st["tex_offset"])
        m.w32(w_arr + 0x150, f32_bits(st["tex_rate"]))
        m.w32(w_arr + 0x15C, f32_bits(st["u_off"]))
        m.w32(w_arr + 0x160, f32_bits(st["v_off"]))
        m.w32(w_arr + 0x164, f32_bits(st["z_off"]))
        m.w32(w_arr + 0x168, st["dir_x"] & 0xFFFFFFFF)
        m.w32(w_arr + 0x16C, st["dir_y"] & 0xFFFFFFFF)
        m.w32(w_arr + 0x170, st["dir_z"] & 0xFFFFFFFF)
        m.w32(w_arr + 0x174, f32_bits(st["time_acc"]))
        m.w32(w_arr + 0x178, st["tex_idx"])
        mm = 0
        for dt in (0.1, 0.5, 0.5, 0.75, 1.25):
            m.call(0x6f715270, args=(0, 0, f32_bits(dt)), ecx=ctx)
            model_step_water_anim(st, dt)
            checks = [
                (m.r32(w_arr + 0x15C), f32_bits(st["u_off"])),
                (m.r32(w_arr + 0x160), f32_bits(st["v_off"])),
                (m.r32(w_arr + 0x164), f32_bits(st["z_off"])),
                (m.r32(w_arr + 0x168), st["dir_x"] & 0xFFFFFFFF),
                (m.r32(w_arr + 0x16C), st["dir_y"] & 0xFFFFFFFF),
                (m.r32(w_arr + 0x170), st["dir_z"] & 0xFFFFFFFF),
                (m.r32(w_arr + 0x174), f32_bits(st["time_acc"])),
                (m.r32(w_arr + 0x178), st["tex_idx"]),
            ]
            if any(a != b for a, b in checks):
                mm += 1
        check(f"Q3_anim_{cname}", mm == 0, f"steps=5 final_tex_idx={st['tex_idx']} mismatch={mm}")

    # FUN_6f73a830: verify it passes block sphere center to FUN_6f0cc650(ecx=8, center)
    m.w32(blk + 0x38, f32_bits(1024.0))
    m.w32(blk + 0x3C, f32_bits(2048.0))
    m.w32(blk + 0x40, f32_bits(-100.0))
    m.w32(blk + 0x44, f32_bits(300.0))
    m.w32(blk + 0x48, f32_bits(400.0))
    light_calls = []

    def hook_6f0cc650(mach, ab):
        ecx_v = mach.mu.reg_read(xr.UC_X86_REG_ECX)
        cx = u32_to_f32(mach.r32(ab))
        cy = u32_to_f32(mach.r32(ab + 4))
        cz = u32_to_f32(mach.r32(ab + 8))
        light_calls.append((ecx_v, cx, cy, cz))
        return (3, 0)

    m.add_func_hook(0x6f0cc650, hook_6f0cc650)
    m.call(0x6f73a830, args=(blk,), ecx=ctx)
    check(
        "Q3_6f73a830_block_light_center",
        light_calls == [(8, 1280.0, 2304.0, 100.0)],
        f"calls={light_calls}",
    )

    lines.append("")
    lines.append(f"SUMMARY: PASS={passed} FAIL={failed}")
    text = "\n".join(lines) + "\n"
    return text, passed, failed


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--stdout"
    text, passed, failed = run_probe()
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if failed != 0:
        sys.stdout.write(text)
        sys.stderr.write(f"SELF-TEST FAILED (PASS={passed}, FAIL={failed}); refusing to write.\n")
        sys.exit(1)
    if mode == "--write":
        with open(OUT_PATH, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(f"WROTE {OUT_PATH} sha256={sha} PASS={passed} FAIL={failed}")
    elif mode == "--check":
        old = open(OUT_PATH, "r", encoding="utf-8").read()
        old_sha = hashlib.sha256(old.encode("utf-8")).hexdigest()
        if old != text:
            sys.stderr.write(f"CHECK MISMATCH: disk={old_sha} cur={sha}\n")
            sys.exit(1)
        print(f"CHECK OK {OUT_PATH} sha256={sha} PASS={passed} FAIL={failed}")
    else:
        sys.stdout.write(text)
        print(f"# stdout sha256={sha}")


if __name__ == "__main__":
    main()
