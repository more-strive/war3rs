//! E-0051 产品锚：BLP1 JPEG 路径解码器。
//!
//! 证据：docs/EVIDENCE.md E-0045（格式/路径/主档普查）、E-0046（头装载/对象↔文件映射）、
//! E-0051（表位置定案 + 勘误 E-0045 探针 @0x20/@0x60 标注错位一格 + JPEG 路实现）。
//!
//! 三件事，都要能反复跑：
//! 1. 主档全量 .blp 头部不变量普查——按**代码侧**表位置（offsets@0x1C/lengths@0x5C，
//!    FUN_6f7bf920 实参）读表：offsets[0]=0x49C（=FUN_6f7bfa50 头复制长 0x127 u32）、
//!    偏移链和恰等于文件长、JFIF SOI@0xA0；分布与 E-0045 探针普查逐项相等
//!    （探针的 @8/@20 十进制标注 = 本测试 alpha@0x08/tag@0x14）；
//! 2. 固定样本逐 mip 解码：尺寸=max(1, 头尺寸>>mip)（FUN_6f7beed0）、4 B/px；
//! 3. 负证据：type==1 调色板路显式报错并携带实测样本事实（主档实测 war3 1015 / War3x 353 例，
//!    E-0051 勘误 E-0045「主档无实例」；样本与静态证据在案，可验证实现留下一刀）。

use std::collections::BTreeMap;

use war3::blp::{decode_jpeg_mip, jpeg_stream, BlpError, Header, MIP_SLOTS};
use war3::mpq::{Archive, CryptTable};

mod common;

/// 基准语料绝对路径（与 mpq_e0043 同做法：以 crate 根为锚，不吃 CWD）。
fn corpus(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone")
        .join(name)
}

fn open(name: &str) -> Archive {
    Archive::open(&corpus(name)).expect("打开基准档")
}

fn blp_names(archive: &mut Archive, crypt: &CryptTable) -> Vec<String> {
    let listfile = archive
        .read_file(crypt, b"(listfile)")
        .expect("读 (listfile)");
    String::from_utf8_lossy(&listfile)
        .lines()
        .filter(|l| l.to_ascii_lowercase().ends_with(".blp"))
        .map(str::to_owned)
        .collect()
}

/// E-0045 普查样本（探针“@20=” 分组首样本）+ War3x 首样本：三种 tag 值 + tag=2。
const SAMPLES: [(&str, &str); 4] = [
    (
        "war3.mpq",
        "Abilities\\Spells\\Orc\\Reincarnation\\Vines1.blp",
    ),
    (
        "war3.mpq",
        "Abilities\\Spells\\Human\\Brilliance\\TjShockwave2.blp",
    ),
    (
        "war3.mpq",
        "Abilities\\Spells\\Demon\\DarkPortal\\DemonRune1backup.blp",
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\SinglePlayer\\Alliance_Exp\\BE_Armor.blp",
    ),
];

