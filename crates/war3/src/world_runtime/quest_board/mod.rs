//! 任务／排行榜／多面板域（E-0311 首批可落码契约 Q1–Q6 消费；2026-12-02 Q2-W 写码窗，
//! 纯消费零新取证）。
//!
//! 模块构成：[`quest`]（契约 Q1 `QuestStore`）／[`leaderboard`]（契约 Q2／Q3）／
//! [`multiboard`]（契约 Q4／Q5）。本档＝共享原语（ARGB8888 打包、TRIGSTR 解析链）与
//! 契约 Q6 的 HUD 刷新／全局显示仲裁状态机 [`HudBoardState`]，以及三容器的聚合根
//! [`QuestBoardState`]——JASS 桥 `script_runtime::quest_board_natives` 的唯一读写面。
//!
//! **契约 Q6 状态机**（headless 完整更新状态与脏标记；具体 FDF 控件渲染与同盟共享
//! `0x1a0389` 周期帧留 HUD 渲染层消费）：
//! - 单一 `active_leaderboard`＝`CGameUI+0x3a8`、`active_multiboard`＝`CGameUI+0x3ac`、
//!   `multiboard_suppressed`＝`CGameUI+0x3b0`、`minimized`＝`0x1a0387`／`0x1a0388`。
//! - 任务按钮三态：`quest_button_enabled`（`CGameUI::EnableQuestBtn`）／
//!   `quest_button_flashing`（`CGameUI::FlashQuestBtn(1,1)` 未开框时启动闪烁精灵）／
//!   `quest_dialog_dirty`（产品面挂起重build：`ForceQuestDialogUpdate` 遇任务框关闭时
//!   置位、开框即时重建时清除）。
//!
//! **TRIGSTR 解析链**（E-0211 增补V 未决①收口，raw
//! `evidence/raw/out-20261116104600-e0211v-followup-w5f6.json`）：
//! `FUN_6f1fba20`＝host 零门→cstr 空→0→`FUN_6f6d0fa0`（`Ordinal_506("TRIGSTR_")` 前缀长
//! ＋`Ordinal_508` 前缀比＋`Ordinal_575` `atoi` 后缀；非 TRIGSTR→-1）→≠-1 走
//! `FUN_6f6d0ca0`（表查 `FUN_6f6cc7c0` miss→`DAT_6f950d90` 空串；命中→条目文本）；
//! ==-1 返原 cstr。wts 表装载体（`FUN_6f6d7e70` A3-11 状态机）未落码——产品侧
//! [`QuestBoardState::wts`] 为显式供给面。

use std::collections::BTreeMap;

pub mod leaderboard;
pub mod multiboard;
pub mod quest;

/// ARGB8888 打包（E-0311 Q2／Q3／Q4 全部颜色设置共用）：低 8 位截断、不夹紧。
///
/// `packed = ((alpha & 0xFF) << 24) | ((red & 0xFF) << 16) | ((green & 0xFF) << 8) | (blue & 0xFF)`
/// （`uc_emu32` 向量：`(r=0x112, g=-1, b=0x34, a=0x80) → 0x8012ff34`）。
pub fn pack_argb(red: i32, green: i32, blue: i32, alpha: i32) -> u32 {
    ((alpha as u32 & 0xFF) << 24)
        | ((red as u32 & 0xFF) << 16)
        | ((green as u32 & 0xFF) << 8)
        | (blue as u32 & 0xFF)
}

/// `TRIGSTR_` 前缀（`Ordinal_506` 取其 `strlen`＝8 作前缀比长度）。
pub const TRIGSTR_PREFIX: &[u8] = b"TRIGSTR_";

/// C `atoi`（`Ordinal_575`＝MSVCR120 `atoi`）：跳前导空白、可选正负号、十进制数字串；
/// 无数字＝0。
pub fn c_atoi(bytes: &[u8]) -> i32 {
    let mut i = 0usize;
    while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
        i += 1;
    }
    let mut negative = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }
    let mut acc: i64 = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        acc = acc * 10 + (bytes[i] - b'0') as i64;
        // 溢出钳至 i32 界（超出 32 位的下标对任何 wts 表均为 miss；CRT 溢出行为不在证据内，
        // 此处不作声明）。
        acc = acc.min(i32::MAX as i64 + 1);
        i += 1;
    }
    let v = if negative { -acc } else { acc };
    v.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

