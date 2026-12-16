# 2026-12-17 DOTA-TAVERN-W 任务记录：DotA 样本酒馆实例世界态核验落码

## 目标

让 `testdata/DotA v6.83d.w3x`（SHA-256 f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c）会话在 `WorldInitialized` 并跑完 `main` 之后，用 headless 自产断言套件核验酒馆实例在世界态中的存在性、位置（12 处脚本坐标）与可见性旗。对应 `docs/DOTA_STATUS.md` §3 行「酒馆呈现」的世界态部分，即 §7 建议验证顺序第 1 步「开局与走时」里的「酒馆实例」。画面呈现、可点击与镜头面不在本刀。

## 对账

- 开工 `git fetch` 后 HEAD＝origin/main＝c62daeb4。任务书基点 e0977e75 之后两笔：3e286575（DOTA-SPECEFF2-W，`world_runtime/spell` 域）、c62daeb4（BATTLE-UIREAL2-EV，e0213 增补），与本窗文件面零交集。
- 落库前重 fetch：HEAD＝origin/main 前移至 7da4c3d1（AUDIO-R68-EV，audio 台账域，零 crates 改动），与本窗文件零交集，验证读数有效；共享档 blob 以该基点重造，提交显式带 `--base`。
- 前身窗 sess_ecd35261（DOTA-TICK-W）现态＝status unknown、updatedAt 2026-12-16T17:52:57Z；其走时刀 ec5ef1d2 已落库，ListSessions 未见同域活跃窗。班中在途：DOTA-SPECEFF3-W（spell 域，盘面 `spell/effect.rs`、`spell/mod.rs` 改动与新增 `spell/effect/terrain_sample.rs`、`tests/battle_spell_effectbody_e0264.rs`）、Codex（`tick_exec/native/presentation.rs`、`tick_exec/state.rs`、`camera_fog/camera.rs`、e0323 等证据档）——全部零触碰零还原。
- 留盘件消化（前身窗 2026-12-17 01:43–01:52 的在途稿，逐件对照）：
  - `crates/war3/tests/dota_lane/mod.rs`（共用台架，未跟踪）与 `crates/war3/tests/dota_tick_e0231.rs` 的盘面改动（改用台架）：diff 逐块对照 HEAD＝忠实抽出——宿主、帧推进、装载段、开门段原样迁移，两个脚本调用站计数改由台架返回的脚本文本现算。合格接手；本窗补两处（装载策略参数化、`read_dota_script`）并删一个未用导入。
  - `crates/war3/tests/dota_tavern_world_e0323.rs`（酒馆断言草稿，未跟踪）：结构合格接手。其红项经调查是两处产品缺口（见「调查经过」），改写为 3 个绿测试加 2 个 `#[ignore]` 验收位。
  - `crates/war3/tests/dota_lane_probe_tmp.rs`（临时探针，未跟踪，当时编译不过）：本窗修通并扩成两组调查用例，定稿后删除，不入库。
  - `.local/dota-tick-w/` 是前身窗走时刀的工作件，未动。
- 任务面零消费：`git log` 按 tavern／酒馆／DOTA-TAVERN 检索零命中。
- 基准哈希实跑一致：Game.dll e04d1716…0c3a、War3.exe 487622df…e0f2、DotA f7bbaad8…140c。
- 任务书写「E-0328 查库先行」：逐单位替换表实际在 **E-0323 增补 OPENING-A 事实 B**，E-0328 提供 `ExecuteFunc`／`PMI` 门控语义；两档均引。e0323.md 有 Codex 在途改动，本窗只引不改。

## 证据 ID

