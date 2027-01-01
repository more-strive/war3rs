//! 固定时步的对局驱动与末帧离屏呈现。

use std::collections::BTreeMap;
use std::time::Instant;

use war3::frame_driver::FrameDriver;
use war3::game_hud::HudRuntime;
use war3::game_input::winit_host::WinitInputHost;
use war3::game_input::NormalizedInput;
use war3::glue::evtrt::ActivateGate;
use war3::netcmd::SendGateReadings;
use war3::render::frame3d::{PoseRef, WorldModels};
use war3::render::splat_draw::SplatColorInputs;
use war3::render::splat_host::TerrainSplatStrip;
use war3::render::terrain_overlay::{OverlayFace, TerrainOverlayGpu};
use war3::render::world_scene::{
    build_world_models_gpu, UnitPoseLayer, WorldModelsGpu, WorldScene,
};
use war3::render::{
    upload_rgba8_mips, wgpu, Frame3d, ModelSlot, RenderFrame, TerrainLayer, CLEAR_COLOR,
};

use super::cli::Args;
use super::client_host::ClientHost;
use super::frame_run::{finish_run, push_frame_audited, HudTextureCache, Tally};
use super::game_camera;
use super::terrain::{
    build_geoset_gpu, build_water_gpu, GeosetFaceCpu, SplatStripFace, WaterFaceCpu,
};
use super::{EXIT_GPU, HOST_H, HOST_W};
use war3::render::terrain_water_geom::step_water_anim;

// ---------------------------------------------------------------------------
// 时间戳生成（入口显式生成→FrameInput；链内零墙钟）
// ---------------------------------------------------------------------------

/// 帧序×步长 → 时间戳（饱和到 i32 上限；无头算术序列=frame_driver
/// `fixed_cadence` 同式，逐帧生成免无界预算预分配）。
fn ts_of(frame: u64, step_ms: i32) -> i32 {
    let v = frame as i128 * i128::from(step_ms);
    v.clamp(i128::from(i32::MIN), i128::from(i32::MAX)) as i32
}

// ---------------------------------------------------------------------------
// 无头 GPU 域（WARP 离屏；GameHost::ensure_gpu 同形复制——render 域确定性
// 口径；组合器=Frame3d〔帧格式 Rgba8Unorm〕）
// ---------------------------------------------------------------------------

struct OffscreenGfx {
    device: wgpu::Device,
    queue: wgpu::Queue,
    frame3d: Frame3d,
}

fn offscreen_gfx() -> Result<OffscreenGfx, String> {
    let instance = war3::render::headless_instance();
    let adapter =
        war3::render::pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::None,
            force_fallback_adapter: true,
            compatible_surface: None,
            apply_limit_buckets: false,
        }))
        .map_err(|e| format!("warp-adapter-unavailable: {e:?}"))?;
    let info = adapter.get_info();
    if info.device_type != wgpu::DeviceType::Cpu {
        return Err(format!("require-cpu-adapter got {info:?}"));
    }
    let (device, queue) = war3::render::pollster::block_on(
        adapter.request_device(&wgpu::DeviceDescriptor::default()),
    )
    .map_err(|e| format!("request_device: {e:?}"))?;
    let mut frame3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    frame3d.set_world_viewport(Some(war3::game_hud::frame_chain::world_viewport()));
    Ok(OffscreenGfx {
        device,
        queue,
        frame3d,
    })
}

