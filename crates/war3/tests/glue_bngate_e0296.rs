//! E-0296 消费锚（w31 刀）：BN 可用门提取器转录（asm 级钉定）。
//! 期望值全部手算或语料 oracle（E-0232 解码物——loader_e0232 测试锚）。

use war3::glue::bngate::{
    bignum_mul_add, bn_gate_disabled, digitize_key, extract_key, gf_reduce, shuffle_bits, GF_TABLE,
    KEY_VALUE_TABLE,
};

/// 值表：25 有效字符+小写镜像（e0296e 256B 全量直读）。
#[test]
fn key_value_table_sparse() {
    assert_eq!(KEY_VALUE_TABLE[b'2' as usize], 0);
    assert_eq!(KEY_VALUE_TABLE[b'Z' as usize], 24);
    assert_eq!(KEY_VALUE_TABLE[b'z' as usize], 24); // 小写同值
    assert_eq!(KEY_VALUE_TABLE[b'g' as usize], 11);
    // 无效字符=0xff（0/1/3/5 与元音剔除）
    for ch in [
        b'0', b'1', b'3', b'5', b'A', b'I', b'O', b'U', b'a', b' ', 0x00, 0xff,
    ] {
        assert_eq!(KEY_VALUE_TABLE[ch as usize], 0xff, "char {ch:#x}");
    }
}

/// 数字化（手算前两步：pos=0x21→p₁=(0x21+0x7b5)%52=30、p₂=27；
/// 键 'X'→22 ⇒ digits[30]=22/5=4、digits[27]=22%5=2）。
#[test]
fn digitize_first_steps_hand_computed() {
    let key = *b"X9K79PWXRK7YDPGTP84K24VGCD";
    let digits = digitize_key(&key);
    assert_eq!(digits[30], 4, "X→22，22/5=4 @p1=30");
    assert_eq!(digits[27], 2, "X→22，22%5=2 @p2=27");
    // 第二字符 '9'→5：p1=(27+0x7b5)%52=2006%52=30? 手算：27+1973=2000；2000%52=2000-38*52=24
    // p2=(24+1973)%52=1997%52=1997-38*52=21 ⇒ digits[24]=1（5/5）、digits[21]=0（5%5）
    assert_eq!(
        (digits[24], digits[21]),
        (1, 0),
        "9→5，5/5=1@p1=24、5%5=0@p2=21"
    );
    // 全体数字域（有效键）：0..=4
    assert!(digits.iter().all(|&d| d <= 4));
}

/// 大数乘加（手算：acc=0 喂 d1=3 → limb3=3；再喂 d2=7 → 值=5×3+7=22）。
#[test]
fn bignum_mul_add_small_values() {
    let mut acc = [0u32; 4];
    bignum_mul_add(&mut acc, 3);
    assert_eq!(acc[3], 3);
    assert_eq!(acc[0], 0);
    bignum_mul_add(&mut acc, 7);
    assert_eq!(acc[3], 22, "5×3+7");
    // 进位跨 32 位肢：值>2^32 才入 limb2——手算下界：22×5^20+255×(5^20−1)/4
    // ≈2.1e14 ≫ 2^32 ⇒ 再喂 0xff×20 必跨肢
    for _ in 0..20 {
        bignum_mul_add(&mut acc, 0xff);
    }
    assert!(acc[2] > 0, "进位跨肢：limb2={}", acc[2]);
}

