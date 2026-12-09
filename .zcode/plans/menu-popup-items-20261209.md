# POPUP-ITEMS-W 展开下拉逐项出字修复任务记录（2026-12-09，菜单台账第 139 轮）

## 目标

用户回执「分辨率下拉后，参数都没有显示出来啊，被下面其他选项盖住了还是没有显示出来」（R137 包 `4b7739ff…`，源 `6862b740` 目测报障）：展开 `CMenu` 逐项出字修复。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读。

## 号位史与卷入登记

- 开窗盘面末节第 137 轮；并发窗 MENU-W10b 续窗 R138（`c6e8808a`）保号在先——本窗顺延实取 **139**，出包接续顺延 **140**。
- **卷入登记**：`c6e8808a` 的 `menuflow/runtime.rs` 工作树直提把本窗在途接线 hunk（`popup_item_text_quads_xy` 调用站，runtime.rs:3791）一并带上（其 message 未载）——该笔 HEAD 引用站在场而 `popup_items.rs` 缺席＝编译不闭合中间态；本笔补齐其余五件即闭合，无需回退其笔。

## 证据 ID／依赖

- 查库引用（零新 job、EVIDENCE 零改动）：E-0315 事实④（`CPopupMenu`/`CMenu` 展开链＋`CMenu::Layout FUN_6f0b3430` 项帧几何锚 `TOPLEFT` `x=+border`）；E-0334 事实④（`CListBoxItem` 项帧即文字帧——`AddItem FUN_6f0b2f70`→`FUN_6f0b3000`：`JustV=1` MIDDLE／`JustH=0` LEFT／主色 ctor 白／高亮色＝菜单 `+0x204`→项 `+0x1f8`／文字旗标 `|=0x208`／项字号＝菜单 `+0x208`≤0 ⇒ 父链；`FUN_6f0b3740/6f0b3790` 覆写站）；E-0337 事实①（`ResolutionMenu` 填充体 `FUN_6f299570` 行高 `CMenu+0x1fc` 两分支恒覆写 0.008/0.011「否则同站写」）。
- 语料面：`StandardPopupMenuMenuTemplate`（`FrameFont MasterFont 0.011`／`MenuItemHeight 0.014`／`MenuBorder 0.009`／`MenuTextHighlightColor 0.99 0.827 0.0705 1.0` ⇒ `0xFFFCD211`）。

## 诊断（产物级发射读数；临时探针已删）

| 读数 | 值 |
| --- | --- |
| 展开浮层背板/边框 quad | 5 行 31／30 行 104（在场＝背板面无缺） |
| 项文字发射源 | 无（`OpenPopupOverlay` 不携文本；动态项无帧节点；`runtime_text` 仅标题族 11 帧） |
| 行高 | 模板 0.014（E-0337 `+0x1fc` 恒覆写未消费）→ 30 行展开底沿 615.25>600 越屏底 |
| `open_menu` 单位 | 产品点击路径 `w_ui=(pr[2]-pr[0])/ui_scale.x` 正确（探针误传 px 的 177,718px 宽＝探针侧伪读数，排除） |

## 落码契约

- **P-A 逐项出字**：`OpenPopupOverlay` 增 `texts/item_font_height/highlight_argb`；新站 `render/frameui/popup_items.rs::popup_item_text_quads_xy`（逐项 `text_markup_quads_e0224_anchored`、`JustH LEFT`／`JustV MIDDLE`、rest 白／悬停高亮解包、字号 `ui_scale.y` 栅格化、旗标 `0x208`、face_view CJK 接管门同标题）；`menuflow/runtime.rs` 文字尾段置顶接线（编辑框主文字后；war3_dialog 路径 `adaptive(None)` 不涉）——本件已随 `c6e8808a` 在库（卷入登记）。
- **P-B 行高恒覆写**：`ResolutionMenu` 装填体补 `st.item_height = resolution_menu_item_font_height(len)`。
- **P-C 悬停文字色**：悬停项＝`highlight_argb` 解包（`+0x1f8` 通道），其余 rest 白。

## 验证结果（定向口径——全量未跑〔多窗口令 2026-12-05〕）

| 项 | 读数 |
| --- | --- |
| `cargo check -p war3 --all-targets` | EXIT=0 |
| 新套件 `menu_popup_items_e0334`（fontraster+render） | **5/5**（V1–V5） |
| 同域回归（fontraster 门批） | menu_options_widgets_e0315 6/6·menu_text_emission_e0315 8/8·menu_host_display_e0337 4/4·menu_text3_e0334 17/17·menu_editbox_caret_e0315 9/9·font_cellplace_e0150 7/7·menu_all_screens_seq_e0306 5/5·game_client_menu_mouse 9/9·menu_font_chain_e0334 8/8 |
| default 档补跑 | menu_text_emission_e0315 2/2＋evidence_index_format 5/5 |
| lib menuflow:: | 82/82（工作树含 W10b 合并面；915 filtered） |
| rustfmt | 新文件幂等；触及 hunks 零 diff（editbox/text 预存漂移 hunks 不整文件重排——防污染纪律） |

## 未决项

- 项文字水平内嵌（`JustH LEFT` 零 offset）——E-0334 事实④未载 offset 站、语料 `MenuItem` 定义无`FontJustificationOffset`，按 0 承载；原版有站再消费。
- 展开项行序号投影数组（`+0x25c` 容量／`+0x260` 计数／`+0x264` 数组，E-0337 事实①登记面）未消费（现产品 items 直接同序投影全表）。
- E-0337 未决⑤（确认后偏好写入时机）沿留；出包接续＝第 140 轮。

## 产物与清理

- 触及文件：`render/frameui/popup_items.rs`（新）·`render/frameui.rs`·`render/frameui/widgets.rs`·`menuflow/options_widgets.rs`·`tests/menu_popup_items_e0334.rs`（新）；`menuflow/runtime.rs` 接线已随 `c6e8808a` 在库（本笔零触碰）；临时探针 `menu_popup_item_text_probe_tmp.rs` 已删。
- 登记三件：台账 R139 节＋本记录＋TRACKS 138→139（python 字节级 CR 守恒）；README 包指针句归 R140 出包节。