//! 屏 1 装载屏（`CLoading`）地图元数据、视觉资产装配、进度条推进与 WARP 离屏像素差分验收
//! （LOADING-SCREEN-W 2026-12-14，菜单台账 R242；纯消费既有证据，零 REA job）。
//!
//! 证据契约：
//! - E-0165 增补（MENU-E0165-EV 事实①③）＋B2／E-0177 极性勘正：`+0x1e4` 门式、
//!   双分支显隐（`LoadingCustomPanel` vs `LoadingMeleePanel`）、自定义路径极性。
//! - E-0238 事实①②③⑦＋增补（MENU-EV3 §L5/L6）：三段文本预算、时间片累加与补间、
//!   满标度＝`LoadBar.mdx` 首序列时长（`26800 - 3333 = 23467` ms）。
//! - E-0287 增补二 事实⑫／blight-ev6 G4.c：`+0x1e4` 旗写站与近战皮肤键。
//! - E-0304 增补六 事实㊳：UI 正交投影 `[0, 0.8] × [0, 0.6]`。

#![cfg(feature = "render")]
#![allow(dead_code)]

use std::path::Path;

use war3::glue::loadingpump::budget_from_texts;
use war3::loader::installroot::open_install_root_default;
use war3::loadsrc::progress::{SLICE_005, SLICE_MAP, SLICE_START, SLICE_STEP};
use war3::mapload::wts::WtsTable;
use war3::mapload::MapArchive;
use war3::menuflow::loading_visual::{
    LoadingMapMeta, LoadingSpriteAsset, LoadingVisualState, DEFAULT_LOADING_BAR_MODEL,
    DEFAULT_MELEE_LOADING_BG, LOADING_BAR_OFFSET_Y_UI,
};
use war3::mpq::chain::ArchiveChain;
use war3::render::{
    ndc_z_unit_range, ortho_e0233, pollster, wgpu, Model3dRenderer, SceneCamera, CLEAR_COLOR,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const DOTA_REL: &str = r"Maps\DotA v6.83d.w3x";

fn corpus_ready() -> bool {
    let root = Path::new(CORPUS);
    root.join("War3.mpq").is_file() && root.join(DOTA_REL).is_file()
}

fn open_chain() -> (std::path::PathBuf, ArchiveChain) {
    let root = std::fs::canonicalize(Path::new(CORPUS)).expect("canonicalize corpus");
    let mut gamedir = root.to_string_lossy().into_owned();
    if !gamedir.ends_with('\\') {
        gamedir.push('\\');
    }
    let mut chain = ArchiveChain::new();
    let _opened = open_install_root_default(&gamedir, &mut chain).expect("open install root");
    (root, chain)
}

fn skin_lookup(key: &str) -> Option<String> {
    match key {
        "LoadingMeleeBackground" => Some(DEFAULT_MELEE_LOADING_BG.to_string()),
        "LoadingProgressBar" => Some(DEFAULT_LOADING_BAR_MODEL.to_string()),
        _ => None,
    }
}

/// T1：DotA 真图 `.w3i`/`.wts` 解析 → `+0x1e4` 自定义门成立＋预算算式（E-0165 增补事实③＋E-0238⑦）。
#[test]
fn t1_dota_w3i_meta_custom_gate_and_budget() {
    if !corpus_ready() {
        println!("SKIP_ENV t1_dota_w3i_meta: corpus or DotA map missing");
        return;
    }
    let mut arch = MapArchive::open(&Path::new(CORPUS).join(DOTA_REL)).expect("open DotA map");
    let w3i = arch.read(b"war3map.w3i").expect("read war3map.w3i");
    let wts = arch.read(b"war3map.wts").ok().map(|b| WtsTable::parse(&b));
    let meta = LoadingMapMeta::from_w3i_and_wts(&w3i, wts.as_ref()).expect("parse w3i meta");

    assert_eq!(
        meta.screen_index, -1,
        "DotA w3i +0x448 == -1（自定义路径支）"
    );
    assert_eq!(
        meta.custom_screen_path, "LoadingScreen.mdx",
        "DotA w3i +0x44c == LoadingScreen.mdx"
    );
    assert!(
        meta.custom_screen_present,
        "E-0165 增补事实③：+0x44c 非空 ⇒ +0x1e4 == 1"
    );
    let expected_budget = budget_from_texts(&[&meta.title, &meta.subtitle, &meta.text]);
    assert!(
        (meta.budget_secs - expected_budget).abs() < 1e-6,
        "E-0238⑦ 三段文本预算算式一致"
    );
}

/// T2：DotA 真图 `LoadingVisualState::assemble` → 4 张 TGA 实解码＋`LoadBar.mdx` 5 张 BLP＋满标度 23467ms。
#[test]
fn t2_loading_visual_assemble_dota_tga_and_loadbar_blp() {
    if !corpus_ready() {
        println!("SKIP_ENV t2_dota_assemble: corpus or DotA map missing");
        return;
    }
    let (root, mut chain) = open_chain();
    let vis = LoadingVisualState::assemble(Some(DOTA_REL), &mut chain, &root, &skin_lookup, 1);

    assert!(vis.meta.custom_screen_present);
    let bg = vis.background.as_ref().expect("LoadingScreen.mdx 已装载");
    assert_eq!(bg.source_path, "LoadingScreen.mdx");
    assert_eq!(bg.textures.len(), 4, "DotA LoadingScreen 4 象限 TGA");
    for (i, tex) in bg.textures.iter().enumerate() {
        assert!(
            tex.width >= 256 && tex.height >= 256,
            "DotA TGA[{i}] 须真实解码（实得 {}x{}，非 1x1 失败垫）",
            tex.width,
            tex.height
        );
    }

    let bar = vis.bar.as_ref().expect("LoadBar.mdx 已装载");
    assert!(
        bar.source_path.to_ascii_lowercase().contains("loadbar.mdx"),
        "LoadingBar 模型路径={}",
        bar.source_path
    );
    assert!(
        (bar.seq0_duration_ms - 23467.0).abs() < 1e-3,
        "LoadBar.mdx Birth [3333..26800] 满标度=23467ms（实得 {}）",
        bar.seq0_duration_ms
    );
    assert_eq!(bar.textures.len(), 5, "LoadBar.mdx 5 张 BLP 贴图");
    for (i, tex) in bar.textures.iter().enumerate() {
        assert!(
            tex.width > 1 && tex.height > 1,
            "LoadBar BLP[{i}] 须真实解码（实得 {}x{}）",
            tex.width,
            tex.height
        );
    }
}

/// T3：无地图输入（近战路 `+0x1e4 == 0`）→ 皮肤近战背景＋`LoadBar.mdx`＋空预算 3.0s。
#[test]
fn t3_loading_visual_assemble_melee_default() {
    if !corpus_ready() {
        println!("SKIP_ENV t3_melee_default: corpus missing");
        return;
    }
    let (root, mut chain) = open_chain();
    let vis = LoadingVisualState::assemble(None, &mut chain, &root, &skin_lookup, 1);

    assert!(!vis.meta.custom_screen_present);
    assert!((vis.meta.budget_secs - 3.0).abs() < 1e-6);
    let bg = vis.background.as_ref().expect("近战/通用装载背景已装载");
    assert!(
        bg.textures.iter().all(|t| t.width > 1 && t.height > 1),
        "近战装载背景 BLP 全实解码"
    );
    assert!(vis.bar.is_some());
}

/// T4：E-0238 10 阶段时间片推进 → 单调递增 → `snap_full` 精确落满标度 23467ms。
#[test]
fn t4_loading_progress_e0238_slices_and_snap_full() {
    if !corpus_ready() {
        println!("SKIP_ENV t4_loading_progress: corpus or DotA map missing");
        return;
    }
    let (root, mut chain) = open_chain();
    let mut vis = LoadingVisualState::assemble(Some(DOTA_REL), &mut chain, &root, &skin_lookup, 1);

    let mut prev_ms = 0i64;
    let slices = [
        SLICE_START,
        SLICE_MAP,
        SLICE_STEP,
        SLICE_STEP,
        SLICE_005,
        SLICE_STEP,
        SLICE_005,
        SLICE_005,
        SLICE_STEP,
        SLICE_STEP,
    ];
    for s in slices {
        vis.pump_slice(s);
        let cur_ms = vis.step_bar_frame_ms();
        assert!(
            cur_ms >= prev_ms,
            "E-0238 补间单调非减：prev={prev_ms} cur={cur_ms} slice={s}"
        );
        prev_ms = cur_ms;
    }
    assert!(prev_ms > 0, "喂片后进度条已显著前进（{prev_ms}ms）");

    vis.snap_full();
    assert_eq!(vis.bar_frame_ms, 23467, "snap_full 精确落满标度 23467ms");
}

fn render_loading_frame_warp(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    bg: &LoadingSpriteAsset,
    bar: &LoadingSpriteAsset,
    bar_frame_ms: i64,
    w: u32,
    h: u32,
) -> Vec<u8> {
    let fmt = wgpu::TextureFormat::Rgba8Unorm;
    let color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("loading-test-color"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: fmt,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth_bg = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("loading-test-depth-bg"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let depth_bar = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("loading-test-depth-bar"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let placeholder = SceneCamera {
        eye: [0.0, 0.0, 499.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.54,
        near: 1.0,
        far: 500.0,
    };

    let mut bg_r = Model3dRenderer::with_menu_skeleton(
        device,
        queue,
        fmt,
        &bg.mesh,
        &placeholder,
        &bg.textures,
        bg.skeleton.clone(),
        bg.vertex_nodes.clone(),
    );
    let ortho_bg = ndc_z_unit_range(&ortho_e0233(0.0, 0.8, 0.0, 0.6, 500.0, -500.0));
    bg_r.set_view_proj(&ortho_bg, 1.0, 2.0);
    bg_r.render_animated_in_sequence(0, &[]);

    let mut bar_r = Model3dRenderer::with_menu_skeleton(
        device,
        queue,
        fmt,
        &bar.mesh,
        &placeholder,
        &bar.textures,
        bar.skeleton.clone(),
        bar.vertex_nodes.clone(),
    );
    let ortho_bar = ndc_z_unit_range(&ortho_e0233(
        0.0,
        0.8,
        -LOADING_BAR_OFFSET_Y_UI,
        0.6 - LOADING_BAR_OFFSET_Y_UI,
        500.0,
        -500.0,
    ));
    bar_r.set_view_proj(&ortho_bar, 1.0, 2.0);
    bar_r.render_animated_in_sequence(bar_frame_ms, &[]);

    let cview = color.create_view(&wgpu::TextureViewDescriptor::default());
    let dv_bg = depth_bg.create_view(&wgpu::TextureViewDescriptor::default());
    let dv_bar = depth_bar.create_view(&wgpu::TextureViewDescriptor::default());

    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("loading-test-enc"),
    });
    {
        let _pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &cview,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(CLEAR_COLOR),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }
    bg_r.render(&mut enc, &cview, &dv_bg);
    bar_r.render(&mut enc, &cview, &dv_bar);

    let unpadded = w * 4;
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let padded = unpadded.div_ceil(align) * align;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("loading-test-rb"),
        size: u64::from(padded * h),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    enc.copy_texture_to_buffer(
        color.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([enc.finish()]);
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::Wait {
        submission_index: None,
        timeout: None,
    });
    let mapped = slice.get_mapped_range().expect("map readback buffer");
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for row in 0..h as usize {
        let start = row * padded as usize;
        out.extend_from_slice(&mapped[start..start + unpadded as usize]);
    }
    drop(mapped);
    readback.unmap();
    out
}

/// T5：WARP 离屏实绘机械验证——DotA `LoadingScreen.mdx` 非黑铺满＋`LoadBar.mdx` 0%/50%/100% 进度条增长像素差分。
#[test]
fn t5_warp_offscreen_loading_background_and_bar_progress_pixels() {
    if !corpus_ready() {
        println!("SKIP_ENV t5_warp_loading_pixels: corpus or DotA map missing");
        return;
    }
    let instance = war3::render::headless_instance();
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) else {
        println!("SKIP_ENV t5_warp_loading_pixels: no WARP adapter");
        return;
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("loading-test-dev"),
        required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::default(),
        experimental_features: wgpu::ExperimentalFeatures::disabled(),
        memory_hints: wgpu::MemoryHints::default(),
        trace: wgpu::Trace::Off,
    }))
    .expect("request WARP device");

    let (root, mut chain) = open_chain();
    let vis = LoadingVisualState::assemble(Some(DOTA_REL), &mut chain, &root, &skin_lookup, 1);
    let bg = vis.background.as_ref().unwrap();
    let bar = vis.bar.as_ref().unwrap();

    let (w, h) = (320u32, 240u32);
    let px0 = render_loading_frame_warp(&device, &queue, bg, bar, 0, w, h);
    let px50 = render_loading_frame_warp(&device, &queue, bg, bar, 11733, w, h);
    let px100 = render_loading_frame_warp(&device, &queue, bg, bar, 23467, w, h);

    let non_black = px0
        .chunks_exact(4)
        .filter(|c| c[0] > 8 || c[1] > 8 || c[2] > 8)
        .count();
    let total = (w * h) as usize;
    assert!(
        non_black * 2 > total,
        "DotA 装载背景必须实绘非黑画面（非黑={non_black}/{total}）"
    );

    let diff = |a: &[u8], b: &[u8]| -> usize {
        a.chunks_exact(4)
            .zip(b.chunks_exact(4))
            .filter(|(x, y)| x != y)
            .count()
    };
    let d_0_50 = diff(&px0, &px50);
    let d_50_100 = diff(&px50, &px100);
    let d_0_100 = diff(&px0, &px100);
    assert!(d_0_50 > 50, "0%→50% 进度条像素须显著增长（diff={d_0_50}）");
    assert!(
        d_50_100 > 50,
        "50%→100% 进度条像素须显著增长（diff={d_50_100}）"
    );
    assert!(
        d_0_100 > d_0_50,
        "0%→100% 进度条变化面积须大于 0%→50%（d0_100={d_0_100} vs d0_50={d_0_50}）"
    );
}
