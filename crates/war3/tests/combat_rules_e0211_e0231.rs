//! 战斗规则独立模型测试（E-0211 注册锚/恒等族 × E-0231 journal/回放纪律消费；
//! 2026-11-16 刀面，纯消费零新取证）。
//!
//! 覆盖面（任务书限定六项）：生命周期七类转移 / 非法转移拒绝且状态不改变 /
//! 事件序号单调 / Pending 事件确定性回放 / 恒等 native / 错误输入结构化返回。
//! 红线钉死：零伤害公式断言（无生命值域）、零自动事件断言（Pending 只登记
//! ——E-0231 未决① 战斗伤害 Unsupported 在册）。

use std::collections::HashSet;

use war3::world_runtime::combat_rules::{
    combat_va, convert_attack_type, convert_damage_type, convert_unit_state, convert_weapon_type,
    transition_allowed, CombatIntent, CombatJournalEntry, CombatOp, CombatRejection, CombatRules,
    LifecycleState, LifecycleTransition, PendingBattleKind, UnitId,
};

fn unit(raw: u32) -> UnitId {
    UnitId::new(raw)
}

fn spawned(rules: &mut CombatRules, raw: u32) -> UnitId {
    let id = unit(raw);
    rules
        .submit(CombatIntent::Spawn { unit: id })
        .expect("spawn");
    id
}

