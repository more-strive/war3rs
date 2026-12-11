//! 装载尾部角点法线刷新环验收（E-0298 六期 T/七期 V/事实③ 消费刀=w41 R2；
//! 装载形态按 E-0300 增补四 P 逐角坐标勘正=w42 第①轮。证据契约见
//! `.zcode/plans/worldrender-parity-ledger.md` w42 第①轮）。
//!
//! 1. 逐角坐标量化转录锚（FUN_6f733490 循环内 asm：DIV 余数=col/商=row →
//!    ×128+origin+32768 再 ×1/128 向零截断；BootyBay 原点角 X9=158/Y10=206
//!    =E-0249 探针锚）；
//! 2. decode_z 位算术锚（h14×0.25−2048）；
//! 3. 法线公式锚（装载形态邻差 dx=dy=256 手算对拍；合成退化输入不静默修正）；
//! 4. flat 合成例（内部角=(0,0,1)，零 NaN）；
//! 5. 三图逐角坐标+全图刷新 oracle（decode==origin+128×col/row 位级、零
//!    NaN、内部角单位长、flat 角独立计数对拍、双跑同哈希）；
//! 6. VA 锚与常量钉值。

#![allow(clippy::excessive_precision)]

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use war3::mapload::parse_w3e_terrain;
use war3::render::terrain_normal::{
    corner_normal, full_z_at, loadtail_normal_pass, pack_origin, quantize_corner_axis,
    CornerRecordLoad, CONST_LAYER_ADDENDUM, CONST_QUANT_BIAS, CONST_QUANT_SCALE, CONST_STEP_128,
    CONST_XY_OFFSET, CONST_Z_OFFSET, FN_CORNER_NORMAL, FN_FULLZ_THUNK, FN_HEIGHT_READ,
    FN_LOADTAIL_PASS, FN_NEIGHBORHOOD,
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
    // [0x6f95d80c]=00000043（E-0300 增补四 job q read_bytes）。
    assert_eq!(CONST_STEP_128.to_bits(), 0x4300_0000);
    assert_eq!(CONST_LAYER_ADDENDUM, -256.0);
    // 逐角坐标量化两常量字节钉值（E-0300 增补四 job q read_bytes）：
    // [0x6fa5954c]=00000047=32768.0、[0x6f952108]=0000003c=0.0078125。
    assert_eq!(CONST_QUANT_BIAS.to_bits(), 0x4700_0000);
    assert_eq!(CONST_QUANT_SCALE.to_bits(), 0x3C00_0000);
}

