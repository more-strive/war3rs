// ===== 命中站（FUN_6f476f80 caseD_1 全式转录） =====

use super::*;

/// 目标解析（FUN_6f47ce80：掩码对 0xffffffff=关→无目标；无目标∧
/// !flag0x200→静默返；flag0x200→带空目标继续）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TargetResolution {
    /// 静默返回（零伤害零 journal 伤害行）。
    SilentReturn,
    /// 无目标继续（flag0x200 置——命中路径走到应用门即止）。
    NoTargetContinue,
    /// 目标在场（FUN_6f044150 走查产物=显式输入）。
    Target(u32),
}

/// 目标解析纯函数。
pub fn resolve_target(
    masks_closed: bool,
    walker_target: Option<u32>,
    ability_flag_0x200: bool,
) -> TargetResolution {
    if masks_closed {
        // 掩码对==0xffffffff：走查体不被咨询。
        return if ability_flag_0x200 {
            TargetResolution::NoTargetContinue
        } else {
            TargetResolution::SilentReturn
        };
    }
    match walker_target {
        Some(t) => TargetResolution::Target(t),
        None => {
            if ability_flag_0x200 {
                TargetResolution::NoTargetContinue
            } else {
                TargetResolution::SilentReturn
            }
        }
    }
}

/// miss 三源输入（闪避能力链+第二判定〔体未取=沿留③〕+ChanceToMiss 随机门
/// 抽签结果〔FUN_6f675f70 对常量比较=宿主供给布尔〕+双方地形高）。
#[derive(Debug, Clone, PartialEq)]
pub struct MissInputs {
    /// 受击方闪避能力链（`attack_exec::evasion_check` 单一源消费）。
    pub evasion_abilities: Vec<EvasionAbility>,
    /// 第二判定命中（FUN_6f46ef50 体未取——显式输入）。
    pub second_check_hit: bool,
    /// ChanceToMiss 随机门结果（rand<常量 比较的宿主侧布尔）。
    pub chance_to_miss_draw_ge: bool,
    /// 攻击方地形高（h1）。
    pub attacker_height: f32,
    /// 受击方地形高（h2）。
    pub defender_height: f32,
}

impl Default for MissInputs {
    fn default() -> Self {
        MissInputs {
            evasion_abilities: Vec::new(),
            second_check_hit: false,
            chance_to_miss_draw_ge: false,
            attacker_height: 0.0,
            defender_height: 0.0,
        }
    }
}

/// 攻击执行输入（E-0257 Execute 实参域+运行期显式供给）。
///
/// derive＝仅 Debug：`death_anim`（死亡站动画通道，含 `&mut UnitAnim`）不可 Clone/PartialEq
/// （UANIM-W5 接线；通道缺席 `None`＝既有形零变化）。
#[derive(Debug)]
pub struct AttackExecuteInputs<'a> {
    /// 攻击者（句柄/EntityId 整值——伤害包源对象）。
    pub attacker: u32,
    /// unit+0x22&1（远程位——flags 0x100/0x180 分派）。
    pub ranged_bit: bool,
    /// 掩码对关闭（unit+0x6c&+0x70==0xffffffff）。
    pub masks_closed: bool,
    /// 能力链走查目标（FUN_6f044150 产物——显式输入）。
    pub walker_target: Option<u32>,
    /// this+0x20&0x200（无目标继续门）。
    pub ability_flag_0x200: bool,
    /// 武器槽（+0x2b8 当前索引选——`weapon_index` 定槽）。
    pub weapon: &'a WeaponSlotInputs,
    /// 武器索引（this+0x2b8——Execute 暂存/还原面）。
    pub weapon_index: i32,
    /// miss 三源输入。
    pub miss: MissInputs,
    /// 投掷旗（caseD_1 param_1——弹道生成条件之一；case 4 恒真）。
    pub missile_flag: bool,
    /// 应用门读数（FUN_6f6620e0(target,packet)==0 才落承伤；体未档）。
    pub apply_gate_open: bool,
    /// 效果带应答态（case 2/3/5/6/7/8——FUN_6f662xxx 六槽查询派发带内
    /// 能力 vt+槽 应答；产品=显式输入）。
    pub effect_band_handled: bool,
    /// 效果装配输入（case 2/3/5/6/7/8 臂：前缀→基体→公共尾→发布体——
    /// [`assemble_effect`]；引擎序先于能力带派发）。
    pub effect: EffectAssemblyInputs,
    /// 死亡处理输入（致死时消费）。
    pub death: DeathProcessInputs,
    /// 死亡站动画通道（UANIM-W5 宿主侧接线——e0336.md 消费注记二沿留的切换点）：
    /// `Some` ⇒ 致死时按引擎时序先投死亡转移一次（`FUN_6f65ab50(1,1)`，站 0x6f65c51a，
    /// 先于七步）再走七步＝[`death_process_with_death_transition`]；`None` ⇒ 纯七步
    /// （[`death_process`] 既有形零变化）。生产宿主（tick_exec/host 域）接线＝后续窗；
    /// `flags_5c` 镜像不得与 `target` 别名（调用方持有）。
    pub death_anim: Option<DeathAnimChannel<'a>>,
}

