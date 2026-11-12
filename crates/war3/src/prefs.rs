//! CPreferencesWar3 偏好表与读写契约（Game.dll `.rdata` / 静态代码面）。
//!
//! 证据链：
//! - E-0005：读取器 `FUN_6f023ed0` 域 `0..0x4e`（79 项）、未命中以 `atol(默认值串)` 取值后回存。
//! - E-0009：表区与串池形状（79×16、子键指针数组、blob 布局）。
//! - E-0028：本实现 + 真档回归双实现对照。
//! - **E-0032**：表基址与字段偏移代码级定案（`0x6f950dc8` 起 79×16，
//!   `{char* 名称; int 子键索引; int 值类型; char* 默认值}`），名称由**数组直索引**
//!   而非链式假设；读侧数值/字符串双路、写侧选择器哨兵、注册表键构造全部落代码。
//! - **E-0036**：79 项表编入 [`ENTRY_DATA`] + 运行时缓存/装载/保存（注册表后端注入），
//!   编入副本与真档逐项一致、值类型/选择器/写侧物化由证据测试锚定。
//!
//! 勘误（E-0032 对 E-0009/E-0028 的订正）：旧实现按 `0x6f950dd0` 取基址，
//! 名称靠「前项第 3 字段」链式补偿才凑对，子键索引整体错位一项（Video 组被记成
//! 22 项，实为 23 项；末项 `chatsupport` 实属 `\Misc`，非「被 `\Video` 常量占用」）。
//!
//! 未取证、故不复现的部分：缓存桶结构（`this+0x44`/`this+0x4c` 数值桶、
//! `this+0x1c`/`this+0x24` 字符串桶的节点布局与扩容算法）、`FUN_6f023cc0` 的用途
//! （读后丢弃）、序号族 421–426/501–503 的导出归属。本模块的运行时缓存只实现
//! **接口级可观察行为**（命中/未命中取默认并回存、数值与字符串两套缓存分离），
//! 不冒充桶布局等价。
//!
//! 运行时（PROJECT.md「成品资产策略」：成品不读 Game.dll）：79 项表以
//! [`ENTRY_DATA`] 编入二进制；注册表访问经 [`RegistryStore`] 由调用方注入。
//! hive 与 `Software\Blizzard Entertainment\` 根前缀尚未取证，本模块不猜。

use crate::pe::PeImage;
use std::collections::HashMap;

/// 表基址 RVA（E-0032 代码级：`{name, subkey, kind, default}`，= VA 0x6f950dc8）。
pub const TABLE_RVA: u32 = 0x0095_0dc8;
/// 表项数：偏好域 `0..0x4e`（E-0005 读侧边界 + E-0032 写侧 0x50 全量循环上界）。
pub const ENTRY_COUNT: usize = 79;
/// 表项字节数（4 个 dword，E-0009/E-0032）。
pub const ENTRY_SIZE: usize = 16;
/// 最大合法 id（读侧 `0x4e < id` 即失败，E-0005/E-0032）。
pub const MAX_ID: u32 = 0x4e;
/// 写侧哨兵：无操作（`FUN_6f025550` 立即返回，E-0032）。
pub const SELECTOR_NONE: u32 = 0x4f;
/// 写侧哨兵：全量（循环 `0..0x4e`，E-0032 `FUN_6f025550`/`FUN_6f024bf0`）。
pub const SELECTOR_ALL: u32 = 0x50;

/// 字段偏移（E-0032 三处独立解引用同一基址）。
pub const OFF_NAME: u32 = 0;
pub const OFF_SUBKEY: u32 = 4;
pub const OFF_KIND: u32 = 8;
pub const OFF_DEFAULT: u32 = 12;

/// 名称/默认值串池 RVA（= `\Sound` 串起点，E-0009）。
pub const BLOB_RVA: u32 = 0x0095_12c0;
/// 子键指针数组 RVA（6 项 + NULL，E-0009）。
pub const SUBKEY_ARRAY_RVA: u32 = 0x0095_0dac;
/// 子键数（`\Video \Sound \Gameplay \String \Misc \Map`）。
pub const SUBKEY_COUNT: usize = 6;
/// 空串常量 VA（8 字节全零；字符串型默认值指向此，E-0009/E-0032）。
pub const EMPTY_STRING_VA: u32 = 0x6f95_0d90;
/// 注册表根键（`Ordinal_501(buf,"Warcraft III",0x104)`，E-0005/E-0032）。
pub const KEY_ROOT: &str = "Warcraft III";
/// 写侧字符串缓冲上限（读串 `0x1000`，写串同值，E-0032）。
pub const STRING_MAX: u32 = 0x1000;

/// 串池扫描窗口上限（实际以字符串样式终止点为界，E-0009）。
const BLOB_SCAN_WINDOW: u32 = 0x1000;
/// 单串读取上限（防越界）。
const CSTR_MAX: usize = 96;

/// 注册表子键族（索引即表项第 2 字段，E-0009 结构证据 + E-0032 直索引）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SubKey {
    Video,
    Sound,
    Gameplay,
    String,
    Misc,
    Map,
}

impl SubKey {
    /// 子键索引 → 子键；越界返回 `None`。
    pub fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::Video),
            1 => Some(Self::Sound),
            2 => Some(Self::Gameplay),
            3 => Some(Self::String),
            4 => Some(Self::Misc),
            5 => Some(Self::Map),
            _ => None,
        }
    }

    /// 子键名（含前导反斜杠，与 `.rdata` 串一致）。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Video => "\\Video",
            Self::Sound => "\\Sound",
            Self::Gameplay => "\\Gameplay",
            Self::String => "\\String",
            Self::Misc => "\\Misc",
            Self::Map => "\\Map",
        }
    }

    /// 注册表子键路径（`"Warcraft III" + 子键`，E-0032 `Ordinal_501`/`Ordinal_503` 形状）。
    pub fn registry_key(self) -> String {
        let mut key = String::with_capacity(KEY_ROOT.len() + self.as_str().len());
        key.push_str(KEY_ROOT);
        key.push_str(self.as_str());
        key
    }
}

/// 值类型（表项第 3 字段 f0）。E-0032 代码级证据：
/// 构造器按 0/1 计数分配两套缓存（`this+0x44` 数值 / `this+0x1c` 字符串），
/// 读、写、应用分发全部按该字段二选一。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    /// 0：整型，读取走 `atol(默认值串)`，应用走 `FUN_6f023310` 的 switch。
    Int,
    /// 1：字符串型，读取取默认值串整串，应用为 `FUN_6f023300`（恒 0，无动作）。
    Text,
}

impl ValueKind {
    /// 表项原值 → 值类型；0/1 之外为未取证取值。
    pub fn from_flag(flag: i32) -> Option<Self> {
        match flag {
            0 => Some(Self::Int),
            1 => Some(Self::Text),
            _ => None,
        }
    }

    /// 值类型 → 表项原值。
    pub fn flag(self) -> i32 {
        match self {
            Self::Int => 0,
            Self::Text => 1,
        }
    }

    /// 读取后是否有应用动作。`FUN_6f023310`（整型）按 id 分发消费方，
    /// `FUN_6f023300`（字符串型）恒返回 0——故字符串型无应用动作（E-0032）。
    pub fn has_apply_action(self) -> bool {
        matches!(self, Self::Int)
    }
}

/// 写侧/装载侧形参语义（E-0032 `FUN_6f025550` / `FUN_6f024bf0`）：
/// `0x4f` 立即返回、`0x50` 遍历全部 id、其余按单 id 处理。
/// 单 id 分支在写侧未见上界校验，越界值属未取证行为，显式建模为 `OutOfRange`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selector {
    /// `0x4f`：无操作。
    None,
    /// `0x50`：全部 79 项。
    All,
    /// 单个偏好 id（`0..=0x4e`）。
    One(u32),
    /// 以上之外的形参（未取证，不作猜测处理）。
    OutOfRange(u32),
}

