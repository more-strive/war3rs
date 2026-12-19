//! menuflow——菜单流程统一实现（2026-11-18 菜单流程交付窗）。
//!
//! **单一实现、双薄入口**：`game_client --map 缺席`（正式 game 入口的菜单
//! 相位）与 `menu_preview`（package-milestone 交付 exe）共用本模块——消除
//! 「预览包能显示但鼠标点不动 / 正式入口无背景模型」的两半能力分裂（任务
//! 记录 `.zcode/plans/menuflow-delivery-20261118.md` §0-1）。
//!
//! 工程装配面，非行为证据产出（AGENTS：纯工程面不伪造行为证据）；装配序
//! 全部消费**已登记**证据与已落码产品面，零新取证零新 E-ID。合并来源=
//! `bin/game_client/menu.rs`+`menu_mouse.rs`（ev-menu-mouse 刀已验证面：
//! 15 屏支持域化+refresh 单源重走+弹窗模态门+鼠标链）∪ `bin/menu_preview.rs`
//! 既有能力（模型背景/精灵层行/SUBMIT-AUDIT/录音后端/dump-frame/物理像素窗）。
//!
//! # 证据契约（消费面清单，全部在库）
//!
//! - 屏支持域与切屏：E-0008/E-0059/E-0063/E-0166（`glue::screenmgr` 15 屏
//!   支持域+`set_screen_with_audio`）+E-0015（boot 首屏=Title）。
//! - 键盘：E-0094④/E-0117/E-0169⑤/E-0101/E-0108（`glue::evtrt` 四导航键面
//!   +修饰键读数+激活门）；Title case1=E-0126⑩。
//! - 鼠标：E-0174（归一化+`InputRouter` 同钮边沿链）×E-0244（事件合成序/
//!   三级目标链/矩形谓词/接受钮集/命中链）×E-0222（`layout_px_rects` 单一
//!   源）×E-0102/E-0166/E-0243（槽55 注册对→case 分发；扩屏八页 E-0243 接入
//!   `bind_table_for`）。候选域=工程承载声明（运行期子命中区表写方未证，
//!   见 mouse.rs 档注）。
//! - case 语义：E-0114/E-0120/E-0121（MM/Options）+E-0122（SP）+E-0123/
//!   E-0125/E-0126（扩屏，`route_case`）+E-0118（BN Main join 表）。
//! - 音频：E-0029 描述符×E-0129 编排（后端 null/recording；真设备输出归
//!   TR-HARNESS）。
//! - 视觉：E-0216 帧树走查+槽9 守卫位（refresh 重走）+E-0140/E-0143 布局
//!   求值+E-0083/E-0069 BackdropBackground+E-0045/51/57 BLP+E-0235 定标
//!   勘误①②（物理像素窗+UI_SCALE=宽/0.8）。
//! - 字体：E-0150/E-0217/E-0105/E-0224（fontraster 门内；门关=TEXT-EMIT
//!   -SKIPPED 结构化行）。
//! - 背景模型：E-0233①②③（三层精灵帧=MainMenu3D 模型；Title 三层同源=
//!   matrix 行 0——本模块在 Title/MM 渲染 Background 层模型；TopLeft/
//!   TopRight 层内容沿留）×E-0235/E-0260（解析/骨架/蒙皮）。
//! - 弹窗：E-0246（DialogWar3 显示/关闭/模态门）+E-0272（回投闭环：staging
//!   即事件对象、callback vt+0xc=屏槽3 直达、case=[0x5d] 显示期令牌、键路
//!   ESC/回车双门）。
//! - 偏好持久化：E-0005/E-0032/E-0036（79 项表+HKCU→HKLM 读序+save 面）
//!   +E-0121④（OK 写集 {0x1a..0x1e,5,9,10}→本模块 OK 边沿逐 id 落盘）；
//!   `--prefs-store memory`=测试承载门（防测试污染真注册表）。
//! - 退出链：E-0114②/E-0121①③（MM case0xc/0xd→FUN_6f057820→6f057830 系统
//!   族；E-0121 未决② sink 桶→引擎退出终结未逐句）。**工程承载声明**：
//!   用户可见效果=进程退出（E-0232 CRT 退出门控 exit(0) 同向），本模块以
//!   `exit_requested` 位+退出码 0 承载，中间 sink 机械沿留注记不猜。
//!
//! # 结构化沿留（本窗不实现，显式登记不静默）
//!
//! - ~~SP case0x1a 触发源未证（E-0122⑤）~~——**E-0270③ 消费解锁**（定时器
//!   回投链：入场直达布防+pump 到期→五模式屏自然进入）；~~MM case3 LAN 链
//!   终态（E-0114 未决③）~~——**E-0271① 消费解锁**（失败支 {5}→case0x15
//!   弹窗请求；逐消息映射=P3 Pending）。**沿留**：SP 0x15/0x16 分发触发序
//!   （E-0270 未决①——入场直达布防承载）/LAN 门 FUN_6f840080 语义（未决③
//!   ——`LanGate::Failed` 承载声明）/case1 BN 运行期（P3）。
//! - Options 控件初值↔偏好读入的控件态 init 面（ok_values 注入路径）。
//! - Credits 页（非 24 屏族）/版本文字代码建帧（E-0166④）。
//! - ~~RealmSelect 子面常驻~~——**2026-11-29 初始化隐藏已落**（E-0166 槽55 汇编×
//!   E-0177 极性：RealmSelect 构造即隐藏，[`glue::evtrt::realmselect`]；显示／
//!   隐藏随 case 0xe/0xf）。沿留：realm 模式进入链本体（case 2/0x12/0x13→
//!   `FUN_6f2ec560`→tag 0xe/0xf 定时器泵）；ControlLayer 初始隐＋入场定时 0x18
//!   显示（现行＝入场即显示，稳态相同）。

