//! 引擎 TGA 装载核验收（E-0046 增补一–五消费·TGA-FULL-W 写码刀，2026-12-16）。
//!
//! 消费证据：`docs/evidence/e0046.md` 增补一（FUN_6f0549c0/6f0548c0/6f055540/
//! 6f055340）、增补二（FUN_6f055410/6f055220/6f0552e0/6f055a20/6f0551e0/
//! 6f054c60/分发器）、增补三（FUN_6f055090/6f054ed0/6f054aa0）、增补四（码族
//! 全谱/FUN_6f055600）；权威面＝详情档具体节。消费窗零 REA job。
//!
//! 验收向量＝合成面向真字节机械取得：`evidence/parsers/uc_emu32.py` 分段小
//! 向量执行（工作件 `.local/tga-full-w/seg1..4_*.py`＋`seg*_out.txt`，四段
//! 8/8、13/13、12/12、12/12 PASS 双跑在档；护栏：分段单实例、commit 余量
//! ≥10GB 开跑）。钉值机械引用＝uc 读数；链路流（头解析/分发器/装载体/
//! getter）＝登记文站级转录＋合成输入结构化断言。**手抄转录·未机械对拍**
//! 面：FUN_6f0552e0 尺寸站写向（任务记录未决②）、FUN_6f055410 tell−尺寸
//! ==−1 门（Storm!265 语义沿留·门不承载）、报错族头解析站序（登记文站级）。
//!
//! 引擎域承载（TGA-DECODE-ADJ-EV 裁决后形·2026-12-16）：自证门只放行
//! bpp−α==24 两形（24/α0·32/α8）；装载体 bpp==0x18 门（`FUN_6f6f0260` 反
//! 编译 `if (local_40 == '\x18') FUN_6f0549c0(0)` 在档 raw job-9egq＋
//! `FUN_6f195b50` census 无装载体站）——32/α8 源 α 链级保留＝与
//! [`war3::tga::decode`] 同真形（TGA-FULL-W 勘误候选①裁定：对 decode() 面
//! =不成立·对 decode_engine 面=成立并落码修正）。`FUN_6f055540` 剥离支=体级
//! uc V2a/V2c/V2d 在档保留，链级经门后不可达；0xf7200082＝体级码（链级经门
//! 后仅 getter 0xf720007d 复用面可达）。

use std::path::Path;

use war3::mpq::{crypt::CryptTable, Archive};
use war3::tga::{decode, decode_engine, decode_engine_ctx, TgaEngineError};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 合成 TGA 头 18 字节（域映射＝ctx `[+0x8]` 起直通镜像·增补三）。
#[allow(clippy::too_many_arguments)]
fn header(
    id_len: u8,
    cmtype: u8,
    code: u8,
    origin: u16,
    mlen: u16,
    depth: u8,
    w: u16,
    h: u16,
    bpp: u8,
    desc: u8,
) -> [u8; 18] {
    let mut d = [0u8; 18];
    d[0] = id_len;
    d[1] = cmtype;
    d[2] = code;
    d[3..5].copy_from_slice(&origin.to_le_bytes());
    d[5..7].copy_from_slice(&mlen.to_le_bytes());
    d[7] = depth;
    d[12..14].copy_from_slice(&w.to_le_bytes());
    d[14..16].copy_from_slice(&h.to_le_bytes());
    d[16] = bpp;
    d[17] = desc;
    d
}

fn err_code(e: &TgaEngineError) -> u32 {
    e.code().expect("引擎码族成员")
}

// ─────────────────────────
// 报错码族（增补四「域报错码族全谱」·14 码钉值）
// ─────────────────────────

