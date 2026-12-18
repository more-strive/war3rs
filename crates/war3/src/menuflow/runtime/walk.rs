//! menuflow 运行期·单屏重走与纹理装载自由函数（`walk_and_load*`/`walk_screen*_pub`/`load_cache_misses`/
//! `editbox_text_emit_args`；2026-12-11 自 `runtime.rs` 外移）。

use super::*;

/// 编辑框主文字帧 `CEditBox+0x254` 的出字实参（屏 8/11 局域网动态文字发射站）：
/// `(行高 px, 文本容器矩形)`——LEFT←容器 LEFT 单锚（纵向以容器中线居中）、字号由调用方按
/// 屏根分支 2（屏 8）或 `FUN_6f2bcd60` `ChatroomChatEditBox`（屏 11）求解传入
/// （MENU-EV9 §A/§B），文字旗标 `0x3008`（E-0334 事实①(b)(d)／C1）。
#[cfg(feature = "fontraster")]
pub(super) fn editbox_text_emit_args(
    eb: &crate::glue::widgets::EditBoxState,
    frame_px: [f32; 4],
    ui_scale: crate::fdf::layout::UiScale,
    font_height_ui: f32,
) -> (f32, [f32; 4]) {
    let px_h = crate::font::metrics::pixel_height_e0236(
        font_height_ui * ui_scale.y,
        super::super::MENU_Y_SCALE,
    ) as f32;
    (px_h, eb.container_rect_px_xy(frame_px, ui_scale))
}

