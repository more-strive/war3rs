//! 逐层资源带与 scope 注册表（E-0168 事实① + E-0085 事实② Layer 值域）。
//!
//! 证据链：
//! - E-0168 事实①：Layer 块体 `FUN_6f07c640`——块首 `FUN_6f075c60` 写层号
//!   `this+0x74`（值 0..4）；UseTexture（token 0x1dc）/UseString（0x1dd）→
//!   scope 查找（贴图 `FUN_6f078ff0`/字符串 `FUN_6f078ea0`；名首字符 `/`=绝对
//!   直查，否则 `域/名` 复合键，miss 沿父域上爬逐级重拼重查
//!   `FUN_6f07f050`/`FUN_6f07dc50`）→ 命中推入逐层数组（贴图
//!   `this+0x88+layer*0x10` 计数 `+0x8c`、字符串 `this+0xd8+layer*0x10` 计数
//!   `+0xdc`；推点 `FUN_6f071f10`/`FUN_6f071e20`）；miss 报
//!   `"(%s//%d) Error, string %s not defined in scope!"` 后跳过。
//!   String 语句自动入层（`FUN_6f074540`，对象 +0x24 非零才推）。
//! - E-0085 事实②：Layer 值 = INT 0..4 | BACKGROUND=0/ARTWORK=2/
//!   ARTWORK_OVERLAY=3/HIGHLIGHT=4（产品面 [`super::super::value::layer_named`]）。
//! - E-0097 ④：语料 Layer 名全落名常量（ARTWORK×3/BACKGROUND×1），块内语句
//!   形态闭集（Texture/String/0x1dc/0x1dd——66 档后两 token 零出现）。
//!
//! **未证沿留（不实现，不猜回退）**：当前域身份源串的构造（哪一文件域/
//! 屏域字符串成为「当前域」）未证——[`ScopeRegistry::current_domain`] 为显式
//! 输入；父域上爬的步进粒度（按 `/` 段剥除）为FUN_6f07f050/78dc50 体未逐体的
//! 工程承载；scope 注册表登记键的完整构造（登记侧拼键细节）未逐体。

use std::collections::BTreeMap;

/// 层号域（0..4；超域原文警告「layer must be in the range of 0 to 4」）。
pub const LAYER_MIN: i32 = 0;
/// 层号上界（含）。
pub const LAYER_MAX: i32 = 4;
/// 逐层带层数。
pub const LAYER_COUNT: usize = 5;
/// 贴图数组基址偏移（`this+0x88+layer*0x10`，E-0168 事实①）。
pub const TEXTURE_ARRAY_OFF: u32 = 0x88;
/// 贴图数组计数偏移（`this+0x8c+layer*0x10`，装配期 `FUN_6f0961f0` 读）。
pub const TEXTURE_COUNT_OFF: u32 = 0x8c;
/// 字符串数组基址偏移（`this+0xd8+layer*0x10`）。
pub const STRING_ARRAY_OFF: u32 = 0xd8;
/// 字符串数组计数偏移（`this+0xdc+layer*0x10`）。
pub const STRING_COUNT_OFF: u32 = 0xdc;
/// 层号槽偏移（`this+0x74`，块首 `FUN_6f075c60` 写）。
pub const LAYER_VALUE_OFF: u32 = 0x74;
/// 逐层带步进（0x10 字节/层）。
pub const LAYER_STRIDE: u32 = 0x10;

/// scope 查找体 VA（字符串 `FUN_6f078ea0`/贴图 `FUN_6f078ff0`，E-0168）。
pub const STRING_SCOPE_LOOKUP_VA: u32 = 0x6f07_8ea0;
/// 贴图 scope 查找体 VA。
pub const TEXTURE_SCOPE_LOOKUP_VA: u32 = 0x6f07_8ff0;
/// 字符串 scope 静态注册表（`DAT_6fbb8a38`/桶 `a40`，E-0168）。
pub const STRING_SCOPE_TABLE_VA: u32 = 0x6fbb_8a38;
/// 贴图 scope 静态注册表（`DAT_6fbb8a10`/桶 `a18`）。
pub const TEXTURE_SCOPE_TABLE_VA: u32 = 0x6fbb_8a10;
/// 父域上爬体重定位对（`FUN_6f07f050`/`FUN_6f07dc50`，体未逐体=粒度 Pending）。
pub const DOMAIN_CLIMB_VAS: [u32; 2] = [0x6f07_f050, 0x6f07_dc50];
/// 逐层数组推点（字符串 `FUN_6f071e20`/贴图 `FUN_6f071f10`）。
pub const STRING_PUSH_VA: u32 = 0x6f07_1e20;
pub const TEXTURE_PUSH_VA: u32 = 0x6f07_1f10;
/// UseTexture/UseString 词法 token（Layer 块 case 键，E-0085②/E-0168①）。
pub const USE_TEXTURE_TOKEN: u32 = 0x1dc;
pub const USE_STRING_TOKEN: u32 = 0x1dd;

