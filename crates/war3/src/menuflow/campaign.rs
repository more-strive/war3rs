//! Campaign 屏（屏 7）运行态桥接（E-0322 C1＋C4，2026-12-02 M21）。
//!
//! 职责：
//! - 装配期从生效 MPQ 链读 `UI\War3Skins.txt` 与 `CampaignFile_V%d` 指向的
//!   `UI\CampaignStrings.txt` / `UI\CampaignStrings_exp.txt` 构建 `CampaignCatalog`；
//! - 按 `FUN_6f2199e0` 初始化 64 位战役存档进度 `CampaignProgress`；
//! - 维护两级视图切换（`FUN_6f2eac70` 战役选择 / `FUN_6f2eb500` 任务选择）、
//!   `FUN_6f2c09e0` 难度回写、`FUN_6f2ce650` 3D 背景模型路径与雾/环境音解析，
//!   以及 `CListBoxWar3` 反向滚动条 `ListScrollState`。

use std::collections::BTreeMap;

use crate::fdf::cframe::FrameArena;
use crate::glue::campaign::{
    build_campaign_select_items, build_custom_campaign_mission_items, build_mission_select_items,
    custom_campaign_progress_key, CampaignBackgroundSpec, CampaignCatalog, CampaignListItem,
    CampaignProgress, CampaignViewMode, CustomCampaignProgressEntry, War3SkinsLookup,
    ITEM_TYPE_CINEMATIC, ITEM_TYPE_MISSION_MAP, NETERROR_NOCAMPAIGNSELECTED_KEY,
};
use crate::glue::evtrt::{
    ActionEvent, CampaignScenarioBranch, CampaignScenarioPending, CAMPAIGN_ENTRY_ARM_DELAY_SECS,
    FN_CAMPAIGN_ENTRY_FOLLOWUP,
};
use crate::glue::scroll::ListScrollState;
use crate::glue::w3f::{parse_w3f_bytes, W3fHeader};
use crate::menuflow::maplist::SkirmishMapListState;
use crate::menuflow::runtime::MenuRuntime;
use crate::render::frameui::SLOT9_GUARD_VISIBLE_MASK;

/// 屏 7 战役列表默认可见行槽数（`UI\CampaignStrings*.txt` 注释："putting more than 15 will make a scrollbar appear"）。
pub const CAMPAIGN_LIST_VISIBLE_ROWS: usize = 15;

/// 屏 7 场景装载待接请求（case `0x13` 非返回支产物——媒体/地图后端缺席的
/// 显式待接状态承载；实际播放/地图运行沿留，E-0191 适用范围注记）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignLoadRequest {
    /// 装载域（E-0191 事实②：`1`=地图任务 [`ITEM_TYPE_MISSION_MAP`；
    /// `FUN_6f2afa40`→`FUN_6f2d86a0` 族]，`3`=Cinematic 装载三连
    /// [`ITEM_TYPE_CINEMATIC`；`FUN_6f2a2010/6f2a1ec0/6f2a2130`]）。
    pub kind: u32,
    /// 节读资源路径（`"OpenCinematic"`/`"Mission0"` 值）。
    pub path: String,
    /// `FUN_6f2c09e0()` 难度回写返回值（`1`=NORMAL/`2`=HARD/`3`）。
    pub difficulty: u32,
}