/// `FUN_6f6d0fa0(cstr)`：前缀 `TRIGSTR_`（大小写敏感 `strncmp`）命中→`atoi(后缀)`，
/// 否则 `None`（引擎返 -1）。
pub fn trigstr_index(text: &str) -> Option<i32> {
    let bytes = text.as_bytes();
    bytes
        .starts_with(TRIGSTR_PREFIX)
        .then(|| c_atoi(&bytes[TRIGSTR_PREFIX.len()..]))
}

/// `FUN_6f1fba20(cstr)`：空串→空（返 0＝null RCString）；`TRIGSTR_` 前缀→wts 表查
/// （`lookup`＝`FUN_6f6d0ca0`；`None`＝miss→`DAT_6f950d90` 空串）；否则原串。
pub fn resolve_trigstr(text: &str, lookup: &dyn Fn(i32) -> Option<String>) -> String {
    if text.is_empty() {
        return String::new();
    }
    match trigstr_index(text) {
        Some(idx) => lookup(idx).unwrap_or_default(),
        None => text.to_string(),
    }
}

/// E-0209 `CMultiboard::slot3@0x6f3c1270` 三事件中的两枚（第三枚 `0x1a0389` 同盟共享资源
/// 周期重建归 HUD 周期刷新线）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiboardFrameEvent {
    /// `0x1a0387`（`0x6f3c10b0`）最小化。
    Minimize,
    /// `0x1a0388`（`0x6f3c0fb0`）展开。
    Expand,
}

/// 契约 Q6：HUD 刷新与全局显示仲裁状态（`CGameUI` 相关域的产品面）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HudBoardState {
    /// `CGameUI+0x3a8`：当前挂载的排行板（`None`＝空）。
    pub active_leaderboard: Option<u32>,
    /// `CGameUI+0x3ac`：当前挂载的多面板帧（`None`＝空）。
    pub active_multiboard: Option<u32>,
    /// `CGameUI+0x3b0` 全局压制位（`MultiboardSuppressDisplay` 写）。
    pub multiboard_suppressed: bool,
    /// `CGameUI+0x1ac` 阻塞门读数（写方未证——HUD 线显式输入；缺省 false）。
    pub multiboard_blocked_1ac: bool,
    /// 偏好槽 `0x3c`（`0x1a0387` 写 0／`0x1a0388` 写 1；初值未入档＝0）。
    pub minimized_pref_3c: i32,
    /// `CGameUI::EnableQuestBtn(1)` 任务按钮启用（`CreateQuest`／`FlashQuestDialogButton`）。
    pub quest_button_enabled: bool,
    /// `CGameUI::FlashQuestBtn(1,1)` 在任务框未打开时启动的闪烁精灵（启停归 HUD 线）。
    pub quest_button_flashing: bool,
    /// 产品面挂起重build：`ForceQuestDialogUpdate` 遇任务框关闭时置位、开框即时重建时清除。
    pub quest_dialog_dirty: bool,
    /// `[game_state+0x3c4]`（`CreateQuest`／`FlashQuestDialogButton` 置 1；写方其余未证）。
    pub quest_log_flag_3c4: bool,
    /// `[gui+0x1b4]==[gui+0x240]` 任务框开合读数（HUD 线显式输入；缺省关）。
    pub quest_dialog_open: bool,
    /// `CLBWar3_Display`（探针挂钩点 `0x6f22bda0`）调用记录：(板, flag)。
    pub leaderboard_display_log: Vec<(u32, bool)>,
    /// `CGameUI::SetMultiboard@0x6f356bf0` 实参记录（`[gui+0x3ac]` 帧或空）。
    pub multiboard_set_log: Vec<Option<u32>>,
    /// `0x1a0387`／`0x1a0388` 事件体调用记录：(板, 事件)。
    pub multiboard_frame_events: Vec<(u32, MultiboardFrameEvent)>,
    /// `CGameUI::FlashQuestBtn(1,1)`（`0x6f34f230`）调用计数。
    pub flash_btn_calls: u32,
    /// `'QuestLogModified'`（`0x6f33bc20`）播放计数。
    pub quest_log_modified_plays: u32,
    /// `CGameUI::0x6f355170`（ForceQuestDialogUpdate 尾跳）调用计数。
    pub force_update_calls: u32,
    /// `CQuestDialog::0x6f3abe30 → 0x6f3abde0` 列表重建计数（任务框打开时）。
    pub quest_dialog_rebuilds: u32,
    /// `CMultiboard` 布局重算 `0x6f3c0140` 调用计数。
    pub multiboard_layout_recomputes: u32,
    /// `CGameUI::SetMultiboard` 尾部的 `CGameUI+0x3a8` 排行板锚点重排计数。
    pub leaderboard_anchor_relayouts: u32,
}

