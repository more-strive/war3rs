# war3rs

用 Rust 重构 Warcraft III 经典客户端，客户端表现层基于 Bevy。

**当前主线（2026-11-10 用户定案）：完整客户端分阶段重写，编辑器后置，服务端后置。**
优先通过 REA 复核原版资源与渲染链路，解决贴图不符和低帧率；再完成菜单、
操作、单机遭遇战、自定义地图、战役、存档与录像。完整阶段与验收见
[客户端重写路线](docs/CLIENT_REWRITE.md) 与 [ADR-0020](docs/adr/0020-client-first-rewrite.md)。
DotA 6.83d 保留为回归/压力地图。下文 M0–M6 为既有引擎成果，不代表客户端已还原。

架构设计见 [ARCHITECTURE.md](ARCHITECTURE.md)，已定决策见 [docs/adr/](docs/adr/)。

最新开发增量（2026-11-06）：**M4 收官 + M5 DoD 全过**——真图 `war3map.j` 全量装载执行
（4742 函数 / 3397 全局初始化、native 覆盖率 **99.95%**）；`serve_map_dod_four_piece_full_game`
（`#[ignore]` 长跑）跑出 **10+2 陪打 6.83d 整局 GameOver over TCP**（12 端 winner 一致、
命令延迟 **p50 6.2ms**、同局 `.w3r` 落盘），`dod_replay_parity_full_game` 从录像重建整局，
**519 检查点全过**、终局哈希/winner/tick 三对拍一致。同期 3D 渲染线 R0–R5（MDX 模型/
骨骼动画/粒子/飘带/风摆/地形过渡混合/阴影贴花/距离雾）落地；`§4.1` 体量门禁**豁免表清零**
（第一百二十三刀，`crates/*/src` 已无 >800 行文件）。

## 当前状态：M0–M5 收官，**M6 各线 v1**（模拟与陪打 AI 场景可经真客户端完成整局并出画面；迷雾/残影/隐身/真视语义齐备，录像可逐检查点复现）。十人真人完整操作与原版机制对拍仍未验收；详见 [分层验收](docs/acceptance.md)。

- [x] **M0** 读取链路：纯 Rust MPQ v1（ADR-0001）+ w3cli，DotA 6.83d 真图验收通过
- [x] **M2 地图段解析** w3formats 十个格式：`w3i` `w3e` `wpm` `wts` `doo` `shd` `w3o`
      （对象修改表）`mmp`（小地图）`w3r`（区域）`imp`（导入表）；
      真图可验证的全部在 DotA 6.83d 上验证，w3r/imp 无真图语料（保护图改名）仅合成测试
- [x] **整图装载**（w3map crate）：`Map::load(&archive)` 一次装载 17 段并聚合，
      `LoadReport` 如实区分 装载/缺席/损坏；坐标助手 `tile_of`/`pathing_cell_of`/
      `is_walkable`/`z_at`（wpm 网格与 w3e 共原点，DotA 实测验证）
- [x] **俯视图渲染** `map render`：高度/水/阴影/禁走/树木/出生点 → PNG
- [x] **M2 收官：对象数据合并**（w3objdata crate）——SLK 解析器（B 记录拆分、
      X/Y 结转、`K"_"` 注释格）+ `GameData` 四档级联（war3 → war3x → War3Patch →
      War3xLocal，后开覆盖，补丁版 AbilityData 828KB 实测胜出）+ 合并引擎
      （w3o 字段 4CC → 元数据行 → 底表行 parent → 列 field+等级，按 type 转型）；
      DotA 39424 条技能字段 **0 条未知**全部走通元数据链；w3b/w3d 修改全部
      解析到基值。实测实态：DotA 1364 个"标准段"技能修改里 1361 个是自定义
      A0xx 平铺进标准段（引擎按缺失建默认对象），孤儿是数据实态非 bug；
      w3b=可破坏物/w3d=装饰物/w3h=buff（经验证修正）
