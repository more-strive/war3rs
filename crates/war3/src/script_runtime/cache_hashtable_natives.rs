//! 游戏缓存／同步存储／哈希表＋存档句柄序列化 122 名 native 的 JASS 分发桥（E-0319 首批契约
//! H1–H6；2026-12-02 G2-W 纯消费写码窗）。
//!
//! 归档表＝`evidence/summaries/e0319-cache-hashtable-static.txt` §1（122＝CACHE 45＋HANDLE 77；
//! `common.j` 缺失 0；`HaveSavedHandle`／`RemoveSavedHandle` 归 CACHE 45）。另含契约 H3 点名的
//! `HaveSaved*` 5 名（不在 122 机械口径内——审计 `family()` 漏纳，见 `docs/evidence/e0319.md`
//! 勘正候选 K-6）。
//!
//! - **统一 null 句柄门**：hashtable／gamecache 句柄为 0／未知时整链静默（`6f1cf9d0`／
//!   `6f1cf890` `test esi,esi; je → xor eax,eax`）——void 静默、bool／handle／string 返 0。
//! - **`parentKey==0`**：按契约 H2 落「桶查找失败」（写不落槽、读缺省、`HaveSaved*` 假）。
//! - **句柄存活门**（H4）：类型无关（36 份校验器同构），对接 `TickExecCore` 既有句柄域「存在且
//!   未登记销毁」；67 独立核心写 `tag=1` 读不校验 tag（跨类型互相覆盖、不判型——引擎语义，
//!   勿加类型门）；5 共享核心写携 `tag=2..6`、读比对 tag 失配返 null（H5）。
//! - **串域**（沿 `quest_board_natives` 口径）：`S` 实参取字面量串表文本，运行期串 id 不达桥＝
//!   结构化拒，null 串＝空串；返回串仅能回字面量同内容 id，否则结构化拒；空串缺省＝`(STRING,0)`。
//! - **返回 `B` 的写入口**（`SaveStr`／39 `Save*Handle`／`StoreString`／`StoreUnit`）：失败路径
//!   `false`（asm 直证 `eax=0`）；成功路径落 `true`——内层写核返回值未取证，见证据档消费注记
//!   未决⑥，不宣称返回值已还原。
//! - **`SyncStored*`**：先本地落库，再记 E-0210 发包队列条目（不展开 wire 与收侧）。
//! - **`SaveGameCache`／`ReloadGameCachesFromDisk`**（E-0319 增补 JGAP-EV Q8 全体消费，
//!   未决⑤定性勘正＝`FUN_6f1da950` 是磁盘 I/O 族共享门非存/读档体）：解析 null／门
//!   不过→返 `false`、**零交界事件**（引擎早退原样）；过解析/过门→交界事件＋具名结构化拒
//!   （写档核 `FUN_6f2293b0`／重载核 `FUN_6f21a330(1)` 深体沿留，不以成功返回冒充）。

use crate::jass::slot_kind;
use crate::script_runtime::quest_board_natives::{
    LEADERBOARD_HANDLE_BASE, MULTIBOARD_HANDLE_BASE, MULTIBOARD_ITEM_HANDLE_BASE,
    QUEST_HANDLE_BASE, QUEST_ITEM_HANDLE_BASE,
};
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{TickExecCore, HEVENT_HANDLE_BASE, PLAYER_HANDLE_BASE};
use crate::world_runtime::cache_hashtable::{
    CacheBoundaryEvent, ConstGate, HandleLiveness, ScalarKind, ScalarValue, SharedHandleKind,
    StoredKind, StoredValue, SyncPayload, SyncStoreKind,
};
use crate::world_runtime::fx_env::effect::EffectDestroyAction;

const STR_UNREACHABLE: &str = "JASS 串实参为运行期串堆 id（会话域不达桥——文本不可取）";
const SAVE_GAME_CACHE_GAP: &str = "写档核 FUN_6f2293b0 过门链后段（第三门 FUN_6f214220 起）＋容器映射域未展开（E-0319 增补 Q8B-EV2 §④ 站级全形＝三门 e9a0/e910/6f214220→五门→路径拼→0x400/0x800000 门→FUN_6f2f2a50(…,0x1b,0x17ab)→头写→dtor；前两门已转录＝在局/非单机 abort 静默 false；容器压缩/AsyncFile＝E-0092/E-0214 沿留）";
const RELOAD_CACHES_GAP: &str = "重载核 FUN_6f226c50=FUN_6f21a330(1) 深体未展开（E-0319 增补 Q8B-EV2 §④ 站级全形＝同三门→OR 链→头读→param_1 臂→0x1182 版本门两支；容器压缩/AsyncFile＝E-0080/E-0092 映射域沿留）";

#[inline]
fn int_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map_or(0, |s| s.value)
}

#[inline]
fn bool_arg(args: &[Slot], idx: usize) -> bool {
    args.get(idx).is_some_and(|s| s.value != 0)
}

#[inline]
fn real_arg(args: &[Slot], idx: usize) -> f32 {
    args.get(idx)
        .map(|s| f32::from_bits(s.value as u32))
        .unwrap_or(0.0)
}

#[inline]
fn null_slot() -> Slot {
    Slot { kind: 0, value: 0 }
}

