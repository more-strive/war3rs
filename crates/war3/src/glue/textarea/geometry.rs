//! `CTextArea` 行框几何纯核（E-0325 增补三事实⑥＋增补四事实① 定谳精化，CHAT-HIST2-W，
//! 2026-12-09；证据契约见 [`super`] 档头）。
//!
//! 增补四定谳（R153，`evidence/summaries/e0325f-chat-layout-ev2.txt` 259/259）：矩形四
//! 分量序＝`{c0 末行边/下, c1 左, c2 首行边/上, c3 右}`（`movdqu` 自 `+0x44..+0x53`）；
//! 行预算除数槽 `[ebp-8]`＝**内高** `(c2−c0)−2×内缩`；行框宽/断行宽＝
//! `((c3−c1)−滚动条宽)−2×内缩−0.0165`。全部 f32 同序。

use super::anchors::{CONST_TWO, NEG_ALIGN, ROW_FLAGS_HIT_EXCLUDE, TOP_BAND};
use crate::math::cvtt::cvttss2si_i32;

/// 行框几何产物（增补四事实①；全部 f32 同序）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowLayout {
    /// 内高＝`(c2−c0) − 2×Inset`（行预算除数槽 `[ebp-8]`；滚动条 `SetHeight` 实参）。
    pub inner_height: f32,
    /// 行框宽＝`((c3−c1) − sbw) − 2×Inset − 0.0165`（`sbw`＝绑定滚动条帧施加宽因子；
    /// 断行输入宽同式——增补四事实⑦）。
    pub row_width: f32,
    /// 行距步长＝`行距 + 行高`。
    pub row_step: f32,
    /// 行预算＝`floor(内高 ÷ 步长)`（正支 `ftol` 截断；非正支 `0.99999f − v` 取负）。
    pub rows: i32,
}

/// 行框几何（`rect`＝文本区已求值矩形 `{c0,c1,c2,c3}`，UI 域 y-up 单位；`sbw`＝绑定
/// 滚动条帧经 FDF 施加后的宽因子——块内无绑定 SCROLLBAR 子帧时取 ctor 缺省
/// [`super::anchors::SCROLLBAR_WIDTH_CTOR`]，不得写死常量）。
pub fn row_layout(
    rect: [f32; 4],
    sbw: f32,
    line_height: f32,
    line_gap: f32,
    inset: f32,
) -> RowLayout {
    let two_inset = inset * CONST_TWO;
    let inner_height = (rect[2] - rect[0]) - two_inset;
    let row_step = line_gap + line_height;
    let rows = row_budget(inner_height, row_step);
    let row_width = ((rect[3] - rect[1]) - sbw) - two_inset - TOP_BAND;
    RowLayout {
        inner_height,
        row_width,
        row_step,
        rows,
    }
}

/// 行预算＝除数槽 ÷ 步长（正支 `ftol` 向零截断 `FUN_6f7712e0`；负支 `0.99999f − v`
/// 后取负＝向下取整对齐）。除数＝内高（增补四事实① 定谳——增补三「两读并存」翻面）。
pub fn row_budget(divisor: f32, row_step: f32) -> i32 {
    let v = divisor / row_step;
    if v >= 0.0 {
        cvttss2si_i32(v)
    } else {
        -cvttss2si_i32(NEG_ALIGN - v)
    }
}

/// 行 `row`（`i∈[0,n)`）的锚点偏移 `{x, y}`（`TOPLEFT`，y-up 域）：`x = +Inset`、
/// `y = −(Inset + i×步长)`（事实⑥ 第 6 条；`xorps [0x6f95a590]` 符号翻转——内缩 0 时
/// 首行 y 为 `-0.0`）。
pub fn row_anchor_offset(inset: f32, row_step: f32, row: u32) -> [f32; 2] {
    [inset, -(inset + row as f32 * row_step)]
}

/// 行 `row` 的已求值矩形 `{c0,c1,c2,c3}`（增补四契约 C-HIST2-1）：尺寸 `行宽×LH`、
/// 锚 `TOPLEFT←文本区 TOPLEFT (+Inset, −(Inset+i×步长))`，`上边 = c2 − (Inset+i×步长)`、
/// `c0 = 上边 − LH`、`c1 = c1+Inset`、`c3 = c1+Inset+行宽`。
pub fn row_rect(
    text_rect: [f32; 4],
    inset: f32,
    row_step: f32,
    line_height: f32,
    row_width: f32,
    row: u32,
) -> [f32; 4] {
    let top = text_rect[2] - (inset + row as f32 * row_step);
    let c1 = text_rect[1] + inset;
    [top - line_height, c1, top, c1 + row_width]
}

/// 内嵌滚动条的施锚矩形（增补四事实①：`SetHeight(内高)`＋锚
/// `TOPRIGHT←文本区 TOPRIGHT (−Inset,−Inset)`、宽＝施加宽因子 `sbw`）。
pub fn scroll_rect(text_rect: [f32; 4], inset: f32, inner_height: f32, sbw: f32) -> [f32; 4] {
    let c3 = text_rect[3] - inset;
    let c2 = text_rect[2] - inset;
    [c2 - inner_height, c3 - sbw, c2, c3]
}

/// 行框旗标字（`[+0xc] |= [+0x10] | 2`；`flags_10`＝该行帧 `+0x10` 现值，显式输入）。
pub fn row_flags_c(flags_c: u32, flags_10: u32) -> u32 {
    flags_c | flags_10 | ROW_FLAGS_HIT_EXCLUDE
}

#[cfg(test)]
mod tests {
    use super::*;

