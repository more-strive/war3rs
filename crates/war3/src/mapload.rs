//! 地图装载链数据面（E-0212 P2 写码刀1）。
//!
//! 证据锚：docs/evidence/e0212.md（装载序静态链 + war3map 格式头字节面）；
//! 预期权威 = `evidence/summaries/e0212-mapfmt.txt`（六图哈希/头判读/在档矩阵）。
//! 范围：HM3W 地图容器头 × 内嵌 MPQ 偏移开档 × war3map.* 格式头解析族
//! （w3e/w3i 版本门/doo/wpm/对象族通用）× 名表常量（24 探查名/9 名对战基线/
//! 8 扩展名校验集）× 装载序静态契约（事实A 地址锚，运行期编排不在本刀）。
//!
//! UNPROVEN 字段（e0212.md 未决①-④：w3e @8..@16、HM3W @0x18、w3i @4/@8、
//! wpm @4）以 raw 值透出并显式标注，不猜语义。

use std::io;
use std::path::Path;

use crate::mpq::{Archive, CryptTable};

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

/// HM3W 外层头机械读（@8 z-string 地图名占 16B 域）。`unk04`/`unk18` 语义
/// UNPROVEN（e0212.md 未决②：@0x18 值 {0,0x800,0,4,0,10} 跨图不稳）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hm3wHeader {
    /// @4：六图全 0。
    pub unk04: u32,
    /// @8：z-string 地图名（'Booty Bay'/'DotA v6.83d'/人类01 等）。
    pub map_name: Vec<u8>,
    /// @0x18：UNPROVEN raw。
    pub unk18: u32,
}

