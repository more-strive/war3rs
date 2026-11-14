//! E-0232 事实⑦⑩ 闸门记录解码器（`font\font.gid/.exp/.clh/.ccd` 体级转录）。
//!
//! 源体（Game.dll，桥 raw e0232b/c/d 伪码+汇编）：
//!
//! - [`decode_record`] = `FUN_6f314ec0(buf@ECX, size@EDX, key@栈)`：尺寸门
//!   `size>8 ∧ (size−8)%0x40==0`；逐 0x40 块：读摘要 → 块序 `&7==0` 走 IDEA
//!   8 字节块变换（`FUN_6f315bd0`→表 `DAT_6fbe5808+ctx*0x68`）、否则恒等拷贝 →
//!   差减 `out[i] = work[i] − digest[(63−i)%20]`（逐字节）→ 块序 `&0xf==0` 把
//!   **解码物**回吸收进摘要（`FUN_6f315590` 恒 0x40 长）→ 原地写回；尾 8B：
//!   `byte4==0 ∧ dword0==摘要 h0` → 返回 `(size−8)−0x40+tail[5]`。
//! - [`RecordCodec::new`] = `FUN_6f315320(ctx=0, key)`：`srand(0x4fa7)` 取
//!   0x70 个 rand 低字节材料 → 密钥 0x40 环形复制（NUL 跳回 key[0]）→ SHA1LE
//!   摘要 → 清三槽摘要态 → 材料 `rnd[i] ^= digest[i%20]` → 三槽密钥编排
//!   （`FUN_6f315bf0` EDX==0 支：`b30` 展开 + `9e0` 逆编排）+ 各槽摘要态重置后
//!   吸收 `rnd[0x30..0x70)`。解码只用槽 0（`6f314ec0` 全程 `XOR ECX,ECX`）。
//! - 摘要 = `FUN_6f3155d0`：**SHA-1 变体**——IV/轮常数/W 展开/轮函数全标准，
//!   但 W 字按**小端**装载（无 bswap）且 rol5/rol30 用 SAR 算术移位拼装
//!   （`(x<<5)|(x SAR 27)`，符号位污染高位≠逻辑循环移位）；读出
//!   `FUN_6f315550` = 摘要态 h[5] 直拷（吸收恒整块、无终末填充）。
//! - IDEA 族：`FUN_6f315cd0` mod 65537 乘（0↔65536 群约定）、[`idea_inv`]
//!   （`FUN_6f315c60`，**桥 raw 未铺体**——零桥字节钉定见
//!   `evidence/summaries/e0232-codec.txt` ①节）、`FUN_6f315b30` 密钥编排
//!   （滑窗 `(k[((i+1)&7)]<<9)|(k[((i+2)&7)]>>7)` 于推进基=ROL-25 寄存器）、
//!   `FUN_6f3159e0` 逆编排（dk 布局=教科书 IDEA 逆表，逐位读自汇编）、
//!   `FUN_6f3158e0` 轮函数（8 轮+输出变换，寄存器流逐句对合）。
//!
//! 密钥语义（语料矩阵钉定，`e0232-codec.txt` ③④⑤节）：gid/exp/clh 用
//! `srand(0x150b)` 密钥流（[`crate::loader::shelltail::gate_prng_key`]）；
//! **ccd 的密钥=同档首条记录的解码物**（war3 族=gid、War3x/Patch 族=exp——
//! 与事实⑧版本闸两组模型同构；调用侧逐档接线未取证，语料 oracle 钉定）。
//!
//! 内建正确性 oracle=尾部校验：转录正确则语料九格全过（解码物=26 字符
//! CD-Key 形串/`YuJun`/`sgubon`，与事实⑦标记串、事实⑧ 0x20B 记录域对合）。

use crate::loader::shelltail::rand_next;

