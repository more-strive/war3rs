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
pub(crate) struct FontRuntime {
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
    /// 本地化 `"GAMENAME"` 局名模板（E-0325 C3/C4）。
    pub lan_gamename_template: String,
    /// 本地化局域网校验报错串表（E-0325 C2/C3/C4）。
    pub lan_error_strings: HashMap<&'static str, String>,
}

impl MenuRuntime {
    /// 当前 UI 定标（E-0235 勘误② 单一源：宿主满宽/0.8；随 `host` 宽度求值
    /// ——窗口拉伸=宿主宽变化 ⇒ 布局随宽缩放，原版=布局相对宿主分辨率的
    /// 单值 scale 行为。800 宽=1000 与既有缺省常量 [`UI_SCALE`] 同值）。
    #[allow(dead_code)]
    pub(crate) fn ui_scale(&self) -> f32 {
        ui_scale_of(&self.host)
    }

    /// 当前分轴 UI 定标 `(W/0.8, H/0.6)`（E-0297 / E-0313 / E-0224）。
    pub(crate) fn ui_scale_xy(&self) -> crate::fdf::layout::UiScale {
        ui_scale_xy_of(&self.host)
    }

    /// 宿主域更新（窗口拉伸/建窗；E-0235 勘误① 物理像素客户域）：写
    /// `host`（布局单一源入参）与 `viewport`（鼠标钳制域，E-0244①）两读侧
    /// 后 [`Self::refresh`] 单源重走当前屏——按钮/命中域随客户区缩放
    /// （2026-12-04 缺陷刀：此前 Resized 只重配 surface，布局滞留 800×600
    /// 像素域=拉伸后按钮不动、超域点击全失）。宽高=clamp 后 surface 配置值
    /// （=实际渲染域）。
    pub fn resize_host(&mut self, w: u32, h: u32) {
        self.host = LayoutRect {
            c: [0.0, 0.0, h as f32, w as f32],
        };
        self.viewport = crate::glue::mousehit::Viewport {
            x0: 0.0,
            x1: w as f32,
            y0: 0.0,
            y1: h as f32,
        };
        self.refresh();
    }

    /// SetScreen 统一过渡入口（E-0008 状态机+E-0029 描述符×E-0129 编排；
    /// 支持域外屏=UnimplementedScreen 显式结构化行，不静默）。
    pub(super) fn switch_with_audio(&mut self, target: u8, path: &str) {
        let from = self.rt.mgr.current;
        let log0 = self.rt.mgr.log.len();
        match self.rt.mgr.set_screen_with_audio(
            target,
            0,
            &mut self.director,
            &self.screens,
            AUDIO_VERSION,
            AUDIO_PICK,
            AUDIO_RAND,
        ) {
            Ok(_outcome) => {
                println!(
                    "SCREEN-SWITCHED from={} to={} path={path}",
                    opt_u8(from),
                    target
                );
                for e in &self.rt.mgr.log[log0..] {
                    if let ScreenEvent::Ext(x) = e {
                        match x {
                            ExtEvent::AudioEntered { screen, outcome } => {
                                println!("AUDIO-ENTERED screen={screen} outcome={outcome:?}");
                            }
                            ExtEvent::AudioStopped { screen } => {
                                println!(
                                    "AUDIO-STOPPED screen={screen} (FUN_6f33d870——E-0273 音频槽 -1/查找 miss 支)"
                                );
                            }
                            ExtEvent::SetScreenLeaveFlag => {
                                println!("SWITCH-LEAVE-FLAG (FUN_6f2e6520 |=1)");
                            }
                            ExtEvent::ScreenFactoryFailed { target } => {
                                println!(
                                    "SCREEN-FACTORY-FAILED target={target} (framedef not found——哨兵 0x11)"
                                );
                            }
                            _ => {}
                        }
                    }
                }
                // 设置屏重进读回（E-0289⑤ 构建尾装载的重进对接；见
                // [`Self::enter_options_controls`] 与任务档未决⑤）。
                if target == 3 {
                    self.enter_options_controls(path);
                }
                // 主菜单重进对接（E-0166 槽55×E-0177：原版主菜单屏按需构造、
                // RealmSelect 子面构造即隐藏；单趟构建 ⇒ 每次切入屏 2 重走）。
                if target == 2 && super::assemble::reapply_main_menu_init(&mut self.rt) {
                    self.refresh();
                }
                if target == 1 {
                    // 屏 1 通用切入；带门输入=game_type_flags bit9（存档局位，
                    // EV2 事实⑫）。输入源=`(11,0)` 臂栅前登记（读档源=0x200
                    // 字面／创房源=1——E-0338 LMLOAD-EV S3 双形 flags，
                    // LMLOAD-SAVEDGAME-W 接线）；缺省（take 后）0＝新对局域
                    // （Skirmish Play E-0321 C1——9 参形全值 UNPROVEN，bit9 清
                    // ＝带门证据承载）。原版对应面＝启动体 `FUN_6f2848d0` 内
                    // `FUN_6f2e6520=SetScreen(1)` 两态同体同入口（S3 注记核）。
                    let gate = std::mem::take(&mut self.loading_gate_pending);
                    self.enter_loading_screen(gate);
                }
                // E-0323 C2/C3/C5：切入局域网四屏时同步偏好、面板可见性与输入框焦点。
                if target == 8 {
                    if let Some(lj) = self.lan_join.as_mut() {
                        lj.load_from_prefs(&mut self.rt.prefs);
                    }
                } else if target == 9 {
                    if let (Some(root9), Some(lmc)) = (
                        self.slots.get(9).and_then(|s| s.as_ref()).map(|s| s.root),
                        self.lm_create_list.as_ref(),
                    ) {
                        lmc.sync_panel_visibility_for_root(&mut self.rt.mgr.arena, root9);
                    }
                } else if target == 11 {
                    if let Some(chat) = self.lan_chatroom.as_mut() {
                        // MENU-EV9 §B（契约 MF-2）：进入屏 11 重走 `FUN_6f2bcd60` 聊天字体解析
                        // （偏好 `0x4e` → `UI\MiscUI.txt [ChatFonts]` → 回退 `MasterFont`，
                        // 字号 `FontHeights\ChatroomChatEditBox = 0.015`）。
                        let pref_4e = self
                            .rt
                            .prefs
                            .read_int(crate::font::misc_ui::CHAT_FONT_PREF_ID)
                            .max(0) as u32;
                        chat.sync_chat_font(
                            pref_4e,
                            &self.misc_ui,
                            crate::font::WAR3SKINS_DFST_PATH,
                        );
                        chat.chat_input.set_focused(true);
                    }
                } else if target == 8 && !self.lan_net.is_hosting() && !self.lan_net.is_client() {
                    // 进入屏 8 LMJoin：启动 UDP 6112 非阻塞找房广播（E-0325 增补一 C7）。
                    if self.lan_net.start_discovery() {
                        println!(
                            "LAN-DISCOVERY-START port={} (E-0325 增补一 C7)",
                            self.lan_net.discovery_port()
                        );
                    }
                }
                self.sync_timer_media_for_screen(target);
            }
            Err(BuildError::UnimplementedScreen(i)) => println!(
                "UNIMPLEMENTED-SCREEN screen={i} path={path} reason=screen-not-built-or-unsupported (E-0008 framedef-not-found 同语义门)"
            ),
            Err(other) => println!("SCREEN-ERROR path={path} detail={other:?}"),
        }
    }

    /// 设置屏重进读回（2026-11-19 设置交互窗；任务档未决⑤ 对接口径）。
    ///
    /// 原版 Options 屏按需构造，初值装载在构造尾（E-0289⑤ `FUN_6f295030`）；
    /// 本窗装配为 16 屏单趟构建 ⇒ 以「每次切入 screen 3」重走同一装载体对接：
    /// ① 偏好后端全量重载（落盘值优先于内存缓存——`FUN_6f024bf0` 全量装载形，
    /// E-0005/32/36 读链）→ ② `apply_options_prefs_init` 重算控件态
    /// `ok_values`。故「OK 落盘 → 重进」的控件态=落盘值；「Cancel 回读 →
    /// 重进」=原存储值。
    pub(super) fn enter_options_controls(&mut self, why: &str) {
        self.reload_prefs_from_store();
        super::assemble::reapply_options_init(&mut self.rt, why);
        // E-0016 ctor `[+0x16c]=3` / E-0167② `slot55` 三面板全隐＋`OKButton` 初始禁用：
        // 每次切入屏 3 等价新建 `COptionsMenu`，复位 `tab_seq` 并重新隐藏全部三子面板，
        // 避免二次进入选项页时残留 `selected_tab` 使角层回到 `Options Stand` 后再点同 tab
        // 被 `NoOpSameTab` 吞掉、左侧背景板锁死。
        self.rt.tab_seq.unload();
        if let Some(ow) = self.options_widgets.as_mut() {
            ow.sync_from_prefs(&mut self.rt.prefs);
            ow.sync_active_tab(&mut self.rt.mgr.arena, None);
        }
        // E2：重进读回后分辨率投影行镜像随行（ok_values id0..id4 控件态=选中
        // 行初值；零偏好写）。
        self.sync_resolution_ok_row_values();
        self.refresh();
    }

    /// 装载屏进入（CLoading 槽55 初始化算式消费形：`+0x1f0` 预算）。
    ///
    /// 预算算式=`clamp(Σ(文本长×0.1)+3.0, ≤300)`（E-0238⑦ 已落
    /// [`crate::glue::loadingpump::budget_from_texts`]）；入口链=Skirmish
    /// Play→启动体 SetScreen(1)（w37 R3 已闭）——**预算文本源**（装载目标
    /// 名/任务串来自装载请求载荷）=Skirmish 地图选择态沿留，以空集 basis
    /// 承载并结构化登记，不伪造文本。
    pub(super) fn enter_loading_screen(&mut self, game_type_flags: u32) {
        let budget = crate::glue::loadingpump::budget_from_texts(&[]);
        let mut rt = crate::glue::loadingpump::LoadingScreenRt::new(budget);
        // 屏 22 玩家槽带宿主（E-0287D ⑦⑧：CLoading 属主，容器 `+0x1b8`＝屏 1
        // `LoadingMeleePlayerContainer`——13 绑定表末项，屏 1 帧树已装配）。
        // 带门（EV2 事实⑫）：game_type_flags bit9（0x200）＝存档局位——==0 才
        // 建带＋注册就绪观察者。
        let container = self.rt.mgr.arena.find_child("LoadingMeleePlayerContainer");
        if rt.attach_band_gated(container, game_type_flags) {
            match container {
                Some(f) => println!(
                    "LOADING-BAND host container=LoadingMeleePlayerContainer frame={} gate=flags={game_type_flags:#x} (E-0287D 屏22 玩家槽带；EV2 ⑫ 带门过)",
                    f.0
                ),
                None => println!(
                    "LOADING-BAND-NO-CONTAINER reason=framedef-missing (E-0287D ⑦ +0x1b8 容器未在帧树；行创建将中止)"
                ),
            }
        } else {
            println!(
                "LOADING-BAND-GATE-REJECTED reason=saved-game game_type_flags={game_type_flags:#x} (EV2 事实⑫ bit9 存档局位：不建带不注册观察者)"
            );
        }
        self.loading = Some(rt);
        println!(
            "LOADING-INIT budget={budget:.1} basis=text-source-pending (E-0238⑦ 预算算式已落；文本源=地图选择态沿留)"
        );
    }

    /// 装载请求登记（E-0338 装载会话执行链类型化链；w37 `LOAD_TASK_MAP`/
    /// 占位标记随证撤销）：记录入 [`LoadingScreenRt::load_request`]＋GameStart
    /// 观察者布防（会话编排尾面板键 `0x4009007e`→启动体，E-0338 G2
    /// `register_session_panel` 对合）。
    // 运行期对外接口（测试承载 + 装载请求方接线点；lib 内两个生产调用点见
    // Skirmish Play／LAN StartGame 臂）。
    #[allow(dead_code)]
    pub fn loading_request_chain(
        &mut self,
        record: crate::glue::loadingpump::LoadRequestRecord,
    ) -> bool {
        let Some(rt) = self.loading.as_mut() else {
            println!(
                "LOADING-REQUEST-NONE map={} reason=loading-rt-absent",
                record.map_path
            );
            return false;
        };
        rt.register_load_request(record.clone());
        rt.arm_game_start_observer();
        println!(
            "LOADING-REQUEST-CHAIN map={} flags={:#x} adv_flags={:#x} game_start=armed (E-0338 G2/G3：键 0x4009007e→启动体注册；执行链全景接线)",
            record.map_path, record.flags, record.adv_flags
        );
        true
    }