/// Campaign 屏（屏 7）运行态总成（E-0322 C1＋C4 ＋ E-0329 C2 自定义战役模式）。
#[derive(Debug, Clone)]
pub struct CampaignRuntimeState {
    pub version: u32,
    pub skins: War3SkinsLookup,
    pub catalog: CampaignCatalog,
    pub progress: CampaignProgress,
    pub view_mode: CampaignViewMode,
    pub current_header: String,
    pub current_name: String,
    pub current_items: Vec<CampaignListItem>,
    pub selected_campaign_idx: Option<usize>,
    pub active_background_model: Option<String>,
    pub active_background_spec: Option<CampaignBackgroundSpec>,
    pub scroll: ListScrollState,
    /// 当前进入的自定义战役 `.w3n` 路径（对应 `DAT_6fbe5388`；`None` = 官方战役模式；E-0329 C2）。
    pub custom_campaign_path: Option<String>,
    /// 自定义战役 64 位进度表，键为 `"%s_%s"`（`profile_name + "_" + w3n_stem`；E-0329 C2）。
    pub custom_progress: BTreeMap<String, CustomCampaignProgressEntry>,
    /// `MissionSelectFrame (+0x3e4)` 可见态（`true` 时显任务帧隐战役帧，`false` 反之；E-0329 C2）。
    pub mission_select_visible: bool,
    /// 自定义战役 OK 最近一次报错键（空选=`NETERROR_NOCAMPAIGNSELECTED`；便于审计）。
    pub last_error_key: Option<&'static str>,
    /// OpenCinematic 装载待接请求（case `0x13` 非返回 OpenCinematic 支产物；媒体后端沿留）。
    pub pending_cinematic_load: Option<CampaignLoadRequest>,
    /// Mission0 任务装载待接请求（case `0x13` 非返回 Mission0 支产物；地图后端沿留）。
    pub pending_mission_load: Option<CampaignLoadRequest>,
    /// [`apply_scenario_branches`] 消费水位线（`rt.log` 下标；幂等重入防重放）。
    scenario_applied_log_len: usize,
}

impl CampaignRuntimeState {
    /// 从已读出的 `UI\War3Skins.txt` 与 `CampaignFile_V%d` 文本构造屏 7 运行态。
    pub fn from_mpq_texts(
        skins_txt: &str,
        campaign_txt: &str,
        version: u32,
        player_name: impl Into<String>,
    ) -> Self {
        let skins = War3SkinsLookup::parse(skins_txt);
        let catalog = CampaignCatalog::parse(campaign_txt);
        let progress = CampaignProgress::new_for_profile(player_name, version, &catalog);
        let mut st = Self {
            version,
            skins,
            catalog,
            progress,
            view_mode: CampaignViewMode::Campaigns,
            current_header: String::new(),
            current_name: String::new(),
            current_items: Vec::new(),
            selected_campaign_idx: None,
            active_background_model: None,
            active_background_spec: None,
            scroll: ListScrollState::new(),
            custom_campaign_path: None,
            custom_progress: BTreeMap::new(),
            mission_select_visible: false,
            last_error_key: None,
            pending_cinematic_load: None,
            pending_mission_load: None,
            scenario_applied_log_len: 0,
        };
        st.show_campaigns();
        // 按 `FUN_6f2ce650` `idx < 0 → ShowScreen` 规则解析初始背景（ShowScreen=0 → 紧凑下标 0）
        st.select_background_for_index(st.progress.show_screen as usize);
        st
    }

    /// `FUN_6f2eac70`：切回官方战役选择视图并按 bit 63 填充可见战役＋分隔符。
    pub fn show_campaigns(&mut self) {
        self.custom_campaign_path = None;
        self.mission_select_visible = false;
        self.view_mode = CampaignViewMode::Campaigns;
        self.current_items = build_campaign_select_items(&self.catalog, &self.progress);
        self.scroll
            .sync_window(self.current_items.len(), CAMPAIGN_LIST_VISIBLE_ROWS);
        self.scroll.reset_to_top();
    }

    /// `FUN_6f2eb500(section)` ＋ `FUN_6f2ce650` Background 段：进入指定官方战役的任务列表，
    /// 同步解析 3D 背景模型路径与雾/环境音参数。
    pub fn enter_campaign(&mut self, section_name: &str) -> bool {
        let Some((header, name, items)) =
            build_mission_select_items(&self.catalog, &mut self.progress, section_name)
        else {
            return false;
        };
        let cidx = self.catalog.find_compact_index(section_name);
        self.custom_campaign_path = None;
        self.mission_select_visible = true;
        self.selected_campaign_idx = Some(cidx);
        self.view_mode = CampaignViewMode::Missions(section_name.to_string());
        self.current_header = header;
        self.current_name = name;
        self.current_items = items;
        self.scroll
            .sync_window(self.current_items.len(), CAMPAIGN_LIST_VISIBLE_ROWS);
        self.scroll.reset_to_top();
        self.select_background_for_index(cidx);
        true
    }

