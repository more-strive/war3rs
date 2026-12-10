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
mod tests {
    use std::path::Path;

    use crate::menuflow::assemble::assemble;
    use crate::menuflow::mouse::feed_wheel;
    use crate::menuflow::{MenuConfig, PrefsStoreKind};

    #[test]
    fn menuflow_assemble_wires_campaign_rt_and_feed_wheel() {
        let gamedir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("testdata")
            .join("WarcraftIIIFrozenThrone");
        if !gamedir.join("Game.dll").is_file() {
            return;
        }
        let cfg = MenuConfig {
            datadir: Some(gamedir.to_string_lossy().into_owned()),
            headless: true,
            prefs_store: PrefsStoreKind::Memory,
            boot_screen: Some(2),
            ..Default::default()
        };
        let mut m = assemble(&cfg).expect("assemble menu");
        let crt = m.campaign_rt.as_ref().expect("campaign_rt assembled");
        assert_eq!(crt.catalog.campaigns.len(), 4);
        assert_eq!(
            crt.active_background_model.as_deref(),
            Some(r"UI\Glues\SinglePlayer\NightElf_Exp\NightElf_Exp.mdl")
        );

        // 屏 5 注入 30 项后经 feed_wheel 下滚 1 步
        m.rt.mgr.current = Some(5);
        if let Some(ml) = m.map_list.as_mut() {
            ml.set_scan(Box::new(|_| {
                Ok((0..30).map(|i| (format!("M{i:02}.w3x"), false)).collect())
            }));
            ml.browser.load_dir(r"Maps\Test", &*ml.scan);
            ml.loaded = true;
        }
        feed_wheel(&mut m, 400, -120);
        assert_eq!(m.map_list.as_ref().unwrap().first_visible, 1);
    }

