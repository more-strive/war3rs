//! E-0111 修饰文法逐码点解析产品化验收（P1 前端实装班续班·线二 CTextFrame 文本
//! 渲染消费刀，纯消费零新 E-ID）。
//!
//! 证据（全部既有在库，零新取证）：
//! - docs/evidence/e0111.md 增补段 事实①④ + evidence/summaries/
//!   e0111-render-modifiers.txt（断言 198/198 双跑同哈希）：FUN_6f0d8780 五返码
//!   （0=|c 色设〔alpha 恒 ff 无重放〕/1=|r 复位/2=行断/3=|| 转义/4=普通字符）、
//!   畸形 |c 字面回退无吞字、行基色重启不跨行、IGNORECOLORCODES/
//!   IGNORENEWLINES 双旗标字面化（裸 \n 不受门控）、行首换行吞除、NOWRAP
//!   单行即止、FontFlags 两级位重映射链。
//! - E-0188 ⑥：FONTFLAGS_TO_ENGINE/ENGINE_TO_LAYOUT 两级位表（font.rs 既档）。
//! - E-0125 第二源对合：聊天色码格式串 `|CFFFED312%s:|R %s`（glue::cases::
//!   CHAT_COLOR_FORMAT 消费实录，tests/glue_cases_e0144.rs 同锚）。
//! - E-0217：缓存键/advance float/对齐 this+0x68 三态/断行形；E-0150 真档链。
//!
//! 分档：①②③⑤ 无门（默认档可跑——解析器在 font.rs 无门追加段、发射面在
//! render 门〔默认开〕）；⑥ 真档栅格面 `#[cfg(feature = "fontraster")]` 门内
//! （循 tests/fontraster_e0217.rs 先例：语料缺失显式 skip-with-reason；新锚
//! 双跑同值纪律——本刀行宽/行序锚走双实例对跑等值断言，不新增绝对像素锚）。
//!
//! 行高/行进未决沿留：FUN_6f0d0310 体未取证——行断产结构化行序，行进值由
//! 消费方显式供给（text_markup_quads line_advance 入参），本测试不假设其值。

// common（sha256）仅真档栅格段消费——模块整体随 fontraster 门编译，默认档
// 不引入（免 dead_code 警告噪音）。
#[cfg(feature = "fontraster")]
mod common;

#[cfg(feature = "fontraster")]
use common::sha256;
use war3::font::{
    fontflags_flag, markup_disables, markup_nowrap, markup_walk, unpack_markup_color, MarkupAlign,
    MarkupParser, MarkupToken, ENGINE_TO_LAYOUT, FONTFLAGS_TO_ENGINE,
};
use war3::glue::cases::CHAT_COLOR_FORMAT;
use war3::render::{text_markup_quads, DrawQuad, GlyphProvider, NoGlyphs};

#[cfg(feature = "fontraster")]
use std::path::Path;
#[cfg(feature = "fontraster")]
use war3::mpq::{crypt::CryptTable, Archive};

const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

// ─────────────────────────
// ① 解析器五返码逐例（FUN_6f0d8780 转录）
// ─────────────────────────

/// 返码 4 普通字符/串尾；UTF-8 码点消耗。
#[test]
fn parser_return4_char_and_utf8() {
    let mut p = MarkupParser::new("");
    assert_eq!(p.next_token(false, false), (MarkupToken::End, 0));

    let mut p = MarkupParser::new("A");
    assert_eq!(p.next_token(false, false), (MarkupToken::Char('A'), 1));
    assert_eq!(p.next_token(false, false), (MarkupToken::End, 0));

    // UTF-8 码点（FUN_6f0501a0）：消耗=码点字节数。
    let mut p = MarkupParser::new("é中");
    assert_eq!(p.next_token(false, false), (MarkupToken::Char('é'), 2));
    assert_eq!(p.next_token(false, false), (MarkupToken::Char('中'), 3));
}

/// 返码 2 行断：裸 \n、\r、\r\n（计一次消耗 2）、|n/|N。
#[test]
fn parser_return2_line_breaks() {
    for (text, consumed) in [("\n", 1), ("\r", 1), ("\r\n", 2), ("|n", 2), ("|N", 2)] {
        let mut p = MarkupParser::new(text);
        let (tok, n) = p.next_token(false, false);
        assert_eq!(tok, MarkupToken::LineBreak, "text={text:?} 应返行断");
        assert_eq!(n, consumed, "text={text:?} 消耗计数（EDX 出参）");
    }
    // \n\r = 两次行断（\r 只吞后随 \n）。
    let mut p = MarkupParser::new("\n\r");
    assert_eq!(p.next_token(false, false), (MarkupToken::LineBreak, 1));
    assert_eq!(p.next_token(false, false), (MarkupToken::LineBreak, 1));
}

