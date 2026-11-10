//! CPreferencesWar3 静态偏好表（Game.dll `.rdata`）。
//!
//! 证据：E-0005（读取器 `FUN_6f023ed0`：域 `0..0x4e`=79 项、未命中以 `atol(默认值串)`
//! 取值后回存、176 处调用点）、E-0009（表布局 79×16、字段语义修正、子键数组、blob 形状、
//! 名称链"顺序假设+锚点验证"）、E-0028（本实现 + 真档回归双实现对照）。
//!
//! 只做**静态表读取**：名称、默认值串、注册表子键索引、字段原值。
//! 未取证面一律不实现——偏好写入路径、子键索引的代码级消费方、字段 0 语义
//! （E-0009 未决 1/2/6）保持开放，不在此处猜测，也不臆造缺省行为。

use crate::pe::PeImage;

/// 表区 RVA（E-0005 定案；= VA 0x6f950dd0）。
pub const TABLE_RVA: u32 = 0x0095_0dd0;
/// 表项数：偏好域 `0..0x4e`（E-0005）。
pub const ENTRY_COUNT: usize = 79;
/// 表项字节数（E-0005/E-0009：4 个 dword）。
pub const ENTRY_SIZE: usize = 16;
/// 名称/默认值串池 RVA（= 表区终点，E-0009）。
pub const BLOB_RVA: u32 = 0x0095_12c0;
/// 子键指针数组 RVA（6 项 + NULL，E-0009）。
pub const SUBKEY_ARRAY_RVA: u32 = 0x0095_0dac;
/// 子键数（`\Video \Sound \Gameplay \String \Misc \Map`）。
pub const SUBKEY_COUNT: usize = 6;
/// 空串常量 VA（8 字节全零；f0=1 各项默认值指向此，E-0009）。
pub const EMPTY_STRING_VA: u32 = 0x6f95_0d90;

/// 串池扫描窗口上限（实际以字符串样式终止点为界，E-0009）。
const BLOB_SCAN_WINDOW: u32 = 0x1000;
/// 单串读取上限（防越界）。
const CSTR_MAX: usize = 96;

/// 注册表子键族（索引即表项第 4 字段 f3，E-0009 结构证据）。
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
    /// 子键索引（f3）→ 子键；越界返回 `None`。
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

    /// 注册表子键名（含前导反斜杠，与 `.rdata` 串一致）。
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
}

/// 一个偏好表项（字段名按 E-0009 的 f0/f3 原值保留，语义未证不臆造）。
#[derive(Debug, Clone, Copy)]
pub struct PrefEntry<'a> {
    /// 表项序号（= 偏好域 id，0..78）。
    pub index: usize,
    /// 名称串。
    pub name: &'a str,
    /// 默认值串（f0=1 各项为空串）。
    pub default_value: &'a str,
    /// 表项第 4 字段（子键索引；末项被 `"\Video"` 常量占用，故为 `None`）。
    pub field3: i32,
    /// 表项第 1 字段（取值 0/1，语义未证——不作布尔解释）。
    pub field0: i32,
    /// 子键归属（由 field3 映射；越界为 `None`）。
    pub subkey: Option<SubKey>,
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
    /// 名称链第 i 环未落在串池串起点或非严格递增。
    NameChainBroken(usize),
    /// 默认值指针既非串池串起点也非空串常量。
    DefaultValueBroken(usize),
    /// 名称重复或为空。
    BadName(usize),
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
    /// 名称链规则（E-0009 §"顺序假设+锚点验证"）：`name_0` = 串池中子键族之后的
    /// 第一串；`name_{i+1}` = 第 i 项第 3 字段所指串。该规则为**结构证据**，
    /// 未被代码级证实（E-0009 未决 2）——本实现如实沿用，并在解析期做落地校验。
    pub fn parse(image: &PeImage<'a>) -> Result<Self, PrefsError> {
        let (blob, blob_end_rva) = scan_blob(image)?;
        let starts: Vec<u32> = blob.iter().map(|(rva, _)| *rva).collect();

        // 子键指针数组：6 项 + NULL；元素 0 指向表尾内嵌 "\Video" 常量（不在串池内）。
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
        let last_subkey = *subkey_rvas.iter().max().unwrap();
        let name0_rva = starts
            .iter()
            .copied()
            .find(|&rva| rva > last_subkey)
            .ok_or(PrefsError::NameChainBroken(0))?;

        // 79×16 表项：{i32 f0, u32 p1 默认值串, u32 p2 下一项名串, i32 f3 子键索引}。
        let mut raw = [(0i32, 0u32, 0u32, 0i32); ENTRY_COUNT];
        for (i, slot) in raw.iter_mut().enumerate() {
            let base = TABLE_RVA + (i * ENTRY_SIZE) as u32;
            *slot = (
                image.read_i32(base).ok_or(PrefsError::EntryOutOfRange(i))?,
                image.read_u32(base + 4).ok_or(PrefsError::EntryOutOfRange(i))?,
                image.read_u32(base + 8).ok_or(PrefsError::EntryOutOfRange(i))?,
                image.read_i32(base + 12).ok_or(PrefsError::EntryOutOfRange(i))?,
            );
        }

        let mut entries = Vec::with_capacity(ENTRY_COUNT);
        let mut name_rvas = Vec::with_capacity(ENTRY_COUNT);
        for i in 0..ENTRY_COUNT {
            let name_rva = if i == 0 {
                name0_rva
            } else {
                let ptr = raw[i - 1].2;
                let rva = image.va_to_rva(ptr).ok_or(PrefsError::NameChainBroken(i))?;
                if !starts.contains(&rva) {
                    return Err(PrefsError::NameChainBroken(i));
                }
                if name_rvas[i - 1] >= rva {
                    return Err(PrefsError::NameChainBroken(i));
                }
                rva
            };
            name_rvas.push(name_rva);

            let name = image
                .cstr(name_rva, CSTR_MAX)
                .ok_or(PrefsError::NameChainBroken(i))?;
            if name.is_empty() {
                return Err(PrefsError::BadName(i));
            }
            if entries.iter().any(|e: &PrefEntry| e.name == name) {
                return Err(PrefsError::BadName(i));
            }

            let (field0, default_ptr, _, field3) = raw[i];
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
                field3,
                field0,
                subkey: SubKey::from_index(field3),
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

    /// 按名取表项。
    pub fn get(&self, name: &str) -> Option<&PrefEntry<'a>> {
        self.entries.iter().find(|e| e.name == name)
    }

    /// 按名取数值默认值（走 E-0005 的 `atol` 读取路径）。
    ///
    /// 仅覆盖数值型偏好；字符串型（f0=1）的读取路径未取证，调用方须自行判断，
    /// 此处不做隐式区分——空串按 `atol` 语义得 0，可能是错值，故由调用方按需校验。
    pub fn default_of(&self, name: &str) -> Option<i64> {
        self.get(name).map(|e| atol(e.default_value))
    }
}

/// 4 字节对齐的串池扫描：返回 (RVA, 串) 列表与串池终止 RVA。
fn scan_blob<'a>(image: &PeImage<'a>) -> Result<(Vec<(u32, &'a str)>, u32), PrefsError> {
    let mut out = Vec::new();
    let mut rva = BLOB_RVA;
    let limit = BLOB_RVA + BLOB_SCAN_WINDOW;
    while rva < limit {
        let window = image.read(rva, CSTR_MAX).ok_or(PrefsError::BlobBroken(rva))?;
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
