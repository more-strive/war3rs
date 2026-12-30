//! 字体装载序：Game.dll 字体子系统的可执行静态/半动态面（不开真窗口、不渲染）。
//!
//! 证据：E-0096（字体链终裁：war3skins 消费方全量普查恰 2、FRIZQT 回退链汇编全解、
//! locale 旗标=字形开关、名字→文件绑定缺位定案）、E-0077（war3skins/FRIZQT/gxu 三层
//! 结构、SIMPLEFONTSTRINGREGHASH/TSExplicitList\<SIMPLEFONT\> 注册表）、E-0040（语料侧
//! war3skins 字体映射行、字体档哈希候选锚）、E-0007（FrameDef.toc 装载互证）、
//! E-0128（字形栅格化消费链：GDI32 25/IMM32 9 全引用位归因——本文件下半段）、
//! E-0150（栅格化器本体：**静态链接 FreeType 2 定案**〔0x6f7c 带〕+face 装载链+
//! 字形缓存容器族+E-0096 绑定面候选收敛——修正 E-0128「自有引擎」表述为
//! gxu 胶接层+FT2 本体——文件末段）。
//!
//! E-0096 §4 终裁（本模块所有函数的对合基准）：
//! 1. `FRIZQT__.TTF` = 引擎硬编码回退字体：引擎初始化 FUN_6f175e20 双槽 + CScreenFrame
//!    链 FUN_6f0ca1d0 两处**无条件**装载，与 locale 无关（locale 旗标只切字形处理，
//!    不切字体文件）。
//! 2. FDF Font 属性按名解析：名字+旗标+字号 fraction → 缓存键 `"%s-%d-%f"` →
//!    FUN_6f0cebd0 创建（键式＝RENDER-EV-99 事实④，见 [`cache_key`]）。
//! 3. war3skins.txt 全局字体映射行（`MasterFont=Fonts\dfst-m3u.ttf` 等）在 Game.dll
//!    静态面内**无消费者**——名字→dfst 文件绑定不在 Game.dll 静态可达面（E-0096
//!    未决①：候选=字体名注册表填充侧 / OS fonts 目录回退链 / 模块外）。
//!
//! 未取证面不实现（不猜）：注册表填充侧（E-0096 未决③：6f0c8460 仅 2 自域调用址、
//! 6f0c5c50 零 xref）、注册表插入/查找函数体（E-0077 未决④）、FUN_6f0cebd0 体内部、
//! FUN_6f153fc0（GetWindowsDirectoryA 加 `fonts\` 前缀）消费方。
//! ~~`"%s-%d-%f"` 中 `%d` 实参来源（E-0096 未决②）~~ **RENDER-EV-99 事实④收口**
//! （`docs/evidence/e0223.md` 增补节）：`FUN_6f17f870`＝三参 thiscall（ECX=名／
//! EDX=旗标／栈首参=字号 float，`ret 4`）——键 `%d`＝EDX 旗标原值、`%f`＝栈字号
//! ÷0.6f 钳 ≤1.0（见 [`key_size_field`]）。
//!
//! **E-0236 收口（2026-11-16）**：「名字→文件绑定缺位」不再按缺位处理——绑定模板
//! `0x6f95193c="%s"`（read_bytes 钉值）定谳为**字体名原样拷贝**（无 dfst/war3skins
//! 映射参与），注册表填充侧定谳为**惰性自域插入**（`FUN_6f17f870` miss 自插）。
//! 故 [`BindingOrigin::ExternalFill`] 降级为历史假想态承载，真实绑定语义在
//! [`chain::font_file_for_name`]（恒等）与 [`chain::FontCacheRegistry`]（惰性缓存）。
//! 沿留=face 装载带内层名字→数据获取（E-0236 未决①）。

/// 引擎硬编码回退字体文件名（E-0096 终裁①；串 `FRIZQT__.TTF`@0x6f95d410，E-0040/E-0096）。
///
/// 立即数引用全量恰 2 处：0x6f0ca25e（FUN_6f0ca1d0，CScreenFrame 链）+
/// 0x6f175ebc（FUN_6f175e20，引擎初始化）——两处无条件装载（E-0096 A2）。
// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::font::* 经 re-export 路径零变） =====
pub mod gdi_consumers;
pub mod markup;

pub use gdi_consumers::*;
pub use markup::*;

// ===== E-0236 消费段（2026-11-16 P0 FDF/字体/文本布局刀；无门） =====
// 三子模块逐面消费 `docs/evidence/e0236.md` 五面定谳（本窗零新取证）：
// - [`chain`]：名字→文件绑定 `"%s"` 原样拷贝（E-0096① 收口）/ 惰性名键注册表 /
//   名源三通道 / 句柄 0 的父链与默认档回退 / SetFont 写 `+0x30` + 通知槽三件套。
// - [`textblock`]：TEXTBLOCK ctx 字段面 / 行高源二选一（FIXEDSIZE∧¬斜体）/
//   对齐解码与编码互逆 / 内嵌 ctx 链 LRU / 矩形第三分量门。
// - [`metrics`]：CGxFont 请求高→像素高→ascender 像素（半元取整）/ em 比 /
//   OUTLINE 面。
pub mod chain;
pub mod ellipsis;
pub mod metrics;
pub mod textblock;

pub use chain::*;
pub use metrics::*;
pub use textblock::*;

// ===== E-0275 消费段（2026-11-18 菜单字体消费刀；无门） =====
// 两子模块逐面消费 `docs/evidence/e0275.md`（本窗零新取证）：
// - [`face_load`]：face 装载带内层（E-0236 未决① 收口：Storm!279 按名原样开档+
//   FT2 New_Memory_Face+'unic'+HFACE 池+同名注册）/ 版本化名注册表
//   （FUN_6f324ad0）与 war3skins `[Default]` 语料表 / 名→实文件双真路
//   （glue 带解析 vs FDF 帧级恒等 miss→父链）/ 逐控件安装环+屏带预建 /
//   名钩负结论 / zh-CN 基准与 Fonts\ 六文件。
// - [`statecolor`]：APPLY 四色写方（`&2` 主色支勘误落码）+ 槽66 三态挑选+灰化+
//   帧 alpha 字节（SetAlpha FUN_6f09ca50）。
pub mod face_load;
pub mod statecolor;

// ===== E-0334 增补（MENU-EV9）消费段（2026-12-08 MENU-FONT-W 纯消费写码窗；无门） =====
// - [`misc_ui`]：`UI\MiscUI.txt`（槽 0xd）配置解析＋`FUN_6f2a1f40` 聊天字体纯核＋屏 11 / HUD 双域划界；
// - [`screen_root_chain`]：`StandardFrameTemplate` 屏根继承链＋`EditTextHeight` 压倒门＋
//   两记核心勘误（对 E-0275③ `DAT_6fbb9ca8 = FUN_6f2b7040` 与对 E-0096② `FUN_6f0280e0`
//   `[Misc] FontTexture` 覆写全局槽 0/1 为 `Fonts\dfst-m3u.ttf`）＋43 站 / 28 宿主普查与无名建帧分流。
pub mod misc_ui;
pub mod screen_root_chain;

pub use face_load::*;
pub use statecolor::*;

pub const FRIZQT_TTF: &str = "FRIZQT__.TTF";

/// `FRIZQT__.TTF` 串 VA（E-0096 事实②；E-0040 静态锚）。
pub const FRIZQT_TTF_VA: u32 = 0x6f95_d410;

