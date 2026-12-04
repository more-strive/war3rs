//! 攻击到期发射体（FUN_6f4eded0）。

use super::*;

/// 到期发射产出（FUN_6f4eded0）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DueLaunchOutcome {
    /// `[owner+0x1e8]==0`：选择体不被调用。
    OwnerGateClosed,
    /// 选择体出参 `<3`→`Execute(target,slot,1,0,0,0)`（param_3=1=远程 flags
    /// 0x180 支；选择体**返回码被丢弃**，只读槽出参）。
    Launch { slot: u32 },
    /// 选择体出参 0xffffffff（未选中）：不发射。
    NoLaunch,
}

/// 到期发射报告。
#[derive(Debug, Clone, PartialEq)]
pub struct DueLaunchReport {
    /// owner（`[this+0x30]`，0→FUN_6f038ae0()）。
    pub owner: u32,
    /// 武器槽选择报告（owner 门关=None）。
    pub select: Option<atk::WeaponSlotSelectReport>,
    pub outcome: DueLaunchOutcome,
}

/// 攻击到期发射体（FUN_6f4eded0：owner=`[this+0x30]`∨FUN_6f038ae0（R31 真算
/// [`owner_fallback_038ae0`]）；`[owner+0x1e8]!=0`→[`atk::weapon_slot_select`]→
/// `槽<3`→Execute）。`select` 仅在 owner
/// 门开后被调用一次（=E-0231 `TimerObjectPresence::obj_1e8_present` 同一门）。
pub fn attack_due_launch<F>(
    owner_30: u32,
    fallback_038ae0: &OwnerFallback038ae0,
    owner_1e8: i32,
    mut select: F,
) -> DueLaunchReport
where
    F: FnMut() -> atk::WeaponSlotSelectReport,
{
    let owner = if owner_30 != 0 {
        owner_30
    } else {
        owner_fallback_038ae0(fallback_038ae0)
    };
    if owner_1e8 == 0 {
        return DueLaunchReport {
            owner,
            select: None,
            outcome: DueLaunchOutcome::OwnerGateClosed,
        };
    }
    let report = select();
    // `local_8 = *param_2`：选中=槽号，未选中=0xffffffff；`local_8 < 3`（无符号）。
    let out_slot = match report.outcome {
        atk::WeaponSlotSelectOutcome::Selected { slot } => slot,
        atk::WeaponSlotSelectOutcome::Failed { .. } => 0xffff_ffff,
    };
    let outcome = if out_slot < 3 {
        DueLaunchOutcome::Launch { slot: out_slot }
    } else {
        DueLaunchOutcome::NoLaunch
    };
    DueLaunchReport {
        owner,
        select: Some(report),
        outcome,
    }
}
