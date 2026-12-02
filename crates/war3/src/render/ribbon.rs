//! `RIBB` 丝带发射器（`0x164` POD `CRibbonEmitter` + `CRibbonVertex` 20B 交错顶点）
//! （E-0235 增补·W16 事实㊸ + W18-EV 事实㊹–㊺ 消费·w44⑱ W19-W 写码窗；零新 REA job）。
//!
//! # 证据契约（Game.dll `e04d1716…`；摘要 `evidence/summaries/e0300-w18-ribb-geoset-probe.txt`，
//! sha256 `4f780574…`，`PASS=97 / FAIL=0`）
//!
//! - **解析→安装（事实㊹）**：`FUN_6f83b730→6f83a850→6f83b440` 读 52 B 静态尾（`0x168` 记录）与 6 条动画轨；
//!   静态 `RIBB.color` 为 **`(R, G, B)`**，安装体 `6f13e9a0` 打包为小端 `0xAARRGGBB`；
//!   动画轨 `KRCO` 在 MDX 中按 **`(B, G, R)`** 存储，`FUN_6f77f810` 调 `FUN_6f19c140(arg0=out[2]=R, arg1=out[1]=G, arg2=out[0]=B)`。
//! - **五处结构勘误闭合（事实㊺）**：
//!   1. `FUN_6f19b0e0`：`arg0=(f32)emissionRate`（经 `ceil` 存 `+0xf0`）、`arg1=lifespan>=0.25f`（`+0xf4`）、
//!      `+0x50 = 1.0/lifespan`、`+0x54 = du = (u1-u0)/cols`、`+0x58 = dv = (v1-v0)/rows`、`cap = trunc(ceil(rate*lifespan)+2)`；
//!   2. `+0xf8..+0x104` 是 **`TSGrowableArray<CGxMat>`**（材质层表，步长 `0x18`），`FUN_6f19bc20` 按材质层循环绑定
//!      `6f0e34b0(&cgxmat[i])` 并按 `unshaded ([+0x120][i]&1)` 分流色槽；
//!   3. `FUN_6f19ade0` 按 `row = slot / cols, col = slot % cols` 计算当前贴图格 UV 边界 `[v0_cell, u0_cell, v1_cell, u1_cell]`；
//!   4. `RibbonBasis` 真身＝当前节点 3×4 列主世界矩阵 `[0x6fbee648]`（Col1=`+Y` 宽轴、Col2=`+Z` Hermite 切线、Col3=`Pos`，
//!      修复 `prev`/`cur` 槽位反标），经 `FUN_6f19c3a0`→`6f19ae90`→`6f19b430` 三次 Hermite 写入每边 2 枚 `CRibbonVertex`；
//!   5. `FUN_6f19c520` 施加**正号重力 `delta_z = ((g*2)*age_old)*dt + (g*dt)*dt`** 与老化 UV `u = (age*du)*(1/lifespan)+u0_cell`；
//!      `FUN_6f19c140` 精确复现原版 f32 精度怪癖（63 个 `>=131` 奇数 alpha 偏移，`alpha=255 → 0x00`）。
//! - **密度偏好负结论（E-0326 增补一 事实⑦）**：`CRibbonEmitter` 全代码区对 `0x6f199e10` / `0x6fb689ec` 引用数为 **0**，
//!   **严禁对 `RIBB` 施加全局粒子密度缩放 `density_scale`**。

use crate::model::RibbonEmitter as MdlxRibbonEmitter;
use crate::render::particles::advance_cursor;

// ── 地址与常量锚（E-0235 事实㊸–㊺） ──

/// `FUN_6f83b730`（MDX `'RIBB'` 分节读入体，步长 `0x168`）。
pub const FN_RIBB_MDX_PARSE: u32 = 0x6f83_b730;
/// `FUN_6f83a850`（`0x168` RIBB 节点基类构造）。
pub const FN_RIBB_MDX_CTOR: u32 = 0x6f83_a850;
/// `FUN_6f83b440`（`0x168` RIBB 52B 静态尾与 6 轨读取体）。
pub const FN_RIBB_MDX_READ_BODY: u32 = 0x6f83_b440;
/// `FUN_6f19a750`（`0x164` 丝带对象清零构造）。
pub const FN_RIBB_CTOR_CLEAR: u32 = 0x6f19_a750;
/// `FUN_6f19ade0`（由 `texture_slot` 计算贴图格 UV 边界 `[v0, u0, v1, u1]`）。
pub const FN_RIBB_COMPUTE_CELL_UV: u32 = 0x6f19_ade0;
/// 兼容 W17 别名（W18-EV 事实㊺勘正：原名 `FN_RIBB_RESET` 实为格 UV 计算体）。
pub const FN_RIBB_RESET: u32 = FN_RIBB_COMPUTE_CELL_UV;
/// `FUN_6f19b0e0`（丝带参数配置体，12 参 `ret 0x30`）。
pub const FN_RIBB_CONFIGURE: u32 = 0x6f19_b0e0;
/// `FUN_6f19c0d0`（设置 `height_above` → `+0x158`）。
pub const FN_RIBB_SET_HEIGHT_ABOVE: u32 = 0x6f19_c0d0;
/// `FUN_6f19c120`（设置 `height_below` → `+0x15c`）。
pub const FN_RIBB_SET_HEIGHT_BELOW: u32 = 0x6f19_c120;
/// `FUN_6f19c140`（`KRCO` 重打包 RGB 并按原版 f32 式保留 alpha）。
pub const FN_RIBB_SET_COLOR_KRCO: u32 = 0x6f19_c140;
/// `FUN_6f19c300`（设置发射门/冷启清 `+0x150 bit0` 与 `+0x20`）。
pub const FN_RIBB_SET_EMITTING: u32 = 0x6f19_c300;
/// `FUN_6f19c330`（设置重力 `gravity` → `+0x160`）。
pub const FN_RIBB_SET_GRAVITY: u32 = 0x6f19_c330;
/// `FUN_6f19c3a0`（喂入节点 3×4 列主世界矩阵：冷启拷 prev+cur，后续滚动）。
pub const FN_RIBB_SET_NODE_MATRIX: u32 = 0x6f19_c3a0;
/// `FUN_6f19c500`（设置 `texture_slot` → `+0x154` 并调 `6f19ade0`）。
pub const FN_RIBB_SET_TEX_SLOT: u32 = 0x6f19_c500;
/// `FUN_6f19c520`（丝带逐帧推进、发射、正号重力与 UV 老化）。
pub const FN_RIBB_FRAME_UPDATE: u32 = 0x6f19_c520;
/// `FUN_6f19ad00`（环游标回绕步进体）。
pub const FN_RIBB_POP_OLD: u32 = 0x6f19_ad00;
/// `FUN_6f19ae90`（由 `prev`/`cur` 节点基计算 Hermite 端点与切线）。
pub const FN_RIBB_EMIT_CORNERS: u32 = 0x6f19_ae90;
/// `FUN_6f19b430`（按三次 Hermite 写 2 枚 `CRibbonVertex` 到 `head`）。
pub const FN_RIBB_EMIT_HERMITE_EDGE: u32 = 0x6f19_b430;
/// `FUN_6f19bc20`（丝带条带绘制核：按 `TSGrowableArray<CGxMat>` 层循环绑材质）。
pub const FN_RIBB_RENDER: u32 = 0x6f19_bc20;
/// `0x6f1396d0`（场景渲染树第 3 类 pass 遍历 `0x164` 数组调用 `6f19bc20` 入口）。
pub const FN_RIBB_SCENE_LOOP: u32 = 0x6f13_96d0;
/// `FUN_6f13f100`（丝带实例数组扩容）。
pub const FN_RIBB_GROW: u32 = 0x6f13_f100;
/// `FUN_6f13e9a0`（丝带发射器场景安装编排体）。
pub const FN_RIBB_BUILD_UPDATE: u32 = 0x6f13_e9a0;

