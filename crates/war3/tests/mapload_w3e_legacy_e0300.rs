//! E-0300 增补十九（SPLAT-DEFER-EV）契约 SD-EV-1 验收套件——w3e 旧版 tile v3..v10
//! 记录级解码（W3ELEG-W 消费窗，2026-12-10；纯消费零新 REA job）。
//!
//! 权威面＝`docs/evidence/e0300.md` 增补十九 §A/§C/§F（SD-EV-1）；交叉锚＝
//! `docs/evidence/e0212.md` 刀15（w3e 头语义/读原语宽度表）。验收向量＝
//! `evidence/summaries/e0300-splat-defer-ev.txt`（**136/136 PASS**，双跑同哈希
//! eae15f95…61805；B1 体级钉 143 条／B2 步长六档／B5 四版本档 28B 记录零不符／
//! B6 nibble 全谱钳制／B7 v10 word12 位保真／B8 v11 真式对照）。模型来源＝探针
//! `evidence/parsers/probe_e0300_splat_defer_ev.py` 的 `make_w3e_old`/`make_tile_old`
//! ／`model_tile_old`（与真字节执行台互独立通道，120/120）＋在档台架
//! `e0300_shev2_rig.py`（真 `FUN_6f733490` 字节执行）。钉值机械引用／模型逐句转录；
//! **期望值全取自摘要与探针模型，非实现输出**。
//!
//! 旧版真图语料缺席（六图恒 v11，E-0212 刀15）——全部验收走台架同源合成流；
//! 零文件写（纯内存合成）；testdata 只读不触。v11 等价（B8 面）＝旧版入口拒
//! v≥0xb＋v11 径零触碰（六图走查归 `mapload_e0212` 同域回归）。

#![allow(dead_code)]

mod common;

use war3::mapload::{
    clamp_tile_nibble, legacy_tile_stride, pack_linear_index, parse_w3e_terrain,
    parse_w3e_terrain_legacy, MapFmtError, W3eLegacyError,
};

use std::path::{Path, PathBuf};

/// 摘要钉值（e0300-splat-defer-ev.txt；LF 归一 sha256＝e0300.md 登记值）。
const SUMMARY: &str = "evidence/summaries/e0300-splat-defer-ev.txt";
const SUMMARY_SHA256: &str = "eae15f954e78bb3fdad416ed1f7a04b516e71af052e29e923883639c51661805";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sha_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn load_pinned(rel: &str, pin: &str) -> String {
    let bytes = std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    assert_eq!(
        sha_hex(&common::sha256(&lf)),
        pin,
        "{rel} sha256(LF) ≠ 登记值"
    );
    String::from_utf8(lf).unwrap_or_else(|e| panic!("utf8 {rel}: {e}"))
}

// ---------------------------------------------------------------------------
// 合成流构造（逐句转录 probe_e0300_splat_defer_ev.py make_tile_old/make_w3e_old）
// ---------------------------------------------------------------------------

/// `make_tile_old`：按步长构造一个 v<11 tile 流片段（参数默认值同探针字面）。
fn make_tile_old(
    ver: u32,
    nib: u32,
    word12: u32,
    rec0: u32,
    s16: u16,
    line_f: f32,
    fa: f32,
    fb_: f32,
    fc: f32,
    b10lo: u8,
    b10hi: u8,
    b9hi: u8,
) -> Vec<u8> {
    let mut b = Vec::new();
    if ver < 10 {
        b.extend_from_slice(&(0xA0u32 | nib).to_le_bytes()); // flag dword（低 4 位＝nib）
        b.extend_from_slice(&0x5Au32.to_le_bytes()); // byte9 混入源
    } else {
        b.push(0x10u8 | nib as u8);
        b.push(0x5A);
    }
    if ver < 8 {
        b.extend_from_slice(&fa.to_le_bytes());
        b.extend_from_slice(&fb_.to_le_bytes());
        b.extend_from_slice(&fc.to_le_bytes());
    } else {
        b.extend_from_slice(&rec0.to_le_bytes());
        b.extend_from_slice(&s16.to_le_bytes());
    }
    b.push(b10lo);
    b.push(b10hi);
    b.push(b9hi);
    if ver >= 4 {
        if ver < 10 {
            // 4B 槽：低 word=word12（高 word 不被消费）
            let slot: u32 = (0x1111u32 << 16) | (word12 & 0xFFFF);
            b.extend_from_slice(&slot.to_le_bytes());
        } else {
            b.extend_from_slice(&((word12 & 0xFFFF) as u16).to_le_bytes());
        }
    }
    if (5..8).contains(&ver) {
        b.extend_from_slice(&line_f.to_le_bytes());
    }
    b
}

