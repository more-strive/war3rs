# MENU-FOCUS4-W 任务记录（菜单线纯消费小刀窗，2026-12-11，台账 R181）

## 目标

消费 MENU-EV15（R180，`31966084`）E-0325 增补九定谳面两件：

1. **①改派路焦点落点建模**＝事实㉞（查得帧＝焦点环链上从起点沿链步进的第一个 `(+0xb0)&3==0` 帧〔Tab 序号环序；查不得→绕环一周回起点即弃 ret 0 自拒〕，非 TabFocusNext 串边即时解析）→ 屏 3（options_widgets.rs Slider/CheckBox/Popup 命中支）与屏 8/11 同构支焦点落点按定谳建模；判定「blur_editbox_for_control_click 失焦方向」承载与「环上下一可激活帧」语义等价性，等价→注释/契约升级＋套件向量，不等价→按证据窄修。
2. **②勘正候选两件核转**＝「0x203 双击」措辞（E-0244/E-0335/e0325i 归属窗裁；本窗只核产品侧注释同误并勘正）＋e0325j 实参序勘正（摘要哈希锚定件不改字节，产品侧引用处对齐）。

R177 移交「焦点落点未建模」清账；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 开工对账

- 读 AGENTS.md／docs/PROJECT.md／docs/EVIDENCE.md／docs/TRACKS.md（索引）／docs/tracks/tr-glue.md／docs/CONVENTIONS.md／docs/COLLABORATION.md。
- 基准身份动前 certutil 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；`window_stage.py sentinel --fix`＝clean。
- 证据：`docs/evidence/e0325.md` 增补九（事实㉚–㉞＋勘正候选①②＋沿留1–5）＋`evidence/summaries/e0325k-tabchain-popup-ev.txt`（10,969 B，sha256 `b4325677…5892`，68 PASS）＋台账 R177/R178/R179/R180 节实读。R177/R178/R179 消费注记核未消费本面（R179 tab_handover 消费止于增补八；增补九零产品引用＝grep 零命中 `6f09bdb0` 于 menuflow）。
- 台账号位：末节实读 R180 ⇒ 本窗认领 **R181**（无撞号）。
- 他窗在途件核对（git status）：cornerseq.rs/maplist.rs（外部窗）、camstate.rs/glue campaign 系（CAMPAIGN-W）、lightning 系（SPLAT-STRIP-W4）、.zcode/plans 三未跟踪（外部窗任务记录）——零触碰零卷入。

## 对账结论与证据契约（①判定）

- **机制面（事实㉞＋摘要 E1–E11）**：槽43 试接域B bit7 阻断→改派路＝`[ebp+8]` 分流 9d50/9cb0 环走查→查得→`cca0(查得,1,[ebp+8],[ebp+0xc])`（0x6f0bef26）→自拒 ret 0；**查不得→ret 0＝零焦点写**；查得→cca0 移交（E-0061 试接过门→写 9d98＋旧焦点 `+0xb0` 失焦）。「自拒」＝候选槽43 拒（恒 ret 0），非「零焦点写」总称——旧 lan.rs 标签「改派路自拒＝点击文本区不清焦」系机制误读。
- **等价性判定**：查得臂落点身份取决于 TABFOCUSNODE 环成员资格与逐帧 `+0xb0` 低位态＝增补九沿留2/4 **运行期展布域（静态不可定谳）** ⇒ 行为翻转（blur↔保持）无证据支撑＝不写猜测。两类承载按各自臂对合保留：
  - 屏 3 Slider「blur」＝**查得支对合**：屏 3 串环全按钮（语料机械钉＝OptionsMenu 恰 6 对全按钮闭环）⇒ 查得支落点域为按钮＝产品无按钮焦点面（R179 登记不可承载域）⇒ 可见面等价于编辑框失焦。
  - 屏 11 ChatTextArea/屏 8 滚动条钮「不清焦」＝**查不得臂对合**：ChatTextArea/ScrollBar 非串边域成员（T11 语料钉）；查得与否沿留。
  - 两支之界＝沿留2/4 运行期展布＝未决登记（移交取证/运行期窗）。
