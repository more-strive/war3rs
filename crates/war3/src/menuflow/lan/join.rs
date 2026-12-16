//! 局域网四屏·LanGameEntry/LanJoinState（`menuflow::lan::join`；2026-12-11 自 `lan.rs` 外移；
//! E-0323②/E-0331；私有方法升 `pub(super)`＝原 lan 内私有等价可见域）。

use super::*;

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
    /// 反向滚动条状态机（`ListScrollState`＝5/6/9/10/13/14 列表滚轮同源承载；
    /// 滚轮臂＝E-0322④ `CListBoxWar3` vt[19] `FUN_6f297b00` 族——2026-12-15 R394
    /// 屏 8 滚轮路由刀；`first_visible` 为其投影字段）。
    pub scroll: ListScrollState,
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
    pub(super) selection_synced: Option<usize>,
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
            scroll: ListScrollState::new(),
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
                // 命中带＝槽 72 钉面四向内缩带（屏 9 同式先例＝maplist/input.rs；
                // E-0169 增补 S9ROWS-EV 行锚公式：行 x＝+0x204、首行顶＝容器顶++0x200）。
                let inset_x = LIST_BOX_INSET_UI * ui_scale.x;
                let inset_y = LIST_BOX_INSET_UI * ui_scale.y;
                let hit_band = [
                    gl_rect[0] + inset_x,
                    gl_rect[1] + inset_y,
                    gl_rect[2] - inset_x,
                    gl_rect[3] - inset_y,
                ];
                if let Some(row) =
                    hit_test_row(hit_band, row_h, self.first_visible, self.games.len(), x, y)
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

    /// 屏 8 滚轮（E-0322④ 滚轮臂族；容量＝槽 72 钉面公式带四向内缩；状态机
    /// `ListScrollState` 与文件列表屏同源——R394 屏 8 滚轮路由刀）。返回是否消费。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_wheel(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
        delta: i32,
    ) -> bool {
        self.handle_wheel_xy(arena, tree, root, host, UiScale::uniform(ui_scale), delta)
    }

    /// 分轴定标版 [`Self::handle_wheel`]。
    pub fn handle_wheel_xy(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        delta: i32,
    ) -> bool {
        let base = WidgetRenderOverlay::adaptive(None);
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &base);
        let Some(lr) = find_rect_by_name(arena, &rects, "GameListContainer") else {
            return false;
        };
        let cap = listbox_layout::visible_cap_ui((lr[3] - lr[1]) / ui_scale.y);
        self.scroll.sync_window(self.games.len(), cap);
        let consumed = self.scroll.handle_wheel(delta);
        self.first_visible = self.scroll.first_visible();
        consumed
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
            // 屏 8＝`CListBoxWar3` 槽 72 钉面（E-0169 增补 S9ROWS-EV Q1/Q2 行锚公式与
            // 容量式；ListBoxWar3.fdf 子屏＝E-0331 事实② 按名建帧锚定
            // `GameListContainer`。2026-12-15 R379 沿留① 屏 8 行几何钉面刀——屏 9
            // 同式先例＝S9ROWS-W/R378）。
            let cap = listbox_layout::visible_cap_ui((gl_rect[3] - gl_rect[1]) / ui_scale.y);
            let sel_bg = argb_to_rgba_f32(COLOR_SEL_HIGHLIGHT_BG);
            // slot-71 可见性门后状态（E-0169 增补二）＝行窗段宽度支滚动条状态输入
            // （增补三 消费 LISTLAYOUT-W；启用位产品恒真 ⇒ count>cap 单变量承载）。
            let scrollbar_active = self.games.len() > cap;
            // 高亮右界＝滚动条帧左缘：active 支行帧已收窄到滚动条帧左缘 ⇒ 裁剪界
            // 退化为行右缘恒等（保留作带缘文档）；hidden 支行帧全宽（0x6f28e8ce-d6
            // 无滚动条支）⇒ 高亮 SetAllPoints 全宽无带可裁 ⇒ None。
            let highlight_clip_x1_px = if scrollbar_active {
                Some(listbox_layout::highlight_clip_x1_px(gl_rect[2], ui_scale))
            } else {
                None
            };
            for (slot_i, (idx, g)) in self
                .games
                .iter()
                .enumerate()
                .skip(self.first_visible)
                .take(cap)
                .enumerate()
            {
                let row_px = listbox_layout::row_rect_px_xy_scrolled(
                    gl_rect,
                    ui_scale,
                    slot_i,
                    scrollbar_active,
                );
                let selected = self.selected_game == Some(idx);
                ov.map_list_rows.push(MapListRowOverlay {
                    row_px,
                    // 行图标＝零宽占位（屏 8 行帧＝`CListBoxItemWar3`，ctor 零
                    // +0x1e4..+0x1f4 子帧域＝无图标/高亮/角标子帧，E-0169 增补 Q1；
                    // 发射站零宽矩形不入 quad）。
                    icon_px: [row_px[0], row_px[1], row_px[0], row_px[3]],
                    icon_tex: "",
                    selected,
                    sel_bg_color: sel_bg,
                    highlight_clip_x1_px,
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