/// 返码 0 色设：|C<8hex>（10 消耗）、alpha 首对校验后弃用恒 ff；语料两形态
/// （|C 大写 177 处主流 + |c 小写 4 处）同语义。
#[test]
fn parser_return0_color_set() {
    // E-0125 第二源对合字面（NetworkStrings 聊天行格式串同值）。
    let mut p = MarkupParser::new("|CFFFED312X");
    assert_eq!(
        p.next_token(false, false),
        (MarkupToken::ColorSet(0xFFFED312), 10)
    );
    assert_eq!(p.next_token(false, false), (MarkupToken::Char('X'), 1));

    // alpha 首对 00 同样校验通过但弃用——打包恒 0xFFRRGGBB（E-0111 增补段）。
    let mut p = MarkupParser::new("|C00FED312");
    assert_eq!(
        p.next_token(false, false),
        (MarkupToken::ColorSet(0xFFFED312), 10)
    );

    // 语料 GlobalStrings:456 小写形 `|cffffffffS|r`。
    let mut p = MarkupParser::new("|cffffffffS|r");
    assert_eq!(
        p.next_token(false, false),
        (MarkupToken::ColorSet(0xFFFFFFFF), 10)
    );
    assert_eq!(p.next_token(false, false), (MarkupToken::Char('S'), 1));
    assert_eq!(p.next_token(false, false), (MarkupToken::ColorReset, 2));

    // 打包色 → 顶点色（alpha=1.0；E-0111 解析层 alpha 恒 ff 无重放）。
    assert_eq!(
        unpack_markup_color(0xFFFED312),
        [254.0 / 255.0, 211.0 / 255.0, 18.0 / 255.0, 1.0]
    );
}

/// 返码 1 色复位 + 返码 3 || 转义。
#[test]
fn parser_return1_reset_and_return3_escape() {
    for text in ["|r", "|R"] {
        let mut p = MarkupParser::new(text);
        assert_eq!(p.next_token(false, false), (MarkupToken::ColorReset, 2));
    }
    // || → 返码 3（产出单字面 '|'、消耗 2）。
    let mut p = MarkupParser::new("||x");
    assert_eq!(p.next_token(false, false), (MarkupToken::Escape, 2));
    assert_eq!(p.next_token(false, false), (MarkupToken::Char('x'), 1));
}

/// 畸形 |c：剩余<10 或 4 对 hex 任一非法 → '|' 字面回退（返码 4、消耗 1），
/// 后续按普通文本重解析无吞字。
#[test]
fn parser_malformed_color_literal_fallback_no_swallow() {
    // 剩余 9 < 10。
    let mut p = MarkupParser::new("|c1234567");
    assert_eq!(p.next_token(false, false), (MarkupToken::Char('|'), 1));
    assert_eq!(
        p.next_token(false, false),
        (MarkupToken::Char('c'), 1),
        "无吞字"
    );
    // hex 非法（G）。
    let mut p = MarkupParser::new("|CFFFED31Gz");
    assert_eq!(p.next_token(false, false), (MarkupToken::Char('|'), 1));
    // 后继全部按普通文本重解析。
    let mut p = MarkupParser::new("|CZZ");
    let mut toks = Vec::new();
    loop {
        let (tok, _) = p.next_token(false, false);
        if tok == MarkupToken::End {
            break;
        }
        toks.push(tok);
    }
    assert_eq!(
        toks,
        vec![
            MarkupToken::Char('|'),
            MarkupToken::Char('C'),
            MarkupToken::Char('Z'),
            MarkupToken::Char('Z')
        ],
        "畸形 |c 无吞字逐字符重解析"
    );
    // 孤 '|'（串尾）。
    let mut p = MarkupParser::new("|");
    assert_eq!(p.next_token(false, false), (MarkupToken::Char('|'), 1));
    // 未知转义后继 '|x'。
    let mut p = MarkupParser::new("|x");
    assert_eq!(p.next_token(false, false), (MarkupToken::Char('|'), 1));
    assert_eq!(p.next_token(false, false), (MarkupToken::Char('x'), 1));
}

