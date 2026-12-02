//! E-0250 增补八 C28..C32 消费真字节对拍（`e0250j-pathclose-emu.txt` Sec 1..5）。
//!
//! 期望值机械解析自 `evidence/summaries/e0250j-pathclose-emu.txt`（`probe_e0250j_pathclose_emu.py`
//! 169/169 PASS；Game.dll sha256 `e04d1716…0c3a`）。全部在 provider 域（世界÷32，原点
//! `[-12544,-6400]`）。C28 环扫/非单位支、C29 足迹 TGA 编码+64 吸附、C30 聚类/质心/限速、
//! C31 朝向归一化/两阶段清簇、C32 调度表/movetp/collision。
//!
//! 边界（本窗登记未决）：领队选取 `FUN_6f118e20`／编队方向 `FUN_6f11a030`／礼让判定
//! `FUN_6f117a40` 体不在库——Q4b 礼让位取自 oracle、只验 T 安装语义；M4_ctxB_degen 属
//! 路径聚类支 `FUN_6f10ef30`（未建模），只按 oracle 观测的单一 4 成员簇验质心/T（不验
//! 聚类形成与装速向量）；Q2b 64 吸附点对照独立参考模型 `py_snap64` 移植（oracle 只记
//! 64/64 计数）。

use std::collections::BTreeSet;

use war3::mpq::{Archive, CryptTable};
use war3::world_runtime::motion_cluster::{
    centroid, euclid_clusters, group_speed_cap, normalize_facing, ClusterClearState, ClusterMember,
};
use war3::world_runtime::motion_convert::{provider_to_world, world_to_provider};
use war3::world_runtime::motion_footprint::PathingFootprint;
use war3::world_runtime::motion_pathfind::{
    collision_to_radius90, deferred_ring_search, movetp_mapping, nonunit_search,
    path_block_mask_field, ring_search, slot_cat, try_footprint_lookup, MoveTypeDispatchTable,
    MoveTypeSubScheduler, RingRect,
};

const PRODUCT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0250j-pathclose-emu.txt"
);
const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
/// 地图域原点（[Agile+0x6c/0x70]；与 Q1/Q3 场景一致）。
const LO: [f32; 2] = [-12544.0, -6400.0];

fn load() -> String {
    std::fs::read_to_string(PRODUCT).expect("读 e0250j-pathclose-emu.txt")
}

fn line_with<'a>(txt: &'a str, needle: &str) -> &'a str {
    txt.lines()
        .find(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("缺行: {needle}"))
}

/// 从 `key` 之后首个连续十六进制串解析（跳过 `0x` 前缀；遇空格/逗号/括号/箭头停）。
fn hex_after(line: &str, key: &str) -> u32 {
    let i = line
        .find(key)
        .unwrap_or_else(|| panic!("缺 key [{key}] in [{line}]"))
        + key.len();
    let rest = &line[i..];
    let rest = rest.trim_start();
    let rest = rest.strip_prefix("0x").unwrap_or(rest);
    let n: String = rest.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
    u32::from_str_radix(&n, 16).unwrap_or_else(|_| panic!("坏 hex [{n}] after [{key}]"))
}

/// 从 `key` 之后首个连续十进制串解析。
fn dec_after(line: &str, key: &str) -> u32 {
    let i = line
        .find(key)
        .unwrap_or_else(|| panic!("缺 key [{key}] in [{line}]"))
        + key.len();
    let rest = line[i..].trim_start();
    let n: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    n.parse()
        .unwrap_or_else(|_| panic!("坏 dec [{n}] after [{key}]"))
}

/// 解析首个 `(a,b)` 内两枚 8 位 hex（`out=(4306b333,43794ccd)`）。
fn hex_pair_paren(line: &str, key: &str) -> (u32, u32) {
    let i = line.find(key).unwrap_or_else(|| panic!("缺 key [{key}]")) + key.len();
    let rest = &line[i..];
    let j = rest.find(|c: char| c.is_ascii_hexdigit()).unwrap();
    let rest = &rest[j..];
    let a = u32::from_str_radix(&rest[..8], 16).unwrap();
    let b = u32::from_str_radix(&rest[9..17], 16).unwrap();
    (a, b)
}

/// 解析首个 `[a,b]` 内两枚 8 位 hex（`out=(...)[43078000,437b8000]`）。
fn hex_pair_bracket(line: &str, key: &str) -> (u32, u32) {
    let i = line.find(key).unwrap() + key.len();
    let rest = &line[i..];
    let j = rest
        .find('[')
        .unwrap_or_else(|| panic!("无 '[' in [{line}]"));
    let rest = &rest[j + 1..];
    let a = u32::from_str_radix(&rest[..8], 16).unwrap();
    let b = u32::from_str_radix(&rest[9..17], 16).unwrap();
    (a, b)
}

