//! 小地图左键交互运行态：按下捕获 → 拖动连续换算 → 释放/离窗/失焦/模态解捕获
//! （E-0333 §Q2② 按下体 `FUN_6f3a2e10`、拖拽体 `FUN_6f3a2fa0`、释放体
//! `FUN_6f3a30d0`；minimap-emu §4 相机移动体 `FUN_6f3a0250` 消费；零新
//! REA job、零原版启动、零运行期探针）。
//!
//! 证据口径：
//! - 按下体：左键门通过后写捕获钮 `[this+0x60c]`；读鼠标 `(u,v)` 经
//!   M(+0x72c) 内联算世界点并派发事件。产品在模态/非在局以外才进入本机，
//!   命中框由 [`MinimapScreenRect`]（与 `frame_run::map_rect` 单一源）判定。
//! - 拖拽体：捕获钮非零且 CGameUI 门通过时，以同一 M(+0x72c) 由鼠标原始
//!   坐标连续算世界点并派发；不做框内钳制。产品把每次目标交给
//!   `WorldEntryChain::camera_pan_to`（`PanCameraTo` 产品面 FUN_6f344420）。
//! - 释放体：仅释放与捕获钮相同的按钮；离窗、失焦、模态、非在局同样解
//!   捕获（产品显式调用 [`MinimapInputState::cancel_capture`]）。
//! - 选择隔离：小地图按下/拖动由本状态捕获，产品左键分流不再落
//!   `world_left_click`，本模块不触碰任何选择模型。
//!
//! **证据阻塞（显式输入沿留）**：实时 M(+0x72c) 需重建链三基矩阵（其中
//! `FUN_6f1a8330` 体未转录且三槽既有元素未取证）——本模块不猜矩阵；调用方
//! 以 [`MinimapInputState::new`] 显式供给局部域矩阵。`None` 时按下仍捕获
//! （不穿透背后单位），目标返回 [`MinimapPanTarget::MatrixAbsent`]＝结构化
//! 不派发，如实记录。世界目标换算复用 [`super::normbox_supply::supply`] 与
//! [`super::normbox_supply::pan_target_supplied`]（UI 域点：`y_px` 自底向上
//! 换算 `host_h - y`；不另造逆阵公式）。
//!
//! 口径注记：引擎点击事件体 `FUN_6f3a4aa0` 路由到选取/小地图 ping，而
//! `PanCameraTo` 在拖拽事件 `0x10065` 的相机移动体；本产品按当前任务要求
//! 左键按下即以同一世界点驱动 `PanCameraTo` 并支持连续拖动，未伪造点击
//! 事件体/右键指令分支（证据缺口见任务记录）。

use super::dispatch::NormBox;
use super::normbox_supply::{norm_box_from_scale, pan_target_supplied, supply};
use super::Mat3;
use crate::fdf::layout::UiScale;
use crate::glue::mousehit::{rect_contains, HitRect};

/// 小地图按下/拖动接收按钮（`[evt+0x10]` 左键值 1；E-0333 点击体门）。
pub const BUTTON_LEFT: u32 = 1;

/// 小地图屏上命中矩形（ctx 像素、y 向下；与 `frame_run::map_rect` 单一源）。
/// 由锚点偏移 × 分轴 [`UiScale`] 解算，顶部/底部换算自 NormBox 底向上坐标。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MinimapScreenRect {
    pub x0: f32,
    pub top: f32,
    pub x1: f32,
    pub bottom: f32,
}

impl MinimapScreenRect {
    /// 宿主 `(host_w, host_h)`（ctx 像素）→ 屏上矩形；与 R469 解算箱同源。
    #[must_use]
    pub fn from_host(host_w: f32, host_h: f32) -> Self {
        let box_: NormBox = norm_box_from_scale(UiScale::from_size(host_w, host_h));
        Self {
            x0: box_.x0,
            top: host_h - box_.y1,
            x1: box_.x1,
            bottom: host_h - box_.y0,
        }
    }

    /// `[x0, top, x1, bottom]`（y 向下窗口/ctx 像素）。
    #[must_use]
    pub fn rect(self) -> [f32; 4] {
        [self.x0, self.top, self.x1, self.bottom]
    }

    /// 闭区间命中（退化框不命中；同 `dispatch` 自命中门形状）。
    #[must_use]
    pub fn contains(self, [x, y]: [f32; 2]) -> bool {
        if self.x1 <= self.x0 || self.bottom <= self.top {
            return false;
        }
        rect_contains(
            &HitRect {
                x0: self.x0,
                x1: self.x1,
                y0: self.top,
                y1: self.bottom,
            },
            x,
            y,
        )
    }
}

