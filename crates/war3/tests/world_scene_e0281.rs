//! 世界场景三族 file 域消费验收（E-0281 消费刀·2026-11-18 世界场景渲染
//! 纵深窗刀2；纯消费零新取证）。
//!
//! 真档锚（安装根语料；E-0281 事实D）：
//! - 装饰：LPrs（RiverRushes）numVar=4 → 数字形在档/裸形 MISS；LPlp
//!   （LillyPad）numVar=1 → 裸名在档/数字形 MISS（裸×数字互斥=拼名机制
//!   语料直证）；
//! - 单位：hfoo → `units\human\Footman\Footman.mdx`（105022B）；
//! - 地形 z：BootyBay rec0 位 (−9088,−4160) 采样=292.625（E-0249 ★
//!   同空间硬验收：doo rec0 f2=引擎 FUN_6f71f0c0(&f0,7) 重采样值，位级
//!   相等——flat+level 支口径）；
//! - 脚本单位全链：hfoo@rec0 位 → drawable+变换锚（z=292.625、朝向=
//!   270°×π/180）。

mod common;

use std::io;
use std::num::NonZeroUsize;
use std::path::Path;

use war3::entity_store::DooFamilyBands;
use war3::objdb::{EffectChain, UnitObjDb};
use war3::render::entity_model_source::{DoodadModelPath, DoodadModelTable, UnitModelTable};
use war3::render::world_scene::{InstanceDomain, TerrainZModel, WorldScene};
use war3::world_entities::EntityId;
use war3::world_state::{ScriptUnitFace, ScriptUnitsFace};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn corpus_ready() -> bool {
    Path::new(CORPUS).join("war3.mpq").exists()
}

fn chain_reader(chain: &mut EffectChain) -> impl FnMut(&str) -> io::Result<Vec<u8>> + '_ {
    move |p: &str| {
        chain
            .read_effective(p.as_bytes())
            .map(|h| h.bytes)
            .ok_or_else(|| io::Error::other(format!("档内 miss: {p}")))
    }
}

/// BootyBay 地形结构层（w3e → TerrainRenderData；装配口径=TerrainFace
/// 同链——本测只取结构层）。
fn booty_terrain_data() -> war3::render::terrain::TerrainRenderData {
    let src = Path::new(CORPUS).join("war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join("world_scene_e0281_terrain.w3m");
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = war3::mapload::MapArchive::open(&tmp).expect("容器打开");
    let raw = map.read(b"war3map.w3e").expect("w3e 读取");
    let parsed = war3::mapload::parse_w3e_terrain(&raw).expect("w3e 解析");
    war3::render::terrain::TerrainRenderData::from_w3e(&parsed, raw.len()).expect("结构层校验")
}

/// war3.mpq (2)BootyBay.w3m 提取到临时盘（会话装载输入）。
fn booty_map_file() -> std::path::PathBuf {
    let src = Path::new(CORPUS).join("war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join("world_scene_e0281_booty.w3m");
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

// ---------------------------------------------------------------------------
// ① 装饰域：数字形拼名真档锚（E-0281 事实C/D）
// ---------------------------------------------------------------------------

#[test]
fn doodad_variant_forms_corpus_anchors() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    let families = DooFamilyBands::load(&mut chain).expect("族带装载");
    let table = DoodadModelTable::from_band(families.doodad_band());

    // LPrs（numVar=4）：变体 2 → RiverRushes2.mdx 在档；裸形 MISS（互斥直证）。
    assert_eq!(
        table.resolve(b"LPrs", 2),
        DoodadModelPath::Resolved {
            mpq_path: "Doodads\\LordaeronSummer\\Plants\\RiverRushes\\RiverRushes2.mdx".into(),
            evidence: war3::render::entity_model_source::DOODAD_EVIDENCE,
        }
    );
    assert!(
        chain
            .read_effective(b"Doodads\\LordaeronSummer\\Plants\\RiverRushes\\RiverRushes2.mdx")
            .is_some(),
        "RiverRushes2.mdx 在档"
    );
    assert!(
        chain
            .read_effective(b"Doodads\\LordaeronSummer\\Plants\\RiverRushes\\RiverRushes.mdx")
            .is_none(),
        "RiverRushes.mdx 裸形 MISS（numVar>1 数字形互斥）"
    );
    // numVar=4 → 越域拒绝（variant 4）。
    assert_eq!(
        table.resolve(b"LPrs", 4),
        DoodadModelPath::VariantOutOfRange { variant: 4 }
    );

    // LPlp（numVar=1）：不拼数字 → 裸名在档；数字形 MISS。
    assert_eq!(
        table.resolve(b"LPlp", 0),
        DoodadModelPath::Resolved {
            mpq_path: "Doodads\\LordaeronSummer\\Plants\\LillyPad\\LillyPad.mdx".into(),
            evidence: war3::render::entity_model_source::DOODAD_EVIDENCE,
        }
    );
    assert!(
        chain
            .read_effective(b"Doodads\\LordaeronSummer\\Plants\\LillyPad\\LillyPad.mdx")
            .is_some(),
        "LillyPad.mdx 在档"
    );
    assert!(
        chain
            .read_effective(b"Doodads\\LordaeronSummer\\Plants\\LillyPad\\LillyPad0.mdx")
            .is_none(),
        "LillyPad0.mdx MISS（numVar=1 裸名互斥）"
    );
}

// ---------------------------------------------------------------------------
// ② 单位域：UnitUI e0 file+.mdx 真档锚（E-0281 事实B/D）
// ---------------------------------------------------------------------------

#[test]
fn unit_file_forms_corpus_anchors() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    let db = UnitObjDb::load(&mut chain).expect("单位库装载");
    let table = UnitModelTable::from_band(db.unitui_band().expect("UnitUI 带"));

    use war3::render::entity_model_source::UnitModelPath;
    let resolved = table.resolve(b"hfoo");
    assert!(matches!(
        &resolved,
        UnitModelPath::Resolved { mpq_path, .. }
            if mpq_path == "units\\human\\Footman\\Footman.mdx"
    ));
    let UnitModelPath::Resolved { mpq_path, .. } = resolved else {
        unreachable!()
    };
    let bytes = chain
        .read_effective(mpq_path.as_bytes())
        .expect("Footman.mdx 生效链在档")
        .bytes;
    assert_eq!(bytes.len(), 105022, "Footman.mdx 长度锚（E-0281 事实D）");
    // fileVerFlags 值域 {0:817, 2:19}——bit31 零样本（覆盖支语料死码）。
    assert!(!matches!(
        table.resolve(b"hfoo"),
        UnitModelPath::FileVerFlagsVariant { .. }
    ));
}

// ---------------------------------------------------------------------------
// ③ 地形 z 采样：rec0 同空间硬验收（E-0249 ★→E-0281 消费）
// ---------------------------------------------------------------------------

#[test]
fn terrain_z_rec0_bitexact_anchor() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let data = booty_terrain_data();
    let z = TerrainZModel::from_terrain_data(&data).expect("地形 z 模型物化");
    // E-0249 ★：rec0 (variant=4, flags&4=0) 引擎装载期重采样值=292.625
    // （doo f2 位级相等——四角 [291.5, 290.0, 293.75, 318.5]、fx=0/fy=0.5）。
    let sampled = z.sample(-9088.0, -4160.0).expect("rec0 位采样在域");
    assert_eq!(sampled, 292.625, "rec0 z 采样位级锚（flat+level 支）");
    // 边界：地图外侧（cell<0）=None（引擎越界报错支）。
    assert!(z.sample(-13000.0, -7000.0).is_none(), "越域 None");
}

