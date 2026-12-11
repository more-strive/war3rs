//! E-0330 AI 脚本域 130 native 的 JASS 分发桥（AI 入口 6 ＋ AI 专属 124）。
//!
//! 依据 `docs/evidence/e0330.md` 契约 AI1–AI5 与增补一 AI6–AI8；
//! `crate::world_runtime::ai::E0330_NATIVES` 是唯一权威名表（130 行，机械转录自
//! `evidence/summaries/e0330-ai-natives-static.txt`）。
//!
//! **调用约定**：AI 专属 124 名在真运行期块 `0x6f892dc0` 注册到**与主脚本同一张
//! 全局 JASS native 哈希表**（E-0330 Q1.1）——地图脚本声明
//! `native UnitAlive takes unit id returns boolean` 后可直接命中真实 AI 实现。
//! 因此本桥与其它域同处 [`super::tick_exec::TickExecCore::try_call`] 链路，不另设表。
//!
//! **`S` 实参**：AI natives 的串参数是`.ai` 脚本路径/调试文本，运行期串堆 id 不达桥
//! ——按会话既有口径记录 id，不解析文本（`DebugS`/`DisplayText*` 本就是发布版空桩）。
//!
//! **世界反馈**：未见底的评分核/寻路/编队执行经
//! [`crate::world_runtime::ai::AiTacticalWorld`] 委派，未接时保留 `Pending`。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use crate::world_runtime::ai::nullctx::{self, NullCtxClass};

pub mod economy;
pub mod entry;
pub mod flags;
pub mod tactical;

/// `S` 实参为运行期串堆 id（会话域不达桥——AI 脚本路径/调试文本不可取）。
#[allow(dead_code)] // AI 串实参臂落地时消费（同族 unsupported 串形）
pub(crate) const STR_UNREACHABLE: &str = "AI 串实参为运行期串堆 id（.ai 路径/调试文本不达桥）";

#[inline]
pub(crate) fn int_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map_or(0, |s| s.value)
}

#[inline]
pub(crate) fn bool_arg(args: &[Slot], idx: usize) -> bool {
    args.get(idx).is_some_and(|s| s.value != 0)
}

#[inline]
pub(crate) fn real_arg(args: &[Slot], idx: usize) -> f32 {
    // 实参按**值形态**归一（native 形参 real）：真档 `common.ai` 大量写
    // `call Sleep(2)`／`Sleep(5)` 这类整数字面量，JASS 弱类型在 native 边界
    // 按形参类型转换（解释器 0x12 臂 native 类别域），产品编译器不插 I2R：
    //   - 多数实参标 `INTEGER(4)` 且 value=整数字面量；
    //   - 部分实参标 `REAL(5)` 但 value 仍是整数字面量（如 `Sleep(2)` 在
    //     `BuildLoop` 内），位模式解出 3e-45 次正规——线程以次正规时长忙循环。
    // 正规 real 字面量的位模式 ≥ 0x0080_0000（`0.1f`=0x3dcccccd），故次正规
    // 域（0<bits<0x0080_0000）内的REAL槽值必为未转换的整数字面量，按数值解。
    match args.get(idx) {
        Some(s) => {
            let bits = s.value as u32;
            if s.kind == slot_kind::INTEGER || (bits != 0 && bits < 0x0080_0000) {
                s.value as f32
            } else {
                f32::from_bits(bits)
            }
        }
        None => 0.0,
    }
}

#[inline]
pub(crate) fn handle_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map_or(0, |s| s.value)
}

#[inline]
pub(crate) fn null_slot() -> Slot {
    Slot { kind: 0, value: 0 }
}

