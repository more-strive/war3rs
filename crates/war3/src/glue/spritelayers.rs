//! 主菜单全屏背景层：CGlueMgr 代码建帧三层精灵帧（E-0233，2026-11-15）。
//!
//! 证据链（全部已登记，本模块零新取证）：
//! - **E-0004/E-0124①**：FUN_6f2c2d10 按需建三层 **CSpriteFrame**（体全文
//!   `evidence/summaries/e0004-gluemgr-funcs.txt`）——`Ordinal_401(0x1b0,
//!   "…Glue/CGlueMgr.cpp",{0x2ac,0x2d8,0x2e5})` 分配→`FUN_6f0a2c20(glue,0,0)`
//!   基构造（parent=CGlueMgr）→存 `this+{0x190,0x194,0x198}`→
//!   `Ordinal_578("%s_V%d",基名,DAT_6fb592f0)`→`FUN_6f324ad0` 解析→
//!   **虚调槽58 (0xe8)(名柄,param_2,param_3)** 安装。
//! - **E-0134②/E-0147②**：槽58=内容安装面（HSPRITEUBER 池 CSpriteUber_+
//!   tokenizer+魔数分派回调→this+0x174/0x178 数组挂接；param_3 即
//!   FUN_6f765130 魔数分派回调，仅 Background 传入）。
//! - **E-0233①**：资源身份闭合——注册表键空间=war3skins.txt 键
//!   （E-0156②/E-0183①），生效档 [Default] `GlueSpriteLayer{Background,
//!   TopLeft,TopRight}_V{0,1,1Beta}` 全部解析到 **MDL 模型**（Background=
//!   MainMenu3D 主菜单 3D 场景/TopLeft·TopRight=角部装饰板；字面 .mdl 全档
//!   MISS、.mdx 变体在档 MDLX=E-0183③ 现象族，产品侧不实现替换推断）。
//!   版本源 `DAT_6fb592f0`：回放嗅探（E-0039）∪档案探测合并（E-0138，
//!   War3x.mpq 在档→1）——**调用方显式供给，本模块不解释 ROC/TFT**。
//! - **E-0233③**：绘制序——清屏 0xff000000（E-0022/E-0142）→ CGlueMgr 槽11
//!   渲染覆写 FUN_6f2d8110（守卫 `this+0x190`=Background 层在场→FUN_6f76f960/
//!   9b0 精灵渲染+DAT_6fbe559c 门 3D 姿态带→转发基类）→基槽11 自身背板→
//!   子链遍历（当前屏帧=按钮/边框/文字）；槽9「绘制三元组先于子链」=
//!   E-0216①。**E-0277⑦ 精化（2026-11-18 消费刀）**：槽11 与子链之间经
//!   **槽12 覆写 thunk FUN_6f2d7e50**（CSpawn 单例懒建 FUN_6f766840→
//!   FUN_6f76b420 spawn 记录带遍历：0xf=60B 步记录{flags@+0x38}非空∧
//!   bit0∧bit2→FUN_6f139190 模型节点递归渲染——角层模型带绘制站）→
//!   **槽13=基类无覆写**（0x6f0a2270=CFrame 族基）→子链遍历（帧树）。
//!   即 **Background→角层模型带→帧树** 三段序，槽位序即绘制序
//!   （[`CTITLE_DRAW_ORDER`]）。
//!
//! **模型解析面（E-0235 刀1..12 已落码）**：三层内容全为 MDLX 模型，
//! [`load_layer_asset`] 产出结构化解析产物（`MdlxModel`）；渲染面（视口/
//! 绘制序/帧 alpha→像素映射）未证不发射 quad、不用纯色/生成图替代；
//! CModelCinematic 模式驱动面（E-0124③/E-0147⑥）另行 Pending。
//!
//! **三层实例与装载（2026-11-18 增补刀）**：[`SpriteLayerSet`] 镜像
//! FUN_6f2c2d10 的 CGlueMgr 域三层——每层独立幂等门（`this+{0x190,0x194,
//! 0x198}==0`）、尾段显隐统一施加；[`load_layer_asset`] 消费 E-0235⑧ 装载
//! 分派体（`.mdl` 尾字符改写 `'x'`→`.mdx` 优先开档、失败还原原名重开）；
//! [`layer_frame_eval`] 消费 E-0235⑤/E-0140③/E-0222③（bd750 子填父形=层帧
//! SetAllPoints 到宿主布局子基 glue+0xb4——默认双锚槽 0/8→求值=宿主矩形）。
//! 生命周期两写方（唯一已登记调用点）：CGlueMgr 构造尾
//! `FUN_6f2c2d10(DAT_6fbe55a8=='\0')`（-loadfile 值空→显，E-0004 ctor 摘要/
//! E-0190）；退场族 FUN_6f2e2790 `FUN_6f2c2d10(mode!=7)`（Credits mode7→隐，
//! E-0063 callsites 0x2e27d9）。E-0273③：SetScreen 体不重建层（CGlueMgr 域
//! 存续）——切屏重建不在本模块实现。
//!
//! 未决沿留（E-0233 未决 2/5）：TopLeft/TopRight 与当前屏帧的子链序；"Color"
//! 偏好读链供给源；角层像素绘制面——均归模型渲染/后续取证窗。

