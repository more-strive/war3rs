//! war3mapUnits.doo 单位放置记录解析器（E-0241 消费刀，2026-11-16）。
//!
//! 证据锚：docs/evidence/e0241.md §2 布局契约 + §3 五图闭合账本（预期权威
//! = `evidence/summaries/parallel-ev-unitdoo-20261116-unitsledger.txt`；
//! 引擎读序 raw = out-…-e0229o（记录循环 FUN_6f7567e0）/out-…-e0229x
//! （附加段 FUN_6f757310），本窗全文复读）。头 16B 与七浮点定名复用
//! E-0229（[`DooHeader`]/[`DooPlacement`]——同一记录循环读体）。
//!
//! 与 war3map.doo（装饰档）分形要点：附加段门=宿主 vt+0x34()==2（units
//! 宿主）才逐记录读；尾段门==1（装饰支）——**units 无尾段，尾记录末即
//! EOF**；units 行区恒 1B 与版本无关（装饰档 v8 变长行区结构不适用）。
//! 记录边界=顺序消费+计数域变长（type 4CC 在读/写附加段体均零消费，
//! 不存在记录级门）。
//!
//! 红线：本模块只解析文件字节。**解析器完成≠单位初始化完成**——不实例化
//! 单位、不接入装载时序、不猜附加段字段业务语义（e0241 未决②：语义未证
//! 一律 raw 透出；行区 1B 引擎侧读体未证=未决③ → `row_raw`）。

use super::fmt::FmtCursor;
use super::{parse_doo, DooHeader, DooPlacement};

/// 已闭合 (version, sub_format) 对（E-0241 §3 五图精确 EOF：ROC v7/sub9
/// ×3 + TFT v8/sub11 ×2；其余组合语料零闭合——一律显式拒绝不猜）。
pub const SUPPORTED_VERSIONS: [(u32, u32); 2] = [(7, 9), (8, 11)];

/// 全零表（kind=0xffffffff）记录基长（E-0241 §2：sub9=91B/sub11=107B；
/// 结构差仅 +0x20 dword〔sub>10〕与 +0x14/+0x18/+0x1c 三 dword〔sub≥10〕）。
pub fn base_record_len(sub_format: u32) -> Option<usize> {
    match sub_format {
        9 => Some(91),
        11 => Some(107),
        _ => None,
    }
}

// ===== 附加段（FUN_6f757310 门序转录；字段语义未证 raw 命名沿账本） =====

/// 条目表 A 组（两层外层；读体内存步长 0x10 {id,n,对指针,容量} 的文件面
/// = n u32 + n×8B 对）。语料值域：条目对恒 {4CC, 100}——内容语义未证。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitsGroupA {
    /// 组内条目数（= pairs.len()；raw 保留）。
    pub n: u32,
    /// n×(u32,u32) 对 raw。
    pub pairs: Box<[(u32, u32)]>,
}

/// kind 开关（附加段 +0x5c）载荷四臂（FUN_6f757310 sub≥8 分支直译）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnitsKindPayload {
    /// kind=0xffffffff：无读（语料主流）。
    None,
    /// kind=0 → +0x60 单 dword（语料值域 {0,1}；业务语义未证）。
    Dword(u32),
    /// kind=1 → +0x64/+0x68 双 dword（语料零样本；臂形=伪码直译 d460×2）。
    DwordPair([u32; 2]),
    /// kind=2 → 条目表 D（单层 n×8B）=AUObjectChance（读体 out 块 +0x74
    /// 向量；GnollWood rec089 对 {(nfoh,50),(nmoo,50)}）。
    ObjectChance(Box<[(u32, u32)]>),
}

