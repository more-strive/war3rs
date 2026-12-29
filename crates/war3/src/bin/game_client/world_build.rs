//! game_client 世界相位装配（`launch_world`；DOTA-START-W 2026-12-12，菜单台账
//! R202）。本文件＝`main.rs` 的 `real_main` 世界段**机械搬出**（函数体零改动，
//! 仅失败出口由「进程返回码」改 `Err(码)`、窗口模式选择器实参加 `hosted_window`
//! 等价位）——把装配与「在哪个事件循环上跑」解耦：无头／`--map` 直进窗口／
//! 经菜单托管的窗口相位三条入口共用同一装配序。
//!
//! 装配序与证据锚不变（原 `real_main` 0b–5 段注记原样随体）：输入脚本→窗口
//! 模式选择（E-0139/E-0142）→安装根前检→`LoadSession`（菜单 Play 交接=
//! `from_play_request`）→HUD 绑定（E-0209）→场景 CPU 面→`WorldEntryChain`＋
//! `FrameDriver`→脚本引导（E-0211 J3／E-0330 G12）→JASS 门→世界启动（E-0231
//! 事实A）→英雄常量→`main`@世界启动期→开跑站链（`--open-gate` 显式注入）。
//!
//! `hosted_window`（窗口模式一致性的工程承载，非新行为面）：经在窗菜单相位交接
//! 时为真——菜单窗口相位＝进程已选窗口化（E-0012/E-0139：窗口/全屏启动时一次
//! 选定，菜单与对局同窗同模式），等价 `-window` 开关对选择器生效；`--fullscreen`
//! 显式请求仍走选择器全屏支（选择器单源不动）。`WINDOW-MODE` 行输出面不变。

use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::assetflow::AssetFlow;
use war3::devchain::backend::{fullscreen_select, ModePrefs};
use war3::entity_store::DooFamilyBands;
use war3::frame_driver::FrameDriver;
use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::game_input::source::NormalizedInput;
use war3::game_session::{GameSession, LoadPolicy, LoadSession, StartOutcome};
use war3::glue::evtrt::ActivateGate;
use war3::loadsrc::progress::{SLICE_005, SLICE_MAP, SLICE_STEP};
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::netcmd::chain::{ChainRecord, EVENT_FLAG_PARSED};
use war3::objdb::{EffectChain, UnitObjDb};
use war3::prefs::RuntimePreferences;
use war3::render::entity_model_source::{DestructableModelTable, DoodadModelTable, UnitModelTable};
use war3::render::game_frame::TerrainFace;
use war3::render::read_display_truth;
use war3::render::terrain_mesh::TileLayout;
use war3::render::terrain_overlay::OverlayFace;
use war3::render::world_scene::WorldScene;
use war3::world_entry::{EntryStartError, WorldEntryChain};
use war3::worldstart::WorldStartFailure;

use super::cli::{parse_input_script, Args, USAGE};
use super::client_host::ClientHost;
use super::frame_run::HudTextureCache;
use super::local_match::{LocalMatchLoading, LocalMatchSetup, SESSION_SLOT};
use super::terrain::{
    build_cliff_band_audit, build_cliff_model_audit, build_geoset_cpu, build_splat_strip_face,
    build_water_face, GeosetFaceCpu, SplatStripFace, WaterFaceCpu,
};
use super::{
    activate_gate, install_root_missing, jass_gate_effective, jass_gate_from_source,
    mode_prefs_from_truth, script_bootstrap, script_bootstrap_stage, EXIT_INSTALL_ROOT, EXIT_JASS,
    EXIT_MAP, EXIT_SCRIPT, EXIT_USAGE, EXIT_WORLD, GFX_FULLSCREEN_BASE_DEFAULT, HOST_H, HOST_W,
};

/// 世界相位启动产物（`launch_world` 成功形；帧循环入口的全部入参）。
pub(super) struct WorldLaunch {
    pub(super) driver: FrameDriver<ClientHost>,
    pub(super) local_loading: Option<LocalMatchLoading>,
    pub(super) hud: HudRuntime,
    pub(super) hud_cache: HudTextureCache,
    pub(super) geoset_face: Option<GeosetFaceCpu>,
    pub(super) overlay_face: Option<OverlayFace>,
    pub(super) splat_face: Option<SplatStripFace>,
    pub(super) water_face: Option<WaterFaceCpu>,
    pub(super) world_scene: Option<WorldScene>,
    pub(super) gate: ActivateGate,
    /// 全屏模式匹配五值（`Some`＝E-0139 选择器命中全屏；`None`＝窗口化支）。
    pub(super) mode_prefs: Option<ModePrefs>,
    /// 帧循环输入脚本（`--input-script` 解析产物）。
    pub(super) input_schedule: Option<BTreeMap<u64, Vec<NormalizedInput>>>,
    /// HUD 地图 Misc 两源（HUD-EMIT-W3 R350：`war3mapMisc.txt` 覆盖档
    /// presence-aware 解析＝CMiscCustom war3map 域承载，E-0333 Q1②③
    /// 源侧——FoodCeiling/UpkeepUsage；窗口化站面 Env 消费）。
    pub(super) hud_misc: war3::game_hud::resources::misc_sources::HudMiscSources,
    /// 维护阈值表行选择子（R355：Q-C 契约安装档探测＝War3x.mpq 在 ⇒ 1
    /// ＝TFT 行；窗口化站面 Env 与 tip 构建输入消费；headless 支不消费
    /// ＝显式 0 维持）。
    pub(super) hud_row_selector: i32,
    /// 命令卡价格/库存/提示语料（DOTA-CMDBAR-INTERACT-W，2026-12-21）：
    /// `UnitBalance.slk` 已并入售表 txt 表（价格门）＋tooltip 数据包
    /// （六种族 Strings/Func、wts、MiscUI 字号）；窗口化命令卡消费。
    pub(super) cmd_data: Option<super::cmd_tooltip::CommandTipData>,
}

/// 单阶段世界装配推进结果（LOADING-SCREEN-W R242；E-0338 G3-4 单线程增量帧维持
/// ＋E-0238 事实⑤ 实测时间片的产品承载）。
pub(super) enum WorldAssemblyStep {
    /// 完成一个装配阶段，返回 E-0238 时间片并把控制权交还事件循环重绘装载屏。
    InProgress { stage: &'static str, slice: f32 },
    /// 全部阶段完成，移交世界启动产物。
    Ready(WorldLaunch),
}

/// 单线程分阶段世界装配状态机（把原同步 `launch_world` 0b–5 段拆为 10 个离散阶段，
/// 每阶段之间返回 winit 事件循环重绘屏 1 装载屏并喂入 E-0238 时间片——彻底消除主线程
/// 长阻塞黑窗，无头／`--map` 直进继续通过 [`launch_world`] 同步跑完零行为差异）。
pub(super) struct WorldAssemblyStepper {
    args: Args,
    root: PathBuf,
    map: String,
    play_handoff: Option<war3::menuflow::PlayHandoff>,
    hosted_window: bool,
    multiplayer: bool,
    skirmish_options: Option<u32>,
    local_match: Option<LocalMatchSetup>,
    #[cfg(test)]
    local_match_rejection: Option<super::local_match::SetupError>,
    started_at: std::time::Instant,
    stage: u8,
    input_schedule: Option<BTreeMap<u64, Vec<NormalizedInput>>>,
    mode_prefs: Option<ModePrefs>,
    gate: Option<ActivateGate>,
    session: Option<GameSession>,
    players: usize,
    hud: Option<HudRuntime>,
    terrain_assets: Option<AssetFlow>,
    terrain_face: Option<TerrainFace>,
    overlay_face: Option<OverlayFace>,
    water_face: Option<WaterFaceCpu>,
    geoset_face: Option<GeosetFaceCpu>,
    splat_face: Option<SplatStripFace>,
    scene_domains: Option<(UnitObjDb, DooFamilyBands)>,
    doodad_meta: Option<war3::objdb::StdBand>,
    driver: Option<FrameDriver<ClientHost>>,
    world_scene: Option<WorldScene>,
    session_gate: (bool, &'static str),
    bootstrap_outputs: Option<script_bootstrap::BootstrapOutputs>,
}

fn local_console_skin(session: &GameSession, local_slot: i32) -> Option<&'static str> {
    const SKINS: [&str; 5] = ["Human", "Orc", "Undead", "NightElf", "Demon"];
    let slot = u32::try_from(local_slot).ok()?;
    let player = session
        .players()
        .iter()
        .find(|p| p.fields_a[0] == Some(slot))?;
    let race = player.fields_a[2]?;
    // 未指定种族时不把地图值当作随机分配后的种族。
    if !(1..=4).contains(&race) {
        return None;
    }
    Some(SKINS[war3::player_race::skin_slot_for_race(race)])
}

impl WorldLaunch {
    /// Both entry paths enqueue the receipt once. The owner of the frame loop
    /// consumes it, so synchronous startup never spends an extra frame here.
    pub(super) fn submit_loading_completion(&mut self, slot: i32) -> bool {
        let Some(loading) = self.local_loading.as_mut() else {
            return false;
        };
        if !loading.report(&mut self.driver, slot) {
            return false;
        }
        self.local_loading = None;
        true
    }
}

impl WorldAssemblyStepper {
    pub(super) fn new(
        args: Args,
        root: PathBuf,
        map: String,
        play_handoff: Option<war3::menuflow::PlayHandoff>,
        hosted_window: bool,
    ) -> Self {
        let multiplayer = play_handoff
            .as_ref()
            .is_some_and(|handoff| handoff.multiplayer);
        let skirmish_options = play_handoff.as_ref().map(|handoff| handoff.adv_flags);
        Self {
            args,
            root,
            map,
            play_handoff,
            hosted_window,
            multiplayer,
            skirmish_options,
            local_match: None,
            #[cfg(test)]
            local_match_rejection: None,
            started_at: std::time::Instant::now(),
            stage: 0,
            input_schedule: None,
            mode_prefs: None,
            gate: None,
            session: None,
            players: 0,
            hud: None,
            terrain_assets: None,
            terrain_face: None,
            overlay_face: None,
            water_face: None,
            geoset_face: None,
            splat_face: None,
            scene_domains: None,
            doodad_meta: None,
            driver: None,
            world_scene: None,
            session_gate: (false, "unset"),
            bootstrap_outputs: None,
        }
    }