/// FRIZQT 立即数引用两址（E-0096 A2 逐址断言：0x6f0ca25e / 0x6f175ebc）。
pub const FRIZQT_REF_SITES: [u32; 2] = [0x6f0c_a25e, 0x6f17_5ebc];

/// war3skins 全局字体映射行指向的字体文件路径（E-0040：六键同指；仅配置原值登记）。
///
/// **不构成绑定**：E-0096 终裁③——该映射行在 Game.dll 静态面内无消费者，
/// 名字→本文件的绑定不在静态可达面（未决①）。本常量不得据此构造任何绑定。
pub const WAR3SKINS_DFST_PATH: &str = "Fonts\\dfst-m3u.ttf";

/// war3skins.txt 档内路径（0x6f951c70 串，E-0096 事实④）。
pub const WAR3SKINS_TXT_PATH: &str = "UI\\war3skins.txt";

/// `UI\war3skins.txt` 串 VA（E-0096 事实④）。
pub const WAR3SKINS_TXT_VA: u32 = 0x6f95_1c70;

/// war3skins.txt 消费方全量恰 2（E-0096 A1：.text 立即数字节普查；
/// Ghidra xrefs 工具漏报 `MOV ECX, imm32` 形引用——字节扫描为权威 census）。
pub const WAR3SKINS_CONSUMER_COUNT: usize = 2;

/// FUN_6f32a2b0 = war3skins [Skins] 节装载器（E-0096 事实④）：
/// FUN_6f18afa0("Skins") 计数 → FUN_6f18afb0 逐条读名 → Ordinal_590 哈希 →
/// FUN_6f32d790 表 → stpl.h intern → FUN_6f18af20 回调注册。
pub const SKINS_SECTION_LOADER_FN: u32 = 0x6f32_a2b0;

/// FUN_6f322220 = CSkinManager.cpp:0x51 皮肤注册回调（node+0x18=名、node+0x1c=路径双 intern）。
pub const SKIN_MANAGER_CALLBACK_FN: u32 = 0x6f32_2220;

/// [Skins] 节恒注册的皮肤名（E-0096 事实④）。
pub const SKINS_SECTION_DEFAULT: &str = "Default";

/// FUN_6f6d8a10 = 技能名/皮肤贴图重映射表（26.8KB/27.7KB 伪码，非字体消费）。
pub const SKILL_REMAP_FN: u32 = 0x6f6d_8a10;

/// war3skins 全局字体映射六键（E-0040 逐行记录：均指 [`WAR3SKINS_DFST_PATH`]）。
///
/// E-0096 终裁③：六键的映射行在 Game.dll 静态面内**无消费者**（消费方全量恰 2
/// 均已读且不读字体条目 + getter 三件 64 调用址普查无字体键读形 + dfst 串 0 命中）。
pub const WAR3SKINS_FONT_KEYS: [&str; 6] = [
    "MasterFont",
    "MessageFont",
    "ChatFont",
    "EscMenuTextFont",
    "InfoPanelTextFont",
    "TextTagFont",
];

/// war3skins 全局字体映射行的消费者清单——**恒空**。
///
/// 这是 E-0096 终裁③的忠实表达：排除链（消费方全量恰 2 已读 + getter 三件普查 +
/// dfst 零命中）定案映射行无消费者。本函数返回空切片不是占位，是定案本身；
/// 除非未来取证推翻（须走「查库→投 job→登记」循环），不得返回任何消费点。
pub fn war3skins_font_line_consumers() -> &'static [(u32, &'static str)] {
    &[]
}

/// war3skins 消费点全量（E-0096 事实④；两消费方均不读字体映射行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum War3skinsConsumer {
    /// FUN_6f32a2b0：[Skins] 节装载器 → CSkinManager（皮肤名+路径，恒注册 Default）。
    SkinsSectionLoader,
    /// FUN_6f6d8a10：技能名/皮肤贴图重映射（非字体消费）。
    SkillSkinRemap,
}

/// war3skins 消费点清单（与 [`WAR3SKINS_CONSUMER_COUNT`] 对合）。
pub const WAR3SKINS_CONSUMERS: [War3skinsConsumer; WAR3SKINS_CONSUMER_COUNT] = [
    War3skinsConsumer::SkinsSectionLoader,
    War3skinsConsumer::SkillSkinRemap,
];

/// war3skins.txt 的 Misc 节名（0x6f951b14 串，E-0096 事实③）。
pub const MISC_SECTION: &str = "Misc";

/// `FontTexture` 键（0x6f951c8c 串，E-0096 事实③；立即数引用恰 1 处=FUN_6f0280e0，A3）。
pub const FONT_TEXTURE_KEY: &str = "FontTexture";

/// FUN_6f02a420 = FontTexture 键读取器（读入 0x104 缓冲，E-0096 事实③）。
///
/// 注意：E-0096 内容清单未给出该 INI 读取的句柄归属（war3skins.txt 抑或
/// config.txt）——本常量只登记「FUN_6f0280e0 内读 Misc/FontTexture」这一步，
/// 不判文件来源（见 e0105.md 未决④）。
pub const FONT_TEXTURE_READER_FN: u32 = 0x6f02_a420;

/// 字体文件名缓冲长度（FUN_6f153e10 格式化目标缓冲 0x104 字节，E-0096 事实②）。
pub const FONT_NAME_BUF: usize = 0x104;

/// config.txt 档内路径（0x6f951c2c 串；E-0096 勘误：LANGID 读自 config.txt，
/// 非 UI\war3skins.txt——E-0077 ①②的 FileCache 开档归属已勘正）。
pub const CONFIG_TXT_PATH: &str = "config.txt";

/// LANGID 键名（0x6f951c38 串，FUN_6f18aff0 读键，E-0096 事实②）。
pub const LANGID_KEY: &str = "LANGID";

/// LANGID 读取的 INI 节/默认参（0x6f951c40 串 "Game"，E-0096 事实②）。
pub const LANGID_SECTION: &str = "Game";

/// LANGID → 旗标 1 的全集（FUN_6f175e20 汇编分支，E-0096 C4）：
/// 0x404 zh-TW、0x411 ja、0x412 ko、0x41e th、0x804 zh-CN。
pub const LANGID_FLAG_SET: [u32; 5] = [0x404, 0x411, 0x412, 0x41e, 0x804];

/// locale 旗标全局地址 `DAT_6fbbd35c`（写者 FUN_6f0da200 单指令全局写入；
/// E-0096 事实①——E-0077 猜测的「war3skins 字体节→注册表写入侧」证伪）。
pub const LOCALE_FLAG_ADDR: u32 = 0x6fbb_d35c;

/// locale 旗标的读者址（E-0096 C14：读者恰 7 处=下列 6 处读者+写者，
/// 全落 gxu 字形层——字形处理开关，非字体文件切换）。
pub const LOCALE_FLAG_GLYPH_READER_ADDRS: [u32; 6] = [
    0x6f0d_77ae,
    0x6f0d_ad74,
    0x6f0d_b700,
    0x6f0d_b77c,
    0x6f0d_b812,
    0x6f0d_ba6d,
];

/// locale 旗标写入函数 FUN_6f0da200（E-0096 事实①：单指令 `DAT_6fbbd35c = in_ECX`）。
pub const LOCALE_FLAG_WRITER_FN: u32 = 0x6f0d_a200;

