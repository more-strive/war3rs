//! E-0260 ②消费·0x30 蒙皮调色板路径锚值验收（W2 写码班线B；2026-11-17；
//! **2026-11-18 E-0276 事实④组合升级**——多骨组条目=成员逐分量等权平均）。
//!
//! 消费证据（零新 REA job，纯消费）：
//! - **E-0260 ②**：FUN_6f0f1370 蒙皮核逐式转录——逐顶点 u8 索引（GNDX）
//!   →调色板条目 `[palette]+idx*0x30`（12 浮点=4x3 列主序：三基列+平移列）
//!   →`out=行·(x,y,z)+平移`；法线=同矩阵免平移；**顶点级零多骨加权定谳**
//!   （u8 直索引，无权重域无混合算术）。
//! - **E-0260 ③+E-0276 事实④**（E-0265 U-① 收口）：多骨组语义唯一落点=
//!   调色板构建侧——FUN_6f12e200 全分支=**逐分量等权平均**（1 员直拷/
//!   2 员 ×0.5/3 员 ×0.3333333f32/≥4 员累加÷N），非矩阵积、非首员承载
//!   （旧「首员承载」就地证伪改判——组员全员表承载）。
//! - **E-0235 组链消费刀/ak 班**：GNDX→MTGC/MATS→节点带三段间接链+
//!   装载侧 0x18 步 `{值,长,u16 指针}` 带。
//!
//! 三层：
//! 1. 真档组链锚（war3.mpq MainMenu3d/HeroArchMage；缺席=skip-with-reason）
//!    ——调色板带/条目/多骨顶点/GNDX 域（真值探针 `D:/Temp/e0260_anchor`
//!    一次性对拍在案：MainMenu3d 33 集 529 组 GNDX max 129 多骨顶点 910；
//!    ArchMage 3 集 92 组多骨 274；_exp 多骨 2687=bin MODEL3D-SKEL 行对合）；
//! 2. 交叉对拍（真档 t=0 全顶点：单骨组顶点=0x30 调色板路径≡带下标路径
//!    〔同矩阵公式等价〕；多骨组顶点=调色板路径≡**独立重算等权平均**
//!    〔E-0276 事实④〕）；
//! 3. 世界帧模型层结构化统计（FrameOutcome+`Model3dRenderer` 调色板统计
//!    访问器——WARP 离屏组合帧，模型 pass 独占）。

mod common;

use std::path::Path;

use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::{resolve_vertex_nodes, Skeleton};
use war3::render::frame3d::{Frame3d, FrameOutcome, ModelSlot, RenderFrame};
use war3::render::frameui::DrawList;
use war3::render::model3d::{Model3dRenderer, ModelMesh, SceneCamera, TexturePayload};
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
/// GNDX 域 max=129；多骨组顶点 910（等权平均组合审计面）；锚几何集组表
/// （集0 单组 [0]；集4 126 组、组0=[255]、组1=[255,256]——组链消费刀
/// 非恒等映射锚；E-0276 全员表承载）。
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
        map.palette_members.len(),
        33,
        "调色板带数=消费几何集数（刀2 parts 锚同源）"
    );
    let entries: usize = map.palette_members.iter().map(Vec::len).sum();
    assert_eq!(entries, 529, "调色板条目总数=ΣMTGC（真值探针锚）");
    assert_eq!(map.multi_group_vertices, 910, "多骨组顶点（审计面）");
    // GNDX 直索引域：逐顶点组下标落带内（u8 原值域）。
    let gndx_max = map.group_of_vertex.iter().copied().max().unwrap_or(0);
    assert_eq!(usize::from(gndx_max), 129, "GNDX max（真值探针锚）");
    for (i, &g) in map.group_of_vertex.iter().enumerate() {
        let band = &map.palette_members[map.geoset_of_vertex[i]];
        assert!(
            (g as usize) < band.len(),
            "GNDX={} 越集 {} 组数 {}",
            g,
            map.geoset_of_vertex[i],
            band.len()
        );
    }
    // 带下标审计视图与全员表同源：node_of_vertex==palette_members[s][g][0]
    // （首组员——审计兼容面，非构建源）。
    for (i, &n) in map.node_of_vertex.iter().enumerate() {
        let s = map.geoset_of_vertex[i];
        let g = map.group_of_vertex[i] as usize;
        assert_eq!(
            usize::from(n),
            map.palette_members[s][g][0],
            "顶点 {i}：带下标视图=组员表首员（审计）"
        );
    }
    // 锚几何集组表（真值探针锚；MainMenu3d 带零跳=带下标==objectId；
    // E-0276 全员表——组1=[255,256] 完整组员序）。
    assert_eq!(map.palette_members[0], vec![vec![0]], "集0 单组 [node0]");
    assert_eq!(map.palette_members[4].len(), 126, "集4 组数");
    assert_eq!(map.palette_members[4][0], vec![255], "集4 组0=[255]");
    assert_eq!(
        map.palette_members[4][1],
        vec![255, 256],
        "集4 组1=[255,256]"
    );
}

