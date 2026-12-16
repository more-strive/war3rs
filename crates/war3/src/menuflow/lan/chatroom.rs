//! 局域网四屏·LanChatroomState（屏 11 会话大厅聊天/槽位/交接门；`menuflow::lan::chatroom`；
//! 2026-12-11 自 `lan.rs` 外移；E-0323⑤/E-0338 消费面；私有方法升 `pub(super)`＝原 lan 内私有等价）。

use super::*;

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
    pub minimap_source: super::super::minimap::MinimapImageSource,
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
    pub(in crate::menuflow) chat_scrollbar_pressed: Option<ScrollBarPartKind>,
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
    /// 对局开始倒计时承载态（`+0x1bc` 计数域＋武装位；E-0341 事实③④ 消费——
    /// COUNTDOWN-W R204；引擎定时器本体走 CaseTimer `(11, tag=2)` 域，见
    /// [`crate::menuflow::lan::countdown`]）。
    pub countdown: countdown::ChatroomCountdownState,
    /// 倒计时本地化格式串（assemble 期 `TIMER_COUNTDOWN` 解析——E-0341 事实④
    /// GlobalStrings.fdf 形 `|Cffff0000游戏将在|R%d|Cffff0000秒后开始…`；miss＝
    /// 引擎 dest 清空面＝空串，结构化行承载）。
    pub countdown_format: String,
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
            minimap_source: super::super::minimap::MinimapImageSource::Cleared,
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
            countdown: countdown::ChatroomCountdownState::default(),
            // 语料 miss＝空串（引擎 `FUN_6f090b00` dest 清空面；assemble 期
            // `TIMER_COUNTDOWN` 解析覆写）。
            countdown_format: String::new(),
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
        // 倒计时承载态同 ctor 形复位（E-0341 事实③ 计数域构造零基——COUNTDOWN-W R204）。
        self.countdown.reset();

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
        self.minimap_source = super::super::minimap::MinimapImageSource::Cleared;
        self.teamsetup_ui.close_popup();
        self.teamsetup_ui.hovered_header = None;
    }

    /// 写入地图大厅元信息（`.w3i`＋`war3map.wts` 自定义势力/初始槽位）与归档小地图源。
    ///
    /// 若 `apply_meta_slots` 为真且 `meta.slots` 非空，则按 `.w3i` 声明重建槽位带，并将房主
    /// （`player_id = 1`）安置到首个开放槽（无开放槽则退落槽 0）。
    pub fn set_lobby_meta_and_minimap(
        &mut self,
        meta: Option<crate::glue::mapinfo::MapLobbyMeta>,
        minimap: super::super::minimap::MinimapImageSource,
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
        // 倒计时承载态同 ctor 形复位（E-0341 事实③；COUNTDOWN-W R204）。
        self.countdown.reset();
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

    pub(in crate::menuflow) fn consume_chat_editbox_release(&mut self) -> bool {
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

    pub(in crate::menuflow) fn cancel_chat_editbox_press(&mut self) {
        self.chat_editbox_pressed = false;
    }

    /// 增/减钮释放＝槽 15 通知支（E-0325 增补六事实⑰，MENU-INPUT-W W1）：域B bit2→
    /// fire 0x40090065（站 0x6f0bee34）→桶 0x40090065→token 写回 [事件+8]=0x40110066
    /// →slot3 `FUN_6f0aba60` 撤武装（转录面 `scrollbar_slot3` ReleaseNotify 臂）。
    /// 捕获语义＝释放路由回按下目标（E-0244 事实③ 三级链 capture 首位，MENU-EV3 勘误
    /// 序）——释放位置不回测。返回是否消费（按下部件登记在场才算）。
    pub(in crate::menuflow) fn consume_chat_scrollbar_release(&mut self) -> bool {
        if self.chat_scrollbar_pressed.take().is_none() {
            return false;
        }
        self.chat_area.scrollbar_slot3(BTN_TOKEN_RELEASE);
        true
    }

    /// 焦点丢失侧撤防（E-0174 WM_ACTIVATE→按钮掩码清）：按下登记清＋撤武装停泵
    /// （armed=0、累计清零＝`FUN_6f0ab860` tick 0.0 支）。WM_ACTIVATE 后按住位的
    /// 续行为＝运行期面沿留（E-0244 未决②族），撤武装为本面最小承载。
    pub(in crate::menuflow) fn cancel_chat_scrollbar_press(&mut self) {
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

    /// 屏 11 鼠标移动·几何版：弹窗项悬停＋自定义势力标题悬停（E-0287 增补 P 定谳②：
    /// 鼠标落在标题矩形内→高亮色、离开→主色；悬停态＝[`teamsetup_ui::
    /// TeamSetupUiState::hovered_header`]，composite 渲染消费）。容器矩形按宿主屏
    /// 布局现算（与按下链同源 `find_rect_by_name`）；模板缺席＝无标题可悬停。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_move_xy(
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
        let ts_px = if self.teamsetup_ui.template.is_some() {
            find_rect_by_name(arena, &rects, "TeamSetupContainer")
        } else {
            None
        };
        teamsetup_ui::handle_teamsetup_hover_xy(
            &mut self.teamsetup_ui,
            &self.slots,
            ts_px,
            ui_scale,
            self.map_lobby_meta.as_ref(),
            x,
            y,
        )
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
    pub(super) fn cycle_slot(&mut self, idx: usize, x: f32, container: [f32; 4]) {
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
            // 循环种族（菜单下标序＝`RACE_MENU_KEYS`）：
            // Random(0) -> Human(1) -> Orc(2) -> Undead(3) -> Night Elf(4)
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
        // 菜单下标→英文族名（序＝`glue::teamsetup::RACE_MENU_KEYS`：RANDOM/HUMAN/ORC/
        // UNDEAD/NIGHT_ELF；位码 4=NightElf、8=Undead——旧承载末两项写反，2026-12-14 勘正）。
        let race = match crate::glue::teamsetup::race_menu_index(s.race) {
            1 => "Human",
            2 => "Orc",
            3 => "Undead",
            4 => "Night Elf",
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

    /// 构建屏 11 `WidgetRenderOverlay`（局名行运行期文本＋聊天光标＋MapInfo 图标/小地图＋
    /// TeamSetup 槽位行）。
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
        // 局名行（E-0331 增补 GAMENAME-EV；`menuflow::lan::gamename`）：`GameNameValue`
        // 运行期文本＝slot55 尾步 `FUN_6f2a2540` 截断局名（字体/对齐/色取帧 FDF——
        // 右对齐贴行右缘、与标签同行）；旧 `runtime::refresh` 直发站已摘。
        self.apply_game_name_overlay(arena, tree, &rects, ui_scale, &mut ov);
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
                            // 屏 11 队伍槽行非列表框承载＝不裁剪。
                            highlight_clip_x1_px: None,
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
