//! cliff 过渡/水面斜坡模型装载链＋CliffModel 装配体验收（w44④ 写码窗；E-0300
//! 增补二 H/三 J8/四 L/五 R·S/六 O·Q/七 T × E-0235 对账消费；零新 REA job）。
//!
//! 证据契约=`crates/war3/src/render/terrain_model_load.rs` 与
//! `crates/war3/src/render/terrain_cliff_model.rs` 模块文档；预期值=探针机械生成
//! （不手算）：
//! - `evidence/parsers/e0300-w44d-static-pins-probe.py`（Game.dll 零桥静态钉值；
//!   摘要 `evidence/summaries/e0300-w44d-static-pins-probe.txt` 双跑 ALL-MATCH，
//!   输出 sha256=5659f2fc…5304f）；
//! - `evidence/parsers/e0300-w44d-model-probe.py`（任务书三图 Booty Bay／Lost
//!   Temple／DotA v6.83d 真档：请求枚举/变体探测/装载池/独立 MDX 解析＋装配；
//!   摘要 `evidence/summaries/e0300-w44d-model-probe.txt` 双跑 ALL-MATCH，输出
//!   sha256=f46991d5…8736）。
//!
//! 验收面：
//! 1. 静态锚（GEOS 定序表/方位表/扩展名表——无需语料）与拼名纯函数；
//! 2. 三图请求钉值：w3e 身份、计数、跳过门、请求序规范串 sha256、首 4 行、变体缓存；
//! 3. 池：全部 `.mdl→.mdx` 命中（零缺失、零文本路）；逐模型装配规范串 sha256
//!    与探针逐项相等（全局 100 模型并集哈希＋单体抽查含字节数与内容 sha256）；
//! 4. 装配形状：每模型 1 节点 1 绘制组（mode 3）1 纹理槽（缺省桶、replaceable
//!    0xb）；`FUN_6f748380` 替换 0xb 命中 1；
//! 5. ref 行组合纹理（`texDir\texFile.blp`）经 `FUN_6f6fe6d0` 命中＋字节数/内容
//!    sha256。
//!
//! 边界声明：以上为装载链与装配体的数据面等价验证；放置·变换·吸附·发射序由
//! `render_terrain_cliff_band`（w44⑥，E-0300 增补八 E 节）验收；带不入呈现，不宣称原版带外观。

mod common;

use std::collections::btree_map::Entry;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use common::sha256;
use war3::assetflow::AssetFlow;
use war3::mapload::{parse_w3e_terrain, MapArchive};
use war3::render::terrain_cliff_model::{
    assemble, canonical_sha256, canonical_text, render_tier, substitute_replaceable, TextureKey,
    DEFAULT_BUCKET, FN_ASSEMBLY, GEOS_ORDERED_SLOTS, GEOS_RECORD_STRIDE, GEOS_TABLE_VA,
};
use war3::render::terrain_cliff_types::{CliffTypesRow, CliffTypesTable, CLIFF_TYPES_SLK_PATH};
use war3::render::terrain_model_load::{
    cliff_model_name, extension_probe, load_terrain_models, orientation_index, ramp_model_name,
    resolve_texture_path, row_model_dir, variant_probe_slot, ModelLoadError, ModelPool,
    ModelRequest, PoolEntry, DOODADS_TERRAIN, FN_CLIFF_PLACE, FN_MDL_HEAD, FN_MODEL_LOAD,
    FN_ORIENT_MATCH, FN_VARIANT_PROBE, MODEL_EXT, MODEL_EXT_FALLBACK, ORIENTATION_TABLE,
    ORIENTATION_TABLE_VA, REPLACEABLE_CLIFF, TEXTURE_EXT_CANDIDATES,
};
use war3::render::terrain_normal::CornerRecordLoad;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
/// DotA 基准语料（任务书三图之一；testdata 散档）。
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);
/// E-0130 覆盖序（先命中=生效）。
const CASCADE: [&str; 4] = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];
/// ctx+0x988 层号上限声明值（入口既有口径）。
const LAYER_CAP: u8 = 15;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn text_sha256(s: &str) -> String {
    hex(&sha256(s.as_bytes()))
}

fn corpus_ready() -> bool {
    Path::new(CORPUS).join("war3.mpq").exists()
}

fn skip_env(reason: &str) {
    eprintln!("SKIP_ENV: {reason}（本测试空转绿）");
}

