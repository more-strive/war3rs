//! E-0327 契约 P2：触发器开关/计数/复位/WaitOnSleeps/条件与动作卸载、
//! `CDefeatCondition`（`'+dfc'`）与全部 `GetEvent*`/`GetTrigger*` 精确事件码门控核。

use std::collections::{BTreeMap, BTreeSet};

/// `CDefeatCondition` 4CC 魔数（`'+dfc'`，`0x6f214bc0`）。
pub const FOURCC_DEFEAT_COND: u32 = 0x2b64_6663;
/// `CreateDefeatCondition` 句柄基（独立分域）。
pub const DEFEAT_COND_HANDLE_BASE: i32 = 0x2F60_0000;

/// 触发器事件基准键（`slot6 + 0x80200`）。
pub const EVT_BASE: u32 = 0x0008_0200;
pub const EVT_GAME_VICTORY: u32 = 0x0008_0200;
pub const EVT_GAME_STATE_LIMIT: u32 = 0x0008_0203;
pub const EVT_REGION_ENTER: u32 = 0x0008_0205;
pub const EVT_REGION_LEAVE: u32 = 0x0008_0206;
pub const EVT_PLAYER_STATE_LIMIT: u32 = 0x0008_020b;
/// 外部注册事件码 `EVENT_PLAYER_CHAT`（`0x10`，直接查 `GetEventPlayerChatString*` 被拒！）。
pub const EVT_PLAYER_CHAT_EXT: u32 = 0x0008_0210;
/// `CPlayerChatEvent::slot3 @ 0x6f25edc0` 过滤匹配后转发的内部聊天事件码（`0x60`）。
pub const EVT_PLAYER_CHAT_INTERNAL: u32 = 0x0008_0260;
pub const EVT_UNIT_DETECTED: u32 = 0x0008_0237;
pub const EVT_UNIT_STATE_LIMIT: u32 = 0x0008_023b;
pub const EVT_UNIT_TARGET_IN_RANGE_0: u32 = 0x0008_023c;
pub const EVT_UNIT_TARGET_IN_RANGE_1: u32 = 0x0008_023d;
pub const EVT_TOURNAMENT_FINISH_NOW: u32 = 0x0008_0302;

/// 触发器扩展字段（与 `TriggerHost` 的 `TrigObj::Trigger` 同步）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TriggerExtRecord {
    /// `[trig+0x64]` 是否启用（`None` 时以 `TrigObj::Trigger.gate_kind_064 != 0` 推断，新建默认 `true`）。
    pub enabled: Option<bool>,
    /// `[trig+0x64]` 禁用前的非零 `gate_kind`，供 `EnableTrigger` 恢复。
    pub saved_gate_kind: u8,
    /// `[trig+0x78]` `TriggerWaitOnSleeps` 布尔标志。
    pub wait_on_sleeps: bool,
}

/// 失败条件对象（`CDefeatCondition`，4CC `'+dfc'`）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DefeatConditionRecord {
    pub handle: i32,
    /// `[dfc+0x28]` 描述文本。
    pub description: String,
    pub description_id: i32,
    pub destroyed: bool,
}

