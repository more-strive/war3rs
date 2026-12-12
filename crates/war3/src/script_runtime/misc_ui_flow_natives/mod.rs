//! E-0328 非 AI 剩余六族 152/153 native 的 JASS 分发桥（目录模块；2026-12-03
//! M2-W 纯消费写码窗，同日续作窗拆分收口）。
//!
//! 严格消费 `docs/evidence/e0328.md` M1–M5 与双摘要
//! `evidence/summaries/e0328-misc-ui-flow-{static,emu}.txt`（69/69＋98/98），并引
//! 查库命中的在档邻证（E-0256 §七科技循环、E-0278 荒地写方与 Dialog 体、E-0292
//! 销毁槽定谳、E-0298 世界界、E-0322 战役位图）。既有臂保留在 `tick_exec.rs`
//! 原位；本模块只接管本窗六族的 153 个缺口，状态挂
//! `TickExecCore.misc_ui_flow`（[`crate::world_runtime::misc_ui_flow`]）。
//!
//! 跨域单一真相（不留副本）：
//! - 地图旗/游戏速度/队伍数/起始位优先级/版本＝`core.map_host`；
//! - 已研究等级＝`core.tech_levels`；消息区＝`core.timed_texts`；
//! - Dialog/TimerDialog 主记录＝`core.dialogs`/`core.timer_dialogs`；
//! - 荒地格集与寻路位＝`player_trig_geom`（E-0327）；
//! - 人口占用＝`core.unit_attrs` 类型数据；资源量＝`UnitRecord.resource_amount`；
//! - 字符串/数值转换全部走 `misc_ui_flow::math_str`（`StringHash` 走
//!   `storm::string_hash_storm_590` 单源）。
//!
//! 结构化拒口径（审计分类；空参 148 Ok／5 ArmedReject／0 TableUnsupported；史演进
//! R94 五名落臂 141→146、12-07 消费窗 `PreloadGenStart` 钟未注入 146→145、
//! 12dc7972 2026-12-11 串堆迁 core 产串三名转 Ok 145→148——BRIDGE-FIX-W2 对账更新）：
//! - **宿主无存档盘面**（→ `ArmedReject`）：盘面真值不可判的存读档返回值
//!   `SaveGameExists`/`RemoveSaveDirectory`/`RenameSaveDirectory`；
//! - **宿主输入未接线**（→ `ArmedReject`）：`PreloadGenStart` 取时站需宿主显式
//!   注入钟（禁静默 0）；`VersionSupported` 表 `0x6fbb80e0` 写方已取证（E-0319
//!   增补 JGAP-EV Q8 `FUN_6f029960`）——显式注入表缺失时会话版本／两槽门输入
//!   任一缺失即拒（原因分列），齐备则按初始化写门从零表推导；
//! - 串域 12dc7972 起「字面量域优先、未命中入 core 串堆 `RUNTIME_STRING_BASE`
//!   起 id」（原产串三名 `I2S`/`R2S`/`R2SW` 空参 ArmedReject 拒面闭；串实参
//!   读侧双域可读，非 STRING 型槽仍结构化拒）。

mod dialog_cine;
mod flow_save;
mod math_str;
mod select;
mod tech;
mod world_aux;

pub(crate) use world_aux::blight_bounds;

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};

/// 串实参双域均不达（字面量 symtab＋core 串堆）。
pub(crate) const STR_UNREACHABLE: &str = "JASS 串实参为运行期串堆 id（会话域不达桥——文本不可取）";
/// 宿主无存档盘面——返回值不可判。
pub(crate) const NO_SAVE_DISK: &str = "宿主无存档盘面：返回值不可判（交界事件已登记 save_io）";

// ===== 参数/返回小工具 =====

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
    int_arg(args, idx)
}

#[inline]
pub(crate) fn null_slot() -> Slot {
    Slot { kind: 0, value: 0 }
}

#[inline]
pub(crate) fn int_slot(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

#[inline]
pub(crate) fn bool_slot(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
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

#[inline]
pub(crate) fn string_slot(id: i32) -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: id,
    }
}

/// 结构化拒（锚=native 入口 VA）。
pub(crate) fn unsupported(name: &str, what: &'static str) -> NativeUnsupported {
    let anchor = crate::jass::native(name).map_or(0, |e| e.fn_va);
    NativeUnsupported {
        name: name.to_string(),
        what,
        anchor,
    }
}

/// 玩家句柄→槽（与 `tick_exec::player_slot_of` 同域：`PLAYER_HANDLE_BASE+slot`）。
pub(crate) fn player_slot(handle: i32) -> Option<i32> {
    let slot = handle.checked_sub(PLAYER_HANDLE_BASE)?;
    (0..16).contains(&slot).then_some(slot)
}

/// 本地玩家槽（`[CGameState+0x28]` 的会话宿主面）。
pub(crate) fn local_slot(core: &TickExecCore) -> i32 {
    core.map_host.local_slot.unwrap_or(0)
}

/// 串实参文本（双域解析：字面量域＝symtab 快照、运行期域＝core 串堆
/// 〔E-0211 增补R，2026-12-11 迁 core 后桥内可达〕；两域均不达→结构化拒）。
/// 返 `(文本, 串 id)`；null/缺参＝`("", 0)`。
pub(crate) fn text_arg(
    core: &TickExecCore,
    name: &str,
    args: &[Slot],
    idx: usize,
) -> Result<(String, i32), NativeUnsupported> {
    let Some(slot) = args.get(idx) else {
        return Ok((String::new(), 0));
    };
    if slot.value == 0 {
        return Ok((String::new(), 0));
    }
    if slot.kind == slot_kind::STRING {
        let s = core
            .literal_text(slot.value)
            .map(str::to_string)
            .or_else(|| core.strings.get(slot.value).map(str::to_string))
            .ok_or_else(|| unsupported(name, STR_UNREACHABLE))?;
        Ok((s, slot.value))
    } else {
        Err(unsupported(name, STR_UNREACHABLE))
    }
}

/// 返回串（E-0211 增补R 内容寻址：空串→null 串 id 0；非空先查字面量域
/// 〔同串同 id〕，未命中入 core 串堆取 `RUNTIME_STRING_BASE` 起 id——
/// 2026-12-11 闭「运行期串堆不达桥」沿留，native 返回串与拼接产物同堆）。
pub(crate) fn out_string(
    core: &mut TickExecCore,
    _name: &str,
    text: &str,
) -> Result<Slot, NativeUnsupported> {
    if text.is_empty() {
        return Ok(string_slot(0));
    }
    match core.literal_string_id(text) {
        Some(id) => Ok(string_slot(id as i32)),
        None => Ok(string_slot(core.strings.intern(text))),
    }
}

// ===== 分派入口 =====

/// E-0328 153 名 native 总分派入口（不在本面返 `None`）。
pub fn try_call_misc_ui_flow(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    if let Some(res) = select::dispatch(core, name, args) {
        return Some(res);
    }
    if let Some(res) = dialog_cine::dispatch(core, name, args) {
        return Some(res);
    }
    if let Some(res) = world_aux::dispatch(core, name, args) {
        return Some(res);
    }
    if let Some(res) = math_str::dispatch(core, name, args) {
        return Some(res);
    }
    if let Some(res) = tech::dispatch(core, name, args) {
        return Some(res);
    }
    flow_save::dispatch(core, name, args)
}
