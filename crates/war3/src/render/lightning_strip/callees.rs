//! 闪电条带·条带体 callee 谱（18 unique；`e0313n` §2.3 勘正谱；
//! 2026-12-11 自 `lightning_strip.rs` 外移）。

use super::anchors::{FN_BASE_A_WRAPPER, FN_BASE_B_WRAPPER, FN_SQRT_IAT_THUNK, FN_THIRD_IDENTITY};
// ── callee 谱（18 unique；`e0313n` §2.3＝对 e0313m §2.7 15 unique 勘正+3 的复核谱） ──

/// 一跳分类（沿用摘要词汇：`xform`＝0x6f0e 矩阵/状态带、`drawband`＝0x6f1a 绘制带、
/// thunk＝IAT 转发；业务命名沿留不越证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StripCalleeKind {
    /// 矩阵/状态带（`one_hop`＝一跳续入状态核；空表＝callees=0）。
    Xform { one_hop: &'static [u32] },
    /// 0x6f1a 绘制带 SSE 顶点数学叶体（callees=0；体未 dump＝缺席面）。
    DrawBandLeaf,
    /// IAT thunk（条带体唯一导入触点＝sqrt）。
    SqrtImportThunk,
}

/// 条带体 callee（按首次出现去重序＝18 unique）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StripBodyCallee {
    /// callee 入口。
    pub va: u32,
    /// 体界右开端（`[va, body_end)`；thunk 无体界记 0）。
    pub body_end: u32,
    /// 体字节数。
    pub size: u16,
    /// 一跳分类。
    pub kind: StripCalleeKind,
}

pub const STRIP_BODY_CALLEES: [StripBodyCallee; 18] = [
    StripBodyCallee {
        va: 0x6f0e_3ad0,
        body_end: 0x6f0e_3add,
        size: 13,
        kind: StripCalleeKind::Xform {
            one_hop: &[0x6f0e_73c0],
        },
    },
    StripBodyCallee {
        va: 0x6f0e_3a00,
        body_end: 0x6f0e_3a0d,
        size: 13,
        kind: StripCalleeKind::Xform {
            one_hop: &[0x6f0e_7340],
        },
    },
    StripBodyCallee {
        va: 0x6f0e_39f0,
        body_end: 0x6f0e_39fe,
        size: 14,
        kind: StripCalleeKind::Xform {
            one_hop: &[0x6f0e_7260],
        },
    },
    StripBodyCallee {
        va: FN_BASE_B_WRAPPER,
        body_end: 0x6f0e_39ed,
        size: 13,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: FN_BASE_A_WRAPPER,
        body_end: 0x6f0e_397d,
        size: 13,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f1a_a530,
        body_end: 0x6f1a_a5ce,
        size: 158,
        kind: StripCalleeKind::DrawBandLeaf,
    },
    StripBodyCallee {
        va: FN_SQRT_IAT_THUNK,
        body_end: 0,
        size: 6,
        kind: StripCalleeKind::SqrtImportThunk,
    },
    StripBodyCallee {
        va: 0x6f1a_b2d0,
        body_end: 0x6f1a_b366,
        size: 150,
        kind: StripCalleeKind::DrawBandLeaf,
    },
    StripBodyCallee {
        va: FN_THIRD_IDENTITY,
        body_end: 0x6f0e_3962,
        size: 18,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_36d0,
        body_end: 0x6f0e_36db,
        size: 11,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_3710,
        body_end: 0x6f0e_372b,
        size: 27,
        kind: StripCalleeKind::Xform {
            one_hop: &[0x6f0e_6530],
        },
    },
    StripBodyCallee {
        va: 0x6f0e_34b0,
        body_end: 0x6f0e_34e1,
        size: 49,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_38d0,
        body_end: 0x6f0e_38dd,
        size: 13,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_38e0,
        body_end: 0x6f0e_38ed,
        size: 13,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_35b0,
        body_end: 0x6f0e_363a,
        size: 138,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_3520,
        body_end: 0x6f0e_3539,
        size: 25,
        kind: StripCalleeKind::Xform {
            one_hop: &[0x6f0e_3540, 0x6f0e_3550, 0x6f0e_3640],
        },
    },
    StripBodyCallee {
        va: 0x6f0e_3670,
        body_end: 0x6f0e_3681,
        size: 17,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_36c0,
        body_end: 0x6f0e_36cb,
        size: 11,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
];