    /// V-H2-1 屏 11 语料矩形（UI 域 f32 同值构造：c1/c2 取 SetPoint、W/H 取 FDF）。
    fn screen11_rect() -> [f32; 4] {
        let c1 = 0.014_375_f32;
        let c2 = -0.453_125_f32;
        let w = 0.461_875_f32;
        let h = 0.094_375_f32;
        [c2 - h, c1, c2, c1 + w]
    }

    #[test]
    fn v_h2_1_screen11_row_layout_and_rects() {
        let sbw = f32::from_bits(0x3c87_2b02); // 0.0165（模板施加宽）
        let g = row_layout(screen11_rect(), sbw, 0.01, 0.0015, 0.0);
        assert_eq!(g.rows, 8, "行数 floor(0.094375/0.0115)=8（增补四定谳）");
        assert_eq!(g.row_step.to_bits(), 0x3c3c_6a7f, "步长 0.0115");
        assert_eq!(g.row_width.to_bits(), 0x3edb_9581, "行框宽 0.428875");
        assert!(
            (g.inner_height - 0.094_375_f32).abs() < 1e-6,
            "内高＝(c2−c0)−2×0（≈0.094375；摘要十进制读数，不钉自造位型）"
        );
        // 行框矩形行 i＝{−0.463125−0.0115i, 0.014375, −0.453125−0.0115i, 0.44325}。
        for i in 0..8u32 {
            let r = row_rect(screen11_rect(), 0.0, g.row_step, 0.01, g.row_width, i);
            assert!(
                (r[0] - (-0.463_125 - 0.011_5 * i as f32)).abs() < 1e-6
                    && (r[1] - 0.014_375).abs() < 1e-9
                    && (r[2] - (-0.453_125 - 0.011_5 * i as f32)).abs() < 1e-6
                    && (r[3] - 0.443_25).abs() < 1e-6,
                "行框矩形行 {i} = {r:?}"
            );
        }
        // 滚动条矩形 {−0.5475, 0.45975, −0.453125, 0.47625}（宽 0.0165、高＝内高）。
        let s = scroll_rect(screen11_rect(), 0.0, g.inner_height, sbw);
        assert!(
            (s[0] - (-0.547_5)).abs() < 1e-6
                && (s[1] - 0.459_75).abs() < 1e-6
                && (s[2] - (-0.453_125)).abs() < 1e-9
                && (s[3] - 0.476_25).abs() < 1e-9,
            "滚动条矩形 = {s:?}"
        );
    }

    #[test]
    fn v_h2_2_unbound_scrollbar_ctor_width() {
        // 无绑定子帧：ctor 缺省宽 0.03（位型 0x3cf5c28f）→ 行框宽 0.415375（0x3ed4ac08）。
        let sbw = f32::from_bits(0x3cf5_c28f);
        let g = row_layout(screen11_rect(), sbw, 0.01, 0.0015, 0.0);
        assert_eq!(g.rows, 8);
        assert_eq!(g.row_width.to_bits(), 0x3ed4_ac08, "行框宽 0.415375");
    }

    #[test]
    fn v_h2_3_parameter_matrix_and_swapped_reading() {
        let sbw03 = f32::from_bits(0x3cf5_c28f);
        // 宽高互换：高=0.461875／宽=0.094375 → 40 行／行宽 0.047875（增补四勘误行位型复现）。
        let base = screen11_rect();
        let swapped = [base[2] - 0.461_875, base[1], base[2], base[1] + 0.094_375];
        let g = row_layout(swapped, sbw03, 0.01, 0.0015, 0.0);
        assert_eq!(g.rows, 40, "宽高互换 → 40 行（旧「字面读」的真实语义）");
        assert_eq!(g.row_width.to_bits(), 0x3d44_1893, "行宽 0.047875");
        // 框高×2 → 16。
        let hh = base[2] - base[0];
        let dbl = [base[2] - hh * 2.0, base[1], base[2], base[3]];
        assert_eq!(row_layout(dbl, sbw03, 0.01, 0.0015, 0.0).rows, 16);
        // 框高 0.0459 → 3；恰 1 步 → 1；不足 1 步 → 0；零框高 → 0。
        let mk = |h: f32| [0.453_125_f32 - h, 0.0, 0.453_125, 0.461_875];
        assert_eq!(row_layout(mk(0.045_9), sbw03, 0.01, 0.0015, 0.0).rows, 3);
        assert_eq!(row_layout(mk(0.011_5), sbw03, 0.01, 0.0015, 0.0).rows, 1);
        assert_eq!(row_layout(mk(0.011), sbw03, 0.01, 0.0015, 0.0).rows, 0);
        assert_eq!(row_layout(mk(0.0), sbw03, 0.01, 0.0015, 0.0).rows, 0);
        // 行高 0.02 行距 0 → 4；内缩 0.005 → 7 行／行宽 0.405375。
        let tall = mk(0.094_375);
        assert_eq!(row_layout(tall, sbw03, 0.02, 0.0, 0.0).rows, 4);
        let g5 = row_layout(tall, sbw03, 0.01, 0.0015, 0.005);
        assert_eq!(g5.rows, 7);
        assert!((g5.row_width - 0.405_375).abs() < 1e-6, "行宽 0.405375");
        // 滚动条宽 0.0165 → 行宽 0.428875。
        let sbw0165 = f32::from_bits(0x3c87_2b02);
        assert!((row_layout(tall, sbw0165, 0.01, 0.0015, 0.0).row_width - 0.428_875).abs() < 1e-6);
    }
}