    /// 执行下一阶段；出错返回结构化退出码。
    pub(super) fn step(&mut self) -> Result<WorldAssemblyStep, i32> {
        match self.stage {
            0 => {
                self.step_0_preflight_and_session()?;
                self.stage = 1;
                Ok(WorldAssemblyStep::InProgress {
                    stage: "session",
                    slice: SLICE_MAP,
                })
            }
            1 => {
                self.step_1_hud_bind()?;
                self.stage = 2;
                Ok(WorldAssemblyStep::InProgress {
                    stage: "hud",
                    slice: SLICE_STEP,
                })
            }
            2 => {
                self.step_2_terrain_and_overlay();
                self.stage = 3;
                Ok(WorldAssemblyStep::InProgress {
                    stage: "terrain-overlay",
                    slice: SLICE_STEP,
                })
            }
            3 => {
                self.step_3_water_face();
                self.stage = 4;
                Ok(WorldAssemblyStep::InProgress {
                    stage: "water",
                    slice: SLICE_005,
                })
            }
            4 => {
                self.step_4_geoset_face();
                self.stage = 5;
                Ok(WorldAssemblyStep::InProgress {
                    stage: "geoset",
                    slice: SLICE_STEP,
                })
            }
            5 => {
                self.step_5_cliff_and_splat();
                self.stage = 6;
                Ok(WorldAssemblyStep::InProgress {
                    stage: "cliff-splat",
                    slice: SLICE_005,
                })
            }
            6 => {
                self.step_6_scene_domains();
                self.stage = 7;
                Ok(WorldAssemblyStep::InProgress {
                    stage: "scene-domains",
                    slice: SLICE_005,
                })
            }
            7 => {
                self.step_7_world_scene();
                self.stage = 8;
                Ok(WorldAssemblyStep::InProgress {
                    stage: "world-scene",
                    slice: SLICE_STEP,
                })
            }
            8 => {
                self.step_8_script_bootstrap()?;
                self.stage = 9;
                Ok(WorldAssemblyStep::InProgress {
                    stage: "script-bootstrap",
                    slice: SLICE_STEP,
                })
            }
            _ => {
                let launch = self.step_9_world_start_and_finish()?;
                self.stage = 10;
                Ok(WorldAssemblyStep::Ready(launch))
            }
        }
    }

    fn step_0_preflight_and_session(&mut self) -> Result<(), i32> {
        let args = &self.args;
        let root = &self.root;
        let map = &self.map;
        let play_handoff = self.play_handoff.take();
        let hosted_window = self.hosted_window;
        // 0b. 输入脚本 fail-fast 解析（坏 token=用法错，不进装载）。
        let input_schedule = match args.input_script.as_deref().map(parse_input_script) {
            None => None,
            Some(Ok(s)) => Some(s),
            Some(Err(why)) => {
                eprintln!("ARG-ERROR: --input-script {why}\n\n{USAGE}");
                return Err(EXIT_USAGE);
            }
        };

        // 0c. 窗口模式选择（E-0139：基值="Gfx Fullscreen" 默认 1+开关 7/8
        //     翻转；活注册表读数沿留=E-0036 hive/根前缀未证 → 基值=证据默认）。
        let mut prefs_store = RuntimePreferences::new();
        let truth = read_display_truth(&mut prefs_store);
        let fullscreen = fullscreen_select(
            GFX_FULLSCREEN_BASE_DEFAULT,
            args.sw_fullscreen,
            args.sw_window || hosted_window,
        );
        let mode_prefs = fullscreen.then(|| mode_prefs_from_truth(&truth));
        println!(
        "WINDOW-MODE fullscreen={} base=gfx-fullscreen-default-1 sw-fullscreen={} sw-window={} res={}x{} (E-0139 selector; live registry read gated)",
        fullscreen, args.sw_fullscreen, args.sw_window, truth.res_width, truth.res_height
    );
        let gate = activate_gate(args.activate_gate_open);

        // 1. 安装根前检（目录+Game.dll+四 MPQ；名表单一源=ARCHIVE_OPEN_TABLE；
        //    root=相位分派处已解——菜单 Play 交接解析与此前检同源）。
        if let Some(missing) = install_root_missing(&root) {
            println!(
                "INSTALL-ROOT-ERROR root={} missing={missing}",
                root.display()
            );
            return Err(EXIT_INSTALL_ROOT);
        }
        println!("INSTALL-ROOT root={}", root.display());

        // 2. 装载（LoadSession 单一源；HUD 绑定=GameHost 内部同一接口，E-0209）。
        //    菜单 Play 交接=from_play_request（origin=MenuPlay，E-0229 面2⑧ 接缝
        //    ——classify→存在门→容器链同链；-loadfile 形=new 保持不变）。
        let from_menu_play = play_handoff.is_some();
        let session = match match play_handoff {
            Some(handoff) => {
                LoadSession::from_play_request(handoff.request, LoadPolicy::MENU_PLAY).run()
            }
            None => LoadSession::new(&map, LoadPolicy::default()).run(),
        } {
            StartOutcome::Started(s) => s,
            StartOutcome::Failed(f) => {
                println!(
                    "LOAD-FAILED stage={:?} reason={} transitions={}",
                    f.stage,
                    f.error.reason(),
                    f.transitions.len()
                );
                return Err(EXIT_MAP);
            }
            StartOutcome::Unsupported { what } => {
                println!("LOAD-UNSUPPORTED what={what}");
                return Err(EXIT_MAP);
            }
            StartOutcome::BranchRejected { branch } => {
                println!("LOAD-BRANCH-REJECTED branch={branch:?}");
                return Err(EXIT_MAP);
            }
        };
        let map_name = session.hud_snapshot().map_name.clone();
        let players = session.hud_snapshot().player_count;
        let origin_label = if from_menu_play {
            "menu-play"
        } else {
            "loadfile"
        };
        println!("SESSION-STARTED map={map_name} players={players} origin={origin_label}");
        if !args.open_gate && !self.multiplayer && session.saved_game().is_none() {
            match LocalMatchSetup::load(root, map, self.skirmish_options) {
                Ok(setup) => self.local_match = Some(setup),
                Err(error) => {
                    println!(
                        "LOCAL-MATCH-BLOCKED detail={} origin={origin_label} reason={}",
                        error.detail(),
                        error.code()
                    );
                    #[cfg(test)]
                    {
                        self.local_match_rejection = Some(error);
                    }
                }
            }
        }
        self.input_schedule = input_schedule;
        self.mode_prefs = mode_prefs;
        self.gate = Some(gate);
        self.session = Some(session);
        self.players = players;
        Ok(())
    }

    fn local_player_slot(&self) -> i32 {
        self.local_match
            .as_ref()
            .map_or(self.args.local_slot, LocalMatchSetup::local_player_slot)
    }

    fn step_1_hud_bind(&mut self) -> Result<(), i32> {
        let root = &self.root;
        let session = self.session.as_ref().expect("stage 0 已建 session");
        // E-0209 FUN_6f1cc520 跳转臂顺序（非名字指针的物理排列）。
        // E-0323 地图玩家号可能不连续，按槽号匹配，不用数组下标。
        let mut ctx = HudAssetContext::new(root).with_resolution(HOST_W, HOST_H);
        if let Some(skin) = local_console_skin(session, self.local_player_slot()) {
            ctx = ctx.with_skin(skin);
        }
        let mut hud = match HudRuntime::bind(session, ctx) {
            Ok(h) => h,
            Err(e) => {
                // 语料级失败（Game.dll/编译器不可用）→安装根语料面。
                println!("HUD-BIND-FAILED error={e}");
                return Err(EXIT_INSTALL_ROOT);
            }
        };
        println!(
            "HUD-BOUND frames={} arena={} fdf_missing={}",
            hud.report().frames_bound,
            hud.report().arena_frames,
            hud.report().fdf_missing.len()
        );
        hud.set_upper_multiplayer(self.multiplayer);
        hud.load_upper_skin(Path::new(&self.map));
        self.hud = Some(hud);
        Ok(())
    }

