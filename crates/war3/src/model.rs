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

use std::fmt;

mod layer_tracks;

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

// ─────────────────────────
// 刀2：GEOS/MTLS/CAMS 全链转录（E-0235 补录 q..u 消费；主菜单场景首点灯前置）
// ─────────────────────────

/// 几何集（GEOS 内块族转录：FUN_6f82dc70→6f82de30 子块表→五读体+
/// FUN_6f82bd00 组段+FUN_6f82be60 UVAS；真档 MainMenu3d.mdx 33 集精确耗尽验证）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Geoset {
    /// VRTX：顶点位置（n×vec3）。
    pub positions: Vec<[f32; 3]>,
    /// NRMS：法线（n×vec3；与顶点等长）。
    pub normals: Vec<[f32; 3]>,
    /// PTYP：图元类型表（FUN_6f0f1370 提交站 case 0..5 消费面）。
    pub primitive_types: Vec<u32>,
    /// PCNT：每组索引数。
    pub primitive_counts: Vec<u32>,
    /// PVTX：面索引（u16；FUN_6f828d40 族 a980=×2 读体）。
    pub indices: Vec<u16>,
    /// GNDX：每顶点矩阵（骨）索引 u8（FUN_6f0f1370 蒙皮站字节消费实证）。
    pub matrix_indices: Vec<u8>,
    /// MTGC 数组（GEOS 定序表记录容器 +0x70，引擎标签 "group matrix counts"）。
    /// **归属勘正（2026-11-26 w44④ 对账）**：`FUN_6f749c10` 的组环**不读**本数组
    /// （其 `+0x58` 读的是 PCNT@+0x50——定序表字节钉 `e0300-w44d-static-pins-probe.py`；
    /// 原注「FUN_6f749c10 doc+0x58 ×4 步读」作废）。下述切片规则系本 crate 的
    /// 组链模型（E-0235 组链刀），非 FUN_6f749c10 语义。
    pub matrix_group_counts: Vec<u32>,
    /// MATS 数组（GEOS 定序表记录容器 +0x80，引擎标签 "matrices"；字段旧名
    /// `material_slots` 系误读勘正）。本 crate 组链模型：组 i 员=
    /// `matrix_nodes[off..off+matrix_group_counts[i]]`，运行偏移逐组累加；
    /// `FUN_6f749c10` 的 `+0x68` 读的是 PVTX@+0x60（同上归属勘正）。
    pub matrix_nodes: Vec<u32>,
    /// 尾直读段（FUN_6f82dc70 体：u32×3+f32+vec3×2）。**首 u32=材质索引**
    /// （写域 +0x90；三源定谳：消费体 FUN_6f749c10 `geoset[+0x90]×0xa4+
    /// 材质数组`+ROC 档 33 集 {0..30}<31 材质+_exp 档 18 集全<14——
    /// E-0235 刀3 定谳；早前「≠materialId 证伪」系快查脚本漏跳 MATS 载荷
    /// 的勘误在案）。
    pub tail: ([u32; 3], f32, [f32; 3], [f32; 3]),
    /// 组范围段（FUN_6f82bd00：`[count][n×(f32,vec3,vec3)]`，文件序 f32 在前；
    /// 存入记录 +0xb8 数组，内存布局 {+0 vec3,+0xc vec3,+0x18 f32}——2026-11-26
    /// w44④ 对账回读：E-0300 增补七 S 节「VRTX 0x1c/顶点交织」读法与之不符，
    /// 勘正候选归 E-0300 归属窗）。
    pub group_extents: Vec<(f32, [f32; 3], [f32; 3])>,
    /// UVAS：每集 UV（f32×2/顶点；FUN_6f8aeb40 读体+真档 3024=378×8 定宽）。
    pub uv_sets: Vec<Vec<[f32; 2]>>,
}

impl Geoset {
    /// 材质索引（尾首 u32；三源定谳见 `tail` 注记）。
    pub fn material_index(&self) -> u32 {
        self.tail.0[0]
    }

    /// 矩阵组切片族（**本 crate 组链模型**：组 i 员=
    /// `matrix_nodes[off..off+matrix_group_counts[i]]`，偏移逐组累加——
    /// 2026-11-26 w44④ 对账勘正：非 `FUN_6f749c10` 语义，其组环读 PTYP/PCNT/
    /// PVTX，见 `matrix_group_counts` 字段注）。
    /// `sum(MTGC) != MATS 数`＝表失配（语料三模型 54 集全等；失配=调用方
    /// 结构化拒绝面）。
    pub fn matrix_groups(&self) -> Option<Vec<&[u32]>> {
        let mut off = 0usize;
        let mut groups = Vec::with_capacity(self.matrix_group_counts.len());
        for &size in &self.matrix_group_counts {
            let size = size as usize;
            let end = off.checked_add(size)?;
            let slice = self.matrix_nodes.get(off..end)?;
            groups.push(slice);
            off = end;
        }
        if off != self.matrix_nodes.len() {
            return None;
        }
        Some(groups)
    }
}

/// 整数族键（KMTF 翻页轨帧）：`{time u32, 值 u32}`——值＝TEXS 纹理号的位型承载
/// （文件 dim1 键轨模板；E-0303 第 56 轮事实⑯、第 61 轮事实㉗）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlipbookKey {
    pub time: u32,
    pub value: u32,
}

/// KMTF 层纹理翻页轨（E-0303 第 61 轮落码契约 10）：引擎记录构造体把文件线型恒置 0
/// （`FUN_6f780a70@0x6f780aaa`）、整数插值体是 `ret 0x10` 空桩（事实㉙）⇒ 线型不进记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlipbookTrack {
    /// 0xffffffff=非全局序列；否则 GLBS 下标（消费语义见 `render::layer_anim`）。
    pub global_seq_id: u32,
    pub keys: Vec<FlipbookKey>,
}

/// 材质层（FUN_6f828c60 体转录：incl+6 字段＋子块族〔KMTF 翻页轨与 KMTA 层 alpha 轨经
/// [`layer_tracks`] 解析；其余子块跳段〕）。
///
/// 文件序→内存偏移（2026-11-26 w44④ 对账回读，raw e235r/e235q；`FUN_6f828c60`
/// 顺序读流）：`[incl][→+0x00][→+0x04][→+0x08 纹理下标][→+0x24]
/// [→+0x28 UV 集 id][→+0x44 f32]`，定长 0x1C 后＝`[KMTF][count][lineType]
/// [globalSeqId]`＋`{time, u32 纹理号}`×count（E-0303 第 61 轮事实㉝；真档字节
/// 核对＝`ocean_h` 30 键）。**字段语义（E-0303 事实㉕㊲㊹，2026-11-28 M2 刀②定读）**：
/// 层 `+0x24`＝**纹理动画号**（0xffffffff＝无；装载期 `FUN_6f13ca00@0x6f13caf0`
/// 写进趟记录 `+0xc`，层标签体 `FUN_6f13c270` 据此定标签 10／12）、层 `+0x28`＝
/// **UV 集 id**（`@0x6f13cb3d` 写进趟记录 `+0x14`，旗标 bit1 时取 −1；
/// `FUN_6f749c10` asm 0x6f749efd 亦读层 +0x28 选 `UVAS` 集）。旧名 `uv_slot`／
/// `alpha_u32` 系刀2 字段错位；为不扰动既有字面量构造点，字段名保持，正读法经
/// [`MaterialLayer::uv_set_id`]／[`MaterialLayer::tex_anim_id`] 取。
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialLayer {
    pub filter_mode: u32,
    pub shading_flags: u32,
    /// TEXS 贴图下标（层 +0x08）。
    pub texture_id: u32,
    /// 层 +0x24 域＝纹理动画号（文件第 4 u32；旧名 `uv_slot`——**不是** UV 集 id，
    /// 正读法见 [`Self::tex_anim_id`]）。
    pub uv_slot: u32,
    /// 层 +0x28 域＝UV 集 id（文件第 5 u32；旧名 `alpha_u32`——正读法见
    /// [`Self::uv_set_id`]）。
    pub alpha_u32: u32,
    pub alpha_f32: f32,
    /// KMTF 层纹理翻页轨（层 +0xc 轨；E-0303 契约 10）。None＝层无 KMTF 子块。
    pub flipbook: Option<FlipbookTrack>,
    /// KMTA 层 alpha 键轨（层 +0x2c 轨；E-0303 契约 8 解析侧——与 KGAO 同读体的
    /// dim1 标量轨，线型 0..3 同通用轨，线型>1 带切线）。None＝层无 KMTA 子块。
    pub alpha_track: Option<KeyTrackF32>,
}

impl MaterialLayer {
    /// 层 +0x28＝UV 集 id（`FUN_6f749c10` asm 0x6f749efd–0x6f749f23 据此取
    /// `UVAS[集]` 逐顶点 UV；E-0303 事实㊲：装载期同值写进趟记录 `+0x14`）。
    pub fn uv_set_id(&self) -> u32 {
        self.alpha_u32
    }

    /// 层 +0x24＝纹理动画号（0xffffffff＝无；E-0303 事实㉕㊲㊹——模型 TXAN 表下标）。
    pub fn tex_anim_id(&self) -> u32 {
        self.uv_slot
    }

    /// 层 +0x24 域原值（＝[`Self::tex_anim_id`]；保留旧访问器名）。
    pub fn field_24(&self) -> u32 {
        self.uv_slot
    }
}

/// 材质（FUN_6f828d40 体：incl+2 字段+LYRS{count,n×层}；层内非键轨块跳段）。
#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    pub priority: u32,
    pub flags1: u32,
    pub layers: Vec<MaterialLayer>,
}