/// 覆盖序首中档取地图字节。
fn map_blob(name: &str) -> Option<(String, Vec<u8>)> {
    for archive_name in CASCADE {
        let src = Path::new(CORPUS).join(archive_name);
        let Ok(mut archive) = war3::mpq::Archive::open(&src) else {
            continue;
        };
        let crypt = war3::mpq::CryptTable::new();
        if let Ok(blob) = archive.read_file(&crypt, name.as_bytes()) {
            return Some((archive_name.to_string(), blob));
        }
    }
    None
}

/// 地图容器（HM3W 头+内嵌 MPQ，整档落盘由 `MapArchive` 定位）→`war3map.w3e` 原始字节。
fn map_w3e(blob: &[u8], tag: &str) -> Option<Vec<u8>> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("w44d_{seq}_{tag}.map"));
    std::fs::write(&tmp, blob).ok()?;
    let mut map = MapArchive::open(&tmp).ok()?;
    let raw = map.read(b"war3map.w3e").ok();
    let _ = std::fs::remove_file(&tmp);
    raw
}

fn asset_flow() -> Option<AssetFlow> {
    let paths = CASCADE
        .iter()
        .map(|n| Path::new(CORPUS).join(n))
        .collect::<Vec<PathBuf>>();
    AssetFlow::open(&paths).ok()
}

fn row(cliff_model_dir: &str, ramp_model_dir: &str) -> CliffTypesRow {
    CliffTypesRow {
        cliff_id: *b"CLdi",
        ground_tile: None,
        upper_tile: None,
        combo_path: String::new(),
        cliff_model_dir: cliff_model_dir.into(),
        ramp_model_dir: ramp_model_dir.into(),
        cliff_class: String::new(),
        old_id: 0,
    }
}

/// 三图钉值（探针 `e0300-w44d-model-probe.txt` 逐行转录）。
struct MapPin {
    label: &'static str,
    /// 生效档名（覆盖序首中；散档="file"）。
    archive: &'static str,
    /// 地图档（覆盖序）名；`None`=testdata 散档。
    map: Option<&'static str>,
    file: Option<&'static str>,
    w3e_size: usize,
    w3e_sha: &'static str,
    dims: (u32, u32),
    ref_ids: &'static [&'static str],
    /// (cliff 请求, ramp 请求, 复杂跳过, 方位不中)。
    counts: (u32, u32, u32, u32),
    /// (cliff 不同名, ramp 不同名)。
    distinct: (usize, usize),
    request_sha: &'static str,
    first4: [&'static str; 4],
    /// (缓存槽数, {1:计数,2:计数,3:计数}, 池条目)。
    cache: (usize, [usize; 3], usize),
    /// ref 行组合纹理字节数（按 ref_ids 序）。
    ref_tex_sizes: &'static [usize],
}

