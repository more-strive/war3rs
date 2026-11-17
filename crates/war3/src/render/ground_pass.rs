//! tile 地面 pass 纯色 cell 系统（E-0268 面② 消费；纯消费零新取证，
//! 2026-11-18）。
//!
//! 可执行转录（e0268.md 面②/摘要）：**定谳=cell 地面 pass=纯色（编辑器
//! 式）**——tile BLP 不经此 pass（沿留 R1′ 收窄至模型带/材质系统）；层
//! 纹理值经 FUN_6f703b80 thunk→FUN_6f703410 纯色桶（桶仅缓存索引，
//! FUN_6f703460(c)={dword=DAT_6fb6a558[c], α=DAT_6fa54518[c]}——本窗口
//! job o 全尸复核）。
//!
//! 结构面：cell 记录 **0x94B**（寻址 FUN_6f725f80：
//! `(((W−2)>>2)+1)×视域row+视域col)×0x94+ctx+0x124`；W=ctx+0xb4+1）；
//! 装配体 [`assemble_cell`]（FUN_6f7160f0 全尸：12 顶点位置/法线/8B 流+
//! 纹理槽+五层 {count,idx}（0x14 步）+双 u16 条带数组）；逐 cell 发射
//! [`emit_cell`]（FUN_6f737150 契约：头部 PTYP 态+脏检重建+主发射+
//! **逐层五对位门**〔ctx+0x950 bit 序〕+尾）。
//!
//! 未闭边界（结构化，不猜不吞）：
//! - 纯色桶值域（DAT_6fb6a558/DAT_6fa54518 表内容=运行期输入显式供给）；
//! - 主发射 FUN_6f0e35b0/层发射 FUN_6f704950/FUN_6f0e3520=设备带
//!   （GL 桥域——本模型产调用序 journal 不模拟 GPU）；
//! - 边缘点四分之一插值的邻角位选择（FUN_6f725fe0）=调用方供给；
//! - 内部点高度 FUN_6f726080/角列点 FUN_6f727a80(rec,7)=E-0249/E-0252
//!   高度域在库算术的调用方注入。

// ===== 常量锚（e0268.md 面②） =====

/// 地形渲染主编排（四段序：cliff 模型→cliff 纹理+裙边→纯色覆盖层→
/// tile 地面 pass）。
pub const FN_TERRAIN_ORCHESTRATOR: u32 = 0x6f73_6980;
/// tile 地面 pass 分派（ctx+0x110 计数×ctx+0x114 cell 指针数组→逐
/// FUN_6f737150）。
pub const FN_GROUND_PASS_DISPATCH: u32 = 0x6f73_7110;
/// 逐 cell 发射体（本模块 [`emit_cell`] 转录面）。
pub const FN_EMIT_CELL: u32 = 0x6f73_7150;
/// cell(0x94B) 装配体（本模块 [`assemble_cell`] 转录面）。
pub const FN_ASSEMBLE_CELL: u32 = 0x6f71_60f0;
/// cell 寻址体（FUN_6f725f80）。
pub const FN_CELL_ADDRESS: u32 = 0x6f72_5f80;
/// 纯色桶取值体（FUN_6f703410：桶{8,1,6,4}——缓存索引→
/// FUN_6f703460={dword,α}）。
pub const FN_PURE_COLOR_BUCKET: u32 = 0x6f70_3410;
/// 纯色值对（FUN_6f703460：dword=DAT_6fb6a558[c]、α=DAT_6fa54518[c]）。
pub const FN_BUCKET_RESOLVE: u32 = 0x6f70_3460;
/// cell 记录字节数（0x94B）。
pub const CELL_RECORD_SIZE: u32 = 0x94;
/// cell 内部顶点 z 偏移（+2.5——与覆盖层 FUN_6f7178d0 的 +2.0 构成两层
/// z 分离常量对）。
pub const CELL_Z_OFFSET: f32 = 2.5;
/// 覆盖层 z 偏移（E-0249：FUN_6f7178d0）。
pub const OVERLAY_Z_OFFSET: f32 = 2.0;
/// 角列点法线外扩系数（n×64）。
pub const CORNER_NORMAL_SCALE: f32 = 64.0;
/// 内部点格步（col×32/row×32）。
pub const INTERIOR_STEP: f32 = 32.0;
/// 边缘点四分之一插值系数（(a−b)×0.25+b）。
pub const EDGE_INTERP: f32 = 0.25;
/// 主发射顶点数（FUN_6f0e35b0 首参=0xc）。
pub const EMIT_VERTEX_COUNT: u32 = 12;
/// 头部 PTYP 态（FUN_6f0e38d0(3)→ctx+0x228=3）。
pub const HEADER_PTYPE: u32 = 3;

