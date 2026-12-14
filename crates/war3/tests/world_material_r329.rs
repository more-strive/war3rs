//! 对局世界模型路径的材质混合档／alpha 测试／深度态／两相绘制序验收
//! （HUD-CONSOLEFIX 2026-12-14，battle 台账 R329；纯消费在库证据，零 REA job）。
//!
//! # 证据契约
//!
//! - **E-0303 第 52 轮落码契约 4**（`docs/evidence/e0303.md`「落码契约（第 52 轮定稿）」）：
//!   设备混合档 `fmt = M(层0 filter_mode)`，`M={0→0, 1→1, 2→2, 3→3, 4→3, 5→4, >5→0}`
//!   ——跳转表 `@0x6f13cc04` 字节级（`evidence/summaries/e0303-model-matfmt.txt`，
//!   sha256 `dd3999cd…97b48d`）；「现行 `filter_mode&!1` 剥位管线废除」。
//! - **E-0303 勘误·事实㊻–㊽**（同档「勘误·事实⑭设备态极性」节）：逐 draw 渲染态＝
//!   基态 ∧ ¬本件旗；旗式 `filter=2→|8`、`filter∈{3..6}→|0xA`、`shading 0x10→|0x10`、
//!   `shading 0x20→|2`、`shading 0x40→|4`、`shading 0x80→|8`；位映射 bit2→glDepthFunc
//!   （1=LEQUAL／0=ALWAYS）、bit3→glDepthMask、bit4→GL_CULL_FACE；摘要
//!   `evidence/summaries/e0303-devstate-polarity.txt`（90/90）。
//! - **E-0234 n 事实1**：alpha ref 表 `DAT_6fb66618` 六档 {255,192,4,4,4,4}；
//!   **E-0234 m 事实3**：混合因子表 `BLEND_SRC={0x1,0x302,0x302,0x302,0x306,0x306}`／
//!   `BLEND_DST={0x0,0x303,0x303,0x1,0x0,0x300}`。
//! - **E-0303 事实⑲＋E-0291 事实①**：提交分拣门 `FUN_6f1387e0`＝`fmt < 2` 走逐趟带、
//!   否则距离带；刷新序＝逐趟带 walker 先于距离带 walker。
//!
//! # 验收输入／预期（期望值来源＝上述引擎常量表与旗式，不取自产品输出）
//!
//! 1. **档位映射**：对局构造器（`Model3dRenderer::with_skeleton`）逐部件混合档＝
//!    `M(filter)`，filter 0..6 七例钉值；旧剥位读法（`filter&!1`）不得复现。
//! 2. **深度态极性**：对局路径 `compare/write` 两位＝引擎式（旗 bit2→ALWAYS、
//!    bit3→关写），**CULL 恒关**（对局绕序未验收＝沿留，本套件把沿留钉成断言）。
//! 3. **alpha 测试在实例路真生效**：filter 1 件 alpha≤192/255 的片元被丢弃
//!    （旧承载：段内 ref=0.0 ⇒仅 alpha==0 丢弃 ⇒半透区照画）。
//! 4. **加色件真加色且不遮挡**：filter 3 件按 `SRC_ALPHA/ONE` 叠加、不写深度；
//!    其后方后画的写深度件不得把它覆写（两相序）。
//!
//! 边界：本套件用合成网格＋纯色纹素（WARP 离屏读回），不宣称语料模型逐像素还原；
//! 跨对象距离带带内序（E-0274 事实④ q2）沿留不在本套件。

use war3::model::{Material, MaterialLayer, MdlxModel, Sequence, Texture};
use war3::render::frame3d::{
    Frame3d, ModelSlot, RenderFrame, TerrainLayer, WorldModelDraw, WorldModels,
};
use war3::render::frameui::DrawList;
use war3::render::model3d::{
    DepthCompare, Mat4, Model3dRenderer, ModelMesh, PartDepthState, SceneCamera, TexturePayload,
};
use war3::render::pollster;
use war3::render::wgpu;

// ── 引擎常量（E-0234 m/n 六档表，零桥活档钉值）──
const BLEND_SRC: [u32; 6] = [0x1, 0x302, 0x302, 0x302, 0x306, 0x306];
const BLEND_DST: [u32; 6] = [0x0, 0x303, 0x303, 0x1, 0x0, 0x300];
const ALPHA_REF: [u32; 6] = [255, 192, 4, 4, 4, 4];
/// `M(filter)`：跳转表 `@0x6f13cc04`（E-0303 事实⑪）。
const M_FILTER: [u32; 7] = [0, 1, 2, 3, 3, 4, 0];

