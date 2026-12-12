// ── journal/结果域 ──────────────────────────────────────────────────────

use super::*;

/// 管线步骤 journal（意图面+数值面审计序；G 按行接线真实域）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RdStep {
    /// 近战反击钩意图（FUN_6f677900；体未逐=E-0240 未决⑦族）。
    CounterattackHook { source: UnitRef },
    /// 修正器臂执行（round=1/2；category=vt+0xf8 值）。
    ModifierApplied { round: u8, category: u32 },
    /// FUN_6f3585d0 意图（flags&2==0 域，bit9 清∧源在场∧q66e630）。
    AcquireNotify,
    /// FUN_6f650fd0 意图（flags&0x40 门；体=源侧枚举请求域）。
    CallForHelpIntent { with_acquire: bool },
    /// FUN_6f6357c0 终算步意图（定位域；零数值效应在档）。
    PreFinalStep,
    /// 零值承伤事件意图（FUN_6f67f340(&0.0, attack)——含 0x80234 在册门+监听面）。
    ZeroDamageEvent,
    /// 0x80234 事件意图（在册门过；value=final）。
    DamageEvent80234 { value: f32 },
    /// 对象级监听通知意图（vt+0x170；capped=min(value, life@notify 时)）。
    ObjectListenerNotify { capped: f32 },
    /// 写终端落账（含差报 wire 像+抑制门/监听计数审计；「36B」记法勘正＝
    /// 报体满写窗 0x2C〔`docs/evidence/e0247.md` 勘误注记一(a)〕，
    /// wire 像＝E-0240 §⑤ 登记 9 dword 面）。
    LifeWritten {
        outcome: LifeWriteOutcome,
        report: FloatDiffReport,
        diff_suppressed_4f: bool,
        listener_count_64: u32,
    },
    /// CEvent 0xd01e6 尾钩意图（FUN_6f6337a0；SetLife/Heal 共同）。
    CEvent01e6,
    /// 死亡跨越门（E-0247 三态；=entity_store::death_gate_e0247 复用）。
    DeathCrossing { outcome: DeathGateOutcome },
    /// +0x5c 0x2000 瞬置。
    Flags2000Set,
    /// +0x5c 0x2000 条件清（前置位清才清）。
    Flags2000Cleared,
    /// 观察者归因写意图（FUN_6f206680；handle=extra≠0 时 extra 位型 else packet.source）。
    AttributionPairWrite { handle: u32 },
    /// 观察者归因对复位意图（+0x94/+0x95←−1,−1）。
    ObserverPairReset,
}

/// 门序拒绝（各早退=状态零变化；`*out=0.0f` 覆写 out 初值 0x100 的位形由
/// out_after/Blocked 承载）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DamageBlocked {
    /// 已死门（+0x5c&0x100；E-0247 重复写零防线）。
    DeadGate,
    /// dt 豁免链命中。
    DtImmunity {
        class: DtImmunityClass,
        source: ImmunitySource,
    },
    /// 格挡位（flags&4，一轮修正器后判定）。
    BlockFlag,
    /// 吸收位（flags&0x10；零事件已 journal）。
    AbsorbFlag,
    /// 零量门（amount==0.0 ∨ +0x20 bit8∧flags&0x20==0；零事件已 journal）。
    ZeroAmount {
        zero_packet: bool,
        unit_flag_gate: bool,
    },
    /// 二轮修正器改零（amount==0.0 断链）。
    ModifierZeroed { category: u32 },
    /// 落血门关闭（重读 amount==0 ∨ 旗组合负；不可达位形=如实编码）。
    LifeWriteGateClosed,
    /// 数值域未闭合（结构化拒绝——不吞调用不假定通过）。
    Unclosed(NumericRefusal),
}

/// dt 豁免类（bVar1/bVar2 分类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DtImmunityClass {
    /// bVar1（vt+0x11c/+0x15c 链）。
    Class1,
    /// bVar2（+0x158 链）。
    Class2,
}

/// 豁免命中源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImmunitySource {
    /// vt+0x11c 查询命中。
    Vt11c,
    /// +0x15c 计数>0。
    Counter15c,
    /// +0x158 计数>0。
    Counter158,
}

/// 管线成功面（`*out` 最终值=−实际应用量；各乘数与 journal 全审计承载）。
#[derive(Debug, Clone, PartialEq)]
pub struct DamageApplied {
    /// `*param_1` 最终值（=−实际应用量；门序早退时为 Err 面）。
    pub out_after: f32,
    /// 实际应用量（=−写侧 actual；CUnit 体 void 只写 out——同值审计位）。
    pub applied: f32,
    /// 通知面 final（归因域切换后值）。
    pub final_amount: f32,
    /// 护甲乘数（支未触发=None）。
    pub armor_multiplier: Option<f32>,
    /// DamageBonus 乘数（门未过=None）。
    pub bonus_multiplier: Option<f32>,
    /// Ethereal 乘数（门未过=None）。
    pub ethereal_multiplier: Option<f32>,
    /// 夹取值（min(负值夹零, cap)）。
    pub clamped: f32,
    /// 死亡跨越三态。
    pub death: DeathGateOutcome,
    /// 全序 journal。
    pub journal: Vec<RdStep>,
}

/// 管线拒绝面（journal 携带至拒绝点为止的全序）。
#[derive(Debug, Clone, PartialEq)]
pub struct DamageRefused {
    pub blocked: DamageBlocked,
    pub journal: Vec<RdStep>,
}

/// 承伤通知面（FUN_6f67f340 体转录：0x80234 在册门→事件意图；attack∧源在场∧
/// 掩码对→min(value, life@now) 封顶监听意图）。`source_present`=packet.source≠0。
pub(super) fn push_notify(
    journal: &mut Vec<RdStep>,
    inputs: &ReceiveDamageInputs,
    state: &UnitDamageState,
    source_present: bool,
    value: f32,
) {
    if inputs.event_80234_registered {
        journal.push(RdStep::DamageEvent80234 { value });
    }
    if inputs.attack_flag && source_present && state.mask_1dc & state.mask_1e0 != 0xffff_ffff {
        let life_now = state.life.value_78;
        // 班I FUN_6f67f340：`final < life ∨ final == life`→取 final，否则取 life=min。
        let capped = if value < life_now || value == life_now {
            value
        } else {
            life_now
        };
        journal.push(RdStep::ObjectListenerNotify { capped });
    }
}