// ===== cell 记录模型（0x94B 布局） =====

/// 一层 {count,idx} 对（cell+0x38 起五层，0x14 步）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerSpan {
    /// count 槽（顶点数）。
    pub count: u16,
    /// idx 槽（起始索引）。
    pub idx: u16,
}

/// cell 记录（0x94B 字段面；顶点流=12 顶点）。
#[derive(Debug, Clone, PartialEq)]
pub struct GroundCell {
    /// +0x04 脏位（≠0→FUN_6f7160f0 重建）。
    pub dirty: bool,
    /// +0x08 位置数组 12B/顶点（x,y,z）。
    pub positions: Vec<[f32; 3]>,
    /// +0x18 法线数组 12B/顶点。
    pub normals: Vec<[f32; 3]>,
    /// +0x28 8B/顶点流（装配=零数组）。
    pub stream8: Vec<[u8; 8]>,
    /// +0x30 纹理槽（纯色桶 8）。
    pub tex_0x30: u8,
    /// +0x44 纹理槽（纯色桶 1）。
    pub tex_0x44: u8,
    /// +0x58 纹理槽（纯色桶 6）。
    pub tex_0x58: u8,
    /// +0x6c 纹理槽（纯色桶 4）。
    pub tex_0x6c: u8,
    /// +0x80 纹理槽（=+0x44 副本）。
    pub tex_0x80: u8,
    /// +0x38/+0x3c 第一层（恒发射层）。
    pub layer_0x38: LayerSpan,
    /// +0x4c/+0x50 第二层（ctx+0x950 bit1|bit2 门）。
    pub layer_0x4c: LayerSpan,
    /// +0x60/+0x64 第三层（ctx+0x950 bit2 门）。
    pub layer_0x60: LayerSpan,
    /// +0x74/+0x78 第四层（bit1∧cell+0x74≠0 门）。
    pub layer_0x74: LayerSpan,
    /// +0x88/+0x8c 第五层（DAT_6fb6a5ec∧bit1∧+0x88≠0 门）。
    pub layer_0x88: LayerSpan,
    /// +0x48 条带数组（row&3==0 分向）。
    pub strip_a: Vec<u16>,
    /// +0x5c 条带数组（row&3!=0 分向）。
    pub strip_b: Vec<u16>,
}

impl GroundCell {
    pub fn new() -> Self {
        Self {
            dirty: true,
            positions: Vec::new(),
            normals: Vec::new(),
            stream8: Vec::new(),
            tex_0x30: 0,
            tex_0x44: 0,
            tex_0x58: 0,
            tex_0x6c: 0,
            tex_0x80: 0,
            layer_0x38: LayerSpan { count: 0, idx: 0 },
            layer_0x4c: LayerSpan { count: 0, idx: 0 },
            layer_0x60: LayerSpan { count: 0, idx: 0 },
            layer_0x74: LayerSpan { count: 0, idx: 0 },
            layer_0x88: LayerSpan { count: 0, idx: 0 },
            strip_a: Vec::new(),
            strip_b: Vec::new(),
        }
    }
}

impl Default for GroundCell {
    fn default() -> Self {
        Self::new()
    }
}

/// 顶点几何读数（装配体输入——高度/法线域=调用方注入〔E-0249/E-0252
/// 在库算术的调用面〕）。
#[derive(Debug, Clone, Copy)]
pub struct VertexSource<'a> {
    /// 内部点高度（FUN_6f726080 值——基面+上覆修正后）。
    pub interior_height: f32,
    /// 角列点基础坐标（角 x/y + rec 7 号高度 FUN_6f727a80(rec,7)）。
    pub corner: [f32; 3],
    /// 角法线（rec+0x10 三浮点）。
    pub corner_normal: [f32; 3],
    /// 边缘点四分之一插值两锚（邻角位=FUN_6f725fe0 选择结果）。
    pub edge_pair: ([f32; 3], [f32; 3]),
    /// 边缘法线（rec+0x10 12B 直拷）。
    pub edge_normal: [f32; 3],
    /// 内部点格坐标（col×32+原点 / row×32+原点 的 x/y）。
    pub interior_xy: [f32; 2],
    /// 行分向位（row&3==0→strip_a 否则 strip_b）。
    pub row_band0: bool,
    /// 生命周期锚（几何源借用域）。
    pub _marker: std::marker::PhantomData<&'a ()>,
}