/// 密钥材料种子（`FUN_6f315320` `srand(0x4fa7)`）。
pub const KEY_MATERIAL_SEED: u32 = 0x4fa7;
/// rand 低字节材料长（0x70）。
pub const MATERIAL_LEN: usize = 0x70;
/// 密钥环形展开长（0x40 字节）。
pub const RING_LEN: usize = 0x40;
/// 密钥编排材料窗（槽 0 = `rnd[0..0x10]`）。
pub const SCHEDULE_KEY_LEN: usize = 0x10;
/// 摘要吸收窗起点（`rnd[0x30..0x70)`）。
pub const ABSORB_WINDOW_START: usize = 0x30;
/// 摘要态表槽距（`DAT_6fbe56f0 + ctx*0x5c`）。
pub const DIGEST_CTX_STRIDE: u32 = 0x5c;
/// 清表长度（`FUN_6f315530` memset 0x114=3 槽 / `FUN_6f315bb0` 0x138=3 槽）。
pub const DIGEST_TABLE_CLEAR: u32 = 0x114;
pub const CIPHER_TABLE_STRIDE: u32 = 0x68;
pub const CIPHER_TABLE_CLEAR: u32 = 0x138;
/// IDEA 子密钥数（52×u16）。
pub const IDEA_SUBKEYS: usize = 52;
/// SHA1LE IV（`FUN_6f3154f0`）。
pub const SHA1LE_IV: [u32; 5] = [
    0x6745_2301,
    0xefcd_ab89,
    0x98ba_dcfe,
    0x1032_5476,
    0xc3d2_e1f0,
];
/// 块长/尾长。
pub const BLOCK_LEN: usize = 0x40;
pub const TAIL_LEN: usize = 8;

// ---------------------------------------------------------------------------
// SHA-1 LE 变体压缩（FUN_6f3155d0）
// ---------------------------------------------------------------------------

/// 小端 W 装载 + SAR 形移位的 SHA-1 压缩一轮（FUN_6f3155d0 逐句）。
///
/// 与标准 SHA-1 的两处偏差均为字节级钉定：W 无 bswap；rol5/rol30 =
/// `(x<<n)|(x SAR (32−n))`（符号位顶入，非逻辑循环移位）。
pub fn sha1le_compress(h: &[u32; 5], block: &[u8; BLOCK_LEN]) -> [u32; 5] {
    let mut w = [0u32; 80];
    for (i, word) in w.iter_mut().enumerate().take(16) {
        *word = u32::from_le_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
    }
    for i in 16..80 {
        w[i] = w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16];
    }
    let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
    for i in 0..80 {
        let f = match i / 20 {
            0 => (b & c) | (!b & d),
            2 => ((b | c) & d) | (b & c),
            // 轮 2/4=三异或（汇编 XOR 三连）。
            _ => b ^ c ^ d,
        };
        let k = match i / 20 {
            0 => 0x5a82_7999,
            1 => 0x6ed9_eba1,
            2 => 0x8f1b_bcdc,
            _ => 0xca62_c1d6,
        };
        let rot5 = (a << 5) | ((a as i32) >> 27) as u32;
        let t = f
            .wrapping_add(rot5)
            .wrapping_add(e)
            .wrapping_add(k)
            .wrapping_add(w[i]);
        e = d;
        d = c;
        c = (b << 30) | ((b as i32) >> 2) as u32;
        b = a;
        a = t;
    }
    [
        h[0].wrapping_add(a),
        h[1].wrapping_add(b),
        h[2].wrapping_add(c),
        h[3].wrapping_add(d),
        h[4].wrapping_add(e),
    ]
}

// ---------------------------------------------------------------------------
// IDEA 族（FUN_6f315cd0 / 6f315c60 / 6f315b30 / 6f3159e0 / 6f3158e0）
// ---------------------------------------------------------------------------

/// mod 65537 乘（`FUN_6f315cd0`；0↔65536 群约定的 16 位表示）。
pub fn idea_mul(x: u16, y: u16) -> u16 {
    let a = u64::from(if x == 0 { 65536 } else { u32::from(x) });
    let b = u64::from(if y == 0 { 65536 } else { u32::from(y) });
    // (a*b) mod 65537 ∈ 0..=65536；as u16 截断即 &0xffff（65536→0）。
    ((a * b) % 65537) as u16
}

/// mod 65537 乘法逆（`FUN_6f315c60`，零桥钉定：0/1 直返、结果 &0xffff）。
pub fn idea_inv(v: u16) -> u16 {
    if v <= 1 {
        return v;
    }
    // 扩展欧几里得（模数 65537 素、v∈2..=65535 必逆）。
    let (mut t, mut new_t) = (0i64, 1i64);
    let (mut r, mut n) = (65537i64, i64::from(v));
    while n != 0 {
        let q = r / n;
        (t, new_t) = (new_t, t - q * new_t);
        (r, n) = (n, r - q * n);
    }
    debug_assert_eq!(r, 1, "mod 65537 必可逆");
    (t.rem_euclid(65537)) as u16
}

