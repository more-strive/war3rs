# 菜单文字面消费刀（M-TEXT-2，2026-12-05/06）——e0334 C1–C9 消费（M-CARET-W 已落 C3 除外）

## 目标

消费 docs/evidence/e0334.md「落码契约」C1–C9 与「验收向量」，扣除 M-CARET-W（提交 e4eac14d，菜单台账第 108 轮）已落的光标面（C3 及 C1／C6 在屏 8／11 的取值）：

- A 段（C1／C4）：编辑框出字面——屏 3 GamePortEditBox 正文出字；带 EditTextFrame 的三件走 TEXT 子帧通道映射；options_widgets.rs 属性名 EditTextInset→EditTextOffset（勘误候选 6）。
- B 段（C2）：EDITBOX 八属性写站与 FUN_6f0b0500 六帧同写、字号变更广播、FrameFont 位 ⇒ 柄落编辑框自身（向量 5／6）；先查产品已落哪几条——缺的补、与证据不符的按证据改并逐处注明。
- C 段（C5）：展开菜单项＝CListBoxItem（项帧自身即文字帧）；AddItem 位置规则；MenuFontHeight／MenuTextHighlightColor 打包；项矩形＝E-0315④ CMenu::Layout。
- D 段（C6）：字体父链全句——四分支、柄链与高链独立、缺省档槽 0＝FRIZQT__.TTF @ 0.012、cjk 旗标由 LANGID 判别；E-0334 未决③不猜，沿现产品前提并注释写明。
- E 段（C7）：CTextButtonFrame 内建文字帧习语——ctor [内帧+0xc] |= [内帧+0x10]|2；命中测试对 +0xc 位 1 的帧跳过自身。
- F 段（C8／C9）：逐码点适配 fit(串,h,max_w)->(count,used_w) 与测宽环式；先读 fit_game_creator_text／fit_text_ellipsis 现实现逐式对照——不符按证据改并注明，相符只补向量与字节门。
- R1（CPopupMenu ctor 标题按钮内建文字帧 JustV=1）只登记不入码。

## 证据 ID（查库先行；本刀零 REA job、零 War3.exe）

- 主契据：E-0334（docs/evidence/e0334.md 全文：事实①–⑧、契约 C1–C9＋R1、验收向量表、勘误候选六条、未决九条）。摘要 evidence/summaries/e0334-menu-text-fonts-emu.txt（sha256 5f116e85…，343/343 真字节全等）、探针 evidence/parsers/probe_e0334_menu_text_fonts_emu.py（读码模型逐式＝运算次序权威；可复跑未改）。
- 上游只引不重取：E-0108／E-0315、E-0224（事实③⑤与未决 b 后半被 e0334 勘误候选 2／3 精化，以 e0334 为准）、E-0222、E-0331 Q11、E-0275②、E-0111、E-0217／E-0234（KERN_PAIR_TABLE_E0234 偏置表单源复用）、E-0236⑤、E-0096／E-0105（SLOT_EFFECTIVE_SCALE／locale_flag 既有单源）。

## M-CARET-W 未决点名归本刀（menu-editbox-caret-20261205.md）

1. 槽 66 选区滚动算术——在库无逐体证据：不造行为，只登记所需输入输出（正文不裁切不滚动承载保持；消费注记已登记）。
2. 屏 3 GamePortEditBox 正文未出字——**已落**（editbox_text 叠层通道）。
5. options_widgets.rs 读 EditTextInset 应为 EditTextOffset——**已改**（勘误候选 6）。
10. 正文出字面——**已落**（屏 3；屏 8/11 既有站保持）。

## 实现范围（落点）