/// 三层初始化体 FUN_6f2c2d10（E-0004；体全文在库摘要）。
pub const FN_LAYER_INIT: u32 = 0x6f2c_2d10;
/// 三层 CSpriteFrame 分配大小（Ordinal_401(0x1b0)）。
pub const LAYER_ALLOC_SIZE: u32 = 0x1b0;
/// CSpriteFrame 基构造（parent=CGlueMgr 实参；体未逐体=E-0233 未决①）。
pub const FN_SPRITEFRAME_BASE_CTOR: u32 = 0x6f0a_2c20;
/// 槽58 内容安装面（E-0134②）。
pub const CONTENT_INSTALL_VT_OFF: usize = 0xe8;
/// 魔数分派回调（'SPL'/'FPT'/'SND'/'SPN'/'UBR' 分派；'MDL' 前缀走 else 支=
/// 0x6f133 模型回调带安装，E-0134④/E-0147⑤——三层内容全属模型支）。
pub const FN_MAGIC_DISPATCH: u32 = 0x6f76_5130;
/// 版本化名解析器（assetreg [`FN_NAME_RESOLVER`](crate::assetreg::FN_NAME_RESOLVER) 同体）。
pub const FN_NAME_RESOLVER_VA: u32 = 0x6f32_4ad0;
/// Background 层帧步长钳制 setter FUN_6f0a3930（E-0303 事实③体级：|x|<FLT_EPSILON
/// →+0x1a4=0；否则 +0x1a4=1 使能且 **+0x1a8=原值**——e0233②「1/x 写到 +0x1a8」
/// 为误读，E-0303 勘正；E-0124/E-0015 setter 族同构）。**字段语义勘正
/// （2026-12-01 M9 注记定夺，E-0303 第 70 轮增补节）：`+0x1a4`/`+0x1a8`＝
/// CSpriteFrame **帧步长钳制**使能／上限（秒）——「alpha」系字段误名；读者＝
/// CSpriteFrame 槽 11（`FUN_6f0a3680`），钳的是帧时间增量，钳后量不进模型批
/// （「不进模型亮度链」的工程结论不变——模型带零读者）。
pub const FN_ALPHA_SETTER: u32 = 0x6f0a_3930;
/// Background 层帧步长钳制上限值 0.5f（0x3f000000＝**0.5 秒**；**原值存
/// +0x1a8**，非倒数——E-0303 事实③勘正）。record-only：钳后量不进模型批
/// /亮度链（读者＝槽 11）。
pub const BACKGROUND_ALPHA: f32 = 0.5;
/// Background 层 "Color" 偏好键。**「Color 偏好 RGB 读」读法已于第 70 轮作废**
/// （e0233.md 事实②勘误：同站读链实为 `[MenuZFog]` 雾装载——E-0303 第 70 轮
/// 增补节），本键 record-only 保留（供给源=E-0233 未决⑤沿留）。
pub const BACKGROUND_COLOR_PREF_KEY: &str = "Color";
/// Background 层 3D 门 DAT_6fbe548c 两分支**序列请求**栈参（E-0304 增补六
/// 请求实参节勘正：形＝`FUN_6f186590(精灵, EDX=&ids, 栈=(个数, 旗))`——旧注
/// 「精灵态位 `FUN_6f186590(2,0x200)/(0,0)`」是把（个数,旗）读成了实参）：
/// ON（≠0）＝(个数 2, 旗 0x200)＋ids {2,4}（stand+alternate——双命中，选序体
/// 抽取）；OFF（=0）＝(个数 1, 旗 0)＋ids {2}。旗 bit0 语义见 E-0306 契约 3。
pub const BACKGROUND_GATE_ARGS_ON: (u32, u32) = (2, 0x200);
/// 角层**序列装载请求**栈参（个数, 旗）＝(1, 0)：ids {2}=stand（E-0306 事实⑧；
/// 词表命中裁定＝E-0306 增补节事实⑫⑬，2026-12-01 M9 已按此接线——
/// [`crate::menuflow::cornerseq`]）。
pub const CORNER_STATE_ARGS: (u32, u32) = (1, 0);
/// 尾段显隐虚调槽位（E-0177 极性定案：vt+0xd0=槽52 隐 / vt+0xd4=槽53 显；
/// FUN_6f2c2d10(param_1)：param_1==0→全隐，非 0→全显）。
pub const HIDE_SLOT_VA_OFF: usize = 0xd0;
pub const SHOW_SLOT_VA_OFF: usize = 0xd4;
/// CGlueMgr 槽11 渲染覆写（3D 背景分支后转发基类；体全文 e0004-gluemgr-overrides）。
pub const FN_GLUEMGR_RENDER_OVERRIDE: u32 = 0x6f2d_8110;
/// CGlueMgr 槽12 覆写 thunk（E-0277⑦：`{FUN_6f766840(); FUN_6f76b420();}`
/// ——CSpawn 单例懒建+spawn 记录带遍历渲染；角层 TopLeft/TopRight .mdx
/// 记录在此绘制=E-0274 菜单 8 模型提交链消费站）。
pub const FN_GLUEMGR_SLOT12_THUNK: u32 = 0x6f2d_7e50;
/// CSpawn 单例懒建体（FUN_6f766840；E-0274 事实⑥同锚）。
pub const FN_CSPAWN_LAZY: u32 = 0x6f76_6840;
/// spawn 记录带遍历渲染体（FUN_6f76b420：this+8 计数×this+0xc 数组，
/// 0xf=60B 步记录{flags@+0x38 dword}——非空∧bit0∧bit2→FUN_6f139190
/// 模型节点递归渲染）。
pub const FN_SPAWN_BAND_RENDER: u32 = 0x6f76_b420;
/// spawn 记录步长（60B；E-0277⑦）。
pub const SPAWN_RECORD_STRIDE_BYTES: u32 = 60;
/// CTitle 三层绘制序（E-0277⑦ 定谳：**槽位序即绘制序**——槽11 Background
/// 层精灵+3D 姿态带→槽12 CSpawn 懒建+角层模型带→槽13 基类无覆写→子链
/// 遍历（屏幕 UI 帧树））。
pub const CTITLE_DRAW_ORDER: [&str; 3] = [
    "slot11-background-sprite+3dpose",
    "slot12-cspawn-lazy+corner-model-band",
    "slot13-base-children-frame-tree",
];

