//! MenuRuntime·定标/宿主缩放/切屏/选项控件入口（`impl MenuRuntime` 分文件承载，2026-12-11 自 `runtime.rs` 外移）。

use super::*;

impl MenuRuntime {
    /// 当前 UI 定标（E-0235 勘误② 单一源：宿主满宽/0.8；随 `host` 宽度求值
    /// ——窗口拉伸=宿主宽变化 ⇒ 布局随宽缩放，原版=布局相对宿主分辨率的
    /// 单值 scale 行为。800 宽=1000 与既有缺省常量 [`UI_SCALE`] 同值）。
    #[allow(dead_code)]
    pub(crate) fn ui_scale(&self) -> f32 {
        ui_scale_of(&self.host)
    }

    /// 当前分轴 UI 定标 `(W/0.8, H/0.6)`（E-0297 / E-0313 / E-0224）。
    pub(crate) fn ui_scale_xy(&self) -> crate::fdf::layout::UiScale {
        ui_scale_xy_of(&self.host)
    }

    /// 宿主域更新（窗口拉伸/建窗；E-0235 勘误① 物理像素客户域）：写
    /// `host`（布局单一源入参）与 `viewport`（鼠标钳制域，E-0244①）两读侧
    /// 后 [`Self::refresh`] 单源重走当前屏——按钮/命中域随客户区缩放
    /// （2026-12-04 缺陷刀：此前 Resized 只重配 surface，布局滞留 800×600
    /// 像素域=拉伸后按钮不动、超域点击全失）。宽高=clamp 后 surface 配置值
    /// （=实际渲染域）。
    pub fn resize_host(&mut self, w: u32, h: u32) {
        self.host = LayoutRect {
            c: [0.0, 0.0, h as f32, w as f32],
        };
        self.viewport = crate::glue::mousehit::Viewport {
            x0: 0.0,
            x1: w as f32,
            y0: 0.0,
            y1: h as f32,
        };
        self.refresh();
    }