    /// `FUN_6f2d9fd0` ＋ `FUN_6f2eae90(&DAT_6fbe5388)`：进入自定义战役 `.w3n` 的屏 7 任务列表（E-0329 C2）。
    ///
    /// - 按 `"%s_%s"`（`profile_name + "_" + w3n_stem`）查/建 64 位进度，同步 `save_count` 与 `difficulty`；
    /// - 置 `Name = w3f.name`、`Header = ""`；
    /// - 按 `unlocked || (visible & 1) != 0` 从 `w3f.buttons` 构造 `type = 1` 任务项；
    /// - 置 `mission_select_visible = true`（隐藏 `CampaignSelectFrame`，显示 `MissionSelectFrame`）。
    pub fn enter_custom_campaign(
        &mut self,
        w3n_path: &str,
        w3f: &W3fHeader,
        difficulty: u32,
    ) -> String {
        let key = custom_campaign_progress_key(&self.progress.player_name, w3n_path);
        let entry = self.custom_progress.entry(key.clone()).or_default();
        entry.save_count = w3f.save_count;
        entry.difficulty = difficulty;
        let items = build_custom_campaign_mission_items(w3f, entry);

        self.custom_campaign_path = Some(w3n_path.to_string());
        self.selected_campaign_idx = None;
        self.view_mode = CampaignViewMode::Missions(w3n_path.to_string());
        self.current_name = w3f.name.clone();
        self.current_header.clear();
        self.current_items = items;
        self.mission_select_visible = true;
        self.last_error_key = None;
        self.scroll
            .sync_window(self.current_items.len(), CAMPAIGN_LIST_VISIBLE_ROWS);
        self.scroll.reset_to_top();
        if !w3f.bg_model_path.is_empty() {
            self.active_background_model = Some(w3f.bg_model_path.clone());
        }
        key
    }

    /// 离开自定义战役模式（回退至屏 6/4 后清理路径）。
    pub fn leave_custom_campaign(&mut self) {
        self.custom_campaign_path = None;
        self.mission_select_visible = false;
    }

    /// 同步屏 7 `CampaignSelectFrame (+0x3e0)` 与 `MissionSelectFrame (+0x3e4)` 可见位（E-0329 C2）。
    pub fn sync_campaign_frame_visibility(
        &self,
        arena: &mut FrameArena,
        root: crate::fdf::cframe::FrameId,
    ) {
        let pairs = [
            ("CampaignSelectFrame", !self.mission_select_visible),
            ("MissionSelectFrame", self.mission_select_visible),
        ];
        for (name, visible) in pairs {
            if let Some(fid) = SkirmishMapListState::find_descendant_by_name(arena, root, name) {
                let body = arena.body_mut(fid);
                if visible {
                    body.flags_c &= !SLOT9_GUARD_VISIBLE_MASK;
                } else {
                    body.flags_c |= 1;
                }
            }
        }
    }

    /// `FUN_6f2ce650` Background 段：按紧凑战役下标解析 `"%s_V%d"` 3D 背景模型路径与雾参数。
    pub fn select_background_for_index(&mut self, compact_idx: usize) {
        self.active_background_model = self
            .catalog
            .resolve_background_model(compact_idx, self.version, &self.skins)
            .map(str::to_string);
        self.active_background_spec = self
            .catalog
            .campaigns
            .get(compact_idx)
            .map(|c| c.background.clone());
    }

