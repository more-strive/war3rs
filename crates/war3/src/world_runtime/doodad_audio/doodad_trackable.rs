//! E-0324 契约 D2：可破坏物矩形枚举/事件/集结点上下文、装饰物动画（`CDoodads`）与可跟踪物
//! `CTrackable`（12 ＋ 2 已落对齐）。
//!
//! 严格按 `docs/evidence/e0324.md` §②／契约 D2 与 `evidence/summaries/e0324-doodad-audio-emu.txt`
//! Q2-F1..F6、Q2-G1..G5 落码：
//! - `SetDoodadAnimation` / `SetDoodadAnimationRect`：对 `doodadID` 先做 `bswap32`（`-1` 通配），
//!   圆形版严格 `d^2 < r^2`、`nearestOnly` 按距离升序截断为 1；
//! - `CDoodad_SetAnim`：大小写不敏感匹配 `"soundon"` / `"soundoff"` / `"show"`（清 bit27） /
//!   `"hide"`（置 bit27）；普通动画写动画槽＋状态（`animRandom ? 7 : 5`）＋5 字节前缀 `"death"` 关音；
//! - `CTrackable`（`'+trk' = 0x2b74726b`）：`GetTriggeringTrackable` 严格检 `(event_id - 7) <= 1`
//!   （`0x80207` Hit / `0x80208` Track）；
//! - `EnumDestructablesInRect`：过滤槽 9（`GetFilterDestructable`）与枚举槽 12（`GetEnumDestructable`）
//!   嵌套压弹栈；`GetOrderTargetDestructable` 限定事件 `0x80228` / `0x8024d`。

use std::collections::BTreeMap;

use super::destructable::DestructableStore;

/// `CDoodad` 隐藏标志位（`[rec+0x84] bit27 = 0x0800_0000`）。
pub const DOODAD_FLAG_HIDDEN: u32 = 0x0800_0000;
/// `CTrackable` 4CC 标识（`'+trk'`，`0x6f214d20`）。
pub const FOURCC_TRACKABLE: u32 = 0x2b74_726b;
/// `TriggerRegisterTrackableHitEvent` 事件码（`0x6f25cde5`）。
pub const EVENT_TRACKABLE_HIT: u32 = 0x0008_0207;
/// `TriggerRegisterTrackableTrackEvent` 事件码（`0x6f25ce0e`）。
pub const EVENT_TRACKABLE_TRACK: u32 = 0x0008_0208;
/// `GetOrderTargetDestructable` 允许的两个事件码（`0x6f1e37f0` / `0x6f1e37f7`）。
pub const EVENT_ORDER_TARGET_DEST_A: u32 = 0x0008_0228;
pub const EVENT_ORDER_TARGET_DEST_B: u32 = 0x0008_024d;

/// 可跟踪物句柄域基址。
pub const TRACKABLE_HANDLE_BASE: i32 = 0x2F41_0000;

/// 装饰物音控日志（`0x6f75d080(rec, enable)`，Q2-F1/F2/F5/F6）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoodadSoundEvent {
    pub index: usize,
    pub enable: bool,
}

/// 地图装饰物记录（对应 `CDoodads` 0x188B 条目相关字段）。
#[derive(Debug, Clone, PartialEq)]
pub struct DoodadRecord {
    /// `[rec+0x04]`：`bswap32` 后的 4CC（与 `SetDoodadAnimation` 实参 `bswap32(doodadID)` 直接比对）。
    pub type_id_swapped: u32,
    pub x: f32,
    pub y: f32,
    /// `[rec+0x84]` 位域（`bit27 = DOODAD_FLAG_HIDDEN`）。
    pub flags_84: u32,
    /// `[rec+0x150]` 动画命令状态（普通动画写入 `animRandom ? 7 : 5`）。
    pub anim_state_150: u32,
    /// 拷贝进 `[dmgr+0x148]` 动画槽的最近动画名。
    pub anim_name: String,
    /// 最近音控状态（`Some(true)` 开音 / `Some(false)` 关音）。
    pub sound_enabled: Option<bool>,
}

impl DoodadRecord {
    /// 按 JASS 4CC 构造（内部按引擎布局存 `bswap32(raw_fourcc)`）。
    pub fn from_fourcc(raw_fourcc: u32, x: f32, y: f32) -> Self {
        Self {
            type_id_swapped: raw_fourcc.swap_bytes(),
            x,
            y,
            flags_84: 0,
            anim_state_150: 0,
            anim_name: String::new(),
            sound_enabled: None,
        }
    }
}

/// 装饰物管理器（对应 `CDoodads` 动画命令核 `0x6f75c6d0` 及两枚查询核 `0x6f752870/0x6f752bb0`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DoodadManager {
    pub records: Vec<DoodadRecord>,
    pub sound_log: Vec<DoodadSoundEvent>,
}