- **事实㉜ 消费**（同批定谳）：Tab 键触发链全链闭合＝编辑框槽21 `0x6f0af7b0` 对 0x203 尾段 ret 0（不处理）⇒落主臂 0x203 分支→`FUN_6f09bdb0`→环步进→`FUN_6f09cca0`；Tab 臂体内零查名零串读＝串解析不在即时路 ⇒ R179 tab_handover 对合承载**引擎形对合成立**（产品 4/8/11 承接零改）；屏 3 表无行不承接＝落 E-0094 域既有面＝R178 两域互斥门既有登记域（非新差异，不另立未决）。

## 实现范围（零行为改动刀）

| 文件 | 面 |
|---|---|
| `crates/war3/src/menuflow/options_widgets.rs` | Slider 支契约升级：改派路两臂机制（事实㉞）＋屏 3 串环落点域＋沿留2/4 登记＋「blur＝查得支对合承载」声明 |
| `crates/war3/src/menuflow/lan.rs` | ChatTextArea/滚动条钮支：旧标签勘正＝两臂机制＋`+0x3c` 环侧表读法（增补八事实㉖★＝FRAMENODE 聚合域为另一结构）＋查不得臂对合声明＋未决登记 |
| `crates/war3/src/menuflow/mouse.rs` | 头注光标对齐段同面精化＋注册 `focus4b_tests` 模 |
| `crates/war3/src/menuflow/tabnav.rs` | 档头「触发链边界（显式未决）」升级＝事实㉜ 全链闭合消费（勘正候选① Tab 臂正名引用） |
| `crates/war3/src/menuflow/mouse/chat_focus_tests.rs` | 档头改派目标注记升级（机制两臂＋沿留2/4＋T11 互引） |
| `crates/war3/src/menuflow/mouse/focus4_tests.rs` | 三 helper（CORPUS/repo_root/parse_fdf/tabfocus_pairs）提 `pub(super)` 单源复用 |
| `crates/war3/src/menuflow/mouse/focus4b_tests.rs` | **新** lib 测试模（menu_focus4b_e0325 面）3 测 |
| `crates/war3/src/game_input/router_arms.rs` | ②勘正：20 站措辞（「0x203 双击」→「0x203 Tab 臂」＋勘正候选①引用）＋标识符 `double_click_hit`→`tab_arm_hit`（×2 struct）、`DoubleClickHandled`→`TabArmHandled` |

**②核转结论**：`double_click_hit`/`DoubleClickHandled`/双击措辞同误集中于 router_arms.rs（20 站全清点）；crate-public 但全库 grep 零外部消费方（`tests/game_input_e0094_e0213.rs` 的 `esc_tail_branch_visibility_test` 系 glue `esc_state_route` 异名同形、零关联）＝改名零波及。e0325j 实参序＝产品侧全库 grep（`cca0(查得,1,arg2`／`arg2,arg1`）零引用＝零改动。glue `dialog/confirm.rs` E-0167⑤ 沿留（0x201/0x203/0x309 键码语义名）不在本窗文件域＝登记沿留（0x201=Enter／0x203=Tab 键码身份已由事实㉜/C13 定谳；对话框槽21 产品面未动）。

## 证据契约（新套件 focus4b_tests）

- **T9** 证据身份钉：e0325k 摘要 10,969 B／68 PASS＋锚 E1（9cb0 +4 直读视图）/E5（9d50 两索引视图）/E7（9a70 绕回端）/E10（槽43 改派路 cca0 实参序 push 实证）/C9（Tab 臂零串读）/C14（编辑框支 ret 0）/D13（八体零焦点写）＋定谳面二/面三＋e0325.md 事实㉝㉞＋勘正候选①②＋沿留2/4。
- **T10** 屏 3 OptionsMenu 串环机械钉：恰 **6 对全按钮**（`OptionsMenu/OptionsControlLayer/{Gameplay,Video,Sound,OK}Backdrop/…Button` 链＋`OptionsConfirmDialog` ConfirmOK↔ConfirmCancel 闭环）；Push 零＝tabnav::TAB_FOCUS_PUSH_HOSTS 五行外 ⇒ 改派路查得支落点域不含编辑框。
- **T11** 改派候选域与串环域分离钉：屏 11 恰三边（无 TextArea/ScrollBar）＋屏 8 恰四边（无 ScrollBar）⇒「点击文本区不清焦」查不得臂对合本据。
- 期望值全部＝摘要/详情档文本机械引用＋语料机械解析（原始 FDF＝证据源），零取自实现输出。

