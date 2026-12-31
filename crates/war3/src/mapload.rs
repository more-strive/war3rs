//! 地图装载链数据面（E-0212 P2 写码刀1）。
//!
//! 证据锚：docs/evidence/e0212.md（装载序静态链 + war3map 格式头字节面）；
//! 预期权威 = `evidence/summaries/e0212-mapfmt.txt`（六图哈希/头判读/在档矩阵）。
//! 范围：HM3W 地图容器头 × 内嵌 MPQ 偏移开档 × war3map.* 格式头解析族
//! （w3e/w3i 版本门/doo/wpm/对象族通用）× 名表常量（24 探查名/9 名对战基线/
//! 8 扩展名校验集）× 装载序静态契约（事实A 地址锚，运行期编排不在本刀）。
//!
//! UNPROVEN 字段（e0212.md 未决①-④：w3e @8..@16、w3i @4/@8、wpm @4）以 raw
//! 值透出并显式标注，不猜语义。HM3W 头尾部双 u32 已由 E-0229 增补面3② 定谳
//! （固定 @0x18 读点证伪：名 cstr 后变长偏移 = flags + 玩家槽计数）。

use std::io;
use std::path::Path;

use crate::mpq::{Archive, CryptTable};

// ===== 子模块（2026-11-14 规范一致性重构拆出；路径 crate::mapload::* 零变） =====
//（loadchain/w3e_engine/loadchain_flow 三 mod 在原段位声明。）

pub mod fmt;
pub mod units_doo;
pub mod w3e;
pub mod w3i;
pub mod wts;

pub use fmt::{FmtCursor, MapFmtError};
pub use units_doo::{
    base_record_len, parse_units_doo_file, UnitsAttachment, UnitsDooError, UnitsDooFile,
    UnitsDooRecord, UnitsGroupA, UnitsKindPayload, SUPPORTED_VERSIONS,
};
pub use w3e::legacy::{
    clamp_tile_nibble, legacy_tile_stride, pack_linear_index, parse_w3e_terrain_legacy,
    W3eLegacyError, W3eTerrainLegacy, W3eTileLegacy, W3E_RECORD_SIZE,
};
pub use w3e::{
    parse_w3e_terrain, W3eTerrain, W3eTileV11, W3E_TILE_STRIDE_V11, W3E_VERSION_MAX,
    W3E_VERSION_MIN,
};
pub use w3i::{
    parse_w3i_info, W3iAvailRow, W3iCountedList, W3iForce, W3iInfo, W3iPlayer, W3iSegmentData,
    W3iTechAvail, W3iUpgradeAvail, W3I_SEGMENTS_FULL,
};
pub use wts::WtsTable;

// ===== 名表常量（事实A5/事实C/事实D） =====

/// war3map.* 探查名全表（24 名；`e0212-mapfmt.txt` 在档性矩阵行序）。
pub const PROBE_NAMES: [&str; 24] = [
    "war3map.w3e",
    "war3map.w3i",
    "war3map.w3u",
    "war3map.w3t",
    "war3map.w3b",
    "war3map.w3h",
    "war3map.w3d",
    "war3map.w3a",
    "war3map.w3q",
    "war3map.doo",
    "war3map.wpm",
    "war3map.shd",
    "war3map.j",
    "war3map.wtg",
    "war3map.wct",
    "war3map.wts",
    "war3map.imp",
    "war3mapMap.blp",
    "war3mapMap.tga",
    "war3mapPreview.blp",
    "war3mapPreview.tga",
    "war3map.txt",
    "war3map.doos",
    "war3mapExtra.txt",
];

/// 8 文件校验扩展名集（事实A4：FUN_6f1c0710/FUN_6f1ccd70 以 `"%s%s" {"war3map",ext}`
/// 逐文件装载入 rotate<<3 与 SHA-1 双校验；.w3i 不在校验集——校验集≠基线集）。
pub const CHECKSUM_EXTS: [&str; 8] = [
    ".w3e", ".wpm", ".doo", ".w3u", ".w3b", ".w3d", ".w3a", ".w3q",
];

/// 对战图基线集（9 名；事实D：对战图一律 9 名命中 = 基线集）。
pub const MELEE_BASELINE: [&str; 9] = [
    "war3map.w3e",
    "war3map.w3i",
    "war3map.doo",
    "war3map.wpm",
    "war3map.shd",
    "war3map.j",
    "war3map.wtg",
    "war3map.wct",
    "war3mapMap.blp",
];

/// 校验装载名拼装（事实A4-14：`Ordinal_578(buf,0x104,"%s%s","war3map",ext)`，
/// 格式串 @0x6f952d1c、基名 "war3map" @0x6f950d34——Game.dll .rdata 锚）。
pub fn checksum_file_name(ext: &str) -> String {
    format!("war3map{ext}")
}

