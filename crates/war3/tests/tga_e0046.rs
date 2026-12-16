//! TGA 分支解码验收（E-0046 消费·纹理面收尾刀，2026-11-16）。
//!
//! 消费证据：`FUN_6f6f0260` TGA 分支体级（e0046-loader 摘要——头字段
//! w@12/h@14/bpp@16/desc@17、bit5 行序翻转、4 字节/像素 BGRA 恒等拷贝环、
//! 24bpp `FUN_6f0549c0(0)` 特判）+ 后缀表 `0x6fa53854`=`".tga\0.blp\0"`。
//! 合成面=结构承载（32bpp 翻转两态·α8 声明门/24bpp α 扩展/错误面/footer
//! 容忍）；真档段=War3x.mpq `PathTextures` 两件（语料普查 2026-11-16：War3x
//! 64 名 PathTextures 族；war3.mpq 319 名档案实存异写本机直取未通=消费注记
//! 在 e0046.md），(listfile) 大小写不敏感解析（spritelayers_e0233 同配方），
//! 语料缺失 skip-with-reason 不伪造。
//!
//! **32/伪8 裁决钉值（TGA-DECODE-ADJ-EV·2026-12-16）**：装载体 bpp==24 门
//! （反编译 `if (local_40 == '\x18') FUN_6f0549c0(0)`）→32bpp 源 α 保留；
//! 自证门 bpp−α==24 全形（R130 32bpp·R131 补全 24bpp）→32bpp 唯一放行形=α8、
//! 24bpp 唯一放行形=α0＋矛盾归一形 α8（0x8720012e 报告＋清声明·引擎非致命）、
//! α∈{1..7} 两 bpp 同拒 0xf720007d 同码。

use std::path::Path;

use war3::mpq::{crypt::CryptTable, Archive};
use war3::tga::{decode, TgaError};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

// ─────────────────────────
// 合成面：头字段/翻转/扩展
// ─────────────────────────

/// 合成 TGA 字节（未压缩真彩；`pixels` BGRA 或 BGR 源行主序）。
fn synth_tga(w: u16, h: u16, bits: u8, descriptor: u8, pixels: &[u8]) -> Vec<u8> {
    let mut d = vec![0u8; 18];
    d[2] = 2; // imgtype=2 未压缩真彩
    d[12..14].copy_from_slice(&w.to_le_bytes());
    d[14..16].copy_from_slice(&h.to_le_bytes());
    d[16] = bits;
    d[17] = descriptor;
    d.extend_from_slice(pixels);
    d
}

/// 32bpp 自底向上（desc bit5=0·α 深度声明 8＝自证门放行形）：目的行=
/// height−1−row（拷贝环翻转体）；**源 α 保留**（装载体 bpp==24 门下 32bpp
/// 不经 FUN_6f055540 剥离＝裁决真形·拷贝环 `dst[3]=src[3]`）。
#[test]
fn synth_32bpp_bottom_to_top_flips() {
    // 行0=红（BGRA [0,0,255,0x42]）行1=蓝（[255,0,0,0x77]）——α 源值非
    // 0xFF，保留面可判别（0xFF 重承载假形即红）。
    let row0 = [0u8, 0, 255, 0x42, 0, 0, 255, 0x42];
    let row1 = [255u8, 0, 0, 0x77, 255, 0, 0, 0x77];
    let mut px = row0.to_vec();
    px.extend_from_slice(&row1);
    let d = synth_tga(2, 2, 32, 0x08, &px);
    let img = decode(&d).expect("解码");
    assert_eq!((img.width, img.height), (2, 2));
    assert_eq!(img.bgra.len(), 16);
    // dst 行0=源行1（蓝·α=0x77 保留）、dst 行1=源行0（红·α=0x42 保留）。
    assert_eq!(&img.bgra[0..8], &row1, "翻转：dst 行0=源行1");
    assert_eq!(&img.bgra[8..16], &row0, "翻转：dst 行1=源行0");
}

/// 32bpp 自顶向下（desc bit5=1·α8 声明）：原序直通（拷贝环直通支）＋源 α 保留。
#[test]
fn synth_32bpp_top_to_bottom_is_identity() {
    let row0 = [0u8, 0, 255, 0x42, 0, 0, 255, 0x42];
    let row1 = [255u8, 0, 0, 0x77, 255, 0, 0, 0x77];
    let mut px = row0.to_vec();
    px.extend_from_slice(&row1);
    let d = synth_tga(2, 2, 32, 0x28, &px);
    let img = decode(&d).expect("解码");
    assert_eq!(&img.bgra[0..8], &row0, "bit5=1：dst 行0=源行0");
    assert_eq!(&img.bgra[8..16], &row1);
    assert_eq!(img.bgra[3], 0x42, "源 α 保留（行0·非 0xFF 重承载）");
    assert_eq!(img.bgra[11], 0x77, "源 α 保留（行1）");
}

