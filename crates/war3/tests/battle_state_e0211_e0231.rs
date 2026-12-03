//! P2 战斗基础刀面测试（2026-11-16 写码窗；纯消费零新 REA job）。
//!
//! 查库定谳（docs/evidence/ 全文 grep）：攻击/伤害/生命/死亡/移除的引擎
//! 机械本体**零取证**（`world_events::combat-damage`=Unsupported 在册，
//! E-0231 未决①）——按任务令「证据不足只实现状态模型与 Pending 事件」：
//! 模型层战斗状态机（`entity_store` 战斗子层）+ GameTick 驱动面
//! （`tick_consumers::BattleTickDomain`）+ 触发器 Pending 通知
//! （`trigger_host`）+ HUD 快照面（`world_state::BattleSummary`）。
//!
//! 接口面证据（在库引用）：
//! - E-0211 刀6/14：native 注册面名/签名/VA（KillUnit/RemoveUnit/
//!   SetUnitState/GetUnitState/SetWidgetLife/GetWidgetLife/UnitDamageTarget/
//!   UnitDamagePoint/GetEventDamage/GetEventDamageSource/GetDyingUnit/
//!   GetKillingUnit）；
//! - E-0211 增补T：Convert 恒等族块 0x6f1db6d0..0x6f1db9f0（44 体全域
//!   `return param_1`）——ConvertUnitState/ConvertDamageType ∈ 块 ⇒
//!   unitstate/damagetype 枚举句柄=整值恒等；
//! - E-0211 增补P M①②：触发器注册族 21 表（键算术 0x80200+枚举/值域门）+
//!   分发站 FUN_6f27b0b0+点火体 FUN_6f27c020 可执行模型（trigger_events）；
//! - E-0231 事实G：GameTick 下游消费者域（TickConsumers 聚合）。
//!
//! 确定性口径：每条战斗状态变化必有 journal 行（seq 单调全序）；同输入序列
//! 重放 ⇒ journal 与报告逐字节相等（determinism 断言）。
//!
//! 语料：testdata 安装根（DooFamilyBands 两族带——实体物化构造面；
//! 模型行为断言零语料依赖，仅实体创建需标准带在档）。

use std::path::Path;

use war3::entity_store::{
    battle_va, BattleOp, BattleReject, CombatLifecycle, DooFamilyBands, EntityStore,
    PlacementDomains,
};
use war3::mapload::{DooFile, DooHeader, DooPlacement, DooRecord, DooRowArea};
use war3::tick_consumers::{BattleEventKind, BattleIntent, TickConsumers};
use war3::world_entities::EntityId;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

// ===== 实体层构造（语料族带+合成 doo——world_entity_state 套件同配方） =====

fn open_families() -> DooFamilyBands {
    let mut chain = war3::objdb::EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    DooFamilyBands::load(&mut chain).expect("族带装载")
}

/// 合成 doo（N 条 LTlt 记录；v7 42B 面）。
fn synth_doo(n: usize) -> DooFile {
    DooFile {
        header: DooHeader {
            version: 7,
            sub_format: 9,
            count: n as u32,
        },
        records: (0..n)
            .map(|_| DooRecord {
                type_id: *b"LTlt",
                variant: 0,
                placement: DooPlacement {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                    rotation: 0.0,
                    scale_x: 0.0,
                    scale_y: 0.0,
                    scale_z: 0.0,
                },
                flags: 0,
                row: DooRowArea {
                    life_percent: 0x64,
                    entry_table: None,
                },
                tail_word: 0,
            })
            .collect(),
        tail_region: war3::mapload::DooTailRegion {
            version_slot: 0,
            entry_count: 0,
            entries: Box::from([]),
        },
    }
}

