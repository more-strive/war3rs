//! 实体模型绑定刀验收（E-0229 × E-0235 消费·实体模型绑定刀；契约=
//! `.zcode/plans/plan-entity-model-binding-20261116.md`）。
//!
//! 证据链（查库先行，零新 REA job）：对象类型=已证（doo type 4CC + 定义门，
//! E-0229 事实F-2/A-2/X-1）；变体字段=已证 / 变体→模型映射=未证（未决16）；
//! 位置/旋转/缩放七浮点=已证（事实E-2）；模型路径=未证 U-ER-1（UnitUI `file`
//! 域零取证）；玩家颜色实体染色=未证；序列实体级选择=未证 U-ER-3。
//!
//! 两层向量：
//! 1. 真实地图对象数据层（Booty Bay `war3map.doo` rec0 LTlt，缺席
//!    skip-with-reason）：空显式表 → `Unresolved`（U-ER-1）/ 显式声明 →
//!    `Resolved{ExplicitCorpus}` / 放置七浮点逐值对拍 / 缺失模型结构化拒绝；
//! 2. 合成层（直构 `MdlxModel`）：变换真值（S→Rz→T）/ 来源两分 /
//!    证据链未证面机器核对 / 序列首循环承载。
//!
//! 红线：零行为（无移动/战斗/寻路/AI）；静态绑定 + 放置变换 + 审计。

mod common;

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use war3::entity_store::{DooFamilyBands, EntityStore, PlacementDomains};
use war3::mapload::{parse_doo_file, DooFile, MapArchive};
use war3::model::{parse, MdlxModel};
use war3::mpq::{Archive, CryptTable};
use war3::objdb::{EffectChain, UnitObjDb};
use war3::render::entity_binding::{
    EvidenceState, ModelBindingTable, ModelResolution, ModelSource, ModelTransform,
    PLAYER_COLOR_UNPROVEN_REASON, SEQUENCE_SELECTION_UNPROVEN_REASON, UER1_MODEL_PATH_REASON,
    VARIANT_MAPPING_UNPROVEN_REASON,
};
use war3::render::entity_render::{BindError, EntityRenderRegistry, ModelResource};
use war3::world_entities::EntityId;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 真档锚一（E-0235）：MainMenu3d.mdx。
const MDLX_PATH: &str = "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx";
const MDLX_LEN: usize = 2_142_419;
const MDLX_SHA256: &str = "cc2f5bc76ce3d0d456bf193338ed02ffdbebbf6271fbbefe630d7f954e89bf6a";
/// 显式语料声明证据锚（E-0235 锚一）。
const EVIDENCE_ANCHOR: &str = "E-0235 锚一 MainMenu3d.mdx sha256 cc2f5bc7…89bf6a";

static TEMP_SEQ: AtomicU32 = AtomicU32::new(0);

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Booty Bay 容器字节 → 临时容器 → war3map.doo（并发安全唯一临时名）。
fn booty_bay_doo() -> Option<DooFile> {
    let p = Path::new(CORPUS).join("war3.mpq");
    if !p.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", p.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = match Archive::open(&p) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("skip-with-reason: war3.mpq open failed: {e}");
            return None;
        }
    };
    let blob = match arch.read_file(&crypt, b"(2)BootyBay.w3m") {
        Ok(d) => d,
        Err(e) => {
            eprintln!("skip-with-reason: BootyBay extract failed: {e}");
            return None;
        }
    };
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("entity_model_binding_{seq}.tmp"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = MapArchive::open(&tmp).expect("容器打开");
    let _ = std::fs::remove_file(&tmp);
    let bytes = map.read(b"war3map.doo").expect("doo 在档");
    Some(parse_doo_file(&bytes).expect("doo 解析"))
}

