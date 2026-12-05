# M-TEXT-W 菜单线文字面收尾任务记录（2026-12-05，台账第 106 轮）

## 目标

三件同族文字面收尾（纯消费写码：零 REA job、零新 E-ID、零 War3.exe 启动/attach；menu_preview 为自产程序可运行，条件＝窗口模式＋窗口移出全部显示器可视范围）：

1. **①Options 下拉框标题文字／编辑框文字产品未出字**——先定因再改码：逐站核对「帧树走查→文本解析→字体选择→图集出字→quad 发射」。
2. **②自适应文本真测接线扩到其余带自适应文本帧的屏**（现 `text_measurer=None` 走 `default_text_extent_ui` 估测）。
3. **③清「Options 文本测量器 `'static` 句柄持装配期定标（拉伸后估测按 1000）」沿留**（`menu-sp-cancel-resize-follow-20261204.md` 未决）。

## 开工核

- 基点：`HEAD = origin/main = 4b94aef2`（2026-12-05 `git fetch` 后核对一致）；工作树他窗在途件（`script_runtime/`、`world_runtime/`、`render/entity_render.rs` 等 UANIM-W／BOOLEXPR-W 面）全程不碰不入提交。
- 目标二进制：`D:/Game/Warcraft III-1.27/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（与 AGENTS 钉值一致）。
- 语料：`War3Patch.mpq` `UI\FrameDef\Glue\OptionsMenu.fdf` 27,371 B sha256 `9fbd1b7013d0d33b22989cdf89034b7361bdae08dcffb584a062cefd9d27fe85`（与 E-0315 锚一致；本窗 `w3cli mpq extract` 复取）。
- 哨兵：`python -I scripts/window_stage.py sentinel --fix` → `SENTINEL: clean (index == HEAD tree)`。
- 模板记忆 `war3rs-window-common-prompt` 本机不存在——按派工档「本机替代句」（同 UANIM-W）以 AGENTS.md／`docs/COLLABORATION.md`／`evidence/README.md`／`docs/EVIDENCE.md`「登记格式」＋本机记忆为公共纪律，不停工。
- 第 105 轮读数工场 `.local/options-fix-20261204/` 不在本机——本窗工场重建于 `.local/menu-text-20261205/`。
- 共享主目录 `crates/` 在写码中途被他窗在途件挡编译（`world_runtime/boolexpr` 模块未解析、`TriggerHost::set_eval_kinds`）——验证全部改在隔离树 `.local/menu-text-20261205/tree/`（`git archive 4b94aef2`＋本窗文件＋testdata Junction；target 复用主目录 `target/`）。
- 红集对账基线：GATE-V 记录 `gate-v-20261204.md`（基点 `70213a2f`，全量 365 块 3923/1，唯一红＝`menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand` part#13）。

## 证据 ID／依赖（全部在库，零新 job）

| 面 | 证据 | 本窗用途 |
| --- | --- | --- |
| 自适应文本宽高 | E-0315 事实①（`CTextFrame::sub[6/7]`）、契约 C1 | ②③ 真测语义（宽＝不折行单行宽、高＝行数×行高） |
| 下拉框 | E-0315 事实④、契约 C4（标题＝选中项文本；`AddItem` 首项回写标题） | ① 标题文字内容规则 |
| 标题文字帧垂直对齐 | 在库 raw `evidence/raw/out-20261111062446-e102b-fire-fn-y48k.json`（`FUN_6f0b37d0` CPopupMenu ctor）＋`out-20261113045249-e0224b-fontslot-writers-tj2a.json`（`FUN_6f0aa2b0`＝`rt+0x21c` 写＋脏 `+0x224`）；消费期零桥直读复核 `0x6f0b38c0..0x6f0b38cf` | ① 标题文字帧 `JustV=1`（MIDDLE）由 ctor 代码置位——e0315 摘要未记 |
| 标题取字帧 | 在库 raw `out-20261112061407-job-ym37.json`（`FUN_6f0b2470`＝`return [ECX+0x1e4]`，CTextButtonFrame 文字帧 getter）、`out-20261112074045-e109c-textset-8r5i.json`（`FUN_6f0aa130` SetText）、`out-20261112015556-e0169c-callers-zb6n.json`（`FUN_6f0b41a0` SelectItem） | ① 标题文字＝`SetText(标题按钮->文字帧, 菜单项文本)`，域 B `0x100` 未置时 |
| 字体父链 | E-0275②／E-0224②（`FUN_6f0999d0`：自身 `+0x34>0` 直取，否则沿 `+0x20` 父链上行；FRAME 型 `FrameFont`→`def+0x8c`→`FUN_6f09cea0`→`rt+0x34`）；e0294（字体链）；e0236（装载期写方） | ① 标题 TEXT 子帧自身无字体声明⇒取父 TEXTBUTTON 的 `FrameFont "MasterFont",0.011`（写码中补勘，见定因表「字体选择」行勘正） |
| 双对名效 | E-0275 事实⑥（`FontShadowOffset`→整段文本原点位移；`FontJustificationOffset`→阴影拷贝位移） | ① 标题模板的 `FontJustificationOffset 0.01 0.0` 无阴影声明 ⇒ 对主文字零位移，不消费 |
| 同源真测 | E-0315 消费注记二（R105）、e0150/e0224/e0236 勘误段 | ② 接线形＝`render::text_extent_of` 无余量，余量 `TEXT_WRAP_SLACK_PX` 只进折行预算 |
| 布局镜像 | R100/R101（发射镜像 `TextLayoutMirror` 已接真测） | ② 走查侧补齐同源 |
| 顶行名宽 | E-0331 ④（`FUN_6f17fb90` 真字形串宽） | ② `MapInfoPane` 顶行 `w_name` 接真测 |

## ①定因（确定性读数，逐站）

语料结构（`OptionsMenu.fdf`／`StandardTemplates.fdf` 实读，存 `.local/menu-text-20261205/fdf/`）：

- 下拉框标题＝`Frame "GLUETEXTBUTTON" "PopupMenuTitle" INHERITS WITHCHILDREN "StandardPopupMenuTitleTemplate"`；模板＝TEXTBUTTON 声明 `FrameFont "MasterFont",0.011,""`＋`FontFlags "FIXEDSIZE"`，子 `Frame "TEXT" "PopupMenuTitleText" INHERITS "StandardPopupMenuTitleTextTemplate"`（仅 `FontJustificationOffset 0.01 0.0`＋`FontFlags "FIXEDSIZE"`，**无 `FrameFont`、无 `Text`**——文字由运行期 `SetText` 回写，字号走父链）。
- 编辑框＝`Frame "GLUEEDITBOX" "GamePortEditBox" INHERITS WITHCHILDREN "StandardEditBoxTemplate"`（`Height 0.04`、`EditBorderSize 0.009`、`EditCursorColor`、背板）；FDF 内**无 TEXT 子帧**——原版文字帧 `CEditBox+0x254` 由代码建。

| 站 | 下拉框标题 | 编辑框 |
| --- | --- | --- |
| 帧树走查 | 标题按钮 `PopupMenuTitle` 矩形可解（`ChatSupportMenu` 下 [112.00,458.50,289.50,483.50]）；子 TEXT 帧在树内、可见，走查侧无矩形（无布局输入），发射镜像给父矩形（SetAllPoints 填满下拉框，E-0315④） | `GamePortEditBox` 帧在树内、可见、矩形可解 [116.88,401.50,196.88,441.50] |
| 文本解析 | **断点一**：出字器 `text_params` 只读编译期 `node.text`（空）→ `None` → `frames_skipped`；运行期文本在 `PopupMenuState::title_text()`，原 `OptionsWidgetsState::dynamic_text_overrides()` 虽产出覆写表但**全库零消费方** | **断点**：无文字帧；`EditBoxState.text` 无出字承载 |
| 字体选择 | **断点二**（定因中途勘正）：子 TEXT 帧自身无 `FrameFont`，旧出字器只读自身声明⇒落缺省字号；原版经 `FUN_6f0999d0` 父链取 TEXTBUTTON 的 0.011 | 未到 |
| 图集出字／quad 发射 | 未到（文本为空即跳过）；两断点修后到达：每标题 quad 数＝所选文本字形数（见 T 表） | 未到 |

- **下拉框标题＝产品接线缺面**（文字规则、取字帧、对齐、字体父链均在库）→ 本窗落码。
- **编辑框文字＝证据面断点**：文字帧 `+0x254` 的构造侧赋值未取证（E-0108 未决③「EditBox 子件组 `+0x254..+0x270` 构造侧赋值」仍开；`CEditBox` ctor `FUN_6f0ae290` 全库无体——raw/summaries 仅作 callee 提及）。在库已知：`UpdateTextInset FUN_6f0ae8e0` 全体（raw `out-20261114141732-hudbd-g-final-9hdn.json`：容器 `+0x250` TOPLEFT 偏 `(+0x224+0x220, −0x220)`、BOTTOMRIGHT 偏 `(−0x220, +0x228+0x220)`〔IME 未激活〕、文字帧 `+0x254` LEFT←容器 LEFT 偏 0）；槽66 `FUN_6f0b0a70`（raw `out-20261111084901-e108d-popupedit-yqlf.json`：`SetText(+0x254, [+0x1e8])`、经 `FUN_6f0999b0/6f0999d0` 取字体柄/帧高——即字体走文字帧自身 `+0x30/+0x34` 或父链）。**未知＝ctor 是否给 `+0x254` 置字号/对齐/色**（未决①）。→ 停下登记，转取证窗。

## 确定性读数（离屏探针 `tmp_probe_r106`，host 800×600、ui_scale 1000、隔离树 fontraster 门；探针已删，输出留 `.local/menu-text-20261205/probe-out-post.txt`）

**A. 字体波及面（语料实读）**：`OptionsMenu.fdf`＋`StandardTemplates.fdf` 文本族帧 299 个，其中无自有字体声明 70 个，这 70 个**带非空静态 `Text` 的 0 个**⇒「父链一跳」对静态文本零波及；同形另有屏 6/7 的 `CampaignPopupMenuTitleTextTemplate`（运行期文本未接，见未决⑦）。

**A′. 全 Glue 语料静态普查**（`.local/menu-text-20261205/fdf_census.py`，生效链 war3＋War3xLocal 共 86 档、模板名 1779；近似解析，仅作波及面界定）：Glue 屏树 TEXT 帧 1790、无自有字体 136、其中带非空静态 `Text` **0**；按钮下无自有字体 TEXT 帧 134——全为下拉标题文字模板（`StandardPopupMenuTitleTextTemplate`／`BattleNetPopupMenuTitleTextTemplate`／`CampaignPopupMenuTitleTextTemplate`），带非空静态 `Text` **0** ⇒ 父链一跳只波及运行期文本的下拉标题，对全部屏的静态文本零波及。

**B. 接线前基线（估测叠层 vs 真测叠层，逐屏差帧数）**：屏 1:1、2:0、3:25、4:1、5:1、6:2、7:3、8:5、9:3、10:1、11:0、12:10、13:1、14:1、15:24（合计 93）。产品路径**建叠层的屏集**＝{3,5,6,8,9,10,11,13,14}（`runtime.rs` `widget_overlay`：屏 3/8/11 专支＋`active_list` 六列表屏 5/6/9/10/13/14）；屏 1/2/4/7/12/15 产品不建叠层（走查侧＝非自适应缺省估测、发射侧＝镜像真测），不在「同族同源接线」范围（未决⑧）。

**P. 接线后（估测叠层 vs 产品叠层，同一探针）**：产品叠层与真测叠层逐屏同值——屏 3:25（第 105 轮既有对齐读数，本窗前后同为 25 行：滑条 [58,345]、标签右缘缩至真测宽等）、8:5、11:0、5:1、6:2、9:3、10:1、13:1、14:1。逐帧（左缘 x0 与 y 全不变，仅右缘 x1 左移）：

| 屏 | 帧 | 估测 [x0,y0,x1,y1] | 产品 [x0,y0,x1,y1] | Δx1 |
| --- | --- | --- | --- | --- |
| 8 | `CustomCreateInfo` | [26.25,504.38,162.10,517.38] | [26.25,504.38,351.25,517.38] | +189.15 |
| 8 | `CustomCreateTitle` | [26.25,487.50,191.25,502.50] | [26.25,487.50,116.25,502.50] | −75.00 |
| 8 | `GameListLabel` | [26.25,148.00,104.90,161.00] | [26.25,148.00,65.25,161.00] | −39.65 |
| 8 | `PlayerNameLabel` | [26.25,74.00,104.90,87.00] | [26.25,74.00,78.25,87.00] | −26.65 |
| 8 | `GameListTitle` | [26.25,39.00,183.00,54.00] | [26.25,39.00,101.25,54.00] | −81.75 |
| 5 | `GameSettingsLabel` | [20.62,31.25,127.87,46.25] | [20.62,31.25,80.62,46.25] | −47.25 |
| 6 | `DifficultyTitle` | [26.25,360.00,158.25,375.00] | [26.25,360.00,71.25,375.00] | −87.00 |
| 6 | `CustomCampaignTitle` | [26.25,39.00,150.00,54.00] | [26.25,39.00,101.25,54.00] | −48.75 |
| 9 | `MapListLabel`／`GameSpeedLabel` | [26.25,129.50,140.65,142.50]／[26.25,70.25,140.65,83.25] | 右缘 91.25 | −49.40 |
| 9 | `GameSettingsTitle` | [26.25,39.00,191.25,54.00] | [26.25,39.00,116.25,54.00] | −75.00 |
| 10 | `LocalMultiplayerLoadTitle` | [26.25,39.00,249.00,54.00] | [26.25,39.00,146.25,54.00] | −102.75 |
| 13 | `ViewReplayTitle` | [26.25,39.00,117.00,54.00] | [26.25,39.00,86.25,54.00] | −30.75 |
| 14 | `LoadSavedGameTitle` | [26.25,39.00,257.25,54.00] | [26.25,39.00,146.25,54.00] | −111.00 |

无容器帧位移（`GameListContainer`／`MapInfoPaneContainer` 等矩形不变），未见与原版转录相抵的位移。注：屏 8 `CustomCreateInfo` 走查矩形真测宽 325px（25 字形×13px 步进；R101 产物墨迹 x30–336 即此串的单行发射）——R101 起发射侧已是真测，本窗补的是走查侧。

**S. LAN 子屏内部（`inst.rects` 估测叠层 vs 真测叠层，初态）**：`lan_join` ListBoxWar3/MapInfoPane/AdvancedOptionsDisplay、`lan_create_extras` MapListBox/MapInfoPane、`lan_chatroom` TeamSetup/MapInfoPane/AdvancedOptionsDisplay 共 8 件差帧数全 0。

**T. 下拉框标题出字（产品叠层发射，`emit_screen_text_quads_with_state`）**：接线前每标题 `base_quads=0`；接线后：

| tab | 发射帧数 前→后 | quad 数 前→后 | 标题（文本／quad／墨盒／行格心 vs 矩形心） |
| --- | --- | --- | --- |
| 0 | 21→22 | 212→215 | `ChatSupportMenu`「默认的」3／[112.00,463.50,144.00,475.50]／469.50 vs 471.00 |
| 1 | 19→28 | 162→180 | `ResolutionMenu`「800x600x32」10／[156.50,159.25,215.50,169.25]／164.25 vs 164.75；`TextureQualityMenu`「中」1／[157.50,276.00,166.50,287.00]；`SpellFilterMenu`「高」1；`ModelDetailMenu`「低」1；`AnimQualityMenu`／`ParticlesMenu`／`LightsMenu`「中」各 1；`ShadowsMenu`／`OcclusionMenu`「开」各 1（九框全出字） |
| 2 | 19→20 | 142→159 | `ProviderMenu`「Miles Emulated 3D」17／[137.00,359.00,239.00,370.00]／364.50 vs 365.50 |

墨盒＝11px 行格落 25px 标题矩形内居中（MIDDLE 锚：行格心＝矩形心；quad 盒因字形 bearing 上移 1px）。

**W. MapInfoPane 顶行（屏 9，非回退快照，`(2)BootyBay`）**：`w_name` 估测 78.65 → 真测 77.00 px；`MapNameValue` 走查矩形估测 [85.99,11.37,164.64,11.375]（退化，高≈0——估测路径只读静态 `Text` 空）→ 真测 [86.81,4.875,163.81,17.875]（高 13）；`MaxPlayersIcon` [64.74,2.00,83.49,20.75] → [65.56,2.00,84.31,20.75]（顶行随名宽整体右移 0.825px，图标尺寸/间距不变）；`AuthIcon` 两路皆无矩形。按 E-0331④（名宽＝`FUN_6f17fb90` 真字形宽）登记，不调参（未决⑨）。

## 实现范围（纯消费，零新常数）

1. **运行期文本覆写通道（①断点一）**：`render/frameui/widgets.rs`——`RuntimeText { text, valign }`／`RuntimeTextMap`（帧句柄→覆写），`WidgetRenderOverlay::adaptive(measurer)` 构造；`render/atlas.rs`——`emit_screen_text_quads_with_state(.., runtime_text)`（原 `emit_screen_text_quads`＝`&[], None` 委托形，既有锚不破），`TextLayoutMirror` 持 `runtime_text`，测量与出字同取覆写文本；`render/atlas/emit.rs`——`text_params_runtime`。
2. **父链字体一跳（①断点二）**：`emit::has_own_font`／`emit::button_frame_font`／`TextLayoutMirror::inherited_frame_font`——节点无自有 `FrameFont`/`FontHeight` 时取父 TEXTBUTTON/GLUETEXTBUTTON 的 `FrameFont`（E-0275②/E-0224② 父链语义的最小消费面；通用多跳父链与屏缺省档见未决⑤）。文本源选择单点：运行期覆写在场即顶替编译期 `Node.text`；两者皆无或为空＝估测回退（`text_extent_of` 与发射镜像测量闭包同口径，旧读数逐值不变）。
3. **Options 标题接线**：`menuflow/options_widgets.rs`——删零消费的 `dynamic_text_overrides`，新增 `popup_title_runtime_text`（`pm.title_text()`→标题按钮 TEXT 子帧，`valign=Middle`；空串跳过；编辑框不入表）＋`popup_title_text_frame`；`menuflow/runtime.rs` 发射站换 `emit_screen_text_quads_with_state`。
4. **共享真测句柄（③）**：新模块 `menuflow/text_measurer.rs`——`TextMeasurerHandle`（`&'static TextSizeFn`，自 `options_widgets` 迁出）＋`SharedTextMeasurer`（fontraster 门：`Rc<Cell<f32>>` 存 ui_scale，`scale_tracked_text_extent_measurer` 每次调用读当前定标；装配期泄漏一次）；`MenuRuntime::refresh` 在 `ui_scale_of(host)` 后 `set_ui_scale`——随 `resize_host` 重建定标，不引入估测常数。
5. **逐屏接线（②）**：`menuflow/assemble.rs`（装配期一次建句柄，分发给 Options／六列表状态 `ml/cc/vr/ls/lmc/lml`／三 LAN 状态 `lj/ex/cr`——注意须在 `LanSubScreens::build` 之后赋值，`build` 新建结构会冲掉早赋值，探针实证屏 8/11 一度差帧 0）；`menuflow/lan.rs`（6 处叠层站＋`lan_subscreen_measurer` 屏→状态路由）；`lan/subscreen.rs`（`LanSubScreens.text_measurer`，删 `adaptive_overlay`）；`lan/mapinfo_pane.rs`（`sync_map_info_pane_with(.., measurer)`：`w_name` 有测量器＝真测、无＝旧估测逐值不变；`overlay_with_icons(icons, measurer)`）；`menuflow/maplist.rs`（`SkirmishMapListState.text_measurer`、`find_container_rect_with`／`container_rect`）；`menuflow/runtime.rs`／`mouse.rs`（子屏叠层、确认框叠层、对话框叠层、LAN 动态发射回退叠层全部改持共享句柄）。
6. **测试**：新套件 `crates/war3/tests/menu_text_emission_e0315.rs`（T1 标题覆写表定址：11 项、TEXT 子帧、Middle、按钮自身与编辑框不入表；T2 构造器；fontraster 门内 T3 标题出字＝`text_markup_quads_e0224_anchored` 逐向量＋父按钮字体、9 框、帧数 +9；T4 MIDDLE 锚位移 `(H−行高)/2`；T5 共享句柄随 ui_scale 逐位等于 `text_extent_of`、静态句柄换档后失真；T6 LAN/列表屏持共享句柄与读数锚（`GameListLabel` 估测 78.65/真测 39.00、`GameSettingsLabel` 真测 60.0、容器矩形不变）；T7 MapInfoPane 顶行同源（估测路径＝旧值、真测路径＝帧矩形宽、图标相等、估测复跑幂等）；T8 空文本口径沿留（带文本帧清空文本后 `text_extent_of`＝`default_text_extent_ui` 估测、覆写空串＝零字形且出字帧数减一、非空覆写按覆写文本出字〔每字形 quad 数含模板阴影等固定项〕））。

