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
// E-0306 增补节消费刀（2026-12-01 M9）：角层按屏序列运行态——装载请求
// {2} 旗 0＋屏 2 进场 {mainmenu,birth} 旗 0→{mainmenu,stand} 旗 1＋队列
// 接续（Birth→Stand 播完推进；只接屏 2，其余屏=事实⑱ 铺底未接）。
pub mod cornerseq;
// E-0337 消费刀（2026-12-09 OPTIONS-POPUPS-W）：宿主显示模式枚举与模式表收敛
// （GDI 路径 0 转录；谓词/择优复用 devchain::backend 单源）。
pub mod host_display;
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
mod tests {
    use super::*;
    use crate::glue::evtrt::{ActionEvent, KeyFace, OptionsControlValue};
    use crate::render::layout_px_rects;

    const CORPUS: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/WarcraftIIIFrozenThrone"
    );

    fn corpus_ready() -> bool {
        std::path::Path::new(CORPUS).join("Game.dll").is_file()
    }

    /// 装配菜单运行期（真档；memory 偏好后端——测试零真注册表副作用）。
    fn assemble_menu() -> MenuRuntime {
        let cfg = MenuConfig {
            datadir: Some(CORPUS.to_owned()),
            prefs_store: PrefsStoreKind::Memory,
            ..MenuConfig::default()
        };
        assemble::assemble(&cfg).expect("菜单装配（语料门已过）")
    }

    #[test]
    fn audio_category_load_applies_stored_values_before_first_music_request() {
        use crate::audio::{BackendCall, ScreenMusicOutcome, StopScope};
        use crate::prefs::{Selector, ENTRY_DATA};

        let mut rt = crate::glue::evtrt::EventRuntime::default();
        let mut store = MemoryRegistryStore::default();
        for id in [0x1a, 0x1c, 0x20] {
            let entry = ENTRY_DATA[id];
            assert!(store.write_int(&entry.registry_key(), entry.name, 0));
        }
        rt.prefs
            .load_from_registry(&mut store, Selector::All)
            .unwrap();
        let mut director = crate::audio::AudioDirector {
            backend: crate::audio::RecordingBackend::new(),
            resolver: |name: &str| (name == "Music_V1").then(|| "music.mp3".to_owned()),
            master_flags: crate::audio::category::WORD_INITIAL,
            master_alt_gate: true,
            listener: [0.0; 3],
            cutoff_cap: 0.0,
            loop_frame: crate::audio::LoopFrameState {
                flag: false,
                handle: 0,
            },
            ui_volume: None,
            music_load_failed: false,
            session_present: false,
        };

        assemble::apply_loaded_audio_preferences(&mut rt, &mut director);
        assert_eq!(director.master_flags, 0xffffffff & !(0x200 | 0x8 | 0x20));
        assert!(!director.master_alt_gate);
        assert_eq!(
            director.enter_screen(Some("Music"), None, 1, 0, 0),
            ScreenMusicOutcome::Gated
        );
        assert_eq!(
            director.backend.calls,
            [BackendCall::Stop(StopScope::AllMusic)]
        );
        assert!(director.play_click_sound("Click", false).is_none());
    }

    #[test]
    fn audio_category_options_apply_stops_music_and_rebuilds_on_screen_entry() {
        use crate::audio::{BackendCall, PlayChannel, StopScope};
        if !corpus_ready() {
            println!("SKIP audio_category_options: corpus missing ({CORPUS})");
            return;
        }
        let cfg = MenuConfig {
            datadir: Some(CORPUS.to_owned()),
            prefs_store: PrefsStoreKind::Memory,
            audio_recording: true,
            ..MenuConfig::default()
        };
        let mut m = assemble::assemble(&cfg).expect("菜单装配");
        let calls = |m: &MenuRuntime| {
            let AudioBackendBox::Recording(backend) = &m.director.backend else {
                panic!("recording backend");
            };
            backend.calls.clone()
        };
        let played_stream = |call: &BackendCall| matches!(call, BackendCall::Play(req, _) if req.channel == PlayChannel::Stream);
        assert_eq!(m.director.master_flags, 0xffffffff);
        assert!(calls(&m).iter().any(played_stream));

        m.switch_with_audio(3, "audio-category-test-options");
        let since = calls(&m).len();
        assert!(m.edit_option_control(6, OptionsControlValue::One(0)));
        assert!(m.edit_option_control(6, OptionsControlValue::One(0)));
        assert_eq!(calls(&m)[since..], [BackendCall::Stop(StopScope::AllMusic)]);
        assert_eq!(m.director.master_flags & 0x200, 0);
        assert!(!m.director.master_alt_gate);
        assert_eq!(m.rt.prefs.read_int(0x1a), 1);
        let MenuPrefsStore::Memory(store) = &m.prefs_store else {
            panic!("memory store");
        };
        assert_eq!(
            store.int(&crate::prefs::ENTRY_DATA[0x1a].registry_key(), "music"),
            None
        );

        let since = calls(&m).len();
        assert!(m.edit_option_control(6, OptionsControlValue::One(1)));
        assert!(m.director.master_alt_gate);
        assert_eq!(calls(&m).len(), since);
        m.switch_with_audio(2, "audio-category-test-reentry");
        assert!(calls(&m)[since..].iter().any(played_stream));

        // 两次分派在同一批。最终控件值为 1，停乐仍须可见。
        m.switch_with_audio(3, "audio-category-test-options-batch");
        let mark = m.batch_mark();
        let since = calls(&m).len();
        assert!(m.rt.options_control_edit(6, OptionsControlValue::One(0)));
        assert!(m.rt.options_control_edit(6, OptionsControlValue::One(1)));
        m.pump_batch(Some(3), mark);
        assert_eq!(calls(&m)[since..], [BackendCall::Stop(StopScope::AllMusic)]);
        assert!(m.director.master_alt_gate);
    }

    #[test]
    fn options_click_after_action_log_growth_switches_without_cross_log_slice() {
        // 2026-12-11 用户实录回归（普通启动常开默认暴露）：选项屏 Cancel
        // （case 0x4）点击 panic——pump_batch 曾以 rt.log（ActionEvent）水位
        // 切 mgr.log（ScreenEvent），两本日志独立计数，鼠标一动即越界
        // （实录 range start 526 > len 385／658 > 375）。水位对修复后：
        // ActionEvent 计数远超 ScreenEvent 时点击照常切屏、零越界。
        if !corpus_ready() {
            println!("SKIP options_click_cross_log: corpus missing ({CORPUS})");
            return;
        }
        let cfg = MenuConfig {
            datadir: Some(CORPUS.to_owned()),
            prefs_store: PrefsStoreKind::Memory,
            ..MenuConfig::default()
        };
        let mut m = assemble::assemble(&cfg).expect("菜单装配");
        to_main_menu(&mut m);
        m.switch_with_audio(3, "options-cross-log-test");
        assert_eq!(m.rt.mgr.current, Some(3));
        // 垫高 ActionEvent 流（UiRefreshed=惰性变体，泵路径零匹配）——复现
        // 「交互期 ActionEvent 水位远超 ScreenEvent」实录形态。
        for _ in 0..600 {
            m.rt.log.push(crate::glue::evtrt::ActionEvent::UiRefreshed);
        }
        assert!(
            m.rt.log.len() > m.rt.mgr.log.len(),
            "前置：ActionEvent 水位已超 ScreenEvent（修复前此态点击即 panic）"
        );
        let mark = m.batch_mark();
        m.rt.dispatch_case(3, 0x4, 0);
        m.pump_batch(Some(3), mark);
        assert_eq!(
            m.rt.mgr.current,
            Some(2),
            "Options Cancel→DelayedWrite(3,2)→switch 2（delayed-options-0x180，实录 SCREEN-SWITCHED from=3 to=2）"
        );
    }

    /// boot 直达 MM（第 50 轮 A4 消费）——装配即屏 2，键面零介入。
    fn to_main_menu(m: &mut MenuRuntime) {
        assert_eq!(m.rt.mgr.current, Some(2), "boot 直达 MainMenu");
    }

    /// 注册控件矩形中心（布局求值单一源；与 MOUSE-CANDIDATES 行同源）。
    fn control_center(m: &MenuRuntime, screen: u8, name: &str) -> (f32, f32) {
        let slot = m.slots[screen as usize].as_ref().expect("屏槽在场");
        let rects = layout_px_rects(&m.rt.mgr.arena, &slot.tree, slot.root, m.host, m.ui_scale());
        // 按名直查布局矩形（与鼠标候选域同一查法——find_child 会先命中
        // 模板声明帧〔EscMenuTemplates 的 OKButton 等〕，非屏实例帧）。
        let r = rects
            .iter()
            .find(|(f, _)| m.rt.mgr.arena.body(*f).fdf_name.as_deref() == Some(name))
            .map(|&(_, r)| r)
            .unwrap_or_else(|| panic!("{name} 布局矩形已解"));
        ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5)
    }

    /// 窗口拉伸布局跟随（2026-12-04 缺陷刀回归）：`resize_host` 后按钮布局
    /// 矩形随宿主宽等比移动（E-0224① 单值 scale=宽/0.8——原版布局相对宿主
    /// 分辨率），鼠标钳制域同步（E-0244①）——拉伸前「按钮滞留 800×600
    /// 像素域」的缺陷判据=2× 宽下中心坐标仍不变。
    #[test]
    fn resize_host_scales_button_layout_and_viewport() {
        if !corpus_ready() {
            println!("SKIP resize_host: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        let (x0, y0) = control_center(&m, 2, "SinglePlayerButton");
        assert!(
            (x0 - 800.0).abs() < 200.0,
            "缺省 800 宽下按钮在右列域（得 {x0}）"
        );
        // 拉伸到 1600×1200（等比 2×）。
        m.resize_host(1600, 1200);
        assert!(
            (m.ui_scale() - 2000.0).abs() < f32::EPSILON,
            "定标随宽=2000"
        );
        let (x1, y1) = control_center(&m, 2, "SinglePlayerButton");
        assert!(
            (x1 - x0 * 2.0).abs() < 1.0 && (y1 - y0 * 2.0).abs() < 1.0,
            "按钮中心等比跟随（{x0},{y0}→{x1},{y1}）"
        );
        assert_eq!(m.viewport.x1, 1600.0, "鼠标钳制域随宽（E-0244①）");
        assert_eq!(m.viewport.y1, 1200.0);
        // 缩回 800×600 恢复原位（幂等往返）。
        m.resize_host(800, 600);
        let (x2, y2) = control_center(&m, 2, "SinglePlayerButton");
        assert!(
            (x2 - x0).abs() < 1.0 && (y2 - y0).abs() < 1.0,
            "缩回复位（{x2},{y2}）"
        );
    }

    fn dispatched(m: &MenuRuntime, screen: u8, case: u32) -> bool {
        m.rt.log.iter().any(|e| {
            matches!(
                e,
                ActionEvent::Dispatched {
                    screen: s,
                    case: c,
                } if *s == screen && *c == case
            )
        })
    }

    #[test]
    fn key_face_domain_is_navigation_four() {
        // 键面域=已证四键 {0x09,0x0D,0x20,0x1B}（E-0094④）；域外=Unrouted。
        assert!(matches!(evtrt::key_face(0x09), KeyFace::Tab));
        assert!(matches!(evtrt::key_face(0x0D), KeyFace::Return));
        assert!(matches!(evtrt::key_face(0x20), KeyFace::Space));
        assert!(matches!(evtrt::key_face(0x1B), KeyFace::Escape));
        assert!(matches!(evtrt::key_face(0x41), KeyFace::Unrouted));
    }

    #[test]
    fn memory_registry_store_roundtrip() {
        let mut s = MemoryRegistryStore::default();
        assert_eq!(s.read_int("\\Sound", "sfxvolume"), None);
        assert!(s.write_int("\\Sound", "sfxvolume", 7));
        assert_eq!(s.read_int("\\Sound", "sfxvolume"), Some(7));
        assert!(s.write_text("\\Misc", "name", "测试"));
        assert_eq!(s.read_text("\\Misc", "name").as_deref(), Some("测试"));
    }

    #[cfg(feature = "fontraster")]
    #[test]
    fn main_menu_refresh_uses_its_own_atlas_snapshot() {
        if !corpus_ready() {
            println!(
                "SKIP main_menu_refresh_uses_its_own_atlas_snapshot: corpus missing ({CORPUS})"
            );
            return;
        }
        let mut menu = assemble_menu();
        let key = "atlas://frizqt/page0";
        // Loading (screen 1) precedes MainMenu in the cache and has an older
        // copy of the same atlas page. It must not supply MainMenu's texture.
        let wrong = (1, 1, vec![255, 255, 255, 0]);
        menu.slots[1]
            .as_mut()
            .expect("Loading screen")
            .payload_cache
            .insert(key.into(), wrong.clone());
        to_main_menu(&mut menu);
        let frame = menu.frame.as_ref().expect("composed MainMenu");
        let index = frame.list.textures.iter().position(|p| p == key).unwrap();
        assert!(frame.list.quads.iter().any(|q| q.texture as usize == index));
        assert_ne!(frame.payloads[index], wrong);
        assert_eq!(
            frame.payloads[index],
            menu.slots[2].as_ref().unwrap().payload_cache[key],
        );
        assert!(frame.payloads[index].2.chunks_exact(4).any(|p| p[3] > 0));
    }

    /// 点击→命中→fire→case0→延迟写 4→切 SP 屏（E-0244 事实⑦全链）。
    #[test]
    fn mouse_click_sp_button_switches_screen() {
        if !corpus_ready() {
            println!("SKIP mouse_click: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        let (cx, cy) = control_center(&m, 2, "SinglePlayerButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx as i32, cy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, cx as i32, cy as i32);
        assert!(dispatched(&m, 2, 0), "MM case0 已分发");
        assert_eq!(m.rt.mgr.current, Some(4), "延迟写 4→SP 屏");
        assert!(m.tally.fired >= 1, "fire 记账");
    }

    /// 错钮：左按下/右抬起=同钮链断裂（E-0174 拒绝面）——零分发。
    #[test]
    fn mouse_wrong_button_rejected() {
        if !corpus_ready() {
            println!("SKIP mouse_wrong_button: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        let (cx, cy) = control_center(&m, 2, "SinglePlayerButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx as i32, cy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 4, false, cx as i32, cy as i32);
        assert!(!dispatched(&m, 2, 0), "同钮链断裂零分发");
        assert_eq!(m.rt.mgr.current, Some(2));
        assert!(m.tally.rejected >= 1);
    }

    /// 右键完整点击=槽14 接受钮集门拒（承载 0b1）——零分发。
    #[test]
    fn mouse_right_click_gate_none() {
        if !corpus_ready() {
            println!("SKIP mouse_right_click: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        let (cx, cy) = control_center(&m, 2, "SinglePlayerButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 4, true, cx as i32, cy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 4, false, cx as i32, cy as i32);
        assert!(!dispatched(&m, 2, 0), "接受钮集门拒零分发");
        assert_eq!(m.rt.mgr.current, Some(2));
    }

    /// 不命中：点在无注册控件处——HIT-MISS，零分发。
    #[test]
    fn mouse_miss_stays() {
        if !corpus_ready() {
            println!("SKIP mouse_miss: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, 5, 5);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, 5, 5);
        assert!(!dispatched(&m, 2, 0));
        assert_eq!(m.rt.mgr.current, Some(2));
    }

    /// 拖出：按下在控件内、抬起在控件外=同钮校验失败面（drag-out）。
    #[test]
    fn mouse_drag_out_no_fire() {
        if !corpus_ready() {
            println!("SKIP mouse_drag_out: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        let (cx, cy) = control_center(&m, 2, "SinglePlayerButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx as i32, cy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, 10, 10);
        assert!(
            !dispatched(&m, 2, 0),
            "拖出=点击失败（E-0244 槽15 同钮校验）"
        );
        assert_eq!(m.rt.mgr.current, Some(2));
    }

    /// Title 屏鼠标惰性：纯代码屏无注册控件——零触发（不以鼠标=Enter 替代）。
    /// boot_screen 覆写门 Some(0) 显式落 Title（第 50 轮：缺省直达 MM 后，
    /// Title 建模经覆写门保持可达——本测即其存活证明）。
    #[test]
    fn mouse_title_is_inert() {
        if !corpus_ready() {
            println!("SKIP mouse_title: corpus missing ({CORPUS})");
            return;
        }
        let cfg = MenuConfig {
            datadir: Some(CORPUS.to_owned()),
            prefs_store: PrefsStoreKind::Memory,
            boot_screen: Some(0),
            ..MenuConfig::default()
        };
        let mut m = assemble::assemble(&cfg).expect("菜单装配（语料门已过）");
        assert_eq!(m.rt.mgr.current, Some(0));
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, 400, 300);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, 400, 300);
        assert_eq!(m.rt.mgr.current, Some(0), "Title 鼠标零触发");
        assert!(!dispatched(&m, 0, 1));
    }

    /// 弹窗模态门：显示期键鼠门死+屏隐藏重走出表+关闭恢复（E-0246）。
    #[test]
    fn mouse_dialog_modal_blocks_and_rewalk() {
        if !corpus_ready() {
            println!("SKIP mouse_modal: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        let base = m
            .frame
            .as_ref()
            .expect("boot 后帧载体在场")
            .list
            .quads
            .len();
        assert!(base > 0, "MM 静态面出表");
        // 控件心先取（显窗后屏根隐藏=布局表清空，坐标不可再求）。
        let (cx, cy) = control_center(&m, 2, "SinglePlayerButton");
        mouse::show_war3_dialog(&mut m, 3, "err", 0, None);
        assert!(mouse::dialog_blocks(&m), "弹窗在场");
        let hidden = m
            .frame
            .as_ref()
            .expect("show 后帧载体在场")
            .list
            .quads
            .len();
        assert!(hidden < base, "屏根隐藏=整屏出表（E-0216 守卫位消费侧）");
        let log_before = m.rt.log.len();
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx as i32, cy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, cx as i32, cy as i32);
        assert_eq!(m.rt.log.len(), log_before, "模态期鼠标零路由零分发");
        // 键面已证例外（FUN_6f297630，E-0272 事实③+刀三字节复译）：
        // ESC 0x200 → 点击音 FUN_6f33b500+close(ECX=[宿主+0x184],1)——
        // 无 callback ⇒ 零回投零业务事件派发。
        m.feed_face(KeyFace::Escape, &InputReadings::default());
        assert!(!mouse::dialog_blocks(&m), "ESC=弹窗键路关闭（原版双门）");
        assert!(
            m.rt.log[log_before..]
                .iter()
                .any(|e| matches!(e, ActionEvent::AudioCall { va, .. }
                    if *va == crate::glue::cases::FN_CLICK_SOUND)),
            "ESC 支点击音 FUN_6f33b500 在案"
        );
        assert!(
            !m.rt.log[log_before..]
                .iter()
                .any(|e| matches!(e, ActionEvent::Dispatched { .. })),
            "无 callback 关闭零业务事件派发"
        );
        mouse::close_war3_dialog(&mut m, 0, 0);
        assert!(!mouse::dialog_blocks(&m), "二次关闭=可见门拒");
        assert_eq!(
            m.frame
                .as_ref()
                .expect("close 后帧载体在场")
                .list
                .quads
                .len(),
            base,
            "关闭=屏恢复重走（载荷同源回位）"
        );
        // 恢复后点击恢复正常链。
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx as i32, cy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, cx as i32, cy as i32);
        assert!(dispatched(&m, 2, 0));
        assert_eq!(m.rt.mgr.current, Some(4));
    }

    /// 移动钳制：case9 视口 ±1.0 滞回带（E-0244 事实①）。
    #[test]
    fn mouse_move_clamps_to_viewport() {
        if !corpus_ready() {
            println!("SKIP mouse_move: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        mouse::feed_move(&mut m, true, 2000, 3000, true);
        let (x, y) = m.cursor.expect("移动缓存在场");
        assert!(
            (x - (HOST_W as f32 + 1.0)).abs() < 1e-4,
            "x 钳上界+1.0，got {x}"
        );
        assert!(
            (y - (HOST_H as f32 + 1.0)).abs() < 1e-4,
            "y 钳上界+1.0，got {y}"
        );
        // Δ+回中形不消费（引擎读数域）。
        let before = m.cursor;
        mouse::feed_move(&mut m, false, -40, -30, true);
        assert_eq!(m.cursor, before);
    }

    /// 焦点丢失：按钮掩码清=路由边沿链复位（E-0174 WM_ACTIVATE 已证效果）。
    #[test]
    fn mouse_focus_lost_clears_chain() {
        if !corpus_ready() {
            println!("SKIP mouse_focus: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        let (cx, cy) = control_center(&m, 2, "SinglePlayerButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx as i32, cy as i32);
        mouse::feed_focus_lost(&mut m);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, cx as i32, cy as i32);
        assert!(m.tally.rejected >= 1, "焦点清链后抬起=释放无按下拒绝");
        assert!(!dispatched(&m, 2, 0));
    }

    // ── 本窗扩展（退出链/持久化/扩屏装配） ────────────────────────────

    /// MM Exit 钮点击→退出链（E-0114② case0xc）：exit_requested 置位。
    #[test]
    fn mouse_exit_button_requests_exit() {
        if !corpus_ready() {
            println!("SKIP mouse_exit: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        let (cx, cy) = control_center(&m, 2, "ExitButton");
        assert!(!m.exit_requested);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx as i32, cy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, cx as i32, cy as i32);
        assert!(dispatched(&m, 2, 0xc), "MM case0xc 已分发");
        assert!(m.exit_requested, "退出链置位（进程退出承载）");
    }

    /// Options OK→写集落盘边沿（memory 后端）+Cancel 零落盘（E-0121④）。
    #[test]
    fn options_ok_saves_write_set_to_store() {
        if !corpus_ready() {
            println!("SKIP options_save: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        // 控件态来源=构建尾初值（E-0289⑤）＋控件编辑通道（0x400c0064 直发族）；
        // 2026-11-19 起 `ok_values` 直插被重进读回覆盖——旧「调用方注入」
        // 前提作废，改用真实编辑入口（本窗契约 P1）。
        let (cx, cy) = control_center(&m, 2, "OptionsButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx as i32, cy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, cx as i32, cy as i32);
        assert_eq!(m.rt.mgr.current, Some(3));
        assert!(
            m.edit_option_control(0x06, OptionsControlValue::One(1)),
            "复选编辑"
        );
        assert!(
            m.edit_option_control(0x0c, OptionsControlValue::One(300)),
            "滑值编辑"
        );
        assert_eq!(m.rt.ok_values.get(&0x1a).copied(), Some(1));
        assert_eq!(m.rt.ok_values.get(&5).copied(), Some(300));
        // 原版 `COptionsMenu::slot55`（0x6f290b48）初始对 OKButton 调 `vt+0x10c(0)` 禁用；
        // 点任一 tab（case0/1/2 前缀 `vt+0x10c(1)`）后启用。
        let (sx, sy) = control_center(&m, 3, "SoundButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, sx as i32, sy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, sx as i32, sy as i32);
        // OKButton 点击→case3=OK：写集落盘+延迟 2 回 MM。
        let (cx, cy) = control_center(&m, 3, "OKButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx as i32, cy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, cx as i32, cy as i32);
        assert_eq!(m.rt.mgr.current, Some(2), "OK 延迟 2→回 MM");
        let MenuPrefsStore::Memory(store) = &m.prefs_store else {
            panic!("memory 后端");
        };
        assert!(
            store.int("\\Video", "model_detail").is_some()
                || store.int("\\Video", "resheight").is_some()
                || !store.ints.is_empty(),
            "写集至少一项落盘"
        );
        // 取证面：写集 {0x1a..0x1e,5,9,10} 中注入的 0x1a/5 已入 store。
        assert!(!store.ints.is_empty());
        // 「重启后读取」往返（E-0005/32/36 读链）：新 RuntimePreferences 从
        // 同一 store 装载 → 注入值回读命中（All 选择器全量装载形）。
        let mut revived = crate::prefs::RuntimePreferences::new();
        revived
            .load_from_registry(
                &mut MemoryRegistryStore::default(),
                crate::prefs::Selector::All,
            )
            .expect("空 store 装载");
        // 旁证：空 store 不产生条目；真往返需要落盘后的 store——重装到已写
        // store 上验证（借用同一 store 再装一遍）。
        let MenuPrefsStore::Memory(store2) = &mut m.prefs_store else {
            unreachable!()
        };
        revived
            .load_from_registry(store2, crate::prefs::Selector::All)
            .expect("落盘 store 装载");
        assert_eq!(revived.cached_int(5), Some(300), "重启装载回读偏好 5=300");
        assert_eq!(revived.cached_int(0x1a), Some(1), "重启装载回读偏好 0x1a=1");
    }

    /// 15 屏支持域装配：SCREEN 槽数=支持域（Title 纯代码屏除外均建树）。

    #[test]
    fn assemble_builds_supported_screen_domain() {
        if !corpus_ready() {
            println!("SKIP assemble_domain: corpus missing ({CORPUS})");
            return;
        }
        let m = assemble_menu();
        let built: Vec<u8> = m
            .slots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.is_some())
            .map(|(i, _)| i as u8)
            .collect();
        for &i in crate::glue::screenmgr::SUPPORTED_SCREENS.iter() {
            if i == 0 {
                continue; // Title=纯代码屏（无树槽）。
            }
            assert!(built.contains(&i), "屏 {i} 在装配集");
        }
        assert!(m.model_bg.is_some(), "背景模型装载（语料门内）");
    }

    // ── 本刀（E-0270/E-0271 消费）：SP 定时器回投导航+LAN 失败支 ──────────

    /// SP→Skirmish 全链（E-0270③）：MM 点 SinglePlayerButton→入 SP+入场布防
    /// 0x1a→点 SkirmishButton（+0x2c0=5）→pump 到期回投 case0x1a→切 5。
    #[test]
    fn sp_entry_timer_replay_switches_to_skirmish() {
        if !corpus_ready() {
            println!("SKIP sp_timer: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        // 入 SP（延迟写 4→切屏+入场布防）。
        let (cx, cy) = control_center(&m, 2, "SinglePlayerButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx as i32, cy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, cx as i32, cy as i32);
        assert_eq!(m.rt.mgr.current, Some(4), "延迟写 4→SP 屏");
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::TimerArmed { screen: 4, tag: 0x1a, site_va, armed_duration, .. }
                    if *site_va == crate::glue::cases::SP_ARM_016_HANDLER
                        && (*armed_duration - 0.666).abs() < 1e-3
            )),
            "入场编排直达布防 tag 0x1a（case0x16 布防体承载，TopRight SinglePlayer Death=0.666s）"
        );
        // 点击 Skirmish（模式钮只写 +0x2c0=5；当前墙钟 t=0.0 < 0.666，尚未到期不切屏）。
        let (sx, sy) = control_center(&m, 4, "SkirmishButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, sx as i32, sy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, sx as i32, sy as i32);
        assert!(
            m.rt.log
                .iter()
                .any(|e| matches!(e, ActionEvent::ModeSelected { id: 5 })),
            "模式钮只写目标域（FUN_6f2e4580(5)）"
        );
        assert_eq!(m.rt.mgr.current, Some(4), "未到 deadline=0.666s 停留 SP");
        assert_eq!(m.pump_case_timers(0.665), 0, "t=0.665s 仍未到期");
        assert_eq!(m.rt.mgr.current, Some(4));
        // 推进墙钟至 deadline=0.666s 以后：0x1a 到期回投切 Skirmish(5)。
        assert_eq!(m.pump_case_timers(0.667), 1);
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::TimerExpired {
                    screen: 4,
                    tag: 0x1a
                }
            )),
            "0x1a 到期回投（E-0170×E-0270⑤ 墙钟泵）"
        );
        assert!(dispatched(&m, 4, 0x1a), "case0x1a 已分发");
        assert_eq!(
            m.rt.mgr.current,
            Some(5),
            "0x1a 消费→SetScreen([+0x2c0]=5) Skirmish（五模式屏自然进入）"
        );
    }

    /// SP 入场后零点击到期：字段未写=结构化跳过（不猜初值）。
    #[test]
    fn sp_entry_timer_unset_field_stays() {
        if !corpus_ready() {
            println!("SKIP sp_unset: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        let (cx, cy) = control_center(&m, 2, "SinglePlayerButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx as i32, cy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, cx as i32, cy as i32);
        assert_eq!(m.rt.mgr.current, Some(4));
        // 推进墙钟至 0x1a 到期（无模式点击）→FieldUnset 结构化跳过。
        assert_eq!(m.pump_case_timers(1.0), 1);
        assert!(dispatched(&m, 4, 0x1a), "到期回投分发到位");
        assert_eq!(m.rt.mgr.current, Some(4), "模式字段未写=结构化跳过不切屏");
    }

    /// SP 点击边沿重布防（用户实测时序回归，2026-12-04）：入场 0x1a 已到期
    /// 消费（FieldUnset 跳过）**之后**用户才点击 Cancel——点击必须重布防
    /// 0x1a（E-0270③ 消费链「已布防的 0x1a 到期」前提），否则屏 4 无退出
    /// 路径（「单人模式进去出不来」）。时序=窗口模式真实墙钟：切屏登记
    /// 媒体时长→入场 arm→越过 deadline 消费→t=1.5s 点击（同步墙钟）→
    /// 重布防 deadline=1.5+0.666→推进→切屏 2。
    #[test]
    fn sp_cancel_after_entry_timer_expired_rearms_and_returns() {
        if !corpus_ready() {
            println!("SKIP sp_cancel_rearm: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        let (cx, cy) = control_center(&m, 2, "SinglePlayerButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx as i32, cy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, cx as i32, cy as i32);
        assert_eq!(m.rt.mgr.current, Some(4), "入 SP（入场 0x1a 已布防）");
        // 用户停留：越过入场 deadline（0.666s）→0x1a 到期消费（FieldUnset）。
        assert_eq!(m.pump_case_timers(1.0), 1);
        assert_eq!(m.rt.mgr.current, Some(4));
        // 窗口模式输入前同步墙钟（window.rs 同款）；点击 Cancel。
        m.rt.set_timer_clock(1.5);
        let (bx, by) = control_center(&m, 4, "CancelButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, bx as i32, by as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, bx as i32, by as i32);
        assert!(dispatched(&m, 4, 0x06), "CancelButton→case0x06");
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::TimerArmed {
                    screen: 4,
                    tag: 0x1a,
                    site_va,
                    ..
                } if *site_va == crate::glue::cases::SP_ARM_016_HANDLER
                    && m.rt.case_timers.iter().any(|t| t.tag == 0x1a)
            )),
            "点击边沿重布防 0x1a（case0x16 布防体，E-0270③ 未决① 工程承载）"
        );
        // 未到期停留；推进至新 deadline（1.5+0.666）→case0x1a→SetScreen(2)。
        assert_eq!(m.pump_case_timers(1.8), 0, "未到新 deadline 不切屏");
        assert_eq!(m.rt.mgr.current, Some(4));
        assert_eq!(m.pump_case_timers(2.2), 1);
        assert_eq!(
            m.rt.mgr.current,
            Some(2),
            "0x1a 到期→SetScreen([+0x2c0]=2) 返回主菜单"
        );
    }

    /// LAN 失败支（E-0271①）：MM 点 LocalAreaNetworkButton→case3 三段→
    /// 失败投递 {5}→case0x15 kind=5→弹窗请求——不切屏。
    #[test]
    fn lan_button_failure_branch_requests_popup() {
        if !corpus_ready() {
            println!("SKIP lan_fail: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        // 显式置失败门验证 E-0271① 失败投递支（E-0323 起菜单装配默认 LanGate::Attached）。
        m.rt.lan_gate = crate::glue::lansession::LanGate::Failed;
        let (cx, cy) = control_center(&m, 2, "LocalAreaNetworkButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx as i32, cy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, cx as i32, cy as i32);
        assert!(dispatched(&m, 2, 3), "MM case3 已分发");
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::DialogStackPushed {
                    screen: 2,
                    first_entry: true,
                    ..
                }
            )),
            "对话框栈 push 首入"
        );
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::NetEventDelivered {
                    screen: 2,
                    case: 0x15,
                    kind: 5
                }
            )),
            "失败投递 {{5}} 落 case0x15 kind=5"
        );
        assert!(dispatched(&m, 2, 0x15), "kind 分发到位");
        assert!(
            m.rt.mgr.log.iter().any(|e| matches!(
                e,
                crate::glue::screenmgr::ScreenEvent::Ext(
                    crate::glue::screenmgr::ExtEvent::PopupRequested {
                        screen: 2,
                        case: Some(0x15),
                        ..
                    }
                )
            )),
            "弹窗请求在案（取串 0x100 站点）"
        );
        assert_eq!(m.rt.mgr.current, Some(2), "失败支不切屏");
    }

    // ─────────────────────────────────────────────────────────────────
    // 设置交互闭环（2026-11-19 设置交互窗；契约见
    // `.zcode/plans/menu-settings-resource-pipeline-20261119.md` P1 节）
    // ─────────────────────────────────────────────────────────────────

    /// 单次完整左键点击（按下+抬起同钮；布局矩形中心=候选域同源）。
    fn click_control(m: &mut MenuRuntime, screen: u8, name: &str) {
        let (cx, cy) = control_center(m, screen, name);
        mouse::feed_button(m, InputOrigin::Host, 1, true, cx as i32, cy as i32);
        mouse::feed_button(m, InputOrigin::Host, 1, false, cx as i32, cy as i32);
    }

    /// Options 入口：boot→Title→MM（Tab）→鼠标点 OptionsButton（case0x4 →
    /// 延迟写 3 → 切屏 3）。返回后断言屏位=3（E-0121①：MM case4→Options）。
    fn open_options(m: &mut MenuRuntime) {
        to_main_menu(m);
        click_control(m, 2, "OptionsButton");
        assert!(dispatched(m, 2, 4), "MM case0x4 已分发");
        assert_eq!(m.rt.mgr.current, Some(3), "OptionsButton → 屏 3");
    }

    /// 三子页 tab 切换=真实鼠标坐标命中（Gameplay/Video/Sound 注册对
    /// E-0166 槽3 注册；E-0120② 收敛 FUN_6f29cb60；E-0167 三段相位）。
    #[test]
    fn options_tab_switch_from_mouse_input() {
        if !corpus_ready() {
            println!("SKIP options_tab_switch: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        open_options(&mut m);
        // GameplayButton=case0 → 选中 tab0（首入=当前 tab 亦 0，select 记日志）。
        click_control(&mut m, 3, "GameplayButton");
        assert!(dispatched(&m, 3, 0), "GameplayButton→case0");
        assert_eq!(m.rt.tab_seq.selected_tab, Some(0));
        // VideoButton=case1。
        click_control(&mut m, 3, "VideoButton");
        assert!(dispatched(&m, 3, 1), "VideoButton→case1");
        assert_eq!(m.rt.tab_seq.selected_tab, Some(1));
        // SoundButton=case2。
        click_control(&mut m, 3, "SoundButton");
        assert!(dispatched(&m, 3, 2), "SoundButton→case2");
        assert_eq!(m.rt.tab_seq.selected_tab, Some(2));
        // tab 音效形（E-0120② tab 切换带音频应用调用）。
        assert!(m.rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::AudioCall {
                va: evtrt::targets::AUDIO_APPLY,
                arg: 0
            }
        )));
        assert_eq!(m.rt.mgr.current, Some(3), "tab 切换不切屏");
    }

    /// 初值 → 控件编辑 → OK 落盘 → 重进读回（E-0289⑤ 初值/ E-0121④ 写集
    /// /E-0120③ OK 刷盘序）。断言：用户编辑值 ↔ 控件态 ↔ 落盘值三者对应。
    #[test]
    fn options_edit_ok_persist_and_reenter_readback() {
        if !corpus_ready() {
            println!("SKIP options_edit_ok: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        open_options(&mut m);
        // ① 构建尾初值（E-0289⑤ 读数）：复选 0x1a=1、滑条 0x1b=40。
        assert_eq!(m.rt.ok_values.get(&0x1a).copied(), Some(1), "初值复选 0x1a");
        assert_eq!(
            m.rt.ok_values.get(&0x1b).copied(),
            Some(40),
            "初值滑条 0x1b"
        );
        assert_eq!(m.stored_int(0x1a), None, "未确认前零落盘");
        // ② 编辑：复选翻到 0（case0x06）、滑条设 55（case0x07）。
        assert!(m.edit_option_control(0x06, OptionsControlValue::One(0)));
        assert!(m.edit_option_control(0x07, OptionsControlValue::One(55)));
        assert_eq!(m.rt.ok_values.get(&0x1a).copied(), Some(0), "控件态已改");
        assert_eq!(m.rt.ok_values.get(&0x1b).copied(), Some(55));
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::ControlEdited {
                    screen: 3,
                    case: 0x06,
                    id: 0x1a,
                    value: 0
                }
            )),
            "ControlEdited 记账"
        );
        assert!(
            m.rt.log
                .iter()
                .any(|e| matches!(e, ActionEvent::PrefApplied { id: 0x1a, .. })),
            "编辑期应用（FUN_6f023310 逐 id 形）"
        );
        // 编辑**不落盘**（Cancel 可恢复的前提；任务档未决②）。
        assert!(
            !m.rt
                .log
                .iter()
                .any(|e| matches!(e, ActionEvent::PrefWritten { id: 0x1a, .. })),
            "编辑期零 PrefWritten"
        );
        assert_eq!(m.stored_int(0x1a), None, "编辑期零落盘");
        // 原版 `COptionsMenu::slot55` 初始禁用 OKButton；先点 SoundButton（case2 前缀 `vt+0x10c(1)`）启用。
        click_control(&mut m, 3, "SoundButton");
        // ③ OK（case0x3）→ 写集刷盘 + 延迟 +0x180=2 → 切回 MM。
        click_control(&mut m, 3, "OKButton");
        assert!(dispatched(&m, 3, 3), "OKButton→case3");
        assert!(
            m.rt.log
                .iter()
                .any(|e| matches!(e, ActionEvent::PrefWritten { id: 0x1a, value: 0 })),
            "OK 写 0x1a=0"
        );
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::PrefWritten {
                    id: 0x1b,
                    value: 55
                }
            )),
            "OK 写 0x1b=55"
        );
        assert_eq!(m.stored_int(0x1a), Some(0), "落盘 0x1a=0");
        assert_eq!(m.stored_int(0x1b), Some(55), "落盘 0x1b=55");
        assert_eq!(m.rt.mgr.current, Some(2), "OK→case0x16→MainMenu");
        // ④ 重进读回：控件态=落盘值（重走 E-0289⑤ 装载体，读源=后端）。
        click_control(&mut m, 2, "OptionsButton");
        assert_eq!(m.rt.mgr.current, Some(3));
        assert_eq!(m.rt.ok_values.get(&0x1a).copied(), Some(0), "重进读回复选");
        assert_eq!(m.rt.ok_values.get(&0x1b).copied(), Some(55), "重进读回滑条");
    }

    /// Cancel=放弃修改（E-0121④ 条件重读+刷新）：控件态回存储值、零落盘、
    /// 尾段同 OK 目标（切回 MM）。
    #[test]
    fn options_edit_cancel_discards_and_zero_store() {
        if !corpus_ready() {
            println!("SKIP options_cancel: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        open_options(&mut m);
        // 先制造「已落盘」基线：编辑 0x1a=0 → 点 SoundButton 启用 OKButton → OK。
        assert!(m.edit_option_control(0x06, OptionsControlValue::One(0)));
        click_control(&mut m, 3, "SoundButton");
        click_control(&mut m, 3, "OKButton");
        assert_eq!(m.stored_int(0x1a), Some(0));
        // 重进 → 改成 1 → Cancel。
        click_control(&mut m, 2, "OptionsButton");
        assert_eq!(m.rt.mgr.current, Some(3));
        assert_eq!(m.rt.ok_values.get(&0x1a).copied(), Some(0), "重进=落盘值");
        assert!(m.edit_option_control(0x06, OptionsControlValue::One(1)));
        assert_eq!(m.rt.ok_values.get(&0x1a).copied(), Some(1), "改动生效");
        click_control(&mut m, 3, "CancelButton");
        assert!(dispatched(&m, 3, 4), "CancelButton→case4");
        // 回滚读（存储=0，控件态=1 → reapplied）。
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::RollbackRead {
                    id: 0x1a,
                    stored: 0,
                    reapplied: true
                }
            )),
            "回滚读+条件重读"
        );
        assert_eq!(
            m.rt.ok_values.get(&0x1a).copied(),
            Some(0),
            "控件态回存储值"
        );
        assert_eq!(m.stored_int(0x1a), Some(0), "Cancel 零落盘（仍为基线）");
        assert_eq!(m.rt.mgr.current, Some(2), "Cancel 尾段同 OK 目标");
    }

    /// E-0016 / E-0167② / E-0306 增补二：选项页入场三左子面板全隐、OKButton 初始禁用、
    /// 点击 tab 与 TopLeft 石板（`Options Morph (59)` → `Options Stand Alternate (60)`）
    /// 严格同步，且离开再重进时复位 `tab_seq` 防止二次点击命中 `NoOpSameTab` 锁死底板。
    #[test]
    fn options_entry_hides_left_panels_disables_ok_and_reentry_resets_tab_seq() {
        if !corpus_ready() {
            println!("SKIP options_left_panel_sync: corpus missing ({CORPUS})");
            return;
        }
        use crate::menuflow::cornerseq::{
            CornerSeqOrchestrator, FrameAction, LAYER_TOP_LEFT, LAYER_TOP_RIGHT,
        };
        use crate::menuflow::options_widgets::OPTIONS_PANEL_NAMES;
        use crate::mpq::{crypt::CryptTable, Archive};
        use crate::render::frameui::SLOT9_GUARD_VISIBLE_MASK;
        use crate::seqreq::MediaSeqMeta;

        let mut m = assemble_menu();
        let crypt = CryptTable::new();
        let mut arc =
            Archive::open(&std::path::Path::new(CORPUS).join("War3x.mpq")).expect("open War3x.mpq");
        let tl_bytes = arc
            .read_file(
                &crypt,
                b"UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx",
            )
            .expect("read TopLeftPanel-Expansion.mdx");
        let tr_bytes = arc
            .read_file(
                &crypt,
                b"UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx",
            )
            .expect("read TopRightPanel-Expansion.mdx");
        let tl_model = crate::model::parse(&tl_bytes).expect("parse TL mdx");
        let tr_model = crate::model::parse(&tr_bytes).expect("parse TR mdx");
        let mut orch = CornerSeqOrchestrator::new(
            MediaSeqMeta::from_model(&tl_model),
            MediaSeqMeta::from_model(&tr_model),
        );

        let panel_hidden = |m: &MenuRuntime| -> [bool; 3] {
            OPTIONS_PANEL_NAMES.map(|nm| {
                let fid = m.rt.mgr.arena.find_child(nm).expect("options panel");
                (m.rt.mgr.arena.body(fid).flags_c & SLOT9_GUARD_VISIBLE_MASK) != 0
            })
        };

        // 1. 进入屏 3：未选 tab，三面板全隐，OKButton 禁用，TopLeft 进 Options Birth(56)→Stand(57)。
        open_options(&mut m);
        assert_eq!(m.rt.tab_seq.selected_tab, None);
        assert_eq!(m.options_widgets.as_ref().unwrap().active_tab, None);
        assert_eq!(panel_hidden(&m), [true, true, true], "入场三面板全隐");
        {
            let slot3 = m.slots[3].as_ref().expect("slot3");
            let ui_scale = m.host.c[3] / 0.8;
            let ow = m.options_widgets.as_mut().unwrap();
            let ov =
                ow.build_render_overlay(&m.rt.mgr.arena, &slot3.tree, slot3.root, m.host, ui_scale);
            assert!(
                ov.editbox_text.is_none(),
                "未选 tab 时不发射 GamePortEditBox 文字叠层"
            );
        }
        let (acts, _) = orch.frame_sync_window(
            &mut m.rt.mgr,
            m.rt.tab_seq.selected_tab,
            false,
            [false, false],
        );
        assert_eq!(acts[0], FrameAction::Switch(56), "TopLeft Options Birth");
        assert_eq!(acts[1], FrameAction::Switch(56), "TopRight Options Birth");
        let (acts, _) = orch.frame_sync_window(
            &mut m.rt.mgr,
            m.rt.tab_seq.selected_tab,
            false,
            [true, true],
        );
        assert_eq!(acts[0], FrameAction::Switch(57), "TopLeft Options Stand");
        assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(57));
        assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(57));

        // 未选 tab 时 OKButton 被 slot55 vt+0x10c(0) 禁用：点击被拒，仍留屏 3。
        let fired_before = m.tally.fired;
        click_control(&mut m, 3, "OKButton");
        assert_eq!(m.rt.mgr.current, Some(3), "未选 tab 点 OKButton 不切屏");
        assert_eq!(
            m.tally.fired, fired_before,
            "未选 tab 点 OKButton 应被禁用门拒绝（不计 fired）"
        );
        assert!(!dispatched(&m, 3, 3), "未选 tab 不分发 OKButton case3");

        // 2. 点击 GameplayButton → GameplayPanel 显现 + OKButton 启用 + TopLeft 切 Options Morph(59)→Stand Alternate(60)。
        click_control(&mut m, 3, "GameplayButton");
        assert_eq!(m.rt.tab_seq.selected_tab, Some(0));
        assert_eq!(m.options_widgets.as_ref().unwrap().active_tab, Some(0));
        assert_eq!(
            panel_hidden(&m),
            [false, true, true],
            "仅 GameplayPanel 显现"
        );
        let (acts, _) = orch.frame_sync_window(
            &mut m.rt.mgr,
            m.rt.tab_seq.selected_tab,
            false,
            [false, false],
        );
        assert_eq!(
            acts[0],
            FrameAction::Switch(59),
            "点 tab 后 TopLeft 播 Options Morph(59) 降落左侧石板"
        );
        let (acts, _) = orch.frame_sync_window(
            &mut m.rt.mgr,
            m.rt.tab_seq.selected_tab,
            false,
            [true, false],
        );
        assert_eq!(
            acts[0],
            FrameAction::Switch(60),
            "Options Morph 完播切 Options Stand Alternate(60)"
        );

        // 3. Cancel 回主菜单 → 二次重进 Options：必须复位 selected_tab=None、三面板复隐、OKButton 复禁。
        click_control(&mut m, 3, "CancelButton");
        assert_eq!(m.rt.mgr.current, Some(2));
        let _ = orch.frame_sync_window(
            &mut m.rt.mgr,
            m.rt.tab_seq.selected_tab,
            false,
            [false, false],
        );
        click_control(&mut m, 2, "OptionsButton");
        assert_eq!(m.rt.mgr.current, Some(3));
        assert_eq!(m.rt.tab_seq.selected_tab, None, "重进必须复位 selected_tab");
        assert_eq!(m.options_widgets.as_ref().unwrap().active_tab, None);
        assert_eq!(panel_hidden(&m), [true, true, true], "重进三面板复隐");
        let (acts, _) = orch.frame_sync_window(
            &mut m.rt.mgr,
            m.rt.tab_seq.selected_tab,
            false,
            [false, false],
        );
        assert_eq!(acts[0], FrameAction::Switch(56), "重进 TopLeft 回 Birth");

        // 重进后再次点击同一 tab（GameplayButton）不得被 NoOpSameTab 吞掉，须重新落板且启用 OKButton。
        click_control(&mut m, 3, "GameplayButton");
        assert_eq!(m.rt.tab_seq.selected_tab, Some(0));
        assert_eq!(panel_hidden(&m), [false, true, true]);
        let (acts, _) = orch.frame_sync_window(
            &mut m.rt.mgr,
            m.rt.tab_seq.selected_tab,
            false,
            [false, false],
        );
        assert_eq!(
            acts[0],
            FrameAction::Switch(59),
            "重进后再点 GameplayButton 须重新触发 Options Morph(59)"
        );
        click_control(&mut m, 3, "OKButton");
        assert!(dispatched(&m, 3, 3), "选 tab 后 OKButton 启用并分发 case3");
        assert_eq!(m.rt.mgr.current, Some(2), "OKButton 切回 MainMenu");
    }

    /// 五模式入口（MM→SP→五钮→目标屏）：真实坐标点击 + 入场定时器回投链
    /// （E-0122② 模式 id / E-0270③ case0x1a 消费）。验收矩阵「正常入口可达」列。
    #[test]
    fn page_matrix_mode_entries_reach_targets() {
        if !corpus_ready() {
            println!("SKIP page_matrix_entries: corpus missing ({CORPUS})");
            return;
        }
        // (SP 钮名, 目标屏)：E-0122② MODE_IDS 值即屏枚举。
        let cases = [
            ("CampaignButton", 7u8),
            ("LoadSavedButton", 14),
            ("ViewReplayButton", 13),
            ("SkirmishButton", 5),
            ("CustomCampaignButton", 6),
        ];
        for (name, target) in cases {
            let mut m = assemble_menu();
            open_single_player(&mut m);
            // 模式钮写入 +0x2c0，随后推进墙钟至 0x1a 到期（0.666s）→ SetScreen([+0x2c0])。
            click_control(&mut m, 4, name);
            assert_eq!(m.pump_case_timers(1.0), 1);
            assert_eq!(
                m.rt.mgr.current,
                Some(target),
                "{name} → 屏 {target}（模式 id=屏枚举）"
            );
        }
    }

    /// MM→SP 入口（延迟写 4 + 入场布防）。
    fn open_single_player(m: &mut MenuRuntime) {
        to_main_menu(m);
        click_control(m, 2, "SinglePlayerButton");
        assert_eq!(m.rt.mgr.current, Some(4), "SinglePlayerButton → 屏 4");
    }

    /// 五页返回路（验收矩阵「返回可用」列）：
    /// - 已证直切目标：CustomCampaign/LoadSaved/ViewReplay Cancel → 屏 4
    ///   （`FUN_6f2e41c0(4)`/`FUN_6f2e4290(4)`/`FUN_6f2e4650(4)`，E-0123/E-0125）；
    /// - SP Cancel → 模式 id 2 → case0x1a → 屏 2（E-0122②）；
    /// - Campaign Back 走两跳定时器（`0x13` +0.2s → `0x15` 0.667s），单次点击未推进墙钟时不直切。
    #[test]
    fn page_matrix_returns_are_routed_or_registered() {
        if !corpus_ready() {
            println!("SKIP page_matrix_returns: corpus missing ({CORPUS})");
            return;
        }
        // 直切族三页：Cancel → 屏 4。
        for (mode, page) in [
            ("CustomCampaignButton", 6u8),
            ("LoadSavedButton", 14),
            ("ViewReplayButton", 13),
        ] {
            let mut m = assemble_menu();
            open_single_player(&mut m);
            click_control(&mut m, 4, mode);
            assert_eq!(m.pump_case_timers(1.0), 1);
            assert_eq!(m.rt.mgr.current, Some(page));
            click_control(&mut m, page, "CancelButton");
            assert_eq!(m.rt.mgr.current, Some(4), "{mode} 页 Cancel → SP");
        }
        // SP Cancel（case0x6 → FUN_6f2e4580(2) → case0x1a 到期）→ MM。
        let mut m = assemble_menu();
        open_single_player(&mut m);
        click_control(&mut m, 4, "CancelButton");
        assert_eq!(m.pump_case_timers(1.0), 1);
        assert_eq!(m.rt.mgr.current, Some(2), "SP Cancel → MainMenu");
        // Campaign Back：点击只布防 tag 0x13（未推进墙钟停留屏 7）。
        let mut m = assemble_menu();
        open_single_player(&mut m);
        click_control(&mut m, 4, "CampaignButton");
        assert_eq!(m.pump_case_timers(1.0), 1);
        assert_eq!(m.rt.mgr.current, Some(7));
        click_control(&mut m, 7, "BackButton");
        assert!(dispatched(&m, 7, 0x00), "Campaign BackButton case0 已分发");
        assert_eq!(
            m.rt.mgr.current,
            Some(7),
            "Campaign BackButton 单击仅布防 0x13 不直切"
        );
        let mut m = assemble_menu();
        open_single_player(&mut m);
        click_control(&mut m, 4, "SkirmishButton");
        assert_eq!(m.pump_case_timers(1.0), 1);
        assert_eq!(m.rt.mgr.current, Some(5));
        click_control(&mut m, 5, "CancelButton");
        assert!(
            dispatched(&m, 5, 0x0c),
            "Skirmish CancelButton case0xc 已分发"
        );
        assert_eq!(
            m.rt.mgr.current,
            Some(4),
            "Skirmish Cancel → SP（e0286b：FUN_6f2c8cd0 门→FUN_6f2e45e0(4) 直切族第四员）"
        );
    }

    /// LAN 按钮两支（E-0271①）：失败=投递 {5}→MM case0x15；成功=会话挂接
    /// （后继网络消息族 Pending，不伪造切屏）。
    #[test]
    fn lan_button_failure_and_success_branches() {
        if !corpus_ready() {
            println!("SKIP lan_branches: corpus missing ({CORPUS})");
            return;
        }
        // 失败支（显式置门 Failed；E-0323 起装配默认 Attached）。
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        m.rt.lan_gate = crate::glue::lansession::LanGate::Failed;
        click_control(&mut m, 2, "LocalAreaNetworkButton");
        assert!(dispatched(&m, 2, 3), "LAN 按钮 case3");
        assert!(
            m.rt.log
                .iter()
                .any(|e| matches!(e, ActionEvent::DialogStackPushed { .. })),
            "对话框栈 push（FUN_6f2b3110）"
        );
        assert!(
            m.rt.log
                .iter()
                .any(|e| matches!(e, ActionEvent::LanSessionGen { attached: false })),
            "会话生成失败支"
        );
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::NetEventDelivered {
                    screen: 2,
                    case: 0x15,
                    kind: 5
                }
            )),
            "失败投递落 MM case0x15 kind=5"
        );
        assert_eq!(m.rt.mgr.current, Some(2), "失败支停留 MM（回退弹窗面）");
        // 成功支：门=Attached（显式输入；FUN_6f840080 判定未证）。
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        m.rt.lan_gate = crate::glue::lansession::LanGate::Attached;
        click_control(&mut m, 2, "LocalAreaNetworkButton");
        assert!(
            m.rt.log
                .iter()
                .any(|e| matches!(e, ActionEvent::LanSessionGen { attached: true })),
            "会话挂接支"
        );
        assert!(
            !m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::NetEventDelivered {
                    case: 0x15,
                    kind: 5,
                    ..
                }
            )),
            "成功支无失败投递"
        );
        assert_eq!(
            m.rt.mgr.current,
            Some(8),
            "TCPN 挂接成功后自动投递 case0x1c(kind=1)→延迟切屏 8 LocalMultiplayerJoin（E-0323 C1）"
        );
    }

    /// 装载屏调用链（CLoading 槽3 三分支 + 槽55 预算算式；E-0271③④ /
    /// E-0238⑦）：切入 screen 1 → 运行期懒建 → 队列 2 的幂推进 → 等待 →
    /// 耗尽满标度+完成 → 早退失败支 → 完成体直达。
    ///
    /// 入口说明（任务档阻塞项）：**装载请求方链未建模**（地图/存档装载体
    /// `FUN_6f2d8880` 族与装载文本源未接），本测试以真实切屏入口
    /// （`switch_with_audio(1)`=SetScreen 状态机同源）+ 显式输入驱动泵，
    /// 覆盖泵执行面；「用户如何走到装载屏」不在本窗可证域。
    #[test]
    fn loading_screen_chain_queue_budget_completion() {
        use crate::glue::loadingpump::LoadingEvent;
        if !corpus_ready() {
            println!("SKIP loading_chain: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        m.switch_with_audio(1, "loading-test-entry");
        assert_eq!(m.rt.mgr.current, Some(1), "真切屏入口进入装载屏");
        let rt = m.loading.as_ref().expect("切入即懒建装载运行期");
        assert!(
            (rt.budget - 3.0).abs() < 1e-6,
            "空文本 basis=3.0（E-0238⑦；文本源接线的阻塞登记见任务档）"
        );
        // ① 装载请求登记（E-0338 类型化链：记录入 load_request＋GameStart
        // 观察者布防；EV2 事实⑬ 后 `+0x1d0` 只收就绪槽号口径不变）。
        assert!(
            m.loading_request_chain(crate::glue::loadingpump::LoadRequestRecord {
                map_path: "Maps\\Test.w3x".into(),
                flags: crate::game_session::PLAY_REQUEST_GATE_BIT,
                adv_flags: 0,
            })
        );
        let rt = m.loading.as_ref().unwrap();
        assert_eq!(
            rt.load_request.as_ref().map(|r| r.map_path.as_str()),
            Some("Maps\\Test.w3x"),
            "装载请求记录在案"
        );
        assert!(
            rt.game_start_observer_armed,
            "GameStart 观察者布防（E-0338 G2）"
        );
        // ② 装载中且余量>0 → 等待支（不完成）。
        m.loading.as_mut().unwrap().loading_active = true;
        m.loading.as_mut().unwrap().last_time = 0.0;
        assert!(m.pump_loading_tick(1.0, true, 0));
        assert!(
            m.loading
                .as_ref()
                .unwrap()
                .log
                .iter()
                .any(|e| matches!(e, LoadingEvent::BudgetWait { .. })),
            "预算等待支"
        );
        assert!(!m.loading.as_ref().unwrap().completed);
        // ③ 预算耗尽 → 满标度+完成体（TimerDisarmed→FullScale→Completed）。
        assert!(m.pump_loading_tick(10.0, true, 0));
        let rt = m.loading.as_ref().unwrap();
        assert!(rt.completed, "完成事件");
        let tail: Vec<_> = rt.log.iter().rev().take(3).collect();
        assert!(matches!(tail[0], LoadingEvent::Completed));
        assert!(matches!(tail[1], LoadingEvent::FullScaleSubmitted));
        assert!(matches!(tail[2], LoadingEvent::TimerDisarmed));
        // ④ 失败返回形：`+0x168==4` 早退（注销后零完成）。
        m.enter_loading_screen(0);
        assert!(m.pump_loading_tick(0.0, true, 4));
        let rt = m.loading.as_ref().unwrap();
        assert!(matches!(rt.log.last(), Some(LoadingEvent::BudgetEarlyExit)));
        assert!(!rt.completed, "早退支不置完成（失败返回）");
        // ⑤ 完成体直达（case2）：装载中=单投满标度。
        m.enter_loading_screen(0);
        m.loading.as_mut().unwrap().loading_active = true;
        assert!(m.loading_complete());
        let rt = m.loading.as_ref().unwrap();
        assert!(rt.completed);
        assert_eq!(
            rt.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            1,
            "case2 直达=单投"
        );
    }

    /// 编辑通道拒收面：通道外 case/错形载荷/非 Options 屏=结构化拒绝，零状态变更。
    #[test]
    fn options_edit_channel_rejects_out_of_domain() {
        if !corpus_ready() {
            println!("SKIP options_edit_reject: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        assert!(
            !m.edit_option_control(0x06, OptionsControlValue::One(0)),
            "MM 屏编辑拒收"
        );
        open_options(&mut m);
        let before: Vec<(u32, i32)> = m.rt.ok_values.iter().map(|(k, v)| (*k, *v)).collect();
        assert!(
            !m.edit_option_control(0x03, OptionsControlValue::One(1)),
            "OK 非编辑 case"
        );
        // 档位派生域校验（w37 判读收口：FUN_6f298fe0 档外 no-op 形=拒收）。
        assert!(
            !m.edit_option_control(0x0e, OptionsControlValue::One(9)),
            "档位域外"
        );
        let after: Vec<(u32, i32)> = m.rt.ok_values.iter().map(|(k, v)| (*k, *v)).collect();
        assert_eq!(before, after, "拒收零状态变更");
    }

    /// Options 直发控件**坐标命中映射**（w37 第 1 轮判读收口：
    /// `BIND_TABLES` 12→13 屏扩表后鼠标准入=槽55 表 14 行——复选点击
    /// 翻转/滑条原值应用/菜单档位派生；与通道入口双入口并存）。
    ///
    /// 证据链：e0167d 注册段 asm（字段×payload）×E-0167② 36 字段名表 ×
    /// e116a case 体（apply id+FUN_6f298fe0 档位派生）×E-0009 注册名表。
    #[test]
    fn options_direct_controls_click_hit_mapping() {
        if !corpus_ready() {
            println!("SKIP options_click_map: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        open_options(&mut m);
        // ① 复选点击语义=先翻转后应用（E-0289⑤ 选中/反选原语对×e116a case6 体：
        // music 0x1a 初值 1 → 翻 0）。面板子树真矩形 e2e=布局缺口阻塞（TEXT
        // 帧自适应尺寸未建模——SoundOptionsTitle w/h=None 断链，归 render
        // 布局窗沿留），故点击组合证走 options_control_click×dispatch_case
        // （与鼠标链 consume_click 内同一组合：前置翻转→fire→槽3）。
        assert_eq!(m.rt.ok_values.get(&0x1a).copied(), Some(1), "初值 music=1");
        assert_eq!(m.rt.options_control_click("MusicCheckBox"), Some(0x06));
        m.rt.dispatch_case(3, 0x06, 0);
        assert!(dispatched(&mut m, 3, 0x06), "MusicCheckBox→case6");
        assert_eq!(m.rt.ok_values.get(&0x1a).copied(), Some(0), "点击翻转 1→0");
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::ControlEdited {
                    screen: 3,
                    case: 0x06,
                    id: 0x1a,
                    value: 0
                }
            )),
            "点击翻转记账"
        );
        assert!(
            m.rt.log
                .iter()
                .any(|e| matches!(e, ActionEvent::PrefApplied { id: 0x1a, .. })),
            "编辑即应用（FUN_6f023310(0x1a, 新态)）"
        );
        // 再点翻回 1（翻转门双向）。
        assert_eq!(m.rt.options_control_click("MusicCheckBox"), Some(0x06));
        m.rt.dispatch_case(3, 0x06, 0);
        assert_eq!(m.rt.ok_values.get(&0x1a).copied(), Some(1), "再点翻转 0→1");
        // ② 滑条点击=原值应用（sfxvolume 0x1d 初值 100；拖动面未建模注记）。
        assert_eq!(m.rt.options_control_click("SoundVolumeSlider"), Some(0x09));
        m.rt.dispatch_case(3, 0x09, 0);
        assert!(dispatched(&mut m, 3, 0x09), "SoundVolumeSlider→case9");
        assert!(
            m.rt.log
                .iter()
                .any(|e| matches!(e, ActionEvent::PrefApplied { id: 0x1d, .. })),
            "滑条原值应用"
        );
        // 非直发控件名=None（tab 钮非编辑域——不翻转不误触）。
        assert_eq!(m.rt.options_control_click("GameplayButton"), None);
        // ③ 菜单档位派生（texquality 8 初值 1 → {9 miplevel=0,10 texcolordepth=0x10}）。
        assert_eq!(
            m.rt.ok_values.get(&8).copied(),
            Some(1),
            "初值 texquality=1"
        );
        // 菜单控件无前置控件行为（点击直发 case——选择变化归通道/OK 面）。
        assert_eq!(m.rt.options_control_click("TextureQualityMenu"), None);
        m.rt.dispatch_case(3, 0x0e, 0);
        assert!(dispatched(&mut m, 3, 0x0e), "TextureQualityMenu→case0xe");
        let n9 =
            m.rt.log
                .iter()
                .filter(|e| matches!(e, ActionEvent::PrefApplied { id: 9, .. }))
                .count();
        let n10 =
            m.rt.log
                .iter()
                .filter(|e| matches!(e, ActionEvent::PrefApplied { id: 10, .. }))
                .count();
        assert_eq!((n9, n10), (1, 1), "档 1 派生 {{9,10}} 各一投");
        // 通道入口改档 2（ControlEdited 记 id=8 选择值）→ 点击同派生 (0,0x20)。
        assert!(m.edit_option_control(0x0e, OptionsControlValue::One(2)));
        assert_eq!(m.rt.ok_values.get(&8).copied(), Some(2), "通道改档 2");
        m.rt.dispatch_case(3, 0x0e, 0);
        let n10b =
            m.rt.log
                .iter()
                .filter(|e| matches!(e, ActionEvent::PrefApplied { id: 10, .. }))
                .count();
        assert_eq!(n10b, 3, "点击两次+通道一次=三投（双入口并存）");
        // ④ 命中面宽=14 行（五名钮+九直发）：顶层 tab 钮真矩形 e2e 维持
        //（面板子树真矩形归布局窗解锁后补）。
        click_control(&mut m, 3, "GameplayButton");
        assert!(dispatched(&mut m, 3, 0), "tab 钮命中维持");
    }

    /// Campaign BackButton 两跳返回链（w37 R3·E-0286b×E-0191×E-0270②）：
    /// case0=mode 写+arm tag0x13 → 拆卸支 arm tag0x15 → case0x15 直切
    /// （目标=(教程旗!=0)*2+4 缺省 4）——Campaign 返回可用 ⛔→✅。
    #[test]
    fn campaign_back_button_two_hop_return() {
        if !corpus_ready() {
            println!("SKIP campaign_back: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        to_main_menu(&mut m);
        // 入 SP（延迟写 4+入场布防 0x1a=0.666s）→点 Campaign（mode 7）→推进墙钟到期切 7。
        click_control(&mut m, 2, "SinglePlayerButton");
        assert_eq!(m.rt.mgr.current, Some(4));
        click_control(&mut m, 4, "CampaignButton");
        assert!(
            m.rt.log
                .iter()
                .any(|e| matches!(e, ActionEvent::ModeSelected { id: 7 })),
            "模式钮写 +0x2c0=7"
        );
        assert_eq!(m.pump_case_timers(1.0), 1);
        assert_eq!(m.rt.mgr.current, Some(7), "0x1a 到期→Campaign 屏");
        // BackButton（t=1.0）：不即切——mode 写+arm tag0x13（0.0 + 0.2 = 0.2s，deadline=1.2s）。
        click_control(&mut m, 7, "BackButton");
        assert!(dispatched(&m, 7, 0x00), "BackButton case0 分发");
        assert_eq!(m.rt.mgr.current, Some(7), "case0 不直切（-1 延迟路）");
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::TimerArmed { screen: 7, tag: 0x13, site_va, armed_duration, .. }
                    if *site_va == crate::glue::cases::skirmish::campaign_back::CALLEE
                        && (*armed_duration - 0.2).abs() < 1e-6
            )),
            "arm tag0x13（FUN_6f2ee7a0(-1) 布防站，显式 +0.2s）"
        );
        // 未到 t=1.2s 不触发。
        assert_eq!(m.pump_case_timers(1.19), 0);
        assert!(!dispatched(&m, 7, 0x13), "未到 1.2s 不回投 0x13");
        // 第一跳到期（t=1.25s）：0x13 拆卸支清 mode 域并布防 tag0x15（角层 Birth=0.667s，deadline=1.917s）。
        assert_eq!(m.pump_case_timers(1.25), 1);
        assert!(dispatched(&m, 7, 0x13), "tag0x13 墙钟回投（拆卸支）");
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::TimerArmed { screen: 7, tag: 0x15, site_va, armed_duration, .. }
                    if *site_va == crate::glue::cases::skirmish::campaign_back::MISSION_GATE
                        && (*armed_duration - 0.667).abs() < 1e-3
            )),
            "拆卸支 arm tag0x15（E-0191 −1 分支，角层 Birth 0.667s）"
        );
        assert!(!m.rt.campaign_back_armed, "mode 域已清（拆卸支消费）");
        assert_eq!(m.pump_case_timers(1.90), 0, "t=1.90s < 1.917s 仍未到期");
        assert_eq!(m.rt.mgr.current, Some(7));
        // 第二跳到期（t=2.0s）：case0x15 直切 SP（缺省教程旗=false 支目标 4）。
        assert_eq!(m.pump_case_timers(2.0), 1);
        assert!(dispatched(&m, 7, 0x15), "tag0x15 回投");
        assert_eq!(m.rt.mgr.current, Some(4), "FUN_6f2e4170((教程旗!=0)*2+4)→4");
    }

    /// Skirmish 地图列表合成扫描源（`Maps\FrozenThrone` 两图；生产=散文件树
    /// read_dir——语料 Maps 树=空重打包，M17 注记同款承载）。
    fn inject_skirmish_scan(m: &mut MenuRuntime) {
        if let Some(ml) = m.map_list.as_mut() {
            ml.set_scan(Box::new(|rel: &str| {
                let norm = rel.replace('\\', "/").trim_end_matches('/').to_string();
                if norm.ends_with("Maps/FrozenThrone") {
                    Ok(vec![
                        ("(4)LostTemple.w3x".to_string(), false),
                        ("(8)ScorchedEarth.w3x".to_string(), false),
                    ])
                } else {
                    Ok(Vec::new())
                }
            }));
        }
    }

    /// Skirmish Play→装载屏真实入口（w37 R3·E-0229 面2 链尾+e0212j 启动体）：
    /// case0x0b→地图门（选中非空）→route LoadEntryRequested→pump 统一切屏 1
    /// +CLoading 懒建+队列种子+**Play 请求登记**（`FUN_6f2d8970` 载荷面→
    /// `play_handoff`）——Loading「正常入口可达」⛔→✅；预算文本源=装载请求
    /// 载荷域沿留。地图门拒分支另测
    /// `skirmish_play_map_gate_rejects_without_selection`。
    #[test]
    fn skirmish_play_enters_loading_screen() {
        if !corpus_ready() {
            println!("SKIP skirmish_play: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        // 合成扫描源+偏好串（地图门需要非空选中——E-0229 面2⑤ FUN_6f292200）。
        inject_skirmish_scan(&mut m);
        let map_rel = r"Maps\FrozenThrone\(8)ScorchedEarth.w3x";
        m.rt.prefs.write_text(0x43, Some(map_rel));
        to_main_menu(&mut m);
        click_control(&mut m, 2, "SinglePlayerButton");
        assert_eq!(m.rt.mgr.current, Some(4));
        click_control(&mut m, 4, "SkirmishButton");
        assert_eq!(m.pump_case_timers(1.0), 1);
        assert_eq!(m.rt.mgr.current, Some(5), "SP→Skirmish");
        assert!(
            m.map_list
                .as_ref()
                .unwrap()
                .browser
                .has_valid_map_selection(),
            "偏好回选成立（地图门输入面，E-0316③/E-0317②）"
        );
        // Play：route 面 LoadEntryRequested→pump 消费（启动体尾 SetScreen(1)）。
        click_control(&mut m, 5, "PlayGameButton");
        assert!(dispatched(&mut m, 5, 0x0b), "PlayGameButton case0x0b");
        assert_eq!(
            m.rt.mgr.current,
            Some(1),
            "启动体 FUN_6f2848d0→SetScreen(1)"
        );
        let loading = m.loading.as_ref().expect("CLoading 懒建");
        let req = loading.load_request.as_ref().expect("装载请求记录在案");
        assert_eq!(
            req.map_path, map_rel,
            "装载请求记录 = 选中项路径（E-0338 类型化链）"
        );
        assert_eq!(
            req.flags,
            crate::game_session::PLAY_REQUEST_GATE_BIT,
            "请求记录 flags=门位 0x200（E-0229 面2⑤）"
        );
        assert!(
            loading.game_start_observer_armed,
            "GameStart 观察者布防（E-0338 G2 键 0x4009007e→启动体）"
        );
        assert!(
            (3.0..=300.0).contains(&loading.budget),
            "预算算式空集 basis=3.0（文本源沿留）"
        );
        // Play 请求登记（`FUN_6f2d8970` 载荷具名形；一次 Play 恰一次——E-0229
        // 面2⑤；通道段折并=game_session::from_play_request 消费位）。
        let handoff = m.play_handoff.as_ref().expect("Play 请求登记在案");
        assert_eq!(
            handoff.request.map_path.to_string_lossy(),
            map_rel,
            "请求 +0x14 路径=选中项全路径（FUN_6f29be90 面）"
        );
        assert_eq!(
            handoff.request.flags,
            crate::game_session::PLAY_REQUEST_GATE_BIT,
            "请求 +0xc=param_3（门位 0x200=档内路径探测形——E-0229 面2⑤）"
        );
        assert!(handoff.request.gate_bit());
        assert_eq!(
            handoff.adv_flags,
            0x600 | 0x40 | 0x30 | 0x8,
            "随行旗标=FUN_6f2c1510 打包器产物：LockTeams 0x600+TeamsTogether 0x40\
             +(+0x198 菜单 idx0→0x30〔E-0321① 勘正=ObserversMenu〕)+(+0x19c 菜单 \
             idx0→0x8〔=MapVisibility〕)；注意 0x648（ADV_OPT_DEFAULT_FLAGS）=引擎\
             默认旗标寄存器值（FUN_6f2e5de0），非打包器产物"
        );
        // 预算 tick 到完成（会话装载=false 支：耗尽→满标度+完成通知）。
        let done = m.pump_loading_tick(10.0, false, 0);
        assert!(done, "装载完成（E-0271④ 满标度+完成体）");
        assert!(
            m.rt.mgr.log.iter().any(|e| matches!(
                e,
                crate::glue::screenmgr::ScreenEvent::Ext(
                    crate::glue::screenmgr::ExtEvent::LoadEntryRequested {
                        screen: 5,
                        code: 0x0b
                    }
                )
            )),
            "入口请求事件在案"
        );
    }

    /// Play 地图门拒分支（E-0229 面2⑤ 失败尾）：无选中→`FUN_6f292200` 失败
    /// →取串 FUN_6f090b00(0x200)+错误框 FUN_6f29e8f0(0,0,0,4,1)，无启动体面
    /// ——不切屏 1、不建装载运行态、不登记请求（停留屏 5）。
    #[test]
    fn skirmish_play_map_gate_rejects_without_selection() {
        if !corpus_ready() {
            println!("SKIP skirmish_play_gate: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        // 偏好串空→懒装载跳过（MAPLIST-SKIP）→列表空无选中（地图门输入=∅）。
        to_main_menu(&mut m);
        click_control(&mut m, 2, "SinglePlayerButton");
        click_control(&mut m, 4, "SkirmishButton");
        assert_eq!(m.pump_case_timers(1.0), 1);
        assert_eq!(m.rt.mgr.current, Some(5));
        assert!(
            !m.map_list
                .as_ref()
                .unwrap()
                .browser
                .has_valid_map_selection(),
            "无选中（地图门拒输入面）"
        );
        click_control(&mut m, 5, "PlayGameButton");
        assert!(dispatched(&mut m, 5, 0x0b), "case0x0b 照常分发（route 面）");
        assert_eq!(
            m.rt.mgr.current,
            Some(5),
            "门拒：停留 Skirmish（失败尾=取串+错误框，无启动体）"
        );
        assert!(m.loading.is_none(), "无 CLoading 懒建");
        assert!(
            m.play_handoff.is_none(),
            "无请求登记（一次 Play 一次请求的拒绝侧）"
        );
    }

    /// 世界启动宿主（world_entry_e0231 `FullHost` 同面：全门放行+速率档 0；
    /// 仅 `WorldStartHost`——接缝测到 `begin_world` 终门为止）。
    #[derive(Default)]
    struct SeamWorldStartHost;

    impl crate::worldstart::WorldStartHost for SeamWorldStartHost {
        fn world_init(&mut self) -> bool {
            true
        }
        fn gate_flag(&mut self) -> bool {
            true
        }
        fn session_switch_reset(&mut self) -> bool {
            true
        }
        fn gate_0x104(&mut self) -> bool {
            true
        }
        fn mapset_ready(&mut self) -> bool {
            true
        }
        fn jass_session(&mut self, _arg: u32, _extras_ok: bool) -> bool {
            true
        }
        fn rate_idx_param(&mut self) -> u32 {
            0
        }
        fn probe_0210a0(&mut self) -> bool {
            true
        }
        fn cgameui_present(&mut self) -> bool {
            true
        }
        fn in_game_mode(&mut self) -> bool {
            true
        }
        fn gfx_adapter_ok(&mut self) -> bool {
            true
        }
        fn has_pending_result(&mut self) -> bool {
            false
        }
    }

    /// 接缝回归（正常入口第一处生产断点）：Main Menu→Single Player→Skirmish
    /// →选择已入语料的近战图〔war3.mpq 内 `(2)BootyBay.w3m` 提取承载——生产
    /// FS 扫描=散文件树，语料 Maps 树空重打包故以临时盘真档+合成扫描闭包对
    /// 合，M17 注记同款〕→Play→**请求登记→`LoadSession::from_play_request`
    /// （origin=MenuPlay）→`WorldEntryChain` 可观测状态**（E-0229 面2⑤⑧×
    /// E-0212 装载链×E-0231 刀5 接缝；组合根 game_client `main.rs` 同序）。
    #[test]
    fn menu_play_handoff_reaches_load_session_and_world_entry_chain() {
        use std::num::NonZeroUsize;
        use std::sync::atomic::{AtomicU32, Ordering};

        if !corpus_ready() {
            println!("SKIP menu_play_seam: corpus missing ({CORPUS})");
            return;
        }
        // Booty Bay 提取到临时盘（world_entry_e0231 同法；序号唯一防并行互踩）。
        static SEQ: AtomicU32 = AtomicU32::new(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let src = std::path::Path::new(CORPUS).join("war3.mpq");
        let mut archive = crate::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
        let crypt = crate::mpq::CryptTable::new();
        let blob = archive
            .read_file(&crypt, b"(2)BootyBay.w3m")
            .expect("BootyBay 提取失败");
        let tmp_root = std::env::temp_dir().join(format!("menu_play_seam_{seq}"));
        let maps_dir = tmp_root.join("Maps");
        std::fs::create_dir_all(&maps_dir).expect("临时 Maps 目录建");
        let map_abs = maps_dir.join("(2)BootyBay.w3m");
        std::fs::write(&map_abs, &blob).expect("临时容器写盘");
        let map_rel_pref = format!(r"{}\Maps\(2)BootyBay.w3m", tmp_root.display());

        let mut m = assemble_menu();
        // 合成扫描源（真档在临时盘；扫描闭包按绝对 scan_root 回条目——生产=
        // 散文件树 read_dir 同形）。
        let root_uri = tmp_root.display().to_string().replace('\\', "/");
        if let Some(ml) = m.map_list.as_mut() {
            ml.set_scan(Box::new(move |rel: &str| {
                let norm = rel.replace('\\', "/").trim_end_matches('/').to_string();
                if norm == format!("{root_uri}/Maps") {
                    Ok(vec![("(2)BootyBay.w3m".to_string(), false)])
                } else {
                    Ok(Vec::new())
                }
            }));
        }
        // 偏好串=临时盘绝对路径（装载/回选/选中全走真实链；引擎侧偏好域=安装
        // 根相对或绝对皆 Storm 解析域，E-0048——测试以绝对路径承载真档对合）。
        m.rt.prefs.write_text(0x43, Some(map_rel_pref.as_str()));

        // 菜单输入链（真实输入事件面：click_control=命中→槽3 分发同 bin 鼠标链）。
        to_main_menu(&mut m);
        click_control(&mut m, 2, "SinglePlayerButton");
        click_control(&mut m, 4, "SkirmishButton");
        assert_eq!(m.pump_case_timers(1.0), 1);
        assert_eq!(m.rt.mgr.current, Some(5), "SP→Skirmish（case0x1a 回投）");
        assert!(
            m.map_list
                .as_ref()
                .unwrap()
                .browser
                .has_valid_map_selection(),
            "真档回选成立（偏好全路径→FS 条目命中）"
        );
        click_control(&mut m, 5, "PlayGameButton");
        assert!(dispatched(&mut m, 5, 0x0b));
        assert_eq!(m.rt.mgr.current, Some(1), "启动体→SetScreen(1)");
        let handoff = m.play_handoff.take().expect("Play 请求登记");
        assert!(handoff.request.gate_bit(), "档内路径探测形（门位 0x200）");

        // 世界相位消费（组合根 game_client main.rs 同序；E-0229 面2⑧ 接缝）。
        let session = match crate::game_session::LoadSession::from_play_request(
            handoff.request,
            crate::game_session::LoadPolicy::default(),
        )
        .run()
        {
            crate::game_session::StartOutcome::Started(s) => s,
            other => panic!("Booty Bay Play 请求应成功入会话，得 {other:?}"),
        };
        assert_eq!(
            session.origin(),
            crate::game_session::LoadOrigin::MenuPlay { gate_bit: true },
            "装载来源=菜单 Play（两源可辨，E-0229 面2⑤）"
        );
        assert_eq!(
            session.hud_snapshot().map_name,
            "Booty Bay",
            "会话地图名（w3i 面）"
        );
        // 世界入口链（E-0231 刀5 接缝面；2 槽/本机槽 1——world_entry 同基线）。
        let mut chain =
            crate::world_entry::WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
        let mut host = SeamWorldStartHost;
        chain
            .begin_world(&mut host, true, 0, 0)
            .expect("世界启动编排过终门（FUN_6f1c5bb0 十三段）");
        assert_eq!(
            chain.chain_phase(),
            crate::world_entry::ChainPhase::WorldInitialized,
            "接缝可观测态：世界编排终门已过、走时门未开（WorldInitialized）"
        );
        let _ = std::fs::remove_dir_all(&tmp_root);
    }

    /// E-0338 载图正式入口 headless 验收（2026-12-10 载图 E2E 第三窗；消费窗零
    /// REA job）：真实输入链（boot→MM→SP→Skirmish→Play 点击）驱动正式入口
    /// （`menuflow/runtime.rs` Skirmish Play 块＝`FUN_6f2da110` 体消费面），
    /// 推进到已证实的加载与开战交接。不直调内部 helper 绕入口。
    ///
    /// 断言面（静态调用形状与产品 headless 观察分开记账，E-0338 G2/G3＋
    /// E-0229 面2⑤⑥⑦⑧＋E-0231 事实B＋E-0238⑦）：
    /// ① 产品 headless：类型化装载请求＋GameStart 观察者布防（事件序 登记→
    ///    布防→完成尾通知）＋SetScreen(1)＋就绪门装载侧（带门过、无
    ///    BandGateSavedGameSkipped——请求 +0xc 门位与 stat+0xa0 带门域分立）；
    /// ② 静态形状：单一键源（布防键≡通道键≡站点键 0x4009007e，桶 62）＋
    ///    本地路径三站（Register7e 0x6f2859ae→Slot55CompletionSend 0x6f2bd9a3→
    ///    InBodySelfSend 0x6f28490e）的通道派发目标恰为启动体 0x6f2848d0
    ///    （LoadSession::run 产品对应）；就绪门 handler 0x6f2847f0 在通道
    ///    （E-0231 事实B 开战提交衔接对合）；
    /// ③ 已证实的正常交接：handoff→from_play_request→run→Started（origin=
    ///    MenuPlay gate_bit=true）→WorldEntryChain::begin_world→WorldInitialized
    ///    （FUN_6f1c5bb0 十三段终门）。
    ///
    /// 沿留（e0338.md 未决项）：通道接口 vt 实现/TLS 身份、MM case0x16 fire、
    /// +0x610 生产值源（世界相位会话柄）、跨线程时序——均不建模不造。
    #[test]
    fn e0338_entry_skirmish_play_loadchain_acceptance() {
        use crate::game_session::loadchain::{
            register_session_panel, GameStartStationKind, GAME_START_KEY_STATIONS,
        };
        use crate::glue::loadingpump::{LoadingEvent, EVENT_KEY_GAME_START};
        use crate::glue::session_channel::{SessionChannel, KEY_READY_GATE};
        use std::num::NonZeroUsize;
        use std::sync::atomic::{AtomicU32, Ordering};

        if !corpus_ready() {
            println!("SKIP e0338_entry_accept: corpus missing ({CORPUS})");
            return;
        }
        // Booty Bay 提取到临时盘（menu_play_seam 同配方；序号唯一防并行互踩）。
        static SEQ: AtomicU32 = AtomicU32::new(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let src = std::path::Path::new(CORPUS).join("war3.mpq");
        let mut archive = crate::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
        let crypt = crate::mpq::CryptTable::new();
        let blob = archive
            .read_file(&crypt, b"(2)BootyBay.w3m")
            .expect("BootyBay 提取失败");
        let tmp_root = std::env::temp_dir().join(format!("e0338_entry_accept_{seq}"));
        let maps_dir = tmp_root.join("Maps");
        std::fs::create_dir_all(&maps_dir).expect("临时 Maps 目录建");
        let map_abs = maps_dir.join("(2)BootyBay.w3m");
        std::fs::write(&map_abs, &blob).expect("临时容器写盘");
        let map_rel_pref = format!(r"{}\Maps\(2)BootyBay.w3m", tmp_root.display());

        let mut m = assemble_menu();
        let root_uri = tmp_root.display().to_string().replace('\\', "/");
        if let Some(ml) = m.map_list.as_mut() {
            ml.set_scan(Box::new(move |rel: &str| {
                let norm = rel.replace('\\', "/").trim_end_matches('/').to_string();
                if norm == format!("{root_uri}/Maps") {
                    Ok(vec![("(2)BootyBay.w3m".to_string(), false)])
                } else {
                    Ok(Vec::new())
                }
            }));
        }
        m.rt.prefs.write_text(0x43, Some(map_rel_pref.as_str()));

        to_main_menu(&mut m);
        click_control(&mut m, 2, "SinglePlayerButton");
        click_control(&mut m, 4, "SkirmishButton");
        assert_eq!(m.pump_case_timers(1.0), 1);
        assert_eq!(m.rt.mgr.current, Some(5), "SP→Skirmish（case0x1a 回投）");
        assert!(
            m.map_list
                .as_ref()
                .unwrap()
                .browser
                .has_valid_map_selection(),
            "真档回选成立（偏好全路径→FS 条目命中）"
        );

        // 正式入口：Play 点击→case0x0b→启动体面（不直调 helper 绕入口）。
        click_control(&mut m, 5, "PlayGameButton");
        assert!(dispatched(&mut m, 5, 0x0b), "case0x0b 分发（route 面）");
        assert_eq!(m.rt.mgr.current, Some(1), "启动体→SetScreen(1)（装载屏）");

        // ① 产品 headless：类型化链＋布防＋事件序（登记→布防）。
        let rt = m.loading.as_ref().expect("切入即懒建装载运行期");
        let req = rt.load_request.as_ref().expect("类型化装载请求在案");
        assert!(
            req.map_path.ends_with("(2)BootyBay.w3m"),
            "请求路径=选中地图（+0x14 缓冲投影）：{}",
            req.map_path
        );
        assert_eq!(
            req.flags,
            crate::game_session::PLAY_REQUEST_GATE_BIT,
            "请求 +0xc=param_3 门位（E-0229 面2⑤；档内路径探测形）"
        );
        assert!(
            rt.game_start_observer_armed,
            "GameStart 观察者布防（E-0338 G2）"
        );
        let pos_of = |want: &LoadingEvent| {
            rt.log
                .iter()
                .position(|e| std::mem::discriminant(e) == std::mem::discriminant(want))
        };
        let pos_reg = pos_of(&LoadingEvent::LoadRequestRegistered).expect("登记事件");
        let pos_arm = pos_of(&LoadingEvent::GameStartObserverArmed).expect("布防事件");
        assert!(pos_reg < pos_arm, "事件序：登记→布防（尾面板段）");

        // 就绪门装载侧（E-0271 EV2 事实⑫ 带门）：新对局域 game_type_flags=0——
        // 带门过、带建、就绪观察者注册态成立；请求 0x200 门位（+0xc 域）不串
        // 带门输入域（stat+0xa0 bit9 存档局位）。
        assert!(rt.band.is_some(), "带门过（bit9=0）建带");
        assert!(rt.ready_observer_armed, "就绪观察者注册态（带门同门）");
        assert!(
            !rt.log
                .iter()
                .any(|e| matches!(e, LoadingEvent::BandGateSavedGameSkipped { .. })),
            "gate_bit 请求不触发存档局带门（两域分立）"
        );

        // 槽55 完成尾通知（显式输入；E-0338 G2 字节裁决 0x6f2bd9a3；+0x610
        // 生产值源=世界相位会话柄——接线沿留，本测以显式载荷承载）。
        m.loading.as_mut().unwrap().slot55_completion_notify(0x610);
        assert!(
            matches!(
                m.loading.as_ref().unwrap().log.last(),
                Some(LoadingEvent::GameStartNotified { payload: 0x610 })
            ),
            "完成尾末步通知 GameStart（E-0338 G2）"
        );

        // ② 静态形状：单一键源＋键站适用域（通道派发恰落启动体）。
        assert_eq!(EVENT_KEY_GAME_START, 0x4009_007e, "单一键源（单源钉）");
        let self_send = GAME_START_KEY_STATIONS
            .iter()
            .find(|s| s.kind == GameStartStationKind::InBodySelfSend)
            .expect("InBodySelfSend 站");
        assert_eq!(self_send.host, "FUN_6f2848d0", "InBodySelfSend 宿主=启动体");
        let start_body = 0x6f28_48d0;
        let mut ch = SessionChannel::new();
        register_session_panel(&mut ch, start_body);
        assert_eq!(
            ch.notify(EVENT_KEY_GAME_START, 0),
            vec![start_body],
            "通道 7e 派发目标恰为启动体（Register7e 注册→InBodySelfSend 宿主；域外站不入本地路径）"
        );
        assert_eq!(
            ch.notify(KEY_READY_GATE, 0),
            vec![0x6f28_47f0],
            "就绪门 handler 在通道（E-0231 事实B 开战提交衔接对合）"
        );

        // ③ 已证实的正常交接：handoff→from_play_request→run→Started→世界入口链
        //    （组合根 game_client main.rs 同序，E-0229 面2⑧ 接缝）。
        let handoff = m.play_handoff.take().expect("Play 请求登记");
        assert!(handoff.request.gate_bit(), "档内路径探测形（门位 0x200）");
        let session = match crate::game_session::LoadSession::from_play_request(
            handoff.request,
            crate::game_session::LoadPolicy::default(),
        )
        .run()
        {
            crate::game_session::StartOutcome::Started(s) => s,
            other => panic!("Booty Bay Play 请求应成功入会话，得 {other:?}"),
        };
        assert_eq!(
            session.origin(),
            crate::game_session::LoadOrigin::MenuPlay { gate_bit: true },
            "装载来源=菜单 Play（E-0229 面2⑤）"
        );
        let mut chain =
            crate::world_entry::WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
        let mut host = SeamWorldStartHost;
        chain
            .begin_world(&mut host, true, 0, 0)
            .expect("世界启动编排过终门（FUN_6f1c5bb0 十三段）");
        assert_eq!(
            chain.chain_phase(),
            crate::world_entry::ChainPhase::WorldInitialized,
            "开战交接可观测态：世界编排终门已过（WorldInitialized）"
        );
        let _ = std::fs::remove_dir_all(&tmp_root);
    }

    /// Skirmish 地图列表流程（E-0316 C5 接线，M17）：偏好串→屏 5 入场懒装载
    /// （分词下行+枚举+全路径回选）→Play 装载请求行承载选中地图。
    /// 语料 Maps 树=空重打包（地图在 MPQ 内）——FS 扫描源注入合成闭包承载。
    #[test]
    fn skirmish_maplist_pref_load_and_play_carries_map() {
        if !corpus_ready() {
            println!("SKIP skirmish_maplist: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        // 注入合成扫描源（Maps\FrozenThrone 下两图；生产=散文件树 read_dir）。
        if let Some(ml) = m.map_list.as_mut() {
            ml.set_scan(Box::new(|rel: &str| {
                let norm = rel.replace('\\', "/").trim_end_matches('/').to_string();
                if norm.ends_with("Maps/FrozenThrone") {
                    Ok(vec![
                        ("(4)LostTemple.w3x".to_string(), false),
                        ("(8)ScorchedEarth.w3x".to_string(), false),
                    ])
                } else {
                    Ok(Vec::new())
                }
            }));
        }
        to_main_menu(&mut m);
        // 原版链：偏好串存在→autoload 下行+回选（FUN_6f2a16f0 非空支）。
        let map_rel = "Maps\\FrozenThrone\\(8)ScorchedEarth.w3x";
        // ctor 登记 id=0x42+clamp(version=1,0,1)=0x43（TFT Skirmish；E-0317 事实①勘正 E-0316①）。
        m.rt.prefs.write_text(0x43, Some(map_rel));
        click_control(&mut m, 2, "SinglePlayerButton");
        assert_eq!(m.rt.mgr.current, Some(4));
        click_control(&mut m, 4, "SkirmishButton");
        assert_eq!(m.pump_case_timers(1.0), 1);
        assert_eq!(m.rt.mgr.current, Some(5), "SP→Skirmish");

        let ml = m.map_list.as_ref().expect("browser wired at assemble");
        assert!(ml.loaded, "屏 5 入场懒装载完成");
        assert_eq!(ml.browser.file_entries.len(), 2, "合成两图过 mode0 门");
        assert_eq!(
            ml.browser.selected_path(),
            Some(map_rel),
            "偏好全路径回选（FUN_6f120682 命中→vt+0x14c）"
        );

        // Play：装载请求行承载选中地图（闭 w37 R3 map=selection-not-modeled 沿留）。
        click_control(&mut m, 5, "PlayGameButton");
        assert_eq!(m.rt.mgr.current, Some(1), "启动体→SetScreen(1)");
        assert_eq!(
            m.map_list.as_ref().unwrap().selected_map_path(),
            Some(map_rel),
            "选中地图跨切屏保持（装载请求行数据源）"
        );
    }

    /// E-0317 M18 端到端流程：屏 5 `MapListContainer` 鼠标点选→MapInfoPane 200ms 防抖→
    /// 双击目录进入→Backspace 返回上级→双击地图触发 Play→SetScreen(1)。
    #[test]
    fn skirmish_maplist_ui_click_descend_backspace_and_dblclick_play() {
        if !corpus_ready() {
            println!("SKIP skirmish_maplist_ui: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        if let Some(ml) = m.map_list.as_mut() {
            ml.set_scan(Box::new(|rel: &str| {
                let norm = rel.replace('\\', "/").trim_end_matches('/').to_string();
                if norm.ends_with("Maps/FrozenThrone") {
                    Ok(vec![
                        ("Scenario".to_string(), true),
                        ("(4)LostTemple.w3x".to_string(), false),
                        ("(8)ScorchedEarth.w3x".to_string(), false),
                    ])
                } else if norm.ends_with("Maps/FrozenThrone/Scenario") {
                    Ok(vec![("(6)Custom.w3x".to_string(), false)])
                } else {
                    Ok(Vec::new())
                }
            }));
        }
        to_main_menu(&mut m);
        m.rt.prefs
            .write_text(0x43, Some(r"Maps\FrozenThrone\(8)ScorchedEarth.w3x"));
        click_control(&mut m, 2, "SinglePlayerButton");
        click_control(&mut m, 4, "SkirmishButton");
        assert_eq!(m.pump_case_timers(1.0), 1);
        assert_eq!(m.rt.mgr.current, Some(5));

        let slot5 = m.slots[5].as_ref().expect("screen 5 slot");
        let list_rect = maplist::SkirmishMapListState::find_container_rect(
            &m.rt.mgr.arena,
            &slot5.tree,
            slot5.root,
            m.host,
            m.ui_scale(),
            crate::glue::maplist::MAP_LIST_CONTAINER_FRAME,
        )
        .expect("MapListContainer rect");
        let row_h = crate::glue::maplist::ROW_HEIGHT_UI * m.ui_scale();
        let cx = ((list_rect[0] + list_rect[2]) * 0.5) as i32;

        // 单击行 1 = (4)LostTemple.w3x
        let cy_row1 = (list_rect[1] + row_h * 1.5) as i32;
        m.rt.set_timer_clock(2.0);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx, cy_row1);
        let _ = m.pump_case_timers(2.25);
        assert_eq!(
            m.map_list.as_ref().unwrap().selected_map_path(),
            Some(r"Maps\FrozenThrone\(4)LostTemple.w3x")
        );
        assert!(m.map_list.as_ref().unwrap().map_info.display.is_some());

        // 双击行 0 = Scenario 目录
        let cy_row0 = (list_rect[1] + row_h * 0.5) as i32;
        m.rt.set_timer_clock(3.0);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx, cy_row0);
        m.rt.set_timer_clock(3.1);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx, cy_row0);
        assert_eq!(
            m.map_list.as_ref().unwrap().browser.sub_path,
            "FrozenThrone\\Scenario\\"
        );

        // Backspace 返回 FrozenThrone
        assert!(m.feed_skirmish_key(0x202));
        assert_eq!(
            m.map_list.as_ref().unwrap().browser.sub_path,
            "FrozenThrone\\"
        );

        // 双击行 2 = (4)LostTemple.w3x → 触发 Play → SetScreen(1)
        let cy_row2 = (list_rect[1] + row_h * 2.5) as i32;
        m.rt.set_timer_clock(4.0);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx, cy_row2);
        m.rt.set_timer_clock(4.1);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx, cy_row2);
        assert_eq!(m.rt.mgr.current, Some(1), "dblclick map -> SetScreen(1)");
        assert_eq!(
            m.map_list.as_ref().unwrap().selected_map_path(),
            Some(r"Maps\FrozenThrone\(4)LostTemple.w3x")
        );
    }

    /// E-0320 M19 端到端流程：单人四子页（CustomCampaign 6 / ViewReplay 13 / LoadSaved 14
    /// / Campaign 7）共享 FileListFrame 懒装载、点选、双击目录/Backspace、双击文件派发 OK，
    /// 以及 Campaign 难度下拉状态机校验。
    #[test]
    fn single_player_four_subpages_filelists_and_campaign_difficulty() {
        if !corpus_ready() {
            println!("SKIP sp_four_subpages: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
        // 1. Campaign(7) 难度下拉已按 NORMAL/HARD 装配，支持档案难度切换
        {
            let cs = m.campaign_state.as_mut().expect("campaign_state wired");
            assert_eq!(cs.difficulty.items.len(), 2);
            assert_eq!(cs.difficulty_index(), 0, "default NORMAL");
            cs.sync_from_profile(2);
            assert_eq!(cs.difficulty_index(), 1, "profile diff=2 -> HARD");
        }

        // 2. 注入三个文件列表屏的合成扫描源，逐屏验证懒装载、FileListFrame 点击与双击 OK(case 0)
        let specs: [(u8, &str, &str); 3] = [
            (6, "Campaigns", "BonusCampaign.w3n"),
            (13, "Replay", "LastReplay.w3g"),
            (14, "Save/Default", "Mission01.w3z"),
        ];
        for (scr, root_prefix, file_name) in specs {
            let rp = root_prefix.to_string();
            let fnm = file_name.to_string();
            if let Some(ml) = m.file_list_for_screen_mut(scr) {
                ml.set_scan(Box::new(move |rel: &str| {
                    let norm = rel.replace('\\', "/").trim_end_matches('/').to_string();
                    if norm == rp {
                        Ok(vec![("Sub".to_string(), true), (fnm.clone(), false)])
                    } else if norm == format!("{rp}/Sub") {
                        Ok(vec![(fnm.clone(), false)])
                    } else {
                        Ok(Vec::new())
                    }
                }));
            }
            m.rt.mgr.set_screen(scr, 0).expect("set_screen");
            m.refresh();
            {
                let ml = m.file_list_for_screen(scr).expect("file list wired");
                assert!(ml.loaded, "screen {scr} lazy loaded on entry");
                assert_eq!(ml.browser.row_count(), 2);
                assert_eq!(
                    ml.browser.selected_row,
                    Some(1),
                    "screen {scr} auto-selects idx 1"
                );
            }
            let slot = m.slots[scr as usize].as_ref().expect("slot built");
            let list_rect = maplist::SkirmishMapListState::find_container_rect(
                &m.rt.mgr.arena,
                &slot.tree,
                slot.root,
                m.host,
                m.ui_scale(),
                crate::glue::maplist::FILE_LIST_CONTAINER_FRAME,
            )
            .unwrap_or_else(|| panic!("screen {scr} FileListFrame rect"));
            let row_h = crate::glue::maplist::ROW_HEIGHT_UI * m.ui_scale();
            let cx = ((list_rect[0] + list_rect[2]) * 0.5) as i32;
            let cy0 = (list_rect[1] + row_h * 0.5) as i32;
            let cy1 = (list_rect[1] + row_h * 1.5) as i32;

            // 双击目录 Sub → 下行 → Backspace 返回
            m.rt.set_timer_clock(10.0 + f64::from(scr));
            mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx, cy0);
            m.rt.set_timer_clock(10.1 + f64::from(scr));
            mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx, cy0);
            assert_eq!(
                m.file_list_for_screen(scr).unwrap().browser.sub_path,
                "Sub\\"
            );
            assert!(
                m.feed_skirmish_key(0x202),
                "Backspace dir_up on screen {scr}"
            );
            assert!(m
                .file_list_for_screen(scr)
                .unwrap()
                .browser
                .sub_path
                .is_empty());

            // 双击文件行 1 → 派发 case 0 (OK)
            let before = m.rt.log.len();
            m.rt.set_timer_clock(20.0 + f64::from(scr));
            mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx, cy1);
            m.rt.set_timer_clock(20.1 + f64::from(scr));
            mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx, cy1);
            assert!(
                m.rt.log[before..].iter().any(|e| matches!(
                    e,
                    crate::glue::evtrt::ActionEvent::Dispatched { screen, case: 0 }
                        if *screen == scr
                )),
                "screen {scr} double-click file must dispatch case 0 (OK)"
            );
        }
    }

    /// E-0321 M20 端到端验收（T5）：Skirmish 装配载入真实 `UI\WorldEditData.txt`＋
    /// `UI\WorldEditGameStrings.txt` 查找表；初始隐藏 `AdvancedOptionsPanel` 仅显 `MapInfoPanel`；
    /// case 10 切到 `AdvancedOptionsPanel`、case 9 切回 `MapInfoPanel`；默认旗标 `0x648` 禁用 3/5。
    #[test]
    fn skirmish_deep_panels_worldedit_table_and_adv_options() {
        if !corpus_ready() {
            println!("SKIP skirmish_deep_panels_worldedit_table_and_adv_options: corpus missing");
            return;
        }
        let mut m = assemble_menu();
        // 1. 装配期已装载真实 WorldEditLookupTable 且 Skirmish 面板处于 MapInfo(0)
        {
            let ml = m.map_list.as_ref().expect("skirmish map_list");
            let tbl = ml
                .world_edit_table
                .as_ref()
                .expect("real WorldEditLookupTable");
            assert!(
                !tbl.map_sizes.is_empty(),
                "WorldEditData [MapSizes] non-empty"
            );
            assert!(
                !tbl.tilesets.is_empty(),
                "WorldEditData [TileSets] non-empty"
            );
            assert_eq!(
                ml.panel_mode,
                crate::glue::teamsetup::SkirmishPanelMode::MapInfo
            );
            assert_eq!(ml.adv_options.pack_flags(), 0x0648 | 0x30);
            assert!(
                !ml.adv_options.pair_enabled[3],
                "RandomRaces disabled on Skirmish"
            );
            assert!(
                !ml.adv_options.pair_enabled[5],
                "Observers disabled on Skirmish"
            );
        }
        let root5 = m.slots[5].as_ref().expect("skirmish slot").root;
        let mi_fid = crate::menuflow::maplist::SkirmishMapListState::find_descendant_by_name(
            &m.rt.mgr.arena,
            root5,
            "MapInfoPanel",
        )
        .expect("MapInfoPanel");
        let ao_fid = crate::menuflow::maplist::SkirmishMapListState::find_descendant_by_name(
            &m.rt.mgr.arena,
            root5,
            "AdvancedOptionsPanel",
        )
        .expect("AdvancedOptionsPanel");
        assert_eq!(
            m.rt.mgr.arena.body(mi_fid).flags_c & 1,
            0,
            "MapInfoPanel initially visible"
        );
        assert_ne!(
            m.rt.mgr.arena.body(ao_fid).flags_c & 1,
            0,
            "AdvancedOptionsPanel initially hidden"
        );

        // 2. 进 Skirmish(5)，派发 case 10 (MapInfoButton → AdvancedOptionsPanel)
        let _ = m.rt.mgr.set_screen(5, 0);
        m.refresh();
        let mark = m.batch_mark();
        let _ = m.rt.dispatch_case(5, 10, 8);
        m.pump_batch(Some(5), mark);
        assert_eq!(
            m.map_list.as_ref().unwrap().panel_mode,
            crate::glue::teamsetup::SkirmishPanelMode::AdvancedOptions
        );
        assert_ne!(
            m.rt.mgr.arena.body(mi_fid).flags_c & 1,
            0,
            "MapInfoPanel hidden after case 10"
        );
        assert_eq!(
            m.rt.mgr.arena.body(ao_fid).flags_c & 1,
            0,
            "AdvancedOptionsPanel visible after case 10"
        );

        // 3. 派发 case 9 (AdvancedOptionsButton → MapInfoPanel) 切回
        let mark2 = m.batch_mark();
        let _ = m.rt.dispatch_case(5, 9, 8);
        m.pump_batch(Some(5), mark2);
        assert_eq!(
            m.map_list.as_ref().unwrap().panel_mode,
            crate::glue::teamsetup::SkirmishPanelMode::MapInfo
        );
        assert_eq!(
            m.rt.mgr.arena.body(mi_fid).flags_c & 1,
            0,
            "MapInfoPanel restored after case 9"
        );
        assert_ne!(
            m.rt.mgr.arena.body(ao_fid).flags_c & 1,
            0,
            "AdvancedOptionsPanel hidden after case 9"
        );
    }
}