- [x] **M3 C/S 骨架** w3proto 线格式（20Hz、i16 量化、防截断/防巨包）
      → w3sim 确定性模拟（自制单路 3v3：决策/执行两拍、同 tick 伤害同时结算、
      id 序遍历即规范）→ w3server 会话（所有权校验、迷雾过滤、录像=命令流）；
      **★ 反开图第一枪**：泄漏测试三件套（几何 oracle 全量复核 + 隐藏实体
      完整记录字节级金丝雀 + 录像逐 tick 重放哈希一致）进测试；
      `w3cli sim` 无头打完一局（55s 游戏时长、4029 帧全过泄漏自检）
- [x] **M3 事件链修复**（v1.1）：可见性台账改为 **id 为键**（原按下标对齐，
      死者被清理后错位 → Died 事件全被吞，单局 0 条）。事件改为"一方可见即下发、
      不可见一方 id 脱敏为哨兵 0"；`Died.killer` 仅在攻击者可见时保留。
      oracle 扩到事件负载 + 增量重建一致性（`verify_snapshot_visibility` /
      `ViewAudit`）
- [x] **M3 传输**（w3net）：长度前缀 TCP（单帧上限 64 KiB、长度 0/超限即拒）、
      槽位由服务器分配（协议里没有玩家字段，伪造身份无从下手）、
      模拟任务与 I/O 分离、每连接有界队列 + `try_send`（慢客户端丢帧不阻塞模拟，
      丢帧后自动改发关键帧自愈）、命令带 `seq` 交对局层定序
- [x] **M3 增量快照**：实体级 delta（`removed` + 变化的 `upsert` + 事件），
      静止 tick 一个字节都不发；每 100 tick（5s）或丢帧后强制全量关键帧，
      且**按玩家错峰相位**（峰值突发 1945 B → 351 B）。
      实测单局下行 **339.5 KiB vs 逐 tick 全量 993.0 KiB（省 66%）**，
      折合 ~8 kbps/玩家量级（目标 <64 kbps）
- [x] **M3 命令定序下沉**：`Match::submit_seq` 让命令排队到 tick 边界、按
      `(player, seq)` 升序应用——提交顺序与到达顺序都不影响结果（有测试锁定），
      重复/倒退 seq 整批拒，重连归零
- [x] **M3 真客户端打完整一局（无头版）**：`w3proto::ClientView` 让客户端只凭下行字节
      重建世界；`Welcome` 带 `hero`（客户端因此知道自己指挥谁）；`w3cli client` 连服务器、
      用**只读视图**决策打完一局。集成测试 6 个真客户端走真 TCP 打到 GameOver，断言
      **同队视图逐帧一致**、命令零拒绝（约 1.3 s；Windows 定时器粒度 15.6 ms，
      测试用"每次唤醒推 20 tick"快进，下发仍逐 tick）
- [x] **M3 客户端隔离成为构建期约束**：`w3net` 的服务端在 `server` 特性后面，
      `default-features = false` 时 `cargo tree` 里没有 `w3server`/`w3sim`——
      "客户端进程里不存在权威世界"不再只是文档里的约定
- [x] **M3 录像落盘**（w3replay crate）：录像 = **命令流 + 哈希检查点**，不是逐帧画面。
      `W3RP v1` 格式（流式写、单文件 64 MiB 上限、FNV-1a 覆盖全文件，改一字节即拒）；
      `w3cli replay` 在全新世界上重放并逐检查点比哈希，**分叉时精确报出 tick**。
      实测单局（1100 tick / 55 s）**3954 字节（3.6 字节/tick）**，重放终局哈希逐位一致；
      服务端 `serve --replay-dir` 在终局自动落盘
- [x] **M3 渲染层**（w3render crate）：把 `ClientView` 画成画面，**渲染逻辑与 GPU 解耦**——
      `camera`（世界↔屏幕、剔除、跟随夹取）/ `terrain`（w3e → 位图：高度分位拉伸 +
      地表类型着色 + 3×3 众数去噪 + 坡度光照，只读必需段，保护图照样出图）/
      `scene`（ClientView → 绘制清单）/ `raster`（软件光栅化，CI 里出 PNG）四层全部
      **无 bevy 依赖**，`app` 才是 Bevy 0.19 上屏且与 headless 共用同一份 `Scene`。
      `cargo tree -p w3render` 里没有 `w3sim`/`w3server`——画面只能来自过滤后的视图