- E-0323 增补 OPENING-A 事实 B：逐单位替换表（12 类酒馆的类型／坐标／颜色）、占位行号 L91842…91882、重建与着色行 L93383–93406、后续脚本改变（`X02`／`XH2`／`XI2`）。
- E-0328 §4.2：`ExecuteFunc` 起独立线程（`PMI` 门控支的入口形态）。
- E-0211：Convert* 恒等族；增补Y（`CreateUnit` 五域事实与句柄注册）；增补K⑥（NodeCall 检查体：实参型 4∧形参型 5→插 NodeCast）；2026-12-04 JASS-REALINT-W 消费注记的沿留项。
- E-0318：`ShowUnit` 0x6f1f7e70／`SetUnitColor` 0x6f1f7410／`PauseUnit` 0x6f1f1b20 与旗位。
- E-0253 §3：`CreateUnit` 落世界事实、`RemoveUnit` 记录旗。
- E-0250 增补五 C11／增补六 C22：地图域矩形供给与放置链钳制后写回；增补四事实U（余量 32.0）。

## 资源/REA 依赖

零 REA job，零运行期，零 War3.exe 启动或 attach，零视觉判读。测试输入＝安装根 Game.dll＋四 MPQ＋DotA 样本，带哈希门；语料缺席时默认 skip 并打印原因，设 `WAR3_REQUIRE_DOTA_CORPUS=1` 则缺件必须失败。

## 实现范围

- 新套件 `crates/war3/tests/dota_tavern_world_e0323.rs`，5 个测试，零产品代码改动：
  1. `dota_tavern_script_table_matches_evidence`：证据表与地图脚本原文机械对拍（占位行号与位置集合、main 内重建行号与类型、着色行与类型→颜色）。
  2. `dota_tavern_instances_visible_in_menu_play_lane`：菜单 Play 交接同策略（产品路径）下，12 类酒馆各恰 1 个活性实例、owner 15、队伍色＝表值、隐藏旗与暂停旗未置位、12 个占位全部移除、落世界五域事实坐标＝表值，开走时门后 8 帧内不变。
  3. `dota_tavern_positions_equal_script_table_when_map_domain_supplied`：会话带地形时 12 个实例现行坐标逐位＝表值（并断言 DotA 地形摘要 v11·129×129 与钳制域包含全部表值）。
  4. `dota_tavern_positions_in_menu_play_lane`（`#[ignore]`）：缺口 A 的验收位。
  5. `dota_tavern_facing_270_degrees`（`#[ignore]`）：缺口 B 的验收位。
- 共用台架 `crates/war3/tests/dota_lane/mod.rs`：装载核→世界启动→main＋宿主与帧推进；两种装载策略常量（`MENU_PLAY_BASE_FILES`／`TERRAIN_BASE_FILES`）。
- `crates/war3/tests/dota_tick_e0231.rs` 改用共用台架（零行为差）。

## 读数

main 后零帧与开走时门后 8 帧（帧时间戳 25…200ms，每帧 3 个 GameTick、游戏毫秒累计 120）逐帧相同。

| 项 | 菜单 Play 同策略（产品路径） | 会话带地形 |
| --- | --- | --- |
| 会话地形 | None | w3e v11·129×129·tileset 'C' |
| 地图域矩形 | 未供给（cell 下界 0） | (−8192,−8192)…(8192,8192) |
| 12 类酒馆活性实例 | 各恰 1，无已移除 | 同左 |
| owner／队伍色 | 15／＝表值 | 同左 |
| 隐藏旗／暂停旗 | 均未置位 | 同左 |
| 落世界事实坐标 | 逐位＝表值 | 同左 |
| 现行坐标 | **x＝0，y＝表值** | 逐位＝表值 |
| 朝向位型 | **0x0000010e**（整数 270） | 同左 |
| 占位 `n0EO` | 12 个全部 removed | 同左 |

脚本对拍：占位 12 行、重建全集 24 行（main 内 12 行，另 12 行在 `ZG1`）、着色 12 行、变量 12。

## 调查经过（两处缺口的根因）

