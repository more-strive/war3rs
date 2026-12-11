//! 闪电条带·六槽惰性恒等填充门序（E13e §A／EV2 §1.2–§1.6 机械转录；
//! 2026-12-11 自 `lightning_strip.rs` 外移）。

// ── 六槽惰性恒等填充门序（E13e §A；EV2 §1.2/§1.4/§1.5/§1.6 机械转录） ──

/// 门旗 .text imm32 值站恰 7（`e0313m` §2.6 站表；全在条带体内＝条带体独占门）。
/// EV2 §1.4 分类勘正：**读站恰 1**＝0x6f87aa49（[`GATE_READ_STATION`]）＋回写站 6
/// （a3 形 `mov [gate],eax`；e0313m「七读站」读法勘正）。
pub const GATE_VALUE_STATIONS: [u32; 7] = [
    0x6f87_aa4a,
    0x6f87_aa64,
    0x6f87_aa9a,
    0x6f87_aad0,
    0x6f87_ab06,
    0x6f87_ab3c,
    0x6f87_ab72,
];

/// 六门填充块静态结构（EV2 §1.5：test al,N; jne→跳过＝位 1 已填；位 0→movups×3
/// 填 48B＋or 置位回写＝「填一次永跳」；全段 18 movups／6 or／零 and 清位站）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateFillBlock {
    /// 槽序（bit0..bit5 ↔ 槽 0..5）。
    pub slot: usize,
    /// 门旗位（1/2/4/8/0x10/0x20）。
    pub bit: u32,
    /// 槽首行写址（48B＝3×movups 16B）。
    pub slot_addr: u32,
    /// `test al,N; jne` 站。
    pub test_station: u32,
    /// `or eax,N` 站。
    pub or_station: u32,
    /// `mov [gate],eax` 回写站。
    pub writeback_station: u32,
    /// movups×3 行写站（row0/row1/row2＝槽首行/+0x10/+0x20）。
    pub movups_stations: [u32; 3],
}

/// 六门填充块（按门序 bit0→bit5；jne 目标＝下一 test 站＝跳过填充块，
/// 末块 jne 目标 `0x6f87ab92`＝迷宫尾 [`ST_MAZE_TAIL_BASE_A_LOAD`]）。
pub const GATE_FILL_BLOCKS: [GateFillBlock; 6] = [
    GateFillBlock {
        slot: 0,
        bit: 1,
        slot_addr: 0x6fbf_16b8,
        test_station: 0x6f87_aa4e,
        or_station: 0x6f87_aa59,
        writeback_station: 0x6f87_aa63,
        movups_stations: [0x6f87_aa5c, 0x6f87_aa6f, 0x6f87_aa7d],
    },
    GateFillBlock {
        slot: 1,
        bit: 2,
        slot_addr: 0x6fbf_16ec,
        test_station: 0x6f87_aa84,
        or_station: 0x6f87_aa8f,
        writeback_station: 0x6f87_aa99,
        movups_stations: [0x6f87_aa92, 0x6f87_aaa5, 0x6f87_aab3],
    },
    GateFillBlock {
        slot: 2,
        bit: 4,
        slot_addr: 0x6fbf_171c,
        test_station: 0x6f87_aaba,
        or_station: 0x6f87_aac5,
        writeback_station: 0x6f87_aacf,
        movups_stations: [0x6f87_aac8, 0x6f87_aadb, 0x6f87_aae9],
    },
    GateFillBlock {
        slot: 3,
        bit: 8,
        slot_addr: 0x6fbf_174c,
        test_station: 0x6f87_aaf0,
        or_station: 0x6f87_aafb,
        writeback_station: 0x6f87_ab05,
        movups_stations: [0x6f87_aafe, 0x6f87_ab11, 0x6f87_ab1f],
    },
    GateFillBlock {
        slot: 4,
        bit: 0x10,
        slot_addr: 0x6fbf_177c,
        test_station: 0x6f87_ab26,
        or_station: 0x6f87_ab31,
        writeback_station: 0x6f87_ab3b,
        movups_stations: [0x6f87_ab34, 0x6f87_ab47, 0x6f87_ab55],
    },
    GateFillBlock {
        slot: 5,
        bit: 0x20,
        slot_addr: 0x6fbf_17ac,
        test_station: 0x6f87_ab5c,
        or_station: 0x6f87_ab67,
        writeback_station: 0x6f87_ab71,
        movups_stations: [0x6f87_ab6a, 0x6f87_ab7d, 0x6f87_ab8b],
    },
];

/// 迷宫尾站 `mov ecx,0x6fbf16ec`（`0x6f87ab92`；＝第一直呼站 `0x6f0e3ad0` 的恒等源
/// 装填；门全置时末块 jne 直达此站）。imm32 站分类：恒等装卸/槽指针装填站（§G2
/// 地址归类在档、op 逐站命名沿留）。
pub const ST_MAZE_TAIL_BASE_A_LOAD: u32 = 0x6f87_ab92;