/// 丝带发射器运行态对象步长（`0x164` = 356 字节，POD 无虚表）。
pub const RIBB_OBJECT_STRIDE: usize = 0x164;
/// MDX 落盘记录步长（`0x168` = 360 字节，`model+0x55e8` 数组）。
pub const RIBB_MDX_RECORD_STRIDE: usize = 0x168;
/// `CRibbonVertex` 顶点步长（`0x14` = 20 字节：`pos [f32; 3]` + `uv [f32; 2]`；每边 2 顶 = 40 B）。
pub const RIBB_VERTEX_STRIDE: u32 = 0x14;
/// 材质层 `CGxMat` 条目步长（`+0x100`，`0x18` = 24 字节 = 6 dword）。
pub const RIBB_CGXMAT_STRIDE: usize = 0x18;
/// 兼容 W17 别名（W18-EV 事实㊺勘正：步长 `0x18` 属材质层 `CGxMat` 而非段环）。
pub const RIBB_SEGMENT_RING_STRIDE: usize = RIBB_CGXMAT_STRIDE;
/// 缺省丝带半宽标量（`+0x158` / `+0x15c` = `10.0f`，`0x41200000`）。
pub const RIBB_DEFAULT_WIDTH: f32 = 10.0;
/// `FUN_6f19b0e0` 寿命下界钳位（`lifespan >= 0.25f`）。
pub const RIBB_MIN_LIFESPAN: f32 = 0.25;
/// 缺省 UV 矩形（`0x6f95d430`：`CRect` 序 `[v0, u0, v1, u1]`）。
pub const RIBB_DEFAULT_UV_RECT: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
/// 发射＋可见门位掩码（`[+0x150] & 3 == 3`）。
pub const RIBB_DIRTY_GEOM_COLOR: u32 = 3;
/// 绘制顶点格式 A（`FUN_6f0e38e0(0)`）。
pub const RIBB_VERTEX_FORMAT_A: u32 = 0;
/// 绘制拓扑/布局 B（`FUN_6f0e38d0(3)`）。
pub const RIBB_VERTEX_FORMAT_B: u32 = 3;
/// 索引绘制图元模式（`4` = `GL_TRIANGLE_STRIP`，传 `FUN_6f0e3550`）。
pub const RIBB_DRAW_MODE_STRIP: u32 = 4;

// ── 配置、材质层与几何类型 ──

/// `TSGrowableArray<CGxMat>` 中的单层材质记录（`+0xf8..+0x104`、`+0x120`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RibbonMaterialLayer {
    /// `CGxMat` 6 dword 载荷（步长 `0x18`，经 `FUN_6f0e34b0` 绑定）。
    pub cgx_mat: [u32; 6],
    /// 层贴图句柄（`[layer+0x04]`）。
    pub texture_id: u32,
    /// `[layer+0x20] & 1`：无光照标志，决定 `FUN_6f19bc20` 色槽分流。
    pub unshaded: bool,
}

impl Default for RibbonMaterialLayer {
    fn default() -> Self {
        Self {
            cgx_mat: [0; 6],
            texture_id: 0,
            unshaded: false,
        }
    }
}

