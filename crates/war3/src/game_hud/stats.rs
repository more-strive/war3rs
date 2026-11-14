//! 槽3 覆盖普查（E-0209① 唯一 ctor 直证面消费）。
use super::SLOT3_CENSUS_EVT;
use crate::hudframes::{route_slot3, slot3_dispatch, Slot3Route};

// ─────────────────────────

/// 槽3 路由普查（39 名绑定帧经 [`route_slot3`] 路由的轨道/占位计数）。
///
/// 帧级=轨道分类（布局轨/组共享/本类分发器）；臂级=本类表 8 体跨已证
/// case 臂逐臂路由——Arm=已证形状臂（效果执行面未证不执行=形状行承载）、
/// Unimplemented=已证入域未证域**显式占位**（不猜原则：本普查只计数，
/// 不执行任何臂）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Slot3Census {
    /// 路由帧数（39 名全量）。
    pub frames: usize,
    /// simple 族布局轨（`Slot3Route::SimpleFamilyLayout`；19——布局域
    /// 登记面，类级直证=E-0209② 总表 slot3=0x6f0bd920）。
    pub layout_track: usize,
    /// 组共享轨道（DialogFamily 4+Generic 2+Item73 2；8）。
    pub group_shared: usize,
    /// 本类分发器轨道（Own 12：引用既有档 4+刀12 本类表 8）。
    pub own_dispatch: usize,
    /// 已证形状臂（Arm；效果执行面未证不执行）。
    pub arms_shape: usize,
    /// 显式占位臂（Unimplemented；已证入域未证不猜）。
    pub arms_placeholder: usize,
}

/// 普查计算（纯函数：绑定名面 → 计数；序无关，可重复调用）。
pub(crate) fn slot3_census(names: &[&'static str]) -> Slot3Census {
    let mut c = Slot3Census::default();
    for &name in names {
        c.frames += 1;
        match route_slot3(name, SLOT3_CENSUS_EVT) {
            Slot3Route::SimpleFamilyLayout => c.layout_track += 1,
            Slot3Route::GroupShared(_) => c.group_shared += 1,
            // Own 轨（Arm/Unimplemented/NoArm/FamilySharedTail/
            // ArchiveReferenced 均 evt 相关或类级引用）→ 轨道归一本类
            // 分发器；引用既有档 4 体（Esc 三 Panel/GameResult）含在
            // own_dispatch，case 面在 E-0167/E-0177 不重复实现。
            _ => c.own_dispatch += 1,
        }
    }
    // 臂级普查：本类表 8 体跨已证 case 臂（每臂=证明在档的分发位，非
    // 事件时序断言）。
    for &name in names {
        let Some(arms) = slot3_dispatch(name) else {
            continue;
        };
        for arm in arms {
            match route_slot3(name, arm.evt) {
                Slot3Route::Unimplemented { .. } => c.arms_placeholder += 1,
                Slot3Route::Arm { .. } => c.arms_shape += 1,
                _ => {}
            }
        }
    }
    c
}
