//! CSimpleStatusBar ctor 常量与 COccupUI 池归属（E-0264 增补六（HUD-PRESENT-EV，
//! 2026-12-14·对局台账 R337）面 D 消费；HUD-PRESENT-W 纯消费写码窗 R340；
//! 零 REA job、零 War3.exe 启动/attach、零运行期探针）。
//!
//! 证据锚（`docs/evidence/e0264.md`「增补六」节 D1/D2；验收向量＝
//! `evidence/summaries/e0333m-hud-present-ev.txt`；模型来源＝probe_e0333m
//! ＋REA ev59-d raw 伪码；类身份＝HEALTHBAR-EV 增补五 A1 在档互证）：
//! - **ctor [`CTOR_VA`]（77B）**：基构＋vt 写＋`[+0x128]=0`／`[+0x12c]=
//!   100.0f`（0x42c80000）／`[+0x130]=50.0f`（0x42480000）／`[+0x134]=0`／
//!   `[+0x124]=0`——字节钉（探针 D1b/c/d）。
//! - **池增容 [`POOL_GROW_VA`]（680B/37 块）归属定谳**：分配
//!   `Ordinal_401(0x138, "…/UI/COccupUI.cpp", 0x3f, 0)`——池本体＝
//!   **COccupUI 池**，每新槽 ctor＋`FUN_6f324ad0(2)`＋`FUN_6f0bc130(obj,2)`
//!   绑定帧名（SimpleHpBarConsole 等，HEALTHBAR-EV A3 在档）；**血条＝
//!   占用条池的 CSimpleStatusBar 实例化形态（同池同 ctor 非两池）**。
//!   E8 callers 恰 3（[`POOL_CALLERS`]）。
//! - **A6 四残站排除（D2）**：`FUN_6f3a7d10`＝TSHashTable 查找体／
//!   `FUN_6f391530`＝池清理退场体（RTTI 串 `_PAVCOccupUI_@` 直证）／
//!   `FUN_6f3990c0`＝池元素工厂（`Ordinal_401(0x130, COccupUI.cpp, 0xe9)`）／
//!   `FUN_6f3ac130`＝池收集提交体；`0x6f368950`＝CWorldFrameWar3 Update 内
//!   `CALL 0x6f3ac130`＝COccupUI 刷新段——「每帧逐血条 SetMinMaxValue/
//!   位置写站」候选集清空（未决① 维持，重找面＝vt 0x6f95cabc 呈现槽）。
//!
//! 转录口径：常量位型/偏移/池结构逐句；池管理两辅助
//! [`POOL_RESIZE_A_VA`]/[`POOL_RESIZE_B_VA`] 与帧名绑定原语＝op 表达
//! （e0264 增补六未决③⑤ 沿留）。验收＝`tests/battle_hud_e0333m.rs`
//! （常量位型钉＋池结构登记面）。

/// CSimpleStatusBar ctor。
pub const CTOR_VA: u32 = 0x6f0b_bfa0;
/// 类 vt（HEALTHBAR-EV A1 在档）／COL。
pub const STATUSBAR_VT: u32 = 0x6f95_cabc;
pub const STATUSBAR_COL: u32 = 0x6fa6_fb14;
/// ctor 体内常量偏移与位型（`[+0x12c]=100.0f`／`[+0x130]=50.0f`）。
pub const MAX_VALUE_OFF: u32 = 0x12c;
pub const MIN_VALUE_OFF: u32 = 0x130;
pub const MAX_VALUE_BITS: u32 = 0x42c8_0000; // 100.0f
pub const MIN_VALUE_BITS: u32 = 0x4248_0000; // 50.0f
/// ctor 清零域。
pub const CUR_VALUE_OFF: u32 = 0x128;
pub const RESERVED_OFF: u32 = 0x134;
pub const PAD_OFF: u32 = 0x124;
/// 池增容体／分配尺寸／源文件行号。
pub const POOL_GROW_VA: u32 = 0x6f3b_1630;
pub const POOL_ELEM_SIZE: u32 = 0x138;
pub const POOL_SOURCE_LINE: u32 = 0x3f;
/// 池元素工厂（`Ordinal_401(0x130, COccupUI.cpp, 0xe9)`）。
pub const POOL_FACTORY_VA: u32 = 0x6f39_90c0;
pub const FACTORY_SOURCE_LINE: u32 = 0xe9;
/// 池增容三 caller（探针 D2e）。
pub const POOL_CALLERS: [u32; 3] = [0x6f3a_d9e0, 0x6f3b_1d80, 0x6f3b_37f0];
/// 池管理两辅助（e0264 增补六未决③ 沿留 op 面）。
pub const POOL_RESIZE_A_VA: u32 = 0x6f3a_8660;
pub const POOL_RESIZE_B_VA: u32 = 0x6f3a_85d0;
/// 池三全局（COccupUI 计数/数组/粒度域；清理退场体读面）。
pub const POOL_COUNT_GLOBAL: u32 = 0x6fbe_6dd8;
pub const POOL_ARRAY_GLOBAL: u32 = 0x6fbe_6ddc;
pub const POOL_LEN_GLOBAL: u32 = 0x6fbe_6de8;

/// ctor 写序（[`CTOR_VA`] 77B 逐句；审计 op 面）。
pub fn ctor_write_sequence() -> [&'static str; 6] {
    [
        "base_ctor",  // 基构
        "vt_write",   // [this+0]=0x6f95cabc
        "cur_zero",   // [+0x128]=0
        "max_100",    // [+0x12c]=0x42c80000
        "min_50",     // [+0x130]=0x42480000
        "pad_zeroes", // [+0x134]=0／[+0x124]=0
    ]
}

/// 池增容归属登记面（增补六 D1 定谳；零行为——结构注记常量承载）。
pub const POOL_OWNERSHIP_NOTE: &str = "COccupUI pool; CSimpleStatusBar = \
instantiated form (same pool, same ctor; healthbar != separate pool)";

/// A6 四残站排除表（增补六 D2；每项＝(站, 归属)）。
pub const A6_EXCLUSIONS: [(&str, &str); 5] = [
    ("FUN_6f3a7d10", "TSHashTable lookup"),
    ("FUN_6f391530", "COccupUI pool cleanup/exit"),
    ("FUN_6f3990c0", "COccupUI pool element factory"),
    ("FUN_6f3ac130", "COccupUI pool collect/submit"),
    ("site 0x6f368950", "CWorldFrameWar3 Update CALL 0x6f3ac130"),
];