// ===== HM3W 地图容器（事实C） =====

/// 容器魔法（六图一致 @0）。
pub const CONTAINER_MAGIC: [u8; 4] = *b"HM3W";
/// 内嵌 MPQ 头偏移（事实C：六图一致；引擎侧定位体=Storm!268 嵌套挂载，
/// 运行期面沿留 E-0181——本值是语料字节面事实）。
pub const NESTED_MPQ_OFFSET: u64 = 0x200;

/// HM3W 外层头（读门 FUN_6f6f0e30 序：magic → @4 必须 0 → 名 cstr ≤0x6d →
/// flags → 玩家槽计数；E-0229 增补面3② 定谳——固定 @0x18 读点证伪，后双 u32
/// 位于 `8+strlen(name)+1` 变长偏移）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hm3wHeader {
    /// @4：读门第二门要求 0（六图一致）。
    pub unk04: u32,
    /// @8：z-string 地图名（'Booty Bay'/'DotA v6.83d'/人类01 等）。
    pub map_name: Vec<u8>,
    /// 名后第一 u32：flags（写翼源=w3i ctx+0x440——语料六图与 w3i flags 对拍；
    /// 位语义未证，raw 透出）。
    pub flags: u32,
    /// 名后第二 u32：玩家槽计数（FUN_6f6f0d20 对 w3i 玩家数组 stride 0x84 逐槽
    /// 计 `[+4]==1`；战役支恒 1——[`crate::mapload::w3i::W3iPlayer::fields_a`]
    /// 下标 1 同口径）。
    pub player_slot_count: u32,
}

/// 解析 HM3W 头（magic 不符/名域无 NUL 返回 None；名域上限 0x6d 同引擎
/// cstr 读门）。
pub fn parse_hm3w(buf: &[u8]) -> Option<Hm3wHeader> {
    if buf.len() < 0x1c || buf[..4] != CONTAINER_MAGIC {
        return None;
    }
    fn u32at(b: &[u8], o: usize) -> Option<u32> {
        Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
    }
    let name_start = 8;
    let name_limit = (name_start + 0x6d).min(buf.len());
    let name_end = name_start + buf[name_start..name_limit].iter().position(|&b| b == 0)?;
    let after = name_end + 1;
    Some(Hm3wHeader {
        unk04: u32at(buf, 4)?,
        map_name: buf[name_start..name_end].to_vec(),
        flags: u32at(buf, after)?,
        player_slot_count: u32at(buf, after + 4)?,
    })
}

/// 打开的地图容器：HM3W 头 + 内嵌 MPQ（`mpq::Archive::open_at` 0x200 基）。
pub struct MapArchive {
    pub header: Hm3wHeader,
    pub archive: Archive,
    crypt: CryptTable,
}

impl MapArchive {
    /// 打开 .w3m/.w3x 地图文件：校验 HM3W 容器头后在 0x200 处开内嵌 MPQ。
    /// 非 HM3W 容器（magic 不符）或内嵌 MPQ 头解析失败均为错误面——
    /// 对应原版嵌套挂载弃装（事实A3-10 失败面锚点③：无部分状态残留）。
    pub fn open(path: &Path) -> io::Result<Self> {
        let mut file = std::fs::File::open(path)?;
        let mut head = vec![0u8; 0x200 + 4];
        use std::io::Read;
        file.read_exact(&mut head)?;
        let header =
            parse_hm3w(&head).ok_or_else(|| io::Error::other("非 HM3W 地图容器（magic 不符）"))?;
        if head[0x200..0x204] != crate::mpq::MAGIC {
            return Err(io::Error::other("内嵌 MPQ 头缺失 @0x200"));
        }
        drop(file);
        let archive = Archive::open_at(path, NESTED_MPQ_OFFSET)?;
        Ok(Self {
            header,
            archive,
            crypt: CryptTable::new(),
        })
    }

    /// 按名在档性（hash 表口径：条目存在≠可读取）。取证在档矩阵与引擎按名
    /// 开档失败面（未决⑤：Ordinal_279 返 0）为**可读取**口径——在档性判定
    /// 应用 [`MapArchive::read`] 的结果（如 BootyBay war3map.wts 有 block
    /// 条目但引擎读失败）。本原语仅供低层对照，不作业务在档性。
    pub fn contains(&self, name: &[u8]) -> bool {
        self.archive.find(&self.crypt, name).is_some()
    }

    /// 按名抽取（`mpq::Archive::read_file` 透传）。
    pub fn read(&mut self, name: &[u8]) -> io::Result<Vec<u8>> {
        self.archive.read_file(&self.crypt, name)
    }
}

// ===== war3map.* 格式头族（事实D） =====

