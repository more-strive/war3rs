//! 窗口化对局的输入收集、事件循环、GPU 初始化和逐帧呈现。

use std::sync::Arc;
use std::time::Instant;

use war3::devchain::backend::{nearest_mode, ModePrefs, ModeRecord};
#[cfg(feature = "fontraster")]
use war3::font::misc_ui::ChatFontFace;
use war3::frame_driver::FrameDriver;
use war3::game_hud::HudRuntime;
use war3::game_input::winit_host::WinitInputHost;
use war3::glue::evtrt::ActivateGate;
#[cfg(feature = "fontraster")]
use war3::menuflow::runtime::FontRuntime;
use war3::netcmd::SendGateReadings;
use war3::render::frame3d::{PoseRef, WorldModels};
use war3::render::terrain_geoset_gpu::TerrainGeosetGpu;
use war3::render::terrain_overlay::{OverlayFace, TerrainOverlayGpu};
use war3::render::world_scene::{
    build_world_models_gpu, UnitPoseLayer, WorldModelsGpu, WorldScene,
};
#[cfg(feature = "fontraster")]
use war3::render::AtlasGlyphProvider;
use war3::render::{
    derive_present_mode, derive_surface_config, select_adapter_index, upload_rgba8_mips, wgpu,
    Frame3d, ModelSlot, RenderFrame, TerrainLayer, CLEAR_COLOR, WINDOW_TITLE,
};
use war3::world_entry::ChainPhase;
use war3::world_state::ScriptUnitsFace;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Fullscreen, Window, WindowAttributes};

use super::cli::Args;
use super::client_host::ClientHost;
use super::frame_run::{finish_run, push_frame_audited, HudTextureCache, Tally};
use super::game_camera;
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

// ---------------------------------------------------------------------------
// 窗口模式：winit 事件循环 + surface 直绘呈现（menu_preview 同源工程胶水）
// ---------------------------------------------------------------------------

struct WindowGfx {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    format: wgpu::TextureFormat,
    present_mode: wgpu::PresentMode,
    alpha_mode: wgpu::CompositeAlphaMode,
    info: wgpu::AdapterInfo,
    window: Arc<Window>,
}