- [x] **M3 客户端输入**（w3render `input` 层）：左键选中、右键对敌攻击/对地移动、
      空格停止、F 回位。点选判定是纯几何（含遮挡顺序与地图边界夹取），所以能单测；
      画面侧给三样即时反馈——选中圆盘、落点涟漪、"已发出"HUD——因为命令要到下一个
      tick 才生效，这段空窗没有任何反馈的话，玩家会以为没点上而重复点
- [x] **M3 命令回执**（`ServerMsg::Rejected`）：服务端把拒因（越权/序号/配额/越界/
      已阵亡/无此单位）压成一个原因码下发，客户端 HUD 直显。此前命令被拒在客户端
      **完全不可见**——"点了没反应"和"服务器拒了"从画面上看是一回事
- [x] **M3 迷雾残影**（可见性 v1.2）：敌方**建筑**走出视野后以"最后所见"冻结显示
      （单位无残影，与原版一致；雾中阵亡的建筑，残影留到原址再次被照亮才清除）。
      实体记录加 1 B 残影位（19 B/条）；残影期间状态逐位冻结——**雾中被拆掉半血，
      你看到的还是满血**，这正是反开图的信息语义。泄漏审计随之升级：残影必须
      "确在雾中"且逐位等于最后一次实见（ViewAudit 从下行流自建基准对账），
      外加雾中实况记录的字节金丝雀。渲染层给残影压石灰色、不闪烁、**不可点选**
      （右键点残影是走过去，不是对一段记忆发起攻击）
- [x] **M3 单位美术资源**（w3formats `blp` + w3render/w3cli）：单位图标从游戏安装目录
      抽取（`--art`，按 war3→war3x→patch→local 级联，单张缺图只降级不报错）。
      BLP1 的 JPEG 变体实测为**共享表区 + 每 mip 自带帧头**——表区截至首个 SOF 标记
      （其后是清零的 SOF 占位填充），mip 数据自带真实尺寸/分量数，拼回完整 JPEG 再解；
      调色板变体（索引 + 逐像素 alpha）同期落地。渲染端 raster/bevy 共用 `Scene` 的
      美术表（类别×阵营 → 稳定索引）：有图走最近邻贴图，**阵营色退成底衬环**——
      满屏图标下"这是谁的兵"仍一眼可辨；残影带图按 0.55 α 压暗且不可点选；
      无图的类别自动回退色块，美术是增益不是门槛
- [x] **M3 隐身/真视**（可见性 v1.3）：每队 3 号英雄为**影袭者**（出生即永隐，攻击
      不破隐）；敌方隐身单位**不吃普通视野圈**，只吃真视圈（v0 = 古树自带 700）——
      贴脸也看不见，推到基地才现形；己方恒见自己的影袭者，且它照常给全队供视野。
      **攻击目标闸**：对隐身/雾外/残影/不存在目标的攻击指令一律 [`UnseenTarget`]
      同码拒绝——分码即泄漏（改包客户端挨个试探 id + 看拒绝分类 = 免费全图扫描）；
      小兵索敌同步无视隐身；机器人只打看得见的目标。泄漏审计升级：oracle 双圈
      重算 + "眼皮底下的隐形"字节金丝雀（隐身单位记录在敌方普通视野内也不得出现
      在下行）。代价：世界哈希纳入隐身位，旧录像检查点不再可比（命令流格式未动）
