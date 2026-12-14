//! 覆盖层 GPU 通道：模型带覆盖层几何+逐桶纹理绘制（E-0252 装配面+
//! E-0282 R1′ 收口消费，C2 首刀，2026-11-19）。
//!
//! 证据链（可执行转录面）：
//! - **E-0252 事实④（地面重建 FUN_6f7178d0）**：覆盖层顶点=**PTYP=2
//!   24B wire** `{C3Vector pos + 三 dword（角点 rec+0x10/+0x14/+0x18）}`
//!   （[`pack_geoset_vertex24`] 单源）；**≤20 桶索引分组**
//!   （FUN_6f771ab4(表,0x10,0x20,ctor,dtor)）；**逐桶注册绘制**
//!   `FUN_6f12a6a0(0,verts,0,3,idx,count,桶纹理[i],2,9,−1,0) × ≤20 桶`
//!   ——param_7=桶纹理=FUN_6f703410 逐桶 20 取（Ordinal_403 名
//!   s__PAUHTEXTURE），param_9=纹理/材质 id 入口（E-0282 四期 J）。
//! - **E-0282 五期 M（FUN_6f718a70 地面网格生产体）**：quad 三角剖分
//!   `{i,i+1,i+2, i+2,i+1,i+3}`（本通道索引序直译）；角点 z=层偏移修正
//!   后高度；UV 域=世界 xy（逐 tile UV 映射=R-G1 沿留——本验证面=中心
//!   纹素采样，见下）。
//! - **E-0252 ②（桶判别）**：`bucket_of_coverage_byte[_dirty]`
//!   （terrain_blend 单源；覆盖字节=FUN_6f726960 抽取域——**E-0298 收口**：
//!   w3e 写方假说证伪，装载字节源=war3map.wpm 位映射
//!   [`overlay_coverage_from_wpm`]；运行期戳记域=footprint/blight）。
//! - **E-0268 面②/E-0249**：两层 z 分离常量对——覆盖层 `+2.0`
//!   （[`OVERLAY_Z_OFFSET`] ground_pass 单源）/cell pass `+2.5`；
//!   「cell 地面 pass=纯色」定谳维持（本通道=非 cell pass 贴图）。
//! - **E-0282 四期 J（R1′ 收口）**：tile BLP 渲染期消费=模型带覆盖层
//!   （FUN_6f7374a0 viewcell+0x64≠0 支）+cliff/水/过渡显式纹理带——
//!   本通道承载前者；viewcell 组织域沿留（全网格桶组织=验证面承载）。
//!
//! 工程绑定（验证面，不冒充原版）：
//! 1. xy=格点坐标→NDC（terrain_textured 同约定；世界位解码
//!    （rec 位域双轴 −98304）=FUN_6f718a70 证据，本面不投影）。
//! 2. 一个 tile 单元在离屏目标占 1 像素；UV=槽纹理中心纹素（E-0252 ③
//!    采样契约下的精确性承载；LINEAR 档纹素中心退化）。SKIP/未绑定桶
//!    =保持 clear（oracle 基线=零色——GPU 侧 clear 须传黑）。
//! 3. 纯色特桶（0x10..0x13）纹理=色 dword **LE 三字节**+α 字节原值直存
//!    填充画布（通道序显示解释=设备端语义沿留，terrain_blend 同边界）。
//! 4. 桶索引域=u32（引擎 u16 分组=装载组织锚注记；wgpu Uint32 验证面）。
//! 5. 桶号随顶点 wire 传递（flat 路由）；桶间互斥（覆盖字节→单桶）、
//!   绘制序=引擎逐桶序 0..19（不透明单写，序不改变结果）。

use super::ground_pass::OVERLAY_Z_OFFSET;
use super::terrain_art::TerrainTexturePayload;
use super::terrain_blend::{
    bucket_of_coverage_byte, bucket_of_coverage_byte_dirty, bucket_texture_spec,
    pack_geoset_vertex24, terrain_sampler_descriptor, BUCKET_SKIP,
};
use super::terrain_mesh::{cell_of_index, TerrainMesh};
use super::terrain_textured::{payload_canvas_assembly, CanvasAssembly, TerrainTexturedGpuError};