/// T1 生命周期七类转移：七类逐一施加（from→to 断言）+ 真值表 7×3 全表 +
/// journal LifecycleMoved 行全承载 + 注册锚钉值（E-0211 NATIVE_TABLE）。
#[test]
fn lifecycle_seven_transitions() {
    // 真值表全表（七类 × 三态；Spawn 带外恒 false——合法域=不在册）。
    let states = [
        LifecycleState::Alive,
        LifecycleState::Dead,
        LifecycleState::Removed,
    ];
    let transitions = [
        LifecycleTransition::Spawn,
        LifecycleTransition::Kill,
        LifecycleTransition::TimedLifeExpire,
        LifecycleTransition::Remove,
        LifecycleTransition::RemoveCorpse,
        LifecycleTransition::CorpseExpire,
        LifecycleTransition::Resurrect,
    ];
    for t in transitions {
        for from in states {
            assert_eq!(
                transition_allowed(from, t),
                t.from_state() == Some(from),
                "truth table mismatch: {from:?} + {:?}",
                t
            );
        }
    }
    // 七类 from→to 定谳（模型单一源 from_state/to_state 的显式钉值）。
    let edges = [
        (LifecycleTransition::Spawn, None, LifecycleState::Alive),
        (
            LifecycleTransition::Kill,
            Some(LifecycleState::Alive),
            LifecycleState::Dead,
        ),
        (
            LifecycleTransition::TimedLifeExpire,
            Some(LifecycleState::Alive),
            LifecycleState::Dead,
        ),
        (
            LifecycleTransition::Remove,
            Some(LifecycleState::Alive),
            LifecycleState::Removed,
        ),
        (
            LifecycleTransition::RemoveCorpse,
            Some(LifecycleState::Dead),
            LifecycleState::Removed,
        ),
        (
            LifecycleTransition::CorpseExpire,
            Some(LifecycleState::Dead),
            LifecycleState::Removed,
        ),
        (
            LifecycleTransition::Resurrect,
            Some(LifecycleState::Dead),
            LifecycleState::Alive,
        ),
    ];
    for (t, from, to) in edges {
        assert_eq!(t.from_state(), from, "{t:?}");
        assert_eq!(t.to_state(), to, "{t:?}");
    }
    // 注册锚钉值（E-0211 表 375/485/486/529/513/212/457 号——体未取证，仅锚面）。
    let anchors = [
        (LifecycleTransition::Spawn, combat_va::CREATE_UNIT),
        (LifecycleTransition::Kill, combat_va::KILL_UNIT),
        (
            LifecycleTransition::TimedLifeExpire,
            combat_va::UNIT_APPLY_TIMED_LIFE,
        ),
        (LifecycleTransition::Remove, combat_va::REMOVE_UNIT),
        (LifecycleTransition::RemoveCorpse, combat_va::REMOVE_UNIT),
        (
            LifecycleTransition::CorpseExpire,
            combat_va::UNIT_SUSPEND_DECAY,
        ),
        (LifecycleTransition::Resurrect, combat_va::REVIVE_HERO),
    ];
    for (t, va) in anchors {
        assert_eq!(t.native_anchor(), va, "{t:?}");
    }
    assert_eq!(combat_va::CREATE_UNIT, 0x6f1d_eef0);
    assert_eq!(combat_va::KILL_UNIT, 0x6f1e_fcd0);
    assert_eq!(combat_va::REMOVE_UNIT, 0x6f1f_2f80);
    assert_eq!(combat_va::UNIT_APPLY_TIMED_LIFE, 0x6f1f_a950);
    assert_eq!(combat_va::UNIT_SUSPEND_DECAY, 0x6f1f_b3d0);
    assert_eq!(combat_va::GET_DECAYING_UNIT, 0x6f1e_1ed0);
    assert_eq!(combat_va::REVIVE_HERO, 0x6f1f_3300);

    // 七类逐一施加（各自独立单位，互不干扰）。
    let mut rules = CombatRules::new();
    let a = spawned(&mut rules, 1); // Spawn：∅→Alive
    assert_eq!(rules.state(a), Some(LifecycleState::Alive));

    let b = spawned(&mut rules, 2); // Kill：Alive→Dead
    rules
        .submit(CombatIntent::Kill {
            unit: b,
            source: Some(a),
        })
        .expect("kill");
    assert_eq!(rules.state(b), Some(LifecycleState::Dead));

    let c = spawned(&mut rules, 3); // TimedLifeExpire：Alive→Dead（先装定）
    rules
        .submit(CombatIntent::ArmTimedLife {
            unit: c,
            buff_id: 0x42,
            duration: 37.5,
        })
        .expect("arm");
    rules
        .submit(CombatIntent::ExpireTimedLife { unit: c })
        .expect("expire");
    assert_eq!(rules.state(c), Some(LifecycleState::Dead));

    let d = spawned(&mut rules, 4); // Remove：Alive→Removed
    rules
        .submit(CombatIntent::Remove { unit: d })
        .expect("remove");
    assert_eq!(rules.state(d), Some(LifecycleState::Removed));

    let e = spawned(&mut rules, 5); // RemoveCorpse：Dead→Removed（同 RemoveUnit 意图）
    rules
        .submit(CombatIntent::Kill {
            unit: e,
            source: None,
        })
        .expect("kill");
    rules
        .submit(CombatIntent::Remove { unit: e })
        .expect("remove");
    assert_eq!(rules.state(e), Some(LifecycleState::Removed));

    let f = spawned(&mut rules, 6); // CorpseExpire：Dead→Removed
    rules
        .submit(CombatIntent::Kill {
            unit: f,
            source: None,
        })
        .expect("kill");
    rules
        .submit(CombatIntent::CorpseExpire { unit: f })
        .expect("decay");
    assert_eq!(rules.state(f), Some(LifecycleState::Removed));

    let g = spawned(&mut rules, 7); // Resurrect：Dead→Alive
    rules
        .submit(CombatIntent::Kill {
            unit: g,
            source: None,
        })
        .expect("kill");
    rules
        .submit(CombatIntent::Resurrect { unit: g })
        .expect("resurrect");
    assert_eq!(rules.state(g), Some(LifecycleState::Alive));

    // journal LifecycleMoved 行：确定性序+from/to/转移类全承载。
    // Spawn 面=Spawned 行（非 LifecycleMoved）；死亡/移除路径的中间 Kill 行
    // 如实计数：9 行（Kill×3+Expire+Remove+RemoveCorpse+Decay+Resurrect+…）。
    let moved: Vec<&CombatJournalEntry> = rules
        .journal()
        .iter()
        .filter(|e| matches!(e.op, CombatOp::LifecycleMoved { .. }))
        .collect();
    let seq_transitions: Vec<LifecycleTransition> = moved
        .iter()
        .map(|e| match e.op {
            CombatOp::LifecycleMoved { transition, .. } => transition,
            other => panic!("expected LifecycleMoved, got {other:?}"),
        })
        .collect();
    assert_eq!(
        seq_transitions,
        vec![
            LifecycleTransition::Kill,            // b
            LifecycleTransition::TimedLifeExpire, // c
            LifecycleTransition::Remove,          // d
            LifecycleTransition::Kill,            // e（死亡中转）
            LifecycleTransition::RemoveCorpse,    // e
            LifecycleTransition::Kill,            // f（死亡中转）
            LifecycleTransition::CorpseExpire,    // f
            LifecycleTransition::Kill,            // g（死亡中转）
            LifecycleTransition::Resurrect,       // g
        ]
    );
    // 七类全覆盖：LifecycleMoved 行覆盖六类（Kill/Expire/Remove/RemoveCorpse/
    // CorpseExpire/Resurrect）；Spawn 的 journal 面=Spawned 行（下行单断言）。
    let distinct: HashSet<&'static str> = seq_transitions.iter().map(|t| t.name()).collect();
    assert_eq!(distinct.len(), 6, "six moved classes exercised");
    assert!(!seq_transitions.contains(&LifecycleTransition::Spawn));
    // 逐行 from/to 与真值表单一源互锁。
    for entry in &moved {
        match entry.op {
            CombatOp::LifecycleMoved {
                from,
                to,
                transition,
                ..
            } => {
                assert_eq!(from, transition.from_state().unwrap());
                assert_eq!(to, transition.to_state());
            }
            other => panic!("unreachable, got {other:?}"),
        }
    }
    // Spawn 面行形状。
    assert!(matches!(rules.journal()[0].op, CombatOp::Spawned { unit } if unit == a));
    // 计数面：2 在世（a/g）+2 死亡（b/c）+3 移除（d/e/f）。
    let counts = rules.counts();
    assert_eq!((counts.alive, counts.dead, counts.removed), (2, 2, 3));
}