fn log_scene_assets(scene: &WorldScene) {
    let stats = scene.stats();
    use war3::render::world_scene::InstanceDomain;
    for domain in [
        InstanceDomain::DooDestructable,
        InstanceDomain::DooDoodad,
        InstanceDomain::DooMapObject,
        InstanceDomain::ScriptUnit,
        InstanceDomain::GroundEffect,
    ] {
        let mut instances = 0;
        let mut drawable = 0;
        for (index, instance) in scene.instances().iter().enumerate() {
            if instance.domain == domain {
                instances += 1;
                drawable += usize::from(scene.drawable_model_at(index).is_some());
            }
        }
        println!("SCENE-DOMAIN domain={domain:?} instances={instances} drawable={drawable}");
    }
    let mut textures = std::collections::BTreeSet::new();
    let mut texture_slots = 0;
    let mut missing_textures = 0;
    let mut parts = 0;
    let mut animated_models = 0;
    let mut emitters1 = 0;
    let mut emitters2 = 0;
    let mut ribbons = 0;
    let mut attachments = 0;
    let mut lights = 0;
    for model in scene.models() {
        if let Some(error) = &model.load_error {
            println!("SCENE-MODEL-FAILED path={:?} error={error}", model.path);
        }
        let Some(face) = &model.face else { continue };
        textures.extend(&face.mesh.texture_paths);
        texture_slots += face.mesh.texture_paths.len();
        missing_textures += face.tex_failed.len();
        parts += face.mesh.parts.len();
        animated_models += usize::from(face.animated());
        emitters1 += face.model.particle_emitters1.len();
        emitters2 += face.model.particle_emitters2.len();
        ribbons += face.model.ribbon_emitters.len();
        attachments += face.model.attachments.len();
        lights += face.model.lights.len();
        for path in &face.tex_failed {
            println!("SCENE-TEXTURE-FAILED model={:?} path={path:?}", model.path);
        }
    }
    println!(
        "SCENE-ASSETS instances={} drawable={} hidden={} models={}/{} textures={} texture_slots={texture_slots} missing_textures={missing_textures} material_parts={parts} animated_models={animated_models} prem={emitters1} pre2={emitters2} ribbons={ribbons} attachments={attachments} lights={lights}",
        stats.instances, stats.drawable, stats.hidden, stats.models_loaded, stats.model_keys, textures.len(),
    );
}

// ---------------------------------------------------------------------------
// 无头模式：固定帧驱动 + 末帧一次离屏呈现
// ---------------------------------------------------------------------------