/// LANGID → locale 旗标（E-0096 C4 汇编分支的产品化）。
///
/// 返回 `true` 表示旗标 1（存入 [`LOCALE_FLAG_ADDR`]）。语义边界（E-0096 终裁①）：
/// 该旗标是 **CJK/泰字形处理开关**（读者全落 gxu 字形层），**不参与字体文件选择**——
/// FRIZQT 双槽装载与旗标值无关。
pub fn locale_flag(langid: u32) -> bool {
    LANGID_FLAG_SET.contains(&langid)
}

/// 回退槽初始化函数 FUN_6f175e20（E-0096 事实②汇编全解：
/// `CALL 6f0cf220 → 6f18ae80 → 6f18b1d0(config.txt) → 6f18aff0(LANGID, Game)`
/// → 旗标分支 → `6f153e10("FRIZQT__.TTF")` → `6f175f20(0)`、`6f175f20(1)`）。
pub const SLOT_INIT_FN: u32 = 0x6f17_5e20;

/// 回退槽装载真体 FUN_6f175f20（E-0096 工具面发现：Ghidra thunk 标签撞名
/// 6f175da0 掩盖的真实被调——调用链定案以汇编 CALL 目标为准）。
///
/// 体语义（E-0096 事实②）：`DAT_6fbe3b74[slot]` 关旧（FUN_6f04f1a0）→
/// FUN_6f78a310 ×0.6 缩放 → FUN_6f17f870 创建 → 存槽。
///
/// **MENU-EV9 勘误二承接（`docs/evidence/e0334.md` 增补 §C.2，旧证原文不动）**：
/// `FUN_6f175f20` 全镜像恰 4 站＝`FUN_6f175e20` 初装 `FRIZQT` 0/1 两站（`0x6f175ecd`/`0x6f175edd`）
/// 后，被 `FUN_6f0280e0` 读 `UI\MiscUI.txt [Misc] FontTexture` 经两站（`0x6f028361`/`0x6f028371`）
/// 覆写槽 0/1 为 `Fonts\dfst-m3u.ttf @ 0.012f`；覆写状态机见
/// [`screen_root_chain::DefaultFontSlotsState`]。
pub const SLOT_LOAD_FN: u32 = 0x6f17_5f20;

/// 回退槽表 `DAT_6fbe3b74`（FUN_6f175f20 关旧/存槽地址，E-0096 事实②）。
pub const SLOT_TABLE_ADDR: u32 = 0x6fbe_3b74;

/// 回退槽数：FUN_6f175e20 对 FUN_6f175f20 的两次调用 ECX=0/1，
/// **无条件**（与 locale 无关，E-0096 终裁①）。
pub const SLOT_COUNT: usize = 2;

/// 槽装载缩放系数（FUN_6f78a310 ×0.6，E-0096 事实②）。
pub const SLOT_SCALE_FACTOR: f32 = 0.6;

/// 默认缩放表地址 0x6f96439c（E-0096 事实②：前 4 float 见 [`DEFAULT_SCALE_TABLE`]）。
pub const DEFAULT_SCALE_TABLE_ADDR: u32 = 0x6f96_439c;

/// 默认缩放表前 4 float（E-0096 事实②表读值；末两项语义未取证，只登记表值）。
pub const DEFAULT_SCALE_TABLE: [f32; 4] = [0.02, 0.02, f32::INFINITY, core::f32::consts::PI];

/// 槽装载有效缩放 = 0.02 × 0.6（E-0096 事实②/B3：与语料 Font 缩放域 0.008..0.024
/// 同域互证——0.012 落在区间内，不在语料观测八值集内，见 [`FDF_FONT_SCALES`]）。
pub const SLOT_EFFECTIVE_SCALE: f32 = 0.012;

/// 一次回退槽装载步骤（E-0096 终裁①的可执行面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FallbackSlotLoad {
    /// 槽序（0/1，即 FUN_6f175e20 传给 FUN_6f175f20 的 ECX 值）。
    pub slot: usize,
    /// 装载的字体文件名（恒 [`FRIZQT_TTF`]——硬编码回退，非注册表解析结果）。
    pub file: &'static str,
    /// 有效缩放（恒 [`SLOT_EFFECTIVE_SCALE`]）。
    pub scale: f32,
    /// 本槽装载是否无条件（E-0096 终裁①：恒 `true`——双槽装载与 locale 旗标无关）。
    pub unconditional: bool,
}

/// FRIZQT 回退双槽装载序（E-0096 终裁①的可执行查询）。
///
/// `flag` 参数只表明调用点所持 locale 旗标值（进 FUN_6f0cebd0 创建实参，
/// 见 [`creation_chain`]），**不改变装载序**：两态输出逐字段相等——
/// 这是「与 locale 无关」终裁的可执行表达。
pub fn fallback_slot_loads(_flag: bool) -> [FallbackSlotLoad; SLOT_COUNT] {
    [
        FallbackSlotLoad {
            slot: 0,
            file: FRIZQT_TTF,
            scale: SLOT_EFFECTIVE_SCALE,
            unconditional: true,
        },
        FallbackSlotLoad {
            slot: 1,
            file: FRIZQT_TTF,
            scale: SLOT_EFFECTIVE_SCALE,
            unconditional: true,
        },
    ]
}

/// CScreenFrame 链字体初始化函数 FUN_6f0ca1d0（E-0077 事实④/E-0096 终裁①第二硬编码点：
/// FRIZQT 串@0x6f0ca25e；FUN_6f0a7ef0(500) 引用计数字体对象→this+0x168；
/// FUN_6f0bd750(this+0xb4,1) 装配（E-0070 同族）；FUN_6f153e10(0x104) 文件名格式化）。
pub const CSCREENFRAME_FONT_INIT_FN: u32 = 0x6f0c_a1d0;

/// CScreenFrame 链引用计数字体对象初值（FUN_6f0a7ef0 实参 500，E-0077 事实④）。
pub const CSCREENFRAME_REF_COUNT: u32 = 500;

/// FUN_6f09ce60 第二实参 `0x3c75c28f`（CScreenFrame 链尾调；语义 E-0077 未决⑤——
/// 只登记常量，不解释）。
pub const CSCREENFRAME_UNKNOWN_ARG: u32 = 0x3c75_c28f;

/// 缓存键格式串（FUN_6f17f870 → Ordinal_578 `"%s-%d-%f"`，E-0096 事实②/C12）。
pub const CACHE_KEY_FORMAT: &str = "%s-%d-%f";

/// 缓存键格式串 VA（0x6f9645fc；RENDER-EV-99 事实④ raw asm `PUSH 0x6f9645fc`）。
pub const CACHE_KEY_FORMAT_VA: u32 = 0x6f96_45fc;

/// 缓存键字体创建函数 FUN_6f17f870（E-0096 事实②/C12；**ABI＝RENDER-EV-99 事实④
/// 定谳**：三参 thiscall——`ECX`＝字体名、`EDX`＝旗标、栈首参＝字号 float，
/// `ret 4`。序（raw asm ev99-b[2]）：字号÷0.6f（[`FN_KEY_SIZE_DIV_06`]）→
/// comiss/ja 钳 ≤1.0f（[`KEY_SIZE_CLAMP_ADDR`]）→ `cvtps2pd` 进键 `%f`；
/// `EDX` 原值进键 `%d`；查 [`FONT_CACHE_REGISTRY_ADDR`]（FUN_6f17f2d0）→miss：
/// Ordinal_590 哈希 thunk→FUN_6f17eee0 插节点（node+8=哈希/node+0x1c=intern）→
/// 旗标映射 `{bit0→1, bit1→2, 高位丢}` 后 FUN_6f0cebd0(变换字号, 映射旗标) 创建→
/// 失败 FUN_6f17fe40 摘节点返 0／成功 FUN_6f04f1c0(node, "HTEXTFONT") 安装。
pub const CACHE_KEY_CREATE_FN: u32 = 0x6f17_f870;