/// 解析首个 `[XXXXXXXX]`（8 位 hex）位于 `key` 之后。
fn hex_bracket_after(line: &str, key: &str) -> u32 {
    let i = line
        .find(key)
        .unwrap_or_else(|| panic!("缺 key [{key}] in [{line}]"))
        + key.len();
    let rest = &line[i..];
    let j = rest
        .find('[')
        .unwrap_or_else(|| panic!("无 '[' after [{key}]"));
    let s = &rest[j + 1..];
    u32::from_str_radix(&s[..8], 16).unwrap()
}

fn b(v: f32) -> u32 {
    v.to_bits()
}

// ===== Sec 1 Q1 放置链搜索核 =====

#[test]
fn v_pc_q1a1_first_cell_free_returns_input_corner() {
    let txt = load();
    let line = line_with(&txt, "Q1a-1");
    let (ox, oy) = hex_pair_paren(line, "out=(");
    let rect = RingRect {
        y0: 249.3,
        x0: 134.7,
        y1: 249.3,
        x1: 134.7,
    };
    let got = ring_search(rect, 0, 5, false, |_x, _y| false).expect("首格可放");
    assert_eq!(b(got[0]), ox);
    assert_eq!(b(got[1]), oy);
    assert_eq!(got, [134.7_f32, 249.3_f32]);
}

#[test]
fn v_pc_q1a2_ring_expand_four_modes_two_flags() {
    let txt = load();
    let blocked: BTreeSet<(i32, i32)> = (133..136)
        .flat_map(|x| (248..251).map(move |y| (x, y)))
        .collect();
    let rect = RingRect {
        y0: 249.3,
        x0: 134.7,
        y1: 249.3,
        x1: 134.7,
    };
    for mode in 0u8..4 {
        for oflag in [false, true] {
            let needle = format!("Q1a-2 外扩 mode={mode} out_flag={}", oflag as u8);
            let line = line_with(&txt, &needle);
            let (ex, ey) = hex_pair_bracket(line, "out=(");
            let got = ring_search(rect, mode, 5, oflag, |x, y| blocked.contains(&(x, y)))
                .unwrap_or_else(|| panic!("{needle} 应命中"));
            assert_eq!(b(got[0]), ex, "{needle} x");
            assert_eq!(b(got[1]), ey, "{needle} y");
        }
    }
}

#[test]
fn v_pc_q1a3_all_blocked_budget_exhausted() {
    let txt = load();
    let line = line_with(&txt, "Q1a-3");
    assert_eq!(dec_after(line, "r="), 0, "oracle r 应为 0");
    let blocked: BTreeSet<(i32, i32)> = (130..139)
        .flat_map(|x| (245..254).map(move |y| (x, y)))
        .collect();
    let rect = RingRect {
        y0: 249.3,
        x0: 134.7,
        y1: 249.3,
        x1: 134.7,
    };
    assert!(ring_search(rect, 0, 3, false, |x, y| blocked.contains(&(x, y))).is_none());
}

#[test]
fn v_pc_q1a4_slot_cat_four_tiers() {
    let txt = load();
    let cases = [
        (0.25f32, 0u8),
        (0.499, 0),
        (0.5, 1),
        (0.999, 1),
        (1.0, 2),
        (1.499, 2),
        (1.5, 3),
        (2.25, 3),
    ];
    for (sv, exp) in cases {
        let needle = format!("Q1a-4 slot_f={sv:.3}");
        let line = line_with(&txt, &needle);
        // 两列 cat 与预期一致（oracle 文本）。
        let c6940 = dec_after(line, "6f0f6940 cat=");
        let c67b0 = dec_after(line, "6f0f67b0 cat=");
        assert_eq!(c6940, exp as u32, "{needle} 6f0f6940 cat");
        assert_eq!(c67b0, exp as u32, "{needle} 6f0f67b0 cat");
        assert_eq!(slot_cat(sv) as u32, exp as u32, "{needle} 本模 slot_cat");
    }
}

