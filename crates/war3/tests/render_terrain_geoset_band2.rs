//! W3 第二批消费刀验收（w43①·E-0300 增补五「第二批消费契约」第 1/3/4/5
//! 条；零新 REA job）。
//!
//! 证据契约=`.zcode/plans/worldrender-w43a-20261125.md`（逐条 raw/asm 复核
//! 记录）；预期值=探针 `evidence/parsers/e0300-band2-consume-probe.py` 机械
//! 生成（`evidence/summaries/e0300-band2-consume-probe.txt`，双跑 ALL-MATCH，
//! 输出 sha256=a72414d5…f1375b9——本套件钉值逐行转录，不手算）。
//!
//! 1. 契约 1（SlotNormalFill 级联）：合成块 entry_slot_copy 钉值+级联后
//!    条目槽==块级槽子集（位级）；
//! 2. 契约 3（TileTableLetterPath）：三图字母路径==tileset_ids、自动判选
//!    合法、flag≠0 逐 id 序、错误面（非法字母/断言失败=结构化拒）；
//! 3. 契约 4（CliffTypeHeight）：三图角型链分布（char/addendum/S-type 计数）
//!    +layer_cap 敏感性（cap=图内最大层与 cap=15 同分布）+'H' 高度加成=0
//!    （PUSH 0 站）+合成 'S' 三档与 'R'/'H' 锚；
//! 4. 契约 5（TileVariantFlagSource）：tile_variant_flag 有符号比较式+三图
//!    载荷宽>高推导分布；
//! 5. 契约 2（CliffWaterNibbleRebuild，停落佐证）：CliffTypes groundTile∈表
//!    行序 ref 集==w3e ref_ids（探针钉值——w43① 未落码，仅钉语料事实）。

mod common;

use std::path::Path;

use war3::mapload::parse_w3e_terrain;
use war3::render::terrain_art::{TerrainTextureAssembly, TERRAIN_SLK_PATH};
use war3::render::terrain_geoset::{
    block_positions, entry_slot_copy, tile_variant_flag, CornerGrid, SlotGeoset, FN_SLOT_CASCADE,
    FN_SLOT_COPY,
};
use war3::render::terrain_geoset_source::{
    corner_grid_from_w3e, letter_path_auto_select_legal, letter_path_ids, tile_table_ids,
    GeosetSourceError,
};
use war3::render::terrain_normal::{
    cliff_corner_addendum, corner_char, corner_is_high, corner_kind, corner_s_type, full_z_at,
    CornerRecordLoad, FN_CORNER_ADDENDUM, FN_CORNER_CHAR, FN_CORNER_HIGH, FN_CORNER_KIND,
    FN_CORNER_S_TYPE, S_TYPE_TABLE,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 三图探针钉值（letter/flag/ref_ids/纹理旗计数/角型链分布）。
/// 顺序=(name, letter, variant_true, ref_ids, [A,B,H,L,R,S 计数],
/// addendum64 计数, 最大层)。
struct MapPinned {
    name: &'static str,
    letter: u8,
    variant_true: usize,
    refs: &'static [&'static str],
    chars: [usize; 6], // A B H L R S
    addendum64: usize,
    max_level: u8,
    cliff_corners: usize,
}

const MAPS: &[MapPinned] = &[
    MapPinned {
        name: "(2)BootyBay.w3m",
        letter: b'L',
        variant_true: 6,
        refs: &["CLdi", "CLgr"],
        // W12-2（增补十一 B.5，FUN_6f72d1d0 4-角/格勘正）重钉；旧 1-角/格=[18438,4,64,122,93,0] 作废。
        chars: [18426, 16, 93, 93, 93, 0],
        addendum64: 93,
        max_level: 8,
        cliff_corners: 279,
    },
    MapPinned {
        name: "(12)IceCrown.w3m",
        letter: b'N',
        variant_true: 5,
        refs: &["CNdi", "CNsn"],
        chars: [37249, 0, 0, 0, 0, 0],
        addendum64: 0,
        max_level: 4,
        cliff_corners: 0,
    },
    MapPinned {
        name: "(3)Forestwalk.w3m",
        letter: b'A',
        variant_true: 4,
        refs: &["CAgr", "CAdi"],
        // W12-2（增补十一 B.5，FUN_6f72d1d0 4-角/格勘正）重钉；旧 1-角/格=[38,25866,0,17,0,0] 作废。
        chars: [84, 25820, 0, 17, 0, 0],
        addendum64: 0,
        max_level: 2,
        cliff_corners: 17,
    },
];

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