红线遵守：不改「选项页入场是否显示 tab 面板」默认；`e0307` part#13 钉值未动；`runtime.rs`（3475 行）／`menuflow.rs`／`window.rs` 只落接线行，新逻辑在 `text_measurer.rs` 与既有子模块；`world_runtime/`、`script_runtime/`、`render/entity_render.rs`、`render/model3d/`、`render/anima*` 零触碰。

## 验证结果（隔离树＋本窗文件；**定向口径——全量未跑（多窗口令 2026-12-05，`07ec75a9`）**）

落盘日志 `.local/menu-text-20261205/final-*.log`＋同名 `.exit`（退出码另写，不接管道）：

| 项 | 读数 |
| --- | --- |
| `cargo check -p war3`（默认／`--features "render fontraster win32"`） | rc=0／rc=0 |
| `cargo check --workspace --all-targets`（默认）／`-p war3 --all-targets --features …` | rc=0／rc=0（12:10–12:12 跑完，早于令文入库 12:15；此后不再跑整树面） |
| 定向套件 `fontraster` 门：`menu_text_emission_e0315`／`font_cellplace_e0150`／`menu_options_widgets_e0315`／`font_chain_e0236`／`font_atlas_e0224`／`font_cjk_atlas_e0275`／`menu_lan_subscreen_e0331`／`menu_maplist_e0316`／`menu_maplist_ui_e0317`／`evidence_index_format` | **10 套件 84/0/0**（新套件 8/8） |
| 定向套件默认门（同 10 套件） | **60/0/0**（新套件 T1–T2 2/2；字体门内用例在默认门为零例） |
| lib 单元过滤（`menuflow`／`render::atlas`／`render::frameui`／`glue::mapinfo`／`glue::evtrt`），`fontraster`／默认 | **89/0**／**88/0** |
| rustfmt（单文件 `--edition 2021`；mod 声明文件 `lan.rs`／`atlas.rs` 以剥 `mod` 行的临时副本代查，`menuflow.rs`／`render/mod.rs` 只落声明行未喂） | 本窗 hunk 全过；`mouse.rs`／`runtime.rs`／`assemble.rs` 余差＝HEAD 既有未格式化行（基线同形，不代扫） |
| 行尾 | 触及文件盘面各自纯 LF／纯 CRLF 无混排；入库走 window_stage 行尾守卫（EVIDENCE／TRACKS 走 BLOBFILE） |
| `./war3rs.ps1 build`（release） | **EXIT=0**（12:18:45→12:20:14）——令文入库时已在队列中的一步，跑完即止 |
| `./war3rs.ps1 test`／`cargo test --workspace --no-fail-fast` | **未取得读数**：`test` 12:20:14 启动、用户令到达后约 12:24 终止；`--no-fail-fast` 未启动 |

