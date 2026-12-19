//! MenuRuntime·角层媒体时长/用例定时器泵/编辑框光标/聊天滚动条连击（`impl MenuRuntime` 分文件承载，2026-12-11 自 `runtime.rs` 外移）。

use super::*;

impl MenuRuntime {
    /// 按角层序列请求查询真实媒体时长秒数（E-0306 增补二事实㉓×E-0270 事实⑤）：
    /// 通过 [`crate::seqreq::SequenceQueue::submit`] 对已装配的真实角层模型
    /// （`TopLeftPanel-Expansion.mdx` / `TopRightPanel-Expansion.mdx`）元数据求取
    /// 首候选时长；层模型缺席或零匹配时返回 `0.0`（走 `FUN_6f7c0480` 媒体缺席停摆臂）。
    pub fn query_corner_media_duration(&self, layer: u8, ids: &[u32]) -> f32 {
        use super::super::cornerseq::{LAYER_CORNERS, LAYER_TOP_LEFT, LAYER_TOP_RIGHT};

        let slots: &[usize] = match layer {
            LAYER_TOP_LEFT => &[0],
            LAYER_TOP_RIGHT => &[1],
            LAYER_CORNERS => &[0, 1],
            _ => return 0.0,
        };
        let mut best = 0.0_f32;
        for &slot in slots {
            let Some(cm) = self.corner_models.get(slot) else {
                continue;
            };
            let duration = super::super::campfade::request_duration(&cm.seq_meta, ids);
            if duration > best {
                best = duration;
            }
        }
        best
    }

    /// 按站级序列请求查询屏 7 `SlidingDoors` 淡入淡出精灵（`[+0x3d4]`＝`Campaign-Fade.mdx`）
    /// 的真实媒体时长秒数（E-0270 增补·MENU-CAMPLOAD-EV 事实⑥×E-0306 事实⑲㉑；与
    /// [`Self::query_corner_media_duration`] 同型）：请求 id 单源
    /// `crate::glue::evtrt::CAMPAIGN_FADE_REQ_*`，经 `SequenceQueue::submit` 取首候选时长；
    /// 精灵模型缺席或零匹配时返回 `0.0`（走 `FUN_6f7c0480` 媒体缺席停摆臂）。
    pub fn query_campaign_fade_media_duration(&self, request_ids: &[u32]) -> f32 {
        super::super::campfade::request_duration(
            self.campaign_fade
                .as_ref()
                .map(|s| s.seq_meta.as_slice())
                .unwrap_or(&[]),
            request_ids,
        )
    }

