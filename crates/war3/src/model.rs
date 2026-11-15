//! MDL/MDLX 二进制模型容器与分节解析（E-0235 消费刀·刀1：装载头+分派表+
//! 六节全链转录；主菜单 3D 背景点亮前置）。
//!
//! 证据面（零桥消费 e235f/e235i raw）：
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
//! - **容器级节**（子读体未取证=E-0235 沿留，载荷区间如实保留不猜字段）：
//!   GEOS（子读体 `FUN_6f82dc70`）/MTLS（`FUN_6f828d40`）/CAMS
//!   （`FUN_6f837400`/`6f837b10`）/BONE/HELP/ATCH/GEOA/PRE2/RIBB/CLID/
//!   LITE/SNDS/EVTS/TXAN/SNEM/PREM。
//!
//! 原版对象域布局（+0x3a8 版本/+0xdc4 材质数等偏移）不进本面——本面是
//! **容器+分节数据模型**（产品消费形），运行期对象域归后续刀。

use std::fmt;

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