pub mod assemble;
// E-0322 消费刀（2026-12-02 M21）：Campaign 屏 7 战役表/64 位解锁位/难度回写与 3D 背景运行态。
pub mod campaign;
// E-0270 增补·MENU-CAMPLOAD-EV 消费刀（2026-12-20 R514）：屏 7 `SlidingDoors` 淡入淡出
// 精灵（Campaign-Fade.mdx）装配体与定时器时长源（(7,0x13)/(7,0x14)/(7,0x15)）。
pub mod campfade;
// E-0306 增补节消费刀（2026-12-01 M9）：角层按屏序列运行态——装载请求
// {2} 旗 0＋屏 2 进场 {mainmenu,birth} 旗 0→{mainmenu,stand} 旗 1＋队列
// 接续（Birth→Stand 播完推进；只接屏 2，其余屏=事实⑱ 铺底未接）。
pub mod cornerseq;
// E-0337 消费刀（2026-12-09 OPTIONS-POPUPS-W）：宿主显示模式枚举与模式表收敛
// （GDI 路径 0 转录；谓词/择优复用 devchain::backend 单源）。
pub mod host_display;
// DOTA-START-W 消费刀（2026-12-12 R202）：装载屏停留泵——Play 交接在案后、装载屏
// 在屏期间的每帧驱动（E-0271④ case1/case2＋E-0287 增补二 事实⑮；`+0x1ec` 写站）。
pub mod loading_hold;
// LOADING-SCREEN-W 消费刀（2026-12-14 R242）：屏 1 装载屏视觉资产（地图 w3i/wts→
// +0x1e4 双分支→LoadingBackground/LoadingBar MDX 与文本覆写＋E-0238 进度链驱动）。
pub mod loading_visual;
pub mod maplist;
// E-0321③ / E-0329④ 消费刀（2026-12-08 R126）：屏 9 `MinimapImage` 归档真图解码＋`.mmp`
// 图标叠栅＋`WorldEditArt` 五键 16×16 BGRA 图标缓存装载体。
pub mod minimap;
// E-0323 消费刀（2026-12-02）：局域网四屏（8 LMJoin / 9 LMCreate / 10 LMLoad / 11 GameChatroom）界面与交互运行态。
pub mod lan;
// E-0325 增补一消费刀（2026-12-03）：局域网真 UDP 6112 广播找房与 TCP 建房/加入/大厅多玩家同步传输宿主。
pub mod lan_net;
// LMLOAD-W 消费刀（2026-12-11 R190）：E-0338 增补 LMLOAD-EV 登记面——四址填充克隆族／
// 续臂三体／LAN 读档局入口直调形／StartGame 臂收口（零行为；唯一生产消费＝屏 11 交接门）。
pub mod lmload_e0338;
// M17 接线沿 E-0316 C5：maplist 声明置于 mouse 前（字母序 maplist<mouse）。
pub mod mouse;
// E-0315 消费刀（2026-12-02 M15）：Options 屏（屏 3）三面板与全部表单控件全链运行态。
pub mod options_widgets;
pub mod runtime;
// E-0122/E-0273/E-0166 消费刀（2026-12-08 R127）：屏 4 `ProfilePanel` 档案板交互
// （`NewProfileEditBox` 输入面＋Add/Delete 两体已证分支）。
pub mod sp_profile;
// MENU-TABNAV-W 消费刀（2026-12-11 R179）：FDF 域 Tab 环导航——E-0325 增补八
// 事实㉙ `TabFocusNext` 串通道＋`TabFocusPush` 上下文旗声明面。
pub mod tabnav;
// 菜单台账第 106 轮（2026-12-05 M-TEXT-W）：文本真测回调共享句柄（随 resize_host 定标）。
pub mod text_measurer;
pub mod window;

