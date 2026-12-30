//! 窗口化对局的输入收集、事件循环、GPU 初始化和逐帧呈现。

use std::sync::Arc;
use std::time::Instant;

use war3::camstate::{KeyScrollState, MousePanState, ScrollGateSupply};
use war3::devchain::backend::{nearest_mode, ModePrefs, ModeRecord};
#[cfg(feature = "fontraster")]
use war3::font::misc_ui::ChatFontFace;
use war3::frame_driver::FrameDriver;
use war3::game_hud::minimap::interaction::{
    MinimapDrag, MinimapInputState, MinimapPanTarget, MinimapPress, BUTTON_LEFT,
};
use war3::game_hud::selection_info::PORTRAIT_STATS_HEIGHT_KEY;
use war3::game_hud::HudRuntime;
use war3::game_input::winit_host::WinitInputHost;
use war3::glue::evtrt::ActivateGate;
#[cfg(feature = "fontraster")]
use war3::menuflow::runtime::FontRuntime;
use war3::netcmd::SendGateReadings;
use war3::render::frame3d::{WindowedPose, WorldModels};
use war3::render::present::PresentedFps;
use war3::render::terrain_geoset_gpu::TerrainGeosetGpu;
use war3::render::terrain_overlay::{OverlayFace, TerrainOverlayGpu};
use war3::render::window_gfx::WindowGfx;
use war3::render::world_scene::{
    build_world_models_gpu, UnitPoseLayer, WorldModelsGpu, WorldScene,
};
#[cfg(feature = "fontraster")]
use war3::render::AtlasGlyphProvider;
use war3::render::{
    upload_rgba8_mips, wgpu, Frame3d, ModelSlot, RenderFrame, TerrainLayer, CLEAR_COLOR,
};
use war3::world_entry::ChainPhase;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Fullscreen, Window, WindowAttributes};

use super::cli::Args;
use super::client_host::ClientHost;
use super::frame_run::{finish_run, push_frame_audited, HudTextureCache, Tally};
use super::game_camera;
use super::match_menu::{Exit as MenuExit, MatchMenu};
use super::session_hud::{self, HudSessionLink, ResourceProjection};
use super::terrain::{
    build_geoset_gpu, build_water_gpu, GeosetFaceCpu, SplatStripFace, WaterFaceCpu,
};
use super::world_build::WorldLaunch;
use super::EXIT_GPU;
use war3::render::splat_draw::SplatColorInputs;
use war3::render::splat_host::TerrainSplatStrip;
use war3::render::terrain_water_gpu::TerrainWaterGpu;

/// 窗口化墙钟生成器（会话起点起算毫秒；入口侧显式生成——无头侧=入口算术
/// 序列，两路均由本入口供给 `FrameInput::ts_ms`）。
#[derive(Debug, Clone)]
struct WallCadence {
    start: Instant,
    next_frame: u64,
}

impl WallCadence {
    fn new() -> Self {
        WallCadence {
            start: Instant::now(),
            next_frame: 0,
        }
    }

    fn next_ts(&mut self) -> i32 {
        self.next_frame += 1;
        (self.start.elapsed().as_millis() as i64).min(i32::MAX as i64) as i32
    }
}

/// 全屏支试探（E-0139 选择器命中时调用）：主显示器 VideoMode 枚举 →
/// `ModeRecord`（adapter=0 枚举面恒主适配器）→ `nearest_mode` 最近邻匹配
/// （FUN_6f027960 转录）→ 独占全屏。枚举面空/零匹配=结构化回落窗口化
/// （零匹配失败路径=E-0139 adapter 硬谓词同族）。真机实测归 TR-HARNESS。
fn apply_fullscreen(window: &Window, event_loop: &ActiveEventLoop, prefs: &ModePrefs) {
    let Some(monitor) = event_loop.primary_monitor() else {
        println!("FULLSCREEN-FALLBACK reason=no-primary-monitor");
        return;
    };
    let modes: Vec<winit::monitor::VideoModeHandle> = monitor.video_modes().collect();
    let records: Vec<ModeRecord> = modes
        .iter()
        .enumerate()
        .map(|(i, m)| ModeRecord {
            adapter: 0,
            mode_idx: i as u32,
            w: m.size().width,
            h: m.size().height,
            bpp: u32::from(m.bit_depth()),
            freq: m.refresh_rate_millihertz() / 1000,
        })
        .collect();
    match nearest_mode(true, prefs, &records) {
        Some(war3::devchain::backend::ModeChoice::Fullscreen(i)) => {
            let m = &modes[i];
            println!(
                "FULLSCREEN-MODE w={} h={} freq_mhz={} bpp={} record={}",
                m.size().width,
                m.size().height,
                m.refresh_rate_millihertz(),
                m.bit_depth(),
                i
            );
            window.set_fullscreen(Some(Fullscreen::Exclusive(m.clone())));
        }
        _ => println!(
            "FULLSCREEN-FALLBACK reason=no-nearest-match records={}",
            records.len()
        ),
    }
}

/// 世界窗口来源（DOTA-START-W 2026-12-12，菜单台账 R202）。
pub(super) enum WindowSource {
    /// 自建窗口（`--map` 直进窗口模式＝独占事件循环支；CW_USEDEFAULT×4，
    /// E-0012 窗口化支）。
    Create(WindowAttributes),
    /// 复用在窗菜单相位的窗口（经菜单托管交接：同一 winit 事件循环、同一
    /// 窗口句柄——E-0012/E-0139 窗口/全屏启动时一次选定，菜单与对局同窗同
    /// 模式；GFX 由本相位在新 `Instance` 上重建）。
    Reuse {
        window: Arc<Window>,
        cursor_position: Option<winit::dpi::PhysicalPosition<f64>>,
    },
}

/// 帧重入闸（WINDOW-MOVE-FPS-W）：`RedrawRequested` 与窗口移动补帧两路
/// 共用，保证同一时刻只有一帧在渲染（拖动期的 `Moved` 在 `WM_WINDOWPOSCHANGED`
/// 回调内同步派发，可能落在一次正在执行的帧中）。
#[derive(Default)]
struct FrameGate {
    busy: bool,
}

impl FrameGate {
    fn enter(&mut self) -> bool {
        if self.busy {
            return false;
        }
        self.busy = true;
        true
    }

    fn leave(&mut self) {
        self.busy = false;
    }
}

/// CAMERA-GAME 结构化行节流闸（EDGE-FPS-W）：相机逐帧移动时域值投影每帧
/// 都变，原「变化才打印」会每帧 `println!` 一行（profiling 活动相位实测
/// 95–138 行/2.5s）。交互窗口 stdout 接控制台时逐帧同步写会进入帧关键
/// 路径；改为至多每 [`Self::MIN_INTERVAL_MS`] 检查一次（间隔内连格式化
/// 都不做），仅行内容变化时输出——首帧即时一行，移动中约 1 行/s，停稳
/// 后到期补出末态行，静止零输出。行格式与字段不变。
#[derive(Default)]
struct CameraLogGate {
    /// 最近一次实际输出的行。
    last_line: Option<String>,
    /// 最近一次检查时间戳（抑制窗口内不取样）。
    last_check_ms: Option<i32>,
}

impl CameraLogGate {
    const MIN_INTERVAL_MS: i32 = 1000;

    fn next_line(&mut self, ts_ms: i32, format_line: impl FnOnce() -> String) -> Option<String> {
        if let Some(prev) = self.last_check_ms {
            if ts_ms >= prev && ts_ms - prev < Self::MIN_INTERVAL_MS {
                return None;
            }
        }
        self.last_check_ms = Some(ts_ms);
        let line = format_line();
        if self.last_line.as_deref() == Some(line.as_str()) {
            return None;
        }
        self.last_line = Some(line.clone());
        Some(line)
    }
}