/// `FUN_6f19b0e0` 与场景安装体 `FUN_6f13e9a0` 配置输入参数（E-0235 事实㊹–㊺）。
#[derive(Debug, Clone, PartialEq)]
pub struct RibbonConfig {
    /// `+0xf0`：发射速率（每秒段数，原版 `arg0 = (f32)emissionRate` 经 `ceil` 存入）。
    pub emission_rate: f32,
    /// `+0xf4`：寿命（秒，`FUN_6f19b0e0` 钳位至 `>= 0.25f`）。
    pub lifespan: f32,
    /// `+0x128`：小端 `CImVector` `0xAARRGGBB` 颜色字。
    pub color_bgra: u32,
    /// `+0x12c..+0x138`：`CRect` 序 `[v0, u0, v1, u1]`（缺省 `[0.0, 0.0, 1.0, 1.0]`）。
    pub uv_rect: [f32; 4],
    /// `+0x13c`：贴图行数（`>= 1`）。
    pub rows: u32,
    /// `+0x140`：贴图列数（`>= 1`）。
    pub cols: u32,
    /// `+0x154`：初始贴图格号（经 `FUN_6f19c500→6f19ade0` 算出格 UV）。
    pub texture_slot: u32,
    /// 可选宽标量对 `[height_above (+0x158), height_below (+0x15c)]`；`None` 走缺省 `[10.0, 10.0]`。
    pub heights: Option<[f32; 2]>,
    /// `+0x160`：重力标量（正值向 `+Z` 施力）。
    pub gravity: f32,
    /// `+0xf8..+0x104` 材质层表（空时默认 1 层空 `CGxMat`）。
    pub materials: Vec<RibbonMaterialLayer>,
}

impl RibbonConfig {
    /// 按 E-0235 事实㊹由 `model::RibbonEmitter`（52 B 静态尾）构建配置。
    ///
    /// 静态 `RIBB.color` 在 MDX 文件中按 `(R, G, B)` 存储（`floats7[3..6]`），
    /// 与 `KRCO` 动画轨的 `(B, G, R)` 序相反；打包为小端 `0xAARRGGBB`。
    pub fn from_mdx_ribbon(raw: &MdlxRibbonEmitter, materials: Vec<RibbonMaterialLayer>) -> Self {
        let height_above = raw.floats7[0];
        let height_below = raw.floats7[1];
        let alpha = raw.floats7[2];
        let r = raw.floats7[3];
        let g = raw.floats7[4];
        let b = raw.floats7[5];
        let lifespan = raw.floats7[6];
        let texture_slot = raw.dwords4[0];
        let emission_rate = raw.dwords4[1] as f32;
        let rows = raw.dwords4[2].max(1);
        let cols = raw.dwords4[3].max(1);
        let gravity = raw.float8;

        Self {
            emission_rate,
            lifespan,
            color_bgra: pack_ribbon_rgba_to_bgra(r, g, b, alpha),
            uv_rect: RIBB_DEFAULT_UV_RECT,
            rows,
            cols,
            texture_slot,
            heights: Some([height_above, height_below]),
            gravity,
            materials,
        }
    }
}

/// 将浮点 `(r, g, b, a)`（`[0.0, 1.0]`）按 `+0.5` 四舍五入打包为小端 `CImVector` `0xAARRGGBB`。
pub fn pack_ribbon_rgba_to_bgra(r: f32, g: f32, b: f32, a: f32) -> u32 {
    let ch = |v: f32| -> u32 { ((v * 255.0f32 + 0.5f32) as i32).clamp(0, 255) as u32 };
    (ch(a) << 24) | (ch(r) << 16) | (ch(g) << 8) | ch(b)
}

/// `FUN_6f19c140` 原版 f32 alpha 保留算式（`Q1_emu_ribb_19c140_alpha256` 256/256 逐位对拍）。
///
/// 原版执行 `int(f32(f32(f32(u8(alpha) * 255.0f) * 255.0f) + 0.5f)) & 0xFF`：
/// - `a < 131` 或偶数（193 值）：因 `255^2 ≡ 1 (mod 256)` 且未超 `2^23`，精确保值；
/// - 全部 63 个 `a >= 131` 奇数：乘积超 `2^23`（ULP=1.0），`+0.5f` 向偶数舍入为 `(a + 1) & 0xFF`，
///   其中 `255 → 0x00`。
pub fn krco_preserve_alpha_exact(old_alpha: u8) -> u8 {
    let p1 = (old_alpha as f32) * 255.0f32;
    let p2 = p1 * 255.0f32;
    let rounded = p2 + 0.5f32;
    ((rounded as i32) & 0xff) as u8
}

/// `FUN_6f19ade0` 贴图格 UV 边界计算：`[v0_cell, u0_cell, v1_cell, u1_cell]`。
pub fn compute_ribbon_cell_uv(
    slot: u32,
    cols: u32,
    v0: f32,
    u0: f32,
    dv: f32,
    du: f32,
) -> [f32; 4] {
    let c_div = cols.max(1);
    let r = slot / c_div;
    let c = slot % c_div;
    let cu0 = (c as f32) * du + u0;
    let cu1 = cu0 + du;
    let cv0 = (r as f32) * dv + v0;
    let cv1 = cv0 + dv;
    [cv0, cu0, cv1, cu1]
}

/// 节点 3×4 列主世界矩阵（`[0x6fbee648]`，`Col0/Col1(+Y)/Col2(+Z)/Col3(Pos)`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodeMat3x4 {
    pub cols: [[f32; 3]; 4],
}

impl NodeMat3x4 {
    /// 由平铺 12 浮点列主数组构造（`[c0x,c0y,c0z, c1x,c1y,c1z, c2x,c2y,c2z, px,py,pz]`）。
    pub const fn from_flat(m: [f32; 12]) -> Self {
        Self {
            cols: [
                [m[0], m[1], m[2]],
                [m[3], m[4], m[5]],
                [m[6], m[7], m[8]],
                [m[9], m[10], m[11]],
            ],
        }
    }

    /// 单位矩阵加平移。
    pub const fn from_translation(pos: [f32; 3]) -> Self {
        Self {
            cols: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], pos],
        }
    }

    /// 列 1（节点世界 `+Y`，丝带宽度展布轴）。
    pub const fn col_y(&self) -> [f32; 3] {
        self.cols[1]
    }

    /// 列 2（节点世界 `+Z`，Hermite 切线轴）。
    pub const fn col_z(&self) -> [f32; 3] {
        self.cols[2]
    }

    /// 列 3（节点世界平移 `Pos`）。
    pub const fn translation(&self) -> [f32; 3] {
        self.cols[3]
    }
}

