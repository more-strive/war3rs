//! E-0260 ②消费·0x30 蒙皮调色板路径锚值验收（W2 写码班线B；2026-11-17）。
//!
//! 消费证据（零新 REA job，纯消费）：
//! - **E-0260 ②**：FUN_6f0f1370 蒙皮核逐式转录——逐顶点 u8 索引（GNDX）
//!   →调色板条目 `[palette]+idx*0x30`（12 浮点=4x3 列主序：三基列+平移列）
//!   →`out=行·(x,y,z)+平移`；法线=同矩阵免平移；**顶点级零多骨加权定谳**
//!   （u8 直索引，无权重域无混合算术）。
//! - **E-0260 ③**：多骨组语义唯一落点=调色板构建侧（组合积 vs 首员承载
//!   U-① 未定谳）——本面首员承载+审计注记原样，不升级不定谳。
//! - **E-0235 组链消费刀/ak 班**：GNDX→MTGC/MATS→节点带三段间接链+
//!   装载侧 0x18 步 `{值,长,u16 指针}` 带。
//!
//! 三层：
//! 1. 真档组链锚（war3.mpq MainMenu3d/HeroArchMage；缺席=skip-with-reason）
//!    ——调色板带/条目/多骨顶点/GNDX 域（真值探针 `D:/Temp/e0260_anchor`
//!    一次性对拍在案：MainMenu3d 33 集 529 组 GNDX max 129 多骨顶点 910；
//!    ArchMage 3 集 92 组多骨 274；_exp 多骨 2687=bin MODEL3D-SKEL 行对合）；
//! 2. 交叉对拍（真档 t=0 全顶点：0x30 调色板路径≡带下标路径——同一首员
//!    矩阵的公式等价，双路径同锚 e235u raw）；
//! 3. 世界帧模型层结构化统计（FrameOutcome+`Model3dRenderer` 调色板统计
//!    访问器——WARP 离屏组合帧，模型 pass 独占）。

mod common;

use std::path::Path;

use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::{resolve_vertex_nodes, Skeleton};
use war3::render::frame3d::{Frame3d, FrameOutcome, ModelSlot, RenderFrame};
use war3::render::frameui::DrawList;
use war3::render::model3d::{
    Model3dRenderer, ModelMesh, SceneCamera, TexturePayload,
};
use war3::render::pollster;
use war3::render::wgpu;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
/// MainMenu3d.mdx（war3.mpq；2142419 B——model_mdlx_e0235 刀1 锚）。
const MAINMENU_LEN: usize = 2_142_419;
const MAINMENU_SHA: &str = "cc2f5bc76ce3d0d456bf193338ed02ffdbebbf6271fbbefe630d7f954e89bf6a";
/// HeroArchMage.mdx（war3.mpq；182613 B——game_frame 语料锚二）。
const ARCHMAGE_LEN: usize = 182_613;
const ARCHMAGE_SHA: &str = "693d6a438cbe7620227e4bf1fb4b772cb956038d72efadeb025593f2b530baea";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 真档提取（缺席=skip-with-reason；model_mdlx/entity_render 两测试同惯例）。
fn extract_model(archive: &str, inner: &str, len: usize, sha: &str) -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join(archive);
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = match Archive::open(&path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("skip-with-reason: {archive} open failed: {e}");
            return None;
        }
    };
    let data = match arch.read_file(&crypt, inner.as_bytes()) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("skip-with-reason: {inner} extract failed: {e}");
            return None;
        }
    };
    assert_eq!(data.len(), len, "{inner} 解出长度");
    assert_eq!(hex(&common::sha256(&data)), sha, "{inner} SHA-256");
    Some(data)
}

fn parse_or_skip(bytes: &[u8]) -> Option<war3::model::MdlxModel> {
    match war3::model::parse(bytes) {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("skip-with-reason: parse failed: {e}");
            None
        }
    }
}

// ─────────────────────────
// 1. 真档组链锚（调色板输入视图）
// ─────────────────────────

