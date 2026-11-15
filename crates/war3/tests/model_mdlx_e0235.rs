//! MDL/MDLX 模型解析验收（E-0235 消费刀·刀1：容器+六节全链——真档
//! `MainMenu3d.mdx` 锚+合成错误面；`crates/war3/src/model.rs` 模块档头
//! 证据声明为契约）。
//!
//! 语料锚（真档 `UI\Glues\MainMenu\MainMenu3d\MainMenu3d.mdx`，2142419B，
//! sha256 `cc2f5bc7…89bf6a`，python 外部真值对拍）：16 分节声明序/VERS=800/
//! MODL 头（名/包围盒/尾 150）/SEQS 4（Stand×2+Stand Alternate+Morph
//! Alternate，nonLooping=1 仅 Morph）/GLBS 37/TEXS 33（首三路径+旗 3）/
//! PIVT 417。

use std::path::Path;

mod common;

use common::sha256;
use war3::model::{parse, MdlxError, SectionTag};
use war3::mpq::{crypt::CryptTable, Archive};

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

/// 真档提取（缺席=skip-with-reason）。
fn menuscene_from_mpq() -> Option<Vec<u8>> {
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
    assert_eq!(hex(&sha256(&data)), MDLX_SHA256, "MainMenu3d.mdx SHA-256");
    Some(data)
}