#[inline]
fn int_slot(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

#[inline]
fn bool_slot(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

#[inline]
fn real_slot(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

#[inline]
fn handle_slot(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

/// 返回型 `S` 的 null 门槽（`null→0`）。
#[inline]
fn string_null_slot() -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: 0,
    }
}

fn unsupported(name: &str, what: &'static str) -> NativeUnsupported {
    let anchor = crate::jass::native(name).map_or(0, |e| e.fn_va);
    NativeUnsupported {
        name: name.to_string(),
        what,
        anchor,
    }
}

/// `S` 实参取文本：双域（字面量 symtab＋core 串堆〔E-0211 增补R，2026-12-11
/// 迁 core 后桥内可达〕）；两域不达→结构化拒；null 串（非串型槽）＝空串。
fn text_arg(
    core: &TickExecCore,
    name: &str,
    args: &[Slot],
    idx: usize,
) -> Result<String, NativeUnsupported> {
    match args.get(idx) {
        None => Ok(String::new()),
        Some(s) if s.kind == slot_kind::STRING => core
            .literal_text(s.value)
            .map(str::to_string)
            .or_else(|| core.strings.get(s.value).map(str::to_string))
            .ok_or_else(|| unsupported(name, STR_UNREACHABLE)),
        Some(_) => Ok(String::new()),
    }
}

/// native 返回串（E-0211 增补R 内容寻址）：同内容字面量→其 id；未命中入
/// core 串堆取 `RUNTIME_STRING_BASE` 起 id（2026-12-11 闭「返回串不达桥」沿留）。
fn string_result(
    core: &mut TickExecCore,
    name: &str,
    text: &str,
) -> Result<Slot, NativeUnsupported> {
    let _ = name;
    let value = match core.literal_string_id(text) {
        Some(id) => id as i32,
        None => core.strings.intern(text),
    };
    Ok(Slot {
        kind: slot_kind::STRING,
        value,
    })
}

fn player_slot(handle: i32) -> Option<i32> {
    let slot = handle.checked_sub(PLAYER_HANDLE_BASE)?;
    (0..0x1000).contains(&slot).then_some(slot)
}

/// 句柄→产品对象 id（分域基换算；id 0 不存在）。
fn id_of(handle: i32, base: i32) -> Option<u32> {
    u32::try_from(handle.wrapping_sub(base))
        .ok()
        .filter(|&id| id != 0)
}

/// 类型无关存活门（校验器阶梯 `0x6f1ce990`.. 的模型面）：对接 `TickExecCore` 既有句柄域——
/// 句柄 0 恒不存活；其余按各域「存在且未登记销毁」判定，**与请求类型无关**（同类型 Save/Load
/// 共用一份、跨类型读不判型）。5 共享型池句柄（`fx_env` 图像／闪电／贴花／TextTag）不在识别集：
/// 共享核不过此门（B-5／F1），且池下标句柄与统一句柄表不同构。
struct CoreLiveness<'a>(&'a TickExecCore);

impl HandleLiveness for CoreLiveness<'_> {
    fn handle_alive(&self, handle: i32) -> bool {
        if handle == 0 {
            return false;
        }
        let core = self.0;
        let qb = core.quest_board();
        // 触发器域（trigger／boolexpr／condition／action 包装句柄；`trigger_host` 句柄表）。
        core.host.object(handle).is_some()
            // 特效（E-0313 E3）：`DestroyEffect` 立即销毁分支（`vt+0x5c`，E-0292 解析门 null）后
            // 不存活；定时销毁分支存活至到期。
            || matches!(
                core.fx_env.effects.records.get(&handle),
                Some(r) if !matches!(r.destroy_action, Some(EffectDestroyAction::ImmediateDestroy))
            )
            // timer／group／location：容器保留＋销毁请求旗（`[obj+0x20]≠0`，E-0292）。
            || core
                .timers()
                .get(&handle)
                .is_some_and(|t| !t.destroy_requested)
            || core
                .groups()
                .get(&handle)
                .is_some_and(|g| !g.destroy_requested)
            || core
                .locations()
                .get(&handle)
                .is_some_and(|l| !l.destroy_requested)
            // 触发器事件句柄（`HEVENT_HANDLE_BASE + 注册序`）。
            || core
                .registry
                .registrations()
                .iter()
                .any(|r| HEVENT_HANDLE_BASE.wrapping_add(r.seq as i32) == handle)
            // 单位：容器保留＋removed 旗。
            || core.units().get(&handle).is_some_and(|u| !u.removed)
            // 物品：destroyed 旗；物品池：存在。
            || core.items.get(&handle).is_some_and(|i| !i.destroyed)
            || core.item_pools.contains_key(&handle)
            || core.sounds().contains_key(&handle)
            || core.forces().contains_key(&handle)
            || core.rects().contains_key(&handle)
            || core.timer_dialogs().contains_key(&handle)
            || core.dialogs().contains_key(&handle)
            || core.dialog_buttons().contains_key(&handle)
            || player_slot(handle).is_some()
            // 任务／排行榜／多面板族（销毁请求旗；`DestroyQuest` 置 `detached`）。
            || id_of(handle, QUEST_HANDLE_BASE)
                .and_then(|id| qb.quests.quest(id))
                .is_some_and(|q| !q.destroy_requested && !q.detached)
            || id_of(handle, QUEST_ITEM_HANDLE_BASE)
                .and_then(|id| qb.quests.item(id))
                .is_some_and(|q| !q.destroy_requested)
            || id_of(handle, LEADERBOARD_HANDLE_BASE)
                .and_then(|id| qb.leaderboards.get(id))
                .is_some_and(|b| !b.destroy_requested)
            || id_of(handle, MULTIBOARD_HANDLE_BASE)
                .and_then(|id| qb.multiboards.get(id))
                .is_some_and(|b| !b.destroy_requested)
            || id_of(handle, MULTIBOARD_ITEM_HANDLE_BASE)
                .and_then(|id| qb.multiboards.item(id))
                .is_some_and(|b| !b.destroy_requested)
            // Widget（E-0314 四类；致死门≠销毁，存在即存活）。
            || core.terrain_widget.widgets.contains_key(&handle)
            // hashtable（本域）。
            || core.cache_hashtable().hashtables.contains_key(&handle)
            // E-0323 镜头预设 (+cst) 与迷雾修饰器 (+fgm)（Save/LoadCameraSetupHandle & Save/LoadFogModifierHandle，tag=1）。
            || core.camera_fog().camera_setup(handle).is_some()
            || core
                .camera_fog()
                .fog_modifier(handle)
                .is_some_and(|m| !m.destroy_requested)
            // E-0324 可破坏物 / 可跟踪物 (+trk) / 声音 (+snd) 句柄存活门。
            || core.doodad_audio().destructables.get(handle).is_some()
            || core.doodad_audio().trackables.get(handle).is_some()
            || core.doodad_audio().sounds.get(handle).is_some()
    }
}