- 定向口径零红。过程中一条环境红如实记录：11:40 前后 lib 过滤（默认门）`menuflow::lan_net::tests::host_advertise_and_client_discover_join_chat_over_loopback` 连红 4/4——本机用户自启的 `war3.exe`（PID 23776，11:27:23 由 `siyou_client.exe` 启动，`D:\Game\Warcraft III-1.26\war3.exe`）占 `127.0.0.1:6112`：测试房主绑 `0.0.0.0:6112`、客机连 `127.0.0.1:6112` 被更具体的原版监听接走（同二进制 11:37 一跑为绿＝双绑定下投递不确定）；该进程退出后终版两配置同测试均绿。未改测试，`lan_net.rs` 零触碰。

## 操作纪律偏差（如实记录）

- 2026-12-05 11:36:20–11:36:38 左右，本窗用改动前包（`dist/menu-preview` 4b7ef8a9 版）取离屏基线帧时，自写驱动的 5ms 轮询抢到产品的 18×18 辅助窗并移走，**真正的 800×600 主窗口未被移出屏幕，在屏上停留约 15–20 秒**（主菜单屏、未切屏），随后驱动崩掉并收掉进程。原因＝把原 0.1s 轮询定位改紧后漏加「客户域 800×600」筛窗条件。已当场向用户报告；驱动重写为「巡视线程覆盖本进程全部顶层窗口＋在屏超 0.1s 即杀进程＋累计暴露超限即杀＋不抢焦点启动」。
- 2026-12-05 约 12:36（新包 LAN 基线帧首次尝试，落在 12:35:21–12:36:31 之间）：他窗 cargo 争用下产品主窗口在屏超过当时的杀进程阈值 0.1 s，巡视线程按设计杀掉本进程——主窗口在屏闪现约 0.1–0.2 秒（启动当轮、尚未开始点击，即主菜单/加载屏；当时未加暴露计时，下界＝阈值 0.1 s）。处置：杀阈值放宽到 0.5 s、加累计暴露计量（在屏采样超 200 次即杀）与逐窗暴露时长输出后重跑；此后各跑巡视读数见产物读数节。
- 同期本机有用户自启的 `war3.exe`（PID 23776，`D:\Game\Warcraft III-1.26\war3.exe`，11:27:23 由 `siyou_client.exe` 启动）在运行——非本窗启动，本窗未触碰；其占 `127.0.0.1:6112` 致 lib 回环网测试红（见验证结果）。

