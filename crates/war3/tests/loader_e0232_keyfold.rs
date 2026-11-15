//! E-0232 事实⑨折叠链四体位级转录验证（消费刀，2026-11-15）。
//!
//! 证据面：`evidence/raw/out-20261114090315-e0232b-codec-0oq1.json` 四体汇编
//! （FUN_6f054450/4c0/770/500）+驱动体序（E-0127 G 节）+两张 .rdata 表
//! （DAT_6f9563f0 256B / UNK_6f956210 480B）活档直读。
//! 验证=python 独立实现交叉（`evidence/parsers/probe_e0232_keyfold.py`
//! 双跑同哈希）+结构性质锚；无运行期 oracle（消费方=CheckRevision 死码岛）。

mod common;

use common::sha256;
use std::path::Path;

use war3::loadsrc::keyfold::{
    bignum_mul_add, fold_cdkey, fold_digits, permute_120, sbox_pass, CDKEY_CHAR_TABLE,
    DIGIT_CHAIN_ADD, DIGIT_CHAIN_SEED, KEYFOLD_SBOX, PERMUTE_BITS,
};

fn corpus(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone")
        .join(name)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const CHARTABLE_SHA256: &str = "67adc57cc18be9508c589762f962d82aaf8961e52996a8b7965b894c24b2b329";
const SBOX_SHA256: &str = "538d10873a47425e36d6002996dad2e63eed77b1523b9cc6803d20eb700cc5c0";

/// 语料两真值 26 键串（E-0232 解码值锚，`e0232-codec.txt` 尾校验 oracle 同源）。
const GID_KEY: &[u8; 26] = b"444NJRRBRXVXE9G6TFCFMW68ZK";
const EXP_KEY: &[u8; 26] = b"X9K79PWXRK7YDPGTP84K24VGCD";

// python 独立参考实现钉值（probe_e0232_keyfold.py 双跑同哈希产物）。
const GID_DIGITS: &str = "3003112441103231400021420211400324342134124304310322";
const EXP_DIGITS: &str = "3240311303100304442320011402244303321232441131412220";

/// 两张表与活档 Game.dll 逐字节对合（零桥 .rdata 直读）。
fn live_table(va: u32, len: usize) -> Vec<u8> {
    let raw = std::fs::read(corpus("Game.dll")).expect("缺基准语料 Game.dll");
    assert_eq!(hex(&sha256(&raw)), GAME_DLL_SHA256, "Game.dll 身份门");
    let img =
        war3::pe::PeImage::parse(Box::leak(raw.into_boxed_slice())).expect("Game.dll 解析失败");
    let rva = img.va_to_rva(va).expect("VA→RVA");
    img.read(rva, len).expect(".rdata 表直读").to_vec()
}

#[test]
fn tables_match_live_image() {
    let ct = live_table(0x6f9563f0, 256);
    assert_eq!(hex(&sha256(&ct)), CHARTABLE_SHA256, "字符表活档哈希门");
    assert_eq!(ct, CDKEY_CHAR_TABLE.to_vec(), "字符表逐字节对合");

    let sb = live_table(0x6f956210, 480);
    assert_eq!(hex(&sha256(&sb)), SBOX_SHA256, "S 盒活档哈希门");
    let flat: Vec<u8> = KEYFOLD_SBOX
        .iter()
        .flat_map(|r| r.iter().copied())
        .collect();
    assert_eq!(sb, flat, "S 盒逐字节对合（行主序）");
}

#[test]
fn char_table_alphabet() {
    // 25 键符集 {2,4,6,7,8,9,B,C,D,E,F,G,H,J,K,M,N,P,R,T,V,W,X,Y,Z}+小写镜像
    // → 值 0..24；(v/5,v%5) 双双落五进制域；其余 212 字节全 0xff。
    let expected = "246789BCDEFGHJKMNPRTVWXYZ";
    for (i, ch) in expected.chars().enumerate() {
        assert_eq!(CDKEY_CHAR_TABLE[ch as usize], i as u8, "大写 {ch}");
        assert_eq!(
            CDKEY_CHAR_TABLE[ch.to_ascii_lowercase() as usize],
            i as u8,
            "小写镜像 {ch}"
        );
    }
    let valid = CDKEY_CHAR_TABLE.iter().filter(|&&v| v <= 24).count();
    assert_eq!(valid, 44, "6 数字×1+19 字母×2=44 个有效槽");
    assert_eq!(
        CDKEY_CHAR_TABLE.iter().filter(|&&v| v == 0xff).count(),
        256 - 44,
        "其余全 0xff"
    );
}

#[test]
fn digit_chain_positions_are_bijection() {
    // state 链保持奇偶性（+0x7b5=1973≡49 mod 52，两次=+98≡46 mod 52 偶步进）
    // ⇒ p1 覆盖全部 26 个偶位、p2 覆盖全部 26 个奇位：52 格恰好各写一次。
    let mut seen = [false; 52];
    let mut state = DIGIT_CHAIN_SEED;
    for _ in 0..26 {
        let p1 = (state + DIGIT_CHAIN_ADD) % 52;
        let p2 = (p1 + DIGIT_CHAIN_ADD) % 52;
        state = p2;
        assert!(!seen[p1 as usize] && !seen[p2 as usize], "位散列无碰撞");
        seen[p1 as usize] = true;
        seen[p2 as usize] = true;
    }
    assert!(seen.iter().all(|&s| s), "52 格全覆盖");
}

#[test]
fn digits_pinned_values() {
    let mut d = [0u8; 52];
    fold_digits(GID_KEY, &mut d);
    assert_eq!(
        d.iter().map(|&x| (b'0' + x) as char).collect::<String>(),
        GID_DIGITS,
        "gid 数字位钉值"
    );
    let mut e = [0u8; 52];
    fold_digits(EXP_KEY, &mut e);
    assert_eq!(
        e.iter().map(|&x| (b'0' + x) as char).collect::<String>(),
        EXP_DIGITS,
        "exp 数字位钉值"
    );
    assert!(d.iter().all(|&x| x <= 4), "合法键符数字位恒在五进制域");
}

#[test]
fn bignum_accumulation_identity() {
    // 驱动体 j=51..0 逐位 mul_add ⇒ bignum = Σ digits[j]·5^j（w0=最高字）。
    let mut d = [0u8; 52];
    fold_digits(GID_KEY, &mut d);
    let mut bn = [0u32; 4];
    for j in (0..52).rev() {
        let carry = bignum_mul_add(&mut bn, 5, d[j] as u32);
        assert_eq!(carry, 0, "合法输入域终进位恒 0");
    }
    let expect: u128 = d
        .iter()
        .enumerate()
        .map(|(j, &x)| x as u128 * 5u128.pow(j as u32))
        .sum();
    let got = (bn[0] as u128) << 96 | (bn[1] as u128) << 64 | (bn[2] as u128) << 32 | bn[3] as u128;
    assert_eq!(got, expect, "大数恒等（w0=最高字小端序）");
}

#[test]
fn mul_add_word_order_and_carry() {
    // w[3]=最低字：mul_add([0,0,0,0], .., 5, 1) 应把 1 放在 w3。
    let mut a = [0u32; 4];
    assert_eq!(bignum_mul_add(&mut a, 5, 1), 0);
    assert_eq!(a, [0, 0, 0, 1]);
    // 5^7=78125：w3 累乘无跨字。
    let mut b = [0u32; 4];
    b[3] = 1;
    for _ in 0..7 {
        bignum_mul_add(&mut b, 5, 0);
    }
    assert_eq!(b[3], 78125, "5^7 落 w3");
    // 跨字进位：0xffffffff*2+1 → w3=0xffffffff、w2=1。
    let mut c = [0u32; 4];
    c[3] = 0xffff_ffff;
    let carry = bignum_mul_add(&mut c, 2, 1);
    assert_eq!((c[3], c[2], carry), (0xffff_ffff, 1, 0), "跨字进位");
    // 终进位返回：全 ffff 乘 2 加 1 → 每字均 0xffffffff 进位 1，w0 出终进位 1。
    let mut d = [0xffff_ffffu32; 4];
    let carry2 = bignum_mul_add(&mut d, 2, 1);
    assert_eq!(carry2, 1, "w0 溢出终进位");
}

#[test]
fn sbox_rows_are_permutations() {
    for (k, row) in KEYFOLD_SBOX.iter().enumerate() {
        let mut sorted = *row;
        sorted.sort();
        assert_eq!(
            sorted,
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
            "行 {k} 双射"
        );
    }
}

#[test]
fn sbox_pass_smoke() {
    // 行 29 首步可手算：种子 nibble(29)=word0 位 20..23；链首 j=29 现读同位。
    // 值级对拍交给端到端钉值（python 交叉）；此处验证不变量：S 盒后 w0 高
    // 8 位（位 120..127）不在半字节域（nibble 0..29=位 0..119）原样保留。
    let mut bn = [0x89AB_0001u32, 0, 0, 0x7654_3210];
    let high = bn[0] >> 24;
    sbox_pass(&mut bn);
    assert_eq!(bn[0] >> 24, high, "位 120..127 不受 S 盒影响");
}

#[test]
fn permute_is_bijection() {
    let orig = [0x0123_4567u32, 0x89ab_cdef, 0xfedc_ba98, 0x7654_3210];
    let mut bn = orig;
    permute_120(&mut bn);
    // 逆映射重建：orig[(11t)%120] = permuted[t]。
    let mut back = [0u32; 4];
    for t in 0..PERMUTE_BITS {
        let src = (11 * t) % PERMUTE_BITS;
        let bit = (bn[3 - (src >> 5) as usize] >> (src & 31)) & 1;
        let w = 3 - (t >> 5) as usize;
        let sh = t & 31;
        back[w] |= bit << sh;
    }
    assert_eq!(
        (back[0] & 0xff_ffff, back[1], back[2], back[3]),
        (orig[0] & 0xff_ffff, orig[1], orig[2], orig[3]),
        "120 位域双射重建（w0 高 8 位域外）"
    );
}

#[test]
fn end_to_end_pinned_outputs() {
    // python 独立参考实现（probe_e0232_keyfold.py）双跑钉值。
    let g = fold_cdkey(GID_KEY);
    assert_eq!(g.product, 0x0000_0010, "gid product");
    assert_eq!(g.public, 0x000f_4273, "gid public");
    assert_eq!(hex(&g.private), "7efea30f8c01407fd6f7", "gid private");

    let e = fold_cdkey(EXP_KEY);
    assert_eq!(e.product, 0x0000_0013, "exp product");
    assert_eq!(e.public, 0x000f_465b, "exp public");
    assert_eq!(hex(&e.private), "153ad2bd614b3455f8cb", "exp private");
}

#[test]
fn case_insensitive_inputs_agree() {
    // 字符表大小写同值 ⇒ 折叠链大小写不敏感。
    let upper = fold_cdkey(GID_KEY);
    let lowered: [u8; 26] = GID_KEY.map(|c| c.to_ascii_lowercase());
    assert_eq!(upper, fold_cdkey(&lowered), "大小写镜像同折叠");
}
