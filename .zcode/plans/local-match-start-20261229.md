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

## 采集接续准备

- 复核 E-0001、E-0212、E-0130 的两份目标二进制与三图 SHA-256，均与作业单一致。Hyper-V 未发现来宾，Windows Sandbox 功能禁用，当前 PowerShell 无远程会话。复用 E-0012/E-0018 的窗口化主窗创建参数跑 x86 对照，`STARTF_USEPOSITION` 的默认桌面主窗从创建到首次显示均在 `y=-30000`。显式私有桌面以及独立非交互窗口站仍返回 `0xc0000142`。原版错误框和辅助窗的首帧离屏未获验证，本轮只运行了自制对照程序。原始输出见 `.local/local-match-start-20261229/window-control/`。
- 查库命中 E-0342 E3/G/K、E-0064、E-0167、E-0177 与 E-0344 P5，修订外部 `D:/tools/war3-runtime-ws/local_start_capture.py`。复用 `frametree.Walker`、`maplist.read_items`、`.local/e0342d/probe.py` 的 TLS 与队列读取，修正 CGameWar3 内联玩家表和槽序范围，增加以虚表校验的 CLoading 读数。历史三份 C 样本中的 `slotobjs` 撤作投影证据。采样前校验二进制和地图身份，分开记录活动队首及池残项，直进在 Game.dll 可读即开始轮询。按 E-0104 既有输入对照，对局内输入改由另一台机器上的司机实按，驱动保留 Esc 菜单模态变化。
- 采样器显式接收隔离副本、探针和新日志路径，启动通道改为获准采集机的默认桌面，当前开发机校验先于哈希和创建进程。采样器 SHA-256 `56d8d1c2d7ff58386e2f2594505b01f5b2cd5ecb1453394a2165ad40c53bc968`，外部源码按纪律不入仓。三图哈希、DotA 带点号名称、内联玩家表、52B 槽序、CLoading、NetClient 两个位及 CNetSession 字段均通过离线向量核验，当前主机拒绝分支复核通过。
- 他机脚本包 `.local/local-match-start-20261229/capture-driver.zip` 含 8 份 Python 源文件，SHA-256 `790422b2e3afa7d971a7017a0b246a9465a095198feaeb619d42fb597daffb7e`。包内文件语法和 ZIP 完整性通过，包内入口拒绝本机可见启动。三份 E-0342/E-0344 摘要复算通过，`cargo test -p war3 --test evidence_index_format` 通过 6/6。
- 本轮仍缺获准的 Windows 采集机或其 JSONL 回传。按作业单先补 Booty Bay 两路，再补 Lost Temple、DotA 两路。E-0342 K2/K3、E-0344 P5 的运行时因果与脚本初始投影仍待样本。零新 REA job，零 crates 改动，全量未跑（多窗口令）。

## 本机 Booty Bay 两入口采样

- 用户许可本次 Booty Bay 窗口模式短时可见。隔离副本每轮通过两二进制与地图哈希核对，复用 E-0342 L 采样驱动的只读字段及 E-0344 活动会话锚点。初次菜单运行在地图显示名匹配阶段停止，复试按 E-0212 的 `Booty Bay` 显示名选中并完成 Play。各轮收尾后确认无原版进程残留。
- 直进和菜单的记录态 4 首见时间分别为启动后 4.484523 秒、12.898132 秒，后者距 Play 3.772821 秒。末次采样时钟分别为 24175、24350 ms。装载阶段没有自动按键。两路未观测到 Esc 模态切换，首次有效对局输入仍待验证。
- 归档三份原始日志与 E-0342 M、E-0344 P5 续采，详见 `evidence/experiments/e0342m-booty-bay-local-window.md`。两路覆盖会话态 4/6/7、参与者链、完成位、CLoading 本机槽、会话描述符和 9B 条目。直进比菜单多捕获一类 `0x1b` 池残项。仍待证完整解包分支、首次有效完成调用点、脚本投影时点以及 Lost Temple 和 DotA 两入口。零新 REA job，零 crates 改动。
- 三份 gzip 原始日志及解压 SHA-256 全部复核，按日志核对两路会话状态、槽带、玩家字段和队列项通过。`cargo test -p war3 --test evidence_index_format` 通过 6/6，全量未跑（多窗口令）。

## 写码续接：装载完成报告与槽带预解包

