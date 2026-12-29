# 本地对局默认开跑取证（2026-12-29）

## 三图入口停点回归契约

- 目标为区分预期拒绝与意外装载失败。依赖 E-0001、E-0342 M/N 的安装档、三图哈希和装载字段，不新增 REA。以下为当前客户端支持范围的测试，不裁决原版行为。
- 菜单交接和直接载图均要求 Booty Bay 成功建立会话配置，Lost Temple 命中双槽近战限制，DotA 命中自定义装载屏限制。跳过配置、其他错误、装配阶段重复或提前结束均应失败。沿用既有时钟和回执断言。

- 实现范围仅测试。复用 game_client/world_build.rs 的 WorldAssemblyStepper、LocalMatchSetup::load 现有错误和 local_ready_tests.rs 的 sha256_file、Archive、FrameInput。tests/common 无装配阶段助手。测试构建保留拒绝原因，三图独立临时目录、独立用例，逐步核对装配至 Ready。未改运行行为。
- 验证结果：cargo check -p war3 --bin game_client --bin war3_game 通过。WAR3_REQUIRE_DOTA_CORPUS=1 的 game_client local_ready 共 2 通过、4 失败。Booty Bay、Lost Temple 两入口分别走时和命中预期限制。四项 DotA 均在身份断言失败，未验证装载分支。testdata 同名文件 8218959B，SHA-256 326d7ea8fb2bf20bd540259ebc3e80d398cf1be79fe1827691927c9008107495，E-0342 N 要求 8230219B、f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c。保留身份断言，待匹配样本。local_ready_tests.rs 格式检查通过，world_build.rs 既有格式差异未改。全量未跑（多窗口令）。

### 本机 DotA 重打包语料复核

- 用户确认可用本地地图。E-0212 第 6 项已核对两容器头、档参数与 11 个成员，E-0130 登记本机身份。前述等待换样解除。仅在地图内容测试使用两份已知 SHA-256，未知容器仍拒绝，标准图仍为各自单哈希。E-0342 N 的录像及容器字节结论不外推。
- 验收输入为本机 326d7ea8…，预期通过身份校验并执行原先的开局、时钟、菜单断言。复用 tests/game_client_dota_entry_e0211.rs 的 DOTA_SHA256 和 sha256_file，不修改游戏行为。

- 补充 E-0323 已记录的嵌套脚本差异。11 个成员相同不涵盖全部脚本。将 game_session_e0212 的对应关系提到 tests/common/dota_identity.rs，入口与会话共用 script_bytes，f7bbaad8… 为 3169637B，326d7ea8… 为 3026043B。game_client 三图、开局、菜单同用 DOTA_SHA256。旧容器本轮未实跑。
- 强制语料验证：game_client 定向 10/10（含未知身份拒绝），game_client_dota_entry_e0211 3/3，game_session_e0212 11/11，mapload_e0212 11/11。对应客户端和入口、会话 cargo check 通过。全量未跑（多窗口令）。DotA 两入口确认自定义装载屏限制，仍停在 WorldInitialized。未启动原版，无新 REA。

### 本地会话诊断分类

- 目标仅为客户端诊断。复用 E-0342 M/N、E-0212 与既有 local_match::LocalMatchSetup::load 检查顺序。StartError 属配置成功后的启动错误，不混用。Booty Bay 不应拒绝，Lost Temple 和 DotA 分别报告槽位布局、自定义装载屏限制。缺失文件不得误报为限制。保留原日志前缀及详细信息，补入口与原因码，不修改放行条件、时钟、资源或原版行为。无新 REA。

- local_match.rs 新增 SetupError，world_build.rs 复用 origin_label 输出原因码，local_ready_tests.rs 直接核对类型。cargo check -p war3 --bin game_client 通过；强制本地语料的入口、菜单和缺图定向测试 9/9；其中三图与缺图复跑 4/4，实读 menu-play/loadfile 均为 DotA unsupported-loading-screen、Lost Temple unsupported-slot-layout。缺图为 resource-error。未决为两图正式开局。全量未跑（多窗口令）。