/// 解析 HM3W 头（buf ≥ 0x1c；magic 不符返回 None）。
pub fn parse_hm3w(buf: &[u8]) -> Option<Hm3wHeader> {
    if buf.len() < 0x1c || buf[..4] != CONTAINER_MAGIC {
        return None;
    }
    fn u32at(b: &[u8], o: usize) -> Option<u32> {
        Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
    }
    let name_end = buf[8..0x18].iter().position(|&b| b == 0).unwrap_or(16) + 8;
    Some(Hm3wHeader {
        unk04: u32at(buf, 4)?,
        map_name: buf[8..name_end].to_vec(),
        unk18: u32at(buf, 0x18)?,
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

/// war3map.doo 头（装饰物）。version：RoC/自定义 7、TFT 8；@8 条目数；
/// 首条目自 @12（@12 u32 raw + @16 首条目 4CC——摘要 hexdump 字节位）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DooHeader {
    /// @4：7（RoC/自定义）/8（TFT）。
    pub version: u32,
    /// @8：条目数（六图 9/9/9/11/11/11；UNPROVEN 语义标注沿证据档）。
    pub count: u32,
    /// @12：首条目前导 u32（UNPROVEN raw）。
    pub unk12: u32,
    /// @16：首条目 4CC（'LTlt'/'WTtw'/'WTst'/'ATtr'）。
    pub first_fourcc: [u8; 4],
}

pub fn parse_doo(buf: &[u8]) -> Option<DooHeader> {
    if buf.len() < 20 || buf[..4] != DOO_MAGIC {
        return None;
    }
    fn u32at(b: &[u8], o: usize) -> Option<u32> {
        Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
    }
    Some(DooHeader {
        version: u32at(buf, 4)?,
        count: u32at(buf, 8)?,
        unk12: u32at(buf, 12)?,
        first_fourcc: buf[16..20].try_into().ok()?,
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
pub mod loadchain {
    /// A1：启动 wrapper（FUN_6f2d7c70 → FUN_6f2c4c30 尾缀分流）。
    pub const FN_LAUNCH_WRAPPER: u32 = 0x6f2d7c70;
    /// A1：E-0190 启动装载消费体（非录像名 → 版本探测 → 请求发起）。
    pub const FN_LOADFILE_CONSUMER: u32 = 0x6f2c4c30;
    /// A1-2：请求全局带落桩（旗标 DAT_6fbe5248/路径 DAT_6fbe5250）。
    pub const FN_REQUEST_SETUP: u32 = 0x6f2876a0;
    /// A1-2：地图路径全局（260B 栈规约）。
    pub const GLOBAL_MAP_PATH: u32 = 0x6fbe5250;
    /// A1-3：地图信息块装配（路径尾缀规范化 + 装载核入口）。
    pub const FN_INFO_BLOCK: u32 = 0x6f287510;
    /// A1-5：会话请求登记（失败面锚点①：Ordinal_289 查档失败即返 0）。
    pub const FN_SESSION_REQUEST: u32 = 0x6f2850c0;
    /// A2-6：启动体（表派发；失败面锚点②：路径空 ∨ 289 失败 → 失败块）。
    pub const FN_START_BODY: u32 = 0x6f2848d0;
    /// A2-7：装载核（8 文件双校验 + war3map 前缀 + common.j/blizzard.j 装载）。
    pub const FN_LOAD_CORE: u32 = 0x6f1c60a0;
    /// A2-8：世界启动编排。
    pub const FN_WORLD_START: u32 = 0x6f1c5bb0;
    /// A2-9：世界初始化（.w3e 地形走查 + w3i 旗标段）。
    pub const FN_WORLD_INIT: u32 = 0x6f76e960;
    /// A3-10：嵌套 MPQ 开档（.w3m/.w3x/.w3n 尾缀分流；失败面锚点③）。
    pub const FN_NESTED_OPEN: u32 = 0x6f6f1060;
    /// A3-11：`<前缀>.wts` 串表装载（BOM 剥离 + 状态机）。
    pub const FN_WTS_LOADER: u32 = 0x6f6d7e70;
    /// A3-12：war3map.* 走查引擎（存在判定 288/289 → 装载 279/281）。
    pub const FN_WALK_ENGINE: u32 = 0x6f702d60;
    /// A3-13：w3i 解析核（version 先读；版本门 >25 失败）。
    pub const FN_W3I_PARSER: u32 = 0x6f708620;
    /// A4-14：rotate<<3 哈希编排（`"war3map"+ext` 逐文件装载）。
    pub const FN_ROTATE_HASH_ORCH: u32 = 0x6f1c07e0;
    /// A4-14：rotate 哈希单体（`Ordinal_578 "%s%s"` 拼装载名）。
    pub const FN_ROTATE_HASH_UNIT: u32 = 0x6f1c0710;
    /// A4-15：SHA-1 编排。
    pub const FN_SHA1_ORCH: u32 = 0x6f1cce00;
    /// A4-15：SHA-1 单体（FUN_6f02b540 0x40 块流 update）。
    pub const FN_SHA1_UNIT: u32 = 0x6f1ccd70;
    /// A5：扩展名槽表首址（16B 间隔）。**字节实况 4 槽**（本刀零桥直读勘正
    /// e0212.md A5「8 槽」描述）：.w3e/.doo/.w3b/.w3a @0x6f965e58/68/78/88；
    /// 其后相邻串（'Human'/'tElf'/'Demon'/campaign 路径）非本表。8 扩展名
    /// **校验集**（CHECKSUM_EXTS）证据=A4 编排 8 引用站（行为事实），
    /// .wpm/.w3u/.w3d/.w3q 的引用体 VA 归后续消费刀核对。
    pub const EXT_TABLE: u32 = 0x6f965e58;
    /// A5：拼装格式串 `"%s%s"`。
    pub const STR_FMT_SSS: u32 = 0x6f952d1c;
    /// A5：基名 `"war3map"`。
    pub const STR_WAR3MAP: u32 = 0x6f950d34;
    /// A5：串表扩展名 `".wts"`（FUN_6f6d7e70 附加串）。
    pub const STR_WTS_EXT: u32 = 0x6fa522ec;
}

// ===== 地图完整性双校验（事实A4；FUN_6f1c0710 rotate×FUN_6f02b540 SHA-1） =====

/// rot3：`((x)<<3)|((x)>>29)`（FUN_6f1c0710 主循环形态）。
#[inline]
const fn rot3(x: u32) -> u32 {
    x.rotate_left(3)
}

/// 单文件 rotate 累计（FUN_6f1c0710 体）：逐 dword `acc=rot3(acc^u)`；
/// 尾字节支**按伪码字面**——左移侧 `acc^byte`、右移侧 `acc`（不对称形；
/// 无引擎运行值对照，运行解禁后补对拍，见 e0212.md 刀7 认领）。
pub fn rotate3_file_acc(data: &[u8]) -> u32 {
    let mut acc: u32 = 0;
    let chunks = data.len() / 4;
    for i in 0..chunks {
        let u = u32::from_le_bytes(data[i * 4..i * 4 + 4].try_into().unwrap());
        acc = rot3(acc ^ u);
    }
    for &b in &data[chunks * 4..] {
        acc = (((acc ^ b as u32) << 3) & 0xffff_ffff) | (acc >> 29);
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
    let mut rotate: u32 = 0;
    let mut sha_input = Vec::new();
    let mut present = Vec::new();
    for ext in CHECKSUM_EXTS {
        let name = checksum_file_name(ext);
        let Ok(data) = map.read(name.as_bytes()) else {
            continue; // 缺档跳过
        };
        let acc = rotate3_file_acc(&data);
        rotate = rot3(rotate ^ acc);
        sha_input.extend_from_slice(&data);
        present.push(ext);
    }
    Ok(MapChecksums {
        rotate,
        sha1: sha1(&sha_input),
        present,
    })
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
pub mod w3e_engine {
    /// .w3e 走查体（FUN_6f702d60(FUN_6f743bf0, ctx, 0) 回调接线）。
    pub const FN_WALK: u32 = 0x6f72f180;
    /// 读写分流体（in_EDX!=0 → 写翼，=0 → 读翼）。
    pub const FN_DISPATCH: u32 = 0x6f743bf0;
    /// 读翼（load：逐字节魔法+版本门+头/tile 读体调用）。
    pub const FN_LOAD: u32 = 0x6f72ee70;
    /// 写翼（save：硬编码 ver 11 逐字节写出；读↔写域序互证）。
    pub const FN_SAVE: u32 = 0x6f73a160;
    /// 头读体（tileset 字母/旗/计数/ids/引用集/宽高/v>10 双 u32）。
    pub const FN_HEADER_READER: u32 = 0x6f733230;
    /// tile 读体（宽高消费 w-1/h-1 → ctx+0xb4/0xb8；逐 tile 字段读）。
    pub const FN_TILE_READER: u32 = 0x6f733490;
    /// v≥0xb tile 字段读（2B+2B+1B+1B+1B）。
    pub const FN_TILE_FIELDS_V11: u32 = 0x6f743820;
    /// 魔法查表 @（4B，写翼逐字节写出=「W3E!」）。
    pub const DAT_MAGIC: u32 = 0x6fa583ac;
}

/// w3e 引擎版本门下缘（FUN_6f72ee70：`(1 < ver) && (ver - 3 < 9)`）。
pub const W3E_VERSION_MIN: u32 = 3;
/// w3e 引擎版本门上缘（同上；语料六图恒 11）。
pub const W3E_VERSION_MAX: u32 = 11;
/// w3e v≥11 每 tile 字节数（FUN_6f743820 读序 2+2+1+1+1；六图尺寸等式闭合）。
pub const W3E_TILE_STRIDE_V11: usize = 7;

/// 刀15 W3E/W3I 解析族显式错误面。
///
/// 与引擎原语差异注记：引擎读原语（FUN_6f04d310 边界检查失败）为**软缺省**
/// （不消费不写入，FUN_6f708620 尾段在 DotA v25 截断语料上实证）；本族仅在
/// 结构必需读（魔法/版本/头/计数段）上把软缺省升为显式错误（产品严格面，
/// 语料六图全良构不触发），字段级可选读保持 Option 软缺省原样透出。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapFmtError {
    /// 结构必需读遇流尾（引擎原语此处为软缺省；产品升错误，见类型注记）。
    UnexpectedEof { need: usize, at: usize, len: usize },
    /// w3e 魔法 4B 逐字节比对不符（DAT_6fa583ac 查表；读翼返 0 面）。
    W3eMagicMismatch { got: [u8; 4] },
    /// w3e 版本出引擎门 [3,11]（FUN_6f72ee70 门 `(1<ver)&&(ver-3<9)`）。
    W3eVersionOutside { got: u32 },
    /// w3i 版本门（FUN_6f708620：`ver > 0x19 → LAB_6f70924d` 失败返回）。
    W3iVersionRejected { got: u32 },
    /// w3i 版本域（@0 u32）缺失。
    W3iTruncated { need: usize, at: usize, len: usize },
}

impl core::fmt::Display for MapFmtError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            MapFmtError::UnexpectedEof { need, at, len } => write!(
                f,
                "流尾 @ {at}：需 {need}B，仅余 {}B",
                len.saturating_sub(*at)
            ),
            MapFmtError::W3eMagicMismatch { got } => {
                write!(f, "w3e 魔法不符：{got:02x?}（应为 W3E!）")
            }
            MapFmtError::W3eVersionOutside { got } => {
                write!(f, "w3e 版本 {got} 出引擎门 [3,11]")
            }
            MapFmtError::W3iVersionRejected { got } => {
                write!(f, "w3i 版本 {got} > 25 被版本门拒")
            }
            MapFmtError::W3iTruncated { need, at, len } => {
                write!(
                    f,
                    "w3i 版本域缺失 @ {at}：需 {need}B，仅余 {}B",
                    len.saturating_sub(*at)
                )
            }
        }
    }
}

impl std::error::Error for MapFmtError {}

/// 引擎流游标（FUN_6f04d310 边界检查 + 指针前移语义镜像；EOF=软缺省）。
///
/// 读原语宽度定谳（raw e0212d15c/d/e 伪码同体）：1B=d380/d3b0；2B=d3e0；
/// 4B=d460/d490/d520/d4c0/d4f0（五名同体）；cstr=dcb0（逐字节至 NUL 含 NUL
/// 消费或 cap 封顶；EOF 尾 *dest=0）。`u16` 尚无引擎体直证（d3e0 宽度由
/// v11 tile 六图尺寸等式+局部类型双证），故不对私。
pub struct FmtCursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> FmtCursor<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    /// 已消费字节数。
    pub fn position(&self) -> usize {
        self.pos
    }

    /// 未消费字节数（DotA w3i 实测有 1B 残留：引擎软缺省段缺席）。
    pub fn remaining(&self) -> usize {
        self.buf.len() - self.pos
    }

    fn need(&self, n: usize) -> bool {
        self.pos + n <= self.buf.len()
    }

    fn u8(&mut self) -> Option<u8> {
        if !self.need(1) {
            return None;
        }
        let v = self.buf[self.pos];
        self.pos += 1;
        Some(v)
    }

    fn u16(&mut self) -> Option<u16> {
        if !self.need(2) {
            return None;
        }
        let v = u16::from_le_bytes(self.buf[self.pos..self.pos + 2].try_into().unwrap());
        self.pos += 2;
        Some(v)
    }

    fn u32(&mut self) -> Option<u32> {
        if !self.need(4) {
            return None;
        }
        let v = u32::from_le_bytes(self.buf[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        Some(v)
    }

    /// cstr（FUN_6f04dcb0 镜像）：至 NUL（含 NUL 消费）或 cap 封顶；
    /// 返回 (内容, 是否遇到 NUL/封顶正常终止)。EOF=空内容缺省（引擎 *dest=0）。
    fn cstr(&mut self, cap: usize) -> (Vec<u8>, bool) {
        let mut out = Vec::new();
        while out.len() < cap {
            let Some(b) = self.u8() else {
                return (out, false);
            };
            if b == 0 {
                return (out, true);
            }
            out.push(b);
        }
        (out, true)
    }

    fn fourcc(&mut self) -> Option<[u8; 4]> {
        if !self.need(4) {
            return None;
        }
        let v = self.buf[self.pos..self.pos + 4].try_into().unwrap();
        self.pos += 4;
        Some(v)
    }

    /// 结构必需读：软缺省升显式错误（见 [`MapFmtError`] 注记）。
    fn need_u32(&mut self) -> Result<u32, MapFmtError> {
        self.u32().ok_or(MapFmtError::UnexpectedEof {
            need: 4,
            at: self.pos,
            len: self.buf.len(),
        })
    }
}

/// w3e v≥11 tile 记录（7B；FUN_6f743820 读序，字段名=引擎目标位置中性名）。
///
/// 语义边界（引擎处置，均出自伪码）：`short_a` 低 14 位入 rec[0]；`short_b`
/// 整体 <<18 入 rec[1]、bit14 → rec[3] u16@12 置 0x80；`flag_byte` 低 4 位为
/// level nibble（ctx+0xf0 上限钳制：上限 ≤ nibble 则清零）、bit4/5/6/7 →
/// rec[3] 置 0x2/0x4/0x10/0x40；`byte9`/`byte10` 直存（byte10 引擎默认 0xf0
/// 被本字节覆盖）。命名不引入引擎体外的语义假设（texture/detail 等俗称不采）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W3eTileV11 {
    pub short_a: u16,
    pub short_b: u16,
    pub flag_byte: u8,
    pub byte9: u8,
    pub byte10: u8,
}

impl W3eTileV11 {
    /// rec[0] 存储口径：short_a & 0x3fff。
    pub fn ground14(&self) -> u16 {
        self.short_a & 0x3fff
    }

    /// short_b bit14 → rec[3] u16@12 |= 0x80。
    pub fn short_b_bit14(&self) -> bool {
        self.short_b & 0x4000 != 0
    }

    /// rec[1] 载荷：short_b << 18（16 位域内移位结果）。
    pub fn short_b_shifted18(&self) -> u32 {
        (self.short_b as u32) << 18
    }

    /// level nibble（引擎按 ctx+0xf0 上限钳制后入 rec[2] byte8 低 4 位）。
    pub fn level_nibble(&self) -> u8 {
        self.flag_byte & 0xf
    }

    /// flag_byte bit4 → rec[3] |= 0x2。
    pub fn flag_bit4(&self) -> bool {
        self.flag_byte & 0x10 != 0
    }

    /// flag_byte bit5 → rec[3] |= 0x4。
    pub fn flag_bit5(&self) -> bool {
        self.flag_byte & 0x20 != 0
    }

    /// flag_byte bit6 → rec[3] |= 0x10。
    pub fn flag_bit6(&self) -> bool {
        self.flag_byte & 0x40 != 0
    }

    /// flag_byte bit7 → rec[3] |= 0x40。
    pub fn flag_bit7(&self) -> bool {
        self.flag_byte & 0x80 != 0
    }
}

/// w3e 引擎读法全解析（FUN_6f72ee70 + FUN_6f733230 + FUN_6f733490 读序转录）。
///
/// 域序（引擎定谳，见 [`w3e_engine`]）：魔法 4×1B 查表 → 版本 u32 → v≥6:
/// 1B 字母 + u32 旗 → u32 tileset 数 + n×4B id → v>6: u32 引用数 + m×4B →
/// u32 宽 + u32 高（引擎存 w-1/h-1）→ v>10: 2×u32（引擎体未消费，语义
/// UNPROVEN，raw 透出）→ w×h 个 tile。v<6 分支引擎默认 letter=0/flag=1（不读
/// 流）；v<11 tile stride 未取语料（FUN_6f7438d0 旧版径在库，不猜），tiles 留空。
pub fn parse_w3e_terrain(buf: &[u8]) -> Result<W3eTerrain, MapFmtError> {
    let mut c = FmtCursor::new(buf);
    let mut magic = [0u8; 4];
    for i in 0..4 {
        magic[i] = c.u8().ok_or(MapFmtError::UnexpectedEof {
            need: 1,
            at: c.position(),
            len: buf.len(),
        })?;
    }
    if magic != W3E_MAGIC {
        return Err(MapFmtError::W3eMagicMismatch { got: magic });
    }
    let version = c.need_u32()?;
    // 引擎门 C 语义：(1 < ver) && (ver - 3U < 9)——无符号回绕（ver<3 时减法回绕为巨数）。
    if !(version > 1 && version.wrapping_sub(3) < 9) {
        return Err(MapFmtError::W3eVersionOutside { got: version });
    }
    // v≥6：字母+旗；v<6：引擎默认（不读流）。
    let (tileset_letter, tileset_flag) = if version >= 6 {
        let letter = c.u8().ok_or(MapFmtError::UnexpectedEof {
            need: 1,
            at: c.position(),
            len: buf.len(),
        })?;
        (letter, c.need_u32()?)
    } else {
        (0, 1)
    };
    let n_ids = c.need_u32()?;
    let mut tileset_ids = Vec::new();
    for _ in 0..n_ids {
        tileset_ids.push(c.fourcc().ok_or(MapFmtError::UnexpectedEof {
            need: 4,
            at: c.position(),
            len: buf.len(),
        })?);
    }
    let mut ref_ids = Vec::new();
    if version > 6 {
        let n_refs = c.need_u32()?;
        for _ in 0..n_refs {
            ref_ids.push(c.fourcc().ok_or(MapFmtError::UnexpectedEof {
                need: 4,
                at: c.position(),
                len: buf.len(),
            })?);
        }
    }
    let width = c.need_u32()?;
    let height = c.need_u32()?;
    let tail10 = if version > 10 {
        let a = c.need_u32()?;
        let b = c.need_u32()?;
        Some((a, b))
    } else {
        None
    };
    let tiles_offset = c.position();
    let mut tiles = Vec::new();
    if version > 10 {
        let total = width as usize * height as usize;
        tiles.reserve(total);
        for i in 0..total {
            let short_a = c.u16().ok_or(MapFmtError::UnexpectedEof {
                need: 2,
                at: c.position(),
                len: buf.len(),
            })?;
            let short_b = c.u16().ok_or(MapFmtError::UnexpectedEof {
                need: 2,
                at: c.position(),
                len: buf.len(),
            })?;
            let flag_byte = c.u8().ok_or(MapFmtError::UnexpectedEof {
                need: 1,
                at: c.position(),
                len: buf.len(),
            })?;
            let byte9 = c.u8().ok_or(MapFmtError::UnexpectedEof {
                need: 1,
                at: c.position(),
                len: buf.len(),
            })?;
            let byte10 = c.u8().ok_or(MapFmtError::UnexpectedEof {
                need: 1,
                at: c.position(),
                len: buf.len(),
            })?;
            tiles.push(W3eTileV11 {
                short_a,
                short_b,
                flag_byte,
                byte9,
                byte10,
            });
            let _ = i;
        }
    }
    Ok(W3eTerrain {
        version,
        tileset_letter,
        tileset_flag,
        tileset_ids,
        ref_ids,
        width,
        height,
        tail10,
        tiles_offset,
        tiles,
        consumed: c.position(),
    })
}

/// w3e 引擎读法解析产物（见 [`parse_w3e_terrain`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3eTerrain {
    /// @4 版本（引擎门 [3,11]；六图恒 11）。
    pub version: u32,
    /// v≥6: 1B tileset 字母（旗==0 时引擎字母路径 FUN_6f72f640 入参；v<6 默认 0）。
    pub tileset_letter: u8,
    /// v≥6: u32 显式 tileset 装载旗（0=字母路径；非0=逐 id 装载支；v<6 默认 1）。
    pub tileset_flag: u32,
    /// u32 计数 + n×4B tileset id。
    pub tileset_ids: Vec<[u8; 4]>,
    /// v>6: u32 计数 + m×4B 引用 id（引擎装 0x150B 条目 @ctx+0x134）。
    pub ref_ids: Vec<[u8; 4]>,
    /// u32 宽（引擎存 w-1 → ctx+0xb4）。
    pub width: u32,
    /// u32 高（引擎存 h-1 → ctx+0xb8）。
    pub height: u32,
    /// v>10: 两个 raw u32（引擎体读后未消费，语义 UNPROVEN）。
    pub tail10: Option<(u32, u32)>,
    /// tile 簇起始偏移（=头消费尾；六图 69/81 两值，见摘要锚）。
    pub tiles_offset: usize,
    /// v≥11 tile 簇（w×h 个 7B 记录）；v<11 留空（旧版 stride UNPROVEN）。
    pub tiles: Vec<W3eTileV11>,
    /// 头+簇消费字节数（良构语料==文件长；摘要走查锚六图全等）。
    pub consumed: usize,
}

impl W3eTerrain {
    /// 尺寸等式（六图机械闭合锚）：tiles_offset + 7×w×h == consumed。
    pub fn v11_size_equation(&self) -> bool {
        self.version > 10
            && self.tiles_offset + W3E_TILE_STRIDE_V11 * self.width as usize * self.height as usize
                == self.consumed
    }
}

// ===== 刀15：W3I 分段字段流解析族（E-0212 事实A13 深消费 + 未决③ 处置） =====
//
// 证据：FUN_6f708620 全文 14350 字符（raw e0212i 在库）+ 读原语 dcb0/d4c0/d4f0
// （raw e0212d15e）+ 六图走查锚（摘要定谳二）。版本门 ver>25 拒；@4/@8 双 u32
// = v>15 才读的 struct+0/+4（未决③：定位定谳，语义 UNPROVEN）；v∈{18,19} 跳过
// +0x44c/+0x1e48 两 cstr 域（不读）；EOF=引擎软缺省（DotA v25 力段后截断实证）。

/// w3i 分段门缺省（引擎 param_1 运行值=FUN_6f709f70 传 *(ctx+8)，未取；
/// 产品面显式暴露，语料对拍取 3=全段）。
pub const W3I_SEGMENTS_FULL: u32 = 3;

/// w3i 计数段（引擎计数读软缺省 → count=None 不入项；DotA v25 尾段缺席实证）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iCountedList<T> {
    /// u32 计数（None=读时流尾软缺省，引擎计 0）。
    pub count: Option<u32>,
    pub items: Vec<T>,
}

/// w3i 玩家条目（引擎分配 stride 0x84；流上消费 32+len(name)+1）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iPlayer {
    /// d460×3 + d490：+0x00/+0x04/+0x08/+0x0c。
    pub fields_a: [Option<u32>; 4],
    /// cstr max 0x61 @+0x10。
    pub name: Vec<u8>,
    /// d520×2：+0x6c/+0x70。
    pub fields_e: [Option<u32>; 2],
    /// ver>4: d490×2 @+0x74/+0x78。
    pub fields_g: [Option<u32>; 2],
}