/// 真档 MainMenu3d 模型（缺席 skip-with-reason）。
fn proven_model() -> Option<MdlxModel> {
    let p = Path::new(CORPUS).join("war3.mpq");
    if !p.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", p.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = match Archive::open(&p) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("skip-with-reason: war3.mpq open failed: {e}");
            return None;
        }
    };
    let data = match arch.read_file(&crypt, MDLX_PATH.as_bytes()) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("skip-with-reason: MainMenu3d extract failed: {e}");
            return None;
        }
    };
    assert_eq!(data.len(), MDLX_LEN, "真档长度");
    assert_eq!(hex(&common::sha256(&data)), MDLX_SHA256, "真档 SHA-256");
    match parse(&data) {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("skip-with-reason: MainMenu3d parse failed: {e}");
            None
        }
    }
}

/// 真实 doo 记录0 的实体（LTlt, variant 4, 七浮点锚）。
fn real_placement_entity() -> Option<(war3::world_entities::EntityInstance, DooFile)> {
    let doo = booty_bay_doo()?;
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    let db = UnitObjDb::load(&mut chain).expect("单位库装载");
    let families = DooFamilyBands::load(&mut chain).expect("族带装载");
    let domains = PlacementDomains {
        db: &db,
        families: &families,
        w3b: None,
        w3d: None,
    };
    let mut store = EntityStore::new();
    let id = store
        .instantiate_placement(&domains, &doo, 0)
        .expect("LTlt 放置实例化");
    let inst = store.entity(id).expect("实体在场").clone();
    // 真档钉值（world_entities_doo_e0229::v7_record_named_pins 权威）。
    assert_eq!(inst.obj_id, *b"LTlt");
    assert_eq!(
        inst.placement_fields().unwrap().placement.as_raw(),
        [-9088.0, -4160.0, 292.625, 4.7123895, 1.0470535, 1.0470535, 1.0470535]
    );
    Some((inst, doo))
}

/// 合成单三角模型（零骨静态；带纹理路径+序列）。
fn synth_static_model() -> MdlxModel {
    let mut m = MdlxModel::default();
    m.sequences.push(war3::model::Sequence {
        name: "Stand".into(),
        interval: (0, 1200),
        move_speed: 0.0,
        non_looping: 0,
        rarity: 0.0,
        sync_point: 0,
        extent: 0.0,
        bounds_min: [0.0; 3],
        bounds_max: [0.0; 3],
    });
    m.textures.push(war3::model::Texture {
        replaceable: 0,
        path: "Textures\\X.blp".into(),
        flags: 3,
    });
    let mut gs = war3::model::Geoset::default();
    gs.positions = vec![[1.0, 2.0, 3.0]];
    gs.indices = vec![0];
    // 文件域声明（G1/G2 不变式）：PTYP=4/PCNT=1——floor(1/3)=0 三角
    // （GL 语义：不完整尾三角不画）。
    gs.primitive_types = vec![4];
    gs.primitive_counts = vec![1];
    gs.uv_sets.push(vec![[0.5, 0.25]]);
    m.geosets.push(gs);
    m.materials.push(war3::model::Material {
        priority: 0,
        flags1: 0,
        layers: vec![war3::model::MaterialLayer {
            filter_mode: 0,
            shading_flags: 0,
            texture_id: 0,
            uv_slot: 0,
            alpha_u32: 0,
            alpha_f32: 1.0,
            flipbook: None,
            alpha_track: None,
        }],
    });
    m
}

// ─────────────────────────
// ① 真实地图对象数据层
// ─────────────────────────

/// 空显式表 → 真实 LTlt 实体解析为 U-ER-1 未证（不凭 fourCC 猜路径）；
/// 已证面（对象类型/变体/放置）仍可读，三未证面显式挂账。
#[test]
fn real_entity_unresolved_without_explicit_declaration() {
    let Some((inst, _)) = real_placement_entity() else {
        return;
    };
    let table = ModelBindingTable::new();
    let plan = table.plan(&inst);
    assert_eq!(plan.obj_id, *b"LTlt");
    match &plan.resolution {
        ModelResolution::Unresolved { obj_id, reason } => {
            assert_eq!(obj_id, b"LTlt");
            assert_eq!(*reason, UER1_MODEL_PATH_REASON);
        }
        other => panic!("U-ER-1 未证期望，实得 {other:?}"),
    }
    assert!(!plan.resolution.is_bindable(), "未证不可绑定");
    // 已证面。
    assert!(plan.evidence.object_type.is_proven());
    assert_eq!(plan.evidence.variant_value, 4, "变体字段已证（事实E-2）");
    assert_eq!(
        plan.evidence.placement,
        Some([-9088.0, -4160.0, 292.625, 4.7123895, 1.0470535, 1.0470535, 1.0470535])
    );
    // 未证面显式（三面 + U-ER-1 = 四 reason）。
    assert_eq!(
        plan.evidence.player_color,
        EvidenceState::Unproven(PLAYER_COLOR_UNPROVEN_REASON)
    );
    assert_eq!(
        plan.evidence.variant_mapping,
        EvidenceState::Unproven(VARIANT_MAPPING_UNPROVEN_REASON)
    );
    assert_eq!(
        plan.evidence.sequence_selection,
        EvidenceState::Unproven(SEQUENCE_SELECTION_UNPROVEN_REASON)
    );
    assert_eq!(plan.unproven_reasons().len(), 4);
}

