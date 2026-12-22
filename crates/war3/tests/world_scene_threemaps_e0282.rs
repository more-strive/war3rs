//! 三图场景帧合帧验收（C7；E-0281×E-0282 消费·2026-11-18 世界场景渲染纵深
//! 窗 w27 第 2 轮）。
//!
//! 三图选型（覆盖三 tileset×三 lightweight 树族×两 numVar 域；选图探针
//! `evidence/parsers/e0282-probe-threemaps.py`+`e0282-probe-cov.py` 钉值）：
//! - (2)BootyBay.w3m：tileset=L、LTlt×1411（numVar=10）、doodad=600；
//! - (12)IceCrown.w3m：tileset=N 冬季、WTst×4480（numVar=10）、doodad=1486；
//! - (3)Forestwalk.w3m：tileset=A、ATtr×3448（numVar=**5**）、doodad=906。
//!
//! 验收面（合帧口径=world_scene_e0249 GPU oracle 扩展三图）：
//! 1. CPU 场景面：placed/doodad/轻树计数逐图对拍+drawable==placed（E-0281
//!    三族驱动后全实例可绘制）+loadfail==0（探针 miss=0 直证）+**S 后缀
//!    跨族泛化**（WinterSnow/ATtr 模型路径=S 形）；
//! 2. GPU 面（WARP）：MVP 位级 oracle（probe_vp×world==CPU mat_mul 逐 draw）+
//!    双跑同哈希+有/无世界层差分非零；
//! 3. 跨图：三图帧哈希互异。
//!
//! 全量实例 GPU 帧留 game_client e2e（BootyBay world_instances 口径）；
//! 本测 GPU 段用前 8 draw 子集（位级与差分验证面）+每图满 CPU 面。

mod common;

