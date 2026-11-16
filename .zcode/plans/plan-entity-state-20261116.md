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

1. 逐实体证据态字段（引擎侧任何实体运行期域）——四族族对业务语义未开
   （E-0231 新沿留 1），**有证前不设字段**；后续轮次逐字段闭合并在此登记
   证据 ID；
2. 记录级非法记录粒度：mapload 解析器全量校验无记录级失败形态——档级
   IllegalRecord 为当前粒度，记录级=解析面新证据后扩展；
3. MissingPlacement 装配触发面：装配迭代下标恒在记录区内，仅防御性在册
   （结构化承载已备）；
4. GameTick 实际接线（runtime_host/tick_runtime 持有/驱动）归集成窗——
   本轮只交付可消费层，不碰禁改文件；
5. 层 journal 无界增长=审计承载约定（tick_runtime journal 同形），如需
   上限属后续轮。

## 后续轮次路线（草案，逐轮闭合）

- 第二轮候选：w3u 路径实例的 state_layer 装配语义（当前 doo 面单一）；
- 第三轮候选：逐实体转移面（有证据的事件，如句柄注册族 E-0229 后续）；
- 每轮闭合即在本档追加「第 N 轮」节，证据空洞先登记未决再补证。

## 资源/REA 依赖

- testdata 安装根生效链四档+Booty Bay 容器（既有语料，零新采集）；
- 冻结 worktree（D:/code/GameCode/war3rs-frozen-ent，HEAD 523ac715+本刀
  五文件）验证——共享树四窗并发 lib 多红，验证全部在冻结树完成。

## 验证结果（实际输出）

- 冻结树 `cargo test -p war3 --test world_entity_state_e0229` →
  **6 passed; 0 failed**（seq 期望勘正一处：层 tick 行先取 seq，实体戳后取）。
- 同域回归（冻结树）：world_entities_e0229 5/5 + world_entities_doo_e0229
  8/8 + world_entry_e0231 10/10 + objdb_e0229 4/4 +
  game_session_objdata_e0229 5/5 = 33/33。
- 冻结树 `cargo check -p war3`：本刀三源文件零告警（唯一警=HEAD 基线
  model.rs dead_code 族，与本刀无涉）；rustfmt --edition 2021 四文件
  clean。
- 主树全量未跑：他窗在途（netcmd/tables.rs const-fn 红+bin war3_game.rs
  未跟踪红）挡 lib——归各归属窗，非本刀红；收口班全量时以
  `./war3rs.ps1 test` 为准。

## 登记联动

本档（多轮台账）。证据面零新增（纯消费），EVIDENCE/TRACKS 无改动
（改动面锁定任务书五类文件）。
