//! CToolTipWar3 tooltip 帧·渲染单元格/图标格/子格/背板类型（E-0333 HUD-EV3 Q3；
//! 2026-12-11 自 `tooltip_frame.rs` 外移）。

use super::*;

// ─────────────────────────
// 渲染/图标承载
// ─────────────────────────

/// 渲染格（CSimpleRender＋显式输入读数面）。
///
/// [`height`]＝vt+0x1c getter、[`width_measure`]＝`FUN_6f0c0580` 测宽（两体
/// 执行台为替身桩、逐式未转录——显式输入）；[`width`]＝`FUN_6f0bd960` 写面
/// （派生 ctor 三连 0.21 承载）。
#[derive(Debug, Clone, PartialEq)]
pub struct RenderCell {
    /// CSimpleRender 实体（缓冲/TextLength/容量/引用/色——见
    /// [`simple_render`]）。
    pub render: SimpleRender,
    /// vt+0x1c 高度 getter 读数（显式输入）。
    pub height: f32,
    /// 测宽体读数（显式输入）。
    pub width_measure: f32,
    /// 宽 setter 写面（`FUN_6f0bd960`）。
    pub width: f32,
}

impl RenderCell {
    /// 合成格（emu rig 形：cap+1 缓冲、指定高/测宽）。
    pub fn synthetic(height: f32, width_measure: f32, cap: u32) -> Self {
        Self {
            render: SimpleRender::with_buffer(cap, 0),
            height,
            width_measure,
            width: 0.0,
        }
    }

    /// 写站直通（返回 [`simple_render::WriteTextRecord`]）。
    pub fn write_text(&mut self, src: Option<&[u8]>) -> simple_render::WriteTextRecord {
        self.render.write_text(src)
    }

    /// 缓冲有效串。
    pub fn text(&self) -> Option<&[u8]> {
        self.render.text()
    }
}

/// 图标格（`[icon+0x14]`＝皮肤序缓存，ctor −1）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconCell {
    /// 皮肤序缓存（−1＝未定）。
    pub skin_seq: i32,
}

impl Default for IconCell {
    fn default() -> Self {
        Self { skin_seq: -1 }
    }
}

/// 子对象格（`[+0x150]`；0x160B，flag 参≠0 才建）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChildCell {
    /// 子对象高（getter 未钉——显式输入；向量缺席＝0 承载）。
    pub height: f32,
}

// ─────────────────────────
// 背景描述体（E-0333 增补（HUD-EV5）§E：FUN_6f0c30a0 实例面）
// ─────────────────────────

/// bg 描述体 sstr 槽1（边名）偏移 `[bg+0x14]`。
pub const BG_SSTR_BORDER_OFF: usize = 0x14;
/// bg 描述体 sstr 槽2（底名）偏移 `[bg+0x20]`。
pub const BG_SSTR_BACKGROUND_OFF: usize = 0x20;
/// bg 描述体 alpha 偏移 `[bg+0x2c]`。
pub const BG_ALPHA_OFF: usize = 0x2c;
/// bg 描述体旗偏移 `[bg+0x30]`。
pub const BG_FLAG_OFF: usize = 0x30;
/// bg 描述体比例偏移 `[bg+0x38]`。
pub const BG_SCALE_OFF: usize = 0x38;
/// bg 描述体四角内缩基偏移 `[bg+0x40..+0x4c]`（4×dword）。
pub const BG_INSETS_OFF: usize = 0x40;
/// bg 附着体 `FUN_6f0b9e10`（14 条：`FUN_6f0c3650` 附着＋`[tip+0xcc]=bg`）。
pub const BG_ATTACH_VA: u32 = 0x6f0b_9e10;
/// ctor 缺省比例位型 0x3ccccccd＝0.025（`FUN_6f0c30a0` 站 `0x6f0c3166`）。
pub const BG_SCALE_CTOR_BITS: u32 = 0x3ccc_cccd;

/// ToolTipBorder 背景描述体实例面（`FUN_6f0c30a0` ctor 60 条＋基 ctor
/// `FUN_6f384770` 调用侧覆写终值形；E-0333 增补（HUD-EV5）§E）。九宫通用形
/// ＝E-0223④ 实例化：EdgeFile 8 等分条／边片宽高＝`scale`（BackgroundSize
/// 0.01）／背景中块＝四角内缩矩形／双边名 `ToolTipBorder`·
/// `ToolTipBackground`。
#[derive(Debug, Clone, PartialEq)]
pub struct TooltipBg {
    /// sstr 槽1 边名（`[+0x14]`，`FUN_6f051310` intern→vt 0x6f9566c4）。
    pub border_name: String,
    /// sstr 槽2 底名（`[+0x20]`，同 intern 面）。
    pub background_name: String,
    /// `[+0x2c]` alpha（ctor 清零→调用侧 0xff）。
    pub alpha: u32,
    /// `[+0x30]` 旗（ctor 清零→调用侧 1）。
    pub flag: u32,
    /// `[+0x38]` 比例（ctor 缺省 0.025→**调用侧覆写 0.01 终值**——两值并存
    /// 如实登记：EV3 摘要句「+0x38=0.01」＝覆写后终值）。
    pub scale: f32,
    /// `[+0x40..+0x4c]` 四角内缩（ctor 清零→调用侧 0.0019×4；地址序
    /// `[+0x40,+0x44,+0x48,+0x4c]`——四值相等，语义序〔左上右下〕映射未钉
    /// ＝无观察差）。
    pub corner_insets: [f32; 4],
}

impl TooltipBg {
    /// ctor 缺省面（`FUN_6f0c30a0`：双 sstr 槽 intern＋`+0x38` 缺省
    /// 0.025＋`+0x2c/+0x30/+0x3c..+0x4c` 清零）。
    pub fn ctor(border_name: &str, background_name: &str) -> Self {
        TooltipBg {
            border_name: border_name.to_string(),
            background_name: background_name.to_string(),
            alpha: 0,
            flag: 0,
            scale: f32::from_bits(BG_SCALE_CTOR_BITS),
            corner_insets: [0.0; 4],
        }
    }

    /// 调用侧覆写终值面（基 ctor `FUN_6f384770` 建帧链站序
    /// `0x6f38483e..0x6f384871`：alpha 0xff→旗 1→比例 0.01→四角
    /// 0.0019×4）→附着体 [`BG_ATTACH_VA`]→`[tip+0xcc]`。
    pub fn install_call_site_overrides(&mut self) {
        self.alpha = BG_ALPHA;
        self.flag = 1;
        self.scale = BG_SCALE;
        self.corner_insets = [f32::from_bits(BG_CORNER_BITS); 4];
    }
}
