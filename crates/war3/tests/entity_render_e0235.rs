//! 模型实体渲染生命周期验收（E-0235 消费·实体渲染刀；契约=
//! `.zcode/plans/plan-entity-render-20261116.md`）。
//!
//! 消费证据：E-0235 刀2/刀3（`ModelMesh` 合批+配对+纹理槽）/刀4（BONE=374+
//! HELP=11 节点锚）/刀10·⑤班（`render/anima.rs` 骨架+CPU 蒙皮承载+真档
//! MODEL3D-SKEL 口径）+E-0229 增补十二（EntityId 锚）+E-0231/E-0212 tick
//! 纪律（显式时间戳零墙钟）。模块经 `#[path]` 双编译承载（未入 lib——接线
//! 请求在计划文件）。
//!
//! 两层向量：
//! 1. 真档层（`war3.mpq` `MainMenu3d.mdx`，缺席=skip-with-reason）：绑定锚
//!    （nodes=385/parts=33/verts=9307）+纹理缺失面+GameTick 时间面+销毁释放；
//! 2. 合成层（直构 `MdlxModel`）：三失败面+静态 bind pose+蒙皮位移真值+
//!    生命周期闭环。

// 双编译域吞审计面未消费项（is_empty=仓清空审计，套件经 len 消费）。
#[allow(dead_code)]
#[path = "../src/render/entity_render.rs"]
mod entity_render;

mod common;

use std::path::Path;

use entity_render::{BindError, EntityRenderRegistry, ModelResource, PartTexture};
use war3::model::{
    parse, BoneNode, GenObject, Geoset, KeyFrameF32, KeyTrackF32, Material, MaterialLayer,
    MdlxModel, Sequence,
};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::model3d::ModelMesh;
use war3::render::Skeleton;
use war3::world_entities::EntityId;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const MDLX_LEN: usize = 2_142_419;
const MDLX_SHA256: &str = "cc2f5bc76ce3d0d456bf193338ed02ffdbebbf6271fbbefe630d7f954e89bf6a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 真档提取+解析（缺席=skip-with-reason，沿 model_mdlx_e0235 惯例）。
fn menuscene_model() -> Option<MdlxModel> {
    let path = Path::new(INSTALL).join("war3.mpq");
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = match Archive::open(&path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("skip-with-reason: war3.mpq open failed: {e}");
            return None;
        }
    };
    let data = match arch.read_file(&crypt, b"UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx") {
        Ok(d) => d,
        Err(e) => {
            eprintln!("skip-with-reason: MainMenu3d.mdx extract failed: {e}");
            return None;
        }
    };
    assert_eq!(data.len(), MDLX_LEN, "MainMenu3d.mdx 解出长度");
    assert_eq!(
        hex(&common::sha256(&data)),
        MDLX_SHA256,
        "MainMenu3d.mdx SHA-256"
    );
    match parse(&data) {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("skip-with-reason: MainMenu3d.mdx parse failed: {e}");
            None
        }
    }
}

/// 真档引用纹理全集（TEXS replaceable==0 路径——`ModelMesh::texture_paths`
/// 的超集供给）。
fn texture_supply(model: &MdlxModel) -> Vec<String> {
    model
        .textures
        .iter()
        .filter(|t| t.replaceable == 0)
        .map(|t| t.path.clone())
        .collect()
}

// ─────────────────────────
// 真档层
// ─────────────────────────

/// 绑定锚：nodes=385（BONE 374+HELP 11，刀4）/parts=33/verts=9307（刀2）/
/// 纹理全供给=缺失面空。
#[test]
fn er_bind_menuscene_anchors() {
    let Some(model) = menuscene_model() else {
        return;
    };
    let supply = texture_supply(&model);
    let refs: Vec<&str> = supply.iter().map(String::as_str).collect();
    let mut reg = EntityRenderRegistry::new();
    let report = reg
        .bind(
            EntityId::new(0),
            *b"hfoo",
            ModelResource::Present(model.clone()),
            &refs,
        )
        .expect("绑定");
    assert_eq!(
        report.node_count, 385,
        "骨架节点=BONE 374+HELP 11（刀4 锚）"
    );
    assert_eq!(report.parts, 33, "部件=33 geoset（刀2 锚）");
    assert_eq!(report.vertices, 9_307, "顶点=9307（刀2 锚）");
    assert!(report.animated, "骨架+骨表齐备=蒙皮路径");
    assert_eq!(
        report.period_ms,
        Skeleton::build(&model).period_ms,
        "周期=首循环序列区间（anima 承载单一源自洽）"
    );
    assert_eq!(model.sequences[0].name, "Stand", "首序列=Stand（刀1 锚）");
    assert!(report.missing_textures.is_empty(), "全供给=零缺失");
    assert_eq!(reg.len(), 1);
    assert!(reg.is_bound(EntityId::new(0)));
    assert_eq!(reg.bound_ids(), vec![EntityId::new(0)]);
}