- 认领 `glue::loadingpump` 的完成报告、`glue::teamsetup::slot_table` 的解包校验及同域调用方和测试。公共项目录已查，复用 `LoadingScreenRt::pump_case2`、`LoadingEvent::Completed`、`validate_slot_records` 和 `SlotRecord9B`，保留 `SlotRecordBand` 投影自己的活跃数、总数等值门。架构 O-2 的文件拆分候选不随本次更改扩大职责。
- 证据契约 E-0342 K2/K3、M、E-0344 P5：目标和 Booty Bay 原文件哈希与 E-0342 M 作业单相同。按 `0x6f2cdbb5/0x6f2cdbbe` 的分支合流和 E-0271 原始 `out-20261118071227-e270e-followup-k9f1.json` 复核，完成体拆定时器，只有两道进度门都开才投满进度，所有调用均走 `0x6f2cdbcf` 完成报告。测试覆盖装载旗关、会话查询关、全开和 case1 块 D 两段进度顺序。通知表示报告调用，发送结果仍由会话门判定。
- `0x6f2834d0` 读数和 `3b c2 77 ed` 指令给出 `count != 0 && count >= byte[band + 0x11]`，占位和 pid 判据沿用既有实现。测试用 Booty Bay 两条 9B 实录覆盖相等门，用额外一条未占位记录覆盖 count 大于声明值，以及声明值大于 count 和空带的拒绝，确保负样本实际越过数量门后才测占位字段。
- 正式入口还需要 `6f283540` 的运行时描述符字段、`6f280690` 选用的槽带和关联表生产，以及装载完成回调到 LOOP 回执。既有 `ChainJoin` 和记录消费侧已在场，`WorldAssemblyStepper` 当前仅在诊断入口供给记录。Booty Bay 日志用于校核，原版实例的指针、时钟与描述符快照不可直接作为产品常量。
- 定向验证：`cargo check -p war3 --bin game_client` 通过；`loadingpump` 16/16、`loading_hold` 3/3、`menuflow::tests::loading` 1/1、`gamesetup_slot_table_e0287` 9/9、`slot55_loading_band_e0287b` 23/23、`evidence_index_format` 6/6、启用 DotA 语料的 `game_client local_ready` 4/4。全量未跑（多窗口令）。

## 写码续接：NetClient 本机完成报告与回执

- 认领 `world_entry::local_ready` 的 NetClient 发端和收端。目标 `War3.exe`、`Game.dll`、Booty Bay 再核 SHA-256 与 E-0342 M 一致。查库命中 E-0342 J3/K3、E-0344 事实 4/P5、E-0325 事实⑦、E-0341 EV14③、E-0287 事实⑬。沿用 `LocalReadyEdge`、`game_ready_record` 和 `TcpW3gsPacket`。LAN 客机的 `try_send_loaded` 使用持图门，和当前 CLoading 槽匹配报告的契约不同。`world_entry` 在 O-5 已有依赖边清单，未引入新的相互依赖。
- 证据契约：`6f30ecf0 → 6f863cc0` 收到匹配当前会话槽的完成报告，且 NetClient 在 6、存在本机记录、已发位清，置 `0x10000` 并交出 `0x23` 空载荷。`6f860d70` 收 `0x08` 后在状态 6 按 pid 查参与链，重复和本机未发时均不写。首次确认置 bit0，先把 pid 交给 `0x18` 玩家完成通知，再复用 `6f859e60` 全员判据。最后一人确认时产生 `0x1c` 单条记录并切到 7。发送位来自本机记录，允许参与链空时发包，空链回执无效。
- 记录头也按 E-0342 D2 与 E-0219 定谳③校核。`6f30b8c0` 给 `6f30b940` 的首参为 `0x1c`、末参为 `1`，后者原样转交 `6f30fbb0`，它把二者写到记录 `+0x14/+0x15`。复用既有 `ChainRecord`，验收加入记录头与 Booty Bay 的本机派发槽 `0`，泵槽和记录类型分别断言。
- 验收输入：实录本机槽 0、pid 1、NetClient 状态 4/6/7；模拟错槽、早到回执、未知 pid、空链、非本机 pid、重复发包和回执。验证 `0x23`/`0x08` 线格式、首个匹配回执通知顺序、一次 `0x1c` 及状态 3→4 与后续走时。使用显式上游读数复用测试驱动，Router/LOOP 生产链、`0x18` 观察者投递和正式入口描述符与槽带仍待接入。
- 定向验证：`cargo check -p war3 --bin game_client` 通过。强制 DotA 语料的 `game_client local_ready` 4/4，`world_entry_e0231` 11/11、`world_entry_script_e0231` 14/14、`menu_lan_ingame_e0325` 5/5、`evidence_index_format` 6/6。E-0344 和 E-0342 摘要 `--check` 均通过，原始结果复核 `6f863cc0`、`6f860d70`、`6f859e60`、`6f30b940` 和 `6f30fbb0`。三图两入口的默认开跑停点仍是 `WorldInitialized / GAME_STATE_NONE`，`0x1b` 来源缺。零新 REA job，未运行原版，全量未跑（多窗口令）。

