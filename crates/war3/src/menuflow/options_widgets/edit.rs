//! OptionsWidgetsState·字符与编辑键/下拉选择/确认弹窗/分辨率行/聊天菜单（`impl OptionsWidgetsState` 分文件承载，E-0315 C1–C5）。

use super::*;

impl OptionsWidgetsState {
    /// 聚焦中 `EditBox` 字符输入（`slot20` `0x6f0af3b0`）。
    pub fn handle_char_input(&mut self, ch: char) -> Option<Vec<OptionsWidgetEffect>> {
        let efid = self.focused_editbox?;
        let (name, pref_id, eb) = self.editboxes.get_mut(&efid)?;
        // `GamePortEditBox` 仅接受数字字符（端口 0..65535）。
        if name == "GamePortEditBox" && !ch.is_ascii_digit() {
            return Some(Vec::new());
        }
        if !eb.insert_char(ch) {
            return Some(Vec::new());
        }
        let val = eb.text.parse::<i32>().unwrap_or(0);
        Some(vec![OptionsWidgetEffect::PrefEdited {
            pref_id: *pref_id,
            value: val,
            case: None,
        }])
    }

    /// 聚焦中 `EditBox` 特殊键（Backspace / Delete / Left / Right / Home / End / ESC）。
    pub fn handle_edit_key(&mut self, engine_key: u32) -> Option<Vec<OptionsWidgetEffect>> {
        let efid = self.focused_editbox?;
        if engine_key == 0x200 {
            // ESC（`0x200`）失焦：槽 21 → `FUN_6f0aecb0`＋槽 66 → `FUN_6f0b0260(编辑框, 0)`。
            self.blur_editbox();
            return Some(vec![OptionsWidgetEffect::VisualOnly]);
        }
        let (_, pref_id, eb) = self.editboxes.get_mut(&efid)?;
        match engine_key {
            0x202 => {
                if eb.backspace() {
                    let val = eb.text.parse::<i32>().unwrap_or(0);
                    Some(vec![OptionsWidgetEffect::PrefEdited {
                        pref_id: *pref_id,
                        value: val,
                        case: None,
                    }])
                } else {
                    Some(Vec::new())
                }
            }
            0x209 => {
                if eb.delete() {
                    let val = eb.text.parse::<i32>().unwrap_or(0);
                    Some(vec![OptionsWidgetEffect::PrefEdited {
                        pref_id: *pref_id,
                        value: val,
                        case: None,
                    }])
                } else {
                    Some(Vec::new())
                }
            }
            0x204 => {
                eb.move_left();
                Some(vec![OptionsWidgetEffect::VisualOnly])
            }
            0x206 => {
                eb.move_right();
                Some(vec![OptionsWidgetEffect::VisualOnly])
            }
            0x20a => {
                eb.move_home();
                Some(vec![OptionsWidgetEffect::VisualOnly])
            }
            0x20b => {
                eb.move_end();
                Some(vec![OptionsWidgetEffect::VisualOnly])
            }
            _ => None,
        }
    }

    /// 选定展开菜单中的某一项（公共逻辑：供鼠标点击与测试直调复用）。
    pub fn apply_popup_pick(
        &mut self,
        pfid: FrameId,
        idx: usize,
        now_secs: f64,
    ) -> Vec<OptionsWidgetEffect> {
        self.open_popup = None;
        self.last_open_popup_rect = None;
        let Some((name, pref_id, case, pm)) = self.popups.get_mut(&pfid) else {
            return Vec::new();
        };
        let Some(ev) = pm.pick_item(idx) else {
            return vec![OptionsWidgetEffect::VisualOnly];
        };
        let name = name.clone();
        let pref_id = *pref_id;
        let case = *case;
        if name == "ResolutionMenu" {
            let prev = self.committed_mode;
            self.confirm.open(prev, ev.index, now_secs);
            return vec![OptionsWidgetEffect::ResolutionConfirmOpened {
                previous_mode: prev,
                pending_mode: ev.index,
            }];
        }
        let mut effects = Vec::new();
        if let Some(pid) = pref_id {
            effects.push(OptionsWidgetEffect::PrefEdited {
                pref_id: pid,
                value: ev.index as i32,
                case,
            });
        }
        if name == "TextureQualityMenu" {
            if let Some((mip, depth)) = texquality_derive(ev.index as i32) {
                effects.push(OptionsWidgetEffect::TextureQualityDerived {
                    sel: ev.index as i32,
                    miplevel: mip,
                    texcolordepth: depth,
                });
            }
        }
        effects
    }