/// `make_w3e_old`：合成 w3e 整段（v<11）；返回 (整段字节, width 字段偏移)。
fn make_w3e_old(
    ver: u32,
    n_ts: u32,
    w: u32,
    h: u32,
    tiles: &[Vec<u8>],
    letter: &[u8; 1],
    flag: u32,
) -> (Vec<u8>, usize) {
    let mut b = b"W3E!".to_vec();
    b.extend_from_slice(&ver.to_le_bytes());
    if ver >= 6 {
        b.extend_from_slice(letter);
        b.extend_from_slice(&flag.to_le_bytes());
    }
    b.extend_from_slice(&n_ts.to_le_bytes());
    for i in 0..n_ts {
        b.extend_from_slice(format!("T{i:02}!").as_bytes());
    }
    if ver >= 7 {
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(b"C00!");
    }
    let w_off = b.len();
    b.extend_from_slice(&w.to_le_bytes());
    b.extend_from_slice(&h.to_le_bytes());
    for t in tiles {
        b.extend_from_slice(t);
    }
    (b, w_off)
}

// ---------------------------------------------------------------------------
// 独立模型（逐句转录 probe model_tile_old＋B5 对拍逻辑 L327..358；与产品互独立）
// ---------------------------------------------------------------------------

/// x86 cvttss2si 截断向零（探针 `trunc_i`；模型向量域内无饱和分支）。
fn trunc_i(v: f32) -> i64 {
    v.trunc() as i64
}

/// 单精度就近一步（探针 `f32`＝Rust f32 运算天然单精度舍入）。
struct ModelTile {
    rec0: u32,
    rec1: Option<u32>,
    byte8: u32,
    byte9: u32,
    byte10: u32,
    word12: u32,
}

struct Rd<'a> {
    b: &'a [u8],
    o: usize,
}

impl<'a> Rd<'a> {
    fn u8(&mut self) -> u32 {
        let v = self.b[self.o] as u32;
        self.o += 1;
        v
    }
    fn u16(&mut self) -> u32 {
        let v = u16::from_le_bytes(self.b[self.o..self.o + 2].try_into().unwrap()) as u32;
        self.o += 2;
        v
    }
    fn u32(&mut self) -> u32 {
        let v = u32::from_le_bytes(self.b[self.o..self.o + 4].try_into().unwrap());
        self.o += 4;
        v
    }
    fn f32(&mut self) -> f32 {
        let v = f32::from_le_bytes(self.b[self.o..self.o + 4].try_into().unwrap());
        self.o += 4;
        v
    }
}

