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

---

# 第四刀（2026-12-17 续棒）：可选旗写方与极性静态取证闭合

## 目标

承接用户令「核对可选旗的写方和极性、本地槽、对象有效性、鼠标命中与选择事件」，先闭合缺口 C 卡住的「写方与极性」取证。纯静态反汇编（本机 Game.dll，capstone，零 REA job／零 War3.exe 启动／零 attach／零视觉判读），不写行为码、不全局放开可选旗、不地图硬编码。

## 基准与查库

- Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 实跑一致（旧 hash 沿用）。
- 查库先行：`docs/evidence/e0328.md` §2.1 读方在档；`e0278.md`（JGAP-Q5 `FUN_6f6608c0`）、`e0340.md`（单击门链 `FUN_6f377400`）、`e0250.md` 增补二十八（`FUN_6f24d8a0` 语义）全引不重证。

## 取证结论（静态反汇编，逐站核对）

1. **可选位定义**：`byte[unit+0x20] & 2`（E-0328 §2.1 加选门；E-0340 单击入门链 `FUN_6f377400` 同读位）。
2. **写口＝CUnit::SetSelectable(bool)**：
   - CUnit vftable `0x6fa4a704` slot `+0xA0` → `FUN_6f67a8c0`（21 条 asm 全核）：`cmp [ebp+8],0`；非零支 `or [esi+0x20],2`（`0x6f67a8cc`）、`pop esi; ret 4`；零支 `and [esi+0x20],0xfffffffd`（`0x6f67a8d5`）＋`call [vt+0x190](0,0)`＋`call 0x6f35a200` 后 `ret 4`。
   - CSelectable vftable `0x6fa4a118` slot `+0xA0` → `FUN_6f635dc0`（基类同形：`or [ecx+0x20],2`／`and ~2`，`ret 4`）；另有同形 `FUN_6f24cdd0`。
   - **极性闭合**：参数 bool 非 0 ⇒ 置位（可选）；0 ⇒ 清位（不可选）。
3. **初值＝不可选**：CSelectable 基类构造 `FUN_6f6324f0`（CUnit ctor `FUN_6f643580` 首调）在 `0x6f632547` 明确 `mov dword [edi+0x20],0`；`FUN_6f643580` 全 220 行、`FUN_6f66c930` 初始化器 622 行、`FUN_6f65a140` 创建体均无对 bit1 的写（初始化器 `in_ECX[0xa0]` 实为 `+0x280` 分类位族，非可选位）；`FUN_6f630f20` 创建工厂只调 `vt+0x8c(4,0,0)` 设类型。**新单位 `[+0x20]&2` 创建期清零，须运行期由 setter 置位。**
4. **排除误判**：全 `.text` 字节扫得 30 处 `+0x20` bit1 写/清站；`FUN_6f24d8a0`（12 玩家槽共享视野聚合，`this=CPlayerWar3`）写的是 `[player+0x20]&2`（E-0250 增补二十八已闭合），与单位可选位非同域；`FUN_6f66b0d1`/`0x6f6b5939` 等多为能力/单位带域，宿主未闭合。`ShowUnit 0x6f1f7e70` 走 `vt+0x80/0xd0` 显隐支，不含可选位置位。
5. **产品侧域纠偏前提**：`unit_selectable_flag` 现以 `class_bits_248 & 2`（`[unit+0x248]` 分类位）承载，与真实 `[unit+0x20]` 非同域，靠 `set_unit_class_bits` 显式注入；`UnitAttrRecord`／`UnitRecord` 均未建模 `[+0x20]` 独立可选域。

## 未决项（仍未闭合，按项目规则归取证窗，不臆造）

1. **运行期置位向量**：真实地图上「谁调用 `CUnit::SetSelectable(true)` 使单位可选」仍未取证——是 objdb/单位类型记录 `selectable` 字段在创建后传入、还是某放置/显隐路径置位、抑或 `UnitAddAbility`／蝗虫类能力清位，均无体级登记（`CDestructableDatabase.+0x118 selectable` 是可破坏物域，非单位）。缺口 C 原文要求取证窗闭合此项后方可落运行期供给。
2. 鼠标命中→选择的生产接线（`FUN_6f37a620` 点选谓词／`FUN_6f377400` 选入臂→`SelectionState`）产品侧未接通（沿第三刀未决 5）。
3. 对象有效性：`SelectUnit` 产品 `alive` 仅查 `!removed`，未核 `[agl+0x20]==0`／死亡位。