## 定向验证（实际输出；全量未跑〔多窗口令 2026-12-05〕）

| 套件/门 | 结果 | EXIT |
|---|---|---|
| lib `menuflow::mouse::focus4`（focus4 8＋focus4b 3） | 11 passed; 0 failed | 0 |
| lib `menuflow::` 默认档 | 126 passed（R179 基数 123＋3 账合） | 0 |
| lib `menuflow::` fontraster 档 | 133 passed | 0 |
| lib `game_input::` | 74 passed（改名波及面全绿） | 0 |
| lib `menuflow::mouse::` rustfmt 后复跑 | 34 passed | 0 |
| lib `game_input::router_arms` 复跑 | 7 passed | 0 |
| menu_chat_hist_e0325 | 13 passed | 0 |
| menu_chat_scrollbar_e0325h | 6 passed | 0 |
| menu_chat_scrollbar_ev12 | 7 passed | 0 |
| menu_chatroom_teamsetup_e0321 | 6 passed | 0 |
| menu_lan_e0325 | 8 passed | 0 |
| menu_lan_ingame_e0325 | 5 passed | 0 |
| menu_lan_subscreen_e0331 | 19 passed | 0 |
| menu_editbox_caret_e0315 | 9 passed | 0 |
| menu_options_widgets_e0315 | 6 passed | 0 |
| `cargo check -p war3 --features render,fontraster --lib --bin menu_preview` | 1 告警＝HEAD 基线 prmaps_patrol.rs erefs（GAME-TICK-W 落库件）零新警 | 0 |
| rustfmt 触及八件 `--edition 2021` 幂等 | `--check` 全过 | 0 |
| 行尾守恒 | 四 CRLF 件（router_arms/lan/mouse/options_widgets）w/crlf 守恒；四 LF 件 w/lf 守恒；e0325.md 纯 LF 901→909 loneLF；台账纯 LF 3146→3155 loneLF | — |

## 班中实录

- T9 首跑 1 红＝锚串手抄带 markdown 加粗伪影（「`(+0xb0)&3==0` 帧（Tab 序号环序」漏 `**`）——逐锚 `grep -cF` 字节实读复核后改短锚全绿（手抄公式/锚须机械对拍教训同款）。
- 外部九套件计数首轮按 cargo 输出序误配（实际执行序≠--test 旗标序）——逐套件单跑复核后按实数登记（lan 8／lan_ingame 5／lan_subscreen 19，非首轮误读）。
- rustfmt `newline_style=Auto` 对纯 CRLF 件守恒未翻（无需 wstage-eol-guard 复原配方介入）。

## 未决项与移交沿留

1. **TABFOCUSNODE 环成员资格与逐帧 `+0xb0` 低位态运行期展布**（增补九沿留2/4 原样）＝改派路查得臂落点身份之界——屏 3 查得支/屏 11 查不得臂两承载翻转与否之判据，归取证/运行期窗。
2. +0xb0 低两位位级写方归属（沿留2 原样）；`push 0x23c` 同池 6 站域归属（沿留3 原样）；0x6f09b717 臂槽位归属（沿留5 原样）。
3. 屏 3 Tab 表无行不承接＝R178 两域互斥门既有登记域（非本窗新立）；glue `dialog/confirm.rs` E-0167⑤ 沿留键码语义名消费＝登记待后续 glue 窗。
4. router_arms ESC 主臂对「槽21 ret 0→0x203 臂 fall-through→bdb0」的链路建模（事实㉜ 闭合后显形）＝转录面扩展域，本窗 ②限措辞核转未展开＝登记移交。
5. 零触碰面：render/、world_events/tick/ai、camstate/font/soundinfo、glue/（confirm.rs 不动）、fdf/、menu_resolution_*、dist/.local 入仓面、两份 loadchain-accept 任务记录、menu-lobby-textx 任务记录、他窗在途件全数。
