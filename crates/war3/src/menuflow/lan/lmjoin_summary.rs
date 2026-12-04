//! 屏 8 `CLocalMultiplayerJoin` case 4 选中房间联动（E-0331 增补 C4 消费面；纯数据＝
//! [`crate::glue::lansession::lmjoin_sel_e0331`]）。
//!
//! - [`sync_selection_summary`]：选中变化检测 → 清空四件（`FUN_6f2b15c0`）→ 选中条目落
//!   `GameCreatorValue` 原文／`GameSpeedValue` 串键／`MapInfoPane::SetMapPath`（后缀门）；
//!   `MapInfoPane` 的 200ms 防抖装载由调用方按幕 `tick`；
//! - [`fit_game_creator_text`]：`GameCreatorValue` 的截断省略文本（`FUN_6f2a2540`）。
//!
//! **未决**：`AdvancedOptionsDisplay::SetFlags(stat+0x34)` 的旗标源——产品 `glue/w3gs.rs` 的 statString
//! 编解码按 E-0325 增补一读作「首 dword 低 2 位＝速度」，与增补 Q10 真字节（`speed u8` 与
//! `adv_flags u32` 分立）不符；勘正归协议层（本窗白名单外），此前屏 8 高级选项显示保持清空态。
//! 存档局（`stat+0xa0 & 0x200`）读存档取图路径支未取证，不落。

use crate::fdf::tree::FrameTree;
use crate::glue::lansession::lmjoin_sel_e0331::{
    cstr_capped, fit_text_ellipsis, map_path_accepted, GAME_CREATOR_DST_CAP, STAT_CREATOR_CAP,
    STAT_MAP_PATH_CAP,
};

use super::{game_speed_key, LanJoinState, UI_SCALE};

/// case 4 体（`0x6f2dbd00`）：选中下标较上次联动变化时执行，返回是否发生联动。
///
/// 清选中（`selected_game = None`，对应条目被移除后的 case 9 清空体）只清不填；无选中条目
/// （下标越界）同。
pub fn sync_selection_summary(lj: &mut LanJoinState, now_ms: u32) -> bool {
    if lj.selection_synced == lj.selected_game {
        return false;
    }
    lj.selection_synced = lj.selected_game;
    lj.map_info.clear();
    lj.game_creator.clear();
    lj.game_speed_key = None;
    let Some(g) = lj.selected_game.and_then(|i| lj.games.get(i)) else {
        return true;
    };
    lj.game_creator = cstr_capped(&g.host_name, STAT_CREATOR_CAP).to_string();
    lj.game_speed_key = Some(game_speed_key(g.speed));
    let path = cstr_capped(&g.map_path, STAT_MAP_PATH_CAP);
    if map_path_accepted(path, true) {
        lj.map_info.set_map_path(path, now_ms);
    }
    true
}

/// `GameCreatorValue` 文本（`FUN_6f2a2540(房主名, font, 值帧宽−标签文本宽, 字高, buf, 0x10)`，无格式串）。
///
/// - 值帧宽＝`GameCreatorValue` 布局矩形宽（FDF `Width 0.271875`）；标签文本宽＝`GameCreatorLabel`
///   文本键展开后的估测宽（`CTextFrame` 自适应文本尺寸的内置估测口径：ASCII `0.55×字高`、宽字符
///   `1.0×字高`）；单码点宽同口径——原版为真字形宽（`FUN_6f17fa90`，内环未展开，见
///   [`fit_text_ellipsis`] 档注）。
/// - `creator` 为空＝已清空（返回空串）。
#[cfg_attr(not(feature = "fontraster"), allow(dead_code))]
pub(in crate::menuflow) fn fit_game_creator_text(
    tree: &FrameTree,
    creator: &str,
    value_rect_px: [f32; 4],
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
    let (font_h, label_w_ui) = match label {
        Some(n) => {
            let text = node_str_prop(n, "Text")
                .map(resolve_key)
                .unwrap_or_default();
            (
                text_font_height_ui(n),
                default_text_extent_ui(n, Some(&text))[0].unwrap_or(0.0),
            )
        }
        None => (0.015, 0.0),
    };
    let value_w_ui = (value_rect_px[2] - value_rect_px[0]) / UI_SCALE;
    let advance = |ch: char| {
        if ch.is_ascii() {
            font_h * 0.55
        } else {
            font_h
        }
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

    /// E-0331 增补 C4 接线面：屏 8 选中房间 → 清空体后填三件 → 200ms 防抖装载 → 地图信息子屏；
    /// `GameCreatorValue` 截断省略文本。
    #[test]
    fn t_lmjoin_selection_summary_wired_on_screen8() {
        if !test_corpus_ready() {
            println!("SKIP t_lmjoin_selection_summary_wired_on_screen8: corpus missing");
            return;
        }
        let mut m = assemble_lan_test_menu();
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        assert_eq!(m.rt.mgr.current, Some(8));
        {
            let lj = m.lan_join.as_mut().unwrap();
            lj.games.push(LanGameEntry {
                game_name: "G".to_string(),
                host_name: "Thrall".to_string(),
                map_path: "Maps\\Download\\TestMap.w3x".to_string(),
                speed: 2,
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
        }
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
        // 高级选项显示：旗标源未接入（协议层 statString 布局待按 Q10 勘正）⇒ 保持清空态（隐藏）。
        assert!(!lj
            .subscreens
            .get(crate::menuflow::lan::subscreen::ADV_OPTIONS_DISPLAY)
            .unwrap()
            .is_visible(crate::menuflow::lan::subscreen::ADV_OPTIONS_DISPLAY));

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
            UI_SCALE,
            &ov,
        );
        let vr = super::super::find_rect_by_name(&m.rt.mgr.arena, &rects, "GameCreatorValue")
            .expect("GameCreatorValue 布局矩形");
        let strings = &m.lan_error_strings;
        let fit = |s: &str| {
            fit_game_creator_text(&slot.tree, s, vr, &|k: &str| {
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
        // 28 个 ASCII 码点（每 0.013×0.55）放得下 27 个 ≥ cap ⇒ 钳 15 字节，再退位三轮（每轮裁 2 码点）
        // ⇒ 9 码点＋省略号。
        assert_eq!(
            fit("abcdefghijklmnopqrstuvwxyzab"),
            "abcdefghi...",
            "截断支：cap 钳＋退位环＋省略号"
        );

        // 清选中：只清不填（case 9 清空体语义）。
        m.lan_join.as_mut().unwrap().selected_game = None;
        m.pump_case_timers(2.0);
        m.refresh();
        let lj = m.lan_join.as_ref().unwrap();
        assert_eq!(lj.game_creator, "");
        assert_eq!(lj.game_speed_key, None);
        assert!(lj.map_info.display.is_none());
        assert_eq!(
            lj.subscreens
                .get(MAP_INFO_PANE)
                .unwrap()
                .text_of("MapNameValue"),
            ""
        );
    }
}