/// 真档全链锚（分节表+六节字段）。
#[test]
fn menuscene_full_parse_anchors() {
    let data = match menuscene_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let model = parse(&data).expect("MainMenu3d.mdx 解析");
    // 分节声明序（16 节；容器级节含区间）。
    let order: Vec<SectionTag> = model.sections.iter().map(|s| s.tag).collect();
    assert_eq!(
        order,
        vec![
            SectionTag::Vers,
            SectionTag::Modl,
            SectionTag::Seqs,
            SectionTag::Glbs,
            SectionTag::Mtls,
            SectionTag::Texs,
            SectionTag::Txan,
            SectionTag::Geos,
            SectionTag::Geoa,
            SectionTag::Bone,
            SectionTag::Lite,
            SectionTag::Help,
            SectionTag::Pivt,
            SectionTag::Pre2,
            SectionTag::Cams,
            SectionTag::Evts,
        ],
        "16 分节声明序（真档锚）"
    );
    // 区间对账：区间连续且覆盖全档（8B 头+载荷步进）。
    assert_eq!(model.sections[0].start, 12, "首节载荷起点");
    assert_eq!(
        model.sections.last().unwrap().end,
        MDLX_LEN,
        "末节尾==全档长（走查对账）"
    );
    // VERS。
    assert_eq!(model.version, Some(800), "VERS=800（真档锚）");
    // MODL 头。
    let h = model.header.as_ref().expect("MODL 头");
    assert_eq!(h.name, "MainMenu3d");
    assert_eq!(h.path, "");
    assert_eq!(h.scalar, 0.0);
    assert_eq!(
        h.bounds_min,
        [-51864.19921875, -29875.80078125, -4882.6201171875],
        "包围盒低角（真档锚）"
    );
    assert_eq!(
        h.bounds_max,
        [34801.5, 31632.30078125, 7945.35986328125],
        "包围盒高角（真档锚）"
    );
    assert_eq!(h.trailing, 150);
    // SEQS 4。
    let names: Vec<&str> = model.sequences.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["Stand", "Stand", "Stand Alternate", "Morph Alternate"],
        "四序列名（真档锚）"
    );
    assert_eq!(model.sequences[0].interval, (0, 16667));
    assert_eq!(model.sequences[1].interval, (19833, 36500));
    assert_eq!(model.sequences[2].interval, (36933, 53600));
    assert_eq!(model.sequences[3].interval, (67700, 69767));
    assert_eq!(model.sequences[0].non_looping, 0);
    assert_eq!(model.sequences[3].non_looping, 1, "Morph Alternate 非循环");
    assert_eq!(model.sequences[0].extent, 53134.8984375);
    // GLBS 37。
    assert_eq!(model.global_sequences.len(), 37, "GLBS 37（真档锚）");
    assert_eq!(
        &model.global_sequences[..6],
        &[144967, 46333, 31700, 10400, 6200, 0]
    );
    // TEXS 33。
    assert_eq!(model.textures.len(), 33, "TEXS 33（真档锚）");
    assert_eq!(model.textures[0].replaceable, 0);
    assert_eq!(
        model.textures[0].path,
        "ui\\Glues\\MainMenu\\MainMenu3d\\Wetrock1.blp"
    );
    assert_eq!(
        model.textures[1].path,
        "ui\\Glues\\MainMenu\\MainMenu3d\\Dirt1.blp"
    );
    assert_eq!(model.textures[2].path, "Textures\\Dirt2c.blp");
    assert_eq!(model.textures[0].flags, 3, "贴图旗=3（平铺族；真档锚）");
    // PIVT 417。
    assert_eq!(model.pivots.len(), 417, "PIVT 417（真档锚）");
    // 刀2 面（GEOS/MTLS/CAMS 全链；真档锚）。
    assert_eq!(model.geosets.len(), 33, "GEOS 33 集");
    let tot_v: usize = model.geosets.iter().map(|g| g.positions.len()).sum();
    let tot_i: usize = model.geosets.iter().map(|g| g.indices.len()).sum();
    assert_eq!(tot_v, 9307, "顶点总数（真档锚）");
    assert_eq!(tot_i, 27324, "条带索引总数（真档锚）");
    let g0 = &model.geosets[0];
    assert_eq!(g0.positions.len(), 378);
    assert_eq!(g0.indices.len(), 2040);
    assert_eq!(g0.matrix_indices.len(), 378, "GNDX=每顶点骨索引（真档锚）");
    assert_eq!(g0.uv_sets.len(), 1);
    assert_eq!(g0.uv_sets[0].len(), 378);
    assert_eq!(g0.primitive_types, vec![4], "PTYP=4=条带（E-0234 表同域）");
    // 刀3 配对锚（三源定谳：消费体 FUN_6f749c10+双档越界零反例）。
    for (i, g) in model.geosets.iter().enumerate() {
        assert!(
            (g.material_index() as usize) < model.materials.len(),
            "geoset#{i} 材质索引 {} 越界（配对回归）",
            g.material_index()
        );
    }
    assert_eq!(g0.material_index(), 1, "g0 材质 1（真档尾值锚；Dirt1 链）");
    assert_eq!(model.materials.len(), 31, "MTLS 31 材质（48B/件精确）");
    assert!(model.materials.iter().all(|m| m.layers.len() == 1));
    assert_eq!(model.materials[0].layers[0].texture_id, 0);
    assert_eq!(model.materials[0].layers[0].alpha_f32, 1.0);
    assert_eq!(model.materials[0].layers[0].uv_slot, 0xffff_ffff);
    assert_eq!(model.cameras.len(), 1);
    let cam = &model.cameras[0];
    assert_eq!(cam.name, "Camera01");
    assert_eq!(cam.fov, 0.5403019785881042);
    assert_eq!(cam.unknown_f32, 35000.0);
    assert_eq!(
        cam.position,
        [3119.43994140625, 139.8249969482422, 157.781005859375]
    );
    assert_eq!(
        cam.target,
        [1241.800048828125, 104.37100219726562, 140.00599670410156]
    );
    assert_eq!(
        model.pivots[0],
        [-618.7739868164062, 395.0350036621094, -35.410499572753906]
    );
}

