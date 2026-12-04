// ── 条目 ──

use super::*;

/// 条目种类（条目 +0x10 字节；`FUN_6f73f750` 以其 bit0 选放置体）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    /// 字母码路（+0x10=0）：`FUN_6f712360→FUN_6f712950`，放置体 `FUN_6f73f610`。
    Letter,
    /// H/L 码路（+0x10=1）：`FUN_6f713700`，放置体 `FUN_6f742080`。
    Hl,
}

impl EntryKind {
    /// 条目 +0x10 字节值。
    pub const fn byte(self) -> u8 {
        match self {
            Self::Letter => 0,
            Self::Hl => 1,
        }
    }

    /// 规范串记号。
    pub const fn token(self) -> &'static str {
        match self {
            Self::Letter => "letter",
            Self::Hl => "hl",
        }
    }

    /// 是否 bit0 置位（`FUN_6f73f750` 的分派键）。
    pub const fn bit0(self) -> bool {
        matches!(self, Self::Hl)
    }
}

/// 单顶点吸附标记。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapFlags(u8);

impl SnapFlags {
    /// 无标记。
    pub const NONE: Self = Self(0);
    /// 本次吸附回写了 z。
    pub const WRITTEN: Self = Self(1);
    /// 当前法线取到边界角占位载荷（继承未决；旗=0 重放置不清）。
    pub const PENDING_NORMAL: Self = Self(2);

    /// 是否回写 z。
    pub const fn written(self) -> bool {
        self.0 & 1 != 0
    }

    /// 法线是否为继承未决。
    pub const fn pending_normal(self) -> bool {
        self.0 & 2 != 0
    }
}

impl std::ops::BitOr for SnapFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// 放置结果（`FUN_6f742080`／`FUN_6f73f610` 的放置段）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    /// 放置原点 `pos{x,y,z}`。
    pub pos: Vec3,
    /// 角（两路恒 `(π/180)×(−90.0)`）。
    pub angle: f32,
    /// 方位表下标（H/L 码路有；字母码路无）。
    pub orient: Option<usize>,
    /// 最小层（z 基＝`f32(最小层)×128.0−256.0`）。
    pub min_layer: u32,
}

/// 矩形层号扫描越界（`FUN_6f726380` 无钳位——引擎越界读；本层结构化拒）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RectOutOfRange {
    /// 出界格列。
    pub col: i32,
    /// 出界格行。
    pub row: i32,
}

impl fmt::Display for RectOutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "矩形层号扫描格 ({},{}) 越界（FUN_6f726380 无钳位＝引擎越界读）",
            self.col, self.row
        )
    }
}

impl std::error::Error for RectOutOfRange {}

/// 吸附顶点世界→格越界（`FUN_6f714650` 对 `FUN_6f722900` 返 −1 无防护——引擎越界读）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnapOutOfRange {
    /// 节点下标。
    pub node: usize,
    /// 顶点下标。
    pub vertex: usize,
    /// 顶点世界 x／y。
    pub xy: (f32, f32),
}

/// CliffModel 条目（0x24 字节；块内数组 `块+0x5c` 的元素）。
#[derive(Debug, Clone, PartialEq)]
pub struct CliffEntry {
    /// 生成格 (x=列, y=行)。
    pub cell: (u32, u32),
    /// `+0/+4/+8/+0xc`＝`{r0,c0,r1,c1}`（字母码路＝单格；H/L 码路带条目范围偏移 F10／F14）。
    pub rect: [i32; 4],
    /// `+0x10` 种类字节。
    pub kind: EntryKind,
    /// 类型号（`FUN_6f725bc0` 实参）：H/L 码路＝变体（ref 下标），字母码路＝tile（ref 下标）。
    pub type_no: u32,
    /// 请求名（`.mdl`）。
    pub name: String,
    /// 节点链（`+0x1c`；每请求自池模型深拷贝的新链）。
    pub nodes: Vec<CliffGeoset>,
    /// 放置结果（未放置=None）。
    pub placement: Option<Placement>,
    /// 逐节点逐顶点吸附标记（与 `nodes` 对齐）。
    pub snap_flags: Vec<Vec<SnapFlags>>,
}

impl CliffEntry {
    fn blank_flags(nodes: &[CliffGeoset]) -> Vec<Vec<SnapFlags>> {
        nodes
            .iter()
            .map(|n| vec![SnapFlags::NONE; n.working.len()])
            .collect()
    }

    /// H/L 码路条目（`FUN_6f713700` 字段段）：`{+0=y,+4=x,+8=y+F14,+0xc=x+F10,+0x10=1}`。
    pub fn new_hl(
        x: u32,
        y: u32,
        orient: usize,
        variant: u32,
        name: &str,
        nodes: Vec<CliffGeoset>,
    ) -> Self {
        let o = &ORIENTATION_TABLE[orient];
        Self {
            cell: (x, y),
            rect: [
                y as i32,
                x as i32,
                y as i32 + o.range_dy,
                x as i32 + o.range_dx,
            ],
            kind: EntryKind::Hl,
            type_no: variant,
            name: name.to_string(),
            snap_flags: Self::blank_flags(&nodes),
            nodes,
            placement: None,
        }
    }

    /// 字母码路条目（`FUN_6f712950` 字段段）：`{+0=+8=y,+4=+0xc=x,+0x10=0}`。
    pub fn new_letter(x: u32, y: u32, tile: u32, name: &str, nodes: Vec<CliffGeoset>) -> Self {
        Self {
            cell: (x, y),
            rect: [y as i32, x as i32, y as i32, x as i32],
            kind: EntryKind::Letter,
            type_no: tile,
            name: name.to_string(),
            snap_flags: Self::blank_flags(&nodes),
            nodes,
            placement: None,
        }
    }
}
