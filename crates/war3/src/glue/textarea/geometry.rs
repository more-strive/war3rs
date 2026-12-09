//! `CTextArea` 行框几何纯核（E-0325 增补三事实⑥；证据契约与未决见 [`super`] 档头）。
//! 全部 f32 同序；行预算除数槽两读不选边。

use super::anchors::{CONST_TWO, NEG_ALIGN, ROW_FLAGS_HIT_EXCLUDE, TOP_BAND};
use crate::math::cvtt::cvttss2si_i32;

// ─────────────────────────
// 五、几何纯核（事实⑥；行预算两读不选边）
// ─────────────────────────

/// 行框几何产物（事实⑥ 第 2–4 条；全部 f32 同序）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextAreaGeometry {
    /// 文本宽＝`(right−left) − 2×Inset`（乘 `2.0f`）。
    pub text_width: f32,
    /// 可用高＝`(bottom−top) − vt+0x18 度量 − 2×Inset − 0.0165`。
    pub available_height: f32,
    /// 行距步长＝`行距 + 行高`。
    pub row_step: f32,
}

/// 行框几何（`rect`＝`{left, top, right, bottom}`，UI 域 y-up 单位；`vt18_metric`＝行构建
/// 以子对象 `vt+0x18` 取得的度量，摘要记「滚动子尺寸」）。
pub fn geometry(
    rect: [f32; 4],
    vt18_metric: f32,
    line_height: f32,
    line_gap: f32,
    inset: f32,
) -> TextAreaGeometry {
    let two_inset = inset * CONST_TWO;
    let text_width = (rect[2] - rect[0]) - two_inset;
    let available_height = ((rect[3] - rect[1]) - vt18_metric) - two_inset - TOP_BAND;
    let row_step = line_gap + line_height;
    TextAreaGeometry {
        text_width,
        available_height,
        row_step,
    }
}

/// 行预算＝除数槽 ÷ 步长（正支 `ftol` 向零截断 `FUN_6f7712e0`；负支 `0.99999f − v`
/// 后取负＝向下取整对齐）。
///
/// **除数槽取值未裁**（档头未决 1）：字面读 `e2−e0`（框宽 0.461875）得 40，「可用高」
/// 语义读（0.047875）得 4——两读由调用方各算，本函数只做除法。
pub fn row_budget(divisor: f32, row_step: f32) -> i32 {
    let v = divisor / row_step;
    if v >= 0.0 {
        cvttss2si_i32(v)
    } else {
        -cvttss2si_i32(NEG_ALIGN - v)
    }
}

/// 行 `row` 的锚点偏移 `{x, y}`（`TOPLEFT`，y-up 域）：`x = +Inset`、
/// `y = −(Inset + i×步长)`（事实⑥ 第 6 条；`xorps [0x6f95a590]` 符号翻转——内缩 0 时
/// 首行 y 为 `-0.0`）。
pub fn row_anchor_offset(inset: f32, row_step: f32, row: u32) -> [f32; 2] {
    [inset, -(inset + row as f32 * row_step)]
}

/// 行框旗标字（`[+0xc] |= [+0x10] | 2`；`flags_10`＝该行帧 `+0x10` 现值，显式输入）。
pub fn row_flags_c(flags_c: u32, flags_10: u32) -> u32 {
    flags_c | flags_10 | ROW_FLAGS_HIT_EXCLUDE
}