/// 相机（FUN_6f837b10 体：`[incl][名 0x50][pos vec3][f32×3][target vec3]`
/// 定长头 0x78+KCTR/KTTR（dim3）/KCRL/KCVS（dim1）子块族+未知跳段〔刀5
/// 全链转录〕；E-0189 契约=模型相机节点）。三 f32 语义（E-0295 事实⑱⑳：
/// 转换站 `FUN_6f13f240` 把节点三浮点零换算写入 `CCamera` 轨——**字段名
/// 2026-11-25 勘正**：旧 `unknown_f32`/`far_z_hint` 系语义未证时的占位名）：
/// 节点 +0x5c=**fov**（轨 #4 → +0x114）、+0x60=**far**（轨 #2 → +0xac）、
/// +0x64=**near**（轨 #3 → +0xcc）；运行期对合=E-0297 运行期注记三
/// （`_exp` 相机 +0xac=70000.0/+0xcc=331.0）。
#[derive(Debug, Clone, PartialEq)]
pub struct Camera {
    pub name: String,
    pub position: [f32; 3],
    /// 视场角（E-0189 FieldOfView 域；节点 +0x5c，零换算）。
    pub fov: f32,
    /// 远裁剪（节点 +0x60，零换算；`_exp` 真档 70000.0）。
    pub far_clip: f32,
    /// 近裁剪（节点 +0x64，零换算；`_exp` 真档 331.0/基档 500.0）。
    pub near_clip: f32,
    pub target: [f32; 3],
    /// KCTR 位移键轨（dim3；FUN_6f81bd40 消费面——「translation keys」错串）。
    pub translation: Option<KeyTrackF32>,
    /// KTTR 目标位移键轨（dim3——「target translation keys」）。
    pub target_translation: Option<KeyTrackF32>,
    /// KCRL roll 键轨（dim1；FUN_6f833320 消费面——「roll keys」）。
    pub roll: Option<KeyTrackF32>,
    /// KCVS 可见性键轨（dim1；FUN_6f826dc0 消费面——「visibility keys」；
    /// 四字符=asm 常量 0x5356434b 的 LE 字节序「KCVS」）。
    pub visibility: Option<KeyTrackF32>,
}

// ─────────────────────────
// 刀4：节点域+键轨（E-0235 事实⑦ 消费；动画面解析半边）
// ─────────────────────────

/// 浮点族键轨帧（模板族同构转录：`{time u32, dim×f32[, inTan+outTan 当
/// lineType>1]}`；文件记录步长 dim4=0x14/0x34、dim3=0x10/0x28——
/// FUN_6f81bb20（KGRT）/6f81bc30（KGSC）/6f81bd40（KGTR）读体）。
#[derive(Debug, Clone, PartialEq)]
pub struct KeyFrameF32 {
    pub time: u32,
    /// 值（KGTR/KGSC dim3、KGRT dim4）。
    pub values: Vec<f32>,
    /// 切线（lineType>1 时 in+out 连排，len=2×dim；否则空）。
    pub tangents: Vec<f32>,
}

/// 浮点族键轨（`[count u32][lineType u32][globalSeqId u32]`+帧；
/// count==0 或步长×count 越节余量=读体返 0→节错误面。运行期帧槽步长
/// dim4=0xd dword/dim3=10 dword 属分配族 FUN_6f81e5d0/e690/e740，不入
/// 解析面）。
#[derive(Debug, Clone, PartialEq)]
pub struct KeyTrackF32 {
    pub line_type: u32,
    /// 0xffffffff=非全局序列；否则 GLBS 下标（消费语义归动画面）。
    pub global_seq_id: u32,
    pub frames: Vec<KeyFrameF32>,
}

impl KeyTrackF32 {
    /// 维数（首帧值宽；KGTR/KGSC=3、KGRT=4；count==0 为错误面不入产物）。
    pub fn dim(&self) -> usize {
        self.frames.first().map_or(0, |f| f.values.len())
    }
}

/// 节点（gen-object 核 FUN_6f81d7b0：`[len u32 含自身][name 0x50]
/// [objectId][parentId][flags]`+子块族{KGSC/KGTR/KGRT/未知跳段}；
/// HELP/BONE/CLID/SNEM/EVTS/LITE/RIBB/PRE2/PREM/ATCH 十节共用——本刀
/// 转录 BONE/HELP 面，余节沿留区间承载）。
#[derive(Debug, Clone, PartialEq)]
pub struct GenObject {
    pub name: String,
    pub object_id: u32,
    /// 0xffffffff=根（真档首族实测）；父域=节点拓扑。
    pub parent_id: u32,
    pub flags: u32,
    /// KGTR 位移（dim3）。
    pub translation: Option<KeyTrackF32>,
    /// KGRT 旋转（dim4 四元数）。
    pub rotation: Option<KeyTrackF32>,
    /// KGSC 缩放（dim3）。
    pub scale: Option<KeyTrackF32>,
}

/// 骨节点（FUN_6f82f6e0：gen 核+尾双 u32→运行期 bone+0xa4/+0xa8；尾语义
/// 未证=原样承载；id 表注册面 FUN_6f81d900(index, 0x30000000)）。
#[derive(Debug, Clone, PartialEq)]
pub struct BoneNode {
    pub node: GenObject,
    /// 尾双 u32（节体层；真档 MainMenu3d 首骨 [0xffffffff;2]）。
    pub tail: [u32; 2],
}

/// 光源节点（FUN_6f831740 体：gen 核+`[type u32][6×f32][v>699 追加环境光
/// 四元]`+KLAI/KLBI（dim1「intensity」）/KLAC/KLBC（dim3「color」）/
/// KLAS/KLAE（dim1「attenstart/attenend」）/KLAV（dim1「visibility」）
/// 子块族；LITE 节体 FUN_6f8319f0 注册 typeId 0x20000000，运行期槽
/// 0x178 步长）。
#[derive(Debug, Clone, PartialEq)]
pub struct LightNode {
    pub node: GenObject,
    pub light_type: u32,
    /// 六 f32（域序 +0xc0/+0xdc/+0x100/+0xfc/+0xf8/+0x11c；真档模式
    /// [80,200,r,g,b,强度带]——语义细分未证=原样承载）。
    pub floats: [f32; 6],
    /// v>699 环境光四元（零售 800 恒在；真档 [1,1,1,0]）。
    pub ambient: Option<[f32; 4]>,
    /// KLAI（dim1；FUN_6f82fd50「intensity keys」）。
    pub intensity: Option<KeyTrackF32>,
    /// KLBI（dim1；同读体）。
    pub intensity_b: Option<KeyTrackF32>,
    /// KLAC（dim3；FUN_6f82ab80「color keys」）。
    pub color: Option<KeyTrackF32>,
    /// KLBC（dim3；同读体）。
    pub color_b: Option<KeyTrackF32>,
    /// KLAS（dim1；FUN_6f82fc40「attenstart keys」）。
    pub atten_start: Option<KeyTrackF32>,
    /// KLAE（dim1；同读体「attenend keys」）。
    pub atten_end: Option<KeyTrackF32>,
    /// KLAV（dim1；FUN_6f826dc0「visibility keys」——与 KCVS 同读体）。
    pub visibility: Option<KeyTrackF32>,
}

/// 几何集动画（GEOA：FUN_6f82dd50 节体+FUN_6f82bd70 读体——**无 gen 核**：
/// `[incl][alpha f32][flags u32][color vec3][geosetId u32]`+KGAC（dim3
/// 色，FUN_6f82ab80=与 KLAC 同读体）/KGAO（dim1 alpha，FUN_6f826dc0=与
/// KCVS/KLAV 同读体）子块族。原版对键轨读体返 0 调用点不检（无逐键错误
/// 串）——本面按结构化错误等价承载（有效档行为恒等）。
#[derive(Debug, Clone, PartialEq)]
pub struct GeosetAnimation {
    pub alpha: f32,
    pub flags: u32,
    /// 静态色（真档字节定标带：0.505882=129/255 等——模式注记非断言）。
    pub color: [f32; 3],
    /// 关联几何集下标（真档 5..32<33 全落界内）。
    pub geoset_id: u32,
    /// KGAC 色键轨（dim3）。
    pub color_track: Option<KeyTrackF32>,
    /// KGAO alpha 键轨（dim1）。
    pub alpha_track: Option<KeyTrackF32>,
}

/// 粒子发射器 2（PRE2：FUN_6f836d80 节体+FUN_6f836840 读体——gen 核+
/// 171B 尾（8×f32+4×u32+11×f32〔2 独立+3×vec3〕+3 字节+3×f32+12×u32+
/// 4×u32）+KP2R「variation」/KP2L「latitude」/KP2E「emission rate」/
/// KP2G「gravity」/KP2N「length」/KP2S「speed」/KP2W「width」（均 dim1，
/// FUN_6f833320）/KP2V「visibility」（dim1，FUN_6f826dc0）子块族；id 表
/// 注册 typeId 0x80000000。尾字段语义细分未证=原样承载。
#[derive(Debug, Clone, PartialEq)]
pub struct ParticleEmitter2 {
    pub node: GenObject,
    pub floats8: [f32; 8],
    pub dwords4: [u32; 4],
    pub floats11: [f32; 11],
    pub bytes3: [u8; 3],
    pub floats3: [f32; 3],
    pub dwords12: [u32; 12],
    pub dwords4b: [u32; 4],
    /// KP2R（dim1「variation portion」）。
    pub variation: Option<KeyTrackF32>,
    /// KP2L（dim1「latitude portion」）。
    pub latitude: Option<KeyTrackF32>,
    /// KP2E（dim1「emission rate portion」）。
    pub emission_rate: Option<KeyTrackF32>,
    /// KP2G（dim1「gravity portion」）。
    pub gravity: Option<KeyTrackF32>,
    /// KP2N（dim1「length keys portion」）。
    pub length: Option<KeyTrackF32>,
    /// KP2S（dim1「speed portion」）。
    pub speed: Option<KeyTrackF32>,
    /// KP2W（dim1「width keys portion」）。
    pub width: Option<KeyTrackF32>,
    /// KP2V（dim1「visibility keys portion」）。
    pub visibility: Option<KeyTrackF32>,
}

