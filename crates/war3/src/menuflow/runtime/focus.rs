//! MenuRuntime·焦点帧/焦点环/Tab 环步进/键面喂入/激活后处理（`impl MenuRuntime` 分文件承载，2026-12-11 自 `runtime.rs` 外移）。

use super::*;

impl MenuRuntime {
    /// 当前聚焦帧名解析（编辑框聚焦域∨按钮焦点槽 [`Self::focus_frame`]；
    /// `None`＝无聚焦承载）——全局单焦点槽 `DAT_6fbb9d98` 对合承载（E-0325
    /// 增补十事实㊳：同屏至多一承载位，移交面互斥清位）。屏 3 唯一注册编辑
    /// 框＝`GamePortEditBox`（E-0315 事实⑤ `COptionsMenu::slot55` 注册域，
    /// options_widgets 装配单源）。
    pub(super) fn current_focus_frame(&self, cur: u8) -> Option<String> {
        match cur {
            3 if self
                .options_widgets
                .as_ref()
                .is_some_and(|o| o.focused_editbox.is_some()) =>
            {
                Some("GamePortEditBox".to_string())
            }
            4 if self.sp_profile.as_ref().is_some_and(|p| p.edit.focused) => {
                Some("NewProfileEditBox".to_string())
            }
            8 if self
                .lan_join
                .as_ref()
                .is_some_and(|j| j.player_name.focused) =>
            {
                Some("PlayerNameEditBox".to_string())
            }
            11 if self
                .lan_chatroom
                .as_ref()
                .is_some_and(|c| c.chat_input.focused) =>
            {
                Some("ChatEditBox".to_string())
            }
            3 | 4 | 8 | 11 => self
                .focus_frame
                .as_ref()
                .filter(|(s, _)| *s == cur)
                .map(|(_, n)| n.clone()),
            _ => None,
        }
    }

    /// 全焦点承载清位（编辑框聚焦域＋按钮焦点槽；E-0061 `FUN_6f09cca0` 旧
    /// `+0xb0` 失焦面＋增补十事实㊳ 槽44 `FUN_6f0befa0`＝清域A bit1（激活·持焦
    /// 显示位，事实㊷ 位名定谳）＋同通知对合＝产品失焦面单点）。
    pub(super) fn defocus_all(&mut self, cur: u8) {
        match cur {
            3 => {
                if let Some(o) = self.options_widgets.as_mut() {
                    o.blur_editbox_for_control_click();
                }
            }
            4 => {
                if let Some(p) = self.sp_profile.as_mut() {
                    p.edit.set_focused(false);
                }
            }
            8 => {
                if let Some(j) = self.lan_join.as_mut() {
                    j.player_name.set_focused(false);
                }
            }
            11 => {
                if let Some(c) = self.lan_chatroom.as_mut() {
                    c.chat_input.set_focused(false);
                }
            }
            _ => {}
        }
        if self.focus_frame.as_ref().is_some_and(|(s, _)| *s == cur) {
            self.focus_frame = None;
        }
    }

    /// 环目标接受（E-0325 增补十事实㊳ 槽43 试接接受对合）：编辑框目标＝聚焦
    /// 写（`set_focused(true)`＝域A|=2 编辑框承载）；按钮目标＝按钮焦点槽
    /// [`Self::focus_frame`] 写入（域A bit1（激活·持焦显示位）|=2 承载；可见
    /// 效应＝槽66 状态重选＝四态名集已定谳〔`tabnav::BUTTON_TEXTURE_STATE_NAMES`〕
    /// 而纹理槽位名沿留⇒索引通道未建不接线）。返回是否编辑框目标。屏 8 声明环无编辑框入边
    /// （五帧开链）＝臂形完备性保留（语料钉，`menu_tabring_e0325`）。
    pub(super) fn accept_ring_target(&mut self, cur: u8, target: &str) -> bool {
        match (cur, target) {
            (4, "NewProfileEditBox") => {
                if let Some(p) = self.sp_profile.as_mut() {
                    p.edit.set_focused(true);
                }
                true
            }
            (8, "PlayerNameEditBox") => {
                if let Some(j) = self.lan_join.as_mut() {
                    j.player_name.set_focused(true);
                }
                true
            }
            (11, "ChatEditBox") => {
                if let Some(c) = self.lan_chatroom.as_mut() {
                    c.chat_input.set_focused(true);
                }
                true
            }
            (3, _) | (4, _) | (8, _) | (11, _) => {
                self.focus_frame = Some((cur, target.to_string()));
                false
            }
            _ => false,
        }
    }