/// 世界窗口应用（`--map` 直进窗口模式与经菜单托管的相位壳共用；`pub(super)`
/// 供 `phase.rs` 作为世界相位承载）。
pub(super) struct ClientApp {
    driver: FrameDriver<ClientHost>,
    hud: HudRuntime,
    window: Option<WindowSource>,
    gfx: Option<WindowGfx>,
    /// RenderFrame 组合器（`render::frame3d`；跨帧复用，格式变化原地换）。
    frame3d: Option<Frame3d>,
    cache: HudTextureCache,
    /// GPU 侧纹理（epoch 对齐；表变→全量重传）。
    gpu_textures: Option<(u64, Vec<wgpu::Texture>)>,
    /// 覆盖层 CPU 面（真实地图 wpm 装载字节源；E-0298 消费刀②——对局
    /// 呈现=覆盖层优先，None=地图无 wpm/维度依赖缺席→诊断地形回退）。
    overlay_face: Option<OverlayFace>,
    /// 地面游程带 CPU 面（w42 第②轮 W3 入口；None=装配失败=SCENE-GEOSET
    /// 结构化行，不回落诊断管线）。
    geoset_face: Option<GeosetFaceCpu>,
    /// 水体桥面 CPU 面（R318 WATERWIRE；None=无水/装配缺席）。
    water_face: Option<WaterFaceCpu>,
    /// 地形 splat 条带宿主（E-0300 增补十六两站·SPLAT-W5b；块域=SCENE-SPLATGRID
    /// 桥面域，无地图=0×0 零态）。通道离线声明=门关/dt 0（运行期接线条带域沿留）。
    strip: TerrainSplatStrip,
    /// 世界场景 CPU 面（实体驱动；real_main 3.0 装配，None=域装载失败）。
    world_scene: Option<WorldScene>,
    /// 地面游程带 GPU 管线（格式绑定；E-0300 增补四契约承载）。
    geoset_gpu: Option<(wgpu::TextureFormat, TerrainGeosetGpu)>,
    /// 覆盖层 GPU 管线（同上格式绑定；E-0298 消费刀②）。
    overlay_gpu: Option<(wgpu::TextureFormat, TerrainOverlayGpu)>,
    /// 水体 GPU 管线（同上格式绑定；E-0300 增补十二消费）。
    water_gpu: Option<(wgpu::TextureFormat, TerrainWaterGpu)>,
    /// 世界模型 GPU 面（同上格式绑定；绘制清单逐帧刷新=场景差分单一源）。
    world_gpu: Option<(wgpu::TextureFormat, WorldModelsGpu)>,
    /// 本帧场景差分所用的脚本单位面快照（逐实例姿态层与场景见同一活性集；E-0332 消费注记二）。
    /// 对局逐实例姿态层（世界场景在场期一份：单位动画链宿主＋姿态顶点缓冲）。
    unit_pose: Option<UnitPoseLayer>,
    /// 上一帧显式 ts（水体帧动画 dt 承载；R319 WATERANIM-W）。
    last_ts_ms: Option<i32>,
    cadence: WallCadence,
    budget_frames: Option<u64>,
    budget_ms: Option<u64>,
    started: Option<Instant>,
    tally: Tally,
    adapter_label: String,
    fail: Option<String>,
    /// 输入采集环（P1 客户端窗口输入面：winit 事件→帧间 FIFO→逐帧 drain）。
    input: WinitInputHost,
    /// 键盘方向键滚动状态镜像（CAM-KEYSCROLL-EV R453 契约 1 消费·写码窗
    /// R454：winit 方向键按下集——相机滚动画吸收，不入输入环〔方向键非
    /// 会话命令/页面事件域〕）。
    scroll_keys: KeyScrollState,
    /// 鼠标镜头平移（边缘滚动＋中键拖拽；MOUSE-PAN-W 2026-12-18）：光标
    /// 镜像/中键状态与拖拽会话（视图投影逆矩阵捕获＝按下首帧相机帧）。
    mouse_pan: MousePanState,
    /// 小地图左键捕获与拖动（MINIMAP-RUNTIME-W R652）：按下捕获／拖动连续
    /// 求世界目标／释放·离窗·失焦·模态解捕获。实时 M(+0x72c) 矩阵尚未由
    /// 取证闭合的重建链接通 ⇒ 显式 `None` 缺席（不猜矩阵、不穿透背后单位）。
    minimap_input: MinimapInputState,
    /// 小地图动态内容组装（MINIMAP-CONTENT-W 2026-12-22）：真实世界状态→
    /// 组点/可见性/覆盖框/ping 数据面；矩阵供给缺口＝屏上像素结构化不发射。
    minimap_content: super::minimap_content::ContentState,
    match_menu: MatchMenu,
    fps: PresentedFps,
    /// 帧重入闸（`RedrawRequested`／`Moved` 补帧共用）。
    frame_gate: FrameGate,
    /// 帧时激活门读数（E-0094④；blocked=无 glue 焦点面的诚实读数）。
    gate: ActivateGate,
    /// 全屏模式匹配五值（Some=E-0139 选择器命中全屏；None=窗口化支）。
    mode_prefs: Option<ModePrefs>,
    /// 车道定时器域读数供给（`--timer-clock ts`；headless 支 args 同名位）。
    timer_clock: bool,
    /// 本机槽（E-0255 §2/§3 读数域寻址；显式输入）。
    local_slot: i32,
    /// 直进对局的显式已应用 `particles`（0xb）档（None=从未应用；E-0326 增补二 事实⑪）。
    particles_applied: Option<i32>,
    /// 粒子已应用/从未应用审计行已打印（一次）。
    particles_logged: bool,
    /// 会话→HUD 动态面接线链（W2 班线F：相位/资源读数/结果码投影三腿；
    /// HUD-SESSION-W 起发射级跨帧态同链承载）。
    link: HudSessionLink,
    /// 上帧 HUD-WIRING 行（变化才打印——逐帧面抑制）。
    last_wiring: Option<String>,
    /// 上帧 HUD-EMISSION 行（变化才打印——同 wiring 抑制口径）。
    last_emission: Option<String>,
    /// 命令格首绑结构化行一次性门（DOTA-CMDBAR2-W）。
    command_cells_logged: bool,
    /// 命令格 quads 首发射结构化行一次性门（DOTA-CMDBAR2-W）。
    command_cells_quads_logged: bool,
    /// CAMERA-GAME 行节流闸（变化才打印＋≤1 行/s；EDGE-FPS-W）。
    camera_log: CameraLogGate,
    /// 上帧入口时间戳（补间推进 dt 供给；None=首帧零推进，CAM-TWEEN）。
    last_step_ts: Option<i32>,
    /// 对局字体栈（fontraster 门内；HUD-EMIT-W R342——装配核
    /// `assemble_font_reads` 读取闭包注入 `HudRuntime::read_bytes`；None=
    /// 门关/装载失败＝发射文本域缺席如实）。
    #[cfg(feature = "fontraster")]
    font: Option<FontRuntime>,
    /// 与 font 同寿命，按字形追加同步旧末页和新页，保留已有纹理绑定。
    #[cfg(feature = "fontraster")]
    atlas_gpu: war3::render::atlas::GpuGlyphAtlas,
    /// L10n 双表（HUD-EMIT-W2 R344：`GlobalStrings.fdf` 主表＋
    /// `InfoPanelStrings.fdf` 回退表——E-0246 事实①双表回退查取；主/回退
    /// 指派=调用方〔未决②沿守〕；None=语料装载失败＝维护帧文本缺席如实）。
    l10n: Option<war3::glue::getstr::GetStringTables>,
    /// HUD 地图 Misc 两源（HUD-EMIT-W3 R350：世界启动期从覆盖档
    /// `war3mapMisc.txt` presence-aware 解析——CMiscCustom war3map 域
    /// 承载，E-0333 Q1②③源侧；站面 Env 每帧借用）。
    hud_misc: war3::game_hud::resources::misc_sources::HudMiscSources,
    /// 维护阈值表行选择子（R355：Q-C 契约安装档探测＝War3x.mpq 在 ⇒ 1
    /// ＝TFT 行；站面 Env 与 tip 构建输入消费）。
    hud_row_selector: i32,
    /// L10n 双表域本体（HUD-TIP-W R352：tip 构建体输入域 `L10n` 需域引用
    /// ——`GetStringTables` 为扁表拷贝不带域；随表同生命周期持有。读者＝
    /// fontraster 门内 tip 构建输入束——默认门＝装载照跑、读面缺席）。
    #[cfg_attr(not(feature = "fontraster"), allow(dead_code))]
    l10n_domains: Option<(war3::fdf::tree::StringDomain, war3::fdf::tree::StringDomain)>,
    /// 肖像双条文本字号（SELINFO-PORTRAIT-W：`UI\MiscUI.txt` [FontHeights]
    /// PortraitStats——真档 0.011；`font::misc_ui` 生效链读取。缺席/非正＝
    /// 双条文本缺席如实〔引擎缺键落 0 同口径〕）。
    #[cfg_attr(not(feature = "fontraster"), allow(dead_code))]
    portrait_stats_height: Option<f32>,
    /// 命令卡 tooltip 语料（DOTA-CMDBAR-INTERACT-W，2026-12-21：Strings/
    /// Func/wts/UnitBalance 价格库存/MiscUI 字号；None=装载缺席，tooltip 不
    /// 显示、热键不触发——结构化缺席如实）。
    #[cfg_attr(not(feature = "fontraster"), allow(dead_code))]
    cmd_data: Option<super::cmd_tooltip::CommandTipData>,
    /// 当前悬停命令格（`(cell, record)`；无悬停/离窗/模态/选择切换＝None）。
    command_hover: Option<(usize, u32)>,
    /// 当前命令按钮 tooltip 帧（悬停命中对象的 Name/条件/Ubertip/费用）。
    command_tip: Option<super::cmd_tooltip::CommandTip>,
    /// 当前命令卡计划（CMD-CARD-W 2026-12-22：bind 产物——点击/热键/图标
    /// 分发的单源；换帧/换选随 bind 刷新）。
    command_plan: Vec<(usize, war3::game_hud::cmdbar_cards::CardCell)>,
    /// 待目标订单（CMD-CARD-W：点单型能力按下后武装；下一次世界左键取点
    /// 下发——引擎目标选择光标域沿留，产品只承载订单态）。携带武装时选中
    /// 实体（换选即失效——消费侧核符）；ESC/立即型命中即清除。
    pending_order: Option<(u32, war3::world_entities::EntityId)>,
}

impl ClientApp {
    /// `window`＝世界窗口来源（自建／复用菜单窗口，见 [`WindowSource`]）。
    fn new(
        driver: FrameDriver<ClientHost>,
        mut hud: HudRuntime,
        cache: HudTextureCache,
        geoset_face: Option<GeosetFaceCpu>,
        overlay_face: Option<OverlayFace>,
        splat_face: Option<SplatStripFace>,
        water_face: Option<WaterFaceCpu>,
        world_scene: Option<WorldScene>,
        args: &Args,
        gate: ActivateGate,
        mode_prefs: Option<ModePrefs>,
        window: WindowSource,
        hud_misc: war3::game_hud::resources::misc_sources::HudMiscSources,
        hud_row_selector: i32,
        cmd_data: Option<super::cmd_tooltip::CommandTipData>,
    ) -> Self {
        // 对局字体栈（fontraster 门内；HUD-EMIT-W R342——装配核单源
        // `assemble_font_reads`，读取面=`HudRuntime::read_bytes` 链首中）。
        #[cfg(feature = "fontraster")]
        let font = {
            let mut read = |name: &str| hud.read_bytes(name);
            match war3::menuflow::assemble::font::assemble_font_reads(&mut read) {
                Ok(f) => Some(f),
                Err(msg) => {
                    println!("HUD-FONT-MISSING detail={msg}");
                    None
                }
            }
        };
        #[cfg(not(feature = "fontraster"))]
        let font: Option<()> = None;
        #[cfg(not(feature = "fontraster"))]
        let _ = &font;
        // E-0333 C2: profile FrameDef overlays the installed TOC strings.
        let l10n_domains = hud.upper_string_domains();
        if l10n_domains.is_none() {
            println!("L10N-MISSING upper HUD strings");
        }
        let l10n = l10n_domains.as_ref().map(|(main, fallback)| {
            war3::glue::getstr::GetStringTables::from_domains(main, fallback)
        });
        // 肖像双条文本字号（SELINFO-PORTRAIT-W：`[FontHeights] PortraitStats`
        // ——生效链 `UI\MiscUI.txt` 真档 0.011；`font_height` ASCII 大小写
        // 不敏感精确键查）。缺席如实（双条文本缺席）。
        let portrait_stats_height = {
            let mut read = |name: &str| hud.read_bytes(name);
            read(war3::font::misc_ui::MISCUI_PATH)
                .ok()
                .map(|raw| war3::font::misc_ui::MiscUiConfig::from_miscdata(&raw))
                .and_then(|face| face.font_height(PORTRAIT_STATS_HEIGHT_KEY))
        };
        // H9 四盖绑定（handler＝`[bar+0x160]` 槽值＝Ordinal_401(0x10b) 分配
        // id——build_contract HANDLER_ALLOC 在档；HUD-EMIT-W2 R344 命中域
        // 接线——未绑＝命中环不派发）。
        let local_slot = driver.chain().script_local_player_slot();
        let mut link = HudSessionLink::new(local_slot);
        link.bind_covers(war3::game_hud::resources::build_contract::HANDLER_ALLOC);
        // tip 链悬停门显式供给（HUD-TIP-W R352；**非引擎语义断言**——偏好
        // 0x2a 注册表源未接线〔键名沿留〕＝pref_on=true 显式供给；`+0x1ac`
        // 写方 FUN_6f34ebd0 门翻转族未接线＝cui_field_nonzero=true 显式供给
        // ——R140 ts_ms 同纪律）。观察者门缺省 false＝非观察如实。
        {
            let env = link.hover_env_mut();
            env.pref_on = true;
            env.cui_field_nonzero = true;
        }
        let mut tally = Tally::default();
        tally.exit_reason = "window-close";
        let strip = match splat_face.as_ref() {
            Some(f) => TerrainSplatStrip::new(f.block_cols, f.block_rows),
            None => TerrainSplatStrip::new(0, 0),
        };
        ClientApp {
            driver,
            hud,
            window: Some(window),
            gfx: None,
            frame3d: None,
            cache,
            gpu_textures: None,
            geoset_face,
            water_face,
            strip,
            overlay_face,
            world_scene,
            geoset_gpu: None,
            overlay_gpu: None,
            water_gpu: None,
            world_gpu: None,
            unit_pose: None,
            last_ts_ms: None,
            cadence: WallCadence::new(),
            budget_frames: args.max_frames,
            budget_ms: args.max_ms,
            started: None,
            tally,
            adapter_label: "none".to_string(),
            fail: None,
            input: WinitInputHost::new(),
            scroll_keys: KeyScrollState::default(),
            mouse_pan: MousePanState::default(),
            minimap_input: MinimapInputState::new(None),
            minimap_content: super::minimap_content::ContentState::new(),
            match_menu: MatchMenu::default(),
            fps: PresentedFps::default(),
            frame_gate: FrameGate::default(),
            gate,
            mode_prefs,
            timer_clock: args.timer_clock,
            local_slot,
            particles_applied: args.particles_applied,
            particles_logged: false,
            link,
            last_wiring: None,
            last_emission: None,
            command_cells_logged: false,
            command_cells_quads_logged: false,
            camera_log: CameraLogGate::default(),
            last_step_ts: None,
            #[cfg(feature = "fontraster")]
            font,
            #[cfg(feature = "fontraster")]
            atlas_gpu: Default::default(),
            l10n,
            hud_misc,
            hud_row_selector,
            l10n_domains,
            portrait_stats_height,
            cmd_data,
            command_hover: None,
            command_tip: None,
            command_plan: Vec::new(),
            pending_order: None,
        }
    }

    pub(super) fn should_return_to_menu(&self) -> bool {
        self.match_menu.exit == Some(MenuExit::Match)
    }

    pub(super) fn window_handle(&self) -> Option<Arc<Window>> {
        self.gfx.as_ref().map(|gfx| Arc::clone(&gfx.window))
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, why: String) {
        self.fail = Some(why);
        event_loop.exit();
    }

    fn budget_hit_fields(
        budget_frames: Option<u64>,
        budget_ms: Option<u64>,
        started: Option<Instant>,
        frames: u64,
    ) -> bool {
        let frame_hit = budget_frames.is_some_and(|n| frames >= n);
        let ms_hit = match (budget_ms, started) {
            (Some(ms), Some(t)) => t.elapsed().as_millis() as u64 >= ms,
            _ => false,
        };
        frame_hit || ms_hit
    }

