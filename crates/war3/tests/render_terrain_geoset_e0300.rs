//! E-0300 消费·Terrain geoset 地面游程带验收（W3 消费刀，2026-11-23 写码窗；
//! 零新 REA job）。
//!
//! # 证据契约（消费以 E-0300 增补三 J/K/L 节为准）
//!
//! 构建体（FUN_6f72a230/72a590/729b80/71e7e0/43c60/43d70/740ac0/740cb0/
//! 741610/718400）与绘制带（FUN_6f7376e0→FUN_6f737860→FUN_6f7377b0，J7 asm；
//! FUN_6f705090 conv=0→mode 3=GL_TRIANGLES；E-0234 枚举表零桥钉值）的结构面
//! 逐式转录，库内单测逐函数钉值（`terrain_geoset::tests`）。
//!
//! # 未闭合面=声明输入（**非引擎取值**；`GEOSET_UNSUPPORTED` 注册表 15 项）
//!
//! 三图（BootyBay/IceCrown/Forestwalk，E-0282 C7 同选）在下列**声明输入**下
//! 对拍——每项对应一处证据洞；对拍只证「GPU 合帧==CPU 光栅」的传输等价，
//! **不宣称原版地面外观**：
//! - 角记录 +8：全角按普通角 `0xe0|钳后 nibble`（`FUN_6f741980` 的 cliff/water
//!   角分类体不在档——`CornerTileClassifier`）；+9/+0xa=w3e byte9/byte10 直存。
//! - 特殊格谓词 `FUN_6f72d060`=全 false（`LowCliffCornerKind`/
//!   `NoGroundGateWriter`）；水格支闭合面单独钉值（`cell_is_water` 计数）。
//! - tile 表=三图 w3e 头 tileset id 表序（三图 `tileset_flag=0` 走字母路径
//!   `FUN_6f72f640`，表序展开未逐——`TileTableLetterPath`）。
//! - 变体旗两套声明：A=全 false；B=`载荷宽==512`（资源形态：512×256=左半
//!   16 格过渡+右半 16 变体——仅验证面声明，`TileVariantFlagSource`）。
//! - UV 参数 P=64（`uv_shift=0`；资源尺寸 4P=256 自洽，运行期源
//!   `FUN_6f0e4f00` 体不在档——`UvParamRuntime`）。
//! - 混合档=全 Opaque（fmt 应用侧语义未证——`FmtApplication`；α 档无 CPU
//!   oracle，只做确定性；非 0 档 alpha test `GEQUAL 4/255` discard 单独钉值）；
//!   采样器=NEAREST 验证面（非 E-0252 ③ LINEAR 契约）。
//! - z=flat+level 支（cliff 角型/附加层残差——`CliffTypeHeight`）；法线=+z
//!   常量（E-0298 刷新环输出未接入，本面不消费）；位置=原点+格×128（E-0268
//!   面④ col/row↔世界闭合；三图原点皆 128 整数倍）。
//!
//! # 验收输入/预期
//!
//! 1. 合成 8×8 角点：GPU 全帧==CPU oracle；逐发射隔离对拍（每发射单画）；
//!    双跑同哈希；α 档计划=无 oracle+双跑确定+与 Opaque 差分非零。
//! 2. 三图声明输入：结构锚（格数/块数/层数直方图→CellInfo 总数/水格数——
//!    仅依赖角 tile 号与特殊格=∅）；GPU 全帧==oracle（A/B 两套）；抽样发射
//!    隔离对拍；双跑同哈希；跨图互异；A≠B。
//! 3. frame3d `TerrainLayer::Geoset`：合帧==独立离屏==oracle；覆盖层叠于
//!    其上（E-0268 面②四段序 ①→③：桶格=覆盖层色、SKIP 格=游程带纹素）；
//!    结构化拒（帧相机/格式失配/范围越界/缺纹理/纯色未决）。
//!
//! # 资源溯源
//!
//! 三图容器=`war3.mpq` 档内 `(2)BootyBay.w3m`/`(12)IceCrown.w3m`/
//! `(3)Forestwalk.w3m`→`war3map.w3e`（sha256 随 REPRO 行打印；BootyBay
//! `3e7529c3…`=E-0249 在档钉值，131116B）；tile 纹理=`TerrainArt\Terrain.slk`
//! （War3Patch.mpq 胜出档）→`TerrainArt\<tileset>\<file>.blp`，覆盖序=
//! AssetFlow 级联 War3Patch→War3xLocal→War3x→war3（E-0252 ① 链）。
//!
//! 语料/WARP 缺=skip-with-reason（既有套件口径）。

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::assetflow::AssetFlow;
use war3::render::device::BlendModeE0234;
use war3::render::frame3d::{
    Frame3d, Frame3dError, FrameLayer, ModelSlot, RenderFrame, TerrainLayer, WorldModelDraw,
    WorldModels,
};
use war3::render::model3d::{MeshPart, Model3dRenderer, ModelMesh, SceneCamera, TexturePayload};
use war3::render::frameui::DrawList;
use war3::render::pollster;
use war3::render::terrain::TerrainRenderData;
use war3::render::terrain_art::{TerrainTextureAssembly, TerrainTexturePayload};
use war3::render::terrain_geoset::{
    block_grid, build_terrain_geoset, cell_is_water, corner_tile_number, geoset_opaque_oracle,
    CellTexture, CornerGrid, GeosetBlendPlan, GeosetBuildInput, GeosetRasterView, GroundTileRow,
    TerrainGeoset, CELL_WORLD_UNITS,
};
use war3::render::terrain_geoset_gpu::{GeosetSampler, TerrainGeosetGpu, TerrainGeosetGpuError};
use war3::render::terrain_gpu::TerrainCameraFrame;
use war3::render::terrain_normal::{CONST_LAYER_ADDENDUM, CONST_STEP_128, CONST_Z_OFFSET};
use war3::render::terrain_overlay::{OverlayFace, TerrainOverlayGpu, OVERLAY_BUCKET_COUNT};
use war3::render::wgpu;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 三图（E-0282 C7 同选——三 tileset 域）。期望=(角点宽, 角点高, 格数,
/// 块数, 单/双/三/四 tile 层数, 水格数, 512 宽纹理数)；锚=本窗探针（w3e
/// 直读+生效链纹理装配）。
struct MapExpect {
    name: &'static str,
    cols: u32,
    rows: u32,
    blocks: u32,
    /// 一/二/三/四 tile 格数。
    layer_hist: [usize; 4],
    water_cells: usize,
    wide_textures: usize,
}

const MAPS: &[MapExpect] = &[
    MapExpect {
        name: "(2)BootyBay.w3m",
        cols: 193,
        rows: 97,
        blocks: 48 * 24,
        layer_hist: [13895, 3770, 726, 41],
        water_cells: 2496,
        wide_textures: 6,
    },
    MapExpect {
        name: "(12)IceCrown.w3m",
        cols: 193,
        rows: 193,
        blocks: 48 * 48,
        layer_hist: [21896, 13608, 1336, 24],
        water_cells: 2436,
        wide_textures: 5,
    },
    MapExpect {
        name: "(3)Forestwalk.w3m",
        cols: 161,
        rows: 161,
        blocks: 40 * 40,
        layer_hist: [16073, 7830, 1629, 68],
        water_cells: 10,
        wide_textures: 4,
    },
];

/// 顶视正交视图：每格 [`K`] 像素、y 向下。
const K: u32 = 4;
/// 起始帧色（非黑——隔离发射未覆盖区=保持此色）。
const CLEAR: [u8; 4] = [0x12, 0x34, 0x56, 0x78];

fn corpus_ready() -> bool {
    Path::new(CORPUS).join("war3.mpq").exists()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// war3.mpq 内图容器提取到临时盘。
fn map_file(name: &str, tag: &str) -> Option<PathBuf> {
    let src = Path::new(CORPUS).join("war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).ok()?;
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive.read_file(&crypt, name.as_bytes()).ok()?;
    let safe = name.replace(['(', ')'], "_");
    let tmp = std::env::temp_dir().join(format!("geoset_{tag}_{safe}.w3m"));
    std::fs::write(&tmp, &blob).ok()?;
    Some(tmp)
}

/// w3e 装载（返回 TerrainRenderData 与 `war3map.w3e` 源字节 sha256——资源
/// 溯源：war3.mpq 档内路径 `<图名>`→`war3map.w3e`）。
fn load_terrain(map: &Path) -> Option<(TerrainRenderData, [u8; 32])> {
    let mut archive = war3::mapload::MapArchive::open(map).ok()?;
    let w3e = archive.read(b"war3map.w3e").ok()?;
    let parsed = war3::mapload::parse_w3e_terrain(&w3e).ok()?;
    let data = TerrainRenderData::from_w3e(&parsed, w3e.len()).ok()?;
    Some((data, sha256(&w3e)))
}

fn asset_flow() -> Option<AssetFlow> {
    let paths = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
        .iter()
        .map(|n| Path::new(CORPUS).join(n))
        .collect::<Vec<_>>();
    if paths.iter().any(|p| !p.exists()) {
        eprintln!(
            "SKIP_ENV: 基准 MPQ 级联不完整：{}",
            Path::new(CORPUS).display()
        );
        return None;
    }
    match AssetFlow::open(&paths) {
        Ok(f) => Some(f),
        Err(e) => {
            eprintln!("SKIP_ENV: MPQ 级联打开失败：{e}");
            None
        }
    }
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
            let info = adapter.get_info();
            assert_eq!(
                info.device_type,
                wgpu::DeviceType::Cpu,
                "要求 WARP 软件适配器"
            );
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("SKIP_ENV: geoset oracle WARP 测试空转绿（{e:?}）");
            None
        }
    }
}

fn clear_color() -> wgpu::Color {
    wgpu::Color {
        r: f64::from(CLEAR[0]) / 255.0,
        g: f64::from(CLEAR[1]) / 255.0,
        b: f64::from(CLEAR[2]) / 255.0,
        a: f64::from(CLEAR[3]) / 255.0,
    }
}

fn opaque_plan() -> GeosetBlendPlan {
    GeosetBlendPlan {
        fmt0: BlendModeE0234::Opaque,
        fmt2: BlendModeE0234::Opaque,
    }
}

fn view_for(origin: [f32; 2]) -> GeosetRasterView {
    GeosetRasterView {
        origin,
        pixels_per_cell: K,
    }
}

fn full_range(geoset: &TerrainGeoset) -> std::ops::Range<usize> {
    0..geoset.emissions.len()
}

/// 声明输入角网格（普通角源；见文件头「未闭合面=声明输入」）。
fn declared_grid(data: &TerrainRenderData) -> (CornerGrid, [f32; 2]) {
    let (cols, rows) = (data.width, data.height);
    let origin = data
        .tail10
        .map(|(a, b)| [f32::from_bits(a), f32::from_bits(b)])
        .expect("v11 原点双 float");
    for o in origin {
        assert_eq!(
            o % CELL_WORLD_UNITS,
            0.0,
            "原点须 128 整数倍（非整倍量化式未证）：{origin:?}"
        );
    }
    let count = data.tileset_ids.len();
    let n = data.tiles.len();
    let mut tile_byte = Vec::with_capacity(n);
    let mut position = Vec::with_capacity(n);
    for (i, t) in data.tiles.iter().enumerate() {
        // FUN_6f733490 装载钳制：`ctx+0xf0 <= nibble`→0；普通角标记 0xe0。
        let nib = if count <= usize::from(t.level_nibble()) {
            0
        } else {
            t.level_nibble()
        };
        tile_byte.push(0xe0 | nib);
        let (x, y) = ((i as u32) % cols, (i as u32) / cols);
        // z=FUN_6f7279d0 param=7 的 flat+level 支（bit1/bit2 残差=Unsupported）。
        let z = f32::from_bits((u32::from(t.ground14()) | 0x22_c000) << 9) - CONST_Z_OFFSET
            + f32::from(t.byte10 & 0xf) * CONST_STEP_128
            + CONST_LAYER_ADDENDUM;
        position.push([
            origin[0] + x as f32 * CELL_WORLD_UNITS,
            origin[1] + y as f32 * CELL_WORLD_UNITS,
            z,
        ]);
    }
    let grid = CornerGrid::new(
        cols,
        rows,
        tile_byte,
        data.tiles.iter().map(|t| t.byte9).collect(),
        data.tiles.iter().map(|t| t.byte10).collect(),
        position,
        vec![[0.0, 0.0, 1.0]; n],
    )
    .expect("声明角网格");
    (grid, origin)
}

fn declared_tiles(data: &TerrainRenderData, variant_flag: &[bool]) -> Vec<GroundTileRow> {
    data.tileset_ids
        .iter()
        .enumerate()
        .map(|(i, &id)| GroundTileRow {
            id,
            variant_flag: variant_flag[i],
        })
        .collect()
}

/// 声明输入构建（特殊格=全 false；P=64）。
fn declared_build(grid: &CornerGrid, tiles: &[GroundTileRow]) -> TerrainGeoset {
    let special = vec![false; grid.cell_count()];
    build_terrain_geoset(&GeosetBuildInput {
        grid,
        tiles,
        special_cells: &special,
        uv_shift: 0,
    })
    .expect("声明输入构建")
}

/// 合成 8×8 角点 geoset（同库内单测布局；角 tile 5 ⟺ (x≥4∧y≥3)∨(3,3)；
/// 格 (2,2) 特殊；格边 128、原点 (0,0)；`table_len`=tile 表行长——角
/// tile ≥表长即越界纯色）。
fn synthetic_geoset(table_len: u8) -> TerrainGeoset {
    let (cols, rows) = (8u32, 8u32);
    let mut tile = vec![0xe4u8; 64];
    for y in 3..8 {
        for x in 4..8 {
            tile[(y * cols + x) as usize] = 0xe5;
        }
    }
    tile[(3 * cols + 3) as usize] = 0xe5;
    let mut position = Vec::with_capacity(64);
    for i in 0..64u32 {
        position.push([(i % cols) as f32 * 128.0, (i / cols) as f32 * 128.0, 0.0]);
    }
    let grid = CornerGrid::new(
        cols,
        rows,
        tile,
        vec![1; 64],
        vec![0; 64],
        position,
        vec![[0.0, 0.0, 1.0]; 64],
    )
    .unwrap();
    let tiles: Vec<GroundTileRow> = (0..table_len)
        .map(|i| GroundTileRow {
            id: [b'T', b'0' + i, 0, 0],
            variant_flag: false,
        })
        .collect();
    let mut special = vec![false; 49];
    special[2 * 7 + 2] = true;
    build_terrain_geoset(&GeosetBuildInput {
        grid: &grid,
        tiles: &tiles,
        special_cells: &special,
        uv_shift: 0,
    })
    .unwrap()
}

/// 合成载荷：256×256 逐纹素唯一渐变（槽 4=暖色系、槽 5=冷色系；
/// `alpha_split`=x+y 为偶的纹素 α=128——供 α 档差分）。
fn synthetic_payload(slot: usize, alpha_split: bool) -> TerrainTexturePayload {
    const W: u32 = 256;
    let mut rgba = Vec::with_capacity((W * W * 4) as usize);
    for y in 0..W {
        for x in 0..W {
            let a = if alpha_split && (x + y) % 2 == 0 {
                128
            } else {
                255
            };
            let (r, g, b) = if slot == 4 {
                (x as u8, y as u8, 0x40)
            } else {
                (0xff - x as u8, (y / 2) as u8, 0xc0)
            };
            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }
    TerrainTexturePayload::single_mip(slot, format!("T{slot}"), String::new(), W, W, rgba)
}

fn pixel(frame: &[u8], width: u32, x: usize, y: usize) -> [u8; 4] {
    let i = (y * width as usize + x) * 4;
    [frame[i], frame[i + 1], frame[i + 2], frame[i + 3]]
}

#[test]
fn terrain_vertex_lighting_modulates_texture_and_selects_lights_per_block() {
    use war3::render::model_shading::{EngineLight, LightKind};

    let Some((device, queue)) = warp_device() else {
        return;
    };
    let geoset = synthetic_geoset(6);
    let textures = [4, 5].map(|slot| {
        TerrainTexturePayload::single_mip(slot, String::new(), String::new(), 1, 1, vec![255; 4])
    });
    let view = GeosetRasterView {
        origin: [0.0; 2],
        pixels_per_cell: 8,
    };
    let mut gpu = TerrainGeosetGpu::new(
        &device,
        &queue,
        &geoset,
        wgpu::TextureFormat::Rgba8Unorm,
        &textures,
        &opaque_plan(),
        GeosetSampler::VerificationNearest,
        &view.view_proj(&geoset),
    )
    .unwrap();
    let render = |gpu: &TerrainGeosetGpu| {
        gpu.render_offscreen_rgba8(&device, &queue, &view, clear_color(), full_range(&geoset))
            .unwrap()
    };
    let directional = EngineLight {
        kind: LightKind::Directional,
        enabled: true,
        pos: [0., 0., -1.],
        diffuse: [128. / 255., 0., 64. / 255.],
        diffuse_scale: 1.,
        ambient: [0., 32. / 255., 0.],
        ambient_scale: 1.,
    };
    gpu.write_scene_lights(&queue, Some(&[directional]));
    assert_eq!(pixel(&render(&gpu), 56, 24, 24), [128, 32, 64, 255]);

    let mut lights = vec![
        EngineLight {
            diffuse_scale: 0.,
            ambient_scale: 0.,
            ..directional
        };
        7
    ];
    lights.extend([
        EngineLight {
            kind: LightKind::Point,
            pos: [256., 256., 64.],
            diffuse: [1., 0., 0.],
            ambient: [1., 0., 0.],
            ..directional
        },
        EngineLight {
            kind: LightKind::Point,
            pos: [768., 256., 64.],
            diffuse: [0., 0., 1.],
            ambient: [0., 0., 1.],
            ..directional
        },
    ]);
    gpu.write_scene_lights(&queue, Some(&lights));
    let lit = render(&gpu);
    let left = pixel(&lit, 56, 14, 39);
    let right = pixel(&lit, 56, 45, 39);
    assert!(left[0] > 0 && left[1..] == [0, 0, 255], "{left:?}");
    assert!(
        right[2] > 0 && right[..2] == [0, 0] && right[3] == 255,
        "{right:?}"
    );

    gpu.write_scene_lights(&queue, Some(&[]));
    assert_eq!(pixel(&render(&gpu), 56, 24, 24), [0, 0, 0, 255]);
    gpu.write_scene_lights(&queue, None);
    assert_eq!(pixel(&render(&gpu), 56, 24, 24), [255; 4]);
}

/// 合成 geoset：GPU 全帧==CPU oracle+逐发射隔离+双跑；手算纹素锚。
#[test]
fn synthetic_geoset_gpu_matches_cpu_oracle() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let geoset = synthetic_geoset(6);
    let textures = vec![synthetic_payload(4, false), synthetic_payload(5, false)];
    let view = GeosetRasterView {
        origin: [0.0, 0.0],
        pixels_per_cell: 8,
    };
    let gpu = TerrainGeosetGpu::new(
        &device,
        &queue,
        &geoset,
        wgpu::TextureFormat::Rgba8Unorm,
        &textures,
        &opaque_plan(),
        GeosetSampler::VerificationNearest,
        &view.view_proj(&geoset),
    )
    .unwrap_or_else(|e| panic!("合成管线：{e}"));
    assert_eq!(gpu.emission_count(), 7);
    let run = |r: std::ops::Range<usize>| {
        gpu.render_offscreen_rgba8(&device, &queue, &view, clear_color(), r)
            .unwrap()
    };
    let oracle = |r: std::ops::Range<usize>| {
        geoset_opaque_oracle(&geoset, &textures, &opaque_plan(), &view, r, CLEAR)
            .expect("Opaque 计划 oracle")
    };
    let all = full_range(&geoset);
    let a = run(all.clone());
    assert_eq!(a.len(), 7 * 8 * 7 * 8 * 4);
    assert_eq!(a, oracle(all.clone()), "全帧 GPU==CPU oracle");
    assert_eq!(a, run(all.clone()), "双跑同哈希");
    eprintln!(
        "GEOSET-REPRO synthetic 56x56 emissions=7 frame_sha256={}",
        hex(&sha256(&a))
    );
    // 逐发射隔离对拍（FUN_6f7377b0 单条目形）。
    for e in 0..7 {
        assert_eq!(run(e..e + 1), oracle(e..e + 1), "发射 {e} 隔离");
    }
    // 手算锚（不经 oracle）：格 (0,0) 底 tile 4、F=0xf→四角 UV=(TL,TR,BL,BR)=
    // (193,255)(255,255)(193,193)(255,193)/256；8 像素/格→像素 (0,0) 中心
    // fx=fy=0.0625→纹素 (193+62·0.0625, 255−62·0.0625)=(196.875,251.125)→
    // (196,251)；载荷 4=(x,y,0x40,0xff)。
    assert_eq!(pixel(&a, 56, 0, 0), [196, 251, 0x40, 0xff], "手算纹素锚");
    // 特殊格 (2,2) 不入游程=保持 clear；相邻格不保持。
    assert_eq!(pixel(&a, 56, 2 * 8 + 1, 2 * 8 + 1), CLEAR);
    assert_ne!(pixel(&a, 56, 1, 1), CLEAR);
    // 范围越界=结构化拒。
    assert_eq!(
        gpu.render_offscreen_rgba8(&device, &queue, &view, clear_color(), 0..8)
            .err()
            .expect("范围越界"),
        TerrainGeosetGpuError::DrawRangeExceeded { end: 8, count: 7 }
    );
}

/// 合成 geoset：α 档计划无 CPU oracle；双跑确定；与 Opaque 帧差分非零。
#[test]
fn synthetic_alpha_plan_deterministic_without_oracle() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let geoset = synthetic_geoset(6);
    let textures = vec![synthetic_payload(4, false), synthetic_payload(5, true)];
    let view = GeosetRasterView {
        origin: [0.0, 0.0],
        pixels_per_cell: 8,
    };
    let alpha_plan = GeosetBlendPlan {
        fmt0: BlendModeE0234::Opaque,
        fmt2: BlendModeE0234::Alpha,
    };
    let all = full_range(&geoset);
    assert!(
        geoset_opaque_oracle(&geoset, &textures, &alpha_plan, &view, all.clone(), CLEAR).is_none(),
        "α 档无 CPU oracle"
    );
    let mk = |plan: &GeosetBlendPlan| {
        TerrainGeosetGpu::new(
            &device,
            &queue,
            &geoset,
            wgpu::TextureFormat::Rgba8Unorm,
            &textures,
            plan,
            GeosetSampler::VerificationNearest,
            &view.view_proj(&geoset),
        )
        .unwrap()
    };
    let opaque = mk(&opaque_plan());
    let alpha = mk(&alpha_plan);
    let run = |g: &TerrainGeosetGpu| {
        g.render_offscreen_rgba8(&device, &queue, &view, clear_color(), 0..7)
            .unwrap()
    };
    let a1 = run(&alpha);
    assert_eq!(a1, run(&alpha), "α 档双跑同哈希");
    assert_ne!(
        sha256(&a1),
        sha256(&run(&opaque)),
        "α 档与 Opaque 帧差分非零"
    );
    eprintln!(
        "GEOSET-REPRO synthetic alpha_plan 56x56 frame_sha256={}",
        hex(&sha256(&a1))
    );
}