impl Selector {
    /// 形参 → 选择器。
    pub fn from_param(param: u32) -> Self {
        if param == SELECTOR_NONE {
            Self::None
        } else if param == SELECTOR_ALL {
            Self::All
        } else if param <= MAX_ID {
            Self::One(param)
        } else {
            Self::OutOfRange(param)
        }
    }

    /// 展开为要处理的 id 序列（`None` 为空，`All` 为 0..=0x4e）。
    pub fn ids(self) -> Vec<u32> {
        match self {
            Self::None | Self::OutOfRange(_) => Vec::new(),
            Self::All => (0..=MAX_ID).collect(),
            Self::One(id) => vec![id],
        }
    }
}

/// 一个偏好表项（字段语义已由 E-0032 代码级证实，不再以 f0/f3 占位命名）。
#[derive(Debug, Clone, Copy)]
pub struct PrefEntry<'a> {
    /// 表项序号（= 偏好域 id，0..78）。
    pub index: usize,
    /// 名称串（注册表值名，直索引数组）。
    pub name: &'a str,
    /// 默认值串（字符串型为空串常量）。
    pub default_value: &'a str,
    /// 值类型（表项第 3 字段）。
    pub kind: ValueKind,
    /// 子键索引原值（表项第 2 字段）。
    pub subkey_index: i32,
    /// 子键归属（由子键索引映射；越界为 `None`）。
    pub subkey: Option<SubKey>,
}

impl PrefEntry<'_> {
    /// 注册表值名——即表项名称（E-0032：`Ordinal_423/422/426/425` 第二实参直索引名称数组）。
    pub fn registry_value_name(&self) -> &str {
        self.name
    }

    /// 注册表子键路径；子键索引越界时为 `None`（不猜归属）。
    pub fn registry_key(&self) -> Option<String> {
        self.subkey.map(SubKey::registry_key)
    }

    /// 整型默认值（`atol` 语义）。字符串型项调用此方法无意义，须先判 `kind`。
    pub fn default_int(&self) -> i64 {
        atol(self.default_value)
    }

    /// 字符串型默认值（整串，不经过 `atol`）。
    pub fn default_text(&self) -> &str {
        self.default_value
    }
}

/// 串池形状（供证据测试比对，非运行时行为）。
#[derive(Debug, Clone, Copy)]
pub struct Shape {
    pub blob_start_rva: u32,
    pub blob_end_rva: u32,
    pub blob_string_count: usize,
    pub blob_eight_aligned: usize,
}

/// 解析失败原因（宁愿红，不猜）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrefsError {
    /// 表区不在文件映射内。
    TableOutOfRange,
    /// 第 i 项字段读不出。
    EntryOutOfRange(usize),
    /// 子键指针数组读不出。
    SubkeyArrayOutOfRange,
    /// 子键指针未落在串池串起点上（E-0009 布局假设破裂）。
    SubkeyNotInBlob,
    /// 串池在 RVA 处读不出或不以 NUL 结尾。
    BlobBroken(u32),
    /// 串池扫描越过窗口上限（无终止点）。
    BlobScanOverflow,
    /// 第 i 项名称指针未落在串池串起点上（E-0032 直索引结构破裂）。
    NameNotInBlob(usize),
    /// 名称重复或为空。
    BadName(usize),
    /// 第 i 项默认值指针既非串池串起点也非空串常量。
    DefaultValueBroken(usize),
    /// 第 i 项值类型字段不是 0/1。
    KindUnknown(usize),
}

/// C `atol` 语义（E-0005：读者以 atol 取默认值）。
///
/// 前导空白 → 可选符号 → 十进制数字，遇非数字即停；无数字为 0；
/// 溢出饱和（C 为未定义行为，此处取可复现的饱和值）。
pub fn atol(text: &str) -> i64 {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() && (bytes[i] == b' ' || (b'\t'..=b'\r').contains(&bytes[i])) {
        i += 1;
    }
    let mut negative = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }
    let mut value: i64 = 0;
    let mut digits = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        value = value
            .saturating_mul(10)
            .saturating_add(i64::from(bytes[i] - b'0'));
        i += 1;
        digits += 1;
    }
    if digits == 0 {
        return 0;
    }
    if negative {
        value.saturating_neg()
    } else {
        value
    }
}

/// 偏好静态表（79 项，物理顺序即偏好域 id 顺序）。
#[derive(Debug)]
pub struct PreferencesTable<'a> {
    entries: Vec<PrefEntry<'a>>,
    shape: Shape,
}

impl<'a> PreferencesTable<'a> {
    /// 从 Game.dll 映像解析偏好表。
    ///
    /// 结构（E-0032 代码级）：`TABLE_RVA` 起 79 个 16 字节项
    /// `{char* 名称; int 子键索引; int 值类型; char* 默认值}`；名称逐个直索引，
    /// 与读侧 `(&PTR_s_reswidth_6f950dc8)[id*4]` 一致，不再依赖链式假设。
    pub fn parse(image: &PeImage<'a>) -> Result<Self, PrefsError> {
        let (blob, blob_end_rva) = scan_blob(image)?;
        let starts: Vec<u32> = blob.iter().map(|(rva, _)| *rva).collect();

        // 子键指针数组：6 项 + NULL；元素 0 指向表尾内联 "\Video" 常量（不在串池内）。
        let mut subkey_rvas = Vec::with_capacity(SUBKEY_COUNT);
        for k in 0..SUBKEY_COUNT {
            let ptr = image
                .read_u32(SUBKEY_ARRAY_RVA + 4 * k as u32)
                .ok_or(PrefsError::SubkeyArrayOutOfRange)?;
            let rva = image
                .va_to_rva(ptr)
                .ok_or(PrefsError::SubkeyArrayOutOfRange)?;
            subkey_rvas.push(rva);
        }
        for rva in subkey_rvas.iter().skip(1) {
            if !starts.contains(rva) {
                return Err(PrefsError::SubkeyNotInBlob);
            }
        }

        let mut entries = Vec::with_capacity(ENTRY_COUNT);
        for i in 0..ENTRY_COUNT {
            let base = TABLE_RVA + (i * ENTRY_SIZE) as u32;
            let name_ptr = image
                .read_u32(base + OFF_NAME)
                .ok_or(PrefsError::EntryOutOfRange(i))?;
            let subkey_index = image
                .read_i32(base + OFF_SUBKEY)
                .ok_or(PrefsError::EntryOutOfRange(i))?;
            let kind_flag = image
                .read_i32(base + OFF_KIND)
                .ok_or(PrefsError::EntryOutOfRange(i))?;
            let default_ptr = image
                .read_u32(base + OFF_DEFAULT)
                .ok_or(PrefsError::EntryOutOfRange(i))?;

            let name_rva = image
                .va_to_rva(name_ptr)
                .ok_or(PrefsError::NameNotInBlob(i))?;
            if !starts.contains(&name_rva) {
                return Err(PrefsError::NameNotInBlob(i));
            }
            let name = image
                .cstr(name_rva, CSTR_MAX)
                .ok_or(PrefsError::NameNotInBlob(i))?;
            if name.is_empty() {
                return Err(PrefsError::BadName(i));
            }
            if entries.iter().any(|e: &PrefEntry| e.name == name) {
                return Err(PrefsError::BadName(i));
            }

            let kind = ValueKind::from_flag(kind_flag).ok_or(PrefsError::KindUnknown(i))?;

            let default_rva = image
                .va_to_rva(default_ptr)
                .ok_or(PrefsError::DefaultValueBroken(i))?;
            let default_value = if default_ptr == EMPTY_STRING_VA {
                ""
            } else if starts.contains(&default_rva) {
                image
                    .cstr(default_rva, CSTR_MAX)
                    .ok_or(PrefsError::DefaultValueBroken(i))?
            } else {
                return Err(PrefsError::DefaultValueBroken(i));
            };

            entries.push(PrefEntry {
                index: i,
                name,
                default_value,
                kind,
                subkey_index,
                subkey: SubKey::from_index(subkey_index),
            });
        }

        let shape = Shape {
            blob_start_rva: BLOB_RVA,
            blob_end_rva,
            blob_string_count: blob.len(),
            blob_eight_aligned: blob.iter().filter(|(rva, _)| rva % 8 == 0).count(),
        };

        Ok(Self { entries, shape })
    }

