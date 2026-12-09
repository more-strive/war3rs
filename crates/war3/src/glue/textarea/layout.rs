//! `CTextArea` 行框布局面（E-0325 增补四事实③ E-static 定谳，CHAT-HIST2-W，2026-12-09）。
//!
//! 宽/高 setter＝写因子＋尾跳 `FUN_6f0bd630(0)`（失效环头插＝摘出重插环首）——**不重算、
//! 不清 `+0x54` 有效位、矩形留旧值**；尺度 setter `FUN_6f0bd7e0`＝`|Δ|≥2^-22` 才清
//! `+0x54`、写 `+0x60`、尾跳同体。重算只发生在消费点拉取（布局槽 1 `FUN_6f0bd240`→
//! 四分量瀑布 `FUN_6f0bc910`→槽 3 `FUN_6f0bd920` 提交 `+0x54=1`）或环泵
//! `FUN_6f0bd6b0→FUN_6f0bd280`（环尾待重算布局逐个求值）。
//!
//! 环内头插序（前驱/后继互指）与多帧泵序不在本模型——以 `in_ring` 布尔承载环成员；
//! 几何产物（瀑布求值）由调用方经 [`LazyRect::pull`] 的求值闭包注入（行框＝
//! [`super::geometry::row_rect`]）。
//!
//! 摘要行（E-static 末条）：宽/高 setter 只写因子并 `FUN_6f0bd630(0)` 入环——不重算、
//! 不清 +0x54（矩形留旧值、GetRect 照旧上报）；重算发生在消费点拉取或环泵。

/// 槽5 尺度 setter 的 ε 变化门（`FUN_6f0bd7e0` 常数 2.3841858e-07＝2^-22；
/// `fdf::layout::RECT_EPS` 同体读法）。单源复用 [`crate::fdf::layout::scale_changed`]。
pub use crate::fdf::layout::scale_changed as scale_changed_e2m22;

/// 行框布局面纯核（字段注释带 `+0xNN` 原版偏移；布局对象＝帧 `+0x34` 起）。
#[derive(Debug, Clone, PartialEq)]
pub struct LazyRect {
    /// `+0x58` 宽因子（`FUN_6f0bd960`＝SetWidth 写入）。
    pub width_factor: f32,
    /// `+0x5c` 高因子（`FUN_6f0bd7c0`＝SetHeight 写入）。
    pub height_factor: f32,
    /// `+0x60` 尺度（`FUN_6f0bd7e0` 写入）。
    pub scale: f32,
    /// `+0x54` 有效位（瀑布成功提交才置 1；宽/高 setter 不清）。
    pub valid: bool,
    /// `+0x44..+0x53` 四分量 `{c0,c1,c2,c3}`（旧值保留到下次提交）。
    pub rect: [f32; 4],
    in_ring: bool,
}

impl Default for LazyRect {
    fn default() -> Self {
        Self {
            width_factor: 0.0,
            height_factor: 0.0,
            scale: 0.0,
            valid: false,
            rect: [0.0; 4],
            in_ring: false,
        }
    }
}

impl LazyRect {
    pub fn new() -> Self {
        Self::default()
    }

    /// `FUN_6f0bd960(v)`（SetWidth）：写 `+0x58` → 尾跳 `FUN_6f0bd630(0)`——环成员标记
    /// （摘出重插环首；序不建模），矩形与有效位不动。
    pub fn set_width(&mut self, v: f32) {
        self.width_factor = v;
        self.ring_reinsert();
    }

    /// `FUN_6f0bd7c0(v)`（SetHeight）：写 `+0x5c` → 尾跳 `FUN_6f0bd630(0)`，同上。
    pub fn set_height(&mut self, v: f32) {
        self.height_factor = v;
        self.ring_reinsert();
    }