    #[test]
    fn menuflow_custom_campaign_ok_enters_screen7_and_cancel_forks() {
        let gamedir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("testdata")
            .join("WarcraftIIIFrozenThrone");
        if !gamedir.join("Game.dll").is_file() {
            return;
        }
        let cfg = MenuConfig {
            datadir: Some(gamedir.to_string_lossy().into_owned()),
            headless: true,
            prefs_store: PrefsStoreKind::Memory,
            boot_screen: Some(6),
            ..Default::default()
        };
        let mut m = assemble(&cfg).expect("assemble screen 6");
        assert_eq!(m.rt.mgr.current, Some(6));

        // 1) 空选点 OK → 留屏 6，弹 NETERROR_NOCAMPAIGNSELECTED
        if let Some(cc) = m.custom_campaign_list.as_mut() {
            cc.set_scan(Box::new(|_| Ok(Vec::new())));
            cc.load_from_root();
        }
        let since = m.rt.log.len();
        m.rt.dispatch_case(6, 0, 1);
        m.pump_batch(Some(6), since);
        assert_eq!(m.rt.mgr.current, Some(6));
        assert_eq!(
            m.campaign_rt.as_ref().and_then(|c| c.last_error_key),
            Some(crate::glue::campaign::NETERROR_NOCAMPAIGNSELECTED_KEY)
        );
        assert!(m.dialog_visible());
        let _ = m.rt.mgr.close_war3_dialog(1, 0);

        // 2) 选中合成 .w3n（3 按钮：btn0 可见，btn1 预解锁，btn2 锁定）点 OK → 屏 7
        let mut w3f_raw = Vec::new();
        w3f_raw.extend_from_slice(&1u32.to_le_bytes());
        w3f_raw.extend_from_slice(&9u32.to_le_bytes());
        w3f_raw.extend_from_slice(&6059u32.to_le_bytes());
        w3f_raw.extend_from_slice(b"Exodus of the Horde\0Normal\0Blizzard\0Desc\0");
        w3f_raw.extend_from_slice(&1u32.to_le_bytes());
        w3f_raw.extend_from_slice(&0i32.to_le_bytes());
        w3f_raw.extend_from_slice(b"CustomBg.mdx\0\0");
        w3f_raw.extend_from_slice(&0i32.to_le_bytes());
        w3f_raw.extend_from_slice(b"\0");
        w3f_raw.extend_from_slice(&0i32.to_le_bytes());
        w3f_raw.extend_from_slice(&0.0f32.to_le_bytes());
        w3f_raw.extend_from_slice(&1000.0f32.to_le_bytes());
        w3f_raw.extend_from_slice(&0.1f32.to_le_bytes());
        w3f_raw.extend_from_slice(&0u32.to_le_bytes());
        w3f_raw.extend_from_slice(&0i32.to_le_bytes());
        w3f_raw.extend_from_slice(&3i32.to_le_bytes());
        w3f_raw.extend_from_slice(&1u32.to_le_bytes());
        w3f_raw.extend_from_slice(b"Prologue\0Chasing Visions\0Orc01.w3x\0");
        w3f_raw.extend_from_slice(&0u32.to_le_bytes());
        w3f_raw.extend_from_slice(b"Chapter One\0Departures\0Orc02.w3x\0");
        w3f_raw.extend_from_slice(&0u32.to_le_bytes());
        w3f_raw.extend_from_slice(b"Chapter Two\0Locked\0Orc03.w3x\0");
        w3f_raw.extend_from_slice(&0i32.to_le_bytes());

        if let Some(crt) = m.campaign_rt.as_mut() {
            let key = crate::glue::campaign::custom_campaign_progress_key(
                &crt.progress.player_name,
                "Campaigns\\Demo.w3n",
            );
            let mut pe = crate::glue::campaign::CustomCampaignProgressEntry::default();
            pe.set_button_unlocked(1, true);
            crt.custom_progress.insert(key, pe);
        }
        if let Some(cc) = m.custom_campaign_list.as_mut() {
            cc.set_scan(Box::new(|_| Ok(vec![("Demo.w3n".to_string(), false)])));
            cc.set_w3f_loader(Box::new(move |_| Some(w3f_raw.clone())));
            cc.load_from_root();
            let _ = cc.browser.select_row(0, &mut m.rt.prefs);
            cc.on_selection_changed(100);
        }
        let since2 = m.rt.log.len();
        m.rt.dispatch_case(6, 0, 1);
        m.pump_batch(Some(6), since2);
        assert_eq!(m.rt.mgr.current, Some(7));
        assert_eq!(
            m.rt.mgr.custom_campaign_sentinel,
            Some(crate::glue::campaign::CUSTOM_CAMPAIGN_SENTINEL)
        );
        let crt = m.campaign_rt.as_ref().expect("campaign_rt");
        assert_eq!(crt.current_name, "Exodus of the Horde");
        assert!(crt.current_header.is_empty());
        assert!(crt.mission_select_visible);
        assert_eq!(crt.current_items.len(), 2);

        // 3) 屏 7 Cancel (case 0x15)：自定义战役返屏 6；清空后官方战役返屏 4
        m.rt.mgr.route_case(7, 0x15).expect("cancel custom");
        assert_eq!(m.rt.mgr.current, Some(6));
        m.rt.mgr.switch_screen(7).expect("to screen 7");
        m.rt.mgr.clear_custom_campaign_path();
        m.rt.mgr.route_case(7, 0x15).expect("cancel official");
        assert_eq!(m.rt.mgr.current, Some(4));
    }

    // ── case 0x13 非返回场景装载分派（E-0191 C-CAMP013-1，2026-12-10 本窗）──

    use super::CampaignRuntimeState;
    use crate::glue::evtrt::{ActionEvent, CampaignScenarioBranch, CampaignScenarioPending};

    /// TFT 语料节形态参考（Q1-E3/E1 实读）：紧凑下标 0=NightElf（有
    /// OpenCinematic）、2=Undead（无 OpenCinematic 有 EndCinematic）。
    fn pending_of(crt: &CampaignRuntimeState, mode: i32, load_ok: bool) -> CampaignScenarioPending {
        crt.scenario_pending(mode, 0, load_ok)
    }