    /// 对局窗口左键点选（E-0335 Q4 产品接线面；拾取纯核＝
    /// `world_entry::pick` 单一源）：光标→当前相机帧投影→脚本单位近选→
    /// 写选集。命中＝`select_entity`（模型层簿记，引擎选择状态数组域
    /// E-0210 未决④沿守）；空点＝`clear_selection`（引擎空快照应用宿主
    /// `0x6f372a90` 的产品等价）。相机矩阵单源＝`game_camera::from_state`
    /// （与呈现同帧读面——事件时相机为上一帧值，引擎同用光标缓存域）。
    /// 光标＝最近 `CursorMoved` 客户域物理像素（可由同窗菜单相位交接，
    /// winit MouseInput 无坐标域）。逐次一行结构化记录（点击频度低，无
    /// 逐帧抑制需求）。
    fn world_left_click(&mut self) {
        // 待目标订单先消费（CMD-CARD-W：点单型能力武装后的世界左键＝取点
        // 下发，不落选集）。
        if self.consume_pending_order() {
            return;
        }
        let Some(size) = self.gfx.as_ref().map(|g| g.window.inner_size()) else {
            return;
        };
        let viewport = [size.width as f32, size.height as f32];
        if !(viewport[0] > 0.0 && viewport[1] > 0.0) {
            return;
        }
        let (cx, cy) = self.input.last_cursor();
        let cursor = [cx as f32, cy as f32];
        let Some(cam) = self.driver.chain().camera_state() else {
            return;
        };
        let frame = game_camera::from_state(cam, viewport[0], viewport[1]);
        let Some(cursor) = frame.local_cursor(cursor) else {
            return;
        };
        let pick = self.driver.chain().pick_script_unit_at(
            cursor,
            &frame.view_proj,
            frame.size(),
            war3::world_entry::PICK_RADIUS_PX,
        );
        let chain = self.driver.chain_mut();
        match pick {
            Some(entity) => {
                let ok = chain.select_entity(entity);
                println!(
                    "WORLD-SELECT result={} entity={} cursor=({cx},{cy}) (E-0335 Q4 产品接线)",
                    if ok { "selected" } else { "rejected" },
                    entity.get()
                );
            }
            None => {
                chain.clear_selection();
                println!("WORLD-SELECT result=cleared cursor=({cx},{cy}) (E-0335 Q4 产品接线)");
            }
        }
    }

    /// 命令格点击→购买订单（DOTA-CMDBAR3-W 沿留②接线·R532；purchase.rs
    /// 头注指名的「按钮动作入口」上游面）：光标→`command_button_at` 命中
    /// （winit 物理像素→ctx 空间＝`cursor_to_ctx_px` 同源先例 R344）→绑定
    /// 记录（可售单位 id＝购买订单 id 承载）→
    /// `WorldEntryChain::purchase_for_entity`（`execute_purchase` 产品包装；
    /// 单价＝图档 `Goldcost`/`Lumbercost` 读侧语料承载）。命中格＝消费
    /// （不落世界拾取）；小地图外零命中/零绑定/零实体＝false 落世界拾取。逐次一行
    /// 结构化记录（点击频度低，无逐帧抑制需求）。
    fn hud_left_click(&mut self) -> bool {
        let Some((point, host)) = self.minimap_ctx_cursor() else {
            return false;
        };
        // E-0333 小地图有独立按下链。缺少实时 M(+0x72c) 时也不拾取背后的单位。
        if self.cache.map_uv(&self.hud, point).is_some() {
            let outcome = self.minimap_input.press(BUTTON_LEFT, point, host);
            let (target_desc, result) = match outcome {
                MinimapPress::Captured { target } => {
                    let desc = minimap_target_desc(target);
                    (desc, self.minimap_apply_target(target))
                }
                MinimapPress::NotHit => ("target=none".to_string(), "not-hit"),
            };
            println!(
                "MINIMAP-INPUT event=press button={BUTTON_LEFT} captured={} matrix={} {target_desc} result={result} (MINIMAP-RUNTIME-W R652)",
                u8::from(self.minimap_input.is_captured()),
                if self.minimap_input.m_local().is_some() {
                    "present"
                } else {
                    "absent"
                },
            );
            return true;
        }
        // 捕获中重复按下（正常按住态不会出现）同样吞掉，避免穿透到命令格/世界拾取。
        if self.minimap_input.is_captured() {
            return true;
        }
        let Some(cell) = self.hud.command_button_at(point) else {
            return false;
        };
        let Some(view) = self.hud.selection_view() else {
            return false;
        };
        let Some(record) = view.command_bindings[cell] else {
            return false;
        };
        let Some(entity) = view.entity else {
            return false;
        };
        // 计划分发（CMD-CARD-W 2026-12-22）：销售格→既有购买链；能力格→
        // 订单链（点单型武装待目标态、立即型直发 Basic 订单）。
        match self.command_plan.iter().find(|(c, _)| *c == cell) {
            Some((_, war3::game_hud::cmdbar_cards::CardCell::Sell { .. })) => {
                self.run_command_purchase(cell, record, entity, "click");
            }
            Some((_, war3::game_hud::cmdbar_cards::CardCell::Ability(ability))) => {
                let (id, order_id, point_order) =
                    (ability.id, ability.order_id, ability.point_order);
                self.run_command_ability(cell, id, order_id, point_order, "click");
            }
            None => println!("CMD-CARD cell={cell} record={record} plan-miss (CMD-CARD-W)"),
        }
        true
    }

    /// 能力按钮共用执行（CMD-CARD-W 2026-12-22；点击/热键共用）：
    /// `order_id` 缺席（`aord` 无订单名或 `ORDER_TABLE` 未命中）＝零订单
    /// 如实；点单型＝武装待目标态（下一次世界左键取点下发），立即型＝
    /// `UnitOrder::Basic`（0x10；订单 id 域 [+0x1c]＝E-0335 命令对象布局
    /// 在档）直发。逐次一行结构化记录。
    fn run_command_ability(
        &mut self,
        cell: usize,
        id: u32,
        order_id: Option<u32>,
        point_order: Option<bool>,
        source: &str,
    ) {
        let Some(order_id) = order_id else {
            println!(
                "CMD-CARD cell={cell} id={} source={source} outcome=no-order (CMD-CARD-W)",
                String::from_utf8_lossy(&id.to_be_bytes())
            );
            return;
        };
        let Some(point_order) = point_order else {
            println!(
                "CMD-CARD cell={cell} id={} order={order_id:#x} source={source} outcome=shape-unknown (CMD-CARD-W U-S7 沿留)",
                String::from_utf8_lossy(&id.to_be_bytes())
            );
            return;
        };
        if point_order {
            // 武装时选中实体随订单核符（换选即失效——消费侧比对）。
            let entity = self.hud.selection_view().and_then(|v| v.entity);
            self.pending_order = entity.map(|e| (order_id, e));
            println!(
                "CMD-CARD cell={cell} id={} order={order_id:#x} source={source} outcome=arm-target (CMD-CARD-W)",
                String::from_utf8_lossy(&id.to_be_bytes())
            );
            return;
        }
        let order = war3::world_order::UnitOrder::Basic {
            a: 0,
            b: order_id,
            c: 0,
            d: 0,
        };
        let outcome = self
            .driver
            .chain_mut()
            .submit_unit_order(order, &SendGateReadings::OPEN);
        match outcome {
            Ok(r) => println!(
                "CMD-CARD cell={cell} id={} order={order_id:#x} source={source} outcome=issued seq={} (CMD-CARD-W)",
                String::from_utf8_lossy(&id.to_be_bytes()),
                r.seq
            ),
            Err(e) => println!(
                "CMD-CARD cell={cell} id={} order={order_id:#x} source={source} outcome=reject reason={:?} (CMD-CARD-W)",
                String::from_utf8_lossy(&id.to_be_bytes()),
                e
            ),
        }
    }

    /// 待目标订单消费（CMD-CARD-W：点单型能力武装后的下一次世界左键）。
    /// 命中＝点单下发（世界点＝产品推导反投影——显式产品推导非引擎转录
    /// ，引擎 unproject 核 `FUN_6f3747f0`/frustum 通道沿留）并清除武装；
    /// 反投影缺席＝结构化不派发保留武装。
    fn consume_pending_order(&mut self) -> bool {
        let Some((order_id, armed_entity)) = self.pending_order else {
            return false;
        };
        // 换选核符：武装实体≠当前主选＝失效清除（换选沿）。
        match self.hud.selection_view().map(|v| v.entity) {
            Some(e) if e == Some(armed_entity) => {}
            _ => {
                self.pending_order = None;
                println!("CMD-CARD order={order_id:#x} outcome=disarm-reselect (CMD-CARD-W)");
                return false;
            }
        }
        let Some(size) = self.gfx.as_ref().map(|g| g.window.inner_size()) else {
            return false;
        };
        let viewport = [size.width as f32, size.height as f32];
        let (cx, cy) = self.input.last_cursor();
        let Some(cam) = self.driver.chain().camera_state() else {
            return false;
        };
        let frame = game_camera::from_state(cam, viewport[0], viewport[1]);
        let Some(cursor) = frame.local_cursor([cx as f32, cy as f32]) else {
            return true;
        };
        let z_plane = self
            .driver
            .chain()
            .camera_state()
            .and_then(|c| c.ground_z.as_ref())
            .map(|g| (g.0)(0.0, 0.0))
            .unwrap_or(0.0);
        let Some(inv) = game_camera::mat4_inverse(&frame.view_proj) else {
            println!("CMD-CARD order={order_id:#x} outcome=matrix-singular (CMD-CARD-W)");
            return true;
        };
        let Some(point) =
            war3::camstate::unproject_ground(&inv, frame.size(), cursor, z_plane)
        else {
            println!("CMD-CARD order={order_id:#x} outcome=unproject-miss (CMD-CARD-W)");
            return true;
        };
        let order = war3::world_order::UnitOrder::point_order(order_id, point[0], point[1]);
        let outcome = self
            .driver
            .chain_mut()
            .submit_unit_order(order, &SendGateReadings::OPEN);
        self.pending_order = None;
        match outcome {
            Ok(r) => println!(
                "CMD-CARD order={order_id:#x} target=({:.3},{:.3}) outcome=issued seq={} (CMD-CARD-W)",
                point[0], point[1], r.seq
            ),
            Err(e) => println!(
                "CMD-CARD order={order_id:#x} target=({:.3},{:.3}) outcome=reject reason={:?} (CMD-CARD-W)",
                point[0],
                point[1],
                e
            ),
        }
        true
    }

    /// 物理窗口光标→ctx 像素点＋ctx 宿主尺寸（与 `frame_run::map_rect` 同域）。
    fn minimap_ctx_cursor(&self) -> Option<([f32; 2], [f32; 2])> {
        let (cx, cy) = self.input.last_cursor();
        let size = self.gfx.as_ref()?.window.inner_size();
        let ctx = self.hud.asset_context();
        let host = [ctx.width as f32, ctx.height as f32];
        let point = war3::game_hud::first_frame::cursor_to_ctx_px(
            [cx, cy],
            [size.width, size.height],
            host,
        );
        Some((point, host))
    }