    /// `FUN_6f2c09e0()`：读取并回写官方战役难度（`DifficultySelect {0,1,2} → {1,2,3}`），
    /// 或在自定义战役模式下返回当前自定义战役条目难度。
    pub fn select_difficulty_and_writeback(&mut self, popup_idx: usize) -> u32 {
        let custom_diff = self
            .custom_campaign_path
            .as_deref()
            .map(|p| custom_campaign_progress_key(&self.progress.player_name, p))
            .and_then(|k| self.custom_progress.get(&k).map(|e| e.difficulty))
            .unwrap_or(1);
        self.progress.resolve_difficulty_and_writeback(
            self.custom_campaign_path.as_deref(),
            popup_idx,
            custom_diff,
        )
    }

    /// `FUN_6f297b00`：屏 7 战役/任务列表滚轮输入。
    pub fn handle_wheel(&mut self, delta: i32) -> bool {
        self.scroll
            .sync_window(self.current_items.len(), CAMPAIGN_LIST_VISIBLE_ROWS);
        self.scroll.handle_wheel(delta)
    }

    /// case `0x13` 非返回域门读数快照（E-0191×E-0322 显式输入——供
    /// [`EventRuntime::campaign_scenario_pending`]；消费侧写后重建刷新）。
    ///
    /// - `mode`＝`glue+0x3d8` 驻留值；门咨询域 `idx = mode.max(0)`（−2 域外
    ///   双门整段跳过，快照位仅背景支 ShowScreen 域消费，读 0 无副作用）；
    /// - `custom_w3f_parsed`＝自定义入场解析成功旗（入场泵在 `.w3f` 解析
    ///   失败时早退不进场 ⇒ 在场=已过 `FUN_6f76dd60` 门）；
    /// - `mission_load_ok`＝`FUN_6f2afa40` 结局显式输入（地图后端缺席缺省
    ///   `true`；U4 沿留）；
    /// - `difficulty_select_idx`＝DifficultySelect 读数（屏 7 控件态未建模，
    ///   显式输入缺省 0=NORMAL 域；E-0322 事实②）。
    pub fn scenario_pending(
        &self,
        mode: i32,
        difficulty_select_idx: usize,
        mission_load_ok: bool,
    ) -> CampaignScenarioPending {
        let idx = mode.max(0) as usize;
        CampaignScenarioPending {
            mode,
            open_cine_present: self.catalog.has_open_cinematic(idx),
            open_cine_played: self.progress.is_open_cinematic_played(idx),
            mission0_autostart: self.progress.is_mission0_autostart(idx),
            custom_w3f_parsed: self.custom_campaign_path.is_some(),
            mission_load_ok,
            open_cine_path: self
                .catalog
                .campaigns
                .get(idx)
                .and_then(|c| c.open_cinematic.as_ref())
                .map(|e| e.path.clone()),
            mission0_path: self
                .catalog
                .campaigns
                .get(idx)
                .and_then(|c| c.missions.iter().find(|m| m.mission_index == 0))
                .map(|m| m.path.clone()),
            difficulty_select_idx,
        }
    }

