# 采集与生产系统消费刀（经济窗 w12，2026-11-18）

## 目标

让采集与生产由真实对象、能力与订单驱动，在同一世界状态中完成资源变化、验价、
扣账、队列推进、取消和完成（任务口径）。纯消费零新 REA job。

## 窗口与工程

- 窗口：采集与生产系统（w12 worktree，基 b9e03643；私有 index+独立
  CARGO_TARGET_DIR=D:/code/GameCode/war3rs-w12-target）。
- **w9 撞面实录**：本窗先建 w9；开工后发现并行窗 ev-motionchain-e0250 的在途
  改动（motion_chain.rs/motion_exec.rs/unit_orders.rs+计划档）落入 w9。处置=
  本窗刀面整体迁 w12，w9 还原为其纯在途态（production.rs checkout+world_runtime.rs
  我方 hunk 剥离+三新文件移除），零卷入零覆盖。
- 基准哈希复核：War3.exe `487622df…5e0f2`、Game.dll `e04d1716…d0c3a` 吻合。

## 证据 ID（全部在库消费，零新 job）

- **E-0256**（生产机械静态链）：§二门序/§三队列常量/§五验价与扣账原语/
  §六人口/§七科技/§八事件 12 锚——既有 `world_runtime/production`（ev-movexec
  刀7/9/10）复用；本窗新消费 §5.2/§5.3 raw 汇编（`out-…-e0256-u-asmcell`）+
  `e0258-g` dump 两体（入队扣账站 `0x6f3eeec0`/取消退款站 `0x6f3dd7e0`）+
  `e0256-d/0x6f029ec0.c`（FoodCeiling）。
- **E-0258**（资源采集链）：§二受理门/§三六段/§四金/§五木/§六载域/§七入账/
  §八打断——`world_runtime/harvest` 全式转录；dump `e0258-{a,k,n,g}` 体级复核。
- **E-0253**（71 名 native 契约）：§4 资源族（矿量=能力记录 +0x6c→产品承载
  `UnitRecord::resource_amount`；GetPlayerState ÷10 三站约定）。
- **E-0245** §6（SetPlayerState 四态 ×10）；E-0255 §2（HUD 读数链/除数形）；
  语料 common.j playerstate 常量表（`ev-r3-verdict_blizzardj.txt`）。

## 本刀勘误（三则，均已在详情档登记）

1. **e0256 §5.2 格位**：db90 尾部双写——余额=+0x50/+0x60（write-B 钳）、
   累计=+0x170/+0x180（write-A share≠0 独占）；原「金 +0x110」实为**维护费率格**
   （report 支头读；`(费率/分位)×amount/100`=upkeep 折减）。JASS 布局
   `cell[s]=state+0x40+s*0x10` 三点对合。
2. **e0256 §6 食物域**：+0x90=RAW 显示域（`FUN_6f23dac0` 汇编直加无缩放；
   ×10 四态={0xf,0x10}∪{1,2} 不含食物）。production.rs food_delta 勘正传导。
3. **e0258 §八.3「换类型静默结算」**：raw `0x6f3eda10.c` 直证 `do_fx=0 →
   goto 清尾`——**不入账、载荷丢弃**；「静默入账仍照常进账」读法不成立。

## 沿留闭合（二则）

- **e0256 沿留②**（训练/研究真扣账站）=`FUN_6f3eeec0`：门→**入队时负扣**
  （db10/db50(−价,0,0,0)）→预定格 ∓flag→槽写入（slot0 谓词/首空槽扫描）。
- **e0256 沿留④**（food cap 站）=`FUN_6f029ec0`：FoodCeiling 常量（override
  钳 [1,300]、默认表 DAT_6f951e90 未 dump=显式输入）；人口门 7=类型粮耗+
  占用>ceiling。

## 实现范围

- `world_runtime/economy.rs`（新）：PlayerLedger/Economy——db90 全式（report
  费率支/share 盟友递归 (share_amt,1,0,0)/write-A/write-B/统计键）+JASS 四态桥
  （SetPlayerState ×10+钳/GetPlayerState ÷10）+HUD `state_reader` 适配+
  food_delta RAW 域+峰值+`food_ceiling` 钳形。