/// w3i 力条目（引擎分配 stride 0x6c；流上消费 8+len(name)+1）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iForce {
    /// d490×2 @+0x00/+0x04。
    pub fields: [Option<u32>; 2],
    /// cstr max 0x61 @+0x08。
    pub name: Vec<u8>,
}

/// w3i 升级可用性条目（ver≥12；分配 stride 0xa4）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iUpgradeAvail {
    /// d460 @+0x00。
    pub a: Option<u32>,
    /// cstr max 100 @+0x04。
    pub name: Vec<u8>,
    /// d460 @+0x68（行值数 n1）。
    pub n1: Option<u32>,
    /// n1 × d460 @+0x6c..。
    pub ids: Vec<Option<u32>>,
    /// 第二计数（行数 m）。
    pub m: Option<u32>,
    /// m ×（d490 @+0 + n1 × d490 @+4..；分配 stride 0x2c）。
    pub rows: Vec<W3iAvailRow>,
}

/// w3i 升级可用性行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iAvailRow {
    pub a: Option<u32>,
    pub vals: Vec<Option<u32>>,
}

/// w3i 科技可用性条目（ver≥24；分配 stride 0x78）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iTechAvail {
    /// d460 @+0x00。
    pub a: Option<u32>,
    /// cstr max 100 @+0x04。
    pub name: Vec<u8>,
    /// d460（组数 n2）。
    pub n2: Option<u32>,
    /// n2 ×（d460 n3 + n3 行，每行 d490×2=8B，流序 +4 先 / +0 后）。
    pub groups: Vec<Vec<[Option<u32>; 2]>>,
}