/// `FUN_6f19ae90` 产出的 Hermite 控制点与切线向量（`+0xa4..+0xe8`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RibbonHermiteFrame {
    /// `dist = sqrt(|prev_pos - cur_pos|^2)`。
    pub dist: f32,
    /// `+0xa4`：`prev_z * dist`。
    pub t0: [f32; 3],
    /// `+0xb0`：`cur_z * dist`。
    pub t1: [f32; 3],
    /// `+0xbc`：`prev_pos - prev_y * height_below`。
    pub p0_below: [f32; 3],
    /// `+0xc8`：`cur_pos - cur_y * height_below`。
    pub p1_below: [f32; 3],
    /// `+0xd4`：`prev_pos + prev_y * height_above`。
    pub p0_above: [f32; 3],
    /// `+0xe0`：`cur_pos + cur_y * height_above`。
    pub p1_above: [f32; 3],
}

/// `CRibbonVertex`（RTTI `.?AUCRibbonVertex@@`，步长 `0x14` = 20 字节）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RibbonVertex {
    pub pos: [f32; 3],
    pub uv: [f32; 2],
}

/// 丝带单边双顶点（每边 40 B：`v0` 下缘 `below` + `v1` 上缘 `above`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RibbonEdgePair {
    pub v0: RibbonVertex,
    pub v1: RibbonVertex,
}

impl Default for RibbonEdgePair {
    fn default() -> Self {
        Self {
            v0: RibbonVertex {
                pos: [0.0; 3],
                uv: [0.0; 2],
            },
            v1: RibbonVertex {
                pos: [0.0; 3],
                uv: [0.0; 2],
            },
        }
    }
}

/// `FUN_6f19c520` 单帧更新审计报告。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RibbonUpdateReport {
    /// 钳制后的时间步（秒）。
    pub dt: f32,
    /// 是否触发 `dt >= lifespan` 整环清空。
    pub reset: bool,
    /// 本帧弹出的过期边数。
    pub popped: u32,
    /// 本帧新发射的边数。
    pub emitted: u32,
    /// 更新后活跃边数（`tail..head`，不含 `head` 实时前缘）。
    pub active_segments: usize,
    /// 回写到 `+0x1c` 的小数余量累加器。
    pub emit_acc: f32,
}

/// `FUN_6f19bc20` 发射至设备层的调用边界序列（按 `TSGrowableArray<CGxMat>` 层循环）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RibbonDeviceOp {
    /// `6f0e38e0(0)`＋`6f0e38d0(3)`。
    SetVertexFormat { format_a: u32, format_b: u32 },
    /// `6f0e35b0` 开批：交错 20 B `CRibbonVertex`（`pos(0x14) + uv0(pos+0xc, 0x14)`，其余 4 流空）。
    BeginBatch {
        vertex_count: u32,
        vertex_stride: u32,
        color_base_bgra: u32,
    },
    /// `6f0e3550` 绑定 u16 索引环（`2n + 2`，mode = 4 strip）。
    BindIndexRing { index_count: u32, mode: u32 },
    /// `6f0e36d0` 起材质层。
    LayerBegin { layer_index: usize },
    /// `6f0e3710` 按 `unshaded ([+0x120][i]&1)` 分流色槽（送 `color_bgra` 与 `alpha<<24`）。
    SetLayerColor {
        layer_index: usize,
        unshaded: bool,
        slot1_color: u32,
        slot2_color: u32,
        alpha_shifted: u32,
    },
    /// `6f0e34b0([+0x100] + i * 0x18)` 绑定第 `i` 层 `CGxMat`。
    BindMaterial {
        layer_index: usize,
        byte_offset: usize,
        cgx_mat: [u32; 6],
    },
    /// `6f0e3540` 绘制当前层 strip。
    DrawLayerStrip { layer_index: usize },
    /// `6f0e36c0` 弹状态收材质层。
    LayerEnd { layer_index: usize },
    /// `6f0e3640`＋`6f0e3670` 收批提交。
    EndBatch,
}

/// `FUN_6f19bc20` 绘制批次产物（`head != tail` 时返回 `Some`，无边返回 `None`）。
#[derive(Debug, Clone, PartialEq)]
pub struct RibbonDrawBatch {
    /// 活跃边数 `n`（`tail..head`）。
    pub segment_count: usize,
    /// 材质层数（`[+0xfc]`，`TSGrowableArray<CGxMat>` 长度）。
    pub material_layer_count: usize,
    /// 顶点步长（恒 `0x14`）。
    pub vertex_stride: u32,
    /// 颜色 dword（`+0x128`，小端 `0xAARRGGBB`）。
    pub color_bgra: u32,
    /// alpha 字节（`+0x12b`）。
    pub alpha_byte: u8,
    /// 移位后 alpha 掩码（`(alpha_byte as u32) << 24`）。
    pub alpha_shifted: u32,
    /// strip 顶点列表（长度恒 `2n + 2`）。
    pub vertices: Vec<RibbonVertex>,
    /// u16 索引环（长度恒 `2n + 2`）。
    pub indices: Vec<u16>,
    /// 设备调用边界序列。
    pub ops: Vec<RibbonDeviceOp>,
}

// ── 0x164 CRibbonEmitter 核心状态 ──

