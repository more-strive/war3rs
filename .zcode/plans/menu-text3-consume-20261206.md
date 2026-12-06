# M-TEXT-3 消费刀任务记录（2026-12-06，断电接手窗）

- **任务**：E-0334 增补契约 C10–C12 纯消费写码（菜单线）。权威面＝`docs/evidence/e0334.md`「增补（M-TEXT-EV2）」A/C/D 节全式＋增补契约；验收向量＝`evidence/summaries/e0334b-menu-text-ev2-emu.txt`（sha256 `49021dcecf870251ca0edb01c52df16e3d06d6bad4766ebd056a4c83fb303d80`，探针 133/133）B/C/D/E 节＋原 `e0334-menu-text-fonts-emu.txt` F7 行回归。零 REA job、零 War3.exe、零新取证。
- **接手背景**：前任同任务书窗（2026-12-06 02:45 开工）03:54 断电中断，会话不可恢复；盘上在途件全部保留复用（不从头发做），逐段按任务书重核。断电前最后一次长验证结果未留存——**验证一律本窗重跑**，不引用断电前数字。
- **证据依赖**：E-0334（本档＋增补）、E-0108（CEditBox／槽 66）、E-0224／E-0236（度量——增补 D 节逐位复核）、E-0315④、E-0244 事实③④（槽 15 路由——查库命中即引）；上游消费 M-TEXT-2（ccf5be0c，R109）与 M-CARET-W（e4eac14d，R108）既有承载只衔接不重做。

## 接手核对表（盘上在途件 vs 任务书 A/B/C，逐段）

| 段 | 件 | 状态 | 核对结论 |
| --- | --- | --- | --- |
| A（C10 槽 66 滚动） | `render/frameui/editbox_scroll_e0334b.rs`（新，257 行） | **已落** | 状态机全式＋V1–V13 对拍模型逐式转录（含 ±0.0 位级、15 字保留带、第三分支两态、`clamp_scroll` asm 钳形＋退化支登记、GetRect 门、槽 8 实参、选区端锚）；算术逐 V 手算复核与摘要 got/want 一致 |
| A | `render/frameui/editbox.rs`（改） | **已落** | 旧「正文不裁切不滚动」承载替换：`resolve_editbox_scroll_shift_px`＋`editbox_main_text_quads` 滚动平移＋容器裁切＋`editbox_caret_quads_scrolled`；`floor_char_boundary` 承载注记在档；旗标 0x3008 单行不折行保持 |
| A | `menuflow/options_widgets.rs`（屏 3 接线） | **已落** | `EditBoxTextOverlay.scroll` 承载（ctor 缺省种子＝工程承载近似注记）；持久槽缺口登记（editbox.rs 模块注记） |
| A | `menuflow/runtime.rs`（屏 8/11 直发站＋屏 3 光标站） | **已落一半** | 屏 8/11 主文字改走 `editbox_main_text_quads` 同一承载（deferred 收集后并入）；**缺口＝屏 8/11 光标滚动平移**：位移解析读 `w.editbox_text`（局域网屏不设＝恒 0），主文字承载驱动非零时与光标失配——本窗补齐（见「本窗增量」） |
| A | `menuflow/lan.rs` 接线 | **未动** | 任务书点名接线点；本窗补（同上） |
| B（C11 悬停高亮） | `render/frameui/listbox_highlight_e0334b.rs`（新，171 行） | **已落** | 项 slot66 全链纯核（域B 0x100 粘滞门→惰性子件→`+0x170`→色选变值才写→显隐＋禁用位 2∧域B 0x10 例外）＋ARGB 打包 |
| B | `walk.rs`／`widgets.rs`／`options_widgets.rs`（悬停 quad 改接） | **已落** | `hover_color`→`highlight_child_color`（子件色通道）；色 0 不画 quad（语料两色恒 0）；可见高亮沿 `+0x1f8` 文字色通道（C5 不变）；被改旧行为逐处注明依据；apply[15] 两色属性承载缺席＝沿留登记 |
| C（C12 真字体适配） | `render/frameui/glyph_real_e0334b.rs`（新，154 行） | **已落** | 度量链 E1–E4 全式（a4/a8/b0/b4/sc）＋字形条目生成站存储转录＋`RealGlyphTable` 显式输入适配器；`font/raster.rs` 供给现状盘点属实（`GlyphEntry::width`＝bitmap.width＝+0x28 同源；原宽/kern 原始值通道不产出＝显式输入，不猜值） |
| C | 既有合成表 `KERN_PAIR_TABLE_E0234` | **未动**（符合要求） | E1–E4／F7 向量参照不删不改 |
| 套件 | `tests/menu_text3_e0334.rs`（新，748 行） | **已落** | T1 摘要 sha256 身份钉（LF 归一）／T2 V1–V13 位级／T3 C11 8 站＋门序＋显隐例外结构断言／T4 E1–E4＋生成站／T5 适配器×F7 回归；patch_tests.py（4 处解析器修）与 patch_tests2.py（3 处）**均已应用**（盘面逐处比对确认），预期值全部机械解析自摘要 |
| 增补 B/E/F 节 | 随段衔接 | **部分落** | 未决9（光标帧旗标 0x3008）→editbox.rs 注记（旗标承载 0 不改，登记）；未决7（槽 15 路由 E-0244）→**`glue/widgets.rs caret_click` 补注未做**（该文件不在本窗文件面——登记，见未决表）；未决①⑥⑧⑨/B 节→纯登记（消费注记逐条写明） |

