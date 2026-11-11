//! E-0057 产品锚：BLP1 调色板路径解码器。
//!
//! 证据：docs/EVIDENCE.md E-0045/E-0046（FUN_6f7bf140/FUN_6f7bf850 伪码）、
//! E-0051（type=1 样本事实 1015+353 + @0x9C 槽双语义）、E-0057（本刀实现）。
//!
//! 三件事，都要能反复跑：
//! 1. 双档全量 type=1 逐 mip 解码：尺寸契约（FUN_6f7bf140 this+0x14/0x18 位移）、
//!    2 B/px、格式随 @0x14 tag（3=RGB555/4=ARGB4444/5=RGB565）、段长公式
//!    = mip_w×mip_h×(α=8?2:1)（(5,8) 17 例 α 平面在场不消费——张力口径）；
//! 2. tag×α 分布恰为实测 {(3,8),(4,8),(5,0),(5,8)}（tag=2 双档零样本）；
//!    全零调色板 25 例（war3，Shadow/LocationBrush 族）计数登记；
//! 3. 固定样本：Shadow 系（(3,8) gate=0 单 mip）/SelectionCircle（(4,8) 8 mip，
//!    α4 全 16 级梯度）/Actions-AI（(5,0)）/BoundaryPlace（(5,8)）+ mip0 哈希锚。

use std::collections::BTreeMap;

use war3::blp::{decode_palette_mip, Header, Pixels, U16Format};
use war3::mpq::{Archive, CryptTable};

mod common;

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

/// 全量 sweep：双档每个 type=1 档全 mip 解码 + 布局公式 + 分布互证。
fn sweep(archive_name: &str) {
    let mut archive = open(archive_name);
    let crypt = CryptTable::new();
    let names = blp_names(&mut archive, &crypt);

    let (expect_total, expect_cross, expect_zero_palette) = if archive_name == "war3.mpq" {
        (
            1015usize,
            BTreeMap::from([((3, 8), 214), ((4, 8), 531), ((5, 0), 259), ((5, 8), 11)]),
            25usize,
        )
    } else {
        (
            353usize,
            BTreeMap::from([((3, 8), 44), ((4, 8), 265), ((5, 0), 38), ((5, 8), 6)]),
            0usize,
        )
    };

    let mut cross: BTreeMap<(u32, u32), usize> = BTreeMap::new();
    let mut zero_palette = 0usize;
    let mut decoded_files = 0usize;
    let mut decoded_mips = 0usize;
    let mut alpha8_mips = 0usize;

    for name in &names {
        let data = archive
            .read_file(&crypt, name.as_bytes())
            .unwrap_or_else(|e| panic!("{}: 抽取失败 {e}", name));
        let h = Header::parse(&data).unwrap_or_else(|e| panic!("{}: {e}", name));
        if h.kind != 1 {
            continue;
        }
        *cross.entry((h.tag, h.alpha_depth)).or_default() += 1;
        if !data[0x9C..0x49C].iter().any(|&b| b != 0) {
            zero_palette += 1;
        }
        let nonzero = h.mip_lengths.iter().filter(|&&l| l != 0).count();
        for mip in 0..nonzero as u32 {
            let m =
                decode_palette_mip(&data, mip).unwrap_or_else(|e| panic!("{} mip{mip}: {e}", name));
            let (w, hh) = h.mip_dims(mip);
            assert_eq!((m.width, m.height), (w, hh), "{name} mip{mip} 尺寸");
            let (format, bytes) = match &m.pixels {
                Pixels::U16(f, v) => (f, v),
                other => panic!("{name} mip{mip}: 调色板路输出应为 U16，实得 {other:?}"),
            };
            let expect_format = match h.tag {
                3 => U16Format::Rgb555,
                4 => U16Format::Argb4444,
                5 => U16Format::Rgb565,
                t => panic!("{name}: tag={t} 不在实测分布内"),
            };
            assert_eq!(*format, expect_format, "{name} mip{mip} 格式随 tag");
            assert_eq!(bytes.len(), (w * hh * 2) as usize, "{name} mip{mip} 2 B/px");
            // 段长公式：mip 像素数 × (α=8 ? 2 : 1)——1368/1368 实测口径。
            let expect_len = w * hh * if h.alpha_depth == 8 { 2 } else { 1 };
            assert_eq!(
                h.mip_lengths[mip as usize], expect_len,
                "{name} mip{mip} 段长"
            );
            if h.alpha_depth == 8 && h.tag != 5 {
                alpha8_mips += 1;
            }
            decoded_mips += 1;
        }
        decoded_files += 1;
    }

    assert_eq!(decoded_files, expect_total, "{archive_name} type=1 总数");
    assert_eq!(
        cross, expect_cross,
        "{archive_name} tag×α 分布（E-0057 实测）"
    );
    assert_eq!(
        zero_palette, expect_zero_palette,
        "{archive_name} 全零调色板例数"
    );
    assert!(decoded_mips > 0 && alpha8_mips > 0);
    println!(
        "{archive_name}: {decoded_files} 档 / {decoded_mips} mip 全解码通过（其中含 α 数组 {alpha8_mips} mip），全零调色板 {zero_palette} 例"
    );
}

