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
//!   E-0216①。
//!
//! **模型面 Pending（不造占位）**：三层内容全为 MDLX 模型，模型渲染面
//! （MDLX 解析/顶点/材质/动画）未实现——本模块只承载**结构化解析产物**
//! （`SpriteLayerContent::Model`）与装配契约，不发射 quad、不用纯色/生成图
//! 替代；CModelCinematic 模式驱动面（E-0124③/E-0147⑥）另行 Pending。
//!
//! 未决沿留（E-0233 未决 1/2/5）：三层帧矩形（FUN_6f0a2c20 体+锚
//! FUN_6f0bd750(glue+0xb4,1) 布局面未逐体）；TopLeft/TopRight 与当前屏帧的
//! 子链序；"Color" 偏好读链供给源——均归模型渲染/后续取证窗。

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
/// Background 层 alpha setter FUN_6f0a3930（|x|<ε→+0x1a4=0，否则 1/x→+0x1a8）。
pub const FN_ALPHA_SETTER: u32 = 0x6f0a_3930;
/// Background 层 alpha 值 0.5f（0x3f000000；×2 倒数存 +0x1a8）。
pub const BACKGROUND_ALPHA: f32 = 0.5;
/// Background 层 "Color" 偏好键（RGB 三通道读，FUN_6f02a2f0+FUN_6f18ed50×3）。
pub const BACKGROUND_COLOR_PREF_KEY: &str = "Color";
/// Background 层 3D 门 DAT_6fbe548c 两分支实参（FUN_6f186590(2,0x200)/(0,0)）。
pub const BACKGROUND_GATE_ARGS_ON: (u32, u32) = (2, 0x200);
/// 角层状态实参（FUN_6f186590(1,0)）。
pub const CORNER_STATE_ARGS: (u32, u32) = (1, 0);
/// 尾段显隐虚调槽位（E-0177 极性定案：vt+0xd0=槽52 隐 / vt+0xd4=槽53 显；
/// FUN_6f2c2d10(param_1)：param_1==0→全隐，非 0→全显）。
pub const HIDE_SLOT_VA_OFF: usize = 0xd0;
pub const SHOW_SLOT_VA_OFF: usize = 0xd4;
/// CGlueMgr 槽11 渲染覆写（3D 背景分支后转发基类；体全文 e0004-gluemgr-overrides）。
pub const FN_GLUEMGR_RENDER_OVERRIDE: u32 = 0x6f2d_8110;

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

    /// 状态实参（FUN_6f186590；Background 走 DAT_6fbe548c 门两分支）。
    pub fn state_args(self) -> (u32, u32) {
        match self {
            Self::Background => BACKGROUND_GATE_ARGS_ON,
            _ => CORNER_STATE_ARGS,
        }
    }

    /// Background 专属面（alpha 0.5f + "Color" 偏好 RGB 读）。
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
    /// 状态实参（FUN_6f186590）。
    pub state_args: (u32, u32),
    /// Background 专属 alpha（其余层 None=不施加）。
    pub alpha: Option<f32>,
    /// Background 专属 "Color" 偏好读面（供给源=E-0233 未决⑤沿留）。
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
