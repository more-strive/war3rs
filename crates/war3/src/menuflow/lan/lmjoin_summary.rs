//! 屏 8 `CLocalMultiplayerJoin` case 4 选中房间联动（E-0331 增补 C4 消费面；纯数据＝
//! [`crate::glue::lansession::lmjoin_sel_e0331`]）。
//!
//! - [`sync_selection_summary`]：选中变化检测 → 清空四件（`FUN_6f2b15c0`）→ 选中条目落
//!   `GameCreatorValue` 原文／`GameSpeedValue` 串键／`MapInfoPane::SetMapPath`（后缀门）／
//!   `AdvancedOptionsDisplay::SetFlags`（`stat+0x34`，`0x648` 默认旗标隐藏整板）；
//!   `MapInfoPane` 的 200ms 防抖装载由调用方按幕 `tick`；
//! - [`fit_game_creator_text`]：`GameCreatorValue` 的截断省略文本（`FUN_6f2a2540`）。
//!
//! Q8/Q10 门（2026-12-04 LAN-STATSTRING-Q10-W 接线）：statString 解码失败（`stat_decoded=false`）
//! ⇒ 早退保持清空；slots_total `1..=16` 合法门（Q10b）；存档局（`stat+0xa0 & 0x200`，来源=外层
//! GAMEINFO `game_type`）的存档读图支未取证（未决 d）⇒ 不走常图后缀支、`MapInfoPane` 保持清空。

use crate::fdf::tree::FrameTree;
use crate::glue::lansession::lmjoin_sel_e0331::{
    cstr_capped, fit_text_ellipsis, map_path_accepted, GAME_CREATOR_DST_CAP, STAT_CREATOR_CAP,
    STAT_MAP_PATH_CAP,
};
use crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS;

use super::{game_speed_key, LanJoinState};

/// case 4 体（`0x6f2dbd00`）：选中下标较上次联动变化时执行，返回是否发生联动。
///
/// 清选中（`selected_game = None`，对应条目被移除后的 case 9 清空体）只清不填；无选中条目
/// （下标越界）同；statString 解码失败同（Q8 早退支）。
pub fn sync_selection_summary(lj: &mut LanJoinState, now_ms: u32) -> bool {
    if lj.selection_synced == lj.selected_game {
        return false;
    }
    lj.selection_synced = lj.selected_game;
    // 清空体 `FUN_6f2b15c0`：MapInfoPane::Clear + AdvOptDisplay 隐藏（SetFlags 默认旗标同效）+
    // GameCreatorValue/GameSpeedValue 置空。
    lj.map_info.clear();
    lj.game_creator.clear();
    lj.game_speed_key = None;
    lj.adv_display_flags = ADV_OPT_DEFAULT_FLAGS;
    let Some(g) = lj.selected_game.and_then(|i| lj.games.get(i)) else {
        return true;
    };
    // Q8：`FUN_6f283400` 解码失败 ⇒ 早退，四件保持清空。
    if !g.stat_decoded {
        return true;
    }
    // Q10b：GameInfoBlock `slots_total` 过 `1..=16` 合法门，否则解码体早退（同清空）。
    if !(1..=16).contains(&g.max_players) {
        return true;
    }
    lj.game_creator = cstr_capped(&g.host_name, STAT_CREATOR_CAP).to_string();
    lj.game_speed_key = Some(game_speed_key(g.speed));
    // Q8b：`stat+0xa0 & 0x200`（存档局，来源=外层 GAMEINFO `game_type`）走存档读图支——
    // 未取证（未决 d）不落，常图后缀支被跳过，`MapInfoPane` 保持清空。
    if g.game_type & 0x200 == 0 {
        let path = cstr_capped(&g.map_path, STAT_MAP_PATH_CAP);
        if map_path_accepted(path, true) {
            lj.map_info.set_map_path(path, now_ms);
        }
    }
    // Q8c：`AdvancedOptionsDisplay::SetFlags(stat+0x34)`（`0x648` 隐藏，否则显示并填 7 值帧）。
    lj.adv_display_flags = g.adv_flags;
    true
}