#[test]
fn v_pc_q1b_nonunit_branch_free_and_blocked() {
    let txt = load();
    // Q1b-1 空格：1 轮命中，out world=(-8240.00,1584.00)
    let line1 = line_with(&txt, "Q1b-1");
    assert_eq!(dec_after(line1, "r="), 1);
    assert_eq!(dec_after(line1, "调用67b0="), 1);
    let point_prov = world_to_provider([-8256.0, 1568.0], LO);
    let free = nonunit_search(point_prov, |_x, _y| false).expect("空格应命中");
    let world = provider_to_world(free, LO);
    assert_eq!(b(world[0]), b(-8240.0));
    assert_eq!(b(world[1]), b(1584.0));

    // Q1b-2 全阻 60x60：5 轮失败、原坐标不改
    let line2 = line_with(&txt, "Q1b-2");
    assert_eq!(dec_after(line2, "r="), 0);
    assert_eq!(dec_after(line2, "调用67b0="), 5);
    let blocked: BTreeSet<(i32, i32)> = (104..165)
        .flat_map(|x| (219..280).map(move |y| (x, y)))
        .collect();
    assert!(nonunit_search(point_prov, |x, y| blocked.contains(&(x, y))).is_none());
}

#[test]
fn v_pc_q1c_deferred_seed_minus_one_passthrough() {
    let txt = load();
    let line = line_with(&txt, "Q1c");
    let (ox, oy) = hex_pair_paren(line, "out=(");
    let rect = RingRect {
        y0: 249.3,
        x0: 134.7,
        y1: 249.3,
        x1: 134.7,
    };
    let (got, nested) = deferred_ring_search(0xFFFF_FFFF, rect, 0, 5, false, |_x, _y| false);
    let got = got.expect("透传应命中");
    assert_eq!(b(got[0]), ox);
    assert_eq!(b(got[1]), oy);
    assert_eq!(nested, 0);
}

// ===== SHA-256（C29 网格字节指纹） =====

fn sha256(data: &[u8]) -> [u8; 32] {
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
    let mut msg = data.to_vec();
    let bitlen = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut a = h;
        for i in 0..64 {
            let s1 = a[4].rotate_right(6) ^ a[4].rotate_right(11) ^ a[4].rotate_right(25);
            let ch = (a[4] & a[5]) ^ ((!a[4]) & a[6]);
            let t1 = a[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a[0].rotate_right(2) ^ a[0].rotate_right(13) ^ a[0].rotate_right(22);
            let maj = (a[0] & a[1]) ^ (a[0] & a[2]) ^ (a[1] & a[2]);
            let t2 = s0.wrapping_add(maj);
            a[7] = a[6];
            a[6] = a[5];
            a[5] = a[4];
            a[4] = a[3].wrapping_add(t1);
            a[3] = a[2];
            a[2] = a[1];
            a[1] = a[0];
            a[0] = t1.wrapping_add(t2);
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(a[i]);
        }
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}

fn hex16(bytes: &[u8]) -> String {
    bytes.iter().take(8).map(|x| format!("{x:02x}")).collect()
}

#[test]
fn v_pc_sha256_selftest() {
    assert_eq!(
        hex16(&sha256(b"abc")),
        "ba7816bf8f01cfea",
        "SHA-256 自检（\"abc\"）"
    );
}

// ===== Sec 2 Q2 足迹 TGA 与格架吸附 =====

const Q2_SAMPLES: [&str; 8] = [
    r"PathTextures\4x4SimpleSolid.tga",
    r"PathTextures\12x12Simple.tga",
    r"PathTextures\12x12WallFountain.tga",
    r"PathTextures\2x2Cyan.tga",
    r"PathTextures\2x2Unflyable.tga",
    r"PathTextures\CliffCollapse0Path.tga",
    r"PathTextures\24x24Unflyable.tga",
    r"PathTextures\16x16Goldmine.tga",
];

/// 覆盖序链 `War3Patch→War3xLocal→War3x→war3` 读 MPQ 文件；无任一份打开返回 `None`
/// （语料缺失→跳过 Sec 2，其余节照跑）。
fn mpq_overlay() -> Option<Vec<Archive>> {
    let chain = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];
    let mut archs = Vec::new();
    for name in chain {
        let p = std::path::Path::new(CORPUS).join(name);
        if let Ok(a) = Archive::open(&p) {
            archs.push(a);
        }
    }
    if archs.is_empty() {
        None
    } else {
        Some(archs)
    }
}

fn read_overlay(archs: &mut [Archive], crypt: &CryptTable, name: &str) -> Option<Vec<u8>> {
    for a in archs.iter_mut() {
        if let Ok(b) = a.read_file(crypt, name.as_bytes()) {
            return Some(b);
        }
    }
    None
}

fn parse_tokens(line: &str) -> Vec<&str> {
    line.split_whitespace().collect()
}