/// 三段适配器请求（**w45 定谳序**，与 menuflow `window_gfx` 单一源对齐——
/// 2026-12-04 缺陷刀：本副本仍为 ADR-0002 §3 旧序〔首段 `force_fallback_
/// adapter=true`=WARP 优先且几乎必中〕，世界相位窗口恒落 Microsoft Basic
/// Render Driver ⇒ 呈现黑屏/丢 UI，即 w45 定谳的「WARP→DWM 合成路径缺陷」
/// ——w45 修菜单侧时本姊妹胶水漏改）：①常规请求（硬适配器）→②枚举+
/// `select_adapter_index`→③WARP 兜底（无独显机仍可窗）。无头验收面仍
/// WARP（ADR-0002 §3 两域分离不变）。
fn window_gfx(window: Arc<Window>) -> Result<WindowGfx, String> {
    let instance = war3::render::headless_instance();
    let surface = instance
        .create_surface(window.clone())
        .map_err(|e| format!("create_surface: {e:?}"))?;
    let adapter = match war3::render::pollster::block_on(instance.request_adapter(
        &wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::None,
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
            apply_limit_buckets: false,
        },
    )) {
        Ok(a) => Some(a),
        Err(_) => {
            let adapters = war3::render::pollster::block_on(
                instance.enumerate_adapters(wgpu::Backends::all()),
            );
            let infos: Vec<wgpu::AdapterInfo> = adapters.iter().map(|a| a.get_info()).collect();
            select_adapter_index(&infos)
                .filter(|&i| adapters[i].is_surface_supported(&surface))
                .map(|i| adapters[i].clone())
                .or_else(|| {
                    war3::render::pollster::block_on(instance.request_adapter(
                        &wgpu::RequestAdapterOptions {
                            power_preference: wgpu::PowerPreference::None,
                            force_fallback_adapter: true,
                            compatible_surface: Some(&surface),
                            apply_limit_buckets: false,
                        },
                    ))
                    .ok()
                })
        }
    };
    let adapter = adapter.ok_or_else(|| "no-adapter".to_string())?;
    let info = adapter.get_info();
    let (device, queue) =
        war3::render::pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("game-client-device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::default(),
            trace: wgpu::Trace::Off,
        }))
        .map_err(|e| format!("request_device: {e:?}"))?;
    let caps = surface.get_capabilities(&adapter);
    // 格式选择（w45 定谳另一半，menuflow 同源）：**首个非 sRGB 优先**——
    // Intel Arc/Vulkan 下 sRGB swapchain 呈现丢 UI pass 输出（3D 层在、
    // HUD 全不可见）；帧缓冲无 gamma=原版固定管线口径。
    let (format, present_mode, alpha_mode) = match (
        caps.formats.iter().copied().find(|f| !f.is_srgb()),
        derive_present_mode(&caps.present_modes),
        caps.alpha_modes.first().copied(),
    ) {
        (Some(f), Some(p), Some(a)) => (f, p, a),
        _ => match (
            caps.formats.first().copied(),
            derive_present_mode(&caps.present_modes),
            caps.alpha_modes.first().copied(),
        ) {
            (Some(f), Some(p), Some(a)) => (f, p, a),
            _ => return Err("surface-capability-empty".to_string()),
        },
    };
    Ok(WindowGfx {
        device,
        queue,
        surface,
        format,
        present_mode,
        alpha_mode,
        info,
        window,
    })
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
    Reuse(Arc<Window>),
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
    unit_face: ScriptUnitsFace,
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
    /// 上帧 CAMERA-GAME 行（变化才打印——域值投影面抑制口径，CAM-W）。
    last_camera_line: Option<String>,
    /// 上帧入口时间戳（补间推进 dt 供给；None=首帧零推进，CAM-TWEEN）。
    last_step_ts: Option<i32>,
    /// 对局字体栈（fontraster 门内；HUD-EMIT-W R342——装配核
    /// `assemble_font_reads` 读取闭包注入 `HudRuntime::read_bytes`；None=
    /// 门关/装载失败＝发射文本域缺席如实）。
    #[cfg(feature = "fontraster")]
    font: Option<FontRuntime>,
    /// 图集页 GPU 纹理（追加式——`quad.texture` 下标直索引
    /// `hud_textures`，encode.rs:144 前置检；页只增不下撤＝atlas 页
    /// 追加不变式）。
    atlas_gpu: Vec<wgpu::Texture>,
    /// 已上传图集页数（增量上传基线；fontraster 门内增量上传段消费）。
    #[cfg(feature = "fontraster")]
    atlas_pages_uploaded: usize,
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
}

impl ClientApp {
    /// `window`＝世界窗口来源（自建／复用菜单窗口，见 [`WindowSource`]）。
    fn new(
        driver: FrameDriver<ClientHost>,
        mut hud: HudRuntime,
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
        // L10n 双表（HUD-EMIT-W2 R344；HUD-TIP-W R352 域本体随持）：GlobalStrings
        // 主表＋InfoPanelStrings 回退表——E-0246 事实①回退查取语义；装载失败=
        // 结构化缺席行（维护帧文本缺席如实）。
        let l10n_domains = {
            let mut read = |name: &str| hud.read_bytes(name);
            let mut load = |path: &str| -> Option<war3::fdf::tree::StringDomain> {
                let raw = read(path).ok()?;
                let text = String::from_utf8(raw).ok()?;
                war3::fdf::parse(&text).ok().map(|doc| {
                    war3::fdf::tree::StringDomain::from_documents(std::iter::once(&doc))
                        .expect("StringList 域构建（语料档门内）")
                })
            };
            match (
                load("UI\\FrameDef\\GlobalStrings.fdf"),
                load("UI\\FrameDef\\InfoPanelStrings.fdf"),
            ) {
                (Some(main), Some(fallback)) => {
                    let tables =
                        war3::glue::getstr::GetStringTables::from_domains(&main, &fallback);
                    println!(
                        "L10N ok main={} fallback={}",
                        tables.len_main(),
                        tables.len_fallback()
                    );
                    Some((main, fallback))
                }
                (main, fallback) => {
                    println!(
                        "L10N-MISSING global={} infopanel={} (维护帧文本缺席如实)",
                        main.is_some(),
                        fallback.is_some()
                    );
                    None
                }
            }
        };
        let l10n = l10n_domains.as_ref().map(|(main, fallback)| {
            war3::glue::getstr::GetStringTables::from_domains(main, fallback)
        });
        // H9 四盖绑定（handler＝`[bar+0x160]` 槽值＝Ordinal_401(0x10b) 分配
        // id——build_contract HANDLER_ALLOC 在档；HUD-EMIT-W2 R344 命中域
        // 接线——未绑＝命中环不派发）。
        let mut link = HudSessionLink::new(args.local_slot);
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
            cache: HudTextureCache::default(),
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
            unit_face: ScriptUnitsFace::empty(),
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
            gate,
            mode_prefs,
            timer_clock: args.timer_clock,
            local_slot: args.local_slot,
            particles_applied: args.particles_applied,
            particles_logged: false,
            link,
            last_wiring: None,
            last_emission: None,
            last_camera_line: None,
            last_step_ts: None,
            #[cfg(feature = "fontraster")]
            font,
            atlas_gpu: Vec::new(),
            #[cfg(feature = "fontraster")]
            atlas_pages_uploaded: 0,
            l10n,
            hud_misc,
            hud_row_selector,
            l10n_domains,
        }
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