/// 武器槽输入（E-0257 来源拷贝表 rec 索引钉定；i∈{0,1}）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponSlotInputs {
    /// dice（rec[0xe]→+0x88+i*4）。
    pub dice: i32,
    /// sides（rec[0xf]→+0x94+i*4）。
    pub sides: i32,
    /// plus 分量一（rec[0x10]→+0xa0+i*4）。
    pub plus_a: f32,
    /// plus 分量二（+0xac+i*4——**来源域未证=E-0257 沿留②**，显式供给）。
    pub plus_b: f32,
    /// 武器类型（rec[0x11]→+0xdc+i*4；{1,4}=已证命中路径）。
    pub weapon_type: i32,
    /// 武器声槽（rec[0x12]→+0xe8+i*4——伤害包 weapontype 域）。
    pub weapon_sound: u32,
}

impl WeaponSlotInputs {
    /// 掷算四参（`attack_exec::WeaponRollParams` 形）。
    pub fn roll_params(&self) -> WeaponRollParams {
        WeaponRollParams {
            dice: self.dice,
            sides: self.sides,
            plus: self.plus_a + self.plus_b,
        }
    }
}

/// 攻击目标面（承伤域+腐化域；flags_5c 双域同步=死亡处理内置）。
#[derive(Debug, Clone, PartialEq)]
pub struct AttackTargetFace {
    /// 目标句柄（事件行源对象）。
    pub handle: u32,
    /// 承伤域（`receive_damage` 单一源状态像）。
    pub damage: UnitDamageState,
    /// 腐化域（`unit_decay` 状态像——flags_5c 与承伤域同 dword）。
    pub decay: DecayUnitState,
}

/// 攻击链 journal 行。
#[derive(Debug, Clone, PartialEq)]
pub enum AttackChainOp {
    /// 静默返回（无目标∧!flag0x200）。
    SilentReturn,
    /// 目标解析产物。
    TargetResolved { resolution: TargetResolution },
    /// 掷算产物（FUN_6f47b230——负值归零后；引擎序=switch 前恒发）。
    DamageRolled { outcome: RollOutcome },
    /// 伤害包构造（FUN_6f685690：dt=0x10 字面量/attacktype=构造器 0；
    /// 引擎序=switch 前恒发〔E-0257 增补一 case dump 判读——default 分支
    /// 亦先发包后零动作〕）。
    PacketBuilt {
        flags: u32,
        dt: u32,
        weapon_type: u32,
        attack_type: u32,
    },
    /// 武器 switch 分派（`this[0xdc+i*4]`）。
    WeaponSwitch { wtype: i32 },
    /// 效果装配（case 2/3/5/6/7/8 臂：per-case 前缀→基体→公共尾→发布体——
    /// E-0257 增补三/四消费；引擎序在能力带派发之前；`writes`=效果对象域写
    /// 数；`unsupported`=库内无体面〔基体 B′/尾 FUN_6f3f88b0/owner 面缺省〕）。
    EffectAssembled {
        path: EffectAssemblyPath,
        writes: u32,
        unsupported: Option<EffectAssemblyUnsupported>,
    },
    /// 效果派发骨架（case 2/3/5/6/7/8——FUN_6f662xxx 六体=能力带
    /// 0x1b..0x29 六槽查询派发；handled=带内能力应答态，产品=显式
    /// 供给；false→回退〔FUN_6f479xxx=效果对象重挂+引用转移〕）。
    EffectDispatched {
        wtype: i32,
        slot: u32,
        handled: bool,
    },
    /// default 分支（0 等——已证零动作）。
    DefaultNoDamage { wtype: i32 },
    /// miss 三源判定（FUN_6f6b7160）。
    MissGate { missed: bool },
    /// Miss 飘字（FUN_6f6b8c00——missed 真臂；零承伤）。
    MissText,
    /// 弹道生成（FUN_6f6ba7b0——呈现逻辑面；飞行积分=沿留④；
    /// 键/类型=FUN_6f66ea60(1) 选择）。
    MissileSpawn { key: u32, mtype: u32 },
    /// 应用门（FUN_6f6620e0；闭=零承伤）。
    ApplyGate { open: bool },
    /// 承伤管线拒绝（`receive_damage` Err 面——含已死防线 DeadGate）。
    PipelineRefused { blocked: DamageBlocked },
    /// 承伤管线落血成功。
    PipelineApplied {
        applied: f32,
        final_amount: f32,
        life_after: f32,
        death: crate::entity_store::DeathGateOutcome,
    },
    /// 死亡处理七步（致死时）。
    DeathProcessed { ops: Vec<DeathProcessOp> },
}