pub(super) fn run_headless(
    mut driver: FrameDriver<ClientHost>,
    mut hud: HudRuntime,
    mut cache: HudTextureCache,
    geoset_face: Option<GeosetFaceCpu>,
    overlay_face: Option<OverlayFace>,
    splat_face: Option<SplatStripFace>,
    mut water_face: Option<WaterFaceCpu>,
    mut world_scene: Option<WorldScene>,
    args: &Args,
    input_schedule: Option<BTreeMap<u64, Vec<NormalizedInput>>>,
    mut local_loading: Option<super::local_match::LocalMatchLoading>,
    gate: ActivateGate,
    started: Instant,
) -> i32 {
    println!("MODE headless=1 fixed-step=25ms (explicit entry-generated timestamps; not a behavior-evidence run)");
    println!(
        "INPUT-GATE activate={} (explicit host reading; no glue focus face in this entry)",
        if args.activate_gate_open {
            "open"
        } else {
            "blocked"
        }
    );
    if let Some(schedule) = &input_schedule {
        println!(
            "INPUT-SCRIPT frames={} tokens={}",
            schedule.len(),
            schedule.values().map(Vec::len).sum::<usize>()
        );
    }
    if let Some(ground) = &geoset_face {
        driver
            .chain_mut()
            .set_camera_ground_z(ground.ground_z.clone());
    }
    let mut tally = Tally::default();
    tally.exit_reason = "budget-frames";

    let mut input_host = WinitInputHost::new();
    let mut loading_screen = local_loading.as_ref().map(|loading| loading.headless_screen(&driver));
    // splat 条带宿主（E-0300 增补十六两站·SPLAT-W5b）：块域=SCENE-SPLATGRID
    // 桥面域（无地图=0×0 零态）。逐驱动帧两站体（离线声明=无相机→视域重装站
    // 不调〔增补十六 §4〕、门关→站 1 跳、通道无 IdleTick 供给→dt_idle=0）。
    let mut strip = match splat_face.as_ref() {
        Some(f) => TerrainSplatStrip::new(f.block_cols, f.block_rows),
        None => TerrainSplatStrip::new(0, 0),
    };

    let mut frame_i: u64 = 0;
    loop {
        if args.max_frames.is_some_and(|n| tally.frames >= n) {
            break;
        }
        if args
            .max_ms
            .is_some_and(|ms| started.elapsed().as_millis() as u64 >= ms)
        {
            tally.exit_reason = "budget-ms";
            break;
        }
        // 帧前注入该帧脚本事件（origin=Host）→ 帧时一次排空（窗口模式同构：
        // winit 事件帧间入环，drain_frame 单一源装配）。
        if let Some(events) = input_schedule.as_ref().and_then(|s| s.get(&frame_i)) {
            for e in events {
                if let (Some(screen), NormalizedInput::Key { vk: 0x20, kind, .. }) =
                    (loading_screen.as_mut(), e)
                {
                    if *kind == war3::game_input::KeyKind::Press {
                        screen.continue_local_loading();
                    }
                    continue;
                }
                input_host.push_host(*e);
            }
        }
        if let Some(slot) = loading_screen.as_mut().and_then(|screen| screen.take_completion_report()) {
            if !local_loading.as_mut().is_some_and(|loading| loading.report(&mut driver, slot)) {
                println!("WORLD-ENTRY-FAILED kind=local-loading-report");
                return super::EXIT_WORLD;
            }
            loading_screen = None;
            local_loading = None;
        }
        let input = input_host.frame(ts_of(frame_i, 25), gate, SendGateReadings::OPEN, None);
        frame_i += 1;
        // 对局相机补间推进（CAM-TWEEN）：固定步长 25ms（入口算术序列同源；
        // delta 帧位沿留㊀=显式供给声明）。
        driver.chain_mut().camera_step_dt(0.025);
        // 车道定时器域 +0x48 刷新读数（--timer-clock ts 供给策略，窗口化支
        // ClientApp::frame 同形）。
        if args.timer_clock {
            driver.host_mut().now_sec = input.ts_ms as f32 / 1000.0;
        }
        push_frame_audited(&mut driver, input, &mut tally);
        if let Some(scene) = world_scene.as_mut() {
            let chain = driver.chain();
            scene.sync_ground_effects(chain.script_effects(), chain.hud_face().game_ms, |p| {
                hud.read_texture_bytes(p)
            });
        }
        // 条带两站体（FUN_6f368480 地形域；离线声明域=walker/camera 双缺席）。
        strip.update(None, None);
    }

    // 场景差分（脚本单位面=车道活记录投影；E-0253 U-D3×E-0281——末帧一次
    // 收面，无头固定步进段内新增/移动/移除累计于面内；单位模型装载走 HUD
    // 同一读档闭包）。
    let snapshot = driver.chain().world_state();
    if let Some(scene) = world_scene.as_mut() {
        scene.update_script_units(&snapshot.script_units, |p| hud.read_texture_bytes(p));
        if let Some(lane) = driver.chain_mut().script_exec_mut() {
            scene.sync_daynight_lights(&lane.core.fx_env().daynight, |path| hud.read_bytes(path));
            for error in scene.daynight_light_errors() {
                eprintln!("SCENE-DNC {error}");
            }
        }
    }

    // RenderFrame（无头面）：末帧一次离屏 WARP 呈现——`encode_frame` 组合
    // （地形 pass→世界模型层→HUD；HUD-only 帧契约合法缺席各层）。
    let (mut list, _) = {
        hud.apply_world(&snapshot, driver.chain().prelude().map(|p| &p.entities));
        hud.first_frame()
    };
    cache.append_map(&hud, &mut list);
    cache.refresh(&mut hud, &list);
    match offscreen_gfx() {
        Ok(mut gfx) => {
            let textures: Vec<wgpu::Texture> = cache
                .entries
                .iter()
                .map(|(w, h, p)| {
                    upload_rgba8_mips(&gfx.device, &gfx.queue, *w, *h, &[(0, p.clone())])
                })
                .collect();
            let target = gfx.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("game-client-offscreen"),
                size: wgpu::Extent3d {
                    width: HOST_W,
                    height: HOST_H,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            let view = target.create_view(&wgpu::TextureViewDescriptor::default());
            // 场景 GPU 面（格式=离屏 Rgba8Unorm）：地形=地面游程带主路径
            // （w42 第②轮 W3 入口——E-0300 增补四契约六输入闭面承载；诊断
            // 编码退役=构建失败不回落诊断管线，显式结构化行）；覆盖层=
            // 纯色路径显示叠层（E-0298 消费刀②——E-0268 四段序 ①→③）；
            // 世界模型层=实体驱动多实例（E-0249 面①消费——每唯一模型一
            // 渲染器+逐实例世界矩阵）。
            let mut geoset_gpu = geoset_face
                .as_ref()
                .map(|f| {
                    build_geoset_gpu(&gfx.device, &gfx.queue, wgpu::TextureFormat::Rgba8Unorm, f)
                })
                .transpose()
                .expect("geoset gpu 构建不应失败（CPU 面已过校验）");
            // 覆盖层 GPU＝真实投影面（R322 沿留①深度域 reopening 接线，
            // OVL-FACE-FIX-W 2026-12-14：origin+grid×32.0→view_proj；LEQUAL
            // +写开＝E-0300 增补十 A record=0——ground/water 同形 write_view_proj
            // 逐帧重写；窗口化支同形接线点=windowed.rs〔CAM 窗域，本窗零触碰〕）。
            // 装载期空覆盖不构建（OVL-FP-SWITCH-W'' 2026-12-14 切换＝引擎装载
            // 期空面：E-0298 事实⑧装载期无填充站＋增补三 §3 唯一 setter 死码；
            // 空计划=NoTextures 结构化拒契约域）——放置域承载=from_coverage
            // 戳记面，结构化行显式降级非静默。
            let overlay_gpu = overlay_face
                .as_ref()
                .filter(|o| o.mesh.index_count() > 0)
                .map(|o| {
                    TerrainOverlayGpu::new_with_projection(
                        &gfx.device,
                        &gfx.queue,
                        &o.mesh,
                        wgpu::TextureFormat::Rgba8Unorm,
                        &o.plan,
                        &[],
                        0x4e,
                        o.origin,
                    )
                    .expect("覆盖层管线构建（mesh/plan 已过装配校验）")
                });
            if overlay_gpu.is_none() {
                println!(
                    "SCENE-OVERLAY-SKIP reason=load-empty-coverage (engine load-time face; placement domain=from_coverage)"
                );
            }
            // 水体 GPU（R318 WATERWIRE：E-0300 增补十二消费；无水=空槽通道）。
            // 帧动画预步进（R319：固定步 25ms×已走帧数＝FUN_6f715270 数学
            // 单源逐帧——确定性锚面）。
            if let Some(wf) = water_face.as_mut() {
                if let Some((params, st)) = wf.anim.as_mut() {
                    for _ in 0..tally.frames {
                        step_water_anim(params, st, 0.025);
                    }
                }
            }
            let mut water_gpu = match (water_face.as_ref(), geoset_face.as_ref()) {
                (Some(wf), Some(gf)) => Some(
                    build_water_gpu(
                        &gfx.device,
                        &gfx.queue,
                        wgpu::TextureFormat::Rgba8Unorm,
                        wf,
                        gf,
                    )
                    .expect("water gpu 构建不应失败（CPU 面已过校验）"),
                ),
                _ => None,
            };
            if let Some(water) = water_gpu.as_mut() {
                let lights = world_scene.as_ref().and_then(|scene| scene.unit_lights());
                water.write_scene_lights(&gfx.queue, lights);
            }
            if let (Some(w), Some(wf)) = (water_gpu.as_ref(), water_face.as_ref()) {
                if let Some(st) = w.anim_state() {
                    let (p, _) = wf.anim.as_ref().unwrap();
                    let _ = p;
                    println!(
                        "SCENE-WATER-ANIM u={:.8} v={:.8} z={:.8} tex_idx={} frames_stepped={}",
                        st.u_off, st.v_off, st.z_off, st.tex_idx, tally.frames
                    );
                }
            }
            // 对局相机域接线（CAM-W 2026-12-12）：域值当前值投影→呈现相机
            // （E-0323 C1/C5 球坐标 eye/target×E-0254 WRES-EV FUN_6f0d31d0/
            // FUN_6f0d2ad0 转录单一源=game_camera::from_state；离屏目标
            // 800×600）。up=ẑ 承载与补间/边界沿留=game_camera 模块文档；
            // 车道缺席（None）＝保持装载面相机，不猜缺省。地形层矩阵逐帧
            // 重写（构造期=顶视正交验证面）；末帧一次（确定性口径）。
            let cam_frame = driver
                .chain()
                .camera_state()
                .map(|c| game_camera::from_state(c, HOST_W as f32, HOST_H as f32));
            if let Some(cf) = cam_frame.as_ref() {
                if let Some(ground) = geoset_gpu.as_mut() {
                    ground.write_world_view_proj(&gfx.queue, &cf.view_proj);
                    let fog = driver
                        .chain()
                        .terrain_fog_state()
                        .and_then(war3::render::model_shading::SceneFog::from_terrain_state);
                    ground.write_scene_fog(&gfx.queue, fog);
                    let lights = world_scene.as_ref().and_then(|scene| scene.terrain_lights());
                    ground.write_scene_lights(&gfx.queue, lights);
                    println!("SCENE-DISTANCE-FOG {fog:?}");
                }
                if let Some(water) = water_gpu.as_ref() {
                    water.write_view_proj(&gfx.queue, &cf.view_proj);
                }
                // 覆盖层投影面同源矩阵（R322 沿留①接线；构造期=零矩阵，
                // 相机缺席=验证面声明域不写）。
                if let Some(overlay) = overlay_gpu.as_ref() {
                    overlay.write_view_proj(&gfx.queue, &cf.view_proj);
                }
                println!(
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
                );
            }
            let terrain = match (&geoset_gpu, &overlay_gpu) {
                // 地面游程带主路径（w42 第②轮 W3 入口；诊断编码退役——
                // 无 geoset 不回落诊断管线）。headless 面=非元组 Option。
                (Some(g), Some(o)) => TerrainLayer::Geoset {
                    ground: g,
                    overlay: Some(o),
                    projection: None,
                    water: water_gpu.as_ref(),
                },
                (None, Some(o)) => TerrainLayer::Overlay(o),
                (Some(g), None) => TerrainLayer::Geoset {
                    ground: g,
                    overlay: None,
                    projection: None,
                    water: water_gpu.as_ref(),
                },
                (None, None) => TerrainLayer::None,
            };
            let chain = driver.chain_mut();
            let mut buildings = 0;
            let mut units = 0;
            let mut unknown = 0;
            let definitions = chain.unit_obj_db().zip(chain.txt_tables());
            for unit in &snapshot.script_units.units {
                match definitions
                    .and_then(|(db, txt)| {
                        war3::objinfo::resolve_unit_obj_fields(&unit.obj_id, db, txt)
                    })
                    .and_then(|fields| fields.is_building)
                {
                    Some(true) => buildings += 1,
                    Some(false) => units += 1,
                    None => unknown += 1,
                }
            }
            println!("SCENE-SCRIPT-UNITS buildings={buildings} units={units} unknown={unknown}");
            if let Some(lane) = chain.script_exec_mut() {
                let records = &lane.core.fx_env().effects.records;
                let attached = records
                    .values()
                    .filter(|effect| effect.target_widget.is_some())
                    .count();
                let destroying = records
                    .values()
                    .filter(|effect| effect.destroy_action.is_some())
                    .count();
                println!("SCENE-SCRIPT-EFFECTS records={} attached={attached} destroy_recorded={destroying}", records.len());
            }
            let mut world_gpu = world_scene.as_ref().and_then(|s| {
                log_scene_assets(s);
                build_world_models_gpu(&gfx.device, &gfx.queue, wgpu::TextureFormat::Rgba8Unorm, s)
            });
            // 每实体 PRE2 宿主对账＋已应用偏好＋dt 生产轨录接线（E-0326 增补二
            // 对账/偏好；增补三 事实⑭·R-EV3-1 钟驱步进——now＝末帧时间戳显式
            // 输入，与单位动画链 now 域同源）。
            if let (Some(g), Some(s)) = (world_gpu.as_mut(), world_scene.as_ref()) {
                g.sync_particles(&gfx.device, &gfx.queue, wgpu::TextureFormat::Rgba8Unorm, s);
                match args.particles_applied {
                    Some(v) => {
                        g.particles.apply_particles_pref(v);
                        println!(
                            "PARTICLES-PREF input=applied tier={v} scale={:.3} hosts={}",
                            war3::prefs::particles_scale(v),
                            g.particles.host_count(),
                        );
                    }
                    None => println!(
                        "PARTICLES-PREF input=never-applied scale={:.3} hosts={}",
                        war3::prefs::PARTICLE_DENSITY_UNAPPLIED_INIT,
                        g.particles.host_count(),
                    ),
                }
                // dt 生产轨录（R-EV3-1）：每宿主 `(now−last)×scale`→带门 ×0.001；
                // now＝末帧时间戳（同下方单位动画链 last_ts 域）。
                let now_ms = frame_i.checked_sub(1).map(|i| ts_of(i, 25)).unwrap_or(0);
                g.particles.step_all_from_clock(
                    now_ms as u32,
                    war3::render::particle2::TIME_SCALE_E0326,
                    &g.renderers,
                );
                // 粒子视空间网格上传（步进之后、绘制 pass 之前）。
                // 对局相机覆盖（CAM-W）：模型层 view_proj/粒子相机对=域值
                // 投影同源矩阵（upload 消费视图半，须在覆盖之后）。
                if let Some(cf) = cam_frame.as_ref() {
                    g.override_camera(cf.view_proj, cf.view, cf.proj);
                }
                g.upload_particles();
            }
            // 单位动画链呈现步（E-0332 消费注记二）：末帧一次——各实例挂接（建精灵）＋取用边界
            // 事件载荷＋首绘一次（now＝末帧时间戳，显式输入；缺省装载钟策略 ⇒ 首绘 dt=0）＋姿态缓冲。
            let last_ts = frame_i.checked_sub(1).map(|i| ts_of(i, 25)).unwrap_or(0);
            let pose_layer: Option<UnitPoseLayer> = match (world_gpu.as_mut(), world_scene.as_ref())
            {
                (Some(w), Some(s)) => {
                    let mut layer = UnitPoseLayer::new(&gfx.device, &gfx.queue);
                    let attrs = driver.chain_mut().unit_attrs_mut();
                    layer.step_world(w, s, &snapshot.script_units, attrs, last_ts, false);
                    Some(layer)
                }
                _ => None,
            };
            // 逐实例姿态引用（与绘制清单平行同序）；无姿态件＝空表 ⇒ 既有入口。
            let poses: Vec<Option<PoseRef>> = match (&pose_layer, &world_gpu, world_scene.as_ref())
            {
                (Some(layer), Some(w), Some(s)) => layer.pose_refs(w, s),
                _ => Vec::new(),
            };
            let unit_poses = pose_layer.as_ref().map_or(0, |layer| {
                snapshot
                    .script_units
                    .units
                    .iter()
                    .filter(|unit| layer.pose_of(unit.entity).is_some())
                    .count()
            });
            let frame = RenderFrame {
                terrain,
                model: ModelSlot::Absent,
                world_models: world_gpu.as_mut().map(|w| {
                    let WorldModelsGpu {
                        renderers,
                        draws,
                        view_proj,
                        particles,
                        ..
                    } = w;
                    WorldModels {
                        renderers: &mut renderers[..],
                        draws: &draws[..],
                        view_proj: *view_proj,
                        // 首帧动画时刻 t=0 显式（确定性口径；序列域取模在
                        // render_animated 内）。
                        anim_ms: Some(last_ts as f32),
                        // 每实体 PRE2 宿主（同 pass 几何之后发射；生产推进未接线）。
                        particles: Some(particles),
                    }
                }),
                model_anim_ms: None,
                hud: &list,
                hud_textures: &textures,
                camera: None,
                // splat 条带（SPLAT-W5b 接线）：池=0xa0 槽池（基线空＝零发射）、
                // 门源=[ctx+0x970] ctor 0x7d91、gpu=None=离线入口无 view_proj。
                splats: Some(strip.splat_frame(false, SplatColorInputs::LOCAL_MISCDATA, None)),
            };
            let (mut encoder, outcome) = if poses.is_empty() {
                match gfx
                    .frame3d
                    .encode_frame(&gfx.device, &gfx.queue, &view, frame, CLEAR_COLOR)
                {
                    Ok(pair) => pair,
                    Err(e) => {
                        println!("GPU-FAILED stage=encode_frame kind={e}");
                        return EXIT_GPU;
                    }
                }
            } else {
                match gfx.frame3d.encode_frame_posed(
                    &gfx.device,
                    &gfx.queue,
                    &view,
                    frame,
                    CLEAR_COLOR,
                    &poses,
                ) {
                    Ok(pair) => pair,
                    Err(e) => {
                        println!("GPU-FAILED stage=encode_frame kind={e}");
                        return EXIT_GPU;
                    }
                }
            };
            // 读回（bytes_per_row 256 对齐剥行——离屏参照面同形）。
            let bpr = (HOST_W * 4).next_multiple_of(256);
            let readback = gfx.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("game-client-readback"),
                size: bpr as u64 * HOST_H as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            encoder.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture: &target,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyBufferInfo {
                    buffer: &readback,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(bpr),
                        rows_per_image: None,
                    },
                },
                wgpu::Extent3d {
                    width: HOST_W,
                    height: HOST_H,
                    depth_or_array_layers: 1,
                },
            );
            gfx.queue.submit([encoder.finish()]);
            let slice = readback.slice(..);
            slice.map_async(wgpu::MapMode::Read, |_| ());
            gfx.device
                .poll(wgpu::PollType::Wait {
                    submission_index: None,
                    timeout: None,
                })
                .expect("offscreen poll");
            let data = slice.get_mapped_range().expect("读回映射");
            let mut pixels = Vec::with_capacity((HOST_W * HOST_H * 4) as usize);
            for row in 0..HOST_H as usize {
                let start = row * bpr as usize;
                pixels.extend_from_slice(&data[start..start + (HOST_W * 4) as usize]);
            }
            drop(data);
            readback.unmap();
            let coverage = pixels.chunks_exact(4).filter(|px| px[3] > 0).count();
            // 水体像元数值锚（R318 WATERWIRE）：蓝通道显著高于红/绿＝水体类
            // 色簇（通道算术统计＝确定性数值面，非视觉判读）。
            let water_px = pixels
                .chunks_exact(4)
                .filter(|px| {
                    // 读回落盘=BGRA 字节序：byte0=B、byte2=R（水体=蓝通道显著主导）。
                    let (b, r, g, a) = (px[0] as u16, px[2] as u16, px[1] as u16, px[3] as u16);
                    b > r + 30 && b > g + 30 && a > 0
                })
                .count();
            tally.presented += 1;
            println!(
                "PRESENTED quads={} textures={} coverage={}/{} terrain={} model={} anim={} world_instances={} unit_poses={} doodad_poses={}",
                list.quads.len(),
                list.textures.len(),
                coverage,
                pixels.len() / 4,
                usize::from(outcome.terrain_drawn),
                usize::from(outcome.model_drawn),
                match outcome.anim_applied {
                    Some(t) => t.to_string(),
                    None => "none".to_string(),
                },
                outcome.world_model_instances,
                unit_poses,
                pose_layer.as_ref().map_or(0, |layer| layer.pose_len().saturating_sub(unit_poses)),
            );
            println!(
                "SCENE-SUBMIT pass_draws={} distance_draws={} particle_batches={} splat_draws={}",
                outcome.world_material_draws[0],
                outcome.world_material_draws[1],
                outcome.world_particle_batches,
                outcome.splat_gpu_draws,
            );
            // 顶色直方图（数值统计面；水体检视用——通道算术非视觉判读）。
            let mut hist: std::collections::BTreeMap<[u8; 4], usize> = Default::default();
            for px in pixels.chunks_exact(4) {
                *hist.entry([px[0], px[1], px[2], px[3]]).or_default() += 1;
            }
            let mut top: Vec<([u8; 4], usize)> = hist.into_iter().collect();
            top.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
            let top_desc = top
                .iter()
                .take(8)
                .map(|(c, n)| format!("{:02x}{:02x}{:02x}{:02x}x{}", c[0], c[1], c[2], c[3], n))
                .collect::<Vec<_>>()
                .join(",");
            println!("WATER-PX water_px={water_px} coverage={coverage} top={top_desc}");
            let _ = std::fs::write(".local/cam-ev3/headless-frame.bin", &pixels);
        }
        Err(e) => {
            println!("GPU-FAILED stage=offscreen_gfx kind={e}");
            return EXIT_GPU;
        }
    }
    let local_slot = driver.chain().script_local_player_slot();
    finish_run(
        &mut driver,
        &mut hud,
        &tally,
        "warp-offscreen",
        started,
        local_slot,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headless_cadence_matches_frame_driver_fixed_cadence() {
        // 无头时间戳=入口算术序列，与 frame_driver::fixed_cadence 同式
        //（单一源对拍；0 起每帧 25ms 前进，饱和 i32 上限）。
        use war3::frame_driver::fixed_cadence;
        let frames = fixed_cadence(0, 25, 3);
        let ts: Vec<i32> = frames.iter().map(|f| f.ts_ms).collect();
        assert_eq!(ts, vec![0, 25, 50]);
        assert_eq!(
            (0..3).map(|i| ts_of(i, 25)).collect::<Vec<_>>(),
            ts,
            "入口逐帧生成=frame_driver 批序列"
        );
        assert_eq!(ts_of(u64::MAX, 25), i32::MAX, "饱和上界");
    }
}