/// 旗式（E-0303 事实⑭字节级＋第 70 轮增补事实 F 勘正：深度写位取 shading 位 7）。
/// 测试侧独立 oracle——不调用产品的 `MenuMaterial::from_layer`。
fn engine_flags(filter: u32, shading: u32) -> u32 {
    let mut f = 0u32;
    if filter == 2 {
        f |= 8;
    }
    if (3..=6).contains(&filter) {
        f |= 0xA;
    }
    f | (shading & 0x10)
        | ((shading & 0x20) >> 4)
        | ((shading & 0x40) >> 4)
        | ((shading & 0x80) >> 4)
}

/// 对局路径设备有效态（事实㊻–㊽：基态 LEQUAL＋写深度 ∧ ¬旗；CULL 产品沿留关）。
fn world_state(flags: u32) -> PartDepthState {
    PartDepthState {
        compare: if flags & 0x4 == 0 {
            DepthCompare::LessEqual
        } else {
            DepthCompare::Always
        },
        write: flags & 0x8 == 0,
        cull_back: false,
    }
}

// ═══════════════════════════
// 夹具（形制沿用 tests/menu_band_order_e0274.rs 已验证写法）
// ═══════════════════════════

fn seq() -> Sequence {
    Sequence {
        name: "Stand".into(),
        interval: (0, 1000),
        move_speed: 0.0,
        non_looping: 0,
        rarity: 0.0,
        sync_point: 0,
        extent: 0.0,
        bounds_min: [0.0; 3],
        bounds_max: [0.0; 3],
    }
}

fn tex(path: &str) -> Texture {
    Texture {
        replaceable: 0,
        path: path.into(),
        flags: 3,
    }
}

const GSEQ_NONE: u32 = 0xffff_ffff;

fn layer(texture_id: u32, filter: u32, shading: u32) -> MaterialLayer {
    MaterialLayer {
        filter_mode: filter,
        shading_flags: shading,
        texture_id,
        uv_slot: GSEQ_NONE,
        alpha_u32: 0,
        alpha_f32: 1.0,
        flipbook: None,
        alpha_track: None,
    }
}

fn mat(layers: Vec<MaterialLayer>) -> Material {
    Material {
        priority: 0,
        flags1: 0,
        layers,
    }
}

/// 每件一个全覆盖 XZ 四边形（XZ 面 ±100——相机 eye(0,-120,0) 下四角全越 NDC，
/// 逐像素全覆盖）；`y` 为深度分层。
fn model_at(specs: Vec<(Material, f32)>, textures: Vec<Texture>) -> MdlxModel {
    let mut m = MdlxModel::default();
    m.sequences = vec![seq()];
    m.textures = textures;
    for (mi, (material, y)) in specs.into_iter().enumerate() {
        let mut gs = war3::model::Geoset::default();
        gs.positions = vec![
            [-100.0, y, -100.0],
            [100.0, y, -100.0],
            [100.0, y, 100.0],
            [-100.0, y, 100.0],
        ];
        gs.indices = vec![0, 1, 2, 0, 2, 3];
        gs.primitive_types = vec![4];
        gs.primitive_counts = vec![6];
        gs.uv_sets
            .push(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        gs.tail.0[0] = mi as u32;
        m.geosets.push(gs);
        m.materials.push(material);
    }
    m
}

fn cover_camera() -> SceneCamera {
    SceneCamera {
        eye: [0.0, -120.0, 0.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.9,
        near: 1.0,
        far: 35000.0,
    }
}

/// 纯色载荷（2×2 同色）。
fn solid(rgba: [u8; 4]) -> TexturePayload {
    TexturePayload {
        width: 2,
        height: 2,
        rgba: rgba.to_vec().repeat(4),
    }
}

const IDENTITY: Mat4 = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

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
            eprintln!("SKIP_ENV: world_material_r329 WARP 测试空转绿——适配器不可得（{e:?}）");
            None
        }
    }
}

const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};

/// 像素断言（逐通道 ±tol——WARP 对 unorm 的浮点合成在 8-bit 量化边界可差 1）。
fn assert_px(got: [u8; 4], want: [u8; 4], tol: u8, what: &str) {
    for c in 0..4 {
        assert!(
            got[c].abs_diff(want[c]) <= tol,
            "{what}：通道 {c} 得 {got:?} 期望 {want:?}（±{tol}）"
        );
    }
}

/// 对局构造器（非菜单 `with_skeleton`——`ModelMesh::build` 域）建渲染器。
fn world_renderer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    m: &MdlxModel,
    textures: &[TexturePayload],
) -> Model3dRenderer {
    let mesh = ModelMesh::build(m);
    Model3dRenderer::with_skeleton(
        device,
        queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &mesh,
        &cover_camera(),
        textures,
        None,
        Default::default(),
    )
}

