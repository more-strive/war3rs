//! E-0275 消费面一/二：face 装载带内层（E-0236 未决① 收口）+ 名→实文件双真路
//! （E-0236 未决①' MasterFont 表现定谳）+ glue 带逐控件选择链 + 屏带预建。
//!
//! 证据（`docs/evidence/e0275.md` 事实①②③⑦，2026-11-18 菜单字体取证窗；本模块
//! 纯消费零新取证）：
//! - **face 装载带内层（事实①）**：`FUN_6f0e1bd0(名缓冲, FT 库)`＝名字非空守卫 →
//!   全局 face 注册表 `DAT_6fbc53f8` 缓存查（命中取 `+0x28` 柄）→ miss →
//!   **`FUN_6f12069a`＝Storm!Ordinal_279 thunk（JMP 形体定谳）按名开档+整读** →
//!   `FUN_6f7c2890`（FT2 New_Memory_Face）→ Select_Charmap `'unic'` → HFACE 池分配
//!   （`FUN_6f120628`＝Ordinal_401 thunk）→ ctor → **同名注册** → 入池。失败关档＝
//!   `FUN_6f1206a6`＝Storm!Ordinal_280 thunk。**零名字变换、零版本化名参与、零目录
//!   前缀**——开档名＝FDF/调用方给的字符串原样。E-0236①「"%s" 恒等」获开档侧闭环。
//! - **名→实文件两条真路（事实②）**：FDF/config 名面（MasterFont 等四名）四档
//!   **零在档**→恒等开档必 miss；glue 带则经 **`FUN_6f324ad0`（版本化名注册表纯
//!   解析器，E-0147 定谳：CustomSkin 域优先→主注册表→`node+0x1c` 实名串柄）** 解析
//!   成实名后 SetFont——语料侧 `UI\war3skins.txt` `[Default]` 六键全＝
//!   `Fonts\dfst-m3u.ttf`（注册表写入端逐体沿留，E-0124 未决② 同面）。屏带预建
//!   `FUN_6f2e50d0` 的 `DAT_6fbe55a0` 仅建/释**零渲染读方**（惰性键缓存预热）。
//! - **逐控件选择链（事实②；e0294 勘正）**：`"MasterFont"` 串立即数引用 63 站；
//!   安装环 `FUN_6f2b52a0`＝**CScoreScreen 站带字体+颜色装配环**（静态形=
//!   **八站**：MasterFont×8＝解析×8＝SetFont×8，运行期站数=`this+0x184`
//!   计数域；站带模型见 `glue::cases::replay_saved_score`）；`FUN_6f288840`＝
//!   CGlueToolTipWar3 ctor（vftable 直证——e0275②「CLoading 域代表体」读法
//!   勘正，e0294 勘误汇总）。
//! - **运行期名钩负结论（事实③）**：`DAT_6fbb9ca8` 读位 36 站全落 FDF 装配带、
//!   写位六形全零——**静态无安装方**，纯原版二进制该分支恒死。
//! - **基准语料（事实⑦）**：`config.txt` `[Game] LANGID=0x00000804`（zh-CN）→
//!   locale 旗标 1（CJK 字形处理激活；不切字体文件）；`Fonts\` 六文件（含 patch
//!   覆盖 DFHeiMd/dffn_b31 两件）。
//!
//! 边界（不冒充）：注册表**写入端**未取证（沿留①）——版本化名注册表按显式输入
//! 建模（[`VersionedNameRegistry`]），语料侧取值由 [`SkinFontTable`]（war3skins
//! `[Default]` 节解析）供给；~~`FUN_6f02a2f0` 配置高读体未取证~~ **E-0223
//! RENDER-EV-99 事实④ 体面已定谳**（ECX=节名/EDX=键名/栈缺省 float、`ret 4`，
//! 偏好槽 0xd：存在判 `FUN_6f022250`→直取 `FUN_6f022010`，miss→`FUN_6f18b1a0`/
//! `FUN_6f18b030` 双路、全 miss 返栈缺省——安装环高度仍显式输入承载）；
//! `FUN_6f2a1f40` 的 ini 对象 `0x6fb68fac` 归档未证（沿留④）——ChatFont%u
//! 键值显式输入。

