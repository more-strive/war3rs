//! E-0212 消费·w3e → 地形绘制输入（render/terrain + terrain_mesh）测试。
//!
//! 语料=真实地图档（war3.mpq/War3x.mpq 档内图 + testdata DotA v6.83d.w3x，
//! 与 mapload_e0212 六图采样同源）：**不使用占位地图**——负例向量仅用于
//! 校验门（手构解析产物结构，不渲染）。预期锚=E-0212 刀15 六图走查
//! （dims/tiles_offset/tile0 7B，同 mapload_e0212::w3e_engine_read_six_maps
//! 登记值）+ 引擎位处置伪码（rec[0]/rec[1]/rec[2]/rec[3] 逐位）。
//!
//! 选图三张覆盖关键判别面：BootyBay（193×97 **非方阵**＝行/列绑定判别）、
//! LostTemple（161×161＝u32 索引域论证）、DotA（129×129，tileset_flag=1
//! 逐 id 装载支在档）。

use std::path::Path;

use war3::mapload::{self, parse_w3e_terrain, MapFmtError, W3eTerrain, W3eTileV11};
use war3::mpq::{Archive, CryptTable};
use war3::render::terrain::{engine_rec3_flags, TerrainDataError, TerrainRenderData};
use war3::render::terrain_mesh::{build_terrain_mesh, cell_of_index, TerrainMeshError, TileLayout};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 三图采样（来源与锚值=E-0212 刀15 六图登记行的子集）。
struct Map {
    disp: &'static str,
    /// None = testdata 磁盘直读；Some((档名, 档内路径)) = MPQ 按名提取。
    src: Option<(&'static str, &'static str)>,
    letter: u8,
    flag: u32,
    w: u32,
    h: u32,
    tiles_offset: usize,
    /// tile[0] 7B：(short_a, short_b, flag_byte, byte9, byte10)。
    tile0: (u16, u16, u8, u8, u8),
}

const MAPS: &[Map] = &[
    Map {
        disp: "roc-melee-2p-BootyBay",
        src: Some(("war3.mpq", "(2)BootyBay.w3m")),
        letter: b'L',
        flag: 0,
        w: 193,
        h: 97,
        tiles_offset: 69,
        tile0: (0x2000, 0x6000, 0x84, 0xc9, 0x16),
    },
    Map {
        disp: "tft-melee-4p-LostTemple",
        src: Some(("War3x.mpq", "(4)LostTemple.w3x")),
        letter: b'I',
        flag: 0,
        w: 161,
        h: 161,
        tiles_offset: 81,
        tile0: (0x2000, 0x6000, 0xc8, 0x81, 0x01),
    },
    Map {
        disp: "custom-DotA683d",
        src: None,
        letter: b'C',
        flag: 1,
        w: 129,
        h: 129,
        tiles_offset: 81,
        tile0: (0x2000, 0x5800, 0x03, 0x51, 0x0a),
    },
];

/// 临时档名序号（套件内多测并行，防同名竞速——jass_stream_e0211 同款坑）。
static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// 真实语料 w3e 字节（容器→临时档→MapArchive→war3map.w3e）。
fn w3e_bytes(map: &Map) -> Vec<u8> {
    let blob = match map.src {
        None => {
            let p = Path::new(CORPUS).join("../DotA v6.83d.w3x");
            assert!(p.exists(), "缺基准语料 DotA v6.83d.w3x");
            std::fs::read(&p).unwrap_or_else(|e| panic!("{} 读取失败: {e}", map.disp))
        }
        Some((mpq_name, inner)) => {
            let p = Path::new(CORPUS).join(mpq_name);
            assert!(p.exists(), "缺基准语料 {mpq_name}");
            let mut archive =
                Archive::open(&p).unwrap_or_else(|e| panic!("{mpq_name} 打开失败: {e}"));
            let crypt = CryptTable::new();
            archive
                .read_file(&crypt, inner.as_bytes())
                .unwrap_or_else(|e| panic!("{} 提取失败: {e}", map.disp))
        }
    };
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("render_terrain_e0212_{}_{seq}.tmp", map.disp));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut archive =
        mapload::MapArchive::open(&tmp).unwrap_or_else(|e| panic!("{} 开档失败: {e}", map.disp));
    let raw = archive
        .read(b"war3map.w3e")
        .unwrap_or_else(|e| panic!("{} w3e 提取失败: {e}", map.disp));
    let _ = std::fs::remove_file(&tmp);
    raw
}

