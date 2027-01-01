//! 帧节拍、驱动更新、HUD/GPU 组合与呈现。

use std::time::Instant;

use war3::camstate::ScrollGateSupply;
#[cfg(feature = "fontraster")]
use war3::font::misc_ui::ChatFontFace;
use war3::netcmd::SendGateReadings;
use war3::render::frame3d::{WindowedPose, WorldModels};
use war3::render::splat_draw::SplatColorInputs;
use war3::render::world_scene::{build_world_models_gpu, UnitPoseLayer, WorldModelsGpu};
#[cfg(feature = "fontraster")]
use war3::render::AtlasGlyphProvider;
use war3::render::{
    upload_rgba8_mips, wgpu, Frame3d, ModelSlot, RenderFrame, TerrainLayer, CLEAR_COLOR,
};
use war3::world_entry::ChainPhase;
use winit::event_loop::ActiveEventLoop;

use super::super::command_card;
use super::super::frame_run::push_frame_audited;
use super::super::game_camera;
use super::super::session_hud::{self, ResourceProjection};
use super::super::terrain::{build_geoset_gpu, build_water_gpu};
#[cfg(feature = "fontraster")]
use super::input::update_command_tooltip_state;
use super::ClientApp;

/// 窗口化墙钟生成器（会话起点起算毫秒；入口侧显式生成——无头侧=入口算术
/// 序列，两路均由本入口供给 `FrameInput::ts_ms`）。
#[derive(Debug, Clone)]
pub(super) struct WallCadence {
    start: Instant,
    next_frame: u64,
}

impl WallCadence {
    pub(super) fn new() -> Self {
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

/// 帧重入闸（WINDOW-MOVE-FPS-W）：`RedrawRequested` 与窗口移动补帧两路
/// 共用，保证同一时刻只有一帧在渲染（拖动期的 `Moved` 在 `WM_WINDOWPOSCHANGED`
/// 回调内同步派发，可能落在一次正在执行的帧中）。
#[derive(Default)]
pub(super) struct FrameGate {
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
pub(super) struct CameraLogGate {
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

impl ClientApp {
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

    /// 一帧（重入闸入口）：`RedrawRequested` 与 `Moved` 补帧共用，闸内只
    /// 允许一帧在途；早退路径经 [`FrameGate::leave`] 统一放行。
    pub(super) fn frame(&mut self, event_loop: &ActiveEventLoop) {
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
            let daynight = &lane.core.fx_env().daynight;
            self.hud.sync_clock(&snapshot.clock, daynight);
            if let Some(scene) = self.world_scene.as_mut() {
                scene.sync_daynight_lights(daynight, |path| self.hud.read_bytes(path));
            }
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
            let (bound, plan) = command_card::bind(&mut self.hud, self.driver.chain(), &snapshot);
            self.command_plan = plan;
            if bound > 0 && !self.command_cells_logged {
                let sell = self
                    .command_plan
                    .iter()
                    .filter(|(_, c)| {
                        matches!(c, war3::game_hud::cmdbar_cards::CardCell::Sell { .. })
                    })
                    .count();
                println!(
                    "CMDBAR-CELLS bound={bound} sell={sell} abilities={} seller_entity={} (CMD-CARD-W)",
                    bound - sell,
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
            self.minimap_content
                .frame(&mut chain, &snapshot, [size_w, size_h], self.local_slot);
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
        let (n, true_icons) = command_card::append_icons(&self.hud, &self.command_plan, &mut list);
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
        if let Some((_, water)) = self.water_gpu.as_mut() {
            water.step_anim(&gfx.queue, dt);
            let lights = self.world_scene.as_ref().and_then(|scene| scene.unit_lights());
            water.write_scene_lights(&gfx.queue, lights);
        }
        // 顶视验证矩阵在创建时写入。对局相机在场时同时启用悬崖背面剔除。
        if let Some((_, ground)) = self.geoset_gpu.as_mut() {
            if let Some(cf) = cam_frame.as_ref() {
                ground.write_world_view_proj(&gfx.queue, &cf.view_proj);
            }
            let fog = cam_frame
                .as_ref()
                .and(self.driver.chain().terrain_fog_state())
                .and_then(war3::render::model_shading::SceneFog::from_terrain_state);
            ground.write_scene_fog(&gfx.queue, fog);
            let lights = self.world_scene.as_ref().and_then(|scene| scene.terrain_lights());
            ground.write_scene_lights(&gfx.queue, lights);
            if self.tally.presented == 0 {
                println!("SCENE-DISTANCE-FOG {fog:?}");
                if let Some(scene) = self.world_scene.as_ref() {
                    for error in scene.daynight_light_errors() {
                        eprintln!("SCENE-DNC {error}");
                    }
                }
            }
        }
        let terrain_layer = match (self.geoset_gpu.as_ref(), self.overlay_gpu.as_ref()) {
            // 地面游程带主路径+覆盖层叠层（w42 第②轮 W3 入口；诊断编码
            // 退役——无 geoset 不回落诊断管线）。
            (Some((_, g)), overlay) => TerrainLayer::Geoset {
                ground: g,
                overlay: overlay.map(|(_, o)| o),
                projection: None,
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

#[cfg(test)]
mod tests {
    use super::{CameraLogGate, FrameGate, WallCadence};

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
