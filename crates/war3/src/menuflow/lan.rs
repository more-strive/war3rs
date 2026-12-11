//! 局域网四屏界面与交互运行态（`menuflow::lan`，E-0323 C1–C5，2026-12-02）。
//!
//! 职责边界：
//! - **屏 8 `LocalMultiplayerJoin`（[`LanJoinState`]）**：`PlayerNameEditBox`（max 15 字节、偏好 `0x41` 读/写、
//!   聚焦键盘输入与光标渲染）、`GameListContainer` 本地局列表展示/选中、空名与空选局校验键；
//! - **屏 9 `LocalMultiplayerCreate`（[`LanCreateExtras`]）**：`GameSpeedSlider`（0..=2 鼠标点选/拖拽→
//!   `SLOW`/`NORMAL`/`FAST` 实时写 `GameSpeedValue`）与 7 对 `AdvancedOptionsPane` 复选框交互；
//! - **屏 11 `GameChatroom`（[`LanChatroomState`]）**：局名（`"GAMENAME"` 展开）、地图信息与小地图、
//!   房主本地玩家 `TeamSetup` 9B 槽带、`ChatTextArea`＋`ChatEditBox`（max 254 字节、回车 `case 5`
//!   `|CFFFED312%s:|R %s` 回显并清空输入）、`DAT_6fb69028` 退房返回屏号（8 或 10，退房重置 `0x11`）。

use std::collections::BTreeMap;

pub mod advopt_display;
// E-0325 增补三消费刀（2026-12-09 MENU-CHAT-HIST-W）：屏 11 `ChatTextArea` 行框发射。
pub mod chat_area;
pub mod lmjoin_summary;
pub mod mapinfo_pane;
pub mod subscreen;
pub mod teamsetup_ui;
pub use subscreen::LanSubScreens;

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::layout::{LayoutRect, UiScale};
use crate::fdf::tree::FrameTree;
use crate::font::chain::FontHandle;
use crate::font::misc_ui::{
    resolve_chat_font_6f2a1f40, MiscUiConfig, SCREEN11_CHAT_EDITBOX_HEIGHT_UI,
};
use crate::font::screen_root_chain::screen_root_quantized_height_ui;
use crate::font::WAR3SKINS_DFST_PATH;
use crate::glue::lansession::{
    format_chat_line, format_lan_game_name, game_speed_key, sanitize_chat_message,
    CHAT_EDIT_MAX_CHARS, LAN_PLAYER_NAME_MAX_CHARS, LAN_PLAYER_NAME_PREF_ID,
};
use crate::glue::mapinfo::{
    argb_to_rgba_f32, hit_test_row, MapInfoDisplay, MapInfoPaneState, COLOR_ROW_TEXT_FOCUSED_SEL,
    COLOR_ROW_TEXT_NORMAL, COLOR_SEL_HIGHLIGHT_BG,
};
use crate::glue::maplist::ROW_HEIGHT_UI;
use crate::glue::teamsetup::{
    format_team_label, handicap_of_option, race_code_of_option, AdvancedOptionsState, SlotRecord9B,
    ADV_OPT_PAIRS,
};
use crate::glue::textarea::{
    ScrollBarPartKind, ScrollBarSubDef, TextAreaDef, TextAreaState, ATTR_INSET, ATTR_LINE_GAP,
    ATTR_LINE_HEIGHT, ATTR_MAX_LINES, ATTR_SCROLL_BAR, BTN_TOKEN_DEC, BTN_TOKEN_INC,
    BTN_TOKEN_RELEASE,
};
use crate::glue::widgets::{EditBoxState, SliderLayout, SliderState};
use crate::prefs::RuntimePreferences;
use crate::render::frameui::{
    editbox_cursor_color, layout_px_rects_with_widgets_xy, node_f32_prop, node_frame_type,
    node_str_prop, resolve_editbox_font_height_in_tree, slider_thumb_frame_name,
    EditBoxCaretOverlay, EditBoxTextOverlay, MapListRowOverlay, RuntimeText, WidgetRenderOverlay,
};

use super::maplist::SkirmishMapListState;

/// 局域网大厅房间条目（屏 8 `GameListContainer` 列表项）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanGameEntry {
    pub game_name: String,
    pub host_name: String,
    pub map_path: String,
    pub speed: u8,
    /// statString `adv_flags`（`stat+0x34`，与速度分立；E-0331 增补 Q10a）。
    pub adv_flags: u32,
    /// 外层 GAMEINFO `game_type`（bit `0x200`=存档局；`stat+0xa0` 的唯一来源，E-0331 Q10b）。
    pub game_type: u32,
    /// statString 解码成功与否（Q8：失败 ⇒ case 4 早退保持四件清空）。
    pub stat_decoded: bool,
    pub current_players: u32,
    pub max_players: u32,
}

/// 屏 8 `LocalMultiplayerJoin` 交互运行态（E-0323 C2）。
///
/// 不派生 `Clone`：[`Self::subscreens`] 持非 `Clone` 的独立帧池（E-0331 C1）。
#[derive(Debug)]
pub struct LanJoinState {
    /// `PlayerNameEditBox`（`+0x1c4`，max 15 字节，`FUN_6f0b05f0(0xf)`）。
    pub player_name: EditBoxState,
    /// 本地局域网房间列表（`GameListContainer`；真网络时为发现表快照）。
    pub games: Vec<LanGameEntry>,
    /// 发现的房间网络锚点（与 [`Self::games`] 同序对齐；E-0325 增补一 C7）。
    pub discovered_games: Vec<crate::menuflow::lan_net::DiscoveredLanGame>,
    /// 当前选中局下标。
    pub selected_game: Option<usize>,
    /// 房间列表首行偏移。
    pub first_visible: usize,
    /// 最近一次校验失败串键（如 `NETERROR_NOPLAYERNAMESPECIFIED` / `NETERROR_NOGAMESPECIFIED`）。
    pub last_error_key: Option<&'static str>,
    /// 槽 55 三件子屏（`ListBoxWar3`/`MapInfoPane`/`AdvancedOptionsDisplay`；E-0331 事实②）。
    pub subscreens: LanSubScreens,
    /// 选中房间联动的 `CMapInfoPane`（`+0x1d0`）运行态（E-0331 增补 C4：case 4 清空体→`SetMapPath`）。
    pub map_info: MapInfoPaneState,
    /// `GameCreatorValue`（`+0x1d8`）的房主名原文（截断省略体在刷新期按帧宽做；空＝已清空）。
    pub game_creator: String,
    /// `GameSpeedValue`（`+0x1dc`）串键（`SLOW`/`NORMAL`/`FAST`/`UNKNOWN`；`None`＝已清空）。
    pub game_speed_key: Option<&'static str>,
    /// `AdvancedOptionsDisplay::SetFlags`（`0x6f2e7510`）的当前旗标输入（选中房间 `stat+0x34`，
    /// E-0331 增补 Q8c/Q10a；`0x648` 默认旗标＝隐藏整板；清空体同值）。
    pub adv_display_flags: u32,
    /// 已联动过的选中下标（选中变化检测；清选中→保持四件清空）。
    selection_synced: Option<usize>,
}

impl Default for LanJoinState {
    fn default() -> Self {
        let mut player_name = EditBoxState::default();
        player_name.set_max_chars(LAN_PLAYER_NAME_MAX_CHARS);
        // 入屏初始焦点＝TabFocusDefault 环首承载（MENU-FOCUS3-W；E-0325 增补八事实㉙：
        // Default≠0→apply 尾 `FUN_6f09cd80` 环首搬移〔站 0x6f092b1e〕＝「默认」＝环序
        // 置顶；语料 LocalMultiplayerJoin.fdf 唯一 Default 帧＝`GameListPanel/
        // PlayerNameEditBox`〔机械解析对合，menu_focus3_e0325 钉〕＝产品聚焦落点即
        // 声明帧。引擎初始焦点写链＝屏侧装配/广播→槽3 激活臂→`FUN_6f09cca0` 写站
        // `0x6f09cce7`（e0325j D6b）——屏侧广播落点=运行期域沿留，产品按 Default 帧
        // 等价承载；TabFocusCurrent 语料 0 处＝实例化直取通道恒闭）。
        player_name.set_focused(true);
        Self {
            player_name,
            games: Vec::new(),
            discovered_games: Vec::new(),
            selected_game: None,
            first_visible: 0,
            last_error_key: None,
            subscreens: LanSubScreens::default(),
            map_info: MapInfoPaneState::default(),
            game_creator: String::new(),
            game_speed_key: None,
            adv_display_flags: crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS,
            selection_synced: None,
        }
    }
}

impl LanJoinState {
    /// `CLocalMultiplayerJoin::slot55`（`0x6f2be01f..0x6f2be04e`）：从偏好 `0x41`（`userlocal`）装载玩家名。
    pub fn load_from_prefs(&mut self, prefs: &mut RuntimePreferences) {
        if let Some(name) = prefs.read_text(LAN_PLAYER_NAME_PREF_ID) {
            if !name.is_empty() {
                self.player_name.set_text(name);
            }
        }
        // 入屏装载偏好后重置初始焦点＝同一 TabFocusDefault 环首承载（ctor 注记，
        // MENU-FOCUS3-W；`CLocalMultiplayerJoin::slot55` 装载序尾段）。
        self.player_name.set_focused(true);
    }

    /// `FUN_6f2e4350`（`0x6f2e43b3..0x6f2e43c3`）：离开屏 8 时将非空玩家名写回偏好 `0x41`。
    pub fn save_to_prefs(&self, prefs: &mut RuntimePreferences) -> bool {
        let name = self.player_name.text.trim();
        if name.is_empty() {
            return false;
        }
        prefs.write_text(LAN_PLAYER_NAME_PREF_ID, Some(name))
    }

    /// 当前玩家名是否非空（`case 0`/`1`/`2` 准入门）。
    pub fn has_player_name(&self) -> bool {
        !self.player_name.text.is_empty()
    }

    /// 屏 8 左键点击命中处理：`PlayerNameEditBox` 聚焦 / `GameListContainer` 选局。
    /// 返回 `true` 表示事件已消费（不落回主按钮链）；点击其余处＝**零焦点写**返回
    /// `false`（落回注册按钮链；MENU-FOCUS3-W 焦点舞步形）。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_press(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
        x: f32,
        y: f32,
    ) -> bool {
        self.handle_mouse_press_xy(arena, tree, root, host, UiScale::uniform(ui_scale), x, y)
    }

    /// 分轴定标版 [`Self::handle_mouse_press`]。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_press_xy(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        x: f32,
        y: f32,
    ) -> bool {
        let base_ov = WidgetRenderOverlay::adaptive(self.subscreens.text_measurer.map(|h| h.0));
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &base_ov);
        if let Some(eb_rect) = find_rect_by_name(arena, &rects, "PlayerNameEditBox") {
            if point_in_rect(eb_rect, x, y) {
                // 焦点舞步接受支（MENU-FOCUS3-W；E-0244④ 槽14 基座门 `0x6f0bec20`→
                // 焦点移交 `FUN_6f09cca0`→候选槽43 试接 `vt+0xac`；E-0325 增补六事实
                // ㉓＝编辑框族 ctor 无域B bit7 站⇒接受）：`set_focused(true)` 同时承载
                // 槽14 覆写 `0x6f0afa70` 的弹层显隐 `FUN_6f0b0260(1)`＝光标帧显＋闪烁
                // 相位重启。
                self.player_name.set_focused(true);
                self.player_name.cursor = self.player_name.text.len();
                return true;
            }
        }
        if let Some(gl_rect) = find_rect_by_name(arena, &rects, "GameListContainer") {
            if point_in_rect(gl_rect, x, y) {
                // 焦点舞步移交支（MENU-FOCUS3-W；同上证据面）：房间列表＝列表项族
                // （ctor 无域B bit7 站＝普查恰三类外）命中按下＝槽14 基座门→槽43 试接
                // 接受→焦点移交该控件→旧焦点（`PlayerNameEditBox`）槽44 失焦＝
                // `FUN_6f0b0260(0)`。容器带整域承载＝粗模型（行未命中时按容器带承载，
                // 行级/背板舞步分工沿留）；行为＝失焦方向与舞步形对合（R177 前粗模型
                // 注记升级，非行为改动）。
                self.player_name.set_focused(false);
                let row_h = (ROW_HEIGHT_UI * ui_scale.y).max(1.0);
                if let Some(row) =
                    hit_test_row(gl_rect, row_h, self.first_visible, self.games.len(), x, y)
                {
                    self.selected_game = Some(row);
                }
                return true;
            }
        }
        // 舞步形非命中支（MENU-FOCUS3-W；勘正屏 8 空白失焦粗模型＝R177 移交面）：
        // E-0244④ 屏根链——空白处按下＝屏根 CSimpleFrame 槽14 `0x6f0b9b50` rect
        // 自测（无子命中无舞步）／CScreenFrame thunk 族尾跳 fire 重派发，均不变
        // 焦点 ⇒ **零焦点写**（焦点保持）。注册按钮（Create/Load/Join/Cancel，
        // ctor 无 bit7 站＝E-0325 增补六事实㉓）命中支由 `consume_click` 屏 8 支
        // 承载焦点移交（相位近似注记见彼处）。
        false
    }

    /// 键盘字符输入（`PlayerNameEditBox` 聚焦时消费）。
    pub fn handle_char(&mut self, ch: char) -> bool {
        if !self.player_name.focused {
            return false;
        }
        self.player_name.insert_char(ch)
    }

    /// 键盘编辑键（Backspace / Delete / Left / Right / Home / End）。
    pub fn handle_edit_key(&mut self, engine_key: u32) -> bool {
        if !self.player_name.focused {
            return false;
        }
        match engine_key {
            0x202 => self.player_name.backspace(),
            0x209 => self.player_name.delete(),
            0x204 => {
                self.player_name.move_left();
                true
            }
            0x206 => {
                self.player_name.move_right();
                true
            }
            0x20a => {
                self.player_name.move_home();
                true
            }
            0x20b => {
                self.player_name.move_end();
                true
            }
            _ => false,
        }
    }

    /// 构建屏 8 `WidgetRenderOverlay`（光标＋房间列表行叠层）。
    pub fn build_render_overlay(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
    ) -> WidgetRenderOverlay<'static> {
        self.build_render_overlay_xy(arena, tree, root, host, UiScale::uniform(ui_scale))
    }

    /// 分轴定标版 [`Self::build_render_overlay`]。
    pub fn build_render_overlay_xy(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
    ) -> WidgetRenderOverlay<'static> {
        let mut ov = WidgetRenderOverlay::adaptive(self.subscreens.text_measurer.map(|h| h.0));
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &ov);
        let viewport_y = host.c[2] - host.c[0];
        if let Some(r) = find_rect_by_name(arena, &rects, "PlayerNameEditBox") {
            // MENU-EV9 §A（契约 MF-1）：`LocalMultiplayerJoin` 继承 `StandardFrameTemplate`
            // （`MasterFont 0.015`）⇒ `PlayerNameEditBox` 走屏根分支 2 量化回算高
            // （Y=600 `0x3c75c290` / 15px，Y=768 `0x3c733334` / 19px；`EditTextHeight > 0` 压倒）。
            let font_h = resolve_editbox_font_height_in_tree(
                &self.player_name,
                tree,
                "PlayerNameEditBox",
                viewport_y,
            );
            ov.editbox_caret = editbox_caret_overlay_xy(
                &self.player_name,
                "PlayerNameEditBox",
                tree,
                r,
                ui_scale,
                font_h,
            );
            // C10 滚动承载携出面（2026-12-06 M-TEXT-3）：主文字走 runtime 局域网
            // 直发站，本描述供走查光标站滚动位移解析——与直发站同一承载同一测宽
            // 源（E-0334 增补 A 节⑤）；承载 ctor 缺省种子＝工程承载近似（持久槽
            // 缺口登记，editbox.rs 模块注记）。
            ov.editbox_scroll = Some(editbox_text_overlay_scroll_xy(
                &self.player_name,
                r,
                ui_scale,
                font_h,
            ));
        }
        if let Some(gl_rect) = find_rect_by_name(arena, &rects, "GameListContainer") {
            let row_h = (ROW_HEIGHT_UI * ui_scale.y).max(1.0);
            let max_vis = ((gl_rect[3] - gl_rect[1]) / row_h).floor().max(0.0) as usize;
            let sel_bg = argb_to_rgba_f32(COLOR_SEL_HIGHLIGHT_BG);
            for (vis_idx, (idx, g)) in self
                .games
                .iter()
                .enumerate()
                .skip(self.first_visible)
                .take(max_vis)
                .enumerate()
            {
                let y0 = gl_rect[1] + (vis_idx as f32) * row_h;
                let row_px = [gl_rect[0], y0, gl_rect[2], y0 + row_h];
                let selected = self.selected_game == Some(idx);
                ov.map_list_rows.push(MapListRowOverlay {
                    row_px,
                    icon_px: [gl_rect[0], y0, gl_rect[0], y0 + row_h],
                    icon_tex: "",
                    selected,
                    sel_bg_color: sel_bg,
                    text: format!("{} ({})", g.game_name, g.host_name),
                    text_color: argb_to_rgba_f32(if selected {
                        COLOR_ROW_TEXT_FOCUSED_SEL
                    } else {
                        COLOR_ROW_TEXT_NORMAL
                    }),
                    badge: Some(format!("{}/{}", g.current_players, g.max_players)),
                    text_pad_px: None,
                    badge_color: None,
                    text_shadow_delta_px: None,
                    badge_shadow_delta_px: None,
                });
            }
        }
        ov
    }
}