    /// 一帧：入口显式时间戳+输入环排空 → FrameDriver（固定序五步）→
    /// RenderFrame（HUD DrawList → clear→直绘→present）。
    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        let ts_ms = self.cadence.next_ts();
        // 场景差分（脚本单位面=车道活记录投影；E-0253 U-D3×E-0281——逐帧
        // 收面，新增/移动/移除即时入场景；单位模型装载走 HUD 同一读档闭包）。
        if let Some(scene) = self.world_scene.as_mut() {
            let face = self.driver.chain().world_state().script_units;
            scene.update_script_units(&face, |p| self.hud.read_texture_bytes(p));
            self.unit_face = face;
        }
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
        // 会话→HUD 接线三腿（W2 班线F；HUD 触点=逐帧）：域快照（车道在场=
        // 拷出快照/缺席=显式空投影）→ 相位/资源读数/结果码投影 → 发射级
        // （HUD-SESSION-W：缺省域=发射显式输入域〔字形/纹理/鼠标/宿主矩形
        // ——R140 登记〕未收口=零发射记录如实）→ 首帧面。变化才打印（逐帧
        // 面抑制；行=接线/发射报告结构化单行）。HUD-EMIT-W R342：发射级
        // 从缺席态接线——真供给域（几何=resource_bar_emission_frame／文本=
        // station_texts／FPS 站显式源）在 cache.refresh 之后走 `link.emit`
        // （page_base=cache.entries.len() 稳定基——FDF 纹理表运行期不变）；
        // 门关/字体栈缺席/帧面缺席＝absent() 如实（结构化行保留）。
        #[cfg_attr(not(feature = "fontraster"), allow(unused_mut))]
        let (mut list, stats, readout, stations_out) = {
            let domain: ResourceProjection = session_hud::domain_snapshot(
                self.driver.chain_mut(),
                &session_hud::domain_slots(self.local_slot, None),
            );
            let wiring = self
                .link
                .apply(&mut self.hud, self.driver.chain().session(), &domain);
            let line = session_hud::wiring_line(&wiring);
            if self.last_wiring.as_deref() != Some(line.as_str()) {
                println!("{line}");
                self.last_wiring = Some(line);
            }
            let (list, stats) = self.hud.first_frame();
            // 站面全链（HUD-EMIT-W2 R344 建立；HUD-EMIT-W3 R350 源侧接线）：
            // Env＝L10n 双表文案闭包＋阈值表两源＝地图 Misc 覆盖档
            // `UpkeepUsage`（CMiscCustom war3map 域承载——源 A，源 B=
            // war3campaign 域恒空，E-0333 Q1③＋E-0337 增补②；键不在 ⇒
            // Sources::EMPTY 缺省表）＋FoodCeiling 源（键在 ⇒ 列表首元钳
            // [1,300]，键不在 ⇒ Absent 缺省表行——Q1②）＋row_selector=0
            // 显式输入（上游＝ROC/TFT 版本旗，启动体 FUN_6f029470 回放
            // 魔数门/源序号——E-0333 增补 Q-C 在档；客户端版本旗输入面
            // 未接线＝沿留）——四帧真值（Gold/Lumber/Upkeep/Supply）。
            let stations_out = self.l10n.as_ref().and_then(|tables| {
                let cells = |state: i32| domain.state_value(self.local_slot, state);
                let texts = |key: war3::game_hud::resources::upkeep::TextKey| {
                    let name = war3::game_hud::resources::tooltip_keys::key_name(key);
                    tables.get(&name, 256)
                };
                let mut table = war3::game_hud::resources::upkeep::TableCache::new();
                let mut food_cache = war3::game_hud::resources::food_cap::Cache::new();
                let mut env = war3::game_hud::resources::stations::Env {
                    table: &mut table,
                    // R355：Q-C 契约安装档探测值（War3x.mpq 在 ⇒ 1＝TFT
                    // 行；显式 0 先例升级——回放闸接线沿留照录）。
                    row_selector: self.hud_row_selector,
                    sources: self.hud_misc.upkeep_sources(),
                    food: &mut food_cache,
                    food_source: self.hud_misc.food_source(),
                    texts: &texts,
                    observer_name: "",
                    name_size: 256,
                };
                war3::game_hud::resources::stations::readout(&cells, None, &mut env)
            });
            (list, stats, wiring.readout, stations_out)
        };
        self.tally.last_quads = stats.quads;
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
        self.cache.refresh(&mut self.hud, &list);
        #[cfg(not(feature = "fontraster"))]
        {
            let _ = &readout;
            let _ = &stations_out;
        }
        let Some(gfx) = self.gfx.as_mut() else {
            return;
        };
        // ─────────────────────────
        // 发射级接线（HUD-EMIT-W R342）：真供给域＝几何
        // （`resource_bar_emission_frame`）＋文本（`station_texts` Gold/Lumber
        // 两帧真值；Upkeep/Supply 显式缺席沿守）＋FPS 站显式源
        // （读原语在档转录＝e0333 消费注记七 G 节：now_tick=`FUN_6f154d30`
        // ＝GetTickCount 毫秒 thunk〔节流窗 0x2710/0xfa 量纲＝毫秒定谳〕、
        // frame_count=`FUN_6f0e3510(7)`＝[device+0x34+0x50] 通道 7 计数读；
        // **计数写方未转录**＝ts_ms/帧计数显式供给非引擎语义断言——R140
        // 同纪律沿守）；色＝`[0xffffffff;4]` 显式输入（证据只钉
        // 食物色 0xffffffff/0xffff0000——金/木色未钉）。命中域/tip 域缺席沿守
        // （winit 光标与 tooltip 构建链未接线）。图集页＝`hud_textures` 尾部
        // 直挂（`quad.texture` 下标直索引，encode.rs:144 前置检；绕开 BLP
        // 缓存链——`HudTextureCache` 零改动零 per-frame epoch 抖动；
        // provider `page_base`=cache.entries.len()＝FDF 纹理表运行期稳定基）。
        // ─────────────────────────
        #[cfg(feature = "fontraster")]
        let atlas_pages: Option<Vec<(u32, u32, Vec<u8>)>> = 'emit: {
            let _ = &readout;
            let frame = match self.hud.resource_bar_emission_frame() {
                Some(f) => f,
                None => {
                    let emission = self.link.emit(&session_hud::EmissionInputs::absent());
                    let eline = session_hud::emission_line(&emission);
                    if self.last_emission.as_deref() != Some(eline.as_str()) {
                        println!("{eline}");
                        self.last_emission = Some(eline);
                    }
                    break 'emit None;
                }
            };
            let Some(f) = self.font.as_ref() else {
                let emission = self.link.emit(&session_hud::EmissionInputs::absent());
                let eline = session_hud::emission_line(&emission);
                if self.last_emission.as_deref() != Some(eline.as_str()) {
                    println!("{eline}");
                    self.last_emission = Some(eline);
                }
                break 'emit None;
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
            let st = stations_out.as_ref().map(session_hud::station_texts_full);
            let texts = st.as_ref().map(|a| {
                [
                    a[0].as_deref(),
                    a[1].as_deref(),
                    a[2].as_deref(),
                    a[3].as_deref(),
                ]
            });
            let colours = stations_out
                .as_ref()
                .map(session_hud::station_colours_full)
                .unwrap_or([0xffff_ffffu32; 4]);
            // 命中域鼠标读数（HUD-EMIT-W2 R344）：winit 物理像素→ctx 空间
            // 映射（窗口实际尺寸→ctx 比例——显式接线选择；纯函数核
            // `cursor_to_ctx_px`＝套件 T04 向量域）。None=无光标读数＝命中
            // 环不派发如实。
            let mouse = {
                // winit 0.30 无 Window::cursor_position——客户域物理像素已由
                // WinitInputHost::on_cursor_moved 捕获（窗口化事件循环喂入）。
                let (cx, cy) = self.input.last_cursor();
                let s = gfx.window.inner_size();
                Some(war3::game_hud::first_frame::cursor_to_ctx_px(
                    [cx, cy],
                    [s.width, s.height],
                    frame.ctx_size,
                ))
            };
            // tip 链帧回填（HUD-TIP-W R352）：show_flag≠0 门读面克隆——
            // `tip_display_frame`；None＝未构建/已隐＝tip 发射缺席如实。
            let chain_tip = self.link.tip_display_frame().cloned();
            // tip 构建体输入束（HUD-TIP-W R352）：l10n 域引用＋本机槽记录
            // 闭包（域快照重取＝发射块内独立拷出，与站面块域分离）；税表/
            // 上限缺省（BSS 0x6fbb80e8/0x6fbb8110＋`FUN_6f029ec0` 未 dump＝
            // None＝upkeep 盖构建缺席登记，不猜补）；covers=[0,1,2,3]／bar=1
            // ＝句柄值面未建模显式选择非引擎语义断言；阈值/食物源＝
            // Sources::EMPTY/Absent 先例沿守（R350 hud_misc 落库后 tip 食物
            // 支可同步改引其源）。
            let tip_cells_dom =
                session_hud::domain_snapshot(self.driver.chain_mut(), &[self.local_slot]);
            let tip_cells = |state: i32| tip_cells_dom.state_value(self.local_slot, state);
            let tip_build =
                self.l10n_domains
                    .as_ref()
                    .map(|(main, fallback)| session_hud::TipBuildInputs {
                        bar: 1,
                        covers: [0, 1, 2, 3],
                        // R355：Q-C 契约安装档探测值（同站面 Env）。
                        row_selector: self.hud_row_selector,
                        sources: war3::game_hud::resources::upkeep::Sources::EMPTY,
                        food_source: war3::game_hud::resources::food_cap::Source::Absent,
                        l10n: war3::game_hud::resources::tooltip_keys::L10n {
                            a: main,
                            b: fallback,
                        },
                        cells: &tip_cells,
                        observer_name: "",
                        name_size: 256,
                        ceiling: None,
                        taxes: None,
                    });
            let inputs = session_hud::EmissionInputs {
                host_px: Some(frame.host_px),
                ui_scale: frame.ui_scale,
                y_scale: frame.y_scale,
                provider: Some(&provider),
                texts,
                colours: Some(colours),
                // FPS 站源（HUD-EMIT-W3 R350 精化）：now_tick＝会话起点
                // 毫秒＝GetTickCount 同量纲（e0333 消费注记七 G 节定谳，
                // 节流窗 Δ 语义量纲保真；会话起点起算＝显式输入非引擎
                // 全域 tick 断言）；frame_count＝本会话帧计数＝通道 7
                // 计数读原语的显式替身（**计数写方未转录**＝值语义非
                // 引擎断言——EmissionInputs 域注记同步）。
                fps_source: Some(session_hud::FpsSource {
                    now_tick: ts_ms as u32,
                    frame_count: self.tally.frames as i32,
                }),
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
                tip: chain_tip.as_ref(),
                host_428_px: Some([0.0, 0.0, frame.ctx_size[0], frame.ctx_size[1]]),
                tip_build,
            };
            let emission = self.link.emit(&inputs);
            let eline = session_hud::emission_line(&emission);
            if self.last_emission.as_deref() != Some(eline.as_str()) {
                println!("{eline}");
                self.last_emission = Some(eline);
            }
            list.quads.extend(emission.text_quads);
            list.quads.extend(emission.fps_quads);
            // tip quad 上屏（HUD-TIP-W R352）：发射门＝show_flag≠0（session_hud
            // 链承载已滤）——文本/纹理下标同表（挂载域含 tip 语料路径）。
            if let Some(t) = emission.tip.as_ref() {
                list.quads.extend(t.quads.iter().cloned());
            }
            break 'emit Some(provider.page_payloads());
        };
        #[cfg(not(feature = "fontraster"))]
        let atlas_pages: Option<Vec<(u32, u32, Vec<u8>)>> = {
            let emission = self.link.emit(&session_hud::EmissionInputs::absent());
            let eline = session_hud::emission_line(&emission);
            if self.last_emission.as_deref() != Some(eline.as_str()) {
                println!("{eline}");
                self.last_emission = Some(eline);
            }
            None
        };
        #[cfg(not(feature = "fontraster"))]
        let _ = atlas_pages;
        // 图集页增量上传（页只增不下撤＝atlas 追加不变式）。
        #[cfg(feature = "fontraster")]
        if let Some(pages) = atlas_pages.as_ref() {
            while self.atlas_pages_uploaded < pages.len() {
                let (w, h, p) = &pages[self.atlas_pages_uploaded];
                self.atlas_gpu.push(upload_rgba8_mips(
                    &gfx.device,
                    &gfx.queue,
                    *w,
                    *h,
                    &[(0, p.clone())],
                ));
                self.atlas_pages_uploaded += 1;
            }
        }
        // 对局相机域读面（CAM-W 2026-12-12）：域值当前值投影→呈现相机
        // （E-0323 C1/C5 球坐标 eye/target×E-0254 WRES-EV FUN_6f0d31d0/
        // FUN_6f0d2ad0 转录单一源=game_camera::from_state；aspect=实际
        // 视口宽/高，E-0295 事实⑮）。up=ẑ 承载与补间/边界沿留=模块文档
        // 声明；车道缺席（None）＝保持装载面相机，不猜缺省。
        let (size_w, size_h) = {
            let s = gfx.window.inner_size();
            (s.width as f32, s.height as f32)
        };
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
        self.driver.chain_mut().camera_step_dt(step_dt);
        let cam_frame = self
            .driver
            .chain()
            .camera_state()
            .map(|c| game_camera::from_state(c, size_w, size_h));
        if let Some(cf) = cam_frame.as_ref() {
            let line = format!(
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
                size_w / size_h,
            );
            if self.last_camera_line.as_deref() != Some(line.as_str()) {
                println!("{line}");
                self.last_camera_line = Some(line);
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
        let mut hud_texs: Vec<wgpu::Texture> = texs.clone();
        hud_texs.extend(self.atlas_gpu.iter().cloned());
        let frame = match gfx.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f)
            | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            _ => {
                // 呈现期 surface 异常：等待 Resized 重配（shell.rs 同口径）。
                return;
            }
        };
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
                if let Some(attrs) = attrs {
                    layer.step(g, scene, &self.unit_face, attrs, ts_ms);
                }
            }
        }
        // RenderFrame（两面齐备=地形+模型挂接；否则 HUD-only 帧契约合法缺席
        // ——诊断地形不冒充对局内容）→Frame3d 固定三 pass（首 pass 恒
        // Clear 0xff000000，E-0233③）。surface 重配后格式变化→原地换管线。
        let frame3d = self
            .frame3d
            .get_or_insert_with(|| Frame3d::new(&gfx.device, &gfx.queue, gfx.format));
        frame3d.ensure_format(&gfx.device, &gfx.queue, view_format);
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
        // 地形层同矩阵（CAM-W）：Geoset 顶点=世界坐标，层矩阵=构造期顶视
        // 正交验证面（GeosetRasterView）——对局相机在场时逐帧重写为同源
        // view_proj（queue 序：write_buffer 先于同帧提交的 draw 读）。
        if let (Some(cf), Some((_, ground))) = (cam_frame.as_ref(), self.geoset_gpu.as_ref()) {
            ground.write_view_proj(&gfx.queue, &cf.view_proj);
        }
        // 逐实例姿态引用（与绘制清单平行同序；E-0332 消费注记二）——无姿态件＝空表 ⇒ 既有入口。
        let poses: Vec<Option<PoseRef>> = match (
            self.unit_pose.as_ref(),
            self.world_gpu.as_ref(),
            self.world_scene.as_ref(),
        ) {
            (Some(layer), Some((_, g)), Some(scene)) => layer.pose_refs(g, scene),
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
            hud_textures: &hud_texs,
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
        let rendered = if poses.is_empty() {
            frame3d.render_frame(&gfx.device, &gfx.queue, &view, rf, CLEAR_COLOR)
        } else {
            frame3d.render_frame_posed(&gfx.device, &gfx.queue, &view, rf, CLEAR_COLOR, &poses)
        };
        match rendered {
            Ok(_outcome) => {}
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
            WindowSource::Reuse(reused) => {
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
        match window_gfx(window) {
            Ok(gfx) => {
                let size = gfx.window.inner_size();
                let mut config = derive_surface_config(
                    size.width,
                    size.height,
                    gfx.format,
                    gfx.present_mode,
                    gfx.alpha_mode,
                );
                // COPY_SRC 恒开（w45 定谳，menuflow 侧同源）：swapchain 图像
                // usage 集影响驱动呈现同步路径——本机 A/B 实证不带时偶丢
                // UI pass 输出；恒开=诊断门与呈现共用一配置。
                config.usage |= wgpu::TextureUsages::COPY_SRC;
                gfx.surface.configure(&gfx.device, &config);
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
        // 输入采集（P1 客户端窗口输入面，E-0174 归属窗收口）：键盘/鼠标/
        // 滚轮/焦点/关闭先入帧间采集环，帧时一次排空喂 FrameDriver 步①；
        // 未证族（鼠标命令面/ESC 键码域等）=结构化注记零伪造命令。
        self.input.on_window_event(&event);
        match event {
            WindowEvent::CloseRequested => {
                // 关闭请求已入采集环（WM_CLOSE 形态；退出决策在此）。
                self.tally.exit_reason = "window-close";
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                if let Some(gfx) = self.gfx.as_mut() {
                    let mut config = derive_surface_config(
                        size.width,
                        size.height,
                        gfx.format,
                        gfx.present_mode,
                        gfx.alpha_mode,
                    );
                    // COPY_SRC 恒开（w45 定谳；重配两路同源，resumed 处注记）。
                    config.usage |= wgpu::TextureUsages::COPY_SRC;
                    gfx.surface.configure(&gfx.device, &config);
                }
                if let Some(gfx) = self.gfx.as_ref() {
                    gfx.window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => self.frame(event_loop),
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
    } = launch;
    ClientApp::new(
        driver,
        hud,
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

/// 窗口化对局（**独占事件循环支**＝`--map` 直进窗口模式：本进程不经在窗菜单
/// 相位，事件循环在此唯一一次创建）。经菜单托管交接的在窗链路不走本函数
/// ——见 `phase.rs`（DOTA-START-W 2026-12-12，菜单台账 R202）。
pub(super) fn run_windowed(launch: WorldLaunch, args: &Args, started: Instant) -> i32 {
    print_windowed_mode(args, launch.mode_prefs.as_ref());
    let event_loop = match EventLoop::builder().build() {
        Ok(el) => el,
        Err(e) => {
            println!("GPU-FAILED stage=event-loop kind={e:?}");
            return EXIT_GPU;
        }
    };
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = client_app(
        launch,
        args,
        WindowSource::Create(Window::default_attributes().with_title(WINDOW_TITLE)),
    );
    if let Err(e) = event_loop.run_app(&mut app) {
        println!("GPU-FAILED stage=run_app kind={e:?}");
        return EXIT_GPU;
    }
    finish_windowed(&mut app, started)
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
}
