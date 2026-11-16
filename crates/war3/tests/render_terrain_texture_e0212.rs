//! 地形纹理呈现刀验收（E-0212 × E-0045/0046/0051/0112/0135/0235 × E-0234）。
//!
//! 等价承诺：
//! 1. 原版 `TerrainArt\Terrain.slk` 逐字段解析 → Booty Bay 六个 tileset id
//!    的 BLP 路径逐字节锚定（不截图、不猜顺序/颜色）。
//! 2. Booty Bay 真档资源装配双跑：逐槽路径、解码尺寸、RGBA 字节与像素
//!    哈希逐位相等；E-0235 刀4 的 CMYK32→BGRA→RGBA 六槽应全部可上传。
//! 3. 缺表/坏表/缺行/资源缺失/坏 BLP 失败面结构化可断言。
//! 4. WARP 纹理上传+采样+层筛选双跑逐位；W3E `level_nibble` 换层产生
//!    帧差（层→混合档由调用方声明，不冒充原版混合公式）。
//!
//! 边界：ijl15 内建 CMYK→RGB 的逐位公式与四角混合公式仍未证；
//! 本套件验证装配/错误/合成纹理管线，**不宣称原版地形视觉已还原**。

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::assetflow::AssetFlow;
use war3::render::device::BlendModeE0234;
use war3::render::game_frame::TerrainFace;
use war3::render::pollster;
use war3::render::terrain::TerrainRenderData;
use war3::render::terrain_art::{
    TerrainArtTable, TerrainTextureAssembly, TerrainTextureError, TerrainTexturePayload,
    TERRAIN_SLK_PATH,
};
use war3::render::terrain_mesh::{TerrainMesh, TerrainVertex, TileLayout};
use war3::render::terrain_textured::{
    blend_state_e0234, textured_opaque_oracle, textured_target_size, TerrainLayerPass,
    TerrainLayerPlan, TerrainTexturedGpu,
};
use war3::render::wgpu;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};

static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn corpus() -> PathBuf {
    Path::new(CORPUS).to_path_buf()
}

fn chain_paths() -> Vec<PathBuf> {
    ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
        .iter()
        .map(|n| corpus().join(n))
        .collect()
}

fn asset_flow() -> Option<AssetFlow> {
    let paths = chain_paths();
    if paths.iter().any(|p| !p.exists()) {
        eprintln!("SKIP_ENV: 基准 MPQ 级联不完整：{}", corpus().display());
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

fn booty_map() -> Option<PathBuf> {
    let src = corpus().join("war3.mpq");
    if !src.exists() {
        eprintln!("SKIP_ENV: 缺基准语料 war3.mpq");
        return None;
    }
    let mut archive = war3::mpq::Archive::open(&src).ok()?;
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .unwrap_or_else(|e| panic!("BootyBay 提取失败：{e}"));
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("render_terrain_texture_booty_{seq}.w3m"));
    std::fs::write(&tmp, &blob).unwrap();
    Some(tmp)
}

fn booty_terrain_data() -> Option<TerrainRenderData> {
    let map = booty_map()?;
    let face = TerrainFace::from_map_file(&map, TileLayout::RowMajor)
        .unwrap_or_else(|e| panic!("BootyBay 地形装配失败：{e}"));
    let _ = std::fs::remove_file(&map);
    Some(face.data)
}

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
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
            eprintln!("SKIP_ENV: 纹理化地形 WARP 测试空转绿（{e:?}）");
            None
        }
    }
}

#[test]
fn real_terrain_slk_resolves_booty_tileset_paths() {
    let Some(mut flow) = asset_flow() else { return };
    let bytes = flow
        .read_asset(TERRAIN_SLK_PATH)
        .unwrap_or_else(|e| panic!("Terrain.slk 读取失败：{e}"));
    let table = TerrainArtTable::parse(&bytes).unwrap();
    let expected = [
        (*b"Ldrt", "TerrainArt\\LordaeronSummer\\Lords_Dirt.blp"),
        (*b"Ldro", "TerrainArt\\LordaeronSummer\\Lords_DirtRough.blp"),
        (*b"Ldrg", "TerrainArt\\LordaeronSummer\\Lords_DirtGrass.blp"),
        (*b"Lrok", "TerrainArt\\LordaeronSummer\\Lords_Rock.blp"),
        (*b"Lgrs", "TerrainArt\\LordaeronSummer\\Lords_Grass.blp"),
        (*b"Lgrd", "TerrainArt\\LordaeronSummer\\Lords_GrassDark.blp"),
    ];
    assert!(table.len() >= expected.len(), "原版表行数不足");
    for (id, path) in expected {
        assert_eq!(table.get(&id).unwrap().blp_path, path);
    }
}