#[test]
fn engine_error_family_codes_pinned() {
    // （变体，登记码值）全谱；0xf7200081＝连续段空洞零在档（不建模）。
    let family: [(TgaEngineError, u32); 14] = [
        (TgaEngineError::RlePixelOverflow, 0xf720_0077),
        (TgaEngineError::NoImageData, 0xf720_0078),
        (TgaEngineError::BlackAndWhiteUnsupported, 0xf720_007a),
        (TgaEngineError::ReservedImageType, 0xf720_007b),
        (TgaEngineError::BitsPerPixel16, 0xf720_007c),
        (TgaEngineError::FormatSelfCheckFailed, 0xf720_007d),
        (TgaEngineError::StreamNotAttached, 0xf720_007e),
        (TgaEngineError::PixelBufferEmpty, 0xf720_007f),
        (TgaEngineError::ColorMapTypeInvalid, 0xf720_0080),
        (TgaEngineError::AlphaDepthInvalid, 0xf720_0082),
        (TgaEngineError::CompressedCodeInLoadBody, 0xf720_0083),
        (TgaEngineError::ColorMapTypeMismatch, 0xf720_0084),
        (TgaEngineError::AlphaDepthZeroMismatch, 0x8720_012d),
        (TgaEngineError::HeadAlphaContradiction, 0x8720_012e),
    ];
    for (v, code) in family {
        assert_eq!(err_code(&v), code, "码值钉值 {v:?}");
        assert!(!v.reason().is_empty(), "短名非空 {v:?}");
    }
    assert_eq!(
        TgaEngineError::Truncated { need: 1, have: 0 }.code(),
        None,
        "Truncated＝产品侧承载（非引擎码族）"
    );
}

// ─────────────────────────
// 头解析（FUN_6f055090·增补三）
// ─────────────────────────

#[test]
fn head_parse_color_map_type_gate_and_truncation() {
    // 色映射类型 >1 → 0xf7200080（站 0x6f055102）。
    let d = header(0, 2, 1, 0, 2, 24, 1, 1, 8, 0x08).to_vec();
    assert_eq!(
        decode_engine(&d).err(),
        Some(TgaEngineError::ColorMapTypeInvalid),
        "cmtype>1 门"
    );
    // 头不足 18 字节 → 源流截断（产品承载 P4）。
    let e = decode_engine(&[0u8; 17]).err();
    assert!(
        matches!(e, Some(TgaEngineError::Truncated { .. })),
        "短头→Truncated：{e:?}"
    );
    // 零尺寸：分配面退化→buffer 空→0xf720007f（FUN_6f054e90 双体复用）。
    let d = header(0, 0, 2, 0, 0, 0, 0, 0, 24, 0x00).to_vec();
    assert_eq!(
        decode_engine(&d).err(),
        Some(TgaEngineError::PixelBufferEmpty),
        "零尺寸→0xf720007f"
    );
}

#[test]
fn head_parse_id_segment_skipped_and_contradiction_reported() {
    let px = [1u8, 2, 3, 10, 20, 30];
    // id 段 3 字节跳过（游标前进 id_len）→ 像素区起点=18+3（FUN_6f0551e0）。
    let mut d = header(3, 0, 2, 0, 0, 0, 2, 1, 24, 0x20).to_vec();
    d.extend_from_slice(&[0xAA, 0xBB, 0xCC]); // id 段
    d.extend_from_slice(&px);
    let img = decode_engine(&d).expect("id 段跳过装载");
    assert_eq!(img.bgra, [1, 2, 3, 0xFF, 10, 20, 30, 0xFF]);
    // 矛盾头归一：bpp==24∧α==8 → 报 0x8720012e＋清声明（站级·增补三尾段）
    // ＋装载照常按 24/α0。
    let d = header(0, 0, 2, 0, 0, 0, 1, 1, 24, 0x08)
        .iter()
        .copied()
        .chain(px.iter().copied())
        .collect::<Vec<u8>>();
    let (_, ctx) = decode_engine_ctx(&d, 0x3).expect("矛盾头归一后装载");
    assert_eq!(
        ctx.reports,
        vec![0x8720_012e],
        "矛盾头非致命报告序（Storm!465 承载）"
    );
    assert_eq!(ctx.color_map_type, 0, "清声明后 α 域=0");
}

// ─────────────────────────
// α 深度归一各支（FUN_6f055540·uc seg2 对拍钉值）
// ─────────────────────────

#[test]
fn alpha_depth_32bpp_a8_chain_preserves_alpha() {
    // 32/α8（自证门放行形）：装载体 bpp==0x18 门（FUN_6f6f0260 反编译）下
    // 不经 FUN_6f055540 剥离——装载臂 ebx=0 原样 4B/px，拷贝环 dst[3]=src[3]
    // ＝源 α 保留（TGA-DECODE-ADJ-EV 裁决落码；FUN_6f055540 剥离支=体级
    // uc V2a 在档·链级不可达）。
    let mut d = header(0, 0, 2, 0, 0, 0, 1, 2, 32, 0x08).to_vec();
    d.extend_from_slice(&[10, 20, 30, 40, 50, 60, 70, 80]);
    let img = decode_engine(&d).expect("32/α8 装载");
    // desc bit5=0 → 翻转：dst 行0=源行1（源 α 0x40/0x80 原样）。
    assert_eq!(
        img.bgra,
        [50, 60, 70, 80, 10, 20, 30, 40],
        "32/α8 源 α 保留（装载体 bpp==24 门·裁决真形）"
    );
}

