//! E-0197/E-0191/E-0130 消费锚：JASS 类型 ID 码域→语料对合
//! （dialog 第十四面）三向互证。
//!
//! 三向：
//! ① **语料侧**——`Scripts\common.j`（E-0130 生效档清单登记：War3Patch.mpq
//!    166690B sha256 9cb04da1…；抽取走产品面 `mpq::Archive::read_file`，
//!    E-0006 通路）解析 `type`/`constant native` 声明；
//! ② **二进制签名串侧**——E-0191 串普查锚（`(I)Haidifficulty;`/
//!    `(Hgamedifficulty;)V`）在 Game.dll `.rdata` 字节级复现（零桥机械读）；
//! ③ **对合**——签名记号去 `H` 前缀恰为语料类型名
//!    （[`war3::dialog::SIG_ALIGNED_TYPES`]）。
//!
//! 码域常量（'aga+'/'lga+'）只断言常量值与档录一致；**码→语料名解码规则
//! 未证**（登记未决，不在此断言任何码↔名映射）。

use std::path::Path;

use war3::dialog::{
    sig_aligned_type, JASS_DIFFICULTY_NATIVES, JASS_DISPATCH_GATE, JASS_TYPE_ID_CAGENT,
    SIG_ALIGNED_TYPES, SIG_HANDLE_PREFIX, SIG_STRING_ANCHORS,
};
use war3::mpq::{Archive, CryptTable};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);

/// E-0130 生效档清单登记值（`Scripts\common.j` 行）。
const COMMON_J_SIZE: u64 = 166_690;
const COMMON_J_SHA256: &str =
    "9cb04da1c75dd30025d96fec12b4302c2f6a1f1a8c864b66d6cf52c65ecde924";

/// 自足 SHA-256（FIPS 180-4；crate 无 sha2 依赖，测试内实现——沿
/// mpq_effective_e0130 同款口径）。
mod sha256 {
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

    pub fn digest(data: &[u8]) -> [u8; 32] {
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
            h[0] = h[0].wrapping_add(a);
            h[1] = h[1].wrapping_add(b);
            h[2] = h[2].wrapping_add(c);
            h[3] = h[3].wrapping_add(d);
            h[4] = h[4].wrapping_add(e);
            h[5] = h[5].wrapping_add(f);
            h[6] = h[6].wrapping_add(g);
            h[7] = h[7].wrapping_add(hh);
        }
        let mut out = [0u8; 32];
        for (i, v) in h.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
        }
        out
    }

    pub fn hex(data: &[u8]) -> String {
        data.iter().map(|b| format!("{b:02x}")).collect()
    }
}

/// 按链序（E-0044 键值降序）抽 `Scripts\common.j`，返回 (档名, 字节)。
fn read_common_j() -> (&'static str, Vec<u8>) {
    // 生效档=E-0130 登记 War3Patch.mpq（exact）；仍按链序探查防覆盖漂移。
    const CHAIN: [(&str, &str); 4] = [
        ("War3Patch.mpq", "Scripts\\common.j"),
        ("War3xLocal.mpq", "Scripts\\common.j"),
        ("War3x.mpq", "Scripts\\common.j"),
        ("war3.mpq", "Scripts\\common.j"),
    ];
    let crypt = CryptTable::new();
    for (label, name) in CHAIN {
        let p = Path::new(CORPUS).join(label);
        if !p.is_file() {
            continue;
        }
        let mut arch = Archive::open(&p).expect("档打开失败");
        if arch.read_file(&crypt, name.as_bytes()).is_ok() {
            let data = arch.read_file(&crypt, name.as_bytes()).expect("读 common.j");
            return (label, data);
        }
    }
    panic!("四档均无 Scripts\\common.j（语料缺失=红，不静默）");
}

/// 语料 `type <名> extends <基>` 声明全集（保序去重）。
fn corpus_type_declarations(src: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in src.lines() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("type ") else {
            continue;
        };
        let mut it = rest.split_whitespace();
        let (Some(name), Some(extends_kw), Some(base)) = (it.next(), it.next(), it.next()) else {
            continue;
        };
        if extends_kw != "extends" {
            continue;
        }
        out.push((name.to_string(), base.trim_end().to_string()));
    }
    out
}

