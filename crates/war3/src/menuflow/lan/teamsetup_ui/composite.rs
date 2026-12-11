//! TeamSetup/PlayerSlot·合成期全部真实 PlayerSlot 行与自定义势力金色标题
//! （`menuflow::lan::teamsetup_ui::composite`，2026-12-11 自 `teamsetup_ui.rs` 外移）。

use super::*;

/// 刷新期合成屏 11 `TeamSetup` 全部真实 `PlayerSlot` 行、自定义势力金色标题及置顶弹出菜单。
#[allow(clippy::too_many_arguments)]
pub(in crate::menuflow) fn composite_teamsetup(
    ui: &TeamSetupUiState,
    slots: &[SlotRecord9B],
    ts_px: [f32; 4],
    host: LayoutRect,
    is_host: bool,
    my_pid: u8,
    host_player: &str,
    player_names: &BTreeMap<u8, String>,
    adv_flags: u32,
    meta: Option<&MapLobbyMeta>,
    cache: &mut HashMap<String, TexturePayload>,
    chain: &mut ArchiveChain,
    gamedir: &Path,
    font: Option<&FontFace>,
    skin_resolver: Option<&dyn crate::audio::NameResolver>,
    frame: &mut FrameVisual,
) -> usize {
    let Some(template) = ui.template.as_ref() else {
        return 0;
    };
    let lookup = |key: &str| skin_resolver.and_then(|r| r.resolve(key));
    let skin_cb: Option<&dyn Fn(&str) -> Option<String>> = skin_resolver.map(|_| &lookup as _);
    let ui_scale = UiScale::from_host(&host);
    let layout = compute_teamsetup_layout_xy(ts_px, ui_scale, slots, meta, &ui.strings);

    // 1. 逐行渲染 PlayerSlot 真实 FDF 控件树（独立帧池，10 子帧、禁用态、队色 BLP、标题文本）
    let mut rendered_rows = 0usize;
    for row in &layout.rows {
        let Some(rec) = slots.get(row.slot_idx) else {
            continue;
        };
        let prep = prepare_slot_row(
            template,
            row.slot_idx,
            rec,
            slots.len(),
            is_host,
            my_pid,
            host_player,
            player_names,
            adv_flags,
            meta,
            &ui.strings,
        );
        let rr = SubScreenInstance::root_rect(row.rect_px, host);
        let mut widgets = WidgetRenderOverlay::adaptive(None);
        widgets.runtime_text = prep.runtime_text.clone();
        #[allow(unused_mut)]
        let mut list = crate::render::walk_screen_with_widgets_xy(
            &prep.arena,
            &prep.tree,
            prep.root,
            rr,
            ui_scale,
            |n| backdrop_background(n).map(str::to_owned),
            &prep.disabled,
            skin_cb,
            Some(&widgets),
        );
        shift_draw_list(&mut list, [row.rect_px[0], row.rect_px[1]]);
        load_cache_misses(cache, &list.textures, chain, gamedir);
        #[cfg(feature = "fontraster")]
        if let Some(f) = font {
            let page_base = list.textures.len() as u32;
            let mut provider = crate::render::AtlasGlyphProvider::new(f.cache, f.atlas, page_base)
                .with_font_file(f.file);
            if let Some(cjk) = f.cjk_cache {
                provider = provider.with_cjk_cache(cjk);
            }
            let mut emit = crate::render::emit_screen_text_quads_with_state_xy(
                &prep.arena,
                &prep.tree,
                prep.root,
                rr,
                ui_scale,
                MENU_Y_SCALE,
                &provider,
                None,
                None,
                &prep.disabled,
                Some(&prep.runtime_text),
            );
            for q in emit.quads.iter_mut() {
                q.dst[0] += row.rect_px[0];
                q.dst[1] += row.rect_px[1];
                q.dst[2] += row.rect_px[0];
                q.dst[3] += row.rect_px[1];
            }
            list.quads.extend(emit.quads);
            for (k, payload) in provider.page_payloads().into_iter().enumerate() {
                let key = format!("atlas://playerslot/r{}/page{k}", row.slot_idx);
                cache.insert(key.clone(), payload);
                list.textures.push(key);
                list.texture_flags
                    .push(crate::render::UI_TEXTURE_FLAGS_BASE);
            }
        }
        #[cfg(not(feature = "fontraster"))]
        let _ = font;
        frame.append(&list, cache);
        rendered_rows += 1;
    }

    // 2. 自定义势力金色标题（FUN_6f2998f0：0xfffed312 + 阴影 (+0.001, -0.001) 黑）
    #[cfg(feature = "fontraster")]
    if !layout.headers.is_empty() {
        if let Some(f) = font {
            let mut list = DrawList::default();
            let mut provider =
                crate::render::AtlasGlyphProvider::new(f.cache, f.atlas, 0).with_font_file(f.file);
            if let Some(cjk) = f.cjk_cache {
                provider = provider.with_cjk_cache(cjk);
            }
            let face_view = provider.editbox_face_view();
            let hdr_px_h = crate::font::metrics::pixel_height_e0236(
                CHATROOM_HEADER_FONT_HEIGHT_UI * ui_scale.y,
                MENU_Y_SCALE,
            )
            .max(10) as f32;
            let gold = argb_to_rgba_f32(TEAMSETUP_HEADER_COLOR_ARGB);
            let sh_dx = (0.001 * ui_scale.x).max(1.0);
            let sh_dy = (0.001 * ui_scale.y).max(1.0);
            for hdr in &layout.headers {
                let w = (hdr.rect_px[2] - hdr.rect_px[0]).max(1.0);
                let sh_rect = [
                    hdr.rect_px[0] + sh_dx,
                    hdr.rect_px[1] + sh_dy,
                    hdr.rect_px[2] + sh_dx,
                    hdr.rect_px[3] + sh_dy,
                ];
                list.quads
                    .extend(crate::render::frameui::text_markup_quads_e0224_anchored(
                        &hdr.text,
                        hdr_px_h as u16,
                        0,
                        crate::font::MarkupAlign::Left,
                        MarkupVAlign::Middle,
                        w,
                        [0.0, 0.0, 0.0, 1.0],
                        sh_rect,
                        hdr_px_h,
                        MENU_Y_SCALE,
                        0.0,
                        &face_view,
                    ));
                list.quads
                    .extend(crate::render::frameui::text_markup_quads_e0224_anchored(
                        &hdr.text,
                        hdr_px_h as u16,
                        0,
                        crate::font::MarkupAlign::Left,
                        MarkupVAlign::Middle,
                        w,
                        gold,
                        hdr.rect_px,
                        hdr_px_h,
                        MENU_Y_SCALE,
                        0.0,
                        &face_view,
                    ));
            }
            for (k, payload) in provider.page_payloads().into_iter().enumerate() {
                let key = format!("atlas://teamsetup/hdr/page{k}");
                cache.insert(key.clone(), payload);
                list.textures.push(key);
                list.texture_flags
                    .push(crate::render::UI_TEXTURE_FLAGS_BASE);
            }
            frame.append(&list, cache);
        }
    }

    // 3. 置顶展开的下拉菜单（背板＋边框＋悬停高亮＋项文本或 12 队色色块）
    if let Some(popup) = ui.active_popup.as_ref() {
        let mut list = DrawList::default();
        // 背景平铺＋边框（与 Options 展开菜单同形）
        let bg_idx = push_tex(&mut list, POPUP_BG_TEX);
        let edge_idx = push_tex(&mut list, POPUP_EDGE_TEX);
        let solid_idx = push_tex(&mut list, crate::render::frameui::SOLID_WHITE_TEX_KEY);
        let m = popup.menu_px;
        list.quads.push(DrawQuad {
            dst: m,
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: bg_idx,
            color: [1.0, 1.0, 1.0, 0.96],
            frame_alpha: 1.0,
            z: None,
        });
        let cx_px = (0.012 * ui_scale.x).clamp(6.0, 24.0);
        let cy_px = (0.012 * ui_scale.y).clamp(6.0, 24.0);
        push_simple_border_xy(&mut list, m, cx_px, cy_px, edge_idx);

        if popup.kind == SlotPopupKind::Color {
            for (idx, (&c, &ir)) in popup
                .color_indices
                .iter()
                .zip(popup.item_pxs.iter())
                .enumerate()
            {
                let hovered = popup.hover_idx == Some(idx);
                if hovered {
                    list.quads.push(DrawQuad {
                        dst: ir,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        uv_corners: None,
                        texture: solid_idx,
                        color: [0.25, 0.45, 0.95, 0.55],
                        frame_alpha: 1.0,
                        z: None,
                    });
                }
                let swatch_tex = push_tex(&mut list, &team_color_texture_path(c));
                let inset = 2.0;
                list.quads.push(DrawQuad {
                    dst: [ir[0] + inset, ir[1] + inset, ir[2] - inset, ir[3] - inset],
                    uv: [0.0, 0.0, 1.0, 1.0],
                    uv_corners: None,
                    texture: swatch_tex,
                    color: [1.0; 4],
                    frame_alpha: 1.0,
                    z: None,
                });
            }
        } else {
            for (idx, &ir) in popup.item_pxs.iter().enumerate() {
                if popup.hover_idx == Some(idx) {
                    list.quads.push(DrawQuad {
                        dst: ir,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        uv_corners: None,
                        texture: solid_idx,
                        color: [0.15, 0.25, 0.70, 0.65],
                        frame_alpha: 1.0,
                        z: None,
                    });
                }
            }
        }
        load_cache_misses(cache, &list.textures, chain, gamedir);

        #[cfg(feature = "fontraster")]
        if popup.kind != SlotPopupKind::Color {
            if let Some(f) = font {
                let page_base = list.textures.len() as u32;
                let mut provider =
                    crate::render::AtlasGlyphProvider::new(f.cache, f.atlas, page_base)
                        .with_font_file(f.file);
                if let Some(cjk) = f.cjk_cache {
                    provider = provider.with_cjk_cache(cjk);
                }
                let face_view = provider.editbox_face_view();
                let item_px_h =
                    crate::font::metrics::pixel_height_e0236(0.011 * ui_scale.y, MENU_Y_SCALE)
                        .max(10) as f32;
                for (idx, (label, &ir)) in
                    popup.labels.iter().zip(popup.item_pxs.iter()).enumerate()
                {
                    let hovered = popup.hover_idx == Some(idx);
                    let col = if hovered {
                        [1.0, 1.0, 1.0, 1.0]
                    } else {
                        argb_to_rgba_f32(TEAMSETUP_HEADER_COLOR_ARGB)
                    };
                    let txt_r = [ir[0] + 4.0, ir[1], ir[2] - 4.0, ir[3]];
                    let w = (txt_r[2] - txt_r[0]).max(1.0);
                    list.quads
                        .extend(crate::render::frameui::text_markup_quads_e0224_anchored(
                            label,
                            item_px_h as u16,
                            0,
                            crate::font::MarkupAlign::Left,
                            MarkupVAlign::Middle,
                            w,
                            col,
                            txt_r,
                            item_px_h,
                            MENU_Y_SCALE,
                            0.0,
                            &face_view,
                        ));
                }
                for (k, payload) in provider.page_payloads().into_iter().enumerate() {
                    let key = format!("atlas://teamsetup/popup/page{k}");
                    cache.insert(key.clone(), payload);
                    list.textures.push(key);
                    list.texture_flags
                        .push(crate::render::UI_TEXTURE_FLAGS_BASE);
                }
            }
        }
        frame.append(&list, cache);
    }

    rendered_rows
}
