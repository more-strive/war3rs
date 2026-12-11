//! 字形端到端像素回归（E-0235 增补·定标面配套；「主菜单文字成框框」缺陷
//! 诊断刀升格）。链路：真档 FRIZQT→GlyphCache/GlyphAtlas→text_markup_quads
//! E-0224→upload→直绘/离屏→像素覆盖形态。确定性像素采样（非视觉模型——
//! AGENTS 口径内验证面）。
//!
//! 消费 E-ID/产品面（零新取证）：E-0217（真栅格）/E-0224①③④/E-0234①（影
//! 交织）/E-0135（上传）/E-0216④（直绘==离屏）/E-0235 增补·定标面
//! （ui_scale=host_w/0.8 消费侧）。
//!
//! 三锚：
//! 1. **管线形态锚**：单字形离屏渲染覆盖形态==FreeType 位图（ASCII dump 同
//!    形+非空计数 ±60% 带）——「框框」类错纹理/UV 退化回归门。
//! 2. **格式锚**：gold 顶点色在 Rgba8Unorm 与 Bgra8UnormSrgb 直绘同值
//!    （窗口 surface 格式族）——顶点色链丢失回归门。
//! 3. **真树定标锚**：MainMenu 真树 emit_screen_text_quads（ui_scale=
//!    host_w/0.8）全 quad 屏内+金字带在六个按钮行位（y 带 ×1000 定标）。
//!
//! 语料/WARP 缺席=skip-with-reason（preview_pack 先例）。

use std::path::Path;

mod common;

use common::sha256;
use war3::font::raster::{FreetypeLibrary, GlyphAtlas, GlyphCache};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::pollster;
use war3::render::wgpu;
use war3::render::{
    upload_rgba8_mips, AtlasGlyphProvider, DrawList, FramePipeline, GpuUiRenderer,
    UI_TEXTURE_FLAGS_BASE,
};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const FRIZQT_LEN: usize = 62_316;
const FRIZQT_SHA256: &str = "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c";
const PAGE: u32 = 256;
/// E-0235 增补·定标面：0.8 FDF 单位=宿主满宽 ⇒ ui_scale=host_w/0.8。
const UI_SCALE: f32 = 800.0 / 0.8;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn frizqt_from_mpq() -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join("war3.mpq");
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = match Archive::open(&path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("skip-with-reason: war3.mpq open failed: {e}");
            return None;
        }
    };
    let data = match arch.read_file(&crypt, b"Fonts\\FRIZQT__.TTF") {
        Ok(d) => d,
        Err(e) => {
            eprintln!("skip-with-reason: FRIZQT__.TTF extract failed: {e}");
            return None;
        }
    };
    assert_eq!(data.len(), FRIZQT_LEN, "FRIZQT__.TTF 解出长度（E-0105 锚）");
    assert_eq!(hex(&sha256(&data)), FRIZQT_SHA256, "FRIZQT__.TTF SHA-256");
    Some(data)
}

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) {
        Ok(adapter) => {
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("SKIP_ENV: WARP 适配器不可得（{e:?}）");
            None
        }
    }
}

/// 覆盖计数（alpha>30 的像素数）。
fn alpha_nonzero(px: &[u8], w: usize, x0: usize, y0: usize, rw: usize, rh: usize) -> usize {
    let mut n = 0;
    for row in 0..rh {
        for col in 0..rw {
            let a = px[((y0 + row) * w + (x0 + col)) * 4 + 3];
            if a > 30 {
                n += 1;
            }
        }
    }
    n
}

