//! 偏好静态表：形状常量+值域类型（SubKey/ValueKind/Selector/PrefEntry/Shape/PrefsError）+atol+PreferencesTable 活档解析+ENTRY_DATA 79 项。
use super::*;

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