/// T2 非法转移拒绝且状态不改变（拒绝行落档、单位表原样）。
#[test]
fn illegal_transitions_rejected_state_unchanged() {
    let mut rules = CombatRules::new();
    let a = spawned(&mut rules, 1);
    let b = spawned(&mut rules, 2);
    rules
        .submit(CombatIntent::Kill {
            unit: b,
            source: None,
        })
        .expect("kill b");
    rules
        .submit(CombatIntent::Remove { unit: a })
        .expect("remove a");
    let setup_rows = rules.journal().len();

    // Kill 已死单位：StateDisallowed。
    match rules.submit(CombatIntent::Kill {
        unit: b,
        source: None,
    }) {
        Err(CombatRejection::StateDisallowed { unit, state, op }) => {
            assert_eq!(unit, b);
            assert_eq!(state, LifecycleState::Dead);
            assert_eq!(op, "Kill");
        }
        other => panic!("expected StateDisallowed, got {other:?}"),
    }
    assert_eq!(
        rules.state(b),
        Some(LifecycleState::Dead),
        "state unchanged"
    );

    // 各操作施加于已移除单位：InvalidObject（终态红线）。
    for intent in [
        CombatIntent::Kill {
            unit: a,
            source: None,
        },
        CombatIntent::Resurrect { unit: a },
        CombatIntent::CorpseExpire { unit: a },
        CombatIntent::Attack {
            attacker: a,
            target: b,
        },
        CombatIntent::ArmTimedLife {
            unit: a,
            buff_id: 1,
            duration: 1.0,
        },
        CombatIntent::StopAttack { attacker: a },
        CombatIntent::Remove { unit: a },
    ] {
        match rules.submit(intent) {
            Err(CombatRejection::InvalidObject { unit, state }) => {
                assert_eq!(unit, a);
                assert_eq!(state, LifecycleState::Removed);
            }
            other => panic!("expected InvalidObject, got {other:?}"),
        }
    }
    assert_eq!(
        rules.state(a),
        Some(LifecycleState::Removed),
        "state unchanged"
    );

    let c = spawned(&mut rules, 3);
    // 复活在世单位：StateDisallowed。
    match rules.submit(CombatIntent::Resurrect { unit: c }) {
        Err(CombatRejection::StateDisallowed { unit, state, op }) => {
            assert_eq!(unit, c);
            assert_eq!(state, LifecycleState::Alive);
            assert_eq!(op, "Resurrect");
        }
        other => panic!("expected StateDisallowed, got {other:?}"),
    }
    // 衰减到期施加于在世单位：StateDisallowed。
    match rules.submit(CombatIntent::CorpseExpire { unit: c }) {
        Err(CombatRejection::StateDisallowed { op, .. }) => assert_eq!(op, "CorpseExpire"),
        other => panic!("expected StateDisallowed, got {other:?}"),
    }
    // 到期施加无装定：TimedLifeNotArmed（状态不变）。
    match rules.submit(CombatIntent::ExpireTimedLife { unit: c }) {
        Err(CombatRejection::TimedLifeNotArmed { unit }) => assert_eq!(unit, c),
        other => panic!("expected TimedLifeNotArmed, got {other:?}"),
    }
    assert_eq!(rules.state(c), Some(LifecycleState::Alive));
    // 到期施加于死亡单位（死亡即清装定）：StateDisallowed。
    match rules.submit(CombatIntent::ExpireTimedLife { unit: b }) {
        Err(CombatRejection::StateDisallowed { state, op, .. }) => {
            assert_eq!(state, LifecycleState::Dead);
            assert_eq!(op, "ExpireTimedLife");
        }
        other => panic!("expected StateDisallowed, got {other:?}"),
    }
    // 重复生成：AlreadyPresent（在册态不变）。
    match rules.submit(CombatIntent::Spawn { unit: c }) {
        Err(CombatRejection::AlreadyPresent { unit }) => assert_eq!(unit, c),
        other => panic!("expected AlreadyPresent, got {other:?}"),
    }
    assert_eq!(rules.state(c), Some(LifecycleState::Alive));

    // 拒绝审计：13 拒绝行（1+7+1+1+1+1+1）；成功面新增仅 spawn c 一行。
    let rejected = rules
        .journal()
        .iter()
        .filter(|e| matches!(e.op, CombatOp::Rejected { .. }))
        .count();
    assert_eq!(rejected, 13);
    assert_eq!(rules.journal().len(), setup_rows + 13 + 1);
}

