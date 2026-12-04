//! MDL/MDLX 二进制模型容器与分节解析（E-0235 消费刀·刀1-5/7-12：
//! 装载头+分派表+六节/几何材质相机/节点域键轨/相机键轨/光源/几何集动画/
//! 粒子发射器 1·2/挂接点/条带/碰撞/纹理动画/事件/声音全链转录——**22
//! 分节全臂覆盖**（SNEM/SNDS 语料零样本按体转录+合成面验证）；主菜单
//! 3D 背景点亮前置）。
//!
//! 证据面（零桥消费 e235f/e235i/e235q raw）：
//! - **装载头 `FUN_6f819a80`**：魔数 `0x584c444d`（'MDLX' LE）门；循环读
//!   「标记 dword+节长 u32」→节长越界门→分派 `FUN_6f81b330(节长,模型,报告器)`
//!   →总长越界门；错误面四串在库。
//! - **分派表 `FUN_6f81b330`**：22 等值臂（E-0235 事实③表）+未知标记
//!   Warning 跳段继续（`FUN_6f8ae880` 跳段原语）。
//! - **读原语族 `FUN_6f8ae920/940/980/9a0/aa0/8d0/880`**：f32/vec3×3 字符串
//!   n 字节定长（NUL 填充）/跳段——本面以字节游标转录。
//! - **分节处理器**（全链转录节）：VERS `FUN_6f820240`（len==4，u32）；
//!   MODL `FUN_6f8227b0`（len==0x174；名[0x50]+路径[0x104]+f32+vec3×2+u32）；
//!   SEQS `FUN_6f8259b0`（0x84/记录：名[0x50]+u32×2+f32+u32+f32+u32+f32+
//!   vec3×2）；GLBS `FUN_6f825940`（len%4==0，n×u32）；TEXS `FUN_6f826800`
//!   （0x10c/记录：u32+路径[0x104]+u32）；PIVT `FUN_6f833050`（0xc/记录
//!   vec3）。原版错误串（含 VERX/TXTX/SEQX/GLBX/MODX 讹拼——原版原文如此）
//!   在库，本面错误枚举语义等价承载。
//! - **刀5 相机键轨**（FUN_6f837b10 全链，e235q raw）：定长头 0x78+
//!   KCTR/KTTR（dim3，FUN_6f81bd40）/KCRL/KCVS（dim1，FUN_6f833320/
//!   6f826dc0）子块族——KCVS 四字符=asm 常量 0x5356434b 字节序。
//! - **刀7 光源**（FUN_6f8319f0 节体+FUN_6f831740 读体，e235i/e235q
//!   raw）：`[incl][gen 核][type u32][6×f32][v>699 环境光四元]`+KLAI/
//!   KLBI（dim1）/KLAC/KLBC（dim3）/KLAS/KLAE/KLAV（dim1）子块族。
//! - **刀8 几何集动画**（FUN_6f82dd50 节体+FUN_6f82bd70 读体，e235i/
//!   e235q raw）：无 gen 核 `[incl][alpha][flags][color][geosetId]`+
//!   KGAC（dim3）/KGAO（dim1）子块族（读体调用点原版不检返 0）。
//! - **刀9 粒子发射器 2**（FUN_6f836d80 节体+FUN_6f836840 读体，e235i/
//!   e235q raw）：gen 核+171B 尾+KP2R/L/E/G/N/S/W/V（dim1）子块族。
//! - **刀10 挂接点/粒子发射器 1**（FUN_6f832be0/6f832ad0+FUN_6f834910/
//!   6f834630，e235i/e235q raw）：ATCH=gen 核+`[路径 0x104][u32]`+
//!   KATV；PREM=gen 核+284B 尾（4f32+路径 0x104+2f32）+KPLN/KPEE/
//!   KPEG/KPEL/KPES/KPLT/KPEV（dim1）。
//! - **刀11 条带/碰撞形状**（FUN_6f83b730/6f83b440+FUN_6f839920，e235i/
//!   e235q raw）：RIBB=gen 核+52B 尾+KRCO（dim3）/KRHA/KRHB/KRAL/KRVS/
//!   KRTX（整型族）子块；CLID=**无 incl 无子块**gen 核直读+shape 四型。
//! - **刀12 容器收尾**（FUN_6f82a1c0/6f8387e0/6f83c390/6f83cf00，ac 班
//!   raw）：TXAN=无 gen `[incl]`+KTAR（dim4）/KTAS/KTAT；EVTS=gen+
//!   恰一 KEVT 纯帧轨；SNDS=定长 0x110+整除门（SNDX 讹拼）；SNEM=gen+
//!   恰一 KSEK 整型值轨（零语料合成验证）。
//! - **刀4 节点域**（E-0235 事实⑦/e235q raw）：gen-object 核
//!   `FUN_6f81d7b0`（定长头 0x60+KGSC/KGTR/KGRT 子块族+未知跳段）；键轨
//!   读体族 `FUN_6f81bb20`（KGRT dim4）/`6f81bc30`（KGSC dim3）/`6f81bd40`
//!   （KGTR dim3）；BONE `FUN_6f82f6e0`（gen+尾双 u32）/HELP `FUN_6f832300`
//!   （纯 gen）。
//! - **容器级区间承载**：真未知标记（Warning 跳段语义；全语料直方图零
//!   出现）——**22 分节全臂已转录**（SNEM/SNDS 零样本按体+合成面）。
//!
//! 原版对象域布局（+0x3a8 版本/+0xdc4 材质数等偏移）不进本面——本面是
//! **容器+分节数据模型**（产品消费形），运行期对象域归后续刀。