/// scope 条目种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeKind {
    Texture,
    String,
}

/// 一条逐层带引用（UseXxx 命中或 String 语句自动入层产生的数组项）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerRef {
    /// 层号（0..4）。
    pub layer: i32,
    /// 命中的 scope 复合键（绝对形 `/名` 或 `域/名`）。
    pub key: String,
    /// 引用来源名（UseXxx 实参原文 / String 语句名）。
    pub source: String,
}

/// 一帧的逐层资源带（贴图/字符串两数组 ×5 层；承载侧模型，非原版内存布局）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayerBands {
    textures: Vec<LayerRef>,
    strings: Vec<LayerRef>,
}

impl LayerBands {
    /// 推入贴图引用（`FUN_6f071f10` 形状）。
    pub fn push_texture(&mut self, r: LayerRef) {
        self.textures.push(r);
    }
    /// 推入字符串引用（`FUN_6f071e20` 形状）。
    pub fn push_string(&mut self, r: LayerRef) {
        self.strings.push(r);
    }
    /// 某层贴图引用（声明序）。
    pub fn textures_at(&self, layer: i32) -> Vec<&LayerRef> {
        self.textures.iter().filter(|r| r.layer == layer).collect()
    }
    /// 某层字符串引用（声明序）。
    pub fn strings_at(&self, layer: i32) -> Vec<&LayerRef> {
        self.strings.iter().filter(|r| r.layer == layer).collect()
    }
    pub fn textures(&self) -> &[LayerRef] {
        &self.textures
    }
    pub fn strings(&self) -> &[LayerRef] {
        &self.strings
    }
}

/// scope 注册表（字符串/贴图两域；键=绝对 `/名` 或 `域/名` 复合键）。
///
/// 查找语义（E-0168 事实①）：名首字符 `/` → 绝对直查；否则以
/// [`Self::current_domain`] 拼复合键，miss 沿父域上爬（剥除末段重拼重查）。
/// 登记侧：贴图条目（ITEM_TEX 两处 0x6f07e0ea/0x6f07e185 形）与具名 String
/// 语句（BLOCK_FONT 0x6f07b990 形）——拼键细节未逐体，登记 API 以显式键承载。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScopeRegistry {
    textures: BTreeMap<String, String>,
    strings: BTreeMap<String, String>,
    /// 当前域（显式输入；身份源串构造未证=Pending，见档头）。
    pub current_domain: String,
}

/// scope 查找结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScopeLookup<'a> {
    /// 命中（复合键 + 条目值：贴图文件路径/字符串文案）。
    Hit { key: String, value: &'a str },
    /// 全 miss（绝对形或父域爬尽）——错误面「not defined in scope!」。
    Miss,
}

impl ScopeRegistry {
    pub fn new(current_domain: impl Into<String>) -> Self {
        Self {
            textures: BTreeMap::new(),
            strings: BTreeMap::new(),
            current_domain: current_domain.into(),
        }
    }

    /// 登记贴图条目（ITEM_TEX 形；键由调用方按域拼好）。
    pub fn register_texture(&mut self, key: &str, file: &str) {
        self.textures.insert(key.to_owned(), file.to_owned());
    }

    /// 登记字符串条目（BLOCK_FONT 具名 String 语句形）。
    pub fn register_string(&mut self, key: &str, value: &str) {
        self.strings.insert(key.to_owned(), value.to_owned());
    }

    /// 查找（E-0168 事实①两分支：`/` 绝对｜复合键+父域上爬）。
    pub fn lookup(&self, kind: ScopeKind, name: &str) -> ScopeLookup<'_> {
        let table = match kind {
            ScopeKind::Texture => &self.textures,
            ScopeKind::String => &self.strings,
        };
        if let Some(value) = table.get(name) {
            return ScopeLookup::Hit {
                key: name.to_owned(),
                value,
            };
        }
        // 复合键 + 父域上爬（粒度=按 '/' 段剥除，工程承载见档头注记）。
        let mut domain = self.current_domain.as_str();
        loop {
            let key = format!("{domain}/{name}");
            if let Some(value) = table.get(&key) {
                return ScopeLookup::Hit { key, value };
            }
            match domain.rfind('/') {
                Some(pos) => domain = &domain[..pos],
                None => return ScopeLookup::Miss,
            }
        }
    }

    /// 键直查（登记面/装配期消费方用；不走上爬）。
    pub fn get(&self, kind: ScopeKind, key: &str) -> Option<&str> {
        let table = match kind {
            ScopeKind::Texture => &self.textures,
            ScopeKind::String => &self.strings,
        };
        table.get(key).map(String::as_str)
    }

    pub fn texture_count(&self) -> usize {
        self.textures.len()
    }
    pub fn string_count(&self) -> usize {
        self.strings.len()
    }
}