/// 任务／排行榜／多面板聚合根（桥层唯一读写面）。
#[derive(Debug, Default, PartialEq)]
pub struct QuestBoardState {
    /// 契约 Q1。
    pub quests: quest::QuestStore,
    /// 契约 Q2／Q3。
    pub leaderboards: leaderboard::LeaderboardStore,
    /// 契约 Q4／Q5。
    pub multiboards: multiboard::MultiboardStore,
    /// `CPlayer+0x2f0/+0x2f4` `CAgentPtr<CLeaderboardWar3>` 每玩家绑定槽（键＝玩家槽；
    /// 无键＝空槽 `-1,-1`）。
    pub player_leaderboards: BTreeMap<i32, u32>,
    /// 契约 Q6。
    pub hud: HudBoardState,
    /// wts 串表显式供给面（键＝`TRIGSTR_` 后缀下标；引擎＝`FUN_6f6d7e70` 装载体，未落码）。
    pub wts: BTreeMap<i32, String>,
    /// 玩家队色显式供给面（键＝玩家槽，值＝ARGB8888；引擎＝`FUN_6f3266a0` 读取体——
    /// E-0311 增补一 U-QB-2 定谳：`0x6f324c90` 校验下标后返 `&table[slot]`＝
    /// `[0x6fbe6194]+slot*4`；产品未接全局色表源，经 `TickExecCore::set_player_team_color`
    /// 显式供给）。
    pub team_colors: BTreeMap<i32, u32>,
}

impl QuestBoardState {
    pub fn new() -> Self {
        Self::default()
    }

    /// `FUN_6f1fba20` 以本状态的 wts 表作解析。
    pub fn resolve_wts(&self, text: &str) -> String {
        resolve_trigstr(text, &|idx| self.wts.get(&idx).cloned())
    }

    // ── Quest UI（契约 Q1）──

    /// `CreateQuest@0x6f1de5f0`：`CGameUI::EnableQuestBtn(1)`（`0x6f34eb60`）＋置
    /// `[game_state+0x3c4]=1`＋`CQuestManager_CreateQuest(1,1,1)` 尾插（flags=`0x16`）。
    pub fn create_quest(&mut self) -> u32 {
        self.hud.quest_button_enabled = true;
        self.hud.quest_log_flag_3c4 = true;
        self.quests.create_quest(true, true, true)
    }

    /// `ForceQuestDialogUpdate@0x6f1e0e20 → CGameUI::0x6f355170`：仅当任务对话框打开
    /// （`[gui+0x1b4]==[gui+0x240]`）时重建主/可选列表并选中首项（`0x6f3a8050` 仅在
    /// `discovered∧enabled` 时显示详情与子项列表）；关闭时引擎无动作。
    pub fn force_quest_dialog_update(&mut self) {
        self.hud.force_update_calls += 1;
        if self.hud.quest_dialog_open {
            self.hud.quest_dialog_rebuilds += 1;
            self.hud.quest_dialog_dirty = false;
        } else {
            self.hud.quest_dialog_dirty = true;
        }
    }