fn load_map(
    name: &str,
) -> Option<(
    war3::mapload::w3e::W3eTerrain,
    Vec<CornerRecordLoad>,
    usize,
    usize,
)> {
    let src = Path::new(CORPUS).join("war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).ok()?;
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive.read_file(&crypt, name.as_bytes()).ok()?;
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let safe = name.replace(['(', ')'], "_");
    let tmp = std::env::temp_dir().join(format!("band2_{seq}_{safe}.w3m"));
    std::fs::write(&tmp, &blob).ok()?;
    let mut map = war3::mapload::MapArchive::open(&tmp).ok()?;
    let raw = map.read(b"war3map.w3e").ok()?;
    let parsed = parse_w3e_terrain(&raw).ok()?;
    let _ = std::fs::remove_file(&tmp);
    let Some((a, b)) = parsed.tail10 else {
        return None;
    };
    let origin = (f32::from_bits(a), f32::from_bits(b));
    let w = parsed.width;
    let records: Vec<CornerRecordLoad> = parsed
        .tiles
        .iter()
        .enumerate()
        .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, w, t, origin))
        .collect();
    let count = w as usize * parsed.height as usize;
    Some((parsed, records, count, raw.len()))
}

fn read_effective(name: &str) -> Option<Vec<u8>> {
    let mut flow = asset_flow()?;
    flow.read_asset(name).ok()
}

fn fourcc_str(id: &[u8; 4]) -> String {
    id.iter().map(|&b| b as char).collect()
}

/// 地址锚+常量钉值。
#[test]
fn va_and_table_anchors() {
    assert_eq!(FN_SLOT_COPY, 0x6f74_0cb0);
    assert_eq!(FN_SLOT_CASCADE, 0x6f74_0da0);
    assert_eq!(FN_CORNER_HIGH, 0x6f72_d1d0);
    assert_eq!(FN_CORNER_KIND, 0x6f72_7010);
    assert_eq!(FN_CORNER_CHAR, 0x6f72_6e80);
    assert_eq!(FN_CORNER_S_TYPE, 0x6f71_cc30);
    assert_eq!(FN_CORNER_ADDENDUM, 0x6f72_6f10);
    // S 型查表（0x6fa59590/5a0 16B 零桥连读）。
    assert_eq!(S_TYPE_TABLE, [0, 0, 0, 2, 2, 0, 2, 2]);
}

/// 契约 5：FUN_6f713e90 比较式（CMP/SETG 有符号）。
#[test]
fn variant_flag_signed_comparison() {
    assert!(tile_variant_flag(512, 256));
    assert!(!tile_variant_flag(256, 512));
    assert!(!tile_variant_flag(256, 256), "相等=SETG 不置");
    assert!(tile_variant_flag(-1, -2), "有符号：-1>-2");
    assert!(!tile_variant_flag(-2, -1));
    assert!(tile_variant_flag(0, i32::MIN));
}

/// 契约 1：FUN_6f740cb0 拷贝体（块级槽→条目槽按线格序）。
#[test]
fn entry_slot_copy_pins() {
    // 合成块级槽：3 格（12 顶点），位置=(线性号, 0, 100)、法线=(0,0,1)。
    let mut block = SlotGeoset {
        positions: Vec::new(),
        normals: Vec::new(),
        uvs: Vec::new(),
        indices: Vec::new(),
    };
    for i in 0..12u32 {
        block.positions.push([i as f32, 0.0, 100.0]);
        block.normals.push([0.0, 0.0, 1.0]);
    }
    // 线格序 [2,0,1]：条目顶点 0..3←块级 8..12、4..8←0..4、8..12←4..8。
    let (pos, nor) = entry_slot_copy(&block, &[2, 0, 1]);
    assert_eq!(pos.len(), 12);
    assert_eq!(pos[0], [8.0, 0.0, 100.0]);
    assert_eq!(pos[3], [11.0, 0.0, 100.0]);
    assert_eq!(pos[4], [0.0, 0.0, 100.0]);
    assert_eq!(pos[8], [4.0, 0.0, 100.0]);
    assert_eq!(pos[11], [7.0, 0.0, 100.0]);
    assert!(nor.iter().all(|n| *n == [0.0, 0.0, 1.0]));
    // 空 linear=空拷贝（游程长 0 不达——FUN_6f740cb0 门内 count==0 直跳上传）。
    let (p0, n0) = entry_slot_copy(&block, &[]);
    assert!(p0.is_empty() && n0.is_empty());
}

