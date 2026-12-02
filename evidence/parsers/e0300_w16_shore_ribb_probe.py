#!/usr/bin/env python3
# e0300_w16_shore_ribb_probe.py -- W16 纯取证主探针（E-0300 增补十三 / E-0235 Q2·Q3 增补）
# 零桥 capstone 静态指令断言 + uc_emu32 真字节执行对拍：
#   Q1 岸波 MDX 精灵呈现链：718780 规划 -> 731b10 追加 0x14 条目 -> 715110 逐帧推进
#      (12ef70 动画树步进 / 7231a0 网格采样 / 12f270 变换写) -> 713c20 提交 (139190 渲染树)
#   Q2 CGxuLight 挂入站：cb500 容器构造 -> cb5a0 派生 -> cc190 追加槽 -> cc650 选灯+上传
#   Q3 RIBB 真身：19b0e0 配置 / 19c520 逐帧发射 / 19ae90 段四角 / 19bc20 绘制体；
#      6f73a830 归属二次确认（块级灯中心，非 RIBB）。
# 用法：python -I -X utf8 evidence/parsers/e0300_w16_shore_ribb_probe.py [--write | --check]
import hashlib
import math
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
DLL_PATH = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
OUT_PATH = os.path.join(ROOT, "evidence", "summaries", "e0300-w16-shore-ribb-static.txt")
EXPECTED_DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, HERE)
import capstone  # noqa: E402
from uc_emu32 import Machine  # noqa: E402
from zero_disasm_cs import sections, va2off  # noqa: E402

MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False

DATA = open(DLL_PATH, "rb").read()
BASE, SECS = sections(DATA)


def f32(x):
    return struct.unpack("<f", struct.pack("<f", float(x)))[0]