/// MainMenu3d 真档锚：33 消费几何集=33 调色板带；条目总数 529=ΣMTGC；
/// GNDX 域 max=129；多骨组顶点 910（首员承载审计面）；锚几何集组表
/// （集0 单组 [0]；集4 126 组、组0=[255]、组1=[255,256]——组链消费刀
/// 非恒等映射锚）。
#[test]
fn palette_group_anchors_mainmenu3d() {
    let Some(data) = extract_model(
        "war3.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx",
        MAINMENU_LEN,
        MAINMENU_SHA,
    ) else {
        return;
    };
    let Some(model) = parse_or_skip(&data) else {
        return;
    };
    let skeleton = Skeleton::build(&model);
    let map = resolve_vertex_nodes(&model, &skeleton).expect("组链解析");
    assert_eq!(
        map.palette_nodes.len(),
        33,
        "调色板带数=消费几何集数（刀2 parts 锚同源）"
    );
    let entries: usize = map.palette_nodes.iter().map(Vec::len).sum();
    assert_eq!(entries, 529, "调色板条目总数=ΣMTGC（真值探针锚）");
    assert_eq!(map.multi_group_vertices, 910, "多骨组顶点（审计面）");
    // GNDX 直索引域：逐顶点组下标落带内（u8 原值域）。
    let gndx_max = map.group_of_vertex.iter().copied().max().unwrap_or(0);
    assert_eq!(usize::from(gndx_max), 129, "GNDX max（真值探针锚）");
    for (i, &g) in map.group_of_vertex.iter().enumerate() {
        let band = &map.palette_nodes[map.geoset_of_vertex[i]];
        assert!(
            (g as usize) < band.len(),
            "GNDX={} 越集 {} 组数 {}",
            g,
            map.geoset_of_vertex[i],
            band.len()
        );
    }
    // 带下标视图与调色板视图同源（首员一致）：node_of_vertex==palette_band[g]。
    for (i, &n) in map.node_of_vertex.iter().enumerate() {
        let s = map.geoset_of_vertex[i];
        let g = map.group_of_vertex[i] as usize;
        assert_eq!(
            usize::from(n),
            map.palette_nodes[s][g],
            "顶点 {i}：带下标视图=调色板首员视图"
        );
    }
    // 锚几何集组表（真值探针锚；MainMenu3d 带零跳=带下标==objectId）。
    assert_eq!(map.palette_nodes[0], vec![0], "集0 单组 [node0]");
    assert_eq!(map.palette_nodes[4].len(), 126, "集4 组数");
    assert_eq!(map.palette_nodes[4][0], 255, "集4 组0=[255]");
    assert_eq!(map.palette_nodes[4][1], 255, "集4 组1=[255,256] 首员 255");
}

/// HeroArchMage 真档锚：3 带/92 条目/多骨 274；集0 79 组、组0=[1,2]
/// 首员 1（多骨组首员承载锚——非恒等映射常态）。
#[test]
fn palette_group_anchors_archmage() {
    let Some(data) = extract_model(
        "war3.mpq",
        "Units\\Human\\HeroArchMage\\HeroArchMage.mdx",
        ARCHMAGE_LEN,
        ARCHMAGE_SHA,
    ) else {
        return;
    };
    let Some(model) = parse_or_skip(&data) else {
        return;
    };
    let skeleton = Skeleton::build(&model);
    let map = resolve_vertex_nodes(&model, &skeleton).expect("组链解析");
    assert_eq!(map.palette_nodes.len(), 3, "带数=消费几何集数");
    let entries: usize = map.palette_nodes.iter().map(Vec::len).sum();
    assert_eq!(entries, 92, "条目总数=ΣMTGC");
    assert_eq!(map.multi_group_vertices, 274, "多骨组顶点（审计面）");
    assert_eq!(map.palette_nodes[0].len(), 79, "集0 组数");
    // 组0=[1,2]→首员 1；组1=[1,2,13,14]→首员 1（带 id→下标经查表）。
    let band_of_1 = skeleton
        .band_ids()
        .iter()
        .position(|&id| id == 1)
        .expect("节点 id 1 在带");
    assert_eq!(map.palette_nodes[0][0], band_of_1, "集0 组0 首员=节点1");
    assert_eq!(map.palette_nodes[0][1], band_of_1, "集0 组1 首员=节点1");
    // 首顶点带下标=其 GNDX 组的首员带下标（同源不变式；真档首顶点
    // GNDX=30 非组0——组表锚不依赖首顶点假设）。
    let g0 = map.group_of_vertex[0] as usize;
    assert_eq!(
        usize::from(map.node_of_vertex[0]),
        map.palette_nodes[0][g0],
        "首顶点带下标=组链首员（同源）"
    );
}