/// 字号 ÷ 0.6f 体（`FUN_6f78a260`＝`fld [ebp+8]; fdiv [0x6f97b498]; ret 4`；
/// RENDER-EV-99 事实④——键 `%f` 段与创建实参共用的字号变换）。
pub const FN_KEY_SIZE_DIV_06: u32 = 0x6f78_a260;

/// 邻体 `FUN_6f78a270`＝÷ 0.8f（除数 `[0x6f97b49c]`；RENDER-EV-99 事实④ 同编译
/// 单元，消费面未定位仅锚登记）。
pub const FN_KEY_SIZE_DIV_08: u32 = 0x6f78_a270;

/// 键字号除数（0.6f＝[`KEY_SIZE_DIVISOR_ADDR`] 位型 0x3f19999a；本窗 PE 直读复钉）。
pub const KEY_SIZE_DIVISOR: f32 = 0.6;

/// 键字号除数常量 VA（0x6f97b498）。
pub const KEY_SIZE_DIVISOR_ADDR: u32 = 0x6f97_b498;

/// 键字号钳制上限常量 VA（0x6f950d8c＝1.0f；comiss/ja 钳——RENDER-EV-99 事实④）。
pub const KEY_SIZE_CLAMP_ADDR: u32 = 0x6f95_0d8c;

/// 键字号钳制上限（1.0f；NaN 经 comiss 无序→JA 不跳→同钳 1.0）。
pub const KEY_SIZE_CLAMP_MAX: f32 = 1.0;

/// 字体缓存注册表全局（`0x6fbe3d44`；查 FUN_6f17f2d0／插 FUN_6f17eee0／摘
/// FUN_6f17fe40／失败尾 `call [EAX]` vcall——RENDER-EV-99 事实④ raw asm）。
pub const FONT_CACHE_REGISTRY_ADDR: u32 = 0x6fbe_3d44;

/// HTEXTFONT TRef tag 串 VA（0x6f964608；成功 `FUN_6f04f1c0(node, tag)`）。
pub const HTEXTFONT_TAG_VA: u32 = 0x6f96_4608;

/// FUN_6f0cebd0 = 字体创建底层（消费缩放+locale 旗标；体内部未取证——E-0096 未决②，
/// 名字→文件消费方式在此函数内如何发生不在案）。
pub const FONT_CREATE_FN: u32 = 0x6f0c_ebd0;

/// 创建链步骤（RENDER-EV-99 事实④ raw 线性站序；E-0096 事实② FUN_6f17f870 逐段；
/// 地址为各段函数/表址。旧序 `[CacheKey, Hash, TableLookup, …]` 按 raw 翻正——
/// FUN_6f17f2d0 查在前（内部 Ordinal_590 哈希+Ordinal_508 串比），miss 侧哈希
/// thunk 0x6f120694 二次求值后插节点）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreationStep {
    /// Ordinal_578 sprintf 族格式化缓存键（[`CACHE_KEY_FORMAT`]）。
    CacheKey,
    /// FUN_6f17f2d0 注册表查（内部 Ordinal_590 哈希＋Ordinal_508 串比；命中→
    /// FUN_6f04f1c0 取引用返柄）。
    TableLookup,
    /// miss 侧 Ordinal_590 哈希 thunk（FUN_6f120694）二次求值＋FUN_6f17eee0 插
    /// 节点（node+8=哈希；算法未转录——E-0077 未决④同族，只登记序号事实）。
    Hash,
    /// stpl.h intern（Storm 串池，FUN_6f120688→node+0x1c；E-0096 与 E-0058/E-0026
    /// 互证）。
    Intern,
    /// FUN_6f0cebd0(变换字号, 映射旗标) 创建——locale 旗标在此进入，字体文件选择
    /// 不在此判。
    Create,
    /// 成功 FUN_6f04f1c0(node,"HTEXTFONT") TRef 安装／失败支 FUN_6f17fe40 摘节点
    /// ＋注册表 vcall 返 0。
    Install,
}

/// EDX 位映射（RENDER-EV-99 事实④ raw：`TEST BL,1→CMOVNZ 1`／`TEST BL,2→OR 2`／
/// 其余位丢＝`flag & 3`）——FUN_6f0cebd0 的旗标实参。
pub fn create_flag_map(flag: i32) -> u32 {
    (flag as u32) & 3
}

/// 键 `%f` 段／创建字号变换（RENDER-EV-99 事实④）：
/// `min(f32(size_fraction ÷ 0.6f), 1.0)`。
///
/// 除法在 x87 扩展精度完成、`FSTP m32` 单次舍入——本模型以 f64 中间精度逼近
/// （`render::selection_circle::radius` 同先例）；`0.6f32 as f64`＝常量
/// [`KEY_SIZE_DIVISOR_ADDR`] 位型 0x3f19999a 的精确 f64 值。钳分支按 raw
/// `COMISS 1.0,v; JA keep`（v<1.0 保 v，否则 1.0；NaN 无序不跳→1.0）。
pub fn key_size_field(size_fraction: f32) -> f32 {
    let v = ((size_fraction as f64) / (KEY_SIZE_DIVISOR as f64)) as f32;
    if v < KEY_SIZE_CLAMP_MAX {
        v
    } else {
        KEY_SIZE_CLAMP_MAX
    }
}

/// 一次缓存键字体创建链的可执行记录（RENDER-EV-99 事实④ ABI 的产品化；
/// E-0096 事实② 链面维持）。
#[derive(Debug, Clone, PartialEq)]
pub struct CreationChain {
    /// `%s` 源：FDF 按名解析为字体名（终裁②）、回退槽装载为格式化后的
    /// [`FRIZQT_TTF`] 文件名（事实② FUN_6f175f20 → FUN_6f17f870）。
    pub source: String,
    /// [`CACHE_KEY_FORMAT`] 格式化结果（`%d`＝[`creation_chain`] 的 `flag` 原值、
    /// `%f`＝[`key_size_field`] 产物；`%f` 取 C printf 6 位小数语义）。
    pub key: String,
    /// FUN_6f0cebd0 字号实参＝[`key_size_field`] 变换后值（回退链 0.012→0.02＝
    /// [`DEFAULT_SCALE_TABLE`][0]；RENDER-EV-99 事实④ raw `FSTP [EBP+8]`＋钳）。
    pub scale: f32,
    /// FUN_6f0cebd0 旗标实参＝EDX 位映射（[`create_flag_map`]＝`flag & 3`）。
    /// E-0096 终裁①「旗标不切文件」维持；旧 bool locale 旗标＝本域 bit0 读法。
    pub create_flags: u32,
    /// 链步骤全序（见 [`CreationStep`]）。
    pub steps: [CreationStep; 6],
}