/// 挂接点（ATCH：FUN_6f832be0 节体+FUN_6f832ad0 读体——gen 核+`[路径
/// 0x104][u32]`+KATV（dim1 可见性）子块族；id 表注册 typeId
/// 0x50000000；越界面「Attachment visKeys/Attachment」）。
#[derive(Debug, Clone, PartialEq)]
pub struct AttachmentNode {
    pub node: GenObject,
    /// 路径（0x104 定长串；语料两形在档：挂接点名族=空串、发射器族=
    /// `.MDL` 大写形——E-0183 装载链改写 'x' 机制的输入面）。
    pub path: String,
    /// 尾 u32（真档 HeroArchMage=0..15 顺列挂接位；语义细分未证）。
    pub residual: u32,
    /// KATV（dim1；FUN_6f826dc0「visibility keys in attachment」）。
    pub visibility: Option<KeyTrackF32>,
}

/// 粒子发射器 1（PREM：FUN_6f834910 节体+FUN_6f834630 读体——gen 核+
/// `[4×f32][路径 0x104][2×f32]`+KPLN「longitude」/KPEE「emission rate」/
/// KPEG「gravity」/KPEL「particle life」/KPES「particle speed」/KPLT
/// 「latitude」（dim1，FUN_6f833320）/KPEV「visibility」（dim1，
/// FUN_6f826dc0）子块族；id 表注册 typeId 0x60000000）。
#[derive(Debug, Clone, PartialEq)]
pub struct ParticleEmitter1 {
    pub node: GenObject,
    pub floats4: [f32; 4],
    pub path: String,
    pub floats2: [f32; 2],
    pub longitude: Option<KeyTrackF32>,
    pub emission_rate: Option<KeyTrackF32>,
    pub gravity: Option<KeyTrackF32>,
    pub particle_life: Option<KeyTrackF32>,
    pub speed: Option<KeyTrackF32>,
    pub latitude: Option<KeyTrackF32>,
    pub visibility: Option<KeyTrackF32>,
}

/// 条带发射器（RIBB：FUN_6f83b730 节体+FUN_6f83b440 读体——gen 核+
/// 52B 尾（7×f32+4×u32+1×u32〔FUN_6f8ae980 读变体〕+1×f32）+KRCO
/// 「color」（dim3，FUN_6f82ab80）/KRHA「height above」/KRHB「height
/// below」/KRAL「alpha」（dim1，FUN_6f833320）/KRVS「visibility」（dim1，
/// FUN_6f826dc0）/KRTX「texture slot keys」（**整型值族** FUN_6f83a360
/// 经 FUN_6f81d9a0——字节模板与 dim1 同构，值域=int 按位承载）子块族；
/// id 表注册 typeId 0xa0000000）。
#[derive(Debug, Clone, PartialEq)]
pub struct RibbonEmitter {
    pub node: GenObject,
    pub floats7: [f32; 7],
    pub dwords4: [u32; 4],
    /// 第五 u32（FUN_6f8ae980 读变体；真档值 6=纹理槽数带）。
    pub dword5: u32,
    pub float8: f32,
    pub color: Option<KeyTrackF32>,
    pub height_above: Option<KeyTrackF32>,
    pub height_below: Option<KeyTrackF32>,
    pub alpha: Option<KeyTrackF32>,
    pub visibility: Option<KeyTrackF32>,
    /// KRTX（整型值按位承载；语义=纹理槽索引族）。
    pub texture_slot: Option<KeyTrackF32>,
}

/// 碰撞形状（CLID：FUN_6f839920 节体——**无 incl 无子块族**：gen 核
/// 直读+`[shape u32]`+四型变体字段；id 表注册 typeId 0x90000000）。
#[derive(Debug, Clone, PartialEq)]
pub struct CollisionShape {
    pub node: GenObject,
    pub shape: u32,
    /// 四型变体字段（shape 定有效宽：0=6×f32〔双角〕/1=5×f32/2=4×f32/
    /// 3=2×f32；余位零填充；语义=真档值域模式注记非断言）。
    pub fields: [f32; 6],
}

/// 纹理动画（TXAN：FUN_6f82a1c0——**无 gen 核**：`[incl u32]`+KTAR
/// 「rotkeys of texanim」（dim4，FUN_6f81bb20）/KTAS「scalekeys」（dim3，
/// FUN_6f81bc30）/KTAT「transkeys」（dim3，FUN_6f81bd40）子块族+未知
/// 跳段；0x48 槽步、非节点域〔无 id 表注册〕；越界「TexAnim」）。
#[derive(Debug, Clone, PartialEq)]
pub struct TextureAnimation {
    pub rotation: Option<KeyTrackF32>,
    pub scale: Option<KeyTrackF32>,
    pub translation: Option<KeyTrackF32>,
}

/// 事件对象（EVTS：FUN_6f8387e0——gen 核+**恰一**尾子块（节记录界内：
/// KEVT 纯帧轨或未知跳段；真档 15 记录全 KEVT）；id 表注册 typeId
/// 0x70000000；越界「EventObject section overran read buffer.」）。
#[derive(Debug, Clone, PartialEq)]
pub struct EventObject {
    pub node: GenObject,
    /// KEVT（FUN_6f838740：`[count][globalSeqId]`+n×u32 时间帧，无值域）。
    pub event: Option<(u32, Vec<u32>)>,
}

/// 声音发射器（SNEM：FUN_6f83cf00——gen 核+恰一尾子块〔KSEK「sound
/// keys」整型值轨 FUN_6f83c930 或未知跳段〕；id 表注册 typeId
/// 0x40000000；**四档语料零样本**按体转录——合成面验证）。
#[derive(Debug, Clone, PartialEq)]
pub struct SoundEmitterNode {
    pub node: GenObject,
    /// KSEK（整型值族 FUN_6f83c930：dim1 字节模板同构、值域=int 按位承载）。
    pub sound: Option<KeyTrackF32>,
}

/// 声音通知（SNDS：FUN_6f83c390——定长 0x110 记录：`[路径 0x104][f32×2]
/// [u32]`；整除门「Invalid SNDX section detected in model --
/// nonintegral number of sounds.」〔原版 SNDX 讹拼在库〕；四档语料零样本
/// 按体转录）。
#[derive(Debug, Clone, PartialEq)]
pub struct SoundNotification {
    pub path: String,
    pub floats: [f32; 2],
    pub dword: u32,
}

/// 注册节点种类（终结体 FUN_6f81dd60 十臂；GEOA 无注册面不入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Helper,
    Light,
    Bone,
    SoundEmitter,
    Attachment,
    Emitter1,
    Event,
    Emitter2,
    Collision,
    Ribbon,
}

/// 节点注册表条目（id=跨节全局带：注册序=声明序×节内序——终结体解析表
/// 语义面；id 值即文件 objectId 域）。
#[derive(Debug, Clone, PartialEq)]
pub struct NodeRegistryEntry {
    pub id: u32,
    pub kind: NodeKind,
    pub name: String,
    pub parent_id: u32,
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

impl MdlxModel {
    /// 节点 id 注册表（终结体 FUN_6f81dd60 语义面：id 表=「注册序=声明序×
    /// 节内序」的跨节全局带；条目 id 即文件 objectId 域，按 id 升序返回）。
    /// GEOA 无 id 注册面不入（FUN_6f82dd50 无 FUN_6f81d900 调用）。
    pub fn node_registry(&self) -> Vec<NodeRegistryEntry> {
        let mut out = Vec::new();
        let mut push = |kind: NodeKind, id: u32, name: &str, parent: u32| {
            out.push(NodeRegistryEntry {
                id,
                kind,
                name: name.to_string(),
                parent_id: parent,
            });
        };
        for b in &self.bones {
            push(
                NodeKind::Bone,
                b.node.object_id,
                &b.node.name,
                b.node.parent_id,
            );
        }
        for l in &self.lights {
            push(
                NodeKind::Light,
                l.node.object_id,
                &l.node.name,
                l.node.parent_id,
            );
        }
        for h in &self.helpers {
            push(NodeKind::Helper, h.object_id, &h.name, h.parent_id);
        }
        for a in &self.attachments {
            push(
                NodeKind::Attachment,
                a.node.object_id,
                &a.node.name,
                a.node.parent_id,
            );
        }
        for e in &self.particle_emitters1 {
            push(
                NodeKind::Emitter1,
                e.node.object_id,
                &e.node.name,
                e.node.parent_id,
            );
        }
        for e in &self.events {
            push(
                NodeKind::Event,
                e.node.object_id,
                &e.node.name,
                e.node.parent_id,
            );
        }
        for e in &self.particle_emitters2 {
            push(
                NodeKind::Emitter2,
                e.node.object_id,
                &e.node.name,
                e.node.parent_id,
            );
        }
        for c in &self.collision_shapes {
            push(
                NodeKind::Collision,
                c.node.object_id,
                &c.node.name,
                c.node.parent_id,
            );
        }
        for r in &self.ribbon_emitters {
            push(
                NodeKind::Ribbon,
                r.node.object_id,
                &r.node.name,
                r.node.parent_id,
            );
        }
        for e in &self.sound_emitters {
            push(
                NodeKind::SoundEmitter,
                e.node.object_id,
                &e.node.name,
                e.node.parent_id,
            );
        }
        out.sort_by_key(|e| e.id);
        out
    }
}

/// 解析错误（装载头/分节错误面语义等价承载；原版串含讹拼在库不复制）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MdlxError {
    /// 「File is not a binary model file.」——魔数门。
    NotBinaryModel,
    /// 节长越界（「Section length was greater than bytes remaining…」）。
    SectionLengthOverrun {
        tag: u32,
        offset: usize,
        length: u32,
    },
    /// 尾越界（「MDLFile overran total file size.」）。
    FileOverrun {
        end: usize,
        total: usize,
    },
    /// 截断（头/标记+长度不足 8B）。
    Truncated {
        offset: usize,
    },
    InvalidVersLength {
        length: u32,
    },
    InvalidModlLength {
        length: u32,
    },
    NonIntegralSequences {
        length: u32,
    },
    NonIntegralGlobalSequences {
        length: u32,
    },
    NonIntegralTextures {
        length: u32,
    },
    /// 键轨读体返 0（「Could not read scale/trans/rot keys in gen object.」
    /// 族：节余量<8/count==0/步长×count 越节余量）。
    GenObjectKeyRead {
        subtag: u32,
        offset: usize,
    },
    /// gen 子块消费越节点总长（「Genobject keys」）。
    GenObjectKeysOverrun {
        tag: u32,
        offset: usize,
    },
    /// 节累计越节长（「…section overran read buffer.」族；BONE 尾计入）。
    GenObjectSectionOverrun {
        tag: u32,
        offset: usize,
    },
    /// 相机键轨读体返 0（「Error reading translation/target translation/
    /// roll/visibility keys in camera section.」族）。
    CameraKeyRead {
        subtag: u32,
        offset: usize,
    },
    /// 相机子块消费越记录长（「Camera」）。
    CameraOverrun {
        offset: usize,
    },
    /// 光源键轨读体返 0（「Error reading light color/intensity/attenstart/
    /// attenend keys.」族）。
    LightKeyRead {
        subtag: u32,
        offset: usize,
    },
    /// 粒子发射器 2 键轨读体返 0（「Error reading … portion of
    /// ParticleEmitter2.」族）。
    Emitter2KeyRead {
        subtag: u32,
        offset: usize,
    },
    /// SNDS 整除门（「Invalid SNDX section detected in model --
    /// nonintegral number of sounds.」原版 SNDX 讹拼在库）。
    NonIntegralSounds {
        length: u32,
    },
}

