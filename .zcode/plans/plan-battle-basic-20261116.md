# P2 战斗基础刀面任务记录（2026-11-16 写码窗）

## 目标

取证并实现攻击目标、伤害、生命变化、死亡和单位移除；接入 GameTick、触发器、
HUD 和实体渲染；完成最小单机战斗状态机。

## 查库结论（先查库后写码；docs/evidence/ 全文 grep 2026-11-16）

**引擎机械本体零取证**（决定实现面=状态模型+Pending 事件，按任务红线）：

- `world_events::combat-damage` = Unsupported 在册（E-0231 未决①——世界模拟
  本体未开）；unit-movement/pathing/ai 同为 Unsupported。伤害结算体、攻击
  间隔、目标获取规则、死亡判定体、移除时序全部无证据面。
- 查 `damage|attack|KillUnit|RemoveUnit|UnitState|WidgetLife|伤害|死亡` 等
  关键词，命中仅=e0209 HUD 显示帧名（SimpleInfoPanelIconDamage）与 e0229
  对象数据域（uhpm 等数据字段）——非机械行为面。

**接口面证据在库（本刀全部引用，零新 REA job）**：

| 证据 | 内容 | 本刀消费 |
|---|---|---|
| E-0211 刀6/14 | NATIVE_TABLE 1291 名注册面（名/签名/VA） | KillUnit 0x6f1efcd0/RemoveUnit 0x6f1f2f80/SetUnitState 0x6f1f7a80/GetUnitState 0x6f1e6600/SetWidgetLife 0x6f1f7db0/GetWidgetLife 0x6f1e6730/UnitDamageTarget 0x6f1fab70/UnitDamagePoint 0x6f1faa80/GetEventDamage 0x6f1e21d0/GetEventDamageSource 0x6f1e21f0/GetDyingUnit 0x6f1e2110/GetKillingUnit 0x6f1e2dc0 —— `battle_va` 锚表+注册面对合测试 |
| E-0211 增补T | Convert 恒等族块 0x6f1db6d0..0x6f1db9f0（44 体全域 return param_1） | ConvertUnitState/ConvertDamageType ∈ 块（tick_exec::is_convert_identity 机械判定）⇒ unitstate/damagetype 枚举句柄=整值恒等——状态面不解码 |
| E-0211 增补P M①② | 触发器注册族 21 表（键算术 0x80200+枚举/值域门）+分发站 FUN_6f27b0b0+点火体 FUN_6f27c020 可执行模型 | 死亡/伤害事件激发=Pending（源侧 walker 未证）；消费方以显式键经 trigger_events::dispatch 驱动（已证机制） |
| E-0231 事实G/J/K | GameTick 下游消费者域（TickConsumers 聚合）+定时器域+族1 分发站链 | BattleTickDomain 挂 TickConsumers（第四下游模型） |
| E-0210 表1/表3 | UnitOrderBasic 0xa0010 三 dword 语义 UNPROVEN | 攻击目标绑定=显式输入，无获取规则 |
| E-0209 | HUD 帧族 39 类 | BattleSummary=HUD 消费面；帧级数值绑定归后续窗 |

## 资源/REA 依赖

零新 REA job（纯消费）。语料=testdata 安装根（DooFamilyBands 两族带——
测试实体物化构造面；行为断言零语料依赖）。

## 实现范围（文件白名单=任务令）

1. **`entity_store.rs` 战斗生命周期子层（状态本体）**：
   - `CombatLifecycle{Alive,Dead,Removed}` 三态；`BattleUnitState`
     （life/life_max/attack_target/last_battle_seq）逐实体槽位；
   - 转移面七件：`battle_init_life`（初值单次性）/`battle_set_life`（原值
     不钳制——SetWidgetLife 体未证）/`battle_apply_damage`（下探钳 0；归零
     ⇒Dead=**模型规则**，声明在册）/`battle_kill`/`battle_remove`/
     `battle_bind_target`/`battle_clear_target`；
   - `BattleOp` journal 九类（含 Rejected）；与审计 journal 共享 seq 空间
     （全序对账）；结构化拒绝六因（BattleReject）；
   - 渲染消费面 `battle_present_in_world`（Removed 不呈现——render 域接线
     归其单写者窗）；`BattleLayer` trait 实现（u32 桥，tick 侧单向依赖）；
   - `BATTLE_MODEL_DECLARATIONS` 六条红线声明+`battle_va` 锚表。