/// T3 事件序号单调：混合成功/拒绝操作下 seq 自 1 稠密严格递增。
#[test]
fn journal_seq_monotonic() {
    let mut rules = CombatRules::new();
    let a = spawned(&mut rules, 1);
    let b = spawned(&mut rules, 2);
    // 混合：拒绝（未知单位）+ 绑定 + 解除（无绑定=无行）+ 装定 + 到期 + 复活 + 移除。
    let _ = rules.submit(CombatIntent::Kill {
        unit: unit(99),
        source: None,
    }); // Rejected
    rules
        .submit(CombatIntent::Attack {
            attacker: a,
            target: b,
        })
        .expect("attack");
    rules
        .submit(CombatIntent::StopAttack { attacker: a })
        .expect("stop");
    let _ = rules.submit(CombatIntent::StopAttack { attacker: a }); // 幂等无行
    rules
        .submit(CombatIntent::ArmTimedLife {
            unit: a,
            buff_id: 7,
            duration: 2.0,
        })
        .expect("arm");
    rules
        .submit(CombatIntent::ExpireTimedLife { unit: a })
        .expect("expire");
    let _ = rules.submit(CombatIntent::Resurrect { unit: unit(98) }); // Rejected
    rules
        .submit(CombatIntent::Resurrect { unit: a })
        .expect("resurrect");
    rules
        .submit(CombatIntent::Remove { unit: b })
        .expect("remove");

    let seqs: Vec<u32> = rules.journal().iter().map(|e| e.seq).collect();
    assert_eq!(seqs.first(), Some(&1), "seq starts at 1");
    for pair in seqs.windows(2) {
        assert_eq!(pair[1], pair[0] + 1, "dense +1 monotonic");
    }
    assert_eq!(*seqs.last().unwrap(), seqs.len() as u32);
    // 幂等 StopAttack（第二次）不占行：Spawn×2+Rejected+Bound+Cleared+Armed
    // +Moved+Rejected+Moved+Moved = 10 行。
    assert_eq!(seqs.len(), 10);
}