/// 攻击链事件行（脚本/实体/呈现一致状态供给面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AttackChainEvent {
    /// 命中（源=攻击者——GetEventDamageSource 面；量=管线 applied）。
    Damaged {
        attacker: u32,
        target: u32,
        amount: f32,
    },
    /// 未命中（零伤害）。
    Missed { attacker: u32, target: u32 },
    /// 死亡（垂死=GetTriggerUnit/GetDyingUnit 面；killer=GetKillingUnit 面；
    /// keys=三键引擎序）。
    Death {
        dying: u32,
        killer: Option<u32>,
        keys: [u32; 3],
    },
}

/// 命中站产出。
#[derive(Debug, Clone, PartialEq)]
pub enum AttackOutcome {
    /// 静默返回。
    SilentReturn,
    /// 效果分支（case 2/3/5/6/7/8 骨架——伤害包已发、不进承伤；装配段已逐句
    /// （见 [`AttackChainOp::EffectAssembled`]），能力带派发/回退两段体族
    /// 未逐句，结构化不静默）。
    EffectBranch {
        wtype: i32,
        slot: u32,
        handled: bool,
    },
    /// default 分支零动作（已证——伤害包已发、零承伤）。
    DefaultNoDamage { wtype: i32 },
    /// miss（零承伤）。
    Missed,
    /// 应用门闭（含无目标+flag0x200 形——FUN_6f6620e0 拒）。
    ApplyGateClosed,
    /// 承伤管线拒绝（重复伤害/免疫/格挡等——`DamageBlocked` 面）。
    PipelineRefused { blocked: DamageBlocked },
    /// 命中落血（`death`=跨越三态）。
    Hit {
        applied: f32,
        life_after: f32,
        death: crate::entity_store::DeathGateOutcome,
    },
}

/// 命中站报告。
#[derive(Debug, Clone, PartialEq)]
pub struct AttackExecuteReport {
    pub ops: Vec<AttackChainOp>,
    pub events: Vec<AttackChainEvent>,
    pub outcome: AttackOutcome,
    /// 致死时的死亡处理产出（含三键发射契约）。
    pub death: Option<DeathProcessReport>,
}