### 多玩家声明与装载完成交接

- E-0212、E-0287、E-0342 M/N、E-0344。目标为分离地图声明与会话占用，收敛菜单和同步入口的完成报告消费。三图用户编号依次为 0/1、0..3、1..5 与 7..11；不得压缩空号，重复、缺字段、越界及计数不符应拒绝。自定义屏标记独立于槽数。glue::mapinfo::parse_map_lobby_meta 有大厅缺省与截断，不能用于严格验证。复用 W3iPlayer、glue::teamsetup::NGS_CAPACITY_GATE 与现有 rebuild。无新 REA。
- 验收：错槽和无会话不提交，成功仅提交一次，重复报告不触发帧。同步入口保留调用方消费首帧，菜单在收到回执后消费零时长帧，时钟只在后续推进。E-0342 N 未给出两图各入口最终占用、初投影及自定义装载完成时机，不把录像或静态脚本当实局，不开放未证分支。

- 实现：local_match::DeclaredUsers 严格保留输入顺序及编号，standard_players 单独限制已证配置。world_build::WorldLaunch::submit_loading_completion 共用原 LocalMatchLoading::report，菜单 phase.rs 和同步 launch_world 仅成功后清除等待对象。复用 MapArchive、parse_w3i_info 和 FrameInput。两图尚停 WorldInitialized，未跑可见窗口。
- 验证：两个客户端 cargo check 通过。强制本地语料，game_client 开局及菜单定向 10/10、game_client_entry 8/8、gamesetup_slot_table_e0287 9/9、loading_screen_e0165_e0238_e0338 5/5、world_entry_e0231 12/12。slot55_loading_band_e0287b 初跑 22/23，E-0287 增补二摘要工作树 CRLF 17862B，LF 17642B 与 HEAD 同哈希 6fd8fb06…68e341。tests/common 无换行工具，team_header_e0287::read_lf 会删除孤立 CR，此处仅 CRLF 转 LF，沿用 common::sha256 和原期望，复跑 23/23。全量未跑（多窗口令）。

### 菜单点击到会话的三图回归

- 核对 E-0338、E-0229、E-0212、E-0342 M/N 与 E-0323，补齐手工构造 PlayHandoff 之前的测试段。菜单偏好选图、真实控件点击后只交接一次，同一路径传到 LoadSession，玩家数和声明顺序符合两人、四人和十人样本，DotA 按容器核对内嵌脚本长度。无新 REA，无生产行为改动。
- 复用 menuflow/tests.rs 的 assemble_menu、click_control、dispatched、SeamWorldStartHost 和 tests/common/dota_identity.rs。tests/common 无同约束临时盘助手，采用独占目录和作用域清理，放在项目 .local 下。脚本编译器专用样本的字数及函数数不外推。

- 实现位置 crates/war3/src/menuflow/tests.rs。play_map_sessions 对照 world_build.rs，菜单用 LoadPolicy::MENU_PLAY，直接用默认策略。前者此时尚未读脚本，后者检查 DotA 脚本 3026043B。菜单扫描由测试提供单项，控件事件与 LoadSession 使用现有实现。两入口玩家记录整表对齐不等于会话最终占用一致。
- 验证：强制本地语料、单线程 war3 --lib 指定菜单三图、e0338_entry_skirmish_play_loadchain_acceptance 与身份测试共 6/6，cargo check -p war3 --lib 通过，git diff --check 通过。全量未跑（多窗口令）。本机未找到 E-0342 N 新四路采样，未改两图正式开局限制。未验证可见窗口。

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

## 写码续接：完整 GameCreate 记录消费

