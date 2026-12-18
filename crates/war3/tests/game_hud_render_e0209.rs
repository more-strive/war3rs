//! HUD 首帧离屏渲染（E-0209×E-0193 增补×E-0183①×E-0216 消费·纯消费刀）。
//!
//! 链路：DotA 真档会话（LoadSession 放宽政策）→ `game_hud::HudRuntime::bind`
//! → `first_frame`（ctor 直证双帧发射；CinematicPanel 14 quads；裸名纹理经
//! war3skins.txt 解析域重映射为真实路径）→ 链首中读 BLP → mip0 解码
//! （`assetflow::decode_blp_bytes`）→ WARP 离屏渲染
//! （`FramePipeline::render_list_to_rgba8` 与 `GpuUiRenderer::render_list_to_view`
//! 双路径，render_direct_e0216 先例）→ 像素读回。
//!
//! 验收（等价承诺）：
//! 1. **双路径逐位恒等**：离屏参照 == 直绘读回（E-0216④/E-0135 口径）。
//! 2. **双 run 确定性**：直绘两次读回逐位全等（WARP 确定性面）。
//! 3. **非空覆盖**：alpha>0 像素数>0 且探针行输出 coverage/sha256（像素级
//!    钉值待适配器在场窗口回填——本刀落码时 WARP 不可得，真路径未执行，
//!    不伪造钉值；800×600=E-0005 缺省分辨率）。
//! 4. 语料/WARP 不可得时显式 skip-with-reason（不静默绿）。

mod common;

use common::sha256;
use std::path::Path;
use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
use war3::render::pollster;
use war3::render::wgpu;
use war3::render::{upload_rgba8_mips, FramePipeline, GpuUiRenderer, MAX_QUADS_PER_BATCH};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);

// 像素级覆盖钉值**待回填**：本刀落码时本机 WARP 适配器不可得（SKIP_ENV
// 口径同 render_direct_e0216），真路径未执行——不伪造钉值；适配器在场
// 窗口跑真路径后从 HUD-FIRST-FRAME-RENDER 探针行取 coverage/sha256 回填
// 精确断言（落码待验口径）。当前断言=确定性/恒等/非空三结构面。

/// WARP 适配器（render_direct_e0216 同形；不可得=None→skip）。
fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) {
        Ok(adapter) => {
            let info = adapter.get_info();
            assert_eq!(
                info.device_type,
                wgpu::DeviceType::Cpu,
                "无头验收要求软件适配器（ADR-0002 §3），枚举到 {info:?}"
            );
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            // SKIP_ENV 前缀=可 grep 标记（libtest 捕获输出绿跑不可见；验收须
            // --nocapture/日志 grep 区分真跑与空转绿——383f4506 教训）。
            eprintln!("SKIP_ENV: game_hud_render WARP 测试空转绿——适配器不可得（{e:?}）");
            None
        }
    }
}