/// 裁决落码回归：32/α8 引擎链与 `FUN_6f6f0260` 转录面（decode）同图逐字节
/// 相等（α 保留真形两面一致·TGA-DECODE-ADJ-EV）。
#[test]
fn engine_32bpp_a8_matches_decode_alpha_preserved() {
    let mut d = header(0, 0, 2, 0, 0, 0, 2, 2, 32, 0x28).to_vec();
    let row0 = [10u8, 20, 30, 0x42, 40, 50, 60, 0x77];
    let row1 = [70u8, 80, 90, 0x11, 100, 110, 120, 0x22];
    d.extend_from_slice(&row0);
    d.extend_from_slice(&row1);
    let engine = decode_engine(&d).expect("引擎链 32/α8");
    let legacy = decode(&d).expect("转录面 32/α8");
    assert_eq!(engine, legacy, "32/α8 两链同图逐字节（α 保留）");
    // desc=0x28 bit5=1 直通：dst 行0=源行0；α 源值原样。
    assert_eq!(engine.bgra[3], 0x42, "源 α 保留（非 0xFF 重承载）");
    assert_eq!(engine.bgra[7], 0x77);
}

#[test]
fn alpha_depth_self_check_faces() {
    // 32/α0：bpp−α=32≠24 → 0xf720007d（FUN_6f055a20 非 16bpp 分派）。
    let d = header(0, 0, 2, 0, 0, 0, 1, 1, 32, 0x00).to_vec();
    assert_eq!(
        decode_engine(&d).err(),
        Some(TgaEngineError::FormatSelfCheckFailed),
        "32/α0 自证拒（0xf720007d）"
    );
    // 16bpp：bpp==0x10 专属 → 0xf720007c（增补二 16bpp 拒绝码实证）。
    let d = header(0, 0, 2, 0, 0, 0, 1, 1, 16, 0x00).to_vec();
    assert_eq!(
        decode_engine(&d).err(),
        Some(TgaEngineError::BitsPerPixel16),
        "16bpp 专属拒（0xf720007c）"
    );
    // bpp=27∧α=3：自证 27−3=24 放行→装载臂 ebx=0 原样→装载体 bpp==0x18 门
    // 不过→getter bpp≠0x20 → 0xf720007d（真链形：FUN_6f6f0260 门/FUN_6f195b50
    // 无站两面同形；0xf7200082=体级码·uc V2d 在档·链级经门后不可达）。
    let mut d = header(0, 0, 2, 0, 0, 0, 1, 1, 27, 0x03).to_vec();
    d.extend_from_slice(&[0u8; 4]);
    assert_eq!(
        decode_engine(&d).err(),
        Some(TgaEngineError::FormatSelfCheckFailed),
        "bpp27/α3 getter 自证拒（0xf720007d 复用·真链形）"
    );
    // bpp=8 灰度（码 2）：自证 8−0=8≠24 → 0xf720007d。
    let d = header(0, 0, 2, 0, 0, 0, 1, 1, 8, 0x00).to_vec();
    assert_eq!(
        decode_engine(&d).err(),
        Some(TgaEngineError::FormatSelfCheckFailed),
        "灰度自证拒"
    );
    // 24bpp∧α=3：自证 24−3=21≠24 → 0xf720007d（R131 同门补全·引擎面）。
    let d = header(0, 0, 2, 0, 0, 0, 1, 1, 24, 0x03).to_vec();
    assert_eq!(
        decode_engine(&d).err(),
        Some(TgaEngineError::FormatSelfCheckFailed),
        "24bpp/α3 自证拒（0xf720007d）"
    );
}

// ─────────────────────────
// 未压缩臂（码 2·FUN_6f055340）与既有 decode 同图逐字节相等
// ─────────────────────────

