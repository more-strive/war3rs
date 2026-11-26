//! 契约 2（CliffWaterNibbleRebuild）落码验收（w44②·E-0300 增补六 O 节；
//! 零新 REA job）。
//!
//! 证据契约=`crates/war3/src/render/terrain_cliff_types.rs` 模块文档（逐体
//! asm 对应表）；预期值=探针 `evidence/parsers/e0300-w45-rebuild-probe.py`
//! 机械生成（`evidence/summaries/e0300-w45-rebuild-probe.txt` 双跑 ALL-MATCH，
//! 输出 sha256=684d1f26…679ecec——本套件钉值逐行转录，不手算）。
//!
//! 1. CliffTypes 语料（War3x 胜出 36 行/12 列）：列映射钉值（CLdi
//!    ground=Ldrt/upper 无；COrd ground=Oaby/upper=Osmb——增补六 N 终裁
//!    「+0x1c=groundTile、+0x20=upperTile」）+组合路径
//!    `texDir\texFile.blp`+ref 行解析（三图 ref_ids 全解析+错误面）；
//! 2. 合成重建：水支双槽（层==min→ground 槽、否则 upper 槽）/未分类 0xe0/
//!    bit3 支/NOTH→0xf0/find-or-insert 增长/`refs=[]` 声明输入形；
//! 3. 三图重建钉值：byte8 高 nibble 直方图+表零增长+首 8 事件角（探针钉值）。

mod common;

use std::path::Path;

use war3::mapload::parse_w3e_terrain;
use war3::render::terrain_cliff_types::{
    rebuild_corner_nibbles, CliffTypesError, CliffTypesRow, CliffTypesTable, CLIFF_TYPES_SLK_PATH,
    FN_CLIFF_VARIANT, FN_COMBO_PATH, FN_REBUILD, FN_SLK_FIELD, FN_WATER_TILE, NOTCH,
};
use war3::render::terrain_geoset_source::corner_grid_from_w3e;
use war3::render::terrain_normal::CornerRecordLoad;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn corpus_ready() -> bool {
    Path::new(CORPUS).join("war3.mpq").exists()
}

fn asset_flow() -> Option<war3::assetflow::AssetFlow> {
    let paths = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
        .iter()
        .map(|n| Path::new(CORPUS).join(n))
        .collect::<Vec<_>>();
    war3::assetflow::AssetFlow::open(&paths).ok()
}

fn read_effective(name: &str) -> Option<Vec<u8>> {
    let mut flow = asset_flow()?;
    flow.read_asset(name).ok()
}

/// 地址/常量锚（FUN_6f741980 链）。
#[test]
fn anchors() {
    assert_eq!(FN_REBUILD, 0x6f741980);
    assert_eq!(FN_SLK_FIELD, 0x6f6c8280);
    assert_eq!(FN_COMBO_PATH, 0x6f6c8430);
    assert_eq!(FN_CLIFF_VARIANT, 0x6f726c70);
    assert_eq!(FN_WATER_TILE, 0x6f725350);
    assert_eq!(NOTCH, *b"NOTH");
    assert_eq!(CLIFF_TYPES_SLK_PATH, "TerrainArt\\CliffTypes.slk");
}

