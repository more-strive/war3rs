# 本地对局默认开跑取证（2026-12-29）

## 目标与范围

以 `9170b7a90` 为基点，沿 E-0342/E-0344 补齐普通 Skirmish Play 和启动 `-loadfile` 地图分支的开跑输入，为正式入口提供 GameCreate、GameStart、GameReady 以及脚本玩家槽的来源。最终验收需经两入口分别加载 melee 和自定义地图，验证脚本初始化、持续走时和第一条有效输入。录入静态证据和当前产品停点，正式行为接线留给独立写码窗。

## 原始输入与证据

- 对照 E-0001 的本地基准。Game.dll SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，DotA v6.83d 地图 `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c`。
- 复用 E-0190/E-0212 地图入口、E-0229/E-0287 观察者、E-0338 装载链、E-0341/E-0344 LOOP 会话。共享 spool 的两份归档结果和对应 job 见 E-0342 增补 I；解析器复用 E-0344 的 PE 区段映射。工作中未投新 REA job，未启动或探测原版进程。
- E-0342 I/J 记录 `0x1d → 0x02(pid=1) → 记录 0x10`、`0x20(dword 0) → 0x0b → 记录 0x1b(kind=1)`，并转引 E-0344 的 `0x23 → 0x08 → 记录 0x1c`。普通 Skirmish 和 CTestGameSetup 的观察者分别消费送达码 `0xe` 与 `1`，两条地图支的本地槽旗 `0x100` 为清。旧 H 与 E-0344 入口矩阵随结果勘正。
- E-0342 K 复用 E-0109/E-0287/E-0341/E-0231 的 GS 带、NetClient 组件和记录派发锚，核对预载 → 本机写入 → 启动回调读回 → 校验/重建 → 玩家投影。原版的本机提交、远端 `0x19` 回调和启动重建各有写站。对照 E-0064/E-0271 核对装载屏五处完成调用点及各自条件。

## 写码接口与待证项

- 复用 `world_entry::local_ready::{LocalReadyParticipant, LocalReadyEdge, game_ready_record}`、`netsession` 的既有记录处理，以及 `WorldEntryChain::install_slot_record_band`。与 `world_build.rs` 的诊断入口相比，正式路径需要真实描述符、会话与完成回执的供给。参与者集合取自 NetClient 链，脚本玩家槽取 E-0342 G 的 9B 记录、槽序及玩家查表。
- 槽带来源要按样本确认。E-0287 的 `GameSetupSlots::rebuild` 可复用槽收集与重建语义，`MapLobbyMeta.initial_slots` 是当前 LAN 大厅的初始条目，直接接入会缺少会话写入和查询所需的玩家标识。产品槽带契约复用 `SlotRecord9B`、`SlotRecordBand`。现有 `validate_slot_records` 的长度上界与本次核对的 `6f2834c0` 预解码检查极性相反。正式接线前须核对两者的调用契约，保留原版两道门的独立语义。
- 屏幕侧检查 `glue::loadingpump::LoadingScreenRt::pump_case2` 与 `menuflow::loading_hold::LoadingHold`。复用完成体时，满进度投递按装载模式控制，完成报告经独立的本机槽和 NetClient 门。增补 C 的原版样本在屏 1 已能到记录态 4。
- 待证输入为两路首次有效完成回调、pid 与会话态及 `0x10/0x1b/0x1c` 生产时序，描述符与 9B 槽数据的原版读数、首次解包分支及其与脚本初始化的顺序。补证后复核空链、拒绝和重复回执，再验证两入口的正常对局。保存态和录像另走对应证据面。

## 验证结果

