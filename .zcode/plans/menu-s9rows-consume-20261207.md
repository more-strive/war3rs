# S9ROWS-W 屏 9 列表行渲染与地图信息区消费写码窗（2026-12-07，菜单台账 R122）

## 目标

消费菜单第 117 轮 S9ROWS-EV 已登记证据（E-0169/E-0316/E-0317/E-0331 四档增补＋E-0321 主链引用），把屏 9（LocalMultiplayerCreate）地图列表行与地图信息区的已证行为接入正常菜单入口（runtime 刷新链）。第 115 轮已落速度滑条族（K1–K5 已有套件），第 121 轮已出预览包；本刀为第 117 轮取证窗指认的「产品写码消费＝屏 9 行锚/显示名/auth kind/介绍折行/高亮纯色承载」五面。

- 开工 HEAD `9192a308`；`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 核符（testdata/WarcraftIIIFrozenThrone）。
- 台账盘面（==committed）末节＝第 121 轮（出包窗）⇒ 本轮取号 **R122**。
- 零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR。
- 全量未跑（多窗口令 2026-12-05）；共享文档 EVIDENCE.md/TRACKS.md 盘面有他窗在途行尾级微差（E-0229 行），提交走 window_stage 圈定+BLOBFILE。

## 证据 ID 与原始依赖（全部在库，零新取证）

| 契约 | 证据 | 详情档 | 验收向量 |
| --- | --- | --- | --- |
| C1 行锚公式 | E-0169 增补（S9ROWS-EV）闭未决④ | `docs/evidence/e0169.md` 88 行起 | `evidence/summaries/s9rows-ev-static.txt` Q1/Q2 段（ctor 值站 0x3c570a3d×4/0x3ca3d70a/0、槽 72 `FUN_6f28df10` 行 SetPoint/SetHeight/SetWidth/容量/滚动条站址） |
| C2 行子件布局 | E-0317 增补（S9ROWS-EV）补事实④ | `docs/evidence/e0317.md` 92 行起 | 同摘要 Q7 段（CHighlightFrame ctor 面/色站/图标 SetPoint 0.005/0.001、0.019f 见方、角标字体键/主色/影/旗、显示名字体键/影/JustV、次级色 0x228888ff、无纹理负结论） |
| C3 半边显示名 | E-0316 增补（S9ROWS-EV）闭未决2 半边 | `docs/evidence/e0316.md` 98 行起 | 同摘要 Q4 段（缓存 0x6fbee080、门 `[record+0x8c]&0x4000`→`FUN_6f705370`、`rep movsd 0x1f`=0x7c 字节拷贝、`FUN_6f76dba0`＝E9 别名勘误候选）；沿留＝`FUN_6f6f0e90` 装载内环（产品承载＝既有 `MapArchive::read("war3map.w3i")`＋`parse_w3i_info` cstr_08 名域，登记为承载非原文） |
| C4 auth kind 分支 | E-0317 增补（S9ROWS-EV）闭未决② | `docs/evidence/e0317.md` 87 行起 | 同摘要 Q5 段（kind=[面板+0x18c] 缓存、==2 刷新出参指针形、表 `0x6f97b954`={0,1,3,4} 线性搜、kind==2＝无图标、已显缓存同跳过、`FUN_6f76e060` 构建体全式）；沿留＝kind 值填充内环（WorldLoad 域）——kind 保持显式输入，缺省显式 Unknown=3（E-0317 消费注记一在档声明） |
| C5 介绍折行/截断 | E-0331 增补（S9ROWS-EV）闭未决 b | `docs/evidence/e0331.md` 255 行起 | 同摘要 Q6 段（`FUN_6f2a23d0` 全式：max_lines=(int)(A/B)、空格折行 `FUN_6f17fda0`、行 0→空/1→整串、min 取前 N 行、逐行 0x200B 上限、拼接、无省略号负结论；调用站 A=[pane+0x180] 屏 9=0.10625）；沿留＝折行体内环（`FUN_6f17fda0` 行布局 32 项，E-0165 增补 48 行在档）——产品承载＝空格贪心折行＋'\n' 分隔拼接（E-0331 262 行明示「产品消费＝多行拼接承载＋折行数上限按本式」） |
| C6 MinimapImage 主链 | E-0321③（在库已闭，S9ROWS-EV 引用） | `docs/evidence/e0321.md` 46 行起 | `evidence/summaries/e0321-skirmish-deep-emu.txt` Q3 段；产品已消费面（`resolve_minimap_preview`＋占位叠层）维持零改；MapArchiveEntry 归档解码＝E-0321 未决①沿留，本刀不动 |
| C7 高亮纯色载体 | E-0317④＋E-0315⑤/LMCREATE-W K5（R115 已落载体管线） | `docs/evidence/e0317.md` 47/94 行 | 选中 0x990000ff（`COLOR_SEL_HIGHLIGHT_BG` 已在库）；次级 0x228888ff 新钉入常量；ctor 零 SetTexture 负结论＝纯色；**显示条件沿留**（次级框何时显示不在库——不发明悬停行为，仅登记常量与构造面） |

## 消费决策与边界

1. **屏 9 入口限定**：行锚钉面/行子件钉面/显示名提取/auth kind 分支/介绍折行均只在屏 9 路径生效（`screen_id==9`/`for_screen(9)` 门），屏 5/6/10/13/14 共享面行为零变化；屏 8/11（同族 CListBoxWar3/MapInfoPane）归各自轨道。
2. **R120 LAN 房间列表文本（屏 21）与全局 BLEND α 渗漏**：非本刀（各自轨道负责）——本刀零触碰。
3. **行子件承载换算**：FDF UI 域→像素 `×ui_scale`（800×600 下 ui_scale=1000，R115 对拍口径在档）；SetPoint 锚语义按 E-0222 九宫（图标 3 LEFT→行 3 LEFT 偏 (0.005, 0.001)、显示名 3 LEFT→图标 5 RIGHT 偏 (0.005, 0)、角标 4 CENTER→图标 4 CENTER 偏 (0,0)）；影偏移经 `shadow_offset_e0234`（E-0234① 在库）换算＋y 翻转，影色 0xff000000。
4. **角标字体键/显示名字体键**（MapListBoxMaxPlayers/MapListBoxItem）：键名是钉；产品行文本出字继续走 `text_markup_quads_e0224_anchored` 承载（行高派生字号），字体键→具体字号的绑定链（`FUN_6f02a2f0`+`FUN_6f324ad0`+`FUN_6f09ce60`）不在本刀消费面（E-0317④ 只钉键名与主色/影/旗），登记沿留。
5. **auth kind 值源**：`MapInfoDisplay.auth_kind` 显式输入；`parse_map_info_from_w3i_bytes_with_table` 缺省 3（显式 Unknown，既有声明）；kind==2 分支（表外＝无图标＋顶行 shift 无 0.5 乘）自本刀可达。
6. **滚动条写站**（slot 72 两式）：落屏 9 `MapListBox` 子屏实例（`MapListScrollBar` 帧名＝FDF 在档）；屏 8 `ListBoxWar3` 子屏同族不接线（各轨道）。
7. **容量公式三站一致**：`handle_wheel` 滚动窗、`build_render_overlay` 可见行、子屏滚动条 SetHeight 同源一个纯核。

## 实现范围

- `crates/war3/src/glue/maplist.rs`：`LIST_BOX_INSET_UI`/`LIST_BOX_ROW_GAP_UI` 常量＋`listbox_visible_cap`/`listbox_row_rect`/`listbox_row_icon_rect`/`listbox_row_text_origin` 纯核（E-0169 Q1/Q2＋E-0317④ 几何）；`SkirmishMapListState` 增 `display_name_cache`（屏 9 行标题源）；屏 9 行叠层走钉几何＋提取标题＋角标金。
- `crates/war3/src/glue/displayname.rs`（新）：`FUN_6f76dfc0` 半边提取纯核＋路径缓存（0x6fbee080 承载）。
- `crates/war3/src/glue/mapinfo.rs`：`MapInfoDisplay.auth_kind`＋构造缺省 3；`auth_icon_for_kind(auth_kind)` 接线；`COLOR_ROW_BADGE`/`COLOR_ROW_HIGHLIGHT_SECONDARY`/影常量；`wrap_map_desc_lines`（`FUN_6f2a23d0` 承载）。
- `crates/war3/src/render/frameui/widgets.rs`：`MapListRowOverlay` 增 `text_pad_px`/`badge_color`/`badge_shadow_delta_px`/`text_shadow_delta_px`（缺省＝旧行为，他屏零变化）。
- `crates/war3/src/menuflow/runtime.rs`：行文本/角标发射消费新字段（tx0＝图标右＋text_pad_px、角标色/影、文本影——`shadow_quads_e0234` 影先主后）。
- `crates/war3/src/menuflow/lan/mapinfo_pane.rs`：顶行 auth_status＝auth_kind（撤 `AUTH_STATUS_PRESENT` 硬编码）；`MapDescValue` 折行/截断应用（A=`st.offset_180`、B=帧 FrameFont 字号、C=Layout w1）。
- `crates/war3/src/menuflow/lan/subscreen.rs`（或 lan.rs）：屏 9 `MapListBox` 子屏滚动条 slot 72 写站。
- 新套件 `crates/war3/tests/menu_s9rows_consume_e0169.rs`。

## 验证计划（定向口径）

- 新套件：T0 身份门（Game.dll sha＋s9rows 摘要 blob 锚）／T1 行锚公式（矩形/容量逐值）／T2 行子件几何（图标/文本/角标/影/色）／T3 显示名提取（缓存命中/装载失败回退/门败/0x7c 上限；屏 9 行标题接 w3i 名）／T4 auth kind 分支（kind 表四值/kind 2 无图标/缺省 3 保持）／T5 介绍折行（max_lines/单行/截断/0x200 上限/无省略号/A=0 原样）／T6 滚动条写站／T7 次级高亮钉值。
- 同域回归：`menu_lmcreate_widgets_e0325`（速度滑条族零回归）／`menu_lan_subscreen_e0331`／`menu_lan_e0325`／`menu_maplist_e0316`／`menu_maplist_ui_e0317`／`menu_maplist_e0320*`／`menu_skirmish_deep_e0321`／`menu_misc_ev3_consume2`（共享 maplist 行文面）／`menuflow::tests` 过滤。
- `cargo check -p war3 --all-targets`＋触及特性组合；有字形度量面时跑 `war3/fontraster` 定向套件。
- 全量未跑（多窗口令 2026-12-05）。

## 未决项（沿留登记，交取证窗）

- kind 值填充内环（WorldLoad 解析域；`FUN_6f76df00` 体边界在档未拆）——kind 保持显式输入。
- 显示名装载内环 `FUN_6f6f0e90`（0x6f6f Storm wrapper 域）未逐句——产品承载＝既有 w3i 解析；门旗 `[record+0x8c]` 产自沿留装载面，产品承载显式传 0（无二次门），门支由合成闭包覆盖测试。
- 折行体内环 `FUN_6f17fda0`（行布局 32 项＋0.15f 行宽）未逐句——承载＝空格贪心＋'\n' 拼接（E-0331 明示承载口径）。
- 次级高亮框显示条件（`+0x1f4` 何时 Show）不在库——仅钉色值与构造面，不发明行为。
- 角标/显示名字体键→字号绑定链（`FUN_6f02a2f0`/`FUN_6f324ad0`/`FUN_6f09ce60`）未消费——行出字字号维持行高派生承载。
- MapArchiveEntry 归档内小地图解码与 `war3map.mmp` 叠加＝E-0321 未决①（原样）。
- `FUN_6f76dba0`＝E9 别名勘误候选、行项类名 CListBoxItemWar3 勘误候选＝归归属窗核（E-0316/E-0317 增补节在档），本刀零改档。

## 验证结果（实际输出；全量未跑〔多窗口令 2026-12-05〕）

- **新套件 `menu_s9rows_consume_e0169` 7/7**（default）：`test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; finished in 4.68s`（终态；T0 身份门／T1 行锚容量／T2 行子件／T3 显示名缓存与命中行带／T4 auth kind／T5 折行／T6 滚动条写站）。
- **同域定向批（default）**：`menu_lmcreate_widgets_e0325` 6/6（速度滑条族零回归）＋`menu_lan_subscreen_e0331` 19/19＋`menu_lan_e0325` 8/8＋`menu_maplist_e0316` 5/5＋`menu_maplist_ui_e0317` 5/5＋`menu_skirmish_deep_e0321` 4/4＋`menu_misc_ev3_consume2` 11/11＋`menu_text_emission_e0315` 2/2＋`evidence_index_format` 5/5——`test result: ok` 全数零 failed（各自行宽见台账 R122 节）。
- **lib 过滤**：`menuflow::` **62/62**、`glue::` **199/199**（含 `glue::displayname` 6/6）。
- **fontraster 特性档**（触及发射面）：`menu_lmcreate_widgets_e0325` **7/7**（K4/K5 字形面）、`menu_s9rows_consume_e0169` 7/7、`menu_lan_subscreen_e0331` 19/19、`menu_lan_e0325` 8/8、`menu_maplist_ui_e0317` 5/5、`menu_text_emission_e0315` **8/8**（含 T7 顶行宽同源断言——auth_kind 缺省 3 保持既有读数）。
- **`cargo check -p war3 --all-targets`**：本刀触及面零错（多次实跑；其中两次全树门被他窗在途件挡住——`script_runtime/misc_ui_flow_natives/flow_save.rs`（后收敛）与 `render/selection_circle.rs`＋`tests/battle_fx_env_e0313c.rs`（battle/worldrender 窗在途）——均非本刀触及面，按协作纪律不改他窗文件；本刀 lib＋定向套件在可编译窗口全数实跑绿）。收班提交前再试一次，如实记录。
- **headless 覆盖面与待原版对拍**：行几何/容量/色值/影位移/提取控制流/auth kind 分支/折行式全部以证据向量数值断言（s9rows 摘要 `2d6e89df…` 钉）；**仍待原版对拍**＝整屏像素观感（行锚视觉位、介绍折行实际行数与断行位、auth 图标显隐、MinimapImage 占位与真实地图）——归下一出包窗用户目测，本刀零截图零视觉判读。
- **事故如实记**：收刀前误以 `--edition 2024` 对触及文件跑 rustfmt（仓为 edition 2021）→八文件 import 重排污染。四文件（lan.rs/subscreen.rs/menu_lan_subscreen_e0331.rs/menu_text_emission_e0315.rs）HEAD 回退＋本刀改动重贴（重贴后编译期发现 lan.rs 构造点两处漏贴/subscreen.rs cy 行重复，当场补齐）；四文件（glue/mapinfo.rs、glue/maplist.rs、menuflow/maplist.rs、runtime.rs、mapinfo_pane.rs、widgets.rs）外科还原异味 hunk（import 顺序/单行 if 还原 HEAD 形）后逐 diff 核对 minus 行全部＝本刀真改动。教训：本仓 rustfmt 必须不带 edition 覆盖或用 2021。

## 登记

- 证据消费注记五档：e0169.md／e0316.md／e0317.md／e0331.md／e0321.md（S9ROWS-W 节）。
- EVIDENCE.md 五行增补列 token：E-0169/E-0316/E-0317/E-0331/E-0321（S9ROWS-W：…落码／确认）。
- TRACKS.md 三处：TR-GLUE 总览行挂号句／TR-GLUE 前沿行 ⓪ 换轮（122 新⓪·120/118 降此前·⑩ 已落改写）／台账末节索引菜单行（66–121→66–122＋第 122 轮子句）。
- 菜单台账：`.zcode/plans/menu-parity-ledger.md` 第 122 轮节。
- 共享文档提交纪律：EVIDENCE.md/TRACKS.md 盘面有他窗在途差异（E-0229 行等）——走 `window_stage.py commit` 圈定＋BLOBFILE（HEAD 字节出发＋仅本窗增量）；触及 crate 文件按逐文件 diff 核对后直走工作树路径（本窗独占写码，异味已外科还原）。
