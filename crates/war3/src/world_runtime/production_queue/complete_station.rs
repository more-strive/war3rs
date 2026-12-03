//! 生产真完成站与排程/取消全链（E-0256 增补八 PO1 纯消费，2026-12-03 PROD-ATK-GATH-W）。
//!
//! 权威依据：`docs/evidence/e0256.md` 增补八（battle R75 PROD-ORDER-EV，静态 158/158
//! sha256 `d52223e239c44f59…` + 真字节 78 向量/83 断言 sha256 `415b0e458bfb1e5f…`）。
//!
//! 覆盖：
//! - `CAbilityQueue::OnEvent (0x6f4075b0)` 链式减法分派（`0xd01a1` → `−0xd01a2` → `−0x1f`
//!   → `−3`，其中 `0xd01c4` 臂 `0x6f407706` 直调完成站 `0x6f3f0360`）；
//! - 完成站 `0x6f3f0360` 五类落点（`CGameState[+0x3e0]==0` 早退、清四槽 `+0xa4/+0xc8/+0xc4/+0x11c`、
//!   研究族→`RESEARCH_FINISH 0x8024a`、训练族→产出/复活臂或落地 `+0x64|=0x300`→`TRAIN_FINISH 0x80247`、
//!   产出失败不退款只重启计时器 `0x6f415410` + 重排下一格 `0x6f4193c0`）；
//! - 排程站 `0x6f4184a0` START 三臂（研究 `0x80248` / 复活 `0x80251` / 训练 `0x80245`）+ 人口门 3/7；
//! - 取消站 `0x6f3dd7e0` 全额退款（金 `0x6f6ac570`→`0x6f23db10`、木 `0x6f6ad240`→`0x6f23db50`）
//!   + 对应 CANCEL 事件（`0x80249` / `0x80246`）；
//! - 槽写入站 `0x6f3da830` 与 `+0xc0` 内嵌 7×12B 计时器容器、`vt+0x32c` 与队列谓词小体真值表；
//! - 未决边界保留：`U-PO1`（`0x6f65d6e0` 广播下游消费）、`U-PO2`（`+0xc0` 容器余域与 `+0x94/+0x98`
//!   双计时器分工）、`U-PO3`（取消站比例退款是否存在）。

use crate::world_runtime::economy::{Economy, LedgerNote};
use crate::world_runtime::production::{prod_events, prod_vtable_bounds, CostPair, QUEUE_CAPACITY};

/// PO1 增补八地址锚（E-0256 §8.1..§8.6）。
pub mod po1_va {
    pub const FN_QUEUE_ON_EVENT: u32 = 0x6f40_75b0;
    pub const FN_COMPLETE_STATION: u32 = 0x6f3f_0360;
    pub const FN_SCHEDULE_STATION: u32 = 0x6f41_84a0;
    pub const FN_SLOT_WRITE: u32 = 0x6f3d_a830;
    pub const FN_TIMER_RESTART: u32 = 0x6f41_5410;
    pub const FN_SCHEDULE_NEXT: u32 = 0x6f41_93c0;
    pub const FN_STOP_CURRENT: u32 = 0x6f40_0650;
    pub const FN_UI_FINISH_REFRESH: u32 = 0x6f3e_4860;
    pub const FN_IS_RESEARCH_FAMILY: u32 = 0x6f6a_ce60;
    pub const FN_IS_TRAIN_FAMILY: u32 = 0x6f66_ec30;
    pub const FN_SPAWN_PREPARE: u32 = 0x6f65_0cb0;
    pub const FN_SPAWN_LAND: u32 = 0x6f65_a140;
    pub const FN_GOLD_COST: u32 = 0x6f6a_c570;
    pub const FN_LUMBER_COST: u32 = 0x6f6a_d240;
    pub const FN_GOLD_CREDIT: u32 = 0x6f23_db10;
    pub const FN_LUMBER_CREDIT: u32 = 0x6f23_db50;
    pub const FN_PRED_BASE_BUILD_VT324: u32 = 0x6f3f_f890;
    pub const FN_PRED_CONST_TRUE: u32 = 0x6f3f_f8b0;
    pub const FN_PRED_SLOT0_NONEMPTY: u32 = 0x6f3f_f8c0;
    pub const FN_PRED_TIMER_PRESENT: u32 = 0x6f3f_f8d0;
    pub const FN_PRED_FLAG_BIT26: u32 = 0x6f3f_f8e0;
}