// ---------------------------------------------------------------------------
// ④ 脚本单位全链：单位表+地形 z → drawable+变换锚（U-ER-1 单位半区闭合）
// ---------------------------------------------------------------------------

#[test]
fn script_unit_full_flow_with_terrain_z() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    let db = UnitObjDb::load(&mut chain).expect("单位库装载");
    let families = DooFamilyBands::load(&mut chain).expect("族带装载");
    let unit_table = UnitModelTable::from_band(db.unitui_band().expect("UnitUI 带"));
    let terrain_z = TerrainZModel::from_terrain_data(&booty_terrain_data());

    // 真链 prelude 装配（单位快照+地形 z 注入 from_prelude——与 game_client
    // 装配同形）。
    use war3::world_entry::WorldEntryChain;
    let session = war3::game_session::LoadSession::new(
        &booty_map_file(),
        war3::game_session::LoadPolicy::default(),
    )
    .run();
    let session = match session {
        war3::game_session::StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    };
    let mut entry = WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
    let prelude = entry.assemble_prelude(&db, &families);
    let mut scene = WorldScene::from_prelude(
        prelude,
        &war3::render::entity_model_source::DestructableModelTable::from_band(
            families.destructable_band(),
        ),
        &DoodadModelTable::from_band(families.doodad_band()),
        &unit_table,
        terrain_z,
        chain_reader(&mut chain),
    );

    // hfoo@rec0 位、朝向 270°（度域——E-0253 U-D3）。
    let face = ScriptUnitsFace {
        units: vec![ScriptUnitFace {
            entity: EntityId::new(9_000_001),
            handle: 0x100007,
            obj_id: *b"hfoo",
            owner: 0,
            team_color: None,
            x: -9088.0,
            y: -4160.0,
            face: 270.0,
        }]
        .into_boxed_slice(),
        ledger: 1,
    };
    let before = scene.stats();
    let d = scene.update_script_units(&face, chain_reader(&mut chain));
    assert_eq!((d.added, d.moved, d.removed), (1, 0, 0));
    let stats = scene.stats();
    assert_eq!(stats.instances, before.instances + 1, "脚本单位入集");
    assert_eq!(
        stats.drawable,
        before.drawable + 1,
        "脚本单位可绘制（U-ER-1 单位半区闭合）"
    );
    let inst = scene
        .instances()
        .iter()
        .find(|i| i.domain == InstanceDomain::ScriptUnit)
        .expect("脚本单位实例");
    let model = &scene.models()[inst.model.expect("单位模型键已解析")];
    assert_eq!(model.path, "units\\human\\Footman\\Footman.mdx");
    assert!(model.face.is_some(), "单位模型装载成功");
    let t = inst.transform.as_ref().expect("单位变换（地形 z）");
    assert_eq!(t.translation, [-9088.0, -4160.0, 292.625], "单位放置锚");
    // 度域朝向×π/180（E-0229 事实E-2 整值支；DAT_6fb6a714=0x3c8efa35）。
    assert_eq!(t.rotation_z, 270.0f32 * 0.017_453_292f32);
    assert_eq!(t.scale, [1.0, 1.0, 1.0]);
    assert_eq!(scene.audit().unit_no_terrain_z, 0);
}