前任写错处：未发现与证据不符的落码（算术逐 V 复核＋套件预期值机械解析链完整）。工作区 `.local/mtext3-20261206/tree/` 基点 `2b2f28a2` 落后现 HEAD 五笔（均他窗件）——**隔离树本窗自 `7d58a267` 重建**，不复用旧树。

## 本窗增量（接手后新落）

1. **屏 8/11 光标滚动平移补齐**（A 段缺口）：`WidgetRenderOverlay` 增 `editbox_scroll: Option<EditBoxTextOverlay>` 携出面字段；`lan.rs` 两处 `build_render_overlay`（屏 8 `PlayerNameEditBox`／屏 11 `ChatEditBox`）以新 helper `editbox_text_overlay_scroll` 装载（与直发站同状态同容器同测宽源）；`runtime.rs` 走查光标站位移解析优先读 `editbox_scroll`、回读 `editbox_text`（屏 3）、缺席 0——主文字（直发站）与光标（走查站）同一承载同一测宽源，C10「光标随滚动平移」全接线。当前产品正文全文适配视口 ⇒ 行为不变（工程承载近似注记沿 editbox.rs）。
2. 验证重跑（隔离树 `7d58a267`＋本窗文件）：见「验证结果」。

## 未决项（登记，不投 job、不猜值）

1. **槽 66 持久态槽位**（`+0x22c`/`+0x168..+0x17c` 对应产品字段未建）：接线每帧 ctor 缺省种子重算＝工程承载近似，迟滞臂（左支 15 字保留带／第三分支保持）不可复现；当前产品编辑框正文全文适配视口（scroll≡0）行为不变——持久槽归后续窗（editbox.rs 模块注记在档）。
2. **`glue/widgets.rs caret_click` 槽 15 路由条件补注**（摘要 F 节 E-0244 事实③④：三级链捕获/接管者/活动控件＋点击门＝事件+0x14 钮掩码==this+0x1dc∧域B bit1==0）：该文件不在本窗文件面，登记归后续窗一句注。
3. **选区端 `+0x214/+0x218` 写方**（粘贴体 `FUN_6f0b0770` 写站 0x6f0b09b6/e9）：产品无选区承载——纯核＋接线点登记，不造行为（任务书口径）。
4. **apply[15] 两色属性承载**（LISTBOXITEM `+0x240/+0x244` 定义色块 def+0x1fc..+0x208×255 打包；属性名未取证）：产品 FDF 读站缺席＝沿留；语料两色恒 0（第二 ctor 清零站 0x6f0ac8b7/c1、四独立 setter 全档零引用死体）＝现承载色源恒 0 的证据面。
5. **C12 产品字体源接线**：取整宽可接（`GlyphEntry::width` 同源）而原宽 `+0x34`（FT 换算体 `FUN_6f0e2b10` 出参面）与 kern 驱动级原始值（`FUN_6f7c1ac0` 分派）产品通道不产出 ⇒ 按「逐字形像素宽与字距原值齐备才接」口径落显式输入适配器＋登记所需输入输出（`RealGlyphTable.entries`/`kern_units`）；所需＝栅格通道增原宽 f32 出参与 face 级 kern 原值查询（字体单位），齐备后即接。
6. **未决9 光标帧旗标承载**：出字旗标 0 不改（单 `'|'` 字形两旗标族无差——editbox.rs 注记）；未决⑧ FontFlags 名表（0x200=HIGHLIGHTONMOUSEOVER／0x400 无名）纯登记。

## 实现范围