use crate::fdf::layout::{
    AnchorBinding, LayoutRect, SlotQuadEval, ANCHOR_SLOT_COUNT, DEFAULT_ANCHOR_SLOTS,
};
use crate::model::MdlxModel;

/// 三层精灵帧标识（建序即声明序：Background→TopLeft→TopRight）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GlueSpriteLayerId {
    Background,
    TopLeft,
    TopRight,
}

/// 三层建序（FUN_6f2c2d10 三段 `this+{0x190,0x194,0x198}==0` 幂等建声明序）。
pub const LAYER_BUILD_ORDER: [GlueSpriteLayerId; 3] = [
    GlueSpriteLayerId::Background,
    GlueSpriteLayerId::TopLeft,
    GlueSpriteLayerId::TopRight,
];

impl GlueSpriteLayerId {
    /// 版本化名基名（`"%s_V%d"` 的 %s 侧）。
    pub fn base_name(self) -> &'static str {
        match self {
            Self::Background => "GlueSpriteLayerBackground",
            Self::TopLeft => "GlueSpriteLayerTopLeft",
            Self::TopRight => "GlueSpriteLayerTopRight",
        }
    }

    /// CGlueMgr 字段偏移（帧指针存储位）。
    pub fn glue_field(self) -> u32 {
        match self {
            Self::Background => 0x190,
            Self::TopLeft => 0x194,
            Self::TopRight => 0x198,
        }
    }

    /// 分配断言行号（Ordinal_401 第三参，CGlueMgr.cpp）。
    pub fn assert_line(self) -> u32 {
        match self {
            Self::Background => 0x2ac,
            Self::TopLeft => 0x2d8,
            Self::TopRight => 0x2e5,
        }
    }

    /// 槽58 安装 param_2（Background=0；角层=0xffffffff 替换支禁用形，
    /// E-0134② param_2≠-1 FUN_6f185810 替换支）。
    pub fn install_param2(self) -> i32 {
        match self {
            Self::Background => 0,
            _ => -1,
        }
    }

    /// 槽58 安装 param_3（仅 Background 传魔数分派回调 FUN_6f765130；角层=0）。
    pub fn install_param3(self) -> u32 {
        match self {
            Self::Background => FN_MAGIC_DISPATCH,
            _ => 0,
        }
    }

    /// flags 置位形（`piVar6[3]|=piVar6[4]|{1,}2`：Background 先 |1 再 |2，
    /// 角层仅 |2——this+0xc/+0x10 位面）。
    pub fn flags_mask(self) -> u32 {
        match self {
            Self::Background => 0x3,
            _ => 0x2,
        }
    }

    /// **序列请求**栈参 (个数, 旗)（`FUN_6f186590(精灵, EDX=&ids, 栈=(个数, 旗))`
    /// ——E-0306 事实⑦；「精灵态位」旧读法勘正见
    /// [`BACKGROUND_GATE_ARGS_ON`]／[`CORNER_STATE_ARGS`] 文档注）。
    pub fn state_args(self) -> (u32, u32) {
        match self {
            Self::Background => BACKGROUND_GATE_ARGS_ON,
            _ => CORNER_STATE_ARGS,
        }
    }

    /// Background 专属面（帧步长钳制上限 0.5 s + "Color" 键 record-only——
    /// 「偏好 RGB 读」读法第 70 轮作废，见 [`BACKGROUND_COLOR_PREF_KEY`]）。
    pub fn background_face(self) -> bool {
        matches!(self, Self::Background)
    }
}

