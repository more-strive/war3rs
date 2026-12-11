//! 闪电条带·条带体恒等基区模型＋恒等基装卸五站带钉实参（E13g §D＋E-0295 事实㉑；
//! 2026-12-11 自 `lightning_strip.rs` 外移）。

use super::anchors::{FN_BASE_A_WRAPPER, FN_BASE_B_WRAPPER, FN_THIRD_IDENTITY, IDENT_ROW_CONST};
/// 条带体恒等基区（引擎管理器 BSS 区 `[0x6fbf16b8..0x6fbf17dc)`＋门旗
/// `[0x6fbf16e8]`；E13g §D：.data 未初始化尾＝BSS 零页〔文件映射尾 `0x6fbb8000`〕，
/// PE 文件零初始字节 ⇒ 产品缺省全零态＝字节级同形）。
///
/// 门旗＝六槽已填位图（bit0..bit5↔槽 0..5）；六槽各 48B＝12 f32，惰性恒等填充后
/// 平铺序列＝[1,0,0,0]×3 ＝ **3×4 列主序恒等**（[`matrix_point_xform`] 的 m[j·3+i]
/// 布局下 col0=(1,0,0)/col1=(0,1,0)/col2=(0,0,1)/平移列=(0,0,0)；摘要「恒等 3×4」
/// 语义值定谳，物理序列以 movups×3 同常量三写为准）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StripIdentityBasis {
    /// 门旗 `[0x6fbf16e8]`（已填位图；BSS 初值 0）。
    pub gate: u32,
    /// 六槽各 12 f32（BSS 零页形态：未填充＝零）。
    pub slots: [[f32; 12]; 6],
}

impl Default for StripIdentityBasis {
    fn default() -> Self {
        Self {
            gate: 0,
            slots: [[0.0f32; 12]; 6],
        }
    }
}

/// movups×3 恒等填充（EV2 §1.2/§1.5：同一 16B 常量 [`IDENT_ROW_CONST`] 三写
/// row0/row1/row2＝48B）。
pub(super) fn fill_slot_identity(slot: &mut [f32; 12]) {
    slot[0..4].copy_from_slice(&IDENT_ROW_CONST);
    slot[4..8].copy_from_slice(&IDENT_ROW_CONST);
    slot[8..12].copy_from_slice(&IDENT_ROW_CONST);
}

// ── 恒等基装卸五站带钉实参（E-0295 事实㉑＋`e0313n` §2.2＋`e0313m` §2.3/§2.6） ──

/// 恒等源地址（E-0295 事实㉑「四站实参全＝静态恒等常量」；48B 矩阵值未字节 dump）。
pub const ADDR_IDENT_SRC_START: u32 = 0x6fbf_16b8;
/// 收尾基 B wrapper（`FUN_6f0e39e0`）恒等源（imm32 站 `0x6f87b0d5`）。
pub const ADDR_IDENT_SRC_END_BASE_B: u32 = 0x6fbf_16ec;
/// 收尾基 A wrapper（`FUN_6f0e3970`）恒等源（imm32 站 `0x6f87b0df`）。
pub const ADDR_IDENT_SRC_END_BASE_A: u32 = 0x6fbf_171c;
/// 第三恒等站源（`0x6f87b0e8 mov edx,0x6fbf177c`＋`0x6f87b0ed xor ecx,ecx`）。
pub const ADDR_IDENT_SRC_THIRD: u32 = 0x6fbf_177c;

/// 恒等站实参形态（寄存器指派只钉两站；未转录者不猜）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentityArgForm {
    /// 实参源地址在档；寄存器指派未转录（起始基 B 站 abb7／收尾两站 b0d9/b0e3）。
    SrcAddressPinned,
    /// `mov ecx,<src>`（`0x6f87abbd` 钉，FHRES-EV §B「基 A 写 thunk」）。
    MovEcxSrc,
    /// `mov edx,<src>; xor ecx,ecx`（`0x6f87b0e8`/`0x6f87b0ed` 钉，e0313m §2.3）。
    MovEdxXorEcx,
}

/// 恒等基装卸站（25 站序内 seq 定位；journal 中以
/// [`LightningStripEvent::IdentityBasis`] 取代该 seq 的普通站事件）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdentityBasisOp {
    /// 25 站序内序号（0 起）。
    pub seq: u8,
    /// 站址。
    pub station: u32,
    /// wrapper callee。
    pub callee: u32,
    /// 恒等源地址。
    pub src: u32,
    /// 实参形态。
    pub arg_form: IdentityArgForm,
}

pub const IDENTITY_BASIS_OPS: [IdentityBasisOp; 5] = [
    IdentityBasisOp {
        seq: 3,
        station: 0x6f87_abb7,
        callee: FN_BASE_B_WRAPPER,
        src: ADDR_IDENT_SRC_START,
        arg_form: IdentityArgForm::SrcAddressPinned,
    },
    IdentityBasisOp {
        seq: 4,
        station: 0x6f87_abc1,
        callee: FN_BASE_A_WRAPPER,
        src: ADDR_IDENT_SRC_START,
        arg_form: IdentityArgForm::MovEcxSrc,
    },
    IdentityBasisOp {
        seq: 22,
        station: 0x6f87_b0d9,
        callee: FN_BASE_B_WRAPPER,
        src: ADDR_IDENT_SRC_END_BASE_B,
        arg_form: IdentityArgForm::SrcAddressPinned,
    },
    IdentityBasisOp {
        seq: 23,
        station: 0x6f87_b0e3,
        callee: FN_BASE_A_WRAPPER,
        src: ADDR_IDENT_SRC_END_BASE_A,
        arg_form: IdentityArgForm::SrcAddressPinned,
    },
    IdentityBasisOp {
        seq: 24,
        station: 0x6f87_b0ef,
        callee: FN_THIRD_IDENTITY,
        src: ADDR_IDENT_SRC_THIRD,
        arg_form: IdentityArgForm::MovEdxXorEcx,
    },
];