use super::chain::{self, FontHandle, SetFontStep};
use super::{FRIZQT_TTF, WAR3SKINS_DFST_PATH};

// ─────────────────────────────────────────────────────────────────────────────
// 一、face 装载带内层（事实①：FUN_6f0e1bd0 全链）
// ─────────────────────────────────────────────────────────────────────────────

/// face 装载编排体（`FUN_6f0e1bd0`；ECX=obj+0xac 名缓冲，EDX=FT 库）。
pub const FACE_LOAD_ORCHESTRATE_FN: u32 = 0x6f0e_1bd0;

/// FT 库单例取/建（`FUN_6f0cea20`，装载链首段）。
pub const FT_LIBRARY_SINGLETON_FN: u32 = 0x6f0c_ea20;

/// 全局 face 注册表（`DAT_6fbc53f8`；stpl 哈希+LRU）。
pub const FACE_GLOBAL_REGISTRY_ADDR: u32 = 0x6fbc_53f8;

/// 注册表缓存查体（`FUN_6f0e25e0`；命中取 `+0x28` 柄 `FUN_6f04f200`）。
pub const FACE_CACHE_QUERY_FN: u32 = 0x6f0e_25e0;

/// Storm!Ordinal_279 thunk（`FUN_6f12069a`，JMP 形体定谳）＝按名开档+整读
/// （栈 `name,&buf,&size,0,0` 形；E-0049/E-0208 同序号在档）。
pub const STORM_OPEN_READ_THUNK_FN: u32 = 0x6f12_069a;

/// Storm!Ordinal_280 thunk（`FUN_6f1206a6`）＝失败路径关档（thunk 体两份，e0275a）。
pub const STORM_CLOSE_THUNK_FN: u32 = 0x6f12_06a6;

/// FT2 New_Memory_Face 包装（`FUN_6f7c2890(FT 库,buf,size,&face)`）。
pub const FT_NEW_MEMORY_FACE_FN: u32 = 0x6f7c_2890;

/// FT_Select_Charmap（`FUN_6f7c3b30`，EDX=0x756e6963='unic'——E-0150① 锚）。
pub const FT_SELECT_CHARMAP_UNIC_FN: u32 = 0x6f7c_3b30;

/// `'unic'` charmap 选择立即数（E-0150① 锚）。
pub const FT_CHARMAP_UNIC_TAG: u32 = 0x756e_6963;

/// HFACE 池分配（`FUN_6f120628(0x2c,"HFACE",-2,0)`＝Storm!Ordinal_401 thunk）。
pub const HFACE_POOL_ALLOC_THUNK_FN: u32 = 0x6f12_0628;

/// HFACE 池 id（0x2c）。
pub const HFACE_POOL_ID_E0275: u32 = 0x2c;

/// FACEDATA ctor（`FUN_6f0e1580`）。
pub const FACEDATA_CTOR_E0275_FN: u32 = 0x6f0e_1580;

/// 同名注册体（`FUN_6f0e2030(节点,名)`）。
pub const FACE_REGISTER_NAME_FN: u32 = 0x6f0e_2030;

/// face 装载内层一步（事实① 体序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceLoadStep {
    /// 名字非空守卫（`CMP byte [ESI],0`；空名直接返 0——不开档）。
    NameGuard,
    /// 注册表缓存查（`FUN_6f0e25e0` @ `DAT_6fbc53f8`）。
    CacheLookup,
    /// 开档 miss——Storm!280 关档（`FUN_6f1206a6`），不建注册表节点。
    OpenFailedClose,
    /// Storm!279 按名开档+整读（**名字原样**，零变换）。
    OpenArchiveRead,
    /// FT2 New_Memory_Face（`FUN_6f7c2890`）。
    NewMemoryFace,
    /// Select_Charmap('unic')。
    SelectCharmapUnic,
    /// HFACE 池分配（Ordinal_401 thunk）。
    PoolAlloc,
    /// FACEDATA ctor（`FUN_6f0e1580`）。
    Ctor,
    /// 同名注册（`FUN_6f0e2030`）。
    RegisterName,
    /// 入池取 `+0x28` 柄（`FUN_6f04f1c0`）。
    PoolRegister,
}

