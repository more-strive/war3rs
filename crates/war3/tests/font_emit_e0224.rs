//! E-0224 文本字形发射消费验收（主菜单视觉闭合班·线E-1 子窗·纯消费零新
//! E-ID，2026-11-13）。
//!
//! 证据（全部既有在库，零新取证）：
//! - docs/evidence/e0224.md + evidence/summaries/e0224-ctextframe-params.txt
//!   （断言 90/90 双跑同哈希 b5f60ac0…）：
//!   - 事实③〔问①〕（FUN_6f0da870 中段/UV/颜色装配）：UV=GLYPHBITMAPDATA
//!     {+0x48,+0x4c,+0x50,+0x54} 四域两两对写四角（+0x4c/+0x54=u 域对角
//!     {0,3}/{1,2}、+0x50/+0x48=v 域对角{0,1}/{2,3}）；`|c` 顶点色=新 RGB+
//!     alpha 恒基色 ctx+0x2f；FIXEDCOLOR（引擎位 8）=基色预填+`|c`/`|r` 惰性；
//!     x 推进=(间距项+对步进)×缩放+非斜体截断折整（「半元舍入」读法已于
//!     2026-11-15 字体度量刀按 0x6f9517c0 表字节={0.0,2³²} 勘误）；
//!     FUN_6f0d9180 每 quad 6 索引=DAT_6fb665b4/b8/bc 模板+i×4 基。
//!   - 事实①〔问③〕（行高/行进，E-0217 未决④收口）：行高=max(帧高链值,
//!     2.0/全局 Y 缩放)、行距 ctx+0x6c 槽66 恒 0、首行基线=−行高、行进=
//!     行距+行高、总高 FUN_6f0db0c0=(行−1)×+0x6c+行×+0x1c。
//!   - 事实④（断点偏好，FUN_6f0db5c0/6f0d8e40/6f0d8d80）：硬断优先+字面
//!     0x20 置 bVar3+非空白→空白迁移站记录（站=ws 串首字符）+首超后词首站
//!     回退（门=bVar3 ∧ 预算尾非空白 ∧ ¬NOWRAP 0x40）+预算含首超字符
//!     （db5c0 非 CJK 顶部推进）+断行行尾随空白裁+站后空白前瞻吞除。
//! - raw 逐体（复用 e0224a/e0111rj/e0168f 在库，零新投）：FUN_6f0d8e40/
//!   6f0db5c0/6f0d8d80/6f0da870/6f0d9180/6f0d0310 伪码逐分支对合（线E-1
//!   消费期零桥复核，未投新 job）。
//!
//! 分档：①-⑨ 无门+render 门（默认开）；⑩ 真档栅格面
//! `#[cfg(feature = "fontraster")]` 门内（循 font_markup_e0111.rs 先例：
//! 语料缺失显式 skip-with-reason；无新增绝对像素锚——双实例对跑等值）。

#[cfg(feature = "fontraster")]
mod common;

#[cfg(feature = "fontraster")]
use common::sha256;
use war3::font::{
    fontflags_flag, markup_fixedcolor, markup_fixedsize, markup_line_height, markup_walk, MarkupRow,
};
// 新增公共名（text_anchor_e0224/font_pixel_height_e0224/text_markup_quads_
// e0224_anchored/MarkupVAlign）经 frameui 全路径导入——render/mod.rs 再导出
// 清单为他窗在途件，本刀零触碰。
use war3::render::frameui::{
    font_pixel_height_e0224, text_anchor_e0224, text_markup_quads_e0224_anchored, MarkupVAlign,
};
use war3::render::{
    glyph_advance_e0224, glyph_quad_from_slot_e0224, glyph_quad_indices_e0224, glyph_uv_e0224,
    text_markup_quads_e0224, text_markup_quads_e0224_sized, DrawQuad, GlyphEmitSlot, GlyphProvider,
    GLYPH_QUAD_INDEX_TEMPLATE_E0224,
};

#[cfg(feature = "fontraster")]
use std::path::Path;
#[cfg(feature = "fontraster")]
use war3::mpq::{crypt::CryptTable, Archive};

const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

// ─────────────────────────
// ① 行高/行进/首行基线/总高数值锚（E-0224 事实① 等价形）
// ─────────────────────────

/// 行高=max(帧高链值, 2.0/全局 Y 缩放)（FUN_6f0da630 写站 ctx+0x1c）。
#[test]
fn line_height_floor_two_over_y_scale() {
    assert_eq!(markup_line_height(16.0, 1.0), 16.0, "帧高 16 足大直取");
    assert_eq!(markup_line_height(1.0, 1.0), 2.0, "下限 2.0/缩放");
    assert_eq!(markup_line_height(3.0, 0.5), 4.0, "2.0/0.5=4 下限胜出");
    assert_eq!(markup_line_height(12.0, 0.5), 12.0, "帧高仍胜 2/缩放");
}