/// 层内容解析产物。**全闭合力指向模型**（E-0233①：war3skins 键值全 .mdl 面
/// →魔数分派 else 支=0x6f133 模型回调带）；模型渲染面未实现=结构化 Pending。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpriteLayerContent {
    /// 键值路径原样（war3skins [Default] 值串；**不做 .mdx 替换**——E-0183③
    /// 产品纪律：替换站点未逐体，在档性检查走 .mdx 变体面归消费侧）。
    Model { skin_key_path: String },
    /// 注册表名 miss（含负条目——解析器两段全 miss 语义，E-0147①）。
    Miss,
}

/// 一层已装配帧（FUN_6f2c2d10 单段建+安装的运行期镜像）。
#[derive(Debug, Clone, PartialEq)]
pub struct SpriteLayerFrame {
    pub id: GlueSpriteLayerId,
    /// 版本化名（`"%s_V%d"`，DAT_6fb592f0 原样透传）。
    pub versioned_name: String,
    /// 槽58 安装 param_2。
    pub install_param2: i32,
    /// 槽58 安装 param_3。
    pub install_param3: u32,
    /// flags 置位（this+0xc/+0x10 位面）。
    pub flags_mask: u32,
    /// 序列请求栈参 (个数, 旗)（E-0306 事实⑦；见 [`GlueSpriteLayerId::state_args`]）。
    pub state_args: (u32, u32),
    /// Background 专属帧步长钳制上限 0.5 s（其余层 None=不施加）。record-only：
    /// CSpriteFrame 帧步长钳制域值，读者＝槽 11、钳后量不进模型批（E-0303
    /// 事实③＋第 70 轮增补节勘正）——渲染管线零消费点。
    pub alpha: Option<f32>,
    /// Background 专属 "Color" 键读面（record-only；「偏好 RGB 读」读法第 70 轮
    /// 作废——实为 [MenuZFog] 雾装载链，供给源=E-0233 未决⑤沿留）。
    pub color_pref: Option<&'static str>,
    /// 内容解析产物（模型面 Pending）。
    pub content: SpriteLayerContent,
    /// 尾段显隐（FUN_6f2c2d10(param_1)：true=vt+0xd4 显）。
    pub visible: bool,
}

