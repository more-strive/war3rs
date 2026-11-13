//! E-0188/E-0168 消费锚：CTextFrame 创建点 42 站→38 宿主逐屏落名
//! （glue::builders 追加段）对摘要活档互证 + Game.dll 零桥机械回验。
//!
//! 证据：`evidence/summaries/e0168-textchain.txt`（42 站机械清单）、
//! `evidence/summaries/e0188-textsrc-mech.txt`（38 宿主清单+三带）、
//! E-0064 ①（CMainMenu 槽55=FUN_6f2be270，E-0166 同锚）。零桥=对
//! testdata 基准 Game.dll（sha256 e04d1716…，动前核对）做 E8 rel32 逐站
//! 回验与函数连续性检查（CC-pad 启发式，注记在案）。

use std::path::Path;

use war3::glue::builders::{
    textframe_host_band_counts, TextFrameBand, BUILDERS, TEXTFRAME_CREATE_WRAPPER, TEXTFRAME_CTOR,
    TEXTFRAME_HOSTS_38, TEXTFRAME_STATIONS_42,
};
use war3::pe::PeImage;

fn game_dll() -> Vec<u8> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone/Game.dll");
    let bin = std::fs::read(&p).expect("读 testdata 基准 Game.dll（语料缺失=红）");
    // 身份门：EVIDENCE.md 基准哈希。
    let h = sha256_hex(&bin);
    assert!(
        h.starts_with("e04d1716603c075e"),
        "Game.dll 身份不符（动前核哈希）：{h}"
    );
    bin
}

fn summary(path: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../{path}"));
    std::fs::read_to_string(&p).expect("读摘要（git 管理档）")
}

fn hex_list(line: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i + 2 <= bytes.len() {
        if !line.is_char_boundary(i) {
            i += 1;
            continue;
        }
        if line[i..].starts_with("0x6f") || line[i..].starts_with("0x6F") {
            let hex: String = line[i + 2..]
                .chars()
                .take_while(|c| c.is_ascii_hexdigit())
                .collect();
            if hex.len() == 8 {
                out.push(u32::from_str_radix(&hex, 16).unwrap());
                i += 2 + hex.len();
                continue;
            }
        }
        i += 1;
    }
    out
}