/// 目标纹理（RENDER_ATTACHMENT|COPY_SRC；render_direct_e0216 同形）。
fn make_target(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    w: u32,
    h: u32,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("hud-first-frame-target"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

/// 目标 read back（4B/像素行主序；去 256B 行填充）。
fn read_target(device: &wgpu::Device, queue: &wgpu::Queue, tex: &wgpu::Texture) -> Vec<u8> {
    let w = tex.size().width;
    let h = tex.size().height;
    let bytes_per_row = w * 4;
    let padded = bytes_per_row.next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("hud-readback"),
        size: (padded as u64) * h as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("hud-readback-enc"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("poll");
    let data = slice.get_mapped_range().expect("map");
    let mut out = Vec::with_capacity((bytes_per_row * h) as usize);
    for row in 0..h as usize {
        let start = row * padded as usize;
        out.extend_from_slice(&data[start..start + bytes_per_row as usize]);
    }
    drop(data);
    readback.unmap();
    out
}

const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.0,
};

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// HUD 首帧离屏渲染：双路径恒等+双 run 确定性+覆盖钉值。
#[test]
fn hud_first_frame_offscreen_render() {
    if !Path::new(DOTA).exists() {
        eprintln!("SKIP_ENV 缺基准语料 DotA v6.83d.w3x：{DOTA}");
        return;
    }
    let Some((device, queue)) = warp_device() else {
        return;
    };
    // 会话+绑定+首帧（DotA 放宽政策：war3map.w3i 最小门）。
    let session = match LoadSession::new(
        Path::new(DOTA),
        LoadPolicy {
            base_files: &["war3map.w3i"],
        },
    )
    .run()
    {
        StartOutcome::Started(s) => s,
        other => panic!("DotA 会话链应 Started：{other:?}"),
    };
    let mut rt = HudRuntime::bind(&session, HudAssetContext::new(INSTALL)).expect("HUD 绑定");
    // ctor 期初始隐藏（2026-12-12 WORLD-BLANK 定因窗）：CinematicPanel 建完即
    // vt+0xd0 隐藏 ⇒ 首帧零 quad；显式显示输入后驱动面板发射结构（像素面验收
    // 的被测发射=显式显示态；产品路径零调用点）。
    let (base_list, base_stats) = rt.first_frame();
    let reads_after_first = rt.texture_verify_reads();
    assert!(reads_after_first > 0, "首次首帧应执行纹理在场核验");
    assert_eq!(base_stats.ctor_hidden, vec!["CinematicPanel"]);
    assert_eq!(
        base_stats.quads, 12,
        "首帧 quad（CAM-CONSOLE 控制台基线 12；CinematicPanel ctor 隐藏）"
    );
    assert_eq!(base_list.textures.len(), 7, "首帧纹理表=控制台 7 键");
    rt.apply_cinematic_visibility(true);
    let (list, stats) = rt.first_frame();
    // 显式显示后 CinematicPanel 4 键新入纹理表（7→11，CAM-CONSOLE 键列）＝
    // 缓存外新键的首次在场核验（按键记缓存·first_frame 逐键 miss 则 probe）；
    // 旧 7 键全命中缓存零重复读档。d06f1a104 原全等断言误设「两次首帧键集
    // 相同」＝自落库起即红（核验路径与键集产出链 d06f1a104..HEAD 零改动＝
    // 行为恒等，2/2 为断言加入前读数；2026-12-19 TESTVEC-SYNC-W 基线同步）。
    let reads_after_shown = rt.texture_verify_reads();
    assert!(
        reads_after_shown > reads_after_first,
        "显式显示应引入面板 4 新键的首次在场核验"
    );
    let (_, stats_repeat) = rt.first_frame();
    assert_eq!(
        rt.texture_verify_reads(),
        reads_after_shown,
        "同键集重复首帧应复用纹理在场核验缓存（不再读档）"
    );
    assert_eq!(stats_repeat.quads, stats.quads, "重复首帧 quads 恒等");
    assert_eq!(
        stats.emission,
        vec![
            "ConsoleUI",
            "ResourceBarFrame",
            "UpperButtonBarFrame",
            "CinematicPanel"
        ]
    );
    assert_eq!(
        stats.quads, 30,
        "控制台 12+CinematicPanel 18 quads（E-0223 2026-12-01 CornerSize 勘误；显式显示态；CAM-CONSOLE 勘正）"
    );
    assert!(
        stats.missing_textures.is_empty(),
        "缺失：{:?}",
        stats.missing_textures
    );
    assert_eq!(stats.skins_resolved.len(), 11, "控制台 7 键+面板 4 键");
    assert_eq!(list.textures.len(), 11, "解析重映射后 11 真实路径");
    // 逐纹理链首中读取+解码上传。
    let mut textures = Vec::new();
    for path in &list.textures {
        let raw = rt
            .read_texture_bytes(path)
            .unwrap_or_else(|e| panic!("读 {path} 失败：{e}"));
        let surface = war3::assetflow::decode_blp_bytes(&raw, 0).expect("BLP mip0 解码");
        let payload = war3::render::rgba8_payload(&surface.pixels, 0).expect("上传载荷");
        textures.push(upload_rgba8_mips(
            &device,
            &queue,
            surface.width,
            surface.height,
            &[(0, payload)],
        ));
    }
    // 离屏参照。
    let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let offscreen = pipeline
        .render_list_to_rgba8(&device, &queue, &list, &textures, 800, 600)
        .expect("offscreen");
    // 直绘 ×2（双 run 确定性+恒等）。
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let mut render_direct = || {
        let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 800, 600);
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("hud-direct-enc"),
        });
        renderer
            .render_list_to_view(
                &device,
                &queue,
                &mut encoder,
                &view,
                &list,
                &textures,
                Some(CLEAR),
                MAX_QUADS_PER_BATCH,
            )
            .expect("direct");
        queue.submit(Some(encoder.finish()));
        read_target(&device, &queue, &target)
    };
    let a = render_direct();
    let b = render_direct();
    assert_eq!(a, b, "直绘双 run 逐位全等（WARP 确定性）");
    assert_eq!(
        a, offscreen,
        "显式显示态双路径逐位全等（30 quads＝控制台 12+面板 18）"
    );
    // 非空覆盖（结构面）：30 quads 真纹理至少点亮像素；精确钉值待回填。
    let coverage = a.chunks(4).filter(|px| px[3] > 0).count();
    assert!(coverage > 0, "首帧应有点亮像素（30 quads×11 纹理）");
    println!(
        "HUD-FIRST-FRAME-RENDER coverage={} sha256={}",
        coverage,
        hex(&sha256(&a))
    );
}