- 接手草稿首跑红在「at-main n008 位置 (0,6464)」。落盘转储显示：占位与部分单位保留负坐标，酒馆与另一批单位的一个坐标为 0。
- 最小脚本探针（同一地图、换成十几行脚本）：所有负坐标实参一律落 0，与单位类型、字面量／变量／全局／算式传参方式无关——排除了 JASS 实参链。
- 读码定位：对账站 `world_runtime::motion_wire::reconcile` 对每个活性单位做放置链第①步 `placement_clamp` 并第⑤步写回单位记录；矩形只在地形在场时供给（`supply_map_domain`），cell 缺省下界 0、上界未供给。产品菜单 Play 交接路径 `MENU_PLAY_BASE_FILES`＝仅 `war3map.w3i`，`session.terrain()`＝None。占位 `n0EO` 在首个对账站之前已被 `RemoveUnit`，所以保留创建原值。
- 对照：装载策略加 `war3map.w3e` 后矩形＝±8192，12 个酒馆坐标逐位＝表值。**缺口 A 归「该入口路径 main 前未供给地形」**，不在钳制体，也不在 `CreateUnit`。
- 朝向：脚本 `CreateUnit(T4I,<id>,x,y,270)` 的 `270` 是整数字面量，产品 native 臂按槽裸位取实参。E-0211 增补K⑥ 定谳引擎在这种情况下插 NodeCast 转成实数；产品的编译期折叠只做了四个写入端口，call 语境是 2026-12-04 消费注记里的沿留项。**缺口 B 归编译器域**。
- 两处修复都落在别的域（装载／世界入口；JASS 编译器），且缺口 B 的修复会改变含此形态脚本的指令流（在档 words／chain_hash 钉值要同刀重钉），本刀不落产品码，登记为缺口并留验收位。

## 未决项

1. 缺口 A：菜单 Play 交接路径 main 前未供给地形，世界单位负坐标被钳到 0。归装载／世界入口域；验收位 `dota_tavern_positions_in_menu_play_lane`。
2. 缺口 B：call 语境 int→real 隐式转换未落，朝向等整数字面量实参按裸位传递。归编译器域；验收位 `dota_tavern_facing_270_degrees`。
3. 模式布尔 RD/CD/SD 的初值与投票时序；`X02`／`XH2`／`XI2` 的运行期触达未验（走时窗只有 0.2 秒游戏时间）。
4. 画面呈现、可点击、镜头（渲染域与 Codex OPENING-CAM 域）。
5. 本地初始选择 `ncop` 驱动信息栏与命令卡（E-0333 域）。

## 验证结果

主目录、严格模式（`WAR3_REQUIRE_DOTA_CORPUS=1`）、`TMP`/`TEMP` 指向项目子目录。主树含他窗在途改动（相机域、spell 域），diff 过目与本刀读数面无交集，读数按主树口径记；未另建隔离树。

- `cargo test --workspace --no-fail-fast --test dota_tavern_world_e0323 --test dota_tick_e0231 --test game_client_dota_entry_e0211 --test evidence_index_format -- --nocapture`：EXIT=0。dota_tavern_world_e0323 **3 passed／0 failed／2 ignored**（20.41s）；dota_tick_e0231 **1 passed**（137.47s；读数与 ec5ef1d2 登记值逐项相同：26 turn／78 GameTick／game_ms 0→390／族1 到期 73068／动作执行 6506／结构化失败 0／活性单位 122→592）；evidence_index_format **6 passed**；game_client_dota_entry_e0211 **1 passed**（0.34s）。零警告指向本刀文件。
- 同套件 `-- --ignored`：**0 passed／2 failed**，EXIT=101——`at-main n008 位置 (0,6464)≠表值 (-7360,6464)` 与 `at-main n008 朝向位型 0x10e≠0x43870000`，即缺口 A／B 的验收位今天确为红；产品修复后去掉 ignore。
- rustfmt 单文件 `--edition 2021 --check`：三件测试文件通过；文件纯 LF。
- `cargo check -p war3`：Finished，EXIT=0。
- 全量未跑（多窗口令）。