/// `CAbilityQueue::OnEvent (0x6f4075b0)` 事件码常量。
pub mod queue_event_codes {
    pub const EV_0X80261: u32 = 0x80261;
    pub const EV_0XD0009: u32 = 0xd0009;
    pub const EV_0XD000A: u32 = 0xd000a;
    pub const EV_0XD01A0: u32 = 0xd01a0;
    pub const EV_0XD01A1: u32 = 0xd01a1;
    pub const EV_0XD01A2: u32 = 0xd01a2;
    pub const EV_TIMER_RELEASE_0XD01C1: u32 = 0xd01c1;
    pub const EV_COMPLETE_0XD01C4: u32 = 0xd01c4;
}

/// 产出单位落地后置位掩码（`or dword [unit+0x64], 0x300`，人口/建筑位）。
pub const UNIT_FLAGS_64_LANDED_MASK: u32 = 0x300;

/// 计时器启动门阈值（`0x6fb59468` = `2.00000002e-07f`，非 `0.01f`）。
pub const TIMER_RESTART_EPS: f32 = f32::from_bits(prod_vtable_bounds::TIMER_RESTART_EPS_BITS);

/// 增补八显式保留未决边界（U-PO1..U-PO3）。
pub const PO1_UNRESOLVED: [&str; 3] = [
    "U-PO1: 0x80240..0x8024a 世界侧广播消费者（0x6f65d6e0 之后）",
    "U-PO2: +0xc0 7x12B 计时器容器余域语义与 +0x94/+0x98 双计时器分工",
    "U-PO3: 取消站比例退款是否存在（本窗按全额契约落地）",
];

// ===== 谓词小体（S1 真字节向量逐项对拍） =====

/// `CAbilityBaseBuild::vt+0x324 (0x6f3ff890)` → 恒 0。
pub fn pred_base_build_vt324_6f3ff890() -> u32 {
    0
}

/// 恒真谓词 `0x6f3ff8b0` → 恒 1。
pub fn pred_const_true_6f3ff8b0() -> u32 {
    1
}

/// 队首槽非空谓词 `0x6f3ff8c0`（`[+0xa4] != 0`）。
pub fn pred_slot0_nonempty_6f3ff8c0(slot0_item_id: u32) -> u32 {
    u32::from(slot0_item_id != 0)
}

/// 计时器存在谓词 `0x6f3ff8d0`（`[+0x94] != 0`）。
pub fn pred_timer_present_6f3ff8d0(timer_head_94: u32) -> u32 {
    u32::from(timer_head_94 != 0)
}

/// 标志位谓词 `0x6f3ff8e0`（`([+0x20] >> 26) & 1`）。
pub fn pred_flag_bit26_6f3ff8e0(flags_20: u32) -> u32 {
    (flags_20 >> 26) & 1
}

/// 计时器启动门 `0x6f415410`：`abs(rem_s) > 2.00000002e-07f` 才允许重启计时器。
pub fn timer_restart_gate_6f415410(remaining_s: f32) -> bool {
    let abs_bits = remaining_s.to_bits() & 0x7fff_ffff;
    f32::from_bits(abs_bits) > TIMER_RESTART_EPS
}

// ===== +0xc0 7×12B 计时器容器与槽写入站 0x6f3da830（S2 真字节向量） =====

/// `+0xc0` 容器单槽（12B：`+0xc4+i*12`/`+0xc8+i*12` 句柄对，`-1`=空；`+0xcc+i*12` 余域归 U-PO2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueueTimerSlot {
    pub handle_lo: i32,
    pub handle_hi: i32,
    pub extra_cc: u32,
}

