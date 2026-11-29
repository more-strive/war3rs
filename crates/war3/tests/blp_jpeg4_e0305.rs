//! E-0305 BLP JPEG 路四分量分量序（原序 (B,G,R,A)）真语料锁——E-0235 刀4「Adobe 反相 CMYK、
//! alpha 恒 0xFF」读法勘误（2026-11-29 菜单台账第 69 节；用户报「水面一闪一闪」根因）。
//!
//! 证据（`docs/evidence/e0305.md`；探针 `evidence/parsers/probe_e0305_blp_jpeg4.py` v2 摘要 23/23）：
//! - 同一翻页帧的两种编码：`Textures\ocean_h.03.blp`（kind=0 JPEG 路）对
//!   `UI\Glues\MainMenu\MainMenu3d_exp\ocean_h.03.blp`（kind=1 调色板路）——映射件 M1
//!   （R=c2, G=c1, B=c0, A=c3，文件域原序）逐像素差 1.61，旧读法差 44.15（R、B 各错 65）。
//! - jpeg-decoder 0.3.2 对无 Adobe 标记的四分量流输出 `255−原值` ⇒ 产品取
//!   `R=255−c2`、`G=255−c1`、`B=255−c0`、`A=255−c3`（c＝库输出）。
//! - 全链普查：JPEG 路 5,019 件全部四分量、零 Adobe APP14、零三分量。
//!
//! 语料门：`testdata/WarcraftIIIFrozenThrone` 缺失＝skip-with-reason（套件惯例）。

mod common;

use std::path::Path;

use war3::blp::{self, Pixels};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::rgba8_payload;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn open(name: &str) -> Option<Archive> {
    let p = Path::new(INSTALL).join(name);
    if !p.is_file() {
        println!("SKIP blp_jpeg4_e0305: corpus missing ({INSTALL})");
        return None;
    }
    Some(Archive::open(&p).expect("archive"))
}