/// N 实体状态层（物化后无异常台账）。
fn layer_with(n: usize) -> war3::entity_store::EntityStateLayer {
    assert!(
        Path::new(CORPUS).join("war3.mpq").exists(),
        "缺基准语料 war3.mpq"
    );
    let db = war3::objdb::UnitObjDb::load(
        &mut war3::objdb::EffectChain::open(Path::new(CORPUS)).expect("生效链打开"),
    )
    .expect("单位/物品族装载");
    let families = open_families();
    let domains = PlacementDomains {
        db: &db,
        families: &families,
        w3b: None,
        w3d: None,
    };
    let doo = synth_doo(n);
    let mut store = EntityStore::new();
    for i in 0..n {
        store
            .instantiate_placement(&domains, &doo, i)
            .unwrap_or_else(|e| panic!("实体 {i} 物化失败：{e:?}"));
    }
    war3::entity_store::EntityStateLayer::from_parts(store, Vec::new())
}

/// 标准战斗脚本（多测试复用；确定性序列）。
fn run_standard_script(layer: &mut war3::entity_store::EntityStateLayer) {
    let (e0, e1, e2) = (EntityId::new(0), EntityId::new(1), EntityId::new(2));
    layer.battle_init_life(e0, 100.0, Some(100.0)).unwrap();
    layer.battle_init_life(e1, 60.0, Some(60.0)).unwrap();
    layer.battle_init_life(e2, 80.0, Some(80.0)).unwrap();
    layer.battle_bind_target(e2, e1).unwrap();
    layer.battle_apply_damage(Some(e2), e1, 30.0).unwrap();
    layer.battle_apply_damage(Some(e2), e1, 30.0).unwrap();
    layer.battle_remove(e1).unwrap();
    layer.battle_kill(e0, None).unwrap();
}

// ===== ① 接口面锚（native 注册面+恒等族） =====

#[test]
fn native_registration_faces_are_pinned() {
    // E-0211 刀6/14 NATIVE_TABLE 单一源：名→VA/签名逐行对合。
    let faces: &[(&str, u32)] = &[
        ("KillUnit", battle_va::KILL_UNIT),
        ("RemoveUnit", battle_va::REMOVE_UNIT),
        ("SetUnitState", battle_va::SET_UNIT_STATE),
        ("GetUnitState", battle_va::GET_UNIT_STATE),
        ("SetWidgetLife", battle_va::SET_WIDGET_LIFE),
        ("GetWidgetLife", battle_va::GET_WIDGET_LIFE),
        ("UnitDamageTarget", battle_va::UNIT_DAMAGE_TARGET),
        ("UnitDamagePoint", battle_va::UNIT_DAMAGE_POINT),
        ("GetEventDamage", battle_va::GET_EVENT_DAMAGE),
        ("GetEventDamageSource", battle_va::GET_EVENT_DAMAGE_SOURCE),
        ("GetDyingUnit", battle_va::GET_DYING_UNIT),
        ("GetKillingUnit", battle_va::GET_KILLING_UNIT),
    ];
    for (name, va) in faces {
        let e = war3::jass::native(name).unwrap_or_else(|| panic!("{name} 不在 NATIVE_TABLE"));
        assert_eq!(e.fn_va, *va, "{name} VA 错位");
        assert!(!e.ai_only, "{name} 非空桩（主带）");
    }
    // 签名抽查（伤害面参数序=数据面承载边界）。
    assert_eq!(
        war3::jass::native("UnitDamageTarget").unwrap().sig,
        "(Hunit;Hwidget;RBBHattacktype;Hdamagetype;Hweapontype;)B"
    );
    assert_eq!(war3::jass::native("KillUnit").unwrap().sig, "(Hunit;)V");
}

#[test]
fn unitstate_and_damagetype_handles_are_identity_converts() {
    // E-0211 增补T：块界机械判定（块 0x6f1db6d0..0x6f1db9f0 全域恒等）。
    assert!(war3::script_runtime::tick_exec::is_convert_identity(
        "ConvertUnitState"
    ));
    assert!(war3::script_runtime::tick_exec::is_convert_identity(
        "ConvertDamageType"
    ));
    // KillUnit/UnitDamageTarget 不在恒等块——函数体未取证，不得借恒等承载。
    assert!(!war3::script_runtime::tick_exec::is_convert_identity(
        "KillUnit"
    ));
    assert!(!war3::script_runtime::tick_exec::is_convert_identity(
        "UnitDamageTarget"
    ));
    assert_eq!(
        war3::jass::native("ConvertUnitState").unwrap().fn_va,
        battle_va::CONVERT_UNIT_STATE
    );
    assert_eq!(
        war3::jass::native("ConvertDamageType").unwrap().fn_va,
        battle_va::CONVERT_DAMAGE_TYPE
    );
}