/// 屏 9 `LocalMultiplayerCreate` 附加控件态（`GameSpeedSlider` + 7 对高级选项点击；E-0323 C3）。
///
/// 不派生 `Clone`：[`Self::subscreens`] 持非 `Clone` 的独立帧池（E-0331 C1）。
///
/// 滑条面（LMCREATE-W，2026-12-06；E-0315 事实③＋契约 C3）：[`Self::new`] 取 `CSlider`
/// ctor 缺省，[`Self::apply_fdf_slider`] 读 FDF 属性（屏 9 语料 `0..=2`／步进 `1`／
/// `SliderInitialValue 2`／拇指 `0.016`）；入屏标签＝槽 55 入屏序内的 `FUN_6f2e6440`
/// （E-0331 事实①）。
#[derive(Debug)]
pub struct LanCreateExtras {
    /// `GameSpeedSlider`（值域/步进/初值来自 FDF apply）。
    pub speed_slider: SliderState,
    /// 当前速度档整数值（`0=SLOW / 1=NORMAL / 2=FAST`；键 `UNKNOWN` 时保持前值）。
    pub game_speed: u8,
    /// 当前速度本地化显示文本（`FUN_6f2e6440` 写入 `GameSpeedValue` 的串）。
    pub speed_label: String,
    /// 四键本地化文本表 `[SLOW, NORMAL, FAST, UNKNOWN]`（[`SPEED_KEY_TABLE`] 同序）。
    pub speed_labels: [String; 4],
    /// 滑条拖拽中。
    pub dragging_speed: bool,
    /// 拇指按钮帧沿滑条轴的长度（FDF UI 单位）：`SliderThumbButtonFrame` 指名帧的
    /// `Width`〔垂直取 `Height`〕；缺席回退 [`DEFAULT_THUMB_LEN_UI`]。
    pub thumb_len_ui: f32,
    /// 槽 55 三件子屏（`MapListBox`/`MapInfoPane`/`AdvancedOptionsPane`；E-0331 事实①）。
    pub subscreens: LanSubScreens,
}

/// `FUN_6f2e6440`（屏 9）／`FUN_6f2e6350`（屏 8）共用的四键表（E-0325 ③／E-0331 增补 a）：
/// 下标＝截断后的滑条值 `0/1/2`，其余 → `3`。
pub const SPEED_KEY_TABLE: [&str; 4] = ["SLOW", "NORMAL", "FAST", "UNKNOWN"];

/// 拇指帧宽缺席时的工程缺省（Options 屏 `build_render_overlay` 同值；按钮帧 ctor 缺省宽未取证）。
const DEFAULT_THUMB_LEN_UI: f32 = 0.016;

/// 帧树按名取节点（`FrameTree::nodes` 线性查）。
fn node_of_frame<'a>(
    tree: &'a FrameTree,
    name: Option<&str>,
) -> Option<&'a crate::fdf::tree::Node> {
    let name = name?;
    tree.nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some(name))
}

/// 定义树内 `node` 子树按名找节点（绑定趟 `FUN_6f08cff0` 的 `+0x44` 子链同名匹配形；
/// 增补四事实⑥）。
fn find_child_node_named<'a>(
    tree: &'a FrameTree,
    node: &'a crate::fdf::tree::Node,
    name: &str,
) -> Option<&'a crate::fdf::tree::Node> {
    let mut stack: Vec<_> = node.children.iter().copied().collect();
    while let Some(id) = stack.pop() {
        let Some(n) = tree.node(id) else {
            continue;
        };
        if n.name.as_deref() == Some(name) {
            return Some(n);
        }
        stack.extend(n.children.iter().copied());
    }
    None
}

/// `FUN_6f2e6440` 键表下标：截断滑条值 → `0/1/2`，其余 → `3`（`UNKNOWN`）。
fn speed_key_index(value: f32) -> usize {
    match value.trunc() as i32 {
        0 => 0,
        1 => 1,
        2 => 2,
        _ => 3,
    }
}

impl Default for LanCreateExtras {
    fn default() -> Self {
        Self::new(|k| k.to_string())
    }
}

impl LanCreateExtras {
    pub fn new(resolve_str: impl Fn(&str) -> String) -> Self {
        Self {
            // `CSlider` ctor 缺省（E-0315 事实③）：`+0x1ec=0.0f`／`+0x1f0=1.0f`／
            // `+0x1f4=0.0f`／`+0x1f8=0.01f`／`+0x1e4=0`（水平）＝`SliderState::default()`。
            speed_slider: SliderState::default(),
            game_speed: 0,
            speed_label: resolve_str(SPEED_KEY_TABLE[0]),
            speed_labels: SPEED_KEY_TABLE.map(|k| resolve_str(k)),
            dragging_speed: false,
            thumb_len_ui: DEFAULT_THUMB_LEN_UI,
            subscreens: LanSubScreens::default(),
        }
    }

    /// FDF apply 面（E-0315 契约 C3；`OptionsWidgetsState::assemble` 同式）：读
    /// `GameSpeedSlider` 节点的 `SliderMinValue`/`SliderMaxValue`/`SliderStepSize`/
    /// `SliderInitialValue`/`SliderLayoutVertical` 与 `SliderThumbButtonFrame` 指名帧的
    /// 轴向长度，随后按入屏序刷新标签（E-0331 事实①）。返回是否找到滑条节点。
    pub fn apply_fdf_slider(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
    ) -> bool {
        let Some(sfid) =
            SkirmishMapListState::find_descendant_by_name(arena, root, "GameSpeedSlider")
        else {
            return false;
        };
        let Some(node) = node_of_frame(tree, arena.body(sfid).fdf_name.as_deref()) else {
            return false;
        };
        let st = &mut self.speed_slider;
        if let Some(mn) = node_f32_prop(node, "SliderMinValue") {
            st.min = mn;
        }
        if let Some(mx) = node_f32_prop(node, "SliderMaxValue") {
            st.max = mx;
        }
        if let Some(step) = node_f32_prop(node, "SliderStepSize") {
            st.set_step_size(step);
        }
        if let Some(init) = node_f32_prop(node, "SliderInitialValue") {
            let _ = st.set_value(init, false);
        }
        st.layout = if node
            .properties
            .iter()
            .any(|p| p.name == "SliderLayoutVertical")
        {
            SliderLayout::Vertical
        } else {
            SliderLayout::Horizontal
        };
        let vertical = st.layout == SliderLayout::Vertical;
        self.thumb_len_ui = slider_thumb_frame_name(node)
            .and_then(|tn| node_of_frame(tree, Some(tn)))
            .and_then(|tn| {
                if vertical {
                    tn.layout.height
                } else {
                    tn.layout.width
                }
            })
            .map(|v| v as f32)
            .unwrap_or(DEFAULT_THUMB_LEN_UI);
        self.sync_speed_from_slider();
        true
    }

    /// `FUN_6f2e6440`（E-0325 ③）：截断滑条值查四键表→写标签。入屏站＝槽 55 序内调用
    /// （E-0331 事实①），交互站＝`0x40100064`→`case 4`。
    pub fn sync_speed_from_slider(&mut self) -> &'static str {
        let idx = speed_key_index(self.speed_slider.value);
        if idx < 3 {
            self.game_speed = idx as u8;
        }
        self.speed_label = self.speed_labels[idx].clone();
        SPEED_KEY_TABLE[idx]
    }

    /// 整档设值：`CSlider::SetValue`（`0x6f0ab3b0`，钳 `[min,max]`）→`FUN_6f2e6440` 键表。
    pub fn set_speed(&mut self, speed: u8) -> &'static str {
        let _ = self.speed_slider.set_value(f32::from(speed), false);
        self.sync_speed_from_slider()
    }

    /// 处理屏 9 鼠标左键按下：`GameSpeedSlider` 设值 / `AdvancedOptionsPanel` 5 个复选框与 2 个下拉循环切换。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_press(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
        x: f32,
        y: f32,
        adv_visible: bool,
        adv: &mut AdvancedOptionsState,
    ) -> bool {
        self.handle_mouse_press_xy(
            arena,
            tree,
            root,
            host,
            UiScale::uniform(ui_scale),
            x,
            y,
            adv_visible,
            adv,
        )
    }

    /// 分轴定标版 [`Self::handle_mouse_press`]。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_press_xy(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        x: f32,
        y: f32,
        adv_visible: bool,
        adv: &mut AdvancedOptionsState,
    ) -> bool {
        let base_ov = WidgetRenderOverlay::adaptive(self.subscreens.text_measurer.map(|h| h.0));
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &base_ov);
        if let Some(sr) = find_rect_by_name(arena, &rects, "GameSpeedSlider") {
            if point_in_rect(sr, x, y) {
                self.dragging_speed = true;
                self.update_speed_from_x(sr, x, ui_scale.x);
                return true;
            }
        }
        if adv_visible {
            // E-0331 C3：七对控件在 `AdvancedOptionsPane` 子屏（独立帧池，不在宿主屏树）——
            // 命中域＝子屏布局表平移到屏像素系；对序＝`ADV_OPT_PAIRS`（事实⑥ +0x168+4i/+0x184+4i）。
            let mut hit_pair: Option<usize> = None;
            if let Some(inst) = self.subscreens.get(subscreen::ADV_OPTIONS_PANE) {
                let sub_rects = inst.screen_rects_xy(arena, tree, root, host, ui_scale, &base_ov);
                for (idx, &(_, ctrl_name)) in ADV_OPT_PAIRS.iter().enumerate() {
                    if !adv.pair_enabled[idx] {
                        continue;
                    }
                    if inst
                        .rect_of(&sub_rects, ctrl_name)
                        .is_some_and(|cr| point_in_rect(cr, x, y))
                    {
                        hit_pair = Some(idx);
                        break;
                    }
                }
            }
            if let Some(idx) = hit_pair {
                match idx {
                    0 => adv.lock_teams = !adv.lock_teams,
                    1 => adv.teams_together = !adv.teams_together,
                    2 => adv.adv_shared_control = !adv.adv_shared_control,
                    3 => adv.random_races = !adv.random_races,
                    4 => adv.random_hero = !adv.random_hero,
                    5 => adv.observers_menu = (adv.observers_menu + 1) % 3,
                    6 => adv.map_visibility_menu = (adv.map_visibility_menu + 1) % 4,
                    _ => {}
                }
                println!(
                    "LMCREATE-ADVOPT-TOGGLE pair={idx} ctrl={} flags={:#x} (E-0323 C3 FUN_6f2c1510；E-0331 C3 子屏命中域)",
                    ADV_OPT_PAIRS[idx].1,
                    adv.pack_flags()
                );
                return true;
            }
        }
        false
    }

    /// 鼠标移动拖拽速度滑条。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_move(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
        x: f32,
    ) -> bool {
        self.handle_mouse_move_xy(arena, tree, root, host, UiScale::uniform(ui_scale), x)
    }

    /// 分轴定标版 [`Self::handle_mouse_move`]。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_move_xy(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        x: f32,
    ) -> bool {
        if !self.dragging_speed {
            return false;
        }
        let base_ov = WidgetRenderOverlay::adaptive(self.subscreens.text_measurer.map(|h| h.0));
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &base_ov);
        if let Some(sr) = find_rect_by_name(arena, &rects, "GameSpeedSlider") {
            self.update_speed_from_x(sr, x, ui_scale.x);
            return true;
        }
        false
    }

    pub fn handle_mouse_release(&mut self) -> bool {
        if self.dragging_speed {
            self.dragging_speed = false;
            return true;
        }
        false
    }

    /// `FUN_6f0ab440`（E-0315 事实③；`SliderState::set_value_from_coord` 承载，Options 屏
    /// `update_slider_from_px` 同式）：`coord`＝相对滑条左沿的水平 UI 坐标，轨道长＝
    /// `sliderW−thumbW`——步进量化与钳制后查 `FUN_6f2e6440` 键表。
    fn update_speed_from_x(&mut self, sr: [f32; 4], x: f32, ui_scale_x: f32) {
        let slider_len_ui = (sr[2] - sr[0]) / ui_scale_x;
        let coord_ui = (x - sr[0]) / ui_scale_x;
        self.speed_slider
            .set_value_from_coord(coord_ui, 0.0, slider_len_ui, self.thumb_len_ui);
        let key = self.sync_speed_from_slider();
        println!(
            "LMCREATE-SPEED-CHANGED speed={} key={key} label={} (E-0325 ③ FUN_6f2e6440；E-0315 ③ FUN_6f0ab440)",
            self.game_speed, self.speed_label
        );
    }

    /// 将滑条拇指位置、速度值文本与已勾选高级选项注入屏 9 `WidgetRenderOverlay`。
    ///
    /// - 拇指偏移＝`vt[69] 0x6f0ab140`（E-0315 事实③）：`pos=(sliderW−thumbW)×(value−min)/(max−min)`，
    ///   滑条矩形取拇指偏移注入前的自适应基础布局（Options 屏同式）。
    /// - 速度值文本＝`FUN_6f2e6440` 写 `GameSpeedValue (+0x1d8)`（E-0325 ③）＝`CTextFrame::SetText`
    ///   （E-0275 ④）→ 运行期文本覆写（第 106 轮 M-TEXT-W 承载）：字体/色/对齐/阴影取帧自身
    ///   模板，`valign: None`＝沿用 FDF `FontJustificationV`。
    #[allow(clippy::too_many_arguments)]
    pub fn apply_to_overlay(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
        adv: &AdvancedOptionsState,
        ov: &mut WidgetRenderOverlay<'_>,
    ) {
        self.apply_to_overlay_xy(arena, tree, root, host, UiScale::uniform(ui_scale), adv, ov);
    }

    /// 分轴定标版 [`Self::apply_to_overlay`]。
    #[allow(clippy::too_many_arguments)]
    pub fn apply_to_overlay_xy(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        adv: &AdvancedOptionsState,
        ov: &mut WidgetRenderOverlay<'_>,
    ) {
        if let Some(sfid) =
            SkirmishMapListState::find_descendant_by_name(arena, root, "GameSpeedSlider")
        {
            let measurer = ov.text_measurer;
            let base = WidgetRenderOverlay::adaptive(measurer);
            let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &base);
            if let Some(sr) = find_rect_by_name(arena, &rects, "GameSpeedSlider") {
                let vertical = self.speed_slider.layout == SliderLayout::Vertical;
                let slider_len_ui = if vertical {
                    (sr[3] - sr[1]) / ui_scale.y
                } else {
                    (sr[2] - sr[0]) / ui_scale.x
                };
                let off_ui = self
                    .speed_slider
                    .thumb_offset(slider_len_ui, self.thumb_len_ui);
                ov.slider_thumbs.insert(sfid, (vertical, off_ui));
            }
        }
        if let Some(vfid) =
            SkirmishMapListState::find_descendant_by_name(arena, root, "GameSpeedValue")
        {
            ov.runtime_text.insert(
                vfid,
                RuntimeText {
                    text: self.speed_label.clone(),
                    valign: None,
                },
            );
        }
        for (name, checked) in adv_checks(adv) {
            if checked {
                if let Some(fid) = SkirmishMapListState::find_descendant_by_name(arena, root, name)
                {
                    ov.checked_frames.insert(fid);
                }
            }
        }
    }

    /// E-0331 C3：`AdvancedOptionsPane` 子屏走查的已勾选复选框帧集——句柄取子屏
    /// **独立帧池**（宿主屏树无这些帧，`find_descendant_by_name` 查不到）。
    pub fn adv_checked_frames(
        &self,
        adv: &AdvancedOptionsState,
    ) -> std::collections::HashSet<FrameId> {
        let mut out = std::collections::HashSet::new();
        let Some(inst) = self.subscreens.get(subscreen::ADV_OPTIONS_PANE) else {
            return out;
        };
        for (name, checked) in adv_checks(adv) {
            if checked {
                if let Some(fid) = inst.frame(name) {
                    out.insert(fid);
                }
            }
        }
        out
    }
}