/// 意图带（T4 专用——逐条喂入与 replay 等价断言用）。
fn replay_intent_tape() -> Vec<CombatIntent> {
    vec![
        CombatIntent::Spawn { unit: unit(1) },
        CombatIntent::Spawn { unit: unit(2) },
        CombatIntent::Spawn { unit: unit(3) },
        CombatIntent::Attack {
            attacker: unit(1),
            target: unit(2),
        },
        CombatIntent::ArmTimedLife {
            unit: unit(3),
            buff_id: 0x42,
            duration: 10.0,
        },
        CombatIntent::Kill {
            unit: unit(2),
            source: Some(unit(1)),
        },
        CombatIntent::ExpireTimedLife { unit: unit(3) },
        CombatIntent::Remove { unit: unit(2) },
        CombatIntent::CorpseExpire { unit: unit(3) },
        CombatIntent::Kill {
            unit: unit(77),
            source: None,
        },
    ]
}

/// T4 Pending 事件确定性回放：同意图带 ⇒ 同 journal/同 Pending/同状态；
/// 产出序=journal_seq 序；取走后续产不重叠、seq 不复用；死亡/移除两族
/// 只登记不点火（无第三族——复活/衰减到期无注册族对应不发明）。
#[test]
fn pending_events_deterministic_replay() {
    // 逐条喂入 vs replay：全等（journal/pending/单位表——PartialEq 全域）。
    let tape = replay_intent_tape();
    let mut incremental = CombatRules::new();
    for intent in &tape {
        let _ = incremental.submit(*intent);
    }
    let replayed = CombatRules::replay(&tape);
    assert_eq!(incremental, replayed, "same tape ⇒ same model");
    // replay 双跑：全等。
    assert_eq!(CombatRules::replay(&tape), replayed, "replay is pure");

    // 状态面（回放产物与直接断言一致）。
    assert_eq!(replayed.state(unit(1)), Some(LifecycleState::Alive));
    assert_eq!(replayed.state(unit(2)), Some(LifecycleState::Removed));
    assert_eq!(replayed.state(unit(3)), Some(LifecycleState::Removed));

    // Pending 断言：产出序=journal_seq 严格升序；Death×2+Removed×2。
    let pending = replayed.pending();
    assert_eq!(pending.len(), 4, "Death×2 + Removed×2");
    for pair in pending.windows(2) {
        assert!(pair[0].journal_seq < pair[1].journal_seq, "seq order");
    }
    // 死亡带致死方；到期死亡无对方；移除两路（RemoveCorpse/CorpseExpire）。
    assert_eq!(pending[0].kind, PendingBattleKind::Death);
    assert_eq!(pending[0].unit, unit(2));
    assert_eq!(pending[0].source, Some(unit(1)));
    assert_eq!(pending[1].kind, PendingBattleKind::Death);
    assert_eq!(pending[1].unit, unit(3));
    assert_eq!(pending[1].source, None);
    assert_eq!(pending[2].kind, PendingBattleKind::Removed);
    assert_eq!(pending[2].unit, unit(2));
    assert_eq!(pending[3].kind, PendingBattleKind::Removed);
    assert_eq!(pending[3].unit, unit(3));
    // journal_seq 各自指向产出行（LifecycleMoved 行——对账单一源）。
    for ev in pending {
        let entry = &replayed.journal()[ev.journal_seq as usize - 1];
        assert_eq!(entry.seq, ev.journal_seq);
        assert!(matches!(entry.op, CombatOp::LifecycleMoved { .. }));
    }
    // reason 注记两族相异（死亡=注册族在档激发未证；移除=模型边界）。
    assert_ne!(pending[0].reason, pending[2].reason);

    // 取走后续产：drain 后空；新事件 seq 续升不复用。
    let mut model = replayed;
    let taken = model.take_pending();
    assert_eq!(taken.len(), 4);
    assert!(model.pending().is_empty());
    let next_seq_before = model.journal().last().unwrap().seq;
    let d = unit(9);
    model
        .submit(CombatIntent::Spawn { unit: d })
        .expect("spawn");
    model
        .submit(CombatIntent::Kill {
            unit: d,
            source: None,
        })
        .expect("kill");
    let new_pending = model.pending();
    assert_eq!(new_pending.len(), 1);
    assert!(new_pending[0].journal_seq > next_seq_before);
}

