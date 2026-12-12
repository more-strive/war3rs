//! HUD 装配上下文与报告类型（HudAssetContext/FdfSource/HudBindReport/FirstFrameStats/HudFrameBinding/HudBindError）。
use std::path::PathBuf;

use super::stats::Slot3Census;
use crate::fdf::cframe::FrameId;
use crate::glue::ingame::Phase;

/// 缺省分辨率宽（E-0005 默认 800×600）。
/// （帧拓扑不变；`&mut` 仅为纹理性核验的档案读）。
pub const DEFAULT_WIDTH: u32 = 800;
/// 缺省分辨率高（E-0005）。
pub const DEFAULT_HEIGHT: u32 = 600;

// ─────────────────────────
// HudAssetContext：渲染资产域（与 GameSession 数据面分立）
// ─────────────────────────

/// HUD 渲染资产上下文：安装根（Game.dll+四 MPQ 语料）与分辨率。
///
/// 安装资源域不在 [`GameSession`]（对端模块的会话=地图数据面+相位机）；
/// HUD 的 FDF/纹理/引擎字面依据全在安装档，由调用方随会话供给。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HudAssetContext {
    /// 安装根（须含 Game.dll 与覆盖序四 MPQ）。
    pub install_root: PathBuf,
    /// 视口宽（像素）。
    pub width: u32,
    /// 视口高（像素）。
    pub height: u32,
    /// 活动皮肤节（裸名纹理解析域门）：`None`=门关（仅 [Default] 域，
    /// `assetflow::CustomSkinGate::Closed`）；`Some(节名)`=门开（该种族节
    /// 优先，缺键回落 [Default]——`assetreg::resolve_name` 门序）。**原版
    /// 首帧用哪一族节未证**（本地玩家种族→节的写方未取证）——本字段为
    /// 显式输入不设缺省猜测（E-0183①/E-0156② 消费面）。
    pub skin: Option<String>,
}

impl HudAssetContext {
    /// 缺省分辨率 800×600（E-0005）；皮肤门关。
    pub fn new(install_root: impl Into<PathBuf>) -> Self {
        HudAssetContext {
            install_root: install_root.into(),
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            skin: None,
        }
    }

    /// 显式分辨率覆写。
    pub fn with_resolution(mut self, width: u32, height: u32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    /// 显式活动皮肤节（裸名纹理解析域门开）。
    pub fn with_skin(mut self, skin: &str) -> Self {
        self.skin = Some(skin.to_string());
        self
    }
}

// ─────────────────────────
// 绑定报告
// ─────────────────────────

/// 一档 FDF 的装载记录（路径+生效源档案名）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FdfSource {
    /// MPQ 内路径（反斜杠原样）。
    pub path: String,
    /// 生效源档案文件名（覆盖序首中，E-0130）。
    pub source: String,
}

/// 绑定层报告（结构化缺失资源面之一）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HudBindReport {
    /// 覆盖序四档在场性（文件名序=查找序）。
    pub archives_present: Vec<(&'static str, bool)>,
    /// 成功装载的 FDF（路径+生效源）。
    pub fdf_loaded: Vec<FdfSource>,
    /// 缺失 FDF 路径（链四档全不命中）。
    pub fdf_missing: Vec<String>,
    /// 39 名中成功建树挂 arena 的数量。
    pub frames_bound: usize,
    /// 建树失败明细（帧名+原因）。
    pub frames_failed: Vec<(String, String)>,
    /// arena 内帧对象总数（含合成根；Layer 折叠不建帧）。
    pub arena_frames: usize,
    /// DIALOG 背板机制施加数（机制①②③ bind 期 ctor 模拟，e0209 消费注记五；
    /// CDialog 基构五类为期望上界——语料不变量门内实配数）。
    pub dialog_backdrops_applied: usize,
}