/// 32bpp 须声明 α 深度 8（自证门 bpp−α==0x18·`FUN_6f055a20` 增补二；分发器
/// 返 0→`FUN_6f6f0260` 无输出＝反编译 `iVar5` 门）。32/α0 与 α∈{1..7} 拒。
#[test]
fn synth_32bpp_requires_alpha8_declaration() {
    let px = [0u8, 0, 255, 255, 255, 0, 0, 255];
    for desc in [0x00u8, 0x20, 0x23, 0x27] {
        let d = synth_tga(2, 1, 32, desc, &px);
        assert_eq!(
            decode(&d),
            Err(TgaError::FormatSelfCheckFailed {
                bits: 32,
                alpha_depth: desc & 0xF
            }),
            "32bpp α 声明 {desc:#x} 拒（0xf720007d 同码）"
        );
    }
}

/// 24bpp：`FUN_6f0549c0(0)` 特判后进同一 4 字节拷贝环——α=0xFF 承载声明
/// （模块头注记：转换体未逐，不透明承载；语料 desc alpha 位=0 相容）。
#[test]
fn synth_24bpp_expands_opaque_alpha() {
    let px = [1u8, 2, 3, 10, 20, 30];
    let d = synth_tga(2, 1, 24, 0x20, &px);
    let img = decode(&d).expect("解码");
    assert_eq!(img.bgra, [1, 2, 3, 0xFF, 10, 20, 30, 0xFF]);
}

/// 24bpp 自证门补全（R131·同门零新证据）：desc 低 4 位∈{1..7} 拒
/// （bpp−α≠0x18·0xf720007d 同码）；低 4 位==8＝头解析矛盾归一形（引擎
/// FUN_6f055090 尾段 0x8720012e 报告＋清声明→按 α0 装载·非致命）——
/// decode() 无报告通道按清声明后同形承载＝接受且 α=0xFF（与引擎同输出）。
#[test]
fn synth_24bpp_self_check_faces() {
    let px = [1u8, 2, 3, 4, 5, 6];
    for depth in [1u8, 3, 5, 7] {
        let d = synth_tga(2, 1, 24, 0x20 | depth, &px);
        assert_eq!(
            decode(&d),
            Err(TgaError::FormatSelfCheckFailed {
                bits: 24,
                alpha_depth: depth
            }),
            "24bpp α 声明 {depth} 拒（0xf720007d 同码）"
        );
    }
    let d = synth_tga(2, 1, 24, 0x28, &px);
    let img = decode(&d).expect("24bpp 矛盾头归一形（α8 声明·清声明后装载）");
    assert_eq!(img.bgra, [1, 2, 3, 0xFF, 4, 5, 6, 0xFF]);
}

/// 尾部附加字节容忍（真档 WallFountain 26 字节 TGA 2.0 footer 形态同构）：
/// 拷贝环只消费 `18+idlen+w×h×bytes`。
#[test]
fn synth_trailing_bytes_ignored() {
    let mut d = synth_tga(1, 1, 24, 0x20, &[9, 8, 7]);
    d.extend_from_slice(&[0xAAu8; 26]);
    let img = decode(&d).expect("解码");
    assert_eq!(img.bgra, [9, 8, 7, 0xFF]);
}

// ─────────────────────────
// 合成面：错误六态（结构化拒绝）
// ─────────────────────────

#[test]
fn synth_error_faces_stay_structured() {
    // 头不足 18。
    assert_eq!(
        decode(&[0u8; 17]),
        Err(TgaError::HeaderTooShort { len: 17 })
    );
    // 色映射（cmtype=1）零证据=拒。
    let mut d = synth_tga(1, 1, 24, 0, &[0, 0, 0]);
    d[1] = 1;
    assert_eq!(
        decode(&d),
        Err(TgaError::ColorMapUnsupported { color_map_type: 1 })
    );
    // RLE（imgtype=10）零证据=拒（引擎拷贝环仅线性未压缩相容）。
    let mut d = synth_tga(1, 1, 24, 0, &[0, 0, 0]);
    d[2] = 10;
    assert_eq!(
        decode(&d),
        Err(TgaError::ImageTypeUnsupported { image_type: 10 })
    );
    // 16bpp 打包位布局零证据=拒（E-0046 未决同域）。
    let mut d = synth_tga(1, 1, 16, 0, &[0, 0]);
    d[2] = 2;
    assert_eq!(
        decode(&d),
        Err(TgaError::BitsPerPixelUnsupported { bits: 16 })
    );
    // 像素区截断。
    let d = synth_tga(2, 2, 24, 0, &[0u8; 9]);
    assert_eq!(
        decode(&d),
        Err(TgaError::PixelDataOverrun { need: 12, have: 9 })
    );
    // 零尺寸。
    let d = synth_tga(0, 1, 24, 0, &[]);
    assert_eq!(decode(&d), Err(TgaError::ZeroSize));
}

// ─────────────────────────
// 真档段（War3x.mpq PathTextures 族）
// ─────────────────────────