impl DoodadManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_doodad(&mut self, rec: DoodadRecord) -> usize {
        let idx = self.records.len();
        self.records.push(rec);
        idx
    }

    /// `CDoodad_SetAnim`（`0x6f75c6d0`，Q2-F1..F6）：
    /// - `"soundon"` / `"soundoff"`（大小写不敏感）仅调音控回调 `0x6f75d080`；
    /// - `"show"` 清 `[+0x84] bit27`、`"hide"` 置 `[+0x84] bit27`，不写音控日志；
    /// - 其余作为普通动画写入 `anim_name`、写 `anim_state_150 = if anim_random { 7 } else { 5 }`，
    ///   若 5 字节不区分大小写前缀为 `"death"` 则关音，否则开音。
    pub fn set_anim_at(&mut self, index: usize, anim: &str, anim_random: bool) -> bool {
        let Some(rec) = self.records.get_mut(index) else {
            return false;
        };
        if anim.eq_ignore_ascii_case("soundon") {
            rec.sound_enabled = Some(true);
            self.sound_log.push(DoodadSoundEvent {
                index,
                enable: true,
            });
            return true;
        }
        if anim.eq_ignore_ascii_case("soundoff") {
            rec.sound_enabled = Some(false);
            self.sound_log.push(DoodadSoundEvent {
                index,
                enable: false,
            });
            return true;
        }
        if anim.eq_ignore_ascii_case("show") {
            rec.flags_84 &= !DOODAD_FLAG_HIDDEN;
            return true;
        }
        if anim.eq_ignore_ascii_case("hide") {
            rec.flags_84 |= DOODAD_FLAG_HIDDEN;
            return true;
        }
        rec.anim_name = anim.to_string();
        rec.anim_state_150 = if anim_random { 7 } else { 5 };
        let is_death = anim
            .as_bytes()
            .get(..5)
            .is_some_and(|p| p.eq_ignore_ascii_case(b"death"));
        let enable = !is_death;
        rec.sound_enabled = Some(enable);
        self.sound_log.push(DoodadSoundEvent { index, enable });
        true
    }

    /// `SetDoodadAnimation`（`0x6f1f4be0 → 0x6f76f310`）：
    /// - `doodad_id` 先做 `bswap32`（`-1` 即 `0xFFFF_FFFF` 通配）；
    /// - 圆形过滤采用严格 `dx*dx + dy*dy < radius*radius`；
    /// - `nearest_only == true` 按 `d^2` 升序排序后截断为 1。
    #[allow(clippy::too_many_arguments)]
    pub fn set_doodad_animation(
        &mut self,
        x: f32,
        y: f32,
        radius: f32,
        doodad_id: i32,
        nearest_only: bool,
        anim: &str,
        anim_random: bool,
    ) -> usize {
        let wildcard = doodad_id == -1;
        let swapped = (doodad_id as u32).swap_bytes();
        let r2 = radius * radius;
        let mut hits: Vec<(usize, f32)> = self
            .records
            .iter()
            .enumerate()
            .filter_map(|(i, rec)| {
                if !wildcard && rec.type_id_swapped != swapped {
                    return None;
                }
                let dx = rec.x - x;
                let dy = rec.y - y;
                let d2 = dx * dx + dy * dy;
                (d2 < r2).then_some((i, d2))
            })
            .collect();
        if nearest_only && hits.len() > 1 {
            hits.sort_by(|a, b| a.1.total_cmp(&b.1));
            hits.truncate(1);
        }
        let count = hits.len();
        for (idx, _) in hits {
            self.set_anim_at(idx, anim, anim_random);
        }
        count
    }

    /// `SetDoodadAnimationRect`（`0x6f1f4c40 → 0x6f76f3e0`）：同 `bswap32`（`-1` 通配），矩形闭区间。
    #[allow(clippy::too_many_arguments)]
    pub fn set_doodad_animation_rect(
        &mut self,
        min_x: f32,
        min_y: f32,
        max_x: f32,
        max_y: f32,
        doodad_id: i32,
        anim: &str,
        anim_random: bool,
    ) -> usize {
        let wildcard = doodad_id == -1;
        let swapped = (doodad_id as u32).swap_bytes();
        let hits: Vec<usize> = self
            .records
            .iter()
            .enumerate()
            .filter_map(|(i, rec)| {
                if !wildcard && rec.type_id_swapped != swapped {
                    return None;
                }
                (rec.x >= min_x && rec.x <= max_x && rec.y >= min_y && rec.y <= max_y).then_some(i)
            })
            .collect();
        let count = hits.len();
        for idx in hits {
            self.set_anim_at(idx, anim, anim_random);
        }
        count
    }
}