// ===== ② 生命周期状态机+journal =====

#[test]
fn lifecycle_full_chain_is_journaled() {
    let mut layer = layer_with(3);
    let (e0, e1, e2) = (EntityId::new(0), EntityId::new(1), EntityId::new(2));
    run_standard_script(&mut layer);

    // 终态断言。
    assert_eq!(
        layer.battle_state(e0).unwrap().lifecycle,
        CombatLifecycle::Dead
    );
    assert_eq!(
        layer.battle_state(e1).unwrap().lifecycle,
        CombatLifecycle::Removed
    );
    assert_eq!(
        layer.battle_state(e2).unwrap().lifecycle,
        CombatLifecycle::Alive
    );
    assert_eq!(layer.battle_state(e2).unwrap().attack_target, Some(e1));
    let counts = layer.battle_counts();
    assert_eq!(
        (
            counts.alive,
            counts.dead,
            counts.removed,
            counts.life_tracked
        ),
        (1, 1, 1, 1)
    );

    // journal：每条状态变化一行、op 序列精确、seq 单调。
    let journal = layer.battle_journal();
    let ops: Vec<&BattleOp> = journal.iter().map(|e| &e.op).collect();
    assert_eq!(
        ops,
        vec![
            &BattleOp::LifeInitialized {
                entity: e0,
                life: 100.0,
                life_max: Some(100.0)
            },
            &BattleOp::LifeInitialized {
                entity: e1,
                life: 60.0,
                life_max: Some(60.0)
            },
            &BattleOp::LifeInitialized {
                entity: e2,
                life: 80.0,
                life_max: Some(80.0)
            },
            &BattleOp::TargetBound {
                attacker: e2,
                target: e1
            },
            &BattleOp::Damaged {
                entity: e1,
                source: Some(e2),
                amount: 30.0,
                life_before: 60.0,
                life_after: 30.0,
                killed: false,
            },
            &BattleOp::Damaged {
                entity: e1,
                source: Some(e2),
                amount: 30.0,
                life_before: 30.0,
                life_after: 0.0,
                killed: true,
            },
            &BattleOp::Killed {
                entity: e1,
                source: Some(e2)
            },
            &BattleOp::Removed { entity: e1 },
            &BattleOp::Killed {
                entity: e0,
                source: None
            },
        ]
    );
    let seqs: Vec<u32> = journal.iter().map(|e| e.seq).collect();
    let mut sorted = seqs.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(seqs, sorted, "seq 严格单调无重复");
    // 逐实体末次 seq ≤ 全局最大 seq（全序一致）。
    let max_seq = *seqs.last().unwrap();
    for st in layer.battle_states() {
        assert!(st.last_battle_seq <= max_seq);
    }
    // 渲染消费面：Removed 不呈现，Dead 仍在世。
    assert_eq!(layer.battle_present_in_world(e1), Some(false));
    assert_eq!(layer.battle_present_in_world(e0), Some(true));
    assert_eq!(layer.battle_present_in_world(EntityId::new(99)), None);
    // 移除清攻击目标面（本脚本 e1 无绑定；防御断言 Removed 态 attack_target 空）。
    assert_eq!(layer.battle_state(e1).unwrap().attack_target, None);
}