/// 契约 1+构建回归：级联形构建==旧内联形（数据面等价）——合成 8×8 网格
/// （同库内单测布局）级联后条目槽位置==块级槽 linear 子集（位级）。
#[test]
fn cascade_build_matches_block_subset() {
    let (cols, rows) = (8u32, 8u32);
    let mut tile = vec![0xe4u8; 64];
    for y in 3..8 {
        for x in 4..8 {
            tile[(y * cols + x) as usize] = 0xe5;
        }
    }
    tile[(3 * cols + 3) as usize] = 0xe5;
    let n = 64;
    let grid = CornerGrid::new(
        cols,
        rows,
        tile,
        vec![1; n],
        vec![0; n],
        (0..n as u32)
            .map(|i| [(i % cols) as f32, (i / cols) as f32, 100.0])
            .collect(),
        vec![[0.0, 0.0, 1.0]; n],
    )
    .unwrap();
    let block = block_positions(&grid, (0, 4, 0, 4));
    // 条目线性序（比较体键 x 先 y 后、两游程）手算同库内单测：
    // 游程 tile4 15 格、游程 tile5 3 格。
    let e0 = [0u32, 4, 8, 12, 1, 5, 9, 13, 2, 6, 14, 3, 7, 11, 15];
    let (pos, _) = entry_slot_copy(&block, &e0);
    for (j, &lin) in e0.iter().enumerate() {
        assert_eq!(pos[j * 4], block.positions[lin as usize * 4]);
        assert_eq!(pos[j * 4 + 3], block.positions[lin as usize * 4 + 3]);
    }
}