/// 附加段（逐域门=E-0241 §2；sub9/sub11 下 sub<4（e8/ec）、sub≥2（e34）、
/// sub≥3（e38）、sub≥5（e10）、sub≥8（kind）、sub≥9（e7c）门恒开——
/// 版本门已钉 sub∈{9,11}，代码仅按 sub 值分支处 +0x20（sub>10）与 kd3
/// （sub≥10）两处结构差）。e38 的 sub<6 强制 −2.0 后处理（引擎读体）在
/// sub9/11 均不触发，raw 透出。
#[derive(Debug, Clone, PartialEq)]
pub struct UnitsAttachment {
    /// +0 u8（FUN_6f04d3e0）。语义未证。
    pub e0: u8,
    /// +4 u32（FUN_6f04d490）。语义未证。
    pub e4: u32,
    /// +8 dword（FUN_6f04d460）。语义未证；语料兼含 0 与 0xffffffff。
    pub e8: u32,
    /// +0xc dword。语义未证。
    pub ec: u32,
    /// +0x20 dword（sub>10=sub11 读；sub9 无此域=None）。
    pub e20: Option<u32>,
    /// 条目表 A（两层；sub≠0 门在 9/11 恒开）。
    pub table_a: Box<[UnitsGroupA]>,
    /// +0x34 u32（sub≥2）。语义未证。
    pub e34: u32,
    /// +0x38 f32（sub≥3）。语义未证；语料含 −1.0。
    pub e38: f32,
    /// +0x10 u32（sub≥5）。语义未证；语料兼含 0 与 1。
    pub e10: u32,
    /// +0x14/+0x18/+0x1c 三 dword（sub≥10=sub11 读；sub9 零填充不读=None）。
    pub kd3: Option<[u32; 3]>,
    /// 条目表 B（单层 n×8B）=AUInvSlotInfo（读体 out 块 +0x44 向量，
    /// 记录循环 Ordinal_403 析构串 s___AUInvSlotInfo___ 定名；五图全空）。
    pub table_b: Box<[(u32, u32)]>,
    /// 条目表 C（单层 n×12B）=AUAbilityInfo（+0x54 向量；析构串定名）。
    pub table_c: Box<[(u32, u32, u32)]>,
    /// kind 开关 u32（+0x5c；sub≥8）。原始值（0xffffffff 原样保留）。
    pub kind: u32,
    /// kind 载荷（四臂）。
    pub kind_payload: UnitsKindPayload,
    /// +0x7c/+0x80 双 dword（sub≥9）。语义未证；语料主流 0xffffffff 对。
    pub e7c: [u32; 2],
}

// ===== 记录与文件 =====

/// units.doo 放置记录（记录循环 FUN_6f7567e0 逐读序；v∈{7,8} 下 flags
/// （v>5）/行区（v>6）/尾 u32（v>3）门恒开）。记录起止偏移按账本口径
/// 保留（off/len）。
#[derive(Debug, Clone, PartialEq)]
pub struct UnitsDooRecord {
    /// 记录起始偏移（文件绝对；首记录=16）。
    pub offset: usize,
    /// 记录字节数（变长；全零表 kind=−1 基长见 [`base_record_len`]）。
    pub len: usize,
    /// 类型 fourCC（读体 FUN_6f757030 插入键；附加段读体 param_3 零消费
    /// ——不存在按类型跳段。五图零 0xffffffff 型）。
    pub type_id: [u8; 4],
    /// 变体选择（sloc 恒 0；==0xffffffff ∨ ≥per-type 上限→引擎随机，
    /// 上限列未装载——语义沿留 E-0229）。
    pub variant: u32,
    /// 七浮点（E-0241 §一 {x,y,z,rotation,sx,sy,sz}——与装饰档同一读体
    /// FUN_6f04d520×7/写体 +0xc..+0x24 字段序=E-0229 事实E-2 定名；
    /// 单位档语料 sx=sy=sz 恒 1.0）。
    pub placement: DooPlacement,
    /// 旗标 u8（语料值域 {2,3}；位语义对 units 未证，raw）。
    pub flags: u8,
    /// 行区 1B（units 宿主恒 1B 与版本无关=五图步行闭合钉；**引擎侧读体
    /// （宿主 vt+0x60）未证**（e0241 未决③）——不借用装饰档生命值%语义）。
    pub row_raw: u8,
    /// 附加段。
    pub attachment: UnitsAttachment,
    /// 尾 u32 记录序号（引擎存 rec+0x158；五图全 uniq=count、[0,上界]
    /// 非连续）。
    pub record_id: u32,
}