## 产物读数（出包后补记；2026-12-05 补）

**包**：`dist/menu-preview/menu_preview.exe` sha256 `968ca8ee13573470dcb22edb2021b10b1c72a88319b3846147ede43e7fc5ec12`（10,497,536 B；`manifest.txt` source-commit `02ddab12f30c71a6a8aa24cde6a1a223fe5448ae`，features `render, fontraster, win32`）；隔离树 `war3rs.ps1 package-milestone` 双跑 `result=match`（首跑 1m50s、二跑 0.37s），隔离树 dist／`target/release`／manifest／发布 `dist` 四方哈希一致。基线＝改动前 `dist/menu-preview`（4b7ef8a9 版，sha256 `5318c4f5247eae726b278ead9e4ff86f2c980d703c919061152668eb30108f07`，备份 `.local/menu-text-20261205/base/`）。

**方法**：自写离屏驱动 `drive_text.py`（仅 menu_preview 自产程序，零 War3.exe；窗口模式＋巡视线程把本进程全部顶层窗口钉在 (-30000,-30000)＋不抢焦点启动）按同一脚本点击，PrintWindow 取稳态帧；像素读数＝确定性逐矩形差（阈值 16，base→new 与同包双跑各一组，两包各跑两轮 base-r1/r2、new-r1/r2）；结构读数＝产品自身 `WAR3_DUMP_QUADS` quad 导出逐帧块多重集对拍（`quadcmp.py`／`quadphase.py`）＋像素差按「UI quad 覆盖区内／外」分账（`coverdiff.py`）。原始输出 `.local/menu-text-20261205/{readings-final.txt,coverdiff.txt,coverdiff-options.txt,quadcmp-base-r2-new-r2.txt,quadphase-options-r2.txt}`。