/// HeroArchMage 真档锚：3 带/92 条目/多骨 274；集0 79 组、组0=[1,2]、
/// 组1=[1,2,13,14]（多骨组全员表锚——非恒等映射常态；首员=节点 1）。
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
    assert_eq!(map.palette_members.len(), 3, "带数=消费几何集数");
    let entries: usize = map.palette_members.iter().map(Vec::len).sum();
    assert_eq!(entries, 92, "条目总数=ΣMTGC");
    assert_eq!(map.multi_group_vertices, 274, "多骨组顶点（审计面）");
    assert_eq!(map.palette_members[0].len(), 79, "集0 组数");
    // 组0=[1,2]；组1=[1,2,13,14]（带 id→下标经查表——非零跳带的查表面）。
    let band_of = |id: u32| {
        skeleton
            .band_ids()
            .iter()
            .position(|&b| b == id)
            .unwrap_or_else(|| panic!("节点 id {id} 在带"))
    };
    assert_eq!(
        map.palette_members[0][0],
        vec![band_of(1), band_of(2)],
        "集0 组0=[1,2] 全员表"
    );
    assert_eq!(
        map.palette_members[0][1],
        vec![band_of(1), band_of(2), band_of(13), band_of(14)],
        "集0 组1=[1,2,13,14] 全员表"
    );
    // 首顶点带下标=其 GNDX 组的首组员（审计同源不变式；真档首顶点
    // GNDX=30 非组0——组表锚不依赖首顶点假设）。
    let g0 = map.group_of_vertex[0] as usize;
    assert_eq!(
        usize::from(map.node_of_vertex[0]),
        map.palette_members[0][g0][0],
        "首顶点带下标=组链首员（审计同源）"
    );
}

// ─────────────────────────
// 2. 交叉对拍（0x30 调色板路径≡带下标路径）
// ─────────────────────────