- **F 段**：新模块 `crates/war3/src/render/frameui/fit_e0334.rs`（C8/C9 引擎域纯核）：`flag_remap`／`scale_s`／`viewport_xy`／`parse_token`／`format_tokens`／`pair_step`／`nonprop_step`／`fit_loop`／`measure_loop`／`fit_ui`／`measure_ui`＋预算式 x87 扩展精度有理数精确仿真（`round_sig`/`round_norm`/`budget_of`——64 位有效数最近偶数，自适应定标逐位长除）。`GlyphTable` trait＝真字体适配接缝。frameui.rs 注册。
- **D 段**：`font/chain.rs`（任务书披露后动）增高链：`FrameHeightFacet`／`FontHeightSelection`／`resolve_font_height` 四分支／`handle_px_height_to_ui`／`default_slot_height`；柄链 `resolve_font_selection` 不动（两链独立）；未决③前提注记在档。
- **B 段**：`glue/widgets.rs`——`EditBoxState.text_height`＋`set_text_height`（变值才写）；`PopupMenuState.item_font_height`/`highlight_argb`＋`add_item_at`（n≥−1→n＋1、n≤−2→尾插；add_item=−2 语义保持）＋`ListBoxItemFace`/`listbox_item_face`。
- **A 段**：`menuflow/options_widgets.rs`——EditTextOffset 改名＋C2 FDF 读站（EditMaxChars/EditText/EditTextHeight 先读、slot55(5) 后施）＋CMenu 读站（MenuFontHeight/MenuTextHighlightColor 打包 A<<24|R<<16|G<<8|B/MenuItem 第三值 n）＋`editbox_text_overlay`（屏 3 正文：字号＝EditTextHeight>0 取之否则 0.012、色＝EditTextColor 缺省白、面板可见门）；`menuflow/runtime.rs` 主文字出字接线（光标之后＝主文字压光标）；C4 映射纯核 `editbox_text_frame_face` 落 `render/frameui/widgets.rs`（三件 EditTextFrame 屏未实现——接线点登记）。
- **E 段**：`render/frameui/widgets.rs`——`FRAME_FLAG_HIT_SKIP`／`text_button_inner_flags_idiom`／`inner_text_frame_hit_skippable`；`EditBoxTextOverlay` 结构＋`OpenPopupOverlay.hover_color`（walk.rs 悬停色撤硬编码 [0.22,0.36,0.62,0.55] 改接 +0x204 证据值）。
- **A 段出字函数**：`render/frameui/editbox.rs` `editbox_main_text_quads`。
- **文档注记**：`glue/lansession/lmjoin_sel_e0331.rs`／`menuflow/lan/lmjoin_summary.rs` 档注更新（C8 闭合、接线点＝真字体三元组适配器；`FUN_6f2a2300` 与 `FUN_6f0cf4f0` 两函数体辨析——前者 E-0331 自证「|r 不在此列」维持不动）。
- **新套件**：`crates/war3/tests/menu_text_e0334.rs`（13 测）。

## 验证（定向口径——全量未跑，多窗口令 2026-12-05）

- **新套件 `menu_text_e0334`**（预期值全部机械解析自 evidence/summaries/e0334-menu-text-fonts-emu.txt 与探针源夹具，零手抄预期）：
  - T1 `Game.dll` 哈希＋字节门 25 处（AddItem 位置规则／CPopupMenu R1 站／内帧习语 15 字节／命中测试位门／F 节静态 18＋2 门）；
  - T2–T8：F1 旗标重映射 15／F2 截断 10／F3 半元取整 8／F5 解析器 19＋色出参 2／F6 格式化 6／F7 对步进 9＋CJK 3／F8 等宽 7＋F8c／F9 适配环 27 行〔18 默认＋4 CJK＋1 位图指针 0＋4 F9c〕位级／F10 测宽环 11＋F10c 2 位级／F11 包装体 3＋7 位级＋预算式定向＋视口；
  - T9 C6 高链四分支＋`FUN_6f17fb40` 位级锚（17/600×0.6）＋缺省档 0x3C449BA6＋LANGID 集合；T10 C5 位置规则＋项字面＋0xFFFCD211 打包；T11 C2 真语料站（border 0.009/inset 0/max_chars 5/text_height 0＋11 菜单高亮 0xFFFCD211＋项字号未设）；T12 C7 习语；T13 C4 语料模板通道（MasterFont/0.015/白/FIXEDSIZE/JustV 0/JustH 强制 0）。
  - **结果 13/13**（先红后绿；开发中修：round_sig 移位溢出与长除位序、色对偏移首对弃用、Token::Reset 载荷）。
- **同域定向回归**（任务书清单逐项勾对＋触及域 grep 取全；隔离树 `git archive HEAD`〔开工基 8d5d77ab，中途 INPUT-EV2 落库后其 blob 不含 crates/ 面，不需换基重验——纯文档提交〕＋本窗文件＋独立 target，testdata junction）：`menu_editbox_caret_e0315`／`menu_lan_e0325`／`menu_lan_ingame_e0325`／`menu_lan_subscreen_e0331`／`menu_options_widgets_e0315`／`menu_text_emission_e0315`／`font_cellplace_e0150`／`font_chain_e0236`／`font_kern_e0234`／`font_emit_e0224`／`frameui_e0216`／`frameui_slotquad_e0222`／`glue_controls_e0108`＋新套件——**默认档 14 套件 120 过 0 败**；`--features fontraster` 档 15 套件（＋`fontraster_e0217` 4）**139 过 0 败**（套件名逐一对账见 `.local/mtext2-20261205/reg_default.log`／`reg_fontraster.log`）。
- **`cargo check -p war3 --all-targets`**：默认档、`--features fontraster` 档均零错误（隔离树）。
- **rustfmt**：触及 11 文件逐个 `rustfmt --edition 2021`；fmt 后新套件＋caret 套件复跑 21/21 绿。
- **evidence_index_format**：EVIDENCE.md 行改后跑（随账目提交前执行）。
- 全量 `./war3rs.ps1 test`／`build` 与 `cargo test --workspace` 未跑（多窗口令 2026-12-05，AGENTS.md／CLAUDE.md；开工与收班前 `git log` 已核）。