#[test]
fn v_pc_q2a_footprint_from_real_tga() {
    let Some(mut archs) = mpq_overlay() else {
        eprintln!("跳过 Q2：语料 testdata 缺失");
        return;
    };
    let crypt = CryptTable::new();
    let txt = load();
    for name in Q2_SAMPLES {
        let line = line_with(&txt, name);
        let toks = parse_tokens(line);
        // toks: [Q2a, name, [+8]=.., [+0xc]=.., half=(..), flag64=.., len=.., match=.., sha16=..]
        let rows: u16 = toks[2].split('=').nth(1).unwrap().parse().unwrap();
        let cols: u16 = toks[3].split('=').nth(1).unwrap().parse().unwrap();
        let flag64: u32 = toks[5].split('=').nth(1).unwrap().parse().unwrap();
        let len: usize = toks[6].split('=').nth(1).unwrap().parse().unwrap();
        let sha16 = toks[8].split('=').nth(1).unwrap();

        let raw = read_overlay(&mut archs, &crypt, name).unwrap_or_else(|| panic!("MPQ 缺 {name}"));
        let fp = try_footprint_lookup(&raw).unwrap_or_else(|e| panic!("{name} TGA 解码失败 {e:?}"));
        assert_eq!((fp.rows, fp.cols), (rows, cols), "{name} 行列");
        assert_eq!(fp.flag64, flag64, "{name} flag64");
        assert_eq!(fp.grid.len(), len, "{name} 网格长");
        assert_eq!(b(fp.half()[0]), b(rows as f32 * 16.0), "{name} half_x");
        assert_eq!(b(fp.half()[1]), b(cols as f32 * 16.0), "{name} half_y");
        assert_eq!(&hex16(&sha256(&fp.grid)), sha16, "{name} 网格 sha16");
    }
}

/// `py_snap64` 独立参考模型移植（`probe_e0250j_pathclose_emu.py`）。
fn py_snap64(fp8: u32, fp0c: u32, x: f32, y: f32, rot: u8) -> [f32; 2] {
    let (neg_x, neg_y, off_x, off_y) = if rot == 0 || rot == 2 {
        ((!fp8) & 1, (!fp0c) & 1, (fp8 >> 1) & 1, (fp0c >> 1) & 1)
    } else {
        ((!fp0c) & 1, (!fp8) & 1, (fp0c >> 1) & 1, (fp8 >> 1) & 1)
    };
    let sx = x < 0.0;
    let sy = y < 0.0;
    let mut ix = x.trunc() as i64;
    let mut iy = y.trunc() as i64;
    ix -= ix - ((ix as f64 / 64.0).trunc() as i64) * 64;
    iy -= iy - ((iy as f64 / 64.0).trunc() as i64) * 64;
    let mut ox = off_x as i64;
    let mut oy = off_y as i64;
    if sx {
        ox = -ox;
    }
    if sy {
        oy = -oy;
    }
    let mut rx = (ix + ox * 32) as f32;
    let mut ry = (iy + oy * 32) as f32;
    if neg_x == 0 {
        rx += if sx { -16.0 } else { 16.0 };
    }
    if neg_y == 0 {
        ry += if sy { -16.0 } else { 16.0 };
    }
    [rx, ry]
}

#[test]
fn v_pc_q2b_snap64_against_reference_model() {
    let Some(mut archs) = mpq_overlay() else {
        eprintln!("跳过 Q2：语料 testdata 缺失");
        return;
    };
    let crypt = CryptTable::new();
    let quads = [
        r"PathTextures\4x4SimpleSolid.tga",
        r"PathTextures\2x2Cyan.tga",
        r"PathTextures\CliffCollapse0Path.tga",
        r"PathTextures\24x24Unflyable.tga",
    ];
    let mut ok = 0;
    for name in quads {
        let raw = read_overlay(&mut archs, &crypt, name).unwrap_or_else(|| panic!("MPQ 缺 {name}"));
        let fp = PathingFootprint::from_tga(&raw).unwrap();
        for rot in 0u8..4 {
            for (x, y) in [
                (100.5f32, 200.5f32),
                (-100.5, 200.5),
                (100.5, -200.5),
                (-100.5, -200.5),
            ] {
                let got = fp.snap64(x, y, rot);
                let exp = py_snap64(fp.rows as u32, fp.cols as u32, x, y, rot);
                assert_eq!(b(got[0]), b(exp[0]), "{name} rot={rot} ({x},{y}) x");
                assert_eq!(b(got[1]), b(exp[1]), "{name} rot={rot} ({x},{y}) y");
                ok += 1;
            }
        }
    }
    assert_eq!(ok, 64, "4 档×4 旋转×4 象限");
}