    /// `FUN_6f0bd7e0(v)`（尺度 setter）：`|Δ| ≥ 2^-22` 才清 `+0x54`、写 `+0x60`、
    /// 尾跳 `FUN_6f0bd630(0)`；ε 内不动作。
    pub fn set_scale(&mut self, v: f32) {
        if !scale_changed_e2m22(self.scale, v) {
            return;
        }
        self.scale = v;
        self.valid = false;
        self.ring_reinsert();
    }

    /// `FUN_6f0bd630(0)` 形：已在环则先摘出，再头插失效环 `0x6fb6641c`（本模型以
    /// `in_ring` 承载成员；头插序沿留）。
    fn ring_reinsert(&mut self) {
        self.in_ring = true;
    }

    /// 环成员（待重算标记集合——非即时重算）。
    pub fn in_ring(&self) -> bool {
        self.in_ring
    }

    /// 消费点拉取（布局槽 1 求值编排→瀑布→槽 3 提交形）：矩形取 `eval` 产物、
    /// `+0x54=1`、出环（环泵 `FUN_6f0bd6b0` 逐个等价）。`eval`＝几何产物注入
    /// （行框＝[`super::geometry::row_rect`]）。
    pub fn pull(&mut self, eval: impl FnOnce() -> [f32; 4]) -> [f32; 4] {
        self.rect = eval();
        self.valid = true;
        self.in_ring = false;
        self.rect
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// V-H2-5：求值后 `SetWidth(0.2)` 不拉取——因子即写、`+0x54` 仍 1、矩形留旧值
    /// （c3 0.42975）；拉取一次后 c3＝0.214375、环清空。
    #[test]
    fn v_h2_5_lazy_setter_keeps_old_rect_until_pull() {
        let c1 = 0.014_375_f32;
        let mut r = LazyRect {
            width_factor: f32::from_bits(0x3ed4_ac08), // 0.415375
            height_factor: 0.01,
            scale: 0.0,
            valid: false,
            rect: [-0.452_5, c1, -0.442_5, 0.429_75],
            in_ring: false,
        };
        // TOPLEFT 求值形：c3 = c1 + 宽因子（求值闭包取因子快照——瀑布读因子后求值）。
        let eval = |r: &LazyRect| {
            let w = r.width_factor;
            [r.rect[0], r.rect[1], r.rect[2], r.rect[1] + w]
        };
        // 初次求值（ctor 后首拉）。
        let rect0 = eval(&r);
        r.pull(|| rect0);
        assert!(r.valid);
        assert!(!r.in_ring());
        // SetWidth(0.2)：因子即写、有效位不动、矩形留旧值、入环。
        r.set_width(0.2);
        assert_eq!(r.width_factor.to_bits(), 0.2f32.to_bits());
        assert!(r.valid, "宽/高 setter 不清 +0x54");
        assert_eq!(r.rect[3].to_bits(), 0.429_75f32.to_bits(), "矩形留旧值");
        assert!(r.in_ring(), "FUN_6f0bd630(0) 入失效环");
        // 拉取（消费点）：矩形更新、环清空（c3＝f32(c1+0.2)，证据十进制读数按值断言）。
        let rect1 = eval(&r);
        let got = r.pull(|| rect1);
        assert!((got[3] - 0.214_375).abs() < 1e-6, "c3 ≈ c1 + 0.2");
        assert!(r.valid && !r.in_ring());
        // 环泵等价：再次标脏后即待重算成员。
        r.set_height(0.02);
        assert!(r.in_ring());
    }

    /// 尺度 setter ε 门：`|Δ|≥2^-22` 才动作（清 `+0x54`）；ε 内零动作。
    #[test]
    fn scale_setter_epsilon_gate() {
        let mut r = LazyRect {
            valid: true,
            scale: 1.0,
            ..LazyRect::default()
        };
        r.set_scale(1.0 + 1e-9);
        assert!(r.valid && !r.in_ring(), "ε 内不动作");
        r.set_scale(1.5);
        assert!(!r.valid, "≥ε 清 +0x54");
        assert_eq!(r.scale.to_bits(), 1.5f32.to_bits());
        assert!(r.in_ring());
    }
}