fn read(arc: &mut Archive, crypt: &CryptTable, name: &str) -> Vec<u8> {
    arc.read_file(crypt, name.as_bytes())
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn decode_rgba(raw: &[u8], mip: u32) -> (u32, u32, Vec<u8>) {
    let surface = war3::assetflow::decode_blp_bytes(raw, mip).expect("decode");
    let (w, h) = (surface.width, surface.height);
    let rgba = rgba8_payload(&surface.pixels, mip).expect("payload");
    (w, h, rgba)
}

fn mean_rgba(rgba: &[u8]) -> [f64; 4] {
    let n = (rgba.len() / 4) as f64;
    let mut s = [0f64; 4];
    for px in rgba.chunks_exact(4) {
        for c in 0..4 {
            s[c] += px[c] as f64;
        }
    }
    s.map(|v| v / n)
}

fn px(rgba: &[u8], w: usize, x: usize, y: usize) -> [u8; 4] {
    let o = (y * w + x) * 4;
    [rgba[o], rgba[o + 1], rgba[o + 2], rgba[o + 3]]
}

/// 调色板路 mip0 的文件域参照（不经过产品调色板路）：调色板 256×4B（B,G,R,A 序）＋索引平面
/// ＋（tag 3/4 且 alpha 深度 8）alpha 平面。
struct PaletteRef {
    w: usize,
    h: usize,
    rgb: Vec<[f32; 3]>,
    alpha: Option<Vec<u8>>,
}

fn palette_reference(raw: &[u8]) -> PaletteRef {
    let h = blp::Header::parse(raw).expect("header");
    assert_eq!(h.kind, 1, "参照件须为调色板路");
    let pal = &raw[0x9C..0x9C + 1024];
    let n = (h.width * h.height) as usize;
    let off = h.mip_offsets[0] as usize;
    let seg = &raw[off..off + h.mip_lengths[0] as usize];
    let rgb: Vec<[f32; 3]> = seg[..n]
        .iter()
        .map(|&ix| {
            let e = &pal[ix as usize * 4..ix as usize * 4 + 3];
            [e[2] as f32, e[1] as f32, e[0] as f32]
        })
        .collect();
    let alpha = if h.alpha_depth == 8 && (3..=4).contains(&h.tag) {
        Some(seg[n..n * 2].to_vec())
    } else {
        None
    };
    PaletteRef {
        w: h.width as usize,
        h: h.height as usize,
        rgb,
        alpha,
    }
}

fn mad(rgb: &[[f32; 3]], rgba: &[u8], swap_rb: bool) -> (f64, [f64; 3]) {
    assert_eq!(rgb.len(), rgba.len() / 4);
    let mut sum = [0f64; 3];
    for (r, p) in rgb.iter().zip(rgba.chunks_exact(4)) {
        let got = if swap_rb {
            [p[2] as f32, p[1] as f32, p[0] as f32]
        } else {
            [p[0] as f32, p[1] as f32, p[2] as f32]
        };
        for c in 0..3 {
            sum[c] += (got[c] - r[c]).abs() as f64;
        }
    }
    let n = rgb.len() as f64;
    let per = sum.map(|v| v / n);
    (per.iter().sum::<f64>() / 3.0, per)
}

const JPEG_FRAME: &str = "Textures\\ocean_h.03.blp";
const PALETTE_FRAME: &str = "UI\\Glues\\MainMenu\\MainMenu3d_exp\\ocean_h.03.blp";

/// 验收①：同一翻页帧的 JPEG 路版（产品路径解码）对调色板路版（文件域参照）——逐通道差在 JPEG
/// 有损噪声级、红蓝互换后差 >40、alpha 平面统计一致。
#[test]
fn ocean_frame3_jpeg_matches_palette_twin() {
    let Some(mut arc) = open("War3x.mpq") else {
        return;
    };
    let crypt = CryptTable::new();
    let jpeg = read(&mut arc, &crypt, JPEG_FRAME);
    let pal = read(&mut arc, &crypt, PALETTE_FRAME);
    assert_eq!(
        (jpeg.len(), hex(&common::sha256(&jpeg))[..16].to_owned()),
        (32570, "e1551382134fc1ee".to_owned()),
        "JPEG 路帧身份（E-0305 事实②）"
    );
    assert_eq!(
        (pal.len(), hex(&common::sha256(&pal))[..16].to_owned()),
        (175942, "5a4bfce1e64652c1".to_owned()),
        "调色板路帧身份"
    );
    assert_eq!(blp::Header::parse(&jpeg).unwrap().kind, 0);
    assert!(!blp::has_adobe_app14(&blp::jpeg_stream(&jpeg, 0).unwrap()));
    let (w, h, rgba) = decode_rgba(&jpeg, 0);
    assert_eq!((w, h), (256, 256));
    let reference = palette_reference(&pal);
    assert_eq!((reference.w, reference.h), (256, 256));
    let (m, per) = mad(&reference.rgb, &rgba, false);
    assert!(
        m < 2.5 && per.iter().all(|v| *v < 3.0),
        "映射件 M1 对调色板路同帧：mean={m:.2} per={per:?}"
    );
    let (ms, _) = mad(&reference.rgb, &rgba, true);
    assert!(ms > 40.0, "红蓝互换后差 {ms:.2}（旧读法签名）");
    let mean = mean_rgba(&rgba);
    for (got, want) in mean.iter().zip([24.2, 61.9, 89.7, 254.0]) {
        assert!((got - want).abs() < 1.5, "均值 {mean:?}");
    }
    let alpha_ref = reference.alpha.as_ref().expect("参照 alpha 平面");
    let a_mean_ref = alpha_ref.iter().map(|v| *v as f64).sum::<f64>() / alpha_ref.len() as f64;
    assert!(
        (mean[3] - a_mean_ref).abs() < 1.0,
        "alpha 均值 {} vs 参照 {a_mean_ref:.2}",
        mean[3]
    );
    let a_min = rgba.chunks_exact(4).map(|p| p[3]).min().unwrap();
    assert!(a_min >= 240, "alpha 最小值 {a_min}");
}

/// 验收②：色相与 alpha 锚——Blue_Glow2 蓝（旧锚同点取 R/B 互换值）、Albatross 抠图轮廓、
/// Ice_Natural01 右下角透明。
#[test]
fn colour_and_alpha_anchors() {
    let Some(mut war3) = open("war3.mpq") else {
        return;
    };
    let Some(mut war3x) = open("War3x.mpq") else {
        return;
    };
    let crypt = CryptTable::new();
    let (w, _h, glow) = decode_rgba(&read(&mut war3, &crypt, "Textures\\Blue_Glow2.blp"), 0);
    assert_eq!(w, 32);
    for ((x, y), want) in [
        ((0usize, 0usize), [2, 0, 1]),
        ((1, 0), [2, 0, 0]),
        ((2, 0), [1, 0, 0]),
        ((16, 16), [97, 95, 137]),
        ((31, 0), [1, 0, 2]),
        ((0, 31), [1, 0, 2]),
        ((31, 31), [1, 0, 1]),
        ((20, 10), [14, 12, 89]),
    ] {
        let got = px(&glow, w as usize, x, y);
        assert_eq!([got[0], got[1], got[2]], want, "Blue_Glow2 ({x},{y})");
        assert_eq!(got[3], 0xff, "Blue_Glow2 ({x},{y}) alpha");
    }
    let mean = mean_rgba(&glow);
    assert!(
        mean[2] > mean[0] + 20.0,
        "Blue_Glow2 蓝通道高出红通道 20 以上：{mean:?}"
    );

    let (w, h, bird) = decode_rgba(&read(&mut war3x, &crypt, "Textures\\Albatross.blp"), 0);
    assert_eq!((w, h), (256, 128));
    let mean = mean_rgba(&bird);
    for (got, want) in mean.iter().zip([78.0, 88.0, 82.8, 217.7]) {
        assert!((got - want).abs() < 0.6, "Albatross 均值 {mean:?}");
    }
    assert_eq!(px(&bird, 256, 0, 0)[3], 227, "Albatross 左上角 alpha");
    assert_eq!(px(&bird, 256, 255, 0)[3], 120, "Albatross 右上角 alpha");
    assert_eq!(px(&bird, 256, 0, 127)[3], 227, "Albatross 左下角 alpha");
    assert_eq!(px(&bird, 256, 255, 127)[3], 227, "Albatross 右下角 alpha");
    assert_eq!(px(&bird, 256, 128, 64)[3], 255, "Albatross 中心 alpha");
    let a: Vec<u8> = bird.chunks_exact(4).map(|p| p[3]).collect();
    assert!(a.contains(&0) && a.iter().filter(|v| **v < 255).count() * 5 > a.len());

    let (w, h, ice) = decode_rgba(&read(&mut war3x, &crypt, "Textures\\Ice_Natural01.blp"), 0);
    assert_eq!((w, h), (256, 256));
    let mean = mean_rgba(&ice);
    for (got, want) in mean.iter().zip([46.1, 110.8, 124.4, 253.4]) {
        assert!((got - want).abs() < 0.6, "Ice_Natural01 均值 {mean:?}");
    }
    assert_eq!(px(&ice, 256, 255, 255)[3], 0, "Ice_Natural01 右下角 alpha");
}

/// mip 链同映射：mip1 均值贴 mip0、蓝大于红；分量原序在各级一致。
#[test]
fn mip_chain_follows_the_same_mapping() {
    let Some(mut arc) = open("War3x.mpq") else {
        return;
    };
    let crypt = CryptTable::new();
    let raw = read(&mut arc, &crypt, JPEG_FRAME);
    let m0 = mean_rgba(&decode_rgba(&raw, 0).2);
    let (w, h, m1) = decode_rgba(&raw, 1);
    assert_eq!((w, h), (128, 128));
    let m1 = mean_rgba(&m1);
    for c in 0..3 {
        assert!((m1[c] - m0[c]).abs() < 4.0, "mip1 {m1:?} vs mip0 {m0:?}");
    }
    assert!(m1[2] > m1[0] + 40.0);
}

/// 普查（产品路径）：两主档全部 JPEG 路（kind=0）.blp 皆无 Adobe APP14，抽样解码皆落
/// `Pixels::Bgra`（E-0305 事实⑥）。
#[test]
fn corpus_jpeg_path_has_no_adobe_and_decodes_to_bgra() {
    let crypt = CryptTable::new();
    let mut total = 0usize;
    let mut decoded = 0usize;
    for archive_name in ["war3.mpq", "War3x.mpq"] {
        let Some(mut arc) = open(archive_name) else {
            return;
        };
        let list = arc.read_file(&crypt, b"(listfile)").expect("(listfile)");
        let names: Vec<String> = String::from_utf8_lossy(&list)
            .split(|c| c == '\r' || c == '\n')
            .filter(|n| n.to_ascii_lowercase().ends_with(".blp"))
            .map(str::to_owned)
            .collect();
        for (i, name) in names.iter().enumerate() {
            let Ok(data) = arc.read_file(&crypt, name.as_bytes()) else {
                continue;
            };
            if data.len() < 0xA4 || &data[..4] != b"BLP1" {
                continue;
            }
            let header = blp::Header::parse(&data).unwrap();
            if header.kind == 1 {
                continue;
            }
            total += 1;
            let stream = blp::jpeg_stream(&data, 0).expect("jpeg stream");
            assert!(
                !blp::has_adobe_app14(&stream),
                "{archive_name}!{name}: 带 Adobe APP14（E-0305 普查：全库零命中）"
            );
            if i % 97 == 0 {
                let surface = war3::assetflow::decode_blp_bytes(&data, 0).expect("decode");
                assert!(
                    matches!(surface.pixels, Pixels::Bgra(_)),
                    "{archive_name}!{name}: 四分量应转 Bgra"
                );
                decoded += 1;
            }
        }
    }
    assert!(
        total > 5000,
        "JPEG 路总数 {total}（E-0051 计数：war3 3935−1015＋War3x 2536−353＝5103）"
    );
    assert!(decoded >= 40, "抽样解码数 {decoded}");
}

/// `has_adobe_app14` 标记扫描：无长度标记跳过、SOS 即止、Adobe 段识别。
#[test]
fn adobe_marker_scan_on_synthetic_streams() {
    let seg = |marker: u8, body: &[u8]| {
        let mut v = vec![0xFF, marker];
        v.extend_from_slice(&((body.len() as u16 + 2).to_be_bytes()));
        v.extend_from_slice(body);
        v
    };
    // Adobe APP14：'Adobe'＋版本 2B＋ flags1k0 2B＋flags2k0 2B＋transform 1B＝12B 段体。
    let adobe = seg(0xEE, b"Adobe\x00\x64\x00\x00\x00\x00\x00");
    assert_eq!(adobe.len(), 16);
    let base = |mut body: Vec<u8>| {
        let mut s = vec![0xFF, 0xD8];
        s.extend_from_slice(&[0xFF, 0xD8]); // 重复 SOI 当独立标记跳过
        s.extend_from_slice(&seg(0xE0, &[0u8; 14]));
        s.append(&mut body);
        s.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x00, 0x3F, 0x00]);
        s.extend_from_slice(&[0x12, 0x34, 0xFF, 0x00, 0x56]);
        s
    };
    assert!(!blp::has_adobe_app14(&base(Vec::new())));
    assert!(!blp::has_adobe_app14(&base(seg(
        0xEE,
        b"Adobf\x00\x64\x00\x00\x00\x00\x00"
    ))));
    assert!(blp::has_adobe_app14(&base(adobe)));
    // SOS 之后（熵码段内）出现的不算。
    let mut late = base(Vec::new());
    late.extend_from_slice(&seg(0xEE, b"Adobe\x00\x64\x00\x00\x00\x00\x00"));
    assert!(!blp::has_adobe_app14(&late));
}

/// 旧读法回归钉：同一像素上「Adobe 反相式 R=(255−c)(255−K)/255」与现行映射在 alpha 深度 8 的
/// 件上分道——现行保留 alpha（Albatross 非不透明像素 >20%），色相 R/B 互换。
#[test]
fn old_adobe_reading_is_gone() {
    let Some(mut arc) = open("War3x.mpq") else {
        return;
    };
    let crypt = CryptTable::new();
    let (_w, _h, bird) = decode_rgba(&read(&mut arc, &crypt, "Textures\\Albatross.blp"), 0);
    assert!(bird.chunks_exact(4).any(|p| p[3] == 0), "alpha 不再恒 0xFF");
    let (_w, _h, ocean) = decode_rgba(&read(&mut arc, &crypt, JPEG_FRAME), 0);
    let mean = mean_rgba(&ocean);
    assert!(mean[2] > mean[0] + 50.0, "海面帧为蓝：{mean:?}");
}