use std::collections::BTreeMap;

use crate::game_input::source::{InputOrigin, NormalizedInput};
use crate::glue::evtrt;
use crate::prefs::RegistryStore;

use runtime::{InputReadings, MenuRuntime};

/// 在窗菜单相位·托管形（DOTA-START-W 2026-12-12，菜单台账 R202；事件循环由
/// 组合根持有——经 [`assemble_window_phase`] 构造）。
pub use window::MenuWindowPhase;

/// 宿主分辨率（E-0005 默认分辨率：host 800×600）。
pub(crate) const HOST_W: u32 = 800;
pub(crate) const HOST_H: u32 = 600;

/// 图集页边长（E-0135 语料纹理惯例 256 幂次方档；fontraster 门内）。
#[cfg(feature = "fontraster")]
pub(crate) const ATLAS_PAGE_SIZE: u32 = 256;

/// 全局 Y 分辨率缩放承载（DAT_6fbbd358 工程值=1.0；E-0224① 行高下限
/// 2.0/scale 入参面）。fontraster 门内（出字入参）。
#[cfg(feature = "fontraster")]
pub(crate) const MENU_Y_SCALE: f32 = 1.0;

/// 退出码（与 game_client 既有码位对齐：0/2/3/5）。
pub const EXIT_OK: i32 = 0;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_INSTALL_ROOT: i32 = 3;
pub const EXIT_GPU: i32 = 5;

/// 字体承载别名（fontraster 门内=真运行期 `FontRuntime`；门关=空承载）。
#[cfg(feature = "fontraster")]
pub(crate) type FontFace = runtime::FontRuntime;
#[cfg(not(feature = "fontraster"))]
pub(crate) type FontFace = ();

// ---------------------------------------------------------------------------
// 配置面
// ---------------------------------------------------------------------------

/// 偏好持久化后端选择（工程门：registry=原版行为〔win32 feature 门内〕；
/// memory=测试承载——防自动化测试污染真机注册表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PrefsStoreKind {
    #[default]
    Registry,
    Memory,
}