impl fmt::Display for MdlxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MdlxError::NotBinaryModel => write!(f, "File is not a binary model file."),
            MdlxError::SectionLengthOverrun { tag, offset, length } => write!(
                f,
                "Section length was greater than bytes remaining in file. tag=0x{tag:08x} offset={offset} length={length}"
            ),
            MdlxError::FileOverrun { end, total } => {
                write!(f, "MDLFile overran total file size. end={end} total={total}")
            }
            MdlxError::Truncated { offset } => write!(f, "truncated at offset {offset}"),
            MdlxError::InvalidVersLength { length } => {
                write!(f, "Invalid VERX section detected in model. length={length}")
            }
            MdlxError::InvalidModlLength { length } => {
                write!(f, "Invalid MODX section detected in model. length={length}")
            }
            MdlxError::NonIntegralSequences { length } => write!(
                f,
                "Invalid SEQX section detected in model -- nonintegral number of sequences. length={length}"
            ),
            MdlxError::NonIntegralGlobalSequences { length } => write!(
                f,
                "Invalid GLBX section detected in model -- nonintegral number of global sequences. length={length}"
            ),
            MdlxError::NonIntegralTextures { length } => write!(
                f,
                "Invalid TXTX section detected in model -- nonintegral number of textures. length={length}"
            ),
            MdlxError::GenObjectKeyRead { subtag, offset } => write!(
                f,
                "Could not read gen object keys. subtag=0x{subtag:08x} offset={offset}"
            ),
            MdlxError::GenObjectKeysOverrun { tag, offset } => write!(
                f,
                "Genobject keys (node length overrun). tag=0x{tag:08x} offset={offset}"
            ),
            MdlxError::GenObjectSectionOverrun { tag, offset } => write!(
                f,
                "gen object section overran read buffer. tag=0x{tag:08x} offset={offset}"
            ),
            MdlxError::CameraKeyRead { subtag, offset } => write!(
                f,
                "Error reading keys in camera section. subtag=0x{subtag:08x} offset={offset}"
            ),
            MdlxError::CameraOverrun { offset } => {
                write!(f, "Camera (record length overrun). offset={offset}")
            }
            MdlxError::LightKeyRead { subtag, offset } => write!(
                f,
                "Error reading light keys. subtag=0x{subtag:08x} offset={offset}"
            ),
            MdlxError::Emitter2KeyRead { subtag, offset } => write!(
                f,
                "Error reading ParticleEmitter2 portion. subtag=0x{subtag:08x} offset={offset}"
            ),
            MdlxError::NonIntegralSounds { length } => write!(
                f,
                "Invalid SNDX section detected in model -- nonintegral number of sounds. length={length}"
            ),
        }
    }
}

impl std::error::Error for MdlxError {}

/// 字节游标（读原语族 `FUN_6f8ae920/940/980/aa0/8d0` 转录面）。
struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn u32(&mut self) -> Option<u32> {
        let b = self.bytes.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn f32(&mut self) -> Option<f32> {
        self.u32().map(f32::from_bits)
    }

    fn vec3(&mut self) -> Option<[f32; 3]> {
        Some([self.f32()?, self.f32()?, self.f32()?])
    }

    /// 定长串（NUL 填充；截 NUL 首现，Latin-1 承载——路径 ASCII 域）。
    fn fixed_str(&mut self, n: usize) -> Option<String> {
        let b = self.bytes.get(self.pos..self.pos + n)?;
        self.pos += n;
        Some(
            b.split(|&c| c == 0)
                .next()
                .unwrap_or(&[])
                .iter()
                .map(|&c| c as char)
                .collect(),
        )
    }
}

/// 解析（装载头 `FUN_6f819a80` 走查序转录：魔数门→循环「标记+节长→越界门→
/// 分派」→总长门；未知标记=保留区间跳段=Warning 语义不致命）。
pub fn parse(bytes: &[u8]) -> Result<MdlxModel, MdlxError> {
    let total = bytes.len();
    if total < 4 || &bytes[..4] != b"MDLX" {
        return Err(MdlxError::NotBinaryModel);
    }
    let mut cur = Cursor { bytes, pos: 4 };
    let mut model = MdlxModel::default();
    // 走查累计（装载头 uVar7 同义：节头 8B+节长累计，与总长对账）。
    let mut walked = 4usize;
    loop {
        if walked == total {
            break;
        }
        if total - walked < 8 {
            return Err(MdlxError::Truncated { offset: walked });
        }
        let tag = cur.u32().unwrap();
        let length = cur.u32().unwrap();
        walked += 8;
        let start = walked;
        let end = start
            .checked_add(length as usize)
            .ok_or(MdlxError::SectionLengthOverrun {
                tag,
                offset: start,
                length,
            })?;
        if end > total {
            return Err(MdlxError::SectionLengthOverrun {
                tag,
                offset: start,
                length,
            });
        }
        let span = SectionSpan {
            tag: SectionTag::from_u32(tag),
            start,
            end,
        };
        // 零长节不分派（FUN_6f819a80 `if (iVar2 != 0)`：越界门之后仅非零节进
        // 装载头——2026-11-26 w44④ 对账补丁，伪码 e235f 在档）；区间照录。
        if length == 0 {
            model.sections.push(span);
            walked = end;
            continue;
        }
        // 分派（FUN_6f81b330 等值臂；未知=区间保留跳段）。
        match SectionTag::from_u32(tag) {
            SectionTag::Vers => {
                if length != 4 {
                    return Err(MdlxError::InvalidVersLength { length });
                }
                model.version = Some(cur.u32().unwrap());
            }
            SectionTag::Modl => {
                if length != 0x174 {
                    return Err(MdlxError::InvalidModlLength { length });
                }
                let name = cur.fixed_str(0x50).unwrap();
                let path = cur.fixed_str(0x104).unwrap();
                let scalar = cur.f32().unwrap();
                let bounds_min = cur.vec3().unwrap();
                let bounds_max = cur.vec3().unwrap();
                let trailing = cur.u32().unwrap();
                model.header = Some(ModelHeader {
                    name,
                    path,
                    scalar,
                    bounds_min,
                    bounds_max,
                    trailing,
                });
            }
            SectionTag::Seqs => {
                if length % 0x84 != 0 {
                    return Err(MdlxError::NonIntegralSequences { length });
                }
                for _ in 0..(length / 0x84) {
                    let name = cur.fixed_str(0x50).unwrap();
                    let a = cur.u32().unwrap();
                    let b = cur.u32().unwrap();
                    let move_speed = cur.f32().unwrap();
                    let non_looping = cur.u32().unwrap();
                    let rarity = cur.f32().unwrap();
                    let sync_point = cur.u32().unwrap();
                    let extent = cur.f32().unwrap();
                    let bounds_min = cur.vec3().unwrap();
                    let bounds_max = cur.vec3().unwrap();
                    model.sequences.push(Sequence {
                        name,
                        interval: (a, b),
                        move_speed,
                        non_looping,
                        rarity,
                        sync_point,
                        extent,
                        bounds_min,
                        bounds_max,
                    });
                }
            }
            SectionTag::Glbs => {
                if length % 4 != 0 {
                    return Err(MdlxError::NonIntegralGlobalSequences { length });
                }
                for _ in 0..(length / 4) {
                    model.global_sequences.push(cur.u32().unwrap());
                }
            }
            SectionTag::Texs => {
                if length % 0x10c != 0 {
                    return Err(MdlxError::NonIntegralTextures { length });
                }
                for _ in 0..(length / 0x10c) {
                    let replaceable = cur.u32().unwrap();
                    let path = cur.fixed_str(0x104).unwrap();
                    let flags = cur.u32().unwrap();
                    model.textures.push(Texture {
                        replaceable,
                        path,
                        flags,
                    });
                }
            }
            SectionTag::Pivt => {
                for _ in 0..(length / 0xc) {
                    model.pivots.push(cur.vec3().unwrap());
                }
                // 不足 0xc 的尾零头：区间保留（原版循环以 0xc 步进消费）。
                cur.pos = end;
            }
            SectionTag::Geos => {
                parse_geosets(&bytes[start..end], &mut model.geosets)?;
                cur.pos = end;
            }
            SectionTag::Mtls => {
                parse_materials(&bytes[start..end], &mut model.materials)?;
                cur.pos = end;
            }
            SectionTag::Cams => {
                parse_cameras(&bytes[start..end], &mut model.cameras)?;
                cur.pos = end;
            }
            SectionTag::Bone => {
                parse_bones(&bytes[start..end], &mut model.bones)?;
                cur.pos = end;
            }
            SectionTag::Help => {
                parse_gen_section(
                    &bytes[start..end],
                    u32::from_le_bytes(*b"HELP"),
                    &mut model.helpers,
                )?;
                cur.pos = end;
            }
            SectionTag::Txan => {
                parse_texture_animations(&bytes[start..end], &mut model.texture_animations)?;
                cur.pos = end;
            }
            SectionTag::Evts => {
                parse_events(&bytes[start..end], &mut model.events)?;
                cur.pos = end;
            }
            SectionTag::Snds => {
                parse_sounds(&bytes[start..end], &mut model.sounds)?;
                cur.pos = end;
            }
            SectionTag::Snem => {
                parse_sound_emitters(&bytes[start..end], &mut model.sound_emitters)?;
                cur.pos = end;
            }
            SectionTag::Ribb => {
                parse_ribbon_emitters(&bytes[start..end], &mut model.ribbon_emitters)?;
                cur.pos = end;
            }
            SectionTag::Clid => {
                parse_collision_shapes(&bytes[start..end], &mut model.collision_shapes)?;
                cur.pos = end;
            }
            SectionTag::Atch => {
                parse_attachments(&bytes[start..end], &mut model.attachments)?;
                cur.pos = end;
            }
            SectionTag::Prem => {
                parse_particle_emitters1(&bytes[start..end], &mut model.particle_emitters1)?;
                cur.pos = end;
            }
            SectionTag::Pre2 => {
                parse_particle_emitters2(&bytes[start..end], &mut model.particle_emitters2)?;
                cur.pos = end;
            }
            SectionTag::Geoa => {
                parse_geoset_animations(&bytes[start..end], &mut model.geoset_animations)?;
                cur.pos = end;
            }
            SectionTag::Lite => {
                // 版本门：model+0x3a8 运行值>699 追加环境光四元（FUN_6f831740
                // param_3；VERS 已见值——声明序在前的运行态）。
                let version = model.version.unwrap_or(0);
                parse_lights(&bytes[start..end], &mut model.lights, version)?;
                cur.pos = end;
            }
            _ => {
                // 容器级/未知：跳段（FUN_6f8ae880 同义；游标直达节尾）。
                cur.pos = end;
            }
        }
        walked = end;
        model.sections.push(span);
    }
    if walked != total {
        return Err(MdlxError::FileOverrun { end: walked, total });
    }
    Ok(model)
}

