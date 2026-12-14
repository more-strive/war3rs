//! E-0236 字体装载期写方与选择链：名字→文件绑定 = `"%s"` 原样拷贝 / 惰性名键
//! 注册表 / 名源三通道 / 句柄 0 的父链与默认档回退 / 失败面 / SetFont 写方。
//!
//! 证据（`docs/evidence/e0236.md` 事实①②⑥，2026-11-16 取证窗；本模块纯消费）：
//! - **名字→文件绑定 = 恒等**（事实①）：AUCGxFont init `FUN_6f0da530` 首行
//!   `Ordinal_578(this+0xac, 0x104, &DAT_6f95193c, name)`，模板
//!   `0x6f95193c="%s\0"`（read_bytes 直读）——**字体名原样拷入 0x104 缓冲，无
//!   dfst/war3skins 字体节映射参与**。这是 E-0096 终裁③（war3skins font 节零
//!   消费者）的机制解释：不存在名字→文件表，FDF 里的 `FrameFont MasterFont`
//!   被当作**文件名** `MasterFont` 去开档。对外唯一入口 [`font_file_for_name`]。
//!   附带：`Ordinal_578` = snprintf 族跳板（事实⑥，RVA 0x3ae30）——拷贝语义按
//!   snprintf 截断（0x104 缓冲含 NUL），见 [`font_name_buffer_copy`]。
//! - **注册表填充侧 = 惰性自域**（事实①；**ABI＝E-0223 RENDER-EV-99 事实④
//!   定谳**）：`FUN_6f17f870(ECX=名, EDX=旗标, 栈=字号 float)`（`ret 4`）→
//!   字号经 `FUN_6f78a260` ÷0.6f 后 `comiss/ja` 钳 ≤1.0f 进 `%f`、`EDX` 原值进
//!   `%d` → `Ordinal_578` 键 `"%s-%d-%f"` → `FUN_6f17f2d0` 查 → miss 走
//!   `Ordinal_590` 哈希＋`FUN_6f17eee0` 插节点 → `FUN_6f0cebd0(变换字号, flag&3)`
//!   创建；失败 `FUN_6f17fe40` 摘节点返 0、成功 `FUN_6f04f1c0(node,"HTEXTFONT")`。
//!   E-0096「填充侧自域触发 / 模块外」两候选＝**前者为真**——本模块
//!   [`FontCacheRegistry`] 即该填充/查询侧。
//! - **名源三通道**（事实①，装配带 `FUN_6f0959a0`）：①帧自有 intern 串
//!   （`FUN_6f0516f0`）；②缺省空串（`&DAT_6f950d90` 零字节）；③运行期覆写钩
//!   `DAT_6fbb9ca8`（帧 +0x54 非零时回调填 0x104 缓冲，故覆写优先）。
//! - **空名/非档名后果链**（事实①）：face 装载失败（+0xa0=0）→ 创建失败 →
//!   节点摘除 → **帧字体柄 0** → 文本帧走父链 → 仍无则默认档（FRIZQT 族，
//!   E-0096① 两处无条件装载）。
//! - **`+0x30` 写方入口 = SetFont / SetFontHandle 对**（事实②；**E-0223
//!   RENDER-EV-99 事实③④ 补全**）：`FUN_6f09ce60`（SetFont，`ret 0xc`）释旧柄 →
//!   `FUN_6f099ac0(name,size,flags)`（薄壳：`EDX` 按 `dl&1→1, dl&2→2` 重映射→
//!   `6f17f870`）→ 写 `+0x30` → `vt+0x7c` 通知；`FUN_6f09ce30`（`ret 4`，释旧柄→
//!   `FUN_6f04f200(handle)` 取引用→写 `+0x30`→`vt+0x7c` 通知；E-0334 记为
//!   `SetFontHandle`、EV99 记名 `SetZ`，实为同一 `+0x30` TRef 句柄写方，与条族
//!   `CStatBar` slot31 深度写非同槽虚函数）；通知槽语义对 0x7c 字体（三表
//!   `CTextFrame`/`CListBoxItem`/`CTimerTextFrame` 覆写 `FUN_6f0a9d10`＝
//!   `FUN_6f09b8b0`＋`FUN_6f0bd630(this+0xb4,0)`） / 0x80 字号（同三表覆写
//!   `FUN_6f0a9d30`＝`FUN_6f09b8e0`＋`FUN_6f0bd630(this+0xb4,0)`：字号未设 `+0x34≤0`
//!   则向子链下行 + 重排队） / 0x84 广播（`FUN_6f09b7f0`：根帧门 `+0x2c==0` ∧ 当前屏
//!   守卫 `DAT_6fbb9d8c==this`）。
//!
//! 未证不实现（沿留，不猜）：
//! - ~~face 装载带内层名字→数据获取（E-0236 未决①）~~ **E-0275① 收口**：内层＝
//!   名字原样经 Storm!279 thunk 开档+整读→FT2 New_Memory_Face→'unic'→HFACE 池
//!   →**同名注册**，零名字变换——开档侧**不经**版本化名注册表（该表在 caller 侧
//!   glue 带解析，`FUN_6f324ad0`）；体级模型见 [`super::face_load`]。故「档内
//!   有哪些字体文件」仍由调用方以 [`FontInventory`] 显式供给，本模块不冒充
//!   Storm 开档实现。
//! - ~~`DAT_6fbb9ca8` 钩安装方（未决③）~~ **E-0275③ 负结论收口**：六写形全零
//!   ——纯原版二进制静态面**无安装方**，[`FontNameSource::RuntimeHook`] 通道
//!   （帧 +0x54 非零时回调）为死支，`frame_font_name` 的 hook 实参恒 None。
//! - `FUN_6f0cebd0` 体内部（E-0096 未决②）——`Size`/`scale` 如何进 FT 面尺寸由
//!   raster 面（E-0150 度量链）承载。