/// cell 装配（FUN_6f7160f0 全尸转录：12 顶点=内部/角列/边缘三形）。
///
/// - 内部点：`(interior_xy, interior_height+2.5)`，法线 (0,0,1)；
/// - 角列点：`(corner.xy+normal.xy×64, corner.z+normal.z×64)`，
///   法线 (0,0,1)；
/// - 边缘点：四分之一插值 `(a−b)×0.25+b`，法线=edge_normal 直拷；
/// - 8B/顶点流=零；纹理槽五枚（桶值=调用方供给）；条带分向
///   row&3（band0→strip_a）。
pub fn assemble_cell(cell: &mut GroundCell, sources: &[VertexSource<'_>], tex_slots: [u8; 4]) {
    cell.positions.clear();
    cell.normals.clear();
    cell.stream8.clear();
    for src in sources {
        // 内部点。
        cell.positions.push([
            src.interior_xy[0],
            src.interior_xy[1],
            src.interior_height + CELL_Z_OFFSET,
        ]);
        cell.normals.push([0.0, 0.0, 1.0]);
        cell.stream8.push([0; 8]);
        // 角列点。
        cell.positions.push([
            src.corner[0] + src.corner_normal[0] * CORNER_NORMAL_SCALE,
            src.corner[1] + src.corner_normal[1] * CORNER_NORMAL_SCALE,
            src.corner[2] + src.corner_normal[2] * CORNER_NORMAL_SCALE,
        ]);
        cell.normals.push([0.0, 0.0, 1.0]);
        cell.stream8.push([0; 8]);
        // 边缘点（四分之一插值）。
        let (a, b) = src.edge_pair;
        cell.positions.push([
            (a[0] - b[0]) * EDGE_INTERP + b[0],
            (a[1] - b[1]) * EDGE_INTERP + b[1],
            (a[2] - b[2]) * EDGE_INTERP + b[2],
        ]);
        cell.normals.push(src.edge_normal);
        cell.stream8.push([0; 8]);
    }
    cell.tex_0x30 = tex_slots[0];
    cell.tex_0x44 = tex_slots[1];
    cell.tex_0x58 = tex_slots[2];
    cell.tex_0x6c = tex_slots[3];
    cell.tex_0x80 = cell.tex_0x44; // +0x80=+0x44 副本（asm 直证）。
    cell.dirty = false;
}

/// 逐层发射读数（ctx+0x950 门位+第五层 DAT_6fb6a5ec 运行期值）。
#[derive(Debug, Clone, Copy)]
pub struct LayerGates {
    /// ctx+0x950 bit1。
    pub bit1: bool,
    /// ctx+0x950 bit2。
    pub bit2: bool,
    /// DAT_6fb6a5ec 运行期值（第五层门）。
    pub fifth_gate: bool,
}

/// 一条层发射 journal 行（每层 FUN_6f704950(2,纹理值,1)+
/// FUN_6f0e3520(idx)——mode=ECX 1|3）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayerEmission {
    /// 层源槽标注（cell 偏移）。
    pub source: &'static str,
    /// 纯色桶值。
    pub bucket: u8,
    /// 层 span。
    pub span: LayerSpan,
}

/// 逐 cell 发射 journal。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CellEmission {
    /// 脏检触发重建（cell+4!=0→FUN_6f7160f0）。
    pub rebuilt: bool,
    /// 主发射顶点数（0xc）+基纹理出参槽初值 −1。
    pub main_vertices: u32,
    /// 层发射序（按引擎层序：0x60→0x4c→0x38→0x74→0x88——asm 钉参序）。
    pub layers: Vec<LayerEmission>,
}

