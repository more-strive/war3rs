//! JASS RNG（`FUN_6f199400` 位级转录）。
//!
//! 证据：E-0253 §7「RNG 核 FUN_6f199400」机械转录完备（伪码=
//! `evidence/raw/out-20261117042954-ev-p2-melee71-e-round2-zlzy.json`
//! batch_decompile 体）＋E-0269 §6 表 dump（`DAT_6f964e48` 1088B=272
//! dword，job e-round2 read_bytes，sha256 锚在
//! `evidence/summaries/ev-p3-arm_master.txt` §11）；GetRandomInt/
//! GetRandomReal 包装 asm=E-0269 主摘要 §12。
//!
//! 机械（伪码逐行）：
//! - 状态＝`{+0 dword 值，+4 dword 索引字}`（四字节索引 b24/b16/b8/b0
//!   packed：`((i24<<8|i16)<<8|i8)<<8|i0`——i24 为最高字节）；
//! - 每索引减步长（24/16/8/0 位索引分别 −4/−0xc/−0x18/−0x1c），下溢按
//!   回绕常量回卷（+0xb8/+0xc8〔=200〕/+0xd4/+0xd8）——索引域
//!   [0,188)/[0,212)/[0,236)/[0,244)（元素单位，Ghidra 指针算术=×4 字节）；
//! - 新值 = 旧值 + `rotl3(t[i8]) ^ rotl2(t[i16]) ^ t[i0] ^ rotl1s(t[i24])`
//!   （rotlN=无符号循环左移；rotl1s=「算术左移+符号位入」伪码形——位级
//!   与无符号 rotl1 等价：`(v<<1)|bit31(v)`）；
//! - 回写值与索引字，返回新值（i32 位型）。
//!
//! **种子口径（E-0269 未决⑤沿留）**：运行期种子来源未证——产品=显式
//! 状态注入（[`JassRng::new`]），缺省零态；宿主/测试按需固定口径注记。