/// 菜单流程运行配置（双入口共用；预算 None=不限——交付 exe 缺省形态）。
#[derive(Debug, Clone, Default)]
pub struct MenuConfig {
    /// 安装根目录（缺省=exe 目录，E-0218 R1）。
    pub datadir: Option<String>,
    /// 注册表 InstallPath 注入分支（win32 门；menu_preview --registry 同义）。
    pub registry: bool,
    /// 无头（脚本键面喂入；验证入口）。
    pub headless: bool,
    /// 呈现帧预算（None=不限）。
    pub budget_frames: Option<u64>,
    /// 运行时限预算毫秒（None=不限）。
    pub budget_ms: Option<u64>,
    /// 音频后端=recording（缺省 null）。
    pub audio_recording: bool,
    /// 首帧落盘目标（工程诊断面）。
    pub dump_frame: Option<String>,
    /// 偏好持久化后端（缺省 registry）。
    pub prefs_store: PrefsStoreKind,
    /// boot 入屏覆写（用户令 2026-11-20「默认就显示按钮」：交付 exe 指定
    /// 2=直接进主菜单；缺省 None=原版 Title 链〔E-0015〕不变）。
    pub boot_screen: Option<u8>,
    /// 动画时钟常量偏移毫秒（**工程诊断面，非原版行为**：`--time-offset`
    /// 把逐屏首帧锚定到指定动画相位做同相位对拍——菜单台账第 42 轮 B；
    /// 缺省 0=默认路径行为逐位不变）。
    pub time_offset_ms: u64,
}

// ---------------------------------------------------------------------------
// Play 交接（启动体尾=世界启动面的产品承载；E-0229 面2⑤⑧）
// ---------------------------------------------------------------------------

/// Skirmish Play 交接载荷：菜单相位在启动体面终止，装载请求移交世界相位。
///
/// 证据（全部在库，零新取证）：
/// - 请求形=[`game_session::PlayRequest`]（`FUN_6f2d8970` 载荷具名形：
///   `+0x14`=路径缓冲 0x104、`+0xc`=param_3（门位 0x200 选路径源）——
///   E-0229 面2⑤；通道段折并=`game_session::LoadSession::from_play_request`
///   〔572de224 刀F3 既有消费——接收端派发环 E-0229 未决4 未证，不建通道
///   模型〕）；
/// - `adv_flags`=旗标打包器 `FUN_6f2c1510` 产物（param_4，落请求对象
///   `+0x10`；E-0321① 7 对控件位表——世界相位消费沿留，随行承载不冒充
///   已消费）；
/// - 交接时点=启动体序（E-0229 面2⑧：`FUN_6f2848d0` 路径门+SetScreen(1
///   Loading)+**FUN_6f1c5bb0 世界启动**）——菜单相位终止=世界启动面的产品
///   承载；装载屏逐帧预算泵（E-0271④ `FUN_6f30e910` 会话装载查询）与真实
///   装载会话的逐帧耦合=沿留（menuflow 档头登记，呈现归 TR-GLUE 后刀）。
#[derive(Debug, Clone)]
pub struct PlayHandoff {
    /// 装载请求（一次 Play 恰一次装载请求——`FUN_6f2da110` 请求填充面）。
    pub request: crate::game_session::PlayRequest,
    /// 旗标打包器产物（param_4 域；世界相位消费沿留）。
    pub adv_flags: u32,
    /// 进入世界时用来选择上栏 Chat/Log 标签的会话模式。
    pub multiplayer: bool,
}

/// 菜单流程运行结果：进程退出码（既有语义）或 Play 交接（移交世界相位）。
#[derive(Debug)]
pub enum MenuExit {
    /// 退出链/预算/GPU 失败（码位=EXIT_*）。
    Code(i32),
    /// Play 请求登记→移交世界相位（正常入口 Main Menu→Single Player→
    /// Skirmish→选图→Play 的第一处生产断点）。
    Play(PlayHandoff),
}