/// 一次创建链记录（RENDER-EV-99 事实④ 三参 thiscall ABI 的可执行面；E-0096
/// 事实②/C12 链序）。
///
/// `flag` 为 `FUN_6f17f870` 的 `EDX` 原值（键 `%d` 段原样透传）；`size_fraction`
/// 为栈首参字号 fraction（键 `%f` 段与创建实参经 [`key_size_field`] 变换）。
pub fn creation_chain(name: &str, flag: i32, size_fraction: f32) -> CreationChain {
    CreationChain {
        source: name.to_string(),
        key: cache_key(name, flag, size_fraction),
        scale: key_size_field(size_fraction),
        create_flags: create_flag_map(flag),
        steps: [
            CreationStep::CacheKey,
            CreationStep::TableLookup,
            CreationStep::Hash,
            CreationStep::Intern,
            CreationStep::Create,
            CreationStep::Install,
        ],
    }
}

/// 按缓存键格式串拼装键（`"%s-%d-%f"` 的 C printf 语义产品化：`%f` 默认 6 位小数）。
///
/// RENDER-EV-99 事实④ 语义：`flag`＝`FUN_6f17f870` 的 `EDX`（键 `%d` 段**原样**，
/// 位映射只作用于创建实参）；`size_fraction`＝栈首参字号 fraction，`%f` 段经
/// [`key_size_field`]（÷0.6f 钳 ≤1.0）变换。E-0096 未决②「`%d` 来源未取证」收口。
pub fn cache_key(name: &str, flag: i32, size_fraction: f32) -> String {
    format!("{}-{}-{:.6}", name, flag, key_size_field(size_fraction))
}

/// SIMPLEFONTSTRINGREGHASH 具名池节点符号名
/// `s___AUSIMPLEFONTSTRINGREGHASH___6fb7d938`（E-0077 事实③）。
pub const SIMPLEFONTSTRINGREGHASH_SYM: &str = "s___AUSIMPLEFONTSTRINGREGHASH___6fb7d938";

/// SIMPLEFONTSTRINGREGHASH 符号 VA（E-0077 事实③）。
pub const SIMPLEFONTSTRINGREGHASH_SYM_VA: u32 = 0x6fb7_d938;

/// SIMPLEFONTSTRINGREGHASH 释放面 FUN_6f0c5c50（E-0077 事实③；E-0096 未决③：零 xref
/// ——填充侧未定位，这是绑定缺位定案的组成部分）。
pub const REGHASH_RELEASE_FN: u32 = 0x6f0c_5c50;

/// TSExplicitList\<SIMPLEFONT\> 具名锚符号名 `s___AV__TSExplicitList_USIMPLEFONT_6fb7da18`
/// （E-0077 事实③）。
pub const TSEXPLICITLIST_SIMPLEFONT_SYM: &str = "s___AV__TSExplicitList_USIMPLEFONT_6fb7da18";

/// TSExplicitList\<SIMPLEFONT\> 符号 VA（E-0077 事实③）。
pub const TSEXPLICITLIST_SIMPLEFONT_SYM_VA: u32 = 0x6fb7_da18;

/// TSExplicitList\<SIMPLEFONT\> 槽数组扩缩函数 FUN_6f0c8460（E-0077 事实③；
/// E-0096 未决③：仅 2 调用址 [`TSEXPLICITLIST_RESIZE_CALL_SITES`] 自域）。
pub const TSEXPLICITLIST_RESIZE_FN: u32 = 0x6f0c_8460;

/// FUN_6f0c8460 的全部已知调用址（E-0096 未决③：0x6f0c88a9/0x6f0c8b5d，自域）。
pub const TSEXPLICITLIST_RESIZE_CALL_SITES: [u32; 2] = [0x6f0c_88a9, 0x6f0c_8b5d];

/// TSExplicitList\<SIMPLEFONT\> 节点步长：Ordinal_405 realloc 的 0xC 字节三字组
/// （E-0077 事实③）。节点三字各自的语义未取证（E-0077 未决④）。
pub const SIMPLEFONT_NODE_STRIDE: usize = 0xC;

/// 名字→文件绑定的来源（E-0096 终裁③ 的历史承载面；E-0236① 已给出机制）。
///
/// 单变体：绑定只能来自显式外部填充。Game.dll 静态面内不存在名字→dfst 文件的
/// 绑定机制（排除链见 [`war3skins_font_line_consumers`] 文档）。**E-0236① 定谳**：
/// 真实机制是模板 `"%s"` 原样拷贝（名字即文件名，无映射表）——本枚举不再代表
/// 引擎行为，只保留为「假如存在绑定表」的假想态；真实绑定见
/// [`chain::font_file_for_name`]。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingOrigin {
    /// 外部填充（历史假想态承载；E-0236① 后引擎侧真实语义=恒等绑定）。
    ExternalFill,
}

/// 一条名字→文件绑定（模型面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameBinding {
    /// 字体名（如 `MasterFont`；FDF Font 属性按名引用，E-0096 终裁②）。
    pub name: String,
    /// 绑定的字体文件路径（如 `Fonts\dfst-m3u.ttf`）。
    pub file: String,
    /// 绑定来源（恒 [`BindingOrigin::ExternalFill`]）。
    pub origin: BindingOrigin,
}

/// TSExplicitList\<SIMPLEFONT\> 一个槽：0xC 三字组（E-0077 事实③布局事实）。
///
/// 三字内容语义未取证（E-0077 未决④），模型只承载字组本身。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimpleFontSlot {
    /// 三字组原始承载（每字 32 位）。
    pub words: [u32; 3],
}

/// SIMPLEFONTSTRINGREGHASH + TSExplicitList\<SIMPLEFONT\> 注册表面（E-0077 事实③）。
///
/// 两张表在原版为运行时池，插入/查找函数体未取证（E-0077 未决④）——本面按
/// 「名字等价查询」建模，不宣称哈希序/intern 语义（大小写折叠行为未取证，
/// 故精确匹配；同 frametype 模块对 Ordinal_590 的处理惯例）。
///
/// **绑定语义（E-0096③ → E-0236① 收口）**：本注册表零绑定；`bind_external` 只给
/// 「存在绑定表」的假想态提供可测输入。引擎真实语义=名字原样当文件名
/// （[`chain::font_file_for_name`]），填充侧=惰性自域插入
/// （[`chain::FontCacheRegistry`]）——不再有「无从自动填充」的悬念。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SimpleFontRegistry {
    /// 名字→文件绑定集（外部填充；按名查询的数据面）。
    bindings: Vec<NameBinding>,
    /// TSExplicitList\<SIMPLEFONT\> 槽组（三字组；外部填充，语义未证）。
    slots: Vec<SimpleFontSlot>,
}

/// 按名查询结果（E-0096 终裁②③的可执行面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LookupOutcome {
    /// 注册表内无该名的绑定——E-0096 缺位定案的常态输出。
    Unbound,
    /// 命中一条**外部填充**的绑定（非已证引擎机制——来源见 [`BindingOrigin`]）。
    Bound { name: String, file: String },
}

impl SimpleFontRegistry {
    /// 空注册表：SIMPLEFONTSTRINGREGHASH 无独立填充方（E-0236① 定谳：解析器 miss
    /// 自域插入，见 [`chain::FontCacheRegistry`]），TSExplicitList 槽组仅自域扩缩
    /// （E-0096 未决③ 两调用址）——故初始态零绑定、零槽。
    pub fn new() -> Self {
        Self::default()
    }