    /// 同步目标屏各 CEventTimer tag 的真实媒体时长（E-0306 增补二事实㉓×E-0270⑤）。
    ///
    /// 注：屏 7 三 tag 的时长源＝`SlidingDoors` 淡入淡出精灵（`CCampaignMenu [+0x3d4]`＝
    /// `Campaign-Fade.mdx`，E-0270 增补·MENU-CAMPLOAD-EV 事实⑥，R514 接入）。旧注
    /// 「Campaign 3D 场景精灵 `[+0x3d4]` 未装配／`(7, 0x13)` 维持缺席 0.2s／`(7, 0x15)` 取
    /// 角层 Birth」为占位读法已撤——3D 背景精灵＝`CampaignBackdrop(+0x400)`，与定时器时长无涉。
    pub(in crate::menuflow) fn sync_timer_media_for_screen(&mut self, screen: u8) {
        use super::super::cornerseq::{CAMPAIGN_SCREEN, LAYER_TOP_LEFT, LAYER_TOP_RIGHT};
        match screen {
            2 => {
                let d_open = self.query_corner_media_duration(LAYER_TOP_LEFT, &[24, 0]);
                let d_close = self.query_corner_media_duration(LAYER_TOP_LEFT, &[24, 1]);
                self.rt.set_timer_media_duration(2, 0x0e, d_open);
                self.rt.set_timer_media_duration(2, 0x0f, d_close);
            }
            3 => {
                let d_open = self.query_corner_media_duration(LAYER_TOP_LEFT, &[23, 3]);
                let d_close = self.query_corner_media_duration(LAYER_TOP_LEFT, &[23, 3, 4]);
                self.rt.set_timer_media_duration(3, 0x11, d_open);
                self.rt.set_timer_media_duration(3, 0x12, d_close);
            }
            4 => {
                let d_exit = self.query_corner_media_duration(LAYER_TOP_RIGHT, &[7, 1]);
                let d_reload = self.query_corner_media_duration(LAYER_TOP_RIGHT, &[7, 1, 4]);
                self.rt
                    .set_timer_media_duration(4, crate::glue::cases::SP_EXIT_CASE, d_exit);
                self.rt.set_timer_media_duration(4, 0x1b, d_reload);
            }
            5 => {
                let d_open = self.query_corner_media_duration(LAYER_TOP_RIGHT, &[8, 3]);
                let d_close = self.query_corner_media_duration(LAYER_TOP_RIGHT, &[8, 3, 4]);
                self.rt.set_timer_media_duration(5, 4, d_open);
                self.rt.set_timer_media_duration(5, 5, d_close);
            }
            CAMPAIGN_SCREEN => {
                // E-0270 增补·MENU-CAMPLOAD-EV 事实⑥（R514）：站级序列请求 id 原样喂 submit
                // 取首候选时长——(7,0x13)←延迟路 `FUN_6f2ee7a0` {birth}；(7,0x15)←Back 拆卸支
                // `FUN_6f2ce650` {death}；(7,0x14)←进任务尾 {death}。入场跟进站 `FUN_6f2e2690`
                // arm 0x13 取字面 0.001f（不读本表）。模型缺席＝0.0 停摆臂如实承载。
                let d013 = self.query_campaign_fade_media_duration(
                    &crate::glue::evtrt::CAMPAIGN_FADE_REQ_DELAY_PATH,
                );
                let d015 = self.query_campaign_fade_media_duration(
                    &crate::glue::evtrt::CAMPAIGN_FADE_REQ_BACK_TEARDOWN,
                );
                let d014 = self.query_campaign_fade_media_duration(
                    &crate::glue::evtrt::CAMPAIGN_FADE_REQ_MISSION_TAIL,
                );
                self.rt
                    .set_timer_media_duration(CAMPAIGN_SCREEN, 0x13, d013);
                self.rt
                    .set_timer_media_duration(CAMPAIGN_SCREEN, 0x15, d015);
                self.rt
                    .set_timer_media_duration(CAMPAIGN_SCREEN, 0x14, d014);
            }
            _ => {}
        }
    }