2. **`tick_consumers.rs` 战斗意图域（GameTick 驱动面）**：`BattleTickDomain`
   挂 `TickConsumers.battle`——意图 FIFO×`on_game_tick` 逐子步应用×
   `BattlePendingEvent`（Damaged/Death/Removed；journal_seq 对账键；源侧
   walker 未证=Pending 不自动点火）；拒绝不中断队列（确定性）；
   **自含设计**（u32 实体值+`BattleLayer` 窄 trait——tick_runtime_e0231
   `#[path]` 双编译域约束：不新增本模块 crate 级依赖）。
3. **`script_runtime/trigger_host.rs` 战斗事件通知面**：`BattleEventNotice`
   （journal_seq/kind/entity/source/amount）+通知池 push/take——Pending
   承载；dispatch 由消费方以显式键驱动（键算术/分发站=已证面）。
4. **`world_state.rs` 战斗面快照**：`BattleSummary`（五计数+声明清单）+
   `WorldStateSnapshot.battle` 字段+`with_battle` builder——战斗读数唯一
   来源=宿主持有的被驱动层（assemble 默认空面；`state_layer()` 每次重建
   全新层，防双源漂移）。
5. **`tests/battle_state_e0211_e0231.rs`**（新套件，autotests 自动发现）。

## 接缝（沿留——显式在册）

- tick_runtime 泵自动接线（GameTick 子步自动驱动 BattleTickDomain）=归
  tick_runtime 单写者窗；当前宿主/测试显式调用。
- 实体渲染域消费（Removed 跳过呈现）=读面已交付（battle_present_in_world），
  render/entity_render 接线归其单写者窗。
- HUD 帧级数值绑定（生命条/伤害面板）=E-0209 帧族消费窗。
- 战斗事件引擎源侧 walker、伤害结算体、攻击间隔/获取规则、死亡/移除时序
  =E-0231 未决①取证面（新 REA job 归取证窗）。

## 未决项

1. 引擎战斗机械本体（伤害公式/攻击间隔/目标获取/死亡判定/移除时序）零
   取证——模型层承载，**不声称与原版一致**（BATTLE_MODEL_DECLARATIONS）。
2. `combat-damage` 等四 Unsupported 登记（world_events）**不变**——本刀为
   模型层非引擎复刻。
3. 死亡/伤害事件↔common.j 事件常量值映射（ConvertUnitEvent 恒等+common.j
   常量）未钉——事件种类=模型面命名，不携带引擎键。

## 多窗协作实录

- 主树 lib 两次被他窗在途挡编译（audio.rs→camstate.rs/replay.rs）→冻结
  worktree（HEAD+本刀文件）单变量验证；
- **world_state.rs 半途被存档捕获窗覆写混段**（capture_savegame/SavegameContent
  引用其未完成 save.rs 改动）——冻结树重建 HEAD+仅本刀 hunks 验证；主树
  文件保持混合（本刀 hunks 完好在位），提交走直造 blob（frozen 版=提交内容）。

## 验证结果（实际输出；冻结树 war3rs-battle-frozen=HEAD+本刀文件）

- `cargo check -p war3 --lib`：绿零警告；
- `cargo test -p war3 --test battle_state_e0211_e0231`：**10/10**（注册面
  13 native VA/sig 对合+恒等族判定、生命周期全链 journal 精确序列+seq 单调、
  12 类拒绝结构化+状态冻结、set_life 原值不钳制、绑定显式输入、FIFO+
  **确定性重放逐字节相等**、Pending 事件序/原因/源承载、触发器通知+已证
  分发（键算术/Fired/Disabled）、HUD 快照面+声明红线）；
- 同域回归（触及模块全幅+lib）：`--lib` 286/286、tick_runtime 25、
  world_entity_state 8、world_state 5、world_entities 6、world_entities_doo
  10、entity_model_binding 9、jass_tick_exec 10、jass_trigger 5、
  trigger_events 10、world_entry 10——全绿；
- `rustfmt --edition 2021 --check`：五文件 clean（主树 world_state 仅余
  他窗段告警 663/820/829——归属他窗不动）。