/// 5 个复选框对的 (控件帧名, 勾选态)；序＝`ADV_OPT_PAIRS` 前五对。
fn adv_checks(adv: &AdvancedOptionsState) -> [(&'static str, bool); 5] {
    [
        (ADV_OPT_PAIRS[0].1, adv.lock_teams),
        (ADV_OPT_PAIRS[1].1, adv.teams_together),
        (ADV_OPT_PAIRS[2].1, adv.adv_shared_control),
        (ADV_OPT_PAIRS[3].1, adv.random_races),
        (ADV_OPT_PAIRS[4].1, adv.random_hero),
    ]
}

/// 屏 11 `GameChatroom` 本地房主大厅交互状态（E-0323 C5）。
///
/// 不派生 `Clone`：[`Self::subscreens`] 持非 `Clone` 的独立帧池（E-0331 C1）。
#[derive(Debug)]
pub struct LanChatroomState {
    /// 本局名称（显示在 `GameNameValue`；`"GAMENAME"` 展开）。
    pub game_name: String,
    /// 房主玩家名（来自偏好 `0x41`）。
    pub host_player: String,
    /// 地图/存档相对路径。
    pub map_path: Option<String>,
    /// 地图信息显示快照（在 `MapInfoPaneContainer` 显示）。
    pub map_display: Option<MapInfoDisplay>,
    /// 地图大厅元信息（`.w3i`＋`war3map.wts` 解析：自定义势力/固定玩家/势力名/初始槽位，E-0321 增补 Q2/Q4）。
    pub map_lobby_meta: Option<crate::glue::mapinfo::MapLobbyMeta>,
    /// 屏 11 `MinimapImage` 归档真图/占位源（与屏 9 R126 `MinimapImageSource` 同源）。
    pub minimap_source: super::minimap::MinimapImageSource,
    /// 创房携带的高级选项旗标（`FUN_6f2c1510`）。
    pub adv_flags: u32,
    /// 创房携带的游戏速度（0/1/2）。
    pub game_speed: u8,
    /// 退房返回目标屏枚举（`DAT_6fb69028`：LMCreate/LMJoin 进入=8，LMLoad 进入=10；退房消费后重置 `0x11`）。
    pub return_screen: u8,
    /// 玩家槽位 9B 记录带（槽 0=房主本地玩家，其余可切换 Open/Closed/Computer/Race）。
    pub slots: Vec<SlotRecord9B>,
    /// 当前选中槽下标。
    pub selected_slot: Option<usize>,
    /// 聊天输入框（`ChatEditBox`，`SLASHCHATBOX`，max `0xfe = 254` 字节）。
    pub chat_input: EditBoxState,
    /// 槽 14 已消费的左键按下，等同钮槽 15 抬起（E-0244④）。
    chat_editbox_pressed: bool,
    /// `ChatScrollBar` 增/减钮按下部件登记（MENU-INPUT-W W1，R169）：按下即触发
    /// （增补六事实⑰ 域B bit1→fire 0x40090064→token 0x40110064/65→slot3）后记录，
    /// 释放撤武装（0x40110066）与自动重复方向判（域A bit2＝槽14 所置，事实⑱）的
    /// 相位域 owner。`None`＝本相位不在增/减钮上。
    pub(super) chat_scrollbar_pressed: Option<ScrollBarPartKind>,
    /// 屏 11 `FUN_6f2bcd60` 经 `FUN_6f2a1f40` 解析后的聊天字体路径（偏好 `0x4e` →
    /// `UI\MiscUI.txt [ChatFonts] ChatFont<N>` → miss 回退 `MasterFont`；MENU-EV9 §B / MF-2）。
    pub chat_font_path: String,
    /// 屏 11 `FUN_6f2bcd60` 经 `[FontHeights] ChatroomChatEditBox` 读取的请求字号（语料 `0.015`；
    /// 经 `FUN_6f0b0350` 写 8 帧 `+0x30`、`+0x34=0`；MENU-EV9 §B / MF-2）。
    pub chat_edit_height_ui: f32,
    /// 聊天历史文本区（`ChatTextArea (+0x1fc)`＝`CTextArea`；E-0325 增补三契约 C1–C5）：
    /// 历史＝单一缓存串（`append`＝`旧 + "\n" + 新`）→ 行解析入行串 ring（`MaxLines`
    /// 回绕覆写）——不按行建对象。字体 face 与 `ChatEditBox` 同源（同一次
    /// `FUN_6f2a1f40` 解析＝[`Self::chat_font_path`]），字号分键
    /// `[FontHeights] ChatroomTextArea`。
    pub chat_area: TextAreaState,
    /// 屏 11 聊天 face 句柄表（`FUN_6f099ac0`→`FUN_6f17f870` 惰性名键注册表的
    /// `(face, 请求字号)` 键形；键的 `%d`／`%f` 实参映射未取证〔E-0096 未决②〕）。
    chat_face_handles: ChatFaceHandles,
    /// 是否处于真局域网多人大厅（E-0325 增补一 C7；`false`=单机本地大厅）。
    pub multiplayer: bool,
    /// 本机在大厅中的玩家 id（房主=1；客机=房主分配；单机=0）。
    pub my_pid: u8,
    /// 大厅内全部已入座玩家名（`player_id → name`；含本机）。
    pub player_names: BTreeMap<u8, String>,
    /// 槽 55 三件子屏（`TeamSetup`/`MapInfoPane`/`AdvancedOptionsDisplay`；E-0243/E-0325）。
    pub subscreens: LanSubScreens,
    /// `TeamSetup` / `PlayerSlot` 真 FDF 控件与 5 组弹出菜单运行态（E-0321 增补 TEAMSETUP-EV）。
    pub teamsetup_ui: teamsetup_ui::TeamSetupUiState,
}

impl Default for LanChatroomState {
    fn default() -> Self {
        let mut chat_input = EditBoxState::default();
        chat_input.set_max_chars(CHAT_EDIT_MAX_CHARS);
        // 入屏初始焦点＝TabFocusDefault 环首承载（MENU-FOCUS3-W；增补八事实㉙ 同屏 8
        // ctor 注记；语料 GameChatroom.fdf 唯一 Default 帧＝`ChatEditBox`＝e0325.md
        // 增补一语料 `SLASHCHATBOX` 行对合）。
        chat_input.set_focused(true);
        Self {
            game_name: String::new(),
            host_player: "Player".to_string(),
            map_path: None,
            map_display: None,
            map_lobby_meta: None,
            minimap_source: super::minimap::MinimapImageSource::Cleared,
            adv_flags: crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS,
            game_speed: 1,
            return_screen: 8,
            slots: Vec::new(),
            selected_slot: Some(0),
            chat_input,
            chat_editbox_pressed: false,
            chat_scrollbar_pressed: None,
            chat_font_path: WAR3SKINS_DFST_PATH.to_string(),
            chat_edit_height_ui: SCREEN11_CHAT_EDITBOX_HEIGHT_UI,
            chat_area: TextAreaState::new(),
            chat_face_handles: ChatFaceHandles::default(),
            multiplayer: false,
            my_pid: 0,
            player_names: BTreeMap::new(),
            subscreens: LanSubScreens::default(),
            teamsetup_ui: teamsetup_ui::TeamSetupUiState::default(),
        }
    }
}

impl LanChatroomState {
    /// 由 `LMCreate(9)` 或 `LMLoad(10)` 创房进入 `GameChatroom(11)` 时初始化房主大厅态（E-0323 C3/C4/C5）。
    #[allow(clippy::too_many_arguments)]
    pub fn open_hosted(
        &mut self,
        gamename_template: &str,
        host_player: &str,
        map_path: Option<String>,
        map_display: Option<MapInfoDisplay>,
        adv_flags: u32,
        game_speed: u8,
        return_screen: u8,
    ) {
        let player = if host_player.is_empty() {
            "Player"
        } else {
            host_player
        };
        self.host_player = player.to_string();
        self.game_name = format_lan_game_name(gamename_template, player);
        self.map_path = map_path;
        self.map_display = map_display;
        self.adv_flags = adv_flags;
        self.game_speed = game_speed;
        self.return_screen = return_screen;
        self.chat_editbox_pressed = false;
        self.chat_input.set_text("");
        // 入屏（创房）初始焦点＝同一 TabFocusDefault 环首承载（ctor 注记，MENU-FOCUS3-W）。
        self.chat_input.set_focused(true);
        // 原版每次 `SetScreen(11)` 新建 `CGameChatroom`（`CTextArea` 回 ctor 态）；产品态跨入屏
        // 常驻，故入屏清历史（`FUN_6f0b5b10` 清空形），FDF 已施三槽与 MaxLines 保留。
        self.chat_area.reset_rows();

        // 构造初始槽位带：槽 0=本地房主（Occupied, Human/Random），槽 1..slot_count=Open。
        let slot_count = self
            .map_display
            .as_ref()
            .and_then(|d| {
                d.suggested_players
                    .split(|c: char| !c.is_ascii_digit())
                    .filter_map(|s| s.parse::<usize>().ok())
                    .max()
            })
            .unwrap_or(2)
            .clamp(2, 12);
        self.slots.clear();
        for i in 0..slot_count {
            self.slots.push(SlotRecord9B {
                player_id: if i == 0 { 1 } else { 0 },
                download_percent: 100,
                slot_status: if i == 0 { 2 } else { 0 }, // 2=Occupied, 0=Open
                is_computer: 0,
                team: (i % 2) as u8,
                color: i as u8,
                race: 0x20, // Random
                ai_difficulty: 1,
                handicap: 100,
            });
        }
        self.selected_slot = Some(0);
        self.multiplayer = false;
        self.my_pid = 1;
        self.player_names.clear();
        self.player_names.insert(1, player.to_string());
        self.map_lobby_meta = None;
        self.minimap_source = super::minimap::MinimapImageSource::Cleared;
        self.teamsetup_ui.close_popup();
    }

    /// 写入地图大厅元信息（`.w3i`＋`war3map.wts` 自定义势力/初始槽位）与归档小地图源。
    ///
    /// 若 `apply_meta_slots` 为真且 `meta.slots` 非空，则按 `.w3i` 声明重建槽位带，并将房主
    /// （`player_id = 1`）安置到首个开放槽（无开放槽则退落槽 0）。
    pub fn set_lobby_meta_and_minimap(
        &mut self,
        meta: Option<crate::glue::mapinfo::MapLobbyMeta>,
        minimap: super::minimap::MinimapImageSource,
        apply_meta_slots: bool,
    ) {
        if apply_meta_slots {
            if let Some(ref m) = meta {
                if !m.initial_slots.is_empty() {
                    let mut slots = m.initial_slots.clone();
                    let host_idx = slots.iter().position(|s| s.slot_status == 0).unwrap_or(0);
                    if let Some(s) = slots.get_mut(host_idx) {
                        s.player_id = 1;
                        s.slot_status = 2;
                        s.is_computer = 0;
                        s.download_percent = 100;
                    }
                    self.slots = slots;
                    self.selected_slot = Some(host_idx);
                }
            }
        }
        self.map_lobby_meta = meta;
        self.minimap_source = minimap;
        self.teamsetup_ui.close_popup();
    }

    /// 客机收到 `SLOTINFOJOIN (0x04)` 加入大厅（E-0325 增补一 C7）。
    pub fn enter_joined(
        &mut self,
        game_name: String,
        map_path: String,
        game_speed: u8,
        slots: Vec<SlotRecord9B>,
        player_names: BTreeMap<u8, String>,
        my_pid: u8,
    ) {
        self.game_name = game_name;
        self.map_path = Some(map_path);
        self.game_speed = game_speed;
        self.slots = slots;
        self.player_names = player_names;
        self.my_pid = my_pid;
        self.multiplayer = true;
        self.chat_editbox_pressed = false;
        // 入屏（客机加入）初始焦点＝同一 TabFocusDefault 环首承载（ctor 注记，MENU-FOCUS3-W）。
        self.chat_input.set_focused(true);
        self.teamsetup_ui.close_popup();
        println!(
            "LAN-CLIENT-JOINED pid={my_pid} slots={} names={} (E-0325 增补一 C7 0x04 SLOTINFOJOIN)",
            self.slots.len(),
            self.player_names.len()
        );
    }

    /// 房主/客机收到最新槽位带（`SLOTINFO 0x09` 或房主本地变更）同步进运行态。
    pub fn apply_remote_slots(
        &mut self,
        slots: Vec<SlotRecord9B>,
        player_names: BTreeMap<u8, String>,
    ) {
        self.slots = slots;
        self.player_names = player_names;
    }

    /// 收到远端聊天（`CHAT_FROM_HOST 0x0F` 转发→屏 11 `case 9` 体 `FUN_6f2c92e0`；
    /// E-0125 / E-0325 增补四事实④）：发送者 pid 经 `FUN_6f30e100` 形查名（查无＝`"?"`），
    /// 消息先规整（剥 `|c…`／`|r`／`|n`／`||` 至无、其余转义原样、截 254 字节），再按
    /// `snprintf(0x14f, "|CFFFED312%s:|R %s", 名, 规整消息)` 构行走追加器
    /// `FUN_6f0b5a40`（`旧+"\n"+新`，置 `+0x228/+0x22c`）。
    pub fn append_remote_chat(&mut self, from_pid: u8, text: &str) {
        let from_name = self
            .player_names
            .get(&from_pid)
            .map(String::as_str)
            .unwrap_or("?");
        let sanitized = sanitize_chat_message(text);
        let formatted = format_chat_line(from_name, &sanitized);
        self.chat_area.append(&formatted);
    }

    /// `CGameChatroom` `case 5`（`FUN_6f2dc3e0`）：回车发送聊天并按
    /// `snprintf(0x14f, "|CFFFED312%s:|R %s", 本地玩家名, 规整消息)` 回显到 `ChatTextArea`
    /// （`case 5` 与接收 `case 9` 同规整体、同格式串、同追加器——增补四事实④）。
    pub fn submit_chat(&mut self) -> Option<String> {
        let msg = self.chat_input.text.clone();
        if msg.is_empty() {
            return None;
        }
        let sanitized = sanitize_chat_message(&msg);
        let formatted = format_chat_line(&self.host_player, &sanitized);
        self.chat_area.append(&formatted);
        self.chat_input.set_text("");
        println!(
            "CHATROOM-CHAT-SENT sender={} line={formatted} (E-0323 C5 FUN_6f2dc3e0)",
            self.host_player
        );
        Some(formatted)
    }

    /// 退房消费 `DAT_6fb69028`（`FUN_6f2e2790`：返回目标屏号并重置哨兵 `0x11`）。
    pub fn consume_return_screen(&mut self) -> u8 {
        let target = if matches!(self.return_screen, 8 | 10) {
            self.return_screen
        } else {
            8
        };
        self.return_screen = crate::glue::cases::GAME_MODE_SENTINEL_IDLE as u8;
        target
    }

    /// 屏 11 鼠标点击命中：`TeamSetup` 5 组控件与弹出菜单 / `ChatEditBox` 聚焦。
    ///
    /// 当 `teamsetup_ui.template` 已装载（真实 MPQ/FDF 装配路径）时走 `PlayerSlot.fdf` 真控件
    /// 与弹出菜单命中（E-0321 增补 TEAMSETUP-EV）；否则回落旧行点击以便无 FDF 单测兼容。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_press_ex(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
        x: f32,
        y: f32,
    ) -> (bool, Option<teamsetup_ui::SlotMutation>) {
        self.handle_mouse_press_ex_xy(arena, tree, root, host, UiScale::uniform(ui_scale), x, y)
    }

    /// 分轴定标版 [`Self::handle_mouse_press_ex`]。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_press_ex_xy(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        x: f32,
        y: f32,
    ) -> (bool, Option<teamsetup_ui::SlotMutation>) {
        self.chat_editbox_pressed = false;
        let base_ov = WidgetRenderOverlay::adaptive(self.subscreens.text_measurer.map(|h| h.0));
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &base_ov);

        if self.teamsetup_ui.template.is_some() {
            if let Some(ts) = find_rect_by_name(arena, &rects, "TeamSetupContainer") {
                let is_host = !self.multiplayer || self.my_pid == 1;
                if let Some((slot_idx, mutation)) = teamsetup_ui::handle_teamsetup_press_xy(
                    &mut self.teamsetup_ui,
                    &mut self.slots,
                    ts,
                    host,
                    ui_scale,
                    is_host,
                    self.my_pid,
                    &self.host_player,
                    &self.player_names,
                    self.adv_flags,
                    self.map_lobby_meta.as_ref(),
                    x,
                    y,
                ) {
                    self.selected_slot = Some(slot_idx);
                    // 焦点舞步对合（MENU-FOCUS2-W；E-0169④ ctor 站普查＋E-0325 增补六
                    // 事实㉓）：`TeamSetup` 真控件族（按钮/下拉——ctor 无域B bit7 站＝
                    // 普查恰三类外）命中按下＝槽14 基座门→焦点舞步→槽43 试接接受
                    // （域A bit0 缺省 1∧bit7 清）→焦点移交该控件→旧焦点（ChatEditBox）
                    // 槽44 失焦＝`FUN_6f0b0260(0)`。产品窄承载＝聊天框失焦（焦点域只
                    // 建模编辑框侧；R174 沿留「TeamSetup 真控件族按下焦点舞步归属」
                    // 粗模型 `set_focused(false)` 定谳＝与舞步形对合，行为零改动）。
                    self.chat_input.set_focused(false);
                    return (true, Some(mutation));
                }
            }
        }

        let edit_rect = find_rect_by_name(arena, &rects, "ChatEditBox");
        let hit = edit_rect.is_some_and(|rect| point_in_rect(rect, x, y));
        // E-0244④＋E-0325 增补七事实㉓ 焦点舞步：按下命中 CControl → 槽14 基座门
        // （`0x6f0bec20`）→焦点移交 `FUN_6f09cca0`→候选槽43 试接（`vt+0xac`）。
        // ChatEditBox 域B bit7 清⇒接受支（域A|=2；`set_focused(true)` 同时承载槽14
        // 覆写 `0x6f0afa70` 的弹层显隐 `FUN_6f0b0260(1)`＝光标帧显＋闪烁相位重启）；
        // ChatTextArea 域B bit7 置位（slot55 站 `0x6f2bcea5-b0`）⇒改派路＝环走查
        // 查得帧→`FUN_6f09cca0(查得,1,…)` 移交〔查得支＝旧焦点失焦〕／查不得→
        // ret 0 自拒〔零焦点写〕——查得帧＝焦点环链上从起点沿链步进的第一个
        // `(+0xb0)&3==0` 帧（Tab 序号环序；E-0325 增补九事实㉞＝R177 沿留定谳，
        // 非 TabFocusNext 串边即时解析；环走查容器＝环侧表
        // `TSHashTable<USHORTCUTREGNODE>`、+0x3c=环侧表 id 分量〔增补八事实㉖★
        // 勘正＝FRAMENODE 聚合域为另一结构〕；`FUN_6f09cca0` 显式清焦站仅
        // `arg1==0`／`arg3==候选` 两支、改派路 `cca0(查得,1,…)` 不属，移焦失焦
        // 走移交面）。**产品「点击文本区不清焦」承载＝按查不得臂对合保留**
        // （ChatTextArea 非串边域成员＝`focus4b_tests` T11 语料钉；查得臂落点身份
        // ＝TABFOCUSNODE 环成员资格与逐帧 `+0xb0` 低位态〔增补九沿留2/4 运行期
        // 展布沿留，MENU-FOCUS4-W R181 未决登记〕）；inc/dec（ctor `push 0x80`
        // 站族）同改派；屏根/背景
        // （CSimpleFrame 槽14 `0x6f0b9b50` 无舞步／CScreenFrame thunk 族尾跳 fire，
        // E-0244）不变焦点。⇒ 焦点只在命中 ChatEditBox 时写 true，其余分支不写焦点
        // （勘正 R171 读数 `focused=false` 根因＝无条件 `set_focused(hit)` 残留；
        // CHATFOCUS-W，R174）。
        if hit {
            self.chat_input.set_focused(true);
        }
        println!(
            "CHAT-EDIT-PRESS screen=11 root={:?} point=({x},{y}) host={:?} scale={ui_scale:?} rect={edit_rect:?} focused={}",
            arena.body(root).fdf_name,
            host.c,
            self.chat_input.focused,
        );
        if hit {
            self.chat_editbox_pressed = true;
            self.chat_input.cursor = self.chat_input.text.len();
            return (true, None);
        }
        // E-0325 增补六事实⑰（MENU-INPUT-W W1，R169）：`ChatScrollBar` 增/减钮按下
        // 即触发——钮域B=2|4|0x80 ⇒ 槽14（`FUN_6f0bec20`，E-0244④）置域B bit1→
        // `vt+0xec`→fire 0x40090064（站 0x6f0bed7a）→桶 0x40090064 注册 token 写回
        // [事件+8]（0x40110064/65）→slot3 `FUN_6f0aba60`（转录面 `scrollbar_slot3`：
        // ±step＋武装）。布点矩形＝发射布点同源（`chat_scrollbar_button_rects_px`）；
        // 按下部件登记＝释放撤武装与自动重复方向判（域A bit2，事实⑱）的相位域 owner。
        if let Some(ta) = find_rect_by_name(arena, &rects, "ChatTextArea") {
            for (kind, r) in
                chat_area::chat_scrollbar_button_rects_px(&self.chat_area, tree, ta, ui_scale)
            {
                if point_in_rect(r, x, y) {
                    let token = match kind {
                        ScrollBarPartKind::IncButton => BTN_TOKEN_INC,
                        ScrollBarPartKind::DecButton => BTN_TOKEN_DEC,
                        ScrollBarPartKind::Backdrop | ScrollBarPartKind::Thumb => continue,
                    };
                    self.chat_area.scrollbar_slot3(token);
                    self.chat_scrollbar_pressed = Some(kind);
                    println!("CHAT-SCROLL-PRESS screen=11 part={kind:?} token={token:#x}");
                    return (true, None);
                }
            }
        }
        if self.teamsetup_ui.template.is_some() {
            return (false, None);
        }
        if let Some(ts) = find_rect_by_name(arena, &rects, "TeamSetupContainer") {
            if point_in_rect(ts, x, y) {
                let row_h = (ROW_HEIGHT_UI * ui_scale.y).max(16.0);
                if let Some(idx) = hit_test_row(ts, row_h, 0, self.slots.len(), x, y) {
                    self.selected_slot = Some(idx);
                    let race_req = self.cycle_slot_multi(idx, x, ts);
                    if let Some(race) = race_req {
                        return (
                            true,
                            Some(teamsetup_ui::SlotMutation::ClientRequest {
                                flag: crate::glue::w3gs::CHAT_FLAG_RACE_CHANGE,
                                value: race,
                            }),
                        );
                    }
                }
                return (true, None);
            }
        }
        (false, None)
    }

    pub(super) fn consume_chat_editbox_release(&mut self) -> bool {
        if !std::mem::take(&mut self.chat_editbox_pressed) {
            return false;
        }
        // 释放→捕获点击门（E-0244④：按下钮==抬起钮捕获校验，位置不回测）→槽59→
        // 激活 `0x40090069`→槽3 激活臂 `FUN_6f0af340`（域A(1) 门→焦点移交 `this`＋
        // 弹层显隐＋`FUN_6f0af1e0`；E-0325 增补七事实㉓）——按下支已置焦，此处承载
        // CSlashChatBox 槽 15（`0x6f0afac0`）弹层显隐＝光标闪烁相位重启（E-0315 C5）。
        if self.chat_input.focused {
            self.chat_input.caret_click();
        }
        true
    }

    pub(super) fn cancel_chat_editbox_press(&mut self) {
        self.chat_editbox_pressed = false;
    }

    /// 增/减钮释放＝槽 15 通知支（E-0325 增补六事实⑰，MENU-INPUT-W W1）：域B bit2→
    /// fire 0x40090065（站 0x6f0bee34）→桶 0x40090065→token 写回 [事件+8]=0x40110066
    /// →slot3 `FUN_6f0aba60` 撤武装（转录面 `scrollbar_slot3` ReleaseNotify 臂）。
    /// 捕获语义＝释放路由回按下目标（E-0244 事实③ 三级链 capture 首位，MENU-EV3 勘误
    /// 序）——释放位置不回测。返回是否消费（按下部件登记在场才算）。
    pub(super) fn consume_chat_scrollbar_release(&mut self) -> bool {
        if self.chat_scrollbar_pressed.take().is_none() {
            return false;
        }
        self.chat_area.scrollbar_slot3(BTN_TOKEN_RELEASE);
        true
    }

    /// 焦点丢失侧撤防（E-0174 WM_ACTIVATE→按钮掩码清）：按下登记清＋撤武装停泵
    /// （armed=0、累计清零＝`FUN_6f0ab860` tick 0.0 支）。WM_ACTIVATE 后按住位的
    /// 续行为＝运行期面沿留（E-0244 未决②族），撤武装为本面最小承载。
    pub(super) fn cancel_chat_scrollbar_press(&mut self) {
        if self.chat_scrollbar_pressed.take().is_some() {
            self.chat_area.scrollbar.disarm();
        }
    }

    /// 屏 11 鼠标点击命中（兼容既有调用方；返回是否消费）。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_press(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
        x: f32,
        y: f32,
    ) -> bool {
        self.handle_mouse_press_ex(arena, tree, root, host, ui_scale, x, y)
            .0
    }

    /// 屏 11 鼠标移动：更新展开中的 `TeamSetup` 弹出菜单悬停高亮。
    pub fn handle_mouse_move(&mut self, x: f32, y: f32) -> bool {
        teamsetup_ui::handle_teamsetup_hover(&mut self.teamsetup_ui, x, y)
    }

    /// 点击 `TeamSetupContainer` 某槽位行：左半切换 Open→Computer(Normal)→Closed（槽 0 房主不可关），右半切换种族。
    ///
    /// 多人大厅：本机点击自己的槽位行只改种族（经 `0x28 CHAT flag=0x13` 请求房主）；
    /// 其余槽位点击仅选中（原版权限矩阵 `FUN_6f282960` 的房主槽管理面沿留）。
    /// 返回本机请求的种族码（单机 None 不请求）。
    pub fn cycle_slot_multi(&mut self, idx: usize, x: f32, container: [f32; 4]) -> Option<u8> {
        let Some(slot) = self.slots.get(idx) else {
            return None;
        };
        let is_my_row = self.multiplayer && slot.player_id == self.my_pid && self.my_pid != 0;
        let mid_x = (container[0] + container[2]) * 0.5;
        if is_my_row && x >= mid_x {
            // 客机右半点击：循环自己槽位种族并请求房主（本地即时预览，真值以房主 SLOTINFO 为准）。
            let cur_opt = crate::glue::teamsetup::race_menu_index(slot.race);
            let next_opt = (cur_opt + 1) % 5;
            let race = race_code_of_option(next_opt as u32) as u8;
            if let Some(s) = self.slots.get_mut(idx) {
                s.race = race;
            }
            return Some(race);
        }
        if self.multiplayer {
            // 多人房主/客机对非己行不做单机式 Open/Closed/Computer 循环（管理面沿留）。
            return None;
        }
        self.cycle_slot(idx, x, container);
        None
    }

    /// 点击 `TeamSetupContainer` 某槽位行：左半切换 Open→Computer(Normal)→Closed（槽 0 房主不可关），右半切换种族。
    fn cycle_slot(&mut self, idx: usize, x: f32, container: [f32; 4]) {
        let Some(slot) = self.slots.get_mut(idx) else {
            return;
        };
        let mid_x = (container[0] + container[2]) * 0.5;
        if x < mid_x && idx > 0 {
            // Open(0) -> Computer Normal(2, comp=1) -> Closed(1) -> Open(0)
            match (slot.slot_status, slot.is_computer) {
                (0, _) => {
                    slot.slot_status = 2;
                    slot.is_computer = 1;
                    slot.ai_difficulty = 1;
                }
                (2, 1) => {
                    slot.slot_status = 1;
                    slot.is_computer = 0;
                }
                _ => {
                    slot.slot_status = 0;
                    slot.is_computer = 0;
                }
            }
        } else {
            // 循环种族：Random(0) -> Human(1) -> Orc(2) -> NightElf(3) -> Undead(4)
            let cur_opt = crate::glue::teamsetup::race_menu_index(slot.race);
            let next_opt = (cur_opt + 1) % 5;
            slot.race = race_code_of_option(next_opt as u32) as u8;
            // 同时同步可用残障值确保合法
            let _ = handicap_of_option(0);
        }
    }

    pub fn handle_char(&mut self, ch: char) -> bool {
        if !self.chat_input.focused {
            return false;
        }
        self.chat_input.insert_char(ch)
    }

    pub fn handle_edit_key(&mut self, engine_key: u32) -> ChatKeyOutcome {
        if !self.chat_input.focused {
            return ChatKeyOutcome::Ignored;
        }
        match engine_key {
            0x201 => {
                if self.submit_chat().is_some() {
                    ChatKeyOutcome::Submitted
                } else {
                    ChatKeyOutcome::Consumed
                }
            }
            0x202 => {
                self.chat_input.backspace();
                ChatKeyOutcome::Consumed
            }
            0x209 => {
                self.chat_input.delete();
                ChatKeyOutcome::Consumed
            }
            0x204 => {
                self.chat_input.move_left();
                ChatKeyOutcome::Consumed
            }
            0x206 => {
                self.chat_input.move_right();
                ChatKeyOutcome::Consumed
            }
            0x20a => {
                self.chat_input.move_home();
                ChatKeyOutcome::Consumed
            }
            0x20b => {
                self.chat_input.move_end();
                ChatKeyOutcome::Consumed
            }
            _ => ChatKeyOutcome::Ignored,
        }
    }

    /// 格式化单条玩家槽显示行（供 `TeamSetupContainer` 渲染）。
    pub fn format_slot_row(&self, idx: usize) -> Option<String> {
        let s = self.slots.get(idx)?;
        let who = if s.slot_status == 2 && s.is_computer == 0 && s.player_id != 0 {
            self.player_names
                .get(&s.player_id)
                .cloned()
                .unwrap_or_else(|| {
                    if idx == 0 {
                        self.host_player.clone()
                    } else {
                        format!("Player {}", s.player_id)
                    }
                })
        } else {
            match (s.slot_status, s.is_computer) {
                (0, _) => "Open".to_string(),
                (1, _) => "Closed".to_string(),
                (2, 1) => match s.ai_difficulty {
                    0 => "Computer (Easy)".to_string(),
                    2 => "Computer (Insane)".to_string(),
                    _ => "Computer (Normal)".to_string(),
                },
                _ => format!("Player {}", s.player_id),
            }
        };
        let race = match crate::glue::teamsetup::race_menu_index(s.race) {
            1 => "Human",
            2 => "Orc",
            3 => "Night Elf",
            4 => "Undead",
            _ => "Random",
        };
        let team = format_team_label(s.team, 12, "Team", false)
            .unwrap_or_else(|| format!("Team {}", s.team + 1));
        Some(format!("{team} | {who} | {race} | {}%", s.handicap))
    }

    /// `FUN_6f2bcd60`（屏 11 槽 55）字体站（E-0325 增补三事实①／契约 C1·C2）：按偏好 `0x4e`
    /// 经 `FUN_6f2a1f40` 解析 `[ChatFonts]` 路径——**一次解析，两框共用**（站窗
    /// `0x6f2bce36` 唯一站、face 缓冲 `[ebp-0x1a8]` 同址）；编辑框取
    /// `[FontHeights] ChatroomChatEditBox`（`FUN_6f0b0350` 写 8 帧 `+0x30`；MENU-EV9 §B /
    /// MF-2），文本区取 `[FontHeights] ChatroomTextArea`（读站 `0x6f2bcec2`）经
    /// `FUN_6f09ce60` 只写 `+0x30`（`+0x34` 不写，行框出字按父链分支 2 回算高）。
    pub fn sync_chat_font(&mut self, pref_4e: u32, misc_ui: &MiscUiConfig, master_font_path: &str) {
        let resolved = resolve_chat_font_6f2a1f40(pref_4e, misc_ui, master_font_path);
        self.chat_font_path = resolved.path;
        self.chat_edit_height_ui = misc_ui.chatroom_editbox_height();
        // 缺键读 0.0（`FUN_6f02a2f0` 缺省落点，MENU-EV10 §B.4）→ 文本区模型落显式未解态
        // （`FUN_6f099ac0(name, 0, 0)` 的柄像素高未证，不编缺省）。
        let height = misc_ui.chatroom_textarea_height().unwrap_or(0.0);
        let face = self.chat_font_path.clone();
        let handles = &mut self.chat_face_handles;
        self.chat_area
            .set_font(&face, height, &mut |name, h| handles.resolve(name, h));
    }

    /// 屏 11 `ChatTextArea` 的 FDF apply 面（apply[24] `FUN_6f094840`；E-0325 增补三事实④／
    /// 契约 C3＋增补四事实⑥ 绑定趟）：读 `ChatTextArea` 节点的 `TextAreaLineHeight`／
    /// `TextAreaLineGap`／`TextAreaInset`／`TextAreaMaxLines`／`TextAreaScrollBar`
    /// （INHERITS 展开后同名末次声明胜），按位门序落运行期三槽与 MaxLines。滚动条绑定趟：
    /// 属性串非空→`+0x44` 子链同名＋型 `SCROLLBAR` 子定义命中→施加其 `Width`
    /// （模板 `Width 0.0165`；块内无 SCROLLBAR 子帧＝不绑定、宽保持 ctor 0.03——
    /// 契约 C-HIST2-2「sbw＝施加宽因子，不写死常量」）。返回是否找到节点（缺席＝保持 ctor 缺省）。
    pub fn apply_fdf_text_area(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
    ) -> bool {
        let Some(fid) = SkirmishMapListState::find_descendant_by_name(arena, root, "ChatTextArea")
        else {
            return false;
        };
        let Some(node) = node_of_frame(tree, arena.body(fid).fdf_name.as_deref()) else {
            return false;
        };
        // 绑定趟 `FUN_6f08cff0`（增补四事实⑥）：属性串＋同名子定义＋型 id 13 三重匹配。
        let scrollbar_sub = node_str_prop(node, ATTR_SCROLL_BAR)
            .and_then(|nm| find_child_node_named(tree, node, nm))
            .filter(|n| node_frame_type(n) == Some("SCROLLBAR"))
            .map(|n| ScrollBarSubDef {
                width: n.layout.width.map(|w| w as f32),
            });
        let def = TextAreaDef {
            scrollbar_name: node_str_prop(node, ATTR_SCROLL_BAR).map(str::to_owned),
            scrollbar_subframe: scrollbar_sub,
            line_height: node_f32_prop(node, ATTR_LINE_HEIGHT),
            line_gap: node_f32_prop(node, ATTR_LINE_GAP),
            inset: node_f32_prop(node, ATTR_INSET),
            max_lines: node_f32_prop(node, ATTR_MAX_LINES).map(|v| v.max(0.0) as u32),
        };
        self.chat_area.apply_def(&def);
        true
    }

    /// 聊天历史行串按到达序（行解析后的 ring；未解析＝空——解析需断行度量源，见
    /// [`TextAreaState::parse_lines`]）。
    pub fn chat_lines_in_order(&self) -> Vec<&str> {
        self.chat_area.lines_in_order()
    }

    /// 屏 11 `ChatEditBox` 主文字帧 `+0x254` 生效字号（UI 域 y 单位）：
    /// `EditTextHeight > 0` 走分支 1 压倒；否则按 `FUN_6f0b0350` 写入 8 帧 `+0x30`（`+0x34=0`）
    /// 走分支 2 句柄量化回算高（Y=600 `0x3c75c290` / 15px，Y=768 `0x3c733334` / 19px）。
    pub fn resolved_chat_edit_height_ui(&self, viewport_y: f32) -> f32 {
        if self.chat_input.text_height > 0.0 {
            self.chat_input.text_height
        } else {
            screen_root_quantized_height_ui(self.chat_edit_height_ui, viewport_y).1
        }
    }

    /// 构建屏 11 `WidgetRenderOverlay`（聊天光标＋MapInfo 图标/小地图＋TeamSetup 槽位行）。
    pub fn build_render_overlay(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
    ) -> WidgetRenderOverlay<'static> {
        self.build_render_overlay_xy(arena, tree, root, host, UiScale::uniform(ui_scale))
    }

    /// 分轴定标版 [`Self::build_render_overlay`]。
    pub fn build_render_overlay_xy(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
    ) -> WidgetRenderOverlay<'static> {
        let mut ov = WidgetRenderOverlay::adaptive(self.subscreens.text_measurer.map(|h| h.0));
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &ov);
        let viewport_y = host.c[2] - host.c[0];
        if let Some(r) = find_rect_by_name(arena, &rects, "ChatEditBox") {
            // MENU-EV9 §B（契约 MF-2）：屏 11 `ChatEditBox`（`SLASHCHATBOX`）走
            // `FUN_6f2a1f40`（`chat_font_path`）＋`[FontHeights] ChatroomChatEditBox = 0.015`
            // → `FUN_6f0b0350` 写 8 帧 `+0x30`、`+0x34 = 0` → 分支 2 句柄量化回算高。
            let font_h = self.resolved_chat_edit_height_ui(viewport_y);
            ov.editbox_caret = editbox_caret_overlay_xy(
                &self.chat_input,
                "ChatEditBox",
                tree,
                r,
                ui_scale,
                font_h,
            );
            // C10 滚动承载携出面（屏 11，同屏 8 注记）＋MF-2 字体路径携出。
            ov.editbox_scroll = Some(editbox_text_overlay_scroll_xy(
                &self.chat_input,
                r,
                ui_scale,
                font_h,
            ));
            ov.editbox_font_path = Some(self.chat_font_path.clone());
        }
        // 当真实 `PlayerSlot.fdf` 模板已装载时，由 `teamsetup_ui::composite_teamsetup`
        // 承载全部控件与标题（不再叠旧纯文本占位行）；无模板的单测环境保留兼容占位行。
        if self.teamsetup_ui.template.is_none() {
            if let Some(ts_rect) = find_rect_by_name(arena, &rects, "TeamSetupContainer") {
                let row_h = (ROW_HEIGHT_UI * ui_scale.y).max(16.0);
                let max_vis = ((ts_rect[3] - ts_rect[1]) / row_h).floor().max(0.0) as usize;
                let sel_bg = argb_to_rgba_f32(COLOR_SEL_HIGHLIGHT_BG);
                for (idx, _) in self.slots.iter().enumerate().take(max_vis) {
                    let y0 = ts_rect[1] + (idx as f32) * row_h;
                    let row_px = [ts_rect[0], y0, ts_rect[2], y0 + row_h];
                    let selected = self.selected_slot == Some(idx);
                    if let Some(text) = self.format_slot_row(idx) {
                        ov.map_list_rows.push(MapListRowOverlay {
                            row_px,
                            icon_px: [ts_rect[0], y0, ts_rect[0], y0 + row_h],
                            icon_tex: "",
                            selected,
                            sel_bg_color: sel_bg,
                            text,
                            text_color: argb_to_rgba_f32(if selected {
                                COLOR_ROW_TEXT_FOCUSED_SEL
                            } else {
                                COLOR_ROW_TEXT_NORMAL
                            }),
                            badge: None,
                            text_pad_px: None,
                            badge_color: None,
                            text_shadow_delta_px: None,
                            badge_shadow_delta_px: None,
                        });
                    }
                }
            }
        }
        // 地图信息（小地图占位等）自 E-0331 C2 起由 `MapInfoPane` 子屏承载（刷新期
        // `lan::mapinfo_pane::sync_for_screen`），本面不再叠占位图。
        ov
    }
}