#[test]
fn rejects_are_structured_and_state_frozen() {
    let mut layer = layer_with(3);
    let (e0, e1, _e2) = (EntityId::new(0), EntityId::new(1), EntityId::new(2));
    layer.battle_init_life(e0, 100.0, Some(100.0)).unwrap();
    layer.battle_kill(e0, None).unwrap(); // e0 → Dead

    // 未知实体。
    let unknown = EntityId::new(99);
    assert_eq!(
        layer.battle_apply_damage(None, unknown, 1.0).unwrap_err(),
        BattleReject::UnknownEntity { id: unknown }
    );
    // 生命未初始化即伤害。
    assert_eq!(
        layer.battle_apply_damage(None, e1, 1.0).unwrap_err(),
        BattleReject::LifeNotInitialized { id: e1 }
    );
    // 负伤害量（模型门）。
    assert_eq!(
        layer.battle_apply_damage(None, e1, -5.0).unwrap_err(),
        BattleReject::InvalidAmount { amount: -5.0 }
    );
    // 非有限值。
    assert!(matches!(
        layer.battle_apply_damage(None, e1, f32::NAN).unwrap_err(),
        BattleReject::InvalidAmount { .. }
    ));
    // 重复初始化。
    assert_eq!(
        layer.battle_init_life(e0, 1.0, None).unwrap_err(),
        BattleReject::NotAlive {
            id: e0,
            lifecycle: CombatLifecycle::Dead
        }
    );
    layer.battle_init_life(e1, 10.0, None).unwrap();
    assert_eq!(
        layer.battle_init_life(e1, 20.0, None).unwrap_err(),
        BattleReject::LifeAlreadyInitialized { id: e1 }
    );
    // 死亡态伤害/设值/致死。
    assert_eq!(
        layer.battle_apply_damage(None, e0, 1.0).unwrap_err(),
        BattleReject::NotAlive {
            id: e0,
            lifecycle: CombatLifecycle::Dead
        }
    );
    assert_eq!(
        layer.battle_set_life(e0, 50.0).unwrap_err(),
        BattleReject::NotAlive {
            id: e0,
            lifecycle: CombatLifecycle::Dead
        }
    );
    assert_eq!(
        layer.battle_kill(e0, None).unwrap_err(),
        BattleReject::NotAlive {
            id: e0,
            lifecycle: CombatLifecycle::Dead
        }
    );
    // 移除态再移除+绑定面。
    layer.battle_remove(e0).unwrap();
    assert_eq!(
        layer.battle_remove(e0).unwrap_err(),
        BattleReject::AlreadyRemoved { id: e0 }
    );
    assert_eq!(
        layer.battle_bind_target(e1, e0).unwrap_err(),
        BattleReject::TargetNotAlive {
            target: e0,
            lifecycle: CombatLifecycle::Removed
        }
    );
    assert_eq!(
        layer.battle_bind_target(e0, e1).unwrap_err(),
        BattleReject::NotAlive {
            id: e0,
            lifecycle: CombatLifecycle::Removed
        }
    );

    // 状态冻结：e1 生命未变、绑定未变。
    assert_eq!(layer.battle_state(e1).unwrap().life, Some(10.0));
    assert_eq!(layer.battle_state(e1).unwrap().attack_target, None);
    // 每次拒绝一行 Rejected（journal 尾段计数断言）。
    let rejected_rows = layer
        .battle_journal()
        .iter()
        .filter(|e| matches!(e.op, BattleOp::Rejected { .. }))
        .count();
    assert_eq!(rejected_rows, 12, "拒绝全数落账");
    // 拒绝原因稳定名抽查。
    let last_reason = layer
        .battle_journal()
        .iter()
        .filter_map(|e| match &e.op {
            BattleOp::Rejected { reason, .. } => Some(reason.name()),
            _ => None,
        })
        .last()
        .unwrap();
    assert_eq!(last_reason, "NotAlive");
}

#[test]
fn set_life_carries_raw_value_without_clamp() {
    let mut layer = layer_with(1);
    let e0 = EntityId::new(0);
    layer.battle_init_life(e0, 100.0, Some(100.0)).unwrap();
    // 超上限/负值原值承载（SetWidgetLife 体未取证——不钳制，声明在册）。
    let face = layer.battle_set_life(e0, 999.0).unwrap();
    assert_eq!((face.old, face.new), (Some(100.0), 999.0));
    let face = layer.battle_set_life(e0, -5.0).unwrap();
    assert_eq!((face.old, face.new), (Some(999.0), -5.0));
    // set 不触发死亡规则（模型死亡规则只作用于伤害面）。
    assert_eq!(
        layer.battle_state(e0).unwrap().lifecycle,
        CombatLifecycle::Alive
    );
    // journal 原值对。
    let sets: Vec<&BattleOp> = layer
        .battle_journal()
        .iter()
        .map(|e| &e.op)
        .filter(|op| matches!(op, BattleOp::LifeSet { .. }))
        .collect();
    assert_eq!(
        sets,
        vec![
            &BattleOp::LifeSet {
                entity: e0,
                old: Some(100.0),
                new: 999.0
            },
            &BattleOp::LifeSet {
                entity: e0,
                old: Some(999.0),
                new: -5.0
            },
        ]
    );
}