def f32_bits(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def u32_to_f32(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def rd_u32(va):
    return struct.unpack_from("<I", DATA, va2off(SECS, va))[0]


def rd_f32(va):
    return u32_to_f32(rd_u32(va))


def insn(va):
    off = va2off(SECS, va)
    for ins in MD.disasm(DATA[off:off + 15], va):
        return ins
    raise SystemExit("无法反汇编 VA %08x" % va)


def text_at(va):
    i = insn(va)
    return ("%s %s" % (i.mnemonic, i.op_str)).strip()


def call_target(va):
    i = insn(va)
    if i.mnemonic != "call":
        raise SystemExit("VA %08x 不是 call：%s" % (va, text_at(va)))
    return int(i.op_str, 16)


# ── 独立手写参考模型（仅由 asm 转录，与 uc_emu32 逐位对拍） ──
GRID_INV = 0.0078125      # [0x6f952108]
GRID_HALF = 0.5           # [0x6f950d88]
GRID_BIAS = 65536.0       # [0x6fa59550]
CELL = 64.0               # [0x6f98e00c]


def _grid_cell(w):
    """(w - w0) * 1/128 + 0.5，再经 65536.0 定点化（ULP=1/128，就近舍入、半值取偶），>>7 取整。"""
    t = f32(f32(f32(w) * GRID_INV) + GRID_HALF)
    a = abs(t)
    k = struct.unpack("<I", struct.pack("<f", f32(GRID_BIAS + a)))[0] - f32_bits(GRID_BIAS)
    c = (k & 0x7FFF) >> 7
    return -c if t < 0 else c


def model_grid_sample(x, y, x0, y0, cols, rows, table):
    """FUN_6f7231a0：世界坐标 -> 岸线网格格址 -> 返回 (格值 & 0x3FFFF) 或 -1。"""
    cx = _grid_cell(f32(x - x0))
    cy = _grid_cell(f32(y - y0))
    if (cx & 0xFFFFFFFF) > cols or (cy & 0xFFFFFFFF) > rows:
        return -1
    idx = (cols + 1) * cy + cx
    return table[idx] & 0x3FFFF


# ── 探针主体 ──
def run_probe():
    lines = []
    passed = [0]
    failed = [0]

    def check(name, cond, detail=""):
        if cond:
            passed[0] += 1
            lines.append("PASS %-42s %s" % (name, detail))
        else:
            failed[0] += 1
            lines.append("FAIL %-42s %s" % (name, detail))

    def stat(name, va, want):
        got = text_at(va)
        check(name, want in got, "0x%08x: %s" % (va, got))

    sha = hashlib.sha256(DATA).hexdigest()
    check("target.dll_sha256", sha == EXPECTED_DLL_SHA, sha)
    lines.append("")

    # ── Q1 岸波 MDX 精灵呈现链 ──
    lines.append("[Q1] 岸波 MDX 精灵呈现链 718780/715110/713c20")
    stat("Q1_plan_guard", 0x6f718789, "call 0x6f721d60")
    stat("Q1_plan_resolve_slot", 0x6f718814, "call 0x6f72cf30")
    stat("Q1_plan_make_sprite", 0x6f718960, "call 0x6f12a3c0")
    check("Q1_plan_push_null_default", text_at(0x6f71895a) == "push 0", text_at(0x6f71895a))
    stat("Q1_plan_set_anim_cb", 0x6f7189b6, "call 0x6f12fa50")
    stat("Q1_plan_play_stand", 0x6f7189bd, "call 0x6f743c40")
    check("Q1_stand_name_literal", DATA[va2off(SECS, 0x6f95b1a4):va2off(SECS, 0x6f95b1a4) + 6] == b"stand\x00",
          repr(DATA[va2off(SECS, 0x6f95b1a4):va2off(SECS, 0x6f95b1a4) + 6]))
    stat("Q1_plan_pack_x", 0x6f7189f4, "or eax, 0x47800000")
    stat("Q1_plan_pack_y", 0x6f7189f9, "or ecx, 0x47800000")
    check("Q1_bias_98304", rd_f32(0x6fa59554) == 98304.0, repr(rd_f32(0x6fa59554)))
    check("Q1_cell_64", rd_f32(0x6f98e00c) == 64.0, repr(rd_f32(0x6f98e00c)))
    stat("Q1_plan_append", 0x6f718a49, "call 0x6f731b10")
    stat("Q1_entry_vec3_store", 0x6f718a56, "movdqu xmmword ptr [eax], xmm0")
    stat("Q1_entry_scalar_store", 0x6f718a5a, "mov dword ptr [eax + 0x10], ecx")
    stat("Q1_append_stride20", 0x6f731b49, "lea ecx, [edx + edx*4]")
    stat("Q1_append_mul4", 0x6f731b4c, "lea ecx, [eax + ecx*4]")
    stat("Q1_append_zero4", 0x6f731b5b, "mov dword ptr [ecx + 4], 0")
    stat("Q1_append_zero8", 0x6f731b64, "mov dword ptr [ecx + 8], 0")
    stat("Q1_append_zeroC", 0x6f731b6b, "mov dword ptr [ecx + 0xc], 0")
    check("Q1_dt_to_ms", rd_f32(0x6f95668c) == 1000.0, repr(rd_f32(0x6f95668c)))
    stat("Q1_tick_dt_x1000", 0x6f71512d, "mulss xmm0, dword ptr [0x6f95668c]")
    stat("Q1_tick_trunc", 0x6f715139, "cvttss2si esi, xmm0")
    stat("Q1_tick_anim_tree", 0x6f71518c, "call 0x6f12ef70")
    stat("Q1_tick_grid_sample", 0x6f715197, "call 0x6f7231a0")
    stat("Q1_tick_height_bits", 0x6f7151d7, "and eax, 0x7ffe00")
    check("Q1_height_bias_6144", rd_f32(0x6fa59548) == 6144.0, repr(rd_f32(0x6fa59548)))
    stat("Q1_tick_height_bias", 0x6f7151e9, "subss xmm0, dword ptr [0x6fa59548]")
    stat("Q1_tick_water_level", 0x6f7151f7, "addss xmm0, dword ptr [eax + 0x108]")
    stat("Q1_tick_level_extra", 0x6f7151ff, "addss xmm0, dword ptr [eax + 0x164]")
    check("Q1_height_eps_01", rd_f32(0x6f96fc34) == f32(0.1), repr(rd_f32(0x6f96fc34)))
    stat("Q1_tick_xform", 0x6f715225, "call 0x6f12f270")
    stat("Q1_tick_z_write", 0x6f715216, "movss dword ptr [edi + 0xc], xmm0")
    stat("Q1_submit_guard", 0x6f713c2c, "call 0x6f721d60")
    stat("Q1_submit_resolve", 0x6f713c51, "call 0x6f727fa0")
    stat("Q1_submit_render", 0x6f713c6b, "call 0x6f139190")
    stat("Q1_submit_stride20", 0x6f713c71, "lea edi, [edi + 0x14]")
    stat("Q1_submit_slot_count", 0x6f713c3a, "cmp dword ptr [ebx + 0x110], ecx")
    stat("Q1_submit_slot_array", 0x6f713c44, "mov eax, dword ptr [ebx + 0x114]")
    # 精灵对象：6f12ef70 的动画树字段与 6f139190 的递归
    stat("Q1_sprite_anim_gate", 0x6f12ef96, "test byte ptr [edi + 0x94], 0x10")
    stat("Q1_sprite_anim_model", 0x6f12ef88, "call 0x6f77a360")
    stat("Q1_sprite_anim_recurse", 0x6f12f016, "call 0x6f12ef70")
    stat("Q1_sprite_child_count", 0x6f12efb3, "cmp dword ptr [edi + 0xc4], ebx")
    stat("Q1_sprite_child_stride", 0x6f12f02a, "add edx, 0xc")
    stat("Q1_sprite_event_stride", 0x6f12f075, "add ebx, 0x24")
    stat("Q1_render_main_pass", 0x6f1391be, "call 0x6f1375c0")
    stat("Q1_render_pass1", 0x6f1391d4, "call 0x6f137540")
    stat("Q1_render_pass2", 0x6f1391dd, "call 0x6f1374c0")
    stat("Q1_render_pass3", 0x6f1391e6, "call 0x6f137790")
    stat("Q1_render_pass4", 0x6f1391ed, "call 0x6f137460")
    stat("Q1_render_recurse", 0x6f139263, "call 0x6f139190")
    stat("Q1_render_gate", 0x6f1391c3, "test byte ptr [esi + 0x94], 0x10")
    check("Q1_model_default_global", rd_u32(0x6f12a3ca) == 0x6fb66e34, hex(rd_u32(0x6f12a3ca)))
    lines.append("")

    # Q1 真字节对拍：FUN_6f7231a0 网格采样
    m = Machine(DLL_PATH)
    obj = m.alloc(0x200, 16)
    tbl = m.alloc(28 * 12, 16)
    pos = m.alloc(12, 16)
    vals = [(i * 977 + 13) & 0x3FFFF for i in range(12)]
    for i, v in enumerate(vals):
        m.w32(tbl + 28 * i + 4, v)
    m.w32(obj + 0xb4, 3)      # cols
    m.w32(obj + 0xb8, 2)      # rows
    m.wf(obj + 0xc4, -128.0)  # y0
    m.wf(obj + 0xc8, -128.0)  # x0
    m.w32(obj + 0xe4, tbl)

    cases = [
        (-128.0, -128.0), (-100.0, -60.0), (0.0, 0.0), (64.0, 64.0),
        (63.9, 63.9), (127.0, 127.0), (128.0, 128.0), (-200.0, 0.0),
        (0.0, -200.0), (191.0, 191.0), (-64.5, 32.5), (1.5, 2.5),
    ]
    bad = 0
    detail = []
    for x, y in cases:
        m.wf(pos, x, y, 0.0)
        eax, _ = m.call(0x6f7231a0, args=(pos,), ecx=obj)
        got = eax - (1 << 32) if eax & 0x80000000 else eax
        want = model_grid_sample(x, y, -128.0, -128.0, 3, 2, vals)
        if got != want:
            bad += 1
            detail.append("(%g,%g) got=%d want=%d" % (x, y, got, want))
    check("Q1_emu_grid_sample_12cases", bad == 0, "cases=12 mismatch=%d %s" % (bad, "; ".join(detail[:3])))
    lines.append("")

    # ── Q2 CGxuLight 挂入站 ──
    lines.append("[Q2] CGxuLight 挂入站 cb500/cb5a0/cc190/cc650")
    stat("Q2_base_vft", 0x6f0cb536, "mov dword ptr [esi], 0x6f95d4a4")
    stat("Q2_base_count", 0x6f0cb53f, "mov dword ptr [esi + 0x14], eax")
    stat("Q2_base_cap", 0x6f0cb544, "mov dword ptr [esi + 0x18], eax")
    stat("Q2_base_used0", 0x6f0cb54a, "mov dword ptr [esi + 0x1c], 0")
    stat("Q2_base_alloc", 0x6f0cb531, "call 0x6f1a6fa0")
    stat("Q2_derived_vft", 0x6f0cb5e4, "mov dword ptr [esi], 0x6f95d4ac")
    stat("Q2_derived_seed", 0x6f0cb5ea, "call 0x6f0cc190")
    check("Q2_base_vft_slot", rd_u32(0x6f95d4a4) == 0x6f0cbc00, hex(rd_u32(0x6f95d4a4)))
    check("Q2_derived_vft_slot", rd_u32(0x6f95d4ac) == 0x6f0cbc60, hex(rd_u32(0x6f95d4ac)))
    check("Q2_light_vft_slots",
          [rd_u32(0x6f95d4b4 + 4 * i) for i in range(4)] ==
          [0x6f0ccb00, 0x6f0ccb40, 0x6f0cbd20, 0x6f0cc080],
          str([hex(rd_u32(0x6f95d4b4 + 4 * i)) for i in range(4)]))
    check("Q2_vft_name", DATA[va2off(SECS, 0x6f95d4c4):va2off(SECS, 0x6f95d4c4) + 12] == b"GxuLight.cpp",
          repr(DATA[va2off(SECS, 0x6f95d4c4):va2off(SECS, 0x6f95d4c4) + 12]))
    stat("Q2_append_arg0", 0x6f0cc195, "mov edi, dword ptr [ebp + 0xc]")
    stat("Q2_append_used", 0x6f0cc1a7, "mov ecx, dword ptr [esi + 0x1c]")
    stat("Q2_append_cap", 0x6f0cc1aa, "mov edx, dword ptr [esi + 0x18]")
    stat("Q2_append_data", 0x6f0cc201, "mov edx, dword ptr [esi + 0xc]")
    stat("Q2_append_fill", 0x6f0cc206, "mov dword ptr [edx + eax*4], ecx")
    stat("Q2_node_create_alloc", 0x6f0ccb5b, "call 0x6f120628")
    stat("Q2_node_create_size", 0x6f0ccb57, "add eax, 0x2c")
    stat("Q2_sel_cell_lookup", 0x6f0cc72e, "call 0x6f0cd010")
    stat("Q2_sel_heap_push", 0x6f0cc87e, "call 0x6f0cc0e0")
    stat("Q2_sel_upload", 0x6f0cc958, "call 0x6f0e3410")
    stat("Q2_sel_clear_slot", 0x6f0cc974, "call 0x6f0e33f0")
    stat("Q2_sel_slot8", 0x6f0cc963, "cmp esi, 8")
    stat("Q2_sel_count_clamp", 0x6f0cc67d, "cmovb eax, ecx")
    stat("Q2_sel_cell_mod", 0x6f0cc717, "imul eax, eax, 0xffffe001")
    check("Q2_sel_table_global", rd_u32(0x6f0cc729 + 1) == 0x6fbba18c, hex(rd_u32(0x6f0cc729 + 1)))
    # 6f73a830（W14 已定谳为块级灯中心）：确认其只调 6f0cc650，不触 0x164 步长
    stat("Q3_blocklight_to_lightsel", 0x6f73a874, "call 0x6f0cc650")
    lines.append("")

    # Q2 真字节对拍：FUN_6f0cc190 追加语义（容量足够，不触发分配）
    obj2 = m.alloc(0x40, 16)
    buf = m.alloc(4 * 8, 16)
    m.w32(obj2 + 0x0c, buf)
    m.w32(obj2 + 0x14, 0)
    m.w32(obj2 + 0x18, 8)   # cap
    m.w32(obj2 + 0x1c, 2)   # used
    m.w32(buf, 0xAAAA, 0xBBBB, 0, 0, 0, 0, 0, 0)
    valbox = m.alloc(4, 16)
    m.w32(valbox, 0x11223344)
    eax, _ = m.call(0x6f0cc190, args=(valbox, 3), ecx=obj2)
    got_buf = m.r32(buf, 8)
    check("Q2_emu_append_ret", eax == 1, "eax=%d" % eax)
    check("Q2_emu_append_used", m.r32(obj2 + 0x1c, 1)[0] == 5, str(m.r32(obj2 + 0x1c, 1)[0]))
    check("Q2_emu_append_fill3",
          got_buf == [0xAAAA, 0xBBBB, 0x11223344, 0x11223344, 0x11223344, 0, 0, 0],
          " ".join("%08x" % v for v in got_buf))
    # n=0 立即返回 1，不动 used
    m.w32(obj2 + 0x1c, 2)
    eax0, _ = m.call(0x6f0cc190, args=(valbox, 0), ecx=obj2)
    check("Q2_emu_append_zero", eax0 == 1 and m.r32(obj2 + 0x1c, 1)[0] == 2,
          "eax=%d used=%d" % (eax0, m.r32(obj2 + 0x1c, 1)[0]))
    lines.append("")

    # ── Q3 RIBB 真身 ──
    lines.append("[Q3] RIBB 配置/逐帧发射/段四角/绘制体")
    stat("Q3_scene_render_ribb", 0x6f1396d2, "call 0x6f19bc20")
    stat("Q3_scene_ribb_stride", 0x6f1396d7, "add ebx, 0x164")
    stat("Q3_render_count", 0x6f19bca2, "cmp dword ptr [esi + 0xfc], edi")
    stat("Q3_render_vertex_fmt", 0x6f19bc33, "call 0x6f0e38e0")
    stat("Q3_render_topology", 0x6f19bc3d, "call 0x6f0e38d0")
    stat("Q3_render_stride20", 0x6f19bc4f, "push 0x14")
    stat("Q3_render_batch_begin", 0x6f19bc65, "call 0x6f0e35b0")
    stat("Q3_render_index_ptr", 0x6f19bc9b, "call 0x6f0e3550")
    stat("Q3_render_color_attr", 0x6f19bcd4, "call 0x6f0e3710")
    stat("Q3_render_alpha_byte", 0x6f19bd03, "movzx eax, byte ptr [esi + 0x12b]")
    stat("Q3_render_pos_attr", 0x6f19bd24, "call 0x6f0e34b0")
    stat("Q3_render_emit_end", 0x6f19bd2e, "call 0x6f0e36c0")
    stat("Q3_render_flush", 0x6f19bd48, "call 0x6f0e3670")
    stat("Q3_render_empty_guard", 0x6f19bc28, "cmp eax, dword ptr [esi + 0x10]")
    stat("Q3_cfg_time_step", 0x6f19b264, "movss dword ptr [esi + 0x50], xmm0")
    stat("Q3_cfg_dv", 0x6f19b2a5, "movss dword ptr [esi + 0x54], xmm2")
    stat("Q3_cfg_du", 0x6f19b2c1, "movss dword ptr [esi + 0x58], xmm1")
    stat("Q3_cfg_inv_dv", 0x6f19b2ce, "movss dword ptr [esi + 0x5c], xmm0")
    stat("Q3_cfg_inv_du", 0x6f19b2d8, "movss dword ptr [esi + 0x60], xmm4")
    stat("Q3_cfg_dirty3", 0x6f19b330, "or dword ptr [esi + 0x150], 3")
    check("Q3_cfg_width_default_10",
          rd_u32(0x6f19b36f) == 0x41200000 and rd_u32(0x6f19b379) == 0x41200000,
          "%s %s" % (hex(rd_u32(0x6f19b36f)), hex(rd_u32(0x6f19b379))))
    stat("Q3_cfg_color_store", 0x6f19b2e9, "mov dword ptr [esi + 0x128], eax")
    stat("Q3_frame_time", 0x6f19c52a, "call 0x6f154d30")
    stat("Q3_frame_ms", 0x6f19c552, "divss xmm2, dword ptr [0x6f95668c]")
    stat("Q3_frame_lifetime", 0x6f19c56c, "comiss xmm2, dword ptr [esi + 0xf4]")
    stat("Q3_frame_pop_old", 0x6f19c610, "call 0x6f19ad00")
    stat("Q3_frame_emit_begin", 0x6f19c680, "call 0x6f19ae90")
    stat("Q3_emit_dir_x", 0x6f19ae9c, "movss xmm1, dword ptr [esi + 0x24]")
    stat("Q3_emit_dir_sub", 0x6f19aeae, "subss xmm1, dword ptr [esi + 0x144]")
    stat("Q3_emit_width_scale", 0x6f19af07, "mulss xmm0, xmm5")
    stat("Q3_emit_corner0", 0x6f19af31, "movq qword ptr [esi + 0xbc], xmm4")
    stat("Q3_emit_corner1", 0x6f19af94, "movq qword ptr [esi + 0xc8], xmm4")
    stat("Q3_emit_corner2", 0x6f19afdf, "movq qword ptr [esi + 0xd4], xmm3")
    stat("Q3_ribb_ctor_clear", 0x6f13f177, "call 0x6f19a750")
    stat("Q3_ribb_grow", 0x6f13e9d7, "call 0x6f13f100")
    stat("Q3_ribb_setters", 0x6f13ed09, "call 0x6f19c0d0")
    stat("Q3_ribb_setters2", 0x6f13ed2e, "call 0x6f19c300")
    check("Q3_ribb_stride_0x164", rd_u32(0x6f13ed92 + 2) == 0x164, hex(rd_u32(0x6f13ed92 + 2)))
    lines.append("")

    lines.append("NOTE 6f73a830 = 地形/水体块级灯中心提交（E-0300 增补十二）；本窗二次确认其入 6f0cc650(ecx=8,center)，"
                 "非 RIBB 丝带域。RIBB 呈现入口为场景渲染遍历 0x6f1396d0 -> 0x6f19bc20（步长 0x164）。")
    lines.append("NOTE 6f12a3c0 调用点显式压 0 => 取默认模型 0x6fb66e34；槽内模型名字符串仅用于失败日志 "
                 "(WESTRING_ERROR_NOFILE @0x6fa594d0)。")
    lines.append("")
    lines.append("SUMMARY: PASS=%d FAIL=%d" % (passed[0], failed[0]))
    return "\n".join(lines) + "\n", passed[0], failed[0]


def true_or(v, _x):
    return bool(v)


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--stdout"
    text, passed, failed = run_probe()
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if failed != 0:
        sys.stdout.write(text)
        sys.stderr.write("SELF-TEST FAILED (PASS=%d, FAIL=%d); refusing to write.\n" % (passed, failed))
        sys.exit(1)
    if mode == "--write":
        with open(OUT_PATH, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s sha256=%s PASS=%d FAIL=%d" % (OUT_PATH, sha, passed, failed))
    elif mode == "--check":
        old = open(OUT_PATH, "r", encoding="utf-8").read()
        old_sha = hashlib.sha256(old.encode("utf-8")).hexdigest()
        if old != text:
            sys.stderr.write("CHECK MISMATCH: disk=%s cur=%s\n" % (old_sha, sha))
            sys.exit(1)
        print("CHECK OK %s sha256=%s PASS=%d FAIL=%d" % (OUT_PATH, sha, passed, failed))
    else:
        sys.stdout.write(text)
        print("# stdout sha256=%s" % sha)


if __name__ == "__main__":
    main()