impl Default for QueueTimerSlot {
    fn default() -> Self {
        Self {
            handle_lo: -1,
            handle_hi: -1,
            extra_cc: 0,
        }
    }
}

impl QueueTimerSlot {
    /// `[+0xc4] & [+0xc8] != -1` 时句柄有效（0x6f3f0360 / 0x6f3dd7e0 解句柄门）。
    pub fn is_valid(&self) -> bool {
        (self.handle_lo & self.handle_hi) != -1
    }
}

/// `CAbilityQueue` 低级槽存储面（ctor `0x6f3cc1f0` → `0x6f3ca7e0`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueSlotStorage {
    /// `[+0xa0]` 主队列容量（默认 7）。
    pub capacity: usize,
    /// `[+0xa4 + i*4]` 主队列 7 槽 itemId（0=空）。
    pub slots_a4: [u32; QUEUE_CAPACITY],
    /// `[+0x11c + i*4]` 第二队列 7 槽（0=空）。
    pub second_slots_11c: [u32; QUEUE_CAPACITY],
    /// `[+0xc0]` 内嵌 7×12B 计时器容器。
    pub timers_c0: [QueueTimerSlot; QUEUE_CAPACITY],
    /// `[+0x9c]` 槽位旗位图。
    pub flags_9c: u32,
    /// `[+0x94]` 队首计时器节点（U-PO2）。
    pub timer_head_94: u32,
    /// `[+0x98]` 备份计时器节点（U-PO2）。
    pub timer_backup_98: u32,
    /// `[+0x20]` 能力标志字。
    pub ability_flags_20: u32,
    /// `0x6f206680` 槽计时器容器重置调用计数（S2 观测锚）。
    pub timer_reset_calls: u32,
}

impl Default for QueueSlotStorage {
    fn default() -> Self {
        Self {
            capacity: QUEUE_CAPACITY,
            slots_a4: [0; QUEUE_CAPACITY],
            second_slots_11c: [0; QUEUE_CAPACITY],
            timers_c0: [QueueTimerSlot::default(); QUEUE_CAPACITY],
            flags_9c: 0,
            timer_head_94: 0,
            timer_backup_98: 0,
            ability_flags_20: 0,
            timer_reset_calls: 0,
        }
    }
}

impl QueueSlotStorage {
    /// 槽写入站 `0x6f3da830(item_id, param2, param3, slot, param5)`（S2 真字节实证）：
    /// - 写 `[+0xa4 + slot*4] = item_id`；
    /// - 若 `param2 == 0`：当 `param5 != 0` 时置 `[+0x9c] |= 1 << (slot & 0x1f)`；
    /// - 若 `param2 != 0`：不改 `[+0x9c]`，重置槽计时器容器（`0x6f206680` 计次 +1），
    ///   并写第二队列 `[+0x11c + slot*4] = param3`。
    pub fn write_slot_6f3da830(
        &mut self,
        item_id: u32,
        param2: u32,
        param3: u32,
        slot: usize,
        param5: u32,
    ) -> bool {
        if slot >= self.capacity || slot >= QUEUE_CAPACITY {
            return false;
        }
        self.slots_a4[slot] = item_id;
        if param2 == 0 {
            if param5 != 0 {
                self.flags_9c |= 1u32 << (slot & 0x1f);
            }
        } else {
            self.timers_c0[slot] = QueueTimerSlot::default();
            self.timer_reset_calls += 1;
            self.second_slots_11c[slot] = param3;
        }
        true
    }

    /// 完成站清四槽（`[+0xa4]=0`、`[+0xc8]=-1`、`[+0xc4]=-1`、`[+0x11c]=0`）。
    pub fn clear_head_four_slots(&mut self) {
        self.slots_a4[0] = 0;
        self.timers_c0[0].handle_hi = -1;
        self.timers_c0[0].handle_lo = -1;
        self.second_slots_11c[0] = 0;
    }
}

// ===== OnEvent 链式减法分派（§8.1） =====