/// line_metrics 四件：行高/行距(槽66 恒 0)/行进=行距+行高/首行基线=−行高。
#[cfg(feature = "fontraster")]
#[test]
fn line_metrics_four_fields() {
    let m = war3::font::raster::line_metrics(16.0, 1.0);
    assert_eq!(m.line_height, 16.0);
    assert_eq!(m.line_spacing, 0.0, "行距 ctx+0x6c 槽66 路径恒 0");
    assert_eq!(m.line_advance, 16.0, "行进=行距+行高");
    assert_eq!(m.first_baseline, -16.0, "首行基线=−行高（y-up）");
    // 总高 FUN_6f0db0c0=(行−1)×+0x6c+行×+0x1c。
    assert_eq!(m.total_height(0), 0.0);
    assert_eq!(m.total_height(1), 16.0);
    assert_eq!(m.total_height(3), 48.0);
    let m2 = war3::font::raster::line_metrics(1.0, 1.0);
    assert_eq!(m2.line_height, 2.0, "下限生效");
    assert_eq!(m2.total_height(2), 4.0);
}

/// FIXEDCOLOR/FIXEDSIZE 旗标谓词（E-0224 事实③③ 引擎位 8/4；链 0x10→0x400→8、
/// 0x8→0x200→4——E-0188 ⑥ 两级位表）。
#[test]
fn fixedcolor_fixedsize_predicates() {
    let fc = fontflags_flag("FIXEDCOLOR").expect("八名表");
    let fs = fontflags_flag("FIXEDSIZE").expect("八名表");
    assert_eq!(fc, 0x10);
    assert_eq!(fs, 0x8);
    assert!(markup_fixedcolor(fc));
    assert!(markup_fixedsize(fs));
    assert!(!markup_fixedcolor(fs));
    assert!(!markup_fixedsize(fc));
    assert!(!markup_fixedcolor(0));
}

// ─────────────────────────
// ② 顶点色链（E-0224 事实③：|c RGB+基色 alpha / FIXEDCOLOR 惰性）
// ─────────────────────────

/// 走查收集（行序→字符/色/宽）。
fn collect_rows(
    text: &str,
    flags: u32,
    base: [f32; 4],
    max_width: f32,
    advance_of: &mut dyn FnMut(char) -> f32,
) -> Vec<(Vec<char>, Vec<[f32; 4]>, f32)> {
    let mut rows = Vec::new();
    {
        let mut on_row = |row: &MarkupRow| {
            rows.push((
                row.chars.iter().map(|c| c.ch).collect(),
                row.chars.iter().map(|c| c.color).collect(),
                row.width,
            ));
        };
        markup_walk(text, flags, base, max_width, advance_of, &mut on_row);
    }
    rows
}

/// |c 顶点色=新 RGB+alpha 恒基色 ctx+0x2f（E-0224 事实③ CONCAT13 覆写——基色
/// alpha 0.5 时染色字符 alpha 仍 0.5；E-0111「解析层恒 ff」为解析面）。
#[test]
fn vertex_color_alpha_takes_base() {
    let base = [1.0, 1.0, 1.0, 0.5];
    let mut advance = |_: char| 10.0f32;
    let rows = collect_rows("|CFFFED312ab", 0, base, f32::INFINITY, &mut advance);
    assert_eq!(rows.len(), 1);
    let want = [254.0 / 255.0, 211.0 / 255.0, 18.0 / 255.0, 0.5];
    assert_eq!(rows[0].1, vec![want; 2], "RGB=|c 值、alpha=基色 0.5");
    // |r 复位=基色原样（含基色 alpha）。
    let rows = collect_rows("|CFF0000FFa|Rb", 0, base, f32::INFINITY, &mut advance);
    assert_eq!(rows[0].1[0], [0.0, 0.0, 1.0, 0.5]);
    assert_eq!(rows[0].1[1], base);
}

/// FIXEDCOLOR（引擎位 8）：|c/|r 惰性、全行恒基色（发射前基色预填全部页
/// 色数组——FUN_6f0da870 &8 门）。
#[test]
fn fixedcolor_makes_markup_inert() {
    let fc = fontflags_flag("FIXEDCOLOR").expect("八名表");
    let mut advance = |_: char| 10.0f32;
    let rows = collect_rows("|CFF0000FFa|r b", fc, WHITE, f32::INFINITY, &mut advance);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].1, vec![WHITE; 3], "FIXEDCOLOR 全行恒基色");
}

// ─────────────────────────
// ③ 断点偏好（E-0224 事实④：词首站回退/NOWRAP 门禁/硬切含首超字符/站后吞除/
//    尾随空白裁/站0空行）
// ─────────────────────────