/// 三层装配（FUN_6f2c2d10 镜像；`resolve`＝版本化名→键值串，由调用方绑定
/// assetflow/注册表产品面）。建序=[`LAYER_BUILD_ORDER`]；`version` 即
/// `DAT_6fb592f0` 原值（TFT 安装档案探测缺省 1——E-0138；回放嗅探可改写 0
/// ——E-0039；调用方供给不猜）。
pub fn build_layers<F>(version: u32, resolve: F, visible: bool) -> Vec<SpriteLayerFrame>
where
    F: Fn(&str) -> Option<String>,
{
    LAYER_BUILD_ORDER
        .iter()
        .map(|&id| {
            let versioned_name = super::versioned_name(id.base_name(), version);
            let content = match resolve(&versioned_name) {
                Some(path) => SpriteLayerContent::Model {
                    skin_key_path: path,
                },
                None => SpriteLayerContent::Miss,
            };
            SpriteLayerFrame {
                id,
                versioned_name,
                install_param2: id.install_param2(),
                install_param3: id.install_param3(),
                flags_mask: id.flags_mask(),
                state_args: id.state_args(),
                alpha: if id.background_face() {
                    Some(BACKGROUND_ALPHA)
                } else {
                    None
                },
                color_pref: if id.background_face() {
                    Some(BACKGROUND_COLOR_PREF_KEY)
                } else {
                    None
                },
                content,
                visible,
            }
        })
        .collect()
}

/// 尾段显隐槽位（param_1==0→vt+0xd0 隐；非 0→vt+0xd4 显——E-0177 极性）。
pub fn visibility_slot(param1_zero: bool) -> usize {
    if param1_zero {
        HIDE_SLOT_VA_OFF
    } else {
        SHOW_SLOT_VA_OFF
    }
}

/// MainMenuLogo 版本化基名（CMainMenu 槽55 安装面，E-0166①；与三层同为
/// war3skins 键空间模型资产——E-0233① 表）。
pub const MENU_LOGO_BASE: &str = "MainMenuLogo";

// ---------------------------------------------------------------------------
// 三层实例与装载（FUN_6f2c2d10 运行期镜像 + E-0235⑧ 装载分派体消费面）
// ---------------------------------------------------------------------------

/// 尾扩展名探针值（FUN_6f819e50：`'.'+'M'+'D'` 大小写不敏感〔&0xdf〕后
/// `'L'`→0〔.mdl〕/`'X'`→1〔.mdx〕/其他→2——E-0235⑧）。
pub const EXT_PROBE_MDL: u32 = 0;
pub const EXT_PROBE_MDX: u32 = 1;
pub const EXT_PROBE_OTHER: u32 = 2;

