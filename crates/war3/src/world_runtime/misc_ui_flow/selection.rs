//! M1 选择域（E-0328 §2.1 契约；2026-12-03 M2-W 消费，同日续作窗收口）。
//!
//! 字节级事实（`e0328-misc-ui-flow-static.txt` §1 名表 VA＋§2 锚点＋
//! `e0328-misc-ui-flow-emu.txt` `SEL-1..4`）：
//! - `CSelectionWar3` 挂在本地玩家 `[player+0x34]`；**同步选表**入口 `0x6f272c20`
//!   （读 `[sel+0x00]`）、**本地选表** `0x6f272c50`（读 `[sel+0x1e8]`）；
//! - `SelectUnit(unit, flag)` `0x6f1f3d10`：校验句柄与 `+agl` 存活
//!   （`[agl+0x20]==0`）后仅操作本地玩家的 `CSelectionWar3`；`flag!=0` 检
//!   `byte[unit+0x20] & 2`（可选旗）→ `0x6f26ff80`（**硬上限 `0xc = 12` 单位**）；
//!   `flag==0` 调 `0x6f274c60` 移除；**随后均调** `CSelectionWar3::Realize(0)`
//!   （`0x6f2735e0`）＋`0x6f3599f0(0)`；
//! - `IsUnitSelected(unit, player)` `0x6f1e8c40`：先查同步表；未命中且「非联机/
//!   录像回放」时再查本地表——判定体 `0x6f30e910()==0`
//!   （`CNetSession+0x2288 ∈ {'LOOP','NONE'}`）；
//! - `EnableDragSelect(state, ui)` `0x6f1dff40 → 0x6f34eb00`：写
//!   `[CGameUI+0x290]=state, [+0x294]=ui`，`state==0` 调 `[CGameUI+0x218]->vt[+0x28]`
//!   取消当前框选（`SEL-1`）；
//! - `EnablePreSelect(state, ui)` `0x6f1dffd0 → 0x6f34eb30`：写 `[CGameUI+0x298]/
//!   [+0x29c]`，`ui==0` 先 `0x6f372df0` 清预选高亮再 `0x6f378420`（`SEL-2`）；
//! - `EnableSelect(state, ui)` `0x6f1dfff0 → 0x6f34eb70`：写 `[CGameUI+0x2a0]/
//!   [+0x2a4]`，`state==0` 取本地玩家 `[CGameState+0x28]` 调
//!   `CSelectionWar3::Clear(0x6f271ab0)` 清空选择，末尾刷新 `[+0x24c]->0x6f37cc00`
//!   与 `0x6f354fc0(0)`（`SEL-3`）；
//! - `ClearSelection()` `0x6f1db310`：取本地玩家 `[CGameState+0x28]` 的
//!   `[player+0x34]`，清空当前选集并通知 UI 刷新；
//! - `GetPlayerSelectable(player)` `0x6f1e3fc0`：读 `([player+0x25c] >> 6) & 1`，
//!   null 返 `0`（`SEL-4`）；
//! - `SyncSelections()` `0x6f1f88a0`：对 0..11 槽调 `0x6f2735e0(0)` 落定，再以
//!   `0x6f7e3b90(0x6fbb81d4=0.0f, 0)` 挂起当前 JASS 线程等待一轮选择同步帧
//!   （写 `[thread+0x34]=1, [+0x38]=0, [+0x40]=0.0f`）；
//! - `ForceCampaignSelectScreen()` `0x6f1e0ca0`：调 `0x6f1cbf80([CGameState+0x338])`
//!   （置 `+0x334=1`、禁小地图滤镜按钮、复位友军色偏好 `0x38=0`、调
//!   `DoNotSaveReplay`、置 `[0x6fb69028]=7`），再调 `0x6f2f00d0(-1)`
//!   （`[0x6fb69018]=-1`）与 `[0x6fb69028]=7`。
//!
//! **边界**：跨机同步包格式归联机/录像同步窗（U-M1），本域只承载单机会话内
//! 同步表/本地表双表语义与挂起帧计数；菜单切屏信号只落状态，不造假画面。

use std::collections::BTreeMap;

/// `CSelectionWar3` 单表硬上限（`0x6f26ff80` 加选前 `cmp 0xc`）。
pub const SELECTION_HARD_CAP: usize = 12;
/// `SyncSelections` 落定的槽数（0..12）。
pub const SYNC_REALIZE_SLOTS: i32 = 12;