    /// 显式外部填充一条名字→文件绑定（模型面唯一绑定入口）。
    ///
    /// **这不是引擎机制**（E-0236① 定谳：引擎侧绑定=名字原样当文件名，无绑定表
    /// ——见 [`chain::font_file_for_name`]）；本方法只给「绑定表存在」的假想态提供
    /// 可测输入，使装载序的查询侧可被执行验证。同名重填覆盖旧绑定。
    pub fn bind_external(&mut self, name: &str, file: &str) {
        let binding = NameBinding {
            name: name.to_string(),
            file: file.to_string(),
            origin: BindingOrigin::ExternalFill,
        };
        match self.bindings.iter().position(|b| b.name == name) {
            Some(i) => self.bindings[i] = binding,
            None => self.bindings.push(binding),
        }
    }

    /// 显式外部填充一个 TSExplicitList\<SIMPLEFONT\> 槽（三字组原样承载）。
    pub fn push_slot(&mut self, slot: SimpleFontSlot) {
        self.slots.push(slot);
    }

    /// TSExplicitList\<SIMPLEFONT\> 槽数。
    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    /// 按名精确查询绑定（名字等价；哈希/intern 语义未取证，不模拟）。
    pub fn lookup(&self, name: &str) -> LookupOutcome {
        match self.bindings.iter().find(|b| b.name == name) {
            Some(b) => LookupOutcome::Bound {
                name: b.name.clone(),
                file: b.file.clone(),
            },
            None => LookupOutcome::Unbound,
        }
    }

    /// 全部绑定（只读；供测试与对合）。
    pub fn bindings(&self) -> &[NameBinding] {
        &self.bindings
    }
}

/// Game.dll `.rdata` 在档的字体名串（E-0096 A6 逐址断言）。
///
/// glue 侧按名消费的常量侧锚（MasterFont 立即数引用 63 处全 glue 区=A4）。
pub const BINARY_FONT_NAME_STRINGS: [(&str, u32); 4] = [
    ("MasterFont", 0x6f97_756c),
    ("MessageFont", 0x6f98_c5b8),
    ("TextTagFont", 0x6f97_49e0),
    ("InfoPanelTextFont", 0x6f98_f2cc),
];

/// 仅配置侧存在、二进制 `.rdata` 无串的 war3skins 字体键（E-0096 A7：EscMenuTextFont
/// ——名字在运行时自 FDF/war3skins 文本进入字体管理器，无需引擎常量）。
pub const CONFIG_ONLY_FONT_KEYS: [&str; 1] = ["EscMenuTextFont"];

/// FDF Font/FrameFont 属性值全集（E-0096 B2：63 档语料全读，全按名引用、零文件路径形）。
pub const FDF_FONT_ATTR_VALUES: [&str; 3] = ["MasterFont", "EscMenuTextFont", "InfoPanelTextFont"];

/// 语料 Font/FrameFont 缩放观测八值集（E-0096 B3：值集本身；缩放域=区间
/// 0.008..0.024，回退链有效缩放 0.012 与该域同域互证、非本集元素）。
pub const FDF_FONT_SCALES: [f32; 8] = [0.008, 0.0085, 0.009, 0.01, 0.011, 0.013, 0.015, 0.024];

/// 引擎初始化配置装载器 FUN_6f0280e0（体 948B 完整 0x6f0280e0..0x6f028493，
/// E-0096 事实③/C6——E-0077「尾段 71 行截断」担忧解除）。
pub const ENGINE_INIT_FN: u32 = 0x6f02_80e0;

/// FUN_6f0280e0 体长 948 字节（E-0096 C6 procedure_info 在案）。
pub const ENGINE_INIT_BODY_LEN: u32 = 948;

/// 引擎初始化装载序步骤（E-0096 事实③内容清单的汇编逐址产品化；与字体面相关的
/// 全链 + 证伪尾段）。地址为串/表 VA 或函数 VA；`target` 为该步消费方函数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineInitStep {
    /// 本步骤涉及的串/表 VA（无串步骤为 0）。
    pub va: u32,
    /// 步骤描述。
    pub desc: &'static str,
    /// 消费方函数 VA（清单未给函数的步骤为 0）。
    pub target: u32,
    /// 尾段 SCREENCAP 槽标记（E-0096 事实③：尾段 3× 重复块与字体无关）。
    pub screencap_tail: bool,
}

/// FUN_6f0280e0 装载序全步（E-0096 事实③内容清单，汇编逐址序）。
///
/// 字体面要点：war3skins.txt 只进 [Skins] 装载器；`Misc`/`FontTexture` 键读取的
/// INI 句柄归属未取证（e0105.md 未决④），本表只登记步骤不判来源；尾段 SCREENCAP
/// 槽初始化入表正是「尾段与字体无关」定案的可执行表达。
pub const ENGINE_INIT_STEPS: [EngineInitStep; 8] = [
    EngineInitStep {
        va: 0x6f95_1c2c,
        desc: "config.txt LANGID -> FUN_6f1206a0",
        target: 0x6f12_06a0,
        screencap_tail: false,
    },
    EngineInitStep {
        va: 0x6f95_1bcc,
        desc:
            "DefaultZFog Color/Style/Start/End/Density 四浮点读（0x6f951bcc/bc4/bd8/be0/be4/bec）",
        target: 0,
        screencap_tail: false,
    },
    EngineInitStep {
        va: 0x6f95_1bf8,
        desc: "FramedefErrors.log（Ordinal_542，表 0x6f951bf8）",
        target: 0,
        screencap_tail: false,
    },
    EngineInitStep {
        va: 0x6f95_1c54,
        desc: "UI\\FrameDef\\FrameDef.toc -> FUN_6f090b70（E-0007 装载链互证）",
        target: 0x6f09_0b70,
        screencap_tail: false,
    },
    EngineInitStep {
        va: 0x6f95_1c70,
        desc: "UI\\war3skins.txt -> FUN_6f32a2b0（[Skins] 节装载器，非字体行）",
        target: SKINS_SECTION_LOADER_FN,
        screencap_tail: false,
    },
    EngineInitStep {
        va: 0x6f95_1c8c,
        desc: "节 Misc 键 FontTexture -> FUN_6f02a420 读入 0x104 缓冲（句柄归属未决）",
        target: FONT_TEXTURE_READER_FN,
        screencap_tail: false,
    },
    EngineInitStep {
        va: 0,
        desc: "SCREENCAP 槽初始化 ×3（s_Screen_Captured 表 + FUN_6f175da0 族）——尾段与字体无关",
        target: 0x6f17_5da0,
        screencap_tail: true,
    },
    EngineInitStep {
        va: 0,
        desc: "收尾族",
        target: 0,
        screencap_tail: false,
    },
];

// ============================================================================
// E-0150 栅格化器本体（追加段，2026-11-11 零桥写码刀）
//
// 定案（docs/evidence/e0150.md 事实①，六条互锁）：**栅格化器=静态链接 FreeType 2**
// （0x6f7c 带≈FT2 库代码）；gxu 层（IGxuFontGlyph/GxuFontUtil）=胶接层——上一段
// E-0128 的「自有引擎」表述据此修正（FT2 内部按第三方库不逐体还原，调用面语义
// 以 FT2 公开 API 为准）。face=内存 FT_Face（"HFACE" 池对象），装载/查/插走全局
// stpl 哈希注册表；字形缓存=GLYPHBITMAPDATA 池节点×4 桶 LRU×天际线 atlas。
// ============================================================================

/// `FT_ENCODING_UNICODE` = `FT_MAKE_TAG('u','n','i','c')`——face 装载体内
/// `MOV EDX, 0x756e6963` 的立即数（FreeType 身份第一锚，e150f 汇编）。
pub const FT_ENCODING_UNICODE: u32 = 0x756E_6963;
/// 立即数位点（[`FACE_LOAD_FN`] 体内 `BA 63 69 6E 75`）。
pub const FT_UNICODE_IMM_SITE: u32 = 0x6F0E_1C59;