/// 尾扩展名探针（FUN_6f819e50 消费面）：取最后一个 `'.'` 后缀，`&0xdf`
/// 大小写不敏感比对 `M``D`，第三字符 `'L'`→0/`'X'`→1/其他→2；无 `'.'`、
/// 后缀不足三字符或前缀不符→2。
pub fn extension_probe(path: &str) -> u32 {
    let bytes = path.as_bytes();
    let Some(dot) = bytes.iter().rposition(|&b| b == b'.') else {
        return EXT_PROBE_OTHER;
    };
    let suffix = &bytes[dot + 1..];
    if suffix.len() < 3 || suffix[0] & 0xdf != b'M' || suffix[1] & 0xdf != b'D' {
        return EXT_PROBE_OTHER;
    }
    match suffix[2] & 0xdf {
        b'L' => EXT_PROBE_MDL,
        b'X' => EXT_PROBE_MDX,
        _ => EXT_PROBE_OTHER,
    }
}

/// `.mdl` 尾字符改写 `'x'`（FUN_6f81ab30：键面 `.mdl` 尾字符改写 0x78→按
/// `.mdx` 优先开档——E-0235⑧）。仅 probe==0 键面可改写；其余返回 None。
pub fn mdx_open_path(skin_key_path: &str) -> Option<String> {
    (extension_probe(skin_key_path) == EXT_PROBE_MDL).then(|| {
        let mut s = skin_key_path.to_string();
        s.pop();
        s.push('x');
        s
    })
}

/// 开档路由（FUN_6f81ab30 分派消费面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpriteLayerOpenRoute {
    /// 键面 `.mdl` 改写 `.mdx` 首开命中（E-0235⑧ 主路径——三层+Logo 语料
    /// 全走此支：字面 `.mdl` 四档全 MISS、`.mdx` 变体在档=E-0233①/E-0183③）。
    MdxRewrite,
    /// 键面 `.mdx` 直开命中（probe==1 二进制直载）。
    MdxKeyFace,
}

/// 一层资产装载结果（键解析→开档→MDLX 解析；失败分支均为结构化承载，
/// 不伪造缺省值）。
#[derive(Debug, Clone, PartialEq)]
pub enum SpriteLayerAsset {
    /// 版本化键 miss（FUN_6f324ad0 解析 miss——E-0147① 负条目两段全 miss）。
    NameMiss,
    /// 开档+MDLX 解析成功（E-0235 刀1..12 解析核产物）。
    Model {
        open_path: String,
        via: SpriteLayerOpenRoute,
        /// 开档字节数（E-0233① 四档尺寸锚的可断言面）。
        bytes_len: usize,
        model: MdlxModel,
    },
    /// `.mdx` 首开失败→键面原名重开命中（E-0235⑧ 还原支）。重开 `.mdl`
    /// 命中=文本模型面，**文法子系统未证**（E-0235 未决11）——结构化
    /// Pending 不实现解析（语料零样本：字面 `.mdl` 四档全 MISS）。
    MdlTextFace { open_path: String },
    /// 双开档失败（`.mdx` 变体与键面原名均 miss）。
    OpenMiss { mdx_path: String, key_path: String },
    /// 开档命中但 MDLX 解析失败（E-0235 装载头/分节错误面承载）。
    ParseFailed { open_path: String, error: String },
    /// 键面非 `.mdl`/`.mdx`（探针==2）——原版该分支未证，不实现不猜。
    KeyFaceUnclosed { probe: u32 },
}