/// JASS 线程事件上下文扩展槽（补齐槽 1/2/4/5/6/8 与 `evtReg`/`evtData` 字段，对拍 B2–B10）。
#[derive(Debug, Clone, PartialEq)]
pub struct EventContextExt {
    /// 槽 1：`GetTriggerWidget` (`0x6f1e5e30`)。
    pub slot1_trigger_widget: i32,
    /// 槽 2：`GetTriggeringTrigger` (`0x6f1e5ed0`)。
    pub slot2_triggering_trigger: i32,
    /// 槽 4：`evtReg` 在场标记（`0x6f1e5db0`）。
    pub event_reg_present: bool,
    /// 槽 5：`evtData` 在场标记（`0x6f1e5d70`）。
    pub event_data_present: bool,
    /// 槽 6：当前事件 ID 相对 `0x80200` 偏移（`GetTriggerEventId`，完整码 = `0x80200 + slot6`）。
    pub slot6_event_id: Option<u32>,
    /// 槽 8：`GetFilterPlayer` (`0x6f1e24b0`，勘正 E-0245 #2，与槽 11 `GetEnumPlayer` 独立)。
    pub slot8_filter_player: i32,
    /// `[evtData+0x30]` `GetEventDamage`（无事件码门控）。
    pub event_damage: f32,
    /// `[evtData+0x34]` `GetEventDamageSource`（无事件码门控；`-1` 或 `0` 返 `0`）。
    pub event_damage_source: i32,
    /// `[evtData+0x2c]` `GetEventDetectingPlayer`（原版 1.27 恒返 0 bug，字段仅作记录对比）。
    pub event_detecting_player_raw: i32,
    /// `[evtReg+0x40]` `GetEventGameState`（门 `0x80203`，有效 `< 3`）。
    pub event_game_state: i32,
    /// `[evtReg+0x44]` `GetEventPlayerState`（门 `0x8020b`，有效 `< 26`）。
    pub event_player_state: i32,
    /// `[evtData+0x2c]` `GetEventUnitState`（门 `0x8023b`，有效 `< 4`）。
    pub event_unit_state: i32,
    /// `[evtData+0x2c]` `GetEventTargetUnit`（门 `0x8023c / 0x8023d`）。
    pub event_target_unit: i32,
    /// `[evtReg+0x34]` `GetTriggeringRegion`（门 `0x80205 / 0x80206`）。
    pub triggering_region: i32,
    /// `[evtData+0x2c]` `GetEventPlayerChatString`（门 `0x80260`）。
    pub chat_string: String,
    pub chat_string_id: i32,
    /// `[evtReg+0x50]` `GetEventPlayerChatStringMatched`（门 `0x80260`）。
    pub chat_string_matched: String,
    pub chat_string_matched_id: i32,
    /// `[evtData+0x24]` `GetTournamentFinishNowPlayer` 玩家槽（门 `0x80302`）。
    pub tournament_finish_now_player_slot: Option<i32>,
}

impl Default for EventContextExt {
    fn default() -> Self {
        Self {
            slot1_trigger_widget: 0,
            slot2_triggering_trigger: 0,
            event_reg_present: false,
            event_data_present: false,
            slot6_event_id: None,
            slot8_filter_player: 0,
            event_damage: 0.0,
            event_damage_source: 0,
            event_detecting_player_raw: 0,
            event_game_state: 0,
            event_player_state: 0,
            event_unit_state: 0,
            event_target_unit: 0,
            triggering_region: 0,
            chat_string: String::new(),
            chat_string_id: 0,
            chat_string_matched: String::new(),
            chat_string_matched_id: 0,
            tournament_finish_now_player_slot: None,
        }
    }
}

impl EventContextExt {
    /// 结合外部 `TickExecCore.ctx_event_key` 得出当前有效 `slot6`（相对 `0x80200`）。
    pub fn effective_slot6(&self, fallback_key: Option<u32>) -> Option<u32> {
        self.slot6_event_id
            .or_else(|| fallback_key.map(|k| k.wrapping_sub(EVT_BASE)))
    }

    /// 完整事件码（`0x80200 + slot6`）。
    pub fn effective_event_code(&self, fallback_key: Option<u32>) -> Option<u32> {
        self.effective_slot6(fallback_key)
            .map(|s| s.wrapping_add(EVT_BASE))
    }

    /// `GetEventDamage`（`0x6f1e21d0`）：**无事件码门控**，仅检 `event_data_present`。
    pub fn get_event_damage(&self) -> f32 {
        if self.event_data_present {
            self.event_damage
        } else {
            0.0
        }
    }

    /// `GetEventDamageSource`（`0x6f1e21f0`）：**无事件码门控**；`CAgentPtr == -1` 或 `0` 返 `0`。
    pub fn get_event_damage_source(&self) -> i32 {
        if !self.event_data_present
            || self.event_damage_source == -1
            || self.event_damage_source == 0
        {
            0
        } else {
            self.event_damage_source
        }
    }