// ===== Sec 3 Q3 多成员簇 =====

fn member(w: [f32; 2], speed_world: f32) -> ClusterMember {
    ClusterMember {
        pos: world_to_provider(w, LO),
        speed_world,
        rec_flags: 0,
    }
}

/// 解析 `成员=[3, 1]` → Vec<usize>（升序输入）。
fn parse_members(line: &str) -> Vec<usize> {
    let i = line.find("成员=[").unwrap() + "成员=[".len();
    let rest = &line[i..];
    let j = rest.find(']').unwrap();
    rest[..j]
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect()
}

#[test]
fn v_pc_q3_euclid_clusters_centroid_group_speed() {
    let txt = load();
    // (tag, specs[(world, speed)], euclid)。degen 属路径聚类支（未建模）→ euclid=false，
    // 按 oracle 观测的单一 4 成员簇喂入，只验质心/T（不验聚类形成与装速向量）。
    let cases: [(&str, Vec<([f32; 2], f32)>, bool); 4] = [
        (
            "M2_close",
            vec![([-8256.0, 1568.0], 190.0), ([-8192.0, 1568.0], 270.0)],
            true,
        ),
        (
            "M4_split_3+1",
            vec![
                ([-8256.0, 1568.0], 200.0),
                ([-8192.0, 1568.0], 240.0),
                ([-8256.0, 1632.0], 280.0),
                ([-6400.0, 1568.0], 320.0),
            ],
            true,
        ),
        (
            "M4_all",
            vec![
                ([-8256.0, 1568.0], 160.0),
                ([-8192.0, 1568.0], 200.0),
                ([-8256.0, 1632.0], 240.0),
                ([-8192.0, 1632.0], 280.0),
            ],
            true,
        ),
        (
            "M4_ctxB_degen",
            vec![
                ([-8256.0, 1568.0], 200.0),
                ([-8192.0, 1568.0], 240.0),
                ([-8256.0, 1632.0], 280.0),
                ([-6400.0, 1568.0], 320.0),
            ],
            false,
        ),
    ];

    for (tag, specs, euclid) in cases {
        let line = line_with(&txt, tag);
        let exp_sizes = parse_members(line);
        let (ex_cent, ey_cent) = hex_pair_bracket(line, "质心=(");
        let t_bits = hex_bracket_after(line, "T=");

        let members: Vec<ClusterMember> = specs.iter().map(|(w, s)| member(*w, *s)).collect();

        // 聚类：欧氏场景用 euclid_clusters 推导；degen 用 oracle 观测的单簇 [0..n)。
        let clusters: Vec<Vec<usize>> = if euclid {
            euclid_clusters(&members, 40.0)
        } else {
            vec![(0..members.len()).collect()]
        };
        let mut sizes: Vec<usize> = clusters.iter().map(|c| c.len()).collect();
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        assert_eq!(sizes, exp_sizes, "{tag} 簇成员分布");

        // 主簇（最大）。
        let main = clusters.iter().max_by_key(|c| c.len()).cloned().unwrap();
        let cen = centroid(&members, &main);
        assert!(
            (cen[0] - f32::from_bits(ex_cent)).abs() <= 1e-3
                && (cen[1] - f32::from_bits(ey_cent)).abs() <= 1e-3,
            "{tag} 质心偏差过大 vs emu {:?}",
            (f32::from_bits(ex_cent), f32::from_bits(ey_cent))
        );
        let naive_x = main.iter().map(|&i| members[i].pos[0]).sum::<f32>() / main.len() as f32;
        let naive_y = main.iter().map(|&i| members[i].pos[1]).sum::<f32>() / main.len() as f32;
        assert!(
            (cen[0] - naive_x).abs() <= 1e-3 && (cen[1] - naive_y).abs() <= 1e-3,
            "{tag} 质心 vs 均值"
        );

        // 群组限速 T 位（对礼让者为最大速的向量，min-over-all 与 min-over-非礼让同值）。
        let t = group_speed_cap(&members, &main);
        assert_eq!(b(t), t_bits, "{tag} T");

        // 欧氏场景帧 0 装速全=T（无礼让）。
        if euclid {
            let spd_bits = hex_list_after(line, "帧0装速=[");
            assert_eq!(spd_bits.len(), main.len(), "{tag} 装速数");
            for s in spd_bits {
                assert_eq!(s, t_bits, "{tag} 帧 0 装速应为 T");
            }
        }
    }
}

