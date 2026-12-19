//! menuflow 运行期：菜单流程统一实现的核心状态机（2026-11-18 菜单流程交付窗）。
//!
//! 来源=game_client/menu.rs 主体迁移（ev-menu-mouse 刀已验证面）+ menu_preview
//! 能力并入（15 屏支持域/模型背景/SUBMIT-AUDIT/录音后端）；工程装配面，非行为
//! 证据产出（AGENTS：纯工程面不伪造行为证据），装配序全部消费已登记证据与
//! 已落码产品面，证据契约见 `menuflow.rs` 档头。
//!
//! 本文件承载：屏视觉槽（refresh 单源重走）、键面/批尾 pump（延迟切屏边沿+
//! 退出链+偏好落盘边沿）、弹窗模态门、音频过渡入口。

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

use crate::audio::AudioDirector;
use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::layout::LayoutRect;
use crate::fdf::tree::FrameTree;
use crate::game_input::route::InputRouter;
use crate::glue::evtrt::{
    self, ActionEvent, EventRuntime, KbdNavEvent, KbdNavInput, KeyFace, OptionsControlValue,
    SiblingRow, ESC_KEY_CODE,
};
use crate::glue::mousehit::Viewport;
use crate::glue::screenmgr::{self, BuildError, ExtEvent, ScreenEvent};
use crate::mpq::chain::{ArchiveChain, OpenedFile};
use crate::render::UI_TEXTURE_FLAGS_BASE;
use crate::render::{backdrop_background, DrawList};

use super::assemble::PatchResolver;
use super::{AudioBackendBox, MenuPrefsStore, HOST_W};

/// UI 定标公式分母（E-0235 增补·定标面勘误②：0.8 FDF 单位=宿主满宽——
/// 有效像素尺度=宿主宽/0.8；800×600 下=1000）。
///
/// **窗口拉伸跟随（2026-12-04 缺陷刀）**：定标随 [`MenuRuntime::host`] 宽度
/// 求值（原版行为=布局相对宿主分辨率，单值 scale——宽屏下纵向间距同步放大
/// 即原版「宽屏菜单按钮间距拉大」现象）；取值经 [`MenuRuntime::ui_scale`]
/// 单一源，不再用编译期常量。
pub(super) const UI_SCALE_DIV: f32 = 0.8;

/// 缺省 UI 定标（装配期宿主 800×600 下的值；1000）。
/// 旧形单轴定标常量（4:3 基准锚；分轴面见 [`ui_scale_xy_of`]，测试锚仍在用）。
#[allow(dead_code)]
pub(super) const UI_SCALE: f32 = HOST_W as f32 / UI_SCALE_DIV;

/// 布局定标（host 宽单一源的自由函数面——[`MenuRuntime::ui_scale`] 同式；
/// 自由函数（walk/overlay 族）持 `LayoutRect` 无 runtime 时取值）。
#[allow(dead_code)]
pub(super) fn ui_scale_of(host: &LayoutRect) -> f32 {
    (host.c[3] - host.c[1]) / UI_SCALE_DIV
}

/// 分轴布局定标（`scale_x = W/0.8`、`scale_y = H/0.6`；E-0297 / E-0313 / E-0224）：
/// 宽屏或最大化窗口下横向与纵向独立映射到 `[0, 0.8] × [0, 0.6]` 逻辑画布，与 3D 角层
/// `ortho(0, 0.8, 0, 0.6)` 及原版 `CScreenFrame::slot1` 严格对齐。
pub(super) fn ui_scale_xy_of(host: &LayoutRect) -> crate::fdf::layout::UiScale {
    crate::fdf::layout::UiScale::from_host(host)
}

/// 激活门读数（逐控件 type/flags 归属不在库，调用方供给——激活路 type 集
/// {6,10,0x10,0x14}（E-0094④ 跳表）取 10，flags 0=无 RETURN 不激活位）。
pub(super) const MENU_ACTIVATE_GATE: evtrt::ActivateGate = evtrt::ActivateGate {
    flags: 0,
    obj_type: 10,
};

/// 焦点门 hwnd 对（宿主/OS 读数显式承载：键入只投递前台窗＝门开同形；真窗
/// hwnd 读数归 TR-HARNESS）。
pub(super) const MENU_HWND: u32 = 1;

/// 音频编排调用方承载值（E-0029/E-0129：`version`=`DAT_6fb592f0` 运行期值未证，
/// 调用方承载，不另立猜测）。
pub(super) const AUDIO_VERSION: u32 = 1;
pub(super) const AUDIO_PICK: i32 = 0;
pub(super) const AUDIO_RAND: u32 = 0;

