//! `CTextArea` 行串成串体（E-0325 增补五事实⑫ CHATWRAP-EV 消费刀，MENU-CHATWRAP-W，
//! 2026-12-10；证据契约见 [`super`] 档头）。
//!
//! ①定位：行解析体 `FUN_6f0b6520` 行环 [0x6f0b6600,0x6f0b6846) 的行缓冲拼段语义——
//! 断行段（[`super::anchors::WRAP_ENGINE_UI_FN`] 承载）逐轮经 Storm!#501/#503 钳入
//! `0x200` 行缓冲、`FUN_6f0cef10` 末色探针携色、Storm!#507 全量落 ring。
//!
//! ②证据锚：E-0325 增补五（`docs/evidence/e0325.md` 事实⑫；摘要
//! `evidence/summaries/e0325g-chatwrap-ev.txt` B 节，97/97 PASS、sha256 `bd94f5b6…0d783`；
//! 探针 `evidence/parsers/probe_e0325g_chatwrap_ev.py`）。查库交叉引用（不重证）：
//! E-0168②／E-0188③（`FUN_6f0cef10`＝末色探针、解析层 alpha 恒 0xff——AA 解析器栈内
//! 即弃）；E-0111（解析返码五类）；E-0334⑦ F9 向量（consumed 自串首起算含行首色
//! token：`|cFF0000AB` 旗标 0→0 字容纳、已消费 10）；E-0224④（断点偏好／吞除面）；
//! e0319②（`FUN_6f120688(0xacf)`＝Storm!#507 行号读法）。
//!
//! ③机械转录：首段支 `strncpy(cap=min(消费+1, 0x200))`／续行支 `sprintf("|C%2.2x
//! %2.2x%2.2x%2.2x")`＋`strncat(cap=min(10+消费+1, 0x200))`——单行暂存 `0x200` 字节
//! 硬帽（截断语义＝cap−1 双通道钳）；探针作用于**截断后行缓冲**；ring 落槽＝strdup
//! 全量拷贝（无二次截断）。
//!
//! ④段承载与未决（UNRESOLVED，本窗不猜）：
//! 1. **段字节＝行界延伸带**：原版 consumed 自 esi 起算（F9 向量），行界与吞除空白/
//!    断行 token/行首行尾色 token 的字节归属未逐句。重建侧按「下行扫描起点」定界：
//!    段 0＝缓存 `[0, 下行首保留字符位)` 原始字节（行首色码在字节内——F9 口径）；
//!    续段＝`[本行首保留字符位, 下行首保留字符位)`（尾随空白裁 `d8d80` 同形——裸
//!    `\n` 断行 token 随尾随空白裁除）——上一行的行**尾**色 token（如 `|r`）随之并入
//!    本段（探针忠实：闭合色不携），下一行的行**首**色 token 也并入上一段（显示无
//!    害：行尾悬置色码不出字；下一行由 `lead` 前缀补显）。`|n` 断行 token 非空白＝
//!    不随裁——字节面登记未决。
//! 2. **前缀源＝lead 优先、探针链兜底**：续段行首色码（原版在前段延伸带/本段行首
//!    原始字节内）以 `lead`（首保留字符色）重建；`lead` 缺席（显式断行回基色面）→
//!    事实⑫ 探针携色链（上轮探针末色，跨宽度断行与显式断行统一）。截断边缘（色码
//!    恰被 511 B 截断面切开）原版探针失携、重建侧 lead 保留——登记机械差异。
//! 3. `FUN_6f0cef10` 双槽管线（`[-0x214]` 色字节出参／`[-0x218]` edi 旗）寄存器级
//!    未逐句——模型以 `Option<u32>` 旗＋色同体承载。
//! 4. e0325g 摘要「cap 0x186=390／cap 0x199=409」与增补三「行号 0x186」／e0319
//!    「(0xacf)」行号读法相抵——勘误候选登记归归属窗；落槽按全量拷贝承载。
//! 5. 前缀 hex 大小写：fmt `%2.2x`＝小写——源缓存大写 hex（如 `|CFFFED312`）经探针
//!    →前缀 `|Cfffed312` 小写（解析等价；字节面随 fmt 承载）。

use super::anchors::LINE_TEMP_CAP_BYTES;
use crate::font::{MarkupParser, MarkupToken};

/// 行缓冲暂存有效字节数（`0x200` 帧减 NUL——Storm!#501/#503 cap−1 截断形）。
pub const ROW_STAGING_MAX_BYTES: usize = LINE_TEMP_CAP_BYTES - 1;

