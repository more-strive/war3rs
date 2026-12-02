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
    NETERROR_NOCAMPAIGNSELECTED_KEY,
};
use crate::glue::evtrt::ActionEvent;
use crate::glue::scroll::ListScrollState;
use crate::glue::w3f::{parse_w3f_bytes, W3fHeader};
use crate::menuflow::maplist::SkirmishMapListState;
use crate::menuflow::runtime::MenuRuntime;
use crate::render::frameui::SLOT9_GUARD_VISIBLE_MASK;

/// 屏 7 战役列表默认可见行槽数（`UI\CampaignStrings*.txt` 注释："putting more than 15 will make a scrollbar appear"）。
pub const CAMPAIGN_LIST_VISIBLE_ROWS: usize = 15;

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
}

/// 屏 6 `CustomCampaign` OK 路由与屏 7 帧显隐同步泵（E-0329 C2：`FUN_6f2d9fd0` ＋ `FUN_6f2eae90`）。
///
/// 返回 `true` 表示本批内发生了切屏。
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
    let mut switched = false;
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
            menu.switch_with_audio(7, "custom-campaign-ok-6f2d9fd0");
            switched = true;
        }
    }
    switched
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
}