#[test]
fn terrain_fog_blends_rgb_and_restores_unfogged_draws() {
    use war3::render::model_shading::SceneFog;
    use war3::world_runtime::camera_fog::TerrainFogState;

    let Some((device, queue)) = warp_device() else {
        return;
    };
    let geoset = synthetic_geoset(6);
    let textures = [synthetic_payload(4, true), synthetic_payload(5, true)];
    let view = view_for([0.0, 0.0]);
    let gpu = TerrainGeosetGpu::new(
        &device,
        &queue,
        &geoset,
        wgpu::TextureFormat::Rgba8Unorm,
        &textures,
        &opaque_plan(),
        GeosetSampler::VerificationNearest,
        &view.view_proj(&geoset),
    )
    .unwrap();
    let draw = |fog| {
        gpu.write_scene_fog(&queue, fog);
        gpu.render_offscreen_rgba8(&device, &queue, &view, clear_color(), full_range(&geoset))
            .unwrap()
    };
    let dry = draw(None);
    let mut state = TerrainFogState::default();
    for mode in 0..=2 {
        state.set_ex(mode, 0.0, 2.0, 0.5, 0.2, 0.4, 0.6);
        let fog = SceneFog::from_terrain_state(&state).expect("supported mode");
        let fogged = draw(Some(fog));
        let factor = fog.factor(1.0);
        let mut covered = 0;
        for (base, actual) in dry.chunks_exact(4).zip(fogged.chunks_exact(4)) {
            if base == CLEAR {
                assert_eq!(actual, base, "fog leaves the clear region alone");
                continue;
            }
            covered += 1;
            for channel in 0..3 {
                let expected =
                    factor * f32::from(base[channel]) + (1.0 - factor) * fog.color[channel] * 255.0;
                assert!(actual[channel].abs_diff(expected.round() as u8) <= 1);
            }
            assert_eq!(actual[3], base[3]);
        }
        assert!(covered > 0);
    }
    assert_eq!(draw(None), dry);
    state.style = -1;
    assert!(SceneFog::from_terrain_state(&state).is_none());
}