use super::{
    cache_key, create_flag_map, fallback_slot_loads, key_size_field, FONT_NAME_BUF, FRIZQT_TTF,
};

// ─────────────────────────────────────────────────────────────────────────────
// 一、名字→文件绑定（事实①：`"%s"` 原样拷贝）
// ─────────────────────────────────────────────────────────────────────────────

/// 名字→文件绑定模板串（`0x6f95193c`，事实① read_bytes 钉值）。
pub const FONT_NAME_BINDING_TPL: &str = "%s";

/// 绑定模板串 VA（`0x6f95193c`）。
pub const FONT_NAME_BINDING_TPL_VA: u32 = 0x6f95_193c;

/// 名字→文件绑定：**恒等**（事实①——模板 `"%s"` 原样拷贝，无 dfst 映射）。
///
/// 输入 FDF 字体名（`FrameFont`/`Font` 首参，E-0096 B2：语料全按名引用），输出
/// 交给 face 装载的开档名。**不得**在此接入 war3skins 映射行
/// （[`super::WAR3SKINS_DFST_PATH`] 在 Game.dll 静态面零消费者，E-0096 终裁③）；
/// 名字非档内文件时的后果见 [`FontLoadFailure::NotInArchive`]。
pub fn font_file_for_name(name: &str) -> &str {
    name
}

/// snprintf 式拷贝进 0x104 缓冲（事实①/⑥：`Ordinal_578` = snprintf 族跳板）。
///
/// 缓冲长 [`FONT_NAME_BUF`]（0x104）含终止 NUL ⇒ 名最长 0x103 字节；超长按字节
/// 截断到字符边界（UTF-8 名不切半个码点）。返回值=实际落入缓冲的名字。
pub fn font_name_buffer_copy(name: &str) -> &str {
    let max = FONT_NAME_BUF - 1;
    if name.len() <= max {
        return name;
    }
    let mut end = max;
    while end > 0 && !name.is_char_boundary(end) {
        end -= 1;
    }
    &name[..end]
}

