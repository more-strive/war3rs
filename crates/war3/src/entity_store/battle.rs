//! 战斗生命周期子层（P2 战斗基础刀面 2026-11-16；模型层零引擎断言）：native 注册锚、死亡判定门、战斗类型与状态层战斗方法。

use super::*;

// ===== 战斗生命周期子层（P2 战斗基础刀面 2026-11-16；模型层零引擎断言） =====
//
// 查库定谳（docs/evidence/ 全文 grep 2026-11-16）：攻击/伤害/生命/死亡/移除的
// **引擎机械本体零取证**——world_events `combat-damage`=Unsupported 在册
// （E-0231 未决①：世界模拟本体未开），KillUnit/RemoveUnit/SetUnitState/
// UnitDamageTarget 等函数体未逐。**接口面证据在库**（本层锚与边界的单一源）：
// - E-0211 刀6/14：native 注册面（名/签名/VA，[`battle_va`] 表）；
// - E-0211 增补T：Convert 恒等族块 0x6f1db6d0..0x6f1db9f0（44 体全域
//   `return param_1`）——ConvertUnitState/ConvertDamageType ∈ 块
//   （`script_runtime::tick_exec::is_convert_identity` 机械判定）⇒
//   unitstate/damagetype 枚举句柄=整值恒等，状态面无需再解码；
// - E-0211 增补P M①②：触发器注册族 21 表+分发站可执行模型
//   （`script_runtime::trigger_events`）——死亡/伤害**事件激发**=源侧
//   walker 未取证 ⇒ 本层只产 Pending 事件（经 [`crate::tick_consumers`]），
//   不自动点火；
// - E-0210 表1/表3：攻击命令=UnitOrderBasic 0xa0010 族、三 dword 语义
//   UNPROVEN ⇒ 攻击目标绑定=显式输入，无获取规则。
//
// 红线（task 约束）：不填攻击间隔/伤害/护甲/技能公式——伤害量、初值、目标
// 全部显式输入；引擎语义逐条见 [`BATTLE_MODEL_DECLARATIONS`]。

/// 战斗面 native 注册锚（E-0211 刀6/14 NATIVE_TABLE；**体级行为全部未取证**——
/// 本表只锚注册面，不承载任何行为断言）。
#[allow(dead_code)] // 锚表=文档面
pub mod battle_va {
    /// `KillUnit(Hunit)V`。
    pub const KILL_UNIT: u32 = 0x6f1e_fcd0;
    /// `RemoveUnit(Hunit)V`。
    pub const REMOVE_UNIT: u32 = 0x6f1f_2f80;
    /// `SetUnitState(Hunit,Hunitstate,R)V`。
    pub const SET_UNIT_STATE: u32 = 0x6f1f_7a80;
    /// `GetUnitState(Hunit,Hunitstate)R`。
    pub const GET_UNIT_STATE: u32 = 0x6f1e_6600;
    /// `SetWidgetLife(Hwidget,R)V`。
    pub const SET_WIDGET_LIFE: u32 = 0x6f1f_7db0;
    /// `GetWidgetLife(Hwidget)R`。
    pub const GET_WIDGET_LIFE: u32 = 0x6f1e_6730;
    /// `UnitDamageTarget(Hunit,Hwidget,R,B,B,Hattacktype,Hdamagetype,Hweapontype)B`。
    pub const UNIT_DAMAGE_TARGET: u32 = 0x6f1f_ab70;
    /// `UnitDamagePoint(Hunit,RRRRR,B,B,Hattacktype,Hdamagetype,Hweapontype)B`。
    pub const UNIT_DAMAGE_POINT: u32 = 0x6f1f_aa80;
    /// `GetEventDamage()R`（事件数据面 native——激发源未证）。
    pub const GET_EVENT_DAMAGE: u32 = 0x6f1e_21d0;
    /// `GetEventDamageSource()Hunit`。
    pub const GET_EVENT_DAMAGE_SOURCE: u32 = 0x6f1e_21f0;
    /// `GetDyingUnit()Hunit`。
    pub const GET_DYING_UNIT: u32 = 0x6f1e_2110;
    /// `GetKillingUnit()Hunit`。
    pub const GET_KILLING_UNIT: u32 = 0x6f1e_2dc0;
    /// `ConvertUnitState(I)Hunitstate`——恒等族成员（E-0211 增补T 块界）。
    pub const CONVERT_UNIT_STATE: u32 = 0x6f1d_b990;
    /// `ConvertDamageType(I)Hdamagetype`——同恒等族。
    pub const CONVERT_DAMAGE_TYPE: u32 = 0x6f1d_b720;
}