/// `0x164` 字节 `CRibbonEmitter` 核心状态（POD，无虚表；不受全局粒子密度偏好缩放）。
#[derive(Debug, Clone, PartialEq)]
pub struct RibbonEmitter {
    /// `+0x10`：环头游标（实时前缘所在槽）。
    pub head: u32,
    /// `+0x14`：环尾游标（最老边所在槽）。
    pub tail: u32,
    /// `+0x18`：最近毫秒时间戳（`6f154d30` 显式入参化）。
    pub last_time_ms: i64,
    /// `+0x1c`：发射余量累加器。
    pub emit_acc: f32,
    /// `+0x20`：冷启历史位姿有效标志（`0`＝首次喂矩阵拷至 prev+cur 并置 `1`）。
    pub has_prev: bool,
    /// `+0x24..+0x2c`：上一帧世界位置 `prev_pos`（勘误④：非 `cur_pos`）。
    pub prev_pos: [f32; 3],
    /// `+0x144..+0x14c`：当前帧世界位置 `cur_pos`（勘误④：非 `prev_pos`）。
    pub cur_pos: [f32; 3],
    /// `+0x74..+0x7c`：上一帧节点 `+Y` 宽轴。
    pub prev_y: [f32; 3],
    /// `+0x80..+0x88`：当前帧节点 `+Y` 宽轴。
    pub cur_y: [f32; 3],
    /// `+0x8c..+0x94`：上一帧节点 `+Z` 切线轴。
    pub prev_z: [f32; 3],
    /// `+0x98..+0xa0`：当前帧节点 `+Z` 切线轴。
    pub cur_z: [f32; 3],
    /// `+0x50`：`1.0 / lifespan`（勘误①：非 `1/n`）。
    pub inv_lifespan: f32,
    /// `+0x54`：`du = (u1 - u0) / cols`（勘误①）。
    pub du: f32,
    /// `+0x58`：`dv = (v1 - v0) / rows`（勘误①）。
    pub dv: f32,
    /// `+0x5c`：`1.0 / du`。
    pub inv_du: f32,
    /// `+0x60`：`1.0 / dv`。
    pub inv_dv: f32,
    /// `+0x64..+0x70`：当前格 UV 边界 `[v0_cell, u0_cell, v1_cell, u1_cell]`（`6f19ade0`）。
    pub cell_uv: [f32; 4],
    /// `+0x12c..+0x138`：整图 `CRect` UV 矩形 `[v0, u0, v1, u1]`。
    pub uv_rect: [f32; 4],
    /// `+0x13c`：贴图行数。
    pub rows: u32,
    /// `+0x140`：贴图列数。
    pub cols: u32,
    /// `+0x154`：当前贴图格号。
    pub texture_slot: u32,
    /// `+0xf0`：发射速率（每秒边数，经 `ceil`）。
    pub emission_rate: f32,
    /// `+0xf4`：寿命（秒，`>= 0.25`）。
    pub lifespan: f32,
    /// `+0xf8..+0x104` + `+0x120`：材质层表 `TSGrowableArray<CGxMat>`（勘误②）。
    pub materials: Vec<RibbonMaterialLayer>,
    /// `+0x128`：颜色 dword（小端 `0xAARRGGBB`，最高字节 `+0x12b` 为 alpha）。
    pub color_bgra: u32,
    /// `+0x150`：发射与可见旗标（`bit0=emitting`, `bit1=visible`；`& 3 == 3` 发射）。
    pub flags: u32,
    /// `+0x158`：`height_above`（缺省 `10.0f`）。
    pub height_above: f32,
    /// `+0x15c`：`height_below`（缺省 `10.0f`）。
    pub height_below: f32,
    /// `+0x160`：重力标量（正值使 `z` 随年龄上浮）。
    pub gravity: f32,
    /// 最近一次 `FUN_6f19ae90` 计算的 Hermite 控制帧。
    pub last_hermite: Option<RibbonHermiteFrame>,
    /// 环形缓冲容量（`cap >= 2`）。
    capacity: u32,
    /// `+0x08`：每边年龄数组（长度 `capacity`）。
    pub ages: Vec<f32>,
    /// `+0x38`：每边 2 顶 `CRibbonVertex` 数组（长度 `capacity`）。
    pub edges: Vec<RibbonEdgePair>,
}

impl RibbonEmitter {
    /// `FUN_6f19a750`：清零构造（宽度先零，由 `configure` 写入缺省 `10.0f` 与旗标 `3`）。
    pub fn new_cleared() -> Self {
        Self {
            head: 0,
            tail: 0,
            last_time_ms: 0,
            emit_acc: 0.0,
            has_prev: false,
            prev_pos: [0.0; 3],
            cur_pos: [0.0; 3],
            prev_y: [0.0, 1.0, 0.0],
            cur_y: [0.0, 1.0, 0.0],
            prev_z: [0.0, 0.0, 1.0],
            cur_z: [0.0, 0.0, 1.0],
            inv_lifespan: 0.0,
            du: 0.0,
            dv: 0.0,
            inv_du: 0.0,
            inv_dv: 0.0,
            cell_uv: RIBB_DEFAULT_UV_RECT,
            uv_rect: RIBB_DEFAULT_UV_RECT,
            rows: 1,
            cols: 1,
            texture_slot: 0,
            emission_rate: 0.0,
            lifespan: 0.0,
            materials: Vec::new(),
            color_bgra: 0xffff_ffff,
            flags: 0,
            height_above: 0.0,
            height_below: 0.0,
            gravity: 0.0,
            last_hermite: None,
            capacity: 2,
            ages: vec![0.0; 2],
            edges: vec![RibbonEdgePair::default(); 2],
        }
    }