    /// 全部表项（物理顺序 = 偏好域 id 顺序）。
    pub fn entries(&self) -> &[PrefEntry<'a>] {
        &self.entries
    }

    /// 串池形状信息。
    pub fn shape(&self) -> Shape {
        self.shape
    }

    /// 按 id 取表项（读侧域 `0..=0x4e`；越界 `None`，与 `FUN_6f023ed0` 一致）。
    pub fn by_id(&self, id: u32) -> Option<&PrefEntry<'a>> {
        if id > MAX_ID {
            return None;
        }
        self.entries.get(id as usize)
    }

    /// 按名取表项。
    pub fn get(&self, name: &str) -> Option<&PrefEntry<'a>> {
        self.entries.iter().find(|e| e.name == name)
    }

    /// 按名取数值默认值（走 E-0005 的 `atol` 读取路径）。
    ///
    /// 仅对整型项有意义；字符串型项须用 [`PrefEntry::default_text`]。
    pub fn default_of(&self, name: &str) -> Option<i64> {
        self.get(name).map(PrefEntry::default_int)
    }
}

/// 4 字节对齐的串池扫描：返回 (RVA, 串) 列表与串池终止 RVA。
fn scan_blob<'a>(image: &PeImage<'a>) -> Result<(Vec<(u32, &'a str)>, u32), PrefsError> {
    let mut out = Vec::new();
    let mut rva = BLOB_RVA;
    let limit = BLOB_RVA + BLOB_SCAN_WINDOW;
    while rva < limit {
        let window = image
            .read(rva, CSTR_MAX)
            .ok_or(PrefsError::BlobBroken(rva))?;
        let end = window
            .iter()
            .position(|&b| b == 0)
            .ok_or(PrefsError::BlobBroken(rva))?;
        let bytes = &window[..end];
        // 终止判据与 E-0009 一致：空串或含非可打印 ASCII 即视为串池终点。
        if bytes.is_empty() || !bytes.iter().all(|&b| (32..127).contains(&b)) {
            return Ok((out, rva));
        }
        let text = std::str::from_utf8(bytes).map_err(|_| PrefsError::BlobBroken(rva))?;
        out.push((rva, text));
        rva = (rva + end as u32 + 1 + 3) & !3;
    }
    Err(PrefsError::BlobScanOverflow)
}

/// 编入二进制的表项（运行时不再读 Game.dll，PROJECT.md「成品资产策略」）。
///
/// 字段与 E-0032 的四字段一一对应；`ENTRY_DATA` 由证据测试逐项对真档校验。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaticEntry {
    /// 注册表值名（表项第 0 字段）。
    pub name: &'static str,
    /// 子键归属（表项第 1 字段，已映射为枚举）。
    pub subkey: SubKey,
    /// 值类型（表项第 2 字段）。
    pub kind: ValueKind,
    /// 默认值串（表项第 3 字段；字符串型为空串）。
    pub default: &'static str,
}

impl StaticEntry {
    /// 注册表子键路径（`"Warcraft III" + 子键名`）。
    pub fn registry_key(&self) -> String {
        self.subkey.registry_key()
    }

    /// 整型默认值（`atol` 语义，E-0005）。
    pub fn default_int(&self) -> i64 {
        atol(self.default)
    }

    /// 字符串型默认值（整串）。
    pub fn default_text(&self) -> &'static str {
        self.default
    }
}

/// 79 项静态偏好表（顺序即偏好域 id；值与 Game.dll `0x6f950dc8` 表逐项一致）。
pub const ENTRY_DATA: [StaticEntry; ENTRY_COUNT] = [
    StaticEntry {
        name: "reswidth",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "800",
    },
    StaticEntry {
        name: "resheight",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "600",
    },
    StaticEntry {
        name: "colordepth",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "16",
    },
    StaticEntry {
        name: "adapter",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "refreshrate",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "75",
    },
    StaticEntry {
        name: "gamma",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "30",
    },
    StaticEntry {
        name: "modeldetail",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "animquality",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "texquality",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "miplevel",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "texcolordepth",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "16",
    },
    StaticEntry {
        name: "particles",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "lights",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "lockfb",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "unitshadows",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "occlusion",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "cinematicoverrides",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "cinematicrefresh",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "75",
    },
    StaticEntry {
        name: "cinematicbpp",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "32",
    },
    StaticEntry {
        name: "cinematicwidth",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "800",
    },
    StaticEntry {
        name: "cinematicheight",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "600",
    },
    StaticEntry {
        name: "spellfilter",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "2",
    },
    StaticEntry {
        name: "maxfps",
        subkey: SubKey::Video,
        kind: ValueKind::Int,
        default: "200",
    },
    StaticEntry {
        name: "provider",
        subkey: SubKey::Sound,
        kind: ValueKind::Int,
        default: "2",
    },
    StaticEntry {
        name: "positional",
        subkey: SubKey::Sound,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "environmental",
        subkey: SubKey::Sound,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "music",
        subkey: SubKey::Sound,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "musicvolume",
        subkey: SubKey::Sound,
        kind: ValueKind::Int,
        default: "40",
    },
    StaticEntry {
        name: "sfx",
        subkey: SubKey::Sound,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "sfxvolume",
        subkey: SubKey::Sound,
        kind: ValueKind::Int,
        default: "100",
    },
    StaticEntry {
        name: "ambient",
        subkey: SubKey::Sound,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "movement",
        subkey: SubKey::Sound,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "unit",
        subkey: SubKey::Sound,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "subtitles",
        subkey: SubKey::Sound,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "nomidi",
        subkey: SubKey::Sound,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "softwaremidi",
        subkey: SubKey::Sound,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "nosoundwarn",
        subkey: SubKey::Sound,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "donotusewaveout",
        subkey: SubKey::Sound,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "gamespeed",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "3",
    },
    StaticEntry {
        name: "mousescroll",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "50",
    },
    StaticEntry {
        name: "mousescrolldisable",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "keyscroll",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "50",
    },
    StaticEntry {
        name: "tooltips",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "healthbars",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "formations",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "formationtoggle",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "herobar",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "netgameport",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "6112",
    },
    StaticEntry {
        name: "inputsprocket",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "ammtype",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "ammstyles",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Text,
        default: "",
    },
    StaticEntry {
        name: "ammmapprefs",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Text,
        default: "",
    },
    StaticEntry {
        name: "ammmaphashes",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Text,
        default: "",
    },
    StaticEntry {
        name: "ammrace",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "32",
    },
    StaticEntry {
        name: "customfilter",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "custommask",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "allyFilter",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "creepFilter",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "terrainFilter",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "subgrouporder",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "multiboardon",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "1",
    },
    StaticEntry {
        name: "customkeys",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "schedrace",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "32",
    },
    StaticEntry {
        name: "autosaveReplay",
        subkey: SubKey::Gameplay,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "userbnet",
        subkey: SubKey::String,
        kind: ValueKind::Text,
        default: "",
    },
    StaticEntry {
        name: "userlocal",
        subkey: SubKey::String,
        kind: ValueKind::Text,
        default: "",
    },
    StaticEntry {
        name: "skirmish_V0",
        subkey: SubKey::Map,
        kind: ValueKind::Text,
        default: "",
    },
    StaticEntry {
        name: "skirmish_V1",
        subkey: SubKey::Map,
        kind: ValueKind::Text,
        default: "",
    },
    StaticEntry {
        name: "lan_V0",
        subkey: SubKey::Map,
        kind: ValueKind::Text,
        default: "",
    },
    StaticEntry {
        name: "lan_V1",
        subkey: SubKey::Map,
        kind: ValueKind::Text,
        default: "",
    },
    StaticEntry {
        name: "battlenet_V0",
        subkey: SubKey::Map,
        kind: ValueKind::Text,
        default: "",
    },
    StaticEntry {
        name: "battlenet_V1",
        subkey: SubKey::Map,
        kind: ValueKind::Text,
        default: "",
    },
    StaticEntry {
        name: "seenintromovie",
        subkey: SubKey::Misc,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "campaignprofile",
        subkey: SubKey::Misc,
        kind: ValueKind::Text,
        default: "",
    },
    StaticEntry {
        name: "clickedtourn",
        subkey: SubKey::Misc,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "clickedclan",
        subkey: SubKey::Misc,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "clickedladder",
        subkey: SubKey::Misc,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "clickedad",
        subkey: SubKey::Misc,
        kind: ValueKind::Int,
        default: "0",
    },
    StaticEntry {
        name: "chatsupport",
        subkey: SubKey::Misc,
        kind: ValueKind::Int,
        default: "0",
    },
];