/// `model_tile_old`：FUN_6f7438d0 独立模型（执行台验证通道；rec1=None=未写保持模板）。
fn model_tile_old(ver: u32, blob: &[u8]) -> ModelTile {
    let mut r = Rd { b: blob, o: 0 };
    let (mut rec0, mut rec1) = (0x8040_2000u32, None);
    let mut byte8 = 0xEFu32;
    let mut byte9 = 0x00u32;
    let mut word12 = 0x0000u32;
    let (fb, b9src) = if ver < 10 {
        (r.u32() & 0xFF, r.u32() & 0xFF) // 6f04d460/6f04d490：低字节参与
    } else {
        (r.u8(), r.u8()) // 6f04d3b0
    };
    byte8 = 0xEF ^ ((0xEF ^ fb) & 0xF);
    byte9 = 0x00 ^ ((0x00 ^ b9src) & 0x1F);
    if ver < 8 {
        let fa = r.f32();
        let fbb = r.f32();
        let fc = r.f32();
        let e1 = trunc_i((fa + 32768.0) * 0.0078125);
        let e2 = trunc_i((fbb + 32768.0) * 0.0078125);
        let e3 = trunc_i((fc + 2048.0) * 4.0);
        rec0 = ((((e1 << 9) | e2) << 14) | e3) as u32;
    } else {
        rec0 = r.u32(); // 6f04d490 直写 rec[0]
        let s16 = r.u16() as u16;
        rec1 = Some(((i32::from(s16 as i16) << 18) & 0xFFFF_FFFF_u32 as i32) as u32);
    }
    let b_lo = r.u8();
    let b_hi = r.u8();
    let b9hi = r.u8();
    let byte10 = ((b_hi << 4) | (b_lo & 0xF)) & 0xFF;
    byte9 = (byte9 & 0x1F) | ((b9hi << 5) & 0xFF);
    if ver >= 4 {
        if ver < 10 {
            word12 = r.u32() & 0xFFFF; // 6f04d490 读 4B、取低 word
        } else {
            word12 = r.u16(); // 6f04d420 直读 word
        }
    }
    if (5..8).contains(&ver) {
        let fv = r.f32();
        let ev = trunc_i((fv + 2048.0) * 4.0);
        let base = (rec1.unwrap_or(0x80000000)) & 0x3_FFFF;
        rec1 = Some((((ev << 18) & 0xFFFF_FFFF_u32 as i64) as u32) | base);
    }
    assert_eq!(
        r.o,
        blob.len(),
        "tile 步长模型与构造不一致（ver={ver} 消费 {}/{}）",
        r.o,
        blob.len()
    );
    ModelTile {
        rec0,
        rec1,
        byte8,
        byte9,
        byte10,
        word12,
    }
}

/// B5 预期 28B 记录（探针 L327..358 对拍逻辑：idx 打包＋钳制＋模板常数面）。
fn b5_expected_record(ver: u32, blob: &[u8], idx: u32, n_ts: u32) -> [u8; 28] {
    let mo = model_tile_old(ver, blob);
    let base1 = mo.rec1.unwrap_or(0x80000000) & 0xFFFC_0000;
    let rec1 = base1 | idx; // 主循环低 18 位打线性 idx
    let mut enib = mo.byte8 & 0xF;
    if enib >= n_ts {
        enib = 0;
    }
    let byte8 = (mo.byte8 & 0xF0) | enib;
    let mut r = [0u8; 28];
    r[0..4].copy_from_slice(&mo.rec0.to_le_bytes());
    r[4..8].copy_from_slice(&rec1.to_le_bytes());
    r[8] = byte8 as u8;
    r[9] = mo.byte9 as u8;
    r[10] = mo.byte10 as u8;
    // r[11]=0／r[12..14]=word12 LE（r[13]=高字节；v3 模板 0 同形）／r[14..24]=0
    r[12..14].copy_from_slice(&(mo.word12 as u16).to_le_bytes());
    r[24..28].copy_from_slice(&1.0f32.to_le_bytes());
    r
}

/// B5 四版本档 tile 参数（探针 L308..316 字面）。
fn b5_tile(ver: u32, i: usize) -> Vec<u8> {
    make_tile_old(
        ver,
        i as u32 % 16,
        if ver == 10 { 0x0001 } else { 0x2040 },
        0x11223344,
        0x1234,
        5.0 + i as f32,
        100.0,
        200.0,
        512.0,
        0x3,
        0x7,
        0x2,
    )
}

// ---------------------------------------------------------------------------
// T0 摘要身份钉＋B1/B2/B5/B6/B7/B8 钉值行复读
// ---------------------------------------------------------------------------

#[test]
fn t0_summary_identity_and_pinned_lines() {
    let txt = load_pinned(SUMMARY, SUMMARY_SHA256);
    assert!(txt.contains("PASS=136 FAIL=0"), "探针自检计数行");
    assert!(
        txt.contains(
            "Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
        ),
        "目标身份行"
    );
    assert!(
        txt.contains("B1 FUN_6f7438d0 线性反汇编 143 条（INT3 前全函数）；实得 143"),
        "B1 体级计数行"
    );
    for (v, s) in [(3, 23), (4, 27), (5, 31), (7, 31), (8, 21), (10, 13)] {
        assert!(
            txt.contains(&format!("B2 步长模型 ver={v} = {s}B")),
            "B2 v{v}={s}B 摘要行"
        );
    }
    for v in [3, 5, 8, 10] {
        assert!(
            txt.contains(&format!(
                "B5 v{v}：28B 记录逐字段 == 独立模型（含钳制/idx 打包）；不符 []"
            )),
            "B5 v{v} 零不符行"
        );
        assert!(
            txt.contains(&format!(
                "B6 v{v}：rec[8]=0xE0|(nib<6?nib:0)——[+0xf0]=6 钳制全谱；不符 []"
            )),
            "B6 v{v} 钳制全谱行"
        );
        assert!(
            txt.contains(&format!("B3 v{v}：装载器 eax=1、流恰读完")),
            "B3 v{v} 流恰读完行"
        );
    }
    assert!(
        txt.contains("B7 v10：rec[0xc] word＝流直读原值（位 0 可为 1；v11 五位或恒 0 对照）；实得 ['0x0', '0x1', '0xffff', '0x8040']"),
        "B7 位保真行"
    );
    assert!(
        txt.contains("B8 v11 对照（BootyBay tile0 样本，E-0212 走查锚）：真式 rec[8]=0xE4"),
        "B8 v11 对照行"
    );
}

