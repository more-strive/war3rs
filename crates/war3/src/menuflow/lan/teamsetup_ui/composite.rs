//! TeamSetup/PlayerSlot·合成期全部真实 PlayerSlot 行与自定义势力金色标题
//! （`menuflow::lan::teamsetup_ui::composite`，2026-12-11 自 `teamsetup_ui.rs` 外移）。

use super::*;

#[cfg(feature = "fontraster")]
use crate::glue::teamsetup::{
    TEAMSETUP_HEADER_FONT_FLAGS, TEAMSETUP_HEADER_FONT_HEIGHT_UI, TEAMSETUP_HEADER_SHADOW_ARGB,
    TEAMSETUP_HEADER_SHADOW_OFFSET_UI,
};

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

    // 2. 自定义势力标题（FUN_6f2998f0 标题帧样式段：主色 0xfffed312＋影色 0xff000000＋
    //    影偏 (+0.001,−0.001) 黑＋JustV=1＋旗标 0x200|0x8；悬停标题＝高亮色 0xffffffff
    //    ——slot66 态门 0x200 HIGHLIGHTONMOUSEOVER ∧ 域A 0x10 悬停，E-0287 增补 P 定谳②）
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
                TEAMSETUP_HEADER_FONT_HEIGHT_UI * ui_scale.y,
                MENU_Y_SCALE,
            )
            .max(10) as f32;
            // 标题帧样式段（E-0287 增补 L 事实㊿＋增补 P 定谳①–⑤）：影色 0xff000000＋
            // 影偏 (+0.001,−0.001)（UI y-up 负 y＝屏幕 px-down 正 y，max(1.0) 像素下限
            // ＝既有产品护栏）；旗标块 0x200|0x8 透传出字面（markup_walk 不消费该两位
            // ＝发射零变化，模型承载）；主色按悬停态挑（slot66：悬停→高亮白、离开→
            // 主色金；禁用支标题帧无驱动＝false，任务记录 U-2）。
            let shadow_rgba = argb_to_rgba_f32(TEAMSETUP_HEADER_SHADOW_ARGB);
            let sh_dx = (TEAMSETUP_HEADER_SHADOW_OFFSET_UI[0] * ui_scale.x).max(1.0);
            let sh_dy = (-TEAMSETUP_HEADER_SHADOW_OFFSET_UI[1] * ui_scale.y).max(1.0);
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
                        TEAMSETUP_HEADER_FONT_FLAGS,
                        crate::font::MarkupAlign::Left,
                        MarkupVAlign::Middle,
                        w,
                        shadow_rgba,
                        sh_rect,
                        hdr_px_h,
                        MENU_Y_SCALE,
                        0.0,
                        &face_view,
                    ));
                let hovered = ui.hovered_header == Some(hdr.team);
                let main_rgba = argb_to_rgba_f32(TEAMSETUP_HEADER_STYLE.text_color(hovered, false));
                list.quads
                    .extend(crate::render::frameui::text_markup_quads_e0224_anchored(
                        &hdr.text,
                        hdr_px_h as u16,
                        TEAMSETUP_HEADER_FONT_FLAGS,
                        crate::font::MarkupAlign::Left,
                        MarkupVAlign::Middle,
                        w,
                        main_rgba,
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

    // 3. 置顶展开的下拉菜单（两族分型，见 [`PopupFace`]）：背板 → 悬停高亮/队色块 → 项文字。
    if let Some(popup) = ui.active_popup.as_ref() {
        let mut list = DrawList::default();
        // 3a. 背板＝走查侧 `emit_open_popup_overlay_after_text_xy` 单源（`emit_backdrop`：
        //     背景平铺/内缩/九宫边片含 T·B 90° 旋 UV——全取面节点属性，E-0223②③④）。
        //     - 内嵌 `CMenu` 族：面＝菜单节点 `ControlBackdrop`（语料
        //       `StandardPopupMenuMenuBackdropTemplate` INHERITS `StandardBorderedButtonBackdropTemplate`），
        //       树＝`PlayerSlot` 模板（E-0315 事实④ 模板链，与 Options 屏展开菜单同单源）；
        //     - `CTeamColorMenu` 族：面＝`TeamColorMenuBackdrop`（`PlayerSlot.fdf`，INHERITS 同
        //       模板），树＝`TeamColorMenu` 模板。
        //     旧「整贴拉伸背景＋八片不旋边」手搓承载废止（2026-12-14 用户报障「下拉 options
        //     不对」对版）。高亮子件色恒 0（E-0334 事实④/C11）⇒ 走查侧不发悬停条。
        let backdrop_frame = match &popup.face {
            PopupFace::CMenu(f) => f.backdrop_frame.clone(),
            PopupFace::TeamColor(f) => f.backdrop_frame.clone(),
        };
        let backdrop_tree = match &popup.face {
            PopupFace::CMenu(_) => ui.template.as_ref(),
            PopupFace::TeamColor(_) => ui.teamcolor_menu.as_ref(),
        };
        // `fontraster` 下留一份叠层供步骤 3c 项文字出字（`popup_item_text_quads_xy` 的入参）。
        #[cfg(feature = "fontraster")]
        let mut overlay: Option<OpenPopupOverlay> = None;
        if let Some(tree) = backdrop_tree {
            let def_root = def_node_from_tree(tree, tree.root());
            let mut arena = FrameArena::new();
            let root = arena.build_from_defs(&def_root);
            let (item_font_height, highlight_argb) = match &popup.face {
                PopupFace::CMenu(f) => (f.item_font_height, f.highlight_argb),
                PopupFace::TeamColor(_) => (0.0, 0),
            };
            let ov = OpenPopupOverlay {
                popup_frame: root,
                menu_px: popup.menu_px,
                item_px: popup.item_pxs.clone(),
                hover_index: popup.hover_idx,
                backdrop_frame,
                highlight_child_color: 0,
                texts: popup.labels.clone(),
                item_font_height,
                highlight_argb,
            };
            #[cfg(feature = "fontraster")]
            {
                overlay = Some(ov.clone());
            }
            let mut widgets = WidgetRenderOverlay::default();
            widgets.open_popup = Some(ov);
            crate::render::emit_open_popup_overlay_after_text_xy(
                &arena,
                tree,
                root,
                host,
                ui_scale,
                |n| backdrop_background(n).map(str::to_owned),
                &[],
                skin_cb,
                &widgets,
                &mut list,
            );
        }

        // 3b. 条目图形（仅 `CTeamColorMenu` 族——条目绘制体 `CTeamColorData` 无在库证据＝
        //     工程承载沿留：队色 BLP 色块／悬停条；内嵌 `CMenu` 族项＝文字帧，无图形件）。
        if matches!(popup.face, PopupFace::TeamColor(_)) {
            if popup.kind == SlotPopupKind::Color {
                let solid_idx = push_tex(&mut list, SOLID_WHITE_TEX_KEY);
                for (idx, (&c, &ir)) in popup
                    .color_indices
                    .iter()
                    .zip(popup.item_pxs.iter())
                    .enumerate()
                {
                    if popup.hover_idx == Some(idx) {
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
            } else if let Some(idx) = popup.hover_idx {
                let solid_idx = push_tex(&mut list, SOLID_WHITE_TEX_KEY);
                if let Some(&ir) = popup.item_pxs.get(idx) {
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
                match (&popup.face, overlay.as_ref()) {
                    // 内嵌 `CMenu` 族：`CListBoxItem` 项帧即文字帧——`JustH LEFT`/`JustV
                    // MIDDLE`、rest 白、悬停项＝`+0x1f8` 高亮通道、旗标 0x208、字号＝`+0x208`
                    // （E-0334 事实④；出字单源 `popup_items`，与 Options 屏同一发射站）。
                    (PopupFace::CMenu(_), Some(ov)) => {
                        list.quads
                            .extend(crate::render::frameui::popup_item_text_quads_xy(
                                ov,
                                ui_scale,
                                MENU_Y_SCALE,
                                &provider.face_view(true),
                            ));
                    }
                    // `CTeamColorMenu` 族条目文字＝工程承载沿留（金色标题色；证据体未取）。
                    _ => {
                        let face_view = provider.editbox_face_view();
                        let item_px_h = crate::font::metrics::pixel_height_e0236(
                            0.011 * ui_scale.y,
                            MENU_Y_SCALE,
                        )
                        .max(10) as f32;
                        let gold = argb_to_rgba_f32(TEAMSETUP_HEADER_COLOR_ARGB);
                        for (label, &ir) in popup.labels.iter().zip(popup.item_pxs.iter()) {
                            let txt_r = [ir[0] + 4.0, ir[1], ir[2] - 4.0, ir[3]];
                            let w = (txt_r[2] - txt_r[0]).max(1.0);
                            list.quads.extend(
                                crate::render::frameui::text_markup_quads_e0224_anchored(
                                    label,
                                    item_px_h as u16,
                                    0,
                                    crate::font::MarkupAlign::Left,
                                    MarkupVAlign::Middle,
                                    w,
                                    gold,
                                    txt_r,
                                    item_px_h,
                                    MENU_Y_SCALE,
                                    0.0,
                                    &face_view,
                                ),
                            );
                        }
                    }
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