// ─────────────────────────────────────────────────────────────────────────────
// 二、名源三通道（事实①：装配带 FUN_6f0959a0）
// ─────────────────────────────────────────────────────────────────────────────

/// 运行期覆写钩全局址（`DAT_6fbb9ca8`，事实①）。
pub const FONT_NAME_HOOK_ADDR: u32 = 0x6fbb_9ca8;

/// 覆写钩门：帧 +0x54 非零时回调填 0x104 缓冲（事实①）。
pub const FONT_NAME_HOOK_FRAME_OFF: u32 = 0x54;

/// 缺省空串源（`&DAT_6f950d90`＝零字节，事实①）。
pub const EMPTY_NAME_STR_VA: u32 = 0x6f95_0d90;

/// SetFont 门：帧 +0x50 旗标 bit2（事实①——`FUN_6f09ce60` 门内装配带调用）。
pub const FRAME_SET_FONT_GATE_OFF: u32 = 0x50;

/// 门位（bit2）。
pub const FRAME_SET_FONT_GATE_BIT: u32 = 0x4;

/// 字体名源三通道（事实①）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontNameSource {
    /// ①帧自有 intern 串（`FUN_6f0516f0` 串堆访问器，E-0211R）。
    FrameIntern(String),
    /// ②缺省空串（`&DAT_6f950d90` 零字节）——后果链入口
    /// （[`FontLoadFailure::EmptyName`]）。
    DefaultEmpty,
    /// ③运行期覆写钩（`DAT_6fbb9ca8`，帧 +0x54 非零时回调填缓冲）——
    /// **E-0275③ 旧负结论（后经 E-0334 增补 MENU-EV9 勘误一改判）**：`DAT_6fbb9ca8` 实由
    /// `CGlueMgr` ctor `0x6f2a7951` 经唯一写站 `0x6f090bc0` 静态安装 `FUN_6f2b7040`（skin 查表回调）；
    /// 新纯核与真字节 4 门组合见 [`super::screen_root_chain::apply_frame_font_6f0959a0`]。
    RuntimeHook(String),
}

impl FontNameSource {
    /// 生效名（缺省空串支=空串——引擎拷入空名走失败链，不跳过面）。
    pub fn name(&self) -> &str {
        match self {
            FontNameSource::FrameIntern(s) | FontNameSource::RuntimeHook(s) => s,
            FontNameSource::DefaultEmpty => "",
        }
    }

    /// 是否走空名失败链。
    pub fn is_empty(&self) -> bool {
        self.name().is_empty()
    }
}

/// 按事实① 三通道取生效名源：覆写钩（帧 +0x54 非零）优先 → 帧 intern 串 →
/// 缺省空串。
pub fn frame_font_name(intern: Option<&str>, hook: Option<&str>) -> FontNameSource {
    match hook {
        Some(s) => FontNameSource::RuntimeHook(s.to_owned()),
        None => match intern {
            Some(s) => FontNameSource::FrameIntern(s.to_owned()),
            None => FontNameSource::DefaultEmpty,
        },
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 三、字体句柄与惰性名键注册表（事实①：FUN_6f17f870 链）
// ─────────────────────────────────────────────────────────────────────────────

/// 字体对象柄（CGxFont 句柄；**0=无效**——事实①「创建失败 → 帧字体柄 0」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FontHandle(u32);

impl FontHandle {
    /// 无效柄（0）——面装载/创建失败后的落点，选择链据此上溯父链。
    pub const INVALID: FontHandle = FontHandle(0);

    /// 由原始 dword 建柄（0 保持无效语义）。
    pub fn new(raw: u32) -> Self {
        FontHandle(raw)
    }

    /// 原始 dword。
    pub fn raw(self) -> u32 {
        self.0
    }

    /// 有效（非 0）。
    pub fn is_valid(self) -> bool {
        self.0 != 0
    }
}

/// 字体装载/创建失败面（事实① 后果链；**失败不建缓存节点**）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontLoadFailure {
    /// 空名（名源通道② 或空 intern 串）→ face 装载失败。
    EmptyName,
    /// 名非档内文件（恒等绑定后开档 miss）→ face 装载失败。
    NotInArchive,
    /// face 成功但字体对象创建失败（`FUN_6f0cebd0` 失败支；体内部未证——
    /// E-0096 未决②）。
    CreateRejected,
}

/// 档内可用字体文件名集（**显式外部输入**）。
///
/// 原版为 Storm 按名开档（face 装载带内层，E-0236 未决①）——该层未逐体，本结构
/// 只承载「这些名字在档内存在」这一事实面，不做开档。名字比较按 ASCII 忽略大小写
/// （face 缓存查用 `Ordinal_509` 大小写不敏感比对，E-0150；档名哈希亦不区分大小写，
/// E-0006）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FontInventory {
    files: Vec<String>,
}