/// CliffTypes 语料解析（12 列契约+列映射钉值——增补六 N/O 终裁）。
#[test]
fn cliff_types_corpus_parse() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let Some(cslk) = read_effective(CLIFF_TYPES_SLK_PATH) else {
        eprintln!("skip-with-reason: CliffTypes.slk 缺席");
        return;
    };
    let table = CliffTypesTable::parse(&cslk).expect("解析");
    // 探针钉值：War3x 胜出 36 行。
    assert_eq!(table.len(), 36, "行数（War3x 胜出档）");
    let cldi = table.row(b"CLdi").expect("CLdi 行");
    assert_eq!(cldi.ground_tile, Some(*b"Ldrt"), "CLdi +0x1c=groundTile");
    assert_eq!(cldi.upper_tile, None, "CLdi +0x20=upperTile 空（`_`）");
    assert_eq!(
        cldi.combo_path, "ReplaceableTextures\\Cliff\\Cliff0.blp",
        "CLdi 组合路径=texDir\\texFile.blp（c2 档=Cliff0）"
    );
    assert_eq!(cldi.cliff_model_dir, "Cliffs");
    assert_eq!(cldi.ramp_model_dir, "CliffTrans");
    assert_eq!(cldi.cliff_class, "c2");
    assert_eq!(cldi.old_id, 0);
    let cord = table.row(b"COrd").expect("COrd 行");
    assert_eq!(cord.ground_tile, Some(*b"Oaby"));
    assert_eq!(
        cord.upper_tile,
        Some(*b"Osmb"),
        "COrd 唯一 upperTile 有值行"
    );
    // 语料：upperTile 35 行无值（空/`_`）+1 行有值。
    let upper_some = table
        .rows()
        .iter()
        .filter(|r| r.upper_tile.is_some())
        .count();
    assert_eq!(upper_some, 1, "upperTile 有值行数（探针：唯 COrd）");
    // 槽回落（FUN_6f6c8280 col=0 支）：upper 空→ground。
    assert_eq!(cldi.slot_fourcc(false), Some(*b"Ldrt"));
    assert_eq!(cldi.slot_fourcc(true), Some(*b"Ldrt"));
    assert_eq!(cord.slot_fourcc(false), Some(*b"Osmb"));
}

/// ref 行解析（w3e ref_ids→行序；错误面=悬空 id 结构化拒）。
#[test]
fn ref_rows_resolution_and_error() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let Some(cslk) = read_effective(CLIFF_TYPES_SLK_PATH) else {
        eprintln!("skip-with-reason: CliffTypes.slk 缺席");
        return;
    };
    let table = CliffTypesTable::parse(&cslk).expect("解析");
    let refs = table
        .ref_rows(&[*b"CLdi", *b"CLgr"])
        .expect("BootyBay ref 行");
    assert_eq!(
        refs.iter().map(|r| r.cliff_id).collect::<Vec<_>>(),
        vec![*b"CLdi", *b"CLgr"]
    );
    let err = table.ref_rows(&[*b"CLdi", *b"ZZzz"]).unwrap_err();
    assert_eq!(err, CliffTypesError::RefRowMissing(*b"ZZzz"));
}

/// 合成角记录（3×3/4×4 小网格；rec0/rec1 不入重建读域）。
fn rec(byte10: u8, flags12: u16) -> CornerRecordLoad {
    CornerRecordLoad {
        rec0: 0,
        rec1: 0,
        byte8: 0,
        byte9: 0,
        byte10,
        flags12,
    }
}

/// 水支双槽+未分类 0xe0（合成 A：3×3 角、无 cliff 旗——cell 全 A/B 字符）。
#[test]
fn synthetic_water_dual_slot() {
    // 行 0 层 0/tile0；行 1 起 (1,1)(2,1) 层 1/tile1、行 2 全层 1/tile1。
    let b10 = [[0x00, 0x00, 0x00], [0x00, 0x11, 0x11], [0x11, 0x11, 0x11]];
    let records: Vec<CornerRecordLoad> = b10.iter().flatten().map(|&v| rec(v, 0)).collect();
    let ground = *b"Gd00";
    let upper = *b"Gd01";
    let row = CliffTypesRow {
        cliff_id: *b"Tst0",
        ground_tile: Some(ground),
        upper_tile: Some(upper),
        combo_path: String::new(),
        cliff_model_dir: String::new(),
        ramp_model_dir: String::new(),
        cliff_class: String::new(),
        old_id: 0,
    };
    let refs = [&row];
    let mut table = vec![*b"Gd00", *b"Gd01"];
    let mut tile_bytes = [0x02u8; 9];
    rebuild_corner_nibbles(&records, 3, 3, 15, &refs, &mut tile_bytes, &mut table);
    // 槽判据：本角层==cell 四角层 min→ground 槽（idx 0）否则 upper 槽（idx 1）。
    let expect: [[u8; 3]; 3] = [[0x02, 0x02, 0x02], [0x02, 0x12, 0x12], [0x12, 0x12, 0xe2]];
    assert_eq!(
        tile_bytes.chunks(3).collect::<Vec<_>>(),
        expect.iter().map(|r| &r[..]).collect::<Vec<_>>(),
        "水支双槽+未分类（(2,2) 无邻 cell 分类→0xe0）"
    );
    assert_eq!(table.len(), 2, "表零增长（两 fourCC 均在表）");
    // upper 回落（FUN_6f6c8280 col=0 空→col=1）：upper=None 行双槽同值。
    let row_fb = CliffTypesRow {
        upper_tile: None,
        ..row.clone()
    };
    let mut tile_bytes2 = [0x02u8; 9];
    rebuild_corner_nibbles(&records, 3, 3, 15, &[&row_fb], &mut tile_bytes2, &mut table);
    assert_eq!(tile_bytes2[4], 0x02, "upper 回落 ground（(1,1)）");
    // refs=[]：全角 0xe0|低（声明输入形）。
    let mut tile_bytes3 = [0x02u8; 9];
    rebuild_corner_nibbles(&records, 3, 3, 15, &[], &mut tile_bytes3, &mut table);
    assert!(tile_bytes3.iter().all(|&b| b == 0xe2), "refs=[] 全 0xe0|低");
}