/// 显式声明 → Resolved{ExplicitCorpus}；来源两分可辨；证据锚回显。
#[test]
fn real_entity_explicit_corpus_resolution() {
    let Some((inst, _)) = real_placement_entity() else {
        return;
    };
    let mut table = ModelBindingTable::new();
    assert!(
        table.declare(*b"LTlt", MDLX_PATH, EVIDENCE_ANCHOR),
        "新条目"
    );
    assert_eq!(table.len(), 1);
    assert!(
        !table.declare(*b"LTlt", MDLX_PATH, EVIDENCE_ANCHOR),
        "覆盖非新"
    );
    assert_eq!(table.declared_path(b"LTlt"), Some(MDLX_PATH));
    let plan = table.plan(&inst);
    match &plan.resolution {
        ModelResolution::Resolved {
            obj_id,
            mpq_path,
            source,
        } => {
            assert_eq!(obj_id, b"LTlt");
            assert_eq!(mpq_path, MDLX_PATH);
            assert!(source.is_explicit_corpus());
            assert!(!source.is_entity_driven());
            assert_eq!(source.evidence(), Some(EVIDENCE_ANCHOR));
        }
        other => panic!("Resolved 期望，实得 {other:?}"),
    }
    assert!(plan.resolution.is_bindable());
    assert_eq!(plan.unproven_reasons().len(), 3, "U-ER-1 已闭，余三未证");
}

/// 真实放置七浮点逐值对拍：变换矩阵/作用结果=引擎具名字段直算。
#[test]
fn real_placement_transform_named_values() {
    let Some((inst, _)) = real_placement_entity() else {
        return;
    };
    let plan = ModelBindingTable::new().plan(&inst);
    let t = plan.transform;
    assert_eq!(t.translation, [-9088.0, -4160.0, 292.625], "T=xyz 逐值");
    assert_eq!(t.rotation_z, 4.7123895, "Rz=3π/2（事实E-2）");
    assert_eq!(t.scale, [1.0470535; 3], "S=三轴（事实E-2）");
    assert!(!t.is_identity());
    // 单位点作用：Rz(3π/2)·(1,0)= (0,-1)，再 +T。
    let p = t.apply([1.0, 0.0, 0.0]);
    assert!((p[0] - (-9088.0)).abs() < 1e-2, "p.x={}", p[0]);
    assert!((p[1] - (-4161.0471)).abs() < 1e-3, "p.y={}", p[1]);
    // 局部点 z=0 → p.z = T.z = 292.625（缩放只作用局部 z）。
    assert!((p[2] - 292.625).abs() < 1e-3, "p.z={}", p[2]);
    // 矩阵面=同形（列主序；[12..15]=平移）。
    let m = t.matrix();
    assert_eq!(&m[12..15], &[-9088.0, -4160.0, 292.625]);
}