/// 非不透明档 alpha test（`FUN_6f0eb230`：`GL_ALPHA_TEST`＋`GL_GEQUAL`
/// `ALPHAREF[fmt]`，fmt=2→4/255）：fmt=2 发射纹理 α=3/255 被片元 discard
/// （帧逐字节==α=0 帧）；α=4/255 过阈进入混合（帧≠α=3 帧）。
#[test]
fn synthetic_alpha_plan_discards_below_four_255() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let geoset = synthetic_geoset(6);
    let target = geoset
        .emissions
        .iter()
        .find(|e| e.fmt == 2)
        .and_then(|e| match e.texture {
            CellTexture::Tile(t) => Some(usize::from(t)),
            CellTexture::PureColor => None,
        })
        .expect("合成 geoset 含 fmt=2 tile 发射");
    let view = GeosetRasterView {
        origin: [0.0, 0.0],
        pixels_per_cell: 8,
    };
    let alpha_plan = GeosetBlendPlan {
        fmt0: BlendModeE0234::Opaque,
        fmt2: BlendModeE0234::Alpha,
    };
    let render = |alpha: u8| {
        let textures: Vec<TerrainTexturePayload> = [4usize, 5]
            .into_iter()
            .map(|slot| {
                let mut p = synthetic_payload(slot, false);
                if slot == target {
                    for px in p.rgba.chunks_exact_mut(4) {
                        px[3] = alpha;
                    }
                }
                p
            })
            .collect();
        let gpu = TerrainGeosetGpu::new(
            &device,
            &queue,
            &geoset,
            wgpu::TextureFormat::Rgba8Unorm,
            &textures,
            &alpha_plan,
            GeosetSampler::VerificationNearest,
            &view.view_proj(&geoset),
        )
        .unwrap();
        gpu.render_offscreen_rgba8(&device, &queue, &view, clear_color(), 0..7)
            .unwrap()
    };
    // 不透明档（fmt0）忽略 α 混合但原样写出纹理 α 通道 ⇒ 只比 RGB：
    // discard 时 fmt=2 发射对 RGB 零贡献（α=3 与 α=0 同帧），过阈才混合。
    let rgb =
        |f: &[u8]| -> Vec<[u8; 3]> { f.chunks_exact(4).map(|p| [p[0], p[1], p[2]]).collect() };
    let a0 = rgb(&render(0));
    let a3 = rgb(&render(3));
    let a4 = rgb(&render(4));
    assert_eq!(
        a3, a0,
        "α=3/255 低于 4/255 阈值：discard ⇒ RGB 与 α=0 帧一致"
    );
    assert_ne!(a4, a3, "α=4/255 达阈值：进入 α 混合（RGB 变化）");
}