    /// V4/V7/V8 门序真值表（纯函数，零语料依赖）。
    #[test]
    fn scenario_branch_resolution_gate_order() {
        // 两门同命中 → OpenCinematic 优先且终局（raw goto END）。
        let p = CampaignScenarioPending {
            mode: 0,
            open_cine_present: true,
            open_cine_played: false,
            mission0_autostart: true,
            custom_w3f_parsed: false,
            mission_load_ok: true,
            open_cine_path: Some("a.mdl".into()),
            mission0_path: Some("m.w3x".into()),
            difficulty_select_idx: 0,
        };
        assert_eq!(
            p.resolve_branches(),
            vec![CampaignScenarioBranch::OpenCinematic {
                path: Some("a.mdl".into())
            }]
        );
        // 已播 bit60 → 落到 Mission0。
        let played = CampaignScenarioPending {
            open_cine_played: true,
            ..p.clone()
        };
        assert_eq!(
            played.resolve_branches(),
            vec![CampaignScenarioBranch::Mission0 {
                path: Some("m.w3x".into()),
                load_ok: true
            }]
        );
        // Mission0 装载失败（FUN_6f2afa40 返 0）→ 落穿背景支（raw 不跳转）。
        let failed = CampaignScenarioPending {
            mission_load_ok: false,
            ..played.clone()
        };
        assert_eq!(
            failed.resolve_branches(),
            vec![
                CampaignScenarioBranch::Mission0 {
                    path: Some("m.w3x".into()),
                    load_ok: false
                },
                CampaignScenarioBranch::Background {
                    background_idx: Some(0),
                    custom: false
                }
            ]
        );
        // 门域外（−2）：双门整段跳过 → 背景支 ShowScreen 域。
        let m2 = CampaignScenarioPending {
            mode: -2,
            ..failed.clone()
        };
        assert_eq!(
            m2.resolve_branches(),
            vec![CampaignScenarioBranch::Background {
                background_idx: None,
                custom: false
            }]
        );
        // −3 解析失败门 → 空支（装配跳过）。
        let m3fail = CampaignScenarioPending {
            mode: -3,
            custom_w3f_parsed: false,
            ..failed.clone()
        };
        assert!(m3fail.resolve_branches().is_empty());
        // −3 解析成功 → 自定义背景支。
        let m3ok = CampaignScenarioPending {
            custom_w3f_parsed: true,
            ..m3fail.clone()
        };
        assert_eq!(
            m3ok.resolve_branches(),
            vec![CampaignScenarioBranch::Background {
                background_idx: None,
                custom: true
            }]
        );
    }