## 决策边界（须用户裁决）

写方与极性已闭合，但「运行期供给向量」未闭合。用户令明禁「全局放开可选旗／地图硬编码绕过」。故本刀**不擅自**把 `unit_selectable_flag` 改成恒真或按类型硬编码置位。三条候选路径需用户择一：
- A：继续静态取证闭合置位向量（推荐，合项目铁律），闭合后再落码；
- B：授权另开取证窗投 REA job 闭合（写码窗不投新 job）；
- C：用户以明示指令放宽口径（当前任务书未见此授权，不默认）。

## 第四刀补记（运行期置位向量已定位到创建链，跨 E-0278 承载语义）

沿创建链继续静态取证，定位到缺口 C 的置位向量：

- 创建体 `FUN_6f65a140`（`CreateUnit` 工厂 `FUN_6f630f20` 调用）尾段 `0x6f65a426: call FUN_6f88e130`。
- `FUN_6f88e130` 逐句核（创建上下文）：`[esi+0x5c]&0x100` 死亡/移除位门、`vt+0x114&0x10` 门、`vt+0xec owner==0xc ∧ [unit+0x248]&4 非 SUMMONED` 中立招募支……⑧ `0x6f88e1d4: test [esi+0x5c],4; jne 收尾` → `or [esi+0x5c],4` → `push 1; call FUN_6f6608c0(unit,1)`（`0x6f88e1e0/e2`）→ 早退 `0x6f88e1ea`。
- `FUN_6f6608c0` 完整体逐句核：`this` 掩码对 `[+0x1e0]&[+0x1dc]` → `FUN_6f044150` 迭代解出对象 `esi`（句柄门 `FUN_6f037350` + `[eax+0x20]!=0` + `[eax+0x54]` 解析，即 CSelectable/CUnit 对象）→ `[esi+0x3c]≤0` → flag=1 支 `or [esi+0x20],2` + `vt+0xc8` → `[esi+0x28]&[esi+0x24]` 子掩码续迭代。**旗写目标是被解析出的对象本体的 `+0x20` bit1。**
- 结论：创建链里存在 `FUN_6f88e130 → FUN_6f6608c0(unit,1) → or [unit+0x20],2` 的置位路径（门控＝`[unit+0x5c]&4==0` 且 `&0x100==0` 等），这是缺口 C「谁置可选位」的直接证据，非全局放开、非地图硬编码。

**跨窗语义问题（须谨慎）**：产品已建模这条链（`native/units/guard.rs`：`recycle_guard_position_6f892d20` / `guard_flags_walk_6f6608c0` / `guard_refresh_6f88e130`），但 `guard_flags_walk_6f6608c0` 的置位落在 `rec.ability_flags_20[*ab]`（E-0278 定谳的「能力成员旗域」），而引擎 `or [esi+0x20],2` 的目标是句柄解析出的对象本体。二者是否同一实体（能力 vs 单位选区链成员）牵涉 E-0278 既有承载语义，**不在本写码窗推翻**。按项目规则登记为跨窗消费项：由 E-0278/E-0328 取证窗裁定 item 实体身份后，再决定把 `FUN_6f6608c0(unit,1)` 的置位同时/改写到单位可选域 `unit_selectable_flag`，并与 `SelectUnit` 门读数接通。

据此缺口 C 的「写方＋极性＋置位向量」三段证据均已取得静态对拍；唯一未决收敛为「产品侧 item 实体身份与承载域归属」这一跨窗语义裁定，不再是取证空缺。

## 验证结果

本刀纯静态取证＋文档登记，零产品码改动；未跑测试/`cargo check`（无触及面）。`.local/dis_sel.py` 等分析脚本为工作件，不入仓。

## 账目