#[test]
fn corner_quantization_transcription_anchors() {
    // E-0249 探针锚：origin=(−12544.0, −6400.0) 原点角 → X9=158 / Y10=206。
    let (x9, y10) = pack_origin((-12544.0, -6400.0));
    assert_eq!((x9, y10), (158, 206));
    // 逐角：X9 取 DIV 余数（col=idx%width）、Y10 取商（row=idx/width），
    // 相邻角恒差 1（asm 0x6f73358d–0x6f733626：余数支 SHL 0x17、商支 SHL 0xe）。
    let tile = synth_tile(0x2000, 0, 0, 0, 0);
    let origin = (-12544.0f32, -6400.0f32);
    let at = |col: u32, row: u32| CornerRecordLoad::from_w3e(row * 193 + col, 193, &tile, origin);
    let (r00, r10, r01) = (at(0, 0), at(1, 0), at(0, 1));
    // rec0 位域直读：bits23-31=X9、bits14-22=Y10、bits0-13=h14。
    assert_eq!(r00.rec0 >> 23, 158);
    assert_eq!((r00.rec0 >> 14) & 0x1ff, 206);
    assert_eq!(r00.rec0 & 0x3fff, 0x2000);
    assert_eq!(r10.rec0 >> 23, 159);
    assert_eq!((r10.rec0 >> 14) & 0x1ff, 206);
    assert_eq!(r01.rec0 >> 23, 158);
    assert_eq!((r01.rec0 >> 14) & 0x1ff, 207);
    // 解码=角点世界坐标 128×(n−256)=origin+128×col/row（位级）。
    assert_eq!(r00.decode_x().to_bits(), (-12544.0f32).to_bits());
    assert_eq!(r00.decode_y().to_bits(), (-6400.0f32).to_bits());
    assert_eq!(r10.decode_x().to_bits(), (-12544.0f32 + 128.0).to_bits());
    assert_eq!(r10.decode_y().to_bits(), (-6400.0f32).to_bits());
    assert_eq!(r01.decode_x().to_bits(), (-12544.0f32).to_bits());
    assert_eq!(r01.decode_y().to_bits(), (-6400.0f32 + 128.0).to_bits());
    // Y 窗掩码 0x7fc000=bits14-22（Y10 域；掩码实义——七期 W 位号写法
    // 「bits10-22」与 h14 高 4 位交叠的措辞据此勘正，见 e0298 消费注记）：
    // 翻转 h14 高 4 位（bits10-13）不影响 Y 窗；翻转 Y10 低 4 位影响。
    let rec = r00;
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
    // 截断形：asm `(c×128+origin+32768)×1/128` 向零截断，≠ 旧式
    // `origin/128+256`。origin=−100.0（非 128 网格）→ trunc(255.21875)=255
    // （旧式=256）；origin=+100.0 → trunc(256.78125)=256。
    assert_eq!(pack_origin((-100.0, 100.0)), (255, 256));
    // 向零截断（非地板）：v=−0.5 → 0；v=+0.5 → 0。
    assert_eq!(quantize_corner_axis(0, -32832.0), 0);
    assert_eq!(quantize_corner_axis(0, -32704.0), 0);
    // 无符号偏移（CVTDQ2PD+修正表 {0,2^32}）：高位偏移不符号扩展——
    // offset=0x80000000 → ((2^31×128)+32768)/128 = 2^31+256 = 0x80000100
    // （符号扩展读法会给 256−2^31）。
    assert_eq!(quantize_corner_axis(0x8000_0000, 0.0), 0x8000_0100);
    // NaN/±inf → FUN_6f7712e0 0x6f77146b 门=0x8000000000000000（低 dword 0）。
    assert_eq!(quantize_corner_axis(0, f32::NAN), i64::MIN);
    assert_eq!(quantize_corner_axis(0, f32::INFINITY), i64::MIN);
    assert_eq!(quantize_corner_axis(0, f32::NEG_INFINITY), i64::MIN);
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
    // full_z 链式（w43①）：基面+bit0；角型加成=链计算（单记录无邻域 ⇒
    // 角字符='A'〔无 cliff 旗〕→加成 0——byte9 字面 'H'/'R' 不再参与）。
    let mut rec = mk(0x2000);
    rec.byte10 = 0x21;
    let grid = [rec];
    assert_eq!(
        full_z_at(&grid, 1, 0, 15),
        0.0 + 1.0 * 128.0 + CONST_LAYER_ADDENDUM
    );
    rec.byte9 = b'H';
    assert_eq!(full_z_at(&[rec], 1, 0, 15), 128.0 + CONST_LAYER_ADDENDUM);
    rec.byte9 = b'R';
    assert_eq!(full_z_at(&[rec], 1, 0, 15), 128.0 + CONST_LAYER_ADDENDUM);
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
    // （a）装载形态（逐角坐标）：基角 X9=158/Y10=206；A/B=X9 157/159 ⇒
    //     dx=128×2=256；D/C=Y10 205/207 ⇒ dy=256；z(A)=z(D)=0、z(B)=z(C)=1
    //     （h14 差 4=1.0）⇒ dz_x=dz_y=1.0。
    //     N = cross((256,0,1),(0,256,1)) = (−256, −256, 65536)。
    let base = mk(0x2000, 158, 206);
    let a = mk(0x2000, 157, 206);
    let b = mk(0x2004, 159, 206);
    let c = mk(0x2004, 158, 207);
    let d = mk(0x2000, 158, 205);
    let records = [a, base, b, d, c]; // 索引：0=a 1=base 2=b 3=d 4=c
    let zf = [0.0f32; 5]; // 合成记录无 cliff 旗 → 门假，z_full 不入式。
    let n = corner_normal(&records, 1, 0, 2, 4, 3, &zf);
    let inv = 1.0 / (256.0 * 256.0 + 256.0 * 256.0 + 65536.0 * 65536.0f32).sqrt();
    for i in 0..3 {
        let expect = [-256.0f32 * inv, -256.0 * inv, 65536.0 * inv][i];
        assert!(
            (n[i] - expect).abs() < 1e-5,
            "分量 {i}: {} vs {expect}",
            n[i]
        );
    }
    assert!(n.iter().all(|v| v.is_finite()), "装载形态法线有限");
    // （b）合成退化输入（X9/Y10 全同——装载形态不可达：相邻角恒差 1）：
    //     仅钉公式对 N≡0 不静默修正（inv=inf ⇒ out=NaN）。
    let same = mk(0x2000, 158, 206);
    let records0 = [same; 5];
    let zf0 = [0.0f32; 5];
    let n0 = corner_normal(&records0, 0, 0, 0, 0, 0, &zf0);
    assert!(
        n0[0].is_nan() && n0[1].is_nan() && n0[2].is_nan(),
        "合成退化输入 N≡0 ⇒ NaN（不静默修正）"
    );
}