/// 可跟踪物 `CTrackable` 记录（4CC `'+trk'`）。
#[derive(Debug, Clone, PartialEq)]
pub struct TrackableRecord {
    pub handle: i32,
    pub model: String,
    pub x: f32,
    pub y: f32,
    pub facing: f32,
}

/// 可跟踪物容器。
#[derive(Debug, Clone, PartialEq)]
pub struct TrackableStore {
    pub records: BTreeMap<i32, TrackableRecord>,
    pub next_handle: i32,
}

impl TrackableStore {
    pub fn new() -> Self {
        Self {
            records: BTreeMap::new(),
            next_handle: TRACKABLE_HANDLE_BASE,
        }
    }

    /// `CreateTrackable`（`0x6f1dec90 → 0x6f21a7c0`）。
    pub fn create(&mut self, model: &str, x: f32, y: f32, facing: f32) -> i32 {
        let handle = self.next_handle;
        self.next_handle = self.next_handle.wrapping_add(1);
        self.records.insert(
            handle,
            TrackableRecord {
                handle,
                model: model.to_string(),
                x,
                y,
                facing,
            },
        );
        handle
    }

    pub fn get(&self, handle: i32) -> Option<&TrackableRecord> {
        self.records.get(&handle)
    }
}

impl Default for TrackableStore {
    fn default() -> Self {
        Self::new()
    }
}

/// `GetTriggeringTrackable`（`0x6f1e5e90`，Q2-G1..G4）：
/// 检查 `(event_id_low - 7) <= 1`（接受低位 `7`/`8` 或完整事件码 `0x80207`/`0x80208`）。
#[inline]
pub fn filter_triggering_trackable(event_id: u32, trackable_handle: i32) -> i32 {
    let low = event_id & 0xFFFF;
    if low == 7 || low == 8 || event_id == EVENT_TRACKABLE_HIT || event_id == EVENT_TRACKABLE_TRACK
    {
        trackable_handle
    } else {
        0
    }
}

/// `EnumDestructablesInRect` 枚举计划（桥侧无 VM 时记录快照，供运行器/测试驱动压弹栈执行）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumDestructablesPlan {
    pub rect: i32,
    pub filter: i32,
    pub action_entry: u32,
    pub snapshot: Vec<i32>,
}

/// D2 枚举栈与事件/命令/集结点上下文面。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DestructableEventContext {
    /// 槽 9 过滤栈（`GetFilterDestructable@0x6f1e2470`，支持嵌套枚举）。
    pub filter_stack: Vec<i32>,
    /// 槽 12 枚举栈（`GetEnumDestructable@0x6f1e2150`，支持嵌套枚举）。
    pub enum_stack: Vec<i32>,
    /// `EnumDestructablesInRect` 桥调用产出的待执行计划队列。
    pub enum_plans: Vec<EnumDestructablesPlan>,
    /// `GetTriggerDestructable@0x6f1e5d30` 事件源句柄（读回时必过 `DestructableStore::get` 存活校验）。
    pub trigger_dest: Option<i32>,
    /// `GetOrderTargetDestructable@0x6f1e37c0` 当前订单事件码（须为 `0x80228` 或 `0x8024d`）。
    pub order_event_id: u32,
    /// `GetOrderTargetDestructable` 订单目标可破坏物句柄（读回时必过存活校验）。
    pub order_target_dest: Option<i32>,
    /// `GetUnitRallyDestructable@0x6f1e63f0` 单位→集结目标可破坏物表（读回时必过存活校验）。
    pub unit_rally_dest: BTreeMap<i32, i32>,
    /// `GetTriggeringTrackable@0x6f1e5e90` 当前触发事件 id 与可跟踪物句柄。
    pub trackable_event_id: u32,
    pub triggering_trackable: i32,
}

impl DestructableEventContext {
    pub fn push_filter(&mut self, handle: i32) {
        self.filter_stack.push(handle);
    }

    pub fn pop_filter(&mut self) -> Option<i32> {
        self.filter_stack.pop()
    }

    #[inline]
    pub fn filter_destructable(&self) -> i32 {
        self.filter_stack.last().copied().unwrap_or(0)
    }

    pub fn push_enum(&mut self, handle: i32) {
        self.enum_stack.push(handle);
    }

    pub fn pop_enum(&mut self) -> Option<i32> {
        self.enum_stack.pop()
    }

    #[inline]
    pub fn enum_destructable(&self) -> i32 {
        self.enum_stack.last().copied().unwrap_or(0)
    }