/// 组合帧读回（WARP 离屏 16×16；逐像素全覆盖 ⇒ 取中心像素）。
/// `models`＝(模型, 载荷表)；`draws`＝(渲染器下标, 深度 y)——世界矩阵把该实例沿
/// +Y 平移到 `y`（相机在 -Y 侧 ⇒ y 越大越远）。
fn render_center(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    models: &[(MdlxModel, Vec<TexturePayload>)],
    draws: &[(usize, f32)],
) -> [u8; 4] {
    let mut rs: Vec<Model3dRenderer> = models
        .iter()
        .map(|(m, t)| world_renderer(device, queue, m, t))
        .collect();
    let ds: Vec<WorldModelDraw> = draws
        .iter()
        .map(|&(r, y)| {
            let mut w = IDENTITY;
            w[13] = y;
            WorldModelDraw {
                renderer: r,
                world: w,
            }
        })
        .collect();
    let camera = cover_camera();
    let empty = DrawList {
        quads: vec![],
        textures: vec![],
        texture_flags: vec![],
        texture_modes: Vec::new(),
    };
    let empty_tex: Vec<wgpu::Texture> = vec![];
    let mut f3d = Frame3d::new(device, queue, wgpu::TextureFormat::Rgba8Unorm);
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("r329-target"),
        size: wgpu::Extent3d {
            width: 16,
            height: 16,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    let (mut encoder, _) = f3d
        .encode_frame(
            device,
            queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::None,
                model: ModelSlot::Absent,
                world_models: Some(WorldModels {
                    renderers: &mut rs[..],
                    draws: &ds[..],
                    view_proj: Model3dRenderer::view_proj_of(&camera),
                    anim_ms: None,
                    particles: None,
                }),
                model_anim_ms: None,
                hud: &empty,
                hud_textures: &empty_tex,
                camera: None,
                splats: None,
            },
            CLEAR,
        )
        .expect("world frame");
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("r329-readback"),
        size: 256 * 16,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &tex,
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
            width: 16,
            height: 16,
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
    let px = 8 * 256 + 8 * 4;
    let out = [data[px], data[px + 1], data[px + 2], data[px + 3]];
    drop(data);
    readback.unmap();
    out
}

// ═══════════════════════════
// T1 档位映射：fmt = M(filter)（契约 4）
// ═══════════════════════════

/// 对局构造器逐部件混合档＝`M(filter)`；混合因子与 alpha ref 取 E-0234 六档表。
#[test]
fn world_blend_mode_follows_contract4_jump_table() {
    // filter 0..6 七件同模型；逐件期望档＝跳转表。
    let specs: Vec<(Material, f32)> = (0..7u32)
        .map(|f| (mat(vec![layer(0, f, 0)]), 0.0))
        .collect();
    let m = model_at(specs, vec![tex("a.blp")]);
    let mesh = ModelMesh::build(&m);
    let got: Vec<u32> = mesh
        .parts
        .iter()
        .map(|p| p.menu_material.blend_mode)
        .collect();
    assert_eq!(
        got,
        M_FILTER.to_vec(),
        "层0 filter_mode→设备混合档须为 M(filter)（@0x6f13cc04）"
    );
    // 引擎表对合：每档的混合因子与 alpha ref 与本套件抄录的引擎常量逐值相等。
    for f in 0..7u32 {
        let mode = M_FILTER[f as usize];
        let (src, dst) = war3::render::device::blend_pair_e0234(mode).expect("档位在表内");
        assert_eq!(
            (src, dst),
            (BLEND_SRC[mode as usize], BLEND_DST[mode as usize]),
            "filter {f}→档 {mode} 混合因子"
        );
        let r = war3::render::device::alpha_ref_e0234(mode).expect("档位在表内");
        assert_eq!(
            r, ALPHA_REF[mode as usize],
            "filter {f}→档 {mode} alpha ref"
        );
    }
    // 旧剥位读法不得复现（契约 4「废除」）：`f & !1` 给 1→0／3→2／5→4。
    assert_eq!(
        (got[1], got[3], got[5]),
        (1, 3, 4),
        "Transparent／Additive／Modulate2X 三档不得退档"
    );
    assert_eq!(
        got[4], 3,
        "filter 4 与 filter 3 同档（跳转表 jt3/jt4 同臂）"
    );
    assert_eq!(got[6], 0, "filter 6 走默认臂→档 0");

    // 渲染层：对局构造器**实际选用的**逐部件档位（`PartPipeline::for_part` 对局支）
    // 须与网格层同值——网格层算对而管线另选（旧 `filter_mode & !1`）是本刀要修的
    // 那一层，须单独钉。
    let Some((device, queue)) = warp_device() else {
        eprintln!("SKIP_ENV: world_material_r329 渲染层档位断言空转——WARP 不可得");
        return;
    };
    let r = world_renderer(&device, &queue, &m, &[solid([200, 40, 40, 255])]);
    assert_eq!(
        r.part_blend_modes(),
        M_FILTER.to_vec(),
        "对局渲染器逐部件管线档位＝M(filter)（渲染层；旧剥位支会在此退档）"
    );
}