    /// FDF 域 Tab 环步进臂（MENU-FOCUS5-W R184；[`super::super::tabnav`] 声明环表
    /// 消费——E-0325 增补十事实㉟ 注册记录解析＝环边数据源＋事实㊱ 环构建
    /// 五路模型＋事实㊳ 按钮焦点面＋增补九事实㉞ 查不得自拒；R179
    /// `tab_handover_editbox` 基座升级）。当前聚焦帧（编辑框或按钮槽）在环
    /// ＝按声明出边移交（旧焦点失焦＝`FUN_6f09cca0` 移交面；目标编辑框＝
    /// 聚焦写＝环回边承载〔屏 11 `CancelButton→ChatEditBox`/屏 4
    /// `ProfileButton→NewProfileEditBox`＝R179「环回边不可承载」登记闭合〕；
    /// 目标按钮＝槽接受）；环外帧/声明开链端＝自拒零焦点写（事实㉞ 查不得
    /// 臂对合；开链端闭合边＝slot55 默认环边＝增补十沿留4 登记不造）。返回
    /// true＝承接（环臂已答，不落 E-0094 域步进——两域互斥门＝工程接线
    /// 声明；无聚焦承载＝false＝R179 未聚焦落既有臂维持）。
    pub(super) fn tab_ring_step(&mut self, cur: u8) -> bool {
        let Some(name) = self.current_focus_frame(cur) else {
            return false;
        };
        match super::super::tabnav::ring_next(cur, &name) {
            Some(target) => {
                // 移交＝旧焦点失焦＋新焦点接受（E-0061 移交面＋事实㊳ 接受闭环；
                // notify vt+0xf0→0x40090068 fire＝契约面，观察者未登记）。
                self.defocus_all(cur);
                let editbox_target = self.accept_ring_target(cur, target);
                let accept = if editbox_target { "EDITBOX" } else { "BUTTON" };
                println!(
                    "TAB-NAV screen={cur} host=\"{name}\" next=\"{target}\" accept={accept} (声明环边移交；旧焦点槽44 失焦对合)"
                );
                true
            }
            None => {
                let member = super::super::tabnav::ring_is_member(cur, &name);
                println!(
                    "TAB-NAV screen={cur} host=\"{name}\" step=REJECT ({}＝零焦点写自拒〔增补九事实㉞ 查不得臂对合〕)",
                    if member {
                        "声明开链端＝闭合边属 slot55 默认环边＝增补十沿留4 登记不造"
                    } else {
                        "环外帧＝查不得"
                    }
                );
                true
            }
        }
    }