/// 词首站回退（E-0224 事实④ 原文规则）：首超于词中（预算尾非空白）∧ 见过字面
/// 0x20 ∧ ¬NOWRAP → 行=站前缀、续行自词首（站起 ws 串吞除+基色重放）。
#[test]
fn word_start_station_fallback() {
    let mut advance = |_: char| 10.0f32;
    // 首超于 'd'（40+10>45）：预算 "ab cd" 尾非空白 → 回退站（' '@2）→
    // 行0 "ab"、行1 "cdef"。
    let rows = collect_rows("ab cdef", 0, WHITE, 45.0, &mut advance);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0, vec!['a', 'b']);
    assert_eq!(rows[0].2, 20.0);
    assert_eq!(rows[1].0, vec!['c', 'd', 'e', 'f']);
    assert_eq!(rows[1].2, 40.0);

    // 回退续行色态自基色重放（E-0224 事实③ 行重启）：|c 段跨回退点。
    let rows = collect_rows("|CFF00FF00ab cdef", 0, WHITE, 45.0, &mut advance);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].1, vec![[0.0, 1.0, 0.0, 1.0]; 2], "行0 染色");
    assert_eq!(rows[1].1, vec![WHITE; 4], "回退续行基色重放");
}

/// NOWRAP 复合位 0x40 门禁回退（E-0224 事实④：门置位→当前站硬切，预算含首超
/// 字符并入行）+单行即止（E-0111 ④）。
#[test]
fn nowrap_gate_blocks_fallback_hard_cut_includes_overflow_char() {
    let mut advance = |_: char| 10.0f32;
    let nw = fontflags_flag("NOWRAP").expect("八名表");
    let rows = collect_rows("ab cdef", nw, WHITE, 45.0, &mut advance);
    assert_eq!(rows.len(), 1, "NOWRAP 单行即止");
    assert_eq!(rows[0].0, vec!['a', 'b', ' ', 'c', 'd'], "硬切含首超 'd'");
    assert_eq!(rows[0].2, 50.0, "行宽可超 max 至多一字符步进");

    // 无空白（bVar3 假）硬切同含首超字符（db5c0 非 CJK 顶部推进零回退）。
    let rows = collect_rows("abc", 0, WHITE, 25.0, &mut advance);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, vec!['a', 'b', 'c']);
    assert_eq!(rows[0].2, 30.0);

    // 预算尾为空白（首超落 ws 字符）：回退门关（iswspace(local_c)≠0）→硬切
    // +尾随空白裁+续行行首空白前瞻吞除（双空格全吞）。
    let rows = collect_rows("ab cd  ef", 0, WHITE, 52.0, &mut advance);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0, vec!['a', 'b', ' ', 'c', 'd'], "尾随空白裁");
    assert_eq!(rows[0].2, 50.0);
    assert_eq!(rows[1].0, vec!['e', 'f'], "行首双空格前瞻吞除");
}

/// 站=0（行首即词首）：回退产空行（FUN_6f0d8e40 返 local_20=0——d6e10 零
/// 长行、d7e30 空行计行进）。
#[test]
fn station_zero_emits_empty_row() {
    let mut advance = |_: char| 10.0f32;
    let rows = collect_rows(" abcd", 0, WHITE, 35.0, &mut advance);
    assert_eq!(rows.len(), 2);
    assert!(rows[0].0.is_empty(), "站 0 前缀=空行");
    assert_eq!(rows[0].2, 0.0);
    assert_eq!(
        rows[1].0,
        vec!['a', 'b', 'c', 'd'],
        "续行自词首（吞行首空白）"
    );
    assert_eq!(rows[1].2, 40.0, "硬切含首超 'd'");
}

/// 断行行尾随空白裁（FUN_6f0d8d80）作用于显式断行行；末行（整串恰容）不裁。
#[test]
fn trailing_ws_trim_on_broken_lines_only() {
    let mut advance = |_: char| 10.0f32;
    // 显式断行行：尾随空白裁。
    let rows = collect_rows("ab \ncd", 0, WHITE, f32::INFINITY, &mut advance);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0, vec!['a', 'b'], "\\n 行尾随空白裁");
    assert_eq!(rows[0].2, 20.0);
    assert_eq!(rows[1].0, vec!['c', 'd']);
    // 末行不裁（d6e10 整串恰容分支无 d8e40/d8d80）。
    let rows = collect_rows("ab ", 0, WHITE, f32::INFINITY, &mut advance);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, vec!['a', 'b', ' '], "末行尾随空白保留");
    assert_eq!(rows[0].2, 30.0);
}

/// 解析器回拨面（MarkupParser::seek/byte_pos——词首站回退的续行重解析位）。
#[test]
fn parser_seek_rewind_face() {
    use war3::font::{MarkupParser, MarkupToken};
    let mut p = MarkupParser::new("ab cdef");
    let mut n = 0;
    loop {
        let (t, c) = p.next_token(false, false);
        n += c;
        if t == MarkupToken::Char('b') {
            break;
        }
    }
    assert_eq!(p.byte_pos(), 2);
    p.seek(3); // 拨至 'c'（词首）。
    assert_eq!(p.next_token(false, false), (MarkupToken::Char('c'), 1));
    assert_eq!(n, 2);
}