/// 纹理缺失面：空供给=引用路径全集软记录（`ModelMesh::texture_paths` 同序）；
/// 部件态逐位对齐。
#[test]
fn er_texture_missing_surface() {
    let Some(model) = menuscene_model() else {
        return;
    };
    let expected: Vec<String> = ModelMesh::build(&model).texture_paths.clone();
    let mut reg = EntityRenderRegistry::new();
    let report = reg
        .bind(
            EntityId::new(0),
            *b"hfoo",
            ModelResource::Present(model),
            &[],
        )
        .expect("纹理缺失=软记录不拒绑");
    assert_eq!(
        report.missing_textures, expected,
        "缺失清单=引用路径全集同序"
    );
    let snap = reg.snapshot(EntityId::new(0), 0).expect("快照");
    let missing_parts = snap
        .parts
        .iter()
        .filter(|p| matches!(p.texture, PartTexture::Missing { .. }))
        .count();
    let bound_parts = snap
        .parts
        .iter()
        .filter(|p| matches!(p.texture, PartTexture::Bound { .. }))
        .count();
    assert_eq!(missing_parts + bound_parts, snap.parts.len(), "部件态二分");
    assert_eq!(bound_parts, 0, "空供给=零 Bound 部件");
    assert_eq!(snap.stats().missing_textures, expected.len());
    assert_eq!(snap.missing_textures, expected);
}

/// GameTick 时间面：显式入参回填（game_time/anim_time 折算）、周期折算
/// 不变式（t 与 t+period 快照全等）、同输入双跑全等（确定性）。
#[test]
fn er_gametick_time_and_period_wrap() {
    let Some(model) = menuscene_model() else {
        return;
    };
    let supply = texture_supply(&model);
    let refs: Vec<&str> = supply.iter().map(String::as_str).collect();
    let period = Skeleton::build(&model).period_ms.max(1);
    let mut reg = EntityRenderRegistry::new();
    reg.bind(
        EntityId::new(7),
        *b"hfoo",
        ModelResource::Present(model),
        &refs,
    )
    .expect("绑定");
    let a = reg.snapshot(EntityId::new(7), 12_345).expect("快照 A");
    assert_eq!(a.game_time_ms, 12_345, "显式时间原值回填");
    assert_eq!(
        a.anim_time_ms as i32,
        12_345_i32.rem_euclid(period as i32),
        "序列域折算"
    );
    assert_eq!(a.period_ms, period);
    let b = reg.snapshot(EntityId::new(7), 12_345).expect("快照 B");
    assert_eq!(a, b, "同输入双跑全等（确定性）");
    let c = reg
        .snapshot(EntityId::new(7), 12_345 + period as i32)
        .expect("快照 C");
    assert_eq!(
        a.vertices, c.vertices,
        "t 与 t+period 蒙皮全等（周期不变式）"
    );
    assert_eq!(c.anim_time_ms, a.anim_time_ms, "折算时刻回卷");
    // 负时间=rem_euclid 域内回卷（显式输入边界，非墙钟）。
    let d = reg.snapshot(EntityId::new(7), -100).expect("快照 D");
    assert_eq!(d.anim_time_ms as i32, (-100_i32).rem_euclid(period as i32));
    assert_eq!(a.bone_matrices.len(), 385, "骨矩阵面=节点全域");
}

/// 销毁释放：destroy 后快照/复毁=EntityNotBound；他实体不受扰；重绑成功
/// （生命周期闭环）。
#[test]
fn er_destroy_releases_and_rebind() {
    let Some(model) = menuscene_model() else {
        return;
    };
    let supply = texture_supply(&model);
    let refs: Vec<&str> = supply.iter().map(String::as_str).collect();
    let mut reg = EntityRenderRegistry::new();
    let e0 = EntityId::new(0);
    let e1 = EntityId::new(1);
    reg.bind(e0, *b"hfoo", ModelResource::Present(model.clone()), &refs)
        .expect("绑 e0");
    reg.bind(e1, *b"hfoo", ModelResource::Present(model.clone()), &refs)
        .expect("绑 e1");
    assert_eq!(reg.len(), 2);
    reg.destroy(e0).expect("销毁 e0");
    assert_eq!(reg.len(), 1, "绑定计数回落");
    assert!(!reg.is_bound(e0), "e0 释放");
    assert_eq!(
        reg.snapshot(e0, 0),
        Err(BindError::EntityNotBound { entity: e0 }),
        "销毁后快照=失败面"
    );
    assert_eq!(
        reg.destroy(e0),
        Err(BindError::EntityNotBound { entity: e0 }),
        "复毁=失败面"
    );
    assert!(reg.audit(e1).is_some(), "e1 审计态不受扰");
    assert!(reg.snapshot(e1, 0).is_ok());
    reg.bind(e0, *b"hfoo", ModelResource::Present(model), &refs)
        .expect("重绑成功（闭环）");
}