/// 菜单流程入口（装配→无头/在窗运行；返回进程退出码）。
///
/// 诊断入口（menu_preview）不接世界相位：Play 交接按既有语义返回正常码
/// （交接面结构化行已出；组合根用 [`run_with_play_handoff`]）。
pub fn run(cfg: MenuConfig, schedule: Option<&BTreeMap<u64, Vec<NormalizedInput>>>) -> i32 {
    match run_with_play_handoff(cfg, schedule) {
        MenuExit::Code(code) => code,
        MenuExit::Play(_) => EXIT_OK,
    }
}

/// 菜单流程入口（交接形；game_client 组合根消费 `MenuExit::Play` 落世界相位
/// ——启动体尾 FUN_6f1c5bb0 世界启动面的产品承载，E-0229 面2⑧）。
pub fn run_with_play_handoff(
    cfg: MenuConfig,
    schedule: Option<&BTreeMap<u64, Vec<NormalizedInput>>>,
) -> MenuExit {
    let started = std::time::Instant::now();
    match assemble::assemble(&cfg) {
        Ok(menu) => {
            if cfg.headless {
                run_headless(menu, schedule, started)
            } else {
                window::run_windowed(menu, &cfg, started)
            }
        }
        Err(code) => MenuExit::Code(code),
    }
}

/// 在窗菜单相位·**托管入口**（DOTA-START-W 2026-12-12，菜单台账 R202）：返回
/// 可被外部组合根事件循环驱动的 [`window::MenuWindowPhase`]，**本函数不建
/// winit 事件循环**——winit 0.30 每进程仅允许一个 `EventLoop`，菜单相位与
/// 世界相位须共用组合根持有的同一循环（[`run_with_play_handoff`] 的在窗支
/// 自建自用循环，仅适用于不接世界相位的入口）。装配失败＝结构化退出码。
pub fn assemble_window_phase(cfg: &MenuConfig) -> Result<window::MenuWindowPhase, i32> {
    let started = std::time::Instant::now();
    match assemble::assemble(cfg) {
        Ok(menu) => Ok(window::MenuWindowPhase::new(menu, cfg, started)),
        Err(code) => Err(code),
    }
}

// ---------------------------------------------------------------------------
// 偏好后端（memory 测试承载 + win32 真后端枚举）
// ---------------------------------------------------------------------------

/// 内存注册表后端（`--prefs-store memory`：测试承载——读经装载快照+写集
/// 落内存，往返可断言且零真注册表副作用）。
#[derive(Debug, Default)]
pub struct MemoryRegistryStore {
    ints: BTreeMap<(String, String), i32>,
    texts: BTreeMap<(String, String), String>,
}

impl MemoryRegistryStore {
    /// 快照读（测试断言面）。
    pub fn int(&self, key: &str, value: &str) -> Option<i32> {
        self.ints.get(&(key.to_owned(), value.to_owned())).copied()
    }
}

impl RegistryStore for MemoryRegistryStore {
    fn read_int(&mut self, key: &str, value: &str) -> Option<i32> {
        self.int(key, value)
    }
    fn read_text(&mut self, key: &str, value: &str) -> Option<String> {
        self.texts.get(&(key.to_owned(), value.to_owned())).cloned()
    }
    fn write_int(&mut self, key: &str, value: &str, data: i32) -> bool {
        self.ints.insert((key.to_owned(), value.to_owned()), data);
        true
    }
    fn write_text(&mut self, key: &str, value: &str, data: &str) -> bool {
        self.texts
            .insert((key.to_owned(), value.to_owned()), data.to_owned());
        true
    }
}

/// 菜单运行期偏好后端（Registry 变体=win32 门内构造；Unavailable=win32
/// feature 关时 registry 请求的结构化降级承载）。
pub enum MenuPrefsStore {
    #[cfg(feature = "win32")]
    Registry(crate::prefs::win32_registry::Win32Registry),
    Memory(MemoryRegistryStore),
    Unavailable,
}