/// 语料 → 解析 → 结构层（三图全链）。
fn data_of(map: &Map) -> TerrainRenderData {
    let raw = w3e_bytes(map);
    let t = parse_w3e_terrain(&raw).unwrap_or_else(|e| panic!("{}: 解析: {e}", map.disp));
    TerrainRenderData::from_w3e(&t, raw.len())
        .unwrap_or_else(|e| panic!("{}: 结构层: {e}", map.disp))
}

#[test]
fn terrain_data_corpus_anchors() {
    for m in MAPS {
        let data = data_of(m);
        assert_eq!(
            data.version, 11,
            "{}: 版本（引擎门 [3,11]，六图恒 11）",
            m.disp
        );
        assert_eq!(data.tileset_letter, m.letter, "{}: @8 tileset 字母", m.disp);
        assert_eq!(data.tileset_flag, m.flag, "{}: @9 显式装载旗", m.disp);
        assert_eq!(data.width, m.w, "{}: 宽", m.disp);
        assert_eq!(data.height, m.h, "{}: 高", m.disp);
        assert_eq!(data.tiles_offset, m.tiles_offset, "{}: tile 簇起点", m.disp);
        assert_eq!(
            data.tiles.len(),
            (m.w * m.h) as usize,
            "{}: tile 数=w×h",
            m.disp
        );
        assert!(
            data.tail10.is_some(),
            "{}: v>10 双 u32 raw 在位（语义 UNPROVEN 透传）",
            m.disp
        );
        // 全文件精确消费（六图锚）：consumed==source_len（含尺寸等式）。
        assert_eq!(data.source_consumed, data.source_len, "{}: 全消费", m.disp);
        assert_eq!(
            data.tiles_offset + 7 * m.w as usize * m.h as usize,
            data.source_len,
            "{}: 尺寸等式 tiles_off+7×w×h==len",
            m.disp
        );
        // tile[0] 7B 原字段保真（来源透传）。
        let t0 = data.tiles[0];
        assert_eq!(
            (t0.short_a, t0.short_b, t0.flag_byte, t0.byte9, t0.byte10),
            m.tile0,
            "{}: tile[0] 7B",
            m.disp
        );
        // 引擎处置抽查（E-0212 刀15 事实③逐位）：
        assert_eq!(
            t0.ground14(),
            t0.short_a & 0x3fff,
            "{}: ground14=rec[0]",
            m.disp
        );
        assert_eq!(
            t0.level_nibble(),
            t0.flag_byte & 0xf,
            "{}: level nibble",
            m.disp
        );
        // rec[3]：short_b bit14→0x80；flag bit4..7→0x2/0x4/0x10/0x40。
        let want = (if t0.short_b & 0x4000 != 0 { 0x80u16 } else { 0 })
            | (if t0.flag_byte & 0x10 != 0 { 0x2 } else { 0 })
            | (if t0.flag_byte & 0x20 != 0 { 0x4 } else { 0 })
            | (if t0.flag_byte & 0x40 != 0 { 0x10 } else { 0 })
            | (if t0.flag_byte & 0x80 != 0 { 0x40 } else { 0 });
        assert_eq!(engine_rec3_flags(&t0), want, "{}: rec[3] 位重构", m.disp);
    }
    // 三图 rec[3] 语义抽值（位组合各异）：BootyBay 0x84→0x80|0x40=0xC0、
    // LostTemple 0xc8→0x80|0x10|0x40=0xD0、DotA 0x03→仅 bit14=0x80。
    let bb = data_of(&MAPS[0]);
    let lt = data_of(&MAPS[1]);
    let dota = data_of(&MAPS[2]);
    assert_eq!(engine_rec3_flags(&bb.tiles[0]), 0xC0);
    assert_eq!(engine_rec3_flags(&lt.tiles[0]), 0xD0);
    assert_eq!(engine_rec3_flags(&dota.tiles[0]), 0x80);
}