/// 洗牌=置换（asm 活路径 src=(src+0xb)%0x78；单点位 src p → dst 11p mod 120：
/// 11×11=121≡1 mod 120 ⇒ 逆元=11）。手算：src 位 1→dst 位 11；src 位 5→dst 55。
#[test]
fn shuffle_is_bit_permutation() {
    // 位 0 不动（11×0=0）
    let mut w = [0u32; 4];
    w[3] = 1; // 位 0
    shuffle_bits(&mut w);
    assert_eq!(w[3] & 1, 1);
    assert_eq!(w[3] & !1, 0, "除位 0 外 limb3 全零");
    // 位 1 → dst 11（dword 3-(11>>5)=3，bit 11）
    let mut w = [0u32; 4];
    w[3] = 0b10;
    shuffle_bits(&mut w);
    assert_eq!(w[3] >> 11 & 1, 1);
    assert_eq!(w[3] & !(1 << 11), 0);
    // 位 5 → dst 55（dword 3-(55>>5)=3-1=2，bit 55-32=23——55>>5=1）
    let mut w = [0u32; 4];
    w[3] = 0b100000; // 位 5
    shuffle_bits(&mut w);
    assert_eq!(w[2] >> 23 & 1, 1);
    assert_eq!(w[2] & !(1 << 23), 0);
    assert_eq!(w[3], 0);
    // 双射性：popcount 保持
    let mut w = [0x1357_9bdfu32, 0x2468_ace0, 0xfeed_face, 0x0bad_c0de];
    let pc = |w: &[u32; 4]| w.iter().map(|x| x.count_ones()).sum::<u32>();
    let before = pc(&w);
    shuffle_bits(&mut w);
    assert_eq!(pc(&w), before, "位置换保 popcount");
}

/// GF 走查：确定性+nibble 域保持（写回仅改写 nibble 值——4 位域不变式）。
#[test]
fn gf_reduce_deterministic_and_in_bounds() {
    // 语料中间值锚（python 镜像=e0296b raw 表逐字节直算）：exp 键大数后
    // 4 肢 → GF 后 4 肢全锚。
    let a = [0x002a_ad71u32, 0x1e91_f246, 0x45e9_c829, 0xc356_7d6d];
    let mut x = a;
    gf_reduce(&mut x);
    let mut y = a;
    gf_reduce(&mut y);
    assert_eq!(x, y, "同入同出");
    assert_eq!(
        x,
        [0x0056_cff3u32, 0x075d_0620, 0x068b_113c, 0x5949_b6dc],
        "GF 后 4 肢（raw 表直算镜像）"
    );
}

/// GF 表字节锚（表头三组 16B 零桥对拍=e0296b read_bytes bytes_hex 前缀）。
#[test]
fn gf_table_head_bytes() {
    assert_eq!(
        &GF_TABLE[..16],
        &[
            0x09, 0x04, 0x07, 0x0f, 0x0d, 0x0a, 0x03, 0x0b, 0x01, 0x02, 0x0c, 0x08, 0x06, 0x0e,
            0x05, 0x00
        ]
    );
    assert_eq!(GF_TABLE.len(), 0x2d0);
}

/// 端到端语料 oracle（E-0232 解码物）：font.exp 第二记录 outA=0x13（门=禁用）；
/// font.gid 第一记录 outA=0x10（门确查第二记录互证）。
#[test]
fn extract_corpus_keys_oracle() {
    let exp = *b"X9K79PWXRK7YDPGTP84K24VGCD";
    let (out_a, out_b, out_c) = extract_key(&exp);
    assert_eq!(out_a, 0x13, "exp(rec2) 出参 A==0x13——zh-CN 族键");
    assert_eq!(out_b, 0x000f_465b);
    assert_eq!(out_c, 0x3a15, "outC=acc[1] 低 16 位（raw 直算镜像）");
    let gid = *b"444NJRRBRXVXE9G6TFCFMW68ZK";
    let (ga, gb, _) = extract_key(&gid);
    assert_eq!(ga, 0x10, "gid(rec1)≠0x13——门输入确为第二记录");
    assert_eq!(gb, 0x000f_4273);
}

/// 门谓词（FUN_6f029ab0 asm 钉定）：count==2 ∧ 出参 A==0x13。
#[test]
fn bn_gate_predicate() {
    let exp = *b"X9K79PWXRK7YDPGTP84K24VGCD";
    let gid = *b"444NJRRBRXVXE9G6TFCFMW68ZK";
    assert!(bn_gate_disabled(2, &exp), "本语料：BN/Realm 按钮禁用");
    assert!(!bn_gate_disabled(1, &exp), "计数!=2 → 门 0");
    assert!(!bn_gate_disabled(2, &gid), "第二记录=gid 值 → 门 0");
}

