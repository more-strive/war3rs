//! MPQ 加密/哈希算法
//!
//! 依据 wowdev.wiki/MPQ 规范实现；单元测试使用规范中给出的官方参考向量。
//! 所有运算均为 wrapping 的 u32 运算，与 C 原实现位对位一致。

use std::sync::OnceLock;

/// 哈希类型（同时是加密表段基址）
pub mod hash_type {
    /// 归档内查找表的起始桶：hash(name, 0x000) & (table_size - 1)
    pub const TABLE_OFFSET: u32 = 0x000;
    pub const NAME_A: u32 = 0x100;
    pub const NAME_B: u32 = 0x200;
    /// 文件加密密钥；哈希表/块表本身也用它加密
    pub const FILE_KEY: u32 = 0x300;
}

/// 生成 0x500 项加密查找表（5 段 × 0x100）
fn crypt_table() -> &'static [u32; 0x500] {
    static TABLE: OnceLock<Box<[u32; 0x500]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Box::new([0u32; 0x500]);
        let mut seed: u32 = 0x0010_0001;
        for i in 0..0x100 {
            for j in 0..5 {
                seed = (seed.wrapping_mul(125).wrapping_add(3)) % 0x2A_AAAB;
                let temp1 = (seed & 0xFFFF) << 16;
                seed = (seed.wrapping_mul(125).wrapping_add(3)) % 0x2A_AAAB;
                let temp2 = seed & 0xFFFF;
                table[i + j * 0x100] = temp1 | temp2;
            }
        }
        table
    })
}

/// MPQ 字符串哈希。
///
/// - `/` 归一化为 `\`，ASCII 小写转大写（仅 ASCII，其余字节原样参与）
/// - 归档内文件名匹配是大小写不敏感的
pub fn hash_string(name: &str, hash_type: u32) -> u32 {
    let table = crypt_table();
    let mut seed1: u32 = 0x7FED_7FED;
    let mut seed2: u32 = 0xEEEE_EEEE;
    for &byte in name.as_bytes() {
        let mut ch = byte;
        if ch == b'/' {
            ch = b'\\';
        }
        if ch.is_ascii_lowercase() {
            ch -= 0x20;
        }
        seed1 = table[(hash_type + ch as u32) as usize] ^ seed1.wrapping_add(seed2);
        seed2 = (ch as u32)
            .wrapping_add(seed1)
            .wrapping_add(seed2)
            .wrapping_add(seed2 << 5)
            .wrapping_add(3);
    }
    seed1
}

/// 哈希表（"(hash table)"）的加密密钥
pub fn hash_table_key() -> u32 {
    hash_string("(hash table)", hash_type::FILE_KEY)
}

/// 块表（"(block table)"）的加密密钥
pub fn block_table_key() -> u32 {
    hash_string("(block table)", hash_type::FILE_KEY)
}

/// 就地解密（按小端 u32 分组；长度非 4 倍数时尾部忽略）
pub fn decrypt_block(data: &mut [u8], key: u32) {
    let table = crypt_table();
    let mut key = key;
    let mut seed: u32 = 0xEEEE_EEEE;
    for chunk in data.chunks_exact_mut(4) {
        seed = seed.wrapping_add(table[0x400 + (key & 0xFF) as usize]);
        let value = u32::from_le_bytes(chunk.try_into().unwrap());
        let plain = value ^ key.wrapping_add(seed);
        chunk.copy_from_slice(&plain.to_le_bytes());
        key = ((!key << 0x15).wrapping_add(0x1111_1111)) | (key >> 0x0B);
        seed = plain
            .wrapping_add(seed)
            .wrapping_add(seed << 5)
            .wrapping_add(3);
    }
}

/// 就地加密（`decrypt_block` 的逆运算）
pub fn encrypt_block(data: &mut [u8], key: u32) {
    let table = crypt_table();
    let mut key = key;
    let mut seed: u32 = 0xEEEE_EEEE;
    for chunk in data.chunks_exact_mut(4) {
        seed = seed.wrapping_add(table[0x400 + (key & 0xFF) as usize]);
        let plain = u32::from_le_bytes(chunk.try_into().unwrap());
        let value = plain ^ key.wrapping_add(seed);
        chunk.copy_from_slice(&value.to_le_bytes());
        key = ((!key << 0x15).wrapping_add(0x1111_1111)) | (key >> 0x0B);
        seed = plain
            .wrapping_add(seed)
            .wrapping_add(seed << 5)
            .wrapping_add(3);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// wowdev.wiki 规范给出的加密表参考值
    #[test]
    fn crypt_table_reference_values() {
        let t = crypt_table();
        assert_eq!(t[0x000], 0x55C636E2, "table[0]");
        assert_eq!(t[0x100], 0x76F8C1B1, "table[0x100]");
        assert_eq!(t[0x200], 0x3DF6965D, "table[0x200]");
        assert_eq!(t[0x300], 0x15F261D3, "table[0x300]");
        assert_eq!(t[0x400], 0x193AA698, "table[0x400]");
    }

    /// wowdev.wiki 规范给出的 hash_string 参考值
    #[test]
    fn hash_string_reference_values() {
        assert_eq!(
            hash_string("(listfile)", hash_type::TABLE_OFFSET),
            0x5F3DE859
        );
        assert_eq!(hash_string("(hash table)", hash_type::FILE_KEY), 0xC3AF3770);
        assert_eq!(
            hash_string("(block table)", hash_type::FILE_KEY),
            0xEC83B3A3
        );
        assert_eq!(hash_string("file.txt", hash_type::TABLE_OFFSET), 0x3EA98D7A);
        assert_eq!(
            hash_string("path\\to\\file", hash_type::TABLE_OFFSET),
            0x534CC8EE
        );
    }

    /// 路径分隔符归一化 + 大小写不敏感
    #[test]
    fn hash_string_normalization() {
        assert_eq!(
            hash_string("path/to/file", hash_type::TABLE_OFFSET),
            hash_string("Path\\To\\File", hash_type::TABLE_OFFSET)
        );
    }

    /// 分组密码往返（加密后解密必须还原）
    #[test]
    fn cipher_roundtrip() {
        let original: [u8; 32] = [
            0x47, 0xD2, 0x9D, 0x99, 0x5C, 0x57, 0xB9, 0x51, 0xC5, 0x19, 0xB4, 0x81, 0x14, 0xAA,
            0x23, 0x42, 0x64, 0x18, 0x28, 0xDD, 0x74, 0x21, 0xF1, 0x39, 0x8D, 0xA3, 0x52, 0xF1,
            0xAB, 0xCC, 0x50, 0x1F,
        ];
        let mut buf = original;
        encrypt_block(&mut buf, 0xC1EB1CEF);
        // 已不是原文（几乎必然），且解密还原
        assert_ne!(buf, original);
        decrypt_block(&mut buf, 0xC1EB1CEF);
        assert_eq!(buf, original);
    }

    /// 长度非 4 倍数：尾部 1-3 字节保持不动，不 panic
    #[test]
    fn cipher_partial_tail() {
        let mut buf = vec![0xABu8; 10];
        encrypt_block(&mut buf, 0x1234_5678);
        encrypt_block(&mut buf, 0x1234_5678);
        assert_eq!(buf[9], 0xAB);
    }
}