/// 错误面（合成档；装载头/分节门语义）。
#[test]
fn synthetic_error_faces() {
    // 魔数门。
    assert_eq!(parse(b"MDLZ...."), Err(MdlxError::NotBinaryModel));
    assert_eq!(parse(b""), Err(MdlxError::NotBinaryModel));
    // 头截断。
    assert_eq!(
        parse(b"MDLX\x00\x00"),
        Err(MdlxError::Truncated { offset: 4 })
    );
    // VERS 长度门（原版 len!=4 报错）。
    let bad_vers = b"MDLXVERS\x08\x00\x00\x00\x00\x00\x00\x00".to_vec();
    // 注：len=8 越过长度门后在 VERS 门挂——构造 8B 载荷。
    let mut v = b"MDLXVERS\x08\x00\x00\x00".to_vec();
    v.extend_from_slice(&[0u8; 8]);
    assert_eq!(
        parse(&v),
        Err(MdlxError::InvalidVersLength { length: 8 }),
        "VERS len!=4"
    );
    // SEQS 整除门。
    let mut s = b"MDLXSEQS\x05\x00\x00\x00".to_vec();
    s.extend_from_slice(&[0u8; 5]);
    assert_eq!(
        parse(&s),
        Err(MdlxError::NonIntegralSequences { length: 5 })
    );
    // GLBS 整除门。
    let mut g = b"MDLXGLBS\x02\x00\x00\x00".to_vec();
    g.extend_from_slice(&[0u8; 2]);
    assert_eq!(
        parse(&g),
        Err(MdlxError::NonIntegralGlobalSequences { length: 2 })
    );
    // TEXS 整除门。
    let mut t = b"MDLXTEXS\x03\x00\x00\x00".to_vec();
    t.extend_from_slice(&[0u8; 3]);
    assert_eq!(parse(&t), Err(MdlxError::NonIntegralTextures { length: 3 }));
    // 节长越界（length 超余量）。
    let o = b"MDLXVERS\xff\xff\x00\x00".to_vec();
    assert!(matches!(
        parse(&o),
        Err(MdlxError::SectionLengthOverrun { tag, .. }) if tag == 0x5352_4556
    ));
}

/// 未知标记=Warning 跳段不致命（分派尾臂语义）；最小有效档（VERS+未知节）。
#[test]
fn unknown_tag_skips_and_minimal_parse() {
    let mut m = b"MDLXVERS\x04\x00\x00\x00".to_vec();
    m.extend_from_slice(&800u32.to_le_bytes());
    m.extend_from_slice(b"ZZZZ\x04\x00\x00\x00");
    m.extend_from_slice(&[1, 2, 3, 4]);
    let model = parse(&m).expect("未知节跳段=可解析");
    assert_eq!(model.version, Some(800));
    assert_eq!(model.sections.len(), 2);
    assert_eq!(model.sections[1].tag, SectionTag::Unknown(0x5a5a_5a5a));
    assert_eq!(model.sections[1].start, 24, "未知节载荷起点（4+8+4+8）");
    assert_eq!(model.sections[1].end, 28);
}

/// MODL 长度门 + 正常最小 MODL。
#[test]
fn modl_length_gate_and_fields() {
    let mut bad = b"MDLXMODL\x04\x00\x00\x00".to_vec();
    bad.extend_from_slice(&[0u8; 4]);
    assert_eq!(parse(&bad), Err(MdlxError::InvalidModlLength { length: 4 }));
    // 最小 MODL（0x174 载荷：名/路径 NUL 清零）。
    let mut m = b"MDLXMODL\x74\x01\x00\x00".to_vec();
    let mut payload = vec![0u8; 0x174];
    payload[..3].copy_from_slice(b"abc");
    let (name_off, path_off) = (0, 0x50);
    payload[path_off..path_off + 2].copy_from_slice(b"xy");
    payload[0x50 + 0x104..0x50 + 0x104 + 4].copy_from_slice(&1.5f32.to_le_bytes());
    let tail = payload.len() - (0x50 + 0x104 + 4);
    for i in 0..(tail / 4) {
        let off = 0x50 + 0x104 + 4 + i * 4;
        let bytes: [u8; 4] = if i < 3 {
            (-(i as f32)).to_le_bytes()
        } else if i < 6 {
            ((i as f32) * 10.0).to_le_bytes()
        } else {
            7u32.to_le_bytes()
        };
        payload[off..off + 4].copy_from_slice(&bytes);
    }
    m.extend_from_slice(&payload);
    let _ = (name_off,);
    let model = parse(&m).expect("MODL 解析");
    let h = model.header.expect("头");
    assert_eq!(h.name, "abc");
    assert_eq!(h.path, "xy");
    assert_eq!(h.scalar, 1.5);
    assert_eq!(h.bounds_min, [0.0, -1.0, -2.0]);
    assert_eq!(h.bounds_max, [30.0, 40.0, 50.0]);
    assert_eq!(h.trailing, 7);
}
