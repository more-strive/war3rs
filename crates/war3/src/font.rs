//! 字体装载序：Game.dll 字体子系统的可执行静态/半动态面（不开真窗口、不渲染）。
//!
//! 证据：E-0096（字体链终裁：war3skins 消费方全量普查恰 2、FRIZQT 回退链汇编全解、
//! locale 旗标=字形开关、名字→文件绑定缺位定案）、E-0077（war3skins/FRIZQT/gxu 三层
//! 结构、SIMPLEFONTSTRINGREGHASH/TSExplicitList\<SIMPLEFONT\> 注册表）、E-0040（语料侧
//! war3skins 字体映射行、字体档哈希候选锚）、E-0007（FrameDef.toc 装载互证）。
//!
//! E-0096 §4 终裁（本模块所有函数的对合基准）：
//! 1. `FRIZQT__.TTF` = 引擎硬编码回退字体：引擎初始化 FUN_6f175e20 双槽 + CScreenFrame
//!    链 FUN_6f0ca1d0 两处**无条件**装载，与 locale 无关（locale 旗标只切字形处理，
//!    不切字体文件）。
//! 2. FDF Font 属性按名解析：名字+缩放 → 缓存键 `"%s-%d-%f"` → FUN_6f0cebd0 创建。
//! 3. war3skins.txt 全局字体映射行（`MasterFont=Fonts\dfst-m3u.ttf` 等）在 Game.dll
//!    静态面内**无消费者**——名字→dfst 文件绑定不在 Game.dll 静态可达面（E-0096
//!    未决①：候选=字体名注册表填充侧 / OS fonts 目录回退链 / 模块外）。
//!
//! 未取证面不实现（不猜）：注册表填充侧（E-0096 未决③：6f0c8460 仅 2 自域调用址、
//! 6f0c5c50 零 xref）、注册表插入/查找函数体（E-0077 未决④）、FUN_6f0cebd0 体内部
//! 与 `"%s-%d-%f"` 中 `%d` 实参来源（E-0096 未决②）、FUN_6f153fc0（GetWindowsDirectoryA
//! 加 `fonts\` 前缀）消费方。本模块的「名字→文件绑定」一律显式来自外部填充入口
//! [`BindingOrigin::ExternalFill`]——这是 E-0096 缺位定案的忠实表达：绑定侧在
//! Game.dll 静态面不存在，绝不从 war3skins 映射行或任何臆造机制自动生成。

/// 引擎硬编码回退字体文件名（E-0096 终裁①；串 `FRIZQT__.TTF`@0x6f95d410，E-0040/E-0096）。
///
/// 立即数引用全量恰 2 处：0x6f0ca25e（FUN_6f0ca1d0，CScreenFrame 链）+
/// 0x6f175ebc（FUN_6f175e20，引擎初始化）——两处无条件装载（E-0096 A2）。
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

/// 缓存键字体创建函数 FUN_6f17f870（E-0096 事实②/C12：
/// Ordinal_578 键 → Ordinal_590 哈希 → FUN_6f17eee0 表 → stpl.h intern →
/// FUN_6f0cebd0(缩放,旗标) 创建 → FUN_6f17fe40 + `*DAT_6fbe3d44` vcall）。
pub const CACHE_KEY_CREATE_FN: u32 = 0x6f17_f870;

/// FUN_6f0cebd0 = 字体创建底层（消费缩放+locale 旗标；体内部未取证——E-0096 未决②，
/// 名字→文件消费方式在此函数内如何发生不在案）。
pub const FONT_CREATE_FN: u32 = 0x6f0c_ebd0;

/// 创建链步骤（E-0096 事实② FUN_6f17f870 逐段；地址为各段函数/表址）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreationStep {
    /// Ordinal_578 sprintf 族格式化缓存键（[`CACHE_KEY_FORMAT`]）。
    CacheKey,
    /// Ordinal_590 哈希（算法未转录——E-0077 未决④同族，只登记序号事实）。
    Hash,
    /// FUN_6f17eee0 表查询。
    TableLookup,
    /// stpl.h intern（Storm 串池；E-0096 与 E-0058/E-0026 互证）。
    Intern,
    /// FUN_6f0cebd0(缩放, 旗标) 创建——locale 旗标在此进入，字体文件选择不在此判。
    Create,
    /// FUN_6f17fe40 安装 + `*DAT_6fbe3d44` vcall。
    Install,
}

