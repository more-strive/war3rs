//! 世界场景逐实例 owner 队色施加验收（R316 OWNERTEAM-W 消费刀；纯消费零新
//! 取证）。
//!
//! 证据锚：
//! - e0264 增补④（执行台 §2）：`FUN_6f324c90(slot)`＝slot≥0x10→族计数−1；
//!   槽记录缺→槽本身；否则 `[rec+0x264] mod 族计数`；消费链
//!   `FUN_6f31f0d0`→`FUN_6f339390(模型,idx,fallback)`＝TeamColor[idx]→槽1、
//!   TeamGlow[idx]→槽2；
//! - e0264 增补④ D6：「槽本身」支直落 div——结果＝`槽 mod 族计数`，族计数
//!   16 下同值；族计数 0＝div 零（#DE，不在建模集，显式断言拒绝）；
//! - E-0250 事实C / E-0253 §3：owner 玩家槽（CUnit+0x30；产品=槽 index）；
//! - 关系色域链（四域 1/2/12/0）＝运行期面沿留——装配时点无带存续
//!   （`unit_models`/`terrain_z` 装配期快照同口径）；
//! - 产品逐实例形＝绑定期按 owner 独立建网格（bind_with_owner 同口径：
//!   同模型不同 owner＝各自独立网格、批内混玩家各自带输入）。

mod common;

use std::io;
use std::num::NonZeroUsize;
use std::path::Path;

use war3::entity_store::DooFamilyBands;
use war3::objdb::{EffectChain, UnitObjDb};
use war3::render::entity_model_source::UnitModelTable;
use war3::render::team_colors::player_index::{team_color_index, ColorIndexEnv};
use war3::render::world_scene::{InstanceDomain, SceneInstance, TerrainZModel, WorldScene};
use war3::world_entities::EntityId;
use war3::world_state::{ScriptUnitFace, ScriptUnitsFace};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn corpus_ready() -> bool {
    Path::new(CORPUS).join("war3.mpq").exists()
}

/// 测试临时子目录（TEMP 根直写=code 5 拒绝——2026-12-10 环境令）。
fn tmp_dir() -> std::path::PathBuf {
    let d = std::env::temp_dir().join("war3_owner_team_e0264");
    std::fs::create_dir_all(&d).expect("临时子目录建立");
    d
}

fn chain_reader(chain: &mut EffectChain) -> impl FnMut(&str) -> io::Result<Vec<u8>> + '_ {
    move |p: &str| {
        chain
            .read_effective(p.as_bytes())
            .map(|h| h.bytes)
            .ok_or_else(|| io::Error::other(format!("档内 miss: {p}")))
    }
}

