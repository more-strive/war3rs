//! 放置域覆盖承载（R304 CAM-PLACEMENT-W 修复契约/R305 CAM-OVLEMPTY-W 沿留①
//! 「write_coverage_tile API 声明」消费，2026-12-14；零 REA job 零新 E-ID＝
//! 纯在库证据落码）。
//!
//! 证据链（可执行转录面）：
//! - **E-0298 OVL-BUCKET-EV §3 K 引擎反事实**：装载期 ctx+0x17c 全零
//!   （事实⑧ 无装载期填充站）→首建覆盖环逐子格 bucket=−1（skip）→覆盖
//!   mesh 空桶组——放置域承载的装载基态=全零，非 wpm 域（两域分立，四期
//!   Q；wpm=host+0x238 路径查询域，不入覆盖网格）。
//! - **E-0249 事实（45 行）/R304 ev32-a raw 全伪码（FUN_6f74e120 4,376B）**：
//!   footprint 标记体＝32.0 子格域逐格戳记（DAT_6fb6a724=0x42000000=32.0
//!   实证）——类 local_2c∈{2,4,8}（vt+0x150≠0→2；+0x84 bit10 0x400→8；
//!   否则 4）；**类 8 臂**（全证）＝FUN_6f737a70(x,y,gate=8,val)：val=活∧
//!   类 8∧+0x17c≠0∧pathing 字节非零→戳记|0x80（桶 16 域），否则 0＝清
//!   平面；类 2/4 臂＝FUN_6f712f50(x,y,类,戳记,活死)（计数器域，见下边界）；
//!   footprint 高维≠0→附加 FUN_6f712f50(x,y,2,0x40,活死)；尾 FUN_6f742780
//!   脏区标记（产品承载=重建调用方，本面不持脏）。
//! - **E-0298 事实⑦**：写方 FUN_6f737a70(x,y,gate,val)=首个 gate 命中平面
//!   整字节替换（描述符 gate {1,2,4,8}→plane 0..3）；读方 FUN_6f726960=
//!   gate 位选平面 OR 折叠（0x40 特标剔 plane0）。
//! - **E-0252 事实②**：覆盖网格=4B/子格 dword（stride W×4）；计数器网格
//!   ctx+0x18c=8B/子格 u64=6×5-bit 计数器（DAT_6fa58360 六行
//!   {mask,shift,flag}）；FUN_6f712f50=计数增减（5-bit 饱和 0x1f）+字节
//!   装配 `fold&0x88|非零行 flag`→FUN_6f737a70 落格；桶选择 bit7→桶 16、
//!   常规支 {bit0→4,bit1→2,bit2→1,bit3→8} 位组合=桶 0..15。
//! - **E-0300 增补十 A**：设备态 record=0→bit2 生效=LEQUAL、bit3 生效=
//!   DepthMask 写开（GPU 投影面深度态依据，见 gpu.rs）。
//!
//! 边界（未证不实现，登记沿留＝任务记录未决项）：
//! 1. FUN_6f712f50 体级伪码未在库（e0252 事实②1 摘要级）——计数器路径
//!    `write_counter_cell` 按 flag 选行+5-bit 饱和+装配域承载；**回写 gate
//!    未逐**＝plane0 落格产品声明（精确平面域归其体级取证）。
//! 2. 类 2/4 臂 arg 映射（R304 摘要「类,alpha」vs e0252「param_4 选行」
//!    两读冲突）＝[`OverlayPlacementState::footprint_stamp_cell`] 只落类 8
//!    全证臂，类 2/4 归沿留。
//! 3. footprint 位图装载源 SLK 列（R304/R305 沿留取证项）＝调用方显式供给
//!    pathing/stamp 输入，本面不注入缺省。

use super::*;

// ── 常量锚（E-0249/E-0252/E-0298 在库直译） ──