/// w3i 尾段集（param_1 门：≥1 玩家；≥2 力；≥3 科技/升级/可用性）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iSegmentData {
    /// param_1≥1（无条件计数读，软缺省）。
    pub players: W3iCountedList<W3iPlayer>,
    /// param_1≥2（ver<3 → count=None 空段，引擎 FUN_6f6f09e0 缺省径）。
    pub forces: W3iCountedList<W3iForce>,
    /// param_1≥3 且 ver≥6（ver<6 → count=None）。
    pub teches: W3iCountedList<[Option<u32>; 4]>,
    /// param_1≥3 且 ver≥7（ver<7 → count=None）。
    pub upgrades: W3iCountedList<[Option<u32>; 2]>,
    /// param_1≥3 且 ver≥12（ver<12 → count=None）。
    pub upgrade_avails: W3iCountedList<W3iUpgradeAvail>,
    /// param_1≥3 且 ver≥24（否则 count=None）。
    pub tech_avails: W3iCountedList<W3iTechAvail>,
}

/// w3i 引擎分段字段流解析（FUN_6f708620 全文转录；`segments`=引擎 param_1 门）。
///
/// 域序/版本门详见 `evidence/summaries/e0212d15-w3e-w3i.txt` 定谳二。要点：
/// v>15 前导双 u32（未决③ 定位）；+0x44c/+0x1e48 两 0x104 cstr 为 v∈{18,19}
/// 不读（v<18 读入栈弃——流上消费相同，产品不留存）；EOF 软缺省沿引擎原语。
pub fn parse_w3i_info(buf: &[u8], segments: u32) -> Result<W3iInfo, MapFmtError> {
    let mut c = FmtCursor::new(buf);
    let version = c.u32().ok_or(MapFmtError::W3iTruncated {
        need: 4,
        at: 0,
        len: buf.len(),
    })?;
    if version > W3I_VERSION_MAX {
        return Err(MapFmtError::W3iVersionRejected { got: version });
    }
    // v>15：前导双 u32 -> struct+0/+4（未决③：仅此版本带存在，语义 UNPROVEN）。
    let lead = if version > 15 {
        let a = c.u32();
        let b = c.u32();
        Some((a, b))
    } else {
        None
    };
    let (cstr_08, _) = c.cstr(0x6d);
    let (cstr_a6, _) = c.cstr(0x61);
    let (cstr_107, _) = c.cstr(0x301);
    let cstr_75 = if version > 7 {
        Some(c.cstr(0x31).0)
    } else {
        None
    };
    if version < 4 {
        if version < 9 {
            let _ = c.u32();
            let _ = c.u32();
        }
    } else if version < 9 {
        for _ in 0..6 {
            let _ = c.u32();
        }
    }
    let mut player_slots = [[None, None]; 4];
    for slot in &mut player_slots {
        slot[0] = c.u32();
        slot[1] = c.u32();
    }
    let pre_414 = if version > 13 {
        Some([c.u32(), c.u32(), c.u32(), c.u32()])
    } else {
        None
    };
    let pre_408 = if version != 0 {
        Some([c.u32(), c.u32()])
    } else {
        None
    };
    let mut flags: u32 = 0;
    if version > 1 {
        if version < 9 {
            let _ = c.u32(); // legacy local_15c
        }
        flags = c.u32().unwrap_or(0);
        if version < 15 {
            flags |= 0x800; // 引擎强制（FUN_6f708620：ver<0xf |= 0x800）
        }
    }
    let byte_444 = if version > 7 { c.u8() } else { None };
    let mut u32_448 = None;
    let mut cstr_44c = None;
    let mut cstr_642 = None;
    let mut cstr_550 = None;
    let mut cstr_5b1 = None;
    if version > 9 {
        if version > 0x10 {
            u32_448 = c.u32();
        }
        if version < 0x12 {
            let _ = c.cstr(0x104); // 栈（流上消费，目标弃）
        } else if version > 0x13 {
            cstr_44c = Some(c.cstr(0x104).0); // v∈{18,19} 不读
        }
        cstr_642 = Some(c.cstr(0x1801).0);
        if version > 10 {
            cstr_550 = Some(c.cstr(0x61).0);
            cstr_5b1 = Some(c.cstr(0x91).0);
        }
    }
    let mut u32_1e44 = None;
    let mut cstr_1e48 = None;
    let mut cstr_203e = None;
    let mut cstr_1f4c = None;
    let mut cstr_1fad = None;
    if version > 12 {
        if version > 0x10 {
            u32_1e44 = c.u32();
        }
        if version < 0x12 {
            let _ = c.cstr(0x104);
        } else if version > 0x13 {
            cstr_1e48 = Some(c.cstr(0x104).0);
        }
        cstr_203e = Some(c.cstr(0x1801).0);
        cstr_1f4c = Some(c.cstr(0x61).0);
        cstr_1fad = Some(c.cstr(0x91).0);
    }
    let seg3840 = if version > 0x12 {
        Some([c.u32(), c.u32(), c.u32(), c.u32(), c.u32()])
    } else {
        None
    };
    let u32_3854 = if version > 0x14 { c.u32() } else { None };
    let cstr_3858 = if version > 0x15 {
        Some(c.cstr(0x20).0)
    } else {
        None
    };
    let byte_3878 = if version > 0x16 { c.u8() } else { None };
    let u32_3879 = if version > 0x18 { c.u32() } else { None };

    // 尾段（param_1 门）。
    let players = if segments >= 1 {
        let count = c.u32();
        let mut items = Vec::new();
        if let Some(n) = count {
            for _ in 0..n {
                items.push(W3iPlayer {
                    fields_a: [c.u32(), c.u32(), c.u32(), c.u32()],
                    name: c.cstr(0x61).0,
                    fields_e: [c.u32(), c.u32()],
                    fields_g: if version > 4 {
                        [c.u32(), c.u32()]
                    } else {
                        [None, None]
                    },
                });
            }
        }
        W3iCountedList { count, items }
    } else {
        W3iCountedList {
            count: None,
            items: Vec::new(),
        }
    };
    let mut forces = W3iCountedList {
        count: None,
        items: Vec::new(),
    };
    let mut teches = W3iCountedList {
        count: None,
        items: Vec::new(),
    };
    let mut upgrades = W3iCountedList {
        count: None,
        items: Vec::new(),
    };
    let mut upgrade_avails = W3iCountedList {
        count: None,
        items: Vec::new(),
    };
    let mut tech_avails = W3iCountedList {
        count: None,
        items: Vec::new(),
    };
    if segments >= 2 {
        if version < 3 {
            // 引擎 FUN_6f6f09e0() 缺省径：不读。
        } else {
            let count = c.u32();
            if let Some(n) = count {
                for _ in 0..n {
                    forces.items.push(W3iForce {
                        fields: [c.u32(), c.u32()],
                        name: c.cstr(0x61).0,
                    });
                }
            }
            forces.count = count;
        }
        if segments >= 3 {
            if version >= 6 {
                let count = c.u32();
                if let Some(n) = count {
                    for _ in 0..n {
                        teches.items.push([c.u32(), c.u32(), c.u32(), c.u32()]);
                    }
                }
                teches.count = count;
            }
            if version >= 7 {
                let count = c.u32();
                if let Some(n) = count {
                    for _ in 0..n {
                        upgrades.items.push([c.u32(), c.u32()]);
                    }
                }
                upgrades.count = count;
            }
            if version >= 12 {
                let count = c.u32();
                if let Some(n) = count {
                    for _ in 0..n {
                        let a = c.u32();
                        let name = c.cstr(100).0;
                        let n1 = c.u32();
                        let mut ids = Vec::new();
                        if let Some(k) = n1 {
                            for _ in 0..k {
                                ids.push(c.u32());
                            }
                        }
                        let m = c.u32();
                        let mut rows = Vec::new();
                        if let Some(rows_n) = m {
                            for _ in 0..rows_n {
                                let ra = c.u32();
                                let mut vals = Vec::new();
                                if let Some(k) = n1 {
                                    for _ in 0..k {
                                        vals.push(c.u32());
                                    }
                                }
                                rows.push(W3iAvailRow { a: ra, vals });
                            }
                        }
                        upgrade_avails.items.push(W3iUpgradeAvail {
                            a,
                            name,
                            n1,
                            ids,
                            m,
                            rows,
                        });
                    }
                }
                upgrade_avails.count = count;
            }
            if version >= 24 {
                let count = c.u32();
                if let Some(n) = count {
                    for _ in 0..n {
                        let a = c.u32();
                        let name = c.cstr(100).0;
                        let n2 = c.u32();
                        let mut groups = Vec::new();
                        if let Some(g) = n2 {
                            for _ in 0..g {
                                let n3 = c.u32();
                                let mut row = Vec::new();
                                if let Some(k) = n3 {
                                    for _ in 0..k {
                                        // 每行 d490×2（8B）：+4 先读、+0 后读（引擎写序）。
                                        let v4 = c.u32();
                                        let v0 = c.u32();
                                        row.push([v4, v0]);
                                    }
                                }
                                groups.push(row);
                            }
                        }
                        tech_avails.items.push(W3iTechAvail {
                            a,
                            name,
                            n2,
                            groups,
                        });
                    }
                }
                tech_avails.count = count;
            }
        }
    }
    Ok(W3iInfo {
        version,
        lead,
        cstr_08,
        cstr_a6,
        cstr_107,
        cstr_75,
        player_slots,
        pre_414,
        pre_408,
        flags,
        byte_444,
        u32_448,
        cstr_44c,
        cstr_642,
        cstr_550,
        cstr_5b1,
        u32_1e44,
        cstr_1e48,
        cstr_203e,
        cstr_1f4c,
        cstr_1fad,
        seg3840,
        u32_3854,
        cstr_3858,
        byte_3878,
        u32_3879,
        segments: W3iSegmentData {
            players,
            forces,
            teches,
            upgrades,
            upgrade_avails,
            tech_avails,
        },
        consumed: c.position(),
    })
}

