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
use war3::netcmd::chain::{ChainRecord, EVENT_FLAG_PARSED};
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::objdb::UnitObjDb;
use war3::prefs::RuntimePreferences;
use war3::render::game_frame::TerrainFace;
use war3::render::read_display_truth;
use war3::render::terrain_overlay::OverlayFace;
use war3::render::world_scene::WorldScene;
use war3::world_entry::EntryStartError;
use war3::worldstart::WorldStartFailure;

use super::cli::{parse_input_script, Args, USAGE};
use super::client_host::ClientHost;
use super::frame_run::HudTextureCache;
use super::local_match::{LocalMatchLoading, LocalMatchSetup};
use super::terrain::{GeosetFaceCpu, SplatStripFace, WaterFaceCpu};
use super::{
    activate_gate, install_root_missing, jass_gate_effective, mode_prefs_from_truth,
    script_bootstrap, script_bootstrap_stage, EXIT_INSTALL_ROOT, EXIT_JASS, EXIT_MAP, EXIT_SCRIPT,
    EXIT_USAGE, EXIT_WORLD, GFX_FULLSCREEN_BASE_DEFAULT, HOST_H, HOST_W,
};

mod scene;
mod terrain_faces;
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
    menu_loading_screen: bool,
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
    destructable_meta: Option<war3::objdb::MetaTable>,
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
            menu_loading_screen: false,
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
            destructable_meta: None,
            driver: None,
            world_scene: None,
            session_gate: (false, "unset"),
            bootstrap_outputs: None,
        }
    }

    pub(super) fn with_menu_loading_screen(mut self) -> Self {
        self.menu_loading_screen = true;
        self
    }

    pub(super) fn custom_local_loading(&self) -> bool {
        self.local_match.as_ref().is_some_and(LocalMatchSetup::custom_screen)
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
        let bootstrap_outputs =
            match script_bootstrap_stage(driver, root, map, self.local_match.is_some()) {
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
        let (hud_cache, unit_profile_bands) =
            super::command_card::prepare_unit_tables(driver.chain_mut(), &self.root, &self.map);
        let mut hud = self.hud.take().expect("stage 1 已建 hud");
        if let Some(lane) = driver.chain_mut().script_exec_mut() {
            hud.install_board_strings(lane.core.quest_board_mut());
            let misc = hud.read_bytes("Units\\MiscData.txt").unwrap_or_default();
            let config = war3::world_runtime::fx_env::daynight::LightDomainConfig::from_miscdata(
                &String::from_utf8_lossy(&misc),
            );
            lane.core.fx_env_mut().daynight.apply_light_domain_config(config);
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
            match local_match.start(&mut driver, setup_tick, self.menu_loading_screen) {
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

        // E-0298 事实⑥：世界初始化装配通行数据，随后 main 可读写（E-0314 T2）。
        if local_loading.is_some() {
            match bootstrap_outputs.map_pathing_bytes {
                None => println!("MAP-PATHING-UNAVAILABLE reason=missing-or-unreadable-wpm"),
                Some(bytes) => match war3::mapload::parse_wpm_grid(&bytes) {
                    Some(wpm) if driver.chain_mut().install_map_pathing(&wpm) => {
                        println!(
                            "MAP-PATHING-INSTALLED width={} height={}",
                            wpm.width, wpm.height
                        );
                    }
                    Some(_) => println!("MAP-PATHING-UNAVAILABLE reason=unsupported-map-domain"),
                    None => println!("MAP-PATHING-UNAVAILABLE reason=unsupported-wpm"),
                },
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

            if let Some(base) = hero_misc.base.as_deref() {
                driver
                    .chain_mut()
                    .install_gameplay_misc(base, hero_misc.map_override.as_deref());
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
        if unit_profile_bands > 0 {
            let registered = driver.chain_mut().register_loaded_sell_tables();
            println!("SELL-TABLE bands={unit_profile_bands} sections_registered={registered}");
        } else {
            println!("SELL-TABLE absent");
        }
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
                        unit_db, ability_db, profile,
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
    let stepper = WorldAssemblyStepper::new(
        args.clone(),
        root.to_path_buf(),
        map.to_string(),
        play_handoff,
        hosted_window,
    );
    finish_synchronous(stepper)
}

pub(super) fn finish_synchronous(mut stepper: WorldAssemblyStepper) -> Result<WorldLaunch, i32> {
    loop {
        match stepper.step()? {
            WorldAssemblyStep::InProgress { .. } => {}
            WorldAssemblyStep::Ready(mut launch) => {
                if launch.local_loading.as_ref().is_some_and(|loading| !loading.custom_screen) {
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
mod tests;