    /// `GetEventDetectingPlayer`（`0x6f1e2260`）：门 `0x80237`，**原版 1.27 双支恒返 `0` bug**（B4.1）。
    pub fn get_event_detecting_player(&self, _fallback_key: Option<u32>) -> i32 {
        0
    }

    /// `GetEventGameState`（`0x6f1e22b0`）：门 `== 0x80203`，且 `(val as u32) < 3`。
    pub fn get_event_game_state(&self, fallback_key: Option<u32>) -> i32 {
        if self.effective_event_code(fallback_key) == Some(EVT_GAME_STATE_LIMIT)
            && self.event_reg_present
            && (self.event_game_state as u32) < 3
        {
            self.event_game_state
        } else {
            0
        }
    }

    /// `GetEventPlayerState`（`0x6f1e2350`）：门 `== 0x8020b`，且 `(val as u32) < 26`。
    pub fn get_event_player_state(&self, fallback_key: Option<u32>) -> i32 {
        if self.effective_event_code(fallback_key) == Some(EVT_PLAYER_STATE_LIMIT)
            && self.event_reg_present
            && (self.event_player_state as u32) < 26
        {
            self.event_player_state
        } else {
            0
        }
    }

    /// `GetEventUnitState`（`0x6f1e23d0`）：门 `== 0x8023b`，且 `(val as u32) < 4`。
    pub fn get_event_unit_state(&self, fallback_key: Option<u32>) -> i32 {
        if self.effective_event_code(fallback_key) == Some(EVT_UNIT_STATE_LIMIT)
            && self.event_data_present
            && (self.event_unit_state as u32) < 4
        {
            self.event_unit_state
        } else {
            0
        }
    }

    /// `GetEventTargetUnit`（`0x6f1e2380`）：门 `== 0x8023c || 0x8023d`（slot6 ∈ {60, 61}）。
    pub fn get_event_target_unit(&self, fallback_key: Option<u32>) -> i32 {
        let code = self.effective_event_code(fallback_key);
        if matches!(
            code,
            Some(EVT_UNIT_TARGET_IN_RANGE_0) | Some(EVT_UNIT_TARGET_IN_RANGE_1)
        ) && self.event_data_present
            && self.event_target_unit != -1
        {
            self.event_target_unit
        } else {
            0
        }
    }

    /// `GetTriggeringRegion`（`0x6f1e5e50`）：门 `== 0x80205 || 0x80206`（slot6 ∈ {5, 6}）。
    pub fn get_triggering_region(&self, fallback_key: Option<u32>) -> i32 {
        let code = self.effective_event_code(fallback_key);
        if matches!(code, Some(EVT_REGION_ENTER) | Some(EVT_REGION_LEAVE)) && self.event_reg_present
        {
            self.triggering_region
        } else {
            0
        }
    }

    /// `GetWinningPlayer`（`0x6f1e67e0`）：门 `== 0x80200`（slot6 == 0）取槽 3。
    pub fn get_winning_player(&self, fallback_key: Option<u32>, slot3: Option<i32>) -> i32 {
        if self.effective_event_code(fallback_key) == Some(EVT_GAME_VICTORY) {
            slot3.unwrap_or(0)
        } else {
            0
        }
    }

    /// `GetTournamentFinishNowPlayer`（`0x6f1e5a80`）：门 `== 0x80302` 且 `evtReg && evtData` 在场，
    /// 读 `[evtData+0x24]` 玩家槽（`0..16`）。
    pub fn get_tournament_finish_now_player_slot(&self, fallback_key: Option<u32>) -> Option<i32> {
        if self.effective_event_code(fallback_key) == Some(EVT_TOURNAMENT_FINISH_NOW)
            && self.event_reg_present
            && self.event_data_present
        {
            self.tournament_finish_now_player_slot
                .filter(|s| (0..16).contains(s))
        } else {
            None
        }
    }

    /// `GetEventPlayerChatString` 门控（严格 `== 0x80260`，拒绝 `0x80210`！）。
    pub fn chat_string_allowed(&self, fallback_key: Option<u32>) -> bool {
        self.effective_event_code(fallback_key) == Some(EVT_PLAYER_CHAT_INTERNAL)
            && self.event_data_present
    }