// ─────────────────────────
// ④ UV 对写形状（E-0224 事实③：四域两两对写四角）
// ─────────────────────────

/// 四域原生序 {+0x48,+0x4c,+0x50,+0x54} → DrawQuad.uv：+0x4c/+0x54=u 域对
/// 角{0,3}/{1,2}、+0x50/+0x48=v 域对角{0,1}/{2,3}（FUN_6f0da870 UV 装配段
/// 逐槽位：c0=(+0x4c,+0x50) c1=(+0x54,+0x50) c2=(+0x54,+0x48) c3=(+0x4c,+0x48)）。
#[test]
fn uv_four_domain_pairing() {
    // 可分辨占位值：d48=0.30 d4c=0.10 d50=0.80 d54=0.60。
    let d = [0.30, 0.10, 0.80, 0.60];
    let uv = glyph_uv_e0224(d);
    // DrawQuad.uv 角序（FramePipeline corners）：c0=(uv0,uv1) c1=(uv2,uv1)
    // c2=(uv2,uv3) c3=(uv0,uv3)。
    assert_eq!(uv, [0.10, 0.80, 0.60, 0.30]);
    // 角0=(+0x4c,+0x50)、角1=(+0x54,+0x50)、角2=(+0x54,+0x48)、角3=(+0x4c,+0x48)。
    let (c0, c1) = ((uv[0], uv[1]), (uv[2], uv[1]));
    let (c2, c3) = ((uv[2], uv[3]), (uv[0], uv[3]));
    assert_eq!(c0, (0.10, 0.80));
    assert_eq!(c1, (0.60, 0.80));
    assert_eq!(c2, (0.60, 0.30));
    assert_eq!(c3, (0.10, 0.30));
    // 两两对：{0,3} 共 u 域 +0x4c、{1,2} 共 +0x54、{0,1} 共 v 域 +0x50、
    // {2,3} 共 +0x48（无逐角独立 UV）。
    assert_eq!(c0.0, c3.0);
    assert_eq!(c1.0, c2.0);
    assert_eq!(c0.1, c1.1);
    assert_eq!(c2.1, c3.1);
}

// ─────────────────────────
// ⑤ x 推进等价形（E-0224 事实③：(间距项+对步进)×缩放+非斜体截断折整——
//    「半元舍入」读法 2026-11-15 字体度量刀按 0x6f9517c0 表字节勘误，见
//    glyph_advance_e0224 档注）
// ─────────────────────────

#[test]
fn glyph_advance_formula() {
    // 间距 0、缩放 1：非斜体 finalize=(float)(int) 截断折整（10.4→10、
    // 10.6→10；原版缓存 +0x28 域=int 的推进位对合形）。
    assert_eq!(glyph_advance_e0224(10.4, 16.0, 0.0, 0, 1.0, true), 10.0);
    assert_eq!(glyph_advance_e0224(10.6, 16.0, 0.0, 0, 1.0, true), 10.0);
    // half_round=false（斜体 0x80 门）：不折整。
    assert_eq!(glyph_advance_e0224(10.4, 16.0, 0.0, 0, 1.0, false), 10.4);
    // 间距项：((像素高+0.0 表项)×间距) 截断 ×序数（16×0.5=8→8）：
    // 序数 1 → 8、序数 2 → 16。
    assert_eq!(glyph_advance_e0224(10.0, 16.0, 0.5, 1, 1.0, true), 18.0);
    assert_eq!(glyph_advance_e0224(10.0, 16.0, 0.5, 2, 1.0, true), 26.0);
    // 序数 0：间距项 0。
    assert_eq!(glyph_advance_e0224(10.0, 16.0, 0.5, 0, 1.0, true), 10.0);
    // 缩放（布局带内恒 1——参数承载面）。
    assert_eq!(glyph_advance_e0224(10.0, 16.0, 0.0, 0, 2.0, true), 20.0);
}

// ─────────────────────────
// ⑥ 每 quad 6 索引模板（E-0224 事实③：FUN_6f0d9180）
// ─────────────────────────

#[test]
fn quad_index_template() {
    assert_eq!(GLYPH_QUAD_INDEX_TEMPLATE_E0224, [0, 1, 2, 0, 2, 3]);
    assert_eq!(glyph_quad_indices_e0224(0), [0, 1, 2, 0, 2, 3]);
    // 基=quad×4（sVar2=(short)(i×4) 顶点基步进）。
    assert_eq!(glyph_quad_indices_e0224(2), [8, 9, 10, 8, 10, 11]);
    assert_eq!(glyph_quad_indices_e0224(3), [12, 13, 14, 12, 14, 15]);
}

// ─────────────────────────
// ⑦ 槽装配（glyph_quad_from_slot_e0224）
// ─────────────────────────