    fn step_2_terrain_and_overlay(&mut self) {
        let map = &self.map;

        // 2.5 场景 CPU 面（真实地图首帧：地形层+已证模型层；2026-11-16 渲染链窗，
        //     render::game_frame 消费——E-0212 刀15×E-0235）。结构化行+显式降级
        //     （装配失败=HUD-only 帧契约合法缺席，工程承载非原版行为声明）；
        //     缺省模型=显式声明已证语料档（PROVEN_MODEL_MPQ_PATH，E-0235 锚二）
        //     ——非真实对局实体驱动（U-ER-1 未证沿留，不冒充对局内容）。
        let terrain_face = match TerrainFace::from_map_file(Path::new(&map), TileLayout::RowMajor) {
            Ok(t) => {
                println!(
                    "SCENE-TERRAIN version={} tileset={} w={} h={} tiles={} verts={} indices={}",
                    t.data.version,
                    t.data.tileset_letter as char,
                    t.data.width,
                    t.data.height,
                    t.data.tile_count(),
                    t.mesh.vertices.len(),
                    t.mesh.indices.len(),
                );
                // 原点诊断（CAM-STAY 2026-12-12：tail10 语义 UNPROVEN〔w3e.rs 注册〕
                // ——f32 位形与地图世界矩形数值化在案，供相机 target 对域）。
                if let Some((a, b)) = t.data.tail10 {
                    let (ox, oy) = (f32::from_bits(a), f32::from_bits(b));
                    let cell = 128.0_f32;
                    let (w, h) = (
                        (t.data.width as f32 - 1.0) * cell,
                        (t.data.height as f32 - 1.0) * cell,
                    );
                    println!(
                    "SCENE-TERRAIN-ORIGIN bits=({a:#x},{b:#x}) f32=({ox},{oy}) world-rect=x[{ox:.0}..{:.0}] y[{oy:.0}..{:.0}] (corner+w/h)",
                    ox + w,
                    oy + h
                );
                } else {
                    println!("SCENE-TERRAIN-ORIGIN absent (v<=10)");
                }
                Some(t)
            }
            Err(e) => {
                println!("SCENE-TERRAIN-FAILED reason={e} fallback=HUD-only");
                None
            }
        };
        // 2.5b 覆盖层 CPU 面（OVL-FP-SWITCH-W'' 2026-12-14 切换＝引擎装载期
        //     空面：E-0298 事实⑧「装载期无填充站」＋增补三 §5 定谳；R314
        //     ground14 洗源退役；覆盖承载=放置域 from_coverage 戳记面。
        //     None=地图/维度缺席→诊断地形回退，结构化行显式降级非静默）。
        let overlay_face = match OverlayFace::from_map_file(Path::new(&map)) {
            Some(o) => {
                println!(
                    "SCENE-OVERLAY subgrid={}x{} buckets={} indices={}",
                    o.subgrid.width,
                    o.subgrid.height,
                    o.mesh
                        .tile_buckets
                        .iter()
                        .filter(|&&b| (b as usize)
                            < war3::render::terrain_overlay::OVERLAY_BUCKET_COUNT)
                        .collect::<std::collections::BTreeSet<_>>()
                        .len(),
                    o.mesh.index_count(),
                );
                Some(o)
            }
            None => {
                println!("SCENE-OVERLAY-ABSENT reason=no-wpm-or-dims fallback=diagnostic-terrain");
                None
            }
        };
        // 2.5c 地面游程带 CPU 面（w42 第②轮 W3 入口；E-0300 增补三 J/增补四
        //     契约+第①轮逐角坐标真值链；w44② 契约 2 高 nibble 重建落地）。声明
        //     输入（注册表口径）：特殊格=∅/变体旗=载荷宽>高/P=64/tile 表=双路径。
        //     纹理=Terrain.slk dir/file→BLP（E-0252 ①链，覆盖序级联）；纹理不
        //     完整=结构化失败（不白垫）。诊断编码退役：geoset 缺席/失败不回落
        //     诊断管线（SCENE-GEOSET-UNRESOLVED 显式行）。
        self.terrain_face = terrain_face;
        self.overlay_face = overlay_face;
    }

    fn step_3_water_face(&mut self) {
        // 只装配一次。水、地面及悬崖的同名资源均从当前地图的挂载链读取。
        let tileset = self
            .session
            .as_ref()
            .expect("stage 0 已建 session")
            .metadata()
            .w3i_tileset;
        self.terrain_assets = match AssetFlow::open_terrain(&self.root, tileset) {
            Ok(flow) => Some(flow),
            Err(e) => {
                println!("SCENE-TERRAIN-ASSETS-UNRESOLVED error={e}");
                None
            }
        };
        let terrain_face = &self.terrain_face;
        // 水体桥面（R318 WATERWIRE：地形面在场即装配；无水角/缺行=空槽如实锚行）。
        self.water_face = match (terrain_face.as_ref(), self.terrain_assets.as_mut()) {
            (Some(t), Some(flow)) => {
                let f = build_water_face(t, &mut |p| flow.read_asset(p));
                println!("{}", f.anchor);
                Some(f)
            }
            _ => None,
        };
    }

    fn step_4_geoset_face(&mut self) {
        let terrain_face = &self.terrain_face;
        self.geoset_face = match (terrain_face.as_ref(), self.terrain_assets.as_mut()) {
            (Some(t), Some(flow)) => match build_geoset_cpu(t, &mut |p| flow.read_asset(p)) {
                Ok(f) => {
                    println!(
                        "SCENE-GEOSET blocks={} slots={} emissions={} ground_textures={} cells={}x{} p={} rebuild=refs{},nonE{} declared=special{},flagsW>H,p64,letter-path,cap15",
                        f.geoset.blocks.len(),
                        f.geoset.slots.len(),
                        f.geoset.emissions.len(),
                        f.payloads.len(),
                        f.geoset.cell_cols,
                        f.geoset.cell_rows,
                        f.geoset.p,
                        f.rebuild_refs,
                        f.rebuild_corners,
                        f.geoset.special_cell_count,
                    );
                    Some(f)
                }
                Err(e) => {
                    println!("SCENE-GEOSET-UNRESOLVED reason={e}");
                    None
                }
            },
            (None, _) => {
                println!("SCENE-GEOSET-UNRESOLVED reason=no-terrain-face");
                None
            }
            (_, None) => {
                println!("SCENE-GEOSET-UNRESOLVED reason=no-asset-flow");
                None
            }
        };
    }

    fn step_5_cliff_and_splat(&mut self) {
        let terrain_face = &self.terrain_face;
        // 2.5d cliff 过渡/水面斜坡模型装载链＋装配审计（w44④；E-0300 增补二 H/五 R·S/
        //     六 Q/七 T×E-0235 对账消费）：只到「请求名＋池内解析产物＋模型对象侧契约」；
        //     放置·变换·吸附·发射序自 w44⑥ 起由 2.5e（SCENE-CLIFFBAND 行）承载。
        {
            let outcome = match (terrain_face.as_ref(), self.terrain_assets.as_mut()) {
                (Some(t), Some(flow)) => {
                    build_cliff_model_audit(t, &mut |p| flow.read_asset(p)).map(|a| a.line())
                }
                (None, _) => Err("no-terrain-face".to_string()),
                (_, None) => Err("no-asset-flow".to_string()),
            };
            match outcome {
                Ok(line) => println!("SCENE-CLIFFMODEL {line}"),
                Err(reason) => println!("SCENE-CLIFFMODEL-UNRESOLVED reason={reason}"),
            }
        }
        // 2.5e cliff 带（H/L 码路）／字母码路带的放置·变换·吸附·发射序审计（w44⑥；E-0300
        //     增补八 E 节 1–8；w44⑧ 增补九 F 节扩列）：条目→放置→变换→吸附→类型纹理→设备调用
        //     边界上的发射序。主体接入地形绘制，ShadowProjection 仍只输出审计。
        {
            let outcome = match (terrain_face.as_ref(), self.terrain_assets.as_mut()) {
                (Some(t), Some(flow)) => build_cliff_band_audit(
                    t,
                    &mut |p| flow.read_asset(p),
                    self.geoset_face.as_mut(),
                ),
                (None, _) => Err("no-terrain-face".to_string()),
                (_, None) => Err("no-asset-flow".to_string()),
            };
            match outcome {
                Ok(line) => println!("SCENE-CLIFFBAND {line}"),
                Err(reason) => println!("SCENE-CLIFFBAND-UNRESOLVED reason={reason}"),
            }
        }
        // 2.5f splat 条带桥面（E-0300 增补十六 §D/§E 消费·SPLAT-W5b）：w3e→角记录→
        //     渲染网格（角高=FUN_6f727a80(rec,7)、x_min/y_min=w3e 头两 f32）；SCENE-
        //     SPLATGRID 行=真档机械锚（与增补十六 §E 四图锚同式对拍面）。结构化失败
        //     行显式降级（条带池照常装配=空网格域）。
        let splat_face = match terrain_face.as_ref() {
            Some(t) => match build_splat_strip_face(t) {
                Ok(f) => {
                    println!("SCENE-SPLATGRID {}", f.anchor_line);
                    Some(f)
                }
                Err(e) => {
                    println!("SCENE-SPLATGRID-UNRESOLVED reason={e}");
                    None
                }
            },
            None => {
                println!("SCENE-SPLATGRID-UNRESOLVED reason=no-terrain-face");
                None
            }
        };
        self.terrain_assets = None;
        self.splat_face = splat_face;
    }

    fn step_6_scene_domains(&mut self) {
        let root = &self.root;
        // 2.6 场景实体面输入（E-0249 面① 消费·2026-11-18 场景实体驱动链刀）：
        //     对象库+族带=prelude 定义域输入（结构化失败=场景缺席降级 HUD-only，
        //     既有降级口径；固定示例模型 PROVEN_MODEL_MPQ_PATH 承载就此退役——
        //     评估 A 面「场景非世界实体驱动」替代项撤除）。
        let scene_domains = match EffectChain::open(&root) {
            Ok(mut chain) => match (
                // 六带逐档地图覆盖装载（SELINFO-PORTRAIT-W：DotA 语料包自嵌
                // 全量数据档〔UnitBalance 603,499B/UnitUI 759,625B 真档读数〕
                // ——自定义行仅地图档在档；`unitui_for_map` 先例推广）。
                UnitObjDb::load_effective(&mut chain, Some(Path::new(&self.map))),
                DooFamilyBands::load(&mut chain),
            ) {
                (Ok(db), Ok(families)) => {
                    if self.session.as_ref().and_then(|s| s.object_data().loaded(".w3d")).is_some() {
                        self.doodad_meta = chain
                            .read_effective(br"Doodads\DoodadMetaData.slk")
                            .and_then(|hit| {
                                war3::objdb::StdBand::load(
                                    r"Doodads\DoodadMetaData",
                                    hit.winner,
                                    &hit.bytes,
                                ).ok()
                            });
                    }
                    Some((db, families))
                }
                _ => {
                    println!("SCENE-ENTITIES-FAILED stage=domains fallback=HUD-only");
                    None
                }
            },
            Err(e) => {
                println!("SCENE-ENTITIES-FAILED stage=chain reason={e} fallback=HUD-only");
                None
            }
        };
        self.scene_domains = scene_domains;
    }

