//! 装载尾部角点法线刷新环验收（E-0298 六期 T/七期 V/事实③ 消费刀，
//! w41 R2；证据契约见 `.zcode/plans/worldrender-parity-ledger.md` w41 第 2 轮）。
//!
//! 1. 原点量化 roundtrip（BootyBay X9=158/Y10=206 探针锚，E-0249）；
//! 2. decode_z 位算术锚（h14×0.25−2048）；
//! 3. 装载形态退化性（X 提取窗恒常量 ⇒ dx≡0，E-0298 九期 AB 主假说承载）；
//! 4. 三图全图刷新 oracle（公式重算双跑同哈希；NaN/±x 退化形如实计数）；
//! 5. flat 合成例（N=0 ⇒ inv=inf ⇒ out=NaN 不静默修正）；
//! 6. VA 锚与常量钉值。

#![allow(clippy::excessive_precision)]

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use war3::mapload::parse_w3e_terrain;
use war3::render::terrain_normal::{
    corner_normal, loadtail_normal_pass, pack_origin, CornerRecordLoad, CONST_LAYER_ADDENDUM,
    CONST_STEP_128, CONST_XY_OFFSET, CONST_Z_OFFSET, FN_CORNER_NORMAL, FN_FULLZ_THUNK,
    FN_HEIGHT_READ, FN_LOADTAIL_PASS, FN_NEIGHBORHOOD,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const MAPS: &[&str] = &["(2)BootyBay.w3m", "(12)IceCrown.w3m", "(3)Forestwalk.w3m"];

fn corpus_ready() -> bool {
    Path::new(CORPUS).join("war3.mpq").exists()
}

fn synth_tile(
    short_a: u16,
    short_b: u16,
    flag: u8,
    byte9: u8,
    byte10: u8,
) -> war3::mapload::w3e::W3eTileV11 {
    war3::mapload::w3e::W3eTileV11 {
        short_a,
        short_b,
        flag_byte: flag,
        byte9,
        byte10,
    }
}

#[test]
fn va_and_constant_anchors() {
    assert_eq!(FN_CORNER_NORMAL, 0x6f71_f570);
    assert_eq!(FN_NEIGHBORHOOD, 0x6f72_7b70);
    assert_eq!(FN_LOADTAIL_PASS, 0x6f73_cd30);
    assert_eq!(FN_HEIGHT_READ, 0x6f72_79d0);
    assert_eq!(FN_FULLZ_THUNK, 0x6f72_7a80);
    // [0x6fa59554]/[0x6fa59548] 字节钉值（E-0298 六期 T）。
    assert_eq!(CONST_XY_OFFSET.to_bits(), 0x47C0_0000);
    assert_eq!(CONST_Z_OFFSET.to_bits(), 0x45C0_0000);
    assert_eq!(CONST_STEP_128.to_bits(), 0x4300_0000);
    assert_eq!(CONST_LAYER_ADDENDUM, -256.0);
}

#[test]
fn origin_quantization_roundtrip_booty_bay() {
    // E-0249 探针锚：origin=(−12544.0, −6400.0) → X9=158 / Y10=206，
    // 引擎式重构 bx/by 逐位相等。
    let (x9, y10) = pack_origin((-12544.0, -6400.0));
    assert_eq!((x9, y10), (158, 206));
    let rec = CornerRecordLoad {
        rec0: (x9 << 23) | (0x1234 & 0x3fff) | (y10 << 14),
        rec1: 0,
        byte8: 0,
        byte9: 0,
        byte10: 0,
        flags12: 0,
    };
    assert_eq!(rec.decode_x().to_bits(), (-12544.0f32).to_bits());
    assert_eq!(rec.decode_y().to_bits(), (-6400.0f32).to_bits());
    // Y 窗掩码 0x7fc000=bits14-22（Y10 域；掩码实义——七期 W 位号写法
    // 「bits10-22」与 h14 高 4 位交叠的措辞据此勘正，见 e0298 消费注记）：
    // 翻转 h14 高 4 位（bits10-13）不影响 Y 窗；翻转 Y10 低 4 位影响。
    let rec2 = CornerRecordLoad {
        rec0: rec.rec0 ^ (0xF << 10),
        ..rec
    };
    assert_eq!(rec2.decode_y().to_bits(), rec.decode_y().to_bits());
    let rec3 = CornerRecordLoad {
        rec0: rec.rec0 ^ (0xF << 14),
        ..rec
    };
    assert_eq!(rec3.decode_x().to_bits(), rec.decode_x().to_bits());
    assert_ne!(rec3.decode_y().to_bits(), rec.decode_y().to_bits());
}

#[test]
fn decode_z_bit_arithmetic_anchor() {
    let mk = |h14: u32| CornerRecordLoad {
        rec0: h14 & 0x3fff,
        rec1: 0,
        byte8: 0,
        byte9: 0,
        byte10: 0,
        flags12: 0,
    };
    // 位变换 ≡ h14×0.25 − 2048.0（E-0249 FUN_6f7279d0 基面）。
    assert_eq!(mk(0).decode_z(), -2048.0);
    assert_eq!(mk(0x2000).decode_z(), 0.0);
    assert_eq!(mk(0x3fff).decode_z(), 0x3fff as f32 * 0.25 - 2048.0);
    // full_z 基面+bit0（'S' 档沿留 0.0）。
    let mut rec = mk(0x2000);
    rec.byte10 = 0x21;
    assert_eq!(rec.full_z(), 0.0 + 1.0 * 128.0 + CONST_LAYER_ADDENDUM);
    rec.byte9 = b'H';
    assert_eq!(rec.full_z(), 128.0 - 256.0 + 128.0);
    rec.byte9 = b'R';
    assert_eq!(rec.full_z(), 128.0 - 256.0 + 64.0);
}

#[test]
fn formula_transcription_anchors() {
    let mk = |h14: u32, x9: u32, y10: u32| CornerRecordLoad {
        rec0: (h14 & 0x3fff) | (y10 << 14) | (x9 << 23),
        rec1: 0,
        byte8: 0,
        byte9: 0,
        byte10: 0,
        flags12: 0,
    };
    // （a）装载形态（X9/Y10 全角同值=原点常量）：dx≡dy≡0 ⇒ N≡(0,0,0)
    // ⇒ inv=inf ⇒ out=NaN——主假说机械推论，如实承载不静默修正。
    let base = mk(0x2000, 158, 206);
    let a = mk(0x2004, 158, 206);
    let b = mk(0x2008, 158, 206);
    let c = mk(0x2004, 158, 206);
    let d = mk(0x2000, 158, 206);
    let n = corner_normal(&base, &a, &b, &c, &d);
    assert!(
        n[0].is_nan() && n[1].is_nan() && n[2].is_nan(),
        "装载形态 N≡0 ⇒ NaN"
    );
    // （b）编辑形态注入例（X9/Y10 窗邻差——真值域语义）：A x9=157、
    // B x9=159 ⇒ dx=128×2=256；D y10=205、C y10=207 ⇒ dy=256；
    // dz_x=dz_y=1.0（h14 差 4=1.0）。
    // N = cross((256,0,1),(0,256,1)) = (−256, −256, 65536)。
    let a2 = mk(0x2000, 157, 206);
    let b2 = mk(0x2004, 159, 206);
    let c2 = mk(0x2004, 158, 207);
    let d2 = mk(0x2000, 158, 205);
    let n2 = corner_normal(&base, &a2, &b2, &c2, &d2);
    let inv = 1.0 / (256.0 * 256.0 + 256.0 * 256.0 + 65536.0 * 65536.0f32).sqrt();
    for i in 0..3 {
        let expect = [-256.0f32 * inv, -256.0 * inv, 65536.0 * inv][i];
        assert!(
            (n2[i] - expect).abs() < 1e-5,
            "分量 {i}: {} vs {expect}",
            n2[i]
        );
    }
}

#[test]
fn flat_synthetic_nan_face_as_is() {
    // 4×4 全同记录（装载形态 X9/Y10 常量）⇒ N≡0 ⇒ inv=inf ⇒ NaN 如实。
    let tile = synth_tile(0x2000, 0, 0, 0, 0);
    let corners: Vec<CornerRecordLoad> = (0..16)
        .map(|i| CornerRecordLoad::from_w3e(i, &tile, (158, 206)))
        .collect();
    let out = loadtail_normal_pass(&corners, 4, 4);
    // 边界 12 角=跳过（零初值）。
    assert_eq!(out[0], [0.0, 0.0, 0.0]);
    assert_eq!(out[3 * 4 + 3], [0.0, 0.0, 0.0]);
    // 内部 4 角=NaN 面。
    for (idx, n) in out.iter().enumerate() {
        let col = idx % 4;
        let row = idx / 4;
        if col > 0 && row > 0 && col < 3 && row < 3 {
            assert!(n[0].is_nan(), "flat 内部角应 NaN：idx={idx}");
        }
    }
}

fn map_w3e(name: &str, tag: &str) -> (war3::mapload::w3e::W3eTerrain, (f32, f32)) {
    let src = Path::new(CORPUS).join("war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, name.as_bytes())
        .unwrap_or_else(|_| panic!("{name} 提取失败"));
    let safe = name.replace(['(', ')'], "_");
    let tmp: PathBuf = std::env::temp_dir().join(format!("tnorm_{tag}_{safe}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = war3::mapload::MapArchive::open(&tmp).expect("容器开档");
    let raw = map.read(b"war3map.w3e").expect("w3e 读取");
    let parsed = parse_w3e_terrain(&raw).expect("w3e 解析");
    let (a, b) = parsed.tail10.expect("v>10 原点");
    (parsed, (f32::from_bits(a), f32::from_bits(b)))
}

fn run_pass(maps: &[&str]) -> (u64, Vec<(usize, usize, usize, usize)>) {
    let mut hasher = DefaultHasher::new();
    let mut stats = Vec::new();
    for (mi, name) in maps.iter().enumerate() {
        let (w3e, origin) = map_w3e(name, &format!("m{mi}"));
        let (x9, y10) = pack_origin(origin);
        let corners: Vec<CornerRecordLoad> = w3e
            .tiles
            .iter()
            .enumerate()
            .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, t, (x9, y10)))
            .collect();
        // 装载形态退化性：X 提取窗恒常量 ⇒ 全图 dx≡0。
        let first_x = corners[0].decode_x().to_bits();
        assert!(
            corners.iter().all(|c| c.decode_x().to_bits() == first_x),
            "{name} X 窗应恒常量（装载形态主假说）"
        );
        let normals = loadtail_normal_pass(&corners, w3e.width as usize, w3e.height as usize);
        let nan_count = normals
            .iter()
            .filter(|n| n[0].is_nan() || n[1].is_nan() || n[2].is_nan())
            .count();
        let unit_x = normals
            .iter()
            .filter(|n| {
                n[1] == 0.0 && n[2] == 0.0 && ((n[0] - 1.0).abs() < 0.5 || (n[0] + 1.0).abs() < 0.5)
            })
            .count();
        let zero = normals.iter().filter(|n| **n == [0.0, 0.0, 0.0]).count();
        for n in &normals {
            n[0].to_bits().hash(&mut hasher);
            n[1].to_bits().hash(&mut hasher);
            n[2].to_bits().hash(&mut hasher);
        }
        stats.push((nan_count, unit_x, zero, normals.len()));
    }
    (hasher.finish(), stats)
}

/// 三图锚（首跑实测后钉值；变动=语料或公式变更须复核）。
#[test]
fn three_maps_loadtail_normal_oracle() {
    if !corpus_ready() {
        return;
    }
    // 双跑同哈希（确定性）。
    let (h1, s1) = run_pass(MAPS);
    let (h2, s2) = run_pass(MAPS);
    assert_eq!(h1, h2);
    assert_eq!(s1, s2);
    // 钉值（2026-11-20 首跑实测）：图 → (NaN 角, ±x 单位角, 零初值角
    // 〔=边界跳过，576/768/640 = 2w+2h−4〕, 总角)。装载形态主假说机械
    // 推论全量命中：NaN+边界零 == 总角（内部角全 NaN——dx≡dy≡0 ⇒ N≡0）。
    let expect: &[(usize, usize, usize, usize)] = &[
        (18145, 0, 576, 18721), // BootyBay 193×97
        (36481, 0, 768, 37249), // IceCrown 193×193
        (25281, 0, 640, 25921), // Forestwalk 161×161
    ];
    assert_eq!(&s1, expect);
    assert_eq!(h1, 0xaa4e_2c28_a568_0d29);
}
