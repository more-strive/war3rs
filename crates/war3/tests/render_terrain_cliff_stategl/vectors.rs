#![allow(clippy::unreadable_literal)]
//! 生成件——勿手改。由 `evidence/parsers/e0300-w11-vectors.py` 直接产出
//! （uc_emu32 跑 Game.dll 真字节；输入 sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a）。
//! 极性=`FUN_6f0ea2a0`(ecx=0x7f)；差量门=`FUN_6f0eb3c0`(ecx=edx=0x7f)；
//! alpha=`FUN_6f0e5200`；类号索引=0x6f737382..0x6f73739d 真字节片段；
//! 混合表=0x6fb66c30 原样 dword（SRC 前 6、DST 偏移 6）。

pub const PROJ_BITS: [bool; 6] = [true, true, true, true, true, true];
pub const FB4_BITS: [bool; 6] = [true, true, true, false, true, true];
pub const FB2_BITS: [bool; 6] = [false, true, false, false, true, true];
pub const DIFF_0_TO_8: [(bool, bool); 6] = [
    (false, true),
    (false, true),
    (false, true),
    (true, false),
    (false, true),
    (false, true),
];
pub const DIFF_8_TO_D: [(bool, bool); 6] = [
    (true, false),
    (false, true),
    (true, false),
    (false, false),
    (false, true),
    (false, true),
];
pub const ALPHA: [u32; 8] = [0xff, 0xc0, 0x04, 0x04, 0x04, 0x04, 0x20, 0x00];
pub const BLEND: [u32; 14] = [
    0x1, 0x302, 0x302, 0x302, 0x306, 0x306, 0x0, 0x303, 0x303, 0x1, 0x0, 0x300, 0x2601, 0x800,
];
pub const CLASS_STATE: [u32; 12] = [0x9, 0x9, 0xd, 0xd, 0x8, 0xd, 0x9, 0x9, 0xd, 0xd, 0x8, 0xd];
pub const CLASS_FMT: [u32; 6] = [0x2, 0x2, 0x2, 0x2, 0x2, 0x2];