impl FontInventory {
    /// 由文件名集建（如 `["FRIZQT__.TTF"]`）。
    pub fn new(files: &[&str]) -> Self {
        Self {
            files: files.iter().map(|f| (*f).to_owned()).collect(),
        }
    }

    /// 仅引擎回退字体 `FRIZQT__.TTF`（E-0096① 两处无条件装载——最小语料面）。
    pub fn frizqt_only() -> Self {
        Self::new(&[FRIZQT_TTF])
    }

    /// 名是否在档内（ASCII 忽略大小写）。
    pub fn contains(&self, name: &str) -> bool {
        self.files.iter().any(|f| f.eq_ignore_ascii_case(name))
    }

    /// 文件集（只读）。
    pub fn files(&self) -> &[String] {
        &self.files
    }
}

/// 一个已创建字体缓存条目（键 `"%s-%d-%f"`，事实①；ABI＝RENDER-EV-99 事实④）。
#[derive(Debug, Clone, PartialEq)]
pub struct FontCacheEntry {
    /// 缓冲键（[`super::cache_key`] 产物）。
    pub key: String,
    /// 字体名（恒等绑定后即文件名的候选）。
    pub name: String,
    /// `%d` 实参（**RENDER-EV-99 事实④定谳**：`FUN_6f17f870` 的 `EDX` 旗标原值，
    /// 非旧 E-0224 猜读的尺寸域；字段名保留历史兼容，传入 `FUN_6f0cebd0` 前经
    /// [`super::create_flag_map`] 掩为低两位）。
    pub size: i32,
    /// `%f` 实参（变换后字号＝[`super::key_size_field`] 产物，即栈字号 ÷0.6f
    /// 后经 `comiss/ja` 钳 ≤1.0——RENDER-EV-99 事实④ raw asm）。
    pub scale: f32,
    /// 传给 `FUN_6f0cebd0` 的重映射旗标（`flag & 3`＝[`super::create_flag_map`]）。
    pub create_flags: u32,
    /// 字体对象柄（有效）。
    pub handle: FontHandle,
}

/// 一次解析的三态（事实①：命中 / 新建 / 失败摘节点）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontCacheOutcome {
    /// 注册表命中（不重建）。
    Hit,
    /// miss → 插入节点 → 创建成功。
    Created,
    /// 失败——节点已摘（`FUN_6f17fe40`），下次同键仍 miss。
    Failed(FontLoadFailure),
}

/// 一次解析结果。
#[derive(Debug, Clone, PartialEq)]
pub struct FontCacheResolve {
    /// 缓冲键（无论成败均产——键在创建前格式化）。
    pub key: String,
    /// 三态。
    pub outcome: FontCacheOutcome,
    /// 成功时的柄；失败 `None`（对应帧字体柄 0）。
    pub handle: Option<FontHandle>,
}