// ---------------------------------------------------------------------------
// B2 步长表（八版本；v6/v9=§A 定谳表分支构成，摘要 B2 未单列〔U-LG4〕）
// ---------------------------------------------------------------------------

#[test]
fn b2_stride_table_all_versions() {
    for (v, s) in [
        (3u32, 23usize),
        (4, 27),
        (5, 31),
        (6, 31),
        (7, 31),
        (8, 21),
        (9, 21),
        (10, 13),
    ] {
        assert_eq!(
            legacy_tile_stride(v),
            Some(s),
            "步长表 v{v}（增补十九 §A 定谳表）"
        );
    }
    for v in [0u32, 2, 11, 12, 100] {
        assert_eq!(legacy_tile_stride(v), None, "步长表界外 v{v}");
    }
}

// ---------------------------------------------------------------------------
// B5 四版本档 28B 记录逐字段对拍（探针 L308..360 形：2×2、n_ts=6）
// ---------------------------------------------------------------------------

#[test]
fn b5_record_fields_v3_v5_v8_v10() {
    for ver in [3u32, 5, 8, 10] {
        let (w, h, n_ts) = (2u32, 2u32, 6u32);
        let blobs: Vec<Vec<u8>> = (0..(w * h) as usize).map(|i| b5_tile(ver, i)).collect();
        let (blob, w_off) = make_w3e_old(ver, n_ts, w, h, &blobs, b"L", 0);
        let parsed =
            parse_w3e_terrain_legacy(&blob, n_ts).unwrap_or_else(|e| panic!("B5 v{ver} 装载：{e}"));
        // B3 面：头段/计数/恰读完（产品等值面：Ok＋计数＋consumed==len）
        assert_eq!(parsed.head.version, ver);
        // 探针 w_off＝width 字段偏移（台架 body=w3e[w_off:]，宽高由主循环读）；
        // 产品头段单源消费宽高 ⇒ tiles_offset＝w_off+8。
        assert_eq!(
            parsed.head.tiles_offset,
            w_off + 8,
            "B3 v{ver}：tile 簇起始=宽高字段后"
        );
        assert_eq!(parsed.consumed, blob.len(), "B3 v{ver}：流恰读完");
        assert_eq!(parsed.tiles.len() as u32, w * h, "B3 v{ver}：角记录数 w×h");
        assert!(parsed.legacy_size_equation(), "B3 v{ver}：尺寸等式");
        assert_eq!(
            parsed.head.width, w,
            "B3 v{ver}：引擎存 w−1→+0xb4（产品透传流值）"
        );
        // B5 面：28B 记录逐字段 == 独立模型（含钳制/idx 打包）
        for (i, t) in parsed.tiles.iter().enumerate() {
            let want = b5_expected_record(ver, &blobs[i], i as u32, n_ts);
            assert_eq!(
                t.record_bytes(),
                want,
                "B5 v{ver} rec#{i}：28B 记录逐字段（含钳制/idx 打包）不符"
            );
        }
    }
}