#[test]
fn glyph_quad_assembly_from_slot() {
    let slot = GlyphEmitSlot {
        uv_domains: [0.30, 0.10, 0.80, 0.60],
        texture: 7,
        dst: [2.0, 3.0, 10.0, 15.0], // 相对基线原点偏置+尺寸。
    };
    let q = glyph_quad_from_slot_e0224(&slot, [100.0, 50.0], WHITE);
    assert_eq!(q.dst, [102.0, 53.0, 110.0, 65.0], "dst=槽偏置随笔位平移");
    assert_eq!(q.uv, [0.10, 0.80, 0.60, 0.30], "UV=四域对写");
    assert_eq!(q.texture, 7);
    assert_eq!(q.color, WHITE);
    assert_eq!(q.frame_alpha, 1.0);
    assert_eq!(q.z, None);
}

// ─────────────────────────
// ⑧ text_markup_quads_e0224 端到端（行进缺省接线+推进细化+槽发射/回退）
// ─────────────────────────

/// 槽 provider（glyph_emit_slot 面）。
struct SlotGlyphs {
    adv: f32,
    slot: Option<GlyphEmitSlot>,
}

impl GlyphProvider for SlotGlyphs {
    fn advance(&self, _size: u16, _ch: char) -> Option<f32> {
        Some(self.adv)
    }
    fn glyph_quads(&self, _text: &str, _size: u16, _base_rect: [f32; 4]) -> Vec<DrawQuad> {
        Vec::new()
    }
    fn glyph_quad(
        &self,
        _size: u16,
        _ch: char,
        origin: [f32; 2],
        color: [f32; 4],
    ) -> Option<DrawQuad> {
        Some(DrawQuad {
            dst: [origin[0], origin[1], origin[0] + 8.0, origin[1] + 12.0],
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: 0,
            color,
            frame_alpha: 1.0,
            z: None,
        })
    }
    fn glyph_emit_slot(&self, _size: u16, _ch: char) -> Option<GlyphEmitSlot> {
        self.slot
    }
}

/// 行进缺省（E-0224 事实①）：line_advance=max(帧高链值,2.0/全局 Y 缩放)；槽发射
/// （UV 对写/纹理下标）；推进截断折整（provider 10.4→10）。
#[test]
fn e0224_entry_default_advance_and_slot_emission() {
    let provider = SlotGlyphs {
        adv: 10.4,
        slot: Some(GlyphEmitSlot {
            uv_domains: [0.30, 0.10, 0.80, 0.60],
            texture: 3,
            dst: [1.0, -12.0, 9.0, 0.0], // 8×12 字形窗，基线上 12。
        }),
    };
    let quads = text_markup_quads_e0224(
        "ab\ncd",
        16,
        0,
        war3::font::MarkupAlign::Left,
        f32::INFINITY,
        WHITE,
        [100.0, 50.0],
        16.0, // 帧高链值。
        1.0,  // 全局 Y 缩放。
        &provider,
    );
    assert_eq!(quads.len(), 4);
    // 推进细化：10.4→10（非斜体截断折整）；行0 a@0 b@10、行1 c@0 d@10。
    assert_eq!(
        quads[0].dst,
        [101.0, 38.0, 109.0, 50.0],
        "a@行0（槽偏置+笔位）"
    );
    assert_eq!(
        quads[1].dst,
        [111.0, 38.0, 119.0, 50.0],
        "b@行0 笔位+10（舍入后）"
    );
    // 行进缺省=行高=max(16,2.0/1.0)=16：行1 基线 y=50+16=66。
    assert_eq!(
        quads[2].dst,
        [101.0, 54.0, 109.0, 66.0],
        "c@行1（+16 行进）"
    );
    assert_eq!(quads[3].dst, [111.0, 54.0, 119.0, 66.0]);
    assert_eq!(quads[0].uv, [0.10, 0.80, 0.60, 0.30], "槽 UV 对写");
    assert_eq!(quads[0].texture, 3);

    // 下限胜出：帧高 1、缩放 1 → 行进=2.0/1.0=2。
    let quads = text_markup_quads_e0224(
        "ab\ncd",
        16,
        0,
        war3::font::MarkupAlign::Left,
        f32::INFINITY,
        WHITE,
        [0.0, 0.0],
        1.0,
        1.0,
        &provider,
    );
    assert_eq!(quads[2].dst[1], -12.0 + 2.0, "行1 基线=0+行进 2（下限）");
}

/// 槽缺席回退 glyph_quad 简单面（线二既有——provider 只实现旧面仍可用）。
#[test]
fn e0224_entry_falls_back_to_glyph_quad() {
    let provider = SlotGlyphs {
        adv: 10.0,
        slot: None,
    };
    let quads = text_markup_quads_e0224(
        "ab",
        16,
        0,
        war3::font::MarkupAlign::Left,
        f32::INFINITY,
        WHITE,
        [0.0, 0.0],
        16.0,
        1.0,
        &provider,
    );
    assert_eq!(quads.len(), 2);
    assert_eq!(quads[0].uv, [0.0, 0.0, 1.0, 1.0], "回退简单面 UV");
    assert_eq!(quads[0].dst, [0.0, 0.0, 8.0, 12.0]);
}