/// 断行段（`FUN_6f17fc20` 段承载；见档头④1 行界延伸带定界）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowSegment {
    /// 段原始字节（段 0＝缓存首字节起的延伸带；续段＝本行首保留字符位起的延伸带，
    /// 尾随空白已裁）。
    pub bytes: String,
    /// 本行首保留字符色（`markup_walk` lead_color，`0xFFRRGGBB` 打包；`None`＝基色）
    /// ——续段行首色码重建前缀源（段 0 的行首色码已在字节内，本域不消费）。
    pub lead: Option<u32>,
}

/// 一行的成串产物。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedRow {
    /// 行串（首段支＝原始字节钳；续行支＝`|C` 前缀＋段钳）。
    pub text: String,
    /// 本行被 [`ROW_STAGING_MAX_BYTES`] 帽截断（事实⑫：引擎按字节可截半码点，
    /// 重建侧按字符边界向下截——机械差异登记）。
    pub truncated: bool,
}

/// `|c` 末色探针（`FUN_6f0cef10` 复刻，E-0168②）：解析层扫全串，记最后未闭合
/// `|c` 色（打包 `0xFFRRGGBB`——解析层 alpha 恒 0xff，AA 弃用）；`|r` 复位清记。
/// 畸形/截半色码＝字面 `|` 回退（不记色）。
pub fn markup_last_color(s: &str) -> Option<u32> {
    let mut parser = MarkupParser::new(s);
    let mut last = None;
    loop {
        let (tok, _) = parser.next_token(false, false);
        match tok {
            MarkupToken::End => return last,
            MarkupToken::ColorSet(c) => last = Some(c),
            MarkupToken::ColorReset => last = None,
            _ => {}
        }
    }
}

/// 续行携色前缀（`FUN_6f0ceea0` 复刻）：`sprintf 行缓冲 "|C%2.2x%2.2x%2.2x%2.2x"`
/// （fmt [`super::anchors::CARRY_PREFIX_FMT_VA`]，大写 `|C`＋小写 hex）。调用点守卫
/// cap≥0xb——行环恒传 `0x200`，本复刻恒满足。
fn push_carry_prefix(dst: &mut String, color: u32) {
    dst.push('|');
    dst.push('C');
    for shift in [24, 16, 8, 0] {
        let b = ((color >> shift) & 0xff) as u8;
        dst.push_str(&format!("{b:02x}"));
    }
}

/// Storm!#501/#503 cap−1 钳（截断拷贝/拼接的重建侧等价形）：逐字符追加至
/// [`ROW_STAGING_MAX_BYTES`]。引擎按字节截断（可截半码点）；Rust `String` 按字符
/// 边界向下截（ASCII 向量逐字节同值——机械差异登记，消费注记四①口径）。
fn push_clamped(dst: &mut String, seg: &str) {
    for ch in seg.chars() {
        if dst.len() + ch.len_utf8() > ROW_STAGING_MAX_BYTES {
            break;
        }
        dst.push(ch);
    }
}

/// 行界延伸带裁断：自带内找最后一个行断 token（裸 `\n`/`\r` 或 `|n`），截断其后全部
/// 字节（下一行行首色码归下一段——原版 `esi` 断点对齐），再裁尾随空白（`FUN_6f0d8d80`
/// 同形——断行 token 与行尾空白不入段）。带内无行断＝宽度断/硬切带（行尾色 token 保留
/// ——探针忠实），仅裁尾随空白。段 0 的行首色码在字节内（[`RowSegment`] 定界，档头④1）。
pub fn trim_zone_to_row_bytes(zone: &str) -> &str {
    let mut parser = MarkupParser::new(zone);
    let mut cut: Option<usize> = None;
    loop {
        let pos_before = parser.byte_pos();
        let (tok, _) = parser.next_token(false, false);
        match tok {
            MarkupToken::End => break,
            MarkupToken::LineBreak => cut = Some(pos_before),
            _ => {}
        }
    }
    let bytes = match cut {
        Some(p) => &zone[..p],
        None => zone,
    };
    bytes.trim_end_matches(char::is_whitespace)
}