- 范围为 `replay::records` 的 0x10 共用读器、`netcmd::CommandRecordChain` 的派发、`world_entry` 的入座路由和定向回归。复用已核对的 C 串与长度块定界，以及 `netsession::join` 的写站语义。已查公共项目录与 O-2/O-5。本轮基线 War3.exe 和 Game.dll SHA-256 与 E-0001 一致。
- 契约取 E-0219 typed 0x10、E-0342 H1/I2/J1/M。复读 `out-20261119105640-e0219h3-strread-60mc.json` 的 `6f83e9b0/6f83e840` 和 `out-20261113124901-e0209g-producers-followup-2pbm.json` 的 `6f306e60`。0x10 先完成变长字段定界。描述符三段原始 C 串写入固定字段，尾部两个 dword 分开写入，最后的会话 id 留在描述符之外。未序列化的 C 串尾部空隙用零表示。kind 1 的完整记录经 0x10 站写状态 1、描述符和 `(pid-1)|0x80` 网槽字节。槽选择取描述符 +0xb4 的 0x100 位。四字节诊断记录沿用显式参数，畸形扩展载荷不派发。
- 验收用已有 E-0342 M 两路 Booty Bay 载荷的 142B 哈希向量，校核描述符、PID 1 的网槽字节 0x80、记录态 JOINED 和实际本机槽 0。补测截断、字段越限、尾旗置位和四字节诊断兼容。完整玩家身份表及退出清理、地图派生描述符、脚本槽带生产和首次有效加载回执仍是独立输入边界。
- 两路完整记录均在无 `set_chain_join` 的条件下进入 JOINED，逐字节校对两段尾字和三段 C 串的位置。遍历各前缀截断（四字节为既有诊断格式），并测长度块越限、显式旗与载荷冲突和 0x100 置位向量。继续经倒计时、装载报告和回执进入 PLAYING，时钟推进。PID 映射只实现已消费的网槽字节，完整身份表和查找写入待后续接线。
- `cargo check -p war3 --bin game_client --bin war3_game` 通过。定向通过 `chain_live_e0231` 10/10、`replay_record_e0214` 8/8、`world_entry_e0231` 12/12、`netsession_e0231` 11/11、`replay_playback_e0214` 8/8、启用 DotA 语料的 `game_client local_ready` 4/4。全量未跑（多窗口令）。
- 正式 Skirmish Play 和 `--map` 的三图回归仍停在 WorldInitialized，缺默认建房与后续记录来源。现有 `evaluate_chain` 的 `in_game_0610 == 1` 仅适配选槽 1 的已有产品诊断路径，普通开局样本槽为 0。下一步需用 E-0342 M 对合本地槽 0 发端的世界就绪条件，厘清它与脚本玩家槽、产品 Live 相位的各自来源，再将正式描述符和 LOOP 收发接进共同装配入口。

## 写码续接：本地 LOOP 建房收发

