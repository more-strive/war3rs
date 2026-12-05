//! 维护文案真键名与本地化查表（E-0333 增补 Q-C／契约 C2＋勘误候选 K7 消费；
//! HUD-W2 纯消费写码窗，2026-12-06；零 REA job）。
//!
//! - **四键构造**（`FUN_6f3bec10` 键面，tooltip-emu §5／tooltip-static §2 逐字节）：
//!   档 0／1→[`KEY_NONE`]（`UPKEEP_NONE`@0x6f991fdc）、2→[`KEY_LOW`]（0x6f991fe8）、
//!   3→[`KEY_HIGH`]（0x6f991ff4）、≥4→`sprintf(buf,0x104,"UPKEEP_HIGH%d"@0x6f993ec4,档−2)`
//!   构造；查表失败 ⇒ 回退 `UPKEEP_HIGH`＋`sprintf(" %d"@0x6f972c44,档−2)` 追加
//!   （[`KEY_NAME_BUF_CAP`]＝0x104 构造缓冲容量）。
//! - **查表原语 `FUN_6f090b00`**（44 条整钉；emu §5 键序）：A 表 `0x6fbb9cd4`
//!   （profile 'FrameDef' 键域，插装体 `FUN_6f090d60`←`FUN_6f6e8230`←
//!   `FUN_6f6d81c0`）优先，未命中（或值空）→B 表 `0x6fbb9cac`（`UI\FrameDef\
//!   FrameDef.toc` 装载器 `FUN_6f066590` 串文件支）回退；哈希查体
//!   `FUN_6f06b030`（条目 `{+0x14 键, +0x1c 值}`）；A 命中即返（§5 档≤3 键序
//!   单查）。
//! - **键值原文**＝`UI\FrameDef\GlobalStrings.fdf`／`InfoPanelStrings.fdf`
//!   （War3Patch.mpq 生效档，UTF-8；tooltip-static §6 逐字节钉）——A／B 两表
//!   的**内容归属**（哪些键入哪张）＝E-0246 未决②维持（增补未闭合），本模块
//!   以两域显式输入承载（[`L10n`]），不指派内容。
//! - **与 `glue::getstr::GetStringTables` 的关系**（只消费不改 glue）：其主表
//!   `0x6fbb9cd4` 优先（miss 或值空）→回退表 `0x6fbb9cac` 与增补 A→B 同表同序
//!   （E-0246 事实①）；本模块 [`lookup`] 另承载**查表序记录**（emu §5 键序
//!   向量面），文本面与 `GetStringTables::get` 逐值一致（套件对拍）。
//! - 两处 A／B 不是同一对象：本模块串表 A／B ≠ 阈值表两源 A／B
//!   （[`crate::game_hud::resources::upkeep::Sources`]，注册表身份未证）。
//!
//! 验收＝`tests/battle_hud_e0333b.rs`（tooltip-emu §5；tooltip-static §2/§6）。

use crate::fdf::tree::StringDomain;
use crate::game_hud::resources::upkeep::TextKey;