    /// V2/V3/V5/V6/V9/V10 语料全链：实际 `dispatch_case(7,0x13)` 入口断言
    /// 资源请求与状态变化（到期→支序 OpenCinematic→Mission0→背景→ShowScreen 域）。
    #[test]
    fn campaign_scenario_load_dispatch_full_chain() {
        let gamedir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("testdata")
            .join("WarcraftIIIFrozenThrone");
        if !gamedir.join("Game.dll").is_file() {
            return;
        }
        let cfg = MenuConfig {
            datadir: Some(gamedir.to_string_lossy().into_owned()),
            headless: true,
            prefs_store: PrefsStoreKind::Memory,
            boot_screen: Some(2),
            ..Default::default()
        };
        let mut m = assemble(&cfg).expect("assemble menu");
        m.rt.mgr.switch_screen(7).expect("to screen 7");
        m.rt.set_timer_clock(10.0);

        // 快照（mode=0 NightElf）：新档初值 bit60=0/bit59=1（E-0322 Q1-E6）。
        let fresh = m.campaign_rt.as_ref().expect("campaign_rt");
        let p0 = pending_of(fresh, 0, true);
        assert!(!p0.open_cine_played, "新档 bit60=0");
        assert!(p0.mission0_autostart, "新档 bit59=1");
        assert!(p0.open_cine_present, "TFT NightElf 在节（Q1-E3 ne=(1,0)）");
        m.rt.campaign_scenario_pending = Some(p0);

        // V2 到期①：OpenCinematic 支（实际 case 0x13 入口）。
        m.rt.dispatch_case(7, 0x13, 0);
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::CampaignScenarioLoad {
                    mode: 0,
                    branch: CampaignScenarioBranch::OpenCinematic { path: Some(_) }
                }
            )),
            "V2：开场未播放门→OpenCinematic 装载请求"
        );
        assert!(
            !m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::CampaignScenarioLoad {
                    mode: 0,
                    branch: CampaignScenarioBranch::Mission0 { .. }
                }
            )),
            "V4：两门同命中时 Mission0 门不再咨询（raw goto END）"
        );
        assert!(super::apply_scenario_branches(&mut m), "V2 消费");
        let crt = m.campaign_rt.as_ref().expect("campaign_rt");
        assert!(
            crt.progress.is_open_cinematic_played(0),
            "V2 写序：bit60 置位（FUN_6f22ba00(idx,1)）"
        );
        assert_eq!(crt.progress.difficulty, 1, "难度回写 select_idx 0→NORMAL");
        let cine = crt.pending_cinematic_load.clone().expect("cinematic 请求");
        assert_eq!(cine.kind, crate::glue::campaign::ITEM_TYPE_CINEMATIC);
        assert_eq!(
            cine.path, "IntroX",
            "NightElf OpenCinematic 节值（e0322 探针钉值）"
        );

        // V3 到期②：bit60 已置 → Mission0 支（难度读数 1→HARD 显变）。
        let played = m
            .campaign_rt
            .as_ref()
            .expect("campaign_rt")
            .scenario_pending(0, 1, true);
        assert!(played.open_cine_played, "快照刷新面：bit60=1");
        m.rt.campaign_scenario_pending = Some(played);
        m.rt.dispatch_case(7, 0x13, 0);
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::CampaignScenarioLoad {
                    mode: 0,
                    branch: CampaignScenarioBranch::Mission0 { load_ok: true, .. }
                }
            )),
            "V3：bit59→Mission0 自动启动请求"
        );
        assert!(
            m.rt.mgr.leave_flag & 0xffff == 0xffff,
            "V3 分派侧：离场旗 |=0xffff（DAT_6fb662e8 全清镜像）"
        );
        assert!(super::apply_scenario_branches(&mut m));
        let crt = m.campaign_rt.as_ref().expect("campaign_rt");
        assert!(
            !crt.progress.is_mission0_autostart(0),
            "V3 写序：bit59 清（FUN_6f22b540(idx,0)）"
        );
        assert_eq!(crt.progress.difficulty, 2, "V3 难度回写 select_idx 1→HARD");
        let mission = crt.pending_mission_load.clone().expect("mission 请求");
        assert_eq!(mission.kind, crate::glue::campaign::ITEM_TYPE_MISSION_MAP);
        assert_eq!(mission.difficulty, 2);

        // V5 到期③：两门均不命中 → 背景回落 + (7,0x14) 媒体缺席停摆臂（U5）。
        m.rt.dispatch_case(7, 0x13, 0);
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::CampaignScenarioLoad {
                    mode: 0,
                    branch: CampaignScenarioBranch::Background {
                        background_idx: Some(0),
                        custom: false
                    }
                }
            )),
            "V5：两门均不命中→背景支 idx=mode"
        );
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::TimerMediaAbsent {
                    screen: 7,
                    tag: 0x14,
                    ..
                }
            )),
            "V5：arm tag0x14 媒体未登记→FUN_6f7c0480 停摆臂（U5 沿留）"
        );
        assert!(super::apply_scenario_branches(&mut m));
        assert_eq!(
            m.campaign_rt
                .as_ref()
                .unwrap()
                .active_background_model
                .as_deref(),
            Some(r"UI\Glues\SinglePlayer\NightElf_Exp\NightElf_Exp.mdl"),
            "V5：背景模型按目录解析（\"%s_V%d\"）"
        );

        // V9 重复到期支序收口：①②③=OpenCinematic→Mission0→Background（位面状态机）。
        let scen: Vec<_> =
            m.rt.log
                .iter()
                .filter_map(|e| match e {
                    ActionEvent::CampaignScenarioLoad { mode: 0, branch } => Some(branch.clone()),
                    _ => None,
                })
                .collect();
        assert_eq!(scen.len(), 3, "三次到期三支");
        assert!(matches!(
            scen[0],
            CampaignScenarioBranch::OpenCinematic { .. }
        ));
        assert!(matches!(scen[1], CampaignScenarioBranch::Mission0 { .. }));
        assert!(matches!(scen[2], CampaignScenarioBranch::Background { .. }));

        // V6 mode=−2：门域外 → ShowScreen 域背景（FUN_6f215030）。
        let m2 = m
            .campaign_rt
            .as_ref()
            .unwrap()
            .scenario_pending(-2, 0, true);
        m.rt.campaign_scenario_pending = Some(m2);
        m.rt.dispatch_case(7, 0x13, 0);
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::CampaignScenarioLoad {
                    mode: -2,
                    branch: CampaignScenarioBranch::Background {
                        background_idx: None,
                        ..
                    }
                }
            )),
            "V6：−2 门域外→背景支 ShowScreen 域"
        );
        assert!(super::apply_scenario_branches(&mut m));
        assert_eq!(
            m.campaign_rt
                .as_ref()
                .unwrap()
                .active_background_model
                .as_deref(),
            Some(r"UI\Glues\SinglePlayer\NightElf_Exp\NightElf_Exp.mdl"),
            "V6：ShowScreen=0 → 紧凑下标 0 背景"
        );

        // V7 Mission0 装载失败落穿：Undead（idx2 无 OpenCinematic）+bit59=1+load_ok=false
        // → 同批 Mission0+Background 两条、0x14 布防恰一次。
        m.campaign_rt.as_mut().unwrap().pending_mission_load = None;
        let crt = m.campaign_rt.as_mut().unwrap();
        crt.progress.set_mission0_autostart(2, true);
        let m2 = crt.scenario_pending(2, 0, false);
        assert!(
            !m2.open_cine_present,
            "Undead 无 OpenCinematic（Q1-E3 ud=(0,1)）"
        );
        m.rt.campaign_scenario_pending = Some(m2);
        m.rt.dispatch_case(7, 0x13, 0);
        let tail: Vec<_> =
            m.rt.log
                .iter()
                .rev()
                .take_while(|e| !matches!(e, ActionEvent::Dispatched { .. }))
                .filter_map(|e| match e {
                    ActionEvent::CampaignScenarioLoad { mode: 2, branch } => Some(branch.clone()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
        assert_eq!(tail.len(), 2, "V7：落穿同批两支");
        assert!(matches!(
            tail[0],
            CampaignScenarioBranch::Mission0 { load_ok: false, .. }
        ));
        assert!(matches!(
            tail[1],
            CampaignScenarioBranch::Background {
                background_idx: Some(2),
                custom: false
            }
        ));
        assert!(super::apply_scenario_branches(&mut m));
        assert!(
            !m.campaign_rt
                .as_ref()
                .unwrap()
                .progress
                .is_mission0_autostart(2),
            "V7：bit59 仍清（失败不回滚位面——raw 先清后装）"
        );
        assert!(
            m.campaign_rt
                .as_ref()
                .unwrap()
                .pending_mission_load
                .is_none(),
            "V7：load_ok=false 不建装载请求（落穿背景）"
        );
    }

    /// V8/V10：入场跟进布防（E-0149④ 0.001s）→真实 `pump_case_timers` 到期
    /// →实际 case 0x13 入口；−1/−3/缺席不布防（U1/U2 承载）。
    #[test]
    fn campaign_entry_followup_arm_and_real_expiry() {
        let gamedir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("testdata")
            .join("WarcraftIIIFrozenThrone");
        if !gamedir.join("Game.dll").is_file() {
            return;
        }
        let cfg = MenuConfig {
            datadir: Some(gamedir.to_string_lossy().into_owned()),
            headless: true,
            prefs_store: PrefsStoreKind::Memory,
            boot_screen: Some(2),
            ..Default::default()
        };
        let mut m = assemble(&cfg).expect("assemble menu");
        m.rt.set_timer_clock(5.0);
        // 缺席（U1 首入值域未证）＝不布防。
        assert!(!super::campaign_entry_followup_arm(&mut m));
        // −1（BackButton 延迟路自有布防）＝此臂不布防。
        if let Some(crt) = m.campaign_rt.as_ref() {
            m.rt.campaign_scenario_pending = Some(crt.scenario_pending(-1, 0, true));
        }
        assert!(!super::campaign_entry_followup_arm(&mut m));
        // −3（入场跟进 −3 分支不布防）＝此臂不布防（U2）。
        if let Some(crt) = m.campaign_rt.as_ref() {
            m.rt.campaign_scenario_pending = Some(crt.scenario_pending(-3, 0, true));
        }
        assert!(!super::campaign_entry_followup_arm(&mut m));
        // mode=0：else 形布防 @0.001s（FUN_6f7c0420 拆旧替换域同 (7,0x13)）。
        if let Some(crt) = m.campaign_rt.as_ref() {
            m.rt.campaign_scenario_pending = Some(crt.scenario_pending(0, 0, true));
        }
        assert!(super::campaign_entry_followup_arm(&mut m));
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::TimerArmed {
                    screen: 7,
                    tag: 0x13,
                    site_va: crate::glue::evtrt::FN_CAMPAIGN_ENTRY_FOLLOWUP,
                    armed_duration,
                    ..
                } if (*armed_duration - 0.001).abs() < 1e-6
            )),
            "V10：入场跟进 arm tag0x13 @0.001s（E-0149④ 0x3a83126f）"
        );
        // 真实到期→实际 case 0x13 入口→OpenCinematic 支→消费。
        assert_eq!(m.pump_case_timers(5.01), 1, "0.001s 后到期回投");
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::TimerExpired {
                    screen: 7,
                    tag: 0x13
                }
            )),
            "V10：tag0x13 墙钟到期（E-0170 泵）"
        );
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::CampaignScenarioLoad {
                    mode: 0,
                    branch: CampaignScenarioBranch::OpenCinematic { .. }
                }
            )),
            "V10：实际 case 0x13 入口→OpenCinematic 支"
        );
        assert!(super::apply_scenario_branches(&mut m));
        assert!(
            m.campaign_rt
                .as_ref()
                .unwrap()
                .progress
                .is_open_cinematic_played(0),
            "V10：状态变化（bit60 置位）"
        );
        assert!(
            m.campaign_rt
                .as_ref()
                .unwrap()
                .pending_cinematic_load
                .is_some(),
            "V10：资源请求待接状态在场"
        );
    }

    /// V1 域保持：无待决域语境的 0x13 到期回落既有路由承载（Recorded 形状）。
    #[test]
    fn campaign_scenario_none_pending_falls_back_to_route() {
        let gamedir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("testdata")
            .join("WarcraftIIIFrozenThrone");
        if !gamedir.join("Game.dll").is_file() {
            return;
        }
        let cfg = MenuConfig {
            datadir: Some(gamedir.to_string_lossy().into_owned()),
            headless: true,
            prefs_store: PrefsStoreKind::Memory,
            boot_screen: Some(2),
            ..Default::default()
        };
        let mut m = assemble(&cfg).expect("assemble menu");
        m.rt.mgr.switch_screen(7).expect("to screen 7");
        m.rt.set_timer_clock(1.0);
        m.rt.campaign_scenario_pending = None;
        let since = m.rt.log.len();
        m.rt.dispatch_case(7, 0x13, 0);
        assert!(
            !m.rt.log[since..]
                .iter()
                .any(|e| matches!(e, ActionEvent::CampaignScenarioLoad { .. })),
            "V1：无待决域不产支"
        );
        assert!(
            m.rt.mgr.log.iter().any(|e| matches!(
                e,
                crate::glue::screenmgr::ScreenEvent::Ext(
                    crate::glue::screenmgr::ExtEvent::CaseRouted {
                        screen: 7,
                        code: 0x13,
                        ..
                    }
                )
            )),
            "V1：回落既有路由承载（CaseRouted 登记形状——0x13 在 case 表，无路由执行行）"
        );
    }
}