/// 经链读整文件（`open_file`→`read_file_rec` 全读；本地盘分支〔Allow Local
/// Files 散文件，E-0093 运行态门默认关〕不在本装配面——命中即报错不猜）。
pub(super) fn chain_read(
    chain: &mut ArchiveChain,
    gamedir: &Path,
    name: &str,
) -> io::Result<Vec<u8>> {
    let opened = chain.open_file(name.as_bytes(), 0, gamedir).map_err(|e| {
        io::Error::other(format!(
            "chain open_file({name}) last_error={}",
            e.last_error
        ))
    })?;
    let fid = match opened {
        OpenedFile::ArchiveHit {
            filerec: Some(fid), ..
        } => fid,
        other => {
            return Err(io::Error::other(format!(
                "chain open_file({name}) non-archive exit {other:?}"
            )));
        }
    };
    let real = chain.files[fid]
        .block
        .as_ref()
        .map(|b| b.entry.real_size as usize)
        .ok_or_else(|| io::Error::other(format!("chain filerec {name} without block")))?;
    let mut buf = vec![0u8; real];
    let mut done = 0usize;
    while done < buf.len() {
        let n = chain
            .read_file_rec(fid, done as u64, &mut buf[done..])
            .map_err(|e| {
                io::Error::other(format!(
                    "chain read_file_rec({name}) last_error={}",
                    e.last_error
                ))
            })?;
        if n == 0 {
            return Err(io::Error::other(format!(
                "chain read_file_rec({name}) short read"
            )));
        }
        done += n;
    }
    Ok(buf)
}

/// 图集运行期句柄（'static 泄漏承载共享——fontraster_e0217 先例同注记：库存
/// 活期被装箱逃逸延长，与进程等宽）。`file`=本 face 的装载文件名（E-0236①
/// 恒等绑定面——provider 声明后逐帧选择分类真值化：名==文件→Named、
/// miss→DefaultFallback〔E-0275② 父链→CScreenFrame FRIZQT 默认档〕）。
#[cfg(feature = "fontraster")]
pub struct FontRuntime {
    pub cache: &'static std::cell::RefCell<crate::font::raster::GlyphCache<'static>>,
    /// CJK face（dfst-m3u——用户令 2026-11-19「跟随本机实测行为」：本安装
    /// 运行期字体钩机械重建；None=装载失败结构化降级回 FRIZQT）。
    pub cjk_cache: Option<&'static std::cell::RefCell<crate::font::raster::GlyphCache<'static>>>,
    /// 三档扩展 chat face cache（MENU-EV10 契约①／MENU-EV11 契约①：
    /// `[ChatFonts]` 1=dffn_b31/3=tt5500m_/4=DFHeiMd；槽序＝
    /// {DffnB31, Tt5500m, DfHeiMd}；None=装载失败结构化缺档，路由走
    /// provider 可用性降级链）。
    pub chat_extra:
        [Option<&'static std::cell::RefCell<crate::font::raster::GlyphCache<'static>>>; 3],
    pub atlas: &'static std::cell::RefCell<crate::font::raster::GlyphAtlas>,
    pub file: &'static str,
}

/// provider 挂全五档 face（MENU-EV10 契约①／MENU-EV11 契约①——屏 11 出字两
/// provider 源共用：refresh() 屏 8/11 直发站与 `walk_and_load_with_widgets`
/// 控件叠层站；缺档槽如实不挂，路由走可用性降级链）。
#[cfg(feature = "fontraster")]
fn with_all_chat_faces(
    provider: crate::render::AtlasGlyphProvider<'static>,
    f: &FontRuntime,
) -> crate::render::AtlasGlyphProvider<'static> {
    use crate::font::misc_ui::ChatFontFace;
    let mut p = provider;
    if let Some(cjk) = f.cjk_cache {
        p = p.with_cjk_cache(cjk);
    }
    for (face, idx) in [
        (ChatFontFace::DffnB31, 0usize),
        (ChatFontFace::Tt5500m, 1),
        (ChatFontFace::DfHeiMd, 2),
    ] {
        if let Some(c) = f.chat_extra[idx] {
            p = p.with_chat_cache(face, c);
        }
    }
    p
}

type TexturePayload = (u32, u32, Vec<u8>);