#[test]
fn flat_synthetic_up_normal() {
    // 4×4 全同 tile（装载形态逐角坐标）：内部角 dx=dy=256、dz=0 ⇒
    // N=(−0,−0,65536) ⇒ ‖N‖=65536 ⇒ inv=1/65536 ⇒ out=(0,0,1)（z 分量位级
    // 1.0）。零 NaN。
    let tile = synth_tile(0x2000, 0, 0, 0, 0);
    let corners: Vec<CornerRecordLoad> = (0..16u32)
        .map(|i| CornerRecordLoad::from_w3e(i, 4, &tile, (-12544.0, -6400.0)))
        .collect();
    let out = loadtail_normal_pass(&corners, 4, 4, 15);
    // 边界 12 角=跳过（零初值）。
    assert_eq!(out[0], [0.0, 0.0, 0.0]);
    assert_eq!(out[3 * 4 + 3], [0.0, 0.0, 0.0]);
    // 内部 4 角=竖直朝上单位法线。
    for (idx, n) in out.iter().enumerate() {
        let (col, row) = (idx % 4, idx / 4);
        if col > 0 && row > 0 && col < 3 && row < 3 {
            assert_eq!(n[2].to_bits(), 1.0f32.to_bits(), "idx={idx}");
            assert_eq!(*n, [0.0, 0.0, 1.0], "idx={idx}");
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

/// 逐图统计：(NaN 角, 法线==(0,0,1) 角, 独立 flat5 角, 边界零初值角, 总角)。
type MapStats = (usize, usize, usize, usize, usize);

fn run_pass(maps: &[&str]) -> (u64, Vec<MapStats>) {
    let mut hasher = DefaultHasher::new();
    let mut stats = Vec::new();
    for (mi, name) in maps.iter().enumerate() {
        let (w3e, origin) = map_w3e(name, &format!("m{mi}"));
        let (w, h) = (w3e.width as usize, w3e.height as usize);
        // 逐角坐标：decode == origin + 128×col/row（位级）。原点在 128 网格
        // 上=语料事实（先断言，再要求解码等于真坐标）。
        for o in [origin.0, origin.1] {
            assert_eq!((o / 128.0).fract(), 0.0, "{name} 原点 {o} 应在 128 网格");
        }
        let corners: Vec<CornerRecordLoad> = w3e
            .tiles
            .iter()
            .enumerate()
            .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, w as u32, t, origin))
            .collect();
        for (i, c) in corners.iter().enumerate() {
            let (col, row) = (i % w, i / w);
            assert_eq!(
                c.decode_x().to_bits(),
                (origin.0 + 128.0 * col as f32).to_bits(),
                "{name} 角 {i} 世界 x"
            );
            assert_eq!(
                c.decode_y().to_bits(),
                (origin.1 + 128.0 * row as f32).to_bits(),
                "{name} 角 {i} 世界 y"
            );
        }
        let normals = loadtail_normal_pass(&corners, w, h, 15);
        let nan_count = normals
            .iter()
            .filter(|n| n[0].is_nan() || n[1].is_nan() || n[2].is_nan())
            .count();
        let flat = normals.iter().filter(|n| **n == [0.0, 0.0, 1.0]).count();
        let zero = normals.iter().filter(|n| **n == [0.0, 0.0, 0.0]).count();
        // 独立 flat5：基角与 A/B/C/D 五记录 (h14, byte10, byte9, cliff 门位)
        // 全同 ⇒ 五个 z 全等 ⇒ dz_x=dz_y=0 ⇒ 法线 (0,0,1)（与公式实现
        // 分立的 w3e 字段直读计数，不含高度式/叉积代码路径）。
        let key = |c: &CornerRecordLoad| (c.rec0 & 0x3fff, c.byte10, c.byte9, c.flags12 & 0x2);
        let mut flat5 = 0;
        for row in 1..h - 1 {
            for col in 1..w - 1 {
                let at = |cc: usize, rr: usize| &corners[rr * w + cc];
                let n = &normals[row * w + col];
                // 内部角：零 NaN+单位长（结构保证：dx≡dy≡256 ⇒ ‖N‖≥65536）。
                assert!(
                    n.iter().all(|v| v.is_finite()),
                    "{name} 内部角 ({col},{row}) NaN/inf"
                );
                let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                assert!(
                    (len - 1.0).abs() < 1e-5,
                    "{name} 内部角 ({col},{row}) 非单位长 {len}"
                );
                if key(at(col, row)) == key(at(col - 1, row))
                    && key(at(col, row)) == key(at(col + 1, row))
                    && key(at(col, row)) == key(at(col, row + 1))
                    && key(at(col, row)) == key(at(col, row - 1))
                {
                    flat5 += 1;
                    assert_eq!(*n, [0.0, 0.0, 1.0], "{name} 独立 flat5 角 ({col},{row})");
                }
            }
        }
        for n in &normals {
            n[0].to_bits().hash(&mut hasher);
            n[1].to_bits().hash(&mut hasher);
            n[2].to_bits().hash(&mut hasher);
        }
        stats.push((nan_count, flat, flat5, zero, normals.len()));
    }
    (hasher.finish(), stats)
}

/// 三图锚（w42 第①轮逐角坐标重写后首跑实测钉值；变动=语料或公式变更须
/// 复核）。旧钉值 {18145/36481/25281 NaN、hash aa4e2c28a5680d29} 随
/// E-0300 增补四 P 翻案作废（装载期 x/y 窗=逐角坐标，非原点常量）。
/// flat5 独立计数（key 含 byte10/byte9/门位，严于公式 flat）三图零命中
/// =语料事实（h14 全同的 3×3 邻域伴 byte10 差异）。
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
    // 钉值：图 → (NaN 角=0〔翻案后装载期零 NaN〕, 法线==(0,0,1) 角,
    // 独立 flat5 角, 边界零初值角=2w+2h−4, 总角)。
    let expect: &[MapStats] = &[
        (0, 10313, 0, 576, 18721), // BootyBay 193×97
        (0, 15200, 0, 768, 37249), // IceCrown 193×193
        (0, 11018, 0, 640, 25921), // Forestwalk 161×161
    ];
    assert_eq!(&s1, expect);
    assert_eq!(h1, 0x14a5_b31f_d893_45ef); // w43① 链式角型重钉（旧 49b49165… 作废）
}