/// hashtable 句柄解析（`6f1cf9d0`：null／未知 → 无对象）。
fn hashtable_of(core: &TickExecCore, args: &[Slot]) -> Option<i32> {
    let handle = int_arg(args, 0);
    core.cache_hashtable().hashtable(handle).map(|_| handle)
}

/// gamecache 句柄解析（`6f1cf890`：null／未知 → 无对象）。
fn gamecache_of(core: &TickExecCore, args: &[Slot]) -> Option<i32> {
    let handle = int_arg(args, 0);
    core.cache_hashtable().gamecache(handle).map(|_| handle)
}

// ===== 名→型（族内按后缀判型；名集见 dispatch） =====

fn scalar_kind(name: &str) -> ScalarKind {
    if name.ends_with("Boolean") {
        ScalarKind::Boolean
    } else if name.ends_with("Integer") {
        ScalarKind::Integer
    } else if name.ends_with("Real") {
        ScalarKind::Real
    } else {
        // `SaveStr`／`LoadStr`／`RemoveSavedString`／`HaveSavedString`。
        ScalarKind::Str
    }
}

fn stored_kind(name: &str) -> StoredKind {
    if name.ends_with("Boolean") {
        StoredKind::Boolean
    } else if name.ends_with("Integer") {
        StoredKind::Integer
    } else if name.ends_with("Real") {
        StoredKind::Real
    } else if name.ends_with("Unit") {
        StoredKind::Unit
    } else {
        // `StoreString`／`GetStoredString`／`HaveStoredString`／`FlushStoredString`／`SyncStoredString`。
        StoredKind::Str
    }
}

fn sync_kind(name: &str) -> SyncStoreKind {
    match name {
        "SyncStoredBoolean" => SyncStoreKind::Boolean,
        "SyncStoredInteger" => SyncStoreKind::Integer,
        "SyncStoredReal" => SyncStoreKind::Real,
        "SyncStoredUnit" => SyncStoreKind::Unit,
        _ => SyncStoreKind::Str,
    }
}

fn sync_stored_kind(kind: SyncStoreKind) -> StoredKind {
    match kind {
        SyncStoreKind::Boolean => StoredKind::Boolean,
        SyncStoreKind::Integer => StoredKind::Integer,
        SyncStoreKind::Real => StoredKind::Real,
        SyncStoreKind::Str => StoredKind::Str,
        SyncStoreKind::Unit => StoredKind::Unit,
    }
}

// ===== 缺省槽与值槽 =====

/// 标量缺省槽（`Load*` 非命中）：`false／0／0.0／null 串`。
fn scalar_default_slot(kind: ScalarKind) -> Slot {
    match kind {
        ScalarKind::Boolean => bool_slot(false),
        ScalarKind::Integer => int_slot(0),
        ScalarKind::Real => real_slot(0.0),
        ScalarKind::Str => string_null_slot(),
    }
}

/// 标量值→槽（型配对时；串值须 intern，由调用方处理）。
fn scalar_slot(kind: ScalarKind, value: Option<ScalarValue<'_>>) -> Option<Slot> {
    match (kind, value) {
        (ScalarKind::Boolean, Some(ScalarValue::Boolean(b))) => Some(bool_slot(b)),
        (ScalarKind::Integer, Some(ScalarValue::Integer(v))) => Some(int_slot(v)),
        (ScalarKind::Real, Some(ScalarValue::Real(v))) => Some(real_slot(v)),
        _ => None,
    }
}

/// 存量缺省槽（`GetStored*` 非命中）：`false／0／0.0／null 串`。`Unit` 臂不可达——1.27 无
/// `GetStoredUnit` native（`gc_get` 只以四标量型调用）。
fn stored_default_slot(kind: StoredKind) -> Slot {
    match kind {
        StoredKind::Boolean => bool_slot(false),
        StoredKind::Integer => int_slot(0),
        StoredKind::Real => real_slot(0.0),
        StoredKind::Str => string_null_slot(),
        StoredKind::Unit => handle_slot(0),
    }
}