/// 行环成串体（`FUN_6f0b6520` 行环 [0x6f0b6600,0x6f0b6846) 全转录）：逐段拼行缓冲——
/// **首段支**（`edi`＝0，Storm!#501 `strncpy` cap=min(消费+1, 0x200)）＝段 0 原始字节
/// 钳（行首色码在字节内，无前缀）；**续行支**（`edi`≠0＝上轮末色探针非零）＝前缀＋段钳，
/// 前缀源＝`lead`（行首色码重建）优先、探针携色链兜底（档头④2）。每轮尾 `FUN_6f0cef10`
/// 探针作用于**本行已拼缓冲**（含前缀、延伸带与截断面），末色作下一轮携色旗＋色源。
pub fn stage_row_strings(segments: &[RowSegment]) -> Vec<StagedRow> {
    let mut out: Vec<StagedRow> = Vec::with_capacity(segments.len());
    let mut carry: Option<u32> = None;
    for (i, seg) in segments.iter().enumerate() {
        let mut text = String::new();
        let mut prefix_len = 0usize;
        let prefix = if i == 0 { None } else { seg.lead.or(carry) };
        if let Some(c) = prefix {
            push_carry_prefix(&mut text, c);
            prefix_len = text.len();
        }
        push_clamped(&mut text, &seg.bytes);
        // 尾段探针（0x6f0b66cd 站）：作用于本行已拼缓冲（含前缀、延伸带与截断面）。
        carry = markup_last_color(&text);
        // 截断判定：未钳全量（前缀＋段字节）超出暂存帽。
        let truncated = prefix_len + seg.bytes.len() > ROW_STAGING_MAX_BYTES;
        out.push(StagedRow { text, truncated });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 段构造辅助（延伸带定界由调用方承载——此处直喂字节面）。
    fn seg(bytes: &str, lead: Option<u32>) -> RowSegment {
        RowSegment {
            bytes: bytes.to_owned(),
            lead,
        }
    }

    /// V-H3-2／V-H3-3／V-H3-5：携色、闭合不携、帽截断（行环面）。
    #[test]
    fn stage_carry_prefix_and_cap() {
        // 续行支：lead 前缀优先（行首色码重建源）；探针链兜底。
        let staged =
            stage_row_strings(&[seg("|cff0000ffAAAA", None), seg("BBBB", Some(0xFF00_00FF))]);
        assert_eq!(staged[0].text, "|cff0000ffAAAA");
        assert!(!staged[0].truncated);
        assert_eq!(staged[1].text, "|Cff0000ffBBBB");
        assert!(!staged[1].truncated);
        // 探针链兜底：lead 缺席（显式断行回基色面）→ 上轮探针末色携。
        let staged = stage_row_strings(&[seg("|cff0000ffaa", None), seg("bb", None)]);
        assert_eq!(staged[1].text, "|Cff0000ffbb");
        // 闭合色不携（延伸带含行尾 |r → 探针无色；lead 缺席）。
        let staged = stage_row_strings(&[seg("|cff0000ffaa|r", None), seg("cc", None)]);
        assert_eq!(staged[1].text, "cc");
        // 0x200 帽：513 B 段 → 511 B（cap−1）。
        let staged = stage_row_strings(&[seg(&"a".repeat(513), None)]);
        assert_eq!(staged[0].text.len(), ROW_STAGING_MAX_BYTES);
        assert!(staged[0].truncated);
        // 续行支帽算式含前缀：10＋段 ≤ 511（strncat cap=min(10+消费+1, 0x200)）。
        let staged = stage_row_strings(&[
            seg("|cff0000ffaa", None),
            seg(&"b".repeat(502), Some(0xFF00_00FF)),
        ]);
        assert_eq!(staged[1].text.len(), ROW_STAGING_MAX_BYTES);
        assert!(staged[1].truncated);
        // 探针作用于截断后缓冲：截断面切色码 → 字面回退 → 探针无色 → 续行无前缀。
        let staged = stage_row_strings(&[
            seg(
                &format!("{}|cff0000ff{}", "a".repeat(505), "b".repeat(50)),
                None,
            ),
            seg("cc", None),
        ]);
        assert_eq!(staged[0].text.len(), ROW_STAGING_MAX_BYTES);
        assert!(
            staged[0].text.ends_with("|cff00"),
            "截断面切色码（505＋6＝511）"
        );
        assert_eq!(staged[1].text, "cc", "截半色码不携色");
        // 探针复刻（FUN_6f0cef10）：未闭合/闭合/畸形。
        assert_eq!(markup_last_color("|cFFFED312x"), Some(0xFFFED312));
        assert_eq!(markup_last_color("|cFF000000x|r"), None);
        assert_eq!(markup_last_color("|cff00x"), None, "畸形＝字面回退不记色");
        assert_eq!(markup_last_color(""), None);
    }
}