/// w3e 魔法 @0。
pub const W3E_MAGIC: [u8; 4] = *b"W3E!";
/// doo 魔法 @0。
pub const DOO_MAGIC: [u8; 4] = *b"W3do";
/// wpm 魔法 @0。
pub const WPM_MAGIC: [u8; 4] = *b"MP3W";

/// war3map.w3e 头（地形）。version 六图恒 11；@8..@16 字节域语义 UNPROVEN
/// （e0212.md 未决①：引擎读体 FUN_6f72ee70 未取，宽高/偏移排布未定谳）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W3eHeader {
    /// @4：六图恒 11。
    pub version: u32,
    /// @8：UNPROVEN raw（六图 {76,87,332,73,76,323}）。
    pub unk08: u32,
    /// @12：UNPROVEN raw（六图 {1536,1536,1536,2304,1536,2304}）。
    pub unk12: u32,
    /// @16：UNPROVEN raw（tile 字节簇前导，证据档记「字节呈现」）。
    pub unk16: u32,
}

pub fn parse_w3e(buf: &[u8]) -> Option<W3eHeader> {
    if buf.len() < 20 || buf[..4] != W3E_MAGIC {
        return None;
    }
    fn u32at(b: &[u8], o: usize) -> Option<u32> {
        Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
    }
    Some(W3eHeader {
        version: u32at(buf, 4)?,
        unk08: u32at(buf, 8)?,
        unk12: u32at(buf, 12)?,
        unk16: u32at(buf, 16)?,
    })
}

/// w3i 引擎版本门（事实A13：解析核 FUN_6f708620 version 先读，
/// `ver>0x19(25) → 失败返回`）。
pub const W3I_VERSION_MAX: u32 = 25;

/// w3i 版本门判定（引擎门序对照：25 过、26 拒）。
pub fn w3i_version_gate(version: u32) -> bool {
    version <= W3I_VERSION_MAX
}

/// war3map.w3i 头（地图信息）。version 无魔数样式 @0：RoC 家族 18、TFT/自定义 25。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W3iHeader {
    /// @0：18（RoC）/25（TFT·自定义）两代。
    pub version: u32,
    /// @4：UNPROVEN（未决③：v18 例 28/20/405、v25 例 77/27/23226）。
    pub lead04: u32,
    /// @8：UNPROVEN（未决③：v18 例 4422/4428/4448、v25 例 6030/6031/6052）。
    pub lead08: u32,
}

/// 解析 w3i 头（含版本门：version>25 返回 None——引擎失败面，非解析错误）。
pub fn parse_w3i(buf: &[u8]) -> Option<W3iHeader> {
    if buf.len() < 12 {
        return None;
    }
    fn u32at(b: &[u8], o: usize) -> Option<u32> {
        Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
    }
    let version = u32at(buf, 0)?;
    if !w3i_version_gate(version) {
        return None;
    }
    Some(W3iHeader {
        version,
        lead04: u32at(buf, 4)?,
        lead08: u32at(buf, 8)?,
    })
}

/// w3i @12 起字符串域 cstr 机械读（探针 `w3i_strings_cstr` 同读法：NUL 结尾
/// 变长连排；分段字段流语义未证——事实A13 目标结构体按版本分段读入，本函数
/// 只做语料对照面的机械读）。
pub fn w3i_cstrs(buf: &[u8], count: usize) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut off = 12usize;
    for _ in 0..count {
        let Some(end) = buf[off.min(buf.len())..].iter().position(|&b| b == 0) else {
            break;
        };
        let end = off + end;
        out.push(&buf[off..end]);
        off = end + 1;
    }
    out
}

/// war3map.doo 头（放置记录）。对位=读体 FUN_6f7567e0/写体 FUN_6f75b530 镜像
/// 定谳（E-0229 勘误三；本模块 2026-11-14 勘误消费，旧读「@8 条目数/@12 raw」
/// 作废——e0212.md 增补段勘正七）：tag 4B→version u32→（v>4）子格式版 u32→
/// 条目数 u32；**首记录自 @16**。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DooHeader {
    /// @4：7（RoC/自定义）/8（TFT）；六图 {7,7,7,8,8,7}。读体 v==0 拒。
    pub version: u32,
    /// @8：子格式版（写体 `(param_2!=0)*2+9` → 9/11；与 version 非一一对应——
    /// DotA v7 带 11）。仅 v>4 在档。
    pub sub_format: u32,
    /// @12：条目数（六图 2011/4766/2372/4896/5596/5198；写体计数=跳过位
    /// 0x400 与空 id 剔除后的落盘记录数）。
    pub count: u32,
}