- 本记录（第四刀）追加；用户裁决走方案一（最合规）：写消费注记＋提请取证窗裁定，严格分窗，裁定前不落码、不去 ignore。
- 第四刀文档登记（方案一交付）：`docs/evidence/e0328.md` 追加缺口 C 取证闭合注记（写方/极性/初值/置位向量＋提请裁定）；`docs/evidence/e0278.md` 追加 FUN_6f6608c0 item 实体身份复核提请裁定注记；`docs/tracks/tr-battle.md` 待取证行挂号⑥；`docs/DOTA_STATUS.md` §3 两行＋§8 更新。均为追加/原位注记，未改证据原文、未改索引行、未改 crates。
- 零 crates 改动、零 REA job、零新 E-ID、零测试（无触及面）；全量未跑（多窗口令）。`.local/dis_sel.py` 等静态分析脚本为工作件，不入仓。


---

# 第五刀（2026-12-17 续棒）：酒馆模型外观＝UnitUI modelScale＋SetUnitColor 显式队色场景承载

## 目标

承接用户令「酒馆显示的还是不对，这个还没有改完」：DotA 真图菜单 Play 后十二座酒馆的绘制变换缩放与队色按证据承载（E-0323 增补 OPENING-A 事实 B：`Units\UnitUI.slk` 行级 `modelScale=0.7`＋十二处 `SetUnitColor` 队色表）。契约 brief＝`.zcode/plans/dota-tavern-appearance-20261217.md`（场景变换读 modelScale 缺列/非法沿用单位缩放；队色用脚本已记录有效色、下标缺席沿 owner 推导；改色复用模型缓存不改变单位归属）。

## 对账

- 开工 `git fetch`：HEAD＝e55f6a04（origin/main＝3d6bc1cd；本地领先四笔＝空选三笔＋第四刀）。落库前重 fetch 另行核。
- 外观刀在途稿消化（前棒盘面稿逐件核接）：产品四件（`world_build.rs`／`entity_model_source.rs`／`world_scene.rs`／`world_state.rs`）与触及五测试件（各补 `team_color: None` 字段初始化）主体已在稿；本窗接手补＝rustfmt 四件归一（含 `world_build.rs` cover_index 闭包——空选刀已落库行顺带归一）＋`SceneInstance.team` 字段注记补正（显式色优先新承载）＋验证与文书。
- **陈旧基伪影处置**：`.zcode/plans/dota-tavern-w-20261217.md` 盘面＝第四刀提交前旧稿（BLOBFILE 提交不回写工作树·HEAD＝e55f6a04 定稿「方案一」文案），已 `git checkout --` 恢复自 HEAD 后追记本刀；audio-tail75 三件 `??` 残影（4864c0ed 已落库同文件）零触碰。
- ListSessions：酒馆域唯一 idle 窗（昨夜），无活跃同域窗。
- 本刀零 REA 零启动；DotA 样本哈希门由真图测试自证（f7bbaad8…140c 实跑过）。

## 证据 ID

- E-0323 增补 OPENING-A 事实 B：12 类型＋占位 `file`＝`buildings\other\Tavern\Tavern`、`modelScale=0.7`、十二处 `SetUnitColor` 队色表（1/6/0/9/10/11×两列）。
- E-0318 U6：`SetUnitColor 0x6f1f7410`（vt+0x64→0x6f6a1200→尾跳 0x6f3599b0）；产品臂 `unit_attrs::appearance::set_unit_color`→`UnitAttrRecord.team_color` 既档。
- E-0264 增补④：owner→队色 `team_color_index` no-game 臂推导（本刀降为兜底路径，语义维持）。

## 资源/REA 依赖

零 REA job、零运行期、零 War3.exe 启动或 attach、零视觉判读。测试输入＝安装根 Game.dll＋四 MPQ＋DotA 样本（哈希门；语料缺席 skip）。

## 实现范围

- `render/entity_model_source.rs`：`UnitModelTable::model_scale`（UnitUI 行级 `modelScale`；缺列/解析失败/非有限/非正＝None→沿用单位缩放 1.0）。
- `world_state.rs`：`ScriptUnitFace.team_color`（单位属性记录投影，E-0318 U6）。
- `render/world_scene.rs`：`unit_models` 快照携带 `(UnitModelPath, modelScale)`；`unit_transform` 缩放＝`[scale;3]`（缺席 1.0）；`script_unit_team_index(owner, color)` 显式色优先（u32 化＋族计数 16 越谱滤）→owner 推导兜底（E-0264 增补④语义维持）；既有实例改色＝`script_unit_model` 换队色变体（ModelKey〔路径×队色〕缓存复用）且位姿不动；`team` 字段注记补正。
- 测试：`game_client` bin `dota_menu_play_submits_twelve_taverns_to_the_scene` 扩断言（缩放 [0.7;3]＋队色逐位＝脚本表＋改色 Some(9) 换变体 moved=0）；触及五测试件补 `team_color: None` 初始化。
- 零地图硬编码、零全局放开：队色全部来自脚本 `SetUnitColor` 运行期记录。