/// Ending 解锁态离屏渲染（刀C 续·纯消费）：Ending 快照（输入构造同
/// game_hud_e0209 ending 测注记——三步原子不可驻留）→ 21 quads（14+背板
/// 7）→ 双路径恒等+双 run 确定性；变体高度（QuitOnly 0.192→0.112）=像素
/// 覆盖差面（结构断言：矮框覆盖严格变小，不造像素级钉值——视觉面禁用，
/// E-0135 WARP 确定性纪律）。
#[test]
fn ending_unlocked_offscreen_render() {
    use war3::game_session::HudSnapshot;
    use war3::glue::ingame::screen::NO_SCREEN;
    use war3::glue::ingame::Phase;

    if !Path::new(DOTA).exists() {
        eprintln!("SKIP_ENV 缺基准语料 DotA v6.83d.w3x：{DOTA}");
        return;
    }
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let session = match LoadSession::new(
        Path::new(DOTA),
        LoadPolicy {
            base_files: &["war3map.w3i"],
        },
    )
    .run()
    {
        StartOutcome::Started(s) => s,
        other => panic!("DotA 会话链应 Started：{other:?}"),
    };
    let mut rt = HudRuntime::bind(&session, HudAssetContext::new(INSTALL)).expect("HUD 绑定");

    let snap = HudSnapshot {
        phase: Phase::Ending,
        screen_enum: NO_SCREEN,
        ..session.hud_snapshot()
    };
    rt.apply_snapshot(&snap);
    let (list, stats) = rt.first_frame();
    assert_eq!(
        stats.emission.last(),
        Some(&"GameResultDialog"),
        "Ending 动态发射成员在列"
    );
    assert_eq!(
        stats.quads, 21,
        "解锁钉值：控制台基线 12+GameResultBackdrop 9（E-0223 2026-12-01 CornerSize 勘误；2026-12-12 ctor 隐藏＋CAM-CONSOLE 勘正）"
    );
    assert_eq!(
        list.textures.len(),
        9,
        "Ending 纹理表=控制台 7 键+GameResultBackdrop 两皮肤键（CAM-CONSOLE 勘正）"
    );
    assert!(stats.missing_textures.is_empty());

    // 逐纹理上传（与首帧测同链）。
    let mut textures = Vec::new();
    for path in &list.textures {
        let raw = rt
            .read_texture_bytes(path)
            .unwrap_or_else(|e| panic!("读 {path} 失败：{e}"));
        let surface = war3::assetflow::decode_blp_bytes(&raw, 0).expect("BLP mip0 解码");
        let payload = war3::render::rgba8_payload(&surface.pixels, 0).expect("上传载荷");
        textures.push(upload_rgba8_mips(
            &device,
            &queue,
            surface.width,
            surface.height,
            &[(0, payload)],
        ));
    }

    let coverage_of = |list: &war3::render::DrawList| -> usize {
        let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
        let offscreen = pipeline
            .render_list_to_rgba8(&device, &queue, list, &textures, 800, 600)
            .expect("offscreen");
        let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
        let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 800, 600);
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("hud-ending-enc"),
        });
        renderer
            .render_list_to_view(
                &device,
                &queue,
                &mut encoder,
                &view,
                list,
                &textures,
                Some(CLEAR),
                MAX_QUADS_PER_BATCH,
            )
            .expect("direct");
        queue.submit(Some(encoder.finish()));
        let direct = read_target(&device, &queue, &target);
        assert_eq!(direct, offscreen, "Ending 双路径逐位全等（9 quads）");
        direct.chunks(4).filter(|px| px[3] > 0).count()
    };

    // FDF 声明高 0.192（未施加变体）：双路径恒等（闭包内断言）+确定性（二次）。
    let cov_fdf = coverage_of(&list);
    let cov_fdf2 = coverage_of(&list);
    assert_eq!(cov_fdf, cov_fdf2, "双 run 覆盖确定");
    assert!(cov_fdf > 0);

    // 变体 3=QuitOnly（高度 0.192→0.112）：矮框覆盖严格变小（高度差=唯一
    // 差面，像素级为结构断言非钉值）。
    rt.apply_result_variant(3).expect("变体 3");
    let (v3_list, v3_stats) = rt.first_frame();
    assert_eq!(v3_stats.quads, 21);
    let cov_v3 = coverage_of(&v3_list);
    assert!(
        cov_v3 < cov_fdf,
        "QuitOnly 矮框覆盖 {cov_v3} 应小于 FDF 高覆盖 {cov_fdf}"
    );
    println!(
        "HUD-ENDING-RENDER coverage-fdf={cov_fdf} coverage-quit-only={cov_v3} quads={} textures={}",
        v3_stats.quads,
        list.textures.len()
    );
}