/// `GameCreatorValue` 文本（`FUN_6f2a2540(房主名, font, 值帧宽−标签文本宽, 字高, buf, 0x10)`，无格式串）。
///
/// - 值帧宽＝`GameCreatorValue` 布局矩形宽（FDF `Width 0.271875`）；标签文本宽＝`GameCreatorLabel`
///   文本键展开后的估测宽（`CTextFrame` 自适应文本尺寸的内置估测口径：ASCII `0.55×字高`、宽字符
///   `1.0×字高`）；单码点宽同口径——原版为真字形宽（`FUN_6f17fa90`；内环
///   `0x6f0db5c0` 已由 E-0334 事实⑦ C8 闭合，逐式在
///   [`crate::render::frameui::fit_e0334`]——本函数估测为外层承载近似，真字体
///   三元组适配器接线点沿留，见 [`fit_text_ellipsis`] 档注）。
/// - `creator` 为空＝已清空（返回空串）。
#[cfg_attr(not(feature = "fontraster"), allow(dead_code))]
/// 旧形单轴包装（lib 面已走 `fit_game_creator_text_xy`；测试锚仍在用）。
#[allow(dead_code)]
pub(in crate::menuflow) fn fit_game_creator_text(
    tree: &FrameTree,
    creator: &str,
    value_rect_px: [f32; 4],
    ui_scale: f32,
    resolve_key: &dyn Fn(&str) -> String,
) -> String {
    fit_game_creator_text_xy(
        tree,
        creator,
        value_rect_px,
        crate::fdf::layout::UiScale::uniform(ui_scale),
        resolve_key,
    )
}

#[cfg_attr(not(feature = "fontraster"), allow(dead_code))]
pub(in crate::menuflow) fn fit_game_creator_text_xy(
    tree: &FrameTree,
    creator: &str,
    value_rect_px: [f32; 4],
    ui_scale: crate::fdf::layout::UiScale,
    resolve_key: &dyn Fn(&str) -> String,
) -> String {
    use crate::render::frameui::widgets::{
        default_text_extent_ui, node_str_prop, text_font_height_ui,
    };

    if creator.is_empty() {
        return String::new();
    }
    let label = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some("GameCreatorLabel"));
    // 正方形像素字形：像素高按 `scale.y`，折回 UI 水平宽需乘 `scale.y / scale.x`（4:3 下恒 1.0）。
    let aspect = if ui_scale.x > 0.0 {
        ui_scale.y / ui_scale.x
    } else {
        1.0
    };
    let (font_h, label_w_ui) = match label {
        Some(n) => {
            let text = node_str_prop(n, "Text")
                .map(resolve_key)
                .unwrap_or_default();
            (
                text_font_height_ui(n),
                default_text_extent_ui(n, Some(&text))[0].unwrap_or(0.0) * aspect,
            )
        }
        None => (0.015, 0.0),
    };
    let value_w_ui = (value_rect_px[2] - value_rect_px[0]) / ui_scale.x;
    let advance = |ch: char| {
        let base = if ch.is_ascii() { font_h * 0.55 } else { font_h };
        base * aspect
    };
    fit_text_ellipsis(
        creator,
        value_w_ui - label_w_ui,
        GAME_CREATOR_DST_CAP,
        &advance,
    )
}

#[cfg(test)]
mod tests {
    use super::super::tests::{assemble_lan_test_menu, click_test_control, test_corpus_ready};
    use super::*;
    use crate::menuflow::lan::subscreen::MAP_INFO_PANE;
    use crate::menuflow::lan::LanGameEntry;
    use crate::render::frameui::{layout_px_rects_with_widgets, WidgetRenderOverlay};