/// 双旗标字面化（E-0111 事实②）：IGNORECOLORCODES→|c/|C/|r/|R 字面、
/// IGNORENEWLINES→|n/|N 字面；裸 \n/\r 在转义分派之前判行断、不受门控；
/// 转义分派整门=!(colorDisable && newlineDisable)——双旗标同置连 || 也字面。
#[test]
fn parser_disable_flags_literalization() {
    let cc = true; // IGNORECOLORCODES
                   // |c/|C/|r/|R 全字面（'|' 字面回退消耗 1、后续重解析）。
    for text in ["|cff000011", "|CFF000011", "|r", "|R"] {
        let mut p = MarkupParser::new(text);
        assert_eq!(
            p.next_token(cc, false),
            (MarkupToken::Char('|'), 1),
            "text={text:?}"
        );
    }
    // 色旗标不门控行断：|n 仍行断、裸 \n 仍行断。
    let mut p = MarkupParser::new("|n");
    assert_eq!(p.next_token(cc, false), (MarkupToken::LineBreak, 2));

    let nl = true; // IGNORENEWLINES
    for (text, follow) in [("|n", 'n'), ("|N", 'N')] {
        let mut p = MarkupParser::new(text);
        assert_eq!(
            p.next_token(false, nl),
            (MarkupToken::Char('|'), 1),
            "text={text:?}"
        );
        assert_eq!(
            p.next_token(false, nl),
            (MarkupToken::Char(follow), 1),
            "无吞字"
        );
    }
    // 行断旗标不门控色码：|C 仍色设、裸 \n 仍行断。
    let mut p = MarkupParser::new("|CFF000011");
    assert_eq!(
        p.next_token(false, nl),
        (MarkupToken::ColorSet(0xFF000011), 10)
    );
    let mut p = MarkupParser::new("\n");
    assert_eq!(p.next_token(false, nl), (MarkupToken::LineBreak, 1));

    // 双旗标同置：转义分派整门关闭——|c/|n/|r 乃至 || 全字面。
    for text in ["|cff000011", "|n", "|r", "||"] {
        let mut p = MarkupParser::new(text);
        assert_eq!(
            p.next_token(true, true),
            (MarkupToken::Char('|'), 1),
            "text={text:?}"
        );
    }
    // 单旗标下 || 仍转义（分派门只挡双旗标同置）。
    let mut p = MarkupParser::new("||");
    assert_eq!(p.next_token(true, false), (MarkupToken::Escape, 2));
}

// ─────────────────────────
// ② FontFlags 两级位重映射对表（E-0188 ⑥ 链 × 合成位）
// ─────────────────────────

#[test]
fn fontflags_two_level_chain_to_disables() {
    // 链端对表：FDF 名位 → 引擎位 → 布局合成位（E-0111 事实④：禁色 0x800、
    // 禁行断 0x1000；NOWRAP→布局位 2 单行即止）。
    let chain = |font_bit: u32| -> u32 {
        let mut engine = 0u32;
        for (src, dst) in FONTFLAGS_TO_ENGINE {
            if font_bit & src != 0 {
                engine |= dst;
            }
        }
        let mut layout = 0u32;
        for (src, dst) in ENGINE_TO_LAYOUT {
            if engine & src != 0 {
                layout |= dst;
            }
        }
        layout
    };
    let cc = fontflags_flag("IGNORECOLORCODES").expect("八名表在档");
    let nl = fontflags_flag("IGNORENEWLINES").expect("八名表在档");
    let nw = fontflags_flag("NOWRAP").expect("八名表在档");
    assert_eq!(cc, 0x1000);
    assert_eq!(nl, 0x2000);
    assert_eq!(nw, 0x1);
    assert_eq!(
        chain(cc) & 0x800,
        0x800,
        "IGNORECOLORCODES→禁色合成位 0x800"
    );
    assert_eq!(
        chain(nl) & 0x1000,
        0x1000,
        "IGNORENEWLINES→禁行断合成位 0x1000"
    );
    assert_eq!(chain(nw) & 2, 2, "NOWRAP→布局位 2（单行即止）");

    // markup_disables/markup_nowrap = 同链消费端。
    assert_eq!(markup_disables(0), (false, false));
    assert_eq!(markup_disables(cc), (true, false));
    assert_eq!(markup_disables(nl), (false, true));
    assert_eq!(markup_disables(cc | nl), (true, true));
    assert!(markup_nowrap(nw));
    assert!(!markup_nowrap(0));
    assert!(!markup_nowrap(cc), "色旗标不产生单行即止");
}