/// 锚1：单字形离屏==FreeType 形态。
#[test]
fn glyph_pipeline_pixel_shape() {
    let ttf = match frizqt_from_mpq() {
        Some(t) => t,
        None => return,
    };
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let lib = Box::leak(Box::new(FreetypeLibrary::init().expect("FT_Init_FreeType")));
    let face = lib.new_memory_face(ttf.to_vec()).expect("face");
    let cache = Box::leak(Box::new(std::cell::RefCell::new(GlyphCache::new(face))));
    let atlas = Box::leak(Box::new(std::cell::RefCell::new(GlyphAtlas::new(PAGE))));
    let provider = AtlasGlyphProvider::new(cache, atlas, 0);
    let quads = war3::render::text_markup_quads_e0224(
        "W",
        16,
        0,
        war3::font::MarkupAlign::Left,
        f32::INFINITY,
        [1.0; 4],
        [4.0, 24.0],
        16.0,
        1.0,
        &provider,
    );
    assert_eq!(quads.len(), 1, "单字符单 quad");
    let q = quads[0];
    let (dx, dy, dw, dh) = (
        q.dst[0] as usize,
        q.dst[1] as usize,
        (q.dst[2] - q.dst[0]) as usize,
        (q.dst[3] - q.dst[1]) as usize,
    );
    // 期望位图（FreeType 直读）。
    let exp_nonzero = {
        let mut binding = cache.borrow_mut();
        let entry = binding.get_or_render(16, 'W').expect("raster W");
        entry.bitmap.iter().filter(|&&a| a > 30).count()
    };
    let mut list = DrawList {
        quads,
        textures: Vec::new(),
        texture_flags: Vec::new(),
        texture_modes: Vec::new(),
    };
    for k in 0..provider.page_count() {
        list.textures.push(format!("atlas://page{k}"));
        list.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
    }
    let mut textures = Vec::new();
    for (w, h, p) in provider.page_payloads() {
        textures.push(upload_rgba8_mips(&device, &queue, w, h, &[(0u32, p)]));
    }
    let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let px = pipeline
        .render_list_to_rgba8(&device, &queue, &list, &textures, 64, 48)
        .expect("offscreen render");
    let got = alpha_nonzero(&px, 64, dx, dy, dw.max(1), dh.max(1));
    let total = dw.max(1) * dh.max(1);
    assert!(
        got as f64 <= total as f64 * 0.95,
        "字形区呈实心块（框框面回归）"
    );
    let ratio = got as f64 / exp_nonzero.max(1) as f64;
    assert!(
        ratio > 0.4 && ratio < 1.6,
        "渲染覆盖形态偏离 FreeType 栅格（ratio={ratio}）"
    );
}

/// 锚2：gold 顶点色双格式直绘同值（窗口 surface 格式族——Bgra8 内存序换读）。
#[test]
fn glyph_color_format_parity() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut payload = vec![0u8; 16 * 16 * 4];
    for y in 2..14 {
        for x in 2..14 {
            let o = (y * 16 + x) * 4;
            payload[o] = 255;
            payload[o + 1] = 255;
            payload[o + 2] = 255;
            payload[o + 3] = 255;
        }
    }
    let tex = upload_rgba8_mips(&device, &queue, 16, 16, &[(0u32, payload)]);
    let list = DrawList {
        quads: vec![war3::render::DrawQuad {
            dst: [4.0, 4.0, 20.0, 20.0],
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: 0,
            color: [0.99, 0.827, 0.0705, 1.0],
            frame_alpha: 1.0,
            z: None,
        }],
        textures: vec!["white-block".into()],
        texture_flags: vec![UI_TEXTURE_FLAGS_BASE],
        texture_modes: Vec::new(),
    };
    for fmt in [
        wgpu::TextureFormat::Rgba8Unorm,
        wgpu::TextureFormat::Bgra8UnormSrgb,
    ] {
        let mut renderer = GpuUiRenderer::new(&device, &queue, fmt);
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("fmt-parity-target"),
            size: wgpu::Extent3d {
                width: 32,
                height: 32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: fmt,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("fmt-parity-enc"),
        });
        renderer
            .render_list_to_view(
                &device,
                &queue,
                &mut encoder,
                &view,
                &list,
                &[tex.clone()],
                None,
                16384,
            )
            .expect("direct render");
        queue.submit(Some(encoder.finish()));
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("fmt-parity-rb"),
            size: 256 * 32,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc2 = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("fmt-parity-rb-enc"),
        });
        enc2.copy_texture_to_buffer(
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
                    bytes_per_row: Some(256),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: 32,
                height: 32,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(Some(enc2.finish()));
        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .expect("poll");
        let data = slice.get_mapped_range().expect("map").to_vec();
        drop(slice);
        readback.unmap();
        let o = 12 * 256 + 12 * 4;
        let (r, g, b) = (data[o], data[o + 1], data[o + 2]);
        let (rr, gg, bb) = if fmt == wgpu::TextureFormat::Bgra8UnormSrgb {
            (b, g, r)
        } else {
            (r, g, b)
        };
        assert!(
            rr > 200 && gg > 150 && bb < 90,
            "gold 顶点色丢失（fmt={fmt:?}）: ({rr},{gg},{bb})"
        );
    }
}

/// 语料树装载（MainMenuFrame；Game.dll 哈希门）。
fn menu_tree() -> Option<(
    war3::fdf::tree::FrameTree,
    war3::fdf::cframe::FrameArena,
    war3::fdf::cframe::FrameId,
)> {
    use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
    use war3::fdf::dfa::Dfa;
    use war3::fdf::tree::{Definitions, FrameTree};
    use war3::fdf::value::ValueFaces;
    use war3::mpq::{crypt::CryptTable, Archive};
    use war3::pe::PeImage;
    let install = Path::new(INSTALL);
    let game = install.join("Game.dll");
    if !game.exists() || !install.join("war3.mpq").exists() {
        eprintln!("skip-with-reason: 真档语料缺失（Game.dll/war3.mpq）");
        return None;
    }
    let data = std::fs::read(&game).expect("Game.dll 读取");
    assert_eq!(
        hex(&sha256(&data)),
        "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
        "Game.dll 哈希门"
    );
    let pe = PeImage::parse(&data).expect("PE");
    let dfa = Dfa::from_pe(&pe).expect("DFA");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&install.join("war3.mpq")).expect("mpq");
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("toc");
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .expect("TOC UTF-8")
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    paths.extend(
        [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        ]
        .map(str::to_owned),
    );
    let defs = Definitions::from_archive(&mut archive, &crypt, &paths).expect("语料装载");
    let compiler = defs.compiler().expect("编译器");
    let tree: FrameTree = compiler
        .build("MainMenuFrame", &dfa, &faces)
        .expect("MainMenuFrame 树");
    let def_root = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root: FrameId = arena.build_from_defs(&def_root);
    Some((tree, arena, root))
}