/// 惰性名键字体注册表（事实①：`FUN_6f17f870` 填充/查询侧；E-0096② 缓存机器）。
///
/// 查找按**键串**精确比对（`"%s-%d-%f"` 产物；原版 `FUN_6f17f2d0` 走 Ordinal_590
/// 哈希+Ordinal_508 串比——哈希序未转录，等价查询面用精确键串承载）。
#[derive(Debug, Clone)]
pub struct FontCacheRegistry {
    entries: Vec<FontCacheEntry>,
    next_handle: u32,
    hits: u64,
    misses: u64,
    failures: u64,
}

impl Default for FontCacheRegistry {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            next_handle: 1,
            hits: 0,
            misses: 0,
            failures: 0,
        }
    }
}

impl FontCacheRegistry {
    /// 空注册表（初始零条目——填充侧惰性，事实①）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 按（名, 旗标, 字号 fraction）解析字体对象（= `FUN_6f17f870` 链；
    /// **ABI＝RENDER-EV-99 事实④**）。
    ///
    /// 序：字号 fraction 经 [`super::key_size_field`]（÷0.6f 钳 ≤1.0）变换 → 键
    /// `"%s-%d-%f"`（`%d`=旗标 `flag` 原值、`%f`=变换后值）→ 查 → 命中返柄；miss
    /// 名空/不在档内 → 失败（不建节点）；否则插节点并以 `create_flag_map(flag)` 创建。
    pub fn resolve(
        &mut self,
        name: &str,
        flag: i32,
        size_fraction: f32,
        inventory: &FontInventory,
    ) -> FontCacheResolve {
        // RENDER-EV-99 事实④：`FUN_6f78a260` ÷0.6f 后 `comiss 1.0,v; ja` 钳 ≤1.0。
        let scale = key_size_field(size_fraction);
        let key = cache_key(name, flag, size_fraction);
        if let Some(e) = self.entries.iter().find(|e| e.key == key) {
            self.hits += 1;
            return FontCacheResolve {
                key,
                outcome: FontCacheOutcome::Hit,
                handle: Some(e.handle),
            };
        }
        self.misses += 1;
        let failure = if name.is_empty() {
            Some(FontLoadFailure::EmptyName)
        } else if !inventory.contains(font_file_for_name(name)) {
            Some(FontLoadFailure::NotInArchive)
        } else {
            None
        };
        if let Some(f) = failure {
            // 事实①：创建失败 → FUN_6f17fe40 摘节点——失败不入表。
            self.failures += 1;
            return FontCacheResolve {
                key,
                outcome: FontCacheOutcome::Failed(f),
                handle: None,
            };
        }
        let handle = FontHandle::new(self.next_handle);
        self.next_handle += 1;
        self.entries.push(FontCacheEntry {
            key: key.clone(),
            name: name.to_owned(),
            size: flag,
            scale,
            create_flags: create_flag_map(flag),
            handle,
        });
        FontCacheResolve {
            key,
            outcome: FontCacheOutcome::Created,
            handle: Some(handle),
        }
    }

    /// 条目数（=注册表节点数）。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 是否空表。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 缓存命中次数。
    pub fn hits(&self) -> u64 {
        self.hits
    }

    /// miss 次数（含失败——失败不建节点，故同键可重复 miss）。
    pub fn misses(&self) -> u64 {
        self.misses
    }

    /// 失败次数。
    pub fn failures(&self) -> u64 {
        self.failures
    }