- 认领 `glue::w3gs` 的本地建房帧、`world_entry::local_start` 的单对流成功/拒绝分支及定向测试。复用 `frame_packet`、`try_split_frame`、已有 LE/C 串读器、`LocalStartClient::receive_create_reply`、`route_countdown_request` 与下游记录处理。已核对公共项目录及 O-2/O-5。两份目标文件 SHA-256 与 E-0001 一致。
- 契约取 E-0342 I/J1、E-0341 EV6/EV12/EV16、E-0344 事实 2–3。复读 `out-20261117114921-e0265f-statetrans-t380.json`、`out-20261212090252-ev24-a-opnames-oa1c.json`、`out-20261212090723-ev24-d-followups-4zdd.json`、`out-20261213052641-ev36-e-readers-dfm5.json` 与 `out-20261212034307-ev22b-display-face-pldu.json`，以基准 Game.dll PE .text 字节复核叶子体。无新 REA job。
- `6f866970/6f865e30` 的上行 `0x1d` 包含模板编号、模板键、请求原字、客户端 game id（四个 u32 LE），以及 `6f83f530/6f83e9b0/6f83d410` 的含 NUL 至多 16B 玩家名、u8 数据长度与至多 8B 数据。客户端 game id 在 `6f860ede` 写到请求结构 +0xc。
- `6f871bfa` 已绑定则跳过，`6f871c19` 严格解码失败则无应答。有效帧经 `6f871c2d/c47/c7b` 匹配非零模板编号与键，再由 `6f871d83/d86` 校验 Provider 结果。拒绝回复 `6f868c70 → 6f866d00` 为无载荷 `0x03`，客户端 `6f85f780` 无状态变化。成功写房主 PID 1，房间态 1；`6f871e41..e67` 从 Router 房间取编号和 +0xdc，带 PID 与回调源的 16B 地址；`6f866d10/6f866220` 收发 `0x02` 的 u32 LE、u32 LE、u8、16B，严格消费。客户端按流绑定的客户端 id 匹配会话，远端房间编号另存。Provider 检查结果、房间分配结果和来流地址由调用方提供。
- 验收向量分两层。静态字节向量覆盖 0x1d 四字顺序、非 UTF-8/最大长度身份、无 NUL/超长/截断/尾字节拒绝，以及 0x02 的 29B 总长和 0x03 的 4B 总长。已配对模型用不同的客户端 id 与 Router 房间编号，覆盖模板未命中、Provider 不匹配、重复建房、错流与非法 PID。E-0342 M 的两条 Booty Bay 142B 实录仍校对记录 SHA-256，并经既有倒计时和回执持续走时。原版采样未直接记录 0x1d/0x02 线上报文，字节向量按静态字段顺序构造。
- 正式入口的地图描述符和 9B 槽带生产、Provider/房间分配接入、首次有效装载回执来源继续沿 E-0342 J3/J4/K3 跟进。E-0342 F 的 0x4009007f 一次性通道与 0x1c 记录消费分开，正式槽 0 的 Live 观测接线独立验收。
- Router 装载回执复用 E-0325 事实⑦与 E-0342 J3 的 `6f8737f0/6f87385f/6f86e0f0`。同一配对流仅在房间态 3 接受首个 0x23，置房主完成位并回 0x08，重复不回。验收覆盖提前报告、正常回执及重发。Router 全员装载后的启动通知另有后续分支，本轮接到 0x08 即交现有客户端完成判据。
- 两条 Booty Bay 用例从编码后的建房请求和 Router 应答开始。生成的 0x10 与两路实录哈希一致，后续经 0x20、0x0a/0x0b、0x23、0x08 和 0x1c 到 PLAYING 并走时。正式 Skirmish Play / `--map` 的三图回归仍停在 WorldInitialized / GAME_STATE_NONE。
- 定向通过 `cargo check -p war3 --bin game_client --bin war3_game`（game_client 既有 12 条 warning）、`glue::w3gs::tests` 15/15、`chain_live_e0231` 10/10、`menu_chatroom_countdown_e0341` 25/25、`world_entry_e0231` 12/12、启用 DotA 语料的 `game_client local_ready` 4/4。E-0342 证据解析 `--check` 通过 191 个 PE 字节窗和 3 个派发项。日志 `.local/local-match-start-20261229/loop-create-*-tests.log`。无原版运行，全量未跑（多窗口令）。

## 写码续接：正式入口描述符、槽带和装载报告

- 认领 game_client 正式 Skirmish Play 与 --map 的本地开局编排，以及共用的校验和、statString、CLoading 完成边沿接缝。复用 ChainScriptStore、load_script_unit、parse_w3i_info、GameSetupSlots/SlotRecord9B、validate_slot_records、SlotRecordBand、LocalStartClient/Router、WorldEntryChain 的记录分发与 LoadingScreenRt。按 O-2 将本地编排单列模块。
- 基线 War3.exe、Game.dll SHA-256 已与 E-0001 对合。按 E-0212 A4、E-0211 J3、E-0287 ㉙/㊱、E-0342 I/J/K/M、E-0344 P5，核对 6f1c0680、6f1cccc0、6f283540、6f287628、6f2da1de、6f282b40、6f283ca0 和两份 Booty Bay 原始记录。校验流为 common.j、blizzard.j、小端 0x03f1379e、地图脚本及在档校验文件。描述符取安装 GlobalStrings.fdf、W3I 两尺寸、入口高级旗、双校验和。J4 的 6f282dd0 返回值位于速度之后、高级旗参数位，0x38 是直接载图预载/请求读数。正式向量采用两入口活动记录中的高级旗与尾旗。
- 验收以 E-0342 M 的完整 142B GameCreate 载荷、两条 9B 原始记录、PID 1 到网槽字节 0x80、STATE_3 且时钟为零、完成报告一次入队 0x1c、帧消费后 PLAYING 并走时为界。满进度与完成报告分开。正式槽 0 的记录态与诊断 Live latch 分开。自定义与四人标准图的完整槽带、原版首次完成调用点及脚本初投影的精确时点留待原始样本对拍。

