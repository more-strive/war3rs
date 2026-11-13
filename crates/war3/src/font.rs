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

// ============================================================================
// E-0128 字形栅格化消费链（追加段，2026-11-11 零桥写码刀）
//
// 定案（docs/evidence/e0128.md 事实③，七条互锁）：字形栅格化走**自有引擎**
// （GxuFontUtil 族），GDI 文本栈不进 3D UI——GDI32 25 + IMM32 9 全部引用位落
// 三组非引擎面（W32 窗带 21 位 / OsGui 带 50 位 / IMM thunk 块 9 位）；字形带
// [`GLYPH_BAND_LO`..`GLYPH_BAND_HI`] 内 GDI/IMM 引用位=0；GetGlyphOutline*/
// ExtTextOut*/AddFontResource*/EnumFontFamilies* 零静态导入。下述常量与
// evidence/summaries/e0128-font-glyph.txt（44/44 PASS，双跑同哈希）逐条对合。
// ============================================================================

/// GDI32 名称导入数（E-0128 事实①；活档 `import_directory()` 互证）。
pub const GDI32_IMPORT_COUNT: usize = 25;
/// IMM32 名称导入数（E-0128 事实②）。
pub const IMM32_IMPORT_COUNT: usize = 9;

/// GDI32 导入名单 × IAT 槽绝对 VA（=image_base+iat_rva；导入表序）。
pub const GDI32_IMPORTS: [(&str, u32); GDI32_IMPORT_COUNT] = [
    ("DeleteObject", 0x6f94_e064),
    ("GetStockObject", 0x6f94_e068),
    ("SelectObject", 0x6f94_e06c),
    ("SetBkColor", 0x6f94_e070),
    ("CreateFontA", 0x6f94_e074),
    ("SetTextColor", 0x6f94_e078),
    ("SetTextAlign", 0x6f94_e07c),
    ("TextOutW", 0x6f94_e080),
    ("ChoosePixelFormat", 0x6f94_e084),
    ("DescribePixelFormat", 0x6f94_e088),
    ("GetDeviceGammaRamp", 0x6f94_e08c),
    ("MoveToEx", 0x6f94_e090),
    ("SetBkMode", 0x6f94_e094),
    ("LineTo", 0x6f94_e098),
    ("GetTextExtentPoint32A", 0x6f94_e09c),
    ("GetBkColor", 0x6f94_e0a0),
    ("FillRgn", 0x6f94_e0a4),
    ("CreateSolidBrush", 0x6f94_e0a8),
    ("CreateRectRgnIndirect", 0x6f94_e0ac),
    ("CreatePen", 0x6f94_e0b0),
    ("CreateDIBitmap", 0x6f94_e0b4),
    ("CombineRgn", 0x6f94_e0b8),
    ("SetPixelFormat", 0x6f94_e0bc),
    ("GetDeviceCaps", 0x6f94_e0c0),
    ("SetDeviceGammaRamp", 0x6f94_e0c4),
];

/// IMM32 导入名单 × IAT 槽绝对 VA（导入表序）。
pub const IMM32_IMPORTS: [(&str, u32); IMM32_IMPORT_COUNT] = [
    ("ImmGetCompositionStringA", 0x6f94_e0cc),
    ("ImmGetCandidateListA", 0x6f94_e0d0),
    ("ImmGetConversionStatus", 0x6f94_e0d4),
    ("ImmGetOpenStatus", 0x6f94_e0d8),
    ("ImmGetContext", 0x6f94_e0dc),
    ("ImmNotifyIME", 0x6f94_e0e0),
    ("ImmAssociateContext", 0x6f94_e0e4),
    ("ImmAssociateContextEx", 0x6f94_e0e8),
    ("ImmReleaseContext", 0x6f94_e0ec),
];

/// GDI thunk 死块首址：25×`FF 25 <IAT 槽>`，6B 步进——raw g 对 25 thunk 全
/// xrefs **零引用**（链接器遗留尾跳块）；GDI 实际消费不经 thunk：71 代码位
/// =63 `FF 15` 直呼+8 `8B /r` 寄存器装载（OsGui 带；活档字节复核勘误
/// e0128.md「全部 FF15 直呼」的口径，结论不动）。
pub const GDI_THUNK_BLOCK_VA: u32 = 0x6f77_303a;
/// IMM thunk 块首址：9×`FF 25 <IAT 槽>`，6B 步进——IMM32 槽的**唯一引用形态**，
/// 真实消费=对这些 thunk 的 `E8` 调用（30 位，见 [`IMM_CALL_BODIES`]）。
pub const IMM_THUNK_BLOCK_VA: u32 = 0x6f77_2adc;
/// thunk 块步进（两块同构 6B：`FF 25` + abs32 槽）。
pub const THUNK_STRIDE: u32 = 6;

/// GDI 消费带（E-0128 三带归属：71 个 `FF 15` 位全落两带，字形带零命中）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GdiBand {
    /// W32 窗带 [`W32_BAND`]：gamma 五体/像素格式三体/BlizPlay 字幕链（21 位）。
    W32Window,
    /// OsGui 带 [`OSGUI_BAND`]：COs* Win32 控件族绘制（50 位）。
    OsGui,
}

/// 一个 GDI 消费体：函数 VA × 所属带 × 消费的导入名（E-0128 §7 归含体表，
/// 27 体；与 [`GDI_SLOT_CONSUMERS`] 逆表双录互锁）。
pub struct GdiConsumer {
    pub fn_va: u32,
    pub band: GdiBand,
    pub imports: &'static [&'static str],
}