    /// 条目（只读）。
    pub fn entries(&self) -> &[FontCacheEntry] {
        &self.entries
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 四、选择链：帧自有 → 父链 → 默认档（事实① 后果链 / E-0096① 回退双槽）
// ─────────────────────────────────────────────────────────────────────────────

/// 帧字体选择结果（E-0236① 后果链的可执行形）。
#[derive(Debug, Clone, PartialEq)]
pub enum FontSelection {
    /// 帧自有字体柄有效。
    Frame(FontHandle),
    /// 帧柄为 0 → 上溯父链命中（`depth`=向上层数，1=直接父）。
    Ancestor { handle: FontHandle, depth: usize },
    /// 全链无柄 → 默认档表（E-0096①：FRIZQT 双槽无条件装载；本模型取槽 0）。
    DefaultSlot {
        slot: usize,
        file: &'static str,
        scale: f32,
    },
}

/// 沿帧链解析字体（自有 → 父链逐级 → 默认档）。
///
/// `own`=帧字体柄（0 → [`FontHandle::INVALID`] 或 `None` 等价）；`ancestors`=父链
/// 自近及远。默认档取 [`fallback_slot_loads`] 槽 0（`FRIZQT__.TTF`，缩放
/// [`SLOT_EFFECTIVE_SCALE`]）。
pub fn resolve_font_selection(
    own: Option<FontHandle>,
    ancestors: &[Option<FontHandle>],
) -> FontSelection {
    if let Some(h) = own {
        if h.is_valid() {
            return FontSelection::Frame(h);
        }
    }
    for (i, h) in ancestors.iter().enumerate() {
        if let Some(h) = h {
            if h.is_valid() {
                return FontSelection::Ancestor {
                    handle: *h,
                    depth: i + 1,
                };
            }
        }
    }
    let slot = fallback_slot_loads(false)[0];
    FontSelection::DefaultSlot {
        slot: slot.slot,
        file: slot.file,
        scale: slot.scale,
    }
}

// ─────────────────────────
// 四-b、字号父链（E-0334 事实⑤＝C6 高链全句；2026-12-05 M-TEXT-2 消费）
// ─────────────────────────

/// 高链缺省档槽 0 字号（`DAT_6f96439c[0]` 0.02×0.6＝0.012，
/// `FUN_6f175f10`→`FUN_6f78a2d0` y×0.6；＝[`crate::font::SLOT_EFFECTIVE_SCALE`]）。
pub fn default_slot_height() -> f32 {
    crate::font::SLOT_EFFECTIVE_SCALE
}

/// 第 2 分支字号换算（`FUN_6f17fb40(柄)`＝`(float)(uint)[CGxFont+0x1b0] ÷ Y × 0.6`；
/// probe hexp：FUN_6f0cf000 uint→f32 相除（divss）、FUN_6f17fb40 再 ×0.6——运算次序
/// `先 ÷Y 后 ×0.6`）。
pub fn handle_px_height_to_ui(px_height: u32, viewport_y: f32) -> f32 {
    (px_height as f32 / viewport_y) * 0.6
}

/// 高链逐帧供体（`FUN_6f0999d0` 每帧判本帧 `+0x34`／`+0x30`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameHeightFacet {
    /// 帧字号 `+0x34`（0＝未设）。
    pub size: f32,
    /// 帧字体柄 `+0x30` 非 0 时的 `(柄, 面像素高 uint〔CGxFont+0x1b0〕)`；
    /// `None`＝柄 0。
    pub handle_pxh: Option<(FontHandle, u32)>,
}

/// 字号父链解析结果（`FUN_6f0999d0` 四分支）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FontHeightSelection {
    /// 分支 1：本帧 `+0x34` > 0 → 高＝自身字号（**柄链独立继续走父链**——
    /// [`resolve_font_selection`] 与本链互不掺和）。
    OwnFrame(f32),
    /// 分支 2：本帧字号 ≤0 且柄 ≠0 → 高＝`FUN_6f17fb40(柄)`；**递归止于此，
    /// 不到全局槽表**。
    FromHandle { handle: FontHandle, height: f32 },
    /// 分支 4：父链尽（根帧柄/字号皆 0）→ 全局槽表槽 0（柄＝`DAT_6fbe3b74[0]`、
    /// 高＝0.012）——**不取任何屏对象字段**。
    DefaultSlot { height: f32 },
}