/// 屏 11 聊天框键处理结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatKeyOutcome {
    Ignored,
    Consumed,
    Submitted,
}

/// 屏 11 聊天 face 句柄表：`FUN_6f099ac0(name, h, flags)`→`FUN_6f17f870` 惰性名键注册表的
/// `(face, 请求字号)` 键形（命中返原柄、miss 建新柄；键的 `%d`／`%f` 实参映射未取证
/// 〔E-0096 未决②〕，按请求字号承载）。
#[derive(Debug, Default)]
struct ChatFaceHandles {
    entries: Vec<(String, f32, FontHandle)>,
    next_handle: u32,
}

impl ChatFaceHandles {
    fn resolve(&mut self, face: &str, request_height: f32) -> FontHandle {
        if let Some((_, _, handle)) = self
            .entries
            .iter()
            .find(|(name, height, _)| name == face && *height == request_height)
        {
            return *handle;
        }
        self.next_handle += 1;
        let handle = FontHandle::new(self.next_handle);
        self.entries.push((face.to_owned(), request_height, handle));
        handle
    }
}

/// 在当前屏布局表按帧名找像素矩形。
pub(super) fn find_rect_by_name(
    arena: &FrameArena,
    rects: &[(FrameId, [f32; 4])],
    name: &str,
) -> Option<[f32; 4]> {
    rects
        .iter()
        .find_map(|&(fid, r)| (arena.body(fid).fdf_name.as_deref() == Some(name)).then_some(r))
}

