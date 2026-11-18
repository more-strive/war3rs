//! PTYP=2 顶点变换站（E-0268 面① 消费；纯消费零新取证，2026-11-18）。
//!
//! 可执行转录（e0268.md 面①/摘要）：FUN_6f0eddc0（0x6f0eddc0..0x6f0ee1f0
//! 双段；零桥 `cmp [reg+0x228],2` 全 .text 唯一站 0x6f0eddd8 自证）——
//! **快速支门**=`(ctx+0x90&6) ∧ ctx+0x228==2 ∧ (DAT_6fbc5ea8,0eb0,
//! 0ecc)==(0xc,0xc,8) ∧ 16B 对齐` →ctx+0x224==0：FUN_6f0ee310/ee210；
//! ctx+0x224==1：FUN_6f0ee430(param, **ctx+0x19c**)。**通用支**
//! `switch(ctx+0x228)` case1..5=顶点流布局表（case2=输出 +24B 第二流
//! 两浮点=PTYP2 地形形；case3=+0x24 交织=E-0252 在库支；case4/5=双 UV
//! 形）。**ctx+0x224==1 支=矩阵调色板软变换**（E-0265 调色带消费侧
//! 闭合）：M=`*(DAT_6fbc5ebc)×0x30+ctx+0x19c`（0x30B=3×4 矩阵条目）；
//! pos′=M·p、normal′=M₃·n。
//!
//! 未闭边界：快速支两内层体（FUN_6f0ee310/ee210/ee430 内部=SIMD 域
//! 未逐）；源流五指针/步长域（DAT_6fbc5ea4 族）=调用方供给。

use crate::world_runtime::softfloat::{soft_add, soft_mul};

/// PTYP=2 顶点变换站（FUN_6f0eddc0）。
pub const FN_VSTREAM_PTY2: u32 = 0x6f0e_ddc0;
/// 调用方（FUN_6f0eea50）。
pub const FN_VSTREAM_CALLER: u32 = 0x6f0e_ea50;
/// 自证锚（`cmp [reg+0x228],2` 全 .text 唯一站）。
pub const SELF_EVIDENCE_SITE: u32 = 0x6f0e_ddd8;
/// 调色板矩阵条目大小（0x30B=3×4）。
pub const PALETTE_ENTRY_SIZE: u32 = 0x30;
/// 快速支步长三元组（(pos,normal,uv2) stride=(0xc,0xc,8)）。
pub const FAST_STRIDES: [u32; 3] = [0xc, 0xc, 8];

/// 顶点流布局（通用支 switch(ctx+0x228) case1..5）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VertexStreamKind {
    /// case1。
    Case1,
    /// case2=PTYP2 地形形（输出 +24B 第二流两浮点）。
    Ptyp2Terrain,
    /// case3=+0x24 交织（E-0252 在库支）。
    Interleaved24,
    /// case4=双 UV 形。
    DualUv4,
    /// case5=双 UV 形。
    DualUv5,
}

impl VertexStreamKind {
    /// switch 映射。
    pub fn from_ptyp(ptyp: u32) -> Option<Self> {
        match ptyp {
            1 => Some(Self::Case1),
            2 => Some(Self::Ptyp2Terrain),
            3 => Some(Self::Interleaved24),
            4 => Some(Self::DualUv4),
            5 => Some(Self::DualUv5),
            _ => None,
        }
    }
}

/// 快速支门读数（全部=调用方供给的运行期域）。
#[derive(Debug, Clone, Copy)]
pub struct FastPathGates {
    /// ctx+0x90&6 非零。
    pub ctx90_band6: bool,
    /// ctx+0x228==2。
    pub ptyp2: bool,
    /// 步长三元组==(0xc,0xc,8)。
    pub strides_match: bool,
    /// 16B 对齐。
    pub aligned16: bool,
    /// ctx+0x224（0=静态顶点/1=调色板蒙皮）。
    pub skin_mode_224: u32,
}

/// 快速支判定（门全开才走快速体；否则通用支）。
pub fn fast_path_open(g: &FastPathGates) -> bool {
    g.ctx90_band6 && g.ptyp2 && g.strides_match && g.aligned16
}