    /// `FUN_6f19b0e0` + `FUN_6f13e9a0` 安装序列配置丝带发射器。
    pub fn configure(&mut self, cfg: &RibbonConfig) {
        let rate = cfg.emission_rate.max(0.0).ceil();
        let life = cfg.lifespan.max(RIBB_MIN_LIFESPAN);
        let rows = cfg.rows.max(1);
        let cols = cfg.cols.max(1);
        let [v0, u0, v1, u1] = cfg.uv_rect;
        let du = (u1 - u0) / (cols as f32);
        let dv = (v1 - v0) / (rows as f32);

        self.emission_rate = rate;
        self.lifespan = life;
        self.inv_lifespan = 1.0f32 / life;
        self.uv_rect = cfg.uv_rect;
        self.rows = rows;
        self.cols = cols;
        self.du = du;
        self.dv = dv;
        self.inv_du = if du != 0.0 { 1.0f32 / du } else { 0.0 };
        self.inv_dv = if dv != 0.0 { 1.0f32 / dv } else { 0.0 };
        self.color_bgra = cfg.color_bgra;
        self.flags |= RIBB_DIRTY_GEOM_COLOR;
        let [ha, hb] = cfg
            .heights
            .unwrap_or([RIBB_DEFAULT_WIDTH, RIBB_DEFAULT_WIDTH]);
        self.height_above = ha;
        self.height_below = hb;
        self.gravity = cfg.gravity;
        self.materials = if cfg.materials.is_empty() {
            vec![RibbonMaterialLayer::default()]
        } else {
            cfg.materials.clone()
        };

        let cap = (((rate * life).ceil() + 2.0) as u32).max(4);
        self.capacity = cap;
        self.ages = vec![0.0; cap as usize];
        self.edges = vec![RibbonEdgePair::default(); cap as usize];
        self.head = 0;
        self.tail = 0;
        self.emit_acc = 0.0;
        self.has_prev = false;
        self.set_texture_slot(cfg.texture_slot);
    }

    /// `FUN_6f19c0d0`：设置 `height_above (+0x158)`。
    pub fn set_height_above(&mut self, height_above: f32) {
        self.height_above = height_above;
    }

    /// `FUN_6f19c120`：设置 `height_below (+0x15c)`。
    pub fn set_height_below(&mut self, height_below: f32) {
        self.height_below = height_below;
    }

    /// `FUN_6f19c330`：设置重力 `gravity (+0x160)`。
    pub fn set_gravity(&mut self, gravity: f32) {
        self.gravity = gravity;
    }

    /// `FUN_6f19c300`：设置发射门位（`false` 时清 `+0x150 bit0` 与冷启标志 `+0x20`）。
    pub fn set_emitting(&mut self, emitting: bool) {
        if emitting {
            self.flags |= 1;
        } else {
            self.flags &= !1;
            self.has_prev = false;
        }
    }

    /// 设置可见门位（`+0x150 bit1`）。
    pub fn set_visible(&mut self, visible: bool) {
        if visible {
            self.flags |= 2;
        } else {
            self.flags &= !2;
        }
    }

    /// `FUN_6f19c500` → `FUN_6f19ade0`：更新 `texture_slot` 并重算格 UV 边界 `[v0, u0, v1, u1]`。
    pub fn set_texture_slot(&mut self, slot: u32) -> [f32; 4] {
        self.texture_slot = slot;
        self.cell_uv = compute_ribbon_cell_uv(
            slot,
            self.cols,
            self.uv_rect[0],
            self.uv_rect[1],
            self.dv,
            self.du,
        );
        self.cell_uv
    }

    /// `FUN_6f19c140(r, g, b)`：重打包 RGB 并按原版 f32 算式保留 alpha（含 63 奇数偏移怪癖）。
    pub fn set_color_krco(&mut self, r: f32, g: f32, b: f32) -> u32 {
        let old_a = ((self.color_bgra >> 24) & 0xff) as u8;
        let kept_a = krco_preserve_alpha_exact(old_a) as u32;
        let ch = |v: f32| -> u32 { ((v * 255.0f32 + 0.5f32) as i32).clamp(0, 255) as u32 };
        self.color_bgra = (kept_a << 24) | (ch(r) << 16) | (ch(g) << 8) | ch(b);
        self.color_bgra
    }

    /// `FUN_6f77f810` → `FUN_6f19c140`：消费 MDX `KRCO` 关键帧（文件序 **`[B, G, R]`**）。
    pub fn set_color_krco_mdx_bgr(&mut self, krco_bgr: [f32; 3]) -> u32 {
        self.set_color_krco(krco_bgr[2], krco_bgr[1], krco_bgr[0])
    }

    /// `FUN_6f19c3a0(mat3x4)`：喂入当前节点 3×4 列主世界矩阵（`Col1=+Y`, `Col2=+Z`, `Col3=Pos`）。
    ///
    /// 冷启（`has_prev == false`）同时写入 `prev` 与 `cur` 并置 `has_prev = true`；
    /// 否则先滚动 `prev ← cur`，再写入新 `cur`。
    pub fn set_node_matrix(&mut self, mat: &NodeMat3x4) {
        let ny = mat.col_y();
        let nz = mat.col_z();
        let np = mat.translation();
        if !self.has_prev {
            self.prev_y = ny;
            self.cur_y = ny;
            self.prev_z = nz;
            self.cur_z = nz;
            self.prev_pos = np;
            self.cur_pos = np;
            self.has_prev = true;
        } else {
            self.prev_y = self.cur_y;
            self.prev_z = self.cur_z;
            self.prev_pos = self.cur_pos;
            self.cur_y = ny;
            self.cur_z = nz;
            self.cur_pos = np;
        }
    }

    /// 当前活跃边数（`tail..head`，不含 `head` 实时前缘）。
    pub fn active_segment_count(&self) -> usize {
        ((self.head + self.capacity - self.tail) % self.capacity) as usize
    }

    /// 当前环容量。
    pub const fn capacity(&self) -> u32 {
        self.capacity
    }