/// 一次缓存键字体创建链的可执行记录（E-0096 事实② FUN_6f17f870 逐段的产品化）。
#[derive(Debug, Clone, PartialEq)]
pub struct CreationChain {
    /// `%s` 源：FDF 按名解析为字体名（终裁②）、回退槽装载为格式化后的
    /// [`FRIZQT_TTF`] 文件名（事实② FUN_6f175f20 → FUN_6f17f870）。
    pub source: String,
    /// [`CACHE_KEY_FORMAT`] 格式化结果（`%f` 取 C printf 6 位小数语义）。
    pub key: String,
    /// FUN_6f0cebd0 缩放实参（回退链为 [`SLOT_EFFECTIVE_SCALE`]）。
    pub scale: f32,
    /// FUN_6f0cebd0 locale 旗标实参（字形处理开关，非字体文件选择——终裁①）。
    pub locale_flag: bool,
    /// 链步骤全序（见 [`CreationStep`]）。
    pub steps: [CreationStep; 6],
}

/// 一次创建链记录（E-0096 事实②/C12 的可执行面）。
///
/// `d` 为 `"%s-%d-%f"` 中 `%d` 的实参——**来源未取证**（E-0096 未决②），由调用方
/// 供给，本函数不指认来源。
pub fn creation_chain(name: &str, d: i32, scale: f32, flag: bool) -> CreationChain {
    CreationChain {
        source: name.to_string(),
        key: cache_key(name, d, scale),
        scale,
        locale_flag: flag,
        steps: [
            CreationStep::CacheKey,
            CreationStep::Hash,
            CreationStep::TableLookup,
            CreationStep::Intern,
            CreationStep::Create,
            CreationStep::Install,
        ],
    }
}

