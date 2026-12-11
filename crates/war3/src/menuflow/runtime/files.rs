//! MenuRuntime·文件列表访问/各屏字符与键喂入/文件列表激活（`impl MenuRuntime` 分文件承载，2026-12-11 自 `runtime.rs` 外移）。

use super::*;

impl MenuRuntime {
    /// 按屏号取共享文件/地图列表运行态只读引用（屏 5/6/13/14；E-0316/E-0320）。
    pub fn file_list_for_screen(
        &self,
        screen: u8,
    ) -> Option<&super::super::maplist::SkirmishMapListState> {
        match screen {
            5 => self.map_list.as_ref(),
            6 => self.custom_campaign_list.as_ref(),
            9 => self.lm_create_list.as_ref(),
            10 => self.lm_load_list.as_ref(),
            13 => self.view_replay_list.as_ref(),
            14 => self.load_saved_list.as_ref(),
            _ => None,
        }
    }

    /// 按屏号取共享文件/地图列表运行态可变引用（屏 5/6/9/10/13/14；E-0316/E-0320/E-0323）。
    pub fn file_list_for_screen_mut(
        &mut self,
        screen: u8,
    ) -> Option<&mut super::super::maplist::SkirmishMapListState> {
        match screen {
            5 => self.map_list.as_mut(),
            6 => self.custom_campaign_list.as_mut(),
            9 => self.lm_create_list.as_mut(),
            10 => self.lm_load_list.as_mut(),
            13 => self.view_replay_list.as_mut(),
            14 => self.load_saved_list.as_mut(),
            _ => None,
        }
    }

    /// 局域网屏（屏 8 `PlayerNameEditBox` / 屏 11 `ChatEditBox`）字符输入（E-0323 C2/C5）。
    pub fn feed_lan_char(&mut self, ch: char) -> bool {
        if self.dialog_visible() {
            return false;
        }
        let handled = match self.rt.mgr.current {
            Some(8) => self.lan_join.as_mut().is_some_and(|lj| lj.handle_char(ch)),
            Some(11) => self
                .lan_chatroom
                .as_mut()
                .is_some_and(|chat| chat.handle_char(ch)),
            _ => false,
        };
        if handled {
            self.refresh();
        }
        handled
    }

    /// 局域网屏（屏 8 `PlayerNameEditBox` / 屏 11 `ChatEditBox`）编辑键输入（E-0323 C2/C5）。
    pub fn feed_lan_key(&mut self, engine_key: u32) -> bool {
        if self.dialog_visible() {
            return false;
        }
        match self.rt.mgr.current {
            Some(8) => {
                let handled = self
                    .lan_join
                    .as_mut()
                    .is_some_and(|lj| lj.handle_edit_key(engine_key));
                if handled {
                    self.refresh();
                }
                handled
            }
            Some(11) => {
                let outcome = self
                    .lan_chatroom
                    .as_mut()
                    .map(|chat| chat.handle_edit_key(engine_key))
                    .unwrap_or(super::super::lan::ChatKeyOutcome::Ignored);
                match outcome {
                    super::super::lan::ChatKeyOutcome::Ignored => false,
                    super::super::lan::ChatKeyOutcome::Consumed => {
                        self.refresh();
                        true
                    }
                    super::super::lan::ChatKeyOutcome::Submitted => {
                        // 真局域网：把文本经网络发送（房主广播 0x0F / 客机发 0x28）；
                        // submit_chat 的本地回显由网络泵的 ChatReceived 覆盖房主，
                        // 客机本地回显在下方手动追加（原版本地立即回显）。
                        let pending = self.lan_chatroom.as_ref().map(|c| {
                            (
                                c.chat_input.text.clone(),
                                c.multiplayer,
                                c.my_pid,
                                c.host_player.clone(),
                            )
                        });
                        if let Some((text, multi, my_pid, _my_name)) = pending {
                            if multi {
                                self.lan_net.send_lobby_chat(&text);
                                if self.lan_net.is_client() {
                                    if let Some(chat) = self.lan_chatroom.as_mut() {
                                        // 客机本地回显：case 5 发送＋接收链同追加固（名按 pid
                                        // 查表，查无＝"?"——增补四事实④ case 9 形）。
                                        chat.append_remote_chat(my_pid, &text);
                                    }
                                }
                            }
                        }
                        self.rt.dispatch_case(11, 5, 0);
                        self.refresh();
                        true
                    }
                }
            }
            _ => false,
        }
    }