## 账目

- `crates/war3/tests/dota_tavern_world_e0323.rs`（新）。
- `crates/war3/tests/dota_lane/mod.rs`（新）。
- `crates/war3/tests/dota_tick_e0231.rs`（改用共用台架）。
- `docs/DOTA_STATUS.md`：§3「酒馆呈现」行由「待验证」改「部分接通」并列两处明确缺口；依据行加酒馆世界态测试链接；§8 加核对记录。
- `docs/evidence/e0328.md`、`e0211.md`、`e0250.md`：各尾部追加一节（消费注记／缺口登记）。
- 本记录。
- EVIDENCE.md 与 TRACKS.md 索引 token、tr-battle 前沿行、对局台账、e0323.md 零触碰。DotA 面进度载体是 DOTA_STATUS.md。
- 工作件与日志在 `.local/dota-tavern-w/`，不入仓。

---

# 第二刀（2026-12-17 续棒）：开局初始选择世界态核验

## 目标

对应 `docs/DOTA_STATUS.md` §3 行「初始选择」的世界态部分：main 内 10 个用户槽各自的能量圈 `ncop` 是否在世界态里、本地槽的选择请求是否落到本地槽选表、本地槽选集的实际内容。信息栏与命令卡的驱动接线不取（E-0333 域）。

## 对账

- 开工 `git fetch` 后 HEAD＝origin/main＝a1c285ed。第一刀 6e9f5d57 之后一笔＝DOTA-SPECEFF3-W（spell 域，零交集）。第一刀收尾已完成：任务记录随 6e9f5d57 落库并推送，盘面零残留。
- 落库前重 fetch：HEAD＝origin/main 前移至 459c511d（BATTLE-SETTER-EV b33ce896、DOTA-SPECEFF3-W 续棒 459c511d，均零 crates 改动），与本窗文件零交集，验证读数有效；共享档 blob 以该基点重造，提交显式带 `--base`。
- DOTA_STATUS §3「初始选择」行现文未被消费；ListSessions 同域无活跃窗（DOTA-SPECEFF3-W 已收班）。Codex 在途件与他窗在途件零触碰。
- 临时探针 `tests/dota_lane_probe_tmp.rs` 只用于调查，定稿前删除，不入库。

## 证据 ID

- E-0328：增补段（10 个用户槽、main L93211–93293 十组、Blizzard.j 的本地玩家判断、「真实选集待查」）；§2.1 选择族（`ClearSelection`／`SelectUnit` 的门与收尾调用）。
- E-0264／E-0259：`byte[unit+0x20]` bit0＝`IsUnitHidden`（与可选旗同字节不同位）。E-0340：单击选入门链含同一读位。
- E-0253 §3／E-0211 增补Y（落世界事实）；E-0250 增补五 C11／增补六 C22（地图域钳制，第一刀缺口 A）。

## 资源/REA 依赖

零 REA job，零运行期，零 War3.exe 启动或 attach，零视觉判读。输入与语料门同第一刀。

## 实现范围

- 新套件 `crates/war3/tests/dota_initial_selection_e0328.rs`，4 个测试，零产品代码改动；台架未改。
  1. `dota_ncop_selection_block_matches_script`：脚本回溯——main 体内 10 组能量圈块的行号、owner、能力、清选与加选调用，坐标变量回溯到占位 `n01F` 的创建位——逐项等于钉值表。
  2. `dota_ncop_circles_and_local_selection_request`：菜单 Play 交接同策略下 10 个能量圈各归属一个用户槽、落世界事实坐标＝表值；同步选表只有本地槽建表，`Realize` 与刷新各 2 次，本地表零建表，世界态投影来自脚本选表，走时窗内不变。
  3. `dota_ncop_circle_positions_equal_script_table_when_map_domain_supplied`：会话带地形时现行坐标＝表值。
  4. `dota_local_slot_selection_is_own_ncop_circle`（`#[ignore]`）：缺口 C 的验收位。