/// 按缓存键格式串拼装键（`"%s-%d-%f"` 的 C printf 语义产品化：`%f` 默认 6 位小数）。
///
/// `d` 的实参来源未取证（E-0096 未决②），由调用方供给。
pub fn cache_key(name: &str, d: i32, scale: f32) -> String {
    format!("{}-{}-{:.6}", name, d, scale)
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

/// 名字→文件绑定的来源（E-0096 终裁③的忠实表达）。
///
/// 单变体：绑定**只能**来自显式外部填充。Game.dll 静态面内不存在名字→dfst 文件
/// 的绑定机制（排除链见 [`war3skins_font_line_consumers`] 文档）；若未来取证定位
/// 填充侧（E-0096 未决①候选一），须先登记证据再扩展本枚举，不得先行臆造。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingOrigin {
    /// 外部填充（模型占位输入，对应未决①候选一「字体名注册表填充侧」的空缺）。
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
/// **绑定侧缺位表达**（E-0096 终裁③）：新注册表零绑定；绑定的唯一入口是
/// [`SimpleFontRegistry::bind_external`]（显式外部填充）。不存在从 war3skins
/// 映射行、语料或其他机制自动填充的路径。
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
    /// 空注册表：SIMPLEFONTSTRINGREGHASH/TSExplicitList 原版填充侧未定位
    /// （E-0096 未决③），故初始态零绑定、零槽。
    pub fn new() -> Self {
        Self::default()
    }

    /// 显式外部填充一条名字→文件绑定（模型面唯一绑定入口）。
    ///
    /// **这不是已证引擎机制**：E-0096 终裁③定案名字→文件绑定不在 Game.dll 静态
    /// 可达面；本方法只是给「绑定侧存在」的假想态提供可测输入（未决①候选一的
    /// 占位），使装载序的查询侧可被执行验证。同名重填覆盖旧绑定。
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

#[cfg(test)]
mod tests {
    use super::*;

    /// E-0096 C4：LANGID 旗标集合逐点 + 集合外负例（0x409 en-US 等）。
    #[test]
    fn locale_flag_set_membership() {
        for langid in LANGID_FLAG_SET {
            assert!(locale_flag(langid), "0x{langid:x} 应置旗标 1");
        }
        assert!(!locale_flag(0x409));
        assert!(!locale_flag(0x000));
        assert_eq!(LANGID_FLAG_SET, [0x404, 0x411, 0x412, 0x41e, 0x804]);
    }

    /// E-0096 终裁①：双槽回退与 locale 旗标无关（两态输出逐字段相等）。
    #[test]
    fn fallback_slots_are_locale_independent() {
        assert_eq!(fallback_slot_loads(false), fallback_slot_loads(true));
        let loads = fallback_slot_loads(false);
        assert_eq!(loads.len(), SLOT_COUNT);
        for (i, load) in loads.iter().enumerate() {
            assert_eq!(load.slot, i);
            assert_eq!(load.file, FRIZQT_TTF);
            assert_eq!(load.scale, SLOT_EFFECTIVE_SCALE);
            assert!(load.unconditional);
        }
        assert_eq!(
            SLOT_EFFECTIVE_SCALE,
            DEFAULT_SCALE_TABLE[0] * SLOT_SCALE_FACTOR
        );
        assert_eq!(SLOT_EFFECTIVE_SCALE, 0.012);
    }

    /// E-0096 终裁③缺位表达：空注册表查名无绑定；唯一绑定入口=外部填充。
    #[test]
    fn fresh_registry_is_unbound_and_only_external_fill_binds() {
        let mut reg = SimpleFontRegistry::new();
        assert_eq!(reg.lookup("MasterFont"), LookupOutcome::Unbound);
        assert_eq!(reg.lookup("EscMenuTextFont"), LookupOutcome::Unbound);
        assert!(reg.bindings().is_empty());
        assert_eq!(reg.slot_count(), 0);

        reg.bind_external("MasterFont", WAR3SKINS_DFST_PATH);
        assert_eq!(
            reg.lookup("MasterFont"),
            LookupOutcome::Bound {
                name: "MasterFont".into(),
                file: WAR3SKINS_DFST_PATH.into(),
            }
        );
        assert_eq!(reg.bindings()[0].origin, BindingOrigin::ExternalFill);
        // 绑定不改变回退链：FRIZQT 双槽装载仍无条件进行。
        assert_eq!(fallback_slot_loads(false), fallback_slot_loads(true));
    }

    /// E-0096 终裁③：war3skins 字体映射行消费面恒空；消费方全量恰 2 且均非字体行消费。
    #[test]
    fn war3skins_font_lines_have_no_consumer() {
        assert!(war3skins_font_line_consumers().is_empty());
        assert_eq!(WAR3SKINS_CONSUMERS.len(), WAR3SKINS_CONSUMER_COUNT);
        assert_eq!(WAR3SKINS_FONT_KEYS.len(), 6);
    }

    /// E-0096 C12：缓存键 `"%s-%d-%f"` 的 C printf 语义（%f 六位小数）。
    #[test]
    fn cache_key_matches_printf_semantics() {
        assert_eq!(cache_key("MasterFont", 0, 0.01), "MasterFont-0-0.010000");
        assert_eq!(
            cache_key(FRIZQT_TTF, 1, SLOT_EFFECTIVE_SCALE),
            "FRIZQT__.TTF-1-0.012000"
        );
    }

    /// E-0096 A6/A7：二进制侧字体名串在档面与配置侧独有键。
    #[test]
    fn binary_font_name_strings_match_adjudication() {
        let got: Vec<&str> = BINARY_FONT_NAME_STRINGS.iter().map(|(n, _)| *n).collect();
        assert_eq!(
            got,
            [
                "MasterFont",
                "MessageFont",
                "TextTagFont",
                "InfoPanelTextFont"
            ]
        );
        assert_eq!(CONFIG_ONLY_FONT_KEYS, ["EscMenuTextFont"]);
        // EscMenuTextFont 在 FDF 属性值全集内、不在二进制串面——两侧不矛盾。
        assert!(FDF_FONT_ATTR_VALUES.contains(&"EscMenuTextFont"));
    }

    /// E-0096 事实③：FUN_6f0280e0 体完整 948B；装载序步含 war3skins/[Skins] 与
    /// FontTexture 两步；尾段 SCREENCAP 标记在案。
    #[test]
    fn engine_init_steps_match_content_list() {
        assert_eq!(ENGINE_INIT_BODY_LEN, 948);
        let skins = ENGINE_INIT_STEPS
            .iter()
            .find(|s| s.va == WAR3SKINS_TXT_VA)
            .expect("war3skins 步在装载序内");
        assert_eq!(skins.target, SKINS_SECTION_LOADER_FN);
        let texture = ENGINE_INIT_STEPS
            .iter()
            .find(|s| s.va == 0x6f95_1c8c)
            .expect("FontTexture 步在装载序内");
        assert_eq!(texture.target, FONT_TEXTURE_READER_FN);
        assert!(ENGINE_INIT_STEPS.iter().any(|s| s.screencap_tail));
    }
}