/// doo 记录步长（字节）——**语料特例口径**（2026-11-16 消费刀改注）：变长步行
/// 见 [`parse_doo_file`]；本函数保留作六图算术 oracle。v7=42B 恒（行区=1B）；
/// v8=50B 仅当行区条目数=0（语料六图全零样本条目表）——行区真形=变长结构
/// （事实C-2 读体 FUN_6f7571c0 定谳，消费注记六「v8=9B」为该特例的算术读法）。
pub fn doo_record_stride(version: u32) -> Option<usize> {
    match version {
        7 => Some(42),
        8 => Some(50),
        _ => None,
    }
}

/// doo 放置七浮点定名（E-0229 增补十三 事实E-2：引擎体级+六图值域双钉）。
/// 读体 FUN_6f04d520×7 无版本门、写体存记录 +0xc..+0x24——字段序=写体序。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DooPlacement {
    /// f0：放置坐标 x（世界单位；点在可玩区四边形判定〔FUN_6f72d650 双线性〕
    /// 与阴影贴印〔FUN_6f713920〕输入对前位；失败→写侧旗标位0）。
    pub x: f32,
    /// f1：放置坐标 y（同上输入对后位）。
    pub y: f32,
    /// f2：高度 z（世界单位；flags 位2=跳过 FUN_6f71f0c0 地形高度采样重算；
    /// 语料值域=地形高度域，如 Battleground −12.25..1139.0625）。
    pub z: f32,
    /// f3：旋转角（弧度/度双制归一：−1.0→128.0、整值×π/180（DAT_6fb6a714）、
    /// −1e6→random[0,2π) 双 for 回卷；语料值域 [0,2π)、3π/2（编辑器默认）主导）。
    pub rotation: f32,
    /// f4：缩放 x（per-type 随机区间 vt+0x110/0x114/0x118 钳制；==0→random）。
    pub scale_x: f32,
    /// f5：缩放 y（==−1→镜像 f4；语料 f4==f5==f6 占绝对多数）。
    pub scale_y: f32,
    /// f6：缩放 z（==−1→镜像 f4）。
    pub scale_z: f32,
}

impl DooPlacement {
    /// 写体序 raw 七浮点（+0xc..+0x24；与记录字节序一一对应的审计面）。
    pub fn as_raw(&self) -> [f32; 7] {
        [
            self.x,
            self.y,
            self.z,
            self.rotation,
            self.scale_x,
            self.scale_y,
            self.scale_z,
        ]
    }
}

/// doo vt+0x60 行区（读体 FUN_6f7571c0 伪码转录——E-0229 增补十三 事实C-2；
/// v8 行区=**变长结构**定谳）。
#[derive(Debug, Clone, PartialEq)]
pub struct DooRowArea {
    /// 行区首字节：生命值百分比 [0,100]（读体预置 100 被文件字节覆写；
    /// FUN_6f75c5f0 clamp 上路=100；装饰 0xff=无生命域哨兵——语料造物
    /// {0x00 枯木,0x64 全生命}/装饰 0xff 双钉）。
    pub life_percent: u8,
    /// v>7 条目表（v7=版本门不读=None；语料 v8 全 id=−1/count=0→恰 9B）。
    pub entry_table: Option<DooRowEntryTable>,
}

/// doo 行区条目表（v>7；读体 FUN_6f04d460×2+逐条目 FUN_6f04d460+FUN_6f04d490
/// ×2 转录——条目对内容语义沿留=未决面）。
#[derive(Debug, Clone, PartialEq)]
pub struct DooRowEntryTable {
    /// 条目表 id（ext+0x18；读体预置 −1）。
    pub id: u32,
    /// 条目（文件序 {n u32, n×(u32,u32)}；内存步长 0x10 {id,n,对指针,容量}）。
    pub entries: Box<[DooRowEntry]>,
}

/// doo 行区条目。
#[derive(Debug, Clone, PartialEq)]
pub struct DooRowEntry {
    /// 对数 n。
    pub n: u32,
    /// n×(u32,u32) 对 raw（内容语义沿留）。
    pub pairs: Box<[(u32, u32)]>,
}

pub fn parse_doo(buf: &[u8]) -> Option<DooHeader> {
    if buf.len() < 16 || buf[..4] != DOO_MAGIC {
        return None;
    }
    fn u32at(b: &[u8], o: usize) -> Option<u32> {
        Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
    }
    Some(DooHeader {
        version: u32at(buf, 4)?,
        sub_format: u32at(buf, 8)?,
        count: u32at(buf, 12)?,
    })
}