/// 首帧统计（结构化输出：帧数量/quad 数量/纹理数量/缺失资源）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FirstFrameStats {
    /// 绑定期快照相位（GameSession::hud_snapshot）。
    pub phase: Option<Phase>,
    /// 快照屏枚举投影。
    pub screen_enum: Option<u32>,
    /// CGameUI 是否已构造（lifecycle.ui_built；false=发射集不发射，§13 实测
    /// 构造发生在装载屏期内——首帧发射的时序前置）。
    pub ui_built: bool,
    /// 发射集（[`FIRST_FRAME_EMISSION`] 实际走查成员）。
    pub emission: Vec<&'static str>,
    /// 结构层已绑定帧数（39 名中成功者；含未发射成员）。
    pub bound_frames: usize,
    /// arena 内帧对象总数（含合成根）。
    pub arena_frames: usize,
    /// 实际发射的 quad 数。
    pub quads: usize,
    /// DrawList 纹理表（去重资产路径；裸名已重映射为解析路径——见
    /// [`FirstFrameStats::skins_resolved`]）。
    pub textures: Vec<String>,
    /// DrawList 纹理在覆盖序四档直查且经裸名解析域仍未命中者（缺失资源
    /// 面之二；裸名已解析者在 [`Self::skins_resolved`]）。
    pub missing_textures: Vec<String>,
    /// 裸名纹理经 war3skins.txt 解析域命中的 (裸名→变体路径) 对（E-0183①
    /// 映射链消费；序=纹理表序，变体=值串 `;` 切分首个在档者）。
    pub skins_resolved: Vec<(String, String)>,
    /// 槽3 路由普查（39 名绑定帧；布局轨消费刀增）。
    pub slot3: Slot3Census,
    /// simple 族布局域登记数（ctor 形状；=slot3.layout_track）。
    pub layout_registered: usize,
    /// simple 族布局矩形生效数（首帧发射成员宿主矩形注入提交；≤
    /// layout_registered——未发射成员的提交方=拉取式求值触发点未证，不
    /// 伪造提交）。
    pub layout_effective: usize,
    /// 结果屏显示位（GameResultDialog 帧 `vt+0xd4`/`vt+0xd0` 模型承载=
    /// arena `flags_c` 位0 取反；动态层·层 4——快照 `phase==Ending` 求值，
    /// 幂等）。
    pub result_dialog_visible: bool,
    /// ctor 期初始隐藏成员（[`FIRST_FRAME_CTOR_HIDDEN`]）中隐藏位在身者
    /// （成员序；CGameUI ctor 直建后随即 `vt+0xd0`——显式显示输入施加后
    /// 该成员出表）。隐藏位承载=`flags_c` 位0，与 [`Self::result_dialog_visible`]
    /// 同域。
    pub ctor_hidden: Vec<&'static str>,
    /// 结果码变体（动态层·层 4b；`None`=未施加——结果码=显式外部输入
    /// [`HudRuntime::apply_result_variant`]，快照无此字段）。
    pub result_variant: Option<crate::glue::gameover::Variant>,
    /// 结果码会话缓存（动态层·层 4c；E-0255 §2 缓存站模型——state 0 原值
    /// 非变体投影；`None`=未施加）。
    pub result_code_cache: Option<i32>,
}

impl FirstFrameStats {
    /// 结构化单行（对齐 menu_preview TEXT-EMIT 行风格）。
    pub fn summary_line(&self) -> String {
        let ctor_hidden = if self.ctor_hidden.is_empty() {
            "-".to_string()
        } else {
            self.ctor_hidden.join(",")
        };
        format!(
            "HUD-FIRST phase={:?} ui-built={} emission={} frames={}/{} quads={} textures={} missing-tex={} skins-resolved={} slot3-routed={} layout-track={} group-shared={} own={} arms-shape={} arms-placeholder={} layout-eff={}/{} result-dialog={} ctor-hidden={} result-variant={:?} result-code={:?}",
            self.phase,
            self.ui_built,
            self.emission.join(","),
            self.bound_frames,
            self.arena_frames,
            self.quads,
            self.textures.len(),
            self.missing_textures.len(),
            self.skins_resolved.len(),
            self.slot3.frames,
            self.slot3.layout_track,
            self.slot3.group_shared,
            self.slot3.own_dispatch,
            self.slot3.arms_shape,
            self.slot3.arms_placeholder,
            self.layout_effective,
            self.layout_registered,
            self.result_dialog_visible,
            ctor_hidden,
            self.result_variant,
            self.result_code_cache,
        )
    }
}

/// 一个 HUD 帧的结构绑定产物。
#[derive(Debug, Clone)]
pub struct HudFrameBinding {
    /// 39 类注册名（=FDF 帧名）。
    pub name: &'static str,
    /// 定义树：**顶层声明者**（36 名）=该帧独立子树；**嵌套声明者**
    /// （SimpleInfoPanel.fdf 深度1 三名 SimpleHeroLevelBar/
    /// SimpleProgressIndicator/SimpleBuildTimeIndicator，E-0209⑤）=`None`
    /// ——帧实体在所属顶层帧子树内（[`Self::frame`] 指向 arena 内该嵌套帧，
    /// 无独立树可走查）。
    pub tree: Option<crate::fdf::tree::FrameTree>,
    /// arena 内帧句柄（顶层声明者挂 [`HudRuntime::hud_root`] 下；嵌套声明者
    /// 挂其所属顶层帧下）。
    pub frame: FrameId,
    /// 该帧所在 FDF 档名（如 `ConsoleUI.fdf`）。
    pub archive: &'static str,
    /// 生效源档案文件名（E-0209 §① 权威=覆盖序首中）。
    pub source: String,
    /// 顶层声明=该子树实际建帧数（Layer 折叠后，计入 arena 总数）；嵌套
    /// 声明=其所在子树内自身后代帧数（信息面，**不**重复计入 arena 总数）。
    pub built_frames: usize,
    /// 是否嵌套声明（无独立顶层树）。
    pub nested: bool,
}

/// 绑定期致命错误（语料不可用级；逐档/逐名缺失走报告不进此处）。
#[derive(Debug)]
pub enum HudBindError {
    /// Game.dll 缺失或解析失败（DFA/值面建立不了——无引擎侧字面依据）。
    Pe(String),
    /// TreeCompiler 建立失败（跨档模板解析失败等，原因内联）。
    Compiler(String),
}

impl std::fmt::Display for HudBindError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HudBindError::Pe(why) => write!(f, "Game.dll 解析失败：{why}"),
            HudBindError::Compiler(why) => write!(f, "FDF 编译器建立失败：{why}"),
        }
    }
}

impl std::error::Error for HudBindError {}
