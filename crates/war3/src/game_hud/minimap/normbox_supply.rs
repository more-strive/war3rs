//! 小地图 NormBox/m72c 真供给层（E-0333 增补 MINIMAP-NORMBOX-EV2 §A1/A2/A3/A4
//! 消费；DOTA-NORMBOX-W R469 写码窗；零 REA job、零 War3.exe 启动/attach、
//! 零运行期探针、零视觉判读）。
//!
//! R345/R351 时代点击链（[`super::click_route`]）的 NormBox 与 m72c 均为调用
//! 方显式输入；本件按 §A4 已闭合对接契约把真供给面接上：
//!
//! - **NormBox 解算（§A1/A2）**：NormBox 产品语义＝小地图框矩形＝CFrame 内嵌
//!   布局锚点系解（矩形四分量帧序 `[y0,x0,y1,x1]`＝E-0140②；勘正②：
//!   `[+0x12c..+0x138]`＝slot11 渲染走查矩形缓存，服务走查比较域）。CMinimap
//!   两锚 ctor 期一次性声明（E-0193 raw＋站钉 `0x6f34aa44..aa63`/`aa68..aaa0`，
//!   写方 `FUN_6f0bd8a0`）：own=6 BOTTOMLEFT←容器 `[+0x41c]` 布局 to=6、
//!   own=2 TOPRIGHT←同容器 to=6，两锚 inv=1；容器 fill CGameUI
//!   （`FUN_6f0bd750(容器布局, CGameUI布局, 1)`）。解算＝锚偏移×分轴定标
//!   [`UiScale`]（`scale_x=W/0.8`、`scale_y=H/0.6`＝`FUN_6f0bc910`，E-0297/
//!   E-0313 对合；§A2 静态参考矩形 800×600 基准＝(9.375, 148.75, 6.875,
//!   145.0) px，**推演值标注**）。**运行期真值＝求解瀑布在布局期产出**（宿主
//!   矩形供给沿留＝R351 显式输入设计沿守）——本面＝闭合证据的确定形等价解，
//!   不冒充运行期观察。
//! - **m72c 域自洽（§A4）**：引擎 M(+0x72c)（[`super::base_matrix::composite`]
//!   槽面产物）定义域＝小地图局部 UI 域（走查平移后域；§A4 沿留②：祖先翻转
//!   位链未逐，无翻译时＝屏幕 UI 域）；产品先 [0,1] 归一 ⇒ 供给方矩阵＝**单
//!   位域矩阵＝局部域矩阵×diag(rect_w, rect_h)**（§A4 契约原文；列主序下即
//!   0/1 两列乘 rect_w/rect_h、常数列不动），rect 取自同一解算箱 ⇒ 箱与矩阵
//!   域结构性自洽（消 R345「双显式输入」域失配面）。单位域组合系乘序重排的
//!   产品级代数等价：与引擎局部域直入路径同值域（精确二进制夹具位型相等，
//!   一般夹具 ~1ulp 级差）。
//! - **OS 域臂（§A3/A4）**：`FUN_6f78a2d0`＝×(0.8f, 0.6f)（E-0313 全体钉；
//!   .rdata `[0x6f97b49c]`/`[0x6f97b498]`）——单源复用
//!   [`crate::game_input::mouse_event::scale_os_to_ui`]；§A4「若调用方持 OS
//!   像素需先过 ×(0.8,0.6) 域」。os_pkt 上游定义＝INPUT-FHDRV-EV2 §H.3 在册
//!   沿留维持，本面不裁。
//!
//! 边界：M(+0x72c) 重建触发链产品承载＝R351 原有沿留维持
//! （[`super::update_chain`]；m_local 由调用方经 [`super::base_matrix::composite`]
//! 槽面供给，本件不触重建链）。退化箱（宽/高 ==0.0）⇒ `None`＝宿主门链宽门
//! outcome（[`super::dispatch::host_gate`]）。验收＝
//! `tests/hud_minimap_normbox_supply_r469.rs`。

use super::click_route::minimap_pan_target;
use super::dispatch::NormBox;
use super::Mat3;
use crate::fdf::layout::UiScale;
use crate::game_input::mouse_event::scale_os_to_ui;