// ─────────────────────────
// 2. 交叉对拍（0x30 调色板路径≡带下标路径）
// ─────────────────────────

/// 真档 t=0 全顶点对拍：调色板条目（首员世界变换折算）×palette_transform_
/// vertex ≡ skin_vertex（同首员带下标）——两路径同为 e235u raw 锚定的同一
/// 矩阵乘式（E-0260 ② 位置臂），条目平移列=世界矩阵第 3 列逐顶点抽查。
#[test]
fn palette_path_matches_band_path_real_file() {
    let Some(data) = extract_model(
        "war3.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx",
        MAINMENU_LEN,
        MAINMENU_SHA,
    ) else {
        return;
    };
    let Some(model) = parse_or_skip(&data) else {
        return;
    };
    let skeleton = Skeleton::build(&model);
    let map = resolve_vertex_nodes(&model, &skeleton).expect("组链解析");
    let world = skeleton.evaluate(0.0);
    // 调色板带（消费面同式：render_animated/entity_render::snapshot 单源）。
    let palette: Vec<Vec<war3::render::anima::PaletteEntry>> = map
        .palette_nodes
        .iter()
        .map(|band| {
            band.iter()
                .map(|&n| {
                    war3::render::anima::xform_to_palette_entry(
                        world.get(n).expect("resolve 已守带界"),
                    )
                })
                .collect()
        })
        .collect();
    let mut vi = 0usize;
    for gs in &model.geosets {
        if gs.positions.is_empty() || gs.indices.is_empty() {
            continue;
        }
        for (k, v) in gs.positions.iter().enumerate() {
            let s = map.geoset_of_vertex[vi];
            // 组下标与带下标视图同为全局顶点序（resolve 单走查串接序）。
            let g = map.group_of_vertex[vi] as usize;
            let _ = k;
            let entry = &palette[s][g];
            let via_palette =
                war3::render::anima::palette_transform_vertex(entry, *v);
            let via_band = war3::render::anima::skin_vertex(
                *v,
                map.node_of_vertex[vi],
                &world,
            );
            assert_eq!(via_palette, via_band, "顶点 {vi}：调色板路径≡带下标路径");
            vi += 1;
        }
    }
    assert_eq!(vi, 9_307, "全顶点覆盖（刀2 锚）");
    // 条目平移列=首员世界矩阵第 3 列（锚组抽查：集0 组0→带0；集4 组0/组1
    // →带255——组链锚首员）。
    let check_translation = |s: usize, g: usize| {
        let e = &palette[s][g];
        let w = &world[map.palette_nodes[s][g]];
        assert_eq!(
            e[9..12],
            [w[12], w[13], w[14]],
            "集{s} 组{g} 平移列=世界[带{}]第 3 列",
            map.palette_nodes[s][g]
        );
    };
    check_translation(0, 0);
    check_translation(4, 0);
    check_translation(4, 1);
}

// ─────────────────────────
// 3. 世界帧模型层结构化统计
// ─────────────────────────

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) {
        Ok(adapter) => {
            let (device, queue) = pollster::block_on(
                adapter.request_device(&wgpu::DeviceDescriptor::default()),
            )
            .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("SKIP_ENV: model_palette_e0260 WARP 测试空转绿——适配器不可得（{e:?}）");
            None
        }
    }
}