/// T5 恒等 native：Convert 四族恒等 + 块界钉值（E-0211 增补T——44 体全域
/// `return param_1`；四锚在块内）。
#[test]
fn identity_natives_convert_family() {
    // 块界钉值（增补T：0x6f1db6d0..0x6f1db9f0，44 体）。
    assert_eq!(combat_va::CONVERT_BLOCK_LO, 0x6f1d_b6d0);
    assert_eq!(combat_va::CONVERT_BLOCK_HI, 0x6f1d_b9f0);
    // 四锚钉值（E-0211 natives 表 34/64/65/66 号 fn_va）。
    assert_eq!(combat_va::CONVERT_UNIT_STATE, 0x6f1d_b990);
    assert_eq!(combat_va::CONVERT_ATTACK_TYPE, 0x6f1d_b6f0);
    assert_eq!(combat_va::CONVERT_DAMAGE_TYPE, 0x6f1d_b720);
    assert_eq!(combat_va::CONVERT_WEAPON_TYPE, 0x6f1d_b9d0);
    // 四锚在块内（机械推导恒等族的成员资格）。
    for va in [
        combat_va::CONVERT_UNIT_STATE,
        combat_va::CONVERT_ATTACK_TYPE,
        combat_va::CONVERT_DAMAGE_TYPE,
        combat_va::CONVERT_WEAPON_TYPE,
    ] {
        assert!(
            va >= combat_va::CONVERT_BLOCK_LO && va < combat_va::CONVERT_BLOCK_HI,
            "convert anchor {va:#x} in identity block"
        );
    }
    // 恒等：整值原样返回（含负值/零/极值——引擎枚举值域映射未取证，照传）。
    for raw in [0i32, 1, 2, 4, 5, 7, -1, i32::MIN, i32::MAX] {
        assert_eq!(convert_unit_state(raw).get(), raw as u32);
        assert_eq!(convert_attack_type(raw).get(), raw as u32);
        assert_eq!(convert_damage_type(raw).get(), raw as u32);
        assert_eq!(convert_weapon_type(raw).get(), raw as u32);
    }
}