/// 解析 `帧0装速=['5.9375(40be0000)', ...]` 中每枚 `(XXXXXXXX)` 的 8 位 hex。
fn hex_list_after(line: &str, key: &str) -> Vec<u32> {
    let i = line.find(key).unwrap() + key.len();
    let rest = &line[i..];
    let mut out = Vec::new();
    let mut chars = rest.char_indices().peekable();
    while let Some((idx, c)) = chars.next() {
        if c == '(' {
            let s = &rest[idx + 1..];
            if s.len() >= 8 {
                let h = &s[..8];
                if h.chars().all(|c| c.is_ascii_hexdigit()) {
                    out.push(u32::from_str_radix(h, 16).unwrap());
                }
            }
        }
    }
    out
}

// ===== Sec 4 Q4 清簇 / 旗 0x200000 / 朝向归一化 =====

/// 从 Q4a 帧行解析 `(K.n, rec.flag, bound, mgr_present)`。
fn parse_q4a_frame(txt: &str, fr: u32) -> (u32, u32, bool, bool) {
    let line = line_with(txt, &format!("Q4a 帧 {fr}:"));
    let k_n = dec_after(line, "K.n=");
    let rec = hex_after(line, "rec.flag=");
    let (cx, _cy) = hex_pair_paren(line, "P.cluster=(");
    let mgr = hex_after(line, "mgr.3b8=");
    let bound = cx != 0xFFFF_FFFF;
    (k_n, rec, bound, mgr != 0)
}

#[test]
fn v_pc_q4a_two_phase_clear() {
    let txt = load();
    let (exp102, exp103, exp104, exp105) = (
        parse_q4a_frame(&txt, 102),
        parse_q4a_frame(&txt, 103),
        parse_q4a_frame(&txt, 104),
        parse_q4a_frame(&txt, 105),
    );

    let mut st = ClusterClearState::new_single(0);
    // 102：未到点
    let f = st.step(false);
    assert_eq!((f.k_n, f.rec_flag, f.bound, f.mgr_present), exp102, "帧102");
    // 103：到点→解绑，K.n 仍 1
    let f = st.step(true);
    assert_eq!((f.k_n, f.rec_flag, f.bound, f.mgr_present), exp103, "帧103");
    // 104：次帧清簇
    let f = st.step(false);
    assert_eq!((f.k_n, f.rec_flag, f.bound, f.mgr_present), exp104, "帧104");
    // 105：保持清空
    let f = st.step(false);
    assert_eq!((f.k_n, f.rec_flag, f.bound, f.mgr_present), exp105, "帧105");
}

#[test]
fn v_pc_q4a2_bit1000_gate_immediate_clear() {
    let txt = load();
    let line = line_with(&txt, "Q4a2");
    let exp_k_n = dec_after(line, "K.n=");
    let mut st = ClusterClearState::new_single(0x1000);
    let f = st.step(false);
    assert_eq!(f.k_n, exp_k_n, "bit 0x1000 门首帧即清簇");
    assert_eq!(f.k_n, 0);
}

#[test]
fn v_pc_q4b_yield_speed_install() {
    let txt = load();
    let line = line_with(&txt, "Q4b 0x200000");
    // recs=[('0x100000', '0x40be0000', '0x40be0000'), ('0x200000', '0x0', '0x0')]
    // 提取两员的 (flag, 记录速, P 装速)。
    let recs = parse_q4b_recs(line);
    assert_eq!(recs.len(), 2, "Q4b 两员");
    // 两员均速 190/32，礼让位取自 oracle（礼让身份判定体 6f117a40 未建模）。
    let members: Vec<ClusterMember> = recs
        .iter()
        .map(|(flag, _rs, _ps)| ClusterMember {
            pos: [0.0, 0.0],
            speed_world: 190.0,
            rec_flags: *flag,
        })
        .collect();
    let all: Vec<usize> = (0..members.len()).collect();
    let t = group_speed_cap(&members, &all);
    assert_eq!(b(t), 0x40be_0000, "Q4b T=190/32");
    let installed: Vec<u32> = members
        .iter()
        .map(|m| {
            if m.rec_flags & 0x0020_0000 != 0 {
                0
            } else {
                b(t)
            }
        })
        .collect();
    let exp_installed: Vec<u32> = recs.iter().map(|(_f, _rs, ps)| *ps).collect();
    assert_eq!(installed, exp_installed, "Q4b 礼让=0、先行=T");
}