/// 死亡判定门结果（E-0247 增补三 K-1：单位自挂 `0xd019f` 臂 `L=0.4f`＋容差带
/// `eps=0.005f`＋阻死观察者门——与 `crate::script_runtime::trigger_events::DeathGate`
/// 同证据、测试互证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeathGateOutcome {
    /// 未触发带进入判据（old 带外且 new > 0.405f，或带内滞回未 armed）。
    AboveEarlyWarn,
    /// 触发判据但阻死观察者命中（守卫再检体 FUN_6f470310 ≥1 支）。
    BlockedByWatcher,
    /// 触发判据且零阻死→死亡全序（[+0x5c]|=0x100∪|=0x20）。
    Died,
}

/// 带下沿 `L`（`0.4f` 位型 `0x3ECC_CCCD`；DAT_6fb593e0 单位自挂臂）。
pub const DEATH_GATE_LIFE: f32 = f32::from_bits(0x3ECC_CCCD);
/// 容差带半宽 `eps`（`0.005f` 位型 `0x3BA3_D70A`；`[0x6fbc5fd8]` 监听者类统一半宽）。
pub const DEATH_GATE_EPS: f32 = f32::from_bits(0x3BA3_D70A);
/// 带上沿（`0.405f` 位型 `0x3ECF_5C29`；`|上沿−L|<eps` 严格小于的边界内）。
pub const DEATH_GATE_BAND_UPPER: f32 = f32::from_bits(0x3ECF_5C29);

/// 带进入判据 `FloatListener_EntersBand@0x6f10e8c0`（`dir=0` 支）：
/// `fire = (near(old) ? armed : old > L) && (near(new) || new < L)`，
/// `near(x) = |x − L| < eps`（软减＋绝对值＋单精度严格比较；真字节 16 组向量）。
pub fn death_band_fire(life_before: f32, life_after: f32, armed: bool) -> bool {
    let near = |x: f32| (x - DEATH_GATE_LIFE).abs() < DEATH_GATE_EPS;
    let upper_ok = if near(life_before) {
        armed
    } else {
        life_before > DEATH_GATE_LIFE
    };
    upper_ok && (near(life_after) || life_after < DEATH_GATE_LIFE)
}

/// 死亡判定门（E-0247 crossnotify＋增补三 K-1 勘误：FloatListener
/// key=0xd019f dir=0 带下沿 **DAT_6fb593e0=0.4f**、半宽 0.005f；守卫再检体
/// FUN_6f470310 观察 1..4 轮 vt+0x274/0x278 匹配=阻死效应——0 支才入
/// FUN_6f671540 置位→死亡处理器 FUN_6f656da0 全序）。
///
/// `armed`＝带内滞回位；消费侧前提＝「上一生命值 > 上沿 `0x3ECF_5C29`」
/// （`armed` 置位/清位写方未证——E-0247 未决⑦，该滞回状态机未实现）。
pub fn death_gate_e0247(
    life_before: f32,
    life_after: f32,
    armed: bool,
    resist_watcher: bool,
) -> DeathGateOutcome {
    if !death_band_fire(life_before, life_after, armed) {
        DeathGateOutcome::AboveEarlyWarn
    } else if resist_watcher {
        DeathGateOutcome::BlockedByWatcher
    } else {
        DeathGateOutcome::Died
    }
}