#[test]
fn uncompressed_24bpp_matches_decode_byte_equal() {
    let px = [
        1u8, 2, 3, 10, 20, 30, // 源行0
        40, 50, 60, 70, 80, 90, // 源行1
    ];
    for desc in [0x00u8, 0x20] {
        let mut d = header(0, 0, 2, 0, 0, 0, 2, 2, 24, desc).to_vec();
        d.extend_from_slice(&px);
        let engine = decode_engine(&d).expect("引擎链装载");
        let legacy = decode(&d).expect("FUN_6f6f0260 转录装载");
        assert_eq!(
            engine, legacy,
            "24bpp 未压缩同图逐字节相等（desc=0x{desc:02x}）"
        );
    }
    // 尾部 footer 容忍（真档 26 字节 TGA 2.0 footer 形态同构）。
    let mut d = header(0, 0, 2, 0, 0, 0, 2, 2, 24, 0x00).to_vec();
    d.extend_from_slice(&px);
    d.extend_from_slice(&[0xAAu8; 26]);
    assert_eq!(
        decode_engine(&d).expect("引擎链 footer 容忍"),
        decode(&d).expect("转录面 footer 容忍"),
        "footer 容忍同图"
    );
}

// ─────────────────────────
// RLE 臂与解码核（码 10·FUN_6f055410/6f055220·uc seg3 对拍钉值）
// ─────────────────────────

#[test]
fn rle_literal_and_run_arms_expand() {
    // 字面支：bl+1 像素一次性 memcpy（站 0x6f055296·uc V3a）。
    let mut d = header(0, 0, 10, 0, 0, 0, 2, 1, 24, 0x00).to_vec();
    d.extend_from_slice(&[0x01, 10, 20, 30, 40, 50, 60]);
    let (img, ctx) = decode_engine_ctx(&d, 0x3).expect("RLE 字面装载");
    assert_eq!(
        img.bgra,
        [10, 20, 30, 0xFF, 40, 50, 60, 0xFF],
        "字面 2 像素"
    );
    assert_eq!(ctx.format_code, 2, "完成尾格式码 10→2（站 0x6f0552b1）");
    // 游程支：(bl&0x7F)+1 次重复单像素（站 0x6f055273·uc V3b）。
    let mut d = header(0, 0, 10, 0, 0, 0, 2, 1, 24, 0x00).to_vec();
    d.extend_from_slice(&[0x81, 7, 8, 9]);
    let img = decode_engine(&d).expect("RLE 游程装载");
    assert_eq!(
        img.bgra,
        [7, 8, 9, 0xFF, 7, 8, 9, 0xFF],
        "游程 ×2（0x81→2 次）"
    );
    // 混合：字面 1＋游程 2（uc V3c）。
    let mut d = header(0, 0, 10, 0, 0, 0, 3, 1, 24, 0x00).to_vec();
    d.extend_from_slice(&[0x00, 1, 2, 3, 0x81, 4, 5, 6]);
    let img = decode_engine(&d).expect("RLE 混合装载");
    assert_eq!(
        img.bgra,
        [1, 2, 3, 0xFF, 4, 5, 6, 0xFF, 4, 5, 6, 0xFF],
        "混合（字面1+游程2）"
    );
}

#[test]
fn rle_overflow_reports_f7200077_and_code_stays() {
    // 字面 3 像素 > w×h=2 → 0xf7200077（站 0x6f0552c3·uc V3d）＋格式码不减。
    let mut d = header(0, 0, 10, 0, 0, 0, 2, 1, 24, 0x00).to_vec();
    d.extend_from_slice(&[0x02, 9, 9, 9, 9, 9, 9, 9, 9, 9]);
    let e = decode_engine(&d).err();
    assert_eq!(
        e,
        Some(TgaEngineError::RlePixelOverflow),
        "RLE 像素溢出（0xf7200077）"
    );
    // 游程溢出同码（uc V3f）。
    let mut d = header(0, 0, 10, 0, 0, 0, 2, 1, 24, 0x00).to_vec();
    d.extend_from_slice(&[0x83, 1, 2, 3]);
    assert_eq!(
        decode_engine(&d).err(),
        Some(TgaEngineError::RlePixelOverflow),
        "游程溢出同码"
    );
}

#[test]
fn rle_source_exhaustion_is_product_truncation() {
    // 块提前耗尽：引擎 memcpy 对块尾无界读（语义未证·P4）——产品 Truncated。
    let mut d = header(0, 0, 10, 0, 0, 0, 2, 1, 24, 0x00).to_vec();
    d.extend_from_slice(&[0x01, 10, 20, 30]); // 只够 1 像素
    let e = decode_engine(&d).err();
    assert!(
        matches!(e, Some(TgaEngineError::Truncated { .. })),
        "RLE 源耗尽→Truncated（产品承载）：{e:?}"
    );
}