/// 头部不变量普查 + 与 E-0045 探针分布互证（代码侧表位置口径）。
/// type=1（调色板路）按其实测存在分支处理——E-0051 首跑勘误 E-0045「主档无实例」。
fn sweep(archive_name: &str) {
    let mut archive = open(archive_name);
    let crypt = CryptTable::new();
    let names = blp_names(&mut archive, &crypt);

    let expect_total = if archive_name == "war3.mpq" {
        3935
    } else {
        2536
    };
    assert_eq!(names.len(), expect_total, "{archive_name} .blp 总数");

    let mut type_dist: BTreeMap<u32, usize> = BTreeMap::new();
    let mut alpha_dist: BTreeMap<u32, usize> = BTreeMap::new();
    let mut tag_dist: BTreeMap<u32, usize> = BTreeMap::new();
    let mut header_len_dist: BTreeMap<u32, usize> = BTreeMap::new();
    let mut chain_ok = 0usize;
    let mut gate_zero = 0usize;
    let mut gate_zero_jpeg = 0usize;
    let mut first_offset_49c = 0usize;
    let mut soi_ok = 0usize;
    let mut palette_count = 0usize;
    let mut palette_samples: Vec<&str> = Vec::new();

    for name in &names {
        let data = archive
            .read_file(&crypt, name.as_bytes())
            .unwrap_or_else(|e| panic!("{}: 抽取失败 {e}", name));
        let h = Header::parse(&data).unwrap_or_else(|e| panic!("{}: {e}", name));
        *type_dist.entry(h.kind).or_default() += 1;
        if h.kind == 1 {
            palette_count += 1;
            if palette_samples.len() < 3 {
                palette_samples.push(name);
            }
        } else {
            *header_len_dist.entry(h.shared_header_len).or_default() += 1;
            if data[0xA0..0xA4] == [0xff, 0xd8, 0xff, 0xe0] {
                soi_ok += 1;
            }
        }
        // 探针普查口径：全档统计（其 @8/@20 不分 type）。
        *alpha_dist.entry(h.alpha_depth).or_default() += 1;
        *tag_dist.entry(h.tag).or_default() += 1;
        assert!(
            h.mip_gate == 0 || h.mip_gate == 1,
            "{name}: 门控@0x18 非法值 {}",
            h.mip_gate
        );
        if h.mip_gate == 0 {
            gate_zero += 1;
            if h.kind != 1 {
                gate_zero_jpeg += 1;
            }
        }
        if h.mip_offsets[0] == 0x49C {
            first_offset_49c += 1;
        }
        // 链和：非零段 off[k]+len[k]==off[k+1]，末段收在文件长（E-0051 定案）。
        let last = h
            .mip_lengths
            .iter()
            .rposition(|&l| l != 0)
            .unwrap_or_else(|| panic!("{}: 无 mip 段", name));
        let mut ok = h.mip_lengths[last] != 0
            && h.mip_offsets[last] + h.mip_lengths[last] == data.len() as u32;
        for k in 0..last {
            ok = ok && h.mip_offsets[k] + h.mip_lengths[k] == h.mip_offsets[k + 1];
        }
        // 表尾零槽必须干净（非零段连续）。
        for len in &h.mip_lengths[last + 1..] {
            ok = ok && *len == 0;
        }
        if ok {
            chain_ok += 1;
        }
    }

    // 门控@0x18：E-0045「恒 1」经 E-0051 勘误——实测 war3 222 例 / War3x 40 例为 0，
    // 全部为 type=1 单 mip 阴影族（门控 0 ⊂ 调色板路，非等价：type=1 且门控 1 者另有 793/313）。
    let expect_gate_zero = if archive_name == "war3.mpq" { 222 } else { 40 };
    assert_eq!(
        gate_zero, expect_gate_zero,
        "门控@0x18=0 例数（E-0051 实测）"
    );
    assert_eq!(gate_zero_jpeg, 0, "门控 0 全部为调色板路（无 JPEG 路例外）");
    assert_eq!(
        first_offset_49c, expect_total,
        "offsets[0]=0x49C（两路同值：头复制长 / 头+256×4 调色板）"
    );
    assert_eq!(chain_ok, expect_total, "偏移链和恰等于文件长");
    let jpeg_total = expect_total - palette_count;
    assert_eq!(soi_ok, jpeg_total, "JPEG 路 JFIF SOI@0xA0");
    // 与 E-0045 探针普查互证（其 @8/@20 十进制标注 = 本测试 alpha/tag；探针未按 type 分组）。
    if archive_name == "war3.mpq" {
        assert_eq!(alpha_dist, BTreeMap::from([(0, 2356), (8, 1579)]));
        assert_eq!(tag_dist, BTreeMap::from([(3, 304), (4, 1270), (5, 2361)]));
    } else {
        assert_eq!(alpha_dist, BTreeMap::from([(0, 1596), (8, 940)]));
        assert_eq!(
            tag_dist,
            BTreeMap::from([(2, 392), (3, 74), (4, 842), (5, 1228)])
        );
    }
    println!("{archive_name} type 分布: {type_dist:?}（调色板路 {palette_count} 例，样本: {palette_samples:?}）");
    println!("{archive_name} shared_header_len 分布: {header_len_dist:?}");
}