/// FreeType 服务串四锚：(服务名, .rdata 串 VA, 0x6f7c 带内代码引用位)
/// （FT_SERVICE_ID_SFNT_TABLE/PS_NAMES 等 FreeType 服务描述符字面量）。
pub const FT_SERVICE_STR_VA: [(&str, u32, u32); 4] = [
    ("sfnt", 0x6FA5_DA18, 0), // 无带内代码引用（服务表数据引用形态）
    ("psnames", 0x6FA5_E5D8, 0x6F7C_7043),
    ("get_sfnt", 0x6FA5_DA14, 0x6F7C_1D64),
    ("glyph_name", 0x6FA5_DA08, 0x6F7C_1A99),
];

/// charmap 选择原语（FT_Select_Charmap 形状：charmap 指针数组×count、
/// 记录 encoding@+4 比对 EDX、命中存 face——结构级吻合，e150g）。
pub const FT_SELECT_CHARMAP_FN: u32 = 0x6F7C_3B30;
/// FT 读体薄包装（caller 恰 [`FACE_LOAD_FN`] 一处——0x6f7c 带的字体专属性）。
pub const FT_READ_WRAPPER_FN: u32 = 0x6F7C_2890;
/// FreeType 错误码形状锚（6=FT_Err_Invalid_Argument 族）。
pub const FT_ERR_INVALID_ARGUMENT: u32 = 6;

/// TT 驱动名串 "truetype"——.rdata **数据**引用恰 1（FT_Module_Class.name 形态），
/// .text 零引用（E-0128 未决⑤收口：非死串，是驱动类名字段）。
pub const TRUETYPE_DRIVER_STR_VA: u32 = 0x6FA6_2EE4;
/// 驱动类名数据引用位。
pub const TRUETYPE_DRIVER_NAME_REF: u32 = 0x6FA6_2E88;

// --- face 装载链（FUN_6f0e1bd0 267B 编排，e150f 汇编逐指令） ---
// 编排体本体=上文 E-0128 段的 [`FACE_LOAD_FN`]（267B/18 块：名字守卫→注册表
// DAT_6fbc53f8 查缓存→Storm 开档+整读→FT_Select_Charmap(UNICODE)→池分配
// 0x2c "HFACE"→ctor→+0x20 句柄/+0x24 缓冲→名字注册→池登记）。

/// FACEDATA 构造（vtable+字段清零）。
pub const FACEDATA_CTOR_FN: u32 = 0x6F0E_1580;
/// 名字注册体（Ordinal_590 哈希+Ordinal_507 intern+Ordinal_403 释放；
/// `Storm\H\stpl.h:0xad7/0xad8` 断言串——stpl 容器）。
pub const FACE_NAME_REGISTER_FN: u32 = 0x6F0E_2030;
/// stpl 哈希插入机械（桶 0xc 步+LRU 头插；face 表与字形缓存表同模板）。
pub const STPL_INSERT_FN: u32 = 0x6F0E_2180;
/// 注册表按名缓存查（Ordinal_590+Ordinal_509 大小写不敏感比对）。
pub const FACE_CACHE_LOOKUP_FN: u32 = 0x6F0E_25E0;
/// FT_Face getter（this+0x24）。
pub const FACE_GET_FN: u32 = 0x6F0E_1BB0;
/// face 度量初始化（像素高钳 ≤0x20→+0xa4、`2.0/DAT_6fbbd358` 下限、em→像素
/// 缩放直读 FT_Face 字段 {+0x44,+0x46,+0x48}；caller 两址）。
pub const FACE_METRIC_INIT_FN: u32 = 0x6F0E_1200;
/// [`FACE_METRIC_INIT_FN`] 的调用位（CGxFont 创建链带内，e150f xrefs）。
pub const FACE_METRIC_INIT_CALLERS: [u32; 2] = [0x6F0D_A21B, 0x6F0D_A61B];
/// 注册表惰性建桶体。
pub const FACE_BUCKET_INIT_FN: u32 = 0x6F0E_1F60;
/// 天际线（shelf）atlas 放置体（宽高深三维比较+{this+0x54}+0x68 界，
/// E-0077「atlas 布局」面的算法形态）。
pub const ATLAS_PLACE_FN: u32 = 0x6F0E_2A50;
/// 纹理上传体（经 FUN_6f7c1980 vt 派发+FUN_6f7c2350(0xa8/0xaa)；格式/池枚举
/// 语义 E-0150 未决②）。
pub const ATLAS_UPLOAD_FN: u32 = 0x6F0E_2AC0;
/// 池登记/取柄对（TAllocatedHandleObjectLeaf 族——E-0134 HSPRITEBASE 同族）。
pub const POOL_REGISTER_FN: u32 = 0x6F04_F1C0;
pub const POOL_LOOKUP_FN: u32 = 0x6F04_F200;
/// 全局 face 注册表（stpl 哈希+LRU；装载体 `MOV ECX, 0x6fbc53f8` 直调查/插）。
pub const FACE_REGISTRY_ADDR: u32 = 0x6FBC_53F8;

// --- FACEDATA wrapper 结构（零桥 RTTI，e150e） ---

/// FACEDATA vtable（**实 3 槽**：标量删除析构/释放 thunk/getter 恒 0；
/// 槽 3 起为 .rdata 数据）。
pub const FACEDATA_VTABLE: u32 = 0x6F95_D6EC;
/// vtable 槽 0-2。
pub const FACEDATA_VT_SLOTS: [u32; 3] = [0x6F0E_19A0, 0x6F0E_2170, 0x6F0E_1CF0];
/// COL（vtable-4）。
pub const FACEDATA_COL: u32 = 0x6FA7_0734;
/// TypeDescriptor（`.?AUFACEDATA@@`）。
pub const FACEDATA_TD: u32 = 0x6FB7_E2D0;
/// 池分配名串 "HFACE"（`FUN_6f120628(0x2c, 0x6f95d70c, -2, 0)`；分配
/// size=参数+0x2c 含内联体）。
pub const HFACE_POOL_STR_VA: u32 = 0x6F95_D70C;
/// HFACE 池 id。
pub const HFACE_POOL_ID: u32 = 0x2C;
/// FACEDATA 字段：Storm 文件句柄（析构经 Ordinal_280 关闭）。
pub const FACEDATA_OFF_HANDLE: u32 = 0x20;
/// FACEDATA 字段：内存字体缓冲。
pub const FACEDATA_OFF_BUFFER: u32 = 0x24;
/// FACEDATA 字段：池柄（[`POOL_REGISTER_FN`] 登记）。
pub const FACEDATA_OFF_POOLHANDLE: u32 = 0x28;

// --- 字形缓存容器族（e150b/d） ---

