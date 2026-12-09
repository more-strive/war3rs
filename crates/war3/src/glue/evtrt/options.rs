//! Options 屏控件编辑/点击/OK/Cancel 与偏好写应用族（`impl EventRuntime` 分文件承载）。

use super::*;

impl EventRuntime {
    /// 偏好缓存写+应用分发（FUN_6f025a70 写形 + FUN_6f023310 逐 id 分发形状；
    /// OK 内层逐项应用序=未决⑥沿留，模型显式登记）。
    fn write_and_apply_pref(&mut self, id: u32, value: i32) {
        if self.prefs.write_int(id, value) {
            self.log.push(ActionEvent::PrefWritten { id, value });
        }
        let record = apply_dispatch(&self.probe, id as i32, value);
        self.log.push(ActionEvent::PrefApplied {
            id,
            returned: record.returned,
        });
    }

    /// 偏好**应用**分发（无注册表写；Options 控件编辑面）。
    ///
    /// 语义分界（本窗登记，见 `optsedit` 未决②）：编辑只作用控件缓存
    /// `ok_values` 与运行期应用（设备/音量），注册表落盘只由 OK 写集触发；
    /// 依据=Cancel=重读存储放弃修改（E-0121④）——若编辑即落盘则 Cancel
    /// 无可恢复。
    pub(super) fn apply_pref_only(&mut self, id: u32, value: i32) {
        let record = apply_dispatch(&self.probe, id as i32, value);
        self.log.push(ActionEvent::PrefApplied {
            id,
            returned: record.returned,
        });
    }

    /// Options 控件编辑入口（`0x400c0064` 直发族；E-0102 事实③ +
    /// E-0120 事实④ + E-0121④）。
    ///
    /// 状态序：控件态 `ok_values[id]=归一值` → [`ActionEvent::ControlEdited`]
    /// → 槽3 case 分发（case 体内按控件态应用：`PrefApplied`）。**零
    /// `PrefWritten`/零 `PREF-SAVED`**——落盘归 OK。
    ///
    /// 返回 `false`=通道外 case 或载荷形不匹配（结构化拒绝，不静默补零）。
    pub fn options_control_edit(&mut self, case: u32, value: OptionsControlValue) -> bool {
        let Some(edits) = optsedit::edits_for(case, value) else {
            return false;
        };
        for e in &edits {
            self.ok_values.insert(e.id, e.value);
            self.log.push(ActionEvent::ControlEdited {
                screen: 3,
                case: e.case,
                id: e.id,
                value: e.value,
            });
        }
        self.dispatch_case(3, case, 0);
        true
    }

    /// Options 直发控件**点击**前置语义（w37 判读收口：鼠标命中分发前的
    /// 控件侧行为——原版点击先翻转复选态再 fire，handler 读新态应用。
    /// 翻转=E-0289⑤ 选中/反选原语对 `FUN_6f0be2d0/6f0bf2f0(0x20)` 的
    /// 控件态承载）。滑条/菜单控件无前置值变（滑条拖动面未建模——
    /// 点击分发按原值应用；菜单选择变化归通道/OK 差异检测面）。
    ///
    /// 返回 `Some(case)`=命中直发编辑控件（供命中面诊断）；`None`=非
    /// 直发控件（名不在 [`optsedit::OPTIONS_CLICK_CONTROLS`]）。
    pub fn options_control_click(&mut self, name: &str) -> Option<u32> {
        let (case, kind) = optsedit::OPTIONS_CLICK_CONTROLS
            .iter()
            .find(|(n, _, _)| *n == name)
            .map(|&(_, c, k)| (c, k))?;
        if let EditKind::Checkbox = kind {
            let id = optsedit::OPTIONS_EDIT_SINGLE
                .iter()
                .find(|r| r.0 == case)
                .map(|r| r.1)
                .unwrap_or(0);
            let old = self.ok_values.get(&id).copied().unwrap_or(0);
            let new = 1 - old;
            self.ok_values.insert(id, new);
            self.log.push(ActionEvent::ControlEdited {
                screen: 3,
                case,
                id,
                value: new,
            });
        }
        Some(case)
    }