pub use camera::Camera;
pub use container::parse;
pub use emitters::{ParticleEmitter1, ParticleEmitter2, RibbonEmitter};
pub use error::MdlxError;
pub use events::{EventObject, SoundEmitterNode, SoundNotification};
pub use mesh::{
    FlipbookKey, FlipbookTrack, Geoset, GeosetAnimation, Material, MaterialLayer, TextureAnimation,
};
pub use nodes::{
    AttachmentNode, BoneNode, CollisionShape, GenObject, LightNode, NodeKind, NodeRegistryEntry,
};
pub use tracks::{KeyFrameF32, KeyTrackF32};

mod camera;
mod container;
mod emitters;
mod error;
mod events;
mod layer_tracks;
mod mesh;
mod nodes;
mod reader;
mod tracks;

/// 分节标记（22 等值臂全表；`Unknown` 载原始 dword——Warning 跳段语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionTag {
    Vers,
    Modl,
    Seqs,
    Glbs,
    Mtls,
    Texs,
    Txan,
    Geos,
    Geoa,
    Bone,
    Help,
    Atch,
    Pivt,
    Prem,
    Pre2,
    Lite,
    Ribb,
    Clid,
    Snem,
    Snds,
    Evts,
    Cams,
    Unknown(u32),
}

impl SectionTag {
    /// 标记 dword（档内字节序 LE）→ 枚举（`FUN_6f81b330` 等值臂转录）。
    pub fn from_u32(v: u32) -> Self {
        match v {
            0x5352_4556 => SectionTag::Vers, // "VERS"
            0x4c44_4f4d => SectionTag::Modl, // "MODL"
            0x5351_4553 => SectionTag::Seqs, // "SEQS"
            0x5342_4c47 => SectionTag::Glbs, // "GLBS"
            0x534c_544d => SectionTag::Mtls, // "MTLS"
            0x5358_4554 => SectionTag::Texs, // "TEXS"
            0x4e41_5854 => SectionTag::Txan, // "TXAN"
            0x534f_4547 => SectionTag::Geos, // "GEOS"
            0x414f_4547 => SectionTag::Geoa, // "GEOA"
            0x454e_4f42 => SectionTag::Bone, // "BONE"
            0x504c_4548 => SectionTag::Help, // "HELP"
            0x4843_5441 => SectionTag::Atch, // "ATCH"
            0x5456_4950 => SectionTag::Pivt, // "PIVT"
            0x4d45_5250 => SectionTag::Prem, // "PREM"
            0x3245_5250 => SectionTag::Pre2, // "PRE2"
            0x4554_494c => SectionTag::Lite, // "LITE"
            0x4242_4952 => SectionTag::Ribb, // "RIBB"
            0x4449_4c43 => SectionTag::Clid, // "CLID"
            0x4d45_4e53 => SectionTag::Snem, // "SNEM"
            0x5344_4e53 => SectionTag::Snds, // "SNDS"
            0x5354_5645 => SectionTag::Evts, // "EVTS"
            0x534d_4143 => SectionTag::Cams, // "CAMS"
            other => SectionTag::Unknown(other),
        }
    }

    /// 四字符标记（显示面；`Unknown` 原样 dword）。
    pub fn label(self) -> String {
        match self {
            SectionTag::Unknown(v) => format!("0x{v:08x}"),
            _ => {
                let v = self.to_u32().unwrap_or(0);
                v.to_le_bytes().iter().map(|&b| b as char).collect()
            }
        }
    }