    /// `FlashQuestDialogButton@0x6f1e08a0`：`[gs+0x3c4]=1`→ForceQuestDialogUpdate→
    /// `EnableQuestBtn(1)`→`CGameUI::FlashQuestBtn(1,1)`（`0x6f34f230`：播
    /// `'QuestLogModified'`；任务框未打开时 `[gui+0x3d0]->0x6f393530(1)` 启动闪烁精灵）。
    pub fn flash_quest_dialog_button(&mut self) {
        self.hud.quest_log_flag_3c4 = true;
        self.force_quest_dialog_update();
        self.hud.quest_button_enabled = true;
        self.hud.flash_btn_calls += 1;
        self.hud.quest_log_modified_plays += 1;
        if !self.hud.quest_dialog_open {
            self.hud.quest_button_flashing = true;
        }
    }

    // ── 排行板显示仲裁（契约 Q2）──

    /// `CLBWar3_Display(flag)`（探针挂钩点 `0x6f22bda0`）：写 `[proxy+0x28]` 并挂/卸
    /// `CGameUI+0x3a8`。
    pub fn leaderboard_display(&mut self, lb: u32, flag: bool) {
        self.hud.leaderboard_display_log.push((lb, flag));
        let Some(b) = self.leaderboards.get_mut(lb) else {
            return;
        };
        b.displayed = flag;
        if flag {
            self.hud.active_leaderboard = Some(lb);
        } else if self.hud.active_leaderboard == Some(lb) {
            self.hud.active_leaderboard = None;
        }
    }

    /// `LeaderboardDisplay@0x6f1efd70`：**仅当 `lb == PlayerGetLeaderboard(LocalPlayer)`**
    /// 才切换显示；非本地玩家绑定板被静默忽略。返回是否生效。
    pub fn leaderboard_display_local_gated(
        &mut self,
        lb: u32,
        flag: bool,
        local_slot: Option<i32>,
    ) -> bool {
        let bound = local_slot.and_then(|s| self.player_leaderboard(s));
        if bound != Some(lb) {
            return false;
        }
        self.leaderboard_display(lb, flag);
        true
    }

    /// `PlayerSetLeaderboard@0x6f1f1f00`：写 `CPlayer+0x2f0/2f4`；若 `p` 为本地玩家则自动
    /// `CLBWar3_Display(1)`。
    pub fn player_set_leaderboard(&mut self, slot: i32, lb: u32, local_slot: Option<i32>) {
        self.player_leaderboards.insert(slot, lb);
        if local_slot == Some(slot) {
            self.leaderboard_display(lb, true);
        }
    }

    /// `PlayerGetLeaderboard@0x6f1f1ea0`：读绑定槽（空槽＝`None`）。
    pub fn player_leaderboard(&self, slot: i32) -> Option<u32> {
        self.player_leaderboards.get(&slot).copied()
    }

    /// `DestroyLeaderboard@0x6f1df6a0`：`CLBWar3_Display(0)`→`CLBWar3::vt+0x5c`
    /// （`0x6f20ff10`：卸帧＋`CAgent::vt+0x5c` 请求登记）。
    pub fn destroy_leaderboard(&mut self, lb: u32) {
        self.leaderboard_display(lb, false);
        if let Some(b) = self.leaderboards.get_mut(lb) {
            b.destroy_requested = true;
        }
    }

    // ── 多面板显示／压制／最小化仲裁（契约 Q6）──

    /// `MultiboardDisplay@0x6f1f1060 → 0x6f22bdf0`：写 `[proxy+0x28]`→重算尺寸
    /// （`0x6f3c0140`）→挂入 `CGameUI+0x3ac`（`CGameUI::SetMultiboard@0x6f356bf0`，受
    /// `+0x3b0` 压制位与 `[gui+0x1ac]` 阻塞门控）。
    /// Q7 增补一 U-QB-8 真字节：`flag == 0` 时经 `cmovne` 传 **NULL** 调 `SetMultiboard`
    /// 卸载（`+0x3ac` 清空），非仅清挂载。
    pub fn multiboard_display(&mut self, mb: u32, flag: bool) {
        if self.multiboards.get(mb).is_none() {
            return;
        }
        self.multiboards.ensure_frame(mb);
        if let Some(b) = self.multiboards.get_mut(mb) {
            b.displayed = flag;
        }
        self.hud.multiboard_layout_recomputes += 1;
        if flag {
            self.hud.active_multiboard = Some(mb);
            self.set_multiboard(Some(mb));
        } else {
            self.hud.active_multiboard = None;
            self.set_multiboard(None);
        }
    }

