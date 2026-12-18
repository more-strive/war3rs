//! 地图包覆盖档并入（真图标勘正）＋命令格点击→购买订单接线套件
//! （DOTA-CMDBAR3-W 沿留⑤勘正＋沿留②接线·R532，2026-12-18。零 REA job、
//! 零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! # 证据契约
//!
//! - **权威面（语料·本窗真档读数）**：DotA 地图包自嵌全量数据档
//!   `Units\{Campaign,Human,Orc,Undead,NightElf,Neutral}UnitFunc.txt`
//!   （53,399/107,012/18,665/26,733/38,361/40,471B；Neutral 40,471B＝
//!   E-0323 摘要 MEMBERS L15 钉值核符）。十二售出 id（E-0323 摘要 L130
//!   n008 逐字）的 `Art=` 分落包内 Campaign/Human/NightElf/Neutral 覆盖档
//!   且**覆写安装根链值**（Hmbr=BTNAvatar≠安装链 BTNHeroMountainKing/
//!   Hblm=BTNHeroArchMage≠BTNHeroBloodElfPrince〔R530 四键钉值之一〕/
//!   Emoo=BTNDryad≠BTNPriestessOfTheMoon；自定义 id H004/H00A/H00S/N01A
//!   仅包内 Campaign 档有节）——R530 合并链只并入包内 Neutral 一档＝八 id
//!   图标错/落兜底＝本刀并入包内六档勘正。n0GJ 八项（摘要 L131 逐字）
//!   同链钉值。
//! - **解析器**＝`war3::objtxt`（R528 单一源）；装载序＝安装根六种族带
//!   （R530 形·EffectChain 生效链）→包内六档后表覆写（包内顺序显式声明＝
//!   id 跨档无交集语料下序不敏感；真值序＝沿留④）。
//! - **取价**＝`unit_cost_from_table`（`Goldcost`/`Lumbercost` 读侧；二十
//!   id 两键全缺席＝(0,0) 语料承载；引擎取价体 `FUN_6f3e54f0` 数据源未证
//!   ＝沿留）。
//! - **购买包装**＝`WorldEntryChain::purchase_for_entity`（链级薄包装→
//!   `TickExecDomain::execute_purchase` 站序域＝DOTA-PURCHASE-W 既有；域级
//!   行为归 `dota_purchase` 套件，本套件不重跑）。
//! - **HUD 面**＝`command_cell_quads`（R530 per-cell 下标矢量形）＋
//!   `command_button_at`（E-0333 ctor 几何单源）；BootyBay 显式快照
//!   fixture＝`hud_selection_state_e0333` 同源。
//!
//! # 验收输入/预期
//!
//! 语料门（真档缺席＝skip 如实）；HUD 面全环境跑（BootyBay 基准语料）。

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::mapload::MapArchive;
use war3::objdb::EffectChain;
use war3::objtxt::{parse_txt_object_table, TxtObjectTable};
use war3::world_entities::EntityId;
use war3::world_entry::{unit_cost_from_table, WorldEntryChain};
use war3::world_state::{ScriptUnitFace, ScriptUnitsFace};

const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);
const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 包内六档名（world_build 地图包并入块同序：Campaign→Human→Orc→Undead→
/// NightElf→Neutral 尾）。
const MAP_UNIT_FUNC_FILES: [&str; 6] = [
    "Units\\CampaignUnitFunc.txt",
    "Units\\HumanUnitFunc.txt",
    "Units\\OrcUnitFunc.txt",
    "Units\\UndeadUnitFunc.txt",
    "Units\\NightElfUnitFunc.txt",
    "Units\\NeutralUnitFunc.txt",
];

/// 包内六档字节数真档钉值（本窗真档读数；Neutral＝E-0323 MEMBERS L15 核符）。
const MAP_FILE_SIZES: [usize; 6] = [
    53_399,  // Campaign
    107_012, // Human
    18_665,  // Orc
    26_733,  // Undead
    38_361,  // NightElf
    40_471,  // Neutral（E-0323 MEMBERS L15）
];