/// 字形缓存插入（与 [`STPL_INSERT_FN`] 同模板的 stpl 机械）。
pub const GLYPH_CACHE_INSERT_FN: u32 = 0x6F0D_BC80;
/// 字形缓存建桶体（**4 桶**，桶项哨兵 4）。
pub const GLYPH_CACHE_BUCKET_INIT_FN: u32 = 0x6F0D_A410;
/// 字形缓存查找+LRU 计数（触碰上限触发清零+扩容）。
pub const GLYPH_CACHE_LOOKUP_FN: u32 = 0x6F0D_CEC0;
/// 扩容体（`mask*2+2`）。
pub const GLYPH_CACHE_GROW_FN: u32 = 0x6F0D_9B70;
/// 缓存初始桶数（初始掩码 3）。
pub const GLYPH_CACHE_BUCKETS: u32 = 4;
/// 桶项步进（stpl 桶 {链头, MRU 链, 哨兵} 三字）。
pub const GLYPH_CACHE_BUCKET_STRIDE: u32 = 0xC;
/// LRU 触碰上限。
pub const GLYPH_CACHE_LRU_LIMIT: u32 = 13;
/// GLYPHBITMAPDATA 池节点分配开销（size=参数+0x5c）。
pub const GLYPHBITMAPDATA_SIZE_OVERHEAD: u32 = 0x5C;
/// 节点 init 的 +0x24=1 默认值字段。
pub const GLYPHBITMAPDATA_INIT_ONE_OFF: u32 = 0x24;
/// 字形装载编排体（断言串工程路径 `engine\source\gxu\IGxuFont.h:0x76`——
/// gxu 层与 FT2 的胶接点）。
pub const GLYPH_LOAD_ORCHESTRATE_FN: u32 = 0x6F0D_9360;

// --- E-0096 收敛面（本刀 e150c 双口径复核） ---

/// OS 系统字体目录回退体（GetWindowsDirectoryA+"fonts\"）——**零调用=死代码**
/// （E-0096 未决①三候选之一排除）。
pub const OS_FONTS_FALLBACK_DEAD_FN: u32 = 0x6F15_3FC0;
/// 字体名注册表填充侧体：调用位恰 2 且均自域（候选收敛：自域触发/模块外）。
pub const FONT_REGISTRY_FILL_FN: u32 = 0x6F0C_8460;
/// 填充侧两调用位。
pub const FONT_REGISTRY_FILL_SITES: [u32; 2] = [0x6F0C_88A9, 0x6F0C_8B5D];
/// "Fonts" 死串三址（.text abs32 零引用；E-0096 未决③收口）。
pub const FONTS_DEAD_STR_VAS: [u32; 3] = [0x6F97_963C, 0x6F95_A2CE, 0x6FA6_3597];

// ---------------------------------------------------------------------------
// 追加段：FontFlags 八名表 + 位重映射链 + 斜体/0x80 写面（E-0111 事实③④ +
// E-0188 事实④ 消费，2026-11-12 消费窗线三⑥）。
//
// 证据：E-0111 事实③（八名表 0x6f959c98 全 dump：16 dword {名指针, 旗标位}×8，
// 读名器 FUN_6f081920=strtok(分隔串 0x6f956d8c)+逐名 Ordinal_508 比对；语料
// 42 处 FontFlags 仅用 FIXEDSIZE/PASSWORDFIELD 两名互证）、事实④（旗标位→
// 引擎位重映射链 FUN_6f0a9620 侧 + FUN_6f17e9c0 二次重映射 + 合成位）、
// E-0188 事实④（0x80 设置点=FontFlags 属性值→帧字段写面——即
// `crate::fdf::fields` 已产品化消费域，非独立代码站）。
//
// **不冒充运行期结论**：「非 glue 链运行期可达性」=静态不可闭项，保持
// 形状级并沿留（E-0188 事实④ 原文），本面不落任何运行期行为。
// ---------------------------------------------------------------------------

/// FontFlags 名表 VA（16 dword = {名 VA, 位}×8；E-0111 事实③）。
pub const FONTFLAGS_TABLE_VA: u32 = 0x6f959_c98;
/// 名表读名器（strtok+Ordinal_508 比对；E-0111 事实③）。
pub const FONTFLAGS_READER_FN: u32 = 0x6f081_920;
/// strtok 分隔串 VA（E-0111 事实③）。
pub const FONTFLAGS_DELIM_VA: u32 = 0x6f956_d8c;

/// FontFlags 名→旗标位（表序=E-0111 事实③ dump 原序；零桥活档复验在
/// tests/fontflags_e0111_e0188.rs）。
pub const FONTFLAGS_TABLE: [(&str, u32); 8] = [
    ("FIXEDSIZE", 0x8),
    ("PASSWORDFIELD", 0x100),
    ("FIXEDCOLOR", 0x10),
    ("NONPROPORTIONAL", 0x20),
    ("HIGHLIGHTONMOUSEOVER", 0x200),
    ("NOWRAP", 0x1),
    ("IGNORECOLORCODES", 0x1000),
    ("IGNORENEWLINES", 0x2000),
];

/// 旗标位→引擎位重映射（帧对象侧消费链，源 this+0x1f0 解引用；E-0111 事实④）。
pub const FONTFLAGS_TO_ENGINE: [(u32, u32); 9] = [
    (0x1, 0x40),
    (0x4, 0x100),
    (0x8, 0x200),
    (0x10, 0x400),
    (0x20, 0x800),
    (0x400, 0x1000),
    (0x800, 0x2000),
    (0x1000, 0x4000), // IGNORECOLORCODES→禁色合成位
    (0x2000, 0x8000), // IGNORENEWLINES→禁行断合成位
];

/// 布局引擎侧二次重映射（FUN_6f17e9c0；E-0111 事实④）。
pub const ENGINE_TO_LAYOUT: [(u32, u32); 9] = [
    (0x100, 1),
    (0x40, 2),
    (0x200, 4),
    (0x400, 8),
    (0x800, 0x10),
    (0x1000, 0x200),
    (0x2000, 0x400),
    (0x4000, 0x800),  // 禁色→colorDisable
    (0x8000, 0x1000), // 禁行断→newlineDisable
];

/// 帧对象旗标源字段（this+0x1f0 解引用；cache +0x228、失效位 +0x224；E-0111 事实④）。
pub const FONTFLAGS_FRAME_FIELD: u32 = 0x1f0;
/// 二次重映射体（E-0111 事实④）。
pub const FONTFLAGS_LAYOUT_REMAP_FN: u32 = 0x6f17e_9c0;

/// 按名查旗标位。
pub fn fontflags_flag(name: &str) -> Option<u32> {
    FONTFLAGS_TABLE
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, f)| *f)
}

/// 引擎位 0x80=斜体切变钩（FUN_6f0d6650 原点施加尾 &0x80 切变——E-0128 体）。
///
/// **源侧旗标名未证**：八名表无 0x80 位对应名（E-0111 新未决 d「引擎位 1/斜体
/// 源侧名」沿留）；E-0188 事实④：0x80 设置点=FontFlags 属性值→帧字段写面
/// （`crate::fdf::fields` MASK 契约族已产品化承载），非独立代码站。
pub const ENGINE_ITALIC_BIT: u32 = 0x80;

// ============================================================================
// E-0217 栅格消费接口（追加段，2026-11-12 写码刀·字形栅格刀）：
// 字形栅格化运行时（FreeType 2 真后端，`fontraster` feature 门内编译——重工具链
// 依赖不入默认构建，仿 window 门纪律）。面=缓存键 (size<<16)|char/命中 advance
// float/行布局器（断行+对齐三态）；证据 E-0217（核心）+E-0150（身份/装载链）+
// E-0128（×1/64 度量换算）+E-0111（码点解析返回码族在案不实现）。
// ============================================================================

/// 字形栅格化运行时（E-0217/E-0150；仅 `fontraster` 门内）。
#[cfg(feature = "fontraster")]
pub mod raster;