/// 解析 Q4b `recs=[('0xflag', '0xrs', '0xps'), ...]` → Vec<(flag, rec_speed, p_speed)>。
fn parse_q4b_recs(line: &str) -> Vec<(u32, u32, u32)> {
    let i = line.find("recs=[").unwrap() + "recs=[".len();
    let rest = &line[i..];
    let mut out = Vec::new();
    // 每个 '(' 后三枚单引号包裹的 0x hex。
    let mut seg = rest;
    while let Some(p) = seg.find('(') {
        let after = &seg[p + 1..];
        let nums: Vec<u32> = after
            .split(|c: char| c == ',' || c == ')' || c == '\'')
            .filter_map(|t| {
                let t = t.trim();
                let t = t
                    .strip_prefix("0x")
                    .or_else(|| t.strip_prefix("0X"))
                    .unwrap_or(t);
                if !t.is_empty() && t.chars().all(|c| c.is_ascii_hexdigit()) && t.len() <= 8 {
                    u32::from_str_radix(t, 16).ok()
                } else {
                    None
                }
            })
            .take(3)
            .collect();
        if nums.len() == 3 {
            out.push((nums[0], nums[1], nums[2]));
        }
        seg = &after[after.find(')').map(|q| q + 1).unwrap_or(after.len())..];
        if out.len() >= 2 {
            break;
        }
    }
    out
}

#[test]
fn v_pc_q4c_facing_normalization_12_points() {
    let txt = load();
    let two_pi = std::f32::consts::TAU;
    let mut count = 0;
    let mut exact = 0;
    let mut multiples = 0;
    for line in txt.lines().filter(|l| l.contains("Q4c 6f053df0(x=")) {
        // Q4c 6f053df0(x= +7.000000, 2pi) =  +0.716815 [3f378137] ...
        let xi = line.find("x=").unwrap() + 2;
        let rest = &line[xi..];
        let comma = rest.find(',').unwrap();
        let xv: f32 = rest[..comma].trim().parse().unwrap();
        // 行内唯一 '[' 即结果位型括号。
        let lb = line.find('[').expect("Q4c 结果括号");
        let s = &line[lb + 1..];
        let exp = u32::from_str_radix(&s[..8], 16).unwrap();
        let ev = f32::from_bits(exp);
        let got = normalize_facing(xv, two_pi);
        // 2π 的整数倍（|x|>0）：引擎经近似倒数 6f053ff0 的残差 ~1e-6，非位级可复现
        // （R42 探针按 math.fmod 容差验证，未给位模型；本窗登记未决）。其余点须位级对齐。
        let ratio = xv / two_pi;
        let is_multiple = xv != 0.0 && (ratio - ratio.round()).abs() < 1e-3;
        if is_multiple {
            multiples += 1;
            assert!(
                (got - ev).abs() <= 3e-6 && got.signum() == ev.signum(),
                "Q4c 倍周期点 x={xv}: 模型 {got} vs 引擎 {ev}（应 ≤3e-6 且同号）"
            );
            assert!(got.abs() <= two_pi + 1e-5, "Q4c x={xv} 越界");
        } else {
            assert_eq!(b(got), exp, "Q4c x={xv} 位型须精确");
            exact += 1;
        }
        count += 1;
    }
    assert_eq!(count, 12, "Q4c 12 点");
    assert_eq!(exact, 8, "Q4c 8 个普通点位级对齐");
    assert_eq!(multiples, 4, "Q4c 4 个 2π 整数倍点容差");
}

// ===== Sec 5 Q5 调度表 / movetp / collision =====

#[test]
fn v_pc_q5a_static_dispatch_tiers() {
    let txt = load();
    let line = line_with(&txt, "Q5a");
    // 解析 ((5000, 3, 800), (2000, 2, 300), (400, 2, 900), (700, 1, 1100))
    let i = line.find("= ((").unwrap() + 2;
    let rest = &line[i..];
    let mut triples = Vec::new();
    for part in rest.split("), (") {
        let clean: String = part
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == ',')
            .collect();
        let nums: Vec<u32> = clean
            .split(',')
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse().ok())
            .collect();
        if nums.len() >= 3 {
            triples.push((nums[0], nums[1], nums[2]));
        }
        if triples.len() == 4 {
            break;
        }
    }
    assert_eq!(triples.len(), 4, "Q5a 四档");
    let table = MoveTypeDispatchTable::static_tiers();
    for entry in table.entries.iter() {
        for (t, &(u0, per, cap)) in entry.tiers.iter().zip(triples.iter()) {
            assert_eq!(t.dist_threshold as u32, u0);
            assert_eq!(t.reset_period as u32, per);
            assert_eq!(t.budget_limit, cap);
            assert_eq!((t.used, t.countdown, t.wait_queue_len), (0, 0, 0));
        }
    }
}