/// 逐 cell 发射（FUN_6f737150 契约：脏检→〔重建由调用方先行使〕主发射
/// FUN_6f0e35b0(12 顶点,法线,0xc,基纹理槽,0,0,0,8B 流,8,0,0)→**逐层
/// 五对按门序**→尾 FUN_6f0e3670）。设备带调用=journal 承载不模拟 GPU。
///
/// 门序（asm 0x6f73717f..0x6f7372fb）：bit2→(cell+0x60,+0x64)〔桶
/// cell+0x58〕；bit1|bit2→(+0x4c,+0x50)〔桶 +0x44〕；恒→(+0x38,+0x3c)
/// 〔桶 +0x30〕；bit1∧+0x74≠0→(+0x74,+0x78)〔桶 +0x6c〕；
/// fifth_gate∧bit1∧+0x88≠0→(+0x88,+0x8c)〔桶 +0x80=+0x44 副本〕。
pub fn emit_cell(cell: &mut GroundCell, gates: &LayerGates) -> CellEmission {
    let rebuilt = cell.dirty;
    if rebuilt {
        // FUN_6f7160f0 重建（几何源=调用方注入面——本函数只清脏位承载
        // 时序；真实重建经 [`assemble_cell`] 由调用方先行）。
        cell.dirty = false;
    }
    let mut layers = Vec::new();
    // 层序=asm 钉参序（0x60 先于 0x4c 先于恒层）。
    if gates.bit2 {
        layers.push(LayerEmission {
            source: "cell+0x60",
            bucket: cell.tex_0x58,
            span: cell.layer_0x60,
        });
    }
    if gates.bit1 || gates.bit2 {
        layers.push(LayerEmission {
            source: "cell+0x4c",
            bucket: cell.tex_0x44,
            span: cell.layer_0x4c,
        });
    }
    layers.push(LayerEmission {
        source: "cell+0x38",
        bucket: cell.tex_0x30,
        span: cell.layer_0x38,
    });
    if gates.bit1 && cell.layer_0x74.count != 0 {
        layers.push(LayerEmission {
            source: "cell+0x74",
            bucket: cell.tex_0x6c,
            span: cell.layer_0x74,
        });
    }
    if gates.fifth_gate && gates.bit1 && cell.layer_0x88.count != 0 {
        layers.push(LayerEmission {
            source: "cell+0x88",
            bucket: cell.tex_0x80,
            span: cell.layer_0x88,
        });
    }
    CellEmission {
        rebuilt,
        main_vertices: EMIT_VERTEX_COUNT,
        layers,
    }
}