- `python -I evidence/parsers/probe_e0342_start_records.py --write`、`--check` 均通过。191 个 PE 字节窗、3 个 cb2 派发项，摘要 SHA-256 `63df43b32f091aeb8c5e9f9015f3a43fb9a8ac91fb7aeb5c4437e5aa5cd30fe7`。
- `cargo test -p war3 --test evidence_index_format` 通过 6/6。
- 启用 `WAR3_REQUIRE_DOTA_CORPUS=1` 后，`cargo test -p war3 --bin game_client local_ready_product_entries_blocked_three_maps -- --nocapture` 通过 1/1。Booty Bay、Lost Temple 和 DotA v6.83d 的两种产品入口均加载并运行脚本初始化，随后停在 `WorldInitialized / GAME_STATE_NONE`，走时、tick 和记录数均为 0，报告 `GameStart0x1bRecordSource`。该测试验证的是当前停点。日志 `.local/local-match-start-20261229/product-entries.log`。
- 同样启用 DotA 语料，`cargo test -p war3 --bin game_client local_ready` 通过 4/4，覆盖上述两入口及已有显式记录、回执和走时门用例。
- 主菜单 WARP 回归另记于 `.zcode/plans/menu-panel-alpha-fix-20261201.md`。全量未跑（多窗口令）。

## 运行期续查（2026-12-29）

- 复用 `mpq::Archive::read_file`、`mpq::crypt::CryptTable` 和 E-0212/E-0130 的源档记录备齐三图。历史 `inst_melee/Maps/FrozenThrone/(8)Battleground.w3m` 与 `war3.mpq:(2)BootyBay.w3m` 逐字节 SHA-256 一致。原版地图容器身份和旧启动别名已录入 E-0342 L。
- Windows 独立桌面 + 5ms 巡视 `y=-30000` 通过 Tk 和 32 位 `winver.exe` 对照。三次原版试跑未到主窗口，带退出码的两次均为 `0xc0000142`，无读取进程或按键，结束无残留。外部启动器和准备好的只读采样器在 `D:/tools/war3-runtime-ws/`，本次失败记录 `evidence/experiments/e0342-local-start-desktop-block.md`。Windows 具体失败模块未定位。当前机器旧启动器只在窗口可见后移走，因此没有用原版复跑该方案。
- 已有原始输入复核见 E-0342 L。Booty Bay 两路均在屏 1 观测到状态 4 并继续走时，直接载图试跑没有按键。旧 DotA 两次高频涉 `0x10` 队首和 `0x1c` 池残项；`0x1b` 来自独立的菜单样本，只记录观察到的条目与时间顺序。
- 仍需可按运行纪律启动原版的环境补两路完整描述符、9B 槽带与玩家号映射、NetClient 位变化、首次完成发端、脚本初始投影及第一条有效输入。Booty Bay 常规原名路径、Lost Temple 两路和 DotA `-loadfile` 须补采。E-0228 历史 DotA `-loadfile` 有 9/9 静默回落记录，需复现分类后决定这一格的产品期望。
- 本次新增实验记录、历史采样解析摘要和证据状态导航。无 crates 改动，无新 REA job。运行期解析器 `--write` 与 `--check` 同哈希 `0938d0d7a61a03e5e2668462c2fef925c226ab0f3c08bdeb86194095fd3e69bc`。E-0342 C/F/I–K 和 E-0344 的摘要复查均通过，`cargo test -p war3 --test evidence_index_format` 通过 6/6。全量未跑（多窗口令）。

## 提交后启动排查（2026-12-29）

- E-0342 I–L 已提交 `f15844255`。主菜单 WARP 回归已独立提交 `cfa7fdc0d`，提交前复跑 3/3 和 1/1。
- 复用 E-0001/E-0034 的启动壳装载链。ETW 在 `0xc0000142` 退出前记录 35 次映像加载，未见 `Game.dll`。原版依赖的 `user32.dll` 可独立复现桌面对照差异：默认桌面启动成功，当前私有桌面以加载错误退出。采集方法和原始记录哈希见 `evidence/experiments/e0342-local-start-desktop-block.md`。未取得 P5/K2/K3 新读数。
- 移交采集作业单 `evidence/experiments/e0342-local-start-capture-procedure.md`。用同基线的 Booty Bay 先走两入口，确认完整槽位与回执字段后再串行采 Lost Temple 和 DotA。先观察自然完成，只有受控对照样本才在装载屏发送空格。默认产品接线等待补齐样本。全量未跑（多窗口令）。
- 复核 ETW 摘录 72 条目标进程事件、35 条映像加载和退出码 `0xc0000142`，E-0342 L 历史摘要 `--check` 通过。原版进程和 ETW 会话均已收尾。