// ═══════════════════════════
// T2 深度态极性（事实㊻–㊽；CULL 沿留关）
// ═══════════════════════════

/// 对局路径深度比较/写两位＝引擎式；CULL 恒关（沿留钉成断言——开剔除时本测必红）。
#[test]
fn world_depth_states_follow_engine_polarity_cull_stays_off() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    // (filter, shading) 逐例——覆盖 E-0303 勘误表全部七行＋NoDepthTest／NoDepthSet。
    let cases: Vec<(u32, u32)> = vec![
        (0, 0),
        (1, 0),
        (0, 0x10),
        (0, 0x20),
        (0, 0x40),
        (0, 0x80),
        (2, 0),
        (3, 0),
        (3, 0x10),
        (4, 0),
        (5, 0),
        (6, 0),
        (1, 0x10),
    ];
    let specs: Vec<(Material, f32)> = cases
        .iter()
        .map(|&(f, s)| (mat(vec![layer(0, f, s)]), 0.0))
        .collect();
    let m = model_at(specs, vec![tex("a.blp")]);
    let r = world_renderer(&device, &queue, &m, &[solid([200, 40, 40, 255])]);
    let expected: Vec<PartDepthState> = cases
        .iter()
        .map(|&(f, s)| world_state(engine_flags(f, s)))
        .collect();
    assert_eq!(
        r.part_depth_states(),
        expected,
        "对局路径管线态＝旗标→有效态（去 CULL）"
    );
    for (i, st) in r.part_depth_states().iter().enumerate() {
        assert!(!st.cull_back, "对局 CULL 沿留关：件 {i} {:?}", cases[i]);
    }
    // 代表锚（E-0303 勘误表）：加色件＝LEQUAL＋不写深度；不透明件＝LEQUAL＋写深度；
    // TwoSided 不改深度位；NoDepthTest（shading 0x40）＝ALWAYS＋写；
    // NoDepthSet（shading 0x80）＝LEQUAL＋不写；Unshaded（0x20）不进深度位。
    let st = r.part_depth_states();
    let le = DepthCompare::LessEqual;
    assert_eq!(
        st[7],
        PartDepthState {
            compare: le,
            write: false,
            cull_back: false
        },
        "加色件 filter 3"
    );
    assert_eq!(
        st[0],
        PartDepthState {
            compare: le,
            write: true,
            cull_back: false
        },
        "不透明件 filter 0"
    );
    assert_eq!(st[2], st[0], "TwoSided（0x10）不改深度位");
    assert_eq!(st[3], st[0], "Unshaded（0x20）不进深度位");
    assert_eq!(
        st[4],
        PartDepthState {
            compare: DepthCompare::Always,
            write: true,
            cull_back: false
        },
        "NoDepthTest（0x40）"
    );
    assert_eq!(st[5], st[7], "NoDepthSet（0x80）与加色件同深度态");
    assert_eq!(st[6], st[7], "filter 2＝关深度写");
    assert_eq!(
        st[12], st[1],
        "filter 1＋TwoSided：LEQUAL＋写（alpha 测试门后写）"
    );
    // 产品式与测试侧独立 oracle 逐例相等（`world_effective_state` 单源）。
    let flags: Vec<u32> = cases.iter().map(|&(f, s)| engine_flags(f, s)).collect();
    for (i, &fl) in flags.iter().enumerate() {
        let p = war3::render::model3d::world_effective_state(fl);
        assert_eq!(p, world_state(fl), "件 {i} flags={fl:#x}");
        assert!(!p.cull_back);
    }
}

// ═══════════════════════════
// T3 alpha 测试在实例路真生效（filter 1 ⇒ ref 192/255）
// ═══════════════════════════