    /// 屏 4 档案板 `NewProfileEditBox` 字符输入（`CEditBox` 槽 20 `FUN_6f0af3b0`→
    /// `FUN_6f0b0060` 字节门；E-0315 事实⑤×E-0166 事实② 槽 55 初始化）。
    ///
    /// **窗口接线（粒子偏好窗负责的 `menuflow/window.rs`）**：屏 4 键入需在其
    /// `WindowEvent::KeyboardInput` 的 `matches!(current, Some(8 | 11))` 邻域扩
    /// `Some(4)`（先 `edit_engine_key_of(code)` 喂 [`Self::feed_profile_key`]，再
    /// `event.text` 逐字符喂本函数），`WindowEvent::Ime(Commit)` 分支同步扩
    /// `Some(4)`。接口形状与屏 8/11 同（`feed_lan_char`/`feed_lan_key` 孪生）。
    // 窗口层接线落地前仅测试驱动（`mouse.rs` 同形先例 `cfg_attr(not(test), allow(dead_code))`）。
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn feed_profile_char(&mut self, ch: char) -> bool {
        if self.rt.mgr.current != Some(4) || self.dialog_visible() {
            return false;
        }
        let handled = self
            .sp_profile
            .as_mut()
            .is_some_and(|pb| pb.handle_char(ch));
        if handled {
            self.refresh();
        }
        handled
    }

    /// 屏 4 档案板 `NewProfileEditBox` 编辑键输入（`CEditBox` 槽 21 键表；E-0315 事实⑤）。
    /// 接线要求同 [`Self::feed_profile_char`]（ESC `0x200` 由调用方先行保留给弹窗/导航链）。
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn feed_profile_key(&mut self, engine_key: u32) -> bool {
        if self.rt.mgr.current != Some(4) || self.dialog_visible() {
            return false;
        }
        let handled = self
            .sp_profile
            .as_mut()
            .is_some_and(|pb| pb.handle_edit_key(engine_key));
        if handled {
            self.refresh();
        }
        handled
    }

    /// 单人/局域网文件列表屏（屏 5/6/9/10/13/14）键盘交互：Backspace (`0x202`) 触发 `FUN_6f292190` 目录上行（E-0317/E-0320/E-0323）。
    pub fn feed_skirmish_key(&mut self, engine_key: u32) -> bool {
        let Some(cur @ (5 | 6 | 9 | 10 | 13 | 14)) = self.rt.mgr.current else {
            return false;
        };
        if engine_key != 0x202 {
            return false;
        }
        let now_ms = (self.rt.timer_clock_secs.max(0.0) * 1000.0) as u32;
        let handled = self
            .file_list_for_screen_mut(cur)
            .is_some_and(|ml| ml.handle_backspace(now_ms));
        if handled {
            self.refresh();
        }
        handled
    }

    /// 列表双击有效文件触发对应屏 OK/Play case（屏 5=`0xb` Play，屏 6/13/14=`0` OK；E-0317③/E-0320③）。
    pub fn trigger_file_list_activate(&mut self, screen: u8) {
        if self.rt.mgr.current != Some(screen) {
            return;
        }
        let ok_case = self
            .file_list_for_screen(screen)
            .map(|ml| ml.ok_case)
            .unwrap_or(0);
        let since = self.rt.log.len();
        self.rt.dispatch_case(screen, ok_case, 8);
        self.pump_batch(Some(screen), since);
        self.refresh();
    }
}