// ─────────────────────────
// 色映射装载与展开（码 1/9·FUN_6f0552e0/6f054c60·uc seg4 对拍钉值）
// ─────────────────────────

/// 合成色映射 TGA（码 1 未压缩索引；desc α=8＝引擎自洽形——ebx=0 原始索引
/// 直入展开核；α=0 形经装载臂 α 交错后展开核读步长错位＝引擎域怪癖域·沿留
/// 不钉）。
fn cmap_tga(code: u8, indices: &[u8], cmap: &[u8]) -> Vec<u8> {
    let mlen = (cmap.len() / 3) as u16;
    let mut d = header(0, 1, code, 1, mlen, 24, 1, 2, 8, 0x08).to_vec();
    d.extend_from_slice(cmap);
    d.extend_from_slice(indices);
    d
}

#[test]
fn cmap_load_and_expand_pinned() {
    // 链形：分发 idx1→[+9]==1 门→二级分发→装载臂（ebx=0）→展开核（origin
    // 减·项步长 3·目标 32）→装载体 bpp==0x18 门不过（展开核尾段 bpp:=0x20）
    // →getter（uc V4a/V4c 钉值链·TGA-DECODE-ADJ-EV 裁决后真链形）。
    let d = cmap_tga(1, &[1, 2], &[10, 20, 30, 40, 50, 60]);
    let (img, ctx) = decode_engine_ctx(&d, 0x3).expect("色映射装载");
    // 展开核输出 [10,20,30,0, 40,50,60,0]（拷贝宽=项步长·尾字节=分配承载
    // 0·uc V4c；FUN_6f195b50 真链无装载体站→无 0xFF 重承载。Storm!401 归零
    // 语义沿留＝尾字节真值沿留，本钉=转录分配形）→翻转（desc bit5=0：dst
    // 行0=源行1）。
    assert_eq!(
        img.bgra,
        [40, 50, 60, 0x00, 10, 20, 30, 0x00],
        "色映射展开（origin=1：索引 1,2→entry0,entry1·尾字节分配承载）"
    );
    assert_eq!(ctx.format_code, 2, "尾段 [+0xA]:=2（word 0x200 交叠）");
    assert_eq!(ctx.color_map_type, 0, "尾段 [+9]:=0");
    assert_eq!(ctx.cmap_len, 0, "尾段 [+0xD]:=0");
    assert!(ctx.cmap_table.is_empty(), "尾段 [+0x40]:=0（free 承载）");
    assert_eq!(ctx.size_field, 8, "展开核尾段 w×h×目标字节");
}

#[test]
fn cmap_rle_code9_decodes_then_expands() {
    // 码 9：先解 RLE（完成尾 9→1）再展开（增补二「码 9 先解 RLE 再展开」；
    // 展开门=位1∧码==1）。
    let d = cmap_tga(9, &[0x01, 1, 2], &[10, 20, 30, 40, 50, 60]);
    let (img, ctx) = decode_engine_ctx(&d, 0x3).expect("色映射 RLE 装载");
    assert_eq!(img.bgra, [40, 50, 60, 0x00, 10, 20, 30, 0x00], "码 9 同图");
    assert_eq!(ctx.format_code, 2, "码 9→RLE 完成尾 1→展开尾段 2");
}

#[test]
fn cmap_type_gates() {
    // 码 1/9 子格式门：cmtype≠1 → 0xf7200084（分发器 idx1 门）。
    let d = header(0, 0, 1, 0, 2, 24, 1, 2, 8, 0x08).to_vec();
    assert_eq!(
        decode_engine(&d).err(),
        Some(TgaEngineError::ColorMapTypeMismatch),
        "码 1 无色映射（0xf7200084）"
    );
}

// ─────────────────────────
// 分发器码族拒绝面（增补一/二/四）
// ─────────────────────────