    /// 单支消费（在库写序直译；返回审计行）。`mode`＝+0x3d8 驻留值（进度位
    /// 咨询下标源）；`popup_idx`＝快照 DifficultySelect 读数。
    fn apply_scenario_branch(
        &mut self,
        mode: i32,
        branch: &CampaignScenarioBranch,
        popup_idx: usize,
    ) -> String {
        match branch {
            CampaignScenarioBranch::OpenCinematic { path } => {
                // raw 支序：FUN_6f2c09e0()（难度回写）→节读→装载三连→bit60 置位。
                let difficulty = self.select_difficulty_and_writeback(popup_idx);
                let idx = mode.max(0) as usize;
                self.progress.set_open_cinematic_played(idx, true);
                self.pending_cinematic_load = Some(CampaignLoadRequest {
                    kind: ITEM_TYPE_CINEMATIC,
                    path: path.clone().unwrap_or_default(),
                    difficulty,
                });
                format!(
                    "CAMPAIGN-SCEN-OPENCINEMATIC idx={idx} path={:?} diff={difficulty} bit60=1 (E-0191 FUN_6f22ba00(idx,1)；装载三连待接)",
                    self.pending_cinematic_load.as_ref().map(|r| r.path.as_str())
                )
            }
            CampaignScenarioBranch::Mission0 { path, load_ok } => {
                // raw 支序：|=0xffff（分派侧已执行）→bit59 清→节读→难度回写→任务装载。
                let idx = mode.max(0) as usize;
                self.progress.set_mission0_autostart(idx, false);
                let difficulty = self.select_difficulty_and_writeback(popup_idx);
                let path = path.clone().unwrap_or_default();
                if path.is_empty() {
                    // 节键缺席/空串：引擎 `FUN_6f18afb0("Mission0",…)` 读空 →
                    // `FUN_6f2afa40` 空串路（弹窗族形状级沿留，E-0147/E-0191）
                    // ——不建装载请求。
                    return format!(
                        "CAMPAIGN-SCEN-MISSION0 idx={idx} path=<空> diff={difficulty} bit59=0 (E-0191 空串路：弹窗族形状级沿留；无装载请求)"
                    );
                }
                if !*load_ok {
                    // 装载结局失败（`FUN_6f2afa40` 返 0——弹窗 0x200＋|=0xffff＋
                    // FUN_6f2e2690 再布防＝分派侧已承载，E-0147）——请求不成立。
                    return format!(
                        "CAMPAIGN-SCEN-MISSION0 idx={idx} path={path:?} diff={difficulty} bit59=0 load_fail (E-0147 失败路：弹窗族形状级沿留；无装载请求)"
                    );
                }
                self.pending_mission_load = Some(CampaignLoadRequest {
                    kind: ITEM_TYPE_MISSION_MAP,
                    path,
                    difficulty,
                });
                format!(
                    "CAMPAIGN-SCEN-MISSION0 idx={idx} path={:?} diff={difficulty} bit59=0 (E-0191 FUN_6f22b540(idx,0)＋FUN_6f2afa40 待接)",
                    self.pending_mission_load.as_ref().map(|r| r.path.as_str())
                )
            }
            CampaignScenarioBranch::Background {
                background_idx,
                custom,
            } => {
                // raw 背景支：官方 idx≥0 直用／idx<0=ShowScreen 域（FUN_6f215030）；
                // −3 自定义保持 w3f 背景（入场已置 active_background_model）。
                if *custom {
                    let model = self.active_background_model.clone();
                    format!(
                        "CAMPAIGN-SCEN-BACKGROUND custom=+0x404=-3 model={model:?} (E-0191 .w3f 域；雾/环境音应用沿留 face J)"
                    )
                } else {
                    match background_idx {
                        Some(idx) => {
                            self.select_background_for_index(*idx);
                            format!(
                                "CAMPAIGN-SCEN-BACKGROUND idx={idx} model={:?} (E-0191 \"%s_V%d\"；雾门 style>=0 应用沿留 face J)",
                                self.active_background_model.as_deref()
                            )
                        }
                        None => {
                            let ss = self.progress.show_screen as usize;
                            self.select_background_for_index(ss);
                            format!(
                                "CAMPAIGN-SCEN-BACKGROUND idx<0→ShowScreen={ss} model={:?} (E-0191 FUN_6f215030 域)",
                                self.active_background_model.as_deref()
                            )
                        }
                    }
                }
            }
        }
    }
}

