//! 对局窗口的共享状态、装配和退出入口。

use std::sync::Arc;
use std::time::Instant;

use war3::camstate::{KeyScrollState, MousePanState};
use war3::devchain::backend::ModePrefs;
use war3::frame_driver::FrameDriver;
use war3::game_hud::minimap::interaction::MinimapInputState;
use war3::game_hud::selection_info::PORTRAIT_STATS_HEIGHT_KEY;
use war3::game_hud::HudRuntime;
use war3::game_input::winit_host::WinitInputHost;
use war3::glue::evtrt::ActivateGate;
#[cfg(feature = "fontraster")]
use war3::menuflow::runtime::FontRuntime;
use war3::render::present::PresentedFps;
use war3::render::splat_host::TerrainSplatStrip;
use war3::render::terrain_geoset_gpu::TerrainGeosetGpu;
use war3::render::terrain_overlay::{OverlayFace, TerrainOverlayGpu};
use war3::render::terrain_water_gpu::TerrainWaterGpu;
use war3::render::window_gfx::WindowGfx;
use war3::render::world_scene::{UnitPoseLayer, WorldModelsGpu, WorldScene};
use war3::render::{wgpu, Frame3d};
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowAttributes};

use super::cli::Args;
use super::client_host::ClientHost;
use super::frame_run::{finish_run, HudTextureCache, Tally};
use super::match_menu::{Exit as MenuExit, MatchMenu};
use super::session_hud::HudSessionLink;
use super::terrain::{GeosetFaceCpu, SplatStripFace, WaterFaceCpu};
use super::world_build::WorldLaunch;
use super::EXIT_GPU;

mod frame;
mod input;
mod lifecycle;

use frame::{CameraLogGate, FrameGate, WallCadence};
#[cfg(test)]
pub(super) use input::verify_modal_cursor_routing;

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