- [x] **M4 JASS 前端第一刀**（w3jass crate）：词法 → 语法 → AST，**零依赖**；
      方言对齐 pjass（1.26）：优先级 or < and < 比较 < 加减 < 乘除 < 一元，`$FF`/`0x`
      十六进制、`'AHwe'` 四字符码、`4.` 实数、`function NAME` 代码引用、`debug` 前缀、
      裸 `return` 后接行注释（demo.ai:152 实写）。**验收 = 官方语料全量零诊断**：
      TFT war3.mpq 的 common.j（71 类型/**791 native**/279 全局）、Blizzard.j
      （611 函数/1932 语句）、common.ai、demo.ai——统计精确锁定且经 grep 独立复核
      （common.j 有 141 条双空格对齐的 native，单空格 grep 会少数）。
      `w3cli jass <file|.j|地图>` 即时检查任意脚本。挖坑实录：DotA 6.83d 保护图
      名字表里没有根名 war3map.j——**已破**（见 M4 第八刀前的抽取线）：条目挂在
      `scripts\war3map.j`（引擎备用查找路径）、内容密钥却用裸名 `war3map.j` 推导、
      扇区位移 15 造"单扇区"假象；`Archive::read` 内建裸名密钥回退后真图脚本
      可读（3,169,637 B，w3mpq 合成往返 + w3cli 真图 e2e 双测试锁定）
- [x] **M4 JASS 前端第二刀：类型检查**（`w3jass::check`，语义对齐 pjass）：类型宇宙
      = 6 原语 + `type X extends Y` 子树（common.j 的 71 类型即类型表）；int→real
      单向隐转、handle 继承链可上行、null 除 boolean 通吃；二元/比较/等值运算逐条
      按 pjass misc.c 语义；编译期禁递归（声明先于使用，唯一环 = 自调用）；
      缺 return 流分析（顺序 OR / 分支 AND）。**关键分歧**：返回表达式**不做类型
      检查**——pjass 默认会拒、war3 编译器从不查（return bug 时代的血统，1.24+
      改为运行时零化而非拒绝）；铁证是随游戏发行的 Blizzard.j:5042（real→int）、
      :5231（widget→destructable 下转）pjass 都拒而游戏照装。验收 = [common.j+
      Blizzard.j] 与 [common.j+common.ai] 两个编译单元零语义诊断；demo.ai 是
      另一年代的演示（调 1.26 prelude 没有的 native、SetProduce 少给参数），
      语法层照收、类型层如实报 23 条。`w3cli jass <file> --game <安装目录>`
      按引擎装载顺序拼前奏（.j 配 common.j+Blizzard.j，.ai 配 common.j+common.ai）
- [x] **M4 第三刀：AST 解释器**（新 crate w3jassvm，依赖仅 w3jass）：装载 →
      全局初始化 → 按名调入口函数。**确定性**（handle 顺序分配、无哈希迭代
      参与执行——同脚本同结果，锁步录像的前提）与**有界性**（燃料预算 5000 万，
      每语句/调用各耗 1，对抗脚本死循环只得 `OutOfFuel`，挂不死服务器）是
      写进 crate 文档的两条纪律。语义对齐 1.26 运行时：int 32 位回绕、int
      除零/数组越界（0..=8191）报错、**错型返回零化**（return bug 修复语义，
      与类型检查层"返回不查"的决定配套）、and/or 短路、`debug` 语句不执行。
      native 注册表从 common.j/common.ai 签名自动生成，未实现者按返回类型给
      零值桩；真实现先补纯转换（R2S 固定 3 位小数、S2I 的 atoi 前缀语义）、
      creator 型（CreateTimer/CreateGroup/… 每调一新柄）、Player（稳定柄
      0x10000001 起，脚本里按柄比较天然正确）。**验收 = 官方语料装载执行**：
      [common.j+Blizzard.j] 580 全局初始化 + `InitBlizzardGlobals` +
      `InitBlizzard`（深水初始化链）零错误，双跑全局快照逐值相同；
      [common.j+common.ai] 636 全局零错误。`w3cli jass <file> --game <目录>
      --run InitBlizzardGlobals` 可复现（顺带打印原生调用 top 榜）
- [x] **M4 收官**（w3jass + w3jassvm + w3bridge）：前端（词法/语法/类型检查）→ AST 解释器
      （整数微秒时钟、燃料预算、错型返回零化）→ native 宿主（组/力/计时器/触发器/物品/英雄/
      玩家/游戏缓存/排行榜），真图 native 覆盖率 **99.95%**；真图脚本全链路：解析 4742 函数
      → 配前奏零语义诊断 → `init_globals` 3397 全局 → `config`/`main` 完整执行。
      `w3cli jass <地图> --game <目录> [--run main]` 即时检查/执行