/// (listfile) 大小写不敏感解析（spritelayers_e0233 同配方）。
fn extract_ci(arch_name: &str, wanted: &str) -> Option<Vec<u8>> {
    let p = Path::new(INSTALL).join(arch_name);
    let mut arch = match Archive::open(&p) {
        Ok(a) => a,
        Err(_) => return None,
    };
    let crypt = CryptTable::new();
    let list = arch.read_file(&crypt, b"(listfile)").ok()?;
    let names = String::from_utf8_lossy(&list).replace("\r\n", "\n");
    let stored = names
        .split('\n')
        .map(str::trim)
        .find(|n| n.eq_ignore_ascii_case(wanted))?
        .to_string();
    arch.read_file(&crypt, stored.as_bytes()).ok()
}

/// 真档锚一：`PathTextures\2x2Cyan.tga`——2×2 24bpp desc=0 全青
/// （源 BGR (255,255,0)=青；全同色→翻转不可分=格式面锚）。
#[test]
fn corpus_2x2_cyan_pinned() {
    let Some(d) = extract_ci("War3x.mpq", r"PathTextures\2x2Cyan.tga") else {
        eprintln!("skip-with-reason: War3x.mpq PathTextures\\2x2Cyan.tga extract failed");
        return;
    };
    assert_eq!(d.len(), 56, "真档长度（18 头+2×2×3 像素+26 TGA footer）");
    assert_eq!(d[2], 2, "imgtype=2 未压缩真彩");
    assert_eq!(
        (
            u16::from_le_bytes([d[12], d[13]]),
            u16::from_le_bytes([d[14], d[15]])
        ),
        (2, 2),
        "w×h 钉值"
    );
    assert_eq!(d[16], 24, "bpp=24（FUN_6f0549c0 特判域）");
    assert_eq!(d[17] & 0x20, 0, "desc bit5=0（自底向上）");
    let img = decode(&d).expect("解码");
    assert_eq!((img.width, img.height), (2, 2));
    assert_eq!(img.bgra.len(), 16);
    // 全青：BGR(255,255,0)→BGRA [255,255,0,255]×4。
    assert!(
        img.bgra.chunks(4).all(|p| p == [255, 255, 0, 255]),
        "全青像素（α=0xFF 承载）"
    );
}

/// 真档锚二：`PathTextures\12x12WallFountain.tga`——12×12 24bpp desc=0
/// **翻转真档锚**（源行0=黑×2+洋红带×8+黑×2、源行11=全黑；dst 行0=源行11）。
#[test]
fn corpus_wall_fountain_flip_anchor() {
    let Some(d) = extract_ci("War3x.mpq", r"PathTextures\12x12WallFountain.tga") else {
        eprintln!("skip-with-reason: War3x.mpq PathTextures\\12x12WallFountain.tga extract failed");
        return;
    };
    assert_eq!(d.len(), 476, "真档长度（18+12×12×3+26 footer）");
    assert_eq!(
        (
            u16::from_le_bytes([d[12], d[13]]),
            u16::from_le_bytes([d[14], d[15]])
        ),
        (12, 12),
        "w×h 钉值"
    );
    assert_eq!(d[16], 24);
    assert_eq!(d[17] & 0x20, 0, "desc bit5=0（自底向上→翻转）");
    // 源行钉值（探针 2026-11-16 双跑在案）：行0=黑×2+洋红×8+黑×2、行11=全黑。
    let src = |row: usize, px: usize| -> [u8; 3] {
        let off = 18 + (row * 12 + px) * 3;
        [d[off], d[off + 1], d[off + 2]]
    };
    assert_eq!(src(0, 2), [255, 0, 255], "源行0 BGR 洋红");
    assert_eq!(src(11, 0), [0, 0, 0], "源行11 全黑");
    let img = decode(&d).expect("解码");
    assert_eq!(img.bgra.len(), 12 * 12 * 4);
    // dst 行0=源行11（全黑，α=0xFF）；dst 行11=源行0（黑×2+洋红×8+黑×2）。
    for px in 0..12 {
        assert_eq!(
            &img.bgra[px * 4..px * 4 + 4],
            &[0, 0, 0, 0xFF],
            "dst 行0=源行11（翻转体真档承载）px{px}"
        );
    }
    let dst_row11: Vec<[u8; 4]> = (0..12)
        .map(|px| {
            let o = (11 * 12 + px) * 4;
            img.bgra[o..o + 4].try_into().expect("行内切片")
        })
        .collect();
    let black = [0u8, 0, 0, 0xFF];
    let magenta = [255u8, 0, 255, 0xFF];
    assert_eq!(dst_row11[0], black);
    assert_eq!(dst_row11[1], black);
    for px in 2..10 {
        assert_eq!(dst_row11[px], magenta, "dst 行11=源行0 洋红带 px{px}");
    }
    assert_eq!(dst_row11[10], black);
    assert_eq!(dst_row11[11], black);
}