#[test]
fn attack_target_binding_is_explicit_input() {
    let mut layer = layer_with(3);
    let (e0, e1, e2) = (EntityId::new(0), EntityId::new(1), EntityId::new(2));
    layer.battle_bind_target(e0, e1).unwrap();
    // 覆盖旧绑定（显式输入，无获取规则）。
    layer.battle_bind_target(e0, e2).unwrap();
    assert_eq!(layer.battle_state(e0).unwrap().attack_target, Some(e2));
    layer.battle_clear_target(e0);
    assert_eq!(layer.battle_state(e0).unwrap().attack_target, None);
    // 幂等清面：无绑定不落 journal。
    let len_after_clear = layer.battle_journal().len();
    layer.battle_clear_target(e0);
    assert_eq!(layer.battle_journal().len(), len_after_clear);
    // 绑定 journal 序。
    let binds: Vec<&BattleOp> = layer
        .battle_journal()
        .iter()
        .map(|e| &e.op)
        .filter(|op| {
            matches!(
                op,
                BattleOp::TargetBound { .. } | BattleOp::TargetCleared { .. }
            )
        })
        .collect();
    assert_eq!(
        binds,
        vec![
            &BattleOp::TargetBound {
                attacker: e0,
                target: e1
            },
            &BattleOp::TargetBound {
                attacker: e0,
                target: e2
            },
            &BattleOp::TargetCleared { attacker: e0 },
        ]
    );
}

// ===== ③ GameTick 驱动域（FIFO+Pending 事件+确定性） =====

#[test]
fn tick_domain_fifo_report_and_determinism() {
    // 第一遍。
    let mut layer_a = layer_with(3);
    let mut consumers_a = TickConsumers::default();
    for intent in standard_intents() {
        consumers_a.battle.submit(intent);
    }
    assert_eq!(consumers_a.battle.queued(), 8);
    let report_a = consumers_a.battle.on_game_tick(&mut layer_a, 1000);

    // 第二遍（全新层+全新域，同输入序列）。
    let mut layer_b = layer_with(3);
    let mut consumers_b = TickConsumers::default();
    for intent in standard_intents() {
        consumers_b.battle.submit(intent);
    }
    let report_b = consumers_b.battle.on_game_tick(&mut layer_b, 1000);

    // 确定性：报告与 journal 逐字节相等。
    assert_eq!(report_a, report_b);
    assert_eq!(layer_a.battle_journal(), layer_b.battle_journal());
    assert_eq!(layer_a.battle_counts(), layer_b.battle_counts());

    // 报告钉值（标准脚本 8 意图全应用；计数读层=单一源）。
    assert_eq!(
        (report_a.tick, report_a.applied, report_a.rejected),
        (1, 8, 0)
    );
    let counts_a = layer_a.battle_counts();
    assert_eq!((counts_a.alive, counts_a.dead, counts_a.removed), (1, 1, 1));
    // 队列排空。
    assert_eq!(consumers_a.battle.queued(), 0);
    // 空队列第二 tick：零应用零事件。
    let report_idle = consumers_a.battle.on_game_tick(&mut layer_a, 1500);
    assert_eq!(
        (report_idle.tick, report_idle.applied, report_idle.rejected),
        (2, 0, 0)
    );
    assert!(report_idle.events.is_empty());
}