/// GDI 归含体正表（fn → 消费导入；E-0128 事实①全量 71 位归 27 体，缺 0）。
pub const GDI_CONSUMERS: [GdiConsumer; 27] = [
    GdiConsumer {
        fn_va: 0x6f0e_74e0,
        band: GdiBand::W32Window,
        imports: &["GetDeviceGammaRamp"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_7750,
        band: GdiBand::W32Window,
        imports: &["SetDeviceGammaRamp"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_7910,
        band: GdiBand::W32Window,
        imports: &["SetDeviceGammaRamp"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_8c70,
        band: GdiBand::W32Window,
        imports: &[
            "SelectObject",
            "SetBkColor",
            "SetTextAlign",
            "SetTextColor",
            "TextOutW",
        ],
    },
    GdiConsumer {
        fn_va: 0x6f0e_8ee0,
        band: GdiBand::W32Window,
        imports: &["CreateFontA", "GetStockObject"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_9720,
        band: GdiBand::W32Window,
        imports: &["SetDeviceGammaRamp"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_9db0,
        band: GdiBand::W32Window,
        imports: &["GetDeviceGammaRamp", "SetDeviceGammaRamp"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_a020,
        band: GdiBand::W32Window,
        imports: &["DeleteObject", "GetStockObject"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_be20,
        band: GdiBand::W32Window,
        imports: &["GetDeviceCaps"],
    },
    GdiConsumer {
        fn_va: 0x6f0e_beb0,
        band: GdiBand::W32Window,
        imports: &["ChoosePixelFormat", "DescribePixelFormat", "SetPixelFormat"],
    },
    GdiConsumer {
        fn_va: 0x6f14_85b0,
        band: GdiBand::OsGui,
        imports: &["FillRgn", "GetStockObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_8ae0,
        band: GdiBand::OsGui,
        imports: &["DeleteObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_a500,
        band: GdiBand::OsGui,
        imports: &["GetTextExtentPoint32A", "SelectObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_bdc0,
        band: GdiBand::OsGui,
        imports: &["DeleteObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_c000,
        band: GdiBand::OsGui,
        imports: &[
            "CreateSolidBrush",
            "DeleteObject",
            "GetBkColor",
            "SetTextColor",
        ],
    },
    GdiConsumer {
        fn_va: 0x6f14_c0f0,
        band: GdiBand::OsGui,
        imports: &[
            "CombineRgn",
            "CreateRectRgnIndirect",
            "CreateSolidBrush",
            "DeleteObject",
            "FillRgn",
            "GetBkColor",
            "SetBkMode",
        ],
    },
    GdiConsumer {
        fn_va: 0x6f14_c1d0,
        band: GdiBand::OsGui,
        imports: &[
            "CreatePen",
            "CreateSolidBrush",
            "DeleteObject",
            "GetBkColor",
            "GetTextExtentPoint32A",
            "LineTo",
            "MoveToEx",
            "SelectObject",
            "SetTextColor",
        ],
    },
    GdiConsumer {
        fn_va: 0x6f14_d030,
        band: GdiBand::OsGui,
        imports: &["SetBkColor", "SetTextColor"],
    },
    GdiConsumer {
        fn_va: 0x6f14_d0b0,
        band: GdiBand::OsGui,
        imports: &["SetBkColor", "SetTextColor"],
    },
    GdiConsumer {
        fn_va: 0x6f14_f3b0,
        band: GdiBand::OsGui,
        imports: &["DeleteObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_fa60,
        band: GdiBand::OsGui,
        imports: &["GetStockObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_fb80,
        band: GdiBand::OsGui,
        imports: &["DeleteObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_fbd0,
        band: GdiBand::OsGui,
        imports: &["DeleteObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_fd80,
        band: GdiBand::OsGui,
        imports: &["DeleteObject"],
    },
    GdiConsumer {
        fn_va: 0x6f14_fe50,
        band: GdiBand::OsGui,
        imports: &["DeleteObject"],
    },
    GdiConsumer {
        fn_va: 0x6f15_0e30,
        band: GdiBand::OsGui,
        imports: &["CreateDIBitmap"],
    },
    GdiConsumer {
        fn_va: 0x6f15_23c0,
        band: GdiBand::OsGui,
        imports: &["CreateDIBitmap"],
    },
];

/// 槽级逆表（导入名 → 引用体 VA 列表；E-0128 §7 槽级，摘要字母序）——与
/// [`GDI_CONSUMERS`] **独立双录**，测试互逆校验（任一侧转录错位即红）。
pub const GDI_SLOT_CONSUMERS: [(&str, &[u32]); GDI32_IMPORT_COUNT] = [
    ("ChoosePixelFormat", &[0x6f0e_beb0]),
    ("CombineRgn", &[0x6f14_c0f0]),
    ("CreateDIBitmap", &[0x6f15_0e30, 0x6f15_23c0]),
    ("CreateFontA", &[0x6f0e_8ee0]),
    ("CreatePen", &[0x6f14_c1d0]),
    ("CreateRectRgnIndirect", &[0x6f14_c0f0]),
    ("CreateSolidBrush", &[0x6f14_c000, 0x6f14_c0f0, 0x6f14_c1d0]),
    (
        "DeleteObject",
        &[
            0x6f0e_a020,
            0x6f14_8ae0,
            0x6f14_bdc0,
            0x6f14_c000,
            0x6f14_c0f0,
            0x6f14_c1d0,
            0x6f14_f3b0,
            0x6f14_fb80,
            0x6f14_fbd0,
            0x6f14_fd80,
            0x6f14_fe50,
        ],
    ),
    ("DescribePixelFormat", &[0x6f0e_beb0]),
    ("FillRgn", &[0x6f14_85b0, 0x6f14_c0f0]),
    ("GetBkColor", &[0x6f14_c000, 0x6f14_c0f0, 0x6f14_c1d0]),
    ("GetDeviceCaps", &[0x6f0e_be20]),
    ("GetDeviceGammaRamp", &[0x6f0e_74e0, 0x6f0e_9db0]),
    (
        "GetStockObject",
        &[0x6f0e_8ee0, 0x6f0e_a020, 0x6f14_85b0, 0x6f14_fa60],
    ),
    ("GetTextExtentPoint32A", &[0x6f14_a500, 0x6f14_c1d0]),
    ("LineTo", &[0x6f14_c1d0]),
    ("MoveToEx", &[0x6f14_c1d0]),
    ("SelectObject", &[0x6f0e_8c70, 0x6f14_a500, 0x6f14_c1d0]),
    ("SetBkColor", &[0x6f0e_8c70, 0x6f14_d030, 0x6f14_d0b0]),
    ("SetBkMode", &[0x6f14_c0f0]),
    (
        "SetDeviceGammaRamp",
        &[0x6f0e_7750, 0x6f0e_7910, 0x6f0e_9720, 0x6f0e_9db0],
    ),
    ("SetPixelFormat", &[0x6f0e_beb0]),
    ("SetTextAlign", &[0x6f0e_8c70]),
    (
        "SetTextColor",
        &[
            0x6f0e_8c70,
            0x6f14_c000,
            0x6f14_c1d0,
            0x6f14_d030,
            0x6f14_d0b0,
        ],
    ),
    ("TextOutW", &[0x6f0e_8c70]),
];

/// `FUN_6f0e8ee0`（全档唯一 CreateFontA 引用体）的 GetACP→charset 映射
/// （E-0128 事实① 汇编级表）。**936（GB2312 码页）→0x88 CHINESEBIG5 是原版
/// quirk：GB2312_CHARSET(0x86) 全档不用**；表外码页走失败回退
/// `GetStockObject(0x11)`=DEFAULT_GUI_FONT。
pub const CHARSET_BY_ACP: [(u32, u32); 9] = [
    (949, 0x81),  // HANGUL_CHARSET
    (874, 0xde),  // THAI_CHARSET
    (932, 0x80),  // SHIFTJIS_CHARSET
    (936, 0x88),  // CHINESEBIG5_CHARSET —— quirk（非 0x86 GB2312）
    (1250, 0xee), // EASTEUROPE_CHARSET
    (950, 0x88),  // CHINESEBIG5_CHARSET
    (1251, 0xcc), // RUSSIAN_CHARSET
    (1252, 0x00), // ANSI_CHARSET
    (1254, 0xa2), // TURKISH_CHARSET
];

/// 码表外码页的回退 stock 对象（DEFAULT_GUI_FONT）。
pub const FALLBACK_STOCK_OBJECT: u32 = 0x11;

/// CreateFontA 实参面：高度 30、charset=码页映射、输出精度 2=OUT_TT_PRECIS、
/// 其余参数 0、**face=NULL（无字体名，按码页要任意 TrueType）**。
pub const CREATE_FONT_HEIGHT: i32 = 0x1e;
pub const CREATE_FONT_OUT_PRECISION: u32 = 2;

/// BlizPlay 启动窗字幕链三体（E-0128 事实①）：
/// `FUN_6f0e9db0`（BlizPlay 窗）→ [`CAPTIONS_PAINT_FN`]（唯一调
/// [`CREATE_FONT_FN`]）。
pub const CAPTIONS_PAINT_FN: u32 = 0x6f0e_8c70;
/// 全档唯一 CreateFontA 引用体（caller 0x6f0ea0e7 ∈ FUN_6f0ea020 553B）。
pub const CREATE_FONT_FN: u32 = 0x6f0e_8ee0;
/// "DrawCaptions\n" 串的文件偏移（.rdata；`OutputDebugStringA` 调用在
/// [`CAPTIONS_PAINT_FN`] 体内）。
pub const DRAW_CAPTIONS_FILE_OFF: usize = 9_825_704;
/// DrawCaptions 体的 `SetTextAlign(6)`（TA_CENTER；黑底白字居中逐行）。
pub const CAPTIONS_TEXT_ALIGN: u32 = 6;

/// OsGui 带五类 COs* 控件 vtable 绑定（零桥 RTTI 定名；槽地址=基址+槽号×4；
/// E-0128 §9）。
pub struct OsGuiBinding {
    pub class: &'static str,
    pub vtable_base: u32,
    pub slot: u32,
    pub fn_va: u32,
}

/// OsGui vtable 绑定 6 位（COsKeyChooser 双槽；其余各 1 槽）。
pub const OSGUI_VTABLE_BINDINGS: [OsGuiBinding; 6] = [
    OsGuiBinding {
        class: "COsImageButton",
        vtable_base: 0x6f96_23ac,
        slot: 1,
        fn_va: 0x6f14_bdc0,
    },
    OsGuiBinding {
        class: "COsStaticText",
        vtable_base: 0x6f96_2414,
        slot: 6,
        fn_va: 0x6f14_d0b0,
    },
    OsGuiBinding {
        class: "COsTextButton",
        vtable_base: 0x6f96_2798,
        slot: 5,
        fn_va: 0x6f14_c1d0,
    },
    OsGuiBinding {
        class: "COsStaticBox",
        vtable_base: 0x6f96_27fc,
        slot: 5,
        fn_va: 0x6f14_c0f0,
    },
    OsGuiBinding {
        class: "COsKeyChooser",
        vtable_base: 0x6f96_2b1c,
        slot: 5,
        fn_va: 0x6f14_c000,
    },
    OsGuiBinding {
        class: "COsKeyChooser",
        vtable_base: 0x6f96_2b1c,
        slot: 6,
        fn_va: 0x6f14_d030,
    },
];

/// 1bpp 掩码制造体（CreateDIBitmap 两体之一）：`Ordinal_401(0x30,"W32\OsGui.cpp",
/// 0xf29)` 断言带 BITMAPINFOHEADER(1bpp,负高)+4bpp 源逐像素折叠。
pub const OSGUI_MASK_BITMAP_FN: u32 = 0x6f15_23c0;

// --- IMM32 消费面（E-0128 事实②：EditBox 族 IME 支持，与 E-0108 互证） ---

/// 槽 24 体（763B）：GetContext/GetCompositionStringA×2/ReleaseContext——
/// WM 0x10f IME 组字取串（E-0108 槽位收口）。
pub const IME_COMPOSITION_FN: u32 = 0x6f0a_f490;
/// 候选面体（576B）：GetContext/GetCandidateListA×4/NotifyIME×2/ReleaseContext。
pub const IME_CANDIDATE_FN: u32 = 0x6f0a_fe20;
/// 组字读取体（757B）：GetContext/GetCompositionStringA×4/ReleaseContext×4。
pub const IME_COMPOSITION_READER_FN: u32 = 0x6f0b_0770;
/// 槽 68 体（249B）：GetContext/GetOpenStatus/GetConversionStatus/ReleaseContext×2
/// ——IME 指示（GetACP 码页选状态串）。
pub const IME_INDICATOR_FN: u32 = 0x6f0b_1120;
/// AssociateContextEx 三小体（0x6f153xxx=第二消息泵带，E-0106 同带）。
pub const IMM_ASSOC_EX_FN: u32 = 0x6f15_3260;
/// AssociateContext 双体（28B/43B/21B 三小体之二）。
pub const IMM_ASSOC_FN: u32 = 0x6f15_3280;
/// AssociateContext 三小体之三（21B）。
pub const IMM_ASSOC_SMALL_FN: u32 = 0x6f15_34e0;

/// EditBox 族五类 × 槽 24/68 的 vtable 槽位（槽地址直录；零桥 RTTI 定名；
/// E-0128 §8——IMM32 全部消费面=EditBox 族输入控件 IME 支持）。
pub struct ImmVtableSlot {
    pub class: &'static str,
    pub slot: u32,
    pub slot_va: u32,
    pub fn_va: u32,
}

/// IMM 消费体 vtable 十位（5 类 × 槽 24/68）。
pub const IMM_VTABLE_SLOTS: [ImmVtableSlot; 10] = [
    ImmVtableSlot {
        class: "CEditBox",
        slot: 24,
        slot_va: 0x6f95_bd1c,
        fn_va: IME_COMPOSITION_FN,
    },
    ImmVtableSlot {
        class: "CGlueEditBoxWar3",
        slot: 24,
        slot_va: 0x6f97_6154,
        fn_va: IME_COMPOSITION_FN,
    },
    ImmVtableSlot {
        class: "CSlashChatBox",
        slot: 24,
        slot_va: 0x6f97_72d8,
        fn_va: IME_COMPOSITION_FN,
    },
    ImmVtableSlot {
        class: "CBattleNetChatEditBox",
        slot: 24,
        slot_va: 0x6f97_e254,
        fn_va: IME_COMPOSITION_FN,
    },
    ImmVtableSlot {
        class: "CChatEditBox",
        slot: 24,
        slot_va: 0x6f98_fbdc,
        fn_va: IME_COMPOSITION_FN,
    },
    ImmVtableSlot {
        class: "CEditBox",
        slot: 68,
        slot_va: 0x6f95_bdcc,
        fn_va: IME_INDICATOR_FN,
    },
    ImmVtableSlot {
        class: "CGlueEditBoxWar3",
        slot: 68,
        slot_va: 0x6f97_6204,
        fn_va: IME_INDICATOR_FN,
    },
    ImmVtableSlot {
        class: "CSlashChatBox",
        slot: 68,
        slot_va: 0x6f97_7388,
        fn_va: IME_INDICATOR_FN,
    },
    ImmVtableSlot {
        class: "CBattleNetChatEditBox",
        slot: 68,
        slot_va: 0x6f97_e304,
        fn_va: IME_INDICATOR_FN,
    },
    ImmVtableSlot {
        class: "CChatEditBox",
        slot: 68,
        slot_va: 0x6f98_fc8c,
        fn_va: IME_INDICATOR_FN,
    },
];

/// 一个 IMM 消费体：体 VA/大小 × 期望导入多重集 × 30 个 `E8→thunk` 调用位
/// 逐址（E-0128 §8；测试按目标 thunk 归名统计多重集比对）。
pub struct ImmCallBody {
    pub fn_va: u32,
    pub size: u32,
    pub imports: &'static [&'static str],
    pub sites: &'static [u32],
}

/// IMM 七消费体（30 位全量归含体，缺 0）。
pub const IMM_CALL_BODIES: [ImmCallBody; 7] = [
    ImmCallBody {
        fn_va: IME_COMPOSITION_FN,
        size: 763,
        imports: &[
            "ImmGetContext",
            "ImmGetCompositionStringA",
            "ImmGetCompositionStringA",
            "ImmReleaseContext",
        ],
        sites: &[0x6f0a_f582, 0x6f0a_f5cc, 0x6f0a_f660, 0x6f0a_f6d5],
    },
    ImmCallBody {
        fn_va: IME_CANDIDATE_FN,
        size: 576,
        imports: &[
            "ImmGetContext",
            "ImmGetCandidateListA",
            "ImmGetCandidateListA",
            "ImmGetCandidateListA",
            "ImmGetCandidateListA",
            "ImmNotifyIME",
            "ImmNotifyIME",
            "ImmReleaseContext",
        ],
        sites: &[
            0x6f0a_fe48,
            0x6f0a_fe82,
            0x6f0a_feb3,
            0x6f0a_fec4,
            0x6f0a_fee6,
            0x6f0a_fef1,
            0x6f0a_ff34,
            0x6f0b_0044,
        ],
    },
    ImmCallBody {
        fn_va: IME_COMPOSITION_READER_FN,
        size: 757,
        imports: &[
            "ImmGetContext",
            "ImmGetCompositionStringA",
            "ImmGetCompositionStringA",
            "ImmGetCompositionStringA",
            "ImmGetCompositionStringA",
            "ImmReleaseContext",
            "ImmReleaseContext",
            "ImmReleaseContext",
            "ImmReleaseContext",
        ],
        sites: &[
            0x6f0b_0780,
            0x6f0b_0799,
            0x6f0b_07ad,
            0x6f0b_07fe,
            0x6f0b_082a,
            0x6f0b_08b3,
            0x6f0b_08dc,
            0x6f0b_0a08,
            0x6f0b_0a45,
        ],
    },
    ImmCallBody {
        fn_va: IME_INDICATOR_FN,
        size: 249,
        imports: &[
            "ImmGetContext",
            "ImmGetOpenStatus",
            "ImmGetConversionStatus",
            "ImmReleaseContext",
            "ImmReleaseContext",
        ],
        sites: &[
            0x6f0b_1153,
            0x6f0b_1163,
            0x6f0b_117e,
            0x6f0b_11e1,
            0x6f0b_120d,
        ],
    },
    ImmCallBody {
        fn_va: IMM_ASSOC_EX_FN,
        size: 28,
        imports: &["ImmAssociateContextEx"],
        sites: &[0x6f15_326c],
    },
    ImmCallBody {
        fn_va: IMM_ASSOC_FN,
        size: 43,
        imports: &["ImmAssociateContext", "ImmAssociateContext"],
        sites: &[0x6f15_329c, 0x6f15_32a5],
    },
    ImmCallBody {
        fn_va: IMM_ASSOC_SMALL_FN,
        size: 21,
        imports: &["ImmAssociateContext"],
        sites: &[0x6f15_34ea],
    },
];

/// IMM 消费体的代码 caller 位（E-0128 §13；(被调, caller) 对；vtable 挂接对
/// 另见 [`IMM_VTABLE_SLOTS`]）。0x6f0afxxx caller 带=EditBox 带内。
pub const IMM_CALLERS: [(u32, u32); 9] = [
    (IME_CANDIDATE_FN, 0x6f0a_f714),
    (IME_COMPOSITION_READER_FN, 0x6f0a_f6e8),
    (CREATE_FONT_FN, 0x6f0e_a0e7),
    (IMM_ASSOC_EX_FN, 0x6f05_9a80),
    (IMM_ASSOC_FN, 0x6f0a_edb1),
    (IMM_ASSOC_FN, 0x6f0a_f405),
    (IMM_ASSOC_FN, 0x6f0a_f485),
    (IMM_ASSOC_FN, 0x6f0a_fb50),
    (IMM_ASSOC_FN, 0x6f0a_fba5),
];

// --- 栅格化路径定案面（E-0128 事实③④：自有引擎 GxuFontUtil） ---

/// GxuFont/CGxFont 字形带下界（带内 GDI/IMM 引用位=0）。
pub const GLYPH_BAND_LO: u32 = 0x6f0c_0000;
/// 字形带上界（不含）。
pub const GLYPH_BAND_HI: u32 = 0x6f0e_4000;
/// W32 窗带（gamma 五体 0x6f0e74e0..0x6f0e79xx/像素格式/BlizPlay 字幕链）。
pub const W32_BAND: (u32, u32) = (0x6f0e_7000, 0x6f0e_c000);
/// OsGui 带（COs* 控件族；上界让位第二消息泵带 0x6f153xxx）。
pub const OSGUI_BAND: (u32, u32) = (0x6f14_8000, 0x6f15_3000);
/// W32 窗带 GDI 引用位数（E-0128 五带分布 21）。
pub const W32_BAND_REF_COUNT: usize = 21;
/// OsGui 带 GDI 引用位数（五带分布 50）。
pub const OSGUI_BAND_REF_COUNT: usize = 50;

/// 字形轮廓/字库安装族——全描述符零静态导入的 12 名单（测试活档复核；
/// GDI 字形轮廓提取与字库安装管道不在导入面）。
pub const ABSENT_GLYPH_PIPELINE_IMPORTS: [&str; 12] = [
    "GetGlyphOutlineA",
    "GetGlyphOutlineW",
    "ExtTextOutA",
    "ExtTextOutW",
    "AddFontResourceA",
    "AddFontResourceW",
    "AddFontResourceExA",
    "AddFontResourceExW",
    "EnumFontFamiliesA",
    "EnumFontFamiliesW",
    "EnumFontFamiliesExA",
    "EnumFontFamiliesExW",
];

/// atlas 对象挂点（IGxuFontGlyph.cpp：atlas 指针在 this+0x54）。
pub const ATLAS_PTR_OFF: u32 = 0x54;
/// atlas 字段：宽。
pub const ATLAS_WIDTH_OFF: u32 = 0x4c;
/// atlas 字段：高。
pub const ATLAS_HEIGHT_OFF: u32 = 0x50;
/// atlas 字段：深。
pub const ATLAS_DEPTH_OFF: u32 = 0x54;
/// atlas 字段：位图数据。
pub const ATLAS_DATA_OFF: u32 = 0x58;
/// 字形 metrics ×0.015625=1/64（TrueType 26.6 定点→float）。
pub const GLYPH_METRICS_SCALE: f32 = 1.0 / 64.0;

/// GLYPHBITMAPDATA TSHashTable RTTI 三址（引擎自有字形位图哈希表）。
pub const GLYPHBITMAPDATA_RTTI: [u32; 3] = [0x6fb7_df90, 0x6fb7_e078, 0x6fb7_e174];

/// `truetype` 死串 VA（.text abs32 引用=0——不构成内嵌 FreeType 的证据；
/// 来源未决⑤：版本资源/调试残留两候选）。
pub const TRUETYPE_STR_VA: u32 = 0x6fa6_2ee4;

/// CGxFont 创建入口（`Ordinal_401(0x2c8,"_AUCGxFont_")`；E-0096 未决②收口体）。
pub const CGXFONT_CREATE_FN: u32 = 0x6f0c_ebd0;
/// CGxFont 键装载体（键 `sprintf` 格式表 DAT_6f95193c → +0xac；像素高钳
/// ≤0x20 → +0xa4；face 装载链起点）。
pub const CGXFONT_KEY_LOAD_FN: u32 = 0x6f0d_a530;
/// face 装载编排体——E-0150 汇编级收口（267B/18 块：查缓存→Storm 开档整读→
/// FT_Select_Charmap(UNICODE)→池分配→ctor→名字注册→池登记；编排详注见末段）。
pub const FACE_LOAD_FN: u32 = 0x6f0e_1bd0;
/// face 装载内层体——E-0150 定性=**face 度量初始化**（像素高钳/em→像素缩放；
/// 语义常量见末段 [`FACE_METRIC_INIT_FN`]，同 VA 双名：本名保留供 E-0128
/// band_bodies 域断言引用）。
pub const FACE_LOAD_INNER_FN: u32 = 0x6f0e_1200;
/// 字形装载体（IGxuFont.h；被调=atlas 物化体）。
pub const GLYPH_LOAD_FN: u32 = 0x6f0d_9360;
/// atlas 物化体（IGxuFontGlyph.cpp:0x6c/0x95；atlas this+0x54 + metrics ×1/64）。
pub const ATLAS_MATERIALIZE_FN: u32 = 0x6f0e_2b10;
/// 字形 run 顶点收尾体（遍历页面表逐 run 逐顶点加原点 {this+0x34,+0x38}；
/// 旗标 +0x70&0x80 时 z 偏 -1.0=斜体切变尾处理）。
pub const GLYPH_RUN_VERTEX_FN: u32 = 0x6f0d_6650;
/// 字宽计量体（缓存查 FUN_6f0ddeb0/建项 FUN_6f0dc2e0；缩放 +0x1c4）。
pub const GLYPH_WIDTH_FN: u32 = 0x6f0d_76d0;
/// [`GLYPH_WIDTH_FN`] 体内的 locale 旗标读者址（E-0096 七读者集第八位）。
pub const GLYPH_WIDTH_LOCALE_READER_VA: u32 = 0x6f0d_77ae;
/// kerning 对查询体（key=char1<<16|char2，双哈希 {this+0x38,+0x40}）。
pub const GLYPH_KERNING_FN: u32 = 0x6f0d_7870;
/// 字形缓存槽获取/逐出体（8 页槽 {this+0x1c8, stride 0x20}；满则逐出；
/// `Ordinal_401(0x5c,"GxuFontUtil.cpp",0x683)` 节点分配）。
pub const GLYPH_CACHE_SLOT_FN: u32 = 0x6f0d_d110;
/// 字形缓存页槽数。
pub const GLYPH_CACHE_PAGES: u32 = 8;
/// 字形缓存页槽步进。
pub const GLYPH_CACHE_PAGE_STRIDE: u32 = 0x20;
/// CGxString 池获取体（`Ordinal_401(0x8c,"_AUCGxString_")`）。
pub const CGXSTRING_POOL_FN: u32 = 0x6f0d_94f0;
/// CGxString 全局池（空/非空双分支）。
pub const CGXSTRING_POOL_ADDR: u32 = 0x6fbb_6594;

/// GetACP→charset 查表；表外返回 `None`（调用方走 [`FALLBACK_STOCK_OBJECT`] 回退）。
pub fn charset_for_acp(acp: u32) -> Option<u32> {
    CHARSET_BY_ACP
        .iter()
        .find(|(a, _)| *a == acp)
        .map(|(_, c)| *c)
}

/// 按 GDI 导入名取消费体 VA 列表（逆表直查；无消费者=死导入——
/// E-0128 定案 GDI32 25 无死导入，恒非空）。
pub fn gdi_consumers_of(name: &str) -> Option<&'static [u32]> {
    GDI_SLOT_CONSUMERS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, fns)| *fns)
}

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

// ============================================================================
// E-0111 修饰文法逐码点解析（追加段，2026-11-13 P1 前端实装班续班·线二消费刀，
// 纯消费零新 E-ID）：
//
// 定案（docs/evidence/e0111.md 增补段 事实①④ + evidence/summaries/
// e0111-render-modifiers.txt 断言 198/198 双跑同哈希）：逐字符解析函数=
// FUN_6f0d8780（GxuFontUtil 带，全引擎唯一共享解析器，E8 普查恰 11 caller/9
// 函数），UTF-8 码点读取=FUN_6f0501a0（-1=串尾）。返回码五类：
// 0=|c 色设（FUN_6f029c80(0xff,b1,b2,b3) 打包 0xAARRGGBB——首对 AA 校验后
// 弃用、本层 alpha 恒 ff，他层无重放已证＝e0111 增补未决 a 收口）、1=|r 复
// 位、2=行断（裸 \n、\r、\r\n、|n/|N）、3=|| 转义、4=普通字符；畸形 |c（剩
// 余<10 或 4 对 hex 任一非法）→'|' 字面回退、后续按普通文本重解析**无吞字**。
//
// 容忍语义（事实②）：未闭合 |C<8hex> 色态持续到本布局块行尾、染色非吞字；
// 布局逐行执行、每行以基色（ctx+0x88）重启、换行后色不跨行延续；行首换行
// 吞除（首 token 探测返 2=跳过并上移一行）。旗标门：IGNORECOLORCODES→
// |c/|C/|r/|R 全字面 '|' 回退、IGNORENEWLINES→|n/|N 字面回退，裸 \n/\r 在
// 转义分派**之前**判行断、不受该旗标门控；转义分派整门=!(colorDisable &&
// newlineDisable)——双旗标同置时连 `||` 也字面。
//
// 本段无门（非 fontraster）：默认档发射面（render::frameui）与栅格门内
// layout_markup（font::raster）共用同一转录，状态机只写一份。第二源对合：
// E-0125 消费点实录聊天色码格式串 `|CFFFED312%s:|R %s`
// （crate::glue::cases::CHAT_COLOR_FORMAT，tests/glue_cases_e0144.rs 同锚）。
//
// 行高/行进沿留口径刷新（2026-11-13 线E-1 消费刀）：原「FUN_6f0d0310 体
// 未取证、行进值不落码不猜」由 **E-0224 事实①〔问③〕** 闭合——行高等价形
// =[`markup_line_height`]（无门）、四件=font::raster::line_metrics（栅格门）、
// 发射面缺省接线=render::frameui::text_markup_quads_e0224（显式 line_advance
// 入参保留为覆写）。断行规则同步升级=E-0224 事实④ 原版形（markup_walk 档
// 注）；顶点色发射层 alpha 恒基色=E-0224 事实③ 精化（两层并立）。
// ============================================================================

/// 逐码点解析返回码五类（FUN_6f0d8780 返回码 0/1/2/3/4 的一一对合；`End`=
/// FUN_6f0501a0 串尾 -1，非五返码成员、为解析器停机面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkupToken {
    /// 返码 0：`|c`/`|C` 色设——0xFFRRGGBB 打包（首对 AA 已校验后弃用，
    /// alpha 恒 0xff；E-0111 增补未决 a 无重放定案）。
    ColorSet(u32),
    /// 返码 1：`|r`/`|R` 色复位（回到基色 ctx+0x88）。
    ColorReset,
    /// 返码 2：行断（裸 `\n`、`\r`、`\r\n`、`|n`/`|N`；`\r\n` 计一次、消耗 2）。
    LineBreak,
    /// 返码 3：`||` 转义（产出单字面 `|`）。
    Escape,
    /// 返码 4：普通字符（UTF-8 码点；含畸形 `|c` 的 `|` 字面回退产出）。
    Char(char),
    /// 串尾（FUN_6f0501a0 -1）。
    End,
}

/// 修饰文法逐码点解析器（FUN_6f0d8780 的忠实转录；单步推进=一次 `next_token`，
/// 消耗计数出参=EDX 字节数，颜色出参随 [`MarkupToken::ColorSet`] 承载）。
///
/// 状态无关性（E-0111 转录边界）：token 边界不依赖当前色值——色值只影响
/// 顶点色，由消费方（[`markup_walk`]）在行重启时重置；本解析器只管位置。
#[derive(Debug, Clone)]
pub struct MarkupParser<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> MarkupParser<'a> {
    /// 以原文建解析器。
    pub fn new(text: &'a str) -> Self {
        Self { text, pos: 0 }
    }

    /// 未消费余文（畸形回退后「后续按普通文本重解析」的观察面）。
    pub fn rest(&self) -> &'a str {
        &self.text[self.pos..]
    }

    /// 当前字节位（E-0224 事实④ 词首站回退用：续行重解析位——FUN_6f0d8e40 回退分支
    /// 把扫描器拨回站偏移 local_18 后自词首重扫；仅消费方走查面使用）。
    pub fn byte_pos(&self) -> usize {
        self.pos
    }

    /// 拨至字节位（E-0224 事实④ 断点回退面；`pos` 必须落在字符边界上——消费方以
    /// 本解析器记录的 token 起始位回拨，恒为边界）。
    pub fn seek(&mut self, pos: usize) {
        assert!(pos <= self.text.len() && self.text.is_char_boundary(pos));
        self.pos = pos;
    }

    /// 单步推进（返码五类 + 消耗字节数）。
    ///
    /// `color_disable`=IGNORECOLORCODES 合成位、`newline_disable`=
    /// IGNORENEWLINES 合成位（[`markup_disables`] 两级位链产物）。
    pub fn next_token(
        &mut self,
        color_disable: bool,
        newline_disable: bool,
    ) -> (MarkupToken, usize) {
        // 拷出 &'a str（Copy，不借 self）——后续只动 pos。
        let rest: &'a str = self.text;
        let cur = &rest[self.pos..];
        // 裸 \n/\r 在转义分派之前判行断（E-0111 事实②），不受旗标门控。
        let first = match cur.chars().next() {
            None => return (MarkupToken::End, 0),
            Some(c) => c,
        };
        if first == '\n' {
            self.pos += 1;
            return (MarkupToken::LineBreak, 1);
        }
        if first == '\r' {
            // \r 吞后随 \n（\r\n 计一次行断、消耗 2）。
            if cur[1..].starts_with('\n') {
                self.pos += 2;
                return (MarkupToken::LineBreak, 2);
            }
            self.pos += 1;
            return (MarkupToken::LineBreak, 1);
        }
        if first == '|' && !(color_disable && newline_disable) {
            // 次字符 switch（'|' 与后续 token 均为 ASCII，字节切片安全）。
            let bytes = cur.as_bytes();
            let second = bytes.get(1).copied();
            match second {
                // |c/|C 色设：仅当 colorDisable==0；总长 10（'|'+'c'+8hex），
                // 剩余<10 或任一 hex 非法 → '|' 字面回退（消耗 1，无吞字）。
                Some(b'C') | Some(b'c') if !color_disable => {
                    if bytes.len() >= 10 && bytes[2..10].iter().all(u8::is_ascii_hexdigit) {
                        let hex = |b: u8| -> u32 {
                            (b as char).to_digit(16).expect("is_ascii_hexdigit 已验")
                        };
                        let aa = hex(bytes[2]) * 16 + hex(bytes[3]);
                        let rr = hex(bytes[4]) * 16 + hex(bytes[5]);
                        let gg = hex(bytes[6]) * 16 + hex(bytes[7]);
                        let bb = hex(bytes[8]) * 16 + hex(bytes[9]);
                        // 首对 AA 校验后弃用、FUN_6f029c80(0xff,RR,GG,BB)
                        // 打包——alpha 恒 0xff（E-0111 增补段）。
                        let _ = aa;
                        let packed = 0xFF00_0000 | (rr << 16) | (gg << 8) | bb;
                        self.pos += 10;
                        return (MarkupToken::ColorSet(packed), 10);
                    }
                    self.pos += 1;
                    return (MarkupToken::Char('|'), 1);
                }
                // |n/|N 行断：仅当 newlineDisable==0；剩余<2 → 字面。
                Some(b'N') | Some(b'n') if !newline_disable => {
                    if bytes.len() >= 2 {
                        self.pos += 2;
                        return (MarkupToken::LineBreak, 2);
                    }
                    self.pos += 1;
                    return (MarkupToken::Char('|'), 1);
                }
                // |r/|R 复位：仅当 colorDisable==0；剩余<2 → 字面。
                Some(b'R') | Some(b'r') if !color_disable => {
                    if bytes.len() >= 2 {
                        self.pos += 2;
                        return (MarkupToken::ColorReset, 2);
                    }
                    self.pos += 1;
                    return (MarkupToken::Char('|'), 1);
                }
                // || 转义（返码 3；分派门已过即生效——单旗标下仍转义）。
                Some(b'|') => {
                    self.pos += 2;
                    return (MarkupToken::Escape, 2);
                }
                // 其余/被禁用分支：'|' 字面、消耗 1——后续按普通文本重解析，
                // 无吞字（E-0111 事实①）。
                _ => {
                    self.pos += 1;
                    return (MarkupToken::Char('|'), 1);
                }
            }
        }
        // 普通字符：一个 UTF-8 码点（FUN_6f0501a0）。
        let len = first.len_utf8();
        self.pos += len;
        (MarkupToken::Char(first), len)
    }
}

/// FDF FontFlags 位集 → 解析器双禁用（E-0188 ⑥ 两级位重映射链消费：
/// [`FONTFLAGS_TO_ENGINE`] → [`ENGINE_TO_LAYOUT`]，合成位
/// IGNORECOLORCODES→0x800 禁色、IGNORENEWLINES→0x1000 禁行断；
/// E-0111 事实④「合成：三消费面测/发处逐位与」）。返回
/// `(color_disable, newline_disable)`。
pub fn markup_disables(font_flags: u32) -> (bool, bool) {
    let layout = markup_layout_bits(font_flags);
    ((layout & 0x800) != 0, (layout & 0x1000) != 0)
}

/// FDF FontFlags 位集 → 单行即止（NOWRAP：E-0111 事实④「引擎位 2=NOWRAP
/// 单行即止 FUN_6f0d7e30 &2 break」；链 0x1→0x40→布局位 2）。
pub fn markup_nowrap(font_flags: u32) -> bool {
    markup_layout_bits(font_flags) & 2 != 0
}

/// FDF FontFlags 位集 → FIXEDCOLOR（E-0224 事实③ 引擎位 8：发射前基色预填全部页
/// 色数组、`|c`/`|r` 惰性——FUN_6f0da870 `uVar18=this+0x70&8` 门；链
/// 0x10→0x400→布局位 8）。
pub fn markup_fixedcolor(font_flags: u32) -> bool {
    markup_layout_bits(font_flags) & 8 != 0
}

/// FDF FontFlags 位集 → FIXEDSIZE（E-0224 事实① 引擎位 4：FUN_6f0da630 行高源切
/// 帧高链 vs 面像素高；链 0x8→0x200→布局位 4——行高源切换由调用方以
/// [`markup_line_height`] 入参承载，本谓词仅供消费方判别）。
pub fn markup_fixedsize(font_flags: u32) -> bool {
    markup_layout_bits(font_flags) & 4 != 0
}

/// 两级位表链端（E-0188 ⑥：FDF 位→引擎复合位→布局位）。
fn markup_layout_bits(font_flags: u32) -> u32 {
    let mut engine = 0u32;
    for (src, dst) in FONTFLAGS_TO_ENGINE {
        if font_flags & src != 0 {
            engine |= dst;
        }
    }
    let mut layout = 0u32;
    for (src, dst) in ENGINE_TO_LAYOUT {
        if engine & src != 0 {
            layout |= dst;
        }
    }
    layout
}

/// 行高（E-0224 事实① 重建侧等价形）：`行高 = max(帧高链值, 2.0/全局 Y 缩放)`
/// ——FUN_6f0da630 写站 `ctx+0x1c = max(ctx+0x18, 2.0/DAT_6fbbd358)`；帧高链值
/// =槽66 FUN_6f0999d0 形（帧字号 +0x34 直取→字体柄→父链→默认表），FIXEDSIZE
/// （引擎位 4）时改取面像素高/缩放（FUN_6f0cf000 等价值）——由调用方入参承载。
pub fn markup_line_height(frame_height: f32, y_scale: f32) -> f32 {
    frame_height.max(2.0 / y_scale)
}

/// 0xFFRRGGBB 打包色 → `[r,g,b,a]` 0..1（alpha=0xff→1.0；E-0111 解析层
/// alpha 恒 ff、无重放——顶点色 alpha 位语义按档内定案）。
pub fn unpack_markup_color(packed: u32) -> [f32; 4] {
    [
        ((packed >> 16) & 0xFF) as f32 / 255.0,
        ((packed >> 8) & 0xFF) as f32 / 255.0,
        (packed & 0xFF) as f32 / 255.0,
        1.0,
    ]
}

/// markup 行对齐三态（E-0217 事实② this+0x68：0=左/1=中 宽×0.5 取负/
/// 2=右 −宽；TEXTBLOCK 壳 bit0/1/2→水平 0/1/2 同值域，事实①）。
///
/// 与 `font::raster::Align`（`fontraster` 门内既有面）同证据形；本枚举为
/// 无门面，供默认档发射面（render::frameui）与栅格门内 layout_markup 共用，
/// **不改动既有 raster::Align**。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkupAlign {
    /// 0=左。
    Left = 0,
    /// 1=中（宽×0.5 取负）。
    Center = 1,
    /// 2=右（−宽）。
    Right = 2,
}

impl MarkupAlign {
    /// 行起点 x 偏移（E-0217 事实②对齐支：左 0/中 −宽×0.5/右 −宽）。
    pub fn start_x(self, line_width: f32) -> f32 {
        match self {
            MarkupAlign::Left => 0.0,
            MarkupAlign::Center => -line_width * 0.5,
            MarkupAlign::Right => -line_width,
        }
    }
}

/// 行内一个带色字符（顶点色=E-0111 已证染色语义；`x`/`advance` 为消费方
/// 度量源供给的行内笔位——本面不产度量）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarkupRowChar {
    /// 字符（Escape/字面回退产出 `'|'` 同为普通字符承载）。
    pub ch: char,
    /// 顶点色 `[r,g,b,a]` 0..1（行基色重启语义已应用）。
    pub color: [f32; 4],
    /// 行内笔位 x（前序 advance 累计；未含对齐偏移）。
    pub x: f32,
    /// 本字符 advance（消费方度量源值；本面只累计不产值）。
    pub advance: f32,
}

/// 一行 markup 布局产物（宽度断行/显式断行后的发射行；行进值不在本面——
/// 未决沿留见段首注记）。
#[derive(Debug, Clone, PartialEq)]
pub struct MarkupRow {
    /// 行内带色字符序（空行=空 Vec；空行也计行进——y 索引面）。
    pub chars: Vec<MarkupRowChar>,
    /// 行宽（=advance 累计）。
    pub width: f32,
}

/// markup 感知逐码点行布局走查（E-0111 事实①② + E-0224 事实④ 断点偏好/E-0224 事实③
/// 顶点色链的单次转录；度量源与发射由调用方注入，故默认档/栅格门共用同一份
/// 状态机面）。
///
/// 逐规则（E-0111 在案定案 + E-0224 事实④ 升级，2026-11-13 线E-1 消费刀）：
/// - 行首换行吞除（E-0111 事实②，首 token 探测返 2=跳过）；宽断后的续行
///   另有**行首空白前瞻吞除**（E-0224 事实④ FUN_6f0d8e40 尾分支——FUN_6f0501a0
///   原始码点连续 iswspace 一次吞过；仅硬切路径 `bVar3` 门内生效）。
/// - 显式断行/宽度断行均结束当前行，**每行以基色重启**（ctx+0x88，色不跨行；
///   词首站回退的续行经解析器回拨重扫——色态自基色重放，E-0224 事实③ 行重启）。
/// - 未闭合 `|C<8hex>` 色态持续到行尾、染色非吞字；**`|c` 顶点色=新 RGB +
///   基色 alpha**（E-0224 事实③：alpha 字节恒取基色 ctx+0x2f，`CONCAT13` 覆写；
///   E-0111「解析层 alpha 恒 ff」为解析面事实，发射面按基色链）。
/// - **FIXEDCOLOR**（[`markup_fixedcolor`]，引擎位 8）：`|c`/`|r` 惰性、
///   全行顶点色恒基色（FUN_6f0da870 `&8` 门——发射前基色预填全部页色数组）。
/// - 宽度断行（E-0224 事实④ FUN_6f0db5c0/6f0d8e40/6f0d8d80 原版形，非 CJK 路径
///   `DAT_6fbbd35c==0`，FRIZQT 西文语料）：
///   - 测宽预算**含首超字符**（db5c0 顶部 `pcVar8 += local_24` 先于宽度检查、
///     溢出分支零回退）——硬切行可超 `max_width` 至多一字符步进；
///   - 词首站记录：非空白→空白迁移站（`iswspace(cur) && !prev_ws`，站=ws
///     串首字符位；字面空格 0x20 另置 `bVar3`——仅 0x20 置位，其余空白不置）；
///   - 首超后**词首站回退**：预算尾非空白 ∧ 见过字面 0x20 ∧ ¬NOWRAP（复合
///     位 0x40 门禁）三条件齐 → 行=站前缀（解析器回拨至站、续行自词首重扫，
///     站起 ws 串被前瞻吞除）；任一不满足 → 硬切（预算含首超字符并入行）；
///   - 断行行（宽度断+显式断）**尾随空白裁**（FUN_6f0d8d80：尾随 iswspace
///     串裁除）；末行（整串恰容）不裁不吞（d6e10 `local_10==strlen` 分支）；
///   - NOWRAP（[`markup_nowrap`]）→ 回退门禁+首行发射后即止（d7e30 &2）。
/// - 文本耗尽/全断行 → 不再产行（空文零行；行尾 End 不产空尾行）。
/// - 边角注记：引擎回退吞除用原始码点读（裸 `\n` 亦按 iswspace 吞）；重建侧
///   行断 token 统一交 E-0111 行首吞除面（回退站后紧跟 `|n` 产空行 vs 重建侧
///   吞除——边角差异沿留）；宽度比较 ±0.5 表值（DAT_6f9517c0）未 dump，取无
///   松差比较。
///
/// `advance_of` 为字符度量源（栅格缓存/provider advance）；`on_row` 逐发射
/// 行回调（含空行——空行计行进，消费方据此排 y）。
pub fn markup_walk(
    text: &str,
    font_flags: u32,
    base_color: [f32; 4],
    max_width: f32,
    advance_of: &mut dyn FnMut(char) -> f32,
    on_row: &mut dyn FnMut(&MarkupRow),
) {
    let (color_disable, newline_disable) = markup_disables(font_flags);
    let nowrap = markup_nowrap(font_flags);
    let fixedcolor = markup_fixedcolor(font_flags);
    let mut parser = MarkupParser::new(text);
    // 字节位镜像（token 起始位记录供词首站回拨；seek 后同步）。
    let mut byte_cursor = 0usize;
    // 宽断后续行行首空白吞除门（E-0224 事实④ d8e40 尾分支 bVar3 路径）。
    let mut swallow_leading_ws = false;
    'rows: loop {
        // 行首换行吞除（E-0111，首 token 探测）。
        let mut first = {
            let t = parser.next_token(color_disable, newline_disable);
            byte_cursor += t.1;
            t
        };
        while first.0 == MarkupToken::LineBreak {
            first = {
                let t = parser.next_token(color_disable, newline_disable);
                byte_cursor += t.1;
                t
            };
        }
        // 宽断后行首空白前瞻吞除（E-0224 事实④：吞连续 iswspace 一次；行断 token
        // 不在吞除内——交上行换行吞除/行循环空行面）。
        if swallow_leading_ws {
            swallow_leading_ws = false;
            while let MarkupToken::Char(c) = first.0 {
                if !c.is_whitespace() {
                    break;
                }
                first = {
                    let t = parser.next_token(color_disable, newline_disable);
                    byte_cursor += t.1;
                    t
                };
            }
        }
        if matches!(first.0, MarkupToken::End) {
            // 文本耗尽（含吞除耗尽）：未开行不产行。
            return;
        }
        // 行内状态（E-0224 事实④ FUN_6f0d8e40 扫描态：bVar3/local_14/local_18/local_20）。
        let mut row: Vec<MarkupRowChar> = Vec::new();
        let mut pen = 0.0f32;
        let mut color = base_color;
        let mut saw_space = false; // bVar3：字面空格 0x20（其余空白不置）。
        let mut prev_ws = false; // local_14：前一非色 token 是否 iswspace。
                                 // 词首站：(行内字符序, token 起始字节位)——非空白→空白迁移站，末站胜。
        let mut station: Option<(usize, usize)> = None;
        let mut pending = Some(first);
        loop {
            let (tok, consumed) = match pending.take() {
                Some(t) => t,
                None => {
                    let t = parser.next_token(color_disable, newline_disable);
                    byte_cursor += t.1;
                    t
                }
            };
            let tok_start_byte = byte_cursor - consumed;
            match tok {
                MarkupToken::End => {
                    // 文本耗尽：仅当行内有字符才产尾行（末行不裁不吞——
                    // d6e10 整串恰容分支无 d8d80/d8e40）。
                    if !row.is_empty() {
                        on_row(&MarkupRow {
                            chars: std::mem::take(&mut row),
                            width: pen,
                        });
                    }
                    return;
                }
                MarkupToken::LineBreak => {
                    // 显式断行结束当前行（空行也发射——行进索引面）；行内容
                    // 尾随空白裁（E-0224 事实④ d6e10 编排对断行行恒过 d8d80）。
                    {
                        let end = row.len();
                        emit_row(on_row, &mut row, &mut pen, end);
                    }
                    if nowrap {
                        return;
                    }
                    continue 'rows; // → 行首吞除循环（色随行重启）。
                }
                MarkupToken::ColorSet(packed) => {
                    if !fixedcolor {
                        // E-0224 事实③：RGB 新值 + alpha 恒基色（ctx+0x2f 覆写）。
                        let mut c = unpack_markup_color(packed);
                        c[3] = base_color[3];
                        color = c;
                    }
                    // FIXEDCOLOR：|c 惰性（FUN_6f0da870 &8 门内不更新色槽）。
                }
                MarkupToken::ColorReset => {
                    if !fixedcolor {
                        color = base_color; // 复位=基色（ctx+0x2c）。
                    }
                }
                MarkupToken::Escape | MarkupToken::Char(_) => {
                    let ch = match tok {
                        MarkupToken::Escape => '|', // || → 单字面 '|'（返码 3）。
                        MarkupToken::Char(c) => c,
                        _ => unreachable!("上分支已分派"),
                    };
                    let advance = advance_of(ch);
                    if pen + advance > max_width {
                        // 首超（预算=row+ch，E-0224 事实④ db5c0 非 CJK 顶部推进）。
                        if saw_space && !ch.is_whitespace() && !nowrap {
                            // 词首站回退：行=站前缀，解析器回拨至站、续行自
                            // 词首重扫（色态自基色重放）。
                            let (s_idx, s_byte) =
                                station.expect("saw_space ⇒ 行内已置过空白 ⇒ 站已记");
                            emit_row(on_row, &mut row, &mut pen, s_idx);
                            parser.seek(s_byte);
                            byte_cursor = s_byte;
                            swallow_leading_ws = true;
                            continue 'rows;
                        }
                        // 硬切：预算含首超字符并入行（E-0224 事实④ 溢出分支零回退）；
                        // 尾随空白裁后发射，续行行首空白吞除门=bVar3（bVar3 假
                        // 时引擎无吞——d8e40 尾 `if (bVar3)` 门）。
                        row.push(MarkupRowChar {
                            ch,
                            color,
                            x: pen,
                            advance,
                        });
                        pen += advance;
                        let swallow = saw_space || ch == ' ';
                        {
                            let end = row.len();
                            emit_row(on_row, &mut row, &mut pen, end);
                        }
                        if nowrap {
                            return;
                        }
                        swallow_leading_ws = swallow;
                        continue 'rows;
                    }
                    // 放置（E-0224 事实④ d8e40 扫描态转录）。
                    if ch == ' ' {
                        saw_space = true; // bVar3：仅字面 0x20。
                    }
                    if ch.is_whitespace() && !prev_ws {
                        // 非空白→空白迁移站（站=ws 串首字符位，末站胜）。
                        station = Some((row.len(), tok_start_byte));
                    }
                    prev_ws = ch.is_whitespace();
                    row.push(MarkupRowChar {
                        ch,
                        color,
                        x: pen,
                        advance,
                    });
                    pen += advance;
                }
            }
        }
    }
}

/// 行发射辅助：`end` 前缀上界（全长=整行；词首站回退面=站前缀）+ 尾随空白
/// 裁（FUN_6f0d8d80：尾随 iswspace 串裁除，宽度随裁点收缩）；发射后清行、
/// pen 归零（行重启由调用方 `continue 'rows` 承载）。
fn emit_row(
    on_row: &mut dyn FnMut(&MarkupRow),
    row: &mut Vec<MarkupRowChar>,
    pen: &mut f32,
    end: usize,
) {
    let end = end.min(row.len());
    let mut keep = end;
    // d8d80 尾随空白裁：自尾向前裁尾随 iswspace 串。
    while keep > 0 && row[keep - 1].ch.is_whitespace() {
        keep -= 1;
    }
    let width = if keep == 0 {
        0.0
    } else {
        row[keep - 1].x + row[keep - 1].advance
    };
    let chars: Vec<MarkupRowChar> = row.drain(..end).take(keep).collect();
    on_row(&MarkupRow { chars, width });
    *pen = 0.0;
}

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
