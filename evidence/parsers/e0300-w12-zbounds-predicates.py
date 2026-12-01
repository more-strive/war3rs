# -*- coding: utf-8 -*-
"""e0300-w12-zbounds-predicates.py — W12 世界渲染纯取证窗（E-0300 增补十一）总探针。

零桥 capstone + uc_emu32 盘面真字节执行对拍（零 REA job、零 crates/ 行为码、零 War3.exe 进程）：
  - Q1: 块 +0x40/+0x44 (z min/max) 写方全扫 + FUN_6f71f370 逐式转录 + 6 组真字节验收向量
  - Q2: 特殊格三谓词体 (6f72e020/6f732f20/6f72cf30) 及子链 (6f726e80/6f72d1d0/6f727010/6f727b70/6f726e20/6f733040)
        + FUN_6f72d060 四条决策路径定点向量 + 625 格随机对拍 + FUN_6f72d1d0 1-角旧实现分歧反例
  - Q3: 设备态 shadow 上电初值 (6f0e8630/6f0e3ee0/6f0e4520/6f0e44a0/6f0eaa60) + entity+0x2d0/首模板槽链
  - Q4: 增补五老洞攻坚——BindBlockB08 (thunk 0x6f017a50→0x6f0e44a0) + LayerRingBand/LayerTableLoad (6f72b160→6f743420)
  - Q5: BLEND_DST[6]=0x2601/[7]=0x800 与 ALPHAREF[6]=0x20 表界与索引上限裁定

用法：
  python -I -X utf8 evidence/parsers/e0300-w12-zbounds-predicates.py            # 打印全量报告到 stdout
  python -I -X utf8 evidence/parsers/e0300-w12-zbounds-predicates.py --write    # 自检全绿后写入摘要文件
  python -I -X utf8 evidence/parsers/e0300-w12-zbounds-predicates.py --check    # 复算并与在库摘要逐字节比对
"""
import hashlib
import importlib.util
import os
import random
import struct
import sys

import capstone
from capstone.x86 import X86_OP_MEM

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
DLL_DEFAULT = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_PATH = os.path.join(ROOT, "evidence", "summaries", "e0300-w12-zbounds-predicates.txt")
GAMEDLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def _load(name, fname):
    sp = importlib.util.spec_from_file_location(name, os.path.join(HERE, fname))
    mod = importlib.util.module_from_spec(sp)
    sp.loader.exec_module(mod)
    return mod


Z = _load("w44e_zero", "e0300-w44e-zero.py")
M = _load("w12_models", "e0300-w12-models.py")
P = _load("w12_parts", "e0300-w12-emu-parts.py")