/// n008 售表 12 项（E-0323 摘要 L130 逐字）→ 合并表终值 `Art` 逐字（包内
/// 覆盖档真值＝安装根链覆写后终值）。
const N008_ART_EXPECTED: [(&str, &str); 12] = [
    ("Hmbr", "ReplaceableTextures\\CommandButtons\\BTNAvatar.blp"),
    ("Hjai", "ReplaceableTextures\\CommandButtons\\BTNJaina.blp"),
    (
        "H004",
        "ReplaceableTextures\\CommandButtons\\BTNSorceress.blp",
    ),
    (
        "Hblm",
        "ReplaceableTextures\\CommandButtons\\BTNHeroArchMage.blp",
    ),
    (
        "N00B",
        "ReplaceableTextures\\CommandButtons\\BTNFaerieDragon.blp",
    ),
    (
        "N0EG",
        "ReplaceableTextures\\CommandButtons\\BTNSylvanusWindrunner.blp",
    ),
    (
        "H00A",
        "ReplaceableTextures\\CommandButtons\\BTNHeroFarseer.blp",
    ),
    ("Emoo", "ReplaceableTextures\\CommandButtons\\BTNDryad.blp"),
    ("Emns", "ReplaceableTextures\\CommandButtons\\BTNFurion.blp"),
    ("H00S", "ReplaceableTextures\\CommandButtons\\BTNStorm.blp"),
    (
        "N01A",
        "ReplaceableTextures\\CommandButtons\\BTNSpellBreaker.blp",
    ),
    ("E02J", "ReplaceableTextures\\CommandButtons\\BTNThrall.blp"),
];

/// n0GJ 售表 8 项（E-0323 摘要 L131 逐字）→ 合并表终值 `Art` 逐字。
const N0GJ_ART_EXPECTED: [(&str, &str); 8] = [
    (
        "Ntin",
        "ReplaceableTextures\\CommandButtons\\BTNHeroTinker.blp",
    ),
    (
        "H00K",
        "ReplaceableTextures\\CommandButtons\\BTNGoblinSapper.blp",
    ),
    (
        "Hmkg",
        "ReplaceableTextures\\CommandButtons\\BTNOgreMagi.blp",
    ),
    (
        "E00P",
        "ReplaceableTextures\\CommandButtons\\BTNChimaera.blp",
    ),
    (
        "Orkn",
        "ReplaceableTextures\\CommandButtons\\BTNShadowHunter.blp",
    ),
    ("E02X", "ReplaceableTextures\\CommandButtons\\BTNMedivh.blp"),
    (
        "H0DO",
        "ReplaceableTextures\\CommandButtons\\BTNDragonHawk.blp",
    ),
    ("N0MD", "ReplaceableTextures\\CommandButtons\\BTNPriest.blp"),
];

fn corpus_missing() -> Option<String> {
    if !Path::new(DOTA).is_file() {
        return Some(DOTA.to_string());
    }
    if !Path::new(CORPUS).join("war3.mpq").is_file() {
        return Some(CORPUS.to_string());
    }
    None
}

/// world_build::launch_world 装载链同源重组：安装根六种族带（EffectChain
/// 生效链）→包内六档后表覆写。
fn merged_world_table() -> TxtObjectTable {
    let mut table = TxtObjectTable::new();
    let mut chain_eff = EffectChain::open(Path::new(CORPUS)).ok();
    for name in [
        "Units\\CustomUnitFunc.txt",
        "Units\\HumanUnitFunc.txt",
        "Units\\OrcUnitFunc.txt",
        "Units\\NightElfUnitFunc.txt",
        "Units\\UndeadUnitFunc.txt",
        "Units\\NeutralUnitFunc.txt",
    ] {
        let Some(hit) = chain_eff
            .as_mut()
            .and_then(|c| c.read_effective(name.as_bytes()))
        else {
            continue;
        };
        if let Ok(t) = parse_txt_object_table(&hit.bytes) {
            table.merge(t);
        }
    }
    let mut arc = MapArchive::open(Path::new(DOTA)).expect("DotA 包打开失败");
    for (i, name) in MAP_UNIT_FUNC_FILES.iter().enumerate() {
        let bytes = arc
            .read(name.as_bytes())
            .unwrap_or_else(|e| panic!("{name} 读失败：{e:?}"));
        assert_eq!(bytes.len(), MAP_FILE_SIZES[i], "{name} 字节数钉值");
        let t = parse_txt_object_table(&bytes)
            .unwrap_or_else(|e| panic!("{name} 解析失败 line={} what={}", e.line, e.what));
        table.merge(t);
    }
    table
}

/// ①包内六档在场＋字节数钉值。
#[test]
fn map_six_unit_func_files_present_with_pinned_sizes() {
    if let Some(missing) = corpus_missing() {
        println!("SKIP 语料缺席：{missing}");
        return;
    }
    let mut arc = MapArchive::open(Path::new(DOTA)).expect("DotA 包打开失败");
    for (i, name) in MAP_UNIT_FUNC_FILES.iter().enumerate() {
        let bytes = arc
            .read(name.as_bytes())
            .unwrap_or_else(|e| panic!("{name} 读失败：{e:?}"));
        assert_eq!(bytes.len(), MAP_FILE_SIZES[i], "{name} 字节数钉值");
    }
}