/// 战斗模型层声明（非引擎断言；逐条可追溯「未取证」或「恒等证据」）。
pub const BATTLE_MODEL_DECLARATIONS: &[&str] = &[
    "伤害量/生命初值/攻击目标=显式输入（攻击间隔·伤害·护甲·技能公式零取证，不实现）",
    "死亡判定=E-0247 证据驱动：生命进入 0.4f+0.005f 容差带（DAT_6fb593e0，判据体 FloatListener_EntersBand@0x6f10e8c0）∧零阻死观察者（守卫再检体 FUN_6f470310）⇒ Dead（[+0x5c]|=0x100∪|=0x20）；带内滞回 armed 写方未证（未决⑦）；KillUnit 面=轻路径显式致死（FUN_6f652940：SetLife(0.0)+素事件族无全处理器七步）",
    "set_life 原值承载不钳制（SetWidgetLife/SetUnitState 体未取证；死亡规则只作用于伤害面）",
    "单位移除=显式输入（RemoveUnit 体未取证；移除时序/尸骸衰减零取证）",
    "unitstate/damagetype 枚举句柄=整值恒等（E-0211 增补T Convert 族）——状态面不解码",
    "死亡/伤害/移除的触发器事件激发=Pending（源侧 walker 未取证——不自动点火）；死亡发射键集=trigger_events::death_emission_keys（0x80214/0x80235/0x80259 三键族在档）",
];

/// 战斗生命周期（模型层三态；转移全部显式输入+journal）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombatLifecycle {
    /// 在世（默认；生命未初始化=仅审计在册）。
    Alive,
    /// 已死亡（伤害归零〔模型规则〕或 KillUnit 面；引擎死亡判定体未取证）。
    Dead,
    /// 已移除（RemoveUnit 面；不再参与任何战斗面）。
    Removed,
}

/// 战斗状态拒绝原因（结构化；状态零变化、journal 记 [`BattleOp::Rejected`]）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BattleReject {
    /// 实体未分配（仓外 id）。
    UnknownEntity { id: EntityId },
    /// 目标不在 Alive 态（伤害/设值/绑定要求在世）。
    NotAlive {
        id: EntityId,
        lifecycle: CombatLifecycle,
    },
    /// 已移除再移除。
    AlreadyRemoved { id: EntityId },
    /// 伤害面生命未初始化（初值源未证——须先显式 init_life）。
    LifeNotInitialized { id: EntityId },
    /// 重复初始化（初值单次性=审计面约定；再设值走 set_life）。
    LifeAlreadyInitialized { id: EntityId },
    /// 伤害量为负/非有限值（模型门；引擎伤害结算未取证）。
    InvalidAmount { amount: f32 },
    /// 攻击目标不在 Alive 态（绑定拒绝）。
    TargetNotAlive {
        target: EntityId,
        lifecycle: CombatLifecycle,
    },
}

impl BattleReject {
    /// 稳定名（journal/报告面）。
    pub fn name(self) -> &'static str {
        match self {
            BattleReject::UnknownEntity { .. } => "UnknownEntity",
            BattleReject::NotAlive { .. } => "NotAlive",
            BattleReject::AlreadyRemoved { .. } => "AlreadyRemoved",
            BattleReject::LifeNotInitialized { .. } => "LifeNotInitialized",
            BattleReject::LifeAlreadyInitialized { .. } => "LifeAlreadyInitialized",
            BattleReject::InvalidAmount { .. } => "InvalidAmount",
            BattleReject::TargetNotAlive { .. } => "TargetNotAlive",
        }
    }
}

/// 一次伤害的可观察面（UnitDamageTarget 数据面；结算公式未证——amount=输入）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DamageFace {
    pub entity: EntityId,
    /// 攻击者（=GetKillingUnit 数据面承载；None=无攻击者输入）。
    pub source: Option<EntityId>,
    pub amount: f32,
    pub life_before: f32,
    /// 下探钳制后生命（钳制=模型规则，见声明）。
    pub life_after: f32,
    /// 本次伤害致死（模型死亡规则触发）。
    pub killed: bool,
}

/// 生命设置面（SetWidgetLife/SetUnitState 数据面；原值承载）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LifeSetFace {
    pub entity: EntityId,
    pub old: Option<f32>,
    pub new: f32,
}

