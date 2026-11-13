//! E-0111 事实③④ / E-0188 事实④ 消费锚：FontFlags 八名表 + 位重映射链
//! （font 追加段）对摘要活档互证 + Game.dll 零桥名表逐项复验。
//!
//! 证据：`evidence/summaries/e0111-render-modifiers.txt`（事实③ 八名表 dump
//! / 事实④ 重映射链）、`evidence/summaries/e0188-textsrc-mech.txt`（FontFlags
//! 名表前 8 dword 机械值）。零桥=对 testdata 基准 Game.dll（sha256 e04d1716…）
//! 直读 0x6f959c98 表体：16 dword {名 VA, 位}×8 逐项 + 名串活档比对。

use std::path::Path;

use war3::font::{
    fontflags_flag, ENGINE_ITALIC_BIT, ENGINE_TO_LAYOUT, FONTFLAGS_DELIM_VA, FONTFLAGS_FRAME_FIELD,
    FONTFLAGS_LAYOUT_REMAP_FN, FONTFLAGS_READER_FN, FONTFLAGS_TABLE, FONTFLAGS_TABLE_VA,
    FONTFLAGS_TO_ENGINE,
};
use war3::pe::PeImage;

fn game_dll() -> Vec<u8> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone/Game.dll");
    let bin = std::fs::read(&p).expect("读 testdata 基准 Game.dll");
    assert!(
        sha256_prefix(&bin).starts_with("e04d1716603c075e"),
        "Game.dll 身份不符"
    );
    bin
}

fn summary(path: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../{path}"));
    std::fs::read_to_string(&p).expect("读摘要（git 管理档）")
}

/// 自足 SHA-256（只取前 16 hex；完整实现沿 mpq_effective_e0130 口径裁剪到本测需要）。
fn sha256_prefix(data: &[u8]) -> String {
    // 完整 FIPS 180-4（与 crate 内其它自足实现同源）。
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

/// 摘要事实③ 表行 `| N | NAME | 0x… |` → (名, 位) 序列。
fn parse_e0111_flags(text: &str) -> Vec<(String, u32)> {
    let start = text.find("== 事实③").expect("摘要含事实③节");
    let rest = &text[start..];
    let end = rest.find("== 事实⑤").unwrap_or(rest.len());
    rest[..end]
        .lines()
        .filter_map(|l| {
            let t = l.trim();
            let cells: Vec<&str> = t.split('|').map(|c| c.trim()).collect();
            if cells.len() >= 4 && cells[1].chars().all(|c| c.is_ascii_digit()) {
                let flag = u32::from_str_radix(cells[3].trim_start_matches("0x"), 16).ok()?;
                Some((cells[2].to_string(), flag))
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn flags_table_matches_e0111_dump() {
    let s = summary("evidence/summaries/e0111-render-modifiers.txt");
    let parsed = parse_e0111_flags(&s);
    assert_eq!(parsed.len(), 8, "八名表行数");
    for ((name, flag), (pn, pf)) in FONTFLAGS_TABLE.iter().zip(parsed.iter()) {
        assert_eq!(name, pn);
        assert_eq!(flag, pf);
    }
    // 查询面。
    assert_eq!(fontflags_flag("PASSWORDFIELD"), Some(0x100));
    assert_eq!(fontflags_flag("IGNORENEWLINES"), Some(0x2000));
    assert_eq!(fontflags_flag("ITALIC"), None, "八名表无斜体名（源侧沿留）");
}

#[test]
fn flags_table_live_readback() {
    let bin = game_dll();
    let pe = PeImage::parse(&bin).expect("PE 解析");
    for (i, (name, flag)) in FONTFLAGS_TABLE.iter().enumerate() {
        let base_rva = pe
            .va_to_rva(FONTFLAGS_TABLE_VA + (i * 8) as u32)
            .expect("表项 VA 在映射内");
        let off = pe.rva_to_offset(base_rva).expect("表项 offset");
        let name_va = u32::from_le_bytes(bin[off as usize..off as usize + 4].try_into().unwrap());
        let flag_val =
            u32::from_le_bytes(bin[off as usize + 4..off as usize + 8].try_into().unwrap());
        assert_eq!(flag_val, *flag, "表项 {i} 位值");
        let nrva = pe.va_to_rva(name_va).expect("名串 VA 在映射内");
        let noff = pe.rva_to_offset(nrva).expect("名串 offset");
        let raw = &bin[noff as usize..noff as usize + name.len()];
        assert_eq!(
            std::str::from_utf8(raw).unwrap(),
            *name,
            "表项 {i} 名串活档"
        );
        // 名串后随 NUL（C 串形态）。
        assert_eq!(bin[noff as usize + name.len()], 0, "名串 NUL 终止");
    }
}

#[test]
fn remap_chains_compose() {
    // E-0111 事实④：源位→引擎位→布局位两级链（两级表键对齐）。
    for (src, engine) in FONTFLAGS_TO_ENGINE {
        let hit = ENGINE_TO_LAYOUT
            .iter()
            .find(|(e, _)| *e == engine)
            .unwrap_or_else(|| panic!("引擎位 {engine:#x} 无二级映射"));
        let (_, layout) = *hit;
        // 两条具名合成位（IGNORECOLORCODES→colorDisable 0x800 / IGNORENEWLINES
        // →newlineDisable 0x1000）。
        if src == 0x1000 {
            assert_eq!(layout, 0x800);
        }
        if src == 0x2000 {
            assert_eq!(layout, 0x1000);
        }
        let _ = layout;
    }
    // 具名位端到端抽样（八名表→两级链）。
    for (src, want_layout) in [(0x1u32, 2u32), (0x8, 4), (0x1000, 0x800), (0x2000, 0x1000)] {
        let engine = FONTFLAGS_TO_ENGINE
            .iter()
            .find(|(s, _)| *s == src)
            .unwrap()
            .1;
        let layout = ENGINE_TO_LAYOUT
            .iter()
            .find(|(e, _)| *e == engine)
            .unwrap()
            .1;
        assert_eq!(layout, want_layout, "源位 {src:#x} 端到端");
    }
    // 常量锚（E-0111 事实④）。
    assert_eq!(FONTFLAGS_FRAME_FIELD, 0x1f0);
    assert_eq!(FONTFLAGS_LAYOUT_REMAP_FN, 0x6f17e_9c0);
    assert_eq!(FONTFLAGS_READER_FN, 0x6f081_920);
    assert_eq!(FONTFLAGS_DELIM_VA, 0x6f956_d8c);
    // E-0188 事实④：0x80=斜体切变钩（引擎位；源侧名沿留=不落名）。
    assert_eq!(ENGINE_ITALIC_BIT, 0x80);
    assert!(
        FONTFLAGS_TABLE.iter().all(|(_, f)| *f != 0x80),
        "八名表无 0x80 位（源侧名未证口径自洽）"
    );
}
