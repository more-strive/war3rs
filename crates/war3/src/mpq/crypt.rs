//! MPQ crypt 原语——Storm.dll（sha256 `f8f519cf…7d408e63eb`，1.27.0.52240）反汇编证据转录。
//!
//! 证据锚：docs/EVIDENCE.md E-0006 §二；原始输出
//! `evidence/raw/out-20261110032050-e6-crypt3-ldxk.json`（汇编）等，摘要
//! `evidence/summaries/e0006-mpq-war3-tables.txt`。字段/常数不得凭惯例改动。

/// hash/block 双表解密密钥串（FUN_15020af0 传入 FUN_1501fa60 的实参）。
pub const HASH_TABLE_KEY: &[u8] = b"(hash table)";
pub const BLOCK_TABLE_KEY: &[u8] = b"(block table)";
/// 密钥串哈希所用的表行号（FUN_15020af0 实参 3）。
pub const KEY_HASH_TYPE: u8 = 3;

/// Storm crypt 表（FUN_1501fae0 懒初始化的全局 `DAT_1504c458`）。
///
/// 0x500 个 u32、5 行×256；种子 0x100001，链式 `v=(v*125+3)%0x2aaaab`，
/// 每轮两步合并 `(hi<<16)|(lo&0xffff)`（SFile.cpp:0x340）。
#[derive(Clone)]
pub struct CryptTable([u32; 0x500]);

impl Default for CryptTable {
    fn default() -> Self {
        Self::new()
    }
}

impl CryptTable {
    /// FUN_1501fae0(0x100001)。
    pub fn new() -> Self {
        let mut table = [0u32; 0x500];
        let mut v: u32 = 0x100001;
        let next = |v: &mut u32| -> u32 {
            *v = (v.wrapping_mul(125).wrapping_add(3)) % 0x2aaaab;
            *v
        };
        for i in 0..0x100 {
            for row in 0..5 {
                let hi = next(&mut v);
                let lo = next(&mut v);
                table[row * 0x100 + i] = (hi << 16) | (lo & 0xffff);
            }
        }
        Self(table)
    }

    /// FUN_1501fa60(str, type)：双 seed 哈希。
    ///
    /// `seed1=0x7fed7fed`、`seed2=0xeeeeeeee`；每字节 `c=toupper(ch)`（CRT toupper
    /// 经 IAT 0x15041294；非 ASCII 域行为未取证，当前键/路径全 ASCII）：
    /// `seed1=(seed1+seed2)^table[type*0x100+c]`；`seed2=c+seed1+seed2*33+3`；返回 seed1。
    pub fn hash_string(&self, name: &[u8], hash_type: u8) -> u32 {
        let mut s1: u32 = 0x7fed7fed;
        let mut s2: u32 = 0xeeeeeeee;
        for &b in name {
            if b == 0 {
                break;
            }
            let c = (b as char).to_ascii_uppercase() as u32;
            s1 = s1.wrapping_add(s2) ^ self.0[hash_type as usize * 0x100 + c as usize];
            s2 = c
                .wrapping_add(s1)
                .wrapping_add(s2.wrapping_mul(33))
                .wrapping_add(3);
        }
        s1
    }

    /// FUN_1501f500(data, byte_len, key)：就地按 u32 解密（长度取 byte_len>>2）。
    ///
    /// `ch=0xeeeeeeee` 起：`ch+=table[0x400+(key&0xff)]`；`d^=ch+key`；
    /// `ch=ch*33+3+d`（d 为解密后值）；
    /// `key=(key>>11)|((~key<<21)+0x11111111)`（汇编指令序 NOT→SHL 0x15→ADD 0x11111111）。
    pub fn decrypt(&self, data: &mut [u8], key: u32) {
        let mut ch: u32 = 0xeeeeeeee;
        let mut key = key;
        for dword in data.chunks_exact_mut(4) {
            ch = ch.wrapping_add(self.0[0x400 + (key & 0xff) as usize]);
            let mut d = u32::from_le_bytes(dword.try_into().unwrap());
            d ^= ch.wrapping_add(key);
            dword.copy_from_slice(&d.to_le_bytes());
            ch = ch.wrapping_mul(33).wrapping_add(3).wrapping_add(d);
            key = (key >> 11) | (!key).wrapping_shl(21).wrapping_add(0x11111111);
        }
    }

    /// 双表密钥：`hash_string(HASH/BLOCK_TABLE_KEY, KEY_HASH_TYPE)`。
    pub fn table_key(&self, key: TableKey) -> u32 {
        let (name, ty) = match key {
            TableKey::Hash => (HASH_TABLE_KEY, KEY_HASH_TYPE),
            TableKey::Block => (BLOCK_TABLE_KEY, KEY_HASH_TYPE),
        };
        self.hash_string(name, ty)
    }
}

/// 双表密钥选择。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableKey {
    Hash,
    Block,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 探针 probe_e0006_decrypt.py 对 war3.mpq 实测的密钥（E-0006 §四）。
    #[test]
    fn table_keys_match_war3mpq_probe() {
        let c = CryptTable::new();
        assert_eq!(c.table_key(TableKey::Hash), 0xc3af3770);
        assert_eq!(c.table_key(TableKey::Block), 0xec83b3a3);
    }
}