    /// `FUN_6f19ae90`：由 `prev`/`cur` 节点基计算 Hermite 控制点与切线。
    pub fn prepare_hermite(&mut self) -> RibbonHermiteFrame {
        let dx = self.prev_pos[0] - self.cur_pos[0];
        let dy = self.prev_pos[1] - self.cur_pos[1];
        let dz = self.prev_pos[2] - self.cur_pos[2];
        let dist = (((dx * dx) + (dy * dy) + (dz * dz)) as f64).sqrt() as f32;
        let scale3 = |v: [f32; 3], s: f32| [v[0] * s, v[1] * s, v[2] * s];
        let sub_scaled = |p: [f32; 3], ax: [f32; 3], w: f32| {
            [p[0] - ax[0] * w, p[1] - ax[1] * w, p[2] - ax[2] * w]
        };
        let add_scaled = |p: [f32; 3], ax: [f32; 3], w: f32| {
            [p[0] + ax[0] * w, p[1] + ax[1] * w, p[2] + ax[2] * w]
        };
        let frame = RibbonHermiteFrame {
            dist,
            t0: scale3(self.prev_z, dist),
            t1: scale3(self.cur_z, dist),
            p0_below: sub_scaled(self.prev_pos, self.prev_y, self.height_below),
            p1_below: sub_scaled(self.cur_pos, self.cur_y, self.height_below),
            p0_above: add_scaled(self.prev_pos, self.prev_y, self.height_above),
            p1_above: add_scaled(self.cur_pos, self.cur_y, self.height_above),
        };
        self.last_hermite = Some(frame);
        frame
    }

    /// `FUN_6f19b430(age, s, advance)`：以三次 Hermite 写 2 枚 `CRibbonVertex` 到 `head`。
    pub fn emit_hermite_edge(&mut self, age: f32, s: f32, advance: bool) -> RibbonEdgePair {
        let h = match self.last_hermite {
            Some(f) => f,
            None => self.prepare_hermite(),
        };
        let u = 1.0f32 - s;
        let eval = |p0: [f32; 3], p1: [f32; 3]| -> [f32; 3] {
            [
                (p1[0] - h.t1[0] * u) * s + (p0[0] + h.t0[0] * s) * u,
                (p1[1] - h.t1[1] * u) * s + (p0[1] + h.t0[1] * s) * u,
                (p1[2] - h.t1[2] * u) * s + (p0[2] + h.t0[2] * s) * u,
            ]
        };
        let pair = RibbonEdgePair {
            v0: RibbonVertex {
                pos: eval(h.p0_below, h.p1_below),
                uv: [self.cell_uv[1], self.cell_uv[0]], // (u0_cell, v0_cell)
            },
            v1: RibbonVertex {
                pos: eval(h.p0_above, h.p1_above),
                uv: [self.cell_uv[1], self.cell_uv[2]], // (u0_cell, v1_cell)
            },
        };
        if advance {
            let next_head = (self.head + 1) % self.capacity;
            if next_head == self.tail {
                advance_cursor(&mut self.tail, 1, self.capacity);
            }
        }
        let slot = self.head as usize;
        self.edges[slot] = pair;
        self.ages[slot] = age;
        if advance {
            advance_cursor(&mut self.head, 1, self.capacity);
        }
        pair
    }

    /// `FUN_6f19c520`：逐帧推进（显式毫秒时间戳 `now_ms`，不受全局 `density_scale` 影响）。
    ///
    /// - `dt = max((now_ms - last_time_ms) / 1000.0, 0.0)`；
    /// - `dt >= lifespan` 清空环（`head=tail=0, emit_acc=0, dt=0`）；
    /// - 弹出 `ages[tail] >= lifespan - dt`；
    /// - 当 `(flags & 3) == 3 && has_prev`：`emit_total = emission_rate * dt + acc0`；
    ///   `emit_total >= 1.0` 时按 `n = floor(emit_total - 1) + 1` 循环调用 `19b430(-s*dt, s, true)`，
    ///   回写 `emit_acc = emit_total - floor(emit_total)`，在 `head` 写实时前缘 `19b430(0.0, 1.0, false)`；
    /// - 遍历 `tail..head` 施加正号重力 `delta_z = ((g*2)*age_old)*dt + (g*dt)*dt`、`age += dt`、
    ///   更新 `v0.u = v1.u = (age * du) * inv_lifespan + u0_cell`。
    pub fn update(&mut self, now_ms: i64) -> RibbonUpdateReport {
        let mut dt = ((now_ms - self.last_time_ms) as f32) / 1000.0;
        if dt < 0.0 {
            dt = 0.0;
        }
        self.last_time_ms = now_ms;

        let mut reset = false;
        let mut popped = 0u32;
        let mut emitted = 0u32;

        if self.lifespan > 0.0 && dt >= self.lifespan {
            self.head = 0;
            self.tail = 0;
            self.emit_acc = 0.0;
            dt = 0.0;
            reset = true;
        } else {
            while self.tail != self.head && self.ages[self.tail as usize] >= self.lifespan - dt {
                advance_cursor(&mut self.tail, 1, self.capacity);
                popped += 1;
            }
        }

        if (self.flags & RIBB_DIRTY_GEOM_COLOR) == RIBB_DIRTY_GEOM_COLOR && self.has_prev {
            let acc0 = self.emit_acc;
            let emit_total = self.emission_rate * dt + acc0;
            self.prepare_hermite();
            if emit_total >= 1.0 {
                let n = ((emit_total - 1.0).floor() as u32) + 1;
                let denom = emit_total - acc0;
                for k in 1..=n {
                    let s = if denom != 0.0 {
                        (k as f32 - acc0) / denom
                    } else {
                        1.0
                    };
                    let age_init = -(s * dt);
                    let _ = self.emit_hermite_edge(age_init, s, true);
                    emitted += 1;
                }
            }
            self.emit_acc = emit_total - emit_total.floor();
            // 实时前缘写入 head（不推进 head），UV 为 (u0_cell, v0_cell)/(u0_cell, v1_cell)。
            let _ = self.emit_hermite_edge(0.0, 1.0, false);
        }

        // 遍历 tail..head 施加正号重力与老化 UV。
        let g = self.gravity;
        let g2 = g * 2.0f32;
        let g_dt2 = (g * dt) * dt;
        let mut cursor = self.tail;
        while cursor != self.head {
            let idx = cursor as usize;
            let age_old = self.ages[idx];
            let dz = (g2 * age_old) * dt + g_dt2;
            self.edges[idx].v0.pos[2] += dz;
            self.edges[idx].v1.pos[2] += dz;
            let age_new = age_old + dt;
            self.ages[idx] = age_new;
            let u_new = (age_new * self.du) * self.inv_lifespan + self.cell_uv[1];
            self.edges[idx].v0.uv = [u_new, self.cell_uv[0]];
            self.edges[idx].v1.uv = [u_new, self.cell_uv[2]];
            advance_cursor(&mut cursor, 1, self.capacity);
        }

        RibbonUpdateReport {
            dt,
            reset,
            popped,
            emitted,
            active_segments: self.active_segment_count(),
            emit_acc: self.emit_acc,
        }
    }