/// 按偏好 id 取编入表项（域 `0..=0x4e`；越界 `None`）。
pub fn static_entry(id: u32) -> Option<&'static StaticEntry> {
    ENTRY_DATA.get(id as usize)
}

/// 注册表后端（hive 与根前缀未取证，由调用方注入，见 E-0032/E-0033 未决）。
///
/// 键为 `"Warcraft III" + 子键名`（E-0032 `Ordinal_501`/`Ordinal_503` 构造形状），
/// 值名为表项名称。整型宽度按注册表 DWORD（32 位）。
pub trait RegistryStore {
    /// 读 DWORD（`Ordinal_423` 形状）；值不存在或读取失败返回 `None`。
    fn read_int(&mut self, key: &str, value: &str) -> Option<i32>;
    /// 读字符串（`Ordinal_422` 形状，容量 `0x1000`）；失败返回 `None`。
    fn read_text(&mut self, key: &str, value: &str) -> Option<String>;
    /// 写 DWORD（`Ordinal_426` 形状）。
    fn write_int(&mut self, key: &str, value: &str, data: i32) -> bool;
    /// 写字符串（`Ordinal_425` 形状）。
    fn write_text(&mut self, key: &str, value: &str, data: &str) -> bool;
}

/// 运行时装载/保存的失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeError {
    /// 形参 > `0x50`：E-0032 写侧未见上界校验，行为未取证，不猜。
    UnsupportedSelector(u32),
}

/// 偏好运行时缓存（接口级行为，非桶布局等价）。
///
/// E-0032：数值与字符串是两套独立缓存，写入函数只按 id 域校验、不看值类型；
/// 读未命中时数值项取 `atol(默认值)`、字符串项取默认值串（**不查注册表**），
/// 并立即回存。注册表只经 [`RuntimePreferences::load_from_registry`] 进入缓存。
#[derive(Debug, Default)]
pub struct RuntimePreferences {
    ints: HashMap<u32, i32>,
    texts: HashMap<u32, String>,
}

impl RuntimePreferences {
    /// 空缓存（原始构造后、首次读取前）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 读整型（`FUN_6f023ed0`）：越界返回 0；未命中以 `atol(默认值)` 回存。
    pub fn read_int(&mut self, id: u32) -> i32 {
        if id > MAX_ID {
            return 0;
        }
        if let Some(&value) = self.ints.get(&id) {
            return value;
        }
        let value = ENTRY_DATA[id as usize].default_int() as i32;
        self.ints.insert(id, value);
        value
    }

    /// 读字符串（`FUN_6f023e60`）：越界返回 `None`；未命中取默认值串并回存。
    ///
    /// 未命中路径**不查注册表**（E-0032：字符串型注册表装载只在装载入口）。
    pub fn read_text(&mut self, id: u32) -> Option<String> {
        if id > MAX_ID {
            return None;
        }
        if let Some(text) = self.texts.get(&id) {
            return Some(text.clone());
        }
        let text = ENTRY_DATA[id as usize].default_text().to_string();
        self.texts.insert(id, text.clone());
        Some(text)
    }

    /// 写整型缓存（`FUN_6f025a70`）：越界返回 false；不校验值类型。
    pub fn write_int(&mut self, id: u32, value: i32) -> bool {
        if id > MAX_ID {
            return false;
        }
        self.ints.insert(id, value);
        true
    }

    /// 写字符串缓存（`FUN_6f025930`）：越界或 `None` 源返回 false。
    pub fn write_text(&mut self, id: u32, value: Option<&str>) -> bool {
        let Some(value) = value else {
            return false;
        };
        if id > MAX_ID {
            return false;
        }
        self.texts.insert(id, value.to_string());
        true
    }

    /// 已缓存的整型值（测试/诊断用；`None` = 尚未命中）。
    pub fn cached_int(&self, id: u32) -> Option<i32> {
        self.ints.get(&id).copied()
    }

    /// 已缓存的字符串值（测试/诊断用）。
    pub fn cached_text(&self, id: u32) -> Option<&str> {
        self.texts.get(&id).map(String::as_str)
    }

    /// 注册表装载（`FUN_6f024bf0`）：按值类型读对应注册表值，成功才回存。
    ///
    /// `0x4f` 无操作、`0x50` 全量、其余单 id；> `0x50` 返回错误（E-0032 留开）。
    /// 读取失败不回存，保持缓存原状——默认值只在读缓存时物化。
    pub fn load_from_registry<S: RegistryStore>(
        &mut self,
        store: &mut S,
        selector: Selector,
    ) -> Result<(), RuntimeError> {
        for id in selector_ids(selector)? {
            let entry = &ENTRY_DATA[id as usize];
            let key = entry.registry_key();
            match entry.kind {
                ValueKind::Int => {
                    if let Some(value) = store.read_int(&key, entry.name) {
                        self.ints.insert(id, value);
                    }
                }
                ValueKind::Text => {
                    if let Some(text) = store.read_text(&key, entry.name) {
                        self.texts.insert(id, text);
                    }
                }
            }
        }
        Ok(())
    }

    /// 注册表保存（`FUN_6f025550`）：先读缓存（未命中即物化默认值）再写。
    ///
    /// 原始写侧不消费写入返回值，本实现同样只返回选择器错误。
    pub fn save_to_registry<S: RegistryStore>(
        &mut self,
        store: &mut S,
        selector: Selector,
    ) -> Result<(), RuntimeError> {
        for id in selector_ids(selector)? {
            let entry = &ENTRY_DATA[id as usize];
            let key = entry.registry_key();
            match entry.kind {
                ValueKind::Int => {
                    let value = self.read_int(id);
                    let _ = store.write_int(&key, entry.name, value);
                }
                ValueKind::Text => {
                    let Some(text) = self.read_text(id) else {
                        continue;
                    };
                    let _ = store.write_text(&key, entry.name, &text);
                }
            }
        }
        Ok(())
    }
}

/// 选择器 → id 序列；`> 0x50` 为未取证形参，显式报错。
fn selector_ids(selector: Selector) -> Result<Vec<u32>, RuntimeError> {
    match selector {
        Selector::None => Ok(Vec::new()),
        Selector::All => Ok((0..=MAX_ID).collect()),
        Selector::One(id) => Ok(vec![id]),
        Selector::OutOfRange(param) => Err(RuntimeError::UnsupportedSelector(param)),
    }
}

// ============================================================================
// 应用分发（E-0127）：`FUN_6f023310` 逐 id 语义 + 装载/批量/对局重应用三条分发路径
//
// 证据（零桥，全部在库）：
// - `FUN_6f023310` 完整伪码：`evidence/summaries/e0032-prefs-rw.txt`（raw
//   `out-20261110064724-e32-prefs-rw-7sdr.json`）；
// - `FUN_6f023240`（比较/应用单 id 接线）：`evidence/summaries/e0032-prefs-sites.txt`；
// - `FUN_6f026df0`（批量应用序）/ `FUN_6f38e650`（对局差异重应用序）：
//   `evidence/summaries/e0032-prefs-callers.txt`；
// - gamma 换算常量：`evidence/summaries/e0106-gamma-chain.txt` 结论 + 本地字节复核
//   （Game.dll sha256 `e04d1716…`，`.rdata` 0x6f9517b8=100.0f、0x6f9517bc=0.0f、
//   0x6f9517c0=0.0f64——e0032 raw 反编译文本中的 `+ 0.2` 为反编译器伪影，字节
//   相否，见 e0127.md 勘误）。
//
// 建模口径：本模块只还原「分发决策层」——守卫条件、实参变换、消费方调用形状
// （callee VA + 观察实参）与返回值。消费方函数体属其他子系统面（渲染/音频/
// 对局输入），其效果不在本模块冒充。
// ============================================================================