/// bit3 支+NOTH→0xf0+find-or-insert 增长（合成 B：4×4 角、全层 0 无水/cliff）。
#[test]
fn synthetic_gate3_notch_insert() {
    let mut b10 = [[0x00u8; 4]; 4];
    b10[0][3] = 0x10; // (3,0)：tile 1（层 0——不造水格）。
    let mut records: Vec<CornerRecordLoad> = b10.iter().flatten().map(|&v| rec(v, 0)).collect();
    // bit3 on cell (2,0)/(2,2) 角 0（+0xc bit3=0x8——装载态不可达支的转录形）。
    records[0 * 4 + 2].flags12 |= 0x8;
    records[2 * 4 + 2].flags12 |= 0x8;
    let row_notch = CliffTypesRow {
        cliff_id: *b"TstN",
        ground_tile: Some(NOTCH),
        upper_tile: None,
        combo_path: String::new(),
        cliff_model_dir: String::new(),
        ramp_model_dir: String::new(),
        cliff_class: String::new(),
        old_id: 0,
    };
    let row_insert = CliffTypesRow {
        cliff_id: *b"TstI",
        ground_tile: Some(*b"Nw01"),
        upper_tile: None,
        combo_path: String::new(),
        cliff_model_dir: String::new(),
        ramp_model_dir: String::new(),
        cliff_class: String::new(),
        old_id: 1,
    };
    let refs = [&row_notch, &row_insert];
    let mut table = vec![*b"Gd00", *b"Gd11"];
    let mut tile_bytes = [0x03u8; 16];
    rebuild_corner_nibbles(&records, 4, 4, 15, &refs, &mut tile_bytes, &mut table);
    // gate3 角={(2,0),(3,0),(2,1),(3,1),(2,2),(3,2),(2,3),(3,3)}：值=本角
    // byte10>>4（(3,0)=1→row_insert；余 0→NOTH）；其余 8 角=0xe0。
    for y in 0..4 {
        for x in 0..4 {
            let i = y * 4 + x;
            let expect = match (x, y) {
                (3, 0) => 0x23,         // insert idx=2（表外 fourCC append）
                (2..=3, 0..=3) => 0xf3, // NOTH→|0xf0
                _ => 0xe3,
            };
            assert_eq!(tile_bytes[i], expect, "corner ({x},{y})");
        }
    }
    assert_eq!(
        table,
        vec![*b"Gd00", *b"Gd11", *b"Nw01"],
        "find-or-insert 增长"
    );
}

