//! 战斗意图域（P2 战斗基础刀面 2026-11-16；GameTick 驱动＋Pending 事件）。
//!
//! 接线位：本域挂在 [`super::TickConsumers`]（GameTick 下游消费者聚合——E-0231
//! 事实G 的第四个下游模型）。**引擎链位注记**：原版战斗推进在世界模拟本体
//! （E-0231 未决①，`world_events::combat-damage`=Unsupported 在册）——本域
//! **不是该本体的复刻**，而是模型层战斗状态机（`entity_store` 战斗子层）的
//! GameTick 驱动面：意图 FIFO × 逐子步应用 × Pending 事件产出。
//! `tick_runtime` 泵的自动接线=接缝沿留（归 `tick_runtime` 单写者窗；当前由
//! 宿主/测试显式调用 [`BattleTickDomain::on_game_tick`]）。
//!
//! **双编译域约束**：`tick_runtime_e0231` 套件以 `#[path]` 本地编译
//! `tick_consumers.rs`——本子模块零 crate 级依赖（实体=u32 整值=EntityId 值域；
//! 层经 [`BattleLayer`] 窄 trait 驱动，实现在 `entity_store` 侧=单向依赖）。
//! 2026-12-08 TIMER-W5 按 `docs/PROJECT.md` 拆出同级子模块，主模块全量 `pub use`。

/// 战斗意图（显式输入；攻击间隔/伤害公式/目标获取规则零取证——不自动产生；
/// `entity`/`unit` 等字段=u32 实体值=EntityId 整值）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BattleIntent {
    /// 初始化生命（初值+上限审计面）。
    InitLife {
        entity: u32,
        life: f32,
        life_max: Option<f32>,
    },
    /// 设置生命（SetWidgetLife/SetUnitState 数据面）。
    SetLife { entity: u32, value: f32 },
    /// 施加伤害（攻击者=GetKillingUnit 数据面承载；amount=显式输入）。
    Damage {
        attacker: Option<u32>,
        target: u32,
        amount: f32,
    },
    /// KillUnit 面。
    Kill { unit: u32, source: Option<u32> },
    /// RemoveUnit 面。
    Remove { unit: u32 },
    /// 绑定攻击目标。
    BindTarget { attacker: u32, target: u32 },
    /// 解绑攻击目标。
    ClearTarget { attacker: u32 },
}

/// 战斗事件种类（引擎事件枚举值↔common.j 常量映射未取证——种类=模型面命名，
/// 不携带引擎键；键算术面见 `script_runtime::trigger_events` 既有证据）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleEventKind {
    /// 受伤（对应 GetEventDamage/GetEventDamageSource 数据面 natives 在档）。
    Damaged,
    /// 死亡（TriggerRegisterDeathEvent 注册族在档；**源侧激发未证**）。
    Death,
    /// 移除（RemoveUnit 面）。
    Removed,
}

/// 战斗 Pending 事件（模型边界产物：引擎事件源侧 walker 未取证——**不自动
/// 点火**；触发器接线=显式消费，通知承载=`script_runtime::trigger_host::
/// BattleEventNotice`〔lib 域同 crate，pub 字段直构〕）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BattlePendingEvent {
    /// 领域事件序（=产出它的战斗 journal seq——对账单一源）。
    pub journal_seq: u32,
    pub kind: BattleEventKind,
    /// 实体（u32=EntityId 整值）。
    pub entity: u32,
    /// 攻击者（死亡事件=GetKillingUnit 数据面；伤害事件=GetEventDamageSource）。
    pub source: Option<u32>,
    /// 伤害量（仅 Damaged）。
    pub amount: Option<f32>,
    /// Pending 原因（结构化单一文案）。
    pub reason: &'static str,
}

/// 一次 GameTick 的战斗域报告（确定性：同意图序列+同层 ⇒ 同报告；战斗计数
/// 不入报告——调用方直接读层 `battle_counts`，单一源）。
#[derive(Debug, Clone, PartialEq)]
pub struct BattleTickReport {
    /// 本域 tick 计数（驱动后值）。
    pub tick: u32,
    /// 应用成功数。
    pub applied: usize,
    /// 结构化拒绝数（层 journal 记 Rejected 行）。
    pub rejected: usize,
    /// 本次产出的 Pending 事件（顺序=应用序）。
    pub events: Vec<BattlePendingEvent>,
    /// 本 tick 时戳（显式输入回显）。
    pub ts_ms: i32,
}

/// 战斗层驱动窄接口（tick_consumers 侧定义；`EntityStateLayer` 在 entity_store
/// 侧实现——层拒绝原因以稳定名透出，结构化拒绝面在层自身 API）。
pub trait BattleLayer {
    /// init_life（拒绝=稳定原因名）。
    fn battle_layer_init_life(
        &mut self,
        entity: u32,
        life: f32,
        life_max: Option<f32>,
    ) -> Result<(), &'static str>;
    /// set_life。
    fn battle_layer_set_life(&mut self, entity: u32, value: f32) -> Result<(), &'static str>;
    /// apply_damage → Ok(是否致死)。
    fn battle_layer_damage(
        &mut self,
        source: Option<u32>,
        target: u32,
        amount: f32,
    ) -> Result<bool, &'static str>;
    /// kill_unit。
    fn battle_layer_kill(&mut self, unit: u32, source: Option<u32>) -> Result<(), &'static str>;
    /// remove_unit。
    fn battle_layer_remove(&mut self, unit: u32) -> Result<(), &'static str>;
    /// bind_attack_target。
    fn battle_layer_bind(&mut self, attacker: u32, target: u32) -> Result<(), &'static str>;
    /// clear_attack_target（幂等）。
    fn battle_layer_clear(&mut self, attacker: u32);
    /// 战斗 journal 末行 seq（0=空——Pending 事件对账键）。
    fn battle_layer_last_seq(&self) -> u32;
}