/// 调色板软变换一条（ctx+0x224==1 支：M=*(DAT_6fbc5ebc)×0x30+
/// ctx+0x19c——0x30B=3×4 矩阵条目；pos′=M·p〔3×4 积〕、normal′=M₃·n
/// ——法线取 3×3 旋转部，软浮点乘加）。
pub fn palette_soft_transform(
    matrix: &[[f32; 4]; 3],
    pos: [f32; 3],
    normal: [f32; 3],
) -> ([f32; 3], [f32; 3]) {
    let p = [
        soft_add(
            soft_add(
                soft_mul(matrix[0][0], pos[0]),
                soft_mul(matrix[0][1], pos[1]),
            ),
            soft_mul(matrix[0][2], pos[2]),
        ),
        soft_add(
            soft_add(
                soft_mul(matrix[1][0], pos[0]),
                soft_mul(matrix[1][1], pos[1]),
            ),
            soft_mul(matrix[1][2], pos[2]),
        ),
        soft_add(
            soft_add(
                soft_mul(matrix[2][0], pos[0]),
                soft_mul(matrix[2][1], pos[1]),
            ),
            soft_mul(matrix[2][2], pos[2]),
        ),
    ];
    let n = [
        soft_add(
            soft_add(
                soft_mul(matrix[0][0], normal[0]),
                soft_mul(matrix[0][1], normal[1]),
            ),
            soft_mul(matrix[0][2], normal[2]),
        ),
        soft_add(
            soft_add(
                soft_mul(matrix[1][0], normal[0]),
                soft_mul(matrix[1][1], normal[1]),
            ),
            soft_mul(matrix[1][2], normal[2]),
        ),
        soft_add(
            soft_add(
                soft_mul(matrix[2][0], normal[0]),
                soft_mul(matrix[2][1], normal[1]),
            ),
            soft_mul(matrix[2][2], normal[2]),
        ),
    ];
    (p, n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_path_gate_matrix() {
        let g = FastPathGates {
            ctx90_band6: true,
            ptyp2: true,
            strides_match: true,
            aligned16: true,
            skin_mode_224: 0,
        };
        assert!(fast_path_open(&g));
        let g2 = FastPathGates { ptyp2: false, ..g };
        assert!(!fast_path_open(&g2));
        let g3 = FastPathGates {
            strides_match: false,
            ..g
        };
        assert!(!fast_path_open(&g3));
        let g4 = FastPathGates {
            aligned16: false,
            ..g
        };
        assert!(!fast_path_open(&g4));
    }

    #[test]
    fn stream_kind_switch() {
        assert_eq!(
            VertexStreamKind::from_ptyp(2),
            Some(VertexStreamKind::Ptyp2Terrain)
        );
        assert_eq!(
            VertexStreamKind::from_ptyp(3),
            Some(VertexStreamKind::Interleaved24)
        );
        assert_eq!(
            VertexStreamKind::from_ptyp(4),
            Some(VertexStreamKind::DualUv4)
        );
        assert_eq!(
            VertexStreamKind::from_ptyp(5),
            Some(VertexStreamKind::DualUv5)
        );
        assert_eq!(VertexStreamKind::from_ptyp(0), None);
        assert_eq!(VertexStreamKind::from_ptyp(6), None);
    }

    #[test]
    fn palette_transform_identity_and_scale() {
        // 恒等阵：pos/normal 原样（软浮点恒等）。
        let id = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ];
        let (p, n) = palette_soft_transform(&id, [1.0, 2.0, 3.0], [0.0, 0.0, 1.0]);
        assert_eq!(p, [1.0, 2.0, 3.0]);
        assert_eq!(n, [0.0, 0.0, 1.0]);
        // 缩放阵：pos ×2；normal 同乘（3×3 部无归一化——引擎形=直积）。
        let s = [
            [2.0, 0.0, 0.0, 5.0],
            [0.0, 2.0, 0.0, 6.0],
            [0.0, 0.0, 2.0, 7.0],
        ];
        let (p, n) = palette_soft_transform(&s, [1.0, 1.0, 1.0], [1.0, 0.0, 0.0]);
        assert_eq!(p, [2.0, 2.0, 2.0], "平移列不入 pos′（3×4 积=3×3 部）");
        assert_eq!(n, [2.0, 0.0, 0.0]);
    }

    #[test]
    fn anchors_pinned() {
        assert_eq!(FN_VSTREAM_PTY2, 0x6f0e_ddc0);
        assert_eq!(FN_VSTREAM_CALLER, 0x6f0e_ea50);
        assert_eq!(SELF_EVIDENCE_SITE, 0x6f0e_ddd8);
        assert_eq!(PALETTE_ENTRY_SIZE, 0x30);
        assert_eq!(FAST_STRIDES, [0xc, 0xc, 8]);
    }
}