/// 单层资产装载（E-0235⑧ FUN_6f81ab30 消费面；`read`=档案链开档闭包，
/// 调用方绑定覆盖序）。
pub fn load_layer_asset(
    skin_key_path: &str,
    mut read: impl FnMut(&str) -> std::io::Result<Vec<u8>>,
) -> SpriteLayerAsset {
    fn parse_binary(open_path: &str, bytes: &[u8], via: SpriteLayerOpenRoute) -> SpriteLayerAsset {
        match crate::model::parse(bytes) {
            Ok(model) => SpriteLayerAsset::Model {
                open_path: open_path.to_string(),
                via,
                bytes_len: bytes.len(),
                model,
            },
            Err(e) => SpriteLayerAsset::ParseFailed {
                open_path: open_path.to_string(),
                error: e.to_string(),
            },
        }
    }
    match extension_probe(skin_key_path) {
        EXT_PROBE_MDL => {
            let mdx_path = mdx_open_path(skin_key_path).expect("probe==0 键面必可改写");
            match read(&mdx_path) {
                Ok(bytes) => parse_binary(&mdx_path, &bytes, SpriteLayerOpenRoute::MdxRewrite),
                Err(_) => match read(skin_key_path) {
                    // 还原原名重开：命中即文本模型面（未证 Pending）。
                    Ok(_) => SpriteLayerAsset::MdlTextFace {
                        open_path: skin_key_path.to_string(),
                    },
                    Err(_) => SpriteLayerAsset::OpenMiss {
                        mdx_path,
                        key_path: skin_key_path.to_string(),
                    },
                },
            }
        }
        EXT_PROBE_MDX => match read(skin_key_path) {
            Ok(bytes) => parse_binary(skin_key_path, &bytes, SpriteLayerOpenRoute::MdxKeyFace),
            Err(_) => SpriteLayerAsset::OpenMiss {
                mdx_path: skin_key_path.to_string(),
                key_path: skin_key_path.to_string(),
            },
        },
        probe => SpriteLayerAsset::KeyFaceUnclosed { probe },
    }
}

/// 层帧布局装配（FUN_6f0bd750(+0xb4,1) 消费面，E-0235⑤/E-0140③/E-0222③）：
/// bd750 子填父形——默认双锚=**槽 0/8、id 0/8、偏移 (0,0)、relative=宿主
/// 布局子基**（glue+0xb4 域），立即失效（param_2=1）后拉取求值=宿主矩形。
/// 尺度=CLayoutFrame 构造初值 1.0f（E-0235 事实⑥）。
pub fn layer_frame_eval(host: LayoutRect) -> SlotQuadEval {
    let mut slots = [const { None }; ANCHOR_SLOT_COUNT];
    for &slot in DEFAULT_ANCHOR_SLOTS.iter() {
        slots[slot as usize] = Some(AnchorBinding {
            anchor: slot,
            offset: [0.0; 2],
            relative: Some(host),
        });
    }
    SlotQuadEval {
        slots,
        width_factor: None,
        height_factor: None,
        scale: 1.0,
    }
}

/// 一层运行期实例（FUN_6f2c2d10 单段建的镜像：帧契约+装载产物+帧矩形）。
#[derive(Debug, Clone, PartialEq)]
pub struct SpriteLayerInstance {
    /// 帧契约（安装参形/flags/状态/Background 专属面/内容键面/可见位）。
    pub frame: SpriteLayerFrame,
    /// 装载产物（E-0235⑧ 开档+E-0235 解析面）。
    pub asset: SpriteLayerAsset,
    /// 帧矩形（bd750 SetAllPoints 求值产物=宿主矩形；哨兵语义=None 沿
    /// [`SlotQuadEval::solve`] 返回形）。
    pub frame_rect: Option<LayoutRect>,
}

/// 三层集合（CGlueMgr 域镜像：每层独立幂等门 `this+{0x190,0x194,0x198}==0`，
/// 建序=Background→TopLeft→TopRight——三层绝不合并为单一背景对象）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpriteLayerSet {
    slots: [Option<SpriteLayerInstance>; 3],
}