/// doo 放置记录（读体 FUN_6f7567e0 记录循环逐读序；字段具名=E-0229 增补十三
/// 事实E-2 消费〔2026-11-16〕——变体/七浮点/旗标/行区/尾 u32 全部可具名，
/// 逐字段证据与剩余未决面见各域文档）。
#[derive(Debug, Clone, PartialEq)]
pub struct DooRecord {
    /// 首 u32=类型 fourCC（读体 FUN_6f757030 插入键；语料 @16 4CC 位互证：
    /// 'LTlt'/'WTtw'/'WTst'/'ATtr'/'NTtw'…）。
    pub type_id: [u8; 4],
    /// 变体选择（==0xffffffff ∨ ≥per-type 上限 vt+0xdc(type)→引擎随机；
    /// 上限列未装载=沿留——语料值域 0..9 双钉）。
    pub variant: u32,
    /// 七浮点定名（坐标/高度/旋转/缩放——事实E-2 表；raw 面=
    /// [`DooPlacement::as_raw`]）。
    pub placement: DooPlacement,
    /// 旗标位构成（读侧 &4=跳过高度 z 重算；写侧合成：位0=可玩区四边形判定
    /// 失败、位1=写侧版本旗标、位2=记录 +0x84 位8——语料值域 {0,2,3,4,6}，
    /// 高位（位3..7）沿留）。
    pub flags: u8,
    /// vt+0x60 行区（生命值百分比+v>7 条目表——事实C-2/E-2；v7=1B、v8 变长）。
    pub row: DooRowArea,
    /// 记录序号（唯一 id；引擎存 rec+0x158——语料 uniq=count、[0,上界] 非连续）。
    pub tail_word: u32,
}

/// 解析后的 war3map.doo（头+记录区+尾段）。
#[derive(Debug, Clone, PartialEq)]
pub struct DooFile {
    pub header: DooHeader,
    /// 记录区（count 条，@16 起变长步行——行区条目表使记录非定长）。
    pub records: Vec<DooRecord>,
    /// 尾段（读体 FUN_6f72f000/写体 FUN_6f73a1d0 镜像——事实D-2 段头+条目段）。
    pub tail_region: DooTailRegion,
}

/// doo 尾段：段头 {u32 版本槽（写侧恒 0，读侧未消费=语义沿留）, u32 条目数}
/// + 条目数×16B {id, dword, dword, dword}。引擎调用门=v>2∧vt+0x34()==1（装饰
/// 管理器支）∧this+0x94≠0——门旗=引擎运行态非文件可见，产品侧按语料恒有
/// 段头解析（六图 {0,0}→恰 8B）。条目业务语义（CImVector<NTempest> id 键控
/// 附加段）沿留=增补十三未决20。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DooTailRegion {
    /// 段版本槽 raw（写侧恒 0；读侧未消费）。
    pub version_slot: u32,
    /// 条目数（语料六图全 0→恰 8B 段头）。
    pub entry_count: u32,
    /// 条目 raw（每条 16B；业务语义沿留）。
    pub entries: Box<[[u32; 4]]>,
}

/// doo 解析失败（结构化；不猜测回退）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DooParseError {
    /// 头不足 16B。
    TruncatedHeader,
    /// tag 门失败（读体首 4B 逐字节比对同形）。
    BadMagic,
    /// 版本 v∉{7,8}（v==0=读体拒；v<7 语料零样本不落；v>8 读体门机械可推演
    /// 同 v8——语料零样本沿留不落，w3e v<11 同例）。
    UnsupportedVersion(u32),
    /// 记录区中途截断（变长步行；index=记录序、need=该处所需字节数、have=实长）。
    TruncatedRecord {
        index: usize,
        need: usize,
        have: usize,
    },
    /// 尾段（段头+条目段）截断。
    TruncatedTail { need: usize, have: usize },
}