/// 战斗 journal 操作（每条状态变化一记录；与层审计 journal 共享 seq 空间）。
#[derive(Debug, Clone, PartialEq)]
pub enum BattleOp {
    /// init_life（显式初值；life_max=审计面输入）。
    LifeInitialized {
        entity: EntityId,
        life: f32,
        life_max: Option<f32>,
    },
    /// set_life（原值→新值）。
    LifeSet {
        entity: EntityId,
        old: Option<f32>,
        new: f32,
    },
    /// apply_damage（含 killed 位；死亡转移另有 Killed 行）。
    Damaged {
        entity: EntityId,
        source: Option<EntityId>,
        amount: f32,
        life_before: f32,
        life_after: f32,
        killed: bool,
    },
    /// 死亡转移（伤害归零或 KillUnit 面）。
    Killed {
        entity: EntityId,
        source: Option<EntityId>,
    },
    /// 移除转移（RemoveUnit 面）。
    Removed { entity: EntityId },
    /// 攻击目标绑定（显式输入；覆盖旧绑定）。
    TargetBound {
        attacker: EntityId,
        target: EntityId,
    },
    /// 攻击目标解绑。
    TargetCleared { attacker: EntityId },
    /// 结构化拒绝（状态零变化；审计行）。
    Rejected {
        entity: Option<EntityId>,
        reason: BattleReject,
    },
}

/// 战斗 journal 行。
#[derive(Debug, Clone, PartialEq)]
pub struct BattleJournalEntry {
    /// 单调序号（与层审计 journal 同一 seq 空间——全序可对账）。
    pub seq: u32,
    pub op: BattleOp,
}

/// 逐实体战斗状态（模型层；挂 [`EntityStateLayer`]——与审计快照并列）。
#[derive(Debug, Clone, PartialEq)]
pub struct BattleUnitState {
    pub lifecycle: CombatLifecycle,
    /// 当前生命（None=未初始化——引擎初值源未证）。
    pub life: Option<f32>,
    /// 生命上限（审计面=显式输入；uhpm 数据链接入归后续窗）。
    pub life_max: Option<f32>,
    /// 攻击目标绑定（获取规则零取证——显式输入）。
    pub attack_target: Option<EntityId>,
    /// 本实体末次战斗 journal seq（0=无战斗记录）。
    pub last_battle_seq: u32,
}

impl BattleUnitState {
    pub(super) fn fresh() -> Self {
        BattleUnitState {
            lifecycle: CombatLifecycle::Alive,
            life: None,
            life_max: None,
            attack_target: None,
            last_battle_seq: 0,
        }
    }
}

/// 战斗计数（快照/HUD 消费面）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BattleCounts {
    pub alive: usize,
    pub dead: usize,
    pub removed: usize,
    /// 生命已初始化的在世实体数。
    pub life_tracked: usize,
}

impl EntityStateLayer {
    // ── 战斗子层（模型层；全部转移显式输入+journal） ─────────────────

    /// 推进共享 seq 并落战斗 journal 行（返回行 seq；同步实体末次 seq）。
    fn battle_journal_push(&mut self, entity: Option<EntityId>, op: BattleOp) -> u32 {
        let seq = self.seq.wrapping_add(1);
        self.seq = seq;
        if let Some(id) = entity {
            if let Some(st) = self.battle_slot_mut(id) {
                st.last_battle_seq = seq;
            }
        }
        self.battle_journal.push(BattleJournalEntry { seq, op });
        seq
    }

    /// 战斗槽位借用（id 越界=None）。
    fn battle_slot(&self, id: EntityId) -> Option<&BattleUnitState> {
        self.battle.get(self.store.index_of(id)?)
    }

    fn battle_slot_mut(&mut self, id: EntityId) -> Option<&mut BattleUnitState> {
        self.battle.get_mut(self.store.index_of(id)?)
    }

    /// 逐实体战斗状态（登记序；与仓实例同序）。
    pub fn battle_states(&self) -> &[BattleUnitState] {
        &self.battle
    }

    /// ID 直查战斗状态（未分配/越界 None）。
    pub fn battle_state(&self, id: EntityId) -> Option<&BattleUnitState> {
        self.battle_slot(id)
    }

    /// 战斗 journal（装配后为空；每条状态变化一行；seq 与审计 journal 全序）。
    pub fn battle_journal(&self) -> &[BattleJournalEntry] {
        &self.battle_journal
    }