#[test]
fn pending_events_carry_reason_and_rejects_counted() {
    let mut layer = layer_with(3);
    let mut consumers = TickConsumers::default();
    let (e0, e1) = (EntityId::new(0), EntityId::new(1));
    // 混合有效/无效意图：拒绝不中断队列。
    consumers.battle.submit(BattleIntent::Damage {
        attacker: Some(0),
        target: 1,
        amount: 5.0,
    }); // 生命未初始化 → 拒
    consumers.battle.submit(BattleIntent::InitLife {
        entity: 1,
        life: 10.0,
        life_max: Some(10.0),
    });
    consumers.battle.submit(BattleIntent::Damage {
        attacker: Some(0),
        target: 1,
        amount: 4.0,
    });
    consumers.battle.submit(BattleIntent::Damage {
        attacker: Some(0),
        target: 99,
        amount: 1.0,
    }); // 未知 → 拒
    consumers.battle.submit(BattleIntent::Damage {
        attacker: Some(0),
        target: 1,
        amount: 6.0,
    }); // 致死
    consumers.battle.submit(BattleIntent::Kill {
        unit: 2,
        source: None,
    });
    let report = consumers.battle.on_game_tick(&mut layer, 2000);
    assert_eq!((report.applied, report.rejected), (4, 2));
    // 事件序=应用序：Damaged(e1,4) → Damaged(e1,6)+Death(e1) → Death(e2)。
    let kinds: Vec<(BattleEventKind, u32, Option<f32>)> = report
        .events
        .iter()
        .map(|e| (e.kind, e.entity, e.amount))
        .collect();
    assert_eq!(
        kinds,
        vec![
            (BattleEventKind::Damaged, 1, Some(4.0)),
            (BattleEventKind::Damaged, 1, Some(6.0)),
            (BattleEventKind::Death, 1, None),
            (BattleEventKind::Death, 2, None),
        ]
    );
    // Pending 原因单一文案（源侧 walker 未证）。
    for e in &report.events {
        assert!(e.reason.contains("unproven"), "reason={}", e.reason);
        assert!(e.journal_seq > 0);
    }
    // 事件池累计+取走排空。
    assert_eq!(consumers.battle.pending_events().len(), 4);
    let taken = consumers.battle.take_pending_events();
    assert_eq!(taken.len(), 4);
    assert!(consumers.battle.take_pending_events().is_empty());
    // 死亡事件源=攻击者（GetKillingUnit 数据面承载）。
    let death = taken
        .iter()
        .find(|e| e.kind == BattleEventKind::Death && e.entity == e1.get())
        .unwrap();
    assert_eq!(death.source, Some(e0.get()));
}

// ===== ④ 触发器接线（Pending 通知+已证分发机制） =====