/// w3i 引擎分段流解析产物（见 [`parse_w3i_info`]）。字段名=引擎目标偏移中性名
/// （+0x44c v≥20 语料语义锚：DotA 实读 `LoadingScreen.mdx`，语义命名仍不采）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iInfo {
    /// @0 版本（门 ≤25）。
    pub version: u32,
    /// v>15 前导双 u32（struct+0/+4；未决③：None=v≤15 不存在该域）。
    pub lead: Option<(Option<u32>, Option<u32>)>,
    /// cstr max 0x6d @+0x08。
    pub cstr_08: Vec<u8>,
    /// cstr max 0x61 @+0xa6。
    pub cstr_a6: Vec<u8>,
    /// cstr max 0x301 @+0x107。
    pub cstr_107: Vec<u8>,
    /// cstr max 0x31 @+0x75（v>7）。
    pub cstr_75: Option<Vec<u8>>,
    /// 4×(u32,u32) @+0x420..+0x440。
    pub player_slots: [[Option<u32>; 2]; 4],
    /// v>13: 4×d4c0 @+0x414/+0x41c/+0x410/+0x418。
    pub pre_414: Option<[Option<u32>; 4]>,
    /// v≠0: 2×d4c0 @+0x408/+0x40c。
    pub pre_408: Option<[Option<u32>; 2]>,
    /// v>1: u32 flags @+0x440（v<15 强制 |0x800；读缺省计 0）。
    pub flags: u32,
    /// v>7: 1B @+0x444。
    pub byte_444: Option<u8>,
    /// v>17: u32 @+0x448。
    pub u32_448: Option<u32>,
    /// v≥20: cstr max 0x104 @+0x44c（v<18 读入栈弃；v∈{18,19} 不读 → None）。
    pub cstr_44c: Option<Vec<u8>>,
    /// v>9: cstr max 0x1801 @+0x642。
    pub cstr_642: Option<Vec<u8>>,
    /// v>10: cstr max 0x61 @+0x550。
    pub cstr_550: Option<Vec<u8>>,
    /// v>10: cstr max 0x91 @+0x5b1。
    pub cstr_5b1: Option<Vec<u8>>,
    /// v>17: u32 @+0x1e44。
    pub u32_1e44: Option<u32>,
    /// v≥20: cstr max 0x104 @+0x1e48（v∈{18,19} 不读 → None）。
    pub cstr_1e48: Option<Vec<u8>>,
    /// v>12: cstr max 0x1801 @+0x203e。
    pub cstr_203e: Option<Vec<u8>>,
    /// v>12: cstr max 0x61 @+0x1f4c。
    pub cstr_1f4c: Option<Vec<u8>>,
    /// v>12: cstr max 0x91 @+0x1fad。
    pub cstr_1fad: Option<Vec<u8>>,
    /// v>18: 5×4B @+0x3840..+0x3850。
    pub seg3840: Option<[Option<u32>; 5]>,
    /// v>20: u32 @+0x3854。
    pub u32_3854: Option<u32>,
    /// v>21: cstr max 0x20 @+0x3858。
    pub cstr_3858: Option<Vec<u8>>,
    /// v>22: 1B @+0x3878。
    pub byte_3878: Option<u8>,
    /// v>24: u32 @+0x3879（d4f0=4B）。
    pub u32_3879: Option<u32>,
    /// 尾段集（param_1 门）。
    pub segments: W3iSegmentData,
    /// 消费字节数（五图良构==文件长；DotA=638 残 1B，见摘要锚）。
    pub consumed: usize,
}

