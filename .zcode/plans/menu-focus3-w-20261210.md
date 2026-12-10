# MENU-FOCUS3-W 任务记录（菜单线纯消费写码窗，2026-12-10/11，台账 R178）

## 目标

R177（MENU-FOCUS2-W，2c0cccc9）沿留移交两件消费落码：①屏 8 LMJoin 空白失焦粗模型改舞步形（`handle_mouse_press_xy` 尾支）；②TabFocusDefault 初始激活写站接线（增补八④移交＝产品 enter 链按「Default=环序置顶」语义对合）。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 对账结论

- 证据面（查库命中即引，全部在档）：`docs/evidence/e0325.md` 增补八事实㉙（TabFocus 四 token 真通道定谳：Default→apply 尾 `FUN_6f09cd80` 环首搬移〔站 0x6f092b1e〕＝「默认」＝环序置顶，callers 恰 3；Current→`FUN_6f09cca0(帧,1,0,0)`〔站 0x6f092b34〕→写站 `0x6f09cce7`＝真初始激活写站；FDF 语料普查 Default 34 处/24 档全走环首搬移、Current 0 处恒闭）＋`evidence/summaries/e0325j-refocus-defocus-ev.txt`（18,490 B／105 PASS）＋`docs/evidence/e0244.md` ④（槽14 基座门舞步 `FUN_6f09cca0`；屏根 CSimpleFrame 槽14 `0x6f0b9b50` rect 自测无舞步／CScreenFrame thunk 尾跳 fire＝空白处零焦点写本据）＋增补六事实㉓（域B bit7 置位站普查恰三类＝CSlider/CScrollBar ctor/屏 11 ChatTextArea slot55；普查三类外全部控件槽43 试接接受＝屏类无关静态链）＋e0325.md:309 增补一语料（GameChatroom `SLASHCHATBOX` `ChatEditBox`＝`TabFocusDefault; TabFocusNext "StartGameButton"`）＋E-0125 LM_JOIN_CASES（屏 8 case5＝「焦点音频（FUN_6f09cca0）」＝舞步函数屏侧旁证）。
- 移交面未被消费核毕：lan.rs 尾支 `set_focused(false)` 在 2c0cccc9 后原样在场（R177 明记不在其屏域）；enter 链五处 `set_focused(true)`（屏 8 ctor/load_from_prefs、屏 11 ctor/open_hosted/enter_joined）无 TabFocus 注记＝未接线。
- 基准身份：`testdata/WarcraftIIIFrozenThrone/War3.exe` `487622df…5e0f2`／`Game.dll` `e04d1716…0c3a` certutil 实跑一致；哨兵 clean。

## 证据契约（语料机械解析＝新增钉值来源）

四 LAN FDF 经库内 `fdf::parse` 机械解析（原始文件解析＝证据源，非 REA、非实现输出）：War3Patch.mpq 三件＋War3xLocal.mpq GameChatroom，逐档唯一 `TabFocusDefault` 宿主帧（与 e0325j E1 attribution x1/x1/x1/x1 对合）：

| 档（MPQ） | Default 帧（机械解析） | 产品 enter 焦点落点 | 对合 |
|---|---|---|---|
| LocalMultiplayerJoin.fdf（War3Patch） | `LocalMultiplayerJoin/GameListPanel/PlayerNameEditBox` | `player_name`（ctor/load_from_prefs） | 对合（声明帧即编辑框） |
| LocalMultiplayerCreate.fdf（War3Patch） | `LocalMultiplayerCreate/PlayBackdrop/PlayButton` | 无编辑框焦点面 | 一致承载（零 enter 焦点写） |
| LocalMultiplayerLoad.fdf（War3Patch） | `LocalMultiplayerLoad/OKBackdrop/OKButton` | 无编辑框焦点面 | 一致承载（零 enter 焦点写） |
| GameChatroom.fdf（War3xLocal） | `GameChatroom/ChatEditBox` | `chat_input`（ctor/open_hosted/enter_joined） | 对合（＝增补一语料行） |

引擎语义注记：Default 只定环序置顶（D2f）；引擎初始焦点写链＝屏侧装配/广播→槽3 激活臂→`FUN_6f09cca0` 写站 `0x6f09cce7`（D6b）——屏侧广播落点＝运行期域沿留（增补八沿留5），产品按 Default 声明帧等价承载；TabFocusCurrent 语料 0 处＝实例化直取通道恒闭。

## 实现范围

1. **屏 8 空白失焦舞步形**（`lan.rs` `LanJoinState::handle_mouse_press_xy`）：非命中支撤销 `set_focused(false)`＝零焦点写（E-0244④ 屏根链注记）；PlayerNameEditBox 命中支＋GameListContainer 命中支舞步注记升级（接受支/移交支；GameListContainer 行为零改动＝容器带整域粗承载，行级/背板舞步分工沿留）；`handle_mouse_press` doc「点击外部仅更新聚焦态」→「零焦点写」。
2. **consume_click 屏 8 支**（`mouse.rs`）：cur==8 新支＝Create/Load/Join/Cancel 四钮命中焦点移交→`player_name` 失焦（相位近似注记同屏 3/4＝槽14 按下舞步以 click 配对承载；drag-out＝按下即移交对合；空白处 HIT-MISS 提前返回不在本支；GameListContainer 移交支在 lan 层先行消费不落本链）；feed_button 头注补屏 8 推广句。
3. **TabFocusDefault enter 链接线**（`lan.rs` 五处注记，行为零改动）：屏 8 ctor/load_from_prefs、屏 11 ctor/open_hosted/enter_joined `set_focused(true)` 落点＝各屏 Default 声明帧＝对合承载注记（含 D6b 写链与沿留声明）；屏 9/10＝声明帧为按钮＝产品零 enter 焦点写＝一致承载（结构面：两屏态无 focused 编辑框字段）。

