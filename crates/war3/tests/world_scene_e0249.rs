//! 世界场景实体驱动链验收（E-0249 面①×E-0229×E-0253×E-0281 消费；2026-11-18
//! 场景实体驱动链刀+世界场景渲染纵深窗刀2·契约 C1/C2）。
//!
//! 真档锚（Booty Bay / 安装根语料）：
//! - LTlt file 列=`Doodads\Terrain\LordaeronTree\LordaeronTree`、variant=4
//!   运行期拼名=**`LordaeronTree4S.mdx`**（lightweight=1 活态 S 后缀——E-0281
//!   事实C/D；2508B sha256=`544ff5eb…ead4441`；w11 裸数字形 6713B
//!   `c9d26494…`=装载期预载形，消费缺陷已修正）；
//! - rec0 七浮点放置（`world_entities_doo_e0229::v7_record_named_pins` 同值）；
//! - prelude doo 面 2011 全过两段门（`world_state_e0212_e0229_e0231` 同口径）。
//!
//! 语料/WARP 缺=skip-with-reason（库内惯例）。

mod common;

use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::entity_store::DooFamilyBands;
use war3::objdb::{EffectChain, UnitObjDb};
use war3::render::entity_model_source::{
    DestructableModelPath, DestructableModelTable, DoodadModelTable, UnitModelTable,
    DESTRUCTABLE_EVIDENCE,
};
use war3::render::world_scene::{InstanceDomain, WorldScene};
use war3::world_entities::EntityId;
use war3::world_entry::WorldEntryChain;
use war3::world_state::{ScriptUnitFace, ScriptUnitsFace};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