/// 单屏重走+纹理装载（`walk_screen`→缓存补缺→TEXT 出字〔fontraster 门内〕
/// →`slot.list` 落定）。`verbose`=装配期行（TEXTURE/TEXT-EMIT）；刷新期
/// 静默。返回本轮**降级**纹理数（载荷对位账）。
#[allow(clippy::too_many_arguments)]
pub(in crate::menuflow) fn walk_and_load(
    slot: &mut ScreenVisual,
    chain: &mut ArchiveChain,
    gamedir: &Path,
    arena: &FrameArena,
    host: LayoutRect,
    screen: u8,
    verbose: bool,
    font: Option<&super::super::FontFace>,
    logo: Option<&LogoSprite>,
    hover: Option<crate::fdf::cframe::FrameId>,
    pressed: Option<crate::fdf::cframe::FrameId>,
    bn_buttons_disabled: bool,
    skin_resolver: Option<&dyn crate::audio::NameResolver>,
) -> usize {
    walk_and_load_with_widgets(
        slot,
        chain,
        gamedir,
        arena,
        host,
        screen,
        verbose,
        font,
        logo,
        hover,
        pressed,
        bn_buttons_disabled,
        screen == 3,
        skin_resolver,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
pub(in crate::menuflow) fn walk_and_load_with_widgets(
    slot: &mut ScreenVisual,
    chain: &mut ArchiveChain,
    gamedir: &Path,
    arena: &FrameArena,
    host: LayoutRect,
    screen: u8,
    verbose: bool,
    font: Option<&super::super::FontFace>,
    logo: Option<&LogoSprite>,
    hover: Option<crate::fdf::cframe::FrameId>,
    pressed: Option<crate::fdf::cframe::FrameId>,
    bn_buttons_disabled: bool,
    options_ok_disabled: bool,
    skin_resolver: Option<&dyn crate::audio::NameResolver>,
    widgets: Option<&crate::render::WidgetRenderOverlay<'_>>,
) -> usize {
    let tree = &slot.tree;
    let root = slot.root;
    let ui_scale = ui_scale_xy_of(&host);
    // 悬停/按压控件帧集（E-0255 取证增补二 事实⑤ 消费——槽五 HIGHLIGHT 面
    // 门=enabled∧hover、四态选板 pushed 位；单帧集=menuflow 事件态单目标承载，
    // `hover_frame`/`pressed_frame` 同源）。
    let hover_frames: Vec<crate::fdf::cframe::FrameId> = hover.into_iter().collect();
    let pressed_frames: Vec<crate::fdf::cframe::FrameId> = pressed.into_iter().collect();
    // 禁用控件帧集（背板四态换绑面〔E-0209②〕+文字灰化面〔E-0275⑤ 非激活支〕的输入）：
    // - 屏 2 BN 门（E-0166×E-0296）：`BattleNetButton`/`RealmButton`；
    // - 屏 3 Options 初始 `OKButton` 门（E-0167：`COptionsMenu::slot55` `0x6f290b48` 对 `+0x29c`
    //   调 `vt+0x10c(0)` 禁用；`slot3 case 0/1/2` `0x6f2969a4/c0/dc` 前缀调 `vt+0x10c(1)` 启用）。
    let disabled_frames: Vec<crate::fdf::cframe::FrameId> = if screen == 2 && bn_buttons_disabled {
        ["BattleNetButton", "RealmButton"]
            .iter()
            .filter_map(|n| arena.find_child(n))
            .collect()
    } else if screen == 3 && options_ok_disabled {
        arena.find_child("OKButton").into_iter().collect()
    } else {
        Vec::new()
    };
    let lookup = |key: &str| skin_resolver.and_then(|r| r.resolve(key));
    let skin_cb: Option<&dyn Fn(&str) -> Option<String>> = skin_resolver.map(|_| &lookup as _);
    let mut list = {
        crate::render::walk_screen_with_control_state_xy(
            arena,
            tree,
            root,
            host,
            ui_scale,
            |n| backdrop_background(n).map(str::to_owned),
            &disabled_frames,
            &hover_frames,
            &pressed_frames,
            skin_cb,
            widgets,
        )
    };
    if verbose && !disabled_frames.is_empty() {
        println!(
            "BN-DISABLED-VIS frames={} (E-0209② 四态背板禁用面换绑+E-0275⑤ 文字灰化)",
            disabled_frames.len()
        );
    }
    // Logo 精灵 quad（E-0124 L12 SPRITE "WarCraftIIILogo"——MainMenu 屏；声明序
    // 首子 ⇒ quad 序最前〔painter 序〕）。落位＝E-0297 增补注记六「Logo 落屏
    // 落码契约」（第 73 轮消费）：帧无 Width/Height ⇒ 尺寸＝内容包围盒（事实㉕）；
    // 原点＝本帧布局矩形左下角 (c1, c0)，模型点 p → 像素 (c1+p.x·s_x, 距顶
    // H_px−(c0+p.y·s_y))（事实㉖／契约 5·7；分轴与 3D 角层 ortho(0,0.8,0,0.6) 同源）；
    // 矩形只定原点，不作视口、不作裁剪（契约 4·8）。uv=[0,0,1,1]＝模型 UVAS 0 四角
    // （v=0 在模型上沿）。静态 Stand＝层 alpha 轨 Stand 段恒 1（Birth 淡入属序列时间面沿留）。
    // 显隐：构造缺省可见，仅 `-loadfile` 启动时槽55 隐藏（E-0297 事实㉙）。纹理载荷经下方
    // load_cache_misses 统一 BLP 装载。
    if screen == 2 {
        if let Some(logo) = logo {
            let frame_rect = arena.find_child("WarCraftIIILogo").and_then(|fid| {
                crate::render::layout_px_rect_with_content_xy(
                    arena,
                    tree,
                    root,
                    host,
                    ui_scale,
                    fid,
                    [
                        Some(logo.bounds.1[0] - logo.bounds.0[0]),
                        Some(logo.bounds.1[1] - logo.bounds.0[1]),
                    ],
                )
            });
            // 像素矩形 [左, 上, 右, 下]（顶行在上）：下沿＝布局矩形左下角所在行。
            let dst = frame_rect.map(|r| {
                let (left, bottom) = (r[0], r[3]);
                [
                    left + logo.bounds.0[0] * ui_scale.x,
                    bottom - logo.bounds.1[1] * ui_scale.y,
                    left + logo.bounds.1[0] * ui_scale.x,
                    bottom - logo.bounds.0[1] * ui_scale.y,
                ]
            });
            match dst {
                Some(dst) if dst[2] > dst[0] && dst[3] > dst[1] => {
                    let texture = match list.textures.iter().position(|p| *p == logo.texture_path) {
                        Some(i) => i as u32,
                        None => {
                            list.textures.push(logo.texture_path.clone());
                            list.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
                            (list.textures.len() - 1) as u32
                        }
                    };
                    list.quads.insert(
                        0,
                        crate::render::DrawQuad {
                            dst,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            uv_corners: None,
                            texture,
                            color: [1.0; 4],
                            frame_alpha: 1.0,
                            z: None,
                        },
                    );
                    if verbose {
                        let f = frame_rect.unwrap_or([0.0; 4]);
                        println!(
                            "LOGO-EMIT screen={screen} frame-rect=[{:.0},{:.0},{:.0},{:.0}] dst=[{:.0},{:.0},{:.0},{:.0}] texture={} seq={} (E-0297 契约：内容定尺寸·原点=帧矩形左下角·静态 Stand=层 alpha 恒 1)",
                            f[0],
                            f[1],
                            f[2],
                            f[3],
                            dst[0],
                            dst[1],
                            dst[2],
                            dst[3],
                            logo.texture_path,
                            logo.sequences.len()
                        );
                    }
                }
                _ => {
                    if verbose {
                        println!(
                            "LOGO-EMIT-SKIP reason=frame-rect-unsolved-or-no-positive-area frame-rect={frame_rect:?} dst={dst:?} (E-0297 事实㉓：布局矩形未求值或无正面积 ⇒ +0x108=0 不绘制)"
                        );
                    }
                }
            }
        }
    }
    let degraded = load_cache_misses(&mut slot.payload_cache, &list.textures, chain, gamedir);
    if verbose {
        for path in &list.textures {
            if slot
                .payload_cache
                .get(path)
                .is_some_and(|(_, _, p)| p.len() == 4)
            {
                println!("TEXTURE-DEGRADED path={path} fallback=1x1-transparent");
            }
        }
    }
    slot.list = list;
    // TEXT 帧出字（fontraster 门内——E-0224②③ 消费接线；门关=装配期
    // TEXT-EMIT-SKIPPED 结构化行，刷新期静默）。图集页=列表尾附直扩
    // （page_base=基础纹理数；quads 携绝对下标——原版发射 pattern 同形；
    // 载荷进缓存供刷新对位）。
    #[cfg(feature = "fontraster")]
    if let Some(f) = font {
        let page_base = slot.list.textures.len() as u32;
        // 五档 face 挂载（MENU-EV10 契约①/MENU-EV11 契约①——控件叠层携出的
        // `editbox_font_path` 可落任一档，屏 11 ChatEditBox 叠层出字站）。
        let provider = with_all_chat_faces(
            crate::render::AtlasGlyphProvider::new(f.cache, f.atlas, page_base)
                .with_font_file(f.file),
            f,
        );
        // 运行期文本覆写（第 106 轮 ①：控件叠层携 `SetText` 回写面——下拉框标题等）。
        let emit = crate::render::emit_screen_text_quads_with_state_xy(
            arena,
            tree,
            root,
            host,
            ui_scale,
            super::super::MENU_Y_SCALE,
            &provider,
            hover,
            pressed,
            &[],
            widgets.map(|w| &w.runtime_text),
        );
        let glyph_quads = emit.quads.len();
        slot.list.quads.extend(emit.quads);
        // `CEditBox` 光标帧 `+0x258`（`'|'` 字形，E-0315 C5 光标面收口）：控件叠层携出字描述
        // 时在屏文字之后出字；局域网动态文字（含编辑框主文字 `+0x254`）在其后发射＝主文字
        // 画在光标之上（容器子链头插序：`0x254` 先建后画）。C10（2026-12-06
        // M-TEXT-3）：光标随滚动平移——位移自正文承载解析（同一承载同一测宽源，
        // E-0334 增补 A 节⑤）。屏 8/11 局域网读 `editbox_scroll` 携出面（直发站
        // 同一承载），屏 3 回读 `editbox_text` 自带承载；缺席＝位移 0。
        // 编辑框出字面（R129 用户报障修复；MENU-EV9 §A/§B/§C 勘误一二实证）：
        // 屏 11 `GameChatroom ChatEditBox` 经 `editbox_font_path` 走 `FUN_6f2a1f40`
        // 解析路径路由（MENU-EV10 契约①五档：0→dfst/1→dffn_b31/2→frizqt/
        // 3→tt5500m_/4→DFHeiMd；越界/miss 回退解析原始名→dfst）；其余编辑框走
        // `editbox_face_view`（`StandardFrameTemplate` 屏根分支 2 / 槽 0 覆写均落
        // dfst；缺席退主 face）。
        let editbox_face = match widgets.and_then(|w| w.editbox_font_path.as_deref()) {
            Some(path) => provider.face_view_for_font_path(path),
            None => provider.editbox_face_view(),
        };
        let editbox_scroll_shift_px = widgets
            .and_then(|w| {
                w.editbox_scroll
                    .as_ref()
                    .or_else(|| w.editbox_text.as_ref())
            })
            .and_then(|txt| {
                crate::render::frameui::editbox::resolve_editbox_scroll_shift_px_xy(
                    txt,
                    ui_scale,
                    super::super::MENU_Y_SCALE,
                    &editbox_face,
                )
            })
            .unwrap_or(0.0);
        if let Some(caret) = widgets.and_then(|w| w.editbox_caret.as_ref()) {
            let caret_quads = crate::render::frameui::editbox::editbox_caret_quads_scrolled_xy(
                caret,
                editbox_scroll_shift_px,
                ui_scale,
                super::super::MENU_Y_SCALE,
                &editbox_face,
            );
            slot.list.quads.extend(caret_quads);
        }
        // `CEditBox` 主文字帧 `+0x254`（E-0334 C1/C4：屏 3 `GamePortEditBox` 正文，
        // 2026-12-05 M-TEXT-2；画在光标之后＝主文字压光标——容器子链头插序同屏
        // 8/11 局域网动态文字站）。旗标 0x3008、JustH Left、单行等价 Middle
        // （`editbox_main_text_quads` 注记）。C10：滚动在场＝水平滚动＋容器裁切。
        if let Some(txt) = widgets.and_then(|w| w.editbox_text.as_ref()) {
            let txt_quads = crate::render::frameui::editbox_main_text_quads_xy(
                txt,
                ui_scale,
                super::super::MENU_Y_SCALE,
                &editbox_face,
            );
            slot.list.quads.extend(txt_quads);
        }
        // 展开中 `CPopupMenu` 置顶层背板＋悬停 quad（2026-12-11 用户报障「下拉菜单
        // 没有把下面的选项盖住」修复）：两段式承载（quad 走查先、字形发射后）下，
        // 置顶菜单背板必须在屏文字/光标/编辑框主文字**之后**、菜单项文字**之前**
        // 补序发射——旧随走查段 emit_overlays 先发＝被盖行标题文字穿透背板
        // （用户截图弹层项上的中文字叠影实案；QUAD 序实证 before=背板 #143–150、
        // 穿透字形 #174）。层序：屏文字 → 光标/编辑框主文字 → **菜单背板** →
        // 菜单项文字（下一站）。
        if let Some(w) = widgets {
            if w.open_popup.is_some() {
                crate::render::emit_open_popup_overlay_after_text_xy(
                    arena,
                    tree,
                    root,
                    host,
                    ui_scale,
                    |n| backdrop_background(n).map(str::to_owned),
                    &disabled_frames,
                    skin_cb,
                    w,
                    &mut slot.list,
                );
            }
        }
        // 展开态 `CMenu` 逐项文字（E-0334 事实④ P-A：`CListBoxItem` 项帧即文字帧
        // ——`JustH LEFT`/`JustV MIDDLE`、rest 白、悬停项＝`+0x1f8` 高亮通道
        // （P-C）、字号＝`+0x208`（`ResolutionMenu` 恒覆写，E-0337 事实①）。
        // 置顶层：编辑框主文字之后发射＝压一切屏内文字。face_view CJK 接管门
        // 同标题（菜单字体名 `MasterFont` 非可装载文件）。
        if let Some(popup) = widgets.and_then(|w| w.open_popup.as_ref()) {
            let item_quads = crate::render::frameui::popup_items::popup_item_text_quads_xy(
                popup,
                ui_scale,
                super::super::MENU_Y_SCALE,
                &provider.face_view(true),
            );
            slot.list.quads.extend(item_quads);
        }
        // 版本串帧（E-0166④ ＋ MENU-EV9 §C.3/§C.4 契约 MF-3：代码建 CTextFrame@MainMenu+0x24c，
        // 宿主 `FUN_6f2be270@0x6f2be4e0`，类III 裸建帧零 SetFont，FIXEDSIZE/JustH=RIGHT；
        // 显示门 DAT_6fbe55a8≠0=TFT 同 Logo=true 承载；文本="1.27.0.52240"
        // 〔%d.%d.%d.%d 1/0x1b/0/0xcc10——日期时间戳为压栈死参〕；锚=
        // FUN_6f0bd8a0(8,屏基,8,-0.0082,0,1)=九宫槽 8 BOTTOMRIGHT↔BOTTOMRIGHT；
        // 对齐 FUN_6f0a9fc0(2)=+0x220 右；父=`MainMenuFrame INHERITS StandardFrameTemplate` ⇒
        // 走屏根分支 2：`MasterFont→Fonts\dfst-m3u.ttf` 句柄量化回算高（Y=600→15px `0x3c75c290`、
        // Y=768→19px `0x3c733334`），不再走旧 FRIZQT 主面；色=ctor 缺省白）。
        if screen == 2 {
            let x_right = host.c[3] - 0.0082 * ui_scale.x;
            let viewport_y = host.c[2] - host.c[0];
            let ver_route = crate::font::screen_root_chain::route_unnamed_code_frame(
                crate::font::screen_root_chain::screen_inherits_standard_frame_template(screen),
                None,
                viewport_y,
            );
            let px_h = crate::font::metrics::pixel_height_e0236(
                ver_route.height_ui() * ui_scale.y,
                super::super::MENU_Y_SCALE,
            ) as f32;
            let ver_w = (0.25 * ui_scale.x).max(200.0);
            let rect = [x_right - ver_w, host.c[2] - px_h, x_right, host.c[2]];
            let quads = crate::render::frameui::text_markup_quads_e0224_anchored(
                "1.27.0.52240",
                px_h as u16,
                0,
                crate::font::MarkupAlign::Right,
                crate::render::frameui::MarkupVAlign::Top,
                ver_w,
                [1.0; 4],
                rect,
                px_h,
                super::super::MENU_Y_SCALE,
                0.0,
                &provider.unnamed_code_frame_face_view(),
            );
            let vq = quads.len();
            if verbose {
                println!(
                    "VERSION-EMIT screen={screen} text=1.27.0.52240 quads={vq} right={x_right:.1} px_h={px_h} (E-0166④ 代码建帧+0x24c；DAT_6fbe55a8 门=TFT)"
                );
            }
            slot.list.quads.extend(quads);
        }
        // 版本串可能向图集追加新字形；所有字形出图后才拍取本屏快照。
        for (k, payload) in provider.page_payloads().into_iter().enumerate() {
            let key = format!("atlas://frizqt/page{k}");
            slot.payload_cache.insert(key.clone(), payload);
            slot.list.textures.push(key);
            slot.list.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
        }
        if verbose {
            println!(
                "TEXT-EMIT screen={screen} frames={} skipped={} glyph-quads={} atlas-pages={} placements={} font-named={} font-fallback={} font-unverified={} font-hooked={} hover-hilite={} hilite-declared={}",
                emit.frames_emitted,
                emit.frames_skipped,
                glyph_quads,
                provider.page_count(),
                provider.placements(),
                emit.frames_named_font,
                emit.frames_fallback_font,
                emit.frames_font_unverified,
                emit.frames_font_hooked,
                emit.frames_hover_hilite,
                emit.frames_hilite_declared,
            );
        }
    }
    #[cfg(not(feature = "fontraster"))]
    {
        let _ = font;
        // 置顶层菜单背板后置站（门关＝项文字站缺席，此处补同站发射——
        // 背板与走查段同层，行为同旧 emit_overlays popup 臂）。
        if let Some(w) = widgets {
            if w.open_popup.is_some() {
                crate::render::emit_open_popup_overlay_after_text_xy(
                    arena,
                    tree,
                    root,
                    host,
                    ui_scale,
                    |n| backdrop_background(n).map(str::to_owned),
                    &disabled_frames,
                    skin_cb,
                    w,
                    &mut slot.list,
                );
            }
        }
        if verbose {
            println!(
                "TEXT-EMIT-SKIPPED screen={screen} reason=fontraster-feature-off (结构化降级，不静默)"
            );
        }
    }
    // 门角（fontraster 开而 font 缺席＝零文字退化配置）：字形站全跳 ⇒ 上述
    // 「项文字之前」站不可达，背板仍须发射（等价旧 emit_overlays popup 臂的
    // 无条件性；无字形在场＝层序约束自然满足）。
    #[cfg(feature = "fontraster")]
    if font.is_none() {
        if let Some(w) = widgets {
            if w.open_popup.is_some() {
                crate::render::emit_open_popup_overlay_after_text_xy(
                    arena,
                    tree,
                    root,
                    host,
                    ui_scale,
                    |n| backdrop_background(n).map(str::to_owned),
                    &disabled_frames,
                    skin_cb,
                    w,
                    &mut slot.list,
                );
            }
        }
    }
    degraded
}

/// `walk_screen` 门面（闭包=BackdropBackground 解析＋`DecorateFileNames` 皮肤键展开，
/// menu_preview/game_client 同源）。
#[allow(dead_code)]
pub(in crate::menuflow) fn walk_screen_pub(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    scale: f32,
    skin_resolver: Option<&dyn crate::audio::NameResolver>,
) -> DrawList {
    walk_screen_with_state_pub(arena, tree, root, host, scale, &[], skin_resolver)
}

/// [`walk_screen_pub`] 带控件禁用态＋皮肤键解析（E-0209② 四态背板＋E-0306 事实㉔ `DecorateFileNames`）。
pub(in crate::menuflow) fn walk_screen_with_state_pub(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    scale: f32,
    disabled: &[FrameId],
    skin_resolver: Option<&dyn crate::audio::NameResolver>,
) -> DrawList {
    let lookup = |key: &str| skin_resolver.and_then(|r| r.resolve(key));
    let skin_cb: Option<&dyn Fn(&str) -> Option<String>> = skin_resolver.map(|_| &lookup as _);
    crate::render::frameui::walk_screen_with_state_and_skin(
        arena,
        tree,
        root,
        host,
        scale,
        |n| backdrop_background(n).map(str::to_owned),
        disabled,
        skin_cb,
    )
}

/// 纹理缓存补缺（缺失路径→链读+BLP 解码→mip0 载荷；失败=1×1 透明降级
/// +`TEXTURE-LOADING-MISS` 结构化行）。已缓存路径跳过（图集页由 TEXT 面
/// 直写，不在本面）。返回降级计数。
pub(in crate::menuflow) fn load_cache_misses(
    cache: &mut HashMap<String, (u32, u32, Vec<u8>)>,
    textures: &[String],
    chain: &mut ArchiveChain,
    gamedir: &Path,
) -> usize {
    let mut degraded = 0usize;
    for path in textures {
        if cache.contains_key(path) || path.starts_with("atlas://") {
            continue;
        }
        if path == crate::render::SOLID_WHITE_TEX_KEY {
            cache.insert(path.clone(), (1, 1, vec![255, 255, 255, 255]));
            continue;
        }
        let mut fail = |why: String| {
            println!("TEXTURE-LOADING-MISS path={path} reason={why} fallback=1x1-transparent");
            cache.insert(path.clone(), (1, 1, vec![0, 0, 0, 0]));
            degraded += 1;
        };
        let raw = match chain_read(chain, gamedir, path) {
            Ok(d) => d,
            Err(e) => {
                fail(format!("chain-read: {e}"));
                continue;
            }
        };
        let surface = match crate::assetflow::decode_blp_bytes(&raw, 0) {
            Ok(s) => s,
            Err(e) => {
                fail(format!("decode: {e:?}"));
                continue;
            }
        };
        match crate::render::rgba8_payload(&surface.pixels, 0) {
            Ok(mut p) => {
                // 有意偏离豁免（2026-12-19 用户令「完全去掉按钮暗槽」·e0223 消费注记七）：
                // 边框 EdgeFile 族厚度向原画近黑槽行装载期渐变回填——机制与豁免登记见
                // `frameui::strip_dark_seams_rgba` 档注。仅 "BackdropBorder" 族生效
                // （Bordered/非 Bordered 两变体；背景平铺贴图与字体/箭头/队色不在域）。
                if path.contains("BackdropBorder") {
                    crate::render::frameui::strip_dark_seams_rgba(
                        &mut p,
                        surface.width as usize,
                        surface.height as usize,
                    );
                }
                cache.insert(path.clone(), (surface.width, surface.height, p));
            }
            Err(e) => fail(format!("payload: {e:?}")),
        }
    }
    degraded
}