## 未决项（沿留，不猜）

1. 真字体 `(取整宽,原宽,kern)` 三元组适配器——`GlyphProvider` 只出单 advance，`GlyphTable` trait 为接缝（E-0334 未决④⑤生成侧与 kern 包装带真体沿留）；`fit_text_ellipsis`/`fit_game_creator_text` 的 advance 估测保持外层承载近似（档注已更新）。
2. E-0334 未决③：屏根帧是否自设字体未取证——C6 分支 4 前提注记在 chain.rs 档注（现产品按根帧柄/字号皆 0 承载）。
3. E-0334 未决②：项内逐项内缩写方未取证——不入码，`listbox_item_face` 注记登记。
4. 展开菜单项文本发射无承载屏（`OpenPopupOverlay` 只有几何）——接线点登记于 e0334.md 消费注记；悬停色已接证据值（quad 形态＝工程承载，高亮绘制站未取证注记在 walk.rs）。
5. 槽 66 选区滚动算术（M-CARET-W 未决 1）——在库无逐体证据：正文不裁切不滚动承载保持，所需输入输出已在 e0334.md 消费注记登记。
6. `FUN_6f0b0350` 调用站／`FUN_6f099ac0` 调用方（未决⑦）、格式化旗标 0x200/0x400 源名（未决⑧）、外层 `FUN_6f2a2540` 后续（未决 9）——沿 E-0334 未决表不扩证。
7. 屏 8/11 主文字仍走 LAN 动态文字站（M-CARET-W 承载，与屏 3 叠层通道并存）——统一归后续接线窗（不构成本刀证据分歧）。

## 账目

- e0334.md「消费注记」节回填（C1–C9 逐条落点／沿留／勘误处置／接线点登记）✅
- 菜单台账 `.zcode/plans/menu-parity-ledger.md` 第 109 轮节 ✅
- TRACKS.md：TR-GLUE／TR-FONT 前沿句＋台账末节索引菜单行（blob 外科，HEAD 基＋仅本窗六处替换）✅
- EVIDENCE.md：E-0334 行开发列（blob 外科；≤45 字纪律）✅
- 本任务记录 ✅

## 提交与提交后自纠

- **代码＋账目首笔 `ccf5be0cb636`**（17 文件：12 码件＋e0334.md 消费注记＋菜单台账 R109 节＋TRACKS/EVIDENCE blob 外科＋本任务记录；`git show --stat` 回读对账恰为本刀清单，他窗行零回退——EVIDENCE E-0333 行、对局台账 R107 节保全 grep 确认）。
- **过程两笔拒收与自纠**：①首跑提交脚本 print 输出在 GBK 控制台崩（`python -I` 忽略 PYTHONIOENCODING 的已知坑）——输出改落文件；同跑窗口 HUD-EV2 落库顶走 HEAD（a9e3daa7→3466dde8），blob 从新 HEAD 重建（六锚点在新基重断言恰 1）后重提。②`menuflow/runtime.rs` 被 eol 守卫拒（HEAD blob＝CRLF、盘面被 rustfmt 转 LF——「CRLF 文件按既有行尾写」纪律踩坑）——盘面字节级转回 CRLF 后过。
- **提交树自洽**：验证基 8d5d77ab 与提交父间三笔（3c8a86f4/a9e3daa7/3466dde8）`git diff 8d5d77ab..ccf5be0c~1 -- crates/` 为空＝纯文档——提交 crates 内容＝隔离树验证态，无需换基重验。
- **共享档四份全走 HEAD-blob 重建 `PATH=BLOBFILE`**（工作树他窗在途件零卷入；SKIP-WORKTREE-SYNC 回执正常，盘面保留本窗形）。
- 中间产物与验证日志：`.local/mtext2-20261205/`（reg_default.log／reg_fontraster.log／commit 脚本与 blob 构造件；隔离树收尾先 `rmdir testdata` 摘 junction 再删树——见收尾清理段）。