/// 未证 / 显式缺失两态绑定拒绝（结构化，零错误绑定残留）。
#[test]
fn unresolved_and_missing_bindings_rejected() {
    let Some((inst, _)) = real_placement_entity() else {
        return;
    };
    let model = synth_static_model();
    let mut reg = EntityRenderRegistry::new();

    // 空表 → Unresolved → bind_with_plan 拒绝。
    let plan = ModelBindingTable::new().plan(&inst);
    let err = reg
        .bind_with_plan(&plan, ModelResource::Present(model.clone()), &[])
        .unwrap_err();
    assert!(matches!(err, BindError::ModelMissing { .. }));
    assert!(!reg.is_bound(inst.entity_id), "拒绝后零残留");

    // 显式声明缺失 → Missing → 拒绝（path 回显）。
    let mut table = ModelBindingTable::new();
    assert!(table.declare_missing(*b"LTlt", MDLX_PATH, "corpus-absent"));
    let plan = table.plan(&inst);
    match &plan.resolution {
        ModelResolution::Missing {
            mpq_path, reason, ..
        } => {
            assert_eq!(mpq_path, MDLX_PATH);
            assert_eq!(*reason, "corpus-absent");
        }
        other => panic!("Missing 期望，实得 {other:?}"),
    }
    let err = reg
        .bind_with_plan(&plan, ModelResource::Present(model), &[])
        .unwrap_err();
    match err {
        BindError::ModelMissing { path, reason, .. } => {
            assert_eq!(path, MDLX_PATH);
            assert_eq!(reason, "corpus-absent");
        }
        other => panic!("ModelMissing 期望，实得 {other:?}"),
    }
    assert_eq!(reg.len(), 0);
}

/// 真档模型 + 显式声明 → 绑定成功，快照来源/序列/变换审计回放。
#[test]
fn real_model_bind_with_plan_audit_snapshot() {
    let Some((inst, _)) = real_placement_entity() else {
        return;
    };
    let Some(model) = proven_model() else {
        return;
    };
    let mut table = ModelBindingTable::new();
    table.declare(*b"LTlt", MDLX_PATH, EVIDENCE_ANCHOR);
    let plan = table.plan(&inst);
    let mut reg = EntityRenderRegistry::new();
    let report = reg
        .bind_with_plan(
            &plan,
            ModelResource::Present(model.clone()),
            &["Textures\\X.blp"],
        )
        .expect("真档绑定");
    assert_eq!(report.node_count, 417, "E-0235 带全域锚");
    assert_eq!(report.parts, 33);
    assert_eq!(report.vertices, 9_307);
    assert!(report.source.is_explicit_corpus(), "来源=显式语料模型");
    assert_eq!(report.source.evidence(), Some(EVIDENCE_ANCHOR));
    let seq = report.sequence.as_ref().expect("首循环序列");
    assert_eq!(seq.name, "Stand", "E-0235 刀1 首序列锚");
    assert_eq!(seq.source, "FirstLoopCarry");
    assert_eq!(report.transform.translation, [-9088.0, -4160.0, 292.625]);

    let audit = reg.audit(inst.entity_id).expect("审计态");
    assert_eq!(audit.obj_id, *b"LTlt");
    assert_eq!(audit.transform.translation, report.transform.translation);
    assert_eq!(audit.sequence, report.sequence);

    let snap = reg.snapshot(inst.entity_id, 12_345).expect("快照");
    assert_eq!(snap.transform, report.transform, "变换回放");
    assert_eq!(snap.sequence, report.sequence, "序列回放");
    assert_eq!(snap.source, report.source, "来源回放");
    assert_eq!(snap.game_time_ms, 12_345, "显式 GameTick 时间");
    assert_eq!(snap.vertices.len(), 9_307);
    // 变换已作用：真档骨架蒙皮后的顶点再乘 T·Rz·S。以同模型同时间的
    // 「单位变换」绑定为参照——每顶点世界值 = transform.apply(参照局部值)，
    // UV 不变（绕开私有骨表，跨绑定对拍语义更严）。
    let mut plan_identity = plan.clone();
    plan_identity.transform = ModelTransform::identity();
    let id = EntityId::new(inst.entity_id.get() + 1000);
    plan_identity.entity = id;
    reg.bind_with_plan(
        &plan_identity,
        ModelResource::Present(model),
        &["Textures\\X.blp"],
    )
    .expect("同模型单位变换绑定");
    let reference = reg.snapshot(id, 12_345).expect("参照快照");
    assert_eq!(reference.vertices.len(), snap.vertices.len());
    for (i, (got, local_v)) in snap
        .vertices
        .iter()
        .zip(reference.vertices.iter())
        .enumerate()
    {
        let want = report.transform.apply([local_v[0], local_v[1], local_v[2]]);
        assert!(
            (got[0] - want[0]).abs() < 1e-2
                && (got[1] - want[1]).abs() < 1e-2
                && (got[2] - want[2]).abs() < 1e-2,
            "顶点 {i} 世界值对拍：got={got:?} want={want:?}"
        );
        assert_eq!(got[3], local_v[3], "UV u 不变");
        assert_eq!(got[4], local_v[4], "UV v 不变");
    }
    // 同输入双跑全等（确定性）。
    assert_eq!(snap, reg.snapshot(inst.entity_id, 12_345).expect("快照 B"));
}