const MAPS: &[MapPin] = &[
    MapPin {
        label: "BootyBay",
        archive: "War3x.mpq",
        map: Some("(2)BootyBay.w3m"),
        file: None,
        w3e_size: 131_116,
        w3e_sha: "3e7529c3d633ff6f55fb50c9dd0b8583e5ac89945c32d56882f74f695e62900d",
        dims: (193, 97),
        ref_ids: &["CLdi", "CLgr"],
        // W12-2（增补十一 B.5，FUN_6f72d1d0 4-角/格勘正）重钉；旧 1-角/格 (12,2393,166,28)/pool 78 作废。
        counts: (20, 2393, 166, 20),
        distinct: (7, 75),
        request_sha: "bdec1c686e437e847051877c20b0ca171685cb32eb112071dcc0eff1dab2cd44",
        first4: [
            "R 43 7 1 2220 1 Doodads\\Terrain\\Cliffs\\CliffsCACC1.mdl",
            "R 44 7 1 2200 1 Doodads\\Terrain\\Cliffs\\CliffsAACC1.mdl",
            "R 45 7 1 2202 1 Doodads\\Terrain\\Cliffs\\CliffsACCC1.mdl",
            "R 105 7 1 2220 0 Doodads\\Terrain\\Cliffs\\CliffsCACC0.mdl",
        ],
        cache: (49, [23, 24, 2], 82),
        ref_tex_sizes: &[90_592, 111_150],
    },
    MapPin {
        label: "LostTemple",
        archive: "War3x.mpq",
        map: Some("(4)LostTemple.w3m"),
        file: None,
        w3e_size: 181_524,
        w3e_sha: "c0bf29380aac3962add36d531f16d7fe5596bf411828fd193099921729fe71b4",
        dims: (161, 161),
        ref_ids: &["CLdi", "CLgr", "CYsq"],
        // W12-2（增补十一 B.5，FUN_6f72d1d0 4-角/格勘正）重钉；旧 1-角/格 (28,3154,444,88)/pool 88 作废。
        counts: (58, 3154, 440, 58),
        distinct: (14, 82),
        request_sha: "4ad86af7bbce6c199cd34f77ca7f3e3b1afce47bbd7273c9ffbce9d62ec76297",
        first4: [
            "R 25 0 1 0101 0 Doodads\\Terrain\\Cliffs\\CliffsABBA0.mdl",
            "R 25 1 1 0101 0 Doodads\\Terrain\\Cliffs\\CliffsABBA0.mdl",
            "R 25 2 1 0101 0 Doodads\\Terrain\\Cliffs\\CliffsABBA0.mdl",
            "R 25 3 1 0101 0 Doodads\\Terrain\\Cliffs\\CliffsABBA0.mdl",
        ],
        cache: (55, [29, 24, 2], 96),
        ref_tex_sizes: &[90_592, 111_150, 111_150],
    },
    MapPin {
        label: "DotA",
        archive: "file",
        map: None,
        file: Some(DOTA),
        w3e_size: 116_568,
        w3e_sha: "bdbe648a3df4873e4ffb5677ebf651f4f97420fe83f8a79dd6868defe00ae3e7",
        dims: (129, 129),
        ref_ids: &["CCgr", "CCdi"],
        // W12-2（增补十一 B.5，FUN_6f72d1d0 4-角/格勘正）重钉；旧 1-角/格 (39,2153,388,123)/pool 100 作废。
        counts: (79, 2154, 375, 83),
        distinct: (16, 94),
        request_sha: "9e2c90448a040b6e998e408b2d1fcbb3435fcdbddfb5c6392238d800eb683a5e",
        first4: [
            "R 0 0 0 0001 0 Doodads\\Terrain\\Cliffs\\CliffsABAA0.mdl",
            "R 0 1 0 0111 0 Doodads\\Terrain\\Cliffs\\CliffsBBBA0.mdl",
            "R 1 0 0 0111 0 Doodads\\Terrain\\Cliffs\\CliffsBBBA0.mdl",
            "R 2 0 0 1011 1 Doodads\\Terrain\\Cliffs\\CliffsBBAB1.mdl",
        ],
        cache: (108, [54, 50, 4], 110),
        ref_tex_sizes: &[111_150, 90_592],
    },
];

/// 全局模型并集规范串哈希（W12-2 4-角/格独立探针重钉，110 模型；旧 1-角/格 100 模型 `774713ec…` 作废）。
const GLOBAL_MODEL_CANON_SHA: &str =
    "201f02ae32354f4c9a250e37b47b498d5587496e9612fd975febbf05fe7389af";
/// 单体抽查（探针「model name=」行：名/规范串 sha/字节数/内容 sha256）。
const MODEL_SPOT_PINS: &[(&str, &str, usize, &str)] = &[
    (
        "Doodads\\Terrain\\CliffTrans\\CliffTransAHLA0.mdl",
        "cfd64203d95ee05b27cfe33319f31bf360d32e9abea5605d1a55211b6f1385c3",
        2205,
        "86c5130603160528187bbea30526a151baf74fd43e0885e93561a4286731c1d9",
    ),
    (
        "Doodads\\Terrain\\Cliffs\\CliffsAABB0.mdl",
        "1839ab90119b368338c8fc2f246fce456fcc0264099603b6d4cf27b7e7e01d27",
        1740,
        "314f946483deef9c8fb19da21de0c871e4bf7a28f61b0746c5fecf48724e4373",
    ),
    (
        "Doodads\\Terrain\\Cliffs\\CliffsCCCA1.mdl",
        "04fa4185bd3c51c89e5f8b320029180dd9e63ba012258fe4e232f90411cbee2b",
        2007,
        "038744603ce5939b3acda8b469c70c5f9d18c588f7cf95b7b4919b4766389b85",
    ),
];
/// 组合纹理内容 sha256（Cliff0/Cliff1；探针「ref[i]」行）。
const TEX_SHA: &[(&str, &str); 2] = &[
    (
        "ReplaceableTextures\\Cliff\\Cliff0.blp",
        "8aa48aaf1e492ef27986bc89269300c1fe1a0295326dfb29261eb3cbbf1f97f1",
    ),
    (
        "ReplaceableTextures\\Cliff\\Cliff1.blp",
        "871c4535cb9741007d8e2ae7c425e8e5a028a787896f7c605d5f243c7d1d3709",
    ),
];