#[test]
fn dispatcher_reject_faces_pinned() {
    // 码 0 无图 → 0xf7200078（站 0x6f054f97）。
    let d = header(0, 0, 0, 0, 0, 0, 1, 1, 24, 0x00).to_vec();
    assert_eq!(
        decode_engine(&d).err(),
        Some(TgaEngineError::NoImageData),
        "码 0（0xf7200078）"
    );
    // 码 3 黑白 → 0xf720007a（站 0x6f054fcc；码 11 解出后二次装载同码）。
    let d = header(0, 0, 3, 0, 0, 0, 1, 1, 24, 0x00).to_vec();
    assert_eq!(
        decode_engine(&d).err(),
        Some(TgaEngineError::BlackAndWhiteUnsupported),
        "码 3（0xf720007a）"
    );
    // 码 4..8 TGA 保留 → 0xf720007b（共同失败臂 0x6f05504f）。
    for code in [4u8, 5, 6, 7, 8] {
        let d = header(0, 0, code, 0, 0, 0, 1, 1, 24, 0x00).to_vec();
        assert_eq!(
            decode_engine(&d).err(),
            Some(TgaEngineError::ReservedImageType),
            "码 {code} 保留（0xf720007b）"
        );
    }
    // 码 >0xB 越出 LUT 0x6f055078 → 同失败臂。
    let d = header(0, 0, 12, 0, 0, 0, 1, 1, 24, 0x00).to_vec();
    assert_eq!(
        decode_engine(&d).err(),
        Some(TgaEngineError::ReservedImageType),
        "码 12 落同臂"
    );
}

#[test]
fn rle_grayscale_code11_first_dispatch_rejected() {
    // 码 11：LUT 0x6f055078[11]=3 → 与码 3 同跳转项＝首分发报 0xf720007a
    // （增补一「码 3,11→报错 0xf720007a」）。FUN_6f055220 完成尾 11→3 机制
    // ＝RLE 核级钉值（uc seg3 V3e：code=11 → 解出后码 3），码 11 只经
    // FUN_6f0552e0 ≥9 臂可达（分发器 idx1 只放行码 1/9）＝登记文语境注记
    // （增补四「黑白 RLE 装载一次成功后上下文码 3」的装载站不在分发器主链）。
    let mut d = header(0, 0, 11, 0, 0, 0, 1, 1, 24, 0x00).to_vec();
    d.extend_from_slice(&[0x00, 0x11, 0x22, 0x33]);
    assert_eq!(
        decode_engine(&d).err(),
        Some(TgaEngineError::BlackAndWhiteUnsupported),
        "码 11 首分发同码 3 臂（0xf720007a）"
    );
}

// ─────────────────────────
// 真档锚（War3x.mpq PathTextures 族·24bpp 同图逐字节回归）
// ─────────────────────────

/// (listfile) 大小写不敏感解析（tga_e0046 同配方）。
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

/// 真档锚一：`PathTextures\2x2Cyan.tga`（2×2 24bpp 全青）——引擎链与
/// FUN_6f6f0260 转录同图逐字节。
#[test]
fn corpus_2x2_cyan_engine_chain_matches() {
    let Some(d) = extract_ci("War3x.mpq", r"PathTextures\2x2Cyan.tga") else {
        eprintln!("skip-with-reason: War3x.mpq PathTextures\\2x2Cyan.tga extract failed");
        return;
    };
    let engine = decode_engine(&d).expect("引擎链装载真档");
    let legacy = decode(&d).expect("转录面装载真档");
    assert_eq!(engine, legacy, "2x2Cyan 引擎链=转录面同图");
    assert!(engine.bgra.chunks(4).all(|p| p == [255, 255, 0, 255]));
}

/// 真档锚二：`PathTextures\12x12WallFountain.tga`（12×12 24bpp 翻转锚）。
#[test]
fn corpus_wall_fountain_engine_chain_matches() {
    let Some(d) = extract_ci("War3x.mpq", r"PathTextures\12x12WallFountain.tga") else {
        eprintln!("skip-with-reason: War3x.mpq PathTextures\\12x12WallFountain.tga extract failed");
        return;
    };
    let engine = decode_engine(&d).expect("引擎链装载真档");
    let legacy = decode(&d).expect("转录面装载真档");
    assert_eq!(engine, legacy, "WallFountain 引擎链=转录面同图（含翻转）");
    assert_eq!(engine.width, 12);
    assert_eq!(engine.height, 12);
    assert_eq!(engine.bgra.len(), 12 * 12 * 4);
    // dst 行0=源行11（全黑·α=0xFF）——tga_e0046 翻转锚同钉。
    for px in 0..12 {
        assert_eq!(
            &engine.bgra[px * 4..px * 4 + 4],
            &[0, 0, 0, 0xFF],
            "翻转锚 dst 行0 px{px}"
        );
    }
}