// ─────────────────────────
// GEOS/MTLS/CAMS 节解析（局部游标；线格式=真档精确耗尽验证形）
// ─────────────────────────

fn parse_geosets(section: &[u8], out: &mut Vec<Geoset>) -> Result<(), MdlxError> {
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        if p + 4 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let incl = u32_at(section, p) as usize;
        let gs_end = p + incl;
        if gs_end > len {
            return Err(MdlxError::SectionLengthOverrun {
                tag: u32::from_le_bytes(*b"GEOS"),
                offset: p,
                length: incl as u32,
            });
        }
        p += 4;
        let mut gs = Geoset::default();
        while p + 8 <= gs_end {
            let tag = &section[p..p + 4];
            let count = u32_at(section, p + 4) as usize;
            p += 8;
            match tag {
                b"VRTX" => {
                    for _ in 0..count {
                        gs.positions.push(read_vec3(section, &mut p)?);
                    }
                }
                b"NRMS" => {
                    for _ in 0..count {
                        gs.normals.push(read_vec3(section, &mut p)?);
                    }
                }
                b"PTYP" => {
                    for _ in 0..count {
                        gs.primitive_types.push(u32_at(section, p));
                        p += 4;
                    }
                }
                b"PCNT" => {
                    for _ in 0..count {
                        gs.primitive_counts.push(u32_at(section, p));
                        p += 4;
                    }
                }
                b"PVTX" => {
                    for _ in 0..count {
                        gs.indices
                            .push(u16::from_le_bytes([section[p], section[p + 1]]));
                        p += 2;
                    }
                }
                b"GNDX" => {
                    for _ in 0..count {
                        gs.matrix_indices.push(section[p]);
                        p += 1;
                    }
                }
                b"MTGC" => {
                    for _ in 0..count {
                        gs.matrix_group_counts.push(u32_at(section, p));
                        p += 4;
                    }
                }
                // MATS 后跟尾直读段+组范围段（FUN_6f82dc70/bd00 体序）。
                b"MATS" => {
                    for _ in 0..count {
                        gs.matrix_nodes.push(u32_at(section, p));
                        p += 4;
                    }
                    let a = [
                        u32_at(section, p),
                        u32_at(section, p + 4),
                        u32_at(section, p + 8),
                    ];
                    let f = f32_at(section, p + 12);
                    p += 16;
                    let bmin = read_vec3(section, &mut p)?;
                    let bmax = read_vec3(section, &mut p)?;
                    gs.tail = (a, f, bmin, bmax);
                    let m = u32_at(section, p) as usize;
                    p += 4;
                    for _ in 0..m {
                        let gf = f32_at(section, p);
                        p += 4;
                        let gmin = read_vec3(section, &mut p)?;
                        let gmax = read_vec3(section, &mut p)?;
                        gs.group_extents.push((gf, gmin, gmax));
                    }
                }
                b"UVAS" => {
                    for _ in 0..count {
                        if &section[p..p + 4] != b"UVBS" {
                            return Err(MdlxError::Truncated { offset: p });
                        }
                        let n = u32_at(section, p + 4) as usize;
                        p += 8;
                        let mut set = Vec::with_capacity(n);
                        for _ in 0..n {
                            set.push([f32_at(section, p), f32_at(section, p + 4)]);
                            p += 8;
                        }
                        gs.uv_sets.push(set);
                    }
                }
                // GNAM 等未知内块：计数字段按字节长跳段（语料无出现；
                // FUN_6f81e7f0 跳段原语同义）。
                _ => p += count,
            }
        }
        p = gs_end;
        out.push(gs);
    }
    Ok(())
}

fn parse_materials(section: &[u8], out: &mut Vec<Material>) -> Result<(), MdlxError> {
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let incl = u32_at(section, p) as usize;
        let m_end = p + incl;
        if m_end > len {
            return Err(MdlxError::SectionLengthOverrun {
                tag: u32::from_le_bytes(*b"MTLS"),
                offset: p,
                length: incl as u32,
            });
        }
        p += 4;
        let priority = u32_at(section, p);
        let flags1 = u32_at(section, p + 4);
        p += 8;
        let mut mat = Material {
            priority,
            flags1,
            layers: Vec::new(),
        };
        while p + 8 <= m_end {
            let tag = &section[p..p + 4];
            let count = u32_at(section, p + 4) as usize;
            p += 8;
            if tag == b"LAYS" {
                for _ in 0..count {
                    let lincl = u32_at(section, p) as usize;
                    let (flipbook, alpha_track) = layer_tracks::parse_tracks(section, p, lincl)?;
                    let layer = MaterialLayer {
                        filter_mode: u32_at(section, p + 4),
                        shading_flags: u32_at(section, p + 8),
                        texture_id: u32_at(section, p + 12),
                        uv_slot: u32_at(section, p + 16),
                        alpha_u32: u32_at(section, p + 20),
                        alpha_f32: f32_at(section, p + 24),
                        flipbook,
                        alpha_track,
                    };
                    mat.layers.push(layer);
                    p += lincl;
                }
            } else {
                p += count;
            }
        }
        p = m_end;
        out.push(mat);
    }
    Ok(())
}

fn parse_cameras(section: &[u8], out: &mut Vec<Camera>) -> Result<(), MdlxError> {
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        // 记录头定长 0x78（越节尾=截断面；原版读原语失败面同义）。
        if p + 0x78 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let rec_start = p;
        let incl = u32_at(section, p) as usize;
        let c_end = p + incl;
        if c_end > len {
            return Err(MdlxError::SectionLengthOverrun {
                tag: u32::from_le_bytes(*b"CAMS"),
                offset: p,
                length: incl as u32,
            });
        }
        p += 4;
        let name = fixed_str_at(section, p, 0x50);
        p += 0x50;
        let position = read_vec3(section, &mut p)?;
        // 三 f32 定长域（记录 +0x60 起，紧随 position）：fov / far / near——
        // 与引擎节点域 +0x5c/+0x60/+0x64 字段序一一对应（E-0295 事实⑱⑳）。
        let fov = f32_at(section, p);
        let far_clip = f32_at(section, p + 4);
        let near_clip = f32_at(section, p + 8);
        p += 12;
        let target = read_vec3(section, &mut p)?;
        let mut cam = Camera {
            name,
            position,
            fov,
            far_clip,
            near_clip,
            target,
            translation: None,
            target_translation: None,
            roll: None,
            visibility: None,
        };
        // 子块族（FUN_6f837b10 定长头 0x78 后循环；dim1/dim3 读体+
        // 未知跳段 FUN_6f81e7f0；消费越 incl=「Camera」错误面）。
        let mut consumed = 0x78usize;
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            match subtag {
                // KCTR（位移 dim3）。
                0x5254_434b => {
                    cam.translation = Some(read_camera_track(
                        section,
                        &mut p,
                        &mut consumed,
                        3,
                        subtag,
                    )?)
                }
                // KTTR（目标位移 dim3）。
                0x5254_544b => {
                    cam.target_translation = Some(read_camera_track(
                        section,
                        &mut p,
                        &mut consumed,
                        3,
                        subtag,
                    )?)
                }
                // KCRL（roll dim1）。
                0x4c52_434b => {
                    cam.roll = Some(read_camera_track(
                        section,
                        &mut p,
                        &mut consumed,
                        1,
                        subtag,
                    )?)
                }
                // KCVS（可见性 dim1；asm 0x5356434b）。
                0x5356_434b => {
                    cam.visibility = Some(read_camera_track(
                        section,
                        &mut p,
                        &mut consumed,
                        1,
                        subtag,
                    )?)
                }
                // 未知子块跳段（FUN_6f81e7f0 钳制跳段同义）。
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    consumed += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                    consumed += skip;
                }
            }
            if consumed > incl {
                return Err(MdlxError::CameraOverrun { offset: p });
            }
        }
        out.push(cam);
        // 游标=消费计数推进（FUN_6f837b10 成功出口 `*param_2 += local_8`；
        // 常规 consumed==incl；incl<0x78 退化记录按 0x78 走——原版形）。
        p = rec_start + consumed;
    }
    Ok(())
}