    /// 屏 22 就绪流观察者路入口（槽3 case0 `FUN_6f2da460` 全序；EV2 事实⑬）：
    /// 标识字节→换槽号→去重 append→投递广播。`route`＝泵记录哈希行显式输入。
    // 运行期对外接口（测试承载 + PlayerReady 事件生产方接线点；lib 内无调用
    // 点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn loading_player_ready(
        &mut self,
        identifier: u8,
        route: &crate::fdf::slot55::ready_route::PumpRecordHashRow,
    ) -> bool {
        use crate::glue::loadingpump::LoadingEvent;
        let Some(rt) = self.loading.as_mut() else {
            println!("LOADING-READY-EVT-NONE identifier={identifier} reason=loading-rt-absent");
            return false;
        };
        let before = rt.log.len();
        let band_log_before = rt.band.as_ref().map(|b| b.log.len()).unwrap_or(0);
        let landed = rt.player_ready_event(identifier, route);
        for e in &rt.log[before..] {
            match e {
                LoadingEvent::PlayerReadyAppended { slot_byte } => {
                    println!("LOADING-READY-EVT identifier={identifier} slot={slot_byte} append")
                }
                LoadingEvent::PlayerReadyDeduped { slot_byte } => {
                    println!("LOADING-READY-EVT identifier={identifier} slot={slot_byte} dedup (双路由幂等)")
                }
                LoadingEvent::PlayerReadyNoBand { .. } => {
                    println!("LOADING-READY-EVT-NONE identifier={identifier} reason=band-absent")
                }
                _ => {}
            }
        }
        // 投递广播带侧事件（就绪高亮等——本入口新增段）。
        if let Some(band) = self.loading.as_ref().and_then(|rt| rt.band.as_ref()) {
            let start = band_log_before.min(band.log.len());
            Self::report_band_events(&band.log[start..]);
        }
        landed
    }

    /// 屏 22 就绪流槽 11 轮询路入口（`FUN_6f2d82e0` 门 `+0x1e4==0`；EV2 事实⑬
    /// 写站 2：同转换同向量去重 append，无即时投递——广播走每帧
    /// [`Self::loading_band_ready`] 的 `consume_ready`）。
    // 运行期对外接口（测试承载 + 每帧轮询接线点；lib 内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn loading_poll_ready(
        &mut self,
        identifiers: &[u8],
        route: &crate::fdf::slot55::ready_route::PumpRecordHashRow,
    ) -> bool {
        use crate::glue::loadingpump::LoadingEvent;
        let Some(rt) = self.loading.as_mut() else {
            println!("LOADING-POLL-NONE reason=loading-rt-absent");
            return false;
        };
        let before = rt.log.len();
        let open = rt.poll_ready_route(identifiers, route);
        for e in &rt.log[before..] {
            if let LoadingEvent::PollGateClosed = e {
                println!("LOADING-POLL-GATE-CLOSED (+0x1e4!=0：FUN_6f2d82e0 门关不轮询)");
            }
        }
        open
    }

    /// 装载帧泵（槽3 case1 = `FUN_6f2d58b0` 预算消费；E-0271④ 三支：
    /// `slot168==4` 早退 / 装载中 remaining>0 等待 / 否则满标度+完成体）。
    /// `now`=时间域显式输入（单位未证，与 `last_time` 同域）。
    // 运行期对外接口（测试承载 + 后续输入通道消费；lib 目标内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn pump_loading_tick(&mut self, now: f32, session_loading: bool, slot168: u32) -> bool {
        let Some(rt) = self.loading.as_mut() else {
            println!("LOADING-TICK-NONE reason=loading-rt-absent");
            return false;
        };
        let before = rt.log.len();
        rt.pump_case1(now, session_loading, slot168);
        for e in &rt.log[before..] {
            use crate::glue::loadingpump::LoadingEvent;
            match e {
                LoadingEvent::BudgetUnregister => println!("LOADING-BUDGET-UNREGISTER"),
                LoadingEvent::BudgetEarlyExit => {
                    println!("LOADING-EARLY-EXIT slot168=4 (+0x168==4 早退支——失败返回形)")
                }
                LoadingEvent::BudgetWait { remaining_ms } => {
                    println!("LOADING-WAIT remaining_ms={remaining_ms}")
                }
                LoadingEvent::FullScaleSubmitted => println!("LOADING-FULLSCALE"),
                LoadingEvent::TimerDisarmed => println!("LOADING-TIMER-DISARMED"),
                LoadingEvent::Completed => println!("LOADING-COMPLETED (FUN_6f2cdba0 完成体)"),
                _ => {}
            }
        }
        true
    }

    /// 装载完成体直达（槽3 case2 = `FUN_6f2cdba0`；E-0271④）。
    // 运行期对外接口（测试承载 + 后续输入通道消费；lib 目标内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn loading_complete(&mut self) -> bool {
        let Some(rt) = self.loading.as_mut() else {
            println!("LOADING-COMPLETE-NONE reason=loading-rt-absent");
            return false;
        };
        rt.pump_case2();
        println!(
            "LOADING-COMPLETE-DIRECT completed={} fullscale={}",
            rt.completed,
            rt.log
                .iter()
                .filter(|e| matches!(
                    e,
                    crate::glue::loadingpump::LoadingEvent::FullScaleSubmitted
                ))
                .count()
        );
        true
    }

    /// 屏 22 槽带填装一行（`FUN_6f2ddcc0`；E-0287D ⑦⑧ 屏 1 CLoading 属主）。
    ///
    /// 显式输入：`pass`＝三趟之一（分档门体级未钉，按调用方给定）、
    /// `ready_at_build`＝槽记录 `+0x268==1`、`row_height`＝原版
    /// `vt[(行+0xb4)]+0x1c` 度量值（度量体未建模）。返回 `false`＝装载运行期/
    /// 带未建（含已释放）。
    // 运行期对外接口（测试承载 + 未来就绪流/玩家记录生产方；lib 内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn loading_band_push_player(
        &mut self,
        pass: crate::fdf::slot55::loading_band::BandPass,
        player_id: u8,
        ready_at_build: bool,
        row_height: f32,
    ) -> bool {
        let Some(rt) = self.loading.as_mut() else {
            println!("LOADING-BAND-PUSH-NONE player={player_id} reason=loading-rt-absent");
            return false;
        };
        let Some(band) = rt.band.as_mut() else {
            println!("LOADING-BAND-PUSH-NONE player={player_id} reason=band-absent");
            return false;
        };
        let record = crate::fdf::slot55::loading_band::PlayerRecord::new(player_id)
            .ready_at_build(ready_at_build);
        let events = band.append_row(&mut self.rt.mgr.arena, pass, &record, row_height);
        Self::report_band_events(&events);
        true
    }

    /// 屏 22 就绪广播（`FUN_6f2e7960`；E-0287D ⑨ 屏 1 槽 11 每帧消费）。
    ///
    /// `ids`＝本帧新增就绪 id 字节（写 `+0x1d4`/`+0x1d8` 的显式生产入口）；
    /// `custom_present`＝`+0x1e4` 自定义装载屏资产在场旗标（非 0＝自定义路，
    /// 门关保留游标）。
    // 运行期对外接口（测试承载 + 未来就绪流生产方；lib 内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn loading_band_ready(&mut self, ids: &[u8], custom_present: bool) -> bool {
        let Some(rt) = self.loading.as_mut() else {
            println!("LOADING-BAND-READY-NONE reason=loading-rt-absent");
            return false;
        };
        let Some(band) = rt.band.as_mut() else {
            println!("LOADING-BAND-READY-NONE reason=band-absent");
            return false;
        };
        let count = band.push_ready(ids);
        let events = band.consume_ready(u32::from(custom_present));
        Self::report_band_events(&events);
        println!(
            "LOADING-BAND-READY-STATE count={count} cursor={}",
            band.cursor
        );
        true
    }

    /// 屏 22 带释放（`FUN_6f2ab620` 删除析构两 tag：`+0x1d8` 流／`+0x1c4` 数组）。
    // 运行期对外接口（测试承载 + 切屏拆除方；lib 内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn loading_band_release(&mut self) -> bool {
        let Some(rt) = self.loading.as_mut() else {
            println!("LOADING-BAND-RELEASE-NONE reason=loading-rt-absent");
            return false;
        };
        let Some(band) = rt.band.as_mut() else {
            println!("LOADING-BAND-RELEASE-NONE reason=band-absent");
            return false;
        };
        let events = band.release();
        Self::report_band_events(&events);
        true
    }

    /// 槽带事件结构化行（形同其他装载臂日志；执行站锚见 `loading_band` 模块）。
    fn report_band_events(events: &[crate::fdf::slot55::loading_band::BandEvent]) {
        use crate::fdf::slot55::loading_band::BandEvent as Ev;
        for e in events {
            match e {
                Ev::RowCreated {
                    player_id,
                    pass,
                    frame,
                } => println!("LOADING-BAND-ROW player={player_id} pass={pass:?} frame={frame}"),
                Ev::SubframeBound {
                    player_id,
                    name,
                    field,
                    frame,
                } => println!(
                    "LOADING-BAND-BIND player={player_id} name={name} field=+{field:#x} frame={frame}"
                ),
                Ev::SubframeMissed { player_id, name } => {
                    println!("LOADING-BAND-MISS player={player_id} name={name}")
                }
                Ev::RowAborted {
                    player_id,
                    frame,
                    missing,
                } => println!(
                    "LOADING-BAND-ABORT player={player_id} frame={frame} missing={missing} (槽55 ret 0→行创建中止；不入 +0x1c4 数组)"
                ),
                Ev::ReadyHighlightHidden { player_id, frame } => println!(
                    "LOADING-BAND-HIGHLIGHT player={player_id} frame={frame} vt+0xd0=hide (E-0177 极性)"
                ),
                Ev::ReadyHighlightShown {
                    player_id,
                    frame,
                    source,
                } => println!(
                    "LOADING-BAND-HIGHLIGHT player={player_id} frame={frame} vt+0xd4=show source={source:?}"
                ),
                Ev::CapacityGrown {
                    from,
                    to,
                    quantum_pending,
                } => println!(
                    "LOADING-BAND-GROW capacity={from}->{to} quantum_pending={quantum_pending}"
                ),
                Ev::ConstructionReserved { target } => println!(
                    "LOADING-BAND-RESERVE target={target} (FUN_6f2eb0a0 首段：计数+0xc，EV2 事实⑦/§7.S8)"
                ),
                Ev::ReadyAppended { slot_byte } => {
                    println!("LOADING-BAND-READY-APPEND slot={slot_byte} (去重后 append，EV2 事实⑬)")
                }
                Ev::ReadyDeduped { slot_byte } => {
                    println!("LOADING-BAND-READY-DEDUP slot={slot_byte} (同槽号已在流内)")
                }
                Ev::ReadyConsumed { from, to } => {
                    println!("LOADING-BAND-CURSOR {from}->{to} (+0x1cc=+0x1d4)")
                }
                Ev::ReadyGateClosed { cursor, count } => println!(
                    "LOADING-BAND-GATE-CLOSED cursor={cursor} count={count} (+0x1e4!=0 自定义路：保留游标)"
                ),
                Ev::Cleared { rows } => println!("LOADING-BAND-CLEAR rows={rows}"),
                Ev::Released {
                    rows,
                    stream_bytes,
                } => println!("LOADING-BAND-RELEASE rows={rows} stream_bytes={stream_bytes}"),
                Ev::UseAfterRelease => println!("LOADING-BAND-REUSE-DENIED reason=released"),
            }
        }
    }

    /// 偏好后端全量重载（读链单一源；后端不可用=结构化行不静默）。
    pub(super) fn reload_prefs_from_store(&mut self) {
        let selector = crate::prefs::Selector::All;
        let outcome = match &mut self.prefs_store {
            #[cfg(feature = "win32")]
            MenuPrefsStore::Registry(store) => self
                .rt
                .prefs
                .load_from_registry(store, selector)
                .map(|_| "registry"),
            MenuPrefsStore::Memory(store) => self
                .rt
                .prefs
                .load_from_registry(store, selector)
                .map(|_| "memory"),
            MenuPrefsStore::Unavailable => {
                println!(
                    "PREF-RELOAD-SKIPPED reason=registry-backend-unavailable (结构化降级：控件态读内存缓存)"
                );
                return;
            }
        };
        match outcome {
            Ok(store) => println!("PREF-RELOADED store={store} selector=all why=options-reentry"),
            Err(e) => println!("PREF-RELOAD-ERROR detail={e:?}"),
        }
    }

    /// 按分派顺序消费 AudioApply（E-0127 × E-0279⑮⑯③）。
    fn sync_audio_category(&mut self, since: usize) {
        for event in &self.rt.log[since..] {
            if let ActionEvent::PrefApplied {
                audio: Some(toggle),
                ..
            } = event
            {
                self.director.apply_audio_toggle(*toggle);
            }
        }
    }

    /// Options 控件编辑（`0x400c0064` 直发族；E-0102 事实③ + E-0120 事实④）。
    ///
    /// 输入面=控件自身向槽3 投递的 (case, 值) ——**非坐标命中**（控件名→
    /// 偏好 id 对表未登记，见任务档未决①）。副作用：控件态 `ok_values`
    /// 更新 + 运行期应用（`PrefApplied`），**零落盘**（归 OK 写集）。
    ///
    /// 返回 `false`=通道外 case/载荷错形/当前屏非 3（结构化拒绝）。
    // 运行期对外接口（测试承载 + 后续输入通道消费；lib 目标内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn edit_option_control(&mut self, case: u32, value: OptionsControlValue) -> bool {
        let screen = self.rt.mgr.current;
        if screen != Some(3) {
            println!(
                "OPTIONS-EDIT-NONE case={case} reason=not-options-screen current={}",
                opt_u8(screen)
            );
            return false;
        }
        let since = self.rt.log.len();
        if !self.rt.options_control_edit(case, value) {
            println!(
                "OPTIONS-EDIT-NONE case={case} reason=case-not-in-edit-domain (0x400c0064 对表外/载荷错形)"
            );
            return false;
        }
        for e in &self.rt.log[since..] {
            match e {
                ActionEvent::ControlEdited {
                    case, id, value, ..
                } => println!("OPTIONS-CONTROL-EDIT case={case:#x} id={id:#x} value={value}"),
                ActionEvent::PrefApplied { id, returned, .. } => println!(
                    "OPTIONS-CONTROL-APPLY id={id:#x} returned={returned} (编辑期应用，零落盘)"
                ),
                _ => {}
            }
        }
        // 通道入口直接调用分发（不经点击/定时批）⇒ 位字生效边在此补一次。
        self.sync_audio_category(since);
        self.refresh();
        true
    }

    /// 落盘快照读（诊断/测试面）：**绕过内存缓存直读后端**，键映射与保存侧
    /// 同源（`ENTRY_DATA[id].registry_key()/name`，E-0032 四字段形）。
    ///
    /// 用途=断言「用户编辑值 ↔ 控件态 ↔ 落盘值」三者对应；`None`=后端不可用
    /// 或该 id 未落盘（未写过）。
    // 运行期对外接口（测试承载 + 后续输入通道消费；lib 目标内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn stored_int(&mut self, id: u32) -> Option<i32> {
        use crate::prefs::RegistryStore;
        let entry = crate::prefs::static_entry(id)?;
        let key = entry.registry_key();
        match &mut self.prefs_store {
            #[cfg(feature = "win32")]
            MenuPrefsStore::Registry(s) => s.read_int(&key, entry.name),
            MenuPrefsStore::Memory(s) => s.read_int(&key, entry.name),
            MenuPrefsStore::Unavailable => None,
        }
    }

    /// 当前聚焦帧名解析（编辑框聚焦域∨按钮焦点槽 [`Self::focus_frame`]；
    /// `None`＝无聚焦承载）——全局单焦点槽 `DAT_6fbb9d98` 对合承载（E-0325
    /// 增补十事实㊳：同屏至多一承载位，移交面互斥清位）。屏 3 唯一注册编辑
    /// 框＝`GamePortEditBox`（E-0315 事实⑤ `COptionsMenu::slot55` 注册域，
    /// options_widgets 装配单源）。
    fn current_focus_frame(&self, cur: u8) -> Option<String> {
        match cur {
            3 if self
                .options_widgets
                .as_ref()
                .is_some_and(|o| o.focused_editbox.is_some()) =>
            {
                Some("GamePortEditBox".to_string())
            }
            4 if self.sp_profile.as_ref().is_some_and(|p| p.edit.focused) => {
                Some("NewProfileEditBox".to_string())
            }
            8 if self
                .lan_join
                .as_ref()
                .is_some_and(|j| j.player_name.focused) =>
            {
                Some("PlayerNameEditBox".to_string())
            }
            11 if self
                .lan_chatroom
                .as_ref()
                .is_some_and(|c| c.chat_input.focused) =>
            {
                Some("ChatEditBox".to_string())
            }
            3 | 4 | 8 | 11 => self
                .focus_frame
                .as_ref()
                .filter(|(s, _)| *s == cur)
                .map(|(_, n)| n.clone()),
            _ => None,
        }
    }

    /// 全焦点承载清位（编辑框聚焦域＋按钮焦点槽；E-0061 `FUN_6f09cca0` 旧
    /// `+0xb0` 失焦面＋增补十事实㊳ 槽44 `FUN_6f0befa0`＝清域A bit1（激活·持焦
    /// 显示位，事实㊷ 位名定谳）＋同通知对合＝产品失焦面单点）。
    fn defocus_all(&mut self, cur: u8) {
        match cur {
            3 => {
                if let Some(o) = self.options_widgets.as_mut() {
                    o.blur_editbox_for_control_click();
                }
            }
            4 => {
                if let Some(p) = self.sp_profile.as_mut() {
                    p.edit.set_focused(false);
                }
            }
            8 => {
                if let Some(j) = self.lan_join.as_mut() {
                    j.player_name.set_focused(false);
                }
            }
            11 => {
                if let Some(c) = self.lan_chatroom.as_mut() {
                    c.chat_input.set_focused(false);
                }
            }
            _ => {}
        }
        if self.focus_frame.as_ref().is_some_and(|(s, _)| *s == cur) {
            self.focus_frame = None;
        }
    }

    /// 环目标接受（E-0325 增补十事实㊳ 槽43 试接接受对合）：编辑框目标＝聚焦
    /// 写（`set_focused(true)`＝域A|=2 编辑框承载）；按钮目标＝按钮焦点槽
    /// [`Self::focus_frame`] 写入（域A bit1（激活·持焦显示位）|=2 承载；可见
    /// 效应＝槽66 状态重选＝四态名集已定谳〔`tabnav::BUTTON_TEXTURE_STATE_NAMES`〕
    /// 而纹理槽位名沿留⇒索引通道未建不接线）。返回是否编辑框目标。屏 8 声明环无编辑框入边
    /// （五帧开链）＝臂形完备性保留（语料钉，`menu_tabring_e0325`）。
    fn accept_ring_target(&mut self, cur: u8, target: &str) -> bool {
        match (cur, target) {
            (4, "NewProfileEditBox") => {
                if let Some(p) = self.sp_profile.as_mut() {
                    p.edit.set_focused(true);
                }
                true
            }
            (8, "PlayerNameEditBox") => {
                if let Some(j) = self.lan_join.as_mut() {
                    j.player_name.set_focused(true);
                }
                true
            }
            (11, "ChatEditBox") => {
                if let Some(c) = self.lan_chatroom.as_mut() {
                    c.chat_input.set_focused(true);
                }
                true
            }
            (3, _) | (4, _) | (8, _) | (11, _) => {
                self.focus_frame = Some((cur, target.to_string()));
                false
            }
            _ => false,
        }
    }

    /// FDF 域 Tab 环步进臂（MENU-FOCUS5-W R184；[`super::tabnav`] 声明环表
    /// 消费——E-0325 增补十事实㉟ 注册记录解析＝环边数据源＋事实㊱ 环构建
    /// 五路模型＋事实㊳ 按钮焦点面＋增补九事实㉞ 查不得自拒；R179
    /// `tab_handover_editbox` 基座升级）。当前聚焦帧（编辑框或按钮槽）在环
    /// ＝按声明出边移交（旧焦点失焦＝`FUN_6f09cca0` 移交面；目标编辑框＝
    /// 聚焦写＝环回边承载〔屏 11 `CancelButton→ChatEditBox`/屏 4
    /// `ProfileButton→NewProfileEditBox`＝R179「环回边不可承载」登记闭合〕；
    /// 目标按钮＝槽接受）；环外帧/声明开链端＝自拒零焦点写（事实㉞ 查不得
    /// 臂对合；开链端闭合边＝slot55 默认环边＝增补十沿留4 登记不造）。返回
    /// true＝承接（环臂已答，不落 E-0094 域步进——两域互斥门＝工程接线
    /// 声明；无聚焦承载＝false＝R179 未聚焦落既有臂维持）。
    fn tab_ring_step(&mut self, cur: u8) -> bool {
        let Some(name) = self.current_focus_frame(cur) else {
            return false;
        };
        match super::tabnav::ring_next(cur, &name) {
            Some(target) => {
                // 移交＝旧焦点失焦＋新焦点接受（E-0061 移交面＋事实㊳ 接受闭环；
                // notify vt+0xf0→0x40090068 fire＝契约面，观察者未登记）。
                self.defocus_all(cur);
                let editbox_target = self.accept_ring_target(cur, target);
                let accept = if editbox_target { "EDITBOX" } else { "BUTTON" };
                println!(
                    "TAB-NAV screen={cur} host=\"{name}\" next=\"{target}\" accept={accept} (声明环边移交；旧焦点槽44 失焦对合)"
                );
                true
            }
            None => {
                let member = super::tabnav::ring_is_member(cur, &name);
                println!(
                    "TAB-NAV screen={cur} host=\"{name}\" step=REJECT ({}＝零焦点写自拒〔增补九事实㉞ 查不得臂对合〕)",
                    if member {
                        "声明开链端＝闭合边属 slot55 默认环边＝增补十沿留4 登记不造"
                    } else {
                        "环外帧＝查不得"
                    }
                );
                true
            }
        }
    }

    /// 键面运行期（E-0094④ 键面归类→tab/return/space/escape。批尾 pump 消费
    /// 延迟切屏边沿+可见状态单源重走）。
    pub fn feed_face(&mut self, face: KeyFace, r: &InputReadings) {
        // 弹窗模态门（E-0246 [0x5f] 屏隐藏模型）：屏输入死——**键面已证例外**
        // =弹窗键处理器 FUN_6f297630（E-0272 事实③+刀三字节复译）：
        // 回车 0x201/ESC 0x200 双门→点击音+close(ECX=宿主延迟切屏域,1)。
        if super::mouse::dialog_blocks(self) {
            let engine_key = match face {
                KeyFace::Return => 0x201,
                KeyFace::Escape => ESC_KEY_CODE,
                _ => 0,
            };
            if engine_key != 0 && super::mouse::popup_key_close(self, engine_key) {
                return;
            }
            println!(
                "DIALOG-BLOCK input=key face={face:?} (屏隐藏期键面不路由——已证键路仅 ESC/回车)"
            );
            return;
        }
        // Title case1（E-0126⑩ 事件1→SetScreen(2)）：触发源宿主侧未逐键取证，
        // 菜单相位以四导航键面显式承载并统一走音频过渡入口（工程接线声明）。
        // **鼠标不承接此触发**（E-0244 无 Title 鼠标注册控件面——不以鼠标=Enter
        // 替代，见 consume_click HIT-MISS 支）。
        if self.rt.mgr.current == Some(0) {
            if matches!(
                face,
                KeyFace::Tab | KeyFace::Return | KeyFace::Space | KeyFace::Escape
            ) {
                self.switch_with_audio(2, "title-case1");
                self.refresh();
            } else {
                println!("UNROUTED-KEY face=unrouted screen=0 (E-0102 口径：不在库键不造)");
            }
            return;
        }
        let Some(cur) = self.rt.mgr.current else {
            return;
        };
        let mark = self.batch_mark();
        match face {
            KeyFace::Tab => {
                // FDF 域 Tab 环臂先行（MENU-FOCUS5-W R184 环模型升级＝增补十事实
                // ㉟㊱㊳ 消费；编辑框/按钮焦点槽聚焦＝声明环步进移交或查不得
                // 自拒承接）。**Shift 位移出门＝事实㊴ 销案对合**：FDF 域 Tab 臂
                // 无 Shift 判定（主臂带零修饰键探针＋键码 0x203 无修饰位，
                // K11g）⇒ Shift+Tab ≡ Tab＝同臂同移交/自拒；ctrl/alt 两支＝两域
                // 互斥门工程声明维持（跨域关系未取证域，R178 先例）——按下时
                // 落 E-0094 域既有转录面（win32 域 Shift=backward＝另一域不混
                // 用）。无聚焦承载＝false＝落 E-0094 域步进（R179 承载维持）。
                let handed = !r.ctrl && !r.alt && self.tab_ring_step(cur);
                if !handed {
                    let nav = nav_input(&self.rt, cur, r);
                    for e in self.rt.tab_key(cur, &nav) {
                        print_kbdnav(&e);
                    }
                }
            }
            KeyFace::Return => {
                let out = self.rt.return_key(cur, &MENU_ACTIVATE_GATE);
                self.after_activation(cur, &out);
            }
            KeyFace::Space => {
                let out = self.rt.space_key(cur, &MENU_ACTIVATE_GATE);
                self.after_activation(cur, &out);
            }
            KeyFace::Escape => {
                // E-0323②⑤：屏 8 ESC 先保存非空玩家名到偏好 0x41；屏 11 ESC 触发 case 1 Cancel（退回 DAT_6fb69028）。
                if cur == 8 {
                    if let Some(lj) = self.lan_join.as_ref() {
                        if lj.save_to_prefs(&mut self.rt.prefs) {
                            self.save_prefs(&[crate::glue::lansession::LAN_PLAYER_NAME_PREF_ID]);
                        }
                    }
                } else if cur == 11 {
                    self.rt.dispatch_case(11, 1, 0);
                    self.pump_batch(Some(cur), mark);
                    return;
                }
                // MainMenu 槽21 分流输入 None（realm 态/栈尾值=宿主态，E-0121③
                // 沿留⑤——路由登记不执行）；Options=Cancel 同体执行面；SP=N 表
                // 直切族（E-0064③）——逐屏分档见 kbdnav escape_key 档注。
                let out = self.rt.escape_key(cur, ESC_KEY_CODE, None);
                for e in &out {
                    print_kbdnav(e);
                }
            }
            KeyFace::Unrouted => {
                println!("UNROUTED-KEY face=unrouted screen={cur} (E-0102 口径：不在库键不造)");
            }
        }
        self.pump_batch(Some(cur), mark);
    }

    /// 激活批后置：扩屏 case 路由（E-0123/E-0125/E-0126 退场语义消费——
    /// 路由门=`ROUTE_SCREENS`；首批三屏 case 全在 evtrt 内分发）。
    pub(super) fn after_activation(&mut self, cur: u8, out: &[KbdNavEvent]) {
        for e in out {
            print_kbdnav(e);
        }
        if screenmgr::ROUTE_SCREENS.contains(&cur) {
            let cases: Vec<u32> = out
                .iter()
                .filter_map(|e| match e {
                    KbdNavEvent::Dispatched { case, .. } => Some(*case),
                    _ => None,
                })
                .collect();
            for case in cases {
                let log0 = self.rt.mgr.log.len();
                match self.rt.mgr.route_case(cur, case) {
                    Ok(()) => {
                        for e in &self.rt.mgr.log[log0..] {
                            if let ScreenEvent::Ext(x) = e {
                                println!("EXT-EVENT screen={cur} case={case:#x} event={x:?}");
                            }
                        }
                    }
                    Err(screenmgr::RouteError::UnknownCase { screen, code }) => {
                        println!("ROUTE-UNKNOWN screen={screen} case={code:#x} (case 表=在案全集)");
                    }
                    Err(screenmgr::RouteError::ScreenUnsupported(i)) => {
                        println!("UNIMPLEMENTED-SCREEN screen={i} reason=route-gate");
                    }
                }
            }
        }
    }

    /// 按角层序列请求查询真实媒体时长秒数（E-0306 增补二事实㉓×E-0270 事实⑤）：
    /// 通过 [`crate::seqreq::SequenceQueue::submit`] 对已装配的真实角层模型
    /// （`TopLeftPanel-Expansion.mdx` / `TopRightPanel-Expansion.mdx`）元数据求取
    /// 首候选时长；层模型缺席或零匹配时返回 `0.0`（走 `FUN_6f7c0480` 媒体缺席停摆臂）。
    pub fn query_corner_media_duration(&self, layer: u8, ids: &[u32]) -> f32 {
        use super::cornerseq::{LAYER_CORNERS, LAYER_TOP_LEFT, LAYER_TOP_RIGHT};
        use crate::seqreq::{SequenceQueue, SpriteRng, SubmitOutcome, FLAG_REPLACE};

        let slots: &[usize] = match layer {
            LAYER_TOP_LEFT => &[0],
            LAYER_TOP_RIGHT => &[1],
            LAYER_CORNERS => &[0, 1],
            _ => return 0.0,
        };
        let mut best = 0.0_f32;
        for &slot in slots {
            let Some(cm) = self.corner_models.get(slot) else {
                continue;
            };
            let mut q = SequenceQueue::new();
            let mut rng = SpriteRng::default();
            if let SubmitOutcome::Submitted { duration_sec, .. } =
                q.submit(ids, FLAG_REPLACE, &cm.seq_meta, &mut rng)
            {
                if duration_sec > best {
                    best = duration_sec;
                }
            }
        }
        best
    }

    /// 同步目标屏各 CEventTimer tag 的真实角层媒体时长（E-0306 增补二事实㉓×E-0270⑤）。
    ///
    /// 注：Campaign(7) 3D 场景精灵 `[+0x3d4]` 尚未在 `menuflow` 装配，故 `(7, 0x13)` 维持
    /// 缺席 `0.0`（经 `FUN_6f2ee7a0` `+0.2s` 实效 `0.2s`）；`(7, 0x15)` 取同体 `FUN_6f2ce650`
    /// 升回角层请求 `FUN_6f2e9640(4, {0})`（`Birth` = `0.667s`）。
    pub(super) fn sync_timer_media_for_screen(&mut self, screen: u8) {
        use super::cornerseq::{LAYER_CORNERS, LAYER_TOP_LEFT, LAYER_TOP_RIGHT};
        match screen {
            2 => {
                let d_open = self.query_corner_media_duration(LAYER_TOP_LEFT, &[24, 0]);
                let d_close = self.query_corner_media_duration(LAYER_TOP_LEFT, &[24, 1]);
                self.rt.set_timer_media_duration(2, 0x0e, d_open);
                self.rt.set_timer_media_duration(2, 0x0f, d_close);
            }
            3 => {
                let d_open = self.query_corner_media_duration(LAYER_TOP_LEFT, &[23, 3]);
                let d_close = self.query_corner_media_duration(LAYER_TOP_LEFT, &[23, 3, 4]);
                self.rt.set_timer_media_duration(3, 0x11, d_open);
                self.rt.set_timer_media_duration(3, 0x12, d_close);
            }
            4 => {
                let d_exit = self.query_corner_media_duration(LAYER_TOP_RIGHT, &[7, 1]);
                let d_reload = self.query_corner_media_duration(LAYER_TOP_RIGHT, &[7, 1, 4]);
                self.rt
                    .set_timer_media_duration(4, crate::glue::cases::SP_EXIT_CASE, d_exit);
                self.rt.set_timer_media_duration(4, 0x1b, d_reload);
            }
            5 => {
                let d_open = self.query_corner_media_duration(LAYER_TOP_RIGHT, &[8, 3]);
                let d_close = self.query_corner_media_duration(LAYER_TOP_RIGHT, &[8, 3, 4]);
                self.rt.set_timer_media_duration(5, 4, d_open);
                self.rt.set_timer_media_duration(5, 5, d_close);
            }
            7 => {
                let d_birth = self.query_corner_media_duration(LAYER_CORNERS, &[0]);
                self.rt.set_timer_media_duration(7, 0x15, d_birth);
            }
            _ => {}
        }
    }

    /// 显式墙钟定时器泵（E-0270 事实⑤「消费指引」×E-0170；对齐 [`Self::pump_loading_tick`]
    /// 显式 `now` 先例）：推进墙钟至 `now_secs`，仅弹出并派发 `deadline <= now_secs` 的
    /// `CaseTimer`，打印 `TIMER-EXPIRED`/`TIMER-SWITCHED`，同步新屏媒体时长并在发生触发时
    /// 单源重走 `refresh()`。返回本轮派发数。
    pub fn pump_case_timers(&mut self, now_secs: f64) -> usize {
        let timer_since = self.rt.log.len();
        let fired = self.rt.pump_case_timers(now_secs);
        self.sync_audio_category(timer_since);
        let mut switched_targets = Vec::new();
        for e in &self.rt.log[timer_since..] {
            match e {
                ActionEvent::TimerExpired { screen, tag } => println!(
                    "TIMER-EXPIRED screen={screen} tag={tag:#x} now={now_secs:.3}s (E-0170×E-0270⑤ 墙钟到期回投——tag 即 case 号)"
                ),
                ActionEvent::ScreenSwitched { from, to } => {
                    println!("TIMER-SWITCHED from={} to={}", opt_u8(*from), to);
                    switched_targets.push(*to);
                }
                _ => {}
            }
        }
        for to in switched_targets {
            self.sync_timer_media_for_screen(to);
        }
        let mut confirm_changed = false;
        if self.rt.mgr.current == Some(3) {
            if let Some(effect) = self
                .options_widgets
                .as_mut()
                .and_then(|ow| ow.pump_confirm(now_secs))
            {
                self.apply_options_widget_effects(vec![effect]);
                confirm_changed = true;
            }
        }
        let mut map_info_changed = false;
        // `CMapInfoPane::Tick`（`0x6f2d8330`，200ms 防抖装载；E-0317⑤）按「持地图信息面的文件列表屏」
        // 泵送＝`file_list_for_screen_mut` 的全部屏（5/6/9/10/13/14）。屏 9/10 原漏：E-0325 C3/C4 接入
        // 列表态时未扩本块，换选后 `SetMapPath` 只置脏标、右栏停留在入场首项（产物离屏读数暴露）。
        if let Some(cur) = self.rt.mgr.current {
            let now_ms = (now_secs.max(0.0) * 1000.0) as u32;
            if self
                .file_list_for_screen_mut(cur)
                .is_some_and(|ml| ml.tick_map_info(now_ms))
            {
                map_info_changed = true;
            }
        }
        // E-0331 增补 C4：屏 8 选中房间联动——case 4 清空体→选中条目（创建者/速度/地图路径）；
        // `MapInfoPane` 200ms 防抖装载复用屏 9 地图列表的同一装载源。
        if self.rt.mgr.current == Some(8) {
            let now_ms = (now_secs.max(0.0) * 1000.0) as u32;
            let loader = self
                .lm_create_list
                .as_ref()
                .map(|lmc| lmc.map_info_loader());
            if let Some(lj) = self.lan_join.as_mut() {
                let _ = super::lan::lmjoin_summary::sync_selection_summary(lj, now_ms);
                if let Some(load) = loader.as_ref() {
                    if lj.map_info.tick(now_ms, load) {
                        map_info_changed = true;
                    }
                }
            }
        }
        // `CEditBox` 光标闪烁：槽 11 `FUN_6f0afbe0(dt)` 每帧推进（`dt`＝相邻两帧泵的墙钟差，
        // 首帧 0；只泵当前屏的编辑框——基体 `FUN_6f0a3680` 对不在更新面的帧返 0＝不推进）。
        let caret_toggled = self.pump_editbox_caret(now_secs);
        // CScrollBar 按住自动重复＝slot11 泵 `FUN_6f0abb20`（E-0325 增补六事实⑱；
        // MENU-INPUT-W W2 R169）：每帧累计、0.125f 过门重发一步——与 caret 泵同站推进。
        let sb_stepped = self.pump_chat_scrollbar_repeat(now_secs);
        if (fired > 0 && !confirm_changed) || map_info_changed || caret_toggled || sb_stepped {
            self.refresh();
        }
        fired
    }

    /// 当前屏 `CEditBox` 的槽 11 推进（E-0108d raw `FUN_6f0afbe0`；状态转录在
    /// [`crate::glue::widgets::EditBoxState::tick`]）。返回 `true`＝有光标显隐翻转
    /// （调用方据此重走画面）。未聚焦/闪烁使能清零的编辑框不受影响。
    pub fn pump_editbox_caret(&mut self, now_secs: f64) -> bool {
        // 帧间隔源同粒子面先例（`particle_dt_secs`，E-0322 C2）：时钟不前进＝0。
        let dt = match self.caret_pump_prev_secs {
            Some(prev) if now_secs > prev => (now_secs - prev) as f32,
            _ => 0.0,
        };
        self.caret_pump_prev_secs = Some(now_secs);
        let mut toggled = false;
        match self.rt.mgr.current {
            Some(3) => {
                if let Some(ow) = self.options_widgets.as_mut() {
                    for (_, _, eb) in ow.editboxes.values_mut() {
                        toggled |= eb.tick(dt);
                    }
                }
            }
            Some(8) => {
                if let Some(lj) = self.lan_join.as_mut() {
                    toggled |= lj.player_name.tick(dt);
                }
            }
            // 屏 4 `NewProfileEditBox`（E-0315 C5 光标链；槽 55 初始化两站见 sp_profile）。
            Some(4) => {
                if let Some(pb) = self.sp_profile.as_mut() {
                    toggled |= pb.edit.tick(dt);
                }
            }
            Some(11) => {
                if let Some(chat) = self.lan_chatroom.as_mut() {
                    toggled |= chat.chat_input.tick(dt);
                }
            }
            _ => {}
        }
        toggled
    }

    /// 屏 11 `ChatScrollBar` 按住自动重复泵（E-0325 增补六事实⑱ C-SB2-4；MENU-INPUT-W
    /// W2 R169）：slot11（vt+0x2c）`FUN_6f0abb20` 每帧推进——基座更新门 `FUN_6f0a3680`
    /// 为真→重复体 `FUN_6f0abd20(dt)`；转录面 [`crate::glue::textarea::TextAreaState::scrollbar_repeat_pump`]。
    /// `base_update=true`＝当前屏在更新面（产品承载同 [`Self::pump_editbox_caret`]
    /// 「不在更新面的帧返 0＝不推进」先例）；方向判 `inc_pressed`＝按下部件为 inc
    /// （域A bit2＝pressed，槽14 所置——相位域 owner＝屏 11 按下登记
    /// `chat_scrollbar_pressed`）。返回 `true`＝重发一步（调用方据此重走画面）。
    fn pump_chat_scrollbar_repeat(&mut self, now_secs: f64) -> bool {
        let dt = match self.chat_scrollbar_pump_prev_secs {
            Some(prev) if now_secs > prev => (now_secs - prev) as f32,
            _ => 0.0,
        };
        self.chat_scrollbar_pump_prev_secs = Some(now_secs);
        if self.rt.mgr.current != Some(11) {
            return false;
        }
        let inc_pressed = self.lan_chatroom.as_ref().is_some_and(|c| {
            c.chat_scrollbar_pressed == Some(crate::glue::textarea::ScrollBarPartKind::IncButton)
        });
        self.lan_chatroom
            .as_mut()
            .is_some_and(|chat| chat.chat_area.scrollbar_repeat_pump(dt, true, inc_pressed))
    }

    /// 当前屏编辑框光标可见位（状态源：屏 3 聚焦编辑框／屏 8 玩家名框／屏 11 聊天框——
    /// 与 `pump_editbox_caret` 同一张屏表）。
    pub(crate) fn caret_visible_now(&self) -> bool {
        match self.rt.mgr.current {
            Some(3) => self.options_widgets.as_ref().is_some_and(|ow| {
                ow.focused_editbox
                    .and_then(|f| ow.editboxes.get(&f))
                    .is_some_and(|(_, _, eb)| eb.caret_visible)
            }),
            Some(8) => self
                .lan_join
                .as_ref()
                .is_some_and(|lj| lj.player_name.caret_visible),
            Some(11) => self
                .lan_chatroom
                .as_ref()
                .is_some_and(|chat| chat.chat_input.caret_visible),
            // 屏 4 `NewProfileEditBox`（槽 55 载体；E-0315 事实⑤ 光标面）。
            Some(4) => self
                .sp_profile
                .as_ref()
                .is_some_and(|pb| pb.edit.caret_visible),
            _ => false,
        }
    }

    /// 光标显隐与画面载体对齐：原版光标帧隐/显（`vt+0xd0`/`vt+0xd4`）即标脏重绘；
    /// 产品画面只在 `refresh()` 重建，故鼠标事件路由完后核对一次——聚焦/失焦改了
    /// 光标可见位而事件未被消费（如点在编辑框外的空白处）时补走一次画面。
    pub(crate) fn sync_caret_visual(&mut self) {
        if self.caret_visible_now() != self.frame_caret_visible {
            self.refresh();
        }
    }

    /// 分辨率投影行五元组控件态镜像登记（E-0337 增补 R141 §⑤/契约 E2）：
    /// `ok_values` id0..id4＝`FUN_6f29b260` OK 五连写值源（装载=选中行初值、
    /// 确认=新行、回滚=已提交行）。产品承载＝控件态缓存（原版等价物＝投影
    /// 数组取行），零偏好写、零日志边沿。显示表空＝无行可写，跳过不猜测。
    pub fn sync_resolution_ok_row_values(&mut self) {
        let Some(row) = self
            .options_widgets
            .as_ref()
            .and_then(|ow| ow.resolution_ok_row())
        else {
            return;
        };
        for (i, v) in row.iter().enumerate() {
            self.rt.ok_values.insert(i as u32, *v);
        }
    }

    /// 消费 Options 表单控件交互副作用（E-0315 C2–C5）：同步 `rt.ok_values`/`rt.prefs`
    /// 与派生项，记录结构化日志并单源刷新视觉帧。
    pub fn apply_options_widget_effects(
        &mut self,
        effects: Vec<super::options_widgets::OptionsWidgetEffect>,
    ) {
        use super::options_widgets::OptionsWidgetEffect;
        use crate::glue::widgets::ConfirmOutcome;
        if effects.is_empty() {
            return;
        }
        for eff in effects {
            match eff {
                OptionsWidgetEffect::PrefEdited {
                    pref_id,
                    value,
                    case,
                } => {
                    self.rt.ok_values.insert(pref_id, value);
                    let _ = self.rt.prefs.write_int(pref_id, value);
                    if let Some(c) = case {
                        let _ = self
                            .rt
                            .options_control_edit(c, OptionsControlValue::One(value));
                    }
                    println!(
                        "OPTIONS-WIDGET-EDIT id={pref_id:#x} value={value} case={:?} (E-0315 C2–C5)",
                        case
                    );
                }
                OptionsWidgetEffect::TextureQualityDerived {
                    sel,
                    miplevel,
                    texcolordepth,
                } => {
                    self.rt.ok_values.insert(8, sel);
                    self.rt.ok_values.insert(9, miplevel);
                    self.rt.ok_values.insert(10, texcolordepth);
                    let _ = self.rt.prefs.write_int(8, sel);
                    let _ = self.rt.prefs.write_int(9, miplevel);
                    let _ = self.rt.prefs.write_int(10, texcolordepth);
                    let _ = self
                        .rt
                        .options_control_edit(0x0e, OptionsControlValue::One(sel));
                    println!(
                        "OPTIONS-TEXQUALITY-DERIVE sel={sel} miplevel={miplevel} texcolordepth={texcolordepth} (FUN_6f298fe0)"
                    );
                }
                OptionsWidgetEffect::ResolutionConfirmOpened {
                    previous_mode,
                    pending_mode,
                } => {
                    println!(
                        "OPTIONS-CONFIRM-OPEN prev={previous_mode} pending={pending_mode} countdown=15s (E-0315 C5 FUN_6f29e790+FUN_6f29f580)"
                    );
                }
                OptionsWidgetEffect::ConfirmResolved(out) => match out {
                    ConfirmOutcome::Ticked { remaining } => {
                        println!("OPTIONS-CONFIRM-TICK remaining={remaining}s (E-0315 C5)");
                    }
                    ConfirmOutcome::Confirmed { committed_mode } => {
                        // E2（E-0337 增补 R141 §⑤）：原版确认 case 0x17（FUN_6f2960d0）
                        // 只提交表索引 `[+0x1ec]`——零偏好写（偏好写入时机=OK 流
                        // FUN_6f29b260）。此处撤旧「确认即写偏好 id0/1/2/4」偏离；
                        // ok_values id0..id4＝投影行五元组控件态镜像（OK 五连写
                        // 值源，非偏好写、零日志边沿）。
                        self.sync_resolution_ok_row_values();
                        println!(
                            "OPTIONS-CONFIRM-OK committed_mode={committed_mode} (case 0x17 FUN_6f2960d0 只提交索引；偏好写入=OK 流五连写)"
                        );
                    }
                    ConfirmOutcome::Reverted { restored_mode } => {
                        // E3（E-0337 增补 R141 §⑤）：回滚＝选中回滚 `[+0x1ec]`＋
                        // 按已提交行重切显示模式——产品窗口化预览无设备重切面
                        // （FUN_6f0e3290 设备链无产品承载），选中/控件态回滚承载
                        // 后镜像随行（OK 五连写值源=已提交行）。
                        self.sync_resolution_ok_row_values();
                        println!(
                            "OPTIONS-CONFIRM-REVERT restored_mode={restored_mode} (case 0x18 FUN_6f296100；设备重切面沿留=真机验证窗)"
                        );
                    }
                },
                OptionsWidgetEffect::VisualOnly => {}
            }
        }
        self.refresh();
    }

    /// 聚焦中 `CEditBox` 字符输入（E-0315 C5）。
    pub fn feed_options_char(&mut self, ch: char) -> bool {
        if self.rt.mgr.current != Some(3) {
            return false;
        }
        let Some(effects) = self
            .options_widgets
            .as_mut()
            .and_then(|ow| ow.handle_char_input(ch))
        else {
            return false;
        };
        self.apply_options_widget_effects(effects);
        true
    }

    /// 聚焦中 `CEditBox` 特殊编辑键或 `OptionsConfirmDialog` 确认/取消键（E-0315 C5）。
    pub fn feed_options_key(&mut self, engine_key: u32) -> bool {
        if self.rt.mgr.current != Some(3) {
            return false;
        }
        if let Some(ow) = self.options_widgets.as_mut() {
            if ow.confirm.open {
                let eff = match engine_key {
                    0x201 => ow.confirm_resolution_ok(),
                    0x200 => ow.confirm_resolution_cancel(),
                    _ => None,
                };
                if let Some(e) = eff {
                    self.apply_options_widget_effects(vec![e]);
                    return true;
                }
                return true;
            }
            if let Some(effects) = ow.handle_edit_key(engine_key) {
                self.apply_options_widget_effects(effects);
                return true;
            }
        }
        false
    }

    /// 按屏号取共享文件/地图列表运行态只读引用（屏 5/6/13/14；E-0316/E-0320）。
    pub fn file_list_for_screen(
        &self,
        screen: u8,
    ) -> Option<&super::maplist::SkirmishMapListState> {
        match screen {
            5 => self.map_list.as_ref(),
            6 => self.custom_campaign_list.as_ref(),
            9 => self.lm_create_list.as_ref(),
            10 => self.lm_load_list.as_ref(),
            13 => self.view_replay_list.as_ref(),
            14 => self.load_saved_list.as_ref(),
            _ => None,
        }
    }

    /// 按屏号取共享文件/地图列表运行态可变引用（屏 5/6/9/10/13/14；E-0316/E-0320/E-0323）。
    pub fn file_list_for_screen_mut(
        &mut self,
        screen: u8,
    ) -> Option<&mut super::maplist::SkirmishMapListState> {
        match screen {
            5 => self.map_list.as_mut(),
            6 => self.custom_campaign_list.as_mut(),
            9 => self.lm_create_list.as_mut(),
            10 => self.lm_load_list.as_mut(),
            13 => self.view_replay_list.as_mut(),
            14 => self.load_saved_list.as_mut(),
            _ => None,
        }
    }

    /// 局域网屏（屏 8 `PlayerNameEditBox` / 屏 11 `ChatEditBox`）字符输入（E-0323 C2/C5）。
    pub fn feed_lan_char(&mut self, ch: char) -> bool {
        if self.dialog_visible() {
            return false;
        }
        let handled = match self.rt.mgr.current {
            Some(8) => self.lan_join.as_mut().is_some_and(|lj| lj.handle_char(ch)),
            Some(11) => self
                .lan_chatroom
                .as_mut()
                .is_some_and(|chat| chat.handle_char(ch)),
            _ => false,
        };
        if handled {
            self.refresh();
        }
        handled
    }

    /// 局域网屏（屏 8 `PlayerNameEditBox` / 屏 11 `ChatEditBox`）编辑键输入（E-0323 C2/C5）。
    pub fn feed_lan_key(&mut self, engine_key: u32) -> bool {
        if self.dialog_visible() {
            return false;
        }
        match self.rt.mgr.current {
            Some(8) => {
                let handled = self
                    .lan_join
                    .as_mut()
                    .is_some_and(|lj| lj.handle_edit_key(engine_key));
                if handled {
                    self.refresh();
                }
                handled
            }
            Some(11) => {
                let outcome = self
                    .lan_chatroom
                    .as_mut()
                    .map(|chat| chat.handle_edit_key(engine_key))
                    .unwrap_or(super::lan::ChatKeyOutcome::Ignored);
                match outcome {
                    super::lan::ChatKeyOutcome::Ignored => false,
                    super::lan::ChatKeyOutcome::Consumed => {
                        self.refresh();
                        true
                    }
                    super::lan::ChatKeyOutcome::Submitted => {
                        // 真局域网：把文本经网络发送（房主广播 0x0F / 客机发 0x28）；
                        // submit_chat 的本地回显由网络泵的 ChatReceived 覆盖房主，
                        // 客机本地回显在下方手动追加（原版本地立即回显）。
                        let pending = self.lan_chatroom.as_ref().map(|c| {
                            (
                                c.chat_input.text.clone(),
                                c.multiplayer,
                                c.my_pid,
                                c.host_player.clone(),
                            )
                        });
                        if let Some((text, multi, my_pid, _my_name)) = pending {
                            if multi {
                                self.lan_net.send_lobby_chat(&text);
                                if self.lan_net.is_client() {
                                    if let Some(chat) = self.lan_chatroom.as_mut() {
                                        // 客机本地回显：case 5 发送＋接收链同追加固（名按 pid
                                        // 查表，查无＝"?"——增补四事实④ case 9 形）。
                                        chat.append_remote_chat(my_pid, &text);
                                    }
                                }
                            }
                        }
                        self.rt.dispatch_case(11, 5, 0);
                        self.refresh();
                        true
                    }
                }
            }
            _ => false,
        }
    }

    /// 屏 4 档案板 `NewProfileEditBox` 字符输入（`CEditBox` 槽 20 `FUN_6f0af3b0`→
    /// `FUN_6f0b0060` 字节门；E-0315 事实⑤×E-0166 事实② 槽 55 初始化）。
    ///
    /// **窗口接线（粒子偏好窗负责的 `menuflow/window.rs`）**：屏 4 键入需在其
    /// `WindowEvent::KeyboardInput` 的 `matches!(current, Some(8 | 11))` 邻域扩
    /// `Some(4)`（先 `edit_engine_key_of(code)` 喂 [`Self::feed_profile_key`]，再
    /// `event.text` 逐字符喂本函数），`WindowEvent::Ime(Commit)` 分支同步扩
    /// `Some(4)`。接口形状与屏 8/11 同（`feed_lan_char`/`feed_lan_key` 孪生）。
    // 窗口层接线落地前仅测试驱动（`mouse.rs` 同形先例 `cfg_attr(not(test), allow(dead_code))`）。
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn feed_profile_char(&mut self, ch: char) -> bool {
        if self.rt.mgr.current != Some(4) || self.dialog_visible() {
            return false;
        }
        let handled = self
            .sp_profile
            .as_mut()
            .is_some_and(|pb| pb.handle_char(ch));
        if handled {
            self.refresh();
        }
        handled
    }

    /// 屏 4 档案板 `NewProfileEditBox` 编辑键输入（`CEditBox` 槽 21 键表；E-0315 事实⑤）。
    /// 接线要求同 [`Self::feed_profile_char`]（ESC `0x200` 由调用方先行保留给弹窗/导航链）。
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn feed_profile_key(&mut self, engine_key: u32) -> bool {
        if self.rt.mgr.current != Some(4) || self.dialog_visible() {
            return false;
        }
        let handled = self
            .sp_profile
            .as_mut()
            .is_some_and(|pb| pb.handle_edit_key(engine_key));
        if handled {
            self.refresh();
        }
        handled
    }

    /// 单人/局域网文件列表屏（屏 5/6/9/10/13/14）键盘交互：Backspace (`0x202`) 触发 `FUN_6f292190` 目录上行（E-0317/E-0320/E-0323）。
    pub fn feed_skirmish_key(&mut self, engine_key: u32) -> bool {
        let Some(cur @ (5 | 6 | 9 | 10 | 13 | 14)) = self.rt.mgr.current else {
            return false;
        };
        if engine_key != 0x202 {
            return false;
        }
        let now_ms = (self.rt.timer_clock_secs.max(0.0) * 1000.0) as u32;
        let handled = self
            .file_list_for_screen_mut(cur)
            .is_some_and(|ml| ml.handle_backspace(now_ms));
        if handled {
            self.refresh();
        }
        handled
    }

    /// 列表双击有效文件触发对应屏 OK/Play case（屏 5=`0xb` Play，屏 6/13/14=`0` OK；E-0317③/E-0320③）。
    pub fn trigger_file_list_activate(&mut self, screen: u8) {
        if self.rt.mgr.current != Some(screen) {
            return;
        }
        let ok_case = self
            .file_list_for_screen(screen)
            .map(|ml| ml.ok_case)
            .unwrap_or(0);
        let mark = self.batch_mark();
        self.rt.dispatch_case(screen, ok_case, 8);
        self.pump_batch(Some(screen), mark);
        self.refresh();
    }

    /// 批尾 pump（E-0121 case0x19/0x16 的「SetScreen([字段])」步——经音频
    /// 过渡入口承载；边沿=本批 DelayedWrite 事件；`==1` Loading 跳过与
    /// `==0xf` BN Gateways 沿既有 consume 面）。
    ///
    /// 追加边沿（E-0270⑤ 墙钟升级）：
    /// - **定时器泵**（E-0270②③⑤/E-0170）：以当前墙钟 `self.rt.timer_clock_secs`
    ///   仅派发 `deadline <= now` 的已到期条目，未到期原样保留（不再按泵批计数强制到期）；
    /// - `ExitRequested`（MM case0xc/0xd 退出链，E-0114②）→ `exit_requested=true`
    ///   （进程退出承载见 menuflow 档头工程声明）；
    /// - `PrefWritten`（Options OK 写集，E-0121④）→ 写集落盘边沿
    ///   （E-0032/E-0036 save 面，后端=MenuPrefsStore）。
    /// 批尾泵批前水位对单一源：`(ActionEvent 流 rt.log 长度, ScreenEvent 流
    /// mgr.log 长度)`。所有 `pump_batch` 调用方在 dispatch 前经此取对——两本
    /// 日志独立计数、长度互不蕴含，禁止单水位跨日志复用（2026-12-11 选项屏
    /// 点击越界 panic 实录：range start 526 > len 385）。
    pub(super) fn batch_mark(&self) -> (usize, usize) {
        (self.rt.log.len(), self.rt.mgr.log.len())
    }

    pub(super) fn pump_batch(&mut self, batch_cur: Option<u8>, mark: (usize, usize)) {
        // 双水位解构：`since`=ActionEvent 流（rt.log）批前水位，沿既有批内
        // 边沿语义；`mgr_since`=ScreenEvent 流（mgr.log）批前水位——下方
        // LoadEntryRequested 消费块专用（mgr.log 从不截短，只是 ActionEvent
        // 增长更快；修复前拿 rt.log 水位切 mgr.log，选项屏任一
        // DelayedWrite 按钮点击即 range-start 越界 panic，2026-12-11 实录
        // 526>385／658>375）。
        let (since, mgr_since) = mark;
        // 定时器到期回投先行（仅派发 deadline <= 当前墙钟的条目）。
        let now_secs = self.rt.timer_clock_secs;
        let timer_since = self.rt.log.len();
        self.rt.pump_case_timers(now_secs);
        self.sync_audio_category(since);
        let mut timer_switched_targets = Vec::new();
        for e in &self.rt.log[timer_since..] {
            match e {
                ActionEvent::TimerExpired { screen, tag } => println!(
                    "TIMER-EXPIRED screen={screen} tag={tag:#x} now={now_secs:.3}s (E-0170×E-0270⑤ 墙钟到期回投——tag 即 case 号)"
                ),
                ActionEvent::ScreenSwitched { from, to } => {
                    println!("TIMER-SWITCHED from={} to={}", opt_u8(*from), to);
                    timer_switched_targets.push(*to);
                }
                _ => {}
            }
        }
        for to in timer_switched_targets {
            self.sync_timer_media_for_screen(to);
        }
        // 定时器切换已以 TIMER-SWITCHED 行承载——不计入 INTERNAL-SWITCH 边沿。
        let mut switched = self.rt.log[timer_since..]
            .iter()
            .any(|e| matches!(e, ActionEvent::ScreenSwitched { .. }));

        // E-0323 C1：MainMenu case 0x03 本地 `'TCPN'` 挂接成功（FUN_6f840080('TCPN')==1）→
        // 自动投递 0x40090064 kind=1 → MainMenu case 0x1c → DelayedWrite(2, 8) → 切屏 8 LMJoin。
        if self.rt.log[since..]
            .iter()
            .any(|e| matches!(e, ActionEvent::LanSessionGen { attached: true }))
            && !self.rt.log[since..].iter().any(|e| {
                matches!(
                    e,
                    ActionEvent::Dispatched {
                        screen: 2,
                        case: 0x1c
                    }
                )
            })
        {
            self.rt.log.push(ActionEvent::NetEventDelivered {
                screen: 2,
                case: 0x1c,
                kind: 1,
            });
            self.rt.dispatch_case(2, 0x1c, 1);
        }

        let writes: Vec<(u8, u32)> = self.rt.log[since..]
            .iter()
            .filter_map(|e| match e {
                ActionEvent::DelayedWrite { screen, value } => Some((*screen, *value)),
                _ => None,
            })
            .collect();
        for (screen, value) in writes {
            match screen {
                2 => {
                    if value == 1 {
                        let _ = self.rt.mgr.consume_delayed_main_menu();
                        println!("LOADING-SKIP screen=2 value=1 (载入流自管，E-0121②)");
                    } else if value == screenmgr::targets::DELAYED_BNET_GATEWAYS {
                        let _ = self.rt.mgr.consume_delayed_main_menu();
                        println!("BNET-GATEWAYS-DEFERRED screen=2 value=0xf (链体沿留，E-0121)");
                    } else {
                        self.switch_with_audio(value as u8, "delayed-main-0x250");
                        switched = true;
                        // SP 入场编排（E-0270③④⑤）：入场链直达 case0x16 布防体
                        // （FUN_6f2c8d60），delay 取 TopRight `{7,1}`（SinglePlayer Death）
                        // 真实媒体秒时长（0.666s）；层模型缺席=0.0 走停摆臂。
                        if self.rt.mgr.current == Some(4) {
                            let delay = self.query_corner_media_duration(
                                super::cornerseq::LAYER_TOP_RIGHT,
                                &[7, 1],
                            );
                            let now = self.rt.timer_clock_secs;
                            let armed = self.rt.arm_single_player_entry(delay, now);
                            println!(
                                "SP-ENTRY-ARM tag={:#x} site={:#x} delay={delay:.3}s now={now:.3}s armed={armed} (E-0270③⑤ case0x16 布防体直达；TopRight SinglePlayer Death 真实媒体时长)",
                                crate::glue::cases::SP_EXIT_CASE,
                                crate::glue::cases::SP_ARM_016_HANDLER
                            );
                        }
                    }
                }
                3 => {
                    // E-0121 case0x16 形：`SUSPEND|=1` 前置 + SetScreen([+0x180])。
                    self.rt.mgr.set_suspend();
                    self.switch_with_audio(value as u8, "delayed-options-0x180");
                    switched = true;
                }
                4 => {
                    // SP 模式字段写（E-0122② +0x2c0）：**消费=case0x1a 定时器
                    // 回投**（E-0270③ 定谳——布防 0x1a 到期经 E-0170 泵回投
                    // 槽3，不在写边沿自动切屏；入场布防见 SP-ENTRY-ARM）。
                    println!(
                        "MODE-FIELD-WRITTEN screen=4 id={value} (consumption=case-0x1a timer replay, E-0270③)"
                    );
                }
                _ => {}
            }
        }
        // Skirmish Play→装载屏入口（w37 R3·E-0229 面2 链尾+e0212j 启动体）。
        // 本块=Play 处理器 `FUN_6f2da110` 体消费面：
        // ① 地图门 `FUN_6f292200`（E-0229 面2⑤ 体级=E-0317② 谓词
        //    `has_valid_map_selection`：选中条目非空∧type∉{5,6}）——失败=
        //    取串 FUN_6f090b00(0x200)+错误框 FUN_6f29e8f0(0,0,0,4,1)，无请求
        //    填充无通道无启动体（停留屏 5）；
        // ② 地图路径 `FUN_6f29be90`（entry+0x4c 全路径；E-0316③）；
        // ③ 启动体面：route 面只发 [`ExtEvent::LoadEntryRequested`]（启动体尾
        //    FUN_6f2e6520=SetScreen(1) 平面切屏）；本步消费=统一过渡切屏
        //    （CLoading 懒建既有钩子）+装载任务种子（标识值域=运行期数据，
        //    单任务显式承载；请求名/预算文本源=装载请求载荷域沿留）；
        // ④ 请求登记 `FUN_6f2d8970` 载荷具名形（`+0x14`=路径 0x104、`+0xc`
        //    =param_3；门位 0x200=档内路径探测形——E-0229 面2⑤）+旗标打包器
        //    `FUN_6f2c1510` 产物随行（param_4 域；E-0321①）→写入
        //    [`Self::play_handoff`]，菜单相位终止时移交世界相位（启动体尾
        //    FUN_6f1c5bb0 世界启动面的产品承载；通道段折并=
        //    `game_session::LoadSession::from_play_request`——一次 Play 恰
        //    一次装载请求）。
        if self.rt.mgr.log[mgr_since..]
            .iter()
            .any(|e| matches!(e, ScreenEvent::Ext(ExtEvent::LoadEntryRequested { .. })))
        {
            let selection = self
                .map_list
                .as_ref()
                .filter(|ml| ml.browser.has_valid_map_selection())
                .and_then(|ml| ml.selected_map_path().map(str::to_string));
            if let Some(map_path) = selection {
                let adv_flags = self
                    .map_list
                    .as_ref()
                    .map(|ml| ml.adv_options.pack_flags())
                    .unwrap_or(crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS);
                println!(
                    "LOAD-ENTRY-REQUESTED source=skirmish-play (启动体 FUN_6f2848d0→SetScreen(1))"
                );
                self.switch_with_audio(1, "skirmish-play-start");
                switched = true;
                if self.loading.is_some() {
                    self.loading_request_chain(crate::glue::loadingpump::LoadRequestRecord {
                        map_path: map_path.clone(),
                        flags: crate::game_session::PLAY_REQUEST_GATE_BIT,
                        adv_flags,
                    });
                    println!(
                        "LOAD-REQUEST source=skirmish-play map={map_path} adv_flags={adv_flags:#x} (E-0316 C5＋E-0321 C1 FUN_6f2c1510)"
                    );
                    self.play_handoff = Some(super::PlayHandoff {
                        request: crate::game_session::PlayRequest {
                            map_path: map_path.clone().into(),
                            flags: crate::game_session::PLAY_REQUEST_GATE_BIT,
                            // Skirmish 9 参形全值 UNPROVEN（E-0126 未决⑥沿留）
                            // ——产品传 0＝bit9 清（带门证据：常规局建玩家带，
                            // E-0287 EV2 事实⑫）；装载执行体存档局门不命中。
                            game_type_flags: 0,
                        },
                        adv_flags,
                    });
                    println!(
                        "PLAY-REQUEST-REGISTERED map={map_path} flags={:#x} gate_bit=true (+0xc=param_3/+0x14=路径0x104；通道段折并=game_session::from_play_request；E-0229 面2⑤)",
                        crate::game_session::PLAY_REQUEST_GATE_BIT
                    );
                }
            } else {
                println!(
                    "PLAY-GATE-REJECTED reason=no-map-selection (FUN_6f292200 失败→FUN_6f090b00(0x200)+FUN_6f29e8f0(0,0,0,4,1) 错误框面；E-0229 面2⑤+E-0317②)"
                );
            }
        }
        // 退出链边沿（E-0114② case0xc/0xd → FUN_6f057820→6f057830 系统族；
        // E-0121 未决② sink 桶→引擎退出终结未逐句——用户可见效果=进程退出，
        // 工程承载声明见 menuflow 档头）。
        for e in &self.rt.log[since..] {
            if let ActionEvent::ExitRequested { va } = e {
                self.exit_requested = true;
                println!("EXIT-REQUESTED va={va:#x} (MM case0xc/0xd 退出链——进程退出)");
            }
        }
        // 偏好写集落盘边沿（Options OK；E-0121④ 写集 → E-0036 全量保存入口
        // FUN_6f029280 同族：逐 id 单选择器保存，写侧哨兵 0x4f/0x50 域内）。
        let pref_ids: Vec<u32> = {
            let mut ids: Vec<u32> = self.rt.log[since..]
                .iter()
                .filter_map(|e| match e {
                    ActionEvent::PrefWritten { id, .. } => Some(*id),
                    _ => None,
                })
                .collect();
            ids.sort_unstable();
            ids.dedup();
            ids
        };
        if !pref_ids.is_empty() {
            self.save_prefs(&pref_ids);
        }
        // 尾广播（E-0337 增补 R141 §⑤/契约 E2：`FUN_6f29b260` 尾站
        // `FUN_6f025550(0x50)`＝写侧哨兵 0x50 全量保存，E-0032/E-0036 形）。
        if self.rt.log[since..]
            .iter()
            .any(|e| matches!(e, ActionEvent::PrefSaveBroadcast))
        {
            self.save_prefs_all();
        }
        // Options 屏（屏 3）三面板显隐与 Cancel 回滚同步（E-0016 / E-0167② / E-0315 C1）：
        // `selected_tab == None` 时三面板全隐，与 TopLeft 角层 `Options Stand`（石板未落）同步；
        // 点击任一 tab（`case 0/1/2`）后切换为 `Some(0/1/2)` 显现对应子面板。
        if self.rt.mgr.current == Some(3) {
            let tab = self.rt.tab_seq.selected_tab.filter(|&t| t < 3);
            let canceled = self.rt.log[since..].iter().any(|e| {
                matches!(
                    e,
                    ActionEvent::RollbackRead { .. } | ActionEvent::UiRefreshed
                )
            });
            if let Some(ow) = self.options_widgets.as_mut() {
                if canceled {
                    ow.sync_from_prefs(&mut self.rt.prefs);
                }
                if ow.active_tab != tab {
                    ow.sync_active_tab(&mut self.rt.mgr.arena, tab);
                }
                if canceled {
                    // E2：Cancel 回读后分辨率投影行镜像随行（ok_values id0..id4
                    // 控件态=已提交行；零偏好写；字段级借用避开整 self 冲突）。
                    if let Some(row) = ow.resolution_ok_row() {
                        for (i, v) in row.iter().enumerate() {
                            self.rt.ok_values.insert(i as u32, *v);
                        }
                    }
                }
            }
        }
        // Skirmish 屏（屏 5）case 9 (AdvancedOptionsButton→MapInfoPanel 0) / case 10
        // (MapInfoButton→AdvancedOptionsPanel 1) 右侧子面板切换（E-0321 C1 FUN_6f2e94c0）。
        if self.rt.mgr.current == Some(5) {
            let panel_cases: Vec<u32> = self.rt.log[since..]
                .iter()
                .filter_map(|e| match e {
                    ActionEvent::Dispatched {
                        screen: 5,
                        case: c @ (9 | 10),
                    } => Some(*c),
                    _ => None,
                })
                .collect();
            if !panel_cases.is_empty() {
                let root5 = self.slots.get(5).and_then(|s| s.as_ref()).map(|s| s.root);
                if let Some(ml) = self.map_list.as_mut() {
                    for c in panel_cases {
                        if ml.panel_mode.apply_skirmish_case(c) {
                            if let Some(r5) = root5 {
                                ml.sync_panel_visibility_for_root(&mut self.rt.mgr.arena, r5);
                            } else {
                                ml.sync_skirmish_panel_visibility(&mut self.rt.mgr.arena);
                            }
                            println!(
                                "SKIRMISH-PANEL-SWITCH panel={:?} flags={:#x} (E-0321 C1 FUN_6f2e94c0)",
                                ml.panel_mode,
                                ml.adv_options.pack_flags()
                            );
                        }
                    }
                }
            }
        }
        // E-0323 C2–C5：局域网四屏（8 LMJoin / 9 LMCreate / 10 LMLoad / 11 GameChatroom）按钮与切屏交互。
        if self.pump_lan_screens(since) {
            switched = true;
        }
        // 屏 4 档案板：Add(case7→`FUN_6f2c7060`)/Delete(case8→`FUN_6f2cdf80`) 两体已证分支
        // （E-0122 事实④×E-0273 事实⑤；正常点击→槽55→屏槽3 分发驱动）。
        if self.pump_sp_profile(since) {
            self.refresh();
        }
        // E-0329 C2：CustomCampaign（屏 6）OK 进屏 7 自定义战役模式。
        if super::campaign::pump_sp_closure_screens(self, since) {
            switched = true;
        }
        let now = self.rt.mgr.current;
        if !switched && now != batch_cur {
            // 若直切回到屏 8（如 LMCreate Cancel direct_switch(9,8)），同步加载偏好 0x41 与焦点。
            if now == Some(8) {
                if let Some(lj) = self.lan_join.as_mut() {
                    lj.load_from_prefs(&mut self.rt.prefs);
                }
            }
            // 直切族（SP 槽21 N=2 等）：切屏在 screenmgr 内部完成——音频离屏
            // 停无法前置（leave 先于卸载序），显式登记不静默。
            // E-0277⑥ 精化（2026-11-18 消费刀）：直切体自身（VR=FUN_6f2e4650/
            // LS=FUN_6f2e4290）**无音乐停、无 FUN_6f76ecd0**（后者=存档/回放
            // MPQ 槽重挂体非音频——E-0126 事实①③定性勘误）；其屏乐步=清切屏
            // 挂起旗（_DAT_6fb662e8&=~1）+目标字段+FUN_6f7c0c20(0)+
            // FUN_6f02a2f0(0) 音量+FUN_6f3225f0 屏乐播放 **tag 8(VR)/7(LS)**
            // ——即直切带目标屏乐播放（非停）；leave 侧离屏停仍不可前置维持。
            println!(
                "INTERNAL-SWITCH from={} to={}",
                opt_u8(batch_cur),
                opt_u8(now)
            );
            println!(
                "AUDIO-TRANSITION-SKIPPED reason=direct-switch-inside-screenmgr (leave-先于-unload 序不可后置；直切体屏乐步 tag8/7=E-0277⑥ 归 screen_music 域)"
            );
        }
        self.refresh();
    }

    /// 局域网／单人报错弹窗（复用已装配 `DialogWar3`；缺弹窗树时结构化记录不静默；E-0323 C2/C3/C4 ＋ E-0329 C2）。
    pub(super) fn show_lan_error(&mut self, key: &'static str, callback_screen: Option<u8>) {
        let msg = self
            .lan_error_strings
            .get(key)
            .cloned()
            .unwrap_or_else(|| key.to_string());
        println!(
            "LAN-ERROR-POPUP key={key} text={msg:?} callback={callback_screen:?} (E-0323 FUN_6f29e8f0)"
        );
        if let Some(lj) = self.lan_join.as_mut() {
            lj.last_error_key = Some(key);
        }
        super::mouse::show_war3_dialog(self, 1, &msg, 5, callback_screen);
    }

    /// 屏 4 档案板泵（E-0122 事实④ Add `FUN_6f2c7060`／E-0273 事实⑤ Delete
    /// `FUN_6f2cdf80`；E-0122 增补〔SP4ROWS-EV〕事实⑧–⑬ 进屏扫描＋行生成＋
    /// case7 落盘链；纯消费零新 REA job）。
    ///
    /// 驱动面＝边沿读取：进屏边沿 `ScreenSwitched{to:4}`（屏 2→4 走 case0x1a→
    /// `consume_delayed_single_player` 直切，不经 `switch_with_audio`）→惰性
    /// 扫描一次（`FUN_6f214220` 形）＋行生成（`FUN_6f2de470`；触发站沿留＝
    /// 本泵按派工令承载，见 [`Self::enter_sp_profile_board`]）；点击链
    /// `AddProfileButton`=7／`DeleteProfileButton`=8 注册对→槽 55→屏槽 3 分发
    /// →`Dispatched{screen:4,case}` 边沿。分支副作用按体逐支承载：Add 空名→
    /// 取串 `buf=0x200`＋`FUN_6f29e8f0(0x1c,this,0,4,1)` 弹窗请求（显示面＝
    /// E-0246 `DisplayLink::Unverified`——本地化键未取证，未决④）；Add 建档→
    /// 落盘链＋`FUN_6f229930(name,0)`＋`FUN_6f2de470`＋`vt+0x10c(0)`＋批站＋
    /// `FUN_6f2ec6b0(1,1)`；Add 已存在／Delete 空选中→全落空（体无任何调用）。
    /// 返回 `true`＝本批有档案板动作。
    pub(super) fn pump_sp_profile(&mut self, since: usize) -> bool {
        if self.rt.mgr.current != Some(4) {
            return false;
        }
        enum Sp4Edge {
            Enter,
            Add,
            Delete,
        }
        let edges: Vec<Sp4Edge> = self.rt.log[since..]
            .iter()
            .filter_map(|e| match e {
                ActionEvent::ScreenSwitched { to: 4, .. } => Some(Sp4Edge::Enter),
                ActionEvent::Dispatched {
                    screen: 4,
                    case: 0x07,
                } => Some(Sp4Edge::Add),
                ActionEvent::Dispatched {
                    screen: 4,
                    case: 0x08,
                } => Some(Sp4Edge::Delete),
                _ => None,
            })
            .collect();
        if edges.is_empty() {
            return false;
        }
        let mut changed = false;
        for edge in edges {
            match edge {
                Sp4Edge::Enter => self.enter_sp_profile_board(),
                Sp4Edge::Add => {
                    // 建档落盘上下文（产品接线显式域）：install_root＝档案板
                    // 显式承载字段（`FUN_6f153f60` 推导链沿留，测试覆写临时
                    // 目录）；战役目录取自 `campaign_rt`（缺席＝结构化行＋空
                    // 目录退化形）；磁盘余量查询原语沿留（Win32_Storage 依赖
                    // 清单外）→`available_bytes=None`＋结构化行。
                    if self
                        .sp_profile
                        .as_ref()
                        .and_then(|pb| pb.install_root.as_ref())
                        .is_none()
                    {
                        println!(
                            "PROFILE-ADD-DISK-SKIPPED reason=no-install-root screen=4 (FUN_6f153f60 存档目录推导链沿留——install_root 未写站)"
                        );
                    }
                    println!(
                        "PROFILE-DISK-GATE-SKIPPED reason=disk-free-query-unwired screen=4 (FUN_6f156870 GetDiskFreeSpaceExA＝Win32_Storage feature 域，依赖清单外——available_bytes=None)"
                    );
                    let root = self
                        .sp_profile
                        .as_ref()
                        .and_then(|pb| pb.install_root.clone())
                        .unwrap_or_default();
                    let (version, catalog) = match self.campaign_rt.as_ref() {
                        Some(crt) => (crt.version, crt.catalog.clone()),
                        None => {
                            println!(
                                "CAMPAIGN-CATALOG-UNAVAILABLE screen=4 fallback=version-1-empty (战役目录缺席＝产品退化目录：扫描校验界全败丢弃、掩码零键)"
                            );
                            (1, crate::glue::campaign::CampaignCatalog::default())
                        }
                    };
                    let Some(outcome) = self.sp_profile.as_mut().map(|pb| {
                        pb.add_from_edit(super::sp_profile::AddContext {
                            install_root: &root,
                            version,
                            catalog: &catalog,
                            available_bytes: None,
                        })
                    }) else {
                        continue;
                    };
                    use super::sp_profile::ProfileBoardOutcome;
                    match &outcome {
                        ProfileBoardOutcome::AddNameEmpty {
                            popup,
                            string_buffer,
                        } => {
                            println!(
                                "PROFILE-ADD-REJECTED reason=empty-name screen=4 case=0x7 (Ordinal_506==0 → FUN_6f090b00({string_buffer:#x})＋FUN_6f29e8f0({:#x},this,{},{},{}))",
                                popup.kind,
                                popup.mode,
                                popup.p4,
                                popup.p5
                            );
                            if let Some(req) = self.rt.mgr.request_popup(4, Some(0x07)) {
                                println!(
                                    "PROFILE-POPUP-REQUEST screen=4 case=0x7 buffer_size={:#x} display={:?} (E-0246 取串/显示分层；本地化键未取证)",
                                    req.buffer_size.unwrap_or(0),
                                    req.display
                                );
                            }
                        }
                        ProfileBoardOutcome::AddNameExists { name } => println!(
                            "PROFILE-ADD-SKIPPED reason=name-exists name={name:?} screen=4 case=0x7 (FUN_6f222d20(name)!=0——体全落空)"
                        ),
                        ProfileBoardOutcome::AddAccepted {
                            name,
                            button_enable_write,
                            mode_notify,
                        } => println!(
                            "PROFILE-ADD-ACCEPTED name={name:?} chain={:x?} button_enable={button_enable_write} batch_focus_arg={:?} disk={:?} mode_notify={mode_notify:?} screen=4 case=0x7 (FUN_6f209e60→FUN_6f229930(name,0)→FUN_6f2de470→(** [+0x284]+0x10c)(0)→FUN_6f2f0f60→FUN_6f2ec6b0(1,1)；C-SP4ROW-3 落盘链)",
                            crate::glue::cases::PROFILE_ADD_CHAIN,
                            self.sp_profile.as_ref().and_then(|pb| pb.last_batch_focus_arg),
                            self.sp_profile.as_ref().and_then(|pb| pb.last_add_disk.clone())
                        ),
                        ProfileBoardOutcome::DeleteNoSelection
                        | ProfileBoardOutcome::DeleteConfirm { .. } => {
                            unreachable!("Add 边沿不产 Delete 支")
                        }
                    }
                }
                Sp4Edge::Delete => {
                    let Some(outcome) = self
                        .sp_profile
                        .as_mut()
                        .map(|pb| pb.delete_from_selection())
                    else {
                        continue;
                    };
                    use super::sp_profile::ProfileBoardOutcome;
                    match &outcome {
                        ProfileBoardOutcome::DeleteNoSelection => println!(
                            "PROFILE-DELETE-SKIPPED reason=no-selection screen=4 case=0x8 (FUN_6f291d50()==0——体全落空)"
                        ),
                        ProfileBoardOutcome::DeleteConfirm {
                            name,
                            popup,
                            string_buffer,
                            text,
                        } => {
                            println!(
                                "PROFILE-DELETE-CONFIRM name={name:?} screen=4 case=0x8 (FUN_6f090b00({string_buffer:#x})＋Ordinal_578(模板,name@row+{:#x})＋FUN_6f29e8f0({:#x},this,{},{},{}))",
                                crate::glue::cases::PROFILE_ROW_NAME_OFFSET,
                                popup.kind,
                                popup.mode,
                                popup.p4,
                                popup.p5
                            );
                            if text.is_none() {
                                println!(
                                    "PROFILE-POPUP-TEXT-PENDING screen=4 case=0x8 reason=string-key-unproven (E-0246 未决③；不造文案)"
                                );
                            }
                            if let Some(req) = self.rt.mgr.request_popup(4, Some(0x08)) {
                                println!(
                                    "PROFILE-POPUP-REQUEST screen=4 case=0x8 buffer_size={:#x} display={:?} (E-0246 取串/显示分层)",
                                    req.buffer_size.unwrap_or(0),
                                    req.display
                                );
                            }
                        }
                        ProfileBoardOutcome::AddNameEmpty { .. }
                        | ProfileBoardOutcome::AddNameExists { .. }
                        | ProfileBoardOutcome::AddAccepted { .. } => {
                            unreachable!("Delete 边沿不产 Add 支")
                        }
                    }
                }
            }
            changed = true;
        }
        changed
    }

    /// 屏 4 进屏边沿（E-0122 增补〔SP4ROWS-EV〕事实⑧⑪；C-SP4ROW-1/2）：
    /// 惰性扫描一次（`FUN_6f214220` 惰性取形——进程一次；存档目录基＝显式
    /// 承载字段〔`FUN_6f153f60` 推导链沿留〕，生产＝gamedir 归一尾分隔符，
    /// 测试覆写临时目录）＋行生成 [`super::sp_profile::ProfileBoardState::
    /// rebuild_rows`]（进屏触发站沿留＝派工令边沿承载，sp_profile 未决⑧）。
    /// 扫描尾缺省名＝`None`（取串 id 0x49 存储域未建模，sp_profile 未决⑩）→
    /// miss 支 current_index=0。
    fn enter_sp_profile_board(&mut self) {
        let install_root = sp_profile_install_root(&self.gamedir);
        let (version, catalog_count) = match self.campaign_rt.as_ref() {
            Some(crt) => (crt.version, crt.catalog.campaigns.len()),
            None => {
                println!(
                    "CAMPAIGN-CATALOG-UNAVAILABLE screen=4 fallback=version-1-empty (战役目录缺席＝产品退化目录)"
                );
                (1, 0)
            }
        };
        let section = crate::glue::campaign::profile_campaign_section(version);
        let Some(pb) = self.sp_profile.as_mut() else {
            return;
        };
        pb.install_root = Some(install_root.clone());
        if !pb.scanned {
            // `FUN_6f214220` 惰性取形：进程一次（Add 追加在册，重进不重扫）。
            pb.store
                .load_from_save_dir(&install_root, &section, catalog_count, None);
            pb.scanned = true;
            let scanned_rows = pb.store.rows.len();
            println!(
                "PROFILE-SCAN root={install_root:?} section={section:?} catalog_count={catalog_count} rows={scanned_rows} (FUN_6f226820→FUN_6f20b170→FUN_6f21f0e0；C-SP4ROW-1)"
            );
        }
        pb.rebuild_rows(); // FUN_6f2de470（C-SP4ROW-2 形）
        let (built_rows, built_selected, built_title) =
            (pb.rows.len(), pb.selected, pb.profile_name_text.clone());
        println!(
            "PROFILE-ROWS-BUILT rows={built_rows} selected={built_selected:?} title={built_title:?} (FUN_6f2de470：清列表→清标题→追加行→选择；C-SP4ROW-2)"
        );
    }

    /// 局域网四屏（8 LMJoin / 9 LMCreate / 10 LMLoad / 11 GameChatroom）按钮与切屏交互泵（E-0323 C2–C5）。
    /// 返回 `true` 表示本批内发生了屏切换。
    fn pump_lan_screens(&mut self, since: usize) -> bool {
        let dispatched: Vec<(u8, u32)> = self.rt.log[since..]
            .iter()
            .filter_map(|e| match e {
                ActionEvent::Dispatched {
                    screen: s @ (8..=11),
                    case,
                } => Some((*s, *case)),
                _ => None,
            })
            .collect();
        let mut switched = false;
        for (screen, case) in dispatched {
            match (screen, case) {
                // ── 屏 8 LMJoin：Create(0) / Load(1) / Join(2) / Cancel(3)（E-0323②）──
                (8, 0) => {
                    let has_name = self
                        .lan_join
                        .as_ref()
                        .is_some_and(|lj| lj.has_player_name());
                    if !has_name {
                        if let Some(lj) = self.lan_join.as_mut() {
                            lj.player_name.set_focused(true);
                        }
                        self.show_lan_error("NETERROR_NOPLAYERNAMESPECIFIED", Some(8));
                    } else {
                        if self
                            .lan_join
                            .as_ref()
                            .is_some_and(|lj| lj.save_to_prefs(&mut self.rt.prefs))
                        {
                            self.save_prefs(&[crate::glue::lansession::LAN_PLAYER_NAME_PREF_ID]);
                        }
                        self.switch_with_audio(9, "lmjoin-create-6f2e4350");
                        switched = true;
                    }
                }
                (8, 1) => {
                    let has_name = self
                        .lan_join
                        .as_ref()
                        .is_some_and(|lj| lj.has_player_name());
                    if !has_name {
                        if let Some(lj) = self.lan_join.as_mut() {
                            lj.player_name.set_focused(true);
                        }
                        self.show_lan_error("NETERROR_NOPLAYERNAMESPECIFIED", Some(8));
                    } else {
                        if self
                            .lan_join
                            .as_ref()
                            .is_some_and(|lj| lj.save_to_prefs(&mut self.rt.prefs))
                        {
                            self.save_prefs(&[crate::glue::lansession::LAN_PLAYER_NAME_PREF_ID]);
                        }
                        self.switch_with_audio(10, "lmjoin-load-6f2e4350");
                        switched = true;
                    }
                }
                (8, 2) => {
                    let has_name = self
                        .lan_join
                        .as_ref()
                        .is_some_and(|lj| lj.has_player_name());
                    if !has_name {
                        if let Some(lj) = self.lan_join.as_mut() {
                            lj.player_name.set_focused(true);
                        }
                        self.show_lan_error("NETERROR_NOPLAYERNAMESPECIFIED", Some(8));
                    } else {
                        let picked = self
                            .lan_join
                            .as_ref()
                            .and_then(|lj| lj.selected_game.and_then(|i| lj.games.get(i).cloned()));
                        match picked {
                            None => self.show_lan_error("NETERROR_NOGAMESPECIFIED", Some(8)),
                            Some(game) if game.current_players >= game.max_players => {
                                self.show_lan_error("ERROR_ID_GAMEFULL", Some(8));
                            }
                            Some(game) => {
                                if self
                                    .lan_join
                                    .as_ref()
                                    .is_some_and(|lj| lj.save_to_prefs(&mut self.rt.prefs))
                                {
                                    self.save_prefs(&[
                                        crate::glue::lansession::LAN_PLAYER_NAME_PREF_ID,
                                    ]);
                                }
                                let player = self
                                    .lan_join
                                    .as_ref()
                                    .map(|lj| lj.player_name.text.clone())
                                    .unwrap_or_default();
                                // 真局域网：向房主发起 TCP 连接并发送 W3GS_REQJOIN (0x1E)。
                                if let Some(discovered) = self.lan_join.as_ref().and_then(|lj| {
                                    lj.selected_game
                                        .and_then(|i| lj.discovered_games.get(i).cloned())
                                }) {
                                    if let Err(e) = self.lan_net.start_join(&discovered, &player) {
                                        println!("LAN-JOIN-ERROR detail={e:?}");
                                        self.show_lan_error("NETERROR_COULDNOTCONNECT", Some(8));
                                        return switched;
                                    }
                                    // 大厅态由 pump_lan_net 收到 0x04 后进入。
                                    return switched;
                                }
                                // 单机回退：本地大厅（无网络）。
                                if let Some(chat) = self.lan_chatroom.as_mut() {
                                    chat.open_hosted(
                                        &game.game_name,
                                        &player,
                                        Some(game.map_path),
                                        None,
                                        crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS,
                                        game.speed,
                                        8,
                                    );
                                }
                                self.rt.mgr.write_global_request(8);
                                self.switch_with_audio(11, "lmjoin-join-6f2d4db0");
                                switched = true;
                            }
                        }
                    }
                }
                (8, 3) => {
                    if self
                        .lan_join
                        .as_ref()
                        .is_some_and(|lj| lj.save_to_prefs(&mut self.rt.prefs))
                    {
                        self.save_prefs(&[crate::glue::lansession::LAN_PLAYER_NAME_PREF_ID]);
                    }
                    self.switch_with_audio(2, "lmjoin-cancel-6f2e4350");
                    switched = true;
                }
                // ── 屏 9 LMCreate：AdvOpt/MapInfo 切换(2/3)、Play 创房进 Chatroom(0)（E-0323③）──
                (9, c @ (2 | 3)) => {
                    let root9 = self.slots.get(9).and_then(|s| s.as_ref()).map(|s| s.root);
                    if let Some(lmc) = self.lm_create_list.as_mut() {
                        if lmc.panel_mode.apply_lm_create_case(c) {
                            if let Some(r9) = root9 {
                                lmc.sync_panel_visibility_for_root(&mut self.rt.mgr.arena, r9);
                            }
                            println!(
                                "LMCREATE-PANEL-SWITCH panel={:?} flags={:#x} (E-0323 C3 FUN_6f2e9410)",
                                lmc.panel_mode,
                                lmc.adv_options.pack_flags()
                            );
                        }
                    }
                }
                (9, 0) => {
                    let (map_path, map_display, adv_flags) = self
                        .lm_create_list
                        .as_ref()
                        .map(|lmc| {
                            (
                                lmc.selected_map_path().map(str::to_string),
                                lmc.map_info.display.clone(),
                                lmc.adv_options.pack_flags(),
                            )
                        })
                        .unwrap_or((None, None, crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS));
                    if map_path.is_none() {
                        self.show_lan_error("NETERROR_NOMAPSELECTED", Some(9));
                    } else {
                        let player = self
                            .rt
                            .prefs
                            .read_text(crate::glue::lansession::LAN_PLAYER_NAME_PREF_ID)
                            .filter(|s| !s.is_empty())
                            .or_else(|| {
                                self.lan_join
                                    .as_ref()
                                    .map(|lj| lj.player_name.text.clone())
                                    .filter(|s| !s.is_empty())
                            })
                            .unwrap_or_else(|| "Player".to_string());
                        let speed = self
                            .lan_create_extras
                            .as_ref()
                            .map(|e| e.game_speed)
                            .unwrap_or(1);
                        let lobby_meta = map_path
                            .as_deref()
                            .and_then(|p| self.lm_create_list.as_ref()?.load_lobby_meta_for(p));
                        let minimap_src = match self.lm_create_list.as_mut() {
                            Some(lmc)
                                if matches!(
                                    lmc.minimap_source(),
                                    super::minimap::MinimapImageSource::Decoded(_)
                                ) =>
                            {
                                lmc.minimap_source().clone()
                            }
                            Some(lmc) => map_path
                                .as_deref()
                                .map(|p| lmc.resolve_minimap_for(p, None))
                                .unwrap_or(super::minimap::MinimapImageSource::Cleared),
                            None => super::minimap::MinimapImageSource::Cleared,
                        };
                        let tmpl = self.lan_gamename_template.clone();
                        if let Some(chat) = self.lan_chatroom.as_mut() {
                            chat.open_hosted(
                                &tmpl,
                                &player,
                                map_path.clone(),
                                map_display,
                                adv_flags,
                                speed,
                                8,
                            );
                            chat.set_lobby_meta_and_minimap(lobby_meta, minimap_src, true);
                        }
                        // 真局域网：开启 TCP 监听 + UDP 广播广告（E-0325 增补一 C7）。
                        let host_name = player.clone();
                        let mut slots = self
                            .lan_chatroom
                            .as_ref()
                            .map(|c| c.slots.clone())
                            .unwrap_or_default();
                        if slots.is_empty() {
                            slots.push(crate::glue::teamsetup::SlotRecord9B {
                                player_id: 1,
                                download_percent: 100,
                                slot_status: 2,
                                is_computer: 0,
                                team: 0,
                                color: 0,
                                race: 0x20,
                                ai_difficulty: 1,
                                handicap: 100,
                            });
                        }
                        match self.lan_net.start_host(
                            crate::glue::w3gs::W3GS_DEFAULT_PORT,
                            self.lan_chatroom
                                .as_ref()
                                .map(|c| c.game_name.clone())
                                .unwrap_or_else(|| tmpl.clone()),
                            host_name,
                            map_path.unwrap_or_default(),
                            speed,
                            adv_flags,
                            slots,
                        ) {
                            Ok(port) => {
                                println!("LAN-HOST-LISTENING tcp_port={port} (E-0325 增补一 C7)");
                                if let Some(chat) = self.lan_chatroom.as_mut() {
                                    chat.multiplayer = true;
                                    chat.my_pid = 1;
                                }
                            }
                            Err(e) => println!("LAN-HOST-ERROR detail={e:?}（降级本地大厅）"),
                        }
                        self.rt.mgr.write_global_request(8);
                        self.switch_with_audio(11, "lmcreate-play-6f2d4040");
                        switched = true;
                    }
                }
                // ── 屏 10 LMLoad：OK(0)→Chatroom(11, ret=10) / Cancel(1)→LMJoin(8)（E-0323④）──
                // 原版形（E-0338 增补 LMLOAD-EV S3；LMLOAD-W R190 登记面）：屏 10 case0
                // `FUN_6f2cd2e0`（唯一 caller=`0x6f2d22f0`）＝屏 9 Play 主路 `FUN_6f2cd000`
                // 的**孪生直调形**——选中名→音频对→存档装载准备 `FUN_6f2c5980`（新洞，
                // body 未取）→偏好 `0x41` 局名→存档会话对象 `[edi+0x168]`→`[+0x400]` 在场门×2
                // →直调 `FUN_6f283320(选中名, [会话+0x3e4], 0xc, 0x200 字面, …)`（call 站
                // `0x6f2cd3df`）；两形差 flags（`1` vs `0x200`）与会话字段源。产品承载＝
                // `open_hosted(ret=10)`＋会话通道；存档会话对象字段域
                // （`+0x3e4`/`+0x379`/`+0x37c`/`+0x404`/`+0x400`）与存档名安装
                // `FUN_6f1bfba0` 无产品承载＝`lmload_e0338`
                // 档头登记不造。
                (10, 0) => {
                    let (save_path, map_display) = self
                        .lm_load_list
                        .as_ref()
                        .map(|lml| {
                            (
                                lml.selected_map_path().map(str::to_string),
                                lml.map_info.display.clone(),
                            )
                        })
                        .unwrap_or((None, None));
                    if save_path.is_none() {
                        self.show_lan_error("NETERROR_NOSAVEDGAMESELECTED", Some(10));
                    } else {
                        let player = self
                            .rt
                            .prefs
                            .read_text(crate::glue::lansession::LAN_PLAYER_NAME_PREF_ID)
                            .filter(|s| !s.is_empty())
                            .or_else(|| {
                                self.lan_join
                                    .as_ref()
                                    .map(|lj| lj.player_name.text.clone())
                                    .filter(|s| !s.is_empty())
                            })
                            .unwrap_or_else(|| "Player".to_string());
                        let tmpl = self.lan_gamename_template.clone();
                        if let Some(chat) = self.lan_chatroom.as_mut() {
                            chat.open_hosted(
                                &tmpl,
                                &player,
                                save_path,
                                map_display,
                                crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS,
                                1,
                                10,
                            );
                        }
                        self.rt.mgr.write_global_request(10);
                        self.switch_with_audio(11, "lmload-ok-6f2d4120");
                        switched = true;
                    }
                }
                (10, 1) => {
                    let _ = self.rt.mgr.consume_delayed_lm_load();
                    self.switch_with_audio(8, "lmload-cancel-6f2e4410");
                    switched = true;
                }
                // ── 屏 11 GameChatroom：StartGame(0)→Loading / Cancel(1|4)→DAT_6fb69028（E-0323⑤）──
                (11, 0) => {
                    let multi = self.lan_chatroom.as_ref().is_some_and(|c| c.multiplayer);
                    // 带门输入＋交接 game_type_flags 同源一次计算（E-0338 增补
                    // LMLOAD-EV S3 双形表）：读档源 `return_screen==10` →
                    // `0x200` 字面＝存档局位（带门拒建＋世界相位存档局路由，
                    // LMLOAD-SAVEDGAME-W）；创房源 `8` → `1`
                    // ＝`LAN_HOST_ENTRY_FORMS[0].flags`。栅前登记，屏 1 切入钩
                    // `mem::take` 消费。
                    let handoff_return_screen = self
                        .lan_chatroom
                        .as_ref()
                        .map(|c| c.return_screen)
                        .unwrap_or(8);
                    let game_type_flags = if handoff_return_screen
                        == super::lmload_e0338::LM_LOAD_RETURN_SCREEN_VALUE
                    {
                        super::lmload_e0338::LM_LOAD_FLAGS_LITERAL
                    } else {
                        super::lmload_e0338::LAN_HOST_ENTRY_FORMS[0].flags
                    };
                    self.loading_gate_pending = game_type_flags;
                    self.switch_with_audio(1, "lan-chatroom-start");
                    switched = true;
                    if self.loading.is_some() {
                        let chat_ref = self.lan_chatroom.as_ref();
                        self.loading_request_chain(crate::glue::loadingpump::LoadRequestRecord {
                            map_path: chat_ref
                                .and_then(|c| c.map_path.clone())
                                .unwrap_or_default(),
                            flags: crate::game_session::PLAY_REQUEST_GATE_BIT,
                            adv_flags: chat_ref
                                .map(|c| c.adv_flags)
                                .unwrap_or(crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS),
                        });
                    }
                    if let Some(chat) = self.lan_chatroom.as_ref() {
                        println!(
                            "LOAD-REQUEST source=lan-chatroom-start game={} map={} adv_flags={:#x} speed={} multi={multi} (E-0323 C5)",
                            chat.game_name,
                            chat.map_path.as_deref().unwrap_or("none-selected"),
                            chat.adv_flags,
                            chat.game_speed
                        );
                    }
                    // 世界交接＝第二生产调用点（Skirmish Play 臂同形：E-0229 面2⑧
                    // 启动体尾=世界启动面的产品承载＋E-0338 G3 执行链全景）。handoff
                    // 在案=菜单相位终止（window/headless 出口门）→组合根 game_client
                    // 消费 `from_play_request` 进世界相位。
                    //
                    // **两源同交接**（E-0338 增补 LMLOAD-EV S6 定谳；LMLOAD-W R190）：原版
                    // `FUN_6f2dc570` 本臂 create/load **不分叉**（零装载请求填充／零会话生成／
                    // 零通知），装载链经会话通道后继——故读档源 `return_screen=10`（S4
                    // `DAT_6fb69028=0xa`）与新对局源 `8` 同臂同交接。R185 的
                    // `return_screen != 10` 排除属产品工程声明而非原版形（勘正候选①：LAN
                    // 读档局装载链入口＝屏 10 case0 `FUN_6f2cd2e0` 直调
                    // `FUN_6f283320(flags=0x200)`，**不经** `FUN_6f2d8880` 族）。
                    // 读档源交接载荷携**存档局位**（`game_type_flags=0x200` 字面，臂顶
                    // 同源计算）——世界相位装载入口按装载执行体存档局支路由
                    // （`FUN_6f282fc0` 门 `[ecx+0xa0]&0x200`；LMLOAD-SAVEDGAME-W：
                    // CSaveGame 读面→S5 安装记录→嵌入地图链→世界相位）。
                    if let Some(map_path) = self
                        .lan_chatroom
                        .as_ref()
                        .filter(|c| super::lmload_e0338::start_handoff_allowed(c.return_screen))
                        .and_then(|c| c.map_path.clone())
                    {
                        let adv_flags = self
                            .lan_chatroom
                            .as_ref()
                            .map(|c| c.adv_flags)
                            .unwrap_or(crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS);
                        self.play_handoff = Some(super::PlayHandoff {
                            request: crate::game_session::PlayRequest {
                                map_path: map_path.clone().into(),
                                flags: crate::game_session::PLAY_REQUEST_GATE_BIT,
                                game_type_flags,
                            },
                            adv_flags,
                        });
                        println!(
                            "PLAY-REQUEST-REGISTERED source={} map={map_path} flags={:#x} gate_bit=true (E-0323 C5 世界交接＋E-0229 面2⑧＋E-0338 LMLOAD-EV S6 两源同交接)",
                            super::lmload_e0338::start_handoff_source(handoff_return_screen),
                            crate::game_session::PLAY_REQUEST_GATE_BIT
                        );
                    }
                    if multi {
                        self.lan_net.host_start_game();
                    }
                }
                (11, 1 | 4) => {
                    let multi = self.lan_chatroom.as_ref().is_some_and(|c| c.multiplayer);
                    let target = self
                        .lan_chatroom
                        .as_mut()
                        .map(|c| c.consume_return_screen())
                        .unwrap_or(8);
                    if multi {
                        self.lan_net.stop();
                    }
                    self.rt
                        .mgr
                        .write_global_request(crate::glue::cases::GAME_MODE_SENTINEL_IDLE);
                    self.switch_with_audio(target, "chatroom-cancel-6f2e2790");
                    switched = true;
                }
                _ => {}
            }
        }
        switched
    }

    /// 局域网网络宿主每帧泵（E-0325 增补一 C7）：把 [`LanNetEvent`] 同步进四屏运行态。
    /// 非阻塞；仅在屏 8/9/10/11（及装载屏延续房主态）时活跃。
    pub fn pump_lan_net(&mut self) {
        // 按屏决定是否需要驱动网络：屏 8 发现 / 屏 11 大厅（建房或已加入）/ 装载屏（开局前延续）。
        let active = match self.rt.mgr.current {
            Some(8) => true,
            Some(11) => true,
            Some(1) => self.lan_net.is_hosting() || self.lan_net.is_client(),
            _ => false,
        };
        if !active {
            return;
        }
        let events = self.lan_net.poll();
        for ev in events {
            match ev {
                super::lan_net::LanNetEvent::GamesUpdated(games) => {
                    if let Some(lj) = self.lan_join.as_mut() {
                        lj.discovered_games = games.clone();
                        lj.games = games
                            .iter()
                            .map(|g| super::lan::LanGameEntry {
                                game_name: g.game_name.clone(),
                                host_name: g.host_name.clone(),
                                map_path: g.map_path.clone(),
                                speed: g.speed,
                                adv_flags: g.adv_flags,
                                game_type: g.game_type,
                                stat_decoded: g.stat_decoded,
                                current_players: g.players_current,
                                max_players: g.slots_total,
                            })
                            .collect();
                        if lj.selected_game.is_some_and(|i| i >= lj.games.len()) {
                            lj.selected_game = None;
                        }
                        println!(
                            "LAN-GAMES-UPDATED count={} (E-0325 增补一 C7 UDP 发现)",
                            lj.games.len()
                        );
                        self.refresh();
                    }
                }
                super::lan_net::LanNetEvent::JoinedLobby {
                    my_pid,
                    slots,
                    player_names,
                    game_name,
                    map_path,
                    speed,
                } => {
                    let (client_display, client_meta, client_minimap) =
                        match self.lm_create_list.as_mut() {
                            Some(lmc) => {
                                let disp = (lmc.map_info_loader())(&map_path);
                                let meta = lmc.load_lobby_meta_for(&map_path);
                                let mm = lmc.resolve_minimap_for(&map_path, None);
                                (Some(disp), meta, mm)
                            }
                            None => (None, None, super::minimap::MinimapImageSource::Cleared),
                        };
                    if let Some(chat) = self.lan_chatroom.as_mut() {
                        chat.enter_joined(game_name, map_path, speed, slots, player_names, my_pid);
                        if client_display.is_some() {
                            chat.map_display = client_display;
                        }
                        chat.set_lobby_meta_and_minimap(client_meta, client_minimap, false);
                        self.refresh();
                    }
                    if self.rt.mgr.current == Some(8) {
                        self.rt.mgr.write_global_request(8);
                        self.switch_with_audio(11, "lan-client-joined-0x6f2d4db0");
                    }
                }
                super::lan_net::LanNetEvent::JoinRejected { error_key } => {
                    self.show_lan_error(error_key, Some(8));
                }
                super::lan_net::LanNetEvent::SlotsUpdated {
                    slots,
                    player_names,
                } => {
                    if let Some(chat) = self.lan_chatroom.as_mut() {
                        chat.apply_remote_slots(slots, player_names);
                        self.refresh();
                    }
                }
                super::lan_net::LanNetEvent::ChatReceived {
                    from_pid,
                    from_name: _,
                    text,
                } => {
                    if let Some(chat) = self.lan_chatroom.as_mut() {
                        // 屏 11 `case 9`：名按发送者 pid 查 `player_names`（查无＝"?"）、
                        // 消息规整后构行追加（增补四事实④；net 层随带名仅作事件载荷）。
                        chat.append_remote_chat(from_pid, &text);
                        self.refresh();
                    }
                }
                super::lan_net::LanNetEvent::GameStarting => {
                    println!("LAN-GAME-STARTING (0x0A/0x0B countdown)");
                    self.switch_with_audio(1, "lan-client-start-0x0b");
                }
                super::lan_net::LanNetEvent::HostDisconnected => {
                    if let Some(chat) = self.lan_chatroom.as_mut() {
                        chat.multiplayer = false;
                    }
                    self.lan_net.stop();
                    if self.rt.mgr.current == Some(11) {
                        self.show_lan_error("NETERROR_COULDNOTCONNECT", Some(8));
                        self.switch_with_audio(8, "lan-host-lost");
                    }
                }
            }
        }
    }

    /// 偏好落盘（逐 id 保存；后端不可用=结构化行不静默）。
    fn save_prefs(&mut self, ids: &[u32]) {
        for &id in ids {
            let selector = crate::prefs::Selector::One(id);
            let outcome = match &mut self.prefs_store {
                #[cfg(feature = "win32")]
                MenuPrefsStore::Registry(store) => self
                    .rt
                    .prefs
                    .save_to_registry(store, selector)
                    .map(|_| "registry"),
                MenuPrefsStore::Memory(store) => self
                    .rt
                    .prefs
                    .save_to_registry(store, selector)
                    .map(|_| "memory"),
                MenuPrefsStore::Unavailable => {
                    println!(
                        "PREF-SAVE-SKIPPED id={id} reason=registry-backend-off-win32-feature (结构化降级，不静默)"
                    );
                    continue;
                }
            };
            match outcome {
                Ok(store) => println!("PREF-SAVED id={id} store={store} (E-0036 save 面)"),
                Err(e) => println!("PREF-SAVE-ERROR id={id} detail={e:?}"),
            }
        }
    }

    /// 全量落盘（Options OK 尾广播 `FUN_6f025550(0x50)` 形，E-0337 增补 R141
    /// §⑤/契约 E2；`Selector::All`=写侧哨兵 0x50 全 79 项循环，E-0032）。
    fn save_prefs_all(&mut self) {
        let outcome = match &mut self.prefs_store {
            #[cfg(feature = "win32")]
            MenuPrefsStore::Registry(store) => self
                .rt
                .prefs
                .save_to_registry(store, crate::prefs::Selector::All)
                .map(|_| "registry"),
            MenuPrefsStore::Memory(store) => self
                .rt
                .prefs
                .save_to_registry(store, crate::prefs::Selector::All)
                .map(|_| "memory"),
            MenuPrefsStore::Unavailable => {
                println!(
                    "PREF-SAVE-BROADCAST-SKIPPED reason=registry-backend-off-win32-feature (结构化降级，不静默)"
                );
                return;
            }
        };
        match outcome {
            Ok(store) => println!(
                "PREF-SAVE-BROADCAST store={store} selector=all (FUN_6f025550(0x50) 尾广播·E-0032 写侧哨兵 0x50)"
            ),
            Err(e) => println!("PREF-SAVE-BROADCAST-ERROR detail={e:?}"),
        }
    }

    /// 可见状态单源重走（事件后调用；`REFRESH-FRAME` 行=载体版本号推进）：
    /// 当前屏重走（槽9 守卫位消费侧——弹窗隐藏屏根=整屏出表，E-0216）→
    /// 弹窗层附加（face.visible 门）→ 载荷对位重建 → `visual_epoch` 递增。
    pub fn refresh(&mut self) {
        // 屏 5/6/9/10/13/14 入场懒装载（E-0316/E-0320/E-0323：屏 5 走偏好 autoload，屏 9 走偏好 0x45 或 Maps\ 根，
        // 屏 6/10/13/14 走模式根枚举；set_screen 直切与 switch_with_audio 两入口同归此单一收口点，loaded 旗防重入）。
        match self.rt.mgr.current {
            Some(5) => {
                let fresh_load = self.map_list.as_ref().is_some_and(|ml| !ml.loaded);
                if fresh_load {
                    if let Some(ml) = self.map_list.as_mut() {
                        ml.load_from_pref(&mut self.rt.prefs);
                    }
                    // 装载几何审计行（工程承载=MOUSE-CANDIDATES 同族：列表行命中
                    // =容器矩形+行高，行帧为动态渲染叠加非槽55 注册控件——装配期
                    // 候选表不覆盖，此行=子进程测试坐标单一源）。
                    let container = self
                        .map_list
                        .as_ref()
                        .map(|ml| ml.container_frame)
                        .unwrap_or_default();
                    if let Some(slot) = self.slots.get(5).and_then(|s| s.as_ref()) {
                        let ui_scale = self.ui_scale_xy();
                        if let Some(lr) = self.map_list.as_ref().and_then(|ml| {
                            ml.container_rect_xy(
                                &self.rt.mgr.arena,
                                &slot.tree,
                                slot.root,
                                self.host,
                                ui_scale,
                                container,
                            )
                        }) {
                            println!(
                                "MAPLIST-GEOMETRY container={container} rect=[{:.0},{:.0},{:.0},{:.0}] row_h={:.1} (装载几何审计——列表行命中测试坐标源)",
                                lr[0],
                                lr[1],
                                lr[2],
                                lr[3],
                                (crate::glue::maplist::ROW_HEIGHT_UI * ui_scale.y).max(1.0)
                            );
                        }
                    }
                }
            }
            Some(9) => {
                if let Some(ml) = self.lm_create_list.as_mut() {
                    if !ml.loaded {
                        ml.load_from_pref_or_maps_root(&mut self.rt.prefs);
                    }
                }
            }
            Some(cur @ (6 | 10 | 13 | 14)) => {
                if let Some(ml) = self.file_list_for_screen_mut(cur) {
                    if !ml.loaded {
                        ml.load_from_root();
                    }
                }
                if cur == 6 {
                    if let Some(cc) = self.custom_campaign_list.as_ref() {
                        cc.sync_custom_campaign_difficulty_panel(&mut self.rt.mgr.arena);
                    }
                }
            }
            _ => {}
        }
        let dialog_visible = self.dialog_visible();
        let mut frame = FrameVisual::default();
        {
            let Self {
                slots,
                chain,
                gamedir,
                rt,
                director,
                font,
                text_measurer: _text_measurer,
                host,
                dialog_tree,
                dialog_root,
                dialog_cache,
                logo: self_logo,
                hover_frame,
                pressed_frame,
                bn_buttons_disabled,
                fps_text: _fps_text,
                options_widgets,
                map_list,
                custom_campaign_list,
                view_replay_list,
                load_saved_list,
                lan_join,
                lm_create_list,
                lan_create_extras,
                lm_load_list,
                lan_chatroom,
                misc_ui: _misc_ui,
                lan_error_strings,
                sp_profile,
                ..
            } = self;
            // 分轴定标单一源（host 宽高派生 `(W/0.8, H/0.6)`；E-0297 / E-0313）。
            let ui_scale = ui_scale_xy_of(host);
            // 真测回调跟随当前分轴定标（第 106 轮 ③：旧形 'static 句柄持装配期定标）。
            #[cfg(feature = "fontraster")]
            if let Some(m) = _text_measurer {
                m.set_ui_scale_xy(ui_scale);
            }
            let skin_resolver: &dyn crate::audio::NameResolver = &director.resolver;
            if let Some(cur) = rt.mgr.current {
                if let Some(slot) = slots.get_mut(cur as usize) {
                    if let Some(slot) = slot.as_mut() {
                        let active_list = match cur {
                            5 => map_list.as_ref(),
                            6 => custom_campaign_list.as_ref(),
                            9 => lm_create_list.as_ref(),
                            10 => lm_load_list.as_ref(),
                            13 => view_replay_list.as_ref(),
                            14 => load_saved_list.as_ref(),
                            _ => None,
                        };
                        let widget_overlay = if cur == 3 {
                            options_widgets.as_mut().map(|ow| {
                                ow.build_render_overlay_xy(
                                    &rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    *host,
                                    ui_scale,
                                )
                            })
                        } else if cur == 8 {
                            lan_join.as_ref().map(|lj| {
                                lj.build_render_overlay_xy(
                                    &rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    *host,
                                    ui_scale,
                                )
                            })
                        } else if cur == 4 {
                            // 屏 4 ProfilePanel 锚链＝自适应文字帧（StandardTitleTextTemplate/
                            // StandardSmallTextTemplate 族无显式宽高——E-0315 C1 求解器面）：
                            // 帧走查须带自适应叠层，否则整链布局未解＝三枚
                            // StandardMenuSmallButtonBaseBackdrop 石台＋编辑框背板零发射
                            // （War3xLocal SinglePlayerMenu.fdf ProfilePanel；2026-12-08 探针
                            // RECT/WRECT 两路对照在档任务记录——SelectProfileBackdrop 锚根
                            // 独解＝唯一幸存件）。
                            #[cfg(feature = "fontraster")]
                            let mut sp_ov = crate::render::WidgetRenderOverlay::adaptive(
                                _text_measurer.as_ref().map(|m| m.handle().0),
                            );
                            #[cfg(not(feature = "fontraster"))]
                            let mut sp_ov = crate::render::WidgetRenderOverlay::adaptive(None);
                            // 档案板编辑框 `NewProfileEditBox` 出字（E-0166 事实② 槽 55 初始化／
                            // E-0334 事实② `+0x254` 字号 0.015／E-0315 事实⑤ 光标与滚动）：
                            // 走控件叠层同承载（`walk_and_load_with_widgets` 的光标站→主文字站序，
                            // 与屏 3/8/11 同一消费面），不另开直发站以免双发。
                            if let Some(pb) = sp_profile.as_ref() {
                                if let Some(eb) = super::sp_profile::editbox_rect_px_xy(
                                    &rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    *host,
                                    ui_scale,
                                    &sp_ov,
                                ) {
                                    sp_ov.editbox_text = Some(pb.text_overlay_xy(eb, ui_scale));
                                    sp_ov.editbox_caret =
                                        pb.caret_overlay_xy(&slot.tree, eb, ui_scale);
                                }
                            }
                            Some(sp_ov)
                        } else if cur == 11 {
                            lan_chatroom.as_ref().map(|chat| {
                                chat.build_render_overlay_xy(
                                    &rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    *host,
                                    ui_scale,
                                )
                            })
                        } else if let Some(ml) = active_list {
                            let mut ov = ml.build_render_overlay_xy(
                                &rt.mgr.arena,
                                &slot.tree,
                                slot.root,
                                *host,
                                ui_scale,
                            );
                            if cur == 9 {
                                if let Some(ex) = lan_create_extras.as_ref() {
                                    ex.apply_to_overlay_xy(
                                        &rt.mgr.arena,
                                        &slot.tree,
                                        slot.root,
                                        *host,
                                        ui_scale,
                                        &ml.adv_options,
                                        &mut ov,
                                    );
                                }
                            }
                            Some(ov)
                        } else {
                            None
                        };
                        walk_and_load_with_widgets(
                            slot,
                            chain,
                            gamedir,
                            &rt.mgr.arena,
                            *host,
                            cur,
                            false,
                            font.as_ref(),
                            self_logo.as_ref(),
                            hover_frame.filter(|(hs, _)| *hs == cur).map(|(_, hf)| hf),
                            pressed_frame.filter(|(ps, _)| *ps == cur).map(|(_, pf)| pf),
                            *bn_buttons_disabled,
                            cur == 3 && rt.tab_seq.selected_tab.is_none(),
                            Some(skin_resolver),
                            widget_overlay.as_ref(),
                        );
                        // FPS 帧（用户裁定 2026-11-20：原版 1.27.0.52240 菜单
                        // **默认左下角**显示 FPS——版本帧〔E-0166④〕同机制无名代码
                        // 建帧；MENU-EV9 §C.4 契约 MF-3：经屏根分支 2 / 槽 0 分支 4
                        // 路由走 `dfst` 面，文本由窗口层每秒更新并驱动本 refresh；
                        // headless 不设文本=零波及）。
                        #[cfg(feature = "fontraster")]
                        if let (Some(f), Some(text)) = (font.as_ref(), _fps_text.as_deref()) {
                            let page_base = slot.list.textures.len() as u32;
                            let mut provider =
                                crate::render::AtlasGlyphProvider::new(f.cache, f.atlas, page_base)
                                    .with_font_file(f.file);
                            if let Some(cjk) = f.cjk_cache {
                                provider = provider.with_cjk_cache(cjk);
                            }
                            let viewport_y = host.c[2] - host.c[0];
                            let fps_route = crate::font::screen_root_chain::route_unnamed_code_frame(
                                crate::font::screen_root_chain::screen_inherits_standard_frame_template(cur),
                                None,
                                viewport_y,
                            );
                            let px_h = crate::font::metrics::pixel_height_e0236(
                                fps_route.height_ui() * ui_scale.y,
                                super::MENU_Y_SCALE,
                            ) as f32;
                            let x_left = host.c[1] + 0.0082 * ui_scale.x;
                            let fps_w = (0.25 * ui_scale.x).max(200.0);
                            let rect = [x_left, host.c[2] - px_h, x_left + fps_w, host.c[2]];
                            let quads = crate::render::frameui::text_markup_quads_e0224_anchored(
                                text,
                                px_h as u16,
                                0,
                                crate::font::MarkupAlign::Left,
                                crate::render::frameui::MarkupVAlign::Top,
                                fps_w,
                                [1.0; 4],
                                rect,
                                px_h,
                                super::MENU_Y_SCALE,
                                0.0,
                                &provider.unnamed_code_frame_face_view(),
                            );
                            println!(
                                "FPS-EMIT screen={cur} text={text} quads={} left={x_left:.1} px_h={px_h} (用户裁定 2026-11-20：原版 1.27.0.52240 默认左下角)",
                                quads.len()
                            );
                            slot.list.quads.extend(quads);
                            for (k, payload) in provider.page_payloads().into_iter().enumerate() {
                                let key = format!("atlas://frizqt/page{k}");
                                slot.payload_cache.insert(key.clone(), payload);
                                slot.list.textures.push(key);
                                slot.list.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
                            }
                        }
                        // E-0317/E-0320/E-0323：单人及局域网文件列表屏（5/6/9/10/13/14）行标题/角标与 MapInfoPane 文本发射。
                        #[cfg(feature = "fontraster")]
                        if matches!(cur, 5 | 6 | 9 | 10 | 13 | 14) {
                            if let (Some(f), Some(ov), Some(ml)) =
                                (font.as_ref(), widget_overlay.as_ref(), active_list)
                            {
                                let page_base = slot.list.textures.len() as u32;
                                let mut provider = crate::render::AtlasGlyphProvider::new(
                                    f.cache, f.atlas, page_base,
                                )
                                .with_font_file(f.file);
                                if let Some(cjk) = f.cjk_cache {
                                    provider = provider.with_cjk_cache(cjk);
                                }
                                let px_h = crate::font::metrics::pixel_height_e0236(
                                    0.011 * ui_scale.y,
                                    super::MENU_Y_SCALE,
                                )
                                .max(10) as f32;
                                // MENU-EV9 §C.3 ＋ E-0317 增补补事实④（本窗消费收口 E-0317
                                // 「字号绑定链未消费」沿留）：列表行项宿主＝类I 显式 Skin
                                // 通道（`FUN_6f0a9560` 建帧后显式
                                // `FUN_6f324ad0("MasterFont") → FUN_6f09ce60`）——face 落
                                // dfst（skins `[Default] MasterFont`，E-0275②）；字号＝
                                // `[FontHeights]` 键（屏 9 `CListBoxItemWar3` 显示名
                                // `+0x1ec`＝`MapListBoxItem` 生效 `0.013`／角标 `+0x200`＝
                                // `MapListBoxMaxPlayers`，读站 `0x6f29457f`/`0x6f2944a4 ∈
                                // FUN_6f294260`）。屏 5/6/10/13/14 行字号键未逐屏取证＝
                                // 维持行高派生旧承载（`cur != 9` 时两键为 `None`）。
                                let row_face = provider.master_font_skin_face_view();
                                let row_px_h = if cur == 9 {
                                    _misc_ui.map_list_row_item_height().map(|h| {
                                        crate::font::metrics::pixel_height_e0236(
                                            h * ui_scale.y,
                                            super::MENU_Y_SCALE,
                                        ) as f32
                                    })
                                } else {
                                    None
                                };
                                let badge_px_h = if cur == 9 {
                                    _misc_ui.map_list_row_max_players_height().map(|h| {
                                        crate::font::metrics::pixel_height_e0236(
                                            h * ui_scale.y,
                                            super::MENU_Y_SCALE,
                                        ) as f32
                                    })
                                } else {
                                    None
                                };
                                let pad_px =
                                    crate::glue::maplist::ROW_ICON_TEXT_PAD_UI * ui_scale.x;
                                // 影色（E-0317 增补 S9ROWS-EV Q7：`0xff000000`）——屏 9 行
                                // 钉面携位移（`None`＝旧承载无影）。
                                let row_shadow_color = crate::glue::mapinfo::argb_to_rgba_f32(
                                    crate::glue::mapinfo::COLOR_ROW_TEXT_SHADOW,
                                );
                                for row in &ov.map_list_rows {
                                    let tx0 = (row.icon_px[2]
                                        + row.text_pad_px.unwrap_or(pad_px * 0.35))
                                    .min(row.row_px[2]);
                                    let avail_w = (row.row_px[2] - tx0).max(0.0);
                                    if avail_w > 1.0 && !row.text.is_empty() {
                                        let q =
                                            crate::render::frameui::text_markup_quads_e0224_anchored(
                                                &row.text,
                                                row_px_h.unwrap_or(px_h) as u16,
                                                0,
                                                crate::font::MarkupAlign::Left,
                                                crate::render::frameui::MarkupVAlign::Middle,
                                                avail_w,
                                                row.text_color,
                                                [tx0, row.row_px[1], row.row_px[2], row.row_px[3]],
                                                row_px_h.unwrap_or(px_h),
                                                super::MENU_Y_SCALE,
                                                0.0,
                                                &row_face,
                                            );
                                        // 影先主后（E-0234① 提交序；屏 9 行钉面携位移）。
                                        match row.text_shadow_delta_px {
                                            Some(delta) => slot.list.quads.extend(
                                                crate::render::frameui::shadow_quads_e0234(
                                                    &q,
                                                    delta,
                                                    row_shadow_color,
                                                ),
                                            ),
                                            None => slot.list.quads.extend(q),
                                        }
                                    }
                                    if let Some(badge) = row.badge.as_deref() {
                                        let bw = (row.icon_px[2] - row.icon_px[0]).max(1.0);
                                        let badge_h = badge_px_h.unwrap_or((px_h * 0.85).max(8.0));
                                        let q =
                                            crate::render::frameui::text_markup_quads_e0224_anchored(
                                                badge,
                                                badge_h as u16,
                                                0,
                                                crate::font::MarkupAlign::Center,
                                                crate::render::frameui::MarkupVAlign::Middle,
                                                bw,
                                                row.badge_color.unwrap_or([1.0; 4]),
                                                row.icon_px,
                                                badge_h,
                                                super::MENU_Y_SCALE,
                                                0.0,
                                                &row_face,
                                            );
                                        match row.badge_shadow_delta_px {
                                            Some(delta) => slot.list.quads.extend(
                                                crate::render::frameui::shadow_quads_e0234(
                                                    &q,
                                                    delta,
                                                    row_shadow_color,
                                                ),
                                            ),
                                            None => slot.list.quads.extend(q),
                                        }
                                    }
                                }
                                // 屏 9 的地图信息自 E-0331 C2 起由 `MapInfoPane` 子屏承载（FDF 帧位＋
                                // `Layout` 写序列），不再走本粗略行发射；屏 5/6/10/13/14 维持原路。
                                let info_rect = (cur != 9)
                                    .then(|| {
                                        ml.container_rect_xy(
                                            &rt.mgr.arena,
                                            &slot.tree,
                                            slot.root,
                                            *host,
                                            ui_scale,
                                            crate::glue::maplist::MAP_INFO_PANE_CONTAINER_FRAME,
                                        )
                                    })
                                    .flatten();
                                if let (Some(ir), Some(disp)) =
                                    (info_rect, ml.map_info.display.as_ref())
                                {
                                    let lines = [
                                        disp.map_name.as_str(),
                                        disp.suggested_players.as_str(),
                                        disp.map_size.as_str(),
                                        disp.map_tileset.as_str(),
                                        disp.map_desc.as_str(),
                                    ];
                                    let line_step = px_h * 1.35;
                                    let mut y_cur = ir[1]
                                        + crate::glue::maplist::ROW_HEIGHT_UI * ui_scale.y
                                        + 8.0;
                                    let w = (ir[2] - ir[0] - 8.0).max(1.0);
                                    for text in lines {
                                        if y_cur + line_step > ir[3] {
                                            break;
                                        }
                                        if !text.is_empty() {
                                            let q = crate::render::frameui::text_markup_quads_e0224_anchored(
                                                text,
                                                px_h as u16,
                                                0,
                                                crate::font::MarkupAlign::Left,
                                                crate::render::frameui::MarkupVAlign::Top,
                                                w,
                                                [1.0; 4],
                                                [ir[0] + 4.0, y_cur, ir[2] - 4.0, y_cur + line_step],
                                                px_h,
                                                super::MENU_Y_SCALE,
                                                0.0,
                                                &provider,
                                            );
                                            slot.list.quads.extend(q);
                                        }
                                        y_cur += line_step;
                                    }
                                }
                                for (k, payload) in provider.page_payloads().into_iter().enumerate()
                                {
                                    let key = format!("atlas://maplist/page{k}");
                                    slot.payload_cache.insert(key.clone(), payload);
                                    slot.list.textures.push(key);
                                    slot.list.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
                                }
                            }
                        }
                        // E-0323 C2/C3/C5：局域网屏动态文字发射（屏 8 PlayerNameEditBox/房间行、
                        // 屏 11 GameNameValue/TeamSetup 槽位/ChatTextArea/ChatEditBox）。屏 9
                        // `GameSpeedValue` 不在此直发——走控件叠层的运行期文本覆写
                        // （`LanCreateExtras::apply_to_overlay`，LMCREATE-W K4）。
                        #[cfg(feature = "fontraster")]
                        if matches!(cur, 8 | 11) {
                            if let Some(f) = font.as_ref() {
                                let page_base = slot.list.textures.len() as u32;
                                // 五档 face 挂载（MENU-EV10 契约①/MENU-EV11 契约①——
                                // 屏 11 `ChatEditBox` `FUN_6f2a1f40` 产物可落任一档）。
                                let provider = with_all_chat_faces(
                                    crate::render::AtlasGlyphProvider::new(
                                        f.cache, f.atlas, page_base,
                                    )
                                    .with_font_file(f.file),
                                    f,
                                );
                                let px_h = crate::font::metrics::pixel_height_e0236(
                                    0.011 * ui_scale.y,
                                    super::MENU_Y_SCALE,
                                )
                                .max(10) as f32;
                                let fallback_ov = crate::render::WidgetRenderOverlay::adaptive(
                                    super::lan::lan_subscreen_measurer(
                                        cur,
                                        lan_join.as_ref(),
                                        lan_create_extras.as_ref(),
                                        lan_chatroom.as_ref(),
                                    )
                                    .map(|h| h.0),
                                );
                                let rects = crate::render::frameui::layout_px_rects_with_widgets_xy(
                                    &rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    *host,
                                    ui_scale,
                                    widget_overlay.as_ref().unwrap_or(&fallback_ov),
                                );
                                let mut emit_text =
                                    |text: &str,
                                     r: [f32; 4],
                                     color: [f32; 4],
                                     align: crate::font::MarkupAlign,
                                     h: f32,
                                     flags: u32| {
                                        if text.is_empty() {
                                            return;
                                        }
                                        let w = (r[2] - r[0]).max(1.0);
                                        let q =
                                        crate::render::frameui::text_markup_quads_e0224_anchored(
                                            text,
                                            h as u16,
                                            flags,
                                            align,
                                            crate::render::frameui::MarkupVAlign::Middle,
                                            w,
                                            color,
                                            r,
                                            h,
                                            super::MENU_Y_SCALE,
                                            0.0,
                                            &provider.editbox_face_view(),
                                        );
                                        slot.list.quads.extend(q);
                                    };
                                // C10（2026-12-06 M-TEXT-3）：编辑框主文字直发的
                                // quad 收集后延后并入（`emit_text` 闭包独占借用
                                // `slot.list.quads`——E0501；编辑框与行/聊天区文本
                                // 无重叠，painter 序后移无视觉差）。
                                let mut deferred_editbox_quads: Vec<crate::render::DrawQuad> =
                                    Vec::new();
                                match cur {
                                    8 => {
                                        if let Some(lj) = lan_join.as_ref() {
                                            if let Some(eb) = super::lan::find_rect_by_name(
                                                &rt.mgr.arena,
                                                &rects,
                                                "PlayerNameEditBox",
                                            ) {
                                                // MENU-EV9 §A（契约 MF-1）：屏 8 屏根 `LocalMultiplayerJoin`
                                                // 继承 `StandardFrameTemplate`（`MasterFont 0.015`）⇒ 走屏根
                                                // 分支 2 句柄量化回算高（Y=600 `0x3c75c290`/15px，Y=768 `0x3c733334`/19px）。
                                                let viewport_y = host.c[2] - host.c[0];
                                                let font_h =
                                                    crate::render::frameui::resolve_editbox_font_height_in_tree(
                                                        &lj.player_name,
                                                        &slot.tree,
                                                        "PlayerNameEditBox",
                                                        viewport_y,
                                                    );
                                                let (_, container) = editbox_text_emit_args(
                                                    &lj.player_name,
                                                    eb,
                                                    ui_scale,
                                                    font_h,
                                                );
                                                let txt_ov =
                                                    crate::render::frameui::EditBoxTextOverlay {
                                                        text: lj.player_name.text.clone(),
                                                        container_px: container,
                                                        font_height_ui: font_h,
                                                        color: [1.0; 4],
                                                        scroll: Some(crate::render::frameui::editbox_scroll_e0334b::EditBoxScrollCarrier::from_editbox(
                                                            lj.player_name.text.len(),
                                                            lj.player_name.cursor,
                                                        )),
                                                    };
                                                deferred_editbox_quads.extend(
                                                    crate::render::frameui::editbox_main_text_quads_xy(
                                                        &txt_ov,
                                                        ui_scale,
                                                        super::MENU_Y_SCALE,
                                                        &provider.editbox_face_view(),
                                                    ),
                                                );
                                            }
                                            // E-0331 增补 C4：选中房间摘要两行（FDF `JUSTIFYRIGHT`、白字）——
                                            // `GameCreatorValue`＝房主名经截断省略体（可用宽＝值帧宽−标签文本宽、
                                            // 目标缓冲 16B）；`GameSpeedValue`＝4 键表串经 UI 串表展开。
                                            if let Some(vr) = super::lan::find_rect_by_name(
                                                &rt.mgr.arena,
                                                &rects,
                                                "GameCreatorValue",
                                            ) {
                                                let creator =
                                                    super::lan::lmjoin_summary::fit_game_creator_text_xy(
                                                        &slot.tree,
                                                        &lj.game_creator,
                                                        vr,
                                                        ui_scale,
                                                        &|k: &str| {
                                                        lan_error_strings
                                                            .get(k)
                                                            .cloned()
                                                            .unwrap_or_else(|| k.to_string())
                                                    },
                                                );
                                                emit_text(
                                                    &creator,
                                                    vr,
                                                    [1.0; 4],
                                                    crate::font::MarkupAlign::Right,
                                                    px_h,
                                                    0,
                                                );
                                            }
                                            if let Some(sr) = super::lan::find_rect_by_name(
                                                &rt.mgr.arena,
                                                &rects,
                                                "GameSpeedValue",
                                            ) {
                                                let speed = lj
                                                    .game_speed_key
                                                    .map(|k| {
                                                        lan_error_strings
                                                            .get(k)
                                                            .cloned()
                                                            .unwrap_or_else(|| k.to_string())
                                                    })
                                                    .unwrap_or_default();
                                                emit_text(
                                                    &speed,
                                                    sr,
                                                    [1.0; 4],
                                                    crate::font::MarkupAlign::Right,
                                                    px_h,
                                                    0,
                                                );
                                            }
                                            if let Some(ov) = widget_overlay.as_ref() {
                                                for row in &ov.map_list_rows {
                                                    emit_text(
                                                        &row.text,
                                                        [
                                                            row.row_px[0] + 4.0,
                                                            row.row_px[1],
                                                            row.row_px[2] - 4.0,
                                                            row.row_px[3],
                                                        ],
                                                        row.text_color,
                                                        crate::font::MarkupAlign::Left,
                                                        px_h,
                                                        0,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    11 => {
                                        if let Some(chat) = lan_chatroom.as_ref() {
                                            if let Some(gn) = super::lan::find_rect_by_name(
                                                &rt.mgr.arena,
                                                &rects,
                                                "GameNameValue",
                                            ) {
                                                emit_text(
                                                    &chat.game_name,
                                                    gn,
                                                    [1.0; 4],
                                                    crate::font::MarkupAlign::Left,
                                                    px_h,
                                                    0,
                                                );
                                            }
                                            if let Some(ov) = widget_overlay.as_ref() {
                                                for row in &ov.map_list_rows {
                                                    emit_text(
                                                        &row.text,
                                                        [
                                                            row.row_px[0] + 4.0,
                                                            row.row_px[1],
                                                            row.row_px[2] - 4.0,
                                                            row.row_px[3],
                                                        ],
                                                        row.text_color,
                                                        crate::font::MarkupAlign::Left,
                                                        px_h,
                                                        0,
                                                    );
                                                }
                                            }
                                            if let Some(eb) = super::lan::find_rect_by_name(
                                                &rt.mgr.arena,
                                                &rects,
                                                "ChatEditBox",
                                            ) {
                                                // MENU-EV9 §B（契约 MF-2）：屏 11 `GameChatroom ChatEditBox`
                                                // 由 `FUN_6f2bcd60` 走 `FUN_6f2a1f40`（`chat.chat_font_path`）＋
                                                // `[FontHeights] ChatroomChatEditBox = 0.015` 写 8 帧 `+0x30`
                                                // （分支 2 量化高，替代 R129 缺省档 0.012）。
                                                let viewport_y = host.c[2] - host.c[0];
                                                let font_h =
                                                    chat.resolved_chat_edit_height_ui(viewport_y);
                                                let (_, container) = editbox_text_emit_args(
                                                    &chat.chat_input,
                                                    eb,
                                                    ui_scale,
                                                    font_h,
                                                );
                                                let txt_ov =
                                                    crate::render::frameui::EditBoxTextOverlay {
                                                        text: chat.chat_input.text.clone(),
                                                        container_px: container,
                                                        font_height_ui: font_h,
                                                        color: [1.0; 4],
                                                        scroll: Some(crate::render::frameui::editbox_scroll_e0334b::EditBoxScrollCarrier::from_editbox(
                                                            chat.chat_input.text.len(),
                                                            chat.chat_input.cursor,
                                                        )),
                                                    };
                                                deferred_editbox_quads.extend(
                                                    crate::render::frameui::editbox_main_text_quads_xy(
                                                        &txt_ov,
                                                        ui_scale,
                                                        super::MENU_Y_SCALE,
                                                        &provider.face_view_for_font_path(
                                                            &chat.chat_font_path,
                                                        ),
                                                    ),
                                                );
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                                // E-0325 增补四契约 C-HIST2-1..7（CHAT-HIST2-W）：屏 11
                                // `ChatTextArea` 聊天历史由 `CTextArea` 模型出行（`lan::chat_area`）
                                // ——行数＝floor(内高÷步长)（增补四定谳 8 行）、行框宽＝断行输入宽
                                // ＝((c3−c1)−sbw)−2×内缩−0.0165（sbw＝绑定滚动条施加宽因子）、
                                // 影像素位移按视口轴、帧更新序 +0x224→行构建→+0x228→行解析→
                                // +0x220→滚到底/填行；字体未解＝显式不出字。
                                let deferred_textarea_quads: Vec<crate::render::DrawQuad> =
                                    match cur {
                                        11 => lan_chatroom
                                            .as_mut()
                                            .and_then(|chat| {
                                                let ta = super::lan::find_rect_by_name(
                                                    &rt.mgr.arena,
                                                    &rects,
                                                    "ChatTextArea",
                                                )?;
                                                let face_path = chat.chat_font_path.clone();
                                                super::lan::chat_area::emit_chat_area_rows(
                                                    &mut chat.chat_area,
                                                    ta,
                                                    ui_scale,
                                                    [host.c[3] - host.c[1], host.c[2] - host.c[0]],
                                                    super::MENU_Y_SCALE,
                                                    &provider.face_view_for_font_path(&face_path),
                                                )
                                                .ok()
                                            })
                                            .unwrap_or_default(),
                                        _ => Vec::new(),
                                    };
                                // E-0325 增补五事实⑬（MENU-CHAT-SCROLLBAR-W）：屏 11
                                // `ChatScrollBar` 子件——绑定继承模板的背景/增钮/减钮/滑块四件
                                // （名字/尺寸/纹理源全自生效 FDF 树）；背景几何＝`scroll_rect`
                                // 宿主矩形、滑块＝`thumb_offset`＋垂直 BOTTOM 锚；显隐随
                                // `+0x20c`（短历史隐藏＝零发射）。层序：`ChatTextArea` 子链
                                // 头插序＝后建滚动条先画（先于行框文字；滚动条位于文本区右侧
                                // 0.0165 带，与行框零重叠）。增/减钮按定位站 `FUN_6f0abbc0`
                                // 轴门分支布点发射（E-0325 增补六事实⑯，R167 消费落码——
                                // `button_anchor_rect_ui` 垂直 inc 顶带/dec 底带；命中矩形
                                // 与发射布点同源＝`chat_scrollbar_button_rects_px`，供
                                // runtime 输入接线消费〔MENU-INPUT-W W1，R169〕）。
                                let deferred_scrollbar: crate::render::DrawList = match cur {
                                    11 => lan_chatroom
                                        .as_ref()
                                        .and_then(|chat| {
                                            let ta = super::lan::find_rect_by_name(
                                                &rt.mgr.arena,
                                                &rects,
                                                "ChatTextArea",
                                            )?;
                                            Some(super::lan::chat_area::emit_chat_scrollbar_parts(
                                                &chat.chat_area,
                                                &slot.tree,
                                                ta,
                                                ui_scale,
                                            ))
                                        })
                                        .map(|e| e.list)
                                        .unwrap_or_default(),
                                    _ => crate::render::DrawList::default(),
                                };
                                slot.list.quads.extend(deferred_editbox_quads);
                                if !deferred_scrollbar.textures.is_empty() {
                                    // 背板/滑块 BLP 走统一链读＋mip0 解码（失败=1×1 透明
                                    // ＋`TEXTURE-LOADING-MISS`，`load_cache_misses` 同源）。
                                    load_cache_misses(
                                        &mut slot.payload_cache,
                                        &deferred_scrollbar.textures,
                                        chain,
                                        gamedir,
                                    );
                                    // 表内去重（走查侧 `texture_index` 同式）：同路径已在表
                                    // 则复用其下标，避免同一 BLP 双槽。
                                    let mut remap: Vec<u32> =
                                        Vec::with_capacity(deferred_scrollbar.textures.len());
                                    for (i, path) in deferred_scrollbar.textures.iter().enumerate()
                                    {
                                        match slot.list.textures.iter().position(|p| p == path) {
                                            Some(hit) => remap.push(hit as u32),
                                            None => {
                                                slot.list.textures.push(path.clone());
                                                slot.list.texture_flags.push(
                                                    deferred_scrollbar
                                                        .texture_flags
                                                        .get(i)
                                                        .copied()
                                                        .unwrap_or(UI_TEXTURE_FLAGS_BASE),
                                                );
                                                remap.push((slot.list.textures.len() - 1) as u32);
                                            }
                                        }
                                    }
                                    slot.list.quads.extend(
                                        deferred_scrollbar.quads.into_iter().map(|mut q| {
                                            q.texture = remap[q.texture as usize];
                                            q
                                        }),
                                    );
                                }
                                slot.list.quads.extend(deferred_textarea_quads);
                                for (k, payload) in provider.page_payloads().into_iter().enumerate()
                                {
                                    let key = format!("atlas://lan/page{k}");
                                    slot.payload_cache.insert(key.clone(), payload);
                                    slot.list.textures.push(key);
                                    slot.list.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
                                }
                            }
                        }
                        // E-0331 C1：屏 8/9/11 槽 55 三件子屏合成——以宿主容器帧矩形为子屏根
                        // 矩形走查子屏树（独立帧池，`lan::subscreen` 档头），并入同一帧合成物；
                        // 容器不可解（宿主面板隐藏）的子屏自然跳过。
                        // 合成序（painter 序）：屏 8/9 的列表框子屏（背板＋滚动条）是列表行的底板，
                        // 先于宿主表并入——宿主列表行由控件叠层发射在 `slot.list` 内，原版行帧为
                        // 列表框运行期子帧（画在背板之上；与屏 5 原生 `MapListBox`「静态帧→行
                        // 叠层」同序）；地图信息／高级选项／队伍子屏仍在其后。
                        // （产物离屏读数暴露：整表之后并入时半透明背板压暗行文字与选中高亮。）
                        let lan_list_screen = matches!(cur, 8 | 9);
                        if !lan_list_screen {
                            frame.append(&slot.list, &slot.payload_cache);
                        }
                        {
                            use super::lan::subscreen::{
                                SubScreenInstance, ADV_OPTIONS_PANE, MAP_INFO_PANE,
                            };
                            use super::lan::LanSubScreens;
                            // 子屏叠层的文本真测回调（各屏 LanSubScreens 持共享句柄——第 106 轮 ②）。
                            let subs_meas = super::lan::lan_subscreen_measurer(
                                cur,
                                lan_join.as_ref(),
                                lan_create_extras.as_ref(),
                                lan_chatroom.as_ref(),
                            )
                            .map(|h| h.0);
                            // 屏 9：`AdvancedOptionsPane` 子屏叠层带 5 个复选框勾选态（句柄取子屏独立帧池）。
                            let adv_checked = match cur {
                                9 => lan_create_extras
                                    .as_ref()
                                    .zip(lm_create_list.as_ref())
                                    .map(|(ex, ml)| ex.adv_checked_frames(&ml.adv_options)),
                                _ => None,
                            };
                            // E-0331 C2：地图信息子屏同步——显示快照→值帧文本/图标/顶行定位/占位小地图＋
                            // `Layout` 写序列落盘（屏 8＝选中房间联动〔C4：`SetMapPath` 后防抖装载〕；
                            // 屏 9＝选中地图；屏 11＝创房/入房快照）。
                            let map_display: Option<crate::glue::mapinfo::MapInfoDisplay> =
                                match cur {
                                    8 => {
                                        lan_join.as_ref().and_then(|lj| lj.map_info.display.clone())
                                    }
                                    9 => lm_create_list
                                        .as_ref()
                                        .and_then(|ml| ml.map_info.display.clone()),
                                    11 => lan_chatroom.as_ref().and_then(|c| c.map_display.clone()),
                                    _ => None,
                                };
                            let resolve_key = |k: &str| {
                                lan_error_strings
                                    .get(k)
                                    .cloned()
                                    .unwrap_or_else(|| k.to_string())
                            };
                            // 屏 9 `MapListBox` 子屏滚动条 slot 72 布局写站（E-0169 增补
                            // S9ROWS-EV Q1/Q2，2026-12-07 S9ROWS-W）：`SetHeight(h−+0x208−+0x200)`
                            // ＋`SetPoint(2 TOPRIGHT→容器 TOPRIGHT, −+0x20c, −+0x200)`——容器
                            // 矩形＝宿主 `MapListContainer` 帧布局矩形（子屏根矩形同源）。
                            if cur == 9 {
                                if let Some(inst) = lan_create_extras.as_mut().and_then(|s| {
                                    s.subscreens.get_mut(super::lan::subscreen::MAP_LIST_BOX)
                                }) {
                                    if let Some(c) = inst.container_px_xy(
                                        &rt.mgr.arena,
                                        &slot.tree,
                                        slot.root,
                                        *host,
                                        ui_scale,
                                    ) {
                                        let h_ui = (c[3] - c[1]) / ui_scale.y;
                                        let (h, x_off, y_off) = crate::glue::maplist::listbox_layout::scrollbar_placement_ui(h_ui);
                                        inst.set_height(
                                            super::lan::subscreen::MAP_LIST_SCROLL_BAR,
                                            h as f64,
                                        );
                                        inst.set_point(
                                            super::lan::subscreen::MAP_LIST_SCROLL_BAR,
                                            crate::glue::mapinfo::layout_e0331::ANCHOR_TOPRIGHT,
                                            crate::glue::mapinfo::layout_e0331::ANCHOR_TOPRIGHT,
                                            super::lan::subscreen::MAP_LIST_BOX,
                                            x_off as f64,
                                            y_off as f64,
                                        );
                                    }
                                }
                            }
                            // `MinimapImage` 装载体（E-0321③/E-0329④；2026-12-08 R126＋屏 11 复用）：
                            // 屏 9 取地图列表四路结果，屏 11 取大厅归档真图/占位源，屏 8 传 `None` 沿用占位面。
                            let map_minimap_owned = match cur {
                                9 => lm_create_list
                                    .as_ref()
                                    .map(|ml| ml.minimap_source().clone()),
                                11 => lan_chatroom.as_ref().map(|c| c.minimap_source.clone()),
                                _ => None,
                            };
                            let map_minimap = map_minimap_owned.as_ref();
                            let map_info_pane = {
                                let subs: Option<&mut LanSubScreens> = match cur {
                                    8 => lan_join.as_mut().map(|s| &mut s.subscreens),
                                    9 => lan_create_extras.as_mut().map(|s| &mut s.subscreens),
                                    11 => lan_chatroom.as_mut().map(|s| &mut s.subscreens),
                                    _ => None,
                                };
                                match subs {
                                    Some(subs) => super::lan::mapinfo_pane::sync_for_screen(
                                        subs,
                                        &rt.mgr.arena,
                                        &slot.tree,
                                        slot.root,
                                        *host,
                                        cur,
                                        map_display.as_ref(),
                                        &resolve_key,
                                        map_minimap,
                                    ),
                                    None => Default::default(),
                                }
                            };
                            // E-0331 C3′：屏 8/11 `AdvancedOptionsDisplay` 子屏 `SetFlags`——屏 11＝本局
                            // 旗标（创房携带；默认 `0x648` 隐藏整板）；屏 8＝选中房间 `stat+0x34`
                            // （E-0331 增补 Q10a：statString 速度/旗标分立，LAN-STATSTRING-Q10-W 已按
                            // Q10 勘正协议层并接线）。
                            let adv_flags: Option<u32> = match cur {
                                8 => lan_join.as_ref().map(|lj| lj.adv_display_flags),
                                11 => lan_chatroom.as_ref().map(|c| c.adv_flags),
                                _ => None,
                            };
                            {
                                let subs: Option<&mut LanSubScreens> = match cur {
                                    8 => lan_join.as_mut().map(|s| &mut s.subscreens),
                                    11 => lan_chatroom.as_mut().map(|s| &mut s.subscreens),
                                    _ => None,
                                };
                                if let Some(subs) = subs {
                                    super::lan::advopt_display::sync_for_screen(
                                        subs,
                                        adv_flags,
                                        &resolve_key,
                                    );
                                }
                            }
                            let overlay_for =
                                |inst: &SubScreenInstance| match (&adv_checked, inst.frame_def()) {
                                    (Some(checked), ADV_OPTIONS_PANE) => {
                                        let mut ov =
                                            crate::render::WidgetRenderOverlay::adaptive(subs_meas);
                                        ov.checked_frames = checked.clone();
                                        ov
                                    }
                                    (_, MAP_INFO_PANE) => {
                                        super::lan::mapinfo_pane::overlay_with_icons(
                                            &map_info_pane,
                                            subs_meas,
                                        )
                                    }
                                    _ => crate::render::WidgetRenderOverlay::adaptive(subs_meas),
                                };
                            let mut subs: Option<&mut LanSubScreens> = match cur {
                                8 => lan_join.as_mut().map(|s| &mut s.subscreens),
                                9 => lan_create_extras.as_mut().map(|s| &mut s.subscreens),
                                11 => lan_chatroom.as_mut().map(|s| &mut s.subscreens),
                                _ => None,
                            };
                            let mut n = 0usize;
                            // 第一批：列表框子屏（背板＋滚动条）——宿主列表行的底板。
                            if let Some(subs) = subs.as_deref_mut() {
                                n += super::lan::subscreen::composite_screen(
                                    subs,
                                    &rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    *host,
                                    &mut slot.payload_cache,
                                    chain,
                                    gamedir,
                                    font.as_ref(),
                                    Some(skin_resolver),
                                    &mut frame,
                                    overlay_for,
                                    SubScreenInstance::is_list_box,
                                );
                            }
                            if lan_list_screen {
                                frame.append(&slot.list, &slot.payload_cache);
                            }
                            // 第二批：地图信息／高级选项／队伍子屏。
                            if let Some(subs) = subs {
                                n += super::lan::subscreen::composite_screen(
                                    subs,
                                    &rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    *host,
                                    &mut slot.payload_cache,
                                    chain,
                                    gamedir,
                                    font.as_ref(),
                                    Some(skin_resolver),
                                    &mut frame,
                                    overlay_for,
                                    |inst| !inst.is_list_box(),
                                );
                            }
                            // 屏 11 `TeamSetup` 真 `PlayerSlot.fdf` 控件、自定义势力金色标题与弹出菜单
                            // （E-0321 增补 TEAMSETUP-EV；绘制于 `TeamSetup` 子屏背板之上）。
                            if cur == 11 {
                                if let Some(chat) = lan_chatroom.as_ref() {
                                    if chat.teamsetup_ui.template.is_some() {
                                        let ts_ov =
                                            crate::render::WidgetRenderOverlay::adaptive(subs_meas);
                                        let ts_rects =
                                            crate::render::frameui::layout_px_rects_with_widgets_xy(
                                                &rt.mgr.arena,
                                                &slot.tree,
                                                slot.root,
                                                *host,
                                                ui_scale,
                                                &ts_ov,
                                            );
                                        if let Some(ts_px) = super::lan::find_rect_by_name(
                                            &rt.mgr.arena,
                                            &ts_rects,
                                            "TeamSetupContainer",
                                        ) {
                                            let is_host = !chat.multiplayer || chat.my_pid == 1;
                                            let rows =
                                                super::lan::teamsetup_ui::composite_teamsetup(
                                                    &chat.teamsetup_ui,
                                                    &chat.slots,
                                                    ts_px,
                                                    *host,
                                                    is_host,
                                                    chat.my_pid,
                                                    &chat.host_player,
                                                    &chat.player_names,
                                                    chat.adv_flags,
                                                    chat.map_lobby_meta.as_ref(),
                                                    &mut slot.payload_cache,
                                                    chain,
                                                    gamedir,
                                                    font.as_ref(),
                                                    Some(skin_resolver),
                                                    &mut frame,
                                                );
                                            if rows > 0 {
                                                println!(
                                                    "LAN-TEAMSETUP-PLAYERSLOTS rows={rows} popup={} (E-0321 增补 TEAMSETUP-EV)",
                                                    chat.teamsetup_ui.active_popup.is_some()
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                            if n > 0 {
                                println!(
                                    "LAN-SUBSCREEN-COMPOSITE screen={cur} items={n} (E-0331 C1：子屏根矩形=容器帧矩形)"
                                );
                            }
                        }
                        // E-0315 C5：OptionsConfirmDialog 打开时在暗幕之上叠加居中弹窗树。
                        if cur == 3 {
                            if let Some(ow) = options_widgets.as_ref() {
                                if ow.confirm.open {
                                    if let (Some(ctree), Some(croot)) =
                                        (ow.confirm_tree.as_ref(), ow.confirm_root)
                                    {
                                        let confirm_overlay =
                                            crate::render::WidgetRenderOverlay::adaptive(
                                                options_widgets
                                                    .as_ref()
                                                    .and_then(|ow| ow.text_measurer)
                                                    .map(|h| h.0),
                                            );
                                        let lookup = |key: &str| skin_resolver.resolve(key);
                                        let skin_cb: Option<&dyn Fn(&str) -> Option<String>> =
                                            Some(&lookup);
                                        #[cfg_attr(not(feature = "fontraster"), allow(unused_mut))]
                                        let mut cdlg = crate::render::walk_screen_with_widgets_xy(
                                            &rt.mgr.arena,
                                            ctree,
                                            croot,
                                            *host,
                                            ui_scale,
                                            |n| backdrop_background(n).map(str::to_owned),
                                            &[],
                                            skin_cb,
                                            Some(&confirm_overlay),
                                        );
                                        load_cache_misses(
                                            dialog_cache,
                                            &cdlg.textures,
                                            chain,
                                            gamedir,
                                        );
                                        // 弹窗树文字发射（2026-12-09 用户报障「选择了分辨率，
                                        // 出现的按钮上面没有文字」修复——此前本块只走图像 quads，
                                        // 标题/说明/超时标签/确认/取消五静态文字面零发射＝按钮底框
                                        // 可见而字不在）。站形＝屏文字站同源（dialog 站先例
                                        // `atlas://frizqt/dialog-page{k}`）：page_base＝走查纹理数、
                                        // 字形页后推进 cdlg.textures（缓存键独立前缀防与主弹窗页
                                        // 混挂），append 重映射按路径命缓存。倒计时 VALUE 帧
                                        // （OptionsTimeoutValue 无静态 Text）原版 SetText 站未取证
                                        // ＝不实现（沿留登记），标签面静态文字在场。
                                        #[cfg(feature = "fontraster")]
                                        if let Some(f) = font.as_ref() {
                                            let page_base = cdlg.textures.len() as u32;
                                            let mut cprovider =
                                                crate::render::AtlasGlyphProvider::new(
                                                    f.cache, f.atlas, page_base,
                                                )
                                                .with_font_file(f.file);
                                            if let Some(cjk) = f.cjk_cache {
                                                cprovider = cprovider.with_cjk_cache(cjk);
                                            }
                                            let cemit =
                                                crate::render::emit_screen_text_quads_with_state_xy(
                                                    &rt.mgr.arena,
                                                    ctree,
                                                    croot,
                                                    *host,
                                                    ui_scale,
                                                    super::MENU_Y_SCALE,
                                                    &cprovider,
                                                    None,
                                                    None,
                                                    &[],
                                                    None,
                                                );
                                            cdlg.quads.extend(cemit.quads);
                                            for (k, payload) in
                                                cprovider.page_payloads().into_iter().enumerate()
                                            {
                                                let key = format!(
                                                    "atlas://frizqt/confirm-dialog-page{k}"
                                                );
                                                dialog_cache.insert(key.clone(), payload);
                                                cdlg.textures.push(key);
                                                cdlg.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
                                            }
                                        }
                                        frame.append(&cdlg, dialog_cache);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if dialog_visible {
                if let (Some(tree), Some(root)) = (dialog_tree.as_ref(), *dialog_root) {
                    #[cfg(feature = "fontraster")]
                    let dlg_ov = crate::render::WidgetRenderOverlay::adaptive(
                        _text_measurer.as_ref().map(|m| m.handle().0),
                    );
                    #[cfg(not(feature = "fontraster"))]
                    let dlg_ov = crate::render::WidgetRenderOverlay::adaptive(None);
                    let lookup = |key: &str| skin_resolver.resolve(key);
                    let skin_cb: Option<&dyn Fn(&str) -> Option<String>> = Some(&lookup);
                    #[allow(unused_mut)]
                    let mut dlg = crate::render::walk_screen_with_widgets_xy(
                        &rt.mgr.arena,
                        tree,
                        root,
                        *host,
                        ui_scale,
                        |n| backdrop_background(n).map(str::to_owned),
                        &[],
                        skin_cb,
                        Some(&dlg_ov),
                    );
                    load_cache_misses(dialog_cache, &dlg.textures, chain, gamedir);
                    #[cfg(feature = "fontraster")]
                    if let Some(f) = font.as_ref() {
                        let page_base = dlg.textures.len() as u32;
                        let mut provider =
                            crate::render::AtlasGlyphProvider::new(f.cache, f.atlas, page_base)
                                .with_font_file(f.file);
                        if let Some(cjk) = f.cjk_cache {
                            provider = provider.with_cjk_cache(cjk);
                        }
                        let emit = crate::render::emit_screen_text_quads_with_state_xy(
                            &rt.mgr.arena,
                            tree,
                            root,
                            *host,
                            ui_scale,
                            super::MENU_Y_SCALE,
                            &provider,
                            None,
                            None,
                            &[],
                            None,
                        );
                        dlg.quads.extend(emit.quads);
                        if let Some(msg) = rt
                            .mgr
                            .war3_dialog
                            .as_ref()
                            .map(|d| d.text())
                            .filter(|t| !t.is_empty())
                        {
                            let drects = crate::render::frameui::layout_px_rects_with_widgets_xy(
                                &rt.mgr.arena,
                                tree,
                                root,
                                *host,
                                ui_scale,
                                &dlg_ov,
                            );
                            let text_rect =
                                super::lan::find_rect_by_name(&rt.mgr.arena, &drects, "DialogText")
                                    .or_else(|| {
                                        super::lan::find_rect_by_name(
                                            &rt.mgr.arena,
                                            &drects,
                                            "DialogWar3",
                                        )
                                        .map(|r| {
                                            let pad_x = (r[2] - r[0]) * 0.12;
                                            let top = r[1] + (r[3] - r[1]) * 0.20;
                                            let bot = r[1] + (r[3] - r[1]) * 0.65;
                                            [r[0] + pad_x, top, r[2] - pad_x, bot]
                                        })
                                    });
                            if let Some(tr) = text_rect {
                                let px_h = crate::font::metrics::pixel_height_e0236(
                                    0.013 * ui_scale.y,
                                    super::MENU_Y_SCALE,
                                )
                                .max(11) as f32;
                                let avail_w = (tr[2] - tr[0]).max(1.0);
                                let q = crate::render::frameui::text_markup_quads_e0224_anchored(
                                    msg,
                                    px_h as u16,
                                    0,
                                    crate::font::MarkupAlign::Center,
                                    crate::render::frameui::MarkupVAlign::Middle,
                                    avail_w,
                                    [1.0; 4],
                                    tr,
                                    px_h,
                                    super::MENU_Y_SCALE,
                                    0.0,
                                    &provider,
                                );
                                dlg.quads.extend(q);
                            }
                        }
                        for (k, payload) in provider.page_payloads().into_iter().enumerate() {
                            let key = format!("atlas://frizqt/dialog-page{k}");
                            dialog_cache.insert(key.clone(), payload);
                            dlg.textures.push(key);
                            dlg.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
                        }
                    }
                    frame.append(&dlg, dialog_cache);
                }
            }
        }
        self.frame = Some(frame);
        self.visual_epoch += 1;
        self.frame_caret_visible = self.caret_visible_now();
        // 工程诊断面（缺省关）：逐 quad 明细行——dst 矩形/纹理下标/调制色
        // （消费侧对拍用，w49 台账「消费侧对拍」主刀的输入面）。
        if std::env::var_os("WAR3_DUMP_QUADS").is_some() {
            if let Some(f) = self.frame.as_ref() {
                for (i, q) in f.list.quads.iter().enumerate() {
                    println!(
                        "QUAD {i} dst=[{:.0},{:.0},{:.0},{:.0}] uv=[{:.3},{:.3},{:.3},{:.3}] tex={} color=[{:.2},{:.2},{:.2},{:.2}] fa={:.2} z={:?}",
                        q.dst[0],
                        q.dst[1],
                        q.dst[2],
                        q.dst[3],
                        q.uv[0],
                        q.uv[1],
                        q.uv[2],
                        q.uv[3],
                        q.texture,
                        q.color[0],
                        q.color[1],
                        q.color[2],
                        q.color[3],
                        q.frame_alpha,
                        q.z
                    );
                }
                for (i, t) in f.list.textures.iter().enumerate() {
                    println!(
                        "QUAD-TEX {i} {t} mode={}",
                        f.list.texture_modes.get(i).copied().unwrap_or(0)
                    );
                }
            }
        }
        println!(
            "REFRESH-FRAME epoch={} quads={} textures={}",
            self.visual_epoch,
            self.frame.as_ref().map(|f| f.list.quads.len()).unwrap_or(0),
            self.frame
                .as_ref()
                .map(|f| f.list.textures.len())
                .unwrap_or(0)
        );
    }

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

/// 编辑框主文字帧 `CEditBox+0x254` 的出字实参（屏 8/11 局域网动态文字发射站）：
/// `(行高 px, 文本容器矩形)`——LEFT←容器 LEFT 单锚（纵向以容器中线居中）、字号由调用方按
/// 屏根分支 2（屏 8）或 `FUN_6f2bcd60` `ChatroomChatEditBox`（屏 11）求解传入
/// （MENU-EV9 §A/§B），文字旗标 `0x3008`（E-0334 事实①(b)(d)／C1）。
#[cfg(feature = "fontraster")]
fn editbox_text_emit_args(
    eb: &crate::glue::widgets::EditBoxState,
    frame_px: [f32; 4],
    ui_scale: crate::fdf::layout::UiScale,
    font_height_ui: f32,
) -> (f32, [f32; 4]) {
    let px_h =
        crate::font::metrics::pixel_height_e0236(font_height_ui * ui_scale.y, super::MENU_Y_SCALE)
            as f32;
    (px_h, eb.container_rect_px_xy(frame_px, ui_scale))
}

/// 单屏重走+纹理装载（`walk_screen`→缓存补缺→TEXT 出字〔fontraster 门内〕
/// →`slot.list` 落定）。`verbose`=装配期行（TEXTURE/TEXT-EMIT）；刷新期
/// 静默。返回本轮**降级**纹理数（载荷对位账）。
#[allow(clippy::too_many_arguments)]
pub(super) fn walk_and_load(
    slot: &mut ScreenVisual,
    chain: &mut ArchiveChain,
    gamedir: &Path,
    arena: &FrameArena,
    host: LayoutRect,
    screen: u8,
    verbose: bool,
    font: Option<&super::FontFace>,
    logo: Option<&LogoSprite>,
    hover: Option<crate::fdf::cframe::FrameId>,
    pressed: Option<crate::fdf::cframe::FrameId>,
    bn_buttons_disabled: bool,
    skin_resolver: Option<&dyn crate::audio::NameResolver>,
) -> usize {
    walk_and_load_with_widgets(
        slot,
        chain,
        gamedir,
        arena,
        host,
        screen,
        verbose,
        font,
        logo,
        hover,
        pressed,
        bn_buttons_disabled,
        screen == 3,
        skin_resolver,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn walk_and_load_with_widgets(
    slot: &mut ScreenVisual,
    chain: &mut ArchiveChain,
    gamedir: &Path,
    arena: &FrameArena,
    host: LayoutRect,
    screen: u8,
    verbose: bool,
    font: Option<&super::FontFace>,
    logo: Option<&LogoSprite>,
    #[cfg_attr(not(feature = "fontraster"), allow(unused_variables))] hover: Option<
        crate::fdf::cframe::FrameId,
    >,
    #[cfg_attr(not(feature = "fontraster"), allow(unused_variables))] pressed: Option<
        crate::fdf::cframe::FrameId,
    >,
    bn_buttons_disabled: bool,
    options_ok_disabled: bool,
    skin_resolver: Option<&dyn crate::audio::NameResolver>,
    widgets: Option<&crate::render::WidgetRenderOverlay<'_>>,
) -> usize {
    let tree = &slot.tree;
    let root = slot.root;
    let ui_scale = ui_scale_xy_of(&host);
    // 禁用控件帧集（背板四态换绑面〔E-0209②〕+文字灰化面〔E-0275⑤ 非激活支〕的输入）：
    // - 屏 2 BN 门（E-0166×E-0296）：`BattleNetButton`/`RealmButton`；
    // - 屏 3 Options 初始 `OKButton` 门（E-0167：`COptionsMenu::slot55` `0x6f290b48` 对 `+0x29c`
    //   调 `vt+0x10c(0)` 禁用；`slot3 case 0/1/2` `0x6f2969a4/c0/dc` 前缀调 `vt+0x10c(1)` 启用）。
    let disabled_frames: Vec<crate::fdf::cframe::FrameId> = if screen == 2 && bn_buttons_disabled {
        ["BattleNetButton", "RealmButton"]
            .iter()
            .filter_map(|n| arena.find_child(n))
            .collect()
    } else if screen == 3 && options_ok_disabled {
        arena.find_child("OKButton").into_iter().collect()
    } else {
        Vec::new()
    };
    let mut list = {
        let lookup = |key: &str| skin_resolver.and_then(|r| r.resolve(key));
        let skin_cb: Option<&dyn Fn(&str) -> Option<String>> = skin_resolver.map(|_| &lookup as _);
        crate::render::walk_screen_with_widgets_xy(
            arena,
            tree,
            root,
            host,
            ui_scale,
            |n| backdrop_background(n).map(str::to_owned),
            &disabled_frames,
            skin_cb,
            widgets,
        )
    };
    if verbose && !disabled_frames.is_empty() {
        println!(
            "BN-DISABLED-VIS frames={} (E-0209② 四态背板禁用面换绑+E-0275⑤ 文字灰化)",
            disabled_frames.len()
        );
    }
    // Logo 精灵 quad（E-0124 L12 SPRITE "WarCraftIIILogo"——MainMenu 屏；声明序
    // 首子 ⇒ quad 序最前〔painter 序〕）。落位＝E-0297 增补注记六「Logo 落屏
    // 落码契约」（第 73 轮消费）：帧无 Width/Height ⇒ 尺寸＝内容包围盒（事实㉕）；
    // 原点＝本帧布局矩形左下角 (c1, c0)，模型点 p → 像素 (c1+p.x·s_x, 距顶
    // H_px−(c0+p.y·s_y))（事实㉖／契约 5·7；分轴与 3D 角层 ortho(0,0.8,0,0.6) 同源）；
    // 矩形只定原点，不作视口、不作裁剪（契约 4·8）。uv=[0,0,1,1]＝模型 UVAS 0 四角
    // （v=0 在模型上沿）。静态 Stand＝层 alpha 轨 Stand 段恒 1（Birth 淡入属序列时间面沿留）。
    // 显隐：构造缺省可见，仅 `-loadfile` 启动时槽55 隐藏（E-0297 事实㉙）。纹理载荷经下方
    // load_cache_misses 统一 BLP 装载。
    if screen == 2 {
        if let Some(logo) = logo {
            let frame_rect = arena.find_child("WarCraftIIILogo").and_then(|fid| {
                crate::render::layout_px_rect_with_content_xy(
                    arena,
                    tree,
                    root,
                    host,
                    ui_scale,
                    fid,
                    [
                        Some(logo.bounds.1[0] - logo.bounds.0[0]),
                        Some(logo.bounds.1[1] - logo.bounds.0[1]),
                    ],
                )
            });
            // 像素矩形 [左, 上, 右, 下]（顶行在上）：下沿＝布局矩形左下角所在行。
            let dst = frame_rect.map(|r| {
                let (left, bottom) = (r[0], r[3]);
                [
                    left + logo.bounds.0[0] * ui_scale.x,
                    bottom - logo.bounds.1[1] * ui_scale.y,
                    left + logo.bounds.1[0] * ui_scale.x,
                    bottom - logo.bounds.0[1] * ui_scale.y,
                ]
            });
            match dst {
                Some(dst) if dst[2] > dst[0] && dst[3] > dst[1] => {
                    let texture = match list.textures.iter().position(|p| *p == logo.texture_path) {
                        Some(i) => i as u32,
                        None => {
                            list.textures.push(logo.texture_path.clone());
                            list.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
                            (list.textures.len() - 1) as u32
                        }
                    };
                    list.quads.insert(
                        0,
                        crate::render::DrawQuad {
                            dst,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            uv_corners: None,
                            texture,
                            color: [1.0; 4],
                            frame_alpha: 1.0,
                            z: None,
                        },
                    );
                    if verbose {
                        let f = frame_rect.unwrap_or([0.0; 4]);
                        println!(
                            "LOGO-EMIT screen={screen} frame-rect=[{:.0},{:.0},{:.0},{:.0}] dst=[{:.0},{:.0},{:.0},{:.0}] texture={} seq={} (E-0297 契约：内容定尺寸·原点=帧矩形左下角·静态 Stand=层 alpha 恒 1)",
                            f[0],
                            f[1],
                            f[2],
                            f[3],
                            dst[0],
                            dst[1],
                            dst[2],
                            dst[3],
                            logo.texture_path,
                            logo.sequences.len()
                        );
                    }
                }
                _ => {
                    if verbose {
                        println!(
                            "LOGO-EMIT-SKIP reason=frame-rect-unsolved-or-no-positive-area frame-rect={frame_rect:?} dst={dst:?} (E-0297 事实㉓：布局矩形未求值或无正面积 ⇒ +0x108=0 不绘制)"
                        );
                    }
                }
            }
        }
    }
    let degraded = load_cache_misses(&mut slot.payload_cache, &list.textures, chain, gamedir);
    if verbose {
        for path in &list.textures {
            if slot
                .payload_cache
                .get(path)
                .is_some_and(|(_, _, p)| p.len() == 4)
            {
                println!("TEXTURE-DEGRADED path={path} fallback=1x1-transparent");
            }
        }
    }
    slot.list = list;
    // TEXT 帧出字（fontraster 门内——E-0224②③ 消费接线；门关=装配期
    // TEXT-EMIT-SKIPPED 结构化行，刷新期静默）。图集页=列表尾附直扩
    // （page_base=基础纹理数；quads 携绝对下标——原版发射 pattern 同形；
    // 载荷进缓存供刷新对位）。
    #[cfg(feature = "fontraster")]
    if let Some(f) = font {
        let page_base = slot.list.textures.len() as u32;
        // 五档 face 挂载（MENU-EV10 契约①/MENU-EV11 契约①——控件叠层携出的
        // `editbox_font_path` 可落任一档，屏 11 ChatEditBox 叠层出字站）。
        let provider = with_all_chat_faces(
            crate::render::AtlasGlyphProvider::new(f.cache, f.atlas, page_base)
                .with_font_file(f.file),
            f,
        );
        // 运行期文本覆写（第 106 轮 ①：控件叠层携 `SetText` 回写面——下拉框标题等）。
        let emit = crate::render::emit_screen_text_quads_with_state_xy(
            arena,
            tree,
            root,
            host,
            ui_scale,
            super::MENU_Y_SCALE,
            &provider,
            hover,
            pressed,
            &[],
            widgets.map(|w| &w.runtime_text),
        );
        let glyph_quads = emit.quads.len();
        slot.list.quads.extend(emit.quads);
        // `CEditBox` 光标帧 `+0x258`（`'|'` 字形，E-0315 C5 光标面收口）：控件叠层携出字描述
        // 时在屏文字之后出字；局域网动态文字（含编辑框主文字 `+0x254`）在其后发射＝主文字
        // 画在光标之上（容器子链头插序：`0x254` 先建后画）。C10（2026-12-06
        // M-TEXT-3）：光标随滚动平移——位移自正文承载解析（同一承载同一测宽源，
        // E-0334 增补 A 节⑤）。屏 8/11 局域网读 `editbox_scroll` 携出面（直发站
        // 同一承载），屏 3 回读 `editbox_text` 自带承载；缺席＝位移 0。
        // 编辑框出字面（R129 用户报障修复；MENU-EV9 §A/§B/§C 勘误一二实证）：
        // 屏 11 `GameChatroom ChatEditBox` 经 `editbox_font_path` 走 `FUN_6f2a1f40`
        // 解析路径路由（MENU-EV10 契约①五档：0→dfst/1→dffn_b31/2→frizqt/
        // 3→tt5500m_/4→DFHeiMd；越界/miss 回退解析原始名→dfst）；其余编辑框走
        // `editbox_face_view`（`StandardFrameTemplate` 屏根分支 2 / 槽 0 覆写均落
        // dfst；缺席退主 face）。
        let editbox_face = match widgets.and_then(|w| w.editbox_font_path.as_deref()) {
            Some(path) => provider.face_view_for_font_path(path),
            None => provider.editbox_face_view(),
        };
        let editbox_scroll_shift_px = widgets
            .and_then(|w| {
                w.editbox_scroll
                    .as_ref()
                    .or_else(|| w.editbox_text.as_ref())
            })
            .and_then(|txt| {
                crate::render::frameui::editbox::resolve_editbox_scroll_shift_px_xy(
                    txt,
                    ui_scale,
                    super::MENU_Y_SCALE,
                    &editbox_face,
                )
            })
            .unwrap_or(0.0);
        if let Some(caret) = widgets.and_then(|w| w.editbox_caret.as_ref()) {
            let caret_quads = crate::render::frameui::editbox::editbox_caret_quads_scrolled_xy(
                caret,
                editbox_scroll_shift_px,
                ui_scale,
                super::MENU_Y_SCALE,
                &editbox_face,
            );
            slot.list.quads.extend(caret_quads);
        }
        // `CEditBox` 主文字帧 `+0x254`（E-0334 C1/C4：屏 3 `GamePortEditBox` 正文，
        // 2026-12-05 M-TEXT-2；画在光标之后＝主文字压光标——容器子链头插序同屏
        // 8/11 局域网动态文字站）。旗标 0x3008、JustH Left、单行等价 Middle
        // （`editbox_main_text_quads` 注记）。C10：滚动在场＝水平滚动＋容器裁切。
        if let Some(txt) = widgets.and_then(|w| w.editbox_text.as_ref()) {
            let txt_quads = crate::render::frameui::editbox_main_text_quads_xy(
                txt,
                ui_scale,
                super::MENU_Y_SCALE,
                &editbox_face,
            );
            slot.list.quads.extend(txt_quads);
        }
        // 展开态 `CMenu` 逐项文字（E-0334 事实④ P-A：`CListBoxItem` 项帧即文字帧
        // ——`JustH LEFT`/`JustV MIDDLE`、rest 白、悬停项＝`+0x1f8` 高亮通道
        // （P-C）、字号＝`+0x208`（`ResolutionMenu` 恒覆写，E-0337 事实①）。
        // 置顶层：编辑框主文字之后发射＝压一切屏内文字。face_view CJK 接管门
        // 同标题（菜单字体名 `MasterFont` 非可装载文件）。
        if let Some(popup) = widgets.and_then(|w| w.open_popup.as_ref()) {
            let item_quads = crate::render::frameui::popup_items::popup_item_text_quads_xy(
                popup,
                ui_scale,
                super::MENU_Y_SCALE,
                &provider.face_view(true),
            );
            slot.list.quads.extend(item_quads);
        }
        // 版本串帧（E-0166④ ＋ MENU-EV9 §C.3/§C.4 契约 MF-3：代码建 CTextFrame@MainMenu+0x24c，
        // 宿主 `FUN_6f2be270@0x6f2be4e0`，类III 裸建帧零 SetFont，FIXEDSIZE/JustH=RIGHT；
        // 显示门 DAT_6fbe55a8≠0=TFT 同 Logo=true 承载；文本="1.27.0.52240"
        // 〔%d.%d.%d.%d 1/0x1b/0/0xcc10——日期时间戳为压栈死参〕；锚=
        // FUN_6f0bd8a0(8,屏基,8,-0.0082,0,1)=九宫槽 8 BOTTOMRIGHT↔BOTTOMRIGHT；
        // 对齐 FUN_6f0a9fc0(2)=+0x220 右；父=`MainMenuFrame INHERITS StandardFrameTemplate` ⇒
        // 走屏根分支 2：`MasterFont→Fonts\dfst-m3u.ttf` 句柄量化回算高（Y=600→15px `0x3c75c290`、
        // Y=768→19px `0x3c733334`），不再走旧 FRIZQT 主面；色=ctor 缺省白）。
        if screen == 2 {
            let x_right = host.c[3] - 0.0082 * ui_scale.x;
            let viewport_y = host.c[2] - host.c[0];
            let ver_route = crate::font::screen_root_chain::route_unnamed_code_frame(
                crate::font::screen_root_chain::screen_inherits_standard_frame_template(screen),
                None,
                viewport_y,
            );
            let px_h = crate::font::metrics::pixel_height_e0236(
                ver_route.height_ui() * ui_scale.y,
                super::MENU_Y_SCALE,
            ) as f32;
            let ver_w = (0.25 * ui_scale.x).max(200.0);
            let rect = [x_right - ver_w, host.c[2] - px_h, x_right, host.c[2]];
            let quads = crate::render::frameui::text_markup_quads_e0224_anchored(
                "1.27.0.52240",
                px_h as u16,
                0,
                crate::font::MarkupAlign::Right,
                crate::render::frameui::MarkupVAlign::Top,
                ver_w,
                [1.0; 4],
                rect,
                px_h,
                super::MENU_Y_SCALE,
                0.0,
                &provider.unnamed_code_frame_face_view(),
            );
            let vq = quads.len();
            if verbose {
                println!(
                    "VERSION-EMIT screen={screen} text=1.27.0.52240 quads={vq} right={x_right:.1} px_h={px_h} (E-0166④ 代码建帧+0x24c；DAT_6fbe55a8 门=TFT)"
                );
            }
            slot.list.quads.extend(quads);
        }
        // 版本串可能向图集追加新字形；所有字形出图后才拍取本屏快照。
        for (k, payload) in provider.page_payloads().into_iter().enumerate() {
            let key = format!("atlas://frizqt/page{k}");
            slot.payload_cache.insert(key.clone(), payload);
            slot.list.textures.push(key);
            slot.list.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
        }
        if verbose {
            println!(
                "TEXT-EMIT screen={screen} frames={} skipped={} glyph-quads={} atlas-pages={} placements={} font-named={} font-fallback={} font-unverified={} font-hooked={} hover-hilite={} hilite-declared={}",
                emit.frames_emitted,
                emit.frames_skipped,
                glyph_quads,
                provider.page_count(),
                provider.placements(),
                emit.frames_named_font,
                emit.frames_fallback_font,
                emit.frames_font_unverified,
                emit.frames_font_hooked,
                emit.frames_hover_hilite,
                emit.frames_hilite_declared,
            );
        }
    }
    #[cfg(not(feature = "fontraster"))]
    {
        let _ = font;
        if verbose {
            println!(
                "TEXT-EMIT-SKIPPED screen={screen} reason=fontraster-feature-off (结构化降级，不静默)"
            );
        }
    }
    degraded
}

/// `walk_screen` 门面（闭包=BackdropBackground 解析＋`DecorateFileNames` 皮肤键展开，
/// menu_preview/game_client 同源）。
#[allow(dead_code)]
pub(super) fn walk_screen_pub(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    scale: f32,
    skin_resolver: Option<&dyn crate::audio::NameResolver>,
) -> DrawList {
    walk_screen_with_state_pub(arena, tree, root, host, scale, &[], skin_resolver)
}

/// [`walk_screen_pub`] 带控件禁用态＋皮肤键解析（E-0209② 四态背板＋E-0306 事实㉔ `DecorateFileNames`）。
pub(super) fn walk_screen_with_state_pub(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    scale: f32,
    disabled: &[FrameId],
    skin_resolver: Option<&dyn crate::audio::NameResolver>,
) -> DrawList {
    let lookup = |key: &str| skin_resolver.and_then(|r| r.resolve(key));
    let skin_cb: Option<&dyn Fn(&str) -> Option<String>> = skin_resolver.map(|_| &lookup as _);
    crate::render::frameui::walk_screen_with_state_and_skin(
        arena,
        tree,
        root,
        host,
        scale,
        |n| backdrop_background(n).map(str::to_owned),
        disabled,
        skin_cb,
    )
}

/// 纹理缓存补缺（缺失路径→链读+BLP 解码→mip0 载荷；失败=1×1 透明降级
/// +`TEXTURE-LOADING-MISS` 结构化行）。已缓存路径跳过（图集页由 TEXT 面
/// 直写，不在本面）。返回降级计数。
pub(super) fn load_cache_misses(
    cache: &mut HashMap<String, (u32, u32, Vec<u8>)>,
    textures: &[String],
    chain: &mut ArchiveChain,
    gamedir: &Path,
) -> usize {
    let mut degraded = 0usize;
    for path in textures {
        if cache.contains_key(path) || path.starts_with("atlas://") {
            continue;
        }
        if path == crate::render::SOLID_WHITE_TEX_KEY {
            cache.insert(path.clone(), (1, 1, vec![255, 255, 255, 255]));
            continue;
        }
        let mut fail = |why: String| {
            println!("TEXTURE-LOADING-MISS path={path} reason={why} fallback=1x1-transparent");
            cache.insert(path.clone(), (1, 1, vec![0, 0, 0, 0]));
            degraded += 1;
        };
        let raw = match chain_read(chain, gamedir, path) {
            Ok(d) => d,
            Err(e) => {
                fail(format!("chain-read: {e}"));
                continue;
            }
        };
        let surface = match crate::assetflow::decode_blp_bytes(&raw, 0) {
            Ok(s) => s,
            Err(e) => {
                fail(format!("decode: {e:?}"));
                continue;
            }
        };
        match crate::render::rgba8_payload(&surface.pixels, 0) {
            Ok(p) => {
                cache.insert(path.clone(), (surface.width, surface.height, p));
            }
            Err(e) => fail(format!("payload: {e:?}")),
        }
    }
    degraded
}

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

// ---------------------------------------------------------------------------
// 单元测（runtime 纯函数面 + 语料门集成面；自 game_client/menu.rs 随迁+扩）
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_scale_is_host_width_over_point_eight() {
        // E-0235 定标面勘误②：0.8 FDF 单位=宿主满宽 ⇒ 800/0.8=1000。
        assert!((UI_SCALE - 1000.0).abs() < f32::EPSILON);
    }

    #[test]
    fn frame_composition_keeps_active_atlas_and_remaps_dialog_textures() {
        let atlas = "atlas://frizqt/page0";
        let art = "button.blp";
        let stale = (1, 1, vec![255, 255, 255, 0]);
        let active = (1, 1, vec![255, 255, 255, 128]);
        let backdrop = (1, 1, vec![0, 0, 0, 255]);
        let quad = |texture| crate::render::frameui::DrawQuad {
            dst: [0.0; 4],
            uv: [0.0; 4],
            uv_corners: None,
            texture,
            color: [1.0; 4],
            frame_alpha: 1.0,
            z: None,
        };
        let screen = DrawList {
            textures: vec![atlas.into()],
            quads: vec![quad(0)],
            ..Default::default()
        };
        let dialog = DrawList {
            textures: vec![art.into(), atlas.into()],
            texture_flags: vec![0x19, UI_TEXTURE_FLAGS_BASE],
            quads: vec![quad(0), quad(1)],
            ..Default::default()
        };
        let mut frame = FrameVisual::default();
        frame.append(&screen, &HashMap::from([(atlas.into(), active.clone())]));
        frame.append(
            &dialog,
            &HashMap::from([(art.into(), backdrop.clone()), (atlas.into(), stale)]),
        );
        assert_eq!(frame.list.textures, [atlas, art]);
        assert_eq!(frame.list.texture_flags, [UI_TEXTURE_FLAGS_BASE, 0x19]);
        assert_eq!(frame.list.texture_modes, [2, 0]);
        assert_eq!(frame.payloads, [active, backdrop]);
        assert_eq!(
            frame
                .list
                .quads
                .iter()
                .map(|q| q.texture)
                .collect::<Vec<_>>(),
            [0, 1, 0],
        );
    }

    /// LMCREATE-W K5：合成纯色载体 [`crate::render::SOLID_WHITE_TEX_KEY`] 的逐纹理档＝
    /// [`crate::render::frameui::SOLID_FILL_BLEND_MODE`]（载体所承载的是 ARGB 半透色
    /// 〔E-0317④ `0x990000ff`／E-0315⑤ `0xaa000000`〕，半透明度在顶点色上——载荷不透明位
    /// 不表达其混合语义）；不透明载荷→0、含 α 载荷→2 的既有承载不变；同一载体二次并入
    /// 沿用首见档（不重复入表）。
    #[test]
    fn frame_composition_solid_fill_carrier_uses_fill_blend_mode() {
        let quad = |texture| crate::render::frameui::DrawQuad {
            dst: [0.0; 4],
            uv: [0.0; 4],
            uv_corners: None,
            texture,
            color: [0.0, 0.0, 1.0, 0.6],
            frame_alpha: 1.0,
            z: None,
        };
        let solid = crate::render::SOLID_WHITE_TEX_KEY;
        let fill_mode = crate::render::frameui::SOLID_FILL_BLEND_MODE;
        // 哨兵不占用原版 AlphaMode 枚举域（E-0085②/E-0100⑤：0..5）。
        assert!(fill_mode > 5);
        let list = DrawList {
            textures: vec![solid.into(), "art.blp".into(), "alpha.blp".into()],
            quads: vec![quad(0), quad(1), quad(2)],
            ..Default::default()
        };
        let cache = HashMap::from([
            (solid.to_string(), (1, 1, vec![255, 255, 255, 255])),
            ("art.blp".to_string(), (1, 1, vec![0, 0, 0, 255])),
            ("alpha.blp".to_string(), (1, 1, vec![255, 255, 255, 128])),
        ]);
        let mut frame = FrameVisual::default();
        frame.append(&list, &cache);
        assert_eq!(frame.list.textures, [solid, "art.blp", "alpha.blp"]);
        assert_eq!(frame.list.texture_modes, [fill_mode, 0, 2]);

        let again = DrawList {
            textures: vec![solid.into()],
            quads: vec![quad(0)],
            ..Default::default()
        };
        frame.append(&again, &cache);
        assert_eq!(frame.list.textures.len(), 3, "载体不重复入表");
        assert_eq!(frame.list.texture_modes, [fill_mode, 0, 2]);
        assert_eq!(
            frame
                .list
                .quads
                .iter()
                .map(|q| q.texture)
                .collect::<Vec<_>>(),
            [0, 1, 2, 0]
        );
    }
    // ── 屏 4 ProfilePanel 石台/编辑框背板（2026-12-08 SP4-LEFTPANEL-W 消费刀）──
    // E-0315 C1 求解器面消费验收：refresh 帧走查带自适应叠层后 StandardTitleTextTemplate
    // 族锚链可解——War3xLocal.mpq SinglePlayerMenu.fdf ProfilePanel 三枚
    // StandardMenuSmallButtonBaseBackdrop（BackdropBackground=GlueScreen-Button1-SmallBorder.blp，
    // Add/Delete/Select；BackdropMirrored 沿守）与编辑框 StandardEditBoxBackdrop
    // （bnet-inputbox-back）quad 在列。几何期待=屏 4 布局真测动态求取（不自抄坐标）。
    const SP4_TEST_CORPUS: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/WarcraftIIIFrozenThrone"
    );

    fn sp4_rect_near(a: [f32; 4], b: [f32; 4]) -> bool {
        (0..4).all(|i| (a[i] - b[i]).abs() <= 1.0)
    }

    #[test]
    fn sp4_profile_panel_backdrops_walk_with_adaptive_overlay() {
        if !std::path::Path::new(SP4_TEST_CORPUS)
            .join("War3.mpq")
            .is_file()
        {
            println!("SKIP sp4_profile_panel: corpus missing");
            return;
        }
        let cfg = crate::menuflow::MenuConfig {
            datadir: Some(SP4_TEST_CORPUS.to_string()),
            prefs_store: crate::menuflow::PrefsStoreKind::Memory,
            boot_screen: Some(2),
            ..Default::default()
        };
        let mut m = crate::menuflow::assemble::assemble(&cfg).expect("assemble");
        assert_eq!(m.rt.mgr.current, Some(2));
        // 屏 2 点 SinglePlayerButton 走真实入场（delayed-main-0x250 延迟切换经泵）。
        let slot2 = m.slots[2].as_ref().expect("screen 2 slot");
        let rects2 = crate::render::frameui::layout_px_rects(
            &m.rt.mgr.arena,
            &slot2.tree,
            slot2.root,
            m.host,
            1000.0,
        );
        let (cx, cy) = rects2
            .iter()
            .rev()
            .find(|(fid, _)| {
                m.rt.mgr.arena.body(*fid).fdf_name.as_deref() == Some("SinglePlayerButton")
            })
            .map(|(_, r)| (((r[0] + r[2]) * 0.5) as i32, ((r[1] + r[3]) * 0.5) as i32))
            .expect("SinglePlayerButton rect");
        crate::menuflow::mouse::feed_button(
            &mut m,
            crate::game_input::source::InputOrigin::Host,
            1,
            true,
            cx,
            cy,
        );
        crate::menuflow::mouse::feed_button(
            &mut m,
            crate::game_input::source::InputOrigin::Host,
            1,
            false,
            cx,
            cy,
        );
        for step in 0..80u32 {
            if m.rt.mgr.current == Some(4) {
                break;
            }
            m.pump_case_timers(0.25 * (step as f64 + 1.0));
        }
        assert_eq!(m.rt.mgr.current, Some(4), "should enter screen 4");
        m.refresh();
        let slot = m.slots[4].as_ref().expect("screen 4 slot");

        // 动态布局真测（同一求解器面）取四件承载矩形。
        let wrects = crate::render::frameui::layout_px_rects_with_widgets(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            m.host,
            1000.0,
            &crate::render::frameui::WidgetRenderOverlay {
                enable_adaptive_text: true,
                ..Default::default()
            },
        );
        let rect_of = |name: &str| {
            wrects
                .iter()
                .rev()
                .find(|(fid, _)| m.rt.mgr.arena.body(*fid).fdf_name.as_deref() == Some(name))
                .map(|(_, r)| *r)
        };
        let del = rect_of("DeleteProfileBackdrop").expect("DeleteProfileBackdrop rect");
        let add = rect_of("AddProfileBackdrop").expect("AddProfileBackdrop rect");
        let sel = rect_of("SelectProfileBackdrop").expect("SelectProfileBackdrop rect");
        let edit = rect_of("NewProfileEditBox").expect("NewProfileEditBox rect");

        // 石台背景 quad＝dst 对位（模板无 Insets ⇒ 背景片=帧全矩形）＋贴图=SmallBorder。
        let small = "UI\\Widgets\\Glues\\GlueScreen-Button1-SmallBorder.blp";
        let small_idx = slot
            .list
            .textures
            .iter()
            .position(|t| t == small)
            .expect("SmallBorder texture in list") as u32;
        for (name, rect) in [
            ("DeleteProfileBackdrop", del),
            ("AddProfileBackdrop", add),
            ("SelectProfileBackdrop", sel),
        ] {
            assert!(
                slot.list
                    .quads
                    .iter()
                    .any(|q| { q.texture == small_idx && sp4_rect_near(q.dst, rect) }),
                "{name} 石台背景 quad 缺失（dst 期待 {rect:?}）；textures={:?}",
                slot.list.textures
            );
        }
        // 编辑框背板 quad＝bnet-inputbox-back 且与编辑框矩形相交。
        let input = "UI\\Widgets\\BattleNet\\bnet-inputbox-back.blp";
        let input_idx = slot
            .list
            .textures
            .iter()
            .position(|t| t == input)
            .expect("bnet-inputbox-back texture in list") as u32;
        assert!(
            slot.list.quads.iter().any(|q| {
                q.texture == input_idx
                    && q.dst[0] < edit[2]
                    && q.dst[2] > edit[0]
                    && q.dst[1] < edit[3]
                    && q.dst[3] > edit[1]
            }),
            "编辑框背板 quad 缺失（编辑框矩形 {edit:?}）"
        );
    }

    // ── 屏 4 档案板交互（2026-12-08 R127 PROFILE-BOARD-W 消费刀）──
    // 契约：E-0122 事实④／E-0273 事实⑤（Add `FUN_6f2c7060`、Delete `FUN_6f2cdf80` 两体
    // 逐支）＋E-0166 事实②（槽 55 编辑框初始化三站＋`SetMaxChars(0xf)`＋`SetText("")`）＋
    // E-0315 事实⑤（`CEditBox` 槽 20/21 字符与编辑键）＋E-0334 事实②（`+0x254` 字号 0.015）。
    // 驱动一律真实点击（`mouse::feed_button` 按下→抬起），不直调体函数。

    fn sp4_corpus_ready() -> bool {
        std::path::Path::new(SP4_TEST_CORPUS)
            .join("War3.mpq")
            .is_file()
    }

    fn sp4_assemble_boot2() -> MenuRuntime {
        let cfg = crate::menuflow::MenuConfig {
            datadir: Some(SP4_TEST_CORPUS.to_string()),
            prefs_store: crate::menuflow::PrefsStoreKind::Memory,
            boot_screen: Some(2),
            ..Default::default()
        };
        crate::menuflow::assemble::assemble(&cfg).expect("assemble")
    }

    /// 屏 2 点 `SinglePlayerButton` 走真实入场（延迟切换经泵）。
    fn sp4_enter(m: &mut MenuRuntime) {
        let slot2 = m.slots[2].as_ref().expect("screen 2 slot");
        let rects2 = crate::render::frameui::layout_px_rects(
            &m.rt.mgr.arena,
            &slot2.tree,
            slot2.root,
            m.host,
            1000.0,
        );
        let (cx, cy) = rects2
            .iter()
            .rev()
            .find(|(fid, _)| {
                m.rt.mgr.arena.body(*fid).fdf_name.as_deref() == Some("SinglePlayerButton")
            })
            .map(|(_, r)| (((r[0] + r[2]) * 0.5) as i32, ((r[1] + r[3]) * 0.5) as i32))
            .expect("SinglePlayerButton rect");
        sp4_click(m, cx as f32, cy as f32);
        for step in 0..80u32 {
            if m.rt.mgr.current == Some(4) {
                break;
            }
            m.pump_case_timers(0.25 * (step as f64 + 1.0));
        }
        assert_eq!(m.rt.mgr.current, Some(4), "should enter screen 4");
        m.refresh();
    }

    fn sp4_click(m: &mut MenuRuntime, x: f32, y: f32) {
        crate::menuflow::mouse::feed_button(
            m,
            crate::game_input::source::InputOrigin::Host,
            1,
            true,
            x as i32,
            y as i32,
        );
        crate::menuflow::mouse::feed_button(
            m,
            crate::game_input::source::InputOrigin::Host,
            1,
            false,
            x as i32,
            y as i32,
        );
    }

    /// 屏 4 布局矩形（自适应文字叠层＝refresh／命中测试同一求解面）。
    fn sp4_rects(m: &MenuRuntime) -> Vec<(crate::fdf::cframe::FrameId, [f32; 4])> {
        let slot = m.slots[4].as_ref().expect("screen 4 slot");
        #[cfg(feature = "fontraster")]
        let ov = crate::render::WidgetRenderOverlay::adaptive(
            m.text_measurer.as_ref().map(|mm| mm.handle().0),
        );
        #[cfg(not(feature = "fontraster"))]
        let ov = crate::render::WidgetRenderOverlay::adaptive(None);
        crate::render::frameui::layout_px_rects_with_widgets(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            m.host,
            m.ui_scale(),
            &ov,
        )
    }

    fn sp4_rect(m: &MenuRuntime, name: &str) -> Option<[f32; 4]> {
        sp4_rects(m)
            .iter()
            .rev()
            .find(|(fid, _)| m.rt.mgr.arena.body(*fid).fdf_name.as_deref() == Some(name))
            .map(|(_, r)| *r)
    }

    /// 点帧中心（帧缺席＝`false`）。
    fn sp4_click_frame(m: &mut MenuRuntime, name: &str) -> bool {
        let Some(r) = sp4_rect(m, name) else {
            return false;
        };
        let (cx, cy) = ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
        sp4_click(m, cx, cy);
        true
    }

    fn sp4_text(m: &MenuRuntime) -> String {
        m.sp_profile
            .as_ref()
            .map(|pb| pb.edit.text.clone())
            .unwrap_or_default()
    }

    #[test]
    fn sp4_profile_board_editbox_add_delete_and_screen_guard() {
        if !sp4_corpus_ready() {
            println!("SKIP sp4_profile_board: corpus missing");
            return;
        }
        use crate::glue::cases::{PROFILE_ADD_POPUP, PROFILE_DELETE_POPUP};
        use crate::glue::evtrt::ActionEvent;
        use crate::menuflow::sp_profile::ProfileBoardOutcome;

        let mut m = sp4_assemble_boot2();
        assert_eq!(m.rt.mgr.current, Some(2));

        // ① 屏号守卫：非屏 4 的字符/编辑键零消费，两体不落档。
        assert!(!m.feed_profile_char('A'), "非屏 4 字符零消费");
        assert!(!m.feed_profile_key(0x202), "非屏 4 编辑键零消费");
        let pb = m.sp_profile.as_ref().expect("sp_profile assembled");
        assert!(pb.last_outcome.is_none(), "屏号守卫：未进入屏 4 不派发");
        assert_eq!(pb.edit.text, "", "屏 2 期间编辑框零写入");

        sp4_enter(&mut m);

        // ② 槽 55 初始化（E-0166 事实② 原始汇编三站）：15 字上限／空串／未聚焦。
        {
            let pb = m.sp_profile.as_ref().expect("sp_profile");
            assert_eq!(pb.edit.max_chars, 0xf, "FUN_6f0b05f0(0xf)");
            assert_eq!(pb.edit.text, "", "FUN_6f0b0450(&DAT_6f950d90,1)");
            assert_eq!(pb.edit.cursor, 0);
            assert!(!pb.edit.focused, "初始无焦点（未决⑦）");
            assert_eq!(pb.field_204, 0, "[editbox+0x204]=0 写站");
            assert_eq!(pb.edit.border_size, 0.009, "EditBorderSize 0.009");
            assert_eq!(pb.edit.text_height, 0.015, "NewProfileEditBoxText 0.015");
            assert_eq!(pb.add_button_enable_write, None, "尚未写使能实参");
        }

        // ③ 真实点击编辑框中心 → 获焦＋光标帧显（E-0315 事实⑤ 焦点面）。
        assert!(sp4_click_frame(&mut m, "NewProfileEditBox"), "编辑框帧在场");
        {
            let pb = m.sp_profile.as_ref().unwrap();
            assert!(pb.edit.focused, "框内按下＝获焦");
            assert!(pb.edit.caret_visible, "聚焦即光标帧显");
        }

        // ④ 文本输入与 15 字节上限（槽 20 `len+utf8<=max_chars` 字节门）。
        for ch in "Hero".chars() {
            assert!(m.feed_profile_char(ch), "{ch} 应被接收");
        }
        assert_eq!(sp4_text(&m), "Hero");
        for _ in 0..11 {
            assert!(m.feed_profile_char('x'), "补到 15 字节");
        }
        assert_eq!(sp4_text(&m).len(), 0xf);
        assert!(!m.feed_profile_char('y'), "第 16 字节拒收");
        assert_eq!(sp4_text(&m).len(), 0xf, "拒收不改变正文");
        for _ in 0..11 {
            assert!(m.feed_profile_key(0x202), "退格（槽 21 0x202）");
        }
        assert_eq!(sp4_text(&m), "Hero", "回到 4 字节新名");

        // ⑤ Add：新名 → 建档支（`FUN_6f209e60`→`FUN_6f229930(name,0)`→
        // `FUN_6f2de470`→`(+0x10c)(0)`→批站→`FUN_6f2ec6b0(1,1)`）。落盘基目录
        // 覆写临时目录（testdata 只读；`FUN_6f153f60` 推导链沿留＝显式字段）。
        let temp_root = std::env::temp_dir().join(format!("war3-sp4rt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_root);
        // Save\ 预建（引擎环境不变量＝存档目录恒在；FUN_6f20a6b0 体沿留＝
        // 单层建目录）。
        std::fs::create_dir_all(temp_root.join("Save")).expect("temp Save root");
        let temp_root_str = format!("{}\\", temp_root.display());
        m.sp_profile.as_mut().unwrap().install_root = Some(temp_root_str.clone());
        m.sp_profile.as_mut().unwrap().store.rows = [crate::glue::profile_store::ProfileRow {
            name: "Other".to_string(),
            full_path: String::new(),
            dir_path: String::new(),
        }]
        .into();
        assert!(sp4_click_frame(&mut m, "AddProfileButton"), "Add 钮帧在场");
        {
            let pb = m.sp_profile.as_ref().unwrap();
            assert_eq!(
                pb.last_outcome,
                Some(ProfileBoardOutcome::AddAccepted {
                    name: "Hero".to_string(),
                    button_enable_write: 0,
                    mode_notify: (1, 1),
                }),
                "Add case 7 建档支实参"
            );
            assert_eq!(pb.last_mode_notify, Some((1, 1)));
            assert_eq!(
                pb.add_button_enable_write,
                Some(0),
                "`vt+0x10c(0)` 实参原样承载（0 的语义未证，未决⑥）"
            );
            // 建档支产物：journal＝Profile1 落盘成功；选当前＋行生成＋批站实参
            // （SP4ROWS-EV 事实⑧⑪⑬；期望值自证据链序非实现输出）。
            match pb.last_add_disk.as_ref().expect("disk journal") {
                crate::glue::profile_store::AddDiskJournal::Created { dir_name, write_ok } => {
                    assert_eq!(dir_name, "Profile1", "首个空位（1..=99999）");
                    assert!(write_ok);
                }
                other => panic!("unexpected disk journal {other:?}"),
            }
            assert_eq!(
                pb.store.current_row().map(|r| r.name.as_str()),
                Some("Hero"),
                "FUN_6f229930(name,0) 选当前"
            );
            assert_eq!(
                pb.rows,
                ["Other".to_string(), "Hero".to_string()],
                "FUN_6f2de470 行生成（追加在册行尾）"
            );
            assert_eq!(pb.profile_name_text, "Hero");
            assert_eq!(pb.selected, Some(1));
            assert_eq!(pb.last_batch_focus_arg, Some(1), "批站实参＝行数>0");
            assert!(
                temp_root.join("Save\\Profile1\\Campaigns.w3p").is_file(),
                "w3p 落盘于临时根"
            );
        }
        // 事件面：case 7 经槽 55 事件表真实分派（`0x40090064` → Dispatched）。
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::Dispatched {
                    screen: 4,
                    case: 0x07
                }
            )),
            "Add 点击应分派出 case 7"
        );

        // ⑥ Add：已存在名 → 体全落空（无弹窗、无建档、无通知）。
        {
            let pb = m.sp_profile.as_mut().unwrap();
            pb.store.append_row(crate::glue::profile_store::ProfileRow {
                name: "Hero".to_string(),
                full_path: String::new(),
                dir_path: String::new(),
            });
            pb.add_button_enable_write = None; // 使能实参未落命中门（未决⑥）
            pb.last_mode_notify = None;
            pb.last_add_disk = None;
        }
        m.rt.log.clear();
        assert!(sp4_click_frame(&mut m, "AddProfileButton"));
        {
            let pb = m.sp_profile.as_ref().unwrap();
            assert_eq!(
                pb.last_outcome,
                Some(ProfileBoardOutcome::AddNameExists {
                    name: "Hero".to_string()
                })
            );
            assert!(pb.last_mode_notify.is_none(), "已存在支不写模式通知");
            assert_eq!(pb.add_button_enable_write, None, "已存在支不写使能");
        }

        // ⑦ Delete：空选中 → 体全落空（`FUN_6f291d50()==0`）。
        m.sp_profile.as_mut().unwrap().selected = None;
        assert!(
            sp4_click_frame(&mut m, "DeleteProfileButton"),
            "Delete 钮帧在场"
        );
        assert_eq!(
            m.sp_profile.as_ref().unwrap().last_outcome,
            Some(ProfileBoardOutcome::DeleteNoSelection)
        );
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::Dispatched {
                    screen: 4,
                    case: 0x08
                }
            )),
            "Delete 点击应分派出 case 8"
        );

        // ⑧ Delete：有选中 → 确认请求（取串 0x200＋`Ordinal_578(...,row+8)`＋
        //   `FUN_6f29e8f0(0xe,this,2,4,1)`；`text=None`＝模板键未取证）。
        m.sp_profile.as_mut().unwrap().selected = Some(1);
        assert!(sp4_click_frame(&mut m, "DeleteProfileButton"));
        match m.sp_profile.as_ref().unwrap().last_outcome.clone() {
            Some(ProfileBoardOutcome::DeleteConfirm {
                name,
                popup,
                string_buffer,
                text,
            }) => {
                assert_eq!(name, "Hero", "行名取自选中档（`row+8`）");
                assert_eq!(popup.kind, 0xe, "弹窗 kind=0xe");
                assert_eq!(popup.mode, 2, "p3=2＝question 模板");
                assert_eq!(popup.p4, 4);
                assert_eq!(popup.p5, 1);
                assert_eq!(string_buffer, 0x200);
                assert_eq!(popup, PROFILE_DELETE_POPUP);
                assert!(text.is_none(), "本地化模板键未取证（未决④）");
            }
            other => panic!("unexpected delete outcome {other:?}"),
        }

        // ⑨ Add：空名 → `Ordinal_506(name)==0` 支（取串 0x200＋`FUN_6f29e8f0(0x1c,this,0,4,1)`）。
        assert!(sp4_click_frame(&mut m, "NewProfileEditBox"));
        for _ in 0..4 {
            assert!(m.feed_profile_key(0x202), "清空 4 字节正文");
        }
        assert_eq!(sp4_text(&m), "");
        assert!(sp4_click_frame(&mut m, "AddProfileButton"));
        match m.sp_profile.as_ref().unwrap().last_outcome.clone() {
            Some(ProfileBoardOutcome::AddNameEmpty {
                popup,
                string_buffer,
            }) => {
                assert_eq!(popup, PROFILE_ADD_POPUP);
                assert_eq!(popup.kind, 0x1c);
                assert_eq!(popup.mode, 0, "p3=0＝message 模板");
                assert_eq!(popup.p4, 4);
                assert_eq!(popup.p5, 1);
                assert_eq!(string_buffer, 0x200);
            }
            other => panic!("unexpected empty-name outcome {other:?}"),
        }

        // ⑩ 编辑框失焦后字符零消费（`CEditBox` 未聚焦面）。
        m.sp_profile.as_mut().unwrap().edit.set_focused(false);
        assert!(!m.feed_profile_char('Z'), "失焦不接收字符");
        assert_eq!(sp4_text(&m), "");
    }
}