#[test]
fn dota_map_doodad_models() {
    use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
    let map = Path::new(CORPUS).parent().unwrap().join("DotA v6.83d.w3x");
    if !corpus_ready() || !map.is_file() {
        assert_ne!(
            std::env::var("WAR3_REQUIRE_DOTA_CORPUS").as_deref(),
            Ok("1")
        );
        eprintln!("skip-with-reason: missing DotA corpus");
        return;
    }
    let StartOutcome::Started(session) = LoadSession::new(&map, LoadPolicy::default()).run() else {
        panic!("DotA session");
    };
    let mut chain = EffectChain::open(Path::new(CORPUS)).unwrap();
    let families = DooFamilyBands::load(&mut chain).unwrap();
    let db = UnitObjDb::load(&mut chain).unwrap();
    let hit = chain
        .read_effective(br"Doodads\DoodadMetaData.slk")
        .unwrap();
    let meta = war3::objdb::StdBand::load("DoodadMetaData", hit.winner, &hit.bytes).unwrap();
    let mut doodads = DoodadModelTable::from_band(families.doodad_band());
    doodads.bind_map_models(session.object_data().loaded(".w3d").unwrap(), &meta);
    let mut entry = WorldEntryChain::new(session, NonZeroUsize::new(12).unwrap(), 1);
    let scene = WorldScene::from_prelude(
        entry.assemble_prelude(&db, &families),
        &DestructableModelTable::from_band(families.destructable_band()),
        &doodads,
        &UnitModelTable::from_band(db.unitui_band().unwrap()),
        None,
        chain_reader(&mut chain),
    );
    let mut counts = [0; 4];
    for (i, inst) in scene.instances().iter().enumerate() {
        if inst.domain != InstanceDomain::DooMapObject {
            continue;
        }
        assert!(inst.transform.is_some());
        let model = scene.drawable_model_at(i);
        match &inst.obj_id {
            b"D00B" => {
                assert!(scene.models()[model.unwrap()].path.contains("Ruins_Shrub"));
                counts[0] += 1;
            }
            b"D000" => {
                assert!(scene.models()[model.unwrap()]
                    .path
                    .contains("NorthrendFenceStraight"));
                counts[1] += 1;
            }
            b"D001" => {
                assert!(scene.models()[model.unwrap()]
                    .path
                    .eq_ignore_ascii_case(r"buildings\other\BookOfSummoning\BookOfSummoning.mdx"));
                counts[2] += 1;
            }
            b"D009" => {
                assert!(scene.models()[model.unwrap()].path.eq_ignore_ascii_case(
                    r"Abilities\Spells\NightElf\FaerieFire\FaerieFireTarget.mdx"
                ));
                counts[3] += 1;
            }
            id => panic!("unexpected custom doodad {id:?}"),
        }
    }
    assert_eq!(counts, [227, 18, 4, 17]);
    let lamps: Vec<_> = scene
        .instances()
        .iter()
        .filter(|i| &i.obj_id == b"LOlp")
        .collect();
    assert_eq!(lamps.len(), 2);
    let lantern = scene.model_face(lamps[0].model.unwrap()).unwrap();
    assert_eq!(lamps[0].model, lamps[1].model);
    assert!(lantern.path.ends_with(r"LanternPost\LanternPost0.mdx"));
    let bytes = chain_reader(&mut chain)(&lantern.path).unwrap();
    assert_eq!(
        hex(&common::sha256(&bytes)),
        "c6fd6dbdb38653ad1673608effc3642a1ae17c5c279cf22f43ba28f828fc033d"
    );
    assert_eq!(lantern.model.global_sequences, [1067, 1967]);
    assert_eq!(lantern.model.sequences[0].interval, (0, 3333));
    for id in [5, 6, 7] {
        let node = &lantern.model.bones[id].node;
        assert_eq!(lantern.skeleton.as_ref().unwrap().node_flags(id), 0x38);
        assert_eq!((node.flags, node.parent_id), (0x108, 4));
        assert_eq!(
            node.scale.as_ref().unwrap().global_seq_id,
            u32::from(id == 6)
        );
    }
    for lamp in &lamps {
        check_lantern_billboards(lantern, lamp.transform.unwrap());
    }
    let Some((device, queue)) = warp_device() else {
        return;
    };
    use war3::render::frame3d::{Frame3d, ModelSlot, RenderFrame, TerrainLayer, WorldModels};
    use war3::render::frameui::DrawList;
    let format = war3::render::wgpu::TextureFormat::Rgba8Unorm;
    let mut gpu =
        war3::render::world_scene::build_world_models_gpu(&device, &queue, format, &scene)
            .expect("DotA world GPU");
    assert_eq!(gpu.draws.len(), scene.draw_instances().count());
    let mut layer = war3::render::world_scene::UnitPoseLayer::new(&device, &queue);
    let mut attrs = war3::world_runtime::unit_attrs::UnitAttrState::default();
    let empty = face_of(&[]);
    layer.step_world(&gpu, &scene, &empty, None, 3333, false);
    for id in [b"LOth", b"LOtz"] {
        let torch = scene.instances().iter().find(|i| &i.obj_id == id).unwrap();
        assert!(layer.pose_of(torch.entity).is_some());
    }
    let refs = layer.pose_refs(&gpu, &scene);
    for lamp in &lamps {
        let pose = layer.pose_of(lamp.entity).expect("贴片需要逐实例朝向");
        let index = scene
            .draw_instances()
            .position(|(i, _, _)| scene.instances()[i].entity == lamp.entity)
            .unwrap();
        assert_eq!(pose.renderer, gpu.draws[index].renderer);
        assert_eq!(refs[index].as_ref().unwrap().buffer, pose.buffer);
    }
    assert_ne!(
        layer.pose_of(lamps[0].entity).unwrap().buffer,
        layer.pose_of(lamps[1].entity).unwrap().buffer
    );
    let ids = [lamps[0].entity, lamps[1].entity];
    let origin = lamps[0].transform.unwrap().translation;
    let mut custom = Vec::new();
    for ((i, model, transform), draw) in scene.draw_instances().zip(&gpu.draws) {
        if scene.instances()[i].domain == InstanceDomain::DooMapObject {
            assert_eq!(gpu.renderer_of_model(model), Some(draw.renderer));
            assert_eq!(draw.world, transform.matrix());
            custom.push(draw.clone());
        }
    }
    assert_eq!(custom.len(), 266);
    let mut frame = Frame3d::new(&device, &queue, format);
    let (_target, view) = gpu_target(&device);
    let hud = DrawList {
        quads: vec![],
        textures: vec![],
        texture_flags: vec![],
        texture_modes: vec![],
    };
    // 单独提交自定义装饰，验证实例进入帧；不据此判定开局视锥可见数。
    let (_, outcome) = gpu_read_frame(
        &mut frame,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: Some(WorldModels {
                renderers: &mut gpu.renderers,
                draws: &custom,
                view_proj: gpu.view_proj,
                anim_ms: Some(0.0),
                particles: None,
            }),
            model_anim_ms: None,
            hud: &hud,
            hud_textures: &[],
            camera: None,
            splats: None,
        },
        None,
    );
    assert_eq!(outcome.world_model_instances, 266);
    eprintln!(
        "DotA WARP custom instances={}",
        outcome.world_model_instances
    );
    // 窗口路径的视锥和实际提交均以灯柱为中心，避免开局相机恰好看不到它。
    use war3::render::model3d::{look_at_d3d_z_up, mat_mul, ndc_z_unit_range, perspective_e0295};
    let [x, y, z] = origin;
    let camera = look_at_d3d_z_up([x, y - 400., z + 300.], origin);
    let proj = ndc_z_unit_range(&perspective_e0295(1.0, 4. / 3., 1., 2000.));
    let vp = mat_mul(&proj, &camera);
    gpu.override_camera(vp, camera, proj);
    layer.step_windowed(&gpu, &scene, &empty, &mut attrs, 3333, true);
    let poses = layer.windowed_poses(&gpu, &scene);
    let k = scene
        .draw_instances()
        .position(|(i, _, _)| scene.instances()[i].entity == ids[0])
        .unwrap();
    assert!(matches!(
        poses[k],
        war3::render::frame3d::WindowedPose::Uploaded(_)
    ));
    let result = frame
        .render_windowed_world(
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::None,
                model: ModelSlot::Absent,
                world_models: Some(WorldModels {
                    renderers: &mut gpu.renderers,
                    draws: &gpu.draws[k..=k],
                    view_proj: vp,
                    anim_ms: Some(3333.0),
                    particles: None,
                }),
                model_anim_ms: None,
                hud: &hud,
                hud_textures: &[],
                camera: None,
                splats: None,
            },
            war3::render::wgpu::Color::BLACK,
            &poses[k..=k],
            Some(&vp),
        )
        .unwrap();
    assert_eq!(result.world_model_instances, 1);
    assert!(result.world_material_draws.iter().all(|&n| n != 0));
    let mut scene = scene;
    assert!(scene.set_present(ids[0], false));
    gpu.refresh_draws(&scene);
    layer.step(&gpu, &scene, &empty, &mut attrs, 3334);
    assert!(layer.pose_of(ids[0]).is_none());
    assert!(layer.pose_of(ids[1]).is_some());
    assert!(scene.set_present(ids[0], true));
    gpu.refresh_draws(&scene);
    layer.step(&gpu, &scene, &empty, &mut attrs, 3335);
    assert!(layer.pose_of(ids[0]).is_some());
}

