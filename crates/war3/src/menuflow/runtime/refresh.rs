//! MenuRuntime·整屏重走 [`MenuRuntime::refresh`]（`impl MenuRuntime` 分文件承载，2026-12-11 自 `runtime.rs` 外移）。
//! **单个 1341 行函数整段随迁、函数体零改动**——按函数不可拆，属 PROJECT.md「单函数不可拆」沿留正身
//! （同 `script_runtime/stream_vm.rs` `dispatch_loop` 口径，登记 `docs/CODE_AUDIT.md`）。

#[cfg(feature = "fontraster")]
use super::walk::editbox_text_emit_args;
use super::walk::{load_cache_misses, walk_and_load_with_widgets};
use super::*;

impl MenuRuntime {
    /// 可见状态单源重走（事件后调用；`REFRESH-FRAME` 行=载体版本号推进）：
    /// 当前屏重走（槽9 守卫位消费侧——弹窗隐藏屏根=整屏出表，E-0216）→
    /// 弹窗层附加（face.visible 门）→ 载荷对位重建 → `visual_epoch` 递增。
    pub fn refresh(&mut self) {
        // 屏 5/6/9/10/13/14 入场懒装载（E-0316/E-0320/E-0323：屏 5 走偏好 autoload，屏 9 走偏好 0x45 或 Maps\ 根，
        // 屏 6/10/13/14 走模式根枚举；set_screen 直切与 switch_with_audio 两入口同归此单一收口点，loaded 旗防重入）。
        match self.rt.mgr.current {
            Some(5) => {
                let fresh_load = self.map_list.as_ref().is_some_and(|ml| !ml.loaded);
                if fresh_load {
                    if let Some(ml) = self.map_list.as_mut() {
                        ml.load_from_pref(&mut self.rt.prefs);
                    }
                    // 装载几何审计行（工程承载=MOUSE-CANDIDATES 同族：列表行命中
                    // =容器矩形+行高，行帧为动态渲染叠加非槽55 注册控件——装配期
                    // 候选表不覆盖，此行=子进程测试坐标单一源）。
                    let container = self
                        .map_list
                        .as_ref()
                        .map(|ml| ml.container_frame)
                        .unwrap_or_default();
                    if let Some(slot) = self.slots.get(5).and_then(|s| s.as_ref()) {
                        let ui_scale = self.ui_scale_xy();
                        if let Some(lr) = self.map_list.as_ref().and_then(|ml| {
                            ml.container_rect_xy(
                                &self.rt.mgr.arena,
                                &slot.tree,
                                slot.root,
                                self.host,
                                ui_scale,
                                container,
                            )
                        }) {
                            println!(
                                "MAPLIST-GEOMETRY container={container} rect=[{:.0},{:.0},{:.0},{:.0}] row_h={:.1} (装载几何审计——列表行命中测试坐标源)",
                                lr[0],
                                lr[1],
                                lr[2],
                                lr[3],
                                (crate::glue::maplist::ROW_HEIGHT_UI * ui_scale.y).max(1.0)
                            );
                        }
                    }
                }
            }
            Some(9) => {
                if let Some(ml) = self.lm_create_list.as_mut() {
                    if !ml.loaded {
                        ml.load_from_pref_or_maps_root(&mut self.rt.prefs);
                    }
                }
            }
            Some(cur @ (6 | 10 | 13 | 14)) => {
                if let Some(ml) = self.file_list_for_screen_mut(cur) {
                    if !ml.loaded {
                        ml.load_from_root();
                    }
                }
                if cur == 6 {
                    if let Some(cc) = self.custom_campaign_list.as_ref() {
                        cc.sync_custom_campaign_difficulty_panel(&mut self.rt.mgr.arena);
                    }
                }
            }
            _ => {}
        }
        let dialog_visible = self.dialog_visible();
        let mut frame = FrameVisual::default();
        {
            let Self {
                slots,
                chain,
                gamedir,
                rt,
                director,
                font,
                text_measurer: _text_measurer,
                host,
                dialog_tree,
                dialog_root,
                dialog_cache,
                logo: self_logo,
                hover_frame,
                pressed_frame,
                bn_buttons_disabled,
                fps_text: _fps_text,
                options_widgets,
                map_list,
                custom_campaign_list,
                view_replay_list,
                load_saved_list,
                lan_join,
                lm_create_list,
                lan_create_extras,
                lm_load_list,
                lan_chatroom,
                misc_ui: _misc_ui,
                lan_error_strings,
                sp_profile,
                loading_visual,
                ..
            } = self;
            // 分轴定标单一源（host 宽高派生 `(W/0.8, H/0.6)`；E-0297 / E-0313）。
            let ui_scale = ui_scale_xy_of(host);
            // 真测回调跟随当前分轴定标（第 106 轮 ③：旧形 'static 句柄持装配期定标）。
            #[cfg(feature = "fontraster")]
            if let Some(m) = _text_measurer {
                m.set_ui_scale_xy(ui_scale);
            }
            let skin_resolver: &dyn crate::audio::NameResolver = &director.resolver;
            if let Some(cur) = rt.mgr.current {
                if let Some(slot) = slots.get_mut(cur as usize) {
                    if let Some(slot) = slot.as_mut() {
                        let active_list = match cur {
                            5 => map_list.as_ref(),
                            6 => custom_campaign_list.as_ref(),
                            9 => lm_create_list.as_ref(),
                            10 => lm_load_list.as_ref(),
                            13 => view_replay_list.as_ref(),
                            14 => load_saved_list.as_ref(),
                            _ => None,
                        };
                        let widget_overlay = if cur == 3 {
                            options_widgets.as_mut().map(|ow| {
                                ow.build_render_overlay_xy(
                                    &rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    *host,
                                    ui_scale,
                                )
                            })
                        } else if cur == 8 {
                            lan_join.as_ref().map(|lj| {
                                lj.build_render_overlay_xy(
                                    &rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    *host,
                                    ui_scale,
                                )
                            })
                        } else if cur == 4 {
                            // 屏 4 ProfilePanel 锚链＝自适应文字帧（StandardTitleTextTemplate/
                            // StandardSmallTextTemplate 族无显式宽高——E-0315 C1 求解器面）：
                            // 帧走查须带自适应叠层，否则整链布局未解＝三枚
                            // StandardMenuSmallButtonBaseBackdrop 石台＋编辑框背板零发射
                            // （War3xLocal SinglePlayerMenu.fdf ProfilePanel；2026-12-08 探针
                            // RECT/WRECT 两路对照在档任务记录——SelectProfileBackdrop 锚根
                            // 独解＝唯一幸存件）。
                            #[cfg(feature = "fontraster")]
                            let mut sp_ov = crate::render::WidgetRenderOverlay::adaptive(
                                _text_measurer.as_ref().map(|m| m.handle().0),
                            );
                            #[cfg(not(feature = "fontraster"))]
                            let mut sp_ov = crate::render::WidgetRenderOverlay::adaptive(None);
                            // 档案板编辑框 `NewProfileEditBox` 出字（E-0166 事实② 槽 55 初始化／
                            // E-0334 事实② `+0x254` 字号 0.015／E-0315 事实⑤ 光标与滚动）：
                            // 走控件叠层同承载（`walk_and_load_with_widgets` 的光标站→主文字站序，
                            // 与屏 3/8/11 同一消费面），不另开直发站以免双发。
                            if let Some(pb) = sp_profile.as_ref() {
                                if let Some(eb) = super::super::sp_profile::editbox_rect_px_xy(
                                    &rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    *host,
                                    ui_scale,
                                    &sp_ov,
                                ) {
                                    sp_ov.editbox_text = Some(pb.text_overlay_xy(eb, ui_scale));
                                    sp_ov.editbox_caret =
                                        pb.caret_overlay_xy(&slot.tree, eb, ui_scale);
                                }
                            }
                            Some(sp_ov)
                        } else if cur == 11 {
                            lan_chatroom.as_ref().map(|chat| {
                                chat.build_render_overlay_xy(
                                    &rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    *host,
                                    ui_scale,
                                )
                            })
                        } else if let Some(ml) = active_list {
                            let mut ov = ml.build_render_overlay_xy(
                                &rt.mgr.arena,
                                &slot.tree,
                                slot.root,
                                *host,
                                ui_scale,
                            );
                            if cur == 9 {
                                if let Some(ex) = lan_create_extras.as_ref() {
                                    ex.apply_to_overlay_xy(
                                        &rt.mgr.arena,
                                        &slot.tree,
                                        slot.root,
                                        *host,
                                        ui_scale,
                                        &ml.adv_options,
                                        &mut ov,
                                    );
                                }
                            }
                            Some(ov)
                        } else if cur == 1 {
                            // 屏 1 `CLoading`（LOADING-SCREEN-W R242，E-0165 增补事实③＋B2）：
                            // 自适应文本度量＋地图 `.w3i`/`.wts` 装载文本覆写（自定义路标题/副标题/正文；
                            // 近战路地图名）。面板显隐已在切入屏 1 时落帧树 `flags_c`。
                            #[cfg(feature = "fontraster")]
                            let mut ld_ov = crate::render::WidgetRenderOverlay::adaptive(
                                _text_measurer.as_ref().map(|m| m.handle().0),
                            );
                            #[cfg(not(feature = "fontraster"))]
                            let mut ld_ov = crate::render::WidgetRenderOverlay::adaptive(None);
                            if let Some(lv) = loading_visual.as_ref() {
                                lv.apply_runtime_text(&rt.mgr.arena, &mut ld_ov);
                            }
                            Some(ld_ov)
                        } else {
                            None
                        };
                        walk_and_load_with_widgets(
                            slot,
                            chain,
                            gamedir,
                            &rt.mgr.arena,
                            *host,
                            cur,
                            false,
                            font.as_ref(),
                            self_logo.as_ref(),
                            hover_frame.filter(|(hs, _)| *hs == cur).map(|(_, hf)| hf),
                            pressed_frame.filter(|(ps, _)| *ps == cur).map(|(_, pf)| pf),
                            *bn_buttons_disabled,
                            cur == 3 && rt.tab_seq.selected_tab.is_none(),
                            Some(skin_resolver),
                            widget_overlay.as_ref(),
                        );
                        // FPS 帧（用户裁定 2026-11-20：原版 1.27.0.52240 菜单
                        // **默认左下角**显示 FPS——版本帧〔E-0166④〕同机制无名代码
                        // 建帧；MENU-EV9 §C.4 契约 MF-3：经屏根分支 2 / 槽 0 分支 4
                        // 路由走 `dfst` 面，文本由窗口层每秒更新并驱动本 refresh；
                        // headless 不设文本=零波及）。
                        #[cfg(feature = "fontraster")]
                        if let (Some(f), Some(text)) = (font.as_ref(), _fps_text.as_deref()) {
                            let page_base = slot.list.textures.len() as u32;
                            let mut provider =
                                crate::render::AtlasGlyphProvider::new(f.cache, f.atlas, page_base)
                                    .with_font_file(f.file);
                            if let Some(cjk) = f.cjk_cache {
                                provider = provider.with_cjk_cache(cjk);
                            }
                            let viewport_y = host.c[2] - host.c[0];
                            let fps_route = crate::font::screen_root_chain::route_unnamed_code_frame(
                                crate::font::screen_root_chain::screen_inherits_standard_frame_template(cur),
                                None,
                                viewport_y,
                            );
                            let px_h = crate::font::metrics::pixel_height_e0236(
                                fps_route.height_ui() * ui_scale.y,
                                super::super::MENU_Y_SCALE,
                            ) as f32;
                            let x_left = host.c[1] + 0.0082 * ui_scale.x;
                            let fps_w = (0.25 * ui_scale.x).max(200.0);
                            let rect = [x_left, host.c[2] - px_h, x_left + fps_w, host.c[2]];
                            let quads = crate::render::frameui::text_markup_quads_e0224_anchored(
                                text,
                                px_h as u16,
                                0,
                                crate::font::MarkupAlign::Left,
                                crate::render::frameui::MarkupVAlign::Top,
                                fps_w,
                                [1.0; 4],
                                rect,
                                px_h,
                                super::super::MENU_Y_SCALE,
                                0.0,
                                &provider.unnamed_code_frame_face_view(),
                            );
                            println!(
                                "FPS-EMIT screen={cur} text={text} quads={} left={x_left:.1} px_h={px_h} (用户裁定 2026-11-20：原版 1.27.0.52240 默认左下角)",
                                quads.len()
                            );
                            slot.list.quads.extend(quads);
                            for (k, payload) in provider.page_payloads().into_iter().enumerate() {
                                let key = format!("atlas://frizqt/page{k}");
                                slot.payload_cache.insert(key.clone(), payload);
                                slot.list.textures.push(key);
                                slot.list.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
                            }
                        }
                        // E-0317/E-0320/E-0323：单人及局域网文件列表屏（5/6/9/10/13/14）行标题/角标与 MapInfoPane 文本发射。
                        #[cfg(feature = "fontraster")]
                        if matches!(cur, 5 | 6 | 9 | 10 | 13 | 14) {
                            if let (Some(f), Some(ov), Some(ml)) =
                                (font.as_ref(), widget_overlay.as_ref(), active_list)
                            {
                                let page_base = slot.list.textures.len() as u32;
                                let mut provider = crate::render::AtlasGlyphProvider::new(
                                    f.cache, f.atlas, page_base,
                                )
                                .with_font_file(f.file);
                                if let Some(cjk) = f.cjk_cache {
                                    provider = provider.with_cjk_cache(cjk);
                                }
                                let px_h = crate::font::metrics::pixel_height_e0236(
                                    0.011 * ui_scale.y,
                                    super::super::MENU_Y_SCALE,
                                )
                                .max(10) as f32;
                                // MENU-EV9 §C.3 ＋ E-0317 增补补事实④（本窗消费收口 E-0317
                                // 「字号绑定链未消费」沿留）：列表行项宿主＝类I 显式 Skin
                                // 通道（`FUN_6f0a9560` 建帧后显式
                                // `FUN_6f324ad0("MasterFont") → FUN_6f09ce60`）——face 落
                                // dfst（skins `[Default] MasterFont`，E-0275②）；字号＝
                                // `[FontHeights]` 键（屏 9 `CListBoxItemWar3` 显示名
                                // `+0x1ec`＝`MapListBoxItem` 生效 `0.013`／角标 `+0x200`＝
                                // `MapListBoxMaxPlayers`，读站 `0x6f29457f`/`0x6f2944a4 ∈
                                // FUN_6f294260`）。屏 5/6/10/13/14 行字号键未逐屏取证＝
                                // 维持行高派生旧承载（`cur != 9` 时两键为 `None`）。
                                let row_face = provider.master_font_skin_face_view();
                                let row_px_h = if cur == 9 {
                                    _misc_ui.map_list_row_item_height().map(|h| {
                                        crate::font::metrics::pixel_height_e0236(
                                            h * ui_scale.y,
                                            super::super::MENU_Y_SCALE,
                                        ) as f32
                                    })
                                } else {
                                    None
                                };
                                let badge_px_h = if cur == 9 {
                                    _misc_ui.map_list_row_max_players_height().map(|h| {
                                        crate::font::metrics::pixel_height_e0236(
                                            h * ui_scale.y,
                                            super::super::MENU_Y_SCALE,
                                        ) as f32
                                    })
                                } else {
                                    None
                                };
                                let pad_px =
                                    crate::glue::maplist::ROW_ICON_TEXT_PAD_UI * ui_scale.x;
                                // 影色（E-0317 增补 S9ROWS-EV Q7：`0xff000000`）——屏 9 行
                                // 钉面携位移（`None`＝旧承载无影）。
                                let row_shadow_color = crate::glue::mapinfo::argb_to_rgba_f32(
                                    crate::glue::mapinfo::COLOR_ROW_TEXT_SHADOW,
                                );
                                for row in &ov.map_list_rows {
                                    let tx0 = (row.icon_px[2]
                                        + row.text_pad_px.unwrap_or(pad_px * 0.35))
                                    .min(row.row_px[2]);
                                    let avail_w = (row.row_px[2] - tx0).max(0.0);
                                    if avail_w > 1.0 && !row.text.is_empty() {
                                        let q =
                                            crate::render::frameui::text_markup_quads_e0224_anchored(
                                                &row.text,
                                                row_px_h.unwrap_or(px_h) as u16,
                                                0,
                                                crate::font::MarkupAlign::Left,
                                                crate::render::frameui::MarkupVAlign::Middle,
                                                avail_w,
                                                row.text_color,
                                                [tx0, row.row_px[1], row.row_px[2], row.row_px[3]],
                                                row_px_h.unwrap_or(px_h),
                                                super::super::MENU_Y_SCALE,
                                                0.0,
                                                &row_face,
                                            );
                                        // 影先主后（E-0234① 提交序；屏 9 行钉面携位移）。
                                        match row.text_shadow_delta_px {
                                            Some(delta) => slot.list.quads.extend(
                                                crate::render::frameui::shadow_quads_e0234(
                                                    &q,
                                                    delta,
                                                    row_shadow_color,
                                                ),
                                            ),
                                            None => slot.list.quads.extend(q),
                                        }
                                    }
                                    if let Some(badge) = row.badge.as_deref() {
                                        let bw = (row.icon_px[2] - row.icon_px[0]).max(1.0);
                                        let badge_h = badge_px_h.unwrap_or((px_h * 0.85).max(8.0));
                                        let q =
                                            crate::render::frameui::text_markup_quads_e0224_anchored(
                                                badge,
                                                badge_h as u16,
                                                0,
                                                crate::font::MarkupAlign::Center,
                                                crate::render::frameui::MarkupVAlign::Middle,
                                                bw,
                                                row.badge_color.unwrap_or([1.0; 4]),
                                                row.icon_px,
                                                badge_h,
                                                super::super::MENU_Y_SCALE,
                                                0.0,
                                                &row_face,
                                            );
                                        match row.badge_shadow_delta_px {
                                            Some(delta) => slot.list.quads.extend(
                                                crate::render::frameui::shadow_quads_e0234(
                                                    &q,
                                                    delta,
                                                    row_shadow_color,
                                                ),
                                            ),
                                            None => slot.list.quads.extend(q),
                                        }
                                    }
                                }
                                // 屏 9 的地图信息自 E-0331 C2 起由 `MapInfoPane` 子屏承载（FDF 帧位＋
                                // `Layout` 写序列），不再走本粗略行发射；屏 5/6/10/13/14 维持原路。
                                let info_rect = (cur != 9)
                                    .then(|| {
                                        ml.container_rect_xy(
                                            &rt.mgr.arena,
                                            &slot.tree,
                                            slot.root,
                                            *host,
                                            ui_scale,
                                            crate::glue::maplist::MAP_INFO_PANE_CONTAINER_FRAME,
                                        )
                                    })
                                    .flatten();
                                if let (Some(ir), Some(disp)) =
                                    (info_rect, ml.map_info.display.as_ref())
                                {
                                    let lines = [
                                        disp.map_name.as_str(),
                                        disp.suggested_players.as_str(),
                                        disp.map_size.as_str(),
                                        disp.map_tileset.as_str(),
                                        disp.map_desc.as_str(),
                                    ];
                                    let line_step = px_h * 1.35;
                                    let mut y_cur = ir[1]
                                        + crate::glue::maplist::ROW_HEIGHT_UI * ui_scale.y
                                        + 8.0;
                                    let w = (ir[2] - ir[0] - 8.0).max(1.0);
                                    for text in lines {
                                        if y_cur + line_step > ir[3] {
                                            break;
                                        }
                                        if !text.is_empty() {
                                            let q = crate::render::frameui::text_markup_quads_e0224_anchored(
                                                text,
                                                px_h as u16,
                                                0,
                                                crate::font::MarkupAlign::Left,
                                                crate::render::frameui::MarkupVAlign::Top,
                                                w,
                                                [1.0; 4],
                                                [ir[0] + 4.0, y_cur, ir[2] - 4.0, y_cur + line_step],
                                                px_h,
                                                super::super::MENU_Y_SCALE,
                                                0.0,
                                                &provider,
                                            );
                                            slot.list.quads.extend(q);
                                        }
                                        y_cur += line_step;
                                    }
                                }
                                for (k, payload) in provider.page_payloads().into_iter().enumerate()
                                {
                                    let key = format!("atlas://maplist/page{k}");
                                    slot.payload_cache.insert(key.clone(), payload);
                                    slot.list.textures.push(key);
                                    slot.list.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
                                }
                            }
                        }
                        // E-0323 C2/C3/C5：局域网屏动态文字发射（屏 8 PlayerNameEditBox/房间行、
                        // 屏 11 GameNameValue/TeamSetup 槽位/ChatTextArea/ChatEditBox）。屏 9
                        // `GameSpeedValue` 不在此直发——走控件叠层的运行期文本覆写
                        // （`LanCreateExtras::apply_to_overlay`，LMCREATE-W K4）。
                        #[cfg(feature = "fontraster")]
                        if matches!(cur, 8 | 11) {
                            if let Some(f) = font.as_ref() {
                                let page_base = slot.list.textures.len() as u32;
                                // 五档 face 挂载（MENU-EV10 契约①/MENU-EV11 契约①——
                                // 屏 11 `ChatEditBox` `FUN_6f2a1f40` 产物可落任一档）。
                                let provider = with_all_chat_faces(
                                    crate::render::AtlasGlyphProvider::new(
                                        f.cache, f.atlas, page_base,
                                    )
                                    .with_font_file(f.file),
                                    f,
                                );
                                let px_h = crate::font::metrics::pixel_height_e0236(
                                    0.011 * ui_scale.y,
                                    super::super::MENU_Y_SCALE,
                                )
                                .max(10) as f32;
                                let fallback_ov = crate::render::WidgetRenderOverlay::adaptive(
                                    super::super::lan::lan_subscreen_measurer(
                                        cur,
                                        lan_join.as_ref(),
                                        lan_create_extras.as_ref(),
                                        lan_chatroom.as_ref(),
                                    )
                                    .map(|h| h.0),
                                );
                                let rects = crate::render::frameui::layout_px_rects_with_widgets_xy(
                                    &rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    *host,
                                    ui_scale,
                                    widget_overlay.as_ref().unwrap_or(&fallback_ov),
                                );
                                let mut emit_text =
                                    |text: &str,
                                     r: [f32; 4],
                                     color: [f32; 4],
                                     align: crate::font::MarkupAlign,
                                     h: f32,
                                     flags: u32| {
                                        if text.is_empty() {
                                            return;
                                        }
                                        let w = (r[2] - r[0]).max(1.0);
                                        let q =
                                        crate::render::frameui::text_markup_quads_e0224_anchored(
                                            text,
                                            h as u16,
                                            flags,
                                            align,
                                            crate::render::frameui::MarkupVAlign::Middle,
                                            w,
                                            color,
                                            r,
                                            h,
                                            super::super::MENU_Y_SCALE,
                                            0.0,
                                            &provider.editbox_face_view(),
                                        );
                                        slot.list.quads.extend(q);
                                    };
                                // C10（2026-12-06 M-TEXT-3）：编辑框主文字直发的
                                // quad 收集后延后并入（`emit_text` 闭包独占借用
                                // `slot.list.quads`——E0501；编辑框与行/聊天区文本
                                // 无重叠，painter 序后移无视觉差）。
                                let mut deferred_editbox_quads: Vec<crate::render::DrawQuad> =
                                    Vec::new();
                                match cur {
                                    8 => {
                                        if let Some(lj) = lan_join.as_ref() {
                                            if let Some(eb) = super::super::lan::find_rect_by_name(
                                                &rt.mgr.arena,
                                                &rects,
                                                "PlayerNameEditBox",
                                            ) {
                                                // MENU-EV9 §A（契约 MF-1）：屏 8 屏根 `LocalMultiplayerJoin`
                                                // 继承 `StandardFrameTemplate`（`MasterFont 0.015`）⇒ 走屏根
                                                // 分支 2 句柄量化回算高（Y=600 `0x3c75c290`/15px，Y=768 `0x3c733334`/19px）。
                                                let viewport_y = host.c[2] - host.c[0];
                                                let font_h =
                                                    crate::render::frameui::resolve_editbox_font_height_in_tree(
                                                        &lj.player_name,
                                                        &slot.tree,
                                                        "PlayerNameEditBox",
                                                        viewport_y,
                                                    );
                                                let (_, container) = editbox_text_emit_args(
                                                    &lj.player_name,
                                                    eb,
                                                    ui_scale,
                                                    font_h,
                                                );
                                                let txt_ov =
                                                    crate::render::frameui::EditBoxTextOverlay {
                                                        text: lj.player_name.text.clone(),
                                                        container_px: container,
                                                        font_height_ui: font_h,
                                                        color: [1.0; 4],
                                                        scroll: Some(crate::render::frameui::editbox_scroll_e0334b::EditBoxScrollCarrier::from_editbox(
                                                            lj.player_name.text.len(),
                                                            lj.player_name.cursor,
                                                        )),
                                                    };
                                                deferred_editbox_quads.extend(
                                                    crate::render::frameui::editbox_main_text_quads_xy(
                                                        &txt_ov,
                                                        ui_scale,
                                                        super::super::MENU_Y_SCALE,
                                                        &provider.editbox_face_view(),
                                                    ),
                                                );
                                            }
                                            // E-0331 增补 C4：选中房间摘要两行（FDF `JUSTIFYRIGHT`、白字）——
                                            // `GameCreatorValue`＝房主名经截断省略体（可用宽＝值帧宽−标签文本宽、
                                            // 目标缓冲 16B）；`GameSpeedValue`＝4 键表串经 UI 串表展开。
                                            if let Some(vr) = super::super::lan::find_rect_by_name(
                                                &rt.mgr.arena,
                                                &rects,
                                                "GameCreatorValue",
                                            ) {
                                                let creator =
                                                    super::super::lan::lmjoin_summary::fit_game_creator_text_xy(
                                                        &slot.tree,
                                                        &lj.game_creator,
                                                        vr,
                                                        ui_scale,
                                                        &|k: &str| {
                                                        lan_error_strings
                                                            .get(k)
                                                            .cloned()
                                                            .unwrap_or_else(|| k.to_string())
                                                    },
                                                );
                                                emit_text(
                                                    &creator,
                                                    vr,
                                                    [1.0; 4],
                                                    crate::font::MarkupAlign::Right,
                                                    px_h,
                                                    0,
                                                );
                                            }
                                            if let Some(sr) = super::super::lan::find_rect_by_name(
                                                &rt.mgr.arena,
                                                &rects,
                                                "GameSpeedValue",
                                            ) {
                                                let speed = lj
                                                    .game_speed_key
                                                    .map(|k| {
                                                        lan_error_strings
                                                            .get(k)
                                                            .cloned()
                                                            .unwrap_or_else(|| k.to_string())
                                                    })
                                                    .unwrap_or_default();
                                                emit_text(
                                                    &speed,
                                                    sr,
                                                    [1.0; 4],
                                                    crate::font::MarkupAlign::Right,
                                                    px_h,
                                                    0,
                                                );
                                            }
                                            if let Some(ov) = widget_overlay.as_ref() {
                                                for row in &ov.map_list_rows {
                                                    emit_text(
                                                        &row.text,
                                                        [
                                                            row.row_px[0] + 4.0,
                                                            row.row_px[1],
                                                            row.row_px[2] - 4.0,
                                                            row.row_px[3],
                                                        ],
                                                        row.text_color,
                                                        crate::font::MarkupAlign::Left,
                                                        px_h,
                                                        0,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    11 => {
                                        if let Some(chat) = lan_chatroom.as_ref() {
                                            if let Some(gn) = super::super::lan::find_rect_by_name(
                                                &rt.mgr.arena,
                                                &rects,
                                                "GameNameValue",
                                            ) {
                                                emit_text(
                                                    &chat.game_name,
                                                    gn,
                                                    [1.0; 4],
                                                    crate::font::MarkupAlign::Left,
                                                    px_h,
                                                    0,
                                                );
                                            }
                                            if let Some(ov) = widget_overlay.as_ref() {
                                                for row in &ov.map_list_rows {
                                                    emit_text(
                                                        &row.text,
                                                        [
                                                            row.row_px[0] + 4.0,
                                                            row.row_px[1],
                                                            row.row_px[2] - 4.0,
                                                            row.row_px[3],
                                                        ],
                                                        row.text_color,
                                                        crate::font::MarkupAlign::Left,
                                                        px_h,
                                                        0,
                                                    );
                                                }
                                            }
                                            if let Some(eb) = super::super::lan::find_rect_by_name(
                                                &rt.mgr.arena,
                                                &rects,
                                                "ChatEditBox",
                                            ) {
                                                // MENU-EV9 §B（契约 MF-2）：屏 11 `GameChatroom ChatEditBox`
                                                // 由 `FUN_6f2bcd60` 走 `FUN_6f2a1f40`（`chat.chat_font_path`）＋
                                                // `[FontHeights] ChatroomChatEditBox = 0.015` 写 8 帧 `+0x30`
                                                // （分支 2 量化高，替代 R129 缺省档 0.012）。
                                                let viewport_y = host.c[2] - host.c[0];
                                                let font_h =
                                                    chat.resolved_chat_edit_height_ui(viewport_y);
                                                let (_, container) = editbox_text_emit_args(
                                                    &chat.chat_input,
                                                    eb,
                                                    ui_scale,
                                                    font_h,
                                                );
                                                let txt_ov =
                                                    crate::render::frameui::EditBoxTextOverlay {
                                                        text: chat.chat_input.text.clone(),
                                                        container_px: container,
                                                        font_height_ui: font_h,
                                                        color: [1.0; 4],
                                                        scroll: Some(crate::render::frameui::editbox_scroll_e0334b::EditBoxScrollCarrier::from_editbox(
                                                            chat.chat_input.text.len(),
                                                            chat.chat_input.cursor,
                                                        )),
                                                    };
                                                deferred_editbox_quads.extend(
                                                    crate::render::frameui::editbox_main_text_quads_xy(
                                                        &txt_ov,
                                                        ui_scale,
                                                        super::super::MENU_Y_SCALE,
                                                        &provider.face_view_for_font_path(
                                                            &chat.chat_font_path,
                                                        ),
                                                    ),
                                                );
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                                // E-0325 增补四契约 C-HIST2-1..7（CHAT-HIST2-W）：屏 11
                                // `ChatTextArea` 聊天历史由 `CTextArea` 模型出行（`lan::chat_area`）
                                // ——行数＝floor(内高÷步长)（增补四定谳 8 行）、行框宽＝断行输入宽
                                // ＝((c3−c1)−sbw)−2×内缩−0.0165（sbw＝绑定滚动条施加宽因子）、
                                // 影像素位移按视口轴、帧更新序 +0x224→行构建→+0x228→行解析→
                                // +0x220→滚到底/填行；字体未解＝显式不出字。
                                let deferred_textarea_quads: Vec<crate::render::DrawQuad> =
                                    match cur {
                                        11 => lan_chatroom
                                            .as_mut()
                                            .and_then(|chat| {
                                                let ta = super::super::lan::find_rect_by_name(
                                                    &rt.mgr.arena,
                                                    &rects,
                                                    "ChatTextArea",
                                                )?;
                                                let face_path = chat.chat_font_path.clone();
                                                super::super::lan::chat_area::emit_chat_area_rows(
                                                    &mut chat.chat_area,
                                                    ta,
                                                    ui_scale,
                                                    [host.c[3] - host.c[1], host.c[2] - host.c[0]],
                                                    super::super::MENU_Y_SCALE,
                                                    &provider.face_view_for_font_path(&face_path),
                                                )
                                                .ok()
                                            })
                                            .unwrap_or_default(),
                                        _ => Vec::new(),
                                    };
                                // E-0325 增补五事实⑬（MENU-CHAT-SCROLLBAR-W）：屏 11
                                // `ChatScrollBar` 子件——绑定继承模板的背景/增钮/减钮/滑块四件
                                // （名字/尺寸/纹理源全自生效 FDF 树）；背景几何＝`scroll_rect`
                                // 宿主矩形、滑块＝`thumb_offset`＋垂直 BOTTOM 锚；显隐随
                                // `+0x20c`（短历史隐藏＝零发射）。层序：`ChatTextArea` 子链
                                // 头插序＝后建滚动条先画（先于行框文字；滚动条位于文本区右侧
                                // 0.0165 带，与行框零重叠）。增/减钮按定位站 `FUN_6f0abbc0`
                                // 轴门分支布点发射（E-0325 增补六事实⑯，R167 消费落码——
                                // `button_anchor_rect_ui` 垂直 inc 顶带/dec 底带；命中矩形
                                // 与发射布点同源＝`chat_scrollbar_button_rects_px`，供
                                // runtime 输入接线消费〔MENU-INPUT-W W1，R169〕）。
                                let deferred_scrollbar: crate::render::DrawList = match cur {
                                    11 => lan_chatroom
                                        .as_ref()
                                        .and_then(|chat| {
                                            let ta = super::super::lan::find_rect_by_name(
                                                &rt.mgr.arena,
                                                &rects,
                                                "ChatTextArea",
                                            )?;
                                            Some(super::super::lan::chat_area::emit_chat_scrollbar_parts(
                                                &chat.chat_area,
                                                &slot.tree,
                                                ta,
                                                ui_scale,
                                            ))
                                        })
                                        .map(|e| e.list)
                                        .unwrap_or_default(),
                                    _ => crate::render::DrawList::default(),
                                };
                                slot.list.quads.extend(deferred_editbox_quads);
                                if !deferred_scrollbar.textures.is_empty() {
                                    // 背板/滑块 BLP 走统一链读＋mip0 解码（失败=1×1 透明
                                    // ＋`TEXTURE-LOADING-MISS`，`load_cache_misses` 同源）。
                                    load_cache_misses(
                                        &mut slot.payload_cache,
                                        &deferred_scrollbar.textures,
                                        chain,
                                        gamedir,
                                    );
                                    // 表内去重（走查侧 `texture_index` 同式）：同路径已在表
                                    // 则复用其下标，避免同一 BLP 双槽。
                                    let mut remap: Vec<u32> =
                                        Vec::with_capacity(deferred_scrollbar.textures.len());
                                    for (i, path) in deferred_scrollbar.textures.iter().enumerate()
                                    {
                                        match slot.list.textures.iter().position(|p| p == path) {
                                            Some(hit) => remap.push(hit as u32),
                                            None => {
                                                slot.list.textures.push(path.clone());
                                                slot.list.texture_flags.push(
                                                    deferred_scrollbar
                                                        .texture_flags
                                                        .get(i)
                                                        .copied()
                                                        .unwrap_or(UI_TEXTURE_FLAGS_BASE),
                                                );
                                                remap.push((slot.list.textures.len() - 1) as u32);
                                            }
                                        }
                                    }
                                    slot.list.quads.extend(
                                        deferred_scrollbar.quads.into_iter().map(|mut q| {
                                            q.texture = remap[q.texture as usize];
                                            q
                                        }),
                                    );
                                }
                                slot.list.quads.extend(deferred_textarea_quads);
                                for (k, payload) in provider.page_payloads().into_iter().enumerate()
                                {
                                    let key = format!("atlas://lan/page{k}");
                                    slot.payload_cache.insert(key.clone(), payload);
                                    slot.list.textures.push(key);
                                    slot.list.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
                                }
                            }
                        }
                        // E-0331 C1：屏 8/9/11 槽 55 三件子屏合成——以宿主容器帧矩形为子屏根
                        // 矩形走查子屏树（独立帧池，`lan::subscreen` 档头），并入同一帧合成物；
                        // 容器不可解（宿主面板隐藏）的子屏自然跳过。
                        // 合成序（painter 序）：屏 8/9 的列表框子屏（背板＋滚动条）是列表行的底板，
                        // 先于宿主表并入——宿主列表行由控件叠层发射在 `slot.list` 内，原版行帧为
                        // 列表框运行期子帧（画在背板之上；与屏 5 原生 `MapListBox`「静态帧→行
                        // 叠层」同序）；地图信息／高级选项／队伍子屏仍在其后。
                        // （产物离屏读数暴露：整表之后并入时半透明背板压暗行文字与选中高亮。）
                        let lan_list_screen = matches!(cur, 5 | 6 | 8 | 9 | 10 | 13 | 14);
                        if !lan_list_screen {
                            frame.append(&slot.list, &slot.payload_cache);
                        }
                        {
                            use super::super::lan::subscreen::{
                                SubScreenInstance, ADV_OPTIONS_PANE, MAP_INFO_PANE,
                            };
                            use super::super::lan::LanSubScreens;
                            // 子屏叠层的文本真测回调（各屏 LanSubScreens 持共享句柄——第 106 轮 ②）。
                            let subs_meas = super::super::lan::lan_subscreen_measurer(
                                cur,
                                lan_join.as_ref(),
                                lan_create_extras.as_ref(),
                                lan_chatroom.as_ref(),
                            )
                            .or_else(|| {
                                // R394 五屏：列表子屏度量器随 `SkirmishMapListState` 持有。
                                match cur {
                                    5 => map_list.as_ref(),
                                    6 => custom_campaign_list.as_ref(),
                                    10 => lm_load_list.as_ref(),
                                    13 => view_replay_list.as_ref(),
                                    14 => load_saved_list.as_ref(),
                                    _ => None,
                                }
                                .and_then(|ml| ml.subscreens.text_measurer)
                            })
                            .map(|h| h.0);
                            // 屏 9：`AdvancedOptionsPane` 子屏叠层带 5 个复选框勾选态（句柄取子屏独立帧池）。
                            let adv_checked = match cur {
                                9 => lan_create_extras
                                    .as_ref()
                                    .zip(lm_create_list.as_ref())
                                    .map(|(ex, ml)| ex.adv_checked_frames(&ml.adv_options)),
                                _ => None,
                            };
                            // E-0331 C2：地图信息子屏同步——显示快照→值帧文本/图标/顶行定位/占位小地图＋
                            // `Layout` 写序列落盘（屏 8＝选中房间联动〔C4：`SetMapPath` 后防抖装载〕；
                            // 屏 9＝选中地图；屏 11＝创房/入房快照）。
                            let map_display: Option<crate::glue::mapinfo::MapInfoDisplay> =
                                match cur {
                                    8 => {
                                        lan_join.as_ref().and_then(|lj| lj.map_info.display.clone())
                                    }
                                    9 => lm_create_list
                                        .as_ref()
                                        .and_then(|ml| ml.map_info.display.clone()),
                                    11 => lan_chatroom.as_ref().and_then(|c| c.map_display.clone()),
                                    _ => None,
                                };
                            let resolve_key = |k: &str| {
                                lan_error_strings
                                    .get(k)
                                    .cloned()
                                    .unwrap_or_else(|| k.to_string())
                            };
                            // 屏 8/9 列表框子屏滚动条 slot 72 布局写站（E-0169 增补
                            // S9ROWS-EV Q1/Q2：`SetHeight(h−+0x208−+0x200)`＋
                            // `SetPoint(2 TOPRIGHT→容器 TOPRIGHT, −+0x20c, −+0x200)`；屏 9＝
                            // 2026-12-07 S9ROWS-W，屏 8 `ListScrollBar` 改锚＝2026-12-15
                            // R379 沿留①）——容器矩形＝宿主列表容器帧布局矩形（子屏根
                            // 矩形同源；屏 9＝`MapListContainer`、屏 8＝`GameListContainer`，
                            // E-0331 事实①②）。FDF 模板锚 (0,0)（MapListBox.fdf/
                            // ListBoxWar3.fdf）≠slot-72 值 ⇒ 运行期改锚。
                            // 行计数源（slot-71 门输入＝`[列表+0x1f0]` 条目总数，R398 沿留②；
                            // 屏 8＝房间表条数；预取于可变借用前）。
                            let list_row_count: Option<usize> = match cur {
                                5 => map_list.as_ref().map(|s| s.browser.row_count()),
                                6 => custom_campaign_list.as_ref().map(|s| s.browser.row_count()),
                                8 => lan_join.as_ref().map(|s| s.games.len()),
                                9 => lm_create_list.as_ref().map(|s| s.browser.row_count()),
                                10 => lm_load_list.as_ref().map(|s| s.browser.row_count()),
                                13 => view_replay_list.as_ref().map(|s| s.browser.row_count()),
                                14 => load_saved_list.as_ref().map(|s| s.browser.row_count()),
                                _ => None,
                            };
                            let list_scrollbar_target = match cur {
                                9 => lan_create_extras
                                    .as_mut()
                                    .and_then(|s| {
                                        s.subscreens
                                            .get_mut(super::super::lan::subscreen::MAP_LIST_BOX)
                                    })
                                    .map(|i| {
                                        (i, super::super::lan::subscreen::MAP_LIST_SCROLL_BAR)
                                    }),
                                8 => lan_join
                                    .as_mut()
                                    .and_then(|s| {
                                        s.subscreens
                                            .get_mut(super::super::lan::subscreen::LIST_BOX_WAR3)
                                    })
                                    .map(|i| (i, super::super::lan::subscreen::LIST_SCROLL_BAR)),
                                // R396 五屏：`MapListBox` 子屏单件（屏 5 锚 `MapListContainer`，
                                // 屏 6/10/13/14 锚 `FileListFrame`——`container_px_xy` 经规格表
                                // 解析），滚动条＝`MapListScrollBar`（slot-72 写站同式）。
                                5 => map_list
                                    .as_mut()
                                    .and_then(|s| {
                                        s.subscreens
                                            .get_mut(super::super::lan::subscreen::MAP_LIST_BOX)
                                    })
                                    .map(|i| {
                                        (i, super::super::lan::subscreen::MAP_LIST_SCROLL_BAR)
                                    }),
                                6 => custom_campaign_list
                                    .as_mut()
                                    .and_then(|s| {
                                        s.subscreens
                                            .get_mut(super::super::lan::subscreen::MAP_LIST_BOX)
                                    })
                                    .map(|i| {
                                        (i, super::super::lan::subscreen::MAP_LIST_SCROLL_BAR)
                                    }),
                                10 => lm_load_list
                                    .as_mut()
                                    .and_then(|s| {
                                        s.subscreens
                                            .get_mut(super::super::lan::subscreen::MAP_LIST_BOX)
                                    })
                                    .map(|i| {
                                        (i, super::super::lan::subscreen::MAP_LIST_SCROLL_BAR)
                                    }),
                                13 => view_replay_list
                                    .as_mut()
                                    .and_then(|s| {
                                        s.subscreens
                                            .get_mut(super::super::lan::subscreen::MAP_LIST_BOX)
                                    })
                                    .map(|i| {
                                        (i, super::super::lan::subscreen::MAP_LIST_SCROLL_BAR)
                                    }),
                                14 => load_saved_list
                                    .as_mut()
                                    .and_then(|s| {
                                        s.subscreens
                                            .get_mut(super::super::lan::subscreen::MAP_LIST_BOX)
                                    })
                                    .map(|i| {
                                        (i, super::super::lan::subscreen::MAP_LIST_SCROLL_BAR)
                                    }),
                                _ => None,
                            };
                            if let Some((inst, scrollbar_frame)) = list_scrollbar_target {
                                if let Some(c) = inst.container_px_xy(
                                    &rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    *host,
                                    ui_scale,
                                ) {
                                    let h_ui = (c[3] - c[1]) / ui_scale.y;
                                    let (h, x_off, y_off) = crate::glue::maplist::listbox_layout::scrollbar_placement_ui(h_ui);
                                    inst.set_height(scrollbar_frame, h as f64);
                                    inst.set_point(
                                        scrollbar_frame,
                                        crate::glue::mapinfo::layout_e0331::ANCHOR_TOPRIGHT,
                                        crate::glue::mapinfo::layout_e0331::ANCHOR_TOPRIGHT,
                                        if matches!(cur, 5 | 6 | 9 | 10 | 13 | 14) {
                                            super::super::lan::subscreen::MAP_LIST_BOX
                                        } else {
                                            super::super::lan::subscreen::LIST_BOX_WAR3
                                        },
                                        x_off as f64,
                                        y_off as f64,
                                    );
                                    // slot-71 可见性门（R398 沿留② 定谳接线；e0169/e0320
                                    // 增补二）：门输入＝`[列表+0x1f0]` 条目总数 vs 可见容量
                                    // （`[+0x224]` 同源读法）——count ≤ visible → HIDE
                                    // （vt+0xd0 站 0x6f28e7bf）／count > visible → SHOW
                                    // （vt+0xd4 站 0x6f28e77a）。R396「恒显」确定性差异
                                    // 登记解除（原版内容适配隐藏承载）。
                                    let cap =
                                        crate::glue::maplist::listbox_layout::visible_cap_ui(h_ui);
                                    let count = list_row_count.unwrap_or(0);
                                    if count > cap {
                                        inst.show(scrollbar_frame);
                                    } else {
                                        inst.hide(scrollbar_frame);
                                    }
                                }
                            }
                            // `MinimapImage` 装载体（E-0321③/E-0329④；2026-12-08 R126＋屏 11 复用）：
                            // 屏 9 取地图列表四路结果，屏 11 取大厅归档真图/占位源，屏 8 传 `None` 沿用占位面。
                            let map_minimap_owned = match cur {
                                9 => lm_create_list
                                    .as_ref()
                                    .map(|ml| ml.minimap_source().clone()),
                                11 => lan_chatroom.as_ref().map(|c| c.minimap_source.clone()),
                                _ => None,
                            };
                            let map_minimap = map_minimap_owned.as_ref();
                            let map_info_pane = {
                                let subs: Option<&mut LanSubScreens> = match cur {
                                    8 => lan_join.as_mut().map(|s| &mut s.subscreens),
                                    9 => lan_create_extras.as_mut().map(|s| &mut s.subscreens),
                                    11 => lan_chatroom.as_mut().map(|s| &mut s.subscreens),
                                    _ => None,
                                };
                                match subs {
                                    Some(subs) => super::super::lan::mapinfo_pane::sync_for_screen(
                                        subs,
                                        &rt.mgr.arena,
                                        &slot.tree,
                                        slot.root,
                                        *host,
                                        cur,
                                        map_display.as_ref(),
                                        &resolve_key,
                                        map_minimap,
                                    ),
                                    None => Default::default(),
                                }
                            };
                            // E-0331 C3′：屏 8/11 `AdvancedOptionsDisplay` 子屏 `SetFlags`——屏 11＝本局
                            // 旗标（创房携带；默认 `0x648` 隐藏整板）；屏 8＝选中房间 `stat+0x34`
                            // （E-0331 增补 Q10a：statString 速度/旗标分立，LAN-STATSTRING-Q10-W 已按
                            // Q10 勘正协议层并接线）。
                            let adv_flags: Option<u32> = match cur {
                                8 => lan_join.as_ref().map(|lj| lj.adv_display_flags),
                                11 => lan_chatroom.as_ref().map(|c| c.adv_flags),
                                _ => None,
                            };
                            {
                                let subs: Option<&mut LanSubScreens> = match cur {
                                    8 => lan_join.as_mut().map(|s| &mut s.subscreens),
                                    11 => lan_chatroom.as_mut().map(|s| &mut s.subscreens),
                                    _ => None,
                                };
                                if let Some(subs) = subs {
                                    super::super::lan::advopt_display::sync_for_screen(
                                        subs,
                                        adv_flags,
                                        &resolve_key,
                                    );
                                }
                            }
                            let overlay_for =
                                |inst: &SubScreenInstance| match (&adv_checked, inst.frame_def()) {
                                    (Some(checked), ADV_OPTIONS_PANE) => {
                                        let mut ov =
                                            crate::render::WidgetRenderOverlay::adaptive(subs_meas);
                                        ov.checked_frames = checked.clone();
                                        ov
                                    }
                                    (_, MAP_INFO_PANE) => {
                                        super::super::lan::mapinfo_pane::overlay_with_icons(
                                            &map_info_pane,
                                            subs_meas,
                                        )
                                    }
                                    _ => crate::render::WidgetRenderOverlay::adaptive(subs_meas),
                                };
                            let mut subs: Option<&mut LanSubScreens> = match cur {
                                8 => lan_join.as_mut().map(|s| &mut s.subscreens),
                                9 => lan_create_extras.as_mut().map(|s| &mut s.subscreens),
                                11 => lan_chatroom.as_mut().map(|s| &mut s.subscreens),
                                // R394 五屏：列表子屏随列表状态体持有（底板批序同 8/9）。
                                5 => map_list.as_mut().map(|s| &mut s.subscreens),
                                6 => custom_campaign_list.as_mut().map(|s| &mut s.subscreens),
                                10 => lm_load_list.as_mut().map(|s| &mut s.subscreens),
                                13 => view_replay_list.as_mut().map(|s| &mut s.subscreens),
                                14 => load_saved_list.as_mut().map(|s| &mut s.subscreens),
                                _ => None,
                            };
                            let mut n = 0usize;
                            // 第一批：列表框子屏（背板＋滚动条）——宿主列表行的底板。
                            if let Some(subs) = subs.as_deref_mut() {
                                n += super::super::lan::subscreen::composite_screen(
                                    subs,
                                    &rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    *host,
                                    &mut slot.payload_cache,
                                    chain,
                                    gamedir,
                                    font.as_ref(),
                                    Some(skin_resolver),
                                    &mut frame,
                                    overlay_for,
                                    SubScreenInstance::is_list_box,
                                );
                            }
                            if lan_list_screen {
                                frame.append(&slot.list, &slot.payload_cache);
                            }
                            // 第二批：地图信息／高级选项／队伍子屏。
                            if let Some(subs) = subs {
                                n += super::super::lan::subscreen::composite_screen(
                                    subs,
                                    &rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    *host,
                                    &mut slot.payload_cache,
                                    chain,
                                    gamedir,
                                    font.as_ref(),
                                    Some(skin_resolver),
                                    &mut frame,
                                    overlay_for,
                                    |inst| !inst.is_list_box(),
                                );
                            }
                            // 屏 11 `TeamSetup` 真 `PlayerSlot.fdf` 控件、自定义势力金色标题与弹出菜单
                            // （E-0321 增补 TEAMSETUP-EV；绘制于 `TeamSetup` 子屏背板之上）。
                            if cur == 11 {
                                if let Some(chat) = lan_chatroom.as_ref() {
                                    if chat.teamsetup_ui.template.is_some() {
                                        let ts_ov =
                                            crate::render::WidgetRenderOverlay::adaptive(subs_meas);
                                        let ts_rects =
                                            crate::render::frameui::layout_px_rects_with_widgets_xy(
                                                &rt.mgr.arena,
                                                &slot.tree,
                                                slot.root,
                                                *host,
                                                ui_scale,
                                                &ts_ov,
                                            );
                                        if let Some(ts_px) = super::super::lan::find_rect_by_name(
                                            &rt.mgr.arena,
                                            &ts_rects,
                                            "TeamSetupContainer",
                                        ) {
                                            let is_host = !chat.multiplayer || chat.my_pid == 1;
                                            let rows =
                                                super::super::lan::teamsetup_ui::composite_teamsetup(
                                                    &chat.teamsetup_ui,
                                                    &chat.slots,
                                                    ts_px,
                                                    *host,
                                                    is_host,
                                                    chat.my_pid,
                                                    &chat.host_player,
                                                    &chat.player_names,
                                                    chat.adv_flags,
                                                    chat.map_lobby_meta.as_ref(),
                                                    &mut slot.payload_cache,
                                                    chain,
                                                    gamedir,
                                                    font.as_ref(),
                                                    Some(skin_resolver),
                                                    &mut frame,
                                                );
                                            if rows > 0 {
                                                println!(
                                                    "LAN-TEAMSETUP-PLAYERSLOTS rows={rows} popup={} (E-0321 增补 TEAMSETUP-EV)",
                                                    chat.teamsetup_ui.active_popup.is_some()
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                            if n > 0 {
                                println!(
                                    "LAN-SUBSCREEN-COMPOSITE screen={cur} items={n} (E-0331 C1：子屏根矩形=容器帧矩形)"
                                );
                            }
                        }
                        // E-0315 C5：OptionsConfirmDialog 打开时在暗幕之上叠加居中弹窗树。
                        if cur == 3 {
                            if let Some(ow) = options_widgets.as_ref() {
                                if ow.confirm.open {
                                    if let (Some(ctree), Some(croot)) =
                                        (ow.confirm_tree.as_ref(), ow.confirm_root)
                                    {
                                        let confirm_overlay =
                                            crate::render::WidgetRenderOverlay::adaptive(
                                                options_widgets
                                                    .as_ref()
                                                    .and_then(|ow| ow.text_measurer)
                                                    .map(|h| h.0),
                                            );
                                        let lookup = |key: &str| skin_resolver.resolve(key);
                                        let skin_cb: Option<&dyn Fn(&str) -> Option<String>> =
                                            Some(&lookup);
                                        #[cfg_attr(not(feature = "fontraster"), allow(unused_mut))]
                                        let mut cdlg = crate::render::walk_screen_with_widgets_xy(
                                            &rt.mgr.arena,
                                            ctree,
                                            croot,
                                            *host,
                                            ui_scale,
                                            |n| backdrop_background(n).map(str::to_owned),
                                            &[],
                                            skin_cb,
                                            Some(&confirm_overlay),
                                        );
                                        load_cache_misses(
                                            dialog_cache,
                                            &cdlg.textures,
                                            chain,
                                            gamedir,
                                        );
                                        // 弹窗树文字发射（2026-12-09 用户报障「选择了分辨率，
                                        // 出现的按钮上面没有文字」修复——此前本块只走图像 quads，
                                        // 标题/说明/超时标签/确认/取消五静态文字面零发射＝按钮底框
                                        // 可见而字不在）。站形＝屏文字站同源（dialog 站先例
                                        // `atlas://frizqt/dialog-page{k}`）：page_base＝走查纹理数、
                                        // 字形页后推进 cdlg.textures（缓存键独立前缀防与主弹窗页
                                        // 混挂），append 重映射按路径命缓存。倒计时 VALUE 帧
                                        // （OptionsTimeoutValue 无静态 Text）原版 SetText 站未取证
                                        // ＝不实现（沿留登记），标签面静态文字在场。
                                        #[cfg(feature = "fontraster")]
                                        if let Some(f) = font.as_ref() {
                                            let page_base = cdlg.textures.len() as u32;
                                            let mut cprovider =
                                                crate::render::AtlasGlyphProvider::new(
                                                    f.cache, f.atlas, page_base,
                                                )
                                                .with_font_file(f.file);
                                            if let Some(cjk) = f.cjk_cache {
                                                cprovider = cprovider.with_cjk_cache(cjk);
                                            }
                                            let cemit =
                                                crate::render::emit_screen_text_quads_with_state_xy(
                                                    &rt.mgr.arena,
                                                    ctree,
                                                    croot,
                                                    *host,
                                                    ui_scale,
                                                    super::super::MENU_Y_SCALE,
                                                    &cprovider,
                                                    None,
                                                    None,
                                                    &[],
                                                    None,
                                                );
                                            cdlg.quads.extend(cemit.quads);
                                            for (k, payload) in
                                                cprovider.page_payloads().into_iter().enumerate()
                                            {
                                                let key = format!(
                                                    "atlas://frizqt/confirm-dialog-page{k}"
                                                );
                                                dialog_cache.insert(key.clone(), payload);
                                                cdlg.textures.push(key);
                                                cdlg.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
                                            }
                                        }
                                        frame.append(&cdlg, dialog_cache);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if dialog_visible {
                if let (Some(tree), Some(root)) = (dialog_tree.as_ref(), *dialog_root) {
                    #[cfg(feature = "fontraster")]
                    let dlg_ov = crate::render::WidgetRenderOverlay::adaptive(
                        _text_measurer.as_ref().map(|m| m.handle().0),
                    );
                    #[cfg(not(feature = "fontraster"))]
                    let dlg_ov = crate::render::WidgetRenderOverlay::adaptive(None);
                    let lookup = |key: &str| skin_resolver.resolve(key);
                    let skin_cb: Option<&dyn Fn(&str) -> Option<String>> = Some(&lookup);
                    #[allow(unused_mut)]
                    let mut dlg = crate::render::walk_screen_with_widgets_xy(
                        &rt.mgr.arena,
                        tree,
                        root,
                        *host,
                        ui_scale,
                        |n| backdrop_background(n).map(str::to_owned),
                        &[],
                        skin_cb,
                        Some(&dlg_ov),
                    );
                    load_cache_misses(dialog_cache, &dlg.textures, chain, gamedir);
                    #[cfg(feature = "fontraster")]
                    if let Some(f) = font.as_ref() {
                        let page_base = dlg.textures.len() as u32;
                        let mut provider =
                            crate::render::AtlasGlyphProvider::new(f.cache, f.atlas, page_base)
                                .with_font_file(f.file);
                        if let Some(cjk) = f.cjk_cache {
                            provider = provider.with_cjk_cache(cjk);
                        }
                        let emit = crate::render::emit_screen_text_quads_with_state_xy(
                            &rt.mgr.arena,
                            tree,
                            root,
                            *host,
                            ui_scale,
                            super::super::MENU_Y_SCALE,
                            &provider,
                            None,
                            None,
                            &[],
                            None,
                        );
                        dlg.quads.extend(emit.quads);
                        if let Some(msg) = rt
                            .mgr
                            .war3_dialog
                            .as_ref()
                            .map(|d| d.text())
                            .filter(|t| !t.is_empty())
                        {
                            let drects = crate::render::frameui::layout_px_rects_with_widgets_xy(
                                &rt.mgr.arena,
                                tree,
                                root,
                                *host,
                                ui_scale,
                                &dlg_ov,
                            );
                            let text_rect = super::super::lan::find_rect_by_name(
                                &rt.mgr.arena,
                                &drects,
                                "DialogText",
                            )
                            .or_else(|| {
                                super::super::lan::find_rect_by_name(
                                    &rt.mgr.arena,
                                    &drects,
                                    "DialogWar3",
                                )
                                .map(|r| {
                                    let pad_x = (r[2] - r[0]) * 0.12;
                                    let top = r[1] + (r[3] - r[1]) * 0.20;
                                    let bot = r[1] + (r[3] - r[1]) * 0.65;
                                    [r[0] + pad_x, top, r[2] - pad_x, bot]
                                })
                            });
                            if let Some(tr) = text_rect {
                                let px_h = crate::font::metrics::pixel_height_e0236(
                                    0.013 * ui_scale.y,
                                    super::super::MENU_Y_SCALE,
                                )
                                .max(11) as f32;
                                let avail_w = (tr[2] - tr[0]).max(1.0);
                                let q = crate::render::frameui::text_markup_quads_e0224_anchored(
                                    msg,
                                    px_h as u16,
                                    0,
                                    crate::font::MarkupAlign::Center,
                                    crate::render::frameui::MarkupVAlign::Middle,
                                    avail_w,
                                    [1.0; 4],
                                    tr,
                                    px_h,
                                    super::super::MENU_Y_SCALE,
                                    0.0,
                                    &provider,
                                );
                                dlg.quads.extend(q);
                            }
                        }
                        for (k, payload) in provider.page_payloads().into_iter().enumerate() {
                            let key = format!("atlas://frizqt/dialog-page{k}");
                            dialog_cache.insert(key.clone(), payload);
                            dlg.textures.push(key);
                            dlg.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
                        }
                    }
                    frame.append(&dlg, dialog_cache);
                }
            }
        }
        self.frame = Some(frame);
        self.visual_epoch += 1;
        self.frame_caret_visible = self.caret_visible_now();
        // 工程诊断面（缺省关）：逐 quad 明细行——dst 矩形/纹理下标/调制色
        // （消费侧对拍用，w49 台账「消费侧对拍」主刀的输入面）。
        if std::env::var_os("WAR3_DUMP_QUADS").is_some() {
            if let Some(f) = self.frame.as_ref() {
                for (i, q) in f.list.quads.iter().enumerate() {
                    println!(
                        "QUAD {i} dst=[{:.0},{:.0},{:.0},{:.0}] uv=[{:.3},{:.3},{:.3},{:.3}] tex={} color=[{:.2},{:.2},{:.2},{:.2}] fa={:.2} z={:?}",
                        q.dst[0],
                        q.dst[1],
                        q.dst[2],
                        q.dst[3],
                        q.uv[0],
                        q.uv[1],
                        q.uv[2],
                        q.uv[3],
                        q.texture,
                        q.color[0],
                        q.color[1],
                        q.color[2],
                        q.color[3],
                        q.frame_alpha,
                        q.z
                    );
                }
                for (i, t) in f.list.textures.iter().enumerate() {
                    println!(
                        "QUAD-TEX {i} {t} mode={}",
                        f.list.texture_modes.get(i).copied().unwrap_or(0)
                    );
                }
            }
        }
        println!(
            "REFRESH-FRAME epoch={} quads={} textures={}",
            self.visual_epoch,
            self.frame.as_ref().map(|f| f.list.quads.len()).unwrap_or(0),
            self.frame
                .as_ref()
                .map(|f| f.list.textures.len())
                .unwrap_or(0)
        );
    }
}