/// 战斗意图域（FIFO 队列+Pending 事件池+计数；状态本体在
/// `entity_store::EntityStateLayer` 战斗子层——单一归属）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BattleTickDomain {
    queue: Vec<BattleIntent>,
    pending: Vec<BattlePendingEvent>,
    /// tick 计数（每 on_game_tick +1）。
    pub ticks: u32,
    /// 累计应用数。
    pub applied_total: u32,
    /// 累计拒绝数。
    pub rejected_total: u32,
}

impl BattleTickDomain {
    /// 入队（FIFO；驱动序=入队序）。
    pub fn submit(&mut self, intent: BattleIntent) {
        self.queue.push(intent);
    }

    /// 待应用意图数（审计面）。
    pub fn queued(&self) -> usize {
        self.queue.len()
    }

    /// 未消费 Pending 事件（审计面）。
    pub fn pending_events(&self) -> &[BattlePendingEvent] {
        &self.pending
    }

    /// 取走全部 Pending 事件（触发器/观察者消费面）。
    pub fn take_pending_events(&mut self) -> Vec<BattlePendingEvent> {
        std::mem::take(&mut self.pending)
    }

    /// GameTick 子步驱动：FIFO 逐条经 [`BattleLayer`] 应用到战斗子层；每条
    /// 状态变化产出 Pending 事件（Damaged/Death/Removed；`journal_seq`=层
    /// 战斗 journal 末行 seq——对账单一源）。拒绝不中断队列（继续下一条
    /// ——确定性承载）。
    pub fn on_game_tick<L: BattleLayer>(&mut self, layer: &mut L, ts_ms: i32) -> BattleTickReport {
        /// Pending 事件构造（reason=模型边界单一文案）。
        fn pending_event(
            journal_seq: u32,
            kind: BattleEventKind,
            entity: u32,
            source: Option<u32>,
            amount: Option<f32>,
        ) -> BattlePendingEvent {
            BattlePendingEvent {
                journal_seq,
                kind,
                entity,
                source,
                amount,
                reason: "engine event source-side walker unproven (E-0231 未决①) — model pending",
            }
        }

        self.ticks += 1;
        let queue = std::mem::take(&mut self.queue);
        let mut applied = 0usize;
        let mut rejected = 0usize;
        let mut events = Vec::new();
        for intent in queue {
            match intent {
                BattleIntent::InitLife {
                    entity,
                    life,
                    life_max,
                } => {
                    if layer.battle_layer_init_life(entity, life, life_max).is_ok() {
                        applied += 1;
                    } else {
                        rejected += 1;
                    }
                }
                BattleIntent::SetLife { entity, value } => {
                    if layer.battle_layer_set_life(entity, value).is_ok() {
                        applied += 1;
                    } else {
                        rejected += 1;
                    }
                }
                BattleIntent::Damage {
                    attacker,
                    target,
                    amount,
                } => match layer.battle_layer_damage(attacker, target, amount) {
                    Ok(killed) => {
                        applied += 1;
                        events.push(pending_event(
                            layer.battle_layer_last_seq(),
                            BattleEventKind::Damaged,
                            target,
                            attacker,
                            Some(amount),
                        ));
                        if killed {
                            events.push(pending_event(
                                layer.battle_layer_last_seq(),
                                BattleEventKind::Death,
                                target,
                                attacker,
                                None,
                            ));
                        }
                    }
                    Err(_) => rejected += 1,
                },
                BattleIntent::Kill { unit, source } => {
                    if layer.battle_layer_kill(unit, source).is_ok() {
                        applied += 1;
                        events.push(pending_event(
                            layer.battle_layer_last_seq(),
                            BattleEventKind::Death,
                            unit,
                            source,
                            None,
                        ));
                    } else {
                        rejected += 1;
                    }
                }
                BattleIntent::Remove { unit } => {
                    if layer.battle_layer_remove(unit).is_ok() {
                        applied += 1;
                        events.push(pending_event(
                            layer.battle_layer_last_seq(),
                            BattleEventKind::Removed,
                            unit,
                            None,
                            None,
                        ));
                    } else {
                        rejected += 1;
                    }
                }
                BattleIntent::BindTarget { attacker, target } => {
                    if layer.battle_layer_bind(attacker, target).is_ok() {
                        applied += 1;
                    } else {
                        rejected += 1;
                    }
                }
                BattleIntent::ClearTarget { attacker } => {
                    layer.battle_layer_clear(attacker);
                    applied += 1;
                }
            }
        }
        self.applied_total += applied as u32;
        self.rejected_total += rejected as u32;
        self.pending.extend_from_slice(&events);
        BattleTickReport {
            tick: self.ticks,
            applied,
            rejected,
            events,
            ts_ms,
        }
    }
}