#[test]
fn common_j_identity_matches_e0130_effective_registry() {
    let (label, data) = read_common_j();
    assert_eq!(label, "War3Patch.mpq", "生效档=E-0130 登记档");
    assert_eq!(data.len() as u64, COMMON_J_SIZE, "字节数=E-0130 登记");
    let h = sha256::hex(&sha256::digest(&data));
    assert_eq!(h, COMMON_J_SHA256, "sha256=E-0130 生效档清单登记值");
}

#[test]
fn signature_notation_aligns_to_corpus_types() {
    let (_, data) = read_common_j();
    let src = String::from_utf8_lossy(&data).to_string();
    let types = corpus_type_declarations(&src);
    // 对合判据：签名记号去 H 前缀恰为语料 type 声明名（产品面判据）。
    for (sig, ty) in SIG_ALIGNED_TYPES {
        assert_eq!(&sig[1..], ty, "记号 {sig} 去 H 前缀=类型名");
        assert_eq!(sig_aligned_type(sig), Some(ty), "查询面");
        assert!(
            types.iter().any(|(n, _)| n == ty),
            "语料缺 type {ty} 声明"
        );
        let b = sig.as_bytes();
        assert_eq!(b[0], SIG_HANDLE_PREFIX, "{sig} 句柄记号前缀");
    }
    assert_eq!(sig_aligned_type("Hunit"), None, "未登记记号=None（不猜）");
    assert_eq!(sig_aligned_type("aidifficulty"), None, "无 H 前缀不匹配");
}

#[test]
fn difficulty_natives_declared_in_corpus() {
    let (_, data) = read_common_j();
    let src = String::from_utf8_lossy(&data).to_string();
    for native in JASS_DIFFICULTY_NATIVES {
        let declared = src
            .lines()
            .any(|l| l.contains("native ") && l.contains(native));
        assert!(declared, "语料缺 native {native} 声明");
    }
    // 语料难度类型 extends 基（声明存在即可，基名如实记录不断言具体值）。
    let types = corpus_type_declarations(&src);
    for ty in ["aidifficulty", "gamedifficulty"] {
        let hit = types.iter().find(|(n, _)| n == ty).expect("难度类型声明");
        assert!(!hit.1.is_empty(), "{ty} extends 基名非空");
    }
}

#[test]
fn binary_signature_strings_present_in_game_dll() {
    // E-0191 串普查字节级复现（零桥机械读； Game.dll 身份见模块头）。
    let bin = std::fs::read(GAME_DLL).expect("Game.dll 读失败（语料缺失=红）");
    for anchor in SIG_STRING_ANCHORS {
        assert!(
            bin.windows(anchor.len()).any(|w| w == anchor.as_bytes()),
            "Game.dll 缺签名串 {anchor}（E-0191 串普查锚）"
        );
    }
}

#[test]
fn jass_code_domain_constants_match_records() {
    // 码域常量与档录一致（E-0178 H2：小端 'aga+'/'lga+'）。
    assert_eq!(JASS_TYPE_ID_CAGENT, 0x2b61_6761);
    assert_eq!(JASS_DISPATCH_GATE, 0x2b61_676c);
    assert_eq!(JASS_TYPE_ID_CAGENT.to_le_bytes(), *b"aga+");
    assert_eq!(JASS_DISPATCH_GATE.to_le_bytes(), *b"lga+");
    // Game.dll 侧交叉锚：CAgent 类型 ID getter 返回常量（E-0178 H2 槽7 体
    // mov eax,0x2b616761;ret —— b8 61 67 61 2b c3 字节门，零桥机械读）。
    let bin = std::fs::read(GAME_DLL).expect("Game.dll 读失败");
    let needle: [u8; 6] = [0xb8, 0x61, 0x67, 0x61, 0x2b, 0xc3];
    assert!(
        bin.windows(6).any(|w| w == needle),
        "Game.dll 缺 CAgent 类型 ID getter 尾字节门（b8+aga++c3）"
    );
}