#[test]
fn trigger_notice_tap_and_dispatch_via_evidenced_key() {
    use war3::script_runtime::trigger_events::{
        dispatch, DispatchOutcome, EvalInput, TriggerEventRegistry,
    };
    use war3::script_runtime::trigger_host::{BattleEventNotice, TrigObj, TriggerHost};

    // 战斗域产 Death Pending 事件（e1 被 e2 攻击致死）。
    let mut layer = layer_with(3);
    let mut consumers = TickConsumers::default();
    let (e1, e2) = (EntityId::new(1), EntityId::new(2));
    consumers.battle.submit(BattleIntent::InitLife {
        entity: 1,
        life: 5.0,
        life_max: Some(5.0),
    });
    consumers.battle.submit(BattleIntent::Damage {
        attacker: Some(2),
        target: 1,
        amount: 5.0,
    });
    consumers.battle.on_game_tick(&mut layer, 0);

    // 触发器域：注册 UnitEvent（已证键算术）与 DeathEvent（源侧键=None）。
    let mut host = TriggerHost::new();
    let t1 = host.call("CreateTrigger", &[]).unwrap().unwrap().value;
    let entry = 0x2000u32;
    host.call("TriggerAddAction", &[slot(t1), slot(entry as i32)])
        .unwrap();
    let mut registry = TriggerEventRegistry::new();
    let unit_event = registry
        .register(
            &host,
            "TriggerRegisterUnitEvent",
            t1,
            Some(0x3c),
            None,
            None,
        )
        .expect("UnitEvent 值域内注册");
    assert_eq!(
        unit_event.key,
        Some(0x80200 + 0x3c),
        "键算术=0x80200+枚举（E-0211 增补P）"
    );
    let t2 = host.call("CreateTrigger", &[]).unwrap().unwrap().value;
    let death_event = registry
        .register(&host, "TriggerRegisterDeathEvent", t2, None, None, None)
        .expect("DeathEvent 对象参数族注册");
    assert_eq!(
        death_event.key,
        Some(war3::script_runtime::trigger_events::KEY_WIDGET_DEATH),
        "E-0247 消费后=对象参数族第三枚固定键 0x80259（发射=显式键 dispatch 沿守）"
    );

    // 战斗 Pending → 触发器通知池（Pending 承载，不 dispatch；通知=lib 域
    // pub 字段直构——tick 侧零依赖桥）。
    for ev in consumers.battle.take_pending_events() {
        if ev.kind == BattleEventKind::Death {
            host.push_battle_notice(BattleEventNotice {
                journal_seq: ev.journal_seq,
                kind: "Death",
                entity: ev.entity,
                source: ev.source,
                amount: ev.amount,
            });
        }
    }
    assert_eq!(host.battle_notice_count(), 1);
    let notices = host.take_battle_notices();
    assert_eq!(
        notices[0],
        BattleEventNotice {
            journal_seq: notices[0].journal_seq,
            kind: "Death",
            entity: e1.get(),
            source: Some(e2.get()),
            amount: None,
        }
    );
    assert!(host.take_battle_notices().is_empty());

    // 消费方以显式键驱动已证分发站：Reading 评估 → Fired+动作入队。
    let outcome = dispatch(
        &mut host,
        t1,
        0x80200 + 0x3c,
        true,
        EvalInput::Reading {
            gate_kind: 1,
            result: true,
        },
    );
    match outcome {
        DispatchOutcome::Fired(f) => {
            assert!(f.evaluated && f.eval_passed);
            assert_eq!(f.actions_queued, 1);
        }
        other => panic!("期望 Fired，实得 {other:?}"),
    }
    assert_eq!(host.pop_pending_action_entry(), Some(entry));
    // 使能门（[trig+0x20]!=0 → Disabled——E-0211 增补P M⑤）。
    if let Some(TrigObj::Trigger { flag_020, .. }) = host.trigger_mut(t1) {
        *flag_020 = 1;
    }
    assert_eq!(
        dispatch(
            &mut host,
            t1,
            0x80200 + 0x3c,
            true,
            EvalInput::Reading {
                gate_kind: 1,
                result: true
            }
        ),
        DispatchOutcome::Disabled
    );
}

fn slot(v: i32) -> war3::script_runtime::stream_vm::Slot {
    war3::script_runtime::stream_vm::Slot { kind: 0, value: v }
}

/// 标准脚本意图化（与 [`run_standard_script`] 同序列；实体=u32=EntityId 整值）。
fn standard_intents() -> Vec<BattleIntent> {
    vec![
        BattleIntent::InitLife {
            entity: 0,
            life: 100.0,
            life_max: Some(100.0),
        },
        BattleIntent::InitLife {
            entity: 1,
            life: 60.0,
            life_max: Some(60.0),
        },
        BattleIntent::InitLife {
            entity: 2,
            life: 80.0,
            life_max: Some(80.0),
        },
        BattleIntent::BindTarget {
            attacker: 2,
            target: 1,
        },
        BattleIntent::Damage {
            attacker: Some(2),
            target: 1,
            amount: 30.0,
        },
        BattleIntent::Damage {
            attacker: Some(2),
            target: 1,
            amount: 30.0,
        },
        BattleIntent::Remove { unit: 1 },
        BattleIntent::Kill {
            unit: 0,
            source: None,
        },
    ]
}

// ===== ⑤ HUD 快照面 =====