/// 一次 face 装载结果（事实① 三态＋缓存命中态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceLoadOutcome {
    /// 名空——守卫即返（无开档，无注册表副作用）。
    EmptyName,
    /// 开档 miss（名字原样不在档内）——失败路径关档，**不建注册表节点**。
    NotInArchive,
    /// 装载成功（新节点注册入池；柄有效）。
    Created(FontHandle),
    /// 注册表缓存命中（不重建）。
    CacheHit(FontHandle),
}

/// 全局 face 注册表（`DAT_6fbc53f8` 惰性**名键**面——与
/// [`chain::FontCacheRegistry`] 的 `"%s-%d-%f"` 字体对象缓存分立两层）。
#[derive(Debug, Clone, Default)]
pub struct FaceNameRegistry {
    entries: Vec<(String, FontHandle)>,
    next_handle: u32,
}

impl FaceNameRegistry {
    /// 空注册表（初始零条目——装载带惰性填充）。
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            next_handle: 1,
        }
    }

    /// 按名解析 face（事实① 体序；`archive_contains`＝名（恒等绑定后）是否在档内
    /// ——由调用方以 [`chain::FontInventory`] 判定，本层不冒充 Storm 开档）。
    pub fn resolve(&mut self, name: &str, archive_contains: bool) -> FaceLoadOutcome {
        if name.is_empty() {
            return FaceLoadOutcome::EmptyName;
        }
        if let Some((_, h)) = self.entries.iter().find(|(n, _)| n == name) {
            return FaceLoadOutcome::CacheHit(*h);
        }
        if !archive_contains {
            // 失败不入表（节点摘除语义同 chain.rs FontCacheRegistry）。
            return FaceLoadOutcome::NotInArchive;
        }
        let handle = FontHandle::new(self.next_handle);
        self.next_handle += 1;
        self.entries.push((name.to_owned(), handle));
        FaceLoadOutcome::Created(handle)
    }

    /// 条目数。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 是否空表。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// face 装载内层步骤序（事实① 体序的可执行形；缓存命中态由
/// [`FaceNameRegistry::resolve`] 承载，步骤序只展开 miss 两支）。
pub fn face_load_steps(name: &str, archive_contains: bool) -> Vec<FaceLoadStep> {
    let mut out = vec![FaceLoadStep::NameGuard, FaceLoadStep::CacheLookup];
    if name.is_empty() {
        return out;
    }
    if archive_contains {
        out.extend_from_slice(&[
            FaceLoadStep::OpenArchiveRead,
            FaceLoadStep::NewMemoryFace,
            FaceLoadStep::SelectCharmapUnic,
            FaceLoadStep::PoolAlloc,
            FaceLoadStep::Ctor,
            FaceLoadStep::RegisterName,
            FaceLoadStep::PoolRegister,
        ]);
    } else {
        out.extend_from_slice(&[FaceLoadStep::OpenArchiveRead, FaceLoadStep::OpenFailedClose]);
    }
    out
}

// ─────────────────────────────────────────────────────────────────────────────
// 二、版本化名注册表（FUN_6f324ad0 纯解析器；glue 带名→实名）
// ─────────────────────────────────────────────────────────────────────────────

/// 版本化名注册表解析器（`FUN_6f324ad0`，E-0147 定谳；E-0275② 体复核）。
pub const VERSIONED_NAME_RESOLVER_FN: u32 = 0x6f32_4ad0;

/// `"MasterFont"` 串 VA（0x6f97756c；立即数引用 63 站）。
pub const MASTERFONT_STR_VA: u32 = 0x6f97_756c;

/// `"MasterFont"` 立即数引用站数（glue 屏带 0x6f288..0x6f2e + 对局带 0x6f38..0x6f3f）。
pub const MASTERFONT_REF_SITE_COUNT: usize = 63;

/// CustomSkin 域门（`DAT_6fbe5c6c`；优先支）。
pub const CUSTOMSKIN_GATE_ADDR: u32 = 0x6fbe_5c6c;