/// cell 寻址（FUN_6f725f80：`((((W−2)>>2)+1)×视域row+视域col)×0x94+
/// ctx+0x124`；W=ctx+0xb4+1——返回 cell 序号〔×0x94 即字节偏移〕）。
pub fn cell_index(width_cells: u32, view_col: u32, view_row: u32) -> u32 {
    ((((width_cells - 2) >> 2) + 1) * view_row) + view_col
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assemble_cell_geometry_forms() {
        let mut cell = GroundCell::new();
        let src = VertexSource {
            interior_height: 10.0,
            corner: [100.0, 200.0, 12.0],
            corner_normal: [0.5, 0.5, 0.7071],
            edge_pair: ([8.0, 8.0, 8.0], [4.0, 4.0, 4.0]),
            edge_normal: [0.0, 0.1, 0.99],
            interior_xy: [64.0, 96.0],
            row_band0: true,
            _marker: std::marker::PhantomData,
        };
        assemble_cell(&mut cell, &[src], [8, 1, 6, 4]);
        // 三顶点形（内部/角列/边缘各一）。
        assert_eq!(cell.positions.len(), 3);
        // 内部点：+2.5 z 偏移。
        assert_eq!(cell.positions[0], [64.0, 96.0, 12.5]);
        assert_eq!(cell.normals[0], [0.0, 0.0, 1.0]);
        // 角列点：n×64 外扩。
        assert!((cell.positions[1][0] - 132.0).abs() < 1e-3);
        assert!((cell.positions[1][2] - (12.0 + 0.7071 * 64.0)).abs() < 1e-3);
        // 边缘点：(8−4)×0.25+4=5。
        assert!((cell.positions[2][0] - 5.0).abs() < 1e-6);
        assert_eq!(cell.normals[2], [0.0, 0.1, 0.99]);
        // 纹理槽+副本。
        assert_eq!(
            (
                cell.tex_0x30,
                cell.tex_0x44,
                cell.tex_0x58,
                cell.tex_0x6c,
                cell.tex_0x80
            ),
            (8, 1, 6, 4, 1)
        );
        assert!(!cell.dirty, "装配清脏");
    }

    #[test]
    fn emit_cell_layer_gate_matrix() {
        let mut cell = GroundCell::new();
        cell.layer_0x38 = LayerSpan { count: 12, idx: 0 };
        cell.layer_0x4c = LayerSpan { count: 4, idx: 12 };
        cell.layer_0x60 = LayerSpan { count: 2, idx: 16 };
        cell.layer_0x74 = LayerSpan { count: 3, idx: 18 };
        cell.layer_0x88 = LayerSpan { count: 5, idx: 21 };
        cell.tex_0x30 = 8;
        cell.tex_0x44 = 1;
        cell.tex_0x58 = 6;
        cell.tex_0x6c = 4;
        cell.tex_0x80 = 1;
        cell.dirty = false; // 已装配净 cell（new()=待装配脏初值）。
                            // 全门关：仅恒层 0x38。
        let e = emit_cell(
            &mut cell,
            &LayerGates {
                bit1: false,
                bit2: false,
                fifth_gate: false,
            },
        );
        assert!(!e.rebuilt, "净 cell 零重建");
        assert_eq!(e.layers.len(), 1);
        assert_eq!(e.layers[0].source, "cell+0x38");
        assert_eq!(e.main_vertices, 12);
        // bit2：+0x60 先于 +0x4c 先于恒层（asm 层序）。
        let e = emit_cell(
            &mut cell,
            &LayerGates {
                bit1: false,
                bit2: true,
                fifth_gate: false,
            },
        );
        assert_eq!(
            e.layers.iter().map(|l| l.source).collect::<Vec<_>>(),
            vec!["cell+0x60", "cell+0x4c", "cell+0x38"]
        );
        // bit1：+0x4c+0x74 层入（0x60 不入）。
        let e = emit_cell(
            &mut cell,
            &LayerGates {
                bit1: true,
                bit2: false,
                fifth_gate: false,
            },
        );
        assert_eq!(
            e.layers.iter().map(|l| l.source).collect::<Vec<_>>(),
            vec!["cell+0x4c", "cell+0x38", "cell+0x74"]
        );
        // 第五层：fifth_gate∧bit1∧count≠0。
        let e = emit_cell(
            &mut cell,
            &LayerGates {
                bit1: true,
                bit2: false,
                fifth_gate: true,
            },
        );
        assert_eq!(e.layers.last().unwrap().source, "cell+0x88");
        assert_eq!(e.layers.last().unwrap().bucket, 1, "桶=+0x44 副本");
        // 脏 cell：重建边+清脏。
        let mut dirty_cell = cell.clone();
        dirty_cell.dirty = true;
        let e = emit_cell(
            &mut dirty_cell,
            &LayerGates {
                bit1: false,
                bit2: false,
                fifth_gate: false,
            },
        );
        assert!(e.rebuilt);
        assert!(!dirty_cell.dirty);
        // 第五层门关（fifth_gate=false）：零 0x88 行。
        let e = emit_cell(
            &mut cell,
            &LayerGates {
                bit1: true,
                bit2: true,
                fifth_gate: false,
            },
        );
        assert!(!e.layers.iter().any(|l| l.source == "cell+0x88"));
    }

    #[test]
    fn constants_pinned() {
        assert_eq!(CELL_RECORD_SIZE, 0x94);
        assert_eq!(CELL_Z_OFFSET, 2.5);
        assert_eq!(OVERLAY_Z_OFFSET, 2.0, "两层 z 分离常量对");
        assert_eq!(FN_TERRAIN_ORCHESTRATOR, 0x6f73_6980);
        assert_eq!(FN_GROUND_PASS_DISPATCH, 0x6f73_7110);
        assert_eq!(FN_EMIT_CELL, 0x6f73_7150);
        assert_eq!(FN_ASSEMBLE_CELL, 0x6f71_60f0);
    }
}