## 读数

真图启动件（菜单 Play 交接、帧推进同前刀）：十二座酒馆全部入绘制清单且视锥内、`transform.scale=[0.7;3]`、队色 {x∈{-7360,-7168}}×y∈{6464,6784,7104}→{1,6,0}、{x∈{-6848,-6656}}→{9,10,11} 与 E-0323 B 表逐位一致；改色 Some(9)→换模型变体、`diff.moved=0`、位姿不变。

## 未决项

1. 窗口像素整幅对拍（契约验收明列）＝真机/他机面。
2. 模型 TeamGlow/动画序列承载面未取（本刀只承载缩放＋队色）。
3. 第四刀沿留（可选旗承载域裁定）原样；E-0318 关系色域链运行期沿留原样。

## 验证结果

主目录、`TMP`/`TEMP` 指项目子目录；主树含他窗在途件零交集。

- `cargo check -p war3`：EXIT=0（注记补正前后两轮）。
- 定向六目标全 EXIT=0：world_scene_e0249 5/0、world_scene_e0281 4/0、world_scene_owner_team_e0264 2/0、game_hud_session_e0255 7/0、battle_unit_anim_integrate_e0332 12/0、game_client bin 12/0（含酒馆真图件）＝合计 42/0。全量未跑（多窗口令）。
- rustfmt 触及九件 `--edition 2021 --check`：CLEAN。

## 账目

- 产品四件＋触及五测试件＋本记录（HEAD 恢复后追加）＋外观契 brief 新件＋`docs/DOTA_STATUS.md`（§3 酒馆呈现行＋§8 核对记录）＋`docs/evidence/e0323.md`（消费注记八）＋`docs/evidence/e0318.md`（消费注记）＋`docs/evidence/e0264.md`（消费注记十二）。
- EVIDENCE.md/TRACKS.md 索引 token、tr-* 前沿行、对局台账、e0323 事实 B 原文零触碰；audio-tail75 残影零触碰。
- 工作件（文书脚本）留 `.local/dota-tavern-w/` 不入仓。


---

# 第六刀（2026-12-17 续棒）：世界展示序列选序＋实例路 GEOA 可见度门＝酒馆彩色板清除

## 目标

承接用户令「酒馆显示的还是不对」＋真机截图：开局视场六块巨大队色板（TeamColor 纯色）盖住酒馆区。根因（机械取证钉死）：酒馆模型 `Tavern.mdx` part0＝4 顶点 Portrait 专用巨板（KGAO 轨 Stand 1/Stand Work/Death=0、仅 Portrait -1=255），世界实例发射核 `emit_instances` 未接 `geoset_alpha.visible` 门（hud-consolefix R329 沿留②）→ Portrait 板在世界照画。同报「画面不可以移动」＝镜头平移输入链缺口（见未决②）。

## 对账

- 开工 fetch：HEAD＝8d80e518（origin/main＝c5da420a；HUD 选中态 8d80e518 本地未推——本刀提交后连带推送）。班中他窗在途：购买域（tick_exec/purchase 组）与 battle-settleval 取证组零触碰零卷入。
- 调查探针（真图场景转储，定稿前删除）：①全场景逐模型 KGAO 键表＋逐序列域字节；②门可见性矩阵（seq0×墙钟采样点）。定谳三件：酒馆 part0＝Portrait 板；MoonWell/HuntersHall/Ziggurat seq0=Birth 且出生域起点键 alpha=0——**naive 门（seq0@帧0）会让三种建筑整件消失**（22+11+2 实例）；Ziggurat P1/P2=MoonWell P0/P1=HuntersHall P0..P2 在 Stand 域无键＝缺省 255 可见。

## 证据 ID