    fn step_7_world_scene(&mut self) {
        let args = &self.args;
        let players = self.players;
        let local_player_slot = self.local_player_slot();
        let session_slot = self
            .local_match
            .as_ref()
            .map_or(args.local_slot, |_| SESSION_SLOT);
        let session = self.session.take().expect("stage 0 已建 session");
        let hud = self.hud.as_mut().expect("stage 1 已建 hud");
        let terrain_face = &self.terrain_face;
        let scene_domains = self.scene_domains.take();

        // 3. 世界入口链+帧驱动器（采纳已装载会话；槽数=显式输入，未决⑧语境）。
        let slots_arg = if args.slots == 0 {
            players.max(1)
        } else {
            args.slots
        };
        let slots = NonZeroUsize::new(slots_arg).expect("slots>=1");
        let jass_source = session.script_runtime().source().cloned();
        let session_gate = jass_gate_from_source(jass_source.as_ref(), args.jass_gate_closed);
        println!(
            "JASS-GATE state={} ok={} slots={slots} local_slot={local_player_slot}",
            session_gate.1, session_gate.0
        );
        let mut chain = WorldEntryChain::new(session, slots, session_slot);
        chain.set_script_local_player_slot(local_player_slot);
        let mut driver = FrameDriver::new(
            chain,
            ClientHost {
                jass_gate: session_gate.0,
                rate_tier: args.rate_tier,
                credit_grants: args.credit,
                game_ticks_pumped: 0,
                hud_refreshes: 0,
                timer_clock: args.timer_clock,
                now_sec: 0.0,
            },
        );

        // E-0336：main 创建单位时已需能力 code，与命令卡共用同一份生效库。
        super::command_card::install_ability_tables(driver.chain_mut(), &self.root, &self.map);

        // 3.0 世界前置快照+场景实体物化（E-0249 面①×E-0229×E-0253 消费）：
        //     doo 放置面两段门→destructable 变体拼名→唯一模型装载（读档=HUD
        //     同一生效链）。模型装载失败=审计软记录（不白垫不冒充）；脚本单位
        //     面=帧循环内差分更新（run_* 路径）。
        let world_scene = scene_domains.and_then(|(db, families)| {
        let table = DestructableModelTable::from_band(families.destructable_band());
        let mut doodad_table = DoodadModelTable::from_band(families.doodad_band());
        if let (Some(map), Some(meta)) = (
            driver.chain().session().object_data().loaded(".w3d"),
            self.doodad_meta.take(),
        ) {
            doodad_table.bind_map_models(map, &meta);
        }
        // 单位模型源=UnitObjDb UnitUI 带（E-0281 e0"file"）；地形 z=装配期
        // terrain_face 结构层物化（v≥11 原点双 float——E-0249 面②）。
        let map_path = driver.chain().session().saved_game().map_or(self.map.as_str(), |save| {
            save.install.map_path_installed.as_str()
        });
        let unitui = match db.unitui_for_map(Path::new(map_path)) {
            Ok(band) => band,
            Err(e) => {
                println!("SCENE-ENTITIES-FAILED stage=map-unitui reason={e} fallback=HUD-only");
                return None;
            }
        };
        let unitui_owned = match db.unitui_for_map(Path::new(map_path)) {
            Ok(band) => band.map(std::borrow::Cow::into_owned),
            Err(e) => {
                println!("SCENE-ENTITIES-FAILED stage=map-unitui reason={e} fallback=HUD-only");
                return None;
            }
        };
        let unit_table = unitui_owned.as_ref().map(UnitModelTable::from_band);
        // 对象库供给链（SELINFO-PORTRAIT-W：world_state 选中对象字段面解析
        // 域——`assemble_prelude` 同一 db 输入 Arc 转装，零新增装载阶段；
        // unitui Cow 先转 owned 再 Arc 移动——借用先结清）。
        let map_assets = match war3::mapload::MapArchive::open(Path::new(map_path)) {
            Ok(archive) => Some(archive),
            Err(error) => {
                println!("SCENE-MAP-ASSETS-FAILED map={map_path:?} error={error}");
                None
            }
        };
        let db = std::sync::Arc::new(db);
        driver.chain_mut().set_unit_obj_db(db.clone());
        let prelude = driver
            .chain_mut()
            .assemble_prelude(db.as_ref(), &families);
        let terrain_z = terrain_face
            .as_ref()
            .and_then(|t| war3::render::world_scene::TerrainZModel::from_terrain_data(&t.data));
        let mut scene = match (unit_table, terrain_z) {
            (Some(units), z) => WorldScene::from_prelude_with_map(
                prelude,
                &table,
                &doodad_table,
                &units,
                z,
                map_assets,
                |p| hud.read_texture_bytes(p),
            ),
            // UnitUI 带缺席=单位域装载失败（场景降级=HUD-only 契约同源）。
            (None, _) => {
                println!("SCENE-ENTITIES-FAILED stage=unitui fallback=HUD-only");
                return None;
            }
        };
        scene.set_team_input(12);
        if let Some(init) = driver.chain().unit_init_table() {
            scene.bind_unit_forms(init);
        }
        let stats = scene.stats();
        let audit = scene.audit();
        println!(
            "SCENE-ENTITIES placed={} instances={} models={}/{} drawable={} doodad={} mapobj={} script_units={} dead={} rand={} oob={} loadfail={} camera={}",
            audit.doo_placed,
            stats.instances,
            stats.models_loaded,
            stats.model_keys,
            stats.drawable,
            audit.doodad_domain,
            audit.map_object_domain,
            audit.script_unit_domain,
            audit.dead_state,
            audit.random_variant,
            audit.variant_out_of_range,
            audit.model_load_failed,
            if scene.scene_camera().is_some_and(|(_, c)| c) {
                "CAMS0"
            } else if scene.scene_camera().is_some() {
                "fallback"
            } else {
                "none"
            },
        );
        Some(scene)
    });
        self.driver = Some(driver);
        self.world_scene = world_scene;
        self.session_gate = session_gate;
    }

    fn step_8_script_bootstrap(&mut self) -> Result<(), i32> {
        let args = &self.args;
        let root = &self.root;
        let map = &self.map;
        let session_gate = self.session_gate;
        let driver = self.driver.as_mut().expect("stage 7 已建 driver");

        // 3.5 脚本引导·装载核期（2026-11-17 断口消除刀；2026-12-04 E-0330 G12；
        //     2026-12-09 HEROMISC-W 供给文本随站读取）：有效覆盖序三文件单元→编译→
        //     车道安装→AI 供给器安装→config（E-0211 J3：FUN_6f1e99f0 config 站=
        //     装载核调用点 0x6f1c61fb——先于世界启动编排）。失败/非完成=结构化失败
        //     （EXIT_SCRIPT），不进世界启动。
        let bootstrap_outputs = match script_bootstrap_stage(driver, root, map) {
            Ok(outputs) => outputs,
            Err(code) => return Err(code),
        };
        self.bootstrap_outputs = Some(bootstrap_outputs);

        // 3.6 JASS 会话门生效值（E-0211 J3 站序：装载核三文件单元＋config 先于世界
        //     启动编排第 11 段 FUN_6f7e3200——门的有效输入=脚本车道装成；上方
        //     JASS-GATE 行=会话 war3map.j 字节快照的先读诊断面。菜单 Play 最小装载
        //     策略下两源分离：快照 no-source 而车道已由 bootstrap 的 scripts\ 回落
        //     链装成）。诊断注入位一票关门；与快照不一致时显式落行，不静默改门。
        let lane_installed = driver.chain().script_lane_installed();
        let (jass_ok, jass_state) =
            jass_gate_effective(session_gate, lane_installed, args.jass_gate_closed);
        driver.host_mut().jass_gate = jass_ok;
        if (jass_ok, jass_state) != session_gate {
            println!(
            "JASS-GATE-EFFECTIVE state={jass_state} ok={jass_ok} lane={lane_installed} session={} (FUN_6f7e3200 gate follows load-core script lane; E-0211 J3 station order)",
            session_gate.1
        );
        }
        self.session_gate = (jass_ok, jass_state);
        Ok(())
    }