## 套件（新 lib 测试模 `menuflow/mouse/focus3_tests.rs`，menu_focus3_e0325 面，8 测）

- T0 证据身份钉：e0325j 摘要 18,490 B/105 PASS＋D2f/D2g/D2h/E1 计数（34 处/24 档、0 处）＋消费接线口径行＋四 FDF attribution 行＋e0325.md 事实㉙四锚＋SLASHCHATBOX 语料行＋e0244.md 屏根链锚。
- T1–T3 语料机械钉：四 LAN FDF Default 帧名（上表值）＋skip-with-reason 语料缺失门。
- T4 屏 8 空白处零焦点写：入屏焦点就位→键入 abc→空白 feed_button→焦点保持＋文本保持→Backspace 臂照常。
- T5 GameListContainer 命中→失焦（命中点容器带下部推点＋编辑框重叠域避开断言）。
- T6 CancelButton 命中 drag-out 释放→失焦＋屏不切（consume_click 屏 8 支承载可见面）。
- T7 enter 链对合：屏 8 装配即焦点就位＋屏 11 三入口焦点就位＋屏 9/10 结构面注记。

既有断言证据改写一处＝`lan.rs` e2e_t7「键入后空白处失焦→泵 2 s 停摆 (false,false)」段改「零焦点写＝焦点保持⇒闪烁照常推进」（单调时间线逐半周期 11.25/11.5/12.0；后续回点段时间戳 13.25/13.5→12.25/12.5 同步）＝R177 window.rs T5b/T6 先例。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- `focus3_tests` **8/8**（首跑 7/8：T0 一红＝D2g 锚串误抄校档版本「，K5e 既档」〔该句只在 e0325.md 不在摘要〕→按摘要字节改正后全绿）。
- lib `menuflow::` 默认档 **115/115**（115−本窗 8＝107＝R177 默认档基数；fontraster 档 /tmp 复制通道 **121/121**＝R177 读 113＋8，账面吻合）。
- 外部十套件默认档 **79/79**；lmcreate/chat_hist 与 R177 差值＝fontraster 门测，fontraster 档补跑 **7/7＋13/13**⇒十套件 fontraster 口径 **81/81**＝e0315 6/6、teamsetup_e0321 6/6、subscreen_e0331 19/19、lmcreate 7/7、chat_hist 13/13、lan 8/8、lan_ingame 5/5、input_scrollbar 4/4、scrollbar_e0325h 6/6、scrollbar_ev12 7/7。
- `cargo check -p war3 --features render,fontraster --lib --bin menu_preview` **EXIT=0**（27 告警全 HEAD 既有；lan.rs:53 unused import＝HEAD 既有〔非 xy 形仅测试体消费〕）。班中一次共享 target 竞态瞬态 BUILD-FAIL，复跑即清（AI-REDRESS-W 先例）。
- 触及三件 rustfmt 幂等：focus3_tests 6 hunk 归一后 `--check` 全绿；lan.rs/mouse.rs 本就幂等零 diff。
- 行尾守恒：lan.rs/mouse.rs 纯 CRLF 守恒（2745/1086），focus3_tests 纯 LF（518），台账纯 LF，任务记录纯 LF。
- e2e_t7 改写班中修正实录：首版改写按「2.0 s＝两整周期＝显相」算相位→红（泵内相位推进为单翻机制，实测 (true,false,0.0)）→改单调时间线逐半周期断言（不依赖多翻折算）后全绿。

## 未决项／沿留移交

- 屏 9/10 Default 帧（PlayButton/OKButton）环首置顶后的屏侧激活广播落点＝运行期域沿留（增补八沿留5 同域）。
- GameListContainer 容器带内行级/背板舞步分工（列表项命中点无单源布点函数＝R177 移交原样沿留）。
- 屏 3 下拉展开态菜单项点击焦点面（R177 移交取证窗，原样）；改派路查得帧身份（R177 移交，原样）。
- TabFocusNext/TabFocusPush 运行期 Tab 环导航消费（D1 族面在档；产品 Tab 臂 `uidispatch::tab_focus_gate` 接线归下一刀）。

## 文件域与纪律

触及四件：`crates/war3/src/menuflow/lan.rs`、`crates/war3/src/menuflow/mouse.rs`、新件 `crates/war3/src/menuflow/mouse/focus3_tests.rs`、台账 `.zcode/plans/menu-parity-ledger.md`（R178 节）＋本任务记录。零 render/、零 world_runtime/tick/ai（GAME-TICK-W 与 ai 系他窗在途）、零 camstate/font/soundinfo、零 evidence/ 证据档（零 raw 零 parsers）、零 dist/.local 出包面、零 menu_resolution_*、零两份 loadchain-accept 任务记录；他窗在途件（editbox.rs/ai 三件/tick_exec 系/e0061/e0064/e0294/e0313q/e0323 系 job/menu-lobby-textx）零触碰零卷入。EVIDENCE.md/TRACKS.md/tr-glue.md 不在本窗文件域（索引 token 与轨道行归收班窗，R168/R174/R177 先例）。