impl UnitsDooRecord {
    /// 记录末偏移（exclusive；下一记录 offset 与末记录 end==文件长）。
    pub fn end(&self) -> usize {
        self.offset + self.len
    }
}

/// 解析后的 war3mapUnits.doo（头+记录区；units 无尾段——尾记录末即 EOF）。
#[derive(Debug, Clone, PartialEq)]
pub struct UnitsDooFile {
    pub header: DooHeader,
    /// 记录区（count 条，@16 起变长步行）。
    pub records: Vec<UnitsDooRecord>,
}

/// units.doo 解析失败（结构化；不猜测回退）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitsDooError {
    /// 头不足 16B。
    TruncatedHeader,
    /// tag 门失败（W3do 逐字节比对同形）。
    BadMagic,
    /// (version, sub_format) ∉ [(7,9),(8,11)]（未闭合版本对显式拒绝；
    /// 含 v7/sub11 等门序机械可推演但语料零闭合的组合）。
    UnsupportedVersion { version: u32, sub_format: u32 },
    /// 记录区中途截断（index=记录序、need=该处所需字节数、have=文件实长）。
    TruncatedRecord {
        index: usize,
        need: usize,
        have: usize,
    },
    /// 计数域×条目字节数超余量（index=记录序；顺序消费防预分配/回绕——
    /// 引擎无计数上限，产品面以缓冲余量为准确拒绝）。
    CountBeyondBuffer {
        index: usize,
        count: u32,
        item_bytes: u32,
        have: usize,
    },
    /// kind ∉ {0,1,2,0xffffffff}（引擎 else 无读静默；探针 ValueError
    /// 语义=未闭合分支拒绝）。
    BadKind { index: usize, kind: u32 },
    /// 记录区后仍有残余字节（units 无尾段——EOF 不闭合即拒绝）。
    TrailingBytes { records_end: usize, len: usize },
}

impl core::fmt::Display for UnitsDooError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            UnitsDooError::TruncatedHeader => write!(f, "units.doo 头不足 16B"),
            UnitsDooError::BadMagic => write!(f, "units.doo tag 非 W3do"),
            UnitsDooError::UnsupportedVersion {
                version,
                sub_format,
            } => write!(
                f,
                "units.doo 版本对 (v{version},sub{sub_format}) 未闭合（放行 (7,9)/(8,11)）"
            ),
            UnitsDooError::TruncatedRecord { index, need, have } => {
                write!(f, "记录 {index} 截断：需 {need}B，文件 {have}B")
            }
            UnitsDooError::CountBeyondBuffer {
                index,
                count,
                item_bytes,
                have,
            } => write!(
                f,
                "记录 {index} 计数域 {count}×{item_bytes}B 超余量 {have}B"
            ),
            UnitsDooError::BadKind { index, kind } => {
                write!(
                    f,
                    "记录 {index} kind={kind:#010x} 出四值域 {{0,1,2,0xffffffff}}"
                )
            }
            UnitsDooError::TrailingBytes { records_end, len } => {
                write!(f, "记录区后残余字节：记录区止于 {records_end}，文件 {len}B")
            }
        }
    }
}

impl std::error::Error for UnitsDooError {}

/// 计数域护栏：n×item_bytes 超 cursor 余量即拒（u64 乘法防回绕）。
fn check_count(
    index: usize,
    count: u32,
    item_bytes: u32,
    cur: &FmtCursor<'_>,
) -> Result<(), UnitsDooError> {
    let need = count as u64 * item_bytes as u64;
    let have = cur.remaining() as u64;
    if need > have {
        return Err(UnitsDooError::CountBeyondBuffer {
            index,
            count,
            item_bytes,
            have: have as usize,
        });
    }
    Ok(())
}