/// 守卫/当前态查询的形状级输入（`FUN_6f023310` 内两处引擎查询的替身）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineProbe {
    /// `FUN_6f0e3350()`（case 0xa）：texcolordepth 当前是否 32 位档。
    pub texcolordepth_32bit: bool,
    /// `FUN_6f34f3a0() != 0`（case 0x27/0x28/0x29/0x2a/0x2b/0x38/0x39/0x3f）：对局对象在场。
    pub gameplay_object_present: bool,
}

/// 消费方实参形状。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CallArg {
    /// 无实参或实参未逐项转录（体级消费方）。
    Bare,
    /// 整型实参（偏好原值或常量 0）。
    Int(i32),
    /// 浮点实参（换算后的应用值）。
    Float(f32),
}

/// 单次消费方调用（形状级；引擎效果不属本模块）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EngineCall {
    /// 消费方 VA。
    pub callee: u32,
    pub arg: CallArg,
}

/// 对象字段写入的对象来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectSource {
    /// `FUN_6f34f3a0()` 返回的对局对象（case 0x2a/0x2b/0x3f）。
    GameplayQuery,
    /// `FUN_6f34da20()` 返回值（case 0x28）。同 callee 在 case 0x27/0x29 被
    /// 带浮点实参调用且返回值未消费——反编译两处签名形状不一致，如实分列，
    /// 不猜合并。
    ScrollSetter,
}

/// 对象字段写入形状（`*(对象+off) = v`，v 为偏好原值不换算）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectWrite {
    pub source: ObjectSource,
    pub offset: u32,
    pub value: i32,
}

/// 一次 `FUN_6f023310` 分发的可观察输出。
#[derive(Debug, Clone, PartialEq)]
pub struct DispatchRecord {
    /// 返回值（1 → true / 0 → false）。
    pub returned: bool,
    /// 按调用序的消费方调用（含守卫查询；最多 5 次 = case 0xb）。
    pub calls: [Option<EngineCall>; 5],
    /// 对象字段写入（最多 1 次）。
    pub write: Option<ObjectWrite>,
}

/// gamma 换算（case 5）：`(100 - v) / 100.0f`。v=30（默认）→ 0.7。
///
/// e0032 raw 文本 `+ 0.2` 经字节复核为反编译器伪影：addss 常量
/// `0x6f9517bc = 0.0f`（E-0106 结论 + 本地读档一致）。
fn gamma_scale(value: i32) -> f32 {
    (100i32.wrapping_sub(value)) as f32 / 100.0
}

/// 音量换算（case 0x1b/0x1d）：`v / 100.0f`。原始式为
/// `((double)(int)v + 修正) / 100.0f`，修正 double `0x6f9517c0 = 0.0`
/// （v ≥ 0 时）；负值域为反编译器惯式伪影，模型直转并登记未决。
fn percent_scale(value: i32) -> f32 {
    value as f32 / 100.0
}

/// particles 档位 → 浮点（case 0xb）：按 32 位浮点位形直取
/// （0→0x3e800000、1→0x3f000000、2→0x3f666666、其余→0x3f800000）。
fn particles_scale(value: i32) -> f32 {
    f32::from_bits(match value as u32 {
        0 => 0x3e80_0000,
        1 => 0x3f00_0000,
        2 => 0x3f66_6666,
        _ => 0x3f80_0000,
    })
}

/// `FUN_6f023310` 逐 id 分发语义表（79 项与偏好 id 对齐）。
///
/// 分支集合与 E-0032 定案一致：仅
/// `{5,6,8,9,0xa,0xb,0xc,0xe,0xf,0x15,0x16,0x18,0x19,0x1a,0x1b,0x1c,0x1d,0x1e,
/// 0x1f,0x20,0x27,0x28,0x29,0x2a,0x2b,0x30,0x38,0x39,0x3f}`（29 项）有分支，
/// 其余 50 项（含全部 12 项字符串型）返回 0。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyAction {
    /// switch 无该 id 分支：返回 0，无任何调用。
    NoBranch,
    /// 5 `gamma`：`FUN_6f0e3310((100-v)/100.0f)`（E-0106 gamma 公开 thunk）。
    Gamma,
    /// 6 `modeldetail`：守卫 `(u32)v < 3` → `FUN_6f021140()`；否则返回 0。
    ModelDetail,
    /// 8 `texquality`：`FUN_6f76f820()` + `FUN_6f76f240()`。
    TexQuality,
    /// 9 `miplevel`：`FUN_6f0e3280()`。
    MipLevel,
    /// 0xa `texcolordepth`：`v ∈ {0x10, 0x20}` 才有效；当前态 `FUN_6f0e3350()`
    /// 已是目标档返回 1，否则 `FUN_6f0e3330()` 后返回 1。
    TexColorDepth,
    /// 0xb `particles`：档位浮点（见 [`particles_scale`]）→ `FUN_6f76f700(f)`
    /// + `FUN_6f76f2b0`/`FUN_6f76f750`/`FUN_6f76f8b0`/`FUN_6f76f8d0` 四连。
    Particles,
    /// 0xc `lights`：v 三值同形 `FUN_6f0cc9a0()`。
    Lights,
    /// 0xe `unitshadows`：`FUN_6f76f6c0()`。
    UnitShadows,
    /// 0xf `occlusion`：`FUN_6f76db30()`。
    Occlusion,
    /// 0x15 `spellfilter`：`FUN_6f41db70()`。
    SpellFilter,
    /// 0x16 `maxfps`：`FUN_6f7714c1()` + `FUN_6f057b80()`。
    MaxFps,
    /// 0x18/0x19/0x1a/0x1c/0x1e/0x1f/0x20（`positional`/`environmental`/`music`/
    /// `sfx`/`ambient`/`movement`/`unit`）：同形 `FUN_6f33d2c0(0)`。
    AudioApply,
    /// 0x1b `musicvolume`：`FUN_6f33cec0(v/100.0f)`。
    MusicVolume,
    /// 0x1d `sfxvolume`：`FUN_6f33cef0(v/100.0f)`。
    SfxVolume,
    /// 0x27 `mousescroll`：守卫对局对象 → `f = v/100.0f`，
    /// `FUN_6f34da20(f)` + `FUN_6f3461e0(f)`。
    MouseScroll,
    /// 0x28 `mousescrolldisable`：守卫 → `FUN_6f34da20()` 返回对象，`+0x30` 写 v。
    MouseScrollDisable,
    /// 0x29 `keyscroll`：守卫 → `FUN_6f34da20(f)` + `FUN_6f3461b0(f)`。
    KeyScroll,
    /// 0x2a `tooltips`：守卫 → 对局对象 `+0x1d0` 写 v。
    Tooltips,
    /// 0x2b `healthbars`：守卫 → 对局对象 `+0x1d8` 写 v。
    HealthBars,
    /// 0x30 `inputsprocket`：恒返回 1，无任何调用。
    InputSprocket,
    /// 0x38 `allyFilter`：守卫 → `FUN_6f34d480(v)`，但**返回 0**（调用后仍报 0）。
    AllyFilter,
    /// 0x39 `creepFilter`：守卫 → `FUN_6f34d4d0(v)`，返回 0。
    CreepFilter,
    /// 0x3f `autosaveReplay`：守卫 → 对局对象 `+0x1d4` 写 v。
    AutosaveReplay,
}