    /// 确认弹窗推进墙钟（每 1.0s 扣 1，归零回滚 `ResolutionMenu`）。
    pub fn pump_confirm(&mut self, now_secs: f64) -> Option<OptionsWidgetEffect> {
        let out = self.confirm.pump(now_secs)?;
        if let ConfirmOutcome::Reverted { restored_mode } = out {
            self.restore_resolution_selection(restored_mode);
        }
        Some(OptionsWidgetEffect::ConfirmResolved(out))
    }

    /// 确认弹窗点 OK（`case 0x17`）。
    pub fn confirm_resolution_ok(&mut self) -> Option<OptionsWidgetEffect> {
        let out = self.confirm.confirm()?;
        if let ConfirmOutcome::Confirmed { committed_mode } = out {
            self.committed_mode = committed_mode;
        }
        Some(OptionsWidgetEffect::ConfirmResolved(out))
    }

    /// 确认弹窗点 Cancel 或按 ESC（`case 0x18`）。
    pub fn confirm_resolution_cancel(&mut self) -> Option<OptionsWidgetEffect> {
        let out = self.confirm.cancel()?;
        if let ConfirmOutcome::Reverted { restored_mode } = out {
            self.restore_resolution_selection(restored_mode);
        }
        Some(OptionsWidgetEffect::ConfirmResolved(out))
    }

    pub(super) fn restore_resolution_selection(&mut self, mode_idx: usize) {
        self.committed_mode = mode_idx;
        for (name, _, _, pm) in self.popups.values_mut() {
            if name == "ResolutionMenu" {
                pm.select_item(mode_idx);
            }
        }
    }

    /// `default_text_extent_ui` 对外直通，用于无 fontraster 测试验收。
    pub fn measure_text_node_ui(node: &Node) -> [Option<f32>; 2] {
        default_text_extent_ui(node, None)
    }

    /// 分辨率投影行五元组（E-0337 增补 R141 §⑤/契约 E2：OK 时 `FUN_6f29b260`
    /// 五连写值源＝投影数组取行 id0=w/id1=h/id2=bpp/id3=p0(adapter)/id4=refresh）。
    /// 产品投影＝恒等（装填序=全表同序，E1）⇒ 行=`display_modes[committed_mode]`；
    /// id3＝GDI 源行 `+0` 恒 0（E-0337 事实②：路径 0 行 +0=0 恒，adapter 记录域）。
    /// `None`＝显示表空（无行可写，结构化缺席不猜测）。
    pub fn resolution_ok_row(&self) -> Option<[i32; 5]> {
        let dm = self.display_modes.get(self.committed_mode)?;
        Some([
            dm.width as i32,
            dm.height as i32,
            dm.bpp as i32,
            0,
            dm.refresh as i32,
        ])
    }

    /// `ChatSupportMenu` 键面活读装填（E-0337 增补 R141 §③/契约 E6；装配侧
    /// misc_ui 生效链读数就绪后调用，先于偏好选择重同步）。产品承载＝原版
    /// fallback TXT 配置路径等价面；CMiscCustom 已装清单优先源＝写者未钉沿留
    /// （R141 残余②），不在本面。
    pub fn refill_chat_support_menu(&mut self, misc: &MiscUiConfig) {
        let items = chat_support_menu_items(misc);
        for (name, _, _, pm) in self.popups.values_mut() {
            if name == "ChatSupportMenu" && pm.items.is_empty() {
                for item in items.clone() {
                    pm.add_item(item);
                }
            }
        }
    }
}