/// 单层 8B 对表读取（表 B/表 D 同形；EOF=软缺省由调用方升 TruncatedRecord）。
fn read_pairs(cur: &mut FmtCursor<'_>, n: usize) -> Option<Vec<(u32, u32)>> {
    let mut out = Vec::new();
    for _ in 0..n {
        let a = cur.u32()?;
        let b = cur.u32()?;
        out.push((a, b));
    }
    Some(out)
}

/// 解析完整 war3mapUnits.doo（16B 头+count 条变长记录；units 无尾段）。
///
/// 记录内布局（E-0241 §2；引擎读序=FUN_6f7567e0 记录循环+FUN_6f757310
/// 附加段门序）：`type 4CC | variant u32 | 7×f32 | flags u8 | 行区 1B |
/// 附加段（e0/e4/e8/ec/+0x20?/表A两层/e34/e38/e10/kd3?/表B/表C/kind四臂/
/// e7c 对）| 尾 u32 记录序号`。语料 oracle=五图 16+Σ记录==size 精确 EOF
/// （`parallel-ev-unitdoo-20261116-unitsledger.txt` §二账本）。
pub fn parse_units_doo_file(buf: &[u8]) -> Result<UnitsDooFile, UnitsDooError> {
    let header = parse_doo(buf).ok_or(if buf.len() < 16 {
        UnitsDooError::TruncatedHeader
    } else {
        UnitsDooError::BadMagic
    })?;
    if !SUPPORTED_VERSIONS.contains(&(header.version, header.sub_format)) {
        return Err(UnitsDooError::UnsupportedVersion {
            version: header.version,
            sub_format: header.sub_format,
        });
    }
    let sub = header.sub_format;
    let mut cur = FmtCursor::new(&buf[16..]);
    let eof = |index: usize, need: usize| UnitsDooError::TruncatedRecord {
        index,
        need,
        have: buf.len(),
    };
    let count = header.count as usize;
    let mut records = Vec::new();
    for i in 0..count {
        let offset = 16 + cur.position();
        // 基记录定长前缀（38B）：type/variant/七浮点/flags/行区。
        let type_id = cur.fourcc().ok_or_else(|| eof(i, 4))?;
        let variant = cur.u32().ok_or_else(|| eof(i, 4))?;
        let mut floats = [0f32; 7];
        for f in floats.iter_mut() {
            *f = f32::from_bits(cur.u32().ok_or_else(|| eof(i, 4))?);
        }
        let placement = DooPlacement {
            x: floats[0],
            y: floats[1],
            z: floats[2],
            rotation: floats[3],
            scale_x: floats[4],
            scale_y: floats[5],
            scale_z: floats[6],
        };
        let flags = cur.u8().ok_or_else(|| eof(i, 1))?;
        let row_raw = cur.u8().ok_or_else(|| eof(i, 1))?;
        // 附加段（FUN_6f757310 门序；type 4CC 零消费——结构与类型无关）。
        let e0 = cur.u8().ok_or_else(|| eof(i, 1))?;
        let e4 = cur.u32().ok_or_else(|| eof(i, 4))?;
        let e8 = cur.u32().ok_or_else(|| eof(i, 4))?;
        let ec = cur.u32().ok_or_else(|| eof(i, 4))?;
        let e20 = if sub > 10 {
            Some(cur.u32().ok_or_else(|| eof(i, 4))?)
        } else {
            None
        };
        // 条目表 A（两层 {groups; groups×{n; n×8B}}——Human01 含 n=0 空组）。
        let groups = cur.u32().ok_or_else(|| eof(i, 4))?;
        check_count(i, groups, 4, &cur)?;
        let mut table_a = Vec::new();
        for _ in 0..groups {
            let n = cur.u32().ok_or_else(|| eof(i, 4))?;
            check_count(i, n, 8, &cur)?;
            let pairs = read_pairs(&mut cur, n as usize).ok_or_else(|| eof(i, 4))?;
            table_a.push(UnitsGroupA {
                n,
                pairs: pairs.into_boxed_slice(),
            });
        }
        let e34 = cur.u32().ok_or_else(|| eof(i, 4))?;
        let e38 = f32::from_bits(cur.u32().ok_or_else(|| eof(i, 4))?);
        let e10 = cur.u32().ok_or_else(|| eof(i, 4))?;
        let kd3 = if sub >= 10 {
            Some([
                cur.u32().ok_or_else(|| eof(i, 4))?,
                cur.u32().ok_or_else(|| eof(i, 4))?,
                cur.u32().ok_or_else(|| eof(i, 4))?,
            ])
        } else {
            None
        };
        // 条目表 B（单层 {n; n×8B}；五图全空表）。
        let nb = cur.u32().ok_or_else(|| eof(i, 4))?;
        check_count(i, nb, 8, &cur)?;
        let table_b = read_pairs(&mut cur, nb as usize).ok_or_else(|| eof(i, 4))?;
        // 条目表 C（单层 {n; n×12B}）。
        let nc = cur.u32().ok_or_else(|| eof(i, 4))?;
        check_count(i, nc, 12, &cur)?;
        let mut table_c = Vec::new();
        for _ in 0..nc {
            let a = cur.u32().ok_or_else(|| eof(i, 4))?;
            let b = cur.u32().ok_or_else(|| eof(i, 4))?;
            let c = cur.u32().ok_or_else(|| eof(i, 4))?;
            table_c.push((a, b, c));
        }
        // kind 开关（sub≥8 恒开）四臂。
        let kind = cur.u32().ok_or_else(|| eof(i, 4))?;
        let kind_payload = match kind {
            0 => UnitsKindPayload::Dword(cur.u32().ok_or_else(|| eof(i, 4))?),
            1 => UnitsKindPayload::DwordPair([
                cur.u32().ok_or_else(|| eof(i, 4))?,
                cur.u32().ok_or_else(|| eof(i, 4))?,
            ]),
            2 => {
                let nd = cur.u32().ok_or_else(|| eof(i, 4))?;
                check_count(i, nd, 8, &cur)?;
                let pairs = read_pairs(&mut cur, nd as usize).ok_or_else(|| eof(i, 4))?;
                UnitsKindPayload::ObjectChance(pairs.into_boxed_slice())
            }
            0xFFFF_FFFF => UnitsKindPayload::None,
            other => {
                return Err(UnitsDooError::BadKind {
                    index: i,
                    kind: other,
                })
            }
        };
        // +0x7c/+0x80 双 dword（sub≥9 恒开）。
        let e7c = [
            cur.u32().ok_or_else(|| eof(i, 4))?,
            cur.u32().ok_or_else(|| eof(i, 4))?,
        ];
        // 尾 u32 记录序号（v>3 恒开）。
        let record_id = cur.u32().ok_or_else(|| eof(i, 4))?;
        let len = 16 + cur.position() - offset;
        records.push(UnitsDooRecord {
            offset,
            len,
            type_id,
            variant,
            placement,
            flags,
            row_raw,
            attachment: UnitsAttachment {
                e0,
                e4,
                e8,
                ec,
                e20,
                table_a: table_a.into_boxed_slice(),
                e34,
                e38,
                e10,
                kd3,
                table_b: table_b.into_boxed_slice(),
                table_c: table_c.into_boxed_slice(),
                kind,
                kind_payload,
                e7c,
            },
            record_id,
        });
    }
    // units 无尾段（读体尾段门=宿主 vt+0x34()==1=装饰支）：EOF 必须精确闭合。
    if cur.remaining() != 0 {
        return Err(UnitsDooError::TrailingBytes {
            records_end: 16 + cur.position(),
            len: buf.len(),
        });
    }
    Ok(UnitsDooFile { header, records })
}