## 实现与边界

- `game_client/local_match.rs` 接入两入口的进程内 LOOP 配对。建房记录 0x10 落站后，按地图玩家号收集槽序，经 `GameSetupSlots::rebuild` 和 `occupy_default_local_slot` 生成玩家和电脑记录并写入会话槽 0。0x1b 到 STATE_3 后读回该槽带，经解包校验和 `SlotRecordBand` 投影，再消费世界启动请求。按 Game.dll `0x6f282c5d..0x6f282c7d` 复核非固定分支的队伍和残障 getter，`0x6f282cf1..0x6f282d2b` 限定电脑尾臂。地图玩家号供给 HUD、脚本及相机。
- 使用安装档生效链的 `UI\FrameDef\GlobalStrings.fdf` 中 `LOCAL_GAME`。原版 Booty Bay 两路用户名及创建者均为 `WorldEdit`，产品复用 `mapload::loadchain_flow::TEST_PHASE_MARKER` 供给该身份。安装资源的 `LOCAL_PLAYER` 是 21 字节本地化回退，通用运行期昵称来源仍待证。Skirmish 描述符清除禁用观察者控件打包出的 `0x30` 选择位，默认高级旗 `0x648` 与实录一致。直接载图高级旗为 `0x02008000`。会话编号由单局 LOOP 配对提供，槽带动态尾字由装配期单调毫秒供给。
- 托管菜单在正式 GameStart 后放行装载屏预算泵，同步入口调用同一个标准装载屏 case1 块 D。两者均从 `LoadingScreenRt` 取一次完成报告，经 0x23 → 0x08 → 0x1c 推进记录态和时钟。0x4009007f 的脚本定时器等一次性注册通道、原版首次有效完成调用点及首条有效输入仍待独立验收。本轮支持 W3I 两个标准用户槽、标准近战旗和标准装载屏。Lost Temple 与 DotA 两路依旧停在 WorldInitialized，完整槽带和脚本初投影留待样本。

## 定向验证

- Booty Bay 两路产品生成的 142B 载荷 SHA-256 分别为 `cc8807dc68553dbfdc3ce0343a10fa35d02f466e35e3cd5ea0c7344ab191f24a` 与 `1d52e2724c5418b56da99ab7bdaf1430fce2be5414cd188e9f27f41bb0237d4b`。两条 9B 记录为 `016402000000600164`、`006402010101600164`。验证错槽拒绝、回执去重、0x1c 入队及帧消费、STATE_3 零时钟到 PLAYING 走时。正式 `--map` 子进程在预算 4 帧内收一次回执并推进 9 个 game tick。
- `cargo check -p war3 --bin game_client --bin war3_game` 通过。启用 DotA 语料的 `game_client local_ready` 4/4，`game_client_entry` 8/8，`game_client_script bin_booty_effective_chain_main_completes` 1/1，`menu_play_handoff_reaches_load_session_and_world_entry_chain` 1/1。装载泵、窗口停留泵和 W3GS 测试分别 16/16、3/3、15/15。
- 记录与装载相关套件通过。按运行顺序，`chain_live_e0231` 10/10，`gamesetup_slot_table_e0287` 9/9，`loading_screen_e0165_e0238_e0338` 5/5，`mapload_e0212` 11/11，`netsession_e0231` 11/11，`replay_record_e0214` 8/8，`slot55_loading_band_e0287b` 23/23，`world_entry_e0231` 12/12。E-0342 解析器 `--check` 复核 191 个 PE 窗与 3 个派发项。日志见 `.local/local-match-start-20261229/local-*.log`。
- Skirmish 菜单点击到 Play 交接、装载泵和世界装配各有定向回归，实际可见窗口从菜单切到对局待验。本次写码未运行或探测原版，无新 REA job。全量未跑（多窗口令）。

