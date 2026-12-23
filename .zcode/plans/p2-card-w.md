# P2-CARD-W 任务记录（开局命令卡与十二酒馆换选回归，2026-12-23）

窗口代号：P2-CARD-W（任务书直派：R655 通用化命令卡后 bin 测试
`dota_menu_play_submits_twelve_taverns_to_the_scene` 在 command_card.rs:293
`assert_eq!(bound,0)` 实 6 的冲突裁决＋十二酒馆逐格回归）。台账轮号：R660
（开工现读台账末节 R659/tr-battle 前沿 R659/git log --all 零占用）。

## 目标

1. 复现并核查当前 HEAD（b05685c88）bound=6≠0 冲突：从 world_build.rs 开局
   快照跟 selected_face→bind→plan_generic_cells→HudRuntime::bind_command_cells，
   逐格记录选集来源、对象 ID、能力或售卖记录、图标、按钮位置、运行期
   能力与冲突选择；核实「ncop 只有 Avul」旧注释对当前输入是否成立。
2. 有证据证明旧断言失效才修断言；若是绑定污染则修最小生产路径。
   禁止把 0 改成 6 就结束，禁止把通用能力全关掉。
3. 逐馆对照 e0323-opening-camera-a.txt 12 馆 112 售卖条目，逐格验销售
   优先、图标、命中与旧格清理；通用空余格单独核实；清选后验证无残留。

## 基准身份（开工实测 2026-12-23）

- War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` ✓
- Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` ✓
- DotA v6.83d.w3x `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c` ✓
- 基点 HEAD `b05685c88`＝origin/main（fetch 后一致）。

## 证据 ID 与依赖（全部在库，零新 REA job）

- E-0323 OPENING-A 事实 B（evidence/summaries/e0323-opening-camera-a.txt
  NEUTRAL 段 12 行 sellunits 清单＝权威面）。
- E-0333 CMD-BAR-EV3/EV7（命令栏 4×3 十二格 ctor＋装配驱动链）；增补
  （空选清理 2026-12-17）＝`FUN_6f38f300` 十二格清理契约。
- E-0335（热键链/命令对象布局）；E-0310（ORDER_TABLE/KNOWN_FLAG_SITES/
  CAbility 容器）；E-0328（选择族/开局选集 R529 可选旗供给）。
- R655 记录（.zcode/plans/dota-cmdbar-cards-20261222.md）：ncop abilList
  真档 9 能力勘正（首探针误读安装带提取件单格 `Avul`；地图包行
  `A14J,Asud,A0K5,A14C,A14D,A0HU,A0HX,A04R,Avul`）＋五钮格位 8/9/10/7/11
  ＋dota_lane 世界链六钮（＋RuntimeAdded A141 Glyph (3,0)）。

## 复现（开工实测）

- `cargo test -p war3 --bin game_client dota_menu_play_submits_twelve_taverns_
  to_the_scene`：红于 command_card.rs:293（期望 0 实 6）——R657/R658 同读数。

## 冲突裁决（证据契约）

**旧断言失效、非绑定污染**，修断言为逐格钉值：

1. 链路跟读：world_build 开局快照（脚本选表选中实体）→`selected_face`
   （selection 首实体→script_units 行）→`bind`（销售格先行，ncop 无
   Sellunits＝零销售格→`plan_generic_cells` 通用计划）→
   `HudRuntime::bind_command_cells`（selection.rs:639：**先清十二格再绑**
   ＝FUN_6f38f300 清理契约；空选/未解析类返 0）。无跨绑残格通道。
2. 真档独立复核（本窗探针 `.local/p2-card-w/probe_ncop_cells.py`，复用
   `probe_e0130_mpq_effective.Arch`；地图包＝生效档）：
   - ncop `Units\UnitAbilities.slk` 行 y=201 col abilList＝
     `A14J,Asud,A0K5,A14C,A14D,A0HU,A0HX,A04R,Avul`（9 能力；
     heroAbilList 缺席）——**「ncop abilList=`Avul`」旧注释对当前输入
     不成立**（安装带提取件单格误读，R655 已勘正；command_card.rs bind
     注释沿旧文＝本窗修正）。
   - 按钮域六钮（全在**地图包 Campaign 档**，安装带零冲突）：

     | 能力 | 格 | Art | Hotkey | Order→id | 源 |
     |---|---|---|---|---|---|
     | A141 Glyph of Fortification | 3 (3,0) | BTNGlyph | F | coldarrows→0xD0114 | RuntimeAdded（脚本运行期新增，不在 abilList） |
     | A0HU Leaver Freeze | 7 (3,1) | BTNPendantOfMana | Z | thunderbolt→0xD007F | UnitAbilList |
     | A14D Pickup Items | 8 (0,2) | BTNLoad | A | creepdevour→0xD0117 | UnitAbilList |
     | A14C Drop Items | 9 (1,2) | BTNUnLoad | D | creepanimatedead→0xD0116 | UnitAbilList |
     | A0K5 Disassemble | 10 (2,2) | BTNEngineeringUpgrade | B | charm→0xD0265 | UnitAbilList |
     | A0HX Leaver Unfreeze | 11 (3,2) | BTNPendantOfEnergy | U | thunderclap→0xD0080 | UnitAbilList |

   - 零钮四能力：A14J/A04R/Avul 仅 Name、Asud 仅 Art 无 Buttonpos。
   - 订单 id＝ORDER_TABLE（E-0310 Q4 单源；order_table.rs 行值机械对拍）。
   - 六格互不冲突（3/7/8/9/10/11 唯一）；无销售占格（ncop 无 Sellunits
     ＝R659 钉值）。
