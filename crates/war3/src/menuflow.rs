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
//! - Credits 页（非 24 屏族）/RealmSelect 子面/版本文字代码建帧（E-0166④）。

pub mod assemble;
pub mod mouse;
pub mod runtime;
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
}

/// 菜单流程入口（装配→无头/在窗运行；返回进程退出码）。
pub fn run(cfg: MenuConfig, schedule: Option<&BTreeMap<u64, Vec<NormalizedInput>>>) -> i32 {
    let started = std::time::Instant::now();
    match assemble::assemble(&cfg) {
        Ok(menu) => {
            if cfg.headless {
                run_headless(menu, schedule, started)
            } else {
                window::run_windowed(menu, &cfg, started)
            }
        }
        Err(code) => code,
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
    let mut t = KeyTally::default();
    'outer: for (_, events) in schedule {
        for e in events {
            if menu.exit_requested {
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
) -> i32 {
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
    EXIT_OK
}

// ---------------------------------------------------------------------------
// 单元测/语料门集成测（自 game_client/menu.rs 随迁+本窗扩展）
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glue::evtrt::{ActionEvent, KeyFace};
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

    /// Title→MM（键面工程承载——E-0126⑩；鼠标不承接此触发）。
    fn to_main_menu(m: &mut MenuRuntime) {
        m.feed_face(KeyFace::Tab, &InputReadings::default());
        assert_eq!(m.rt.mgr.current, Some(2));
    }

    /// 注册控件矩形中心（布局求值单一源；与 MOUSE-CANDIDATES 行同源）。
    fn control_center(m: &MenuRuntime, screen: u8, name: &str) -> (f32, f32) {
        let slot = m.slots[screen as usize].as_ref().expect("屏槽在场");
        let rects = layout_px_rects(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            m.host,
            runtime::UI_SCALE,
        );
        // 按名直查布局矩形（与鼠标候选域同一查法——find_child 会先命中
        // 模板声明帧〔EscMenuTemplates 的 OKButton 等〕，非屏实例帧）。
        let r = rects
            .iter()
            .find(|(f, _)| m.rt.mgr.arena.body(*f).fdf_name.as_deref() == Some(name))
            .map(|&(_, r)| r)
            .unwrap_or_else(|| panic!("{name} 布局矩形已解"));
        ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5)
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
    #[test]
    fn mouse_title_is_inert() {
        if !corpus_ready() {
            println!("SKIP mouse_title: corpus missing ({CORPUS})");
            return;
        }
        let mut m = assemble_menu();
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
        // 注入控件态（装配面由调用方给——evtrt ok_values 注入路径）。
        m.rt.ok_values.insert(0x1a, 1);
        m.rt.ok_values.insert(5, 300);
        // OptionsButton 心点击→入 Options。
        let (cx, cy) = control_center(&m, 2, "OptionsButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, cx as i32, cy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, cx as i32, cy as i32);
        assert_eq!(m.rt.mgr.current, Some(3));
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
                ActionEvent::TimerArmed { screen: 4, tag: 0x1a, site_va }
                    if *site_va == crate::glue::cases::SP_ARM_016_HANDLER
            )),
            "入场编排直达布防 tag 0x1a（case0x16 布防体承载）"
        );
        // 点击 Skirmish（模式钮只写 +0x2c0=5）。
        let (sx, sy) = control_center(&m, 4, "SkirmishButton");
        mouse::feed_button(&mut m, InputOrigin::Host, 1, true, sx as i32, sy as i32);
        mouse::feed_button(&mut m, InputOrigin::Host, 1, false, sx as i32, sy as i32);
        assert!(
            m.rt.log
                .iter()
                .any(|e| matches!(e, ActionEvent::ModeSelected { id: 5 })),
            "模式钮只写目标域（FUN_6f2e4580(5)）"
        );
        assert!(
            m.rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::TimerExpired {
                    screen: 4,
                    tag: 0x1a
                }
            )),
            "0x1a 到期回投（E-0170 泵）"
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
        // 任一批输入（无点击）→泵到期→FieldUnset 结构化跳过。
        m.feed_face(crate::glue::evtrt::KeyFace::Tab, &InputReadings::default());
        assert!(dispatched(&m, 4, 0x1a), "到期回投分发到位");
        assert_eq!(m.rt.mgr.current, Some(4), "模式字段未写=结构化跳过不切屏");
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
        assert_eq!(m.rt.lan_gate, crate::glue::lansession::LanGate::Failed);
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
}
