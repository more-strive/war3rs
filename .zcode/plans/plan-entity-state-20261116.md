# 实体状态层台账（2026-11-16 起班；WorldPrelude/EntityStore/WorldEntities→GameTick 可消费）

## 目标

把既有实体三件（WorldPrelude 实体快照/EntityStore/world_entities 模型）变成
GameTick 可消费的实体状态层。多轮制：**每轮只闭合一个字段或一个状态转移**。
零行为红线全程：不实现移动/寻路/战斗/AI/动画/生命值变化。

改动面锁定（任务书）：仅 `entity_store.rs`/`world_entities.rs`/
`world_prelude.rs`/实体专项测试/本档。禁改 runtime_host/world_entry/lib.rs/
menu_preview（他窗在途面——本轮实测四窗并发：frame-driver/entity-render/
frame3d/input-consumable，lib/bin 多次被中途改红，验证走冻结树隔离）。

## 证据 ID（全部在库，纯消费零新取证）

- E-0229 增补十二（模板有效定义/Unresolved 面）+ 勘误三/消费注记五·六
  （doo 放置面 raw 承载、PLACEMENT_PENDING_FIELDS 未决清单）——静态投影
  单一源；
- E-0231 事实G（GAME_TICK 下游链止于定时器管理器域四步，**实体不在该链上**
  ——状态层=我方审计承载，TickObserved 是消费方审计戳，非引擎逐实体推进
  复刻；此边界写进三处模块头与本档）；
- 时戳口径=world_runtime `ts_ms: i32` 显式输入零墙钟（既有约定引用）。

## 第一轮（已闭合，2026-11-16）

闭合面=**一个状态转移（TickObserved 审计戳）+快照类型**：

1. EntityInstance 接入 WorldPrelude：`EntitySnapshot::instance/instances`
   （透传仓查询面）；
2. `EntityStateSnapshot`（world_entities.rs）：静态投影
   （entity_id/obj_id/template_id/source_file/unresolved）+审计域
   `EntityAuditState`（origin/last_tick/last_ts_ms/journal）——**零引擎
   运行期字段**（位置/生命/朝向=四族族对业务未开，不设字段）；
3. `EntityStateLayer`（entity_store.rs）：`from_parts` 装配+
   `on_game_tick(ts_ms)` 唯一转移（层 tick++/时戳/来源→GameTick/层+逐实体
   journal 追加；共享 seq 单调：物化→层尾→层 tick 行→逐实体戳）；
4. Unresolved 保持：快照未决清单=实例清单原样克隆，tick 戳不消解
   （w3u 路径 unam→Profile 虚带钉值断言）；
5. 异常台账四类（EntityAnomaly）：缺失定义/缺失放置（`PlacementRejectKind`
   结构化分流，装配处 `from_error` 单一源）+非法记录（doo 档级解析失败→
   IllegalRecord）+重复 ID（doo 来源实例按记录位分组，同位多次物化→
   DuplicateId **只记不拒**——仓侧同记录多次实例化=既有合法面，doo 套件⑦
   在档）；
6. 桥=`EntitySnapshot::state_layer()`（world_prelude.rs）：逐实例预铺快照+
   四类归一+静态仓克隆（仓装配后不可变，零双源漂移）。

### 实现范围

- `crates/war3/src/world_entities.rs`：StateOrigin/EntityJournalOp/
  EntityJournalEntry/EntityAuditState/EntityStateSnapshot（+模块头轮注）。
- `crates/war3/src/entity_store.rs`：EntityAnomaly/TickAuditReport/
  EntityStateLayer（+模块头轮注）。
- `crates/war3/src/world_prelude.rs`：PlacementRejectKind+PlacementReject.kind
  （from_error 分类单一源）/instance/instances/state_layer（+模块头轮注）。
- `crates/war3/tests/world_entity_state_e0229.rs`（新）：6 测——异常三类
  归一/重复只记不拒/审计戳四字段+journal seq 单调/静态面零改动+行为红线
  回执/Booty Bay 2011 全量投影+w3u 路径 Unresolved 跨 tick 保持。

### 未决项

1. 逐实体证据态字段（引擎侧实体运行期域）——四族族对业务语义未开
   （E-0231 新沿留 1），**有证前不设字段**（例外=第二轮 `engine_flat_id`
   观察位：E-0231 z2 证据锚+默认 None 注入制）；后续轮次逐字段闭合并在此
   登记证据 ID；
2. 记录级非法记录粒度：mapload 解析器全量校验无记录级失败形态——档级
   IllegalRecord 为当前粒度，记录级=解析面新证据后扩展；
3. MissingPlacement 装配触发面：装配迭代下标恒在记录区内，仅防御性在册
   （结构化承载已备）；
4. GameTick 实际接线（runtime_host/tick_runtime 持有/驱动）归集成窗——
   本轮只交付可消费层，不碰禁改文件；