#[test]
fn world_camera_culls_only_cliff_back_faces() {
    use war3::render::model3d::{look_at_d3d_z_up, mat_mul, ndc_z_unit_range, perspective_e0295};
    use war3::render::terrain_geoset::SlotGeoset;

    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut geoset = synthetic_geoset(6);
    let mut emission = geoset.emissions[0];
    emission.fmt = 2;
    emission.texture = CellTexture::Tile(4);
    emission.vertex_count = 3;
    emission.index_count = 3;
    emission.cull_back_faces_in_world = true;
    geoset.emissions.clear();
    for indices in [vec![0, 1, 2], vec![0, 2, 1]] {
        emission.slot = geoset.slots.len() as u32;
        geoset.slots.push(SlotGeoset {
            positions: vec![[-64.0, -48.0, 0.0], [64.0, -48.0, 0.0], [0.0, 64.0, 48.0]],
            normals: vec![[0.0, 0.0, 1.0]; 3],
            uvs: vec![[0.5, 0.5]; 3],
            indices,
        });
        geoset.emissions.push(emission);
    }
    // 相同 fmt 和反向索引，普通地面保留双面绘制。
    emission.cull_back_faces_in_world = false;
    geoset.emissions.push(emission);

    let view = GeosetRasterView {
        origin: [0.0, 0.0],
        pixels_per_cell: 8,
    };
    let matrix = ndc_z_unit_range(&mat_mul(
        &perspective_e0295(1.22, 1.0, 10.0, 1000.0),
        &look_at_d3d_z_up([0.0, -300.0, 220.0], [0.0, 0.0, 16.0]),
    ));
    let mut gpu = TerrainGeosetGpu::new(
        &device,
        &queue,
        &geoset,
        wgpu::TextureFormat::Rgba8Unorm,
        &[synthetic_payload(4, false)],
        &GeosetBlendPlan::e0300_o(),
        GeosetSampler::VerificationNearest,
        &matrix,
    )
    .unwrap();
    let render = |gpu: &TerrainGeosetGpu, range| {
        gpu.render_offscreen_rgba8(&device, &queue, &view, clear_color(), range)
            .unwrap()
    };
    let clear = render(&gpu, 0..0);
    assert_ne!(render(&gpu, 1..2), clear, "验证路径双面绘制");
    gpu.write_world_view_proj(&queue, &matrix);
    assert_ne!(render(&gpu, 0..1), clear, "正面可见");
    assert_eq!(render(&gpu, 1..2), clear, "背面不写色");
    assert_ne!(render(&gpu, 1..3), clear, "同 fmt 切回普通地面管线");
}

/// GPU 构造错误面：缺纹理载荷/槽号重复/载荷不自洽/纯色未决。
#[test]
fn gpu_construction_error_faces() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let view = GeosetRasterView {
        origin: [0.0, 0.0],
        pixels_per_cell: K,
    };
    let mk = |geoset: &TerrainGeoset, textures: &[TerrainTexturePayload]| {
        TerrainGeosetGpu::new(
            &device,
            &queue,
            geoset,
            wgpu::TextureFormat::Rgba8Unorm,
            textures,
            &opaque_plan(),
            GeosetSampler::VerificationNearest,
            &view.view_proj(geoset),
        )
    };
    let geoset = synthetic_geoset(6);
    assert_eq!(
        mk(&geoset, &[]).err().expect("缺纹理"),
        TerrainGeosetGpuError::TextureMissing {
            emission: 0,
            tile: 4
        }
    );
    let dup = vec![synthetic_payload(4, false), synthetic_payload(4, false)];
    assert_eq!(
        mk(&geoset, &dup).err().expect("槽号重复"),
        TerrainGeosetGpuError::TextureSlotMismatch { index: 1, slot: 4 }
    );
    let mut bad = synthetic_payload(4, false);
    bad.rgba.truncate(10);
    // tile 5 载荷在场（缺纹理检先于尺寸检）。
    let partial = vec![bad, synthetic_payload(5, false)];
    assert_eq!(
        mk(&geoset, &partial).err().expect("载荷不自洽"),
        TerrainGeosetGpuError::TextureSizeInvalid {
            index: 0,
            slot: 4,
            width: 256,
            height: 256,
            bytes: 10
        }
    );
    // 纯色未决：tile 表仅 0..3→角 tile 4/5 越界→CellTexture::PureColor。
    let pure = synthetic_geoset(4);
    assert!(pure
        .emissions
        .iter()
        .all(|e| e.texture == war3::render::terrain_geoset::CellTexture::PureColor));
    assert_eq!(
        mk(&pure, &[synthetic_payload(4, false)])
            .err()
            .expect("纯色未决"),
        TerrainGeosetGpuError::PureColorTextureUnresolved { emission: 0 }
    );
}

/// frame3d 合帧+读回（`encode_frame`→copy_texture_to_buffer）。
fn compose_and_read(
    f3d: &mut Frame3d,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    width: u32,
    height: u32,
    terrain: TerrainLayer<'_>,
    camera: Option<&TerrainCameraFrame>,
) -> Result<(Vec<u8>, war3::render::frame3d::FrameOutcome), Frame3dError> {
    compose_and_read_full(
        f3d, device, queue, width, height, terrain, camera, None, None, None,
    )
}

#[allow(clippy::too_many_arguments)]
fn compose_and_read_with_clip(
    f3d: &mut Frame3d,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    width: u32,
    height: u32,
    terrain: TerrainLayer<'_>,
    camera: Option<&TerrainCameraFrame>,
    clip: Option<&[f32; 16]>,
) -> Result<(Vec<u8>, war3::render::frame3d::FrameOutcome), Frame3dError> {
    compose_and_read_full(
        f3d, device, queue, width, height, terrain, camera, clip, None, None,
    )
}

/// frame3d 合帧+读回（世界模型层在场版；其余同 [`compose_and_read`]）。
fn compose_and_read_world(
    f3d: &mut Frame3d,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    width: u32,
    height: u32,
    terrain: TerrainLayer<'_>,
    world_models: WorldModels<'_>,
) -> Result<(Vec<u8>, war3::render::frame3d::FrameOutcome), Frame3dError> {
    compose_and_read_full(
        f3d,
        device,
        queue,
        width,
        height,
        terrain,
        None,
        None,
        Some(world_models),
        None,
    )
}

