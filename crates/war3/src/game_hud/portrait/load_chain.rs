//! 肖像模型装载链 `FUN_6f3b2ce0`（E-0333 增补 Q-B／契约 C6 消费；HUD-W2 纯
//! 消费写码窗，2026-12-06；零 REA job）。
//!
//! 九步链（portrait-emu §1 全链真字节；39 条整钉）：路径 0 ⇒ 全静；
//! ①`FUN_6f1850d0(1)`→临时模型容器→②`FUN_6f35a2f0(容器, −1, FUN_6f765130)`
//! →③④⑤`FUN_6f6a7730`→`FUN_6f6a7760`→`FUN_6f6a7700`（句柄链，E-0279 增补⑤
//! 死亡音链同族；链值贯通）→⑥`FUN_6f33def0(ecx=容器, edx=路径, 栈=链值)`
//! （装载）→⑦`FUN_6f339390(ecx=容器, edx=−1, 栈=[ebp+0xc])`（TeamColor 槽写，
//! idx=−1 无队色）→⑧`FUN_6f0a3a10(ecx=肖像, 容器, 0, FUN_6f765130)`（模型存入
//! 肖像）→⑨`FUN_6f04f1a0(容器)`（临时容器释放）。
//!
//! 消费方＝[`super::set_unit`] 重装段（H18 的 `SetUnitOp::Load` 载荷面——
//! `FUN_6f3b2ce0(路径, 0)` 第二实参 0；本模块落其内部链）。
//!
//! 验收＝`tests/battle_hud_e0333b.rs`（portrait-emu §1；portrait-static §1/§2）。

use super::LOAD_VA;

/// 装载体 `FUN_6f3b2ce0`（`super::LOAD_VA` 同值）。
pub const LOAD_CHAIN_VA: u32 = LOAD_VA;
/// 临时模型容器分配 `FUN_6f1850d0`（实参 1）。
pub const MGR_ALLOC_VA: u32 = 0x6f18_50d0;
/// 句柄链首站 `FUN_6f35a2f0(容器, −1, 回调)`。
pub const SPN_VA: u32 = 0x6f35_a2f0;
/// 句柄链回调 `FUN_6f765130`（SPN／store 实参）。
pub const SPN_CALLBACK_VA: u32 = 0x6f76_5130;
/// 句柄链站一 `FUN_6f6a7730`。
pub const CHAIN1_VA: u32 = 0x6f6a_7730;
/// 句柄链站二 `FUN_6f6a7760`。
pub const CHAIN2_VA: u32 = 0x6f6a_7760;
/// 句柄链站三 `FUN_6f6a7700`。
pub const CHAIN3_VA: u32 = 0x6f6a_7700;
/// 装载站 `FUN_6f33def0(ecx=容器, edx=路径, 栈=链值)`。
pub const MODEL_LOAD_VA: u32 = 0x6f33_def0;
/// TeamColor 槽写 `FUN_6f339390(ecx=容器, edx=−1, 栈=[ebp+0xc])`（idx=−1 无队
/// 色；＝[`super::OWNER_COLOR_VA`] 同体——SetUnit 上色链复用）。
pub const TEAM_COLOR_VA: u32 = 0x6f33_9390;
/// 模型存入肖像 `FUN_6f0a3a10(ecx=肖像, 容器, 0, 回调)`。
pub const STORE_VA: u32 = 0x6f0a_3a10;
/// 临时容器释放 `FUN_6f04f1a0(容器)`。
pub const RELEASE_VA: u32 = 0x6f04_f1a0;

/// 装载链调用记录面（序＝指令序；链值贯通见 [`load_chain`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadChainOp {
    /// ①`FUN_6f1850d0(1)`→临时模型容器。
    AllocMgr(u32),
    /// ②`FUN_6f35a2f0(容器, −1, FUN_6f765130)`。
    Spn(u32, i32, u32),
    /// ③④⑤句柄链三站（`6f6a7730→6f6a7760→6f6a7700`；站内实参不在 emu 断言
    /// 面——调用形记录）。
    Chain,
    /// ⑥装载 `FUN_6f33def0(ecx=容器, edx=路径, 栈=链值)`。
    Load(u32, u32, u32),
    /// ⑦TeamColor 槽写 `FUN_6f339390(ecx=容器, edx=−1, 栈=[ebp+0xc])`。
    TeamColor(u32, i32, u32),
    /// ⑧模型存入 `FUN_6f0a3a10(ecx=肖像, 容器, 0, FUN_6f765130)`。
    Store(u32, u32, u32, u32),
    /// ⑨释放 `FUN_6f04f1a0(容器)`。
    Release(u32),
}

/// 装载链 `FUN_6f3b2ce0(肖像, 路径, [ebp+0xc])`：路径 0 ⇒ 全静；否则九步链。
/// `mgr`＝①回值、`chain_val`＝句柄链贯通值（emu 替身面——各站同回一值）、
/// `callback`＝`FUN_6f765130`。
pub fn load_chain(
    portrait: u32,
    path: u32,
    ebp_c: u32,
    mgr: u32,
    callback: u32,
    chain_val: u32,
    out: &mut Vec<LoadChainOp>,
) {
    if path == 0 {
        return;
    }
    out.push(LoadChainOp::AllocMgr(mgr));
    out.push(LoadChainOp::Spn(mgr, -1, callback));
    out.push(LoadChainOp::Chain);
    out.push(LoadChainOp::Chain);
    out.push(LoadChainOp::Chain);
    out.push(LoadChainOp::Load(mgr, path, chain_val));
    out.push(LoadChainOp::TeamColor(mgr, -1, ebp_c));
    out.push(LoadChainOp::Store(portrait, mgr, 0, callback));
    out.push(LoadChainOp::Release(mgr));
}