/// 屏 6 `CustomCampaign` OK 路由、屏 7 入场跟进布防与帧显隐同步泵
/// （E-0329 C2：`FUN_6f2d9fd0` ＋ `FUN_6f2eae90`；E-0149④：入场边沿
/// `ScreenSwitched{to:7}`→`FUN_6f2e2690` else 形布防）。
///
/// 返回 `true` 表示本批内发生了切屏或场景装载消费。
pub(super) fn pump_sp_closure_screens(menu: &mut MenuRuntime, since: usize) -> bool {
    let dispatched: Vec<(u8, u32)> = menu.rt.log[since..]
        .iter()
        .filter_map(|e| match e {
            ActionEvent::Dispatched {
                screen: s @ (6 | 7),
                case,
            } => Some((*s, *case)),
            _ => None,
        })
        .collect();
    // 屏 7 入场边沿（ActionEvent 通道：SP 案 case0x1a 直切族等）→入场跟进
    // 布防（待决域缺席/−1/−3=不布防——U1 值域未证不猜）。
    let entered_7 = menu.rt.log[since..]
        .iter()
        .any(|e| matches!(e, ActionEvent::ScreenSwitched { to: 7, .. }));
    let mut switched = false;
    if entered_7 && campaign_entry_followup_arm(menu) {
        switched = true;
    }
    for (screen, case) in dispatched {
        if screen == 6 && case == 0 {
            let sel_path = menu.custom_campaign_list.as_ref().and_then(|cc| {
                if !cc.browser.has_valid_map_selection() {
                    return None;
                }
                cc.selected_map_path()
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
            });
            let Some(w3n_path) = sel_path else {
                // `FUN_6f2d9fd0`：仅选中路径为空或无选中时弹 `NETERROR_NOCAMPAIGNSELECTED`
                if let Some(crt) = menu.campaign_rt.as_mut() {
                    crt.last_error_key = Some(NETERROR_NOCAMPAIGNSELECTED_KEY);
                }
                menu.show_lan_error(NETERROR_NOCAMPAIGNSELECTED_KEY, Some(6));
                continue;
            };
            let loaded = menu.custom_campaign_list.as_ref().and_then(|cc| {
                let raw = (cc.w3f_loader)(&w3n_path)?;
                let w3f = parse_w3f_bytes(&raw, 2)?;
                let diff = cc
                    .custom_campaign_info
                    .as_ref()
                    .and_then(|i| {
                        if i.show_difficulty_panel {
                            i.difficulty_select_idx.map(|d| d as u32)
                        } else {
                            Some(1)
                        }
                    })
                    .unwrap_or(1);
                Some((w3f, diff))
            });
            // `FUN_6f76dd60` 读 `.w3f` 失败时直接返 0（不弹无选中报错弹窗，不切屏）
            let Some((w3f, diff)) = loaded else {
                continue;
            };
            menu.rt.mgr.set_custom_campaign_path(Some(&w3n_path));
            let key = menu
                .campaign_rt
                .as_mut()
                .map(|crt| crt.enter_custom_campaign(&w3n_path, &w3f, diff));
            if let (Some(crt), Some(r7)) = (
                menu.campaign_rt.as_ref(),
                menu.slots.get(7).and_then(|s| s.as_ref()).map(|s| s.root),
            ) {
                crt.sync_campaign_frame_visibility(&mut menu.rt.mgr.arena, r7);
            }
            println!(
                "CUSTOM-CAMPAIGN-OK path={w3n_path} key={key:?} diff={diff} -> screen=7 (E-0329 C2 FUN_6f2d9fd0/6f2eae90)"
            );
            // E-0329：FUN_6f2e5d40 写 DAT_6fb69018=-3（自定义入场 mode 写站）
            // ——屏 7 入场跟进（FUN_6f2e2690）−3 分支不布防 0x13（U2 布防站沿留）。
            if let Some(crt) = menu.campaign_rt.as_ref() {
                menu.rt.campaign_scenario_pending = Some(crt.scenario_pending(-3, 0, true));
            }
            menu.switch_with_audio(7, "custom-campaign-ok-6f2d9fd0");
            switched = true;
        }
    }
    // case 0x13 非返回支消费（进度写/待接请求——水位线幂等）。
    if apply_scenario_branches(menu) {
        switched = true;
    }
    switched
}