#[allow(clippy::too_many_arguments)]
fn compose_and_read_full(
    f3d: &mut Frame3d,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    width: u32,
    height: u32,
    terrain: TerrainLayer<'_>,
    camera: Option<&TerrainCameraFrame>,
    clip: Option<&[f32; 16]>,
    world_models: Option<WorldModels<'_>>,
    splats: Option<war3::render::frame_splat::SplatFrame<'_>>,
) -> Result<(Vec<u8>, war3::render::frame3d::FrameOutcome), Frame3dError> {
    let empty = DrawList {
        quads: vec![],
        textures: vec![],
        texture_flags: vec![],
        texture_modes: Vec::new(),
    };
    let no_tex: Vec<wgpu::Texture> = Vec::new();
    let frame = RenderFrame {
        terrain,
        model: ModelSlot::Absent,
        world_models,
        model_anim_ms: None,
        hud: &empty,
        hud_textures: &no_tex,
        camera,
        splats,
    };
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("geoset-frame3d-target"),
        size: wgpu::Extent3d {
            width,
            height,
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
    let (mut encoder, outcome) = if clip.is_some() {
        let outcome =
            f3d.render_windowed_world(device, queue, &view, frame, clear_color(), &[], clip)?;
        (device.create_command_encoder(&Default::default()), outcome)
    } else {
        f3d.encode_frame(device, queue, &view, frame, clear_color())?
    };
    let padded = (width * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("geoset-frame3d-readback"),
        size: padded as u64 * height as u64,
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
                bytes_per_row: Some(padded),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| ());
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("WARP poll");
    let data = slice.get_mapped_range().expect("读回映射");
    let mut out = Vec::with_capacity((width * height * 4) as usize);
    for row in 0..height as usize {
        let start = row * padded as usize;
        out.extend_from_slice(&data[start..start + (width * 4) as usize]);
    }
    drop(data);
    readback.unmap();
    Ok((out, outcome))
}

#[test]
fn water_vertex_lighting_preserves_alpha_and_respects_lighting_flag() {
    use war3::render::model_shading::{EngineLight, LightKind};
    use war3::render::terrain_water_geom::WaterBlockSlot;
    use war3::render::terrain_water_gpu::TerrainWaterGpu;

    let Some((device, queue)) = warp_device() else {
        return;
    };
    let geoset = synthetic_geoset(6);
    let vp = GeosetRasterView {
        origin: [0.0; 2],
        pixels_per_cell: 8,
    }
    .view_proj(&geoset);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let ground = TerrainGeosetGpu::new(
        &device,
        &queue,
        &geoset,
        format,
        &[synthetic_payload(4, false), synthetic_payload(5, false)],
        &opaque_plan(),
        GeosetSampler::VerificationNearest,
        &vp,
    )
    .unwrap();
    let mut water = TerrainWaterGpu::new(
        &device,
        &queue,
        &vp,
        format,
        &[WaterBlockSlot {
            layer_idx: 0,
            positions: vec![
                [0.0, 0.0, 0.0],
                [512.0, 0.0, 0.0],
                [0.0, 512.0, 0.0],
                [512.0, 512.0, 0.0],
            ],
            uvs: vec![[0.0; 2]; 4],
            colors: vec![0x804080c0; 4],
            indices: vec![0, 1, 2, 2, 1, 3],
        }],
        BlendModeE0234::Opaque,
        &[(&[255, 255, 128, 255], 1, 1)],
        None,
    )
    .unwrap();
    let mut f3d = Frame3d::new(&device, &queue, format);
    let mut sample = |water: &TerrainWaterGpu| {
        let (frame, _) = compose_and_read_with_clip(
            &mut f3d,
            &device,
            &queue,
            56,
            56,
            TerrainLayer::Geoset {
                ground: &ground,
                overlay: None,
                projection: None,
                water: Some(water),
            },
            None,
            None,
        )
        .unwrap();
        pixel(&frame, 56, 16, 16)
    };
    let mut light = EngineLight {
        enabled: true,
        kind: LightKind::Directional,
        pos: [0.0, 0.0, -1.0],
        diffuse: [0.5, 0.0, 0.5],
        diffuse_scale: 1.0,
        ambient: [0.0, 0.25, 0.0],
        ambient_scale: 1.0,
    };
    water.write_scene_lights(&queue, Some(&[light]));
    // The water texture decodes sRGB. Blue 128 samples as ~0.216 in linear space.
    assert_eq!(sample(&water), [64, 128, 41, 128]);
    water.enable_lighting(&[[256.0, 256.0, 0.0]]);
    water.write_scene_lights(&queue, Some(&[light]));
    assert_eq!(sample(&water), [32, 32, 21, 128]);
    light.pos[2] = 1.0;
    water.write_scene_lights(&queue, Some(&[light]));
    assert_eq!(sample(&water), [0, 32, 0, 128]);
    water.write_scene_lights(&queue, None);
    assert_eq!(sample(&water), [64, 128, 41, 128]);
}

/// E-0268 / E-0300: move the camera between two sides of the terrain and
/// verify that clipping the non-overlapping ground and water is lossless.
#[test]
fn windowed_visibility_keeps_ground_and_water_pixels() {
    use war3::mapload::w3e::W3eTileV11;
    use war3::render::frame_splat::SplatFrame;
    use war3::render::splat_draw::SplatColorInputs;
    use war3::render::splat_pass::SplatGpuInputs;
    use war3::render::terrain_cliff_band::CliffBand;
    use war3::render::terrain_cliff_fallback::{
        FallbackRegistry, CLASS_MARKER_2, CLASS_SELECTION_CIRCLE, CLASS_UBERSPLAT, SLOT_GATE_40,
        SLOT_VISIBLE,
    };
    use war3::render::terrain_cliff_model::TextureKey;
    use war3::render::terrain_cliff_shadow::CTX_FLAGS_CTOR;
    use war3::render::terrain_normal::CornerRecordLoad;
    use war3::render::terrain_shadow_projection::{
        build_terrain_shadow_projection_plan, ShadowMaskBlock, ShadowMaskSource,
        ShadowProjectionGpu,
    };
    use war3::render::terrain_water_geom::WaterBlockSlot;
    use war3::render::terrain_water_gpu::TerrainWaterGpu;

    let Some((device, queue)) = warp_device() else {
        return;
    };
    let geoset = synthetic_geoset(6);
    let view = GeosetRasterView {
        origin: [0.0, 0.0],
        pixels_per_cell: 8,
    };
    let mut vp = view.view_proj(&geoset);
    vp[0] *= 4.0;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let ground = TerrainGeosetGpu::new(
        &device,
        &queue,
        &geoset,
        format,
        &[synthetic_payload(4, false), synthetic_payload(5, false)],
        &opaque_plan(),
        GeosetSampler::VerificationNearest,
        &vp,
    )
    .unwrap();
    let water_slot = |x: f32| WaterBlockSlot {
        layer_idx: 0,
        positions: vec![
            [x, 0.0, 0.0],
            [x + 128.0, 0.0, 0.0],
            [x, 128.0, 0.0],
            [x + 128.0, 128.0, 0.0],
        ],
        uvs: vec![[0.0, 0.0]; 4],
        colors: vec![0xff00ffff; 4],
        indices: vec![0, 1, 2, 2, 1, 3],
    };
    let water = TerrainWaterGpu::new(
        &device,
        &queue,
        &vp,
        format,
        &[water_slot(0.0), water_slot(768.0)],
        BlendModeE0234::Alpha,
        &[(&[255; 4], 1, 1)],
        None,
    )
    .unwrap();
    let mut f3d = Frame3d::new(&device, &queue, format);
    let mut run = |clip, with_water: bool| {
        compose_and_read_with_clip(
            &mut f3d,
            &device,
            &queue,
            56,
            56,
            TerrainLayer::Geoset {
                ground: &ground,
                overlay: None,
                projection: None,
                water: with_water.then_some(&water),
            },
            None,
            clip,
        )
        .unwrap()
        .0
    };
    let left = vp;
    let mut right = left;
    right[12] -= 6.0;
    for matrix in [&left, &right] {
        ground.write_view_proj(&queue, matrix);
        water.write_view_proj(&queue, matrix);
        let full = run(None, true);
        assert_eq!(full, run(Some(matrix), true));
        assert_ne!(full, run(None, false), "测试窗口内确有水面像素");
    }

    let band = CliffBand {
        blocks: Vec::new(),
        stats: Default::default(),
        issues: Vec::new(),
        type_textures: Default::default(),
    };
    let tile = W3eTileV11 { short_a: 8192, short_b: 0, flag_byte: 0, byte9: 0, byte10: 0 };
    let records: Vec<_> = (0..64)
        .map(|i| CornerRecordLoad::from_w3e(i, 8, &tile, (0.0, 0.0)))
        .collect();
    let plan = build_terrain_shadow_projection_plan(
        &band, &records, &[0.0; 64], &[[0.0, 0.0, 1.0]; 64], 8, 16, CTX_FLAGS_CTOR, 0,
    )
    .unwrap();
    let mask = [240, 32, 128, 255];
    let masks = ShadowMaskSource::Provided(plan.blocks.iter().map(|block| ShadowMaskBlock {
        block: block.mask_index as u32,
        pixels: mask.repeat(16 * 16),
    }).collect());
    let mut matrix = left;
    matrix[5] = -matrix[5];
    matrix[13] = -matrix[13];
    matrix[14] = 0.25;
    ground.write_view_proj(&queue, &matrix);
    water.write_view_proj(&queue, &matrix);
    let projection = ShadowProjectionGpu::new(
        &device, &queue, &band, &plan, &masks, format, &matrix, 0,
    )
    .unwrap();
    let mut render = |project: bool, with_water: bool, splats| {
        compose_and_read_full(
            &mut f3d, &device, &queue, 56, 56,
            TerrainLayer::Geoset {
                ground: &ground,
                overlay: None,
                projection: project.then_some(&projection),
                water: with_water.then_some(&water),
            },
            None, Some(&matrix), None, splats,
        )
        .unwrap()
    };
    let (base, _) = render(false, false, None);
    let (projected, _) = render(true, false, None);
    let (water_only, _) = render(false, true, None);
    let (combined, _) = render(true, true, None);
    let offset = (52 * 56 + 12) * 4;
    assert_ne!(base[offset..offset + 4], mask);
    assert_eq!(projected[offset..offset + 4], mask, "同深度投影通过");
    assert_ne!(water_only[offset..offset + 4], base[offset..offset + 4]);
    assert_eq!(combined[offset..offset + 4], water_only[offset..offset + 4]);
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("projected-surface-white"),
        size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    war3::render::quad::write_rgba8_mips(&device, &queue, &tex, 1, 1, &[(0, &[255; 4])]);
    let textures = [(TextureKey::Path("white.blp".into()), &tex)];
    let mut registry = FallbackRegistry::new();
    for (class, x0, x1, color) in [
        (CLASS_UBERSPLAT, 0.0, 224.0, 0xffff_ffff),
        (CLASS_MARKER_2, 128.0, 192.0, 0xff00_ff00),
        (CLASS_SELECTION_CIRCLE, 64.0, 128.0, 0xff00_0080),
    ] {
        let slot = registry.create_slot(
            class, "white.blp", [x1 - x0, 128.0], [0.0; 2], [x0, 0.0, 0.0],
            &mut |file, _| Some(TextureKey::Path(file.into())),
        ).unwrap();
        let slot = registry.slot_mut(slot).unwrap();
        slot.flags |= SLOT_VISIBLE | SLOT_GATE_40;
        slot.color = color;
        slot.positions = vec![[x0, 0.0, 0.0], [x1, 0.0, 0.0], [x0, 128.0, 0.0], [x1, 128.0, 0.0]];
        slot.normals = vec![[0.0, 0.0, 1.0]; 4];
        slot.uvs = vec![[0.0; 2]; 4];
        slot.vertex_colors = vec![color; 4];
        slot.indices = vec![0, 1, 2, 2, 1, 3];
        slot.vertex_count = 4;
        slot.index_count = 6;
    }
    let splats = || Some(SplatFrame {
        registry: &registry,
        load_flag: false,
        ubersplat_gate: true,
        shadow_fallback_gate: false,
        class3_enabled: false,
        single_slot: None,
        single_slot_enabled: false,
        colors: SplatColorInputs::LOCAL_MISCDATA,
        gpu: Some(SplatGpuInputs {
            view_proj: matrix,
            textures: &textures,
            fog: None,
            lights: &[],
            light_origin: [0.0; 3],
        }),
    });
    let (plain, outcome) = render(false, false, splats());
    assert_eq!(outcome.splat_gpu_draws, 3);
    assert_eq!(plain[offset..offset + 4], [0, 0, 0, 255], "无灯 UberSplat");
    let (ordered, outcome) = render(true, false, splats());
    assert_eq!(outcome.splat_gpu_draws, 3);
    assert_eq!(ordered[offset..offset + 4], mask, "投影覆盖 UberSplat");
    let marker = (52 * 56 + 36) * 4;
    assert_eq!(ordered[marker..marker + 4], [0, 255, 0, 255], "地面标记覆盖投影");
    let (ordered_with_water, _) = render(true, true, splats());
    let selection = (52 * 56 + 24) * 4;
    assert_eq!(ordered_with_water[selection..selection + 4], [0, 0, 128, 255], "选圈覆盖水面");

    let mut behind = matrix;
    behind[14] = 0.5;
    projection.write_view_proj(&queue, &behind);
    assert_eq!(render(true, false, None).0, base, "地形深度遮挡后方投影");
}

/// frame3d `TerrainLayer::Geoset`：合帧==独立离屏==oracle；覆盖层叠于其上
/// （E-0268 面②四段序 ①→③）；结构化拒（帧相机/格式失配）。
#[test]
fn frame3d_geoset_layer_composite_and_overlay_order() {
    use war3::render::terrain_overlay::{
        OverlayBucketTexture, OverlayCornerSources, OverlayCoverage, OverlaySubgrid,
        OverlayTexturePlan, TerrainOverlayMesh,
    };
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let geoset = synthetic_geoset(6);
    let textures = vec![synthetic_payload(4, false), synthetic_payload(5, false)];
    let view = GeosetRasterView {
        origin: [0.0, 0.0],
        pixels_per_cell: 8,
    };
    let vp = view.view_proj(&geoset);
    let gpu = TerrainGeosetGpu::new(
        &device,
        &queue,
        &geoset,
        wgpu::TextureFormat::Rgba8Unorm,
        &textures,
        &opaque_plan(),
        GeosetSampler::VerificationNearest,
        &vp,
    )
    .unwrap();
    let standalone = gpu
        .render_offscreen_rgba8(&device, &queue, &view, clear_color(), full_range(&geoset))
        .unwrap();
    let oracle = geoset_opaque_oracle(
        &geoset,
        &textures,
        &opaque_plan(),
        &view,
        full_range(&geoset),
        CLEAR,
    )
    .unwrap();
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    // ① 仅地面游程带：合帧==独立离屏==oracle。
    let (frame, outcome) = compose_and_read(
        &mut f3d,
        &device,
        &queue,
        56,
        56,
        TerrainLayer::Geoset {
            projection: None,
            water: None,
            ground: &gpu,
            overlay: None,
        },
        None,
    )
    .unwrap();
    assert!(outcome.terrain_drawn && outcome.terrain_textured);
    assert_eq!(frame, standalone, "合帧==独立离屏");
    assert_eq!(frame, oracle, "合帧==CPU oracle");
    // ② 覆盖层叠于其上：7×7 子格棋盘（偶格桶 4=纯色 [0,0,0,0x40]）。
    let subgrid = OverlaySubgrid {
        width: 7,
        height: 7,
    };
    let bytes: Vec<u8> = (0..49)
        .map(|i| if (i % 7 + i / 7) % 2 == 0 { 0x01 } else { 0x00 })
        .collect();
    let coverage = OverlayCoverage {
        bytes,
        alternate: false,
        dirty_version: false,
    };
    let corners = OverlayCornerSources {
        z: &vec![0.0; 64],
        attrs: &vec![[0u8; 12]; 64],
    };
    let mesh = TerrainOverlayMesh::build_subgrid(subgrid, &coverage, &corners).unwrap();
    let mut buckets = [None; OVERLAY_BUCKET_COUNT];
    buckets[4] = Some(OverlayBucketTexture::PureColor { class: 0 });
    let plan = OverlayTexturePlan::new(buckets);
    let overlay = TerrainOverlayGpu::new(
        &device,
        &queue,
        &mesh,
        wgpu::TextureFormat::Rgba8Unorm,
        &plan,
        &[],
        0x4e,
    )
    .unwrap();
    let (stacked, _) = compose_and_read(
        &mut f3d,
        &device,
        &queue,
        56,
        56,
        TerrainLayer::Geoset {
            projection: None,
            water: None,
            ground: &gpu,
            overlay: Some(&overlay),
        },
        None,
    )
    .unwrap();
    assert_ne!(stacked, frame, "覆盖层在场改变帧");
    let overlay_color = OverlayTexturePlan::pure_color_rgba(4, 0).unwrap();
    assert_eq!(overlay_color, [0x00, 0x00, 0x00, 0x40]);
    for y in 0..56usize {
        for x in 0..56usize {
            let p = pixel(&stacked, 56, x, y);
            if (x / 8 + y / 8) % 2 == 0 {
                // E-0299 桶纹理 mode 2。黑色源 Alpha=64，合帧保留地面的 191/255。
                let mut expected =
                    pixel(&frame, 56, x, y).map(|v| ((u16::from(v) * 191 + 127) / 255) as u8);
                expected[3] += overlay_color[3];
                assert_eq!(p, expected, "桶格混合@{x},{y}");
            } else {
                assert_eq!(p, pixel(&frame, 56, x, y), "SKIP 格=游程带纹素@{x},{y}");
            }
        }
    }
    // ③ 结构化拒：帧相机（矩阵承载面不混装）。
    let cam = TerrainCameraFrame {
        view_proj: [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
        world_origin: [0.0, 0.0],
        world_scale: 128.0,
    };
    assert_eq!(
        compose_and_read(
            &mut f3d,
            &device,
            &queue,
            56,
            56,
            TerrainLayer::Geoset {
                projection: None,
                water: None,
                ground: &gpu,
                overlay: None,
            },
            Some(&cam)
        )
        .unwrap_err(),
        Frame3dError::TerrainGeosetCameraUnsupported
    );
    // ④ 格式失配：游程带管线 Bgra8Unorm≠帧 Rgba8Unorm。
    let bgra = TerrainGeosetGpu::new(
        &device,
        &queue,
        &geoset,
        wgpu::TextureFormat::Bgra8Unorm,
        &textures,
        &opaque_plan(),
        GeosetSampler::VerificationNearest,
        &vp,
    )
    .unwrap();
    assert_eq!(
        compose_and_read(
            &mut f3d,
            &device,
            &queue,
            56,
            56,
            TerrainLayer::Geoset {
                projection: None,
                water: None,
                ground: &bgra,
                overlay: None
            },
            None
        )
        .unwrap_err(),
        Frame3dError::LayerFormatMismatch {
            layer: FrameLayer::Terrain,
            pipeline: wgpu::TextureFormat::Bgra8Unorm,
            frame: wgpu::TextureFormat::Rgba8Unorm
        }
    );
}

/// E-0300 J6 勘误与 E-0252。真实地图同一格的宽草地底层和方形砖路过渡层。
#[test]
fn dota_brick_edge_uses_left_column_mask_over_wide_grass() {
    let map = Path::new(CORPUS).join("../DotA v6.83d.w3x");
    if !map.is_file() || !Path::new(CORPUS).join("war3.mpq").is_file() {
        eprintln!("SKIP_ENV: 缺 DotA 或安装档");
        return;
    }
    let (data, digest) = load_terrain(&map).expect("DotA w3e");
    assert_eq!(
        hex(&digest),
        "bdbe648a3df4873e4ffb5677ebf651f4f97420fe83f8a79dd6868defe00ae3e7"
    );
    let mut flow = asset_flow().expect("安装档");
    let textures = TerrainTextureAssembly::from_reader(&data, &mut |n| flow.read_asset(n));
    assert!(textures.is_complete(), "{:?}", textures.errors());
    let payloads = textures.uploadable();
    let flags: Vec<_> = payloads.iter().map(|p| p.width > p.height).collect();
    let (grid, _) = declared_grid(&data);
    let geo = declared_build(&grid, &declared_tiles(&data, &flags));
    let block = geo
        .blocks
        .iter()
        .find(|b| (b.col, b.row) == (15, 2))
        .unwrap();
    let mut layers = Vec::new();
    for entry in &block.entries {
        if let Some(i) = entry.cells.iter().position(|&xy| xy == (63, 9)) {
            let p = &payloads[entry.tile_no as usize];
            let uv = &geo.slots[entry.slot as usize].uvs[4 * i..4 * i + 4];
            layers.push((p.tile_id.as_str(), uv[0], uv[3]));
        }
    }
    // 行序 [6,3,6,3]，byte9=6。草地 F=0x306，砖路 F=2|8，V 顶点序 1→0。
    assert_eq!(
        layers,
        [
            (
                "Cgrs",
                [385.0 / 512.0, 127.0 / 256.0],
                [447.0 / 512.0, 65.0 / 256.0]
            ),
            (
                "Zbks",
                [129.0 / 256.0, 191.0 / 256.0],
                [191.0 / 256.0, 129.0 / 256.0]
            ),
        ]
    );
}

/// 三图声明输入：结构锚+GPU==oracle（A/B 两套变体旗）+抽样隔离+双跑+跨图互异。
#[test]
fn three_maps_declared_inputs_oracle() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let Some(mut flow) = asset_flow() else {
        return;
    };
    let mut hashes_a: Vec<[u8; 32]> = Vec::new();
    for m in MAPS {
        let Some(map) = map_file(m.name, "declared") else {
            eprintln!("skip-with-reason: {} 提取失败", m.name);
            return;
        };
        let Some((data, w3e_sha)) = load_terrain(&map) else {
            let _ = std::fs::remove_file(&map);
            eprintln!("skip-with-reason: {} w3e 装载失败", m.name);
            return;
        };
        // 资源锚：BootyBay w3e sha256=E-0249 在档钉值（131116B）。
        if m.name == "(2)BootyBay.w3m" {
            assert_eq!(
                hex(&w3e_sha),
                "3e7529c3d633ff6f55fb50c9dd0b8583e5ac89945c32d56882f74f695e62900d",
                "BootyBay war3map.w3e 源哈希（E-0249）"
            );
            assert_eq!(data.source_len, 131116);
        }
        let asm = TerrainTextureAssembly::from_reader(&data, &mut |n| flow.read_asset(n));
        let _ = std::fs::remove_file(&map);
        assert!(
            asm.is_complete(),
            "{} tileset 装载完整：{:?}",
            m.name,
            asm.errors()
        );
        let payloads = asm.uploadable();
        assert_eq!(payloads.len(), data.tileset_ids.len());
        assert_eq!(
            payloads.iter().filter(|p| p.width == 512).count(),
            m.wide_textures,
            "{} 512 宽纹理数（资源形态锚）",
            m.name
        );
        let (grid, origin) = declared_grid(&data);
        assert_eq!((grid.cols, grid.rows), (m.cols, m.rows));
        let (block_cols, block_rows) = block_grid(grid.cols, grid.rows);
        assert_eq!(block_cols * block_rows, m.blocks, "{} 块数", m.name);
        // 结构锚（仅依赖角 tile 号=钳后 nibble、特殊格=∅）：层数直方图与
        // 水格数（FUN_6f72cf30 闭合面）。
        let (cx, cy) = (grid.cols - 1, grid.rows - 1);
        let mut hist = [0usize; 4];
        let mut water = 0usize;
        for y in 0..cy {
            for x in 0..cx {
                let corner = |px: u32, py: u32| {
                    corner_tile_number(grid.tile_byte[grid.corner(px, py).unwrap()])
                };
                let mut sorted = vec![
                    corner(x, y),
                    corner(x + 1, y),
                    corner(x, y + 1),
                    corner(x + 1, y + 1),
                ];
                sorted.sort_unstable();
                sorted.dedup();
                hist[sorted.len() - 1] += 1;
                if cell_is_water(&grid, x, y) {
                    water += 1;
                }
            }
        }
        assert_eq!(hist, m.layer_hist, "{} 层数直方图", m.name);
        assert_eq!(water, m.water_cells, "{} 水格数", m.name);
        let items: usize = hist.iter().enumerate().map(|(i, &n)| n * (i + 1)).sum();
        let view = view_for(origin);
        let flags_a = vec![false; payloads.len()];
        let flags_b: Vec<bool> = payloads.iter().map(|p| p.width == 512).collect();
        let mut frames: Vec<Vec<u8>> = Vec::new();
        for (tag, flags) in [("A", &flags_a), ("B", &flags_b)] {
            let geoset = declared_build(&grid, &declared_tiles(&data, flags));
            assert_eq!(geoset.blocks.len() as u32, m.blocks);
            let built: usize = geoset
                .blocks
                .iter()
                .map(|b| b.entries.iter().map(|e| e.cells.len()).sum::<usize>())
                .sum();
            assert_eq!(built, items, "{} CellInfo 总数（变体旗 {tag}）", m.name);
            let gpu = TerrainGeosetGpu::new(
                &device,
                &queue,
                &geoset,
                wgpu::TextureFormat::Rgba8Unorm,
                &payloads,
                &opaque_plan(),
                GeosetSampler::VerificationNearest,
                &view.view_proj(&geoset),
            )
            .unwrap_or_else(|e| panic!("{} 管线（变体旗 {tag}）：{e}", m.name));
            let (w, h) = view.target_size(&geoset);
            let all = full_range(&geoset);
            let run = |r: std::ops::Range<usize>| {
                gpu.render_offscreen_rgba8(&device, &queue, &view, clear_color(), r)
                    .unwrap()
            };
            let oracle = |r: std::ops::Range<usize>| {
                geoset_opaque_oracle(&geoset, &payloads, &opaque_plan(), &view, r, CLEAR).unwrap()
            };
            let a = run(all.clone());
            assert_eq!(
                a,
                oracle(all.clone()),
                "{} 变体旗 {tag} 全帧 GPU==CPU oracle",
                m.name
            );
            assert_eq!(a, run(all.clone()), "{} 变体旗 {tag} 双跑同哈希", m.name);
            // 抽样发射隔离对拍（16 发射等距）。
            let n = geoset.emissions.len();
            let samples = 16.min(n);
            for k in 0..samples {
                let e = k * n / samples;
                assert_eq!(
                    run(e..e + 1),
                    oracle(e..e + 1),
                    "{} 变体旗 {tag} 发射 {e} 隔离",
                    m.name
                );
            }
            eprintln!(
                "GEOSET-REPRO {} {}x{} policy={} blocks={} emissions={} items={} w3e_len={} w3e_sha256={} frame_sha256={}",
                m.name,
                w,
                h,
                tag,
                geoset.blocks.len(),
                n,
                built,
                data.source_len,
                hex(&w3e_sha),
                hex(&sha256(&a))
            );
            if tag == "A" {
                hashes_a.push(sha256(&a));
            }
            frames.push(a);
        }
        assert_ne!(
            sha256(&frames[0]),
            sha256(&frames[1]),
            "{} 变体旗 A≠B",
            m.name
        );
    }
    // 跨图互异（三 tileset 帧各不相同）。
    assert_eq!(hashes_a.len(), 3);
    assert_ne!(hashes_a[0], hashes_a[1], "跨图帧互异 0-1");
    assert_ne!(hashes_a[0], hashes_a[2], "跨图帧互异 0-2");
    assert_ne!(hashes_a[1], hashes_a[2], "跨图帧互异 1-2");
}

/// BootyBay 真图：frame3d `Geoset{ground, Some(overlay)}`——放置域戳记覆盖层
/// 叠于地面游程带之上（E-0268 面②四段序 ①→③：戳记格=覆盖层纯色混合、
/// 余格=游程带原样）。
///
/// OVL-FP-SWITCH-W'' 2026-12-14 切换消费（battle 台账 R333＝R330 交接
/// 「overlaid>0 断言依赖现源」清账）：from_map_file＝**引擎装载期空面**
/// （E-0298 增补三 §5 定谳：装载期/生成期无 SLK 驱动放置位图；R314
/// ground14 洗源退役）→本测试先钉空桶组；覆盖承载=`OverlayPlacementState`
/// 戳记块（`write_coverage_tile`→桶 16）→`from_coverage`（对局放置域路径）。
/// oracle=**混合公式形**（R291 α表 DAT_6fa54518={0x40,0x80,0xc0,0xff}/
/// E-0234 档 1/2＝SRC_ALPHA,ONE_MINUS_SRC_ALPHA；R330 gpu 投影面像素统计
/// 同式，±1 容差）：RGB=(c·a+dst·(255−a))/255、A=a+dst_a·(255−a)/255——
/// 原「直接覆写」oracle 形与 α 混合管线不符（`frame3d_geoset_layer_
/// composite_and_overlay_order` 红族同因＝已档既有面，本窗零触碰）。
/// 基准=同 ground 带 ground-only 帧（同管线自校准，不涉 CPU oracle）。
#[test]
fn frame3d_geoset_under_real_overlay() {
    use war3::render::terrain_overlay::{
        OverlayBucketTexture, OverlayPlacementState, OverlaySubgrid, OverlayTexturePlan,
    };
    use war3::render::world_scene::TerrainZModel;
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let Some((device, queue)) = warp_device() else {
        return;
    };
    // 局部提取（子目录写——TEMP 根直写=code 5 环境护栏；共享 map_file=TEMP
    // 根写属其他实测件行为面，本窗零触碰维持 skip 形）。
    let map = {
        let src = Path::new(CORPUS).join("war3.mpq");
        let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开");
        let crypt = war3::mpq::CryptTable::new();
        let blob = archive
            .read_file(&crypt, "(2)BootyBay.w3m".as_bytes())
            .expect("(2)BootyBay.w3m 提取");
        let dir = std::env::temp_dir().join("geoset_stack_ovl_switch");
        std::fs::create_dir_all(&dir).expect("临时子目录建");
        let tmp = dir.join("_2_BootyBay.w3m");
        std::fs::write(&tmp, &blob).expect("临时容器写盘");
        tmp
    };
    let loaded = load_terrain(&map);
    let face0 = OverlayFace::from_map_file(&map);
    let _ = std::fs::remove_file(&map);
    let (Some((data, w3e_sha)), Some(face0)) = (loaded, face0) else {
        eprintln!("skip-with-reason: w3e/wpm 装载失败");
        return;
    };
    // ① from_map_file＝引擎装载期空面钉（R333 切换）：结构在场＋覆盖空。
    assert_eq!(
        face0.mesh.index_count(),
        0,
        "from_map_file=装载期空桶组（引擎装载基态全零）"
    );
    let origin = declared_grid(&data).1;
    assert_eq!(face0.origin, (origin[0], origin[1]), "origin 承载一致");
    let sub = OverlaySubgrid::from_w3e_dims(data.width, data.height);
    assert_eq!(
        (face0.subgrid.width, face0.subgrid.height),
        (sub.width, sub.height)
    );
    let z_model = TerrainZModel::from_terrain_data(&data).expect("z 模型");
    // ② 放置域戳记块（4×4 子格 @ (100,100)）→from_coverage（放置域承载）。
    let mut st = OverlayPlacementState::empty(sub);
    for sy in 100..104 {
        for sx in 100..104 {
            st.write_coverage_tile(sx, sy, true, true, 0x01);
        }
    }
    let face = OverlayFace::from_coverage(
        sub,
        (origin[0], origin[1]),
        &z_model,
        st.coverage_bytes(0xf),
        0,
    )
    .expect("放置域覆盖装配");
    assert_eq!(face.mesh.index_count(), 6 * 16, "戳记块=16 格×6 索引");
    assert_eq!(
        face.plan.buckets[16],
        Some(OverlayBucketTexture::PureColor { class: 0 }),
        "桶 16 纯色类显式"
    );
    let Some(mut flow) = asset_flow() else {
        return;
    };
    let asm = TerrainTextureAssembly::from_reader(&data, &mut |n| flow.read_asset(n));
    assert!(asm.is_complete());
    let payloads = asm.uploadable();
    let (grid, origin) = declared_grid(&data);
    let geoset = declared_build(&grid, &declared_tiles(&data, &vec![false; payloads.len()]));
    let view = view_for(origin);
    let (w, h) = view.target_size(&geoset);
    // k=4 游程带目标维==覆盖层子格维（一格 4 子格）——两画布逐像素对位。
    assert_eq!((w, h), (face.subgrid.width, face.subgrid.height));
    let gpu = TerrainGeosetGpu::new(
        &device,
        &queue,
        &geoset,
        wgpu::TextureFormat::Rgba8Unorm,
        &payloads,
        &opaque_plan(),
        GeosetSampler::VerificationNearest,
        &view.view_proj(&geoset),
    )
    .unwrap();
    let overlay = TerrainOverlayGpu::new(
        &device,
        &queue,
        &face.mesh,
        wgpu::TextureFormat::Rgba8Unorm,
        &face.plan,
        &[],
        0x4e,
    )
    .unwrap();
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    // ③ 基帧（ground-only）→叠帧（同 pass 覆盖层后画）。
    let (ground_only, outcome0) = compose_and_read(
        &mut f3d,
        &device,
        &queue,
        w,
        h,
        TerrainLayer::Geoset {
            projection: None,
            water: None,
            ground: &gpu,
            overlay: None,
        },
        None,
    )
    .unwrap();
    assert!(outcome0.terrain_drawn && outcome0.terrain_textured);
    let (stacked, outcome) = compose_and_read(
        &mut f3d,
        &device,
        &queue,
        w,
        h,
        TerrainLayer::Geoset {
            projection: None,
            water: None,
            ground: &gpu,
            overlay: Some(&overlay),
        },
        None,
    )
    .unwrap();
    assert!(outcome.terrain_drawn && outcome.terrain_textured);
    // ④ 像素统计：差集=戳记块恰 16 px；戳记格=桶 16 类 0 纯色（黑 α0x40）
    // α 混合（±1 容差）；余格=地面原样。
    let rgba = OverlayTexturePlan::pure_color_rgba(16, 0).unwrap();
    assert_eq!(rgba, [0x00, 0x00, 0x00, 0x40], "桶 16 类 0=黑 α0x40");
    let a = rgba[3] as u16;
    let mut diff = 0usize;
    for y in 0..h as usize {
        for x in 0..w as usize {
            let at = (y * w as usize + x) * 4;
            let g = &ground_only[at..at + 4];
            let s = &stacked[at..at + 4];
            let in_cell = (100..104).contains(&x) && (100..104).contains(&y);
            if in_cell {
                diff += 1;
                for c in 0..3 {
                    let want = ((rgba[c] as u16 * a + g[c] as u16 * (255 - a)) / 255) as u8;
                    assert!(
                        s[c].abs_diff(want) <= 1,
                        "戳记格混合 ({x},{y}) ch{c} got {} want {want}（地面 {}）",
                        s[c],
                        g[c]
                    );
                }
                let want_a = (a + g[3] as u16 * (255 - a) / 255) as u8;
                assert!(
                    s[3].abs_diff(want_a) <= 1,
                    "戳记格 α ({x},{y}) got {} want {want_a}",
                    s[3]
                );
            } else {
                assert_eq!(s, g, "非戳记格=地面原样 ({x},{y})");
            }
        }
    }
    assert_eq!(diff, 16, "差集=戳记块 16 px");
    eprintln!(
        "GEOSET-REPRO (2)BootyBay.w3m placement-stamp {}x{} stamped={} w3e_sha256={} frame_sha256={}",
        w,
        h,
        diff,
        hex(&w3e_sha),
        hex(&sha256(&stacked))
    );
}

/// 世界模型层深度缓冲继承 pass1 地形（E-0268 面②/面⑤：帧内一次清屏，
/// 地形与模型共享深度；运动模型只在首清后与地形做 LEQUAL 深度测试）。
///
/// 合成 7×7 格 geoset 顶点 z=0；投影加 z 平移令地形 clip.z=0.25（深度
/// 0.625），模型同投影铺满全帧，z=+100（更远，深度 0.675）/z=-100（更近，
/// 深度 0.575）区分：
/// - 模型更远：帧字节与地形-only 全等（地形深度遮挡模型；旧 `Clear(1.0)`
///   清掉地形深度后模型会覆盖全帧而红）；
/// - 模型更近：中心像素与模型-only 中心像素一致（地形深度保留且 LEQUAL
///   仍放行更近模型，排除「深度常 1.0/拒绝所有模型」假绿）。
#[test]
fn world_models_share_terrain_depth_e0268() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let geoset = synthetic_geoset(6);
    let textures = vec![synthetic_payload(4, false), synthetic_payload(5, false)];
    let view = GeosetRasterView {
        origin: [0.0, 0.0],
        pixels_per_cell: 8,
    };
    let (width, height) = view.target_size(&geoset);
    let mut proj = view.view_proj(&geoset);
    // clip.z = 0.25 + 0.001 * world.z：地形 z=0→深度 0.625；模型 z=+100→
    // 深度 0.675（在地形后，被遮挡）；z=-100→深度 0.575（在地形前，仍
    // 在 wgpu 近面 [0,1] 内而非被裁剪）。
    proj[10] = 0.001;
    proj[14] = 0.25;
    let ground = TerrainGeosetGpu::new(
        &device,
        &queue,
        &geoset,
        format,
        &textures,
        &opaque_plan(),
        GeosetSampler::VerificationNearest,
        &proj,
    )
    .unwrap_or_else(|e| panic!("合成 geoset 管线：{e}"));
    let mut f3d = Frame3d::new(&device, &queue, format);
    let terrain = || TerrainLayer::Geoset {
        ground: &ground,
        overlay: None,
        projection: None,
        water: None,
    };
    let (terrain_only, _) =
        compose_and_read(&mut f3d, &device, &queue, width, height, terrain(), None).unwrap();

    let make_model = |z: f32| -> Model3dRenderer {
        let w = width as f32 * 128.0 / 8.0;
        let h = height as f32 * 128.0 / 8.0;
        let mesh = ModelMesh {
            vertices: vec![
                [0.0, 0.0, z, 0.0, 0.0],
                [w, 0.0, z, 1.0, 0.0],
                [w, h, z, 1.0, 1.0],
                [0.0, h, z, 0.0, 1.0],
            ],
            indices: vec![0, 1, 2, 0, 2, 3],
            parts: vec![MeshPart {
                index_range: (0, 6),
                texture_slot: Some(0),
                texture_wrap: 3,
                filter_mode: 0,
                menu_material: Default::default(),
            }],
            texture_paths: vec!["depth-probe://solid".to_string()],
            ..Default::default()
        };
        let cam = SceneCamera {
            eye: [0.0, 0.0, 100.0],
            at: [0.0, 0.0, 0.0],
            fov: 1.0,
            near: 1.0,
            far: 500.0,
        };
        let tex = TexturePayload {
            width: 2,
            height: 2,
            rgba: [255u8, 0, 0, 255].repeat(4),
        };
        Model3dRenderer::new(&device, &queue, format, &mesh, &cam, &[tex])
    };
    let identity: [f32; 16] = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let draws = [WorldModelDraw {
        renderer: 0,
        world: identity,
    }];

    // 模型在远面（z=+100）：地形深度在前，模型全帧应被遮挡。
    let mut behind = make_model(100.0);
    let world_behind = WorldModels {
        renderers: std::slice::from_mut(&mut behind),
        draws: &draws,
        view_proj: proj,
        anim_ms: None,
        particles: None,
    };
    let (occluded, out_behind) = compose_and_read_world(
        &mut f3d,
        &device,
        &queue,
        width,
        height,
        terrain(),
        world_behind,
    )
    .unwrap();
    assert_eq!(out_behind.world_model_instances, 1, "世界模型实例已提交");
    // 合成 geoset 的格 (2,2)=特殊格（16..24×16..24 px）不发射地面，模型经
    // 该空洞可见；其余全部像素须由地形色保持不变（旧 `Clear(1.0)` 清掉地形
    // 深度后模型会覆盖全帧红）。
    let clear = CLEAR;
    let mut hole_px = 0usize;
    for y in 0..height as usize {
        for x in 0..width as usize {
            let got = pixel(&occluded, width, x, y);
            let base = pixel(&terrain_only, width, x, y);
            if base == clear {
                hole_px += 1;
                assert_eq!(got, [255, 0, 0, 255], "特殊格空洞处模型可见 ({x},{y})");
            } else {
                assert_eq!(
                    got, base,
                    "地形须遮挡其后世界模型 ({x},{y})（深度缓冲继承 pass1；E-0268 面②/面⑤）"
                );
            }
        }
    }
    assert_eq!(hole_px, 64, "合成 geoset 特殊格空洞应为 8×8 px");

    // 模型在近面（z=-100）：地形深度仍放行更近模型（非全拦假绿）。
    let mut front = make_model(-100.0);
    let world_front = WorldModels {
        renderers: std::slice::from_mut(&mut front),
        draws: &draws,
        view_proj: proj,
        anim_ms: None,
        particles: None,
    };
    let (in_front, out_front) = compose_and_read_world(
        &mut f3d,
        &device,
        &queue,
        width,
        height,
        terrain(),
        world_front,
    )
    .unwrap();
    assert_eq!(out_front.world_model_instances, 1);
    let mut model_only_renderer = make_model(-100.0);
    let world_only = WorldModels {
        renderers: std::slice::from_mut(&mut model_only_renderer),
        draws: &draws,
        view_proj: proj,
        anim_ms: None,
        particles: None,
    };
    let (model_only, _) = compose_and_read_world(
        &mut f3d,
        &device,
        &queue,
        width,
        height,
        TerrainLayer::None,
        world_only,
    )
    .unwrap();
    let (cx, cy) = ((width / 2) as usize, (height / 2) as usize);
    assert_eq!(
        pixel(&in_front, width, cx, cy),
        pixel(&model_only, width, cx, cy),
        "更近模型须通过地形 LEQUAL 深度测试并覆盖地形（非全拦假绿）"
    );
    assert_ne!(
        pixel(&in_front, width, cx, cy),
        pixel(&terrain_only, width, cx, cy),
        "更近模型与地形像素差分非零（前置）"
    );
    eprintln!(
        "GEOSET-REPRO worldmodels-terrain-depth {}x{} occluded_sha={} front_sha={}",
        width,
        height,
        hex(&sha256(&occluded)),
        hex(&sha256(&in_front))
    );
}
