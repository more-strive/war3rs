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