/// `FUN_6f023310` 各 case 消费方 VA（按调用序；与 e0127.md 逐 id 表对合）。
pub const VA_GAMMA_THUNK: u32 = 0x6f0e_3310;
pub const VA_MODELDETAIL_APPLY: u32 = 0x6f02_1140;
pub const VA_TEXQUALITY_A: u32 = 0x6f76_f820;
pub const VA_TEXQUALITY_B: u32 = 0x6f76_f240;
pub const VA_MIPLEVEL_APPLY: u32 = 0x6f0e_3280;
pub const VA_TEXDEPTH_QUERY: u32 = 0x6f0e_3350;
pub const VA_TEXDEPTH_APPLY: u32 = 0x6f0e_3330;
pub const VA_PARTICLES_SET: u32 = 0x6f76_f700;
pub const VA_PARTICLES_B: u32 = 0x6f76_f2b0;
pub const VA_PARTICLES_C: u32 = 0x6f76_f750;
pub const VA_PARTICLES_D: u32 = 0x6f76_f8b0;
pub const VA_PARTICLES_E: u32 = 0x6f76_f8d0;
pub const VA_LIGHTS_APPLY: u32 = 0x6f0c_c9a0;
pub const VA_UNITSHADOWS_APPLY: u32 = 0x6f76_f6c0;
pub const VA_OCCLUSION_APPLY: u32 = 0x6f76_db30;
pub const VA_SPELLFILTER_APPLY: u32 = 0x6f41_db70;
pub const VA_MAXFPS_A: u32 = 0x6f77_14c1;
pub const VA_MAXFPS_B: u32 = 0x6f05_7b80;
pub const VA_AUDIO_TOGGLE: u32 = 0x6f33_d2c0;
pub const VA_MUSICVOLUME_SET: u32 = 0x6f33_cec0;
pub const VA_SFXVOLUME_SET: u32 = 0x6f33_cef0;
pub const VA_GAMEPLAY_QUERY: u32 = 0x6f34_f3a0;
pub const VA_SCROLL_SETTER: u32 = 0x6f34_da20;
pub const VA_MOUSESCROLL_APPLY: u32 = 0x6f34_61e0;
pub const VA_KEYSCROLL_APPLY: u32 = 0x6f34_61b0;
pub const VA_ALLYFILTER_APPLY: u32 = 0x6f34_d480;
pub const VA_CREEPFILTER_APPLY: u32 = 0x6f34_d4d0;

impl ApplyAction {
    /// 该动作按调用序的消费方 VA（守卫查询含内；`NoBranch` 为空）。
    pub fn callee_vas(&self) -> &'static [u32] {
        match self {
            Self::NoBranch | Self::InputSprocket => &[],
            Self::Gamma => &[VA_GAMMA_THUNK],
            Self::ModelDetail => &[VA_MODELDETAIL_APPLY],
            Self::TexQuality => &[VA_TEXQUALITY_A, VA_TEXQUALITY_B],
            Self::MipLevel => &[VA_MIPLEVEL_APPLY],
            Self::TexColorDepth => &[VA_TEXDEPTH_QUERY, VA_TEXDEPTH_APPLY],
            Self::Particles => &[
                VA_PARTICLES_SET,
                VA_PARTICLES_B,
                VA_PARTICLES_C,
                VA_PARTICLES_D,
                VA_PARTICLES_E,
            ],
            Self::Lights => &[VA_LIGHTS_APPLY],
            Self::UnitShadows => &[VA_UNITSHADOWS_APPLY],
            Self::Occlusion => &[VA_OCCLUSION_APPLY],
            Self::SpellFilter => &[VA_SPELLFILTER_APPLY],
            Self::MaxFps => &[VA_MAXFPS_A, VA_MAXFPS_B],
            Self::AudioApply => &[VA_AUDIO_TOGGLE],
            Self::MusicVolume => &[VA_MUSICVOLUME_SET],
            Self::SfxVolume => &[VA_SFXVOLUME_SET],
            Self::MouseScroll => &[VA_GAMEPLAY_QUERY, VA_SCROLL_SETTER, VA_MOUSESCROLL_APPLY],
            Self::MouseScrollDisable => &[VA_GAMEPLAY_QUERY, VA_SCROLL_SETTER],
            Self::KeyScroll => &[VA_GAMEPLAY_QUERY, VA_SCROLL_SETTER, VA_KEYSCROLL_APPLY],
            Self::Tooltips | Self::HealthBars | Self::AutosaveReplay => &[VA_GAMEPLAY_QUERY],
            Self::AllyFilter => &[VA_GAMEPLAY_QUERY, VA_ALLYFILTER_APPLY],
            Self::CreepFilter => &[VA_GAMEPLAY_QUERY, VA_CREEPFILTER_APPLY],
        }
    }

    /// 守卫是否依赖对局对象在场（case 0x27/0x28/0x29/0x2a/0x2b/0x38/0x39/0x3f）。
    pub fn needs_gameplay_object(&self) -> bool {
        matches!(
            self,
            Self::MouseScroll
                | Self::MouseScrollDisable
                | Self::KeyScroll
                | Self::Tooltips
                | Self::HealthBars
                | Self::AllyFilter
                | Self::CreepFilter
                | Self::AutosaveReplay
        )
    }
}

/// 79 项逐 id 分发语义表（下标即偏好 id）。
pub const APPLY_ACTIONS: [ApplyAction; ENTRY_COUNT] = {
    let mut table = [ApplyAction::NoBranch; ENTRY_COUNT];
    table[0x05] = ApplyAction::Gamma;
    table[0x06] = ApplyAction::ModelDetail;
    table[0x08] = ApplyAction::TexQuality;
    table[0x09] = ApplyAction::MipLevel;
    table[0x0a] = ApplyAction::TexColorDepth;
    table[0x0b] = ApplyAction::Particles;
    table[0x0c] = ApplyAction::Lights;
    table[0x0e] = ApplyAction::UnitShadows;
    table[0x0f] = ApplyAction::Occlusion;
    table[0x15] = ApplyAction::SpellFilter;
    table[0x16] = ApplyAction::MaxFps;
    table[0x18] = ApplyAction::AudioApply;
    table[0x19] = ApplyAction::AudioApply;
    table[0x1a] = ApplyAction::AudioApply;
    table[0x1b] = ApplyAction::MusicVolume;
    table[0x1c] = ApplyAction::AudioApply;
    table[0x1d] = ApplyAction::SfxVolume;
    table[0x1e] = ApplyAction::AudioApply;
    table[0x1f] = ApplyAction::AudioApply;
    table[0x20] = ApplyAction::AudioApply;
    table[0x27] = ApplyAction::MouseScroll;
    table[0x28] = ApplyAction::MouseScrollDisable;
    table[0x29] = ApplyAction::KeyScroll;
    table[0x2a] = ApplyAction::Tooltips;
    table[0x2b] = ApplyAction::HealthBars;
    table[0x30] = ApplyAction::InputSprocket;
    table[0x38] = ApplyAction::AllyFilter;
    table[0x39] = ApplyAction::CreepFilter;
    table[0x3f] = ApplyAction::AutosaveReplay;
    table
};

/// 按 id 取分发语义（越界 `None`；注意 `FUN_6f023310` 对负 id 同样返回 0）。
pub fn apply_action(id: u32) -> Option<&'static ApplyAction> {
    APPLY_ACTIONS.get(id as usize)
}