/// 玩家槽数（0..16 覆盖引擎 0..12 有效槽）。
const PLAYER_SLOTS: i32 = 16;

/// 单玩家选表（同步／本地各一份）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SelectionTable {
    /// 已选单位句柄（入表序；上限 [`SELECTION_HARD_CAP`]）。
    pub units: Vec<i32>,
    /// `Realize(0)`（`0x6f2735e0`）落定计数——每次加/减选与 `SyncSelections` 各 +1。
    pub realize_calls: u32,
    /// `0x6f3599f0(0)` UI 刷新调用计数。
    pub refresh_calls: u32,
    /// 本地投影只消费有效变更和显式清空。
    pub(crate) revision: u64,
}

impl SelectionTable {
    /// 加选（`0x6f26ff80`）：已存在→false 不动；满 12→false；否则入表返 true。
    pub fn add(&mut self, unit: i32) -> bool {
        if self.units.contains(&unit) {
            return false;
        }
        if self.units.len() >= SELECTION_HARD_CAP {
            return false;
        }
        self.units.push(unit);
        self.revision = self.revision.wrapping_add(1);
        true
    }

    /// 移除（`0x6f274c60`）：命中→true。
    pub fn remove(&mut self, unit: i32) -> bool {
        match self.units.iter().position(|&u| u == unit) {
            Some(i) => {
                self.units.remove(i);
                self.revision = self.revision.wrapping_add(1);
                true
            }
            None => false,
        }
    }

    /// `CSelectionWar3::Clear(0x6f271ab0)`：清空当前选集。
    pub fn clear(&mut self) {
        self.units.clear();
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn contains(&self, unit: i32) -> bool {
        self.units.contains(&unit)
    }

    /// `Realize(0)`（`0x6f2735e0`）。
    pub fn realize(&mut self) {
        self.realize_calls += 1;
    }

    /// `0x6f3599f0(0)` UI 刷新。
    pub fn refresh(&mut self) {
        self.refresh_calls += 1;
    }
}

/// `Enable*Select` 三组开关（CGameUI `+0x290/294`、`+0x298/29c`、`+0x2a0/2a4`）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SelectToggles {
    /// `EnableDragSelect` `[CGameUI+0x290]`。
    pub drag_state: i32,
    /// 同 `[+0x294]`。
    pub drag_ui: i32,
    /// `EnablePreSelect` `[CGameUI+0x298]`。
    pub pre_state: i32,
    /// 同 `[+0x29c]`。
    pub pre_ui: i32,
    /// `EnableSelect` `[CGameUI+0x2a0]`。
    pub sel_state: i32,
    /// 同 `[+0x2a4]`。
    pub sel_ui: i32,
}

/// 选择域聚合状态。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SelectionState {
    /// 每玩家槽同步选表（`0x6f272c20` 读 `[sel+0x00]`）。
    pub synced: BTreeMap<i32, SelectionTable>,
    /// 每玩家槽本地选表（`0x6f272c50` 读 `[sel+0x1e8]`）。
    pub local: BTreeMap<i32, SelectionTable>,
    pub toggles: SelectToggles,
    /// `SyncSelections` 挂起帧（`0x6f7e3b90` 写 thread 三字段；宿主按帧递减）。
    pub sync_pending_frames: u32,
    /// `ForceCampaignSelectScreen` 置位：`[CGameState+0x334]=1`。
    pub campaign_select_forced: bool,
    /// `ForceCampaignSelectScreen` 写 `[0x6fb69018]=-1`（`0x6f2f00d0(-1)`）。
    pub global_6fb69018: Option<i32>,
    /// `ForceCampaignSelectScreen` 写 `[0x6fb69028]=7`（两处各写一次）。
    pub global_6fb69028: Option<i32>,
    /// `EnableDragSelect(state=0)` 取消框选次数（`[CGameUI+0x218]->vt+0x28`）。
    pub drag_cancel_count: u32,
    /// `EnablePreSelect(ui=0)` 清预选高亮次数（`0x6f372df0`）。
    pub pre_clear_count: u32,
}

impl SelectionState {
    /// 槽合法性门（引擎 `FUN_6f1d03d0` 解析成功的产品面近似）。
    fn slot_ok(slot: i32) -> bool {
        (0..PLAYER_SLOTS).contains(&slot)
    }

    fn table(map: &mut BTreeMap<i32, SelectionTable>, slot: i32) -> &mut SelectionTable {
        map.entry(slot).or_default()
    }