- 新：`render/frameui/editbox_scroll_e0334b.rs`／`listbox_highlight_e0334b.rs`／`glyph_real_e0334b.rs`；`tests/menu_text3_e0334.rs`。
- 改：`render/frameui.rs`（声明行）、`render/frameui/editbox.rs`／`widgets.rs`／`walk.rs`、`menuflow/options_widgets.rs`／`runtime.rs`（接线行）、`menuflow/lan.rs`（本窗增量 1）。
- 不碰（沿任务书）：game_hud/**、hudframes/**、bin/game_client/session_hud.rs；world_runtime/unit_anim/**、render/model3d*、render/world_scene*、render/frame3d.rs、render/entity_render.rs、bin/game_client/{windowed,frame_run,headless}.rs（UANIM-3 接手窗在途，只读）；glue/mousehit.rs、game_input/**；render/selection_circle*、render/team_colors*、render/unit_shadow*；script_runtime/**、world_runtime/boolexpr/**；evidence/**（探针与摘要只读复跑）；既有套件零锚改（核对确认前任亦零改）。

## 账目

- e0334.md 文末追加「消费注记二（M-TEXT-3）」（M-TEXT-2 消费注记与增补节原文零改动；C10–C12 逐条落点／沿留／被改旧行为／接线点＋增补 B/E/F 节「已随段消费／只登记」逐条清单）。
- **收班账目补丁（编排窗核账转来）**：台账第 113 轮「验证（定向口径）」条末句原写「隔离树基 `7d58a267`」——把开工基误作验证基（同条数字是收班追基后终跑，任务记录本节与主提交说明均写明终跑基＝`6dc6d35c`）；单独一笔 docs 账目提交改该句为「隔离树基 `6dc6d35c`（收班追基；开工基 `7d58a267`）」，其余一字不动（HEAD blob 重建 PATH=BLOBFILE，只此一句替换；`evidence_index_format` 隔离树复跑 5/5）。
- EVIDENCE.md E-0334 行开发列（PATH=BLOBFILE，HEAD blob＋仅本行增量；盘面他窗在途底稿不动）；TRACKS.md TR-GLUE／TR-FONT 前沿句＋台账末节索引菜单行 112→113（同 BLOBFILE）；台账第 113 轮节（HEAD blob 重建——盘面 R108/R109 边界一枚游离空行〔他窗未提交底稿〕未随本窗入库）；README 菜单线无指向本刀的现成句未动（「下一刀」句仍指第 112 轮包目测回执，登记）。

## 验证结果

- **隔离树**：基点 `7d58a267`（开工 HEAD，`git archive` 整树重建——前任树基 `2b2f28a2` 落后五笔且断电，弃用）＋本窗文件叠加（`sync2.py`；testdata Junction 绝对路径；独立 target 复用前任目录）。**收班追基**：班中途 UANIM-3 接手窗落库 `6dc6d35c`（E-0336 ①–④，触 unit_anim/**＋EVIDENCE E-0336 行＋TRACKS 对局行——与本窗文件零重叠），按先例整树重建于 `6dc6d35c` 并全套重跑（下述数字＝追基后终跑）；EVIDENCE/TRACKS/台账三 blob 同步自新 HEAD 重建。收班 `evidence_index_format` 5/5（新 EVIDENCE 行 blob 叠树实跑）。
- **cargo check**：`-p war3 --all-targets` 两档（默认／`--features fontraster`）零错误（追基基点终跑；主目录混树另跑过两轮用于文件归因——唯一 error 在 UANIM-3 接手窗当时的在途测试 `battle_unit_anim_integrate_e0332`，非本窗件，其收班提交已自修）。
- **定向套件**（`cargo test -p war3 --test <名>` 逐个；fmt 后终跑数字）：
  - 新套件 `menu_text3_e0334` **17/17 两档**（T1 摘要 sha256 身份钉／T2 V1–V13 位级／T3 C11 8 站＋门序＋显隐例外／T4 E1–E4＋生成站／T5 适配器×F7 回归）。
  - 默认档 9 套件：`menu_text_e0334` 13、`menu_options_widgets_e0315` 6、`menu_lan_subscreen_e0331` 19、`menu_lan_ingame_e0325` 5、`menu_maplist_ui_e0317` 5、`menu_skirmish_deep_e0321` 4、`menu_sp_pages_e0320` 4、`popup_dispatch_e0246` 4、`frameui_slotquad_e0222` 2 —— 计 62 过 0 红。
  - `fontraster` 档 13 套件：`menu_editbox_caret_e0315` 9、`menu_text_emission_e0315` 8、`menu_lan_e0325` 8、`font_cellplace_e0150` 7、`font_atlas_e0224` 11、`font_emit_e0224` 21、`font_markup_e0111` 13、`font_kern_e0234` 10、`font_shadow_e0234` 4、`font_cjk_atlas_e0275` 3、`fontraster_e0150` 6、`fontraster_e0217` 4、`game_client_menu` 13 —— 计 117 过 0 红。
  - 点名清单 8 套件 `fontraster` 档复跑（`menu_options_widgets_e0315`/`menu_lan_subscreen_e0331`/`menu_lan_ingame_e0325`/`menu_maplist_ui_e0317`/`menu_skirmish_deep_e0321`/`menu_sp_pages_e0320`/`popup_dispatch_e0246`/`frameui_slotquad_e0222`）全过——任务书点名清单逐项两档勾对完毕，grep 补全差集（`menu_lan_ingame_e0325`/`menu_maplist_ui_e0317`/`menu_skirmish_deep_e0321`/`menu_sp_pages_e0320`/`game_client_menu`/`fontraster_e0150`/`fontraster_e0217`/`font_atlas_e0224` 等）已并入上述。
- **rustfmt 与行尾**：触及 11 文件单文件 `rustfmt --edition 2021`；字节级核行尾——`runtime.rs`（CRLF 检出形）被 rustfmt 翻 LF 后按守卫复原 CRLF（3682 CRLF／0 裸 LF），`frameui.rs`/`walk.rs` CRLF 保持，其余 LF 保持；fmt 为内容保持变换，fmt 后全部定向套件与两档 check 重跑仍全绿。
- **全量未跑（多窗口令 2026-12-05）**——本节验证结果＝定向口径实际输出。