/// E-0125 第二源对合：聊天色码格式串全文解析（消费实录串↔文法互证）。
#[test]
fn chat_color_format_e0125_parses_by_e0111_grammar() {
    assert_eq!(CHAT_COLOR_FORMAT, "|CFFFED312%s:|R %s");
    let mut p = MarkupParser::new(CHAT_COLOR_FORMAT);
    let mut toks = Vec::new();
    loop {
        let (tok, _) = p.next_token(false, false);
        if tok == MarkupToken::End {
            break;
        }
        toks.push(tok);
    }
    assert_eq!(
        toks,
        vec![
            MarkupToken::ColorSet(0xFFFED312),
            MarkupToken::Char('%'),
            MarkupToken::Char('s'),
            MarkupToken::Char(':'),
            MarkupToken::ColorReset,
            MarkupToken::Char(' '),
            MarkupToken::Char('%'),
            MarkupToken::Char('s'),
        ],
        "|CFFFED312%s:|R %s 按五返码文法解析（E-0125×E-0111 对合）"
    );
}

// ─────────────────────────
// ③ 行规则走查 + 默认档假 provider quad 发射
// ─────────────────────────

/// 走查收集辅助（闭包作用域化，行序→(字符, 色, 宽) 三元组）。
fn collect_rows(
    text: &str,
    flags: u32,
    base: [f32; 4],
    max_width: f32,
    advance_of: &mut dyn FnMut(char) -> f32,
) -> Vec<(Vec<char>, Vec<[f32; 4]>, f32)> {
    let mut rows = Vec::new();
    {
        let mut on_row = |row: &war3::font::MarkupRow| {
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

/// 行基色重启不跨行、行首换行吞除、未闭合色染到行尾、染色非吞字
/// （E-0111 事实②；markup_walk 无门面）。
#[test]
fn markup_walk_line_rules_e0111() {
    let mut advance = |_: char| 10.0f32;

    // 未闭合 |C：染色持续到行尾、非吞字；换行后基色重启。
    let rows = collect_rows("|CFF888888ab\ncd", 0, WHITE, f32::INFINITY, &mut advance);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0, vec!['a', 'b'], "染色非吞字");
    assert_eq!(
        rows[0].1,
        vec![[136.0 / 255.0, 136.0 / 255.0, 136.0 / 255.0, 1.0]; 2]
    );
    assert_eq!(rows[1].0, vec!['c', 'd']);
    assert_eq!(rows[1].1, vec![WHITE; 2], "行基色重启不跨行");

    // |r 中段复位回基色。
    let rows = collect_rows("|CFF000000a|Rb", 0, WHITE, f32::INFINITY, &mut advance);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, vec!['a', 'b']);
    assert_eq!(rows[0].1[0], [0.0, 0.0, 0.0, 1.0]);
    assert_eq!(rows[0].1[1], WHITE);

    // 行首换行吞除：a\n\n\nb = 2 行（连续断行在行首被吞）。
    let rows = collect_rows("a\n\n\nb", 0, WHITE, f32::INFINITY, &mut advance);
    assert_eq!(rows.len(), 2, "行首换行吞除");
    assert_eq!(rows[0].0, vec!['a']);
    assert_eq!(rows[1].0, vec!['b']);

    // 空文/全断行 = 零行；色 token 后断行 = 空行计行进（仍产行、零字符）。
    let rows = collect_rows("", 0, WHITE, f32::INFINITY, &mut advance);
    assert!(rows.is_empty());
    let rows = collect_rows("\n\n", 0, WHITE, f32::INFINITY, &mut advance);
    assert!(rows.is_empty(), "全断行零行");
    let rows = collect_rows("|CFF000011\nx", 0, WHITE, f32::INFINITY, &mut advance);
    assert_eq!(rows.len(), 2, "空行也计行进（发射行）");
    assert!(rows[0].0.is_empty() && rows[0].2 == 0.0);
    assert_eq!(rows[1].0, vec!['x']);
    assert_eq!(rows[1].1, vec![WHITE], "空行后色=基色");

    // || 转义产字面 '|'、保持当前色。
    let rows = collect_rows("|CFF0000FF||x", 0, WHITE, f32::INFINITY, &mut advance);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, vec!['|', 'x']);
    assert_eq!(rows[0].1[0], [0.0, 0.0, 1.0, 1.0], "转义字面保持当前色");

    // NOWRAP 单行即止（E-0111 事实④：引擎位 2 break）。
    let rows = collect_rows(
        "ab\ncd",
        fontflags_flag("NOWRAP").expect("八名表"),
        WHITE,
        f32::INFINITY,
        &mut advance,
    );
    assert_eq!(rows.len(), 1, "NOWRAP 首行即止");
    assert_eq!(rows[0].0, vec!['a', 'b']);
}

