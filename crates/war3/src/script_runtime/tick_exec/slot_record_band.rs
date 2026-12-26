//! E-0342 槽状态装填（`FUN_6f282510`）产品投影：9B 槽记录带 → [`MapHostState`]
//! 与玩家扩展域（纯消费已登记证据 + 2026-12-26 原始字节独立复核）。
//!
//! ## 原版锚点（Game.dll 1.27.0.52240 sha256 `e04d1716…`）
//!
//! `FUN_6f282510`（0x6f282510..0x6f282957，三段 capstone 字节复核）：
//!
//! 1. **头部收集与 gate**（0x6f282510..0x6f2825c8）：
//!    - `FUN_6f2837b0` → `FUN_6f282d40` 收集槽序数组：槽 `0..12` 中
//!      `[player+0x268]∈{0,1}` 依次入数组（容量门 `[CGameWar3+0x44]=0xc`），
//!      include 旗真时追加 `[player+0x268]==5` 的槽；数组/计数写
//!      `CGameWar3+0x2bc`（12 项副本）。
//!    - gate：`active_count ([ebp-0xcc]) != byte[rec_block+0x11]` 或
//!      `total_count ([ebp-0xd8]) != dword[rec_block+4]` → **返 0，零玩家写**。
//!    - 预清：`slot 0..12` 中 `[player+0x268]==5` 且 `[player+0x278]!=-1`
//!      （`FUN_6f1c3390`）的槽，经 `FUN_6f1c9bb0` 摘旧桶置 `-1`。
//!    - `byte[rec_block+0x10]&1/2` 控制地图信息 `+0x38` 的 `0x100000/0x200000`
//!      位（本模块不建模，调用方把对应位作显式输入）。
//! 2. **逐记录**（`k=0..total_count`，槽=`array[k]`，记录=`rec_base+k*9`）：
//!    - `matched = FUN_6f30e020(rec[0], 0)`（无会话表 `[session+8]==0` 或查无
//!      此玩家 → `0xff`）。
//!    - EMPTY = `rec[2] != 2 || (rec[3] == 0 && matched == 0xff)`：
//!      `[player+0x270]=0` + 清名（`+0x24`）；旧桶摘除仍执行（`+0x278→-1`）。
//!    - 非空：`[+0x268]=rec[3]` → `FUN_6f24d8a0` → `[+0x26c]=rec[7]` →
//!      `[+0x270]=1` → `[+0x264]=rec[5]` →
//!      `[+0x25c]=((rec[6]^old)&0x40)^rec[6]`（`old` 的 bit6 保留，余位取
//!      `rec[6]`）→ handicap=`rec[8]*0.01f` 钳 `[0x6fb5939c,0x6fbb8248]`
//!      → `**[player+0x298]` 槽属性回调（参数 `1,&handicap`）；随后按
//!      `rec[3]` 分支写名（`0`=人：`FUN_6f30e100(matched,0)` 姓名表，查无
//!      →空串；`1`=AI：按 `+0x26c` 0/1/2 选 `COMPUTER*` 串；其他值跳过）；
//!      人分支另做 `FUN_6f30f7a0` / `FUN_6f30db40`（本地槽 word
//!      `CGameWar3+0x28`）与 `arg==5` 时 `FUN_6f30f8a0/f760` 回调。
//!    - 所有记录（EMPTY/非空同路 0x6f28286a）：先 `FUN_6f1c3390(slot)` 得
//!      旧桶，非 `-1` 则 `FUN_6f1c9bb0` 摘除并置 `-1`（产品 `team=None`）；
//!      非空记录再按 `rec[4]`（team）：`==0x0c` 入观察者栈（不归桶）；
//!      否则 `FUN_6f1bf6b0(rec[4], slot)` 归桶（`+0x278=rec[4]`，产品
//!      `team=Some(rec[4])`）。
//! 3. **观察者尾覆盖（栈逆序，0x6f2828e0..0x6f282929）**：对每个观察者槽：
//!    `FUN_6f24cf30(player,1)`（`+0xf0=1`）→ 若 `[param_1+0x34]&0x400000`
//!    则 `FUN_6f24d1b0(player,1)`（`+0x2a8=1`）→ `[+0x270]=2`（LEFT）→
//!    `[+0x31c]=0`。返回 1。
//!
//! ## 产品边界
//!
//! - 消费端以现有 native 实际读域为准：`GetPlayerSlotState` 读
//!   `MapHostState.slot_states`（`+0x270`）；`GetPlayerController` 读
//!   `players_state[slot].controller` 优先于 `session_controllers`
//!   （`+0x268`）；`GetAIDifficulty` 读 `ai_difficulties`（`+0x26c`）；
//!   `GetPlayerColor`/`IsPlayerRacePrefSet`/`GetPlayerTeam` 读
//!   `players_state` 的 color/race_flags/team（`+0x264/+0x25c/+0x278`）；
//!   `GetPlayerHandicap` 读 `PlayerExtStore.handicap`（`+0x29c`）；
//!   `SetPlayerOnScoreScreen` 读 `on_score_screen`（`+0x31c`）；
//!   `IsPlayerObserver` 读 `player_observers`（`+0xf0`）。
//!   `TickExecCore.player_states` 是 `GetPlayerState/SetPlayerState` 数值资源表
//!   （金木等），**不是槽状态承载，本投影零触碰**。
//! - `player_lookup`＝`FUN_6f30e020(rec[0],0)` 的显式查表（缺省空表 → 全
//!   `0xff`，对应无会话表支）；返回的解析值不落产品字段（原版仅用于人类姓名
//!   查询，见下）。
//! - 未建模（原版确有副作用但产品无对应域或证据不足）：`FUN_6f24d8a0`
//!   会话聚合位、`[player+0x24]` 名字写入（人=姓名表 / AI=本地化
//!   `COMPUTER*` 串 / EMPTY=空串）、`[CGameWar3+0x28]` 本地槽 word 与
//!   `FUN_6f30f7a0/f8a0/f760` 会话回调、`[+0x2a8]`（无字段）、
//!   `FUN_6f1c9bb0/6f1bf6b0` 分桶链表本体（产品=`team` 字段承载）、头部
//!   `CGameWar3+0x2bc` 数组副本、`rec_block+0x10` 地图旗位。
//! - 头部 gate 产品化：`band_count`=`records.len()`（带 `+4`）、
//!   `active_count`=`capacity`（收集器首遍活跃数 = 带 `+0x11`），且槽号
//!   限 `0..12`；任一不符 → `applied=false` 零写（对应原版返 0）。