/// 屏 8/9/11 各自 `LanSubScreens` 持有的文本真测回调句柄（刷新期无状态上下文的叠层
/// 构造面——`runtime::refresh` 的 LAN 动态文字发射与子屏合成；第 106 轮 ②）。
pub(in crate::menuflow) fn lan_subscreen_measurer(
    screen: u8,
    lan_join: Option<&LanJoinState>,
    lan_create_extras: Option<&LanCreateExtras>,
    lan_chatroom: Option<&LanChatroomState>,
) -> Option<super::text_measurer::TextMeasurerHandle> {
    let subs = match screen {
        8 => lan_join.map(|s| &s.subscreens),
        9 => lan_create_extras.map(|s| &s.subscreens),
        11 => lan_chatroom.map(|s| &s.subscreens),
        _ => None,
    }?;
    subs.text_measurer
}

fn point_in_rect(r: [f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3]
}

/// `CEditBox` 光标帧出字描述（`+0x258`＝`'|'` 字形帧；E-0315 C5 光标面收口）：
/// 光标帧隐藏（未聚焦／闪烁隐相）→ `None`；容器＝编辑框矩形按 `UpdateTextInset` 内缩；
/// 字体＝主文字帧同链（由调用方按屏根分支 2／`EditTextHeight` 分支 1／屏 11 `FUN_6f2bcd60`
/// `ChatroomChatEditBox=0.015` 求解传入，MENU-EV9 §A/§B）；色＝FDF `EditCursorColor`（缺省 ctor 白）。
/// `r`＝编辑框自身像素矩形，`frame_name`＝其帧名（取 FDF 节点读光标色）。
#[allow(dead_code)]
pub(in crate::menuflow) fn editbox_caret_overlay(
    eb: &EditBoxState,
    frame_name: &str,
    tree: &FrameTree,
    r: [f32; 4],
    ui_scale: f32,
    font_height_ui: f32,
) -> Option<EditBoxCaretOverlay> {
    editbox_caret_overlay_xy(
        eb,
        frame_name,
        tree,
        r,
        UiScale::uniform(ui_scale),
        font_height_ui,
    )
}

pub(in crate::menuflow) fn editbox_caret_overlay_xy(
    eb: &EditBoxState,
    frame_name: &str,
    tree: &FrameTree,
    r: [f32; 4],
    ui_scale: UiScale,
    font_height_ui: f32,
) -> Option<EditBoxCaretOverlay> {
    let node = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some(frame_name));
    EditBoxCaretOverlay::new(
        eb.caret_visible,
        eb.text[..eb.cursor.min(eb.text.len())].to_string(),
        eb.container_rect_px_xy(r, ui_scale),
        font_height_ui,
        editbox_cursor_color(node),
    )
}

/// `CEditBox` 主文字帧 `+0x254` 出字描述（C10 滚动承载携出面；2026-12-06 M-TEXT-3；
/// 字号自 2026-12-08 MENU-FONT-W 按 MENU-EV9 §A/§B 传入：屏 8 `StandardFrameTemplate`
/// 分支 2 量化高、屏 11 `FontHeights\ChatroomChatEditBox=0.015` 分支 2 量化高）。
/// 色＝ctor 缺省白；容器＝`UpdateTextInset` 内缩矩形（同 [`editbox_caret_overlay`]）。
/// 滚动载体＝ctor 缺省种子（持久槽缺口登记——editbox.rs 模块注记）。消费面＝走查光标站
/// 滚动位移解析（`WidgetRenderOverlay::editbox_scroll`）与 runtime 局域网直发站主文字。
#[allow(dead_code)]
pub(in crate::menuflow) fn editbox_text_overlay_scroll(
    eb: &EditBoxState,
    r: [f32; 4],
    ui_scale: f32,
    font_height_ui: f32,
) -> EditBoxTextOverlay {
    editbox_text_overlay_scroll_xy(eb, r, UiScale::uniform(ui_scale), font_height_ui)
}