/// 沿帧链解析字号（`FUN_6f0999d0` 四分支真字节，E-0334 事实⑤）。
///
/// `own`＝本帧供体；`ancestors`＝父链自近及远（每帧同样两判）。cjk 旗标
/// （`DAT_6fbbd35c`，由 LANGID 判别——[`crate::font::locale_flag`] 单源）不参与
/// 高链，只参与对步进宽域（E-0334 事实⑦）。
///
/// 前提注记（E-0334 未决③ → **MENU-EV9 §A 定谳闭合**）：
/// 11 个继承 `StandardFrameTemplate` 的本地屏根与 2 个 `BattleNetFrameTemplate` 屏根经
/// `FUN_6f06ea10`→`FUN_6f0959a0`（勘误一 `[0x6fbb9ca8]=FUN_6f2b7040` 静态安装）在屏根
/// 写 `+0x30 = Fonts\dfst-m3u.ttf`、`+0x34 = 0`，故其子帧无自有字号时止于**分支 2**
/// （Y=600 → `15px / 0x3c75c290`，Y=768 → `19px / 0x3c733334`）；分支 4 缺省 `0.012f`
/// 仅在无模板裸根（如 `CTitle`）生效，且槽 0 已被 `FUN_6f0280e0` 覆写为 `[Misc] FontTexture`
/// （勘误二）。屏根继承与无名帧分流纯核见 [`super::screen_root_chain`]。
pub fn resolve_font_height(
    own: FrameHeightFacet,
    ancestors: &[FrameHeightFacet],
    viewport_y: f32,
) -> FontHeightSelection {
    // 分支 1（本帧字号 >0）。
    if own.size > 0.0 {
        return FontHeightSelection::OwnFrame(own.size);
    }
    // 分支 2（本帧字号 ≤0 且柄 ≠0）——止于此，不到全局槽表。
    if let Some((handle, pxh)) = own.handle_pxh {
        return FontHeightSelection::FromHandle {
            handle,
            height: handle_px_height_to_ui(pxh, viewport_y),
        };
    }
    // 分支 3：上行到父帧重复 1–2（高仍取祖先字号分支、柄链取最近祖先柄——
    // 两链独立）。
    for a in ancestors {
        if a.size > 0.0 {
            return FontHeightSelection::OwnFrame(a.size);
        }
        if let Some((handle, pxh)) = a.handle_pxh {
            return FontHeightSelection::FromHandle {
                handle,
                height: handle_px_height_to_ui(pxh, viewport_y),
            };
        }
    }
    // 分支 4：根到全局槽表（槽 0＝FRIZQT__.TTF @ 0.012）。
    FontHeightSelection::DefaultSlot {
        height: default_slot_height(),
    }
}

/// 文本字体名与「实际装载字体文件」的对齐结论（渲染侧回退计数用）。
///
/// 语义边界：FDF 名经恒等绑定（[`font_file_for_name`]）后若不能开档即走默认档
/// （E-0236①）——故 `name` 与已装载文件名不等即视为**回退默认档**。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextFontSelection {
    /// 名与已装载文件一致（大小写不敏感）。
    Named,
    /// 名缺失/空/不可装载 → 默认档（FRIZQT）。
    DefaultFallback,
    /// 调用方未声明已装载文件名——选择面未验（不猜）。
    Unverified,
}