/// 间距显式覆写（text_markup_quads_e0224_sized，E-0224 事实② CTextFrame+0x218
/// 路径）：序数感知间距项进笔位（截断折整含间距）。
#[test]
fn e0224_entry_char_spacing_override() {
    let provider = SlotGlyphs {
        adv: 10.0,
        slot: None,
    };
    let quads = text_markup_quads_e0224_sized(
        "ab",
        16,
        0,
        war3::font::MarkupAlign::Left,
        f32::INFINITY,
        WHITE,
        [0.0, 0.0],
        16.0,
        1.0,
        0.5, // 间距 0.5：项=((16+0.5)×0.5)取整=8/字符序数。
        &provider,
    );
    assert_eq!(quads.len(), 2);
    assert_eq!(quads[0].dst[0], 0.0, "a 序数 0：间距项 0");
    assert_eq!(quads[1].dst[0], 10.0, "b 笔位=a 推进 10（a 序数 0）");
    // 断行测宽同用细化推进（E-0224 事实④ 编排：测宽/推进同对步进源）："a c"
    // max 27：a(序0,推10)、' '(序1,推18)——10+18=28>27 首超于 ' '（预算尾
    // ws→回退门关）→硬切含 ' '→尾随空白裁→行0="a"；行首空白吞除→行1="c"。
    let quads = text_markup_quads_e0224_sized(
        "a c",
        16,
        0,
        war3::font::MarkupAlign::Left,
        27.0,
        WHITE,
        [0.0, 0.0],
        16.0,
        1.0,
        0.5,
        &provider,
    );
    assert_eq!(quads.len(), 2, "硬切含首超 ' ' + 空白吞除");
    assert_eq!(quads[0].dst[0], 0.0, "行0 'a'（尾随空白裁后）");
    assert_eq!(quads[1].dst[0], 0.0, "行1 'c' 行首笔位回 0");
    assert_eq!(quads[1].dst[1], 16.0, "行1 基线=+行进 16");
}

// ─────────────────────────
// ⑨ 对齐锚 + 字号像素链（2026-11-15 字体度量刀：E-0224 事实① FUN_6f0db0c0
//    体锚公式 / 事实② FUN_6f0e1200 体字号链——体均在库 e0224a raw）
// ─────────────────────────

/// 对齐锚三支公式（db0c0 体）：水平锚=左沿/中点/右沿；垂直首基线
/// Top=T+行进 / Middle=T+(H−总高)/2+行进 / Bottom=T+H−总高+行进
/// （总高=行数×行进；Bottom 末行基线=底沿、Middle 块心=矩形心）。
#[test]
fn text_anchor_formulas() {
    use war3::font::MarkupAlign::{Center, Left, Right};
    let rect = [10.0, 20.0, 110.0, 60.0]; // l,t,r,b：100×40。
                                          // 水平锚（db0c0 ctx+0x68 支：0=x0、1=x0+宽×0.5、2=x0+宽）。
    assert_eq!(
        text_anchor_e0224(Left, MarkupVAlign::Top, rect, 16.0, 1)[0],
        10.0
    );
    assert_eq!(
        text_anchor_e0224(Center, MarkupVAlign::Top, rect, 16.0, 1)[0],
        60.0
    );
    assert_eq!(
        text_anchor_e0224(Right, MarkupVAlign::Top, rect, 16.0, 1)[0],
        110.0
    );
    // 垂直首基线（y-down 等价形；行进 16、单行总高=16）。
    let fbl = |v| text_anchor_e0224(Left, v, rect, 16.0, 1)[1];
    assert_eq!(fbl(MarkupVAlign::Top), 20.0 + 16.0, "Top=T+行进");
    assert_eq!(
        fbl(MarkupVAlign::Middle),
        20.0 + (40.0 - 16.0) * 0.5 + 16.0,
        "Middle=T+(H−总高)/2+行进"
    );
    assert_eq!(
        fbl(MarkupVAlign::Bottom),
        20.0 + 40.0 - 16.0 + 16.0,
        "Bottom=T+H−总高+行进"
    );
    // 两行（总高=32）：Bottom 末行基线=矩形底沿；Middle 块跨=[首基线−行高,
    // 末基线]（引擎块计费 origin..origin−总高的 y-down 像）——中点=矩形中心。
    let [_, b2] = text_anchor_e0224(Left, MarkupVAlign::Bottom, rect, 16.0, 2);
    assert_eq!(b2 + 16.0, 60.0, "末行基线=底沿（块底贴底）");
    let [_, m2] = text_anchor_e0224(Left, MarkupVAlign::Middle, rect, 16.0, 2);
    assert_eq!(((m2 - 16.0) + (m2 + 16.0)) * 0.5, 40.0, "块中心=矩形中心");
}