/// RNG 步进表（`DAT_6f964e48` 272 dword 逐字节锁定；回绕上界 244 项全覆盖）。
#[rustfmt::skip]
pub const RNG_TABLE: [u32; 272] = [
    // 生成本：evidence/parsers/job-e-round2 read_bytes 0x6f964e48 len=1088
    0x9927148e, 0x08c7aafd, 0x1f3ee6d5, 0xda55bbf6, 0x6a4aa075, 0xff97bde8,
    0x9fbc9bde, 0x46a18a81, 0x63e30b6e, 0x5d6c7a76, 0xca69d388, 0x25b947c3,
    0x3fa2ab83, 0xba7c41a6, 0x0195ace5, 0xc109cf7e, 0x717062d9, 0x0205db8d,
    0x54ef8724, 0x3037d4c6, 0x7bcb1bd0, 0xecd8e4b8, 0xdcadce49, 0xc494a913,
    0x0dae398f, 0x0edd5218, 0x85f5fa78, 0x6dafd258, 0x3b53b2a4, 0xbe50a551,
    0x11f42dfc, 0xf1169848, 0x663ddf86, 0x2f2e445e, 0x176b0736, 0xb64c298b,
    0xe75f89e2, 0xe121a7cd, 0xed65c94d, 0x239ceefe, 0x04b77d33, 0x402a9a9e,
    0xf35b10b3, 0x921c7782, 0x571e4e20, 0x8c067222, 0xfb732c67, 0xbf0ac259,
    0x0cf95c79, 0x68121a28, 0x42193474, 0xf884c0b1, 0x9d15f038, 0x6f3af260,
    0x91eb90b4, 0x61357f1d, 0x5603325a, 0x932bc5a3, 0x434b0f80, 0x3ce0a8f7,
    0x2664d196, 0x4fcc45d7, 0xb5e9b0c8, 0xea31d600, 0xbf800000, 0xbf5de00d,
    0xbf3bb98c, 0xbf19999a, 0xbeeef34d, 0xbeaaa64c, 0xbe4ccccd, 0xbd889a02,
    0x3d889a02, 0x3e4ccccd, 0x3eaaa64c, 0x3eeef34d, 0x3f19999a, 0x3f3bb98c,
    0x3f5de00d, 0x3f800000, 0xc0000000, 0xbfeef007, 0xbfdddcc6, 0xbfcccccd,
    0xbfbbbcd3, 0xbfaaa993, 0xbf99999a, 0xbf8889a0, 0xbf6eecc0, 0xbf4ccccd,
    0xbf2aacda, 0xbf088659, 0xbecccccd, 0xbe888ce7, 0xbe087fcc, 0x00000000,
    0x3e087fcc, 0x3e888ce7, 0x3ecccccd, 0x3f088659, 0x3f2aacda, 0x3f4ccccd,
    0x3f6eecc0, 0x3f8889a0, 0x3f99999a, 0x3faaa993, 0x3fbbbcd3, 0x3fcccccd,
    0x3fdddcc6, 0x3feef007, 0x40000000, 0x00000000, 0xbf800000, 0xbf6eecc0,
    0xbf5de00d, 0xbf4ccccd, 0xbf3bb98c, 0xbf2aacda, 0xbf19999a, 0xbf088659,
    0xbeeef34d, 0xbecccccd, 0xbeaaa64c, 0xbe888ce7, 0xbe4ccccd, 0xbe087fcc,
    0xbd889a02, 0x00000000, 0x3d889a02, 0x3e087fcc, 0x3e4ccccd, 0x3e888ce7,
    0x3eaaa64c, 0x3ecccccd, 0x3eeef34d, 0x3f088659, 0x3f19999a, 0x3f2aacda,
    0x3f3bb98c, 0x3f4ccccd, 0x3f5de00d, 0x3f6eecc0, 0x3f800000, 0x00000000,
    0x00000000, 0x77073096, 0xee0e612c, 0x990951ba, 0x076dc419, 0x706af48f,
    0xe963a535, 0x9e6495a3, 0x0edb8832, 0x79dcb8a4, 0xe0d5e91e, 0x97d2d988,
    0x09b64c2b, 0x7eb17cbd, 0xe7b82d07, 0x90bf1d91, 0x1db71064, 0x6ab020f2,
    0xf3b97148, 0x84be41de, 0x1adad47d, 0x6ddde4eb, 0xf4d4b551, 0x83d385c7,
    0x136c9856, 0x646ba8c0, 0xfd62f97a, 0x8a65c9ec, 0x14015c4f, 0x63066cd9,
    0xfa0f3d63, 0x8d080df5, 0x3b6e20c8, 0x4c69105e, 0xd56041e4, 0xa2677172,
    0x3c03e4d1, 0x4b04d447, 0xd20d85fd, 0xa50ab56b, 0x35b5a8fa, 0x42b2986c,
    0xdbbbc9d6, 0xacbcf940, 0x32d86ce3, 0x45df5c75, 0xdcd60dcf, 0xabd13d59,
    0x26d930ac, 0x51de003a, 0xc8d75180, 0xbfd06116, 0x21b4f4b5, 0x56b3c423,
    0xcfba9599, 0xb8bda50f, 0x2802b89e, 0x5f058808, 0xc60cd9b2, 0xb10be924,
    0x2f6f7c87, 0x58684c11, 0xc1611dab, 0xb6662d3d, 0x76dc4190, 0x01db7106,
    0x98d220bc, 0xefd5102a, 0x71b18589, 0x06b6b51f, 0x9fbfe4a5, 0xe8b8d433,
    0x7807c9a2, 0x0f00f934, 0x9609a88e, 0xe10e9818, 0x7f6a0dbb, 0x086d3d2d,
    0x91646c97, 0xe6635c01, 0x6b6b51f4, 0x1c6c6162, 0x856530d8, 0xf262004e,
    0x6c0695ed, 0x1b01a57b, 0x8208f4c1, 0xf50fc457, 0x65b0d9c6, 0x12b7e950,
    0x8bbeb8ea, 0xfcb9887c, 0x62dd1ddf, 0x15da2d49, 0x8cd37cf3, 0xfbd44c65,
    0x4db26158, 0x3ab551ce, 0xa3bc0074, 0xd4bb30e2, 0x4adfa541, 0x3dd895d7,
    0xa4d1c46d, 0xd3d6f4fb, 0x4369e96a, 0x346ed9fc, 0xad678846, 0xda60b8d0,
    0x44042d73, 0x33031de5, 0xaa0a4c5f, 0xdd0d7cc9, 0x5005713c, 0x270241aa,
    0xbe0b1010, 0xc90c2086, 0x5768b525, 0x206f85b3, 0xb966d409, 0xce61e49f,
    0x5edef90e, 0x29d9c998, 0xb0d09822, 0xc7d7a8b4, 0x59b33d17, 0x2eb40d81,
    0xb7bd5c3b, 0xc0ba6cad,
];