/// 左键按下后的目标结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MinimapPress {
    /// 框外（或非左键）：不捕获、不消费，调用方落回既有路径。
    NotHit,
    /// 框内：已写捕获钮；`target` 为本帧目标状态。
    Captured { target: MinimapPanTarget },
}

/// 捕获中拖动结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MinimapDrag {
    /// 未捕获：不消费。
    Idle,
    /// 捕获中：按鼠标原始坐标连续求目标（无框内钳制）。
    Move { target: MinimapPanTarget },
}

/// 世界目标或结构化缺席原因。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MinimapPanTarget {
    /// M(+0x72c) 世界点（已扣除逐项换算：norm→单位域矩阵）。
    World([f32; 2]),
    /// 局部域矩阵未供给（实时重建链取证阻塞）。
    MatrixAbsent,
    /// 宿主尺度致解算箱退化（`supply` 返回 `None`）。
    DegenerateBox,
}

/// 小地图左键交互状态（捕获钮 `[this+0x60c]` 的产品承载）。
#[derive(Debug, Clone, Default)]
pub struct MinimapInputState {
    m_local: Option<Mat3>,
    captured: Option<u32>,
}

impl MinimapInputState {
    /// `m_local`＝M(+0x72c) 引擎局部域矩阵（小地图局部像素→世界）；
    /// `None`＝实时重建矩阵缺席，结构化不派发。
    #[must_use]
    pub fn new(m_local: Option<Mat3>) -> Self {
        Self {
            m_local,
            captured: None,
        }
    }

    /// 当前捕获钮（`[this+0x60c]`；None＝未捕获）。
    #[must_use]
    pub fn captured_button(&self) -> Option<u32> {
        self.captured
    }

    /// 是否持有捕获。
    #[must_use]
    pub fn is_captured(&self) -> bool {
        self.captured.is_some()
    }

    /// 显式供给的局部域矩阵（诊断/日志用）。
    #[must_use]
    pub fn m_local(&self) -> Option<&Mat3> {
        self.m_local.as_ref()
    }

    /// 按下（左键）：框内才写捕获；目标走真供给链 [`Self::target`]。
    pub fn press(&mut self, button: u32, point: [f32; 2], host: [f32; 2]) -> MinimapPress {
        if button != BUTTON_LEFT {
            return MinimapPress::NotHit;
        }
        if !MinimapScreenRect::from_host(host[0], host[1]).contains(point) {
            return MinimapPress::NotHit;
        }
        self.captured = Some(button);
        MinimapPress::Captured {
            target: self.target(point, host),
        }
    }

    /// 拖动：仅捕获中响应；坐标可越出小地图框（拖拽体无框内门）。
    pub fn drag(&mut self, point: [f32; 2], host: [f32; 2]) -> MinimapDrag {
        if self.captured.is_none() {
            return MinimapDrag::Idle;
        }
        MinimapDrag::Move {
            target: self.target(point, host),
        }
    }

    /// 释放：仅同钮释放捕获（异钮不改变捕获状态）。
    pub fn release(&mut self, button: u32) -> bool {
        if self.captured == Some(button) {
            self.captured = None;
            true
        } else {
            false
        }
    }

    /// 离窗/失焦/模态/非在局解捕获（返回是否确有捕获被清除）。
    pub fn cancel_capture(&mut self) -> bool {
        self.captured.take().is_some()
    }

    /// 屏点（ctx 像素、y 向下）→ 世界目标或结构化缺席。换算：
    /// `supply(host)` 解算箱＋单位域矩阵；`y_px = host_h - y`（NormBox
    /// 底向上）→ [`pan_target_supplied`] → `click_world` 同式。
    fn target(&self, point: [f32; 2], host: [f32; 2]) -> MinimapPanTarget {
        let Some(m_local) = self.m_local.as_ref() else {
            return MinimapPanTarget::MatrixAbsent;
        };
        let Some(supplied) = supply(host[0], host[1], m_local) else {
            return MinimapPanTarget::DegenerateBox;
        };
        match pan_target_supplied(point[0], host[1] - point[1], &supplied) {
            Some(world) => MinimapPanTarget::World(world),
            None => MinimapPanTarget::DegenerateBox,
        }
    }
}