/// 一屏的呈现载体（list=`walk_screen`+TEXT 出字求值产物，**事件后可重走
/// 刷新**；tree/root 持树供布局求值与候选域；payload_cache=路径→mip0，
/// GPU 上传归呈现帧惰性）。
pub(crate) struct ScreenVisual {
    pub tree: FrameTree,
    pub root: FrameId,
    pub payload_cache: HashMap<String, TexturePayload>,
    pub list: DrawList,
}

/// 呈现帧合成物（当前屏 list+弹窗层合并后的一帧载体；payloads 与
/// `list.textures` 严格对位）。
#[derive(Default)]
pub(crate) struct FrameVisual {
    pub list: DrawList,
    pub payloads: Vec<TexturePayload>,
}

/// 鼠标面记账（SUMMARY/`MOUSE-TALLY` 数据源）。
#[derive(Debug, Clone, Copy, Default)]
pub struct MouseTally {
    pub moves: usize,
    pub presses: usize,
    pub clicks_in: usize,
    pub fired: usize,
    pub rejected: usize,
    pub wheel: usize,
}

/// 键盘宿主读数（显式承载：修饰键带=winit 按下态；E-0117 入参侧）。
#[derive(Debug, Clone, Copy, Default)]
pub struct InputReadings {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

/// 角层模型装配体（单层一套——与 Background 的 model_* 字段同构收纳）。
pub struct CornerModelAssembly {
    /// 层身份（TopLeft/TopRight——声明序即绘制序）。
    pub layer: crate::glue::spritelayers::GlueSpriteLayerId,
    /// 网格（CPU 展开；E-0285 刀四 PTYP→mode 段表在 drawpass 消费）。
    pub mesh: crate::render::ModelMesh,
    /// 纹理载荷（TEXS 路径→BLP mip0；灰部件缺席条目——对位垫白）。
    pub textures: Vec<crate::render::TexturePayload>,
    /// 骨架+组链（角层无 KMTA 零动画语料——Skeleton::build 产物原样）。
    pub skeleton: Option<crate::render::Skeleton>,
    /// 顶点节点映射（E-0260 ② 消费面）。
    pub vertex_nodes: crate::render::anima::VertexNodeMap,
    /// 逐媒体序列的胶合词表 id 集（E-0306 增补节 M9 消费刀；按事实⑲ B1 升序排序）。
    pub seq_id_sets: Vec<Option<Vec<u32>>>,
    /// 逐媒体序列运行时元数据（E-0306 增补二 M12：ids/weight/duration/non_looping）。
    pub seq_meta: Vec<crate::seqreq::MediaSeqMeta>,
}

/// MainMenu Logo 精灵装配（E-0124 MainMenu.fdf L12 SPRITE "WarCraftIIILogo"
/// BackgroundArt=WarCraftIIILogo.mdl→.mdx 变体〔E-0183 扩展名切换〕；
/// e0233① [Default] MainMenuLogo_V1 注册侧同资产——FDF 直告与注册表两路
/// 同源）。模型=4 顶点平面 quad（结构锚：cameras=0/单 geoset/4 序列
/// Birth·Birth Alternate·Stand·Death）+TFT 贴图；**序列时间驱动面沿留
/// （静态 Stand 姿态承载）**。
pub(crate) struct LogoSprite {
    /// 纹理路径（tex_paths[0]=ReplaceableTextures\WorldEditUI\
    /// WarcraftIIIFTLogo.blp——语料锚）。
    pub texture_path: String,
    /// 序列名表（审计面）。
    pub sequences: Vec<String>,
    /// 内容包围盒（文件 MODL 界 min／max）：E-0297 事实㉕ 的帧尺寸源、契约
    /// 5／7 的落屏几何源（模型点 p 相对本帧布局矩形左下角）。
    pub bounds: ([f32; 3], [f32; 3]),
}

/// 菜单流程运行期（headless/在窗共用；一切切屏经 `set_screen_with_audio`；
/// 事件后 `refresh()` 单源重走当前屏+弹窗层）。
pub(crate) struct MenuRuntime {
    pub rt: EventRuntime,
    pub screens: crate::glue::Screens<'static>,
    pub director: AudioDirector<AudioBackendBox, PatchResolver>,
    pub slots: Vec<Option<ScreenVisual>>,
    /// MPQ 链（刷新期纹理按需装载——弹窗层/首见路径）。
    pub chain: ArchiveChain,
    pub gamedir: PathBuf,
    /// 宿主矩形（E-0005 800×600；布局单一源入参）。
    pub host: LayoutRect,
    /// 鼠标视口（case9 钳制域 ±1.0——E-0244 事实①）。
    pub viewport: Viewport,
    /// 输入路由器（E-0174 边沿链——press→release→click 同钮链）。
    pub router: InputRouter,
    /// 光标坐标缓存（clamped；DAT_6fbb9e04/08 模型位）。
    pub cursor: Option<(f32, f32)>,
    /// 鼠标面记账。
    pub tally: MouseTally,
    /// DialogWar3 弹窗层（E-0246：树/根/载荷缓存；face 在 mgr 内）。
    pub dialog_tree: Option<FrameTree>,
    pub dialog_root: Option<FrameId>,
    pub dialog_cache: HashMap<String, (u32, u32, Vec<u8>)>,
    /// 当前帧合成物（`refresh()` 产物——呈现层唯一消费点）。
    pub frame: Option<FrameVisual>,
    /// 可见状态版本号（每次 refresh 递增——GPU 纹理缓存失效键）。
    pub visual_epoch: u64,
    /// 字体运行期（fontraster 门内；门关=占位零面）。
    #[cfg(feature = "fontraster")]
    pub font: Option<FontRuntime>,
    #[cfg(not(feature = "fontraster"))]
    pub font: Option<()>,
    /// 文本帧自适应尺寸真测回调共享句柄（E-0315 事实①；第 106 轮 ③）：闭包每次调用读
    /// 当前定标——`refresh` 写入（`resize_host` → `refresh` 单源），各屏控件状态体持其
    /// `handle()`。门关＝占位零面。
    #[cfg(feature = "fontraster")]
    pub text_measurer: Option<super::text_measurer::SharedTextMeasurer>,
    #[cfg(not(feature = "fontraster"))]
    pub text_measurer: Option<()>,
    /// 背景层模型（E-0233① 资产身份=E-0235 解析面；Expansion 变体优先）。
    pub model_bg: Option<crate::model::MdlxModel>,
    /// 背景网格（CPU 展开；刀3 纹理配对三源定谳消费面）。
    pub model_mesh: Option<crate::render::ModelMesh>,
    /// 背景模型批场景雾（E-0304 增补四契约 v4：`UI\MiscData.txt` `[MenuZFog]` 第 `SPRITE_LAYER_VERSION` 组＝
    /// 引擎装载器 `FUN_6f2c2d10` 读元组第 `[0x6fb592f0]` 项；`None`＝档缺席或解析失败——有灯无雾）。
    pub model_fog: Option<crate::render::model_shading::SceneFog>,
    /// 背景纹理载荷（TEXS 路径→BLP mip0；灰部件缺席条目）。
    pub model_textures: Vec<crate::render::TexturePayload>,
    /// 动画面：骨架+组链解析产物（E-0260 ②消费：GNDX 直索引蒙皮输入面）。
    pub model_skeleton: Option<crate::render::Skeleton>,
    pub model_vertex_nodes: crate::render::anima::VertexNodeMap,
    /// 背景模型 PRE2 粒子系统模板与贴图载荷（E-0322 C1–C4）。
    pub model_particles2: Option<crate::render::particle2::Particle2System>,
    pub model_particle2_textures: Vec<crate::render::TexturePayload>,
    /// 三精灵层集合（E-0233①②/E-0235⑧/E-0273 勘误：三层独立实例+装载
    /// 产物+帧矩形；Background 渲染馈入上方 model_* 字段；角层模型面=
    /// [`Self::corner_models`]（2026-11-19 装配消费刀）。
    pub sprite_layers: crate::glue::spritelayers::SpriteLayerSet,
    /// 角层模型装配体（TopLeft/TopRight——E-0233① 角部装饰板 .mdx；
    /// 装配路=Background 同源公共函数；**绘制序=E-0277 C 级定谳
    /// 「槽11 Background→槽12 角层模型带→帧树」**——集合按
    /// [`GlueSpriteLayerId`] 声明序存（TopLeft→TopRight，消费侧序发射）。
    pub corner_models: Vec<CornerModelAssembly>,
    /// MainMenu Logo 精灵（装配期解析；None=BackgroundArt 缺席/模型非
    /// 4 顶点 quad 形——结构化行承载）。
    pub logo: Option<LogoSprite>,
    /// Campaign 屏（屏 7）`SlidingDoors` 淡入淡出精灵（`Campaign-Fade.mdx`；E-0270 增补·
    /// MENU-CAMPLOAD-EV 事实⑥，R514）——定时器 (7,0x13)/(7,0x14)/(7,0x15) 媒体时长源；
    /// None=帧缺席/开档 miss/解析失败（各时长 0.0 停摆臂如实承载）。
    pub campaign_fade: Option<super::campfade::CampaignFadeSprite>,
    /// 悬停目标（E-0275⑤ 域A 0x10 输入：屏号+注册控件帧；feed_move 悬停
    /// 跟踪维护，变更即 refresh——E-0169 set/clear 原语族 MouseEnter/
    /// Leave=0x10 位的工程承载面）。
    pub hover_frame: Option<(u8, crate::fdf::cframe::FrameId)>,
    /// 按压目标（E-0275⑤ 域A bit2：press→release 瞬态——域B∧按下=按压
    /// 高亮支）。
    pub pressed_frame: Option<(u8, crate::fdf::cframe::FrameId)>,
    /// 按钮焦点槽（E-0325 增补十事实㊳ 按钮焦点面承载域＝域A `+0x1d4` bit1
    /// 承载；**位名按增补十一事实㊷ 定谳精化**：bit1＝**激活·持焦显示位**
    /// 〔slot43 接受路 `push 2` 置／slot44 `push 2` 清〕，bit0＝**焦点资格位**
    /// 〔E-0074 三线，清＝禁用＝slot66 内态 `0x65`〕——两线并存，本槽只承载
    /// 激活显示面；屏号＋帧名——环键＝声明边表裸名单源）。编辑框聚焦域仍由各编辑
    /// 框结构 `focused` 位承载（+0xb0 位域单源）；`current_focus_frame` 双域
    /// 解析＝全局单焦点槽 `DAT_6fbb9d98` 对合承载（同屏至多一承载位：移交面
    /// `defocus_all`＋接受面互斥清位）。可见效应＝槽66 纹理状态索引（0x64
    /// 焦点组合＝沿留3 纹理槽位名不接线）；通知链 vt+0xf0→0x40090068 fire＝
    /// 契约面（观察者未登记）。
    pub focus_frame: Option<(u8, String)>,
    /// 退出链请求位（MM case0xc/0xd——E-0114② 退出链；见 menuflow 档头声明）。
    pub exit_requested: bool,
    /// BN/Realm 按钮禁用位（E-0296×E-0166：MainMenu 槽55
    /// `enable=(FUN_6f029ab0()==0)`——记录域==2∧第二记录（font.exp 键）
    /// 提取出参 A==0x13 ⇒ true=禁用；装配期自语料评估一次）。
    pub bn_buttons_disabled: bool,
    /// 偏好持久化后端（OK 写集落盘边沿消费；见 menuflow 档头）。
    pub prefs_store: MenuPrefsStore,
    /// 装载屏运行时（CLoading 槽3/槽55 域；切入 screen 1 时懒建——
    /// E-0271③④ 消费面，见 [`MenuRuntime::pump_loading_tick`]）。
    pub loading: Option<crate::glue::loadingpump::LoadingScreenRt>,
    /// 装载屏视觉资产与进度条驱动状态（E-0165 增补事实③＋E-0238 事实①–⑦；
    /// LOADING-SCREEN-W R242：切入 screen 1 时由地图 w3i/wts 装配）。
    pub loading_visual: Option<super::loading_visual::LoadingVisualState>,
    /// 屏 1 切入前的待消费地图路径（与 [`Self::loading_gate_pending`] 同型：
    /// Skirmish Play／LAN StartGame 切入屏 1 前写入，[`Self::enter_loading_screen`] 消费）。
    pub loading_map_path_pending: Option<String>,
    /// 装载屏视觉资产版本号（每次重装配递增，用于 GPU 渲染器缓存失效）。
    pub(crate) loading_visual_epoch: u64,
    /// FPS 帧文本（用户裁定 2026-11-20：原版 1.27.0.52240 菜单**默认左下角**
    /// 显示 FPS——行为面同 dfst 接管先例口径=用户原版实测即还原依据。
    /// 窗口层每秒更新驱动；headless 不设文本=结构化行/测试计数零波及）。
    pub fps_text: Option<String>,
    /// Options 屏（屏 3）三面板与全部表单控件全链状态（E-0315 C1–C5 消费刀 M15）。
    pub options_widgets: Option<super::options_widgets::OptionsWidgetsState>,
    /// Skirmish 地图列表运行态（屏 5 独占；E-0316 C5 接线，M17）。
    pub map_list: Option<super::maplist::SkirmishMapListState>,
    /// CustomCampaign 文件列表运行态（屏 6，`Campaigns\` / `.w3n`；E-0320 C2，M19）。
    pub custom_campaign_list: Option<super::maplist::SkirmishMapListState>,
    /// ViewReplay 文件列表运行态（屏 13，`Replay\` / `.w3g`；E-0320 C2，M19）。
    pub view_replay_list: Option<super::maplist::SkirmishMapListState>,
    /// LoadSaved 文件列表运行态（屏 14，`Save\<Profile>\` / `.w3z`；E-0320 C2，M19）。
    pub load_saved_list: Option<super::maplist::SkirmishMapListState>,
    /// Campaign 屏（屏 7）难度下拉与战役选态（E-0320 C3，M19）。
    pub campaign_state: Option<crate::glue::maplist::CampaignMenuState>,
    /// Campaign 屏（屏 7）战役表/64 位解锁位/两级列表与 3D 背景路径运行态（E-0322 C1＋C4，M21）。
    pub campaign_rt: Option<super::campaign::CampaignRuntimeState>,
    /// 屏 8 `LocalMultiplayerJoin` 玩家名与局列表运行态（E-0325 C2，原让号 E-0323）。
    pub lan_join: Option<super::lan::LanJoinState>,
    /// 屏 4 `ProfilePanel` 档案板运行态（`NewProfileEditBox` 输入＋Add/Delete 两体路由；
    /// E-0122 事实④×E-0273 事实⑤×E-0166 事实②，2026-12-08 R127 消费刀）。
    pub sp_profile: Option<super::sp_profile::ProfileBoardState>,
    /// 屏 9 `LocalMultiplayerCreate` 地图列表与面板运行态（E-0325 C3；偏好 `0x45`）。
    pub lm_create_list: Option<super::maplist::SkirmishMapListState>,
    /// 屏 9 `LocalMultiplayerCreate` 速度滑条与 7 对高级选项附加交互态（E-0325 C3）。
    pub lan_create_extras: Option<super::lan::LanCreateExtras>,
    /// 屏 10 `LocalMultiplayerLoad` 共享 Save 列表运行态（E-0325 C4；mode=1）。
    pub lm_load_list: Option<super::maplist::SkirmishMapListState>,
    /// 屏 11 `GameChatroom` 本地房主大厅运行态（E-0325 C5）。
    pub lan_chatroom: Option<super::lan::LanChatroomState>,
    /// 槽 `0xd` `UI\MiscUI.txt` 生效档配置（MENU-EV9 §B / 契约 MF-2：`[Misc] FontTexture`、
    /// `[ChatFonts]` 5 档与 `[FontHeights]` 15 核心键，供屏 11 `ChatEditBox` 与无名帧分流消费）。
    pub misc_ui: crate::font::misc_ui::MiscUiConfig,
    /// 局域网真 UDP 6112 发现与 TCP 建房/加入/大厅多玩家同步传输宿主（E-0325 增补一 C7）。
    pub lan_net: super::lan_net::LanNetworkHost,
    /// 上次 `CEditBox` 光标闪烁泵的墙钟（秒）——相邻两泵之差＝槽 11 的帧间隔 `dt`；
    /// `None`＝尚未泵过（首帧 `dt=0`）。
    pub caret_pump_prev_secs: Option<f64>,
    /// 上次屏 11 `ChatScrollBar` 按住重复泵的墙钟（秒；[`Self::pump_chat_scrollbar_repeat`]
    /// dt 源，MENU-INPUT-W W2 R169）——相邻两泵之差＝slot11 `FUN_6f0abb20` 的帧间隔
    /// `dt`；`None`＝尚未泵过（首帧 `dt=0`）。同 [`Self::caret_pump_prev_secs`] 先例。
    pub chat_scrollbar_pump_prev_secs: Option<f64>,
    /// 最近一次画面重走时的编辑框光标可见位（[`MenuRuntime::caret_visible_now`] 快照）：
    /// 事件路径改了光标显隐而未重走画面时，[`MenuRuntime::sync_caret_visual`] 据此补走
    /// （原版光标帧 `vt+0xd0`/`vt+0xd4` 隐显即标脏重绘）。
    pub(crate) frame_caret_visible: bool,
    /// Play 交接载荷（Skirmish Play→启动体面登记；一次 Play 恰一次——
    /// `LoadEntryRequested` 消费块写入，菜单相位终止时移交世界相位。
    /// E-0229 面2⑤⑧；交接形=menuflow [`super::PlayHandoff`]）。
    pub play_handoff: Option<super::PlayHandoff>,
    /// 屏 1 切入带门 pending 输入（game_type_flags 域，E-0287 EV2 事实⑫）：
    /// `(11,0)` 臂栅前登记（读档源=`0x200` 存档局位字面／创房源=`1`——E-0338
    /// 增补 LMLOAD-EV S3 双形 flags；LMLOAD-SAVEDGAME-W），屏 1 切入钩
    /// `mem::take` 消费进 [`Self::enter_loading_screen`]；其余切入缺省 0
    /// ＝bit9 清（Skirmish 9 参形全值 UNPROVEN，带门证据承载）。
    pub loading_gate_pending: u32,
    /// 对局开始倒计时完成支的交接下游 pending（E-0341 事实④ host 呈现路径
    /// 补承——COUNTDOWN-W R205：`(11,0)` 臂/客机 `GameStarting` 武装时登记，
    /// tick 完成支（case2 remaining≤0）经 [`Self::finish_chatroom_start`]
    /// 消费进装载链/切屏；退房族清防撤销。原版 chatroom→装载触发站＝case3/
    /// `FUN_6f852150`〔体级闭＝尾虚派发→Net::NetClient 薄对象 slot13——EV2
    /// 事实⑦/EV3 事实⑫；EV4 事实⑰⑳：slot13 走查门 `[sess+0x130]∈[4,6)`
    /// （4=入房装载/5=倒计时中/6=装载完成衍生命名）∧`[+0x244]` 远端会话旗
    /// ≠0→推 H→C 0x20〕——完成支挂载为产品工程承载声明。
    pub pending_chatroom_start: Option<crate::menuflow::lan::countdown::PendingChatroomStart>,
    /// 本地化 `"GAMENAME"` 局名模板（E-0325 C3/C4）。
    pub lan_gamename_template: String,
    /// 本地化局域网校验报错串表（E-0325 C2/C3/C4）。
    pub lan_error_strings: HashMap<&'static str, String>,
}

// ── 子模块注记：MenuRuntime 的 impl 按方法族分文件承载（2026-12-11 第三轮拆分班）——
// host（定标/宿主缩放/切屏/选项控件入口）、loading（装载屏请求链/带事件）、prefs（偏好重读/音频同步/落盘）、
// options（控件编辑/控件效果/字符与键）、focus（焦点环/Tab 环/键面）、timers（媒体时长/用例定时器/光标/滚动条泵）、
// files（文件列表/各屏字符与键）、pump（批尾泵/LAN 错误/档案板）、lan（LAN 四屏泵/网络事件泵）、
// refresh（整屏重走，单个 1341 行函数整段随迁）、walk（单屏重走与纹理装载自由函数）；
// 结构体/类型/锚常量/`impl FrameVisual`/导航辅助留根；下沉一层后 `super::X` 统一改 `super::super::X`，
// `pub(super)` 方法统一改等价可见域 `pub(in crate::menuflow)`、私有方法改 `pub(super)`（原 runtime 内私有等价） ──
pub(super) mod dialog;
mod files;
mod focus;
mod host;
mod lan;
mod loading;
mod options;
mod prefs;
mod pump;
mod refresh;
mod timers;
mod walk;

pub(in crate::menuflow) use walk::{load_cache_misses, walk_and_load};

impl FrameVisual {
    /// 绘制表和载荷一起合并。相同资源路径可复用，但不能从未参与本帧的
    /// 其他屏取图集：各屏同名 `atlas://` 页的快照包含不同的字形集合。
    ///
    /// `pub(super)`：屏 8/9/11 子屏合成（`lan::subscreen::composite_screen`）
    /// 把逐件子屏绘制表并进同一帧合成物。
    pub(super) fn append(&mut self, src: &DrawList, cache: &HashMap<String, TexturePayload>) {
        let mut map = Vec::with_capacity(src.textures.len());
        for (i, path) in src.textures.iter().enumerate() {
            let idx = match self.list.textures.iter().position(|p| p == path) {
                Some(i) => i as u32,
                None => {
                    let payload = cache.get(path).cloned().unwrap_or_else(|| {
                        println!(
                            "TEXTURE-LOADING-MISS path={path} reason=not-in-cache fallback=1x1-transparent"
                        );
                        (1, 1, vec![0, 0, 0, 0])
                    });
                    // E-0223⑤/E-0234：不透明载荷→0；含 alpha→2。合成纯色载体
                    // （`builtin://solid_white`）恒走载体混合档——半透明度在顶点色上
                    // （ARGB 半透色：E-0317④ 0x990000ff／E-0315⑤ 0xaa000000），
                    // 载荷不透明位不表达其混合语义（LMCREATE-W K5）。
                    let mode = if path == crate::render::SOLID_WHITE_TEX_KEY {
                        crate::render::frameui::SOLID_FILL_BLEND_MODE
                    } else if payload.2.chunks_exact(4).all(|c| c[3] == 255) {
                        0
                    } else {
                        2
                    };
                    self.list.textures.push(path.clone());
                    self.list.texture_flags.push(
                        src.texture_flags
                            .get(i)
                            .copied()
                            .unwrap_or(UI_TEXTURE_FLAGS_BASE),
                    );
                    self.list.texture_modes.push(mode);
                    self.payloads.push(payload);
                    (self.payloads.len() - 1) as u32
                }
            };
            map.push(idx);
        }
        self.list.quads.extend(src.quads.iter().map(|q| {
            let mut q = *q;
            q.texture = map[q.texture as usize];
            q
        }));
    }
}

pub(super) fn opt_u8(v: Option<u8>) -> String {
    v.map(|n| n.to_string()).unwrap_or_else(|| "-".to_owned())
}

/// 屏 4 档案板存档目录基（`"%sSave\"` 的 `%s` 字面形＝gamedir 归一尾分隔符；
/// `FUN_6f153f60` 推导链沿留——生产承载形，测试覆写临时目录）。
fn sp_profile_install_root(gamedir: &std::path::Path) -> String {
    let s = gamedir.to_string_lossy();
    let trimmed = s.trim_end_matches(['\\', '/']);
    format!("{trimmed}\\")
}

/// 兄弟序表行（读数形状：控件注册序投影+门读数显式开）。
pub(super) fn nav_input(rt: &EventRuntime, screen: u8, r: &InputReadings) -> KbdNavInput {
    let rows: Vec<SiblingRow> = rt.screens[screen as usize]
        .as_ref()
        .map(|s| {
            s.control_set
                .iter()
                .enumerate()
                .map(|(i, n)| SiblingRow {
                    control: n.frame.0,
                    order: i as i32,
                    enabled: true,
                    visible: true,
                    child_hwnd: n.frame.0,
                })
                .collect()
        })
        .unwrap_or_default();
    KbdNavInput {
        mgr_hwnd: MENU_HWND,
        foreground_hwnd: MENU_HWND,
        ctrl_down: r.ctrl,
        shift_down: r.shift,
        alt_down: r.alt,
        table_gate_open: true,
        rows,
        list: None,
    }
}

/// 键盘导航事件结构化行。
pub(super) fn print_kbdnav(e: &KbdNavEvent) {
    match e {
        KbdNavEvent::FocusGate(open) => println!("FOCUS-GATE open={open}"),
        KbdNavEvent::ModifierProbe { which, vk, down } => {
            println!("MODIFIER-PROBE which={which} vk={vk:#x} down={down}");
        }
        KbdNavEvent::TabRoute(r) => println!("TAB-ROUTE {r:?}"),
        KbdNavEvent::SiblingWalk(calls) => println!("SIBLING-WALK calls={}", calls.len()),
        KbdNavEvent::ListStep(calls) => println!("LIST-STEP calls={}", calls.len()),
        KbdNavEvent::FocusTransfer { control, set } => {
            println!("FOCUS-TRANSFER control={control} set={set} (E-0169⑤)");
        }
        KbdNavEvent::NoTarget => println!("TAB-NO-TARGET (表门关/参与表空/type-0xF 无命中)"),
        KbdNavEvent::Activated {
            control,
            key,
            param,
            face,
        } => println!(
            "ACTIVATED control={control} key={key:#x} param={param:#x} ctrl-events={}",
            face.len()
        ),
        KbdNavEvent::ActivateBlocked { control, reason } => {
            println!("ACTIVATE-BLOCKED control={control} reason={reason}");
        }
        KbdNavEvent::Dispatched { screen, case } => {
            println!("CASE-DISPATCHED screen={screen} case={case:#x}");
        }
        KbdNavEvent::EscRouted {
            screen,
            handler_va,
            status,
        } => {
            println!("ESC-ROUTED screen={screen} handler={handler_va:#x} status={status:?}");
        }
    }
}

impl MenuRuntime {
    /// DialogWar3 在场位（face.is_visible——[0x5f] 屏隐藏模型输入门）。
    pub fn dialog_visible(&self) -> bool {
        self.rt
            .mgr
            .war3_dialog
            .as_ref()
            .is_some_and(|f| f.is_visible())
    }

    /// 退出时音频调用序登记（`--audio-backend recording`）。
    pub fn print_audio_calls(&self) {
        self.director.backend.print_calls();
    }
}

// ---------------------------------------------------------------------------
// 单元测（runtime 纯函数面 + 语料门集成面；自 game_client/menu.rs 随迁+扩）
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests;