/// 解析完整 doo（头+逐记录变长步行+尾段）。
///
/// 记录内布局（读体 FUN_6f7567e0 逐读序；版本门=文件 version v）：
/// `type_id u32 | variant u32 | placement f32×7 | flags u8 (v>5) | row（v>6：
/// 1B 生命；v>7 续读条目表 {id u32, count u32, count×{n u32, n×(u32,u32)}}——
/// FUN_6f7571c0 转录）| tail_word u32 (v>3)`。语料 oracle=六图 16+count×
/// [`doo_record_stride`]+8 精确 EOF（条目数=0 特例）。
pub fn parse_doo_file(buf: &[u8]) -> Result<DooFile, DooParseError> {
    let header = parse_doo(buf).ok_or_else(|| {
        if buf.len() < 16 {
            DooParseError::TruncatedHeader
        } else {
            DooParseError::BadMagic
        }
    })?;
    if !matches!(header.version, 7 | 8) {
        return Err(DooParseError::UnsupportedVersion(header.version));
    }
    let v = header.version;
    let count = header.count as usize;
    let trunc = |index: usize, need: usize| DooParseError::TruncatedRecord {
        index,
        need,
        have: buf.len(),
    };
    let f32at = |o: usize| -> f32 {
        f32::from_bits(u32::from_le_bytes(
            buf[o..o + 4].try_into().expect("f32 前置门内"),
        ))
    };
    let u32at = |o: usize| -> u32 {
        u32::from_le_bytes(buf[o..o + 4].try_into().expect("u32 前置门内"))
    };
    let mut p = 16usize;
    let mut records = Vec::new();
    for i in 0..count {
        // 定长前缀：type 4B+variant 4B+七浮点 28B。
        let fixed_end = p + 36;
        if buf.len() < fixed_end {
            return Err(trunc(i, fixed_end));
        }
        let mut raw = [0f32; 7];
        for (k, f) in raw.iter_mut().enumerate() {
            *f = f32at(p + 8 + 4 * k);
        }
        let placement = DooPlacement {
            x: raw[0],
            y: raw[1],
            z: raw[2],
            rotation: raw[3],
            scale_x: raw[4],
            scale_y: raw[5],
            scale_z: raw[6],
        };
        let mut q = fixed_end;
        let flags = if v > 5 {
            if buf.len() < q + 1 {
                return Err(trunc(i, q + 1));
            }
            let b = buf[q];
            q += 1;
            b
        } else {
            0
        };
        // vt+0x60 行区（FUN_6f7571c0：v>6 1B 生命——版本门已保 v∈{7,8} 恒读；
        // v>7 续读条目表，v7=None）。
        if buf.len() < q + 1 {
            return Err(trunc(i, q + 1));
        }
        let life_percent = buf[q];
        q += 1;
        let entry_table = if v > 7 {
            if buf.len() < q + 8 {
                return Err(trunc(i, q + 8));
            }
            let id = u32at(q);
            let entry_count = u32at(q + 4) as usize;
            q += 8;
            let mut entries = Vec::new();
            for _ in 0..entry_count {
                if buf.len() < q + 4 {
                    return Err(trunc(i, q + 4));
                }
                let n = u32at(q) as usize;
                q += 4;
                let pair_bytes = n * 8;
                if buf.len() < q + pair_bytes {
                    return Err(trunc(i, q + pair_bytes));
                }
                let mut pairs = Vec::with_capacity(n);
                for k in 0..n {
                    pairs.push((u32at(q + k * 8), u32at(q + k * 8 + 4)));
                }
                q += pair_bytes;
                entries.push(DooRowEntry {
                    n: n as u32,
                    pairs: pairs.into_boxed_slice(),
                });
            }
            Some(DooRowEntryTable {
                id,
                entries: entries.into_boxed_slice(),
            })
        } else {
            None
        };
        let row = DooRowArea {
            life_percent,
            entry_table,
        };
        let tail_word = if v > 3 {
            if buf.len() < q + 4 {
                return Err(trunc(i, q + 4));
            }
            let t = u32at(q);
            q += 4;
            t
        } else {
            0
        };
        records.push(DooRecord {
            type_id: buf[p..p + 4].try_into().expect("4CC 前置门内"),
            variant: u32at(p + 4),
            placement,
            flags,
            row,
            tail_word,
        });
        p = q;
    }
    // 尾段（事实D-2：段头 8B+条目数×16B；引擎门=运行态非文件可见）。
    if buf.len() < p + 8 {
        return Err(DooParseError::TruncatedTail {
            need: p + 8,
            have: buf.len(),
        });
    }
    let version_slot = u32at(p);
    let entry_count = u32at(p + 4) as usize;
    let entries_len = entry_count * 16;
    if buf.len() < p + 8 + entries_len {
        return Err(DooParseError::TruncatedTail {
            need: p + 8 + entries_len,
            have: buf.len(),
        });
    }
    let mut tail_entries = Vec::with_capacity(entry_count);
    for k in 0..entry_count {
        let base = p + 8 + k * 16;
        tail_entries.push([
            u32at(base),
            u32at(base + 4),
            u32at(base + 8),
            u32at(base + 12),
        ]);
    }
    Ok(DooFile {
        header,
        records,
        tail_region: DooTailRegion {
            version_slot,
            entry_count: entry_count as u32,
            entries: tail_entries.into_boxed_slice(),
        },
    })
}

/// war3map.wpm 头（寻路图）。@4 恒 0（六图；字段样式 UNPROVEN——未决④）；
/// @8/@12 双 u32（UNPROVEN；数据自 @16）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WpmHeader {
    /// @4：六图恒 0。
    pub unk04: u32,
    /// @8：UNPROVEN raw。
    pub field08: u32,
    /// @12：UNPROVEN raw。
    pub field12: u32,
}

pub fn parse_wpm(buf: &[u8]) -> Option<WpmHeader> {
    if buf.len() < 16 || buf[..4] != WPM_MAGIC {
        return None;
    }
    fn u32at(b: &[u8], o: usize) -> Option<u32> {
        Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
    }
    Some(WpmHeader {
        unk04: u32at(buf, 4)?,
        field08: u32at(buf, 8)?,
        field12: u32at(buf, 12)?,
    })
}