/// 真档 t=0 全顶点对拍（E-0276 事实④组合升级）：**单骨组顶点**=调色板
/// 条目（成员世界变换折算）×palette_transform_vertex ≡ skin_vertex（同
/// 带下标——两路径同为 e235u raw 锚定的同一矩阵乘式）；**多骨组顶点**=
/// 调色板路径 ≡ 独立重算**等权平均**（成员条目逐分量 (A+B)×0.5 /
/// (A+B+C)×0.3333333f32 / ≥4 累加÷N）。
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
    // 调色板带（消费面同源：render_animated/entity_render::snapshot 单源
    // build_palette_band——E-0276 事实④组合）。
    let palette: Vec<Vec<war3::render::anima::PaletteEntry>> = map
        .palette_members
        .iter()
        .map(|band| war3::render::anima::build_palette_band(band, &world))
        .collect();
    let mut vi = 0usize;
    let mut multi_checked = 0usize;
    for gs in &model.geosets {
        if gs.positions.is_empty() || gs.indices.is_empty() {
            continue;
        }
        for v in gs.positions.iter() {
            let s = map.geoset_of_vertex[vi];
            // 组下标与带下标视图同为全局顶点序（resolve 单走查串接序）。
            let g = map.group_of_vertex[vi] as usize;
            let members = &map.palette_members[s][g];
            let via_palette = war3::render::anima::palette_transform_vertex(&palette[s][g], *v);
            if members.len() == 1 {
                let via_band = war3::render::anima::skin_vertex(*v, map.node_of_vertex[vi], &world);
                assert_eq!(
                    via_palette, via_band,
                    "顶点 {vi}（单骨组）：调色板路径≡带下标路径"
                );
            } else {
                // 多骨组=独立重算等权平均（E-0276 事实④——分支式与产品
                // 单源不同路：此处显式重演分支算术）。
                let entry_of = |n: usize| {
                    war3::render::anima::xform_to_palette_entry(
                        world.get(n).expect("resolve 已守带界"),
                    )
                };
                let expected = match members.len() {
                    2 => {
                        let (a, b) = (entry_of(members[0]), entry_of(members[1]));
                        let mut e = [0.0f32; 12];
                        for i in 0..12 {
                            e[i] = (a[i] + b[i]) * 0.5;
                        }
                        e
                    }
                    3 => {
                        let (a, b, c) = (
                            entry_of(members[0]),
                            entry_of(members[1]),
                            entry_of(members[2]),
                        );
                        let mut e = [0.0f32; 12];
                        for i in 0..12 {
                            e[i] = (a[i] + b[i] + c[i]) * 0.3333333_f32;
                        }
                        e
                    }
                    n => {
                        let mut e = entry_of(members[0]);
                        for &m in &members[1..] {
                            let em = entry_of(m);
                            for i in 0..12 {
                                e[i] += em[i];
                            }
                        }
                        for x in e.iter_mut() {
                            *x = ((*x as f64) / (n as f64)) as f32;
                        }
                        e
                    }
                };
                let via_expected = war3::render::anima::palette_transform_vertex(&expected, *v);
                assert_eq!(
                    via_palette,
                    via_expected,
                    "顶点 {vi}（多骨组 {} 员）：调色板路径≡等权平均",
                    members.len()
                );
                multi_checked += 1;
            }
            vi += 1;
        }
    }
    assert_eq!(vi, 9_307, "全顶点覆盖（刀2 锚）");
    assert_eq!(multi_checked, 910, "多骨组顶点全覆盖（审计计数对合）");
    // 条目平移列锚：单骨组集0 组0=世界[带0]第 3 列；多骨组集4 组1=[255,256]
    // =两成员第 3 列平均（E-0276 事实④含平移分量定谳）。
    let e000 = &palette[0][0];
    assert_eq!(e000[9..12], [world[0][12], world[0][13], world[0][14]]);
    let e41 = &palette[4][1];
    for i in 0..3 {
        // 条目平移列=条目 [9..12]；Xform 平移列=m[12..15]（两布局索引差）。
        let avg = (world[255][12 + i] + world[256][12 + i]) * 0.5;
        assert_eq!(
            e41[9 + i],
            avg,
            "集4 组1 平移分量 {i}=成员 255/256 平均（含平移列）"
        );
    }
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
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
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
    let vertex_nodes = resolve_vertex_nodes(&model, &skeleton).expect("组链解析");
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
    assert_eq!(
        renderer.palette_band_count(),
        3,
        "调色板带数（ArchMage 锚）"
    );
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
        texture_modes: Vec::new(),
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
        splats: None,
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
        world_material_draws: [0; 2],
        world_particle_batches: 0,
        splat_stations: Vec::new(),
        splat_draws: Vec::new(),
        splat_skips: Vec::new(),
        splat_gpu_draws: 0,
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
    // 文件域声明（G1/G2 不变式）：单段 PTYP=4→mode3→GL_TRIANGLES。
    gs.primitive_types = vec![4];
    gs.primitive_counts = vec![3];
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