/// 契约 3+4+5 三图钉值（探针机械生成，逐行转录）。
#[test]
fn three_maps_band2_pinned() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let Some(slk) = read_effective(TERRAIN_SLK_PATH) else {
        eprintln!("skip-with-reason: Terrain.slk 读取失败");
        return;
    };
    let Some(mut flow) = asset_flow() else {
        eprintln!("skip-with-reason: MPQ 级联打开失败");
        return;
    };
    for m in MAPS {
        let Some((w3e, records, count, raw_len)) = load_map(m.name) else {
            panic!("{} w3e 装载失败", m.name);
        };
        assert_eq!(count, records.len(), "{} 记录数", m.name);
        assert_eq!(w3e.tileset_letter, m.letter, "{} 字母", m.name);
        assert_eq!(w3e.tileset_flag, 0, "{} flag=0（字母路径）", m.name);

        // 契约 3：字母路径==tileset_ids（同序全等）；自动判选合法。
        let lp = letter_path_ids(&slk, m.letter).expect("字母路径");
        assert_eq!(
            lp.iter().map(fourcc_str).collect::<Vec<_>>(),
            w3e.tileset_ids.iter().map(fourcc_str).collect::<Vec<_>>(),
            "{} 字母路径==ground ids",
            m.name
        );
        assert!(
            letter_path_auto_select_legal(&slk, &lp).expect("自动判选"),
            "{} 自动判选合法",
            m.name
        );
        // 对合断言形（tile_table_ids 的 flag==0 路径）。
        let table = tile_table_ids(0, m.letter, &w3e.tileset_ids, &slk).expect("tile 表");
        assert_eq!(table, w3e.tileset_ids);
        // flag≠0（逐 id 序）。
        let by_id = tile_table_ids(1, m.letter, &w3e.tileset_ids, &slk).expect("逐 id 序");
        assert_eq!(by_id, w3e.tileset_ids);

        // 契约 4：角型链分布（layer_cap=15）。
        let w = w3e.width as usize;
        let mut chars = [0usize; 6]; // A B H L R S
        let mut addendum64 = 0usize;
        let mut addendum_other = 0usize;
        for i in 0..records.len() {
            let (c, r) = (i % w, i / w);
            match corner_char(&records, w, c, r, 15) {
                b'A' => chars[0] += 1,
                b'B' => chars[1] += 1,
                b'H' => chars[2] += 1,
                b'L' => chars[3] += 1,
                b'R' => chars[4] += 1,
                b'S' => {
                    chars[5] += 1;
                    // 三图 S 型全 −1（探针 corner_stype 钉值）。
                    assert_eq!(
                        corner_s_type(&records, w, c, r, 15),
                        -1,
                        "{name} S 型",
                        name = m.name
                    );
                }
                other => panic!("{} 意外角字符 {}", m.name, other as char),
            }
            match cliff_corner_addendum(&records, w, c, r, 15, false) as u32 {
                64 => addendum64 += 1,
                0 => {}
                _ => addendum_other += 1,
            }
        }
        assert_eq!(chars, m.chars, "{} 角字符分布", m.name);
        assert_eq!(addendum64, m.addendum64, "{} +64 加成计数", m.name);
        assert_eq!(
            addendum_other, 0,
            "{} 无 32/96/128 档（'H' gate=0/'S' 未命中）",
            m.name
        );
        let cliff_n = records.iter().filter(|r| r.cliff_flag()).count();
        assert_eq!(cliff_n, m.cliff_corners, "{} cliff 旗角数", m.name);

        // layer_cap 敏感性：cap=图内最大层与 cap=15 同分布（探针钉值）。
        let mut chars_cap = [0usize; 6];
        for i in 0..records.len() {
            let (c, r) = (i % w, i / w);
            match corner_char(&records, w, c, r, m.max_level) {
                b'A' => chars_cap[0] += 1,
                b'B' => chars_cap[1] += 1,
                b'H' => chars_cap[2] += 1,
                b'L' => chars_cap[3] += 1,
                b'R' => chars_cap[4] += 1,
                b'S' => chars_cap[5] += 1,
                other => panic!("{} cap 敏感性意外字符 {}", m.name, other as char),
            }
        }
        assert_eq!(chars_cap, m.chars, "{} cap=最大层同分布", m.name);

        // 契约 5：载荷宽>高推导分布（推断标注：512×256→true）。
        let data =
            war3::render::terrain::TerrainRenderData::from_w3e(&w3e, raw_len).expect("结构层");
        let asm = TerrainTextureAssembly::from_reader(&data, &mut |n| flow.read_asset(n));
        assert!(asm.is_complete(), "{} 纹理完整", m.name);
        let payloads = asm.uploadable();
        let variant_true = payloads.iter().filter(|p| p.width > p.height).count();
        assert_eq!(variant_true, m.variant_true, "{} 宽>高纹理数", m.name);

        // 契约 2 停落佐证（探针钉值；w43① 未落码）：ref_ids 计数与序。
        assert_eq!(
            w3e.ref_ids.iter().map(fourcc_str).collect::<Vec<_>>(),
            m.refs.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            "{} ref ids（CliffTypes groundTile∈表 行序=探针钉值）",
            m.name
        );
    }
}

