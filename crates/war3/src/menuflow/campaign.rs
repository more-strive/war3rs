//! Campaign 屏（屏 7）运行态桥接（E-0322 C1＋C4，2026-12-02 M21）。
//!
//! 职责：
//! - 装配期从生效 MPQ 链读 `UI\War3Skins.txt` 与 `CampaignFile_V%d` 指向的
//!   `UI\CampaignStrings.txt` / `UI\CampaignStrings_exp.txt` 构建 `CampaignCatalog`；
//! - 按 `FUN_6f2199e0` 初始化 64 位战役存档进度 `CampaignProgress`；
//! - 维护两级视图切换（`FUN_6f2eac70` 战役选择 / `FUN_6f2eb500` 任务选择）、
//!   `FUN_6f2c09e0` 难度回写、`FUN_6f2ce650` 3D 背景模型路径与雾/环境音解析，
//!   以及 `CListBoxWar3` 反向滚动条 `ListScrollState`。

use crate::glue::campaign::{
    build_campaign_select_items, build_mission_select_items, CampaignBackgroundSpec,
    CampaignCatalog, CampaignListItem, CampaignProgress, CampaignViewMode, War3SkinsLookup,
};
use crate::glue::scroll::ListScrollState;

/// 屏 7 战役列表默认可见行槽数（`UI\CampaignStrings*.txt` 注释："putting more than 15 will make a scrollbar appear"）。
pub const CAMPAIGN_LIST_VISIBLE_ROWS: usize = 15;

/// Campaign 屏（屏 7）运行态总成（E-0322 C1＋C4）。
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
        };
        st.show_campaigns();
        // 按 `FUN_6f2ce650` `idx < 0 → ShowScreen` 规则解析初始背景（ShowScreen=0 → 紧凑下标 0）
        st.select_background_for_index(st.progress.show_screen as usize);
        st
    }

    /// `FUN_6f2eac70`：切回战役选择视图并按 bit 63 填充可见战役＋分隔符。
    pub fn show_campaigns(&mut self) {
        self.view_mode = CampaignViewMode::Campaigns;
        self.current_items = build_campaign_select_items(&self.catalog, &self.progress);
        self.scroll
            .sync_window(self.current_items.len(), CAMPAIGN_LIST_VISIBLE_ROWS);
        self.scroll.reset_to_top();
    }

    /// `FUN_6f2eb500(section)` ＋ `FUN_6f2ce650` Background 段：进入指定战役的任务列表，
    /// 同步解析 3D 背景模型路径与雾/环境音参数。
    pub fn enter_campaign(&mut self, section_name: &str) -> bool {
        let Some((header, name, items)) =
            build_mission_select_items(&self.catalog, &mut self.progress, section_name)
        else {
            return false;
        };
        let cidx = self.catalog.find_compact_index(section_name);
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

    /// `FUN_6f2c09e0()`：读取并回写官方战役难度（`DifficultySelect {0,1,2} → {1,2,3}`）。
    pub fn select_difficulty_and_writeback(&mut self, popup_idx: usize) -> u32 {
        self.progress
            .resolve_difficulty_and_writeback(None, popup_idx, 1)
    }

    /// `FUN_6f297b00`：屏 7 战役/任务列表滚轮输入。
    pub fn handle_wheel(&mut self, delta: i32) -> bool {
        self.scroll
            .sync_window(self.current_items.len(), CAMPAIGN_LIST_VISIBLE_ROWS);
        self.scroll.handle_wheel(delta)
    }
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
}