// ---------------------------------------------------------------------------
// 音频后端聚合（null/recording；menu_preview PreviewBackend 同源）
// ---------------------------------------------------------------------------

/// 音频后端聚合（`MenuConfig.audio_recording` 选择；真设备输出归 TR-HARNESS）。
pub enum AudioBackendBox {
    Null(crate::audio::NullBackend),
    Recording(crate::audio::RecordingBackend),
}

impl AudioBackendBox {
    /// 退出时音频调用序登记（recording 后端）。
    pub fn print_calls(&self) {
        if let AudioBackendBox::Recording(b) = self {
            for (i, call) in b.calls.iter().enumerate() {
                use crate::audio::BackendCall;
                match call {
                    BackendCall::Play(r, h) => println!(
                        "AUDIO-CALL i={i} play channel={:?} name={r:?} handle={h}",
                        r.channel
                    ),
                    BackendCall::Stop(s) => println!("AUDIO-CALL i={i} stop scope={s:?}"),
                    BackendCall::Volume(h, v) => println!(
                        "AUDIO-CALL i={i} volume handle={} volume={v:.3}",
                        h.map(|x| x.to_string()).unwrap_or_else(|| "-".into())
                    ),
                }
            }
        }
    }
}

impl crate::audio::AudioBackend for AudioBackendBox {
    fn play(&mut self, req: &crate::audio::PlayRequest) -> Option<u32> {
        match self {
            AudioBackendBox::Null(b) => b.play(req),
            AudioBackendBox::Recording(b) => b.play(req),
        }
    }
    fn stop(&mut self, scope: &crate::audio::StopScope) {
        match self {
            AudioBackendBox::Null(b) => b.stop(scope),
            AudioBackendBox::Recording(b) => b.stop(scope),
        }
    }
    fn set_volume(&mut self, handle: Option<u32>, volume: f32) {
        match self {
            AudioBackendBox::Null(b) => b.set_volume(handle, volume),
            AudioBackendBox::Recording(b) => b.set_volume(handle, volume),
        }
    }
}

// ---------------------------------------------------------------------------
// 无头运行（脚本键面；验证入口）
// ---------------------------------------------------------------------------

/// 键脚本消费记账（SUMMARY 数据源；鼠标族计数在 [`runtime::MouseTally`]）。
#[derive(Debug, Clone, Copy, Default)]
struct KeyTally {
    faces_fed: usize,
    repeats_ignored: usize,
    releases_ignored: usize,
    non_key_ignored: usize,
}

/// 脚本输入→消费面（key=键面边沿〔Press 喂入，Repeat/Release 计数〕；
/// mouse/move/wheel=鼠标面（E-0174 归一化→E-0244 命中链）；focus=
/// WM_ACTIVATE 掩码清链。退出链触发后停止喂入（进程退出语义）。
fn feed_script_inputs(
    menu: &mut MenuRuntime,
    schedule: &BTreeMap<u64, Vec<NormalizedInput>>,
) -> KeyTally {
    use crate::game_input::KeyKind;
    // 帧节拍=25ms（frame_driver `fixed_cadence` 同源锚：0 起×25ms）——
    // headless 无墙钟的显式工程承载：E-0270⑤ 墙钟定时器泵在脚本帧界推进
    // （此前 headless 只喂键鼠面不推钟，定时器回投链〔SP→Skirmish case0x1a
    // 等〕在脚本驱动下不可达；窗口化=window.rs 主帧循环真墙钟同序：泵先于
    // 本帧输入）。既有短脚本（帧 ≤13=0.325s）零波及：布防延迟下界=0.2s
    // （0x13 显式 +0.2s，E-0270⑤）且须先入屏 4/5 布防带。
    const FRAME_SECS: f64 = 0.025;
    let mut t = KeyTally::default();
    'outer: for (frame, events) in schedule {
        if menu.exit_requested || menu.play_handoff.is_some() {
            break 'outer;
        }
        let now = *frame as f64 * FRAME_SECS;
        menu.rt.set_timer_clock(now);
        menu.pump_case_timers(now);
        for e in events {
            if menu.exit_requested || menu.play_handoff.is_some() {
                break 'outer;
            }
            match e {
                NormalizedInput::Key { vk, kind, .. } => match kind {
                    KeyKind::Press => {
                        let face = evtrt::key_face(*vk);
                        menu.feed_face(face, &InputReadings::default());
                        t.faces_fed += 1;
                    }
                    KeyKind::Repeat => t.repeats_ignored += 1,
                    KeyKind::Release => t.releases_ignored += 1,
                },
                NormalizedInput::MouseButton {
                    mask,
                    pressed,
                    x,
                    y,
                } => mouse::feed_button(menu, InputOrigin::Host, *mask, *pressed, *x, *y),
                NormalizedInput::MouseMove { absolute, a, b } => {
                    mouse::feed_move(menu, *absolute, *a, *b, true)
                }
                NormalizedInput::Wheel { x, y } => mouse::feed_wheel(menu, *x, *y),
                // WM_ACTIVATE→按钮掩码清（E-0174 D7 已证效果）。
                NormalizedInput::FocusChange => mouse::feed_focus_lost(menu),
                _ => t.non_key_ignored += 1,
            }
        }
    }
    t
}