/// 第一键 `UPKEEP_NONE`（档 0／1）。
pub const KEY_NONE_VA: u32 = 0x6f99_1fdc;
/// 第二键 `UPKEEP_LOW`（档 2）。
pub const KEY_LOW_VA: u32 = 0x6f99_1fe8;
/// 第三键 `UPKEEP_HIGH`（档 3；>3 缺第四键时的回退文本源）。
pub const KEY_HIGH_VA: u32 = 0x6f99_1ff4;
/// 第四键族格式 `UPKEEP_HIGH%d`（档 ≥4；`sprintf(buf,0x104,…,档−2)` 构造）。
pub const KEY_HIGH_N_FMT_VA: u32 = 0x6f99_3ec4;
/// 回退数字格式 `" %d"`（档 >3 缺键：第三键文本＋此格式追加）。
pub const FALLBACK_NUM_FMT_VA: u32 = 0x6f97_2c44;
/// 第四键族构造缓冲容量（`sprintf(buf,0x104,…)`）。
pub const KEY_NAME_BUF_CAP: usize = 0x104;
/// 查表原语 `FUN_6f090b00`。
pub const LOOKUP_VA: u32 = 0x6f09_0b00;
/// A 表（profile 'FrameDef' 键域）。
pub const TABLE_A_VA: u32 = 0x6fbb_9cd4;
/// B 表（FrameDef.toc 串文件支）。
pub const TABLE_B_VA: u32 = 0x6fbb_9cac;
/// 哈希查体 `FUN_6f06b030`（条目 `{+0x14 键, +0x1c 值}`）。
pub const HASH_VA: u32 = 0x6f06_b030;
/// B 表装载器（`UI\FrameDef\FrameDef.toc`；串文件支入 B、帧支入帧表
/// `0x6fbb9cfc`）。
pub const TOC_LOADER_VA: u32 = 0x6f06_6590;
/// A 表插装体 `FUN_6f090d60`（唯一 E8 站＝`FUN_6f6e8230`）。
pub const INSERT_VA: u32 = 0x6f09_0d60;
/// toc 装载启动站 `0x6f0282c1`（宿主 `FUN_6f0280e0`）。
pub const TOC_BOOT_CALL_VA: u32 = 0x6f02_82c1;
/// 帧表（toc 帧支）。
pub const FRAME_TABLE_VA: u32 = 0x6fbb_9cfc;

/// 四键族键名（K7：键面由枚举键位映射——[`TextKey`] 与 C2 四键族一一对应）。
pub fn key_name(key: TextKey) -> String {
    match key {
        TextKey::None => "UPKEEP_NONE".to_string(),
        TextKey::Low => "UPKEEP_LOW".to_string(),
        TextKey::High => "UPKEEP_HIGH".to_string(),
        TextKey::HighN(n) => format!("UPKEEP_HIGH{n}"),
    }
}

/// 查表侧（A＝profile 键域优先、B＝toc 装入回退）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// A 表 `0x6fbb9cd4`。
    A,
    /// B 表 `0x6fbb9cac`。
    B,
}

/// 一次哈希查体进入（查表序记录；emu §5 键序向量的载体）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookupQuery {
    /// 侧。
    pub side: Side,
    /// 键名。
    pub key: String,
}

/// 本地化双表（A 优先 B 回退）。内容归属＝E-0246 未决②维持：调用方显式指派。
#[derive(Debug, Clone, Copy)]
pub struct L10n<'a> {
    /// A 表域。
    pub a: &'a StringDomain,
    /// B 表域。
    pub b: &'a StringDomain,
}

/// 查表原语 `FUN_6f090b00` 模型：A 表查（命中即返）→未命中 B 表查→双 miss ⇒
/// `None`。每次哈希查体进入追加到 `log`（A 命中单查——emu §5 档≤3 键序）。
pub fn lookup(l10n: &L10n, key: &str, log: &mut Vec<LookupQuery>) -> Option<String> {
    log.push(LookupQuery {
        side: Side::A,
        key: key.to_string(),
    });
    if let Some(v) = l10n.a.entries().get(key).filter(|v| !v.is_empty()) {
        return Some(v.clone());
    }
    log.push(LookupQuery {
        side: Side::B,
        key: key.to_string(),
    });
    l10n.b.entries().get(key).filter(|v| !v.is_empty()).cloned()
}

/// 键位→文本闭包（产品接线面：`stations::Env::texts` 的 C2 形）。
/// 不带查表序记录（记录面见 [`lookup`]）。
pub fn texts<'a>(l10n: &'a L10n<'a>) -> impl Fn(TextKey) -> Option<String> + 'a {
    move |key| {
        let mut log = Vec::new();
        lookup(l10n, &key_name(key), &mut log)
    }
}