#[inline]
pub(crate) fn bool_slot(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

#[inline]
pub(crate) fn int_slot(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

#[inline]
#[allow(dead_code)] // REAL 槽构造待 AI native 实参族消费（同形 cache_hashtable_natives 在用）
pub(crate) fn real_slot(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

#[inline]
pub(crate) fn handle_slot(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

pub(crate) fn unsupported(name: &str, what: &'static str) -> NativeUnsupported {
    let anchor = crate::jass::native(name).map_or(0, |e| e.fn_va);
    NativeUnsupported {
        name: name.to_string(),
        what,
        anchor,
    }
}

/// 玩家句柄→槽号（`PLAYER_HANDLE_BASE + slot` 稳定句柄域；E-0211 增补W 口径）。
pub(crate) fn player_slot_of(handle: i32) -> Option<i32> {
    let slot = handle.checked_sub(PLAYER_HANDLE_BASE)?;
    (0..0x1000).contains(&slot).then_some(slot)
}

/// 取当前执行线程的所属 AI 玩家槽（原版 `[0x6fbf1854]→CAiThread+0x2c` 的读方）。
///
/// 有运行窗（`world_runtime::ai::drive` 运行时置 `current_slot`）时取该槽。
/// **空上下文不得到这里**：[`try_call_ai`] 已按 G10 分类把 42 名空守卫名
/// 与 82 名无守卫名在分派前分流（无守卫＝显式失败），能走到本函数的只剩
/// 15 名「不读 `[0x6fbf1854]`」的 native 与有运行窗的情形——**没有**「回退
/// 玩家槽 0」这一路径（G10 末句：全 124 名零一例回退到槽 0）。
pub(crate) fn current_ai_slot(core: &TickExecCore) -> i32 {
    core.ai.current_slot.unwrap_or(0)
}

/// 无守卫 native 在空上下文下的结构化拒绝理由（G10 ④：82 名直解引用
/// `[0x6fbf1854]`，真字节实测 `UC_ERR_READ_UNMAPPED`——产品显式失败，
/// 不以槽 0 兜底、不以 0 值冒充成功）。
pub(crate) const NULLCTX_NO_GUARD: &str =
    "AI 空上下文（[0x6fbf1854]==0）无守卫直解引用——引擎实测崩溃（G10 ④／N28–N35）";

/// 130 名总分派入口（AI 入口/难度 → 标志位/英雄 → 经济 → 战术）。
pub fn try_call_ai(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    if !is_ai_native(name) {
        return None;
    }
    // G10 空上下文分类（E-0330 G10／S10.1）：分派前按四类分流。
    if core.ai.current_slot.is_none() {
        match nullctx::classify(name) {
            Some(NullCtxClass::UnguardWrap) | Some(NullCtxClass::UnguardDirect) => {
                return Some(Err(unsupported(name, NULLCTX_NO_GUARD)));
            }
            // 空守卫 void：零副作用 no-op（N01–N27 实测零崩溃）。
            Some(NullCtxClass::GuardVoid) => return Some(Ok(null_slot())),
            // 空守卫返 0（含 `TownWithMine` 返 0 而非 -1）。
            Some(NullCtxClass::GuardZero) => return Some(Ok(int_slot(0))),
            // 不读 `[0x6fbf1854]`：照常分派。
            Some(NullCtxClass::Unrelated) | None => {}
        }
    }
    // 入口 6 名 + 难度/调试/线程/命令栈。
    if let Some(res) = entry::dispatch(core, name, args) {
        return Some(res);
    }
    // 16 枚标志位 + 队长位 + 英雄回调 + 基础查询。
    if let Some(res) = flags::dispatch(core, name, args) {
        return Some(res);
    }
    // 经济/采集/建造/训练/升级/计数/费用/城镇/扩张。
    if let Some(res) = economy::dispatch(core, name, args) {
        return Some(res);
    }
    // AI5 队长族 + AI6–AI8 战术深层。
    tactical::dispatch(core, name, args)
}

/// 名是否属 E-0330 的 130 名 AI native（O(1) 前缀快判 + 权威表确认）。
fn is_ai_native(name: &str) -> bool {
    crate::world_runtime::ai::table::lookup(name).is_some()
}