use std::collections::BTreeMap;

use crate::glue::teamsetup::SlotRecord9B;
use crate::world_runtime::player_trig_geom::clamp_handicap;

use super::TickExecCore;

/// `PLAYER_SLOT_STATE_EMPTY`（common.j `ConvertPlayerSlotState(0)`）。
pub const PLAYER_SLOT_STATE_EMPTY: i32 = 0;
/// `PLAYER_SLOT_STATE_PLAYING`（`ConvertPlayerSlotState(1)`）。
pub const PLAYER_SLOT_STATE_PLAYING: i32 = 1;
/// `PLAYER_SLOT_STATE_LEFT`（`ConvertPlayerSlotState(2)`；引擎在观察者/
/// 离场/非参与槽复用 2，E-0342 增补 D5）。
pub const PLAYER_SLOT_STATE_LEFT: i32 = 2;
/// `FUN_6f30e020` 未匹配哨兵（无会话表或查无此玩家，`al=0xff`）。
pub const PLAYER_ID_UNMATCHED: u8 = 0xff;

/// `FUN_6f282510` 槽记录带产品输入。
///
/// 原版源记录＝NGS+0x18 的 9B 记录带 + `FUN_6f2837b0` 收集的槽序数组 +
/// `FUN_6f30e020` 玩家关联查表；本结构把三类输入显式承载，不从本地玩家
/// 句柄、地图玩家数或会话状态反推。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SlotRecordBand {
    /// 9B 槽记录带（与 `slots` 等长；带序 k=0..）。
    pub records: Vec<SlotRecord9B>,
    /// 记录 k 对应的玩家槽号（`FUN_6f2837b0` 收集数组 `array[k]`；0..12）。
    pub slots: Vec<i32>,
    /// gate 左值：收集器首遍活跃槽数（`[ebp-0xcc]`，controller∈{0,1}）。
    pub active_count: u8,
    /// gate 右值之一：带容量 byte（`[band+0x11]`＝NGS+0x29=capacity）。
    pub capacity: u8,
    /// gate 右值之二：带 count dword（`[band+4]`，须与记录数一致）。
    pub band_count: u32,
    /// 玩家关联查表：`rec[0]` → `FUN_6f30e020(rec[0],0)` 结果；表内缺失或
    /// 值为 `0xff` 均为未匹配。空表＝无会话表支（全员未匹配）。
    pub player_lookup: BTreeMap<u8, u8>,
}

