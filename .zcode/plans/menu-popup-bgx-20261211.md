# 任务记录：menu-popup-bgx（展开菜单背板面对版·用户报障定因＋消费窗）

日期：2026-12-11。轨道＝TR-PREFS/TR-GLUE（Options 表单域）；台账＝菜单台账 R184。

## 目标

用户当面报障「下拉出现的 options 的背景与原版对不上」（展开下拉菜单的背景面）。定因＋修复＋验证。

## 证据 ID 与依赖（查库先行，零新 E-ID、零 REA job）

- E-0315 事实④（`CPopupMenu`/`CMenu` 模板链与 `CMenu::Layout`）＋本档消费注记十一（新缺陷收口）。
- E-0223②③④（CSimpleTexture/背板九宫双模发射定谳＋2026-12-01 勘误增补：CornerSize 边厚/BackgroundSize 平铺基准/Insets 序）＋消费注记（新）。
- E-0255（BACKDROP 施加体 def 写域互证）；E-0209（点名子帧机制）；E-0130 基线语料直读（`StandardTemplates.fdf` 文件锚＝E-0334 A2 sha256 `5abcba7a…`）。
- 产品既有单源：`FrameWalker::emit_backdrop`（frameui_texture_e0223 套件既验）＋`BackdropFace::of`。

## 定因

展开菜单背景面＝CMenu 节点 `ControlBackdrop` 指向的**子 BACKDROP 帧**（`StandardPopupMenuMenuBackdropTemplate` INHERITS `StandardBorderedButtonBackdropTemplate`：Tile＋`GlueScreen-Button1-BackdropBackground.blp`＋八向角旗＋`CornerSize 0.016`＋`BackgroundSize 0.032`＋`Insets 0.004×4`＋`EdgeFile …BorderedBackdropBorder.blp`）。旧 `options_widgets` 从 MENU 节点直读 `Backdrop*`——属性在子帧上恒缺席 ⇒ walk 旧承载画「无面实心深色 `[0.08,0.08,0.12,0.94]`」整贴；有面支也是整贴拉伸 UV 0..1，均非 E-0223 定谳形。

## 实现范围（落码）

1. `render/frameui/layout.rs`：`LayoutSolver::node_of_name`（FDF 名直查定义树节点访问器）。
2. `render/frameui/widgets.rs`：`OpenPopupOverlay` 撤 `backdrop_tex/edge_tex/corner_px` 三字段，改携 `backdrop_frame: Option<String>`（ControlBackdrop 面帧名）。
3. `menuflow/options_widgets.rs`：解析链＝MENU 节点 `ControlBackdrop` 名。
4. `render/frameui/walk.rs`：`emit_overlays` 展开浮层＝按名解析面节点 → `emit_backdrop(node, menu_px, clip, 1.0, false)` 单源发射；旧整贴拉伸/实心深色承载废止；`None`＝无 ControlBackdrop 不画（原版无背景面）。
5. 测试：`menu_options_widgets_e0315` 新增 T7（语料锚逐值＋MENU 节点无 `BackdropBackground` 回归钉＋叠层携面帧名＋背景片＝菜单矩形四向内缩 0.004 恰一片/平铺 UV>1＋菜单矩形内八角片＋旧实心整贴废止）；`menu_popup_items_e0334` 字段名随改。

## 未决项

无新沿留（旧三字段工程承载撤除即原版形；菜单几何沿 E-0315④ 既验面）。E-0223 既档沿留（调制链字节桥/Insets 装配侧重排等）不涉本面。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- `.local/run_test_temp.sh` 隔离通道（--features render,fontraster）实际输出：触及四套 menu_options_widgets_e0315 **7/7**（新 T7）／menu_popup_items_e0334 5/5／menu_text_origin_e0339 6/6／menu_text_emission_e0315 8/8＋同域回归 20 套（menu_lmcreate_widgets_e0325 7／menu_maplist_ui_e0317 5／menu_lan_e0325 8／menu_campaign_scroll_e0322 5／menu_confirm_dialog_text_e0315 2／menu_editbox_caret_e0315 9／menu_font_chain_e0334 11／menu_resolution_popup_e0337b 5／menu_s9rows_consume_e0169 7／menu_skirmish_deep_e0321 4／menu_sp_pages_e0320 4／font_cellplace_e0150 7／font_atlas_e0224 11／font_emit_e0224 21／font_shadow_e0234 4／fdf_fields_e0085 7／fdf_value_e0085 4／framedef_e0103 5／font_pixels_e0235 3／fdf_fontfields_e0224 7）＝**24 套 162/0**。
- `cargo check -p war3 --features render,fontraster`（lib＋触及 test targets）EXIT=0 零本窗告警（lib 唯一告警＝prmaps_patrol.rs erefs＝HEAD 既有）。
- 触及六件 rustfmt --edition 2021 幂等＋行尾守恒（CRLF 件盘面纯 CRLF；menu_popup_items_e0334 rustfmt 后 LF→CRLF 复原）。

## 班中实录

- T7 两红均测试自身钉值过严（自检红先核自己的钉值；产品码零回改）：①背景贴图全局计数未圈定——同一 `BackdropBackground` 也挂可见下拉按钮的 `StandardButtonBackdropTemplate` 绑定面（语料同背景仅边文件不同）；②圈定菜单矩形后仍双片——菜单矩形与 `ResolutionBackdrop` 按钮背板盒重叠，改按「帧矩形四向内缩 0.004 精确矩形」判归属恰一片。
- 补丁两度未命中＝CRLF 文件用 `\n` 锚点（`newline=""` 读入保留 `\r\n`）——统一「读入归一 LF→替换→写回 CRLF」配方。

## 文件域

源码四件（layout.rs/widgets.rs/walk.rs/options_widgets.rs）＋测试两件＋证据两件（e0315.md 注记十一 LF 追加／e0223.md 消费注记 CRLF 追加）＋轨道档 tr-prefs.md＋台账 R184 节＋本记录。EVIDENCE.md/TRACKS.md 不在文件域（无新 E-ID、无勘误 token；R180 先例）。他窗在途件（cornerseq/maplist/editbox/e0231/e0250/e0267/e0325/battle 台账/wsim-ev5/blight/geom_region/dispatch48/rebuild_flush/ws16 系列/loadchain-accept×2/menu-lobby-textx）零触碰零卷入。零 dist/.local 入仓面。