/// 屏 7 入场跟进布防（E-0149 事实④ `FUN_6f2e2690` else 形）：待决域在场 ∧
/// `mode∉{-1,-3}` 时 arm tag `0x13` @`0.001s`（`0x3a83126f`；同 (7,0x13)
/// 拆旧替换=FUN_6f7c0420 形）。−1=BackButton 延迟路自有布防（媒体+0.2s）、
/// −3=入场跟进不布防（E-0149 三分支），两域外分支不在此臂。
///
/// 返回 `true`＝已布防。`mode==-1`/待决域缺席（如首入屏 7 的
/// `DAT_6fb69018` 值域未证，U1）＝不布防不拆旧。
pub(crate) fn campaign_entry_followup_arm(menu: &mut MenuRuntime) -> bool {
    let armed_mode = match menu.rt.campaign_scenario_pending.as_ref() {
        Some(p) if p.mode != -1 && p.mode != -3 => p.mode,
        _ => return false,
    };
    let now = menu.rt.timer_clock_secs;
    let armed = menu.rt.arm_case_timer(
        7,
        0x13,
        FN_CAMPAIGN_ENTRY_FOLLOWUP,
        CAMPAIGN_ENTRY_ARM_DELAY_SECS,
        now,
    );
    if armed {
        println!(
            "CAMPAIGN-ENTRY-FOLLOWUP mode={armed_mode} arm tag0x13 @{}s (E-0149④ FUN_6f2e2690 else 形 0x3a83126f)",
            CAMPAIGN_ENTRY_ARM_DELAY_SECS
        );
    }
    armed
}

/// case `0x13` 非返回支消费（C-CAMP013-1 契约——进度位/难度回写/背景选站/
/// 待接装载请求按在库写序应用；水位线幂等，可从 [`pump_sp_closure_screens`]
/// 泵路径或测试直调）。返回 `true`＝本批消费了至少一条支。
pub(crate) fn apply_scenario_branches(menu: &mut MenuRuntime) -> bool {
    let from = menu
        .campaign_rt
        .as_ref()
        .map(|c| c.scenario_applied_log_len);
    let Some(mut watermark) = from else {
        return false;
    };
    if watermark > menu.rt.log.len() {
        watermark = menu.rt.log.len();
    }
    // 先克隆待消费支（避免持 log 借用跨可变段）。
    let mut todo: Vec<(i32, CampaignScenarioBranch, usize)> = Vec::new();
    for e in &menu.rt.log[watermark..] {
        if let ActionEvent::CampaignScenarioLoad { mode, branch } = e {
            let popup_idx = menu
                .rt
                .campaign_scenario_pending
                .as_ref()
                .map(|p| p.difficulty_select_idx)
                .unwrap_or(0);
            todo.push((*mode, branch.clone(), popup_idx));
        }
    }
    if todo.is_empty() {
        return false;
    }
    let new_watermark = menu.rt.log.len();
    let mut applied = false;
    for (mode, branch, popup_idx) in todo {
        let Some(crt) = menu.campaign_rt.as_mut() else {
            break;
        };
        let line = crt.apply_scenario_branch(mode, &branch, popup_idx);
        println!("{line}");
        applied = true;
    }
    // 消费后重建门读数快照（位面已变——下一到期门读数刷新；写站语境不变）。
    if let (Some(crt), Some(pending)) = (
        menu.campaign_rt.as_ref(),
        menu.rt.campaign_scenario_pending.as_ref(),
    ) {
        let refreshed = crt.scenario_pending(
            pending.mode,
            pending.difficulty_select_idx,
            pending.mission_load_ok,
        );
        menu.rt.campaign_scenario_pending = Some(refreshed);
    }
    if let Some(crt) = menu.campaign_rt.as_mut() {
        crt.scenario_applied_log_len = new_watermark;
    }
    applied
}

#[cfg(test)]
mod tests;