// ─────────────────────────
// 合成层（直构 MdlxModel）
// ─────────────────────────

/// 合成带骨模型：1 骨（KGTR 位移轨 0→1000ms 线性 10 单位）×1 geoset 三角形
/// （GNDX 全 0 骨）×1 材质×1 层 texture_id 0×TEXS 单路径。
fn synth_boned_model() -> MdlxModel {
    let mut m = MdlxModel::default();
    // 周期 1200>键轨尾帧 1000：t∈(1000,1200) 段=尾帧保持语义可测。
    m.sequences.push(Sequence {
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
    m.bones.push(BoneNode {
        node: GenObject {
            name: "Bone_root".into(),
            object_id: 0,
            parent_id: 0xffff_ffff,
            flags: 0,
            translation: Some(KeyTrackF32 {
                line_type: 0,
                global_seq_id: 0xffff_ffff,
                frames: vec![
                    KeyFrameF32 {
                        time: 0,
                        values: vec![0.0, 0.0, 0.0],
                        tangents: vec![],
                    },
                    KeyFrameF32 {
                        time: 1000,
                        values: vec![10.0, 0.0, 0.0],
                        tangents: vec![],
                    },
                ],
            }),
            rotation: None,
            scale: None,
        },
        tail: [0xffff_ffff; 2],
    });
    let mut gs = Geoset::default();
    gs.positions = vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    gs.indices = vec![0, 1, 2];
    gs.primitive_types = vec![0];
    gs.matrix_indices = vec![0, 0, 0];
    gs.uv_sets.push(vec![[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]]);
    m.geosets.push(gs);
    m.materials.push(Material {
        priority: 0,
        flags1: 0,
        layers: vec![MaterialLayer {
            filter_mode: 0,
            shading_flags: 0,
            texture_id: 0,
            uv_slot: 0,
            alpha_u32: 0,
            alpha_f32: 1.0,
        }],
    });
    m
}

/// 合成静态模型（零骨；GNDX 在场但零节点域不消费=bind pose 承载）。
fn synth_static_model() -> MdlxModel {
    let mut m = synth_boned_model();
    m.bones.clear();
    m
}

/// 蒙皮位移真值：t=500（中点）位移 5 单位——bind 顶点 (1,0,0)→(6,0,0)；
/// 周期回卷 t=1500 同值。
#[test]
fn er_skinning_displacement_truth() {
    let model = synth_boned_model();
    let mut reg = EntityRenderRegistry::new();
    let report = reg
        .bind(
            EntityId::new(0),
            *b"test",
            ModelResource::Present(model),
            &["Textures\\X.blp"],
        )
        .expect("绑定");
    assert!(report.animated);
    assert_eq!(report.period_ms, 1200);
    assert_eq!(report.node_count, 1);
    let snap = reg.snapshot(EntityId::new(0), 500).expect("快照");
    assert_eq!(snap.anim_time_ms, 500);
    assert_eq!(snap.vertices.len(), 3);
    let (x, y, z) = (
        snap.vertices[0][0],
        snap.vertices[0][1],
        snap.vertices[0][2],
    );
    assert!((x - 6.0).abs() < 1e-4, "中点位移=5+bind X=1 → {x}");
    assert!(y.abs() < 1e-5 && z.abs() < 1e-5);
    let wrap = reg.snapshot(EntityId::new(0), 1700).expect("回卷快照");
    assert_eq!(wrap.anim_time_ms, 500);
    assert_eq!(wrap.vertices, snap.vertices, "t+period 回卷同值");
    // 序列域内越键轨尾帧（1000<t<1200）=尾帧保持（sample_track 边界语义）。
    let tail = reg.snapshot(EntityId::new(0), 1100).expect("尾帧快照");
    assert_eq!(tail.anim_time_ms, 1100);
    assert!(
        (tail.vertices[0][0] - 11.0).abs() < 1e-4,
        "越尾=尾帧保持 → {}",
        tail.vertices[0][0]
    );
}

/// 三失败面：ModelMissing（绑定拒绝）/NodeMissing（GNDX 越界拒绝）/
/// AlreadyBound（生命周期门）。
#[test]
fn er_failure_surfaces() {
    let mut reg = EntityRenderRegistry::new();
    let e = EntityId::new(0);
    // 模型缺失。
    let err = reg
        .bind(
            e,
            *b"test",
            ModelResource::Missing {
                path: "Units\\Missing.mdx".into(),
                reason: "corpus-absent",
            },
            &[],
        )
        .unwrap_err();
    assert!(matches!(err, BindError::ModelMissing { .. }));
    assert_eq!(err.reason(), "模型资源缺失（来源门）");
    assert!(!reg.is_bound(e), "拒绝后无绑定残留");
    // 节点缺失：GNDX=5 越单骨域。
    let mut model = synth_boned_model();
    model.geosets[0].matrix_indices = vec![0, 5, 0];
    let err = reg
        .bind(e, *b"test", ModelResource::Present(model), &[])
        .unwrap_err();
    assert_eq!(
        err,
        BindError::NodeMissing {
            entity: e,
            node: 5,
            node_count: 1,
        }
    );
    assert_eq!(err.reason(), "骨下标越节点域（节点门）");
    // 生命周期门：双绑。
    reg.bind(
        e,
        *b"test",
        ModelResource::Present(synth_boned_model()),
        &["Textures\\X.blp"],
    )
    .expect("首绑");
    let err = reg
        .bind(
            e,
            *b"test",
            ModelResource::Present(synth_boned_model()),
            &["Textures\\X.blp"],
        )
        .unwrap_err();
    assert_eq!(err, BindError::AlreadyBound { entity: e });
    // 未绑快照。
    let err = reg.snapshot(EntityId::new(42), 0).unwrap_err();
    assert_eq!(
        err,
        BindError::EntityNotBound {
            entity: EntityId::new(42)
        }
    );
}

/// 纹理缺失面（合成）：软记录+部件态+供给后 Bound 态翻转。
#[test]
fn er_synthetic_texture_states() {
    let mut reg = EntityRenderRegistry::new();
    let e = EntityId::new(0);
    let report = reg
        .bind(
            e,
            *b"test",
            ModelResource::Present(synth_boned_model()),
            &[],
        )
        .expect("空供给=软记录");
    assert_eq!(report.missing_textures, vec!["Textures\\X.blp".to_string()]);
    let snap = reg.snapshot(e, 0).expect("快照");
    assert!(matches!(
        &snap.parts[0].texture,
        PartTexture::Missing { path } if path == "Textures\\X.blp"
    ));
    assert_eq!(snap.missing_textures, report.missing_textures);
    reg.destroy(e).expect("销毁");
    let report = reg
        .bind(
            e,
            *b"test",
            ModelResource::Present(synth_boned_model()),
            &["Textures\\X.blp"],
        )
        .expect("全供给重绑");
    assert!(report.missing_textures.is_empty());
    let snap = reg.snapshot(e, 0).expect("快照");
    assert!(matches!(
        &snap.parts[0].texture,
        PartTexture::Bound { slot: 0, path } if path == "Textures\\X.blp"
    ));
}

/// 静态模型（零骨）：animated=false、GNDX 不消费、快照=bind pose 原值
/// （`ModelMesh` 顶点直等）。
#[test]
fn er_static_model_bind_pose() {
    let model = synth_static_model();
    let mut reg = EntityRenderRegistry::new();
    let report = reg
        .bind(
            e_zero(),
            *b"test",
            ModelResource::Present(model.clone()),
            &[],
        )
        .expect("零骨=可绑（bind pose）");
    assert!(!report.animated);
    assert_eq!(report.node_count, 0);
    assert_eq!(report.period_ms, 1200, "序列域在场（周期承载）但无蒙皮路径");
    let snap = reg.snapshot(e_zero(), 500).expect("快照");
    assert!(!snap.animated);
    assert_eq!(snap.anim_time_ms, 0, "静态=零折算时刻");
    assert!(snap.bone_matrices.is_empty());
    let expect = ModelMesh::build(&model);
    assert_eq!(snap.vertices, expect.vertices, "静态快照=bind pose 原值");
}

fn e_zero() -> EntityId {
    EntityId::new(0)
}