/// 单条记录的 `6f282510` 分支结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotRecordBandBranch {
    /// EMPTY 分支：`[+0x270]=0`（未写 controller/color/race/ai/handicap）。
    Empty,
    /// 非空 PLAYING 分支：写 controller/color/race/ai/handicap 与 `[+0x270]=1`。
    Playing,
    /// 非空且 `rec[4]==0x0c`（观察者）：记录循环先写 PLAYING，尾覆盖为
    /// `[+0x270]=2`（LEFT）。
    ObserverOverride,
}

/// 单条记录的产品投影审计项（顺序＝带序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotRecordBandEntry {
    /// 记录下标（带序）。
    pub record_index: usize,
    /// 施加的玩家槽号。
    pub slot: i32,
    /// 走的分支。
    pub branch: SlotRecordBandBranch,
    /// 整带施加完成后的 `[player+0x270]`（观察者尾覆盖已计入）。
    pub slot_state: i32,
}

/// `apply_slot_record_band` 报告。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SlotRecordBandApply {
    /// `true`＝过头部 gate 并执行（原版返 1）；`false`＝gate 拒（返 0 零写）。
    pub applied: bool,
    /// 逐记录结果（带序；gate 拒时为空）。
    pub entries: Vec<SlotRecordBandEntry>,
    /// 观察者尾覆盖执行序（`aiStack_8c` 栈逆序的槽号）。
    pub observer_override_order: Vec<i32>,
}