    /// 战斗计数（HUD/快照面）。
    pub fn battle_counts(&self) -> BattleCounts {
        let mut c = BattleCounts::default();
        for st in &self.battle {
            match st.lifecycle {
                CombatLifecycle::Alive => {
                    c.alive += 1;
                    if st.life.is_some() {
                        c.life_tracked += 1;
                    }
                }
                CombatLifecycle::Dead => c.dead += 1,
                CombatLifecycle::Removed => c.removed += 1,
            }
        }
        c
    }

    /// 实体渲染消费面：Removed 态不再呈现在世（模型层——引擎移除语义未证，
    /// 渲染侧消费=读面；render 域接线归其单写者窗）。
    pub fn battle_present_in_world(&self, id: EntityId) -> Option<bool> {
        self.battle_slot(id)
            .map(|st| st.lifecycle != CombatLifecycle::Removed)
    }

    /// 初始化生命（显式输入；仅 Alive 态且未初始化——初值单次性=审计约定；
    /// 重复 init=拒绝，再设值走 [`Self::battle_set_life`]）。
    pub fn battle_init_life(
        &mut self,
        id: EntityId,
        life: f32,
        life_max: Option<f32>,
    ) -> Result<(), BattleReject> {
        let Some(st) = self.battle_slot_mut(id) else {
            let r = BattleReject::UnknownEntity { id };
            self.battle_journal_push(
                None,
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        };
        if st.lifecycle != CombatLifecycle::Alive {
            let r = BattleReject::NotAlive {
                id,
                lifecycle: st.lifecycle,
            };
            self.battle_journal_push(
                Some(id),
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        }
        if st.life.is_some() {
            let r = BattleReject::LifeAlreadyInitialized { id };
            self.battle_journal_push(
                Some(id),
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        }
        st.life = Some(life);
        st.life_max = life_max;
        self.battle_journal_push(
            Some(id),
            BattleOp::LifeInitialized {
                entity: id,
                life,
                life_max,
            },
        );
        Ok(())
    }

    /// 设置生命（SetWidgetLife/SetUnitState 数据面：原值承载不钳制；仅 Alive）。
    pub fn battle_set_life(
        &mut self,
        id: EntityId,
        value: f32,
    ) -> Result<LifeSetFace, BattleReject> {
        let Some(st) = self.battle_slot_mut(id) else {
            let r = BattleReject::UnknownEntity { id };
            self.battle_journal_push(
                None,
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        };
        if st.lifecycle != CombatLifecycle::Alive {
            let r = BattleReject::NotAlive {
                id,
                lifecycle: st.lifecycle,
            };
            self.battle_journal_push(
                Some(id),
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        }
        let old = st.life;
        st.life = Some(value);
        self.battle_journal_push(
            Some(id),
            BattleOp::LifeSet {
                entity: id,
                old,
                new: value,
            },
        );
        Ok(LifeSetFace {
            entity: id,
            old,
            new: value,
        })
    }

    /// 施加伤害（UnitDamageTarget 数据面；amount=显式输入——结算公式未证；
    /// 生命下探钳制 0；**死亡判定=E-0247/crossnotify 证据驱动**：跌破
    /// 0.4f+0.005f 容差带进入〔DAT_6fb593e0〕∧零阻死观察者 ⇒ Dead+Killed 行
    /// ——见 [`death_gate_e0247`]；本口阻死输入缺省 false=产品缺省零阻）。
    pub fn battle_apply_damage(
        &mut self,
        source: Option<EntityId>,
        target: EntityId,
        amount: f32,
    ) -> Result<DamageFace, BattleReject> {
        self.battle_apply_damage_with_resist(source, target, amount, false)
    }

    /// 施加伤害（阻死观察者显式输入版——守卫再检体 FUN_6f470310 观察者链
    /// 命中=true 阻断死亡转移，生命保持；E-0247 crossnotify 未决① 收口面）。
    pub fn battle_apply_damage_with_resist(
        &mut self,
        source: Option<EntityId>,
        target: EntityId,
        amount: f32,
        resist_watcher: bool,
    ) -> Result<DamageFace, BattleReject> {
        if !amount.is_finite() || amount < 0.0 {
            let r = BattleReject::InvalidAmount { amount };
            self.battle_journal_push(
                Some(target),
                BattleOp::Rejected {
                    entity: Some(target),
                    reason: r,
                },
            );
            return Err(r);
        }
        let Some(st) = self.battle.get_mut(target.get() as usize) else {
            let r = BattleReject::UnknownEntity { id: target };
            self.battle_journal_push(
                None,
                BattleOp::Rejected {
                    entity: Some(target),
                    reason: r,
                },
            );
            return Err(r);
        };
        if st.lifecycle != CombatLifecycle::Alive {
            let r = BattleReject::NotAlive {
                id: target,
                lifecycle: st.lifecycle,
            };
            self.battle_journal_push(
                Some(target),
                BattleOp::Rejected {
                    entity: Some(target),
                    reason: r,
                },
            );
            return Err(r);
        }
        let Some(life_before) = st.life else {
            let r = BattleReject::LifeNotInitialized { id: target };
            self.battle_journal_push(
                Some(target),
                BattleOp::Rejected {
                    entity: Some(target),
                    reason: r,
                },
            );
            return Err(r);
        };
        let life_after = (life_before - amount).max(0.0);
        // E-0247 crossnotify+增补三 K-1：0.4f+0.005f 容差带进入判据
        // （DAT_6fb593e0）+阻死观察者门（守卫再检体 FUN_6f470310——≥1 支
        // 阻死即阻断）；armed 前提=旧值在上沿外（未决⑦ 滞回写方未证）；
        // [+0x5c]&0x100 已死防线=Alive 前置门（上方 lifecycle 检查同位承载）。
        let armed = life_before > DEATH_GATE_BAND_UPPER;
        let killed = death_gate_e0247(life_before, life_after, armed, resist_watcher)
            == DeathGateOutcome::Died;
        st.life = Some(life_after);
        if killed {
            st.lifecycle = CombatLifecycle::Dead;
        }
        self.battle_journal_push(
            Some(target),
            BattleOp::Damaged {
                entity: target,
                source,
                amount,
                life_before,
                life_after,
                killed,
            },
        );
        if killed {
            self.battle_journal_push(
                Some(target),
                BattleOp::Killed {
                    entity: target,
                    source,
                },
            );
        }
        Ok(DamageFace {
            entity: target,
            source,
            amount,
            life_before,
            life_after,
            killed,
        })
    }

    /// KillUnit 面（显式致死；仅 Alive；生命保持原值/None——引擎致死后的
    /// 生命域写法未取证）。
    pub fn battle_kill(
        &mut self,
        id: EntityId,
        source: Option<EntityId>,
    ) -> Result<EntityId, BattleReject> {
        let Some(st) = self.battle_slot_mut(id) else {
            let r = BattleReject::UnknownEntity { id };
            self.battle_journal_push(
                None,
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        };
        if st.lifecycle != CombatLifecycle::Alive {
            let r = BattleReject::NotAlive {
                id,
                lifecycle: st.lifecycle,
            };
            self.battle_journal_push(
                Some(id),
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        }
        st.lifecycle = CombatLifecycle::Dead;
        self.battle_journal_push(Some(id), BattleOp::Killed { entity: id, source });
        Ok(id)
    }

    /// RemoveUnit 面（显式移除；Alive/Dead 均可入 Removed；Removed 再移除=拒绝）。
    pub fn battle_remove(&mut self, id: EntityId) -> Result<EntityId, BattleReject> {
        let Some(st) = self.battle_slot_mut(id) else {
            let r = BattleReject::UnknownEntity { id };
            self.battle_journal_push(
                None,
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        };
        if st.lifecycle == CombatLifecycle::Removed {
            let r = BattleReject::AlreadyRemoved { id };
            self.battle_journal_push(
                Some(id),
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        }
        st.lifecycle = CombatLifecycle::Removed;
        // 移除即失去攻击目标面（目标侧绑定不回收——持有方显式重绑/清）。
        st.attack_target = None;
        self.battle_journal_push(Some(id), BattleOp::Removed { entity: id });
        Ok(id)
    }

    /// 绑定攻击目标（显式输入；攻击者与目标均须 Alive；覆盖旧绑定）。
    pub fn battle_bind_target(
        &mut self,
        attacker: EntityId,
        target: EntityId,
    ) -> Result<(), BattleReject> {
        // 两槽先只读校验（借用分阶段——写面最后一次性落地）。
        let attacker_lifecycle = match self.battle_slot(attacker) {
            None => {
                let r = BattleReject::UnknownEntity { id: attacker };
                self.battle_journal_push(
                    None,
                    BattleOp::Rejected {
                        entity: Some(attacker),
                        reason: r,
                    },
                );
                return Err(r);
            }
            Some(st) => st.lifecycle,
        };
        if attacker_lifecycle != CombatLifecycle::Alive {
            let r = BattleReject::NotAlive {
                id: attacker,
                lifecycle: attacker_lifecycle,
            };
            self.battle_journal_push(
                Some(attacker),
                BattleOp::Rejected {
                    entity: Some(attacker),
                    reason: r,
                },
            );
            return Err(r);
        }
        match self.battle_slot(target) {
            None => {
                let r = BattleReject::UnknownEntity { id: target };
                self.battle_journal_push(
                    None,
                    BattleOp::Rejected {
                        entity: Some(target),
                        reason: r,
                    },
                );
                return Err(r);
            }
            Some(st) if st.lifecycle != CombatLifecycle::Alive => {
                let r = BattleReject::TargetNotAlive {
                    target,
                    lifecycle: st.lifecycle,
                };
                self.battle_journal_push(
                    Some(attacker),
                    BattleOp::Rejected {
                        entity: Some(attacker),
                        reason: r,
                    },
                );
                return Err(r);
            }
            _ => {}
        }
        if let Some(a) = self.battle.get_mut(attacker.get() as usize) {
            a.attack_target = Some(target);
        }
        self.battle_journal_push(Some(attacker), BattleOp::TargetBound { attacker, target });
        Ok(())
    }

    /// 解绑攻击目标（无绑定=无操作行——清面幂等，零状态变化不落 journal）。
    pub fn battle_clear_target(&mut self, attacker: EntityId) {
        if let Some(st) = self.battle.get_mut(attacker.get() as usize) {
            if st.attack_target.take().is_some() {
                self.battle_journal_push(Some(attacker), BattleOp::TargetCleared { attacker });
            }
        }
    }
}

/// GameTick 战斗驱动窄接口实现（trait=crate::tick_consumers::BattleLayer；
/// u32 实体值 ↔ [`EntityId`] 换算在此收敛——tick 侧零依赖单向桥）。
impl crate::tick_consumers::BattleLayer for EntityStateLayer {
    fn battle_layer_init_life(
        &mut self,
        entity: u32,
        life: f32,
        life_max: Option<f32>,
    ) -> Result<(), &'static str> {
        self.battle_init_life(EntityId::new(entity), life, life_max)
            .map_err(|r| r.name())
    }

    fn battle_layer_set_life(&mut self, entity: u32, value: f32) -> Result<(), &'static str> {
        self.battle_set_life(EntityId::new(entity), value)
            .map(|_| ())
            .map_err(|r| r.name())
    }

    fn battle_layer_damage(
        &mut self,
        source: Option<u32>,
        target: u32,
        amount: f32,
    ) -> Result<bool, &'static str> {
        self.battle_apply_damage(source.map(EntityId::new), EntityId::new(target), amount)
            .map(|face| face.killed)
            .map_err(|r| r.name())
    }

    fn battle_layer_kill(&mut self, unit: u32, source: Option<u32>) -> Result<(), &'static str> {
        self.battle_kill(EntityId::new(unit), source.map(EntityId::new))
            .map(|_| ())
            .map_err(|r| r.name())
    }

    fn battle_layer_remove(&mut self, unit: u32) -> Result<(), &'static str> {
        self.battle_remove(EntityId::new(unit))
            .map(|_| ())
            .map_err(|r| r.name())
    }

    fn battle_layer_bind(&mut self, attacker: u32, target: u32) -> Result<(), &'static str> {
        self.battle_bind_target(EntityId::new(attacker), EntityId::new(target))
            .map_err(|r| r.name())
    }

    fn battle_layer_clear(&mut self, attacker: u32) {
        self.battle_clear_target(EntityId::new(attacker));
    }

    fn battle_layer_last_seq(&self) -> u32 {
        self.battle_journal.last().map_or(0, |e| e.seq)
    }
}