3. 四状态核：
   - **无选择**：bind 返 0＋command_button_bounds 全 None（空选清理沿；
     menu_sale.rs:62 清选入口实走此态）。
   - **开局选中 ncop**：六钮逐格（上表）＋图标发射 6/6 真图标（alpha
     非零、尺寸>1）＋格中心命中＝格号＋未覆盖格（0–2/4–6）零绑定。
   - **切到酒馆**：销售格恒胜（12 馆 112 条目既有对拍沿守）＋本窗增
     **残格检查**：售表未覆盖格 bindings+hits 全 None（旧格清理；
     通用空余格零钮＝酒馆 Ane2 (0,0) 恒被售表格 0 占用、Asud 无按钮位、
     Avul 无图标真档读数）。首馆 n008 十二格全占＝开局六能力格全被
     销售记录替换。
   - **清选**：bound=0/plan 空＋本窗增 selection_view 残绑定/残命中
     全 None 检查。

## 范围与边界

- 主写：`crates/war3/src/bin/game_client/command_card.rs`＋专属测试
  （check_tavern_cards 即本面专属验证体，由 world_build/menu_sale 两测试
  调用；零新 tests/ 套件——计划面六钮已有 dota_cmdbar_cards_r655 语料钉）。
- 只读接口（零越界）：world_build.rs、local_ready_tests.rs（无
  command_card 引用）、销售核（purchase.rs/cmd_sale.rs）、脚本选集、
  通用 HUD（game_hud/cmdbar_cards.rs、selection.rs）——均未改动。
- 他窗在途件不触碰：evidence/{jobs,raw} 两件 e0304 产物；班中出现的
  render/frame3d 域三件 WIP（frame3d.rs/frame3d/encode.rs/
  render_terrain_geoset_e0300.rs）零触碰零卷入。

## 验证结果（本机实测；全量未跑〔多窗口令〕）

环境：`WAR3_REQUIRE_DOTA_CORPUS=1 CARGO_PROFILE_TEST_DEBUG=0`，
`TEMP/TMP=D:\code\GameCode\war3rs\.local\p2-card-w\tmp`（反斜杠形），
PATH 前置 `D:\c-migrated\cargo\bin`。

- 复现：主测红于 command_card.rs:293（期望 0 实 6）✓。
- `cargo test -p war3 --bin game_client dota_menu_play_submits_twelve_
  taverns_to_the_scene`：**1/1 ok**（六钮逐格钉值＋逐馆残格＋清选全过）。
- `cargo test -p war3 --bin game_client dota_menu_sale_from_cursor`：
  **1/1 ok**（双槽 Sentinel/Scourge；无选择入口态分支过）。
- bin 全目标：**29/29 ok**（含 top_hud_dota_play 1/1——R658 报红面已随
  59497c291 worldstart 收口翻绿＝R657 移交面闭合）。
- `dota_cmdbar_cards_r655` **10/10**；`dota_cmdbar_interact_r650` **11/11**；
  `dota_tavern_sell_tables_e0323` **2/2**；`dota_initial_selection_e0328`
  **4/4**；`cmdbar_sell_art_r532` **3/3**（同域回归）。
- `cargo check -p war3 --lib`／`--bin game_client`：绿（13 条既有 warning，
  含他窗在途件）。
- rustfmt：触及件 `command_card.rs` CLEAN（首跑 --check 红三处＝
  opening_expect 长行拆行，应用后幂等）。
- 环境注记：`cmdbar_sell_art_r532` 临时容器写盘 code 5＝TEMP **正斜杠形**
  （`D:/...`）触发；R658 反斜杠形（`D:\...`）即绿＝环境类非行为，如实
  登记（360 行为防护拦新编 exe 写盘族）。
- 「全量未跑（多窗口令）」如实注明；上列读数全部来自本窗实际执行输出。

## 未决项

1. 能力枚举主链真值序（R423 沿留①）/内置命令按钮面（引擎常量域取证）/
   订单形状未注册族（U-S7）＝承原样沿留。
2. 非酒馆 Sellunits 26 笔登记维持不猜不钉（R659 套件头边界）。
3. 开局面两入口态＝共享清扫函数的既有调用形态（menu_sale 清选入口注释
   「requires a blank selection」）；若后续窗给 menu_sale 改走开局选中
   快照，六钮分支自动生效（同一函数双态齐备），零改动。
4. `--tests` 全目标编译暴露 `menu_lan_ingame_e0325.rs:280` E0061（
   `start_host` 缺第 8 参＝HEAD 既有，LAN 域非本窗面；不影响 bin/定向
   集成套件）——移交 LAN 域窗核。
5. render/frame3d 域三件 WIP 班中在途（他窗）；本窗验证在其落盘前后
   均绿（bin 全目标 29/29 在先、收班复验在后）。