## 读数

main 后零帧与开走时门后 8 帧（帧时间戳 25…200ms，游戏毫秒累计 120）逐帧相同。

| 项 | 读数 |
| --- | --- |
| 能量圈块 | 10 组；`CreateUnit` 行 L93209…93290，清选行 L93211…93292，加选行 L93212…93293 |
| owner 与坐标（落世界事实） | Player(1..5)：x＝−7424，y＝−6976／−6848／−6720／−6592／−6464；Player(7..11)：x＝7040，y＝6272／6144／6016／5888／5760 |
| 能力实参 | 近卫五槽 1093743665（`A141`），天灾五槽 1093752649（`A1WI`） |
| 活性实例 | 10 个，各槽恰 1 |
| 同步选表 | 只有槽 1 建表；`Realize` 2 次、刷新 2 次；本地表 0 |
| 世界态投影 | `selection_from_script`＝true，选集为空 |
| 会话带地形时现行坐标 | 逐位＝表值 |
| 菜单 Play 同策略下现行坐标 | 近卫五槽两坐标皆负，被钳到 (0,0)（第一刀缺口 A） |

## 调查经过（缺口 C）

- 探针首读：main 后本地槽同步选表为空，`Realize` 与刷新各 2 次；10 个能量圈 `class_bits_248` 均为 0。
- 读码定位：`SelectUnit` 臂先算 `unit_selectable_flag`（＝`class_bits_248 & 2`，宿主显式注入、缺省不可选），不可选则在加选门前返回（仍计一次 `Realize` 与刷新）。真实地图上没有任何运行期写方给这个位赋值，所以脚本的 `SelectUnit(能量圈,true)` 一律被拒。
- 2 次来源：Blizzard.j 包装只在本地玩家时调用 native，10 组里只有本地槽的那一组真正调了 `ClearSelection` 与 `SelectUnit`。
- 查库：`byte[unit+0x20]` bit1 在证据库只有读方登记（E-0328 §2.1 加选门、E-0340 单击选入门链），写方与极性没有登记；`probe_e0328_misc_ui_flow_static.py` 只钉了加选与移除两个调用站，仿真摘要 SEL-1..4 也不含这一门的向量。本窗是写码窗，不投新取证，登记为缺口 C。

## 未决项

1. 缺口 C：单位可选旗无运行期供给，脚本选集一律为空。须先由取证窗闭合 `byte[unit+0x20]` bit1 的写方与极性，再落供给。验收位 `dota_local_slot_selection_is_own_ncop_circle`。
2. 信息栏与命令卡对选集的驱动（E-0333 域）——选集为空时无从验证。
3. 能量圈顶点色（本地 255／远端 25）属渲染域，未验。
4. 缺口 A／B 沿第一刀。

## 验证结果

主目录、严格模式（`WAR3_REQUIRE_DOTA_CORPUS=1`）、`TMP`/`TEMP` 指向项目子目录；主树含他窗在途改动，读数按主树口径记。

- `cargo test --workspace --no-fail-fast --test dota_initial_selection_e0328 --test dota_tavern_world_e0323 --test evidence_index_format -- --nocapture`：EXIT=0。dota_initial_selection_e0328 **3 passed／0 failed／1 ignored**（20.77s）；dota_tavern_world_e0323 **3 passed／0 failed／2 ignored**（20.92s）；evidence_index_format **6 passed**。零警告指向本刀文件。
- 同套件 `-- --ignored`：**0 passed／1 failed**，EXIT=101——红于「at-main 本地槽选集应恰为本地玩家能量圈」。
- `dota_tick_e0231` 本刀未重跑：台架与该套件自 6e9f5d57 验证后零改动。
- rustfmt 单文件 `--edition 2021 --check`：通过；文件纯 LF。
- `cargo check -p war3`：Finished，EXIT=0。
- 全量未跑（多窗口令）。