// E-0302 ⑧⑭、事实 69。用真实网格检查方向和尺寸，跨 Stand 边界不重置 GLBS。
fn check_lantern_billboards(
    face: &war3::render::game_frame::ModelFace,
    placement: war3::render::entity_binding::ModelTransform,
) {
    for forward in [[0.0, 0.6, -0.8], [0.8, 0.0, -0.6]] {
        let sample = |ms| face.doodad_pose(&placement, forward, 0, ms).unwrap();
        let start = sample(0);
        // E-0302 事实①㉔：克隆 Reset 清逐序列激活字且克隆链零置序列 ⇒ 灯体/灯罩
        // 所在非全局节点（0..4）冻结在 Stand 首键、不随时间摆动；仅全局序列节点
        // 5/6/7 的 GLBS 缩放脉动推进。
        let mut frozen = 0usize;
        for (i, &node) in face.vertex_nodes.node_of_vertex.iter().enumerate() {
            if (5..=7).contains(&node) {
                continue;
            }
            frozen += 1;
            for ms in [117, 467, 867, 2333, 3333] {
                let p = sample(ms)[i];
                for k in 0..3 {
                    assert!(
                        (p[k] - start[i][k]).abs() < 1e-5,
                        "node {node} ms {ms} moved {} -> {}",
                        start[i][k],
                        p[k]
                    );
                }
            }
        }
        assert!(frozen >= 60);
        for (node, low, period) in [(5, 467, 1067), (6, 867, 1967), (7, 467, 1067)] {
            let indices: Vec<_> = face
                .vertex_nodes
                .node_of_vertex
                .iter()
                .enumerate()
                .filter_map(|(i, &id)| (id == node).then_some(i))
                .collect();
            assert!(indices.len() >= 3);
            let size = |pose: &[[f32; 3]]| {
                let origin = placement.apply(pose[indices[0]]);
                let mut longest = 0.0_f32;
                for &i in &indices {
                    let p = placement.apply(pose[i]);
                    let [x, y, z] = std::array::from_fn(|j| p[j] - origin[j]);
                    let depth = x * forward[0] + y * forward[1] + z * forward[2];
                    assert!(depth.abs() < 0.002, "node {node} depth {depth}");
                    longest = longest.max((x * x + y * y + z * z).sqrt());
                }
                longest
            };
            let full = size(&start);
            assert!(full > 0.0);
            for (ms, expected) in [(low, 0.816793), (period, 1.0), (period * 4 + low, 0.816793)] {
                let ratio = size(&sample(ms)) / full;
                assert!(
                    (ratio - expected).abs() < 0.0001,
                    "node {node} {ms}ms ratio {ratio}"
                );
            }
            let before = size(&sample(3332));
            let after = size(&sample(3333));
            assert!((before - after).abs() / full < 0.001);
            assert!((after - size(&sample(3333 % period))).abs() / full < 0.0001);
        }
    }
}

