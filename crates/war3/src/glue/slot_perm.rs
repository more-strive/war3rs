//! `CPlayerSlot` 5 组控件使能权限矩阵 `FUN_6f282960` 与外层 `[CPlayerSlot+0x190]` 门（E-0329 C5）。
//!
//! 证据：E-0329 事实⑤（静态跳表 `0x6f282a98` ＋ Unicorn 1,600/1,600 穷举真字节对拍 Q5-MATRIX-1600）：
//! - 外层门（调用点 `FUN_6f29a690` `0x6f29a72a..0x6f29a822`）：`[CPlayerSlot+0x190] != 0`；
//!   为 `0` 时 `Name(0x01)/Team(0x04)/Color(0x08)/Handicap(0x10)` 强制禁用，仅 `Race(0x02)` 仍查询；
//! - 前置门：`[this+0x30] != 0`（`valid`）且 `slot_idx < [this+0x1c]`（`slot_count`），否则恒返 `false`；
//! - 5 组控件布尔公式（总门 `allow_edit = [this+0x0C] != 0`）：
//!   - `0 NameMenu`：`allow_edit && is_host && !is_local && !slot_fixed_player`
//!   - `1 RaceMenu`：`allow_edit && (!is_custom_forces || race_selectable) && can_edit && !is_obs && !is_random_races`
//!   - `2 TeamButton`：`allow_edit && ((!is_custom_forces && can_edit) || is_local)`
//!   - `3 ColorButton`：`allow_edit && !is_custom_forces && can_edit && !is_obs`
//!   - `4 HandicapMenu`：`allow_edit && !is_obs && ((!is_custom_forces && can_edit) || is_local)`

use crate::glue::teamsetup::{SlotRecord9B, TEAM_OBSERVER_SENTINEL};

/// `FUN_6f282960` / `FUN_6f28e9f0` 5 组控件标识与使能位掩码。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum PlayerSlotControl {
    Name = 0,
    Race = 1,
    Team = 2,
    Color = 3,
    Handicap = 4,
}

impl PlayerSlotControl {
    /// 对应 `FUN_6f28e9f0(slot, bit, enabled)` 位掩码（`0x01..=0x10`）。
    pub const fn enable_bit(self) -> u32 {
        match self {
            Self::Name => 0x01,
            Self::Race => 0x02,
            Self::Team => 0x04,
            Self::Color => 0x08,
            Self::Handicap => 0x10,
        }
    }

    pub const fn from_id(id: u32) -> Option<Self> {
        match id {
            0 => Some(Self::Name),
            1 => Some(Self::Race),
            2 => Some(Self::Team),
            3 => Some(Self::Color),
            4 => Some(Self::Handicap),
            _ => None,
        }
    }
}

/// `FUN_6f282960` 房间级权限查询上下文（对应 `this+0x0C/+0x1C/+0x28/+0x30` 与 `FUN_6f281ba0`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotPermissionContext {
    /// `[this+0x30] != 0`：房间槽位表有效。
    pub valid: bool,
    /// `[this+0x1c]`：总槽位数。
    pub slot_count: usize,
    /// `[this+0x0c] != 0`：总可编辑门（5 组控件共同前置）。
    pub allow_edit: bool,
    /// `([this+0x28] & 2) != 0`：自定义势力（Custom Forces）。
    pub is_custom_forces: bool,
    /// `([this+0x28] & 4) != 0`：随机种族（Random Races）。
    pub is_random_races: bool,
    /// `FUN_6f281ba0(slot_idx) != 0`：该槽位是否为自定义势力固定玩家槽。
    pub slot_fixed_player: bool,
}

impl Default for SlotPermissionContext {
    fn default() -> Self {
        Self {
            valid: true,
            slot_count: 12,
            allow_edit: true,
            is_custom_forces: false,
            is_random_races: false,
            slot_fixed_player: false,
        }
    }
}

/// 精确复现 `FUN_6f282960(this, ctrl_id, slot_idx, is_host, is_local)`（E-0329 C5）。
pub fn player_slot_control_enabled(
    ctx: &SlotPermissionContext,
    ctrl_id: u32,
    slot_idx: usize,
    rec: &SlotRecord9B,
    is_host: bool,
    is_local: bool,
) -> bool {
    if !ctx.valid || slot_idx >= ctx.slot_count {
        return false;
    }
    let is_comp = rec.slot_status == 2 && rec.is_computer != 0;
    let can_edit = is_local || (is_host && is_comp);
    let slot_fixed = ctx.is_custom_forces && ctx.slot_fixed_player;
    let is_obs = rec.team == TEAM_OBSERVER_SENTINEL;
    let race_selectable = ((rec.race >> 6) & 1) != 0;
    let allow_edit = ctx.allow_edit;

    match ctrl_id {
        0 => allow_edit && is_host && !is_local && !slot_fixed,
        1 => {
            allow_edit
                && (!ctx.is_custom_forces || race_selectable)
                && can_edit
                && !is_obs
                && !ctx.is_random_races
        }
        2 => allow_edit && ((!ctx.is_custom_forces && can_edit) || is_local),
        3 => allow_edit && !ctx.is_custom_forces && can_edit && !is_obs,
        4 => allow_edit && !is_obs && ((!ctx.is_custom_forces && can_edit) || is_local),
        _ => false,
    }
}

/// 叠加调用点 `FUN_6f29a690` 外层门 `[CPlayerSlot+0x190] != 0`，计算 5 组控件使能位掩码（`0x01..=0x10`）。
///
/// 当 `outer_interactive == false`（`[CPlayerSlot+0x190] == 0`）时，仅 `Race (bit 0x02)` 保留查询，
/// `Name/Team/Color/Handicap` 强制清 0。
pub fn player_slot_control_mask(
    outer_interactive: bool,
    ctx: &SlotPermissionContext,
    slot_idx: usize,
    rec: &SlotRecord9B,
    is_host: bool,
    is_local: bool,
) -> u32 {
    let mut mask = 0u32;
    let ctrls = [
        PlayerSlotControl::Name,
        PlayerSlotControl::Race,
        PlayerSlotControl::Team,
        PlayerSlotControl::Color,
        PlayerSlotControl::Handicap,
    ];
    for ctrl in ctrls {
        if !outer_interactive && ctrl != PlayerSlotControl::Race {
            continue;
        }
        if player_slot_control_enabled(ctx, ctrl as u32, slot_idx, rec, is_host, is_local) {
            mask |= ctrl.enable_bit();
        }
    }
    mask
}