## 账目

- `crates/war3/tests/dota_initial_selection_e0328.rs`（新）。
- `docs/DOTA_STATUS.md`：§3「初始选择」行改写（列明确缺口）；依据行加初始选择世界态测试链接；§8 加核对记录。
- `docs/evidence/e0328.md`：尾部追加缺口 C 注记。
- 本记录追记。
- EVIDENCE.md 与 TRACKS.md 索引 token、tr-battle、对局台账、e0323.md、e0333 域零触碰。

---

# 第三刀（2026-12-17 续棒）：「点选酒馆」世界态侧核验

## 目标

对应 `docs/DOTA_STATUS.md` §3 行「点选酒馆」的世界态部分：出售事件的登记面，以及酒馆进入本地选表后到世界态投影的记录链。信息栏、可售英雄与命令卡的 UI 接线不取（E-0333 域）。

## 对账

- 开工 `git fetch` 后 HEAD＝origin/main＝a167ed52。第二刀 458d8098 之后两笔＝RENDER-MTX12-EV，零交集。第二刀收尾已完成。
- DOTA_STATUS §3「点选酒馆」行现文未被消费；ListSessions 同域无活跃窗。
- 落库前重 fetch：HEAD＝origin/main 前移至 983bcef8（DOTA-SPECEFF3-W 续棒 c7894663、BATTLE 闭包取证 983bcef8，均零 crates 改动），与本窗文件零交集；共享档 blob 以该基点重造，提交显式带 `--base`。
- 临时探针 `tests/dota_lane_probe_tmp.rs` 只用于调查，定稿前删除，不入库。

## 证据 ID

- E-0328：增补段（选人出售处理 YB2／KV2／L72 与 `EVENT_PLAYER_UNIT_SELL`）；§2.1 选择族。
- E-0211 增补（注册族 21 名与事件键模型）：`TriggerRegisterPlayerUnitEvent`、键＝`KEY_BASE`＋枚举值；`EVENT_PLAYER_UNIT_SELL`＝`ConvertPlayerUnitEvent(269)`→0x8030D。
- 脚本原文（原版文件解析数据）：`UMI`／`ULI`／`U11`／`UO1` 与 main 内三处出售登记块。

## 资源/REA 依赖

零 REA job，零运行期，零 War3.exe 启动或 attach，零视觉判读。输入与语料门同第一刀。

## 实现范围

- 新套件 `crates/war3/tests/dota_tavern_select_e0328.rs`，4 个测试，零产品代码改动；台架未改。
  1. `dota_tavern_sell_trigger_blocks_match_script`：`UMI` 对 16 个玩家逐个登记、`ULI` 恒真、`U11`＝售出单位是英雄、`UO1`＝取售出单位与其拥有者后调 `TFI`；main 内出售登记行 L93462／L93478／L97119 及各块的建触发器、动作、条件行逐行等于钉值。
  2. `dota_tavern_sell_event_registered_for_sixteen_players`：main 后键 0x8030D 恰 48 条＝3 个触发器×16，全经 `TriggerRegisterPlayerUnitEvent`，开走时门后 8 帧不变。
  3. `dota_tavern_selection_records_given_selectable_flag`：显式注入可选旗后 `SelectUnit(酒馆,true)` 入本地槽选表，下一帧世界态选集投影同步；`ClearSelection` 后下一帧清空。
  4. `dota_tavern_selection_via_select_unit`（`#[ignore]`）：缺口 C 的验收位。

## 读数