    fn step_9_world_start_and_finish(&mut self) -> Result<WorldLaunch, i32> {
        let args = &self.args;
        let (_jass_ok, jass_state) = self.session_gate;
        let bootstrap_outputs = self
            .bootstrap_outputs
            .take()
            .expect("stage 8 已建 bootstrap_outputs");
        let ai_audits = bootstrap_outputs.ai_audits;
        let hero_misc = bootstrap_outputs.hero_misc;
        let mut driver = self.driver.take().expect("stage 7 已建 driver");
        let mut hud = self.hud.take().expect("stage 1 已建 hud");
        if let Some(lane) = driver.chain_mut().script_exec_mut() {
            hud.install_board_strings(lane.core.quest_board_mut());
        }
        let geoset_face = self.geoset_face.take();
        let overlay_face = self.overlay_face.take();
        let splat_face = self.splat_face.take();
        let water_face = self.water_face.take();
        let world_scene = self.world_scene.take();
        let gate = self.gate.take().expect("stage 0 已建 gate");
        let mode_prefs = self.mode_prefs.take();
        let input_schedule = self.input_schedule.take();

        // 4. 世界启动编排（E-0231 事实A 十三段；JassSession 短路=JASS 失败面）。
        //    --open-gate 走本地记录流 0x10 GameCreate→0x1b GameStart（经产品帧
        //    走查/落站并由 service_world_start_request 执行 begin_world+Live）；
        //    正式本地入口按 LOOP 成功支消费 GameStart。
        enum StartFailure {
            Entry(EntryStartError),
            Record(String),
        }
        let mut local_loading = None;
        let started: Result<(), StartFailure> = if let Some(local_match) = self.local_match.take() {
            let setup_tick = self.started_at.elapsed().as_millis() as u32;
            match local_match.start(&mut driver, setup_tick) {
                Ok(loading) => {
                    local_loading = Some(loading);
                    Ok(())
                }
                Err(super::local_match::StartError::Entry(error)) => {
                    Err(StartFailure::Entry(error))
                }
                Err(super::local_match::StartError::Record(station)) => {
                    Err(StartFailure::Record(station.into()))
                }
            }
        } else if args.open_gate {
            driver.act(|chain, host| -> Result<(), StartFailure> {
                chain.set_chain_join(war3::world_entry::ChainJoin {
                    descriptor: [0u32; DESCRIPTOR_DWORDS],
                    net_a: 1,
                    net_b: 7,
                });
                chain.push_command_record(
                    ChainRecord::new(0x10, 1u32.to_le_bytes().to_vec(), 0, false)
                        .with_event_flags(EVENT_FLAG_PARSED),
                );
                chain
                    .frame(host, 0)
                    .map_err(|e| StartFailure::Record(format!("0x10 frame {e:?}")))?;
                chain.push_command_record(ChainRecord::new(
                    0x1b,
                    1u32.to_le_bytes().to_vec(),
                    0,
                    false,
                ));
                chain
                    .frame(host, 0)
                    .map_err(|e| StartFailure::Record(format!("0x1b frame {e:?}")))?;
                let rec = chain
                    .service_world_start_request(host, true, 0, 0)
                    .ok_or_else(|| StartFailure::Record("0x1b request missing".into()))?
                    .map_err(|e| match e {
                        war3::world_entry::ChainStartError::Entry(e) => StartFailure::Entry(e),
                        other => StartFailure::Record(format!("{other:?}")),
                    })?;
                if !rec.world_initialized {
                    return Err(StartFailure::Record("world not initialized".into()));
                }
                Ok(())
            })
        } else {
            driver
                .act(|chain, host| chain.begin_world(host, true, 0, 0))
                .map_err(StartFailure::Entry)
        };
        match started {
            Ok(()) => println!("WORLD-STARTED rate_tier={}", args.rate_tier),
            Err(StartFailure::Entry(EntryStartError::Failed(WorldStartFailure::JassSession))) => {
                println!(
                    "JASS-FAILED stage=begin_world detail=FUN_6f7e3200-return-0 gate={jass_state}"
                );
                return Err(EXIT_JASS);
            }
            Err(StartFailure::Entry(e)) => {
                println!("WORLD-ENTRY-FAILED kind={e:?}");
                return Err(EXIT_WORLD);
            }
            Err(StartFailure::Record(detail)) => {
                println!("WORLD-ENTRY-FAILED kind={detail}");
                return Err(EXIT_WORLD);
            }
        }

        // 4.2–4.5＝静音带内（E-0279 消费注记十八② 配方·承载形乙 audio 台账轮 82）：
        //     begin_world 成功后入带（保存站＝存 word&SFX 原值＋清 bit3＝
        //     FUN_6f1bb270/0x6f1c802e 对位），挂载站＋相机站＋main 站带内；全出口
        //     恢复（正常块尾／Err 早退／panic 展开三路各一次＝Drop 守卫＝恢复站
        //     FUN_6f1bd9e0/0x6f1c83e0＋展开函子 0x6f8bde40 产品对位）。开跑站链
        //     （5）与 4.3/4.4 产品诊断站相对带界已证＝带外（E-0279 消费注记
        //     二十①·audio 台账轮 83：带宿主 FUN_6f1c7fe0 E8 全谱 58 目标∩开跑
        //     站链/记录流/暂停恢复/时钟泵 9 体＝∅＋E9 零＝结构性闭；块界在此
        //     闭合）。
        {
            let _silence_band = war3::audio::category::silence_band::SilenceBandGuard::enter();
            // 4.2 英雄常量供给安装（世界启动挂载站，HEROMISC-W 2026-12-09）：挂载链
            //     FUN_6f68b6d0→FUN_6f02a5a0（开生效安装档→FUN_6f022420 域填充=
            //     war3mapMisc.txt→FUN_6f02adb0 XP 表构建，E-0337-EV2 ②＋E-0308 Q2）
            //     ∈[begin_world, main] 已证窗口（E-0229 doo 覆盖序节）；常量与 XP 表
            //     由同一份输入生成并一起安装（TickExecCore::install_hero_misc——既有
            //     DomainTables 原位保留）。
            let constants = war3::world_runtime::hero::xp::MiscGameHeroConstants::parse_misc_text(
                hero_misc.base.as_deref().unwrap_or(""),
                hero_misc.map_override.as_deref(),
            );
            match driver.act(|chain, _| chain.install_hero_misc_constants(constants)) {
            Some(tables) => println!(
                "HERO-MISC installed base={} override={} max_hero_level={} max_unit_level={} need[0]={} grant_hero[0]={} grant_normal[0]={} (world-start mount station, [begin_world, main] proven window)",
                hero_misc.base_source.unwrap_or("default"),
                if hero_misc.map_override.is_some() {
                    "present"
                } else {
                    "absent"
                },
                tables.max_hero_level,
                tables.max_unit_level,
                tables.need_hero_xp.first().copied().unwrap_or(0),
                tables.grant_hero_xp.first().copied().unwrap_or(0),
                tables.grant_normal_xp.first().copied().unwrap_or(0),
            ),
            None => {
                println!("HERO-MISC-LANE-MISSING (world-start mount requires script lane)");
                return Err(EXIT_SCRIPT);
            }
        }

            driver.chain_mut().initialize_camera_from_player_start();

            // 4.5 main@世界启动期（E-0211 J3：FUN_6f1ef710 唯一 caller=FUN_6f1c7fe0
            //     世界启动编排本体，e0063 调用点 0x28505b——begin_world 成功后、开跑
            //     站/帧循环前）。非完成=结构化受阻（不假开局：不开跑站、不进帧循环、
            //     退出码 8）。完成码==1（引擎 EAX==1 判定同源）。
            let main_outcome = driver
                .act(|chain, _| script_bootstrap::run_main_at_world_start(chain))
                .expect("装载核期引导成功后车道必在场");
            match main_outcome {
                script_bootstrap::MainOutcome::Completed { .. } => {
                    println!("SCRIPT-MAIN ok code=1 (world-start station)");
                    for a in ai_audits.snapshot() {
                        println!(
                        "SCRIPT-AI-UNIT script={} common={}:{} common_ai={}:{} third={}:{} words={} symbols={} notes={}",
                        a.requested_script,
                        a.common_j.source,
                        a.common_j.bytes,
                        a.common_ai.source,
                        a.common_ai.bytes,
                        a.script.source,
                        a.script.bytes,
                        a.words,
                        a.symbols,
                        a.unsupported,
                    );
                    }
                    if let Some(exec) = driver.chain_mut().script_exec_mut() {
                        let ai_notes = exec.ai_drive.notes().len();
                        let ai_started = exec
                            .core
                            .ai()
                            .players
                            .values()
                            .filter(|p| p.script_compiled)
                            .count();
                        if ai_started > 0 || ai_notes > 0 {
                            println!("SCRIPT-AI-DRIVE players={ai_started} notes={ai_notes}");
                        }
                    }
                }
                script_bootstrap::MainOutcome::Blocked { detail } => {
                    println!(
                        "SCRIPT-MAIN-BLOCKED detail={detail} (no fake start; gate/frames skipped)"
                    );
                    return Err(EXIT_SCRIPT);
                }
            }
        }

        // 5. 开跑站链（--open-gate：本地记录流 0x1c GameReady→PLAYING；
        //    E-0231 触发源已证；E-0342 增补 D/R665 补原版唯一上游＝NetClient
        //    全员装载链 6f859e60→6f850780→EvtSched 槽 0x18→6f30b8c0→6f30b940(0x1c)，
        //    非 env+0x614 流路；本地记录生产与入队仍为显式 harness 输入）
        //    + 缓冲种子。0x1c 正载荷单一源=world_entry::local_ready::game_ready_record。
        if args.open_gate {
            let opened = driver.act(|chain, host| -> Result<(), String> {
                chain.push_command_record(war3::world_entry::local_ready::game_ready_record());
                chain
                    .frame(host, 0)
                    .map_err(|e| format!("0x1c frame {e:?}"))?;
                if chain.world().session_gate_state() != war3::netsession::state::PLAYING {
                    return Err(format!(
                        "state={}",
                        war3::netsession::state_name(chain.world().session_gate_state())
                    ));
                }
                Ok(())
            });
            if let Err(e) = opened {
                println!("GATE-FAILED station=f3-record-stream detail={e}");
                return Err(EXIT_WORLD);
            }
            driver.chain_mut().world_mut().session.records[0].cmd_buffer_0284 = args.buffer;
            println!(
                "GATE-OPENED state={}",
                war3::netsession::state_name(driver.chain().world().session_gate_state())
            );
        } else if local_loading.is_none() {
            println!("GATE-CLOSED reason=no-open-gate (local GameReady record supply pending)");
        }
        // 4.3 HUD 地图 Misc 两源承载（HUD-EMIT-W3 R350）：覆盖档
        //     `war3mapMisc.txt`→CMiscCustom war3map 域（E-0337 增补②
        //     `FUN_6f022420`：+4=war3map／+8=war3campaign）；FoodCeiling/
        //     UpkeepUsage presence-aware 解析＝`game_hud::resources::
        //     misc_sources` 单源（xp.rs 单值缺口＝有意口径维持不改，
        //     economy 归属窗两模型并存注记沿守）。
        let hud_misc = war3::game_hud::resources::misc_sources::HudMiscSources::parse(
            hero_misc.map_override.as_deref(),
        );
        println!(
            "HUD-MISC-SOURCES {} (map Misc override domain, E-0333 Q1②③ source side)",
            hud_misc.line()
        );
        // 4.4 HUD 行选择子安装档探测（R355：Q-C 契约源序号侧——
        //     War3x.mpq 在 ⇒ 1＝TFT 行；回放支 `row_selector_for` 见
        //     `game_hud::resources::row_selector`；回放 profile 串供给
        //     产品侧未接线＝非回放支直通，回放闸接线沿留照录）。
        let row_probe = war3::game_hud::resources::row_selector::detect_source_index(&self.root);
        println!(
            "HUD-ROW-SELECTOR {} (E-0333 增补 Q-C source-index side)",
            row_probe.line
        );
        // 窗口菜单按阶段直接接收 Ready，同步入口也经过这里。main 创建脚本单位后
        // 才能按实体登记售表，两条路径均须在交接之前完成（E-0323 / E-0256）。
        let hud_cache =
            super::command_card::install_sell_tables(driver.chain_mut(), &self.root, &self.map);
        // 命令卡价格/库存列并入售表 txt 表（`Goldcost`/`Lumbercost`/
        // `Foodcost`/`StockMax`/`StockRegen`/`StockStart`；地图档在档＝整档
        // 替换安装档）——资源门（`purchase_for_entity_gated`）与 tooltip 消费。
        let (cost_install_rows, cost_map_rows) =
            super::cmd_prices::install_costs(driver.chain_mut(), &self.root, &self.map);
        println!(
            "CMD-COSTS install_rows={cost_install_rows} map_rows={cost_map_rows} (DOTA-CMDBAR-INTERACT-W)"
        );
        // 英雄初始状态对象数据表（E-0308 Q1/Q3/Q4/Q5 消费）：单位对象库
        // （Step 7 `assemble_prelude` 已装）+ 能力对象库（上站刚装）+ 串表，
        // 逐 `UnitBalance` 英雄行装配 `HeroState` 初始档（主属性/三围/成长/
        // 5 槽技能定义/mana0/人口）。缺库＝结构化缺席，创建站回退占位。
        let hero_setup_rows = {
            let chain = driver.chain();
            match (chain.unit_obj_db(), chain.ability_db()) {
                (Some(unit_db), Some(ability_db)) => {
                    let empty = war3::objtxt::TxtObjectTable::new();
                    let profile = chain.txt_tables().unwrap_or(&empty);
                    let table = war3::world_runtime::hero::setup::build_hero_setup_table(
                        unit_db,
                        ability_db,
                        profile,
                    );
                    let rows = table.len();
                    driver.chain_mut().install_hero_setup_table(table);
                    Some(rows)
                }
                _ => None,
            }
        };
        match hero_setup_rows {
            Some(rows) => println!("HERO-SETUP rows={rows} (E-0308 Q1/Q5 object-data hero init)"),
            None => println!("HERO-SETUP absent (unit/ability db unavailable)"),
        }
        // 命令按钮 tooltip 数据包（Strings/Func/wts/MiscUI 字号；装载失败
        // 各面空不 panic）。
        let cmd_data = {
            let data = super::cmd_tooltip::CommandTipData::load(&self.root, &self.map);
            println!(
                "CMD-TIP-DATA strings={} funcs={} costs={} wts={} heights=({:.4},{:.4},{:.4})",
                data.strings.ids().count(),
                data.funcs.ids().count(),
                data.costs.ids().count(),
                data.wts.len(),
                data.heights.name,
                data.heights.desc,
                data.heights.cost,
            );
            Some(data)
        };
        Ok(WorldLaunch {
            hud_cache,
            driver,
            local_loading,
            hud,
            geoset_face,
            overlay_face,
            splat_face,
            water_face,
            world_scene,
            gate,
            mode_prefs,
            input_schedule,
            hud_misc,
            hud_row_selector: row_probe.selector,
            cmd_data,
        })
    }
}

/// 世界相位装配（同步便捷入口，原 `real_main` 0b–5 段——无头／`--map` 直进路径共用；
/// 托管在窗菜单相位改由 `phase.rs` 逐阶段驱动 [`WorldAssemblyStepper`]）。
pub(super) fn launch_world(
    args: &Args,
    root: &Path,
    map: &str,
    play_handoff: Option<war3::menuflow::PlayHandoff>,
    hosted_window: bool,
) -> Result<WorldLaunch, i32> {
    let mut stepper = WorldAssemblyStepper::new(
        args.clone(),
        root.to_path_buf(),
        map.to_string(),
        play_handoff,
        hosted_window,
    );
    loop {
        match stepper.step()? {
            WorldAssemblyStep::InProgress { .. } => {}
            WorldAssemblyStep::Ready(mut launch) => {
                if launch.local_loading.is_some() {
                    let reported = LocalMatchLoading::synchronous_report(&launch.driver)
                        .is_some_and(|slot| launch.submit_loading_completion(slot));
                    if !reported {
                        println!("WORLD-ENTRY-FAILED kind=local-loading-report");
                        return Err(EXIT_WORLD);
                    }
                }
                return Ok(launch);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    mod dota_identity {
        include!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/common/dota_identity.rs"
        ));
    }
    use dota_identity::DOTA_SHA256;

    fn assert_dota_identity(map: &Path) {
        let hash = sha256_file(map).unwrap();
        assert!(DOTA_SHA256.contains(&hash.as_str()), "DotA SHA-256: {hash}");
    }

    include!("menu_sale.rs");
    include!("local_ready_tests.rs");
    use war3::game_session::{PlayRequest, PLAY_REQUEST_GATE_BIT};
    use war3::loader::installroot::sha256_file;
    use war3::menuflow::PlayHandoff;

    use super::*;

    fn assert_cliff_textures(ground: &GeosetFaceCpu) {
        // E-0231a 6f76ee40、E-0130：检查实际发给 GPU 的两种地形集贴图。
        for (name, expected) in [
            (
                "Cliff0",
                "78582602ad624ad15a536b12a5247930b678f686a4bb90b48c1ff1f73369b554",
            ),
            (
                "Cliff1",
                "299c166fdfc6796d5d40aca04bcb084a83a29c785da97b2882a6b9bfe8f01ebd",
            ),
        ] {
            let path = format!(r"ReplaceableTextures\Cliff\{name}.blp");
            let texture = ground
                .payloads
                .iter()
                .find(|p| p.blp_path.eq_ignore_ascii_case(&path))
                .expect("cliff material");
            let mut hash = war3::loader::installroot::Sha256::new();
            hash.update(&texture.rgba);
            assert_eq!(
                war3::loader::installroot::hex_lower(&hash.finalize()),
                expected,
                "{path}"
            );
        }
    }

    #[test]
    fn dota_scene_entry_parity() {
        use war3::render::world_scene::InstanceDomain;
        let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
        let root = corpus.join("WarcraftIIIFrozenThrone");
        let map = corpus.join("DotA v6.83d.w3x");
        if install_root_missing(&root).is_some() || !map.is_file() {
            assert_ne!(std::env::var("WAR3_REQUIRE_DOTA_CORPUS").as_deref(), Ok("1"));
            eprintln!("skip-with-reason: missing DotA corpus");
            return;
        }
        let sample = |local_slot, menu: bool| {
            let handoff = menu.then(|| PlayHandoff {
                request: PlayRequest {
                    map_path: map.clone(),
                    flags: PLAY_REQUEST_GATE_BIT,
                    game_type_flags: 0,
                },
                adv_flags: 0,
                multiplayer: false,
            });
            let args = Args {
                local_slot,
                ..Args::default()
            };
            let mut launch = launch_world(&args, &root, map.to_str().unwrap(), handoff, true)
                .expect("DotA launch");
            let ground = launch.geoset_face.as_ref().expect("terrain");
            assert_cliff_textures(ground);
            let chain = launch.driver.chain_mut();
            chain.set_camera_ground_z(ground.ground_z.clone());
            chain.camera_step_dt(0.0);
            let cam = chain.camera_state().unwrap();
            let normal = super::super::game_camera::from_state(cam, 800.0, 600.0);
            let wide = super::super::game_camera::from_state(cam, 1280.0, 720.0);
            assert_eq!(normal.view, wide.view);
            assert_ne!(normal.proj, wide.proj);
            let snapshot = chain.world_state();
            let mut scene = launch.world_scene.expect("scene");
            scene.update_script_units(&snapshot.script_units, |path| {
                launch.hud.read_texture_bytes(path)
            });
            let imported_path = "war3mapImported\\final_export.mdx";
            let imported = scene.models().iter()
                .find(|model| model.path.eq_ignore_ascii_case(imported_path))
                .and_then(|model| model.face.as_ref())
                .expect("map import reaches model assembly");
            let glow_path = "SharedModels\\TeamGlow00.tga";
            let glow = imported.mesh.texture_paths.iter()
                .position(|path| path.eq_ignore_ascii_case(glow_path))
                .expect("imported model retains named glow slot");
            assert!(!imported.tex_failed.iter().any(|path| path.eq_ignore_ascii_case(glow_path)));
            let payload = &imported.textures[glow];
            assert!(payload.width > 1 && payload.height > 1);
            let mut counts = [0usize; 4];
            for (id, _, _) in scene.draw_instances() {
                let i = match scene.instances()[id].domain {
                    InstanceDomain::DooDestructable => 0,
                    InstanceDomain::DooDoodad => 1,
                    InstanceDomain::DooMapObject => 2,
                    InstanceDomain::ScriptUnit => 3,
                    InstanceDomain::GroundEffect => continue,
                };
                counts[i] += 1;
            }
            eprintln!(
                "slot={local_slot} menu={menu} target={:?} draws={counts:?}",
                normal.scene.at
            );
            assert!(counts[0] > 0 && counts[1] > 0 && counts[3] > 0);
            assert_eq!(counts[2], 245, "继承基础模型的地图装饰");
            (normal.scene.at, normal.view_proj, wide.view_proj, counts)
        };
        let targets = [1, 7].map(|slot| {
            let direct = sample(slot, false);
            assert_eq!(direct, sample(slot, true), "slot {slot}");
            direct.0
        });
        // E-0323 OPENING-A：config 将槽 1、7 分配给同坐标的起点 0、5。
        assert_eq!(targets[0], targets[1]);
    }

    fn check_console(launch: &mut WorldLaunch, skin: &str) {
        let prefix = format!("ui\\console\\{skin}\\{skin}uitile");
        // 五分辨率（CONSOLE-FINAL-AUDIT-W 2026-12-22 增补 1024×768＝4:3 恒等
        // 定标档）：真路径 first_frame→append_map→cache.refresh→纹理解码
        // dims 门逐档实跑。
        for (width, height) in [(1920, 1080), (1024, 768), (800, 600)] {
            launch.hud.resize_viewport(width, height);
            let (mut list, stats) = launch.hud.first_frame();
            let count = list.quads.len();
            launch.hud_cache.append_map(&launch.hud, &mut list);
            assert_eq!(list.quads.len(), count + 1);
            let tile = &list.quads[count];
            let [l, t, r, b] = tile.dst;
            let hit = |p| launch.hud_cache.map_uv(&launch.hud, p);
            let center = [(l + r) / 2., (t + b) / 2.];
            assert_eq!(hit([l, t]), Some([0., 1.]));
            assert_eq!(hit([r, b]), Some([1., 0.]));
            for (point, expected) in [
                (center, [0.5, 0.5]),
                ([l + (r - l) * 0.25, t + (b - t) * 0.75], [0.25, 0.25]),
            ] {
                let [u, v] = hit(point).unwrap();
                assert!((u - expected[0]).abs() < 1e-6 && (v - expected[1]).abs() < 1e-6);
            }
            for p in [[l - 1., t], [r + 1., b], [l, t - 1.], [r, b + 1.]] {
                assert_eq!(hit(p), None);
            }
            assert_eq!(HudTextureCache::default().map_uv(&launch.hud, center), None);
            let x = width as f32 / 800.;
            let y = height as f32 / 600.;
            for (got, want) in
                tile.dst
                    .into_iter()
                    .zip([9.375 * x, 455. * y, 148.75 * x, 593.125 * y])
            {
                assert!((got - want).abs() < 0.01, "{:?}", tile.dst);
            }
            launch.hud_cache.refresh(&mut launch.hud, &list);
            let (w, h, data) = &launch.hud_cache.entries[tile.texture as usize];
            assert!(*w > 1 && *h > 1 && data.len() == (*w * *h * 4) as usize);

            assert!(stats.missing_textures.is_empty(), "{stats:?}");
            let mut tiles: Vec<_> = list
                .quads
                .iter()
                .filter(|q| {
                    list.textures[q.texture as usize]
                        .to_ascii_lowercase()
                        .starts_with(&prefix)
                        && (q.dst[3] - height as f32).abs() < 0.01
                })
                .map(|q| q.dst)
                .collect();
            tiles.sort_by(|a, b| a[0].total_cmp(&b[0]));
            assert_eq!(tiles.len(), 4, "{skin}: {tiles:?} {:?}", list.textures);
            let mut edge = 0.0;
            for rect in &tiles {
                assert!(
                    (rect[0] - edge).abs() < 0.01 && rect[2] > rect[0],
                    "{skin}: {tiles:?}"
                );
                edge = rect[2];
            }
            assert!((edge - width as f32).abs() < 0.01, "{skin}: {tiles:?}");
        }
    }

    #[test]
    fn dota_menu_play_submits_twelve_taverns_to_the_scene() {
        let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
        let root = corpus.join("WarcraftIIIFrozenThrone");
        let map = corpus.join("DotA v6.83d.w3x");
        if let Some(missing) = install_root_missing(&root)
            .or_else(|| (!map.is_file()).then(|| map.display().to_string()))
        {
            assert!(
                std::env::var_os("WAR3_REQUIRE_DOTA_CORPUS").as_deref()
                    != Some(std::ffi::OsStr::new("1")),
                "missing DotA corpus: {}",
                missing
            );
            eprintln!("skip-with-reason: missing {missing}");
            return;
        }
        assert_dota_identity(&map);
        let handoff = PlayHandoff {
            request: PlayRequest {
                map_path: map.clone(),
                flags: PLAY_REQUEST_GATE_BIT,
                game_type_flags: 0,
            },
            adv_flags: 0,
            multiplayer: false,
        };
        // 走 phase::advance_menu 真正消费的逐步入口，避免同步包装补装数据掩盖漏接。
        let mut stepper = WorldAssemblyStepper::new(
            Args::default(),
            root,
            map.to_str().unwrap().to_owned(),
            Some(handoff),
            true,
        );
        let mut launch = loop {
            if let WorldAssemblyStep::Ready(world) = stepper.step().expect("menu Play") {
                break world;
            }
        };
        check_console(&mut launch, "nightelf");
        let snapshot = launch.driver.chain().world_state();
        let ground = launch.geoset_face.as_ref().expect("terrain draw list");
        let last_ground_slot = ground
            .geoset
            .blocks
            .iter()
            .flat_map(|b| std::iter::once(b.slot).chain(b.entries.iter().map(|e| e.slot)))
            .max()
            .unwrap();
        let cliffs: Vec<_> = ground
            .geoset
            .emissions
            .iter()
            .filter(|e| e.slot > last_ground_slot)
            .collect();
        assert_eq!(cliffs.len(), 2233, "E-0300 DotA cliff face audit count");
        assert!(cliffs.iter().all(|e| e.fmt == 2 && e.index_count > 0));
        // 特殊格谓词（FUN_6f72d060 四路真算，E-0300 增补十 E／十一 B）：
        // DotA 2312 格不入地面游程带（崖/斜坡格），cliff 带模型单独呈现。
        assert_eq!(
            ground.geoset.special_cell_count, 2312,
            "DotA special cells excluded from ground geoset"
        );
        if let Some(geoset) = &launch.geoset_face {
            launch
                .driver
                .chain_mut()
                .set_camera_ground_z(geoset.ground_z.clone());
        }
        launch.driver.chain_mut().camera_step_dt(0.0);
        let camera = launch.driver.chain().camera_state().unwrap();
        assert_eq!(camera.target_position()[..2], [-6990.0, 6840.0]);
        let m = super::super::game_camera::from_state(camera, 800.0, 600.0).view_proj;
        super::super::command_card::check_tavern_cards(&mut launch, &m, &snapshot);
        let mut scene = launch.world_scene.expect("world scene");
        scene.update_script_units(&snapshot.script_units, |path| {
            launch.hud.read_texture_bytes(path)
        });
        let mut placements: Vec<_> = scene
            .draw_instances()
            .filter_map(|(instance, model, transform)| {
                let path = &scene.models()[model].path;
                path.eq_ignore_ascii_case(r"buildings\other\Tavern\Tavern.mdx")
                    .then(|| {
                        let [x, y, z] = transform.translation;
                        let clip = [0, 1, 2, 3]
                            .map(|i| m[i] * x + m[i + 4] * y + m[i + 8] * z + m[i + 12]);
                        let [cx, cy, cz, w] = clip;
                        assert!(
                            w > 0.0 && cx.abs() <= w && cy.abs() <= w && 0.0 <= cz && cz <= w,
                            "tavern origin {x},{y},{z} outside opening frustum: {clip:?}"
                        );
                        assert_eq!(transform.scale, [0.7; 3], "UnitUI modelScale");
                        let team = scene.instances()[instance].team.expect("tavern color");
                        (x as i32, y as i32, team)
                    })
            })
            .collect();
        placements.sort_unstable();
        let expected: Vec<_> = [-7360, -7168, -6848, -6656]
            .into_iter()
            .flat_map(|x| {
                let colors = if x < -7000 { [1, 6, 0] } else { [9, 10, 11] };
                [6464, 6784, 7104]
                    .into_iter()
                    .zip(colors)
                    .map(move |(y, team)| (x, y, team))
            })
            .collect();
        assert_eq!(
            placements, expected,
            "E-0323 OPENING-A B, actual drawable tavern placements and team colors"
        );

        let cover_index = |list: &war3::render::frameui::DrawList| {
            list.textures.iter().position(|path| {
                path.to_ascii_lowercase()
                    .ends_with("uitile-inventorycover.blp")
            })
        };
        // 开局选集＝本地槽能量圈（E-0328 初始选择；可选旗创建期供给＝产品
        // 缺省承载〔R525 落码·E-0278 R529 定谳④勘正后重述＝引擎创建链尾站
        // no-op·真供给沿留⑤〕，`SelectUnit` 过门，main 一清一加入表并投影）。
        // 空选遮盖断言改用显式清空快照（引擎空点清选的等价输入，非引擎运行
        // 态断言）。
        assert_eq!(
            snapshot.selection.len(),
            1,
            "DotA opening selection＝本地槽能量圈（可选旗创建期供给）"
        );
        assert!(snapshot.selection_from_script, "开局选集来自脚本选表");
        let mut empty_snapshot = snapshot.clone();
        empty_snapshot.selection.clear();
        empty_snapshot.selection_from_script = false;
        launch.hud.apply_world(&empty_snapshot, None);
        let (empty, stats) = launch.hud.first_frame();
        assert!(stats.missing_textures.is_empty(), "{stats:?}");
        let texture = cover_index(&empty).expect("resolved empty selection cover");
        let cover = empty
            .quads
            .iter()
            .find(|quad| quad.texture as usize == texture)
            .expect("empty selection cover quad");
        for (actual, expected) in cover.dst.into_iter().zip([472.0, 425.0, 600.0, 600.0]) {
            assert!((actual - expected).abs() < 0.001, "{:?}", cover.dst);
        }
        assert_eq!(cover.uv, [0.31640625, 0.0, 1.0, 1.0]);

        let mut selected = empty_snapshot.clone();
        let tavern = snapshot
            .script_units
            .units
            .iter()
            .find(|unit| unit.obj_id == *b"n008")
            .expect("map tavern");
        selected.selection.push(tavern.entity);
        selected.selection_from_script = true;
        launch.hud.apply_world(&selected, None);
        assert!(cover_index(&launch.hud.first_frame().0).is_none());

        launch.hud.apply_world(&empty_snapshot, None);
        let (cleared, _) = launch.hud.first_frame();
        assert_eq!(cover_index(&cleared), Some(texture));

        let mut recolored = snapshot.script_units.clone();
        recolored
            .units
            .iter_mut()
            .find(|unit| unit.entity == tavern.entity)
            .unwrap()
            .team_color = Some(9);
        let instance = scene.instance_of(tavern.entity).unwrap();
        let model_before = scene.instances()[instance].model.unwrap();
        let diff =
            scene.update_script_units(&recolored, |path| launch.hud.read_texture_bytes(path));
        let recolored = &scene.instances()[instance];
        assert_eq!(diff.moved, 0);
        assert_eq!(recolored.team, Some(9));
        assert_ne!(recolored.model, Some(model_before));
    }

    // 世界展示序列选序＋GEOA 实例路可见度门验收（E-0274 ③④ 门接线 +
    // E-0306 匹配核选序 + E-0336 出生→站立终态静态承载；hud-consolefix
    // R329 沿留②兑现）：真图场景逐焦点模型断言选序与门效果——酒馆
    // Portrait 板隐、MoonWell/HuntersHall/Ziggurat 主体在 Stand 域可见
    // （Birth-first 模型免「出生帧冻结全隐」）、全场景零整件消失。
    #[test]
    fn dota_world_display_sequence_gates_geoa_hidden_parts() {
        let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
        let root = corpus.join("WarcraftIIIFrozenThrone");
        let map = corpus.join("DotA v6.83d.w3x");
        if let Some(missing) = install_root_missing(&root)
            .or_else(|| (!map.is_file()).then(|| map.display().to_string()))
        {
            assert!(
                std::env::var_os("WAR3_REQUIRE_DOTA_CORPUS").as_deref()
                    != Some(std::ffi::OsStr::new("1")),
                "missing DotA corpus: {}",
                missing
            );
            eprintln!("skip-with-reason: missing {missing}");
            return;
        }
        let handoff = PlayHandoff {
            request: PlayRequest {
                map_path: map.clone(),
                flags: PLAY_REQUEST_GATE_BIT,
                game_type_flags: 0,
            },
            adv_flags: 0,
            multiplayer: false,
        };
        let mut launch = launch_world(
            &Args {
                local_slot: 7,
                ..Args::default()
            },
            &root,
            map.to_str().unwrap(),
            Some(handoff),
            true,
        )
        .unwrap_or_else(|code| panic!("DotA menu Play failed with exit code {code}"));
        check_console(&mut launch, "undead");
        let snapshot = launch.driver.chain().world_state();
        let mut scene = launch.world_scene.expect("world scene");
        scene.update_script_units(&snapshot.script_units, |path| {
            launch.hud.read_texture_bytes(path)
        });

        // E-0336 扎根增补。验证真实创建载荷、实例骨骼与共享网格的可见域。
        use war3::world_runtime::unit_anim::{
            present::{AnimUnit, UnitAnimHost},
            UnitMedia,
        };
        let init = launch.driver.chain().unit_init_table().unwrap();
        let tower_ids = [*b"e00R", *b"e011", *b"e00S", *b"e019"];
        for id in tower_ids {
            assert!(init.birth_init_for(u32::from_be_bytes(id)).rooted, "{id:?}");
        }
        // Aro1 与非首槽 Aro2 同样指向 Aroo，普通塔不应改变形态。
        assert!(init.is_rooted(u32::from_be_bytes(*b"eaoe")));
        assert!(init.is_rooted(u32::from_be_bytes(*b"etrp")));
        assert!(!init.birth_init_for(u32::from_be_bytes(*b"u00M")).rooted);
        let mut towers = Vec::new();
        for u in snapshot
            .script_units
            .units
            .iter()
            .filter(|u| tower_ids.contains(&u.obj_id))
        {
            let inst = &scene.instances()[scene.instance_of(u.entity).unwrap()];
            let model = &scene.models()[inst.model.unwrap()];
            let seq = model.display_sequence().unwrap();
            assert_eq!(seq, 11);
            let face = model.face.as_ref().unwrap();
            for (gs, rooted) in [(5, true), (6, true), (7, false), (12, false)] {
                assert!(face.mesh.part_geoset.contains(&gs));
                for (part, &id) in face.mesh.part_geoset.iter().enumerate() {
                    if id == gs {
                        let alpha = &face.mesh.geoset_alpha;
                        assert_eq!(alpha.visible(part, 0, 0, &[]), !rooted, "Stand gs{gs}");
                        assert_eq!(alpha.visible(part, seq, 0, &[]), rooted, "Root gs{gs}");
                    }
                }
            }
            towers.push(AnimUnit {
                entity: u.entity,
                handle: u.handle,
                media: Some(std::rc::Rc::new(UnitMedia::from_model(&face.model))),
            });
        }
        assert!(!towers.is_empty());
        let attrs = launch.driver.chain_mut().unit_attrs_mut().unwrap();
        let mut host = UnitAnimHost::new();
        host.step(&towers, attrs, 0);
        for tower in &towers {
            let anim = &mut host.get_mut(tower.handle).unwrap().anim;
            assert_eq!(anim.tags(), &[4, 11]);
            assert_eq!(anim.render_sample_input().unwrap().seq, 11);
            let calls = anim.take_slot_calls();
            let tail = &calls[calls.len() - 3..];
            assert_eq!(
                tail.iter()
                    .map(|s| (s.slot, s.tag, s.flag, s.mode))
                    .collect::<Vec<_>>(),
                [(0x8c, 0, 0x200, 1), (0x90, 4, 0, 1), (0x8c, 4, 0, 0)]
            );
        }
        host.step(&towers, attrs, 16);
        for tower in &towers {
            let anim = &mut host.get_mut(tower.handle).unwrap().anim;
            assert!(anim.take_slot_calls().is_empty());
        }

        // 逐唯一模型：选序＋(选序, 帧0) 门下的隐件集。
        let audit: Vec<(String, usize, usize, Vec<usize>)> = scene
            .models()
            .iter()
            .filter_map(|m| {
                let face = m.face.as_ref()?;
                let seq = m.display_sequence()?;
                let table = &face.mesh.geoset_alpha;
                let hidden: Vec<usize> = (0..face.mesh.parts.len())
                    .filter(|&p| !table.visible(p, seq, 0, &[]))
                    .collect();
                Some((face.path.clone(), face.mesh.parts.len(), seq, hidden))
            })
            .collect();
        assert!(!audit.is_empty(), "world scene has models");

        // 焦点模型选序锚（E-0306 匹配核：主词 stand；登记序首个 Stand 变体）。
        let seq_of = |suffix: &str| {
            audit
                .iter()
                .find(|(p, ..)| p.ends_with(suffix))
                .map(|(_, _, seq, _)| *seq)
                .unwrap_or_else(|| panic!("model {suffix} absent from scene"))
        };
        assert_eq!(seq_of(r"Tavern\Tavern.mdx"), 0, "Tavern Stand 1=seq0");
        assert_eq!(seq_of(r"MoonWell\MoonWell.mdx"), 2, "MoonWell Stand=seq2");
        assert_eq!(
            seq_of(r"HuntersHall\HuntersHall.mdx"),
            1,
            "HuntersHall Stand=seq1"
        );
        assert_eq!(seq_of(r"Ziggurat\Ziggurat.mdx"), 1, "Ziggurat Stand=seq1");

        // 门效果锚：酒馆 Portrait 板（gs0 双层材质→parts 0/1，层0 TeamColor 槽巨板＋层1
        // 贴图层）在 Stand 1 隐藏（KGAO 键 0:[0.0] 按 geoset 门控两层部件——E-0274 ③④
        // 帧字节 0 不进绘制集），其余件可见。部件数＝逐层出部件（每 geoset 层数，见 mesh）。
        for (path, parts, seq, hidden) in &audit {
            if path.ends_with(r"Tavern\Tavern.mdx") {
                assert_eq!(*parts, 7, "5 geoset：gs0/gs1 各两层→7 部件");
                assert_eq!(
                    hidden,
                    &[0, 1],
                    "tavern portrait board（gs0 两层）hidden at Stand 1"
                );
            }
        }
        // Birth-first 模型在 Stand 域的主体可见性（域内无键＝缺省 255）：
        // MoonWell 全件可见；Ziggurat 仅 P0（全序列隐藏件）隐；
        // HuntersHall 主体 P0..P2 可见；双层 geoset 的两层部件同隐同现。
        for (path, parts, seq, hidden) in &audit {
            match path {
                p if p.ends_with(r"MoonWell\MoonWell.mdx") => {
                    assert_eq!(*parts, 4, "3 geoset：gs1 两层→4 部件");
                    // P2 = Portrait-only part (Stand-domain start key 136667:[0.0],
                    // same class as tavern P0); body P0/P1 keyless in Stand = default 255.
                    assert_eq!(hidden, &[3], "moonwell body visible at Stand");
                }
                p if p.ends_with(r"Ziggurat\Ziggurat.mdx") => {
                    assert_eq!(*parts, 12, "10 geoset：gs2/gs3 各两层→12 部件");
                    // P1/P2 = body (Stand-domain keyless = default 255);
                    // P0 + P3..P9 = upgrade/portrait/attack variant parts, all
                    // keyed 0 at the Stand domain start (66667:[0.0]); gs3 两层→parts 4/5。
                    assert_eq!(
                        hidden,
                        &[0, 4, 5, 6, 7, 8, 9, 10, 11],
                        "ziggurat body visible at Stand"
                    );
                }
                p if p.ends_with(r"HuntersHall\HuntersHall.mdx") => {
                    assert_eq!(*parts, 8, "7 geoset：gs0 两层→8 部件");
                    assert_eq!(hidden, &[4, 5, 6, 7], "huntershall body visible at Stand");
                }
                _ => {}
            }
        }
        // 全场景零整件消失：任一模型在展示序列帧 0 下不得全件隐藏。
        for (path, parts, _seq, hidden) in &audit {
            assert!(
                *parts == 0 || hidden.len() < *parts,
                "whole-model vanish at display sequence: {path} {hidden:?}/{parts}"
            );
        }
    }
}
