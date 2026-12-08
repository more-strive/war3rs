# 宽屏/最大化 UI 分轴定标快修刀（2026-12-08，菜单线快修·本窗）

## 1. 目标

用户回执：`dist\menu-preview\menu_preview.exe --datadir testdata\WarcraftIIIFrozenThrone` 打开后点右上角最大化「很多东西都对不上」。根因＝2D UI 布局此前单轴定标（`W/0.8` 同时映射横纵），而菜单背景 3D 角层走 `ortho(0,0.8,0,0.6,500,-500)` 分轴投影（`scale_x=W/0.8`、`scale_y=H/0.6`）；宽屏/最大化下 `scale_x≠scale_y`，全部 2D 站与角层/原版失配。本刀把 2D 全链改分轴 `UiScale{x,y}`，4:3（800×600）下 `uniform(1000)` 位等价＝既有全部锚不动。

## 2. 证据 ID 与依赖（零新取证，零 REA job）

- `E-0297`（增补注记六：Logo/2D 落位契约、`[0,0.8]×[0,0.6]` 逻辑画布）、`E-0313`（C1/C4：`CScreenFrame::slot1` 分轴定标）、`E-0224`/`E-0234`（字形 1:1 方字＝Y 轴定标、阴影偏移、CTextFrame 自适应宽 `w_px/scale_x`·高 `h_px/scale_y`）、`E-0306`（契约 5：帧站 z 行 `ortho(0,0.8,0,0.6)`）、`E-0315`（编辑框滚动/光标/自适应文字帧）、`E-0321`（TeamSetup 行/弹层）、`E-0334`（编辑框正文承载）。
- 目标二进制：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（静态身份引用）。

## 3. 实现范围

- `fdf/layout.rs`：新 `UI_SPACE_W/H`、`UiScale{x,y}`（`uniform`/`from_host`/`from_size` 单源）、`SlotQuadEval::solve_xy/evaluate_xy`（X 边走 `scale_x`、Y 边走 `scale_y`）＋分轴回归测试。
- `render/frameui`：layout 求解器（`LayoutSolver::new_xy`/`solve_frame`/`layout_px_rect_with_content_xy`）、border（`backdrop_border_pieces_xy`/`BackdropFace::insets_px_xy` 九宫角厚/贴边/tile 双轴）、text（`shadow_offset_e0234_xy`）、walk（`walk_screen_with_widgets_xy`/`layout_px_rects[_with_widgets]_xy`、弹层边框 `sy=corner_px·(scale.y/scale.x)`）、editbox（滚动位移/光标/正文三站 `_xy`）。
- `render/atlas(.rs/emit.rs)`：`text_extent_of_xy`（字形高走 `scale_y`、宽走 `scale_x`）、`scale_tracked_text_extent_measurer_xy`、`emit_screen_text_quads_with_state_xy`、`frame_rect_px_xy`、`TextLayoutMirror` 分轴；`render/mod.rs` 补 `_xy` 再导出。
- `glue/maplist.rs`（行矩形/图标/文本原点/滚轮/容器命中 `_xy`）、`glue/widgets.rs`（`EditBoxState::container_rect_px_xy`）。
- `menuflow`：`text_measurer`（`Rc<Cell<UiScale>>` 单源跟踪）、`runtime`（refresh 全站 `_xy`、FPS/版本串锚 `0.0082·scale_x`、Logo `dst` 分轴、DialogWar3、屏 9 滚动条、编辑框发射族）、`assemble`（测量器 `new_xy`）、`window.rs`（`resumed` 读真实 `inner_size`、minimized 0×0 不再钳 1×1、`Outdated|Lost` 重配回读、`host` 随 `surface_extent` 同步）、`mouse.rs`（全命中路径 `ui_scale_xy()`）、`options_widgets.rs`/`maplist.rs`/`sp_profile.rs`（滑条两轴/容器/文本叠层）、`lan.rs`+`lan/{subscreen,mapinfo_pane,lmjoin_summary,teamsetup_ui}.rs`（子屏/地图信息栏/摘要截断/TeamSetup 行高·标题·弹层翻向门·边框 X/Y 分轴）。
- 兼容面：全部旧单轴 API 保留为 `UiScale::uniform` 包装（4:3 位等价），lib 旧锚测试不动。

## 4. 事故记录（收班时发现并修复）

MENU-FONT-W（菜单线·20261208-2，14:01 闲置未收班）的在途件与本刀在 `menuflow/{runtime,options_widgets,assemble}.rs`、`menuflow/lan.rs`、`glue/widgets.rs` 逐行交织；其 `runtime.rs`/`options_widgets.rs` 盘面为 **pre-R133 旧底稿**，把 01f6feba（R133 选项页左侧背景框修复：`active_tab: Option<u8>`＋`sync_active_tab`＋入场全隐＋OKButton 初始禁用）静默回退为旧形。经用户令（所有窗已停、未完项收尾合并提交）以三方合并（base=74b8fa75，ours=盘面，theirs=HEAD）恢复 R133 行为并保留双方增量（options 0 冲突、runtime 1 冲突手工解＝取我方分轴行＋R133 注释）。其 MF-1/2/3 字体链在途件（font 系四文件＋新 `misc_ui.rs`/`screen_root_chain.rs`＋providers/frameui widgets＋`menu_font_chain_e0334`＋`menu_editbox_caret_e0315` 调整）按盘面代收，验证由本窗代跑（见 §6）。

## 5. 未决项

1. `docs/EVIDENCE.md` 盘面 M＝混合行尾幻影＋MENU-EV9 六行真增量，因字节级行尾外科风险留账目窗补登（本笔未动）。
2. `docs/TRACKS.md`/`menu-parity-ledger.md` 台账行（本刀＋MENU-EV9 合并轮）留账目窗补登。
3. 宽屏真机像素对拍（1920×1080/1920×1001 实窗）沿留用户复测确认（本机纯静态＋headless 验证）。

## 6. 验证结果

已回填：cargo check（lib+tests、--bin menu_preview，三特性）EXIT=0；lib 过滤族（menuflow/fdf/frameui/glue/font/maplist/atlas）329/329；集成 26 套件约 203 测 0 红（含 menu_font_chain_e0334 6/6——t2 摘要解析标记修正后）；R133 e2e options_entry_hides 复绿；全量未跑（多窗口令 2026-12-05＋用户令当日收尾提交，ff6bdc06）。