/// `CAbilityQueue::OnEvent (0x6f4075b0)` 链式减法分派落点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueEventRoute {
    /// `0xd01c4` 臂（`0x6f407706`）→ 直调完成站 `0x6f3f0360`。
    CompleteStation0xd01c4,
    /// `0xd01c1` 臂（`0x6f40770d`）→ `vt+0x360`（计时器释放+重排）。
    TimerReleaseVt360,
    /// `0xd01a2` 臂（`0x6f407717`）。
    Arm0xd01a2,
    /// `0x80261` → `vt+0x35c`。
    Arm0x80261Vt35c,
    /// `0xd0009` / `0xd000a` → `vt+0x364`。
    Arm0xd0009Or0aVt364,
    /// `0xd01a0` → `vt+0x350`。
    Arm0xd01a0Vt350,
    /// `0xd01a1` → `vt+0x358`。
    Arm0xd01a1Vt358,
    /// 默认臂：`vt+0x33c (0x6f404b90)` 为真走入队 `0x6f3eeec0`，否则 `0x6f4063c0`。
    DefaultEnqueueOrFallback,
}

/// `CAbilityQueue::OnEvent (0x6f4075b0)` 三段链式减法分派（`cmp edi, 0xd01a1` 切分高低段；
/// 恒返 `(route, 1)`）。
pub fn queue_on_event_6f4075b0(event_code: u32) -> (QueueEventRoute, u32) {
    use queue_event_codes as ec;
    let route = if event_code > ec::EV_0XD01A1 {
        let d1 = event_code.wrapping_sub(ec::EV_0XD01A2);
        if d1 == 0 {
            QueueEventRoute::Arm0xd01a2
        } else {
            let d2 = d1.wrapping_sub(0x1f);
            if d2 == 0 {
                QueueEventRoute::TimerReleaseVt360
            } else if d2.wrapping_sub(3) == 0 {
                QueueEventRoute::CompleteStation0xd01c4
            } else {
                QueueEventRoute::DefaultEnqueueOrFallback
            }
        }
    } else if event_code == ec::EV_0XD01A1 {
        QueueEventRoute::Arm0xd01a1Vt358
    } else if event_code == ec::EV_0XD01A0 {
        QueueEventRoute::Arm0xd01a0Vt350
    } else if event_code == ec::EV_0XD0009 || event_code == ec::EV_0XD000A {
        QueueEventRoute::Arm0xd0009Or0aVt364
    } else if event_code == ec::EV_0X80261 {
        QueueEventRoute::Arm0x80261Vt35c
    } else {
        QueueEventRoute::DefaultEnqueueOrFallback
    };
    (route, 1)
}

// ===== 完成站状态机 0x6f3f0360（PO1 五类落点定谳） =====

/// 完成站/排程站/取消站族判别（`0x6f6ace60` 研究/升级 vs `0x6f66ec30` 单位训练）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueItemFamily {
    /// `0x6f6ace60(id) != 0` 研究族（升级走 BuildQueue 侧，不走 `CAbilityQueue`）。
    Research,
    /// `0x6f66ec30(id) != 0` 单位训练/复活族。
    Train,
    /// 两族皆 0。
    Other,
}

/// 完成站单次事件发射记录（世界侧广播消费者归 U-PO1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmittedProdEvent {
    pub key: u32,
    pub emitter_va: u32,
    pub item_id: u32,
    pub unit_handle: Option<u32>,
}

/// 完成站 `0x6f3f0360` 输入面。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompleteStationInputs {
    /// `CGameState[0x6fbe4238][+0x3e0] != 0`（全局对局门；false=不对局直接早退）。
    pub game_state_active_3e0: bool,
    /// 族判别（`0x6f6ace60` / `0x6f66ec30`）。
    pub family: QueueItemFamily,
    /// `owner->vt+0xec` 复活目标（`Some(hero)`=复活臂 `vt+0x180`，`None`=普通产出落地 `0x6f65a140`）。
    pub revive_target: Option<u32>,
    /// `0x6f650cb0` 产出准备体返回值（`Some(unit_ptr)`=成功，`None`=产出失败）。
    pub spawn_result: Option<u32>,
    /// 产出单位初始 `+0x64` 标志字（落地臂将执行 `|= 0x300`）。
    pub spawned_unit_flags_64: u32,
    /// 尾段 `vt+0x324` 队首非空读数（`false` 时调 `0x6f3e9500` 清槽）。
    pub queue_nonempty_after: bool,
    /// 失败重排时的余时（供 `0x6f415410` 计时器重启门判定）。
    pub retry_remaining_s: f32,
}