- [x] **M5 DoD 全过**：`serve_map_dod_four_piece_full_game`（`#[ignore]`，~166s）——
      **10+2 陪打 6.83d 整局 GameOver over TCP**、12 端 winner 一致、命令延迟 p50 6.2ms、
      同局 `.w3r` 落盘；泄漏测试 8/8；`dod_replay_parity_full_game` 从录像重建整局，
      **519 检查点全过**、终局哈希/winner/tick 三对拍一致
- [ ] M6 余量：4.3 批量回归只到 v1（`不 desync` 未锁成断言）；两局真 1.26 语料在
      `testdata/replays`（本机当前缺席，跑前需补齐）
- [ ] M2 余量（按需）：Profile/Misc TXT 字段合并（名称/提示文本，等 M4/客户端要用时补）
- 注：6.83d 归档内**没有 war3mapUnits.doo/w3u/w3t/w3r/imp**（保护图改名，单位/物品/区域
      全由 JASS 生成）——M4（攻 war3map.j）因此是 DotA 全部实体数据的唯一来源

## 测试语料（testdata/）

`testdata/` 不入 git（.gitignore 三重排除：`/testdata`、`*.mpq`、`*.w3x`），由私有仓库
Release [`testdata-v1`](https://github.com/more-strive/war3rs/releases/tag/testdata-v1) 分发
（DotA 6.83d 地图 + 官方四 MPQ，共 ~1GB；Blizzard 资产，仅限协作者本地开发使用）。
新机器一条命令拉齐并校验：

```bash
brew install gh && gh auth login   # 一次性（Windows：winget install GitHub.cli）
bash scripts/fetch-testdata.sh     # 幂等：已就绪文件跳过，可断点续拉
```

清单与哈希见 `scripts/testdata-manifest.sha256`；语料缺席时依赖它的测试自动跳过
（所以裸仓库也能编译跑测试，只是 e2e corpus 部分为空转）。

## 常用命令

```powershell
cargo test --workspace                                # 全部测试（含 MPQ 写读往返 + 真图 e2e + 泄漏三件套）
cargo clippy --workspace --all-targets -- -D warnings  # CI 同款：含 clippy.toml 的确定性红线
cargo fmt --all --check                                # CI 同款
cargo run -p w3cli -- mpq info    "testdata/DotA v6.83d.w3x"
cargo run -p w3cli -- mpq list    "testdata/DotA v6.83d.w3x"
cargo run -p w3cli -- mpq extract "testdata/DotA v6.83d.w3x" war3mapMisc.txt -o out.txt
cargo run -p w3cli -- map load   "testdata/DotA v6.83d.w3x"   # 整图装载 + 逐段清单（w3map）
cargo run -p w3cli -- map info   "testdata/DotA v6.83d.w3x"   # w3i + wts：玩家/势力（名字已解析）
cargo run -p w3cli -- map terrain "testdata/DotA v6.83d.w3x"   # w3e：地形统计
cargo run -p w3cli -- map pathing "testdata/DotA v6.83d.w3x"   # wpm：寻路统计
cargo run -p w3cli -- map objects "testdata/DotA v6.83d.w3x"   # doo：装饰物统计
cargo run -p w3cli -- map shadow  "testdata/DotA v6.83d.w3x"   # shd：阴影统计
cargo run -p w3cli -- map minimap "testdata/DotA v6.83d.w3x"   # mmp：商店/出生点
cargo run -p w3cli -- map obj-data "testdata/DotA v6.83d.w3x" --file war3map.w3a  # 修改表
cargo run -p w3cli -- jass testdata/WarcraftIIIFrozenThrone/war3.mpq --name Scripts/common.j  # JASS 解析+统计（791 native）
cargo run -p w3cli -- jass 某地图.w3x                          # 地图主脚本诊断（根名缺失自动试 scripts\ 前缀）
cargo run -p w3cli -- jass 某地图.w3x --game testdata/WarcraftIIIFrozenThrone   # + 类型检查（自动拼 prelude）
cargo run -p w3cli -- jass 某地图.w3x --game testdata/WarcraftIIIFrozenThrone --run main   # + 装载执行（全局初始化后调 main）
cargo run -p w3cli -- objdata --game testdata/WarcraftIIIFrozenThrone --map "testdata/DotA v6.83d.w3x"            # 底表×修改表合并总览
cargo run -p w3cli -- objdata --game testdata/WarcraftIIIFrozenThrone --map "testdata/DotA v6.83d.w3x" --id Aamk   # 属性加成逐字段：基值 → 修改值
cargo run -p w3cli -- coverage "testdata/DotA v6.83d.w3x" --game testdata/WarcraftIIIFrozenThrone --chat=-ap --ticks 4000 # 挂单位目录、预热聊天注册后选模式并跑 200s，报告桩调用与累计创建单位
cargo run -p w3cli -- map render  "testdata/DotA v6.83d.w3x"                       # 俯视图 PNG → .w3cli-out/render.png
cargo run -p w3cli -- map render  "testdata/DotA v6.83d.w3x" -o dota.png --size 1024
cargo run -p w3cli -- sim                                    # 无头对局：机器人 3v3 打完一局（迷雾泄漏自检）
cargo run -p w3cli -- sim --max-ticks 5000                   # 同上，限定 tick 上限
cargo run -p w3cli -- sim --save-replay out.w3r              # 打完并落盘（写完立刻读回重放自校验）
cargo run -p w3cli -- sim --save-replay bug.w3r --checkpoint-every 1  # 逐 tick 记账，bug 精确到单 tick
cargo run -p w3cli -- replay out.w3r                         # 校验录像：重放并逐检查点比哈希（分叉即非零退出）
# 真客户端联调（三个终端）：先起服务器，再各连一个客户端
cargo run -p w3cli -- serve --addr 127.0.0.1:7777            # 20Hz 权威服务器（唯一持有世界）
cargo run -p w3cli -- serve --replay-dir replays             # 同上，终局自动把录像写进 replays/
cargo run -p w3cli -- client --addr 127.0.0.1:7777 --name 甲  # 连入并自动打（只读自己的视图）
cargo run -p w3cli -- client --addr 127.0.0.1:7777 --name 乙 --watch  # 只观战不发命令
# 渲染层（无 GPU 也能跑前两条；第三条要窗口）
cargo run -p w3cli -- bake "testdata/DotA v6.83d.w3x" -o dota-terrain.png  # 地形底图烘焙（只要 w3i/w3e）
cargo run -p w3cli -- render --ticks 600 --every 20 -o frames              # 无头跑一局，按 tick 出 PNG 帧
cargo run -p w3cli --features window -- watch --addr 127.0.0.1:7777        # 开窗口观战/操作
cargo run -p w3cli --features window -- watch --shot shot.png --shot-after 3  # 无人值守截图后退出
cargo run -p w3cli --features window -- watch --demo --shot shot.png      # 演示模式：自动选中英雄并下达移动命令
```

渲染层为什么值得单独一层：`Scene` 的推导完全不碰 GPU，所以 CI 能断言"英雄在视野内、
血条比例对、阵亡后不再出现、同一 tick 不重复飘字"；窗口与截图共享同一份 `Scene`，
画面不一致时能立刻判断是推导错还是上屏错。

输入层同理：`input::select` / `input::command` 是纯函数，"重叠单位点中谁""点地图边缘
会不会发出越界命令"都写在测试里，不用拿鼠标试。窗口热键：WASD/方向键平移、滚轮缩放、
左键选中、右键移动/攻击、空格停止、F 回位、Esc 退出。

## 注意

- **游戏资产不入库**：`testdata/`、`*.mpq`、`*.w3x` 均已 gitignore；测试地图
  （DotA v6.83d，社区免费发布物）需自行放入 `testdata/`
- 国内网络走 rsproxy 镜像（`.cargo/config.toml`）
- 经典 MPQ 仅 zlib 解压已实现；PKWARE DCL 等按需补（见 ADR-0001）