    /// `CGameUI::SetMultiboard@0x6f356bf0(x)`：以 `x` 重挂面板并重排 `CGameUI+0x3a8`
    /// 排行板锚点。
    fn set_multiboard(&mut self, target: Option<u32>) {
        self.hud.multiboard_set_log.push(target);
        self.hud.leaderboard_anchor_relayouts += 1;
    }

    /// `MultiboardSuppressDisplay@0x6f1f14d0 → CGameUI 0x6f357ec0`：写 `[gui+0x3b0]=flag`
    /// 并以 `[gui+0x3ac]` 重调 `SetMultiboard`。
    pub fn multiboard_suppress_display(&mut self, flag: bool) {
        self.hud.multiboard_suppressed = flag;
        self.set_multiboard(self.hud.active_multiboard);
    }

    /// `MultiboardMinimize@0x6f1f11a0 → 0x6f21fb20`：写 `[proxy+0x2c]=flag`；底层帧已建
    /// 则 `flag≠0` 调 `0x6f3c10b0`（`0x1a0387` 最小化）／`flag==0` 调 `0x6f3c0fb0`
    /// （`0x1a0388` 展开）。
    pub fn multiboard_minimize(&mut self, mb: u32, flag: bool) {
        let built = match self.multiboards.get_mut(mb) {
            Some(b) => {
                b.minimized = flag;
                b.frame.is_some()
            }
            None => false,
        };
        if built {
            self.multiboard_frame_event(
                mb,
                if flag {
                    MultiboardFrameEvent::Minimize
                } else {
                    MultiboardFrameEvent::Expand
                },
            );
        }
    }

    /// `0x1a0387`（`0x6f3c10b0`）最小化＝`[mb+0x1b8]=1`、`[proxy+0x2c]=1`、偏好槽
    /// `0x3c=0`；`0x1a0388`（`0x6f3c0fb0`）展开＝双清零、偏好 `0x3c=1`；两者尾调
    /// `0x6f3c0140` 重算布局。MinimizeButton 点击与 `MultiboardMinimize` 共用本核。
    pub fn multiboard_frame_event(&mut self, mb: u32, ev: MultiboardFrameEvent) {
        let minimize = matches!(ev, MultiboardFrameEvent::Minimize);
        if let Some(b) = self.multiboards.get_mut(mb) {
            b.minimized = minimize;
            if let Some(f) = b.frame.as_mut() {
                f.minimized = minimize;
            }
        }
        self.hud.minimized_pref_3c = i32::from(!minimize);
        self.hud.multiboard_frame_events.push((mb, ev));
        self.hud.multiboard_layout_recomputes += 1;
    }

    /// `+0x3ac` 挂载面板的实际可见性＝已显示 ∧ 未压制 ∧ 未被 `[gui+0x1ac]` 阻塞。
    pub fn multiboard_effectively_visible(&self) -> bool {
        match self.hud.active_multiboard {
            Some(mb) => {
                self.multiboards.get(mb).is_some_and(|b| b.displayed)
                    && !self.hud.multiboard_suppressed
                    && !self.hud.multiboard_blocked_1ac
            }
            None => false,
        }
    }

    /// `DestroyMultiboard@0x6f1df6f0`：`CMultiboardWar3::vt+0x5c`（`0x6f20ff40`：卸帧＋
    /// `CAgent::vt+0x5c` 请求登记）。U-QB-8 真字节：帧非空时 `vt+0xd8(1)` 后释放代理，
    /// **不改写 `[proxy+0x28]`**（故此处不动 `displayed`、不调 `SetMultiboard`）。
    pub fn destroy_multiboard(&mut self, mb: u32) {
        if self.hud.active_multiboard == Some(mb) {
            self.hud.active_multiboard = None;
        }
        if let Some(b) = self.multiboards.get_mut(mb) {
            b.destroy_requested = true;
        }
    }
}