/// 完成站 `0x6f3f0360` 五类落点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompleteStationOutcome {
    /// 落点 1：`CGameState[+0x3e0]==0` 全局门早退，仅做 `0x6f3e4860` UI 收尾。
    EarlyExitInactiveGame,
    /// 落点 2：研究族生效并派发 `EVENT_UNIT_RESEARCH_FINISH (0x8024a)`。
    ResearchFinished { item_id: u32 },
    /// 落点 3：训练族普通产出落地（`+0x64 |= 0x300`）并派发 `EVENT_UNIT_TRAIN_FINISH (0x80247)`。
    TrainLanded {
        item_id: u32,
        unit_handle: u32,
        unit_flags_64: u32,
    },
    /// 落点 4：训练族复活臂（`esi != 0` → `vt+0x180` 10 参复活）。
    HeroRevived {
        item_id: u32,
        hero_handle: u32,
        spawn_handle: u32,
    },
    /// 落点 5：产出失败（`0x6f650cb0 == 0`）——**不退款**，仅重启计时器 `0x6f415410` + 重排下一格 `0x6f4193c0`。
    SpawnFailedRescheduled { item_id: u32, timer_restarted: bool },
    /// 非研究/非训练族仅清四槽并收尾。
    OtherCleared { item_id: u32 },
}

/// 完成站 `0x6f3f0360` 执行报告。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompleteStationReport {
    pub outcome: CompleteStationOutcome,
    pub cleared_four_slots: bool,
    pub stopped_current: bool,
    pub emitted_event: Option<EmittedProdEvent>,
    pub rescheduled_next_0x6f4193c0: bool,
    pub refunded: bool,
    pub cleared_empty_slot_0x6f3e9500: bool,
    pub ui_refreshed_0x6f3e4860: bool,
}

/// 完成站 `0x6f3f0360`（PO1 五类落点全式）。
pub fn complete_station_6f3f0360(
    storage: &mut QueueSlotStorage,
    inputs: &CompleteStationInputs,
) -> CompleteStationReport {
    let head_item = storage.slots_a4[0];
    let head_second = storage.second_slots_11c[0];
    let head_timer = storage.timers_c0[0];

    // 1. 全局门：CGameState[+0x3e0] == 0 → 仅 0x6f3e4860 UI 收尾，不清槽不产出。
    if !inputs.game_state_active_3e0 {
        return CompleteStationReport {
            outcome: CompleteStationOutcome::EarlyExitInactiveGame,
            cleared_four_slots: false,
            stopped_current: true,
            emitted_event: None,
            rescheduled_next_0x6f4193c0: false,
            refunded: false,
            cleared_empty_slot_0x6f3e9500: false,
            ui_refreshed_0x6f3e4860: true,
        };
    }

    // 2. 清四槽（[+0xa4]=0、[+0xc8]=-1、[+0xc4]=-1、[+0x11c]=0）。
    storage.clear_head_four_slots();

    let mut emitted_event = None;
    let mut rescheduled_next = false;

    let outcome = match inputs.family {
        QueueItemFamily::Research => {
            emitted_event = Some(EmittedProdEvent {
                key: 0x8024a,
                emitter_va: 0x6f65_ef60,
                item_id: head_item,
                unit_handle: None,
            });
            CompleteStationOutcome::ResearchFinished { item_id: head_item }
        }
        QueueItemFamily::Train => match inputs.spawn_result {
            Some(spawn_handle) => {
                if let Some(hero_handle) = inputs.revive_target {
                    CompleteStationOutcome::HeroRevived {
                        item_id: head_item,
                        hero_handle,
                        spawn_handle,
                    }
                } else {
                    let unit_flags_64 = inputs.spawned_unit_flags_64 | UNIT_FLAGS_64_LANDED_MASK;
                    emitted_event = Some(EmittedProdEvent {
                        key: 0x80247,
                        emitter_va: 0x6f65_fed0,
                        item_id: head_item,
                        unit_handle: Some(spawn_handle),
                    });
                    CompleteStationOutcome::TrainLanded {
                        item_id: head_item,
                        unit_handle: spawn_handle,
                        unit_flags_64,
                    }
                }
            }
            None => {
                // 失败路径：保留队列条目以便重排重试，不退款！
                storage.slots_a4[0] = head_item;
                storage.second_slots_11c[0] = head_second;
                storage.timers_c0[0] = head_timer;
                let timer_restarted = timer_restart_gate_6f415410(inputs.retry_remaining_s);
                rescheduled_next = true;
                CompleteStationOutcome::SpawnFailedRescheduled {
                    item_id: head_item,
                    timer_restarted,
                }
            }
        },
        QueueItemFamily::Other => CompleteStationOutcome::OtherCleared { item_id: head_item },
    };

    // 尾段：vt+0x324 队空 → 0x6f3e9500 清槽 → 0x6f3e4860 UI 收尾。
    let cleared_empty_slot = !inputs.queue_nonempty_after;
    CompleteStationReport {
        outcome,
        cleared_four_slots: true,
        stopped_current: true,
        emitted_event,
        rescheduled_next_0x6f4193c0: rescheduled_next,
        refunded: false,
        cleared_empty_slot_0x6f3e9500: cleared_empty_slot,
        ui_refreshed_0x6f3e4860: true,
    }
}