**①Options 下拉框标题（墨迹>0 成立）**——base→new 标题矩形内变化像素（r1 对／r2 对）：

| 帧 | 变化 px | 新包墨盒（客户区 px，800×600） |
| --- | --- | --- |
| ChatSupportMenu「默认的」 | 152／152 | (113,464)–(143,474) |
| ResolutionMenu「800x600x32」 | 290／292 | (156,159)–(214,168) |
| ModelDetailMenu／AnimQualityMenu／TextureQualityMenu／ParticlesMenu／LightsMenu／ShadowsMenu／OcclusionMenu／SpellFilterMenu | 62／55／43／51／52／59／45／72（两轮同值） | 各 1 字形，如 (158,197)–(166,206) |
| ProviderMenu「Miles Emulated 3D」 | 309／309 | (137,359)–(238,369) |

- 同包双跑（base-r1 vs base-r2）11 个标题矩形内变化像素**全 0** ⇒ 上述变化全部来自新增标题文字；墨盒与探针 T 读数逐框吻合、行格心＝标题矩形心。
- 结构对拍（屏 3 全部 29 个帧块按序配对，base-r2 vs new-r2）：每块差异**仅为新增标题字形 quad**——入场/游戏性 tab 每块 +3、视频 tab 每块 +18（分辨率 10 字形＋其余 8 框各 1）、声音 tab 每块 +17；除版本号数字 quad 的逐轮切换外**无任何既有 quad 被移除／移位／改色**。
- 像素分账（base-r2→new-r2，整屏＝覆盖区内＋覆盖区外）：入场 1954＝240＋1714、游戏性 tab 1064＝262＋802、视频 tab 1466＝716＋750、声音 tab 1225＝320＋905。覆盖区内＝标题矩形（152／714／310）＋版本号数字切换（y586–596）＋零星 2–10 px（同包双跑 tab1 覆盖区内 133＝版本数字 122＋零星 11，同类）；覆盖区外＝背景精灵层动画相位与 FPS 文字（同包双跑 688–1710 px）。new-options r1 在屏 3 有 5 次 `FPS: 1` 读数（卡顿），故该跑视频/声音 tab 整屏差 2.4–2.5 万 px 为过渡态，一律取 r2 对。