    /// E-0331 增补 C4 接线面：屏 8 选中房间 → 清空体后填四件 → 200ms 防抖装载 → 地图信息子屏；
    /// `GameCreatorValue` 截断省略文本；`AdvancedOptionsDisplay::SetFlags` 按 `stat+0x34` 显隐
    /// （Q8c/Q10a：默认 `0x648` 隐藏、非默认显示并填 7 值帧、切换房间读到新数据）。
    #[test]
    fn t_lmjoin_selection_summary_wired_on_screen8() {
        if !test_corpus_ready() {
            println!("SKIP t_lmjoin_selection_summary_wired_on_screen8: corpus missing");
            return;
        }
        let mut m = assemble_lan_test_menu();
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        assert_eq!(m.rt.mgr.current, Some(8));
        let adv_inst = |m: &crate::menuflow::runtime::MenuRuntime| {
            m.lan_join
                .as_ref()
                .unwrap()
                .subscreens
                .get(crate::menuflow::lan::subscreen::ADV_OPTIONS_DISPLAY)
                .expect("屏 8 AdvancedOptionsDisplay 子屏")
                .is_visible(crate::menuflow::lan::subscreen::ADV_OPTIONS_DISPLAY)
        };
        {
            let lj = m.lan_join.as_mut().unwrap();
            // 条目 0：默认旗标 0x648（隐藏整板）。
            lj.games.push(LanGameEntry {
                game_name: "G".to_string(),
                host_name: "Thrall".to_string(),
                map_path: "Maps\\Download\\TestMap.w3x".to_string(),
                speed: 2,
                adv_flags: crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS,
                game_type: 1,
                stat_decoded: true,
                current_players: 1,
                max_players: 2,
            });
            // 条目 1：非默认旗标（TeamsTogether 关）＋有效 `.w3m` 路径。
            lj.games.push(LanGameEntry {
                game_name: "G2".to_string(),
                host_name: "Jaina".to_string(),
                map_path: "Maps\\(2)BootyBay.w3m".to_string(),
                speed: 0,
                adv_flags: crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS & !0x40,
                game_type: 1,
                stat_decoded: true,
                current_players: 1,
                max_players: 4,
            });
            // 条目 2：statString 解码失败（Q8 早退支）。
            lj.games.push(LanGameEntry {
                game_name: "G3".to_string(),
                host_name: "Broken".to_string(),
                map_path: "Maps\\x.w3m".to_string(),
                speed: 1,
                adv_flags: 0x40,
                game_type: 1,
                stat_decoded: false,
                current_players: 1,
                max_players: 2,
            });
            lj.selected_game = Some(0);
        }
        // 第一拍：落选中联动（只置防抖路径，不装载）。
        m.pump_case_timers(0.0);
        {
            let lj = m.lan_join.as_ref().unwrap();
            assert_eq!(lj.game_creator, "Thrall");
            assert_eq!(lj.game_speed_key, Some("FAST"));
            assert!(lj.map_info.dirty, "第一拍应只置防抖路径");
            assert!(lj.map_info.display.is_none());
            assert_eq!(
                lj.adv_display_flags,
                crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS,
                "默认旗标条目：SetFlags(0x648) 输入"
            );
        }
        assert!(!adv_inst(&m), "默认旗标 ⇒ 高级选项整板隐藏（Q6 门）");
        // 第二拍（过 200ms）：装载——本机无该图 ⇒ `LoadMapInfo` 回退快照（裸文件名）。
        m.pump_case_timers(1.0);
        m.refresh();
        let suggested =
            m.lan_error_strings[crate::glue::mapinfo::UNKNOWNMAP_SUGGESTEDPLAYERS].clone();
        let desc = m.lan_error_strings[crate::glue::mapinfo::UNKNOWNMAP_DESCRIPTION].clone();
        let lj = m.lan_join.as_ref().unwrap();
        assert_eq!(
            lj.map_info
                .display
                .as_ref()
                .map(|d| (d.map_name.as_str(), d.is_fallback)),
            Some(("TestMap", true))
        );
        let inst = lj
            .subscreens
            .get(MAP_INFO_PANE)
            .expect("屏 8 MapInfoPane 子屏");
        assert_eq!(inst.text_of("MapNameValue"), "TestMap");
        assert_eq!(inst.text_of("SuggestedPlayersValue"), suggested);
        assert_eq!(inst.text_of("MapDescValue"), desc);
        // 回退支：体首早退 ⇒ 两图标隐藏、不定位顶行。
        assert!(!inst.is_visible("MaxPlayersIcon") && !inst.is_visible("AuthIcon"));

        // 切到条目 1（非默认旗标）：整板显示，TeamsTogetherValue=NO、其余按位表展开；
        // 地图信息子屏随选中读到新数据。
        m.lan_join.as_mut().unwrap().selected_game = Some(1);
        m.pump_case_timers(2.0);
        m.refresh();
        {
            let lj = m.lan_join.as_ref().unwrap();
            assert_eq!(lj.game_creator, "Jaina");
            assert_eq!(lj.game_speed_key, Some("SLOW"));
            assert_eq!(
                lj.adv_display_flags,
                crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS & !0x40
            );
            assert!(lj.map_info.display.is_some(), "换选后地图信息读到新数据");
        }
        assert!(adv_inst(&m), "非默认旗标 ⇒ 整板显示");
        {
            let adv = m
                .lan_join
                .as_ref()
                .unwrap()
                .subscreens
                .get(crate::menuflow::lan::subscreen::ADV_OPTIONS_DISPLAY)
                .unwrap();
            let yes = &m.lan_error_strings["YES"];
            let no = &m.lan_error_strings["NO"];
            assert_eq!(adv.text_of("LockTeamsValue"), yes);
            assert_eq!(adv.text_of("TeamsTogetherValue"), no);
        }

        // 切到条目 2（解码失败）：Q8 早退支 ⇒ 四件保持清空（整板回隐藏）。
        m.lan_join.as_mut().unwrap().selected_game = Some(2);
        m.pump_case_timers(3.0);
        m.refresh();
        {
            let lj = m.lan_join.as_ref().unwrap();
            assert_eq!(lj.game_creator, "", "解码失败 ⇒ 房主名保持清空");
            assert_eq!(lj.game_speed_key, None, "解码失败 ⇒ 速度保持清空");
            assert!(lj.map_info.display.is_none(), "解码失败 ⇒ 地图信息保持清空");
            assert_eq!(
                lj.adv_display_flags,
                crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS
            );
        }
        assert!(!adv_inst(&m), "解码失败 ⇒ 整板隐藏（清空体态）");

        // `GameCreatorValue`：可用宽＝值帧宽 0.271875 − 标签文本宽（"游戏创建者：" 6 宽字符 × 0.013）。
        let slot = m.slots[8].as_ref().unwrap();
        let ov = WidgetRenderOverlay {
            enable_adaptive_text: true,
            ..Default::default()
        };
        let rects = layout_px_rects_with_widgets(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            m.host,
            m.ui_scale(),
            &ov,
        );
        let vr = super::super::find_rect_by_name(&m.rt.mgr.arena, &rects, "GameCreatorValue")
            .expect("GameCreatorValue 布局矩形");
        let strings = &m.lan_error_strings;
        let fit = |s: &str| {
            fit_game_creator_text(&slot.tree, s, vr, m.ui_scale(), &|k: &str| {
                strings.get(k).cloned().unwrap_or_else(|| k.to_string())
            })
        };
        assert_eq!(fit(""), "");
        assert_eq!(fit("Thrall"), "Thrall");
        assert_eq!(
            fit("LongNameIs15char"),
            "LongNameIs15cha",
            "原样拷贝支受 16B 上限"
        );
        // 28 个 ASCII 码点（每 0.013×0.55）放得下 27 个 ≥ cap ⇒ 钳 15 字节，再退位三轮（每轮恰裁
        // 1 码点——`FUN_6f050190` 先查 dst[esi]；2026-12-15 勘正，旧「每轮 2 码点」作废）
        // ⇒ 12 码点＋省略号。
        assert_eq!(
            fit("abcdefghijklmnopqrstuvwxyzab"),
            "abcdefghijkl...",
            "截断支：cap 钳＋退位环＋省略号"
        );

        // 清选中：只清不填（case 9 清空体语义；idx=-1 不触发 case 4 填充支，Q10c）。
        m.lan_join.as_mut().unwrap().selected_game = None;
        m.pump_case_timers(4.0);
        m.refresh();
        let lj = m.lan_join.as_ref().unwrap();
        assert_eq!(lj.game_creator, "");
        assert_eq!(lj.game_speed_key, None);
        assert!(lj.map_info.display.is_none());
        assert!(!adv_inst(&m), "清选中 ⇒ 整板保持隐藏");
        assert_eq!(
            lj.subscreens
                .get(MAP_INFO_PANE)
                .unwrap()
                .text_of("MapNameValue"),
            ""
        );
    }
}