pub(in crate::menuflow) fn editbox_text_overlay_scroll_xy(
    eb: &EditBoxState,
    r: [f32; 4],
    ui_scale: UiScale,
    font_height_ui: f32,
) -> EditBoxTextOverlay {
    EditBoxTextOverlay {
        text: eb.text.clone(),
        container_px: eb.container_rect_px_xy(r, ui_scale),
        font_height_ui,
        color: [1.0; 4],
        scroll: Some(
            crate::render::frameui::editbox_scroll_e0334b::EditBoxScrollCarrier::from_editbox(
                eb.text.len(),
                eb.cursor,
            ),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glue::lansession::{
        format_chat_line, format_lan_game_name, game_speed_key, PROVIDER_TCPN,
    };
    use crate::render::frameui::layout_px_rects_with_widgets;

    #[test]
    fn lan_join_pref_0x41_and_max_len() {
        let mut prefs = RuntimePreferences::new();
        let mut join = LanJoinState::default();
        assert!(!join.has_player_name());
        for ch in "WarcraftPlayer12345".chars() {
            join.handle_char(ch);
        }
        assert_eq!(join.player_name.text.len(), LAN_PLAYER_NAME_MAX_CHARS);
        assert!(join.save_to_prefs(&mut prefs));

        let mut join2 = LanJoinState::default();
        join2.load_from_prefs(&mut prefs);
        assert_eq!(join2.player_name.text, join.player_name.text);
        assert_eq!(PROVIDER_TCPN.to_be_bytes(), *b"TCPN");
    }

    #[test]
    fn lan_create_speed_and_chatroom_format() {
        // ctor 缺省（E-0315 事实③ value=0.0）→ 键 SLOW；值域取屏 9 语料
        // （`SliderMinValue 0`/`SliderMaxValue 2`/`SliderStepSize 1`；FDF apply 面
        // 的真语料向量见 `menu_lmcreate_widgets_e0325`）。
        let mut extras = LanCreateExtras::default();
        assert_eq!(extras.game_speed, 0);
        assert_eq!(game_speed_key(extras.game_speed), "SLOW");
        extras.speed_slider.min = 0.0;
        extras.speed_slider.max = 2.0;
        extras.speed_slider.set_step_size(1.0);
        assert_eq!(extras.set_speed(0), "SLOW");
        assert_eq!(extras.set_speed(1), "NORMAL");
        assert_eq!(extras.set_speed(2), "FAST");
        assert_eq!(game_speed_key(9), "UNKNOWN");

        assert_eq!(
            format_chat_line("Thrall", "gl hf"),
            "|CFFFED312Thrall:|R gl hf"
        );
        assert_eq!(format_lan_game_name("%s's Game", "Thrall"), "Thrall's Game");

        let mut chat = LanChatroomState::default();
        chat.open_hosted("%s's Game", "Thrall", None, None, 0x648, 2, 8);
        assert_eq!(chat.game_name, "Thrall's Game");
        for ch in "hello".chars() {
            assert!(chat.handle_char(ch));
        }
        assert_eq!(chat.handle_edit_key(0x201), ChatKeyOutcome::Submitted);
        // 历史＝单一缓存串（E-0325 增补三契约 C5）；行解析需断行度量源——此处按 `\n` 硬换行拆行。
        assert_eq!(
            chat.chat_area.cache_text(),
            Some("|CFFFED312Thrall:|R hello")
        );
        assert!(chat.chat_area.pending_parse());
        chat.chat_area
            .parse_lines(Some([0.0, 0.0, 0.461_875, 0.094_375]), &mut |s, _| {
                s.split('\n')
                    .map(|l| crate::glue::textarea::RowSegment {
                        bytes: l.to_owned(),
                        lead: None,
                    })
                    .collect()
            });
        assert_eq!(
            chat.chat_lines_in_order(),
            vec!["|CFFFED312Thrall:|R hello"]
        );
        assert_eq!(chat.chat_area.cache_text(), None);
        assert!(chat.chat_input.text.is_empty());
        assert_eq!(chat.consume_return_screen(), 8);
        assert_eq!(chat.return_screen, 0x11);
    }

    const TEST_CORPUS: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/WarcraftIIIFrozenThrone"
    );

    pub(super) fn test_corpus_ready() -> bool {
        std::path::Path::new(TEST_CORPUS).join("War3.mpq").is_file()
    }

    pub(super) fn assemble_lan_test_menu() -> crate::menuflow::runtime::MenuRuntime {
        let cfg = crate::menuflow::MenuConfig {
            datadir: Some(TEST_CORPUS.to_string()),
            prefs_store: crate::menuflow::PrefsStoreKind::Memory,
            boot_screen: Some(2),
            ..Default::default()
        };
        crate::menuflow::assemble::assemble(&cfg).expect("assemble LAN test menu")
    }

    pub(super) fn click_test_control(
        m: &mut crate::menuflow::runtime::MenuRuntime,
        screen: u8,
        name: &str,
    ) {
        let slot = m.slots[screen as usize]
            .as_ref()
            .unwrap_or_else(|| panic!("screen {screen} slot missing"));
        let rects = crate::render::frameui::layout_px_rects(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            m.host,
            1000.0,
        );
        let (_, [x0, y0, x1, y1]) = rects
            .iter()
            .rev()
            .find(|(fid, _)| m.rt.mgr.arena.body(*fid).fdf_name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("control {name} not visible on screen {screen}"));
        let cx = ((x0 + x1) * 0.5) as i32;
        let cy = ((y0 + y1) * 0.5) as i32;
        crate::menuflow::mouse::feed_button(
            m,
            crate::game_input::source::InputOrigin::Host,
            1,
            true,
            cx,
            cy,
        );
        crate::menuflow::mouse::feed_button(
            m,
            crate::game_input::source::InputOrigin::Host,
            1,
            false,
            cx,
            cy,
        );
    }

    #[test]
    fn e2e_t1_main_menu_lan_entry_reaches_lmjoin_screen8() {
        if !test_corpus_ready() {
            return;
        }
        let mut m = assemble_lan_test_menu();
        assert_eq!(m.rt.mgr.current, Some(2));
        assert_eq!(m.rt.lan_gate, crate::glue::lansession::LanGate::Attached);
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        assert_eq!(
            m.rt.mgr.current,
            Some(8),
            "点主菜单局域网按钮应经 TCPN 挂接＋case 0x1c(kind=1) 切入屏 8 LocalMultiplayerJoin"
        );
    }

    #[test]
    fn e2e_t2_lmjoin_player_name_gate_pref_0x41_and_routes() {
        if !test_corpus_ready() {
            return;
        }
        use crate::glue::evtrt::KeyFace;
        use crate::menuflow::runtime::InputReadings;

        let mut m = assemble_lan_test_menu();
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        assert_eq!(m.rt.mgr.current, Some(8));

        // 1. 空玩家名点 CreateButton → 停屏 8、弹 DialogWar3 (NETERROR_NOPLAYERNAMESPECIFIED)。
        click_test_control(&mut m, 8, "CreateButton");
        assert_eq!(m.rt.mgr.current, Some(8), "空玩家名不得切屏");
        assert!(m.dialog_visible(), "空玩家名应弹 DialogWar3 报错");
        assert_eq!(
            m.lan_join.as_ref().and_then(|lj| lj.last_error_key),
            Some("NETERROR_NOPLAYERNAMESPECIFIED")
        );
        m.feed_face(KeyFace::Return, &InputReadings::default());
        assert!(!m.dialog_visible(), "回车应关闭弹窗");

        // 2. 键入玩家名 "Thrall" → Cancel 返回主菜单，验证偏好 0x41 持久化并重进自动读回。
        for ch in "Thrall".chars() {
            assert!(m.feed_lan_char(ch), "屏 8 应消费玩家名输入 '{ch}'");
        }
        assert_eq!(
            m.lan_join.as_ref().map(|lj| lj.player_name.text.as_str()),
            Some("Thrall")
        );
        click_test_control(&mut m, 8, "CancelButton");
        assert_eq!(m.rt.mgr.current, Some(2), "LMJoin Cancel 应返回主菜单");
        assert_eq!(
            m.rt.prefs.read_text(LAN_PLAYER_NAME_PREF_ID).as_deref(),
            Some("Thrall"),
            "离开屏 8 应保存非空玩家名到偏好 0x41"
        );

        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        assert_eq!(m.rt.mgr.current, Some(8));
        assert_eq!(
            m.lan_join.as_ref().map(|lj| lj.player_name.text.as_str()),
            Some("Thrall")
        );

        // 3. 无选中局点 JoinButton → 弹 NETERROR_NOGAMESPECIFIED 停屏 8。
        click_test_control(&mut m, 8, "JoinButton");
        assert_eq!(m.rt.mgr.current, Some(8));
        assert!(m.dialog_visible());
        assert_eq!(
            m.lan_join.as_ref().and_then(|lj| lj.last_error_key),
            Some("NETERROR_NOGAMESPECIFIED")
        );
        m.feed_face(KeyFace::Return, &InputReadings::default());
        assert!(!m.dialog_visible());

        // 4. CreateButton → 屏 9 → CancelButton → 回屏 8。
        click_test_control(&mut m, 8, "CreateButton");
        assert_eq!(m.rt.mgr.current, Some(9));
        click_test_control(&mut m, 9, "CancelButton");
        assert_eq!(m.rt.mgr.current, Some(8));

        // 5. LoadButton → 屏 10 → CancelButton → 回屏 8 → ESC 回屏 2。
        click_test_control(&mut m, 8, "LoadButton");
        assert_eq!(m.rt.mgr.current, Some(10));
        click_test_control(&mut m, 10, "CancelButton");
        assert_eq!(m.rt.mgr.current, Some(8));
        m.feed_face(KeyFace::Escape, &InputReadings::default());
        assert_eq!(m.rt.mgr.current, Some(2));
    }

    #[test]
    fn e2e_t3_lmcreate_maplist_speed_panels_and_host_to_chatroom() {
        if !test_corpus_ready() {
            return;
        }
        use crate::glue::maplist::PREF_ID_BASE_LMCREATE;
        use crate::glue::teamsetup::{SkirmishPanelMode, ADV_OPT_DEFAULT_FLAGS};
        use crate::menuflow::maplist::SkirmishMapListState;
        use crate::render::frameui::SLOT9_GUARD_VISIBLE_MASK;

        let mut m = assemble_lan_test_menu();
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        for ch in "Thrall".chars() {
            assert!(m.feed_lan_char(ch));
        }
        click_test_control(&mut m, 8, "CreateButton");
        assert_eq!(m.rt.mgr.current, Some(9));

        let lmc = m.lm_create_list.as_ref().expect("lm_create_list");
        assert_eq!(lmc.browser.pref_id, PREF_ID_BASE_LMCREATE + 1);
        assert_eq!(lmc.adv_options.pair_enabled, [true; 7]);
        assert_eq!(lmc.adv_options.pack_flags(), ADV_OPT_DEFAULT_FLAGS | 0x30);
        assert_eq!(lmc.panel_mode, SkirmishPanelMode::MapInfo);

        let root9 = m.slots[9].as_ref().unwrap().root;
        let adv_fid = SkirmishMapListState::find_descendant_by_name(
            &m.rt.mgr.arena,
            root9,
            "AdvancedOptionsPanel",
        )
        .expect("屏 9 AdvancedOptionsPanel");
        let info_fid =
            SkirmishMapListState::find_descendant_by_name(&m.rt.mgr.arena, root9, "MapInfoPanel")
                .expect("屏 9 MapInfoPanel");
        assert_eq!(
            m.rt.mgr.arena.body(info_fid).flags_c & SLOT9_GUARD_VISIBLE_MASK,
            0
        );
        assert_ne!(
            m.rt.mgr.arena.body(adv_fid).flags_c & SLOT9_GUARD_VISIBLE_MASK,
            0
        );

        // 点击切换面板。
        click_test_control(&mut m, 9, "MapInfoButton");
        assert_eq!(
            m.lm_create_list.as_ref().unwrap().panel_mode,
            SkirmishPanelMode::AdvancedOptions
        );
        assert_eq!(
            m.rt.mgr.arena.body(adv_fid).flags_c & SLOT9_GUARD_VISIBLE_MASK,
            0
        );
        click_test_control(&mut m, 9, "AdvancedOptionsButton");
        assert_eq!(
            m.lm_create_list.as_ref().unwrap().panel_mode,
            SkirmishPanelMode::MapInfo
        );

        // 入屏态＝FDF `SliderInitialValue 2` → 槽 55 序内 `FUN_6f2e6440` → `FAST`
        // （E-0315 C3／E-0331 事实①／E-0325 ③）。
        let ex = m.lan_create_extras.as_ref().expect("lan_create_extras");
        assert_eq!(game_speed_key(ex.game_speed), "FAST");
        assert_eq!(ex.speed_slider.value, 2.0);

        {
            let lmc = m.lm_create_list.as_mut().unwrap();
            lmc.set_scan(Box::new(|_| Ok(vec![("BootyBay.w3x".to_string(), false)])));
            lmc.loaded = false;
        }
        m.refresh();
        click_test_control(&mut m, 9, "PlayButton");
        assert_eq!(m.rt.mgr.current, Some(11));
        let chat = m.lan_chatroom.as_ref().expect("lan_chatroom");
        assert_eq!(
            chat.game_name,
            format_lan_game_name(&m.lan_gamename_template, "Thrall")
        );
        assert!(chat.game_name.len() <= 31 && !chat.game_name.is_empty());
        assert_eq!(chat.return_screen, 8);
        assert_eq!(chat.game_speed, 2);
        assert!(!chat.slots.is_empty());
        assert_eq!(chat.slots[0].slot_status, 2);
    }

    #[test]
    fn e2e_t4_lmload_empty_gate_ok_to_chatroom_and_return_to_10() {
        if !test_corpus_ready() {
            return;
        }
        use crate::glue::evtrt::KeyFace;
        use crate::menuflow::runtime::InputReadings;

        let mut m = assemble_lan_test_menu();
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        for ch in "Jaina".chars() {
            assert!(m.feed_lan_char(ch));
        }
        click_test_control(&mut m, 8, "LoadButton");
        assert_eq!(m.rt.mgr.current, Some(10));

        {
            let lml = m.lm_load_list.as_mut().unwrap();
            lml.set_scan(Box::new(|_| Ok(Vec::new())));
            lml.loaded = false;
        }
        m.refresh();
        click_test_control(&mut m, 10, "OKButton");
        assert_eq!(m.rt.mgr.current, Some(10));
        assert!(m.dialog_visible());
        assert_eq!(
            m.lan_join.as_ref().and_then(|lj| lj.last_error_key),
            Some("NETERROR_NOSAVEDGAMESELECTED")
        );
        m.feed_face(KeyFace::Return, &InputReadings::default());

        {
            let lml = m.lm_load_list.as_mut().unwrap();
            lml.set_scan(Box::new(|_| {
                Ok(vec![
                    ("lan_save_a.w3z".to_string(), false),
                    ("lan_save_b.w3z".to_string(), false),
                ])
            }));
            lml.loaded = false;
        }
        m.refresh();
        assert_eq!(
            m.lm_load_list.as_ref().unwrap().browser.selected_row,
            Some(1)
        );
        click_test_control(&mut m, 10, "OKButton");
        assert_eq!(m.rt.mgr.current, Some(11));
        assert_eq!(m.lan_chatroom.as_ref().unwrap().return_screen, 10);

        click_test_control(&mut m, 11, "CancelButton");
        assert_eq!(m.rt.mgr.current, Some(10));
        assert_eq!(m.lan_chatroom.as_ref().unwrap().return_screen, 0x11);
    }

    #[test]
    fn e2e_t8_lmload_source_start_game_hands_off() {
        if !test_corpus_ready() {
            return;
        }
        let mut m = assemble_lan_test_menu();
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        for ch in "Jaina".chars() {
            assert!(m.feed_lan_char(ch));
        }
        click_test_control(&mut m, 8, "LoadButton");
        assert_eq!(m.rt.mgr.current, Some(10));
        {
            let lml = m.lm_load_list.as_mut().unwrap();
            lml.set_scan(Box::new(|_| {
                Ok(vec![
                    ("lan_save_a.w3z".to_string(), false),
                    ("lan_save_b.w3z".to_string(), false),
                ])
            }));
            lml.loaded = false;
        }
        m.refresh();
        // 入场懒装载 `count>1` 自动选下标 1（`load_mode_root(…, true)`；E-0320 C2 同 e2e_t4）。
        assert_eq!(
            m.lm_load_list.as_ref().unwrap().browser.selected_row,
            Some(1)
        );
        click_test_control(&mut m, 10, "OKButton");
        assert_eq!(m.rt.mgr.current, Some(11));
        assert_eq!(m.lan_chatroom.as_ref().unwrap().return_screen, 10);
        // 交接只在 StartGame 臂登记（屏 10 OK 只创房进大厅）。
        assert!(m.play_handoff.is_none());

        click_test_control(&mut m, 11, "StartGameButton");
        assert_eq!(m.rt.mgr.current, Some(1));
        // 读档源世界交接（E-0338 增补 LMLOAD-EV S6 定谳：原版 `FUN_6f2dc570`
        // create/load **不分叉**，零装载请求填充／零会话生成／零通知——装载链经
        // 会话通道后继；LMLOAD-W R190 据此放宽 R185 的产品门 `return_screen != 10`）。
        // 读档局装载全链产品承载＝LMLOAD-SAVEDGAME-W（R191）：交接载荷携
        // `game_type_flags`（+0xa0 域）＝S3 读档源 `0x200` 字面，世界相位
        // `LoadSession` 按装载执行体存档局支路由；带门 bit9 命中不建玩家带
        // （EV2 事实⑫）。
        let handoff = m
            .play_handoff
            .as_ref()
            .expect("读档源 StartGame 应登记世界交接");
        assert!(
            handoff.request.gate_bit(),
            "请求 +0xc 门位（0x200 字面同值异域）"
        );
        assert_eq!(
            handoff.request.game_type_flags,
            crate::game_session::savedgame::SAVED_GAME_GATE_BIT,
            "读档源交接 game_type_flags=S3 0x200 字面（存档局路由触发位）"
        );
        let path = handoff.request.map_path.to_string_lossy().to_string();
        assert!(path.ends_with(".w3z"), "交接路径＝屏 10 选中存档：{path}");
        // 带门：读档源进入装载屏时 `enter_loading_screen(0x200)` 带门拒建玩家带
        // 且不注册就绪观察者（E-0287 EV2 事实⑫）；pending 已被屏 1 切入钩消费。
        let loading = m.loading.as_ref().expect("读档源装载屏运行态应在位");
        assert!(
            loading.band.is_none(),
            "读档源带门拒建玩家带（bit9 存档局位）"
        );
        assert!(
            !loading.ready_observer_armed,
            "读档源不注册就绪观察者（同门）"
        );
        assert!(
            loading.log.iter().any(|e| matches!(
                e,
                crate::glue::loadingpump::LoadingEvent::BandGateSavedGameSkipped {
                    game_type_flags: 0x200
                }
            )),
            "带门结构化拒绝事件在案（0x200）"
        );
        assert_eq!(m.loading_gate_pending, 0, "pending 已被屏 1 切入钩消费");
    }

    /// E-0338 存档读取交接验收（验收窗 2026-12-11）：屏 10 LMLoad case0→屏 11
    /// StartGame(k=0) 交接→组合根路径解析→`LoadSession` 存档局路由→WaitWorld→
    /// `WorldEntryChain::begin_world`=WorldInitialized。全程真实输入链（点击→
    /// 槽3 case→臂），不直调 helper 绕入口；组合根解析＝game_client main.rs
    /// `root.join(request.map_path)` 同序（安装根解析域文档化承载）。
    #[test]
    fn e2e_t9_lmload_savedgame_formal_entry_reaches_world_initialized() {
        if !test_corpus_ready() {
            return;
        }
        use std::num::NonZeroUsize;
        use std::path::Path;
        use std::sync::atomic::{AtomicU32, Ordering};

        static SEQ: AtomicU32 = AtomicU32::new(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        // 合成台（TEMP 子目录落盘——rust 进程写 TEMP 根 code 5 机器级护栏）：
        // 嵌入地图=真语料 BootyBay 提取；自产 .w3z 的 map_name=嵌入地图绝对路径
        // （读面单源 `savedgame::embedded_map_path` 域，链输入按存在门消费）。
        let corpus = Path::new(TEST_CORPUS);
        let mut archive =
            crate::mpq::Archive::open(&corpus.join("war3.mpq")).expect("war3.mpq 打开");
        let crypt = crate::mpq::CryptTable::new();
        let blob = archive
            .read_file(&crypt, b"(2)BootyBay.w3m")
            .expect("BootyBay 提取");
        let root = std::env::temp_dir().join(format!("lmload_savedgame_formal_{seq}"));
        let maps_dir = root.join("Maps");
        let save_dir = root.join("Save").join("Default");
        std::fs::create_dir_all(&maps_dir).expect("临时 Maps 目录建");
        std::fs::create_dir_all(&save_dir).expect("临时 Save 目录建");
        let map_abs = maps_dir.join("(2)BootyBay.w3m");
        std::fs::write(&map_abs, &blob).expect("临时容器写盘");
        let content = crate::save::SavegameContent {
            map: crate::save::MapSessionFace {
                map_name: map_abs.display().to_string().into_bytes(),
                w3i_version: 25,
                declared_player_slots: 2,
                session_paused: false,
            },
            slots: vec![Default::default(), Default::default()],
            timers: crate::save::TimerDomainFace {
                families: vec![Default::default(); 4],
                ..Default::default()
            },
            ..Default::default()
        };
        let save_bytes = crate::save::write_savegame(&content)
            .archive_bytes()
            .to_vec();
        let save_abs = save_dir.join("lan_save_b.w3z");
        std::fs::write(&save_abs, &save_bytes).expect("临时存档写盘");
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = Cleanup(root.clone());

        // 正式菜单输入链。
        let mut m = assemble_lan_test_menu();
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        for ch in "Jaina".chars() {
            assert!(m.feed_lan_char(ch));
        }
        click_test_control(&mut m, 8, "LoadButton");
        assert_eq!(m.rt.mgr.current, Some(10));
        {
            let lml = m.lm_load_list.as_mut().unwrap();
            lml.set_scan(Box::new(|_| {
                Ok(vec![
                    ("lan_save_a.w3z".to_string(), false),
                    ("lan_save_b.w3z".to_string(), false),
                ])
            }));
            lml.loaded = false;
        }
        m.refresh();
        assert_eq!(
            m.lm_load_list.as_ref().unwrap().browser.selected_row,
            Some(1),
            "入场懒装载 count>1 自动选下标 1（E-0320 C2）"
        );
        click_test_control(&mut m, 10, "OKButton");
        assert_eq!(m.rt.mgr.current, Some(11));
        assert_eq!(m.lan_chatroom.as_ref().unwrap().return_screen, 10);
        assert!(
            m.play_handoff.is_none(),
            "屏 10 OK 只创房进大厅（交接只在 StartGame 臂）"
        );

        click_test_control(&mut m, 11, "StartGameButton");
        assert_eq!(m.rt.mgr.current, Some(1));
        // 交接载荷：game_type_flags=0x200 字面（S3 读档源）＋gate_bit=true（+0xc 域）。
        let mut handoff = m
            .play_handoff
            .take()
            .expect("读档源 StartGame 应登记世界交接");
        assert!(handoff.request.gate_bit());
        assert_eq!(
            handoff.request.game_type_flags,
            crate::game_session::savedgame::SAVED_GAME_GATE_BIT,
            "读档源交接 game_type_flags=0x200 字面"
        );
        assert!(
            handoff.request.map_path.to_string_lossy().ends_with(".w3z"),
            "交接路径=屏 10 选中存档：{}",
            handoff.request.map_path.display()
        );
        // 已证实的会话注册和装载泵：load_request 登记（flags=0x200）＋GameStart
        // 观察者布防＋带门结构化拒绝（EV2 事实⑫）。
        {
            let loading = m.loading.as_ref().expect("读档源装载屏运行态");
            let req = loading.load_request.as_ref().expect("装载请求记录登记");
            assert_eq!(req.flags, crate::game_session::PLAY_REQUEST_GATE_BIT);
            assert!(
                req.map_path.ends_with(".w3z"),
                "泵请求路径=.w3z：{}",
                req.map_path
            );
            assert!(loading.game_start_observer_armed, "GameStart 观察者布防");
            assert!(loading.log.iter().any(|e| matches!(
                e,
                crate::glue::loadingpump::LoadingEvent::LoadRequestRegistered
            )));
            assert!(loading.log.iter().any(|e| matches!(
                e,
                crate::glue::loadingpump::LoadingEvent::GameStartObserverArmed
            )));
            assert!(
                loading.log.iter().any(|e| matches!(
                    e,
                    crate::glue::loadingpump::LoadingEvent::BandGateSavedGameSkipped {
                        game_type_flags: 0x200
                    }
                )),
                "带门 bit9 存档局位拒绝事件（EV2 事实⑫）"
            );
        }
        // 组合根路径解析（game_client main.rs 同序：相对路径按安装根接绝对）。
        handoff.request.map_path = root.join(&handoff.request.map_path);
        assert_eq!(
            handoff.request.map_path, save_abs,
            "组合根解析后=临时档真身"
        );
        // 会话装载入口：存档局路由（bit9 门→CSaveGame 读面→S5 安装记录→
        // 嵌入地图链）→ WaitWorld。
        let session = match crate::game_session::LoadSession::from_play_request(
            handoff.request,
            crate::game_session::LoadPolicy {
                base_files: &["war3map.w3i"],
            },
        )
        .run()
        {
            crate::game_session::StartOutcome::Started(s) => s,
            other => panic!("读档源请求应入会话，得 {other:?}"),
        };
        assert_eq!(
            session.origin(),
            crate::game_session::LoadOrigin::MenuPlay { gate_bit: true }
        );
        let face = session.saved_game().expect("存档局路由应落读档局会话面");
        assert_eq!(
            face.install.save_name_installed,
            save_abs.display().to_string(),
            "FUN_6f1bfba0 在场支安装值=交接存档路径"
        );
        assert_eq!(
            face.install.map_path_installed,
            map_abs.display().to_string(),
            "FUN_6f051310(FUN_6f1c62b0()) getter 二次安装域"
        );
        assert_eq!(face.content.slots.len(), 2, "存档内容 wire 面随行");
        assert!(session.transitions().iter().any(|t| matches!(
            t,
            crate::game_session::Transition::SaveRead { slots: 2, .. }
        )));
        assert!(session.transitions().iter().any(|t| matches!(
            t,
            crate::game_session::Transition::SavedGameInstall {
                save_name_present: true
            }
        )));
        assert_eq!(session.phase(), crate::glue::ingame::Phase::WaitWorld);
        assert_eq!(
            session.hud_snapshot().map_name,
            "Booty Bay",
            "嵌入地图链产物"
        );

        // 世界相位终门（E-0231 事实B 接缝；integration t3 同法）。
        struct GateOpenHost;
        impl crate::worldstart::WorldStartHost for GateOpenHost {
            fn world_init(&mut self) -> bool {
                true
            }
            fn gate_flag(&mut self) -> bool {
                true
            }
            fn session_switch_reset(&mut self) -> bool {
                true
            }
            fn gate_0x104(&mut self) -> bool {
                true
            }
            fn mapset_ready(&mut self) -> bool {
                true
            }
            fn jass_session(&mut self, _arg: u32, _extras_ok: bool) -> bool {
                true
            }
            fn rate_idx_param(&mut self) -> u32 {
                0
            }
            fn probe_0210a0(&mut self) -> bool {
                true
            }
            fn cgameui_present(&mut self) -> bool {
                true
            }
            fn in_game_mode(&mut self) -> bool {
                true
            }
            fn has_pending_result(&mut self) -> bool {
                false
            }
        }
        let mut chain =
            crate::world_entry::WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
        let mut host = GateOpenHost;
        chain
            .begin_world(&mut host, true, 0, 0)
            .expect("读档局会话世界启动编排过终门");
        assert_eq!(
            chain.chain_phase(),
            crate::world_entry::ChainPhase::WorldInitialized,
            "世界相位终门已过（.w3z 交接推进到世界相位）"
        );
    }

    /// E-0338 存档读取交接验收（验收窗 2026-12-11）：`(return_screen=10)` 下
    /// kind=1（Cancel 臂）与 kind=0（StartGame 臂）路径不混淆——Cancel 回屏 10
    /// 零交接零 pending 零装载屏（哨兵 0x11，E-0325 C5）；同态重入后 StartGame
    /// 照常交接 0x200（S3 读档源字面）。
    #[test]
    fn e2e_t10_lmload_kind0_start_and_kind1_cancel_do_not_cross() {
        if !test_corpus_ready() {
            return;
        }
        let mut m = assemble_lan_test_menu();
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        for ch in "Jaina".chars() {
            assert!(m.feed_lan_char(ch));
        }
        click_test_control(&mut m, 8, "LoadButton");
        assert_eq!(m.rt.mgr.current, Some(10));
        {
            let lml = m.lm_load_list.as_mut().unwrap();
            lml.set_scan(Box::new(|_| {
                Ok(vec![
                    ("lan_save_a.w3z".to_string(), false),
                    ("lan_save_b.w3z".to_string(), false),
                ])
            }));
            lml.loaded = false;
        }
        m.refresh();
        // kind=1：Cancel 臂回屏 10，零交接零 pending 零装载屏。
        click_test_control(&mut m, 10, "OKButton");
        assert_eq!(m.rt.mgr.current, Some(11));
        click_test_control(&mut m, 11, "CancelButton");
        assert_eq!(m.rt.mgr.current, Some(10));
        assert!(m.play_handoff.is_none(), "kind=1 退房零交接");
        assert_eq!(m.loading_gate_pending, 0, "kind=1 退房零带门 pending");
        assert!(m.loading.is_none(), "kind=1 退房未进装载屏");
        assert_eq!(
            m.lan_chatroom.as_ref().unwrap().return_screen,
            0x11,
            "退房消费后哨兵（E-0325 C5）"
        );
        // 同态重入：OK→11（ret=10）→StartGame（kind=0）→交接 0x200（不混淆）。
        click_test_control(&mut m, 10, "OKButton");
        assert_eq!(m.rt.mgr.current, Some(11));
        assert_eq!(m.lan_chatroom.as_ref().unwrap().return_screen, 10);
        click_test_control(&mut m, 11, "StartGameButton");
        assert_eq!(m.rt.mgr.current, Some(1));
        let handoff = m.play_handoff.take().expect("重入后 StartGame 应交接");
        assert_eq!(
            handoff.request.game_type_flags,
            crate::game_session::savedgame::SAVED_GAME_GATE_BIT,
            "kind=0 交接=存档局位（与 kind=1 退房路径分立）"
        );
        assert!(
            handoff.request.map_path.to_string_lossy().ends_with(".w3z"),
            "kind=0 交接路径仍=.w3z 选中存档"
        );
    }

    #[test]
    fn e2e_t5_chatroom_chat_echo_start_and_escape() {
        if !test_corpus_ready() {
            return;
        }
        use crate::game_input::source::InputOrigin;
        use crate::glue::evtrt::KeyFace;
        use crate::menuflow::runtime::InputReadings;
        use crate::menuflow::{mouse, window::route_editbox_press};
        use winit::keyboard::KeyCode;

        let mut m = assemble_lan_test_menu();
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        for ch in "Arthas".chars() {
            assert!(m.feed_lan_char(ch));
        }
        click_test_control(&mut m, 8, "CreateButton");
        {
            let lmc = m.lm_create_list.as_mut().unwrap();
            lmc.set_scan(Box::new(|_| {
                Ok(vec![("TurtleRock.w3x".to_string(), false)])
            }));
            lmc.loaded = false;
        }
        m.refresh();
        click_test_control(&mut m, 9, "PlayButton");
        assert_eq!(m.rt.mgr.current, Some(11));

        let click = |m: &mut crate::menuflow::runtime::MenuRuntime, x, y| {
            mouse::feed_move(m, true, x, y, true);
            let (x, y) = m.cursor.unwrap();
            for pressed in [true, false] {
                mouse::feed_button(m, InputOrigin::Host, 1, pressed, x as i32, y as i32);
            }
        };
        let press = |m: &mut crate::menuflow::runtime::MenuRuntime, code, text| {
            route_editbox_press(m, 0.0, &InputReadings::default(), code, text)
        };
        let rejected_before = m.tally.rejected;
        for (w, h) in [(800, 600), (1280, 720)] {
            m.resize_host(w, h);
            let slot = m.slots[11].as_ref().unwrap();
            let arena = &m.rt.mgr.arena;
            let root_name = arena.body(slot.root).fdf_name.as_deref();
            assert_eq!(root_name, Some("GameChatroom"));
            let ui = m.ui_scale_xy();
            let ov = m
                .lan_chatroom
                .as_ref()
                .unwrap()
                .build_render_overlay_xy(arena, &slot.tree, slot.root, m.host, ui);
            let rects =
                layout_px_rects_with_widgets_xy(arena, &slot.tree, slot.root, m.host, ui, &ov);
            let edit = find_rect_by_name(arena, &rects, "ChatEditBox").unwrap();
            let list = &m.frame.as_ref().unwrap().list;
            let drawn = list
                .quads
                .iter()
                .filter(|q| {
                    list.textures[q.texture as usize]
                        .to_ascii_lowercase()
                        .ends_with("bnet-inputbox-border.blp")
                })
                .map(|q| q.dst)
                .reduce(|a, b| {
                    [
                        a[0].min(b[0]),
                        a[1].min(b[1]),
                        a[2].max(b[2]),
                        a[3].max(b[3]),
                    ]
                })
                .expect("ChatEditBox inherited backdrop was drawn");
            println!(
                "CHAT-FOCUS-TEST host={w}x{h} scale={ui:?} root={root_name:?} edit={edit:?} drawn={drawn:?}"
            );
            // E-0325 增补三：高与锚来自两框及 StandardEditBoxTemplate 的胜出字段。
            let expected = [
                0.011_25 * ui.x,
                0.546_875 * ui.y,
                0.480_625 * ui.x,
                0.586_875 * ui.y,
            ];
            for (i, expected_edge) in expected.into_iter().enumerate() {
                assert!(
                    (edit[i] - expected_edge).abs() < 0.001,
                    "hit={edit:?} expected={expected:?}"
                );
                assert!(
                    (drawn[i] - expected_edge).abs() < 0.001,
                    "drawn={drawn:?} expected={expected:?}"
                );
            }
            // R160 探针点在绘制矩形上方（文本区）：E-0244④＋增补七事实㉓ 舞步＝槽43
            // 试接走改派路自拒（域B bit7，slot55 站 0x6f2bcea5-b0）⇒点击文本区不清焦
            // ＋键入仍入编辑框（CHATFOCUS-W R174 勘正；原断言 focused=false／键入被拒
            // ＝无条件 set_focused(hit) 残留模型）。
            click(&mut m, (191 * w / 800) as i32, (336 * h / 600) as i32);
            assert!(m.lan_chatroom.as_ref().unwrap().chat_input.focused);
            assert!(press(&mut m, KeyCode::KeyX, Some("x")));
            assert_eq!(m.lan_chatroom.as_ref().unwrap().chat_input.text, "x");
            assert!(press(&mut m, KeyCode::Backspace, None));
            assert!(m.lan_chatroom.as_ref().unwrap().chat_input.text.is_empty());
            // 框内点击＝接受支（重申置焦＋光标帧显）。
            click(
                &mut m,
                ((drawn[0] + drawn[2]) * 0.5) as i32,
                ((drawn[1] + drawn[3]) * 0.5) as i32,
            );
            let input = &m.lan_chatroom.as_ref().unwrap().chat_input;
            assert!(input.focused && input.caret_visible);
        }
        assert!(press(&mut m, KeyCode::KeyG, Some("gl hfx")));
        assert_eq!(m.lan_chatroom.as_ref().unwrap().chat_input.text, "gl hfx");
        assert!(press(&mut m, KeyCode::Backspace, None));
        assert_eq!(m.lan_chatroom.as_ref().unwrap().chat_input.text, "gl hf");
        let log_start = m.rt.log.len();
        assert!(press(&mut m, KeyCode::Enter, None));
        assert!(m.rt.log[log_start..].iter().any(|event| matches!(
            event,
            crate::glue::evtrt::ActionEvent::Dispatched {
                screen: 11,
                case: 5,
                ..
            }
        )));
        let chat = m.lan_chatroom.as_ref().unwrap();
        // 历史＝单一缓存串（未解析）或行解析后的 ring（fontraster 档下 refresh 发射站已按
        // `+0x228` 解析并释放缓存）——两表示的色码前缀大小写归一后同值（E-0325 增补三契约 C5）。
        let line = format_chat_line("Arthas", "gl hf").to_ascii_uppercase();
        let history: Vec<String> = match chat.chat_area.cache_text() {
            Some(cache) => cache.split('\n').map(str::to_ascii_uppercase).collect(),
            None => chat
                .chat_lines_in_order()
                .iter()
                .map(|s| s.to_ascii_uppercase())
                .collect(),
        };
        assert_eq!(history, vec![line]);
        assert!(chat.chat_input.text.is_empty());
        assert_eq!(
            m.tally.rejected, rejected_before,
            "chat releases pair with handled presses"
        );

        m.resize_host(800, 600);
        m.feed_face(KeyFace::Escape, &InputReadings::default());
        assert_eq!(m.rt.mgr.current, Some(8));

        click_test_control(&mut m, 8, "CreateButton");
        click_test_control(&mut m, 9, "PlayButton");
        assert_eq!(m.rt.mgr.current, Some(11));
        click_test_control(&mut m, 11, "StartGameButton");
        assert_eq!(m.rt.mgr.current, Some(1));
        // 世界交接（第二生产调用点，2026-12-11 补承）：StartGame 臂同 Skirmish Play
        // 形登记 `play_handoff`（E-0323 C5 世界交接＋E-0229 面2⑧ 启动体尾世界启动面；
        // 载图验收窗沿留「LAN StartGame 臂记录不验收」闭合）——请求=大厅地图＋门位
        // 0x200＋创房高级选项旗标随行；菜单相位终止→组合根 `from_play_request` 进
        // 世界相位（游戏界面）。
        let handoff = m
            .play_handoff
            .as_ref()
            .expect("LAN StartGame 应登记世界交接");
        assert!(
            handoff.request.gate_bit(),
            "请求 +0xc 门位（E-0229 面2⑤ 档内路径探测形）"
        );
        let handoff_map = handoff.request.map_path.to_string_lossy().to_string();
        assert!(
            !handoff_map.is_empty()
                && (handoff_map.ends_with(".w3m") || handoff_map.ends_with(".w3x")),
            "交接路径=大厅选中地图（新对局域；非存档路径）：{handoff_map}"
        );
    }

    #[test]
    fn e2e_t6_dialog_ok_click_closes_and_lmcreate_wheel_scrolls() {
        if !test_corpus_ready() {
            return;
        }
        let mut m = assemble_lan_test_menu();
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        assert_eq!(m.rt.mgr.current, Some(8));

        // 1. 空玩家名点 CreateButton 弹出 DialogWar3，验证 DialogText 与 DialogButtonOK 矩形存在且左键点击 OK 可关闭。
        click_test_control(&mut m, 8, "CreateButton");
        assert!(m.dialog_visible(), "空玩家名应弹出 DialogWar3");
        let (dtree, droot) = (
            m.dialog_tree.as_ref().expect("dialog_tree"),
            m.dialog_root.expect("dialog_root"),
        );
        let dlg_ov = WidgetRenderOverlay {
            enable_adaptive_text: true,
            ..Default::default()
        };
        let drects = layout_px_rects_with_widgets(
            &m.rt.mgr.arena,
            dtree,
            droot,
            m.host,
            m.ui_scale(),
            &dlg_ov,
        );
        let text_r = find_rect_by_name(&m.rt.mgr.arena, &drects, "DialogText")
            .or_else(|| find_rect_by_name(&m.rt.mgr.arena, &drects, "DialogWar3"))
            .expect("DialogWar3 应解算 DialogText 或根矩形");
        assert!(text_r[2] > text_r[0] && text_r[3] > text_r[1]);
        let ok_r = find_rect_by_name(&m.rt.mgr.arena, &drects, "DialogButtonOK")
            .or_else(|| find_rect_by_name(&m.rt.mgr.arena, &drects, "DialogButtonOKBackdrop"))
            .expect("DialogWar3 应解算 DialogButtonOK 矩形");
        assert!(ok_r[2] > ok_r[0] && ok_r[3] > ok_r[1]);
        let cx = ((ok_r[0] + ok_r[2]) * 0.5) as i32;
        let cy = ((ok_r[1] + ok_r[3]) * 0.5) as i32;
        crate::menuflow::mouse::feed_button(
            &mut m,
            crate::game_input::source::InputOrigin::Host,
            1,
            true,
            cx,
            cy,
        );
        crate::menuflow::mouse::feed_button(
            &mut m,
            crate::game_input::source::InputOrigin::Host,
            1,
            false,
            cx,
            cy,
        );
        assert!(!m.dialog_visible(), "鼠标点击 DialogButtonOK 应关闭弹窗");

        // 2. 输入玩家名并切入屏 9 LMCreate，注入多地图验证滚轮向下滚动（feed_wheel 覆盖屏 9）。
        for ch in "Jaina".chars() {
            assert!(m.feed_lan_char(ch));
        }
        click_test_control(&mut m, 8, "CreateButton");
        assert_eq!(m.rt.mgr.current, Some(9));
        {
            let lmc = m.lm_create_list.as_mut().unwrap();
            lmc.set_scan(Box::new(|_| {
                Ok((0..30).map(|i| (format!("Map{i:02}.w3x"), false)).collect())
            }));
            lmc.loaded = false;
        }
        m.refresh();
        let before = m.lm_create_list.as_ref().unwrap().first_visible;
        crate::menuflow::mouse::feed_wheel(&mut m, 200, -120);
        let after = m.lm_create_list.as_ref().unwrap().first_visible;
        assert!(
            after > before,
            "屏 9 地图列表应响应向下滚轮（before={before}, after={after}）"
        );
    }

    /// E-0315 C5 光标面（M-CARET-W，2026-12-05）：屏 8 玩家名框入屏即聚焦（`LanJoinState`
    /// 缺省＝`FUN_6f0b0260(1)` 终态），`MenuRuntime::pump_case_timers` 每帧推进槽 11
    /// `FUN_6f0afbe0`——累加每满 0.5 s 翻转一次光标显隐并重走画面；点编辑框外失焦后不再
    /// 推进；点回编辑框光标立显、相位归零。`fontraster` 门内另验画面载体：可见相文本容器内
    /// 有且仅有一个窄条字形 quad（`'|'`），隐相/失焦无。
    #[test]
    fn e2e_t7_lmjoin_caret_blinks_through_case_timer_pump() {
        if !test_corpus_ready() {
            return;
        }
        type Menu = crate::menuflow::runtime::MenuRuntime;
        fn state(m: &Menu) -> (bool, bool, f32) {
            let eb = &m.lan_join.as_ref().expect("lan_join").player_name;
            (eb.focused, eb.caret_visible, eb.blink_acc)
        }
        /// 屏 8 玩家名框像素矩形（自适应文本叠层布局——编辑框矩形须带叠层才可解）。
        fn editbox_rect(m: &Menu) -> [f32; 4] {
            let slot = m.slots[8].as_ref().expect("screen 8 slot");
            let ov = WidgetRenderOverlay::adaptive(None);
            let rects = layout_px_rects_with_widgets(
                &m.rt.mgr.arena,
                &slot.tree,
                slot.root,
                m.host,
                m.ui_scale(),
                &ov,
            );
            find_rect_by_name(&m.rt.mgr.arena, &rects, "PlayerNameEditBox")
                .expect("PlayerNameEditBox")
        }
        /// 鼠标左键按下＋抬起（宿主源）。
        fn press_at(m: &mut Menu, x: i32, y: i32) {
            for down in [true, false] {
                crate::menuflow::mouse::feed_button(
                    m,
                    crate::game_input::source::InputOrigin::Host,
                    1,
                    down,
                    x,
                    y,
                );
            }
        }
        /// 文本容器（编辑框按 0.009 边框内缩）内的窄条 quad 数——`'|'` 字形判据
        /// （边框贴片全在容器外的边带、背板贴片整框宽，皆不入计）。
        #[cfg(feature = "fontraster")]
        fn caret_quad_count(m: &Menu) -> usize {
            let eb = editbox_rect(m);
            let inset = 0.009 * m.ui_scale();
            let c = [
                eb[0] + inset - 0.5,
                eb[1] + inset - 0.5,
                eb[2] - inset + 0.5,
                eb[3] - inset + 0.5,
            ];
            m.frame
                .as_ref()
                .expect("frame visual")
                .list
                .quads
                .iter()
                .filter(|q| {
                    let d = q.dst;
                    d[0] >= c[0]
                        && d[2] <= c[2]
                        && d[1] >= c[1]
                        && d[3] <= c[3]
                        && d[2] - d[0] <= 4.0
                })
                .count()
        }

        let mut m = assemble_lan_test_menu();
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        assert_eq!(m.rt.mgr.current, Some(8));
        // 入屏即聚焦：光标立显、相位 0。
        assert_eq!(state(&m), (true, true, 0.0));
        #[cfg(feature = "fontraster")]
        assert_eq!(
            caret_quad_count(&m),
            1,
            "聚焦可见相：容器内恰一个 '|' 字形 quad"
        );

        // 泵（首拍记时基 dt=0）：0.25 s 未满周期不翻转；再 0.25 s 恰满 0.5 s → 隐并重走画面。
        assert_eq!(m.pump_case_timers(10.0), 0);
        assert_eq!(m.pump_case_timers(10.25), 0);
        assert_eq!(state(&m), (true, true, 0.25));
        let epoch0 = m.visual_epoch;
        assert_eq!(m.pump_case_timers(10.5), 0);
        assert_eq!(state(&m), (true, false, 0.0));
        assert!(m.visual_epoch > epoch0, "光标翻转应重走画面");
        #[cfg(feature = "fontraster")]
        assert_eq!(caret_quad_count(&m), 0, "闪烁隐相：无光标 quad");

        // 再 0.5 s → 显。
        assert_eq!(m.pump_case_timers(11.0), 0);
        assert_eq!(state(&m), (true, true, 0.0));

        // 键入 3 字后点空白处（编辑框外）＝舞步形零焦点写：焦点保持、光标照常闪烁
        // （MENU-FOCUS3-W 勘正旧粗模型「空白处失焦」——E-0244④ 屏根链＝CSimpleFrame
        // 槽14 rect 自测无子命中无舞步／CScreenFrame thunk 尾跳 fire，空白处按下不变
        // 焦点；断言随证据改写＝R177 window.rs T5b/T6 先例）。旧模型此处泵 2 s 断言
        // 停摆＝(false,false)；现按焦点保持断言闪烁机照常推进（单调时间线逐半周期）。
        for ch in "abc".chars() {
            assert!(m.feed_lan_char(ch));
        }
        let eb = editbox_rect(&m);
        press_at(&mut m, 10, 10);
        assert!(10.0 < eb[0] || 10.0 > eb[2], "测试点须在编辑框外");
        assert_eq!(
            state(&m),
            (true, true, 0.0),
            "空白处按下＝零焦点写⇒焦点保持（光标显、相位沿留）"
        );
        assert_eq!(m.pump_case_timers(11.25), 0);
        assert_eq!(state(&m), (true, true, 0.25), "焦点保持⇒相位照常累积");
        assert_eq!(m.pump_case_timers(11.5), 0);
        assert_eq!(state(&m), (true, false, 0.0), "焦点保持⇒0.5 s 满周期翻隐");
        assert_eq!(m.pump_case_timers(12.0), 0);
        assert_eq!(state(&m), (true, true, 0.0), "焦点保持⇒再 0.5 s 翻显");

        // 点回 PlayerNameEditBox（按下槽 14 → `FUN_6f0b0260(1)`）：光标立显、相位归零；
        // 泵 0.5 s 再翻隐。
        press_at(
            &mut m,
            ((eb[0] + eb[2]) * 0.5) as i32,
            ((eb[1] + eb[3]) * 0.5) as i32,
        );
        assert_eq!(state(&m), (true, true, 0.0));
        assert_eq!(m.pump_case_timers(12.25), 0);
        assert_eq!(m.pump_case_timers(12.5), 0);
        assert_eq!(state(&m), (true, false, 0.0));
    }

    /// 2026-12-08 用户报障：局域网玩家名称输入框（`PlayerNameEditBox`）输入中文显示方框。
    ///
    /// 根因＝编辑框出字站传主 face（FRIZQT 无汉字 ⇒ `.notdef` 方块）；编辑框主文字帧
    /// `+0x254` 无帧字体名（E-0334 事实①/契约 C1·C4）落**缺省档**，中文语料
    /// `UI\war3skins.txt` `[Default]` 六键全部＝`Fonts\dfst-m3u.ttf`（E-0275 事实②/⑦）
    /// ⇒ 缺省档出字面应由 CJK face 承接（用户令 2026-11-19「跟随本机实测行为」）。
    ///
    /// 判据（图集放置键＝字形像素来源，不依赖视觉判读）：带面标记键（bit31）的「玩」
    /// 「家」字形有放置，且主 face 无同字放置——修复前（编辑框走主 face）恰相反。
    #[cfg(feature = "fontraster")]
    #[test]
    fn e2e_lmjoin_player_name_chinese_glyphs_come_from_cjk_face() {
        if !test_corpus_ready() {
            return;
        }
        let mut m = assemble_lan_test_menu();
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        assert_eq!(m.rt.mgr.current, Some(8));
        for ch in "玩家".chars() {
            assert!(m.feed_lan_char(ch), "玩家名输入框应接受中文 {ch}");
        }
        assert_eq!(m.lan_join.as_ref().unwrap().player_name.text, "玩家");
        let f = m.font.as_ref().expect("fontraster 门内应有 FontRuntime");
        assert!(
            f.cjk_cache.is_some(),
            "CJK face 应装载成功（Fonts\\dfst-m3u.ttf）"
        );
        // 旧锚核实（2026-12-08 MENU-FONT-W，E-0334 增补 MENU-EV9 §A / E2.chain_600_stdroot）：
        // 屏 8 屏根 `LocalMultiplayerJoin` 继承 `StandardFrameTemplate`（`FrameFont "MasterFont", 0.015`），
        // `PlayerNameEditBox` 出字走屏根继承链分支 2（Y=600 句柄回算高 `0x3c75c290` / 15px，替代旧缺省档 0.012 / 12px）。
        let viewport_y = m.host.c[2] - m.host.c[0];
        let (expected_px, expected_h_ui) = screen_root_quantized_height_ui(0.015, viewport_y);
        let px_h = crate::font::metrics::pixel_height_e0236(
            expected_h_ui * m.ui_scale(),
            crate::menuflow::MENU_Y_SCALE,
        );
        assert_eq!(
            px_h as u32, expected_px,
            "Y={viewport_y} 屏根分支 2 像素高应为 15px"
        );
        let atlas = f.atlas.borrow();
        for ch in ['玩', '家'] {
            let key_cjk = crate::render::glyph_cache_key(px_h, ch) | (1u32 << 31);
            let key_main = crate::render::glyph_cache_key(px_h, ch);
            assert!(
                atlas.placement(key_cjk).is_some(),
                "{ch}@{px_h}: 编辑框字形应由 CJK face 出字（带面标记键有放置）"
            );
            assert!(
                atlas.placement(key_main).is_none(),
                "{ch}@{px_h}: 编辑框字形不应走主 face（FRIZQT 缺字方块）"
            );
        }
    }

    /// MENU-EV9（契约 MF-2 / MF-3）活 `MenuRuntime` 端到端验收：
    /// 1. 屏 2 `MainMenuFrame` 版本串 `"1.27.0.52240"`（类III 无名代码建帧）走屏根分支 2
    ///    `dfst @ 15px`（图集带 bit31 键，不走 FRIZQT 主面）；
    /// 2. 屏 11 `GameChatroom ChatEditBox` 经 `UI\MiscUI.txt`＋`FUN_6f2a1f40` 换接（`0.015` / 15px）：
    ///    偏好 `0x4e = 0`（`ChatFont0 = dfst`）出中文 `"聊天"` 落 bit31 槽；
    ///    偏好 `0x4e = 2`（`ChatFont2 = frizqt__`）出 `"zz"` 落 FRIZQT 主面（无 bit31）。
    #[cfg(feature = "fontraster")]
    #[test]
    fn e2e_version_string_dfst_and_screen11_chat_editbox_pref_4e_switch() {
        if !test_corpus_ready() {
            return;
        }
        let mut m = assemble_lan_test_menu();
        assert_eq!(m.rt.mgr.current, Some(2));
        assert_eq!(
            m.misc_ui.font_texture.as_deref(),
            Some("dfst-m3u.ttf"),
            "装配期应装载 UI\\MiscUI.txt"
        );
        {
            let f = m.font.as_ref().expect("fontraster 门内应有 FontRuntime");
            let atlas = f.atlas.borrow();
            for ch in ['1', '2', '7', '0', '5', '4', '.'] {
                let key_cjk = crate::render::glyph_cache_key(15, ch) | (1u32 << 31);
                let key_main = crate::render::glyph_cache_key(15, ch);
                assert!(
                    atlas.placement(key_cjk).is_some(),
                    "版本串 {ch}@15 应由 dfst (bit31) 出字"
                );
                assert!(
                    atlas.placement(key_main).is_none(),
                    "版本串 {ch}@15 不应走 FRIZQT 主面"
                );
            }
        }
        // 进入屏 11（pref 0x4e 缺省 0 → ChatFont0 = Fonts\dfst-m3u.ttf @ 0.015 / 15px）
        m.switch_with_audio(11, "test-screen11-pref0");
        assert_eq!(m.rt.mgr.current, Some(11));
        assert_eq!(
            m.lan_chatroom.as_ref().unwrap().chat_font_path,
            "Fonts\\dfst-m3u.ttf"
        );
        for ch in "聊天".chars() {
            assert!(m.feed_lan_char(ch));
        }
        m.refresh();
        {
            let f = m.font.as_ref().unwrap();
            let atlas = f.atlas.borrow();
            for ch in ['聊', '天'] {
                let key_cjk = crate::render::glyph_cache_key(15, ch) | (1u32 << 31);
                let key_main = crate::render::glyph_cache_key(15, ch);
                assert!(
                    atlas.placement(key_cjk).is_some(),
                    "屏 11 pref 0 {ch}@15 应走 dfst (bit31)"
                );
                assert!(
                    atlas.placement(key_main).is_none(),
                    "屏 11 pref 0 {ch}@15 不应走主面"
                );
            }
        }
        // 切偏好 0x4e = 2 → ChatFont2 = Fonts\frizqt__.ttf，重入屏 11 应走 FRIZQT 主面
        m.rt.prefs
            .write_int(crate::font::misc_ui::CHAT_FONT_PREF_ID, 2);
        m.switch_with_audio(11, "test-screen11-pref2");
        assert_eq!(
            m.lan_chatroom.as_ref().unwrap().chat_font_path,
            "Fonts\\frizqt__.ttf"
        );
        if let Some(chat) = m.lan_chatroom.as_mut() {
            chat.chat_input.set_text("zz");
        }
        m.refresh();
        {
            let f = m.font.as_ref().unwrap();
            let atlas = f.atlas.borrow();
            let key_main = crate::render::glyph_cache_key(15, 'z');
            let key_cjk = key_main | (1u32 << 31);
            assert!(
                atlas.placement(key_main).is_some(),
                "屏 11 pref 2 'z'@15 应走 FRIZQT 主面"
            );
            assert!(
                atlas.placement(key_cjk).is_none(),
                "屏 11 pref 2 'z'@15 不应走 CJK bit31 槽"
            );
        }
    }

    /// MENU-CHAT-FONTS-W（MENU-EV10 契约①／MENU-EV11 契约①消费）活 `MenuRuntime`
    /// 端到端验收：屏 11 `GameChatroom ChatEditBox` 偏好 `0x4e` 五档切档出字——
    /// 1/3/4 档（dffn_b31／tt5500m_／DFHeiMd）各走自有 face 图集键族（不再折入
    /// 同一 CJK cache）＋切回档 0 重入不重打包。
    #[cfg(feature = "fontraster")]
    #[test]
    fn e2e_screen11_chat_font_tiers_1_3_4_and_reentry() {
        use crate::render::glyph_cache_key;
        const TAG_DFFN: u32 = 0x4000_0000;
        const TAG_TT5500: u32 = 0xC000_0000;
        const TAG_DFHEIMD: u32 = 0x2000_0000;
        const TAG_DFST: u32 = 1 << 31;
        if !test_corpus_ready() {
            return;
        }
        let mut m = assemble_lan_test_menu();
        {
            let f = m.font.as_ref().expect("fontraster 门内应有 FontRuntime");
            assert!(
                f.chat_extra.iter().all(|c| c.is_some()),
                "三档扩展 chat face 应装载成功（dffn_b31/tt5500m_/DFHeiMd）"
            );
        }

        // 档 1（dffn_b31，繁中面 13068 汉字——MENU-EV11 §A.5）：'中' 落 0x4000_0000 槽。
        m.rt.prefs
            .write_int(crate::font::misc_ui::CHAT_FONT_PREF_ID, 1);
        m.switch_with_audio(11, "test-screen11-pref1");
        assert_eq!(
            m.lan_chatroom.as_ref().unwrap().chat_font_path,
            "Fonts\\dffn_b31.ttf"
        );
        assert!(m.feed_lan_char('中'));
        m.refresh();
        {
            let f = m.font.as_ref().unwrap();
            let atlas = f.atlas.borrow();
            assert!(
                atlas
                    .placement(glyph_cache_key(15, '中') | TAG_DFFN)
                    .is_some(),
                "屏 11 pref 1 '中'@15 应走 dffn_b31 face（0x4000_0000 槽）"
            );
            assert!(
                atlas
                    .placement(glyph_cache_key(15, '中') | TAG_DFST)
                    .is_none(),
                "屏 11 pref 1 '中'@15 不应折入 dfst bit31 槽"
            );
        }

        // 档 3（tt5500m_，繁中面无简体——MENU-EV11 §A.5）：'中' 落 0xC000_0000 槽，
        // 与档 1 的繁中 face 分流（同码点两繁中 face 独立身份）。
        m.rt.prefs
            .write_int(crate::font::misc_ui::CHAT_FONT_PREF_ID, 3);
        m.switch_with_audio(11, "test-screen11-pref3");
        assert_eq!(
            m.lan_chatroom.as_ref().unwrap().chat_font_path,
            "Fonts\\tt5500m_.ttf"
        );
        if let Some(chat) = m.lan_chatroom.as_mut() {
            chat.chat_input.set_text("中");
        }
        m.refresh();
        {
            let f = m.font.as_ref().unwrap();
            let atlas = f.atlas.borrow();
            assert!(
                atlas
                    .placement(glyph_cache_key(15, '中') | TAG_TT5500)
                    .is_some(),
                "屏 11 pref 3 '中'@15 应走 tt5500m_ face（0xC000_0000 槽）"
            );
        }

        // 档 4（DFHeiMd，韩文面 11172——MENU-EV11 §A.5）：'가' 落 0x2000_0000 槽。
        m.rt.prefs
            .write_int(crate::font::misc_ui::CHAT_FONT_PREF_ID, 4);
        m.switch_with_audio(11, "test-screen11-pref4");
        assert_eq!(
            m.lan_chatroom.as_ref().unwrap().chat_font_path,
            "Fonts\\DFHeiMd.ttf"
        );
        if let Some(chat) = m.lan_chatroom.as_mut() {
            chat.chat_input.set_text("가");
        }
        m.refresh();
        {
            let f = m.font.as_ref().unwrap();
            let atlas = f.atlas.borrow();
            assert!(
                atlas
                    .placement(glyph_cache_key(15, '가') | TAG_DFHEIMD)
                    .is_some(),
                "屏 11 pref 4 '가'@15 应走 DFHeiMd face（0x2000_0000 槽）"
            );
        }

        // 切回档 0（dfst）：'聊' 走 bit31 槽；再 refresh（切档重入）＝图集放置
        // 不增（命中不重打包）。
        m.rt.prefs
            .write_int(crate::font::misc_ui::CHAT_FONT_PREF_ID, 0);
        m.switch_with_audio(11, "test-screen11-pref0-back");
        assert_eq!(
            m.lan_chatroom.as_ref().unwrap().chat_font_path,
            "Fonts\\dfst-m3u.ttf"
        );
        if let Some(chat) = m.lan_chatroom.as_mut() {
            chat.chat_input.set_text("聊");
        }
        m.refresh();
        let len_after_first;
        {
            let f = m.font.as_ref().unwrap();
            {
                let atlas = f.atlas.borrow();
                assert!(
                    atlas
                        .placement(glyph_cache_key(15, '聊') | TAG_DFST)
                        .is_some(),
                    "屏 11 pref 0 '聊'@15 应走 dfst bit31 槽"
                );
                len_after_first = atlas.len();
            }
        }
        m.refresh();
        {
            let f = m.font.as_ref().unwrap();
            let atlas = f.atlas.borrow();
            assert_eq!(
                atlas.len(),
                len_after_first,
                "切档重入再刷新＝图集放置不增（命中不重打包）"
            );
        }
    }
}