// ── 常量锚（E-0252 事实④/E-0282 四期 J·五期 M） ──

/// 地面重建编排体（ctx+0x970&4 门；覆盖层装配面）。
pub const FN_GROUND_REBUILD: u32 = 0x6f71_78d0;
/// 地面网格生产体（E-0282 五期 M：四带输出+三角剖分）。
pub const FN_GROUND_MESH_PRODUCER: u32 = 0x6f71_8a70;
/// 桶索引分组体（E-0252 事实④：`(表,0x10,0x20,ctor,dtor)`）。
pub const FN_BUCKET_GROUP: u32 = 0x6f77_1ab4;
/// geoset 注册站（E-0282 四期 J：param_9=桶纹理/材质 id 入口）。
pub const FN_GEOSET_REGISTER: u32 = 0x6f12_a6a0;
/// 桶纹理表逐桶取值体（Ordinal_403 名 s__PAUHTEXTURE）。
pub const FN_BUCKET_TEX_TABLE: u32 = 0x6f70_3410;
/// 覆盖层桶数上限（E-0252 事实④：≤20 桶=0..15 常规+0x10..0x13 特桶）。
pub const OVERLAY_BUCKET_COUNT: usize = 20;

// ── 装配面（E-0252 事实④ + E-0282 五期 M 直译） ──

/// 覆盖层顶点（PTYP=2 24B wire：pos3f+角点 rec+0x10/14/18 12B）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverlayVertex {
    /// 顶点位置（z=角点高度+2.0 分离偏移）。
    pub pos: [f32; 3],
    /// 角点 rec+0x10/+0x14/+0x18 12B 直拷（法线域——首写体=R3′ 沿留，
    /// 调用方供给）。
    pub corner_attr: [u8; 12],
}

impl OverlayVertex {
    /// PTYP=2 24B wire（terrain_blend 单源）。
    pub fn wire24(&self) -> [u8; 24] {
        let mut extra = [0u32; 3];
        for (i, chunk) in self.corner_attr.chunks_exact(4).enumerate() {
            extra[i] = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        }
        pack_geoset_vertex24(self.pos, extra)
    }
}

/// 覆盖字节面（子格覆盖网格 w3e 写方未证——E-0249 R6；显式输入承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayCoverage {
    /// 逐 tile 覆盖字节（FUN_6f726960 抽取域；len=格网 tile 数）。
    pub bytes: Vec<u8>,
    /// 替代支门（ctx+0x972 bit0≠0 ∨ DAT_6fb6a628≠0——运行态显式供给）。
    pub alternate: bool,
    /// 脏区版（true=FUN_6f725150 字节版/false=FUN_6f7250b0 dword 版）。
    pub dirty_version: bool,
}

impl OverlayCoverage {
    /// 单 tile 桶判别（两版判别体单源分派）。
    pub fn bucket_of(&self, tile: usize) -> u32 {
        let byte = self.bytes[tile];
        if self.dirty_version {
            bucket_of_coverage_byte_dirty(byte, self.alternate)
        } else {
            bucket_of_coverage_byte(byte, self.alternate)
        }
    }
}

// ── 子模块注记：覆盖字节源、CPU 装配、桶纹理计划与 GPU 通道各自成文件；常量锚、顶点与覆盖字节结构留根 ──
// 逐块提交（E-0299 事实①②）：门/序/句柄槽与逐块 GPU 资源表各自成文件。
mod block_gpu;
mod block_pass;
mod block_resources;
mod coverage_source;
mod gpu;
mod mesh;
mod placement;
mod plan;

pub use block_gpu::*;
pub use block_pass::*;
pub use block_resources::*;
pub use coverage_source::*;
pub use gpu::*;
pub use mesh::*;
pub use placement::*;
pub use plan::*;