/// 宽度断行（E-0224 事实④ 原版形升级，2026-11-13 线E-1：预算含首超字符+词首站
/// 回退+硬断优先+断行行尾随空白裁；旧「贪心首超不含溢出字符」期望按
/// E-0224 事实④ 更新）+ 断行后基色重启 + NOWRAP。
#[test]
fn markup_walk_width_wrap_and_nowrap() {
    let mut advance = |_: char| 10.0f32;

    // 硬切（无空白→bVar3 假→无站可回退）：max 25，advance 10 → 首超于 'c'
    // （20+10>25），预算含首超字符并入行（db5c0 非 CJK 顶部推进+E-0224 事实④
    // 溢出分支零回退）→ 单行 abc（行宽 30 可超 max 至多一字符步进）。
    let rows = collect_rows("abc", 0, WHITE, 25.0, &mut advance);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, vec!['a', 'b', 'c']);
    assert_eq!(rows[0].2, 30.0);

    // 硬切含溢出字符后基色重启：着色段跨断点 → 续行回基色（E-0111 ②）。
    // 首超于 'c' 并入首行（绿），'d' 续行基色重启。
    let rows = collect_rows("|CFF00FF00abcd", 0, WHITE, 25.0, &mut advance);
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0].1,
        vec![[0.0, 1.0, 0.0, 1.0]; 3],
        "首行绿（含首超 'c'）"
    );
    assert_eq!(rows[1].1, vec![WHITE; 1], "续行基色重启");

    // NOWRAP：宽断后首行即最终行（余文不布局；回退门禁 0x40→硬切含 'b'）。
    let rows = collect_rows("aabb", 0, WHITE, 20.0, &mut advance);
    assert_eq!(rows.len(), 2);
    let rows = collect_rows(
        "aabb",
        fontflags_flag("NOWRAP").expect("八名表"),
        WHITE,
        20.0,
        &mut advance,
    );
    assert_eq!(rows.len(), 1, "NOWRAP 宽断后即止");
    assert_eq!(rows[0].0, vec!['a', 'a', 'b']);
}

/// 默认档假 GlyphProvider：布局/色序列/quad 参数（fontraster 门外编译面）。
struct FakeGlyphs {
    adv: f32,
}

impl GlyphProvider for FakeGlyphs {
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
}