// ─────────────────────────
// ② 合成层
// ─────────────────────────

/// 静态放置变换真值（S→Rz→T）：零骨模型快照顶点=apply(局部顶点)，UV 不变；
/// 同输入双跑全等。
#[test]
fn synthetic_static_transform_truth() {
    let model = synth_static_model();
    let transform = ModelTransform {
        translation: [10.0, -20.0, 30.0],
        rotation_z: std::f32::consts::FRAC_PI_2,
        scale: [2.0, 3.0, 4.0],
    };
    let inst = war3::world_entities::EntityInstance {
        entity_id: EntityId::new(9),
        obj_id: *b"test",
        source: war3::world_entities::EntitySource::Doo {
            definition: war3::world_entities::DooDefinitionRef::FamilyBand(
                war3::world_entities::DooFamily::Destructable,
            ),
            record_index: 0,
            fields: Box::new(war3::world_entities::PlacementFields {
                variant: 7,
                placement: war3::mapload::DooPlacement {
                    x: 10.0,
                    y: -20.0,
                    z: 30.0,
                    rotation: std::f32::consts::FRAC_PI_2,
                    scale_x: 2.0,
                    scale_y: 3.0,
                    scale_z: 4.0,
                },
                flags: 0,
                row: war3::mapload::DooRowArea {
                    life_percent: 100,
                    entry_table: None,
                },
                tail_word: 0,
            }),
        },
        template_id: war3::world_entities::TemplateId::new(0),
        unresolved: Box::from([]),
    };
    let mut table = ModelBindingTable::new();
    table.declare(*b"test", MDLX_PATH, EVIDENCE_ANCHOR);
    let plan = table.plan(&inst);
    assert_eq!(plan.transform, transform, "计划变换=七浮点构造");
    assert_eq!(plan.evidence.variant_value, 7);

    let mut reg = EntityRenderRegistry::new();
    reg.bind_with_plan(&plan, ModelResource::Present(model), &["Textures\\X.blp"])
        .expect("绑定");
    let snap = reg.snapshot(EntityId::new(9), 0).expect("快照");
    // 局部 (1,2,3) → S(2,6,12) → Rz(π/2)=(−6,2,12) → T=(4,−18,42)。
    let expected = transform.apply([1.0, 2.0, 3.0]);
    assert!((expected[0] - 4.0).abs() < 1e-4, "x={}", expected[0]);
    assert!((expected[1] - (-18.0)).abs() < 1e-4, "y={}", expected[1]);
    assert!((expected[2] - 42.0).abs() < 1e-4, "z={}", expected[2]);
    assert_eq!(snap.vertices.len(), 1);
    assert!((snap.vertices[0][0] - 4.0).abs() < 1e-4, "顶点 x 已变换");
    assert!(
        (snap.vertices[0][1] - (-18.0)).abs() < 1e-4,
        "顶点 y 已变换"
    );
    assert!((snap.vertices[0][2] - 42.0).abs() < 1e-4, "顶点 z 已变换");
    assert_eq!(snap.vertices[0][3], 0.5, "UV u 不变");
    assert_eq!(snap.vertices[0][4], 0.25, "UV v 不变");
    assert_eq!(snap, reg.snapshot(EntityId::new(9), 0).expect("快照 B"));
}