**编辑框 `GamePortEditBox`（矩形 (117,402)–(197,442)）**：base→new 变化 **0 px**（两轮同值；内框墨迹 40/40 不变）——文字未出，符合定因＝证据洞（未决①）。

**②自适应文本真测接线（LAN 屏 8/9/10，接线前后矩形差表）**：

| 帧 | 标签矩形内变化 px（base-r1→new／base-r2→new-r2） | 覆盖区内变化 px（r2 对） | 覆盖区外变化 px（r2 对） | 终帧 quad 多重集 |
| --- | --- | --- | --- | --- |
| 屏 8 `LocalMultiplayerJoin` | CustomCreateTitle 3/2、CustomCreateInfo 2/2、GameListTitle 5/2、GameListLabel 0/0、PlayerNameLabel 0/0 | 8 | 352 | 265/265 逐项相同 |
| 屏 9 `LocalMultiplayerCreate` | GameSpeedLabel 3/2、GameSettingsTitle 1/1、MapListLabel 0/0 | 116 | 638 | 319/319 逐项相同 |
| 屏 10 `LocalMultiplayerLoad` | LocalMultiplayerLoadTitle 5/2 | 69 | 8608 | 67/67 逐项相同 |

- 标签墨迹像素数两包相等（GameListLabel 88/88、PlayerNameLabel 192/192、MapListLabel 166/166、GameSettingsTitle 409–411、GameListTitle 348–349、CustomCreateTitle 405–413、CustomCreateInfo 780–788、LocalMultiplayerLoadTitle 590–595）⇒ 既有文字发射像素不因走查侧改真测而变（R101 起发射侧已是镜像真测）。
- **整屏差不可作信号（工场结论）**：屏 8/9/10 的 UI quad 只覆盖 480000 px 的 3.7%／5.4%／0.9%，其余是全屏背景精灵层（`GlueSpriteLayerBackground_V1`＝`MainMenu3D_exp.mdx`，持续动画）——整屏差的 93–99% 落在覆盖区外＝背景动画相位；相位随跑间帧率变（base-r1 以 75 fps 跑；base-r2 在屏 10 期间读到 `FPS: 18` 卡顿、该屏只出 350 帧；new 两跑稳定 60 fps、439/440 帧）。同包双跑：new 319–1221 px、base 1586–14121 px；base→new 360–9018 px。覆盖区内残余 8–140 px 全在 y586–596＝版本号数字 quad 的逐轮切换（同包双跑同样有 51–130 px）。**接线前后 LAN 屏既有 UI quad 逐项不动**，无与原版转录相抵的位移可登记。