#[test]
fn frameui_text_markup_quads_fake_provider() {
    let fake = FakeGlyphs { adv: 10.0 };
    let size = 16u16;

    // 行 y 排布（line_advance 显式入参）+ 左对齐 x。
    let quads = text_markup_quads(
        "ab\ncd",
        size,
        0,
        MarkupAlign::Left,
        f32::INFINITY,
        WHITE,
        [100.0, 50.0],
        12.0,
        &fake,
    );
    assert_eq!(quads.len(), 4);
    assert_eq!(quads[0].dst, [100.0, 50.0, 108.0, 62.0], "a@行0");
    assert_eq!(quads[1].dst, [110.0, 50.0, 118.0, 62.0], "b@行0 笔位+10");
    assert_eq!(
        quads[2].dst,
        [100.0, 62.0, 108.0, 74.0],
        "c@行1（+line_advance）"
    );
    assert_eq!(quads[3].dst, [110.0, 62.0, 118.0, 74.0]);
    assert_eq!(quads[0].color, WHITE, "无 markup=基色");
    assert_eq!(quads[0].uv, [0.0, 0.0, 1.0, 1.0]);
    assert_eq!(quads[0].frame_alpha, 1.0);
    assert_eq!(quads[0].z, None);

    // 色序列：|CFF800000a|Rb → a 红、b 基色（per-glyph 顶点色进 DrawQuad.color
    // ＝E-0111 已证染色语义；与纹理面无调制注释两分）。
    let quads = text_markup_quads(
        "|CFF800000a|Rb",
        size,
        0,
        MarkupAlign::Left,
        f32::INFINITY,
        WHITE,
        [0.0, 0.0],
        12.0,
        &fake,
    );
    assert_eq!(quads.len(), 2);
    assert_eq!(quads[0].color, [128.0 / 255.0, 0.0, 0.0, 1.0]);
    assert_eq!(quads[1].color, WHITE);

    // 中对齐：行宽 20 → start_x=−10（E-0217 this+0x68 判别值 1）。
    let quads = text_markup_quads(
        "ab",
        size,
        0,
        MarkupAlign::Center,
        f32::INFINITY,
        WHITE,
        [100.0, 50.0],
        12.0,
        &fake,
    );
    assert_eq!(quads[0].dst[0], 90.0);
    assert_eq!(quads[1].dst[0], 100.0);

    // 右对齐：start_x=−20。
    let quads = text_markup_quads(
        "ab",
        size,
        0,
        MarkupAlign::Right,
        f32::INFINITY,
        WHITE,
        [100.0, 50.0],
        12.0,
        &fake,
    );
    assert_eq!(quads[0].dst[0], 80.0);

    // 宽断行 + 断行 y 排布（E-0224 事实④ 升级：硬切预算含首超字符）：max 15、
    // adv 10 → 行0 首超于第 2 'a'（10+10>15）并入 → "aa"（宽 20 可超 max）；
    // 行1 'b'（10≤15 恰容）→ 3 quad；b 基线 y=1×line_advance=12（行进=显式
    // 入参值——E-0224 事实① 缺省接线见 font_emit_e0224.rs）。
    let quads = text_markup_quads(
        "aab",
        size,
        0,
        MarkupAlign::Left,
        15.0,
        WHITE,
        [0.0, 0.0],
        12.0,
        &fake,
    );
    assert_eq!(quads.len(), 3);
    assert_eq!(quads[2].dst[0], 0.0, "续行行首笔位回 0");
    assert_eq!(quads[2].dst[1], 12.0, "b@行1 基线（行进=显式入参值）");

    // NOWRAP：只发首行。
    let quads = text_markup_quads(
        "ab\ncd",
        size,
        fontflags_flag("NOWRAP").expect("八名表"),
        MarkupAlign::Left,
        f32::INFINITY,
        WHITE,
        [0.0, 0.0],
        12.0,
        &fake,
    );
    assert_eq!(quads.len(), 2, "NOWRAP 单行即止");

    // 空行计行进：|c+断行 → 行0 零 quad、x@行1。
    let quads = text_markup_quads(
        "|CFF000011\nx",
        size,
        0,
        MarkupAlign::Left,
        f32::INFINITY,
        WHITE,
        [0.0, 0.0],
        12.0,
        &fake,
    );
    assert_eq!(quads.len(), 1);
    assert_eq!(quads[0].dst[1], 12.0);
    assert_eq!(quads[0].color, WHITE, "空行后基色重启");

    // || 转义字面：a||b = 3 quad，中间为 '|'。
    let quads = text_markup_quads(
        "a||b",
        size,
        0,
        MarkupAlign::Left,
        f32::INFINITY,
        WHITE,
        [0.0, 0.0],
        12.0,
        &fake,
    );
    assert_eq!(quads.len(), 3);
    assert_eq!(quads[1].dst[0], 10.0, "|@笔位 10");

    // NoGlyphs（trait 默认 glyph_quad=None）→ 零 quad，保持可编译。
    let quads = text_markup_quads(
        "abc",
        size,
        0,
        MarkupAlign::Left,
        f32::INFINITY,
        WHITE,
        [0.0, 0.0],
        12.0,
        &NoGlyphs,
    );
    assert!(quads.is_empty(), "NoGlyphs 无字形无 quad");
}

/// 对齐判别值（E-0217 this+0x68：0/1/2 同值域，TEXTBLOCK 壳 bit0/1/2）。
#[test]
fn markup_align_discriminants_e0217() {
    assert_eq!(MarkupAlign::Left as u32, 0);
    assert_eq!(MarkupAlign::Center as u32, 1);
    assert_eq!(MarkupAlign::Right as u32, 2);
    assert_eq!(MarkupAlign::Left.start_x(100.0), 0.0);
    assert_eq!(MarkupAlign::Center.start_x(100.0), -50.0);
    assert_eq!(MarkupAlign::Right.start_x(100.0), -100.0);
}

// ─────────────────────────
// ⑥ fontraster 门内真档栅格对拍（循 fontraster_e0217 先例）
// ─────────────────────────

#[cfg(feature = "fontraster")]
const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

