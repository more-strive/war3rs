#!/usr/bin/env python3
"""probe_e0314_terrain_widget_emu.py — E-0314 地形通行与形变 native 族＋Widget 生命与坐标 native 族
uc_emu32 真字节对拍探针（Game.dll 真实 x86-32 指令流 × 独立 Python 参考模型 e0314_models.py）

被测真体（全部 native 入口与其内核逐句真字节执行，见 e0314_rig.STUBS 以外的全部调用）：
  Q1 GetTerrainType/Variance/CliffLevel（0x6f1e59c0/0x6f1e5a10/0x6f1e5920）、SetTerrainType（0x6f1f6c90→FUN_6f71bf80）
  Q2 IsTerrainPathable/SetTerrainPathable（0x6f1e8440/0x6f1f6c60→FUN_6f030d70/0x6f030690/0x6f036e20/0x6f0f5100）
  Q3 TerrainDeform* 六 native、四高度函数、逐帧更新 FUN_6f73fa20、求值 FUN_6f73f7a0、烘焙 FUN_6f7232a0、采样 FUN_6f725d00
  Q4 Get/SetWidgetLife、GetWidgetX/Y（四类虚槽真体＋FloatMiniB 写值＋位置读链 FUN_6f03d790）

替身（不替代被测算式；清单与自清栈字节数见 e0314_rig.STUBS）：Storm 分配器、CRT memset/memcmp/rand/_except1、
  libm sqrt/cos/sin（Python 双精度）、渲染块层/子系统通知（记录桩）、事件与差报分发（记录桩）、
  属性修正链（scale=1.0）、修饰键态与 RNG（脚本化输入）、Widget 句柄解析门（合成表）。

用法：
  python -I evidence/parsers/probe_e0314_terrain_widget_emu.py [--write]
"""

import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import e0314_models as M  # noqa: E402
from e0314_rig import A, RECORD, SCRIPTED, STUBS, Rig, fourcc_engine  # noqa: E402
from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL  # noqa: E402
from uc_emu32 import Machine  # noqa: E402

SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0314-terrain-widget-emu.txt")
DEPS = ["e0314_rig.py", "e0314_models.py", "uc_emu32.py", "probe_e0308_hero_static.py", "probe_e0130_mpq_effective.py"]

CHECKS = []
LINES = []


def chk(tag, cond, detail=""):
    CHECKS.append((tag, bool(cond), detail))