impl TickExecCore {
    /// 按 `FUN_6f282510` 字节语义把槽记录带投影到现有产品读域。
    ///
    /// 后写直觉保留：`GetPlayerController` 仍以 `players_state.controller`
    /// 记录优先；此处写入的记录字段可被之后的 `SetPlayerController` 等
    /// native 覆盖；EMPTY 分支不写 controller/color/race/ai/handicap；所有
    /// 分支都不触碰资源数值表 `player_states`。
    pub fn apply_slot_record_band(&mut self, band: &SlotRecordBand) -> SlotRecordBandApply {
        let gate_ok = band.records.len() == band.slots.len()
            && band.band_count as usize == band.records.len()
            && band.active_count == band.capacity
            && band.records.len() <= 12
            && band.slots.iter().all(|slot| (0..12).contains(slot));
        if !gate_ok {
            return SlotRecordBandApply::default();
        }

        // 头部预清（0x6f2825xx 门后）：槽 0..0xb 中 `[player+0x268]==5`
        // （MAP_CONTROL_NONE）且旧桶 `[player+0x278]!=-1` 的玩家先摘桶置 -1；
        // 产品以 `players_state.controller==5 && team.is_some()` 承载。
        for slot in 0..12 {
            if let Some(state) = self.map_host.players_state.get_mut(&slot) {
                if state.controller == 5 && state.team.is_some() {
                    state.team = None;
                }
            }
        }

        let mut entries = Vec::with_capacity(band.records.len());
        let mut observers = Vec::new();
        for (record_index, rec) in band.records.iter().enumerate() {
            let slot = band.slots[record_index];
            let matched = band
                .player_lookup
                .get(&rec.player_id)
                .copied()
                .unwrap_or(PLAYER_ID_UNMATCHED);
            let is_empty =
                rec.slot_status != 2 || (rec.is_computer == 0 && matched == PLAYER_ID_UNMATCHED);
            if is_empty {
                self.map_host
                    .slot_states
                    .insert(slot, PLAYER_SLOT_STATE_EMPTY);
                // 0x6f28286a：旧桶摘除对 EMPTY 记录同样执行（+0x278→-1）。
                if let Some(state) = self.map_host.players_state.get_mut(&slot) {
                    state.team = None;
                }
                entries.push(SlotRecordBandEntry {
                    record_index,
                    slot,
                    branch: SlotRecordBandBranch::Empty,
                    slot_state: PLAYER_SLOT_STATE_EMPTY,
                });
                continue;
            }

            // 非空记录（0x6f2826b2..0x6f28275c）：+0x268/+0x264/+0x25c/+0x26c/
            // +0x270=1 与 +0x29c handicap（[player+0x298] 回调）。
            {
                let state = self.map_host.players_state.entry(slot).or_default();
                state.controller = rec.is_computer as i32;
                state.color = rec.color as i32;
                let race = rec.race as u32;
                state.race_flags = (state.race_flags ^ race) & 0x40 ^ race;
                state.team = None;
            }
            self.map_host
                .ai_difficulties
                .insert(slot, rec.ai_difficulty as i32);
            self.map_host
                .slot_states
                .insert(slot, PLAYER_SLOT_STATE_PLAYING);
            let handicap = clamp_handicap(rec.handicap as f32 * 0.01_f32);
            self.player_trig_geom
                .players
                .slot_mut(slot)
                .handicap = handicap;

            if rec.is_observer_slot() {
                // rec[4]==0x0c：入观察者栈，不归桶；尾段逆序覆盖 LEFT。
                observers.push(slot);
                entries.push(SlotRecordBandEntry {
                    record_index,
                    slot,
                    branch: SlotRecordBandBranch::ObserverOverride,
                    slot_state: PLAYER_SLOT_STATE_LEFT,
                });
            } else {
                self.map_host.players_state.entry(slot).or_default().team =
                    Some(rec.team as i32);
                entries.push(SlotRecordBandEntry {
                    record_index,
                    slot,
                    branch: SlotRecordBandBranch::Playing,
                    slot_state: PLAYER_SLOT_STATE_PLAYING,
                });
            }
        }

        // 观察者尾段（0x6f2828f0..0x6f282929）：栈逆序。
        let mut observer_override_order = Vec::with_capacity(observers.len());
        for &slot in observers.iter().rev() {
            observer_override_order.push(slot);
            // FUN_6f24cf30(player,1)：+0xf0=1（IsPlayerObserver 读面）。
            self.player_observers.insert(slot, true);
            // arg+0x34&0x400000 → FUN_6f24d1b0(player,1) 写 [+0x2a8]=1：
            // 产品无 +0x2a8 字段，不建模。
            self.map_host
                .slot_states
                .insert(slot, PLAYER_SLOT_STATE_LEFT);
            // [+0x31c]=0（SetPlayerOnScoreScreen 读面）。
            self.player_trig_geom
                .players
                .slot_mut(slot)
                .on_score_screen = false;
        }

        SlotRecordBandApply {
            applied: true,
            entries,
            observer_override_order,
        }
    }
}