use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::entity_store::DooFamilyBands;
use war3::objdb::{EffectChain, UnitObjDb};
use war3::render::entity_model_source::{DestructableModelTable, DoodadModelTable, UnitModelTable};
use war3::render::world_scene::{TerrainZModel, WorldScene};
use war3::world_entry::WorldEntryChain;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 三图期望（选图+在档率探针+死态实测钉值；(名, tileset, 轻树族×数, doodad
/// 数, 唯一模型, 死态数)）。Forestwalk 含 4 死态实例（E-0281 D 后缀分支首批
/// 真图命中——2 个 ATtr<v>D.mdx 额外模型键=探针 S 形覆盖的 D 形补集）。
const MAPS: &[(&str, char, &str, usize, usize, usize, usize)] = &[
    ("(2)BootyBay.w3m", 'L', "LTlt", 1411, 600, 67, 0),
    ("(12)IceCrown.w3m", 'N', "WTst", 4480, 1486, 52, 0),
    ("(3)Forestwalk.w3m", 'A', "ATtr", 3448, 906, 33, 4),
];

fn corpus_ready() -> bool {
    Path::new(CORPUS).join("war3.mpq").exists()
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// war3.mpq 内图容器提取到临时盘（LoadSession 输入）。
fn map_file(name: &str, tag: &str) -> PathBuf {
    let src = Path::new(CORPUS).join("war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, name.as_bytes())
        .unwrap_or_else(|_| panic!("{name} 提取失败"));
    let safe = name.replace(['(', ')'], "_");
    let tmp = std::env::temp_dir().join(format!("threemaps_{tag}_{safe}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

fn chain_reader(chain: &mut EffectChain) -> impl FnMut(&str) -> io::Result<Vec<u8>> + '_ {
    move |p: &str| {
        chain
            .read_effective(p.as_bytes())
            .map(|h| h.bytes)
            .ok_or_else(|| io::Error::other(format!("档内 miss: {p}")))
    }
}

/// 三图 CPU 面：计数+S 泛化+全可绘制+零装载失败。
#[test]
fn three_maps_cpu_scene_counts_and_s_suffix() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    let db = UnitObjDb::load(&mut chain).expect("单位库装载");
    let families = DooFamilyBands::load(&mut chain).expect("族带装载");
    let destr = DestructableModelTable::from_band(families.destructable_band());
    let doodad = DoodadModelTable::from_band(families.doodad_band());
    let units = UnitModelTable::from_band(db.unitui_band().expect("UnitUI 带"));

    for &(name, _tileset, lw_id, lw_count, doodad_n, models, dead_n) in MAPS {
        let tmp = map_file(name, "cpu");
        let out =
            war3::game_session::LoadSession::new(&tmp, war3::game_session::LoadPolicy::default())
                .run();
        let _ = std::fs::remove_file(&tmp);
        let session = match out {
            war3::game_session::StartOutcome::Started(s) => s,
            other => panic!("{name} 应成功入会话，得 {other:?}"),
        };
        let mut entry = WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
        let prelude = entry.assemble_prelude(&db, &families);
        let placed = prelude.entities.placed;
        let scene = WorldScene::from_prelude(
            prelude,
            &destr,
            &doodad,
            &units,
            None,
            chain_reader(&mut chain),
        );
        let stats = scene.stats();
        let audit = scene.audit();
        eprintln!("{name}: placed={placed} stats={stats:?} audit={audit:?}");
        assert_eq!(stats.instances, placed, "{name} 实例=放置面全量");
        assert_eq!(
            stats.drawable, placed,
            "{name} 全实例可绘制（E-0281 三族驱动）"
        );
        assert_eq!(
            audit.model_load_failed, 0,
            "{name} 装载失败=0（探针 miss=0）"
        );
        assert_eq!(audit.doodad_domain, doodad_n, "{name} 装饰计数");
        assert_eq!(
            stats.models_loaded, models,
            "{name} 唯一模型数（探针+死态补集钉值）"
        );
        assert_eq!(audit.dead_state, dead_n, "{name} 死态计数");
        // 死态实例路径=D 后缀（E-0281 运行期死态分支真图直证）——由下方
        // S/D 分组断言覆盖（d_count>0 iff dead_n>0）。
        // 轻树族计数（destructable 域=轻树+S 形路径）。
        let lw = scene
            .instances()
            .iter()
            .filter(|i| i.obj_id == *lw_id.as_bytes())
            .count();
        assert_eq!(lw, lw_count, "{name} 轻树 {lw_id} 计数");
        // S 后缀跨族泛化：该族实例解析到的全部模型路径以 S.mdx 结尾。
        let lw_paths: Vec<&str> = scene
            .instances()
            .iter()
            .filter(|i| i.obj_id == *lw_id.as_bytes())
            .filter_map(|i| i.model.map(|m| scene.models()[m].path.as_str()))
            .collect();
        assert!(!lw_paths.is_empty(), "{name} {lw_id} 模型键在场");
        let d_count = lw_paths.iter().filter(|p| p.ends_with("D.mdx")).count();
        for p in &lw_paths {
            assert!(
                p.ends_with("S.mdx") || p.ends_with("D.mdx"),
                "{name} {lw_id} 路径应 S/D 形（lightweight 运行期）：{p}"
            );
        }
        assert!(
            (d_count > 0) == (dead_n > 0),
            "{name} D 形路径在场 iff 死态实例在场（d={d_count} dead={dead_n}）"
        );
    }
}

// ---------------------------------------------------------------------------
// GPU 面：三图 WARP 合帧（确定性+差分+MVP 位级+跨图互异）
// ---------------------------------------------------------------------------

fn warp_device() -> Option<(war3::render::wgpu::Device, war3::render::wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match war3::render::pollster::block_on(instance.request_adapter(
        &war3::render::wgpu::RequestAdapterOptions {
            power_preference: war3::render::wgpu::PowerPreference::None,
            force_fallback_adapter: true,
            compatible_surface: None,
            apply_limit_buckets: false,
        },
    )) {
        Ok(adapter) => {
            let info = adapter.get_info();
            assert_eq!(
                info.device_type,
                war3::render::wgpu::DeviceType::Cpu,
                "无头验收要求软件适配器，枚举到 {info:?}"
            );
            let (device, queue) = war3::render::pollster::block_on(
                adapter.request_device(&war3::render::wgpu::DeviceDescriptor::default()),
            )
            .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("skip-with-reason: WARP 适配器不可得（{e:?}）");
            None
        }
    }
}

const GPU_W: u32 = 256;
const GPU_H: u32 = 192;

fn gpu_read_frame(
    f3d: &mut war3::render::frame3d::Frame3d,
    device: &war3::render::wgpu::Device,
    queue: &war3::render::wgpu::Queue,
    view: &war3::render::wgpu::TextureView,
    frame: war3::render::frame3d::RenderFrame<'_>,
) -> Vec<u8> {
    let (mut encoder, _) = f3d
        .encode_frame(
            device,
            queue,
            view,
            frame,
            war3::render::wgpu::Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        )
        .unwrap_or_else(|e| panic!("组合帧编码：{e}"));
    let padded = (GPU_W * 4).next_multiple_of(256);
    let readback = device.create_buffer(&war3::render::wgpu::BufferDescriptor {
        label: Some("threemaps-readback"),
        size: padded as u64 * GPU_H as u64,
        usage: war3::render::wgpu::BufferUsages::COPY_DST
            | war3::render::wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        war3::render::wgpu::TexelCopyTextureInfo {
            texture: view.texture(),
            mip_level: 0,
            origin: war3::render::wgpu::Origin3d::ZERO,
            aspect: war3::render::wgpu::TextureAspect::All,
        },
        war3::render::wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: war3::render::wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: None,
            },
        },
        war3::render::wgpu::Extent3d {
            width: GPU_W,
            height: GPU_H,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    let slice = readback.slice(..);
    slice.map_async(war3::render::wgpu::MapMode::Read, |_| ());
    device
        .poll(war3::render::wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("WARP poll");
    let data = slice.get_mapped_range().expect("读回映射");
    let mut pixels = Vec::with_capacity((GPU_W * GPU_H * 4) as usize);
    for row in 0..GPU_H as usize {
        let start = row * padded as usize;
        pixels.extend_from_slice(&data[start..start + (GPU_W * 4) as usize]);
    }
    drop(data);
    readback.unmap();
    pixels
}

/// GPU 三图合帧：确定性+差分+MVP 位级+跨图互异。
#[test]
fn three_maps_gpu_frame_oracle() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let Some((device, queue)) = warp_device() else {
        return;
    };
    use war3::render::frame3d::{Frame3d, ModelSlot, RenderFrame, TerrainLayer, WorldModels};
    use war3::render::frameui::DrawList;
    use war3::render::world_scene::{build_world_models_gpu, WorldModelsGpu};

    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    let db = UnitObjDb::load(&mut chain).expect("单位库装载");
    let families = DooFamilyBands::load(&mut chain).expect("族带装载");
    let destr = DestructableModelTable::from_band(families.destructable_band());
    let doodad = DoodadModelTable::from_band(families.doodad_band());
    let units = UnitModelTable::from_band(db.unitui_band().expect("UnitUI 带"));

    let empty = DrawList {
        quads: vec![],
        textures: vec![],
        texture_flags: vec![],
        texture_modes: Vec::new(),
    };
    let empty_tex: Vec<war3::render::wgpu::Texture> = vec![];
    let mut f3d = Frame3d::new(
        &device,
        &queue,
        war3::render::wgpu::TextureFormat::Rgba8Unorm,
    );
    let mut frame_hashes: Vec<String> = Vec::new();

    for &(name, _, _, _, _, _, _) in MAPS {
        let tmp = map_file(name, "cpu");
        let out =
            war3::game_session::LoadSession::new(&tmp, war3::game_session::LoadPolicy::default())
                .run();
        let session = match out {
            war3::game_session::StartOutcome::Started(s) => s,
            other => panic!("{name} 应成功入会话，得 {other:?}"),
        };
        let mut entry = WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
        let prelude = entry.assemble_prelude(&db, &families);
        let terrain_z = {
            let mut map = war3::mapload::MapArchive::open(&tmp).ok();
            map.as_mut()
                .and_then(|m| m.read(b"war3map.w3e").ok())
                .and_then(|raw| {
                    war3::mapload::parse_w3e_terrain(&raw)
                        .ok()
                        .and_then(|parsed| {
                            war3::render::terrain::TerrainRenderData::from_w3e(&parsed, raw.len())
                                .ok()
                        })
                })
                .and_then(|data| TerrainZModel::from_terrain_data(&data))
        };
        let mut scene = WorldScene::from_prelude(
            prelude,
            &destr,
            &doodad,
            &units,
            terrain_z,
            chain_reader(&mut chain),
        );
        assert!(scene.stats().drawable > 0, "{name} 可绘制>0 前置");

        let mut gpu: WorldModelsGpu = build_world_models_gpu(
            &device,
            &queue,
            war3::render::wgpu::TextureFormat::Rgba8Unorm,
            &scene,
        )
        .unwrap_or_else(|| panic!("{name} 世界模型 GPU 面"));
        let subset_n = gpu.draws.len().min(8);

        // 世界矩阵位级 oracle（w11 口径三图扩展）：draws 前缀逐项==
        // 场景实例放置变换的 CPU 重建矩阵（refresh_draws 推送序=scene.draws 序）。
        for (d, (_, tr)) in gpu.draws[..subset_n].iter().zip(scene.draws()) {
            assert_eq!(d.world, tr.matrix(), "{name} 世界矩阵=放置重建位级");
        }
        // 显式探针相机（世界相机域值合成未证〔E-0254 未决①/R2′ 基 A〕不猜）。
        let first = scene.draws().next().expect("可绘制实例非空");
        let [fx, fy, fz] = first.1.translation;
        let probe_cam = war3::render::model3d::SceneCamera {
            eye: [fx, fy - 1000.0, fz + 400.0],
            at: [fx, fy, fz],
            fov: 0.54,
            near: 1.0,
            far: 35000.0,
        };
        let probe_vp = war3::render::model3d::Model3dRenderer::view_proj_of(&probe_cam);

        // 帧目标。
        let tex = device.create_texture(&war3::render::wgpu::TextureDescriptor {
            label: Some("threemaps-target"),
            size: war3::render::wgpu::Extent3d {
                width: GPU_W,
                height: GPU_H,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: war3::render::wgpu::TextureDimension::D2,
            format: war3::render::wgpu::TextureFormat::Rgba8Unorm,
            usage: war3::render::wgpu::TextureUsages::RENDER_ATTACHMENT
                | war3::render::wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = tex.create_view(&war3::render::wgpu::TextureViewDescriptor::default());

        let mut run = |gpu: &mut WorldModelsGpu, with_world: bool, effect| -> Vec<u8> {
            let mut draws = if with_world {
                gpu.draws[..subset_n].to_vec()
            } else {
                Vec::new()
            };
            draws.extend(effect);
            gpu_read_frame(
                &mut f3d,
                &device,
                &queue,
                &view,
                RenderFrame {
                    terrain: TerrainLayer::None,
                    model: ModelSlot::Absent,
                    world_models: (!draws.is_empty()).then(|| WorldModels {
                        renderers: &mut gpu.renderers[..],
                        draws: &draws[..],
                        view_proj: probe_vp,
                        anim_ms: Some(0.0),
                        particles: None,
                    }),
                    model_anim_ms: None,
                    hud: &empty,
                    hud_textures: &empty_tex,
                    camera: None,
                    splats: None,
                },
            )
        };
        let a1 = run(&mut gpu, true, None);
        let a2 = run(&mut gpu, true, None);
        assert_eq!(
            common::sha256(&a1),
            common::sha256(&a2),
            "{name} 双跑同哈希"
        );
        let b = run(&mut gpu, false, None);
        assert_ne!(
            common::sha256(&a1),
            common::sha256(&b),
            "{name} 有/无世界层差分非零"
        );
        let h = hex(&common::sha256(&a1));
        eprintln!("{name} frame sha256={h}");
        frame_hashes.push(h);
        if name == MAPS[0].0 {
            use war3::world_entities::EntityId;
            use war3::world_state::{ScriptUnitFace, ScriptUnitsFace};

            let entity = EntityId::new(u32::MAX);
            let initial_renderers = gpu.renderers.len();
            let initial_draws = gpu.draws.len();
            let mut units = ScriptUnitsFace {
                units: vec![ScriptUnitFace {
                    entity,
                    handle: 0,
                    obj_id: *b"hfoo",
                    owner: 0,
                    team_color: None,
                    x: fx,
                    y: fy,
                    face: 0.0,
                }]
                .into_boxed_slice(),
                ledger: 1,
            };
            scene.update_script_units(&units, chain_reader(&mut chain));
            let instance = scene.instance_of(entity).expect("appended unit");
            let model = scene
                .drawable_model_at(instance)
                .expect("loaded unit model");
            assert!(gpu.renderer_of_model(model).is_none());

            gpu.sync_models(&device, &queue, &scene);
            gpu.refresh_draws(&scene);
            let renderer = gpu.renderer_of_model(model).expect("new GPU model");
            assert_eq!(renderer, initial_renderers);
            assert_eq!(gpu.draws.len(), initial_draws + 1);
            assert_eq!(gpu.draws.last().unwrap().renderer, renderer);

            units.units[0].team_color = Some(9);
            scene.update_script_units(&units, chain_reader(&mut chain));
            let recolored = scene.drawable_model_at(instance).expect("recolored model");
            assert_ne!(model, recolored);
            gpu.sync_models(&device, &queue, &scene);
            gpu.refresh_draws(&scene);
            assert_eq!(gpu.renderer_of_model(model), Some(renderer));
            assert_eq!(gpu.renderer_of_model(recolored), Some(renderer + 1));
            assert_eq!(gpu.draws.last().unwrap().renderer, renderer + 1);
            gpu.sync_models(&device, &queue, &scene);
            assert_eq!(gpu.renderers.len(), initial_renderers + 2);

            use war3::render::world_scene::InstanceDomain;
            use war3::world_runtime::fx_env::effect::{EffectDestroyAction, EffectManager};
            let mut effects = EffectManager::new();
            let path = r"Units\Human\HeroArchMage\HeroArchMage.mdl";
            let handle = effects.add_special_effect(Some(path), fx, fy, 0.0);
            effects.add_special_effect(None, fx, fy, 0.0);
            effects.add_special_effect_target(Some(path), 17, true, "origin");
            let start_ms = 100;
            scene.sync_ground_effects(Some(&effects), start_ms, chain_reader(&mut chain));
            let active: Vec<_> = scene
                .instances()
                .iter()
                .enumerate()
                .filter(|(_, inst)| inst.domain == InstanceDomain::GroundEffect && inst.visible)
                .collect();
            assert_eq!(active.len(), 1);
            let (effect_slot, effect) = active[0];
            let effect_model = scene
                .drawable_model_at(effect_slot)
                .expect("loaded real effect");
            assert_eq!(effect.transform.unwrap().translation[..2], [fx, fy]);
            assert!(scene.models()[effect_model].path.ends_with(".mdx"));
            gpu.sync_models(&device, &queue, &scene);
            gpu.refresh_draws(&scene);
            let draw = *gpu.draws.last().unwrap();
            assert_eq!(Some(draw.renderer), gpu.renderer_of_model(effect_model));
            let effect_pixels = run(&mut gpu, false, Some(draw));
            assert_ne!(effect_pixels, b, "point effect reaches the GPU");

            assert!(matches!(
                effects.destroy_effect(handle, 5.0),
                EffectDestroyAction::TimedEffectDeath { .. }
            ));
            scene.sync_ground_effects(Some(&effects), 200, chain_reader(&mut chain));
            scene.sync_ground_effects(Some(&effects), 5199, chain_reader(&mut chain));
            assert!(scene.drawable_model_at(effect_slot).is_some());
            scene.sync_ground_effects(Some(&effects), 5200, chain_reader(&mut chain));
            gpu.refresh_draws(&scene);
            assert!(scene.drawable_model_at(effect_slot).is_none());
            assert!(gpu
                .draws
                .iter()
                .all(|draw| draw.renderer != gpu.renderer_of_model(effect_model).unwrap()));

            let another = effects.add_special_effect(Some(path), fx, fy, 0.0);
            scene.sync_ground_effects(Some(&effects), 5200, chain_reader(&mut chain));
            assert!(
                scene.drawable_model_at(effect_slot).is_some(),
                "expired slot is reused"
            );
            effects.records.get_mut(&another).unwrap().domain.state_14 = 1 << 31;
            assert_eq!(
                effects.destroy_effect(another, 5.0),
                EffectDestroyAction::ImmediateDestroy
            );
            scene.sync_ground_effects(Some(&effects), 5200, chain_reader(&mut chain));
            assert!(scene.drawable_model_at(effect_slot).is_none());
        }
        drop(tex);
        let _ = std::fs::remove_file(map_file_leftover(name));
    }

    // 跨图互异（三 tileset 帧各不相同）。
    let hs = frame_hashes.clone();
    assert_eq!(hs.len(), 3);
    assert_ne!(hs[0], hs[1], "跨图帧互异 0-1");
    assert_ne!(hs[0], hs[2], "跨图帧互异 0-2");
    assert_ne!(hs[1], hs[2], "跨图帧互异 1-2");
}

/// map_file 的临时盘名（清理面）。
fn map_file_leftover(name: &str) -> PathBuf {
    let safe = name.replace(['(', ')'], "_");
    std::env::temp_dir().join(format!("threemaps_{safe}.w3m"))
}