/// 地址与静态表锚（static-pins 探针钉值）。
#[test]
fn static_pins_anchors() {
    assert_eq!(FN_CLIFF_PLACE, 0x6f713700);
    assert_eq!(FN_MODEL_LOAD, 0x6f748610);
    assert_eq!(FN_MDL_HEAD, 0x6f819a80);
    assert_eq!(FN_VARIANT_PROBE, 0x6f726570);
    assert_eq!(FN_ORIENT_MATCH, 0x6f733040);
    assert_eq!(FN_ASSEMBLY, 0x6f749c10);
    assert_eq!(GEOS_TABLE_VA, 0x6fb77fc0);
    assert_eq!(GEOS_RECORD_STRIDE, 200);
    // GEOS 定序表 8 项（探针「geos_slot」行；E-0300 增补七 S 节 VRTX/NRMS 记反）。
    assert_eq!(
        GEOS_ORDERED_SLOTS,
        [
            ("VRTX", 0, 0x00),
            ("NRMS", 0, 0x10),
            ("PTYP", 1, 0x40),
            ("PCNT", 2, 0x50),
            ("PVTX", 3, 0x60),
            ("GNDX", 4, 0x30),
            ("MTGC", 2, 0x70),
            ("MATS", 2, 0x80),
        ]
    );
    assert_eq!(TEXTURE_EXT_CANDIDATES, [".tga", ".blp"]);
    assert_eq!(MODEL_EXT, ".mdl");
    assert_eq!(MODEL_EXT_FALLBACK, ".mdx");
    assert_eq!(DOODADS_TERRAIN, "Doodads\\Terrain");
    assert_eq!(REPLACEABLE_CLIFF, 0xb);
    assert_eq!(DEFAULT_BUCKET, 2);
    assert_eq!(ORIENTATION_TABLE_VA, 0x6fa58408);
    // 方位表 16 项（探针「orient[i]」行：code/code2/F8/Fc/F10/F14；字段名=w44⑥ 对账补丁：
    // place_x/place_y＝放置偏移 +8/+0xc，range_dx/range_dy＝条目范围偏移 +0x10/+0x14）。
    let table = ORIENTATION_TABLE
        .iter()
        .map(|o| {
            (
                o.code, o.mirror, o.place_x, o.place_y, o.range_dx, o.range_dy,
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        table,
        vec![
            (*b"HRAA", *b"RLAA", 0, 0, 1, 0),
            (*b"RHAA", *b"LRAA", -1, 0, -1, 0),
            (*b"AARH", *b"AALR", 0, 0, 1, 0),
            (*b"AAHR", *b"AARL", -1, 0, -1, 0),
            (*b"AHRA", *b"ARLA", 0, -1, 0, -1),
            (*b"ARHA", *b"ALRA", 0, 0, 0, 1),
            (*b"HAAR", *b"RAAL", 0, -1, 0, -1),
            (*b"RAAH", *b"LAAR", 0, 0, 0, 1),
            (*b"HRAB", *b"RLAA", 0, 0, 1, 0),
            (*b"RHBA", *b"LRAA", -1, 0, -1, 0),
            (*b"BARH", *b"AALR", 0, 0, 1, 0),
            (*b"ABHR", *b"AARL", -1, 0, -1, 0),
            (*b"BHRA", *b"ARLA", 0, -1, 0, -1),
            (*b"ARHB", *b"ALRA", 0, 0, 0, 1),
            (*b"HBAR", *b"RAAL", 0, -1, 0, -1),
            (*b"RABH", *b"LAAR", 0, 0, 0, 1),
        ]
    );
    // FUN_6f7499e0 全支。
    assert_eq!(
        [
            render_tier(4),
            render_tier(5),
            render_tier(0),
            render_tier(6)
        ],
        [3, 4, 0, 0]
    );
}

/// 拼名/方位匹配/行串槽/探针（纯函数面，无需语料）。
#[test]
fn naming_faces() {
    assert_eq!(row_model_dir("Cliffs"), "Cliffs\\Cliffs");
    assert_eq!(
        row_model_dir("CityCliffTrans"),
        "CityCliffTrans\\CityCliffTrans"
    );
    // FUN_6f713700：行 +0x22c（rampModelDir 自拼接）＋'R'→'L' 镜像方位串＋恒 0。
    assert_eq!(
        cliff_model_name(&row("Cliffs", "CliffTrans"), *b"ARHA"),
        "Doodads\\Terrain\\CliffTrans\\CliffTransALHA0.mdl"
    );
    assert_eq!(
        cliff_model_name(&row("Cliffs", "CityCliffTrans"), *b"HRAA"),
        "Doodads\\Terrain\\CityCliffTrans\\CityCliffTransHLAA0.mdl"
    );
    // FUN_6f725990：行 +0x128（cliffModelDir 自拼接）＋'A'+{l2,l3,l1,l0}＋变体。
    assert_eq!(
        ramp_model_name(&row("Cliffs", "CliffTrans"), [0, 1, 2, 0], 1),
        "Doodads\\Terrain\\Cliffs\\CliffsCABA1.mdl"
    );
    // 探针首 4 行对拍用的两形：rel "2220"→"CACC"、rel "0001"→"ABAA"。
    assert_eq!(
        ramp_model_name(&row("Cliffs", "CliffTrans"), [2, 2, 2, 0], 1),
        "Doodads\\Terrain\\Cliffs\\CliffsCACC1.mdl"
    );
    assert_eq!(
        ramp_model_name(&row("Cliffs", "CliffTrans"), [0, 0, 0, 1], 0),
        "Doodads\\Terrain\\Cliffs\\CliffsABAA0.mdl"
    );
    // 匹配键=表内原串；镜像串（文件名形，如 AHLA=AHRA 的 'R'→'L'）不是键。
    assert_eq!(orientation_index(b"HRAA"), Some(0));
    assert_eq!(orientation_index(b"AHRA"), Some(4));
    assert_eq!(orientation_index(b"ARHA"), Some(5));
    assert_eq!(orientation_index(b"RABH"), Some(15));
    assert_eq!(orientation_index(b"HLAA"), None);
    assert_eq!(orientation_index(b"AHLA"), None);
    // FUN_6f819e50 自检（探针「扩展名探针自检」行）。
    assert_eq!(extension_probe("a.mdl"), 0);
    assert_eq!(extension_probe("A.MDX"), 1);
    assert_eq!(extension_probe("a.blp"), 2);
    assert_eq!(variant_probe_slot(0, [0; 4]), 3);
}

/// 一图的装载链＋装配对拍（规范串 sha 并入全局）；返回该图模型池。
fn run_map(
    pin: &MapPin,
    flow: &mut AssetFlow,
    cliff_types: &CliffTypesTable,
    global: &mut BTreeMap<String, String>,
) -> Option<ModelPool> {
    let (archive, blob) = match (pin.map, pin.file) {
        (Some(name), _) => map_blob(name)?,
        (None, Some(path)) => ("file".to_string(), std::fs::read(path).ok()?),
        _ => unreachable!(),
    };
    assert_eq!(archive, pin.archive, "{} 生效档", pin.label);
    let raw = map_w3e(&blob, pin.label)?;
    assert_eq!(raw.len(), pin.w3e_size, "{} w3e 字节数", pin.label);
    assert_eq!(hex(&sha256(&raw)), pin.w3e_sha, "{} w3e sha256", pin.label);
    let parsed = parse_w3e_terrain(&raw).expect("w3e 解析");
    assert_eq!((parsed.width, parsed.height), pin.dims);
    let refs = cliff_types.ref_rows(&parsed.ref_ids).expect("ref 行全解析");
    let ref_names = refs
        .iter()
        .map(|r| String::from_utf8_lossy(&r.cliff_id).into_owned())
        .collect::<Vec<_>>();
    assert_eq!(ref_names, pin.ref_ids, "{} ref_ids", pin.label);
    let Some((a, b)) = parsed.tail10 else {
        panic!("v11 原点")
    };
    let origin = (f32::from_bits(a), f32::from_bits(b));
    let records = parsed
        .tiles
        .iter()
        .enumerate()
        .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, parsed.width, t, origin))
        .collect::<Vec<_>>();
    let mut src = |p: &str| flow.read_asset(p);
    let (scan, pool, cache) = load_terrain_models(
        &records,
        parsed.width,
        parsed.height,
        &refs,
        LAYER_CAP,
        &mut src,
    );

    // 请求钉值。
    let stats = scan.stats;
    assert_eq!(
        (
            stats.cliff_cells - stats.complex_skips - stats.orient_unmatched,
            stats.ramp_cells - stats.ramp_gate_skips - stats.no_model_skips,
            stats.complex_skips,
            stats.orient_unmatched
        ),
        pin.counts,
        "{} 请求/跳过计数",
        pin.label
    );
    assert!(
        scan.issues.is_empty(),
        "{} 结构化拒清单须空：{:?}",
        pin.label,
        scan.issues
    );
    assert_eq!(stats.bit3_skips, 0, "装载态 bit3 恒 0");
    assert_eq!(stats.ramp_gate_skips, 0);
    assert_eq!(stats.no_model_skips, 0);
    assert!(cache.errors.is_empty());
    let names_cliff = scan
        .requests
        .iter()
        .filter(|r| matches!(r, ModelRequest::Cliff { .. }))
        .map(|r| r.name())
        .collect::<std::collections::BTreeSet<_>>();
    let names_ramp = scan
        .requests
        .iter()
        .filter(|r| matches!(r, ModelRequest::Ramp { .. }))
        .map(|r| r.name())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        (names_cliff.len(), names_ramp.len()),
        pin.distinct,
        "{} 不同名计数",
        pin.label
    );
    let lines = scan
        .requests
        .iter()
        .map(ModelRequest::canonical_line)
        .collect::<Vec<_>>();
    assert_eq!(
        text_sha256(&(lines.join("\n") + "\n")),
        pin.request_sha,
        "{} 请求序规范串 sha256",
        pin.label
    );
    for (got, want) in lines.iter().zip(pin.first4) {
        assert_eq!(got, want, "{} 首 4 行", pin.label);
    }
    let mut hist = [0usize; 3];
    for count in cache.slots.values() {
        if (1..=3).contains(count) {
            hist[*count as usize - 1] += 1;
        }
    }
    assert_eq!(cache.slots.len(), pin.cache.0, "{} 变体缓存槽数", pin.label);
    assert_eq!(hist, pin.cache.1, "{} 变体数直方图", pin.label);

    // 池＋装配（探针 pool 行：全部 Loaded、零 asm_flags）。
    assert_eq!(pool.len(), pin.cache.2, "{} 池条目", pin.label);
    for (name, entry) in pool.iter() {
        let PoolEntry::Loaded { model, sha256, .. } = entry.as_ref() else {
            panic!("{} 池条目 {name} 须为 Loaded：{entry:?}", pin.label);
        };
        let cliff = assemble(model, name).expect("装配");
        let canon = canonical_sha256(&canonical_text(&cliff, &hex(sha256)));
        match global.entry(name.clone()) {
            Entry::Vacant(v) => {
                v.insert(canon);
            }
            Entry::Occupied(o) => {
                assert_eq!(o.get(), &canon, "跨图同名模型规范串须一致：{name}");
            }
        }
    }
    Some(pool)
}