// ─────────────────────────
// 节点域解析（刀4；FUN_6f81d7b0 gen 核+FUN_6f82f6e0/6f832300 节体序）
// ─────────────────────────

/// 浮点族键轨读体（FUN_6f81bb20/bc30/bd40 同构面）。三门=读体返 0 面：
/// 节余量<8（头门）、count==0、步长×count 越节余量（帧校验门）。
fn read_key_track(
    section: &[u8],
    p: &mut usize,
    consumed: &mut usize,
    dim: usize,
    subtag: u32,
) -> Result<KeyTrackF32, MdlxError> {
    if section.len() - *p < 8 {
        return Err(MdlxError::GenObjectKeyRead { subtag, offset: *p });
    }
    let count = u32_at(section, *p) as u64;
    *p += 4;
    *consumed += 4;
    if count == 0 {
        return Err(MdlxError::GenObjectKeyRead {
            subtag,
            offset: *p - 4,
        });
    }
    let line_type = u32_at(section, *p);
    *p += 4;
    *consumed += 4;
    let global_seq_id = u32_at(section, *p);
    *p += 4;
    *consumed += 4;
    let with_tan = line_type > 1;
    // 文件记录步长（dim4=0x14/0x34、dim3=0x10/0x28 同式）。
    let stride = 4 + (dim * 4 * (1 + usize::from(with_tan) * 2)) as u64;
    let remaining = (section.len() - *p) as u64;
    if stride * count > remaining {
        return Err(MdlxError::GenObjectKeyRead { subtag, offset: *p });
    }
    let mut frames = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let time = u32_at(section, *p);
        *p += 4;
        let mut values = Vec::with_capacity(dim);
        for d in 0..dim {
            values.push(f32_at(section, *p + d * 4));
        }
        *p += dim * 4;
        let mut tangents = Vec::new();
        if with_tan {
            tangents = Vec::with_capacity(dim * 2);
            for d in 0..(dim * 2) {
                tangents.push(f32_at(section, *p + d * 4));
            }
            *p += dim * 8;
        }
        *consumed += stride as usize;
        frames.push(KeyFrameF32 {
            time,
            values,
            tangents,
        });
    }
    Ok(KeyTrackF32 {
        line_type,
        global_seq_id,
        frames,
    })
}

/// 相机键轨读面（读体族同构；错误面换「camera section」串族）。
fn read_camera_track(
    section: &[u8],
    p: &mut usize,
    consumed: &mut usize,
    dim: usize,
    subtag: u32,
) -> Result<KeyTrackF32, MdlxError> {
    read_key_track(section, p, consumed, dim, subtag).map_err(|e| match e {
        MdlxError::GenObjectKeyRead { subtag, offset } => {
            MdlxError::CameraKeyRead { subtag, offset }
        }
        other => other,
    })
}

/// gen-object 核（FUN_6f81d7b0 转录：定长头 0x60+KGSC/KGTR/KGRT 子块族+
/// 未知子块跳段 FUN_6f81e7f0〔len−4 截余量钳制〕；消费计数自 0x60 起，
/// 越节点总长=「Genobject keys」错误面）。
fn parse_gen_object(section: &[u8], p: &mut usize, tag: u32) -> Result<GenObject, MdlxError> {
    let len = section.len();
    if *p + 0x60 > len {
        return Err(MdlxError::Truncated { offset: *p });
    }
    let total = u32_at(section, *p) as usize;
    let name = fixed_str_at(section, *p + 4, 0x50);
    let object_id = u32_at(section, *p + 0x54);
    let parent_id = u32_at(section, *p + 0x58);
    let flags = u32_at(section, *p + 0x5c);
    *p += 0x60;
    let mut node = GenObject {
        name,
        object_id,
        parent_id,
        flags,
        translation: None,
        rotation: None,
        scale: None,
    };
    let mut consumed = 0x60usize;
    while consumed < total {
        if *p + 4 > len {
            return Err(MdlxError::Truncated { offset: *p });
        }
        let subtag = u32_at(section, *p);
        *p += 4;
        consumed += 4;
        match subtag {
            // KGSC（缩放 dim3）。
            0x4353_474b => node.scale = Some(read_key_track(section, p, &mut consumed, 3, subtag)?),
            // KGTR（位移 dim3）。
            0x5254_474b => {
                node.translation = Some(read_key_track(section, p, &mut consumed, 3, subtag)?)
            }
            // KGRT（旋转 dim4）。
            0x5452_474b => {
                node.rotation = Some(read_key_track(section, p, &mut consumed, 4, subtag)?)
            }
            // 未知子块跳段（FUN_6f81e7f0：len 含长度域，跳 len−4 钳余量）。
            _ => {
                if *p + 4 > len {
                    return Err(MdlxError::Truncated { offset: *p });
                }
                let l = u32_at(section, *p);
                *p += 4;
                consumed += 4;
                let want = l.wrapping_sub(4) as usize;
                let skip = want.min(len - *p);
                *p += skip;
                consumed += skip;
            }
        }
        if consumed > total {
            return Err(MdlxError::GenObjectKeysOverrun { tag, offset: *p });
        }
    }
    Ok(node)
}

/// HELP 节（FUN_6f832300 转录：纯 gen 无尾；id 表注册 typeId 0x10000000）。
fn parse_gen_section(section: &[u8], tag: u32, out: &mut Vec<GenObject>) -> Result<(), MdlxError> {
    let mut p = 0usize;
    while p < section.len() {
        out.push(parse_gen_object(section, &mut p, tag)?);
    }
    Ok(())
}

/// BONE 节（FUN_6f82f6e0 转录：gen 核+尾双 u32（累计计入节长）；id 表
/// 注册 typeId 0x30000000）。
fn parse_bones(section: &[u8], out: &mut Vec<BoneNode>) -> Result<(), MdlxError> {
    let tag = u32::from_le_bytes(*b"BONE");
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let node = parse_gen_object(section, &mut p, tag)?;
        if p + 8 > len {
            return Err(MdlxError::GenObjectSectionOverrun { tag, offset: p });
        }
        let tail = [u32_at(section, p), u32_at(section, p + 4)];
        p += 8;
        out.push(BoneNode { node, tail });
    }
    Ok(())
}

/// LITE 节（FUN_6f8319f0/6f831740 转录：`[incl u32][gen 核][type u32]
/// [6×f32][v>699 环境光四元][KLA* 子块族]`；消费越 incl=「Lights」/
/// 「Light」错误面族）。
fn parse_lights(section: &[u8], out: &mut Vec<LightNode>, version: u32) -> Result<(), MdlxError> {
    let tag = u32::from_le_bytes(*b"LITE");
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let incl = u32_at(section, p) as usize;
        let rec_start = p;
        p += 4;
        let mut consumed = 4usize;
        // gen 核（自计总长；消耗量=incl 之内按 gen 总长推进）。
        let gen_total = u32_at(section, p) as usize;
        let node = parse_gen_object(section, &mut p, tag)?;
        consumed += gen_total;
        // 尾字段序（FUN_6f831740 体：type+6×f32+版本门四元）。
        if p + 28 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let light_type = u32_at(section, p);
        p += 4;
        let mut floats = [0.0f32; 6];
        for (i, f) in floats.iter_mut().enumerate() {
            *f = f32_at(section, p + i * 4);
        }
        p += 24;
        consumed += 28;
        let ambient = if version > 699 {
            if p + 16 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let a = [
                f32_at(section, p),
                f32_at(section, p + 4),
                f32_at(section, p + 8),
                f32_at(section, p + 12),
            ];
            p += 16;
            consumed += 16;
            Some(a)
        } else {
            None
        };
        let mut light = LightNode {
            node,
            light_type,
            floats,
            ambient,
            intensity: None,
            intensity_b: None,
            color: None,
            color_b: None,
            atten_start: None,
            atten_end: None,
            visibility: None,
        };
        // KLA* 子块族（FUN_6f831740 分派：dim1/dim3 读体+未知跳段）。
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            let read = |dim: usize,
                        light_field: &mut Option<KeyTrackF32>,
                        p: &mut usize,
                        consumed: &mut usize|
             -> Result<(), MdlxError> {
                let t = read_key_track(section, p, consumed, dim, subtag).map_err(|e| match e {
                    MdlxError::GenObjectKeyRead { subtag, offset } => {
                        MdlxError::LightKeyRead { subtag, offset }
                    }
                    other => other,
                })?;
                *light_field = Some(t);
                Ok(())
            };
            match subtag {
                // KLAI/KLBI（强度 dim1）。
                0x4941_4c4b => read(1, &mut light.intensity, &mut p, &mut consumed)?,
                0x4942_4c4b => read(1, &mut light.intensity_b, &mut p, &mut consumed)?,
                // KLAC/KLBC（色 dim3）。
                0x4341_4c4b => read(3, &mut light.color, &mut p, &mut consumed)?,
                0x4342_4c4b => read(3, &mut light.color_b, &mut p, &mut consumed)?,
                // KLAS/KLAE（衰减起/止 dim1）。
                0x5341_4c4b => read(1, &mut light.atten_start, &mut p, &mut consumed)?,
                0x4541_4c4b => read(1, &mut light.atten_end, &mut p, &mut consumed)?,
                // KLAV（可见性 dim1）。
                0x5641_4c4b => read(1, &mut light.visibility, &mut p, &mut consumed)?,
                // 未知子块跳段（FUN_6f81e7f0 钳制跳段同义）。
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    consumed += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                    consumed += skip;
                }
            }
            if consumed > incl {
                return Err(MdlxError::GenObjectSectionOverrun { tag, offset: p });
            }
        }
        out.push(light);
        p = rec_start + consumed;
    }
    Ok(())
}

