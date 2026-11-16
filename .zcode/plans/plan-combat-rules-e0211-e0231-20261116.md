# 任务记录：战斗规则独立模型（combat_rules，E-0211×E-0231 消费）

日期：2026-11-16　窗口：写码窗（纯消费零新取证）　开工基：5a6b3fdd 核定

## 目标

建立战斗输入、生命周期和 Pending 事件的**独立模型**，不实现伤害公式。
落位 `crates/war3/src/world_runtime/combat_rules.rs`（world_runtime 子模块，
沿 pathing/movement 挂线先例——`pub mod combat_rules;` 一处声明，lib.rs 零触碰）。

## 证据 ID（全部在库，零新 REA job）

- **E-0211**（JASS 脚本域取证；档 `docs/evidence/e0211.md`）：
  - 刀6/14 NATIVE_TABLE（1291 表，`evidence/summaries/e0211-natives.txt`）——
    本刀消费注册锚：CreateUnit 0x6f1deef0（375 号）/KillUnit 0x6f1efcd0（485）/
    RemoveUnit 0x6f1f2f80（486）/UnitApplyTimedLife 0x6f1fa950（529）/
    UnitSuspendDecay 0x6f1fb3d0（513）/GetDecayingUnit 0x6f1e1ed0（212）/
    ReviveHero 0x6f1f3300（457）。**体级行为全部未取证**——锚面不承载断言。
  - 增补T（Convert 恒等族）：块 0x6f1db6d0..0x6f1db9f0 连续 44 体全域
    `return param_1`（sig `(I)H*;` 机械推导，raw=e0211t-convblock-hex/
    convdecomp）——ConvertUnitState 0x6f1db990/ConvertAttackType 0x6f1db6f0/
    ConvertDamageType 0x6f1db720/ConvertWeaponType 0x6f1db9d0 全在块内 ⇒
    恒等 native。
  - 增补P（触发器注册族 21 表）：TriggerRegisterDeathEvent 死亡事件注册族
    在档——Death Pending 事件的注册面依据。
- **E-0231**（世界运行链；档 `docs/evidence/e0231.md`）：
  - 事实F（SetGameState 合法转移表+拒绝=状态机纪律范式）；
  - 事实G（GameTick 消费链三键 handler）；
  - 未决①（世界模拟本体）——战斗伤害 Unsupported 红线在
    `world_events` 在册 ⇒ Pending 只登记不点火；
  - 刀16（trigger_events journal+回放纪律：seq 稠密单调+「同程序同带⇒同
    journal」确定性契约）——本刀 journal/回放同形。
- **E-0210** 表1/表3：攻击命令=UnitOrderBasic 0xa0010 族，三 dword 语义
  UNPROVEN ⇒ 攻击目标绑定=显式输入。

## 资源/REA 依赖

零新取证（纯消费上列在库证据）；目标二进制哈希未变（本刀零 REA 调用，
沿 E-0211/E-0231 既有 raw）。

## 实现范围（combat_rules.rs）

1. **生命周期**：`LifecycleState{Alive,Dead,Removed}` × **七类合法转移**
   `LifecycleTransition{Spawn,Kill,TimedLifeExpire,Remove,RemoveCorpse,
   CorpseExpire,Resurrect}`——`from_state/to_state/native_anchor/name` +
   `transition_allowed` 真值表（Spawn 带外：合法域=不在册；Removed=终态）。
   七类均有注册锚（Spawn→CreateUnit、Kill→KillUnit、TimedLifeExpire→
   UnitApplyTimedLife、Remove/RemoveCorpse→RemoveUnit 同 native 两态、
   CorpseExpire→UnitSuspendDecay 衰减域、Resurrect→ReviveHero）。
2. **战斗意图**：`CombatIntent` 九形（Spawn/Attack/StopAttack/Kill/Remove/
   ArmTimedLife/ExpireTimedLife/CorpseExpire/Resurrect）——全部显式输入；
   UnitApplyTimedLife 装定原值承载（buff_id+duration 不换算）。
3. **结构化拒绝**：`CombatRejection` 六因——TargetMissing（目标缺失）/
   InvalidObject（对象无效=Removed 终态）/StateDisallowed（状态不允许）/
   AlreadyPresent/TimedLifeNotArmed/InvalidDuration（NaN/∞ 模型门）。
4. **事件 journal**：`CombatJournalEntry{seq,op}`，seq 自 1 稠密单调
   （成功/拒绝均落行；幂等 StopAttack 无绑定不落行）；`CombatOp` 六形
   （Spawned/TargetBound/TargetCleared/TimedLifeArmed/LifecycleMoved/Rejected）。
5. **PendingBattleEvent**：死亡（注册族在档）+移除（模型边界）两族，
   `journal_seq`=产出行 seq 对账单一源；复活/衰减到期**不产 Pending**
   （无注册族对应不发明事件族）；`take_pending` 消费面。
6. **确定性回放**：`CombatRules::replay(tape)`——同意图带 ⇒ 同模型
   （journal/Pending/单位表全等，PartialEq 锚）。
7. **恒等 native**：`convert_unit_state/attack_type/damage_type/weapon_type`
   四族恒等（i32→句柄整值）+`combat_va` 锚表（注册锚+恒等块界）。

### 红线（沿守）

- **不实现**攻击间隔/伤害/护甲/技能/暴击/经验/死亡公式——本模型无伤害
  施加面（伤害面=他窗 `entity_store::EntityStateLayer` 战斗子层+
  `tick_consumers::BattleTickDomain`，**并行分立**，合一裁定归集成窗）。
- **不自动触发**未经证实的战斗事件——无时钟、无自主推进、无自动到期；
  Pending=登记面。
- `UnitId(u32)` 独立自含（值域与 EntityId 整值对齐，换算归集成窗）。

## 未决项（沿留）

1. 七类转移对应 native **体级行为零取证**（死亡判定/移除时序/衰减时序/
   复活语义）——模型层结构承载，行为接线待后续取证面。
2. 死亡/伤害事件**源侧激发未证**（E-0231 未决①）——Pending 永不自动点火。
3. 引擎枚举值域↔common.j 常量映射未取证（恒等只到整值层）。
4. 与 EntityStateLayer 战斗子层/BattleTickDomain 的对账（seq 空间/单位键
   换算）归集成窗。
5. e0211/e0231 证据档**消费注记登记**未做（本刀文件白名单不含证据档——
   归属窗补录；本记录即消费注记底稿）。

## 验证结果（实际输出）

- `cargo test -p war3 --test combat_rules_e0211_e0231`：**6/6 绿**
  （lifecycle_seven_transitions / illegal_transitions_rejected_state_unchanged /
  journal_seq_monotonic / pending_events_deterministic_replay /
  identity_natives_convert_family / structured_rejections_for_bad_input）。
- `rustfmt --edition 2021 --check` 两叶 **clean**（先 apply 后 check 双跑）。
- `cargo check -p war3 --lib`：**exit 0 零警告零错误**（本刀模块零新警）。

## 多窗实录

- 开工发现他窗已落「P2 战斗基础刀面」（entity_store 战斗子层+
  BattleTickDomain，已入库）——本刀=其旁侧独立模型，禁改清单
  （entity_store/tick_consumers/tick_runtime/world_entry/game_hud/lib.rs）
  与之分立，零触碰。
- world_runtime.rs 编辑期遭邻窗 movement 挂线（89135035 已入库）TOCTOU 一次
  ——重读后在其块后追加，hunk 分立；`.cargo/config.toml`（链接器工程刀
  在途）不影响语义，未触碰。
