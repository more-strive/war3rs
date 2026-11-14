//! F-GLUE-BNET Battle.net 屏幕族静态面（E-0118 两轮取证的产品面）。
//!
//! 证据：E-0118（事实①-③+二轮 case 逐语义；摘要
//! `evidence/summaries/e0118-bnet-family.txt` §1 类表活档、
//! `evidence/summaries/e0118-case-semantics.txt` 101 case 全表）、
//! E-0102（下行注册对直闭：[15] Main regs=10/[16] Chatroom regs=0）、
//! E-0094（上冒族 34/35→父 52/53——Chatroom 零控件注册的机制面）、
//! E-0052（FUN_6f318130=CFadeTimer 勘误互证）、E-0008（弹窗原语 FUN_6f090b00）。
//!
//! 只做**静态表**：33 类 RTTI 双表（主表 off=0 + 次 9 槽接口表 off=0xb4，
//! +0xb4=dword[0x2d] 实证——ctor 内次表写点）、槽数分层、屏板头 6 槽基座、
//! 三屏 slot3 case 全表 101 路（Main 26/Chatroom 8+3 空消费/ChatPanel 67）、
//! Chatroom 入场门、注册对交叉锚。未取证面不实现：case 分发/面板装入/网络面
//! 的**运行时行为**。
//!
//! ChatPanel 67 路深语义名表 [`CHATPANEL_CASE_SEMANTICS`]
//! （E-0118 case 语义摘要消费，2026-11-12 消费窗线三②）：串锚/实名消费锚
//! 落业务名（BNET_* 搜索族、/w /f 命令族、CLAN_RANK、CControlSet 挂接体
//! FUN_6f7c0e00=E-0070 ③、FUN_6f291d50=E-0160 选中 getter、FUN_6f098390=
//! AddChild=E-0017）；不可证处 `name: None` 形状级。E-0118 二轮未决①
//! 「约 40 路深语义名」就此按摘要可证面落名，运行期面仍沿留。
//!
//! 勘误锚（E-0118 自 record）：FUN_6f318130 = CFadeTimer 构造（[0xc]=0.01、
//! [0xd]=2），非"网络面注册"——Main/Chatroom ctor 内嵌渐隐计时器成员。

/// 次接口表偏移（COL off=0xb4=+0xb4=dword[0x2d]；E-0118 事实①全族化）。
pub const SUB_TABLE_OFFSET: u32 = 0xb4;
/// 次接口表槽数（全族统一 9 槽）。
pub const SUB_TABLE_SLOTS: u32 = 9;

// ---------------------------------------------------------------------------
// 屏板头 6 槽基座（E-0118 事实②；与 NetGlue 屏的差异锚：slot4）
// ---------------------------------------------------------------------------

/// slot0 标量删除 shim。
pub const SLOT0_SCALAR_DELETE: u32 = 0x6f03_1fb0;
/// slot2 观察者注册（E-0101 体系）。
pub const SLOT2_OBSERVER_REG: u32 = 0x6f05_6af0;
/// slot4 = host-set 包装（**0x6f0991f0，CGlueMgr 同款**——与 NetGlue 屏的
/// 直中转 0x6f0562e0 不同；E-0118 事实②）。
pub const SLOT4_HOST_SET: u32 = 0x6f09_91f0;
/// slot5 fire 守卫（FUN_6f056300，E-0102 事实⑤ fire 公共入口）。
pub const SLOT5_FIRE_GUARD: u32 = 0x6f05_6300;

// ---------------------------------------------------------------------------
// 33 类 RTTI 双表（E-0118 事实①；槽数分层：屏 57/板 61·59/Pane 68/
// ListBox 95/Item 73·69/Data·InfoEvent 2）
// ---------------------------------------------------------------------------

// ===== 子模块（2026-11-14 规范一致性重构续班拆出；crate::glue::bnet::* 经 re-export 路径零变） =====

pub mod cases;
pub mod classes;
pub mod semantics;

pub use cases::*;
pub use classes::*;
pub use semantics::*;

#[cfg(test)]
mod tests;