impl W3iInfo {
    /// 未消费字节数（引擎软缺省段缺席残留；良构五图=0）。
    pub fn unconsumed(&self, len: usize) -> usize {
        len.saturating_sub(self.consumed)
    }
}

// ===== 装载序编排行为面（2026-11-13 深夜消费写码班刀2；E-0212 事实A 全链转录） =====
//
// 证据：e0212.md 事实A1-A4（raw a-j 伪码全文在库）+ E-0190（FUN_6f2c4c30 消费体
// 全解）+ E-0228（事实⑤运行期精化：.w3g 尾缀=DAT_6f951c24 零桥直读定谳、地图支
// 0x8000 置位+暂存清零运行期坐实、WorldEdit test 相位标记 DAT_6fbe5250）。
// 全模型 headless 纯语义；锚用 loadchain 契约常量；不实现运行期宿主面（禁跑纪律）。

pub mod loadchain_flow {
    /// `.w3g` 录像尾缀（DAT_6f951c24；零桥直读 `2e 77 33 67` 定谳，E-0228 未决⑤闭合）。
    pub const REPLAY_SUFFIX: &[u8] = b".w3g";
    /// 地图格式探测尾缀表首（DAT_6f98530c；零桥直读实为 `"dColumnHeader%d"`——
    /// **E-0190「尾缀比较 DAT_6f98530c」读法勘正候选**：该址非尾缀串；地图支
    /// 尾缀判定实走 FUN_6f287510 的 Ordinal_506/509 规范化（事实A1-3）。
    pub const MAP_SUFFIX_TABLE_VA: u32 = 0x6f98_530c;
    /// 地图标志全局（DAT_6fb69030 bit0x8000；E-0190+E-0228 运行期坐实）。
    pub const MAP_FLAG_ADDR: u32 = 0x6fb6_9030;
    /// 地图标志置位掩码。
    pub const MAP_FLAG_BIT: u32 = 0x8000;
    /// WorldEdit test 相位标记（DAT_6fbe5250 装载后改写实读 `WorldEdit`；
    /// E-0228 深夜二班节）。
    pub const TEST_PHASE_MARKER: &[u8] = b"WorldEdit";
    /// FUN_6f2876a0 旗标宏基（`0x1000000 << (bit & 0x1f)`）。
    pub const REQUEST_FLAG_BASE: u32 = 0x0100_0000;
    /// 世界启动旗标位（FUN_6f2848d0→FUN_6f1c5bb0(local_8c & 0x80000)）。
    pub const WORLD_START_FLAG: u32 = 0x0008_0000;
    /// 装载核旗标折叠掩码（FUN_6f1c60a0：`((x&0x20)<<2 | (x&0x40)) << 0xe`）。
    pub const CORE_FOLD_MASK_20: u32 = 0x20;
    pub const CORE_FOLD_MASK_40: u32 = 0x40;
    /// 会话旗标域偏移（装载核尾 `+0x38 位或`）。
    pub const SESSION_FLAG_OFF: u32 = 0x38;
    /// 录像支成功态三元组（FUN_6f2c4c30：`{+0x358=1, +0x35c=0, +0x360=0}`）。
    pub const REPLAY_OK_STATE: (u32, u32, u32) = (1, 0, 0);
    /// 会话请求登记门位（FUN_6f2850c0：`param_3 & 0x200 == 0` 分流）。
    pub const SESSION_GATE_BIT: u32 = 0x200;