/// B5 补齐档 v4/v6/v7/v9（同台架形；步长/分支构成＝§A 定谳表，摘要 B2 未单列）。
#[test]
fn b5_record_fields_extra_versions_v4_v6_v7_v9() {
    for ver in [4u32, 6, 7, 9] {
        let (w, h, n_ts) = (2u32, 2u32, 6u32);
        let blobs: Vec<Vec<u8>> = (0..(w * h) as usize).map(|i| b5_tile(ver, i)).collect();
        let (blob, w_off) = make_w3e_old(ver, n_ts, w, h, &blobs, b"L", 0);
        let parsed = parse_w3e_terrain_legacy(&blob, n_ts)
            .unwrap_or_else(|e| panic!("B5' v{ver} 装载：{e}"));
        assert_eq!(parsed.head.tiles_offset, w_off + 8);
        assert_eq!(parsed.consumed, blob.len());
        assert_eq!(parsed.tiles.len() as u32, w * h);
        for (i, t) in parsed.tiles.iter().enumerate() {
            let want = b5_expected_record(ver, &blobs[i], i as u32, n_ts);
            assert_eq!(
                t.record_bytes(),
                want,
                "B5' v{ver} rec#{i}：28B 记录逐字段不符"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// B6 钳制全谱（探针 L361..376 形：nibble 0..15 × n_ts=6、16×1）
// ---------------------------------------------------------------------------

#[test]
fn b6_clamp_full_spectrum() {
    for ver in [3u32, 5, 8, 10] {
        let blobs: Vec<Vec<u8>> = (0..16u32)
            .map(|nib| {
                make_tile_old(
                    ver, nib, 0, 0x11223344, 0x7FFF, 6.0, 100.0, 200.0, 512.0, 0x3, 0x7, 0x2,
                )
            })
            .collect();
        let (blob, _) = make_w3e_old(ver, 6, 16, 1, &blobs, b"L", 0);
        let parsed =
            parse_w3e_terrain_legacy(&blob, 6).unwrap_or_else(|e| panic!("B6 v{ver} 装载：{e}"));
        for (i, t) in parsed.tiles.iter().enumerate() {
            let nib = i as u32;
            let want = 0xE0u8 | if nib < 6 { nib as u8 } else { 0 };
            assert_eq!(
                t.byte8, want,
                "B6 v{ver} rec#{i}：rec[8]=0xE0|(nib<6?nib:0)——[+0xf0]=6 钳制全谱"
            );
            assert_eq!(
                t.tile_nibble(),
                want & 0xF,
                "B6 v{ver} rec#{i}：钳后 nibble"
            );
        }
    }
}

/// 主循环两步（已证独立步骤）单元向量：idx 打包 0x6f733573..82／钳制 0x6f73362c..40。
#[test]
fn main_loop_steps_unit_vectors() {
    // pack_linear_index：高 14 位基底保留＋低 18 位 idx
    assert_eq!(pack_linear_index(0x80000000, 0), 0x80000000);
    assert_eq!(pack_linear_index(0x80000000, 0x3_FFFF), 0x8003_FFFF);
    assert_eq!(pack_linear_index(0x48D00000, 5), 0x48D00005);
    assert_eq!(pack_linear_index(0x1234_5678, 0x3_FFFF), 0x1237_FFFF);
    // clamp_tile_nibble：上界 ≤ nib → 清（`<=` 极性，0x6f73362c 形；nib<上界保留）
    assert_eq!(clamp_tile_nibble(0xE4, 6), 0xE4);
    assert_eq!(clamp_tile_nibble(0xE5, 6), 0xE5);
    assert_eq!(clamp_tile_nibble(0xE6, 6), 0xE0);
    assert_eq!(clamp_tile_nibble(0xEF, 16), 0xEF);
    assert_eq!(clamp_tile_nibble(0xE0, 0), 0xE0);
}

// ---------------------------------------------------------------------------
// B7 v10 word12 直读位保真（探针 L377..384 形）＋v4..v9 槽取低 word
// ---------------------------------------------------------------------------

#[test]
fn b7_v10_word12_bit_fidelity() {
    let words = [0x0000u32, 0x0001, 0xFFFF, 0x8040];
    let blobs: Vec<Vec<u8>> = words
        .iter()
        .map(|&v| {
            make_tile_old(
                10, 1, v, 0x11223344, 0x7FFF, 6.0, 100.0, 200.0, 512.0, 0x3, 0x7, 0x2,
            )
        })
        .collect();
    let (blob, _) = make_w3e_old(10, 6, 4, 1, &blobs, b"L", 0);
    let parsed = parse_w3e_terrain_legacy(&blob, 6).unwrap_or_else(|e| panic!("B7 装载：{e}"));
    let got: Vec<u16> = parsed.tiles.iter().map(|t| t.word12).collect();
    assert_eq!(
        got,
        [0x0000u16, 0x0001, 0xFFFF, 0x8040],
        "B7 v10：rec[0xc] word＝流直读原值（位 0 可为 1；v11 五位或恒 0 对照）"
    );
    // byte13=word12 高字节（B5 对拍面）
    assert_eq!(parsed.tiles[2].byte13(), 0xFF);
    assert_eq!(parsed.tiles[3].byte13(), 0x80);
    // v4..v9：u32 槽取低 word（高 word 0x1111 丢弃——槽构造 0x1111<<16|word12）
    let blobs8 = vec![make_tile_old(
        8, 1, 0x2040, 0x11223344, 0x1234, 6.0, 100.0, 200.0, 512.0, 0x3, 0x7, 0x2,
    )];
    let (blob8, _) = make_w3e_old(8, 6, 1, 1, &blobs8, b"L", 0);
    let parsed8 = parse_w3e_terrain_legacy(&blob8, 6).expect("B7' v8 装载");
    assert_eq!(parsed8.tiles[0].word12, 0x2040);
    assert_eq!(parsed8.tiles[0].byte13(), 0x20);
}

// ---------------------------------------------------------------------------
// B8 v11 等价门：旧版入口拒 v≥0xb；v11 径字节行为零触碰
// ---------------------------------------------------------------------------

#[test]
fn b8_v11_rejected_and_v11_path_untouched() {
    // v11 合成流（头＋tail10＋7B tile；tile0=BootyBay 走查锚形 sa=0x2000/sb=0x6000/flag=0x84/b9=0xC9/b10=0x16）
    let mut b = b"W3E!".to_vec();
    b.extend_from_slice(&11u32.to_le_bytes());
    b.push(b'L');
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&6u32.to_le_bytes());
    for i in 0..6u32 {
        b.extend_from_slice(format!("T{i:02}!").as_bytes());
    }
    b.extend_from_slice(&1u32.to_le_bytes());
    b.extend_from_slice(b"C00!");
    b.extend_from_slice(&2u32.to_le_bytes());
    b.extend_from_slice(&2u32.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    for i in 0..4u32 {
        let sa: u16 = 0x2000u16 + i as u16;
        let sb: u16 = if i == 0 { 0x6000 } else { 0x6000 };
        b.extend_from_slice(&sa.to_le_bytes());
        b.extend_from_slice(&sb.to_le_bytes());
        b.push(0x84);
        b.push(0xC9);
        b.push(0x16);
    }
    let err = parse_w3e_terrain_legacy(&b, 6).unwrap_err();
    assert_eq!(
        err,
        W3eLegacyError::NotLegacyVersion { got: 11 },
        "B8：v≥0xb 归 v11 径（FUN_6f743820），旧版入口显式拒绝"
    );
    // v11 字节行为不变：parse_w3e_terrain 原样可读（tile0=走查锚字段）
    let v11 = parse_w3e_terrain(&b).expect("v11 径不受本窗影响");
    assert_eq!(v11.version, 11);
    assert_eq!(v11.tiles.len(), 4);
    assert_eq!(v11.tiles_offset + 7 * 4, v11.consumed, "v11 尺寸等式保持");
    assert_eq!(v11.tiles[0].short_a, 0x2000);
    assert_eq!(v11.tiles[0].short_b, 0x6000);
    assert_eq!(v11.tiles[0].flag_byte, 0x84);
    assert_eq!(v11.tiles[0].byte9, 0xC9);
    assert_eq!(v11.tiles[0].byte10, 0x16);
}

// ---------------------------------------------------------------------------
// 连续记录／线性 idx／流恰读完（B5/B6 台架形扩展到八版本）
// ---------------------------------------------------------------------------

#[test]
fn stream_linear_index_continuous_and_consumed() {
    for ver in [3u32, 4, 5, 6, 7, 8, 9, 10] {
        let (w, h) = (16u32, 1u32);
        let blobs: Vec<Vec<u8>> = (0..w as usize)
            .map(|i| {
                make_tile_old(
                    ver,
                    i as u32 % 16,
                    0x2040,
                    0x11223344,
                    0x1234,
                    5.0 + i as f32,
                    100.0,
                    200.0,
                    512.0,
                    0x3,
                    0x7,
                    0x2,
                )
            })
            .collect();
        let (blob, _) = make_w3e_old(ver, 6, w, h, &blobs, b"L", 0);
        let parsed = parse_w3e_terrain_legacy(&blob, 6)
            .unwrap_or_else(|e| panic!("连续记录 v{ver} 装载：{e}"));
        assert_eq!(parsed.consumed, blob.len(), "v{ver}：流恰读完");
        assert!(parsed.legacy_size_equation(), "v{ver}：尺寸等式");
        for (i, t) in parsed.tiles.iter().enumerate() {
            assert_eq!(
                t.rec1 & 0x3_FFFF,
                i as u32,
                "v{ver} rec#{i}：rec[1] 低 18 位=流序线性 idx（连续记录）"
            );
        }
        // 2×2 线性序（B5 形）：idx 0..3 流序
        let blobs2: Vec<Vec<u8>> = (0..4usize).map(|i| b5_tile(ver, i)).collect();
        let (blob2, _) = make_w3e_old(ver, 6, 2, 2, &blobs2, b"L", 0);
        let parsed2 = parse_w3e_terrain_legacy(&blob2, 6).expect("2×2 装载");
        for (i, t) in parsed2.tiles.iter().enumerate() {
            assert_eq!(t.rec1 & 0x3_FFFF, i as u32, "v{ver} 2×2 rec#{i}：线性 idx");
        }
    }
}

// ---------------------------------------------------------------------------
// 截断面：tile 簇逐字节截断（八版本×步长域）＋头段截断
// ---------------------------------------------------------------------------

#[test]
fn truncated_tile_cluster_errors_per_byte() {
    for ver in [3u32, 4, 5, 6, 7, 8, 9, 10] {
        let stride = legacy_tile_stride(ver).expect("步长表");
        let blobs = vec![make_tile_old(
            ver, 9, 0x2040, 0x11223344, 0x1234, 6.0, 100.0, 200.0, 512.0, 0x3, 0x7, 0x2,
        )];
        let (blob, w_off) = make_w3e_old(ver, 6, 1, 1, &blobs, b"L", 0);
        assert_eq!(
            blob.len() - (w_off + 8),
            stride,
            "v{ver}：合成流 tile 区长=步长表值（w_off=width 字段偏移，宽高 8B 其后）"
        );
        for cut in 1..=stride {
            let trunc = &blob[..blob.len() - cut];
            match parse_w3e_terrain_legacy(trunc, 6) {
                Err(W3eLegacyError::TileTruncated { need, at, len }) => {
                    assert_eq!(len, trunc.len(), "v{ver} cut{cut}：len=截后长");
                    assert!(at >= w_off, "v{ver} cut{cut}：截断位在 tile 簇内");
                    assert!(need >= 1 && need <= 4, "v{ver} cut{cut}：need∈[1,4]");
                }
                other => panic!("v{ver} 截 {cut}B 应 TileTruncated，实得 {other:?}"),
            }
        }
    }
}

#[test]
fn truncated_header_errors() {
    let blobs = vec![make_tile_old(
        5, 1, 0x2040, 0x11223344, 0x1234, 6.0, 100.0, 200.0, 512.0, 0x3, 0x7, 0x2,
    )];
    let (blob, w_off) = make_w3e_old(5, 6, 1, 1, &blobs, b"L", 0);
    // 头段（tileset id 区尾）截断 → fmt 单源透传
    match parse_w3e_terrain_legacy(&blob[..w_off - 1], 6) {
        Err(W3eLegacyError::Header(MapFmtError::UnexpectedEof { .. })) => {}
        other => panic!("头段截断应 Header(UnexpectedEof)，实得 {other:?}"),
    }
    // 魔法不符 → fmt 单源
    let mut bad = blob.clone();
    bad[0] = b'X';
    match parse_w3e_terrain_legacy(&bad, 6) {
        Err(W3eLegacyError::Header(MapFmtError::W3eMagicMismatch { got })) => {
            assert_eq!(got, *b"X3E!")
        }
        other => panic!("魔法不符应 Header(W3eMagicMismatch)，实得 {other:?}"),
    }
}