/// LordaeronTree4S.mdx 运行期呈现锚（E-0281 事实D：lightweight=1 活态 S 形）。
const TREE4S_SHA256: &str = "544ff5eb7ed7ef576db895d88a135cc1f0e93f2c4dea792c5e4fb84b6ead4441";
const TREE4S_LEN: usize = 2508;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn corpus_ready() -> bool {
    Path::new(CORPUS).join("war3.mpq").exists()
}

/// war3.mpq (2)BootyBay.w3m 提取到临时盘（序号唯一防并行互踩）。
fn booty_path(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join("war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("world_scene_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

fn loaded_session(tag: &str) -> war3::game_session::GameSession {
    let tmp = booty_path(tag);
    let out =
        war3::game_session::LoadSession::new(&tmp, war3::game_session::LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        war3::game_session::StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

fn mk_chain(tag: &str) -> WorldEntryChain {
    WorldEntryChain::new(loaded_session(tag), NonZeroUsize::new(2).unwrap(), 1)
}

/// 生效链读取闭包（档内字节；miss=io 错误——结构化，不静默）。
fn chain_reader(chain: &mut EffectChain) -> impl FnMut(&str) -> io::Result<Vec<u8>> + '_ {
    move |p: &str| {
        chain
            .read_effective(p.as_bytes())
            .map(|h| h.bytes)
            .ok_or_else(|| io::Error::other(format!("档内 miss: {p}")))
    }
}

// ---------------------------------------------------------------------------
// ① C1：destructable file 列 + 变体拼名语料锚
// ---------------------------------------------------------------------------

#[test]
fn destructable_file_column_and_variant_anchor() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    let families = DooFamilyBands::load(&mut chain).expect("族带装载");
    let table = DestructableModelTable::from_band(families.destructable_band());

    // file 列语料锚（E-0249 面① 事实C：War3Patch 胜出档 file 列）。
    assert_eq!(
        table.file_base(b"LTlt").as_deref(),
        Some("Doodads\\Terrain\\LordaeronTree\\LordaeronTree"),
        "LTlt file 列语料锚"
    );

    // 运行期拼名 + 读档身份（rec0 锚：variant=4 活态 lightweight=1 → S 后缀）。
    let resolved = table.resolve(b"LTlt", 4, Some(100));
    assert_eq!(
        resolved,
        DestructableModelPath::Alive {
            mpq_path: "Doodads\\Terrain\\LordaeronTree\\LordaeronTree4S.mdx".into(),
            evidence: DESTRUCTABLE_EVIDENCE,
        }
    );
    let DestructableModelPath::Alive { mpq_path, .. } = resolved else {
        unreachable!()
    };
    let bytes = chain
        .read_effective(mpq_path.as_bytes())
        .expect("LordaeronTree4S.mdx 生效链在档")
        .bytes;
    assert_eq!(bytes.len(), TREE4S_LEN, "LordaeronTree4S.mdx 长度锚");
    assert_eq!(
        hex(&common::sha256(&bytes)),
        TREE4S_SHA256,
        "LordaeronTree4S.mdx sha256 锚（E-0281 事实D 运行期呈现形）"
    );

    // 全变体域 0..9 S 形在档（E-0281 事实C：numVar=10>1 拼数字+lightweight 拼 S）。
    for v in 0u32..=9 {
        let DestructableModelPath::Alive { mpq_path: path, .. } =
            table.resolve(b"LTlt", v, Some(100))
        else {
            panic!("variant {v} 应可拼名（活态域）")
        };
        assert!(
            chain.read_effective(path.as_bytes()).is_some(),
            "variant {v} S 形拼名应在档: {path}"
        );
    }
    // 死态域：life==0 → D 后缀（E-0281 事实C：死态参!=0 → 'D'）。
    assert!(matches!(
        table.resolve(b"LTlt", 4, Some(0)),
        DestructableModelPath::Dead { ref mpq_path, .. }
            if mpq_path == "Doodads\\Terrain\\LordaeronTree\\LordaeronTree4D.mdx"
    ));
}

// ---------------------------------------------------------------------------
// ② C2：Booty Bay prelude → 场景实体集（实例/模型共享/rec0 变换锚）
// ---------------------------------------------------------------------------

#[test]
fn booty_bay_scene_instances_and_rec0_anchor() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    let db = UnitObjDb::load(&mut chain).expect("单位库装载");
    let families = DooFamilyBands::load(&mut chain).expect("族带装载");
    let table = DestructableModelTable::from_band(families.destructable_band());

    let doodad_table = DoodadModelTable::from_band(families.doodad_band());
    let unit_table = UnitModelTable::from_band(db.unitui_band().expect("UnitUI 带"));

    let mut entry = mk_chain("scene");
    let prelude = entry.assemble_prelude(&db, &families);
    use war3::world_prelude::DooOutcomeKind;
    assert_eq!(prelude.entities.doo_outcome_kind, DooOutcomeKind::Loaded);
    assert_eq!(prelude.entities.placed, 2011, "Booty Bay doo 两段门全过");

    let scene = WorldScene::from_prelude(
        prelude,
        &table,
        &doodad_table,
        &unit_table,
        None,
        chain_reader(&mut chain),
    );

    // 实例面：全 doo 实例入集（呈现侧物化一一对应）。
    let stats = scene.stats();
    assert_eq!(stats.instances, 2011, "场景实例=doo 放置面全量");
    assert_eq!(scene.audit().doo_placed, 2011);

    // 模型共享：唯一模型键远小于实例数（LTlt 变体族共享）。
    assert!(
        stats.model_keys < stats.instances,
        "唯一模型 {model_keys} 应小于实例 {instances}",
        model_keys = stats.model_keys,
        instances = stats.instances
    );
    assert!(stats.models_loaded > 0, "至少一族模型装载成功");
    eprintln!("scene stats: {stats:?} audit={:?}", scene.audit());

    // 可绘制>0 且全部为 destructable 域。
    assert!(stats.drawable > 0, "destructable 域可绘制实例>0");
    assert!(
        scene.draws().all(|(_, t)| t.translation.len() == 3),
        "绘制视图带放置变换"
    );

    // rec0 锚：LTlt 变体 4、七浮点（E-0249 验收向量）。
    let rec0 = scene
        .instances()
        .iter()
        .find(|i| {
            i.obj_id == *b"LTlt"
                && i.transform
                    .is_some_and(|t| t.translation == [-9088.0, -4160.0, 292.625])
        })
        .expect("rec0 LTlt 实例在场");
    assert_eq!(rec0.domain, InstanceDomain::DooDestructable);
    let t = rec0.transform.as_ref().unwrap();
    assert_eq!(t.rotation_z, 4.7123895, "rec0 旋转锚");
    assert_eq!(
        t.scale,
        [1.0470535, 1.0470535, 1.0470535],
        "rec0 三轴缩放锚"
    );
    assert!(rec0.model.is_some(), "rec0 模型键已解析");
    // 解析源=LordaeronTree4S.mdx（rec0 variant=4 运行期 S 形——E-0281）。
    let model = &scene.models()[rec0.model.unwrap()];
    assert_eq!(
        model.path,
        "Doodads\\Terrain\\LordaeronTree\\LordaeronTree4S.mdx"
    );
    assert!(model.face.is_some(), "rec0 模型装载成功");

    // 场景相机面：首装载成功模型的相机承载（CAMS0 证据形或工程回退）。
    assert!(scene.scene_camera().is_some(), "场景相机承载在场");
}

// ---------------------------------------------------------------------------
// ③ C2：脚本单位差分 + 可见性（场景更新接口）
// ---------------------------------------------------------------------------

/// 合成脚本单位面（E-0253 U-D3 读面形）。
fn face_of(units: &[(u32, [u8; 4], f32, f32, f32)]) -> ScriptUnitsFace {
    ScriptUnitsFace {
        units: units
            .iter()
            .map(|&(entity, obj_id, x, y, face)| ScriptUnitFace {
                entity: EntityId::new(entity),
                handle: 0x100000 + entity as i32,
                obj_id,
                owner: 0,
                team_color: None,
                x,
                y,
                face,
            })
            .collect(),
        ledger: units.len(),
    }
}

#[test]
fn script_units_diff_and_visibility() {
    let mut scene = WorldScene::empty();

    // 新增两单位（空场景无单位快照——审计行不绘制；E-0281 全域驱动见
    // world_scene_e0281.rs 脚本单位真档锚测）。
    let face1 = face_of(&[
        (1, *b"hfoo", 100.0, 200.0, 90.0),
        (2, *b"hpea", 300.0, 400.0, 270.0),
    ]);
    let no_reader =
        move |_: &str| -> io::Result<Vec<u8>> { Err(io::Error::other("空场景无读档面")) };
    let d1 = scene.update_script_units(&face1, no_reader);
    assert_eq!((d1.added, d1.moved, d1.removed), (2, 0, 0));
    assert_eq!(scene.audit().script_unit_domain, 2);
    assert_eq!(scene.stats().drawable, 0, "单位域不绘制");

    // 移动一单位（位置变化）。
    let face2 = face_of(&[
        (1, *b"hfoo", 150.0, 200.0, 90.0),
        (2, *b"hpea", 300.0, 400.0, 270.0),
    ]);
    let d2 = scene.update_script_units(&face2, no_reader);
    assert_eq!((d2.added, d2.moved, d2.removed), (0, 1, 0));

    // 移除一单位（面缺席=removed 旗口径——隐藏承载）。
    let face3 = face_of(&[(2, *b"hpea", 300.0, 400.0, 270.0)]);
    let d3 = scene.update_script_units(&face3, no_reader);
    assert_eq!((d3.added, d3.moved, d3.removed), (0, 0, 1));
    assert_eq!(scene.stats().hidden, 1);

    // 再现（同面重复调用）——幂等零差分。
    let d4 = scene.update_script_units(&face3, no_reader);
    assert_eq!((d4.added, d4.moved, d4.removed), (0, 0, 0));

    // 显式可见性（死亡呈现输入面；呈现映射=工程承载声明）。
    assert!(scene.set_present(EntityId::new(2), false));
    assert!(!scene.set_present(EntityId::new(99), false), "不在集=拒");
}

// ---------------------------------------------------------------------------
// ④ C2：拒绝域审计（装饰域实例入集、模型键 None）
// ---------------------------------------------------------------------------

#[test]
fn reject_domains_audited_not_drawn() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    let db = UnitObjDb::load(&mut chain).expect("单位库装载");
    let families = DooFamilyBands::load(&mut chain).expect("族带装载");
    let table = DestructableModelTable::from_band(families.destructable_band());

    let doodad_table = DoodadModelTable::from_band(families.doodad_band());
    let unit_table = UnitModelTable::from_band(db.unitui_band().expect("UnitUI 带"));
    let mut entry = mk_chain("audit");
    let prelude = entry.assemble_prelude(&db, &families);
    let scene = WorldScene::from_prelude(
        prelude,
        &table,
        &doodad_table,
        &unit_table,
        None,
        chain_reader(&mut chain),
    );

    let audit = scene.audit();
    eprintln!("booty audit: {audit:?}");
    // 实例守恒：全实例=可绘制+未绘制（按域分账；E-0281 起 doodad 域已驱动、
    // dead_state=已解析计数非拒绝臂——两臂退出守恒式）。
    let stats = scene.stats();
    assert_eq!(
        stats.instances,
        stats.drawable
            + audit.map_object_domain
            + audit.random_variant
            + audit.variant_out_of_range
            + audit.no_row_or_file
            + scene
                .instances()
                .iter()
                .filter(|i| i.model.is_some() && scene.models()[i.model.unwrap()].face.is_none())
                .count(),
        "实例守恒（可绘制+拒绝域+装载失败）"
    );
    // 未解析实例一律模型键 None（不冒充）。
    assert!(
        scene
            .instances()
            .iter()
            .filter(|i| i.model.is_none())
            .all(|i| !i.visible
                || i.domain != InstanceDomain::DooDestructable
                || i.transform.is_some()),
        "destructable 拒绝域保留变换（死态/随机/越域可见性承载）"
    );
}