- `world_runtime/harvest.rs`（新）：六段状态机（受理门 `accept_order` 四码/
  `type_gate`/`start_to_source` 订阅键组/`load` 单格+双钳+异类型丢弃/
  `gold_take` 驻留门+矿量钳+耗尽面两因/`lumber_chop` 节奏钳+计时重臂+树失效
  自然退出/`deposit` 正账全开→Economy 全链/`dropoff_arrival` 三条件门+拒复位/
  `stop` 禁打断位/`target_lost` 不复选）+`HarvestSystem::drive` 显式输入
  （ArrivedAtSource/ChopTimerFired/ReturnStarted/ArrivedAtDropoff/Stop）。
- `world_runtime/production_queue.rs`（新）：`enqueue`（验价透传→负扣→预定格→
  槽写入；研究单槽占用=QueueFull）、`cancel`（三率×+0x9c 位域分叉×slot0 特例×
  槽清除；退款=当前价×率/100 截断）、`target_order_gate`（7/3/0x15/0xdd）、
  `complete_head`（**显式完成承载**+12 事件锚记名+实体工厂回调）、`ProdEventKind`
  12 枚（vtable 锚）。
- `world_runtime/production.rs`（勘正传导）：food_delta ×10→RAW、deduct 0 扣
  返码→0（XOR EAX,EAX）、CostPair 补 PartialEq、两测同步。
- `world_runtime.rs`：三模块注册。
- `tests/economy_harvest_e0256_e0258.rs`（新，16 测）。

## 资源/REA 依赖

零新 REA job。消费 raw：`evidence/raw/out-20261117065130-e0256-u-asmcell-81n9.json`
（0x6f23db90 汇编全文）、`evidence/parsers/_dump/e0258-g/{0x6f3eeec0,0x6f3dd7e0}.c`、
`evidence/parsers/_dump/e0256-d/0x6f029ec0.c`、`evidence/parsers/_dump/e0258-{a,k,n}/*`、
语料 common.j 常量表（在库摘要）。

## 未决项（沿留，不猜不吞）

- e0256 ①（槽写入站 `6f3da830` 未 dump——模型=直接槽写）③（完成落位/农民
  释放）⑤（requirements 数据源——TechTree 依赖表=显式输入）⑥（12 事件发射站
  ——journal 锚记名承载，不接触发器）⑦（第二队列用途）⑪（分享表写方——表值=
  显式输入）⑫（+0x24c 峰值消费方）。
- e0258 ①（UD 侍僧链未取）②（矿侧 0xf 白名单）③（0x40000000 置位者/675070(5)
  量纲）④（Agld/Agmb 方向）⑤（树↔doo 放置域对照）⑥（6f668e40 返 3 映射）
  ⑦（载金/载木上限赋值站点——显式输入）。
- 采集移动到达=显式输入注入（E-0250 运动域对接=其窗公开接口；**手工注入的
  ArrivedAtSource 不称引擎驱动循环**）；生产推进站未证（e0256 负观察③）——
  complete_head=调用方显式完成输入承载，非引擎自驱。
- tick_exec/世界 tick 接线（采集/生产入 GameTick 泵）=后续刀（需 0xd01xx 事件
  键供给链取证——E-0250/E-0258 交界）。

## 验证结果（2026-11-18 实测，w12 隔离 target）

- `cargo check -p war3`：过（4 告警=他窗既有 unit_decay/production 风格告警）。
- 模块单测：`world_runtime::` 100/100（economy 10/harvest 9/production_queue 8/
  production 9+他窗既有）。
- e2e：`tests/economy_harvest_e0256_e0258` 16/16（采集六分支+生产七分支+账本三面）。
- 全量：`./war3rs.ps1 test` exit 0——253 套件全 ok、零失败；`./war3rs.ps1 build`
  exit 0（release 1m54s）。
- 索引纪律：`evidence_index_format` 5/5。

## 文档登记

- `docs/evidence/e0256.md` 增补段二（勘误二+沿留②④闭合+退款站语义）+消费注记三。
- `docs/evidence/e0258.md` 增补段（do_fx=0 勘误+消费刀）。
- `docs/EVIDENCE.md` E-0256/E-0258 两行（开发列+增补列 token）。
- `docs/TRACKS.md` 对局链轨道新增条目。