/// `FUN_6f023310` 逐 id 分发（E-0127 伪码直译）。
///
/// - `id` 为原始形参（int）：`id > 0x4e`（含负 id 的无符号视图）→ 返回 0，
///   与原始两段检查（`0x4e < id`、`(u32)(id-5) >= 0x3b`）返回值等价；
/// - `value` 为偏好原值（arg2）。
pub fn apply_dispatch(probe: &EngineProbe, id: i32, value: i32) -> DispatchRecord {
    let mut calls: Vec<EngineCall> = Vec::new();
    let mut write: Option<ObjectWrite> = None;
    let mut returned = false;

    if (id as u32) <= MAX_ID {
        match APPLY_ACTIONS[id as usize] {
            ApplyAction::NoBranch => {}
            ApplyAction::Gamma => {
                calls.push(EngineCall {
                    callee: VA_GAMMA_THUNK,
                    arg: CallArg::Float(gamma_scale(value)),
                });
                returned = true;
            }
            ApplyAction::ModelDetail => {
                // 反编译 `param_2 < 3` 为无符号比较。
                if (value as u32) < 3 {
                    calls.push(EngineCall {
                        callee: VA_MODELDETAIL_APPLY,
                        arg: CallArg::Bare,
                    });
                    returned = true;
                }
            }
            ApplyAction::TexQuality => {
                calls.push(EngineCall {
                    callee: VA_TEXQUALITY_A,
                    arg: CallArg::Bare,
                });
                calls.push(EngineCall {
                    callee: VA_TEXQUALITY_B,
                    arg: CallArg::Bare,
                });
                returned = true;
            }
            ApplyAction::MipLevel => {
                calls.push(EngineCall {
                    callee: VA_MIPLEVEL_APPLY,
                    arg: CallArg::Bare,
                });
                returned = true;
            }
            ApplyAction::TexColorDepth => {
                if value == 0x10 || value == 0x20 {
                    let want_32bit = value == 0x20;
                    calls.push(EngineCall {
                        callee: VA_TEXDEPTH_QUERY,
                        arg: CallArg::Bare,
                    });
                    if probe.texcolordepth_32bit != want_32bit {
                        calls.push(EngineCall {
                            callee: VA_TEXDEPTH_APPLY,
                            arg: CallArg::Bare,
                        });
                    }
                    returned = true;
                }
            }
            ApplyAction::Particles => {
                let f = particles_scale(value);
                for callee in [
                    VA_PARTICLES_SET,
                    VA_PARTICLES_B,
                    VA_PARTICLES_C,
                    VA_PARTICLES_D,
                    VA_PARTICLES_E,
                ] {
                    calls.push(EngineCall {
                        callee,
                        arg: if callee == VA_PARTICLES_SET {
                            CallArg::Float(f)
                        } else {
                            CallArg::Bare
                        },
                    });
                }
                returned = true;
            }
            ApplyAction::Lights => {
                calls.push(EngineCall {
                    callee: VA_LIGHTS_APPLY,
                    arg: CallArg::Bare,
                });
                returned = true;
            }
            ApplyAction::UnitShadows => {
                calls.push(EngineCall {
                    callee: VA_UNITSHADOWS_APPLY,
                    arg: CallArg::Bare,
                });
                returned = true;
            }
            ApplyAction::Occlusion => {
                calls.push(EngineCall {
                    callee: VA_OCCLUSION_APPLY,
                    arg: CallArg::Bare,
                });
                returned = true;
            }
            ApplyAction::SpellFilter => {
                calls.push(EngineCall {
                    callee: VA_SPELLFILTER_APPLY,
                    arg: CallArg::Bare,
                });
                returned = true;
            }
            ApplyAction::MaxFps => {
                calls.push(EngineCall {
                    callee: VA_MAXFPS_A,
                    arg: CallArg::Bare,
                });
                calls.push(EngineCall {
                    callee: VA_MAXFPS_B,
                    arg: CallArg::Bare,
                });
                returned = true;
            }
            ApplyAction::AudioApply => {
                calls.push(EngineCall {
                    callee: VA_AUDIO_TOGGLE,
                    arg: CallArg::Int(0),
                });
                returned = true;
            }
            ApplyAction::MusicVolume => {
                calls.push(EngineCall {
                    callee: VA_MUSICVOLUME_SET,
                    arg: CallArg::Float(percent_scale(value)),
                });
                returned = true;
            }
            ApplyAction::SfxVolume => {
                calls.push(EngineCall {
                    callee: VA_SFXVOLUME_SET,
                    arg: CallArg::Float(percent_scale(value)),
                });
                returned = true;
            }
            ApplyAction::MouseScroll => {
                calls.push(EngineCall {
                    callee: VA_GAMEPLAY_QUERY,
                    arg: CallArg::Bare,
                });
                if probe.gameplay_object_present {
                    let f = percent_scale(value);
                    calls.push(EngineCall {
                        callee: VA_SCROLL_SETTER,
                        arg: CallArg::Float(f),
                    });
                    calls.push(EngineCall {
                        callee: VA_MOUSESCROLL_APPLY,
                        arg: CallArg::Float(f),
                    });
                    returned = true;
                }
            }
            ApplyAction::MouseScrollDisable => {
                calls.push(EngineCall {
                    callee: VA_GAMEPLAY_QUERY,
                    arg: CallArg::Bare,
                });
                if probe.gameplay_object_present {
                    calls.push(EngineCall {
                        callee: VA_SCROLL_SETTER,
                        arg: CallArg::Bare,
                    });
                    write = Some(ObjectWrite {
                        source: ObjectSource::ScrollSetter,
                        offset: 0x30,
                        value,
                    });
                    returned = true;
                }
            }
            ApplyAction::KeyScroll => {
                calls.push(EngineCall {
                    callee: VA_GAMEPLAY_QUERY,
                    arg: CallArg::Bare,
                });
                if probe.gameplay_object_present {
                    let f = percent_scale(value);
                    calls.push(EngineCall {
                        callee: VA_SCROLL_SETTER,
                        arg: CallArg::Float(f),
                    });
                    calls.push(EngineCall {
                        callee: VA_KEYSCROLL_APPLY,
                        arg: CallArg::Float(f),
                    });
                    returned = true;
                }
            }
            ApplyAction::Tooltips | ApplyAction::HealthBars | ApplyAction::AutosaveReplay => {
                calls.push(EngineCall {
                    callee: VA_GAMEPLAY_QUERY,
                    arg: CallArg::Bare,
                });
                if probe.gameplay_object_present {
                    let offset = match APPLY_ACTIONS[id as usize] {
                        ApplyAction::Tooltips => 0x1d0,
                        ApplyAction::HealthBars => 0x1d8,
                        _ => 0x1d4,
                    };
                    write = Some(ObjectWrite {
                        source: ObjectSource::GameplayQuery,
                        offset,
                        value,
                    });
                    returned = true;
                }
            }
            ApplyAction::InputSprocket => {
                // 恒返回 1，无调用。
                returned = true;
            }
            ApplyAction::AllyFilter | ApplyAction::CreepFilter => {
                calls.push(EngineCall {
                    callee: VA_GAMEPLAY_QUERY,
                    arg: CallArg::Bare,
                });
                if probe.gameplay_object_present {
                    let callee = if id == 0x38 {
                        VA_ALLYFILTER_APPLY
                    } else {
                        VA_CREEPFILTER_APPLY
                    };
                    calls.push(EngineCall {
                        callee,
                        arg: CallArg::Int(value),
                    });
                    // 伪码：调用后仍 `return 0`。
                    returned = false;
                }
            }
        }
    }

    let mut arr = [None; 5];
    for (i, call) in calls.into_iter().take(5).enumerate() {
        arr[i] = Some(call);
    }
    DispatchRecord {
        returned,
        calls: arr,
        write,
    }
}

/// 分发过程中的调用/写入收集器。
///
/// 形状级登记的**未追踪调用**（函数体未取证，不猜语义）：
/// - `FUN_6f771125`：`FUN_6f023240` 每条路径（含 id 越界、读失败）的恒触发尾调；
/// - `FUN_6f023e00`：`FUN_6f026df0`/`FUN_6f38e650` 的前置调用；
/// - `FUN_6f0ab3b0`：`FUN_6f38e650` 前置 `FUN_6f0ab3b0(byte(宿主+0x16c), 1)`
///   （宿主字节不属偏好面，未建模；差异修正的 `FUN_6f0ab3b0(v, 0)` 在
///   [`ApplySink::calls`] 按形状登记）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ApplySink {
    pub calls: Vec<EngineCall>,
    pub writes: Vec<ObjectWrite>,
    pub untraced: Vec<u32>,
}