/// GEOA 节（FUN_6f82dd50/6f82bd70 转录：`[incl][alpha][flags][color]
/// [geosetId]`+KGAC/KGAO 子块族；消费越 incl=「GeosetAnim keys」面）。
fn parse_geoset_animations(
    section: &[u8],
    out: &mut Vec<GeosetAnimation>,
) -> Result<(), MdlxError> {
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let incl = u32_at(section, p) as usize;
        let rec_start = p;
        p += 4;
        let mut consumed = 4usize;
        if p + 24 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let alpha = f32_at(section, p);
        let flags = u32_at(section, p + 4);
        let color = [
            f32_at(section, p + 8),
            f32_at(section, p + 12),
            f32_at(section, p + 16),
        ];
        let geoset_id = u32_at(section, p + 20);
        p += 24;
        consumed += 24;
        let mut anim = GeosetAnimation {
            alpha,
            flags,
            color,
            geoset_id,
            color_track: None,
            alpha_track: None,
        };
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            match subtag {
                // KGAC（色 dim3）。
                0x4341_474b => {
                    anim.color_track =
                        Some(read_key_track(section, &mut p, &mut consumed, 3, subtag)?)
                }
                // KGAO（alpha dim1）。
                0x4f41_474b => {
                    anim.alpha_track =
                        Some(read_key_track(section, &mut p, &mut consumed, 1, subtag)?)
                }
                // 未知子块跳段（FUN_6f81e7f0 钳制跳段同义）。
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    consumed += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                    consumed += skip;
                }
            }
            if consumed > incl {
                return Err(MdlxError::GenObjectKeysOverrun {
                    tag: u32::from_le_bytes(*b"GEOA"),
                    offset: p,
                });
            }
        }
        out.push(anim);
        p = rec_start + consumed;
    }
    Ok(())
}

/// PRE2 节（FUN_6f836d80/6f836840 转录：`[incl][gen 核][171B 尾]`+KP2
/// 子块族；消费越 incl=「ParticleEmitters2」面）。
fn parse_particle_emitters2(
    section: &[u8],
    out: &mut Vec<ParticleEmitter2>,
) -> Result<(), MdlxError> {
    let tag = u32::from_le_bytes(*b"PRE2");
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let incl = u32_at(section, p) as usize;
        let rec_start = p;
        p += 4;
        let mut consumed = 4usize;
        let gen_total = u32_at(section, p) as usize;
        let node = parse_gen_object(section, &mut p, tag)?;
        consumed += gen_total;
        if p + 171 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let mut floats8 = [0.0f32; 8];
        for (i, f) in floats8.iter_mut().enumerate() {
            *f = f32_at(section, p + i * 4);
        }
        p += 32;
        let mut dwords4 = [0u32; 4];
        for (i, d) in dwords4.iter_mut().enumerate() {
            *d = u32_at(section, p + i * 4);
        }
        p += 16;
        let mut floats11 = [0.0f32; 11];
        for (i, f) in floats11.iter_mut().enumerate() {
            *f = f32_at(section, p + i * 4);
        }
        p += 44;
        let bytes3 = [section[p], section[p + 1], section[p + 2]];
        p += 3;
        let mut floats3 = [0.0f32; 3];
        for (i, f) in floats3.iter_mut().enumerate() {
            *f = f32_at(section, p + i * 4);
        }
        p += 12;
        let mut dwords12 = [0u32; 12];
        for (i, d) in dwords12.iter_mut().enumerate() {
            *d = u32_at(section, p + i * 4);
        }
        p += 48;
        let mut dwords4b = [0u32; 4];
        for (i, d) in dwords4b.iter_mut().enumerate() {
            *d = u32_at(section, p + i * 4);
        }
        p += 16;
        consumed += 171;
        let mut emitter = ParticleEmitter2 {
            node,
            floats8,
            dwords4,
            floats11,
            bytes3,
            floats3,
            dwords12,
            dwords4b,
            variation: None,
            latitude: None,
            emission_rate: None,
            gravity: None,
            length: None,
            speed: None,
            width: None,
            visibility: None,
        };
        // KP2 子块族（FUN_6f836840 分派：dim1 读体+未知跳段）。
        let read_dim1 = |field: &mut Option<KeyTrackF32>,
                         p: &mut usize,
                         consumed: &mut usize,
                         subtag: u32|
         -> Result<(), MdlxError> {
            let t = read_key_track(section, p, consumed, 1, subtag).map_err(|e| match e {
                MdlxError::GenObjectKeyRead { subtag, offset } => {
                    MdlxError::Emitter2KeyRead { subtag, offset }
                }
                other => other,
            })?;
            *field = Some(t);
            Ok(())
        };
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            match subtag {
                0x5232_504b => read_dim1(&mut emitter.variation, &mut p, &mut consumed, subtag)?, // KP2R
                0x4c32_504b => read_dim1(&mut emitter.latitude, &mut p, &mut consumed, subtag)?, // KP2L
                0x4532_504b => {
                    read_dim1(&mut emitter.emission_rate, &mut p, &mut consumed, subtag)?
                } // KP2E
                0x4732_504b => read_dim1(&mut emitter.gravity, &mut p, &mut consumed, subtag)?, // KP2G
                0x4e32_504b => read_dim1(&mut emitter.length, &mut p, &mut consumed, subtag)?, // KP2N
                0x5332_504b => read_dim1(&mut emitter.speed, &mut p, &mut consumed, subtag)?, // KP2S
                0x5732_504b => read_dim1(&mut emitter.width, &mut p, &mut consumed, subtag)?, // KP2W
                0x5632_504b => read_dim1(&mut emitter.visibility, &mut p, &mut consumed, subtag)?, // KP2V
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    consumed += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                    consumed += skip;
                }
            }
            if consumed > incl {
                return Err(MdlxError::GenObjectSectionOverrun { tag, offset: p });
            }
        }
        out.push(emitter);
        p = rec_start + consumed;
    }
    Ok(())
}

/// ATCH 节（FUN_6f832be0/6f832ad0 转录：`[incl][gen 核][路径 0x104]
/// [u32]`+KATV 子块族）。
fn parse_attachments(section: &[u8], out: &mut Vec<AttachmentNode>) -> Result<(), MdlxError> {
    let tag = u32::from_le_bytes(*b"ATCH");
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let incl = u32_at(section, p) as usize;
        let rec_start = p;
        p += 4;
        let mut consumed = 4usize;
        let gen_total = u32_at(section, p) as usize;
        let node = parse_gen_object(section, &mut p, tag)?;
        consumed += gen_total;
        if p + 0x108 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let path = fixed_str_at(section, p, 0x104);
        p += 0x104;
        let residual = u32_at(section, p);
        p += 4;
        consumed += 0x108;
        let mut att = AttachmentNode {
            node,
            path,
            residual,
            visibility: None,
        };
        // KATV 子块族（FUN_6f832ad0 分派：dim1 读体+未知跳段）。
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            match subtag {
                // KATV（可见性 dim1）。
                0x5654_414b => {
                    att.visibility =
                        Some(read_key_track(section, &mut p, &mut consumed, 1, subtag)?)
                }
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    consumed += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                    consumed += skip;
                }
            }
            if consumed > incl {
                return Err(MdlxError::GenObjectKeysOverrun { tag, offset: p });
            }
        }
        out.push(att);
        p = rec_start + consumed;
    }
    Ok(())
}

/// PREM 节（FUN_6f834910/6f834630 转录：`[incl][gen 核][4×f32][路径
/// 0x104][2×f32]`〔尾 0x11c=284B〕+KPE 族子块族）。
fn parse_particle_emitters1(
    section: &[u8],
    out: &mut Vec<ParticleEmitter1>,
) -> Result<(), MdlxError> {
    let tag = u32::from_le_bytes(*b"PREM");
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let incl = u32_at(section, p) as usize;
        let rec_start = p;
        p += 4;
        let mut consumed = 4usize;
        let gen_total = u32_at(section, p) as usize;
        let node = parse_gen_object(section, &mut p, tag)?;
        consumed += gen_total;
        if p + 0x11c > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let mut floats4 = [0.0f32; 4];
        for (i, f) in floats4.iter_mut().enumerate() {
            *f = f32_at(section, p + i * 4);
        }
        p += 16;
        let path = fixed_str_at(section, p, 0x104);
        p += 0x104;
        let floats2 = [f32_at(section, p), f32_at(section, p + 4)];
        p += 8;
        consumed += 0x11c;
        let mut emitter = ParticleEmitter1 {
            node,
            floats4,
            path,
            floats2,
            longitude: None,
            emission_rate: None,
            gravity: None,
            particle_life: None,
            speed: None,
            latitude: None,
            visibility: None,
        };
        // KPE 子块族（FUN_6f834630 分派：dim1 读体+未知跳段）。
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            let field = match subtag {
                0x4e4c_504b => &mut emitter.longitude,     // KPLN
                0x4545_504b => &mut emitter.emission_rate, // KPEE
                0x4745_504b => &mut emitter.gravity,       // KPEG
                0x4c45_504b => &mut emitter.particle_life, // KPEL
                0x5345_504b => &mut emitter.speed,         // KPES
                0x544c_504b => &mut emitter.latitude,      // KPLT
                0x5645_504b => &mut emitter.visibility,    // KPEV
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    consumed += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                    consumed += skip;
                    if consumed > incl {
                        return Err(MdlxError::GenObjectKeysOverrun { tag, offset: p });
                    }
                    continue;
                }
            };
            *field = Some(read_key_track(section, &mut p, &mut consumed, 1, subtag)?);
            if consumed > incl {
                return Err(MdlxError::GenObjectKeysOverrun { tag, offset: p });
            }
        }
        out.push(emitter);
        p = rec_start + consumed;
    }
    Ok(())
}