#[test]
fn world_state_battle_summary_face() {
    use war3::world_state::BattleSummary;

    // 空面。
    let empty = BattleSummary::empty();
    assert_eq!(
        (
            empty.alive,
            empty.dead,
            empty.removed,
            empty.journal_entries,
            empty.pending_events
        ),
        (0, 0, 0, 0, 0)
    );
    // 被驱动层装配+builder 补投 Pending 计数。
    let mut layer = layer_with(3);
    run_standard_script(&mut layer);
    let mut consumers = TickConsumers::default();
    consumers.battle.submit(BattleIntent::Damage {
        attacker: None,
        target: 2,
        amount: 1.0,
    });
    consumers.battle.on_game_tick(&mut layer, 3000);
    let summary = BattleSummary::from_layer(&layer)
        .with_battle_pending(consumers.battle.pending_events().len());
    assert_eq!(
        (
            summary.alive,
            summary.dead,
            summary.removed,
            summary.life_tracked
        ),
        (1, 1, 1, 1)
    );
    // 标准脚本 9 行 + 追加伤害 1 行（e2 生命在档 → Damaged）。
    assert_eq!(summary.journal_entries, 10);
    assert_eq!(summary.pending_events, 1);
    // 声明清单承载红线（无公式/Pending/恒等）。
    let joined = summary.declarations.join("\n");
    for k in [
        "攻击间隔",
        "死亡判定=E-0247 证据驱动",
        "不钳制",
        "恒等",
        "Pending",
    ] {
        assert!(joined.contains(k), "缺声明：{k}");
    }
}

// ===== E-0247 死亡判定门（K-1：0.4f+0.005f 容差带+阻死观察者） =====

/// 三态（E-0247 增补三 K-1 带下沿 0.4f、半宽 0.005f）：旧值带外 >0.405→
/// new 未入带不触发（0.5）；new 入带/跌破→Dead+Killed 行；有阻→阻断生命保持
/// Alive；带内未 armed 滞回不重触发（0.05 再伤 0——armed 写方未证）。与
/// trigger_events::death_gate 同证据互证+声明面升级口径在档。
#[test]
fn death_gate_e0247_three_states() {
    use war3::entity_store::{death_gate_e0247, DeathGateOutcome};
    use war3::script_runtime::trigger_events::death_gate;

    let mut layer = layer_with(2);
    let (a, b) = (EntityId::new(0), EntityId::new(1));
    layer.battle_init_life(a, 100.0, Some(100.0)).unwrap();

    // new=0.5（带外 >L）：不触发（armed=旧值 100>0.405）。
    let f = layer.battle_apply_damage(Some(b), a, 99.5).unwrap();
    assert!(!f.killed, "life_after=0.5>0.4 未入带");
    assert_eq!(
        death_gate_e0247(10.0, 0.5, false, false),
        DeathGateOutcome::AboveEarlyWarn
    );

    // new=0.0 入带下：Dead+Killed 行。
    let f = layer.battle_apply_damage(Some(b), a, 99.45).unwrap();
    assert!(f.killed, "life_after=0 跌破带下沿");
    let killed_rows: Vec<_> = layer
        .battle_journal()
        .iter()
        .filter(|e| matches!(&e.op, BattleOp::Killed { entity, .. } if *entity == a))
        .collect();
    assert_eq!(killed_rows.len(), 1, "Killed 行恰一条");

    // 有阻：阻断——生命保持 0.05、Alive。
    let mut layer2 = layer_with(2);
    layer2.battle_init_life(a, 100.0, Some(100.0)).unwrap();
    let f = layer2
        .battle_apply_damage_with_resist(Some(b), a, 99.95, true)
        .unwrap();
    assert!(!f.killed, "阻死观察者命中阻断");
    assert!((f.life_after - 0.05).abs() < 1e-4, "生命保持（已写格）");
    // 阻断后生命已在带内（0.05<L）且 armed 前提（旧值>0.405）不成立：
    // 零阻再伤**不重触发**（K-1 带内未 armed 滞回；armed 写方未证）。
    let f = layer2.battle_apply_damage(Some(b), a, 0.0).unwrap();
    assert!(!f.killed, "带内未 armed 滞回不重触发");

    // 跨模块同证据互证（旧值取带外 10.0）。
    for (after, resist) in [
        (0.5f32, false),
        (0.05f32, true),
        (0.05f32, false),
        (0.1f32, false),
    ] {
        assert_eq!(
            format!("{:?}", death_gate(10.0, after, false, resist)),
            format!("{:?}", death_gate_e0247(10.0, after, false, resist)),
            "E-0247 crossnotify 同证据：after={after} resist={resist}"
        );
    }
}