    /// `GetEventPlayerChatStringMatched` 门控（严格 `== 0x80260`，拒绝 `0x80210`！）。
    pub fn chat_matched_allowed(&self, fallback_key: Option<u32>) -> bool {
        self.effective_event_code(fallback_key) == Some(EVT_PLAYER_CHAT_INTERNAL)
            && self.event_reg_present
    }

    /// 模拟 `CPlayerChatEvent::slot3 @ 0x6f25edc0`：接收外部 `0x80210` 聊天文本并按匹配规则转发 `0x80260`。
    pub fn forward_player_chat_0x80260(
        &mut self,
        chat_text: &str,
        chat_id: i32,
        matched_pattern: &str,
        matched_id: i32,
        exact_match: bool,
    ) -> bool {
        let matched = if exact_match {
            chat_text == matched_pattern
        } else {
            chat_text.contains(matched_pattern)
        };
        if !matched {
            return false;
        }
        self.slot6_event_id = Some(EVT_PLAYER_CHAT_INTERNAL - EVT_BASE);
        self.event_reg_present = true;
        self.event_data_present = true;
        self.chat_string = chat_text.to_string();
        self.chat_string_id = chat_id;
        self.chat_string_matched = matched_pattern.to_string();
        self.chat_string_matched_id = matched_id;
        true
    }
}

/// P2 触发器/条件/事件扩展仓库。
#[derive(Debug, Clone, Default)]
pub struct TriggerEventStore {
    pub trigger_ext: BTreeMap<i32, TriggerExtRecord>,
    /// `TriggerAddCondition` 返回包装句柄 → `(trigger_handle, boolexpr_handle)`。
    pub condition_wrappers: BTreeMap<i32, (i32, i32)>,
    /// `TriggerAddAction` 返回包装句柄 → `(trigger_handle, action_entry)`。
    pub action_wrappers: BTreeMap<i32, (i32, u32)>,
    /// `DestroyBoolExpr`（`vt+0x5c` E-0292 销毁请求登记集合）。
    pub destroyed_boolexprs: BTreeSet<i32>,
    /// `DestroyCondition`（`0x6f26c5f0` 条件缓存摘除记录）。
    pub destroyed_conditions: BTreeSet<i32>,
    /// `CDefeatCondition` 表。
    pub defeat_conditions: BTreeMap<i32, DefeatConditionRecord>,
    pub next_defeat_cond_handle: i32,
    /// 当前事件上下文扩展槽。
    pub event_ctx: EventContextExt,
}

impl TriggerEventStore {
    pub fn new() -> Self {
        Self {
            next_defeat_cond_handle: DEFEAT_COND_HANDLE_BASE,
            ..Self::default()
        }
    }

    /// `CreateDefeatCondition`（`0x6f1ddc00`，4CC `'+dfc'`）。
    pub fn create_defeat_condition(&mut self) -> i32 {
        let h = self.next_defeat_cond_handle;
        self.next_defeat_cond_handle = self.next_defeat_cond_handle.wrapping_add(1);
        self.defeat_conditions.insert(
            h,
            DefeatConditionRecord {
                handle: h,
                description: String::new(),
                description_id: 0,
                destroyed: false,
            },
        );
        h
    }

    /// `DefeatConditionSetDescription`（`0x6f1df2d0`，写 `[dfc+0x28]`）。
    pub fn set_defeat_condition_description(
        &mut self,
        handle: i32,
        desc: String,
        desc_id: i32,
    ) -> bool {
        if let Some(rec) = self.defeat_conditions.get_mut(&handle) {
            if !rec.destroyed {
                rec.description = desc;
                rec.description_id = desc_id;
                return true;
            }
        }
        false
    }

    /// `DestroyDefeatCondition`（`0x6f1df560 -> 0x6f210340`）。
    pub fn destroy_defeat_condition(&mut self, handle: i32) -> bool {
        if let Some(rec) = self.defeat_conditions.get_mut(&handle) {
            if !rec.destroyed {
                rec.destroyed = true;
                return true;
            }
        }
        false
    }
}