    /// 小地图目标消费：真世界点→`camera_pan_to`（PanCameraTo 产品面）；
    /// 缺席/退化＝结构化不派发。
    fn minimap_apply_target(&mut self, target: MinimapPanTarget) -> &'static str {
        match target {
            MinimapPanTarget::World([x, y]) => {
                if self.driver.chain_mut().camera_pan_to(x, y) {
                    "pan-queued"
                } else {
                    "pan-no-lane"
                }
            }
            MinimapPanTarget::MatrixAbsent => "matrix-absent",
            MinimapPanTarget::DegenerateBox => "degenerate-box",
        }
    }

    fn minimap_cancel_capture(&mut self, reason: &str) {
        if self.minimap_input.cancel_capture() {
            println!(
                "MINIMAP-INPUT event=cancel reason={reason} captured=0 (MINIMAP-RUNTIME-W R652)"
            );
        }
    }

    /// 命令购买共用执行（点击/热键）：资源门版购买订单（价格来自并入的
    /// `UnitBalance.slk` 列；金/木不足→vt+0x300 码 8/9 拒绝，零产出零扣款）。
    /// 成功扣款/产出/发射由 `execute_purchase` 完成；选择与命令卡在下一帧
    /// `apply_world`/`bind` 随世界快照刷新（引擎是否自动选中新英雄未证＝
    /// 不擅自改选集，未决项登记）。逐次一行结构化记录。
    fn run_command_purchase(
        &mut self,
        cell: usize,
        record: u32,
        entity: war3::world_entities::EntityId,
        source: &str,
    ) {
        match super::cmd_sale::submit(
            self.driver.chain_mut(),
            &self.command_plan,
            cell,
            record,
            entity,
        ) {
            Some(r) => println!(
                "CMDBAR-BUY cell={cell} record={record} source={source} outcome={:?} sold={} slot={:?} charged={:?} gate_code={} (DOTA-CMDBAR-INTERACT-W)",
                r.outcome, r.sold, r.slot, r.charged, r.gate_code
            ),
            None => println!(
                "CMDBAR-BUY cell={cell} record={record} source={source} outcome=unbound-or-no-lane (DOTA-CMDBAR-INTERACT-W)"
            ),
        }
    }

    /// 一帧（重入闸入口）：`RedrawRequested` 与 `Moved` 补帧共用，闸内只
    /// 允许一帧在途；早退路径经 [`FrameGate::leave`] 统一放行。
    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        if !self.frame_gate.enter() {
            return;
        }
        self.frame_once(event_loop);
        self.frame_gate.leave();
    }

    /// 一帧：入口显式时间戳+输入环排空 → FrameDriver（固定序五步）→
    /// RenderFrame（HUD DrawList → clear→直绘→present）。
    fn frame_once(&mut self, event_loop: &ActiveEventLoop) {
        // 交接首帧也可能遭遇表面过期。取帧成功后才排空输入和推进一拍。
        let Some(gfx) = self.gfx.as_mut() else {
            return;
        };
        let surface_frame = match gfx.acquire() {
            Ok(Some(frame)) => frame,
            Ok(None) => return,
            Err(e) => {
                self.fail(event_loop, e.to_string());
                return;
            }
        };
        let size = surface_frame.texture.size();
        self.hud.resize_viewport(size.width, size.height);
        let (size_w, size_h) = (size.width as f32, size.height as f32);
        let ts_ms = self.cadence.next_ts();
        // 车道定时器域 +0x48 刷新读数（--timer-clock ts 供给策略=帧 ts 算术
        // 秒；写方未证=E-0231 未决⑧，显式输入非引擎语义断言）。
        if self.timer_clock {
            self.driver.host_mut().now_sec = ts_ms as f32 / 1000.0;
        }
        let input = self
            .input
            .frame(ts_ms, self.gate, SendGateReadings::OPEN, None);
        push_frame_audited(&mut self.driver, input, &mut self.tally);
        if self.driver.chain().chain_phase() == ChainPhase::Exited {
            self.tally.exit_reason = "session-exited";
            event_loop.exit();
            return;
        }
        // 场景与 HUD 共用帧推进后的单位快照（E-0253 U-D3）。
        let snapshot = self.driver.chain().world_state();
        if let Some(scene) = self.world_scene.as_mut() {
            scene.update_script_units(&snapshot.script_units, |p| self.hud.read_texture_bytes(p));
            scene.sync_ground_effects(
                self.driver.chain().script_effects(),
                snapshot.clock.game_ms,
                |p| self.hud.read_texture_bytes(p),
            );
        }
        // 会话→HUD 接线三腿（W2 班线F；HUD 触点=逐帧）：域快照（车道在场=
        // 拷出快照/缺席=显式空投影）→ 相位/资源读数/结果码投影 → 发射级
        // （HUD-SESSION-W：缺省域=发射显式输入域〔字形/纹理/鼠标/宿主矩形
        // ——R140 登记〕未收口=零发射记录如实）→ 首帧面。变化才打印（逐帧
        // 面抑制；行=接线/发射报告结构化单行）。HUD-EMIT-W R342：发射级
        // 从缺席态接线——真供给域（几何=resource_bar_emission_frame／文本=
        // station_texts）在 cache.refresh 之后走 `link.emit`
        // （page_base=cache.entries.len() 稳定基——FDF 纹理表运行期不变）；
        // 门关/字体栈缺席/帧面缺席＝absent() 如实（结构化行保留）。
        if let Some(lane) = self.driver.chain_mut().script_exec_mut() {
            self.hud
                .sync_clock(&snapshot.clock, &lane.core.fx_env().daynight);
            let boards = lane.core.quest_board_mut();
            boards.hud.quest_dialog_open = self.match_menu.quests_open();
            self.hud.sync_quests(boards);
        }
        let menu = self.match_menu.view(&self.hud);
        let upper = self.match_menu.upper_view(&self.hud);
        #[cfg_attr(not(feature = "fontraster"), allow(unused_mut))]
        let (mut list, domain, stations_out) = {
            let domain: ResourceProjection = session_hud::domain_snapshot(
                &snapshot,
                &session_hud::domain_slots(self.local_slot, None),
            );
            let entities = self.driver.chain().prelude().map(|p| &p.entities);
            let (wiring, _) = self
                .link
                .apply_world(&mut self.hud, &snapshot, entities, &domain);
            // apply_world 在切换目标时清空上一帧的格子，必须先同步选集再绑定。
            let (bound, plan) =
                super::command_card::bind(&mut self.hud, self.driver.chain(), &snapshot);
            self.command_plan = plan;
            if bound > 0 && !self.command_cells_logged {
                let abilities = self
                    .command_plan
                    .iter()
                    .filter(|(_, c)| {
                        matches!(c, war3::game_hud::cmdbar_cards::CardCell::Ability(_))
                    })
                    .count();
                println!(
                    "CMDBAR-CELLS bound={bound} sell={} abilities={abilities} seller_entity={} (CMD-CARD-W)",
                    bound - abilities,
                    snapshot.selection[0].get()
                );
                self.command_cells_logged = true;
            }
            // 聚合读数缺席时仍保留逐格实况。只在状态可用性变化时追加一行。
            let mut line = session_hud::wiring_line(&wiring);
            let missing: Vec<_> = session_hud::CONSUMED_STATES
                .into_iter()
                .filter(|&id| domain.state_value(self.local_slot, id).is_none())
                .collect();
            if !missing.is_empty() {
                line.push_str(&format!(
                    " slot={} missing_states={missing:?}",
                    self.local_slot
                ));
            }
            if self.last_wiring.as_deref() != Some(line.as_str()) {
                println!("{line}");
                self.last_wiring = Some(line);
            }
            let (list, _) = self.hud.first_frame_with_controls(menu, Some(upper));
            // 站面全链（HUD-EMIT-W2 R344 建立；HUD-EMIT-W3 R350 源侧接线）：
            // Env＝L10n 双表文案闭包＋阈值表两源＝地图 Misc 覆盖档
            // `UpkeepUsage`（CMiscCustom war3map 域承载——源 A，源 B=
            // war3campaign 域恒空，E-0333 Q1③＋E-0337 增补②；键不在 ⇒
            // Sources::EMPTY 缺省表）＋FoodCeiling 源（键在 ⇒ 列表首元钳
            // [1,300]，键不在 ⇒ Absent 缺省表行）。缺失文案表不阻断数值站。
            let stations_out = domain.station_frames(
                self.local_slot,
                self.hud_row_selector,
                &self.hud_misc,
                self.l10n.as_ref(),
            );
            (list, domain, stations_out)
        };
        if menu.is_none() {
            self.cache.append_map(&self.hud, &mut list);
            // 小地图动态内容数据面（MINIMAP-CONTENT-W 2026-12-22）：组色表
            // 懒装载＋真实世界状态→内容计划（组点/可见性/覆盖框/ping；结构
            // 化行变化才打印）。屏上像素发射＝矩阵供给缺口不造（不造估算比
            // 例映射）。视口域＝本帧表面尺寸（size_w/h 同域）。
            self.minimap_content.ensure_group_colors(&mut self.hud);
            let mut chain = self.driver.chain_mut();
            self.minimap_content.frame(
                &mut chain,
                &snapshot,
                [size_w, size_h],
                self.local_slot,
            );
        }
        // tip 语料纹理挂载（HUD-TIP-W R352；契约 (b)）：war3skins [Default]
        // 名集（bg 对＋四图标名＝tip 发射可引用名面）→语料路径 append 纹理表
        // ——texture_of 闭包按表下标解析；表恒等键逐帧稳定（append-only）＝
        // cache 短路不重建；flags/modes 同形追加＝first_frame 重映射缺省形
        // （0x11/0）。引擎 GPU 纹理装载链＝渲染线沿留（本挂载走既有
        // HudTextureCache 机制）。
        #[cfg(feature = "fontraster")]
        {
            const TIP_TEX_NAMES: [&str; 6] = [
                "ToolTipBackground",
                "ToolTipBorder",
                "ToolTipManaIcon",
                "ToolTipGoldIcon",
                "ToolTipLumberIcon",
                "ToolTipSupplyIcon",
            ];
            for name in TIP_TEX_NAMES {
                if let Some(path) = war3::game_hud::tip_chain::skin_texture_path(name) {
                    if !list.textures.iter().any(|t| t == path) {
                        list.textures.push(path.to_string());
                        list.texture_flags.push(0x11);
                        list.texture_modes.push(0);
                    }
                }
            }
        }
        let (n, true_icons) =
            super::command_card::append_icons(&self.hud, &self.command_plan, &mut list);
        if n > 0 && !self.command_cells_quads_logged {
            println!(
                "CMDBAR-CELLS quads={n} true_icons={true_icons} fallback={}",
                n - true_icons
            );
            self.command_cells_quads_logged = true;
        }
        // 肖像双条条带（SELINFO-PORTRAIT-FACE-W 2026-12-22）：D1 懒建底色×
        // LAZY 几何（固定条块——刷新路无条宽写站＝E-0333 增补 HUD-EV4 static
        // §3 站级普查）。须在 cache.refresh 前＝纹理下标与载荷表同序对齐
        // （命令卡图标同位纪律）；quad 先于 selection_info 文本入列＝文本
        // 层叠条块上。
        self.hud.append_portrait_bar_strips(&mut list);
        self.tally.last_quads = list.quads.len();
        self.cache.refresh(&mut self.hud, &list);
        #[cfg(not(feature = "fontraster"))]
        {
            let _ = &domain;
            let _ = &stations_out;
        }
        // ─────────────────────────
        // 发射级接线（HUD-EMIT-W R342）：真供给域＝几何
        // （`resource_bar_emission_frame`）＋资源栏四项文本。色＝`[0xffffffff;4]` 显式输入（证据只钉
        // 食物色 0xffffffff/0xffff0000——金/木色未钉）。图集页＝`hud_textures` 尾部
        // 直挂（`quad.texture` 下标直索引，encode.rs:144 前置检；绕开 BLP
        // 缓存链——`HudTextureCache` 零改动零 per-frame epoch 抖动；
        // provider `page_base`=cache.entries.len()＝FDF 纹理表运行期稳定基）。
        // ─────────────────────────
        #[cfg(feature = "fontraster")]
        'emit: {
            let frame = match self.hud.resource_bar_emission_frame() {
                Some(f) => f,
                None => {
                    let emission = self.link.emit(&session_hud::EmissionInputs::absent());
                    let eline = session_hud::emission_line(&emission);
                    if self.last_emission.as_deref() != Some(eline.as_str()) {
                        println!("{eline}");
                        self.last_emission = Some(eline);
                    }
                    break 'emit;
                }
            };
            let Some(f) = self.font.as_ref() else {
                let emission = self.link.emit(&session_hud::EmissionInputs::absent());
                let eline = session_hud::emission_line(&emission);
                if self.last_emission.as_deref() != Some(eline.as_str()) {
                    println!("{eline}");
                    self.last_emission = Some(eline);
                }
                break 'emit;
            };
            // 'static 引用拷出（Box::leak 装配面）——provider 持引用不借 self。
            let cache = f.cache;
            let atlas = f.atlas;
            let file = f.file;
            let cjk = f.cjk_cache;
            let chat = f.chat_extra;
            let page_base = self.cache.entries.len() as u32;
            let mut provider =
                AtlasGlyphProvider::new(cache, atlas, page_base).with_font_file(file);
            if let Some(c) = cjk {
                provider = provider.with_cjk_cache(c);
            }
            for (face, cell) in [
                (ChatFontFace::DffnB31, &chat[0]),
                (ChatFontFace::Tt5500m, &chat[1]),
                (ChatFontFace::DfHeiMd, &chat[2]),
            ] {
                if let Some(cell) = cell {
                    provider = provider.with_chat_cache(face, cell);
                }
            }
            let texts = Some(stations_out.texts.each_ref().map(|s| s.as_deref()));
            let mut colours = [war3::game_hud::resources::stations::COLOR_NORMAL; 4];
            if let Some(color) = stations_out.food_color {
                colours[3] = color;
            }
            // The menu owns the physical cursor and clears it on leave, blur
            // or modal entry. Resize updates HudRuntime in the same units.
            let mouse = upper.cursor;
            // 命令按钮 tooltip（DOTA-CMDBAR-INTERACT-W）：悬停格→对象数据
            // （Name/条件/Ubertip/费用）帧；非在局/模态/无命中/离窗清除。
            // 优先级：命令按钮 tip > 覆盖链 tip（资源条盖提示无命令悬停时
            // 照常发射；两者同帧不同时悬停）。
            let tip_active = self.driver.chain().session().phase().is_in_game() && menu.is_none();
            update_command_tooltip_state(
                &self.hud,
                self.cmd_data.as_ref(),
                &self.command_plan,
                &mut self.command_hover,
                &mut self.command_tip,
                mouse,
                tip_active,
            );
            let command_tip = self.command_tip.as_ref().map(|t| t.frame.clone());
            // The resource tooltip is resolved after this frame's enter/leave.
            let display_tip = command_tip.as_ref();
            // 资源栏与提示共用本帧玩家快照、地图覆盖和版本行。税表及缓存上限
            // 仍未接入，不推断维护费提示。盖和条的显式句柄保持原承载。
            let tip_cells = |state: i32| domain.station_value(self.local_slot, state);
            let tip_build =
                self.l10n_domains
                    .as_ref()
                    .map(|(main, fallback)| session_hud::TipBuildInputs {
                        bar: 1,
                        covers: [0, 1, 2, 3],
                        // R355：Q-C 契约安装档探测值（同站面 Env）。
                        row_selector: self.hud_row_selector,
                        sources: self.hud_misc.upkeep_sources(),
                        food_source: self.hud_misc.food_source(),
                        l10n: war3::game_hud::resources::tooltip_keys::L10n {
                            a: main,
                            b: fallback,
                        },
                        cells: &tip_cells,
                        observer_name: "",
                        name_size: 256,
                        ceiling: Some(war3::game_hud::resources::food_cap::global_ceiling(
                            self.hud_row_selector,
                            self.hud_misc.food_source(),
                        )),
                        taxes: None,
                    });
            let inputs = session_hud::EmissionInputs {
                host_px: Some(frame.host_px),
                ui_scale: frame.ui_scale,
                y_scale: frame.y_scale,
                provider: Some(&provider),
                texts,
                colours: Some(colours),
                fps_source: None,
                mem_source: None,
                mouse,
                // tip 域显式输入（HUD-TIP-W R352；先例 R342/R344 absent() 结构化
                // 缺席式——域不齐零 tip 如实）：texture_of＝语料表→路径→纹理表
                // 下标闭包（挂载在 cache.refresh 前——cache.entries.len() 稳定基
                // 含挂载域）；host_428_px＝契约 (a)＝SimpleConsole 命名帧 ctor
                // 填满全屏客户区（ctx 空间 [0,0,w,h]——C-EV10-5 节在档）；tip＝
                // 链上帧回填（`tip_display_frame` show_flag≠0 门读面克隆）。
                texture_of: Some(&|name: &str| -> Option<u32> {
                    war3::game_hud::tip_chain::skin_texture_path(name)
                        .and_then(|p| list.textures.iter().position(|t| t == p))
                        .map(|i| i as u32)
                }),
                tip: display_tip,
                host_428_px: Some([0.0, 0.0, frame.ctx_size[0], frame.ctx_size[1]]),
                tip_build,
            };
            let emission = self.link.emit_xy(&inputs);
            let eline = session_hud::emission_line(&emission);
            if self.last_emission.as_deref() != Some(eline.as_str()) {
                println!("{eline}");
                self.last_emission = Some(eline);
            }
            list.quads.extend(emission.text_quads);
            // tip quad 上屏（HUD-TIP-W R352）：发射门＝show_flag≠0（session_hud
            // 链承载已滤）——文本/纹理下标同表（挂载域含 tip 语料路径）。
            if let Some(t) = emission.tip.as_ref() {
                list.quads.extend(t.quads.iter().cloned());
            }
            if let Some(strings) = &self.l10n {
                list.quads
                    .extend(self.hud.upper_button_text(upper, &provider, strings));
                if let Some(menu) = menu {
                    list.quads
                        .extend(self.hud.esc_menu_text(menu, &provider, strings));
                }
            }
            // 选中信息发射（SELINFO-PORTRAIT-W）：Detail 名帧文本＋肖像双条
            // 文本（读数/色=既有 D1 投影单源；PortraitStats 字号=MiscUI 真档
            // 查取——缺席=双条文本缺席如实）。置于资源/按钮文本之后＝信息栏
            // 域上层无重叠冲突（域不相交）。
            list.quads.extend(
                self.hud
                    .selection_info_quads(&provider, self.portrait_stats_height),
            );
            if let Some(rate) = self.fps.rate() {
                list.quads.extend(war3::render::frameui::fps_overlay_quads(
                    &format!("FPS: {rate:.0}"),
                    [size_w, size_h],
                    war3::game_hud::resources::build_contract::FPS_MEM_HEIGHT,
                    &provider.unnamed_code_frame_face_view(),
                ));
            }
            self.atlas_gpu
                .sync(&gfx.device, &gfx.queue, &atlas.borrow());
        }
        #[cfg(not(feature = "fontraster"))]
        {
            let emission = self.link.emit(&session_hud::EmissionInputs::absent());
            let eline = session_hud::emission_line(&emission);
            if self.last_emission.as_deref() != Some(eline.as_str()) {
                println!("{eline}");
                self.last_emission = Some(eline);
            }
        }
        // 对局相机域读面（CAM-W 2026-12-12）：域值当前值投影→呈现相机
        // （E-0323 C1/C5 球坐标 eye/target×E-0254 WRES-EV FUN_6f0d31d0/
        // FUN_6f0d2ad0 转录单一源=game_camera::from_state；aspect=实际
        // 视口宽/高，E-0295 事实⑮）。up=ẑ 承载与补间/边界沿留=模块文档
        // 声明；车道缺席（None）＝保持装载面相机，不猜缺省。
        // 对局相机补间推进（CAM-TWEEN）：显式帧 dt 供给（本帧入口 ts−上帧
        // ts；原版推进体 delta 精确帧位=沿留㊀——显式输入非引擎语义断言，
        // 与 --timer-clock 同纪律）。车道缺席=零推进（camera_step_dt false）。
        let step_dt = match self.last_step_ts {
            Some(prev) => ((ts_ms - prev).max(0) as f32) / 1000.0,
            None => 0.0,
        };
        self.last_step_ts = Some(ts_ms);
        // 相机地面 z 采样器接线（CAM-RIDE 2026-12-12：九点核 FUN_6f341a70
        // 尾段 out.z=Σw·h/Σw 消费——e0323 增补节 ⑤；地形面在场=每次幂等
        // 赋值同 Arc。车道缺席=set_camera_ground_z false 如实）。
        if let Some(f) = self.geoset_face.as_ref() {
            let g = f.ground_z.clone();
            self.driver.chain_mut().set_camera_ground_z(g);
        }
        // 键盘方向键滚动施加（CAM-KEYSCROLL-EV R453 契约 2/3·写码窗 R454）：
        // 六门供给（in_game=会话相位；余门=沿守缺省面——ScrollGateSupply
        // 缺省登记）→位移 (dx,dy)＝轴分量和×速度因子×dt（KEY_SPEED 因子
        // [cam+0x500] 读数沿守＝缺省 1.0 显式登记）→相机位置直写
        // （camera_scroll_step＝FUN_6f346440 转录面）。车道/相位缺席＝零位移。
        if self.scroll_keys.any_active() {
            let in_game = self.driver.chain().session().phase().is_in_game();
            let supply = ScrollGateSupply {
                in_game,
                ..ScrollGateSupply::default()
            };
            let [dx, dy] = self.scroll_keys.frame_step(&supply, 1.0, step_dt);
            if dx != 0.0 || dy != 0.0 {
                self.driver.chain_mut().camera_scroll_step(dx, dy);
            }
        }
        self.driver.chain_mut().camera_step_dt(step_dt);
        // 鼠标镜头平移（MOUSE-PAN-W 2026-12-18）：中键拖拽（按下首帧捕获
        // 当前相机帧视图投影＋地面 z 平面；每帧反投影光标增量→目标点反向
        // 平移）＋屏幕边缘滚动（光标在客户区边缘带内→轴分量×3000×dt）。
        // 方向语义/带宽/拖拽反投影＝产品显式输入承载（见 camstate::mouse_pan）。
        // 模态 F10 菜单/非在局相位＝取消拖拽并零位移。
        {
            let in_game = self.driver.chain().session().phase().is_in_game();
            let modal = self.match_menu.view(&self.hud).is_some();
            if !in_game || modal {
                self.mouse_pan.cancel_drag();
                self.minimap_input.cancel_capture();
            } else {
                let viewport = [size_w, size_h];
                let vp = self.driver.chain().camera_state().map(|cam| {
                    (
                        game_camera::from_state(cam, size_w, size_h).client_view_proj(),
                        cam.tick_target_position()[2],
                    )
                });
                if let Some((view_proj, z_plane)) = vp {
                    self.mouse_pan.begin_drag(&view_proj, z_plane, viewport);
                }
                let base_supply = ScrollGateSupply {
                    in_game,
                    ..ScrollGateSupply::default()
                };
                let [drag_dx, drag_dy] = self.mouse_pan.drag_delta(viewport, &base_supply);
                let edge_supply = ScrollGateSupply {
                    not_dragging: !self.mouse_pan.is_dragging(),
                    ..base_supply
                };
                let [edge_dx, edge_dy] =
                    self.mouse_pan
                        .edge_delta(viewport, &edge_supply, 1.0, step_dt);
                let (dx, dy) = (drag_dx + edge_dx, drag_dy + edge_dy);
                if dx != 0.0 || dy != 0.0 {
                    self.driver.chain_mut().camera_scroll_step(dx, dy);
                }
            }
        }
        let cam_frame = self
            .driver
            .chain()
            .camera_state()
            .map(|c| game_camera::from_state(c, size_w, size_h));
        if let Some(cf) = cam_frame.as_ref() {
            if let Some(line) = self.camera_log.next_line(ts_ms, || {
                format!(
                    "CAMERA-GAME attached=1 fov={:.6} near={:.3} far={:.3} eye=({:.3},{:.3},{:.3}) target=({:.3},{:.3},{:.3}) aspect={:.4}",
                    cf.scene.fov,
                    cf.scene.near,
                    cf.scene.far,
                    cf.scene.eye[0],
                    cf.scene.eye[1],
                    cf.scene.eye[2],
                    cf.scene.at[0],
                    cf.scene.at[1],
                    cf.scene.at[2],
                    cf.aspect,
                )
            }) {
                println!("{line}");
            }
        }
        // GPU 纹理维护（CPU 缓存 epoch 对齐→全量重传；跨帧 bind 缓存经
        // Frame3d::set_hud_texture_epoch 失效）。
        let epoch = self.cache.epoch;
        if !self.gpu_textures.as_ref().is_some_and(|(e, _)| *e == epoch) {
            let texs: Vec<wgpu::Texture> = self
                .cache
                .entries
                .iter()
                .map(|(w, h, p)| {
                    upload_rgba8_mips(&gfx.device, &gfx.queue, *w, *h, &[(0, p.clone())])
                })
                .collect();
            self.gpu_textures = Some((epoch, texs));
            if let Some(f3) = self.frame3d.as_mut() {
                f3.set_hud_texture_epoch(epoch);
            }
        }
        let Some((_, texs)) = self.gpu_textures.as_ref() else {
            return;
        };
        // HUD 纹理域合并（HUD-EMIT-W R342）：FDF 纹理表＋图集页尾部直挂
        // （`quad.texture` 下标直索引——emission quads 的 tex=page_base+k，
        // page_base=cache.entries.len()；页只增＝下标稳定）。
        #[cfg(feature = "fontraster")]
        let combined = [texs.as_slice(), self.atlas_gpu.textures()].concat();
        #[cfg(feature = "fontraster")]
        let hud_texs = combined.as_slice();
        #[cfg(not(feature = "fontraster"))]
        let hud_texs = texs.as_slice();
        let frame = surface_frame;
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        // 场景 GPU 维护（格式绑定——surface 重配换格式后重建，frame3d 前置
        // 检拒失配故重建先行；None=装配失败降级支。世界模型面=实体驱动
        // 多实例〔E-0249 面① 消费〕，绘制清单逐帧刷新）。
        let view_format = view.texture().format();
        // 覆盖层呈现门控（R269 根因消费；CAM-CONSOLE-GATE R270 门控勘正＝
        // CAM-RIDE 2026-12-12）：原判「全桶 PureColor 才不构建」对混合计划
        // 失效——DotA wpm 四桶含 TileSlot 而纹理载荷=&[] 装载态 ⇒ 判据假 ⇒
        // 诊断纯色黑覆仍入 pass1 叠掉地形（drive7 DEBUG-PASS1 overlay=true
        // ＋矩阵无响应条纹帧实证）。真呈现档=TileSlot 纹理载荷供给（E-0298
        // 未决② 沿留）；本装载域=诊断路径不入对局呈现 ⇒ overlay_gpu 恒不
        // 构建（overlay_face 诊断面保留）。Geoset 主路径单层承载（E-0268
        // 四段序 ①；叠层随真纹理档接入）。
        // 覆盖层承载裁决回退（CAM-OVLGATE2-W·R302 2026-12-13）：R297/R300
        // 定谳＝引擎 overlay 覆盖域＝运行期块/物放置脚印写入域
        // （FUN_6f74e120 写→FUN_6f7178d0 mesh 渲染；装载期空），非 wpm
        // 〔R290 勘误〕非 w3e 角面 rec0〔R297 证伪 R291 源替换〕——rec0 源
        // 产出＝声明形（非引擎等价）不入对局呈现；正确承载＝放置域写入面
        // 落码（R301 沿留·修复窗另派）。Geoset 主路径单层承载。
        let _ = self.overlay_face.as_ref();
        if let Some(f) = self.geoset_face.as_ref() {
            let rebuild = !self
                .geoset_gpu
                .as_ref()
                .is_some_and(|(fmt, _)| *fmt == view_format);
            if rebuild {
                let gpu = build_geoset_gpu(&gfx.device, &gfx.queue, view_format, f)
                    .expect("geoset gpu 构建（CPU 面已过校验）");
                self.geoset_gpu = Some((view_format, gpu));
            }
        }
        // 水体 GPU（R318 WATERWIRE：格式绑定同源重建；CPU 面缺席=None 不建）。
        if let (Some(wf), Some(gf)) = (self.water_face.as_ref(), self.geoset_face.as_ref()) {
            let rebuild = !self
                .water_gpu
                .as_ref()
                .is_some_and(|(fmt, _)| *fmt == view_format);
            if rebuild {
                let gpu = build_water_gpu(&gfx.device, &gfx.queue, view_format, wf, gf)
                    .expect("water gpu 构建（CPU 面已过校验）");
                self.water_gpu = Some((view_format, gpu));
            }
        }
        if let Some(scene) = self.world_scene.as_ref() {
            let rebuild = !self
                .world_gpu
                .as_ref()
                .is_some_and(|(f, _)| *f == view_format);
            if rebuild {
                self.world_gpu =
                    build_world_models_gpu(&gfx.device, &gfx.queue, view_format, scene)
                        .map(|g| (view_format, g));
            }
            if let Some((_, g)) = self.world_gpu.as_mut() {
                g.sync_models(&gfx.device, &gfx.queue, scene);
                g.refresh_draws(scene);
                // 每实体 PRE2 宿主对账（E-0326 增补二：实体新增/移除/换模后同步；
                // 清单可见性/重排只更新归属，状态按实体身份保留）。
                g.sync_particles(&gfx.device, &gfx.queue, view_format, scene);
                // 已应用偏好（显式输入；从未应用=上电 1.0f）。每帧幂等施加，
                // 新建宿主在 sync 内按已应用档继承。
                if let Some(tier) = self.particles_applied {
                    g.particles.apply_particles_pref(tier);
                }
                if !self.particles_logged {
                    self.particles_logged = true;
                    match self.particles_applied {
                        Some(v) => println!(
                            "PARTICLES-PREF input=applied tier={v} scale={:.3} hosts={} (E-0326 增补二 事实⑪：显式已应用输入)",
                            war3::prefs::particles_scale(v),
                            g.particles.host_count(),
                        ),
                        None => println!(
                            "PARTICLES-PREF input=never-applied scale={:.3} hosts={} (E-0326 增补二 事实⑪：上电初值)",
                            war3::prefs::PARTICLE_DENSITY_UNAPPLIED_INIT,
                            g.particles.host_count(),
                        ),
                    }
                }
                // dt 生产轨录接线（E-0326 增补三 事实⑭·R-EV3-1）：每宿主自持
                // `AnimDtProducer` 按 `(now−last)×scale` 生产、写带门旗 0x80 内
                // ×0.001（ms→s）入带；now＝本帧入口时间戳（显式输入，同单位动画
                // 链 now 域）。序列钟载体（R-EV3-2）＝渲染器求值态 SeqTime
                // （`step_external_particles2` 自带）；序列激活面归 E-0332 域。
                g.particles.step_all_from_clock(
                    ts_ms as u32,
                    war3::render::particle2::TIME_SCALE_E0326,
                    &g.renderers,
                );
                // 粒子视空间网格上传（步进之后、绘制 pass 之前）。
                // 对局相机覆盖（CAM-W）：模型层 view_proj/粒子相机对=域值
                // 投影同源矩阵（读面在 gfx 取后——cam_frame 在场时覆盖；
                // upload 消费视图半，须在覆盖之后）。
                if let Some(cf) = cam_frame.as_ref() {
                    g.override_camera(cf.view_proj, cf.view, cf.proj);
                }
                g.upload_particles();
                // 单位动画链呈现步（E-0332 消费注记二）：tick 后取用边界事件载荷、逐实例推进
                // （now＝本帧入口时间戳，显式输入）、姿态顶点缓冲重写——与场景差分同一脚本单位面快照。
                let layer = self
                    .unit_pose
                    .get_or_insert_with(|| UnitPoseLayer::new(&gfx.device, &gfx.queue));
                let attrs = self.driver.chain_mut().unit_attrs_mut();
                layer.step_world(
                    g,
                    scene,
                    &snapshot.script_units,
                    attrs,
                    ts_ms,
                    cam_frame.is_some(),
                );
            }
        }
        // RenderFrame（两面齐备=地形+模型挂接；否则 HUD-only 帧契约合法缺席
        // ——诊断地形不冒充对局内容）→Frame3d 固定三 pass（首 pass 恒
        // Clear 0xff000000，E-0233③）。surface 重配后格式变化→原地换管线。
        let frame3d = self
            .frame3d
            .get_or_insert_with(|| Frame3d::new(&gfx.device, &gfx.queue, gfx.format));
        frame3d.ensure_format(&gfx.device, &gfx.queue, view_format);
        frame3d.set_world_viewport(Some(war3::game_hud::frame_chain::world_viewport()));
        // 水体帧动画（R319 WATERANIM-W：FUN_6f715270 数学单源；dt=显式帧间
        // ts 差秒——首帧/回绕=跳过不猜）。
        let dt = match self.last_ts_ms {
            Some(prev) if ts_ms >= prev => (ts_ms - prev) as f32 / 1000.0,
            _ => 0.0,
        };
        self.last_ts_ms = Some(ts_ms);
        let water_step = self.water_gpu.as_mut().map(|(_, w)| w);
        if let Some(w) = water_step {
            w.step_anim(&gfx.queue, dt);
        }
        // 顶视验证矩阵在创建时写入。对局相机在场时同时启用悬崖背面剔除。
        if let Some((_, ground)) = self.geoset_gpu.as_mut() {
            if let Some(cf) = cam_frame.as_ref() {
                ground.write_world_view_proj(&gfx.queue, &cf.view_proj);
            }
            let fog = cam_frame.as_ref()
                .and(self.driver.chain().terrain_fog_state())
                .and_then(war3::render::model_shading::SceneFog::from_terrain_state);
            ground.write_scene_fog(&gfx.queue, fog);
            if self.tally.presented == 0 {
                println!("SCENE-DISTANCE-FOG {fog:?}");
            }
        }
        let terrain_layer = match (self.geoset_gpu.as_ref(), self.overlay_gpu.as_ref()) {
            // 地面游程带主路径+覆盖层叠层（w42 第②轮 W3 入口；诊断编码
            // 退役——无 geoset 不回落诊断管线）。
            (Some((_, g)), overlay) => TerrainLayer::Geoset {
                ground: g,
                overlay: overlay.map(|(_, o)| o),
                water: self.water_gpu.as_ref().map(|(_, w)| w),
            },
            (None, Some((_, o))) => TerrainLayer::Overlay(o),
            (None, None) => TerrainLayer::None,
        };
        // 水体层同源矩阵（WATER-VP 修复）：构造期=顶视正交验证面，对局相机在
        // 场时须逐帧重写为同源 view_proj（与 headless 线同形；缺此调用=水体
        // 留在正交验证面且 z 域/位置与对局相机错位 ⇒ 不可见）。
        if let (Some(cf), Some((_, water))) = (cam_frame.as_ref(), self.water_gpu.as_ref()) {
            water.write_view_proj(&gfx.queue, &cf.view_proj);
        }
        // 逐实例姿态引用（与绘制清单平行同序；E-0332 消费注记二）——无姿态件＝空表 ⇒ 既有入口。
        let poses: Vec<WindowedPose> = match (
            self.unit_pose.as_ref(),
            self.world_gpu.as_ref(),
            self.world_scene.as_ref(),
        ) {
            (Some(layer), Some((_, g)), Some(scene)) => layer.windowed_poses(g, scene),
            _ => Vec::new(),
        };
        let world_models = self
            .world_gpu
            .as_mut()
            .filter(|(_, g)| !g.draws.is_empty())
            .map(|(_, g)| {
                let WorldModelsGpu {
                    renderers,
                    draws,
                    view_proj,
                    particles,
                    ..
                } = g;
                WorldModels {
                    renderers: &mut renderers[..],
                    draws: &draws[..],
                    view_proj: *view_proj,
                    // 动画时刻=入口墙钟时间戳（显式输入；窗口化非确定域=
                    // menu_preview 同纪律；headless 面恒 0=确定性口径）。
                    anim_ms: Some(ts_ms as f32),
                    // 每实体 PRE2 宿主（同 pass 几何之后发射；生产推进未接线）。
                    particles: Some(particles),
                }
            });
        let rf = RenderFrame {
            terrain: terrain_layer,
            model: ModelSlot::Absent,
            world_models,
            model_anim_ms: None,
            hud: &list,
            hud_textures: hud_texs,
            camera: None,
            // splat 条带（SPLAT-W5b 接线）：每呈现帧 FUN_6f368480 两站（离线
            // 声明=无相机→视域重装站不调〔增补十六 §4〕、门关→站 1 跳、dt_idle=0
            // 通道无 IdleTick 供给）；gpu=None=离线入口无 view_proj 显式缺席。
            splats: Some({
                self.strip.update(None, None);
                self.strip
                    .splat_frame(false, SplatColorInputs::LOCAL_MISCDATA, None)
            }),
        };
        let rendered = frame3d.render_windowed_world(
            &gfx.device,
            &gfx.queue,
            &view,
            rf,
            CLEAR_COLOR,
            &poses,
            cam_frame.as_ref().map(|camera| &camera.view_proj),
        );
        match rendered {
            Ok(outcome) => {
                if self.tally.presented == 0 {
                    let draw_candidates = self.world_gpu.as_ref().map_or(0, |(_, g)| g.draws.len());
                    println!(
                        "SCENE-SUBMIT candidates={draw_candidates} world_instances={} pass_draws={} distance_draws={} particle_batches={} splat_draws={}",
                        outcome.world_model_instances,
                        outcome.world_material_draws[0],
                        outcome.world_material_draws[1],
                        outcome.world_particle_batches,
                        outcome.splat_gpu_draws,
                    );
                }
            }
            Err(e) => {
                drop(view);
                drop(frame);
                self.fail(event_loop, format!("render_frame: {e}"));
                return;
            }
        }
        drop(view);
        gfx.queue.present(frame);
        self.tally.presented += 1;
        let _ = self.fps.observe(Instant::now(), self.tally.presented);
        // 预算判定字段化（gfx 借用在身，不整借 &self）。
        let hit = Self::budget_hit_fields(
            self.budget_frames,
            self.budget_ms,
            self.started,
            self.tally.frames,
        );
        if hit {
            if self.tally.exit_reason == "window-close" {
                self.tally.exit_reason = "budget";
            }
            event_loop.exit();
        } else {
            gfx.window.request_redraw();
        }
    }
}

