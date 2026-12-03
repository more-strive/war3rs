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

pub mod economy;
pub mod entry;
pub mod flags;
pub mod tactical;

/// `S` 实参为运行期串堆 id（会话域不达桥——AI 脚本路径/调试文本不可取）。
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
    args.get(idx)
        .map(|s| f32::from_bits(s.value as u32))
        .unwrap_or(0.0)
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
/// 有运行窗（`world_runtime::ai::drive` 首跑期置 `current_slot`）时取该槽；
/// 窗外回落槽 0——**该兜底无证据**：原版空上下文下各 AI native 的行为只有
/// `GetAiPlayer`（B11→-1）／`SetNewHeroes`／`SetReplacementCount`（C17 空上下文
/// no-op）三名有向量，其余未取证（任务记录 G10），不得视作与引擎一致。
pub(crate) fn current_ai_slot(core: &TickExecCore) -> i32 {
    core.ai.current_slot.unwrap_or(0)
}

/// 130 名总分派入口（AI 入口/难度 → 标志位/英雄 → 经济 → 战术）。
pub fn try_call_ai(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    if !is_ai_native(name) {
        return None;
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