/// 判定文本帧字体名是否落到已装载文件（见 [`TextFontSelection`]）。
pub fn select_text_font(name: Option<&str>, loaded_file: Option<&str>) -> TextFontSelection {
    let Some(loaded) = loaded_file else {
        return TextFontSelection::Unverified;
    };
    match name {
        Some(n) if !n.is_empty() && n.eq_ignore_ascii_case(loaded) => TextFontSelection::Named,
        _ => TextFontSelection::DefaultFallback,
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 五、SetFont 写方与通知槽（事实②：+0x30 唯一写入口）
// ─────────────────────────────────────────────────────────────────────────────

/// SetFont 体（`FUN_6f09ce60`，事实②：`+0x30` 写方唯一入口）。
pub const SET_FONT_FN: u32 = 0x6f09_ce60;

/// 名解析薄壳（`FUN_6f099ac0` → `6f17f870`；callers 恰二，事实②）。
pub const SET_FONT_NAME_RESOLVE_FN: u32 = 0x6f09_9ac0;

/// 运行侧字体柄字段（CTextFrame `+0x30`）。
pub const FRAME_FONT_HANDLE_OFF: u32 = 0x30;

/// 运行侧字号字段（CTextFrame `+0x34`）。
pub const FRAME_FONT_SIZE_OFF: u32 = 0x34;

/// 字形旗标块字段（CTextFrame `+0x1f0`，指针→{flags,mask}，E-0224②）。
pub const FRAME_FONT_FLAGS_BLOCK_OFF: u32 = 0x1f0;

/// 通知槽：字体变更（SetFont 尾）。
pub const NOTIFY_FONT_CHANGED_SLOT: u32 = 0x7c;

/// 通知槽：字号变更（`FUN_6f09cea0` 尾；体=`FUN_6f0a9d30`）。
pub const NOTIFY_SIZE_CHANGED_SLOT: u32 = 0x80;

/// 通知槽：全树广播下行（体=`FUN_6f09b7f0`）。
pub const NOTIFY_BROADCAST_SLOT: u32 = 0x84;

/// 字号通知体（`FUN_6f0a9d30`）行为分派。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeNotifyAction {
    /// 字号已设（`+0x34` > 0）——就地生效。
    SetSize,
    /// 字号未设（`+0x34` ≤ 0）——向子链（`+0x1c`）下行 `vt+0x80` 并重排队
    /// （`FUN_6f0bd630(0)`＝E-0111 布局面消费对接）。
    DescendChildren,
}

/// 字号变更通知动作（事实②：字号未设则下行 + 重排队）。
pub fn size_notify_action(size: f32) -> SizeNotifyAction {
    if size > 0.0 {
        SizeNotifyAction::SetSize
    } else {
        SizeNotifyAction::DescendChildren
    }
}

/// 广播通知（`FUN_6f09b7f0`）能否到达本帧（事实②：根帧门 `+0x2c==0` ∧ 当前屏
/// 守卫 `DAT_6fbb9d8c==this`）。
pub fn broadcast_reaches(is_root: bool, on_current_screen: bool) -> bool {
    is_root && on_current_screen
}

/// SetFont 一步（事实② 体序：释旧 → 解析名 → 写 +0x30 → 通知 vt+0x7c）。
#[derive(Debug, Clone, PartialEq)]
pub enum SetFontStep {
    /// 释旧柄（`FUN_6f04f1a0` 引用计数释放；旧柄有效才发生）。
    ReleaseOld(FontHandle),
    /// `FUN_6f099ac0(name)` 名解析（失败落点=0）。
    ResolveName(String),
    /// 写 `+0x30`（失败时为 [`FontHandle::INVALID`]）。
    WriteHandle(FontHandle),
    /// `(**(vt+0x7c))(柄)` 通知。
    NotifyFontChanged,
}

/// SetFont 执行计划（事实② 体序的可执行形）。
///
/// `resolved`=解析结果（失败传 [`FontHandle::INVALID`]——写 0 后通知照发，事实②
/// 体尾无条件通知）。
pub fn set_font_plan(
    old: Option<FontHandle>,
    name: &str,
    resolved: FontHandle,
) -> Vec<SetFontStep> {
    let mut steps = Vec::with_capacity(4);
    if let Some(h) = old {
        if h.is_valid() {
            steps.push(SetFontStep::ReleaseOld(h));
        }
    }
    steps.push(SetFontStep::ResolveName(name.to_owned()));
    steps.push(SetFontStep::WriteHandle(resolved));
    steps.push(SetFontStep::NotifyFontChanged);
    steps
}
