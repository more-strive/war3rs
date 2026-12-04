//! 覆盖字节源（E-0298 事实⑥⑦：wpm 装载位映射+读方折叠）。

use super::*;

// ── 覆盖字节源（E-0298 事实⑥⑦：wpm 装载位映射+读方折叠） ──

/// wpm 装载体（war3map.wpm→路径网格；E-0298 事实⑥）。
pub const FN_WPM_LOADER: u32 = 0x6f02_f680;
/// 覆盖字节读方（gate 位选平面+OR 折叠；E-0298 事实⑦）。
pub const FN_COVERAGE_READER: u32 = 0x6f72_6960;
/// 覆盖字节写方（首个 gate 命中平面整字节替换；E-0298 事实⑦）。
pub const FN_COVERAGE_WRITER: u32 = 0x6f73_7a70;

/// wpm 字节位 → 路径网格 dword（byte3 平面）旗标 |= 表
/// （FUN_6f02f680 逐子格位映射直译；bit7∨(bit1∧bit6) 复合支=追加）。
pub fn wpm_byte_pathing_flags(byte: u8) -> u32 {
    let mut d = 0u32;
    if byte & 0x02 != 0 {
        d |= 0x1300_0000;
    }
    if byte & 0x04 != 0 {
        d |= 0x0500_0000;
    }
    if byte & 0x08 != 0 {
        d |= 0x0900_0000;
    }
    if byte & 0x20 != 0 {
        d |= 0x2000_0000;
    }
    if byte & 0x40 != 0 {
        d |= 0x4100_0000;
    }
    if byte & 0x80 != 0 || byte & 0x42 == 0x42 {
        d |= 0x8100_0000;
    }
    d
}

/// 装载态路径网格（4B/子格 dword；E-0298 事实⑥——FUN_6f02f680 装载
/// 形：逐子格 `dword |= wpm_byte_pathing_flags(byte)`，余平面零）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathingDwordGrid {
    pub width: u32,
    pub height: u32,
    /// 逐子格 dword（行主序；plane3=装载旗标，plane0..2=运行期戳记域）。
    pub cells: Vec<u32>,
}

impl PathingDwordGrid {
    /// wpm 网格 → 路径网格（装载位映射直译）。
    pub fn from_wpm(grid: &crate::mapload::WpmGrid) -> Self {
        Self {
            width: grid.width,
            height: grid.height,
            cells: grid
                .cells
                .iter()
                .map(|&b| wpm_byte_pathing_flags(b))
                .collect(),
        }
    }
}

/// 覆盖字节抽取（FUN_6f726960 折叠语义直译，E-0298 事实⑦）：
/// gate 位选参与平面（描述符 gate {1,2,4,8}=plane 0..3）；各选中平面
/// 字节 `(dword&mask)>>shift`；**任一选中平面 bit0x40→平面 0 剔除**
/// （两段式：特标跨全选中平面收集后折叠——plane0 先读后剔）；
/// 选中平面字节 OR 折叠单字节。
pub fn fold_coverage_byte(dword: u32, gate: u32) -> u8 {
    const SHIFTS: [u32; 4] = [0, 8, 16, 24];
    let mut bytes = [0u8; 4];
    let mut special = false;
    for (i, &g) in [1u32, 2, 4, 8].iter().enumerate() {
        if g & gate == 0 {
            continue;
        }
        let b = ((dword >> SHIFTS[i]) & 0xff) as u8;
        bytes[i] = b;
        if b & 0x40 != 0 {
            special = true;
        }
    }
    let plane0 = if special { 0 } else { bytes[0] };
    plane0 | bytes[1] | bytes[2] | bytes[3]
}

/// wpm → 既有桶分组装配字节输入（装载态消费端单一源）。
///
/// `gate`=读方平面选择（桶选择器 gate 实参=E-0298 未决②——**调用方
/// 显式供给**；装载态 plane0..2=0，gate 全平面 {0xf} 与 plane3-only
/// {0x8} 同值）。`alternate`/`dirty_version`=桶判别支显式供给。
pub fn overlay_coverage_from_wpm(
    grid: &crate::mapload::WpmGrid,
    gate: u32,
    alternate: bool,
    dirty_version: bool,
) -> OverlayCoverage {
    let pathing = PathingDwordGrid::from_wpm(grid);
    OverlayCoverage {
        bytes: pathing
            .cells
            .iter()
            .map(|&d| fold_coverage_byte(d, gate))
            .collect(),
        alternate,
        dirty_version,
    }
}