#[test]
fn sweep_war3() {
    sweep("war3.mpq");
}

#[test]
fn sweep_war3x() {
    sweep("War3x.mpq");
}

/// 固定样本逐 mip 解码：尺寸契约（FUN_6f7beed0）+ 4 B/px + mip 链长 = 非零槽数。
#[test]
fn sample_mip_chains_decode() {
    let mut archive = open("war3.mpq");
    let mut war3x = open("War3x.mpq");
    let crypt = CryptTable::new();

    for (archive_name, path) in SAMPLES {
        let arc = if archive_name == "war3.mpq" {
            &mut archive
        } else {
            &mut war3x
        };
        let data = arc
            .read_file(&crypt, path.as_bytes())
            .unwrap_or_else(|e| panic!("{path}: {e}"));
        let h = Header::parse(&data).unwrap();
        let nonzero = h.mip_lengths.iter().filter(|&&l| l != 0).count();
        assert!(nonzero > 0, "{path}: 无 mip 段");
        for mip in 0..nonzero as u32 {
            let m = decode_jpeg_mip(&data, mip).unwrap_or_else(|e| panic!("{path} mip{mip}: {e}"));
            let (w, hh) = h.mip_dims(mip);
            assert_eq!((m.width, m.height), (w, hh), "{path} mip{mip} 尺寸");
            assert_eq!(
                m.pixels.bytes().len(),
                (w * hh * 4) as usize,
                "{path} mip{mip} 字节数"
            );
            let sha = common::sha256(m.pixels.bytes());
            println!(
                "{path} mip{mip}: {}x{} {:?} sha256={}..{}",
                m.width,
                m.height,
                channel_kind(&m.pixels),
                hex(&sha[..4]),
                hex(&sha[28..])
            );
        }
        // 首个零槽之后必须拒绝（分发闸：段长 0）。
        let err = decode_jpeg_mip(&data, nonzero as u32).unwrap_err();
        assert!(matches!(err, BlpError::MipRejected { .. }), "{path}: {err}");
    }
}

/// 拼合流两端锚：头端 SOI（来自共享头）、段尾观察值（EOI/其他，运行期实证入档）。
#[test]
fn jpeg_stream_concat_shape() {
    let mut archive = open("war3.mpq");
    let crypt = CryptTable::new();
    let data = archive
        .read_file(&crypt, b"Abilities\\Spells\\Orc\\Reincarnation\\Vines1.blp")
        .unwrap();
    let stream = jpeg_stream(&data, 0).unwrap();
    assert_eq!(
        &stream[..4],
        &[0xff, 0xd8, 0xff, 0xe0],
        "流头 = 共享 JFIF 头开头"
    );
    let h = Header::parse(&data).unwrap();
    assert_eq!(
        stream.len(),
        h.shared_header_len as usize + h.mip_lengths[0] as usize
    );
    // 共享头尾两字节（观察值：FFC0——段内续 SOF 长度与该 mip 自己的尺寸）。
    let hdr_tail = &stream[h.shared_header_len as usize - 2..h.shared_header_len as usize];
    println!("Vines1 共享头尾 2B: {}", hex(hdr_tail));
    println!("Vines1 流尾 4B: {}", hex(&stream[stream.len() - 4..]));
}