/// Transparent 件在实例路按档 1 的 ref（192/255）做 alpha test：半透片元被丢弃、
/// 高 alpha 片元保留。旧承载（段内 ref=0.0）下只丢 alpha==0 ⇒半透片元照画
/// （按 SRC_ALPHA 混合）——本测以「半透像素＝清屏色」为判别。
#[test]
fn world_instance_alpha_test_uses_per_part_ref() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let transparent = || model_at(vec![(mat(vec![layer(0, 1, 0)]), 0.0)], vec![tex("a.blp")]);
    // alpha=128 ≤ 192 ⇒ 丢弃 ⇒ 清屏色。
    assert_eq!(
        render_center(
            &device,
            &queue,
            &[(transparent(), vec![solid([200, 40, 40, 128])])],
            &[(0, 0.0)],
        ),
        [0, 0, 0, 255],
        "filter 1 件 alpha=128 片元须被 alpha test 丢弃（档 1 ref=192）"
    );
    // alpha=193 > 192 ⇒ 保留（GL_GREATER 严格大于）；档 1＝SRC_ALPHA/ONE_MINUS_SRC_ALPHA
    // ⇒ 黑底上 RGB = 纹色×193/255 = (151.4, 30.3, 30.3)；α 通道非菜单形 (ONE,ONE) 饱和=255。
    assert_px(
        render_center(
            &device,
            &queue,
            &[(transparent(), vec![solid([200, 40, 40, 193])])],
            &[(0, 0.0)],
        ),
        [151, 30, 30, 255],
        1,
        "filter 1 件 alpha=193 片元保留并按 SRC_ALPHA 混合（200×193/255≈151）",
    );
    // alpha=192 ⇒ 丢弃（等于 ref 不过检）。
    assert_eq!(
        render_center(
            &device,
            &queue,
            &[(transparent(), vec![solid([200, 40, 40, 192])])],
            &[(0, 0.0)],
        ),
        [0, 0, 0, 255],
        "filter 1 件 alpha=192 片元丢弃（GL_GREATER 严格）"
    );
    // 对照：filter 0 件（档 0，alpha test 禁用）同纹素 alpha=128 仍绘制。
    let opaque = || model_at(vec![(mat(vec![layer(0, 0, 0)]), 0.0)], vec![tex("a.blp")]);
    assert_px(
        render_center(
            &device,
            &queue,
            &[(opaque(), vec![solid([200, 40, 40, 128])])],
            &[(0, 0.0)],
        ),
        [200, 40, 40, 128],
        1,
        "filter 0 件 alpha test 禁用（引擎档 0）：alpha=128 片元原样写入",
    );
}

// ═══════════════════════════
// T4 加色件真加色且不被后画的写深度件覆写（两相序）
// ═══════════════════════════

/// 加色件按 `SRC_ALPHA/ONE` 叠加（不写深度）；位于其后方（更远）的写深度件不得
/// 覆写它——两相序保证全部写深度件先于全部距离带件发射。
#[test]
fn world_additive_blends_and_is_not_overwritten_by_later_opaque() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let add = || model_at(vec![(mat(vec![layer(0, 3, 0)]), 0.0)], vec![tex("a.blp")]);
    let opaque = || model_at(vec![(mat(vec![layer(0, 0, 0)]), 0.0)], vec![tex("a.blp")]);
    let red = || solid([128, 0, 0, 255]);
    let blue = || solid([0, 0, 128, 255]);
    // 登记序＝加色件在前、远处不透明件在后。正确结果＝两相序下不透明件先画
    // （[0,0,128]）、加色件后画并叠加（R += 128×1）⇒ [128,0,128]。
    // 三路判别：旧行为（加色件写深度、先画）⇒ 远处不透明件被深度拒＝[128,0,0]
    // （加色件遮挡后方）；只修混合不修序 ⇒ 后画的不透明件整片覆写＝[0,0,128]
    // （加色丢失）；本测期望＝[128,0,128]。
    assert_eq!(
        render_center(
            &device,
            &queue,
            &[(add(), vec![red()]), (opaque(), vec![blue()])],
            &[(0, 0.0), (1, 40.0)],
        ),
        [128, 0, 128, 255],
        "远处后画的不透明件不得被近处加色件遮挡、加色不得丢失（两相序＋加色不写深度）"
    );
    // 反序登记（远处不透明在前、近处加色在后）：与上一例逐像素全等
    // （加色对「已画好的不透明底」可交换——两相序下登记序不影响结果）。
    assert_eq!(
        render_center(
            &device,
            &queue,
            &[(opaque(), vec![blue()]), (add(), vec![red()])],
            &[(0, 40.0), (1, 0.0)],
        ),
        [128, 0, 128, 255],
        "加色叠加在不透明件之上（SRC_ALPHA/ONE），与登记序无关"
    );
}