    /// 输入分流（FUN_6f2c4c30 头段转录）：值空→Idle；`.w3g` 尾缀→Replay；
    /// 其余→Map。
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Branch {
        Idle,
        Replay,
        Map,
    }

    pub fn classify(staging: &[u8]) -> Branch {
        if staging.is_empty() {
            Branch::Idle
        } else if staging.ends_with(REPLAY_SUFFIX) {
            Branch::Replay
        } else {
            Branch::Map
        }
    }

    /// 旗标宏（FUN_6f2876a0 EDX 入参构造：`base | 0x1000000 << (bit & 0x1f)`）。
    pub fn request_flags(base: u32, bit: u32) -> u32 {
        base | REQUEST_FLAG_BASE.wrapping_shl(bit & 0x1f)
    }

    /// 装载核旗标折叠（FUN_6f1c60a0：`((x&0x20)<<2 | (x&0x40)) << 0xe`）。
    pub fn core_flag_fold(x: u32) -> u32 {
        (((x & CORE_FOLD_MASK_20) << 2) | (x & CORE_FOLD_MASK_40)) << 0xe
    }

    /// 会话请求登记门（FUN_6f2850c0 锚①转录）：
    /// `param_3 & 0x200 == 0` → 走安装根档存在门；否则 → 档内地图文件存在门。
    /// 两门都以「探测返回真」为通过。失败 = None（锚①整体返 0）。
    pub fn session_gate<E>(flags: u32, map_path: &[u8], probe: E) -> Option<()>
    where
        E: FnOnce(&[u8]) -> bool,
    {
        if flags & SESSION_GATE_BIT == 0 {
            // 安装根档门：FUN_6f76ed90() 非 0（无参安装根探测）。
            if probe(map_path) {
                Some(())
            } else {
                None
            }
        } else {
            // 档内地图文件门：Ordinal_289(0, path, 1) 非 0。
            if probe(map_path) {
                Some(())
            } else {
                None
            }
        }
    }

    /// 启动体门（FUN_6f2848d0 锚②转录）：路径空 ∨ 档内不存在 → 失败块。
    pub fn start_gate<E>(map_path: &[u8], exists: E) -> bool
    where
        E: FnOnce(&[u8]) -> bool,
    {
        !map_path.is_empty() && exists(map_path)
    }

    /// 分流执行序模型（FUN_6f2c4c30 全序转录；`staging` 输入，产出动作序列）。
    /// 录像支：装载入屏 → 置 REPLAY_OK_STATE → 暂存清零；
    /// 地图支：拷贝+暂存清零 → 探测 → 0x8000 置位 → 请求发起。
    /// 探测失败时地图支止于「拷贝+清零」（E-0228 运行期：探测失败分支不置
    /// 0x8000 不发起——实测 `0x8000 已置+装载回落` 为探测通过后下游失败形态）。
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum FlowStep {
        LoadReplayScreen,
        SetReplayOkState,
        ClearStaging,
        ProbeMapFormat,
        SetMapFlag,
        IssueRequest { flags: u32 },
    }