/// Mirror the client pointer (E-0174 D7) even when the menu captures window input.
fn collect_window_input(
    menu: &mut MatchMenu,
    hud: &HudRuntime,
    input: &mut WinitInputHost,
    mouse_pan: &mut MousePanState,
    event: &WindowEvent,
) -> bool {
    let consumed = menu.on_event(hud, event);
    if !consumed {
        input.on_window_event(event);
    }
    match event {
        WindowEvent::CursorMoved { position, .. } => {
            if consumed {
                input.set_cursor_position(position.x, position.y);
            }
            mouse_pan.on_cursor_moved(position.x as f32, position.y as f32);
        }
        WindowEvent::CursorLeft { .. } => mouse_pan.on_cursor_left(),
        _ => {}
    }
    consumed
}

impl ApplicationHandler for ClientApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gfx.is_some() {
            return;
        }
        let Some(source) = self.window.take() else {
            return;
        };
        // 窗口化支 CW_USEDEFAULT×4（E-0012）：偏好宽高不经窗口化支初始尺寸。
        // 复用支（经菜单托管交接）：沿用菜单窗口句柄——位置/尺寸/离屏态不变。
        let window: Arc<Window> = match source {
            WindowSource::Create(attrs) => match event_loop.create_window(attrs) {
                Ok(w) => Arc::new(w),
                Err(e) => {
                    self.fail(event_loop, format!("create_window: {e:?}"));
                    return;
                }
            },
            WindowSource::Reuse {
                window: reused,
                cursor_position,
            } => {
                if let Some(position) = cursor_position {
                    self.input.set_cursor_position(position.x, position.y);
                    let (x, y) = (position.x as f32, position.y as f32);
                    self.match_menu.set_cursor_position(x, y);
                    self.mouse_pan.on_cursor_moved(x, y);
                }
                println!(
                    "WINDOW-REUSED w={} h={} (经在窗菜单相位交接：同一事件循环同一窗口，E-0012/E-0139 同窗同模式)",
                    reused.inner_size().width,
                    reused.inner_size().height
                );
                reused
            }
        };
        // 窗口化支 CW_USEDEFAULT×4（E-0012）：偏好宽高不经窗口化支初始尺寸。
        // 全屏支（E-0139 选择器命中）：VideoMode 枚举→最近邻匹配→独占全屏
        // （真机验证归 TR-HARNESS；枚举面空/零匹配=结构化回落窗口化）。
        if let Some(prefs) = self.mode_prefs.clone() {
            apply_fullscreen(&window, event_loop, &prefs);
        }
        match WindowGfx::new(window, "game-client-device") {
            Ok(mut gfx) => {
                let size = gfx.window.inner_size();
                gfx.configure(size.width, size.height);
                self.hud.resize_viewport(size.width, size.height);
                self.adapter_label = format!("{:?}", gfx.info);
                self.started.get_or_insert_with(Instant::now);
                self.cadence = WallCadence::new();
                gfx.window.request_redraw();
                self.gfx = Some(gfx);
            }
            Err(e) => self.fail(event_loop, e),
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {}

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        let own = self
            .gfx
            .as_ref()
            .is_some_and(|g| g.window.id() == window_id);
        if !own {
            return;
        }
        if collect_window_input(
            &mut self.match_menu,
            &self.hud,
            &mut self.input,
            &mut self.mouse_pan,
            &event,
        ) {
            if self.match_menu.is_modal() {
                self.minimap_cancel_capture("modal");
                // Releases while modal are consumed, so drop pre-modal holds.
                self.scroll_keys = KeyScrollState::default();
                self.mouse_pan.cancel_drag();
            }
            match self.match_menu.exit {
                Some(MenuExit::Program) => {
                    self.tally.exit_reason = "exit-program";
                    event_loop.exit();
                }
                Some(MenuExit::Match) => self.tally.exit_reason = "quit-match",
                None => {}
            }
            return;
        }
        // 对局窗口左键点选（E-0335 Q4 产品接线面，2026-12-18 消费落码）：
        // 按下→光标近选拾取→写选集（命中 select_only／空点 clear）→HUD
        // 选中态经既有 apply_world 链随帧重渲染。模态 F10 菜单/非在局相位
        // ＝不拾取（引擎 CGameUI 门链沿留）；拾取面=world_entry::pick。
        if matches!(
            &event,
            WindowEvent::MouseInput {
                button: winit::event::MouseButton::Left,
                state: winit::event::ElementState::Pressed,
                ..
            }
        ) {
            let in_game = self.driver.chain().session().phase().is_in_game();
            let modal = self.match_menu.view(&self.hud).is_some();
            if in_game && !modal {
                // 命令格命中优先（DOTA-CMDBAR3-W 沿留②接线·R532）：酒馆售
                // 钮点击消费购买订单，小地图消费按下，其余落世界拾取。
                if !self.hud_left_click() {
                    self.world_left_click();
                }
            }
        }
        // 地图捕获与镜头拖拽的输入分流（MOUSE-PAN-W / MINIMAP-RUNTIME-W）。
        match &event {
            WindowEvent::CursorMoved { .. } => {
                if self.minimap_input.is_captured() {
                    let in_game = self.driver.chain().session().phase().is_in_game();
                    let modal = self.match_menu.view(&self.hud).is_some();
                    if in_game && !modal {
                        if let Some((point, host)) = self.minimap_ctx_cursor() {
                            if let MinimapDrag::Move { target } =
                                self.minimap_input.drag(point, host)
                            {
                                let _ = self.minimap_apply_target(target);
                            }
                        }
                    } else {
                        self.minimap_cancel_capture("inactive");
                    }
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.minimap_cancel_capture("cursor-left");
            }
            WindowEvent::Focused(false) => {
                self.mouse_pan.on_focus(false);
                self.minimap_cancel_capture("focus-lost");
            }
            WindowEvent::MouseInput {
                button: winit::event::MouseButton::Middle,
                state,
                ..
            } => {
                self.mouse_pan
                    .on_middle_button(*state == winit::event::ElementState::Pressed);
            }
            WindowEvent::MouseInput {
                button: winit::event::MouseButton::Left,
                state: winit::event::ElementState::Released,
                ..
            } => {
                if self.minimap_input.release(BUTTON_LEFT) {
                    println!(
                        "MINIMAP-INPUT event=release button={BUTTON_LEFT} captured=0 (MINIMAP-RUNTIME-W R652)"
                    );
                }
            }
            _ => {}
        }
        // 键盘方向键滚动吸收（CAM-KEYSCROLL-EV R453 契约 1·写码窗 R454）：
        // 方向键四 VK→键状态镜像（按下/释放＝0x40060064/66 语义对应）；键码
        // 门→键盘臂→轴域三段单源在 camstate::key_scroll。方向键不入输入环
        // （非会话命令/页面事件域——vk_of 本就不映射＝既有边界一致）。
        if let WindowEvent::KeyboardInput { event: key, .. } = &event {
            if let winit::keyboard::PhysicalKey::Code(code) = key.physical_key {
                let vk = match code {
                    winit::keyboard::KeyCode::ArrowLeft => Some(0x25),
                    winit::keyboard::KeyCode::ArrowUp => Some(0x26),
                    winit::keyboard::KeyCode::ArrowRight => Some(0x27),
                    winit::keyboard::KeyCode::ArrowDown => Some(0x28),
                    _ => None,
                };
                if let Some(vk) = vk {
                    self.scroll_keys
                        .on_key(vk, key.state == winit::event::ElementState::Pressed);
                }
                // 命令按钮热键（DOTA-CMDBAR-INTERACT-W + CMD-CARD-W）：
                // 按下单 ASCII 字母数字→当前计划逐格热键（能力 `ahky`／
                // 销售 `Hotkey` 键或 Tip 色标——全本地语料，零硬编码）→
                // 销售格走购买链、能力格走订单链（`source=hotkey`）。在局
                // 且无模态菜单才触发。
                if key.state == winit::event::ElementState::Pressed && !key.repeat {
                    if let Some(ch) = keycode_char(code) {
                        let in_game = self.driver.chain().session().phase().is_in_game();
                        let modal = self.match_menu.view(&self.hud).is_some();
                        if in_game && !modal {
                            let hit = {
                                let Some(data) = self.cmd_data.as_ref() else {
                                    return;
                                };
                                let plan = &self.command_plan;
                                self.hud.selection_view().and_then(|view| {
                                    let entity = view.entity?;
                                    view.command_bindings.iter().enumerate().find_map(
                                        |(cell, &record)| {
                                            let record = record?;
                                            let ability_hotkey = plan
                                                .iter()
                                                .find(|(c, _)| *c == cell)
                                                .and_then(|(_, e)| e.hotkey());
                                            match ability_hotkey {
                                                Some(h) => ((h as char).to_ascii_lowercase()
                                                    == ch.to_ascii_lowercase())
                                                .then_some((cell, record, entity)),
                                                None => data
                                                    .hotkey_matches(&fourcc_id(record), ch)
                                                    .then_some((cell, record, entity)),
                                            }
                                        },
                                    )
                                })
                            };
                            if let Some((cell, record, entity)) = hit {
                                match self.command_plan.iter().find(|(c, _)| *c == cell) {
                                    Some((
                                        _,
                                        war3::game_hud::cmdbar_cards::CardCell::Ability(a),
                                    )) => {
                                        let (id, order_id, point_order) =
                                            (a.id, a.order_id, a.point_order);
                                        self.run_command_ability(
                                            cell,
                                            id,
                                            order_id,
                                            point_order,
                                            "hotkey",
                                        );
                                    }
                                    _ => self.run_command_purchase(cell, record, entity, "hotkey"),
                                }
                                return;
                            }
                        }
                    }
                }
            }
        }
        match event {
            WindowEvent::CloseRequested => {
                // 关闭请求已入采集环（WM_CLOSE 形态；退出决策在此）。
                self.tally.exit_reason = "window-close";
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                if let Some(gfx) = self.gfx.as_mut() {
                    gfx.configure(size.width, size.height);
                    self.hud.resize_viewport(size.width, size.height);
                    if size.width != 0 && size.height != 0 {
                        gfx.window.request_redraw();
                    }
                }
            }
            WindowEvent::RedrawRequested => self.frame(event_loop),
            // 窗口移动补帧（WINDOW-MOVE-FPS-W）：标题栏拖动进入系统原生模态
            // 移动环（`WM_ENTERSIZEMOVE`）期间，`WM_PAINT` 派发被合并/节流
            // （本机实测从 ~54fps 掉到 ~23fps，帧间隔稳定 ~46ms），而每次移动
            // 的 `WM_WINDOWPOSCHANGED` 仍同步到达并映射为 `Moved`。在 `Moved`
            // 回调内直接渲染一帧，绕开被节流的 `WM_PAINT` 排队；帧内仍以
            // `request_redraw` 续链，稳态节拍不受影响。`frame` 内含重入闸。
            WindowEvent::Moved(_) => self.frame(event_loop),
            _ => {}
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // 优雅关闭：先落 surface/device（raw handle 依赖窗口存活），再落窗口。
        self.gfx.take();
        self.frame3d.take();
        self.gpu_textures.take();
        self.geoset_gpu.take();
        self.world_gpu.take();
        self.unit_pose.take();
    }
}

fn minimap_target_desc(target: MinimapPanTarget) -> String {
    match target {
        MinimapPanTarget::World([x, y]) => format!("target=({x:.3},{y:.3})"),
        MinimapPanTarget::MatrixAbsent => "target=matrix-absent".to_string(),
        MinimapPanTarget::DegenerateBox => "target=degenerate-box".to_string(),
    }
}

/// 命令按钮 tooltip 悬停状态机（DOTA-CMDBAR-INTERACT-W + CMD-CARD-W）：
/// `point`＝ctx 空间光标（None/非在局/模态→清除）→`command_button_at`
/// 命中格→绑定记录（对象 id）→计划分发（能力格=`build_ability_tip_frame`
/// 能力 Profile 面；销售/缺计划格=`build_tip_frame` 单位面）→持有帧供本
/// 帧发射。悬停目标变化才重建并打印一行 `CMD-TIP state=show|absent|clear`
/// （离开/无命中/切选清除 `command_tip=None` 即离场不发射）。
fn update_command_tooltip_state(
    hud: &HudRuntime,
    cmd_data: Option<&super::cmd_tooltip::CommandTipData>,
    plan: &[(usize, war3::game_hud::cmdbar_cards::CardCell)],
    hover: &mut Option<(usize, u32)>,
    tip_slot: &mut Option<super::cmd_tooltip::CommandTip>,
    point: Option<[f32; 2]>,
    active: bool,
) {
    let target = if active {
        point
            .and_then(|p| hud.command_button_at(p))
            .and_then(|cell| {
                let view = hud.selection_view()?;
                let record = view.command_bindings.get(cell).copied().flatten()?;
                Some((cell, record))
            })
    } else {
        None
    };
    if target == *hover {
        return;
    }
    let prev = *hover;
    *hover = target;
    match target {
        Some((cell, record)) => {
            let id = fourcc_id(record);
            let ability_cell = plan.iter().find(|(c, _)| *c == cell).is_some_and(|(_, e)| {
                matches!(e, war3::game_hud::cmdbar_cards::CardCell::Ability(_))
            });
            let built = cmd_data.and_then(|d| {
                if ability_cell {
                    super::cmd_tooltip::build_ability_tip_frame(d, &id)
                } else {
                    super::cmd_tooltip::build_tip_frame(d, &id)
                }
            });
            match built {
                Some(tip) => {
                    println!(
                        "CMD-TIP state=show cell={cell} record={record} id={} gold={} lumber={} food={} stock_max={:?} hotkey={} line1={} line2={} line3={} (DOTA-CMDBAR-INTERACT-W)",
                        tip.id,
                        tip.gold,
                        tip.lumber,
                        tip.food,
                        tip.stock_max,
                        tip.text
                            .hotkey
                            .map(|c| c.to_string())
                            .unwrap_or_else(|| "-".to_string()),
                        log_ascii(&tip.line1),
                        log_ascii(tip.line2.as_deref().unwrap_or("")),
                        log_ascii(tip.line3.as_deref().unwrap_or("")),
                    );
                    *tip_slot = Some(tip);
                }
                None => {
                    println!(
                        "CMD-TIP state=absent cell={cell} record={record} id={id} (DOTA-CMDBAR-INTERACT-W)"
                    );
                    *tip_slot = None;
                }
            }
        }
        None => {
            if let Some((cell, record)) = prev {
                println!(
                    "CMD-TIP state=clear cell={cell} record={record} (DOTA-CMDBAR-INTERACT-W)"
                );
            }
            *tip_slot = None;
        }
    }
}

/// 四字节对象 id（售表槽值＝大端 fourCC 整型）→ id 串（`Hmbr` 等）。
fn fourcc_id(record: u32) -> String {
    String::from_utf8_lossy(&record.to_be_bytes()).to_string()
}

/// 日志安全化：非 ASCII 图形/空格字符替换为 `?`（防控制字符换行）。
fn log_ascii(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_graphic() || c == ' ' {
                c
            } else {
                '?'
            }
        })
        .collect()
}

