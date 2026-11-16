//! 实体状态层第一轮消费测试（2026-11-16：EntityStateSnapshot+TickObserved
//! 审计转移+异常台账四类；GameTick 可消费桥）。
//!
//! 预期权威（全部在库，零新取证）：
//! - `docs/evidence/e0229.md` 增补十二（模板有效定义/Unresolved 保持）+
//!   勘误三/消费注记五·六（doo 放置面 raw 承载——静态投影零语义升级）；
//! - `docs/evidence/e0231.md` 事实G（GAME_TICK 下游链止于定时器管理器域四步，
//!   **实体不在该链上**——状态层=我方审计承载，TickObserved 是审计戳非引擎
//!   逐实体推进的复刻）；
//! - 行为红线：movement/pathing/combat-damage/ai=world_events Unsupported
//!   在册——状态层零行为面（不设位置/生命/朝向字段，不设行为方法）。
//!
//! 语料：testdata 安装根（生效链四档+Booty Bay 容器）；合成 doo/合成 w3u 档
//! 构造非法/重复/未决面（语料六图良构不产异常——异常面=结构化构造验证）。

use std::path::Path;

use war3::entity_store::{DooFamilyBands, EntityAnomaly, EntityStore, PlacementDomains};
use war3::mapload::{parse_doo_file, DooFile, DooHeader, DooRecord, MapArchive};
use war3::mpq::{Archive, CryptTable};
use war3::objdata::{W3uFile, W3uRecord};
use war3::objdb::{EffectChain, UnitObjDb};
use war3::world_entities::{
    EntityJournalOp, EntitySource, StateOrigin, TemplateField, PLACEMENT_PENDING_FIELDS,
};
use war3::world_prelude::{behavior_audit, DooOutcomeKind, EntitySnapshot, PlacementReject};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn cc(s: &str) -> u32 {
    let b = s.as_bytes();
    assert_eq!(b.len(), 4);
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn open_db() -> UnitObjDb {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    UnitObjDb::load(&mut chain).expect("单位/物品族装载")
}

fn open_families() -> DooFamilyBands {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    DooFamilyBands::load(&mut chain).expect("族带装载")
}

/// 合成 doo 档（单记录 LTlt 族带行；v7 42B 面——doo 套件同形）。
fn synth_doo() -> DooFile {
    DooFile {
        header: DooHeader {
            version: 7,
            sub_format: 9,
            count: 1,
        },
        records: vec![DooRecord {
            type_id: *b"LTlt",
            variant: 0,
            floats: [0.0; 7],
            flags: 0,
            row_area: Box::from(&[0x64][..]),
            tail_word: 0,
        }],
        tail: Box::from(&[0u8; 8][..]),
    }
}

/// Booty Bay war3map.doo（容器字节→MapArchive→按名读取→parse_doo_file；
/// 唯一容器路径=套件内串行使用，无并发互踩面）。
fn booty_bay_doo() -> DooFile {
    let p = Path::new(CORPUS).join("war3.mpq");
    assert!(p.exists(), "缺基准语料 war3.mpq");
    let mut archive = Archive::open(&p).expect("war3.mpq 打开");
    let crypt = CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取");
    let tmp = std::env::temp_dir().join("world_entity_state_e0229_bb.tmp");
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = MapArchive::open(&tmp).expect("打开 BootyBay");
    let _ = std::fs::remove_file(&tmp);
    let bytes = map.read(b"war3map.doo").expect("doo 在档");
    parse_doo_file(&bytes).expect("doo 解析")
}

/// 直造实体快照（字段全 pub；测试构造面——异常台账/桥接逻辑零语料依赖）。
fn snapshot_of(
    store: EntityStore,
    kind: DooOutcomeKind,
    rejected: Vec<PlacementReject>,
) -> EntitySnapshot {
    let placed = store.len();
    EntitySnapshot {
        store,
        doo_header: None,
        placed,
        rejected: rejected.into_boxed_slice(),
        placement_pending_fields: &PLACEMENT_PENDING_FIELDS,
        doo_outcome_kind: kind,
    }
}

fn reject_def() -> PlacementReject {
    PlacementReject {
        index: 3,
        type_id: *b"XXXX",
        kind: war3::world_prelude::PlacementRejectKind::MissingDefinition,
        reason: "类型定义域全缺（定义门）",
    }
}

fn reject_place() -> PlacementReject {
    PlacementReject {
        index: 9,
        type_id: *b"LTlt",
        kind: war3::world_prelude::PlacementRejectKind::MissingPlacement { count: 7 },
        reason: "放置记录不存在（来源门）",
    }
}

// ---------------------------------------------------------------------------
// ① 异常台账四类归一（结构化分类；装配面零字符串判类）
// ---------------------------------------------------------------------------

#[test]
fn anomaly_ledger_classifies_three_kinds_from_snapshot() {
    // 空仓+两类拒绝+档级解析失败 → 三类异常（重复 ID 需实例，归②）。
    let snap = snapshot_of(
        EntityStore::new(),
        DooOutcomeKind::ParseFailed,
        vec![reject_def(), reject_place()],
    );
    let layer = snap.state_layer();
    assert_eq!(
        layer.anomalies(),
        &[
            EntityAnomaly::MissingDefinition {
                index: 3,
                id: *b"XXXX",
            },
            EntityAnomaly::MissingPlacement { index: 9, count: 7 },
            EntityAnomaly::IllegalRecord {
                detail: "war3map.doo 解析失败（档级）",
            },
        ],
        "拒绝 kind→异常/解析失败→非法记录，装配序保序"
    );
    // Loaded/Absent 结局不产 IllegalRecord；零拒绝零异常。
    let clean = snapshot_of(EntityStore::new(), DooOutcomeKind::Loaded, vec![]);
    assert!(clean.state_layer().anomalies().is_empty());
}

#[test]
fn duplicate_placement_recorded_not_rejected() {
    // 仓侧同记录多次实例化=既有合法面（模板共享复用；doo 套件⑦ 在档）——
    // 状态层只记 DuplicateId 不拒。
    let db = open_db();
    let families = open_families();
    let doo = synth_doo();
    let domains = PlacementDomains {
        db: &db,
        families: &families,
        w3b: None,
        w3d: None,
    };
    let mut store = EntityStore::new();
    let a = store
        .instantiate_placement(&domains, &doo, 0)
        .expect("首次物化");
    let b = store
        .instantiate_placement(&domains, &doo, 0)
        .expect("同记录二次物化（既有语义不拒）");
    assert_ne!(a, b, "两实例分立 ID");
    assert_eq!(store.len(), 2);

    let layer = snapshot_of(store, DooOutcomeKind::Loaded, vec![]).state_layer();
    assert_eq!(
        layer.anomalies(),
        &[EntityAnomaly::DuplicateId {
            record_index: 0,
            instances: vec![a, b].into_boxed_slice(),
        }],
        "放置身份重复（记录位 0 双实例）只记不拒"
    );
    // w3u 路径无记录位概念——不参与重复扫描（来源分流）。
    match &layer.store().entity(b).unwrap().source {
        EntitySource::Doo { record_index, .. } => assert_eq!(*record_index, 0),
        other => panic!("Doo 来源期望，实得 {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// ② TickObserved 审计转移（第一轮唯一闭合的状态转移）
// ---------------------------------------------------------------------------

#[test]
fn game_tick_updates_audit_timestamp_origin_journal() {
    let db = open_db();
    let families = open_families();
    let doo = synth_doo();
    let domains = PlacementDomains {
        db: &db,
        families: &families,
        w3b: None,
        w3d: None,
    };
    let mut store = EntityStore::new();
    let a = store
        .instantiate_placement(&domains, &doo, 0)
        .expect("物化");
    let mut layer = snapshot_of(store, DooOutcomeKind::Loaded, vec![]).state_layer();

    // 装配期审计：Materialized 戳、来源=Assembly、tick/时戳 None。
    let s0 = layer.state(a).expect("快照在档");
    assert_eq!(s0.audit.origin, StateOrigin::Assembly);
    assert_eq!(s0.audit.last_tick, None);
    assert_eq!(s0.audit.last_ts_ms, None);
    assert_eq!(
        s0.audit.journal,
        vec![war3::world_entities::EntityJournalEntry {
            seq: 1,
            op: EntityJournalOp::Materialized,
        }]
    );

    // 转移①：tick 1 @ ts 30。
    let r1 = layer.on_game_tick(30);
    assert_eq!((r1.tick, r1.ts_ms, r1.stamped), (1, 30, 1));
    let s1 = layer.state(a).unwrap();
    assert_eq!(s1.audit.origin, StateOrigin::GameTick);
    assert_eq!(s1.audit.last_tick, Some(1));
    assert_eq!(s1.audit.last_ts_ms, Some(30));
    assert_eq!(
        s1.audit.journal,
        vec![
            war3::world_entities::EntityJournalEntry {
                seq: 1,
                op: EntityJournalOp::Materialized,
            },
            war3::world_entities::EntityJournalEntry {
                seq: 4,
                op: EntityJournalOp::TickObserved { tick: 1, ts_ms: 30 },
            },
        ],
        "层装配行 seq2、层 tick 行 seq3、实体戳 seq4（层共享 seq 单调）"
    );
    assert_eq!(layer.tick(), 1);
    assert_eq!(layer.last_ts_ms(), Some(30));
    assert_eq!(
        layer.journal(),
        &[
            war3::world_entities::EntityJournalEntry {
                seq: 2,
                op: EntityJournalOp::Materialized,
            },
            war3::world_entities::EntityJournalEntry {
                seq: 3,
                op: EntityJournalOp::TickObserved { tick: 1, ts_ms: 30 },
            },
        ]
    );

    // 转移②：tick 2 @ ts 55（显式时戳供给，非墙钟差）。
    let r2 = layer.on_game_tick(55);
    assert_eq!((r2.tick, r2.ts_ms, r2.stamped), (2, 55, 1));
    let s2 = layer.state(a).unwrap();
    assert_eq!(s2.audit.last_tick, Some(2));
    assert_eq!(s2.audit.last_ts_ms, Some(55));
    assert_eq!(s2.audit.journal.len(), 3, "Materialized+两 tick 戳");
}

#[test]
fn game_tick_static_face_unchanged_zero_behavior() {
    // 零行为红线：tick 戳后静态面（对象/模板/未决/字段绑定/仓）逐项不变。
    let db = open_db();
    let families = open_families();
    let doo = synth_doo();
    let domains = PlacementDomains {
        db: &db,
        families: &families,
        w3b: None,
        w3d: None,
    };
    let mut store = EntityStore::new();
    let a = store
        .instantiate_placement(&domains, &doo, 0)
        .expect("物化");
    let mut layer = snapshot_of(store, DooOutcomeKind::Loaded, vec![]).state_layer();
    let before = layer.state(a).unwrap().clone();
    let template_before = layer
        .store()
        .template(before.template_id)
        .expect("模板在档")
        .clone();
    let len_before = layer.store().len();

    layer.on_game_tick(1000);
    layer.on_game_tick(1025);

    let after = layer.state(a).unwrap();
    assert_eq!(after.entity_id, before.entity_id);
    assert_eq!(after.obj_id, before.obj_id);
    assert_eq!(after.template_id, before.template_id);
    assert_eq!(after.source_file, before.source_file);
    assert_eq!(after.unresolved, before.unresolved, "Unresolved 保持不消解");
    assert_eq!(
        layer.store().template(after.template_id).unwrap(),
        &template_before,
        "模板绑定零改动"
    );
    assert_eq!(layer.store().len(), len_before, "仓只读");
    // 行为四项仍 Unsupported 在册；快照恒非可操作单位（红线回执）。
    assert!(behavior_audit().all_unsupported());
    assert!(
        !snapshot_of(EntityStore::new(), DooOutcomeKind::Loaded, vec![]).is_operational_units()
    );
}

// ---------------------------------------------------------------------------
// ③ 静态投影=仓事实（Booty Bay 全量）+Unresolved 跨 tick 保持（w3u 路径）
// ---------------------------------------------------------------------------

#[test]
fn booty_bay_state_layer_matches_store_projection() {
    let db = open_db();
    let families = open_families();
    let doo = booty_bay_doo();
    let domains = PlacementDomains {
        db: &db,
        families: &families,
        w3b: None,
        w3d: None,
    };
    let mut store = EntityStore::new();
    for index in 0..doo.records.len() {
        store
            .instantiate_placement(&domains, &doo, index)
            .unwrap_or_else(|e| panic!("BootyBay 记录 {index} 两段门：{e:?}"));
    }
    assert_eq!(store.len(), 2011, "Booty Bay 族带普查（e0229 注记六）");

    let mut layer = snapshot_of(store, DooOutcomeKind::Loaded, vec![]).state_layer();
    assert_eq!(layer.states().len(), 2011);
    assert!(layer.anomalies().is_empty(), "良构语料零异常");
    // 同序同锚：states[i].entity_id==i、来源=doo、实例接入面透传一致。
    for (i, st) in layer.states().iter().enumerate() {
        assert_eq!(st.entity_id.get(), i as u32);
        assert_eq!(st.source_file, "war3map.doo");
        assert_eq!(
            st.unresolved.as_ref(),
            layer
                .store()
                .entity(st.entity_id)
                .unwrap()
                .unresolved
                .as_ref(),
            "快照未决清单=实例未决清单"
        );
    }
    // 逐实例接入（EntityInstance 接入 WorldPrelude 面）。
    let snap = snapshot_of(layer.store().clone(), DooOutcomeKind::Loaded, vec![]);
    let inst = snap
        .instance(layer.states()[0].entity_id)
        .expect("实例直查");
    assert_eq!(inst.source_file(), "war3map.doo");
    assert_eq!(snap.instances().count(), 2011);

    // 全量打戳一轮：stamped=2011、audit 全翻 GameTick。
    let r = layer.on_game_tick(0);
    assert_eq!(r.stamped, 2011);
    assert!(
        layer
            .states()
            .iter()
            .all(|st| st.audit.origin == StateOrigin::GameTick),
        "逐实体审计来源全翻 GameTick"
    );
}

#[test]
fn unresolved_fields_preserved_across_ticks_w3u_path() {
    // w3u 路径：unam→Profile 虚带=Unresolved（e0229 增补十二沿留面）——
    // tick 戳不消解不猜测，模板绑定仍 Unresolved。
    let db = open_db();
    let map = W3uFile {
        version: 1,
        original: vec![W3uRecord {
            obj_id: cc("hfoo"),
            level: cc("\0\0\0\0"),
            mods: vec![],
        }],
        custom: vec![],
    };
    let mut store = EntityStore::new();
    let id = store
        .instantiate(&db, &map, b"hfoo", &[cc("uhpm"), cc("unam")])
        .expect("w3u 路径物化");
    let mut layer = snapshot_of(store, DooOutcomeKind::Loaded, vec![]).state_layer();

    let unam = cc("unam");
    assert_eq!(layer.state(id).unwrap().unresolved.as_ref(), &[unam]);
    assert!(matches!(
        layer.store().field(id, unam),
        Some(TemplateField::Unresolved(_))
    ));

    layer.on_game_tick(0);
    layer.on_game_tick(25);
    assert_eq!(
        layer.state(id).unwrap().unresolved.as_ref(),
        &[unam],
        "Unresolved 保持（tick 侧不消解）"
    );
    assert!(matches!(
        layer.store().field(id, unam),
        Some(TemplateField::Unresolved(_))
    ));
    // uhpm=Effective 面不受影响（混合字段集一半已解析一半未决）。
    assert!(matches!(
        layer.store().field(id, cc("uhpm")),
        Some(TemplateField::Effective(_))
    ));
    assert_eq!(layer.state(id).unwrap().audit.last_tick, Some(2));
}