    /// 键面运行期（E-0094④ 键面归类→tab/return/space/escape。批尾 pump 消费
    /// 延迟切屏边沿+可见状态单源重走）。
    pub fn feed_face(&mut self, face: KeyFace, r: &InputReadings) {
        // 弹窗模态门（E-0246 [0x5f] 屏隐藏模型）：屏输入死——**键面已证例外**
        // =弹窗键处理器 FUN_6f297630（E-0272 事实③+刀三字节复译）：
        // 回车 0x201/ESC 0x200 双门→点击音+close(ECX=宿主延迟切屏域,1)。
        if super::super::mouse::dialog_blocks(self) {
            let engine_key = match face {
                KeyFace::Return => 0x201,
                KeyFace::Escape => ESC_KEY_CODE,
                _ => 0,
            };
            if engine_key != 0 && super::super::mouse::popup_key_close(self, engine_key) {
                return;
            }
            println!(
                "DIALOG-BLOCK input=key face={face:?} (屏隐藏期键面不路由——已证键路仅 ESC/回车)"
            );
            return;
        }
        // Title case1（E-0126⑩ 事件1→SetScreen(2)）：触发源宿主侧未逐键取证，
        // 菜单相位以四导航键面显式承载并统一走音频过渡入口（工程接线声明）。
        // **鼠标不承接此触发**（E-0244 无 Title 鼠标注册控件面——不以鼠标=Enter
        // 替代，见 consume_click HIT-MISS 支）。
        if self.rt.mgr.current == Some(0) {
            if matches!(
                face,
                KeyFace::Tab | KeyFace::Return | KeyFace::Space | KeyFace::Escape
            ) {
                self.switch_with_audio(2, "title-case1");
                self.refresh();
            } else {
                println!("UNROUTED-KEY face=unrouted screen=0 (E-0102 口径：不在库键不造)");
            }
            return;
        }
        let Some(cur) = self.rt.mgr.current else {
            return;
        };
        let since = self.rt.log.len();
        match face {
            KeyFace::Tab => {
                // FDF 域 Tab 环臂先行（MENU-FOCUS5-W R184 环模型升级＝增补十事实
                // ㉟㊱㊳ 消费；编辑框/按钮焦点槽聚焦＝声明环步进移交或查不得
                // 自拒承接）。**Shift 位移出门＝事实㊴ 销案对合**：FDF 域 Tab 臂
                // 无 Shift 判定（主臂带零修饰键探针＋键码 0x203 无修饰位，
                // K11g）⇒ Shift+Tab ≡ Tab＝同臂同移交/自拒；ctrl/alt 两支＝两域
                // 互斥门工程声明维持（跨域关系未取证域，R178 先例）——按下时
                // 落 E-0094 域既有转录面（win32 域 Shift=backward＝另一域不混
                // 用）。无聚焦承载＝false＝落 E-0094 域步进（R179 承载维持）。
                let handed = !r.ctrl && !r.alt && self.tab_ring_step(cur);
                if !handed {
                    let nav = nav_input(&self.rt, cur, r);
                    for e in self.rt.tab_key(cur, &nav) {
                        print_kbdnav(&e);
                    }
                }
            }
            KeyFace::Return => {
                let out = self.rt.return_key(cur, &MENU_ACTIVATE_GATE);
                self.after_activation(cur, &out);
            }
            KeyFace::Space => {
                let out = self.rt.space_key(cur, &MENU_ACTIVATE_GATE);
                self.after_activation(cur, &out);
            }
            KeyFace::Escape => {
                // E-0323②⑤：屏 8 ESC 先保存非空玩家名到偏好 0x41；屏 11 ESC 触发 case 1 Cancel（退回 DAT_6fb69028）。
                if cur == 8 {
                    if let Some(lj) = self.lan_join.as_ref() {
                        if lj.save_to_prefs(&mut self.rt.prefs) {
                            self.save_prefs(&[crate::glue::lansession::LAN_PLAYER_NAME_PREF_ID]);
                        }
                    }
                } else if cur == 11 {
                    self.rt.dispatch_case(11, 1, 0);
                    self.pump_batch(Some(cur), since);
                    return;
                }
                // MainMenu 槽21 分流输入 None（realm 态/栈尾值=宿主态，E-0121③
                // 沿留⑤——路由登记不执行）；Options=Cancel 同体执行面；SP=N 表
                // 直切族（E-0064③）——逐屏分档见 kbdnav escape_key 档注。
                let out = self.rt.escape_key(cur, ESC_KEY_CODE, None);
                for e in &out {
                    print_kbdnav(e);
                }
            }
            KeyFace::Unrouted => {
                println!("UNROUTED-KEY face=unrouted screen={cur} (E-0102 口径：不在库键不造)");
            }
        }
        self.pump_batch(Some(cur), since);
    }

    /// 激活批后置：扩屏 case 路由（E-0123/E-0125/E-0126 退场语义消费——
    /// 路由门=`ROUTE_SCREENS`；首批三屏 case 全在 evtrt 内分发）。
    pub(in crate::menuflow) fn after_activation(&mut self, cur: u8, out: &[KbdNavEvent]) {
        for e in out {
            print_kbdnav(e);
        }
        if screenmgr::ROUTE_SCREENS.contains(&cur) {
            let cases: Vec<u32> = out
                .iter()
                .filter_map(|e| match e {
                    KbdNavEvent::Dispatched { case, .. } => Some(*case),
                    _ => None,
                })
                .collect();
            for case in cases {
                let log0 = self.rt.mgr.log.len();
                match self.rt.mgr.route_case(cur, case) {
                    Ok(()) => {
                        for e in &self.rt.mgr.log[log0..] {
                            if let ScreenEvent::Ext(x) = e {
                                println!("EXT-EVENT screen={cur} case={case:#x} event={x:?}");
                            }
                        }
                    }
                    Err(screenmgr::RouteError::UnknownCase { screen, code }) => {
                        println!("ROUTE-UNKNOWN screen={screen} case={code:#x} (case 表=在案全集)");
                    }
                    Err(screenmgr::RouteError::ScreenUnsupported(i)) => {
                        println!("UNIMPLEMENTED-SCREEN screen={i} reason=route-gate");
                    }
                }
            }
        }
    }
}