    fn to_u32(self) -> Option<u32> {
        Some(match self {
            SectionTag::Vers => 0x5352_4556,
            SectionTag::Modl => 0x4c44_4f4d,
            SectionTag::Seqs => 0x5351_4553,
            SectionTag::Glbs => 0x5342_4c47,
            SectionTag::Mtls => 0x534c_544d,
            SectionTag::Texs => 0x5358_4554,
            SectionTag::Txan => 0x4e41_5854,
            SectionTag::Geos => 0x534f_4547,
            SectionTag::Geoa => 0x414f_4547,
            SectionTag::Bone => 0x454e_4f42,
            SectionTag::Help => 0x504c_4548,
            SectionTag::Atch => 0x4843_5441,
            SectionTag::Pivt => 0x5456_4950,
            SectionTag::Prem => 0x4d45_5250,
            SectionTag::Pre2 => 0x3245_5250,
            SectionTag::Lite => 0x4554_494c,
            SectionTag::Ribb => 0x4242_4952,
            SectionTag::Clid => 0x4449_4c43,
            SectionTag::Snem => 0x4d45_4e53,
            SectionTag::Snds => 0x5344_4e53,
            SectionTag::Evts => 0x5354_5645,
            SectionTag::Cams => 0x534d_4143,
            SectionTag::Unknown(_) => return None,
        })
    }
}

/// MODL 头（0x174 记录；`FUN_6f8227b0` 字段序）。
#[derive(Debug, Clone, PartialEq)]
pub struct ModelHeader {
    /// 名（0x50 定长串）。
    pub name: String,
    /// 路径/源档名（0x104 定长串；语料常空）。
    pub path: String,
    /// 标量 float（→对象域 +0x3a0；语义未证——如是数值原样承载）。
    pub scalar: f32,
    /// 包围盒低角（vec3）。
    pub bounds_min: [f32; 3],
    /// 包围盒高角（vec3）。
    pub bounds_max: [f32; 3],
    /// 尾 u32（→+0x3a4；语料 MainMenu3d=150；语义未证）。
    pub trailing: u32,
}

/// 序列（0x84 记录；`FUN_6f8259b0` 字段序）。
#[derive(Debug, Clone, PartialEq)]
pub struct Sequence {
    pub name: String,
    /// 帧区间 [start, end)。
    pub interval: (u32, u32),
    pub move_speed: f32,
    /// 非循环旗（语料 Morph Alternate=1）。
    pub non_looping: u32,
    pub rarity: f32,
    pub sync_point: u32,
    /// 范围 extent。
    pub extent: f32,
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
}

/// 贴图（0x10c 记录；`FUN_6f826800` 字段序）。
#[derive(Debug, Clone, PartialEq)]
pub struct Texture {
    /// 可替换 ID（0=常规路径贴图）。
    pub replaceable: u32,
    /// 路径（0x104 定长串；语料小写反斜杠形）。
    pub path: String,
    /// 旗标（语料 3=平铺族；语义面归材质/渲染刀）。
    pub flags: u32,
}

/// 分节区间（容器级；全节入表——子读体未取证节按载荷区间保留）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SectionSpan {
    pub tag: SectionTag,
    /// 载荷字节区间 [start, end)（档内绝对偏移）。
    pub start: usize,
    pub end: usize,
}

/// 解析产物。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MdlxModel {
    /// VERS u32（语料 800）。
    pub version: Option<u32>,
    pub header: Option<ModelHeader>,
    pub sequences: Vec<Sequence>,
    pub global_sequences: Vec<u32>,
    pub textures: Vec<Texture>,
    /// 骨架点（0xc/记录 vec3）。
    pub pivots: Vec<[f32; 3]>,
    /// 全分节表（含已转录节的载荷区间；声明序）。
    pub sections: Vec<SectionSpan>,
    /// 刀2 面：几何集/材质/相机。
    pub geosets: Vec<Geoset>,
    pub materials: Vec<Material>,
    pub cameras: Vec<Camera>,
    /// 刀4 面：骨节点（BONE）/辅助节点（HELP）。
    pub bones: Vec<BoneNode>,
    pub helpers: Vec<GenObject>,
    /// 刀7 面：光源节点（LITE）。
    pub lights: Vec<LightNode>,
    /// 刀8 面：几何集动画（GEOA）。
    pub geoset_animations: Vec<GeosetAnimation>,
    /// 刀9 面：粒子发射器 2（PRE2）。
    pub particle_emitters2: Vec<ParticleEmitter2>,
    /// 刀10 面：挂接点（ATCH）/粒子发射器 1（PREM）。
    pub attachments: Vec<AttachmentNode>,
    pub particle_emitters1: Vec<ParticleEmitter1>,
    /// 刀11 面：条带发射器（RIBB）/碰撞形状（CLID）。
    pub ribbon_emitters: Vec<RibbonEmitter>,
    pub collision_shapes: Vec<CollisionShape>,
    /// 刀12 面：纹理动画（TXAN）/事件对象（EVTS）/声音通知（SNDS）/
    /// 声音发射器（SNEM）。
    pub texture_animations: Vec<TextureAnimation>,
    pub events: Vec<EventObject>,
    pub sounds: Vec<SoundNotification>,
    pub sound_emitters: Vec<SoundEmitterNode>,
}