#[test]
fn v_pc_q5b_dispatch_countdown() {
    let txt = load();
    let line = line_with(&txt, "Q5b");
    let i = line.find("): [").unwrap() + 3;
    let rest = &line[i..];
    let nums: Vec<u32> = rest
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect();
    let exp: Vec<(u32, u32)> = nums.chunks(2).map(|c| (c[0], c[1])).collect();
    assert_eq!(exp.len(), 6, "Q5b 六帧");

    let mut sub = MoveTypeSubScheduler {
        dist_threshold: 5000,
        reset_period: 3,
        budget_limit: 800,
        used: 500,
        countdown: 2,
        wait_queue_len: 0,
    };
    let mut got = Vec::new();
    for _ in 0..6 {
        sub.tick_46f0();
        got.push((sub.used, sub.countdown));
    }
    assert_eq!(got, exp, "Q5b 倒计时序列");
}

#[test]
fn v_pc_q5c_crt_constants() {
    let txt = load();
    let line = line_with(&txt, "Q5c CRT");
    let checks: [(&str, u32); 7] = [
        ("0x6fbc6700=", 0xc7fa_0000),
        ("0x6fbc6714=", 0x4380_0000),
        ("0x6fbc6718=", 0x4080_0000),
        ("0x6fbc671c=", 0x3f73_3334),
        ("0x6fbc6720=", 0x3ea8_f5c3),
        ("0x6fbc6724=", 0x40b0_0001),
        ("0x6fbc673c=", 0x3f80_0000),
    ];
    for (key, exp) in checks {
        // 取 '=' 后括号内 8 位 hex（如 `-128000(c7fa0000)` → 括号里）。
        let i = line.find(key).unwrap() + key.len();
        let rest = &line[i..];
        let lp = rest.find('(').unwrap();
        let s = &rest[lp + 1..];
        let bits = u32::from_str_radix(&s[..8], 16).unwrap();
        assert_eq!(bits, exp, "Q5c {key}");
    }
}

#[test]
fn v_pc_q5d_movetp_block_mask() {
    let txt = load();
    let rows = [
        "foot", "horse", "hover", "fly", "float", "amph", "unbuild", "_", "none",
    ];
    for name in rows {
        let want = format!("movetp={name}");
        let line = txt
            .lines()
            .find(|l| {
                if !l.contains("Q5d") {
                    return false;
                }
                parse_tokens(l).get(1).copied() == Some(want.as_str())
            })
            .unwrap_or_else(|| panic!("Q5d 缺 movetp={name}"));
        let toks = parse_tokens(line);
        let enum_v = toks
            .iter()
            .find_map(|t| t.strip_prefix("enum="))
            .map(|s| u32::from_str_radix(s.trim_start_matches("0x"), 16).unwrap())
            .unwrap();
        let blk = toks
            .iter()
            .find_map(|t| t.strip_prefix("blk="))
            .map(|s| u32::from_str_radix(s.trim_start_matches("0x"), 16).unwrap())
            .unwrap();
        let occ = toks
            .iter()
            .find_map(|t| t.strip_prefix("occ="))
            .map(|s| u32::from_str_radix(s.trim_start_matches("0x"), 16).unwrap())
            .unwrap();
        let c9c = toks
            .iter()
            .find_map(|t| t.strip_prefix("[C+0x9c]="))
            .map(|s| u32::from_str_radix(s.trim_start_matches("0x"), 16).unwrap())
            .unwrap();
        // movetp=none / _ 同走缺省 (0,0,0)。
        let (e, bl, oc) = movetp_mapping(name);
        assert_eq!(e as u32, enum_v, "Q5d {name} enum");
        assert_eq!(bl as u32, blk, "Q5d {name} blk");
        assert_eq!(oc as u32, occ, "Q5d {name} occ");
        assert_eq!(path_block_mask_field(bl), c9c, "Q5d {name} [C+0x9c]");
    }
}

#[test]
fn v_pc_q5e_collision_to_radius90() {
    let txt = load();
    let mut count = 0;
    for line in txt.lines().filter(|l| l.contains("Q5e collision=")) {
        let i = line.find("collision=").unwrap() + "collision=".len();
        let rest = &line[i..];
        // 取到 "→" 前的浮点。
        let arrow = rest.find('→').unwrap();
        let col: f32 = rest[..arrow].trim().parse().unwrap();
        let p90 = hex_after(line, "[P+0x90]=");
        let got = collision_to_radius90(col);
        assert_eq!(b(got), p90, "Q5e collision={col} [P+0x90]");
        count += 1;
    }
    assert_eq!(count, 6, "Q5e 6 点");
}