5. 层 journal 无界增长=审计承载约定（tick_runtime journal 同形），如需
   上限属后续轮。

## 第二轮（已闭合，2026-11-16）

闭合面=**一个字段（引擎平铺 id 观察位）+一个转移（宿主观察注入）**，
证据=E-0231 增补十七 z 轮定谳 2（族4 业务体 `FUN_6f0fa7b0(平铺 id)`=24 位
句柄链实体通知域：分发器 `FUN_6f0fa680` `[this+0x98]` 位集×`[this+0xa8]`
组数→逐置位位 `组×32+位`、per-id 槽头 `[this+0x28]` 24 位 next+8 位 tag、
节点表 `[this+0x78]` stride 8、tag 0x01<<24=实体对象在场/0x02<<24=无实体、
链终止 0xffffff、代数对 +0x38/+0x3c、`[+0xB4]` 代计数+LRU 对）。

1. `EngineFlatId` 新类型（world_entities.rs）：模型输入承载——**我方
   EntityId↔引擎平铺 id 映射（分配序）未证**，默认 None 不猜，仅宿主
   观察通道（他机探针/对照）注入；
2. `EntityStateSnapshot.engine_flat_id: Option<EngineFlatId>`：身份观察位
   （非行为域——零行为红线唯一例外档，见结构档注）；装配期恒 None；
3. `EntityStateLayer::observe_engine_flat_id(id, flat_id, ts_ms)`：第二轮
   唯一转移——last-wins 写观察位+审计（origin→**HostObservation** 新变体/
   last_tick=层当前值**不推进**/last_ts_ms/journal 追加 `EngineIdObserved`）；
   层计数与层 journal 零改动；未知 id=None 无副作用；tick 戳不清除观察位；
4. `FlatIdObservation` 报告体（回显 entity/flat_id/tick/ts_ms）。

测试 +2（套件 6→8）：注入+journal seq 续接（装配行 seq2→首观察 seq3）/
last-wins 重注入/未知 id 无副作用/tick 戳后观察位保留+静态面双转移不变。

### 第二轮未决增补

6. 观察位生产通道：本机禁跑（2026-11-13 令）——真实平铺 id 观测=他机
   探针/用户配合注入，形状面已备；在场 tag（0x01/0x02）与代数对观察=
   后续轮候选（有通道后再闭合）。

## 后续轮次路线（草案，逐轮闭合）

- ~~第二轮：平铺 id 观察位~~（已闭，见上）；
- 第三轮候选：在场 tag/代数对观察位（观察通道就绪后）；w3u 路径装配
  语义（units.doo 读路径=未决14/15 前不接线，双路径层承载已在第一轮
  测试覆盖）；
- 每轮闭合即在本档追加「第 N 轮」节，证据空洞先登记未决再补证。

## 资源/REA 依赖

- testdata 安装根生效链四档+Booty Bay 容器（既有语料，零新采集）；
- 第一轮验证=冻结 worktree（HEAD 523ac715+刀文件；已按纪律拆除）——
  共享树四窗并发 lib 多红期；第二轮验证=主树（当轮他窗已修绿）。

## 验证结果（实际输出）

### 第一轮（冻结树）

- `cargo test -p war3 --test world_entity_state_e0229` → **6 passed;
  0 failed**（seq 期望勘正一处：层 tick 行先取 seq，实体戳后取）。
- 同域回归（冻结树）：world_entities_e0229 5/5 + world_entities_doo_e0229
  8/8 + world_entry_e0231 10/10 + objdb_e0229 4/4 +
  game_session_objdata_e0229 5/5 = 33/33。
- 冻结树 `cargo check -p war3`：本刀三源文件零告警（唯一警=HEAD 基线
  model.rs dead_code 族，与本刀无涉）；rustfmt --edition 2021 四文件
  clean。
- 主树全量未跑：他窗在途（netcmd/tables.rs const-fn 红+bin war3_game.rs
  未跟踪红）挡 lib——归各归属窗，非本刀红；收口班全量时以
  `./war3rs.ps1 test` 为准。

### 第二轮（主树）

- `cargo test -p war3 --test world_entity_state_e0229` → **8 passed;
  0 failed**（seq 期望勘正一处：装配层行占 seq2，首观察=seq3）。
- 同域回归（主树，连跑两遍）：objdb_e0229 4/4 + world_entities_doo 8/8
  + world_entities 6/6 + world_entry 10/10 = 28/28（首遍单红一次未复现
  =临时文件/锁竞速 flake 族——本刀 BootyBay 临时名已改单调序号根治）。
- `cargo check -p war3 --lib` clean；rustfmt --edition 2021 四文件 clean。

## 登记联动

本档（多轮台账）。证据面零新增（两轮纯消费 E-0229/E-0231），EVIDENCE/
TRACKS 无改动（改动面锁定任务书五类文件）。