// ---------------------------------------------------------------------------
// ⑤ C3：GPU 多实例帧（WARP 离屏——确定性/差分/实例计数；render_game_frame
//    同口径：软件适配器+双跑同哈希+独立预期不读 GPU 反构）
// ---------------------------------------------------------------------------

fn warp_device() -> Option<(war3::render::wgpu::Device, war3::render::wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match war3::render::pollster::block_on(instance.request_adapter(
        &war3::render::wgpu::RequestAdapterOptions {
            power_preference: war3::render::wgpu::PowerPreference::None,
            force_fallback_adapter: true,
            compatible_surface: None,
            apply_limit_buckets: false,
        },
    )) {
        Ok(adapter) => {
            let info = adapter.get_info();
            assert_eq!(
                info.device_type,
                war3::render::wgpu::DeviceType::Cpu,
                "无头验收要求软件适配器，枚举到 {info:?}"
            );
            let (device, queue) = war3::render::pollster::block_on(
                adapter.request_device(&war3::render::wgpu::DeviceDescriptor::default()),
            )
            .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("skip-with-reason: WARP 适配器不可得（{e:?}）");
            None
        }
    }
}

const GPU_W: u32 = 256;
const GPU_H: u32 = 192;

fn gpu_target(
    device: &war3::render::wgpu::Device,
) -> (war3::render::wgpu::Texture, war3::render::wgpu::TextureView) {
    let tex = device.create_texture(&war3::render::wgpu::TextureDescriptor {
        label: Some("world-scene-gpu-target"),
        size: war3::render::wgpu::Extent3d {
            width: GPU_W,
            height: GPU_H,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: war3::render::wgpu::TextureDimension::D2,
        format: war3::render::wgpu::TextureFormat::Rgba8Unorm,
        usage: war3::render::wgpu::TextureUsages::RENDER_ATTACHMENT
            | war3::render::wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = tex.create_view(&war3::render::wgpu::TextureViewDescriptor::default());
    (tex, view)
}

/// 组合+读回（render_game_frame 同款：同 encoder 追加拷贝→提交→映射剥行）。
fn gpu_read_frame(
    f3d: &mut war3::render::frame3d::Frame3d,
    device: &war3::render::wgpu::Device,
    queue: &war3::render::wgpu::Queue,
    view: &war3::render::wgpu::TextureView,
    frame: war3::render::frame3d::RenderFrame<'_>,
    clip: Option<&war3::render::model3d::Mat4>,
) -> (Vec<u8>, war3::render::frame3d::FrameOutcome) {
    let clear = war3::render::wgpu::Color::BLACK;
    let (mut encoder, outcome) = if clip.is_some() {
        let outcome = f3d
            .render_windowed_world(device, queue, view, frame, clear, &[], clip)
            .unwrap();
        (device.create_command_encoder(&Default::default()), outcome)
    } else {
        f3d.encode_frame(device, queue, view, frame, clear)
            .unwrap_or_else(|e| panic!("组合帧编码：{e}"))
    };
    let padded = (GPU_W * 4).next_multiple_of(256);
    let readback = device.create_buffer(&war3::render::wgpu::BufferDescriptor {
        label: Some("world-scene-gpu-readback"),
        size: padded as u64 * GPU_H as u64,
        usage: war3::render::wgpu::BufferUsages::COPY_DST
            | war3::render::wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        war3::render::wgpu::TexelCopyTextureInfo {
            texture: view.texture(),
            mip_level: 0,
            origin: war3::render::wgpu::Origin3d::ZERO,
            aspect: war3::render::wgpu::TextureAspect::All,
        },
        war3::render::wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: war3::render::wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: None,
            },
        },
        war3::render::wgpu::Extent3d {
            width: GPU_W,
            height: GPU_H,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    let slice = readback.slice(..);
    slice.map_async(war3::render::wgpu::MapMode::Read, |_| ());
    device
        .poll(war3::render::wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("WARP poll");
    let data = slice.get_mapped_range().expect("读回映射");
    let mut pixels = Vec::with_capacity((GPU_W * GPU_H * 4) as usize);
    for row in 0..GPU_H as usize {
        let start = row * padded as usize;
        pixels.extend_from_slice(&data[start..start + (GPU_W * 4) as usize]);
    }
    drop(data);
    readback.unmap();
    (pixels, outcome)
}

#[test]
fn gpu_world_models_frame_oracle() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let Some((device, queue)) = warp_device() else {
        return;
    };
    use war3::render::frame3d::{Frame3d, ModelSlot, RenderFrame, TerrainLayer, WorldModels};
    use war3::render::frameui::DrawList;
    use war3::render::world_scene::{build_world_models_gpu, WorldModelsGpu};

    // 场景 CPU 面（Booty Bay 真档——2011 实例/三族驱动模型集）。
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    let db = UnitObjDb::load(&mut chain).expect("单位库装载");
    let families = DooFamilyBands::load(&mut chain).expect("族带装载");
    let table = DestructableModelTable::from_band(families.destructable_band());
    let doodad_table = DoodadModelTable::from_band(families.doodad_band());
    let unit_table = UnitModelTable::from_band(db.unitui_band().expect("UnitUI 带"));
    let mut entry = mk_chain("gpu");
    let prelude = entry.assemble_prelude(&db, &families);
    let scene = WorldScene::from_prelude(
        prelude,
        &table,
        &doodad_table,
        &unit_table,
        None,
        chain_reader(&mut chain),
    );
    assert!(scene.stats().drawable > 0, "可绘制实例>0 前置");

    // GPU 面（格式=离屏 Rgba8Unorm）。
    let mut gpu: WorldModelsGpu = build_world_models_gpu(
        &device,
        &queue,
        war3::render::wgpu::TextureFormat::Rgba8Unorm,
        &scene,
    )
    .expect("世界模型 GPU 面");
    assert!(!gpu.draws.is_empty(), "绘制清单非空");
    // 子集承载（详查面用前 12 实例——全量 1411 的链路验收=entry e2e
    // PRESENTED world_instances）。
    let subset_n = gpu.draws.len().min(12);

    // 验证面显式相机（测试输入非行为声明）：瞄准首实例位置——场景承载
    // 相机为工程回退〔朝原点〕时远处实例在视锥外；世界相机域值合成未证
    // 〔E-0254 未决①/E-0268 R2′〕，本测试以显式 view_proj 验证
    // 「世界矩阵→像素」链路。
    let first = scene.draws().next().expect("可绘制实例非空");
    let [fx, fy, fz] = first.1.translation;
    let probe_cam = war3::render::model3d::SceneCamera {
        eye: [fx, fy - 1000.0, fz + 400.0],
        at: [fx, fy, fz],
        fov: 0.54,
        near: 1.0,
        far: 35000.0,
    };
    let probe_vp = war3::render::model3d::Model3dRenderer::view_proj_of(&probe_cam);

    let empty = DrawList {
        quads: vec![],
        textures: vec![],
        texture_flags: vec![],
        texture_modes: Vec::new(),
    };
    let empty_tex: Vec<war3::render::wgpu::Texture> = vec![];
    let mut f3d = Frame3d::new(
        &device,
        &queue,
        war3::render::wgpu::TextureFormat::Rgba8Unorm,
    );
    let (target, view) = gpu_target(&device);

    // Run A：子集实例帧 ×2（确定性双跑同哈希）。
    let mut run_a = |gpu: &mut WorldModelsGpu| -> (Vec<u8>, war3::render::frame3d::FrameOutcome) {
        let draws = gpu.draws[..subset_n].to_vec();
        gpu_read_frame(
            &mut f3d,
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::None,
                model: ModelSlot::Absent,
                world_models: Some(WorldModels {
                    renderers: &mut gpu.renderers[..],
                    draws: &draws[..],
                    view_proj: probe_vp,
                    anim_ms: Some(0.0),
                    particles: None,
                }),
                model_anim_ms: None,
                hud: &empty,
                hud_textures: &empty_tex,
                camera: None,
                splats: None,
            },
            None,
        )
    };
    let (a1, out_a) = run_a(&mut gpu);
    let (a2, _) = run_a(&mut gpu);
    assert_eq!(
        hex(&common::sha256(&a1)),
        hex(&common::sha256(&a2)),
        "双跑同哈希"
    );
    assert_eq!(
        out_a.world_model_instances as usize, subset_n,
        "实例计数入 FrameOutcome"
    );
    assert!(!out_a.model_drawn, "单模型槽缺席（实体驱动层承载）");

    // Run B：空世界层（差分基线——同帧结构零实例）。
    let (b, out_b) = gpu_read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: None,
            model_anim_ms: None,
            hud: &empty,
            hud_textures: &empty_tex,
            camera: None,
            splats: None,
        },
        None,
    );
    assert_eq!(out_b.world_model_instances, 0);
    assert_ne!(
        hex(&common::sha256(&a1)),
        hex(&common::sha256(&b)),
        "有/无实例层差分非零（世界矩阵到达像素）"
    );

    // Run C：首实例平移 +512（放置矩阵变化→帧字节变化=世界变换消费直证）。
    let mut moved = gpu.draws[..subset_n].to_vec();
    let w = &mut moved[0].world;
    w[12] += 512.0;
    let (c, _) = gpu_read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: Some(WorldModels {
                renderers: &mut gpu.renderers[..],
                draws: &moved[..],
                view_proj: probe_vp,
                anim_ms: Some(0.0),
                particles: None,
            }),
            model_anim_ms: None,
            hud: &empty,
            hud_textures: &empty_tex,
            camera: None,
            splats: None,
        },
        None,
    );
    assert_ne!(
        hex(&common::sha256(&a1)),
        hex(&common::sha256(&c)),
        "实例平移差分非零（placement→MVP→像素）"
    );

    // Same camera and animation sample, plus an instance well behind the
    // camera. Culling must keep identical output with fewer submitted draws.
    let mut candidates = gpu.draws[..subset_n].to_vec();
    let mut behind = candidates[0];
    behind.world[13] -= 100_000.0;
    candidates.push(behind);
    let (culled, cull_out) = gpu_read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: Some(WorldModels {
                renderers: &mut gpu.renderers,
                draws: &candidates,
                view_proj: probe_vp,
                anim_ms: Some(0.0),
                particles: None,
            }),
            model_anim_ms: None,
            hud: &empty,
            hud_textures: &empty_tex,
            camera: None,
            splats: None,
        },
        Some(&probe_vp),
    );
    assert_eq!(a1, culled);
    assert!(cull_out.world_model_instances > 0);
    assert!(cull_out.world_model_instances < candidates.len() as u32);
    drop(target);
}