/// JASS RNG 状态（单例 `*0x6fbc5fb0` 的产品承载）。
#[derive(Debug, Clone, PartialEq)]
pub struct JassRng {
    /// `[+0]` 当前值（i32 位型，wrapping 加法推进）。
    value: i32,
    /// `[+4]` 索引字（b24/b16/b8/b0 packed，最高字节=b24）。
    index_word: u32,
}

impl Default for JassRng {
    /// 缺省零态（种子=运行期未证域的显式口径）。
    fn default() -> Self {
        JassRng::new(0, 0)
    }
}

impl JassRng {
    /// 显式状态构造（种子=运行期未证域——注入方注记口径）。
    pub fn new(value: i32, index_word: u32) -> Self {
        JassRng { value, index_word }
    }

    /// 当前值（无步进）。
    pub fn value(&self) -> i32 {
        self.value
    }

    /// 索引字（无步进）。
    pub fn index_word(&self) -> u32 {
        self.index_word
    }

    /// `FUN_6f199400` 步进（thiscall ECX=状态；E-0253 §7 位级）。
    pub fn next(&mut self) -> i32 {
        let w = self.index_word;
        let b24 = w >> 24;
        let b16 = (w >> 16) & 0xff;
        let b8 = (w >> 8) & 0xff;
        let b0 = w & 0xff;
        // 各索引减步长，下溢回卷（伪码 int 比较形）。
        let i24 = if (b24 as i32 - 4) < 0 {
            b24 + 0xb8
        } else {
            b24 - 4
        };
        let i16 = if (b16 as i32 - 0xc) < 0 {
            b16 + 200
        } else {
            b16 - 0xc
        };
        let i8 = if (b8 as i32 - 0x18) < 0 {
            b8 + 0xd4
        } else {
            b8 - 0x18
        };
        let i0 = if (b0 as i32 - 0x1c) < 0 {
            b0 + 0xd8
        } else {
            b0 - 0x1c
        };
        let t = &RNG_TABLE;
        let rotl3 = |v: u32| (v << 3) | (v >> 29);
        let rotl2 = |v: u32| (v << 2) | (v >> 30);
        // 伪码形：`(*(int*)t << 1) | (int)(*(int*)t < 0)`——i32 左移溢出位
        // 丢弃+符号位入=无符号 rotl1 位级等价。
        let rotl1s =
            |v: u32| ((v as i32).wrapping_shl(1)) as u32 | u32::from((v & 0x8000_0000) != 0);
        let mixed = rotl3(t[i8 as usize])
            ^ rotl2(t[i16 as usize])
            ^ t[i0 as usize]
            ^ rotl1s(t[i24 as usize]);
        let new = self.value.wrapping_add(mixed as i32);
        self.value = new;
        self.index_word = (i24 << 24) | (i16 << 16) | (i8 << 8) | i0;
        new
    }
}