def f2u(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def u2f(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def sig(x):
    return struct.unpack("<i", struct.pack("<I", x & 0xFFFFFFFF))[0]


def u32(x):
    return x & 0xFFFFFFFF


def i32(x):
    return sig(u32(x))


def sha_file(p):
    return hashlib.sha256(open(p, "rb").read()).hexdigest()


# ----------------------------------------------------------------------
# 合成世界的模型侧视图
# ----------------------------------------------------------------------
class View:
    """把执行台内存投影成 e0314_models 需要的 mgr/dom/pf 字典（模型只读快照，写走模型自己的副本）。"""

    def __init__(self, r):
        self.r = r
        m = r.m
        self.recs = [tuple(m.r32(r.corners + 0x1C * i, 7)) for i in range((r.w + 1) * (r.h + 1))]
        self.cells = [m.r32(r.cell(c, rr)) for rr in range(r.ph) for c in range(r.pw)]
        w1 = m.r32(r.terrain + 0xBC)
        h1 = m.r32(r.terrain + 0xC0)
        self.mgr = {
            "ox": m.rf(r.terrain + 0xC8), "oy": m.rf(r.terrain + 0xC4), "w": r.w, "h": r.h, "w1": w1, "h1": h1,
            "minx": m.rf(r.domain + 0x6C), "miny": m.rf(r.domain + 0x70),
            "maxx": m.rf(r.domain + 0x74), "maxy": m.rf(r.domain + 0x78),
            "margin": m.rf(0x6FBB8238), "ntiles": m.r32(r.terrain + 0xF0),
            "tile_id": self.tile_id, "tile_index": self.tile_index, "var_table": list(r.var_table),
            "rec": lambda i: self.recs[i], "write_rec": self.write_rec,
        }
        self.dom = {"minx": self.mgr["minx"], "miny": self.mgr["miny"]}
        self.pf = {"w": r.pw, "h": r.ph, "cells": lambda i: self.cells[i], "set_cell": self.set_cell}

    def tile_id(self, t):
        return self.r.m.r32(self.r.tile_table + 16 * t)

    def tile_index(self, tid):
        for i, (cc, _) in enumerate(self.r.tiles):
            if fourcc_engine(cc) == tid:
                return i
        return -1

    def write_rec(self, i, new):
        self.recs[i] = tuple(new)

    def set_cell(self, i, v):
        self.cells[i] = v


def engine_recs(r):
    m = r.m
    return [tuple(m.r32(r.corners + 0x1C * i, 7)) for i in range((r.w + 1) * (r.h + 1))]


def engine_cells(r):
    return [r.m.r32(r.cell(c, rr)) for rr in range(r.ph) for c in range(r.pw)]


def fill(r, tile_fn, var_fn, level_fn, flags_fn=lambda c, rr: 0):
    for rr in range(r.h + 1):
        for c in range(r.w + 1):
            r.set_corner(c, rr, tile=tile_fn(c, rr), var=var_fn(c, rr), level=level_fn(c, rr), flags=flags_fn(c, rr))


def fp(r, v):
    p = r.m.alloc(4)
    r.m.wf(p, v)
    return p


def read3(r, entry, x, y):
    return r.call(entry, args=(fp(r, x), fp(r, y))) & 0xFFFFFFFF


# ----------------------------------------------------------------------
# Q1 运行期地形格读写
# ----------------------------------------------------------------------
READ_DX = (-2000.0, -900.0, -300.0, -129.0, -128.0, -64.0, -1.0, -0.5, 0.0, 0.5, 1.0, 63.4, 63.5, 63.6, 63.9,
           64.0, 100.5, 127.9, 128.0, 200.0, 500.3, 895.9, 896.0, 1000.0, 2000.0)
READ_DY = (-2000.0, -128.0, -1.0, 0.0, 63.5, 63.9, 64.0, 300.25, 767.0, 768.0, 900.0)


def q1_reads():
    r = Rig(w=15, h=11)
    fill(r, tile_fn=lambda c, rr: (c * 3 + rr) % 16, var_fn=lambda c, rr: (c + 7 * rr) % 32,
         level_fn=lambda c, rr: (c // 2 + rr) % 16)
    v = View(r)
    bad = []
    n = 0
    notch = []
    for dx in READ_DX:
        for dy in READ_DY:
            x, y = r.ox + dx, r.oy + dy
            gt = read3(r, A["NativeGetTerrainType"], x, y)
            gv = read3(r, A["NativeGetTerrainVariance"], x, y)
            gc = read3(r, A["NativeGetTerrainCliffLevel"], x, y)
            et = M.get_terrain_type(x, y, v.mgr)
            ev = M.get_terrain_variance(x, y, v.mgr)
            ec = M.get_terrain_cliff_level(x, y, v.mgr) & 0xFFFFFFFF
            n += 3
            if (gt, gv, gc) != (et, ev, ec):
                bad.append((x, y, gt, et, gv, ev, gc, ec))
            if dx < 0 and dy == 0.0 and gt != 0:
                notch.append((dx, gt))
    chk("q1_read_275pts", not bad, "n=%d bad=%d %s" % (n, len(bad), bad[:3]))
    LINES.append("## Q1-a 地形读 native 对拍：%d 点 ×3 native = %d 项，不符 %d" % (len(READ_DX) * len(READ_DY), n, len(bad)))
    LINES.append("  地图: W=15 H=11，原点 (%.1f,%.1f)，tile 表 4 项（Ldrt/Ldro/VGrp/NotH）；角点 tile=(3c+r)%%16 var=(c+7r)%%32 level=(c//2+r)%%16"
                 % (r.ox, r.oy))
    LINES.append("  原点左侧查询不越界（取整技巧对负值不取负，返回 |v| 取整低位翻转后的列）: " + ", ".join("dx=%g→'0x%08x'" % t for t in notch))
    # 钳制边距 M=[0x6fbb8238]=32.0f（真静态初始化体）：x 贴上界时 GetTerrainCliffLevel 夹到 max−32
    x_hi = r.ox + 128.0 * r.w
    m = r.m
    xm = x_hi + 100.0                         # 越上界：M=32 → 夹到 max−32（四分之一格 59 → 列 15）；M=0 → 四分之一格 63 → 列 16（越 W，读下一行首记录）
    got = read3(r, A["NativeGetTerrainCliffLevel"], xm, r.oy + 100.0)
    exp = M.get_terrain_cliff_level(xm, r.oy + 100.0, v.mgr) & 0xFFFFFFFF
    chk("q1_cliff_clamp_M32", got == exp, "got=0x%08x exp=0x%08x" % (got, exp))
    m.wf(0x6FBB8238, 0.0)
    v.mgr["margin"] = 0.0
    got2 = read3(r, A["NativeGetTerrainCliffLevel"], xm, r.oy + 100.0)
    exp2 = M.get_terrain_cliff_level(xm, r.oy + 100.0, v.mgr) & 0xFFFFFFFF
    low = (read3(r, A["NativeGetTerrainCliffLevel"], r.ox - 500.0, r.oy + 100.0),
           read3(r, A["NativeGetTerrainCliffLevel"], r.ox + 100.0, r.oy - 500.0))
    chk("q1_cliff_clamp_M0", got2 == exp2, "M=0: got=0x%08x exp=0x%08x (M=32 时 0x%08x)" % (got2, exp2, got))
    chk("q1_cliff_oob_low", list(low) == [M.get_terrain_cliff_level(r.ox - 500.0, r.oy + 100.0, v.mgr) & 0xFFFFFFFF,
                                        M.get_terrain_cliff_level(r.ox + 100.0, r.oy - 500.0, v.mgr) & 0xFFFFFFFF],
        "x<原点 / y<原点 → %s" % [hex(x) for x in low])
    m.wf(0x6FBB8238, 32.0)
    v.mgr["margin"] = 32.0
    got4 = read3(r, A["NativeGetTerrainCliffLevel"], x_hi + 500.0, r.oy + 100.0)
    chk("q1_cliff_clamped_high", got4 != 0xFFFFFFFF and got4 == M.get_terrain_cliff_level(x_hi + 500.0, r.oy + 100.0, v.mgr),
        "x=上界+500 → %d（被 M 夹回域内，不越界）" % sig(got4))
    LINES.append("  钳制 FUN_6f02f150（边距 M=[0x6fbb8238]=32.0f，真静态初始化体）: x=上界+100 → M=32 夹到上界−32: level %d；M=0 夹到上界: level %d；"
                 "x/y 小于原点 → 夹到原点: level %d/%d（均不越界）；四分之一格界 [mgr+0xbc/0xc0]=(W+1)·4/(H+1)·4"
                 % (sig(got), sig(got2), sig(low[0]), sig(low[1])))
    # 软浮点减非精确输入（x−minx 不可精确表示时）也逐位一致
    m.wf(0x6FBB8238, 32.0)
    v.mgr["margin"] = 32.0
    bad2 = []
    for x, y in ((r.ox + 0.1, r.oy + 0.7), (r.ox + 1e-4, r.oy + 12345.678), (r.ox + 0.3, r.oy + 3.3), (r.ox + 16777217.0, r.oy)):
        g = (read3(r, A["NativeGetTerrainCliffLevel"], x, y), read3(r, A["NativeGetTerrainType"], x, y))
        e = (M.get_terrain_cliff_level(x, y, v.mgr) & 0xFFFFFFFF, M.get_terrain_type(x, y, v.mgr))
        if g != e:
            bad2.append((x, y, g, e))
    chk("q1_read_inexact_softsub", not bad2, str(bad2[:2]))
    return r


def brush(r, x, y, ttype, variation, area, shape, rand=0, key=0):
    """跑 native SetTerrainType 并同步跑模型；返回 (引擎后记录, 模型后记录, 模型改写表, tileIdx, 桩日志)。"""
    r.log.clear()
    r.set_key(key)
    r.rand_default = rand
    before = engine_recs(r)
    r.call(A["NativeSetTerrainType"], args=(fp(r, x), fp(r, y), ttype & 0xFFFFFFFF, variation & 0xFFFFFFFF,
                                             area & 0xFFFFFFFF, shape & 0xFFFFFFFF))
    after = engine_recs(r)
    v = View(r)
    v.recs = [list(t) for t in before]
    changed, tidx = M.set_terrain_type(x, y, ttype, variation, area, shape, v.mgr, rand, ctrl_down=bool(key))
    return after, [tuple(t) for t in v.recs], changed, tidx, list(r.log)


def check_brush(tag, x, y, ttype, variation, area, shape, rand=0, key=0, load_flag=None):
    r = CUR["r"]
    m = r.m
    if load_flag is not None:
        m.w32(A["LoadFlag"], load_flag)
    after, model, changed, tidx, log = brush(r, x, y, ttype, variation, area, shape, rand, key)
    m.w32(A["LoadFlag"], 0)
    ok = after == model
    notifies = [a[1] for a in log if a[0] == 0x6F742890]
    w = [i for i in range(len(after)) if after[i] != model[i]]
    n_ok = len(notifies) == len(changed) and all(args[1] == 4 for a in log if a[0] == 0x6F742890 for args in [a[1]])
    flag938 = m.r32(r.terrain + 0x938)
    chk(tag, ok and n_ok, "recs_equal=%s notifies=%d changed=%d tidx=%s" % (ok, len(notifies), len(changed), tidx))
    detail = "changed=%d notify=%d flag938=%d tidx=%s" % (len(changed), len(notifies), flag938, tidx)
    return after, model, changed, log, detail


def q1_writes():
    r = CUR["r"]
    m = r.m
    base = dict(tile_fn=lambda c, rr: (c * 3 + rr) % 16, var_fn=lambda c, rr: (c + 7 * rr) % 32,
                level_fn=lambda c, rr: (c // 2 + rr) % 16)
    cx, cy = r.ox + 500.0, r.oy + 300.0            # 落在 col 3..4 / row 2..3 之间
    LINES.append("## Q1-b SetTerrainType 刷涂对拍（整表 16×12 角点记录逐 dword 相等 ∧ 通知桩调用数=模型改写数）")
    LINES.append("  刷涂中心 (%.1f,%.1f)，tile 表 4 项" % (cx, cy))
    cases = [
        ("q1_brush_shape0_a2", cx, cy, fourcc_jass("Ldro"), 5, 2, 0, 0, 0, "shape=0 area=2 → 距离判据（半径 area−1=1：3×3 去四角）"),
        ("q1_brush_shape1_a3", cx, cy, fourcc_jass("VGrp"), -1, 3, 1, 6, 0, "shape=1 area=3 → 无距离判据（5×5 全刷），variation=-1（脚本化 rand=6）"),
        ("q1_brush_unknown_cc", cx, cy, fourcc_jass("Zzzz"), 2, 1, 0, 0, 0, "未知 fourCC（不加表）→ 低 nibble=0xF"),
        ("q1_brush_noth_set", cx, cy, fourcc_jass("NOTH"), 0, 2, 0, 0, 0, "'NOTH' 修饰键未按 → 置旗位 0x40"),
        ("q1_brush_noth_clr", cx, cy, fourcc_jass("NOTH"), 0, 2, 0, 0, 1, "'NOTH' 修饰键按 → 清旗位 0x40"),
        ("q1_brush_oob_center", cx + 5000.0, cy, fourcc_jass("Ldro"), 1, 2, 0, 0, 0, "中心越界（格键 −1）→ 空刷"),
        ("q1_brush_area0", cx, cy, fourcc_jass("Ldro"), 1, 0, 0, 0, 0, "area=0 → 空刷"),
        ("q1_brush_area_neg", cx, cy, fourcc_jass("Ldro"), 1, -2, 0, 0, 0, "area=−2 → 空刷"),
        ("q1_brush_a1_shape0", cx, cy, fourcc_jass("Ldro"), 1, 1, 0, 0, 0, "area=1 shape=0 → 仅中心格"),
        ("q1_brush_a2_shape0", cx, cy, fourcc_jass("Ldro"), 1, 2, 0, 0, 0, "area=2 shape=0 → 半径 1 圆"),
        ("q1_brush_a4_shape0", cx, cy, fourcc_jass("Ldro"), 1, 4, 0, 0, 0, "area=4 shape=0 → 半径 3 圆（7×7 内圆）"),
        ("q1_brush_a2_shape7", cx, cy, fourcc_jass("Ldro"), 1, 2, 7, 0, 0, "area=2 shape=7 → 方形（非零即方）"),
        ("q1_brush_edge_lo", r.ox, r.oy, fourcc_jass("VGrp"), 3, 2, 1, 0, 0, "中心在原点角 → 下界钳 0"),
        ("q1_brush_edge_hi", r.ox + 128.0 * r.w, r.oy + 128.0 * r.h, fourcc_jass("VGrp"), 4, 3, 1, 0, 0, "中心在右上角 → 上界钳 W/H"),
        ("q1_brush_a5_shape0", cx + 64.0, cy + 64.0, fourcc_jass("NotH"), -1, 5, 0, 9, 0, "area=5 shape=0，variation=-1（rand=9）"),
        ("q1_brush_tile_zero", cx, cy, 0, 1, 2, 0, 0, 0, "terrainType=0 → 空刷"),
    ]
    for tag, x, y, tt, var, area, shape, rand, key, desc in cases:
        fill(r, **base)
        r.m.w32(r.terrain + 0x938, 0)
        after, model, changed, log, detail = check_brush(tag, x, y, tt, var, area, shape, rand, key)
        LINES.append("  %-22s %s → %s" % (tag, desc, detail))
    # 边界位 bit0 角点不动
    fill(r, flags_fn=lambda c, rr: 1 if (c + rr) % 3 == 0 else 0, **base)
    after, model, changed, log, detail = check_brush("q1_brush_boundary_bit0", cx, cy, fourcc_jass("Ldro"), 6, 2, 0, 0, 0)
    LINES.append("  %-22s %s → %s" % ("q1_brush_boundary_bit0", "角点旗 bit0=1 者不动", detail))
    # 等价记录不写不通知
    fill(r, **base)
    m.w32(r.terrain + 0x938, 0)
    rec = r.corner(4, 2)                      # 刷涂中心角点（col 4, row 2）
    m.w32(rec + 8, (m.r32(rec + 8) & 0xFFFFE0F0) | fourcc_index(r, "Ldro") | (9 << 8))
    after, model, changed, log, detail = check_brush("q1_brush_equal_skip", cx, cy, fourcc_jass("Ldro"), 9, 1, 0, 0, 0)
    LINES.append("  %-22s %s → %s（旗 bit2 已清且 tile/变体同 → 不写不通知）" % ("q1_brush_equal_skip", "同 tile 同变体", detail))
    chk("q1_brush_equal_skip_nonotify", len(changed) == 0 and not [a for a in log if a[0] == 0x6F742890]
        and m.r32(r.terrain + 0x938) == 0, "changed=%d notify=%d flag938=%d" % (
            len(changed), len([a for a in log if a[0] == 0x6F742890]), m.r32(r.terrain + 0x938)))
    m.w32(rec + 0xC, m.r32(rec + 0xC) | 0x04)
    after, model, changed, log, detail = check_brush("q1_brush_bit2_clears", cx, cy, fourcc_jass("Ldro"), 9, 1, 0, 0, 0)
    LINES.append("  %-22s %s → %s（旗 bit2 置位 → 写回并清 bit2，发通知）" % ("q1_brush_bit2_clears", "同 tile 同变体但 bit2=1", detail))
    # 字节 +0xb（cliff 变体/层）在写回时保留
    fill(r, **base)
    m.w32(r.corner(4, 2) + 8, (m.r32(r.corner(4, 2) + 8) & 0x00FFFFFF) | (0xA7 << 24))
    after, model, changed, log, detail = check_brush("q1_brush_keep_byteB", cx, cy, fourcc_jass("VGrp"), 2, 1, 0, 0, 0)
    b = after[(r.w + 1) * 2 + 4][2] >> 24
    chk("q1_brush_byteB_preserved", b == 0xA7, "byteB=0x%02x" % b)
    LINES.append("  %-22s %s → byte+0xb=0x%02x（写回保留）" % ("q1_brush_keep_byteB", "tile 写改", b))
    # 装载标志=1：刷后尾段三桩依序被调；=0：不调
    fill(r, **base)
    after, model, changed, log, detail = check_brush("q1_brush_loadflag1", cx, cy, fourcc_jass("Ldro"), 5, 2, 0, 0, 0, load_flag=1)
    tail = [a[0] for a in log if a[0] in (0x6F742250, 0x6F723780, 0x6F741C10)]
    dirty1 = m.r32(r.fake_block + 0x4C) & 0xFFFF
    chk("q1_brush_loadflag1_tail", tail == [0x6F723780, 0x6F741C10] and dirty1 == 0,
        "tail=%s block+0x4c=0x%04x" % ([hex(t) for t in tail], dirty1))
    fill(r, **base)
    after, model, changed, log, detail = check_brush("q1_brush_loadflag0", cx, cy, fourcc_jass("Ldro"), 5, 2, 0, 0, 0, load_flag=0)
    tail = [a[0] for a in log if a[0] in (0x6F742250, 0x6F723780, 0x6F741C10)]
    dirty0 = m.r32(r.fake_block + 0x4C) & 0xFFFF
    chk("q1_brush_loadflag0_notail", tail == [] and dirty0 == 0, "tail=%s block+0x4c=0x%04x" % (tail, dirty0))
    fill(r, **base)
    m.w32(r.fake_block + 0x4C, 0)
    after, model, changed, log, detail = check_brush("q1_brush_noth_loadflag1", cx, cy, fourcc_jass("NOTH"), 0, 2, 0, 0, 0, load_flag=1)
    tail = [a[0] for a in log if a[0] in (0x6F742250, 0x6F723780, 0x6F741C10)]
    dirtyN = m.r32(r.fake_block + 0x4C) & 0xFFFF
    chk("q1_brush_noth_loadflag1_tail", tail == [0x6F742250, 0x6F723780, 0x6F741C10] and dirtyN == 8,
        "tail=%s block+0x4c=0x%04x" % ([hex(t) for t in tail], dirtyN))
    m.w32(r.fake_block + 0x4C, 0)
    LINES.append("  [0x6fbed448]≠0（库内读法：装载标志，运行期 0）→ 刷后尾段：'NOTH' 刷 → 收集块 `word[块+0x4c] |= 8` → FUN_6f742250→FUN_6f723780→FUN_6f741c10；"
                 "普通刷 → 仅 FUN_6f723780→FUN_6f741c10；标志=0 → 尾段全不调（运行期路径）")
    # 变化权重表：同一 rand 对不同 tile 给同一结果（表不按 tile 分）
    fill(r, **base)
    a1, _, _, _, _ = check_brush("q1_var_table_a", cx, cy, fourcc_jass("Ldro"), -1, 1, 0, 3, 0)
    fill(r, **base)
    a2, _, _, _, _ = check_brush("q1_var_table_b", cx, cy, fourcc_jass("VGrp"), -1, 1, 0, 3, 0)
    z1 = a1[(r.w + 1) * 2 + 4][2] >> 8 & 0x1F
    z2 = a2[(r.w + 1) * 2 + 4][2] >> 8 & 0x1F
    chk("q1_var_table_tile_agnostic", z1 == z2 == M.weighted_pick(r.var_table, 3), "var(tile0)=%d var(tile2)=%d" % (z1, z2))
    outs = []
    for rv in (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 17, 26, 44):
        fill(r, **base)
        a, _, _, _, _ = check_brush("q1_var_rand_%d" % rv, cx, cy, fourcc_jass("VGrp"), -1, 1, 0, rv, 0)
        outs.append((rv, a[(r.w + 1) * 2 + 4][2] >> 8 & 0x1F))
    picks = [v for _, v in outs]
    chk("q1_var_weighted", picks == [M.weighted_pick(r.var_table, rv) for rv, _ in outs] and len(set(picks)) == 3,
        "picks=%s" % outs)
    # 计数门：≤0 → 恒 0；1..7 走标量求和段（cmp esi,8 / jb 只跳过 SIMD 段，不是返回）
    low = []
    full = list(r.var_table)
    for cnt, want in ((7, [0, 1, 2]), (3, [0, 1, 2]), (0, [0, 0, 0]), (0xFFFFFFFF, [0, 0, 0])):
        m.w32(r.terrain + 0xA4, cnt)
        r.var_table = full[:cnt] if cnt != 0xFFFFFFFF else []     # 模型侧只看计数门内的条目
        got = []
        for rv in (0, 5, 8):
            fill(r, **base)
            a, _, _, _, _ = check_brush("q1_var_cnt%d_%d" % (cnt, rv), cx, cy, fourcc_jass("VGrp"), -1, 1, 0, rv, 0)
            got.append(a[(r.w + 1) * 2 + 4][2] >> 8 & 0x1F)
        low.append((cnt, got))
    m.w32(r.terrain + 0xA4, r.VAR_COUNT)
    r.var_table = full
    chk("q1_var_count_gate", all(g == w for (_, g), w in zip(low, ([0, 1, 2], [0, 1, 2], [0, 0, 0], [0, 0, 0]))),
        "count→picks=%s" % low)
    LINES.append("  variation=-1 的默认变化：FUN_6f71c800→FUN_6f7011a0 读内联权重表 mgr+0xa0（+0xa4 计数、+0xa8 数据，条目 {value,weight} 步 8；"
                 "不带 tile 实参 → 不按 tile 分）；r=FUN_6f704ee0(1,Σweight)=1+rand() mod (Σweight−1)（MSVCR120!rand 直调），"
                 "取首个累计权重 ≥ r 的 value。合成表 " + str(r.var_table[:3]) + "（Σ=10）: " + ", ".join("rand %d→%d" % t for t in outs))
    LINES.append("  计数门：计数 ≤0 → 恒 0；计数 1..7 只截取前 count 项求权重（cmp esi,8 的 jb 跳过的是 SIMD 八路段）：" + "; ".join(
        "count=%d→%s" % (c, g) for c, g in low))
    LINES.append("  运行期该表的内容与填充方（地图装载）本窗未取 ⇒ 未决 U-3（见证据档）")


def fourcc_jass(cc):
    v = 0
    for ch in cc:
        v = (v << 8) | ord(ch)
    return v


def fourcc_index(r, cc):
    return [i for i, (c, _) in enumerate(r.tiles) if c == cc][0]


CUR = {}

# MARKER_Q1_END
# ----------------------------------------------------------------------
# Q2 运行期通行格网读写
# ----------------------------------------------------------------------
Q2_XS = ("-100.0", "-0.5", "0.0", "0.5", "31.9", "32.0", "100.0", "300.25", "hi-1.0", "hi", "hi+0.5", "5000.0")
Q2_YS = ("-100.0", "0.0", "31.9", "32.0", "77.7", "hi-1.0", "hi", "3000.0")
Q2_TS = (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 100, -1)


def q2_coord(r, tok, hi, origin):
    if tok == "hi":
        return hi
    if tok.startswith("hi-"):
        return hi - float(tok[3:])
    if tok.startswith("hi+"):
        return hi + float(tok[3:])
    return origin + float(tok)


def q2():
    r = CUR["r"]
    m = r.m
    v = View(r)
    for i in range(len(v.cells)):
        v.cells[i] = 0x00FFFFFF
        r.m.w32(r.pf_cells + 4 * i, 0x00FFFFFF)
    LINES.append("## Q2 通行格网：pathingtype→位掩码、SetTerrainPathable 位操作、IsTerrainPathable 极性")
    bad = []
    for t in list(range(0, 12)) + [255, 0x7FFFFFFF, 0x80000000, 0xFFFFFFFF]:
        got = r.call(0x6F1E3BE0, args=(t, 0)) & 0xFF
        exp = M.pathing_mask(t)
        if got != exp:
            bad.append((t, got, exp))
    chk("q2_mask_table", not bad, str(bad))
    LINES.append("  FUN_6f1e3be0(t,·) 跳转表：t=0→0xff；t=1..7→0x02/0x04/0x08/0x10/0x20/0x40/0x80（=1<<t）；t>7（无符号比较）→0")
    bad_set, bad_is, n_set, n_is = [], [], 0, 0
    x_hi, y_hi = r.ox + 128.0 * r.w, r.oy + 128.0 * r.h
    for dx in Q2_XS:
        for dy in Q2_YS:
            x = q2_coord(r, dx, x_hi, r.ox)
            y = q2_coord(r, dy, y_hi, r.oy)
            px, py = fp(r, x), fp(r, y)
            for t in Q2_TS:
                for flag in (0, 1):
                    r.call(A["NativeSetPathable"], args=(px, py, u32(t), flag))
                    M.set_terrain_pathable(x, y, t, flag, v.dom, v.pf)
                    n_set += 1
                got = r.call(A["NativeIsPathable"], args=(px, py, u32(t))) & 0xFFFFFFFF
                exp = 1 if M.is_terrain_pathable(x, y, t, v.dom, v.pf)[0] else 0
                n_is += 1
                if got != exp:
                    bad_is.append((dx, dy, t, got, exp))
                if [c & 0xFFFFFFFF for c in engine_cells(r)] != v.cells:
                    bad_set.append((dx, dy, t))
    chk("q2_set_grid_cells", not bad_set, "n=%d bad=%d %s" % (n_set, len(bad_set), bad_set[:3]))
    chk("q2_is_grid", not bad_is, "n=%d bad=%d %s" % (n_is, len(bad_is), bad_is[:3]))
    LINES.append("  SetTerrainPathable %d 次（每步后整格网 %d×%d 逐 dword 与模型比对，不符 %d）；IsTerrainPathable %d 次，不符 %d"
                 % (n_set, r.pw, r.ph, len(bad_set), n_is, len(bad_is)))
    for i in range(len(v.cells)):
        v.cells[i] = 0x00FFFFFF
        m.w32(r.pf_cells + 4 * i, 0x00FFFFFF)
    x0, y0 = r.ox + 10.0, r.oy + 10.0
    px, py = fp(r, x0), fp(r, y0)
    seq = []
    for t, flag in ((1, 0), (1, 1), (0, 0), (0, 1), (7, 0)):
        r.call(A["NativeSetPathable"], args=(px, py, u32(t), flag))
        M.set_terrain_pathable(x0, y0, t, flag, v.dom, v.pf)
        cell = m.r32(r.cell(0, 0))
        isv = r.call(A["NativeIsPathable"], args=(px, py, u32(t))) & 0xFFFFFFFF
        exp_cell = v.cells[0]
        exp_is = 1 if M.is_terrain_pathable(x0, y0, t, v.dom, v.pf)[0] else 0
        seq.append((t, flag, cell, isv))
        chk("q2_polarity_t%d_f%d" % (t, flag), cell == exp_cell and isv == exp_is,
            "cell=0x%08x/0x%08x is=%d/%d" % (cell, exp_cell, isv, exp_is))
    LINES.append("  极性（格 (0,0) 初值 0x00ffffff）：" + "；".join(
        "Set(t=%d,flag=%d)→cell 0x%08x，Is(t=%d)=%d" % (t, f, c, t, i) for t, f, c, i in seq))
    LINES.append("  ⇒ SetTerrainPathable 的 flag=false 置位（阻挡）、true 清位；IsTerrainPathable 在该类型阻挡位置位时返回 true（名称反义）")
    chk("q2_query_flag_restored", m.r32(r.pf + 0xD4) == 0, "pf+0xd4=0x%08x" % m.r32(r.pf + 0xD4))
    m.w32(r.pf + 0xD0, 0)
    far = fp(r, r.ox + 9000.0)
    got = r.call(A["NativeIsPathable"], args=(far, py, 1)) & 0xFFFFFFFF
    chk("q2_oob_true_and_flag", got == 1 and m.r32(r.pf + 0xD0) == 1, "is=%d pf+0xd0=%d" % (got, m.r32(r.pf + 0xD0)))
    LINES.append("  越界查询：IsTerrainPathable → true 且 [pf+0xd0]=1；查询期间 [pf+0xd4] 暂置 1、返回前恢复（=%d）" % m.r32(r.pf + 0xD4))
    obj = m.alloc(0x80)
    m.w32(obj + 0x18, r.h_next)
    r.add_handle(obj)
    m.w32(obj + 0x34, 0xFFFFFFFF)
    m.w32(obj + 0x37, 0x01010101)
    m.w32(obj + 0x38, 0)
    m.w32(obj + 0x40, 0)
    m.w32(r.pf_nodes + 0, 0x01FFFFFF, obj)
    m.w32(r.cell(2, 1), 0x00000000)
    xc, yc = r.ox + 80.0, r.oy + 48.0
    got = r.call(A["NativeIsPathable"], args=(fp(r, xc), fp(r, yc), 1)) & 0xFFFFFFFF
    chk("q2_chain_no_block", got == 0, "is=%d" % got)
    LINES.append("  对象链：格低 24 位→节点{旗 0x01ffffff, 对象(掩码 0xffffffff)}，Is → %d（不阻挡：查询掩码在 bits 24..31，"
                 "对象判定 `obj[0x34]&[pf+0xa4]` 后测低 24 位恒 0）" % got)


# MARKER_Q2_END
# ----------------------------------------------------------------------
# Q3 地形形变
# ----------------------------------------------------------------------
def x87_stub(r, target):
    """尾栈捕获：`call target; fstp dword [out]; ret` —— 把 x87 返回值落成 f32 位型（被测体自身字节不改）。"""
    m = r.m
    out = m.alloc(4)
    m.w32(out, 0xDEADBEEF)
    code = m.alloc(16)
    m.w(code, b"\xE8" + struct.pack("<i", target - (code + 5)) + b"\xD9\x1D" + struct.pack("<I", out) + b"\xC3")
    return code, out


EVAL_SETS = {
    "crater": (
        [(500.0, 300.0, 200.0, 96.0, 1.0, 1.0, 0.0), (300.0, 200.0, 128.0, -50.0, 0.6, 0.9, 1.0),
         (700.0, 500.0, 300.0, 40.0, 0.4, 0.4, 0.0), (200.0, 600.0, 64.0, 500.0, 0.0, 0.0, 2.0)],
        [0.0, 0.1, 0.25, 0.4, 0.4 + 2 ** -20, 0.6, 0.6 + 2 ** -20, 0.75, 0.9, 0.9 + 2 ** -20, 0.999, 1.0, 1.5],
        [0.0], "EvalCrater", "eval_crater"),
    "ripple": (
        [(500.0, 300.0, 400.0, 60.0, 2.0, 3.0, 0.25, 1), (300.0, 200.0, 256.0, -30.0, 1.5, 4.0, 0.5, 0),
         (700.0, 500.0, 512.0, 25.0, 0.5, 8.0, 0.0, 1), (200.0, 600.0, 64.0, 80.0, 7.0, 0.25, 1.0, 0)],
        [0.0, 0.05, 0.2, 0.333, 0.5, 0.77, 1.0], [0.0, 0.25, 0.5, 0.75, 1.0, 1.3], "EvalRipple", "eval_ripple"),
    "wave": (
        [(200.0, 300.0, 700.0, 480.0, 150.0, 60.0, 400), (700.0, 480.0, 200.0, 300.0, 150.0, 60.0, 400),
         (450.0, 200.0, 450.0, 700.0, 128.0, 96.0, 0), (300.0, 300.0, 700.0, 300.0, 128.0, 128.0, 250),
         (200.0, 200.0, 900.0, 900.0, 200.0, 30.0, 100)],
        [0.0, 0.1, 0.3, 0.5, 0.7, 0.9, 0.99, 1.0], [0.0], "EvalWave", "eval_wave"),
}


def wave_keys(args):
    keys, desc, rect, flag = M.make_keys("wave", args)
    keys = [args[0], args[1]] + keys[2:]
    return keys, desc, rect, flag


def q3_evals(r):
    import random
    m = r.m
    ctx = m.alloc(0x40)
    rnd = random.Random(0x314)
    LINES.append("## Q3-a 四高度函数直接对拍（ctx={px,py,基面,t,loops,s,keys}；逐点 f32 位型相等）")
    totals = {}
    for kind, (ksets, tvals, svals, fn_key, model_fn) in EVAL_SETS.items():
        code, out = x87_stub(r, A[fn_key])
        n, bad = 0, []
        for ki, base in enumerate(ksets):
            for si, s in enumerate(svals):
                keys = list(base)
                if kind == "ripple":
                    keys[4] = M.f32(base[4] * M.F32_PI)
                    keys[5] = M.f32(base[5] * M.F32_PI)
                    keys[7] = float(base[7])
                if kind == "wave":
                    sx, sy, ex, ey, rad, dep, trail = base
                    dirx, diry = M.f32(ex - sx), M.f32(ey - sy)
                    dist = M.sqrtf(M.f32(M.fsq(dirx) + M.fsq(diry)))
                    keys = wave_keys((sx, sy, dirx, diry, dist, 60.0, rad, dep, trail, 3))[0]
                keys = [M.f32(kv) for kv in keys]      # 引擎读到的键是 f32 位型；模型吃同一组
                kp = m.alloc(4 * len(keys))
                for j, kv in enumerate(keys):
                    m.wf(kp + 4 * j, kv)
                m.w32(ctx + 0x18, 0)
                m.w32(ctx + 0x1C, kp)
                m.w32(ctx + 0x10, 2 if si % 2 else 0)
                for t in tvals:
                    for _ in range(26):
                        if kind == "wave":
                            sx, sy, ex, ey, rad = keys[0], keys[1], keys[2], keys[3], keys[4]
                            lo_x, hi_x, lo_y, hi_y = min(sx, ex), max(sx, ex), min(sy, ey), max(sy, ey)
                            px = rnd.uniform(lo_x - rad, hi_x + rad)
                            py = rnd.uniform(lo_y - rad, hi_y + rad)
                            k_use = keys
                        else:
                            px = keys[0] + rnd.uniform(-1.2, 1.2) * keys[2]
                            py = keys[1] + rnd.uniform(-1.2, 1.2) * keys[2]
                            k_use = keys
                            if kind == "ripple":
                                k_use = keys
                        px, py = M.f32(px), M.f32(py)          # 引擎读到的是 f32 位型；模型吃同一位型
                        m.wf(ctx, px, py, -2016.0)
                        t32, s32 = M.f32(t), M.f32(s)
                        m.wf(ctx + 0xC, t32)
                        m.wf(ctx + 0x14, s32)
                        raw = rnd.randint(0, 0x7FFFFFFF)
                        if kind == "random":
                            r.script[0x6F199400] = [raw]
                        m.call(code, ecx=ctx)
                        got = m.r32(out)
                        if kind == "crater":
                            exp = M.eval_crater(px, py, t32, k_use, s32)
                        elif kind == "ripple":
                            exp = M.eval_ripple(px, py, t32, k_use, s32)
                        else:
                            exp = M.eval_wave(px, py, t32, k_use, s32)
                        n += 1
                        if got != f2u(exp):
                            bad.append((ki, si, t, px, py, hex(got), hex(f2u(exp))))
        totals[kind] = (n, len(bad))
        chk("q3_eval_%s" % kind, not bad, "n=%d bad=%d %s" % (n, len(bad), bad[:2]))
    # random：raw 脚本化
    code, out = x87_stub(r, A["EvalRandom"])
    n, bad = 0, []
    for base in [(500.0, 300.0, 200.0, -20.0, 40.0), (300.0, 200.0, 128.0, 5.0, 5.0), (700.0, 500.0, 300.0, -90.0, -10.0)]:
        for t in [0.0, 0.3, 0.5, 0.9, 0.9 + 2 ** -20, 0.95, 1.0]:
            for raw in (0, 1, 0x123456, 0x3FFFFF, 0x400000, 0x7FFFFF, 0x40000001, 0x7FFFFFFF, 0x2345678):
                for _ in range(6):
                    px = M.f32(base[0] + rnd.uniform(-1.2, 1.2) * base[2])
                    py = M.f32(base[1] + rnd.uniform(-1.2, 1.2) * base[2])
                    m.wf(ctx, px, py, -2016.0)
                    m.wf(ctx + 0xC, M.f32(t))
                    m.wf(ctx + 0x14, 0.0)
                    m.w32(ctx + 0x1C, 0)
                    kp = m.alloc(16)
                    m.wf(kp, *base)
                    m.w32(ctx + 0x1C, kp)
                    r.script[0x6F199400] = [raw]
                    m.call(code, ecx=ctx)
                    got = m.r32(out)
                    exp = M.eval_random(px, py, M.f32(t), list(base), 0.0, raw)
                    n += 1
                    if got != f2u(exp):
                        bad.append((t, raw, px, py, hex(got), hex(f2u(exp))))
    totals["random"] = (n, len(bad))
    chk("q3_eval_random", not bad, "n=%d bad=%d %s" % (n, len(bad), bad[:2]))
    for k, (n, b) in totals.items():
        LINES.append("  %-7s 对拍 %5d 点，不符 %d" % (k, n, b))
    LINES.append("  高度函数输入随机源=固定种子 0x314 的均匀采样；random 的 RNG 原始值脚本化（E-0269 在库）")


# ----------------------------------------------------------------------
# Q3-b 建条目 / 逐帧推进 / Stop / StopAll / 永久烘焙 全链对拍
# ----------------------------------------------------------------------
EVAL_FN = {"crat": 0x6F7707D0, "rand": 0x6F770C20, "ripp": 0x6F770DD0, "mvwv": 0x6F770920}
NATIVE_OF = {"crater": "NativeDeformCrater", "random": "NativeDeformRandom",
             "ripple": "NativeDeformRipple", "wave": "NativeDeformWave"}
REAL_POS = {"crater": (0, 1, 2, 3), "random": (0, 1, 2, 3, 4), "ripple": (0, 1, 2, 3, 6, 7, 8),
            "wave": (0, 1, 2, 3, 4, 5, 6, 7)}       # 实参里 real 的位序；其余 integer/boolean 按值
E_KEYS = ("handle", "active", "permanent", "negTotal", "rowA", "colA", "rowB", "colB", "flag", "cx", "cy", "half",
          "maxLoops", "loops", "total", "start", "interval", "lastUpdate", "keys_n", "keys", "stopping", "fadeDur",
          "fadeStart", "count", "grid")
TAG_OF = {"crater": "crat", "random": "rand", "ripple": "ripp", "wave": "mvwv"}


def entry_bits(e):
    return {"handle": e.handle, "active": e.active, "permanent": e.permanent, "negTotal": e.negTotal,
            "rowA": e.rowA, "colA": e.colA, "rowB": e.rowB, "colB": e.colB, "flag": e.flag,
            "cx": f2u(e.cx), "cy": f2u(e.cy), "half": f2u(e.half),
            "maxLoops": u32(e.maxLoops), "loops": u32(e.loops), "total": u32(e.total), "start": u32(e.start),
            "interval": u32(e.interval), "lastUpdate": u32(e.lastUpdate), "keys_n": len(e.keys),
            "keys": [f2u(k) for k in e.keys], "stopping": e.stopping, "fadeDur": u32(e.fadeDur),
            "fadeStart": u32(e.fadeStart), "count": len(e.grid), "grid": [f2u(g) for g in e.grid]}


def engine_entries(r):
    out = []
    for i in range(r.deform_count()):
        d = r.read_entry(i)
        e = {k: d[k] for k in ("handle", "active", "permanent", "negTotal", "rowA", "colA", "rowB", "colB", "flag",
                               "maxLoops", "loops", "total", "start", "interval", "lastUpdate", "keys_n",
                               "stopping", "fadeDur", "fadeStart", "count")}
        e["cx"], e["cy"], e["half"] = f2u(d["cx"]), f2u(d["cy"]), f2u(d["half"])
        e["keys"] = [f2u(k) for k in d["keys"]]
        e["grid"] = [f2u(g) for g in d["grid"]]
        e["eval"], e["cap"] = d["eval"], d["cap"]
        out.append(e)
    return out


def q3_state(r):
    """重建形变管理器（[terrain+0x790] 置空后走真构造 FUN_6f725ca0）＋模型侧状态。"""
    m = r.m
    m.w32(r.terrain + 0x790, 0)
    r.call(A["DeformRegister"])
    r.rand_default = 0
    r.log.clear()
    r.script[0x6F199400] = []
    dm = m.r32(r.terrain + 0x790)
    st = {"entries": [], "recs": [list(t) for t in engine_recs(r)], "now": m.r32(dm + 0x10), "next_handle": 0}
    return dm, st


def q3_create(r, st, kind, args):
    """跑建条目 native 并同步跑模型；args 按 common.j 位序（float=real，int=integer/boolean）。返回 (引擎句柄, 模型条目)。"""
    m = r.m
    r.log.clear()
    stack = [fp(r, M.f32(v)) if i in REAL_POS[kind] else int(v) & 0xFFFFFFFF for i, v in enumerate(args)]
    h = r.call(A[NATIVE_OF[kind]], args=tuple(stack)) & 0xFFFFFFFF
    keys, desc, rect, flag = M.make_keys(kind, args)
    e = M.Entry(st["next_handle"], [M.f32(k) for k in keys], desc, rect, flag, st["now"],
                M.entry_bounds(rect, r.ox, r.oy, r.w, r.h))
    M.deform_place(st["entries"], e)
    st["next_handle"] = i32(st["next_handle"] + 1)
    return h, e


def q3_step(r, st, dt, raws=()):
    """跑一帧 FUN_6f73fa20(dm, dt) 并同步跑模型；RNG 原始值脚本化（random 求值体每角点取一次）。"""
    m = r.m
    dm = m.r32(r.terrain + 0x790)
    r.log.clear()
    r.script[0x6F199400] = list(raws)
    raw_seq = list(raws)
    r.call(A["DeformUpdate"], args=(f2u(M.f32(dt)),), ecx=dm)
    now = [st["now"]]
    ev = M.deform_step(st["entries"], st["recs"], r.w, M.f32(dt), raw_seq, now)
    st["now"] = now[0]
    return ev, len(raw_seq)


def q3_stop(r, st, handle, duration):
    r.log.clear()
    r.call(A["NativeDeformStop"], args=(handle & 0xFFFFFFFF, duration & 0xFFFFFFFF))
    return M.deform_stop(st["entries"], handle, duration, st["now"])


def q3_check(r, st, tag, raws_left=0, ev=()):
    """整条目字段（含网格 f32 位型）＋管理器时钟/活数/句柄计数＋角点表 ＋ 替身调用数 对拍。"""
    m = r.m
    dm = m.r32(r.terrain + 0x790)
    eng, mod = engine_entries(r), st["entries"]
    bad = []
    if len(eng) != len(mod):
        bad.append("count eng=%d mod=%d" % (len(eng), len(mod)))
    mb = [entry_bits(b) for b in mod]
    for i, (a, b) in enumerate(zip(eng, mb)):
        if a["eval"] != EVAL_FN[mod[i].tag]:
            bad.append("#%d evalfn 0x%08x" % (i, a["eval"]))
        d = [k for k in E_KEYS if a[k] != b[k]]
        if d:
            fmt = lambda v: "list" if isinstance(v, list) else ("0x%08x" % (v & 0xFFFFFFFF))  # noqa: E731
            bad.append("#%d(h%d) %s eng=%s mod=%s" % (i, a["handle"], d[:4], [fmt(a[k]) for k in d[:2]],
                                                     [fmt(b[k]) for k in d[:2]]))
    if m.r32(dm + 0x10) != u32(st["now"]):
        bad.append("time eng=%d mod=%d" % (m.r32(dm + 0x10), u32(st["now"])))
    n_active = sum(1 for e in mod if e.active)
    if m.r32(dm + 0x1C) != n_active:
        bad.append("active eng=%d mod=%d" % (m.r32(dm + 0x1C), n_active))
    if m.r32(dm + 0x14) != u32(st["next_handle"]):
        bad.append("hctr eng=%d mod=%d" % (m.r32(dm + 0x14), u32(st["next_handle"])))
    if [list(t) for t in engine_recs(r)] != [list(x) for x in st["recs"]]:
        nb = sum(1 for a, b in zip(engine_recs(r), st["recs"]) if list(a) != list(b))
        bad.append("recs differ %d" % nb)
    if len(r.script[0x6F199400]) != raws_left:
        bad.append("rand leftover eng=%d mod=%d" % (len(r.script[0x6F199400]), raws_left))
    r.script[0x6F199400] = []                       # 余量只在紧随一帧之后核；此后脚本清空
    n_eval = sum(1 for _, k in ev if k in ("eval", "deactivated"))
    n_end = sum(1 for _, k in ev if k == "end")
    n_bake = sum(len(e.grid) for e, k in ev if k == "bake")
    got_rect = sum(1 for a in r.log if a[0] == 0x6F740E00)
    got_corner = sum(1 for a in r.log if a[0] == 0x6F742890)
    if got_rect != n_eval + n_end or got_corner != n_bake:
        bad.append("notify rect eng=%d mod=%d corner eng=%d mod=%d" % (got_rect, n_eval + n_end, got_corner, n_bake))
    chk(tag, not bad, " ".join(bad[:6]))
    r.log.clear()                                   # 通知数同样只在动作之后紧邻的那次核对
    return not bad


def q3_flows(r):
    m = r.m
    for rr in range(r.h + 1):
        for c in range(r.w + 1):
            r.set_corner(c, rr, tile=(c * 3 + rr) % 16, var=(c + 7 * rr) % 32, level=(c // 2 + rr) % 16,
                         r=(c * 7 + rr * 13) % 512)
    LINES.append("## Q3-b 形变条目全链对拍：建条目 → 逐帧 FUN_6f73fa20 → Stop/StopAll → 永久烘焙（条目 25 字段＋网格 f32 位型＋角点表逐 dword＋替身调用数）")
    dm, st = q3_state(r)
    types = [(m.r32(m.r32(dm + 0x28) + 8 * i), m.r32(m.r32(dm + 0x28) + 8 * i + 4)) for i in range(m.r32(dm + 0x24))]
    want = [(0x63726174, 0x6F7707D0), (0x72697070, 0x6F770DD0), (0x6D767776, 0x6F770920), (0x72616E64, 0x6F770C20)]
    init = dict(cap=m.r32(dm), count=r.deform_count(), time=m.r32(dm + 0x10), hctr=m.r32(dm + 0x14),
                terrain=m.r32(dm + 0x18), ntypes=m.r32(dm + 0x24), active=m.r32(dm + 0x1C), gran=m.r32(dm + 0xC))
    chk("q3_mgr_init", types == want and init["count"] == 0 and init["time"] == 0 and init["hctr"] == 0
        and init["terrain"] == r.terrain and init["active"] == 0,
        "types=%s %s" % ([hex(t[1]) for t in types], init))
    LINES.append("  管理器初态（FUN_6f725ca0 真构造）: cap=%d count=%d time=%d 句柄计数=%d 类型表=%d 项 {crat,ripp,mvwv,rand}→{0x6f7707d0,0x6f770dd0,0x6f770920,0x6f770c20}"
                 % (init["cap"], init["count"], init["time"], init["hctr"], init["ntypes"]))
    # —— 建条目：四类常规参数 + 边界参数 ——
    specs = [
        ("crater", (-500.0, -300.0, 200.0, 96.0, 1500, 1)),
        ("crater", (-900.0, -700.0, 64.0, -50.0, 900, 0)),
        ("random", (-200.0, -100.0, 150.0, -20.0, 40.0, 1200, 0)),
        ("ripple", (100.0, 50.0, 300.0, 60.0, 2000, 3, 2.0, 3.0, 0.25, 1)),
        ("wave", (-800.0, 400.0, 1.0, 0.5, 900.0, 150.0, 128.0, 96.0, 400, 2)),
        ("crater", (0.0, 0.0, 100.0, 10.0, 0, 1)),               # duration=0：相位恒 1、loops 不增 → 不到期
        ("crater", (5000.0, 5000.0, 300.0, 10.0, 500, 1)),       # 整圆在地图右上外：bounds 钳到 [W]/[H]
        ("crater", (-5000.0, -5000.0, 300.0, 10.0, 500, 0)),     # 整圆在原点左下外：bounds 钳到 0
        ("random", (-500.0, -300.0, 100.0, 5.0, -5.0, 800, 250)),   # updateInterval=250：间隔门
        ("ripple", (-500.0, -300.0, 256.0, -30.0, 600, 0, 0.0, 0.0, 0.0, 0)),   # count=0 → maxLoops=1
        ("wave", (-800.0, 400.0, 0.0, 0.0, 900.0, 150.0, 128.0, 96.0, 400, 2)),  # 零方向向量
        ("wave", (-800.0, 400.0, 1.0, 0.0, 900.0, 0.0, 128.0, 96.0, 0, 1)),     # speed=0
        ("wave", (-800.0, 400.0, -1.0, -1.0, 400.0, 200.0, 128.0, 96.0, 250, 3)),  # 反向波
    ]
    handles = []
    for i, (kind, args) in enumerate(specs):
        h, e = q3_create(r, st, kind, args)
        handles.append(h)
        q3_check(r, st, "q3_create_%02d_%s" % (i, kind), 0, ())
        if h != u32(e.handle):
            chk("q3_create_%02d_handle" % i, False, "eng=%d mod=%d" % (h, u32(e.handle)))
    LINES.append("  建条目 %d 条（crater×5 / random×2 / ripple×2 / wave×4，含地图外、零方向、speed=0、count=0）：句柄 0..%d 连续，条目 25 字段与网格初值全等"
                 % (len(specs), len(specs) - 1))
    caps = sorted({(e["count"], e["cap"]) for e in engine_entries(r)})
    LINES.append("  网格数组容量 (count,cap) 观测: %s" % caps)

    # —— 逐帧推进：13 条同时演化（回卷计次 / 间隔门 / 到期失活 / 永久烘焙 / 永不到期） ——
    import random
    rnd = random.Random(0xE0314)
    n_cmp, first = 0, {}
    for k in range(26):
        dt = (0.016, 0.05, 0.1, 0.25, 0.3, 0.5, 0.75, 1.0)[k % 8]
        raws = [rnd.randint(0, 0x7FFFFFFF) for _ in range(8192)]
        ev, left = q3_step(r, st, M.f32(dt), raws)
        n_cmp += 1
        if not q3_check(r, st, "q3_frame_%02d" % k, left, ev):
            break
        for e, kind in ev:
            first.setdefault("%s:h%d" % (kind, e.handle), u32(st["now"]))
    ends = {e.handle: u32(st["now"]) for e in st["entries"] if not e.active}
    LINES.append("  逐帧 %d 帧对拍（dt∈{16,50,100,250,300,500,750,1000}ms，终帧 t=%dms）：每帧 13 条目字段＋网格＋角点表＋通知数全等" % (n_cmp, u32(st["now"])))
    LINES.append("  到期/烘焙时刻(ms): " + ", ".join("%s@%d" % kv for kv in sorted(first.items(), key=lambda kv: (kv[1], kv[0]))))
    chk("q3_frames_all", n_cmp == 26 and first.get("bake:h0", 0) > 0 and first.get("end:h0") == first.get("bake:h0"),
        "frames=%d bake0=%s end0=%s" % (n_cmp, first.get("bake:h0"), first.get("end:h0")))
    still = sorted(e.handle for e in st["entries"] if e.active)
    chk("q3_never_end_set", still == [4, 5, 10, 11], "still active handles=%s" % still)
    LINES.append("  终帧 t=%dms 仍活动: 句柄 %s（wave 未走完；duration=0；零方向与 speed=0 的总时长为负）" % (u32(st["now"]), still))
    return st, handles, dm


def q3_stop_flows(r):
    """Stop / StopAll / 淡出中到期烘焙 / 叠加形变 / 负时长 / 负间隔 / 槽位复用。"""
    import random
    rnd = random.Random(0xE0315)

    def frames(st, dts, tag):
        bad = 0
        for k, dt in enumerate(dts):
            raws = [rnd.randint(0, 0x7FFFFFFF) for _ in range(8192)]
            ev, left = q3_step(r, st, M.f32(dt), raws)
            if not q3_check(r, st, "%s_f%02d" % (tag, k), left, ev):
                bad += 1
        return bad

    # A. Stop 淡出：未知句柄无操作；duration=0 下帧即失活（网格不重算）；淡出期间再 Stop 重起淡出
    dm, st = q3_state(r)
    hA, _ = q3_create(r, st, "crater", (-500.0, -300.0, 300.0, 80.0, 2000, 1))
    hB, _ = q3_create(r, st, "ripple", (100.0, 50.0, 400.0, 60.0, 4000, 5, 2.0, 3.0, 0.25, 1))
    hC, _ = q3_create(r, st, "random", (-200.0, -100.0, 200.0, -20.0, 40.0, 3000, 0))
    q3_check(r, st, "q3s_create", 0, ())
    frames(st, [0.1, 0.1, 0.1], "q3s_warm")
    gridB = [list(e["grid"]) for e in engine_entries(r)]
    hit = q3_stop(r, st, 999, 250)
    chk("q3s_stop_unknown", hit is False and q3_check(r, st, "q3s_stop_unknown_state", 0, ()), "hit=%s" % hit)
    q3_stop(r, st, hA, 250)
    q3_stop(r, st, hB, 0)
    eA, eB = engine_entries(r)[0], engine_entries(r)[1]
    chk("q3s_stop_fields", eA["stopping"] == 1 and eA["fadeDur"] == 250 and eA["fadeStart"] == 300
        and eB["stopping"] == 1 and eB["fadeDur"] == 0 and eB["fadeStart"] == 300 and q3_check(r, st, "q3s_stop_state", 0, ()),
        "A=%s B=%s" % ((eA["stopping"], eA["fadeDur"], eA["fadeStart"]), (eB["stopping"], eB["fadeDur"], eB["fadeStart"])))
    frames(st, [0.1], "q3s_fade1")
    eB2 = engine_entries(r)[1]
    chk("q3s_stop0_deactivates", eB2["active"] == 0 and eB2["grid"] == gridB[1],
        "B active=%d grid_same=%s" % (eB2["active"], eB2["grid"] == gridB[1]))
    fA = [M.bits_to_f(g) for g in engine_entries(r)[0]["grid"]]
    chk("q3s_fade_scale", q3_check(r, st, "q3s_fade_scale_state", 0, ()) and any(x != 0.0 for x in fA),
        "非零网格值 %d/%d" % (sum(1 for x in fA if x != 0.0), len(fA)))
    frames(st, [0.1, 0.1], "q3s_fade2")
    eA3 = engine_entries(r)[0]
    chk("q3s_fade_done", eA3["active"] == 0 and eA3["stopping"] == 1, "A active=%d" % eA3["active"])
    hit = q3_stop(r, st, hA, 100)
    chk("q3s_stop_inactive_noop", hit is False and q3_check(r, st, "q3s_stop_inactive_state", 0, ()), "hit=%s" % hit)
    q3_stop(r, st, hC, 500)
    frames(st, [0.05], "q3s_c1")
    q3_stop(r, st, hC, 1000)
    eC = engine_entries(r)[2]
    chk("q3s_stop_restart", eC["fadeDur"] == 1000 and eC["fadeStart"] == 650 and q3_check(r, st, "q3s_restart_state", 0, ()),
        "C=(%d,%d)" % (eC["fadeDur"], eC["fadeStart"]))
    frames(st, [0.1, 0.3, 0.4, 0.2], "q3s_c2")
    chk("q3s_c_done", engine_entries(r)[2]["active"] == 0, "")
    hD, _ = q3_create(r, st, "crater", (200.0, 200.0, 100.0, 40.0, 1000, 0))
    ents = engine_entries(r)
    chk("q3s_slot_reuse", hD == 3 and [e["handle"] for e in ents] == [3, 1, 2] and ents[0]["active"] == 1 and ents[0]["loops"] == 0
        and q3_check(r, st, "q3s_reuse_state", 0, ()),
        "hD=%d handles=%s" % (hD, [e["handle"] for e in ents]))
    LINES.append("  Stop：未知/已失活句柄无操作；duration=0 → 下一帧直接失活且网格不重算；duration>0 → 逐帧按 1−(t−fadeStart)/fadeDur 缩放，到 1 失活；淡出中再 Stop = 重起；失活槽位被新条目复用（句柄计数不回退）")

    # B. StopAll：全部立即失活（不淡出、不烘焙）
    dm, st = q3_state(r)
    for kind, args in (("crater", (-500.0, -300.0, 300.0, 80.0, 700, 1)), ("crater", (300.0, 300.0, 200.0, 60.0, 2000, 0)),
                       ("ripple", (100.0, 50.0, 400.0, 60.0, 4000, 5, 2.0, 3.0, 0.25, 1)),
                       ("wave", (-800.0, 400.0, 1.0, 0.5, 900.0, 150.0, 128.0, 96.0, 400, 2))):
        q3_create(r, st, kind, args)
    frames(st, [0.25, 0.25], "q3sa_warm")
    q3_stop(r, st, 0, 300)
    frames(st, [0.1], "q3sa_stopping")
    recs_before = engine_recs(r)
    grids_before = [list(e["grid"]) for e in engine_entries(r)]
    r.log.clear()
    r.call(A["NativeDeformStopAll"])
    M.deform_stop_all(st["entries"])
    ents = engine_entries(r)
    chk("q3sa_all_inactive", all(e["active"] == 0 for e in ents) and len(ents) == 4 and engine_recs(r) == recs_before
        and [e["grid"] for e in ents] == grids_before,
        "active=%s count=%d recs_same=%s" % ([e["active"] for e in ents], len(ents), engine_recs(r) == recs_before))
    n_rect = sum(1 for a in r.log if a[0] == 0x6F740E00)
    chk("q3sa_notify", n_rect == 4 and all(a[0] == 0x6F740E00 for a in r.log), "log=%s" % sorted({hex(a[0]) for a in r.log}))
    r.log.clear()
    chk("q3sa_state_quiet", q3_check(r, st, "q3sa_state_quiet", 0, ()), "")
    frames(st, [0.5], "q3sa_after")
    hE, _ = q3_create(r, st, "crater", (0.0, 0.0, 100.0, 40.0, 1000, 0))
    ents = engine_entries(r)
    chk("q3sa_reuse", hE == 4 and [e["handle"] for e in ents] == [4, 1, 2, 3] and q3_check(r, st, "q3sa_reuse_state", 0, ()),
        "hE=%d handles=%s" % (hE, [e["handle"] for e in ents]))
    LINES.append("  StopAll（FUN_6f71d390）：对每个活条目直接调失活体 FUN_6f71d360 —— 立即失活，不淡出、永久形变也不烘焙；每条发一次矩形通知 FUN_6f740e00")

    # C. 永久形变在淡出途中到期 → 按淡出后的网格烘焙；叠加形变各烘各的网格
    dm, st = q3_state(r)
    h0, _ = q3_create(r, st, "crater", (-500.0, -300.0, 300.0, 80.0, 800, 1))
    recs0 = engine_recs(r)
    frames(st, [0.3], "q3b_warm")
    chk("q3b_no_bake_before_end", engine_recs(r) == recs0, "")
    q3_stop(r, st, h0, 2000)
    frames(st, [0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1], "q3b_fade")
    e0 = engine_entries(r)[0]
    n_changed = sum(1 for a, b in zip(engine_recs(r), recs0) if list(a) != list(b))
    chk("q3b_fade_bake", e0["active"] == 0 and e0["stopping"] == 1 and u32(st["now"]) == 1200 and n_changed > 0
        and q3_check(r, st, "q3b_fade_state", 0, ()),
        "active=%d stopping=%d t=%d recs_changed=%d" % (e0["active"], e0["stopping"], u32(st["now"]), n_changed))
    dm, st = q3_state(r)
    q3_create(r, st, "crater", (-500.0, -300.0, 300.0, 80.0, 1000, 1))
    q3_create(r, st, "crater", (-350.0, -250.0, 200.0, -40.0, 1300, 1))
    q3_create(r, st, "crater", (-450.0, -280.0, 250.0, 60.0, 1600, 0))
    q3_create(r, st, "crater", (-500.0, -300.0, 200.0, 20.0, -600, 1))       # 负时长：回卷计次但不到期
    q3_create(r, st, "random", (200.0, 200.0, 150.0, -20.0, 40.0, 1500, -250))   # 负间隔：首帧后恒被间隔门跳过
    frames(st, [0.2, 0.25, 0.3, 0.25, 0.3, 0.25, 0.3, 0.25], "q3b_overlap")
    ents = engine_entries(r)
    chk("q3b_overlap_end", [e["active"] for e in ents] == [0, 0, 0, 1, 1] and ents[3]["negTotal"] == 1 and ents[3]["loops"] >= 3
        and ents[4]["lastUpdate"] == 200 and ents[4]["loops"] == 0,
        "active=%s neg=%d loops=%d rand_last=%d" % ([e["active"] for e in ents], ents[3]["negTotal"], ents[3]["loops"],
                                                     ents[4]["lastUpdate"]))
    LINES.append("  永久形变在淡出途中到期：仍按当帧（相位 1.0、乘淡出系数）网格烘焙后失活；叠加的多条形变各按自身网格烘焙（采样 FUN_6f725d00 只读本条目）；负时长回卷计次但不到期；负间隔经无符号比较恒被间隔门跳过")


# ----------------------------------------------------------------------
# Q4 Widget 生命与坐标
# ----------------------------------------------------------------------
EV_OF = {0x6F108E10: "scale", 0x6F108E40: "reset", 0x6F10E820: "diff", 0x6F6337A0: "event", 0x6F6A3BB0: "death",
          0x6F63A1F0: "death"}
KIND_OF = {"unit": "CUnit", "dstr": "CDestructable", "item": "CItem", "base": "CWidget"}


def q4_make(r, kind, **kw):
    """合成对象（真虚表）＋模型；返回 (句柄, 模型, 对象, 位置代理, 生命 stat)。"""
    pos = kw.get("pos", (0.0, 0.0))
    w = M.Widget(kind, life=kw.get("life", 100.0), lo=kw.get("lo", 0.0), hi=kw.get("hi", 1000.0), bonus=kw.get("bonus", 0.0),
                 pos=pos, vel=kw.get("vel", (0.0, 0.0)))
    obj, h = r.make_widget(KIND_OF[kind], life=w.life, lo=w.lo, hi=w.hi, pos=pos)
    stat, agent = r.widgets[-1][2:4] if r.widgets and r.widgets[-1][0] == obj else (None, None)
    m = r.m
    if stat:
        m.wf(stat + 0x7C, w.stat["bonus"])
        m.w32(stat + 0x70, 0, 0)                      # 修正链锚 {+0x70,+0x74}
    if agent:
        m.wf(agent + 0x80, w.agent["vx"], w.agent["vy"])
    return h, w, obj, agent, stat


def q4_state(r, kind, stat, obj):
    """引擎侧生命相关字段位型。"""
    m = r.m
    if kind == "unit":
        return m.r32(stat + 0x70, 6)
    if kind == "dstr":
        return m.r32(obj + 0x60, 4)
    if kind == "item":
        return m.r32(obj + 0x54, 4)
    return []


def q4_model_state(kind, w):
    if kind == "unit":
        return [0, 0, f2u(w.stat["base"]), f2u(w.stat["bonus"]), f2u(w.stat["lo"]), f2u(w.stat["hi"])]
    if kind in ("dstr", "item"):
        return [0x6F995708, f2u(w.life), f2u(w.lo), f2u(w.hi)]
    return []


def q4_get(r, native, h):
    r.log.clear()
    return r.call(A[native], args=(h & 0xFFFFFFFF,)) & 0xFFFFFFFF


def q4_widget():
    r = Rig(w=15, h=11)
    m = r.m
    bad = {"life": 0, "pos": 0, "set": 0}
    n = {"life": 0, "pos": 0, "set": 0}
    fails = []

    def cmp_life(tag, h, w):
        got, exp = q4_get(r, "NativeGetWidgetLife", h), f2u(w.get_life())
        n["life"] += 1
        if got != exp:
            bad["life"] += 1
            fails.append("%s eng=0x%08x mod=0x%08x" % (tag, got, exp))

    def cmp_set(tag, h, w, kind, stat, obj, v):
        r.log.clear()
        r.call(A["NativeSetWidgetLife"], args=(h & 0xFFFFFFFF, fp(r, M.f32(v))))
        ev = [EV_OF.get(a[0], hex(a[0])) for a in r.log]
        mev = w.set_life(v)
        st, mst = q4_state(r, kind, stat, obj), q4_model_state(kind, w)
        n["set"] += 1
        if ev != mev or st != mst:
            bad["set"] += 1
            fails.append("%s v=%r ev=%s mev=%s st=%s mst=%s" % (tag, M.f32(v), ev, mev, [hex(x) for x in st], [hex(x) for x in mst]))
        return ev

    # —— 句柄 0 / 未知句柄 / CWidget 基槽 ——
    r.log.clear()
    nulls = [q4_get(r, k, hh) for hh in (0, 0x1234) for k in ("NativeGetWidgetLife", "NativeGetWidgetX", "NativeGetWidgetY")]
    resolved = len(r.resolver_log)
    r.log.clear()
    r.call(A["NativeSetWidgetLife"], args=(0, fp(r, M.f32(50.0))))
    r.call(A["NativeSetWidgetLife"], args=(0x1234, fp(r, M.f32(50.0))))
    chk("q4_null_handle", nulls == [0] * 6 and not r.log and resolved == 6 and len(r.resolver_log) == 8,
        "get=%s log=%s resolved=%d" % (nulls, r.log, resolved))
    h0, w0, obj0, ag0, st0 = q4_make(r, "base")
    cmp_life("base", h0, w0)
    ev0 = cmp_set("base", h0, w0, "base", st0, obj0, 50.0)
    chk("q4_base_widget", ev0 == [] and q4_get(r, "NativeGetWidgetLife", h0) == 0, "ev=%s" % ev0)
    LINES.append("## Q4 Widget 生命与坐标：四类虚槽（CUnit/CDestructable/CItem/CWidget）× 四 native；生命链与位置链走真体，修正链替身=1.0")
    LINES.append("  句柄 0 / 未登记句柄：GetWidgetLife/X/Y 一律返回 0.0f 槽 [0x6fbb81d4]，SetWidgetLife 无操作；CWidget 基槽：Get=0.0、Set=空体（vt+0x124 仅 ret 4）")
    # —— 单位生命：读 ——
    unit_cases = [(100.0, 0.0, 0.0, 1000.0), (5000.0, 0.0, 0.0, 1000.0), (-5.0, 0.0, 0.0, 1000.0), (100.0, 37.5, 0.0, 1000.0),
                  (30.0, 0.0, 50.0, 20.0), (100.0, -300.0, 0.0, 1000.0), (0.1, 0.2, -1.0, 1.0), (100.0, 0.3, 0.0, 1000.0),
                  (2.5, 0.0, 2.5, 2.5), (100.0, 1e-7, 0.0, 1000.0), (1e30, 0.0, 0.0, 1e-30), (100.0, 0.0, -1e30, 1e30)]
    units = []
    for i, (base, bonus, lo, hi) in enumerate(unit_cases):
        h, w, obj, ag, st = q4_make(r, "unit", life=base, bonus=bonus, lo=lo, hi=hi)
        units.append((h, w, obj, ag, st))
        cmp_life("unit#%d" % i, h, w)
    LINES.append("  CUnit GetWidgetLife = clamp(base + bonus·scale, lo, hi)（软浮点乘/加，scale=修正链 FUN_6f108e10；comiss 链夹取）")
    # —— 单位生命：写 ——
    seqs = [[-50.0, 650.0, 0.0, 1e9, 3.25], [500.0, -1.0, 20.0], [100.0, 100.0, 100.0], [2.0, 0.0], [0.5, 0.1, 0.05], [1e20, -1e20],
            [float("nan"), 0.25], [7.0], [0.0, 0.0], [1.0, 2.0], [1e30, 1e-30], [50.0, -50.0]]
    for i, ((h, w, obj, ag, st), seq) in enumerate(zip(units, seqs)):
        for v in seq:
            cmp_set("unit#%d" % i, h, w, "unit", st, obj, v)
            cmp_life("unit#%d" % i, h, w)
    chk("q4_unit_set", bad["set"] == 0, "bad=%d %s" % (bad["set"], fails[:2]))
    LINES.append("  CUnit SetWidgetLife：值=max(new,0)（NaN→0）→FUN_6f03afb0 算 delta=值−夹取现值→FUN_6f10e2c0：先烘焙 base=夹取(base+bonus·scale)（FUN_6f10ea90＋修正链复位 FUN_6f10d7e0），"
                 "再 base=夹取(base+delta)、差报 FUN_6f10e820；尾发 FUN_6f6337a0（单位无 0.4 致死门，死亡归事件链 E-0247）")
    # —— 可破坏物 ——
    dstr_cases = [(100.0, 0.0, 1000.0), (5000.0, 0.0, 1000.0), (0.3, 0.0, 1000.0), (30.0, 50.0, 20.0), (-7.0, -10.0, 10.0)]
    # 边界扫描：每步先回到 0.5（旧值 > 0.4f），再写边界值；NaN 两连、越界夹取、等值 0.4f
    dseq = [0.5, 0.4009, 0.5, 0.401, 0.5, 0.4012, 0.5, 0.4015, 0.5, 0.4005, 0.5, 0.40099, 0.5, 0.3, 0.5, 0.4, 0.39,
            2000.0, -5.0, -5.0, 0.5, float("nan"), float("nan"), 10.0]
    death_n, death_steps = [], []
    for i, (life, lo, hi) in enumerate(dstr_cases):
        h, w, obj, ag, st = q4_make(r, "dstr", life=life, lo=lo, hi=hi)
        cmp_life("dstr#%d" % i, h, w)
        evs = []
        for v in dseq:
            old = w.life
            ev = cmp_set("dstr#%d" % i, h, w, "dstr", st, obj, v)
            evs.append(ev)
            if i == 0 and "death" in ev:
                death_steps.append((v, old, w.life))
        cmp_life("dstr#%d" % i, h, w)
        death_n.append(sum(1 for e in evs if "death" in e))
    chk("q4_dstr_set", bad["set"] == 0, "bad=%d %s" % (bad["set"], fails[:2]))
    gate = [v for v, _, _ in death_steps]
    chk("q4_dstr_death_count", death_n[0] == len(death_steps) and 0.4009 in gate and 0.401 in gate and 0.40099 in gate
        and 0.4005 in gate and 0.3 in gate and 0.4 in gate and -5.0 in gate and 0.4012 not in gate and 0.4015 not in gate
        and death_n[3] == 2 and all(x == len(death_steps) for x in death_n[:3]),
        "deaths per case=%s gate=%s" % (death_n, gate))
    LINES.append("  CDestructable SetWidgetLife：FloatMiniB vt[0] 夹取 [lo,hi]；致死门=(新值≤0.4f ∨ |新值−0.4f|<0.001f〔软浮点减〕) ∧ ¬(0.4f≥旧值) → FUN_6f6a3bb0；每次 Set 都发 FUN_6f6337a0；Get=原值不夹取")
    LINES.append("  致死门边界（首例 life 100，每步先回 0.5）：触发步 (写入值, 旧值, 新值) = " + "; ".join(
        "(%s,%s,%s)" % (repr(M.f32(v)), repr(o), repr(n)) for v, o, n in death_steps))
    LINES.append("  未触发：0.4012、0.4015（|新值−0.4f| ≥ 0.001f，软浮点减）、0.39（旧值 0.4f：0.4f≥旧值）、第二个 −5（旧值已在门下）、10（旧值 NaN 但差值超带）；五例触发数 %s" % death_n)
    # —— 物品 ——
    item_cases = [(100.0, 0.0, 1000.0), (5000.0, 0.0, 1000.0), (0.3, 0.0, 1000.0), (30.0, 50.0, 20.0)]
    iseq = [-5.0, 50.0, 0.4, 0.4009, 1000.0, float("nan"), 0.39, 0.4005, 0.0, 70.0]
    death_i, item_evs = [], []
    for i, (life, lo, hi) in enumerate(item_cases):
        h, w, obj, ag, st = q4_make(r, "item", life=life, lo=lo, hi=hi)
        cmp_life("item#%d" % i, h, w)
        evs = [cmp_set("item#%d" % i, h, w, "item", st, obj, v) for v in iseq]
        cmp_life("item#%d" % i, h, w)
        death_i.append(sum(1 for e in evs if "death" in e))
        item_evs += evs
    chk("q4_item_set", bad["set"] == 0 and not any("event" in e for e in item_evs),
        "bad=%d %s" % (bad["set"], fails[:2]))
    LINES.append("  CItem SetWidgetLife：值=(0≤new)?new:0（comiss 0,new／cmovbe：NaN 保留）→FloatMiniB 夹取；同 0.4f/0.001f 致死门 → FUN_6f63a1f0；不发 FUN_6f6337a0；触发数 %s" % death_i)
    chk("q4_life_read", bad["life"] == 0, "bad=%d %s" % (bad["life"], fails[:2]))
    # —— 坐标：provider 现位 ×32 加域原点（E-0250 事实AH 同体 FUN_6f03d790/FUN_6f03ebf0）——
    pos_cases = [((13.37, 2.25), (0.0, 0.0)), ((13.37, 2.25), (1.5, -0.25)), ((0.0, 0.0), (0.0, 0.0)), ((0.0, 0.0), (3.3, 4.4)),
                 ((0.1, 0.2), (0.3, 0.4)), ((1e6, -1e6), (1e-3, -1e-3)), ((-0.0, 0.0), (0.0, 0.0)), ((768.0, 384.0), (0.0, 0.0)),
                 ((12345.678, -901.234), (-0.5, 0.125)), ((0.03125, 0.001), (0.0, 0.0)), ((16777216.0, 5.0), (1.0, 0.0)),
                 ((1.0, 1.0), (-1.0, -1.0))]
    origins = [(-1024.0, -768.0), (-8256.0, 1568.0), (0.0, 0.0), (123.45, -0.5), (-0.1, 7.03)]
    pw = []
    for kind in ("unit", "dstr", "item"):
        for pos, vel in pos_cases:
            pw.append((kind,) + q4_make(r, kind, pos=pos, vel=vel))
    for ox, oy in origins:
        m.wf(r.domain + 0x6C, ox, oy)
        for kind, h, w, obj, ag, st in pw:
            x, y, _z = w.pos(ox, oy)
            gx, gy = q4_get(r, "NativeGetWidgetX", h), q4_get(r, "NativeGetWidgetY", h)
            n["pos"] += 1
            if (gx, gy) != (f2u(x), f2u(y)):
                bad["pos"] += 1
                fails.append("pos %s base=%r vel=%r ox=%r eng=(0x%08x,0x%08x) mod=(0x%08x,0x%08x)" % (
                    kind, w.agent["bx"], w.agent["vx"], ox, gx, gy, f2u(x), f2u(y)))
    chk("q4_pos", bad["pos"] == 0, "bad=%d %s" % (bad["pos"], fails[:2]))
    LINES.append("  GetWidgetX/Y：vt+0xb8 位置包装（CUnit=this+0x164、CDestructable=this+0x70、CItem=this+0x64；CWidget 基槽返 0）→FUN_6f03b720→FUN_6f03d790："
                 "pos(v)={base+vel·v}（FUN_6f03ebf0，v=修正链 1.0）→指数域 +0x02800000（×32）→软加域原点 [Agile+0x6c/0x70]；z 分量恒 0.0f（native 不取）")
    LINES.append("  对拍量：生命读 %d 组、生命写 %d 次（每次比对事件替身序列＋生命字段位型）、坐标 %d 组 (x,y)（%d 对象 × %d 域原点），不符 读 %d / 写 %d / 坐标 %d"
                 % (n["life"], n["set"], n["pos"], len(pw), len(origins), bad["life"], bad["set"], bad["pos"]))


def main():
    argv = sys.argv[1:]
    m0 = Machine(os.path.join(ROOT, GAME_DLL_REL))
    got_sha = hashlib.sha256(m0.data).hexdigest()
    chk("game_dll_sha256", got_sha == EXPECTED_GAME_SHA256, got_sha)
    r = q1_reads()
    CUR["r"] = r
    chk("static_inits", all(ok for _, _, _, ok in r.static_init_ok), str(r.static_init_ok))
    q1_writes()
    q2()
    q3_evals(r)
    q3_flows(r)
    q3_stop_flows(r)
    q4_widget()
    passed = sum(1 for _, ok, _ in CHECKS if ok)
    failed = len(CHECKS) - passed
    import unicorn
    out = ["# E-0314 地形通行与形变 native 族＋Widget 生命与坐标 native 族 —— uc_emu32 真字节对拍摘要",
           "Game.dll sha256: %s" % got_sha,
           "通道: evidence/parsers/uc_emu32.py（unicorn %s，x86-32）把盘面 Game.dll 真实指令流跑在合成世界上；只读盘面、不启动进程、不 attach。"
           " 模型=e0314_models.py（纯 Python 手写，逐指令按 f32 位级语义）；不符即回 asm 裁定后才入档。" % unicorn.__version__]
    for d in DEPS:
        out.append("依赖件 sha256: %s=%s" % (d, sha_file(os.path.join(HERE, d))))
    out.append("替身（不替代被测算式；键=地址，值=自清栈实参数与说明）:")
    for a in sorted(STUBS):
        n, why = STUBS[a]
        out.append("  0x%08x (%d 实参) %s" % (a, n, why))
    out.append("  另: Storm.dll!#401/#403/#405 分配器替身、MSVCR120 rand 脚本化（RNG 核 E-0269 在库）、memset/memcpy/memcmp/_except1、"
               "_libm_sse2_{sqrt,cos,sin}_precise（Python 双精度）、块收集 FUN_6f722b90（合成 1 个假块）、Widget 句柄解析门 FUN_6f1d17d0（合成表）、"
               "tile 加表 FUN_6f713e40（不加表）")
    out.append("## 自检结果: PASS=%d/%d FAIL=%d" % (passed, len(CHECKS), failed))
    for name, ok, detail in CHECKS:
        out.append("  [%s] %s%s" % ("OK" if ok else "FAIL", name, (": " + detail) if detail else ""))
    out += LINES
    NL = chr(10)
    text = NL.join(out) + NL
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print("probe_e0314_terrain_widget_emu: PASS=%d/%d FAIL=%d sha256=%s" % (passed, len(CHECKS), failed, digest))
    for name, ok, detail in CHECKS:
        if not ok:
            print("  FAIL %s: %s" % (name, detail[:600]))
    if "--write" in argv:
        if failed:
            print("REFUSED --write：自检不符 %d 项，摘要未改" % failed)
        else:
            with open(SUMMARY_OUT, "wb") as f:
                f.write((text + "# probe_output_sha256=%s%s" % (digest, NL)).encode("utf-8"))
            print("WROTE %s" % SUMMARY_OUT)
    if "--check" in argv:
        old = None
        if os.path.exists(SUMMARY_OUT):
            old = open(SUMMARY_OUT, encoding="utf-8").read().split("# probe_output_sha256=")[-1].strip()
        same = old == digest
        print("DOUBLE-RUN: %s" % ("ALL-MATCH" if same else "MISMATCH"))
        if not same:
            failed += 1
    return 3 if failed else 0


if __name__ == "__main__":
    sys.exit(main())