/// footprint 标记体（E-0249 45 行；R304 ev32-a raw 全伪码在库）。
pub const FN_PLACEMENT_STAMPER: u32 = 0x6f74_e120;
/// 计数器装配写（E-0252 事实②2 摘要级；体级=沿留）。
pub const FN_COUNT_WRITE: u32 = 0x6f71_2f50;
/// 覆盖写方（首个 gate 命中平面整字节替换；E-0298 事实⑦）。
pub const FN_COVERAGE_WRITER_PLANE: u32 = 0x6f73_7a70;
/// 计数器描述符表 DAT_6fa58360（E-0252 事实②2 零桥字节钉定）。
pub const COUNT_DESC_TABLE: u32 = 0x6fa5_8360;
/// 32.0 子格域标度（E-0249：DAT_6fb6a724=0x42000000=32.0 实证）。
pub const SUBCELL_WORLD_SCALE: f32 = 32.0;
/// 阴影/放置位（R304：uVar5|=0x80＝pathing 字节非零→桶 16 域）。
pub const PLACEMENT_SHADOW_BIT: u8 = 0x80;
/// 5-bit 计数器饱和上界（E-0252 事实②2）。
const COUNTER_SAT: u64 = 0x1f;

/// 计数器行 flag 表（DAT_6fa58360 六行 flag 列——{0x1,0x4,0x2,0x10,
/// 0x20,0x40}；mask/shift 列仅引擎侧 u64 打包域，产品承载只消费 flag 与
/// 饱和域，逐行 5-bit 域直译）。
pub const COUNT_ROW_FLAGS: [u8; 6] = [0x01, 0x04, 0x02, 0x10, 0x20, 0x40];

// ── 放置域覆盖状态（ctx+0x17c/ctx+0x18c 镜像） ──

/// 放置域覆盖状态（子格域；装载基态=全零＝E-0298 §3 K 引擎反事实）。
///
/// `cells`=4B/子格覆盖 dword（E-0249 事实E/E-0252 事实②1：plane0..2=
/// 运行期戳记域、plane3=类 8 放置/阴影域）；`counters`=8B/子格 u64
/// （6×5-bit 行，E-0252 事实②2——行 i 占 bit (i×5)..(i×5+4)）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayPlacementState {
    pub subgrid: OverlaySubgrid,
    /// 逐子格覆盖 dword（行主序；装载期全零）。
    pub cells: Vec<u32>,
    /// 逐子格 6×5-bit 计数器（装载期全零；行 i 见 [`COUNT_ROW_FLAGS`]）。
    pub counters: Vec<u64>,
}

impl OverlayPlacementState {
    /// 装载基态（全零＝引擎 ctx+0x17c/0x18c memset 0 对齐，E-0298 §3 K）。
    pub fn empty(subgrid: OverlaySubgrid) -> Self {
        let n = subgrid.width as usize * subgrid.height as usize;
        Self {
            subgrid,
            cells: vec![0_u32; n],
            counters: vec![0_u64; n],
        }
    }

    fn idx(&self, sx: u32, sy: u32) -> Option<usize> {
        if sx >= self.subgrid.width || sy >= self.subgrid.height {
            return None;
        }
        Some(sy as usize * self.subgrid.width as usize + sx as usize)
    }

    /// 覆盖写方直译（FUN_6f737a70(x,y,gate,val)＝首个 gate 命中平面整字节
    /// 替换；E-0298 事实⑦——gate 位选平面 {1,2,4,8}→plane 0..3，按 plane
    /// 序首个命中者整字节替换后落位）。
    pub fn write_plane_cell(&mut self, sx: u32, sy: u32, gate: u32, val: u8) {
        let Some(i) = self.idx(sx, sy) else {
            return;
        };
        const SHIFTS: [u32; 4] = [0, 8, 16, 24];
        for (plane, &g) in [1_u32, 2, 4, 8].iter().enumerate() {
            if g & gate == 0 {
                continue;
            }
            let shift = SHIFTS[plane];
            let mask = 0xff_u32 << shift;
            self.cells[i] = (self.cells[i] & !mask) | ((val as u32) << shift);
            return;
        }
    }

