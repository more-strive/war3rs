# -*- coding: utf-8 -*-
"""S9ROWS-EV 静态取证探针：屏 9 列表行渲染与地图信息装载体七问零桥补体。

用法：
  python -I evidence/parsers/probe_s9rows_ev_static.py          # 打印并自检
  python -I evidence/parsers/probe_s9rows_ev_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_s9rows_ev_static.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/menu-s9rows-ev-20261206.md Q1–Q7；Q3 主体已闭于 E-0321 消费项勘误节——本窗只补
FUN_6f294f60 分派薄壳逐句并引 E-0321 链）：
  Q1/Q2 行锚公式（闭 E-0169 未决④）：CListBoxWar3 ctor 四内缩域值站；槽 72 布局体全式
     （滚动条 SetHeight/SetPoint；容量除式；行 SetHeight/SetWidth/SetPoint 逐站；
     int→float {0.0,2^32} 表习语；行创建钩 [vt+0x128]＋观察者三体 type 3/4/5＋数组扩体）。
  Q3 MinimapImage 分派薄壳（引 E-0321 优先级链）：NULL 清路／w3i flags&1@+0x440 门／装载站。
  Q4 显示名提取（闭 E-0316 未决2 半边）：FUN_6f76dfc0 体（缓存 0x6fbee080／+0x8c&0x4000 门／
     0x7c 拷贝）＋FUN_6f76dba0=E9 别名尾跳。
  Q5 auth kind（闭 E-0317 未决②）：LoadMapInfo kind 选站（[+0x18c] 缓存／==2 记录刷新／
     {kind,name} 8B 表线性搜／kind==2 不显示）＋FUN_6f76e060 开档记录构建体全式。
  Q6 MapDescValue 多行截断（闭 E-0331 未决 b）：FUN_6f2a23d0 全式（高度/行高除式／空格折行
     FUN_6f17fda0／min 截取／逐行 0x200 上限／拼接／无省略号负结论）＋LoadMapInfo 调用站。
  Q7 行子件构造（补 E-0317 事实④）：vt[68] 全体（CHighlightFrame 两件／CBackdropFrame 图标／
     两 CTextFrame 字体色影逐站）＋CHighlightFrame ctor 面＋RTTI 勘误候选 CListBoxItemWar3。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll 与在库摘要。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    r32,
    rf32,
    rstr,
    va2off,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "s9rows-ev-static.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

data, base, secs = load_pe(GAME)


def ins_at(va):
    off = va2off(secs, va)
    for i in md.disasm(data[off : off + 16], va):
        return f"{i.mnemonic} {i.op_str}"
    return "<bad>"


def call_target(va):
    off = va2off(secs, va)
    assert data[off] == 0xE8, f"0x{va:x} 非 E8"
    rel = struct.unpack_from("<i", data, off + 1)[0]
    return (va + 5 + rel) & 0xFFFFFFFF


def body_calls(start, end):
    off = va2off(secs, start)
    code = data[off : off + (end - start)]
    out = []
    for o in range(len(code) - 5):
        if code[o] == 0xE8:
            out.append((start + o, (start + o + 5 + struct.unpack_from("<i", code, o + 1)[0]) & 0xFFFFFFFF))
    return out


def rtti_name(vt):
    col = r32(data, secs, vt - 4)
    td = r32(data, secs, col + 0xC)
    return rstr(data, secs, td + 8, 64)


def run():
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    check("P0 game_dll_sha256", sha == GAME_DLL_SHA256, sha[:16])
    emit("")
    emit("## Q1/Q2 行锚公式（E-0169 增补；槽72=FUN_6f28df10 布局体、ctor=FUN_6f288a90、行帧工厂=FUN_6f28d830、行项 ctor=FUN_6f288a20）")
    # ctor 值站
    check("q1_ctor_vt", ins_at(0x6F288AA4) == "mov dword ptr [esi], 0x6f976390", ins_at(0x6F288AA4))
    check("q1_ctor_layoutvt", ins_at(0x6F288AB0) == "mov dword ptr [esi + 0xb4], 0x6f976510")
    for off, va in ((0x200, 0x6F288B73), (0x204, 0x6F288B7D), (0x208, 0x6F288B87), (0x20C, 0x6F288B91)):
        check(f"q1_ctor_inset_{off:x}", ins_at(va) == f"mov dword ptr [esi + 0x{off:x}], 0x3c570a3d", ins_at(va))
    check("q1_ctor_rowh", ins_at(0x6F288B55) == "mov dword ptr [esi + 0x230], 0x3ca3d70a")
    check("q1_ctor_gap0", ins_at(0x6F288B5F) == "mov dword ptr [esi + 0x234], 0")
    check("q1_ctor_sb0", ins_at(0x6F288B69) == "mov dword ptr [esi + 0x238], 0")
    check("q1_const_inset", abs(struct.unpack("<f", struct.pack("<I", 0x3C570A3D))[0] - 0.013125) < 1e-7)
    check("q1_const_rowh", abs(struct.unpack("<f", struct.pack("<I", 0x3CA3D70A))[0] - 0.02) < 1e-7)
    # 槽72
    check("q1_getrect_virtual", ins_at(0x6F28DF40) == "call eax" and ins_at(0x6F28DF39) == "mov eax, dword ptr [eax + 0x10]")
    check("q1_wh_sub", "subss xmm0, dword ptr [ebp - 0x28]" in ins_at(0x6F28DF52) and "subss xmm2, dword ptr [ebp - 0x2c]" in ins_at(0x6F28DF5C))
    check("q1_sb_h_args", "movss xmm0, dword ptr [edi + 0x208]" == ins_at(0x6F28DF8F) and "addss xmm0, dword ptr [edi + 0x200]" == ins_at(0x6F28DF9A))
    check("q1_sb_setheight_call", call_target(0x6F28DFB2) == 0x6F0BD7C0)
    check("q1_sb_neg", "xorps xmm0, xmmword ptr [0x6f95a590]" in ins_at(0x6F28DFBF) and "xorps xmm0, xmmword ptr [0x6f95a590]" in ins_at(0x6F28DFE5))
    check("q1_sb_setpoint", call_target(0x6F28DFF6) == 0x6F0BD8A0 and ins_at(0x6F28DFF1) == "push 2" and ins_at(0x6F28DFF3) == "push esi" and ins_at(0x6F28DFF4) == "push 2")
    check("q1_cap_start", ins_at(0x6F28E000) == "movss xmm1, dword ptr [edi + 0x208]")
    check("q1_cap_div", "addss xmm1, dword ptr [edi + 0x234]" == ins_at(0x6F28E01F) and "divss xmm2, xmm1" == ins_at(0x6F28E027))
    check("q1_cap_conv", call_target(0x6F28E033) == 0x6F7712E0 and call_target(0x6F28E04B) == 0x6F7712E0)
    check("q1_cap_negbase", rf32(data, secs, 0x6F95C75C) > 0.99998 and rf32(data, secs, 0x6F95C75C) < 1.0)
    check("q1_rowh_load", "movss dword ptr [ebp - 0x18], xmm0" == ins_at(0x6F28E0EE) and ins_at(0x6F28E0E6) == "movss xmm0, dword ptr [edi + 0x230]")
    check("q1_roww_sub", "addss xmm0, xmm1" == ins_at(0x6F28E0FB) and ins_at(0x6F28E0DC) == "movss xmm1, dword ptr [edi + 0x204]" and ins_at(0x6F28E107) == "subss xmm1, xmm0")
    check("q1_row_setheight", call_target(0x6F28E1BF) == 0x6F0BD7C0 and "movss dword ptr [esp], xmm0" == ins_at(0x6F28E1B1))
    check("q1_row_setwidth", call_target(0x6F28E1DE) == 0x6F0BD960 and "movss dword ptr [esp], xmm0" == ins_at(0x6F28E1D0))
    check("q1_row_y_formula", ins_at(0x6F28E1E6) == "movss xmm1, dword ptr [edi + 0x230]" and ins_at(0x6F28E1EE) == "addss xmm1, dword ptr [edi + 0x234]" and ins_at(0x6F28E222) == "addss xmm1, dword ptr [edi + 0x200]" and ins_at(0x6F28E22A) == "xorps xmm1, xmmword ptr [0x6f95a590]")
    check("q1_row_i_cvt", ins_at(0x6F28E1FF) == "cvtdq2pd xmm0, xmm0" and "addsd xmm0, qword ptr [eax*8 + 0x6f9517c0]" == ins_at(0x6F28E206))
    check("q1_row_x", "movss xmm0, dword ptr [ebp - 0x1c]" == ins_at(0x6F28E21D) and ins_at(0x6F28E1F6) == "push 1" and ins_at(0x6F28E23C) == "push 0" and ins_at(0x6F28E245) == "push 0")
    check("q1_row_setpoint_call", call_target(0x6F28E250) == 0x6F0BD8A0 and "add ecx, 0xb4" == ins_at(0x6F28E24A))
    check("q1_cvt_table", struct.unpack("<2d", data[va2off(secs, 0x6F9517C0) : va2off(secs, 0x6F9517C0) + 16]) == (0.0, 4294967296.0))
    check("q1_negmask", struct.unpack("<4f", data[va2off(secs, 0x6F95A590) : va2off(secs, 0x6F95A590) + 16]) == (-0.0, -0.0, -0.0, -0.0))
    check("q1_row_create_hook", ins_at(0x6F28E13E) == "mov eax, dword ptr [eax + 0x128]" and ins_at(0x6F28E144) == "call eax")
    check("q1_obs_type3", call_target(0x6F28E15A) == 0x6F29A8F0 and ins_at(0x6F28E149) == "push 1" and ins_at(0x6F28E14B) == "push edi" and ins_at(0x6F28E14C) == "push 3")
    check("q1_obs_type4", call_target(0x6F28E16D) == 0x6F29A950 and ins_at(0x6F28E165) == "push 1" and ins_at(0x6F28E167) == "push edi" and ins_at(0x6F28E168) == "push 4")
    check("q1_obs_type5", call_target(0x6F28E180) == 0x6F0BF290 and ins_at(0x6F28E178) == "push 1" and ins_at(0x6F28E17A) == "push edi" and ins_at(0x6F28E17B) == "push 5")
    check("q1_array_expand", call_target(0x6F28E0D4) == 0x6F29C320 and ins_at(0x6F28E0CE) == "lea ecx, [edi + 0x220]")
    check("q1_row_destroy", ins_at(0x6F28E0AB) == "mov eax, dword ptr [ecx]" and ins_at(0x6F28E0AD) == "call dword ptr [eax + 0xd8]")
    check("q1_dirty", ins_at(0x6F28E276) == "mov dword ptr [edi + 0x210], 1")
    check("q1_expand_body", call_target(0x6F29C358) == 0x6F29A1A0 and call_target(0x6F29C33C) == 0x6F28CB70 and "div ebx" == ins_at(0x6F29C347))
    check("q1_factory", struct.unpack_from("<I", data, va2off(secs, 0x6F28D85C) - 0)[0 : 0] == () and "push 0x1f8" == ins_at(0x6F28D861) and call_target(0x6F28D866) == 0x6F120628 and rstr(data, secs, 0x6F978438).endswith("CListBoxWar3.cpp") and call_target(0x6F28D881) == 0x6F288A20)
    check("q1_itemctor_vt", "mov dword ptr [esi], 0x6f976240" == ins_at(0x6F288A32) and "mov dword ptr [esi + 0xb4], 0x6f976368" == ins_at(0x6F288A38) and call_target(0x6F288A2D) == 0x6F0BDDC0)
    for off, va in ((0x1E4, 0x6F288A42), (0x1E8, 0x6F288A4C), (0x1EC, 0x6F288A56), (0x1F0, 0x6F288A60), (0x1F4, 0x6F288A6A)):
        check(f"q1_itemctor_zero_{off:x}", ins_at(va) == f"mov dword ptr [esi + 0x{off:x}], 0", ins_at(va))
    check("q1_rtti_item", rtti_name(0x6F976240) == ".?AVCListBoxItemWar3@@", rtti_name(0x6F976240))
    check("q1_rtti_list", rtti_name(0x6F976390) == ".?AVCListBoxWar3@@", rtti_name(0x6F976390))
    emit("")
    emit("## Q3 MinimapImage 分派薄壳 FUN_6f294f60（主体已闭于 e0321「M18 消费项勘误定谳」节——本节=薄壳逐句；引 E-0321 优先级链）")
    check("q3_null_clear", call_target(0x6F294F86) == 0x6F0A3A10 and ins_at(0x6F294F83) == "push -1")
    check("q3_gates", ins_at(0x6F294F9D) == "cmp byte ptr [esi], 0" and ins_at(0x6F294FAC) == "cmp dword ptr [ebp + 0xc], 0" and ins_at(0x6F294FB2) == "cmp dword ptr [ebp + 0x10], 0")
    check("q3_ctx_init", call_target(0x6F294FBE) == 0x6F1BB730 and ins_at(0x6F294FB8) == "lea ecx, [ebp - 0x3884]")
    check("q3_auth_call", call_target(0x6F294FD1) == 0x6F76E060 and "mov ecx, esi" == ins_at(0x6F294FCF) and "lea edx, [ebp - 0x3884]" == ins_at(0x6F294FC9))
    check("q3_hide_flag", "test byte ptr [ebp - 0x3444], 1" == ins_at(0x6F294FDA))
    check("q3_load", call_target(0x6F294FF1) == 0x6F76E450 and ins_at(0x6F294FE9) == "mov edx, 1")
    check("q3_apply", call_target(0x6F294FFE) == 0x6F29C760 and call_target(0x6F29500D) == 0x6F04F1A0)
    unk_blp = rstr(data, secs, 0x6F975D14)
    check("q3_unknown_blp", unk_blp.endswith("Minimap-Unknown.blp"), unk_blp)
    emit("")
    emit("## Q4 显示名 FUN_6f76dfc0（E-0316 增补）")
    check("q4_cache_lookup", call_target(0x6F76DFDA) == 0x6F76A610 and "mov ecx, 0x6fbee080" == ins_at(0x6F76DFD5))
    check("q4_miss_create", call_target(0x6F76DFED) == 0x6F769A90 and call_target(0x6F76DFF9) == 0x6F6F0E90 and "lea edx, [esi + 0x18]" == ins_at(0x6F76DFF6))
    check("q4_miss_remove", call_target(0x6F76E008) == 0x6F76CB10)
    check("q4_gate", "test dword ptr [esi + 0x8c], 0x4000" == ins_at(0x6F76E020) and call_target(0x6F76E02C) == 0x6F705370)
    check("q4_copy_0x7c", ins_at(0x6F76E039) == "add esi, 0x18" and ins_at(0x6F76E03C) == "mov ecx, 0x1f" and ins_at(0x6F76E041) == "mov edi, ebx" and "rep movsd dword ptr es:[edi], dword ptr [esi]" == ins_at(0x6F76E043))
    raw = data[va2off(secs, 0x6F76DBA0) : va2off(secs, 0x6F76DBA0) + 5]
    rel = struct.unpack_from("<i", raw, 1)[0]
    check("q4_alias_jmp", raw[0] == 0xE9 and 0x6F76DBA0 + 5 + rel == 0x6F76DFC0, f"E9 -> 0x{0x6F76DBA0 + 5 + rel:08x}")
    check("q4_recname_filler", call_target(0x6F76E227) == 0x6F76DF00)
    emit("")
    emit("## Q5 auth kind 选站（E-0317 增补）＋FUN_6f76e060 开档记录构建体")
    check("q5_kind_src", "mov eax, dword ptr [edi + 0x18c]" == ins_at(0x6F2B38AC) and ins_at(0x6F2B38BC) == "mov dword ptr [ebp - 0x3db4], 2")
    check("q5_refresh_ptr_form", ins_at(0x6F2B38C6) == "cmp eax, 2" and ins_at(0x6F2B38D3) == "lea eax, [ebp - 0x3db4]" and ins_at(0x6F2B38D9) == "mov dword ptr [ebp - 0x3dac], eax")
    check("q5_w3i_init", call_target(0x6F2B38E5) == 0x6F1BB730)
    check("q5_open_call", call_target(0x6F2B3930) == 0x6F76E060 and "mov ecx, esi" == ins_at(0x6F2B392E) and "lea edx, [ebp - 0x3da4]" == ins_at(0x6F2B3928) and "push eax" == ins_at(0x6F2B3927) and ins_at(0x6F2B3925) == "push 0")
    tbl = [(r32(data, secs, 0x6F97B954 + 8 * i), rstr(data, secs, r32(data, secs, 0x6F97B954 + 8 * i + 4))) for i in range(4)]
    check("q5_auth_table", [k for k, _ in tbl] == [0, 1, 3, 4] and all(n.endswith(".blp") for _, n in tbl), str(tbl))
    check("q5_search_loop", "cmp dword ptr [eax*8 + 0x6f97b954], ecx" == ins_at(0x6F2B3DF5) and ins_at(0x6F2B3DFF) == "cmp eax, 4")
    check("q5_kind2_skip", ins_at(0x6F2B3DE6) == "cmp ecx, 2" and ins_at(0x6F2B3DE9) == "je 0x6f2b3e2c")
    check("q5_cached_skip", "cmp ecx, dword ptr [edi + 0x190]" == ins_at(0x6F2B3DEB))
    check("q5_icon_set", "push dword ptr [eax*8 + 0x6f97b958]" == ins_at(0x6F2B3E14) and call_target(0x6F2B3E1B) == 0x6F0A62A0)
    check("q5_kind_cache", "mov dword ptr [edi + 0x190], ecx" == ins_at(0x6F2B3E26))
    check("q5_maxp_table", "push dword ptr [esi*4 + 0x6f97b948]" == ins_at(0x6F2B3E50) and call_target(0x6F2B3E57) == 0x6F0A62A0 and "mov dword ptr [edi + 0x188], esi" == ins_at(0x6F2B3E5C))
    check("q5_minimap_call", call_target(0x6F2B3EE1) == 0x6F294F60 and "push eax" == ins_at(0x6F2B3EE0) and "push 1" == ins_at(0x6F2B3EDE) and "lea eax, [edi + 0x198]" == ins_at(0x6F2B3ED8))
    check("q5_force_gates", "cmp dword ptr [edi + 0x168], 0" == ins_at(0x6F2B3C20) and "test byte ptr [ebp - 0x3964], 1" == ins_at(0x6F2B3C29))
    check("q5_open_cache", "mov ecx, 0x6fbee058" == ins_at(0x6F76E0ED) and call_target(0x6F76E0F3) == 0x6F76A590)
    check("q5_ismap_gate", call_target(0x6F76E108) == 0x6F76ED90)
    check("q5_arch_open", call_target(0x6F76E12E) == 0x6F6F0DE0 and "mov ecx, 0x6f950d34" == ins_at(0x6F76E129) and rstr(data, secs, 0x6F950D34) == "war3map")
    check("q5_alloc_wl", "push 0x1ad" == ins_at(0x6F76E134) and rstr(data, secs, 0x6FA5A738).endswith("WorldLoad.cpp") and call_target(0x6F76E15B) == 0x6F6C02E0)
    check("q5_rec_create", call_target(0x6F76E1AD) == 0x6F7699D0 and "mov ecx, 0x6fbee058" == ins_at(0x6F76E1A7))
    check("q5_handle_copy", call_target(0x6F76E1BE) == 0x6F7617C0 and "lea ecx, [esi + 0x18]" == ins_at(0x6F76E1BB))
    check("q5_rec_fields", "mov dword ptr [edi + 0xc], eax" == ins_at(0x6F76E1EC) and ins_at(0x6F76E212) == "mov eax, dword ptr [ebp - 0x158]" and "mov dword ptr [edi + 0xc], eax" == ins_at(0x6F76E224) and "lea edx, [esi + 0x38b8]" == ins_at(0x6F76E218))
    check("q5_rec_copy1", call_target(0x6F76E1E1) == 0x6F6FC6D0 and "mov ecx, edi" == ins_at(0x6F76E1D9) and "lea edi, [esi + 0x3898]" == ins_at(0x6F76E1C3))
    check("q5_rec_copy2", call_target(0x6F76E20D) == 0x6F76BAA0 and "lea edi, [esi + 0x38a8]" == ins_at(0x6F76E1EF))
    check("q5_out_dword", ins_at(0x6F76E2A4) == "mov eax, dword ptr [esi + 0x38b8]" and ins_at(0x6F76E2AA) == "mov dword ptr [ecx], eax")
    emit("  沿留：kind 值（record+0x38b8）在 WorldLoad 解析域内的填充内环未逐句；FUN_6f76df00=记录显示名填充体（边界在档）。")
    emit("")
    emit("## Q6 MapDescValue 多行截断 FUN_6f2a23d0（闭 E-0331 未决 b）")
    check("q6_div", "divss xmm0, dword ptr [ebp + 0x10]" == ins_at(0x6F2A240F) and call_target(0x6F2A2414) == 0x6F7712E0)
    check("q6_wrap_call", call_target(0x6F2A2452) == 0x6F17FDA0 and "push 0x20" == ins_at(0x6F2A243C) and "mov edx, edi" == ins_at(0x6F2A241E))
    check("q6_min", "cmp eax, ecx" == ins_at(0x6F2A24BC) and "cmovb ecx, eax" == ins_at(0x6F2A24BE))
    check("q6_empty", "mov byte ptr [ebx], al" == ins_at(0x6F2A2463))
    check("q6_single_copy", call_target(0x6F2A247E) == 0x6F120634 and ins_at(0x6F2A2476) == "cmp eax, 1")
    check("q6_line_cap", "mov eax, 0x200" == ins_at(0x6F2A24EE) and "cmovb eax, ecx" == ins_at(0x6F2A24F5))
    check("q6_append", call_target(0x6F2A2517) == 0x6F12063A)
    q6_calls = [t for _, t in body_calls(0x6F2A23D0, 0x6F2A253E)]
    check("q6_no_ellipsis", 0x6F2A2540 not in q6_calls and 0x6F2A253D not in q6_calls, "body 无截断省略体 FUN_6f2a2540 调用")
    check("q6_site", call_target(0x6F2B3C06) == 0x6F2A23D0 and "movss dword ptr [esp], xmm0" == ins_at(0x6F2B3C01) and "movss xmm0, dword ptr [edi + 0x180]" == ins_at(0x6F2B3BF5) and "lea ecx, [ebp - 0x3c9d]" == ins_at(0x6F2B3BEA))
    emit("  语义：FUN_6f2a23d0(ecx=源串, edx=度量值, A=最大高[edi+0x180], B=行高(度量链出), C=行宽, out, out_size)→FUN_6f17fda0 空格折行→"
         "取前 min(折行数, A/B) 行（逐行拷贝上限 0x200B）拼接，无省略号。")
    emit("")
    emit("## Q7 行子件构造 vt[68]=FUN_6f294260（补 E-0317 事实④）")
    check("q7_hl_alloc", "push 0x2a4" == ins_at(0x6F294292) and "push 0x2c" == ins_at(0x6F29428B) and "push 0x6f978860" == ins_at(0x6F29428D) and rstr(data, secs, 0x6F978860).endswith("CMapListBoxItem.cpp"))
    check("q7_hl_ctor", call_target(0x6F2942BE) == 0x6F0A66A0 and "mov dword ptr [esi + 0x1f0], eax" == ins_at(0x6F2942DD))
    check("q7_hl_allpoints", call_target(0x6F2942E3) == 0x6F0BD750 and "lea ecx, [eax + 0xb4]" == ins_at(0x6F2942D7) and "push edi" == ins_at(0x6F2942D6) and ins_at(0x6F2942C7) == "push 1")
    check("q7_hl_mode", call_target(0x6F2942F0) == 0x6F0A6E70 and "push 2" == ins_at(0x6F2942EE))
    check("q7_hl_color", call_target(0x6F294305) == 0x6F0A6E40 and ins_at(0x6F2942F5) == "mov eax, dword ptr [0x6fb68ec0]")
    check("q7_hl_hide", "call dword ptr [eax + 0xd0]" == ins_at(0x6F294312))
    check("q7_hl2_color", ins_at(0x6F294374) == "mov eax, dword ptr [0x6fb68ebc]")
    check("q7_const_sec", r32(data, secs, 0x6FB68EBC) == 0x228888FF, hex(r32(data, secs, 0x6FB68EBC)))
    check("q7_const_sel", r32(data, secs, 0x6FB68EC0) == 0x990000FF)
    check("q7_hl_rtti", rtti_name(0x6F95ADD4) == ".?AVCHighlightFrame@@", rtti_name(0x6F95ADD4))
    check("q7_hlctor_face", "mov dword ptr [esi], 0x6f95add4" == ins_at(0x6F0A66B4) and "mov dword ptr [esi + 0xb4], 0x6f95aebc" == ins_at(0x6F0A66BA) and ins_at(0x6F0A66D8) == "mov dword ptr [esi + 0x170], 1" and ins_at(0x6F0A6714) == "mov dword ptr [esi + 0x28c], 0xffffffff" and ins_at(0x6F0A6728) == "mov dword ptr [esi + 0x294], 2" and ins_at(0x6F0A673C) == "mov dword ptr [esi + 0x29c], 0x3c23d70a" and ins_at(0x6F0A6746) == "mov dword ptr [esi + 0x2a0], 2")
    hl_textures = [t for _, t in body_calls(0x6F0A66A0, 0x6F0A6764) if t in (0x6F0A62A0, 0x6F0C0090, 0x6F0A3A10)]
    check("q7_hl_no_texture", hl_textures == [], "ctor 无 SetTexture 族调用（纯色帧）")
    check("q7_mode_setter", "mov dword ptr [ecx + 0x170], eax" == ins_at(0x6F0A6E7E) and "mov dword ptr [ecx + 0x168], 1" == ins_at(0x6F0A6E84))
    check("q7_color_setter", "mov dword ptr [ecx + 0x28c], eax" == ins_at(0x6F0A6E4E))
    check("q7_icon_ctor", call_target(0x6F2943C2) == 0x6F0A4700 and "push 0x1dc" == ins_at(0x6F2943A0))
    check("q7_icon_pt", call_target(0x6F2943F7) == 0x6F0BD8A0 and "mov dword ptr [esp + 4], 0x3a23d70a" == ins_at(0x6F2943E3) and "mov dword ptr [esp], 0x3ba3d70a" == ins_at(0x6F2943EB) and ins_at(0x6F2943F2) == "push 3" and ins_at(0x6F2943F5) == "push 3")
    check("q7_icon_sz", call_target(0x6F294410) == 0x6F0BD7C0 and call_target(0x6F294429) == 0x6F0BD960 and ins_at(0x6F294409) == "mov dword ptr [esp], 0x3c99999a" and ins_at(0x6F294422) == "mov dword ptr [esp], 0x3c99999a")
    check("q7_icon_tbl", "push dword ptr [eax*4 + 0x6f9757fc]" == ins_at(0x6F294442) and call_target(0x6F294449) == 0x6F0A62A0 and ins_at(0x6F29442E) == "mov eax, dword ptr [esi + 0x1f8]")
    check("q7_badge_create", call_target(0x6F294454) == 0x6F0A9560 and "mov dword ptr [esi + 0x200], eax" == ins_at(0x6F29445F))
    check("q7_badge_pt", call_target(0x6F294492) == 0x6F0BD8A0 and ins_at(0x6F294487) == "push 4" and ins_at(0x6F29448A) == "push 4" and "mov dword ptr [esp + 4], 0" == ins_at(0x6F294478))
    check("q7_badge_font", call_target(0x6F2944A4) == 0x6F02A2F0 and "mov edx, 0x6f9788b4" == ins_at(0x6F29449D) and rstr(data, secs, 0x6F9788B4) == "MapListBoxMaxPlayers" and call_target(0x6F2944C0) == 0x6F324AD0 and "mov ecx, 0x6f97756c" == ins_at(0x6F2944B6) and rstr(data, secs, 0x6F97756C) == "MasterFont")
    check("q7_badge_setfont", call_target(0x6F2944CC) == 0x6F09CE60)
    check("q7_badge_color", call_target(0x6F2944E2) == 0x6F0AA210 and ins_at(0x6F2944DB) == "mov dword ptr [ebp - 0x10], 0xfffcd211")
    check("q7_badge_shadow", call_target(0x6F294517) == 0x6F0A9390 and "mov dword ptr [ebp - 0x14], 0x3a83126f" == ins_at(0x6F2944ED) and "mov dword ptr [ebp - 0x10], 0xba83126f" == ins_at(0x6F2944F4) and "mov dword ptr [eax], 0xff000000" == ins_at(0x6F29450B))
    check("q7_badge_flags", call_target(0x6F294524) == 0x6F0A93E0 and "push 8" == ins_at(0x6F294522))
    check("q7_name_create", call_target(0x6F29452F) == 0x6F0A9560 and "mov dword ptr [esi + 0x1ec], eax" == ins_at(0x6F29453A))
    check("q7_name_pt", call_target(0x6F29456D) == 0x6F0BD8A0 and ins_at(0x6F294562) == "push 5" and ins_at(0x6F294565) == "push 3" and "mov dword ptr [esp], 0x3ba3d70a" == ins_at(0x6F29455B) and "mov dword ptr [esp + 4], 0" == ins_at(0x6F294553))
    check("q7_name_font", "mov edx, 0x6f9788cc" == ins_at(0x6F294578) and rstr(data, secs, 0x6F9788CC) == "MapListBoxItem")
    check("q7_name_shadow", call_target(0x6F2945DC) == 0x6F0A9390 and "mov dword ptr [ebp - 0x20], 0x3b03126f" == ins_at(0x6F2945B2) and "mov dword ptr [ebp - 0x1c], 0xbb03126f" == ins_at(0x6F2945B9) and "mov dword ptr [eax], 0xff000000" == ins_at(0x6F2945D0))
    check("q7_name_flags", call_target(0x6F2945E9) == 0x6F0A93E0 and "push 8" == ins_at(0x6F2945E7))
    check("q7_name_justv", call_target(0x6F2945F6) == 0x6F0AA2B0 and "push 1" == ins_at(0x6F2945F4))
    check("q7_ctf_factory", "push 0x240" == ins_at(0x6F0A9597) and rstr(data, secs, 0x6F95B188) == "CTextFrame.cpp" and call_target(0x6F0A95B9) == 0x6F0A9000)
    check("q7_rtti_errata", rtti_name(0x6F976240) == ".?AVCListBoxItemWar3@@")
    emit("  勘误候选（E-0317④）：类名 CMapListBoxItem → RTTI 真名 CListBoxItemWar3（分配名串=CMapListBoxItem.cpp）。")
    emit("")
    emit("## 摘要")
    emit(f"  行锚公式：row.SetPoint(TOPLEFT→容器TOPLEFT, x=[+0x204], y=−([+0x200]+i×([+0x230]+[+0x234])))；"
         "row.SetHeight([+0x230]=0.02)；row.SetWidth(w−2×[+0x204])；容量=(h−[+0x208]−[+0x200])/([+0x230]+[+0x234])（负域 1−x 取负）；"
         "滚动条 SetHeight(h−[+0x208]−[+0x200])、SetPoint(TOPRIGHT→容器TOPRIGHT, −[+0x20c], −[+0x200])；四内缩 ctor 全 0.013125f。")
    fails = [n for n, ok in CHECKS if not ok]
    emit(f"  检查 {len(CHECKS)} 项：PASS {len(CHECKS) - len(fails)} / FAIL {len(fails)}" + (f"：{fails}" if fails else ""))
    return fails


def main():
    fails = run()
    if "--write" in sys.argv or "--check" in sys.argv:
        root = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
        path = os.path.join(root, SUMMARY_REL.replace("/", os.sep))
        if "--write" in sys.argv:
            assert not fails, f"FAIL {len(fails)} 项，拒绝落盘"
            blob = "\n".join(EMIT_LINES) + "\n"
            open(path, "w", encoding="utf-8", newline="\n").write(blob)
            print(f"WROTE {path} sha256={hashlib.sha256(blob.encode('utf-8')).hexdigest()}")
        else:
            disk = open(path, "rb").read()
            want = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
            assert disk == want, "--check 不一致"
            print("CHECK OK", len(disk), "bytes", hashlib.sha256(disk).hexdigest()[:16])
    else:
        print(f"PASS {sum(1 for _, ok in CHECKS if ok)} / {len(CHECKS)}")


if __name__ == "__main__":
    main()