- E-0274 事实③④：帧字节≠0 绘制门（本刀接入实例路；菜单路既有）。
- E-0303 契约 3/5＋第 52 轮契约 7：KGAO 采样缺省 1.0（域内无键）/量化式；消费端＝色基条目 +3。
- E-0306 事实⑲：匹配核＋词表（`crate::seqreq` 已落码）——选序单一源消费。
- E-0336 ⑥：出生→站立两路——世界静态实例展示态＝Stand 终态的模型级承载依据。

## 资源/REA 依赖

零 REA job、零 War3.exe 启动/attach、零视觉判读。测试输入＝安装根＋DotA 样本（哈希门）。

## 实现范围

- `render/model3d/draw.rs`：`emit_instances` 接入 GEOA 门（与 `render()` 同式同源——`skip` 掩码帧字节 0 跳过；渲染器上下文 `active_sequence`/`anim_frame_ms`/`anim_globals` 由帧动画步写入）。
- `render/world_scene/gpu.rs`：新纯函数 `world_display_sequence(&[Sequence])`（E-0306 匹配核请求词 "stand"；候选登记序首个＝确定性，运行期 RNG 抽取沿留；无匹配=保持 SEQS[0]）——`WorldModelsGpu::build` 构造渲染器时 `set_active_sequence`。`render/world_scene.rs` 导出。
- 测试：world_build bin 新件 `dota_world_display_sequence_gates_geoa_hidden_parts`（真图启动：四焦点模型选序锚＋酒馆 Portrait 板隐藏锚＋三建筑主体 Stand 域可见锚＋全场景零整件消失哨兵）。

## 读数

- 选序：Tavern=0（Stand 1）/MoonWell=2/HuntersHall=1/Ziggurat=1；无 Stand 模型保持 seq0。
- 门效果：酒馆 6 变体 hidden={part0}（Portrait 板除）；MoonWell hidden={P2 portrait 件}；Ziggurat hidden={P0＋升级/攻击专用件 3..9}、主体 P1/P2 可见；HuntersHall hidden={P3..P6}、主体可见；全场景零整件消失。
- 回归：定向十套件 57/0（world_scene_e0249/e0281/owner_team/threemaps、render_frame3d/game_frame、battle_unit_anim_integrate_e0332、menu_band_order_e0274、world_material_r329、game_hud_world_e0209）＋game_client bin 13/0（含既有酒馆真图件）＋evidence_index_format 6/0。

## 未决项

1. 镜头移动（用户同报）：输入→平移链三层缺口在档——①`WinitInputHost::vk_of` 不映射方向键（winit KeyCode→VK 表无箭头键）；②`CameraPanTick` 输入源＝E-0213 未决①（方向码最终写站＝运行期沿留，R346⑨a「产品不造方向码输入源」）；③`InputCommandBus::apply_pans_to_camera`／`camera_pan_to` 零生产 caller。归输入/相机域取证窗闭合输入起源后接线，本写码窗不造输入源。
2. 逐实例 GEOA 门（姿态实例按自身序列求值）＝渲染器上下文门的精化，沿留（battle-unit-anim-integrate 沿留原文同域）。
3. 世界实例序列承载＝模型级 Stand 静态近似；逐实例 Birth→Stand 状态机归 E-0332 域。
4. GEOA 分数 alpha（0<byte<255 的半透明施加）实例路不调制（part_colors alpha=1.0 既有承载，E-0303 层 alpha 通道沿留同域）。

## 验证结果

主目录、`TMP`/`TEMP` 指项目子目录；主树含他窗在途件（购买域＋battle-settleval 取证组）零触碰。

- `cargo check -p war3` EXIT=0；rustfmt 触及四件 `--edition 2021 --check` CLEAN。
- 新验收件＋定向回归读数见「读数」节；全量未跑（多窗口令）。

## 账目

- 产品三件（`model3d/draw.rs`、`world_scene/gpu.rs`、`world_scene.rs` 导出行）＋bin 测试一件（world_build.rs 新验收件）。
- `docs/DOTA_STATUS.md`（§8 核对记录；§3 酒馆呈现行前刀已载板除语义不重改）＋`docs/evidence/e0274.md`（消费注记）＋`docs/evidence/e0306.md`（消费注记）＋本记录追记。
- EVIDENCE.md/TRACKS.md 索引 token、tr-* 前沿行、battle 台账（他窗在途）零触碰。
- 工作件（探针迭代、键表转储、文书脚本）留 `.local/dota-tavern-w/` 不入仓。