| 项 | 读数 |
| --- | --- |
| main 内出售登记 | L93461–93465（动作 `UO1`、条件 `U11`、存 `EV0`）、L93476–93479（带 0.5s 周期计时器，条件 `UD1`）、L97118–97121（条件 `ENO`） |
| 键 0x8030D 注册 | 48 条；触发器 {4231, 4275, 4420}；各 16 条 |
| 源玩家绑定／过滤条件绑定 | 0／0（该注册族通用臂不装绑定） |
| 不注入可选旗 | `SelectUnit` 被门拒：`Realize` 与刷新计数各加 1，选集仍空 |
| 注入可选旗后 | 本地槽选表＝[酒馆]；下一帧世界态选集＝[酒馆实体]，`selection_from_script`＝true |
| 选中单位数值投影 | 空（酒馆单位记录无生命/法力供给） |
| 宿主层显式分发出售事件 | `EvalBlocked`：「boolexpr 叶须同步执行 JASS 条件函数」 |

## 调查经过（缺口 D）

- 出售事件的登记链在 main 里跑通：三处 `UMI` 各 16 条，登记面完整。
- 发射面缺：产品没有引擎的单位商店购买路径，`EVENT_PLAYER_UNIT_SELL` 没有任何发射点。在 VM 不在场的宿主层对登记触发器显式分发得 `EvalBlocked`，headless 测不到条件与动作，所以没有可写的验收测试。
- 登记族通用臂（`tick_exec/native/timers.rs`）只给区域族与 PlayerEvent 三族装绑定，`TriggerRegisterPlayerUnitEvent` 的 `whichPlayer` 与过滤条件都不落 `TriggerEventRegistration`。本图过滤恒真，行为上暂无差别，按沿守面只记读数。
- 选集记录链：门后一段是通的——`set_unit_class_bits(酒馆,2)` 显式供给后入表、下一帧投影同步、清选后清空。这是显式输入，不代表引擎语义。

## 未决项

1. 缺口 D：单位商店购买路径与 `EVENT_PLAYER_UNIT_SELL` 的发射面未建模。
2. 缺口 C（沿第二刀）：可选旗无运行期供给。验收位 `dota_tavern_selection_via_select_unit`。
3. 酒馆单位没有生命/法力数值供给，选中单位数值投影为空——归选中单位数值域，本刀未深究。
4. `TriggerRegisterPlayerUnitEvent` 的源玩家槽与过滤条件绑定（登记族通用臂沿守面）。
5. 鼠标命中到选择的生产接线未取（`WorldEntryChain::select_entity` 是模型层簿记）。

## 验证结果

主目录、严格模式（`WAR3_REQUIRE_DOTA_CORPUS=1`）、`TMP`/`TEMP` 指向项目子目录；主树含他窗在途改动，读数按主树口径记。

- `cargo test --workspace --no-fail-fast --test dota_tavern_select_e0328 --test dota_initial_selection_e0328 --test dota_tavern_world_e0323 --test evidence_index_format -- --nocapture`：EXIT=0。dota_tavern_select_e0328 **3 passed／0 failed／1 ignored**（20.24s）；dota_initial_selection_e0328 **3 passed／0 failed／1 ignored**（20.33s）；dota_tavern_world_e0323 **3 passed／0 failed／2 ignored**（20.26s）；evidence_index_format **6 passed**。零警告指向本刀文件。
- 同套件 `-- --ignored`：**0 passed／1 failed**，EXIT=101——红于「世界态选集应有酒馆」。
- `dota_tick_e0231` 本刀未重跑：台架与该套件自第一刀验证后零改动。
- rustfmt 单文件 `--edition 2021 --check`：通过；文件纯 LF。
- `cargo check -p war3`：Finished，EXIT=0。
- 全量未跑（多窗口令）。

## 账目

- `crates/war3/tests/dota_tavern_select_e0328.rs`（新）。
- `docs/DOTA_STATUS.md`：§3「点选酒馆」行改写（列三处缺口）；依据行加点选酒馆世界态测试链接；§8 加核对记录。
- `docs/evidence/e0328.md`：尾部追加缺口 D 注记。
- 本记录追记。
- EVIDENCE.md 与 TRACKS.md 索引 token、tr-battle、对局台账、e0323.md、e0333 域零触碰。