// ===== 排程站 0x6f4184a0（START 三臂 + 人口门 3/7） =====

/// 排程站 `0x6f4184a0` START 事件三臂分流。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleStartEvent {
    /// 研究族 → `EVENT_UNIT_RESEARCH_START (0x80248, 0x6f65f080)`。
    ResearchStart,
    /// 训练族且 `revive_target != None` → `EVENT_UNIT_HERO_REVIVE_START (0x80251, 0x6f65cf30)`。
    HeroReviveStart,
    /// 训练族普通单位 → `EVENT_UNIT_TRAIN_START (0x80245, 0x6f65fff0)`。
    TrainStart,
}

impl ScheduleStartEvent {
    pub fn key_and_emitter(self) -> (u32, u32) {
        match self {
            ScheduleStartEvent::ResearchStart => (0x80248, 0x6f65_f080),
            ScheduleStartEvent::HeroReviveStart => (
                prod_events::EVENT_UNIT_HERO_REVIVE_START_KEY,
                prod_events::FN_EMIT_HERO_REVIVE_START,
            ),
            ScheduleStartEvent::TrainStart => (0x80245, 0x6f65_fff0),
        }
    }
}

/// 排程站 `0x6f4184a0` 报告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScheduleStationReport {
    /// 人口门输出：`3`（`unit_food + player_food <= food_ceiling`）或 `7`（`>`）。
    pub food_gate_code: u32,
    /// START 三臂发射事件。
    pub start_event: ScheduleStartEvent,
    /// 发射事件键与发射站 VA。
    pub event_key: u32,
    pub emitter_va: u32,
    /// `0x6f415410` 计时器是否启动（`|duration_s| > TIMER_RESTART_EPS`）。
    pub timer_started: bool,
}