    /// 便捷更新入口：先调用 `set_node_matrix(mat)` 再推进 `update(now_ms)`。
    pub fn update_with_matrix(&mut self, now_ms: i64, mat: &NodeMat3x4) -> RibbonUpdateReport {
        self.set_node_matrix(mat);
        self.update(now_ms)
    }

    /// `FUN_6f19bc20`：构建条带绘制批与按材质层循环的设备调用边界序列。
    ///
    /// - `head == tail`（无活跃边）直接早退返 `None`（原版返 0）；
    /// - 有 `n` 活跃边（`tail..head`）＋ 1 实时前缘（`head`）：输出 `2n + 2` 顶点（步长 `0x14`）与 u16 strip 索引；
    /// - 外层循环按 `materials`（`TSGrowableArray<CGxMat>`）逐层绑 `6f0e34b0` 并按 `unshaded` 分流色槽。
    pub fn build_draw_batch(&self) -> Option<RibbonDrawBatch> {
        if self.head == self.tail {
            return None;
        }
        let n = self.active_segment_count();
        let vert_count = 2 * n + 2;
        let alpha_byte = ((self.color_bgra >> 24) & 0xff) as u8;
        let alpha_shifted = (alpha_byte as u32) << 24;

        let mut vertices = Vec::with_capacity(vert_count);
        let mut cursor = self.tail;
        while cursor != self.head {
            let e = self.edges[cursor as usize];
            vertices.push(e.v0);
            vertices.push(e.v1);
            advance_cursor(&mut cursor, 1, self.capacity);
        }
        let lead = self.edges[self.head as usize];
        vertices.push(lead.v0);
        vertices.push(lead.v1);

        let indices: Vec<u16> = (0..vert_count as u16).collect();
        let layer_count = self.materials.len();
        let mut ops = Vec::with_capacity(4 + layer_count * 5);
        ops.push(RibbonDeviceOp::SetVertexFormat {
            format_a: RIBB_VERTEX_FORMAT_A,
            format_b: RIBB_VERTEX_FORMAT_B,
        });
        ops.push(RibbonDeviceOp::BeginBatch {
            vertex_count: vert_count as u32,
            vertex_stride: RIBB_VERTEX_STRIDE,
            color_base_bgra: self.color_bgra,
        });
        ops.push(RibbonDeviceOp::BindIndexRing {
            index_count: vert_count as u32,
            mode: RIBB_DRAW_MODE_STRIP,
        });
        for (i, layer) in self.materials.iter().enumerate() {
            ops.push(RibbonDeviceOp::LayerBegin { layer_index: i });
            let (slot1_color, slot2_color) = if layer.unshaded {
                (0u32, self.color_bgra)
            } else {
                (self.color_bgra, alpha_shifted)
            };
            ops.push(RibbonDeviceOp::SetLayerColor {
                layer_index: i,
                unshaded: layer.unshaded,
                slot1_color,
                slot2_color,
                alpha_shifted,
            });
            ops.push(RibbonDeviceOp::BindMaterial {
                layer_index: i,
                byte_offset: i * RIBB_CGXMAT_STRIDE,
                cgx_mat: layer.cgx_mat,
            });
            ops.push(RibbonDeviceOp::DrawLayerStrip { layer_index: i });
            ops.push(RibbonDeviceOp::LayerEnd { layer_index: i });
        }
        ops.push(RibbonDeviceOp::EndBatch);

        Some(RibbonDrawBatch {
            segment_count: n,
            material_layer_count: layer_count,
            vertex_stride: RIBB_VERTEX_STRIDE,
            color_bgra: self.color_bgra,
            alpha_byte,
            alpha_shifted,
            vertices,
            indices,
            ops,
        })
    }
}

/// `0x6f1396d0` 场景遍历入口：按步长 `0x164` 遍历丝带发射器切片并调用 `FUN_6f19bc20`
/// （由渲染树第 3 类 pass `RenderQueueCategory::Pass3Ribbon` 驱动，不经 `FUN_6f73a830`）。
pub fn render_scene_ribbons(emitters: &[RibbonEmitter]) -> Vec<(usize, RibbonDrawBatch)> {
    let mut out = Vec::new();
    for (idx, emitter) in emitters.iter().enumerate() {
        if let Some(batch) = emitter.build_draw_batch() {
            out.push((idx, batch));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configure_defaults_and_empty_draw_early_return() {
        let mut e = RibbonEmitter::new_cleared();
        e.configure(&RibbonConfig {
            emission_rate: 10.0,
            lifespan: 0.1, // 钳位至 0.25f
            color_bgra: 0x80ff_4020,
            uv_rect: RIBB_DEFAULT_UV_RECT,
            rows: 2,
            cols: 4,
            texture_slot: 0,
            heights: None,
            gravity: 0.0,
            materials: vec![],
        });
        assert_eq!(e.lifespan, 0.25);
        assert_eq!(e.inv_lifespan, 4.0);
        assert_eq!(e.du, 0.25);
        assert_eq!(e.dv, 0.5);
        assert_eq!(e.height_above.to_bits(), 0x4120_0000);
        assert_eq!(e.height_below.to_bits(), 0x4120_0000);
        assert_eq!(e.flags & 3, 3);
        assert!(e.build_draw_batch().is_none(), "无边应早退 None");
    }
}
