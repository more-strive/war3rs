//! MenuRuntime·选项控件编辑/控件效果应用/选项字符与键（`impl MenuRuntime` 分文件承载，2026-12-11 自 `runtime.rs` 外移）。

use super::*;

impl MenuRuntime {
    /// Options 控件编辑（`0x400c0064` 直发族；E-0102 事实③ + E-0120 事实④）。
    ///
    /// 输入面=控件自身向槽3 投递的 (case, 值) ——**非坐标命中**（控件名→
    /// 偏好 id 对表未登记，见任务档未决①）。副作用：控件态 `ok_values`
    /// 更新 + 运行期应用（`PrefApplied`），**零落盘**（归 OK 写集）。
    ///
    /// 返回 `false`=通道外 case/载荷错形/当前屏非 3（结构化拒绝）。
    // 运行期对外接口（测试承载 + 后续输入通道消费；lib 目标内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn edit_option_control(&mut self, case: u32, value: OptionsControlValue) -> bool {
        let screen = self.rt.mgr.current;
        if screen != Some(3) {
            println!(
                "OPTIONS-EDIT-NONE case={case} reason=not-options-screen current={}",
                opt_u8(screen)
            );
            return false;
        }
        let since = self.rt.log.len();
        if !self.rt.options_control_edit(case, value) {
            println!(
                "OPTIONS-EDIT-NONE case={case} reason=case-not-in-edit-domain (0x400c0064 对表外/载荷错形)"
            );
            return false;
        }
        for e in &self.rt.log[since..] {
            match e {
                ActionEvent::ControlEdited {
                    case, id, value, ..
                } => println!("OPTIONS-CONTROL-EDIT case={case:#x} id={id:#x} value={value}"),
                ActionEvent::PrefApplied { id, returned, .. } => println!(
                    "OPTIONS-CONTROL-APPLY id={id:#x} returned={returned} (编辑期应用，零落盘)"
                ),
                _ => {}
            }
        }
        // 通道入口直接调用分发（不经点击/定时批）⇒ 位字生效边在此补一次。
        self.sync_audio_category(since);
        self.refresh();
        true
    }

    /// 落盘快照读（诊断/测试面）：**绕过内存缓存直读后端**，键映射与保存侧
    /// 同源（`ENTRY_DATA[id].registry_key()/name`，E-0032 四字段形）。
    ///
    /// 用途=断言「用户编辑值 ↔ 控件态 ↔ 落盘值」三者对应；`None`=后端不可用
    /// 或该 id 未落盘（未写过）。
    // 运行期对外接口（测试承载 + 后续输入通道消费；lib 目标内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn stored_int(&mut self, id: u32) -> Option<i32> {
        use crate::prefs::RegistryStore;
        let entry = crate::prefs::static_entry(id)?;
        let key = entry.registry_key();
        match &mut self.prefs_store {
            #[cfg(feature = "win32")]
            MenuPrefsStore::Registry(s) => s.read_int(&key, entry.name),
            MenuPrefsStore::Memory(s) => s.read_int(&key, entry.name),
            MenuPrefsStore::Unavailable => None,
        }
    }
    /// 分辨率投影行五元组控件态镜像登记（E-0337 增补 R141 §⑤/契约 E2）：
    /// `ok_values` id0..id4＝`FUN_6f29b260` OK 五连写值源（装载=选中行初值、
    /// 确认=新行、回滚=已提交行）。产品承载＝控件态缓存（原版等价物＝投影
    /// 数组取行），零偏好写、零日志边沿。显示表空＝无行可写，跳过不猜测。
    pub fn sync_resolution_ok_row_values(&mut self) {
        let Some(row) = self
            .options_widgets
            .as_ref()
            .and_then(|ow| ow.resolution_ok_row())
        else {
            return;
        };
        for (i, v) in row.iter().enumerate() {
            self.rt.ok_values.insert(i as u32, *v);
        }
    }

    /// 消费 Options 表单控件交互副作用（E-0315 C2–C5）：同步 `rt.ok_values`/`rt.prefs`
    /// 与派生项，记录结构化日志并单源刷新视觉帧。
    pub fn apply_options_widget_effects(
        &mut self,
        effects: Vec<super::super::options_widgets::OptionsWidgetEffect>,
    ) {
        use super::super::options_widgets::OptionsWidgetEffect;
        use crate::glue::widgets::ConfirmOutcome;
        if effects.is_empty() {
            return;
        }
        for eff in effects {
            match eff {
                OptionsWidgetEffect::PrefEdited {
                    pref_id,
                    value,
                    case,
                } => {
                    self.rt.ok_values.insert(pref_id, value);
                    let _ = self.rt.prefs.write_int(pref_id, value);
                    if let Some(c) = case {
                        let _ = self
                            .rt
                            .options_control_edit(c, OptionsControlValue::One(value));
                    }
                    println!(
                        "OPTIONS-WIDGET-EDIT id={pref_id:#x} value={value} case={:?} (E-0315 C2–C5)",
                        case
                    );
                }
                OptionsWidgetEffect::TextureQualityDerived {
                    sel,
                    miplevel,
                    texcolordepth,
                } => {
                    self.rt.ok_values.insert(8, sel);
                    self.rt.ok_values.insert(9, miplevel);
                    self.rt.ok_values.insert(10, texcolordepth);
                    let _ = self.rt.prefs.write_int(8, sel);
                    let _ = self.rt.prefs.write_int(9, miplevel);
                    let _ = self.rt.prefs.write_int(10, texcolordepth);
                    let _ = self
                        .rt
                        .options_control_edit(0x0e, OptionsControlValue::One(sel));
                    println!(
                        "OPTIONS-TEXQUALITY-DERIVE sel={sel} miplevel={miplevel} texcolordepth={texcolordepth} (FUN_6f298fe0)"
                    );
                }
                OptionsWidgetEffect::ResolutionConfirmOpened {
                    previous_mode,
                    pending_mode,
                } => {
                    println!(
                        "OPTIONS-CONFIRM-OPEN prev={previous_mode} pending={pending_mode} countdown=15s (E-0315 C5 FUN_6f29e790+FUN_6f29f580)"
                    );
                }
                OptionsWidgetEffect::ConfirmResolved(out) => match out {
                    ConfirmOutcome::Ticked { remaining } => {
                        println!("OPTIONS-CONFIRM-TICK remaining={remaining}s (E-0315 C5)");
                    }
                    ConfirmOutcome::Confirmed { committed_mode } => {
                        // E2（E-0337 增补 R141 §⑤）：原版确认 case 0x17（FUN_6f2960d0）
                        // 只提交表索引 `[+0x1ec]`——零偏好写（偏好写入时机=OK 流
                        // FUN_6f29b260）。此处撤旧「确认即写偏好 id0/1/2/4」偏离；
                        // ok_values id0..id4＝投影行五元组控件态镜像（OK 五连写
                        // 值源，非偏好写、零日志边沿）。
                        self.sync_resolution_ok_row_values();
                        println!(
                            "OPTIONS-CONFIRM-OK committed_mode={committed_mode} (case 0x17 FUN_6f2960d0 只提交索引；偏好写入=OK 流五连写)"
                        );
                    }
                    ConfirmOutcome::Reverted { restored_mode } => {
                        // E3（E-0337 增补 R141 §⑤）：回滚＝选中回滚 `[+0x1ec]`＋
                        // 按已提交行重切显示模式——产品窗口化预览无设备重切面
                        // （FUN_6f0e3290 设备链无产品承载），选中/控件态回滚承载
                        // 后镜像随行（OK 五连写值源=已提交行）。
                        self.sync_resolution_ok_row_values();
                        println!(
                            "OPTIONS-CONFIRM-REVERT restored_mode={restored_mode} (case 0x18 FUN_6f296100；设备重切面沿留=真机验证窗)"
                        );
                    }
                },
                OptionsWidgetEffect::VisualOnly => {}
            }
        }
        self.refresh();
    }

    /// 聚焦中 `CEditBox` 字符输入（E-0315 C5）。
    pub fn feed_options_char(&mut self, ch: char) -> bool {
        if self.rt.mgr.current != Some(3) {
            return false;
        }
        let Some(effects) = self
            .options_widgets
            .as_mut()
            .and_then(|ow| ow.handle_char_input(ch))
        else {
            return false;
        };
        self.apply_options_widget_effects(effects);
        true
    }

    /// 聚焦中 `CEditBox` 特殊编辑键或 `OptionsConfirmDialog` 确认/取消键（E-0315 C5）。
    pub fn feed_options_key(&mut self, engine_key: u32) -> bool {
        if self.rt.mgr.current != Some(3) {
            return false;
        }
        if let Some(ow) = self.options_widgets.as_mut() {
            if ow.confirm.open {
                let eff = match engine_key {
                    0x201 => ow.confirm_resolution_ok(),
                    0x200 => ow.confirm_resolution_cancel(),
                    _ => None,
                };
                if let Some(e) = eff {
                    self.apply_options_widget_effects(vec![e]);
                    return true;
                }
                return true;
            }
            if let Some(effects) = ow.handle_edit_key(engine_key) {
                self.apply_options_widget_effects(effects);
                return true;
            }
        }
        false
    }
}