/// 存量值→槽（四标量型配对时；串值须 intern，由调用方处理）。
fn stored_slot(kind: StoredKind, value: Option<StoredValue<'_>>) -> Option<Slot> {
    match (kind, value) {
        (StoredKind::Boolean, Some(StoredValue::Boolean(b))) => Some(bool_slot(b)),
        (StoredKind::Integer, Some(StoredValue::Integer(v))) => Some(int_slot(v)),
        (StoredKind::Real, Some(StoredValue::Real(v))) => Some(real_slot(v)),
        _ => None,
    }
}

// ===== Hashtable 标量与表级 =====

/// `Load{Boolean,Integer,Real,Str}`：hashtable null／无存量 → 缺省。
fn ht_load_scalar(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Result<Slot, NativeUnsupported> {
    let kind = scalar_kind(name);
    let Some(table) = hashtable_of(core, args) else {
        return Ok(scalar_default_slot(kind));
    };
    let (parent, child) = (int_arg(args, 1), int_arg(args, 2));
    let value = core
        .cache_hashtable()
        .hashtable(table)
        .and_then(|ht| ht.load_scalar(kind, parent, child));
    // 先取离 core 借用的 owned 文本，再走 string_result（其需 &mut core intern）。
    let stored_text = match value {
        Some(ScalarValue::Str(s)) => Some(s.to_string()),
        _ => None,
    };
    if let Some(s) = stored_text {
        return string_result(core, name, &s);
    }
    Ok(scalar_slot(kind, value).unwrap_or_else(|| scalar_default_slot(kind)))
}

/// `Save{Boolean,Integer,Real,Str}`：返回槽按签名（仅 `SaveStr` 返 `B`，其余 void）。
fn ht_save_scalar(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Result<Slot, NativeUnsupported> {
    let kind = scalar_kind(name);
    let is_str = kind == ScalarKind::Str;
    // null 门先于取串（入口 call 序：`6f1cf9d0` → `6f0516f0`）。
    let Some(table) = hashtable_of(core, args) else {
        return Ok(if is_str {
            bool_slot(false)
        } else {
            null_slot()
        });
    };
    let (parent, child) = (int_arg(args, 1), int_arg(args, 2));
    let text = if is_str {
        Some(text_arg(core, name, args, 3)?)
    } else {
        None
    };
    let value = match kind {
        ScalarKind::Boolean => ScalarValue::Boolean(bool_arg(args, 3)),
        ScalarKind::Integer => ScalarValue::Integer(int_arg(args, 3)),
        ScalarKind::Real => ScalarValue::Real(real_arg(args, 3)),
        ScalarKind::Str => ScalarValue::Str(text.as_deref().unwrap_or("")),
    };
    let saved = core
        .cache_hashtable_mut()
        .hashtable_mut(table)
        .is_some_and(|ht| ht.save_scalar(kind, parent, child, value));
    Ok(if is_str {
        bool_slot(saved)
    } else {
        null_slot()
    })
}

/// `RemoveSaved{Boolean,Integer,Real,String}`（`kind=Some`）／`RemoveSavedHandle`（`kind=None`）。
fn ht_remove(core: &mut TickExecCore, args: &[Slot], kind: Option<ScalarKind>) -> Slot {
    let Some(table) = hashtable_of(core, args) else {
        return null_slot();
    };
    let (parent, child) = (int_arg(args, 1), int_arg(args, 2));
    if let Some(ht) = core.cache_hashtable_mut().hashtable_mut(table) {
        match kind {
            Some(kind) => {
                ht.remove_scalar(kind, parent, child);
            }
            None => {
                ht.remove_handle(parent, child);
            }
        }
    }
    null_slot()
}

/// `HaveSaved*`（契约 H3 点名；`kind=None` 为 `HaveSavedHandle`）。
fn ht_have(core: &TickExecCore, args: &[Slot], kind: Option<ScalarKind>) -> Slot {
    let Some(table) = hashtable_of(core, args) else {
        return bool_slot(false);
    };
    let (parent, child) = (int_arg(args, 1), int_arg(args, 2));
    let have = core
        .cache_hashtable()
        .hashtable(table)
        .is_some_and(|ht| match kind {
            Some(kind) => ht.have_scalar(kind, parent, child),
            None => ht.have_handle(parent, child),
        });
    bool_slot(have)
}

/// `FlushChildHashtable`（`by_parent=true`）／`FlushParentHashtable`（`by_parent=false`）。
fn ht_flush(core: &mut TickExecCore, args: &[Slot], by_parent: bool) -> Slot {
    let Some(table) = hashtable_of(core, args) else {
        return null_slot();
    };
    let key = int_arg(args, 1);
    if let Some(ht) = core.cache_hashtable_mut().hashtable_mut(table) {
        if by_parent {
            ht.flush_child(key);
        } else {
            ht.flush_parent(key);
        }
    }
    null_slot()
}

// ===== 句柄族（H4／H5） =====

/// 67 独立核心 `Save*Handle`（Save 核 `0x6f1d2360..0x6f1d2db0`，34 份）：hashtable null → 静默
/// `false`；类型门（先）→ 桶查找（后）；落槽 `tag=1`。门值先在只读视图求出，再驱动写路径。
fn save_independent_handle(core: &mut TickExecCore, args: &[Slot]) -> Slot {
    let Some(table) = hashtable_of(core, args) else {
        return bool_slot(false);
    };
    let (parent, child, handle) = (int_arg(args, 1), int_arg(args, 2), int_arg(args, 3));
    let gate = ConstGate(CoreLiveness(core).handle_alive(handle));
    let saved = core
        .cache_hashtable_mut()
        .hashtable_mut(table)
        .is_some_and(|ht| ht.save_handle(&gate, parent, child, handle));
    bool_slot(saved)
}

/// 67 独立核心 `Load*Handle`（Load 核 `0x6f1d1910..0x6f1d2310`，33 份）：null／无存量／存量
/// 已销毁 → null；存活 → 存量原值。
fn load_independent_handle(core: &TickExecCore, args: &[Slot]) -> Slot {
    let Some(table) = hashtable_of(core, args) else {
        return handle_slot(0);
    };
    let (parent, child) = (int_arg(args, 1), int_arg(args, 2));
    let loaded = core
        .cache_hashtable()
        .hashtable(table)
        .and_then(|ht| ht.load_handle(&CoreLiveness(core), parent, child));
    handle_slot(loaded.unwrap_or(0))
}

/// 5 共享核心 `Save*Handle`（Save 核 `0x6f1f3a90`）：**无类型门直写**，携类型 tag。
fn save_shared_handle(core: &mut TickExecCore, args: &[Slot], kind: SharedHandleKind) -> Slot {
    let Some(table) = hashtable_of(core, args) else {
        return bool_slot(false);
    };
    let (parent, child, handle) = (int_arg(args, 1), int_arg(args, 2), int_arg(args, 3));
    let saved = core
        .cache_hashtable_mut()
        .hashtable_mut(table)
        .is_some_and(|ht| ht.save_shared_handle(parent, child, kind, handle));
    bool_slot(saved)
}

/// 5 共享核心 `Load*Handle`（Load 核 `0x6f1f09c0`）：tag 失配 → null。
fn load_shared_handle(core: &TickExecCore, args: &[Slot], kind: SharedHandleKind) -> Slot {
    let Some(table) = hashtable_of(core, args) else {
        return handle_slot(0);
    };
    let (parent, child) = (int_arg(args, 1), int_arg(args, 2));
    let loaded = core
        .cache_hashtable()
        .hashtable(table)
        .and_then(|ht| ht.load_shared_handle(parent, child, kind));
    handle_slot(loaded.unwrap_or(0))
}

// ===== GameCache（H6） =====

/// `Store{Boolean,Integer,Real,String}` 落库核（null gamecache → `false`，不取串）。
fn gc_store_value(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
    kind: StoredKind,
) -> Result<bool, NativeUnsupported> {
    let Some(cache) = gamecache_of(core, args) else {
        return Ok(false);
    };
    let mission = text_arg(core, name, args, 1)?;
    let key = text_arg(core, name, args, 2)?;
    let text = if kind == StoredKind::Str {
        Some(text_arg(core, name, args, 3)?)
    } else {
        None
    };
    let value = match kind {
        StoredKind::Boolean => StoredValue::Boolean(bool_arg(args, 3)),
        StoredKind::Integer => StoredValue::Integer(int_arg(args, 3)),
        StoredKind::Real => StoredValue::Real(real_arg(args, 3)),
        StoredKind::Unit => StoredValue::Unit(int_arg(args, 3)),
        StoredKind::Str => StoredValue::Str(text.as_deref().unwrap_or("")),
    };
    Ok(core
        .cache_hashtable_mut()
        .gamecache_mut(cache)
        .is_some_and(|gc| gc.store(kind, &mission, &key, value)))
}

/// `StoreUnit 0x6f1f8380`：额外先过单位门 `0x6f1d1550`（null／已移除 → 静默不写，`false`）。
fn gc_store_unit(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Result<bool, NativeUnsupported> {
    let Some(cache) = gamecache_of(core, args) else {
        return Ok(false);
    };
    let mission = text_arg(core, name, args, 1)?;
    let key = text_arg(core, name, args, 2)?;
    let unit = int_arg(args, 3);
    let gate = ConstGate(CoreLiveness(core).handle_alive(unit));
    Ok(core
        .cache_hashtable_mut()
        .gamecache_mut(cache)
        .is_some_and(|gc| gc.store_unit(&gate, &mission, &key, unit)))
}

/// `GetStored*`：null gamecache／无存量 → 缺省。
fn gc_get(core: &mut TickExecCore, name: &str, args: &[Slot]) -> Result<Slot, NativeUnsupported> {
    let kind = stored_kind(name);
    let Some(cache) = gamecache_of(core, args) else {
        return Ok(stored_default_slot(kind));
    };
    let mission = text_arg(core, name, args, 1)?;
    let key = text_arg(core, name, args, 2)?;
    let value = core
        .cache_hashtable()
        .gamecache(cache)
        .and_then(|gc| gc.get(kind, &mission, &key));
    // 先取离 core 借用的 owned 文本，再走 string_result（其需 &mut core intern）。
    let stored_text = match value {
        Some(StoredValue::Str(s)) => Some(s.to_string()),
        _ => None,
    };
    if let Some(s) = stored_text {
        return string_result(core, name, &s);
    }
    Ok(stored_slot(kind, value).unwrap_or_else(|| stored_default_slot(kind)))
}

/// `HaveStored*`。
fn gc_have(core: &TickExecCore, name: &str, args: &[Slot]) -> Result<Slot, NativeUnsupported> {
    let kind = stored_kind(name);
    let Some(cache) = gamecache_of(core, args) else {
        return Ok(bool_slot(false));
    };
    let mission = text_arg(core, name, args, 1)?;
    let key = text_arg(core, name, args, 2)?;
    let have = core
        .cache_hashtable()
        .gamecache(cache)
        .is_some_and(|gc| gc.have(kind, &mission, &key));
    Ok(bool_slot(have))
}

/// 清域范围。
enum FlushScope {
    /// `FlushStored{五型}(gc, missionKey, key)`：本型单槽。
    Stored(StoredKind),
    /// `FlushStoredMission(gc, missionKey)`。
    Mission,
    /// `FlushGameCache(gc)`。
    All,
}

fn gc_flush(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
    scope: FlushScope,
) -> Result<Slot, NativeUnsupported> {
    let Some(cache) = gamecache_of(core, args) else {
        return Ok(null_slot());
    };
    let (mission, key) = match scope {
        FlushScope::Stored(_) => (
            Some(text_arg(core, name, args, 1)?),
            Some(text_arg(core, name, args, 2)?),
        ),
        FlushScope::Mission => (Some(text_arg(core, name, args, 1)?), None),
        FlushScope::All => (None, None),
    };
    let Some(gc) = core.cache_hashtable_mut().gamecache_mut(cache) else {
        return Ok(null_slot());
    };
    match scope {
        FlushScope::Stored(kind) => {
            gc.flush_stored(
                kind,
                mission.as_deref().unwrap_or(""),
                key.as_deref().unwrap_or(""),
            );
        }
        FlushScope::Mission => {
            gc.flush_mission(mission.as_deref().unwrap_or(""));
        }
        FlushScope::All => {
            gc.flush_all();
        }
    }
    Ok(null_slot())
}

/// `SyncStored*`（三参 `(Hgamecache;SS)V`）：从本地 `GameCache` 读取 `(mission,key)` 既有存量
/// 并推入 E-0210 发包队列（命中走 `SyncStore*` 子码 `0xa006b..0xa006f`，未命中不污染本地表、走
/// `SyncClear*` 子码 `0xa0070..0xa0074`，见 E-0210 事实③；`SyncStoredUnit` 入口 call 表无
/// `0x6f1d1550` 不重过单位门）。null gamecache → 整链静默。
fn gc_sync(core: &mut TickExecCore, name: &str, args: &[Slot]) -> Result<Slot, NativeUnsupported> {
    let Some(cache) = gamecache_of(core, args) else {
        return Ok(null_slot());
    };
    let kind = sync_kind(name);
    let stored = sync_stored_kind(kind);
    let mission = text_arg(core, name, args, 1)?;
    let key = text_arg(core, name, args, 2)?;
    let (cache_name, had_stored, payload) = {
        let Some(gc) = core.cache_hashtable().gamecache(cache) else {
            return Ok(null_slot());
        };
        let (had, payload) = match gc.get(stored, &mission, &key) {
            Some(StoredValue::Boolean(v)) => (true, SyncPayload::Boolean(v)),
            Some(StoredValue::Integer(v)) => (true, SyncPayload::Integer(v)),
            Some(StoredValue::Real(v)) => (true, SyncPayload::Real(v)),
            Some(StoredValue::Str(s)) => (true, SyncPayload::Str(s.to_string())),
            Some(StoredValue::Unit(u)) => (true, SyncPayload::Unit(u)),
            None => (
                false,
                match kind {
                    SyncStoreKind::Boolean => SyncPayload::Boolean(false),
                    SyncStoreKind::Integer => SyncPayload::Integer(0),
                    SyncStoreKind::Real => SyncPayload::Real(0.0),
                    SyncStoreKind::Str => SyncPayload::Str(String::new()),
                    SyncStoreKind::Unit => SyncPayload::Unit(0),
                },
            ),
        };
        (gc.name.clone(), had, payload)
    };
    core.cache_hashtable_mut()
        .push_sync(kind, &cache_name, &mission, &key, had_stored, payload);
    Ok(null_slot())
}

/// 会话窄输入 → 磁盘 I/O 族共享门 `FUN_6f1da950`（门体转录＝
/// [`crate::world_runtime::misc_ui_flow::flow_save::disk_io_gate`]；极性映射见
/// `tick_exec::state` M2-W 桥辅助面——`multiplayer=false` 承载 `FUN_6f30e910()==0`、
/// `replay=false` 承载 `FUN_6f30e9a0()==0`＝对局会话在局门，E-0319 增补 Q8B-EV2 §③
/// 标签收窄——输入建模不变）。
fn disk_io_gate_open(core: &TickExecCore) -> bool {
    crate::world_runtime::misc_ui_flow::flow_save::disk_io_gate(
        !core.session_not_networked(),
        !core.session_not_replay(),
    )
}

/// 写档核前两门 abort 判定（E-0319 增补 Q8B-EV2 §④：写档核 `FUN_6f2293b0` 头站
/// `call FUN_6f30e9a0; test; jne→abort`（0x6f2293e2/0x6f2293e9）→`call FUN_6f30e910;
/// test; jne→abort`（0x6f2293ef/0x6f2293f6）→abort 形＝`xor eax,eax` 返 0）——
/// 会话窄输入同 [`disk_io_gate_open`] 两支（在局 ∨ 非单机任一→核内 abort）。
fn save_cache_kernel_front_gates_abort(core: &TickExecCore) -> bool {
    !core.session_not_replay() || !core.session_not_networked()
}

/// `SaveGameCache 0x6f1f3790`（E-0319 增补 JGAP-EV Q8 全体＋Q8B-EV2 §④⑤ 全形升级）：
/// 解析 `FUN_6f1cf890` null→静默返 `false`（零交界事件——`test eax,eax; jne; pop ebp;
/// ret` eax=0）；过解析→上下文惰建 `FUN_6f1c3170`（建后零参重载核臂沿注）→尾跳
/// 写档核 `FUN_6f2293b0`（0x6f1f37af jmp 形＝效验 token 触发站）：**核内前两门**
/// FUN_6f30e9a0/FUN_6f30e910（本名不经共享门 `FUN_6f1da950`，七站列无 SaveGameCache）
/// abort→静默返 `false`、零交界事件；过两门→交界事件＋具名结构化拒（第三门
/// FUN_6f214220 起＝深体＋容器映射域沿留）。栈参 gamecache 句柄＝效验 token
/// （`[ebp+8]` 零站，EV2 A7）。
fn gc_save_game_cache(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Result<Option<Slot>, NativeUnsupported> {
    let cache_name = gamecache_of(core, args)
        .and_then(|cache| core.cache_hashtable().gamecache(cache))
        .map(|gc| gc.name.clone());
    let Some(cache_name) = cache_name else {
        return Ok(Some(bool_slot(false)));
    };
    if save_cache_kernel_front_gates_abort(core) {
        return Ok(Some(bool_slot(false)));
    }
    core.cache_hashtable_mut()
        .push_boundary(CacheBoundaryEvent::SaveGameCache { cache_name });
    Err(unsupported(name, SAVE_GAME_CACHE_GAP))
}

/// `ReloadGameCachesFromDisk 0x6f1f2c40`（E-0319 增补 JGAP-EV Q8 全体＋Q8B-EV2 §④
/// 注记全形）：共享门 `FUN_6f1da950`（站 0x6f1f2c47，+7）先于一切——门不过返 `false`
/// （`pop esi; ret` eax=0，零交界事件）；过门→交界事件＋具名结构化拒（`FUN_6f1c3170`
/// 惰建臂含建后零参重载核运行→尾跳 `FUN_6f226c50`＝push 1;call FUN_6f21a330;ret→
/// 核内同三门→OR 链→头读→param_1=1 复位臂→0x1182 版本门两支，深体＝E-0080/E-0092
/// 格式映射域沿留）。
fn gc_reload_game_caches(
    core: &mut TickExecCore,
    name: &str,
) -> Result<Option<Slot>, NativeUnsupported> {
    if !disk_io_gate_open(core) {
        return Ok(Some(bool_slot(false)));
    }
    core.cache_hashtable_mut()
        .push_boundary(CacheBoundaryEvent::ReloadGameCachesFromDisk);
    Err(unsupported(name, RELOAD_CACHES_GAP))
}

fn dispatch(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Result<Option<Slot>, NativeUnsupported> {
    match name {
        // ══ H2／H3：Hashtable（CACHE 45 中的 17 名）＋契约 H3 点名的 HaveSaved* 5 名 ══
        "InitHashtable" => Ok(Some(handle_slot(
            core.cache_hashtable_mut().init_hashtable(),
        ))),
        "LoadBoolean" | "LoadInteger" | "LoadReal" | "LoadStr" => {
            ht_load_scalar(core, name, args).map(Some)
        }
        "SaveBoolean" | "SaveInteger" | "SaveReal" | "SaveStr" => {
            ht_save_scalar(core, name, args).map(Some)
        }
        "RemoveSavedBoolean" | "RemoveSavedInteger" | "RemoveSavedReal" | "RemoveSavedString" => {
            Ok(Some(ht_remove(core, args, Some(scalar_kind(name)))))
        }
        "RemoveSavedHandle" => Ok(Some(ht_remove(core, args, None))),
        "HaveSavedBoolean" | "HaveSavedInteger" | "HaveSavedReal" | "HaveSavedString" => {
            Ok(Some(ht_have(core, args, Some(scalar_kind(name)))))
        }
        "HaveSavedHandle" => Ok(Some(ht_have(core, args, None))),
        "FlushChildHashtable" => Ok(Some(ht_flush(core, args, true))),
        "FlushParentHashtable" => Ok(Some(ht_flush(core, args, false))),

        // ══ H4：67 独立核心——Load 33（薄壳 `push [ebp+0x10]; mov edx,[ebp+0xc]; mov ecx,[ebp+8]`） ══
        "LoadAbilityHandle"
        | "LoadBooleanExprHandle"
        | "LoadButtonHandle"
        | "LoadDefeatConditionHandle"
        | "LoadDestructableHandle"
        | "LoadDialogHandle"
        | "LoadEffectHandle"
        | "LoadFogModifierHandle"
        | "LoadForceHandle"
        | "LoadGroupHandle"
        | "LoadHashtableHandle"
        | "LoadItemHandle"
        | "LoadItemPoolHandle"
        | "LoadLeaderboardHandle"
        | "LoadLocationHandle"
        | "LoadMultiboardHandle"
        | "LoadMultiboardItemHandle"
        | "LoadPlayerHandle"
        | "LoadQuestHandle"
        | "LoadQuestItemHandle"
        | "LoadRectHandle"
        | "LoadRegionHandle"
        | "LoadSoundHandle"
        | "LoadTimerDialogHandle"
        | "LoadTimerHandle"
        | "LoadTrackableHandle"
        | "LoadTriggerActionHandle"
        | "LoadTriggerConditionHandle"
        | "LoadTriggerEventHandle"
        | "LoadTriggerHandle"
        | "LoadUnitHandle"
        | "LoadUnitPoolHandle"
        | "LoadWidgetHandle" => Ok(Some(load_independent_handle(core, args))),
        // ══ H4：67 独立核心——Save 34（薄壳 `push [ebp+0x14]; mov edx,[ebp+0xc];
        // `push [ebp+0x10]; mov ecx,[ebp+8]`） ══
        "SaveAbilityHandle"
        | "SaveAgentHandle"
        | "SaveBooleanExprHandle"
        | "SaveButtonHandle"
        | "SaveDefeatConditionHandle"
        | "SaveDestructableHandle"
        | "SaveDialogHandle"
        | "SaveEffectHandle"
        | "SaveFogModifierHandle"
        | "SaveForceHandle"
        | "SaveGroupHandle"
        | "SaveHashtableHandle"
        | "SaveItemHandle"
        | "SaveItemPoolHandle"
        | "SaveLeaderboardHandle"
        | "SaveLocationHandle"
        | "SaveMultiboardHandle"
        | "SaveMultiboardItemHandle"
        | "SavePlayerHandle"
        | "SaveQuestHandle"
        | "SaveQuestItemHandle"
        | "SaveRectHandle"
        | "SaveRegionHandle"
        | "SaveSoundHandle"
        | "SaveTimerDialogHandle"
        | "SaveTimerHandle"
        | "SaveTrackableHandle"
        | "SaveTriggerActionHandle"
        | "SaveTriggerConditionHandle"
        | "SaveTriggerEventHandle"
        | "SaveTriggerHandle"
        | "SaveUnitHandle"
        | "SaveUnitPoolHandle"
        | "SaveWidgetHandle" => Ok(Some(save_independent_handle(core, args))),

        // ══ H5：5 共享核心（入口 `mov ecx,<tag>`；Load 栈 2 参／Save 栈 3 参） ══
        "LoadTextTagHandle" => Ok(Some(load_shared_handle(
            core,
            args,
            SharedHandleKind::TextTag,
        ))),
        "LoadLightningHandle" => Ok(Some(load_shared_handle(
            core,
            args,
            SharedHandleKind::Lightning,
        ))),
        "LoadImageHandle" => Ok(Some(load_shared_handle(
            core,
            args,
            SharedHandleKind::Image,
        ))),
        "LoadUbersplatHandle" => Ok(Some(load_shared_handle(
            core,
            args,
            SharedHandleKind::Ubersplat,
        ))),
        "LoadFogStateHandle" => Ok(Some(load_shared_handle(
            core,
            args,
            SharedHandleKind::FogState,
        ))),
        "SaveTextTagHandle" => Ok(Some(save_shared_handle(
            core,
            args,
            SharedHandleKind::TextTag,
        ))),
        "SaveLightningHandle" => Ok(Some(save_shared_handle(
            core,
            args,
            SharedHandleKind::Lightning,
        ))),
        "SaveImageHandle" => Ok(Some(save_shared_handle(
            core,
            args,
            SharedHandleKind::Image,
        ))),
        "SaveUbersplatHandle" => Ok(Some(save_shared_handle(
            core,
            args,
            SharedHandleKind::Ubersplat,
        ))),
        "SaveFogStateHandle" => Ok(Some(save_shared_handle(
            core,
            args,
            SharedHandleKind::FogState,
        ))),

        // ══ H6：GameCache（CACHE 45 中的 28 名） ══
        "InitGameCache" => {
            let cache_name = text_arg(core, name, args, 0)?;
            Ok(Some(handle_slot(
                core.cache_hashtable_mut().init_game_cache(&cache_name),
            )))
        }
        "StoreBoolean" | "StoreInteger" | "StoreReal" => {
            gc_store_value(core, name, args, stored_kind(name))?;
            Ok(Some(null_slot()))
        }
        "StoreString" => Ok(Some(bool_slot(gc_store_value(
            core,
            name,
            args,
            StoredKind::Str,
        )?))),
        "StoreUnit" => Ok(Some(bool_slot(gc_store_unit(core, name, args)?))),
        "SyncStoredBoolean" | "SyncStoredInteger" | "SyncStoredReal" | "SyncStoredString"
        | "SyncStoredUnit" => gc_sync(core, name, args).map(Some),
        // `GetStored*` 仅四名：1.27 `common.j`／native 表无 `GetStoredUnit`（单位读回＝`RestoreUnit`，
        // E-0319 勘正 K-4 归 E-0318）。
        "GetStoredBoolean" | "GetStoredInteger" | "GetStoredReal" | "GetStoredString" => {
            gc_get(core, name, args).map(Some)
        }
        "HaveStoredBoolean" | "HaveStoredInteger" | "HaveStoredReal" | "HaveStoredString"
        | "HaveStoredUnit" => gc_have(core, name, args).map(Some),
        "FlushStoredBoolean" | "FlushStoredInteger" | "FlushStoredReal" | "FlushStoredString"
        | "FlushStoredUnit" => {
            gc_flush(core, name, args, FlushScope::Stored(stored_kind(name))).map(Some)
        }
        "FlushStoredMission" => gc_flush(core, name, args, FlushScope::Mission).map(Some),
        "FlushGameCache" => gc_flush(core, name, args, FlushScope::All).map(Some),
        "SaveGameCache" => gc_save_game_cache(core, name, args),
        "ReloadGameCachesFromDisk" => gc_reload_game_caches(core, name),
        _ => Ok(None),
    }
}

/// 分发 122 名＋`HaveSaved*` 5 名：`None`＝非本域名（交外层继续分派）。
pub fn try_call_cache_hashtable(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    match dispatch(core, name, args) {
        Ok(Some(slot)) => Some(Ok(slot)),
        Ok(None) => None,
        Err(e) => Some(Err(e)),
    }
}