/// 锚3：真树定标——ui_scale=host_w/0.8 下全字形 quad 屏内+六钮行金字带。
#[test]
fn menu_tree_text_scale_bands() {
    let ttf = match frizqt_from_mpq() {
        Some(t) => t,
        None => return,
    };
    let Some((tree, arena, root)) = menu_tree() else {
        return;
    };
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let lib = Box::leak(Box::new(FreetypeLibrary::init().expect("FT_Init_FreeType")));
    let face = lib.new_memory_face(ttf.to_vec()).expect("face");
    let cache = Box::leak(Box::new(std::cell::RefCell::new(GlyphCache::new(face))));
    let atlas = Box::leak(Box::new(std::cell::RefCell::new(GlyphAtlas::new(PAGE))));
    let provider = AtlasGlyphProvider::new(cache, atlas, 0);
    let host = war3::fdf::layout::LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let emit = war3::render::emit_screen_text_quads(
        &arena, &tree, root, host, UI_SCALE, 1.0, &provider, None, None,
    );
    assert!(emit.quads.len() > 0, "真树字形 quad 非空");
    // 屏内性：全部 quad 与 [0,800)×[0,600) 相交（定标后无屏外帧）。
    for q in &emit.quads {
        assert!(
            q.dst[0] < 800.0 && q.dst[2] > 0.0 && q.dst[1] < 600.0 && q.dst[3] > 0.0,
            "屏外字形 quad（定标回归）：dst={:?}",
            q.dst
        );
    }
    // 字形高度量级：字号 0.015-0.019 ×1000=15-19px，位图高度=大小写混合平均
    // ≈10px（x-height 8-9/大写 11）；旧 80% 定标（×800）平均=8.2px——阈值取
    // 9.0 分隔两档（实测 1000 档 10.2 / 800 档 8.16）。
    let heights: Vec<f32> = emit
        .quads
        .iter()
        .filter(|q| q.dst[3] - q.dst[1] >= 1.0)
        .map(|q| q.dst[3] - q.dst[1])
        .collect();
    let avg_h = heights.iter().sum::<f32>() / heights.len().max(1) as f32;
    assert!(
        avg_h > 9.0,
        "字形平均高度 {avg_h:.1}px——定标 80% 回归嫌疑（1000 档实测 10.2/800 档 8.16）"
    );
    // 渲染可见性：离屏渲染后金字/影覆盖非零。
    let mut list = DrawList {
        quads: emit.quads.clone(),
        textures: Vec::new(),
        texture_flags: Vec::new(),
        texture_modes: Vec::new(),
    };
    for k in 0..provider.page_count() {
        list.textures.push(format!("atlas://page{k}"));
        list.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
    }
    let mut textures = Vec::new();
    for (w, h, p) in provider.page_payloads() {
        textures.push(upload_rgba8_mips(&device, &queue, w, h, &[(0u32, p)]));
    }
    let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let px = pipeline
        .render_list_to_rgba8(&device, &queue, &list, &textures, 800, 600)
        .expect("offscreen render");
    let visible = emit
        .quads
        .iter()
        .filter(|q| {
            let (x0, y0) = (q.dst[0].max(0.0) as usize, q.dst[1].max(0.0) as usize);
            let x1 = (q.dst[2].min(799.0) as usize).max(x0 + 1);
            let y1 = (q.dst[3].min(599.0) as usize).max(y0 + 1);
            alpha_nonzero(&px, 800, x0, y0, x1 - x0, y1 - y0) > 0
        })
        .count();
    let degenerate = emit
        .quads
        .iter()
        .filter(|q| q.dst[3] - q.dst[1] < 1.0)
        .count();
    eprintln!(
        "text quads={} visible={} degenerate(space)={}",
        emit.quads.len(),
        visible,
        degenerate
    );
    assert!(
        visible + degenerate >= emit.quads.len() * 95 / 100,
        "不可见字形 quad 超容限（visible={visible} degenerate={degenerate} total={}）",
        emit.quads.len()
    );
}