    /// 显式墙钟定时器泵（E-0270 事实⑤「消费指引」×E-0170；对齐 [`Self::pump_loading_tick`]
    /// 显式 `now` 先例）：推进墙钟至 `now_secs`，仅弹出并派发 `deadline <= now_secs` 的
    /// `CaseTimer`，打印 `TIMER-EXPIRED`/`TIMER-SWITCHED`，同步新屏媒体时长并在发生触发时
    /// 单源重走 `refresh()`。返回本轮派发数。
    pub fn pump_case_timers(&mut self, now_secs: f64) -> usize {
        let timer_since = self.rt.log.len();
        let fired = self.rt.pump_case_timers(now_secs);
        self.sync_audio_category(timer_since);
        // 屏 11 倒计时 tick 链（COUNTDOWN-W R204，E-0341 事实③）：`(11, tag=2)`
        // 到期派发 case2 的消费臂在 [`Self::pump_lan_screens`]——帧循环（window.rs
        // 主帧头站）/headless 脚本（menuflow.rs 25ms 帧）/测试驱动三条路都直接进
        // 本泵（不经 [`Self::pump_batch`]），此处补跑 LAN 屏臂窗口；pump_batch 路
        // 自带消费窗（EventRuntime 泵在其窗内），窗口序互斥零重复消费。
        if self.rt.log[timer_since..]
            .iter()
            .any(|e| matches!(e, ActionEvent::TimerExpired { screen: 8..=11, .. }))
        {
            let _ = self.pump_lan_screens(timer_since);
        }
        let mut switched_targets = Vec::new();
        for e in &self.rt.log[timer_since..] {
            match e {
                ActionEvent::TimerExpired { screen, tag } => println!(
                    "TIMER-EXPIRED screen={screen} tag={tag:#x} now={now_secs:.3}s (E-0170×E-0270⑤ 墙钟到期回投——tag 即 case 号)"
                ),
                ActionEvent::ScreenSwitched { from, to } => {
                    println!("TIMER-SWITCHED from={} to={}", opt_u8(*from), to);
                    switched_targets.push(*to);
                }
                _ => {}
            }
        }
        for to in switched_targets {
            self.sync_timer_media_for_screen(to);
        }
        let mut confirm_changed = false;
        if self.rt.mgr.current == Some(3) {
            if let Some(effect) = self
                .options_widgets
                .as_mut()
                .and_then(|ow| ow.pump_confirm(now_secs))
            {
                self.apply_options_widget_effects(vec![effect]);
                confirm_changed = true;
            }
        }
        let mut map_info_changed = false;
        // `CMapInfoPane::Tick`（`0x6f2d8330`，200ms 防抖装载；E-0317⑤）按「持地图信息面的文件列表屏」
        // 泵送＝`file_list_for_screen_mut` 的全部屏（5/6/9/10/13/14）。屏 9/10 原漏：E-0325 C3/C4 接入
        // 列表态时未扩本块，换选后 `SetMapPath` 只置脏标、右栏停留在入场首项（产物离屏读数暴露）。
        if let Some(cur) = self.rt.mgr.current {
            let now_ms = (now_secs.max(0.0) * 1000.0) as u32;
            if self
                .file_list_for_screen_mut(cur)
                .is_some_and(|ml| ml.tick_map_info(now_ms))
            {
                map_info_changed = true;
            }
        }
        // E-0331 增补 C4：屏 8 选中房间联动——case 4 清空体→选中条目（创建者/速度/地图路径）；
        // `MapInfoPane` 200ms 防抖装载复用屏 9 地图列表的同一装载源。
        if self.rt.mgr.current == Some(8) {
            let now_ms = (now_secs.max(0.0) * 1000.0) as u32;
            let loader = self
                .lm_create_list
                .as_ref()
                .map(|lmc| lmc.map_info_loader());
            if let Some(lj) = self.lan_join.as_mut() {
                let _ = super::super::lan::lmjoin_summary::sync_selection_summary(lj, now_ms);
                if let Some(load) = loader.as_ref() {
                    if lj.map_info.tick(now_ms, load) {
                        map_info_changed = true;
                    }
                }
            }
        }
        // `CEditBox` 光标闪烁：槽 11 `FUN_6f0afbe0(dt)` 每帧推进（`dt`＝相邻两帧泵的墙钟差，
        // 首帧 0；只泵当前屏的编辑框——基体 `FUN_6f0a3680` 对不在更新面的帧返 0＝不推进）。
        let caret_toggled = self.pump_editbox_caret(now_secs);
        // CScrollBar 按住自动重复＝slot11 泵 `FUN_6f0abb20`（E-0325 增补六事实⑱；
        // MENU-INPUT-W W2 R169）：每帧累计、0.125f 过门重发一步——与 caret 泵同站推进。
        let sb_stepped = self.pump_chat_scrollbar_repeat(now_secs);
        if (fired > 0 && !confirm_changed) || map_info_changed || caret_toggled || sb_stepped {
            self.refresh();
        }
        fired
    }

    /// 当前屏 `CEditBox` 的槽 11 推进（E-0108d raw `FUN_6f0afbe0`；状态转录在
    /// [`crate::glue::widgets::EditBoxState::tick`]）。返回 `true`＝有光标显隐翻转
    /// （调用方据此重走画面）。未聚焦/闪烁使能清零的编辑框不受影响。
    pub fn pump_editbox_caret(&mut self, now_secs: f64) -> bool {
        // 帧间隔源同粒子面先例（`particle_dt_secs`，E-0322 C2）：时钟不前进＝0。
        let dt = match self.caret_pump_prev_secs {
            Some(prev) if now_secs > prev => (now_secs - prev) as f32,
            _ => 0.0,
        };
        self.caret_pump_prev_secs = Some(now_secs);
        let mut toggled = false;
        match self.rt.mgr.current {
            Some(3) => {
                if let Some(ow) = self.options_widgets.as_mut() {
                    for (_, _, eb) in ow.editboxes.values_mut() {
                        toggled |= eb.tick(dt);
                    }
                }
            }
            Some(8) => {
                if let Some(lj) = self.lan_join.as_mut() {
                    toggled |= lj.player_name.tick(dt);
                }
            }
            // 屏 4 `NewProfileEditBox`（E-0315 C5 光标链；槽 55 初始化两站见 sp_profile）。
            Some(4) => {
                if let Some(pb) = self.sp_profile.as_mut() {
                    toggled |= pb.edit.tick(dt);
                }
            }
            Some(11) => {
                if let Some(chat) = self.lan_chatroom.as_mut() {
                    toggled |= chat.chat_input.tick(dt);
                }
            }
            _ => {}
        }
        toggled
    }