def _sha256(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def _encode_xy_z(x_world, y_world, raw_z_units, layer, flags12, water_raw_units=0.0, idx=0):
    """构造 0x1c 字节 TerrainVertex 装载记录字段（rec0, rec1, byte8, byte9, byte10, flags12）。"""
    # raw_z = f32(((rec0 & 0x3fff) | 0x22c000) << 9) - 6144.0 => mantissa14 = (fbits(raw_z+6144) >> 9) & 0x3fff
    zb = (M.fbits(raw_z_units + 6144.0) >> 9) & 0x3FFF
    # X/Y 原点编码：x = f32(((rec0>>9)&0x7fc000)|0x47800000) - 98304.0 -> 落 rec0 高位 [31:23] (9 bit)
    xb = ((M.fbits(x_world + 98304.0) & 0x7FC000) << 9) & 0xFFFFC000
    yb = (M.fbits(y_world + 98304.0) & 0x7FC000)
    # 注意：rec0 位域 x=[31:23], y=[22:14], z=[13:0] 不重叠！
    rec0 = (xb & 0xFF800000) | (yb & 0x007FC000) | zb
    wb = ((M.fbits(water_raw_units + 6144.0) & 0x7FFE00) << 9) & 0xFFFC0000
    rec1 = wb | (idx & 0x3FFFF)
    return {"rec0": rec0, "rec1": rec1, "byte8": 0, "byte9": 0, "byte10": layer & 0xF, "flags12": flags12}


def _write_grid(m, host, w, h, grid, layer_cap=15, water_count=0, layer0_height=0.0):
    cells = m.alloc((w + 1) * (h + 1) * 0x1C + 32)
    m.mu.mem_write(cells, b"\x00" * ((w + 1) * (h + 1) * 0x1C))
    for i, rec in enumerate(grid):
        base = cells + i * 0x1C
        m.w32(base + 0, rec["rec0"])
        m.w32(base + 4, rec["rec1"])
        b8_11 = (rec["byte8"] & 0xFF) | ((rec["byte9"] & 0xFF) << 8) | ((rec["byte10"] & 0xFF) << 16)
        m.w32(base + 8, b8_11)
        m.w32(base + 0xC, rec["flags12"] & 0xFFFF)
    m.w32(host + 0xB4, w)
    m.w32(host + 0xB8, h)
    m.w32(host + 0xE0, (w + 1) * (h + 1))
    m.w32(host + 0xE4, cells)
    m.w32(host + 0x790, 0)  # 无附加形变层
    m.w32(host + 0x988, layer_cap)
    m.w32(host + 0x30C, water_count)
    if water_count > 0:
        wli = m.alloc(0x180)
        m.mu.mem_write(wli, b"\x00" * 0x180)
        m.w32(wli + 0x108, M.fbits(layer0_height))
        m.w32(host + 0x310, wli)
    else:
        m.w32(host + 0x310, 0)
    return cells


def run_q1(dll_path, img, add_line, check):
    add_line("=" * 72)
    add_line("一、Q1：块 +0x40/+0x44（z min/max）与 +0x48 包围球半径写方")
    add_line("=" * 72)

    # ── 静态全扫描与调用链核对 ──
    xr = Z.xref_index(img, [0x6F71F370, 0x6F726430, 0x6F73D9F0, 0x6F726500])
    callers_f370 = sorted(Z.site_entry(img, img.va2off(s))[0] for s, _ in xr[0x6F71F370])
    check(
        callers_f370 == [0x6F717820, 0x6F741770],
        f"Q1-S1 FUN_6f71f370 全 .text 恰 2 处调用：FUN_6f717820（块首建/0x8000）与 FUN_6f741770（脏 bit0 重放置）",
    )
    # 扫描地形带 0x6f708000..0x6f74b000 内所有非栈 [reg+0x40/+0x44] 浮点写站（movss/fstp）
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    f_writes = set()
    for a in (img.off2va(o) for o in img.anchors):
        if not (0x6F708000 <= a < 0x6F74B000):
            continue
        for g in md.disasm(img.data[img.va2off(a):img.func_end_off(a)], a):
            if g.mnemonic in ("movss", "fstp", "fst") and g.operands and g.operands[0].type == X86_OP_MEM:
                om = g.operands[0].mem
                if om.disp in (0x40, 0x44) and om.base != 0 and g.reg_name(om.base) not in ("esp", "ebp"):
                    f_writes.add((g.address, g.mnemonic, g.op_str))
    f_addrs = sorted(x[0] for x in f_writes)
    check(
        f_addrs == [0x6F71F421, 0x6F71F442, 0x6F71F491, 0x6F71F4A3, 0x6F7412FA, 0x6F741314],
        f"Q1-S2 地形带浮点写 [reg+0x40/44] 全集恰 6 址：FUN_6f71f370×4（0x94 块）＋ FUN_6f740f10×2（0xa0 splat 槽 AABB）",
    )
    # 核对 0x94 块元素 ctor FUN_6f70db60 不写 +0x40/+0x44/+0x48
    ctor_ins = Z.body(img, 0x6F70DB60)["ins"]
    ctor_disps = {g.operands[0].mem.disp for g in ctor_ins if g.operands and g.operands[0].type == X86_OP_MEM}
    check(
        0x40 not in ctor_disps and 0x44 not in ctor_disps and 0x48 not in ctor_disps,
        "Q1-S3 0x94 块元素 ctor FUN_6f70db60（被 FUN_6f73bb80←6f73dc00 调）不写 +0x40/+0x44/+0x48",
    )
    # 核对 FUN_6f726430 (AABB) 与 FUN_6f726500 (包围球) 消费者及 CRT 静初 0x6f017bb0/bf0/c10
    check(
        Z.word(img, 0x6FA59548) == 0x45C00000 and Z.word(img, 0x6F950D88) == 0x3F000000
        and Z.word(img, 0x6F95D80C) == 0x43000000 and Z.word(img, 0x6FB6A674) == 0x44000000,
        "Q1-S4 常量锚：6144.0@6fa59548, 0.5@6f950d88, 128.0@6f95d80c, 512.0@6fb6a674",
    )

    # ── uc_emu32 真字节对拍 6 组块场景 ──
    m = P._new_machine(dll_path)
    # 运行真实 .CRT$XCU 静态初始化器建立 DAT_6fbede6c(-256), DAT_6fbede94(256), DAT_6fbede98(256)
    m.call(0x6F017BB0)
    m.call(0x6F017BF0)
    m.call(0x6F017C10)
    check(
        m.r32(0x6FBEDE6C) == M.fbits(-256.0) and m.r32(0x6FBEDE94) == M.fbits(256.0)
        and m.r32(0x6FBEDE98) == M.fbits(256.0),
        "Q1-E1 真字节 CRT 静初 0x6f017bb0/bf0/c10：DAT_6fbede6c=-256.0, DAT_6fbede94/98=256.0",
    )

    scenarios = [
        ("V1_flat_dry_4x4", 8, 8, 0, 0, 0, 0.0, 1000.0, -1000.0,
         lambda x, y: (0.0, 2, 0, 0.0)),
        ("V2_sloped_cliff_step", 8, 8, 1, 0, 0, 0.0, 1000.0, -1000.0,
         lambda x, y: (float((x - 4) * 16 - y * 8), 2 + (1 if x >= 6 else 0) + (1 if y >= 2 else 0), 0, 0.0)),
        ("V3_clamped_edge_6x5", 6, 5, 1, 1, 0, 0.0, 500.0, -500.0,
         lambda x, y: (float((x - 4) * 40 + (y - 4) * 24), 3 if (x == 6 and y == 5) else 1, 0, 0.0)),
        ("V4_water_raises_zmax", 8, 8, 0, 1, 1, -89.6, 1000.0, -1000.0,
         lambda x, y: (-128.0 if (x == 2 and y == 6) else 0.0, 1 if (x == 2 and y == 6) else 2,
                       0x10 if (x == 2 and y == 6) else 0, 320.0 if (x == 2 and y == 6) else 0.0)),
        ("V5_water_submerged_or_flag0", 8, 8, 0, 0, 1, -89.6, 1000.0, -1000.0,
         lambda x, y: (64.0, 4, 0x10 if (x == 1 and y == 1) else 0,
                       100.0 if (x == 1 and y == 1) else 900.0)),
        ("V6_water_and_host_clamp", 8, 8, 1, 1, 1, 64.0, -50.0, 50.0,
         lambda x, y: (-96.0 if (x == 5 and y == 5) else 48.0, 2,
                       0x10 if (x == 6 and y == 7) else 0, 200.0 if (x == 6 and y == 7) else 0.0)),
    ]

    bad_q1 = 0
    add_line("Q1 块 z 界验收向量（FUN_6f71f370 + FUN_6f726430 AABB + FUN_6f726500 包围球，uc_emu32 逐位对拍）：")
    for name, w, h, bcol, brow, wcnt, lh, hmin0, hmax0, fn in scenarios:
        host = m.alloc(0xA00)
        m.mu.mem_write(host, b"\x00" * 0xA00)
        m.w32(host + 0xD4, M.fbits(hmin0))
        m.w32(host + 0xD8, M.fbits(hmax0))
        grid = []
        stride = w + 1
        for y in range(h + 1):
            for x in range(w + 1):
                rz, lv, flg, wr = fn(x, y)
                grid.append(_encode_xy_z(x * 128.0 - 512.0, y * 128.0 - 512.0, rz, lv, flg, wr, y * stride + x))
        _write_grid(m, host, w, h, grid, layer_cap=15, water_count=wcnt, layer0_height=lh)
        blk = m.alloc(0x94)
        m.mu.mem_write(blk, b"\x00" * 0x94)
        m.w32(blk + 0x30, bcol)
        m.w32(blk + 0x34, brow)
        ox = M.f32(bcol * 512.0 - 512.0)
        oy = M.f32(brow * 512.0 - 512.0)
        m.w32(blk + 0x38, M.fbits(ox))
        m.w32(blk + 0x3C, M.fbits(oy))

        m.call(0x6F71F370, args=(blk,), ecx=host)
        g_zmin, g_zmax, g_rad = m.r32(blk + 0x40), m.r32(blk + 0x44), m.r32(blk + 0x48)
        g_hmin, g_hmax = m.r32(host + 0xD4), m.r32(host + 0xD8)

        w_zmin, w_zmax, w_rad, w_hmin, w_hmax = M.ref_block_zbounds(
            grid, w, h, bcol, brow, wcnt, lh, M.f32(hmin0), M.f32(hmax0)
        )
        # 消费对拍：FUN_6f726430 (AABB) & FUN_6f726500 (Sphere)
        pmin, pmax = m.alloc(12), m.alloc(12)
        m.call(0x6F726430, args=(blk, pmin, pmax), ecx=host)
        ga_min = tuple(m.r32(pmin, 3))
        ga_max = tuple(m.r32(pmax, 3))
        wa_min, wa_max = M.ref_block_aabb(ox, oy, w_zmin, w_zmax)
        pcen, prad = m.alloc(12), m.alloc(4)
        m.call(0x6F726500, args=(blk, pcen, prad), ecx=host)
        gs_cen = tuple(m.r32(pcen, 3))
        gs_rad = m.r32(prad)
        ws_cen, ws_rad = M.ref_block_sphere(ox, oy, w_zmin, w_zmax, w_rad)

        ok_row = (
            g_zmin == M.fbits(w_zmin) and g_zmax == M.fbits(w_zmax) and g_rad == M.fbits(w_rad)
            and g_hmin == M.fbits(w_hmin) and g_hmax == M.fbits(w_hmax)
            and ga_min == tuple(M.fbits(v) for v in wa_min)
            and ga_max == tuple(M.fbits(v) for v in wa_max)
            and gs_cen == tuple(M.fbits(v) for v in ws_cen) and gs_rad == M.fbits(ws_rad)
        )
        if not ok_row:
            bad_q1 += 1
        add_line(
            f"  {name}: +40=0x{g_zmin:08x}({M.ffrom(g_zmin):.2f}) +44=0x{g_zmax:08x}({M.ffrom(g_zmax):.2f}) "
            f"+48=0x{g_rad:08x}({M.ffrom(g_rad):.4f}) host_z=({M.ffrom(g_hmin):.2f},{M.ffrom(g_hmax):.2f}) "
            f"AABB_z=({M.ffrom(ga_min[2]):.2f},{M.ffrom(ga_max[2]):.2f}) sph_cz={M.ffrom(gs_cen[2]):.2f}"
        )
    check(bad_q1 == 0 and P._check_zero_page_clean(m), f"Q1-E2 6 组块 z 界／包围球／AABB 真字节逐位对拍不符={bad_q1}")


def run_q2(dll_path, img, add_line, check):
    add_line("")
    add_line("=" * 72)
    add_line("二、Q2：特殊格三谓词体逐式闭合（FUN_6f72d060／6f72e020／6f732f20／6f72cf30）")
    add_line("=" * 72)

    # ── 静态表 0x6fa58408..0x6fa58588 钉值核对 ──
    up_disk = tuple(img.data[img.va2off(0x6FA58408 + i * 0x18):img.va2off(0x6FA58408 + i * 0x18) + 4] for i in range(16))
    lo_disk = tuple(img.data[img.va2off(0x6FA5840C + i * 0x18):img.va2off(0x6FA5840C + i * 0x18) + 4] for i in range(16))
    check(
        up_disk == M.RAMP_UPPER_16 and lo_disk == M.RAMP_LOWER_16,
        "Q2-S1 0x6fa58408..0x6fa58588 16×0x18B 斜坡匹配表（+0 上半 16 串 / +4 下半 16 串）逐字节符",
    )

    m = P._new_machine(dll_path)
    m.w32(0x6FBED448, 1)  # 强制 FUN_6f72d1d0 走实时计算路径（不消费旧 bit10/11 缓存）

    def _run_cell(w, h, grid, col, row, layer_cap=15):
        host = m.alloc(0xA00)
        m.mu.mem_write(host, b"\x00" * 0xA00)
        _write_grid(m, host, w, h, grid, layer_cap=layer_cap)
        d060, _ = m.call(0x6F72D060, args=(col, row), ecx=host)
        e020, _ = m.call(0x6F72E020, args=(col, row), ecx=host)
        f2f20, _ = m.call(0x6F732F20, args=(col, row), ecx=host)
        cf30, _ = m.call(0x6F72CF30, args=(col, row), ecx=host)
        c4_buf = m.alloc(8)
        m.call(0x6F726E20, args=(col, row, c4_buf), ecx=host)
        c4 = bytes(m.mu.mem_read(c4_buf, 4))
        idx_buf = m.alloc(4)
        m.w32(idx_buf, 0xFFFFFFFF)
        f3040, _ = m.call(0x6F733040, args=(col, row, idx_buf), ecx=host)
        return d060, e020, f2f20, cf30, f3040, c4

    # ── 构造覆盖 FUN_6f72d060 全部四条（细分六支）决策路径的定点网格 ──
    def _mk_grid(w, h, fn):
        g = []
        for r in range(h + 1):
            for c in range(w + 1):
                lv, flg = fn(c, r)
                g.append(_encode_xy_z(0.0, 0.0, 0.0, lv, flg, 0.0, r * (w + 1) + c))
        return g

    # 标准单坡网格 (5x5 corners, W=4, H=4):
    # row 2..4 的 col 0..1 为 layer 3+cliff(bit1)，col 2..3 的 row 2..3 为 layer 2+cliff(bit1)，其余为 layer 2 无 cliff
    # 实测每个角的角字符并精确选取命中路径 2a (HRAA), 2b (RLAA), 2c (e020=1 & 2f20=0) 的格！
    def _ramp_fn(c, r):
        if r == 2 and c == 1:
            return (3, 2)  # 'H'
        if r == 2 and c == 2:
            return (2, 2)  # 'R' (left=(1,2) cliff lv3, right=(3,2) cliff lv2 => p1=1, p3=0)
        if r == 2 and c == 3:
            return (2, 2)  # 'L'
        return (2, 0)

    # 构造一条保证命中 e020=1 & 2f20=0 的网格（例如两相邻 R 形成 RRAA，不在 16 表中）
    def _unmatched_ramp_fn(c, r):
        if r == 2 and c == 1:
            return (3, 2)  # H
        if r == 2 and c == 2:
            return (2, 2)  # R
        if r == 2 and c == 3:
            return (2, 2)  # L
        if r == 1 and c == 2:
            return (2, 2)  # cliff
        if r == 3 and c == 2:
            return (3, 2)  # H -> 使 (2,2) 同时满足 p1=1 & p3=1 => 'S'!
        return (2, 0)

    fixed_cases = [
        ("P1_bit3_shortcircuit", 4, 4, _mk_grid(4, 4, lambda c, r: (2, 8 if (c == 1 and r == 1) else 0)), 1, 1),
        ("P2a_e020_3040_upper_HRAA", 4, 4, _mk_grid(4, 4, _ramp_fn), 1, 1),
        ("P2b_e020_2f20_lower_RLAA", 4, 4, _mk_grid(4, 4, _ramp_fn), 2, 1),
        ("P2c_e020_true_2f20_false", 4, 4, _mk_grid(4, 4, _unmatched_ramp_fn), 1, 1),
        ("P3a_e020_false_cf30_true", 4, 4, _mk_grid(4, 4, lambda c, r: (3 if c >= 2 else 2, 0)), 1, 1),
        ("P3b_e020_false_cf30_false", 4, 4, _mk_grid(4, 4, lambda c, r: (2, 0)), 1, 1),
    ]
    bad_fixed = 0
    seen_paths = set()
    add_line("Q2 特殊格谓词 FUN_6f72d060 全四路（六子支）定点验收向量（uc_emu32 真字节对拍）：")
    for label, w, h, grid, col, row in fixed_cases:
        d060, e020, f2f20, cf30, f3040, c4 = _run_cell(w, h, grid, col, row)
        r_d060, path_tag = M.ref_d060(grid, w, h, col, row, 15)
        r_e020 = M.ref_e020(grid, w, h, col, row, 15)
        r_2f20 = M.ref_2f20(grid, w, h, col, row, 15)
        r_cf30 = M.ref_cf30(grid, w, h, col, row)
        r_3040, _ = M.ref_3040(grid, w, h, col, row, 15)
        r_c4 = M.ref_cell_chars4(grid, w, h, col, row, 15)
        if (d060, e020, f2f20, cf30, f3040, c4) != (r_d060, r_e020, r_2f20, r_cf30, r_3040, r_c4):
            bad_fixed += 1
        seen_paths.add((path_tag, f3040))
        add_line(
            f"  {label}: chars4={c4.decode('ascii')} d060={d060} e020={e020} 3040={f3040} 2f20={f2f20} cf30={cf30} [{path_tag}]"
        )
    check(
        bad_fixed == 0 and len(seen_paths) == 6,
        f"Q2-E1 六定点支全覆盖且与独立模型 0 不符（覆盖分支数={len(seen_paths)}/6, 不符={bad_fixed}）",
    )

    # ── 勘误反例：FUN_6f72d1d0 4-角/格 vs terrain_normal.rs 旧 1-角/格 ──
    ce_grid = _mk_grid(4, 4, lambda c, r: (3, 2) if (c == 1 and r == 1) else ((2, 2) if (c == 2 and r == 2) else (3, 0)))
    host_ce = m.alloc(0xA00)
    m.mu.mem_write(host_ce, b"\x00" * 0xA00)
    _write_grid(m, host_ce, 4, 4, ce_grid, layer_cap=15)
    emu_hi, _ = m.call(0x6F72D1D0, args=(1, 1), ecx=host_ce)
    ref_hi = M.ref_corner_is_high(ce_grid, 4, 4, 1, 1, 15)
    old_hi = M.old_1corner_is_high(ce_grid, 4, 4, 1, 1, 15)
    check(
        emu_hi == 1 and ref_hi == 1 and old_hi == 0,
        f"Q2-E2 FUN_6f72d1d0 勘误反例 (1,1)：真字节={emu_hi} == 4-角/格模型={ref_hi} != terrain_normal.rs 旧 1-角/格={old_hi}",
    )

    # ── 验证 FUN_6f72d1d0 缓存写回 ([0x6fbed448]==0 写 bit10/bit11) ──
    m.w32(0x6FBED448, 0)
    cells_ce = _write_grid(m, host_ce, 4, 4, ce_grid, layer_cap=15)
    emu_hi_c1, _ = m.call(0x6F72D1D0, args=(1, 1), ecx=host_ce)
    flg_after = m.r32(cells_ce + (1 * 5 + 1) * 0x1C + 0xC) & 0xFFFF
    emu_hi_c2, _ = m.call(0x6F72D1D0, args=(1, 1), ecx=host_ce)
    m.w32(0x6FBED448, 1)
    check(
        emu_hi_c1 == 1 and emu_hi_c2 == 1 and (flg_after & 0xC00) == 0xC00,
        f"Q2-E3 FUN_6f72d1d0 缓存写回（[0x6fbed448]==0）：初算={emu_hi_c1} 写回 flags12=0x{flg_after:04x}(bit11|bit10) 复读={emu_hi_c2}",
    )

    # ── 625 格随机全量对拍（25 张 6×6 网格 × 25 格；同时统计 1-角旧实现分歧数）──
    rng = random.Random(0x20261201)
    bad_rand = 0
    total_cells = 0
    path_hist = {}
    old_d1d0_diffs = 0
    for _ in range(25):
        w, h = 5, 5
        grid = []
        for r in range(h + 1):
            for c in range(w + 1):
                lv = rng.randint(1, 3)
                flg = (2 if rng.random() < 0.45 else 0) | (8 if rng.random() < 0.08 else 0)
                grid.append(_encode_xy_z(0.0, 0.0, 0.0, lv, flg, 0.0, r * (w + 1) + c))
        host = m.alloc(0xA00)
        m.mu.mem_write(host, b"\x00" * 0xA00)
        _write_grid(m, host, w, h, grid, layer_cap=15)
        for r in range(h):
            for c in range(w):
                d060, _ = m.call(0x6F72D060, args=(c, r), ecx=host)
                r_d060, ptag = M.ref_d060(grid, w, h, c, r, 15)
                if d060 != r_d060:
                    bad_rand += 1
                path_hist[ptag] = path_hist.get(ptag, 0) + 1
                total_cells += 1
                if M.ref_corner_is_high(grid, w, h, c, r, 15) != M.old_1corner_is_high(grid, w, h, c, r, 15):
                    old_d1d0_diffs += 1
    check(
        bad_rand == 0 and P._check_zero_page_clean(m) and old_d1d0_diffs > 0,
        f"Q2-E4 随机 625 格 FUN_6f72d060 真字节对拍 0 不符（路径分布={sorted(path_hist.items())}；旧 1-角模型分歧格={old_d1d0_diffs}）",
    )


def build_report(dll_path):
    lines = []
    stats = [0, 0]

    def add_line(s):
        lines.append(s)

    def check(cond, msg):
        stats[0 if cond else 1] += 1
        lines.append(f"  [{'PASS' if cond else 'FAIL'}] {msg}")

    dll_sha = _sha256(dll_path)
    img = Z.load_img()
    models_sha = _sha256(os.path.join(HERE, "e0300-w12-models.py"))
    parts_sha = _sha256(os.path.join(HERE, "e0300-w12-emu-parts.py"))

    add_line("# e0300 增补十一 · W12 世界渲染线零桥＋真字节对拍摘要（纯静态，零 REA job 零进程）")
    add_line(f"# 目标：Game.dll sha256 {dll_sha}（ImageBase 0x6f000000）")
    add_line(f"# 依赖：e0300-w12-models.py sha256={models_sha[:16]} / e0300-w12-emu-parts.py sha256={parts_sha[:16]}")
    add_line("# 复跑：python -I -X utf8 evidence/parsers/e0300-w12-zbounds-predicates.py --check")
    add_line("")
    check(dll_sha == GAMEDLL_SHA, "TARGET Game.dll sha256 逐位匹配基准")

    run_q1(dll_path, img, add_line, check)
    run_q2(dll_path, img, add_line, check)
    P.run_q3(dll_path, img, Z, add_line, check)
    P.run_q4_q5(dll_path, img, Z, add_line, check)
    P.verify_cited_pins(img, Z, add_line, check)

    add_line("")
    add_line("=" * 72)
    add_line(f"# 汇总 PASS={stats[0]} FAIL={stats[1]}")
    add_line("=" * 72)
    return "\n".join(lines) + "\n", stats[0], stats[1]


def main(argv):
    write_mode = "--write" in argv
    check_mode = "--check" in argv
    args = [a for a in argv[1:] if not a.startswith("--")]
    dll_path = args[0] if args else DLL_DEFAULT
    text, n_pass, n_fail = build_report(dll_path)
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if write_mode:
        if n_fail != 0:
            print(text)
            print(f"REFUSED --write: PASS={n_pass} FAIL={n_fail}", file=sys.stderr)
            return 1
        os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
        with open(SUMMARY_PATH, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(f"WROTE {SUMMARY_PATH} PASS={n_pass} FAIL=0 sha256={digest}")
        return 0
    if check_mode:
        if n_fail != 0:
            print(text)
            print(f"FAIL --check: PASS={n_pass} FAIL={n_fail}", file=sys.stderr)
            return 1
        existing = open(SUMMARY_PATH, "r", encoding="utf-8").read()
        if existing != text:
            print(f"MISMATCH {SUMMARY_PATH} (cur sha256={digest})", file=sys.stderr)
            return 1
        print(f"MATCH {SUMMARY_PATH} PASS={n_pass} FAIL=0 sha256={digest}")
        return 0
    sys.stdout.write(text)
    return 0 if n_fail == 0 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