/// war3map.wpm 路径图网格（E-0298 事实⑥：FUN_6f02f680 读序——魔数 u32
/// →版本 u32 @4（读后不校验）→宽 u32 @8→高 u32 @12→`w×h` 字节数据
/// 自 @16；BootyBay @8/@12={768,384}=（w3e w−1）×4×（h−1）×4 子格域）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WpmGrid {
    /// @4（读后不校验域——六图恒 0）。
    pub version: u32,
    /// @8 宽（子格数；=（w3e 宽−1）×4）。
    pub width: u32,
    /// @12 高（子格数；=（w3e 高−1）×4）。
    pub height: u32,
    /// @16 起逐子格 1 字节（行主序；位语义=E-0298 装载位映射消费面）。
    pub cells: Vec<u8>,
}

/// wpm 网格解码（头四域+数据直读；数据不足/零维=None）。
pub fn parse_wpm_grid(buf: &[u8]) -> Option<WpmGrid> {
    if buf.len() < 16 || buf[..4] != WPM_MAGIC {
        return None;
    }
    fn u32at(b: &[u8], o: usize) -> Option<u32> {
        Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
    }
    let width = u32at(buf, 8)?;
    let height = u32at(buf, 12)?;
    if width == 0 || height == 0 {
        return None;
    }
    let count = width.checked_mul(height)? as usize;
    let cells = buf.get(16..)?.get(..count)?.to_vec();
    Some(WpmGrid {
        version: u32at(buf, 4)?,
        width,
        height,
        cells,
    })
}

/// WPM 字节到路径格高字节的装载映射（E-0298 事实⑥，`FUN_6f02f680`）。
pub fn wpm_byte_pathing_flags(byte: u8) -> u32 {
    let mut flags = 0;
    if byte & 0x02 != 0 {
        flags |= 0x1300_0000;
    }
    if byte & 0x04 != 0 {
        flags |= 0x0500_0000;
    }
    if byte & 0x08 != 0 {
        flags |= 0x0900_0000;
    }
    if byte & 0x20 != 0 {
        flags |= 0x2000_0000;
    }
    if byte & 0x40 != 0 {
        flags |= 0x4100_0000;
    }
    if byte & 0x80 != 0 || byte & 0x42 == 0x42 {
        flags |= 0x8100_0000;
    }
    flags
}

/// 对象数据修改文件头（w3u 单位/w3b 可破坏物/w3d 能力/w3a 技能/w3q 升级
/// 通用样式：version@0 + 段计数@4 + 首记录 orig 4CC@8）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectModHeader {
    pub version: u32,
    pub count: u32,
    /// @8：首记录原版 id（'nban'/'ATtr'/'AOob'/'A00Y'）。
    pub first_orig: [u8; 4],
}

pub fn parse_object_mod(buf: &[u8]) -> Option<ObjectModHeader> {
    if buf.len() < 12 {
        return None;
    }
    fn u32at(b: &[u8], o: usize) -> Option<u32> {
        Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
    }
    Some(ObjectModHeader {
        version: u32at(buf, 0)?,
        count: u32at(buf, 4)?,
        first_orig: buf[8..12].try_into().ok()?,
    })
}

// ===== 装载序静态契约（事实A；地址锚表，运行期编排不在本刀） =====

/// -loadfile 装载链与嵌套开档的关键体地址（Game.dll VA；详情见 e0212.md 事实A）。
/// 消费面：P2 对局启动链运行期产品化（后置刀）对照锚。
pub mod loadchain;

// ===== 地图完整性双校验（事实A4；FUN_6f1c0710 rotate×FUN_6f02b540 SHA-1） =====

/// rot3：`((x)<<3)|((x)>>29)`（FUN_6f1c0710 主循环形态）。
#[inline]
const fn rot3(x: u32) -> u32 {
    x.rotate_left(3)
}

/// 单文件 rotate 累计（FUN_6f1c0710 体）：逐 dword `acc=rot3(acc^u)`；
/// 尾字节也先 XOR，再旋转（E-0212 A4，Game.dll 字节复核）。
pub fn rotate3_file_acc(data: &[u8]) -> u32 {
    let mut acc: u32 = 0;
    let chunks = data.len() / 4;
    for i in 0..chunks {
        let u = u32::from_le_bytes(data[i * 4..i * 4 + 4].try_into().unwrap());
        acc = rot3(acc ^ u);
    }
    for &b in &data[chunks * 4..] {
        acc = rot3(acc ^ u32::from(b));
    }
    acc
}