    /// 屏 11 `ChatScrollBar` 按住自动重复泵（E-0325 增补六事实⑱ C-SB2-4；MENU-INPUT-W
    /// W2 R169）：slot11（vt+0x2c）`FUN_6f0abb20` 每帧推进——基座更新门 `FUN_6f0a3680`
    /// 为真→重复体 `FUN_6f0abd20(dt)`；转录面 [`crate::glue::textarea::TextAreaState::scrollbar_repeat_pump`]。
    /// `base_update=true`＝当前屏在更新面（产品承载同 [`Self::pump_editbox_caret`]
    /// 「不在更新面的帧返 0＝不推进」先例）；方向判 `inc_pressed`＝按下部件为 inc
    /// （域A bit2＝pressed，槽14 所置——相位域 owner＝屏 11 按下登记
    /// `chat_scrollbar_pressed`）。返回 `true`＝重发一步（调用方据此重走画面）。
    pub(super) fn pump_chat_scrollbar_repeat(&mut self, now_secs: f64) -> bool {
        let dt = match self.chat_scrollbar_pump_prev_secs {
            Some(prev) if now_secs > prev => (now_secs - prev) as f32,
            _ => 0.0,
        };
        self.chat_scrollbar_pump_prev_secs = Some(now_secs);
        if self.rt.mgr.current != Some(11) {
            return false;
        }
        let inc_pressed = self.lan_chatroom.as_ref().is_some_and(|c| {
            c.chat_scrollbar_pressed == Some(crate::glue::textarea::ScrollBarPartKind::IncButton)
        });
        self.lan_chatroom
            .as_mut()
            .is_some_and(|chat| chat.chat_area.scrollbar_repeat_pump(dt, true, inc_pressed))
    }

    /// 当前屏编辑框光标可见位（状态源：屏 3 聚焦编辑框／屏 8 玩家名框／屏 11 聊天框——
    /// 与 `pump_editbox_caret` 同一张屏表）。
    pub(crate) fn caret_visible_now(&self) -> bool {
        match self.rt.mgr.current {
            Some(3) => self.options_widgets.as_ref().is_some_and(|ow| {
                ow.focused_editbox
                    .and_then(|f| ow.editboxes.get(&f))
                    .is_some_and(|(_, _, eb)| eb.caret_visible)
            }),
            Some(8) => self
                .lan_join
                .as_ref()
                .is_some_and(|lj| lj.player_name.caret_visible),
            Some(11) => self
                .lan_chatroom
                .as_ref()
                .is_some_and(|chat| chat.chat_input.caret_visible),
            // 屏 4 `NewProfileEditBox`（槽 55 载体；E-0315 事实⑤ 光标面）。
            Some(4) => self
                .sp_profile
                .as_ref()
                .is_some_and(|pb| pb.edit.caret_visible),
            _ => false,
        }
    }

    /// 光标显隐与画面载体对齐：原版光标帧隐/显（`vt+0xd0`/`vt+0xd4`）即标脏重绘；
    /// 产品画面只在 `refresh()` 重建，故鼠标事件路由完后核对一次——聚焦/失焦改了
    /// 光标可见位而事件未被消费（如点在编辑框外的空白处）时补走一次画面。
    pub(crate) fn sync_caret_visual(&mut self) {
        if self.caret_visible_now() != self.frame_caret_visible {
            self.refresh();
        }
    }
}
