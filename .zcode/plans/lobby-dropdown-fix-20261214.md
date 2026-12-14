# 大厅下拉菜单对版修复窗（用户报障「下拉的 options 不对」，2026-12-14）

## 目标

用户报产品 `game_client` 屏 11 `GameChatroom`（DotA v6.83d 房主大厅、zh-CN）的下拉 options 不对。
本窗按「先查库后取证→复现→定位→修复」推进：**纯消费窗**（零新 REA job、零新 E-ID、零 `War3.exe`
启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台）。用户原话的实义（内容／使能态／弹窗观感）
未获确认——本窗修的是复现与对版中查实的全部偏差，见下。

- **哈希门**：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、
  `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（与基准一致）。
- **开工/班中对账**：开工 HEAD=`7ef9a69f`（用户所跑 dist 包即此）；班中 HEAD 前移 9 笔 68 文件
  （含 `f32caa4b` render R100、`ef738aa4`/`0f47aca5` HUD-EMIT-W2 R344、`63de261b` HUD-PRESENT-EV2 R343、
  `1ed2c83f` MENU-W31 R247、`b0b2b7e8` CAM-EDGE-EV3 R346、`a098532c` HUD-TIP-EV R347）——逐件对
  本窗触及文件集求交＝**零交叠**；两共享文档打补丁前核盘面==HEAD。
- **收班提交前 fetch**：远端 `main` 被另一台机器推前两笔（`d1bb783e` HUD-PRESENT-W2 R348、`cc1dfe86`
  FONT-EV R101；29 文件＝`game_hud` 系＋证据档/台账，与本窗 17 件**零交叠**、未碰 `EVIDENCE.md`）→
  哨兵 clean 后本地 `--ff-only` 快进到 `cc1dfe86`，在合并树上**复跑终跑批**：13 套件 95/0、lib 44/0、
  两套 `cargo check -p war3 --lib` EXIT=0（读数与快进前一致）。

## 证据 ID 与资源/REA 依赖

- 主契约：**E-0321**（②`CPlayerSlot` 9B 槽记录带与 `FUN_6f29eac0` 观战门；增补 TEAMSETUP-EV
  Q1–Q4：`FUN_6f2994a0`/`FUN_6f2998f0`/`FUN_6f29eac0` 高度式翻向门/.w3i wts；摘要
  `evidence/summaries/e0321b-teamsetup-ui.txt` 14/14）；**E-0277** 事实②（PS case1/3 选项表）；
  **E-0329** ⑤（`FUN_6f282960` 权限矩阵，Unicorn 1600/1600）；**E-0287** 事实②（`CTeamColorMenu`
  槽55 浮点域）＋E-0287D 事实⑱（载入屏种族字节表 `0x6f2e8ad4`）；**E-0315** 事实④
  （`CMenu::Layout` `0x6f0b3430`／`CPopupMenu::OpenMenu` `0x6f0b4020` 钉宽）；**E-0334** 事实④
  （`CListBoxItem` 项帧即文字帧、白底＋`+0x1f8` 高亮通道、`AddItem` 第三值位置规则）；**E-0223** ②③④
  （背板九宫发射，走查侧 `emit_backdrop` 单源）。
- raw（零桥复读）：`evidence/raw/out-20261118130611-e277b-playerslot-handlers-ljx8.json`
  （`FUN_6f298ec0`/`FUN_6f298560`/`FUN_6f296d40`…；31,054 B sha256 `bd0e2139…3efc`）、
  `out-20261116154217-ev-p1-mousehit-i-bases-uxi2.json`（`FUN_6f29eac0`）。
- 语料直读（`War3xLocal.mpq` 生效链）：`UI\FrameDef\Glue\PlayerSlot.fdf`（8,593 B sha256
  `b11458c7…53348be3`）、`UI\FrameDef\Glue\StandardTemplates.fdf`（42,243 B sha256 `5abcba7a…3d73a`）、
  `UI\FrameDef\GlobalStrings.fdf`（69,972 B sha256 `8f15e34c…52d7`）；地图 `testdata/DotA v6.83d.w3x`。

## 查实的偏差与修复

1. **种族位码 4/8 标反（证据注记笔误传导）**：E-0321 ② 数值表 `8→3, 4→4` 正确，但分析注记把族名写成
   「8→3 NightElf, 4→4 Undead」；`PlayerSlot.fdf` `RacePopupMenuMenu` 静态 `MenuItem` 文件序＝
   `RANDOM/HUMAN/ORC/UNDEAD/NIGHT_ELF` ⇒ 位码域 `{HUMAN=1, ORC=2, NIGHT_ELF=4, UNDEAD=8, RANDOM=0x20}`
   （与载入屏字节表单源 `race_code_to_key` 同口径）。产品三处同向错标（`RACE_MENU_KEYS` 末两项、
   `mapinfo` `.w3i` race 枚举 3/4→位码、`format_slot_row`），界面靠双重补偿才显示无误、槽记录码错
   （DotA 近卫槽得 8、天灾槽得 4）。修复：三处勘正＋下拉项序＝`随机／人族／兽族／不死族／暗夜精灵`。
2. **电脑槽队伍下拉多出观战项**：`FUN_6f298ec0` 在槽态 `[+0x184]∈{2,3,4}`（电脑三档）清零
   `has_obs`/`is_referee` 两参后再进 `FUN_6f29eac0` ⇒ 不追加观战/裁判项；产品恒追加。修复：按槽态门控。
3. **颜色弹窗宽度**：`FUN_6f29eac0` 宽＝触发钮矩形宽，取不到矩形才回退 `0.08f`；产品写成
   `max(钮宽, 0.08)` ⇒ 颜色钮（宽 0.04）弹窗被撑到 0.08。修复：回退语义。
4. **弹窗两族未分型**：名称/种族/残障＝内嵌 `CMenu`（`StandardPopupMenuMenuTemplate`：`MenuItemHeight
   0.014`/`MenuBorder 0.009`/`MenuTextHighlightColor 0.99 0.827 0.0705 1.0`/`ControlBackdrop`），
   队伍/颜色＝`CTeamColorMenu`（槽55 几何、背板 `TeamColorMenuBackdrop`）。产品把槽55 几何
   （0.013/0.008/0.0025）与手搓背板（整贴拉伸＋八片不旋边＋蓝色悬停条＋金字）套给全部五组。修复：
   `PopupFace` 分型——`CMenu` 族几何走 `PopupMenuState::layout_menu`（`OpenMenu` 钉宽）、背板走
   `emit_open_popup_overlay_after_text_xy`、项文字走 `popup_item_text_quads_xy`（白／悬停 `0xFFFCD211`、
   无悬停条）；`CTeamColorMenu` 族几何不变、背板走 `TeamColorMenuBackdrop` 面。

## 未决项（沿留，不写猜测回退）

1. `CTeamColorMenu` 条目绘制体（`CTeamColorData` 0x54 B：`+0x48` kind／`+0x4c` 恒 1／`+0x50` 色号）与
   悬停高亮无在库证据＝工程承载沿留（队色 BLP 色块／悬停条／金字；横向内缩 `POPUP_PAD_X_UI` 同属
   UNPROVEN）。颜色弹窗宽回到 40px 后色块为 28×13 条带内的工程画法。
2. 内嵌 `CMenu` 族近屏底翻折体（`CMenu+0x1e8 bottom_up` 写方）与展开菜单相对下拉钮的锚定体未取证
   ＝沿 `FUN_6f29eac0` 门形与 Options 屏既有承载。
3. 展开项宽＝`CListBoxItem` 自适应文本宽（E-0315 事实①）逐项真测宽未接线＝估测口径
   （`PopupMenuState::estimated_item_widths_ui`，Options 屏同；本大厅五项均短于钮宽，估测不起作用）。
4. `.w3i`→9B 初始槽位推导体无体级证据（E-0287 消费注记三 未决④沿留；非固定势力时 `|0x40` 位同属
   未证——本窗只做位码域一致性勘正）。
5. **w3gs 线上 race 字节编码**：`glue/w3gs` 槽记录带直发 9B 内部位码（1/2/4/8）；线上协议族文档口径为
   枚举 1/2/3/4——两域转换体未取证（联网面按用户令出范围，登记不修）。
6. `HandicapMenu` 六项静态 `MenuItem "PERCENT_100…50"` 与产品硬编码 `100%…50%` 逐键语料值一致
   （zh-CN 直读），未改接串表解析。
7. 用户报障实义未确认——若指使能态/条目文本以外的面，需用户补述。

## 实现范围（14 Rust 件＋两共享档＋本记录）

- `crates/war3/src/glue/widgets.rs`：新增 `PopupMenuState::apply_menu_template_style`（`CMenu` 模板样式
  四站读站，自 Options 内联解析外提）与 `estimated_item_widths_ui`（项宽估测口径单源）。
- `crates/war3/src/menuflow/options_widgets/{assemble.rs,render.rs}`：改调上述两单源（行为等价重构）。
- `crates/war3/src/glue/teamsetup.rs`、`glue/teamsetup/tests.rs`、`glue/mapinfo.rs`、
  `menuflow/lan/chatroom.rs`：种族位码 4/8 勘正＋注记。
- `crates/war3/src/menuflow/lan/teamsetup_ui.rs`：`PopupFace`/`PopupCMenuFace`/`PopupTeamColorFace`/
  `SlotCMenuStyle`/`SLOT_CMENU_CONTROLS`/`TEAMCOLOR_MENU_*`；`TeamSetupUiState` 增 `cmenu_styles`＋
  `teamcolor_menu`（装配期编译 `TeamColorMenu`）；删手搓 `push_simple_border_xy` 与两张背板常量。
- `teamsetup_ui/popup.rs`：`build_popup` 两族分型（`CMenu::Layout`／槽55）、电脑槽观战门、宽度回退语义。
- `teamsetup_ui/press.rs`：`CMenu` 族样式缺席不开；透传槽记录与样式。
- `teamsetup_ui/composite.rs`：步骤 3 重写（背板走查单源→条目图形〔仅 TeamColor 族〕→项文字）。
- `teamsetup_ui/tests.rs`（新，库内测；`composite_teamsetup` 为 `pub(in crate::menuflow)` 集成测够不着）。
- `crates/war3/tests/menu_lobby_dropdown_e0321.rs`（新）；`menu_teamcolor_geom_e0287.rs`（T4 重钉）。
- 共享档：`docs/evidence/e0321.md`（消费注记四＋②行内勘正指针＋索引行迁移节）、`docs/EVIDENCE.md`
  （仅 E-0321 一行：开发列/增补列加注记四指针；原增补列 158/160 溢出，两段旧叙事迁入档内迁移节）。
- E-0315/E-0334/E-0287 三行的「本窗亦消费」索引 token **未加**（沿本多窗期惯例「索引 token 归收班窗」）。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 特性面统一 `render fontraster`（避免特性切换重编）；`-j 2`（跑前 FreeVirtualMemory 20.0 GB）。
- 新套件 `menu_lobby_dropdown_e0321`：**4 passed / 0 failed**（T1 三源闭合＋`PlayerSlot.fdf` sha256 身份锚；
  T2 `.w3i` 枚举→位码〔合成四族＋DotA 真语料 10 槽〕；T3 五组两族几何〔含颜色弹窗 40px 负钉〕；
  T4 电脑三档排除观战/裁判、人类槽含）。首跑两红＝测试向量自纠（空槽按显隐矩阵本无队伍钮）＋
  查实缺陷 3（宽度回退值被当下限）。
- 库内 `menuflow::lan::teamsetup_ui::tests`：**2 / 0**（`CMenu` 族背板九片与 `backdrop_border_pieces_xy`
  证据式逐片对合、无悬停条、项文字白／悬停 `0xFFFCD211`、置顶层序；`TeamColorMenuBackdrop` 面）。
- 重钉 `menu_teamcolor_geom_e0287`：**6 / 0**。
- 同域回归（格式化后终跑）：`menu_chatroom_teamsetup_e0321` 6、`menu_skirmish_deep_e0321` 4、
  `menu_sp_closure_e0329` 6、`menu_lan_e0325` 8、`menu_lan_subscreen_e0331` 19、`menu_de_consume_e0277` 6、
  `menu_options_widgets_e0315` 7、`menu_popup_items_e0334` 5、`menu_text_e0334` 13、
  `menu_resolution_popup_e0337b` 5、`evidence_index_format` 6 —— 连同新套件与 e0287 共 13 套件
  **95 passed / 0 failed**（终跑）；格式化前首轮 18 套件 **125 / 0**（另含 `menu_maplist_ui_e0317` 5、
  `menu_options_ok_write_e0337` 4、`menu_host_display_e0337` 4、`menu_text_emission_e0315` 8、
  `menu_editbox_caret_e0315` 9）。
- lib 域内单测 `glue::teamsetup::`／`menuflow::lan::`／`glue::widgets`／`menuflow::options_widgets`：
  **44 passed / 0 failed**。
- `cargo check -p war3 --lib`：缺省特性 EXIT=0、`render fontraster` EXIT=0，本窗触及件零 warning
  （日志所见 warning 均在未触及文件：`render/drawpass.rs`、`glue/evtrt/opttabs.rs`、
  `menuflow/mouse/focus4_tests.rs`、`tests/menu_popup_items_e0334.rs`、`tests/menu_lan_e0325.rs`＝既有）。
- rustfmt：触及 15 个 Rust 件单文件 `--edition 2021 --check` 全 CLEAN（rustfmt 把四件盘面翻成 LF，已还原
  `w/crlf`；两新件纯 LF）。`docs/e0321.md` 行尾守恒 `i/lf w/crlf`。
- 全量门（`./war3rs.ps1 test`/`build`）：**全量未跑（多窗口令 2026-12-05）**。dist 发布包未重打（用户所见仍为旧包）。

## 环境实录

- 复现结论（修复前）：DotA v6.83d 房主大厅条目文本与使能态本身与证据一致（名称/队伍/残障三钮可点，
- 种族/颜色钮因固定玩家设置禁用）——用户所见「不对」最可能是弹窗画法（缺陷 4）与种族项序（缺陷 1）。
- 诊断件留 `.local/lobby-dropdown-diag/`（日志与脚本，85 KB；FDF/绘制表转储等可再生产物已清）。

## 收班实录（提交推送，2026-12-14）

- **提交两度让位**：首笔 `e878f81c`（基 `cc1dfe86`，快进后合并树复跑终跑批 13 套件 95/0、lib 44/0、两套
  check EXIT=0）推送被拒——远端再进两笔（`e2a85c0e` CAM-EDGE-W2 R349、`aa879491` HUD-EMIT-W3 R350；14 文件，
  与本窗 17 件零交叠）→ `git rebase origin/main` 变基为 **`7e63ffb8`**（`git range-diff` 补丁逐字节相同 `=`），
  已推送（`aa879491..7e63ffb8`）。
- **变基树上的验证缺口（如实登记）**：远端 `aa879491` 给 `WorldLaunch` 加字段 `hud_misc`
  （`bin/game_client/world_build.rs`），已提交的 `bin/game_client/windowed.rs:1121` 解构未跟上 ⇒
  **`game_client` bin 在 origin/main 既有编译红**（`error[E0027]`；`windowed.rs` 末次提交 `214b03af` 20:52 早于
  `hud_misc` 22:31＝他机在途件未提交，与本窗零关联）。Cargo 为集成测试一律构建包内 bin ⇒ 本包任何集成套件在
  变基树上都跑不起来（`INTEG_EXIT=101`，零套件执行）。变基树上**实跑**的只有 lib 面：`--lib` 域内单测 44/0
  （含 `teamsetup_ui::tests` 两测）、`cargo check -p war3 --lib` 缺省与 `render fontraster` 均 EXIT=0。
  集成 13 套件的最近全绿读数取自变基前（`cc1dfe86`＋本补丁）；变基仅换父提交，新进 14 文件不触
  `menuflow`/`glue`/`render/frameui`。未改他人文件救编译（协作规程）；HUD-EMIT 线窗收口后本面集成套件需在
  其树上复跑一次。dist 发布包因该红暂不可重打。