// ─────────────────────────
// CMinimap 锚点声明（§A2 站钉；E-0193 raw 对合）
// ─────────────────────────

/// own=6 BOTTOMLEFT 锚 x 偏移位型（`0x3c19999a`＝+0.009375f）。
pub const ANCHOR_BL_X_BITS: u32 = 0x3c19_999a;
/// own=6 BOTTOMLEFT 锚 y 偏移位型（`0x3be147ae`＝+0.006875f）。
pub const ANCHOR_BL_Y_BITS: u32 = 0x3be1_47ae;
/// own=2 TOPRIGHT 锚 x 偏移位型（`0x3e1851ec`＝+0.14875f）。
pub const ANCHOR_TR_X_BITS: u32 = 0x3e18_51ec;
/// own=2 TOPRIGHT 锚 y 偏移位型（`0x3e147ae1`＝+0.145f）。
pub const ANCHOR_TR_Y_BITS: u32 = 0x3e14_7ae1;
/// own 槽：BOTTOMLEFT=6／TOPRIGHT=2（§A2；`FUN_6f0bd8a0` 六参序 own 槽）。
pub const ANCHOR_SLOT_BOTTOMLEFT: u32 = 6;
pub const ANCHOR_SLOT_TOPRIGHT: u32 = 2;
/// 相对槽 to=6（相对容器 `[+0x41c]` 布局；§A2）。
pub const ANCHOR_REL_SLOT: u32 = 6;
/// invalidate 旗（两锚均 1；§A2）。
pub const ANCHOR_INVALIDATE: u32 = 1;
/// 两锚声明站（`FUN_6f0bd8a0` 调用区间；§A2 站钉）。
pub const ANCHOR_DECL_SITE_BL: (u32, u32) = (0x6f34_aa44, 0x6f34_aa63);
pub const ANCHOR_DECL_SITE_TR: (u32, u32) = (0x6f34_aa68, 0x6f34_aaa0);
/// 相对容器槽 `[EDI+0x41c]`（FRAME[1] 泛容器；§A2／EV56 沿留⑥）。
pub const CONTAINER_OFF: usize = 0x41c;
/// 容器默认锚＝fill CGameUI（`FUN_6f0bd750(容器布局, CGameUI布局, 1)`；§A2）。
pub const CONTAINER_FILL_SITE_FN: u32 = 0x6f0b_d750;
/// wf(+0x3bc) 锚 y 偏移位型（0x3e051eb8＝0.13f 控制台带——§A2 语境面，不入
/// 本解算）。
pub const WF_ANCHOR_Y_BITS: u32 = 0x3e05_1eb8;

/// 锚点声明集（§A2 ctor 期一次性写站的常量承载）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MinimapAnchors {
    /// BOTTOMLEFT（own=6）偏移 `(x, y)`。
    pub bottom_left: (f32, f32),
    /// TOPRIGHT（own=2）偏移 `(x, y)`。
    pub top_right: (f32, f32),
}

impl MinimapAnchors {
    /// 位型常量机械换算（在档 hex 为证据本体；换算规则＝f32 位型直转）。
    #[must_use]
    pub const fn from_bits() -> Self {
        Self {
            bottom_left: (
                f32::from_bits(ANCHOR_BL_X_BITS),
                f32::from_bits(ANCHOR_BL_Y_BITS),
            ),
            top_right: (
                f32::from_bits(ANCHOR_TR_X_BITS),
                f32::from_bits(ANCHOR_TR_Y_BITS),
            ),
        }
    }
}

// ─────────────────────────
// §A2 解算（推演值标注沿守）
// ─────────────────────────

/// NormBox 解算＝锚偏移×分轴定标（§A2 静态参考式：`x0=0.009375·W/0.8` 等；
/// 定标单源＝[`UiScale`]，`from_size(800,600)`⇒(1000,1000)⇒(9.375, 148.75,
/// 6.875, 145.0) px 推演基准）。**运行期真值＝求解瀑布 `FUN_6f0bc910` 布局期
/// 产出**——推演值标注沿守，不冒充运行期观察。
#[must_use]
pub fn norm_box_from_scale(scale: UiScale) -> NormBox {
    let a = MinimapAnchors::from_bits();
    NormBox {
        x0: a.bottom_left.0 * scale.x,
        x1: a.top_right.0 * scale.x,
        y0: a.bottom_left.1 * scale.y,
        y1: a.top_right.1 * scale.y,
    }
}