/// 物理键码→ASCII 字母数字（a-z / 0-9；大写由匹配侧忽略大小写）。
fn keycode_char(code: winit::keyboard::KeyCode) -> Option<char> {
    use winit::keyboard::KeyCode as Kc;
    Some(match code {
        Kc::KeyA => 'a',
        Kc::KeyB => 'b',
        Kc::KeyC => 'c',
        Kc::KeyD => 'd',
        Kc::KeyE => 'e',
        Kc::KeyF => 'f',
        Kc::KeyG => 'g',
        Kc::KeyH => 'h',
        Kc::KeyI => 'i',
        Kc::KeyJ => 'j',
        Kc::KeyK => 'k',
        Kc::KeyL => 'l',
        Kc::KeyM => 'm',
        Kc::KeyN => 'n',
        Kc::KeyO => 'o',
        Kc::KeyP => 'p',
        Kc::KeyQ => 'q',
        Kc::KeyR => 'r',
        Kc::KeyS => 's',
        Kc::KeyT => 't',
        Kc::KeyU => 'u',
        Kc::KeyV => 'v',
        Kc::KeyW => 'w',
        Kc::KeyX => 'x',
        Kc::KeyY => 'y',
        Kc::KeyZ => 'z',
        Kc::Digit0 => '0',
        Kc::Digit1 => '1',
        Kc::Digit2 => '2',
        Kc::Digit3 => '3',
        Kc::Digit4 => '4',
        Kc::Digit5 => '5',
        Kc::Digit6 => '6',
        Kc::Digit7 => '7',
        Kc::Digit8 => '8',
        Kc::Digit9 => '9',
        _ => return None,
    })
}