#[test]
fn terrain_data_validation_gates() {
    let well = |version: u32, w: u32, h: u32, n_tiles: usize| W3eTerrain {
        version,
        tileset_letter: b'L',
        tileset_flag: 0,
        tileset_ids: vec![],
        ref_ids: vec![],
        width: w,
        height: h,
        tail10: Some((0, 0)),
        tiles_offset: 69,
        tiles: vec![
            W3eTileV11 {
                short_a: 0x2000,
                short_b: 0,
                flag_byte: 0,
                byte9: 0,
                byte10: 0
            };
            n_tiles
        ],
        consumed: 69 + 7 * n_tiles,
    };
    // 版本门（引擎门 [3,11]；解析面已拦，结构面独立复检）。
    for ver in [2u32, 12] {
        let t = well(ver, 1, 1, 1);
        assert_eq!(
            TerrainRenderData::from_w3e(&t, t.consumed),
            Err(TerrainDataError::VersionOutsideEngineGate { got: ver })
        );
    }
    // 宽/高 0。
    assert_eq!(
        TerrainRenderData::from_w3e(&well(11, 0, 4, 0), 69),
        Err(TerrainDataError::DimsZero {
            width: 0,
            height: 4
        })
    );
    // v≥11 tile 数失配。
    assert_eq!(
        TerrainRenderData::from_w3e(&well(11, 2, 2, 3), 69 + 21),
        Err(TerrainDataError::TileCountMismatch {
            expected: 4,
            got: 3
        })
    );
    // 尺寸等式破裂（consumed≠tiles_off+7×w×h）。
    let mut broken = well(11, 2, 2, 4);
    broken.consumed += 1;
    assert_eq!(
        TerrainRenderData::from_w3e(&broken, broken.consumed),
        Err(TerrainDataError::SizeEquationBroken {
            tiles_offset: 69,
            width: 2,
            height: 2,
            consumed: 97 + 1
        })
    );
    // 源非全文件精确消费。
    let full = well(11, 2, 2, 4);
    assert_eq!(
        TerrainRenderData::from_w3e(&full, full.consumed + 5),
        Err(TerrainDataError::SourceNotFullyConsumed {
            consumed: full.consumed,
            source_len: full.consumed + 5
        })
    );
    // v<11 结构层接受（旧版 stride UNPROVEN：字段保真、不施加 v11 等式）。
    let old = well(9, 2, 2, 0);
    assert!(TerrainRenderData::from_w3e(&old, old.consumed).is_ok());
    // 解析面负例对合（同门）：v=2 拒于解析层。
    let mut b = Vec::new();
    b.extend_from_slice(b"W3E!");
    b.extend_from_slice(&2u32.to_le_bytes());
    b.extend_from_slice(&[0u8; 40]);
    assert!(matches!(
        parse_w3e_terrain(&b),
        Err(MapFmtError::W3eVersionOutside { got: 2 })
    ));
}