    /// `SelectUnit(unit, flag)`：句柄/`+agl` 存活门不过＝整体不动（返 false，
    /// 不落定）；否则 `flag!=0` 支过可选旗门（`byte[unit+0x20] & 2`）才加选
    /// （12 上限），`flag==0` 支移除；**两支末尾均** `Realize(0)`＋UI 刷新。
    /// 返选集是否变化。
    pub fn select_unit(
        &mut self,
        local_slot: i32,
        unit: i32,
        select: bool,
        unit_alive: bool,
        selectable: bool,
    ) -> bool {
        if !Self::slot_ok(local_slot) || !unit_alive {
            return false;
        }
        let table = Self::table(&mut self.synced, local_slot);
        let changed = if select {
            // flag!=0 支：可选旗门（`byte[unit+0x20] & 2`）。
            if !selectable {
                table.realize();
                table.refresh();
                return false;
            }
            table.add(unit)
        } else {
            table.remove(unit)
        };
        table.realize();
        table.refresh();
        changed
    }

    /// `IsUnitSelected(unit, player)`：先查同步表；未命中且非联机/录像时查本地表。
    pub fn is_unit_selected(&self, slot: i32, unit: i32, not_networked: bool) -> bool {
        if let Some(t) = self.synced.get(&slot) {
            if t.contains(unit) {
                return true;
            }
        }
        if not_networked {
            if let Some(t) = self.local.get(&slot) {
                return t.contains(unit);
            }
        }
        false
    }

    /// `ClearSelection()`：清本地玩家当前选集（同步表）并通知 UI 刷新。
    pub fn clear_selection(&mut self, local_slot: i32) {
        let table = Self::table(&mut self.synced, local_slot);
        table.clear();
        table.realize();
        table.refresh();
    }

    /// `GroupEnumUnitsSelected`：返回该玩家同步表在册成员（组域收集的产品面）。
    pub fn selected_units(&self, slot: i32) -> Vec<i32> {
        self.synced
            .get(&slot)
            .map(|t| t.units.clone())
            .unwrap_or_default()
    }

    /// `EnableDragSelect(state, ui)`：`state==0` 取消当前框选。
    pub fn enable_drag_select(&mut self, state: i32, ui: i32) {
        self.toggles.drag_state = state;
        self.toggles.drag_ui = ui;
        if state == 0 {
            self.drag_cancel_count += 1;
        }
    }

    /// `EnablePreSelect(state, ui)`：`ui==0` 清预选高亮。
    pub fn enable_pre_select(&mut self, state: i32, ui: i32) {
        self.toggles.pre_state = state;
        self.toggles.pre_ui = ui;
        if ui == 0 {
            self.pre_clear_count += 1;
        }
    }

    /// `EnableSelect(state, ui)`：`state==0` 清空本地玩家选集并刷新两处 UI。
    pub fn enable_select(&mut self, local_slot: i32, state: i32, ui: i32) {
        self.toggles.sel_state = state;
        self.toggles.sel_ui = ui;
        if state == 0 {
            self.clear_selection(local_slot);
        }
    }

    /// `GetPlayerSelectable`：`([player+0x25c] >> 6) & 1`；null（slot 非法）返 0。
    pub fn player_selectable(slot: Option<i32>, race_flags: Option<u32>) -> bool {
        match (slot, race_flags) {
            (Some(s), Some(flags)) if Self::slot_ok(s) => (flags >> 6) & 1 != 0,
            _ => false,
        }
    }

    /// `SyncSelections`：0..11 槽各 `Realize(0)` 落定，再挂起一帧。
    pub fn sync_selections(&mut self) {
        for slot in 0..SYNC_REALIZE_SLOTS {
            if let Some(t) = self.synced.get_mut(&slot) {
                t.realize();
            }
        }
        self.sync_pending_frames = 1;
    }

    /// 宿主按帧推进（挂起帧递减；对齐 `0x6f7e3b90` thread 三字段复位）。
    pub fn advance_frame(&mut self) {
        self.sync_pending_frames = self.sync_pending_frames.saturating_sub(1);
    }

    /// `ForceCampaignSelectScreen` 本域份：`+0x334=1`、`[0x6fb69018]=-1`、
    /// `[0x6fb69028]=7`（小地图滤镜按钮/友军色偏好/`DoNotSaveReplay` 三项
    /// 副作用分别落小地图域、偏好域与流程域——由桥同步）。
    pub fn force_campaign_select_screen(&mut self) {
        self.campaign_select_forced = true;
        self.global_6fb69018 = Some(-1);
        self.global_6fb69028 = Some(7);
    }
}