**巡视／暴露读数**：带计时的三跑主窗口在屏时长 10.1 ms（new-lan）／12.0 ms（base-lan-r2）／15.7 ms（new-lan-r2，创建当轮即移出；18×18 辅助窗 0 ms）；较早五跑（base-options／new-options／base-options-r2／new-options-r2／base-lan）在计时加入前跑，巡视未报超限（当时阈值 0.1 s，即主窗口在屏 <0.1 s），未单独计时。

## 未决项（登记，不猜）

| # | 未决 | 处置 |
| --- | --- | --- |
| ① | **编辑框文字帧 `CEditBox+0x254` 出字规则未取证**——所需输入输出：体＝ctor `FUN_6f0ae290`（工厂 `EDITBOX[10]=0x6f08e830`；对象 `0x274`B；`CEditBox.h:0xa8`），要答：(a) `+0x254` 文字帧的字号/字体柄写方——ctor 内有无对它调 `FUN_6f09cea0`（字号）/`FUN_6f09ce60`（SetFont，E-0236② 34 站无帧方法带 caller）或直写 `+0x34/+0x30`，缺省则走屏字体下行传播（`FUN_6f09b8e0`）取 `CScreenFrame` 默认档；(b) `+0x254` 的 `JustV/JustH`（ctor 内 `FUN_6f0aa2b0`×4／有无 `FUN_6f0a9fc0`）与主色（`FUN_6f0aa210`×2 的目标帧）；(c) `+0x250` 容器的 ctor 侧锚/尺寸与类；(d) `FUN_6f0bd8a0`×4 各站的目标帧/槽/相对帧/偏移。消费期零桥直读线索（**未登记，仅供取证窗定位**，`.local/menu-text-20261205/ctor-6f0ae290.asm`）：ctor 调用面＝`6f0a9560`×5／`6f0aa2b0`×4／`6f0a93e0`×4／`6f0aa210`×2／`6f0aa130`×2／`6f0bd8a0`×4／`6f0ae8e0`／`6f0b0a70`，无 `6f09ce60`／`6f09cea0`／`6f0a9fc0` | 转取证窗；闭后写码窗接 `EditBoxState.text` 出字（产品侧通道＝本窗运行期文本覆写面 `RuntimeTextMap`，接线点已备） |
| ② | 展开下拉菜单项文字（`CMenu` 逐项）未发射——项帧类、项内文字帧对齐/内缩未取证（E-0315④ 仅记 `CMenu::Layout` 几何） | 登记归取证窗（不在本窗①点名范围） |
| ③ | 编辑框光标 x 现为 `prefix_chars×8.0` 估测常数；原版＝`FUN_6f17fb90` 测前缀宽重锚（E-0315⑤）——同受未决①字体未知阻塞 | 随未决①闭后接真测 |
| ④ | 标题 `JustV=1` 读自在库 raw＋消费期零桥直读（`0x6f0b38c0..0x6f0b38cf`：`mov ecx,[esi+0x1e4]; push 1; call 0x6f0b2470; mov ecx,eax; call 0x6f0aa2b0`），e0315 事实④ 未载 | 请取证窗在 e0315 增补登记 |
| ⑤ | **字体父链只消费了一跳**：产品仅「无自有字体→取父 TEXTBUTTON 的 `FrameFont`」；原版 `FUN_6f0999d0` 是到屏缺省档的递归父链；另 CTextButtonFrame ctor `FUN_6f0b2010` 对内建文字帧写 `inner+0x30 |= inner+0x34 | 2`（哨兵语义未登记，内帧父指针挂接未逐句）。屏 6/7 `CampaignPopupMenuTitleTextTemplate` 同形（TEXT 子帧无字体）但运行期文本未接 | 归取证窗登记 ctor 哨兵＋父链全句；写码窗按登记扩为通用父链并接战役下拉标题 |
| ⑥ | `fit_game_creator_text`（E-0331 Q11 `FUN_6f2a2540`）仍用估测：标签宽「6 宽字符 × 0.013」与逐字符步进未取真测——原版逐码点步进内环 `0x6f0db5c0` 未展开 | 登记归取证窗；闭后接真测回调（句柄已备） |
| ⑦ | 屏 6/7 战役下拉标题文字（`CampaignPopupMenuTitleTextTemplate`）未出字——与①同通道，但两屏产品不建叠层（见⑧） | 随⑤闭后接线 |
| ⑧ | 屏 1/4/7/12/15 产品路径不建 `WidgetRenderOverlay`（走查侧＝非自适应缺省估测、发射侧＝镜像真测）——是否改自适应走查＋真测不在「同族同源接线」范围；B 表读数备查（1:1、4:1、7:3、12:10、15:24） | 归各屏消费窗按证据定 |
| ⑨ | MapInfoPane 顶行随真测名宽整体右移 0.825px（W 表）——按 E-0331④ 契约落码，原版转录侧无顶行逐像素读数可对 | 只登记不调参；他机原版侧读数时一并核 |