    /// Options OK（E-0120② 定案：写偏好 FUN_6f29b260+音频应用 FUN_6f29b6b0(2)
    /// +清 SUSPEND+延迟切屏 +0x180=2 MainMenu；E-0121②）。
    ///
    /// 分辨率投影行五连写＋尾广播（E-0337 增补 R141 §⑤/契约 E2）：确认
    /// case 0x17 只提交索引（产品侧撤「确认即写偏好」偏离），偏好写入时机
    /// =OK 流——`FUN_6f29b260` 对投影行 `FUN_6f025a70` 五连写 id0=w/id1=h/
    /// id2=bpp/id3=p0(adapter)/id4=refresh（值源=ok_values 控件态镜像，菜单
    /// 运行态在装载/确认/回滚时登记），写站全部完成后尾 `FUN_6f025550(0x50)`
    /// 全量落盘广播。
    pub fn options_ok(&mut self) {
        // 分辨率投影行五连写（FUN_6f29b260 分辨率站；id3=p0=adapter 维，GDI
        // 源行 +0 恒 0）。
        const RESOLUTION_WRITE_IDS: [u32; 5] = [0, 1, 2, 3, 4];
        for &id in RESOLUTION_WRITE_IDS.iter() {
            if let Some(v) = self.ok_values.get(&id).copied() {
                self.write_and_apply_pref(id, v);
            }
        }
        // 写集 {0x1a,0x1b,0x1c,0x1d,0x1e,5,9,10}（E-0121④）。
        let write_set = cases::OPTIONS_PREF_WRITE_SET;
        let mut wrote = Vec::new();
        for &id in write_set.iter() {
            if let Some(v) = self.ok_values.get(&id).copied() {
                self.write_and_apply_pref(id, v);
                wrote.push(id);
            }
        }
        let _ = wrote;
        // 尾广播（写站全部完成后：FUN_6f025550(0x50)＝全量保存，R141 §⑤）。
        self.log.push(ActionEvent::PrefSaveBroadcast);
        self.log.push(ActionEvent::AudioCall {
            va: targets::OPTIONS_OK_AUDIO,
            arg: 2,
        });
        self.log.push(ActionEvent::AudioCall {
            va: targets::AUDIO_APPLY,
            arg: 0,
        });
        self.mgr.suspend = false; // 清 SUSPEND（FUN_6f29b6b0(2) 内）
        let _ = self.mgr.write_options_ok_delayed();
        // 延迟切屏边沿账（E-0121② OK=+0x180 写 2——与 options_cancel 同边沿
        // 事件；2026-11-18 菜单流程交付窗补齐：此前只写 mgr 字段不记账，
        // 消费方〔menuflow pump〕零边沿=OK 后不切屏的接缝）。
        self.log.push(ActionEvent::DelayedWrite {
            screen: 3,
            value: 2,
        });
    }

    /// Options Cancel（E-0120②/E-0121④：重读存储偏好+刷新——放弃修改=
    /// 回读存储值；FUN_6f023ed0 比较读+FUN_6f023240 条件重读+FUN_6f0e3290）。
    ///
    /// **返回路尾段**（E-0121 raw e114b `FUN_6f295c20` 体尾收口——摘要 A/B
    /// 节行未录、raw 为准）：档案行界内分支 `(-1<row<count)` 通过 →
    /// `FUN_6f29b6b0(2)`（音频+清 SUSPEND+延迟切屏 `+0x180=2 MainMenu`）
    /// ——**Cancel 与 OK 同目标**（=2 MainMenu），case0x16 消费
    /// `SUSPEND|=1+SetScreen([esi+0x180])` 统一切回。界外分支（宿主读数
    /// [`EventRuntime::options_profile_row_in_range`]=false）不写延迟字段，
    /// Cancel 停留本屏（raw 界外支零后续，如实承载）。
    pub fn options_cancel(&mut self) {
        for &id in cases::OPTIONS_PREF_ROLLBACK_SET.iter() {
            let stored = self.prefs.read_int(id); // FUN_6f023ed0 形
                                                  // 条件重读：控件态与存储不同才重读（9/10 挂偏好 8 比较支=E-0121④）。
            let differs = self.ok_values.get(&id).map(|v| *v != stored);
            let reapplied = differs.unwrap_or(false);
            if reapplied {
                let record = apply_dispatch(&self.probe, id as i32, stored);
                self.log.push(ActionEvent::PrefApplied {
                    id,
                    returned: record.returned,
                });
                // 重读后控件态=存储值（「条件重读」的落点：控件显示被刷新为
                // 存储值，E-0121④ FUN_6f023240 条件重读 + FUN_6f0e3290 刷新）。
                self.ok_values.insert(id, stored);
            }
            self.log.push(ActionEvent::RollbackRead {
                id,
                stored,
                reapplied,
            });
        }
        self.log.push(ActionEvent::UiRefreshed);
        // 尾段：界内分支 → FUN_6f29b6b0(2)（OK 流同族三件：音频形+清
        // SUSPEND+延迟写 +0x180=2）。
        if self.options_profile_row_in_range {
            self.log.push(ActionEvent::AudioCall {
                va: targets::OPTIONS_OK_AUDIO,
                arg: 2,
            });
            self.mgr.suspend = false; // 清 SUSPEND（FUN_6f29b6b0(2) 内）
            self.log.push(ActionEvent::DelayedWrite {
                screen: 3,
                value: 2,
            });
            let _ = self.mgr.write_options_ok_delayed();
        }
    }
}