/// 三图重建钉值（探针 e0300-w45-rebuild-probe：高 nibble 直方图+首 8 事件角）。
#[test]
fn three_maps_rebuild_pins() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let Some(mut flow) = asset_flow() else {
        eprintln!("skip-with-reason: AssetFlow 开档失败");
        return;
    };
    let Some(cslk) = flow.read_asset(CLIFF_TYPES_SLK_PATH).ok() else {
        eprintln!("skip-with-reason: CliffTypes.slk 读取失败");
        return;
    };
    let cliff_types = CliffTypesTable::parse(&cslk).expect("CliffTypes 解析");
    let tslk = flow
        .read_asset(war3::render::terrain_art::TERRAIN_SLK_PATH)
        .expect("Terrain.slk");
    // (name, 高 nibble 直方图 [(nibble, count)], 首 8 事件角 (x, y, nibble)——
    // 探针事件序（x 外环 y 内环）首 8，按 (x,y) 定位（idx=y×w+x）。
    let pins: &[(&str, &[(u8, usize)], &[(u32, u32, u8)])] = &[
        (
            "(2)BootyBay.w3m",
            &[(4, 4265), (14, 14456)],
            &[
                (0, 37, 4),
                (0, 38, 4),
                (0, 39, 4),
                (1, 37, 4),
                (1, 38, 4),
                (1, 39, 4),
                (2, 37, 4),
                (2, 38, 4),
            ],
        ),
        (
            "(12)IceCrown.w3m",
            &[(0, 181), (5, 4179), (14, 32889)],
            &[
                (3, 82, 5),
                (3, 83, 5),
                (3, 84, 5),
                (4, 75, 5),
                (4, 76, 5),
                (4, 77, 5),
                (4, 78, 5),
                (4, 79, 5),
            ],
        ),
        (
            "(3)Forestwalk.w3m",
            &[(2, 25), (14, 25896)],
            &[
                (83, 159, 2),
                (83, 160, 2),
                (84, 159, 2),
                (84, 160, 2),
                (85, 159, 2),
                (85, 160, 2),
                (86, 159, 2),
                (86, 160, 2),
            ],
        ),
    ];
    for (name, hist, first8) in pins {
        let src = Path::new(CORPUS).join("war3.mpq");
        let mut archive = war3::mpq::Archive::open(&src).expect("MPQ 开档");
        let crypt = war3::mpq::CryptTable::new();
        let blob = archive
            .read_file(&crypt, name.as_bytes())
            .expect("地图读取");
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let safe = name.replace(['(', ')'], "_");
        let tmp = std::env::temp_dir().join(format!("w45_{seq}_{safe}.w3m"));
        std::fs::write(&tmp, &blob).expect("地图落盘");
        let mut map = war3::mapload::MapArchive::open(&tmp).expect("容器开档");
        let raw = map.read(b"war3map.w3e").expect("w3e 读取");
        let parsed = parse_w3e_terrain(&raw).expect("w3e 解析");
        let _ = std::fs::remove_file(&tmp);
        let Some((a, b)) = parsed.tail10 else {
            panic!("v11 原点")
        };
        let origin = (f32::from_bits(a), f32::from_bits(b));
        let refs = cliff_types.ref_rows(&parsed.ref_ids).expect("ref 行");
        let mut table = war3::render::terrain_geoset_source::tile_table_ids(
            parsed.tileset_flag,
            parsed.tileset_letter,
            &parsed.tileset_ids,
            &tslk,
        )
        .expect("tile 表");
        let before = table.len();
        let grid = corner_grid_from_w3e(
            parsed.width,
            parsed.height,
            origin,
            parsed.tileset_ids.len(),
            &parsed.tiles,
            15,
            &refs,
            &mut table,
        )
        .expect("装配面");
        let mut got: std::collections::BTreeMap<u8, usize> = Default::default();
        for &t in &grid.tile_byte {
            *got.entry(t >> 4).or_default() += 1;
        }
        let want: std::collections::BTreeMap<u8, usize> = hist.iter().copied().collect();
        assert_eq!(got, want, "{name} 高 nibble 直方图（探针钉值）");
        assert_eq!(table.len(), before, "{name} tile 表零增长（探针钉值）");
        // 首 8 事件角（探针事件序首 8 的 (x,y) 定位钉值）+非 0xe 角计数。
        let non_default: usize = grid.tile_byte.iter().filter(|t| **t >> 4 != 14).count();
        assert_eq!(
            non_default,
            hist.iter()
                .filter(|(n, _)| *n != 14)
                .map(|(_, c)| c)
                .sum::<usize>(),
            "{name} 非 0xe 角计数"
        );
        for &(x, y, nib) in *first8 {
            let idx = y as usize * grid.cols as usize + x as usize;
            assert_eq!(
                grid.tile_byte[idx] >> 4,
                nib,
                "{name} 重建角 ({x},{y})（探针事件首 8）"
            );
        }
    }
}