fn run_headless(
    mut menu: MenuRuntime,
    schedule: Option<&BTreeMap<u64, Vec<NormalizedInput>>>,
    started: std::time::Instant,
) -> MenuExit {
    println!("MODE menuflow=1 headless=1 (scripted key feed; not a behavior-evidence run)");
    let tally = match schedule {
        Some(s) => {
            println!(
                "INPUT-SCRIPT frames={} tokens={}",
                s.len(),
                s.values().map(Vec::len).sum::<usize>()
            );
            feed_script_inputs(&mut menu, s)
        }
        None => {
            println!("INPUT-SCRIPT absent (boot-only: Title 入屏后停)");
            KeyTally::default()
        }
    };
    if tally.repeats_ignored > 0 || tally.releases_ignored > 0 || tally.non_key_ignored > 0 {
        println!(
            "KEYS-SKIPPED repeats={} releases={} non_key={} (键面=Press 边沿面；非键族=菜单相位不消费)",
            tally.repeats_ignored, tally.releases_ignored, tally.non_key_ignored
        );
    }
    let t = menu.tally;
    println!(
        "MOUSE-TALLY moves={} presses={} clicks_in={} fired={} rejected={} wheel={}",
        t.moves, t.presses, t.clicks_in, t.fired, t.rejected, t.wheel
    );
    println!(
        "SCREENSET final-current={}",
        runtime::opt_u8(menu.rt.mgr.current)
    );
    println!("EXITED exit-requested={}", menu.exit_requested);
    menu.print_audio_calls();
    // headless 输出=字节级可复现契约（preview_pack_e0216 双跑断言口径）：
    // elapsed_ms 恒 0（墙钟不入口径；menu_preview 历史同形）。
    let _ = started;
    println!(
        "SUMMARY faces_fed={} elapsed_ms=0 adapter=headless",
        tally.faces_fed
    );
    // Play 交接面（启动体尾=世界启动；E-0229 面2⑧）：请求在案→移交世界
    // 相位（组合根 game_client 消费；menu_preview 包装层回正常码）。
    if let Some(handoff) = menu.play_handoff.take() {
        println!(
            "MENU-EXIT outcome=play map={} flags={:#x}",
            handoff.request.map_path.display(),
            handoff.request.flags
        );
        return MenuExit::Play(handoff);
    }
    println!("MENU-EXIT outcome=code");
    MenuExit::Code(EXIT_OK)
}

// ---------------------------------------------------------------------------
// 单元测/语料门集成测（自 game_client/menu.rs 随迁+本窗扩展）
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests;