/// 未追踪调用 VA。
pub const VA_FUN_6F771125: u32 = 0x6f77_1125;
pub const VA_FUN_6F023E00: u32 = 0x6f02_3e00;
pub const VA_FUN_6F0AB3B0: u32 = 0x6f0a_b3b0;
pub const VA_FUN_6F0BF2F0: u32 = 0x6f0b_f2f0;
pub const VA_FUN_6F0BE2D0: u32 = 0x6f0b_e2d0;

/// `FUN_6f023240` 产出的单 id 应用结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ApplyOutcome {
    /// 消费方分派返回值；`None` = id 越界或缓存读失败（未分发）。
    pub dispatched: Option<bool>,
}

/// `FUN_6f38e650` 差异重应用的比较来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReapplyCompare {
    /// `FUN_6f7712e0()`：滚动速度实时值。
    ScrollSpeed,
    /// `FUN_6f0be360(0x20)`：对局标志位实时值。
    GameplayFlag,
}

/// `FUN_6f38e650` 差异重应用序（7 项，调用序即表序；E-0032 伪码）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReapplySpec {
    pub id: u32,
    pub compare: ReapplyCompare,
}

pub const GAMEPLAY_REAPPLY_ORDER: [ReapplySpec; 7] = [
    ReapplySpec {
        id: 0x27,
        compare: ReapplyCompare::ScrollSpeed,
    },
    ReapplySpec {
        id: 0x28,
        compare: ReapplyCompare::GameplayFlag,
    },
    ReapplySpec {
        id: 0x29,
        compare: ReapplyCompare::ScrollSpeed,
    },
    ReapplySpec {
        id: 0x2a,
        compare: ReapplyCompare::GameplayFlag,
    },
    ReapplySpec {
        id: 0x2b,
        compare: ReapplyCompare::GameplayFlag,
    },
    ReapplySpec {
        id: 0x3b,
        compare: ReapplyCompare::GameplayFlag,
    },
    ReapplySpec {
        id: 0x2d,
        compare: ReapplyCompare::GameplayFlag,
    },
];

/// `FUN_6f38e650` 重应用循环的实时值来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveValues {
    /// `FUN_6f7712e0()`。
    pub scroll_speed: i32,
    /// `FUN_6f0be360(0x20)`。
    pub gameplay_flag: i32,
}

/// 单项差异重应用结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReapplyOutcome {
    pub id: u32,
    /// 缓存值与实时值是否不同（不同才触发 `FUN_6f023240`）。
    pub differed: bool,
    /// 触发时的分派返回值；未触发为 `None`。
    pub dispatched: Option<bool>,
}

impl RuntimePreferences {
    /// `FUN_6f023240`（比较/应用单 id）：按值类型读缓存后分发。
    ///
    /// - 整型：读缓存（未命中物化默认值）→ `FUN_6f023310(id, v)`；
    /// - 字符串：读缓存 → `FUN_6f023300`（恒返回 0，无应用动作，E-0032/E-0036）；
    /// - id 越界：不分发；
    /// - `FUN_6f771125()` 尾调每条路径恒触发（sink.untraced 登记）。
    pub fn apply_loaded(
        &mut self,
        probe: &EngineProbe,
        id: i32,
        sink: &mut ApplySink,
    ) -> Option<ApplyOutcome> {
        sink.untraced.push(VA_FUN_6F771125);
        if id < 0 || id as u32 > MAX_ID {
            return None;
        }
        let id = id as u32;
        let dispatched = match ENTRY_DATA[id as usize].kind {
            ValueKind::Int => {
                let value = self.read_int(id);
                let record = apply_dispatch(probe, id as i32, value);
                sink.calls.extend(record.calls.iter().flatten());
                sink.writes.extend(record.write);
                Some(record.returned)
            }
            ValueKind::Text => {
                // 读成功才走 `FUN_6f023300`；id 域内读取恒成功。
                self.read_text(id).map(|_| false)
            }
        };
        Some(ApplyOutcome { dispatched })
    }

    /// `FUN_6f026df0`（批量应用入口）：前置 `FUN_6f023e00()`（未追踪）后
    /// 按 [`BATCH_APPLY_ORDER`] 逐个 `FUN_6f023240`。
    pub fn apply_batch(&mut self, probe: &EngineProbe, sink: &mut ApplySink) -> Vec<ApplyOutcome> {
        sink.untraced.push(VA_FUN_6F023E00);
        BATCH_APPLY_ORDER
            .iter()
            .map(|&id| {
                self.apply_loaded(probe, id as i32, sink)
                    .unwrap_or(ApplyOutcome { dispatched: None })
            })
            .collect()
    }

    /// `FUN_6f38e650`（对局差异重应用）：守卫对局对象在场后，按
    /// [`GAMEPLAY_REAPPLY_ORDER`] 逐项「缓存值 ≠ 实时值 → `FUN_6f023240` + 修正形状」。
    ///
    /// 修正形状（E-0032 伪码）：
    /// - 滚动速度项（0x27/0x29）：`FUN_6f0ab3b0(缓存值 as f32, 0)`（**不**除 100）；
    /// - 标志项（0x28/0x2a/0x2b/0x3b/0x2d）：缓存值 0 → `FUN_6f0bf2f0(0x20)`，
    ///   非 0 → `FUN_6f0be2d0(0x20)`（差异守卫保证原内层条件成立）。
    /// 0x3b/0x2d 不在 `FUN_6f023310` switch 内——分派恒 0、无引擎调用，
    /// 只有标志修正生效。
    pub fn apply_gameplay_reapply(
        &mut self,
        probe: &EngineProbe,
        live: &LiveValues,
        sink: &mut ApplySink,
    ) -> Vec<ReapplyOutcome> {
        let mut out = Vec::new();
        if !probe.gameplay_object_present {
            return out;
        }
        sink.untraced.push(VA_FUN_6F023E00);
        sink.untraced.push(VA_FUN_6F0AB3B0);
        for spec in GAMEPLAY_REAPPLY_ORDER {
            let cached = self.read_int(spec.id);
            let live_value = match spec.compare {
                ReapplyCompare::ScrollSpeed => live.scroll_speed,
                ReapplyCompare::GameplayFlag => live.gameplay_flag,
            };
            if cached == live_value {
                out.push(ReapplyOutcome {
                    id: spec.id,
                    differed: false,
                    dispatched: None,
                });
                continue;
            }
            let dispatched = self
                .apply_loaded(probe, spec.id as i32, sink)
                .and_then(|o| o.dispatched);
            match spec.compare {
                ReapplyCompare::ScrollSpeed => sink.calls.push(EngineCall {
                    callee: VA_FUN_6F0AB3B0,
                    arg: CallArg::Float(cached as f32),
                }),
                ReapplyCompare::GameplayFlag => {
                    let callee = if cached == 0 {
                        VA_FUN_6F0BF2F0
                    } else {
                        VA_FUN_6F0BE2D0
                    };
                    sink.calls.push(EngineCall {
                        callee,
                        arg: CallArg::Int(0x20),
                    });
                }
            }
            out.push(ReapplyOutcome {
                id: spec.id,
                differed: true,
                dispatched,
            });
        }
        out
    }
}

/// `FUN_6f026df0` 批量应用序（16 项，调用序即表序；E-0032 伪码）。
pub const BATCH_APPLY_ORDER: [u32; 16] = [
    0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x18, 0x19, 0x05, 0x09, 0x0a, 0x0b, 0x15, 0x16, 0x30,
];

// ---------------------------------------------------------------------------
// Win32 注册表真后端（E-0038 形状；win32 feature 门内，默认档零引用）
// ---------------------------------------------------------------------------

/// [`RegistryStore`] 的 Win32 真后端：hive 序（HKCU 优先回落 HKLM）与根前缀
/// `Software\Blizzard Entertainment\` 按 E-0038 读助手 flags=0 形承载于后端；
/// 常量/模型复用 `loader::installroot`（单一事实源）。定位刀（E-0218 消费面）
/// 落地，门内编译即验收。
#[cfg(feature = "win32")]
pub mod win32_registry;