    /// 计数器装配写（FUN_6f712f50 等价＝E-0252 事实②2 摘要级直译）：
    /// ①`row_flag` 选行（[`COUNT_ROW_FLAGS`] 域）5-bit 饱和增/减；②字节
    /// 装配=`fold(cells,read_gate)&0x88|非零行 flag 集`；③装配字节经
    /// plane0 落格（**回写 gate 未逐＝边界 1**——plane0 承载产品声明）。
    pub fn write_counter_cell(
        &mut self,
        sx: u32,
        sy: u32,
        row_flag: u8,
        inc: bool,
        read_gate: u32,
    ) {
        let Some(i) = self.idx(sx, sy) else {
            return;
        };
        let Some(row) = COUNT_ROW_FLAGS.iter().position(|&f| f == row_flag) else {
            return;
        };
        // ① 行计数 5-bit 饱和增/减。
        let shift = row * 5;
        let cur = (self.counters[i] >> shift) & 0x1f;
        let next = if inc {
            (cur + 1).min(COUNTER_SAT)
        } else {
            cur.saturating_sub(1)
        };
        self.counters[i] = (self.counters[i] & !(0x1f << shift)) | (next << shift);
        // ② 字节装配：非零行 flag 集 | 折叠读保位（0x88=bit3/bit7）。
        let mut flags = 0_u8;
        for (r, &f) in COUNT_ROW_FLAGS.iter().enumerate() {
            if (self.counters[i] >> (r * 5)) & 0x1f != 0 {
                flags |= f;
            }
        }
        let assembled = (fold_coverage_byte(self.cells[i], read_gate) & 0x88) | flags;
        // ③ plane0 落格（回写 gate 未逐＝plane0 承载声明，边界 1）。
        self.cells[i] = (self.cells[i] & !0xff) | assembled as u32;
    }

    /// footprint 逐格戳记（FUN_6f74e120 类 8 臂直译＝全证域）：
    /// 活∧阴影门∧pathing 字节非零→`write_plane_cell(gate=8, stamp|0x80)`
    /// （桶 16 域）；否则→`write_plane_cell(gate=8, 0)`＝清平面（原伪码
    /// uVar5 初值 0、四条件不齐即 0 落格语义）。
    ///
    /// 类 2/4 臂（FUN_6f712f50 计数器域）＝边界 2 沿留不实现——调用方
    /// 可用 [`Self::write_counter_cell`] 显式承载。
    pub fn footprint_stamp_cell(
        &mut self,
        sx: u32,
        sy: u32,
        alive: bool,
        pathing_nonzero: bool,
        stamp: u8,
    ) {
        let val = if alive && pathing_nonzero {
            stamp | PLACEMENT_SHADOW_BIT
        } else {
            0
        };
        self.write_plane_cell(sx, sy, 8, val);
    }

    /// 放置戳记声明 API（R305 沿留①「write_coverage_tile」命名面）：
    /// footprint 位图 SLK 列（沿留取证项）到位前的显式入参承载——坐标/
    /// 活死/pathing/stamp 全显式，零缺省注入。
    pub fn write_coverage_tile(
        &mut self,
        sx: u32,
        sy: u32,
        alive: bool,
        pathing_nonzero: bool,
        stamp: u8,
    ) {
        self.footprint_stamp_cell(sx, sy, alive, pathing_nonzero, stamp);
    }

    /// 全网格折叠读（FUN_6f726960 逐子格直译，E-0298 事实⑦）＝mesh 装配
    /// 字节输入（[`OverlayCoverage`] 域）。
    pub fn coverage_bytes(&self, gate: u32) -> Vec<u8> {
        self.cells
            .iter()
            .map(|&d| fold_coverage_byte(d, gate))
            .collect()
    }

    /// 子格世界坐标（32.0 子格域标度＝[`SUBCELL_WORLD_SCALE`]；子格角点
    /// 世界坐标公式 mesh.rs [`subgrid_corner_world`] 同源）。
    pub fn cell_world(&self, origin: (f32, f32), sx: u32, sy: u32) -> (f32, f32) {
        (
            origin.0 + sx as f32 * SUBCELL_WORLD_SCALE,
            origin.1 + sy as f32 * SUBCELL_WORLD_SCALE,
        )
    }
}
