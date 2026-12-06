//! 资源盖悬停（E-0333 ⑦／落码契约 H9；HUD-W 纯消费写码，2026-12-05）。
//!
//! - 绑定 `FUN_6f3b4720(盖, 5, 6, 处理器)`＝三字段写：`[盖+0x128]`=5（进入
//!   事件码）、`[盖+0x12c]`=6（离开事件码）、`[盖+0x124]`=处理器；
//! - 进入支（盖 vt `+0x5c`＝`FUN_6f3a2460`）：CGameUI `+0x1ac` 字段为 0 ⇒ 不
//!   投递；处理器在场 ⇒ 静态事件 `{+8=进入码,+0xc=盖}` 投递处理器 →
//!   `FUN_6f3a7400`；
//! - 离开支（vt `+0x60`＝`FUN_6f3a29c0`，不看该字段）⇒ 静态事件 `{+8=离开码}`；
//! - 悬停处理 `FUN_6f3a7400` 四门（E-0333 增补 Q3 emu §2 V6 对拍）：本机
//!   观察者门≠0 ⇒ 即返；偏好 0x2a 关 ⇒ 止于偏好门；**tooltip 帧惰取空 ⇒
//!   静**（HUD-W3 补门——原模型缺此门，`HoverEnv::tooltip_frame`==0 承载）；
//!   事件码 5 ⇒ tooltip（构建体 `FUN_6f3ac2c0`——Q3 帧本体已消费
//!   `tooltip_frame::replay_build`，屏上不造）；事件码 6 ⇒ tooltip 帧
//!   `[+0x90]`=0、vt+0x64、资源条悬停旗 `+0x158`／`+0x15c` 清零。
//!
//! **有意口径**：盖 `+0x70` 帧的 `[+0x90]`=1／vt+0x68 调用（字节钉
//! `0x6f3a2463..0x6f3a2476`）未在执行台覆盖（探针盖 +0x70=0）——不落。
//!
//! 验收＝`tests/battle_hud_e0333.rs`（hudres-emu §9；hudres-static §3f）。

/// 盖绑定体 `FUN_6f3b4720`。
pub const BIND_VA: u32 = 0x6f3b_4720;
/// 进入事件码字段 `[盖+0x128]`。
pub const ENTER_CODE_OFF: usize = 0x128;
/// 离开事件码字段 `[盖+0x12c]`。
pub const LEAVE_CODE_OFF: usize = 0x12c;
/// 处理器字段 `[盖+0x124]`。
pub const HANDLER_OFF: usize = 0x124;
/// 盖 vt 进入槽。
pub const ENTER_SLOT_OFF: usize = 0x5c;
/// 盖 vt 离开槽。
pub const LEAVE_SLOT_OFF: usize = 0x60;
/// 进入体 `FUN_6f3a2460`。
pub const ENTER_VA: u32 = 0x6f3a_2460;
/// 离开体 `FUN_6f3a29c0`。
pub const LEAVE_VA: u32 = 0x6f3a_29c0;
/// 悬停处理体 `FUN_6f3a7400`。
pub const HOVER_HANDLER_VA: u32 = 0x6f3a_7400;
/// 进入支所需 CGameUI 字段 `[CGameUI+0x1ac]`。
pub const CUI_FIELD_OFF: usize = 0x1ac;
/// 偏好 0x2a（tooltip 开关；偏好域 id）。
pub const PREFERENCE_ID: u32 = 0x2a;
/// 静态事件对象（`+8` 码、`+0xc` 盖）。
pub const EVENT_OBJECT_VA: u32 = 0x6fb6_9bb8;
/// tooltip 帧显隐位字段。
pub const TOOLTIP_FLAG_OFF: usize = 0x90;
/// 资源条悬停旗字段。
pub const BAR_HOVER_FLAG_OFF: usize = 0x158;
/// 资源条悬停盖字段。
pub const BAR_HOVER_COVER_OFF: usize = 0x15c;

/// 资源盖绑定态（三字段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResourceCover {
    /// 进入事件码 `[盖+0x128]`。
    pub enter_code: u32,
    /// 离开事件码 `[盖+0x12c]`。
    pub leave_code: u32,
    /// 处理器 `[盖+0x124]`（0＝无）。
    pub handler: u32,
}

/// 绑定体 `FUN_6f3b4720(盖, 进入码, 离开码, 处理器)`：三字段写。
pub fn bind_cover(cover: &mut ResourceCover, enter: u32, leave: u32, handler: u32) {
    cover.enter_code = enter;
    cover.leave_code = leave;
    cover.handler = handler;
}

/// 悬停环境（偏好／CGameUI 字段／观察者门／tooltip 帧／资源条悬停旗）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HoverEnv {
    /// 偏好 0x2a 开。
    pub pref_on: bool,
    /// CGameUI `+0x1ac` 字段非 0。
    pub cui_field_nonzero: bool,
    /// 本机观察者门≠0。
    pub observer: bool,
    /// tooltip 帧。
    pub tooltip_frame: u32,
    /// tooltip 帧 `[+0x90]`。
    pub tooltip_flag: u32,
    /// 资源条悬停旗 `+0x158`／悬停盖 `+0x15c`。
    pub bar_hover: (i32, u32),
}

/// 悬停链调用记录面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoverOp {
    /// 静态事件投递处理器（事件码）。
    Deliver {
        /// 事件码（`+8`）。
        code: u32,
    },
    /// tooltip 构建（`FUN_6f3ac2c0`；内部未证）。
    Tooltip,
    /// tooltip 帧隐（`[+0x90]`=0、vt+0x64）。
    HideTooltip,
}

/// 悬停处理 `FUN_6f3a7400`：观察者门≠0 即返；偏好关即返；tooltip 帧惰取空
/// （`tooltip_frame`==0）即返（E-0333 增补 Q3 emu §2 V6——HUD-W3 补门）；码 5
/// 建 tooltip、码 6 隐 tooltip 并清资源条悬停旗；其余码未证不落。
fn handle(code: u32, env: &mut HoverEnv, out: &mut Vec<HoverOp>) {
    if env.observer || !env.pref_on {
        return;
    }
    if env.tooltip_frame == 0 {
        return; // 惰取 FUN_6f34f8b0 空 ⇒ 静（V6 四门之三）
    }
    if code == 5 {
        out.push(HoverOp::Tooltip);
    } else if code == 6 {
        out.push(HoverOp::HideTooltip);
        env.tooltip_flag = 0;
        env.bar_hover = (0, 0);
    }
}

/// 进入支 `FUN_6f3a2460`：CGameUI `+0x1ac` 字段为 0 ⇒ 不投递；否则处理器在场
/// 时投递静态事件并进悬停处理。
pub fn enter(cover: &ResourceCover, env: &mut HoverEnv, out: &mut Vec<HoverOp>) {
    if !env.cui_field_nonzero || cover.handler == 0 {
        return;
    }
    out.push(HoverOp::Deliver {
        code: cover.enter_code,
    });
    handle(cover.enter_code, env, out);
}

/// 离开支 `FUN_6f3a29c0`（不看 CGameUI 字段）：处理器在场时投递并进悬停处理。
pub fn leave(cover: &ResourceCover, env: &mut HoverEnv, out: &mut Vec<HoverOp>) {
    if cover.handler == 0 {
        return;
    }
    out.push(HoverOp::Deliver {
        code: cover.leave_code,
    });
    handle(cover.leave_code, env, out);
}