fn sha256_hex(data: &[u8]) -> String {
    // 自足 SHA-256（FIPS 180-4）——沿 mpq_effective_e0130 口径。
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bitlen = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (i, v) in h.iter_mut().enumerate() {
            *v = v.wrapping_add([a, b, c, d, e, f, g, hh][i]);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

#[test]
fn station_list_matches_e0168_summary() {
    let s = summary("evidence/summaries/e0168-textchain.txt");
    let line = s
        .lines()
        .find(|l| l.contains("FUN_6f0a9560 E8 callers (42)"))
        .expect("E-0168 摘要 42 站行");
    assert_eq!(hex_list(line), TEXTFRAME_STATIONS_42, "42 站逐站全等");
}

#[test]
fn host_list_matches_e0188_summary() {
    let s = summary("evidence/summaries/e0188-textsrc-mech.txt");
    let line = s
        .lines()
        .find(|l| l.contains("宿主函数起点集 38 个"))
        .expect("E-0188 摘要 38 宿主行");
    let mut hosts = hex_list(line);
    hosts.sort_unstable();
    let mut mine: Vec<u32> = TEXTFRAME_HOSTS_38.iter().map(|h| h.va).collect();
    mine.sort_unstable();
    assert_eq!(hosts, mine, "38 宿主全等");
    // 带分布机械计数（E-0188 摘要分布 7/27/4；档文「共 24 宿主」措辞差异注记
    // 归 e0188.md 档尾，不改动证据）。
    assert_eq!(
        textframe_host_band_counts(),
        [
            (TextFrameBand::FrameMethod, 7),
            (TextFrameBand::GlueScreen, 27),
            (TextFrameBand::InGame, 4),
        ]
    );
}

#[test]
fn zero_bridge_all_42_stations_call_wrapper() {
    let bin = game_dll();
    let pe = PeImage::parse(&bin).expect("PE 解析");
    // 站址=E8 指令地址（回验两形：E8@站 或 E8@站-5〔站=返回地址形〕）。
    let mut ok_direct = 0usize;
    let mut ok_ret = 0usize;
    for &s in &TEXTFRAME_STATIONS_42 {
        let mut hit = false;
        if let Some(rva) = pe.va_to_rva(s) {
            if let Some(off) = pe.rva_to_offset(rva) {
                if bin[off as usize] == 0xE8 {
                    let rel = i32::from_le_bytes(
                        bin[off as usize + 1..off as usize + 5].try_into().unwrap(),
                    );
                    if s.wrapping_add(5).wrapping_add(rel as u32) == TEXTFRAME_CREATE_WRAPPER {
                        ok_direct += 1;
                        hit = true;
                    }
                }
            }
        }
        if !hit {
            if let Some(rva) = pe.va_to_rva(s - 5) {
                if let Some(off) = pe.rva_to_offset(rva) {
                    if bin[off as usize] == 0xE8 {
                        let rel = i32::from_le_bytes(
                            bin[off as usize + 1..off as usize + 5].try_into().unwrap(),
                        );
                        assert_eq!(
                            (s - 5).wrapping_add(5).wrapping_add(rel as u32),
                            TEXTFRAME_CREATE_WRAPPER,
                            "站 {s:#x} 返回地址形回验"
                        );
                        ok_ret += 1;
                    }
                }
            }
        }
    }
    assert_eq!(
        ok_direct + ok_ret,
        42,
        "42 站全部回验（直呼形 {ok_direct}/返回地址形 {ok_ret}）"
    );
}

/// 零桥启发式：va 区间内无 ≥4 连续 0xCC（跨函数 CC-pad 检测——连续性支持，
/// 非函数边界证明；注记见 builders.rs 追加段文档）。
fn no_cc_pad_between(pe: &PeImage, bin: &[u8], lo: u32, hi: u32) -> bool {
    let Some(r0) = pe.va_to_rva(lo).and_then(|r| pe.rva_to_offset(r)) else {
        return false;
    };
    let Some(r1) = pe.va_to_rva(hi).and_then(|r| pe.rva_to_offset(r)) else {
        return false;
    };
    let mut run = 0usize;
    for &b in &bin[r0 as usize..r1 as usize] {
        if b == 0xCC {
            run += 1;
            if run >= 4 {
                return false;
            }
        } else {
            run = 0;
        }
    }
    true
}

#[test]
fn title_and_mainmenu_attributions() {
    let bin = game_dll();
    let pe = PeImage::parse(&bin).expect("PE 解析");
    // Title：BUILDERS[0] ctor 同址精确对合 + 站在 ctor 体域。
    assert_eq!(BUILDERS[0].ctor_va, 0x6f2a_8ca0);
    assert_eq!(BUILDERS[0].frame_def, "Title");
    assert!(
        TEXTFRAME_STATIONS_42.contains(&0x6f2a_8d2f),
        "站 0x6f2a8d2f ∈ ctor 体域"
    );
    assert!(
        no_cc_pad_between(&pe, &bin, 0x6f2a_8ca0, 0x6f2a_8d2f),
        "Title ctor 连续性"
    );
    // 落名行一致。
    let title = TEXTFRAME_HOSTS_38
        .iter()
        .find(|h| h.va == 0x6f2a_8ca0)
        .unwrap();
    assert_eq!(title.screen, Some("Title"));
    // CMainMenu 槽55：宿主≥FUN_6f2be270 起点（E-0064 ①/E-0166）+ 站 0x6f2be4e0
    // 同域 + 零桥连续性支持。
    assert_eq!(
        TEXTFRAME_HOSTS_38
            .iter()
            .find(|h| h.va == 0x6f2b_e4b9)
            .unwrap()
            .screen,
        Some("MainMenuFrame")
    );
    assert!(0x6f2b_e4b9 >= 0x6f2b_e270);
    assert!(TEXTFRAME_STATIONS_42.contains(&0x6f2b_e4e0));
    assert!(
        no_cc_pad_between(&pe, &bin, 0x6f2b_e270, 0x6f2b_e4e0),
        "CMainMenu 槽55 体域连续性（启发式）"
    );
    // 构造体常量锚（E-0168）。
    assert_eq!(TEXTFRAME_CTOR, 0x6f0a_9000);
    assert_eq!(TEXTFRAME_CREATE_WRAPPER, 0x6f0a_9560);
}