#[test]
fn sweep_war3() {
    sweep("war3.mpq");
}

#[test]
fn sweep_war3x() {
    sweep("War3x.mpq");
}

/// 固定样本：四种实测组合各一，全 mip 解码 + 语义观察 + mip0 哈希锚。
#[test]
fn samples_decode_with_semantics() {
    let mut war3 = open("war3.mpq");
    let mut war3x = open("War3x.mpq");
    let crypt = CryptTable::new();

    // (档, 路径, 组合, 语义断言)
    let cases: [(&str, &str, (u32, u32)); 5] = [
        // (3,8) gate=0 单 mip 建筑阴影：α1 有置位有清零（阴影块浮在透明底上）。
        (
            "war3.mpq",
            "ReplaceableTextures\\Shadows\\BuildingShadowLarge.blp",
            (3, 8),
        ),
        // (4,8) 8 mip 选择圈：α4 应见多级值（实测全 16 级梯度）。
        (
            "war3.mpq",
            "ReplaceableTextures\\Selection\\SelectionCircleLarge.blp",
            (4, 8),
        ),
        // (5,0) 编辑器图标：无 α，纯 RGB565。
        (
            "war3.mpq",
            "ReplaceableTextures\\WorldEditUI\\Actions-AI.blp",
            (5, 0),
        ),
        // (5,8) 边界放置框：α 平面在场（段长=2×px）但解码不消费。
        (
            "war3.mpq",
            "ReplaceableTextures\\WorldEditUI\\BoundaryPlace.blp",
            (5, 8),
        ),
        // War3x (3,8) 阴影。
        (
            "War3x.mpq",
            "ReplaceableTextures\\Shadows\\ShadowAltarOfDepths.blp",
            (3, 8),
        ),
    ];

    for (archive_name, path, (want_tag, want_alpha)) in cases {
        let arc = if archive_name == "war3.mpq" {
            &mut war3
        } else {
            &mut war3x
        };
        let data = arc
            .read_file(&crypt, path.as_bytes())
            .unwrap_or_else(|e| panic!("{path}: {e}"));
        let h = Header::parse(&data).unwrap();
        assert_eq!(
            (h.tag, h.alpha_depth),
            (want_tag, want_alpha),
            "{path} 组合"
        );
        let nonzero = h.mip_lengths.iter().filter(|&&l| l != 0).count();
        for mip in 0..nonzero as u32 {
            let m = decode_palette_mip(&data, mip).unwrap();
            let (w, hh) = h.mip_dims(mip);
            assert_eq!((m.width, m.height), (w, hh), "{path} mip{mip}");
            let Pixels::U16(_, bytes) = &m.pixels else {
                panic!("{path} 格式")
            };
            if mip == 0 {
                let sha = common::sha256(bytes);
                println!(
                    "{path} mip0: {}x{} tag={} α={} sha256={}..{}",
                    m.width,
                    m.height,
                    h.tag,
                    h.alpha_depth,
                    hex(&sha[..4]),
                    hex(&sha[28..])
                );
            }
            // 语义观察（mip0）。
            if mip == 0 {
                let px16: Vec<u16> = bytes
                    .chunks_exact(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .collect();
                match want_tag {
                    3 => {
                        // α1：有置位亦有清零。
                        let set = px16.iter().filter(|&&v| v & 0x8000 != 0).count();
                        assert!(
                            set > 0 && set < px16.len(),
                            "{path} α1 置位 {set}/{}",
                            px16.len()
                        );
                    }
                    4 => {
                        // α4：多级值（梯度）。
                        let mut levels: Vec<u16> = px16.iter().map(|&v| v >> 12).collect();
                        levels.sort_unstable();
                        levels.dedup();
                        assert!(levels.len() >= 2, "{path} α4 级数 {}", levels.len());
                    }
                    5 => {
                        // (5,0)：段长 = px；(5,8)：段长 = 2×px（α 平面在场）而解码只读索引区。
                        let (w0, h0) = h.mip_dims(0);
                        let expect = if want_alpha == 8 { 2 } else { 1 };
                        assert_eq!(
                            h.mip_lengths[0] as usize,
                            (w0 * h0 * expect) as usize,
                            "{path} (5,{want_alpha}) 段长"
                        );
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