/// RIBB 节（FUN_6f83b730/6f83b440 转录：`[incl][gen 核][52B 尾]`+KRCO/
/// KRHA/KRHB/KRAL/KRVS/KRTX 子块族）。
fn parse_ribbon_emitters(section: &[u8], out: &mut Vec<RibbonEmitter>) -> Result<(), MdlxError> {
    let tag = u32::from_le_bytes(*b"RIBB");
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let incl = u32_at(section, p) as usize;
        let rec_start = p;
        p += 4;
        let mut consumed = 4usize;
        let gen_total = u32_at(section, p) as usize;
        let node = parse_gen_object(section, &mut p, tag)?;
        consumed += gen_total;
        if p + 52 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let mut floats7 = [0.0f32; 7];
        for (i, f) in floats7.iter_mut().enumerate() {
            *f = f32_at(section, p + i * 4);
        }
        p += 28;
        let mut dwords4 = [0u32; 4];
        for (i, d) in dwords4.iter_mut().enumerate() {
            *d = u32_at(section, p + i * 4);
        }
        p += 16;
        let dword5 = u32_at(section, p);
        p += 4;
        let float8 = f32_at(section, p);
        p += 4;
        consumed += 52;
        let mut ribbon = RibbonEmitter {
            node,
            floats7,
            dwords4,
            dword5,
            float8,
            color: None,
            height_above: None,
            height_below: None,
            alpha: None,
            visibility: None,
            texture_slot: None,
        };
        // KR* 子块族（FUN_6f83b440 分派：dim1/dim3 读体+未知跳段）。
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            let (dim, field): (usize, &mut Option<KeyTrackF32>) = match subtag {
                0x4f43_524b => (3, &mut ribbon.color),        // KRCO
                0x4148_524b => (1, &mut ribbon.height_above), // KRHA
                0x4248_524b => (1, &mut ribbon.height_below), // KRHB
                0x4c41_524b => (1, &mut ribbon.alpha),        // KRAL
                0x5356_524b => (1, &mut ribbon.visibility),   // KRVS
                0x5854_524b => (1, &mut ribbon.texture_slot), // KRTX
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    consumed += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                    consumed += skip;
                    if consumed > incl {
                        return Err(MdlxError::GenObjectKeysOverrun { tag, offset: p });
                    }
                    continue;
                }
            };
            *field = Some(read_key_track(section, &mut p, &mut consumed, dim, subtag)?);
            if consumed > incl {
                return Err(MdlxError::GenObjectKeysOverrun { tag, offset: p });
            }
        }
        out.push(ribbon);
        p = rec_start + consumed;
    }
    Ok(())
}

/// CLID 节（FUN_6f839920 转录：gen 核直读+shape u32+四型变体；无 incl
/// 无子块族——记录推进=gen 总长+4+变体宽）。
fn parse_collision_shapes(section: &[u8], out: &mut Vec<CollisionShape>) -> Result<(), MdlxError> {
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let gen_total = u32_at(section, p) as usize;
        let node = parse_gen_object(section, &mut p, u32::from_le_bytes(*b"CLID"))?;
        if p + 4 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let shape = u32_at(section, p);
        p += 4;
        // 四型变体宽（switch 无 default——未知 shape=零字段读、原样推进）。
        let field_count = match shape {
            0 => 6,
            1 => 5,
            2 => 4,
            3 => 2,
            _ => 0,
        };
        if p + field_count * 4 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let mut fields = [0.0f32; 6];
        for f in fields.iter_mut().take(field_count) {
            *f = f32_at(section, p);
            p += 4;
        }
        let _ = gen_total;
        out.push(CollisionShape {
            node,
            shape,
            fields,
        });
    }
    Ok(())
}

/// TXAN 节（FUN_6f82a1c0 转录：`[incl]`+KTAR/KTAS/KTAT 子块族；无 gen 核）。
fn parse_texture_animations(
    section: &[u8],
    out: &mut Vec<TextureAnimation>,
) -> Result<(), MdlxError> {
    let tag = u32::from_le_bytes(*b"TXAN");
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let incl = u32_at(section, p) as usize;
        let rec_start = p;
        p += 4;
        let mut consumed = 4usize;
        let mut anim = TextureAnimation {
            rotation: None,
            scale: None,
            translation: None,
        };
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            let (dim, field): (usize, &mut Option<KeyTrackF32>) = match subtag {
                0x5241_544b => (4, &mut anim.rotation),    // KTAR
                0x5341_544b => (3, &mut anim.scale),       // KTAS
                0x5441_544b => (3, &mut anim.translation), // KTAT
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    consumed += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                    consumed += skip;
                    if consumed > incl {
                        return Err(MdlxError::GenObjectKeysOverrun { tag, offset: p });
                    }
                    continue;
                }
            };
            *field = Some(read_key_track(section, &mut p, &mut consumed, dim, subtag)?);
            if consumed > incl {
                return Err(MdlxError::GenObjectKeysOverrun { tag, offset: p });
            }
        }
        out.push(anim);
        p = rec_start + consumed;
    }
    Ok(())
}

/// EVTS 节（FUN_6f8387e0 转录：gen 核+恰一尾子块〔KEVT 或未知跳段〕）。
fn parse_events(section: &[u8], out: &mut Vec<EventObject>) -> Result<(), MdlxError> {
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let node = parse_gen_object(section, &mut p, u32::from_le_bytes(*b"EVTS"))?;
        let mut event = None;
        // 恰一尾子块（原版 `if (local_8 < in_EDX)` 单读一门；真档全 KEVT）。
        if p + 4 <= len {
            let subtag = u32_at(section, p);
            p += 4;
            match subtag {
                // KEVT（0x5456454b：纯帧轨 [count][globalSeqId]+n×u32）。
                0x5456_454b => {
                    if p + 8 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let count = u32_at(section, p) as usize;
                    let global_seq_id = u32_at(section, p + 4);
                    p += 8;
                    if p + count * 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let mut times = Vec::with_capacity(count);
                    for _ in 0..count {
                        times.push(u32_at(section, p));
                        p += 4;
                    }
                    event = Some((global_seq_id, times));
                }
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                }
            }
        }
        out.push(EventObject { node, event });
    }
    Ok(())
}

/// SNDS 节（FUN_6f83c390 转录：定长 0x110 记录+整除门）。
fn parse_sounds(section: &[u8], out: &mut Vec<SoundNotification>) -> Result<(), MdlxError> {
    if section.len() % 0x110 != 0 {
        return Err(MdlxError::NonIntegralSounds {
            length: section.len() as u32,
        });
    }
    let mut p = 0usize;
    while p < section.len() {
        let path = fixed_str_at(section, p, 0x104);
        let floats = [f32_at(section, p + 0x104), f32_at(section, p + 0x108)];
        let dword = u32_at(section, p + 0x10c);
        p += 0x110;
        out.push(SoundNotification {
            path,
            floats,
            dword,
        });
    }
    Ok(())
}

/// SNEM 节（FUN_6f83cf00 转录：gen 核+恰一尾子块〔KSEK 整型值轨或未知
/// 跳段〕——EVTS 同形；语料零样本）。
fn parse_sound_emitters(section: &[u8], out: &mut Vec<SoundEmitterNode>) -> Result<(), MdlxError> {
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let node = parse_gen_object(section, &mut p, u32::from_le_bytes(*b"SNEM"))?;
        let mut sound = None;
        if p + 4 <= len {
            let subtag = u32_at(section, p);
            p += 4;
            match subtag {
                // KSEK（0x4b45534b：dim1 整型值轨——字节模板同构按位承载）。
                0x4b45_534b => {
                    let mut consumed = 0usize;
                    sound = Some(read_key_track(section, &mut p, &mut consumed, 1, subtag)?);
                }
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                }
            }
        }
        out.push(SoundEmitterNode { node, sound });
    }
    Ok(())
}

fn u32_at(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

fn f32_at(b: &[u8], off: usize) -> f32 {
    f32::from_bits(u32_at(b, off))
}

fn read_vec3(b: &[u8], p: &mut usize) -> Result<[f32; 3], MdlxError> {
    if *p + 12 > b.len() {
        return Err(MdlxError::Truncated { offset: *p });
    }
    let v = [f32_at(b, *p), f32_at(b, *p + 4), f32_at(b, *p + 8)];
    *p += 12;
    Ok(v)
}

fn fixed_str_at(b: &[u8], off: usize, n: usize) -> String {
    b.get(off..off + n)
        .map(|s| {
            s.split(|&c| c == 0)
                .next()
                .unwrap_or(&[])
                .iter()
                .map(|&c| c as char)
                .collect()
        })
        .unwrap_or_default()
}
