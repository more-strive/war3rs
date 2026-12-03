//! 弹道发射编排体 `FUN_6f6bd110` 与 `'+agl'` 弱句柄校验（E-0257 增补七 A7-2 纯消费）。
//!
//! 权威依据：`docs/evidence/e0257.md` 增补七 §二（battle R67 A1-EV，`uc_emu32` 真字节 6 组对拍
//! `Q1_A4_6BD110_*` + `Q1_A3_BYTE33_*` 8 组边界实证）。
//!
//! 机械语义：
//! 1. 通过句柄表解析 `[target+0x0c]/[+0x10]` 得 `owner_obj`；校验 `[owner_obj+0x0c] == 0x2b61676c`
//!    （4CC `'+agl'`，`CAgent`/Agile 托管对象标识）：命中复制 `[owner+0x14]/[+0x18]` →
//!    `[proj+0x20]/[+0x24]`，否则双写 `0xffff_ffff` (`-1`)；
//! 2. 调 [`super::attack_bits_assemble`]（`FUN_6f691240`）并执行 `(bits & 0xfdff_ffff) | 0x0100_0000`
//!    （强清死亡位 bit25 `0x0200_0000`、强置存活位 bit24 `0x0100_0000`）写入 `[proj+0x58]`；
//! 3. `CUnit` 支（`vt+0x1c() == 0x2b77_3375`）：`word[proj+0x48] = owner_slot`、`[+0x5c]`、`[+0x60]`；
//!    非 `CUnit` 支：`word[proj+0x48] = 0x0400`、`[+0x5c] = 0`、`[+0x60] = 0x6f6364c0()`；
//! 4. `[proj+0x40] = if vt+0x170 in {-2, -3} { val } else { 1 }`；`word[proj+0x4a] = arg4`；
//! 5. 虚调 `proj->vt[+0x40]()` 触发发射。

use super::{attack_bits_assemble, AttackBitsInputs};

/// `FUN_6f6bd110`（弹道发射编排体，260 指令，`RET 0x14`）。
pub const FN_PROJECTILE_LAUNCH_6F6BD110: u32 = 0x6f6b_d110;
/// `CastToLiveUnit`（校验 `[+0x0c] == '+agl'` 且 `[+0x20] == 0` 未隐藏且 CUnit 存活）。
pub const FN_CAST_TO_LIVE_UNIT_6F667A80: u32 = 0x6f66_7a80;
/// 非 `CUnit` 支 `[proj+0x60]` 来源函数。
pub const FN_NON_UNIT_PROJ_FIELD60: u32 = 0x6f63_64c0;
/// 4CC `'+agl'`（`0x2b61676c`，`CAgent`/Agile 托管对象标识）。
pub const FOURCC_AGILE_TAG: u32 = 0x2b61_676c;
/// `TARGET_HERO` 位（`byte[+0x33] in b'A'..=b'Z'` → `0x0040_0000`；增补七勘正二终裁）。
pub const TARGET_HERO: u32 = 0x0040_0000;
/// `TARGET_NONHERO` 位（`byte[+0x33] not in b'A'..=b'Z'` → `0x0080_0000`；增补七勘正二终裁）。
pub const TARGET_NONHERO: u32 = 0x0080_0000;
/// `[proj+0x58]` 掩码：强清死亡位 bit25 (`!0x0200_0000`)。
pub const PROJ_BITS_CLEAR_DEAD_MASK: u32 = 0xfdff_ffff;
/// `[proj+0x58]` 置位：强置存活位 bit24 (`0x0100_0000`)。
pub const PROJ_BITS_FORCE_ALIVE_MASK: u32 = 0x0100_0000;
/// 非 `CUnit` 支 `word[proj+0x48]` 固定写入值。
pub const PROJ_NON_UNIT_WORD_48: u16 = 0x0400;

/// 目标 `owner_obj` Agile 托管头（`0x6f037350` 解句柄所得对象布局）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnerAgileHandle {
    /// `[owner+0x0c]` 托管标识（须为 [`FOURCC_AGILE_TAG`] `0x2b61676c`）。
    pub tag_0c: u32,
    /// `[owner+0x14]` 弱句柄高字（命中时写 `[proj+0x20]`）。
    pub weak_14: u32,
    /// `[owner+0x18]` 弱句柄低字（命中时写 `[proj+0x24]`）。
    pub weak_18: u32,
    /// `[owner+0x20]` 隐藏/失效位（`0x6f667a80` 要求 `== 0`）。
    pub hidden_20: u32,
}

/// `CastToLiveUnit (0x6f667a80)` 校验：`[+0x0c] == '+agl'` ∧ `[+0x20] == 0` ∧ `is_cunit` ∧ `alive`。
pub fn cast_to_live_unit_6f667a80(
    owner_tag_0c: u32,
    owner_hidden_20: u32,
    is_cunit: bool,
    alive: bool,
) -> bool {
    owner_tag_0c == FOURCC_AGILE_TAG && owner_hidden_20 == 0 && is_cunit && alive
}