## 写码续接：建房应答与倒计时记录

- 认领本地 LOOP 成功支的 NetClient/Router 记录供给、0x10 共用写入文法与 `world_entry_e0231` 定向验收。公共项目录和 O-2/O-5 已查。沿用 `replay::GameCreateInfo` 的字段顺序及 C 串和长度块写入、`netcmd::ChainRecord`、`glue::w3gs` 的帧与倒计时包、`LocalReadyEdge` 交接。O-2 的世界装配文件拆分归其原范围。
- 证据契约 E-0342 I/J/M、E-0344 事实 3/P5、E-0341 EV2/EV3、E-0219 typed 0x10：匹配当前已配对会话的 0x02，NetClient 状态 <3 且 pid 在 1..=容量时，记入本机 pid，置 4，产出内容完整的 0x10。按 E-0342 I2，描述符尾字的 0x100 控制槽位。两入口分别响应送达码 0xe 与 1，kind 1 且槽匹配，同时 NetClient 位于 4/5 时，发 0x20、dword 0。已匹配会话的 Router 房主且非观察者，Router 状态 <3 时，原状态 <2 先发 0x0a，再置 3 并发 0x0b。匹配流的 0x0a/0x0b 分别在状态 <5/<6 置 5/6，发 0x1a/0x1b。记录头沿用 D2 的 type 与置位泵旗。
- 验收用 E-0342 M 的两条 142B 活动 0x10 队首逐字节核对，覆盖同一地图不同 stat 串，二进制串由原始采样提供。查验错会话、非法 pid、错送达码、错 kind/槽、截断请求、观察者与非房主、重复倒计时，检查 NetClient 会话态和 CNetSession 记录态分别变化，以及已接线模型的 0x1b 到 0x1c 交接。本轮 War3.exe/Game.dll 和隔离副本地图 SHA-256 均与 E-0342 M 一致，191 个 PE 窗与 3 个 cb2 派发项复核通过。
- 模型起点是已配对流、已解码 0x02 与显式描述符。0x1d 请求、0x02 传输及事件调度归后续配对接线。按 E-0287 事实㊱ 和 E-0342 K 的未决项保留地图派生字段、身份及槽带生产缺口，启动记录接收侧仍使用现有 `ChainJoin` 宿主接缝。Booty Bay 槽 0 与既有 Live latch 的独立门继续验收。

## 验证结果（建房应答续接）

- 新增 `world_entry::local_start`，消费已配对的 0x02 pid，生成 E-0219 形 0x10 GameCreate，按 E-0342 J2/J4 校验两入口送达码，生成 0x20 dword=0 倒计时请求，并消费 0x0a/0x0b 为 0x1a/0x1b 记录。
- Booty Bay 两路活动 0x10 载荷均按实录 SHA-256 钉值通过，Skirmish 与 `-loadfile` 分别为 `cc8807dc68553dbfdc3ce0343a10fa35d02f466e35e3cd5ea0c7344ab191f24a` 与 `1d52e2724c5418b56da99ab7bdaf1430fce2be5414cd188e9f27f41bb0237d4b`。同一测试覆盖错误会话、pid、送达码、kind、槽、观察者、重复请求及后续 0x1c 走时。
- 定向验证通过：`cargo check -p war3 --bin game_client`，`cargo test -p war3 --test chain_live_e0231 --test replay_record_e0214 --test world_entry_e0231`（10/10、8/8、12/12），`WAR3_REQUIRE_DOTA_CORPUS=1 cargo test -p war3 --bin game_client local_ready`（4/4）。全量未跑（多窗口令）。
- 正式菜单/直进入口尚未接入该模块，仍保留地图派生描述符、槽带和 0x1d/0x02 LOOP 收发的显式供给边界。