// ─────────────────────────
// §A4 单位域矩阵
// ─────────────────────────

/// 单位域矩阵＝局部域矩阵×diag(rect_w, rect_h)（§A4 契约原文；列主序
/// `m[3c+r]` 下即列 0（u 列 `m[0..3]`）乘 rect_w、列 1（v 列 `m[3..6]`）乘
/// rect_h、常数列 `m[6..9]` 不动）。`rect_*`＝同一解算箱
/// `x1−x0`／`y1−y0` ⇒ 箱与矩阵域结构性自洽。
#[must_use]
pub fn unit_domain_matrix(m_local: &Mat3, rect_w: f32, rect_h: f32) -> Mat3 {
    let mut m = *m_local;
    m[0] *= rect_w;
    m[1] *= rect_w;
    m[2] *= rect_w;
    m[3] *= rect_h;
    m[4] *= rect_h;
    m[5] *= rect_h;
    m
}

/// 解算箱矩形宽/高（`x1−x0`／`y1−y0`；§A4 diag 组合 rect 语义）。
#[must_use]
pub fn rect_size(b: &NormBox) -> (f32, f32) {
    (b.x1 - b.x0, b.y1 - b.y0)
}

// ─────────────────────────
// 供给面（§A4 对接契约）
// ─────────────────────────

/// 真供给产物：解算箱＋单位域矩阵同源自洽。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MinimapClickSupply {
    /// 解算箱（NormBox；§A4「norm_box 与 (x_px,y_px) 须同域」＝UI 事件坐标域）。
    pub box_: NormBox,
    /// 单位域矩阵（§A4 diag 组合产物；rect 取自 [`Self::box_`]）。
    pub m_unit: Mat3,
}

/// 真供给：宿主 `(host_w, host_h)`（分轴定标入参，[`UiScale::from_size`] 口
/// 径）＋引擎局部域 M(+0x72c)（[`super::base_matrix::composite`] 槽面产物；
/// 重建触发链承载＝R351 沿留维持）→ 解算箱＋单位域矩阵。退化箱（宽或高
/// ==0.0）⇒ `None`＝宿主门链宽门 outcome 结构化不派发。
#[must_use]
pub fn supply(host_w: f32, host_h: f32, m_local: &Mat3) -> Option<MinimapClickSupply> {
    let box_ = norm_box_from_scale(UiScale::from_size(host_w, host_h));
    let (rect_w, rect_h) = rect_size(&box_);
    if rect_w == 0.0 || rect_h == 0.0 {
        return None;
    }
    Some(MinimapClickSupply {
        box_,
        m_unit: unit_domain_matrix(m_local, rect_w, rect_h),
    })
}

/// UI 域点击→相机平移目标（真供给组合；§A4 同域契约＝UI 事件坐标域；数学面
/// 单源复用 [`minimap_pan_target`]——无取整无钳制沿守）。
#[must_use]
pub fn pan_target_supplied(x_px: f32, y_px: f32, s: &MinimapClickSupply) -> Option<[f32; 2]> {
    minimap_pan_target(x_px, y_px, &s.box_, &s.m_unit)
}

/// OS 域臂（§A4「若调用方持 OS 像素需先过 ×(0.8,0.6) 域」；换算单源复用
/// [`scale_os_to_ui`]＝`FUN_6f78a2d0`；os_pkt 上游定义＝INPUT-FHDRV-EV2 §H.3
/// 在册沿留，本面不裁）。
#[must_use]
pub fn pan_target_supplied_os(
    os_x: f32,
    os_y: f32,
    host_w: f32,
    host_h: f32,
    m_local: &Mat3,
) -> Option<[f32; 2]> {
    let (x_px, y_px) = scale_os_to_ui(os_x, os_y);
    let s = supply(host_w, host_h, m_local)?;
    pan_target_supplied(x_px, y_px, &s)
}