/// T6 错误输入结构化返回：三分拒绝（目标缺失/对象无效/状态不允许）+
/// 非法时长；字段携带细节（单位键/当前态/操作名/值）。
#[test]
fn structured_rejections_for_bad_input() {
    let mut rules = CombatRules::new();
    let a = spawned(&mut rules, 1);
    let b = spawned(&mut rules, 2);
    rules
        .submit(CombatIntent::Kill {
            unit: b,
            source: Some(a),
        })
        .expect("kill b");

    // 未知单位键：各意图一律目标缺失（重复生成=独立面 AlreadyPresent）。
    let ghost = unit(404);
    for intent in [
        CombatIntent::Spawn { unit: a },
        CombatIntent::Attack {
            attacker: ghost,
            target: a,
        },
        CombatIntent::StopAttack { attacker: ghost },
        CombatIntent::Kill {
            unit: ghost,
            source: None,
        },
        CombatIntent::Remove { unit: ghost },
        CombatIntent::ArmTimedLife {
            unit: ghost,
            buff_id: 0,
            duration: 1.0,
        },
        CombatIntent::ExpireTimedLife { unit: ghost },
        CombatIntent::CorpseExpire { unit: ghost },
        CombatIntent::Resurrect { unit: ghost },
    ] {
        let got = rules.submit(intent);
        if let CombatIntent::Spawn { .. } = intent {
            match got {
                Err(CombatRejection::AlreadyPresent { unit }) => assert_eq!(unit, a),
                other => panic!("expected AlreadyPresent, got {other:?}"),
            }
        } else {
            match got {
                Err(CombatRejection::TargetMissing { unit }) => assert_eq!(unit, ghost),
                other => panic!("expected TargetMissing, got {other:?}"),
            }
        }
    }
    // 攻击的目标端缺失也归目标缺失。
    match rules.submit(CombatIntent::Attack {
        attacker: a,
        target: ghost,
    }) {
        Err(CombatRejection::TargetMissing { unit }) => assert_eq!(unit, ghost),
        other => panic!("expected TargetMissing, got {other:?}"),
    }

    // 对象无效：移除后的单位。
    rules
        .submit(CombatIntent::Remove { unit: a })
        .expect("remove");
    match rules.submit(CombatIntent::Attack {
        attacker: a,
        target: b,
    }) {
        Err(CombatRejection::InvalidObject { unit, state }) => {
            assert_eq!(unit, a);
            assert_eq!(state, LifecycleState::Removed);
        }
        other => panic!("expected InvalidObject, got {other:?}"),
    }

    // 状态不允许：死亡攻击者/死亡目标两形。
    let c = spawned(&mut rules, 3);
    match rules.submit(CombatIntent::Attack {
        attacker: b,
        target: c,
    }) {
        Err(CombatRejection::StateDisallowed { unit, state, op }) => {
            assert_eq!(unit, b);
            assert_eq!(state, LifecycleState::Dead);
            assert_eq!(op, "Attack");
        }
        other => panic!("expected StateDisallowed, got {other:?}"),
    }
    match rules.submit(CombatIntent::Attack {
        attacker: c,
        target: b,
    }) {
        Err(CombatRejection::StateDisallowed { unit, state, op }) => {
            assert_eq!(unit, b);
            assert_eq!(state, LifecycleState::Dead);
            assert_eq!(op, "Attack");
        }
        other => panic!("expected StateDisallowed, got {other:?}"),
    }

    // 非法时长：NaN/∞ 拒（结构化承载原值）。
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        match rules.submit(CombatIntent::ArmTimedLife {
            unit: c,
            buff_id: 1,
            duration: bad,
        }) {
            Err(CombatRejection::InvalidDuration { value }) => {
                assert!(value.is_nan() || value.is_infinite());
            }
            other => panic!("expected InvalidDuration, got {other:?}"),
        }
    }
    assert!(rules.timed_life(c).is_none(), "no order stored");

    // 拒绝稳定名（journal/报告面）。
    assert_eq!(
        CombatRejection::TargetMissing { unit: ghost }.name(),
        "TargetMissing"
    );
    assert_eq!(
        CombatRejection::InvalidObject {
            unit: ghost,
            state: LifecycleState::Removed
        }
        .name(),
        "InvalidObject"
    );
    assert_eq!(
        CombatRejection::StateDisallowed {
            unit: ghost,
            state: LifecycleState::Dead,
            op: "Kill"
        }
        .name(),
        "StateDisallowed"
    );
    assert_eq!(
        CombatRejection::AlreadyPresent { unit: ghost }.name(),
        "AlreadyPresent"
    );
    assert_eq!(
        CombatRejection::TimedLifeNotArmed { unit: ghost }.name(),
        "TimedLifeNotArmed"
    );
    assert_eq!(
        CombatRejection::InvalidDuration { value: 0.0 }.name(),
        "InvalidDuration"
    );
}