    pub fn run_flow(staging: &[u8], probe_ok: bool, flag_bit: u32) -> Vec<FlowStep> {
        let mut steps = Vec::new();
        match classify(staging) {
            Branch::Idle => {}
            Branch::Replay => {
                steps.push(FlowStep::LoadReplayScreen);
                steps.push(FlowStep::SetReplayOkState);
                steps.push(FlowStep::ClearStaging);
            }
            Branch::Map => {
                // 拷贝+清零（E-0190：未命中录像 → 拷贝+清零先行）。
                steps.push(FlowStep::ClearStaging);
                if probe_ok {
                    steps.push(FlowStep::ProbeMapFormat);
                    steps.push(FlowStep::SetMapFlag);
                    steps.push(FlowStep::IssueRequest {
                        flags: request_flags(0, flag_bit),
                    });
                }
            }
        }
        steps
    }

    /// 嵌套挂载尾缀判定（FUN_6f702cd0/FUN_6f6f1060 转录）：
    /// `.w3m`/`.w3x` → 地图；`.w3n` → 战役；余 → None。
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ContainerKind {
        W3m,
        W3x,
        W3n,
    }

    pub fn container_kind(path: &[u8]) -> Option<ContainerKind> {
        if path.ends_with(b".w3m") {
            Some(ContainerKind::W3m)
        } else if path.ends_with(b".w3x") {
            Some(ContainerKind::W3x)
        } else if path.ends_with(b".w3n") {
            Some(ContainerKind::W3n)
        } else {
            None
        }
    }

    /// 装载核执行序（FUN_6f1c60a0 转录；校验编排依 CHECKSUM_EXTS 序——
    /// 复用 `super::CHECKSUM_EXTS`）。
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CoreStep {
        RotateChecksums,
        Sha1Checksums,
        ScriptLoadCommonJ,
        ScriptLoadBlizzardJ,
        FoldSessionFlags,
    }

    pub fn core_sequence() -> Vec<CoreStep> {
        vec![
            CoreStep::RotateChecksums,
            CoreStep::Sha1Checksums,
            CoreStep::ScriptLoadCommonJ,
            CoreStep::ScriptLoadBlizzardJ,
            CoreStep::FoldSessionFlags,
        ]
    }
}

#[cfg(test)]
mod loadchain_flow_tests {
    use super::loadchain_flow::*;

    #[test]
    fn classify_three_branches() {
        assert_eq!(classify(b""), Branch::Idle);
        assert_eq!(classify(b"D:\\x\\replay.w3g"), Branch::Replay);
        assert_eq!(classify(b"(8)Battleground.w3m"), Branch::Map);
        assert_eq!(classify(b"dota.w3x"), Branch::Map);
    }

    #[test]
    fn replay_suffix_is_w3g() {
        // E-0228 未决⑤闭合锚：尾缀=".w3g"（零桥直读 2e773367）。
        assert_eq!(REPLAY_SUFFIX, b".w3g");
    }

    #[test]
    fn request_flag_macro() {
        // FUN_6f2876a0：0x1000000<<(bit&0x1f)；bit=1 → 0x2000000。
        assert_eq!(request_flags(0, 1), 0x0200_0000);
        assert_eq!(request_flags(0x8000, 0), 0x0100_8000);
        // bit 超界折叠 &0x1f。
        assert_eq!(request_flags(0, 33), request_flags(0, 1));
    }

    #[test]
    fn core_fold_matches_pseudo() {
        // FUN_6f1c60a0：((x&0x20)<<2 | (x&0x40)) << 0xe。
        assert_eq!(core_flag_fold(0x20), 0x80 << 0xe);
        assert_eq!(core_flag_fold(0x40), 0x40 << 0xe);
        assert_eq!(core_flag_fold(0x60), 0xc0 << 0xe);
        assert_eq!(core_flag_fold(0x0f), 0);
    }

    #[test]
    fn flow_map_branch_puts_flag_then_request() {
        let steps = run_flow(b"(8)Battleground.w3m", true, 1);
        assert_eq!(
            steps,
            vec![
                FlowStep::ClearStaging,
                FlowStep::ProbeMapFormat,
                FlowStep::SetMapFlag,
                FlowStep::IssueRequest { flags: 0x0200_0000 },
            ]
        );
    }

    #[test]
    fn flow_probe_fail_stops_after_clear() {
        // 探测失败：止于清零（E-0228 空 .w3g 观察同形；不置 0x8000 不发起）。
        let steps = run_flow(b"empty.w3x", false, 1);
        assert_eq!(steps, vec![FlowStep::ClearStaging]);
    }

    #[test]
    fn flow_replay_branch_clears_after_ok_state() {
        let steps = run_flow(b"r.w3g", true, 1);
        assert_eq!(
            steps,
            vec![
                FlowStep::LoadReplayScreen,
                FlowStep::SetReplayOkState,
                FlowStep::ClearStaging,
            ]
        );
    }

    #[test]
    fn flow_idle_noop() {
        assert_eq!(run_flow(b"", true, 1), vec![]);
    }

    #[test]
    fn container_suffix_routing() {
        assert_eq!(container_kind(b"a.w3m"), Some(ContainerKind::W3m));
        assert_eq!(container_kind(b"a.W3X"), None); // 引擎尾缀判定大小写敏感口径（E-0039 509 直比）
        assert_eq!(container_kind(b"a.w3n"), Some(ContainerKind::W3n));
        assert_eq!(container_kind(b"a.w3z"), None);
    }

    #[test]
    fn core_sequence_order() {
        // 装载核序：rotate → sha1 → common.j → blizzard.j → 旗标折叠。
        assert_eq!(
            core_sequence(),
            vec![
                CoreStep::RotateChecksums,
                CoreStep::Sha1Checksums,
                CoreStep::ScriptLoadCommonJ,
                CoreStep::ScriptLoadBlizzardJ,
                CoreStep::FoldSessionFlags,
            ]
        );
    }

    #[test]
    fn gates_fail_closed() {
        // 锚①②：失败面一律返空/假。
        assert_eq!(session_gate(0, b"x", |_| false), None);
        assert_eq!(session_gate(0x200, b"x", |_| true), Some(()));
        assert!(!start_gate(b"", |_| true));
        assert!(!start_gate(b"p", |_| false));
        assert!(start_gate(b"p", |_| true));
    }

    #[test]
    fn constants_match_evidence() {
        assert_eq!(MAP_FLAG_BIT, 0x8000);
        assert_eq!(WORLD_START_FLAG, 0x0008_0000);
        assert_eq!(SESSION_GATE_BIT, 0x200);
        assert_eq!(TEST_PHASE_MARKER, b"WorldEdit");
        assert_eq!(REPLAY_OK_STATE, (1, 0, 0));
    }
}