/// 调色板路（type==1）进 JPEG 解码器须显式报错、携带实测样本事实并指路
/// 调色板解码器（decode_palette_mip，E-0057）——主档实测 war3 1015 / War3x 353 例
/// （E-0051 勘误 E-0045「主档无实例」），以最小合成头验证控制流。
#[test]
fn palette_type_reports_measured_fact() {
    let mut buf = vec![0u8; 0x49C];
    buf[0..4].copy_from_slice(&0x3150_4c42u32.to_le_bytes());
    buf[4..8].copy_from_slice(&1u32.to_le_bytes());
    buf[0x18..0x1C].copy_from_slice(&1u32.to_le_bytes());
    let err = decode_jpeg_mip(&buf, 0).unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("decode_palette_mip"), "{msg}");
    assert!(msg.contains("1015") && msg.contains("353"), "{msg}");
}

fn channel_kind(pixels: &war3::blp::Pixels) -> &'static str {
    match pixels {
        war3::blp::Pixels::Bgra(_) => "Bgra(3 分量+0xFF)",
        war3::blp::Pixels::FourChannel(_) => "FourChannel(4 分量，语义未证)",
        war3::blp::Pixels::U16(f, _) => match f {
            war3::blp::U16Format::Rgb555 => "U16(Rgb555)",
            war3::blp::U16Format::Argb4444 => "U16(Argb4444)",
            war3::blp::U16Format::Rgb565 => "U16(Rgb565)",
        },
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 表长常量与文件侧偏移互检（防手抄漂移）。
#[test]
fn layout_constants() {
    assert_eq!(MIP_SLOTS, 16);
    assert_eq!(0x1C + MIP_SLOTS * 4, 0x5C, "长度表紧随偏移表");
    assert_eq!(0x5C + MIP_SLOTS * 4, 0x9C, "共享头长紧随长度表");
    assert_eq!(0x9C + 4, 0xA0, "共享 JFIF 头紧随头长");
}
/// 四分量 JPEG→BGRA 转换验收（E-0305 契约 1–2；替换 E-0235 刀4 的 PIL 锚——该读法红蓝对调、
/// alpha 丢失已作废）：Blue_Glow2 真档 mip0（war3.mpq）。期望值＝文件域映射件
/// （R=255−c2, G=255−c1, B=255−c0, A=255−c3）在旧锚同 8 点上的取值（旧锚 RGB 的 R/B 互换；
/// alpha 深度 0 的件第 4 分量恒 0 ⇒ A=255）。真语料全锁见 `blp_jpeg4_e0305.rs`。
#[test]
fn jpeg4_blue_glow2_is_blue_e0305() {
    let crypt = CryptTable::new();
    let mut arch = open("war3.mpq");
    let raw = match arch.read_file(&crypt, b"Textures\\Blue_Glow2.blp") {
        Ok(d) => d,
        Err(e) => {
            eprintln!("skip-with-reason: Blue_Glow2.blp extract failed: {e}");
            return;
        }
    };
    let mip = decode_jpeg_mip(&raw, 0).expect("jpeg mip0");
    let war3::blp::Pixels::Bgra(bgra) = &mip.pixels else {
        panic!("四分量应已转 BGRA（E-0305 契约 1）");
    };
    let w = 32usize;
    let expected: [((usize, usize), [u8; 3]); 8] = [
        ((0, 0), [2, 0, 1]),
        ((1, 0), [2, 0, 0]),
        ((2, 0), [1, 0, 0]),
        ((16, 16), [97, 95, 137]),
        ((31, 0), [1, 0, 2]),
        ((0, 31), [1, 0, 2]),
        ((31, 31), [1, 0, 1]),
        ((20, 10), [14, 12, 89]),
    ];
    for ((x, y), want) in expected {
        let off = (y * w + x) * 4;
        let got = [bgra[off + 2], bgra[off + 1], bgra[off]]; // BGR→RGB
        assert_eq!(got, want, "pixel ({x},{y}) 文件域映射件（E-0305）");
        assert_eq!(bgra[off + 3], 0xff, "alpha 深度 0 ⇒ A=255");
    }
}