/// 命中站（FUN_6f476f80 caseD_1 全式； halted 攻击者拒绝执行=停单面）。
///
/// 序：目标解析（掩码对+flag0x200 门）→武器 switch（{1,4}→命中路径/
/// 2/3/5/6/7/8→结构化 Unsupported/default→零动作）→miss 三源→
/// 〔missed→MissText 零承伤〕→弹道生成 journal→应用门→掷算→伤害包
/// （dt=0x10/attacktype=0/flags 按远程位/weapontype=武器声槽）→
/// 承伤管线（`receive_damage` 单一源）→致死→死亡站（通道在场＝转移前置＋七步，引擎时序
/// R141/UANIM-EV4 §(二)；缺席＝纯七步）。
#[allow(clippy::too_many_arguments)]
pub fn execute_attack(
    inputs: &mut AttackExecuteInputs<'_>,
    cycle: &AttackCycleState,
    target: Option<&mut AttackTargetFace>,
    globals: &mut RuntimeGlobals,
    gameplay: &dyn GamePlaySource,
    rd_inputs: &ReceiveDamageInputs,
    modifiers: &mut [&mut dyn DamageModifier],
    draws: &mut dyn Iterator<Item = u64>,
) -> AttackExecuteReport {
    let mut ops = Vec::new();
    let mut events = Vec::new();
    // 停单门（死亡处理器 vt+0x98 面——模型承载：halted 后不执行）。
    if cycle.halted {
        return AttackExecuteReport {
            ops,
            events,
            outcome: AttackOutcome::SilentReturn,
            death: None,
        };
    }
    // 目标解析（FUN_6f47ce80 掩码对+Execute 首门）。
    let resolution = resolve_target(
        inputs.masks_closed,
        inputs.walker_target,
        inputs.ability_flag_0x200,
    );
    ops.push(AttackChainOp::TargetResolved { resolution });
    match resolution {
        TargetResolution::SilentReturn => {
            ops.push(AttackChainOp::SilentReturn);
            return AttackExecuteReport {
                ops,
                events,
                outcome: AttackOutcome::SilentReturn,
                death: None,
            };
        }
        _ => {}
    }
    // 掷算+伤害包（FUN_6f47b230/FUN_6f685690——E-0257 增补一 case dump
    // 判读：引擎序=switch 前恒发；caseD_1 只做 miss/应用门/承伤）。
    let outcome_roll = get_damage_amount(&inputs.weapon.roll_params(), globals.cap_6fbb81d8, draws);
    ops.push(AttackChainOp::DamageRolled {
        outcome: outcome_roll,
    });
    let amount = match outcome_roll {
        RollOutcome::Rolled(v) => v,
        // dice≤0 告警臂/BogusZero 与 >16 结构化臂：零伤害面（不猜值）。
        RollOutcome::BogusZero => 0.0,
        RollOutcome::NormalApproxUnclosed { .. } => {
            // 结构化未闭合：不落承伤（零伤害+未支持注记=DamageRolled 行
            // 承载未闭合态）。
            return AttackExecuteReport {
                ops,
                events,
                outcome: AttackOutcome::ApplyGateClosed,
                death: None,
            };
        }
    };
    let flags = damage_flags(inputs.ranged_bit);
    ops.push(AttackChainOp::PacketBuilt {
        flags,
        dt: 0x10,
        weapon_type: inputs.weapon.weapon_sound,
        attack_type: 0,
    });
    // 武器 switch（this[0xdc+i*4]）。
    let wtype = inputs.weapon.weapon_type;
    ops.push(AttackChainOp::WeaponSwitch { wtype });
    match wtype {
        1 | 4 => {} // caseD_1 命中路径（case 4=param_1 恒 1 投掷旗）。
        2 | 3 | 5 | 6 | 7 | 8 => {
            // 效果装配（E-0257 增补三/四：构造器→前缀→基体→公共尾→发布体——
            // dump 6f476f80 L146..L370 引擎序先于能力带派发 FUN_6f662xxx）。
            let assembly = assemble_effect(wtype, &inputs.effect);
            ops.push(AttackChainOp::EffectAssembled {
                path: assembly.path,
                writes: assembly.writes.len() as u32,
                unsupported: assembly.unsupported,
            });
            // 效果派发骨架（FUN_6f662xxx 六槽查询派发；handled=带内能力
            // 应答显式供给；false→回退 FUN_6f479xxx 形）。
            let slot = effect_case_slot(wtype).expect("slot table");
            ops.push(AttackChainOp::EffectDispatched {
                wtype,
                slot,
                handled: inputs.effect_band_handled,
            });
            return AttackExecuteReport {
                ops,
                events,
                outcome: AttackOutcome::EffectBranch {
                    wtype,
                    slot,
                    handled: inputs.effect_band_handled,
                },
                death: None,
            };
        }
        _ => {
            // default 分支=已证零动作（伤害包已发、零承伤）。
            ops.push(AttackChainOp::DefaultNoDamage { wtype });
            return AttackExecuteReport {
                ops,
                events,
                outcome: AttackOutcome::DefaultNoDamage { wtype },
                death: None,
            };
        }
    }
    // miss 三源（FUN_6f6b7160——目标在场与否不影响判定序）。
    let evasion_hit = missed_precheck(&inputs.miss);
    let is_missed = missed(
        evasion_hit,
        inputs.miss.second_check_hit,
        inputs.miss.chance_to_miss_draw_ge,
        inputs.miss.attacker_height,
        inputs.miss.defender_height,
    );
    ops.push(AttackChainOp::MissGate { missed: is_missed });
    if is_missed {
        ops.push(AttackChainOp::MissText);
        if let Some(t) = &target {
            events.push(AttackChainEvent::Missed {
                attacker: inputs.attacker,
                target: t.handle,
            });
        }
        return AttackExecuteReport {
            ops,
            events,
            outcome: AttackOutcome::Missed,
            death: None,
        };
    }
    // 弹道生成（目标在场∧〔投掷旗∨case 4 恒投掷〕——呈现逻辑面；
    // FUN_6f66ea60(1) 类型选择；case 4=param_1 恒 1=E-0257 增补一
    // case dump 直证）。
    let missile_flag = inputs.missile_flag || wtype == 4;
    if missile_flag {
        if let Some(t) = &target {
            let (key, mtype) = if rd_inputs.q_66ea60_nonzero {
                (chain_va::MISSILE_KEY_ISPR, 2)
            } else {
                (chain_va::MISSILE_KEY_ALT, 1)
            };
            ops.push(AttackChainOp::MissileSpawn { key, mtype });
            let _ = t;
        }
    }
    // 应用门（FUN_6f6620e0=能力带第七槽 vt+0x154 查询派发——六效果槽
    // 0x13c..0x150 同族；无目标+flag0x200 形=门闭）。
    let gate_open = inputs.apply_gate_open && target.is_some();
    ops.push(AttackChainOp::ApplyGate { open: gate_open });
    if !gate_open {
        return AttackExecuteReport {
            ops,
            events,
            outcome: AttackOutcome::ApplyGateClosed,
            death: None,
        };
    }
    let target = target.unwrap();
    // 伤害包（FUN_6f685690：dt=0x10 字面量；attacktype=构造器 0——覆写站
    // 在 native 入口不在 Execute 路径；amount=switch 前掷算值）。
    let mut packet = WidgetDamageData::new(
        UnitRef::new(inputs.attacker),
        inputs.weapon.weapon_sound,
        flags,
        amount,
        0x10,
        0,
    );
    // 承伤管线（vt+0x120=CUnit::ReceiveDamage——单一源）。
    match rd_receive_damage(
        &mut target.damage,
        globals,
        gameplay,
        rd_inputs,
        modifiers,
        &mut packet,
    ) {
        Err(refused) => {
            ops.push(AttackChainOp::PipelineRefused {
                blocked: refused.blocked.clone(),
            });
            AttackExecuteReport {
                ops,
                events,
                outcome: AttackOutcome::PipelineRefused {
                    blocked: refused.blocked,
                },
                death: None,
            }
        }
        Ok(applied) => {
            ops.push(AttackChainOp::PipelineApplied {
                applied: applied.applied,
                final_amount: applied.final_amount,
                life_after: target.damage.life.value_78,
                death: applied.death,
            });
            events.push(AttackChainEvent::Damaged {
                attacker: inputs.attacker,
                target: target.handle,
                amount: applied.applied,
            });
            // 致死→死亡站（E-0247 跨越 Died 支）。引擎时序（R141/UANIM-EV4 §(二)）＝
            // 0xd019f 守卫 FUN_6f65c480 内转移 `FUN_6f65ab50(1,1)`（站 0x6f65c51a）先于
            // 0xD0164→FUN_6f656da0 七步——通道在场 ⇒ 转移前置包装；缺席 ⇒ 纯七步（既有形）。
            let death_report = if applied.death == crate::entity_store::DeathGateOutcome::Died {
                let report = match inputs.death_anim.take() {
                    Some(ch) => death_process_with_death_transition(&inputs.death, target, ch),
                    None => death_process(&inputs.death, target),
                };
                events.push(AttackChainEvent::Death {
                    dying: target.handle,
                    killer: inputs.death.killer,
                    keys: report.emission.keys,
                });
                ops.push(AttackChainOp::DeathProcessed {
                    ops: report.ops.clone(),
                });
                Some(report)
            } else {
                None
            };
            AttackExecuteReport {
                ops,
                events,
                outcome: AttackOutcome::Hit {
                    applied: applied.applied,
                    life_after: target.damage.life.value_78,
                    death: applied.death,
                },
                death: death_report,
            }
        }
    }
}

/// miss 前置（源①闪避总站——`atk::evasion_check` 单一源）。
fn missed_precheck(miss: &MissInputs) -> bool {
    atk::evasion_check(&miss.evasion_abilities)
}