/// 世界帧组合（模型 pass 独占）：FrameOutcome 结构化统计+模型层调色板
/// 统计访问器（ArchMage 真档锚——3 带/92 条目/多骨 274/672 顶点）；
/// `anim_applied=Some(0.0)`=显式动画时刻透传（frame3d 契约）。
#[test]
fn world_frame_model_layer_statistics() {
    let Some(data) = extract_model(
        "war3.mpq",
        "Units\\Human\\HeroArchMage\\HeroArchMage.mdx",
        ARCHMAGE_LEN,
        ARCHMAGE_SHA,
    ) else {
        return;
    };
    let Some(model) = parse_or_skip(&data) else {
        return;
    };
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mesh = ModelMesh::build(&model);
    let skeleton = Skeleton::build(&model);
    let vertex_nodes =
        resolve_vertex_nodes(&model, &skeleton).expect("组链解析");
    // 白垫纹理载荷（TEXS 路径索引对齐——frame3d 前置检消费；解码面非本刀）。
    let pads: Vec<TexturePayload> = mesh
        .texture_paths
        .iter()
        .map(|_| TexturePayload {
            width: 1,
            height: 1,
            rgba: vec![255, 255, 255, 255],
        })
        .collect();
    let cam = match model.cameras.first() {
        Some(c) => SceneCamera::from_first(c),
        None => SceneCamera {
            eye: [0.0, -1000.0, 400.0],
            at: [0.0, 0.0, 0.0],
            fov: 0.54,
            near: 1.0,
            far: 35000.0,
        },
    };
    let mut renderer = Model3dRenderer::with_skeleton(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &mesh,
        &cam,
        &pads,
        Some(skeleton),
        vertex_nodes,
    );
    // 模型层结构化统计（E-0260 ② 消费面）。
    assert!(renderer.has_skeleton());
    assert_eq!(renderer.palette_band_count(), 3, "调色板带数（ArchMage 锚）");
    assert_eq!(renderer.palette_entry_total(), 92, "调色板条目总数");
    assert_eq!(renderer.multi_group_vertices(), 274, "多骨组顶点透传");
    assert_eq!(renderer.draw_vertex_count(), 672, "顶点总数（真值探针锚）");
    // 世界帧组合：无地形（pass1=清屏空 pass）+模型 pass+空 HUD。
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("model-palette-e0260-target"),
        size: wgpu::Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    let empty = DrawList {
        quads: vec![],
        textures: vec![],
        texture_flags: vec![],
    };
    let empty_tex: Vec<wgpu::Texture> = vec![];
    let frame = RenderFrame {
        terrain: war3::render::frame3d::TerrainLayer::None,
        model: ModelSlot::Attached(&mut renderer),
        model_anim_ms: Some(0.0),
        hud: &empty,
        hud_textures: &empty_tex,
        camera: None,
world_models: None,

    };
    let (_encoder, outcome) = f3d
        .encode_frame(
            &device,
            &queue,
            &view,
            frame,
            wgpu::Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        )
        .expect("世界帧组合（模型 pass）");
    let expected = FrameOutcome {
        terrain_drawn: false,
        terrain_textured: false,
        model_drawn: true,
        hud_quads: 0,
        anim_applied: Some(0.0),
world_model_instances: 0,

    };
    assert_eq!(outcome, expected, "世界帧模型层结构化统计（FrameOutcome）");
}

/// 零骨架模型=静态承载面（调色板带空/条目 0——has_skeleton=false 门）。
#[test]
fn world_frame_static_model_zero_palette() {
    let mut model = war3::model::MdlxModel::default();
    let mut gs = war3::model::Geoset::default();
    gs.positions = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    gs.indices = vec![0, 1, 2];
    model.geosets.push(gs);
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mesh = ModelMesh::build(&model);
    let skeleton = Skeleton::build(&model);
    let vertex_nodes = resolve_vertex_nodes(&model, &skeleton).expect("组链解析");
    let cam = SceneCamera {
        eye: [0.0, -10.0, 4.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.54,
        near: 1.0,
        far: 35000.0,
    };
    let renderer = Model3dRenderer::with_skeleton(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &mesh,
        &cam,
        &[],
        Some(skeleton),
        vertex_nodes,
    );
    assert!(!renderer.has_skeleton(), "零节点=静态承载");
    assert_eq!(renderer.palette_band_count(), 0, "零骨架=零调色板带");
    assert_eq!(renderer.palette_entry_total(), 0);
    assert_eq!(renderer.multi_group_vertices(), 0);
}