/// 密钥编排（`FUN_6f315b30`）：16B 种子 → 52 子密钥。
///
/// 滑窗推进基：生成第 `8b+8+i` 字时从基 `k[8b..8b+8]` 取
/// `k[8b+((i+1)&7)]<<9 | k[8b+((i+2)&7)]>>7`（=ROL-25 寄存器读法）。
pub fn idea_ks_ek(key16: &[u8; SCHEDULE_KEY_LEN]) -> [u16; IDEA_SUBKEYS] {
    let mut k = [0u16; IDEA_SUBKEYS];
    for i in 0..8 {
        k[i] = u16::from_le_bytes(key16[i * 2..i * 2 + 2].try_into().unwrap());
    }
    let mut b = 0usize; // 推进基（字）
    for m in 8..IDEA_SUBKEYS {
        let i = m - 8 - 8 * b; // 基内序 0..8
        k[m] = ((u32::from(k[8 * b + ((i + 1) & 7)]) << 9)
            | (u32::from(k[8 * b + ((i + 2) & 7)]) >> 7)) as u16;
        if i == 7 {
            b += 1;
        }
    }
    k
}

/// 逆编排（`FUN_6f3159e0` 逐位读自汇编；dk 布局=教科书 IDEA 逆表）。
pub fn idea_ks_dk(ek: &[u16; IDEA_SUBKEYS]) -> [u16; IDEA_SUBKEYS] {
    let mut dk = [0u16; IDEA_SUBKEYS];
    dk[0] = idea_inv(ek[48]);
    dk[1] = ek[49].wrapping_neg();
    dk[2] = ek[50].wrapping_neg();
    dk[3] = idea_inv(ek[51]);
    // 七轮组：m=42−6i、源 s=4+6i（自 9e0 局部数组写入位序逐位对合）。
    for i in 0..7usize {
        let m = 42 - 6 * i;
        let s = 4 + 6 * i;
        dk[m + 5] = ek[s + 1];
        dk[m + 4] = ek[s];
        dk[m + 3] = idea_inv(ek[s + 5]);
        dk[m + 2] = ek[s + 3].wrapping_neg();
        dk[m + 1] = ek[s + 4].wrapping_neg();
        dk[m] = idea_inv(ek[s + 2]);
    }
    dk[5] = ek[47];
    dk[4] = ek[46];
    dk[48] = idea_inv(ek[0]);
    dk[49] = ek[1].wrapping_neg();
    dk[50] = ek[2].wrapping_neg();
    dk[51] = idea_inv(ek[3]);
    dk
}

/// 轮函数（`FUN_6f3158e0`：8 轮 + 输出变换，寄存器流逐句）。
pub fn idea_apply(src8: &[u8; 8], sk: &[u16; IDEA_SUBKEYS]) -> [u8; 8] {
    let mut w = [
        u16::from_le_bytes([src8[0], src8[1]]),
        u16::from_le_bytes([src8[2], src8[3]]),
        u16::from_le_bytes([src8[4], src8[5]]),
        u16::from_le_bytes([src8[6], src8[7]]),
    ];
    let mut ki = 0usize;
    for _ in 0..8 {
        let t1 = idea_mul(w[0], sk[ki]);
        w[1] = w[1].wrapping_add(sk[ki + 1]);
        w[2] = w[2].wrapping_add(sk[ki + 2]);
        let t2 = idea_mul(w[3], sk[ki + 3]);
        let a = w[2] ^ t1;
        let mut e = idea_mul(a, sk[ki + 4]);
        let b = (t2 ^ w[1]).wrapping_add(e);
        let f = idea_mul(b, sk[ki + 5]);
        e = e.wrapping_add(f);
        w = [t1 ^ f, f ^ w[2], e ^ w[1], t2 ^ e];
        ki += 6;
    }
    let out = [
        idea_mul(w[0], sk[48]),
        w[2].wrapping_add(sk[49]),
        w[1].wrapping_add(sk[50]),
        idea_mul(w[3], sk[51]),
    ];
    let mut bytes = [0u8; 8];
    for (i, word) in out.iter().enumerate() {
        bytes[i * 2..i * 2 + 2].copy_from_slice(&word.to_le_bytes());
    }
    bytes
}

// ---------------------------------------------------------------------------
// init（FUN_6f315320，ctx 0）与解码门（FUN_6f314ec0）
// ---------------------------------------------------------------------------

/// 解码错误面（`6f314ec0` 三个失败出口：尺寸门/尾 byte4/尾校验 dword）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordDecodeError {
    /// 尺寸门：`size≤8 ∨ (size−8)%0x40≠0`。
    Size { len: usize },
    /// 尾 byte4 ≠ 0。
    TailByte4 { value: u8 },
    /// 尾校验 dword ≠ 摘要 h0。
    TailDigest { expected: u32, actual: u32 },
}

/// `FUN_6f315320` init 产物（摘要态 h + IDEA 子密钥表槽 0）。
pub struct RecordCodec {
    subkeys: [u16; IDEA_SUBKEYS],
    h: [u32; 5],
}