/// 主注册表查体（`FUN_6f332a80`）。
pub const MAIN_NAME_REGISTRY_FN: u32 = 0x6f33_2a80;

/// 版本化名解析来源（`FUN_6f324ad0` 逐支）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionedNameSource {
    /// CustomSkin 域命中（`DAT_6fbe5c6c` 门→`FUN_6f022250/022160`）。
    CustomSkin(String),
    /// 主注册表命中（`FUN_6f332a80`→`node+0x1c` 实名串柄）。
    MainRegistry(String),
    /// 两域均 miss——解析失败（帧柄落 0）。
    Miss,
}

impl VersionedNameSource {
    /// 解析出的实名（Miss=None）。
    pub fn real_name(&self) -> Option<&str> {
        match self {
            VersionedNameSource::CustomSkin(v) | VersionedNameSource::MainRegistry(v) => Some(v),
            VersionedNameSource::Miss => None,
        }
    }
}

/// 版本化名注册表（**显式输入**——写入端=皮肤装载带，逐端未开，E-0275 沿留①）。
///
/// 不冒充引擎填充：条目由调用方供给（语料侧取值＝war3skins `[Default]` 节，
/// [`SkinFontTable`]）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VersionedNameRegistry {
    custom_skin: Vec<(String, String)>,
    main: Vec<(String, String)>,
}

impl VersionedNameRegistry {
    /// 空注册表。
    pub fn new() -> Self {
        Self::default()
    }

    /// CustomSkin 域插条（优先域）。
    pub fn insert_custom_skin(&mut self, key: &str, value: &str) {
        self.custom_skin.push((key.to_owned(), value.to_owned()));
    }

    /// 主注册表插条。
    pub fn insert_main(&mut self, key: &str, value: &str) {
        self.main.push((key.to_owned(), value.to_owned()));
    }

    /// 解析（`FUN_6f324ad0` 支序：CustomSkin 优先→主注册表→Miss）。
    pub fn resolve(&self, key: &str) -> VersionedNameSource {
        if let Some((_, v)) = self.custom_skin.iter().find(|(k, _)| k == key) {
            return VersionedNameSource::CustomSkin(v.clone());
        }
        if let Some((_, v)) = self.main.iter().find(|(k, _)| k == key) {
            return VersionedNameSource::MainRegistry(v.clone());
        }
        VersionedNameSource::Miss
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 三、war3skins `[Default]` 语料侧字体表（事实②/⑦ 资源面）
// ─────────────────────────────────────────────────────────────────────────────

/// `war3skins.txt` `[Default]` 节字体键→文件表（**语料侧取值**——注册表写入端
/// 沿留①，本表只承载「该键在语料的值」这一资源事实，E-0275 事实②）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SkinFontTable {
    entries: Vec<(String, String)>,
}

impl SkinFontTable {
    /// 解析 `[Default]` 节 `Key=Fonts\xxx.ttf` 行（其余节/非 .ttf 行忽略）。
    pub fn parse_default_section(text: &str) -> Self {
        let mut entries = Vec::new();
        let mut in_default = false;
        for raw in text.lines() {
            let line = raw.trim_end_matches('\r');
            let trimmed = line.trim();
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                in_default = trimmed == "[Default]";
                continue;
            }
            if !in_default {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                if v.to_ascii_lowercase().contains(".ttf") {
                    entries.push((k.trim().to_owned(), v.trim().to_owned()));
                }
            }
        }
        Self { entries }
    }

    /// 按键查值。
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// 条目（只读）。
    pub fn entries(&self) -> &[(String, String)] {
        &self.entries
    }