    /// 闭环执行一次带闭包过滤＋动作的矩形枚举（严格压弹槽 9 → 槽 12 顺序，支持嵌套）。
    pub fn run_enum_in_rect<F, A>(
        &mut self,
        store: &DestructableStore,
        min_x: f32,
        min_y: f32,
        max_x: f32,
        max_y: f32,
        mut filter: F,
        mut action: A,
    ) where
        F: FnMut(&mut Self) -> bool,
        A: FnMut(&mut Self),
    {
        let handles = store.handles_in_rect(min_x, min_y, max_x, max_y);
        for h in handles {
            self.push_filter(h);
            let passed = filter(self);
            if passed {
                self.push_enum(h);
                action(self);
                self.pop_enum();
            }
            self.pop_filter();
        }
    }

    /// `GetTriggerDestructable`（Q2-G5：存活返句柄、已销毁/未知返 0）。
    pub fn get_trigger_destructable(&self, store: &DestructableStore) -> i32 {
        let Some(h) = self.trigger_dest else {
            return 0;
        };
        if store.get(h).is_some() {
            h
        } else {
            0
        }
    }

    /// `GetOrderTargetDestructable`（限事件 `0x80228`/`0x8024d` ＋ 可破坏物存活校验）。
    pub fn get_order_target_destructable(&self, store: &DestructableStore) -> i32 {
        if self.order_event_id != EVENT_ORDER_TARGET_DEST_A
            && self.order_event_id != EVENT_ORDER_TARGET_DEST_B
        {
            return 0;
        }
        let Some(h) = self.order_target_dest else {
            return 0;
        };
        if store.get(h).is_some() {
            h
        } else {
            0
        }
    }

    /// `GetUnitRallyDestructable`（查单位集结槽并校验可破坏物存活）。
    pub fn get_unit_rally_destructable(&self, store: &DestructableStore, unit: i32) -> i32 {
        let Some(&h) = self.unit_rally_dest.get(&unit) else {
            return 0;
        };
        if store.get(h).is_some() {
            h
        } else {
            0
        }
    }

    /// `GetTriggeringTrackable`（Q2-G1..G4）。
    pub fn get_triggering_trackable(&self) -> i32 {
        filter_triggering_trackable(self.trackable_event_id, self.triggering_trackable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn q2_f_doodad_set_anim_and_bswap32() {
        let mut mgr = DoodadManager::new();
        // 'LTlt' = 0x4C546C74
        let idx = mgr.push_doodad(DoodadRecord::from_fourcc(0x4C54_6C74, 10.0, 0.0));
        mgr.push_doodad(DoodadRecord::from_fourcc(0x4C54_6C74, 20.0, 0.0));

        // 圆形严格 d^2 < r^2：r=10.0 刚好不包含 d=10.0。
        assert_eq!(
            mgr.set_doodad_animation(0.0, 0.0, 10.0, 0x4C54_6C74, false, "hide", false),
            0
        );
        // nearestOnly 命中最近 1 个。
        assert_eq!(
            mgr.set_doodad_animation(0.0, 0.0, 30.0, 0x4C54_6C74, true, "hide", false),
            1
        );
        assert_eq!(
            mgr.records[idx].flags_84 & DOODAD_FLAG_HIDDEN,
            DOODAD_FLAG_HIDDEN
        );
        assert_eq!(mgr.records[1].flags_84 & DOODAD_FLAG_HIDDEN, 0);

        mgr.sound_log.clear();
        mgr.set_anim_at(idx, "show", false);
        assert_eq!(mgr.records[idx].flags_84, 0);
        mgr.set_anim_at(idx, "death alternate", false);
        assert_eq!(mgr.records[idx].anim_state_150, 5);
        assert_eq!(
            mgr.sound_log,
            vec![DoodadSoundEvent {
                index: 0,
                enable: false
            }]
        );
        mgr.sound_log.clear();
        mgr.set_anim_at(idx, "stand", true);
        assert_eq!(mgr.records[idx].anim_state_150, 7);
        assert_eq!(
            mgr.sound_log,
            vec![DoodadSoundEvent {
                index: 0,
                enable: true
            }]
        );
    }

    #[test]
    fn q2_g_trackable_event_gate() {
        assert_eq!(filter_triggering_trackable(6, 0x200077), 0);
        assert_eq!(filter_triggering_trackable(7, 0x200077), 0x200077);
        assert_eq!(filter_triggering_trackable(8, 0x200077), 0x200077);
        assert_eq!(filter_triggering_trackable(9, 0x200077), 0);
        assert_eq!(
            filter_triggering_trackable(EVENT_TRACKABLE_HIT, 0x200077),
            0x200077
        );
        assert_eq!(
            filter_triggering_trackable(EVENT_TRACKABLE_TRACK, 0x200077),
            0x200077
        );
    }
}