/// 字号像素链（e1200 体）：请求→max(…,2.0/Y缩放)→round→min(…,32)。
#[test]
fn font_pixel_height_chain_floor_and_cap() {
    // 常规档：语料 StandardButtonTextTemplate 0.013×800=10.4 → 10。
    assert_eq!(font_pixel_height_e0224(10.4, 1.0), 10);
    // 下限胜出（+0x1c0=max(请求,2.0/缩放)）。
    assert_eq!(font_pixel_height_e0224(0.8, 1.0), 2);
    assert_eq!(font_pixel_height_e0224(1.0, 0.5), 4, "2.0/0.5=4 下限");
    assert_eq!(font_pixel_height_e0224(3.0, 0.5), 4);
    // 钳 32（+0xa4=min(round,0x20)）。
    assert_eq!(font_pixel_height_e0224(40.0, 1.0), 32);
    assert_eq!(font_pixel_height_e0224(31.6, 1.0), 32, "round 31.6→32");
    assert_eq!(font_pixel_height_e0224(32.4, 1.0), 32);
}

/// anchored 发射：JustV 三支首基线 + JustH 中锚行位（槽发射面端到端——
/// SlotGlyphs 8×12 槽、advance 10、行高 16）。
#[test]
fn anchored_emit_vertical_and_horizontal_anchor() {
    let provider = SlotGlyphs {
        adv: 10.0,
        slot: Some(GlyphEmitSlot {
            uv_domains: [0.30, 0.10, 0.80, 0.60],
            texture: 3,
            dst: [0.0, -12.0, 8.0, 0.0], // 8×12 字形窗，基线上 12。
        }),
    };
    let rect = [0.0, 0.0, 100.0, 40.0];
    // Middle 单行：首基线=0+(40−16)/2+16=28 → dst 顶=28−12=16。
    let quads = text_markup_quads_e0224_anchored(
        "ab",
        16,
        0,
        war3::font::MarkupAlign::Left,
        MarkupVAlign::Middle,
        f32::INFINITY,
        WHITE,
        rect,
        16.0,
        1.0,
        0.0,
        &provider,
    );
    assert_eq!(quads.len(), 2);
    assert_eq!(quads[0].dst[1], 16.0, "Middle 首基线 28（dst 顶=−轴承 12）");
    assert_eq!(quads[1].dst[1], 16.0);
    // Bottom 两行：首基线=40−32+16=24、末行基线=40（底沿）。
    let quads = text_markup_quads_e0224_anchored(
        "ab\ncd",
        16,
        0,
        war3::font::MarkupAlign::Left,
        MarkupVAlign::Bottom,
        f32::INFINITY,
        WHITE,
        rect,
        16.0,
        1.0,
        0.0,
        &provider,
    );
    assert_eq!(quads.len(), 4);
    assert_eq!(quads[0].dst[1], 24.0 - 12.0, "Bottom 首基线 24");
    assert_eq!(quads[2].dst[1], 40.0 - 12.0, "末行基线=底沿 40");
    // Center 水平锚=中点 50：行宽 20（advance 10×2）→ 笔位 40/50。
    let quads = text_markup_quads_e0224_anchored(
        "ab",
        16,
        0,
        war3::font::MarkupAlign::Center,
        MarkupVAlign::Top,
        f32::INFINITY,
        WHITE,
        rect,
        16.0,
        1.0,
        0.0,
        &provider,
    );
    assert_eq!(quads[0].dst[0], 50.0 - 10.0, "行首=锚 50−宽/2");
    assert_eq!(quads[1].dst[0], 50.0, "行末字符=锚+宽/2");
    assert_eq!(quads[0].dst[1], 16.0 - 12.0, "Top 首基线=T+行进 16");
}

// ─────────────────────────
// ⑩ fontraster 门内真档 crosscheck（循 font_markup_e0111.rs 先例；语料缺失
//    skip-with-reason；无新增绝对像素锚——双实例对跑等值）
// ─────────────────────────

#[cfg(feature = "fontraster")]
const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

#[cfg(feature = "fontraster")]
/// `Fonts\FRIZQT__.TTF` 真档锚（E-0105 双实现互证值）。
const FRIZQT_LEN: usize = 62_316;
#[cfg(feature = "fontraster")]
const FRIZQT_SHA256: &str = "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c";

#[cfg(feature = "fontraster")]
fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

#[cfg(feature = "fontraster")]
fn frizqt_from_mpq() -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join("war3.mpq");
    if !path.exists() {
        eprintln!("SKIP: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = match Archive::open(&path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("SKIP: war3.mpq open failed: {e}");
            return None;
        }
    };
    let data = match arch.read_file(&crypt, b"Fonts\\FRIZQT__.TTF") {
        Ok(d) => d,
        Err(e) => {
            eprintln!("SKIP: Fonts\\FRIZQT__.TTF extract failed: {e}");
            return None;
        }
    };
    assert_eq!(data.len(), FRIZQT_LEN, "FRIZQT__.TTF 解出长度（E-0105 锚）");
    assert_eq!(
        hex(&sha256(&data)),
        FRIZQT_SHA256,
        "FRIZQT__.TTF SHA-256（E-0105 双实现互证值）"
    );
    Some(data)
}