    /// SetScreen 统一过渡入口（E-0008 状态机+E-0029 描述符×E-0129 编排；
    /// 支持域外屏=UnimplementedScreen 显式结构化行，不静默）。
    pub(in crate::menuflow) fn switch_with_audio(&mut self, target: u8, path: &str) {
        let from = self.rt.mgr.current;
        let log0 = self.rt.mgr.log.len();
        match self.rt.mgr.set_screen_with_audio(
            target,
            0,
            &mut self.director,
            &self.screens,
            AUDIO_VERSION,
            AUDIO_PICK,
            AUDIO_RAND,
        ) {
            Ok(_outcome) => {
                println!(
                    "SCREEN-SWITCHED from={} to={} path={path}",
                    opt_u8(from),
                    target
                );
                for e in &self.rt.mgr.log[log0..] {
                    if let ScreenEvent::Ext(x) = e {
                        match x {
                            ExtEvent::AudioEntered { screen, outcome } => {
                                println!("AUDIO-ENTERED screen={screen} outcome={outcome:?}");
                            }
                            ExtEvent::AudioStopped { screen } => {
                                println!(
                                    "AUDIO-STOPPED screen={screen} (FUN_6f33d870——E-0273 音频槽 -1/查找 miss 支)"
                                );
                            }
                            ExtEvent::SetScreenLeaveFlag => {
                                println!("SWITCH-LEAVE-FLAG (FUN_6f2e6520 |=1)");
                            }
                            ExtEvent::ScreenFactoryFailed { target } => {
                                println!(
                                    "SCREEN-FACTORY-FAILED target={target} (framedef not found——哨兵 0x11)"
                                );
                            }
                            _ => {}
                        }
                    }
                }
                // 设置屏重进读回（E-0289⑤ 构建尾装载的重进对接；见
                // [`Self::enter_options_controls`] 与任务档未决⑤）。
                if target == 3 {
                    self.enter_options_controls(path);
                }
                // 主菜单重进对接（E-0166 槽55×E-0177：原版主菜单屏按需构造、
                // RealmSelect 子面构造即隐藏；单趟构建 ⇒ 每次切入屏 2 重走）。
                if target == 2 && super::super::assemble::reapply_main_menu_init(&mut self.rt) {
                    self.refresh();
                }
                if target == 1 {
                    // 屏 1 通用切入；带门输入=game_type_flags bit9（存档局位，
                    // EV2 事实⑫）。输入源=`(11,0)` 臂栅前登记（读档源=0x200
                    // 字面／创房源=1——E-0338 LMLOAD-EV S3 双形 flags，
                    // LMLOAD-SAVEDGAME-W 接线）；缺省（take 后）0＝新对局域
                    // （Skirmish Play E-0321 C1——9 参形全值 UNPROVEN，bit9 清
                    // ＝带门证据承载）。原版对应面＝启动体 `FUN_6f2848d0` 内
                    // `FUN_6f2e6520=SetScreen(1)` 两态同体同入口（S3 注记核）。
                    let gate = std::mem::take(&mut self.loading_gate_pending);
                    self.enter_loading_screen(gate);
                }
                // E-0323 C2/C3/C5：切入局域网四屏时同步偏好、面板可见性与输入框焦点。
                if target == 8 {
                    if let Some(lj) = self.lan_join.as_mut() {
                        lj.load_from_prefs(&mut self.rt.prefs);
                    }
                } else if target == 9 {
                    if let (Some(root9), Some(lmc)) = (
                        self.slots.get(9).and_then(|s| s.as_ref()).map(|s| s.root),
                        self.lm_create_list.as_ref(),
                    ) {
                        lmc.sync_panel_visibility_for_root(&mut self.rt.mgr.arena, root9);
                    }
                } else if target == 11 {
                    if let Some(chat) = self.lan_chatroom.as_mut() {
                        // MENU-EV9 §B（契约 MF-2）：进入屏 11 重走 `FUN_6f2bcd60` 聊天字体解析
                        // （偏好 `0x4e` → `UI\MiscUI.txt [ChatFonts]` → 回退 `MasterFont`，
                        // 字号 `FontHeights\ChatroomChatEditBox = 0.015`）。
                        let pref_4e = self
                            .rt
                            .prefs
                            .read_int(crate::font::misc_ui::CHAT_FONT_PREF_ID)
                            .max(0) as u32;
                        chat.sync_chat_font(
                            pref_4e,
                            &self.misc_ui,
                            crate::font::WAR3SKINS_DFST_PATH,
                        );
                        chat.chat_input.set_focused(true);
                    }
                } else if target == 8 && !self.lan_net.is_hosting() && !self.lan_net.is_client() {
                    // 进入屏 8 LMJoin：启动 UDP 6112 非阻塞找房广播（E-0325 增补一 C7）。
                    if self.lan_net.start_discovery() {
                        println!(
                            "LAN-DISCOVERY-START port={} (E-0325 增补一 C7)",
                            self.lan_net.discovery_port()
                        );
                    }
                }
                self.sync_timer_media_for_screen(target);
            }
            Err(BuildError::UnimplementedScreen(i)) => println!(
                "UNIMPLEMENTED-SCREEN screen={i} path={path} reason=screen-not-built-or-unsupported (E-0008 framedef-not-found 同语义门)"
            ),
            Err(other) => println!("SCREEN-ERROR path={path} detail={other:?}"),
        }
    }

    /// 设置屏重进读回（2026-11-19 设置交互窗；任务档未决⑤ 对接口径）。
    ///
    /// 原版 Options 屏按需构造，初值装载在构造尾（E-0289⑤ `FUN_6f295030`）；
    /// 本窗装配为 16 屏单趟构建 ⇒ 以「每次切入 screen 3」重走同一装载体对接：
    /// ① 偏好后端全量重载（落盘值优先于内存缓存——`FUN_6f024bf0` 全量装载形，
    /// E-0005/32/36 读链）→ ② `apply_options_prefs_init` 重算控件态
    /// `ok_values`。故「OK 落盘 → 重进」的控件态=落盘值；「Cancel 回读 →
    /// 重进」=原存储值。
    pub(in crate::menuflow) fn enter_options_controls(&mut self, why: &str) {
        self.reload_prefs_from_store();
        super::super::assemble::reapply_options_init(&mut self.rt, why);
        // E-0016 ctor `[+0x16c]=3` / E-0167② `slot55` 三面板全隐＋`OKButton` 初始禁用：
        // 每次切入屏 3 等价新建 `COptionsMenu`，复位 `tab_seq` 并重新隐藏全部三子面板，
        // 避免二次进入选项页时残留 `selected_tab` 使角层回到 `Options Stand` 后再点同 tab
        // 被 `NoOpSameTab` 吞掉、左侧背景板锁死。
        self.rt.tab_seq.unload();
        if let Some(ow) = self.options_widgets.as_mut() {
            ow.sync_from_prefs(&mut self.rt.prefs);
            ow.sync_active_tab(&mut self.rt.mgr.arena, None);
        }
        // E2：重进读回后分辨率投影行镜像随行（ok_values id0..id4 控件态=选中
        // 行初值；零偏好写）。
        self.sync_resolution_ok_row_values();
        self.refresh();
    }
}