#[cfg(feature = "fontraster")]
/// `Fonts\FRIZQT__.TTF` 真档锚（E-0105 双实现互证值，tests/fontraster_e0217.rs 同锚）。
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
/// 真档链语料门：war3.mpq 在档则抽 FRIZQT__.TTF 并核锚；缺失显式 skip。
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
/// 独立缓存实例（双跑锚用：每次全新 Library→face→cache；tests/fontraster_e0217.rs 同形）。
fn fresh_cache(ttf: &[u8]) -> war3::font::raster::GlyphCache<'static> {
    let lib = Box::leak(Box::new(
        war3::font::raster::FreetypeLibrary::init().expect("FT_Init_FreeType"),
    ));
    let face = lib
        .new_memory_face(ttf.to_vec())
        .expect("FT_New_Memory_Face + FT_Select_Charmap(UNICODE)");
    war3::font::raster::GlyphCache::new(face)
}

/// 真档 markup 布局对拍：行宽与既有 layout_line（字面文本面）逐值同源；
/// 顶点色/double-run 等值/转义宽/行重启/对齐。
#[cfg(feature = "fontraster")]
#[test]
fn raster_layout_markup_real_font_crosscheck() {
    let ttf = match frizqt_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let mut cache = fresh_cache(&ttf);
    let size = 16u16;
    use war3::font::raster::Align;

    // markup 面与既有 layout_line 对拍：无 markup 文本行宽/逐字笔位/矩形逐值同源。
    let text = "Warcraft III";
    let line = cache
        .layout_line(text, size, f32::INFINITY, Align::Left)
        .expect("layout_line");
    let markup = cache
        .layout_markup(text, size, f32::INFINITY, MarkupAlign::Left, 0, WHITE)
        .expect("layout_markup");
    assert_eq!(markup.len(), 1, "无断行单行");
    assert_eq!(markup[0].width, line.width, "行宽=layout_line 同源");
    assert_eq!(markup[0].start_x, 0.0);
    assert_eq!(markup[0].quads.len(), line.quads.len());
    for (m, l) in markup[0].quads.iter().zip(&line.quads) {
        assert_eq!(m.glyph, *l, "逐字形放置（x/矩形/advance/键）同值");
        assert_eq!(m.color, WHITE, "无 markup=基色");
    }

    // 中/右对齐：−宽×0.5 / −宽（this+0x68）。
    let center = cache
        .layout_markup(text, size, f32::INFINITY, MarkupAlign::Center, 0, WHITE)
        .expect("center");
    let right = cache
        .layout_markup(text, size, f32::INFINITY, MarkupAlign::Right, 0, WHITE)
        .expect("right");
    assert!((center[0].start_x - (-line.width * 0.5)).abs() < 1e-4);
    assert!((right[0].start_x - (-line.width)).abs() < 1e-4);

    // 顶点色：|CFFFED312（E-0125 消费实录色值）染 W；|r 复位基色；alpha 恒 1.0。
    let colored = cache
        .layout_markup(
            "|CFFFED312W|r b",
            size,
            f32::INFINITY,
            MarkupAlign::Left,
            0,
            WHITE,
        )
        .expect("colored");
    assert_eq!(colored.len(), 1);
    assert_eq!(colored[0].quads.len(), "W b".chars().count(), "染色非吞字");
    assert_eq!(
        colored[0].quads[0].color,
        [254.0 / 255.0, 211.0 / 255.0, 18.0 / 255.0, 1.0],
        "0xFFFED312 顶点色"
    );
    assert_eq!(colored[0].quads[1].color, WHITE, "|r 复位基色（空格）");
    assert_eq!(colored[0].quads[2].color, WHITE);
    for q in &colored[0].quads {
        assert_eq!(q.color[3], 1.0, "alpha 恒 1.0（E-0111 无重放）");
    }

    // 行断产结构化行序；行基色重启不跨行。
    let two = cache
        .layout_markup(
            "|CFF888888ab\nc",
            size,
            f32::INFINITY,
            MarkupAlign::Left,
            0,
            WHITE,
        )
        .expect("two rows");
    assert_eq!(two.len(), 2);
    assert_eq!(
        two[0].quads[0].color,
        [136.0 / 255.0, 136.0 / 255.0, 136.0 / 255.0, 1.0],
        "行0 染色（0xFF888888）"
    );
    assert_eq!(two[1].quads[0].color, WHITE, "行1 基色重启");

    // || 转义：单字面 '|'，宽=advance('|')（与 layout_line("|") 同源）。
    let pipe = cache
        .layout_line("|", size, f32::INFINITY, Align::Left)
        .expect("pipe line");
    let esc = cache
        .layout_markup("||", size, f32::INFINITY, MarkupAlign::Left, 0, WHITE)
        .expect("escape");
    assert_eq!(esc.len(), 1);
    assert_eq!(esc[0].quads.len(), 1);
    assert_eq!(esc[0].quads[0].glyph.ch, '|');
    assert_eq!(esc[0].width, pipe.width, "转义字面宽=字面 '|' advance");

    // 宽度断行（E-0224 事实④ 升级，2026-11-13 线E-1）：①半宽硬切——溢出点在
    // "Warcraft" 词内（未见字面空格→bVar3 假→无站回退），行0=预算含首超
    // 字符（可超半宽至多一字符步进——db5c0 非 CJK 顶部推进）；断行后基色
    // 重启（着色段跨断点）。
    let half = line.width * 0.5;
    let wrapped = cache
        .layout_markup(
            "|CFF00FF00Warcraft III",
            size,
            half,
            MarkupAlign::Left,
            0,
            WHITE,
        )
        .expect("wrapped");
    assert!(wrapped.len() >= 2, "半宽必断");
    let (max_adv, word_width, wc_space_width, adv_i) = {
        let mut adv_of =
            |ch: char| -> f32 { cache.get_or_render(size, ch).expect("advance 度量").advance };
        let max_adv = "Warcraft III"
            .chars()
            .map(|c| adv_of(c))
            .fold(0.0f32, f32::max);
        let word_width: f32 = "Warcraft".chars().map(|c| adv_of(c)).sum();
        let wc_space_width: f32 = "Warcraft ".chars().map(|c| adv_of(c)).sum();
        let adv_i = adv_of('I');
        (max_adv, word_width, wc_space_width, adv_i)
    };
    assert!(
        wrapped[0].width > half - 1e-4 && wrapped[0].width <= half + max_adv + 1e-4,
        "硬切行0 含首超字符：{} ∈ ({}, {}]",
        wrapped[0].width,
        half,
        half + max_adv
    );
    for q in &wrapped[1].quads {
        assert_eq!(q.color, WHITE, "续行基色重启");
    }

    // ②词首站回退（E-0224 事实④ 原文规则确定性例）：max=Σadv("Warcraft II")
    // +0.5×adv('I') → 首超于第 3 'I'（预算尾非空白 ∧ 见过字面 0x20 ∧
    // ¬NOWRAP 三条件齐）→ 行0=站前缀 "Warcraft"（尾随空格裁）、行1="III"
    // （站起 ws 串前瞻吞除）。
    let a2 = wc_space_width + adv_i * 2.0;
    let fallback = cache
        .layout_markup(
            "Warcraft III",
            size,
            a2 + adv_i * 0.5,
            MarkupAlign::Left,
            0,
            WHITE,
        )
        .expect("fallback wrap");
    assert_eq!(fallback.len(), 2, "词首站回退两行");
    let row0: String = fallback[0].quads.iter().map(|q| q.glyph.ch).collect();
    let row1: String = fallback[1].quads.iter().map(|q| q.glyph.ch).collect();
    assert_eq!(row0, "Warcraft", "行0=站前缀（尾随空格裁）");
    assert_eq!(row1, "III", "行1=自词首（站后空白吞除）");
    assert!(
        (fallback[0].width - word_width).abs() < 1e-4,
        "行0 宽=词宽（不含尾随空格）：{} vs {}",
        fallback[0].width,
        word_width
    );

    // NOWRAP：单行即止。
    let nowrap = cache
        .layout_markup(
            "ab\nab",
            size,
            f32::INFINITY,
            MarkupAlign::Left,
            fontflags_flag("NOWRAP").expect("八名表"),
            WHITE,
        )
        .expect("nowrap");
    assert_eq!(nowrap.len(), 1);

    // 空文零行；错误传播面（空文无栅格调用也零行）。
    let empty = cache
        .layout_markup("", size, f32::INFINITY, MarkupAlign::Left, 0, WHITE)
        .expect("empty");
    assert!(empty.is_empty());

    // double-run 等值（无新增绝对锚纪律：两个独立实例逐值对跑）。
    let mut run2 = fresh_cache(&ttf);
    let again = run2
        .layout_markup(
            "|CFFFED312W|r b\nab",
            size,
            f32::INFINITY,
            MarkupAlign::Left,
            0,
            WHITE,
        )
        .expect("run2");
    let first = cache
        .layout_markup(
            "|CFFFED312W|r b\nab",
            size,
            f32::INFINITY,
            MarkupAlign::Left,
            0,
            WHITE,
        )
        .expect("run1");
    assert_eq!(first, again, "双跑行序/字形/色逐值同值");
}