## 取证续接：Lost Temple 与 DotA 四路开局

- 本轮以 `e1875f649` 为基点，补两图的描述符输入、槽带及玩家初投影证据。复核 E-0001 的 War3.exe、Game.dll 与 E-0342 N 两张目标地图的 SHA-256。复用 E-0212 刀15 的 `parse_w3i`、E-0130 的 `Arch`、E-0219 H 的 typed reader，以及 E-0212 A4 的地图校验成员顺序。Lost Temple 以 `War3x.mpq:(4)LostTemple.w3m` 为准，E-0287 ㉘同名 `.w3x` 属另一份地图。DotA 的 W3I 声明 `LoadingScreen.mdx`，装载面选支引用 E-0165 增补事实③。
- E-0342 N 登记两图的 W3I 和 JASS `config` 输入，并核对 E-0214 事实③、E-0210 G 的 `6f3117b0` 录像拷贝站。独立 DotA `LastReplay.w3g` 的地图两项校验值与语料重算一致，录像 `0x19` 提供 97B 槽带和十条 9B 原值。发起入口不可追溯。历史 DotA 菜单只有 127B 活动 `0x10` 队首与走时，未存载荷。玩家脚本声明、网络槽带及玩家对象最终值须分别取证。
- 采集包 `.local/local-match-start-20261229/capture-driver-maps.zip` 含 8 份 Python 文件，SHA-256 `99dba2340eedeae8e80884c2feccb90a7e55e4ca5c057342a2c0316352645ac2`。外部主驱动 `D:/tools/war3-runtime-ws/local_start_capture_20261229_maps.py`，SHA-256 `53c220c245aa0d4e6031cf28bb73da96677be706de94743acaeeaa6652e4eff7`。复用 `frametree.Walker`、`maplist.read_items`、历史环境探针的队列读取和 E-0342 M 的轮询。新增 E-0287 ㉙/㉚ 的 NGS 双表、E-0342 K2 的会话 PID 表、E-0342 E3/G 的逐玩家字段读数与 `--no-esc` 的自然装载模式。PID 查表沿 `6f30c21c` 的 `pool + node + 4`，已用模拟内存核对命中、同桶后继、未命中、不可读和空表。
- 按[采集作业单](../../evidence/experiments/e0342-local-start-capture-procedure.md)在获准 Windows 采集机跑 Lost Temple 与 DotA 的 Play、`-loadfile` 四路。当前缺采集机或 JSONL 回传，尚未取得两图入口配对的活动 `0x10`、GameStart 前后槽带、玩家初投影、首次有效完成发端及后续输入。若 DotA 直进回落菜单，保留实走分支。两图产品入口保留 `WorldInitialized` 停点。
- 定向验证：`probe_e0342_map_slots.py --check --replay`、`probe_e0342_local_start_runtime.py --check`、`probe_e0342_start_records.py --check` 均通过。记录解析复核 191 个 PE 字节窗和 3 个派发项。`cargo test -p war3 --test evidence_index_format` 通过 6/6。启用 DotA 语料的 `game_client local_ready_product_entries_three_maps` 通过 1/1，复核 Booty Bay 两路走时和其余四路停点。ZIP 完整性、8 份源码编译、解包入口 `--help` 和可见启动拒绝通过。无新增 REA job，无原版运行，无 crates 改动。全量未跑（多窗口令）。