/// 世界窗口 `MODE` 行（独占循环支与经菜单托管的相位支同一输出面）。
pub(super) fn print_windowed_mode(args: &Args, mode_prefs: Option<&ModePrefs>) {
    println!(
        "MODE windowed=1 fullscreen={} activate-gate={} (winit event loop; wall timestamps generated at entry)",
        mode_prefs.is_some(),
        if args.activate_gate_open { "open" } else { "blocked" },
    );
}

/// 世界窗口应用构造（`--map` 直进窗口模式与经菜单托管的相位壳共用）。
pub(super) fn client_app(launch: WorldLaunch, args: &Args, window: WindowSource) -> ClientApp {
    let WorldLaunch {
        hud_cache,
        driver,
        hud,
        geoset_face,
        overlay_face,
        splat_face,
        water_face,
        world_scene,
        gate,
        mode_prefs,
        input_schedule: _,
        hud_misc,
        hud_row_selector,
        cmd_data,
        local_loading: _,
    } = launch;
    ClientApp::new(
        driver,
        hud,
        hud_cache,
        geoset_face,
        overlay_face,
        splat_face,
        water_face,
        world_scene,
        args,
        gate,
        mode_prefs,
        window,
        hud_misc,
        hud_row_selector,
        cmd_data,
    )
}