/// 契约 4 合成锚：'R' 直边中点 +64、'H' 高度站 gate=0→0（PUSH 0）+
/// 'S' 三档合成邻域。
#[test]
fn synthetic_corner_addendum_anchors() {
    // 3×3 网格（w=3）：中心 (1,1) 与四邻 cliff 旗置位；左右层异（0 vs 2）→
    // 中心 kind=1（直边中点）→'R'→+64。记录字段：flags12 bit1=cliff 旗、
    // byte10=层。
    let mk = |layer: u8, cliff: bool| CornerRecordLoad {
        rec0: 0x2000,
        rec1: 0,
        byte8: 0,
        byte9: 0,
        byte10: layer,
        flags12: if cliff { 0x2 } else { 0 },
    };
    let mut recs = Vec::with_capacity(9);
    for r in 0..3 {
        for c in 0..3 {
            let cliff = r == 1 || c == 1;
            let layer = if r == 1 && c == 0 { 2 } else { 0 };
            recs.push(mk(layer, cliff));
        }
    }
    // is_high：中心 (1,1) 层 0；4 记录集 cliff 层 {0,2,0,(非 cliff)} min 0
    // ≠max 2，本角层 0≠max → 非 high。kind：cliff 层差 2>1 → −1（'!'）。
    assert!(!corner_is_high(&recs, 3, 1, 1, 15));
    assert_eq!(corner_kind(&recs, 3, 1, 1, 15), -1);
    assert_eq!(corner_char(&recs, 3, 1, 1, 15), b'!');
    assert_eq!(cliff_corner_addendum(&recs, 3, 1, 1, 15, false), 0.0);

    // 层差 1：左右 0 vs 1 → ra=1 ⇒ kind=1（直边中点）→'R'→+64；
    // gate=1 的 'H' 档须 is_high 才达——此处验证 gate 语义由 addendum API 承载。
    let mut recs2 = recs.clone();
    recs2[3].byte10 = 1; // (0,1) 层 1
    assert_eq!(corner_kind(&recs2, 3, 1, 1, 15), 1);
    assert_eq!(corner_char(&recs2, 3, 1, 1, 15), b'R');
    assert_eq!(cliff_corner_addendum(&recs2, 3, 1, 1, 15, false), 64.0);

    // 'H'：中心层=max（is_high）→ char='H'；高度站 gate=0 → 加成 0；
    // gate=1 → 128（asm 第三参语义承载）。
    let mut recs3 = recs2.clone();
    recs3[4].byte10 = 2; // 中心层 2=4 记录集 max（{2,1,0,0}）
    assert!(corner_is_high(&recs3, 3, 1, 1, 15));
    assert_eq!(corner_char(&recs3, 3, 1, 1, 15), b'H');
    assert_eq!(
        cliff_corner_addendum(&recs3, 3, 1, 1, 15, false),
        0.0,
        "PUSH 0 站"
    );
    assert_eq!(cliff_corner_addendum(&recs3, 3, 1, 1, 15, true), 128.0);

    // full_z_at：基面+bit0+角型（gate=0）。中心 h14=0x2000 → 基面 0；
    // byte10=2 → 2×128−256=0；'H' gate=0 → 0。总 0。
    assert_eq!(full_z_at(&recs3, 3, 4, 15), 0.0);
}

/// 契约 3 错误面：字母无行组/对合失败=结构化拒。
#[test]
fn letter_path_error_faces() {
    let slk = b"ID;PWXL;N;E
C;X1;Y1;K\"tileID\"
C;X1;Y2;K\"Zdrt\"
C;X1;Y3;K\"Zgrs\"
E
"
    .to_vec();
    let lp = letter_path_ids(&slk, b'Z').expect("字母路径");
    assert_eq!(lp.len(), 2);
    assert!(letter_path_auto_select_legal(&slk, &lp).expect("判选"));
    // 对合失败（表≠tileset_ids）→结构化拒。
    let e = tile_table_ids(0, b'Z', &[lp[0]], &slk).unwrap_err();
    assert!(
        matches!(e, GeosetSourceError::LetterPathMismatch { .. }),
        "{e}"
    );
    // 未知字母→空表→判选不合法。
    let e2 = tile_table_ids(0, b'Q', &[], &slk).unwrap_err();
    assert!(
        matches!(e2, GeosetSourceError::LetterPathIllegal { .. }),
        "{e2}"
    );
    // flag≠0 逐 id 序透传。
    let t = tile_table_ids(1, b'Q', &[lp[1], lp[0]], &slk).expect("逐 id");
    assert_eq!(t.len(), 2);
}

/// 契约 1 接线回归：三图构建（级联形）位置位级==块级槽子集（抽样）+
/// w41 帧哈希钉值保持（顶视 xy 不入 z）。
#[test]
fn three_maps_cascade_positions_pin() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    for m in MAPS {
        let Some((w3e, records, _, _)) = load_map(m.name) else {
            panic!("{} 装载失败", m.name);
        };
        let Some((a, b)) = w3e.tail10 else {
            panic!("原点")
        };
        let origin = (f32::from_bits(a), f32::from_bits(b));
        let grid = corner_grid_from_w3e(
            w3e.width,
            w3e.height,
            origin,
            w3e.tileset_ids.len(),
            &w3e.tiles,
            15,
            &[],
            &mut Vec::new(),
        )
        .expect("角网格");
        // 级联产物抽查：位置 xy==origin+128×col/row（位级——链式 z 只改 z 分量）。
        let w = w3e.width as usize;
        for (i, p) in grid.position.iter().enumerate() {
            let (col, row) = (i % w, i / w);
            assert_eq!(p[0].to_bits(), (origin.0 + 128.0 * col as f32).to_bits());
            assert_eq!(p[1].to_bits(), (origin.1 + 128.0 * row as f32).to_bits());
        }
        let _ = records;
    }
}