#[test]
fn mesh_corpus_topology_and_fidelity() {
    for m in MAPS {
        let data = data_of(m);
        let mesh = build_terrain_mesh(&data, TileLayout::RowMajor)
            .unwrap_or_else(|e| panic!("{}: 网格: {e}", m.disp));
        let cells = (m.w * m.h) as usize;
        assert_eq!(mesh.width, m.w, "{}: 网格宽", m.disp);
        assert_eq!(mesh.height, m.h, "{}: 网格高", m.disp);
        assert_eq!(mesh.vertices.len(), cells * 4, "{}: 顶点数=4×w×h", m.disp);
        assert_eq!(mesh.indices.len(), cells * 6, "{}: 索引数=6×w×h", m.disp);
        assert!(
            mesh.indices
                .iter()
                .all(|&i| (i as usize) < mesh.vertices.len()),
            "{}: 索引域封闭",
            m.disp
        );
        // 全量扫描：坐标=行主序格点单位方格；属性=tile 引擎处置面逐位。
        for (idx, tile) in data.tiles.iter().enumerate() {
            let (col, row) = cell_of_index(idx, m.w, m.h, TileLayout::RowMajor);
            assert_eq!(
                (col as usize, row as usize),
                (idx % m.w as usize, idx / m.w as usize)
            );
            let (x, y) = (col as f32, row as f32);
            let corners = [
                (mesh.vertices[4 * idx].x, mesh.vertices[4 * idx].y),
                (mesh.vertices[4 * idx + 1].x, mesh.vertices[4 * idx + 1].y),
                (mesh.vertices[4 * idx + 2].x, mesh.vertices[4 * idx + 2].y),
                (mesh.vertices[4 * idx + 3].x, mesh.vertices[4 * idx + 3].y),
            ];
            assert_eq!(
                corners,
                [(x, y), (x + 1.0, y), (x + 1.0, y + 1.0), (x, y + 1.0)],
                "{}: idx {idx} 角序",
                m.disp
            );
            let want = (
                tile.ground14(),
                engine_rec3_flags(tile),
                tile.level_nibble(),
                tile.byte9,
                tile.byte10,
            );
            for k in 0..4 {
                let v = mesh.vertices[4 * idx + k];
                assert_eq!(
                    (v.ground14, v.rec3_flags, v.level_nibble, v.byte9, v.byte10),
                    want,
                    "{}: idx {idx} 角 {k} 属性保真",
                    m.disp
                );
            }
            let base = (4 * idx) as u32;
            assert_eq!(
                &mesh.indices[6 * idx..6 * idx + 6],
                &[base, base + 1, base + 2, base, base + 2, base + 3],
                "{}: idx {idx} 索引模板",
                m.disp
            );
        }
        // 决定率：同输入双构建逐位相等。
        let again = build_terrain_mesh(&data, TileLayout::RowMajor).unwrap();
        assert_eq!(mesh, again, "{}: 双构建恒等", m.disp);
    }
}

#[test]
fn mesh_layout_binding_and_u32_domain() {
    // 非方阵判别（BootyBay 193×97）：idx 193 两种绑定落不同格——
    // 行主序=(0,1)、列主序=(1,96)（列=idx/height=193/97、行=193%97）。
    let bb = data_of(&MAPS[0]);
    assert_eq!(cell_of_index(193, 193, 97, TileLayout::RowMajor), (0, 1));
    assert_eq!(
        cell_of_index(193, 193, 97, TileLayout::ColumnMajor),
        (1, 96)
    );
    let rm = build_terrain_mesh(&bb, TileLayout::RowMajor).unwrap();
    let cm = build_terrain_mesh(&bb, TileLayout::ColumnMajor).unwrap();
    assert_eq!((rm.vertices[4 * 193].x, rm.vertices[4 * 193].y), (0.0, 1.0));
    assert_eq!(
        (cm.vertices[4 * 193].x, cm.vertices[4 * 193].y),
        (1.0, 96.0)
    );
    assert_ne!(rm.vertices, cm.vertices, "绑定不同→坐标面不同");
    assert_eq!(rm.indices, cm.indices, "索引拓扑与绑定无关");

    // u32 索引域论证（工程绑定 4）：LostTemple 161×161 → 103,684 顶点
    // >u16::MAX；BootyBay 74,884 同超。u16 单批域不够，索引承载 u32。
    let lt = build_terrain_mesh(&data_of(&MAPS[1]), TileLayout::RowMajor).unwrap();
    assert!(lt.vertices.len() > u16::MAX as usize);
    assert!(rm.vertices.len() > u16::MAX as usize);
}

#[test]
fn mesh_refuses_below_v11() {
    // v<11 旧版 tile stride UNPROVEN：结构层接受（字段保真）、网格层显式
    // 拒绝——不生成半猜网格（「只有证据闭合的字段才能进入 GPU 绘制」）。
    let old = W3eTerrain {
        version: 9,
        tileset_letter: b'L',
        tileset_flag: 0,
        tileset_ids: vec![],
        ref_ids: vec![],
        width: 2,
        height: 2,
        tail10: None,
        tiles_offset: 25,
        tiles: vec![],
        consumed: 25,
    };
    let data = TerrainRenderData::from_w3e(&old, 25).unwrap();
    assert_eq!(
        build_terrain_mesh(&data, TileLayout::RowMajor),
        Err(TerrainMeshError::VersionBelowV11 { got: 9 })
    );
}