/// 三图装载链＋装配对拍（探针钉值）。
#[test]
fn three_maps_load_chain_and_assembly() {
    if !corpus_ready() {
        skip_env("缺安装根语料");
        return;
    }
    if !Path::new(DOTA).exists() {
        skip_env("缺基准语料 DotA v6.83d.w3x");
        return;
    }
    let Some(mut flow) = asset_flow() else {
        skip_env("AssetFlow 开档失败");
        return;
    };
    let cslk = flow
        .read_asset(CLIFF_TYPES_SLK_PATH)
        .expect("CliffTypes.slk");
    assert_eq!(
        hex(&sha256(&cslk)),
        "200d75101bb0eaea4853d9f34df27c65e00513eb42af5fb11908dfd74eefa999",
        "CliffTypes.slk 生效档身份（War3x.mpq 胜出）"
    );
    assert_eq!(cslk.len(), 7573);
    let cliff_types = CliffTypesTable::parse(&cslk).expect("CliffTypes 解析");
    assert_eq!(cliff_types.len(), 36);

    let mut global = BTreeMap::new();
    let mut pools = Vec::new();
    for pin in MAPS {
        match run_map(pin, &mut flow, &cliff_types, &mut global) {
            Some(pool) => pools.push(pool),
            None => panic!("{} 语料缺失或 w3e 读取失败", pin.label),
        }
    }
    // 全局 110 模型并集哈希（W12-2 4-角/格重钉；旧 1-角/格 100 模型作废）。
    assert_eq!(global.len(), 110);
    let global_text = global
        .iter()
        .map(|(name, sha)| format!("{name} {sha}"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    assert_eq!(text_sha256(&global_text), GLOBAL_MODEL_CANON_SHA);

    // 单体抽查（规范串 sha／开档名／字节数／内容 sha256）。
    for (name, canon, size, mdx_sha) in MODEL_SPOT_PINS {
        assert_eq!(global.get(*name), Some(&canon.to_string()), "单体 {name}");
        let entry = pools
            .iter()
            .filter_map(|pool| pool.get(name))
            .next()
            .unwrap_or_else(|| panic!("单体 {name} 不在任何池"));
        let PoolEntry::Loaded {
            open_name,
            size: got_size,
            sha256,
            model,
        } = entry.as_ref()
        else {
            panic!("单体 {name} 须为 Loaded");
        };
        assert_eq!(open_name, &format!("{}x", &name[..name.len() - 1]));
        assert_eq!(*got_size, *size, "单体 {name} 字节数");
        assert_eq!(hex(sha256), *mdx_sha, "单体 {name} 内容 sha256");
        assert_eq!(model.version, Some(800));
        let cliff = assemble(model, name).expect("装配");
        assert_eq!(
            canonical_sha256(&canonical_text(&cliff, &hex(sha256))),
            *canon
        );
    }

    // 装配形状＋FUN_6f748380 替换（探针 group_mode_hist/slot_kind_hist）。
    let mut checked = 0usize;
    for (pool, _) in pools.iter().zip(MAPS.iter()) {
        for (name, entry) in pool.iter() {
            let model = entry.model().expect("Loaded");
            let cliff = assemble(model, name).expect("装配");
            assert_eq!(cliff.nodes.len(), 1, "{name} 节点数");
            let node = &cliff.nodes[0];
            assert_eq!(node.groups.len(), 1, "{name} 绘制组数");
            assert_eq!(node.groups[0].mode, 3, "{name} 组 mode");
            assert_eq!(node.groups[0].count as usize, node.groups[0].indices.len());
            assert_eq!(node.groups[0].count % 3, 0, "{name} 三角表索引数");
            assert_eq!(node.textures.len(), 1, "{name} 纹理槽数");
            let slot = &node.textures[0];
            assert!(slot.path.is_empty(), "{name} TEXS 路径为空");
            assert_eq!(slot.key, TextureKey::DefaultBucket);
            assert_eq!(slot.replaceable_id, REPLACEABLE_CLIFF);
            assert_eq!(slot.uv_set, 0);
            assert_eq!(slot.uvs.len(), node.positions.len());
            assert_eq!(node.working, node.positions);
            assert_eq!(node.normals.len(), node.positions.len());
            let mut cloned = cliff.clone();
            assert_eq!(
                substitute_replaceable(
                    &mut cloned,
                    REPLACEABLE_CLIFF,
                    &TextureKey::Resolved("ReplaceableTextures\\Cliff\\Cliff0.blp".into())
                ),
                1,
                "{name} FUN_6f748380 替换 0xb 命中数"
            );
            assert_eq!(
                cloned.nodes[0].textures[0].replaceable_id, REPLACEABLE_CLIFF,
                "替换只换 +0 纹理值，+4 标记保留"
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 82 + 96 + 110);

    // ref 行组合纹理：FUN_6f6fe6d0 命中＋字节数/内容 sha256（探针「ref[i]」行）。
    for pin in MAPS {
        for (id, size) in pin.ref_ids.iter().zip(pin.ref_tex_sizes) {
            let id4: &[u8; 4] = id.as_bytes().try_into().expect("ref id 四字符");
            let row_ref = cliff_types.row(id4).expect("ref 行");
            let mut src = |p: &str| flow.read_asset(p);
            let hit = resolve_texture_path(&mut src, &row_ref.combo_path)
                .unwrap_or_else(|| panic!("{id} 组合纹理在档"));
            let tex_sha = TEX_SHA
                .iter()
                .find(|(path, _)| *path == hit)
                .map(|(_, sha)| *sha)
                .unwrap_or_else(|| panic!("未钉组合纹理 {hit}"));
            let bytes = src(&hit).expect("组合纹理读取");
            assert_eq!(bytes.len(), *size, "{id} {hit} 字节数");
            assert_eq!(hex(&sha256(&bytes)), tex_sha, "{id} {hit} 内容");
        }
    }
}

/// 文本 .mdl 路与缺档=结构化拒（合成源；声明不实现面不假成功）。
#[test]
fn text_and_missing_model_faces() {
    use war3::render::terrain_model_load::ModelSource;
    let mut src = |p: &str| -> std::io::Result<Vec<u8>> {
        match p {
            // 仅 .mdl 在档→FUN_6f81ab30 还原重开=文本路。
            "Doodads\\A.mdl" => Ok(Vec::new()),
            _ => Err(std::io::Error::other("miss")),
        }
    };
    let mut pool = ModelPool::new();
    let a = pool.load(&mut src, "Doodads\\A.mdl");
    assert!(matches!(
        a.as_ref(),
        PoolEntry::Failed(ModelLoadError::TextMdlUnsupported(_))
    ));
    let b = pool.load(&mut src, "Doodads\\B.mdl");
    assert!(matches!(
        b.as_ref(),
        PoolEntry::Failed(ModelLoadError::NotFound(_))
    ));
    assert!(src.exists("Doodads\\A.mdl"));
    assert!(!src.exists("Doodads\\A.mdx"));
    assert_eq!(pool.len(), 2);
}

/// 安装根语料门（与 bin 前检同名表——ARCHIVE_OPEN_TABLE）。
fn install_ready() -> bool {
    let root = Path::new(CORPUS);
    root.join("Game.dll").is_file() && CASCADE.iter().all(|n| root.join(n).is_file())
}

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（game_client_entry 同法；序号
/// 唯一路径防并行互踩）。
fn booty_path() -> Option<PathBuf> {
    let mut archive = war3::mpq::Archive::open(&Path::new(CORPUS).join("war3.mpq")).ok()?;
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive.read_file(&crypt, b"(2)BootyBay.w3m").ok()?;
    let tmp = std::env::temp_dir().join(format!("w44d_booty_{}.w3m", std::process::id()));
    std::fs::write(&tmp, &blob).ok()?;
    Some(tmp)
}

/// 运行 game_client 子进程（WARP 配方：PATH 剥 Windows Kits），返回 (退出码, stdout)。
fn run_client(args: &[&str]) -> (i32, String) {
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_game_client"));
    cmd.args(args);
    if let Ok(path) = std::env::var("PATH") {
        let kept: Vec<PathBuf> = std::env::split_paths(&path)
            .filter(|p| !p.to_string_lossy().contains("Windows Kits"))
            .collect();
        if let Ok(joined) = std::env::join_paths(kept) {
            cmd.env("PATH", joined);
        }
    }
    let out = cmd.output().expect("game_client 子进程启动失败");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// 对局入口审计行（BootyBay headless smoke）：SCENE-GEOSET 既有钉值保持＋
/// SCENE-CLIFFMODEL 新行＝探针 BootyBay 钉值（requests/pool 行）。w44⑥：行尾
/// `band=blocked(transform-primitives)` 改为 `band=see-SCENE-CLIFFBAND`（放置·变换·吸附·
/// 发射序已由 `render_terrain_cliff_band` 套件验收；数值钉值不变）。
#[test]
fn game_client_entry_audit_lines() {
    if !corpus_ready() || !install_ready() {
        skip_env("缺安装根语料");
        return;
    }
    let Some(booty) = booty_path() else {
        skip_env("BootyBay 提取失败");
        return;
    };
    let (code, out) = run_client(&[
        "--headless",
        "--frames",
        "8",
        "--open-gate",
        "--credit",
        "64",
        "--datadir",
        CORPUS,
        "--map",
        booty.to_str().expect("临时路径 UTF-8"),
    ]);
    let _ = std::fs::remove_file(&booty);
    assert_eq!(code, 0, "EXIT=0（melee 完成态）：\n{out}");
    // w44② 既有钉值保持；SCENE-CLIFFMODEL 随 W12-2（FUN_6f72d1d0 4-角/格勘正）重钉。
    for needle in [
        "SCENE-GEOSET blocks=1152 slots=3875 emissions=2723 ground_textures=6 cells=192x96 p=64 rebuild=refs2,nonE4265",
        "SCENE-CLIFFMODEL requests=cliff20,ramp2393 skips=complex166,orient20 issues=0 pool=82 loaded=82 failed=0 asm-ok=82 asm-fail=0 band=see-SCENE-CLIFFBAND",
        "PRESENTED",
    ] {
        assert!(out.contains(needle), "缺结构化行 `{needle}`：\n{out}");
    }
    assert!(
        !out.contains("SCENE-CLIFFMODEL-UNRESOLVED"),
        "审计行不得落 unresolved：\n{out}"
    );
}