#[test]
fn booty_texture_assembly_double_run_is_deterministic() {
    let (Some(data), Some(mut flow)) = (booty_terrain_data(), asset_flow()) else {
        return;
    };
    let summary = |asm: &TerrainTextureAssembly| -> String {
        asm.slots
            .iter()
            .map(|s| {
                let status = match &s.result {
                    Ok(p) => format!(
                        "OK:{}x{}:{}:{}",
                        p.width,
                        p.height,
                        p.rgba.len(),
                        hex(&sha256(&p.rgba))
                    ),
                    Err(e) => format!("ERR:{e}"),
                };
                format!(
                    "{}|{}|{}|{}",
                    s.slot,
                    s.tile_id,
                    s.blp_path.as_deref().unwrap_or("-"),
                    status
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let a = TerrainTextureAssembly::from_reader(&data, &mut |name| flow.read_asset(name));
    let b = TerrainTextureAssembly::from_reader(&data, &mut |name| flow.read_asset(name));
    assert_eq!(a, b, "真档装配双跑必须逐槽逐字节相等");
    let sa = summary(&a);
    assert_eq!(sa, summary(&b), "真档装配摘要双跑不一致");
    assert_eq!(a.slots.len(), data.tileset_ids.len());
    assert_eq!(a.slots.len(), 6, "E-0212 刀15：Booty Bay 六 tileset");
    assert!(a.is_complete(), "六个真档槽都应生成上传载荷：{sa}");
    assert!(a.errors().is_empty(), "真档装配不应有结构化错误：{sa}");
    for slot in &a.slots {
        let p = slot.result.as_ref().expect("complete assembly");
        assert_eq!(
            p.rgba.len(),
            p.width as usize * p.height as usize * 4,
            "槽 {} 的 RGBA8 载荷尺寸不自洽",
            slot.slot
        );
    }
    eprintln!(
        "BOOTY-TEX-REPRO slots={} summary_sha256={}",
        a.slots.len(),
        hex(&sha256(sa.as_bytes()))
    );
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

#[test]
fn malformed_table_missing_row_and_bad_blp_are_structured() {
    let Some(data) = booty_terrain_data() else {
        return;
    };
    let mut bad_table = |name: &str| -> std::io::Result<Vec<u8>> {
        if name == TERRAIN_SLK_PATH {
            Ok(b"NOT_AN_SLK\r\n".to_vec())
        } else {
            Err(std::io::Error::other("unreachable"))
        }
    };
    let asm = TerrainTextureAssembly::from_reader(&data, &mut bad_table);
    assert_eq!(asm.slots.len(), data.tileset_ids.len());
    assert!(asm
        .slots
        .iter()
        .all(|s| matches!(s.result, Err(TerrainTextureError::Table(_)))));

    let slk = b"ID;PWXL;N;E\r\nB;X3;Y2;D0\r\nC;X1;Y1;K\"tileID\"\r\nC;X2;K\"dir\"\r\nC;X3;K\"file\"\r\nC;X1;Y2;K\"Ldrt\"\r\nC;X2;K\"TerrainArt\\LordaeronSummer\"\r\nC;X3;K\"Lords_Dirt\"\r\nE\r\n".to_vec();
    let mut one_row = |name: &str| -> std::io::Result<Vec<u8>> {
        if name == TERRAIN_SLK_PATH {
            Ok(slk.clone())
        } else {
            Err(std::io::Error::other("resource absent"))
        }
    };
    let asm = TerrainTextureAssembly::from_reader(&data, &mut one_row);
    assert!(asm
        .slots
        .iter()
        .any(|s| matches!(s.result, Err(TerrainTextureError::Table(_)))));
    assert!(asm
        .slots
        .iter()
        .any(|s| matches!(s.result, Err(TerrainTextureError::ResourceMissing { .. }))));

    let mut bad_blp = |name: &str| -> std::io::Result<Vec<u8>> {
        if name == TERRAIN_SLK_PATH {
            Ok(slk.clone())
        } else if name.ends_with("Lords_Dirt.blp") {
            Ok(b"BLP1\x00\x00\x00\x00".to_vec())
        } else {
            Err(std::io::Error::other("resource absent"))
        }
    };
    let asm = TerrainTextureAssembly::from_reader(&data, &mut bad_blp);
    assert!(asm
        .slots
        .iter()
        .any(|s| matches!(s.result, Err(TerrainTextureError::Blp(_)))));
}

fn payload(slot: usize, color: [u8; 4]) -> TerrainTexturePayload {
    TerrainTexturePayload {
        slot,
        tile_id: format!("T{slot}"),
        blp_path: format!("Synthetic\\T{slot}.blp"),
        width: 2,
        height: 2,
        rgba: color.repeat(4),
    }
}

fn two_tile_mesh(swap_levels: bool) -> TerrainMesh {
    let level = |i: u8| if swap_levels { 1 - i } else { i };
    let tile = |x: f32, ground: u16, lv: u8| {
        vec![
            TerrainVertex {
                x,
                y: 0.0,
                ground14: ground,
                rec3_flags: 0,
                level_nibble: lv,
                byte9: 0,
                byte10: 0,
            },
            TerrainVertex {
                x: x + 1.0,
                y: 0.0,
                ground14: ground,
                rec3_flags: 0,
                level_nibble: lv,
                byte9: 0,
                byte10: 0,
            },
            TerrainVertex {
                x: x + 1.0,
                y: 1.0,
                ground14: ground,
                rec3_flags: 0,
                level_nibble: lv,
                byte9: 0,
                byte10: 0,
            },
            TerrainVertex {
                x,
                y: 1.0,
                ground14: ground,
                rec3_flags: 0,
                level_nibble: lv,
                byte9: 0,
                byte10: 0,
            },
        ]
    };
    let mut vertices = tile(0.0, 0, level(0));
    vertices.extend(tile(1.0, 1, level(1)));
    TerrainMesh {
        layout: TileLayout::RowMajor,
        width: 2,
        height: 1,
        vertices,
        indices: vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7],
    }
}

#[test]
fn warp_texture_sampling_and_layer_difference() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let payloads = vec![payload(0, [255, 0, 0, 255]), payload(1, [0, 255, 0, 255])];
    let plan = TerrainLayerPlan::new(vec![
        TerrainLayerPass {
            layer: 0,
            texture_slot_override: Some(0),
            blend: BlendModeE0234::Opaque,
        },
        TerrainLayerPass {
            layer: 1,
            texture_slot_override: Some(1),
            blend: BlendModeE0234::Opaque,
        },
    ]);
    let mesh = two_tile_mesh(false);
    let gpu = TerrainTexturedGpu::new(
        &device,
        &queue,
        &mesh,
        wgpu::TextureFormat::Rgba8Unorm,
        &payloads,
        &plan,
    )
    .unwrap();
    let (w, h) = textured_target_size(mesh.width, mesh.height);
    let run = || {
        gpu.render_offscreen_rgba8(&device, &queue, w, h, CLEAR)
            .unwrap()
    };
    let a = run();
    let b = run();
    assert_eq!(a, b, "WARP 纹理化地形双 run 必须逐位相等");
    assert_eq!(a, textured_opaque_oracle(&mesh, &payloads, &plan).unwrap());
    assert_eq!(&a[0..4], &[255, 0, 0, 255]);
    assert_eq!(&a[4..8], &[0, 255, 0, 255]);

    // W3E level_nibble 换层（同 ground14/同纹理表）→ 帧不同：层筛选由
    // 真字段驱动，而非硬编码像素。
    let swapped = two_tile_mesh(true);
    let gpu_swapped = TerrainTexturedGpu::new(
        &device,
        &queue,
        &swapped,
        wgpu::TextureFormat::Rgba8Unorm,
        &payloads,
        &plan,
    )
    .unwrap();
    let c = gpu_swapped
        .render_offscreen_rgba8(&device, &queue, w, h, CLEAR)
        .unwrap();
    assert_ne!(a, c, "层号交换后帧必须有差异");
    assert_eq!(
        c,
        textured_opaque_oracle(&swapped, &payloads, &plan).unwrap()
    );
    eprintln!(
        "TERRAIN-TEXTURE-REPRO frame_sha256={} swapped_sha256={}",
        hex(&sha256(&a)),
        hex(&sha256(&c))
    );
}

#[test]
fn e0234_blend_states_are_mechanical_factor_mapping() {
    let opaque = blend_state_e0234(BlendModeE0234::Opaque).unwrap();
    assert_eq!(opaque.color.src_factor, wgpu::BlendFactor::One);
    assert_eq!(opaque.color.dst_factor, wgpu::BlendFactor::Zero);
    let alpha = blend_state_e0234(BlendModeE0234::Alpha).unwrap();
    assert_eq!(alpha.color.src_factor, wgpu::BlendFactor::SrcAlpha);
    assert_eq!(alpha.color.dst_factor, wgpu::BlendFactor::OneMinusSrcAlpha);
    let additive = blend_state_e0234(BlendModeE0234::AdditiveAlpha).unwrap();
    assert_eq!(additive.color.src_factor, wgpu::BlendFactor::SrcAlpha);
    assert_eq!(additive.color.dst_factor, wgpu::BlendFactor::One);
    let modulate = blend_state_e0234(BlendModeE0234::ModulateDst).unwrap();
    assert_eq!(modulate.color.src_factor, wgpu::BlendFactor::Dst);
    assert_eq!(modulate.color.dst_factor, wgpu::BlendFactor::Zero);
    let dst_src = blend_state_e0234(BlendModeE0234::DstSrcColor).unwrap();
    assert_eq!(dst_src.color.src_factor, wgpu::BlendFactor::Dst);
    assert_eq!(dst_src.color.dst_factor, wgpu::BlendFactor::Src);
}