/// war3.mpq (2)BootyBay.w3m 提取到临时盘（会话装载输入；e0281 同法）。
fn booty_map_file() -> std::path::PathBuf {
    let src = Path::new(CORPUS).join("war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = tmp_dir().join("booty.w3m");
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// BootyBay 地形结构层（w3e → TerrainRenderData；地形 z 采样模型输入）。
fn booty_terrain_data() -> war3::render::terrain::TerrainRenderData {
    let src = Path::new(CORPUS).join("war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = tmp_dir().join("terrain.w3m");
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = war3::mapload::MapArchive::open(&tmp).expect("容器打开");
    let raw = map.read(b"war3map.w3e").expect("w3e 读取");
    let parsed = war3::mapload::parse_w3e_terrain(&raw).expect("w3e 解析");
    war3::render::terrain::TerrainRenderData::from_w3e(&parsed, raw.len()).expect("结构层校验")
}

/// 真链场景（Booty Bay prelude+全局默认面 12——与 game_client 装配同序：
/// from_prelude 先、set_team_input 后）。
fn booty_scene(chain: &mut EffectChain) -> WorldScene {
    let db = UnitObjDb::load(chain).expect("单位库装载");
    let families = DooFamilyBands::load(chain).expect("族带装载");
    let unit_table = UnitModelTable::from_band(db.unitui_band().expect("UnitUI 带"));
    let terrain_z = TerrainZModel::from_terrain_data(&booty_terrain_data());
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
    let scene = WorldScene::from_prelude(
        prelude,
        &war3::render::entity_model_source::DestructableModelTable::from_band(
            families.destructable_band(),
        ),
        &war3::render::entity_model_source::DoodadModelTable::from_band(families.doodad_band()),
        &unit_table,
        terrain_z,
        chain_reader(chain),
    );
    let mut scene = scene;
    scene.set_team_input(12);
    scene
}

// ---------------------------------------------------------------------------
// ① FUN_6f324c90 no-game 臂：槽恒等+越谱族计数−1（e0264 增补④/D6）
// ---------------------------------------------------------------------------

/// 实例查（实体锚；缺席=panic——测试防御）。
fn inst_of(scene: &WorldScene, entity: u32) -> &SceneInstance {
    scene
        .instances()
        .iter()
        .find(|i| i.entity == EntityId::new(entity))
        .unwrap_or_else(|| panic!("实体 {entity} 未入集"))
}

/// 实例模型下标。
fn model_of(scene: &WorldScene, entity: u32) -> usize {
    inst_of(scene, entity).model.unwrap()
}

#[test]
fn fun_6f324c90_no_game_arm_slot_identity() {
    let env = ColorIndexEnv {
        family_count: 16,
        teamcolor_panel_current: 0,
        domain_self: 0,
        domain_ally_of_local: 0,
        domain_slot_ge_c: 0,
        domain_other: 0,
        game: None,
    };
    // 槽记录缺→槽本身→mod 16（族计数 16 下同值——D6）。
    for slot in 0_u32..16 {
        assert_eq!(team_color_index(slot, &env), slot, "slot {slot} 恒等支");
    }
    // slot≥0x10→[0x6fbe6184]−1（6f324c93 jb 不取→族计数−1）。
    for slot in 16_u32..24 {
        assert_eq!(team_color_index(slot, &env), 15, "slot {slot} 越谱支");
    }
}

// ---------------------------------------------------------------------------
// ② 脚本单位逐实例面：owner 分网格/同 owner 共网格/越建模集回退全局
// ---------------------------------------------------------------------------

#[test]
fn script_units_per_owner_team_mesh_split_share_and_fallback() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    let mut scene = booty_scene(&mut chain);

    // 六 hfoo 同位（rec0）：owner 1/2 分网格；owner 7×2 共网格；owner 12
    // 中性被动；owner −1 越建模集→全局默认面（12）。
    let mk = |entity: u32, owner: i32| ScriptUnitFace {
        entity: EntityId::new(entity),
        handle: 0x100000 + entity as i32,
        obj_id: *b"hfoo",
        owner,
        team_color: None,
        x: -9088.0,
        y: -4160.0,
        face: 270.0,
    };
    let face = ScriptUnitsFace {
        units: vec![
            mk(9_100_001, 1),
            mk(9_100_002, 2),
            mk(9_100_003, 7),
            mk(9_100_004, 7),
            mk(9_100_005, 12),
            mk(9_100_006, -1),
        ]
        .into_boxed_slice(),
        ledger: 6,
    };
    let d = scene.update_script_units(&face, chain_reader(&mut chain));
    assert_eq!((d.added, d.moved, d.removed), (6, 0, 0));

    // 审计面：谱内 5 烘焙、越建模集 1。
    let audit = scene.audit();
    assert_eq!(audit.unit_team_baked, 5, "谱内逐实例烘焙计数");
    assert_eq!(audit.unit_team_unmodeled, 1, "越建模集审计计数");
    assert_eq!(audit.script_unit_domain, 6);

    // 逐实例队色下标（SceneInstance.team）——inst_of/model_of 见文件顶部自由函数。
    assert_eq!(inst_of(&scene, 9_100_001).team, Some(1));
    assert_eq!(inst_of(&scene, 9_100_002).team, Some(2));
    assert_eq!(inst_of(&scene, 9_100_003).team, Some(7));
    assert_eq!(
        inst_of(&scene, 9_100_005).team,
        Some(12),
        "12=中性被动声明形"
    );
    assert_eq!(
        inst_of(&scene, 9_100_006).team,
        None,
        "owner −1 越建模集→逐实例面 None"
    );
    for e in [9_100_001u32, 9_100_002, 9_100_003, 9_100_005, 9_100_006] {
        let inst = inst_of(&scene, e);
        assert_eq!(inst.domain, InstanceDomain::ScriptUnit);
        assert!(inst.model.is_some(), "实体 {e} 网格已装载");
    }

    // 分网格：同路径不同 owner=各自独立网格（键含队色下标——bind_with_owner
    // 同口径）；共网格：同 owner 两实例共享单网格；回退：越建模集网格=全局
    // 默认面网格（同键）。
    let m1 = model_of(&scene, 9_100_001);
    let m2 = model_of(&scene, 9_100_002);
    assert_ne!(m1, m2, "owner 1/2 分网格");
    assert_eq!(
        scene.models()[m1].path,
        scene.models()[m2].path,
        "分网格同路径（units\\human\\Footman\\Footman.mdx）"
    );
    assert_eq!(
        model_of(&scene, 9_100_003),
        model_of(&scene, 9_100_004),
        "同 owner 共网格"
    );
    assert_eq!(
        model_of(&scene, 9_100_006),
        model_of(&scene, 9_100_005),
        "越建模集回退全局默认面（键=全局 12）"
    );
    assert!(
        scene.models()[m1].path.contains("Footman"),
        "hfoo→Footman.mdx（E-0281 事实D）: {}",
        scene.models()[m1].path
    );
}