impl SpriteLayerSet {
    /// FUN_6f2c2d10 全体镜像：按建序逐层幂等 `ensure_layer` + 尾段显隐
    /// 统一施加（`param_1==0`→全隐）。
    ///
    /// `visible_param1`=FUN_6f2c2d10(param_1) 原样。**已登记写方实参**：
    /// CGlueMgr 构造尾=`DAT_6fbe55a8=='\0'`（-loadfile 值空→显，E-0004/
    /// E-0190）；退场族 FUN_6f2e2790=`mode!=7`（Credits mode7→隐，E-0063
    /// 0x2e27d9）。重复调用幂等建不重建已建层（指针门语义），显隐每调必施
    /// （尾段循环独立于建段——退场族重建调用的可见性施加面）。
    pub fn ensure_layers(
        &mut self,
        version: u32,
        resolve: impl Fn(&str) -> Option<String>,
        mut read: impl FnMut(&str) -> std::io::Result<Vec<u8>>,
        host: LayoutRect,
        visible_param1: bool,
    ) {
        for &id in LAYER_BUILD_ORDER.iter() {
            self.ensure_layer(id, version, &resolve, &mut read, host);
        }
        self.set_visible_all(visible_param1);
    }

    /// 单层幂等建（`this+field==0` 门镜像）：已建层零变更返 false；未建层
    /// 建帧契约→键解析→开档装载→帧矩形求值，返 true。版本不复查（原版门
    /// 只查指针非空；`DAT_6fb592f0` 会话期改写不触发重建）。
    pub fn ensure_layer(
        &mut self,
        id: GlueSpriteLayerId,
        version: u32,
        resolve: impl Fn(&str) -> Option<String>,
        read: impl FnMut(&str) -> std::io::Result<Vec<u8>>,
        host: LayoutRect,
    ) -> bool {
        let idx = Self::slot_index(id);
        if self.slots[idx].is_some() {
            return false;
        }
        let versioned_name = super::versioned_name(id.base_name(), version);
        let content = match resolve(&versioned_name) {
            Some(path) => SpriteLayerContent::Model {
                skin_key_path: path,
            },
            None => SpriteLayerContent::Miss,
        };
        let asset = match &content {
            SpriteLayerContent::Model { skin_key_path } => load_layer_asset(skin_key_path, read),
            SpriteLayerContent::Miss => SpriteLayerAsset::NameMiss,
        };
        let frame = SpriteLayerFrame {
            id,
            versioned_name,
            install_param2: id.install_param2(),
            install_param3: id.install_param3(),
            flags_mask: id.flags_mask(),
            state_args: id.state_args(),
            alpha: id.background_face().then_some(BACKGROUND_ALPHA),
            color_pref: id.background_face().then_some(BACKGROUND_COLOR_PREF_KEY),
            content,
            visible: true,
        };
        self.slots[idx] = Some(SpriteLayerInstance {
            frame,
            asset,
            frame_rect: layer_frame_eval(host).solve(),
        });
        true
    }

    /// 尾段显隐循环（FUN_6f2c2d10 尾段：`param_1==0`→已建层各 vt+0xd0 隐；
    /// 非 0→vt+0xd4 显——E-0177 极性；统一施加三层，未建层无对象不施加）。
    pub fn set_visible_all(&mut self, param1_nonzero: bool) {
        for slot in self.slots.iter_mut().flatten() {
            slot.frame.visible = param1_nonzero;
        }
    }

    /// 取一层实例（未建=None）。
    pub fn layer(&self, id: GlueSpriteLayerId) -> Option<&SpriteLayerInstance> {
        self.slots[Self::slot_index(id)].as_ref()
    }

    /// 建序迭代已建层。
    pub fn built_layers(&self) -> impl Iterator<Item = &SpriteLayerInstance> {
        self.slots.iter().flatten()
    }

    /// 已建层数（0..=3）。
    pub fn built_count(&self) -> usize {
        self.slots.iter().flatten().count()
    }

    fn slot_index(id: GlueSpriteLayerId) -> usize {
        LAYER_BUILD_ORDER
            .iter()
            .position(|&x| x == id)
            .unwrap_or_else(|| panic!("未知层 id {id:?}"))
    }
}
