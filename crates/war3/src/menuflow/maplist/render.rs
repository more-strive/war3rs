//! SkirmishMapListState·渲染叠层（`impl SkirmishMapListState` 分文件承载，2026-11 随迁）。

use super::*;

impl SkirmishMapListState {
    /// E-0317/E-0320：构建单人文件列表屏渲染叠加层（列表容器可见行＋`MapInfoPaneContainer` 图标）。
    pub fn build_render_overlay(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: crate::fdf::cframe::FrameId,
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
        root: crate::fdf::cframe::FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
    ) -> WidgetRenderOverlay<'static> {
        let mut overlay = WidgetRenderOverlay::adaptive(self.text_measurer.map(|h| h.0));
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &overlay);
        let list_rect = rects.iter().find_map(|&(fid, r)| {
            (arena.body(fid).fdf_name.as_deref() == Some(self.container_frame)).then_some(r)
        });
        let info_rect = rects.iter().find_map(|&(fid, r)| {
            (arena.body(fid).fdf_name.as_deref() == Some(MAP_INFO_PANE_CONTAINER_FRAME))
                .then_some(r)
        });

        if let Some(lr) = list_rect {
            // 行几何＝`CListBoxWar3` 槽 72 钉面（E-0169 增补 S9ROWS-EV Q1/Q2 行锚公式
            // 与容量式；六屏列表宿主＝`CMapList`〔屏 5/6/9/10/13/14，E-0317③ 槽 72
            // 继承未覆写＋E-0320②③ 共享骨架〕。2026-12-07 S9ROWS-W 走屏 9 先例，
            // 2026-12-15 R379 沿留② 延伸屏 5/6/10/13/14）。
            // 屏 9 专属钉面（行子件几何/标题提取/文本距/角标色/影）＝`s9` 门维持
            // （E-0317 增补 S9ROWS-EV Q7 行子件站＝屏 9 消费先例；他屏行子件钉面沿留
            // ＝任务记录未决 3）。
            let s9 = self.screen_id == 9;
            let visible_cap = listbox_layout::visible_cap_ui((lr[3] - lr[1]) / ui_scale.y);
            let total = self.browser.row_count();
            // slot-71 可见性门后状态（E-0169 增补二：count>visible→SHOW 使
            // `[sb+0xb0]&3==0`／≤→HIDE）＝行窗段宽度支的滚动条状态输入（增补三）；
            // 产品启用位恒真 ⇒ 门后状态由 count>cap 单变量承载。
            let scrollbar_active = total > visible_cap;
            let sel_bg = argb_to_rgba_f32(COLOR_SEL_HIGHLIGHT_BG);
            // 影偏移换算（E-0234① 承载＋y 翻转；emit.rs 同式）。
            let to_screen_delta = |off: [f32; 2]| -> [f32; 2] {
                let d = shadow_offset_e0234_xy(off, ui_scale);
                [d[0], -d[1]]
            };
            let name_shadow = to_screen_delta(ROW_NAME_SHADOW_OFFSET_UI);
            let badge_shadow = to_screen_delta(ROW_BADGE_SHADOW_OFFSET_UI);
            for slot_i in 0..visible_cap {
                let row_idx = self.first_visible + slot_i;
                if row_idx >= total {
                    break;
                }
                let Some(entry) = self.browser.entry_at(row_idx) else {
                    break;
                };
                let rp =
                    listbox_layout::row_rect_px_xy_scrolled(lr, ui_scale, slot_i, scrollbar_active);
                // 高亮右界＝滚动条帧左缘（slot-71 行窗段，E-0169 增补三 消费
                // LISTLAYOUT-W）：active 支行帧已收窄到滚动条帧左缘 ⇒ 裁剪界退化为
                // 行右缘恒等（保留作带缘文档）；hidden 支行帧全宽（0x6f28e8ce-d6
                // 无滚动条支）⇒ 高亮 SetAllPoints 全宽无带可裁 ⇒ None。
                let highlight_clip_x1_px = if scrollbar_active {
                    Some(listbox_layout::highlight_clip_x1_px(lr[2], ui_scale))
                } else {
                    None
                };
                let (row_px, icon_px) = if s9 {
                    (rp, listbox_row_icon_rect_px_xy(rp, ui_scale))
                } else {
                    let icon_w = (ROW_HEIGHT_UI * ui_scale.x).max(1.0);
                    (rp, [rp[0], rp[1], (rp[0] + icon_w).min(rp[2]), rp[3]])
                };
                let selected = self.browser.selected_row == Some(row_idx);
                let text_col = argb_to_rgba_f32(row_effective_text_color(
                    entry,
                    selected,
                    self.focused,
                    true,
                ));
                // 屏 9 行标题＝显示名提取面（地图项）；他屏＝`title` 承载原样。
                let text = if s9 {
                    self.extracted_row_title(entry)
                } else {
                    entry.title.clone()
                };
                let (text_pad_px, badge_color, text_shadow_delta_px, badge_shadow_delta_px) = if s9
                {
                    (
                        Some(ROW_ITEM_TEXT_GAP_UI * ui_scale.x),
                        Some(argb_to_rgba_f32(COLOR_ROW_BADGE)),
                        Some(name_shadow),
                        Some(badge_shadow),
                    )
                } else {
                    (None, None, None, None)
                };
                overlay.map_list_rows.push(MapListRowOverlay {
                    row_px,
                    icon_px,
                    icon_tex: row_icon_for_type(entry.entry_type),
                    selected,
                    sel_bg_color: sel_bg,
                    highlight_clip_x1_px,
                    text,
                    text_color: text_col,
                    badge: row_badge_text(entry),
                    text_pad_px,
                    badge_color,
                    text_shadow_delta_px,
                    badge_shadow_delta_px,
                });
            }
        }

        if let (Some(ir), Some(disp)) = (info_rect, self.map_info.display.as_ref()) {
            let icon_w = (ROW_HEIGHT_UI * ui_scale.x).max(12.0);
            let icon_h = (ROW_HEIGHT_UI * ui_scale.y).max(12.0);
            let mut x_cursor = ir[0] + 4.0;
            let y0 = ir[1] + 4.0;
            // E-0331 C2′：屏 9 顶行三帧（`MaxPlayersIcon`/`MapNameValue`/`AuthIcon`）自本刀起由
            // `MapInfoPane` 子屏承载（`LoadMapInfo` 顶行居中定位＋FDF 静态链），本面的左上角
            // 启发式摆位不再叠画，防双画。
            let host_icons = self.screen_id != 9;
            if let (true, Some(tex)) = (host_icons, disp.auth_icon) {
                overlay.map_info_icons.push(MapInfoIconOverlay {
                    dst_px: [x_cursor, y0, x_cursor + icon_w, y0 + icon_h],
                    tex,
                });
                x_cursor += icon_w + 4.0;
            }
            if let (true, Some(tex)) = (host_icons, disp.max_players_icon) {
                overlay.map_info_icons.push(MapInfoIconOverlay {
                    dst_px: [x_cursor, y0, x_cursor + icon_w, y0 + icon_h],
                    tex,
                });
            }
            // E-0321 C4：`MinimapImage` 占位贴图叠层（`Minimap-Unknown.blp`；归档内 TGA/BLP 解码沿留）。
            // 屏 9 自 E-0331 C2 起由 `MapInfoPane` 子屏承载（`MinimapImage` 帧位＝`Layout`
            // 写序列），本面不再叠占位图，防双画。
            if let (true, Some(mm_tex)) =
                (self.screen_id != 9, disp.minimap_source.placeholder_tex())
            {
                let mm_rect = rects
                    .iter()
                    .find_map(|&(fid, r)| {
                        (arena.body(fid).fdf_name.as_deref() == Some("MinimapImage")).then_some(r)
                    })
                    .unwrap_or_else(|| {
                        let side = (ir[2] - ir[0]).min(ir[3] - ir[1]).min(128.0).max(32.0);
                        [
                            ir[2] - side - 4.0,
                            ir[1] + 4.0,
                            ir[2] - 4.0,
                            ir[1] + 4.0 + side,
                        ]
                    });
                overlay.map_info_icons.push(MapInfoIconOverlay {
                    dst_px: mm_rect,
                    tex: mm_tex,
                });
            }
        }

        if self.screen_id == 6 {
            if let Some(cinfo) = self.custom_campaign_info.as_ref() {
                let camp_info_rect = rects.iter().find_map(|&(fid, r)| {
                    matches!(
                        arena.body(fid).fdf_name.as_deref(),
                        Some("CampaignInfoPane")
                            | Some("CampaignInfoPaneContainer")
                            | Some("CampaignInfoPanel")
                            | Some("MapInfoPaneContainer")
                    )
                    .then_some(r)
                });
                let icon_w = (ROW_HEIGHT_UI * ui_scale.x).max(12.0);
                let icon_h = (ROW_HEIGHT_UI * ui_scale.y).max(12.0);
                let auth_rect = rects
                    .iter()
                    .find_map(|&(fid, r)| {
                        (arena.body(fid).fdf_name.as_deref() == Some("AuthIcon")).then_some(r)
                    })
                    .or_else(|| {
                        camp_info_rect.map(|ir| {
                            [
                                ir[0] + 4.0,
                                ir[1] + 4.0,
                                ir[0] + 4.0 + icon_w,
                                ir[1] + 4.0 + icon_h,
                            ]
                        })
                    });
                if let Some(auth_r) = auth_rect {
                    overlay.map_info_icons.push(MapInfoIconOverlay {
                        dst_px: auth_r,
                        tex: cinfo.auth_icon,
                    });
                }
                if let Some(mm_tex) = cinfo.minimap_source.placeholder_tex() {
                    let mm_rect = rects
                        .iter()
                        .find_map(|&(fid, r)| {
                            (arena.body(fid).fdf_name.as_deref() == Some("MinimapImage"))
                                .then_some(r)
                        })
                        .or_else(|| {
                            camp_info_rect.map(|ir| {
                                let side = (ir[2] - ir[0]).min(ir[3] - ir[1]).min(128.0).max(32.0);
                                [
                                    ir[2] - side - 4.0,
                                    ir[1] + 4.0,
                                    ir[2] - 4.0,
                                    ir[1] + 4.0 + side,
                                ]
                            })
                        });
                    if let Some(mm_r) = mm_rect {
                        overlay.map_info_icons.push(MapInfoIconOverlay {
                            dst_px: mm_r,
                            tex: mm_tex,
                        });
                    }
                }
            }
        }

        overlay
    }
}