    /// 以本表为语料侧取值填充主注册表（`MasterFont` 族六键）。
    pub fn fill_main_registry(&self, registry: &mut VersionedNameRegistry) {
        for (k, v) in &self.entries {
            registry.insert_main(k, v);
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 四、名→实文件双真路（事实②：glue 带 vs FDF 帧级）
// ─────────────────────────────────────────────────────────────────────────────

/// CScreenFrame ctor（`FUN_6f0ca1d0`）自设 SetFont 的字体高实参
/// `0x3c75c28f`（float 位型=0.015f）。
///
/// **勘正候选（本刀登记，e0275.md 消费注记）**：e0275.md 事实② 记
/// 「高=0x3c75c28f=1/64」——位级换算 0x3c75c28f=0.015f，1/64=0.015625 的位型为
/// 0x3c800000，**两值不等**；本常量按位型事实登记为 0.015f（不沿用「1/64」口径）。
pub const CSCREENFRAME_SETFONT_HEIGHT_F32: f32 = 0.015;

/// `0x3c75c28f` 原始位型。
pub const CSCREENFRAME_SETFONT_HEIGHT_BITS: u32 = 0x3c75_c28f;

/// 引擎默认柄表（`DAT_6fbe3b74[idx]`，槽66 父链终点；E-0096① 双槽）。
pub const DEFAULT_HANDLE_TABLE_ADDR: u32 = 0x6fbe_3b74;

/// 菜单文本帧字体的两条真路（事实② 定谳的可执行形）。
#[derive(Debug, Clone, PartialEq)]
pub enum MenuTextFontFace {
    /// glue 带代码建帧：注册表解析实名后 SetFont 生效（语料＝`Fonts\dfst-m3u.ttf`）。
    GlueRegistry { resolved: String },
    /// FDF 帧级名恰为档内文件：恒等开档成功（如 `FRIZQT__.TTF`）。
    FrameIdentity { file: String },
    /// FDF 帧级名恒等开档 miss（MasterFont 族）→ 柄 0 → 父链 →
    /// CScreenFrame FRIZQT（高 0.015f）→ `DAT_6fbe3b74` 默认表。
    FallbackChain { missed: String },
}

/// glue 带 SetFont 名（经 `FUN_6f324ad0` 解析；Miss＝解析失败，帧柄落 0）。
pub fn glue_band_set_font_name(key: &str, registry: &VersionedNameRegistry) -> VersionedNameSource {
    registry.resolve(key)
}

/// FDF 帧级名路径（恒等开档；`archive`＝档内文件集）。
pub fn fdf_frame_font_face(name: &str, archive: &chain::FontInventory) -> MenuTextFontFace {
    if archive.contains(chain::font_file_for_name(name)) {
        MenuTextFontFace::FrameIdentity {
            file: name.to_owned(),
        }
    } else {
        MenuTextFontFace::FallbackChain {
            missed: name.to_owned(),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 五、逐控件选择链（事实②：安装环 FUN_6f2b52a0〔e0294 勘正＝CScoreScreen
//     站带装配环，八站静态形〕+ 代表体 FUN_6f288840〔e0294 勘正＝
//     CGlueToolTipWar3 ctor〕）
// ─────────────────────────────────────────────────────────────────────────────

/// 安装环体（`FUN_6f2b52a0`；**e0294 勘正**：域归属=CScoreScreen（SS）——
/// callers=`{FUN_6f2e7ed0 SS tab 体, FUN_6f2efb20 站体}`；站带模型与八站
/// 静态形常量族见 `glue::cases::replay_saved_score`）。
pub const CONTROL_INSTALL_RING_FN: u32 = 0x6f2b_52a0;

/// 安装环 callers（SS 域两站：tab 体+站体——e0126⑨ SS tab 尾派发四填充体
/// 之一）。
pub const CONTROL_INSTALL_RING_CALLERS: [u32; 2] = [0x6f2e_7ed0, 0x6f2e_fb20];

/// CGlueToolTipWar3 ctor（`FUN_6f288840`；站 0x6f28898e。**e0294 勘正**：
/// e0275② 曾读「CLoading 域代表体」——vftable 复读直证为 tooltip ctor，
/// 域归属以 callers 为准；「建 TEXT 帧→配置高→解析→SetFont」链形不变）。
pub const GLUETOOLTIP_WAR3_CTOR_FN: u32 = 0x6f28_8840;

/// 配置高读体（`FUN_6f02a2f0`；RENDER-EV-99 事实④ 体面定谳——ECX=节名/EDX=键名/
/// 栈缺省 float、`ret 4`，偏好槽 0xd：存在判 FUN_6f022250→直取 FUN_6f022010，
/// miss→FUN_6f18b1a0/FUN_6f18b030 双路、全 miss 返栈缺省；安装环高度仍显式输入）。
pub const CONFIG_HEIGHT_READER_FN: u32 = 0x6f02_a2f0;

/// ~~安装环键名表~~（e0294 事实① 勘正：`DAT_6fb69420/24/28` 族＝FontColor
/// 打包 ARGB 三色族 {白， 暖白 A72， 金}——定值与金/白·白/暖白两色对见
/// [`crate::font::statecolor`] `SS_FONTCOLOR_*` 常量族；键名面唯
/// `"MasterFont"` 字面×8 站，无键名表）。

/// 一个控件的字体安装输入（安装环逐帧描述符）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ControlFontDescriptor<'a> {
    /// 版本化名键（如 `MasterFont`）。
    pub key: &'a str,
    /// 配置高（`FUN_6f02a2f0` 读值；体面＝RENDER-EV-99 事实④——值仍显式输入）。
    pub height: f32,
    /// 该键解析出的字体对象柄（显式输入——键 `"%s-%d-%f"` 的 `%d`＝EDX 旗标
    /// 〔RENDER-EV-99 事实④，E-0096 未决②收口〕，柄由调用方经
    /// [`chain::FontCacheRegistry`] 供给；None＝未建）。
    pub handle: Option<FontHandle>,
}

/// 一个控件的字体安装计划（安装环逐帧「配置高→解析名→SetFont」）。
#[derive(Debug, Clone, PartialEq)]
pub struct ControlFontInstall {
    /// 版本化名键。
    pub key: String,
    /// 配置高（原样承载）。
    pub height: f32,
    /// 解析来源（`FUN_6f324ad0`）。
    pub resolved: VersionedNameSource,
    /// SetFont 步序（`FUN_6f09ce60`；失败落柄 0 仍通知——chain 定谳）。
    pub set_font: Vec<SetFontStep>,
}

/// 逐控件安装环（`FUN_6f2b52a0` 体序：逐文本帧解析名+SetFont；静态形=八站
/// ——e0294 勘正，e0275②「13 连站」读法作废）。
///
/// SetFont 的名实参＝**解析出的实名**（Miss 支＝键名原样、柄 0——解析失败的
/// 帧走 FDF 帧级同款父链回退）。
pub fn control_install_ring<'a>(
    descriptors: &[ControlFontDescriptor<'a>],
    registry: &VersionedNameRegistry,
) -> Vec<ControlFontInstall> {
    descriptors
        .iter()
        .map(|d| {
            let resolved = registry.resolve(d.key);
            let handle = match (&resolved, d.handle) {
                (_, Some(h)) => h,
                (VersionedNameSource::Miss, None) => FontHandle::INVALID,
                // 解析命中但调用方未供给柄——柄面未验（不猜），按无效承载。
                _ => FontHandle::INVALID,
            };
            let name = resolved.real_name().unwrap_or(d.key);
            let set_font = chain::set_font_plan(None, name, handle);
            ControlFontInstall {
                key: d.key.to_owned(),
                height: d.height,
                resolved,
                set_font,
            }
        })
        .collect()
}

// ─────────────────────────────────────────────────────────────────────────────
// 六、屏带预建（FUN_6f2e50d0）与名缓冲（FUN_6f2a1f40）
// ─────────────────────────────────────────────────────────────────────────────

/// 屏带预建体（`FUN_6f2e50d0`）。
pub const SCREENBAND_PREBUILD_FN: u32 = 0x6f2e_50d0;

/// 屏带字体全局槽（`DAT_6fbe55a0`；xref 5 站全落建/释——**零渲染读方**，
/// 副作用=惰性键缓存预热）。
pub const SCREENBAND_FONT_SLOT_ADDR: u32 = 0x6fbe_55a0;

/// 预建装载缩放（`FUN_6f17f870` 第三参 0.01f＝0x3c23d70a，汇编钉值）。
pub const SCREENBAND_PREBUILD_SCALE: f32 = 0.01;

/// Storm!Ordinal_509 比较 thunk（`FUN_6f120682`＝`JMP [0x6f94e6b4]`，IAT 零桥
/// 解析=Storm.dll#509；大小写不敏感比较）。
pub const STORM_COMPARE_509_THUNK_FN: u32 = 0x6f12_0682;

/// 屏带名缓冲填充体（`FUN_6f2a1f40`；CGlueMgr 构造尾前置）。
pub const SCREENBAND_NAME_BUFFER_FN: u32 = 0x6f2a_1f40;

/// `"ChatFont%u"` 格式串 VA（0x6f97b6d4，零桥钉值 `25 73 25 75`）。
pub const CHATFONT_KEY_FMT_VA: u32 = 0x6f97_b6d4;

/// `"ChatFont"` 键名池串 VA（0x6f97b4d4）。
pub const CHATFONT_KEY_POOL_VA: u32 = 0x6f97_b4d4;

/// `"FontHeights"` 键名池串 VA（0x6f97b4b8）。
pub const FONTHEIGHTS_KEY_POOL_VA: u32 = 0x6f97_b4b8;

/// 屏带名缓冲来源（`FUN_6f2a1f40` 两支）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScreenbandNameSource {
    /// 偏好 0x4e → `"ChatFont<序号>"` ini 键命中（ini 对象 0x6fb68fac 归档沿留④
    /// ——键值显式输入）。
    ChatFontIndexed { key: String, value: String },
    /// ini miss/偏好缺 → 回退 `FUN_6f324ad0("MasterFont",0)` 解析+Ordinal_501
    /// 拷入（**解析值原样**进缓冲；Miss＝空）。
    FallbackResolved { value: String },
}

/// 屏带名缓冲（事实②：`"%s%u"` 拼 `"ChatFont"+序号` → ini 读 → 失败回退）。
///
/// `chat_font_index`＝偏好 0x4e 读值（序号；None＝偏好缺省）；`ini_lookup`＝ini
/// 读面（归档沿留④，显式输入）。语料无 ChatFont 键——失败回退路径成立
/// （E-0275 适用范围注记）。
pub fn screenband_name_buffer(
    chat_font_index: Option<u32>,
    ini_lookup: impl Fn(&str) -> Option<String>,
    registry: &VersionedNameRegistry,
) -> ScreenbandNameSource {
    if let Some(idx) = chat_font_index {
        let key = format!("ChatFont{idx}");
        if let Some(value) = ini_lookup(&key) {
            return ScreenbandNameSource::ChatFontIndexed { key, value };
        }
    }
    let value = registry
        .resolve("MasterFont")
        .real_name()
        .unwrap_or_default()
        .to_owned();
    ScreenbandNameSource::FallbackResolved { value }
}

/// 屏带预建一步（`FUN_6f2e50d0` 体序）。
#[derive(Debug, Clone, PartialEq)]
pub enum ScreenbandPrebuildStep {
    /// 关旧槽（`DAT_6fbe55a0` 非零→`FUN_6f04f1a0` 释放+清零）。
    CloseOld,
    /// 解析 `"MasterFont"`（`FUN_6f324ad0(0x6f97756c,0)`）。
    ResolveMasterFont,
    /// Ordinal_509 比较（解析结果 vs 名缓冲；相同→**不建**）。
    CompareNameBuffer,
    /// 不同→`FUN_6f17f870(缓冲名,0,0.01f)` 建（**缓冲名**，非键名）。
    CreateFromBuffer { name: String },
    /// 存槽 `DAT_6fbe55a0`。
    Store,
}

/// 屏带预建体序（事实② 汇编逐句）。
///
/// `name_buffer`＝`FUN_6f2a1f40` 产物；`masterfont_resolved`＝`FUN_6f324ad0`
/// 解析结果。509 比较**相同**（=0）→ 不建不存（旧槽已关，槽清零）；**不同** →
/// 以缓冲名建 0.01f 后存槽。
pub fn screenband_prebuild(
    name_buffer: &str,
    masterfont_resolved: &str,
) -> Vec<ScreenbandPrebuildStep> {
    let mut out = vec![
        ScreenbandPrebuildStep::CloseOld,
        ScreenbandPrebuildStep::ResolveMasterFont,
        ScreenbandPrebuildStep::CompareNameBuffer,
    ];
    if !name_buffer.eq_ignore_ascii_case(masterfont_resolved) {
        out.push(ScreenbandPrebuildStep::CreateFromBuffer {
            name: name_buffer.to_owned(),
        });
        out.push(ScreenbandPrebuildStep::Store);
    }
    out
}

// ─────────────────────────────────────────────────────────────────────────────
// 七、运行期名钩负结论（事实③：DAT_6fbb9ca8 静态零安装方）
// ─────────────────────────────────────────────────────────────────────────────

/// 钩读位站数（36 站全落 FDF 装配带 0x6f090b..0x6f0967）。
pub const NAME_HOOK_READ_SITE_COUNT: usize = 36;

/// 钩写形扫描六形（绝对写三形+装地址三形；.text 初始化内存全零命中）。
pub const NAME_HOOK_WRITE_FORMS_SCANNED: [&str; 6] = [
    "89 0d disp32",
    "a3 disp32",
    "c7 05 disp32",
    "b8 MOV reg,imm32",
    "8d LEA",
    "68 PUSH imm32",
];

/// `DAT_6fbb9ca8` 钩在纯原版二进制静态面**无安装方**（E-0275 事实③ 旧结论常值保留以维持旧套件兼容）。
///
/// **MENU-EV9 勘误一承接（`docs/evidence/e0334.md` 增补 §C.1，旧证原文不动）**：
/// `DAT_6fbb9ca8`（`a8 9c bb 6f`）全镜像恰 36 处引用（E-0275③ 误搜 `fb` 字节漏检写站），
/// 唯一写站 `0x6f090bc0`（`mov [0x6fbb9ca8], ecx; ret`）由 `CGlueMgr` ctor `0x6f2a7951`
/// 静态安装 `FUN_6f2b7040`（skin 解析回调）；静态安装态定谳与三支纯核见
/// [`super::screen_root_chain::ERRATUM1_HOOK_STATICALLY_INSTALLED`] 与
/// [`super::screen_root_chain::callback_6f2b7040`]。
pub const NAME_HOOK_STATIC_INSTALLER_EXISTS: bool = false;

// ─────────────────────────────────────────────────────────────────────────────
// 八、基准语料语言与 Fonts\ 资源面（事实⑦）
// ─────────────────────────────────────────────────────────────────────────────

/// 基准语料 LANGID（`config.txt` `[Game] LANGID=0x00000804`＝zh-CN）。
pub const CORPUS_LANGID: u32 = 0x0804;

/// `config.txt` `[Battle.net] LANGID='zhCN'` 串值。
pub const CORPUS_BN_LANGID: &str = "zhCN";

/// 语料 `Fonts\` 覆盖序合成六文件（名, 字节长；patch 覆盖 DFHeiMd/dffn_b31 两件，
/// 余四件自 war3.mpq——E-0275 资源探针 §2）。
pub const CORPUS_FONTS_FILES: [(&str, u64); 6] = [
    ("Fonts\\DFHeiMd.ttf", 1_603_592),
    ("Fonts\\FRIZQT__.TTF", 62_316),
    ("Fonts\\NIM_____.ttf", 143_708),
    ("Fonts\\dffn_b31.ttf", 4_418_256),
    ("Fonts\\dfst-m3u.ttf", 6_221_576),
    ("Fonts\\tt5500m_.ttf", 5_034_348),
];

/// zh-CN 基准判定（事实⑦：LANGID∈CJK 集→locale 旗标 1；见 [`super::locale_flag`]）。
pub fn corpus_is_cjk() -> bool {
    super::locale_flag(CORPUS_LANGID)
}

/// 语料 `[Default]` 六键的共同映射值（`WAR3SKINS_DFST_PATH`）。
pub fn corpus_default_face() -> &'static str {
    WAR3SKINS_DFST_PATH
}

/// 引擎回退字体（FRIZQT——与 locale 无关的双槽装载，E-0096①）。
pub fn engine_fallback_face() -> &'static str {
    FRIZQT_TTF
}