/// `FUN_6f6bd110` 弹道发射编排输入面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectileLaunchInputs {
    /// `0x6f037350` 解析出的 `owner_obj`（`None` = 解析为空）。
    pub owner_obj: Option<OwnerAgileHandle>,
    /// 目标位组装读面（送入 `FUN_6f691240`）。
    pub target_bits: AttackBitsInputs,
    /// `target->vt+0x1c() == UNIT_CLASS_TYPE_ID`（`0x2b77_3375`）且 `0x6f02fbf0` 通过。
    pub target_is_cunit: bool,
    /// `CUnit` 支 `target->vt+0xec()` 所属玩家槽（写入 `word[proj+0x48]` 低字）。
    pub target_owner_slot: u16,
    /// `CUnit` 支写入 `[proj+0x5c]` 的域值。
    pub cunit_field_5c: u32,
    /// `CUnit` 支写入 `[proj+0x60]` 的域值。
    pub cunit_field_60: u32,
    /// 非 `CUnit` 支 `0x6f6364c0()` 返回值（写入 `[proj+0x60]`）。
    pub non_unit_6f6364c0: u32,
    /// `target->vt+0x170()` 返回值（`in {-2, -3}` 保留，否则 `[proj+0x40] = 1`）。
    pub target_vt_170: i32,
    /// 第 5 参 `arg4`（写入 `word[proj+0x4a]`，即 `[proj+0x48]` 高 16 位）。
    pub arg4_word_4a: u16,
}

/// `FUN_6f6bd110` 弹道发射编排输出状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectileLaunchState {
    /// `[proj+0x20]` 弱句柄高字（`'+agl'` 命中复制，否则 `0xffff_ffff`）。
    pub weak_handle_20: u32,
    /// `[proj+0x24]` 弱句柄低字（`'+agl'` 命中复制，否则 `0xffff_ffff`）。
    pub weak_handle_24: u32,
    /// `[proj+0x58]` 掩码处理后的目标特征位：`(assemble(target) & 0xfdff_ffff) | 0x0100_0000`。
    pub bits_58: u32,
    /// `word[proj+0x48]`：`CUnit` 为 `owner_slot`，非 `CUnit` 为 `0x0400`。
    pub word_48_lo: u16,
    /// `word[proj+0x4a]`：`arg4`。
    pub word_4a_hi: u16,
    /// `[proj+0x5c]`：`CUnit` 拷贝，非 `CUnit` 为 `0`。
    pub field_5c: u32,
    /// `[proj+0x60]`：`CUnit` 拷贝，非 `CUnit` 为 `0x6f6364c0()`。
    pub field_60: u32,
    /// `[proj+0x40]`：`vt+0x170 in {-2, -3}` 保留（`-2 = 0xfffffffe` / `-3 = 0xfffffffd`），否则 `1`。
    pub field_40: i32,
    /// 是否虚调 `proj->vt[+0x40]()` 触发发射（编排尾段恒触发 1 次）。
    pub vt_40_launch_calls: u32,
}

impl ProjectileLaunchState {
    /// 合并读取 `dword[proj+0x48]`（高 16 位为 `word_4a_hi`，低 16 位为 `word_48_lo`）。
    pub fn dword_48(&self) -> u32 {
        ((self.word_4a_hi as u32) << 16) | (self.word_48_lo as u32)
    }
}

/// `FUN_6f6bd110` 弹道发射编排（逐位对齐 `e0257.md` 增补七 §二与 `uc_emu32` 6 组向量）。
pub fn launch_projectile_6f6bd110(inputs: &ProjectileLaunchInputs) -> ProjectileLaunchState {
    let (weak_handle_20, weak_handle_24) = match inputs.owner_obj {
        Some(obj) if obj.tag_0c == FOURCC_AGILE_TAG => (obj.weak_14, obj.weak_18),
        _ => (0xffff_ffff, 0xffff_ffff),
    };

    let raw_bits = attack_bits_assemble(&inputs.target_bits);
    let bits_58 = (raw_bits & PROJ_BITS_CLEAR_DEAD_MASK) | PROJ_BITS_FORCE_ALIVE_MASK;

    let (word_48_lo, field_5c, field_60) = if inputs.target_is_cunit {
        (
            inputs.target_owner_slot,
            inputs.cunit_field_5c,
            inputs.cunit_field_60,
        )
    } else {
        (PROJ_NON_UNIT_WORD_48, 0, inputs.non_unit_6f6364c0)
    };

    let field_40 = match inputs.target_vt_170 {
        -2 | -3 => inputs.target_vt_170,
        _ => 1,
    };

    ProjectileLaunchState {
        weak_handle_20,
        weak_handle_24,
        bits_58,
        word_48_lo,
        word_4a_hi: inputs.arg4_word_4a,
        field_5c,
        field_60,
        field_40,
        vt_40_launch_calls: 1,
    }
}