/// 世界窗口 GPU 失败收尾（结构化行＋退出码 5；两条入口共用）。
pub(super) fn window_gpu_failed(why: impl std::fmt::Display) -> i32 {
    println!("GPU-FAILED stage=window kind={why}");
    EXIT_GPU
}

/// 世界窗口退出码折算：GFX 失败位优先，否则走统一收尾（退出链＋
/// `PLAYABILITY`＋`SUMMARY`）。事件循环退场后由各入口调用。
pub(super) fn finish_windowed(app: &mut ClientApp, started: Instant) -> i32 {
    if let Some(why) = app.fail.take() {
        return window_gpu_failed(why);
    }
    let adapter = std::mem::take(&mut app.adapter_label);
    let tally = std::mem::take(&mut app.tally);
    // 退出链在事件循环退场后统一执行（CloseRequested/预算/session-exited 同路）。
    finish_run(
        &mut app.driver,
        &mut app.hud,
        &tally,
        &adapter,
        started,
        app.local_slot,
    )
}

#[cfg(test)]
pub(super) fn verify_modal_cursor_routing(hud: &HudRuntime) {
    use war3::game_input::source::NormalizedInput;
    use winit::dpi::PhysicalPosition;
    use winit::event::{DeviceId, ElementState, MouseButton};

    let mut menu = MatchMenu::default();
    let mut input = WinitInputHost::new();
    let mut mouse_pan = MousePanState::default();
    let device_id = DeviceId::dummy();
    let move_to = |[x, y]: [f32; 2]| WindowEvent::CursorMoved {
        device_id,
        position: PhysicalPosition::new(f64::from(x), f64::from(y)),
    };
    let click = |state| WindowEvent::MouseInput {
        device_id,
        state,
        button: MouseButton::Left,
    };
    let press = click(ElementState::Pressed);
    let release = click(ElementState::Released);
    let center = |[left, top, right, bottom]: [f32; 4]| {
        [(left + right) / 2.0, (top + bottom) / 2.0]
    };
    let mut route = |event: &WindowEvent| {
        collect_window_input(&mut menu, hud, &mut input, &mut mouse_pan, event)
    };
    let menu_button = center(hud.upper_button_bounds()[1].expect("Menu upper button"));
    assert!(!route(&move_to(menu_button)));
    assert!(route(&press));
    assert!(route(&release));

    let close_button = center(
        hud.esc_menu_buttons(1)
            .into_iter()
            .find(|button| button.code == 8)
            .expect("return to game button")
            .bounds,
    );
    assert!(route(&move_to(close_button)));
    assert!(route(&press));
    assert!(route(&release));
    assert!(!route(&press));
    assert!(!menu.is_modal());
    let [x, y] = close_button.map(|px| px as i32);
    let pending = input.pending();
    assert_eq!(pending.len(), 2, "one normal move and one post-modal click");
    assert_eq!(
        pending[1].normalized,
        NormalizedInput::MouseButton {
            mask: 1,
            pressed: true,
            x,
            y,
        },
        "the first click must use the position reached while the menu was open"
    );
    assert_eq!(input.last_cursor(), (x, y));
    assert_eq!(mouse_pan.cursor(), Some(close_button));

    let mut route = |event: &WindowEvent| {
        collect_window_input(&mut menu, hud, &mut input, &mut mouse_pan, event)
    };
    assert!(!route(&move_to(menu_button)));
    assert!(route(&press));
    assert!(route(&release));
    assert!(route(&WindowEvent::CursorLeft { device_id }));
    assert!(menu.is_modal());
    assert_eq!(input.pending_len(), 3, "modal leave must not enqueue input");
    assert_eq!(
        mouse_pan.cursor(),
        None,
        "modal leave must clear the camera mirror"
    );

    let reentry = [1.0, 200.0];
    assert!(collect_window_input(
        &mut menu,
        hud,
        &mut input,
        &mut mouse_pan,
        &move_to(reentry),
    ));
    assert_eq!(input.pending_len(), 3, "modal reentry must not enqueue input");
    assert_eq!(input.last_cursor(), (1, 200));
    assert_eq!(mouse_pan.cursor(), Some(reentry));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wall_cadence_monotonic_frame_input() {
        let mut c = WallCadence::new();
        let a = c.next_ts();
        let b = c.next_ts();
        assert!(b >= a, "墙钟时间戳非单调：{a} → {b}");
        assert!(a >= 0 && b >= 0, "时间戳非负：{a} → {b}");
    }

    // WINDOW-MOVE-FPS-W：`Moved` 可同步落在一帧执行期间——闸必须拒绝重入，
    // 出帧后恢复可入。
    #[test]
    fn frame_gate_rejects_reentrant_frame_and_reopens() {
        let mut gate = FrameGate::default();
        assert!(gate.enter());
        assert!(!gate.enter(), "在途帧期间第二次 enter 必须被拒");
        assert!(!gate.enter());
        gate.leave();
        assert!(gate.enter());
        gate.leave();
        assert!(gate.enter());
    }

    // EDGE-FPS-W：相机逐帧移动时 CAMERA-GAME 行按最小间隔节流——首行
    // 即时输出，间隔内即使变化也抑制，到期变化才输出新行/末态行。
    #[test]
    fn camera_log_gate_throttles_changes_to_one_per_interval() {
        let mut gate = CameraLogGate::default();
        let a = || "CAMERA-GAME target=(0.000,0.000,0.000)".to_string();
        let b = || "CAMERA-GAME target=(1.000,0.000,0.000)".to_string();
        assert_eq!(gate.next_line(0, a), Some(a()));
        assert_eq!(gate.next_line(16, b), None, "间隔内变化必须抑制");
        assert_eq!(gate.next_line(999, b), None);
        assert_eq!(gate.next_line(1000, b), Some(b()), "到期变化输出新行");
        assert_eq!(gate.next_line(1500, a), None);
        assert_eq!(gate.next_line(2000, b), None, "到期但回到已输出行不重复");
        assert_eq!(gate.next_line(2500, a), None, "未到下一检查窗不输出");
        assert_eq!(gate.next_line(3000, a), Some(a()), "停稳后到期输出末态行");
    }
}