/// 排程站 `0x6f4184a0`（START 三臂 + 人口门 3/7 + 双计时器占位写 `[+0x94]/[+0x98]`）。
pub fn schedule_station_6f4184a0(
    storage: &mut QueueSlotStorage,
    family: QueueItemFamily,
    is_revive: bool,
    unit_food_used: i32,
    player_food_used: i32,
    food_ceiling: i32,
    duration_s: f32,
    timer_head_node: u32,
    timer_backup_node: u32,
) -> ScheduleStationReport {
    storage.timer_head_94 = timer_head_node;
    storage.timer_backup_98 = timer_backup_node;
    let food_gate_code = if unit_food_used + player_food_used <= food_ceiling {
        3
    } else {
        7
    };
    let start_event = match family {
        QueueItemFamily::Research => ScheduleStartEvent::ResearchStart,
        QueueItemFamily::Train if is_revive => ScheduleStartEvent::HeroReviveStart,
        QueueItemFamily::Train | QueueItemFamily::Other => ScheduleStartEvent::TrainStart,
    };
    let (event_key, emitter_va) = start_event.key_and_emitter();
    let timer_started = timer_restart_gate_6f415410(duration_s);
    ScheduleStationReport {
        food_gate_code,
        start_event,
        event_key,
        emitter_va,
        timer_started,
    }
}

// ===== 取消站全额退款 0x6f3dd7e0（PO1 退款契约；保留 U-PO3 边界） =====

/// 取消站 `0x6f3dd7e0` 全额退款报告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CancelFullRefundReport {
    pub slot: usize,
    pub item_id: u32,
    pub refunded_gold: i32,
    pub refunded_lumber: i32,
    pub emitted_event: Option<EmittedProdEvent>,
    /// 非队首训练取消走 `0x6f65cd10` 支。
    pub non_head_train_cancel_0x6f65cd10: bool,
}

/// 取消站 `0x6f3dd7e0`（PO1 全额退款契约）：
/// - 容量门 `slot >= storage.capacity` → `None`；
/// - 金额取 `0x6f6ac570`（金）/ `0x6f6ad240`（木）该级全价，经 `0x6f23db10` / `0x6f23db50` 正数入账；
/// - 研究族：`emit_cancel_event` 发射 `RESEARCH_CANCEL (0x80249, 0x6f65ee40)`；
/// - 训练族：`emit_cancel_event && slot == 0` 发射 `TRAIN_CANCEL (0x80246, 0x6f65fdb0)`，
///   非队首走 `0x6f65cd10`。
pub fn cancel_full_refund_6f3dd7e0(
    storage: &mut QueueSlotStorage,
    slot: usize,
    family: QueueItemFamily,
    emit_cancel_event: bool,
    full_cost: CostPair,
    owner: i32,
    eco: &mut Economy,
    eco_notes: &mut Vec<LedgerNote>,
) -> Option<CancelFullRefundReport> {
    if slot >= storage.capacity || slot >= QUEUE_CAPACITY {
        return None;
    }
    let item_id = storage.slots_a4[slot];
    if item_id == 0 {
        return None;
    }

    let mut emitted_event = None;
    let mut non_head_train_cancel = false;
    match family {
        QueueItemFamily::Research => {
            if emit_cancel_event {
                emitted_event = Some(EmittedProdEvent {
                    key: 0x80249,
                    emitter_va: 0x6f65_ee40,
                    item_id,
                    unit_handle: None,
                });
            }
        }
        QueueItemFamily::Train => {
            if emit_cancel_event && slot == 0 {
                emitted_event = Some(EmittedProdEvent {
                    key: 0x80246,
                    emitter_va: 0x6f65_fdb0,
                    item_id,
                    unit_handle: None,
                });
            } else if slot != 0 {
                non_head_train_cancel = true;
            }
        }
        QueueItemFamily::Other => {}
    }

    // 全额正数入账（0x6f23db10 / 0x6f23db50）。
    if full_cost.gold != 0 {
        eco.gold_display(owner, full_cost.gold, false, false, false, eco_notes);
    }
    if full_cost.lumber != 0 {
        eco.lumber_display(owner, full_cost.lumber, false, false, false, eco_notes);
    }

    storage.slots_a4[slot] = 0;
    storage.second_slots_11c[slot] = 0;
    storage.timers_c0[slot] = QueueTimerSlot::default();

    Some(CancelFullRefundReport {
        slot,
        item_id,
        refunded_gold: full_cost.gold,
        refunded_lumber: full_cost.lumber,
        emitted_event,
        non_head_train_cancel_0x6f65cd10: non_head_train_cancel,
    })
}