#[cfg(feature = "fontraster")]
/// 真档 GlyphProvider 包装（advance=真栅格缓存经 RefCell——trait advance 取
/// &self 而缓存 miss 需 &mut；槽/简单面=占位 quad——本 crosscheck 锚定推进
/// 细化+行进缺省+新断行，非 UV）。
struct RealCacheGlyphs<'a> {
    cache: &'a std::cell::RefCell<war3::font::raster::GlyphCache<'static>>,
}

#[cfg(feature = "fontraster")]
impl GlyphProvider for RealCacheGlyphs<'_> {
    fn advance(&self, size: u16, ch: char) -> Option<f32> {
        self.cache
            .borrow_mut()
            .get_or_render(size, ch)
            .ok()
            .map(|e| e.advance)
    }
    fn glyph_quads(&self, _text: &str, _size: u16, _base_rect: [f32; 4]) -> Vec<DrawQuad> {
        Vec::new()
    }
    fn glyph_quad(
        &self,
        _size: u16,
        _ch: char,
        origin: [f32; 2],
        color: [f32; 4],
    ) -> Option<DrawQuad> {
        Some(DrawQuad {
            dst: [origin[0], origin[1], origin[0] + 1.0, origin[1] + 1.0],
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: 0,
            color,
            frame_alpha: 1.0,
            z: None,
        })
    }
}

/// 真档：推进截断折整（FT float→整步进）+行进缺省 16+新断行（词首站回退）
/// +双实例对跑等值。
#[cfg(feature = "fontraster")]
#[test]
fn raster_e0224_entry_real_font_crosscheck() {
    let ttf = match frizqt_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let lib = Box::leak(Box::new(
        war3::font::raster::FreetypeLibrary::init().expect("FT_Init_FreeType"),
    ));
    let cache = std::cell::RefCell::new(war3::font::raster::GlyphCache::new(
        lib.new_memory_face(ttf.clone())
            .expect("FT_New_Memory_Face"),
    ));
    let provider = RealCacheGlyphs { cache: &cache };

    // 多行：行进缺省=行高 16（帧高 16/缩放 1）。
    let n = "Warcraft III".chars().count();
    let quads = text_markup_quads_e0224(
        "Warcraft III|nWarcraft III",
        16,
        0,
        war3::font::MarkupAlign::Left,
        f32::INFINITY,
        WHITE,
        [0.0, 0.0],
        16.0,
        1.0,
        &provider,
    );
    assert_eq!(quads.len(), n * 2);
    assert_eq!(
        quads[n].dst[1], 16.0,
        "行1 基线=+行进 16（E-0224 事实① 缺省）"
    );
    assert_eq!(quads[n].dst[0], 0.0, "行1 行首笔位回 0");
    // 推进截断折整：行内笔位=整数累计（glyph_advance_e0224 (float)(int)）。
    assert!(
        quads.iter().all(|q| q.dst[0] == q.dst[0].round()),
        "笔位恒整（截断折整推进累计）"
    );

    // 词首站回退（真档推进确定性例，同 font_markup_e0111 ② 形）。
    let adv_i = cache
        .borrow_mut()
        .get_or_render(16, 'I')
        .expect("I")
        .advance;
    let wc_width: f32 = "Warcraft "
        .chars()
        .map(|c| cache.borrow_mut().get_or_render(16, c).expect("wc").advance)
        .sum();
    let quads = text_markup_quads_e0224(
        "Warcraft III",
        16,
        0,
        war3::font::MarkupAlign::Left,
        wc_width + adv_i * 2.5,
        WHITE,
        [0.0, 0.0],
        16.0,
        1.0,
        &provider,
    );
    assert_eq!(
        quads.len(),
        "WarcraftIII".chars().count(),
        "回退裁去站起空格"
    );
    assert_eq!(quads[8].dst[1], 16.0, "III@行1（词首站回退）");
    assert_eq!(quads[8].dst[0], 0.0, "行1 词首笔位回 0");

    // 双实例对跑等值（无新增绝对锚纪律）。
    let cache2 = std::cell::RefCell::new(war3::font::raster::GlyphCache::new(
        lib.new_memory_face(ttf).expect("face2"),
    ));
    let provider2 = RealCacheGlyphs { cache: &cache2 };
    let a = text_markup_quads_e0224(
        "Warcraft III|n|CFFFED312go|r",
        16,
        0,
        war3::font::MarkupAlign::Left,
        90.0,
        WHITE,
        [3.0, 7.0],
        16.0,
        1.0,
        &provider,
    );
    let b = text_markup_quads_e0224(
        "Warcraft III|n|CFFFED312go|r",
        16,
        0,
        war3::font::MarkupAlign::Left,
        90.0,
        WHITE,
        [3.0, 7.0],
        16.0,
        1.0,
        &provider2,
    );
    assert_eq!(a, b, "双跑 quad 序逐值同值");
}