impl RecordCodec {
    /// `FUN_6f315320(ctx=0, key)` 逐序转录。
    pub fn new(key: &[u8]) -> Self {
        // srand(0x4fa7)+rand 低字节（含 0，无丢弃——与 6f314e50 门密钥不同）。
        let mut rnd = [0u8; MATERIAL_LEN];
        let mut state = KEY_MATERIAL_SEED;
        for b in rnd.iter_mut() {
            let (next, r) = rand_next(state);
            state = next;
            *b = (r & 0xff) as u8;
        }
        // 密钥 0x40 环形复制（NUL 跳回 key[0]）。
        let mut ring = [0u8; RING_LEN];
        let mut ki = 0usize;
        for slot in ring.iter_mut() {
            if key[ki] == 0 {
                ki = 0;
            }
            *slot = key[ki];
            ki += 1;
        }
        // 摘要 → 清三槽（FUN_6f315530）→ 材料 XOR 混合 → 三槽编排。
        let ring_digest = sha1le_compress(&SHA1LE_IV, &ring);
        let mut digest20 = [0u8; 20];
        for (i, word) in ring_digest.iter().enumerate() {
            digest20[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }
        for (i, b) in rnd.iter_mut().enumerate() {
            *b ^= digest20[i % 20];
        }
        let mut key16 = [0u8; SCHEDULE_KEY_LEN];
        key16.copy_from_slice(&rnd[0..SCHEDULE_KEY_LEN]);
        let subkeys = idea_ks_dk(&idea_ks_ek(&key16));
        // 槽 0 摘要态：重置 IV 后吸收 rnd[0x30..0x70)（6f3155c0+6f315590）。
        let mut window = [0u8; BLOCK_LEN];
        window.copy_from_slice(&rnd[ABSORB_WINDOW_START..MATERIAL_LEN]);
        let h = sha1le_compress(&SHA1LE_IV, &window);
        RecordCodec { subkeys, h }
    }

    /// 当前摘要态 20B（`FUN_6f315550` 直拷）。
    pub fn digest20(&self) -> [u8; 20] {
        let mut out = [0u8; 20];
        for (i, word) in self.h.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }
        out
    }

    /// 摘要吸收（`FUN_6f315590`：恒 0x40 整块）。
    fn absorb(&mut self, block: &[u8; BLOCK_LEN]) {
        self.h = sha1le_compress(&self.h, block);
    }
}

/// `FUN_6f314ec0` 解码门：原地解码 `buf`（`size=8+0x40k`），密钥 `key`。
///
/// 成功返回 `(size−8)−0x40+tail[5]`（=解码物有效长，语料=27/6/7）；
/// 尺寸门/尾 byte4/尾校验 dword 三失败面显式报错（无静默回退）。
pub fn decode_record(buf: &mut [u8], key: &[u8]) -> Result<u32, RecordDecodeError> {
    let size = buf.len();
    if size <= TAIL_LEN || (size - TAIL_LEN) % BLOCK_LEN != 0 {
        return Err(RecordDecodeError::Size { len: size });
    }
    let mut codec = RecordCodec::new(key);
    let payload = size - TAIL_LEN;
    let mut off = 0usize;
    let mut blk = 0u32;
    while off < payload {
        let mut block = [0u8; BLOCK_LEN];
        block.copy_from_slice(&buf[off..off + BLOCK_LEN]);
        let s20 = codec.digest20();
        let working: [u8; BLOCK_LEN] = if blk % 8 == 0 {
            let mut out = [0u8; BLOCK_LEN];
            for j in (0..BLOCK_LEN).step_by(8) {
                let chunk: &[u8; 8] = block[j..j + 8].try_into().unwrap();
                out[j..j + 8].copy_from_slice(&idea_apply(chunk, &codec.subkeys));
            }
            out
        } else {
            block
        };
        for i in 0..BLOCK_LEN {
            block[i] = working[i].wrapping_sub(s20[(63 - i) % 20]);
        }
        if blk % 16 == 0 {
            codec.absorb(&block);
        }
        buf[off..off + BLOCK_LEN].copy_from_slice(&block);
        off += BLOCK_LEN;
        blk += 1;
    }
    let tail = &buf[payload..];
    if tail[4] != 0 {
        return Err(RecordDecodeError::TailByte4 { value: tail[4] });
    }
    let expected = u32::from_le_bytes(tail[0..4].try_into().unwrap());
    if expected != codec.h[0] {
        return Err(RecordDecodeError::TailDigest {
            expected,
            actual: codec.h[0],
        });
    }
    Ok(payload as u32 - BLOCK_LEN as u32 + u32::from(tail[5]))
}