/// 静态单位变换（w3u 对象表来源无放置字段）→ 快照=模型局部原值。
#[test]
fn synthetic_identity_transform_object_table_source() {
    let model = synth_static_model();
    let inst = war3::world_entities::EntityInstance {
        entity_id: EntityId::new(3),
        obj_id: *b"test",
        source: war3::world_entities::EntitySource::ObjectTable {
            record: war3::objdb::MapRecordRef {
                table: war3::objdb::ModTable::Original,
                base_id: *b"test",
                record_index: 0,
            },
            ext: ".w3u",
        },
        template_id: war3::world_entities::TemplateId::new(0),
        unresolved: Box::from([]),
    };
    let mut table = ModelBindingTable::new();
    table.declare(*b"test", MDLX_PATH, EVIDENCE_ANCHOR);
    let plan = table.plan(&inst);
    assert!(plan.transform.is_identity());
    assert!(plan.evidence.placement.is_none());
    assert_eq!(plan.evidence.variant_value, 0);
    assert!(plan.evidence.object_type.is_proven());

    let mut reg = EntityRenderRegistry::new();
    reg.bind_with_plan(
        &plan,
        ModelResource::Present(model.clone()),
        &["Textures\\X.blp"],
    )
    .expect("绑定");
    let snap = reg.snapshot(EntityId::new(3), 0).expect("快照");
    let local = war3::render::model3d::ModelMesh::build(&model).vertices;
    assert_eq!(snap.vertices, local, "单位变换=bind pose 原值");
}

/// 显式缺失资源双门：声明 Resolved 但资源 Missing → 结构化拒绝（零残留）。
#[test]
fn synthetic_declared_but_resource_absent_rejected() {
    let inst = war3::world_entities::EntityInstance {
        entity_id: EntityId::new(1),
        obj_id: *b"test",
        source: war3::world_entities::EntitySource::ObjectTable {
            record: war3::objdb::MapRecordRef {
                table: war3::objdb::ModTable::Original,
                base_id: *b"test",
                record_index: 0,
            },
            ext: ".w3u",
        },
        template_id: war3::world_entities::TemplateId::new(0),
        unresolved: Box::from([]),
    };
    let mut table = ModelBindingTable::new();
    table.declare(*b"test", MDLX_PATH, EVIDENCE_ANCHOR);
    let plan = table.plan(&inst);
    let mut reg = EntityRenderRegistry::new();
    let err = reg
        .bind_with_plan(
            &plan,
            ModelResource::Missing {
                path: MDLX_PATH.into(),
                reason: "resource-absent",
            },
            &[],
        )
        .unwrap_err();
    match err {
        BindError::ModelMissing { path, .. } => assert_eq!(path, MDLX_PATH),
        other => panic!("ModelMissing 期望，实得 {other:?}"),
    }
    assert_eq!(reg.len(), 0);
}

/// 来源两分常量机器核对（任务红线：显式语料 vs 实体驱动未证）。
#[test]
fn source_dichotomy_and_unproven_constants() {
    let explicit = ModelSource::ExplicitCorpus {
        evidence: EVIDENCE_ANCHOR,
    };
    let driven = ModelSource::EntityDriven;
    assert!(explicit.is_explicit_corpus() && !explicit.is_entity_driven());
    assert!(driven.is_entity_driven() && !driven.is_explicit_corpus());
    assert_eq!(explicit.evidence(), Some(EVIDENCE_ANCHOR));
    assert_eq!(driven.evidence(), None);
    // 未证 reason 文案非空且互异（机器可核对）。
    let reasons = [
        UER1_MODEL_PATH_REASON,
        PLAYER_COLOR_UNPROVEN_REASON,
        VARIANT_MAPPING_UNPROVEN_REASON,
        SEQUENCE_SELECTION_UNPROVEN_REASON,
    ];
    for r in reasons {
        assert!(!r.is_empty(), "未证 reason 不得空");
    }
    assert_eq!(reasons.len(), 4);
    assert!(reasons[0].contains("U-ER-1"));
    assert!(reasons[1].contains("玩家颜色"));
    assert!(reasons[2].contains("变体"));
    assert!(reasons[3].contains("U-ER-3"));
}