/// SHA-1（RFC 3174 标准原语；引擎侧=FUN_6f02b540 0x40 块流 update 的
/// 流式上下文，本函数为一次性等价）。
pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [
        0x6745_2301,
        0xefcd_ab89,
        0x98ba_dcfe,
        0x1032_5476,
        0xc3d2_e1f0,
    ];
    let mut msg = data.to_vec();
    let bitlen = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes(word.try_into().unwrap());
        }
        for i in 16..80 {
            // SHA-1 调度（单异或+rotl1——非 SHA-256 两段 sigma）。
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5a82_7999),
                20..=39 => (b ^ c ^ d, 0x6ed9_eba1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc),
                _ => (b ^ c ^ d, 0xca62_c1d6),
            };
            let tmp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = tmp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, v) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

/// 双校验产物（FUN_6f1c0680 编排的读侧等价）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapChecksums {
    /// 链式 rotate 累计（FUN_6f1c0710 尾 `*out=rot3(*out^acc)`，初 0）。
    pub rotate: u32,
    /// SHA-1（FUN_6f1ccd70→FUN_6f02b540 流式 update：按名序拼接单上下文）。
    pub sha1: [u8; 20],
    /// 实际参与校验的扩展名（缺档跳过=FUN_6f1c0710 iVar2 门）。
    pub present: Vec<&'static str>,
}

/// 按 [`CHECKSUM_EXTS`] 序对地图做 8 文件双校验（FUN_6f1c07e0/FUN_6f1cce00
/// 编排：×4 无条件+×4 条件——产品面按「在档才折」统一；对战图对象族缺档
/// 静默跳过=事实A12）。
pub fn map_checksums(map: &mut MapArchive) -> std::io::Result<MapChecksums> {
    Ok(checksums_with_prefix(0, Vec::new(), |name| map.read(name).ok()))
}

/// E-0212 A4: 6f1c0680/6f1cccc0 fold the map files after the script prefix.
pub(crate) fn checksums_with_prefix(
    mut rotate: u32,
    mut sha_input: Vec<u8>,
    mut read: impl FnMut(&[u8]) -> Option<Vec<u8>>,
) -> MapChecksums {
    let mut present = Vec::new();
    for ext in CHECKSUM_EXTS {
        let name = checksum_file_name(ext);
        let Some(data) = read(name.as_bytes()) else {
            continue; // 缺档跳过
        };
        let acc = rotate3_file_acc(&data);
        rotate = rot3(rotate ^ acc);
        sha_input.extend_from_slice(&data);
        present.push(ext);
    }
    MapChecksums {
        rotate,
        sha1: sha1(&sha_input),
        present,
    }
}

// ===== 刀15：W3E 引擎读法解析族（E-0212 未决① 定谳消费） =====
//
// 证据：evidence/raw/out-20261113021154-e0212d15b…（FUN_6f72ee70 读翼全文/
// FUN_6f73a160 写翼全文/FUN_6f72f180 走查体）、…e0212d15c…（FUN_6f733230 头
// 读体/FUN_6f733490 tile 读体/FUN_6f743820 v11 tile 字段/FUN_6f7438d0 旧版 tile
// 字段/读原语 d380/d460/写原语 df50/e0b0）、…e0212d15d…（FUN_6f72b110/FUN_6f7712e0/
// d490/d520）、摘要 evidence/summaries/e0212d15-w3e-w3i.txt（sha 007e0dd0…，
// 伪码全文内嵌+六图走查锚）。定谳：FUN_6f743bf0=读写分流（in_EDX 分选），读翼
// FUN_6f72ee70 逐字节魔法查表+版本门 (1<ver)&&(ver-3<9)+头读体 FUN_6f733230+
// tile 读体 FUN_6f733490（v≥11 每 tile 7B=FUN_6f743820 读序 2+2+1+1+1）。
// 六图机械闭合：tiles_off+7*w*h==size 全过（见摘要走查锚）。

/// w3e 读翼新增锚（Game.dll VA；详情见摘要定谳一）。
pub mod w3e_engine;

// ===== 装载序编排行为面（2026-11-13 深夜消费写码班刀2；E-0212 事实A 全链转录） =====
//
// 证据：e0212.md 事实A1-A4（raw a-j 伪码全文在库）+ E-0190（FUN_6f2c4c30 消费体
// 全解）+ E-0228（事实⑤运行期精化：.w3g 尾缀=DAT_6f951c24 零桥直读定谳、地图支
// 0x8000 置位+暂存清零运行期坐实、WorldEdit test 相位标记 DAT_6fbe5250）。
// 全模型 headless 纯语义；锚用 loadchain 契约常量；不实现运行期宿主面（禁跑纪律）。

pub mod loadchain_flow;

#[cfg(test)]
mod loadchain_flow_tests;