/// ②合并表（安装带→包内六档覆写）Art 终值＝20 项逐字——含三条覆写胜出钉
/// （Hmbr/Hblm/Emoo ≠ R530 安装链值）＋四自定义 id（仅包内 Campaign 档有
/// 节）＋Goldcost/Lumbercost 全缺席＝(0,0) 承载。
#[test]
fn merged_table_pins_twenty_art_values_with_map_overrides() {
    if let Some(missing) = corpus_missing() {
        println!("SKIP 语料缺席：{missing}");
        return;
    }
    let table = merged_world_table();
    for (id, art) in N008_ART_EXPECTED.iter().chain(N0GJ_ART_EXPECTED.iter()) {
        assert_eq!(table.art(id), Some(*art), "{id} Art 终值逐字");
        assert_eq!(table.get(id, "Goldcost"), None, "{id} Goldcost 缺席");
        assert_eq!(table.get(id, "Lumbercost"), None, "{id} Lumbercost 缺席");
        assert_eq!(unit_cost_from_table(Some(&table), id), (0, 0), "{id} 取价");
    }
    // 表缺席＝(0,0) 同承载（纯核边界）。
    assert_eq!(unit_cost_from_table(None, "Hmbr"), (0, 0));
}

// ── HUD 面（BootyBay 显式快照 fixture＝hud_selection_state_e0333 同源） ──

fn booty_path(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("cmdbar_sell_art_r532_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

fn loaded_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

fn mk_chain(tag: &str) -> WorldEntryChain {
    WorldEntryChain::new(loaded_session(tag), NonZeroUsize::new(2).unwrap(), 1)
}

fn bind_hud(chain: &WorldEntryChain) -> HudRuntime {
    match HudRuntime::bind(chain.session(), HudAssetContext::new(CORPUS)) {
        Ok(rt) => rt,
        Err(e) => panic!("HUD 绑定失败：{e}"),
    }
}

fn script_unit(entity: u32, handle: i32, obj_id: &[u8; 4]) -> ScriptUnitFace {
    ScriptUnitFace {
        entity: EntityId::new(entity),
        handle,
        obj_id: *obj_id,
        owner: 0,
        team_color: None,
        x: 100.0,
        y: 200.0,
        face: 0.0,
    }
}

fn selection_snapshot(
    base: &war3::world_state::WorldStateSnapshot,
    units: Vec<ScriptUnitFace>,
    selection: Vec<EntityId>,
) -> war3::world_state::WorldStateSnapshot {
    let mut snap = base.clone();
    snap.selection = selection;
    snap.selection_from_script = true;
    snap.script_units = ScriptUnitsFace {
        units: units.into_boxed_slice(),
        ledger: 2,
    };
    snap
}

/// ③per-cell quad＝绑定格序下标矢量（R530 形）；长度失配＝空矢量如实；
/// 命中矩形右/下边界归邻格（E-0333 ctor 几何单源）。
#[test]
fn per_cell_quads_and_hit_boundaries() {
    let chain = mk_chain("cells");
    let mut rt = bind_hud(&chain);
    let base = chain.world_state();
    assert!(base.hud.phase.is_in_game());
    let tavern = script_unit(20, 0x10_0002, b"n008");
    let snap = selection_snapshot(&base, vec![tavern], vec![tavern.entity]);
    rt.apply_world(&snap, None);

    // 绑定 0/2/5 三格（record=fourCC 值形＝购买订单 id 承载）。
    let bound: Vec<(usize, u32)> = [
        (0usize, u32::from_be_bytes(*b"Hmbr")),
        (2, u32::from_be_bytes(*b"H004")),
        (5, u32::from_be_bytes(*b"N0EG")),
    ]
    .into_iter()
    .collect();
    assert_eq!(rt.bind_command_cells(&bound), 3);

    // per-cell 下标矢量（Some 格序＝格 0/2/5）：7/9/兜底 3。
    let quads = rt.command_cell_quads(&[7, 9, 3]);
    assert_eq!(quads.len(), 3, "绑定三格＝三 quad（Some 格序 0/2/5）");
    assert_eq!(quads[0].texture, 7);
    assert_eq!(quads[1].texture, 9);
    assert_eq!(quads[2].texture, 3);

    // 长度失配＝空矢量如实（R530 契约）。
    assert!(rt.command_cell_quads(&[7]).is_empty());
    assert!(rt.command_cell_quads(&[7, 9, 3, 4]).is_empty());

    // 命中：格 5 矩形内部＝Some(5)；右/下边界归邻格（不归本格）。
    let rects =
        war3::game_hud::selection::command_cell_rects(war3::game_hud::selection::command_bar_rect(
            rt.asset_context().width as f32,
            rt.asset_context().height as f32,
        ));
    let [x0, y0, x1, y1] = rects[5];
    let mid = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
    assert_eq!(rt.command_button_at(mid), Some(5));
    assert_eq!(rt.command_button_at([x1, y0]), None, "右边界归邻格");
    assert_eq!(rt.command_button_at([x0, y1]), None, "下边界归下一行");
}
