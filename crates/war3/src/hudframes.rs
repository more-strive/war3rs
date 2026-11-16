//! 对局 HUD 帧族静态契约（E-0209 P2 写码刀5）。
//!
//! 证据锚：docs/evidence/e0209.md 五事实（注册表 39 项复算/RTTI 全链/
//! 槽3 四组共享+12 分发器/slot55 133 锚×FDF 互证/39 名↔FDF 档映射）。
//! slot55 锚名全表与 FrameDef 86 档生效源细节归消费窗（摘要 §逐类/§①）。

/// 名→工厂注册表（E-0165 §⑤；0x6fb69720..0x6fb698f4，stride 0xc {名,工厂,0}）。
pub const REGISTRY_BASE: u32 = 0x6fb6_9720;
pub const REGISTRY_LEN: usize = 39;
pub const REGISTRY_STRIDE: usize = 0xc;

/// 槽3 共享面四组（事实③）。
pub const SLOT3_DIALOG_FAMILY: u32 = 0x6f0a_c020; // CDialog 族共享（事件分发器）
pub const SLOT3_GENERIC: u32 = 0x6f09_b470; // 屏族通用（向 this+0x20 基线转发）
pub const SLOT3_SIMPLE_FAMILY: u32 = 0x6f0b_d920; // simple 族 19 类——非事件分发器：
                                                  // 布局矩形事件施加面（this[0x15]=1; 写 this+0x44..+0x50=E-0140 CLayoutFrame
                                                  // 矩形域; this[0x19] 门→FUN_6f0bc8d0 失效触发邻位）。
pub const SLOT3_ITEM73: u32 = 0x6f29_6600; // Quest 列表项族（可见位谓词∧evt==3→槽19）

/// 39 类总表（事实②；`s55=0` 表示无 slot55——simple 族 19 类）。
/// 字段：名、分配包装、对象大小、ctor、主 vtable、主表槽数、槽3、slot55。
#[derive(Debug, Clone, Copy)]
pub struct HudFrame {
    pub name: &'static str,
    pub wrap: u32,
    pub size: u32,
    pub ctor: u32,
    pub vt: u32,
    pub slots: u32,
    pub slot3: u32,
    pub slot55: u32,
}

/// 槽3 分组判定（四组共享 + 本类分发器=其余）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot3Kind {
    DialogFamily,
    Generic,
    SimpleFamily,
    Item73,
    /// 本类分发器（事实③ 8 体 + 引用既有档 4 体）。
    Own,
}

pub fn slot3_kind(f: &HudFrame) -> Slot3Kind {
    match f.slot3 {
        SLOT3_DIALOG_FAMILY => Slot3Kind::DialogFamily,
        SLOT3_GENERIC => Slot3Kind::Generic,
        SLOT3_SIMPLE_FAMILY => Slot3Kind::SimpleFamily,
        SLOT3_ITEM73 => Slot3Kind::Item73,
        _ => Slot3Kind::Own,
    }
}
// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::hudframes::* 经 re-export 路径零变） =====

pub mod cgameui;
pub mod frames;
pub mod slot3;
pub mod slot3_events;

pub use cgameui::*;
pub use frames::*;
pub use slot3::*;
pub use slot3_events::*;
